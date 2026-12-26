//! One revenue per club for the computer and the person (Fabian 25.12.2026): the league's average, the club's size in it,
//! real figures of the big clubs, the national TV money by place. Wages, running costs, cash and the transfer budget follow
//! from it, so every club stands on its own feet. All numbers in assets/regeln/vereinsgeld.toml.
use crate::mensch::arr;
use crate::regeln::{f, wert, wert_oder};
use crate::world::*;

fn g(k: &str) -> f64 { f("vereinsgeld", k) as f64 } // roh
fn paar(k: &str) -> (f64, f64) { let a = arr("vereinsgeld", k); (a[0].as_f64().unwrap(), a[1].as_f64().unwrap()) } // roh
/// The money rules a save follows: 0 the ones before 25.12.2026, 1 without real amateur leagues (until the next season starts).
const OHNE_AMATEURE: u8 = 1;
pub const STAND: u8 = 2;

/// What a club of a league earns on average (€) and how it is used. `profi`: 0 amateurs … 1 a league of full professionals.
#[derive(Clone, Debug)]
pub struct LigaGeld { pub umsatz: f64, pub tv: (f64, f64), pub form: f64, pub gehalt: f64, pub marge: f64, pub budget: f64, pub profi: f64 }
impl LigaGeld {
    /// National TV money of a place (1 = first of `n`).
    pub fn tv_platz(&self, platz: usize, n: usize) -> f64 {
        let t = if n < 2 { 0.5 } else { (n - platz.clamp(1, n)) as f64 / (n - 1) as f64 };
        self.tv.1 + (self.tv.0 - self.tv.1) * t.powf(self.form)
    }
    pub fn tv_mittel(&self, n: usize) -> f64 { (1..=n.max(1)).map(|p| self.tv_platz(p, n)).sum::<f64>() / n.max(1) as f64 }
}

impl World {
    /// The money of league `l`: the table's figures, else an estimate from the league's strength.
    pub fn liga_geld(&self, l: usize) -> LigaGeld {
        let lg = &self.leagues[l];
        let (land, stufe) = (crate::nationen::schluessel(&lg.land), lg.stufe.max(1));
        let zeile = arr("vereinsgeld", crate::id("liga")).iter().find(|z| z["land"].as_str() == Some(land) && z["stufe"].as_u64() == Some(stufe as u64)); // roh
        let x = |k: &str| zeile.and_then(|z| z[k].as_f64()).unwrap_or_else(|| g(&format!("andere.{k}"))); // roh
        let umsatz = match zeile {
            Some(z) => z["umsatz"].as_f64().unwrap() * 1e6, // roh
            None => {
                let mut u = g("andere.basis") * ((lg.level as f64 - g("andere.bezug")) / g("andere.teiler")).exp(); // roh
                let boden = g("andere.boden"); // roh
                let oben = self.ueber_index(l).filter(|&o| o != l && self.leagues[o].stufe < lg.stufe).map(|o| self.liga_geld(o).umsatz / 1e6);
                if let Some(o) = oben { u = u.min(o * g("andere.unter")); } // roh
                // small leagues get half of the one above, so every promotion brings more
                if stufe > 1 && u < boden { u = oben.map_or(boden * g("andere.haelfte").powi(stufe as i32 - 1), |o| o * g("andere.haelfte")).min(boden); } // roh
                (if stufe > 1 { u } else { u.max(boden) }) * 1e6
            }
        };
        let bis = g("amateur.bis"); // roh
        let profi = if zeile.is_some() { 1.0 } else { ((umsatz / 1e6 - bis) / (g("andere.boden") - bis)).clamp(0.0, 1.0) }; // roh
        let (mut tv, form) = match zeile.and_then(|z| z["tv"].as_array()) { // roh
            Some(a) => ((a[0].as_f64().unwrap() * 1e6, a[1].as_f64().unwrap() * 1e6), zeile.and_then(|z| z["form"].as_f64()).unwrap_or(1.0)), // roh
            None => { let (m, s) = (umsatz * g("andere.tv") * profi, g("andere.spreizung")); ((2.0 * m * s / (1.0 + s), 2.0 * m / (1.0 + s)), 1.0) } // roh
        };
        let mut form = form;
        // a spread somebody set in ligaregeln.toml counts, around the same average
        if let Some(s) = self.finanz(l).tv_spreizung {
            let n = lg.teams.len();
            let m = LigaGeld { umsatz, tv, form, gehalt: 0.0, marge: 0.0, budget: 0.0, profi }.tv_mittel(n);
            (tv, form) = ((2.0 * m * s / (1.0 + s), 2.0 * m / (1.0 + s)), 1.0);
        }
        LigaGeld { umsatz, tv, form, gehalt: x(crate::id("gehalt")) - g("amateur.gehalt") * (1.0 - profi), marge: x(crate::id("marge")) + g("amateur.marge") * (1.0 - profi), budget: x(crate::id("budget")) * profi, profi } // roh
    }
    /// A club of an amateur league: no transfer budget, the same for the computer and the person.
    pub fn amateur(&self, c: usize) -> bool { self.geld >= STAND && self.liga_geld(self.clubs[c].league).profi <= 0.0 }
    /// The transfer budget a club names in talks about a coach's job.
    pub fn job_budget(&self, c: usize) -> f64 { if self.amateur(c) { 0.0 } else { round_money(self.revenue(c) * 0.22) } }
    /// How small a club is against the smallest that pays a full staff, 0 … 1 (1: that size or bigger).
    pub fn klein(&self, c: usize) -> f64 { if self.geld < STAND { 1.0 } else { (self.revenue(c) / 1e6 / g("amateur.klein_ab")).clamp(0.0, 1.0) } } // roh
    /// The wage of `p` above what club `c` pays today, while the contract from before the change-over runs (geld_umstellen).
    fn altvertrag_von(&self, p: usize, c: usize) -> f64 {
        self.altvertrag.get(&p).filter(|a| a.0 == c && a.1 == self.players[p].contract_end).map_or(0.0, |a| a.2)
    }
    /// What the board of club `c` adds a year for those contracts.
    pub fn zuschuss(&self, c: usize) -> f64 {
        if self.altvertrag.is_empty() { return 0.0; }
        self.clubs[c].squad.iter().map(|&p| self.altvertrag_von(p, c)).sum()
    }
    /// The wage a player holds against an offer of club `c`: an amateur club cannot match his old pay, neither for a free agent
    /// nor when a contract from before the change-over ends.
    pub fn lohn_basis(&self, p: usize, c: usize) -> f64 {
        let pl = &self.players[p];
        if pl.team < 0 && self.amateur(c) || self.altvertrag_von(p, c) > 0.0 { 0.0 } else { pl.wage }
    }
    /// The first teams of a league, the strongest first (their expected table).
    fn liga_rang(&self, l: usize) -> Vec<usize> {
        let mut t: Vec<usize> = self.leagues[l].teams.iter().copied().filter(|&c| self.erste_von(c).is_none()).collect();
        t.sort_by(|a, b| self.clubs[*b].level.total_cmp(&self.clubs[*a].level).then(a.cmp(b)));
        t
    }
    /// Real revenue (€) of the known clubs in this world, found by country and name (the strongest club that carries it).
    fn echte_umsaetze(&self) -> std::collections::HashMap<usize, f64> {
        let mut m = std::collections::HashMap::new();
        for (land, vereine) in wert("vereinsgeld", crate::id("echt")).as_object().into_iter().flatten() { // roh
            let dort: Vec<usize> = (0..self.clubs.len()).filter(|&c| crate::nationen::schluessel(&self.leagues[self.clubs[c].league].land) == land && self.erste_von(c).is_none()).collect();
            for (n, u) in vereine.as_object().into_iter().flatten() {
                let Some(&c) = dort.iter().filter(|&&c| self.clubs[c].name.contains(n.as_str()) && !m.contains_key(&c)).max_by(|a, b| self.clubs[**a].level.total_cmp(&self.clubs[**b].level)) else { continue };
                let tief = if self.leagues[self.clubs[c].league].stufe > 1 { g("verein.tiefer") } else { 1.0 - g("verein.europa_abzug") }; // roh
                m.insert(c, u.as_f64().unwrap_or(0.0) * 1e6 * tief);
            }
        }
        m
    }
    /// Share of the revenue that normally goes into the players' wages: big clubs a little less.
    fn lohn_quote(&self, c: usize, lg: &LigaGeld) -> f64 {
        (lg.gehalt * (self.revenue(c) / lg.umsatz).max(0.05).powf(g("verein.groesse_gehalt"))).clamp(0.2, 0.7) // roh
    }
    /// A career's start: revenue, wages, running costs and cash of every club.
    pub fn geld_start(&mut self) {
        let echt = self.echte_umsaetze();
        self.umsaetze_setzen(&echt, false);
        self.lohnniveau_setzen(false, false);
        for c in 0..self.clubs.len() { for p in self.clubs[c].squad.clone() { let lv = self.lohnniveau(c); self.players[p].wage = fair_wage(&self.players[p], lv); } }
        for c in 0..self.clubs.len() {
            self.betrieb_nach_gehalt(c);
            self.clubs[c].balance = self.start_kasse(c) * self.rng.range(0.9, 1.2) as f64;
        }
        self.geld = STAND;
    }
    /// Cash at the season's start that covers the transfer budget and a reserve.
    pub fn start_kasse(&self, c: usize) -> f64 {
        if self.erste_von(c).is_some() { return 0.0; }
        self.revenue(c) * (self.budget_anteil_umsatz(c) * g("kasse.ueber_budget") + g("kasse.reserve") + g("amateur.reserve") * (1.0 - self.liga_geld(self.clubs[c].league).profi)) // roh
    }
    /// Transfer budget as a share of the revenue; the fourth tier has a quarter of the third's (Fabian 04.12.), and so on.
    pub fn budget_anteil_umsatz(&self, c: usize) -> f64 {
        let l = self.clubs[c].league;
        let (lg, tief) = (self.liga_geld(l), self.leagues[l].stufe as i32 - 3);
        if tief <= 0 { return lg.budget; }
        let mut o = l;
        for _ in 0..tief { o = self.ueber_index(o).unwrap_or(o); }
        lg.budget * (crate::regeln::f("budget_start", "tiefe.je_stufe_unter_3") as f64).powi(tief) * (self.liga_geld(o).umsatz / lg.umsatz).max(1.0) // roh
    }
    /// `nur_klein`: only the leagues below full professionals.
    fn umsaetze_setzen(&mut self, echt: &std::collections::HashMap<usize, f64>, nur_klein: bool) {
        for l in 0..self.leagues.len() {
            let lg = self.liga_geld(l);
            let (lo, hi) = paar(if lg.profi < 1.0 { "amateur.grenzen" } else { "verein.grenzen" }); // roh
            if nur_klein && lg.profi >= 1.0 { continue; }
            let t = self.liga_rang(l);
            let n = t.len();
            if n > 0 {
                let mittel = t.iter().map(|&c| self.clubs[c].level as f64).sum::<f64>() / n as f64;
                let frei: Vec<usize> = t.iter().copied().filter(|c| !echt.contains_key(c)).collect();
                let bekannt: f64 = t.iter().filter_map(|c| echt.get(c)).sum();
                let rest = (lg.umsatz * n as f64 - bekannt).max(lg.umsatz * 0.35 * frei.len() as f64);
                let gew = |c: usize| ((self.clubs[c].level as f64 - mittel) / g("verein.teiler")).exp().clamp(lo, hi); // roh
                let summe: f64 = frei.iter().map(|&c| gew(c)).sum::<f64>().max(1e-9);
                let umsatz: Vec<f64> = t.iter().map(|&c| echt.get(&c).copied().unwrap_or_else(|| rest * gew(c) / summe)).collect();
                for (i, (&c, u)) in t.iter().zip(umsatz).enumerate() {
                    let tv = lg.tv_platz(i + 1, n);
                    let uebrig = (u - tv).max(g("verein.uebriges_boden") * u); // roh
                    let cl = &mut self.clubs[c];
                    (cl.tv, cl.gate, cl.comm) = (tv, uebrig * g("verein.spieltag"), uebrig * (1.0 - g("verein.spieltag"))); // roh
                }
            }
            for c in self.leagues[l].teams.clone() {
                if self.erste_von(c).is_none() { continue; }
                let u = lg.umsatz * g("verein.zweite"); // roh
                let cl = &mut self.clubs[c];
                (cl.tv, cl.gate, cl.comm, cl.opex, cl.balance) = (0.0, u * 0.5, u * 0.5, u * 0.5, 0.0);
            }
        }
    }
    /// Running costs that leave the league's margin after the wages of today.
    fn betrieb_nach_gehalt(&mut self, c: usize) {
        if self.erste_von(c).is_some() { return; }
        let (u, lg) = (self.revenue(c), self.liga_geld(self.clubs[c].league));
        self.clubs[c].opex = (u * (1.0 - lg.marge) - (self.wage_bill(c) - self.zuschuss(c))).clamp(0.15 * u, 0.8 * u);
    }
    /// The wage level of a club for `fair_wage` (a league strength in the old scale: 68 is factor 1). Old saves: the league's strength.
    pub fn lohnniveau(&self, c: usize) -> f32 {
        let cl = &self.clubs[c];
        if cl.lohn != 0.0 { cl.lohn } else { self.leagues[cl.league].level.clamp(55.5, 72.7) } // 0.5 … 1.3, as before
    }
    /// Sets every club's wage level so that its squad costs what its revenue carries; `sanft`: half way from the old level.
    fn lohnniveau_setzen(&mut self, sanft: bool, nur_klein: bool) {
        let (unten, hi) = paar("verein.lohn_grenzen"); // roh
        for l in 0..self.leagues.len() {
            let lg = self.liga_geld(l);
            if nur_klein && lg.profi >= 1.0 { continue; }
            let lo = if lg.profi < 1.0 { g("amateur.lohn_unten") } else { unten }; // roh
            let t = self.liga_rang(l);
            let zahl: Vec<(f64, f64)> = t.iter().map(|&c| {
                let basis: f64 = self.clubs[c].squad.iter().map(|&p| &self.players[p]).filter(|p| p.youth == 0).map(|p| fair_wage(p, 68.0)).sum();
                (self.lohn_quote(c, &lg) * self.revenue(c) * (1.0 + g("reich.gehalt") * self.ueberschuss(c) as f64), basis.max(1e5)) // roh
            }).collect();
            let liga = if t.is_empty() { 1.0 } else { zahl.iter().map(|x| x.0).sum::<f64>() / zahl.iter().map(|x| x.1).sum::<f64>() };
            for (&c, (ziel, basis)) in t.iter().zip(zahl) {
                let neu = 68.0 + 18.0 * (ziel / basis).clamp(liga * lo, liga * hi).ln() as f32;
                let alt = self.clubs[c].lohn;
                self.clubs[c].lohn = if sanft && alt != 0.0 { (alt + neu) / 2.0 } else { neu };
            }
            for c in self.leagues[l].teams.clone() { if self.erste_von(c).is_some() { self.clubs[c].lohn = 68.0 + 18.0 * (liga * lo).ln() as f32; } }
        }
    }
    /// How rich a club is for its size, 0 … 1: its cash against its revenue.
    pub fn ueberschuss(&self, c: usize) -> f32 {
        let x = self.clubs[c].balance / self.revenue(c).max(1.0);
        ((x - g("reich.ab")) / (g("reich.voll") - g("reich.ab"))).clamp(0.0, 1.0) as f32 // roh
    }
    /// Regulars seldom leave a rich league for a poorer one, it can't pay them the same: 1 for a league with as much money or more.
    pub fn liga_lockt(&self, von: usize, nach: usize) -> f32 {
        if von == nach { return 1.0; }
        (self.liga_geld(nach).umsatz / self.liga_geld(von).umsatz.max(1.0)).min(1.0).powf(g("reich.liga_hoch")) as f32 // roh
    }
    /// Highest share of the revenue a club can put into wages without a loss.
    pub fn lohn_grenze(&self, c: usize) -> f64 { (1.0 - self.clubs[c].opex / self.revenue(c).max(1.0)).clamp(0.3, 0.8) }
    /// Average income beside TV of the first teams of a league.
    fn uebriges_schnitt(&self, l: usize) -> f64 { let lg = self.liga_geld(l); (lg.umsatz - lg.tv_mittel(self.leagues[l].teams.len())).max(lg.umsatz * 0.1) }
    /// Season end, before anybody moves: a club that did better than its size grows a little, a worse one shrinks.
    pub fn geld_erfolg(&mut self, tabellen: &[Vec<Row>]) {
        for t in tabellen {
            let t: Vec<usize> = t.iter().filter(|r| r.p > 0).map(|r| r.club).filter(|&c| self.erste_von(c).is_none()).collect();
            let mut gross = t.clone();
            gross.sort_by(|a, b| (self.clubs[*b].gate + self.clubs[*b].comm).total_cmp(&(self.clubs[*a].gate + self.clubs[*a].comm)));
            for (platz, &c) in t.iter().enumerate() {
                let erwartet = gross.iter().position(|&x| x == c).unwrap_or(platz);
                let z = 1.0 + (g("wandel.erfolg") * (erwartet as f64 - platz as f64) / t.len() as f64).clamp(-g("wandel.grenze"), g("wandel.grenze")); // roh
                let cl = &mut self.clubs[c];
                cl.gate *= z; cl.comm *= z;
            }
        }
    }
    /// Promotion or relegation: tickets and advertising follow the new league part of the way, the relegated get parachute money.
    pub fn geld_ligawechsel(&mut self, c: usize, von: usize, nach: usize) {
        if self.erste_von(c).is_some() { return; }
        let (a, n) = (self.uebriges_schnitt(von), self.uebriges_schnitt(nach));
        let (lo, hi) = paar("wandel.ligawechsel_grenzen"); // roh
        let mut z = (n / a).powf(g("wandel.ligawechsel")).clamp(lo, hi); // roh
        let jetzt = self.clubs[c].gate + self.clubs[c].comm;
        if n > a { z = z.max(n * g("wandel.aufsteiger_boden") / jetzt.max(1.0)); } // roh
        let cl = &mut self.clubs[c];
        cl.gate *= z; cl.comm *= z;
        self.fallschirm.remove(&c);
        if n < a && self.leagues[von].stufe <= 1 && self.fallschirm_tabelle(von).is_some() { self.fallschirm.insert(c, 0); }
    }
    pub fn fallschirm_tabelle(&self, l: usize) -> Option<&'static Vec<serde_json::Value>> {
        wert_oder("vereinsgeld", &format!("fallschirm.{}", crate::nationen::schluessel(&self.leagues[l].land))).and_then(|v| v.as_array()) // roh
    }
    /// A new season: TV money by the expected place, parachutes, running costs and wage levels. Contracts stay as they are.
    /// Computer clubs with far more than they need: `[reich]` says what goes into stadium, debts and owners.
    pub fn geld_saison(&mut self, own: usize) {
        for c in (0..self.clubs.len()).filter(|&c| c != own) {
            let zuviel = self.clubs[c].balance - self.revenue(c) * g("reich.kasse_hoechstens"); // roh
            if zuviel > 0.0 { self.clubs[c].balance -= zuviel * g("reich.abfluss"); } // roh
        }
        for l in 0..self.leagues.len() {
            let lg = self.liga_geld(l);
            let t = self.liga_rang(l);
            for (i, &c) in t.iter().enumerate() {
                let anteil = self.clubs[c].opex / self.revenue(c).max(1.0);
                self.clubs[c].tv = lg.tv_platz(i + 1, t.len());
                let ohne = self.revenue(c);
                let ueblich = 1.0 - self.lohn_quote(c, &lg) - lg.marge;
                self.clubs[c].opex = ohne * (anteil + (ueblich - anteil) * g("wandel.betrieb")).clamp(0.15, 0.8); // roh
                if let Some(&jahr) = self.fallschirm.get(&c) {
                    match self.fallschirm_tabelle(l).and_then(|a| a.get(jahr as usize)).and_then(|v| v.as_f64()) {
                        Some(m) => { self.clubs[c].tv += m * 1e6; self.fallschirm.insert(c, jahr + 1); }
                        None => { self.fallschirm.remove(&c); }
                    }
                }
            }
        }
        self.lohnniveau_setzen(true, false);
    }
    /// A save from before the new money, at the start of its next season: revenues as at a career's start, running costs that
    /// fit the wages really paid (the old contracts are lower), cash that covers a season. Nobody loses money he has saved
    /// except computer clubs with far more than a club of their size ever holds. No contract is touched: where the league now
    /// pays far less, the board carries the difference until the contract ends. A save that has the new money already
    /// (OHNE_AMATEURE) only gets the leagues below full professionals anew, and that grant for everybody.
    pub fn geld_umstellen(&mut self, own: usize) {
        let nur_klein = self.geld == OHNE_AMATEURE;
        if nur_klein { self.geld_saison(own); }
        let echt = self.echte_umsaetze();
        self.umsaetze_setzen(&echt, nur_klein);
        self.lohnniveau_setzen(false, nur_klein);
        for c in 0..self.clubs.len() {
            let profi = self.liga_geld(self.clubs[c].league).profi >= 1.0;
            if self.erste_von(c).is_some() { continue; }
            // also professionals whose old contracts cost far more than they earn now
            let lg = self.liga_geld(self.clubs[c].league);
            if !profi || self.wage_bill(c) > self.lohn_quote(c, &lg) * self.revenue(c) * g("amateur.alter_vertrag") { // roh
                let lv = self.lohnniveau(c);
                for p in self.clubs[c].squad.clone() {
                    let (pl, ueblich) = (&self.players[p], fair_wage(&self.players[p], lv));
                    if pl.wage > ueblich * g("amateur.alter_vertrag") { self.altvertrag.insert(p, (c, pl.contract_end, pl.wage - ueblich)); } // roh
                }
            }
            if nur_klein && profi { continue; }
            self.betrieb_nach_gehalt(c);
            let (soll, k) = (self.start_kasse(c), self.clubs[c].balance);
            self.clubs[c].balance = if c == own { k.max(soll) } else { k.clamp(soll, soll * 2.0) };
        }
        self.geld = STAND;
    }
}

impl crate::game::Career {
    /// A running career takes over the new money when a season starts, once: the save from before goes to the backups,
    /// contracts stay (World::geld_umstellen), and a letter says what changed.
    pub fn geld_umstellen(&mut self) {
        // no backup, no change: the old money goes on and the next season tries again
        let pfad = self.save_path();
        let neu = self.world.geld == 0;
        {
            let _w = crate::game::SCHREIBEN.lock().unwrap_or_else(|e| e.into_inner());
            if pfad.exists() && crate::game::einmal_sichern(&pfad, if neu { "vor-vereinsgeld.json" } else { "vor-amateurgeld.json" }).is_err() { return; } // roh
        }
        self.world.geld_umstellen(self.own);
        if !neu && self.world.liga_geld(self.league()).profi >= 1.0 { return; } // nothing changed for us
        self.wirtschaft_an();
        self.stab_alt = self.stab.iter().map(|s| (s.name.clone(), s.bis, s.gehalt - self.stab_gehalt(s.rolle, s.f)))
            .chain(self.scouts.iter().filter_map(|s| s.p.as_ref().map(|p| (s.name.clone(), p.bis, p.gehalt - self.scout_gehalt(&p.f))))).filter(|x| x.2 > 0.0).collect();
        self.wi.stufen_frei = self.wi.stufen.iter().map(|&x| x.saturating_sub(1)).sum();
        self.geld_abgleichen(true);
        self.sonstiges_setzen();
        let u = money(round_money(self.world.revenue(self.own)));
        let mut text = crate::tf!("ui.geld.neu.text", u);
        if self.world.zuschuss(self.own) > 0.0 { text = format!("{text} {}", crate::inhalt::t("ui.geld.neu.zuschuss")); }
        self.msg(5, crate::inhalt::t("vw.figur.finanz"), crate::inhalt::t("ui.geld.neu.titel"), &text, crate::game::Action::None);
    }
    /// What someone on the staff earns above today's salary at our club while his contract from before the change-over runs.
    pub(crate) fn stab_alt_von(&self, name: &str, bis: u32) -> f64 { self.stab_alt.iter().find(|a| a.0 == name && a.1 == bis).map_or(0.0, |a| a.2) }
    /// The month's grant of the board for contracts from before the change-over: at most what the month lacks.
    pub(crate) fn zuschuss_monat(&self, ueberschuss: f64) -> f64 {
        let stab = self.stab.iter().map(|s| (s.gehalt, self.stab_alt_von(&s.name, s.bis)));
        let scouts = self.scouts.iter().filter_map(|s| s.p.as_ref().map(|p| (p.gehalt, self.stab_alt_von(&s.name, p.bis))));
        let (lohn, alt) = stab.chain(scouts).fold((0.0, self.world.zuschuss(self.own)), |a, x| (a.0 + x.0, a.1 + x.1));
        (alt / 12.0).min(lohn / 12.0 - ueberschuss).max(0.0)
    }
    /// Our wage bill without what the board carries for those contracts.
    pub fn gehaelter_netto(&self) -> f64 { self.gehaelter() - self.world.zuschuss(self.own) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::*;
    fn liga(w: &World, land: &str, stufe: u8) -> usize { w.leagues.iter().position(|l| l.land == land && l.stufe == stufe).unwrap() }
    fn schnitt(w: &World, l: usize, f: impl Fn(usize) -> f64) -> f64 { let t = w.liga_rang(l); t.iter().map(|&c| f(c)).sum::<f64>() / t.len() as f64 / 1e6 }
    /// The start: league averages, the big clubs, wages and cash in the real order of magnitude.
    #[test]
    fn start_wie_in_echt() {
        let w = crate::world::testwelt(7);
        for (land, stufe, umsatz, gehalt) in [("England", 1, 400.0, 210.0), ("Deutschland", 1, 235.0, 96.0), ("Spanien", 1, 205.0, 100.0)] {
            let l = liga(&w, land, stufe);
            let (u, g) = (schnitt(&w, l, |c| w.revenue(c)), schnitt(&w, l, |c| w.wage_bill(c)));
            assert!((u / umsatz - 1.0).abs() < 0.1 && (g / gehalt - 1.0).abs() < 0.15, "{land} {stufe}: revenue {u:.0}, wages {g:.0}");
        }
        let b = w.clubs.iter().position(|c| c.name.contains("Bayern")).unwrap(); // roh
        assert!((w.revenue(b) / 1e6 - 801.0).abs() < 1.0, "{}", w.revenue(b));
        // the fourth tier's budget is a quarter of what its revenue would give (Fabian 04.12.)
        let (mut x, l) = (w.clone(), liga(&w, "England", 2));
        let c = w.liga_rang(l)[0];
        (x.leagues[l].stufe, x.leagues[l].ueber) = (4, None);
        assert!((x.budget_anteil_umsatz(c) / x.liga_geld(l).budget - 0.25).abs() < 1e-6);
        for c in 0..w.clubs.len() {
            if w.erste_von(c).is_some() { continue; }
            assert!(w.clubs[c].balance >= w.revenue(c) * w.budget_anteil_umsatz(c), "{}: the budget is covered", w.clubs[c].name);
        }
    }
    /// The rich league's regulars stay more often, nobody is kept from a league with more money.
    #[test]
    fn reiche_liga_haelt_ihre_stammspieler() {
        let w = crate::world::testwelt(7);
        let (pl, bl) = (liga(&w, "England", 1), liga(&w, "Deutschland", 1));
        let x = w.liga_lockt(pl, bl);
        assert!((0.1..0.7).contains(&x) && w.liga_lockt(bl, pl) == 1.0 && w.liga_lockt(pl, pl) == 1.0, "{x}");
    }
    /// The person's club: budget within the cash, forecast near the club's revenue, wages under the limit without a new contract.
    #[test]
    fn eigener_verein_steht() {
        let w = crate::world::testwelt(7);
        for own in [liga(&w, "England", 1), liga(&w, "England", 2), liga(&w, "Schottland", 1)].map(|l| w.liga_rang(l)[5]) {
            let c = Career::new(w.clone(), own, "T");
            let (p, u) = (c.umsatz_prognose() / 1e6, c.world.revenue(own) / 1e6);
            assert!(c.transfer_budget <= c.club().balance, "{}", c.club().name);
            assert!((p / u - 1.0).abs() < 0.15, "{}: forecast {p:.1}, revenue {u:.1}", c.club().name);
            assert!(c.gehalt_frei() > 0.0, "{}: {}", c.club().name, c.gehalt_frei());
        }
    }
    /// Down from the Premier League: less money, but parachute payments for three seasons.
    #[test]
    fn fallschirm_nach_dem_abstieg() {
        let mut w = crate::world::testwelt(7);
        let (oben, unten) = (liga(&w, "England", 1), liga(&w, "England", 2));
        let (c, u) = (*w.liga_rang(oben).last().unwrap(), w.liga_rang(unten)[0]);
        let (vor, vor_u) = (w.revenue(c), w.revenue(u));
        w.geld_ligawechsel(c, oben, unten);
        w.geld_ligawechsel(u, unten, oben);
        for (x, von, nach) in [(c, oben, unten), (u, unten, oben)] { w.leagues[von].teams.retain(|&t| t != x); w.leagues[nach].teams.push(x); w.clubs[x].league = nach; }
        let tv: Vec<f64> = (0..4).map(|_| { w.geld_saison(usize::MAX); w.clubs[c].tv / 1e6 }).collect();
        assert!(tv[0] > 65.0 && tv[1] > 55.0 && tv[2] > 30.0 && tv[3] < 20.0, "{tv:?}");
        assert!(w.revenue(c) < vor && w.revenue(u) > 2.0 * vor_u && w.revenue(u) > 150e6);
    }
    /// Old contracts far above what a professional club earns now: the board carries them, the club stays out of debt.
    #[test]
    fn alte_vertraege_profis() {
        let mut w = crate::world::testwelt(7);
        let c = w.liga_rang(liga(&w, "Deutschland", 1))[8]; // roh
        for stand in [0, OHNE_AMATEURE] {
            w.geld = stand;
            for p in w.clubs[c].squad.clone() { w.players[p].wage *= 3.0; }
            let summe = w.wage_bill(c);
            w.geld_umstellen(usize::MAX);
            let rest = w.revenue(c) - w.clubs[c].opex - summe + w.zuschuss(c);
            assert!(w.wage_bill(c) == summe && w.zuschuss(c) > 0.0 && rest > -0.1 * w.revenue(c), "from {stand}: {rest:.0} of {:.0}", w.revenue(c));
        }
    }
    /// Small leagues: each has less money than the one above, amateurs neither TV money nor a transfer budget, and even their
    /// clubs carry squad and staff, can sign free players and earn more after a promotion.
    #[test]
    fn amateurligen() {
        let mut w = crate::world::testwelt(7);
        let kette: Vec<usize> = (0..w.leagues.len()).filter(|&l| w.liga_rang(l).len() >= 8).take(5).collect();
        for (i, &l) in kette.iter().enumerate() {
            let lg = &mut w.leagues[l];
            (lg.land, lg.stufe, lg.level, lg.ueber) = ("Testland".into(), i as u8 + 1, 45.0, None); // roh
        }
        for i in 1..kette.len() { let k = w.leagues[kette[i - 1]].key.clone(); w.leagues[kette[i]].ueber = Some(k); }
        w.geld_start();
        let u: Vec<f64> = kette.iter().map(|&l| w.liga_geld(l).umsatz / 1e6).collect();
        assert_eq!(u, [2.0, 1.0, 0.5, 0.25, 0.125]);
        let (l, oben) = (kette[4], kette[3]);
        let own = *w.liga_rang(l).last().unwrap();
        assert!(w.amateur(own) && !w.amateur(w.liga_rang(kette[1])[0]) && w.clubs[own].tv == 0.0);
        let mut c = Career::new(w.clone(), own, "T");
        assert!(c.transfer_budget == 0.0 && c.ki_budget(own) == 0.0 && c.club().balance > 0.0);
        let stab: f64 = c.stab.iter().map(|s| s.gehalt).sum::<f64>() + c.scouts.iter().filter_map(|s| s.p.as_ref()).map(|p| p.gehalt).sum::<f64>();
        let (ein, aus) = (c.umsatz_prognose(), c.gehaelter() + stab + c.club().opex);
        assert!(aus < ein && c.gehalt_frei() > 0.0, "income {ein:.0}, costs {aus:.0}, room {:.0}", c.gehalt_frei());
        // a free agent with an old, high wage: an amateur club offers what its league pays, no money needed today
        let p = c.world.liga_rang(oben).iter().flat_map(|&k| c.world.clubs[k].squad.clone()).find(|&p| c.world.players[p].youth == 0).unwrap();
        let k = c.world.players[p].team as usize;
        c.world.clubs[k].squad.retain(|&q| q != p);
        (c.world.players[p].team, c.world.players[p].wage) = (-1, 90_000.0);
        assert!(c.forderung(p) < c.gehalt_frei() && c.kauf_grund(None, 0.0, c.berater_honorar(p, 0.0), 0.0).is_none(), "{} of {}", c.forderung(p), c.gehalt_frei());
        let vor = w.revenue(own);
        w.geld_ligawechsel(own, l, oben);
        assert!(w.revenue(own) > 1.3 * vor);
        // a save whose clubs still have the richer amateur leagues: the old contracts stay, the board carries them until they end
        c.world.geld = OHNE_AMATEURE;
        for q in c.club().squad.clone() { if c.world.players[q].youth == 0 { c.world.players[q].wage = 40_000.0; } }
        for s in &mut c.stab { s.gehalt = 60_000.0; }
        c.geld_umstellen();
        let z = c.world.zuschuss(own);
        assert!(z > 0.8 * c.gehaelter() && c.gehalt_frei() > 0.0 && c.world.geld == STAND, "grant {z:.0} of {:.0}, limit {:.0}", c.gehaelter(), c.gehalt_grenze());
        assert!(c.zuschuss_monat(-c.gehaelter() / 12.0) * 12.0 > z, "wages and staff");
        let q = *c.club().squad.iter().max_by(|a, b| c.world.altvertrag_von(**a, own).total_cmp(&c.world.altvertrag_von(**b, own))).unwrap();
        assert!(c.forderung(q) < 20_000.0, "a new contract follows the league: {}", c.forderung(q));
        c.world.players[q].contract_end += 1;
        assert!(c.world.zuschuss(own) < z, "over with a new contract");
    }
    /// A save from before: the new money comes at the next season start, once; contracts stay, nobody is broke by it.
    #[test]
    fn alter_spielstand_einmal() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "T");
        c.world.geld = 0;
        for k in &mut c.world.clubs { (k.tv, k.gate, k.comm, k.opex, k.balance, k.lohn) = (2e7, 1e7, 1e7, 1e7, 3e6, 0.0); }
        for p in &mut c.world.players { p.wage = (p.wage * 0.4).round(); }
        c.wi = Default::default();
        c.wirtschaft_an();
        let lohn: Vec<f64> = c.world.players.iter().map(|p| p.wage).collect();
        assert!(c.gehaltsquote() == crate::regeln::f("vereinswelt", "budget.gehaltsquote") as f64, "until then the old rules"); // roh
        c.geld_umstellen();
        assert!(c.world.players.iter().map(|p| p.wage).eq(lohn.iter().copied()), "contracts stay");
        assert_eq!(c.world.geld, STAND);
        assert!(c.club().balance >= c.world.start_kasse(0) && c.gehalt_frei() > 0.0);
        for k in 0..c.world.clubs.len() {
            if c.world.erste_von(k).is_some() { continue; }
            let cl = &c.world.clubs[k];
            assert!(c.world.revenue(k) - cl.opex - c.world.wage_bill(k) > -0.02 * c.world.revenue(k), "{} makes a loss", cl.name);
        }
        let t = c.inbox.iter().filter(|m| m.title == crate::inhalt::t("ui.geld.neu.titel")).count();
        assert_eq!(t, 1);
    }
}
