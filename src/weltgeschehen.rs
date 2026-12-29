//! World events at the AI clubs and league news (Fabian 26.11.: "twice a week we must WANT to read the news because
//! something exciting always happens"). Part 1: events with consequences (sell-off after relegation, investor, new
//! coach clears out, money trouble, star wants out). Part 2: league stories on two news days a week (new leader, runs,
//! coach under pressure, surprise player, flop, derby preview). Numbers in weltgeschehen.toml; everything goes through
//! the squad protection (kaderschutz.rs) because the players only land on the transfer list.
use crate::game::Career;
use crate::mensch::zufall;
use serde::{Deserialize, Serialize};

fn f(x: &str) -> f32 { crate::regeln::f("weltgeschehen", x) }

/// A player an AI club wants to sell for a reason, with a price factor, until an absolute day.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Abgabe { pub p: usize, pub grund: String, pub faktor: f32, pub bis: u32 }

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct WeltStand {
    /// players put up for sale by an event (sell-off, clear-out, money trouble, wish to leave)
    pub abgabe: Vec<Abgabe>,
    /// clubs on a shopping tour (investor) until an absolute day
    pub shopping: Vec<(usize, u32)>,
    /// what was already told (key, absolute day), so nothing repeats
    pub gemeldet: Vec<(String, u32)>,
    /// league leader per league at the last news day
    pub fuehrer: Vec<(usize, usize)>,
    /// (week, stories this week) for the cap
    pub woche: (u32, u32),
}

/// The reason keys of `Abgabe` (ui.km.grund.*), static for the weekly market review.
pub const GRUENDE: [&str; 4] = [crate::id("ausverkauf"), crate::id("umbruch"), crate::id("finanznot"), crate::id("wechselwunsch")];

impl Career {
    /// The event sale of `p`, if one runs.
    pub fn wg_abgabe(&self, p: usize) -> Option<&Abgabe> { let abs = self.abs(); self.wg.abgabe.iter().find(|a| a.p == p && a.bis >= abs) }
    /// Price factor for a player on an event sale (1.0 otherwise).
    pub fn wg_preisfaktor(&self, p: usize) -> f64 { self.wg_abgabe(p).map_or(1.0, |a| a.faktor as f64) }
    /// A club on a shopping tour.
    pub fn wg_shopping(&self, c: usize) -> bool { let abs = self.abs(); self.wg.shopping.iter().any(|s| s.0 == c && s.1 >= abs) }

    fn wg_neu(&mut self, key: String) -> bool {
        if self.wg.gemeldet.iter().any(|g| g.0 == key) { return false; }
        let abs = self.abs();
        self.wg.gemeldet.push((key, abs));
        true
    }
    /// A world story within the weekly cap (the transfer news of the market do not count).
    fn wg_news(&mut self, basis: &str, salz: &str, kopf: &[String], text_key: &str, text: &[String]) -> bool {
        let woche = crate::date::seit_start(self.abs()) / 7;
        if self.wg.woche.0 != woche { self.wg.woche = (woche, 0); }
        if self.wg.woche.1 >= f("deckel.je_woche") as u32 { return false; }
        self.wg.woche.1 += 1;
        let k = self.vkey(basis, salz);
        let h = crate::inhalt::tf(&k, kopf);
        let t = crate::inhalt::tf(text_key, text);
        self.news(&h, &t);
        true
    }
    fn wg_abgeben(&mut self, c: usize, n: usize, grund: &'static str, faktor: f32, tage: u32, nur_beste: bool) -> Vec<String> {
        let bis = self.abs() + tage;
        let mut kader: Vec<usize> = self.world.clubs[c].squad.iter().copied().filter(|&p| { let pl = &self.world.players[p]; pl.youth == 0 && pl.leihe.is_none() }).collect();
        if nur_beste { kader.sort_by(|a, b| self.world.players[*b].value.partial_cmp(&self.world.players[*a].value).unwrap()); }
        else { kader.sort_by(|a, b| { let k = |p: usize| self.world.players[p].age as f32 * 2.0 - self.world.players[p].ovr; k(*b).partial_cmp(&k(*a)).unwrap() }); }
        let mut namen = vec![];
        for p in kader.into_iter() {
            if namen.len() >= n { break; }
            // only who may go at all (the club keeps its minimum, kaderschutz.rs)
            if self.abgabe_kader_verstoss(p, c).is_some() || self.wg_abgabe(p).is_some() { continue; }
            self.wg.abgabe.push(Abgabe { p, grund: grund.into(), faktor, bis });
            self.world.players[p].listed = true;
            namen.push(self.world.players[p].name.clone());
        }
        namen
    }
    /// Clubs whose news are read here (the own league and the leagues the news filter knows).
    fn wg_ki_vereine(&self) -> Vec<usize> {
        let l = self.league();
        let land = self.world.leagues[l].land.clone();
        (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.erste_von(c).is_none() && { let lg = &self.world.leagues[self.world.clubs[c].league]; self.world.clubs[c].league == l || (!land.is_empty() && lg.land == land && lg.detail <= 1) }).collect()
    }

    // ------------------------------------------------------------ part 1: events
    /// Season change, after promotion and relegation: relegated AI clubs sell their best players cheaper.
    pub fn wg_ausverkauf(&mut self, stufe_vorher: &[u8]) {
        let relevant = self.wg_ki_vereine();
        for c in relevant {
            let s = self.world.leagues[self.world.clubs[c].league].stufe;
            if stufe_vorher.get(c).map_or(true, |&v| s <= v) { continue; }
            let namen = self.wg_abgeben(c, f("ausverkauf.spieler") as usize, GRUENDE[0], f("ausverkauf.preis"), f("ausverkauf.tage") as u32, true);
            if namen.is_empty() { continue; }
            let cn = self.world.clubs[c].name.clone();
            self.wg_news("ui.wg.ausverkauf", &cn, &[cn.clone()], "ui.wg.ausverkauf_text", &[cn.clone(), namen.join(", ")]);
        }
    }
    /// Monthly: investor take-overs, money trouble, a star who wants out.
    pub fn wg_monat(&mut self) {
        let abs = self.abs();
        let monat = (crate::date::seit_start(abs) / 30).to_string();
        let relevant = self.wg_ki_vereine();
        let mut ein_star = false;
        for c in relevant {
            let cs = c.to_string();
            let cn = self.world.clubs[c].name.clone();
            // an investor buys in and goes shopping (invented names only, laufbahn.toml [erfunden])
            if self.world.clubs[c].rep < f("investor.ruf_bis") && !self.wg_shopping(c) && zufall(&["wg_investor", &cs, &monat]) < f("investor.chance_monat") {
                let namen = crate::regeln::wert("laufbahn", "erfunden.investoren").as_array().cloned().unwrap_or_default();
                let inv = namen.get((zufall(&["wg_inv_name", &cs, &monat]) * namen.len() as f32) as usize % namen.len().max(1)).and_then(|v| v.as_str()).unwrap_or("").to_string();
                let summe = (self.world.revenue(c) * f("investor.umsatz_mal") as f64).max(1e6);
                self.world.clubs[c].balance += summe;
                self.world.clubs[c].rep = (self.world.clubs[c].rep + f("investor.ruf_plus")).min(95.0);
                self.wg.shopping.push((c, abs + f("investor.tage") as u32));
                self.wg_news("ui.wg.investor", &cn, &[cn.clone(), inv.clone()], "ui.wg.investor_text", &[cn.clone(), inv, crate::world::money(summe)]);
                continue;
            }
            // deep in debt: two good players must go, cheaper
            if self.world.clubs[c].balance < -(self.world.revenue(c) * f("finanznot.schulden_umsatz") as f64) && self.wg_neu(format!("finanznot|{c}|{}", self.world.season)) { // roh
                let namen = self.wg_abgeben(c, 2, GRUENDE[2], f("finanznot.preis"), f("finanznot.tage") as u32, true);
                if !namen.is_empty() { self.wg_news("ui.wg.finanznot", &cn, &[cn.clone()], "ui.wg.finanznot_text", &[cn.clone(), namen.join(", ")]); }
                continue;
            }
            // the star of a smaller club wants the next step (one a month)
            if !ein_star && self.world.clubs[c].rep < f("star.ruf_bis") && zufall(&["wg_star", &cs, &monat]) < f("star.chance_monat") {
                let star = self.world.clubs[c].squad.iter().copied().filter(|&p| self.world.players[p].youth == 0 && self.world.players[p].leihe.is_none()).max_by(|a, b| self.world.players[*a].ovr.partial_cmp(&self.world.players[*b].ovr).unwrap());
                let Some(p) = star else { continue };
                if self.world.players[p].ovr < self.world.clubs[c].level + 3.0 || !self.wg_neu(format!("star|{p}|{}", self.world.season)) { continue; } // roh
                if self.abgabe_kader_verstoss(p, c).is_some() { continue; }
                self.wg.abgabe.push(Abgabe { p, grund: GRUENDE[3].into(), faktor: 1.0, bis: abs + f("star.tage") as u32 });
                self.world.players[p].listed = true;
                let pn = self.world.players[p].name.clone();
                ein_star = self.wg_news("ui.wg.star", &pn.clone(), &[pn.clone(), cn.clone()], "ui.wg.star_text", &[pn, cn]);
            }
        }
        let abs = self.abs();
        self.wg.abgabe.retain(|a| a.bis >= abs && self.world.players[a.p].team >= 0);
        self.wg.shopping.retain(|s| s.1 >= abs);
        self.wg.gemeldet.retain(|g| g.1 + 400 > abs);
    }
    /// A new AI coach clears out: older squad players on the list, a new style (called when he is appointed).
    pub fn wg_neuer_trainer(&mut self, c: usize) {
        if !self.wg_ki_vereine().contains(&c) || zufall(&["wg_umbruch", &c.to_string(), &self.abs().to_string()]) >= f("umbruch.chance") { return; }
        let namen = self.wg_abgeben(c, f("umbruch.spieler") as usize, GRUENDE[1], f("umbruch.preis"), f("umbruch.tage") as u32, false);
        self.world.clubs[c].ki_stil = [-1i8, 0, 1][(zufall(&["wg_stil", &c.to_string()]) * 3.0) as usize % 3];
        if namen.is_empty() { return; }
        let cn = self.world.clubs[c].name.clone();
        self.wg_news("ui.wg.umbruch", &cn, &[cn.clone()], "ui.wg.umbruch_text", &[cn.clone(), namen.join(", ")]);
    }

    // ------------------------------------------------------------ part 2: league stories
    /// The last competitive results of club `c` this season, newest first: 'S' win, 'U' draw, 'N' loss.
    fn wg_form(&self, c: usize) -> Vec<char> {
        let s = self.world.season;
        self.world.berichte.iter().rev().filter(|b| b.season == s && (b.h == c || b.a == c) && !self.world.ist_testspiel(b)).map(|b| { let (e, g) = if b.h == c { (b.hg, b.ag) } else { (b.ag, b.hg) }; if e > g { 'S' } else if e == g { 'U' } else { 'N' } }).collect()
    }
    /// Twice a week (news days in weltgeschehen.toml): up to a few stories from the own league, the most telling first.
    pub fn wg_ligatag(&mut self) {
        let tage: Vec<u32> = crate::regeln::wert("weltgeschehen", "liga.wochentage").as_array().map(|a| a.iter().filter_map(|x| x.as_u64()).map(|x| x as u32).collect()).unwrap_or_default();
        if !tage.contains(&(crate::date::weekday(self.world.day) as u32)) || self.world.day < crate::world::LEAGUE_START + 7 { return; }
        let l = self.league();
        let tabelle = self.world.table(l);
        if tabelle.is_empty() || tabelle[0].p == 0 { return; }
        let mut erzaehlt = 0;
        let max = f("liga.je_tag") as usize;
        let s = self.world.season;
        let mut geschichte = |me: &mut Career, n: &mut usize, basis: &str, salz: &str, kopf: Vec<String>, tk: &str, text: Vec<String>| { if *n < max && me.wg_news(basis, salz, &kopf, tk, &text) { *n += 1; } };
        // a new league leader
        let erster = tabelle[0].club;
        let vorher = self.wg.fuehrer.iter().find(|x| x.0 == l).map(|x| x.1);
        self.wg.fuehrer.retain(|x| x.0 != l);
        self.wg.fuehrer.push((l, erster));
        if vorher.is_some_and(|v| v != erster) {
            let (cn, vn) = (self.world.clubs[erster].name.clone(), self.world.clubs[vorher.unwrap()].name.clone());
            geschichte(self, &mut erzaehlt, "ui.wg.fuehrung", &cn.clone(), vec![cn.clone(), vn.clone()], "ui.wg.fuehrung_text", vec![cn, tabelle[0].p.to_string(), vn]);
        }
        for r in tabelle.iter() {
            let c = r.club;
            if c == self.own { continue; }
            let form = self.wg_form(c);
            let cn = self.world.clubs[c].name.clone();
            let lauf = form.iter().take_while(|&&x| x == 'S').count();
            let ohne = form.iter().take_while(|&&x| x != 'S').count();
            // a run or a crisis, told once when it reaches the mark
            if lauf == f("liga.serie") as usize && self.wg_neu(format!("lauf|{c}|{s}|{}", form.len())) { // roh
                geschichte(self, &mut erzaehlt, "ui.wg.lauf", &cn, vec![cn.clone(), lauf.to_string()], "ui.wg.lauf_text", vec![cn.clone(), lauf.to_string()]);
            } else if ohne == f("liga.serie") as usize + 1 && self.wg_neu(format!("krise|{c}|{s}|{}", form.len())) { // roh
                geschichte(self, &mut erzaehlt, "ui.wg.krise", &cn, vec![cn.clone(), ohne.to_string()], "ui.wg.krise_text", vec![cn.clone(), ohne.to_string()]);
            }
            // the coach is wobbling (no name: invented pressure never under a real person's name)
            let (dr, ge) = (self.world.clubs[c].pressure, self.world.clubs[c].patience);
            if ge > 0.0 && dr >= ge * f("liga.wackeln_ab") && self.wg_neu(format!("wackelt|{c}|{s}|{}", self.world.day / 60)) { // roh
                geschichte(self, &mut erzaehlt, "ui.wg.wackelt", &cn, vec![cn.clone()], "ui.wg.wackelt_text", vec![cn.clone(), r.p.to_string()]);
            }
        }
        // the surprise and the flop of the league (from ten games on)
        let spieler: Vec<usize> = tabelle.iter().filter(|r| r.club != self.own).flat_map(|r| self.world.clubs[r.club].squad.clone()).collect();
        let level = |me: &Career, p: usize| me.world.clubs[me.world.players[p].team.max(0) as usize].level;
        let ueber = spieler.iter().copied().filter(|&p| { let pl = &self.world.players[p]; pl.apps >= 10 && pl.ovr < level(self, p) && pl.avg_rating() >= f("liga.ueberraschung_note") }).max_by(|a, b| self.world.players[*a].avg_rating().partial_cmp(&self.world.players[*b].avg_rating()).unwrap());
        if let Some(p) = ueber { if self.wg_neu(format!("ueber|{p}|{s}")) { // roh
            let (pn, cn) = (self.world.players[p].name.clone(), self.world.clubs[self.world.players[p].team as usize].name.clone());
            let (note, tore) = (format!("{:.1}", self.world.players[p].avg_rating()), self.world.players[p].goals.to_string());
            geschichte(self, &mut erzaehlt, "ui.wg.ueberraschung", &pn.clone(), vec![pn.clone(), cn.clone()], "ui.wg.ueberraschung_text", vec![pn, cn, note, tore]);
        } }
        let flop = spieler.iter().copied().filter(|&p| { let pl = &self.world.players[p]; pl.apps >= 8 && pl.ovr >= level(self, p) + 3.0 && pl.avg_rating() > 0.0 && pl.avg_rating() <= f("liga.flop_note") }).min_by(|a, b| self.world.players[*a].avg_rating().partial_cmp(&self.world.players[*b].avg_rating()).unwrap());
        if let Some(p) = flop { if self.wg_neu(format!("flop|{p}|{s}")) { // roh
            let (pn, cn) = (self.world.players[p].name.clone(), self.world.clubs[self.world.players[p].team as usize].name.clone());
            let note = format!("{:.1}", self.world.players[p].avg_rating());
            geschichte(self, &mut erzaehlt, "ui.wg.flop", &pn.clone(), vec![pn.clone(), cn.clone()], "ui.wg.flop_text", vec![pn, cn, note]);
        } }
        // a derby in the next three days (names of the duel from the real-data pack, otherwise none)
        let heute = self.world.day;
        let derbys: Vec<(usize, usize, String)> = self.world.leagues[l].fixtures.iter().filter(|x| x.day > heute && x.day <= heute + 3 && x.h != self.own && x.a != self.own)
            .filter_map(|x| crate::realdaten::derby(&self.world.clubs[x.h].name, &self.world.clubs[x.a].name).map(|d| (x.h, x.a, d.to_string()))).collect();
        for (h, a, d) in derbys {
            if !self.wg_neu(format!("derby|{h}|{a}|{s}|{heute}")) { continue; } // roh
            let (hn, an) = (self.world.clubs[h].name.clone(), self.world.clubs[a].name.clone());
            // before their first league match nobody has a place
            let plaetze = self.world.plaetze(h, a);
            let text = if plaetze.is_some() { "ui.wg.derby_text" } else { "ui.wg.derby_start" };
            let (rh, ra) = plaetze.unwrap_or_default();
            geschichte(self, &mut erzaehlt, "ui.wg.derby", &d.clone(), vec![hn.clone(), an.clone(), d.clone()], text, vec![hn, an, d, rh.to_string(), ra.to_string()]);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::game::*;
    fn karriere() -> Career { Career::new(crate::world::World::load(include_str!("../assets/world.json"), 4), 3, "Test") }

    /// The events put players on the list within the squad rules, the news stay under the weekly cap, and a relegated
    /// club sells its best cheaper.
    #[test]
    fn ereignisse_mit_folgen_und_deckel() {
        let mut c = karriere();
        let ki = c.wg_ki_vereine();
        let k = ki[0];
        // relegation: the club was a tier higher before
        let mut vorher: Vec<u8> = c.world.clubs.iter().map(|x| c.world.leagues[x.league].stufe).collect();
        vorher[k] = vorher[k].saturating_sub(1);
        let n0 = c.feed.len();
        c.wg_ausverkauf(&vorher);
        let auf: Vec<usize> = c.wg.abgabe.iter().filter(|a| a.grund == "ausverkauf").map(|a| a.p).collect();
        assert!(!auf.is_empty() && auf.iter().all(|&p| c.world.players[p].team == k as i32 && c.world.players[p].listed));
        assert!(c.wg_preisfaktor(auf[0]) < 1.0, "a sell-off is cheaper");
        assert!(c.feed.len() > n0 || !c.nachricht_relevant(&c.world.clubs[k].name.clone()), "the sell-off is in the news");
        // the weekly cap: many events in one week, at most the cap as stories
        c.wg.woche = (crate::date::seit_start(c.abs()) / 7, 0);
        for &x in ki.iter().take(20) { let v: Vec<u8> = c.world.clubs.iter().enumerate().map(|(i, cl)| { let s = c.world.leagues[cl.league].stufe; if i == x { s.saturating_sub(1) } else { s } }).collect(); c.wg_ausverkauf(&v); }
        assert!(c.wg.woche.1 <= crate::regeln::f("weltgeschehen", "deckel.je_woche") as u32);
    }

    /// One season with the league stories: each kind at most once per club and mark, the cap holds every week, and
    /// something is told on most news days (run: cargo test --release liga_saison -- --nocapture).
    #[test]
    fn liga_saison() {
        let mut c = karriere();
        let start = c.world.season;
        let mut je_woche: std::collections::HashMap<u32, u32> = Default::default();
        let mut gesamt = 0;
        while c.world.season == start {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.ultimatum = None; c.fired = false; c.press = None;
            let n = c.wg.woche;
            if c.end_day().is_err() { break; }
            if c.wg.woche.0 == n.0 && c.wg.woche.1 > n.1 { *je_woche.entry(n.0).or_default() += c.wg.woche.1 - n.1; gesamt += c.wg.woche.1 - n.1; }
            if c.wg.woche.0 != n.0 && c.wg.woche.1 > 0 { *je_woche.entry(c.wg.woche.0).or_default() += c.wg.woche.1; gesamt += c.wg.woche.1; }
        }
        let max = crate::regeln::f("weltgeschehen", "deckel.je_woche") as u32;
        assert!(je_woche.values().all(|&n| n <= max), "cap per week");
        let keys: Vec<&String> = c.wg.gemeldet.iter().map(|g| &g.0).collect();
        let mut d = keys.clone(); d.sort(); d.dedup();
        assert_eq!(d.len(), keys.len(), "nothing told twice");
        eprintln!("{gesamt} Weltgeschichten in einer Saison, {} Wochen mit Geschichten", je_woche.len());
        let mut arten: std::collections::BTreeMap<&str, usize> = Default::default();
        for g in &c.wg.gemeldet { *arten.entry(g.0.split('|').next().unwrap_or("")).or_default() += 1; }
        eprintln!("Arten: {arten:?}, Abgaben {}, Einkaufstouren {}", c.wg.abgabe.len(), c.wg.shopping.len());
        assert!(gesamt >= 20, "a season has stories ({gesamt})");
    }
    /// The runs of the other clubs in the papers: a friendly against us is none of their matches.
    #[test]
    fn testspiel_ist_kein_lauf() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        for (art, g) in [('L', 0), ('T', 3), ('L', 0)] { crate::game::gewertet(&mut c, art, g, 1); }
        let (l, own) = (c.league(), c.own);
        let mut spiele: Vec<_> = c.world.leagues[l].fixtures.iter().filter(|f| f.hg >= 0).copied().collect();
        spiele.push(c.world.cups.last().unwrap().fx[0].f);
        spiele.sort_by_key(|f| f.day);
        let g = spiele[1].a;
        for f in spiele { c.world.berichte.push(crate::world::Spielbericht { season: c.world.season, day: f.day, h: own, a: g, hg: if f.hg == 3 { 3 } else { 0 }, ag: 1, ..Default::default() }); }
        assert_eq!(c.wg_form(g), vec!['S', 'S']);
    }
}
