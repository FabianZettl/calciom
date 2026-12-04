//! The money a club of its size really has (pesm/core/wirtschaft/budget_start.py klasse / budget_nach_klasse; Fabian
//! 23.11.: Bayern far above 60 Mio.): the club class from its size and league tier gives the yearly revenue (a share of
//! the top-league average), known big clubs use their real revenue, the transfer budget is a share of it. At the start the
//! board and the fans of a big club expect more: their mood starts lower than at a small club.
use crate::game::*;
use crate::regeln::{f, wert};
use crate::world::round_money;

fn b(k: &str) -> f64 { f("budget_start", k) as f64 }

impl Career {
    /// Position on the class ladder 0…5 and the revenue share of the top-league average, between the rungs.
    pub fn klasse(&self) -> (f64, f64) {
        let stufe = self.world.leagues[self.league()].stufe.clamp(1, 3);
        let kl = wert("budget_start", &format!("liga.stufe_{stufe}.klassen")); // roh
        let (von, bis) = (kl[0].as_f64().unwrap_or(0.0), kl[1].as_f64().unwrap_or(1.0));
        // size counts absolutely and within the league: the smallest club of a top league is a small top-league club
        let teams = &self.world.leagues[self.league()].teams;
        let besser = teams.iter().filter(|&&t| self.world.clubs[t].level > self.club().level).count() as f64;
        let rel = if teams.len() > 1 { 1.0 - besser / (teams.len() - 1) as f64 } else { 0.5 };
        let x = von + (bis - von) * (0.25 * self.prestige().clamp(0.0, 1.0) + 0.75 * rel * rel);
        let ks = wert("budget_start", crate::id("klasse")).as_array().unwrap();
        let i = (x as usize).min(ks.len() - 2);
        let fr = x - i as f64;
        let (a, c) = (ks[i]["umsatz_rel"].as_f64().unwrap_or(1.0), ks[i + 1]["umsatz_rel"].as_f64().unwrap_or(1.0));
        (x, a * (c / a).powf(fr))
    }
    /// What the club's country earns compared with the big leagues (0…1): the class ladder only knows tier and rank, so
    /// without it the best club of every first league got a world club's money. A lower tier counts by its first league.
    pub fn liga_staerke_faktor(&self) -> f64 {
        let (ls, eigen) = (&self.world.leagues, &self.world.leagues[self.league()]);
        let level = ls.iter().filter(|l| eigen.stufe > 1 && l.stufe == 1 && l.land == eigen.land).map(|l| l.level).fold(f32::MIN, f32::max);
        let level = if level > f32::MIN { level } else { eigen.level };
        let spitze = ls.iter().filter(|l| l.stufe <= 1).map(|l| l.level).fold(level, f32::max);
        let f = (-((spitze - level) as f64 - b("liga_staerke.frei")).max(0.0) / b("liga_staerke.teiler")).exp();
        let land = wert("budget_start", crate::id("land")).get(crate::nationen::schluessel(&eigen.land)).and_then(|v| v.as_f64()).unwrap_or(1.0);
        (f * land).clamp(b("liga_staerke.untergrenze"), 1.0)
    }
    /// The real-world revenue of the club in euros: the known figure of a big club, else the class estimate by its league's strength.
    pub fn umsatz_echt(&self) -> f64 {
        let name = self.club().name.clone();
        // only in the countries of the list: "Inter" is not Inter Miami, "Barcelona" not the club from Ecuador
        let land = crate::nationen::schluessel(&self.world.leagues[self.league()].land);
        let dort = wert("budget_start", "liga_staerke.echt_laender").as_array().is_some_and(|a| a.iter().any(|x| x.as_str() == Some(land)));
        let echt = wert("budget_start", crate::id("umsatz_echt")).as_object().filter(|_| dort).and_then(|o| o.iter().find(|(n, _)| name.contains(n.as_str())).and_then(|(_, v)| v.as_f64()));
        match echt { Some(m) => m * 1e6, None => self.klasse().1 * b("budget.referenz_umsatz") * self.liga_staerke_faktor() * self.tiefe_faktor() }
    }
    /// Below the third tier the class ladder ends (it clamps to tier 3): every tier below gets this share of the one
    /// above (Fabian 04.12.: the fourth tier a quarter of the third; Glen: Rochdale in League Two had 6 Mio.).
    pub fn tiefe_faktor(&self) -> f64 {
        let stufe = self.world.leagues[self.league()].stufe as i32;
        b("tiefe.je_stufe_unter_3").powi((stufe - 3).max(0))
    }
    /// The infrastructure pot (Fabian 23.11.): facilities are paid from it.
    pub fn infra(&self) -> f64 { self.infra_topf.unwrap_or_else(|| round_money(self.umsatz_prognose() * f("vereinswelt", "toepfe.infra_anteil") as f64)) }
    /// The wage pot: the yearly wage sum the club allows (share of the revenue plus what the board added or was moved).
    pub fn gehalt_topf(&self) -> f64 { self.world.wage_bill(self.own) + self.gehalt_frei() }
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
    /// Transfer budget the club's size gives: share of the revenue minus the reserve.
    pub fn transferbudget_echt(&self) -> f64 { round_money(self.umsatz_echt() * b("budget.transferanteil") * (1.0 - b("budget.reserve"))) }
    /// Where a year's money comes from (forecast): TV, sponsors, match days, advertising, merchandise, members, prizes so far.
    pub fn einnahmen_mix(&self) -> Vec<(&'static str, f64)> {
        let t = crate::inhalt::t;
        let heim = (self.world.leagues[self.league()].teams.len().max(2) - 1) as f64;
        let s = self.spiel_neutral();
        let praemien: f64 = self.book.iter().filter(|b| b.1 > 0.0 && (b.0.contains(t("vw.art.praemie_wettbewerb")) || b.0.contains(t("ui.game.siegpraemien")) || b.0.contains(t("ui.game.praemien_europapokal")))).map(|b| b.1).sum();
        vec![(t("vw.art.tv"), self.tv_monat() * 12.0), (t("vw.art.sponsoren"), self.sponsoren_jahr()), (t("vb.spieltag"), heim * (s.ein[0] + s.ein[1] + s.ein[2] + s.ein[3])),
            (t("vw.art.werbung"), heim * s.ein[4]), (t("vw.art.merchandising"), self.merch_posten().0 * 12.0), (t("mv.beitraege"), self.beitraege_monat() * 12.0), (t("vb.praemien"), praemien)]
    }
    /// At the start of a job: the budget by the club's size, and the mood of board and fans by its expectations.
    pub fn start_erwartung(&mut self) {
        self.transfer_budget = self.transfer_budget.max(self.transferbudget_echt());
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
        assert!(g.transfer_budget > 3.0 * k.transfer_budget, "{} {} {:?} {:?} {}", g.transfer_budget, k.transfer_budget, k.klasse(), g.klasse(), k.club().name);
        // the champion of a weaker league has far less than a top club, whatever his rank at home
        let bester = |key: &str| { let l = g.world.leagues.iter().find(|l| l.key == key).unwrap(); *l.teams.iter().max_by(|a, c| g.world.clubs[**a].level.total_cmp(&g.world.clubs[**c].level)).unwrap() };
        let s = Career::new(g.world.clone(), bester("SCOTLAND_D1_LEAGUE"), "T");
        assert_eq!(g.liga_staerke_faktor(), 1.0);
        assert!((10e6..50e6).contains(&s.transfer_budget), "{}: {}", s.club().name, s.transfer_budget);
        assert!(g.mensch.vorstand < k.mensch.vorstand && g.fans < k.fans, "a big club is harder at the start");
    }
}

/// Measuring: money of clubs of all sizes. `CALCIOM_WELT=<pesdb folder> cargo test --release budget_messen -- --ignored --nocapture` (else the built-in world).
#[cfg(test)]
mod messen {
    use super::*;
    #[test]
    #[ignore]
    fn budget_messen() {
        let w = match std::env::var("CALCIOM_WELT") { Ok(d) => crate::world::World::from_pesdb(std::path::Path::new(&d), 7).unwrap(), Err(_) => crate::world::testwelt(7) }; // roh
        let mut erste: Vec<usize> = (0..w.leagues.len()).filter(|&l| w.leagues[l].stufe <= 1).collect();
        erste.sort_by(|a, b| w.leagues[*b].level.total_cmp(&w.leagues[*a].level));
        eprintln!("{} leagues, {} clubs", w.leagues.len(), w.clubs.len());
        for &l in &erste { let g = &w.leagues[l]; eprintln!("L {:.1} st{} n{} {} | {} | {}", g.level, g.stufe, g.teams.len(), g.land, g.name, g.key); }
        let mut wahl: Vec<usize> = vec![];
        for n in ["Bayern", "Real Madrid", "Manchester City", "Chelsea", "Celtic", "Rangers", "Ajax", "PSV", "Feyenoord", "Club Brugge", "Anderlecht", "Benfica", "Porto", "Sporting", "Galatasaray", "Fenerbah", "Copenhag", "København", "Midtjylland", "Bodø", "Bodo", "Salzburg", "Basel", "Slavia", "Olympia", "Shakhtar", "Flamengo", "Palmeiras", "River Plate", "Al Hilal", "Al-Hilal", "Inter Miami", "Monterrey", "América", "Zenit", "Spartak", "Colo", "Atlético Nacional", "LDU", "Peñarol", "Alianza Lima", "Kawasaki", "Kobe", "Legia", "Dinamo Zagreb", "Boca Juniors", "Porto", "Barcelona SC", "Andorra", "Schalke", "Hamburg"] { // roh
            if let Some(c) = (0..w.clubs.len()).filter(|&c| w.clubs[c].name.contains(n) && w.leagues[w.clubs[c].league].stufe <= 2).max_by(|a, b| w.clubs[*a].level.total_cmp(&w.clubs[*b].level)) { if !wahl.contains(&c) { wahl.push(c); } }
        }
        // middle and smallest club of some leagues
        for &l in erste.iter().chain((0..w.leagues.len()).filter(|&l| w.leagues[l].stufe == 2).collect::<Vec<_>>().iter()) {
            let g = &w.leagues[l];
            if !["Deutschland", "Schottland", "Norwegen", "Dänemark", "England", "Niederlande"].contains(&g.land.as_str()) || g.teams.is_empty() { continue; }
            let mut t = g.teams.clone();
            t.sort_by(|a, b| w.clubs[*b].level.total_cmp(&w.clubs[*a].level));
            for x in [0, t.len() / 2, t.len() - 1] { if !wahl.contains(&t[x]) { wahl.push(t[x]); } }
        }
        let m = |x: f64| x / 1e6;
        eprintln!("club | league | land | tier | level | prestige | x | rel | umsatz_echt | revenue | balance | budget_echt | START | season 2 formula | umsatz_prognose");
        for c in wahl {
            let k = Career::new(w.clone(), c, "T");
            let (x, r) = k.klasse();
            let g = &k.world.leagues[k.league()];
            let s2 = (k.world.revenue(c) * 0.22).max(k.club().balance * 0.3).max(k.transferbudget_echt());
            eprintln!("{} | {} | {} | {} | {:.1} | {:.2} | {:.2} | {:.3} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1}", k.club().name, g.name, g.land, g.stufe, g.level, k.prestige(), x, r, m(k.umsatz_echt()), m(k.world.revenue(c)), m(k.club().balance), m(k.transferbudget_echt()), m(k.transfer_budget), m(s2), m(k.umsatz_prognose()));
        }
    }
}
