//! Financial fair play of the own club, wage limits per league and TV money by table place (ligaregeln.toml: `verlustgrenze`,
//! `kaderkosten`, `kaderkosten_sperre`, `gehaltsquote`, `gehaltsdeckel`, `deckel_ausnahmen`, `tv_spreizung`).
//! Three switches: ffp, gehaltsgrenzen, tv_platz. AI clubs keep their fee limit (transfers.toml [ffp]) and obey the wage limits.
use crate::game::*;
use crate::inhalt::t;
use crate::regeln::f;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// The account of the own club; it starts anew at a new club (part of Wirtschaft).
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Ffp {
    /// Result and revenue of the last three seasons.
    pub jahre: Vec<(f64, f64)>,
    /// Fees paid: player, fee, first season, years of the contract; spread over the contract.
    pub kaeufe: Vec<(usize, f64, u32, u32)>,
    /// 0 clean, 1 fine, 2 purchase ban for the summer, 3 ban for both windows and a points deduction.
    pub stufe: u8,
    pub sperre_bis: u32,
    /// Points to lose when the next season starts.
    pub abzug: i32,
    pub gewarnt: u32,
    /// Prize money of last season (counts as income until this season's is higher).
    pub praemien: f64,
}

fn r(k: &str) -> f64 { f("praemien", &format!("ffp.{k}")) as f64 } // roh
/// TV weight of a place: 1 on average, the first gets `s` times the last.
pub fn tv_gewicht(platz: usize, n: usize, s: f64) -> f64 {
    if n < 2 { return 1.0; }
    2.0 / (1.0 + s) * (1.0 + (s - 1.0) * (n - platz.clamp(1, n)) as f64 / (n - 1) as f64)
}

impl Career {
    fn im_europapokal(&self) -> bool { (0..self.world.cups.len()).any(|k| (1..=3).contains(&self.world.cups[k].kind) && self.world.europa_dabei(k, self.own)) }
    /// The squad cost limit (wages and spread fees as a share of the revenue) that counts for the own club; the stricter of league and UEFA.
    pub fn ffp_kaderkosten_grenze(&self) -> Option<f64> {
        let liga = self.world.finanz(self.league()).kaderkosten;
        let uefa = if self.im_europapokal() { self.world.ligaregeln.uefa.finanz.kaderkosten } else { None };
        match (liga, uefa) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) }
    }
    /// Allowed loss over three seasons, as a share of one season's revenue.
    pub fn ffp_verlustgrenze(&self) -> Option<f64> {
        let liga = self.world.finanz(self.league()).verlustgrenze;
        let uefa = if self.im_europapokal() { self.world.ligaregeln.uefa.finanz.verlustgrenze } else { None };
        match (liga, uefa) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) }
    }
    /// This season's share of the fees paid for players who are still here.
    pub fn ffp_abschreibung(&self) -> f64 {
        let s = self.world.season;
        self.wi.ffp.kaeufe.iter().filter(|k| s < k.2 + k.3 && self.world.players[k.0].team == self.own as i32).map(|k| k.1 / k.3.max(1) as f64).sum()
    }
    pub fn ffp_kauf(&mut self, p: usize, fee: f64, jahre: u32) {
        if fee > 0.0 { let s = self.world.season; self.wi.ffp.kaeufe.push((p, fee, s, jahre.max(1))); }
    }
    fn buch(&self, k: &str) -> f64 { let n = t(k); self.book.iter().filter(|b| b.0 == n).map(|b| b.1).sum() }
    fn preisgeld(&self) -> f64 { ["ui.game.siegpraemien", "ui.game.praemien_europapokal", "vw.art.praemie_wettbewerb"].iter().map(|k| self.buch(k)).sum() } // roh
    pub fn ffp_umsatz(&self) -> f64 { (self.umsatz_prognose() + self.preisgeld().max(self.wi.ffp.praemien)).max(1.0) }
    /// Squad cost as a share of the revenue.
    pub fn ffp_quote(&self) -> f64 { (self.gehaelter_netto() + self.ffp_abschreibung()) / self.ffp_umsatz() }
    /// The season's result for fair play: fees spread over the contracts; buildings and loans do not count.
    /// shortcut: a sale counts in full, the rest value of the sold player is not taken off.
    pub fn ffp_ergebnis(&self) -> f64 {
        let saldo: f64 = self.book.iter().map(|b| b.1).sum();
        let ohne: f64 = ["vw.art.ausbau", "vw.art.umbau", "nb.buchung", "kr.auszahlung", "kr.tilgung", "ui.game.abloesen_kauf", "ui.ffp.buchung"].iter().map(|k| self.buch(k)).sum(); // roh
        saldo - ohne - self.ffp_abschreibung()
    }
    /// Bought players are blocked until this day (free transfers, loans and contract extensions stay possible).
    pub fn ffp_sperre(&self) -> Option<u32> { (self.feature("ffp") && self.abs() < self.wi.ffp.sperre_bis).then_some(self.wi.ffp.sperre_bis) } // roh
    /// January: a word of warning when the limit is near, while there is still time to sell.
    pub fn ffp_monat(&mut self) {
        if !self.feature("ffp") || self.fired || !(184..=244).contains(&self.world.day) || self.wi.ffp.gewarnt == self.world.season + 1 { return; } // roh
        let (Some(g), q) = (self.ffp_kaderkosten_grenze(), self.ffp_quote()) else { return };
        if q < g * r("warnung_ab") { return; }
        self.wi.ffp.gewarnt = self.world.season + 1;
        self.msg(3, t("vw.figur.finanz"), t("ui.ffp.warnung.titel"), &crate::tf!("ui.ffp.warnung.text", prozent(q), prozent(g)), Action::None);
    }
    /// Season end: the result goes into the three-year account, a breach leads to the next sanction, a clean season one step back.
    pub fn ffp_saison(&mut self) {
        if !self.feature("ffp") || self.fired { return; } // roh
        let u = self.ffp_umsatz();
        let erg = self.ffp_ergebnis();
        let q = self.ffp_quote();
        self.wi.ffp.jahre.push((erg, u));
        if self.wi.ffp.jahre.len() > 3 { self.wi.ffp.jahre.remove(0); }
        let n = self.wi.ffp.jahre.len() as f64;
        let verlust = -self.wi.ffp.jahre.iter().map(|x| x.0).sum::<f64>();
        let mittel = self.wi.ffp.jahre.iter().map(|x| x.1).sum::<f64>() / n;
        let zu_teuer = self.ffp_kaderkosten_grenze().map_or(0.0, |g| ((q - g) * u).max(0.0));
        let zu_rot = self.ffp_verlustgrenze().map_or(0.0, |g| (verlust - g * mittel).max(0.0));
        let drueber = zu_teuer.max(zu_rot);
        self.wi.ffp.praemien = self.preisgeld();
        let s = self.world.season;
        self.wi.ffp.kaeufe.retain(|k| s + 1 < k.2 + k.3);
        if drueber <= 0.0 { self.wi.ffp.stufe = self.wi.ffp.stufe.saturating_sub(1); return; }
        self.wi.ffp.stufe = (self.wi.ffp.stufe + 1).min(3);
        let st = self.wi.ffp.stufe;
        let strafe = round_money((drueber * r("strafe_anteil")).min(u * r("strafe_max")));
        if strafe > 0.0 { self.book(t("ui.ffp.buchung"), -strafe); }
        if st >= 2 { self.wi.ffp.sperre_bis = abs_day(s + 1, if st == 2 { WINDOWS[0].1 } else { WINDOWS[1].1 } + 1); }
        if st >= 3 { self.wi.ffp.abzug = r(crate::id("punktabzug")) as i32; }
        let grund = if zu_teuer >= zu_rot { crate::tf!("ui.ffp.grund.kader", prozent(q), prozent(self.ffp_kaderkosten_grenze().unwrap_or(0.0))) } else { crate::tf!("ui.ffp.grund.verlust", money(verlust), money(self.ffp_verlustgrenze().unwrap_or(0.0) * mittel)) };
        let folge = match st { 1 => t("ui.ffp.folge.1").to_string(), 2 => t("ui.ffp.folge.2").to_string(), _ => crate::tf!("ui.ffp.folge.3", r(crate::id("punktabzug")) as i32) };
        self.msg(5, t("vw.figur.finanz"), t("ui.ffp.titel"), &format!("{grund} {} {folge}", crate::tf!("ui.ffp.strafe", money(strafe))), Action::None);
        self.klima(0.0, -2.0, f("praemien", "ffp.vorstand"), t("ui.ffp.titel"));
    }
    /// After the new season's tables are set up: the points deduction.
    pub fn ffp_abzug_setzen(&mut self) {
        let a = std::mem::take(&mut self.wi.ffp.abzug);
        if a > 0 && self.feature("ffp") { let (l, own) = (self.league(), self.own); self.world.leagues[l].deduct.push((own, a)); } // roh
    }

    // ------------------------------------------------------------ wage limits
    /// Highest share of the income for wages: the club's own frame, or the league's rule where it is stricter.
    pub fn gehaltsquote(&self) -> f64 {
        // what the club can put into wages without a loss (vereinsgeld.rs); a save from before keeps the old share
        let eigen = if self.world.geld > 0 { self.world.lohn_grenze(self.own) } else { f("vereinswelt", "budget.gehaltsquote") as f64 };
        if !self.feature("gehaltsgrenzen") { return eigen; } // roh
        self.world.finanz(self.league()).gehaltsquote.map_or(eigen, |g| g.min(eigen))
    }
    /// Wages of a club that count against the cap (the best paid outside it), with one wage swapped for another.
    fn deckel_summe(&self, c: usize, ausnahmen: usize, neu: f64, alt: f64) -> f64 {
        let mut v: Vec<f64> = self.world.clubs[c].squad.iter().filter(|&&p| self.world.players[p].youth == 0).map(|&p| self.world.players[p].wage).collect();
        if alt > 0.0 { if let Some(i) = v.iter().position(|&x| x == alt) { v.remove(i); } }
        if neu > 0.0 { v.push(neu); }
        v.sort_by(|a, b| b.total_cmp(a));
        v.iter().skip(ausnahmen).sum()
    }
    /// The league's salary cap in the game's money: so many times the average of the other clubs.
    pub fn gehaltsdeckel(&self, c: usize) -> Option<(f64, usize)> {
        if !self.feature("gehaltsgrenzen") { return None; } // roh
        let l = self.world.clubs[c].league;
        let r = self.world.finanz(l);
        let (faktor, aus) = (r.gehaltsdeckel?, r.deckel_ausnahmen.unwrap_or(0));
        let v: Vec<f64> = self.world.leagues[l].teams.iter().filter(|&&x| x != c).map(|&x| self.deckel_summe(x, aus, 0.0, 0.0)).collect();
        (!v.is_empty()).then(|| (v.iter().sum::<f64>() / v.len() as f64 * faktor, aus))
    }
    /// May club `c` pay `neu` instead of `alt`? Not when the wages that count then lie above the cap and have grown.
    pub fn deckel_haelt(&self, c: usize, neu: f64, alt: f64) -> bool {
        let Some((g, aus)) = self.gehaltsdeckel(c) else { return true };
        let nachher = self.deckel_summe(c, aus, neu, alt);
        nachher <= g || nachher <= self.deckel_summe(c, aus, 0.0, 0.0)
    }
    /// AI clubs: the league's wage share, but never below what the league's clubs pay on average (a world with other money must not freeze).
    pub fn gehaltsquote_ki(&self, c: usize) -> f64 {
        let std = if self.world.geld > 0 { self.world.lohn_grenze(c) } else { f("kaderschutz", "geld.gehalt_quote") as f64 };
        let l = self.world.clubs[c].league;
        let Some(g) = self.world.finanz(l).gehaltsquote.filter(|_| self.feature("gehaltsgrenzen")) else { return std }; // roh
        let (w, u) = self.world.leagues[l].teams.iter().fold((0.0, 0.0), |a, &x| (a.0 + self.world.wage_bill(x), a.1 + self.world.revenue(x)));
        g.max(w / u.max(1.0)).min(std)
    }
    /// Leagues that check the squad cost before they register a player (Italy).
    pub fn kaderkosten_gesperrt(&self, mehr: f64) -> Option<f64> {
        if !self.feature("gehaltsgrenzen") || mehr <= 0.0 { return None; } // roh
        let r = self.world.finanz(self.league());
        let g = r.kaderkosten.filter(|_| r.kaderkosten_sperre.unwrap_or(false))?;
        (self.ffp_quote() + mehr / self.ffp_umsatz() > g).then_some(g)
    }

    // ------------------------------------------------------------ TV money
    /// The club's yearly TV money at an average place: the league's average (vereinsgeld.rs) and parachute money.
    pub fn tv_grund(&self) -> f64 {
        let l = self.league();
        let jahr = self.world.fallschirm.get(&self.own).copied().unwrap_or(0) as usize;
        let schirm = if jahr == 0 { 0.0 } else { self.world.fallschirm_tabelle(l).and_then(|a| a.get(jahr - 1)).and_then(|v| v.as_f64()).unwrap_or(0.0) * 1e6 };
        self.world.liga_geld(l).tv_mittel(self.world.leagues[l].teams.len()) + schirm
    }
    /// How far the TV money of a place lies from `tv_grund` (0 = average).
    pub fn tv_abweichung(&self, platz: usize) -> f64 {
        let l = self.league();
        let n = self.world.leagues[l].teams.len();
        if self.world.geld == 0 { return tv_gewicht(platz, n, self.tv_spreizung()) - 1.0; }
        let lg = self.world.liga_geld(l);
        (lg.tv_platz(platz, n) - lg.tv_mittel(n)) / self.tv_grund().max(1.0)
    }
    /// Deviation of the TV money by the current place (0 = average); counts from the fifth match on.
    pub fn tv_platz_anteil(&self) -> f64 {
        let table = self.world.table(self.league());
        let n = table.len();
        match table.iter().position(|r| r.club == self.own) {
            Some(i) if table[i].p >= 5 => self.tv_abweichung(i + 1) * (1.0 - f("praemien", "liga_tv.zuschlag_faktor") as f64),
            // before that the place the club's strength stands for (the world's TV money of the season)
            Some(_) if self.world.geld > 0 => { let m = self.tv_grund(); if m > 0.0 { (self.club().tv - m) / m } else { 0.0 } }
            _ => 0.0,
        }
    }
    /// The TV money of the whole season for the forecast: the expected place's money moves towards the current place's as the
    /// league goes on. One month's money times twelve would book a bad start for a whole year.
    pub fn tv_jahr(&self) -> f64 {
        if !self.feature("tv_platz") { return self.tv_monat() * 12.0; } // roh
        let grund = self.tv_grund_monat() * 12.0;
        let erwartet = if self.world.geld > 0 { self.club().tv } else { grund };
        let l = self.league();
        let tab = self.world.table(l);
        let Some(i) = tab.iter().position(|r| r.club == self.own) else { return erwartet };
        let spiele = self.world.leagues[l].fixtures.iter().filter(|x| x.h == self.own || x.a == self.own).count().max(1);
        // below the average no season's end pays the held back share (praemien.rs tv_zuschlag_saison)
        let d = self.tv_abweichung(i + 1);
        let d = if d < 0.0 { d * (1.0 - f("praemien", "liga_tv.zuschlag_faktor") as f64) } else { d };
        erwartet + (grund * (1.0 + d) - erwartet) * (tab[i].p as f64 / spiele as f64).min(1.0)
    }
    /// Season end: the other clubs' TV money moves with their place, against the place their TV income stands for. Nothing is added or lost.
    pub fn tv_platz_ki(&mut self) {
        if !self.feature("tv_platz") { return; } // roh
        for l in 0..self.world.leagues.len() {
            let tab: Vec<usize> = self.world.table(l).iter().map(|r| r.club).filter(|&c| c != self.own && self.world.erste_von(c).is_none()).collect();
            let n = tab.len();
            if n < 2 || self.world.leagues[l].fixtures.iter().all(|f| f.hg < 0) { continue; }
            let lg = self.world.liga_geld(l);
            let mut nach_tv = tab.clone();
            nach_tv.sort_by(|a, b| self.world.clubs[*b].tv.total_cmp(&self.world.clubs[*a].tv));
            for (i, &c) in tab.iter().enumerate() {
                let j = nach_tv.iter().position(|&x| x == c).unwrap_or(i);
                self.world.clubs[c].balance += lg.tv_platz(i + 1, n) - lg.tv_platz(j + 1, n);
            }
        }
    }
}
/// A share as a percentage without decimals.
pub fn prozent(x: f64) -> String { format!("{:.0} %", x * 100.0) }

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); c.wirtschaft_an(); c }
    fn regel(c: &mut Career, x: impl Fn(&mut crate::ligaregeln::FinanzDatei)) {
        let mut d = (*c.world.ligaregeln).clone();
        d.land.clear();
        d.uefa.finanz = Default::default();
        x(&mut d.standard.finanz);
        c.world.ligaregeln = std::sync::Arc::new(d);
    }
    #[test]
    fn strafen_steigern_sich_und_klingen_ab() {
        let mut c = karriere();
        regel(&mut c, |r| { r.kaderkosten = Some(0.2); r.verlustgrenze = None; });
        c.wi.ffp.kaeufe.push((c.world.clubs[0].squad[0], c.ffp_umsatz() * 4.0, 0, 4));
        let k0 = c.club().balance;
        c.ffp_saison();
        assert!(c.wi.ffp.stufe == 1 && c.club().balance < k0 && c.ffp_sperre().is_none(), "first a fine");
        c.ffp_saison();
        assert!(c.wi.ffp.stufe == 2 && c.ffp_sperre().is_some(), "then the purchase ban");
        let fremd = (0..c.world.players.len()).find(|&p| c.world.players[p].team > 0).unwrap();
        assert_eq!(c.can_open(fremd).unwrap_err(), crate::tf!("ui.ffp.sperre", c.wi.ffp.sperre_bis - c.abs()));
        c.ffp_saison();
        c.ffp_abzug_setzen();
        assert!(c.world.leagues[c.league()].deduct.iter().any(|d| d.0 == 0 && d.1 == 6), "then points");
        regel(&mut c, |r| { r.kaderkosten = None; r.verlustgrenze = None; });
        c.ffp_saison();
        assert_eq!(c.wi.ffp.stufe, 2, "a clean season: one step back");
        c.aus.push("ffp".into());
        assert!(c.ffp_sperre().is_none(), "switched off: no ban");
    }
    #[test]
    fn gehaltsgrenzen_greifen() {
        let mut c = karriere();
        let lohn = c.world.players[c.world.clubs[0].squad[0]].wage;
        regel(&mut c, |r| { r.gehaltsdeckel = Some(0.01); r.deckel_ausnahmen = Some(1); });
        assert!(!c.deckel_haelt(0, lohn, 0.0) && c.deckel_haelt(0, lohn * 0.9, lohn), "above the cap only cheaper");
        regel(&mut c, |r| { r.gehaltsquote = Some(0.1); });
        assert_eq!(c.gehaltsquote(), 0.1);
        c.aus.push("gehaltsgrenzen".into());
        assert!(c.gehaltsquote() > 0.5 && c.deckel_haelt(0, lohn, 0.0));
    }
    #[test]
    fn fernsehgeld_nach_platz() {
        for s in [1.6, 2.7, 4.0] {
            assert!(((1..=18).map(|p| tv_gewicht(p, 18, s)).sum::<f64>() - 18.0).abs() < 1e-9);
            assert!((tv_gewicht(1, 18, s) / tv_gewicht(18, 18, s) - s).abs() < 1e-9);
        }
        let mut c = karriere();
        let summe = |c: &Career| c.world.clubs.iter().map(|x| x.balance).sum::<f64>();
        for l in 0..c.world.leagues.len() { for x in c.world.leagues[l].fixtures.iter_mut() { x.hg = (x.h % 4) as i8; x.ag = (x.a % 3) as i8; } }
        let (vor, b1) = (summe(&c), c.world.clubs.iter().map(|x| x.balance).collect::<Vec<_>>());
        c.tv_platz_ki();
        assert!((summe(&c) - vor).abs() < 1.0, "nothing added or lost");
        assert!(c.world.clubs.iter().zip(&b1).any(|(x, b)| (x.balance - b).abs() > 1000.0));
    }
    /// The forecast fell from 167 to 67 million within a month: from the fifth match on it took one month's TV money by the
    /// place of that day times twelve.
    #[test]
    fn schlechter_start_senkt_die_tv_prognose_nur_anteilig() {
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.name.contains("Bayern")).unwrap();
        let mut c = Career::new(w, own, "Test");
        assert!(c.world.geld > 0 && c.feature("tv_platz"));
        let l = c.league();
        let tv = |c: &Career| c.einnahmen_mix()[0].1;
        let spiele: Vec<usize> = { let f = &c.world.leagues[l].fixtures; let mut v: Vec<usize> = (0..f.len()).filter(|&i| f[i].h == own || f[i].a == own).collect(); v.sort_by_key(|&i| f[i].day); v };
        let spielen = |c: &mut Career, n: usize, sieg: bool| for &i in &spiele[..n] { let f = &mut c.world.leagues[l].fixtures[i]; (f.hg, f.ag) = if (f.h == own) == sieg { (3, 0) } else { (0, 3) }; };
        let vor = tv(&c);
        spielen(&mut c, 5, false);
        let jetzt = tv(&c);
        assert!(jetzt < vor && jetzt > vor * 0.8, "five defeats: {} -> {}", money(vor), money(jetzt));
        // after the last match the forecast is what the place pays: month by month, and the extra for a good place
        spielen(&mut c, spiele.len(), false);
        assert!((tv(&c) - c.tv_monat() * 12.0).abs() < 1.0, "last: {} {}", money(tv(&c)), money(c.tv_monat() * 12.0));
        spielen(&mut c, spiele.len(), true);
        assert!((tv(&c) - c.tv_grund() * (1.0 + c.tv_abweichung(1))).abs() < 1.0, "champion: {}", money(tv(&c)));
    }
    /// The TV money fell from 40 to 23 million after a good European season: prizes, sales and loans counted as regular
    /// income and pulled the money scale down.
    #[test]
    fn preisgeld_senkt_das_fernsehgeld_nicht() {
        let lauf = |extra: &str| {
            let mut c = karriere();
            for _ in 0..6 { c.wirtschaft_monat(); if !extra.is_empty() { c.book(t(extra), 20e6); } }
            c.skala()
        };
        let ohne = lauf("");
        for k in ["ui.game.praemien_europapokal", "vw.art.praemie_wettbewerb", "ui.game.abloesen_verkauf", "kr.auszahlung"] { assert!((lauf(k) - ohne).abs() < 1e-9, "{k}"); }
    }
}
