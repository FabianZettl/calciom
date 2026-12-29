//! CalcioM's ratings in FL27's game plan (display only): before a match CalcioM writes
//! both squads with their rating on all 13 positions to <Sider>/flw/ovr.txt, the Sider module calciom_ovrspielplan.lua
//! shows them in FL27. The numbers are the ones of every page (gesamtwert.rs) on the scale of the settings;
//! someone else's player we have not scouted enough has the middle of the range CalcioM shows for him.
use crate::fl27::{OVR_DATEI as DATEI, OVR_MODUL as MODUL};
use crate::game::Career;
use crate::pesdb::{pos_index, POS};
use crate::gesamtwert::auf;
use crate::wertung::mit_abzug;
use crate::world::pos_penalty;
use std::path::Path;

/// Players the module's table holds; it refuses a file with more.
const MAX: usize = 200;

impl Career {
    /// "CALCIOM-OVR 1 <players>", then per player his FL27 id, his position and his overall on every position (pesdb::POS,
    /// the numbers FL27 uses too), as every page shows it. His position is the one FL27 takes the number of where it names none:
    /// our men's place in the eleven, else the main one. Our new neighbours count on that place only.
    /// Below knowledge level 4 (scouting::sicht, from there on his overall is shown exactly) nothing true goes in: the middle of his
    /// range less the usual points for a strange position, without form and neighbours (form holds his hidden fitness and morale).
    pub fn ovr_text(&self) -> Option<String> {
        let (h, a) = self.match_clubs()?;
        let elf = self.current_xi();
        let ab = self.duos(&elf).1;
        let mut gesehen = std::collections::HashSet::new();
        let zeilen: Vec<String> = [h, a].iter()
            // the first team first, so the youth is what a full table leaves out
            .flat_map(|&c| { let mut k = self.world.clubs[c].squad.clone(); k.sort_by_key(|&p| self.world.players[p].youth); k.truncate(MAX / 2); k })
            .filter(|&p| self.world.players[p].id > 0 && gesehen.insert(self.world.players[p].id))
            .map(|p| {
                let pl = &self.world.players[p];
                let mitte = (self.sicht(p) < 4).then(|| { let (a, b) = self.basis_range(p); (a + b) / 2.0 });
                let platz = elf.iter().position(|x| x.1 == p);
                let werte = POS.map(|slot| format!(" {:.0}", match mitte {
                    Some(m) => mit_abzug(m, pos_penalty(pl, slot)),
                    None => auf(&self.world, p, slot, None, platz.filter(|&i| elf[i].0 == slot).map_or(0.0, |i| ab[i])).wert,
                }.clamp(1.0, 99.0)));
                format!("{} {}{}\r\n", pl.id, pos_index(platz.map_or(&pl.pos, |i| &elf[i].0)), werte.concat()) // roh
            }).collect();
        Some(format!("CALCIOM-OVR 1 {}\r\n{}", zeilen.len(), zeilen.concat())) // roh
    }
    /// Writes the file for the next match (`vorgaben_schreiben_mit` has removed the last one's).
    pub fn ovr_schreiben(&self, sider: &Path) -> Result<(), String> {
        match self.ovr_text() { Some(t) => crate::fl27::atomic_write(&sider.join("flw").join(DATEI), t.as_bytes()), None => Ok(()) } // roh
    }
    /// What the numbers of the next match come from: both squads, our eleven and its neighbours, the day and the scale.
    fn ovr_abdruck(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let xi = self.current_xi();
        (self.abs(), crate::wertung::skala() as u8, self.world.teamgeist_eigen.map(|x| x.1.to_bits())).hash(&mut h);
        for (x, ab) in xi.iter().zip(self.duos(&xi).1) { (&x.0, x.1, ab.to_bits()).hash(&mut h); }
        for t in self.match_clubs().into_iter().flat_map(|(a, b)| [a, b]) { for &p in &self.world.clubs[t].squad { serde_json::to_string(&self.world.players[p]).unwrap_or_default().hash(&mut h); } }
        h.finish()
    }
    /// While the files of a started match lie in FL27's folder: another role, line-up, scale or fitness goes into FL27's game plan and
    /// to the gameplay modules at once (about once a second; `zuletzt`: what they were last written from). The checksum moves
    /// along, or the file would stay behind after the match; a file somebody else changed stays as it is.
    pub fn spielplan_nachziehen(&mut self, sider: &Path, zuletzt: &mut u64) -> Result<(), String> {
        let datei = sider.join("flw").join(DATEI); // roh
        let Some(k) = self.vorgaben_gesetzt.iter().position(|x| x.0 == DATEI) else { return Ok(()) };
        let Ok(alt) = std::fs::read(&datei) else { return Ok(()) };
        if crate::fl27::sha256_hex(&alt) != self.vorgaben_gesetzt[k].1 { return Ok(()); }
        self.spielertypen_schreiben(sider)?;
        let abdruck = self.ovr_abdruck();
        if std::mem::replace(zuletzt, abdruck) == abdruck { return Ok(()); }
        self.ovr_schreiben(sider)?;
        if let Ok(b) = std::fs::read(&datei) { self.vorgaben_gesetzt[k].1 = crate::fl27::sha256_hex(&b); }
        Ok(())
    }
}
/// The module into <Sider>/modules with its line in sider.ini. True when sider.ini changed.
pub fn einrichten(karriere: &Path, sider: &Path, assets: &Path) -> Result<bool, String> {
    let lua = std::fs::read(assets.join("ovr").join(MODUL)).map_err(|e| format!("{MODUL}: {e}"))?; // roh
    let ziel = sider.join("modules").join(MODUL); // roh
    if std::fs::read(&ziel).ok().as_deref() != Some(&lua[..]) { crate::fl27::atomic_write(&ziel, &lua)?; }
    crate::fl27::sider_ini_anwenden(karriere, sider, |t| Ok(crate::livepatch::ini_mit_lua(t, MODUL)))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::wertung::{setzen, Skala};
    fn karriere() -> Career {
        let mut c = Career::new(crate::world::World::load(include_str!("../assets/world.json"), 5), 1, "Test");
        for (k, p) in c.world.players.iter_mut().enumerate() {
            let b = p.ovr.clamp(45.0, 95.0);
            p.attrs = (0..25).map(|i| (b + ((k * 7 + i * 13) % 11) as f32 - 5.0).clamp(40.0, 99.0)).collect();
        }
        c
    }
    /// The file holds both squads, and every man of the own eleven has his overall on his place, which stands first; on every scale.
    #[test]
    fn datei_zeigt_die_zahl_der_karte() {
        let mut c = karriere();
        while c.today_match().is_none() { c.world.day += 1; assert!(c.world.day < 400); }
        let (heute, xi) = (crate::game::abs_day(c.world.season, c.world.day), c.current_xi());
        for x in &xi[..4] { let id = c.world.players[x.1].id; c.world.eingespielt.ab.insert(id, heute); }
        for skala in [Skala::CalcioM, Skala::Untere, Skala::Fl27] {
            setzen(skala);
            let t = c.ovr_text().unwrap();
            let z: Vec<Vec<u32>> = t.lines().skip(1).map(|l| l.split(' ').map(|x| x.parse().unwrap()).collect()).collect();
            assert_eq!(t.lines().next().unwrap(), format!("CALCIOM-OVR 1 {}", z.len()));
            assert!(z.len() >= 30 && z.len() <= MAX && z.iter().all(|w| w.len() == 15 && w[1] < 13 && w[2..].iter().all(|x| (1..=99).contains(x))));
            let xi = c.current_xi();
            let ab = c.duos(&xi).1;
            assert!(ab.iter().any(|x| *x > 0.0), "the new men do not know their neighbours");
            for (i, (slot, p, _)) in xi.iter().enumerate() {
                let w = z.iter().find(|w| w[0] == c.world.players[*p].id).unwrap();
                assert_eq!((w[1], w[2 + w[1] as usize] as f32), (pos_index(slot) as u32, c.gesamt(*p).wert), "{skala:?} {slot} {}", ab[i]);
            }
        }
    }
    /// Someone else's player: exact from knowledge 75 on, below it the middle of the range shown, which his form, fitness and
    /// morale do not move. Ours are exact without scouting, also one who plays for the opponent on loan.
    #[test]
    fn gegner_nur_so_genau_wie_gescoutet() {
        let mut c = karriere();
        while c.today_match().is_none() { c.world.day += 1; assert!(c.world.day < 400); }
        let (h, a) = c.match_clubs().unwrap();
        let g = if h == c.own { a } else { h };
        let zeile = |c: &Career, p: usize| -> Vec<u32> {
            let id = c.world.players[p].id.to_string();
            c.ovr_text().unwrap().lines().skip(1).find(|l| l.split(' ').next() == Some(&id)).unwrap().split(' ').skip(2).map(|x| x.parse().unwrap()).collect()
        };
        let genau = |c: &Career, p: usize| -> Vec<u32> {
            POS.map(|s| c.gesamt_auf(p, s, None).wert as u32).to_vec()
        };
        setzen(Skala::CalcioM);
        let p = c.world.clubs[g].squad.iter().copied().find(|&p| c.world.players[p].pos == "CF" && c.world.players[p].youth == 0).unwrap(); // roh
        c.world.players[p].pp = vec![0; 13];
        c.world.players[p].pp[pos_index("SS") as usize] = 2; // roh
        c.world.players[p].know = 0.75;
        assert_eq!(zeile(&c, p), genau(&c, p), "known: exact");
        for know in [0.0, 0.5, 0.74] {
            c.world.players[p].know = know;
            let (von, bis) = c.anzeige_range(p);
            assert!(von < bis, "{know}: {von} {bis}");
            let soll = POS.map(|s| format!("{:.0}", ((von + bis) / 2.0 - pos_penalty(&c.world.players[p], s)).clamp(1.0, 99.0)).parse::<u32>().unwrap()).to_vec();
            let z = zeile(&c, p);
            assert_eq!(z, soll, "{know}");
            let platz = |s: &str| z[pos_index(s) as usize];
            assert_eq!((platz("CF") - platz("SS"), platz("CF") - platz("GK")), (4, 40)); // roh
            assert_eq!(zeile(&c, p), z, "the same when written again");
            let vorher = c.world.players[p].clone();
            let pl = &mut c.world.players[p];
            (pl.form, pl.fit, pl.morale) = (0.0, 40.0, 5.0);
            assert_eq!(zeile(&c, p), z, "form, fitness and morale stay hidden");
            c.world.players[p] = vorher;
        }
        // the scale for lower leagues: its own range, and a point off weighs more down there
        c.world.players[p].attrs = (0..25).map(|i| 42.0 + (i % 5) as f32).collect();
        c.world.players[p].ovr = 42.0;
        setzen(Skala::Untere);
        let ((von, bis), z) = (c.anzeige_range(p), zeile(&c, p));
        let mitte = (von + bis) / 2.0;
        assert!(von < bis && mitte < 50.0, "{von} {bis}");
        assert_eq!(z[pos_index("CF") as usize].to_string(), format!("{mitte:.0}")); // roh
        assert_eq!(z[pos_index("SS") as usize].to_string(), format!("{:.0}", (mitte - 4.0 * crate::wertung::je_punkt(mitte)).max(1.0))); // roh
        setzen(Skala::Fl27);
        // ours need no scouting, and neither does our man on loan at the opponent
        let q = c.current_xi()[3].1;
        c.world.players[q].know = 0.0;
        assert_eq!(zeile(&c, q), genau(&c, q), "ours");
        c.world.players[p].know = 0.0;
        assert_ne!(zeile(&c, p), genau(&c, p));
        c.world.players[p].leihe = Some(crate::transfer::Leihe { von: c.own, bis: c.world.season, anteil: 0.5, option: 0.0, spielzeit: false, grund: String::new(), start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0 });
        assert_eq!(zeile(&c, p), genau(&c, p), "ours on loan there");
    }
    /// A lower-league squad with "Realistic lower leagues": the game plan, the line-up card and the squad list show one
    /// number (report 26.12.: 38 in the list, 52 in the line-up), and so on the other scales.
    #[test]
    fn untere_ligen_liste_und_spielplan_gleich() {
        let mut c = karriere();
        while c.today_match().is_none() { c.world.day += 1; assert!(c.world.day < 400); }
        for p in c.squad() { let pl = &mut c.world.players[p]; for (i, a) in pl.attrs.iter_mut().enumerate() { *a = 40.0 + ((p + i * 13) % 14) as f32; } pl.ovr = 40.0; }
        let xi = c.current_xi();
        let zahlen = |c: &Career| -> Vec<(f32, f32)> {
            let t = c.ovr_text().unwrap();
            xi.iter().map(|(slot, p, _)| {
                let pl = &c.world.players[*p];
                let z: Vec<f32> = t.lines().skip(1).map(|l| l.split(' ').map(|x| x.parse().unwrap()).collect::<Vec<f32>>()).find(|w| w[0] as u32 == pl.id as u32).unwrap();
                (c.gesamt(*p).wert, z[2 + pos_index(slot) as usize])
            }).collect()
        };
        for skala in [Skala::Untere, Skala::CalcioM, Skala::Fl27] {
            setzen(skala);
            let v = zahlen(&c);
            assert!(v.iter().all(|x| x.0 == x.1 && (skala != Skala::Untere || x.0 < 40.0)), "{skala:?}: {v:?}");
        }
    }
    /// After the start of a match a change goes into the file at once, and it is still removed afterwards; without a started match,
    /// after it, or when somebody else changed the file, nothing is written.
    #[test]
    fn spielplan_folgt_der_aenderung() {
        let mut c = karriere();
        while c.today_match().is_none() { c.world.day += 1; assert!(c.world.day < 400); }
        let d = std::env::temp_dir().join(format!("calciom-ovr-neu-{}", std::process::id())); // roh
        let _ = std::fs::remove_dir_all(&d);
        let datei = d.join("flw").join(DATEI); // roh
        let mut z = 0;
        c.spielplan_nachziehen(&d, &mut z).unwrap();
        assert!(!datei.exists(), "no match started");
        c.ovr_schreiben(&d).unwrap();
        c.vorgaben_gesetzt = crate::fl27::vorgaben_merken(&d);
        let p = c.current_xi()[5].1;
        for fit in [100.0, 40.0] {
            c.world.players[p].fit = fit;
            c.spielplan_nachziehen(&d, &mut z).unwrap();
            assert_eq!(std::fs::read_to_string(&datei).unwrap(), c.ovr_text().unwrap(), "{fit}");
            assert_eq!(c.vorgaben_gesetzt, crate::fl27::vorgaben_merken(&d));
        }
        // calm: not written again
        let vor = z;
        c.spielplan_nachziehen(&d, &mut z).unwrap();
        assert_eq!(z, vor);
        std::fs::write(&datei, "x").unwrap(); // roh
        c.world.players[p].fit = 90.0;
        c.spielplan_nachziehen(&d, &mut z).unwrap();
        assert_eq!(std::fs::read(&datei).unwrap(), b"x", "somebody else's file");
        std::fs::write(&datei, c.ovr_text().unwrap()).unwrap();
        c.vorgaben_gesetzt = crate::fl27::vorgaben_merken(&d);
        assert_eq!(crate::fl27::vorgaben_zuruecksetzen(&d, &c.vorgaben_gesetzt), Ok(vec![]));
        c.world.players[p].fit = 50.0;
        c.spielplan_nachziehen(&d, &mut z).unwrap();
        assert!(!datei.exists(), "the match is over");
        let _ = std::fs::remove_dir_all(&d);
    }
    /// The file is written for every match; the module's line goes in once, and a line switched off before comes back in its place.
    #[test]
    fn datei_und_ini() {
        let c = karriere();
        let d = std::env::temp_dir().join(format!("calciom-ovr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let ini = "[sider]\r\n\tlua.module = \"a.lua\"\r\n\tlua.module = \"b.lua\"\r\n";
        std::fs::write(d.join("sider.ini"), ini).unwrap();
        c.ovr_schreiben(&d).unwrap();
        assert!(crate::fl27::vorgaben_merken(&d).iter().any(|x| x.0 == DATEI), "removed after the match like the other presets");
        crate::fl27::vorgaben_schreiben(&d, None, None, None, None).unwrap();
        assert!(!d.join("flw").join(DATEI).exists(), "every match start begins without the old file");
        let (a, lies) = (Path::new("assets/fl27"), || std::fs::read_to_string(d.join("sider.ini")).unwrap());
        assert!(einrichten(&d, &d, a).unwrap() && d.join("modules").join(MODUL).is_file());
        let an = lies();
        assert!(an.contains(&format!("\r\n\tlua.module = \"{MODUL}\"\r\n")) && !einrichten(&d, &d, a).unwrap());
        // as the switch of before 28.12. left it while off
        std::fs::write(d.join("sider.ini"), an.replace(&format!("lua.module = \"{MODUL}"), &format!(";lua.module = \"{MODUL}"))).unwrap();
        einrichten(&d, &d, a).unwrap();
        assert_eq!(lies(), an);
        let _ = std::fs::remove_dir_all(&d);
    }
}
