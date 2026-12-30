//! National cups by daten/pokalregeln.toml (Fabian 24.11.: "the FA Cup really has every English club, the DFB-Pokal
//! goes down to the Regionalliga"): who enters which round (world tiers, else amateur clubs with real names from
//! daten/amateure.toml), qualifying rounds among amateurs played on the side, byes, home right for the lower club,
//! two-legged semi-finals, penalties without extra time, a group stage.
//! Amateur clubs exist only in the cups: World::amateure, indices from AMA on (World::club), no players, no market.
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// Amateur clubs sit behind every real club index.
pub const AMA: usize = 1 << 24;

#[derive(Deserialize, Default)]
struct Datei { #[serde(default)] pokal: Vec<Pokal> }
#[derive(Deserialize, Default, Clone)]
pub struct Pokal {
    pub land: String,
    pub name: String,
    #[serde(default)] pub art: String,
    /// "MM-DD": the midweek rounds end before this day (the League Cup's final is in March, not in May; ewankirky 22.12.:
    /// both English finals three days apart)
    #[serde(default)] pub runden_bis: String,
    #[serde(default)] pub heimrecht: String,
    /// clubs of the country's leagues that may not enter (Vaduz, the Canadian clubs of the MLS)
    #[serde(default)] pub ohne: Vec<String>,
    /// yellow cards (sperren.rs) and the bench, where the cup differs from the country's top league
    pub gelb: Option<crate::sperren::Gelb>,
    pub bank: Option<u8>,
    /// the country plays no national cup (Mexico since 2020)
    #[serde(default)] pub kein: bool,
    #[serde(default)] pub ablauf: Vec<RundeDef>,
}
#[derive(Deserialize, Serialize, Default, Clone)]
pub struct RundeDef {
    #[serde(default)] pub name: String,
    #[serde(default)] pub neu: Vec<String>,
    #[serde(default)] pub quali: bool,
    #[serde(default)] pub hin_rueck: bool,
    #[serde(default)] pub elfmeter: bool,
    #[serde(default)] pub tiefste: bool,
    /// two pots: the higher half of the field (tier, then strength) drawn against the lower half (DFB-Pokal round 1)
    #[serde(default)] pub toepfe: bool,
    /// two pots: the clubs of this tier and below against those above; when one is empty the rest meet (DFB-Pokal round 2)
    #[serde(default)] pub topf_ab: u8,
    #[serde(default)] pub gruppen: usize,
    #[serde(default)] pub spiele: usize,
    /// clubs of each group going through (0: two and the best third-placed clubs up to a power of two); with
    /// `weiter` and `beste` the best next-placed clubs fill the next round, later entries counted, to a power of two
    #[serde(default)] pub weiter: usize,
    #[serde(default)] pub beste: bool,
    /// a level group match goes to penalties for a bonus point
    #[serde(default)] pub bonus: bool,
    /// a fixed weekend of its own ("MM-DD", the Saturday of the real calendar; Discord 21.12.: the FA Cup third round
    /// fell on a Tuesday between two Champions League nights): the round is played on that Saturday or Sunday
    #[serde(default)] pub termin: String,
    /// tiers of the country whose league keeps that weekend free (the Premier League does not play on FA Cup weekends)
    #[serde(default)] pub ligafrei: Vec<u8>,
    /// home right of this round where it differs from the cup's (`heim_code`); a final with one is played at a finalist's
    #[serde(default)] pub heim: String,
    /// best against worst by number: the place in the group stage, else the strength; a winner takes over the better
    /// number of its tie, so the bracket is fixed (Greece, Croatia)
    #[serde(default)] pub setzliste: bool,
    /// clubs left in the cup after this round, those still to enter counted: the others have a bye (Greece)
    #[serde(default)] pub bleiben: usize,
    /// group stage: places going past the next round, only for the table (Greece 1 to 4)
    #[serde(default)] pub direkt: usize,
    /// a round with ties of its own instead of the clubs still in (Russia's two paths): two entries a tie, the first at
    /// home (second leg), "K:sN"/"K:vN" winner/loser of tie N in round K, "K:1D" first of group D; "neu" the new ones
    #[serde(default)] pub feld: Vec<String>,
}
/// Lauf::heim and RundeDef::heim: 0 as drawn, 1 the lower club, 2 the stronger one, 3 neutral ground, 4 the better number of
/// `setzliste`, 5 the worse one, 6 the lower club, over two legs in the first, 7 a club below the second tier against one
/// of the first two, 8 a club two tiers lower or more
fn heim_code(s: &str) -> u8 { match s { "unterklassig" => 1, "gesetzt" => 2, "neutral" => 3, "besser" => 4, "schlechter" => 5, "unterklassig_hin" => 6, "amateur" => 7, "zwei_tiefer" => 8, _ => 0 } } // roh
/// The tier under which amateure.toml lists the U21 teams of the EFL Trophy: one a group, away in all its matches.
const U21: u8 = 21;
const FEHLT: usize = usize::MAX;
/// The rules of a national or league cup.
pub fn regel_von(c: &crate::cups::Cup) -> Option<&'static Pokal> {
    let l = c.lauf.as_ref()?;
    if l.plan.is_some() || c.ist_supercup() { return None; }
    let art = if l.trophy { "trophy" } else if l.ligapokal { "ligapokal" } else { "" }; // roh
    pokale().iter().find(|p| p.land == c.country && p.art == art)
}

/// The plan of one cup this season (saved with the cup).
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Lauf {
    pub runden: Vec<RundeDef>,
    /// clubs entering per round
    pub zugang: Vec<Vec<usize>>,
    /// first day slot (Cup::days) per round
    pub slot: Vec<usize>,
    pub runde: usize,
    /// 0 draw, 1 the lower club at home, 2 the stronger club at home
    pub heim: u8,
    pub ligapokal: bool,
    /// a lower-league cup (EFL Trophy): no European place, no supercup, not "the" national cup
    #[serde(default)] pub trophy: bool,
    /// stages decided on penalties without extra time
    pub ohne_vl: Vec<u8>,
    pub gruppen: Vec<Vec<usize>>,
    /// clubs of a qualifying round waiting for its day
    pub wartend: Vec<usize>,
    /// played qualifying rounds: name, clubs
    pub quali: Vec<(String, usize)>,
    pub ko_nr: u8,
    /// club, number of the bracket (RundeDef::setzliste)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub nummern: Vec<(usize, usize)>,
    /// rounds with `feld`: per round its stage and ties, FEHLT where a club is missing
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub paare: Vec<(u8, Vec<(usize, usize)>)>,
    /// a continental competition by daten/kontinental.toml (kontinental.rs)
    #[serde(default, skip_serializing_if = "Option::is_none")] pub plan: Option<Box<crate::kontinental::Plan>>,
    /// a tournament over 30 June: its matches of the season before, with that season's days (Cup::spiele)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub vorher: Vec<crate::cups::CupFx>,
}

pub fn pokale() -> &'static [Pokal] {
    static D: std::sync::OnceLock<Vec<Pokal>> = std::sync::OnceLock::new();
    D.get_or_init(|| toml::from_str::<Datei>(include_str!("../daten/pokalregeln.toml")).unwrap_or_else(|e| panic!("daten/pokalregeln.toml: {e}")).pokal) // roh
}
#[derive(Deserialize)]
struct Amateure {
    /// other spellings of a listed club in the game's worlds ("Vicenza": "LR Vicenza")
    gleich: BTreeMap<String, Vec<String>>,
    #[serde(flatten)] land: BTreeMap<String, Vec<(String, u8)>>,
}
fn amateur_liste() -> &'static Amateure {
    static D: std::sync::OnceLock<Amateure> = std::sync::OnceLock::new();
    D.get_or_init(|| toml::from_str(include_str!("../daten/amateure.toml")).unwrap_or_else(|e| panic!("daten/amateure.toml: {e}"))) // roh
}
/// The Saturday (season day) nearest to a round's "MM-DD", None without a date.
pub fn wochenende(termin: &str) -> Option<u32> {
    let d = crate::ligaregeln::tag_lesen(termin)?;
    let sa = crate::date::samstag(d);
    Some(if sa >= crate::date::SEASON_DAYS { sa - 7 } else { sa })
}
/// The weekends a league of `land` and tier `stufe` keeps free for its national cups (their days, Saturday to Sunday).
pub fn pokal_wochenenden(land: &str, stufe: u8) -> Vec<(u32, u32)> {
    pokale().iter().filter(|p| p.land == land).flat_map(|p| p.ablauf.iter())
        .filter(|r| r.ligafrei.contains(&stufe)).filter_map(|r| wochenende(&r.termin)).map(|d| (d, d + 1)).collect()
}
/// The round of a plan for `n` clubs left: the last one for 2, the one before for 4, …
fn lauf_def(c: &crate::cups::Cup, n: usize) -> RundeDef {
    let l = c.lauf.as_ref().unwrap();
    let zurueck = n.trailing_zeros() as usize;
    l.runden.len().checked_sub(zurueck).and_then(|i| l.runden.get(i)).cloned().unwrap_or_default()
}
fn norm(s: &str) -> String { s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }

impl World {
    pub fn ist_amateur(&self, t: usize) -> bool { t >= AMA }
    /// A club of the world or an amateur club of the cups.
    pub fn club(&self, t: usize) -> &Club { if t >= AMA { &self.amateure[t - AMA].0 } else { &self.clubs[t] } }
    /// Tier of a club (amateurs: their real tier).
    pub fn pokal_stufe(&self, t: usize) -> u8 { if t >= AMA { self.amateure[t - AMA].1 } else { self.leagues[self.clubs[t].league].stufe.max(1) } }

    /// The amateur club of that name in a country's cup (a live start: the real cup's clubs the world lacks): the one
    /// already made, else a new one at its real tier (daten/amateure.toml) or one below the country's lowest league.
    pub fn amateur_holen(&mut self, land: &str, name: &str) -> Option<usize> {
        if let Some(i) = self.amateure.iter().position(|a| norm(&a.0.name) == norm(name)) { return Some(AMA + i); }
        let lt: Vec<usize> = self.leagues.iter().filter(|l| l.land == land && !l.beobachten).max_by_key(|l| l.stufe)?.teams.iter().copied().filter(|&t| self.erste_von(t).is_none()).collect();
        let &t0 = lt.first()?;
        let unten = self.leagues[self.clubs[t0].league].stufe.max(1);
        let level = lt.iter().map(|&t| self.clubs[t].level).sum::<f32>() / lt.len() as f32;
        let stat = lt.iter().map(|&t| self.clubs[t].static_str).sum::<f32>() / lt.len() as f32;
        let stufe = amateur_liste().land.get(land).and_then(|v| v.iter().find(|x| norm(&x.0) == norm(name))).map_or(unten + 1, |x| x.1.max(unten + 1));
        Some(self.amateur_neu(name, stufe, land, (self.clubs[t0].league, unten, level, stat)))
    }
    fn amateur_neu(&mut self, name: &str, stufe: u8, land: &str, basis: (usize, u8, f32, f32)) -> usize {
        let (liga, unten, level, stat) = basis;
        let mut c = self.clubs[self.leagues[liga].teams[0]].clone();
        let i = self.amateure.len();
        // shortcut: a U21 team is one tier below the fourth, whatever its club; the club's own youth when that matters
        let ab = (if stufe == U21 { 1 } else { stufe.saturating_sub(unten) }).max(1) as f32 * 3.5 + self.rng.gauss(1.5);
        c.id = u32::MAX - i as u32;
        c.name = name.to_string();
        c.short = name.split_whitespace().filter(|w| w.chars().next().map_or(false, |x| x.is_uppercase())).map(|w| w.chars().next().unwrap()).take(3).collect::<String>();
        if c.short.len() < 2 { c.short = name.chars().filter(|x| x.is_alphanumeric()).take(3).collect::<String>().to_uppercase(); }
        c.league = liga;
        c.level = (level - ab).max(20.0);
        c.static_str = (stat - ab).max(20.0);
        c.style = 0;
        c.squad = vec![];
        c.balance = 0.0;
        c.rep = 5.0;
        c.trainer = None;
        c.sportdirektor = None;
        c.heimat = None;
        c.c1 = 0x6b7280 + (i as u32 % 7) * 0x0a0a0a;
        let _ = land;
        self.amateure.push((c, stufe));
        AMA + i
    }

    /// A second team, also one farm.rs does not pair because the first team is spelled differently ("TSG Hoffenheim II"
    /// and "TSG 1899 Hoffenheim"): its place name ends another club of the country ("SSV Jeddeloh II" is a first team).
    fn zweite_im_pokal(&self, t: usize) -> bool {
        if self.erste_von(t).is_some() { return true; }
        let name = &self.clubs[t].name;
        let Some(ort) = self.zweite_namensteile().iter().find_map(|(vorn, z)| if *vorn { name.strip_prefix(z.as_str()) } else { name.strip_suffix(z.as_str()) }).and_then(|r| r.split_whitespace().last()) else { return false };
        let land = |c: usize| &self.leagues[self.clubs[c].league].land;
        (0..self.clubs.len()).any(|c| c != t && land(c) == land(t) && self.clubs[c].name.split_whitespace().last() == Some(ort))
    }

    /// Creates one national cup by its rules (or all first teams of the country without a plan); None below 8 clubs.
    pub fn pokal_anlegen(&mut self, land: &str, name: String, key: String, regel: Option<&Pokal>, euro: &HashSet<usize>, busy: &mut HashSet<(usize, u32)>) -> Option<usize> {
        // the cup's own random numbers (season and country), so hundreds of amateur clubs leave the world's draws alone
        let welt_rng = self.rng.clone();
        self.rng = Rng(welt_rng.0 ^ land.bytes().fold(self.season as u64 * 0x9E37_79B9, |h, b| h.rotate_left(5) ^ b as u64));
        let ci = self.pokal_anlegen_mit(land, name, key, regel, euro, busy);
        self.rng = welt_rng;
        ci
    }
    fn pokal_anlegen_mit(&mut self, land: &str, name: String, key: String, regel: Option<&Pokal>, euro: &HashSet<usize>, busy: &mut HashSet<(usize, u32)>) -> Option<usize> {
        // the country's first teams by tier
        let mut stufen: BTreeMap<u8, Vec<usize>> = BTreeMap::new();
        let ohne: Vec<String> = regel.iter().flat_map(|r| r.ohne.iter()).map(|n| crate::farm::kern(n)).collect();
        // a country that is watched only has no cup; else its watched tiers take part too (Kai 28.12.: without them the
        // first two divisions stood in round 1 of the Magyar Kupa)
        if !self.leagues.iter().any(|l| l.land == land && !l.beobachten) { return None; }
        for l in self.leagues.iter().filter(|l| l.land == land) { stufen.entry(l.stufe.max(1)).or_default().extend(l.teams.iter().copied().filter(|&t| !self.zweite_im_pokal(t) && !ohne.contains(&crate::farm::kern(&self.clubs[t].name)))); }
        let alle: Vec<usize> = stufen.values().flatten().copied().collect();
        if alle.len() < 8 { return None; }
        for v in stufen.values_mut() { v.sort_by(|a, b| self.clubs[*b].level.partial_cmp(&self.clubs[*a].level).unwrap()); }
        // amateurs: the lowest tier of the world as their measure
        let (&unten, lt) = stufen.iter().next_back().unwrap();
        let liga = self.clubs[lt[0]].league;
        let level = lt.iter().map(|&t| self.clubs[t].level).sum::<f32>() / lt.len() as f32;
        let stat = lt.iter().map(|&t| self.clubs[t].static_str).sum::<f32>() / lt.len() as f32;
        let welt: HashSet<String> = self.clubs.iter().map(|c| norm(&c.name)).collect();
        // the same club without "FC", "SK" …: only within the country and next to its lowest tier (England's tier 9 has namesakes)
        let kerne: HashSet<String> = alle.iter().map(|&t| crate::farm::kern(&self.clubs[t].name)).collect();
        let mut pool: BTreeMap<u8, Vec<String>> = BTreeMap::new();
        for (n, s) in amateur_liste().land.get(land).map(|v| v.as_slice()).unwrap_or(&[]) {
            if !welt.contains(&norm(n)) && !(*s <= unten + 1 && kerne.contains(&crate::farm::kern(n))) && !amateur_liste().gleich.get(n).is_some_and(|v| v.iter().any(|x| welt.contains(&norm(x)))) { pool.entry(*s).or_default().push(n.clone()); }
        }
        for v in pool.values_mut() { self.shuffle_pub(v); }
        let mut runden: Vec<RundeDef> = regel.map(|r| r.ablauf.clone()).unwrap_or_default();
        if runden.is_empty() { runden.push(RundeDef { neu: vec![crate::id("alle").into()], ..Default::default() }); }
        let mut zugang: Vec<Vec<usize>> = vec![vec![]; runden.len()];
        let mut genommen: HashSet<usize> = HashSet::new();
        // explicit picks first, "rest" last
        for pass in 0..2 {
            for (ri, r) in runden.iter().enumerate() {
                for sel in &r.neu {
                    let teile: Vec<&str> = sel.split(':').collect();
                    if (teile.get(2) == Some(&"rest") || teile[0] == "fuell") != (pass == 1) { continue; } // roh
                    let mut neu: Vec<usize> = vec![];
                    match teile[0] {
                        "alle" => neu = alle.clone(), // roh
                        "beste" => { let mut v = alle.clone(); v.sort_by(|a, b| self.clubs[*b].level.partial_cmp(&self.clubs[*a].level).unwrap()); neu = v.into_iter().filter(|t| !genommen.contains(t)).take(teile.get(1).and_then(|x| x.parse().ok()).unwrap_or(0)).collect(); } // roh
                        "fuell" => { // roh
                            // up to K clubs in this round: amateurs from tier N on, then clubs of the world's lower leagues
                            let k: usize = teile.get(1).and_then(|x| x.parse().ok()).unwrap_or(0);
                            let s: u8 = teile.get(2).and_then(|x| x.parse().ok()).unwrap_or(1);
                            let fehlt = k.saturating_sub(zugang[ri].len());
                            let mut namen: Vec<(String, u8)> = pool.range(s..).flat_map(|(&x, v)| v.iter().map(move |n| (n.clone(), x))).collect();
                            self.shuffle_pub(&mut namen);
                            for (n, st) in namen.into_iter().take(fehlt) { pool.get_mut(&st).unwrap().retain(|x| *x != n); neu.push(self.amateur_neu(&n, st, land, (liga, unten, level, stat))); }
                            let mut welt: Vec<usize> = stufen.range(s..).flat_map(|(_, v)| v.iter().copied()).filter(|t| !genommen.contains(t)).collect();
                            self.shuffle_pub(&mut welt);
                            welt.truncate(fehlt - neu.len());
                            neu.extend(welt);
                        }
                        "stufe" | "ab" | "landespokal" => { // roh
                            let s: u8 = teile.get(1).and_then(|x| x.parse().ok()).unwrap_or(1);
                            let arg = teile.get(2).copied().unwrap_or("");
                            if teile[0] == "landespokal" { // roh
                                // K regional cup winners: a share p of them third-tier clubs outside the top four, else the
                                // world's clubs below, then amateurs; the third tier again when nobody else is left
                                let p: f32 = teile.get(2).and_then(|x| x.parse().ok()).unwrap_or(0.25);
                                let mut dritte: Vec<usize> = stufen.get(&3).cloned().unwrap_or_default().into_iter().filter(|t| !genommen.contains(t)).collect();
                                self.shuffle_pub(&mut dritte);
                                let mut regional: Vec<usize> = stufen.range(4..).flat_map(|(_, v)| v.iter().copied()).filter(|t| !genommen.contains(t)).collect();
                                self.shuffle_pub(&mut regional);
                                for _ in 0..s {
                                    if !dritte.is_empty() && self.rng.chance(p) { neu.push(dritte.pop().unwrap()); continue; }
                                    if let Some(t) = regional.pop() { neu.push(t); continue; }
                                    let st = pool.keys().copied().find(|&x| x > 3 && pool[&x].len() > 0);
                                    if let Some(st) = st { let n = pool.get_mut(&st).unwrap().pop().unwrap(); neu.push(self.amateur_neu(&n, st, land, (liga, unten, level, stat))); }
                                    else if let Some(t) = dritte.pop() { neu.push(t); }
                                }
                            } else if teile[0] == "ab" { // roh
                                let k: usize = arg.parse().unwrap_or(0);
                                let mut namen: Vec<(String, u8)> = pool.iter().filter(|(&x, _)| x >= s).flat_map(|(&x, v)| v.iter().map(move |n| (n.clone(), x))).collect();
                                self.shuffle_pub(&mut namen);
                                for (n, st) in namen.into_iter().take(k) { pool.get_mut(&st).unwrap().retain(|x| *x != n); neu.push(self.amateur_neu(&n, st, land, (liga, unten, level, stat))); }
                            } else if let Some(v) = stufen.get(&s) {
                                let frei: Vec<usize> = v.iter().copied().filter(|t| !genommen.contains(t)).collect();
                                neu = match arg {
                                    "europa" => frei.into_iter().filter(|t| euro.contains(t)).collect(), // roh
                                    "ohne_europa" => frei.into_iter().filter(|t| !euro.contains(t)).collect(), // roh
                                    "" | "rest" => frei,
                                    x if x.starts_with('-') => { let k: usize = x[1..].parse().unwrap_or(0); frei[frei.len().saturating_sub(k)..].to_vec() }
                                    x => { let k: usize = x.parse().unwrap_or(0); frei.into_iter().take(k).collect() }
                                };
                            } else {
                                // no league of this tier in the world: amateur clubs of that tier
                                let k = match arg { "" | "rest" => usize::MAX, x => x.trim_start_matches('-').parse().unwrap_or(usize::MAX) };
                                let namen: Vec<String> = pool.get_mut(&s).map(|v| { let n = v.len().min(k); v.split_off(v.len() - n) }).unwrap_or_default();
                                // a U21 team measures itself by the fourth tier it plays against, not by the world's last league
                                let (_, v) = stufen.range(..=if s == U21 { 4 } else { u8::MAX }).next_back().unwrap_or((&unten, lt));
                                let mittel = |f: fn(&Club) -> f32| v.iter().map(|&t| f(&self.clubs[t])).sum::<f32>() / v.len() as f32;
                                let basis = (liga, unten, mittel(|c| c.level), mittel(|c| c.static_str));
                                for n in namen { neu.push(self.amateur_neu(&n, s, land, basis)); }
                            }
                        }
                        _ => {}
                    }
                    for t in neu { if genommen.insert(t) { zugang[ri].push(t); } }
                }
            }
        }
        // groups of one size: amateur clubs only as far as they fill them
        for (z, r) in zugang.iter_mut().zip(&runden) { while r.gruppen > 0 && z.len() % r.gruppen != 0 && z.last().is_some_and(|&t| t >= AMA) { z.pop(); } }
        let teams: Vec<usize> = zugang.iter().flatten().copied().collect();
        if teams.len() < 8 { return None; }
        let mut slot = vec![];
        let mut n = 0;
        for r in &runden { slot.push(n); n += if r.gruppen > 0 { r.spiele.max(1) } else if r.hin_rueck && !r.feld.is_empty() { 2 } else { 1 }; }
        // comp.py cup_days: Tuesdays between 25 August and 24 May outside the breaks, spread, the final on the last one
        let pausen = self.pausen();
        let bis = regel.and_then(|r| crate::ligaregeln::tag_lesen(&r.runden_bis)).unwrap_or(327);
        let tue: Vec<u32> = (55..=bis).filter(|d| crate::date::weekday(*d) == 1 && !pausen.iter().any(|(a, b)| d >= a && d <= b)).collect();
        let n = n.max((teams.len() as f32).log2().ceil() as usize) + 1; // one spare day for a play-in round
        let mut days: Vec<u32> = if n > 1 { (0..n - 1).map(|i| tue[i * (tue.len() - 2) / (n - 1).max(1)]).collect() } else { vec![] };
        days.push(*tue.last().unwrap());
        // rounds with a weekend of their own: its Saturday; the days keep their order (a spare day after the final)
        for (k, r) in runden.iter().enumerate() {
            if let (Some(d), Some(&j)) = (wochenende(&r.termin), slot.get(k)) { if let Some(x) = days.get_mut(j) { *x = d; } }
        }
        for i in 1..days.len() { if days[i] <= days[i - 1] { days[i] = days[i - 1] + 7; } }
        let heim = regel.map_or(0, |r| heim_code(&r.heimrecht));
        let ligapokal = regel.map_or(false, |r| r.art == crate::id("ligapokal"));
        let trophy = regel.map_or(false, |r| r.art == crate::id("trophy"));
        let ci = self.cups.len();
        let lauf = Lauf { runden, zugang, slot, heim, ligapokal, trophy, ..Default::default() };
        self.cups.push(crate::cups::Cup { name, key, kind: 0, country: land.to_string(), teams, fx: vec![], stage: 20, alive: vec![], winner: None, days, lauf: Some(Box::new(lauf)) });
        self.runde_ansetzen(ci, 0, vec![], busy);
        Some(ci)
    }
    /// A cup drawn before its two-legged semi-final got extra time in daten/pokalregeln.toml (Carabao Cup) follows the rule too.
    pub fn halbfinale_mit_verlaengerung(&mut self) {
        for c in &mut self.cups {
            if !regel_von(c).is_some_and(|p| p.ablauf.iter().any(|r| r.hin_rueck) && !p.ablauf.iter().any(|r| r.hin_rueck && r.elfmeter)) { continue; }
            let l = c.lauf.as_mut().unwrap();
            for r in l.runden.iter_mut().filter(|r| r.hin_rueck) { r.elfmeter = false; }
            l.ohne_vl.retain(|s| *s != 33);
        }
    }
    pub fn shuffle_pub<T>(&mut self, v: &mut [T]) { for i in (1..v.len()).rev() { let j = (self.rng.next() % (i as u64 + 1)) as usize; v.swap(i, j); } }

    /// Round k of a cup with a plan: the clubs still in plus the ones entering now; a qualifying round waits for its
    /// day, a group stage is drawn, a knock-out round is paired (the strongest get byes: one when the number is odd,
    /// after the last entry as many as needed for a power of two).
    pub fn runde_ansetzen(&mut self, ci: usize, k: usize, mut teams: Vec<usize>, busy: &mut HashSet<(usize, u32)>) {
        let Some(lauf) = self.cups[ci].lauf.as_deref() else { return };
        if let Some(z) = lauf.zugang.get(k) { for &t in z { if !teams.contains(&t) { teams.push(t); } } }
        let r = lauf.runden.get(k).cloned().unwrap_or_default();
        let spaeter = lauf.zugang.iter().skip(k + 1).any(|z| !z.is_empty());
        let neu: Vec<usize> = lauf.zugang.get(k).cloned().unwrap_or_default();
        let tag = |w: &World, j: usize| { let d = &w.cups[ci].days; d[j.min(d.len() - 1)] };
        let d0 = tag(self, lauf.slot.get(k).copied().unwrap_or(lauf.slot.last().map_or(0, |s| s + k + 1 - lauf.slot.len())));
        // never before the last match of the round before (a play-in round or a second leg can push it)
        let d0 = d0.max(self.cups[ci].fx.iter().map(|x| x.f.day + 7).max().unwrap_or(0));
        // a final without a date of its own: the cup's last day, the spare day before it stays free
        let d0 = if teams.len() == 2 && !spaeter && lauf.plan.is_none() && r.termin.is_empty() && r.feld.is_empty() { d0.max(*self.cups[ci].days.last().unwrap()) } else { d0 };
        let slot0 = lauf.slot.get(k).copied().unwrap_or(0);
        self.cups[ci].lauf.as_mut().unwrap().runde = k;
        if !r.feld.is_empty() && r.gruppen == 0 { return self.feld_ansetzen(ci, k, &r, d0, busy); }
        if !r.feld.is_empty() { teams = neu.clone(); }
        // nobody enters yet (the world lacks that tier): straight on to the next round
        if teams.len() <= 1 && spaeter { return self.runde_ansetzen(ci, k + 1, teams, busy); }
        if teams.len() <= 1 { if let Some(&w) = teams.first() { self.cup_won(ci, w); } return; }
        if r.quali { self.cups[ci].lauf.as_mut().unwrap().wartend = teams; return; }
        if regel_von(&self.cups[ci]).and_then(|r| r.gelb.as_ref()).is_some_and(|g| g.loeschen.contains(&teams.len())) {
            let wb = self.sperr_key(crate::game::Wo::Pokal(ci));
            self.gelbe_loeschen(&wb, None);
        }
        teams.sort_by(|a, b| self.club(*b).level.partial_cmp(&self.club(*a).level).unwrap());
        if r.gruppen > 0 {
            // pots by strength, snake into the groups; within a group every club meets `spiele` others (circle method)
            let g = r.gruppen.min(teams.len() / 2).max(1);
            teams.sort_by_key(|&t| self.pokal_stufe(t) == U21);
            let mut gr: Vec<Vec<usize>> = vec![vec![]; g];
            for (i, &t) in teams.iter().enumerate() { let row = i / g; let j = if row % 2 == 0 { i % g } else { g - 1 - i % g }; gr[j].push(t); }
            for (gi, grp) in gr.iter().enumerate() {
                let mut m = grp.clone();
                self.shuffle_pub(&mut m);
                if m.len() % 2 == 1 { m.push(usize::MAX); }
                let n = m.len();
                // more games than opponents (Libertadores: 6 in a group of 4): a second round with home and away swapped
                for rd in 0..r.spiele.max(1).min(2 * (n - 1)) {
                    for i in 0..n / 2 {
                        let (a, b) = (m[i], m[n - 1 - i]);
                        if a == usize::MAX || b == usize::MAX { continue; }
                        let rueck = rd >= n - 1;
                        let (h, x) = if ((rd % (n - 1)) + i + gi + rueck as usize) % 2 == 0 { (a, b) } else { (b, a) };
                        let (h, x) = if self.pokal_stufe(h) == U21 { (x, h) } else { (h, x) };
                        let d = tag(self, slot0 + rd);
                        self.add_fx(ci, busy, h, x, d, rd as u8, 0, false);
                    }
                    let last = m.pop().unwrap();
                    m.insert(1, last);
                }
            }
            self.cups[ci].stage = 0;
            self.cups[ci].alive = vec![];
            let l = self.cups[ci].lauf.as_mut().unwrap();
            l.gruppen = gr;
            while l.paare.len() < k { l.paare.push((0, vec![])); }
            l.paare.push((0, vec![]));
            if r.bonus { l.ohne_vl.extend(0..10); }
            return;
        }
        let n = teams.len();
        let offen: usize = self.cups[ci].lauf.as_ref().unwrap().zugang.iter().skip(k + 1).map(|z| z.len()).sum();
        let s = if r.bleiben > 0 { r.bleiben.saturating_sub(offen).clamp((n + 1) / 2, n) } else if spaeter { (n + 1) / 2 } else { ((n + 1) / 2).next_power_of_two() };
        // no more clubs than the next round can bring down to its own number (Greece with seven clubs in Europe: 17 in the league phase)
        let l = self.cups[ci].lauf.as_ref().unwrap();
        let s = match l.runden.get(k + 1).filter(|x| x.bleiben > 0) {
            Some(x) => { let z = l.zugang.get(k + 1).map_or(0, |z| z.len()); s.min((2 * (x.bleiben + z).saturating_sub(offen)).saturating_sub(z)).clamp((n + 1) / 2, n) }
            None => s,
        };
        let m = n - s;
        if m == 0 { return self.runde_ansetzen(ci, k + 1, teams, busy); }
        // after the last entry the rounds are counted from the final back (a play-in round shifts no semi-final)
        let r = if !spaeter && n.is_power_of_two() { lauf_def(&self.cups[ci], n) } else { r };
        let heim = if r.heim.is_empty() { self.cups[ci].lauf.as_ref().unwrap().heim } else { heim_code(&r.heim) };
        if r.setzliste {
            // the numbers of the round before, the others behind them by strength
            let alt = std::mem::take(&mut self.cups[ci].lauf.as_mut().unwrap().nummern);
            let nr = |t: usize| alt.iter().find(|x| x.0 == t).map_or(usize::MAX, |x| x.1);
            teams.sort_by_key(|&t| nr(t));
        }
        let byes: Vec<usize> = teams.drain(..n - 2 * m).collect();
        // pairs: new entrants against the lowest clubs (Copa del Rey: the Supercopa four), else drawn
        let mut paare: Vec<(usize, usize)> = vec![];
        if r.tiefste {
            let (mut oben, mut rest): (Vec<usize>, Vec<usize>) = teams.iter().partition(|t| neu.contains(t));
            rest.sort_by_key(|&t| std::cmp::Reverse(self.pokal_stufe(t)));
            while let (Some(a), true) = (oben.pop(), !rest.is_empty()) { paare.push((a, rest.remove(0))); }
            teams = oben.into_iter().chain(rest).collect();
        }
        if r.setzliste {
            paare = (0..m).map(|i| (teams[i], teams[2 * m - 1 - i])).collect();
            let vorn = byes.len();
            self.cups[ci].lauf.as_mut().unwrap().nummern = byes.iter().enumerate().map(|(i, &t)| (t, i)).chain(paare.iter().enumerate().flat_map(|(i, p)| [(p.0, vorn + i), (p.1, vorn + i)])).collect();
            teams.clear();
        }
        if r.toepfe {
            teams.sort_by(|a, b| (self.pokal_stufe(*a), -self.club(*a).level as i32).cmp(&(self.pokal_stufe(*b), -self.club(*b).level as i32)));
            let mut unten = teams.split_off(teams.len() / 2);
            self.shuffle_pub(&mut unten);
            paare.extend(teams.iter().copied().zip(unten.iter().copied()));
            teams.clear();
        }
        if r.topf_ab > 0 {
            let (mut unten, mut oben): (Vec<usize>, Vec<usize>) = teams.iter().partition(|&&t| self.pokal_stufe(t) >= r.topf_ab);
            self.shuffle_pub(&mut unten);
            self.shuffle_pub(&mut oben);
            while !unten.is_empty() && !oben.is_empty() { paare.push((unten.pop().unwrap(), oben.pop().unwrap())); }
            teams = [unten, oben].concat();
        }
        self.shuffle_pub(&mut teams);
        paare.extend(teams.chunks(2).filter(|p| p.len() == 2).map(|p| (p[0], p[1])));
        let finale = m == 1 && byes.is_empty();
        let ko_nr = self.cups[ci].lauf.as_ref().unwrap().ko_nr;
        // 33 only for two-legged semi-finals: earlier two-legged rounds (Libertadores) count on like single ones, so
        // every round has a stage of its own
        let stage = if finale { 34 } else if r.hin_rueck && n == 4 { 33 } else { (20 + ko_nr).min(29) };
        {
            let l = self.cups[ci].lauf.as_mut().unwrap();
            if !finale && stage != 33 { l.ko_nr += 1; }
            if r.elfmeter && !l.ohne_vl.contains(&stage) { l.ohne_vl.push(stage); }
        }
        for (a, b) in paare {
            // home right: the lower club (higher tier number) or the stronger club, else as drawn
            let (h, x) = match heim {
                1 if self.pokal_stufe(b) > self.pokal_stufe(a) => (b, a),
                6 if self.pokal_stufe(a) > self.pokal_stufe(b) => (b, a),
                5 => (b, a),
                7 if self.pokal_stufe(a) < 3 && self.pokal_stufe(b) >= 3 => (b, a),
                8 if self.pokal_stufe(b) >= self.pokal_stufe(a) + 2 => (b, a),
                2 if self.club(b).level > self.club(a).level => (b, a),
                _ => (a, b),
            };
            if r.hin_rueck && !finale { self.add_fx(ci, busy, x, h, d0, stage, 1, false); self.add_fx(ci, busy, h, x, d0 + 7, stage, 2, false); } else { self.add_fx(ci, busy, h, x, d0, stage, 0, if finale { r.heim.is_empty() || heim == 3 } else { heim == 3 }); }
        }
        self.cups[ci].stage = stage;
        self.cups[ci].alive = byes;
        let gespielt: Vec<(usize, usize)> = self.cups[ci].fx.iter().filter(|x| x.stage == stage && x.leg <= 1).map(|x| (x.f.h, x.f.a)).chain(self.cups[ci].alive.iter().map(|&t| (t, FEHLT))).collect();
        let l = self.cups[ci].lauf.as_mut().unwrap();
        if l.runden.iter().any(|r| !r.feld.is_empty()) {
            while l.paare.len() < k { l.paare.push((0, vec![])); }
            l.paare.push((stage, gespielt));
        }
    }

    /// A round whose ties the rules name (RundeDef::feld). A club without an opponent goes through.
    fn feld_ansetzen(&mut self, ci: usize, k: usize, r: &RundeDef, d0: u32, busy: &mut HashSet<(usize, u32)>) {
        let teams: Vec<usize> = r.feld.iter().map(|x| self.feld_verein(ci, x).unwrap_or(FEHLT)).collect();
        let l = self.cups[ci].lauf.as_ref().unwrap();
        let finale = k + 1 == l.runden.len();
        let d0 = if finale { d0.max(*self.cups[ci].days.last().unwrap()) } else { d0 };
        // two legs on the stages 30 to 32, single ties from 20 on (finish_cup_match tells them apart by it)
        let stage = if finale { 34 } else if r.hin_rueck { 30 + l.paare.iter().filter(|p| (30..33).contains(&p.0)).count().min(2) as u8 } else { (20 + l.ko_nr).min(29) };
        let mut paare: Vec<(usize, usize)> = teams.chunks(2).filter(|p| p.len() == 2).map(|p| (p[0], p[1])).collect();
        if heim_code(&r.heim) == 1 { for p in &mut paare { if p.0 != FEHLT && p.1 != FEHLT && self.pokal_stufe(p.1) > self.pokal_stufe(p.0) { *p = (p.1, p.0); } } }
        for &(h, a) in paare.iter().filter(|p| p.0 != FEHLT && p.1 != FEHLT) {
            if r.hin_rueck { self.add_fx(ci, busy, a, h, d0, stage, 1, false); self.add_fx(ci, busy, h, a, d0 + 14, stage, 2, false); } else { self.add_fx(ci, busy, h, a, d0, stage, 0, finale); }
        }
        let gespielt = paare.iter().any(|p| p.0 != FEHLT && p.1 != FEHLT);
        let l = self.cups[ci].lauf.as_mut().unwrap();
        if r.elfmeter && !l.ohne_vl.contains(&stage) { l.ohne_vl.push(stage); }
        if !finale && !r.hin_rueck { l.ko_nr += 1; }
        while l.paare.len() < k { l.paare.push((0, vec![])); }
        l.paare.push((stage, paare));
        self.cups[ci].alive = vec![];
        if gespielt { self.cups[ci].stage = stage; return; }
        if finale { if let Some(w) = self.feld_verein(ci, &format!("{k}:s0")) { self.cup_won(ci, w); } return; }
        self.runde_ansetzen(ci, k + 1, vec![], busy);
    }
    /// The club an entry of RundeDef::feld means, None when there is none.
    fn feld_verein(&self, ci: usize, x: &str) -> Option<usize> {
        let l = self.cups[ci].lauf.as_ref()?;
        let (k, was) = x.split_once(':')?;
        let k: usize = k.parse().ok()?;
        if let Some(n) = was.strip_prefix(|c| c == 's' || c == 'v') {
            let (st, (a, b)) = l.paare.get(k).and_then(|p| Some((p.0, *p.1.get(n.parse::<usize>().ok()?)?)))?;
            let w = if a == FEHLT { b } else if b == FEHLT { a } else { self.winner_of(ci, st, a, b) };
            let v = if w == a { b } else { a };
            return Some(if was.starts_with('s') { w } else { v }).filter(|&t| t != FEHLT);
        }
        let platz: usize = was.get(..1)?.parse().ok()?;
        let g = l.gruppen.get((was.bytes().nth(1)?.checked_sub(b'A')?) as usize)?;
        self.cup_table(ci).iter().filter(|r| g.contains(&r.club)).nth(platz.checked_sub(1)?).map(|r| r.club)
    }

    /// A qualifying round among amateurs on its day: drawn, every tie decided at once (90 minutes, then penalties).
    pub fn quali_tag(&mut self, day: u32) {
        let mut busy: Option<HashSet<(usize, u32)>> = None;
        for ci in 0..self.cups.len() {
            let Some(l) = self.cups[ci].lauf.as_deref() else { continue };
            if l.wartend.is_empty() || self.cups[ci].winner.is_some() { continue; }
            let k = l.runde;
            let d = self.cups[ci].days[l.slot.get(k).copied().unwrap_or(0).min(self.cups[ci].days.len() - 1)];
            if day < d { continue; }
            let spaeter = l.zugang.iter().skip(k + 1).any(|z| !z.is_empty());
            let name = l.runden.get(k).map(|r| r.name.clone()).unwrap_or_default();
            let mut teams = std::mem::take(&mut self.cups[ci].lauf.as_mut().unwrap().wartend);
            let n = teams.len();
            teams.sort_by(|a, b| self.club(*b).level.partial_cmp(&self.club(*a).level).unwrap());
            let s = if spaeter { (n + 1) / 2 } else { ((n + 1) / 2).next_power_of_two() };
            let mut weiter: Vec<usize> = teams.drain(..n - 2 * (n - s)).collect();
            self.shuffle_pub(&mut teams);
            for p in teams.chunks(2) {
                let (lh, la) = World::rates(self.club(p[0]).static_str, self.club(p[1]).static_str, 0, 0);
                let (hg, ag) = (self.rng.poisson(lh), self.rng.poisson(la));
                weiter.push(if hg > ag || (hg == ag && self.rng.chance(0.5)) { p[0] } else { p[1] });
            }
            self.cups[ci].lauf.as_mut().unwrap().quali.push((name, n));
            let busy = busy.get_or_insert_with(|| self.busy_days());
            self.runde_ansetzen(ci, k + 1, weiter, busy);
        }
    }

    /// A cup match with an amateur club: static strengths, the real club's league profile.
    pub fn spiel_amateur(&mut self, h: usize, a: usize) -> MatchResult {
        let (sh, sa) = (self.club(h).static_str, self.club(a).static_str);
        let (mut lh, mut la) = World::rates(sh, sa, self.club(h).style, self.club(a).style);
        let echt = if self.ist_amateur(h) { a } else { h };
        let (ph, pa, remis) = if self.ist_amateur(echt) { (HOME_GOALS, AWAY_GOALS, 1.0) } else { self.liga_profil(echt) };
        lh *= ph / HOME_GOALS;
        la *= pa / AWAY_GOALS;
        if std::mem::take(&mut self.neutral) { let m = (ph + pa) / 2.0; lh *= m / ph; la *= m / pa; }
        let cells = World::pmf(lh, la);
        let w: Vec<f32> = cells.iter().map(|c| if c.0 == c.1 { c.2 * remis } else { c.2 }).collect();
        let i = self.rng.weighted(&w);
        MatchResult { h, a, hg: cells[i].0 as u8, ag: cells[i].1 as u8, sh, sa, lh, la, ..Default::default() }
    }

    /// After a group stage: the top two of every group and the best third-placed clubs up to a power of two.
    pub fn gruppen_weiter(&mut self, ci: usize) -> Vec<usize> {
        let weiter = self.gruppen_weiter_aus(ci);
        // numbers for a bracket by places: the better place first, then the better record
        let tab = self.cup_table(ci);
        let Some(l) = self.cups[ci].lauf.as_deref_mut() else { return weiter };
        let mut z: Vec<(usize, usize, usize)> = weiter.iter().map(|&t| {
            let g = l.gruppen.iter().find(|g| g.contains(&t));
            (g.map_or(0, |g| tab.iter().filter(|r| g.contains(&r.club)).position(|r| r.club == t).unwrap_or(0)), tab.iter().position(|r| r.club == t).unwrap_or(0), t)
        }).collect();
        z.sort_unstable();
        l.nummern = z.iter().enumerate().map(|(i, x)| (x.2, i)).collect();
        weiter
    }
    fn gruppen_weiter_aus(&self, ci: usize) -> Vec<usize> {
        let Some(l) = self.cups[ci].lauf.as_deref() else { return vec![] };
        let tab = self.cup_table(ci);
        let r = l.runden.get(l.runde).cloned().unwrap_or_default();
        let je = if r.weiter > 0 { r.weiter } else { 2 };
        let mut weiter = vec![];
        let mut dritte = vec![];
        for g in &l.gruppen {
            let rows: Vec<&Row> = tab.iter().filter(|r| g.contains(&r.club)).collect();
            weiter.extend(rows.iter().take(je).map(|r| r.club));
            dritte.extend(rows.iter().skip(je).take(if r.weiter > 0 { 1 } else { usize::MAX }).map(|r| (r.pts, r.gf - r.ga, r.gf, r.club)));
        }
        let spaeter: usize = l.zugang.iter().skip(l.runde + 1).map(|z| z.len()).sum();
        let ziel = if r.weiter == 0 { weiter.len().next_power_of_two() } else if r.beste { (weiter.len() + spaeter).next_power_of_two() - spaeter } else { weiter.len() };
        dritte.sort_by(|a, b| (b.0, b.1, b.2).cmp(&(a.0, a.1, a.2)));
        weiter.extend(dritte.into_iter().take(ziel - weiter.len()).map(|x| x.3));
        weiter
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dateien_lesbar() {
        assert!(pokale().iter().any(|p| p.name == "DFB-Pokal" && !p.ablauf.is_empty()));
        assert!(amateur_liste().land["England"].len() > 600);
    }
    /// Fabian 7.12.: the EFL Trophy, League One and Two only, 16 groups of three, 32 into the knock-out; its winner
    /// never takes the FA Cup winner's European place.
    #[test]
    fn fa_cup_wochenenden() {
        // the third round on Saturday 9 January, its weekend free for the Premier League and the Championship, not League One
        assert_eq!(wochenende("01-09"), Some(192));
        assert_eq!(crate::date::weekday(192), 5);
        assert_eq!(wochenende(""), None);
        let fa = pokale().iter().find(|p| p.land == "England" && p.art.is_empty()).unwrap();
        assert!(fa.ablauf.iter().all(|r| wochenende(&r.termin).is_some_and(|d| crate::date::weekday(d) == 5)), "every FA Cup round on a Saturday");
        assert!(pokal_wochenenden("England", 1).contains(&(192, 193)) && pokal_wochenenden("England", 2).contains(&(192, 193)));
        assert!(!pokal_wochenenden("England", 3).contains(&(192, 193)));
        assert!(pokal_wochenenden("Deutschland", 1).is_empty());
        // the Premier League plays around them: no league day on a cup weekend, still 38 rounds
        let w = crate::world::testwelt(3);
        if let Some(l) = w.leagues.iter().position(|x| x.land == "England" && x.stufe == 1) {
            let tage = w.spieltage(l);
            assert!(tage.iter().all(|d| !pokal_wochenenden("England", 1).iter().any(|(a, b)| d >= a && d <= b)), "league day on an FA Cup weekend");
        }
    }
    /// 22.12.: a tie against a club whose league plays on the cup weekend stays on the weekend, the league match is
    /// postponed (the tie used to go to a Tuesday, next to the Champions League nights drawn later).
    #[test]
    fn liga_weicht_dem_fa_cup() {
        let mut w = crate::world::testwelt(3);
        let ci = w.cups.iter().position(|c| c.kind == 0 && c.country == "England" && c.lauf.as_ref().is_some_and(|l| !l.ligapokal && l.runden.iter().any(|r| !r.termin.is_empty()))).unwrap();
        let liga = |w: &World, s: u8| w.leagues.iter().position(|l| l.land == "England" && l.stufe == s).unwrap();
        let (l1, l2) = (liga(&w, 1), liga(&w, 2));
        let sa = wochenende("03-06").unwrap();
        w.day = sa - 14;
        let mut busy = w.busy_days();
        let spiele = w.leagues[l2].fixtures.len();
        let paare: Vec<(usize, usize)> = w.leagues[l1].teams.iter().copied().zip(w.leagues[l2].teams.iter().copied()).take(8).collect();
        assert!(paare.iter().any(|p| busy.contains(&(p.1, sa))), "the second tier plays that Saturday");
        for (h, a) in paare {
            w.add_fx(ci, &mut busy, h, a, sa, 24, 0, false);
            let d = w.cups[ci].fx.last().unwrap().f.day;
            assert!(d == sa || d == sa + 1, "{} against {} on day {d}", w.club(h).name, w.club(a).name);
        }
        assert_eq!(w.leagues[l2].fixtures.len(), spiele);
        let mut tage = HashSet::new();
        for f in w.leagues.iter().flat_map(|l| l.fixtures.iter()).chain(w.cups.iter().flat_map(|c| c.fx.iter().map(|x| &x.f))) { assert!(tage.insert((f.h, f.day)) && tage.insert((f.a, f.day)), "two matches on day {}", f.day); }
        assert!(busy == w.busy_days(), "the busy days follow the postponed matches");
    }
    #[test]
    fn efl_trophy() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut w = crate::world::testwelt(3);
        // the demo world's England 3 and 4 carry FL keys without country and tier
        for (n, s) in [("England 3", 3), ("England 4", 4)] { let l = w.leagues.iter_mut().find(|l| l.name == n).unwrap(); l.land = "England".into(); l.stufe = s; } // roh
        w.setup_cups(None);
        let ti = w.cups.iter().position(|c| c.name == "EFL Trophy").expect("EFL Trophy");
        let t = &w.cups[ti];
        assert_eq!(t.teams.len(), 64);
        assert!(t.teams.iter().all(|&x| [3, 4, U21].contains(&w.pokal_stufe(x))));
        let gr = &t.lauf.as_ref().unwrap().gruppen;
        assert!(gr.len() == 16 && gr.iter().all(|g| g.len() == 4 && g.iter().filter(|&&x| w.pokal_stufe(x) == U21).count() == 1), "one U21 team a group");
        assert!(t.fx.iter().all(|x| w.pokal_stufe(x.f.h) != U21), "the U21 teams play away");
        for day in 0..crate::date::SEASON_DAYS {
            w.day = day;
            for l in 0..w.leagues.len() {
                for fi in 0..w.leagues[l].fixtures.len() {
                    let f = w.leagues[l].fixtures[fi];
                    if f.day == day && f.hg < 0 { let r = w.play(f.h, f.a, 2, None, None); w.apply_result(l, fi, &r); }
                }
            }
            w.cup_day(day, usize::MAX);
        }
        let t = &w.cups[ti];
        assert!(t.winner.is_some());
        let tore = |j: bool| { let v: Vec<i32> = t.fx.iter().filter(|x| x.stage < 10 && w.pokal_stufe(x.f.a) == U21).map(|x| if j { x.f.ag as i32 } else { x.f.hg as i32 }).collect(); v.iter().sum::<i32>() as f32 / v.len() as f32 };
        println!("U21 matches: goals {:.1}, against {:.1}", tore(true), tore(false));
        assert!(tore(true) > 0.5 && tore(false) < 3.5, "the U21 teams can compete");
        assert_eq!(t.fx.iter().filter(|x| x.stage < 10).count(), 96, "every club three group matches");
        assert_eq!(t.fx.iter().filter(|x| x.stage == 20).count(), 16, "32 clubs in the first knock-out round");
        let tab = t.gruppen_tabellen();
        assert!(tab.len() == 16 && tab.iter().all(|g| (g.1.len(), g.2, g.3) == (4, 2, 0)) && !t.vor_gruppen(20), "a table for every group");
        // the FA Cup winner goes to Europe, the Trophy winner does not
        let fa = w.cups.iter().position(|c| c.country == t.country && c.kind == 0 && c.lauf.as_ref().is_some_and(|l| !l.ligapokal && !l.trophy)).unwrap();
        let l1 = (0..w.leagues.len()).find(|&l| w.leagues[l].land == t.country && w.leagues[l].key.contains("_D1_")).unwrap();
        let fa_sieger = w.table(l1).last().unwrap().club;
        let tr_sieger = *w.cups[ti].teams.iter().find(|&&x| !w.ist_amateur(x)).unwrap();
        w.cups[fa].winner = Some(fa_sieger);
        w.cups[ti].winner = Some(tr_sieger);
        let q = w.euro_qualify();
        assert!(q.enthaelt(fa_sieger), "FA Cup winner in Europe");
        assert!(!q.enthaelt(tr_sieger), "Trophy winner not in Europe");
    }
    /// One season with the real FL world: fields as in the rules, every cup ends with a winner, no club twice a day,
    /// amateur clubs never in the honours.
    #[test]
    fn echte_pokale_eine_saison() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        let paket = crate::pakete::datei("regeln/pokalnamen.toml").is_some(); // real names come from a pack of the store
        if !paket { eprintln!("TEILWEISE ÜBERSPRUNGEN (echte Namen): Paket echte-wettbewerbe fehlt"); }
        let p = crate::fl27::sider().join("livecpk/_FL26-27-Def/common/etc/pesdb");
        if !crate::fl27::echte_welt(&p) { return; }
        let mut w = World::from_pesdb(&p, 5).unwrap();
        let groesse = |w: &World, n: &str| w.cups.iter().find(|c| c.name.contains(n)).map_or(0, |c| c.teams.len());
        for c in w.cups.iter().filter(|c| c.kind == 0) { println!("{} ({}): {} Vereine, {} Amateure", c.name, c.country, c.teams.len(), c.teams.iter().filter(|&&t| t >= AMA).count()); }
        if paket {
        assert_eq!(groesse(&w, "DFB-Pokal"), 64);
        assert_eq!(groesse(&w, "FA Cup"), 747);
        assert_eq!(groesse(&w, "Carabao Cup"), 92);
        assert_eq!(groesse(&w, "Coppa Italia"), 44);
        }
        let dfb = w.cups.iter().find(|c| c.kind == 0 && c.teams.len() == 64 && c.country == "Deutschland").unwrap();
        assert!(dfb.fx.iter().all(|x| w.pokal_stufe(x.f.h) >= w.pokal_stufe(x.f.a)), "the lower club at home");
        assert!(dfb.fx.iter().all(|x| !(w.ist_amateur(x.f.h) && w.ist_amateur(x.f.a))), "round 1: two pots, amateurs only against professionals");
        for s in 0..2 {
            for day in 0..crate::date::SEASON_DAYS {
                w.day = day;
                for l in 0..w.leagues.len() {
                    for fi in 0..w.leagues[l].fixtures.len() {
                        let f = w.leagues[l].fixtures[fi];
                        if f.day == day && f.hg < 0 { let r = w.play(f.h, f.a, 2, None, None); w.apply_result(l, fi, &r); }
                    }
                }
                w.cup_day(day, usize::MAX);
            }
            let offen: Vec<_> = w.cups.iter().filter(|c| c.kind <= 3 && c.winner.is_none()).map(|c| (c.name.clone(), c.stage, c.fx.iter().filter(|x| x.f.hg < 0).count())).collect();
            for c in w.cups.iter().filter(|c| c.winner.is_none() && c.kind <= 3) { println!("OFFEN {} days {:?} fx {:?}", c.name, c.days, c.fx.iter().map(|x| (x.stage, x.leg, x.f.day, x.f.hg)).collect::<Vec<_>>()); }
            assert!(offen.is_empty(), "season {s}: {offen:?}");
            let mut seen = HashSet::new();
            for l in &w.leagues { for f in &l.fixtures { seen.insert((f.h, f.day)); seen.insert((f.a, f.day)); } }
            for c in &w.cups { for x in &c.fx { assert!(seen.insert((x.f.h, x.f.day)) && seen.insert((x.f.a, x.f.day)), "{}: club plays twice on day {}", c.name, x.f.day); } }
            // Discord 21.12.: FA Cup rounds on their own weekends, the Premier League and Championship clubs rested on both sides
            if let Some(fa) = w.cups.iter().find(|c| c.kind == 0 && c.country == "England" && c.lauf.as_ref().is_some_and(|l| !l.ligapokal && l.runden.iter().any(|r| !r.termin.is_empty()))) {
                for x in fa.fx.iter().filter(|x| !x.neutral) {
                    let (sh, sa) = (w.pokal_stufe(x.f.h), w.pokal_stufe(x.f.a));
                    if sh == 1 && sa == 1 { assert!(crate::date::weekday(x.f.day) >= 5, "FA Cup tie of two Premier League clubs on weekday {}", crate::date::weekday(x.f.day)); }
                    // only Premier League clubs: a Championship club whose league plays that weekend gets a Tuesday,
                    // and in a crowded month that can sit next to a league match (Fabian 21.12.: test limited to tier 1)
                    for t in [x.f.h, x.f.a].into_iter().filter(|&t| w.pokal_stufe(t) <= 1) {
                        assert!(!seen.contains(&(t, x.f.day + 1)) && !seen.contains(&(t, x.f.day.saturating_sub(1))), "{}: another match the day before or after the FA Cup tie on day {}", w.club(t).name, x.f.day);
                    }
                }
            }
            for c in w.cups.iter().filter(|c| c.kind == 0 && c.teams.len() > 2) {
                let w0 = c.winner.unwrap();
                let runden: Vec<u8> = { let mut v: Vec<u8> = c.fx.iter().map(|x| x.stage).collect(); v.dedup(); v };
                println!("{}: Sieger {} ({}. Liga), Runden {:?}, Quali {:?}", c.name, w.club(w0).name, w.pokal_stufe(w0), runden, c.lauf.as_ref().map(|l| l.quali.len()));
                let ama: Vec<(u8, usize)> = runden.iter().map(|&st| (st, c.fx.iter().filter(|x| x.stage == st && x.leg <= 1).filter(|x| w.ist_amateur(x.f.h) || w.ist_amateur(x.f.a)).count())).collect();
                println!("   Spiele mit Amateuren je Runde: {ama:?}");
                let fin: Vec<_> = c.fx.iter().filter(|x| x.stage == 34).collect();
                // the Jordan Shield is a league
                let liga = c.lauf.as_ref().and_then(|l| l.runden.last()).is_some_and(|r| r.gruppen > 0);
                assert_eq!(fin.len(), !liga as usize, "{}: one final", c.name);
            }
            assert!(w.titles.iter().all(|t| t.club < AMA));
            let uecl = w.cups.iter().find(|c| c.kind == 3).unwrap();
            assert!(uecl.teams.iter().all(|&t| uecl.fx.iter().filter(|x| x.stage < 10 && (x.f.h == t || x.f.a == t)).count() == 6), "Conference League: six league-phase matches");
            if paket && s == 1 {
                for n in ["Supercopa de España", "Supercoppa Italiana", "Franz Beckenbauer Supercup", "Johan Cruijff Schaal", "Belgian Super Cup"] { assert!(w.cups.iter().any(|c| c.name == n && c.winner.is_some()), "{n}"); }
                assert_eq!(w.cups.iter().find(|c| c.name == "Supercopa de España").unwrap().teams.len(), 4);
            }
            let q = w.euro_qualify();
            assert!(q.direkt.iter().flatten().all(|&t| t < AMA) && q.quali.iter().flatten().all(|z| z.club < AMA));
            w.season_honours();
            w.season += 1;
            for l in 0..w.leagues.len() { w.make_fixtures(l); }
            w.setup_cups(Some(q));
        }
    }
    /// Competitive matches of one club on days in a row in the season just played, for clubs of the leagues: the pairs of
    /// days and the threes, and the matches of each (club, day, competition).
    fn dichte(w: &World) -> (usize, usize, Vec<String>) {
        let mut tage: BTreeMap<(usize, u32), String> = BTreeMap::new();
        for l in &w.leagues { for f in &l.fixtures { for t in [f.h, f.a] { tage.insert((t, f.day), l.name.clone()); } } }
        for c in w.cups.iter().filter(|c| c.kind != 6) { for x in &c.fx { for t in [x.f.h, x.f.a] { tage.insert((t, x.f.day), format!("{} {}", c.name, x.stage)); } } }
        let (mut zwei, mut drei, mut wo) = (0, 0, vec![]);
        for (&(t, d), n) in tage.iter().filter(|x| x.0.0 < AMA) {
            let Some(m) = tage.get(&(t, d + 1)) else { continue };
            zwei += 1;
            let k = tage.get(&(t, d + 2));
            drei += k.is_some() as usize;
            wo.push(format!("{} ({} {}): {}, {n} | {m}{}", w.club(t).name, w.leagues[w.clubs[t].league].land, w.pokal_stufe(t), crate::date::long(w.season, d), k.map_or(String::new(), |k| format!(" | {k} !!!"))));
        }
        (zwei, drei, wo)
    }
    /// Rounds before the semi-final straight to penalties, first leg nothing, second leg (4:4 on aggregate) and final with
    /// extra time and penalties; a save from before follows too.
    #[test]
    fn carabao_cup_verlaengerung() {
        // (extra time, penalties) for FL27, in the LivePatch's file and in the direct start, and the simulated end
        let pruefe = |c: &mut crate::game::Career, ci: usize, stage: u8, leg: u8, soll: (u8, u8), hin: bool| {
            let i = c.world.cups[ci].fx.iter().position(|x| x.stage == stage && x.leg == leg && (x.f.h == c.own || x.f.a == c.own)).unwrap();
            c.world.day = c.world.cups[ci].fx[i].f.day;
            assert_eq!(c.today_match(), Some((crate::game::Wo::Pokal(ci), i)));
            let (t, z) = (c.spielregeln_text(), c.direktmatch_text().unwrap());
            assert!(t.starts_with(&format!("verlaengerung={}\r\nelfmeter={}\r\n", soll.0, soll.1)) && t.contains("hinspiel=3:1") == hin, "{stage}/{leg}: {t}");
            assert!(z.contains(&format!("vl={} em={}", soll.0, soll.1)) && z.contains(" lh=1 la=3") == hin, "{stage}/{leg}: {z}");
            let f = c.world.cups[ci].fx[i].f;
            // 3:1 for the home side in both legs: 4:4 on aggregate; single matches 1:1
            let (hg, ag) = if leg > 0 { (3, 1) } else { (1, 1) };
            let mut res = MatchResult { h: f.h, a: f.a, hg, ag, sh: 60.0, sa: 60.0, ..Default::default() };
            assert_eq!(c.world.ko_offen(ci, i, hg, ag), leg != 1);
            c.world.finish_cup_match(ci, i, &mut res);
            assert_eq!(res.et, soll.0 == 1, "{stage}/{leg}: extra time in the simulation");
            if soll == (0, 1) { assert!(res.pens.is_some()); }
            if leg == 1 { assert!(res.pens.is_none() && (res.hg, res.ag) == (3, 1)); }
        };
        for alter_stand in [false, true] {
            let mut c = crate::game::Career::new(crate::world::testwelt(3), 2, "Test");
            let ci = c.world.cups.iter().position(|x| x.country == "England" && x.lauf.as_ref().is_some_and(|l| l.ligapokal && !l.trophy)).unwrap();
            let l = c.world.leagues.iter().position(|x| x.land == "England" && x.stufe == 1).unwrap();
            let t = c.world.leagues[l].teams.clone();
            c.own = t[0];
            for l in &mut c.world.leagues { l.fixtures.clear(); }
            for x in &mut c.world.cups { x.fx.clear(); }
            let lauf = c.world.cups[ci].lauf.as_mut().unwrap();
            lauf.zugang.clear();
            lauf.ohne_vl.clear();
            // a save from before: the semi-final straight to penalties
            if alter_stand { for r in &mut lauf.runden { if r.hin_rueck { r.elfmeter = true; } } lauf.ohne_vl.push(33); c.world.halbfinale_mit_verlaengerung(); }
            let k = c.world.cups[ci].lauf.as_ref().unwrap().runden.len();
            let mut runde = |c: &mut crate::game::Career, n: usize, zurueck: usize| { for x in &mut c.world.cups[ci].fx { x.f.hg = x.f.hg.max(0); x.f.ag = x.f.ag.max(0); } c.world.runde_ansetzen(ci, k - zurueck, t[..n].to_vec(), &mut HashSet::new()); c.world.cups[ci].stage };
            let s = runde(&mut c, 8, 3);
            pruefe(&mut c, ci, s, 0, (0, 1), false);
            assert_eq!(runde(&mut c, 4, 2), 33);
            pruefe(&mut c, ci, 33, 1, (0, 0), false);
            pruefe(&mut c, ci, 33, 2, (1, 1), true);
            assert_eq!(runde(&mut c, 2, 1), 34);
            pruefe(&mut c, ci, 34, 0, (1, 1), false);
        }
    }
    /// The Scottish League Cup of the demo world alone, its index 0, with `europa` clubs of the league in Europe (five as in
    /// reality); two clubs of the league that have squads.
    fn schottischer_ligapokal(europa: usize) -> (World, usize, usize) {
        let mut w = crate::world::testwelt(3);
        let l = w.leagues.iter().position(|x| x.land == "Schottland" && x.stufe == 1).unwrap();
        let europa = w.leagues[l].teams[..europa].to_vec();
        w.setup_cups(Some([europa, vec![], vec![]].into()));
        let ci = w.cups.iter().position(|c| c.country == "Schottland" && c.lauf.as_ref().is_some_and(|l| l.ligapokal)).unwrap();
        let cup = w.cups.swap_remove(ci);
        w.cups = vec![cup];
        w.euro_quali.clear();
        let (a, b) = (w.leagues[l].teams[0], w.leagues[l].teams[1]);
        (w, a, b)
    }
    /// Discord 29.12. (ign48ms): a draw in the group stage asked who had won in extra time or on penalties, and "in extra
    /// time" made a win of it. FL27 now plays the shoot-out for the bonus point (both ways to start it), a match without
    /// one asks only for that, and the draw stays a draw; also for a match played in the sandbox.
    #[test]
    fn remis_in_der_gruppe_nur_bonuspunkt() {
        use crate::{fl27::{doc, Spieler, Stand, GOAL}, game::{Career, Wo}, pages::{ko_frage, KoOffen}};
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (mut w, own, geg) = schottischer_ligapokal(5);
        let heute = w.day;
        for l in &mut w.leagues { l.fixtures.retain(|f| f.day != heute); }
        w.cups[0].fx.retain(|x| ![x.f.h, x.f.a].iter().any(|t| [own, geg].contains(t)));
        let i = w.cups[0].fx.len();
        assert!(i > 0, "other group matches stay open, so the next round is not drawn yet");
        w.cups[0].fx.push(crate::cups::CupFx { f: Fixture { day: heute, h: own, a: geg, hg: -1, ag: -1, zeit: 900 }, stage: 0, leg: 0, neutral: false, pens: None, et: false, remis: 0 });
        let mut c = Career::new(w, own, "Test");
        c.save_name = format!("gruppe-test-{}", std::process::id());
        let t = Some((Wo::Pokal(0), i));
        assert_eq!(c.today_match(), t);
        assert!(c.spielregeln_text().starts_with("verlaengerung=0\r\nelfmeter=1\r\n"), "{}", c.spielregeln_text());
        assert!(c.direktmatch_text().unwrap().contains("vl=0 em=1"));
        let antworten: Vec<_> = ko_frage(&c, t, "H", "A").2.into_iter().map(|x| x.1).collect();
        assert_eq!(antworten, [Some((true, true)), Some((false, true)), None], "no extra time to choose");
        // 1:1 after 90 minutes, with and without a shoot-out (4:3) in FL27
        let spiel = |id: &str, elfer: bool| {
            let seite = |k: usize, tore: u32| { let mut g = [0u32; 9]; g[2] = 1; if elfer { g[7] = tore; } vec![Spieler { platz: 9, pid: c.world.players[c.world.clubs[k].squad[9]].id, w: vec![(GOAL, g)] }] };
            doc(&Stand { s: [seite(own, 4), seite(geg, 3)] }, id.into(), c.world.clubs[own].id, c.world.clubs[geg].id, &Default::default(), None)
        };
        let (mit, ohne) = (spiel("gruppe-mit", true), spiel("gruppe-ohne", false));
        assert!(!c.fl27_ko_offen(t, &mit) && c.fl27_ko_offen(t, &ohne));
        let punkte = |c: &Career, k: usize| c.world.cup_table(0).iter().find(|r| r.club == k).map(|r| (r.pts, r.d, r.w)).unwrap();
        let pruefe = |c: &Career, heim: bool, was: &str| {
            let x = &c.world.cups[0].fx[i];
            assert_eq!((x.f.hg, x.f.ag, x.et, x.pens.is_some()), (1, 1, false, true), "{was}");
            assert_eq!((punkte(c, own), punkte(c, geg)), if heim { ((2, 1, 0), (1, 1, 0)) } else { ((1, 1, 0), (2, 1, 0)) }, "{was}");
        };
        let mut a = c.clone();
        a.apply_fl27(&mit, None).unwrap();
        assert_eq!(a.world.cups[0].fx[i].pens, Some((4, 3)));
        pruefe(&a, true, "shoot-out read from FL27");
        let mut a = c.clone();
        a.apply_fl27(&ohne, Some((false, true))).unwrap();
        pruefe(&a, false, "answered");
        let mut a = c.clone();
        let res = a.hand_ergebnis((1, 1));
        a.eigenes_buchen(KoOffen::Hand(res), Some((true, false))).1.unwrap();
        pruefe(&a, true, "by hand, an answer with extra time is no goal");
        let mut a = c.clone();
        a.own = *a.world.leagues[a.league()].teams.iter().find(|x| ![own, geg].contains(x)).unwrap();
        a.sandbox_aktiv = t;
        a.sandbox_uebernehmen(&mit, None).unwrap();
        pruefe(&a, true, "sandbox");
        // a knock-out match keeps extra time, penalties and the whole question
        c.world.cups[0].fx[i].stage = 20;
        assert!(c.spielregeln_text().starts_with("verlaengerung=1\r\nelfmeter=1\r\n") && c.direktmatch_text().unwrap().contains("vl=1 em=1"));
        assert_eq!(ko_frage(&c, t, "H", "A").2.len(), 5);
        // a group stage without the bonus point (Egypt, Israel …): 90 minutes, no question
        c.world.cups[0].fx[i].stage = 0;
        c.world.cups[0].lauf.as_mut().unwrap().ohne_vl.clear();
        assert!(c.spielregeln_text().starts_with("verlaengerung=0\r\nelfmeter=0\r\n") && c.direktmatch_text().unwrap().contains("vl=0 em=0"));
        assert!(!c.fl27_ko_offen(t, &ohne));
        let _ = std::fs::remove_dir_all(c.karriere_dir());
    }
    /// The Scottish League Cup from the groups to the final: a table for every group, its winner goes through, level
    /// matches are draws with a bonus point, knock-out ties always have a winner.
    #[test]
    fn schottischer_ligapokal_gruppen_und_ko() {
        // clubs in Europe, best runners-up that go through beside the eight winners
        for (europa, beste) in [(4, 4), (5, 3), (6, 2)] {
            let (mut w, ..) = schottischer_ligapokal(europa);
            for l in &mut w.leagues { l.fixtures.clear(); }
            for day in 0..crate::date::SEASON_DAYS { w.day = day; w.cup_day(day, usize::MAX); }
            let c = &w.cups[0];
            let tab = c.gruppen_tabellen();
            assert_eq!(tab.iter().map(|g| g.1.len()).collect::<Vec<_>>(), [5; 8], "{europa} clubs in Europe");
            // the demo world's 12 and the list's 30 clubs of the lower divisions, St Johnstone is in both
            assert_eq!(c.teams.iter().filter(|&&t| w.pokal_stufe(t) < 5).count(), 12 + 30 - 1, "no club of the four divisions is left out");
            let gruppe: Vec<_> = c.fx.iter().filter(|x| x.stage < 10).collect();
            assert_eq!(gruppe.len(), 80, "every club four matches");
            assert!(gruppe.iter().any(|x| x.pens.is_some()) && gruppe.iter().all(|x| (x.f.hg == x.f.ag) == x.pens.is_some() && !x.et));
            let rang = w.cup_table(0);
            assert_eq!(rang.iter().map(|r| r.pts as usize).sum::<usize>(), 3 * gruppe.len());
            let weiter: HashSet<usize> = c.fx.iter().filter(|x| x.stage == 20).flat_map(|x| [x.f.h, x.f.a]).collect();
            assert_eq!(weiter.len(), 16, "{europa} clubs in Europe");
            let zweite = tab.iter().map(|g| g.1.iter().filter(|t| weiter.contains(t)).count()).filter(|&n| n == 2).count();
            assert_eq!(zweite, beste, "best runners-up with {europa} clubs in Europe");
            for (n, g, ..) in &tab { assert!(weiter.contains(&rang.iter().find(|r| g.contains(&r.club)).unwrap().club), "{n}: the winner goes through"); }
            assert!(c.fx.iter().filter(|x| x.stage >= 20).all(|x| x.f.hg != x.f.ag || x.pens.is_some()));
            assert!(c.winner.is_some());
        }
    }
    /// Discord 25.12.: Carabao Cup, Premier League and FA Cup on 2, 3 and 4 March, then Champions League and Carabao Cup on
    /// 9 and 10 March: a save like that gets its days of rest when it is loaded; played matches, a league's last day and
    /// finals stay.
    #[test]
    fn ruhetage_im_maerz() {
        let mut w = crate::world::testwelt(3);
        let l = w.leagues.iter().position(|x| x.land == "England" && x.stufe == 1).unwrap();
        let t = w.leagues[l].teams.clone();
        let cup = |w: &World, k: u8, liga: bool| w.cups.iter().position(|c| c.kind == k && (k > 0 || c.country == "England" && c.lauf.as_ref().is_some_and(|x| x.ligapokal == liga && !x.trophy))).unwrap();
        let (carabao, fa, cl) = (cup(&w, 0, true), cup(&w, 0, false), cup(&w, 1, false));
        for c in w.cups.iter_mut() { c.fx.clear(); }
        let f = |day: u32, h: usize, a: usize, hg: i8| Fixture { day, h, a, hg, ag: hg, zeit: 1200 };
        w.leagues[l].fixtures = vec![f(242, t[0], t[6], 1), f(243, t[0], t[7], 1), f(245, t[0], t[1], -1), f(332, t[0], t[8], -1)];
        let x = |f: Fixture, stage: u8, leg: u8, neutral: bool| crate::cups::CupFx { f, stage, leg, neutral, pens: None, et: false, remis: 0 };
        w.cups[carabao].fx = vec![x(f(244, t[0], t[2], -1), 33, 1, false), x(f(252, t[2], t[0], -1), 33, 2, false)];
        w.cups[fa].fx = vec![x(f(246, t[0], t[3], -1), 24, 0, false), x(f(331, t[0], t[9], -1), 34, 0, true)];
        w.cups[cl].fx = vec![x(f(251, t[0], t[4], -1), 30, 1, false)];
        w.day = 231;
        assert!(w.ruhetage_schaffen(233, None) > 0);
        let tage: Vec<u32> = { let mut v: Vec<u32> = w.leagues[l].fixtures.iter().chain(w.cups.iter().flat_map(|c| c.fx.iter().map(|x| &x.f))).filter(|f| f.hg < 0 && f.day < 331).map(|f| f.day).collect(); v.sort(); v };
        assert!(tage.len() == 5 && !tage.iter().any(|d| (241..=244).contains(d)) && tage.windows(2).all(|p| p[1] > p[0] + 1), "{tage:?}");
        assert!(w.cups[carabao].fx[0].f.day < w.cups[carabao].fx[1].f.day, "the first leg first");
        assert_eq!((w.leagues[l].fixtures[0].day, w.leagues[l].fixtures[1].day), (242, 243), "played matches stay");
        assert_eq!((w.leagues[l].fixtures[3].day, w.cups[fa].fx[1].f.day), (332, 331), "the last day and the final stay");
        assert_eq!(w.ruhetage_schaffen(233, None), 0, "a second run changes nothing");
    }
    /// 27.12.: a Champions League semi-final put off from day to day was played the day before the final. In a running save
    /// it comes back before the final with days of rest, and however often the days are cleared it never slips past it.
    #[test]
    fn halbfinale_vor_dem_finale() {
        let mut w = crate::world::testwelt(3);
        let l = w.leagues.iter().position(|x| x.land == "England" && x.stufe == 1).unwrap();
        let t = w.leagues[l].teams.clone();
        let cl = w.cups.iter().position(|c| c.kind == 1).unwrap();
        for c in w.cups.iter_mut() { c.fx.clear(); }
        let f = |day: u32, h: usize, a: usize, hg: i8| Fixture { day, h, a, hg, ag: hg, zeit: 1200 };
        let x = |f: Fixture, leg: u8| crate::cups::CupFx { f, stage: 33, leg, neutral: false, pens: None, et: false, remis: 0 };
        w.leagues[l].fixtures = vec![f(321, t[0], t[6], -1), f(332, t[0], t[8], -1)];
        w.cups[cl].fx = vec![x(f(308, t[4], t[0], 1), 1), x(f(335, t[0], t[4], -1), 2)];
        w.day = 311;
        for _ in 0..4 {
            w.ruhetage_schaffen(313, None);
            let d = w.cups[cl].fx[1].f.day;
            assert!((313..=327).contains(&d), "the second leg on day {d}, the final on 329");
            let liga = w.leagues[l].fixtures[0].day;
            assert!(d.abs_diff(liga) > 1, "days {d} and {liga}");
            // the next draw puts a match next to it again
            w.leagues[l].fixtures.push(f(d + 1, t[4], t[9], -1));
        }
    }
    /// A whole season of the demo world: no club of England, Germany or Spain plays on days in a row, nobody on three.
    #[test]
    fn ruhetage_eine_saison() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut w = crate::world::testwelt(2);
        tage_spielen(&mut w, crate::date::SEASON_DAYS);
        let (_, drei, wo) = dichte(&w);
        assert!(drei == 0 && !wo.iter().any(|x| x.contains("(England") || x.contains("(Deutschland") || x.contains("(Spanien")), "{wo:#?}");
        assert!(w.cups.iter().filter(|c| c.kind <= 3).all(|c| c.winner.is_some()), "every cup ends");
    }
    /// Measures the days in a row (Discord 25.12.: Carabao Cup, Premier League and FA Cup on three days in a row):
    /// CALCIOM_WELT=<pesdb folder> (else the demo world), CALCIOM_SPIELPLAN=<spielplan.json> (else the own plan).
    #[test]
    #[ignore]
    fn spielplan_dichte_messen() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let zahl = |k: &str, n: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(n);
        let ab = zahl("CALCIOM_SEED_AB", 1);
        for seed in ab..ab + zahl("CALCIOM_SEEDS", 3) {
            let mut w = match std::env::var("CALCIOM_WELT") { Ok(p) => World::from_pesdb(std::path::Path::new(&p), seed).unwrap(), Err(_) => crate::world::testwelt(seed) };
            if let Ok(p) = std::env::var("CALCIOM_SPIELPLAN") {
                w.spielplan_setzen(&std::fs::read_to_string(p).unwrap());
                w.cups.clear();
                for l in 0..w.leagues.len() { w.make_fixtures(l); }
                w.setup_cups(None);
            }
            // a season begun before a change of the cup days, as its save keeps them: 1 before 1.8.0 (FA Cup and Carabao Cup
            // spread evenly on Tuesdays), 2 with 1.8.0 or 1.9.0 (the FA Cup on its weekends, the Carabao Cup not yet)
            let alt = zahl("CALCIOM_ALTE_TAGE", 0);
            for c in w.cups.iter_mut().filter(|c| alt > 0 && c.kind == 0 && c.country == "England") {
                let Some(l) = c.lauf.as_mut().filter(|l| !l.trophy) else { continue };
                if !l.ligapokal && alt > 1 { continue; }
                for r in l.runden.iter_mut() { r.termin.clear(); }
                c.days = if l.ligapokal { vec![24, 45, 94, 136, 164, 185, 213, 255, 290] } else { vec![24, 38, 73, 87, 115, 129, 143, 164, 178, 192, 206, 220, 248, 262, 290] };
            }
            for s in 0..zahl("CALCIOM_SAISONS", 3) {
                tage_spielen(&mut w, crate::date::SEASON_DAYS);
                let (zwei, drei, wo) = dichte(&w);
                let eng: Vec<&String> = wo.iter().filter(|x| x.contains("(England")).collect();
                println!("SEED {seed} SEASON {s}: two {zwei}, three {drei}; England two {}, three {}", eng.len(), eng.iter().filter(|x| x.contains("!!!")).count());
                for x in &wo { println!("  {x}"); }
                // the week of the report, 2 to 10 March, for the clubs in a League Cup semi-final
                for t in w.cups.iter().filter(|c| c.country == "England" && c.lauf.as_ref().is_some_and(|l| l.ligapokal)).flat_map(|c| c.fx.iter().filter(|x| x.stage == 33 && x.leg == 1).flat_map(|x| [x.f.h, x.f.a])) {
                    let mut v: Vec<(u32, String)> = w.leagues.iter().flat_map(|l| l.fixtures.iter().map(move |f| (f, l.name.clone()))).chain(w.cups.iter().flat_map(|c| c.fx.iter().map(move |x| (&x.f, format!("{} {}", c.name, x.stage))))).filter(|(f, _)| (f.h == t || f.a == t) && (206..=224).contains(&f.day)).map(|(f, n)| (f.day, n)).collect();
                    v.sort();
                    println!("  WEEK {}: {}", w.club(t).name, v.iter().map(|x| format!("{} {}", crate::date::short(0, x.0), x.1)).collect::<Vec<_>>().join(" | "));
                }
                let q = w.euro_qualify();
                w.season_honours();
                w.season += 1;
                for l in 0..w.leagues.len() { w.make_fixtures(l); }
                w.setup_cups(Some(q));
            }
        }
    }
    fn tage_spielen(w: &mut World, bis: u32) {
        for day in 0..bis {
            w.day = day;
            for l in 0..w.leagues.len() {
                for fi in 0..w.leagues[l].fixtures.len() {
                    let f = w.leagues[l].fixtures[fi];
                    if f.day == day && f.hg < 0 { let r = w.play(f.h, f.a, 0, None, None); w.apply_result(l, fi, &r); }
                }
            }
            w.cup_day(day, usize::MAX);
        }
    }
    /// Package 5: the cups of 15 countries with their own rounds in the Gigapack world: who enters where, the groups, the
    /// home right, two legs, the brackets of Greece and Russia, a winner in the final. Mexico has no cup.
    #[test]
    fn gigapack_laenderpokale() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let p = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack"); // roh
        if !crate::fl27::echte_welt(&p) { eprintln!("ÜBERSPRUNGEN: Megapack fehlt"); return; } // roh
        let mut w = World::from_pesdb(&p.join("common/etc/pesdb"), 3).unwrap();
        assert!(!w.cups.iter().any(|c| c.kind == 0 && c.country == "Mexiko"), "Mexico: no cup");
        let pokal = |w: &World, land: &str| w.cups.iter().position(|c| c.kind == 0 && c.country == land && c.lauf.as_ref().is_some_and(|l| !l.ligapokal && !l.trophy && l.runden.len() > 3)).unwrap_or_else(|| panic!("{land}: no cup"));
        // clubs entering per round (Greece: 14 clubs in this world's second tier; Europe: only the league phases in season one)
        let soll: [(&str, &[usize]); 15] = [("Griechenland", &[15, 10, 4]), ("Dänemark", &[92, 6, 6]), ("Schweden", &[64, 32]), ("Norwegen", &[128]), ("Schweiz", &[64]), ("Österreich", &[64]), ("Kroatien", &[32, 16]), ("Polen", &[20, 46, 2]), ("Tschechien", &[116, 26, 12, 4]), ("Russland", &[24, 44, 0, 18, 0, 0, 16]), ("Brasilien", &[28, 74, 4, 0, 20]), ("Argentinien", &[64]), ("USA", &[64, 32]), ("Japan", &[48, 40]), ("Saudi-Arabien", &[32])];
        let mut falsch = vec![];
        for (land, n) in soll {
            let ci = pokal(&w, land);
            let ist: Vec<usize> = w.cups[ci].lauf.as_ref().unwrap().zugang.iter().map(|z| z.len()).collect();
            println!("{land}: {} {ist:?}, days {:?}", w.cups[ci].name, w.cups[ci].days);
            // how many first-division clubs enter a round later for Europe depends on the world (packs on or off)
            if land == "Griechenland" && (ist[0], ist[1] + ist[2]) == (15, 14) || land == "Tschechien" && (ist[0], ist[1], ist[2] + ist[3]) == (116, 26, 16) { continue; }
            if ist[..n.len()] != *n || ist[n.len()..].iter().any(|&x| x > 0) { falsch.push((land, ist)); }
        }
        tage_spielen(&mut w, crate::date::SEASON_DAYS);
        for (land, _) in soll {
            let c = &w.cups[pokal(&w, land)];
            let mut st: Vec<u8> = c.fx.iter().map(|x| x.stage).collect();
            st.sort_unstable();
            st.dedup();
            println!("{land}: {:?}", st.iter().map(|&s| (c.stufe_text(s), c.fx.iter().filter(|x| x.stage == s && x.leg <= 1).count(), c.fx.iter().filter(|x| x.stage == s).map(|x| x.f.day).max().unwrap())).collect::<Vec<_>>());
            let f: Vec<_> = c.fx.iter().filter(|x| x.stage == 34).collect();
            assert!(f.len() == 1 && c.winner.is_some_and(|s| s == f[0].f.h || s == f[0].f.a), "{land}: one final and its winner");
            assert!(f[0].f.day <= 327, "{land}: the final on day {}", f[0].f.day);
            assert_eq!(f[0].neutral, !["Schweden", "Tschechien", "USA"].contains(&land), "{land}: where the final is");
        }
        let anzahl = |land: &str, st: u8| w.cups[pokal(&w, land)].fx.iter().filter(|x| x.stage == st).count();
        // Greece: 16 clubs, four matches each, places 5 to 12 in the play-offs, 1 to 4 at home in the quarter-finals
        let g = &w.cups[pokal(&w, "Griechenland")];
        let tab: Vec<usize> = w.cup_table(pokal(&w, "Griechenland")).iter().map(|r| r.club).filter(|c| g.lauf.as_ref().unwrap().gruppen[0].contains(c)).collect();
        assert_eq!((tab.len(), g.fx.iter().filter(|x| x.stage < 10).count()), (16, 32));
        assert_eq!((g.gruppen_tabellen()[0].2, g.gruppen_tabellen()[0].3), (4, 8));
        let ko: Vec<Vec<(usize, usize)>> = [22, 23].iter().map(|&s| g.fx.iter().filter(|x| x.stage == s).map(|x| (tab.iter().position(|t| *t == x.f.h).unwrap() + 1, tab.iter().position(|t| *t == x.f.a).unwrap() + 1)).collect()).collect();
        assert_eq!(ko[0], vec![(5, 12), (6, 11), (7, 10), (8, 9)]);
        assert!(ko[1].iter().map(|x| x.0).eq(1..=4) && ko[1].iter().zip([[8, 9], [7, 10], [6, 11], [5, 12]]).all(|(x, y)| y.contains(&x.1)), "{:?}", ko[1]);
        // Argentina on neutral ground, Brazil from the fifth phase on with two legs, Denmark's lower club first at home
        assert!(w.cups[pokal(&w, "Argentinien")].fx.iter().all(|x| x.neutral));
        assert_eq!((anzahl("Brasilien", 23), anzahl("Brasilien", 24), anzahl("Brasilien", 33)), (32, 16, 4));
        assert!(w.cups[pokal(&w, "Dänemark")].fx.iter().filter(|x| x.leg == 1).all(|x| w.pokal_stufe(x.f.h) >= w.pokal_stufe(x.f.a)));
        for (land, st) in [("Norwegen", 20), ("Schweiz", 20), ("Schweden", 21), ("Saudi-Arabien", 20)] { assert!(w.cups[pokal(&w, land)].fx.iter().filter(|x| x.stage == st).all(|x| w.pokal_stufe(x.f.h) >= w.pokal_stufe(x.f.a)), "{land}: the lower club at home"); }
        // Russia: the league path's four quarter-finalists and the regions' path meet in the final only
        let r = &w.cups[pokal(&w, "Russland")];
        let stufe = |s: u8| r.fx.iter().filter(move |x| x.stage == s);
        assert_eq!([30, 31, 32, 34].map(|s| stufe(s).count()), [8, 4, 2, 1]);
        assert_eq!((23..=27).map(|s| stufe(s).count()).collect::<Vec<_>>(), vec![4, 4, 2, 2, 1]);
        let fin = stufe(34).next().unwrap();
        let halb: Vec<usize> = stufe(32).flat_map(|x| [x.f.h, x.f.a]).collect();
        assert!(halb.contains(&fin.f.h) && stufe(27).any(|x| [x.f.h, x.f.a].contains(&fin.f.a)), "the winners of the two paths");
        assert!(falsch.is_empty(), "clubs entering per round: {falsch:?}");
    }
    /// The world of the Gigapack over a season and the start of the next: every league cup with its format, a winner in
    /// every cup, no club twice a day, European places only where the league cup really gives one, then the supercups.
    #[test]
    fn gigapack_ligapokale_und_supercups() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let p = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack"); // roh
        if !crate::fl27::echte_welt(&p) { eprintln!("ÜBERSPRUNGEN: Megapack fehlt"); return; } // roh
        let start = std::time::Instant::now();
        let mut w = World::from_pesdb(&p.join("common/etc/pesdb"), 3).unwrap();
        let liga = |w: &World, land: &str| w.cups.iter().position(|c| c.country == land && c.lauf.as_ref().is_some_and(|l| l.ligapokal));
        for r in pokale().iter().filter(|r| r.art == "ligapokal") {
            let ci = liga(&w, &r.land).unwrap_or_else(|| panic!("{}: no league cup", r.land));
            println!("{} ({}): {} clubs, {} amateurs, days {:?}", r.name, r.land, w.cups[ci].teams.len(), w.cups[ci].teams.iter().filter(|&&t| t >= AMA).count(), w.cups[ci].days);
        }
        let sco = liga(&w, "Schottland").unwrap();
        let gr = w.cups[sco].lauf.as_ref().unwrap().gruppen.clone();
        assert_eq!(gr.len(), 8);
        for c in w.cups.iter().filter(|c| c.kind == 0 && !c.country.is_empty()) {
            let l = |c: &crate::cups::Cup| c.lauf.as_ref().is_some_and(|l| l.ligapokal);
            assert_eq!(w.cups.iter().filter(|x| x.kind == 0 && x.country == c.country && l(x) == l(c) && x.name != "EFL Trophy").count(), 1, "{}: one national cup, one league cup", c.country);
        }
        assert!(w.cups[sco].key.ends_with("_LCUP") && liga(&w, "Wales").is_none());
        assert_eq!(gr.iter().map(|g| g.len()).collect::<Vec<_>>(), [5; 8]);
        println!("Scotland: groups {:?}", gr.iter().map(|g| g.len()).collect::<Vec<_>>());
        tage_spielen(&mut w, crate::date::SEASON_DAYS);
        println!("season played after {:?}", start.elapsed());
        for c in w.cups.iter().filter(|c| c.kind == 0) { assert!(c.winner.is_some(), "{} ({}): {:?}", c.name, c.country, c.fx.iter().map(|x| (x.stage, x.f.day, x.f.hg)).collect::<Vec<_>>()); }
        let mut seen = HashSet::new();
        for (n, f) in w.leagues.iter().flat_map(|l| l.fixtures.iter().map(move |f| (&l.name, f))).chain(w.cups.iter().flat_map(|c| c.fx.iter().map(move |x| (&c.name, &x.f)))) { assert!(seen.insert((f.h, f.day)) && seen.insert((f.a, f.day)), "{n}: a club twice on day {}", f.day); }
        // Scotland: a level group match went to penalties, the winner has a point more; sixteen in the round after
        let c = &w.cups[sco];
        let gruppe: Vec<_> = c.fx.iter().filter(|x| x.stage < 10).collect();
        assert!(gruppe.iter().all(|x| (x.f.hg == x.f.ag) == x.pens.is_some() && !x.et));
        assert_eq!(w.cup_table(sco).iter().map(|r| r.pts as usize).sum::<usize>(), 3 * gruppe.len());
        assert_eq!(c.fx.iter().filter(|x| x.stage == 20).count(), 8);
        assert!(c.fx.iter().all(|x| x.f.day <= 191), "over before the new year");
        // the winner of a league cup gets no European place of its own, only England's does
        for land in ["Schottland", "Portugal", "Nordirland", "Israel"] {
            let ci = liga(&w, land).unwrap();
            let l = (0..w.leagues.len()).find(|&l| w.leagues[l].land == land && w.leagues[l].stufe == 1).unwrap();
            let letzter = w.table(l).last().unwrap().club;
            w.cups[ci].winner = Some(letzter);
            let p = w.cups.iter().position(|c| c.country == land && c.kind == 0 && c.teams.len() > 4 && !c.lauf.as_ref().is_some_and(|l| l.ligapokal)).unwrap();
            if w.cups[p].winner != Some(letzter) { assert!(!w.euro_qualify().enthaelt(letzter), "{land}"); }
        }
        let q = w.euro_qualify();
        w.saison_archivieren();
        w.season += 1;
        for l in 0..w.leagues.len() { w.make_fixtures(l); }
        w.setup_cups(Some(q));
        let sc: Vec<_> = w.cups.iter().filter(|c| c.ist_supercup()).map(|c| (c.country.clone(), c.name.clone(), c.teams.len())).collect();
        println!("{} supercups: {sc:?}", sc.len());
        assert!(sc.len() >= 35);
        for land in ["Dänemark", "Ukraine", "Thailand", "Mexiko"] { assert!(!sc.iter().any(|x| x.0 == land), "{land}: not played"); }
        for land in ["Irak", "Georgien", "Ägypten", "Saudi-Arabien"] { assert_eq!(sc.iter().find(|x| x.0 == land).map(|x| x.2), Some(4), "{land}"); }
        // the supercups are set for day 40 and can move by up to 14 days when a club already plays (World::place)
        tage_spielen(&mut w, 55);
        // Recopa and CAF Super Cup have days of their own later in the season (kontinental.rs plays them to the end)
        for c in w.cups.iter().filter(|c| c.ist_supercup() && c.plan().is_none()) { assert!(c.winner.is_some(), "{} ({}): {:?}", c.name, c.country, c.fx.iter().map(|x| (x.stage, x.f.day, x.f.hg, x.f.ag)).collect::<Vec<_>>()); }
        println!("done after {:?}", start.elapsed());
    }
    /// 23.12.: Vicenza played the Coppa Italia twice, as the world's "LR Vicenza" and as the list's amateur club.
    #[test]
    fn kein_verein_doppelt_im_pokal() {
        let liste = amateur_liste();
        let namen: Vec<&String> = liste.land.values().flatten().map(|x| &x.0).collect();
        for n in liste.gleich.keys() { assert_eq!(namen.iter().filter(|x| **x == n).count(), 1, "{n}: listed once"); }
        for (land, v) in &liste.land { let mut da = HashSet::new(); for x in v { assert!(da.insert(norm(&x.0)), "{land}: {} twice", x.0); } }
        let doppelt = |w: &World| -> Vec<String> {
            let welt: HashSet<String> = w.clubs.iter().map(|c| norm(&c.name)).collect();
            w.amateure.iter().map(|a| a.0.name.clone()).filter(|n| welt.contains(&norm(n)) || liste.gleich.get(n).is_some_and(|v| v.iter().any(|x| welt.contains(&norm(x))))).collect()
        };
        let mut w = crate::world::testwelt(3);
        assert!(w.clubs.iter().any(|c| c.name == "LR Vicenza"));
        assert_eq!(doppelt(&w), Vec::<String>::new());
        let italien = |w: &World| w.cups.iter().position(|c| c.country == "Italien" && c.kind == 0 && c.teams.len() > 4).unwrap(); // roh
        let ci = italien(&w);
        assert_eq!(w.cups[ci].teams.len(), 44, "four clubs of the third tier");
        // a save from before: the double stays in this season's cup, which is played to its end, and is gone in the next
        let t = *w.cups[ci].teams.iter().find(|&&t| t >= AMA).unwrap();
        w.amateure[t - AMA].0.name = "Vicenza".into();
        let mut w: World = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
        assert_eq!(doppelt(&w), ["Vicenza"]);
        for day in 0..crate::date::SEASON_DAYS { w.day = day; w.cup_day(day, usize::MAX); }
        assert!(w.cups[ci].winner.is_some() && w.cups[ci].teams.contains(&t));
        let q = w.euro_qualify();
        w.season += 1;
        for l in 0..w.leagues.len() { w.make_fixtures(l); }
        w.setup_cups(Some(q));
        assert_eq!(doppelt(&w), Vec::<String>::new());
        assert_eq!(w.cups[italien(&w)].teams.len(), 44);
    }
    /// The cups of 2026/27: the Coppa with four Serie C clubs even when the world has the whole Serie C, the Turkish cup
    /// without groups (32 clubs in round 5, semi-finals over two legs), the Taça with 32 in round 4 and single semi-finals.
    #[test]
    fn pokale_2026_27() {
        let mut w = crate::world::testwelt(3);
        for (k, land, s) in [("FL_074_LEAGUE", "Portugal", 2), ("FL_112_LEAGUE", "Türkei", 2), ("FL_060_LEAGUE", "Italien", 3)] { let l = w.leagues.iter_mut().find(|l| l.key == k).unwrap(); l.land = land.into(); l.stufe = s; } // roh
        w.setup_cups(None);
        let pokal = |w: &World, land: &str| w.cups.iter().position(|c| c.kind == 0 && c.country == land && c.teams.len() > 4).unwrap();
        let (it, tr, pt) = (pokal(&w, "Italien"), pokal(&w, "Türkei"), pokal(&w, "Portugal")); // roh
        assert_eq!(w.cups[it].teams.len(), 44);
        assert_eq!(w.cups[it].teams.iter().filter(|&&t| w.pokal_stufe(t) == 3).count(), 4);
        for day in 0..crate::date::SEASON_DAYS { w.day = day; w.cup_day(day, usize::MAX); }
        // clubs per round, from the final back
        let felder = |c: &crate::cups::Cup| -> Vec<(usize, bool)> {
            let st: std::collections::BTreeSet<u8> = c.fx.iter().map(|x| x.stage).collect();
            st.iter().rev().map(|&s| (2 * c.fx.iter().filter(|x| x.stage == s && x.leg <= 1).count(), c.fx.iter().any(|x| x.stage == s && x.leg == 2))).collect()
        };
        for (ci, zwei) in [(tr, true), (pt, false)] {
            let c = &w.cups[ci];
            let f = felder(c);
            println!("{}: {f:?}", c.name);
            assert!(c.winner.is_some() && c.fx.iter().all(|x| x.stage >= 20), "{}: no groups", c.name);
            assert_eq!(f[..4], [(2, false), (4, zwei), (8, false), (16, false)], "{}", c.name);
            assert!((24..=32).contains(&f[4].0), "{}: about 32 clubs before the last 16 (some with a bye): {f:?}", c.name);
            assert!(c.fx.iter().find(|x| x.stage == 34).unwrap().neutral);
        }
    }
    /// Kai 26.12.: clubs of Hungary's first two divisions stood in round 1. They enter in round 3 with the 36 winners from
    /// below (64 clubs), the first division apart; a world without lower clubs starts there.
    #[test]
    fn magyar_kupa_nb1_ab_runde_3() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let p = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk");
        for x in ["_FL26MyWorld", "_FL26Megapack"] {
            let p = p.join(x);
            if !crate::fl27::echte_welt(&p) { eprintln!("ÜBERSPRUNGEN: {x} fehlt"); continue; } // roh
            let mut w = World::from_pesdb(&p.join("common/etc/pesdb"), 7).unwrap();
            let Some(ci) = w.cups.iter().position(|c| c.country == "Ungarn" && c.kind == 0 && c.teams.len() > 4) else { println!("{x}: no Hungarian cup"); continue };
            let zugang: Vec<usize> = w.cups[ci].lauf.as_ref().unwrap().zugang.iter().map(|z| z.len()).collect();
            tage_spielen(&mut w, crate::date::SEASON_DAYS);
            let (c, st) = (&w.cups[ci], |t: usize| w.pokal_stufe(t));
            let stufen: std::collections::BTreeSet<u8> = c.fx.iter().map(|f| f.stage).collect();
            let je: Vec<(String, usize, u32)> = stufen.iter().map(|&s| (c.stufe_text(s), c.fx.iter().filter(|f| f.stage == s).count(), c.fx.iter().filter(|f| f.stage == s).map(|f| f.f.day).min().unwrap())).collect();
            println!("{x}: {} {zugang:?} {je:?}", c.name);
            let erste = c.fx.iter().filter(|f| st(f.f.h) <= 2 || st(f.f.a) <= 2).map(|f| f.stage).min().unwrap();
            assert!(c.fx.iter().filter(|f| f.stage == erste).all(|f| st(f.f.h) > 1 || st(f.f.a) > 1), "{x}: two NB I clubs in round 3");
            assert!(c.fx.iter().filter(|f| !f.neutral).all(|f| st(f.f.h) >= st(f.f.a)), "{x}: the lower club at home");
            let mut danach: Vec<usize> = je.iter().map(|x| x.1).rev().take(5).collect();
            danach.reverse();
            assert_eq!(danach, [16, 8, 4, 2, 1], "{x}");
            if zugang[0] >= 36 { assert_eq!((erste, c.fx.iter().filter(|f| f.stage == erste).count()), (*stufen.iter().rev().nth(5).unwrap(), 32), "{x}"); }
            assert!(c.winner.is_some());
        }
    }
    /// Kai 28.12.: with the lower tiers watched only, the first two divisions stood in round 1.
    #[test]
    fn magyar_kupa_mit_zuschau_ligen() {
        let p = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack");
        if !crate::fl27::echte_welt(&p) { eprintln!("ÜBERSPRUNGEN: GigaPack fehlt"); return; } // roh
        let mut w = World::from_pesdb(&p.join("common/etc/pesdb"), 7).unwrap();
        let b: Vec<usize> = (0..w.leagues.len()).filter(|&l| w.leagues[l].land == "Ungarn" && w.leagues[l].stufe >= 3).collect();
        w.beobachten_setzen(&b);
        let c = w.cups.iter().find(|c| c.country == "Ungarn" && c.kind == 0).unwrap();
        assert!(!c.fx.is_empty() && c.fx.iter().all(|f| w.pokal_stufe(f.f.h) > 2 && w.pokal_stufe(f.f.a) > 2), "round 1 is for the clubs below");
    }
    /// 23.12.: with the fourth tier in the world (Megapack) the DFB-Pokal found no regional cup winners and had 47 clubs.
    #[test]
    fn dfb_pokal_mit_regionalliga() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let pokal = |w: &World| w.cups.iter().position(|c| c.kind == 0 && c.country == "Deutschland" && c.teams.len() > 4).unwrap(); // roh
        let mut w = crate::world::testwelt(3);
        // three other leagues as the German tiers 2 to 4; the fourth has too few clubs for the 24 regional cup winners
        let mut ligen: Vec<usize> = (0..w.leagues.len()).filter(|&l| w.leagues[l].land != "Deutschland" && w.leagues[l].teams.len() >= 8).collect(); // roh
        ligen.sort_by_key(|&l| w.leagues[l].teams.len());
        let ligen = [ligen[ligen.len() - 1], ligen[ligen.len() - 2], ligen[0]];
        for (&l, s) in ligen.iter().zip(2..) { w.leagues[l].land = "Deutschland".into(); w.leagues[l].stufe = s; } // roh
        let vierte = w.leagues[ligen[2]].teams.clone();
        for (&t, n) in vierte.iter().zip(["TSG Hoffenheim II", "SSV Jeddeloh II"]) { w.clubs[t].name = n.into(); }
        w.setup_cups(None);
        let c = &w.cups[pokal(&w)];
        let d1 = w.leagues.iter().find(|l| l.land == "Deutschland" && l.stufe == 1).unwrap().teams.len(); // roh
        assert_eq!(c.teams.len(), d1 + w.leagues[ligen[0]].teams.len() + 4 + 24);
        assert!(!c.teams.contains(&vierte[0]), "no second team");
        assert!(c.teams.contains(&vierte[1]) && c.teams.iter().any(|&t| w.ist_amateur(t)), "the fourth tier, then amateur clubs");
        let p = crate::fl27::sider().join("livecpk/_FL26Megapack/common/etc/pesdb");
        if !crate::fl27::echte_welt(&p) { return; }
        let mut w = World::from_pesdb(&p, 5).unwrap();
        let ci = pokal(&w);
        assert_eq!(w.cups[ci].teams.len(), 64);
        for n in ["TSG Hoffenheim II", "VfB Stuttgart II", "Sport-Club Freiburg II"] { assert!(!w.cups[ci].teams.iter().any(|&t| w.club(t).name == n), "{n}"); }
        for day in 0..crate::date::SEASON_DAYS { w.day = day; w.cup_day(day, usize::MAX); }
        assert!(w.cups[ci].winner.is_some());
        let mut tage = HashSet::new();
        for x in &w.cups[ci].fx { assert!(tage.insert((x.f.h, x.f.day)) && tage.insert((x.f.a, x.f.day))); }
    }
    /// Package 5: DFB-Pokal round 2 with two pots, amateurs at home up to the semi-final; KNVB Beker only in round 1; the
    /// Coupe de France with its eighth round, the club two divisions lower at home.
    #[test]
    fn pokale_heimrecht_und_toepfe() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let p = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk");
        for x in ["_FL26MyWorld", "_FL26-27-Def", "_FL26Megapack"] {
            let p = p.join(x);
            if !crate::fl27::echte_welt(&p) { eprintln!("ÜBERSPRUNGEN: {x} fehlt"); continue; } // roh
            let mut w = World::from_pesdb(&p.join("common/etc/pesdb"), 7).unwrap();
            let pokal = |w: &World, land: &str| w.cups.iter().position(|c| c.kind == 0 && c.country == land && c.lauf.as_ref().is_some_and(|l| !l.ligapokal && !l.trophy && l.runden.len() > 3)).unwrap();
            tage_spielen(&mut w, 300);
            let st = |t: usize| w.pokal_stufe(t);
            let d = &w.cups[pokal(&w, "Deutschland")];
            let r2: Vec<_> = d.fx.iter().filter(|x| x.stage == 21).collect();
            assert_eq!(r2.len(), 16, "{x}");
            let (tief, hoch) = (r2.iter().flat_map(|x| [x.f.h, x.f.a]).filter(|&t| st(t) >= 3).count(), r2.iter().filter(|x| st(x.f.h) >= 3 && st(x.f.a) < 3).count());
            assert_eq!(hoch, tief.min(32 - tief), "{x}: every club from below meets one of the first two divisions, at home");
            assert!(d.fx.iter().filter(|x| !x.neutral).all(|x| st(x.f.h) >= 3 || st(x.f.a) < 3), "{x}: DFB-Pokal, amateurs at home");
            let n = &w.cups[pokal(&w, "Niederlande")];
            let erste = n.fx.iter().map(|x| x.stage).min().unwrap();
            assert!(n.fx.iter().filter(|x| x.stage == erste).all(|x| st(x.f.h) >= 3 || st(x.f.a) < 3), "{x}: KNVB round 1");
            let f = &w.cups[pokal(&w, "Frankreich")];
            let je: Vec<usize> = (20..=25).map(|s| f.fx.iter().filter(|x| x.stage == s).count()).collect();
            println!("{x}: Coupe de France {} clubs, ties {je:?}, by tier {:?}", f.teams.len(), (1..=8).map(|s| f.teams.iter().filter(|&&t| st(t) == s).count()).collect::<Vec<_>>());
            assert_eq!((f.teams.len(), je), (110, vec![46, 32, 16, 8, 4, 2]), "{x}");
            assert!(f.fx.iter().filter(|x| x.stage == 20).all(|x| st(x.f.h) > 1 && st(x.f.a) > 1), "Ligue 1 enters in the round of 64");
            assert!(f.fx.iter().filter(|x| !x.neutral).all(|x| st(x.f.a) < st(x.f.h) + 2), "{x}: two divisions lower is at home");
            let namen: HashSet<String> = f.teams.iter().map(|&t| crate::farm::kern(&w.club(t).name)).collect();
            assert_eq!(namen.len(), f.teams.len(), "{x}: no club twice");
        }
    }
}
