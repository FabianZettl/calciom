//! The road to the finals (package 3, 23.12.2026): the qualifiers of every confederation and the knock-out rounds of the UEFA
//! Nations League, played on two match days in each international break and, where the calendar has it, in June. The stages
//! stand in assets/regeln/nationalwettbewerbe.toml ([[stufe]]); a stage is a NatTurnier (natturnier.rs) in World::nat_quali.
use crate::nationalteams::*;
use crate::natturnier::*;
use crate::world::*;
use std::collections::{HashMap, HashSet};

/// Rounds of (home, away) by place in the group. Five teams home and away: the first team is free in the first two rounds (the
/// Nations League's March matches).
const FUENF: &[&[(usize, usize)]] = &[&[(3, 1), (4, 2)], &[(1, 2), (3, 4)], &[(0, 3), (4, 1)], &[(0, 1), (2, 4)], &[(2, 0), (1, 3)], &[(0, 4), (3, 2)], &[(1, 0), (4, 3)], &[(3, 0), (2, 1)], &[(0, 2), (1, 4)], &[(4, 0), (2, 3)]];
/// Six teams of three pots: home and away with the other of the own pot, once with everyone else.
const SECHS: &[&[(usize, usize)]] = &[&[(0, 1), (2, 3), (4, 5)], &[(0, 2), (4, 1), (3, 5)], &[(3, 0), (1, 5), (2, 4)], &[(0, 4), (1, 3), (5, 2)], &[(5, 0), (2, 1), (4, 3)], &[(1, 0), (3, 2), (5, 4)]];
/// Six teams with four match days: two at home, two away, two of them against the partner of the own pot pair (CONCACAF Nations League).
const SECHS_VIER: &[&[(usize, usize)]] = &[&[(0, 1), (3, 4), (2, 5)], &[(2, 3), (4, 0), (5, 1)], &[(4, 5), (0, 3), (1, 2)], &[(1, 0), (3, 2), (5, 4)]];
/// The CONCACAF Nations League has no finals of its own: every second year from its first edition.
const CNL: &str = "concacaf_nations_league"; // roh
/// Twelve teams of three pots: six opponents, two of each pot, three times at home.
const ZWOELF: &[&[(usize, usize)]] = &[&[(7, 3), (1, 10), (2, 4), (5, 8), (11, 6), (0, 9)], &[(1, 7), (6, 5), (4, 11), (8, 0), (10, 3), (9, 2)], &[(11, 9), (3, 8), (0, 4), (7, 10), (6, 2), (5, 1)], &[(10, 8), (11, 1), (2, 0), (3, 6), (7, 9), (4, 5)], &[(5, 0), (6, 7), (9, 10), (8, 4), (1, 3), (2, 11)], &[(9, 5), (8, 11), (4, 7), (0, 1), (10, 6), (3, 2)]];
/// Stands for a team a draw does not know yet: the winner (1–4) or loser (5–8) of a Nations League quarter-final.
pub const PLATZHALTER: u16 = 60000;
/// How long before its first match a stage is drawn.
const LOSUNG_VORHER: u32 = 110;

/// The rounds of a group; an odd number of teams leaves one free in each.
pub fn spielrunden(n: usize, doppelt: bool) -> Vec<Vec<(usize, usize)>> {
    match (n, doppelt) { (5, true) => return FUENF.iter().map(|r| r.to_vec()).collect(), (6, false) => return SECHS.iter().map(|r| r.to_vec()).collect(), (12, false) => return ZWOELF.iter().map(|r| r.to_vec()).collect(), _ => {} }
    if n < 2 { return vec![]; }
    let m = n + n % 2;
    let mut v: Vec<Vec<(usize, usize)>> = (0..m - 1).map(|r| (0..m / 2).map(|i| {
        let (a, b) = if i == 0 { (m - 1, r) } else { ((r + i) % (m - 1), (r + m - 1 - i) % (m - 1)) };
        if (if i == 0 { r } else { i }) % 2 == 0 { (a, b) } else { (b, a) }
    }).filter(|&(a, b)| a < n && b < n).collect()).collect();
    if doppelt { let rueck: Vec<Vec<(usize, usize)>> = v.iter().map(|r| r.iter().map(|&(a, b)| (b, a)).collect()).collect(); v.extend(rueck); }
    v
}

/// One stage of a qualifying competition, from the rules.
pub struct Stufe {
    pub id: String, pub kz: String, pub verband: String, ab: i32, jahre: Vec<i32>, art: String, gruppen: usize, doppelt: bool, pub tordifferenz: bool, teams: usize,
    feld: Vec<String>, ohne: Vec<String>, ko: Vec<Vec<(u16, String, String)>>, beine: usize, neutral: bool, rangliste: bool,
    termine: Vec<String>, termine_jahr: HashMap<i32, Vec<String>>, fest: HashMap<i32, Vec<Vec<String>>>,
}
pub fn stufen() -> &'static Vec<Stufe> {
    static S: std::sync::OnceLock<Vec<Stufe>> = std::sync::OnceLock::new();
    S.get_or_init(|| crate::regeln::wert("nationalwettbewerbe", crate::id("stufe")).as_array().into_iter().flatten().map(|w| {
        let liste = |x: &serde_json::Value| -> Vec<String> { x.as_array().into_iter().flatten().filter_map(|x| Some(x.as_str()?.to_string())).collect() };
        let text = |k: &str| w[k].as_str().unwrap_or("").to_string();
        let zahl = |k: &str, sonst: i64| w[k].as_i64().unwrap_or(sonst);
        Stufe {
            id: text(crate::id("id")), kz: text(crate::id("kz")), verband: text(crate::id("verband")), ab: zahl(crate::id("ab"), 0) as i32, jahre: w["jahre"].as_array().into_iter().flatten().filter_map(|x| Some(x.as_i64()? as i32)).collect(),
            art: text(crate::id("art")), gruppen: zahl(crate::id("gruppen"), 1).max(1) as usize, doppelt: w["doppelt"].as_bool() == Some(true), tordifferenz: w["tordifferenz"].as_bool() == Some(true), teams: zahl(crate::id("teams"), i64::MAX) as usize,
            feld: liste(&w["feld"]), ohne: liste(&w["ohne"]),
            ko: w["ko"].as_array().into_iter().flatten().map(|r| liste(r).iter().filter_map(|x| { let t: Vec<&str> = x.split_whitespace().collect(); Some((t.first()?.parse().ok()?, t.get(1)?.to_string(), t.get(2)?.to_string())) }).collect()).collect(),
            beine: zahl(crate::id("beine"), 1) as usize, neutral: w["neutral"].as_bool() == Some(true), rangliste: w["nach_rangliste"].as_bool() == Some(true),
            termine: liste(&w["termine"]),
            termine_jahr: w.as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.strip_prefix("termine_")?.parse().ok()?, liste(v)))).collect(),
            fest: w["gruppen_fest"].as_object().into_iter().flatten().filter_map(|(j, g)| Some((j.parse().ok()?, g.as_array()?.iter().map(liste).collect()))).collect(),
        }
    }).collect())
}
impl Stufe {
    fn gilt(&self, jahr: i32) -> bool { if self.kz == CNL { jahr >= self.ab && (jahr - self.ab) % 2 == 0 } else if self.jahre.is_empty() { jahr >= self.ab } else { self.jahre.contains(&jahr) } }
    /// The match days of an edition as slots; None when one of them lies before the first season.
    pub fn slots(&self, jahr: i32) -> Option<Vec<u32>> { self.termine_jahr.get(&jahr).unwrap_or(&self.termine).iter().map(|c| slot(c, jahr)).collect() }
}
/// "-1S2" for the finals of `jahr`: season * 10 + break * 2 + match day (breaks: September, October, November, March, June).
fn slot(code: &str, jahr: i32) -> Option<u32> {
    let i = code.find(|c: char| c.is_ascii_uppercase())?;
    let f = "SONMJ".find(&code[i..i + 1])? as i32; // roh
    let saison = jahr + code[..i].parse::<i32>().ok()? - crate::date::START_YEAR - (f >= 3) as i32;
    (saison >= 0).then(|| (saison * 10 + f * 2) as u32 + code[i + 1..].parse::<u32>().unwrap_or(1) - 1)
}

impl World {
    /// The days of the June break: before the tournaments in the years of a World Cup or Euro.
    pub fn juni_fenster(&self, saison: u32) -> (u32, u32) { if (crate::date::START_YEAR + saison as i32 + 1) % 2 == 0 { (333, 339) } else { (341, 348) } }
    /// The day (season * 365 + day) of a slot: the second match day is the last but one day of the break, the first three days before.
    pub fn slot_tag(&self, slot: u32) -> u32 {
        let (saison, f) = (slot / 10, (slot % 10 / 2) as usize);
        let bis = if f == 4 { self.juni_fenster(saison).1 } else { self.echter_plan.as_ref().filter(|p| p.saison == saison).map_or(INTL_BREAKS, |p| p.pausen)[f].1 };
        crate::game::abs_day(saison, bis - 4 + slot % 2 * 3)
    }
    /// The slot whose matches are played today or tomorrow (half of the groups play a day earlier).
    fn slot_heute(&self) -> Option<(u32, bool)> {
        let heute = crate::game::abs_day(self.season, self.day);
        (0..10).map(|i| self.season * 10 + i).find_map(|s| { let t = self.slot_tag(s); (t == heute || t == heute + 1).then_some((s, t == heute)) })
    }
    fn quali(&self, id: &str) -> Option<&NatTurnier> { self.nat_quali.iter().rev().find(|t| t.stufe == id && t.fertig) }
    /// The stage a word means for an edition: of the same competition only this year's, not the one before.
    fn quali_zu(&self, id: &str, kz: &str, jahr: i32) -> Option<&NatTurnier> { self.quali(id).filter(|t| t.jahr == jahr || t.kz != kz && t.kz != CNL) }
    /// Leagues A and B of the CONCACAF Nations League: after an edition the four group winners of B change places with the
    /// last two of A's groups; the first one goes by the ranking.
    /// shortcut: no League C, as no world has more than 32 nations of the confederation; the rest stays out.
    fn cnl_ligen(&self, jahr: i32) -> (Vec<u16>, Vec<u16>) {
        let feld = self.nat_feld(crate::id("CONCACAF"), jahr);
        let vor = |id| self.quali(id).filter(|t| t.jahr == jahr - 2);
        let a: Vec<u16> = match (vor("cnl_a"), vor("cnl_b")) {
            (Some(a), Some(b)) => { let f = self.gesamtfolge(a); let bleibt = f.len().saturating_sub(4); a.frei.iter().map(|x| x.1).chain(f[..bleibt].iter().copied()).chain(self.gesamtfolge(b).into_iter().take(4)).collect() }
            _ => feld.iter().copied().take(16).collect(),
        };
        (feld.iter().copied().filter(|n| a.contains(n)).collect(), feld.iter().copied().filter(|n| !a.contains(n)).take(16).collect())
    }
    /// The nations of a confederation that may enter, best of the ranking first.
    pub fn nat_feld(&self, verband_: &str, jahr: i32) -> Vec<u16> {
        let raus = self.nat_ausgeschlossen(jahr);
        let mut v: Vec<(u16, f32)> = self.nationalteams.iter().map(|t| t.nat).filter(|n| verband(*n) == verband_ && !raus.contains(n)).map(|n| (n, self.fifa_punkte(n))).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        v.into_iter().map(|x| x.0).collect()
    }
    /// All teams of a stage across its groups: by place, then points, goal difference and goals. In groups of different sizes the
    /// results against teams below the last place of the smallest group do not count (UEFA Art. 23).
    pub fn gesamtfolge(&self, t: &NatTurnier) -> Vec<u16> {
        let klein = t.gruppen.iter().map(|g| g.len()).min().unwrap_or(0);
        let mut v: Vec<(usize, NatZeile)> = vec![];
        for g in 0..t.gruppen.len() {
            let tab = self.nat_gruppe(t, g);
            let oben: Vec<u16> = tab.iter().take(klein).map(|z| z.nat).collect();
            for (i, z) in tab.iter().enumerate() {
                let mut z = *z;
                if i < klein && tab.len() > klein {
                    z = NatZeile { nat: z.nat, ..Default::default() };
                    for x in t.gruppenspiele(g) { for (n, m, a, b) in [(x.h, x.a, x.hg, x.ag), (x.a, x.h, x.ag, x.hg)] { if n == z.nat && oben.contains(&m) && x.hg >= 0 { z.t += a; z.g += b; z.pkt += if a > b { 3 } else { (a == b) as u8 }; } } }
                }
                v.push((i, z));
            }
        }
        v.sort_by(|(i, a), (j, b)| i.cmp(j).then((b.pkt, b.t - b.g, b.t).cmp(&(a.pkt, a.t - a.g, a.t))).then(self.fifa_punkte(b.nat).total_cmp(&self.fifa_punkte(a.nat))));
        v.into_iter().map(|x| x.1.nat).collect()
    }
    fn endrunde_regel(kz: &str) -> Option<&'static serde_json::Value> { crate::regeln::wert("nationalwettbewerbe", crate::id("wettbewerb")).as_array()?.iter().find(|w| w["kuerzel"].as_str() == Some(kz)) }
    /// How many of a confederation qualify straight from the groups: its places without hosts and without the places other stages give.
    fn direkt_zahl(&self, kz: &str, vb: &str, jahr: i32) -> usize {
        let Some(w) = Self::endrunde_regel(kz) else { return 0 };
        let platz = w["startplaetze"][vb].as_u64().or(w["teams"].as_u64()).unwrap_or(0) as usize;
        let gast = self.gastgeber(kz, jahr).into_iter().filter(|n| verband(*n) == vb).count();
        let sonst: usize = w["quali"][vb].as_array().into_iter().flatten().filter_map(|x| x.as_str()).filter(|x| !x.ends_with(":direkt")).map(|x| match x.split_once(':') { // roh
            Some(("W", id)) => stufen().iter().find(|s| s.id == id).and_then(|s| s.ko.last()).map_or(0, |r| r.len()),
            Some((_, b)) => b.split_once('-').map_or(0, |(a, b)| b.parse::<usize>().unwrap_or(0) + 1 - a.parse::<usize>().unwrap_or(1)),
            None => 0,
        }).sum();
        platz.saturating_sub(gast + sonst)
    }
    /// The teams a word of the rules means (see the file); None while its stage is not finished.
    fn quali_liste(&self, wort: &str, kz: &str, vb: &str, jahr: i32) -> Option<Vec<u16>> {
        let (quelle, teil) = wort.split_once(':').unwrap_or((wort, ""));
        // a stage of another confederation (inter-confederation play-offs) counts its own direct places
        let vb = stufen().iter().find(|s| s.id == quelle).map_or(vb, |s| s.verband.as_str());
        let bereich = |v: Vec<u16>| self.bereich(v, teil, kz, vb, jahr);
        match quelle {
            "alle" => return Some(bereich(self.nat_feld(vb, jahr))),
            "nl" => return self.nl_naechste().map(|l| bereich(l.concat().into_iter().filter(|n| !self.nat_ausgeschlossen(jahr).contains(n)).collect())), // roh
            // League A's group teams and League B; the four seeds of League A, kept with its groups until the quarter-finals
            "cnl" => { let (a, b) = self.cnl_ligen(jahr); return Some(match teil { "A" => a.into_iter().skip(4).collect(), "B" => b, _ => a.into_iter().take(4).collect() }); } // roh
            "frei" => return Some(self.quali_zu(teil, kz, jahr)?.frei.iter().map(|x| x.1).collect()),
            "ohne" => { let dabei: HashSet<u16> = self.quali_zu(teil, kz, jahr)?.spiele.iter().flat_map(|x| [x.h, x.a]).collect(); return Some(self.nat_feld(vb, jahr).into_iter().filter(|n| !dabei.contains(n)).collect()); }
            "W" | "L" => {
                let t = self.quali_zu(teil, kz, jahr)?;
                let letzte = t.spiele.iter().map(|x| x.runde).max()?;
                let mut nr: Vec<u16> = t.spiele.iter().filter(|x| x.runde == letzte).map(|x| x.nr).collect();
                nr.sort(); nr.dedup();
                return Some(nr.into_iter().filter_map(|k| t.entschieden(k)).map(|e| if quelle == "W" { e.0 } else { e.1 }).filter(|n| *n > 0).collect());
            }
            _ => {}
        }
        Some(self.aus_stufe(self.quali_zu(quelle, kz, jahr)?, teil, kz, vb, jahr))
    }
    /// The part of a stage's table a word means ("direkt", "pro2", "gruppe2", "1-8", "+1-+4").
    fn aus_stufe(&self, t: &NatTurnier, teil: &str, kz: &str, vb: &str, jahr: i32) -> Vec<u16> {
        let gast = self.gastgeber(kz, jahr);
        if let Some(k) = teil.strip_prefix(crate::id("pro")).and_then(|k| k.parse::<usize>().ok()) {
            // so many of each group, a host among them
            return (0..t.gruppen.len()).flat_map(|g| { let mut z: Vec<u16> = self.nat_gruppe(t, g).iter().map(|z| z.nat).collect(); z.sort_by_key(|n| !gast.contains(n)); z.truncate(k); z }).collect();
        }
        if let Some(k) = teil.strip_prefix(crate::id("gruppe")).and_then(|k| k.parse::<usize>().ok()) { return (0..t.gruppen.len()).flat_map(|g| self.nat_gruppe(t, g).into_iter().take(k).map(|z| z.nat)).collect(); }
        let folge: Vec<u16> = self.gesamtfolge(t).into_iter().filter(|n| !gast.contains(n)).collect();
        if teil == crate::id("direkt") { return folge.into_iter().take(self.direkt_zahl(kz, vb, jahr)).collect(); }
        self.bereich(folge, teil, kz, vb, jahr)
    }
    /// "3-6" of a list; "+1" is the first place after the direct ones.
    fn bereich(&self, v: Vec<u16>, teil: &str, kz: &str, vb: &str, jahr: i32) -> Vec<u16> {
        let Some((a, b)) = teil.split_once('-') else { return v };
        let nr = |x: &str| match x.strip_prefix('+') { Some(y) => self.direkt_zahl(kz, vb, jahr) + y.parse::<usize>().unwrap_or(1), None => x.parse().unwrap_or(1) };
        v.into_iter().skip(nr(a).max(1) - 1).take(nr(b) + 1 - nr(a)).collect()
    }
    /// Who would go through from a stage as its tables stand: straight to the finals, or into the next stage.
    pub fn stufe_weiter(&self, t: &NatTurnier) -> Vec<u16> {
        let Some(s) = stufen().iter().find(|s| s.id == t.stufe).filter(|_| !t.gruppen.is_empty()) else { return vec![] };
        if s.id == "uefa_em28" { return self.gesamtfolge(t).into_iter().take(20).collect(); }
        let ende = Self::endrunde_regel(&s.kz).map(|w| w["quali"][s.verband.as_str()].as_array().into_iter().flatten().filter_map(|x| x.as_str()).collect::<Vec<_>>()).unwrap_or_default();
        let wort = |v: Vec<&'static str>| v.into_iter().find_map(|x| x.split_once(':').filter(|x| x.0 == s.id).map(|x| x.1));
        let Some(teil) = wort(ende).or_else(|| stufen().iter().filter(|x| x.verband == s.verband).find_map(|x| wort(x.feld.iter().map(|y| y.as_str()).collect()))) else { return vec![] };
        self.aus_stufe(t, teil, &s.kz, &s.verband, t.jahr)
    }
    /// Who qualified for a tournament in this confederation's stages; None when they were not played (older saves: the ranking decides).
    pub fn quali_feld(&self, kz: &str, vb: &str, jahr: i32) -> Option<Vec<u16>> {
        if !self.nat_quali.iter().any(|t| t.kz == kz && t.jahr == jahr) { return None; }
        if kz == "em" && jahr == 2028 {
            let (direkt, gast, _) = self.em28()?;
            return Some([direkt, gast, self.quali_liste("W:uefa_em28_po", kz, vb, jahr)?].concat());
        }
        let worte: Vec<&str> = Self::endrunde_regel(kz)?[crate::id("quali")][vb].as_array()?.iter().filter_map(|x| x.as_str()).collect();
        // every stage named here belongs to this edition (or, for another tournament's stage, is the last one played)
        for x in &worte { let (a, b) = x.split_once(':')?; let id = if matches!(a, "W" | "ohne") { b } else { a }; if stufen().iter().any(|s| s.id == id) { self.quali_zu(id, kz, jahr)?; } } // roh
        let mut v = vec![];
        for x in worte { for n in self.quali_liste(x, kz, vb, jahr)? { if !v.contains(&n) { v.push(n); } } }
        Some(v)
    }
    /// The qualifiers of this tournament are still being played.
    pub fn quali_laeuft(&self, kz: &str, jahr: i32) -> bool {
        let heute = crate::game::abs_day(self.season, self.day);
        self.nat_quali.iter().any(|t| t.kz == kz && t.jahr == jahr) && stufen().iter().filter(|s| s.kz == kz && s.gilt(jahr)).filter_map(|s| s.slots(jahr)).flatten().any(|x| self.slot_tag(x) >= heute)
    }
    /// Euro 2028 after the groups: the twenty direct qualifiers, the hosts on the two reserved places, and the seeds of the
    /// play-offs (Art. 16): the other runners-up, then Nations League group winners and the best of its ranking.
    fn em28(&self) -> Option<(Vec<u16>, Vec<u16>, Vec<u16>)> {
        let t = self.quali("uefa_em28")?;
        let folge = self.gesamtfolge(t);
        let direkt: Vec<u16> = folge.iter().copied().take(20).collect();
        let gast: Vec<u16> = self.gastgeber(crate::id("em"), 2028);
        let gast: Vec<u16> = folge.iter().copied().skip(20).filter(|n| gast.contains(n)).take(2).collect();
        let teams = match 4 - gast.len() { 3 => 12, _ => 8 };
        let drin: Vec<u16> = [direkt.clone(), gast.clone()].concat();
        let nl = self.nl_folge();
        let mut po: Vec<u16> = folge.iter().copied().skip(20).take((2 * t.gruppen.len()).saturating_sub(20)).collect();
        for n in nl.iter().filter(|x| x.2 == 0 && x.1 < 3).map(|x| x.0).chain(nl.iter().map(|x| x.0)).chain(folge.iter().copied()) { if !po.contains(&n) { po.push(n); } }
        po.retain(|n| !drin.contains(n) && verband(*n) == "UEFA" && folge.contains(n));
        po.truncate(teams);
        Some((direkt, gast, po))
    }
    /// The draw for the Euro 2028 qualifiers: pots by the Nations League, twelve groups of four or five. The quarter-finalists are
    /// drawn as winner and loser of their tie: a winner needs a group of four (free in June), and a group of five holds at most
    /// one team with matches in March. The hosts are kept apart.
    fn em28_losen(&mut self, feld: Vec<u16>) -> Vec<Vec<u16>> {
        let mut feld = feld;
        let nl: Vec<u16> = self.nl_folge().iter().map(|x| x.0).collect();
        if nl.len() >= 24 { feld.sort_by_key(|n| nl.iter().position(|x| x == n).unwrap_or(usize::MAX)); }
        let offen = |id: &str| -> Vec<(u16, u16)> { self.nat_quali.iter().filter(|t| t.stufe == id && t.jahr == 2027).flat_map(|t| t.spiele.iter().filter(|x| x.runde == 1 && x.bein == 1).map(|x| (x.h, x.a))).collect() };
        let (viertel, relegation) = (offen("nl_ko"), offen("nl_auf"));
        let mut belegt: HashSet<u16> = relegation.iter().flat_map(|x| [x.0, x.1]).collect();
        for (i, &(a, b)) in viertel.iter().enumerate() { for (k, n) in [(1, a), (5, b)] { if let Some(x) = feld.iter_mut().find(|x| **x == n) { *x = PLATZHALTER + k + i as u16; belegt.insert(*x); } } }
        let gast = self.gastgeber(crate::id("em"), 2028);
        // a career with some countries only has fewer nations: as many groups of four or five as they fill
        let g = (feld.len() / 4).clamp(1, 12);
        let vierer = (g * 5).saturating_sub(feld.len()).min(g);
        let mut beste: Option<(usize, Vec<Vec<u16>>)> = None;
        for _ in 0..600 {
            let mut gruppen: Vec<Vec<u16>> = vec![vec![]; g];
            let mut fehler = 0;
            for topf in feld.chunks(g) {
                let mut topf = topf.to_vec();
                self.shuffle_pub(&mut topf);
                topf.sort_by_key(|n| (*n <= PLATZHALTER || *n > PLATZHALTER + 4, !gast.contains(n) && !belegt.contains(n)));
                let letzter = topf.len() < g;
                let mut frei: Vec<usize> = if letzter { (vierer..g).collect() } else { (0..g).collect() };
                self.shuffle_pub(&mut frei);
                for n in topf {
                    let geht = |i: usize| (i < vierer || !(PLATZHALTER + 1..=PLATZHALTER + 4).contains(&n)) && !(i >= vierer && belegt.contains(&n) && gruppen[i].iter().any(|m| belegt.contains(m))) && !(gast.contains(&n) && gruppen[i].iter().any(|m| gast.contains(m)));
                    let k = frei.iter().position(|&i| geht(i)).unwrap_or_else(|| { fehler += 1; 0 });
                    let i = frei.remove(k);
                    gruppen[i].push(n);
                }
            }
            if beste.as_ref().map_or(true, |b| fehler < b.0) { beste = Some((fehler, gruppen)); }
            if fehler == 0 { break; }
        }
        let mut gruppen = beste.map(|b| b.1).unwrap_or_default();
        // the team with matches in March first: it is free in the first two rounds of a group of five
        for gr in gruppen.iter_mut().skip(vierer) { gr.sort_by_key(|n| !belegt.contains(n)); }
        gruppen
    }
    /// Draws the stages whose first match is near and whose teams are known. A stage that would already have begun is left out:
    /// a running save joins with the next cycle.
    pub fn nat_quali_anlegen(&mut self) {
        let heute = crate::game::abs_day(self.season, self.day);
        let jahr = crate::date::START_YEAR + self.season as i32;
        for s in stufen() { for j in jahr..jahr + 5 {
            if !s.gilt(j) || self.nat_quali.iter().any(|t| t.stufe == s.id && t.jahr == j) || s.kz != CNL && !endrunden().iter().any(|r| r.kz == s.kz && r.beginn(j).is_some()) { continue; }
            let Some(slots) = s.slots(j) else { continue };
            let erster = self.slot_tag(slots[0]) - 1;
            if heute >= erster || heute + LOSUNG_VORHER < erster { continue; }
            if let Some(t) = self.stufe_anlegen(s, j, &slots) { self.quali_dazu(t); }
        } }
        self.nl_ko_anlegen();
    }
    /// The two latest editions of a stage stay (tables, and who qualified from them).
    fn quali_dazu(&mut self, t: NatTurnier) {
        while self.nat_quali.iter().filter(|x| x.stufe == t.stufe).count() > 1 { let i = self.nat_quali.iter().position(|x| x.stufe == t.stufe).unwrap(); self.nat_quali.remove(i); }
        self.nat_quali.push(t);
    }
    fn stufe_anlegen(&mut self, s: &Stufe, jahr: i32, slots: &[u32]) -> Option<NatTurnier> {
        let mut t = NatTurnier { kz: s.kz.clone(), stufe: s.id.clone(), jahr, ..Default::default() };
        if let Some(f) = s.fest.get(&jahr) {
            t.gruppen = f.iter().map(|g| self.nats_von(g.iter().map(|c| c.as_str()))).filter(|g| g.len() >= 2).collect();
            if t.gruppen.len() == f.len() { self.gruppen_plan(&mut t, s.doppelt, slots); return Some(t); }
        }
        if s.id == "uefa_em28_po" {
            let (_, gast, po) = self.em28()?;
            let hs = |i: usize| po.get(i).copied();
            let n = po.len();
            if gast.is_empty() {
                // four two-legged ties, the seeded team at home in the second leg
                for i in 0..n / 2 { self.nat_duell(&mut t, 1, i as u16 + 1, (hs(n - 1 - i)?, hs(i)?), slots, true); }
            } else {
                // paths of four: 1 v 4 and 2 v 3 of each, the winner of the first semi-final at home in the final
                let wege = n / 4;
                for w in 0..wege {
                    let nr = 2 * w as u16;
                    for (k, (a, b)) in [(w, 4 * wege - 1 - w), (2 * wege - 1 - w, 2 * wege + w)].into_iter().enumerate() { self.nat_duell(&mut t, 1, nr + 1 + k as u16, (hs(a)?, hs(b)?), &slots[..1], false); }
                    t.spiele.push(NatSpiel { runde: 2, nr: 2 * wege as u16 + 1 + w as u16, von: (format!("W{}", nr + 1), format!("W{}", nr + 2)), slot: slots[1], tag: self.slot_tag(slots[1]), hg: -1, ag: -1, ..Default::default() });
                }
            }
            return Some(t);
        }
        let mut feld: Vec<u16> = vec![];
        for x in &s.feld { for n in self.quali_liste(x, &s.kz, &s.verband, jahr).or_else(|| (x == "uefa_em28").then(Vec::new))? { if !feld.contains(&n) { feld.push(n); } } }
        // a stage left out before (too few nations): nobody to take away
        for x in &s.ohne { if let Some(weg) = self.quali_liste(x, &s.kz, &s.verband, jahr) { feld.retain(|n| !weg.contains(n)); } }
        feld.truncate(s.teams.max(if s.art == "vorrunde" { feld.len() } else { 0 }));
        if s.rangliste { feld.sort_by(|a, b| self.fifa_punkte(*b).total_cmp(&self.fifa_punkte(*a))); }
        match s.art.as_str() {
            "vorrunde" => { // roh
                let k = feld.len().saturating_sub(s.teams);
                let unten = feld.split_off(feld.len().saturating_sub(2 * k));
                for i in 0..k { self.nat_duell(&mut t, 1, i as u16 + 1, (unten[2 * k - 1 - i], unten[i]), slots, true); }
                t.fertig = k == 0;
            }
            "ko" => {
                for (r, runde) in s.ko.iter().enumerate() {
                    let sl = &slots[r * s.beine..(r + 1) * s.beine];
                    for (nr, h, a) in runde {
                        let wer = |x: &String| x.strip_prefix('s').and_then(|k| k.parse::<usize>().ok()).and_then(|k| feld.get(k - 1).copied());
                        if r > 0 { t.spiele.push(NatSpiel { runde: r as u8 + 1, nr: *nr, von: (h.clone(), a.clone()), slot: sl[0], tag: self.slot_tag(sl[0]), hg: -1, ag: -1, ..Default::default() }); continue; }
                        match (wer(h), wer(a)) {
                            (Some(h), Some(a)) => self.nat_duell(&mut t, 1, *nr, (h, a), sl, s.beine == 2),
                            // a world with too few nations: the better seed goes on without a match
                            (Some(n), None) | (None, Some(n)) => t.frei.push((*nr, n)),
                            _ => return None,
                        }
                    }
                }
                for i in 0..t.spiele.len() { t.spiele[i].neutral = s.neutral; }
                t.fertig = t.spiele.is_empty();
            }
            _ => {
                feld.truncate(s.teams);
                if feld.len() < 2 { return None; }
                t.gruppen = if s.id == "uefa_em28" { self.em28_losen(feld) } else { let g = s.gruppen.min(feld.len() / 2).max(1); self.gruppen_losen(&feld, &[], g) };
                self.gruppen_plan(&mut t, s.doppelt, slots);
                if s.id == "cnl_a" { t.frei = self.quali_liste("cnl:S", &s.kz, &s.verband, jahr)?.into_iter().map(|n| (0, n)).collect(); }
            }
        }
        Some(t)
    }
    /// A tie over one or two legs (the second named team at home in the second).
    fn nat_duell(&self, t: &mut NatTurnier, runde: u8, nr: u16, (h, a): (u16, u16), slots: &[u32], zwei: bool) {
        let sp = |h, a, slot: u32, bein| NatSpiel { runde, nr, bein, h, a, slot, tag: self.slot_tag(slot), hg: -1, ag: -1, ..Default::default() };
        if zwei { t.spiele.push(sp(h, a, slots[0], 1)); t.spiele.push(sp(a, h, slots[1], 2)); } else { t.spiele.push(sp(h, a, slots[0], 0)); }
    }
    /// The matches of the groups on the slots; a smaller group starts later, so that all end together.
    fn gruppen_plan(&self, t: &mut NatTurnier, doppelt: bool, slots: &[u32]) {
        for (g, gr) in t.gruppen.iter().enumerate() {
            let r = if (gr.len(), slots.len()) == (6, 4) { SECHS_VIER.iter().map(|r| r.to_vec()).collect() } else { spielrunden(gr.len(), doppelt) };
            let (von, r) = (slots.len().saturating_sub(r.len()), r);
            for (i, runde) in r.iter().take(slots.len()).enumerate() { for &(h, a) in runde { let slot = slots[von + i]; t.spiele.push(NatSpiel { gr: g as u8, h: gr[h], a: gr[a], slot, tag: self.slot_tag(slot) - g as u32 % 2, hg: -1, ag: -1, ..Default::default() }); } }
        }
    }

    // ------------------------------------------------------------------ Nations League
    /// Every nation of the running Nations League: (nation, league, place in its group), best first; empty until all groups are played.
    pub fn nl_folge(&self) -> Vec<(u16, u8, usize)> {
        if self.nl.is_empty() || self.nl.iter().any(|g| g.spiele.iter().any(|x| x.hg < 0)) { return vec![]; }
        let mut v: Vec<(u8, usize, (u8, i16, i16), u16)> = self.nl.iter().flat_map(|g| self.nl_tabelle(g).into_iter().enumerate().map(|(i, r)| (g.liga, i, (r.7, r.5 - r.6, r.5), r.0)).collect::<Vec<_>>()).collect();
        v.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(b.2.cmp(&a.2)).then(self.fifa_punkte(b.3).total_cmp(&self.fifa_punkte(a.3))));
        v.into_iter().map(|x| (x.3, x.0, x.1)).collect()
    }
    /// The year the running edition ends in.
    fn nl_jahr(&self) -> i32 { crate::date::START_YEAR + self.nl_saison as i32 }
    /// Three leagues of 18 in groups of six (from 2028/29).
    fn nl_neu(&self) -> bool { self.nl.iter().any(|g| g.nats.len() > 4) }
    /// After the last group match: the quarter-finals and the play-offs between the leagues, two legs in March.
    fn nl_ko_anlegen(&mut self) {
        let jahr = self.nl_jahr();
        if self.nl_saison != self.season + 1 || self.season % 2 == 1 || self.nat_quali.iter().any(|t| t.stufe == "nl_ko" && t.jahr == jahr) { return; }
        let (heute, m) = (crate::game::abs_day(self.season, self.day), self.season * 10 + 6);
        if heute < self.slot_tag(m - 1) + 3 || heute >= self.slot_tag(m) - 1 { return; }
        let f = self.nl_folge();
        let von = |liga: u8, platz: std::ops::RangeInclusive<usize>| -> Vec<u16> { f.iter().filter(|x| x.1 == liga && platz.contains(&(x.2 + 1))).map(|x| x.0).collect() };
        let neu = self.nl_neu();
        let (mut sieger, mut zweite) = (von(0, 1..=1), von(0, 2..=2));
        if neu { let d = von(0, 3..=3); sieger.extend(zweite.drain(..1.min(zweite.len()))); zweite.extend(d.into_iter().take(2)); }
        if sieger.len() != 4 || zweite.len() != 4 { return; } // a world without a full League A
        // drawn until nobody meets a team of his own group
        for _ in 0..100 { self.shuffle_pub(&mut zweite); if !zweite.iter().zip(&sieger).any(|(a, b)| self.nl.iter().any(|g| g.nats.contains(a) && g.nats.contains(b))) { break; } }
        let slots = [m, m + 1];
        let mut ko = NatTurnier { kz: crate::id("nations_league").into(), stufe: "nl_ko".into(), jahr, ..Default::default() };
        for i in 0..4 { self.nat_duell(&mut ko, 1, i as u16 + 1, (zweite[i], sieger[i]), &slots, true); }
        // the final four in June on neutral ground: semi-finals, third place, final
        for (runde, nr, a, b, slot) in [(2, 5, crate::id("W1"), crate::id("W2"), m + 2), (2, 6, crate::id("W3"), crate::id("W4"), m + 2), (3, 7, crate::id("L5"), crate::id("L6"), m + 3), (3, 8, crate::id("W5"), crate::id("W6"), m + 3)] {
            ko.spiele.push(NatSpiel { runde, nr, von: (a.into(), b.into()), slot, tag: self.slot_tag(slot) - (nr == 5) as u32, neutral: true, hg: -1, ag: -1, ..Default::default() });
        }
        // the lower league first: the higher one is at home in the second leg
        let mut auf = NatTurnier { kz: crate::id("nations_league").into(), stufe: "nl_auf".into(), jahr, ..Default::default() };
        let paare: Vec<(Vec<u16>, Vec<u16>)> = if neu { vec![(von(0, 4..=5), von(1, 2..=3)), (von(1, 4..=5), von(2, 2..=3))] } else {
            let (d, v) = (von(0, 3..=3), von(0, 4..=4));
            vec![([d.into_iter().skip(2).collect::<Vec<_>>(), v.into_iter().take(2).collect()].concat(), von(1, 2..=2)), (von(1, 4..=4), von(2, 2..=2))]
        };
        let mut nr = 0;
        for (oben, mut unten) in paare { self.shuffle_pub(&mut unten); for (o, u) in oben.into_iter().zip(unten) { nr += 1; self.nat_duell(&mut auf, 1, nr, (u, o), &slots, true); } }
        self.quali_dazu(ko);
        self.quali_dazu(auf);
    }
    /// The leagues of the next edition (three of 18), each in the order of the final ranking. None until the groups are played.
    pub fn nl_naechste(&self) -> Option<Vec<Vec<u16>>> {
        let f = self.nl_folge();
        if f.is_empty() { return None; }
        let jahr = self.nl_jahr();
        let duelle = |id: &str| -> Option<Vec<(u16, u16)>> { let t = self.nat_quali.iter().find(|t| t.stufe == id && t.jahr == jahr)?; let mut nr: Vec<u16> = t.spiele.iter().filter(|x| x.runde == 1).map(|x| x.nr).collect(); nr.dedup(); nr.into_iter().map(|k| t.entschieden(k)).collect() };
        let (Some(viertel), Some(auf)) = (duelle("nl_ko"), duelle("nl_auf")) else { return Some(f.iter().map(|x| x.0).collect::<Vec<_>>().chunks(18).map(|x| x.to_vec()).collect()) };
        let platz = |n: u16| f.iter().find(|x| x.0 == n).map_or((9, 9), |x| (x.1, x.2));
        let oben: HashSet<u16> = auf.iter().map(|x| x.0).collect();
        let unten: HashSet<u16> = auf.iter().map(|x| x.1).collect();
        let neu = self.nl_neu();
        let liga = |n: u16| -> u8 {
            let (l, p) = platz(n);
            // a play-off: the winner is in the higher of the two leagues, the loser in the lower
            if oben.contains(&n) || unten.contains(&n) {
                let hoch = auf.iter().find(|x| x.0 == n || x.1 == n).map_or(l, |x| platz(x.0).0.min(platz(x.1).0));
                return (hoch + unten.contains(&n) as u8).min(2);
            }
            let letzter = if neu { 5 } else { 3 };
            match l { 0 => (p == letzter) as u8, 3 => 2, _ if p == 0 => l - 1, _ if neu && p == letzter => (l + 1).min(2), _ => l }
        };
        // the ranking inside a league: the quarter-final winners, the losers, then as it stood after the groups
        let vf = |n: u16| if viertel.iter().any(|x| x.0 == n) { 0 } else if viertel.iter().any(|x| x.1 == n) { 1 } else { 2 };
        let mut out = vec![vec![]; 3];
        let mut alle: Vec<u16> = f.iter().map(|x| x.0).collect();
        alle.sort_by_key(|&n| vf(n));
        for n in alle { out[liga(n) as usize].push(n); }
        Some(out)
    }

    // ------------------------------------------------------------------ match days
    /// Today's matches of the break: the Nations League groups, the qualifiers and knock-out ties; the others play a friendly
    /// against a neighbour in the ranking. On the last day of the break the own club hears of goals and injuries.
    pub fn nat_spieltag(&mut self, out: &mut Vec<NatMeldung>) {
        let heute = crate::game::abs_day(self.season, self.day);
        let Some((slot, haupttag)) = self.slot_heute() else { return };
        // the real plan of a season may have moved the breaks since the draw
        for i in 0..self.nat_quali.len() { let tag = self.slot_tag(slot); for x in &mut self.nat_quali[i].spiele { if x.slot == slot && x.hg < 0 && x.tag != tag && x.tag + 1 != tag { x.tag = tag; } } }
        let im_verein = if slot % 10 >= 8 { self.juni_vereine() } else { HashSet::new() };
        let mut im_einsatz: HashSet<u16> = HashSet::new();
        let nl_slot = (self.nl_saison.max(1) - 1) * 10;
        for g in 0..self.nl.len() { for s in 0..self.nl[g].spiele.len() {
            let x = self.nl[g].spiele[s].clone();
            if nl_slot + x.runde as u32 != slot || x.hg >= 0 { continue; }
            im_einsatz.extend([x.h, x.a]);
            if (g % 2 == 0) != haupttag { continue; }
            let e = self.nat_spiel(x.h, x.a, false, None, false, wichtig(), &|_| false);
            self.fenster_merken(&e);
            let y = &mut self.nl[g].spiele[s];
            (y.hg, y.ag) = (e.hg as i16, e.ag as i16);
        } }
        for i in 0..self.nat_quali.len() {
            for s in 0..self.nat_quali[i].spiele.len() {
                let x = self.nat_quali[i].spiele[s].clone();
                if x.slot != slot { continue; }
                im_einsatz.extend([x.h, x.a]);
                if x.hg >= 0 || x.tag != heute || x.h == 0 || x.a == 0 || x.h > PLATZHALTER || x.a > PLATZHALTER { continue; }
                let t = &self.nat_quali[i];
                let mut fehlt: HashSet<usize> = t.karten.iter().filter(|k| k.1.1 > 0).map(|k| *k.0).collect();
                if !im_verein.is_empty() { fehlt.extend(self.nationalteams.iter().filter(|t| t.nat == x.h || t.nat == x.a).flat_map(|t| t.kader.iter().copied()).filter(|p| im_verein.contains(&self.players[*p].team))); }
                // the second leg: how far the home side is ahead
                let ko = match x.bein { 1 => None, 2 => t.spiele.iter().find(|y| y.nr == x.nr && y.runde == x.runde && y.bein == 1).map(|y| y.ag - y.hg), _ => (x.runde > 0).then_some(0) };
                let platz3 = x.von.0.starts_with('L');
                let e = self.nat_spiel(x.h, x.a, x.neutral, ko, !platz3, wichtig(), &|p| fehlt.contains(&p));
                self.fenster_merken(&e);
                // banned after three yellow cards (UEFA) or two, and after a red one
                let grenze = if verband(x.h) == "UEFA" { 3 } else { 2 };
                let beide: Vec<usize> = self.nationalteams.iter().filter(|t| t.nat == x.h || t.nat == x.a).flat_map(|t| t.kader.iter().copied()).collect();
                let t = &mut self.nat_quali[i];
                for p in beide { if let Some(c) = t.karten.get_mut(&p) { c.1 = c.1.saturating_sub(1); } }
                for &p in e.gelb.iter().filter(|p| !e.rot.contains(p)) { let c = t.karten.entry(p).or_default(); c.0 += 1; if c.0 >= grenze { *c = (0, 1); } }
                for &p in &e.rot { t.karten.entry(p).or_default().1 = 1; }
                let sp = &mut t.spiele[s];
                (sp.hg, sp.ag, sp.vl, sp.elf, sp.tore) = (e.hg as i16, e.ag as i16, e.vl, e.elf, e.tore);
            }
            self.nat_quali_weiter(i, out);
        }
        if slot % 10 < 8 && haupttag {
            let mut frei: Vec<(u16, f32)> = self.nationalteams.iter().map(|t| t.nat).filter(|n| !im_einsatz.contains(n) && !self.im_turnier(*n)).map(|n| (n, self.nat_staerke(n))).collect();
            frei.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            // the second friendly against another neighbour
            for p in frei[(slot as usize % 2).min(frei.len())..].chunks_exact(2) { let e = self.nat_spiel(p[0].0, p[1].0, false, None, false, wichtig(), &|_| false); self.fenster_merken(&e); }
        }
        if slot % 2 == 1 && haupttag { out.push(NatMeldung::Fenster(std::mem::take(&mut self.nat_fenster))); }
    }
    /// At a tournament (or on the way to one) with its own squad.
    pub fn im_turnier(&self, nat: u16) -> bool { self.nat_turniere.iter().any(|t| !t.fertig && !t.raus.contains(&nat) && t.kader.iter().any(|k| k.0 == nat)) }
    /// Goals and injuries of a break, for the message at its end.
    fn fenster_merken(&mut self, e: &NatErgebnis) {
        for &(p, _) in &e.tore { match self.nat_fenster.iter_mut().find(|x| x.0 == p) { Some(x) => x.1 += 1, None => self.nat_fenster.push((p, 1, 0)) } }
        for &(p, t) in &e.verletzt { match self.nat_fenster.iter_mut().find(|x| x.0 == p) { Some(x) => x.2 = x.2.max(t), None => self.nat_fenster.push((p, 0, t)) } }
    }
    /// After a match day of a stage: the next round, the end; the Nations League's quarter-finals fill the places drawn for their
    /// winners and losers, its final has a winner for the history.
    fn nat_quali_weiter(&mut self, i: usize, out: &mut Vec<NatMeldung>) {
        if self.nat_quali[i].fertig { return; }
        let neu = self.nat_baum(&self.nat_quali[i], None);
        for (x, (h, a)) in self.nat_quali[i].spiele.iter_mut().zip(neu) { (x.h, x.a) = (h, a); }
        let t = &self.nat_quali[i];
        if t.stufe == "nl_ko" {
            let fest: Vec<(u16, u16)> = (1..=4).filter_map(|nr| Some((nr, t.entschieden(nr)?))).flat_map(|(nr, e)| {
                // drawn as "winner and loser of tie nr"
                [(PLATZHALTER + nr, e.0), (PLATZHALTER + 4 + nr, e.1)]
            }).collect();
            for q in self.nat_quali.iter_mut().filter(|q| q.stufe == "uefa_em28" && !q.fertig) {
                for (alt, neu) in &fest { for n in q.gruppen.iter_mut().flatten().chain(q.spiele.iter_mut().flat_map(|x| [&mut x.h, &mut x.a])) { if *n == *alt { *n = *neu; } } }
            }
        }
        let t = &mut self.nat_quali[i];
        if t.spiele.iter().any(|x| x.hg < 0) { return; }
        t.fertig = true;
        if ["nl_ko", "cnl_f"].contains(&t.stufe.as_str()) {
            if let Some((s, z)) = t.spiele.iter().map(|x| x.nr).max().and_then(|nr| t.entschieden(nr)) {
                (t.sieger, t.zweiter) = (s, z);
                let (name, jahr) = (World::endrunde_regel(&t.kz).and_then(|w| w["name"].as_str()).unwrap_or("").to_string(), t.jahr);
                self.turniere.push(Turnier { name: name.clone(), jahr, sieger: s, zweiter: z });
                out.push(NatMeldung::Titel(name, jahr, s));
            }
        }
    }
    /// Clubs with finals or play-offs in the June break: their players stay with them.
    fn juni_vereine(&self) -> HashSet<i32> {
        let (von, bis) = self.juni_fenster(self.season);
        self.leagues.iter().flat_map(|l| &l.fixtures).chain(self.cups.iter().flat_map(|c| c.fx.iter().map(|x| &x.f))).filter(|f| (von..=bis).contains(&f.day)).flat_map(|f| [f.h as i32, f.a as i32]).collect()
    }
    /// The June break: only the nations with a match name a squad (a tournament's squad stays), away until the last match day.
    pub fn nat_juni(&mut self) {
        let (von, bis) = self.juni_fenster(self.season);
        if self.day != von { return; }
        let slots = [self.season * 10 + 8, self.season * 10 + 9];
        let nats: Vec<u16> = self.nationalteams.iter().map(|t| t.nat).filter(|&n| !self.im_turnier(n) && self.nat_quali.iter().any(|t| t.spiele.iter().any(|x| slots.contains(&x.slot) && x.hg < 0 && (x.h == n || x.a == n)))).collect();
        if nats.is_empty() { return; }
        self.nominieren(&mut vec![], false, Some((&nats, 23)));
        let (von, bis) = (crate::game::abs_day(self.season, von), crate::game::abs_day(self.season, bis));
        let im_verein = self.juni_vereine();
        for p in self.nationalteams.iter().filter(|t| nats.contains(&t.nat)).flat_map(|t| t.kader.clone()).filter(|p| !im_verein.contains(&self.players[*p].team)).collect::<Vec<_>>() { self.nat_weg.insert(p, (von, bis, false)); }
    }
}
fn wichtig() -> f32 { crate::regeln::f("nationaltrainer", "pes_m.elo_fenster") }

/// The name of a stage in the interface language.
pub fn stufe_name(id: &str) -> String { let k = format!("ui.nt.stufe_{id}"); let t = crate::inhalt::t(&k); if t == k { id.to_string() } else { t.to_string() } }
/// A nation, or the place of a quarter-final still to be played ("Winner Spain/France").
pub fn nat_name(w: &World, n: u16) -> String {
    if n <= PLATZHALTER || n > PLATZHALTER + 8 { return crate::nationen::name_anzeige(w, n); }
    let nr = (n - PLATZHALTER - 1) % 4 + 1;
    let paar = w.nat_quali.iter().rev().find(|t| t.stufe == "nl_ko").and_then(|t| t.spiele.iter().find(|x| x.nr == nr)).map(|x| format!("{}/{}", crate::nationen::name_anzeige(w, x.h), crate::nationen::name_anzeige(w, x.a))).unwrap_or_default();
    crate::tf!(if n <= PLATZHALTER + 4 { "ui.nt.platz_sieger" } else { "ui.nt.platz_verlierer" }, paar)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every schedule: nobody twice on a match day, the right number of matches, home and away in balance.
    #[test]
    fn spielrunden_stimmen() {
        for (n, doppelt, je) in [(3, true, 4), (4, true, 6), (4, false, 3), (5, true, 8), (6, true, 10), (6, false, 6), (9, true, 16), (10, true, 18), (12, false, 6)] {
            let r = spielrunden(n, doppelt);
            let (mut sp, mut heim) = (vec![0; n], vec![0i32; n]);
            let mut paare: HashSet<(usize, usize)> = HashSet::new();
            for runde in &r {
                let mut da = HashSet::new();
                for &(a, b) in runde { assert!(a != b && da.insert(a) && da.insert(b), "{n}: twice in a round"); assert!(paare.insert((a, b)), "{n}: {a}-{b} twice at home"); sp[a] += 1; sp[b] += 1; heim[a] += 1; heim[b] -= 1; }
            }
            assert!(sp.iter().all(|x| *x == je), "{n} {doppelt}: {sp:?}");
            assert!(heim.iter().all(|x| x.abs() <= 1), "{n} {doppelt}: {heim:?}");
        }
        assert!(spielrunden(5, true)[..2].iter().flatten().all(|x| x.0 != 0 && x.1 != 0), "the first team is free in March");
        for (i, z) in (0..6).map(|i| (i, SECHS_VIER.iter().flat_map(|r| r.iter()).filter(|x| x.0 == i || x.1 == i).count())) { assert_eq!((z, SECHS_VIER.iter().flat_map(|r| r.iter()).filter(|x| x.0 == i).count()), (4, 2)); }
        for i in 0..12 { let topf = |k: usize| k / 4; let mut z = [0; 3]; for &(a, b) in spielrunden(12, false).iter().flatten() { if a == i { z[topf(b)] += 1; } if b == i { z[topf(a)] += 1; } } assert_eq!(z, [2, 2, 2], "team {i}"); }
    }
    /// Every stage in the rules has enough match days, and every word names a stage that exists.
    #[test]
    fn stufen_vollstaendig() {
        let ids: HashSet<&str> = stufen().iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids.len(), stufen().len());
        for s in stufen() {
            for c in s.termine.iter().chain(s.termine_jahr.values().flatten()) { assert!(slot(c, 2034).is_some(), "{}: {c}", s.id); }
            for x in s.feld.iter().chain(&s.ohne) { let (a, b) = x.split_once(':').unwrap_or((x, "")); assert!(["alle", "nl", "cnl"].contains(&a) || ids.contains(a) || ids.contains(b), "{}: {x}", s.id); }
            assert_ne!(stufe_name(&s.id), s.id, "a name for {}", s.id);
        }
        assert_eq!((slot("-1S2", 2028), slot("-1M1", 2028), slot("0M1", 2028), slot("-9S1", 2028)), (Some(11), Some(6), Some(16), None));
    }
    /// Four seasons of qualifiers and Nations League: right numbers at every step, no nation twice within two days, the finals
    /// hold exactly those who qualified.
    #[test]
    fn quali_bis_zur_wm_2030() {
        let mut w = crate::natturnier::tests::laenderwelt(7);
        // 28 nations of North America, as in the big database (leagues A and B)
        let nord: Vec<u16> = (103..160).filter(|n| verband(*n) == "CONCACAF" && !crate::nationen::name(&w, *n).is_empty()).take(28).collect();
        let mut i = 0;
        for p in w.players.iter_mut().filter(|p| verband(p.nat) == "CONCACAF" || p.id % 5 == 0) { p.nat = nord[i % nord.len()]; i += 1; }
        w.nationalteams.clear();
        w = crate::game::Career::new(w, 3, "Test").world;
        w.verletzungen = 0;
        let mut alle: HashMap<(String, i32), NatTurnier> = HashMap::new();
        let mut endrunden_: HashMap<(String, i32), NatTurnier> = HashMap::new();
        let mut spiele: HashMap<u16, HashSet<u32>> = HashMap::new();
        // the World Cup's final is on 21 July, in the season after
        for s in 0..5u32 { for d in 0..if s < 4 { crate::date::SEASON_DAYS } else { 31 } {
            (w.season, w.day) = (s, d);
            for p in w.players.iter_mut() { p.inj = p.inj.saturating_sub(1); }
            w.laenderspielfenster(d);
            w.turnier_auslosungen_tag();
            w.nat_turniere_tag();
            for t in &w.nat_quali {
                let heute = crate::game::abs_day(s, d);
                assert!(!t.spiele.iter().any(|x| x.tag < heute && x.hg < 0), "{} {}: match of day {:?} not played on {heute}", t.stufe, t.jahr, t.spiele.iter().filter(|x| x.tag < heute && x.hg < 0).map(|x| (x.tag, x.h, x.a)).next());
                alle.insert((t.stufe.clone(), t.jahr), t.clone());
            }
            for t in &w.nat_turniere { endrunden_.insert((t.kz.clone(), t.jahr), t.clone()); }
        }
            // the league phase: every group complete by March
            assert!(s == 4 || !w.nl.is_empty() && w.nl.iter().all(|g| g.spiele.iter().all(|x| x.hg >= 0)), "season {s}");
        }
        for t in alle.values().chain(endrunden_.values()) { for x in t.spiele.iter().filter(|x| x.h > 0 && x.a > 0) { for n in [x.h, x.a] { assert!(spiele.entry(n).or_default().insert(x.tag), "{n} twice on day {}", x.tag); } } }
        for (n, t) in &spiele { let mut t: Vec<u32> = t.iter().copied().collect(); t.sort(); assert!(t.windows(2).all(|x| x[1] >= x[0] + 2), "{n}: {t:?}"); }
        let mut da: Vec<_> = alle.iter().map(|(k, t)| (k.0.clone(), k.1, t.gruppen.len(), t.spiele.len(), t.fertig)).collect();
        da.sort();
        println!("{da:?}");
        for t in alle.values().filter(|t| t.jahr <= 2030) { assert!(t.fertig, "{} {} finished", t.stufe, t.jahr); assert!(t.spiele.iter().all(|x| x.h < PLATZHALTER && x.a < PLATZHALTER && x.h > 0 && x.a > 0), "{}", t.stufe); }
        // Euro 2028: twelve groups, 24 in the finals, all from the qualifiers
        let q = &alle[&("uefa_em28".to_string(), 2028)];
        assert_eq!(q.gruppen.len(), 12);
        assert!(q.gruppen.iter().all(|g| (4..=5).contains(&g.len())));
        let em = &endrunden_[&("em".to_string(), 2028)];
        let feld: HashSet<u16> = em.gruppen.iter().flatten().copied().collect();
        assert_eq!(feld.len(), 24);
        for g in 0..12 { let t = w.nat_gruppe(q, g); assert!(feld.contains(&t[0].nat), "group winner {g} at the Euro"); }
        assert!(alle.contains_key(&("uefa_em28_po".to_string(), 2028)));
        // World Cup 2030: 48, every confederation with its places (hosts included)
        let wm = &endrunden_[&("wm".to_string(), 2030)];
        let feld: HashSet<u16> = wm.gruppen.iter().flatten().copied().collect();
        assert_eq!(feld.len(), 48);
        for h in w.gastgeber("wm", 2030) { assert!(feld.contains(&h), "host {h}"); }
        for id in ["uefa_w1", "conmebol_w", "caf_w1", "fifa_w"] { assert!(alle.contains_key(&(id.to_string(), 2030)), "{id}: {da:?}"); }
        for (vb, min) in [("UEFA", 16), ("CAF", 9), ("AFC", 8), ("CONMEBOL", 6), ("CONCACAF", 6), ("OFC", 1)] { let k = feld.iter().filter(|n| verband(**n) == vb).count(); assert!((min..=min + 2).contains(&k), "{vb}: {k}"); }
        // the CONCACAF Nations League: four teams up and four down, its quarter-finalists are at the Gold Cup
        let (a27, a29) = (&alle[&("cnl_a".to_string(), 2027)], &alle[&("cnl_a".to_string(), 2029)]);
        let liga = |t: &NatTurnier| -> HashSet<u16> { t.gruppen.iter().flatten().copied().chain(t.frei.iter().map(|x| x.1)).collect() };
        assert_eq!((liga(a27).len(), liga(a29).len(), liga(a27).intersection(&liga(a29)).count()), (16, 16, 12));
        assert_eq!(w.turniere.iter().filter(|t| crate::natturnier::kz_von(&t.name) == CNL).map(|t| t.jahr).collect::<Vec<_>>(), [2027, 2029]);
        for j in [2027, 2029] { let vf = &alle[&("cnl_vf".to_string(), j)]; let gold: HashSet<u16> = endrunden_[&("gold_cup".to_string(), j)].gruppen.iter().flatten().copied().collect(); for k in 1..=4 { assert!(gold.contains(&vf.entschieden(k).unwrap().0), "{j}"); } }
        // the Nations League: a winner in 2027 and 2029, three leagues of 18 from 2028/29
        assert_eq!(w.turniere.iter().filter(|t| crate::natturnier::kz_von(&t.name) == "nations_league").map(|t| t.jahr).collect::<Vec<_>>(), [2027, 2029]);
        assert_eq!(w.nl.iter().map(|g| (g.liga, g.nats.len())).filter(|x| x.0 < 2).collect::<Vec<_>>(), [(0, 6), (0, 6), (0, 6), (1, 6), (1, 6), (1, 6)]);
    }
    /// The Euro 2028 draw with any number of nations: everybody once, groups of four or five from twelve nations on, else no
    /// group below four (careers with some countries only: it needed 48 and crashed).
    #[test]
    fn em28_mit_wenigen_nationen() {
        let mut w = crate::natturnier::tests::laenderwelt(7);
        let alle: Vec<u16> = (1..=340).filter(|&n| verband(n) == "UEFA" && !crate::nationen::name(&w, n).is_empty()).collect();
        assert!(alle.len() >= 50, "{}", alle.len());
        for k in 2..=alle.len() {
            let gruppen = w.em28_losen(alle[..k].to_vec());
            let mut da = gruppen.concat();
            da.sort();
            assert_eq!(da, alle[..k], "{k} nations: everybody once");
            assert!(gruppen.iter().all(|g| (4.min(k)..=if k < 12 { 7 } else { 5 }).contains(&g.len())), "{k} nations: {:?}", gruppen.iter().map(|g| g.len()).collect::<Vec<_>>());
        }
    }
    /// Four seasons with few nations, from a save just before the draw of the Euro qualifiers: Europe alone, Europe with a few
    /// from elsewhere, and hardly anybody. Nothing crashes, and the Euro is played with as many as there are.
    #[test]
    fn wenige_nationen_bis_2030() {
        for (europa, andere) in [(43usize, 0usize), (30, 3), (11, 2), (5, 1)] {
            let mut w = crate::natturnier::tests::laenderwelt(9);
            let von = |vb: &str, k: usize| -> Vec<u16> { (1..=340).filter(|&n| verband(n) == vb && !crate::nationen::name(&w, n).is_empty()).take(k).collect() };
            let mut nats = von("UEFA", europa);
            for vb in ["CONMEBOL", "CONCACAF", "CAF", "AFC", "OFC"] { nats.extend(von(vb, andere)); }
            for (i, p) in w.players.iter_mut().enumerate() { p.nat = nats[i % nats.len()]; }
            w.nationalteams.clear();
            w.nl.clear();
            w.nl_saison = 0;
            let mut w = crate::game::Career::new(w, 3, "Test").world;
            w.verletzungen = 0;
            let mut em = None;
            for s in 0..4u32 { for d in 0..crate::date::SEASON_DAYS {
                (w.season, w.day) = (s, d);
                if (s, d) == (0, 100) { assert!(!w.nat_quali.iter().any(|t| t.stufe == "uefa_em28")); w = serde_json::from_value(serde_json::to_value(&w).unwrap()).unwrap(); }
                for p in w.players.iter_mut() { p.inj = p.inj.saturating_sub(1); }
                w.laenderspielfenster(d);
                w.turnier_auslosungen_tag();
                w.nat_turniere_tag();
                em = em.or_else(|| w.nat_turniere.iter().find(|t| t.kz == "em" && t.fertig).cloned());
            } }
            let da = w.nationalteams.iter().filter(|t| verband(t.nat) == "UEFA").count();
            assert!(da >= europa.min(40), "{da} of {europa} nations have a team");
            let em = em.unwrap_or_else(|| panic!("{europa} nations: no Euro 2028")); // roh
            assert_eq!((em.jahr, em.gruppen.concat().len()), (2028, 24.min(da / 4 * 4)));
            assert!(em.sieger > 0);
        }
    }
    /// A save from before joins with the next cycle: what has begun is left to the ranking, and the finals are still full.
    #[test]
    fn alter_spielstand_quali() {
        let mut w = crate::natturnier::tests::laenderwelt(8);
        (w.season, w.day) = (1, 91);
        let mut v = serde_json::to_value(&w).unwrap();
        for k in ["nat_quali", "nat_fenster", "nat_turniere", "nat_weg"] { v.as_object_mut().unwrap().remove(k); }
        let mut w: World = serde_json::from_value(v).unwrap();
        for d in 365 + 91..2 * 365 + 31 { (w.season, w.day) = (d / 365, d % 365); w.laenderspielfenster(w.day); w.turnier_auslosungen_tag(); w.nat_turniere_tag(); }
        assert!(!w.nat_quali.iter().any(|t| t.stufe == "uefa_em28"), "its first matches are over");
        let em = w.nat_turniere.iter().find(|t| t.kz == "em").unwrap();
        assert_eq!((em.fertig, em.gruppen.iter().flatten().count()), (true, 24));
    }
}
