//! Stories from what FL27 measured (Immersion idea 1, Fabian 15.12.): after an own match played in FL27 the assistant
//! names the hardest worker and, when one fell far behind, the one who ran least. The hardest worker gains morale and an
//! occasion for his development; the other is only named. Nothing for a simulated match (no values), nothing without
//! the features "fl27_werte" and "laufarbeit". Numbers in assets/regeln/live_spiel.toml [laufarbeit].
use crate::game::{Action, Career};
use crate::world::MatchResult;

fn r(k: &str) -> f32 { crate::regeln::f("live_spiel", &format!("laufarbeit.{k}")) }

impl Career {
    /// Outfield players of the own side with a distance share (per cent of the match average) and their km, if read.
    fn laeufer(&self, res: &MatchResult) -> Vec<(usize, f32, Option<f32>)> {
        let Some(w) = &res.fl27 else { return vec![] };
        let wir = (res.a == self.own) as u8;
        w.spieler.iter().filter(|x| x.side == wir && x.minuten as f32 >= r("ab_minuten") && self.world.players.get(x.p).is_some_and(|pl| pl.pos != "GK")) // roh
            .filter_map(|x| x.lauf.map(|l| (x.p, l, x.km))).collect()
    }
    /// The assistant's word on the running after an own FL27 match (called once per own match).
    pub fn laufarbeit(&mut self, res: &MatchResult) {
        if !self.feature("fl27_werte") || !self.feature("laufarbeit") { return; } // roh
        let v = self.laeufer(res);
        if v.len() < r("mindestens_spieler") as usize { return; }
        let top = *v.iter().max_by(|a, b| a.1.total_cmp(&b.1)).expect("not empty");
        let low = *v.iter().min_by(|a, b| a.1.total_cmp(&b.1)).expect("not empty");
        if top.1 < r("fleiss_ab") { return; }
        let name = self.world.players[top.0].name.clone();
        let wie = match top.2 { Some(km) => crate::tf!("ui.lauf.km", crate::fl27werte::dez1(km)), None => crate::tf!("ui.lauf.anteil", format!("{:.0}", top.1 - 100.0)) };
        let salz = format!("{}:{}", self.abs(), top.0);
        let mut body = crate::tf!(&self.vkey("ui.lauf.lob", &salz), name, wie);
        if low.1 <= r("wenig_bis") && low.0 != top.0 {
            body = format!("{body} {}", crate::tf!(&self.vkey("ui.lauf.wenig", &salz), self.world.players[low.0].name, format!("{:.0}", 100.0 - low.1)));
        }
        let grund = crate::tf!("ui.lauf.grund", wie);
        self.moral_wirkung(top.0, r(crate::id("moral")), 0, &grund);
        self.anlass(top.0, crate::id("laufarbeit"), 1.0);
        self.msg(1, crate::inhalt::t("meldung.absender.co_trainer"), &crate::tf!("ui.lauf.titel", name), &body, Action::None);
        self.meldung_art(crate::pages::Art::Spiel, vec![top.0]);
    }
}

#[cfg(test)]
mod tests {
    use crate::fl27werte::{SpielWerte, SpielerWerte};
    use crate::game::Career;
    use crate::world::MatchResult;

    fn spiel(c: &Career, lauf: &[f32]) -> MatchResult {
        let feld: Vec<usize> = c.world.clubs[c.own].squad.iter().copied().filter(|&p| c.world.players[p].pos != "GK").take(lauf.len()).collect(); // roh
        let spieler = feld.iter().zip(lauf).map(|(&p, &l)| SpielerWerte { p, side: 0, minuten: 90, lauf: Some(l), km: Some(l / 10.0), ..Default::default() }).collect();
        MatchResult { h: c.own, a: c.own + 1, fl27: Some(Box::new(SpielWerte { spieler, ..Default::default() })), ..Default::default() }
    }
    #[test]
    fn fleissigster_wird_gelobt() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let res = spiel(&c, &[100.0, 98.0, 120.0, 101.0, 99.0, 70.0, 102.0]);
        let (top, low) = (res.fl27.as_ref().unwrap().spieler[2].p, res.fl27.as_ref().unwrap().spieler[5].p);
        let n = c.inbox.len();
        c.laufarbeit(&res);
        assert_eq!(c.inbox.len(), n + 1);
        let m = &c.inbox[0];
        assert!(m.title.contains(&c.world.players[top].name) && m.body.contains(&c.world.players[low].name), "{} / {}", m.title, m.body);
        assert!(c.world.players[top].ps.gespr.iter().any(|g| g.1 > 0.0), "morale from the work");
        assert!(c.world.players[top].ent.anlaesse.iter().any(|a| a.0 == "laufarbeit")); // roh
    }
    #[test]
    fn nichts_ohne_werte_oder_schalter() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let n = c.inbox.len();
        c.laufarbeit(&spiel(&c, &[100.0, 101.0, 99.0, 100.0, 102.0, 98.0]));
        assert_eq!(c.inbox.len(), n, "nobody stood out");
        c.laufarbeit(&MatchResult { h: c.own, ..Default::default() });
        assert_eq!(c.inbox.len(), n, "simulated match");
        c.set_feature("laufarbeit", false); // roh
        c.laufarbeit(&spiel(&c, &[100.0, 98.0, 125.0, 101.0, 99.0, 70.0]));
        assert_eq!(c.inbox.len(), n, "switched off");
    }
}
