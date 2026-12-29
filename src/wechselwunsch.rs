//! Players who act on their future (Fabian 29.11., Reddit feedback: "players can demand transfers, set a deadline where
//! they want their contract renewed"): a key player with a short contract sets a deadline for a new offer, and a
//! player answers an offer for him in his own words when he clearly wants to go or to stay.
use crate::game::{Action, Career};
use crate::inhalt::t;

fn r(k: &str) -> f32 { crate::regeln::f("transfers", &format!("forderungen.{k}")) } // roh

impl Career {
    /// Weekly: one key player whose contract runs out within a year asks for clarity by a deadline (one ask per contract).
    pub fn vertragsfristen_woche(&mut self) {
        self.wm_woche();
        let abs = self.abs();
        let level = self.club().level;
        let woche = (crate::date::seit_start(abs) / 7).to_string();
        let kand: Vec<usize> = self.squad().into_iter().filter(|&p| {
            let pl = &self.world.players[p];
            let rest = self.monate_rest(p);
            pl.youth == 0 && !pl.listed && !pl.ps.wunsch && rest > 1.0 && rest <= r("frist_ab_monaten") && pl.ovr >= level - r("frist_staerke_unter")
                && !self.vfristen.iter().any(|x| x.0 == pl.id && x.2 == pl.contract_end) && !self.negs.iter().any(|n| n.pid == p && n.stage < 2) && self.fragt_nach_vertrag(p)
        }).collect();
        for p in kand {
            if crate::mensch::zufall(&["vfrist", &self.world.players[p].id.to_string(), &woche]) >= r("frist_chance_woche") { continue; } // roh
            let pl = &self.world.players[p];
            let bis = abs + r("frist_tage") as u32;
            let (id, ende, n) = (pl.id, pl.contract_end, pl.name.clone());
            self.vfristen.push((id, bis, ende));
            let d = self.world.day + r("frist_tage") as u32;
            let datum = crate::date::long(self.world.season + d / crate::date::SEASON_DAYS, d % crate::date::SEASON_DAYS);
            let opts = vec![(crate::id("verhandeln").to_string(), t("ui.vfrist.verhandeln").to_string()), (crate::id("spaeter").to_string(), t("ui.vfrist.spaeter").to_string())];
            let monate = format!("{:.0}", self.monate_rest(p));
            self.msg(1, &n, &crate::tf!("ui.vfrist.titel", n.clone()), &crate::tf!("ui.vfrist.text", n, monate, datum), Action::Wahl { art: crate::id("vfrist").into(), bezug: vec![p], optionen: opts });
            break;
        }
    }
    /// Daily: a deadline passed without a new contract: he will not talk about extending for a while and looks around.
    pub fn vertragsfristen_tag(&mut self) {
        self.wm_tag();
        let abs = self.abs();
        let faellig: Vec<(u32, u32)> = self.vfristen.iter().filter(|x| x.1 == abs).map(|x| (x.0, x.2)).collect();
        for (id, ende) in faellig {
            let Some(p) = self.pid(id) else { continue };
            if self.world.players[p].contract_end != ende { continue; } // extended in time
            self.mensch.neg_sperre.retain(|x| x.0 != p);
            self.mensch.neg_sperre.push((p, abs + r("sperre_tage") as u32));
            let pl = &mut self.world.players[p];
            pl.ps.wb = (pl.ps.wb + r("wechselbereitschaft_plus")).min(100.0);
            let n = pl.name.clone();
            self.moral_wirkung(p, -r("moral_minus"), 0, &crate::tf!("ui.vfrist.abgelaufen.titel", n.clone()));
            self.msg(1, &n, &crate::tf!("ui.vfrist.abgelaufen.titel", n.clone()), &crate::tf!("ui.vfrist.abgelaufen.text", n), Action::None);
        }
        self.vfristen.retain(|x| abs <= x.1 + 400);
    }
    /// The answer to a deadline: talks now, or later (the deadline stays).
    pub fn vfrist_antwort(&mut self, p: usize, key: &str) -> String {
        if self.world.players[p].team != self.own as i32 { return t("ui.mensch.er_ist_nicht_mehr_bei").into(); }
        if key != crate::id("verhandeln") { return t("ui.vfrist.spaeter_antwort").into(); }
        match self.open_neg(p) { Ok(_) => t("ui.mensch.die_verhandlung_steht_unter_verhandlunge").into(), Err(e) => e }
    }
    /// An offer for one of ours came in: a key player who clearly wants the move (or clearly wants to stay) says so himself.
    pub fn angebot_reaktion(&mut self, p: usize, kaeufer: usize) {
        let pl = &self.world.players[p];
        if pl.youth > 0 || pl.ovr < self.club().level - r("frist_staerke_unter") { return; }
        let hl = self.haltung(p, kaeufer);
        if hl.stufe != 0 && hl.stufe != 4 { return; }
        let (n, cn) = (pl.name.clone(), self.world.clubs[kaeufer].name.clone());
        let text = self.haltung_text(p, kaeufer);
        self.msg(1, &n, &crate::tf!(if hl.stufe == 0 { "ui.angebot.reaktion.will" } else { "ui.angebot.reaktion.bleibt" }, n.clone(), cn), &text, Action::None);
    }
}

#[cfg(test)]
mod tests {
    use crate::game::{Action, Career};
    #[test]
    fn nicht_nach_vertrag_fragen_als_neuzugang() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let p = c.squad()[0];
        c.world.season = 2;
        c.world.players[p].contract_end = 4;
        c.world.players[p].joined = c.abs();
        assert!(!c.fragt_nach_vertrag(p));
        c.world.players[p].joined = 0;
        assert!(c.fragt_nach_vertrag(p));
        c.world.players[p].ps.verlaengert = c.abs() - 100;
        assert!(!c.fragt_nach_vertrag(p));
        c.world.players[p].contract_end = 1; // ends in a few months
        assert!(c.fragt_nach_vertrag(p) == (c.monate_rest(p) <= 6.0));
    }
    #[test]
    fn frist_fuer_den_vertrag() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let p = c.squad()[0];
        let s = c.world.season;
        c.world.players[p].contract_end = s; // runs out this season
        c.world.players[p].ovr = c.club().level + 5.0;
        for _ in 0..40 { c.vertragsfristen_woche(); c.world.day += 7; if !c.vfristen.is_empty() { break; } }
        let id = c.world.players[p].id;
        let f = *c.vfristen.iter().find(|x| x.0 == id).expect("the key player asks for clarity");
        assert!(c.inbox.iter().any(|m| matches!(&m.action, Action::Wahl { art, .. } if art == "vfrist")));
        // no new contract by the deadline: no talks for a while
        while c.abs() < f.1 { c.world.day += 1; }
        c.vertragsfristen_tag();
        assert!(c.mensch.neg_sperre.iter().any(|x| x.0 == p), "after the deadline he will not talk about extending");
        let n = c.vfristen.len();
        c.vertragsfristen_woche();
        assert_eq!(c.vfristen.len(), n, "one deadline per contract");
    }
}
