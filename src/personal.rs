//! Paket 3o: training, development and staff (Mechanik-Übergabe §18; core/personal/personal.toml,
//! entwicklung.toml [belastung] [stab], entwicklung3 phases). The staff replaces the fixed training level 5 of 10.
use crate::game::*;
use crate::mensch::{arr, zufall};
use crate::regeln::f;
use crate::world::*;
use serde::{Deserialize, Serialize};

pub const ROLLEN: [&str; 5] = [crate::id("trainer"), "co_trainer", crate::id("arzt"), crate::id("physio"), crate::id("jugendleiter")];
pub fn rollen_de_t() -> [&'static str; 5] { [crate::inhalt::t("taktik.board.coach"), crate::inhalt::t("meldung.absender.co_trainer"), crate::inhalt::t("med.vg.absender"), crate::inhalt::t("pm.rolle1.physio"), crate::inhalt::t("meldung.absender.jugendleiter")] }
pub fn bereiche_t() -> [&'static str; 5] { [crate::inhalt::t("gb2.sp.teil.tor"), crate::inhalt::t("achse.Abwehr"), crate::inhalt::t("gb2.vgl.mittel"), crate::inhalt::t("bericht.achse.angriff"), crate::inhalt::t("pm.bereich.alle")] }
const VORNAMEN: [&str; 14] = ["Uwe", "Carla", "Dimitri", "Sanne", "Hakan", "Bruno", "Elif", "Marek", "Nora", "Ivo", "Ruth", "Gaspard", "Timo", "Lucía"]; // roh
const NACHNAMEN: [&str; 14] = ["Lorenz", "Bakker", "Ilić", "Engel", "Demir", "Rossi", "Kowalski", "Strand", "Pohl", "Marín", "Adler", "Fontaine", "Wolff", "Kaya"]; // roh

#[derive(Serialize, Deserialize, Clone)]
pub struct Stab { pub rolle: u8, pub name: String, pub f: f32, pub bereich: u8, pub gehalt: f64, pub bis: u32, #[serde(default)] pub leben: crate::stableben::Leben }

pub fn gehalt(rolle: u8, faehigkeit: f32) -> f64 {
    let basis = crate::regeln::f_oder("personal", &format!("gehalt.basis.{}", ROLLEN[rolle as usize]), 60000.0) as f64;
    round_money(basis * (1.0 + f("personal", "gehalt.je_punkt") as f64 * (faehigkeit as f64 - 50.0)).max(0.4))
}
/// Load of a training unit of this build (entwicklung.toml [belastung] einheiten: frei, regeneration, leicht, normal, taktik, intensiv).
pub fn einheit_last(u: u8) -> f32 { [0.0, -1.0, 2.0, 4.0, 3.0, 8.0][u.min(5) as usize] }

impl Career {
    /// A staff salary at our club: small clubs pay half, rich ones up to double.
    pub fn stab_gehalt(&self, rolle: u8, faehigkeit: f32) -> f64 { round_money(gehalt(rolle, faehigkeit) * if self.world.geld > 0 { self.skala().clamp(0.5 * self.world.klein(self.own), 2.0) } else { 1.0 }) }
    pub fn stab_an(&mut self) {
        if !self.stab.is_empty() { return; }
        let k = self.kraft() as f32;
        let st = arr("vereinswelt", "staff.start_staerke");
        let s0 = st[0].as_f64().unwrap() as f32 + (st[1].as_f64().unwrap() - st[0].as_f64().unwrap()) as f32 * k;
        let abs = self.abs();
        let co = self.co_name.clone();
        for (i, (rolle, bereich)) in [(0u8, 4u8), (0, 4), (1, 4), (2, 4), (3, 4), (4, 4)].into_iter().enumerate() {
            let name = if rolle == 1 { co.clone() } else { self.echter_stab(i).unwrap_or_else(|| self.stab_name(&format!("start{i}"))) };
            let fz = (s0 + (zufall(&["2026", crate::id("stab"), &self.club().id.to_string(), &i.to_string()]) - 0.5) * 10.0).clamp(20.0, 95.0).round();
            self.stab.push(Stab { rolle, name, f: fz, bereich, gehalt: self.stab_gehalt(rolle, fz), bis: abs + 2 * crate::date::SEASON_DAYS, leben: Default::default() });
        }
        self.echte_namen_einsetzen();
    }
    /// The real person for starting slot `i` (two coaches, co-trainer, doctor, physio, youth) from vereinsfuehrung.toml.
    fn echter_stab(&self, i: usize) -> Option<String> {
        let club = self.club().name.clone();
        let (rolle, n) = [("fitness_coach", 0), ("goalkeeping_coach", 0), ("assistant_coach", 0), ("doctor", 0), ("physio", 0), ("academy_head", 0)][i.min(5)]; // roh
        let mut v = crate::vereinsfuehrung::personen(&club, rolle);
        if v.is_empty() && i == 5 { v = crate::vereinsfuehrung::personen(&club, "youth_coach"); } // roh
        if v.is_empty() && i == 1 { v = crate::vereinsfuehrung::personen(&club, "analyst"); } // roh
        v.into_iter().nth(n)
    }
    /// Saves from before the real names (Fabian 24.11.): the invented starting staff and co-trainer get the club's real
    /// people; staff hired later keep their names.
    pub fn echte_namen_einsetzen(&mut self) {
        let co_echt = crate::vereinsfuehrung::personen(&self.club().name, "assistant_coach").into_iter().next(); // roh
        for i in 0..6 {
            let alt = self.stab_name(&format!("start{i}"));
            let neu = if i == 2 { co_echt.clone() } else { self.echter_stab(i) };
            if let Some(neu) = neu {
                for s in self.stab.iter_mut().filter(|s| s.name == alt) { s.name = neu.clone(); }
            }
        }
        if let Some(co) = co_echt {
            if self.co_erfunden() { let alt = self.co_name.clone(); for s in self.stab.iter_mut().filter(|s| s.name == alt) { s.name = co.clone(); } self.co_name = co; }
        }
    }
    /// The co-trainer still has one of the five invented starting names.
    fn co_erfunden(&self) -> bool {
        ["ui.game.thomas_brueck", "ui.game.mehmet_ayd_n", "ui.game.rafael_ortega", "ui.game.sven_lindqvist", "ui.game.marco_ferri"].iter() // roh
            .any(|k| [crate::inhalt::Sprache::De, crate::inhalt::Sprache::En].iter().any(|&s| crate::inhalt::t_in(s, k) == self.co_name))
    }
    fn stab_name(&self, k: &str) -> String {
        let z = |x: &str| zufall(&["2026", crate::id("stabname"), k, x]);
        format!("{} {}", VORNAMEN[(z(crate::id("v")) * 14.0) as usize % 14], NACHNAMEN[(z(crate::id("n")) * 14.0) as usize % 14])
    }
    /// Applicants of this month per role (personal.toml markt.bewerber_je_monat), fixed per month.
    pub fn stab_bewerber(&self) -> Vec<Stab> {
        let monat = (crate::date::seit_start(self.abs()) / 30).to_string();
        let rep = self.club().rep;
        let mut v = vec![];
        for (r, rolle) in ROLLEN.iter().enumerate() {
            let n = crate::regeln::f_oder("personal", &format!("markt.bewerber_je_monat.{rolle}"), 2.0) as usize;
            for i in 0..n.min(3) {
                let k = format!("{monat}|{rolle}|{i}");
                let fz = (30.0 + rep * 0.4 + zufall(&["2026", crate::id("stabbewerber"), &k]) * 30.0).clamp(20.0, 95.0).round();
                let bereich = if r == 0 { (zufall(&["2026", crate::id("stabbereich"), &k]) * 5.0) as u8 % 5 } else { 4 };
                v.push(Stab { rolle: r as u8, name: self.stab_name(&k), f: fz, bereich, gehalt: self.stab_gehalt(r as u8, fz), bis: 0, leben: Default::default() });
            }
        }
        // former players who want to stay in football (ruhestand.rs)
        v.extend(self.ehemalige_stab());
        v
    }
    pub fn stab_einstellen(&mut self, i: usize) -> Result<(), String> {
        let mut s = self.stab_bewerber().swap_remove(i);
        let max = crate::regeln::f_oder("personal", &format!("markt.stab_max.{}", ROLLEN[s.rolle as usize]), 2.0) as usize;
        if self.stab.iter().filter(|x| x.rolle == s.rolle).count() >= max { return Err(crate::tf!("ui.personal.mehr_als_sind_nicht_vorgesehen", max, rollen_de_t()[s.rolle as usize])); }
        if self.stab.iter().any(|x| x.name == s.name) { return Err(crate::inhalt::t("ui.personal.er_arbeitet_schon_fuer_uns").into()); }
        s.bis = self.abs() + 2 * crate::date::SEASON_DAYS;
        self.book(crate::inhalt::t("ui.personal.handgeld_personal"), -(s.gehalt * f("personal", "markt.handgeld_anteil") as f64));
        self.grund(&s.name.clone(), rollen_de_t()[s.rolle as usize], s.f, &crate::tf!("ui.personal.eingestellt_im_jahr", money(s.gehalt)));
        if s.rolle == 1 && !self.stab.iter().any(|x| x.rolle == 1) { self.co_name = s.name.clone(); }
        self.stab.push(s);
        Ok(())
    }
    pub fn stab_entlassen(&mut self, i: usize) {
        let s = self.stab[i].clone();
        self.stab_weg(&s.name);
        let rest = s.bis.saturating_sub(self.abs()) as f64 / crate::date::SEASON_DAYS as f64;
        self.book(crate::inhalt::t("ui.personal.abfindungen"), -(s.gehalt * rest * f("personal", "markt.abfindung_anteil") as f64));
        self.grund(&s.name, rollen_de_t()[s.rolle as usize], 0.0, crate::inhalt::t("aka.entlassen.ja"));
    }
    /// Training quality 0…100: trainers of an area weigh 1.0, general trainers 0.6, assistants 0.4 (personal.toml [wirkung]).
    pub fn trainingsqualitaet(&self) -> f32 {
        let (mut s, mut g) = (0.0, 0.0);
        for x in &self.stab {
            let w = match (x.rolle, x.bereich) { (0, 4) => f("personal", "wirkung.allgemein_gewicht"), (0, _) => f("personal", "wirkung.bereich_gewicht"), (1, _) => f("personal", "wirkung.co_gewicht"), _ => 0.0 };
            s += w * x.f;
            g += w;
        }
        if g == 0.0 { 50.0 } else { s / g }
    }
    /// Medical quality 0…100: doctor 0.35, physio 0.2 (rehab and sports science are not staffed here, they count 0).
    pub fn medizinqualitaet(&self) -> f32 {
        let best = |r: u8| self.stab.iter().filter(|x| x.rolle == r).map(|x| x.f).fold(0.0f32, f32::max);
        let w = |k: &str| f("personal", &format!("medizin.posten_gewicht.{k}"));
        // a post that is not staffed counts as quality 0 (personal.toml [medizin]); rehab and sports science are not offered here
        w(crate::id("arzt")) * best(2) + w(crate::id("physio")) * best(3)
    }
    /// Training level 1…10 for the world's development step, from the training quality.
    pub fn trainingsstufe(&self) -> f32 { 1.0 + 9.0 * self.trainingsqualitaet() / 100.0 }
    pub fn stab_monat(&mut self) {
        let g: f64 = self.stab.iter().map(|s| s.gehalt).sum();
        if g > 0.0 { self.book(crate::inhalt::t("ui.main.trainerteam"), -g / 12.0); }
        let abs = self.abs();
        let aus: Vec<String> = self.stab.iter().filter(|s| s.bis > 0 && abs >= s.bis).map(|s| s.name.clone()).collect();
        for n in aus { self.stab_weg(&n); self.msg(1, &n, &crate::tf!("ui.personal.verlaesst_das_trainerteam", n), crate::inhalt::t("ui.game.sein_vertrag_ist_ausgelaufen"), Action::None); self.msg_sammeln("stab_weg", None, &n); }
        self.stab_leben_monat();
        if let Some(c) = self.stab.iter().filter(|x| x.rolle == 1).map(|x| x.f).reduce(f32::max) { self.mensch.co_staerke = c; }
    }

    // ------------------------------------------------------------ load (E1), phases and leaps (E3), retraining
    /// Daily load: b + unit load − 12 % · b (entwicklung.toml [belastung]); an individual programme adds 2.
    pub fn belastung_tag(&mut self) {
        let u = self.plan[crate::date::weekday(self.world.day)];
        let (abbau, einzel) = (f("entwicklung", "belastung.abbau"), f("entwicklung", "belastung.einzeltraining"));
        for p in self.squad() {
            let pl = &mut self.world.players[p];
            if !pl.ps.an { continue; }
            let last = einheit_last(u) + if pl.program > 0 { einzel } else { 0.0 };
            pl.ps.last = (pl.ps.last + last - abbau * pl.ps.last).max(0.0);
        }
    }
    /// Weekly phases of the own players (entwicklung3): Aufschwung, Formtief, Krise from the events of the last weeks,
    /// and the development leap of young regulars.
    /// Retraining to a new position: 28 days + 3 per year over 21, a distant position × 2.5 (Fabian 24.11.: weeks); a position he already
    /// plays a little (B) goes 40 % faster. From 30 a player takes it as a step down (morale). Changeable, 24.11.
    pub fn umschulen(&mut self, p: usize, pos: &str) -> Result<u32, String> {
        let pl = &self.world.players[p];
        if pl.pos == pos { return Err(crate::inhalt::t("ui.personal.das_ist_schon_seine_position").into()); }
        let fern = part_of(&pl.pos) != part_of(pos);
        let teils = pl.pp.len() == 13 && pl.pp[crate::pesdb::pos_index(pos) as usize] >= 1;
        // Fabian 24.11.: several weeks, by player and position: 4 weeks + 3 days a year over 21, a distant position ×2.5
        let tage = ((28.0 + 3.0 * (pl.age as f32 - 21.0).max(0.0)) * if fern { 2.5 } else { 1.0 } * if teils { 0.6 } else { 1.0 }) as u32;
        let abs = self.abs();
        let (n, alt) = (pl.name.clone(), pl.age >= 30);
        self.world.players[p].ps.umschulung = Some((pos.to_string(), abs + tage));
        self.world.players[p].ps.umschulung_start = Some(abs);
        self.grund(&n, crate::inhalt::t("menu.entwicklung.reiter.3"), tage as f32, &crate::tf!("ui.personal.lernt_die_position", pos_de(pos)));
        if alt { self.moral_wirkung(p, -4.0, 0, &crate::tf!("ui.personal.umschulung_alt", pos_de(pos))); }
        Ok(tage)
    }
    /// Once a week the assistant suggests a retraining where it makes sense (Fabian 24.11.): a line with fewer than two
    /// natural players, and a player of the same part who would lose little there (his rating at the new position at
    /// most 4 below his own) and is not retraining already. At most one suggestion a month.
    pub fn umschulung_vorschlag(&mut self) {
        let abs = self.abs();
        if self.mensch.co_sperre.iter().any(|x| x.0 == "umschulung" && abs < x.1) { return; } // roh
        let sq: Vec<usize> = self.squad().into_iter().filter(|&p| self.world.players[p].youth == 0).collect();
        // a position he has fully learned counts like his own (Kai 27.12.: DMF for somebody who already plays there)
        let kann = |p: usize, pos: &str| { let pl = &self.world.players[p]; pl.pos == pos || pl.pp.get(crate::pesdb::pos_index(pos) as usize) == Some(&2) };
        let natuerlich = |pos: &str| sq.iter().filter(|&&p| kann(p, pos)).count();
        let mut best: Option<(f32, usize, &'static str)> = None;
        for pos in crate::pesdb::POS {
            if natuerlich(pos) >= 2 { continue; }
            let pi = crate::pesdb::pos_index(pos);
            for &p in &sq {
                let pl = &self.world.players[p];
                if kann(p, pos) || pl.ps.umschulung.is_some() || part_of(&pl.pos) != part_of(pos) || pl.attrs.len() != 25 || natuerlich(&pl.pos) <= 2 { continue; }
                let dort = crate::pesdb::ovr(&pl.attrs, pi);
                let verlust = pl.ovr - dort;
                if verlust > 4.0 { continue; }
                if best.map_or(true, |b| verlust < b.0) { best = Some((verlust, p, pos)); }
            }
        }
        let Some((_, p, pos)) = best else { return };
        self.mensch.co_sperre.push(("umschulung".into(), abs + 28)); // roh
        let n = self.world.players[p].name.clone();
        let co = self.co_name.clone();
        let opts = vec![(crate::id("ja").to_string(), crate::inhalt::t("ui.umschulung.ja").to_string()), (crate::id("nein").to_string(), crate::inhalt::t("ui.umschulung.nein").to_string())];
        let alt = pos_de(&self.world.players[p].pos).to_string();
        self.msg(1, &crate::tf!("ui.pool.von_co", co), &crate::tf!("ui.umschulung.titel", n.clone(), pos_de(pos)), &crate::tf!("ui.umschulung.text", n, alt, pos_de(pos)), Action::Wahl { art: format!("umschulen:{pos}"), bezug: vec![p], optionen: opts });
        self.inbox[0].spieler = vec![p];
    }
    pub fn umschulung_antwort(&mut self, pos: &str, p: usize, key: &str) -> String {
        if key != "ja" { return crate::inhalt::t("ui.umschulung.abgelehnt").into(); }
        match self.umschulen(p, pos) { Ok(tage) => crate::tf!("ui.umschulung.laeuft", self.world.players[p].name.clone(), tage / 7), Err(e) => e }
    }
    /// Stop a running retraining; what was learned up to halfway stays.
    pub fn umschulung_abbrechen(&mut self, p: usize) {
        if let Some((pos, _)) = self.world.players[p].ps.umschulung.take() {
            let n = self.world.players[p].name.clone();
            self.grund(&n, crate::inhalt::t("menu.entwicklung.reiter.3"), 0.0, &crate::tf!("ui.personal.umschulung_abgebrochen", pos_de(&pos)));
        }
    }
    pub fn umschulung_tag(&mut self) {
        let abs = self.abs();
        for p in self.squad() {
            let Some((pos, bis)) = self.world.players[p].ps.umschulung.clone() else { continue };
            // injured he does not train the new position: every day out moves the end by a day
            if self.world.players[p].inj > 0 {
                let ps = &mut self.world.players[p].ps;
                ps.umschulung = Some((pos, bis + 1));
                ps.umschulung_start = Some(ps.umschulung_start.unwrap_or(abs) + 1);
                continue;
            }
            // halfway: he can already play there now and then (B), and the coach says so once
            let pi = crate::pesdb::pos_index(&pos) as usize;
            let start = self.world.players[p].ps.umschulung_start.unwrap_or(abs);
            if self.world.players[p].ps.umschulung_start.is_none() { self.world.players[p].ps.umschulung_start = Some(abs); }
            if abs < bis && abs >= start + (bis.saturating_sub(start)) / 2 && self.world.players[p].pp.len() == 13 && self.world.players[p].pp[pi] == 0 {
                self.world.players[p].pp[pi] = 1;
                let n = self.world.players[p].name.clone();
                let k = self.vkey("ui.personal.umschulung_halb", &n);
                self.msg(1, &self.co_name.clone(), &crate::tf!("ui.personal.umschulung_halb_titel", n.clone()), &crate::tf!(&k, n, pos_de(&pos)), Action::None);
                self.msg_sammeln("umschulung_halb", Some(p), &n);
            }
            if abs < bis { continue; }
            let pl = &mut self.world.players[p];
            pl.ps.umschulung = None;
            pl.ps.umschulung_start = None;
            if pl.pp.len() == 13 { pl.pp[crate::pesdb::pos_index(&pos) as usize] = 2; }
            let vorher = crate::wertung::anzeige(pl).round();
            pl.hauptposition(&pos);
            let n = pl.name.clone();
            let jetzt = crate::wertung::anzeige(pl).round();
            let mut text = crate::tf!("ui.personal.beherrscht_jetzt_die_position", n, pos_de(&pos));
            if jetzt != vorher { text = format!("{text} {}", crate::tf!("ui.personal.umschulung_staerke", format!("{jetzt:.0}"), format!("{vorher:.0}"))); }
            self.msg(1, &self.co_name.clone(), &crate::tf!("ui.personal.umschulung_fertig", n), &text, Action::None);
            self.msg_sammeln("umschulung_fertig", Some(p), &n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Fabian 24.11.: a new position takes weeks, not months; the assistant suggests one where a line is thin.
    #[test]
    fn umschulung_wochen_und_vorschlag() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let p = c.squad().into_iter().find(|&q| c.world.players[q].pos == "CMF").unwrap(); // roh
        c.world.players[p].age = 21;
        assert_eq!(c.umschulen(p, "DMF").unwrap(), 28, "a neighbouring position: four weeks"); // roh
        c.world.players[p].ps.umschulung = None;
        // a thin line: every left-back but none gone, the suggestion comes as a question with an answer that works
        for q in c.squad() { if c.world.players[q].pos == "LB" { c.world.players[q].pos = "CB".into(); } } // roh
        c.umschulung_vorschlag();
        if let Some(i) = c.inbox.iter().position(|m| matches!(&m.action, Action::Wahl { art, .. } if art.starts_with("umschulen:"))) {
            let Action::Wahl { art, bezug, .. } = c.inbox[i].action.clone() else { unreachable!() };
            let pos = art.split_once(':').unwrap().1.to_string();
            assert!(!c.umschulung_antwort(&pos, bezug[0], "ja").is_empty()); // roh
            assert!(c.world.players[bezug[0]].ps.umschulung.is_some());
        }
    }
    /// Whatever the assistant suggests, the player has not learned it yet; a line full of learned positions is no gap.
    #[test]
    fn umschulung_nicht_fuer_gelerntes() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        for q in c.squad() {
            let pl = &mut c.world.players[q];
            if pl.pos == "DMF" { pl.pos = "CMF".into(); } // roh
            (pl.attrs, pl.pp) = (vec![90.0; 25], vec![0; 13]); // equally good everywhere
        }
        let vorschlag = |c: &mut Career| { c.inbox.clear(); c.mensch.co_sperre.clear(); c.umschulung_vorschlag(); c.inbox.iter().find_map(|m| match &m.action { Action::Wahl { art, bezug, .. } => art.strip_prefix("umschulen:").map(|a| (a.to_string(), bezug[0])), _ => None }) };
        let mut n = 0;
        // each suggested position is learned at once: the same one never comes back for him
        while let Some((pos, p)) = vorschlag(&mut c) {
            let pi = crate::pesdb::pos_index(&pos) as usize;
            assert_ne!(c.world.players[p].pp.get(pi), Some(&2), "{pos}");
            c.world.players[p].pp.resize(13, 0);
            c.world.players[p].pp[pi] = 2;
            n += 1;
            assert!(n < 60);
        }
        assert!(n > 0, "a thin line brings a suggestion");
    }
    #[test]
    fn stab_und_belastung() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.stab_an();
        assert_eq!(c.stab.len(), 6);
        let q = c.trainingsqualitaet();
        assert!((20.0..=95.0).contains(&q));
        assert!((1.0..=10.0).contains(&c.trainingsstufe()));
        // load: a week of intensive units drives the load up, rest brings it down
        let p = c.squad()[0];
        c.plan = [5; 7];
        for _ in 0..7 { c.belastung_tag(); c.world.day += 1; }
        let hoch = c.world.players[p].ps.last;
        assert!(hoch > 40.0, "{hoch}");
        c.plan = [1; 7];
        for _ in 0..7 { c.belastung_tag(); c.world.day += 1; }
        assert!(c.world.players[p].ps.last < hoch);
        let ziel = if c.world.players[p].pos == "CF" { "GK" } else { "CF" };
        let tage = c.umschulen(p, ziel).unwrap();
        assert!(tage >= 60, "{tage}");
        // halfway he may play there now and then (B), at the end it is his position
        c.world.day += tage / 2 + 1;
        c.umschulung_tag();
        if c.world.players[p].pp.len() == 13 { assert!(c.world.players[p].pp[crate::pesdb::pos_index(ziel) as usize] >= 1); }
        c.world.day += tage;
        c.umschulung_tag();
        assert_eq!(c.world.players[p].pos, ziel);
        assert!(c.stab_bewerber().len() >= 5);
    }
}
