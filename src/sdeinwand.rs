//! The technical director speaks up (Immersion idea 13, Fabian 15.12.): when we open talks for a big signing that does not
//! fit the club, he says so: a fee far over the transfer budget, an older player at a club that builds for the long run,
//! a wage far over our frame at a saving club. We can pull out or go on; if the player signs anyway, the board notes
//! that we went past our own technical director. Switch "sd_einwand"; numbers in praesidium.toml [sd_einwand].
use crate::game::{Action, Career};

fn r(k: &str) -> f32 { crate::regeln::f("praesidium", &format!("sd_einwand.{k}")) }

impl Career {
    /// Why the technical director is against signing `p` for `ask` with a wage wish of `need`, if he is.
    fn sd_bedenken(&self, p: usize, ask: f64, need: f64) -> Option<String> {
        let pl = &self.world.players[p];
        let vision = self.vision();
        let schnitt = self.world.wage_bill(self.own) / self.squad().len().max(1) as f64;
        if ask > self.transfer_budget.max(0.0) * r("budget_faktor") as f64 {
            Some(crate::tf!("ui.sdw.teuer", pl.name.clone(), crate::world::money(ask), crate::world::money(self.transfer_budget.max(0.0))))
        } else if pl.age as f32 >= r("alter_ab") && (vision == crate::id("geduldig") || vision == crate::id("traditionell")) {
            Some(crate::tf!("ui.sdw.alt", pl.name.clone(), pl.age))
        } else if vision == crate::id("sparsam") && need > schnitt * r("lohn_faktor") as f64 {
            Some(crate::tf!("ui.sdw.lohn", pl.name.clone(), crate::world::money(need)))
        } else { None }
    }
    /// On new talks for a player of another club: the objection as a choice card.
    pub fn sd_einwand_pruefen(&mut self, p: usize, ask: f64, need: f64) {
        if !self.feature("sd_einwand") { return; } // roh
        let Some(grund) = self.sd_bedenken(p, ask, need) else { return };
        let id = self.world.players[p].id;
        if !self.sd_einwaende.contains(&id) { self.sd_einwaende.push(id); }
        let opts = vec![(crate::id("weiter").to_string(), crate::inhalt::t("ui.sdw.weiter").to_string()), (crate::id("zurueck").to_string(), crate::inhalt::t("ui.sdw.zurueck").to_string())];
        let titel = crate::tf!("ui.sdw.titel", self.world.players[p].name.clone());
        self.msg(2, crate::inhalt::t("ui.sd.absender"), &titel, &grund, Action::Wahl { art: crate::id("sdeinwand:").into(), bezug: vec![p], optionen: opts });
    }
    pub fn sd_einwand_antwort(&mut self, p: usize, key: &str) -> String {
        if key == "weiter" { return crate::inhalt::t("ui.sdw.weiter_ok").into(); } // roh
        let id = self.world.players[p].id;
        self.sd_einwaende.retain(|x| *x != id);
        self.negs.retain(|n| n.pid != p || n.stage >= 2 || n.renew || n.verkauf);
        crate::inhalt::t("ui.sdw.zurueck_ok").into()
    }
    /// A signing goes through: if the technical director was against it, the board takes note.
    pub fn sd_einwand_unterschrift(&mut self, p: usize) {
        let id = self.world.players[p].id;
        if !self.sd_einwaende.contains(&id) { return; }
        self.sd_einwaende.retain(|x| *x != id);
        let n = self.world.players[p].name.clone();
        self.klima(0.0, 0.0, -r(crate::id("vorstand")), &crate::tf!("ui.sdw.grund", n));
    }
}

#[cfg(test)]
mod tests {
    use crate::game::{Action, Career};
    #[test]
    fn einwand_zurueck_und_durchgesetzt() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let p = (0..c.world.players.len()).find(|&p| c.world.players[p].team >= 0 && c.world.players[p].team != c.own as i32).unwrap();
        c.transfer_budget = 0.0;
        c.sd_einwand_pruefen(p, 5_000_000.0, 0.0);
        assert!(matches!(&c.inbox[0].action, Action::Wahl { art, .. } if art.starts_with("sdeinwand")), "{}", c.inbox[0].title);
        c.sd_einwand_antwort(p, "zurueck"); // roh
        assert!(c.sd_einwaende.is_empty());
        c.sd_einwand_pruefen(p, 5_000_000.0, 0.0);
        let v = c.mensch.vorstand;
        c.sd_einwand_unterschrift(p);
        assert!(c.mensch.vorstand < v, "pushed through: the board notes it");
        let n = c.inbox.len();
        c.set_feature("sd_einwand", false); // roh
        c.sd_einwand_pruefen(p, 5_000_000.0, 0.0);
        assert_eq!(c.inbox.len(), n);
    }
}
