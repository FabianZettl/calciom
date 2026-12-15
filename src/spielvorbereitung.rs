//! The training week on the next opponent (Immersion idea 5, Fabian 15.12.): the day before the match the opponent
//! report looks at this week's plan. Sessions that answer the opponent's biggest strength (set pieces against a side
//! strong in the air, defensive work against pace on the wings …) and video analysis count; from `ab` of them the squad
//! goes in well prepared (team spirit, which works in the match) and the report says so; otherwise it names the sessions
//! that would have helped. Switch "spielvorbereitung"; numbers and the sessions per strength in gegner.toml [vorbereitung].
use crate::game::Career;

fn r(k: &str) -> f32 { crate::regeln::f("gegner", &format!("vorbereitung.{k}")) }

impl Career {
    /// The opponent's biggest strength against us, the sessions that answer it, and how many of them this week's plan has.
    pub fn spielvorbereitung(&self, g: usize) -> Option<(&'static str, Vec<String>, usize)> {
        let (bereich, _, _) = crate::taktik::schwaechen(&self.world, g, self.own).into_iter().find(|x| !x.1)?;
        let mut passend: Vec<String> = crate::regeln::wert("gegner", &format!("vorbereitung.einheiten.{bereich}")).as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect();
        passend.push(crate::id("videoanalyse").into());
        let n = self.wochenplan.tage.iter().flat_map(|t| t.slots.iter().flatten()).filter(|z| passend.contains(&z.einheit)).count();
        Some((bereich, passend, n))
    }
    /// The line for the opponent report (called with it, the day before the match); a well prepared week lifts team spirit.
    pub fn vorbereitung_zeile(&mut self, g: usize) -> Option<String> {
        if !self.feature("spielvorbereitung") { return None; } // roh
        let (bereich, passend, n) = self.spielvorbereitung(g)?;
        let gegner = self.world.clubs[g].name.clone();
        let wo = crate::taktik::bereich_wort(bereich);
        if n as f32 >= r(crate::id("ab")) {
            let tg = r(crate::id("teamgeist"));
            self.mensch.teamgeist = (self.mensch.teamgeist + tg).clamp(0.0, 100.0);
            let satz = crate::tf!("ui.vorb.gut", gegner, wo, n);
            self.grund(crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("charakter.teamgeist"), tg, &satz);
            return Some(satz);
        }
        let namen: Vec<&str> = passend.iter().take(2).map(|e| crate::trainingsplan::name(e)).collect();
        Some(crate::tf!("ui.vorb.tipp", gegner, wo, namen.join(crate::id(" / "))))
    }
}

#[cfg(test)]
mod tests {
    use crate::game::Career;
    use crate::trainingsplan::{Tag, Woche, Zelle};
    fn mit_staerke() -> (Career, usize, &'static str) {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        // the built-in world has no abilities: ours weak, everyone else strong
        let own = c.own as i32;
        for pl in c.world.players.iter_mut() { pl.attrs = vec![if pl.team == own { 50.0 } else { 80.0 }; 25]; }
        for g in 0..c.world.clubs.len() {
            if g == c.own { continue; }
            if let Some((b, _, _)) = c.spielvorbereitung(g) { return (c, g, b); }
        }
        panic!("no opponent with a strength over us");
    }
    #[test]
    fn passende_einheiten_zaehlen() {
        let (mut c, g, _) = mit_staerke();
        c.wochenplan = Woche::default();
        let tg = c.mensch.teamgeist;
        let tipp = c.vorbereitung_zeile(g).unwrap();
        assert_eq!(c.mensch.teamgeist, tg, "no preparation, no lift: {tipp}");
        let (_, passend, _) = c.spielvorbereitung(g).unwrap();
        let z = |e: &str| Some(Zelle { einheit: e.into(), stufe: 1 });
        c.wochenplan = Woche { tage: vec![Tag { typ: 0, slots: [z(&passend[0]), z("videoanalyse"), z("passspiel")] }] }; // roh
        assert_eq!(c.spielvorbereitung(g).unwrap().2, 2);
        let gut = c.vorbereitung_zeile(g).unwrap();
        assert!(c.mensch.teamgeist > tg && gut != tipp, "{gut}");
        c.set_feature("spielvorbereitung", false); // roh
        assert!(c.vorbereitung_zeile(g).is_none());
    }
}
