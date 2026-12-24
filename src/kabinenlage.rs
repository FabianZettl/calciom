//! What the dressing room can really point to (Fabian 01.12.: too many rows and "I want to play" from day two, stories
//! without any ground). Every own competitive match is kept with minutes, starts and grades; from it come the reasons
//! for a row (only rivals for the same place), for a playing-time complaint (only after enough matches left out) and a
//! weekly message about form, training or the coach's own selection. Numbers: gespraeche.toml [lage].
use crate::game::*;
use crate::mensch::{cw, EGO, PROF};
use crate::world::{part_of, MatchResult};
use serde::{Deserialize, Serialize};

fn z(k: &str) -> f32 { crate::regeln::f("gespraeche", &format!("lage.{k}")) } // roh
fn n(k: &str) -> usize { z(k) as usize }

/// One player in one own competitive match (grade 0 = none).
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Einsatz { pub id: u32, pub min: u8, pub start: bool, pub note: f32 }
/// Who played, who could not (injured, banned), goals against.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Elf { pub abs: u32, pub el: Vec<Einsatz>, pub fehlt: Vec<u32>, pub gt: u8 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Anlass { Entscheidung, Leistung, Einsaetze }
/// The rival for the place and what speaks for the quarrel: starts of both in the last `n` common matches, grades.
#[derive(Clone, Debug)]
pub struct Rivale { pub q: usize, pub anlass: Anlass, pub n: usize, pub meine: usize, pub seine: usize, pub note: f32, pub seine_note: f32 }

/// The newest first.
type Log = Vec<Einsatz>;

fn schnitt(v: &[f32]) -> f32 { let v: Vec<f32> = v.iter().copied().filter(|x| *x > 0.0).collect(); if v.is_empty() { 0.0 } else { v.iter().sum::<f32>() / v.len() as f32 } }

impl Career {
    /// Who cannot play today, by id (before the match: bans are served in it).
    pub fn fehlende(&self) -> Vec<u32> { self.squad().into_iter().filter(|&p| !self.world.verfuegbar(p)).map(|p| self.world.players[p].id).collect() }
    /// Keep an own competitive match.
    pub fn elf_merken(&mut self, res: &MatchResult, fehlt: Vec<u32>) {
        let gt = if res.h == self.own { res.ag } else { res.hg };
        let el = res.minutes.iter().filter(|m| self.world.players[m.0].team == self.own as i32).map(|&(p, min)| Einsatz {
            id: self.world.players[p].id, min, note: res.ratings.iter().find(|r| r.0 == p).map_or(0.0, |r| r.1),
            start: !res.events.iter().any(|e| e.kind == 5 && e.pid2 == Some(p)),
        }).collect();
        let abs = self.abs();
        self.mensch.elfen.push(Elf { abs, el, fehlt, gt });
        let zu_viel = self.mensch.elfen.len().saturating_sub(n(crate::id("merken")));
        self.mensch.elfen.drain(..zu_viel);
    }
    /// His matches of this season, newest first: only those he was here and fit for.
    fn log(&self, p: usize) -> Log { self.log_gemeinsam(p, p).into_iter().map(|x| x.0).collect() }
    fn log_gemeinsam(&self, p: usize, q: usize) -> Vec<(Einsatz, Einsatz)> {
        let (a, b) = (&self.world.players[p], &self.world.players[q]);
        let ab = abs_day(self.world.season, 0).max(a.joined).max(b.joined);
        let von = |e: &Elf, id: u32| e.el.iter().find(|x| x.id == id).cloned().unwrap_or(Einsatz { id, ..Default::default() });
        self.mensch.elfen.iter().rev().filter(|e| e.abs >= ab && !e.fehlt.contains(&a.id) && !e.fehlt.contains(&b.id)).map(|e| (von(e, a.id), von(e, b.id))).collect()
    }
    /// The season is far enough to judge playing time at all (driver of the mood).
    pub fn spielzeit_messbar(&self, p: usize) -> bool { self.log(p).len() >= n("messbar_ab") }
    /// Matches in a row he was fit for and did not play.
    pub fn bank_serie(&self, p: usize) -> usize { self.log(p).iter().take_while(|x| x.min == 0).count() }
    pub fn einsatz_anteil(&self, p: usize) -> f32 {
        let l: Vec<f32> = self.log(p).iter().take(n(crate::id("fenster"))).map(|x| x.min as f32 / 90.0).collect();
        if l.is_empty() { 1.0 } else { (l.iter().sum::<f32>() / l.len() as f32).min(1.0) }
    }
    /// The weakest of those who usually start in his part of the team.
    fn schwaechster_stamm(&self, p: usize) -> Option<f32> {
        let teil = part_of(&self.world.players[p].pos);
        self.squad().into_iter().filter(|&q| q != p && part_of(&self.world.players[q].pos) == teil).filter(|&q| { let l = self.log(q); let k = l.len().min(n(crate::id("fenster"))); k > 0 && l[..k].iter().filter(|x| x.start).count() * 2 >= k })
            .map(|q| self.world.players[q].ovr).min_by(|a, b| a.total_cmp(b))
    }
    /// Does a wish for more playing time have a ground? Enough matches, left out long enough for his standing, good
    /// enough for the place and no poor grades when he did play.
    pub fn spielzeit_grund(&self, p: usize) -> bool {
        let pl = &self.world.players[p];
        if pl.youth > 0 || !self.world.verfuegbar(p) || self.spielfrei() { return false; }
        let l = self.log(p);
        if l.len() < n("spiele_ab") { return false; }
        let (bank, abstand) = if pl.pos == "GK" { (n("bank_tw"), z("abstand_tw")) } else if pl.ps.rolle <= 3 { (n("bank_stamm"), z("abstand_stamm")) } else if pl.ps.rolle == 4 { (n("bank_rotation"), z("abstand_rotation")) } else { (n("bank_rand"), z("abstand_rand")) }; // roh
        if l.iter().take_while(|x| x.min == 0).count() < bank { return false; }
        let note = schnitt(&l.iter().map(|x| x.note).filter(|x| *x > 0.0).take(5).collect::<Vec<_>>());
        (note == 0.0 || note >= z("note_ab")) && self.schwaechster_stamm(p).is_some_and(|s| pl.ovr + abstand >= s)
    }
    /// The rival who has the place he claims: the same position only (Fabian 01.12.), with numbers behind it.
    pub fn platzrivale(&self, p: usize) -> Option<Rivale> {
        let pl = &self.world.players[p];
        if pl.youth > 0 || !self.world.verfuegbar(p) || self.spielfrei() || self.log(p).len() < n("spiele_ab") { return None; }
        let k = n("rivale_spiele");
        let mut gefunden: Vec<(usize, Rivale)> = vec![];
        for q in self.squad() {
            let r = &self.world.players[q];
            if q == p || r.youth > 0 || r.pos != pl.pos || pl.ovr + z("rivale_staerke") < r.ovr { continue; }
            let l = self.log_gemeinsam(p, q);
            if l.len() < k { continue; }
            let (neu, alt) = (&l[..k], &l[k..]);
            let (meine, seine) = (neu.iter().filter(|x| x.0.start).count(), neu.iter().filter(|x| x.1.start).count());
            if seine < meine + n("rivale_mehr") { continue; }
            let note = schnitt(&l.iter().map(|x| x.0.note).collect::<Vec<_>>());
            let seine_note = schnitt(&neu.iter().map(|x| x.1.note).collect::<Vec<_>>());
            let vorher = alt.iter().take(4).filter(|x| x.0.start).count();
            let anlass = if vorher >= 3 && meine == 0 { Anlass::Entscheidung } else if seine_note > 0.0 && note >= seine_note + z("rivale_note") { Anlass::Leistung } else { Anlass::Einsaetze };
            gefunden.push((seine - meine, Rivale { q, anlass, n: k, meine, seine, note, seine_note }));
        }
        gefunden.sort_by_key(|x| std::cmp::Reverse(x.0));
        gefunden.into_iter().next().map(|x| x.1)
    }
    /// The ground of the quarrel with the real numbers, as a sentence of its own.
    pub fn rivale_text(&mut self, p: usize, r: &Rivale) -> String {
        let (a, b) = (self.world.players[p].name.clone(), self.world.players[r.q].name.clone());
        let basis = match r.anlass { Anlass::Entscheidung => "ui.lage.streit.entscheidung", Anlass::Leistung => "ui.lage.streit.leistung", Anlass::Einsaetze => "ui.lage.streit.einsatz" };
        let key = self.vkey(basis, &format!("{}{}", self.world.players[p].id, self.abs()));
        crate::tf!(&key, a, b, r.n, r.meine, r.seine, format!("{:.1}", r.note), format!("{:.1}", r.seine_note))
    }

    // ------------------------------------------------------------ form, training, selection
    /// Weekly: at most one message the week really gave: the coach's selection, a run of grades, the training.
    pub fn leistung_woche(&mut self) {
        if !self.feature("gespraeche") || self.fired || self.spielfrei() || crate::date::weekday(self.world.day) != 2 { return; } // roh
        let abs = self.abs();
        let gesagt = |c: &Career, art: &str| c.mensch.story_erzaehlt.iter().filter(|x| x.0 == format!("lm:{art}")).map(|x| x.1).max(); // roh
        let mut kand: Vec<(u32, &'static str, usize, Vec<String>)> = vec![];
        for p in self.squad() {
            let pl = &self.world.players[p];
            if pl.youth > 0 || self.mensch.story_erzaehlt.iter().any(|x| x.0.starts_with("lm:") && x.2 == pl.id && abs < x.1 + z("ruhe_spieler") as u32) { continue; } // roh
            let l = self.log(p);
            for (art, werte) in self.leistung_arten(p, &l) {
                // the kind told longest ago comes first, so the weeks differ
                let g = gesagt(self, art);
                if g.is_some_and(|g| abs < g + z("ruhe_art") as u32) { continue; }
                kand.push((g.unwrap_or(0), art, p, werte));
            }
        }
        kand.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then_with(|| zufall_spieler(self, b.2).total_cmp(&zufall_spieler(self, a.2))));
        let Some((_, art, p, werte)) = kand.into_iter().next() else { return };
        self.leistung_melden(art, p, &werte);
    }
    /// What can be said about him right now: kind and the numbers of the text after his name.
    fn leistung_arten(&self, p: usize, l: &Log) -> Vec<(&'static str, Vec<String>)> {
        let pl = &self.world.players[p];
        let mut aus: Vec<(&'static str, Vec<String>)> = vec![];
        let start = |x: &Einsatz| x.start && x.min > 0;
        let note = |v: &[Einsatz]| schnitt(&v.iter().map(|x| x.note).collect::<Vec<_>>());
        if l.len() >= 6 && self.world.verfuegbar(p) {
            // the coach's decision: out of the side after a run of starts
            if l[0].min == 0 && l[1].min == 0 && l[2..6].iter().filter(|x| start(x)).count() >= 3 {
                aus.push((if cw(pl, PROF) >= cw(pl, EGO) { "verdraengt_profi" } else { "verdraengt_ego" }, vec!["2".into()])); // roh
            }
            // the decision paid off: in from the bench, two good matches
            if start(&l[0]) && start(&l[1]) && l[2..6].iter().all(|x| !start(x)) && note(&l[..2]) >= z("note_belohnt") { aus.push(("belohnt", vec![format!("{:.1}", note(&l[..2]))])); } // roh
            // kept in the side after a poor match and answered
            if start(&l[0]) && start(&l[1]) && l[1].note > 0.0 && l[1].note <= z("note_patzer") && l[0].note >= z("note_belohnt") { aus.push(("vertrauen", vec![format!("{:.1}", l[1].note), format!("{:.1}", l[0].note)])); } // roh
            if l[..4].iter().all(|x| start(x) && x.note > 0.0) && note(&l[..4]) >= z("note_serie") { aus.push(("serie", vec![format!("{:.1}", note(&l[..4]))])); } // roh
            if l[..4].iter().all(|x| start(x) && x.note > 0.0) && note(&l[..4]) <= z("note_tief") { aus.push(("tief", vec![format!("{:.1}", note(&l[..4]))])); } // roh
            // three clean sheets with him at the back
            let letzte: Vec<&Elf> = self.mensch.elfen.iter().rev().take(3).collect();
            if part_of(&pl.pos) <= 1 && letzte.len() == 3 && letzte.iter().all(|e| e.gt == 0) && l[..3].iter().all(start) { aus.push(("zu_null", vec!["3".into()])); } // roh
        }
        // the training: the group of abilities that moved most in the last four weeks
        let wochen = &pl.ent.verlauf;
        if wochen.len() >= 4 {
            let summe: Vec<f32> = (0..5).map(|g| wochen.iter().rev().take(4).map(|w| w.gruppen[g]).sum()).collect();
            let wort = |g: usize| crate::inhalt::t(&format!("ui.ent.gruppe.{}", crate::entwicklung::GRUPPEN[g])).to_string();
            let (hoch, tief) = (0..5).fold((0, 0), |a, g| (if summe[g] > summe[a.0] { g } else { a.0 }, if summe[g] < summe[a.1] { g } else { a.1 }));
            if summe[hoch] >= z("training_plus") && pl.inj == 0 { aus.push(("training_plus", vec![wort(hoch), format!("{:+.1}", summe[hoch])])); } // roh
            if summe[tief] <= -z("training_minus") && pl.inj == 0 && (pl.age as f32) < z("training_alter") { aus.push(("training_minus", vec![wort(tief), format!("{:+.1}", summe[tief])])); } // roh
        }
        aus
    }
    fn leistung_melden(&mut self, art: &str, p: usize, werte: &[String]) {
        let abs = self.abs();
        let id = self.world.players[p].id;
        self.mensch.story_erzaehlt.push((format!("lm:{art}"), abs, id)); // roh
        let name = self.world.players[p].name.clone();
        let key = self.vkey(&format!("ui.lage.{art}.text"), &format!("{id}{abs}"));
        let w = |i: usize| werte.get(i).cloned().unwrap_or_default();
        let text = crate::tf!(&key, name.clone(), w(0), w(1));
        let titel = crate::tf!(&format!("ui.lage.{art}.titel"), name.clone());
        let (moral, form) = (z(&format!("moral.{art}")), z(&format!("form.{art}")));
        if moral != 0.0 { self.moral_wirkung(p, moral, 0, &titel); }
        if form != 0.0 { let pl = &mut self.world.players[p]; pl.form = (pl.form + form).clamp(-3.0, 3.0); }
        let folge = crate::tf!("ui.pool.wirkung", format!("{moral:+.0}"), format!("{form:+.1}"));
        let co = crate::tf!("ui.pool.von_co", self.co_name.clone());
        self.msg(1, &co, &titel, &format!("{text} {folge}"), Action::None);
    }
}
fn zufall_spieler(c: &Career, p: usize) -> f32 { crate::mensch::zufall(&["lage", &c.world.players[p].id.to_string(), &c.abs().to_string(), &c.salz]) } // roh

#[cfg(test)]
mod tests {
    use super::*;
    /// A season's start with `k` matches: `oben` always starts, `unten` never plays.
    fn lage(k: u32) -> (Career, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.psyche_an();
        c.world.day = 120;
        let sq = c.squad();
        let cb: Vec<usize> = sq.iter().copied().filter(|&p| c.world.players[p].pos == "CB" && c.world.players[p].youth == 0).collect();
        let (oben, unten) = (cb[0], cb[1]);
        for &p in &cb { c.world.players[p].ovr = 78.0; c.world.players[p].inj = 0; c.world.players[p].susp = 0; }
        c.world.players[unten].ps.rolle = 3;
        let e = |c: &Career, p: usize, note: f32| Einsatz { id: c.world.players[p].id, min: 90, start: true, note };
        for d in 0..k { let el = vec![e(&c, oben, 6.4)]; let abs = c.abs() - k + d; c.mensch.elfen.push(Elf { abs, el, fehlt: vec![], gt: 1 }); }
        (c, oben, unten)
    }
    #[test]
    fn klage_und_streit_nur_mit_grund() {
        let (c, oben, unten) = lage(0);
        assert!(c.platzrivale(unten).is_none() && !c.spielzeit_grund(unten), "nothing before the first matches");
        let (c, _, unten) = lage(5);
        assert!(c.platzrivale(unten).is_none() && !c.spielzeit_grund(unten) && c.pool_kontext(unten).0["einsatz"] == 1.0, "five matches are not enough");
        let (mut c, _, unten) = lage(10);
        assert!(c.spielzeit_grund(unten), "ten matches without a minute");
        let r = c.platzrivale(unten).expect("the one who has the place");
        assert_eq!((c.world.players[r.q].pos.as_str(), r.meine, r.seine), ("CB", 0, r.n));
        assert!(c.platzrivale(oben).is_none(), "the starter has nothing to quarrel about");
        assert!(c.rivale_text(unten, &r).contains(&c.world.players[unten].name));
        // injured all the time: those matches do not count
        let id = c.world.players[unten].id;
        for e in c.mensch.elfen.iter_mut() { e.fehlt.push(id); }
        assert!(!c.spielzeit_grund(unten) && c.platzrivale(unten).is_none());
        // a new season starts from nothing
        let (mut c, _, unten) = lage(10);
        c.world.season += 1;
        assert!(!c.spielzeit_grund(unten) && !c.spielzeit_messbar(unten));
        // far too weak for the place
        let (mut c, _, unten) = lage(10);
        c.world.players[unten].ovr = 60.0;
        assert!(!c.spielzeit_grund(unten) && c.platzrivale(unten).is_none());
    }
    #[test]
    fn entscheidung_des_trainers_wird_gemeldet() {
        let (mut c, oben, _) = lage(10);
        for e in c.mensch.elfen.iter_mut().rev().take(2) { e.el.clear(); }
        let l = c.log(oben);
        assert!(c.leistung_arten(oben, &l).iter().any(|x| x.0.starts_with("verdraengt")));
        for art in ["verdraengt_profi", "verdraengt_ego", "belohnt", "vertrauen", "serie", "tief", "zu_null", "training_plus", "training_minus"] {
            c.leistung_melden(art, oben, &["A".into(), "B".into()]);
            let m = c.inbox.iter().max_by_key(|m| m.id).unwrap();
            assert!(m.title.contains(&c.world.players[oben].name) && !m.body.contains('%') && m.body.len() > 40, "{art}: {}", m.body);
        }
    }
}
