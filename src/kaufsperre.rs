//! A purchase needs the money twice (Fabian 25.12.2026: with budget 0 and cash 0 a club could buy anyone): the transfer
//! budget and the cash must cover what is due today, next to every other running talk and agreed deal. What comes later
//! (instalments, add-ons, purchase obligations of loans) is a debt that next season's budget must be able to carry.
use crate::game::{Career, Neg, NegState};
use crate::world::{money, round_money};

impl Career {
    /// What a talk costs if it succeeds: (due today for the transfer budget, agent's fee, due later).
    fn neg_kosten(&self, n: &Neg, fee: f64) -> (f64, f64, f64) {
        let fee = fee.max(0.0);
        if let Some((_, kauf, preis)) = n.leihe { return (fee, 0.0, if kauf == 2 { preis } else { 0.0 }); }
        let rate = round_money(fee / (n.kl.raten as u32 + 1) as f64);
        let spaeter = rate * n.kl.raten as f64;
        let bonus = crate::regeln::wert("klauseln", "bonus.stufen").as_array().and_then(|v| v.get(n.kl.bonus as usize)).and_then(|x| x.as_f64()).unwrap_or(0.0);
        let honorar = self.berater_honorar(n.pid, fee) * if n.tausch { crate::regeln::f("berater", "tausch.honorar") as f64 } else { 1.0 };
        (fee - spaeter, honorar, spaeter + round_money(fee * bonus))
    }
    /// Our other purchases that are spoken for: talks with an offer on the table or a yes of the club, and agreed deals
    /// that wait for the window (their agents are paid).
    fn gebunden(&self, ausser: Option<usize>) -> (f64, f64, f64) {
        let offen = self.negs.iter().enumerate().filter(|(i, n)| Some(*i) != ausser && !n.verkauf && !n.renew && (n.stage == 1 || n.stage == 0 && (n.liegt_bis > 0 || n.state == NegState::Waiting))).map(|(_, n)| self.neg_kosten(n, n.fee));
        let geplant = self.geplant.iter().filter(|n| !n.verkauf).map(|n| { let k = self.neg_kosten(n, n.fee); (k.0, 0.0, k.2) });
        offen.chain(geplant).fold((0.0, 0.0, 0.0), |s, k| (s.0 + k.0, s.1 + k.1, s.2 + k.2))
    }
    /// Free transfer budget: the budget minus the fees agreed or on offer in our running purchases. A finished deal is
    /// paid from the budget already, a failed one costs nothing and a sale brings money in (Fabian 1.12.: "over budget" everywhere).
    pub fn transfer_frei(&self) -> f64 { (self.transfer_budget - self.gebunden(None).0).max(0.0) }
    /// What a new purchase may cost today: free budget and free cash, the smaller one.
    pub fn kauf_mittel(&self) -> f64 {
        let g = self.gebunden(None);
        (self.transfer_budget - g.0).min(self.club().balance - g.0 - g.1).max(0.0)
    }
    /// What we owe for purchases already made: instalments, add-ons, players on loan here that we must buy.
    pub fn kauf_schulden(&self) -> f64 {
        self.raten.iter().map(|r| (-r.betrag).max(0.0)).sum::<f64>()
            + self.boni.iter().filter(|b| b.kaeufer == self.own).map(|b| b.betrag).sum::<f64>()
            + self.club().squad.iter().filter_map(|&p| self.world.players[p].leihe.as_ref()).filter(|l| l.pflicht && l.von != self.own).map(|l| l.option).sum::<f64>()
    }
    /// Where the money stands, said with every "not affordable": the budget alone may look like enough (jaynozbrie 28.12.).
    pub fn geld_stand(&self, ausser: Option<usize>) -> String {
        let g = self.gebunden(ausser);
        crate::tf!("ui.kauf.stand", money(self.transfer_budget), money(self.club().balance), money(g.0 + g.1))
    }
    /// Why a purchase cannot be paid (None: it can): `heute` and `spaeter` for the club, `honorar` for his agent.
    pub fn kauf_grund(&self, ausser: Option<usize>, heute: f64, honorar: f64, spaeter: f64) -> Option<String> {
        self.kauf_grund_kurz(ausser, heute, honorar, spaeter).map(|g| format!("{g} {}", self.geld_stand(ausser)))
    }
    fn kauf_grund_kurz(&self, ausser: Option<usize>, heute: f64, honorar: f64, spaeter: f64) -> Option<String> {
        let g = self.gebunden(ausser);
        let (budget, kasse) = ((self.transfer_budget - g.0).max(0.0), (self.club().balance - g.0 - g.1).max(0.0));
        if heute > budget { return Some(crate::tf!("ui.kauf.budget", money(heute), money(budget))); }
        // a free agent for a squad that has run too thin: his agent may wait for the money
        let not = heute <= 0.0 && self.club().squad.iter().filter(|&&q| self.world.players[q].youth == 0).count() < crate::regeln::f("kaderschutz", "kader.min_hart") as usize;
        if heute + honorar > kasse && heute + honorar > 0.0 && !not {
            // a move that is still to come: the fee is set aside, not paid today
            let spaeter = heute > 0.0 && ausser.and_then(|i| self.negs.get(i)).is_some_and(|n| n.leihe.is_none() && self.geplant_ab(n) > self.abs());
            return Some(if spaeter { crate::tf!("ui.kauf.kasse_spaeter", money(heute + honorar), money(kasse)) } else if honorar > 0.0 { crate::tf!("ui.kauf.kasse_berater", money(heute + honorar), money(honorar), money(kasse)) } else { crate::tf!("ui.kauf.kasse", money(heute), money(kasse)) });
        }
        let traegt = budget.min(kasse) - heute + self.transferbudget_echt();
        let schulden = self.kauf_schulden() + g.2 + spaeter;
        if spaeter > 0.0 && schulden > traegt { return Some(crate::tf!("ui.kauf.spaeter", money(schulden), money(traegt.max(0.0)))); }
        None
    }
    /// The same for talk `i` with the fee `fee` on the table; None for renewals and sales.
    pub fn neg_kauf_grund(&self, i: usize, fee: f64) -> Option<String> {
        let n = &self.negs[i];
        if n.verkauf || n.renew || n.stage >= 2 { return None; }
        let k = self.neg_kosten(n, fee);
        self.kauf_grund(Some(i), k.0, k.1, k.2)
    }
    /// The talk stays open, but this offer or this signature is not possible: the reason stands at the table.
    pub fn kauf_stopp(&mut self, i: usize, fee: f64) -> bool {
        let Some(g) = self.neg_kauf_grund(i, fee) else { return false };
        let n = &mut self.negs[i];
        n.state = NegState::Counter;
        n.text = g;
        true
    }
    /// An agreed deal is booked now: the money is still there? (Its agent was paid at the signature.)
    pub fn geplant_kauf_grund(&self, n: &Neg) -> Option<String> {
        let k = self.neg_kosten(n, n.fee);
        self.kauf_grund(None, k.0, 0.0, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::klauseln::Wahl;

    /// jaynozbrie 28.12.: enough budget, but no cash or money promised elsewhere. The reason names all three.
    #[test]
    fn grund_nennt_budget_konto_und_gebundenes() {
        let (mut c, i, _) = tisch();
        let own = c.own;
        (c.negs[i].stage, c.negs[i].fee) = (1, 6e6);
        (c.transfer_budget, c.world.clubs[own].balance) = (50e6, 8e6);
        let gebunden = c.gebunden(None);
        assert!(gebunden.0 == 6e6);
        for g in [c.kauf_grund(None, 5e6, 0.0, 0.0), c.kauf_grund(None, 60e6, 0.0, 0.0)] {
            let g = g.unwrap();
            assert!([50e6, 8e6, gebunden.0 + gebunden.1].iter().all(|&x| g.contains(&money(x))), "{g}");
        }
    }

    /// A rich club with a talk about a player of another club, answers at once.
    fn tisch() -> (Career, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.verhandlungstempo = 0;
        let own = c.own;
        (c.transfer_budget, c.gehalt_plus, c.world.clubs[own].balance) = (1e9, 1e9, 1e9);
        let p = (0..c.world.players.len()).find(|&p| c.world.players[p].team > 0 && c.world.players[p].youth == 0 && c.world.players[p].value > 2e6 && c.neg_grund(p).is_none()).unwrap();
        c.negs.clear();
        let i = c.neg_anlegen(p);
        c.negs[i].fee = c.negs[i].ask * 1.1;
        (c, i, p)
    }
    fn durchspielen(c: &mut Career, i: usize) {
        for _ in 0..8 {
            if c.negs[i].stage > 1 { break; }
            if c.negs[i].stage == 1 { let x = &mut c.negs[i]; x.wage = x.need * 1.5; x.kl.ausstieg = 1; }
            c.submit_neg(i);
        }
    }
    fn mittel(c: &mut Career, budget: f64, kasse: f64) { let own = c.own; (c.transfer_budget, c.world.clubs[own].balance) = (budget, kasse); }

    /// The hole itself: no budget or no cash, no player. With both he comes and both pay.
    #[test]
    fn ohne_budget_oder_kasse_kein_kauf() {
        for (budget, kasse) in [(0.0, 0.0), (1e9, 0.0), (0.0, 1e9), (1e9, -5e6)] {
            let (mut c, i, p) = tisch();
            mittel(&mut c, budget, kasse);
            durchspielen(&mut c, i);
            assert!(c.world.players[p].team != c.own as i32 && c.negs[i].stage == 0, "{budget} {kasse}");
            assert_eq!((c.transfer_budget, c.club().balance), (budget, kasse), "nothing is booked");
            // their price accepted, or the club's yes arriving later: the same
            let ask = c.negs[i].ask;
            c.neg_einig(i, ask);
            assert_eq!(c.negs[i].stage, 0);
        }
        let (mut c, i, p) = tisch();
        durchspielen(&mut c, i);
        assert!(c.world.players[p].team == c.own as i32, "{}", c.negs[i].text);
        assert!(c.transfer_budget < 1e9 && c.club().balance < 1e9 && c.transfer_budget >= 0.0);
    }
    /// The money goes between the club's yes and the signature, or before the window opens.
    #[test]
    fn vor_der_buchung_noch_einmal() {
        let (mut c, i, p) = tisch();
        let fee = c.negs[i].fee;
        c.neg_einig(i, fee);
        assert_eq!(c.negs[i].stage, 1);
        mittel(&mut c, 1e9, fee * 0.5);
        durchspielen(&mut c, i);
        assert!(c.world.players[p].team != c.own as i32 && c.negs[i].stage == 1, "{}", c.negs[i].text);
        let mut n = c.negs[i].clone();
        (n.wage, n.fee) = (1e6, fee);
        n.verein = c.world.players[p].team;
        c.negs.clear();
        c.geplant.push(n.clone());
        c.geplante_wechsel();
        assert!(c.geplant.is_empty() && c.world.players[p].team != c.own as i32, "the deal is off");
        mittel(&mut c, 1e9, 1e9);
        c.geplant.push(n);
        c.geplante_wechsel();
        assert_eq!(c.world.players[p].team, c.own as i32);
    }
    /// Two offers cannot spend the same money.
    #[test]
    fn zwei_angebote_teilen_das_geld() {
        let (mut c, i, p) = tisch();
        let fee = c.negs[i].fee;
        c.neg_einig(i, fee);
        let q = (p + 1..c.world.players.len()).find(|&q| c.world.players[q].team > 0 && c.world.players[q].youth == 0 && c.world.players[q].value > 2e6 && c.neg_grund(q).is_none()).unwrap();
        let j = c.neg_anlegen(q);
        c.negs[j].fee = 1e6;
        let g = c.gebunden(Some(j));
        mittel(&mut c, g.0 + 0.5e6, 1e9);
        assert!(c.neg_kauf_grund(j, 1e6).is_some() && c.neg_kauf_grund(i, fee).is_none());
        mittel(&mut c, 1e9, g.0 + g.1 + 0.5e6);
        assert!(c.neg_kauf_grund(j, 1e6).is_some());
        mittel(&mut c, 1e9, 1e9);
        assert!(c.neg_kauf_grund(j, 1e6).is_none());
    }
    /// Instalments: only the first one is due today, the rest must fit into what the club can carry later.
    #[test]
    fn raten_sind_schulden() {
        let (mut c, i, _) = tisch();
        let fee = c.transferbudget_echt();
        c.negs[i].kl = Wahl { raten: 2, ..Default::default() };
        let heute = fee / 3.0 * 1.4;
        mittel(&mut c, heute, heute);
        assert!(c.neg_kauf_grund(i, fee).is_none(), "{:?}", c.neg_kauf_grund(i, fee));
        c.raten.push(crate::klauseln::Rate { faellig: u32::MAX, betrag: -fee, spieler: String::new(), verein: 1 });
        assert!(c.neg_kauf_grund(i, fee).is_some(), "the old debts count");
        c.raten.clear();
        c.negs[i].kl.raten = 0;
        assert!(c.neg_kauf_grund(i, fee).is_some());
    }
    /// The purchase option of a loan and the buy-back need both too.
    #[test]
    fn kaufoption_und_rueckkauf() {
        let (mut c, _, p) = tisch();
        let (von, own) = (c.world.players[p].team as usize, c.own);
        c.world.players[p].leihe = Some(crate::transfer::Leihe { von, bis: 0, anteil: 1.0, option: 5e6, spielzeit: false, grund: String::new(), start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0 });
        c.world.clubs[von].squad.retain(|&x| x != p);
        c.world.clubs[own].squad.push(p);
        c.world.players[p].team = own as i32;
        for (b, k) in [(0.0, 1e9), (1e9, 0.0)] { mittel(&mut c, b, k); assert!(c.kaufoption(p).is_err()); }
        mittel(&mut c, 6e6, 6e6);
        c.kaufoption(p).unwrap();
        assert_eq!((c.transfer_budget, c.club().balance), (1e6, 1e6));
        c.world.clubs[own].squad.retain(|&x| x != p);
        c.world.clubs[von].squad.push(p);
        c.world.players[p].team = von as i32;
        c.world.players[p].profil.klauseln.rueckkauf = Some((own, 5e6, 9));
        for (b, k) in [(0.0, 1e9), (1e9, 0.0)] { mittel(&mut c, b, k); assert!(c.rueckkauf_ziehen(p).is_err()); }
        mittel(&mut c, 6e6, 6e6);
        c.rueckkauf_ziehen(p).unwrap();
        assert_eq!((c.transfer_budget, c.club().balance), (1e6, 1e6));
    }
}
