//! Ending a player's contract early (Kai 23.12.): the rest of his wages, or less when he agrees to go. One calculation
//! for the window, the booking and the AI clubs (transferliste.rs); the numbers stand in transfers.toml [entlassung].
use crate::game::*;
use crate::inhalt::t;
use crate::world::*;

fn r(k: &str) -> f32 { crate::regeln::f("transfers", &format!("entlassung.{k}")) } // roh

pub struct Abfindung {
    /// Days until the contract ends, and the wages for them (0 for a youngster without a professional contract).
    pub tage: u32,
    pub voll: f64,
    /// What he asks for to go by agreement; None: he wants to stay (or there is nothing to settle).
    pub einig: Option<f64>,
    /// Why he asks for so much or so little (text keys).
    pub gruende: Vec<&'static str>,
}

impl Career {
    /// No dice in it: the same player in the same situation always asks for the same share.
    pub fn abfindung(&self, p: usize) -> Abfindung {
        let pl = &self.world.players[p];
        let jahr = crate::date::SEASON_DAYS;
        let tage = ((pl.contract_end + 1) * jahr).saturating_sub(self.abs());
        let tausend = |x: f64| (x / 1000.0).ceil() * 1000.0;
        // `wage` is a yearly amount, the monthly booking takes a twelfth of it
        let voll = if pl.youth > 0 && !pl.profil.profivertrag { 0.0 } else { tausend(pl.wage * tage as f64 / jahr as f64) };
        let mut a = Abfindung { tage, voll, einig: None, gruende: vec![] };
        if voll <= 0.0 { return a; }
        let bank = pl.benched as f32 >= r("bank_ab");
        let unzufrieden = pl.ps.unzufrieden || pl.unhappy_days > 0 || pl.morale < r("unzufrieden_unter");
        let wichtig = pl.apps as f32 >= r("stamm_ab") || pl.ps.an && pl.ps.rolle <= 2;
        if wichtig && !bank && !unzufrieden && !pl.listed && !pl.ps.leihliste && pl.morale >= r("zufrieden_ab") { return a; }
        // what clubs of this league would pay him now, and how many still look at him at his age
        let stufe = self.world.leagues[self.world.clubs[pl.team.max(0) as usize].league].level;
        let alter = 1.0 - (1.0 - r("alt_rest")) * ((pl.age as f32 - r("alt_ab")) / (r("alt_bis") - r("alt_ab"))).clamp(0.0, 1.0);
        let markt = (fair_wage(pl, stufe) / pl.wage.max(1.0)).min(1.0) as f32 * alter;
        let jahre = tage as f32 / jahr as f32;
        let mut anteil = r(crate::id("basis")) - r(crate::id("markt")) * markt;
        if markt >= 0.7 { a.gruende.push("ui.abf.g.markt_gut"); } else if markt < 0.5 { a.gruende.push("ui.abf.g.markt_schlecht"); }
        if bank { anteil -= r(crate::id("bank")); a.gruende.push("ui.abf.g.bank"); }
        if unzufrieden { anteil -= r(crate::id("unzufrieden")); a.gruende.push("ui.abf.g.unzufrieden"); }
        if jahre < 0.5 { anteil += r(crate::id("kurz")); a.gruende.push("ui.abf.g.kurz"); }
        else if jahre > 1.0 { anteil -= (r("lang_je_jahr") * (jahre - 1.0)).min(r("lang_max")); if jahre > 2.0 { a.gruende.push("ui.abf.g.lang"); } }
        a.einig = Some(tausend(voll * anteil.clamp(r(crate::id("mindestens")), 1.0) as f64));
        a
    }
    /// Why he can't be released at all, whatever it costs.
    pub fn entlassung_gesperrt(&self, p: usize) -> Option<String> {
        let pl = &self.world.players[p];
        if pl.team != self.own as i32 { return Some(t("ui.mensch.er_ist_nicht_mehr_bei").into()); }
        if pl.leihe.is_some() { return Some(t("ui.abf.leihe").into()); }
        if pl.youth == 0 && self.squad().len() <= 18 { return Some(t("ui.pages.der_kader_ist_zu_klein").into()); }
        None
    }
    /// The reason when the balance does not cover `betrag`.
    pub fn abfindung_fehlt(&self, betrag: f64) -> Option<String> {
        (betrag > 0.0 && self.club().balance < betrag).then(|| crate::tf!("ui.abf.kasse_fehlt", money(betrag - self.club().balance.max(0.0))))
    }
    /// Ends his contract, by agreement or one-sided, and pays from the club's balance (not from the transfer budget).
    pub fn entlassen(&mut self, p: usize, einig: bool) -> Result<f64, String> {
        if let Some(g) = self.entlassung_gesperrt(p) { return Err(g); }
        let a = self.abfindung(p);
        let betrag = if einig { a.einig.ok_or(t("ui.abf.will_bleiben"))? } else { a.voll };
        if let Some(g) = self.abfindung_fehlt(betrag) { return Err(g); }
        if betrag > 0.0 {
            self.book(t("ui.abf.buchung"), -betrag);
            let n = self.world.players[p].name.clone();
            self.grund(&n, t("ui.pages.vertrag_aufgeloest"), 0.0, &crate::tf!("ui.abf.grund", money(betrag)));
        }
        self.release(p);
        // open talks with him, and the academy's question about his future, are settled
        self.negs.retain(|n| n.pid != p || n.stage >= 2);
        for m in self.inbox.iter_mut().filter(|m| !m.done) {
            let er = match &m.action { Action::Graduate { pid } => *pid == p, Action::Wahl { art, bezug, .. } => art == crate::id("abschluss") && bezug.first() == Some(&p), _ => false };
            if er { m.done = true; m.read = true; m.body = format!("{}\n\n{}", m.body, t("ui.jugend.abschluss.frei_ok")); }
        }
        Ok(betrag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> (Career, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test");
        let p = c.squad()[20];
        let s = c.world.season;
        let pl = &mut c.world.players[p];
        (pl.wage, pl.contract_end, pl.age, pl.morale, pl.leihe, pl.listed) = (1_000_000.0, s + 1, 27, 50.0, None, false);
        c.world.clubs[c.own].balance = 5e6;
        c.world.day = 0;
        (c, p)
    }

    #[test]
    fn restgehalt_und_forderung() {
        let (mut c, p) = karriere();
        assert_eq!(c.abfindung(p).voll, 2_000_000.0, "two whole seasons of a yearly wage");
        c.world.day = 73;
        assert_eq!(c.abfindung(p).voll, 1_800_000.0, "a fifth of a season later");
        let a = c.abfindung(p).einig.unwrap();
        assert!(a > 0.0 && a < 1_800_000.0 && c.abfindung(p).einig == Some(a), "fixed, not drawn again");
        c.world.players[p].benched = 6;
        let bank = c.abfindung(p).einig.unwrap();
        assert!(bank < a, "without matches he asks for less");
        c.world.players[p].age = 35;
        assert!(c.abfindung(p).einig.unwrap() > bank, "few clubs want him at that age, so he asks for more");
        // a happy regular does not agree: only the full rest is left
        let pl = &mut c.world.players[p];
        (pl.benched, pl.apps, pl.morale, pl.unhappy_days, pl.ps.unzufrieden) = (0, 12, 80.0, 0, false);
        assert!(c.abfindung(p).einig.is_none() && c.entlassen(p, true).is_err() && c.world.players[p].team == c.own as i32);
        // the contract is over
        c.world.players[p].contract_end = 0;
        c.world.season = 1;
        assert_eq!(c.abfindung(p).voll, 0.0);
    }

    #[test]
    fn entlassung_kostet_einmal_und_nur_die_kasse() {
        for einig in [false, true] {
            let (mut c, p) = karriere();
            let a = c.abfindung(p);
            let betrag = if einig { a.einig.unwrap() } else { a.voll };
            let (kasse, summe, topf, umsatz, frei) = (c.club().balance, c.world.wage_bill(c.own), c.transfer_budget, c.umsatz_prognose(), c.gehalt_frei());
            // looking and cancelling changes nothing
            assert!(c.club().balance == kasse && c.world.players[p].team == c.own as i32 && c.book.is_empty());
            assert_eq!(c.entlassen(p, einig), Ok(betrag));
            assert_eq!(c.club().balance, kasse - betrag);
            assert!(c.book.iter().filter(|b| b.0 == t("ui.abf.buchung")).map(|b| b.1).eq([-betrag]));
            assert_eq!(c.world.wage_bill(c.own), summe - 1_000_000.0, "the wage bill falls at once");
            assert!(c.gehalt_frei() >= frei && c.transfer_budget == topf && c.umsatz_prognose() == umsatz);
            assert!(c.world.players[p].team == -1 && !c.world.clubs[c.own].squad.contains(&p) && !c.xi.contains(&p));
            assert!(c.entlassen(p, einig).is_err() && c.club().balance == kasse - betrag, "never twice");
        }
    }

    /// The month's split and the money scale must not see the one-off payment.
    #[test]
    fn abfindung_zaehlt_nicht_als_laufendes() {
        let (a, p) = karriere();
        let mut b = a.clone();
        b.entlassen(p, false).unwrap();
        // the same wages in both, so only the payment is left as a difference
        let mut a = a;
        a.release(p);
        for c in [&mut a, &mut b] { c.wirtschaft_monat(); c.wirtschaft_monat(); c.wirtschaft_monat(); }
        assert_eq!(a.wi.ein_stand, b.wi.ein_stand);
        assert_eq!(a.wi.massstab, b.wi.massstab);
        assert_eq!(a.umsatz_prognose(), b.umsatz_prognose());
    }

    #[test]
    fn gesperrt_ohne_geld_leihe_und_kleiner_kader() {
        let (mut c, p) = karriere();
        c.world.clubs[c.own].balance = 1_999_999.0;
        let e = c.entlassen(p, false).unwrap_err();
        assert!(!e.is_empty() && c.club().balance == 1_999_999.0 && c.world.players[p].team == c.own as i32 && c.book.is_empty());
        assert!(c.entlassen(p, true).is_ok(), "the agreement is cheaper");
        let (mut c, p) = karriere();
        c.world.players[p].leihe = Some(crate::transfer::Leihe { von: 5, bis: 0, anteil: 0.5, option: 0.0, spielzeit: false, grund: String::new(), start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0 });
        assert_eq!(c.entlassen(p, false), Err(t("ui.abf.leihe").to_string()));
        // our own player on loan elsewhere is not in our squad
        c.world.players[p].leihe.as_mut().unwrap().von = c.own;
        c.world.players[p].team = 5;
        assert!(c.entlassen(p, false).is_err());
        let (mut c, _) = karriere();
        for q in c.squad().split_off(18) { c.release(q); }
        let q = c.squad()[17];
        assert_eq!(c.entlassen(q, false), Err(t("ui.pages.der_kader_ist_zu_klein").to_string()));
    }

    #[test]
    fn jugend_kostet_nur_mit_profivertrag() {
        let (mut c, p) = karriere();
        let kasse = c.club().balance;
        let j = *c.world.clubs[c.own].squad.iter().find(|&&q| c.world.players[q].youth > 0).expect("an academy");
        c.msg(1, "x", "x", "x", Action::Wahl { art: crate::id("abschluss").into(), bezug: vec![j], optionen: vec![] });
        assert_eq!(c.entlassen(j, false), Ok(0.0));
        assert!(c.club().balance == kasse && c.book.is_empty() && c.world.players[j].team == -1);
        assert!(c.inbox.iter().all(|m| m.done || !matches!(&m.action, Action::Wahl { bezug, .. } if bezug.contains(&j))), "the question is answered");
        // sending a professional back to the U19 is no way round it
        c.world.players[p].age = 18;
        c.zur_u19(p).unwrap();
        assert_eq!(c.abfindung(p).voll, 2_000_000.0);
        // an older save knows no such mark
        let mut v = serde_json::to_value(&c.world.players[p].profil).unwrap();
        v.as_object_mut().unwrap().remove("profivertrag").expect("saved");
        assert!(!serde_json::from_value::<crate::world::Profil>(v).unwrap().profivertrag);
    }
}
