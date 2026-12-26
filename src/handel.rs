//! Demands and trades in a live talk (Fabian 25.12.): „less wage, but then I want …“. After a counter-offer the player names
//! what matters to him and what he gives up for it, a club offers another way to pay; we accept, reject or load it as our
//! own counter-proposal. A no makes the offer better once, then the wish is dropped. The figures come from the round model:
//! a trade is worth to them what they have asked for, clauses (klauseln.rs) and wishes counted in, so what is shown is what
//! is signed. Numbers in assets/regeln/amtisch.toml [handel].
use crate::game::{Career, Neg, NegState};
use crate::inhalt::t;
use crate::klauseln::Wahl;
use crate::world::{money, round_money};
use serde::{Deserialize, Serialize};

/// What is asked for or given; the numbers are the text keys ui.handel.was.*.
pub const AUSSTIEG: u8 = 1;
pub const TITEL: u8 = 2;
pub const TOR: u8 = 3;
pub const EINSATZ: u8 = 4;
pub const STEIGERUNG: u8 = 5;
pub const LAUFZEIT: u8 = 6;
pub const SPIELZEIT: u8 = 7;
const RATEN: u8 = 8;
const BONUS: u8 = 9;
const BETEILIGUNG: u8 = 10;
const RUECKKAUF: u8 = 11;
/// What we can offer a player in return for a smaller wage.
pub const UNSERE: [u8; 7] = [AUSSTIEG, TITEL, TOR, EINSATZ, STEIGERUNG, LAUFZEIT, SPIELZEIT];

fn h(k: &str) -> f64 { crate::regeln::f("amtisch", &format!("handel.{k}")) as f64 }
/// Which priority (berater.rs) a wish serves.
fn prioritaet(art: u8) -> usize { match art { AUSSTIEG => 4, TITEL => 3, TOR | EINSATZ => 0, SPIELZEIT => 1, _ => 2 } }

/// A trade on the table with all its terms: the money, the clauses, the years and whether playing time is part of it.
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Paket { pub art: u8, pub geld: f64, pub kl: Wahl, pub jahre: u32, pub spielzeit: bool }
impl Paket {
    /// Our offer has these very terms, for their money or better.
    pub fn erfuellt(&self, n: &Neg) -> bool {
        (n.kl, n.years, n.live.spielzeit) == (self.kl, self.jahre, self.spielzeit) && if n.verkauf { n.fee <= self.geld } else if n.stage == 1 { n.wage >= self.geld } else { n.fee >= self.geld }
    }
    fn rein(&self, n: &mut Neg) {
        (n.kl, n.years, n.live.spielzeit) = (self.kl, self.jahre, self.spielzeit);
        if n.stage == 1 { n.wage = self.geld } else { n.fee = self.geld }
    }
}

impl Career {
    /// Is this part of the offer?
    fn enthalten(&self, n: &Neg, art: u8) -> bool {
        let k = &n.kl;
        match art { AUSSTIEG => k.ausstieg > 0, TITEL => k.titel > 0, TOR => k.tor > 0, EINSATZ => k.einsatz > 0, STEIGERUNG => k.steigerung > 0, LAUFZEIT => self.neg_jahre(n) > self.wunsch_jahre(n.pid, n.renew), SPIELZEIT => n.live.spielzeit, RATEN => k.raten > 0, BONUS => k.bonus > 0, BETEILIGUNG => k.weiterverkauf > 0, RUECKKAUF => k.rueckkauf > 0, _ => false }
    }
    /// The offer with it: the smallest step of a clause, one more year than he wants, our word on playing time.
    fn dazu(&self, n: &Neg, art: u8) -> Neg {
        let mut n = n.clone();
        let k = &mut n.kl;
        match art { AUSSTIEG => k.ausstieg = 1, TITEL => k.titel = 2, TOR => k.tor = 1, EINSATZ => k.einsatz = 1, STEIGERUNG => k.steigerung = 1, LAUFZEIT => n.years = self.wunsch_jahre(n.pid, n.renew) + 1, SPIELZEIT => n.live.spielzeit = true, RATEN => k.raten = 1, BONUS => k.bonus = 1, BETEILIGUNG => k.weiterverkauf = 1, RUECKKAUF => k.rueckkauf = 1, _ => {} }
        n
    }
    /// What the player's own wishes in the offer are worth to him beyond their money, as yearly wage.
    pub(crate) fn wunsch_wert(&self, n: &Neg) -> f64 {
        if !self.live_an() || n.stage != 1 || n.verkauf || n.leihe.is_some() { return 0.0; }
        let w = crate::berater::prioritaeten(&self.world.players[n.pid]);
        let s: f64 = UNSERE.iter().filter(|&&a| self.enthalten(n, a)).map(|&a| h(if a == SPIELZEIT { "wunsch_spielzeit" } else { "wunsch" }) * w[prioritaet(a)] as f64 / 100.0).sum(); // roh
        n.need * s.min(h("wunsch_max"))
    }
    /// The money at which offer `n` is worth `ziel` in the round model; `kv` counts what is not money (linear in the money).
    fn geld_fuer(&self, n: &Neg, ziel: f64, kv: impl Fn(&Neg) -> f64) -> f64 {
        let mit = |x: f64| { let mut m = n.clone(); if m.stage == 1 { m.wage = x } else { m.fee = x } m.geboten() + kv(&m) };
        let a = mit(0.0);
        round_money((ziel - a) / ((mit(1e7) - a) / 1e7))
    }
    /// Can we promise him playing time here? Not for a move that is months away, and not twice.
    pub fn spielzeit_moeglich(&self, n: &Neg) -> bool {
        n.stage == 1 && !n.verkauf && !n.vorvertrag && n.leihe.is_none() && !self.mensch.versprechen.iter().any(|v| v.pid == n.pid && v.stand == 0 && v.art == crate::id("spielzeit"))
    }
    /// "a release clause of €12m": what the trade is about, with its figure.
    pub fn handel_was(&self, n: &Neg, k: &Paket) -> String {
        let s = |x: &str, i: u8| crate::mensch::arr("klauseln", x).get(i as usize).and_then(|v| v.as_f64()).unwrap_or(0.0);
        let (mw, key) = (self.world.players[n.pid].value, format!("ui.handel.was.{}", k.art)); // roh
        match k.art {
            AUSSTIEG => crate::tf!(&key, money(round_money(s("ausstieg.stufen", k.kl.ausstieg) * mw))),
            TITEL => crate::tf!(&key, money(round_money(s("praemie.titel_stufen", k.kl.titel) * k.geld))),
            TOR => crate::tf!(&key, money(round_money(s("praemie.tor_stufen", k.kl.tor) * k.geld))),
            EINSATZ => crate::tf!(&key, money(round_money(s("praemie.einsatz_stufen", k.kl.einsatz) * k.geld))),
            STEIGERUNG => crate::tf!(&key, format!("{:.0}", s("steigerung.stufen", k.kl.steigerung) * 100.0)),
            LAUFZEIT => crate::tf!(&key, if k.jahre == 1 { t("ui.vh.jahr").to_string() } else { crate::tf!("ui.vh.jahre", k.jahre) }),
            RATEN => crate::tf!(&key, k.kl.raten + 1, money(crate::klauseln::sofort(k.geld, &k.kl))),
            BONUS => crate::tf!(&key, money(round_money(s("bonus.stufen", k.kl.bonus) * k.geld)), crate::regeln::f("klauseln", "bonus.einsaetze")),
            BETEILIGUNG => crate::tf!(&key, s("weiterverkauf.stufen", k.kl.weiterverkauf)),
            RUECKKAUF => crate::tf!(&key, money(round_money(s("rueckkauf.stufen", k.kl.rueckkauf) * mw))),
            _ => t(&key).to_string(),
        }
    }
    /// Their wishes in the order they matter to them.
    fn handel_wuensche(&self, n: &Neg) -> Vec<u8> {
        let pl = &self.world.players[n.pid];
        if n.stage == 1 {
            let w = crate::berater::prioritaeten(pl);
            let tore = crate::regeln::wert("klauseln", &format!("praemie.erwartung_tore.{}", pl.pos)).as_f64().unwrap_or(0.0); // roh
            let mut l: Vec<u8> = vec![AUSSTIEG, TITEL, if tore >= 6.0 { TOR } else { EINSATZ }, STEIGERUNG, LAUFZEIT, SPIELZEIT];
            l.retain(|&a| w[prioritaet(a)] as f64 >= h("gewicht_ab") && (a != SPIELZEIT || self.spielzeit_moeglich(n)));
            l.sort_by(|a, b| w[prioritaet(*b)].total_cmp(&w[prioritaet(*a)]));
            return l;
        }
        if n.verkauf {
            // a buyer short of money asks for time, else he gives us a stake in the player's future for a smaller fee
            let teil = if pl.age as f64 <= h("rueckkauf_bis") { RUECKKAUF } else { BETEILIGUNG };
            return if self.ki_budget(n.kaeufer) < n.counter * 1.2 { vec![RATEN, teil] } else { vec![teil, RATEN] };
        }
        if n.counter > self.transfer_budget * 0.8 { vec![RATEN, BONUS] } else { vec![BONUS, RATEN] }
    }
    /// The trade for wish `art`, worth to them what they have asked for; None when it makes no sense or breaks a rule.
    fn handel_paket(&self, n: &Neg, art: u8, mal: usize) -> Option<Paket> {
        let g = n.ph.as_ref()?.gegen?;
        let basis = if n.stage == 1 { n.need } else { n.ask };
        let mut m = self.dazu(n, art);
        let x = self.geld_fuer(&m, g - if mal > 0 { basis * h(crate::id("nachlass")) } else { 0.0 }, |m| self.klausel_kv(m));
        // annoyed they trade value for value only: what he would give up for his wish on top is for a talk that goes well
        let x = if m.stage == 1 && n.ph.as_ref()?.beziehung <= -0.75 { round_money(x + self.wunsch_wert(&m) - self.wunsch_wert(n)) } else { x };
        // never worse for them than what we have offered already
        let x = if n.verkauf { x.min(n.fee) } else if n.stage == 1 { x.max(n.wage) } else { x.max(n.fee) };
        // money for something else: clearly less of it (for later payment the whole sum may be higher)
        let besser = match (art, n.verkauf) { (RATEN, true) => x > n.counter, (RATEN, false) => x <= n.counter * 1.15, _ => x < n.counter * 0.99 };
        if !besser || x < n.counter * 0.5 { return None; }
        if m.stage == 1 { m.wage = x } else { m.fee = x }
        if self.neg_jahre(&m) == self.neg_jahre(n) && art == LAUFZEIT { return None; }
        if m.stage == 1 && self.neg_huerde(&m, m.geboten() + self.klausel_kv(&m), m.ph.as_ref()?).is_some() { return None; }
        if self.neg_regel(&m).is_some() || self.kauf_zu_teuer(&m, m.fee) { return None; }
        Some(Paket { art, geld: x, kl: m.kl, jahre: m.years, spielzeit: m.live.spielzeit })
    }
    /// The same trade a little sweeter for us, never past what we have offered already.
    fn handel_besser(&self, n: &Neg, k: &Paket) -> Option<Paket> {
        let d = if n.stage == 1 { n.need } else { n.ask } * h(crate::id("nachlass"));
        let geld = round_money(if n.verkauf { (k.geld + d).min(n.fee) } else { (k.geld - d).max(if n.stage == 1 { n.wage } else { n.fee }) });
        let mut m = n.clone();
        let k2 = Paket { geld, ..k.clone() };
        k2.rein(&mut m);
        (if n.verkauf { geld > k.geld } else { geld < k.geld } && self.neg_regel(&m).is_none()).then_some(k2)
    }
    /// After their counter-offer: the next wish, as a sentence for their answer.
    pub(crate) fn handel_neu(&mut self, i: usize) -> Option<String> {
        let n = &self.negs[i];
        if n.leihe.is_some() || n.gegentausch() && n.stage == 0 { return None; }
        let nein = |a: u8| n.live.nein.iter().filter(|&&x| x == a).count();
        let k = self.handel_wuensche(n).into_iter().filter(|&a| !self.enthalten(n, a) && nein(a) < 2).find_map(|a| self.handel_paket(n, a, nein(a)))?;
        let anders = nein(k.art) > 0 && self.laune(n) > 1;
        Some(self.handel_satz(i, k, if anders { "anders" } else if self.negs[i].stage == 1 { "spieler" } else { "verein" })) // roh
    }
    fn handel_satz(&mut self, i: usize, k: Paket, art: &str) -> String {
        let was = self.handel_was(&self.negs[i], &k);
        let key = self.satz(i, &format!("ui.handel.{art}")); // roh
        let s = crate::tf!(&key, money(k.geld), was);
        self.negs[i].live.paket = Some(k);
        s
    }
    /// He insists on the release clause: at our wage, but not without it.
    pub(crate) fn handel_fest(&mut self, i: usize) -> Option<String> {
        let mut m = self.dazu(&self.negs[i], AUSSTIEG);
        m.live.paket = None;
        if self.neg_regel(&m).is_some() { return None; }
        let k = Paket { art: AUSSTIEG, geld: m.wage, kl: m.kl, jahre: m.years, spielzeit: m.live.spielzeit };
        self.negs[i].live.fest = true;
        Some(self.handel_satz(i, k, "fest")) // roh
    }
    /// A new offer of ours with a trade of theirs on the table: did it bring what they asked for?
    pub(crate) fn handel_runde(&mut self, i: usize, n: &Neg) -> bool {
        self.negs[i].live.vorschlag = 0;
        let Some(k) = self.negs[i].live.paket.take() else { return false };
        let ja = self.enthalten(n, k.art);
        if ja { self.negs[i].live.fest = false; } else { self.negs[i].live.nein.push(k.art); }
        ja
    }
    /// We take their trade: exactly these terms are signed.
    pub fn handel_ja(&mut self, i: usize) {
        let Some(k) = self.negs[i].live.paket.clone().filter(|_| self.negs[i].am_zug()) else { return };
        let zeile = crate::tf!("ui.handel.wir_ja", money(k.geld), self.handel_was(&self.negs[i], &k));
        k.rein(&mut self.negs[i]);
        self.negs[i].verlauf.push((0, zeile));
        if self.regel_haelt_nicht(i) { self.neg_verlauf_pflegen(i); return; }
        self.laune_aendern(i, &[crate::id("zusage")]);
        self.negs[i].live.paket = None;
        self.neg_einig(i, k.geld);
        self.neg_verlauf_pflegen(i);
    }
    /// We turn it down: their mood suffers; they come back with a better one once, then the wish is off the table.
    pub fn handel_nein(&mut self, i: usize) {
        if !self.negs[i].am_zug() { return; }
        let Some(k) = self.negs[i].live.paket.take() else { return };
        let zeile = crate::tf!("ui.handel.wir_nein", self.handel_was(&self.negs[i], &k));
        self.negs[i].verlauf.push((0, zeile));
        self.negs[i].live.nein.push(k.art);
        self.laune_aendern(i, &[crate::id("verweigert")]);
        if let Some(ph) = self.negs[i].ph.as_mut() { ph.geduld = (ph.geduld - h(crate::id("geduld")) as f32).max(0.0); }
        let mal = self.negs[i].live.nein.iter().filter(|&&a| a == k.art).count();
        let text = if self.negs[i].live.fest { self.handel_satz(i, k, "fest") } // roh
            else if let Some(neu) = (mal < 2).then(|| self.handel_besser(&self.negs[i], &k)).flatten() { self.handel_satz(i, neu, "anders") } // roh
            else { let s = Career::neg_stand(&self.negs[i]).unwrap_or_default(); let key = self.satz(i, "ui.handel.fallen"); crate::tf!(&key, s) };
        self.negs[i].text = text;
        self.neg_verlauf_pflegen(i);
    }
    /// Their trade onto our sliders: we change it and send it as our own offer.
    pub fn handel_gegen(&mut self, i: usize) {
        if let Some(k) = self.negs[i].live.paket.clone() { k.rein(&mut self.negs[i]); }
    }
    /// Our own trade: `art` into the offer and the wage down by what it is worth to him by the known figures; what it means
    /// to him beyond that is for his answer to show. Asked again for playing time: our word is taken back.
    pub fn handel_vorschlagen(&mut self, i: usize, art: u8) {
        let n = self.negs[i].clone();
        if art == SPIELZEIT && n.live.spielzeit { (self.negs[i].live.spielzeit, self.negs[i].live.vorschlag) = (false, 0); return; }
        if self.enthalten(&n, art) { return; }
        let mut m = self.dazu(&n, art);
        if art == LAUFZEIT { m.years = m.years.min(5); }
        let kv = |x: &Neg| self.klausel_wert_spieler(x.pid, &x.kl, x.wage, x.years);
        let ziel = (n.wage + kv(&n)) * if art == SPIELZEIT { 1.0 - h("spielzeit_angebot") } else { 1.0 };
        // a clause he expects and does not have yet counts against us: then nothing comes off the wage
        m.wage = self.geld_fuer(&m, ziel, kv).min(n.wage);
        m.live.vorschlag = art;
        self.negs[i] = m;
    }
    /// "Let's trade: with …" for our line in the chat, when the offer carries a trade of ours.
    pub(crate) fn handel_zeile(&self, n: &Neg) -> Option<String> {
        if !self.live_an() || n.live.vorschlag == 0 || !self.enthalten(n, n.live.vorschlag) { return None; }
        Some(crate::tf!("ui.handel.wir", self.handel_was(n, &Paket { art: n.live.vorschlag, geld: n.wage, kl: n.kl, jahre: n.years, spielzeit: n.live.spielzeit })))
    }
    /// What we can offer him that is not in the offer yet (playing time stays, to take it back).
    pub fn handel_auswahl(&self, n: &Neg) -> Vec<u8> {
        UNSERE.into_iter().filter(|&a| match a { SPIELZEIT => n.live.spielzeit || self.spielzeit_moeglich(n), LAUFZEIT => { let m = self.dazu(n, a); m.years <= 5 && self.neg_jahre(&m) > self.neg_jahre(n) } _ => !self.enthalten(n, a) }).collect()
    }

    // ------------------------------------------------------------ rules at the table
    /// A rule of the league or the board that forbids what is on the table, in words; money first counts at the signing too.
    pub fn neg_regel(&self, n: &Neg) -> Option<String> {
        if !self.live_an() || n.stage >= 2 { return None; }
        let p = n.pid;
        if n.verkauf {
            if let Some(g) = self.szenario_sperre(false) { return Some(g); }
            let k = n.kaeufer;
            let name = || self.world.clubs[k].name.clone();
            if let Some(g) = self.kaderregel_verstoss(k, p).or_else(|| self.liste_voll(k, p).then(|| t("ui.tauschspieler.liste_voll").to_string())) { return Some(crate::tf!("ui.handel.regel.kaeufer", name(), g)); }
            // his own bid he can pay, more only as far as his money goes
            let sofort = crate::klauseln::sofort(n.fee, &n.kl);
            return (sofort > n.ask && sofort > self.ki_budget(k)).then(|| crate::tf!("ui.handel.regel.kaeufer_geld", name()));
        }
        if !n.renew {
            if let Some(g) = self.szenario_sperre(true).or_else(|| self.szenario_land(p)) { return Some(g); }
            if let (Some(bis), true) = (self.ffp_sperre(), self.world.players[p].team >= 0 && !n.vorvertrag) { return Some(crate::tf!("ui.ffp.sperre", bis - self.abs())); }
            if let Some(g) = self.kaderregel_verstoss(self.own, p) { return Some(g); }
        }
        if n.stage == 0 || n.leihe.is_some() { return None; }
        self.rahmen_pruefen(n.wage, if n.renew { self.world.players[p].wage } else { self.tausch_lohn(n) }).err()
    }
    /// The offer as it stands breaks a rule: it does not go out and nothing is signed, the reason is the answer.
    pub(crate) fn regel_haelt_nicht(&mut self, i: usize) -> bool {
        let Some(g) = self.neg_regel(&self.negs[i]) else { return false };
        let n = &mut self.negs[i];
        (n.state, n.text) = (NegState::Counter, g);
        true
    }
    /// The same at the agreement on `v`: the figure stays on the table, but nothing is agreed.
    pub(crate) fn regel_bricht(&mut self, i: usize, v: f64) -> bool {
        let mut n = self.negs[i].clone();
        if n.stage == 1 && !n.verkauf { n.wage = v } else { n.fee = v }
        let Some(g) = self.neg_regel(&n) else { return false };
        let kv = self.klausel_kv(&self.negs[i]);
        let x = &mut self.negs[i];
        x.state = NegState::Counter;
        x.text = if x.stage == 1 { crate::tf!("ui.game.einig_mit_dem_spieler_aber", g) } else { g };
        if x.stage == 1 { x.wage = v; } else {
            x.counter = v;
            if let Some(ph) = x.ph.as_mut() { ph.gegen = Some(if x.verkauf { kv - v } else { v + kv }); }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amtisch::tests::karriere;
    /// Talks in which a trade is on the table: (own renewals, players of other clubs, fee talks, sales).
    fn mit_paket(art: u8) -> Vec<(Career, usize)> {
        let mut l = vec![];
        let mut c = karriere();
        c.verhandlungstempo = 0;
        let leute: Vec<usize> = if art == 0 || art == 3 { c.squad() } else { c.world.clubs[1..].iter().flat_map(|k| k.squad.clone()).step_by(9).collect() };
        for p in leute {
            if l.len() >= 12 { break; }
            c.negs.clear();
            let i = if art == 3 {
                c.world.players[p].ps.schub = 200.0;
                let Some(k) = (1..c.world.clubs.len()).find(|&k| c.verkauf_verweigert(p, k).is_none() && c.kaderregel_verstoss(k, p).is_none() && !c.liste_voll(k, p) && c.ki_budget(k) > 1e6) else { continue };
                let v = c.world.players[p].value.min(c.ki_budget(k) * 0.7);
                c.verkauf_verhandeln(p, k, v)
            } else {
                let Ok(i) = c.open_neg(p) else { continue };
                if art == 1 { let a = c.negs[i].ask; c.neg_einig(i, a); }
                i
            };
            let n = &mut c.negs[i];
            (n.med, n.gate) = (true, true);
            if n.stage == 1 { n.wage = n.need * 0.88 } else if art == 3 { n.fee = n.ask * 1.2 } else { n.fee = n.ask * 0.88 }
            c.submit_neg(i);
            if c.negs[i].live.paket.is_some() { l.push((serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap(), i)); }
        }
        assert!(l.len() >= 4, "kind {art}: {}", l.len());
        l
    }
    /// What the trade shows is what is signed: money, clause, years, instalments, playing time as a promise.
    #[test]
    fn paket_gezeigt_ist_gebucht() {
        let mut arten = std::collections::BTreeSet::new();
        for art in 0..4 {
            for (mut c, i) in mit_paket(art) {
                let (n, k) = (c.negs[i].clone(), c.negs[i].live.paket.clone().unwrap());
                let (was, p) = (c.handel_was(&n, &k), n.pid);
                assert!(n.text.contains(&was) && n.text.contains(&money(k.geld)), "{was}: {}", n.text);
                // less money, for something they want
                assert!(match (k.art, n.verkauf) { (RATEN, _) => true, _ => k.geld < n.counter }, "{k:?} {}", n.counter);
                assert!(!c.enthalten(&n, k.art));
                arten.insert(k.art);
                let kasse = c.club().balance;
                c.handel_ja(i);
                let x = &c.negs[i];
                assert!(x.live.paket.is_none() && x.kl == k.kl && if art == 2 { x.stage == 1 } else { x.state == NegState::Accepted }, "{} {}", x.stage, x.text);
                if art == 2 { assert_eq!(x.fee, k.geld); }
                if art == 3 {
                    assert_eq!((x.fee, c.club().balance - kasse), (k.geld, crate::klauseln::sofort(k.geld, &k.kl)));
                    assert_eq!(c.raten.iter().map(|r| r.betrag).sum::<f64>() + crate::klauseln::sofort(k.geld, &k.kl), k.geld);
                }
                if art < 2 {
                    let pl = &c.world.players[p];
                    assert_eq!((pl.wage, pl.team), (k.geld, c.own as i32));
                    let kl = &pl.profil.klauseln;
                    let z = match k.art { AUSSTIEG => kl.ausstieg, TITEL => kl.praemie_titel, TOR => kl.praemie_tor, EINSATZ => kl.praemie_einsatz, _ => 0.0 };
                    if z > 0.0 { assert!(was.contains(&money(z)), "{was} {z}"); }
                    if k.art == STEIGERUNG { assert!(kl.steigerung > 0.0); }
                    assert_eq!(c.mensch.versprechen.iter().any(|v| v.pid == p && v.art == "spielzeit"), k.spielzeit);
                }
            }
        }
        assert!(arten.len() >= 5, "{arten:?}");
    }
    /// A no costs mood and brings a better offer once, the second no ends the wish; the words never repeat.
    #[test]
    fn nein_macht_es_einmal_besser() {
        let mut besser = 0;
        for (mut c, i) in mit_paket(1) {
            let (k, b) = (c.negs[i].live.paket.clone().unwrap(), c.negs[i].ph.clone().unwrap());
            c.handel_nein(i);
            let n = &c.negs[i];
            assert!(n.ph.as_ref().unwrap().beziehung < b.beziehung && n.ph.as_ref().unwrap().geduld < b.geduld && n.live.grund == "verweigert");
            let Some(k2) = n.live.paket.clone() else { continue };
            assert!(k2.art == k.art && k2.geld < k.geld, "{k:?} {k2:?}");
            besser += 1;
            c.handel_nein(i);
            assert!(c.negs[i].live.paket.is_none() && c.negs[i].text.contains(&money(c.negs[i].counter)), "{}", c.negs[i].text);
            // the talk goes on, that wish does not come back
            c.negs[i].wage = c.negs[i].wage * 1.01;
            c.submit_neg(i);
            assert!(c.negs[i].live.paket.as_ref().is_none_or(|x| x.art != k.art));
            let s = &c.negs[i].live.saetze;
            assert!((0..s.len()).all(|a| !s[a + 1..].contains(&s[a])), "{s:?}");
        }
        assert!(besser > 2);
    }
    /// Their trade as our counter-proposal: the terms are on the sliders, the wish granted lifts the mood.
    #[test]
    fn gegenvorschlag_aus_ihrem_paket() {
        let (mut gut, mut n) = (0, 0);
        for (mut c, i) in mit_paket(0) {
            let k = c.negs[i].live.paket.clone().unwrap();
            c.handel_gegen(i);
            assert_eq!((c.negs[i].wage, c.negs[i].kl, c.negs[i].years, c.negs[i].live.spielzeit), (k.geld, k.kl, k.jahre, k.spielzeit));
            assert_eq!(c.neg_chance(&c.negs[i]).0, 1.0, "their own terms are a yes");
            let mut d: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
            d.submit_neg(i);
            assert!(d.negs[i].state == NegState::Accepted && d.world.players[d.negs[i].pid].wage == k.geld, "{}", d.negs[i].text);
            c.negs[i].wage *= 0.98;
            c.submit_neg(i);
            assert!(c.negs[i].live.paket.as_ref().is_none_or(|x| x.art != k.art), "{k:?}: {} {:?}", c.negs[i].text, c.neg_regel(&c.negs[i]));
            if c.negs[i].stage == 1 { n += 1; gut += (c.negs[i].live.grund == "zusage") as u32; }
        }
        assert!(gut * 2 >= n, "{gut} of {n}");
    }
    /// Our own trade takes off the wage what the clause is worth by the known figures, never more; playing time can be taken back.
    #[test]
    fn unser_vorschlag_ist_wertgleich() {
        let mut c = karriere();
        for p in c.squad() {
            for a in UNSERE {
                c.negs.clear();
                let i = c.neg_anlegen(p);
                if !c.handel_auswahl(&c.negs[i]).contains(&a) { continue; }
                let n0 = c.negs[i].clone();
                c.handel_vorschlagen(i, a);
                let n = c.negs[i].clone();
                let w = |n: &Neg| n.wage + c.klausel_wert_spieler(p, &n.kl, n.wage, n.years);
                assert!(c.enthalten(&n, a) && n.wage <= n0.wage, "{a}");
                if a != SPIELZEIT && n.wage < n0.wage { assert!((w(&n) - w(&n0)).abs() <= 30_000.0, "{a}: {} {}", w(&n), w(&n0)); }
                assert!(c.neg_unsere_zeile(i).contains(&c.handel_zeile(&n).unwrap()));
                if a == SPIELZEIT { c.handel_vorschlagen(i, a); assert!(!c.negs[i].live.spielzeit); }
            }
        }
    }
    /// Every rule stops the offer in the talk with its reason and no round, and again the agreement itself.
    #[test]
    fn regeln_im_gespraech_und_bei_der_unterschrift() {
        let kauf = |c: &mut Career| { let p = (0..c.world.players.len()).find(|&p| c.world.players[p].team > 0 && c.neg_grund(p).is_none()).unwrap(); let i = c.open_neg(p).unwrap(); c.neg_einig(i, 1e6); assert_eq!(c.negs[i].stage, 1); i };
        let verkauf = |c: &mut Career| { let p = c.squad()[4]; c.world.players[p].ps.schub = 200.0; let k = (1..c.world.clubs.len()).find(|&k| c.verkauf_verweigert(p, k).is_none()).unwrap(); c.verkauf_verhandeln(p, k, 1e6) };
        let faelle: [(&str, &dyn Fn(&mut Career) -> usize); 5] = [
            ("ffp", &|c| { let i = kauf(c); c.set_feature("ffp", true); c.wi.ffp.sperre_bis = c.abs() + 30; i }),
            ("wages", &|c| { let i = kauf(c); c.gehalt_plus = -1e9; i }),
            ("debts", &|c| { let i = kauf(c); let o = c.own; c.world.clubs[o].balance = -1e12; i }),
            ("their money", &|c| { let i = verkauf(c); let k = c.negs[i].kaeufer; c.world.clubs[k].balance = -1e12; c.negs[i].fee = 2e6; i }),
            ("their squad", &|c| { let i = verkauf(c); let (k, p) = (c.negs[i].kaeufer, c.negs[i].pid); voll(c, k, p); i }),
        ];
        for (name, f) in faelle {
            for unterschrift in [false, true] {
                let mut c = karriere();
                c.verhandlungstempo = 0;
                let i = f(&mut c);
                let (n0, team) = (c.negs[i].clone(), c.world.players[c.negs[i].pid].team);
                let g = c.neg_regel(&n0).unwrap_or_else(|| panic!("{name}: no rule"));
                assert_eq!(c.neg_chance(&n0).0, 0.0, "{name}");
                if unterschrift { let v = n0.geboten().abs(); c.neg_einig(i, v); } else { c.submit_neg(i); }
                let n = &c.negs[i];
                assert!(n.text.contains(&g) && n.stage == n0.stage && n.round == n0.round && n.state == NegState::Counter, "{name} {unterschrift}: {}", n.text);
                assert_eq!(c.world.players[n.pid].team, team);
            }
        }
    }
    /// The league list of club `k` has no free place for `p`.
    fn voll(c: &mut Career, k: usize, p: usize) {
        let alle: Vec<usize> = (0..c.world.players.len()).filter(|&q| c.world.players[q].team > 0 && c.world.players[q].team != k as i32).collect();
        c.world.players[p].age = 28;
        for q in alle { if c.liste_voll(k, p) { return; } c.world.players[q].age = 28; c.world.clubs[k].squad.push(q); }
        panic!("the list never fills");
    }
    /// A word on playing time given in the summer break counts from the first competitive match on.
    #[test]
    fn spielzeit_frist_laeuft_nicht_in_der_pause() {
        let mut c = karriere();
        let p = c.squad()[3];
        let tage = crate::regeln::f("gespraeche", "versprechen.frist_tage.spielzeit") as u32; // roh
        c.world.day = 0;
        c.versprechen_geben(p, "spielzeit");
        let erstes = crate::game::abs_day(c.world.season, c.next_match().unwrap().day);
        assert!(erstes > c.abs() && c.mensch.versprechen[0].frist == erstes + tage);
        // the season is over: the first match day of the next one
        for l in &mut c.world.leagues { for f in &mut l.fixtures { f.hg = 0; } }
        for k in &mut c.world.cups { for x in &mut k.fx { x.f.hg = 0; } }
        c.world.day = 340;
        c.versprechen_geben(p, "spielzeit");
        assert_eq!(c.mensch.versprechen[1].frist, crate::game::abs_day(c.world.season + 1, crate::world::LEAGUE_START) + tage);
    }
    /// With wishes and our word in the offer the shown chance is still the one the answer is decided by.
    #[test]
    fn chance_stimmt_mit_wuenschen() {
        let mut c = karriere();
        c.verhandlungstempo = 0;
        let (mut soll, mut ja, mut n) = (0.0, 0, 0);
        for runde in 0..14u8 {
            let fremde: Vec<usize> = c.world.clubs[1..].iter().flat_map(|k| k.squad.clone()).filter(|&p| c.kaderregel_verstoss(c.own, p).is_none()).skip(runde as usize).step_by(17).take(170).collect();
            for p in c.squad().into_iter().chain(fremde) {
                c.negs.clear();
                let i = c.neg_anlegen(p);
                if c.negs[i].stage == 0 { c.neg_einig(i, 1e6); }
                let x = &mut c.negs[i];
                (x.med, x.gate) = (true, true);
                x.ph.as_mut().unwrap().runde = runde % 6;
                (x.kl.ausstieg, x.kl.titel, x.live.spielzeit) = (1, runde % 3, runde % 2 == 0);
                x.wage = x.need * (0.80 + (runde as f64) * 0.01);
                let w = c.neg_chance(&c.negs[i]).0;
                c.submit_neg(i);
                let zu = c.negs[i].state == NegState::Accepted;
                if zu && !c.negs[i].renew { c.world.clubs[c.own].squad.retain(|&q| q != p); }
                if w > 0.0 && w < 1.0 { soll += w; ja += zu as u32; n += 1; } else { assert_eq!(zu, w >= 1.0, "{}", c.negs[i].text); }
            }
        }
        let (soll, ist) = (soll / n as f32, ja as f32 / n as f32);
        assert!(n > 300 && (soll - ist).abs() < 0.05, "shown {soll}, answered {ist} ({n})");
    }
    /// Switched off: no trades, no wishes counted, no new rules in the way.
    #[test]
    fn aus_wie_bisher() {
        let mut c = karriere();
        c.set_feature("live_verhandlung", false);
        c.verhandlungstempo = 0;
        for p in c.squad() {
            c.negs.clear();
            let i = c.neg_anlegen(p);
            (c.negs[i].kl.ausstieg, c.negs[i].wage) = (1, c.negs[i].need * 0.88);
            let n = &c.negs[i];
            assert_eq!(c.klausel_kv(n), c.klausel_wert_spieler(p, &n.kl, n.wage, n.years));
            c.submit_neg(i);
            assert!(c.negs[i].live.paket.is_none() && c.neg_regel(&c.negs[i]).is_none());
        }
    }
    /// A normal purchase can't cost more on the day than the transfer budget holds; instalments count with their first part.
    #[test]
    fn kauf_haelt_das_transferbudget() {
        for live in [true, false] {
            for (raten, reicht) in [(0, false), (1, true)] {
                let mut c = karriere();
                c.set_feature("live_verhandlung", live);
                c.verhandlungstempo = 0;
                let p = (0..c.world.players.len()).find(|&p| c.world.players[p].team > 0 && c.neg_grund(p).is_none()).unwrap();
                let i = c.open_neg(p).unwrap();
                c.transfer_budget = 6e6;
                (c.negs[i].ask, c.negs[i].fee, c.negs[i].kl.raten, c.negs[i].med, c.negs[i].gate) = (10e6, 10e6, raten, true, true);
                c.negs[i].ph = Some(c.vereins_phase(p, 9e6));
                c.submit_neg(i);
                assert_eq!(c.negs[i].stage == 1, reicht, "live {live}, {raten}: {}", c.negs[i].text);
                if !reicht { c.neg_einig(i, 10e6); assert_eq!(c.negs[i].stage, 0, "nor by taking their figure"); continue; }
                // the budget went elsewhere while the player was thinking
                c.transfer_budget = 4e6;
                c.neg_einig(i, 1e6);
                assert_eq!((c.negs[i].stage, c.world.players[p].team == 0), (1, false), "{}", c.negs[i].text);
                c.transfer_budget = 5e6;
                c.neg_einig(i, 1e6);
                assert_eq!((c.world.players[p].team, c.transfer_budget), (0, 0.0), "{}", c.negs[i].text);
            }
        }
    }
    /// Old against live with the same way to negotiate, once fair and once tough; their figure is taken once it is close. `cargo test --release live_messen -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_messen() {
        for hart in [false, true] {
        eprintln!("{}", if hart { "tough: start at 70 %, a quarter of the gap each time, pressure" } else { "fair: start at 86 %, half the gap each time" });
        eprintln!("kind      mode    talks  done %  money/first demand  cost with clauses  rounds");
        for (art, was) in ["renewal", "contract", "fee", "sale"].iter().enumerate() {
            for (modus, mn) in ["old", "live", "oldtake", "trades"].iter().enumerate() {
                let mut c = karriere();
                c.set_feature("live_verhandlung", modus % 2 == 1);
                c.verhandlungstempo = 0;
                let leute: Vec<usize> = if art == 0 || art == 3 { c.squad() } else { c.world.clubs[1..].iter().flat_map(|k| k.squad.clone()).filter(|&p| c.can_open(p).is_ok()).step_by(29).take(220).collect() };
                let grund = serde_json::to_string(&c).unwrap();
                let (mut n, mut fertig, mut geld, mut kosten, mut runden) = (0, 0, 0.0, 0.0, 0);
                for tag in 0..if art == 0 || art == 3 { 6 } else { 1 } {
                    let mut c: Career = serde_json::from_str(&grund).unwrap();
                    for &p in &leute {
                        c.negs.clear();
                        (c.world.day, c.world.clubs[0].balance, c.transfer_budget) = (5, 1e9, 1e9);
                        c.world.players[p].ps.schub = 200.0;
                        let i = if art == 3 {
                            let Some(k) = (1..c.world.clubs.len()).skip(tag * 7).find(|&k| c.verkauf_verweigert(p, k).is_none() && c.kaderregel_verstoss(k, p).is_none() && !c.liste_voll(k, p)) else { continue };
                            c.world.clubs[k].balance = 1e9;
                            c.verkauf_verhandeln(p, k, c.world.players[p].value)
                        } else { c.neg_anlegen(p) };
                        if art == 1 { let a = c.negs[i].ask; c.neg_einig(i, a); }
                        // other dice each time round
                        c.negs[i].ph.as_mut().unwrap().runde = (tag % 3) as u8 * (art == 0 || art == 3) as u8;
                        (c.negs[i].med, c.negs[i].gate) = (true, true);
                        n += 1;
                        let stufe = c.negs[i].stage;
                        let soll = if stufe == 1 { c.negs[i].need } else { c.negs[i].ask };
                        let start = soll * match (art == 3, hart) { (true, false) => 1.25, (true, true) => 1.35, (_, false) => 0.86, _ => 0.70 };
                        if hart { c.negs[i].handlung = 3; }
                        if stufe == 1 { c.negs[i].wage = start } else { c.negs[i].fee = start }
                        for _ in 0..14 {
                            let x = &c.negs[i];
                            if x.stage != stufe { break; }
                            if x.state == NegState::Waiting { c.world.day += 1; c.negotiations(None); continue; }
                            let unser = if stufe == 1 { x.wage } else { x.fee };
                            // the first figure of theirs taken as it is, against the first trade taken as it is
                            if modus == 2 && x.counter > 0.0 { c.neg_annehmen(i); continue; }
                            if modus == 3 && x.live.paket.is_some() { c.handel_ja(i); continue; }
                            if x.counter > 0.0 {
                                if (x.counter - unser).abs() < soll * 0.03 { c.neg_annehmen(i); continue; }
                                let neu = unser + (x.counter - unser) * if hart { 0.25 } else { 0.5 };
                                if stufe == 1 { c.negs[i].wage = neu } else { c.negs[i].fee = neu }
                            } else if x.round > 0 { let neu = unser + (soll - unser) * 0.3; if stufe == 1 { c.negs[i].wage = neu } else { c.negs[i].fee = neu } }
                            c.submit_neg(i);
                        }
                        let x = &c.negs[i];
                        if x.stage == if art == 2 { 1 } else { 2 } && x.state != NegState::Rejected {
                            fertig += 1;
                            runden += x.round as u32;
                            let g = if stufe == 1 { x.wage } else { x.fee };
                            geld += g / soll;
                            // what it costs us (or brings in): bonuses, raises, the clause's worth, add-ons
                            let k = if art == 3 { -c.klausel_kosten_kaeufer(p, &x.kl, g) - g * crate::klauseln::zahlweise_anteil(&x.kl) } else if stufe == 1 { c.klausel_wert_spieler(p, &x.kl, g, x.years) - c.klausel_wert_spieler(p, &Wahl::default(), g, x.years) } else { g * crate::klauseln::zahlweise_anteil(&x.kl) };
                            kosten += (g + if art == 3 { -k } else { k }) / soll;
                            if art == 1 { c.world.clubs[c.own].squad.retain(|&q| q != p); }
                        }
                    }
                }
                let f = fertig.max(1) as f64;
                eprintln!("{was:9} {mn:7} {n:5}  {:5.1}  {:18.3}  {:17.3}  {:6.2}", fertig as f64 / n as f64 * 100.0, geld / f, kosten / f, runden as f64 / f);
            }
        }
        }
    }
}
