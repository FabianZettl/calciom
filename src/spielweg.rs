//! The way to the match (Fabian 31.12.): the line-up is reported once, from then on it stands for this match; after that
//! come the talks, to the team (prematch.rs) and to single players. What they bring shows at once on morale and today's
//! strength (Psyche::heute), so the simulation and FL27 both play with it; it ends with the day.
//! Every way of changing the eleven (line-up page, tactics board, bench, assistant, phone) writes the same fields, so the
//! lock is one place: `elf_halten` puts them back. Numbers in spieltag.toml [einzel] and [gespraechswirkung].
use crate::game::*;
use crate::mensch::*;
use serde::{Deserialize, Serialize};

pub const ANLASS: [&str; 9] = ["exverein", "rueckkehr", "debuet", "formtief", "hoch", "druck", "wenig", "unzufrieden", "normal"]; // roh
pub const ANSATZ: [&str; 4] = ["zuspruch", "fordern", "ruhe", "aufgabe"]; // roh

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
pub struct Einzel { pub p: usize, pub ansatz: u8, pub punkte: f32, pub antwort: String }
/// The line-up reported for the match of day `tag`, and what was said since.
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Gemeldet {
    pub tag: u32, pub h: usize, pub a: usize,
    pub elf: Vec<usize>, pub bank: Vec<usize>, pub formation: usize, pub frei: Vec<(f32, f32)>, pub co: bool, pub fam: f32,
    /// In the eleven although not available: nobody else was left.
    pub zwang: Vec<usize>,
    /// Morale and overall of the eleven when it was reported, by place.
    pub vorher: Vec<(f32, f32)>,
    /// What the coach could talk about with each of the eleven (place in ANLASS).
    pub anlass: Vec<u8>,
    /// Points of all talks per player.
    pub wirkung: Vec<(usize, f32)>,
    pub einzel: Vec<Einzel>,
}
/// The crowd at today's match (stadionbetrieb.rs) with the visitors among it.
pub struct Besuch { pub zuschauer: u32, pub plaetze: u32, pub voll: bool, pub gaeste: Option<u32> }

fn w(k: &str) -> f32 { crate::regeln::f("spieltag", &format!("gespraechswirkung.{k}")) } // roh
fn e(k: &str) -> f32 { crate::regeln::f("spieltag", &format!("einzel.{k}")) } // roh

impl Career {
    /// The report counts for today's match and it is still to be played.
    pub fn elf_gemeldet(&self) -> bool {
        self.gemeldet.as_ref().is_some_and(|g| g.tag == self.abs() && self.today_match().is_some_and(|t| { let f = self.fixture(t); (f.h, f.a) == (g.h, g.a) }))
    }
    /// Who of the chosen eleven cannot play, why, and who steps in: said before the report.
    pub fn elf_ausfaelle(&self) -> Vec<(usize, &'static str, Option<usize>)> {
        let elf = self.current_xi();
        let slots = self.eigene_slots();
        (0..self.xi.len().min(11)).filter(|&k| !elf.iter().any(|x| x.1 == self.xi[k])).filter_map(|k| {
            let p = self.xi[k];
            let pl = self.world.players.get(p)?;
            let grund = self.fehlgrund(pl.id).unwrap_or_else(|| crate::inhalt::t("ui.weg.nicht_gemeldet"));
            Some((p, grund, elf.iter().find(|x| x.0 == slots[k] && !self.xi.contains(&x.1)).or_else(|| elf.iter().find(|x| !self.xi.contains(&x.1))).map(|x| x.1)))
        }).collect()
    }
    /// The eleven as it stands is reported: from now on it cannot be changed for this match.
    pub fn elf_melden(&mut self) {
        let Some(t) = self.today_match() else { return };
        if self.elf_gemeldet() { return; }
        let f = self.fixture(t);
        let elf = self.current_xi();
        let ids: Vec<usize> = elf.iter().map(|x| x.1).collect();
        if ids.len() == 11 { self.xi = ids.clone(); }
        self.bank = self.bank_fuer(&ids);
        let zu = self.liga_gesperrte();
        let vorher = self.gesamt_elf(&elf).iter().zip(&ids).map(|(g, &p)| (self.world.players[p].morale, g.wert)).collect();
        let gegner = if f.h == self.own { f.a } else { f.h };
        self.gemeldet = Some(Gemeldet { tag: self.abs(), h: f.h, a: f.a, elf: self.xi.clone(), bank: self.bank.clone(), formation: self.formation, frei: self.frei.clone(), co: self.co_lineup,
            fam: self.club().fam, zwang: ids.iter().copied().filter(|p| !self.world.verfuegbar(*p) || zu.contains(p)).collect(), vorher,
            anlass: ids.iter().map(|&p| self.thema_heute(p, gegner, f.a == self.own) as u8).collect(), ..Default::default() });
    }
    /// Holds the reported line-up: whatever changed it is put back (true: somebody tried). Only the place of a player who
    /// dropped out since is open: the assistant fills it, and the coach may put another one there.
    pub fn elf_halten(&mut self) -> bool {
        if self.gemeldet.is_none() || !self.elf_gemeldet() { return false; }
        let g = self.gemeldet.clone().unwrap();
        let (zu, sq) = (self.liga_gesperrte(), self.squad());
        let darf = |c: &Career, p: usize| g.zwang.contains(&p) || sq.contains(&p) && c.world.verfuegbar(p) && !zu.contains(&p);
        let mut versucht = false;
        if self.formation != g.formation { self.formation_wechseln(g.formation, 0.0); let own = self.own; self.world.clubs[own].fam = g.fam; versucht = true; }
        if self.frei != g.frei { self.frei = g.frei.clone(); versucht = true; }
        let mut soll = g.elf.clone();
        let mut leer = vec![];
        for k in 0..soll.len() {
            if darf(self, soll[k]) { continue; }
            let jetzt = self.xi.get(k).copied().filter(|&p| p < self.world.players.len() && darf(self, p) && !g.elf.contains(&p) && !soll[..k].contains(&p));
            if jetzt.is_none() { leer.push((k, soll[k])); }
            soll[k] = jetzt.unwrap_or(usize::MAX);
        }
        if !leer.is_empty() {
            let voll = self.world.lineup_slots_mit(self.own, self.eigene_slots(), &soll, &|p| (!zu.contains(&p)).then_some(0.0)).0;
            for &(k, raus) in &leer {
                soll[k] = voll.iter().map(|x| x.1).find(|p| !soll.contains(p)).unwrap_or(raus);
                if soll[k] == raus { if let Some(g) = &mut self.gemeldet { g.zwang.push(raus); } continue; } // nobody left
                let (r, n) = (self.world.players[raus].clone(), self.world.players[soll[k]].name.clone());
                let grund = self.fehlgrund(r.id).unwrap_or_else(|| crate::inhalt::t("ui.weg.nicht_gemeldet"));
                let co = self.co_name.clone();
                self.msg(1, &crate::tf!("ui.pool.von_co", co), &crate::tf!("ui.weg.ausfall_titel", r.name), &crate::tf!("ui.weg.ausfall", r.name, grund, n), Action::None);
            }
        }
        if self.xi != soll { versucht |= leer.is_empty(); self.xi = soll; }
        let bank: Vec<usize> = g.bank.iter().copied().filter(|p| !self.xi.contains(p)).collect();
        if self.bank != bank { versucht |= self.bank.iter().any(|p| !g.bank.contains(p)); self.bank = bank; }
        if versucht { self.co_lineup = g.co; }
        versucht
    }
    /// A place of the reported eleven is open because its player dropped out.
    pub fn elf_luecke(&self) -> bool { self.gemeldet.as_ref().is_some_and(|g| self.elf_gemeldet() && g.elf != self.xi) }

    /// What a talk with him is about today.
    fn thema_heute(&self, p: usize, gegner: usize, auswaerts: bool) -> usize {
        let pl = &self.world.players[p];
        let form = crate::pages::form5_pub(pl).filter(|_| pl.last.len() >= 3);
        let zurueck = pl.profil.verletzungen.last().is_some_and(|v| v.3 as f32 >= e("rueckkehr_ausfall") && { let ende = abs_day(v.0, v.1) + v.3 as u32; ende <= self.abs() && self.abs() - ende <= e("rueckkehr_tage") as u32 });
        let minuten = if pl.ps.einsatz.len() >= 3 { pl.ps.einsatz.iter().sum::<f32>() / pl.ps.einsatz.len() as f32 } else { 1.0 };
        let wichtig = self.spiel_erwartung().is_some_and(|x| x.einordnung == 0 || x.einordnung == 4);
        let neu = || pl.apps == 0 && self.laufbahn(p).iter().filter(|a| a.club == Some(self.own)).all(|a| a.summe().0.map_or(0, |s| s.0) == 0);
        [self.exverein(p, gegner, auswaerts) != 0.0, zurueck, neu(), form.is_some_and(|f| f <= e("form_tief")), form.is_some_and(|f| f >= e("form_hoch")),
            wichtig && cw(pl, NERVEN) < e("nerven_unter"), minuten < e("wenig_unter"), pl.morale < e("moral_unter")].iter().position(|&x| x).unwrap_or(ANLASS.len() - 1)
    }
    /// How each approach would go down with him, without the day's chance: together they are nothing, so picking blindly
    /// brings nothing on average.
    fn ansaetze(&self, p: usize, anlass: usize) -> [f32; 4] {
        let pl = &self.world.players[p];
        let tab = arr("spieltag", &format!("einzel.passung.{}", ANLASS[anlass])); // roh
        let c = |i: usize| (cw(pl, i) - 50.0) / 50.0 * e(crate::id("wesen"));
        let wesen = [c(VERTRAEGLICH) - c(EGO) * 0.5, c(EHRGEIZ) + c(NERVEN) * 0.5, -c(NERVEN), c(PROF)];
        let mut r = [0, 1, 2, 3].map(|i| tab.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32 + wesen[i]);
        let m = r.iter().sum::<f32>() / 4.0;
        // who trusts the coach takes a wrong word better and a good one more to heart
        let nah = (pl.ps.bez / 100.0 * e(crate::id("beziehung"))).clamp(-0.5, 0.5);
        for x in &mut r { *x -= m; *x *= if *x > 0.0 { 1.0 + nah } else { 1.0 - nah }; }
        r
    }
    pub fn einzel_frei(&self) -> usize { self.gemeldet.as_ref().map_or(0, |g| (e(crate::id("hoechstens")) as usize).saturating_sub(g.einzel.len())) }
    /// A word with one of the reported eleven before the match, once each and only a few of them: his answer.
    pub fn einzelgespraech(&mut self, p: usize, ansatz: usize) -> Result<Einzel, String> {
        let t = crate::inhalt::t;
        if !self.elf_gemeldet() { return Err(t("ui.weg.erst_melden").into()); }
        let g = self.gemeldet.as_ref().unwrap();
        if g.einzel.iter().any(|x| x.p == p) { return Err(t("ui.weg.schon_geredet").into()); }
        if self.einzel_frei() == 0 { return Err(t("ui.weg.keine_zeit").into()); }
        let anlass = g.elf.iter().position(|&x| x == p).and_then(|k| g.anlass.get(k)).map_or(ANLASS.len() - 1, |&a| a as usize);
        // fixed by the day: loading and asking again brings the same
        let glueck = (zufall(&["einzel", &self.abs().to_string(), &self.world.players[p].id.to_string(), ANSATZ[ansatz]]) - 0.5) * 2.0 * e("streuung"); // roh
        let d = (self.ansaetze(p, anlass)[ansatz] + glueck).clamp(-e(crate::id("grenze")), e(crate::id("grenze")));
        let wie = if d >= e("gut_ab") { "gut" } else if d <= -e("gut_ab") { "schlecht" } else { "mittel" }; // roh
        let id = self.world.players[p].id.to_string();
        let key = self.vkey(&format!("ui.eg.antwort.{wie}"), &id); // roh
        self.gespraech_wirkt(p, d, t("ui.eg.grund"));
        self.beziehung(p, d * e("beziehung_je_punkt"), t("ui.eg.grund"));
        let x = Einzel { p, ansatz: ansatz as u8, punkte: d, antwort: t(&key).to_string() };
        self.gemeldet.as_mut().unwrap().einzel.push(x.clone());
        Ok(x)
    }
    /// Points of a talk on a player: his morale at once and, for the match of the reported line-up, today's strength.
    pub(crate) fn gespraech_wirkt(&mut self, p: usize, d: f32, grund: &str) {
        self.moral_wirkung(p, d / 2.0, 0, grund);
        let gilt = self.elf_gemeldet();
        let pl = &mut self.world.players[p];
        pl.morale = (pl.morale + d / 2.0).clamp(1.0, 99.0);
        let Some(g) = self.gemeldet.as_mut().filter(|_| gilt) else { return };
        let k = g.wirkung.iter().position(|x| x.0 == p).unwrap_or_else(|| { g.wirkung.push((p, 0.0)); g.wirkung.len() - 1 });
        g.wirkung[k].1 += d;
        pl.ps.heute = (g.wirkung[k].1 * w("je_punkt")).round().clamp(-w(crate::id("hoechstens")), w(crate::id("hoechstens")));
    }
    /// The day is over: what the talks did to the strength was for its match.
    pub(crate) fn gespraeche_vorbei(&mut self) { for p in self.world.players.iter_mut().filter(|p| p.ps.heute != 0.0) { p.ps.heute = 0.0; } }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn spieltag() -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        while c.today_match().is_none() { c.end_day().unwrap(); }
        c.auto_lineup();
        c
    }
    #[test]
    fn gemeldete_elf_steht() {
        let mut c = spieltag();
        assert!(!c.elf_gemeldet() && !c.elf_halten());
        c.elf_melden();
        let (elf, bank, f) = (c.xi.clone(), c.bank.clone(), c.formation);
        assert!(c.elf_gemeldet() && !c.elf_halten() && elf.len() == 11 && !bank.is_empty());
        // every way: a swap, somebody new, another formation, moved places, the bench, the assistant
        c.xi.swap(3, 7); assert!(c.elf_halten()); assert_eq!(c.xi, elf);
        c.xi[4] = bank[1]; c.co_lineup = !c.co_lineup; assert!(c.elf_halten()); assert_eq!(c.xi, elf);
        let fam = c.club().fam;
        c.formation_wechseln((f + 1) % 5, 2.5); c.auto_lineup(); assert!(c.elf_halten());
        assert_eq!((c.formation, c.xi.clone(), c.club().fam), (f, elf.clone(), fam));
        c.frei = vec![(0.5, 0.5); 11]; assert!(c.elf_halten() && c.frei.is_empty());
        let fremd = *c.squad().iter().find(|p| !elf.contains(p) && !bank.contains(p)).unwrap();
        c.bank[0] = fremd; assert!(c.elf_halten()); assert_eq!(c.bank, bank);
        // it survives the save, and a save from before has none
        let mut j = serde_json::to_value(&c).unwrap();
        let mut d: Career = serde_json::from_value(j.clone()).unwrap();
        d.xi.swap(1, 2); assert!(d.elf_halten()); assert_eq!(d.xi, elf);
        j.as_object_mut().unwrap().remove("gemeldet"); // roh
        assert!(serde_json::from_value::<Career>(j).unwrap().gemeldet.is_none());
        // the match is played with it, then it is over
        c.co_lineup = true;
        let r = c.prepare_match(Some((1, 0)));
        assert_eq!(c.xi, elf);
        c.apply_own_match(r);
        c.xi.swap(1, 2);
        assert!(!c.elf_gemeldet() && !c.elf_halten());
    }
    #[test]
    fn nur_der_ausgefallene_wird_ersetzt() {
        let mut c = spieltag();
        c.elf_melden();
        let (elf, bank) = (c.xi.clone(), c.bank.clone());
        c.world.players[elf[5]].inj = 20;
        assert!(!c.elf_halten(), "nobody tried anything");
        assert!(c.elf_luecke() && c.xi[5] != elf[5] && (0..11).filter(|&k| k != 5).all(|k| c.xi[k] == elf[k]), "{:?} {elf:?}", c.xi);
        let post = c.inbox.len();
        assert!(!c.elf_halten() && c.inbox.len() == post, "said once");
        // another one for his place: fine; anywhere else: no
        let andere = *bank.iter().find(|p| **p != c.xi[5] && c.world.players[**p].pos != "GK").unwrap(); // roh
        c.xi[5] = andere; assert!(!c.elf_halten()); assert_eq!(c.xi[5], andere);
        c.xi[6] = *bank.iter().find(|p| !c.xi.contains(p)).unwrap(); assert!(c.elf_halten()); assert_eq!((c.xi[5], c.xi[6]), (andere, elf[6]));
        // the match is moved: the report is worth nothing any more
        c.gemeldet.as_mut().unwrap().tag -= 1;
        assert!(!c.elf_gemeldet());
    }
    /// Blind choices bring nothing on average, for the team talk as for single talks; a clever one a little, a bad one costs.
    #[test]
    fn gespraeche_im_schnitt_null() {
        let mut c = spieltag();
        // characters of all kinds
        for (i, p) in c.squad().into_iter().enumerate() { let pl = &mut c.world.players[p]; pl.ps.an = true; pl.ps.ch = (0..10).map(|k| 20.0 + ((i * 37 + k * 23) % 65) as f32).collect(); pl.ps.sh = vec![0.0; 10]; }
        c.elf_melden();
        let c0 = c;
        let heute = |c: &Career| c.xi.iter().map(|&p| c.world.players[p].ps.heute).sum::<f32>() / 11.0;
        let mut alle = vec![];
        for z in c0.ziele_heute() { for t in 0..crate::prematch::TOENE.len() { for f in 0..crate::prematch::FOKUS.len() {
            let mut c = c0.clone();
            c.teamgespraech_vor(z, t, f).unwrap();
            assert!(c.xi.iter().all(|&p| c.world.players[p].ps.heute.abs() <= 2.0));
            alle.push(heute(&c));
        } } }
        let schnitt = alle.iter().sum::<f32>() / alle.len() as f32;
        let (lo, hi) = (alle.iter().copied().fold(9.0, f32::min), alle.iter().copied().fold(-9.0, f32::max));
        eprintln!("team talk: mean {schnitt:.2}, worst {lo:.2}, best {hi:.2}"); // roh
        assert!(schnitt.abs() < 0.15 && (0.3..=1.5).contains(&hi) && lo < -0.5, "{schnitt} {lo} {hi}");
        let (mut s, mut n, mut best, mut worst) = (0.0, 0.0, 0.0, 0.0);
        for k in 0..11 { for a in 0..ANLASS.len() {
            let mut c1 = c0.clone();
            c1.gemeldet.as_mut().unwrap().anlass[k] = a as u8;
            let d: Vec<f32> = (0..4).map(|x| { let mut c = c1.clone(); let p = c.xi[k]; let m = c.world.players[p].morale; let e = c.einzelgespraech(p, x).unwrap(); assert!(!e.antwort.is_empty() && (c.world.players[p].morale - m) * e.punkte >= 0.0); e.punkte }).collect();
            s += d.iter().sum::<f32>(); n += 4.0;
            let r = c0.ansaetze(c0.xi[k], a);
            let wahl = |f: fn(f32, f32) -> bool| (0..4).fold(0, |b, i| if f(r[i], r[b]) { i } else { b });
            best += d[wahl(|x, y| x > y)]; worst += d[wahl(|x, y| x < y)];
        } }
        let (s, best, worst) = (s / n, best / (n / 4.0), worst / (n / 4.0));
        eprintln!("single talks: mean {s:.2}, best approach {best:.2}, worst {worst:.2}"); // roh
        assert!(s.abs() < 0.3 && best > 1.0 && worst < -1.0, "{s} {best} {worst}");
    }
    #[test]
    fn gespraeche_sind_begrenzt_und_wirken_heute() {
        let mut c = spieltag();
        assert!(c.einzelgespraech(c.xi[3], 0).is_err(), "only after the report");
        c.elf_melden();
        let wer: Vec<usize> = c.xi[1..6].to_vec();
        let d = c.clone().einzelgespraech(wer[0], 2).unwrap();
        assert_eq!(c.einzelgespraech(wer[0], 2).unwrap().punkte, d.punkte, "the same after loading");
        assert!(c.einzelgespraech(wer[0], 1).is_err(), "once each");
        let n = c.einzel_frei();
        for &p in &wer[1..=n] { c.einzelgespraech(p, 0).unwrap(); }
        assert!(c.einzel_frei() == 0 && c.einzelgespraech(wer[n + 1], 0).is_err());
        // the strength reaches the simulation and the abilities written for FL27, within ±5 in all, and is gone the next day
        let p = wer[0];
        c.world.players[p].ps.heute = 0.0;
        let slot = c.world.players[p].pos.clone();
        let (vor, fl) = (c.world.eff(p, &slot), crate::world::form_zuschlag(&c.world.players[p]));
        c.world.players[p].ps.heute = 2.0;
        assert!((c.world.eff(p, &slot) - vor - 2.0).abs() < 0.01 || crate::world::form_zuschlag(&c.world.players[p]) >= 5.0);
        assert!(crate::world::form_zuschlag(&c.world.players[p]) > fl && crate::world::form_zuschlag(&c.world.players[p]) <= 5.0);
        if c.world.players[p].attrs.len() == 25 { let mut q = c.world.players[p].clone(); let mit = crate::world::attrs_mit_zuschlag(&q); q.ps.heute = 0.0; assert_ne!(mit, crate::world::attrs_mit_zuschlag(&q)); }
        let r = c.prepare_match(None); c.apply_own_match(r);
        c.end_day().unwrap();
        assert!(c.world.players.iter().all(|p| p.ps.heute == 0.0));
    }
    /// The whole way with a copy of a career from before it: CALCIOM_SPIELSTAND=<copy>, CALCIOM_ZIEL=<folder for the career on
    /// an away and on a home matchday>.
    #[test]
    #[ignore]
    fn alter_spielstand() {
        let pfad = std::path::PathBuf::from(std::env::var("CALCIOM_SPIELSTAND").unwrap());
        assert!(!pfad.starts_with(std::env::var("HOME").unwrap()), "only a copy");
        let mut c = crate::game::load(&pfad).unwrap();
        assert!(c.gemeldet.is_none());
        let mut da = [false; 2];
        for _ in 0..40 {
            if let Some(t) = c.today_match() {
                let heim = c.fixture(t).h == c.own;
                if c.co_lineup || c.current_xi().len() < 11 { c.auto_lineup(); }
                if !da[heim as usize] { da[heim as usize] = true; std::fs::write(std::path::Path::new(&std::env::var("CALCIOM_ZIEL").unwrap()).join(if heim { "heim.json" } else { "aus.json" }), serde_json::to_vec(&c).unwrap()).unwrap(); } // roh
                c.elf_melden();
                assert!(c.elf_gemeldet() && !c.elf_halten());
                let elf = c.current_xi();
                c.xi.swap(1, 8); assert!(c.elf_halten());
                c.teamgespraech_vor(c.ziele_heute()[0], 0, 0).unwrap();
                c.einzelgespraech(elf[4].1, 1).unwrap();
                let b = c.besuch_heute();
                eprintln!("{} {:?}", if heim { "home" } else { "away" }, b.map(|b| (b.zuschauer, b.plaetze, b.voll, b.gaeste))); // roh
                let r = c.prepare_match(None);
                assert_eq!(c.current_xi().iter().map(|x| x.1).collect::<Vec<_>>(), elf.iter().map(|x| x.1).collect::<Vec<_>>());
                c.apply_own_match(r);
                assert!(!c.elf_gemeldet());
                if da == [true; 2] { return; }
            }
            (c.ultimatum, c.fired, c.press) = (None, false, None);
            c.end_day().unwrap();
        }
        panic!("no home and away match in 40 days: {da:?}");
    }
}
