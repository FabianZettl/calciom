//! The AI clubs' transfers with reasons (konzepte/transfers-und-verhandlungen.md, Teil 1): every club has a profile
//! (prestige, two philosophies, network), a squad plan per position group and at most three open needs; players get a
//! status at their club (transfer list, loan list, …) with a reason; a move only happens when the buyer has a need,
//! the seller wants or has to sell and the player is willing. Every move carries its chain of reasons into the news.
//! Detailed clubs (own league and first divisions) trade daily in the window; the rest stays with the simple market.
use crate::game::*;
use crate::mensch::zufall;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// Position groups of the squad plan: goal, centre-back, full-back, central midfield, wide/attacking, striker.
pub const GRUPPEN: [&str; 6] = [crate::id("tw"), crate::id("iv"), crate::id("av"), crate::id("zm"), crate::id("off"), crate::id("st")];
/// (regulars, back-ups) per group (konzept 1.2 b).
pub const SOLL: [(usize, usize); 6] = [(1, 1), (2, 2), (2, 1), (3, 2), (3, 2), (2, 1)];
/// Planned players of a group, regulars plus back-ups.
pub fn soll(g: usize) -> usize { SOLL[g].0 + SOLL[g].1 }
/// One position per group for a new player of that group (kaderschutz.rs).
pub const POS_JE_GRUPPE: [&str; 6] = [crate::id("GK"), crate::id("CB"), crate::id("LB"), crate::id("CMF"), crate::id("AMF"), crate::id("CF")];

pub fn gruppe(pos: &str) -> usize {
    match pos { "GK" => 0, "CB" => 1, "LB" | "RB" => 2, "DMF" | "CMF" => 3, "LMF" | "RMF" | "AMF" | "LWF" | "RWF" => 4, _ => 5 }
}

/// A player's standing at his club (konzept 1.5).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Status { Unverkaeuflich, Stamm, Abgebbar, Transferliste, Leihliste }

/// The status of one player with its reason key (ui.km.grund.*), set by the weekly review (transferliste.rs); for a listed
/// one also his club, the abs day he went on the list and his matches then (`seit` 0: not listed, or from an older save).
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MarktStatus { pub p: usize, pub status: Status, pub grund: String, #[serde(default)] pub verein: usize, #[serde(default)] pub seit: i32, #[serde(default)] pub apps: u16 }

/// The two philosophies of a club (konzept 1.2 a), main first.
pub const PHILOSOPHIEN: [&str; 6] = [crate::id("starkaeufer"), crate::id("ausbildung"), crate::id("weiterverkauf"), crate::id("erfahrung"), crate::id("jugend"), crate::id("sparfuchs")];

/// How a club judges a player: by its profile (vereinsprofil.rs), or by the philosophy of before when the feature is off.
enum Blick { Profil(crate::vereinsprofil::Paar), Alt(&'static str) }

impl Career {
    fn blick(&self, c: usize) -> Blick { if self.feature("vereinsprofile") { Blick::Profil(self.vereinsprofil(c)) } else { Blick::Alt(self.philosophie(c).0) } } // roh
    /// Detailed clubs (konzept 1.8, about 20 %): own league, first divisions and second divisions; not second teams.
    pub fn detailliert(&self, c: usize) -> bool { let l = &self.world.leagues[self.world.clubs[c].league]; (l.detail <= 1 || l.key.contains("D2_LEAGUE")) && !l.beobachten && self.world.erste_von(c).is_none() }

    /// Prestige 0–100 of a club: its reputation.
    pub fn vereins_prestige(&self, c: usize) -> f32 { self.world.clubs[c].rep }

    /// Main and side philosophy from prestige, money, age of the squad and the league's country as they are today (only
    /// without the feature "vereinsprofile", which keeps them).
    pub fn philosophie(&self, c: usize) -> (&'static str, &'static str) {
        let cl = &self.world.clubs[c];
        let sq: Vec<&Player> = cl.squad.iter().map(|&p| &self.world.players[p]).collect();
        let alter = sq.iter().map(|p| p.age as f32).sum::<f32>() / sq.len().max(1) as f32;
        let land = &self.world.leagues[cl.league].land;
        let arm = cl.balance < self.world.revenue(c) * 0.1;
        let z = zufall(&["2026", crate::id("philosophie"), &cl.id.to_string()]);
        let mut p: Vec<&'static str> = vec![];
        if cl.rep >= 75.0 && !arm { p.push(PHILOSOPHIEN[0]); }
        if [crate::id("Niederlande"), crate::id("Portugal"), crate::id("Belgien"), crate::id("Österreich"), crate::id("Netherlands"), crate::id("Belgium"), crate::id("Austria")].contains(&land.as_str()) || z < 0.2 { p.push(PHILOSOPHIEN[2]); }
        if alter <= 25.0 || (cl.rep >= 40.0 && cl.rep < 70.0 && z > 0.6) { p.push(PHILOSOPHIEN[1]); }
        if cl.rep < 40.0 { p.push(PHILOSOPHIEN[3]); }
        if arm { p.push(PHILOSOPHIEN[5]); }
        if z > 0.85 { p.push(PHILOSOPHIEN[4]); }
        p.dedup();
        let erste = p.first().copied().unwrap_or(if cl.rep >= 60.0 { PHILOSOPHIEN[0] } else { PHILOSOPHIEN[3] });
        let zweite = p.get(1).copied().unwrap_or(if erste == PHILOSOPHIEN[5] { PHILOSOPHIEN[3] } else { PHILOSOPHIEN[5] });
        (erste, zweite)
    }

    /// How well club `c` knows a player of club `von` (konzept 1.2 a network): own league 1, own country 0.8, rest 0.15.
    fn bekannt(&self, c: usize, von: usize) -> f32 {
        let (a, b) = (self.world.clubs[c].league, self.world.clubs[von].league);
        if a == b { 1.0 } else if !self.world.leagues[a].land.is_empty() && self.world.leagues[a].land == self.world.leagues[b].land { 0.8 } else { 0.15 }
    }

    /// A club with money knows the dear players of the whole world.
    fn weltbekannt(&self, p: usize, reich: f32) -> bool { reich > 0.0 && self.world.players[p].value >= crate::regeln::f("vereinsgeld", "reich.kennt_ab") as f64 }
    /// What a club with money pays to get a dear regular another club would rather keep: never for a bigger club's untouchables.
    fn reicher_preis(&self, c: usize, p: usize, st: Option<Status>, preis: f64) -> f64 {
        let r = |k: &str| crate::regeln::f("vereinsgeld", &format!("reich.{k}")) as f64; // roh
        let pl = &self.world.players[p];
        let groesser = pl.team >= 0 && self.world.clubs[c].rep > self.world.clubs[pl.team as usize].rep;
        match st {
            _ if pl.value < r("kennt_ab") => preis, // roh
            // the only good one for his position costs more
            Some(Status::Stamm) if self.abgabe_verstoss(p, pl.team as usize, preis, false) == Some("bester") => crate::world::round_money(pl.value * r("aufschlag")), // roh
            Some(Status::Unverkaeuflich) if groesser => crate::world::round_money(pl.value * r("unverkaeuflich")), // roh
            _ => preis,
        }
    }

    /// The squad of a club sorted per group (strongest first), without loanees out.
    pub fn gruppen(&self, c: usize) -> [Vec<usize>; 6] {
        let mut g: [Vec<usize>; 6] = Default::default();
        for &p in &self.world.clubs[c].squad { let pl = &self.world.players[p]; if pl.youth == 0 { g[gruppe(&pl.pos)].push(p); } }
        for v in g.iter_mut() { v.sort_by(|a, b| self.world.players[*b].ovr.partial_cmp(&self.world.players[*a].ovr).unwrap()); }
        g
    }

    /// The open needs of a club (konzept 1.2 c): (group, urgency 0–100, reason key), the most urgent first, at most
    /// 2 (top clubs), 3 or 4 (clubs in crisis). In winter only urgencies from 70 count.
    pub fn bedarf(&self, c: usize) -> Vec<(usize, f32, &'static str)> {
        let g = self.gruppen(c);
        let season = self.world.season;
        let stamm: Vec<f32> = g.iter().enumerate().flat_map(|(i, v)| v.iter().take(SOLL[i].0).map(|&p| self.world.players[p].ovr).collect::<Vec<_>>()).collect();
        let schnitt = stamm.iter().sum::<f32>() / stamm.len().max(1) as f32;
        let mut out = vec![];
        for (i, v) in g.iter().enumerate() {
            let (s, e) = SOLL[i];
            let gesund: Vec<usize> = v.iter().copied().filter(|&p| self.world.players[p].inj < 60).collect();
            if gesund.len() < s { out.push((i, 95.0, crate::id("leer"))); continue; }
            if v.len() < s + e { out.push((i, 60.0, crate::id("leer"))); continue; }
            if let Some(&best) = gesund.get(s - 1) { if self.world.players[best].ovr < schnitt - 5.0 { out.push((i, 65.0, crate::id("qualitaet"))); continue; } }
            if v.iter().take(s).any(|&p| self.world.players[p].inj >= 60) { out.push((i, 70.0, crate::id("ausfall"))); continue; }
            if v.iter().take(s).any(|&p| self.world.players[p].contract_end <= season && self.world.day >= 181) { out.push((i, 50.0, crate::id("vertrag"))); continue; }
            if v.iter().take(s).any(|&p| self.world.players[p].age >= 32) && !v.iter().skip(s).any(|&p| self.world.players[p].age <= 26) { out.push((i, 40.0, crate::id("alter"))); continue; }
            // reinforcement (konzept 1.2 c, Gelegenheit/Ziel): the weakest regular of the group is below the club's level
            if let Some(&w) = v.get(s - 1) { if self.world.players[w].ovr < self.world.clubs[c].level && self.world.clubs[c].balance > 0.0 { out.push((i, 35.0, crate::id("verstaerkung"))); } }
        }
        out.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let winter = self.in_window().map_or(false, |(a, _)| (100..250).contains(&a));
        if winter { out.retain(|x| x.1 >= 70.0); }
        let reich = if winter || c == self.own { 0.0 } else { self.world.ueberschuss(c) };
        // money to spend: also a position where somebody clearly better would play
        if reich > 0.0 {
            for (i, v) in g.iter().enumerate() {
                if out.iter().any(|x| x.0 == i) { continue; }
                if let Some(&w) = v.get(SOLL[i].0 - 1) { if self.world.players[w].ovr < self.world.clubs[c].level + 3.0 { out.push((i, 35.0, crate::id("verstaerkung"))); } }
            }
        }
        let max = (reich * crate::regeln::f("vereinsgeld", "reich.posten")).round() as usize + if self.world.clubs[c].rep >= 80.0 { 2 } else if self.world.clubs[c].balance < 0.0 { 4 } else { 3 } + if self.wg_shopping(c) { 2 } else { 0 };
        out.truncate(max);
        out
    }

    /// Fabian 22.11.: the family sits at the table up to 19 (konzept 2.8): a type per player (ambitious father,
    /// caring mother, down-to-earth family, family as adviser), fixed by his id.
    pub fn familie_typ(&self, p: usize) -> Option<&'static str> {
        if self.world.players[p].age > 19 { return None; }
        let t = [crate::id("vater"), crate::id("mutter"), crate::id("bodenstaendig"), crate::id("berater")];
        Some(t[(zufall(&["2026", crate::id("familie"), &self.world.players[p].id.to_string()]) * 4.0) as usize % 4])
    }
    /// What the family's wishes add to the chance in the player talk: the father likes a big name, the mother a club
    /// of his own country, the down-to-earth family a real chance to play; the family as adviser looks at money only.
    pub fn familie_bonus(&self, p: usize) -> f32 {
        let Some(t) = self.familie_typ(p) else { return 0.0 };
        let pl = &self.world.players[p];
        match t {
            "vater" => ((self.world.clubs[self.own].rep - 50.0) / 200.0).clamp(-0.15, 0.15),
            "mutter" => if pl.nat != 0 && self.world.land_nat(self.league()) == pl.nat { 0.1 } else { -0.1 },
            "bodenstaendig" => { let g = gruppe(&pl.pos); let besser = self.squad().iter().filter(|&&x| gruppe(&self.world.players[x].pos) == g && self.world.players[x].ovr > pl.ovr).count(); if besser < 3 { 0.1 } else { -0.05 } }
            _ => 0.0,
        }
    }

    pub fn status_von(&self, p: usize) -> Option<&MarktStatus> { self.marktstatus.iter().find(|x| x.p == p) }

    /// Fit 0–100 of a candidate for a need of club `c` (konzept 1.3): 30 % strength for the role, 20 % philosophy,
    /// 20 % value for money, 15 % feasibility, 15 % how well the club knows him. None when a hard limit blocks.
    pub fn passung(&self, c: usize, gr: usize, p: usize, preis: f64, budget: f64) -> Option<f32> {
        let g = self.gruppen(c);
        let ziel = g[gr].iter().take(SOLL[gr].0).map(|&x| self.world.players[x].ovr).fold(0.0f32, f32::max).max(self.world.clubs[c].level);
        self.passung_mit(c, p, preis, budget, ziel, &self.blick(c), self.status_von(p).map(|s| s.status), 0.0)
    }
    /// The place of `p` in the squad of `c` sorted strongest first (equal ones in squad order), without sorting it.
    pub fn rang_im_kader(&self, c: usize, p: usize) -> Option<usize> {
        let sq = &self.world.clubs[c].squad;
        let i = sq.iter().position(|&x| x == p)?;
        let o = self.world.players[p].ovr;
        Some(sq.iter().enumerate().filter(|&(k, &x)| { let y = self.world.players[x].ovr; y > o || y == o && k < i }).count())
    }
    /// passung with what is the same for every candidate of one need worked out once (speed: one day of the window
    /// looks at thousands of players).
    #[allow(clippy::too_many_arguments)]
    fn passung_mit(&self, c: usize, p: usize, preis: f64, budget: f64, ziel: f32, ph: &Blick, st: Option<Status>, reich: f32) -> Option<f32> {
        let pl = &self.world.players[p];
        let von = pl.team;
        if von < 0 || von as usize == c || von as usize == self.own || pl.youth > 0 || pl.leihe.is_some() || pl.inj >= 28 { return None; }
        if preis > budget { return None; }
        let ruf = self.player_rep(p);
        if ruf > self.vereins_prestige(c) + 20.0 && pl.age < 31 { return None; }
        if self.gesperrt_bis(p).is_some() { return None; }
        // the corridor between the leagues and the player's market radius (transferki.rs, Fabian 24.11.)
        let korridor = crate::transferki::faktor(&self.world, p, c);
        if korridor <= 0.0 { return None; }
        if self.kaderregel_verstoss(c, p).is_some() { return None; }
        let von = von as usize;
        // a club that takes risks counts part of a young player's room to grow as strength
        let ovr = match ph { Blick::Profil(x) if pl.age <= 23 => pl.ovr + x.risiko() * (pl.pot - pl.ovr).max(0.0) * 0.5, _ => pl.ovr };
        let staerke = ((ovr - (ziel - 5.0)) / 10.0).clamp(0.0, 1.0);
        let philo = match ph {
            Blick::Profil(x) => x.passt(pl, self.world.season),
            Blick::Alt(ph) => match *ph {
            "starkaeufer" => if (24..=29).contains(&pl.age) { 1.0 } else { 0.4 },
            "ausbildung" | "jugend" => if pl.age <= 21 && pl.pot >= pl.ovr + 5.0 { 1.0 } else { 0.3 },
            "weiterverkauf" => (crate::vereinsprofil::guenstig(pl.value, pl.ovr) / 10.0 + 0.5).clamp(0.0, 1.0),
            "erfahrung" => if (27..=32).contains(&pl.age) { 1.0 } else { 0.4 },
            _ => if pl.contract_end <= self.world.season { 1.0 } else { 0.4 },
            },
        };
        let geld = (1.0 - preis / budget.max(1.0)).clamp(0.0, 1.0) as f32;
        let status = match st { Some(Status::Transferliste) => 1.0, Some(Status::Abgebbar) | None => 0.6, Some(Status::Leihliste) => 0.5, Some(Status::Stamm) => 0.2, Some(Status::Unverkaeuflich) => 0.0 };
        let machbar = (1.0 - (ruf - self.vereins_prestige(c)).max(0.0) / 40.0) * status;
        let kennt = if self.weltbekannt(p, reich) { 1.0 } else { self.bekannt(c, von) };
        let um = reich * crate::regeln::f("vereinsgeld", "reich.stark_statt_billig");
        let (g, bonus) = match ph {
            Blick::Profil(x) => (x.gewicht(), x.bonus(pl, self.world.season, || crate::transferki::land(&self.world, self.world.clubs[von].league), self.feature("charaktere"))), // roh
            Blick::Alt(_) => ([0.30, 0.20, 0.20, 0.15, 0.15], 0.0),
        };
        let um = um.min(g[2]);
        Some((100.0 * ((g[0] + um) * staerke + g[1] * philo + (g[2] - um) * geld + g[3] * machbar + g[4] * kennt) + bonus) * korridor.min(1.2))
    }

    /// Asking price of the seller by status (konzept 1.5): transfer list 85 % (dear players 100 %), open 100 %, regular 130 % of the value.
    fn ki_forderung(&self, p: usize, st: Option<Status>) -> f64 {
        let f = match st { Some(Status::Transferliste) => 0.85, Some(Status::Stamm) => 1.0 + 0.3 / self.verkauf_lust(self.world.players[p].team.max(0) as usize) as f64, Some(Status::Unverkaeuflich) => 3.0, _ => 1.0 };
        // a dear player is never on offer below his value: there is always somebody who pays it
        let f = if self.world.players[p].value >= crate::regeln::f("transfers", "ki_preis.teuer_ab") as f64 { f64::max(f, 1.0) } else { f };
        (self.world.players[p].value * f * self.wg_preisfaktor(p) / 50_000.0).round() * 50_000.0
    }

    /// One day of the AI market in the window: every detailed AI club with a need looks at its best candidate (only
    /// in its field of view; unknown players of small leagues often stay hidden) and buys when seller and player agree.
    pub fn ki_markt_tag(&mut self) {
        let abs = self.abs();
        // the clubs review their squads all year (lists are never empty), they only buy in a window (Fabian 23.11.)
        if self.marktstatus.is_empty() || (crate::date::seit_start(abs) % 7 == 0) { self.marktstatus_pruefen(); }
        self.anbahnungen_abschliessen();
        self.strom_log.clear();
        self.strom_tag();
        // with the window shut each club looks once a week whom it could sign for a later one (kivorab.rs)
        let zu = self.in_window().is_none();
        let schluss = self.in_window().map(|(_, b)| b - self.world.day);
        let tag = abs.to_string();
        let mut in_gespraech: std::collections::HashSet<usize> = self.anbahnung.iter().map(|a| a.p).collect();
        let mut wechsel = 0;
        // deadline day: everyone still in need looks once more (ki_regeln.py: the plan's last share bunches on the last day)
        let dl = self.deadline();
        let vorher = self.welt_tag.len();
        if !dl { self.welt_tag.clear(); }
        let kaeufer = self.ki_sucher(zu, dl);
        if zu && kaeufer.is_empty() { return; }
        let mut status: Vec<Option<Status>> = vec![None; self.world.players.len()];
        for m in &self.marktstatus { status[m.p] = Some(m.status); }
        let (direktoren, teuer_ab) = (self.feature("sportdirektoren"), crate::regeln::f("transfers", "ki_preis.teuer_ab") as f64); // roh
        // the asking price of each player looked at; only talks begin in the loop below, which change no price
        let mut preise = vec![f64::NAN; self.world.players.len()];
        // the players per position group, strongest first (one sort a day instead of a full scan per look)
        let mut nach_gruppe: [Vec<usize>; 6] = Default::default();
        for (p, pl) in self.world.players.iter().enumerate() { if pl.team >= 0 && pl.youth == 0 { nach_gruppe[gruppe(&pl.pos)].push(p); } }
        for v in nach_gruppe.iter_mut() { v.sort_by(|a, b| self.world.players[*b].ovr.partial_cmp(&self.world.players[*a].ovr).unwrap()); }
        for c in kaeufer {
            for (gr, dringend, bedarf_grund) in self.bedarf(c) {
            if self.kein_kauf(c, gr) { continue; } // every candidate would be refused at the end of the search
            // financial fair play: a season's fees at most a share of the revenue (plus what the club really has)
            let ffp = self.world.revenue(c) * crate::regeln::f("transfers", "ffp.anteil_umsatz") as f64 + self.world.clubs[c].balance.max(0.0) * crate::regeln::f("transfers", "ffp.anteil_kasse") as f64 - self.world.ki_ausgaben.get(&c).copied().unwrap_or(0.0);
            let budget = self.ki_budget(c).min(ffp).max(0.0);
            let g = self.gruppen(c);
            let ziel = g[gr].iter().take(SOLL[gr].0).map(|&x| self.world.players[x].ovr).fold(0.0f32, f32::max).max(self.world.clubs[c].level);
            let ph = self.blick(c);
            let reich = self.world.ueberschuss(c);
            let mut best: Option<(f32, usize, f64)> = None;
            for &p in &nach_gruppe[gr] {
                let pl = &self.world.players[p];
                if pl.ovr < ziel - 8.0 { break; } // sorted strongest first
                if in_gespraech.contains(&p) { continue; }
                if pl.team < 0 { continue; }
                let von = pl.team as usize;
                // what passung_mit refuses anyway, before the dice (a hash) are thrown
                if von == c || von == self.own || pl.leihe.is_some() || pl.inj >= 28 { continue; }
                let st = status[p];
                if preise[p].is_nan() { preise[p] = self.ki_forderung(p, st); }
                let mut preis = preise[p];
                // the two sporting directors haggle: in steps of 10,000, never past their limit nor a dear player below his value
                if direktoren {
                    preis += (preis * (self.verhandlungsfaktor(von, c) - 1.0) / 1e4).trunc() * 1e4;
                    if pl.value >= teuer_ab { preis = preis.max(pl.value.min(preise[p])); }
                }
                let preis = if reich > 0.0 { self.reicher_preis(c, p, st, preis) } else { preis };
                // field of view: what a club does not know it does not see (except the transfer list of the world)
                if preis > budget { continue; }
                let kennt = if self.weltbekannt(p, reich) { 1.0 } else { self.bekannt(c, von) };
                if !pl.listed && kennt < 1.0 && zufall(&["2026", crate::id("blick"), &c.to_string(), &pl.id.to_string()]) > kennt { continue; }
                if let Some(s) = self.passung_mit(c, p, preis, budget, ziel, &ph, st, reich) { if best.map_or(true, |b| s > b.0) && self.ki_kauf_verstoss(p, von, c, preis).is_none() { best = Some((s, p, preis)); } }
            }
            let Some((s, p, preis)) = best else { continue };
            if s < 45.0 || dringend < 30.0 { continue; }
            let von = self.world.players[p].team as usize;
            let Some(ab) = self.ki_termin(p, von, c, dringend) else { continue };
            // a deal takes a few days, with rumours on the way (on deadline day it is done within the hour)
            // big deals take longer: up to three weeks of talks for the expensive ones (rumours over weeks, Konzept 1.4)
            let tage = if dl { 0 } else { 2 + (zufall(&["anbahnung", &p.to_string(), &tag]) * 5.0) as u32 + ((preis / 1e7) as u32 * 3).min(14) }; // roh
            // for this window it has to be done before the deadline
            let tage = if ab == 0 { tage.min(schluss.unwrap_or(0)) } else { tage };
            self.anbahnung_starten(p, von, c, preis, bedarf_grund, abs + tage, ab);
            in_gespraech.insert(p);
            wechsel += 1;
            break; // one signing per look; the next need comes at the next look (domino stays calm)
            }
            if wechsel >= 400 { break; }
        }
        if zu { return; }
        if self.dl_stunde <= 1 { self.ki_leihen_tag(abs); if crate::date::seit_start(abs) % 7 == 3 { self.ki_anwerben(abs); } }
        // the deadline-day ticker: the biggest moves of the day in one message (transfers.toml ticker_zeilen)
        if dl && self.welt_tag.len() > vorher {
            let mut l: Vec<(usize, usize, usize, f64)> = self.welt_tag[vorher..].to_vec();
            l.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());
            let n = crate::regeln::f("transfers", "ki_welt.relevanz.ticker_zeilen") as usize;
            let mut zeilen: Vec<String> = l.iter().take(n).map(|&(p, von, nach, fee)| crate::tf!("iq.wechsel.zeile", self.world.players[p].name.clone(), self.world.clubs[von].name.clone(), self.world.clubs[nach].name.clone(), money(fee))).collect();
            if l.len() > n { zeilen.push(crate::tf!("iq.wechsel.mehr", l.len() - n)); }
            let titel = if self.dl_stunde > 0 { crate::tf!("ui.dl.stunde_titel", 8 + self.dl_stunde as u32, l.len()) } else { crate::tf!("km.deadline_titel", l.len()) };
            self.msg(3, crate::inhalt::t("ui.game.transferabteilung"), &titel, &zeilen.join(crate::id("\n")), Action::None);
        }
    }

    /// The clubs that look for a player today. With the window shut a club that has signed one for later is done: it may not
    /// sign a second, so the search through the whole market would come to nothing.
    pub(crate) fn ki_sucher(&self, zu: bool, dl: bool) -> Vec<usize> {
        let tag = self.abs().to_string();
        let chance = if zu { crate::regeln::f("transfers", "ki_vorab.blick") } else if dl && self.dl_stunde > 0 { 0.85 } else if dl { 0.5 } else { 0.35 };
        (0..self.world.clubs.len()).filter(|&c| self.ki_transfers < 2 && c != self.own && (!zu || c as u32 % 7 == self.abs() % 7)
            // deadline day in hours (Fabian 23.11.): each club gets its hour, then looks harder than on a normal day
            && !(dl && self.dl_stunde > 0 && c % 12 != (self.dl_stunde - 1) as usize)
            // not every club acts every day: spread over the window (a look every three days or so)
            && zufall(&["2026", crate::id("marktblick"), &c.to_string(), &tag]) <= chance
            && self.detailliert(c) && !(zu && self.ki_vorab_da(|_, nach| nach == c))).collect()
    }
    /// A deal between two AI clubs begins: talks, a rumour in the papers when it concerns us, done on `fertig`.
    /// Only rumours worth printing: a big club, big money or the own league (Fabian 23.11.: no flood of small moves).
    pub(crate) fn geruecht_wert(&self, von: usize, nach: usize, preis: f64) -> bool {
        let gross = crate::regeln::f("medien", "relevanz.grosser_verein_ab");
        let liga = self.league();
        self.world.clubs[von].level >= gross || self.world.clubs[nach].level >= gross || preis >= crate::regeln::f("medien", "relevanz.geruecht_ab_mio") as f64 * 1e6 || self.world.clubs[von].league == liga || self.world.clubs[nach].league == liga
    }
    fn anbahnung_starten(&mut self, p: usize, von: usize, nach: usize, preis: f64, grund: &str, fertig: u32, ab: u32) {
        self.anbahnung.push(crate::game::Anbahnung { p, von, nach, preis, grund: grund.into(), fertig, stufe: 0, ab });
        let wert = self.geruecht_wert(von, nach, preis);
        if fertig > self.abs() && wert {
            let (nm, vn, bn) = (self.world.players[p].name.clone(), self.world.clubs[von].name.clone(), self.world.clubs[nach].name.clone());
            let v = self.variante("km_geruecht", crate::inhalt::varianten("ui.km.geruecht"), &p.to_string()); // roh
            self.news_transfer(&crate::tf!(&crate::inhalt::variante_key("ui.km.geruecht", v), bn, nm, vn), &crate::tf!("ui.km.geruecht_text", nm, vn, bn, money(preis)));
        }
    }
    /// Deals whose day has come: done when the player is still there and the buyer can still pay; now and then one falls through.
    fn anbahnungen_abschliessen(&mut self) {
        let abs = self.abs();
        // the setting "AI transfers" was changed during the talks: they end today
        for i in 0..self.anbahnung.len() { if self.ki_sperre(self.anbahnung[i].p, self.anbahnung[i].von) { self.anbahnung[i].fertig = abs; } }
        // the rumour grows over the days: talks get concrete, then the medical (Konzept 1.4, Fabian: rumours over weeks)
        for i in 0..self.anbahnung.len() {
            let a = self.anbahnung[i].clone();
            if a.fertig <= abs || !self.geruecht_wert(a.von, a.nach, a.preis) { continue; }
            let rest = a.fertig - abs;
            let neu = if rest == 1 && a.stufe < 2 { 2 } else if rest <= 4 && a.stufe < 1 { 1 } else { continue };
            self.anbahnung[i].stufe = neu;
            let (nm, vn, bn) = (self.world.players[a.p].name.clone(), self.world.clubs[a.von].name.clone(), self.world.clubs[a.nach].name.clone());
            let basis = format!("ui.km.stufe{neu}");
            let v = self.variante(&format!("km_{basis}"), crate::inhalt::varianten(&basis), &a.p.to_string());
            self.news_transfer(&crate::tf!(&crate::inhalt::variante_key(&basis, v), nm.clone(), bn.clone(), vn.clone()), &crate::tf!("ui.km.stufe_text", nm, vn, bn, money(a.preis)));
        }
        let naechstes = self.vollzug_am();
        let (faellig, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.anbahnung).into_iter().partition(|a| a.fertig <= abs);
        self.anbahnung = rest;
        for a in faellig {
            let pl = &self.world.players[a.p];
            let geht = pl.team == a.von as i32 && self.fester_wechsel(a.p).is_none() && self.world.clubs[a.nach].balance + self.world.revenue(a.nach) * 0.1 >= a.preis && self.ki_wechsel_verstoss(a.p, Some(a.von), a.nach, a.preis, false).is_none();
            let sperre = self.ki_sperre(a.p, a.von);
            let platzt = sperre || zufall(&["platzt", &a.p.to_string(), &a.fertig.to_string()]) < crate::regeln::f("transfers", "realismus.platzt"); // roh
            // with the window shut nobody moves at once (talks of an older save): he comes with the next one
            let ab = if a.ab > abs { a.ab } else { naechstes.unwrap_or(0) };
            let geht = geht && (ab == 0 || self.vertrag_zu_kurz(a.p, ab).is_none());
            if geht && !platzt && ab > 0 { self.ki_vorab_abschliessen(&a, ab); }
            else if geht && !platzt { self.ki_wechsel(a.p, a.von, a.nach, a.preis, &a.grund); }
            else if geht && platzt && a.fertig > abs.saturating_sub(1) && (!sperre || self.geruecht_wert(a.von, a.nach, a.preis)) {
                let (nm, bn) = (self.world.players[a.p].name.clone(), self.world.clubs[a.nach].name.clone());
                let v = self.variante("km_geplatzt", crate::inhalt::varianten("ui.km.geplatzt"), &nm); // roh
                self.news_transfer(&crate::tf!(&crate::inhalt::variante_key("ui.km.geplatzt", v), nm, bn), crate::inhalt::t("ui.km.geplatzt_text"));
            }
        }
    }

    /// One hour of deadline day (Fabian 23.11.: twelve hours instead of one jump, more offers, hot transfers, last-minute
    /// requests): the AI market of this hour, now and then a late bid for one of ours or a loan request at the last minute.
    pub fn deadline_stunde(&mut self) {
        self.dl_stunde += 1;
        let h = self.dl_stunde;
        let s = format!("dl:{}:{h}", self.abs());
        self.ki_markt_tag();
        self.negs_pruefen();
        self.negotiations(Some(h));
        let k = |x: &str| crate::regeln::f("transfers", &format!("deadline.{x}"));
        // a late bid: clubs that missed out pay more
        if zufall(&[&s, crate::id("gebot")]) < k("gebot_chance") {
            let kand: Vec<usize> = self.squad().into_iter().filter(|&p| { let pl = &self.world.players[p]; pl.ovr >= 55.0 && self.verkauf_gesperrt(p).is_none() && !self.inbox.iter().any(|m| !m.done && matches!(m.action, Action::TransferOffer { pid, .. } if pid == p)) }).collect();
            if !kand.is_empty() {
                let p = kand[(zufall(&[&s, crate::id("wer")]) * kand.len() as f32) as usize % kand.len()];
                let (ovr, value) = (self.world.players[p].ovr, self.world.players[p].value);
                let cands: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.erste_von(c).is_none() && (self.world.clubs[c].level - ovr).abs() <= 5.0 && self.world.clubs[c].balance > value && self.kein_platz(c, p).is_none() && !self.rivale_tabu(p, self.own, c)).collect();
                if !cands.is_empty() {
                    let c = cands[(zufall(&[&s, crate::id("verein")]) * cands.len() as f32) as usize % cands.len()];
                    let fee = crate::world::round_money(value * (k("gebot_von") + (k("gebot_bis") - k("gebot_von")) * zufall(&[&s, crate::id("hoehe")])) as f64);
                    let (nm, cn) = (self.world.players[p].name.clone(), self.world.clubs[c].name.clone());
                    let body = format!("{}\n\n{}", crate::tf!("ui.dl.gebot_text", cn, money(fee), nm, money(value), 8 + h as u32), self.haltung_text(p, c));
                    self.msg(2, &cn, &crate::tf!("ui.dl.gebot_titel", nm), &body, Action::TransferOffer { pid: p, club: c, fee });
                    self.angebot_reaktion(p, c);
                    let abs = self.abs(); self.world.players[p].ps.angebote.push(abs);
                }
            }
        }
        // a loan request at the last minute for a player who hardly plays
        if zufall(&[&s, crate::id("leihe")]) < k("leihe_chance") {
            let kand: Vec<usize> = self.squad().into_iter().filter(|&p| !self.xi.contains(&p) && self.world.players[p].leihe.is_none() && self.world.players[p].age <= 26 && !self.ist_unverkaeuflich(p)).collect();
            if !kand.is_empty() {
                let p = kand[(zufall(&[&s, crate::id("lwer")]) * kand.len() as f32) as usize % kand.len()];
                let lv = self.world.clubs[self.own].level;
                let min = crate::regeln::f("transfers", "leihe.anteil_min"); // roh
                let cands: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.clubs[c].level < lv && self.world.clubs[c].level > lv - 10.0
                    && self.leih_lohn_traegt(p, c) >= min && self.leihe_denkbar(p, c, self.world.players[p].ovr >= self.world.clubs[c].level - 1.0) && self.kein_platz(c, p).is_none()).collect();
                if !cands.is_empty() {
                    let c = cands[(zufall(&[&s, crate::id("lverein")]) * cands.len() as f32) as usize % cands.len()];
                    let (nm, cn) = (self.world.players[p].name.clone(), self.world.clubs[c].name.clone());
                    let (art, body, opts) = self.leih_konditionen(p, c, self.leih_reiz(p), false);
                    self.msg(2, &cn, &crate::tf!("ui.dl.leihe_titel", nm), &format!("{}\n\n{body}", crate::tf!("ui.dl.leihe_text", cn, 8 + h as u32)), Action::Wahl { art: format!("dl:{art}"), bezug: vec![p], optionen: opts });
                    if let Some(m) = self.inbox.first_mut() { m.vereine = vec![c]; }
                }
            }
        }
        if h >= 12 { self.msg(3, crate::inhalt::t("ui.game.transferabteilung"), crate::inhalt::t("ui.dl.ende_titel"), &crate::tf!("ui.dl.ende_text", crate::wechseltermin::tag(self.naechstes_fenster())), Action::None); }
    }
    /// `sub`: the terms the message showed (transfer.rs leih_konditionen); only the club in saves from before 23.12.
    pub fn dl_antwort(&mut self, sub: &str, p: usize, key: &str) -> String {
        let c = sub.split(':').next().and_then(|x| x.parse().ok()).unwrap_or(usize::MAX);
        if key != "ja" && key != "ohne" { return crate::inhalt::t("ui.dl.leihe_abgelehnt").into(); }
        if !self.deadline() || c >= self.world.clubs.len() { return crate::inhalt::t("ui.dl.zu_spaet").into(); }
        if sub.contains(':') { return self.leihe_antwort(sub, p, key); }
        if !self.leihe_will(p, c, true) { return crate::tf!("ui.leihe.spieler_nein", self.world.players[p].name.clone(), self.world.clubs[c].name.clone()); }
        let fee = crate::world::round_money(self.world.players[p].value * crate::transfer::LEIH_GEBUEHR);
        let anteil = crate::transfer::LEIH_ANTEIL.min(self.leih_lohn_traegt(p, c));
        match self.leihe_an(p, c, fee, anteil, true) { Ok(()) => crate::inhalt::t("ui.akademie.er_wird_verliehen").into(), Err(e) => e }
    }
    /// The button: during deadline day the next hour, else the next day.
    pub fn weiter(&mut self) -> Result<(), String> {
        if self.stundenmodus() && self.dl_stunde < 12 { self.deadline_stunde(); return Ok(()); }
        self.end_day()
    }

    /// Fabian 22.11.: AI clubs may also court the user's players directly (konzept 2, question 2). Once a week in the
    /// window a detailed club he is good enough for, with a need in his group and at least his club's prestige, approaches one player
    /// who is open to a move (willingness ≥ 55): that counts as an offer for his willingness (unrest), with news and a
    /// note in the inbox, so the user can talk to him.
    fn ki_anwerben(&mut self, abs: u32) {
        let own_rep = self.world.clubs[self.own].rep;
        let woche = (crate::date::seit_start(abs) / 7).to_string();
        let mut kand: Vec<usize> = self.squad().into_iter().filter(|&p| { let pl = &self.world.players[p]; pl.ps.an && pl.ps.wb >= 55.0 && pl.leihe.is_none() && pl.youth == 0 }).collect();
        kand.sort_by(|a, b| self.world.players[*b].ps.wb.partial_cmp(&self.world.players[*a].ps.wb).unwrap());
        for p in kand {
            if zufall(&["2026", crate::id("anwerben"), &p.to_string(), &woche]) > 0.3 { continue; }
            let gr = gruppe(&self.world.players[p].pos);
            let wert = self.world.players[p].value;
            let werber = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.detailliert(c) && self.staerke_passt(c, p) && self.world.clubs[c].rep >= own_rep - 5.0 && self.world.clubs[c].balance * 0.5 + self.world.revenue(c) * 0.1 >= wert && !self.rivale_tabu(p, self.own, c))
                .filter(|&c| self.bedarf(c).iter().any(|b| b.0 == gr)).max_by(|a, b| self.world.clubs[*a].rep.partial_cmp(&self.world.clubs[*b].rep).unwrap());
            let Some(c) = werber else { continue };
            self.world.players[p].ps.angebote.push(abs);
            let (n, cn) = (self.world.players[p].name.clone(), self.world.clubs[c].name.clone());
            self.news(&crate::tf!("ui.km.anwerben", cn, n), crate::inhalt::t("ui.km.anwerben_text"));
            let co = self.co_name.clone();
            self.msg(1, &co, &crate::tf!("ui.km.anwerben", cn, n), &crate::tf!("ui.km.anwerben_post", n, cn), Action::None);
            self.grund(&n, crate::id("anwerben"), 1.0, &crate::tf!("ui.km.anwerben", cn, n));
            break; // one a week
        }
    }

    /// Loan list players of detailed AI clubs go on loan (konzept 1.6): to a club of the same country where they will
    /// probably play (at least the level of its regulars − 3), a partner club first; fee 15 % of the value.
    pub(crate) fn ki_leihen_tag(&mut self, abs: u32) {
        let liste: Vec<(usize, String)> = self.marktstatus.iter().filter(|m| m.status == Status::Leihliste).map(|m| (m.p, m.grund.clone())).collect();
        let season = self.world.season;
        let kauf = self.feature("kaufoption"); // roh
        for (p, grund) in liste {
            if zufall(&["2026", crate::id("leihblick"), &p.to_string(), &abs.to_string()]) > 0.2 { continue; }
            let pl = &self.world.players[p];
            if pl.team < 0 || pl.leihe.is_some() || self.fester_wechsel(p).is_some() || pl.contract_end < season { continue; }
            let von = pl.team as usize;
            if von == self.own || self.ki_sperre(p, von) { continue; }
            let land = self.world.leagues[self.world.clubs[von].league].land.clone();
            let gr = gruppe(&pl.pos);
            let ovr = pl.ovr;
            let gebuehr = (pl.value * 0.15 / 10_000.0).round() * 10_000.0;
            if self.abgabe_verstoss(p, von, gebuehr, true).is_some() { continue; }
            let partner: Vec<usize> = self.world.koops.iter().filter(|k| k.haupt == von).map(|k| k.partner).collect();
            let mut best: Option<(f32, usize)> = None;
            for n in 0..self.world.clubs.len() {
                if n == von || n == self.own { continue; }
                let gleich = !land.is_empty() && self.world.leagues[self.world.clubs[n].league].land == land;
                if !gleich && !partner.contains(&n) { continue; }
                if self.world.clubs[n].level > self.world.clubs[von].level || self.world.profis(n) >= 30 { continue; }
                let g = self.gruppen(n);
                let stamm = g[gr].iter().take(SOLL[gr].0).map(|&x| self.world.players[x].ovr).sum::<f32>() / SOLL[gr].0.max(1) as f32;
                if ovr < stamm - 3.0 { continue; }
                let s = -(ovr - stamm).abs() + if partner.contains(&n) { 10.0 } else { 0.0 };
                // the costly check last, and only for a club that would be the new best
                if best.map_or(true, |b| s > b.0) && self.zugang_verstoss(p, n, gebuehr, true).is_none() && self.leihe_realistisch(p, n) { best = Some((s, n)); }
            }
            let Some((_, nach)) = best else { continue };
            let talent = self.leih_talent(p, von);
            self.world.clubs[nach].balance -= gebuehr;
            self.world.clubs[von].balance += gebuehr;
            self.world.clubs[von].squad.retain(|&x| x != p);
            self.world.clubs[nach].squad.push(p);
            let pl = &mut self.world.players[p];
            pl.team = nach as i32;
            pl.listed = false;
            pl.profil.daheim = Some((von, pl.joined));
            pl.joined = abs;
            let option = if kauf && !talent && zufall(&[crate::id("kioption"), &pl.id.to_string(), &season.to_string()]) < crate::regeln::f("transfers", "wechselmarkt.ki_option") { round_money(pl.value * 1.1) } else { 0.0 };
            pl.leihe = Some(crate::transfer::Leihe { von, bis: season, anteil: 0.7, option, spielzeit: true, grund: grund.clone(), start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0 });
            self.liste_raus(p, crate::id("verliehen"));
            let (nm, vn, nn) = (self.world.players[p].name.clone(), self.world.clubs[von].name.clone(), self.world.clubs[nach].name.clone());
            let warum = if grund.is_empty() { String::new() } else { self.grund_text(p, "ui.km.grund", &grund, von) };
            let k = self.vkey("ui.km.leihe", &nm); // roh
            self.news_transfer(&crate::tf!(&k, vn, nm, nn), &warum);
        }
    }

    /// Carries out an AI move and writes the news with its chain of reasons (need of the buyer, status at the seller).
    pub(crate) fn ki_wechsel(&mut self, p: usize, von: usize, nach: usize, fee: f64, bedarf_grund: &str) {
        self.world.abloese.insert(p, fee);
        *self.world.ki_ausgaben.entry(nach).or_default() += fee;
        let status_grund = self.status_von(p).map(|s| s.grund.clone()).unwrap_or_default();
        self.weiterverkauf_abrechnen(p, von, fee);
        self.world.clubs[von].squad.retain(|&x| x != p);
        self.world.clubs[von].balance += fee;
        self.world.clubs[nach].squad.push(p);
        self.world.clubs[nach].balance -= fee;
        let lv = self.world.lohnniveau(nach);
        let (season, abs) = (self.world.season, self.abs());
        let pl = &mut self.world.players[p];
        pl.team = nach as i32;
        pl.contract_end = season + contract_years(pl.age) - 1;
        pl.wage = fair_wage(pl, lv);
        pl.joined = abs;
        pl.listed = false;
        self.liste_raus(p, crate::id("verkauft"));
        // consequences in the buying squad (Konzept 1.5 "neuer Konkurrent"): who drops out of the plan for his group goes
        // on the transfer list, a young one on the loan list
        let g = gruppe(&self.world.players[p].pos);
        let reihe = self.gruppen(nach)[g].clone();
        let plan = SOLL[g].0 + SOLL[g].1;
        if let Some(&raus) = reihe.get(plan) {
            if raus != p && nach != self.own && !self.status_von(raus).is_some_and(|x| crate::transferliste::gelistet(x.status)) {
                let jung = self.world.players[raus].age <= 23;
                let m = self.auf_liste(raus, nach, if jung { Status::Leihliste } else { Status::Transferliste }, crate::id("verdraengt"));
                self.marktstatus.retain(|x| x.p != raus);
                self.marktstatus.push(m);
                if !jung && self.verkauf_gesperrt(raus).is_none() { self.world.players[raus].listed = true; }
            }
        }
        let (nm, bn, sn, pos) = (self.world.players[p].name.clone(), self.world.clubs[nach].name.clone(), self.world.clubs[von].name.clone(), pos_de(&self.world.players[p].pos).to_string());
        let mut warum = crate::inhalt::t(&format!("ui.km.bedarf.{bedarf_grund}")).to_string();
        if !status_grund.is_empty() { warum = format!("{warum} {}", self.grund_text(p, "ui.km.grund", &status_grund, von)); }
        // voices around the deal: the buying coach, and the fans of the selling club when a regular leaves
        let trainer = crate::inhalt::anzeige(&self.world.clubs[nach].manager).to_string();
        let v = (zufall(&["stimme", &p.to_string()]) * 3.0) as usize % 3; // roh
        if !trainer.is_empty() { warum = format!("{warum} {}", crate::tf!(&format!("ui.km.stimme.trainer.{v}"), trainer, nm.clone())); }
        let mut elf = self.world.clubs[von].squad.clone();
        elf.sort_by(|a, b| self.world.players[*b].ovr.partial_cmp(&self.world.players[*a].ovr).unwrap());
        if elf.iter().take(11).any(|&x| x == p) || self.world.players[p].ovr >= self.world.clubs[von].level + 2.0 { warum = format!("{warum} {}", crate::tf!("ui.km.stimme.fans_ab", sn.clone(), nm.clone())); }
        let v = self.variante("km_wechsel", crate::inhalt::varianten("ui.km.wechsel"), &nm); // roh
        self.news_transfer(&crate::tf!(&crate::inhalt::variante_key("ui.km.wechsel", v), bn, pos, nm, sn, money(fee)), &warum);
        self.welt_tag.push((p, von, nach, fee));
        self.welt_melden(p, von, nach, fee, &format!("{} {warum}", crate::tf!("ui.km.wechsel", bn.clone(), pos, nm.clone(), sn.clone(), money(fee))));
        self.world.refresh_levels();
    }
    /// A move between two other clubs, done or agreed: into the inbox only when it concerns us, with the reason (weltrelevanz.py).
    pub(crate) fn welt_melden(&mut self, p: usize, von: usize, nach: usize, fee: f64, text: &str) {
        if let Some(g) = self.welt_bezug(p, von, nach, fee) {
            let (nm, sn, bn, abs) = (self.world.players[p].name.clone(), self.world.clubs[von].name.clone(), self.world.clubs[nach].name.clone(), self.abs());
            if self.welt_post.0 != abs { self.welt_post = (abs, 0); }
            if (self.welt_post.1 as f32) < crate::regeln::f("transfers", "ki_welt.relevanz.je_tag") {
                self.welt_post.1 += 1;
                let body = format!("{text}\n\n{}", crate::inhalt::t(&format!("lg.welt.grund.{g}"))); // roh
                self.msg(3, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("lg.welt.wechsel", nm, sn, bn), &body, Action::None);
                // the player and both clubs belong to the message: context column, transfer card, links (Fabian 23.11.)
                if let Some(m) = self.inbox.first_mut() { m.spieler = vec![p]; m.vereine = vec![von, nach]; m.werte = vec![fee as f32]; }
            }
        }
    }
    /// Why a transfer between two other clubs concerns us (weltrelevanz.py welt_bezug), in rank order; None: not for the inbox.
    pub fn welt_bezug(&self, p: usize, von: usize, nach: usize, fee: f64) -> Option<&'static str> {
        if von == self.own || nach == self.own { return None; }
        if self.negs.iter().any(|n| n.pid == p) { return Some(crate::id("verhandlung")); }
        if self.merkliste.contains(&p) { return Some(crate::id("beobachtet")); }
        let r = |k: &str| crate::regeln::f("transfers", &format!("ki_welt.relevanz.{k}")) as f64; // roh
        let pl = &self.world.players[p];
        let liga = self.league();
        let konk = |c: usize| -> bool {
            if self.world.clubs[c].league != liga { return false; }
            let tab = self.world.table(liga);
            let mein = tab.iter().position(|x| x.club == self.own);
            let sein = tab.iter().position(|x| x.club == c);
            match (mein, sein, tab.iter().find(|x| x.club == self.own).map(|x| x.p).unwrap_or(0) >= 5) {
                (Some(m), Some(s), true) => s < r("konkurrent_top") as usize || (s as i32 - m as i32).abs() <= r("konkurrent_nachbarn") as i32,
                _ => (self.world.clubs[c].level - self.club().level).abs() as f64 <= r("klasse_abstand"),
            }
        };
        let top = |c: usize| { let mut v: Vec<usize> = self.world.clubs[c].squad.clone(); v.sort_by(|a, b| self.world.players[*b].value.partial_cmp(&self.world.players[*a].value).unwrap()); v.into_iter().take(r("band_top") as usize).any(|x| x == p) };
        let band = pl.value >= r("band_ab") || top(von) || top(nach);
        if band && (konk(von) || konk(nach)) { return Some(crate::id("konkurrent")); }
        if pl.value >= r("weltstar_ab") && fee >= r("weltstar_summe_ab") { return Some(crate::id("weltstar")); }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neuzugang_verdraengt_einen() {
        let mut c = karriere();
        let nach = (0..c.world.clubs.len()).find(|&k| k != c.own && c.gruppen(k)[1].len() >= SOLL[1].0 + SOLL[1].1).unwrap();
        let von = (0..c.world.clubs.len()).find(|&k| k != c.own && k != nach && !c.gruppen(k)[1].is_empty()).unwrap();
        let p = c.gruppen(von)[1][0];
        c.world.players[p].ovr = 99.0;
        c.ki_wechsel(p, von, nach, 1e6, "qualitaet");
        let reihe = c.gruppen(nach)[1].clone();
        let raus = reihe[SOLL[1].0 + SOLL[1].1];
        assert!(c.marktstatus.iter().any(|x| x.p == raus && x.grund == "verdraengt"), "the one who drops out of the plan is listed");
    }

    fn karriere() -> Career {
        let w = World::load(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/world.json")).unwrap(), 7);
        let own = w.clubs.iter().position(|c| c.name.contains("Sunderland")).unwrap_or(0);
        Career::new(w, own, "Test")
    }

    #[test]
    fn leihliste_angebote_und_bericht() {
        let mut c = karriere();
        c.world.day = 2;
        let p = *c.squad().iter().filter(|&&p| !c.xi.contains(&p)).last().unwrap();
        c.leihe_abgeben(p).unwrap();
        assert!(c.world.players[p].leihe.is_none(), "the list alone does not loan him");
        for _ in 0..20 { c.leihangebote_tag(); c.world.day += 1; }
        let ovr = c.world.players[p].ovr;
        let n = (0..c.world.clubs.len()).filter(|&k| c.world.clubs[k].level <= ovr + 3.0 && c.world.clubs[k].level >= ovr - 10.0).count();
        let i = c.inbox.iter().position(|m| m.action_art() == Some("leihe")).unwrap_or_else(|| panic!("loan offers come in: ovr {ovr}, clubs {n}, window {:?}, liste {} inbox {:?}", c.in_window(), c.world.players[p].ps.leihliste, c.inbox.iter().map(|m| m.title.clone()).collect::<Vec<_>>()));
        c.answer(i, true, 0);
        assert!(c.world.players[p].leihe.as_ref().is_some_and(|l| l.von == c.own) && c.world.players[p].team != c.own as i32, "accepted offer loans him to that club");
        c.leih_bericht();
        assert!(c.inbox.iter().any(|m| m.title == crate::inhalt::t("ui.leihe.bericht_titel")));
    }

    #[test]
    fn deadline_day_in_stunden() {
        assert_eq!((crate::date::ymd(0, crate::world::WINDOWS[0].1), crate::date::ymd(0, crate::world::WINDOWS[1].1)), ((2026, 8, 31), (2027, 1, 31)));
        for (_, b) in [crate::world::WINDOWS[0], crate::world::WINDOWS[1]] {
            let mut c = karriere();
            let ende = |c: &Career| c.inbox.iter().filter(|m| m.title == crate::inhalt::t("ui.dl.ende_titel")).count();
            spielfrei(&mut c, &[b - 1, b]);
            c.world.day = b - 1;
            c.weiter().unwrap();
            assert_eq!((c.world.day, c.dl_stunde, ende(&c)), (b, 0, 0), "the day before is a normal day");
            for h in 1..=12 { c.weiter().unwrap(); assert_eq!((c.world.day, c.dl_stunde), (b, h), "Stunde {h}"); }
            c.weiter().unwrap();
            assert_eq!((c.world.day, c.dl_stunde), (b + 1, 0), "nach zwölf Stunden kommt der nächste Tag");
            assert!(ende(&c) == 1 && c.in_window().is_none(), "closed once, and really closed");
        }
    }

    /// A save from the time when the hours ran on 30 August too, stored in the middle of them: the day ends, the open
    /// answers come with it, and the real deadline day follows.
    #[test]
    fn stand_vom_vortag_mitten_in_den_stunden() {
        let (mut c, i) = am_deadline_day();
        let b = c.world.day;
        c.world.day = b - 1;
        spielfrei(&mut c, &[b - 1]);
        c.dl_stunde = 5;
        (c.negs[i].liegt_bis, c.negs[i].liegt_stunde) = (c.abs(), 7);
        let mut c: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        let p = c.negs[i].pid;
        c.weiter().unwrap();
        assert_eq!((c.world.day, c.dl_stunde), (b, 0));
        assert!(c.negs.iter().find(|n| n.pid == p).is_none_or(|n| n.liegt_bis == 0 && n.round > 0), "the answer came with the end of the day");
        c.weiter().unwrap();
        assert_eq!((c.world.day, c.dl_stunde), (b, 1), "deadline day starts with its first hour");
    }

    /// Loans take the same way: the club answers after hours. For our own players their bid was the first offer, the club
    /// answers at once (amtisch.rs); without live talks after hours too.
    #[test]
    fn deadline_day_leihe_und_verkauf() {
        for (verkauf, live) in [(false, true), (true, true), (true, false)] {
            let (mut c, _) = am_deadline_day();
            c.set_feature("live_verhandlung", live);
            c.negs.clear();
            c.verhandlungstempo = 1;
            let i = if verkauf {
                let p = c.squad()[0];
                // a club that may sign him and can pay
                let (k, v) = ((0..c.world.clubs.len()).find(|&k| k != c.own && c.kaderregel_verstoss(k, p).is_none() && !c.liste_voll(k, p)).unwrap(), c.world.players[p].value);
                c.world.clubs[k].balance = 1e9;
                c.world.players[p].ps.schub = 200.0; // he would go
                c.verkauf_verhandeln(p, k, v)
            } else {
                let p = (0..c.world.players.len()).find(|&p| c.world.players[p].team >= 0 && c.world.players[p].team != c.own as i32 && c.world.players[p].leihe.is_none()).unwrap();
                let i = c.neg_anlegen(p);
                c.negs[i].leihe = Some((12, 0, 0.0));
                i
            };
            assert_eq!(c.negs[i].stage, 0);
            c.submit_neg(i);
            if verkauf && live { assert!(c.negs[i].liegt_bis == 0 && c.negs[i].round == 1); continue; }
            assert!(c.negs[i].liegt_stunde == 1 && c.negs[i].round == 0, "sale {verkauf}: on the table for an hour");
            c.weiter().unwrap();
            assert!(c.negs[i].liegt_bis == 0 && c.negs[i].round > 0, "sale {verkauf}: answered");
        }
    }

    /// Takes all matches off these days.
    fn spielfrei(c: &mut Career, tage: &[u32]) {
        for l in &mut c.world.leagues { l.fixtures.retain(|f| !tage.contains(&f.day)); }
        for k in &mut c.world.cups { k.fx.retain(|x| !tage.contains(&x.f.day)); }
    }

    /// A career on the last day of the summer window (no own match), with open talks about a free agent.
    fn am_deadline_day() -> (Career, usize) {
        let mut c = karriere();
        let own = c.own;
        (c.transfer_budget, c.world.clubs[own].balance) = (1e12, 1e12);
        c.world.day = crate::world::WINDOWS[0].1;
        spielfrei(&mut c, &[crate::world::WINDOWS[0].1]);
        assert!(c.stundenmodus());
        let p = (0..c.world.players.len()).find(|&p| c.world.players[p].team >= 0 && c.world.players[p].team != c.own as i32 && c.world.players[p].ovr < 65.0).unwrap();
        let von = c.world.players[p].team as usize;
        c.world.clubs[von].squad.retain(|&x| x != p);
        c.world.players[p].team = -1;
        let i = c.neg_anlegen(p);
        assert_eq!(c.negs[i].stage, 1, "a free agent: only the player");
        (c, i)
    }

    #[test]
    fn deadline_day_antwort_nach_stunden() {
        for (tempo, von, bis) in [(1, 1, 1), (2, 2, 3)] {
            let (mut c, i) = am_deadline_day();
            c.verhandlungstempo = tempo;
            let (tag, runde) = (c.world.day, c.negs[i].round);
            c.weiter().unwrap(); // 10:00
            c.submit_neg(i);
            let h = c.negs[i].liegt_stunde;
            assert!((1 + von..=1 + bis).contains(&h) && !c.negs[i].am_zug(), "pace {tempo}: hour {h}");
            assert!(c.negs[i].text.contains(&(9 + h).to_string()), "{}", c.negs[i].text);
            while c.dl_stunde < h { assert!(c.negs[i].liegt_bis > 0 && c.negs[i].round == runde); c.weiter().unwrap(); }
            assert!(c.negs[i].liegt_bis == 0 && c.negs[i].round > runde && c.world.day == tag, "answered the same day");
        }
        // late in the evening: before the window closes, with no hour left at once
        for stunde in [9, 10, 11, 12] {
            let (mut c, i) = am_deadline_day();
            (c.verhandlungstempo, c.dl_stunde) = (2, stunde);
            c.submit_neg(i);
            assert!(c.negs[i].liegt_stunde <= 11 && (stunde < 11 || c.negs[i].liegt_bis == 0), "sent at {stunde}");
        }
        // instant stays instant
        let (mut c, i) = am_deadline_day();
        c.verhandlungstempo = 0;
        c.submit_neg(i);
        assert!(c.negs[i].liegt_bis == 0 && c.negs[i].round > 0);
    }

    #[test]
    fn deadline_day_nichts_geht_verloren() {
        // sent days ago, due tomorrow: answered with the first hour (also a save from before the hours: no liegt_stunde)
        let (mut c, i) = am_deadline_day();
        c.negs[i].liegt_bis = c.abs() + 1;
        let mut v = serde_json::to_value(&c.negs[i]).unwrap();
        v.as_object_mut().unwrap().remove("liegt_stunde").unwrap();
        c.negs[i] = serde_json::from_value(v).unwrap();
        c.weiter().unwrap();
        assert!(c.negs[i].liegt_bis == 0 && c.negs[i].round > 0, "answered in the first hour");
        // the day is ended without the hours: the answer comes with it
        let (mut c, i) = am_deadline_day();
        c.verhandlungstempo = 2;
        c.submit_neg(i);
        assert!(c.negs[i].liegt_bis > 0);
        c.negotiations(None);
        assert!(c.negs[i].liegt_bis == 0 && c.negs[i].liegt_stunde == 0 && c.negs[i].round > 0);
        // time to think: hours, not a night
        let (mut c, i) = am_deadline_day();
        let h = c.antwort_stunde(c.negs[i].pid, 12).unwrap();
        (c.negs[i].state, c.negs[i].reply_day, c.negs[i].liegt_stunde) = (NegState::Waiting, c.abs(), h);
        while c.dl_stunde < h { assert!(c.negs[i].state == NegState::Waiting); c.weiter().unwrap(); }
        assert!(c.negs[i].state != NegState::Waiting, "thought it over by hour {h}");
    }

    /// The last day of the summer window without an own match, with a loan request of deadline day at the top.
    fn mit_leihanfrage() -> Career {
        let mut c = karriere();
        let l = c.league();
        c.world.day = crate::world::WINDOWS[0].1;
        c.world.leagues[l].fixtures.retain(|f| f.day != c.world.day);
        for k in &mut c.world.cups { k.fx.retain(|x| x.f.day != c.world.day); }
        assert!(c.deadline() && c.today_match().is_none());
        for _ in 0..50 {
            if c.inbox.iter().any(|m| m.action_art() == Some("dl")) { return c; }
            // another season number is another draw for the same hours
            if c.dl_stunde >= 12 { c.dl_stunde = 0; c.world.season += 1; }
            c.deadline_stunde();
        }
        panic!("no loan request in 50 hours");
    }

    /// Kai 23.12.: the request shows its terms, and exactly these are booked.
    #[test]
    fn deadline_leihe_angezeigt_ist_verbucht() {
        let mut c = mit_leihanfrage();
        let i = c.inbox.iter().position(|m| m.action_art() == Some("dl")).unwrap();
        let Action::Wahl { art, bezug, .. } = c.inbox[i].action.clone() else { panic!() };
        assert!(art.split(':').count() >= 5, "the terms stand in the message: {art}");
        let p = bezug[0];
        c.world.players[p].wage = c.world.players[p].wage.max(100_000.0);
        c.world.players[p].age = 24; // an obligation to buy is for players from 21 on
        // every kind of clause: none, option, obligation
        let mut arten = [false; 3];
        for k in (0..c.world.clubs.len()).filter(|&k| k != c.own) {
            let (sub, body, opts) = c.leih_konditionen(p, k, 0.5, false);
            let t: Vec<&str> = sub.split(':').collect();
            let art = match t.get(5) { None => 0, Some(&"0") => 1, _ => 2 };
            if arten[art] || !c.leihe_will(p, k, t[3] == "1") { continue; }
            arten[art] = true;
            for key in opts.iter().map(|o| o.0.clone()).filter(|x| x != "nein") {
                let mut n = c.clone();
                n.inbox[i].action = Action::Wahl { art: format!("dl:{sub}"), bezug: vec![p], optionen: opts.clone() };
                let kasse = n.world.clubs[n.own].balance;
                n.answer(i, true, opts.iter().position(|o| o.0 == key).unwrap() as u8);
                let Some(l) = n.world.players[p].leihe.clone() else { assert_eq!(key, "ohne", "{}", n.inbox[i].body); continue };
                let lohn = c.world.players[p].wage;
                let zeile = crate::tf!("ui.leihe.gehalt_zeile", crate::world::lohn(lohn), crate::world::lohn(lohn * l.anteil as f64), crate::world::lohn(lohn * (1.0 - l.anteil as f64)));
                assert!(body.contains(&zeile) && body.contains(&format!("{:.0} %", l.anteil * 100.0)) && body.contains(&money(l.gebuehr)), "{l:?}\n{body}");
                assert_eq!(n.world.clubs[n.own].balance - kasse, l.gebuehr);
                if key == "ohne" { assert_eq!(l.option, 0.0); continue; }
                let kauf = match art { 0 => format!("{}.", crate::inhalt::t("ui.leihe.ohne_kauf")), x => crate::tf!(if x == 2 { "ui.wm.leihe.angebot_pflicht" } else { "ui.wm.leihe.angebot_option" }, c.world.clubs[k].name.clone(), money(l.option)) };
                assert!(body.contains(&kauf) && (l.option > 0.0) == (art > 0) && l.pflicht == (art == 2), "{l:?}\n{body}");
            }
        }
        assert_eq!(arten, [true; 3], "all three kinds were checked");
        // a request from a save before: only the club in it, still answered
        let k = (0..c.world.clubs.len()).find(|&k| k != c.own && c.leihe_will(p, k, true)).unwrap();
        c.inbox[i].action = Action::Wahl { art: format!("dl:{k}"), bezug: vec![p], optionen: vec![("ja".into(), String::new()), ("nein".into(), String::new())] };
        c.answer(i, true, 0);
        assert_eq!(c.world.players[p].team, k as i32);
    }

    /// Kai 23.12.: what has to be decided today is due today and gone tomorrow, and nobody says yes for the coach.
    #[test]
    fn deadline_anfragen_heute_faellig() {
        let mut c = mit_leihanfrage();
        let heute = c.abs();
        let id = c.inbox.iter().find(|m| m.action_art() == Some("dl")).unwrap().id;
        let Action::Wahl { bezug, .. } = c.inbox[c.msg_platz(id, 0)].action.clone() else { panic!() };
        let q = c.squad().into_iter().find(|&q| q != bezug[0]).unwrap();
        c.msg(2, "x", "Bid", "x", Action::TransferOffer { pid: q, club: 1, fee: 1e6 });
        let gebot = c.inbox[0].id;
        c.leihangebot_senden(q, 1, 0.5, false);
        let leihe = c.inbox[0].id;
        // the last-minute request is for today; a bid or a loan offer can still be agreed for the next window
        for (x, tage) in [(id, 0), (gebot, crate::transfer::ANGEBOT_TAGE), (leihe, 5)] { let m = &c.inbox[c.msg_platz(x, 0)]; assert!(m.id == x && m.pflicht > 0 && m.frist == heute + tage, "{}: {} {heute}", m.title, m.frist); }
        c.dl_stunde = 12;
        c.weiter().unwrap();
        assert_eq!(c.abs(), heute + 1);
        let m = &c.inbox[c.msg_platz(id, 0)];
        assert!(m.id == id && m.done && m.body.ends_with(crate::inhalt::t("ui.vorgang.ohne_antwort_abgelaufen")), "{}", m.body);
        for x in [gebot, leihe] { assert!(!c.inbox[c.msg_platz(x, 0)].done); }
        for p in [bezug[0], q] { assert!(c.world.players[p].leihe.is_none() && c.world.players[p].team == c.own as i32); }
        // a week before the end the usual five days stay
        c.world.day = crate::world::WINDOWS[0].1 - 10;
        c.leihangebot_senden(q, 1, 0.5, false);
        assert_eq!(c.inbox[0].frist, c.abs() + 5);
    }

    #[test]
    fn bedarf_status_und_gruende() {
        let mut c = karriere();
        // a club that loses both keepers has an urgent need for a goalkeeper
        let k = (0..c.world.clubs.len()).find(|&k| k != c.own && c.detailliert(k)).unwrap();
        let tw: Vec<usize> = c.world.clubs[k].squad.iter().copied().filter(|&p| c.world.players[p].pos == "GK").collect();
        for &p in &tw { c.world.players[p].inj = 90; }
        let b = c.bedarf(k);
        assert_eq!(b.first().map(|x| (x.0, x.2)), Some((0, "leer")), "{b:?}");
        assert!(b.len() <= 4);
        // the weekly review: lists with reasons, at most 15 % of a squad on the transfer list and 20 % on the loan list
        c.marktstatus_pruefen();
        for k in 0..c.world.clubs.len() {
            if k == c.own || !c.detailliert(k) { continue; }
            let n = c.world.clubs[k].squad.len() as f32;
            let zahl = |st: Status| c.marktstatus.iter().filter(|s| c.world.players[s.p].team == k as i32 && s.status == st).count() as f32;
            assert!(zahl(Status::Transferliste) <= (n * 0.15).ceil() && zahl(Status::Leihliste) <= (n * 0.20).ceil(), "too many listed at {k} of {n}");
        }
        assert!(c.marktstatus.iter().all(|s| !matches!(s.status, Status::Transferliste | Status::Leihliste) || !s.grund.is_empty()), "jede Liste hat einen Grund");
    }

    /// Agreed deals: the weekly throw for starters does not stop them on their day; the setting "AI transfers" ends them.
    #[test]
    fn vereinbarte_wechsel_von_stammspielern() {
        let mut c = karriere();
        c.world.day = 10;
        let abs = c.abs();
        for von in (0..c.world.clubs.len()).filter(|&k| k != c.own) {
            for p in c.world.clubs[von].squad.clone() {
                let preis = c.world.players[p].value;
                let nach = (0..c.world.clubs.len()).step_by(7).find(|&n| n != c.own && n != von && !c.anbahnung.iter().any(|a| a.nach == n) && c.ki_kauf_verstoss(p, von, n, preis) == Some("stamm") && c.ki_wechsel_verstoss(p, Some(von), n, preis, false).is_none());
                if let Some(nach) = nach { c.anbahnung.push(crate::game::Anbahnung { p, von, nach, preis, grund: "breite".into(), fertig: abs, stufe: 0, ab: 0 }); break; }
            }
            if c.anbahnung.len() == 20 { break; }
        }
        let deals = c.anbahnung.clone();
        assert_eq!(deals.len(), 20);
        let weg = |c: &Career| deals.iter().filter(|a| c.world.players[a.p].team == a.nach as i32).count();
        for stufe in [1, 2] {
            let mut d = c.clone();
            d.ki_transfers = stufe;
            for a in d.anbahnung.iter_mut() { a.fertig = abs + 5; }
            d.anbahnungen_abschliessen();
            assert_eq!((weg(&d), d.anbahnung.len()), (0, 0), "level {stufe} ends the talks at once");
        }
        c.anbahnungen_abschliessen();
        assert!(weg(&c) >= 14, "only the usual share falls through: {} of 20", weg(&c));
    }

    #[test]
    fn familie_bis_19() {
        let mut c = karriere();
        let p = c.world.players.iter().position(|x| x.team >= 0 && x.team != c.own as i32).unwrap();
        c.world.players[p].age = 18;
        let t = c.familie_typ(p).unwrap();
        assert!(["vater", "mutter", "bodenstaendig", "berater"].contains(&t));
        assert!(c.familie_bonus(p).abs() <= 0.15);
        c.world.players[p].age = 20;
        assert!(c.familie_typ(p).is_none() && c.familie_bonus(p) == 0.0, "ab 20 ohne Familie");
    }

    #[test]
    fn ki_wirbt_wechselwillige_an() {
        let mut c = karriere();
        let sq = c.squad();
        for &p in &sq { c.world.players[p].ps.wb = 90.0; c.world.players[p].ps.an = true; }
        // nobody courts players far below every club (Kai 27.12.)
        let mut d = c.clone();
        for &p in &sq { d.world.players[p].ovr = 5.0; }
        for _ in 0..31 { d.ki_markt_tag(); d.world.day += 1; }
        assert!(sq.iter().all(|&p| d.world.players[p].ps.angebote.is_empty()));
        let vorher = c.inbox.len();
        for _ in 0..31 { c.ki_markt_tag(); c.world.day += 1; }
        let umworben = sq.iter().filter(|&&p| !c.world.players[p].ps.angebote.is_empty()).count();
        assert!(umworben >= 1 && umworben <= 5, "einmal je Woche: {umworben}");
        assert!(c.inbox.len() > vorher);
        assert!(sq.iter().all(|&p| c.world.players[p].team == c.own as i32), "Anwerben ist kein Kauf");
    }

    #[test]
    fn wechsel_mit_gruenden_im_fenster() {
        let mut c = karriere();
        let vorher: Vec<i32> = c.world.players.iter().map(|p| p.team).collect();
        for _ in 0..31 { c.ki_markt_tag(); c.world.day += 1; }
        let bewegt = c.world.players.iter().enumerate().filter(|(i, p)| p.team != vorher[*i] && p.team >= 0 && vorher[*i] >= 0).count();
        assert!(bewegt > 0, "im Sommerfenster wechselt jemand");
        assert!(c.world.players.iter().enumerate().all(|(i, p)| !(vorher[i] == c.own as i32 && p.team != c.own as i32)), "KI kauft nie direkt beim Nutzer");
        assert!(c.feed.iter().any(|n| !n.text.is_empty()), "jede Meldung hat einen Grund");
    }
    #[test]
    fn fremder_wechsel_nur_mit_bezug() {
        let mut c = karriere();
        let andere: Vec<usize> = (0..c.world.clubs.len()).filter(|&x| x != c.own && !c.world.clubs[x].squad.is_empty()).take(2).collect();
        let (von, nach) = (andere[0], andere[1]);
        let p = *c.world.clubs[von].squad.iter().min_by(|a, b| c.world.players[**a].value.partial_cmp(&c.world.players[**b].value).unwrap()).unwrap();
        let n0 = c.inbox.len();
        c.ki_wechsel(p, von, nach, 1000.0, crate::id("breite"));
        let ohne = c.inbox.len() - n0;
        let q = *c.world.clubs[von].squad.iter().min_by(|a, b| c.world.players[**a].value.partial_cmp(&c.world.players[**b].value).unwrap()).unwrap();
        c.merkliste.push(q);
        c.ki_wechsel(q, von, nach, 1000.0, crate::id("breite"));
        assert!(c.inbox.len() - n0 > ohne, "a watched player's move reaches the inbox");
        assert_eq!(c.welt_bezug(q, nach, von, 0.0), Some("beobachtet"));
    }
}

#[cfg(test)]
mod menge {
    use super::*;
    /// Measures how many players the first-division clubs sign in one summer window on the real world (konzept 1.8:
    /// 6–10 incl. loans and youth). Run with `cargo test --release wechselmenge -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn wechselmenge() {
        let d = crate::fl27::sider().join("livecpk/_FL26-27-Def/common/etc/pesdb");
        if !crate::fl27::echte_welt(&d) { return; }
        let w = World::from_pesdb(&d, 7).unwrap();
        let own = w.clubs.iter().position(|c| c.id == 396).unwrap();
        let mut c = Career::new(w, own, "Test");
        let vorher: Vec<i32> = c.world.players.iter().map(|p| p.team).collect();
        let t0 = std::time::Instant::now();
        while c.in_window().is_some() || c.world.day < 36 { c.ki_markt_tag(); c.world.day += 1; if c.world.day > 71 { break; } }
        let tage = c.world.day;
        let mut zu: std::collections::HashMap<usize, usize> = Default::default();
        for (i, p) in c.world.players.iter().enumerate() { if p.team >= 0 && p.team != vorher[i] { *zu.entry(p.team as usize).or_default() += 1; } }
        let d1: Vec<usize> = (0..c.world.clubs.len()).filter(|&k| c.world.leagues[c.world.clubs[k].league].key.contains("D1_LEAGUE")).collect();
        let summe: usize = d1.iter().map(|k| zu.get(k).copied().unwrap_or(0)).sum();
        eprintln!("{tage} Tage, {:.1} s, Erstligisten {}, Zugänge je Verein {:.2}", t0.elapsed().as_secs_f32(), d1.len(), summe as f32 / d1.len() as f32);
    }
    /// Weekly arrivals and departures on the transfer and loan list, in and out of the window (a sample, not a rule).
    /// `CALCIOM_WELT=<pesdb folder> cargo test --release liste_messen -- --ignored --nocapture` (else the demo world).
    #[test]
    #[ignore]
    fn liste_messen() {
        let w = match std::env::var("CALCIOM_WELT") { Ok(d) => World::from_pesdb(std::path::Path::new(&d), 7).unwrap(), Err(_) => crate::world::testwelt(7) };
        let own = w.clubs.iter().position(|c| c.name.contains("Chelsea")).unwrap_or(3);
        let mut c = Career::new(w, own, "Test");
        let stand = |c: &Career| [Status::Transferliste, Status::Leihliste].map(|s| c.marktstatus.iter().filter(|m| m.status == s).map(|m| m.p).collect::<std::collections::BTreeSet<usize>>());
        let mut alt = stand(&c);
        for _ in 0..std::env::var("CALCIOM_TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(210u32) {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.ultimatum = None; c.fired = false; c.press = None;
            if c.end_day().is_err() { break; }
            if crate::date::seit_start(c.abs()) % 7 == 1 {
                let neu = stand(&c);
                let z = |i: usize| format!("{} (+{} -{})", neu[i].len(), neu[i].difference(&alt[i]).count(), alt[i].difference(&neu[i]).count());
                let l = c.league();
                let liga = |m: &std::collections::BTreeSet<usize>| m.iter().filter(|p| { let t = c.world.players[**p].team; t >= 0 && c.world.clubs[t as usize].league == l }).count();
                let (zu, ab): (Vec<_>, Vec<_>) = (neu[0].difference(&alt[0]).copied().collect(), alt[0].difference(&neu[0]).copied().collect());
                let mut gr: std::collections::BTreeMap<String, usize> = Default::default();
                for m in c.marktstatus.iter().filter(|m| c.neu_auf_liste(m)) { *gr.entry(format!("+{}", m.grund)).or_default() += 1; }
                for a in c.liste_ab.iter().filter(|a| a.tag + 7 > c.abs()) { *gr.entry(format!("-{}", a.grund)).or_default() += 1; }
                let li_ab = c.liste_ab.iter().filter(|a| a.tag + 7 > c.abs() && a.liste == Status::Transferliste && c.world.clubs[a.verein].league == l).count();
                eprintln!("  own league: {} on the transfer list, +{} -{}  reasons {gr:?}", liga(&neu[0]), liga(&zu.iter().copied().collect()), li_ab);
                for p in zu.iter().take(1) { if let Some(m) = c.status_von(*p) { eprintln!("  + {}", c.grund_text(*p, "ui.km.grund", &m.grund, m.verein)); } }
                for p in ab.iter().take(1) { if let Some(a) = c.liste_ab.iter().find(|a| a.p == *p) { eprintln!("  - {}", c.grund_text(*p, "ui.km.ab", &a.grund, a.verein)); } }
                eprintln!("day {:3} {} transfer list {} loan list {}", c.world.day, if c.in_window().is_some() { "window" } else { "      " }, z(0), z(1));
                alt = neu;
            }
        }
    }
    /// Measurement: moves between other clubs per season, their fees, squad sizes, time per day and the size of the save.
    /// Without league matches, so three seasons of three worlds are quick.
    #[test]
    #[ignore]
    fn ki_wechsel_messen() {
        std::thread::scope(|s| for saat in [7u64, 11, 23] { s.spawn(move || {
            let mut c = Career::new(crate::world::testwelt(saat), 0, "Test"); // roh
            let (mut ms, mut lang) = (0.0f64, 0.0f64);
            for saison in 0..3 {
                for tag in 0..crate::date::SEASON_DAYS {
                    for l in &mut c.world.leagues { l.fixtures.clear(); }
                    if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
                    (c.ultimatum, c.fired, c.press) = (None, false, None);
                    let t = std::time::Instant::now();
                    if c.end_day().is_err() { panic!("day {tag}"); }
                    let d = t.elapsed().as_secs_f64() * 1000.0;
                    if tag != 333 { ms += d; lang = lang.max(d); }
                    if tag == 335 || tag == 154 {
                        let k: Vec<usize> = (0..c.world.clubs.len()).filter(|&k| k != 0 && c.detailliert(k)).map(|k| c.world.profis(k)).collect();
                        println!("seed {saat} season {saison} day {tag}: squads {}..{}", k.iter().min().unwrap(), k.iter().max().unwrap());
                    }
                }
                let von = saison * crate::date::SEASON_DAYS + crate::date::KARRIERE_START; // a year from 1 August, like the days above
                let w: Vec<_> = c.world.wechsel.iter().filter(|w| w.abs >= von && w.abs < von + crate::date::SEASON_DAYS && w.art == 0 && w.von > 0 && w.nach > 0).collect();
                let d: Vec<_> = w.iter().filter(|w| c.detailliert(w.nach as usize)).collect();
                let summe = |v: &mut dyn Iterator<Item = f64>| v.sum::<f64>() / 1e6;
                println!("seed {saat} season {saison}: moves {} ({:.0} M), of clubs in detail {} ({:.0} M), on a window's first day {}", w.len(), summe(&mut w.iter().map(|w| w.fee)), d.len(), summe(&mut d.iter().map(|w| w.fee)), d.iter().filter(|w| [184, 0].contains(&(w.abs % 365))).count());
            }
            println!("seed {saat}: {:.1} ms a day, longest {lang:.0} ms, save {:.2} MB", ms / (3.0 * 364.0), serde_json::to_vec(&c).unwrap().len() as f64 / 1e6);
        }); });
    }
}
