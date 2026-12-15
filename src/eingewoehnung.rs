//! Settling in (Immersion idea 2, Fabian 15.12.): a signing from another country plays below his level at first. How long
//! it takes follows from what football people name: a new country, no compatriots in the squad, his age, how much home
//! means to him (the adviser's priority "home"); a mentor and compatriots speed it up week by week. The missing points
//! sit in the form bonus (world.rs form_zuschlag), so they work in the simulation and in FL27 alike. The assistant names
//! the reasons at the signing and says when he has arrived. Switch "eingewoehnung"; numbers in transfers.toml
//! [eingewoehnung].
use crate::game::{Action, Career};

fn r(k: &str) -> f32 { crate::regeln::f("transfers", &format!("eingewoehnung.{k}")) }

impl Career {
    fn landsleute(&self, p: usize) -> usize {
        let n = self.world.players[p].nat;
        self.squad().into_iter().filter(|&q| q != p && n != 0 && self.world.players[q].nat == n).count()
    }
    /// Weeks a new player needs and why (text keys; the ones that help end in "+"); none for a player of the league's country.
    pub fn eingewoehnung_lage(&self, p: usize) -> (f32, Vec<&'static str>) {
        let pl = &self.world.players[p];
        let land = self.world.land_nat(self.league());
        if pl.nat == 0 || land == 0 || pl.nat == land { return (0.0, vec![]); }
        let (mut w, mut g) = (r(crate::id("wochen")), vec![crate::id("ausland")]);
        if self.landsleute(p) > 0 { w *= r(crate::id("landsleute")); g.push(crate::id("landsleute+")); } else { w *= r(crate::id("allein")); g.push(crate::id("allein")); }
        if pl.age as f32 <= r("jung_bis") { w *= r(crate::id("jung")); g.push(crate::id("jung")); }
        if crate::berater::prioritaeten(pl)[5] >= r("heimat_ab") { w *= r(crate::id("heimat")); g.push(crate::id("heimat")); }
        (w.round().max(1.0), g)
    }
    /// A new player of the own squad starts settling in (called once at every signing).
    pub fn eingewoehnung_start(&mut self, p: usize) {
        if !self.feature("eingewoehnung") { return; } // roh
        let (wochen, gruende) = self.eingewoehnung_lage(p);
        if wochen <= 0.0 { return; }
        let malus = r(crate::id("malus"));
        let ps = &mut self.world.players[p].ps;
        (ps.eingew, ps.eingew_schritt) = (malus, malus / wochen);
        let name = self.world.players[p].name.clone();
        let warum = gruende.iter().map(|g| crate::inhalt::t(&format!("ui.eingew.g.{g}"))).collect::<Vec<_>>().join(", ");
        let text = crate::tf!(&self.vkey("ui.eingew.start", &name), name.clone(), format!("{wochen:.0}"), warum);
        self.grund(&name, crate::inhalt::t("ui.eingew.was"), -malus, &warum);
        self.msg(1, crate::inhalt::t("meldung.absender.co_trainer"), &crate::tf!("ui.eingew.start_titel", name), &text, Action::None);
        self.meldung_art(crate::pages::Art::Gespraech, vec![p]);
    }
    /// Weekly: every new player comes a step closer; a mentor and compatriots make the step bigger. Arrived: a word and morale.
    pub fn eingewoehnung_woche(&mut self) {
        for p in self.squad() {
            if self.world.players[p].ps.eingew <= 0.0 { continue; }
            let mut s = self.world.players[p].ps.eingew_schritt.max(0.05);
            if self.world.players[p].ps.mentor.is_some() { s *= r(crate::id("mentor")); }
            if self.landsleute(p) > 0 { s *= r("landsleute_schritt"); }
            let ps = &mut self.world.players[p].ps;
            ps.eingew = (ps.eingew - s).max(0.0);
            if ps.eingew > 0.0 { continue; }
            let name = self.world.players[p].name.clone();
            let text = crate::tf!(&self.vkey("ui.eingew.da", &name), name.clone());
            self.moral_wirkung(p, r("moral_angekommen"), 0, &text);
            self.msg(1, crate::inhalt::t("meldung.absender.co_trainer"), &crate::tf!("ui.eingew.da_titel", name), &text, Action::None);
            self.meldung_art(crate::pages::Art::Gespraech, vec![p]);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::game::Career;
    fn karriere() -> (Career, usize, u16) {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let land = c.world.land_nat(c.league());
        let land = if land == 0 { for &p in &c.squad() { c.world.players[p].nat = 1; } 1 } else { land };
        let p = c.squad()[3];
        (c, p, land)
    }
    #[test]
    fn auslaender_braucht_zeit_und_kommt_an() {
        let (mut c, p, land) = karriere();
        for &q in &c.squad() { c.world.players[q].nat = land; }
        c.world.players[p].nat = land + 7;
        c.world.players[p].age = 26;
        let (w, g) = c.eingewoehnung_lage(p);
        assert!(w >= 8.0 && g.contains(&"allein"), "{w} {g:?}"); // roh
        let vorher = crate::world::form_zuschlag(&c.world.players[p]);
        c.eingewoehnung_start(p);
        assert!(crate::world::form_zuschlag(&c.world.players[p]) < vorher, "plays below his level");
        assert!(c.inbox[0].body.contains(&c.world.players[p].name));
        // a compatriot in the squad: quicker
        let q = c.squad()[5];
        c.world.players[q].nat = land + 7;
        assert!(c.eingewoehnung_lage(p).0 < w);
        let mut wochen = 0;
        while c.world.players[p].ps.eingew > 0.0 && wochen < 30 { c.eingewoehnung_woche(); wochen += 1; }
        assert!(wochen < w as usize && wochen >= 2, "{wochen} weeks with a compatriot");
        assert!(c.inbox[0].title.contains(&c.world.players[p].name), "arrived");
    }
    #[test]
    fn landsmann_und_schalter() {
        let (mut c, p, land) = karriere();
        c.world.players[p].nat = land;
        assert_eq!(c.eingewoehnung_lage(p).0, 0.0, "a player of the country settles at once");
        c.world.players[p].nat = land + 3;
        c.set_feature("eingewoehnung", false); // roh
        c.eingewoehnung_start(p);
        assert_eq!(c.world.players[p].ps.eingew, 0.0);
    }
}
