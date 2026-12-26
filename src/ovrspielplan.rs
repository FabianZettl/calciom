//! CalcioM's ratings in FL27's game plan (switch fl27_ovr, off by default, display only): before a match CalcioM writes
//! both squads with their rating on all 13 positions to <Sider>/flw/ovr.txt, the Sider module calciom_ovrspielplan.lua
//! shows them in FL27. The numbers are those of CalcioM's own line-up page (`wertung::karte` with the CalcioM formula).
use crate::fl27::{OVR_DATEI as DATEI, OVR_MODUL as MODUL};
use crate::game::Career;
use crate::pesdb::{pos_index, POS};
use crate::wertung::{karte, mit_abzug, mit_skala, Skala};
use std::path::Path;

pub const FEATURE: &str = "fl27_ovr"; // roh
/// Players the module's table holds; it refuses a file with more.
const MAX: usize = 200;

impl Career {
    /// "CALCIOM-OVR 1 <players>", then per player his FL27 id, his main position and his rating on every position (pesdb::POS,
    /// the numbers FL27 uses too), as shown on the line-up card: today's form, and on his place the points off for new neighbours.
    pub fn ovr_text(&self) -> Option<String> {
        let (h, a) = self.match_clubs()?;
        let ab = self.fl27_abzuege();
        let mut gesehen = std::collections::HashSet::new();
        let zeilen: Vec<String> = mit_skala(Skala::CalcioM, || [h, a].iter()
            // the first team first, so the youth is what a full table leaves out
            .flat_map(|&c| { let mut k = self.world.clubs[c].squad.clone(); k.sort_by_key(|&p| self.world.players[p].youth); k.truncate(MAX / 2); k })
            .filter(|&p| self.world.players[p].id > 0 && gesehen.insert(self.world.players[p].id))
            .map(|p| {
                let pl = &self.world.players[p];
                let werte = POS.map(|slot| format!(" {:.0}", mit_abzug(karte(&self.world, p, slot), ab.iter().find(|x| x.1 == p && x.0 == slot).map_or(0.0, |x| x.2)).clamp(1.0, 99.0)));
                format!("{} {}{}\r\n", pl.id, pos_index(&pl.pos), werte.concat()) // roh
            }).collect());
        Some(format!("CALCIOM-OVR 1 {}\r\n{}", zeilen.len(), zeilen.concat())) // roh
    }
    /// Writes the file for the next match; without the switch `vorgaben_schreiben_mit` has removed it already.
    pub fn ovr_schreiben(&self, sider: &Path) -> Result<(), String> {
        match self.ovr_text().filter(|_| self.feature(FEATURE)) { Some(t) => crate::fl27::atomic_write(&sider.join("flw").join(DATEI), t.as_bytes()), None => Ok(()) } // roh
    }
}
/// The module into <Sider>/modules with its line in sider.ini, or that line switched off. True when sider.ini changed.
pub fn einrichten(karriere: &Path, sider: &Path, assets: &Path, an: bool) -> Result<bool, String> {
    if !an { return crate::fl27::sider_ini_anwenden(karriere, sider, |t| Ok(ini_aus(t))).map(|_| false); }
    let lua = std::fs::read(assets.join("ovr").join(MODUL)).map_err(|e| format!("{MODUL}: {e}"))?; // roh
    let ziel = sider.join("modules").join(MODUL); // roh
    if std::fs::read(&ziel).ok().as_deref() != Some(&lua[..]) { crate::fl27::atomic_write(&ziel, &lua)?; }
    crate::fl27::sider_ini_anwenden(karriere, sider, |t| Ok(crate::livepatch::ini_mit_lua(t, MODUL)))
}
/// sider.ini with the module's active line commented out.
fn ini_aus(t: &str) -> String {
    t.split_inclusive('\n').map(|z| { let r = z.trim_start(); if r.starts_with("lua.module") && r.contains(MODUL) { format!("{};{r}", &z[..z.len() - r.len()]) } else { z.to_string() } }).collect() // roh
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career {
        let mut c = Career::new(crate::world::World::load(include_str!("../assets/world.json"), 5), 1, "Test");
        for (k, p) in c.world.players.iter_mut().enumerate() {
            let b = p.ovr.clamp(45.0, 95.0);
            p.attrs = (0..25).map(|i| (b + ((k * 7 + i * 13) % 11) as f32 - 5.0).clamp(40.0, 99.0)).collect();
        }
        c
    }
    /// The file holds both squads, and on his place every man of the own eleven has the number of his line-up card.
    #[test]
    fn datei_zeigt_die_zahl_der_karte() {
        let mut c = karriere();
        while c.today_match().is_none() { c.world.day += 1; assert!(c.world.day < 400); }
        let (heute, xi) = (crate::game::abs_day(c.world.season, c.world.day), c.current_xi());
        for x in &xi[..4] { let id = c.world.players[x.1].id; c.world.eingespielt.ab.insert(id, heute); }
        let t = c.ovr_text().unwrap();
        let z: Vec<Vec<u32>> = t.lines().skip(1).map(|l| l.split(' ').map(|x| x.parse().unwrap()).collect()).collect();
        assert_eq!(t.lines().next().unwrap(), format!("CALCIOM-OVR 1 {}", z.len()));
        assert!(z.len() >= 30 && z.len() <= MAX && z.iter().all(|w| w.len() == 15 && w[1] < 13 && w[2..].iter().all(|x| (1..=99).contains(x))));
        let xi = c.current_xi();
        let ab = c.duos(&xi).1;
        assert!(ab.iter().any(|x| *x > 0.0), "the new men do not know their neighbours");
        for (i, (slot, p, _)) in xi.iter().enumerate() {
            let w = z.iter().find(|w| w[0] == c.world.players[*p].id).unwrap();
            let karte = mit_skala(Skala::CalcioM, || mit_abzug(karte(&c.world, *p, slot), ab[i]));
            assert_eq!(w[2 + pos_index(slot) as usize].to_string(), format!("{karte:.0}"), "{slot}");
        }
        assert_eq!(crate::wertung::skala(), Skala::Fl27, "the scale is as before");
    }
    /// Switched off no file is written; the module's line goes in once, off and on again in its place.
    #[test]
    fn schalter_datei_und_ini() {
        let mut c = karriere();
        let d = std::env::temp_dir().join(format!("calciom-ovr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let ini = "[sider]\r\n\tlua.module = \"a.lua\"\r\n\tlua.module = \"b.lua\"\r\n";
        std::fs::write(d.join("sider.ini"), ini).unwrap();
        assert!(!c.feature(FEATURE), "off by default");
        c.ovr_schreiben(&d).unwrap();
        assert!(!d.join("flw").join(DATEI).exists());
        c.set_feature(FEATURE, true);
        c.ovr_schreiben(&d).unwrap();
        assert!(crate::fl27::vorgaben_merken(&d).iter().any(|x| x.0 == DATEI), "removed after the match like the other presets");
        crate::fl27::vorgaben_schreiben(&d, None, None, None, None).unwrap();
        assert!(!d.join("flw").join(DATEI).exists(), "every match start begins without the old file");
        let (a, lies) = (Path::new("assets/fl27"), || std::fs::read_to_string(d.join("sider.ini")).unwrap());
        assert!(einrichten(&d, &d, a, true).unwrap() && d.join("modules").join(MODUL).is_file());
        let an = lies();
        assert!(an.contains(&format!("\r\n\tlua.module = \"{MODUL}\"\r\n")) && !einrichten(&d, &d, a, true).unwrap());
        einrichten(&d, &d, a, false).unwrap();
        assert_eq!(lies(), an.replace(&format!("lua.module = \"{MODUL}"), &format!(";lua.module = \"{MODUL}")));
        einrichten(&d, &d, a, true).unwrap();
        assert_eq!(lies(), an);
        let _ = std::fs::remove_dir_all(&d);
    }
}
