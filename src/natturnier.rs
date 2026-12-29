//! Competitions of the national teams that are played match by match (package 3, 23.12.2026): the finals of the World Cup
//! and the continental championships over their real days, with groups, best thirds and the fixed knock-out bracket.
//! Dates, brackets and rules stand in assets/regeln/nationalwettbewerbe.toml; squads and the strength of a nation come
//! from nationalteams.rs.
use crate::nationalteams::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// One match: `tag` is season * 365 + day; `runde` 0 in the groups, then 1, 2 … through the knock-out rounds. Teams still open
/// are 0 and come from `von`: "1A" and "2A" (group places), "3ABCDF" (a third of one of these groups), "W74" and "L101"
/// (winner and loser of match 74 and 101). `bein` 1 and 2 are the legs of a tie, 0 is a single match.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct NatSpiel { pub tag: u32, pub runde: u8, pub gr: u8, pub nr: u16, pub bein: u8, pub h: u16, pub a: u16, pub von: (String, String), pub hg: i16, pub ag: i16, pub vl: bool, pub elf: Option<(u8, u8)>, pub tore: Vec<(usize, u8)>,
    /// Qualifiers and Nations League (natquali.rs): the match day of a break it belongs to; finals: neutral ground is the rule.
    pub slot: u32, pub neutral: bool }
/// A competition being played, or the last edition once it is over.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct NatTurnier {
    pub kz: String, pub name: String, pub jahr: i32, pub gruppen: Vec<Vec<u16>>, pub spiele: Vec<NatSpiel>,
    /// Squads (nation, players) of a tournament, and the nations that have gone home.
    pub kader: Vec<(u16, Vec<usize>)>, pub raus: Vec<u16>,
    /// Yellow cards and matches banned per player.
    pub karten: HashMap<usize, (u8, u8)>,
    pub sieger: u16, pub zweiter: u16, pub fertig: bool,
    /// A stage of the qualifiers (its id; empty: the finals), and ties without an opponent (number, nation).
    pub stufe: String, pub frei: Vec<(u16, u16)>,
}
/// Away with a national team: from, to (season * 365 + day, both days included), and whether it is the holiday after a tournament.
pub type NatWeg = (u32, u32, bool);
/// A row of a group's table.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct NatZeile { pub nat: u16, pub sp: u8, pub s: u8, pub u: u8, pub n: u8, pub t: i16, pub g: i16, pub pkt: u8 }
/// What the day brought: for the news and the own club.
pub enum NatMeldung {
    /// A squad was named (index in World::nat_turniere).
    Kader(usize),
    /// A nation is out: tournament, nation, the matches of the round it went out in (0 group stage, 16, 8, 4, 2, 1 the final).
    Raus(usize, u16, u8),
    Sieger(usize),
    /// Injured on duty: player, days.
    Verletzt(usize, u16),
    /// The end of an international break: player, goals, days injured.
    Fenster(Vec<(usize, u16, u16)>),
    /// A title won outside the finals (Nations League): name in the rules, year, nation.
    Titel(String, i32, u16),
}
/// The rules of a tournament from nationalwettbewerbe.toml.
pub struct Endrunde {
    pub kz: String, pub name: String, pub erst: i32, pub rhythmus: i32, start: Option<(u32, u32)>, ausgaben: HashMap<i32, Option<(u32, u32)>>,
    /// Days after the opening match: per match day and group; the knock-out rounds: number, home, away, day.
    gruppentage: Vec<Vec<u32>>, ko: Vec<Vec<(u16, String, String, u32)>>, tafel: Option<HashMap<String, String>>,
    pub direkt: bool, vl: bool, gelb: Vec<u8>, kader: usize, pub gruppen: usize, fest: HashMap<i32, Vec<Vec<String>>>,
}
/// Best thirds of several groups ("3ABCDF"), not the third of one group ("3A").
fn dritter(von: &str) -> bool { von.starts_with('3') && von.len() > 2 }
fn datum(s: &str) -> Option<(u32, u32)> { let (m, t) = s.split_once('-')?; Some((m.parse().ok()?, t.parse().ok()?)) }
/// season * 365 + day of a date.
pub fn abs_tag(jahr: i32, m: u32, t: u32) -> u32 {
    let saison = (jahr - crate::date::START_YEAR - (m < 7) as i32).max(0) as u32;
    let d = (0..crate::date::SEASON_DAYS).find(|&d| { let (_, a, b) = crate::date::ymd(saison, d); (a, b) == (m, t.min(28)) }).unwrap_or(0) + t.saturating_sub(28);
    crate::game::abs_day(saison, d)
}
fn n(s: &str) -> f32 { crate::regeln::f("nationaltrainer", &format!("pes_m.{s}")) }

/// The finals with a match plan, in the order of the file.
pub fn endrunden() -> &'static Vec<Endrunde> {
    static E: std::sync::OnceLock<Vec<Endrunde>> = std::sync::OnceLock::new();
    E.get_or_init(|| crate::regeln::wert("nationalwettbewerbe", crate::id("wettbewerb")).as_array().into_iter().flatten().filter(|w| w["ko"].is_array()).map(|w| {
        let zahl = |k: &str, sonst: i64| w[k].as_i64().unwrap_or(sonst);
        let ja = |k: &str| w[k].as_bool().unwrap_or(false);
        let art = w["baum"].as_str().map(|b| crate::regeln::wert("nationalwettbewerbe", &format!("dritte_tafel.{b}")));
        Endrunde {
            kz: w["kuerzel"].as_str().unwrap_or("").into(), name: w["name"].as_str().unwrap_or("").into(), erst: zahl("erstes_jahr", 0) as i32, rhythmus: zahl(crate::id("rhythmus"), 4).max(1) as i32,
            start: w["start"].as_str().and_then(datum),
            ausgaben: w["ausgaben"].as_object().into_iter().flatten().filter_map(|(j, d)| Some((j.parse().ok()?, d.as_str().and_then(datum)))).collect(),
            gruppentage: w["gruppentage"].as_array().into_iter().flatten().map(|r| r.as_array().into_iter().flatten().map(|x| x.as_u64().unwrap_or(0) as u32).collect()).collect(),
            ko: w["ko"].as_array().into_iter().flatten().map(|r| r.as_array().into_iter().flatten().filter_map(|x| {
                let t: Vec<&str> = x.as_str()?.split_whitespace().collect();
                Some((t.first()?.parse().ok()?, t.get(1)?.to_string(), t.get(2)?.to_string(), t.get(3)?.parse().ok()?))
            }).collect()).collect(),
            tafel: art.and_then(|a| a.as_object()).map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect()),
            direkt: ja(crate::id("direktvergleich")), vl: !ja("vl_nur_finale"), kader: zahl(crate::id("kader"), 23) as usize, gruppen: zahl(crate::id("gruppen"), 1).max(1) as usize,
            gelb: w["gelb_gestrichen_nach"].as_array().into_iter().flatten().filter_map(|x| Some(x.as_u64()? as u8)).collect(),
            fest: w["gruppen_fest"].as_object().into_iter().flatten().filter_map(|(j, g)| Some((j.parse().ok()?, g.as_array()?.iter().map(|g| g.as_array().into_iter().flatten().filter_map(|c| Some(c.as_str()?.to_string())).collect()).collect()))).collect(),
        }
    }).collect())
}
impl Endrunde {
    /// The opening day of the edition in this year, None when there is none.
    pub fn beginn(&self, jahr: i32) -> Option<u32> {
        let (m, t) = match self.ausgaben.get(&jahr) { Some(d) => (*d)?, None => self.start.filter(|_| jahr >= self.erst && (jahr - self.erst) % self.rhythmus == 0)? };
        Some(abs_tag(jahr, m, t))
    }
    /// The drawn groups of an edition the rules know already (codes).
    pub fn fest(&self, jahr: i32) -> Option<&Vec<Vec<String>>> { self.fest.get(&jahr) }
    pub fn dauer(&self) -> u32 { self.ko.iter().flatten().map(|x| x.3).max().unwrap_or(0) }
    /// The match plan for these groups. A world with too few nations for the real bracket plays a plain one: the group places
    /// seeded against each other.
    fn spielplan(&self, gruppen: &[Vec<u16>], beginn: u32) -> Vec<NatSpiel> {
        // four play each other; eight (Gold Cup) meet one team of each of the four bands, a band being two neighbours in the draw
        const VIER: &[&[(usize, usize)]] = &[&[(0, 1), (2, 3)], &[(0, 2), (3, 1)], &[(3, 0), (1, 2)]];
        const ACHT: &[&[(usize, usize)]] = &[&[(0, 6), (1, 7), (2, 4), (3, 5)], &[(4, 0), (5, 1), (6, 2), (7, 3)], &[(0, 2), (1, 3), (4, 6), (5, 7)], &[(1, 0), (3, 2), (5, 4), (7, 6)]];
        let mut v = vec![];
        for (r, paare) in if gruppen.iter().any(|g| g.len() > 4) { ACHT } else { VIER }.iter().enumerate() { for (g, gr) in gruppen.iter().enumerate() {
            let tag = beginn + self.gruppentage.get(r).and_then(|t| t.get(g % t.len().max(1))).copied().unwrap_or(r as u32 * 5);
            for &(h, a) in *paare { if let (Some(&h), Some(&a)) = (gr.get(h), gr.get(a)) { v.push(NatSpiel { tag, gr: g as u8, h, a, hg: -1, ag: -1, ..Default::default() }); } }
        } }
        let passt = self.ko.iter().flatten().flat_map(|x| [&x.1, &x.2]).filter(|s| s.starts_with('1')).count() == gruppen.len();
        let ko = if passt { self.ko.clone() } else {
            let letzter = |r: usize| self.ko.len().checked_sub(r + 1).and_then(|i| self.ko[i].first()).map_or(self.dauer(), |x| x.3);
            let buchstabe = |i: usize| (b'A' + i as u8) as char; // roh
            let mut teiln: Vec<String> = (0..gruppen.len()).map(|i| format!("1{}", buchstabe(i))).chain((0..gruppen.len()).rev().map(|i| format!("2{}", buchstabe(i)))).collect(); // roh
            let mut groesse = 1; while groesse * 2 <= teiln.len() { groesse *= 2; }
            teiln.truncate(groesse);
            let (mut nr, mut runden) = (1u16, vec![]);
            while teiln.len() > 1 {
                let k = teiln.len();
                let rest = (k as f32).log2() as usize - 1;
                let runde: Vec<_> = (0..k / 2).map(|i| (nr + i as u16, teiln[i].clone(), teiln[k - 1 - i].clone(), letzter(rest))).collect();
                teiln = runde.iter().map(|x| format!("W{}", x.0)).collect(); // roh
                nr += k as u16 / 2;
                runden.push(runde);
            }
            runden
        };
        for (r, runde) in ko.into_iter().enumerate() { for (nr, h, a, t) in runde { v.push(NatSpiel { tag: beginn + t, runde: r as u8 + 1, nr, von: (h, a), hg: -1, ag: -1, ..Default::default() }); } }
        v
    }
}

/// A group's table, best first. `direkt`: level on points, the matches between the teams come first (UEFA, FIFA, AFC, CAF),
/// else the goal difference of all matches (CONMEBOL, CONCACAF, OFC); `punkte` (the ranking) decides last.
/// shortcut: the head-to-head table is not started again for those still level in it, fair play and drawing of lots are left out.
pub fn nat_tabelle(nats: &[u16], spiele: &[&NatSpiel], direkt: bool, punkte: &dyn Fn(u16) -> f32) -> Vec<NatZeile> {
    let zaehlen = |unter: &[u16]| -> Vec<NatZeile> {
        let mut t: Vec<NatZeile> = unter.iter().map(|&nat| NatZeile { nat, ..Default::default() }).collect();
        for x in spiele.iter().filter(|x| x.hg >= 0 && unter.contains(&x.h) && unter.contains(&x.a)) {
            for (nat, a, b) in [(x.h, x.hg, x.ag), (x.a, x.ag, x.hg)] {
                let Some(r) = t.iter_mut().find(|r| r.nat == nat) else { continue };
                r.sp += 1; r.t += a; r.g += b;
                if a > b { r.s += 1; r.pkt += 3; } else if a == b { r.u += 1; r.pkt += 1; } else { r.n += 1; }
            }
        }
        t
    };
    let mut t = zaehlen(nats);
    let unter: HashMap<u16, NatZeile> = if !direkt { Default::default() } else {
        t.iter().flat_map(|r| { let gleich: Vec<u16> = t.iter().filter(|x| x.pkt == r.pkt).map(|x| x.nat).collect(); zaehlen(&gleich).into_iter().filter(|x| x.nat == r.nat).collect::<Vec<_>>() }).map(|r| (r.nat, r)).collect()
    };
    let wert = |r: &NatZeile| { let d = unter.get(&r.nat).copied().unwrap_or_default(); (r.pkt, d.pkt, d.t - d.g, d.t, r.t - r.g, r.t) };
    t.sort_by(|a, b| wert(b).cmp(&wert(a)).then(punkte(b.nat).total_cmp(&punkte(a.nat))));
    t
}
/// Which third goes to which match: `plaetze` are the groups each slot may take ("ABCDF"), `gruppen` those whose thirds are
/// through. The official table where there is one, else the first way in which every slot gets an allowed group.
pub fn dritte_verteilen(plaetze: &[String], gruppen: &str, tafel: Option<&HashMap<String, String>>) -> Vec<char> {
    if let Some(z) = tafel.and_then(|t| t.get(gruppen)).filter(|z| z.len() == plaetze.len()) { return z.chars().collect(); }
    fn suche(plaetze: &[String], frei: &mut Vec<char>, streng: bool) -> Option<Vec<char>> {
        let Some((p, rest)) = plaetze.split_first() else { return Some(vec![]) };
        for i in 0..frei.len() {
            if streng && !p.contains(frei[i]) { continue; }
            let c = frei.remove(i);
            if let Some(mut v) = suche(rest, frei, streng) { v.insert(0, c); return Some(v); }
            frei.insert(i, c);
        }
        None
    }
    let mut frei: Vec<char> = gruppen.chars().collect();
    suche(plaetze, &mut frei, true).or_else(|| suche(plaetze, &mut frei, false)).unwrap_or_default()
}

impl NatTurnier {
    pub fn gruppenspiele(&self, g: usize) -> Vec<&NatSpiel> { self.spiele.iter().filter(|x| x.runde == 0 && x.gr as usize == g).collect() }
    fn gruppe_fertig(&self, g: usize) -> bool { self.gruppenspiele(g).iter().all(|x| x.hg >= 0) }
    /// How many of each group are sure to go through.
    pub fn weiter(&self) -> usize { self.spiele.iter().flat_map(|x| [&x.von.0, &x.von.1]).filter(|v| v.len() == 2).filter_map(|v| v[..1].parse().ok()).max().unwrap_or(0) }
    /// Places for the best thirds.
    pub fn dritte(&self) -> usize { self.spiele.iter().flat_map(|x| [&x.von.0, &x.von.1]).filter(|v| dritter(v)).count() }
    /// Winner and loser of a knock-out tie, once it is decided.
    pub fn entschieden(&self, nr: u16) -> Option<(u16, u16)> {
        if let Some(f) = self.frei.iter().find(|f| f.0 == nr) { return Some((f.1, 0)); }
        let v: Vec<&NatSpiel> = self.spiele.iter().filter(|x| x.runde > 0 && x.nr == nr).collect();
        let l = v.last()?;
        if v.iter().any(|x| x.hg < 0) { return None; }
        let (mut h, mut a) = (l.hg, l.ag);
        if let [hin, _] = v[..] { h += hin.ag; a += hin.hg; }
        let sieg = match l.elf { Some((x, y)) => x > y, None => h > a };
        Some(if sieg { (l.h, l.a) } else { (l.a, l.h) })
    }
    /// Matches of the round a nation went out in (0: the group stage).
    pub fn endstation(&self, nat: u16) -> u8 {
        let platz3 = |x: &NatSpiel| x.von.0.starts_with('L');
        let Some(r) = self.spiele.iter().filter(|x| x.runde > 0 && !platz3(x) && (x.h == nat || x.a == nat)).map(|x| x.runde).max() else { return 0 };
        let mut nr: Vec<u16> = self.spiele.iter().filter(|x| x.runde == r && !platz3(x)).map(|x| x.nr).collect();
        nr.sort(); nr.dedup();
        nr.len() as u8
    }
    /// Still in it: a match to come, or a group (or the thirds) not settled yet.
    fn dabei(&self, nat: u16, platz3: impl Fn(usize) -> bool) -> bool {
        if self.spiele.iter().any(|x| x.hg < 0 && (x.h == nat || x.a == nat)) { return true; }
        let Some(g) = self.gruppen.iter().position(|g| g.contains(&nat)) else { return false };
        !self.gruppe_fertig(g) || !(0..self.gruppen.len()).all(|g| self.gruppe_fertig(g)) && self.spiele.iter().any(|x| dritter(&x.von.0) || dritter(&x.von.1)) && platz3(g)
    }
}

/// What a match gave.
pub struct NatErgebnis { pub hg: u16, pub ag: u16, pub vl: bool, pub elf: Option<(u8, u8)>, pub tore: Vec<(usize, u8)>, pub gelb: Vec<usize>, pub rot: Vec<usize>, pub verletzt: Vec<(usize, u16)> }

impl World {
    /// The eleven (a keeper, then the best in a 4-3-3, gaps filled by anyone) and three substitutes of a nation's squad.
    pub fn nat_elf(&self, nat: u16, fehlt: &dyn Fn(usize) -> bool) -> Vec<usize> {
        let Some(t) = self.nationalteams.iter().find(|t| t.nat == nat) else { return vec![] };
        let mut k: Vec<usize> = t.kader.iter().copied().filter(|&p| self.players[p].inj == 0 && !fehlt(p)).collect();
        k.sort_by(|a, b| self.players[*b].ovr.total_cmp(&self.players[*a].ovr));
        let mut elf: Vec<usize> = vec![];
        for (teil, z) in [(0usize, 1usize), (1, 4), (2, 3), (3, 3)] { elf.extend(k.iter().copied().filter(|&p| part_of(&self.players[p].pos) == teil).take(z)); }
        for z in [11, 14] { for &p in &k { if elf.len() >= z { break; } if !elf.contains(&p) && part_of(&self.players[p].pos) != 0 { elf.push(p); } } }
        elf
    }
    /// One match of two nations: goals with their scorers, cards, injuries, caps, tired legs and the ranking (weight `wichtig`).
    /// `ko`: it must be decided, with the lead of the home side from the first leg; `vl`: extra time before the penalties.
    pub fn nat_spiel(&mut self, h: u16, a: u16, neutral: bool, ko: Option<i16>, vl: bool, wichtig: f32, fehlt: &dyn Fn(usize) -> bool) -> NatErgebnis {
        let teams = [self.nat_elf(h, fehlt), self.nat_elf(a, fehlt)];
        let staerke = |w: &World, n: u16, t: &Vec<usize>| if t.len() >= 11 { t[..11].iter().map(|&p| w.players[p].ovr).sum::<f32>() / 11.0 } else { w.nat_staerke(n) };
        let (sh, sa) = (staerke(self, h, &teams[0]), staerke(self, a, &teams[1]));
        let (mut lh, mut la) = World::rates(sh, sa, 0, 0);
        if neutral { let m = (HOME_GOALS + AWAY_GOALS) / 2.0; lh *= m / HOME_GOALS; la *= m / AWAY_GOALS; }
        let (lh, la) = (World::torerwartung(lh * 0.9), World::torerwartung(la * 0.9));
        let mut e = NatErgebnis { hg: self.rng.poisson(lh).min(7) as u16, ag: self.rng.poisson(la).min(7) as u16, vl: false, elf: None, tore: vec![], gelb: vec![], rot: vec![], verletzt: vec![] };
        let regulaer = (e.hg, e.ag);
        if let Some(vor) = ko {
            let offen = |e: &NatErgebnis| e.hg as i16 + vor == e.ag as i16;
            if vl && offen(&e) { e.vl = true; e.hg += self.rng.poisson(lh / 3.0).min(3) as u16; e.ag += self.rng.poisson(la / 3.0).min(3) as u16; }
            if offen(&e) {
                let sieg = self.rng.chance((0.5 + (sh - sa) * 0.01).clamp(0.3, 0.7));
                let (x, y) = [(5u8, 4u8), (4, 3), (4, 2), (5, 3), (3, 2), (3, 1)][(self.rng.next() % 6) as usize];
                e.elf = Some(if sieg { (x, y) } else { (y, x) });
            }
        }
        let (ph, pa) = (self.fifa_punkte(h), self.fifa_punkte(a));
        let erw = 1.0 / (10f32.powf(-(ph - pa) / 600.0) + 1.0);
        let w = match e.hg.cmp(&e.ag) { std::cmp::Ordering::Greater => 1.0, std::cmp::Ordering::Equal => 0.5, _ => 0.0 };
        self.nat_punkte.insert(h, ph + wichtig * (w - erw));
        self.nat_punkte.insert(a, pa + wichtig * (erw - w));
        for (i, (nat, tore, gegen, bis90)) in [(h, e.hg, e.ag, regulaer.0), (a, e.ag, e.hg, regulaer.1)].into_iter().enumerate() {
            let Some(t) = self.nationalteams.iter_mut().find(|t| t.nat == nat) else { continue };
            t.spiele += 1;
            if tore > gegen { t.siege += 1; } else if tore == gegen { t.remis += 1; }
            let spieler = &teams[i];
            for &p in spieler {
                let pl = &mut self.players[p];
                pl.profil.laenderspiele += 1; pl.profil.beine += 1.0;
                pl.fit = (pl.fit - n("fitness_je_spiel")).max(20.0);
                if pl.profil.laenderspiele <= 10 { pl.value *= 1.0 + n("wert_je_spiel") as f64; }
            }
            let teil = |w: &World, g: [f32; 4]| -> Vec<f32> { spieler.iter().map(|&p| g[part_of(&w.players[p].pos).min(3)]).collect() };
            let gew = teil(self, [0.0, 0.4, 1.2, 3.0]);
            for k in 0..tore {
                if gew.iter().sum::<f32>() <= 0.0 { break; }
                let p = spieler[self.rng.weighted(&gew)];
                self.players[p].profil.nat_tore += 1;
                e.tore.push((p, if k < bis90 { self.rng.int(1, 90) } else { self.rng.int(91, 120) } as u8));
            }
            let karten = teil(self, [0.3, 1.2, 1.0, 0.7]);
            if !spieler.is_empty() {
                for _ in 0..self.rng.poisson(YELLOW_PER_TEAM) { let p = spieler[self.rng.weighted(&karten)]; if e.gelb.contains(&p) { if !e.rot.contains(&p) { e.rot.push(p); } } else { e.gelb.push(p); } }
                if self.rng.chance(RED_PER_TEAM) { let p = spieler[self.rng.weighted(&karten)]; if !e.rot.contains(&p) { e.rot.push(p); } }
            }
            for &p in spieler {
                if !self.rng.chance(n("verletzung_je_spiel") * self.verletzung_faktor(crate::id("spiel"))) { continue; }
                let days = [7u16, 14, 28][(self.rng.next() % 3) as usize];
                let (saison, day) = (self.season, self.day);
                let pl = &mut self.players[p];
                pl.inj = pl.inj.max(days);
                pl.inj_name = injury_names(days)[0].to_string();
                pl.profil.verletzungen.push((saison, day, pl.inj_name.clone(), days));
                e.verletzt.push((p, days));
            }
        }
        e.tore.sort_by_key(|x| x.1);
        e
    }
    /// Every day: squads are named, today's matches of the tournaments played, the bracket filled, losers sent home.
    pub fn nat_turniere_tag(&mut self) -> Vec<NatMeldung> {
        let heute = crate::game::abs_day(self.season, self.day);
        self.nat_weg.retain(|_, x| x.1 >= heute);
        let mut out = vec![];
        self.nat_spieltag(&mut out);
        let (jahr, _, _) = crate::date::ymd(self.season, self.day);
        for r in endrunden() { for j in [jahr, jahr + 1] {
            let Some(b) = r.beginn(j) else { continue };
            if heute + n("turnier_nominierung") as u32 >= b && heute <= b + r.dauer() && !self.nat_turniere.iter().any(|t| t.kz == r.kz && t.jahr >= j) && !self.turniere.iter().any(|t| t.name == r.name && t.jahr == j) {
                if let Some(t) = self.nat_turnier_anlegen(r, j, b) { self.nat_turniere.retain(|x| x.kz != r.kz); self.nat_turniere.push(t); out.push(NatMeldung::Kader(self.nat_turniere.len() - 1)); }
            }
        } }
        for i in 0..self.nat_turniere.len() {
            if self.nat_turniere[i].fertig { continue; }
            let Some(r) = endrunden().iter().find(|r| r.kz == self.nat_turniere[i].kz) else { continue };
            // matches of days gone by (a career that starts during the tournament) are played now, in their order
            while let Some(s) = (0..self.nat_turniere[i].spiele.len()).filter(|&s| { let x = &self.nat_turniere[i].spiele[s]; x.hg < 0 && x.tag <= heute && x.h > 0 && x.a > 0 }).min_by_key(|&s| self.nat_turniere[i].spiele[s].tag) {
                self.nat_turnierspiel(i, s, r, &mut out);
                let neu = self.nat_baum(&self.nat_turniere[i], r.tafel.as_ref());
                for (x, (h, a)) in self.nat_turniere[i].spiele.iter_mut().zip(neu) { (x.h, x.a) = (h, a); }
                self.nat_heimkehr(i, r, heute, &mut out);
            }
        }
        out
    }
    fn nat_turnier_anlegen(&mut self, r: &Endrunde, jahr: i32, beginn: u32) -> Option<NatTurnier> {
        let gruppen = match self.turnier_lose.iter().position(|x| x.0 == r.name && x.1 == jahr) {
            Some(i) => self.turnier_lose.remove(i).2,
            None => self.turnier_losen(&r.kz, jahr)?,
        };
        let nats: Vec<u16> = gruppen.iter().flatten().copied().collect();
        self.nominieren(&mut vec![], false, Some((&nats, r.kader)));
        let kader: Vec<(u16, Vec<usize>)> = self.nationalteams.iter().filter(|t| nats.contains(&t.nat)).map(|t| (t.nat, t.kader.clone())).collect();
        let (von, bis) = (beginn - n("turnier_anreise") as u32, beginn + r.dauer());
        for &p in kader.iter().flat_map(|k| &k.1) { self.nat_weg.insert(p, (von, bis, false)); }
        Some(NatTurnier { kz: r.kz.clone(), name: r.name.clone(), jahr, spiele: r.spielplan(&gruppen, beginn), gruppen, kader, ..Default::default() })
    }
    fn nat_turnierspiel(&mut self, i: usize, s: usize, r: &Endrunde, out: &mut Vec<NatMeldung>) {
        let x = self.nat_turniere[i].spiele[s].clone();
        let gast = self.gastgeber(&r.kz, self.nat_turniere[i].jahr);
        let heim = gast.contains(&x.h) != gast.contains(&x.a);
        // a host plays at home, whoever is named first
        let dreh = heim && gast.contains(&x.a);
        let (h, a) = if dreh { (x.a, x.h) } else { (x.h, x.a) };
        let gesperrt: HashSet<usize> = self.nat_turniere[i].karten.iter().filter(|k| k.1.1 > 0).map(|k| *k.0).collect();
        let finale = r.ko.len() as u8 == x.runde;
        let mut e = self.nat_spiel(h, a, !heim, (x.runde > 0).then_some(0), r.vl || finale, n("elo_turnier"), &|p| gesperrt.contains(&p));
        if dreh { (e.hg, e.ag) = (e.ag, e.hg); e.elf = e.elf.map(|(a, b)| (b, a)); }
        let t = &mut self.nat_turniere[i];
        // the ban is served, the second yellow card and a red one cost the next match; old ones are wiped after a round
        for (_, k) in t.kader.iter().filter(|k| k.0 == x.h || k.0 == x.a) { for p in k { if let Some(c) = t.karten.get_mut(p) { c.1 = c.1.saturating_sub(1); } } }
        for &p in e.gelb.iter().filter(|p| !e.rot.contains(p)) { let c = t.karten.entry(p).or_default(); c.0 += 1; if c.0 >= 2 { *c = (0, 1); } }
        for &p in &e.rot { t.karten.entry(p).or_default().1 = 1; }
        let letztes = x.runde > 0 || !t.spiele.iter().enumerate().any(|(j, y)| j != s && y.runde == 0 && y.hg < 0 && [y.h, y.a].iter().any(|n| *n == x.h || *n == x.a));
        if letztes && r.gelb.contains(&x.runde) { for (_, k) in t.kader.iter().filter(|k| k.0 == x.h || k.0 == x.a) { for p in k { if let Some(c) = t.karten.get_mut(p) { c.0 = 0; } } } }
        let sp = &mut t.spiele[s];
        (sp.hg, sp.ag, sp.vl, sp.elf, sp.tore) = (e.hg as i16, e.ag as i16, e.vl, e.elf, e.tore);
        out.extend(e.verletzt.into_iter().map(|(p, d)| NatMeldung::Verletzt(p, d)));
    }
    /// A group's table of a tournament.
    pub fn nat_gruppe(&self, t: &NatTurnier, g: usize) -> Vec<NatZeile> {
        let direkt = match crate::natquali::stufen().iter().find(|s| s.id == t.stufe) { Some(s) => !s.tordifferenz, None => endrunden().iter().find(|r| r.kz == t.kz).map_or(true, |r| r.direkt) };
        nat_tabelle(&t.gruppen[g], &t.gruppenspiele(g), direkt, &|n| self.fifa_punkte(n))
    }
    /// The thirds, best first, with their group: points, goal difference, goals, ranking.
    pub fn nat_dritte(&self, t: &NatTurnier) -> Vec<(usize, NatZeile)> {
        let mut v: Vec<(usize, NatZeile)> = (0..t.gruppen.len()).filter_map(|g| Some((g, *self.nat_gruppe(t, g).get(2)?))).collect();
        v.sort_by(|(_, a), (_, b)| (b.pkt, b.t - b.g, b.t).cmp(&(a.pkt, a.t - a.g, a.t)).then(self.fifa_punkte(b.nat).total_cmp(&self.fifa_punkte(a.nat))));
        v
    }
    /// All nations in the order of the finish: the winner, the finalist, then by the round they went out in and their points,
    /// goal difference and goals in the groups.
    pub fn nat_endstand(&self, t: &NatTurnier) -> Vec<u16> {
        let mut v: Vec<(u8, NatZeile)> = (0..t.gruppen.len()).flat_map(|g| self.nat_gruppe(t, g)).map(|z| (if z.nat == t.sieger { 0 } else { match t.endstation(z.nat) { 0 => u8::MAX, k => k } }, z)).collect();
        v.sort_by_key(|(k, z)| (*k, std::cmp::Reverse((z.pkt, z.t - z.g, z.t))));
        v.into_iter().map(|x| x.1.nat).collect()
    }
    /// Fills the open places of the bracket as far as the results allow.
    pub fn nat_baum(&self, t: &NatTurnier, tafel: Option<&HashMap<String, String>>) -> Vec<(u16, u16)> {
        if !t.spiele.iter().any(|x| x.runde > 0 && (x.h == 0 || x.a == 0)) { return t.spiele.iter().map(|x| (x.h, x.a)).collect(); }
        let fertig: Vec<bool> = (0..t.gruppen.len()).map(|g| t.gruppe_fertig(g)).collect();
        let tab: Vec<Vec<NatZeile>> = (0..t.gruppen.len()).map(|g| if fertig[g] { self.nat_gruppe(t, g) } else { vec![] }).collect();
        let plaetze: Vec<String> = t.spiele.iter().flat_map(|x| [&x.von.0, &x.von.1]).filter(|v| dritter(v)).map(|v| v[1..].to_string()).collect();
        let dritte: HashMap<String, u16> = if plaetze.is_empty() || fertig.contains(&false) { Default::default() } else {
            let mut g: Vec<usize> = self.nat_dritte(t).into_iter().take(plaetze.len()).map(|x| x.0).collect();
            g.sort();
            let buchstaben: String = g.iter().map(|&g| (b'A' + g as u8) as char).collect(); // roh
            plaetze.iter().cloned().zip(dritte_verteilen(&plaetze, &buchstaben, tafel)).map(|(p, c)| (p, tab[(c as u8 - b'A') as usize][2].nat)).collect() // roh
        };
        let wer = |v: &str| -> u16 {
            let Some(art) = v.chars().next() else { return 0 };
            match art {
                'W' | 'L' => v[1..].parse().ok().and_then(|nr| t.entschieden(nr)).map_or(0, |e| if art == 'W' { e.0 } else { e.1 }),
                '3' if dritter(v) => dritte.get(&v[1..]).copied().unwrap_or(0),
                _ => { let platz = art as usize - '1' as usize; v.chars().nth(1).and_then(|c| tab.get(c as usize - 'A' as usize)).and_then(|t| t.get(platz)).map_or(0, |z| z.nat) }
            }
        };
        t.spiele.iter().map(|x| if x.runde == 0 { (x.h, x.a) } else { (if x.h > 0 { x.h } else { wer(&x.von.0) }, if x.a > 0 { x.a } else { wer(&x.von.1) }) }).collect()
    }
    /// Nations without another match go home: holiday after a summer tournament, back at the club at once in winter.
    fn nat_heimkehr(&mut self, i: usize, r: &Endrunde, heute: u32, out: &mut Vec<NatMeldung>) {
        let t = &self.nat_turniere[i];
        let dritter = |g: usize| self.nat_gruppe(t, g).get(2).map_or(0, |z| z.nat);
        let raus: Vec<u16> = t.gruppen.iter().flatten().copied().filter(|n| !t.raus.contains(n) && !t.dabei(*n, |g| dritter(g) == *n)).collect();
        let ende = t.spiele.iter().filter(|x| x.runde > 0).all(|x| x.hg >= 0);
        let sieger = t.spiele.iter().filter(|x| x.runde > 0).max_by_key(|x| (x.runde, x.nr)).filter(|_| ende).and_then(|x| t.entschieden(x.nr));
        let schub = crate::regeln::wert("nationaltrainer", "pes_m.turnier_schub").as_array().cloned().unwrap_or_default();
        for nat in raus {
            let t = &mut self.nat_turniere[i];
            t.raus.push(nat);
            let runde = t.endstation(nat);
            let gewonnen = sieger.is_some_and(|s| s.0 == nat);
            // the tournament boost (Teil 5.5): market value by how far the nation got, everyone becomes known
            let stufe = if gewonnen { 5 } else { match runde { 0 => 0, 1 => 4, 2 => 3, 4 => 2, _ => 1 } };
            let f = schub.get(stufe).and_then(|x| x.as_f64()).unwrap_or(1.0);
            let winter = (crate::date::KARRIERE_START..LEAGUE_END).contains(&(heute % crate::date::SEASON_DAYS));
            let frei = heute + if winter { 1 } else { crate::regeln::f("nationalwettbewerbe", "abstellung.urlaub_nach_turnier_tage") as u32 };
            for p in t.kader.iter().filter(|k| k.0 == nat).flat_map(|k| k.1.clone()).collect::<Vec<_>>() {
                let pl = &mut self.players[p];
                pl.value *= f;
                pl.know = pl.know.max(n("wissen_nach_turnier") / 100.0);
                self.nat_weg.insert(p, (heute, frei, !winter));
            }
            if !gewonnen { out.push(NatMeldung::Raus(i, nat, runde)); }
        }
        if let Some((s, z)) = sieger {
            let t = &mut self.nat_turniere[i];
            (t.sieger, t.zweiter, t.fertig) = (s, z, true);
            self.turniere.push(Turnier { name: t.name.clone(), jahr: t.jahr, sieger: s, zweiter: z });
            out.push(NatMeldung::Sieger(i));
        }
    }
}

/// The key of a competition by its name in the rules.
pub fn kz_von(name: &str) -> &'static str { crate::regeln::wert("nationalwettbewerbe", crate::id("wettbewerb")).as_array().and_then(|a| a.iter().find(|w| w["name"].as_str() == Some(name))?[crate::id("kuerzel")].as_str()).unwrap_or("") }
/// The name of a competition of the national teams in the interface language (`name` in the rules is the key in saves).
pub fn wb_name(kz: &str, name: &str) -> String {
    let k = format!("ui.nt.wb.{kz}");
    let t = crate::inhalt::t(&k);
    if t == k || t.is_empty() { name.to_string() } else { t.to_string() }
}

impl crate::game::Career {
    /// What the tournaments mean for the own club: who goes, who gets injured, who comes back and when; the winner in the news.
    pub fn nat_folgen(&mut self, m: Vec<NatMeldung>) {
        let own = self.own as i32;
        let meine = |c: &Self, t: &NatTurnier, nat: Option<u16>| -> Vec<(usize, u16)> { t.kader.iter().filter(|k| nat.map_or(true, |n| n == k.0)).flat_map(|k| k.1.iter().map(move |&p| (p, k.0))).filter(|x| c.world.players[x.0].team == own).collect() };
        let von = crate::inhalt::t("ui.nt.absender");
        let mut heim: Vec<(usize, Vec<String>)> = vec![];
        for x in m { match x {
            NatMeldung::Kader(i) => {
                let t = self.world.nat_turniere[i].clone();
                let dabei = meine(self, &t, None);
                for (p, nat) in &dabei {
                    let erst = self.world.players[*p].profil.laenderspiele == 0;
                    let (n, land) = (self.world.players[*p].name.clone(), crate::nationen::name_anzeige(&self.world, *nat));
                    let pl = &mut self.world.players[*p];
                    pl.morale = (pl.morale + if erst { 5.0 } else { 3.0 }).min(95.0);
                    if erst { self.news_sammeln("n_nominiert", self.own, Some(*p), &n, &[], &crate::tf!("ui.nt.erst_titel", n.clone(), land.clone()), &crate::tf!("ui.nt.erst_text", n, land)); }
                }
                let Some(ab) = dabei.iter().filter_map(|x| self.world.nat_weg.get(&x.0)).map(|w| w.0).min() else { continue };
                let namen: Vec<String> = dabei.iter().map(|(p, n)| format!("{} ({})", self.world.players[*p].name, crate::nationen::name_anzeige(&self.world, *n))).collect();
                let tag = crate::date::short(ab / crate::date::SEASON_DAYS, ab % crate::date::SEASON_DAYS);
                self.msg(1, von, &crate::tf!("ui.nt.turnier.kader_titel", wb_name(&t.kz, &t.name), t.jahr), &crate::tf!("ui.nt.turnier.kader_text", namen.join(", "), tag), crate::game::Action::None);
            }
            NatMeldung::Verletzt(p, tage) => {
                if self.world.players[p].team != own { continue; }
                let (n, land) = (self.world.players[p].name.clone(), crate::nationen::name_anzeige(&self.world, self.world.players[p].nat));
                self.msg(1, von, &crate::tf!("ui.nt.turnier.verletzt_titel", n.clone()), &crate::tf!("ui.nt.turnier.verletzt_text", n, land, tage), crate::game::Action::None);
            }
            NatMeldung::Fenster(v) => {
                let z: Vec<String> = v.into_iter().filter(|x| self.world.players[x.0].team == own).map(|(p, tore, tage)| {
                    let mut z = format!("{} ({}):", self.world.players[p].name, crate::nationen::name_anzeige(&self.world, self.world.players[p].nat));
                    if tore > 0 { z = format!("{z} {}", crate::tf!("ui.nt.zeile.tore", tore)); }
                    if tage > 0 { z = format!("{z} {}", crate::tf!("ui.nt.zeile.verletzt", tage)); }
                    z
                }).collect();
                if !z.is_empty() { self.msg(1, von, crate::inhalt::t("ui.nt.fenster_ende"), &z.join(crate::id("\n")), crate::game::Action::None); }
            }
            NatMeldung::Titel(name, jahr, nat) => {
                let (land, name) = (crate::nationen::name_anzeige(&self.world, nat), format!("{} {jahr}", wb_name(kz_von(&name), &name)));
                self.news(&crate::tf!("ui.nt.turnier.sieger_titel", land.clone(), name.clone()), &crate::tf!("ui.nt.turnier.sieger_text", land, name));
            }
            NatMeldung::Raus(i, nat, runde) => { let z = self.nat_zeilen(i, nat, match runde { 1 => 4, 2 => 3, 4 => 2, 8 => 16, 16 => 32, 0 => 0, _ => 1 }, &meine(self, &self.world.nat_turniere[i], Some(nat))); if !z.is_empty() { match heim.iter_mut().find(|h| h.0 == i) { Some(h) => h.1.extend(z), None => heim.push((i, z)) } } }
            NatMeldung::Sieger(i) => {
                let t = self.world.nat_turniere[i].clone();
                let (land, name) = (crate::nationen::name_anzeige(&self.world, t.sieger), format!("{} {}", wb_name(&t.kz, &t.name), t.jahr));
                self.news(&crate::tf!("ui.nt.turnier.sieger_titel", land.clone(), name.clone()), &crate::tf!("ui.nt.turnier.sieger_text", land, name));
                let z = self.nat_zeilen(i, t.sieger, 5, &meine(self, &t, Some(t.sieger)));
                if !z.is_empty() { match heim.iter_mut().find(|h| h.0 == i) { Some(h) => h.1.extend(z), None => heim.push((i, z)) } }
            }
        } }
        for (i, z) in heim {
            let t = &self.world.nat_turniere[i];
            let titel = crate::tf!("ui.nt.turnier.titel", format!("{} {}", wb_name(&t.kz, &t.name), t.jahr));
            self.msg(1, von, &titel, &z.join(crate::id("\n")), crate::game::Action::None);
        }
    }
    /// A line per own player of a nation that is done: how far it came, his goals, the day he is back; it shows in his morale.
    fn nat_zeilen(&mut self, i: usize, nat: u16, stufe: u8, spieler: &[(usize, u16)]) -> Vec<String> {
        let land = crate::nationen::name_anzeige(&self.world, nat);
        spieler.iter().map(|&(p, _)| {
            let tore = self.world.nat_turniere[i].spiele.iter().flat_map(|x| &x.tore).filter(|x| x.0 == p).count();
            let m = &mut self.world.players[p].morale;
            *m = (*m + match stufe { 4 | 5 => 6.0, 2 | 3 => 2.0, _ => -2.0 }).clamp(5.0, 95.0);
            let ab = self.world.nat_weg.get(&p).map_or(0, |w| w.1 + 1);
            let zeile = crate::tf!("ui.nt.turnier.zeile", self.world.players[p].name.clone(), land.clone(), crate::inhalt::t(&format!("ui.nt.stufe.{stufe}")), tore);
            format!("{zeile} {}", crate::tf!("ui.nt.turnier.zurueck", crate::date::short(ab / crate::date::SEASON_DAYS, ab % crate::date::SEASON_DAYS)))
        }).collect()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    /// The brackets of the rules hold together: every group place and every winner is used once, in a later match, and
    /// everyone plays each of his group (in a group of eight one of each band).
    #[test]
    fn turnierbaeume_stimmen() {
        assert_eq!(endrunden().iter().map(|r| r.kz.as_str()).collect::<Vec<_>>(), ["wm", "em", "copa_america", "afrika_cup", "asien_cup", "gold_cup", "ofc_nations_cup"]);
        for r in endrunden() {
            let teams = r.gruppen * if r.kz == "gold_cup" { 8 } else { 4 };
            let gruppen: Vec<Vec<u16>> = (0..teams as u16).map(|i| i + 1).collect::<Vec<_>>().chunks(teams / r.gruppen).map(|x| x.to_vec()).collect();
            let sp = r.spielplan(&gruppen, 1000);
            assert_eq!(r.gruppentage.len(), if teams / r.gruppen == 8 { 4 } else { 3 }, "{}", r.kz);
            assert!(r.gruppentage.iter().all(|t| t.len() == r.gruppen), "{}: a day per group", r.kz);
            let per = |n: u16| sp.iter().filter(|x| x.runde == 0 && (x.h == n || x.a == n)).map(|x| if x.h == n { x.a } else { x.h }).collect::<HashSet<_>>();
            for g in &gruppen { for &n in g {
                let gegner = per(n);
                if g.len() == 4 { assert_eq!(gegner.len(), 3); } else { assert_eq!(gegner.iter().map(|x| (x - g[0]) / 2).collect::<HashSet<_>>().len(), 4, "{n}: {gegner:?}"); }
                let mut tage: Vec<u32> = sp.iter().filter(|x| x.h == n || x.a == n).map(|x| x.tag).collect();
                tage.sort();
                assert!(tage.windows(2).all(|t| t[1] - t[0] >= 3), "{} {n}: {tage:?}", r.kz);
            } }
            let quellen: Vec<&String> = sp.iter().filter(|x| x.runde > 0).flat_map(|x| [&x.von.0, &x.von.1]).collect();
            assert_eq!(quellen.iter().collect::<HashSet<_>>().len(), quellen.len(), "{}: each place once", r.kz);
            let erste = quellen.iter().filter(|q| !q.starts_with(['W', 'L'])).count();
            assert!(erste.is_power_of_two() && erste == 2 * r.ko[0].len(), "{}", r.kz);
            for x in sp.iter().filter(|x| x.runde > 0) { for q in [&x.von.0, &x.von.1] {
                if let Some(nr) = q.strip_prefix(['W', 'L']) { let v = sp.iter().find(|y| y.nr.to_string() == nr).unwrap(); assert!(v.runde < x.runde && v.tag + 3 <= x.tag, "{} {}", r.kz, x.nr); }
            } }
        }
    }
    /// Every set of thirds finds its matches: the official tables only send a third where the bracket allows it, and the
    /// World Cup's 495 sets all have a way.
    #[test]
    fn beste_dritte_passen() {
        for r in endrunden() {
            let plaetze: Vec<String> = r.ko.iter().flatten().flat_map(|x| [&x.1, &x.2]).filter(|v| dritter(v)).map(|v| v[1..].to_string()).collect();
            if plaetze.is_empty() { continue; }
            let mut n = 0;
            for maske in 0u32..1 << r.gruppen {
                if maske.count_ones() as usize != plaetze.len() { continue; }
                let g: String = (0..r.gruppen).filter(|i| maske >> i & 1 == 1).map(|i| (b'A' + i as u8) as char).collect();
                if r.kz != "wm" { assert!(r.tafel.as_ref().unwrap().contains_key(&g), "{} {g}", r.kz); }
                let v = dritte_verteilen(&plaetze, &g, r.tafel.as_ref());
                assert!(v.len() == plaetze.len() && v.iter().zip(&plaetze).all(|(c, p)| p.contains(*c)), "{} {g}: {v:?} {plaetze:?}", r.kz);
                assert_eq!(v.iter().collect::<HashSet<_>>().len(), v.len());
                n += 1;
            }
            assert_eq!(n, if r.kz == "wm" { 495 } else { 15 }, "{}", r.kz);
        }
    }
    #[test]
    fn tabelle_direkter_vergleich() {
        let sp = |h, a, hg, ag| NatSpiel { h, a, hg, ag, ..Default::default() };
        // 1 beat 2; 2 has the better goal difference
        let v = [sp(1, 2, 1, 0), sp(3, 4, 0, 0), sp(1, 3, 0, 1), sp(2, 4, 5, 0), sp(1, 4, 1, 0), sp(2, 3, 1, 0)];
        let v: Vec<&NatSpiel> = v.iter().collect();
        let t = |d| nat_tabelle(&[1, 2, 3, 4], &v, d, &|_| 0.0).iter().map(|z| z.nat).collect::<Vec<_>>();
        assert_eq!((t(true), t(false)), (vec![1, 2, 3, 4], vec![2, 1, 3, 4]));
    }
    /// A world whose players are spread over nations of all confederations (the test world has no nationalities).
    pub fn laenderwelt(seed: u64) -> World {
        let mut w = crate::world::testwelt(seed);
        let nats: Vec<u16> = [&[144u16, 145, 146, 147, 148, 149, 150, 151, 152, 153][..], &[110, 112, 120, 121, 122, 124, 128, 133, 135, 140], &[166, 164, 168, 169], &[11, 12, 13, 14, 16, 30, 31, 37, 162, 240], &[44, 50, 56, 58, 64, 76, 80, 83, 87, 92, 55, 73]].concat().into_iter().chain((190..=241).filter(|n| *n != 233 && *n != 240)).collect();
        for (i, p) in w.players.iter_mut().enumerate() { p.nat = nats[i % nats.len()]; }
        crate::game::Career::new(w, 3, "Test").world
    }
    /// Four seasons (2026/27 to 2029/30): every tournament is drawn, played on its days and won; nobody plays twice within
    /// two days, squads leave and come back, and the next season starts with nobody missing for longer than his holiday.
    #[test]
    fn endrunden_bis_zur_wm_2030() {
        let mut w = laenderwelt(4);
        w.verletzungen = 0;
        let mut fertig: Vec<NatTurnier> = vec![];
        let mut gezogen = vec![];
        // the World Cup's final is on 21 July, in the season after
        for s in 0..5u32 { for d in 0..if s < 4 { crate::date::SEASON_DAYS } else { 31 } {
            (w.season, w.day) = (s, d);
            for p in w.players.iter_mut() { p.inj = p.inj.saturating_sub(1); }
            w.laenderspielfenster(d);
            for x in w.turnier_auslosungen_tag() { gezogen.push((x.0, x.1, x.2)); }
            for m in w.nat_turniere_tag() { match m {
                NatMeldung::Kader(i) => { let t = &w.nat_turniere[i]; assert!(gezogen.iter().any(|g| g.0 == t.name && g.1 == t.jahr && g.2 == t.gruppen), "{} {} as drawn", t.name, t.jahr); let p = t.kader[0].1[0]; assert!(w.verfuegbar(p) || w.players[p].inj > 0, "not away yet"); }
                NatMeldung::Sieger(i) => fertig.push(w.nat_turniere[i].clone()),
                _ => {}
            } }
            let heute = crate::game::abs_day(s, d);
            for t in w.nat_turniere.iter().filter(|t| !t.fertig) { for (n, k) in &t.kader { if !t.raus.contains(n) && t.spiele[0].tag <= heute { assert!(k.iter().all(|p| w.abgestellt_bis(*p).is_some()), "{} away", t.name); } } }
            if d == 51 { assert!(w.nat_weg.is_empty(), "season {s}: all back"); }
        } }
        let namen: Vec<(String, i32, usize)> = fertig.iter().map(|t| (t.kz.clone(), t.jahr, t.spiele.len())).collect();
        println!("{namen:?}");
        for (kz, jahr, spiele) in [("afrika_cup", 2027, 31), ("asien_cup", 2027, 0), ("em", 2028, 51), ("copa_america", 2028, 32), ("ofc_nations_cup", 2028, 0), ("wm", 2030, 104)] {
            let t = fertig.iter().find(|t| t.kz == kz && t.jahr == jahr).unwrap_or_else(|| panic!("{kz} {jahr}: {namen:?}"));
            if spiele > 32 { assert_eq!(t.spiele.len(), spiele, "{kz}"); }
        }
        assert_eq!(fertig.iter().filter(|t| t.kz == "gold_cup").map(|t| t.jahr).collect::<Vec<_>>(), [2027, 2029]);
        for t in &fertig {
            assert!(t.sieger > 0 && t.zweiter > 0 && t.sieger != t.zweiter && t.spiele.iter().all(|x| x.hg >= 0 && x.h > 0 && x.a > 0), "{} {}", t.name, t.jahr);
            assert_eq!(t.raus.len(), t.gruppen.iter().flatten().count());
            assert!(t.spiele.iter().filter(|x| x.runde > 0).all(|x| x.hg != x.ag || x.elf.is_some()));
            assert!(t.spiele.iter().all(|x| x.tore.len() == (x.hg + x.ag) as usize), "scorers");
            for n in t.gruppen.iter().flatten() {
                let mut tage: Vec<u32> = t.spiele.iter().filter(|x| x.h == *n || x.a == *n).map(|x| x.tag).collect();
                tage.sort();
                assert!(tage.windows(2).all(|x| x[1] >= x[0] + 3), "{} {n}: {tage:?}", t.name);
            }
        }
        // the Copa's guests are the six best CONCACAF teams of the Gold Cup before (its own guest, even as winner, is not)
        let (gold, copa) = (fertig.iter().find(|t| t.kz == "gold_cup").unwrap(), fertig.iter().find(|t| t.kz == "copa_america").unwrap());
        let sechs: Vec<u16> = w.nat_endstand(gold).into_iter().filter(|n| verband(*n) == "CONCACAF").take(6).collect();
        assert!(sechs.len() == 6 && sechs.iter().all(|n| copa.gruppen.iter().flatten().any(|m| m == n)), "{sechs:?} {:?}", copa.gruppen);
        let wm = fertig.iter().find(|t| t.kz == "wm").unwrap();
        assert!(wm.gruppen.iter().all(|g| ["CONMEBOL", "CONCACAF", "CAF", "AFC"].iter().all(|v| g.iter().filter(|n| verband(**n) == *v).count() <= 1) && g.iter().filter(|n| verband(**n) == "UEFA").count() <= 3), "{:?}", wm.gruppen);
        assert_eq!(w.turniere.iter().filter(|t| !kz_von(&t.name).ends_with("nations_league")).count(), fertig.len());
    }
    /// A save from before (no tournament state, groups drawn the old way) plays its next tournament the new way.
    #[test]
    fn alter_spielstand_nationalteams() {
        let mut w = laenderwelt(5);
        (w.season, w.day) = (1, 231);
        let g = w.turnier_losen("em", 2028).unwrap();
        w.turnier_lose.push(("UEFA-Europameisterschaft".into(), 2028, g.clone())); // roh
        let mut v = serde_json::to_value(&w).unwrap();
        for k in ["nat_turniere", "nat_weg"] { v.as_object_mut().unwrap().remove(k); }
        let mut w: World = serde_json::from_value(v).unwrap();
        for d in 365 + 231..2 * 365 + 31 { (w.season, w.day) = (d / 365, d % 365); w.nat_turniere_tag(); } // the final is in July
        let t = w.nat_turniere.iter().find(|t| t.kz == "em").unwrap();
        assert!(t.fertig && t.gruppen == g);
        // a career that begins in the middle of a tournament plays what it missed
        let mut w = laenderwelt(6);
        (w.season, w.day) = (1, 361);
        w.nat_turniere_tag();
        let t = w.nat_turniere.iter().find(|t| t.kz == "em").unwrap();
        assert!(!t.fertig && t.spiele.iter().filter(|x| x.hg >= 0).count() > 35 && t.raus.len() >= 8);
    }
}
