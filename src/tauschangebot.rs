//! A swap as our answer to a club's bid (Fabian 24.12.): out of the talks about a sale we ask for one of their players
//! instead, with money on top in either direction. The talks are the ones of a purchase with a player in exchange (`Neg::mit`):
//! `pid` is their player, `mit` ours, `gebot` what they bid for him, and a negative `fee` is paid to us. The talks about
//! the sale stay open beside it: when the swap comes to nothing, the bid still stands.
use crate::game::{Career, Neg, NegState};
use crate::inhalt::t;
use crate::world::{betrag_genau, money, round_money};

/// The money on top in words, seen from us: "we pay …", "they pay …", or none.
pub fn ausgleich(v: f64) -> String {
    if v == 0.0 { t("tf.gt.glatt").into() } else { crate::tf!(if v > 0.0 { "tf.gt.wir" } else { "tf.gt.sie" }, betrag_genau(v.abs(), false)) }
}

impl Neg {
    pub fn gegentausch(&self) -> bool { self.gebot > 0.0 }
    /// The other side has named a figure we can accept; in a swap it may be nothing or money for us.
    pub fn gefordert(&self) -> bool {
        if self.gegentausch() && self.stage == 0 { self.round > 0 && self.ph.as_ref().is_some_and(|ph| ph.gegen.is_some()) } else { self.counter > 0.0 }
    }
    /// The fee moves by a share of itself, in a swap by that share of his asking price (the fee is only the money on top).
    pub fn fee_um(&mut self, anteil: f64) { self.fee = round_money(self.fee + if self.gegentausch() { self.ask } else { self.fee } * anteil); }
}

impl Career {
    /// Why our player `p` can't go to club `k` in a swap (now), None when he can.
    pub fn tausch_sperre(&self, p: usize, k: usize) -> Option<String> {
        if self.in_window().is_none() { return Some(t("ui.farm.das_transferfenster_ist_geschlossen").into()); }
        self.verkauf_gesperrt(p).or_else(|| self.schon_vergeben(p)).or_else(|| self.verkauf_verweigert(p, k))
    }
    /// He has signed elsewhere already or belongs to a deal that waits for the window.
    fn schon_vergeben(&self, p: usize) -> Option<String> {
        let name = || self.world.players[p].name.clone();
        if let Some(v) = self.vorvertraege.iter().find(|v| v.pid == p) { return Some(crate::tf!("vv.schon_weg", name(), self.world.clubs[v.nach].name.clone())); }
        self.geplant.iter().any(|n| n.pid == p || n.mit == Some(p)).then(|| crate::tf!("tf.gt.vorgemerkt", name()))
    }
    /// Why we can't ask for `q` in exchange for our `p`; the squad rules count without `p`, who makes room.
    pub fn tausch_wunsch_grund(&mut self, p: usize, q: usize) -> Option<String> {
        if let Some(g) = self.schon_vergeben(q) { return Some(g); }
        let own = self.own;
        let platz = self.world.clubs[own].squad.iter().position(|&x| x == p);
        if let Some(i) = platz { self.world.clubs[own].squad.remove(i); }
        let g = self.neg_grund(q);
        if let Some(i) = platz { self.world.clubs[own].squad.insert(i, p); }
        g
    }
    /// Their players we can look at for a swap: the first team, most valuable first by what we know.
    pub fn tausch_auswahl(&self, k: usize) -> Vec<usize> {
        let mut l: Vec<usize> = self.world.clubs[k].squad.iter().copied().filter(|&q| self.world.players[q].youth == 0).collect();
        l.sort_by(|&a, &b| self.wert_schluessel(b).total_cmp(&self.wert_schluessel(a)));
        l
    }
    /// The middle of the value as shown, never the true one.
    pub fn wert_schluessel(&self, p: usize) -> f64 { let (a, b) = self.geld_range(p, self.world.players[p].value, crate::id("wert")); a + b }
    /// The running swap talks in answer to a bid for our `p` by club `k`.
    pub fn tausch_laeuft(&self, p: usize, k: usize) -> Option<usize> {
        self.negs.iter().position(|n| n.gegentausch() && n.stage < 2 && n.mit == Some(p) && n.verein == k as i32)
    }
    /// The bid on the table in the sale talks.
    pub fn tausch_gebot(n: &Neg) -> f64 { n.counter.max(n.ask) }
    /// How the club sees a plain swap, as roughly as we know his price: 0 wants money on top, 1 about even, 2 would pay on top.
    pub fn tausch_tendenz(&self, q: usize, gebot: f64) -> usize {
        let (preis, sp) = (self.ask_price(q), (self.preis_spanne(q) as f64).max(0.1));
        if preis * (1.0 - sp) > gebot { 0 } else if preis * (1.0 + sp) < gebot { 2 } else { 1 }
    }
    /// Out of the sale talks `i`: we ask for `q` instead. A swap asked for before in answer to the same bid is dropped.
    pub fn gegentausch(&mut self, i: usize, q: usize) -> Result<usize, String> {
        let s = &self.negs[i];
        if !s.verkauf || s.stage >= 2 { return Err(t("ui.transfer.die_verhandlung_ist_schon_vorbei").into()); }
        let (p, k, gebot) = (s.pid, s.kaeufer, Career::tausch_gebot(s));
        if let Some(g) = self.tausch_sperre(p, k).or_else(|| self.tausch_wunsch_grund(p, q)) { return Err(g); }
        if let Some(j) = self.tausch_laeuft(p, k) {
            let n = &mut self.negs[j];
            (n.stage, n.state, n.liegt_bis, n.text) = (2, NegState::Rejected, 0, t("tf.gt.ersetzt").into());
        }
        let j = self.neg_anlegen(q);
        let name = |x: usize| self.world.players[x].name.clone();
        let (alt, neu) = (crate::tf!("ui.game.der_verein_erwartet_ein_ernsthaftes", name(q)), crate::tf!("tf.gt.start", self.world.clubs[k].name.clone(), name(p), name(q)));
        let n = &mut self.negs[j];
        (n.mit, n.gebot, n.fee) = (Some(p), gebot, 0.0);
        n.text = n.text.replace(&alt, &neu);
        Ok(j)
    }
    /// The transfer budget that is left once the moves agreed for the next window are paid.
    pub fn kauf_budget(&self) -> f64 { (self.transfer_budget - self.geplant.iter().map(|n| crate::klauseln::sofort(n.fee, &n.kl).max(0.0)).sum::<f64>()).max(0.0) }
    /// What a purchase or a swap costs on the day (the first instalment) is more than the transfer budget holds. A loan's
    /// fee is checked with the player's yes (transfer.rs).
    pub fn kauf_zu_teuer(&self, n: &Neg, fee: f64) -> bool {
        let sofort = crate::klauseln::sofort(fee, &n.kl);
        !n.renew && !n.verkauf && !n.vorvertrag && n.leihe.is_none() && sofort > 0.0 && sofort > self.kauf_budget()
    }
    /// Our player's wage goes with him: room for the newcomer's.
    pub fn tausch_lohn(&self, n: &Neg) -> f64 { n.mit.filter(|_| n.gegentausch()).map_or(0.0, |p| self.world.players[p].wage) }
    /// The swap can't be done any more: both stay, nothing is paid.
    pub fn tausch_aus(&mut self, i: usize, grund: &str) {
        let text = crate::tf!("tf.gt.aus", grund);
        let n = &mut self.negs[i];
        (n.stage, n.state, n.liegt_bis, n.text) = (2, NegState::Rejected, 0, text.clone());
        let p = n.pid;
        self.neg_verlauf_pflegen(i);
        let name = self.world.players[p].name.clone();
        self.neg_msg(p, &crate::tf!("ui.game.verhandlung_mit_gescheitert", name), &text);
    }
    /// Before anything is agreed: a swap both sides can still go through with, a price the budget holds. True when not.
    pub(crate) fn kauf_haelt_nicht(&mut self, i: usize, fee: f64) -> bool {
        let n = &self.negs[i];
        if let Some(g) = n.mit.filter(|_| n.gegentausch()).and_then(|p| self.tausch_sperre(p, n.verein.max(0) as usize)) { self.tausch_aus(i, &g); return true; }
        if !self.kauf_zu_teuer(n, fee) { return false; }
        let text = crate::tf!(if n.gegentausch() { "tf.gt.budget" } else { "ui.kauf.budget" }, money(crate::klauseln::sofort(fee, &n.kl)), money(self.kauf_budget()));
        let n = &mut self.negs[i];
        (n.state, n.text) = (NegState::Counter, text);
        true
    }
    /// The swap is done: the talks about selling him are over with it.
    pub(crate) fn tausch_verkauf_beenden(&mut self, p: usize, q: usize) {
        let text = crate::tf!("tf.gt.mitgegangen", self.world.players[q].name.clone());
        for n in self.negs.iter_mut().filter(|n| n.verkauf && n.pid == p && n.stage < 2) { (n.stage, n.state, n.liegt_bis, n.text) = (2, NegState::Accepted, 0, text.clone()); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WINDOWS;
    /// A club's bid of `gebot` for one of ours on day `tag`, instant answers: (career, sale talks, ours, theirs, their club).
    /// Theirs is somebody who can be asked for; both like the move, so only the rule under test decides.
    fn gebot(tag: u32, gebot: f64) -> (Career, usize, usize, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.day = tag;
        c.verhandlungstempo = 0;
        c.transfer_budget = 1e9;
        c.world.clubs[0].balance = 1e9;
        c.gehalt_plus = 1e9;
        let p = c.squad()[5];
        c.world.players[p].ps.schub = 200.0;
        for k in 1..c.world.clubs.len() {
            if c.world.clubs[k].squad.len() <= 22 || c.tausch_sperre(p, k).is_some_and(|_| c.in_window().is_some()) { continue; }
            if let Some(q) = c.tausch_auswahl(k).into_iter().rev().find(|&q| c.tausch_wunsch_grund(p, q).is_none()) {
                let i = c.verkauf_verhandeln(p, k, gebot);
                return (c, i, p, q, k);
            }
        }
        panic!("nobody to swap with");
    }
    fn geld(c: &Career, k: usize) -> (f64, f64, f64) { (c.club().balance, c.transfer_budget, c.world.clubs[k].balance) }
    fn wo(c: &Career, p: usize, q: usize) -> (i32, i32) { (c.world.players[p].team, c.world.players[q].team) }
    /// The contract with him, without medical and last-minute demand.
    fn unterschreiben(c: &mut Career, j: usize) { (c.negs[j].med, c.negs[j].gate) = (true, true); c.neg_einig(j, 1000.0); }
    const TAG: u32 = WINDOWS[0].1 - 10;

    /// Agreed with money in either direction: both move at once, the money goes the way that was agreed, once.
    #[test]
    fn angenommen_mit_ausgleich_in_beide_richtungen() {
        for wir in [true, false] {
            let (mut c, i, p, q, k) = gebot(TAG, 5e6);
            let j = c.gegentausch(i, q).unwrap();
            assert_eq!((c.negs[j].fee, c.negs[j].gebot, c.klausel_kv(&c.negs[j])), (0.0, 5e6, 5e6), "our player counts as what they bid");
            // their price is so that the money on top they ask for is 2m from us, or 2m to us
            c.negs[j].ask = if wir { 7e6 } else { 3e6 };
            c.negs[j].ph = Some(c.vereins_phase(q, c.negs[j].ask));
            c.negs[j].fee = if wir { 2e6 } else { -2e6 };
            let vor = geld(&c, k);
            c.submit_neg(j);
            assert_eq!((c.negs[j].stage, c.negs[j].fee), (1, if wir { 2e6 } else { -2e6 }), "{}", c.negs[j].text);
            assert!(wo(&c, p, q) == (0, k as i32) && geld(&c, k) == vor, "the club's yes moves nobody");
            assert!(c.transfer_frei() <= c.transfer_budget, "money to come is no budget yet");
            unterschreiben(&mut c, j);
            assert_eq!((c.negs[j].state == NegState::Accepted, wo(&c, p, q)), (true, (k as i32, 0)), "{}", c.negs[j].text);
            assert!(c.squad().contains(&q) && !c.squad().contains(&p) && c.world.clubs[k].squad.contains(&p) && !c.world.clubs[k].squad.contains(&q));
            let nach = geld(&c, k);
            let f = if wir { 2e6 } else { -2e6 };
            assert_eq!(nach.2 - vor.2, f, "their cash");
            assert_eq!(nach.1 - vor.1, if wir { -2e6 } else { 1e6 }, "our transfer budget");
            assert!(c.world.abloese[&q] == f.max(0.0));
            assert!(c.negs[i].stage == 2, "the sale talks are over with him gone");
        }
    }
    /// Too little: they name their own terms, and exactly those are a deal; far too little: a no, the bid still stands.
    #[test]
    fn gegenforderung_und_ablehnung() {
        let (mut fordert, mut lehnt_ab) = (false, false);
        for ask in [5.3e6, 5.4e6, 5.5e6, 30e6] {
            let (mut c, i, p, q, k) = gebot(TAG, 5e6);
            let j = c.gegentausch(i, q).unwrap();
            c.negs[j].ask = ask;
            c.negs[j].ph = Some(c.vereins_phase(q, ask));
            let vor = geld(&c, k);
            c.submit_neg(j);
            assert!(wo(&c, p, q) == (0, k as i32) && geld(&c, k) == vor && c.negs[i].stage == 0);
            if ask == 30e6 {
                assert!(c.negs[j].stage != 1, "a star for a weak player");
                assert_eq!(c.neg_chance(&c.negs[j]).0, 0.0);
                lehnt_ab = true;
            } else if c.negs[j].stage == 0 && c.negs[j].gefordert() {
                let f = c.negs[j].counter;
                assert!(f > 0.0 && c.negs[j].text.contains(&ausgleich(f)), "{}", c.negs[j].text);
                c.neg_annehmen(j);
                assert_eq!((c.negs[j].stage, c.negs[j].fee), (1, f));
                fordert = true;
            }
        }
        assert!(fordert && lehnt_ab);
    }
    /// The real prices: a small bid never brings one of the best of a club that is not for sale at that price.
    #[test]
    fn kein_star_gegen_schwachen_spieler() {
        let (mut c, _, p, _, k) = gebot(TAG, 1e5);
        let mut geprueft = 0;
        for q in c.tausch_auswahl(k).into_iter().take(8) {
            if c.ask_price(q) < 5e5 { continue; }
            geprueft += 1;
            let i = c.verkauf_verhandeln(p, k, 1e5);
            let Ok(j) = c.gegentausch(i, q) else { continue };
            assert_eq!(c.tausch_tendenz(q, 1e5), 0);
            for _ in 0..9 { if c.negs[j].stage == 0 { c.negs[j].gesendet.clear(); c.submit_neg(j); } }
            assert!(c.negs[j].stage != 1 && wo(&c, p, q) == (0, k as i32), "{}", c.negs[j].text);
        }
        assert!(geprueft > 0);
    }
    /// The player turns us down, or our own player does not want to go there: nothing happens.
    #[test]
    fn spieler_sagt_nein() {
        let (mut c, i, p, q, k) = gebot(TAG, 5e6);
        let j = c.gegentausch(i, q).unwrap();
        c.neg_einig(j, 0.0);
        let vor = geld(&c, k);
        (c.negs[j].wage, c.negs[j].letzt) = (c.negs[j].need * 0.3, true);
        c.negs[j].years = c.wunsch_jahre(q, false);
        c.submit_neg(j);
        assert!(c.negs[j].stage == 2 && c.negs[j].state == NegState::Rejected, "{}", c.negs[j].text);
        assert!(wo(&c, p, q) == (0, k as i32) && geld(&c, k) == vor && c.negs[i].stage == 0, "the bid still stands");
        c.mensch.neg_sperre.clear();
        c.world.players[p].ps.schub = -200.0;
        assert_eq!(c.gegentausch(i, q).err(), c.verkauf_verweigert(p, k));
    }
    /// The window closes in the middle, at either step and with a signature after it: both stay.
    #[test]
    fn fenster_zu() {
        for (stufe, spaet) in [(0, false), (1, false), (0, true), (1, true)] {
            let (mut c, i, p, q, k) = gebot(TAG, 5e6);
            let j = c.gegentausch(i, q).unwrap();
            if stufe == 1 { c.neg_einig(j, 0.0); }
            let vor = geld(&c, k);
            c.world.day = WINDOWS[0].1 + spaet as u32;
            if spaet { c.neg_einig(j, 1000.0); } else { c.negotiations(None); }
            assert!(c.negs[j].stage == 2 && c.negs[j].state == NegState::Rejected, "step {stufe}: {}", c.negs[j].text);
            assert!(wo(&c, p, q) == (0, k as i32) && geld(&c, k) == vor && c.geplant.is_empty());
        }
        let (mut c, i, _, q, _) = gebot(60, 5e6);
        assert!(c.gegentausch(i, q).is_err(), "none begins outside the window");
    }
    /// One of the two has left meanwhile: the swap is off, for the other nothing changes.
    #[test]
    fn spieler_inzwischen_weg() {
        for unserer in [true, false] {
            let (mut c, i, p, q, k) = gebot(TAG, 5e6);
            let j = c.gegentausch(i, q).unwrap();
            c.neg_einig(j, 1e6);
            let fremd = (1..c.world.clubs.len()).find(|&x| x != k).unwrap();
            let (x, von) = if unserer { (p, 0) } else { (q, k) };
            c.world.clubs[von].squad.retain(|&y| y != x);
            c.world.clubs[fremd].squad.push(x);
            c.world.players[x].team = fremd as i32;
            let (vor, ort) = (geld(&c, k), wo(&c, p, q));
            unterschreiben(&mut c, j);
            assert!(c.negs[j].stage == 2 && c.negs[j].state == NegState::Rejected, "{}", c.negs[j].text);
            assert!(wo(&c, p, q) == ort && geld(&c, k) == vor);
        }
    }
    /// More than the budget holds is neither offered nor signed; the wage room counts our player's wage as free.
    #[test]
    fn budget_und_gehalt() {
        let (mut c, i, p, q, k) = gebot(TAG, 5e6);
        let j = c.gegentausch(i, q).unwrap();
        c.transfer_budget = 1e6;
        c.negs[j].fee = 2e6;
        assert_eq!(c.neg_chance(&c.negs[j]).0, 0.0);
        c.submit_neg(j);
        assert!(c.negs[j].stage == 0 && c.negs[j].round == 0, "no round is played on it");
        c.transfer_budget = 1e9;
        c.neg_einig(j, 2e6);
        c.transfer_budget = 1e6;
        let vor = geld(&c, k);
        unterschreiben(&mut c, j);
        assert!(c.negs[j].stage == 1 && c.negs[j].state == NegState::Counter && wo(&c, p, q) == (0, k as i32) && geld(&c, k) == vor);
        c.transfer_budget = 1e9;
        c.gehalt_plus = 0.0;
        c.gehalt_plus = c.gehaelter() - c.gehalt_grenze();
        c.neg_einig(j, c.world.players[p].wage + 1e6);
        assert_eq!(c.negs[j].stage, 1, "over the wage room");
        c.neg_einig(j, c.world.players[p].wage * 0.9);
        assert!(c.negs[j].stage == 2 && wo(&c, p, q) == (k as i32, 0), "{}", c.negs[j].text);
    }
    /// Who can't be asked for says why: on loan, just signed, signed elsewhere, part of a planned deal.
    #[test]
    fn nicht_waehlbar_mit_grund() {
        let (mut c, i, p, q, k) = gebot(TAG, 5e6);
        let abs = c.abs();
        let joined = std::mem::replace(&mut c.world.players[q].joined, abs);
        assert_eq!(c.tausch_wunsch_grund(p, q), c.verkauf_gesperrt(q));
        assert!(c.gegentausch(i, q).is_err());
        c.world.players[q].joined = joined;
        c.vorvertraege.push(crate::termine::Vorvertrag { pid: q, von: k, nach: 3, wage: 1e6, years: 3, tag: abs, ab: abs, ablose: 0.0 });
        assert!(c.tausch_wunsch_grund(p, q).is_some_and(|g| g.contains(&c.world.players[q].name)));
        c.vorvertraege.clear();
        let mut n = c.negs[i].clone();
        n.pid = q;
        c.geplant.push(n);
        assert!(c.gegentausch(i, q).is_err());
        c.geplant.clear();
        assert_eq!(c.tausch_wunsch_grund(p, q), None);
        let vorher = c.squad();
        c.gegentausch(i, q).unwrap();
        assert_eq!(c.squad(), vorher, "looking changes nothing");
        // asking for somebody else drops the first
        let r = c.tausch_auswahl(k).into_iter().find(|&r| r != q && c.tausch_wunsch_grund(p, r).is_none()).unwrap();
        c.gegentausch(i, r).unwrap();
        assert_eq!(c.negs.iter().filter(|n| n.gegentausch() && n.stage < 2).map(|n| n.pid).collect::<Vec<_>>(), vec![r]);
    }
    /// Saved and loaded between the two steps it goes on the same; talks of an older save have no bid in them.
    #[test]
    fn speichern_mitten_im_tausch() {
        let (mut c, i, p, q, k) = gebot(TAG, 5e6);
        let j = c.gegentausch(i, q).unwrap();
        c.neg_einig(j, -1e6);
        let mut wert = serde_json::to_value(&c).unwrap();
        let mut d: Career = serde_json::from_value(wert.clone()).unwrap();
        assert!(d.negs[j].gegentausch() && d.negs[j].fee == -1e6);
        unterschreiben(&mut d, j);
        assert_eq!(wo(&d, p, q), (k as i32, 0));
        for n in wert["negs"].as_array_mut().unwrap() { assert!(n.as_object_mut().unwrap().remove("gebot").is_some()); } // roh
        let alt: Career = serde_json::from_value(wert).unwrap();
        assert!(alt.negs.iter().all(|n| !n.gegentausch()));
    }
}
