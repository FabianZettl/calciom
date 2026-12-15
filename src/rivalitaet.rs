//! Rivalries that grow from the own history (Immersion idea 3, Fabian 15.12.): the fixed derbies stay as they are; on
//! top every opponent gathers heat from what really happened between us: a cup final, a red card, a heavy result, a
//! title race to the last matchday. From `ab` on the next match against him counts like a derby (pre-match talk, fans)
//! and the talk names the reason. The heat halves every summer. Switch "rivalitaet"; numbers in praesidium.toml
//! [rivalitaet] (beside the fans' expectations they act on).
use crate::game::Career;
use crate::world::MatchResult;
use serde::{Deserialize, Serialize};

fn r(k: &str) -> f32 { crate::regeln::f("praesidium", &format!("rivalitaet.{k}")) }

/// One opponent's heat with the latest reason (a text key) and its season.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Rivale { pub verein: usize, pub hitze: f32, pub grund: String, pub saison: u32 }

impl Career {
    /// The rivalry with `g`, if it is hot enough to count (never for a real derby: that one counts anyway).
    pub fn rivale_verein(&self, g: usize) -> Option<&Rivale> {
        if !self.feature("rivalitaet") || crate::game::is_derby(&self.club().name, &self.world.clubs[g].name).is_some() { return None; } // roh
        self.rivalen.iter().find(|x| x.verein == g && x.hitze >= r(crate::id("ab")))
    }
    /// The sentence before a match against a rival: what happened and when.
    pub fn rivalitaet_satz(&self, g: usize) -> Option<String> {
        let x = self.rivale_verein(g)?;
        Some(crate::tf!(&format!("ui.rival.satz.{}", x.grund), self.world.clubs[g].name.clone(), crate::date::season_label(x.saison)))
    }
    fn rivalitaet_dazu(&mut self, g: usize, punkte: f32, grund: &str) {
        let war = self.rivale_verein(g).is_some();
        let saison = self.world.season;
        match self.rivalen.iter_mut().find(|x| x.verein == g) {
            Some(x) => { x.hitze += punkte; x.grund = grund.into(); x.saison = saison; }
            None => self.rivalen.push(Rivale { verein: g, hitze: punkte, grund: grund.into(), saison }),
        }
        if !war && self.rivale_verein(g).is_some() {
            let (n, ich) = (self.world.clubs[g].name.clone(), self.club().name.clone());
            let text = crate::tf!(&format!("ui.rival.neu.{grund}"), ich.clone(), n.clone());
            self.news(&crate::tf!("ui.rival.neu_titel", ich, n), &text);
        }
    }
    /// After an own competitive match: red cards, a heavy result, a final. `finale`: Some(won) when it decided a cup.
    pub fn rivalitaet_nach_spiel(&mut self, res: &MatchResult, opp: usize, gf: u8, ga: u8, finale: Option<bool>) {
        if !self.feature("rivalitaet") || crate::game::is_derby(&self.club().name, &self.world.clubs[opp].name).is_some() { return; } // roh
        if let Some(sieg) = finale { self.rivalitaet_dazu(opp, if sieg { r("finale_sieg") } else { r("finale") }, if sieg { "finale_sieg" } else { "finale" }); } // roh
        if gf.abs_diff(ga) as f32 >= r("hoch_ab") { self.rivalitaet_dazu(opp, r("hoch"), if gf > ga { "hoch_sieg" } else { "hoch" }); } // roh
        let rot = res.events.iter().filter(|e| e.kind == 3).count();
        if rot > 0 { self.rivalitaet_dazu(opp, r(crate::id("rot")) * rot as f32, crate::id("rot")); }
    }
    /// At the end of a league season: a title race to the end (the two at the top, at most `titel_abstand` points apart,
    /// one of them us) adds heat; then every rivalry cools down.
    pub fn rivalitaet_saisonende(&mut self, table: &[crate::world::Row]) {
        if !self.feature("rivalitaet") { return; } // roh
        if table.len() >= 2 && (table[0].club == self.own || table[1].club == self.own) && (table[0].pts - table[1].pts) as f32 <= r("titel_abstand") {
            let g = if table[0].club == self.own { table[1].club } else { table[0].club };
            if crate::game::is_derby(&self.club().name, &self.world.clubs[g].name).is_none() { self.rivalitaet_dazu(g, r(crate::id("titelrennen")), crate::id("titelrennen")); }
        }
        for x in self.rivalen.iter_mut() { x.hitze *= r(crate::id("abkuehlen")); }
        self.rivalen.retain(|x| x.hitze >= r(crate::id("vergessen")));
    }
}

#[cfg(test)]
mod tests {
    use crate::game::Career;
    use crate::world::{MatchEvent, MatchResult, Row};
    fn gegner(c: &Career) -> usize { (0..c.world.clubs.len()).find(|&g| g != c.own && crate::game::is_derby(&c.club().name, &c.world.clubs[g].name).is_none()).unwrap() }
    #[test]
    fn finale_und_rote_karte_machen_rivalen() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let g = gegner(&c);
        let res = MatchResult { h: c.own, a: g, ..Default::default() };
        c.rivalitaet_nach_spiel(&res, g, 1, 2, None);
        assert!(c.rivale_verein(g).is_none(), "an ordinary defeat is no rivalry");
        c.rivalitaet_nach_spiel(&res, g, 1, 2, Some(false));
        let s = c.rivalitaet_satz(g).expect("a lost final");
        assert!(s.contains(&c.world.clubs[g].name), "{s}");
        // a summer cools it down, a second one more
        c.rivalitaet_saisonende(&[]);
        c.rivalitaet_saisonende(&[]);
        assert!(c.rivale_verein(g).is_none());
        let rot = MatchResult { events: vec![MatchEvent { kind: 3, ..Default::default() }; 2], ..res.clone() };
        c.rivalitaet_nach_spiel(&rot, g, 0, 4, None);
        assert!(c.rivale_verein(g).is_some(), "two reds and a 0:4");
        c.set_feature("rivalitaet", false); // roh
        assert!(c.rivale_verein(g).is_none());
    }
    #[test]
    fn titelrennen() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let g = gegner(&c);
        let zeile = |club: usize, pts: i32| Row { club, p: 34, w: 0, d: 0, l: 0, gf: 0, ga: 0, pts, form: vec![] };
        c.rivalitaet_saisonende(&[zeile(g, 80), zeile(c.own, 78)]);
        assert!(c.rivalen.iter().any(|x| x.verein == g && x.grund == "titelrennen"), "{:?}", c.rivalen); // roh
        let n = c.rivalen.len();
        c.rivalitaet_saisonende(&[zeile(g, 90), zeile(c.own, 70)]);
        assert!(c.rivalen.len() <= n, "a runaway title is no race");
    }
}
