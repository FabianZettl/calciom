//! The money a club of its size really has (pesm/core/wirtschaft/budget_start.py klasse / budget_nach_klasse; Fabian
//! 23.11.: Bayern far above 60 Mio.): the transfer budget is a share of the revenue (vereinsgeld.rs). At the start the
//! board and the fans of a big club expect more: their mood starts lower than at a small club.
use crate::game::*;
use crate::regeln::f;
use crate::world::round_money;


impl Career {
    /// The infrastructure pot (Fabian 23.11.): facilities are paid from it.
    pub fn infra(&self) -> f64 { self.infra_topf.unwrap_or_else(|| round_money(self.umsatz_prognose() * f("vereinswelt", "toepfe.infra_anteil") as f64)) }
    /// The wage pot: the yearly wage sum the club allows (share of the revenue plus what the board added or was moved).
    pub fn gehalt_topf(&self) -> f64 { self.gehaelter() + self.gehalt_frei() }
    /// What each pot can give away: transfers (minus running bids), wages (never below the wages paid), infrastructure.
    pub fn topf_frei(&self, t: u8) -> f64 { match t { 0 => self.transfer_frei(), 1 => self.gehalt_frei(), _ => self.infra().max(0.0) } }
    /// Moves money between the pots (0 transfers, 1 wages per year, 2 infrastructure). Up to `frei_bis` of the whole
    /// budget at once on the coach's word; more needs the board (full, half or no, by confidence and form).
    pub fn budget_schieben(&mut self, von: u8, nach: u8, betrag: f64) -> Result<String, String> {
        let t = |k: &str| f("vereinswelt", &format!("toepfe.{k}"));
        if von == nach || betrag <= 0.0 { return Err(crate::inhalt::t("ui.topf.nichts").into()); }
        if betrag > self.topf_frei(von) + 1.0 { return Err(crate::inhalt::t(if von == 1 { "ui.topf.gehalt_belegt" } else { "ui.topf.zu_wenig" }).into()); }
        let gesamt = self.transfer_budget.max(0.0) + self.gehalt_topf() + self.infra();
        let mut x = betrag;
        let mut zusatz = String::new();
        if betrag > gesamt * t("frei_bis") as f64 {
            let bereit = self.mensch.vorstand / 100.0 * 0.7 + self.vereins_ppg().unwrap_or(1.3) / 3.0 * 0.3;
            if bereit < t("vorstand_halb_ab") { return Err(crate::inhalt::t("ui.topf.vorstand_nein").into()); }
            if bereit < t("vorstand_ja_ab") { x = round_money(betrag / 2.0); zusatz = crate::inhalt::t("ui.topf.vorstand_halb").into(); }
        }
        match von { 0 => self.transfer_budget -= x, 1 => self.gehalt_plus -= x, _ => self.infra_topf = Some(self.infra() - x) }
        match nach { 0 => self.transfer_budget += x, 1 => self.gehalt_plus += x, _ => self.infra_topf = Some(self.infra() + x) }
        let namen = [crate::inhalt::t("ui.topf.0"), crate::inhalt::t("ui.topf.1"), crate::inhalt::t("ui.topf.2")];
        Ok(format!("{}{zusatz}", crate::tf!("ui.topf.verschoben", crate::world::money(x), namen[von.min(2) as usize], namen[nach.min(2) as usize])))
    }
    /// Transfer budget the club's revenue carries in a season.
    pub fn transferbudget_echt(&self) -> f64 { round_money(self.world.revenue(self.own) * self.world.budget_anteil_umsatz(self.own)) }
    /// The season's transfer budget: what the revenue carries or a part of a full account, never more than the cash there is.
    pub fn saisonbudget(&self) -> f64 { self.saisonbudget_aus(self.club().balance) }
    /// The budget of the season that begins: the fees promised in the old one for moves still to come stay set aside.
    pub fn neues_saisonbudget(&self) -> f64 {
        let zugesagt = self.geplant_kosten().min(self.transfer_budget.max(0.0));
        self.saisonbudget_aus(self.club().balance - zugesagt) + zugesagt
    }
    fn saisonbudget_aus(&self, kasse: f64) -> f64 {
        if self.world.amateur(self.own) { return 0.0; }
        let k = |x: &str| f("vereinsgeld", &format!("kasse.{x}")) as f64; // roh
        let voll = kasse * k("budget_kasse") * (self.world.budget_anteil_umsatz(self.own) / self.world.liga_geld(self.league()).budget).min(1.0); // roh
        round_money(self.transferbudget_echt().max(voll).min(kasse * k("hoechstens")).max(0.0)) // roh
    }
    /// Where a year's money comes from (forecast): TV, sponsors, match days, advertising, merchandise, members, prizes so far.
    pub fn einnahmen_mix(&self) -> Vec<(&'static str, f64)> {
        let t = crate::inhalt::t;
        let heim = (self.world.leagues[self.league()].teams.len().max(2) - 1) as f64;
        let s = self.spiel_neutral();
        let praemien: f64 = self.book.iter().filter(|b| b.1 > 0.0 && (b.0.contains(t("vw.art.praemie_wettbewerb")) || b.0.contains(t("ui.game.siegpraemien")) || b.0.contains(t("ui.game.praemien_europapokal")))).map(|b| b.1).sum();
        vec![(t("vw.art.tv"), self.tv_jahr()), (t("vw.art.sponsoren"), self.sponsoren_jahr()), (t("vb.spieltag"), heim * (s.ein[0] + s.ein[1] + s.ein[2] + s.ein[3])),
            (t("vw.art.werbung"), heim * s.ein[4]), (t("vw.art.merchandising"), self.merch_posten().0 * 12.0), (t("mv.beitraege"), self.beitraege_monat() * 12.0), (t("ui.geld.sonstiges"), self.wi.sonstiges), (t("vb.praemien"), praemien)]
    }
    /// At the start of a job: the budget by the club's size, and the mood of board and fans by its expectations.
    pub fn start_erwartung(&mut self) {
        self.transfer_budget = self.saisonbudget();
        let p = self.prestige() as f32;
        self.mensch.vorstand = 58.0 - 18.0 * p;
        self.fans = 62.0 - 12.0 * p;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grosser_verein_mehr_geld_und_mehr_druck() {
        let w = crate::world::testwelt(7);
        let gross = w.clubs.iter().position(|c| c.name.contains("Bayern")).unwrap();
        let liga = w.clubs[gross].league;
        let klein = *w.leagues[liga].teams.iter().min_by(|a, c| w.clubs[**a].level.partial_cmp(&w.clubs[**c].level).unwrap()).unwrap();
        let g = Career::new(w.clone(), gross, "T");
        let k = Career::new(w, klein, "T");
        assert!(g.transfer_budget > 100e6, "Bayern: {}", g.transfer_budget);
        assert!(g.transfer_budget > 3.0 * k.transfer_budget, "{} {} {}", g.transfer_budget, k.transfer_budget, k.club().name);
        // the champion of a weaker league has far less than a top club, whatever his rank at home
        let bester = |key: &str| { let l = g.world.leagues.iter().find(|l| l.key == key).unwrap(); *l.teams.iter().max_by(|a, c| g.world.clubs[**a].level.total_cmp(&g.world.clubs[**c].level)).unwrap() };
        let s = Career::new(g.world.clone(), bester("SCOTLAND_D1_LEAGUE"), "T");
        assert!((10e6..50e6).contains(&s.transfer_budget), "{}: {}", s.club().name, s.transfer_budget);
        assert!(g.mensch.vorstand < k.mensch.vorstand && g.fans < k.fans, "a big club is harder at the start");
    }
}
