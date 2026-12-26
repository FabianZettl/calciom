//! How often players get hurt (Settings › Features, Discord 22.12.): Realistic, Normal, Reduced, Minimal, for the whole
//! world. Rates, days out and the factor per level: verletzungen.toml. Normal is the old behaviour to the last draw.
use crate::world::World;

/// The levels in the order of the setting (the saved number, the end of the text key "ui.verlh.…").
pub const VERLETZUNG_STUFEN: [u8; 4] = [3, 0, 1, 2];
fn v(k: &str) -> f32 { crate::regeln::f("verletzungen", k) } // roh

impl World {
    /// The factor of the chosen level: `spiel` or `training`.
    pub fn verletzung_faktor(&self, art: &str) -> f32 {
        crate::regeln::wert("verletzungen", &format!("stufen.{art}")).as_array().and_then(|a| a.get(self.verletzungen as usize)).and_then(|x| x.as_f64()).unwrap_or(1.0) as f32 // roh
    }
    /// Days out of a new injury in a match (`spiel`) or in training (`training`).
    pub fn verletzung_tage(&mut self, art: &str) -> u16 {
        let l = |k: &str| crate::mensch::arr("verletzungen", &format!("{art}.{k}")).iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect::<Vec<f32>>(); // roh
        let (tage, w) = (l("tage"), l("gewichte")); // roh
        tage[self.rng.weighted(&w).min(tage.len() - 1)] as u16
    }
    /// The training load that counts for the injury risk of a unit with the factor `inj` (game.rs unit_effect). Above 1
    /// the level adds the same for normal and intensive work; below it takes its share of everything.
    pub fn trainingsrisiko(&self, inj: f32) -> f32 {
        let f = self.verletzung_faktor("training"); // roh
        v("training.je_woche") / 6.0 * if f > 1.0 { inj + (f - 1.0) * inj.min(1.0) } else { inj * f }
    }
    /// AI clubs train without injuries on Normal; a level above gives them the extra risk of the own club (no draw otherwise).
    /// Medical level 1…5 of a club other than the own one (mysteini 26.12.): what a former club of the coach was left
    /// with, else its training centre (zentrum.rs: real values or the estimate from reputation and region) as stand-in.
    pub fn medizin_stufe(&self, club: usize) -> u8 {
        let c = self.erste_von(club).unwrap_or(club);
        match self.anlagen.get(&self.clubs[c].id) { Some(a) => a[4].max(1), None => crate::zentrum::stufe(self.zentrum_schaetzung(c).0) }
    }
    /// The injury factor of a club's medical side, 1 at the middle level (verletzungen.toml [medizin]); the own club
    /// by its facility, doctor, physio and the coach's medical value (Career::medizin_welt).
    pub fn medizin_risiko(&self, club: usize) -> f32 {
        if let Some((o, f)) = self.med_eigen { if self.erste_von(club).unwrap_or(club) == o { return f; } }
        (1.0 - v("medizin.je_stufe") * (self.medizin_stufe(club) as f32 - v("medizin.mitte"))).max(0.3) // roh
    }
    /// The same for a player, by his club (1 without one).
    pub fn medizin_risiko_von(&self, p: usize) -> f32 { let t = self.players[p].team; if t >= 0 && (t as usize) < self.clubs.len() { self.medizin_risiko(t as usize) } else { 1.0 } }
    pub fn ki_trainingsverletzungen(&mut self, own: usize) {
        let r = v("training.je_woche") / 6.0 * (self.verletzung_faktor("training") - 1.0) * v("stufen.ki_einheit"); // roh
        if r <= 0.0 { return; }
        for c in 0..self.clubs.len() {
            let l = &self.leagues[self.clubs[c].league];
            // summary leagues have no match injuries either
            if c == own || l.detail > 1 || l.beobachten { continue; }
            let m = self.medizin_risiko(c);
            for p in self.clubs[c].squad.clone() {
                if self.players[p].inj > 0 || self.players[p].youth != 0 || !self.rng.chance(r * 1.5 * m) || !self.rng.chance(self.anfaelligkeit(p) / 1.5) { continue; }
                let d = self.verletzung_tage("training"); // roh
                let e = (self.season, self.day, crate::world::injury_names(d)[0].to_string(), d);
                let pl = &mut self.players[p];
                pl.inj = d;
                pl.inj_name = e.2.clone();
                pl.profil.verletzungen.push(e);
                if pl.profil.verletzungen.len() > 30 { pl.profil.verletzungen.remove(0); }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Career;
    /// Injuries of 60 matches between two clubs, and the state of the dice afterwards.
    fn spiele(stufe: u8) -> (Vec<(usize, u16)>, u64) {
        let mut w = crate::world::testwelt(7);
        w.verletzungen = stufe;
        let mut out = vec![];
        for _ in 0..60 { out.extend(w.play(0, 1, 1, None, None).injuries); }
        (out, w.rng.0)
    }
    /// Normal: the numbers of before the setting, and no draw more.
    #[test]
    fn normal_ist_wie_bisher() {
        let mut w = crate::world::testwelt(7);
        assert_eq!((w.verletzungen, w.verletzung_faktor("spiel"), w.verletzung_faktor("training")), (0, 1.0, 1.0));
        for inj in [0.0f32, 0.4, 0.5, 0.8, 1.0, 2.5] { assert_eq!(w.trainingsrisiko(inj), 0.0015 / 6.0 * inj); }
        assert_eq!(v("spiel.je_spieler"), 0.02);
        let vorher = w.rng.0;
        w.ki_trainingsverletzungen(0);
        assert_eq!(w.rng.0, vorher);
        for (art, alt) in [("spiel", &[(3u16, 0.3f32), (7, 0.25), (14, 0.2), (28, 0.12), (56, 0.08), (120, 0.05)][..]), ("training", &[(3, 0.45), (7, 0.3), (14, 0.15), (28, 0.07), (60, 0.03)][..])] {
            let mut r = crate::world::Rng(w.rng.0);
            let g: Vec<f32> = alt.iter().map(|x| x.1).collect();
            for _ in 0..200 { assert_eq!(w.verletzung_tage(art), alt[r.weighted(&g)].0); }
        }
    }
    /// Fewer from level to level, in matches, in training, in overload and for AI clubs; never none.
    #[test]
    fn stufen_fallen() {
        let n: Vec<usize> = VERLETZUNG_STUFEN.iter().map(|&s| spiele(s).0.len()).collect();
        assert!(n.windows(2).all(|x| x[0] > x[1]) && n[3] > 0, "{n:?}");
        let mut w = crate::world::testwelt(7);
        w.ausdauer = Some(Default::default());
        for inj in [0.5, 1.0, 2.5] {
            let r: Vec<f32> = VERLETZUNG_STUFEN.iter().map(|&s| { w.verletzungen = s; w.trainingsrisiko(inj) }).collect();
            assert!(r.windows(2).all(|x| x[0] > x[1]) && r[3] > 0.0, "{r:?}");
        }
        let r: Vec<f32> = VERLETZUNG_STUFEN.iter().map(|&s| { w.verletzungen = s; w.ueberlastung_risiko(0, 60.0) }).collect();
        assert!(r.windows(2).all(|x| x[0] > x[1]) && r[3] > 0.0, "{r:?}");
        w.verletzungen = 3;
        assert!(w.ueberlastung_risiko(0, 20.0) <= crate::regeln::f("ausdauer", "ueberlastung.hoechstens"), "the cap holds on every level");
        for _ in 0..20 { w.ki_trainingsverletzungen(0); }
        assert!(w.players.iter().any(|p| p.inj > 0 && p.team > 0) && w.clubs[0].squad.iter().all(|&p| w.players[p].inj == 0));
    }
    /// A save from before the setting has no such field: it loads on Normal, and a chosen level is kept.
    #[test]
    fn alter_spielstand_normal() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.verletzungen = 2;
        let mut j = serde_json::to_value(&c).unwrap();
        let neu: Career = serde_json::from_value(j.clone()).unwrap();
        assert_eq!(neu.world.verletzungen, 2);
        j["world"].as_object_mut().unwrap().remove("verletzungen").unwrap();
        let alt: Career = serde_json::from_value(j).unwrap();
        assert_eq!(alt.world.verletzungen, 0);
    }
}
