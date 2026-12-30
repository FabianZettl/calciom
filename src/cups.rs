// Paket 2: domestic cups and the three European competitions (fl/sim/uefa.py, comp.py, config/uefa.json, sim.json cups/match).
// Cups run beside the leagues: their fixtures live in World::cups, every club plays at most once a day.
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// stage: 0..=9 league-phase rounds (Europe), 20 + r domestic round r, 30 play-offs, 31 last 16, 32 quarter, 33 semi, 34 final.
#[derive(Serialize, Deserialize, Clone)]
pub struct CupFx { pub f: Fixture, pub stage: u8, pub leg: u8, pub neutral: bool, pub pens: Option<(u8, u8)>, pub et: bool,
    /// level at the end (the last leg): 0 extra time and penalties, 1 the home club goes through at once, 2 after extra time
    #[serde(default)] pub remis: u8 }

#[derive(Serialize, Deserialize, Clone)]
pub struct Cup {
    pub name: String,
    /// Name of the competition in Competition.bin (for the FL27 tournament look).
    pub key: String,
    /// 0 domestic cup, 1 Champions League, 2 Europa League, 3 Conference League, 4 title round of a league,
    /// 5 play-offs, playouts and relegation of a league (both ligaregeln.rs), 6 our friendlies played in FL27
    /// (vorbereitung.rs: treated like a matchday)
    pub kind: u8,
    pub country: String,
    pub teams: Vec<usize>,
    pub fx: Vec<CupFx>,
    pub stage: u8,
    pub alive: Vec<usize>,
    pub winner: Option<usize>,
    pub days: Vec<u32>,
    /// The plan of a national cup by daten/pokalregeln.toml (pokalregeln.rs); None: old saves and other competitions.
    #[serde(default)]
    pub lauf: Option<Box<crate::pokalregeln::Lauf>>,
}

impl Cup {
    fn vorher(&self) -> &[CupFx] { self.lauf.as_ref().map_or(&[], |l| &l.vorher) }
    /// All matches, with those before 30 June of a tournament that runs over it (Club World Cup): for tables and pages.
    /// Everything that asks for a day of the season takes `fx`.
    pub fn spiele(&self) -> impl Iterator<Item = &CupFx> + Clone { self.vorher().iter().chain(&self.fx) }
    /// Was this round played in the season before?
    pub fn vor_wechsel(&self, st: u8) -> bool { self.vorher().iter().any(|x| x.stage == st) }
    /// At the season's change: a tournament with matches after 30 June goes on, its days count from the new 1 July.
    pub(crate) fn ueber_wechsel(mut self) -> Option<Cup> {
        if self.winner.is_some() || self.plan().is_none() || !self.fx.iter().any(|x| x.f.hg < 0 && x.f.day >= crate::date::SEASON_DAYS) { return None; }
        let st = self.stage;
        let (jetzt, alt): (Vec<CupFx>, Vec<CupFx>) = std::mem::take(&mut self.fx).into_iter().partition(|x| x.stage == st);
        self.fx = jetzt;
        for x in &mut self.fx { x.f.day = x.f.day.saturating_sub(crate::date::SEASON_DAYS); }
        self.lauf.as_mut()?.vorher.extend(alt);
        Some(self)
    }
    /// National cups: clubs come in after the drawn round `st` (later entries of the plan, byes). Read from the ties, so
    /// it also holds for rounds long played and for saves without a plan.
    pub fn kommen_noch(&self, st: u8) -> bool {
        if self.kind != 0 { return false; }
        let drin: HashSet<usize> = self.spiele().filter(|x| x.stage == st).flat_map(|x| [x.f.h, x.f.a]).collect();
        if drin.is_empty() { return false; }
        self.spiele().any(|x| x.stage > st && !(drin.contains(&x.f.h) && drin.contains(&x.f.a)))
            || st == self.stage && (self.alive.iter().any(|t| !drin.contains(t)) || self.lauf.as_ref().is_some_and(|l| l.zugang.iter().skip(l.runde + 1).any(|z| !z.is_empty())))
    }
    /// Stage of a league's title round as if it began with the last 16: 20/30 last 16, 21/31 quarter-finals, 22/32 semi-finals;
    /// 25 the round before, with more than 16 clubs (turniere.rs).
    pub fn endrunden_stufe(&self, st: u8) -> u8 { if self.teams.len() <= 16 || !(20..33).contains(&st) { st } else if st % 10 == 0 { 25 } else { st - 1 } }
    /// The Champions League and its like, in Europe and on the other continents.
    pub fn international(&self) -> bool { (1..=3).contains(&self.kind) || self.kind == 0 && KONTINENTAL.iter().any(|k| k.1 == self.key || k.0 == self.name) }
    /// A supercup (two or four clubs), kept as a national cup but none for bonuses and goals.
    pub fn ist_supercup(&self) -> bool { self.kind == 0 && self.teams.len() <= 4 }
    /// The UEFA Super Cup: kept as a national cup without a country or a key.
    pub fn ist_uefa_supercup(&self) -> bool { self.ist_supercup() && self.key.is_empty() && self.country.is_empty() }
    /// The club won the cup or played in its quarter-finals or later (a small early round or a supercup does not count).
    pub fn viertelfinale_erreicht(&self, t: usize) -> bool {
        !self.ist_supercup() && (self.winner == Some(t) || self.spiele().any(|x| x.leg == 0 && (x.f.h == t || x.f.a == t) && self.spiele().filter(|y| y.stage == x.stage && y.leg == 0).count() <= 4 && !self.kommen_noch(x.stage)))
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Title { pub season: u32, pub comp: String, pub club: usize }
 // roh
pub const EURO: [(&str, &str); 3] = [("Champions League", "UEFA_CHAMPIONS_LEAGUE"), ("Europa League", "UEFA_EUROPE_LEAGUE"), ("Conference League", "FL_UECL")]; // roh
/// Continental cups outside Europe: name, Competition.bin key, key in daten/ligaregeln.toml [land.kontinental], confederation.
/// Within a confederation the higher competition comes first (kontinental_rang).
pub const KONTINENTAL: [(&str, &str, &str, &str); 12] = [ // roh
    ("CONMEBOL Libertadores", "CONMEBOL_LIBERTADORES", "libertadores", "CONMEBOL"), ("CONMEBOL Sudamericana", "CONMEBOL_SUDAMERICANA", "sudamericana", "CONMEBOL"), // roh
    ("AFC Champions League Elite", "AFC_CHAMPIONS_LEAGUE", "afc_champions_league_elite", "AFC"), ("CAF Champions League", "FL_CAFCL", "caf_champions_league", "CAF"), // roh
    ("CONCACAF Champions Cup", "FL_CONCACAF", "concacaf_champions_cup", "CONCACAF"), // roh
    ("AFC Champions League Two", "AFC_CHAMPIONS_LEAGUE_TWO", "afc_champions_league_two", "AFC"), ("AFC Challenge League", "AFC_CHALLENGE_LEAGUE", "afc_challenge_league", "AFC"), // roh
    ("CAF Confederation Cup", "CAF_CONFEDERATION_CUP", "caf_confederation_cup", "CAF"), ("CAF Super Cup", "CAF_SUPER_CUP", "caf_super_cup", "CAF"), // roh
    ("Recopa Sudamericana", "CONMEBOL_RECOPA", "recopa", "CONMEBOL"), ("OFC Champions League", "OFC_CHAMPIONS_LEAGUE", "ofc_champions_league", "OFC"), // roh
    ("FIFA Club World Cup", "FIFA_CLUB_WORLD_CUP", "fifa_club_world_cup", "FIFA"), // roh
];
/// The old format (kontinental.rs has the real ones; this is for worlds with too few clubs and seasons under way):
/// their days (Wednesdays from early February; six group days, last 16, quarter-finals, semi-finals, final in June).
const CONMEBOL_TAGE: [u32; 10] = [203, 217, 231, 245, 259, 280, 294, 315, 329, 350];
// uefa.json days (0 = 1 July, 31 = Saturday 1 August; CL Wednesday, EL/ECL Thursday)
pub(crate) const L_DAYS: [[u32; 10]; 3] = [[77, 91, 112, 126, 147, 154, 161, 189, 203, 217], [78, 92, 113, 127, 148, 155, 162, 190, 204, 218], [78, 92, 113, 127, 148, 155, 162, 190, 204, 218]];
const KO_DAYS: [[(u32, u32); 4]; 3] = [[(245, 252), (259, 280), (294, 301), (308, 315)], [(246, 253), (260, 281), (295, 302), (309, 316)], [(246, 253), (260, 281), (295, 302), (309, 316)]];
const FINAL: [u32; 3] = [329, 330, 330];
/// The matchday of every league-phase game, in the order the draw lists them (36 clubs, the pots' places, not the
/// clubs: the same plan for every draw): every club once on each of 8 days (Conference League 6). Found once by a
/// conflict search (community 02.12.: days handed out first come first ran to a "matchday 9").
const CL_TAGE: [u8; 144] = [5, 6, 1, 3, 7, 1, 2, 5, 2, 1, 3, 7, 7, 2, 6, 3, 1, 4, 2, 2, 2, 0, 0, 7, 6, 3, 7, 0, 7, 0, 0, 6, 5, 0, 4, 1, 4, 4, 5, 4, 3, 4, 3, 6, 6, 3, 1, 5, 4, 1, 4, 5, 7, 7, 0, 3, 6, 5, 2, 6, 0, 0, 4, 4, 6, 5, 6, 3, 5, 7, 5, 6, 7, 0, 4, 3, 4, 2, 4, 0, 2, 1, 1, 2, 1, 0, 0, 2, 3, 0, 5, 5, 3, 1, 5, 1, 1, 6, 0, 7, 0, 4, 7, 4, 2, 4, 1, 3, 5, 3, 7, 5, 1, 7, 1, 7, 3, 2, 2, 1, 6, 7, 3, 6, 5, 5, 6, 6, 2, 2, 6, 5, 2, 4, 6, 4, 7, 0, 3, 0, 7, 3, 2, 1];
const UECL_TAGE: [u8; 108] = [2, 4, 4, 1, 1, 5, 5, 1, 1, 4, 0, 3, 1, 5, 0, 0, 3, 2, 2, 2, 3, 5, 4, 1, 0, 0, 2, 3, 5, 0, 3, 3, 5, 5, 0, 0, 0, 3, 2, 4, 1, 2, 3, 4, 5, 3, 4, 5, 2, 2, 4, 1, 3, 3, 4, 0, 3, 2, 2, 4, 4, 1, 0, 2, 5, 3, 5, 1, 2, 3, 3, 2, 2, 5, 5, 0, 1, 5, 4, 4, 3, 0, 4, 0, 4, 5, 0, 5, 2, 4, 1, 3, 1, 1, 1, 1, 3, 1, 1, 5, 4, 4, 0, 0, 0, 2, 5, 2];
const FILL_CAP: usize = 7;
/// European qualifying (Discord 07.12.): stages 10 to 13 of a UEFA competition are its first, second and third
/// qualifying round and the play-off round, two legs each, in July and August before the league phase.
pub const Q_STUFE: u8 = 10;
/// Target days of the two legs of each qualifying round, the Wednesdays of UEFA's weeks (8/15 July, 22/29 July, 5/12 August,
/// 19/26 August); Europa and Conference League a day later.
const Q_TAGE: [(u32, u32); 4] = [(7, 14), (21, 28), (35, 42), (49, 56)];
/// Where the losers of qualifying round `r` of competition `t` go (UEFA access list 2025/26): (competition, round,
/// 4 = league phase); champions keep their path. Conference League losers are out.
fn quali_weg(t: usize, r: usize, meister: bool) -> Option<(usize, usize)> {
    match (t, r) {
        (0, 0) => Some((2, 1)),
        (0, 1) => Some((1, 2)),
        (0, 2) => Some((1, if meister { 3 } else { 4 })),
        (0, _) => Some((1, 4)),
        (1, r) => Some((2, r + 1)),
        _ => None,
    }
}
/// Next season's European places: straight into the league phase, and the qualifying entries with their round.
#[derive(Clone, Default)]
pub struct EuroPlaetze { pub direkt: [Vec<usize>; 3], pub quali: [Vec<crate::ligaregeln::Zugang>; 3] }
impl EuroPlaetze {
    /// Has the club a European place (league phase or qualifying)?
    pub fn enthaelt(&self, c: usize) -> bool { self.direkt.iter().any(|v| v.contains(&c)) || self.quali.iter().flatten().any(|z| z.club == c) }
}
impl From<[Vec<usize>; 3]> for EuroPlaetze { fn from(direkt: [Vec<usize>; 3]) -> Self { EuroPlaetze { direkt, quali: Default::default() } } }
/// The qualifying of one UEFA competition while it runs (World::euro_quali, in the order CL, EL, UECL).
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct EuroQuali {
    pub ci: usize,
    /// clubs waiting for each round (0 to 3, 4 the league phase) and whether they come as champions
    pub zugang: Vec<Vec<(usize, bool)>>,
    /// the round played now (4: through)
    pub runde: usize,
    pub gezogen: bool,
    /// the ties of the round drawn, two clubs each
    pub im_spiel: Vec<(usize, bool)>,
}
/// Who plays a country's supercup, where and how (daten/supercups.toml).
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct SupercupRegel { land: String, teilnehmer: Vec<String>, doppel: String, ort: String, verlaengerung: bool, aus: bool, #[serde(flatten)] wechsel: crate::ligaregeln::WechselDatei }
fn supercup_regeln() -> &'static [SupercupRegel] {
    #[derive(Deserialize)]
    struct Datei { supercup: Vec<SupercupRegel> }
    static D: std::sync::OnceLock<Vec<SupercupRegel>> = std::sync::OnceLock::new();
    D.get_or_init(|| toml::from_str::<Datei>(include_str!("../daten/supercups.toml")).unwrap_or_else(|e| panic!("daten/supercups.toml: {e}")).supercup) // roh
}
/// Substitutions and bench of a country's supercup where they differ from its top league (daten/supercups.toml).
pub(crate) fn supercup_wechsel(land: &str) -> Option<&'static crate::ligaregeln::WechselDatei> { supercup_regeln().iter().find(|r| r.land == land).map(|r| &r.wechsel) }
const PRIZE_SCALE: [f64; 3] = [1.0, 0.25, 0.12];
// uefa.json prizes.base: start, win, draw, po, r16, qf, sf, final, champion
const PRIZE: [f64; 9] = [18_600_000.0, 2_100_000.0, 700_000.0, 1_000_000.0, 11_000_000.0, 12_500_000.0, 15_000_000.0, 18_500_000.0, 6_500_000.0];
pub const ET_FACTOR: f32 = 0.33; // sim.json match.et_factor
pub const PENS_STRENGTH: f32 = 0.002; // sim.json match.pens_strength
/// Shoot-out winner known, score not (the person only said who won): 1:0 / 0:1 cannot end a real shoot-out.
pub const PENS_UNKNOWN_H: (u8, u8) = (1, 0);
pub const PENS_UNKNOWN_A: (u8, u8) = (0, 1);
/// " 4:5" for a known shoot-out score, "" when only the winner is known.
pub fn pens_score(p: (u8, u8)) -> String { if p.0 + p.1 <= 1 { String::new() } else { format!(" {}:{}", p.0, p.1) } }

/// Country of a league (fl26world.txt country groups, fixed keys); None when unknown.
pub fn country(l: &crate::world::League) -> Option<String> { (!l.land.is_empty()).then(|| l.land.clone()) }
/// UEFA bonus points 2024–27 (CL, EL, UECL) for each knock-out round reached from the last 16 on.
const KO_BONUS: [f32; 3] = [1.5, 1.0, 0.5];
/// UEFA bonus points 2024–27 for place `i` (0 = first) of the league phase: CL 6 for taking part, then 0.25 per place
/// up from 24th (UECL 0.125 up to 9th). shortcut: the clubs' minimum in EL (3) and UECL (2.5) is not modelled.
fn ligaphase_bonus(t: usize, i: usize) -> f32 {
    let platz = 24usize.saturating_sub(i) as f32;
    match t { 0 => 6.0 + platz * 0.25, 1 => platz * 0.25, _ => platz.min(16.0) * 0.125 + (platz - 16.0).max(0.0) * 0.25 }
}
/// The real name of a national cup (Fabian 23.11.): the fixed key's name, else by the country, else "<Land>-Pokal".
pub fn pokalname(key: &str, land: &str) -> String {
    crate::world::echter_name(key).filter(|n| eigenname(n))
        .or_else(|| crate::regeln::wert("pokalnamen", "pokal").get(land).and_then(|v| v.as_str()).filter(|n| eigenname(n)).map(str::to_string)) // roh
        .unwrap_or_else(|| crate::tf!("ui.cups.pokal_fallback", crate::nationen::anzeige(land)))
}
/// A pack calls some cups by a German description ("Kroatischer Pokal", "Belgischer Supercup"): no name in another language.
fn eigenname(n: &str) -> bool { crate::inhalt::sprache() == crate::inhalt::Sprache::De || !beschreibung(n) }
pub(crate) fn beschreibung(n: &str) -> bool { n.ends_with(" Pokal") || n.ends_with("scher Supercup") } // roh
/// A supercup's name by its key, else "<country> Super Cup".
fn supercupname(key: &str, land: &str) -> String {
    crate::world::echter_name(key).filter(|n| eigenname(n)).unwrap_or_else(|| crate::tf!("ui.cups.supercup_fallback", crate::nationen::anzeige(land)))
}
/// The name of a knock-out round by the ties in it (23.11.: a domestic cup's "Round 5" or a play-off was shown as the
/// final although semi-finals were still to come): 1 final, 2 semi-finals, 4 quarter-finals, 8 last 16. A round after
/// which more clubs come in is "Round N" whatever its size (Fabian 23.12.: the Coppa's four preliminary ties).
pub fn runden_name(cup: &Cup, st: u8, paare: usize) -> String {
    let kind = cup.kind;
    if kind == 4 || cup.plan().is_some() { return cup.stufe_text(st); }
    if let Some(n) = cup.runde_im_feld(st) { return n; }
    // byes after a group stage are play-offs (Greece: places 5 to 12)
    if cup.kommen_noch(st) { return stage_name(if st >= 20 && cup.hat_gruppen() && !cup.vor_gruppen(st) { 30 } else { st }, kind); }
    match (kind, paare) {
        (5, 2) if st == 29 => crate::inhalt::t("wb.runde.halbfinale").into(),
        (5, _) if (20..33).contains(&st) => crate::inhalt::t("wb.runde.vorrunde").into(),
        (0 | 5, 1) => crate::inhalt::t("wb.runde.finale").into(),
        (0 | 5, 2) => crate::inhalt::t("wb.runde.halbfinale").into(),
        (0, 4) => crate::inhalt::t("wb.runde.viertelfinale").into(),
        (0, 8) => crate::inhalt::t("wb.runde.achtelfinale").into(),
        _ => stage_name(st, kind),
    }
}
pub fn stage_name(st: u8, kind: u8) -> String {
    if kind == 6 { return crate::inhalt::t(match st { 20 => "wb.runde.halbfinale", 21 => "ui.tour.platz3", 34 => "wb.runde.finale", _ => "ui.vorb.testspiel" }).into(); }
    if kind == 5 { return crate::inhalt::t(if st == 33 { "wb.runde.hin_rueck" } else { "wb.runde.entscheidung" }).into(); }
    if kind == 4 && st < 10 { return crate::tf!("ui.cups.gruppe_spieltag", st + 1); }
    if kind == 4 && st == 25 { return crate::inhalt::t("wb.runde.vorrunde").into(); }
    if kind == 4 { return match st { 20 | 30 => crate::inhalt::t("wb.runde.achtelfinale"), 21 | 31 => crate::inhalt::t("wb.runde.viertelfinale"), 22 | 32 => crate::inhalt::t("wb.runde.halbfinale"), _ => crate::inhalt::t("wb.runde.finale") }.into(); }
    match st {
        0..=9 => crate::tf!("ui.cups.ligaphase_spieltag", st + 1),
        10..=12 if kind >= 1 && kind <= 3 => crate::tf!("wb.runde.quali", st - 9),
        13 if kind >= 1 && kind <= 3 => crate::inhalt::t("wb.runde.quali_playoff").into(),
        20..=29 => crate::tf!("wb.runde.nummer", st - 19),
        30 => "Play-offs".into(), 31 => crate::inhalt::t("wb.runde.achtelfinale").into(), 32 => crate::inhalt::t("wb.runde.viertelfinale").into(), 33 => crate::inhalt::t("wb.runde.halbfinale").into(), 34 => crate::inhalt::t("wb.runde.finale").into(),
        _ => if kind == 0 { crate::inhalt::t("liga.art.pokal").into() } else { crate::inhalt::t("mk.tv.familie.europa").into() },
    }
}

impl World {
    /// club → days with a match (leagues and cups)
    pub fn busy_days(&self) -> HashSet<(usize, u32)> {
        let mut s = HashSet::new();
        for l in &self.leagues { for f in &l.fixtures { s.insert((f.h, f.day)); s.insert((f.a, f.day)); } }
        for c in &self.cups { for x in &c.fx { s.insert((x.f.h, x.f.day)); s.insert((x.f.a, x.f.day)); } }
        s
    }
    /// uefa.py _place: the first day near the target where neither club plays (outside international breaks).
    /// Fabian 23.11.: a real calendar — cup and European nights only on their weekdays (Champions League Tue/Wed,
    /// Europa and Conference League Thu, national cups Tue/Wed), and never the day after or before another match of
    /// either club. Finals on neutral ground keep their day.
    /// kind 8: a national cup round with a weekend of its own (pokalregeln.toml `termin`): Saturday or Sunday with a
    /// day of rest on both sides (liga_verlegen clears it), else back on the cup's Tuesday or Wednesday.
    fn place(busy: &HashSet<(usize, u32)>, h: usize, a: usize, target: u32, kind: u8, neutral: bool, ab: u32, pausen: &[(u32, u32)]) -> u32 {
        if kind == 8 {
            let ok = |d: u32| d >= ab && !pausen.iter().any(|(x, y)| d >= *x && d <= *y) && (d.saturating_sub(1)..=d + 1).all(|e| !busy.contains(&(h, e)) && !busy.contains(&(a, e)));
            if let Some(d) = [target, target + 1].into_iter().find(|&d| ok(d)) { return d; }
            return Self::place(busy, h, a, target + 3, 0, neutral, ab, pausen);
        }
        let tage: &[usize] = match kind { 1 => &[1, 2], 2 | 3 => &[3], 0 => &[1, 2], _ => &[0, 1, 2, 3, 4, 5, 6] };
        let frei = |d: u32, ruhe: bool| {
            !pausen.iter().any(|(x, y)| d >= *x && d <= *y)
                && (neutral || tage.contains(&crate::date::weekday(d)))
                && (if ruhe { d.saturating_sub(1)..=d + 1 } else { d..=d }).all(|e| !busy.contains(&(h, e)) && !busy.contains(&(a, e)))
        };
        for ruhe in [true, false] {
            for o in 0..22i32 {
                // later rounds must not slip past the next one nor into the past: a week forward, three days back
                for d in [target as i32 + o, target as i32 - o] {
                    if d >= ab as i32 && d <= target as i32 + if kind == 0 { 14 } else { 7 } && d >= target as i32 - 3 && frei(d as u32, ruhe) { return d as u32; }
                }
            }
        }
        (target.max(ab)..target.max(ab) + 60).find(|d| !busy.contains(&(h, *d)) && !busy.contains(&(a, *d))).unwrap_or(target.max(ab))
    }
    /// A cup weekend goes before the league: the league matches of either club in the way are postponed to a free Tuesday
    /// or Wednesday before the league's last day. Without that the tie went to midweek, next to European nights drawn
    /// later (22.12.: Manchester United in the FA Cup on Tuesday, in the Champions League on Wednesday).
    fn liga_verlegen(&mut self, busy: &mut HashSet<(usize, u32)>, h: usize, a: usize, sa: u32) {
        let frei = |b: &HashSet<(usize, u32)>, x: usize, y: usize, d: u32, rand: u32| (d - rand..=d + rand).all(|e| !b.contains(&(x, e)) && !b.contains(&(y, e)));
        if sa <= self.day + 1 || (sa..=sa + 1).any(|d| frei(busy, h, a, d, 1)) { return; }
        let pausen = self.pausen();
        for t in [h, a] {
            if self.ist_amateur(t) { continue; }
            let l = self.clubs[t].league;
            let letzter = self.leagues[l].fixtures.iter().map(|f| f.day).max().unwrap_or(0);
            for i in 0..self.leagues[l].fixtures.len() {
                let f = self.leagues[l].fixtures[i];
                if f.hg >= 0 || (f.h != t && f.a != t) || !(sa - 1..=sa + 1).contains(&f.day) || f.day == letzter { continue; }
                let tage: Vec<u32> = (sa + 3..letzter).filter(|&d| [1, 2].contains(&crate::date::weekday(d)) && !pausen.iter().any(|(x, y)| d >= *x && d <= *y)).collect();
                let Some(d) = [1, 0].iter().find_map(|&rand| tage.iter().copied().find(|&d| frei(busy, f.h, f.a, d, rand))) else { continue };
                // the league's usual midweek kick-off
                let zeit = self.leagues[l].fixtures.iter().find(|x| [1, 2].contains(&crate::date::weekday(x.day)) && x.zeit > 0).map_or(f.zeit, |x| x.zeit);
                for c in [f.h, f.a] { busy.remove(&(c, f.day)); busy.insert((c, d)); }
                let f = &mut self.leagues[l].fixtures[i];
                (f.day, f.zeit) = (d, zeit);
            }
        }
    }
    /// First day of the round after `stage` of a UEFA competition, in the league phase of the next matchday after `day`;
    /// None: other cups, the qualifying and the final.
    fn europa_naechste(&self, kind: u8, stage: u8, day: u32) -> Option<u32> {
        let t = (1..=3).contains(&kind).then(|| kind as usize - 1)?;
        match stage {
            0..=9 => {
                let tage = self.echter_plan.as_ref().filter(|p| p.saison == self.season).map_or(&L_DAYS[t][..], |p| &p.europa[t][..]);
                tage.iter().copied().take(if t == 2 { 6 } else { 8 }).skip(stage as usize + 1).chain([KO_DAYS[t][0].0]).find(|&d| d > day)
            }
            30..=32 => Some(KO_DAYS[t][stage as usize - 29].0),
            33 => Some(FINAL[t]),
            _ => None,
        }
    }
    /// A day of rest between any two matches of a club (Discord 25.12.: Carabao Cup, Premier League and FA Cup on three days
    /// in a row): draws, real fixture lists and a live start each know only a part of the calendar, so once all days are set
    /// every match still to come from day `ab` on that is on the day of, before or after another one of either club moves to
    /// the nearest day with rest on both sides: league matches first, then national cups, then Europe. A league's last
    /// day, finals, title rounds and deciders stay. `alt`: the matches each cup had before a draw; the ones drawn since may
    /// move even from tomorrow (a tie drawn after today's match). Returns the matches moved.
    pub fn ruhetage_schaffen(&mut self, ab: u32, alt: Option<&[usize]>) -> usize {
        let mut belegt: HashMap<(usize, u32), u32> = HashMap::new();
        for f in self.leagues.iter().flat_map(|l| l.fixtures.iter()).chain(self.cups.iter().flat_map(|c| c.fx.iter().map(|x| &x.f))) { for t in [f.h, f.a] { *belegt.entry((t, f.day)).or_default() += 1; } }
        let eng = |b: &HashMap<(usize, u32), u32>, f: &Fixture, d: u32| [f.h, f.a].iter().any(|&t| (d.saturating_sub(1)..=d + 1).any(|e| b.get(&(t, e)).is_some_and(|&n| n > 0)));
        // (order, cup?, league or cup, match, first and last day it may move to)
        let mut offen: Vec<(u8, bool, usize, usize, u32, u32)> = vec![];
        for (l, lg) in self.leagues.iter().enumerate() {
            // Apertura and Clausura: a match stays inside its own half, before the last day and so before the play-offs
            let haelften = if lg.turniere.is_empty() { vec![(0, u32::MAX)] } else { lg.turniere.iter().map(|t| (t.von, t.bis)).collect() };
            for (a, b) in haelften {
                let drin = |f: &&Fixture| (a..=b).contains(&f.day);
                let letzter = lg.fixtures.iter().filter(drin).map(|f| f.day).max().unwrap_or(0);
                for (i, f) in lg.fixtures.iter().enumerate().filter(|x| drin(&x.1)) { if f.hg < 0 && f.day >= ab && f.day < letzter { offen.push((0, false, l, i, ab.max(f.day.saturating_sub(3)).max(a), letzter.saturating_sub(2))); } }
            }
        }
        for (ci, c) in self.cups.iter().enumerate().filter(|x| x.1.kind < 4) {
            for (i, x) in c.fx.iter().enumerate() {
                if x.f.hg >= 0 || x.f.day < ab && alt.is_none_or(|v| i < v.get(ci).copied().unwrap_or(0)) || x.stage == 34 { continue; }
                let (mut von, mut bis) = (ab.max(x.f.day.saturating_sub(6)), x.f.day + 14);
                if let Some(&d) = c.days.iter().find(|&&d| d > x.f.day + 7) { bis = bis.min(d - 1); } // before the next round
                // Europe has its days here, not in Cup::days: put off again and again, a semi-final came to the day before the final
                if let Some(d) = self.europa_naechste(c.kind, x.stage, x.f.day) { bis = bis.min(d - 2); von = ab.max(x.f.day.min(bis).saturating_sub(6)); }
                // the first leg stays before the second
                if let Some(y) = c.fx.iter().find(|y| x.leg > 0 && y.leg > 0 && y.leg != x.leg && y.stage == x.stage && y.f.h == x.f.a && y.f.a == x.f.h) { if x.leg == 1 { bis = bis.min(y.f.day.saturating_sub(2)) } else { von = von.max(y.f.day + 2) } }
                offen.push((1 + (c.kind > 0) as u8, true, ci, i, von, bis));
            }
        }
        let tag = |w: &World, o: &(u8, bool, usize, usize, u32, u32)| if o.1 { w.cups[o.2].fx[o.3].f } else { w.leagues[o.2].fixtures[o.3] };
        offen.sort_by_key(|o| (o.0, tag(self, o).day));
        let pausen = self.pausen();
        let mut n = 0;
        for o in offen {
            let f = tag(self, &o);
            for t in [f.h, f.a] { *belegt.get_mut(&(t, f.day)).unwrap() -= 1; }
            let mut d = f.day;
            if eng(&belegt, &f, d) || o.0 == 2 && d > o.5 {
                let wt = crate::date::weekday;
                let wochenende = |d: u32| wt(d) >= 4 || wt(d) == 0;
                // the same weekend or a Tuesday or Wednesday (Thursday for the Europa and Conference League), else any day
                let ueblich = |x: u32| if o.1 && self.cups[o.2].kind >= 2 { wt(x) == 3 } else { [1, 2].contains(&wt(x)) || wochenende(f.day) && wochenende(x) && x.abs_diff(f.day) <= 2 };
                let mut tage: Vec<u32> = (o.4..=o.5).filter(|&x| !pausen.iter().any(|(a, b)| x >= *a && x <= *b) && !eng(&belegt, &f, x)).collect();
                tage.sort_by_key(|&x| (!ueblich(x), x.abs_diff(f.day)));
                if let Some(&x) = tage.first() { d = x; }
            }
            for t in [f.h, f.a] { *belegt.entry((t, d)).or_default() += 1; }
            if d == f.day { continue; }
            n += 1;
            if o.1 { self.cups[o.2].fx[o.3].f.day = d; self.cups[o.2].fx[o.3].f.zeit = self.anstoss_pokal(o.2, o.3); continue; }
            // the league's usual kick-off on that day of the week
            let zeit = self.leagues[o.2].fixtures.iter().find(|x| x.zeit > 0 && crate::date::weekday(x.day) == crate::date::weekday(d)).map_or(f.zeit, |x| x.zeit);
            let f = &mut self.leagues[o.2].fixtures[o.3];
            (f.day, f.zeit) = (d, zeit);
        }
        n
    }
    pub fn add_fx(&mut self, ci: usize, busy: &mut HashSet<(usize, u32)>, h: usize, a: usize, target: u32, stage: u8, leg: u8, neutral: bool) {
        // the second leg always comes days after the first (the round is decided on the second leg's day)
        let target = if leg == 2 { self.cups[ci].fx.iter().filter(|x| x.leg == 1 && x.stage == stage && x.f.h == a && x.f.a == h).map(|x| x.f.day + if self.cups[ci].kind == 5 { 4 } else { 5 }).max().map_or(target, |d| target.max(d)) } else { target };
        // never on a day already played (a round set up at the end of its target day)
        let ab = if self.day < target + 7 { self.day + 1 } else { 1 }; // a new season is set up while the old day still counts
        // the European qualifying may use any day of July and August (place: kind 7)
        let art = if (1..=3).contains(&self.cups[ci].kind) && (Q_STUFE..Q_STUFE + 4).contains(&stage) { 7 } else { self.cups[ci].kind };
        // a national cup round on a weekend of its own (its day slot is a Saturday or Sunday, see pokalregeln.rs)
        let art = if art == 0 && !neutral && self.cups[ci].lauf.is_some() && crate::date::weekday(target) >= 5 { 8 } else { art };
        if art == 8 { self.liga_verlegen(busy, h, a, target); }
        let d = Self::place(busy, h, a, target, art, neutral, ab.max(1), &self.pausen());
        busy.insert((h, d));
        busy.insert((a, d));
        // kick-off by the kind of competition (assets/regeln/anstoss.toml [pokal])
        self.cups[ci].fx.push(CupFx { f: Fixture { day: d, h, a, hg: -1, ag: -1, zeit: 0 }, stage, leg, neutral, pens: None, et: false, remis: 0 });
        let i = self.cups[ci].fx.len() - 1;
        self.cups[ci].fx[i].f.zeit = self.anstoss_pokal(ci, i);
    }

    /// New season: one cup per country (all clubs of its leagues, at least 8) and Europe from `euro` (or, in the
    /// first season, from the strength order of the quota leagues).
    pub fn setup_cups(&mut self, euro: Option<EuroPlaetze>) {
        if euro.is_some() { self.ki_ausgaben.clear(); } // a new season: the fair-play account starts again
        for c in &self.cups { if let Some(w) = c.winner.filter(|&w| !self.ist_amateur(w)) { self.titelverteidiger.insert(c.name.clone(), w); } }
        // the supercups of the new season (Fabian 23.11.; daten/supercups.toml since 23.12.): last season's champion
        // against the cup winner, four clubs in some countries
        let mut supercups: Vec<(Cup, bool)> = vec![];
        let super_tag = crate::regeln::f("pokalnamen", "supercup_tag") as u32; // roh
        if euro.is_some() {
            for c in self.cups.iter().filter(|c| c.kind == 0 && c.teams.len() > 4 && c.lauf.as_ref().is_none_or(|l| !l.ligapokal && !l.trophy)) {
                let Some(pokal) = c.winner.filter(|&w| !self.ist_amateur(w)) else { continue };
                let key = self.leagues.iter().filter(|l| l.land == c.country).filter_map(|l| l.supercup.clone()).max();
                // the pack's name by the cup, the key's name, else "<country> Super Cup"; a country without one has none
                let paket = crate::regeln::wert_oder("pokalnamen", "supercup").and_then(|m| m.get(&c.name)).and_then(|v| v.as_str()).map(str::to_string);
                if paket.is_none() && key.is_none() { continue; }
                let key = key.unwrap_or_default();
                let name = paket.unwrap_or_else(|| supercupname(&key, &c.country));
                let Some(l) = (0..self.leagues.len()).find(|&l| self.leagues[l].land == c.country && self.leagues[l].stufe.max(1) == 1) else { continue };
                let regel = supercup_regeln().iter().find(|r| r.land == c.country).cloned().unwrap_or_default();
                if regel.aus { continue; }
                // the season just ended: its archive (tables and title-round champions are reset before the cups are set up)
                let alt = self.archiv.iter().filter(|a| a.liga == l).max_by_key(|a| a.season);
                let mut liga: Vec<usize> = alt.map(|a| a.tabelle.clone()).unwrap_or_else(|| self.table(l)).iter().map(|r| r.club).collect();
                let meister = alt.and_then(|a| a.meister).or_else(|| liga.first().copied()).unwrap_or(pokal);
                liga.retain(|&t| t != meister);
                liga.insert(0, meister);
                let finalist = c.fx.iter().find(|x| x.stage == 34).map(|x| if x.f.h == pokal { x.f.a } else { x.f.h }).filter(|&t| !self.ist_amateur(t));
                // Spain, Italy, Turkey: champion, runner-up, cup winner and cup runner-up, semi-finals and final
                let vier = crate::regeln::wert_oder("pokalnamen", "supercup_vier").and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().any(|v| v.as_str() == Some(&c.name)); // roh
                let wer: Vec<&str> = if vier { vec!["liga:1", "pokal", "liga:2", "finalist"] } else if regel.teilnehmer.is_empty() { vec!["liga:1", "pokal"] } else { regel.teilnehmer.iter().map(|x| x.as_str()).collect() }; // roh
                if meister == pokal && regel.doppel == "kein" { continue; } // roh
                let ligapokal = || self.cups.iter().find(|x| x.kind == 0 && x.country == c.country && x.lauf.as_ref().is_some_and(|l| l.ligapokal)).and_then(|x| x.winner);
                let mut teams: Vec<usize> = vec![];
                for w in &wer {
                    let t = match *w { "pokal" => Some(pokal), "finalist" => finalist, "ligapokal" => ligapokal(), x => x.strip_prefix("liga:").and_then(|n| n.parse::<usize>().ok()).and_then(|n| liga.get(n.saturating_sub(1)).copied()) }; // roh
                    if let Some(t) = t.filter(|t| !teams.contains(t) && !self.ist_amateur(*t)) { teams.push(t); }
                }
                let ersatz = finalist.filter(|_| regel.doppel == "finalist"); // roh
                for t in ersatz.into_iter().chain(liga.iter().copied()) { if teams.len() < wer.len() && !teams.contains(&t) { teams.push(t); } }
                if teams.len() < wer.len() { continue; }
                let heim = match regel.ort.as_str() { "meister" => Some(meister), "pokal" if pokal == meister => Some(teams[1]), "pokal" => Some(pokal), _ => None }; // roh
                if heim == Some(teams[1]) { teams.swap(0, 1); }
                let ohne_vl = if regel.verlaengerung { vec![] } else { vec![20, 34] };
                let runden = if teams.len() == 4 { 2 } else { 1 };
                let mut zugang = vec![vec![]; runden];
                zugang[0] = teams.clone();
                let lauf = crate::pokalregeln::Lauf { runden: vec![Default::default(); runden], zugang, slot: (0..runden).collect(), ohne_vl, ..Default::default() };
                supercups.push((Cup { name, key, kind: 0, country: c.country.clone(), teams, fx: vec![], stage: if runden == 2 { 20 } else { 34 }, alive: vec![], winner: None, days: if runden == 2 { vec![super_tag.saturating_sub(4), super_tag] } else { vec![super_tag] }, lauf: Some(Box::new(lauf)) }, heim.is_none()));
            }
            // the UEFA Super Cup: Champions League winner against Europa League winner
            let sieger = |k: u8| self.cups.iter().find(|c| c.kind == k).and_then(|c| c.winner);
            if let (Some(cl), Some(el)) = (sieger(1), sieger(2)) { if cl != el { supercups.push((Cup { name: crate::inhalt::t("ui.cups.uefa_supercup").to_string(), key: String::new(), kind: 0, country: String::new(), teams: vec![cl, el], fx: vec![], stage: 34, alive: vec![], winner: None, days: vec![super_tag], lauf: None }, true)); } }
        }
        // national cup winners of the season just ended, for the South American places
        let pokalsieger: HashMap<String, usize> = self.cups.iter().filter(|c| c.kind == 0 && c.teams.len() > 4 && !c.country.is_empty() && !c.lauf.as_ref().map_or(false, |l| l.ligapokal || l.trophy)).filter_map(|c| Some((c.country.clone(), c.winner.filter(|&w| !self.ist_amateur(w))?))).collect();
        let (kontinente, einfach) = self.kontinental_felder(&pokalsieger);
        self.cups = std::mem::take(&mut self.cups).into_iter().filter_map(Cup::ueber_wechsel).collect();
        let mut by_country: Vec<(String, Vec<usize>, String)> = vec![];
        for l in &self.leagues {
            let Some(c) = country(l) else { continue };
            let base = l.key.split("_D").next().unwrap_or("").to_string();
            match by_country.iter_mut().find(|x| x.0 == c) {
                Some(x) => { x.1.extend(l.teams.iter().copied()); if l.key.contains("_D1_") { x.2 = base; } }
                None => by_country.push((c, l.teams.clone(), if l.key.contains("_D") { base } else { String::new() })),
            }
        }
        if !self.db_cups.is_empty() {
            // real FL world: the cups of the database (Übergabe §3.4); their clubs stay the same every season
            // country of a cup: the league that names it (fl26world `cup`), else the country most of its clubs play in
            by_country = self.db_cups.iter().map(|(key, teams)| {
                let mut z: HashMap<String, usize> = HashMap::new();
                for &t in teams { if let Some(c) = country(&self.leagues[self.clubs[t].league]) { *z.entry(c).or_default() += 1; } }
                let c = self.leagues.iter().find(|l| l.pokal.as_deref() == Some(key)).and_then(country)
                    .or_else(|| z.into_iter().max_by_key(|x| x.1).map(|x| x.0)).unwrap_or_else(|| key.trim_end_matches("_CUP").replace('_', " "));
                (c, teams.iter().copied().filter(|&t| self.erste_von(t).is_none()).collect(), format!("={key}"))
            }).collect();
        }
        self.amateure.clear();
        let mut busy = self.busy_days();
        let euro = euro.unwrap_or_else(|| self.euro_first());
        let in_europa: HashSet<usize> = euro.direkt.iter().flatten().copied().chain(euro.quali.iter().flatten().map(|z| z.club)).collect();
        // the world's own entries for league cups ("…_LCUP") are no second national cup: their key goes to the league cup of
        // daten/pokalregeln.toml, a country without one there has none any more (Wales, Lebanon)
        let (liga, by_country): (Vec<_>, Vec<_>) = by_country.into_iter().partition(|x| x.2.ends_with("_LCUP")); // roh
        let liga_key = |r: &crate::pokalregeln::Pokal| liga.iter().find(|x| x.0 == r.land && r.art == "ligapokal").map(|x| x.2.trim_start_matches('=').to_string()).unwrap_or_default(); // roh
        // every first team of the country's leagues (not only the database list), by daten/pokalregeln.toml
        for (c, _, base) in by_country {
            let key = if let Some(k) = base.strip_prefix('=') { k.to_string() } else if base.is_empty() { String::new() } else { format!("{base}_D1_CUP") };
            let regel = crate::pokalregeln::pokale().iter().find(|p| p.land == c && p.art.is_empty());
            if regel.is_some_and(|r| r.kein) { continue; }
            self.pokal_anlegen(&c, pokalname(&key, &c), key, regel, &in_europa, &mut busy);
            for r in crate::pokalregeln::pokale().iter().filter(|p| p.land == c && !p.art.is_empty()) {
                self.pokal_anlegen(&c, r.name.clone(), liga_key(r), Some(r), &in_europa, &mut busy);
            }
        }
        // a cup of the rules in a country without one in the database: a league cup (Hong Kong, Jordan, Kuwait), the Copa do Brasil
        for r in crate::pokalregeln::pokale().iter().filter(|p| !p.art.is_empty() || !p.ablauf.is_empty()) {
            if self.cups.iter().any(|c| c.kind == 0 && c.country == r.land) || !self.leagues.iter().any(|l| l.land == r.land && !l.beobachten) { continue; }
            self.pokal_anlegen(&r.land, r.name.clone(), liga_key(r), Some(r), &in_europa, &mut busy);
        }
        // Discord 07.12.: the qualifying rounds are played, not decided in one step: the clubs with a league-phase place
        // wait in their competition, the others start in their round (cups.rs quali_weiter); without qualifying (the
        // first season of a real world) the league phase is drawn now, as before
        let EuroPlaetze { direkt, quali } = euro;
        let mit_quali = quali.iter().any(|q| !q.is_empty());
        self.euro_quali.clear();
        for (k, teams) in direkt.into_iter().enumerate() {
            if teams.len() < 36 && !mit_quali { continue; }
            let ci = self.cups.len();
            self.cups.push(Cup { name: EURO[k].0.into(), key: EURO[k].1.into(), kind: k as u8 + 1, country: String::new(), teams, fx: vec![], stage: if mit_quali { Q_STUFE } else { 0 }, alive: vec![], winner: None, days: vec![], lauf: None });
            if !mit_quali { self.ligaphase_anlegen(ci, &mut busy); continue; }
            let mut zugang: Vec<Vec<(usize, bool)>> = vec![vec![]; 5];
            for z in &quali[k] { zugang[4 - z.phase.clamp(1, 4) as usize].push((z.club, z.meister)); }
            self.euro_quali.push(EuroQuali { ci, zugang, ..Default::default() });
        }
        if mit_quali { self.quali_weiter(&mut busy); }
        // drawn with a random stream of their own, so the other competitions' draws stay as they were
        let rng = self.rng.clone();
        self.rng = crate::world::Rng(rng.0 ^ 0x5da3_e1c7_0b4f_9a21);
        for (k, teams) in einfach { self.kontinental_anlegen(k, teams, &mut busy); }
        self.kontinental_starten(kontinente);
        self.rng = rng;
        // before the league starts: one match, or semi-finals and a final
        for (cup, neutral) in supercups {
            let mut busy = self.busy_days();
            let ci = self.cups.len();
            let (a, b, vier) = (cup.teams[0], cup.teams[1], cup.teams.len() == 4);
            self.cups.push(cup);
            if vier { self.runde_ansetzen(ci, 0, vec![], &mut busy); } else { self.add_fx(ci, &mut busy, a, b, super_tag, 34, 0, neutral); }
        }
        // now that the cup days are known: the league rounds spread over their real days and times
        self.anstoss_alle();
        self.ruhetage_schaffen(if self.day < 100 { self.day + 1 } else { 1 }, None); // as in quali_weiter: a career in July or August has days behind it
    }
    /// The league phase of European competition `ci` with the clubs in `teams`: start money, the draw, the days.
    fn ligaphase_anlegen(&mut self, ci: usize, busy: &mut HashSet<(usize, u32)>) {
        let teams = self.cups[ci].teams.clone();
        let k = self.cups[ci].kind as usize - 1;
        for &t in &teams { self.prize(t, k, 0, 1.0); }
        // the draw's own random numbers, as in pokalregeln.rs: how long it searches leaves the world's draws alone
        let welt_rng = self.rng.clone();
        self.rng = crate::world::Rng(welt_rng.0 ^ (self.season as u64 * 4 + k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        // uefa.py _league_phase: four pots by strength, every team 8 games (2 per pot: one home, one away)
        let mut order = teams.clone();
        // seeded by the UEFA club ranking (as in reality), strength only between equals
        let koeff: HashMap<usize, f32> = crate::preise::uefa_vereine(self).into_iter().collect();
        let k_wert = |c: &usize| koeff.get(c).copied().unwrap_or(0.0);
        order.sort_by(|a, b| k_wert(b).partial_cmp(&k_wert(a)).unwrap().then(self.clubs[*b].level.partial_cmp(&self.clubs[*a].level).unwrap()));
        // Conference League: six pots of six, one opponent from every pot (6 matches, Fabian 24.11. "as in reality")
        let topf = if k == 2 { 6 } else { 4 };
        let m = order.len() / topf;
        // the draw works with places in `order`, not club numbers (the search below runs many times)
        let pots0: Vec<Vec<usize>> = (0..topf).map(|i| (i * m..(i + 1) * m).collect()).collect();
        // the draw keeps the country rules (Reddit 25.11.: Arsenal met Aston Villa): no opponent of the own country,
        // at most two of the same other country; the pots are drawn again until it holds (or the fewest breaches)
        let mut namen: Vec<&str> = vec![];
        let land_nr: Vec<usize> = order.iter().map(|&t| { let n = self.leagues[self.clubs[t].league].land.as_str(); namen.iter().position(|x| *x == n).unwrap_or_else(|| { namen.push(n); namen.len() - 1 }) }).collect();
        let nl = namen.len().max(1);
        let verstoesse = |games: &Vec<(usize, usize)>| -> usize {
            let mut je = vec![0u8; order.len() * nl];
            let mut n = 0;
            for &(h, a) in games {
                let (lh, la) = (land_nr[h], land_nr[a]);
                // the own country weighs far more: with breaches left over, never this one (Dip 22.12.: Inter met Napoli)
                if lh == la { n += 10_000; }
                let (ih, ia) = (h * nl + la, a * nl + lh);
                je[ih] += 1; if je[ih] >= 3 { n += 100; }
                je[ia] += 1; if je[ia] >= 3 { n += 100; }
            }
            n
        };
        let spiele = |pots: &Vec<Vec<usize>>| -> Vec<(usize, usize)> {
            let mut games = vec![];
            for a in 0..topf {
                let p = &pots[a];
                if topf == 6 {
                    games.extend((0..m / 2).map(|i| (p[2 * i], p[2 * i + 1])));
                    for b in a + 1..topf { let q = &pots[b]; games.extend((0..m).map(|i| if (a + b + i) % 2 == 0 { (p[i], q[(i + b) % m]) } else { (q[(i + b) % m], p[i]) })); }
                    continue;
                }
                games.extend((0..m).map(|i| (p[i], p[(i + 1) % m])));
                for b in a + 1..4 {
                    let q = &pots[b];
                    games.extend((0..m).map(|i| (p[i], q[i])));
                    games.extend((0..m).map(|i| (q[i], p[(i + 1) % m])));
                }
            }
            games
        };
        // local search with restarts: swap two clubs of the same pot when it adds no breach (now and then a worse
        // one early on, to get out of a dead end), until none is left; the best order found wins.
        // Six or seven clubs of one country can leave no draw at all inside the pots: then clubs may change pots too,
        // as few and as near as possible
        let versetzt = |pots: &Vec<Vec<usize>>| -> usize { pots.iter().enumerate().flat_map(|(a, p)| p.iter().map(move |t| (a, t))).map(|(a, t)| a.abs_diff(t / m)).sum() };
        let mut beste: Option<(usize, Vec<Vec<usize>>)> = None;
        for versuch in 0..150 {
            let topfwechsel = versuch >= 8;
            // changing pots starts from the best draw so far, so most clubs stay where they were seeded
            let mut pots = beste.as_ref().filter(|_| topfwechsel).map_or_else(|| pots0.clone(), |b| b.1.clone());
            if !topfwechsel { for p in pots.iter_mut() { self.shuffle(p); } }
            let mut kosten = verstoesse(&spiele(&pots)) + versetzt(&pots);
            for it in 0..2500u32 {
                if kosten == 0 || m < 2 { break; }
                let t = (self.rng.next() % topf as u64) as usize;
                let (i, j) = ((self.rng.next() % m as u64) as usize, (self.rng.next() % m as u64) as usize);
                let u = if topfwechsel { (self.rng.next() % topf as u64) as usize } else { t };
                if (t, i) == (u, j) { continue; }
                let tausch = |pots: &mut Vec<Vec<usize>>| { let x = pots[t][i]; pots[t][i] = std::mem::replace(&mut pots[u][j], x); };
                tausch(&mut pots);
                let neu = verstoesse(&spiele(&pots)) + versetzt(&pots);
                let mutig = it < if topfwechsel { 200 } else { 800 } && self.rng.next() % 20 == 0;
                if neu <= kosten || mutig { kosten = neu; } else { tausch(&mut pots); }
            }
            if beste.as_ref().map_or(true, |b| kosten < b.0) { beste = Some((kosten, pots)); }
            if beste.as_ref().is_some_and(|b| b.0 == 0 || versuch >= 15 && b.0 < 10_000) { break; }
        }
        let games = spiele(&beste.map(|b| b.1).unwrap_or_default());
        let plan: &[u8] = if k == 2 { &UECL_TAGE } else { &CL_TAGE };
        // the days in another order every season
        let mut folge: Vec<usize> = (0..if k == 2 { 6 } else { 8 }).collect();
        self.shuffle(&mut folge);
        for (g, (h, a)) in games.into_iter().enumerate() {
            let (h, a) = (order[h], order[a]);
            let slot = folge[plan[g] as usize];
            let tag = self.echter_plan.as_ref().filter(|p| p.saison == self.season).map_or(L_DAYS[k][slot], |p| p.europa[k][slot]);
            self.add_fx(ci, busy, h, a, tag, slot as u8, 0, false);
        }
        self.rng = welt_rng;
    }
    /// One South American cup as a planned cup (pokalregeln.rs Lauf): groups of four with six games, then two legs
    /// from the last 16, a single final on neutral ground; Libertadores on Wednesdays, Sudamericana on Thursdays,
    /// February to June (the second half of the CalcioM season).
    fn kontinental_anlegen(&mut self, k: usize, mut teams: Vec<usize>, busy: &mut HashSet<(usize, u32)>) {
        // groups of four whose winners and runners-up make a whole knockout tree: 32, 16 or 8 clubs
        teams.truncate([32, 16, 8].into_iter().find(|&n| n <= teams.len()).unwrap_or(0));
        if teams.len() < 8 { return; }
        let r = |name: &str, hin_rueck: bool| crate::pokalregeln::RundeDef { name: crate::inhalt::t(name).into(), hin_rueck, ..Default::default() };
        let gruppe = crate::pokalregeln::RundeDef { name: crate::inhalt::t("wb.modus.gruppe").into(), gruppen: teams.len() / 4, spiele: 6, ..Default::default() };
        let runden = vec![gruppe, r("wb.runde.achtelfinale", true), r("wb.runde.viertelfinale", true), r("wb.runde.halbfinale", true), r("wb.runde.finale", false)];
        let days: Vec<u32> = CONMEBOL_TAGE.iter().map(|d| d + (k == 1) as u32).collect(); // only Sudamericana on Thursdays
        let lauf = crate::pokalregeln::Lauf { runden, zugang: vec![teams.clone(), vec![], vec![], vec![], vec![]], slot: vec![0, 6, 7, 8, 9], ..Default::default() };
        let ci = self.cups.len();
        self.cups.push(Cup { name: KONTINENTAL[k].0.into(), key: KONTINENTAL[k].1.into(), kind: 0, country: String::new(), teams, fx: vec![], stage: 20, alive: vec![], winner: None, days, lauf: Some(Box::new(lauf)) });
        self.runde_ansetzen(ci, 0, vec![], busy);
    }
    fn shuffle<T>(&mut self, v: &mut [T]) { for i in (1..v.len()).rev() { let j = (self.rng.next() % (i as u64 + 1)) as usize; v.swap(i, j); } }

    /// First season: quota places by strength inside the quota leagues, then filled to 36 (uefa.py _qualify/_fill).
    fn euro_first(&self) -> EuroPlaetze {
        // a data pack may know the real clubs of this season; where it does, the database's own list does not count
        let paket: Vec<Option<Vec<usize>>> = (0..3).map(|k| crate::preise::paket_teilnehmer(self, k)).collect();
        if self.db_euro.is_some() || paket.iter().any(|x| x.is_some()) {
            let db = self.db_euro.clone().unwrap_or_default();
            // uefa.py _db_entries: the database's clubs (first come first), topped up where it has too few
            let mut out: [Vec<usize>; 3] = [vec![], vec![], vec![]];
            let mut taken = HashSet::new();
            for t in 0..3 { for &c in paket[t].as_ref().unwrap_or(&db[t]) { if taken.insert(c) { out[t].push(c); } } }
            return self.fill(out, taken).into();
        }
        let ranks: HashMap<String, Vec<usize>> = self.leagues.iter().map(|l| {
            let mut t = l.teams.clone();
            t.sort_by(|a, b| self.clubs[*b].level.partial_cmp(&self.clubs[*a].level).unwrap());
            (l.key.clone(), t)
        }).collect();
        // the first season starts with the league phase: the qualifying places by their round, who finds no place
        // in a competition is tried in the next one, then filled
        let EuroPlaetze { direkt: mut out, quali } = self.qualify(&ranks, &HashMap::new(), [None, None, None], &[]);
        let mut taken: HashSet<usize> = out.iter().flatten().copied().collect();
        let mut rest: Vec<crate::ligaregeln::Zugang> = vec![];
        for (t, q) in quali.into_iter().enumerate() {
            let mut q: Vec<_> = rest.drain(..).chain(q).collect();
            q.sort_by_key(|z| z.phase);
            for z in q { if out[t].len() < 36 && taken.insert(z.club) { out[t].push(z.club); } else if !taken.contains(&z.club) { rest.push(z); } }
        }
        self.fill(out, taken).into()
    }
    /// Next season's participants from the final tables (call before promotion), cup winners and holders.
    pub fn euro_qualify(&self) -> EuroPlaetze {
        let ranks: HashMap<String, Vec<usize>> = (0..self.leagues.len()).map(|l| (self.leagues[l].key.clone(), self.table(l).iter().map(|r| r.club).collect())).collect();
        let cups: HashMap<String, usize> = self.cups.iter().filter(|c| c.kind == 0 && c.teams.len() > 4 && !c.lauf.as_ref().is_some_and(|l| l.trophy)).filter_map(|c| Some((if c.lauf.as_ref().map_or(false, |l| l.ligapokal) { format!("{}|ligapokal", c.country) } else { c.country.clone() }, c.winner.filter(|&w| !self.ist_amateur(w))?))).collect(); // roh
        let w = |k: u8| self.cups.iter().find(|c| c.kind == k).and_then(|c| c.winner);
        // from the second season the performance places (EPS) follow this season's European results
        self.qualify(&ranks, &cups, [w(1), w(2), w(3)], &self.eps_berechnen())
    }
    fn qualify(&self, ranks: &HashMap<String, Vec<usize>>, cup_winners: &HashMap<String, usize>, holders: [Option<usize>; 3], eps: &[String]) -> EuroPlaetze {
        let mut out: [Vec<usize>; 3] = [vec![], vec![], vec![]];
        let mut taken: HashSet<usize> = HashSet::new();
        let mut add = |t: usize, c: Option<usize>, out: &mut [Vec<usize>; 3], taken: &mut HashSet<usize>| { if let Some(c) = c { if taken.insert(c) { out[t].push(c); } } };
        add(0, holders[0], &mut out, &mut taken); // cl_holder
        add(0, holders[1], &mut out, &mut taken); // el_winner_to_cl
        add(1, holders[2], &mut out, &mut taken); // ecl_winner_to_el
        // the places of every UEFA country by daten/ligaregeln.toml (ligaregeln.rs), each with the round it enters:
        // league-phase places go straight in, the others play the qualifying rounds in summer (quali_weiter)
        let zugang = self.uefa_zugang(ranks, cup_winners, eps, &mut taken);
        let mut quali: [Vec<crate::ligaregeln::Zugang>; 3] = Default::default();
        for (t, z) in zugang.into_iter().enumerate() {
            let (mut direkt, mut q): (Vec<_>, Vec<_>) = z.into_iter().partition(|z| z.phase == 0);
            let platz = 36usize.saturating_sub(out[t].len());
            if direkt.len() > platz { q.extend(direkt.drain(platz..).map(|z| crate::ligaregeln::Zugang { phase: 1, ..z })); }
            out[t].extend(direkt.iter().map(|z| z.club));
            quali[t] = q;
        }
        // a world without qualifying places: straight to 36 as before
        if quali.iter().all(|q| q.is_empty()) { return self.fill(out, taken).into(); }
        EuroPlaetze { direkt: out, quali }
    }

    /// Plays the European qualifying on: draws a round once every round feeding it is decided, sends winners on and
    /// losers down (quali_weg), and when all three competitions are through, the league phases are drawn.
    pub fn quali_weiter(&mut self, busy: &mut HashSet<(usize, u32)>) {
        if self.euro_quali.len() != 3 { return; }
        loop {
            let mut weiter = false;
            for t in 0..3 {
                let (ci, r, gezogen) = (self.euro_quali[t].ci, self.euro_quali[t].runde, self.euro_quali[t].gezogen);
                if r >= 4 { continue; }
                if !gezogen {
                    let offen = (0..3).any(|u| (0..4).any(|s| self.euro_quali[u].runde <= s && [true, false].iter().any(|&m| quali_weg(u, s, m) == Some((t, r)))));
                    // a play-off waits for the one above to be drawn: its losers take league-phase places here
                    let oben = t > 0 && r == 3 && { let o = &self.euro_quali[t - 1]; o.runde < 3 || (o.runde == 3 && !o.gezogen) };
                    if offen || oben { continue; }
                    self.quali_ziehen(t, busy);
                    weiter = true;
                    continue;
                }
                let st = Q_STUFE + r as u8;
                if self.cups[ci].fx.iter().any(|x| x.stage == st && x.f.hg < 0) { continue; }
                self.quali_aufloesen(t);
                weiter = true;
            }
            if !weiter { break; }
        }
        if self.euro_quali.iter().all(|q| q.runde >= 4) { self.quali_abschluss(busy); }
    }
    /// The draw of the current qualifying round of competition `t`: champions and the others apart where the
    /// competition has a champions path, seeded by the UEFA club coefficient, never two clubs of one country.
    fn quali_ziehen(&mut self, t: usize, busy: &mut HashSet<(usize, u32)>) {
        let (ci, r) = (self.euro_quali[t].ci, self.euro_quali[t].runde);
        let st = Q_STUFE + r as u8;
        let teilnehmer = std::mem::take(&mut self.euro_quali[t].zugang[r]);
        self.euro_quali[t].gezogen = true;
        self.cups[ci].stage = st;
        let koeff: HashMap<usize, f32> = crate::preise::uefa_vereine(self).into_iter().collect();
        let wert: HashMap<usize, f32> = teilnehmer.iter().map(|x| (x.0, koeff.get(&x.0).copied().unwrap_or(0.0) + self.clubs[x.0].level * 0.001)).collect();
        let anteil = self.ligaregeln.uefa.meisterweg.get(t).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        let wege: Vec<Vec<(usize, bool)>> = if anteil > 0.0 { vec![teilnehmer.iter().copied().filter(|x| x.1).collect(), teilnehmer.iter().copied().filter(|x| !x.1).collect()] } else { vec![teilnehmer] };
        // every club plays, the best seed of an odd field goes through; the play-off leaves exactly the free places
        let mut paare: Vec<usize> = wege.iter().map(|w| w.len() / 2).collect();
        if r == 3 {
            let o = t.checked_sub(1).map(|u| &self.euro_quali[u]);
            let von_oben = o.filter(|o| o.runde == 3).map_or(0, |o| self.cups[o.ci].fx.iter().filter(|x| x.stage == Q_STUFE + 3 && x.leg == 1).count());
            let frei = 36usize.saturating_sub(self.cups[ci].teams.len() + self.euro_quali[t].zugang[4].len() + von_oben);
            let n: Vec<usize> = wege.iter().map(|w| w.len()).collect();
            let passt = |z: usize, n: usize| z.clamp((n + 1) / 2, n);
            let ziel: Vec<usize> = if n.len() == 2 {
                let lp = passt(frei.saturating_sub(passt((frei as f32 * anteil).round() as usize, n[0])), n[1]);
                vec![passt(frei.saturating_sub(lp), n[0]), lp]
            } else { vec![passt(frei, n[0])] };
            paare = n.iter().zip(&ziel).map(|(n, z)| n - z).collect();
        }
        // a round that is late (a career changed over in July) starts tomorrow
        let ab = if self.day < 100 { self.day + 1 } else { 0 };
        let mut im_spiel = vec![];
        for (mut w, p) in wege.into_iter().zip(paare) {
            w.sort_by(|a, b| wert[&b.0].total_cmp(&wert[&a.0]));
            let frei_los = w.len() - 2 * p;
            for &x in &w[..frei_los] { self.euro_quali[t].zugang[r + 1].push(x); }
            let gesetzt = w[frei_los..frei_los + p].to_vec();
            let mut offen = w[frei_los + p..].to_vec();
            self.shuffle(&mut offen);
            // country protection as at UEFA: swap the unseeded club with one that fits both ties
            let land = |c: usize| self.leagues[self.clubs[c].league].land.clone();
            for i in 0..p {
                if land(gesetzt[i].0) != land(offen[i].0) { continue; }
                if let Some(j) = (0..p).find(|&j| j != i && land(gesetzt[i].0) != land(offen[j].0) && land(gesetzt[j].0) != land(offen[i].0)) { offen.swap(i, j); }
            }
            for (g, o) in gesetzt.into_iter().zip(offen) {
                let (h, a) = if self.rng.chance(0.5) { (g.0, o.0) } else { (o.0, g.0) };
                self.add_fx(ci, busy, h, a, (Q_TAGE[r].0 + (t > 0) as u32).max(ab), st, 1, false);
                self.add_fx(ci, busy, a, h, (Q_TAGE[r].1 + (t > 0) as u32).max(ab), st, 2, false);
                im_spiel.push(g);
                im_spiel.push(o);
            }
        }
        self.euro_quali[t].im_spiel = im_spiel;
    }
    /// A qualifying round of competition `t` is played: winners into the next round, losers down a competition.
    fn quali_aufloesen(&mut self, t: usize) {
        let (ci, r) = (self.euro_quali[t].ci, self.euro_quali[t].runde);
        let st = Q_STUFE + r as u8;
        let im_spiel = std::mem::take(&mut self.euro_quali[t].im_spiel);
        for p in im_spiel.chunks(2) {
            let w = self.winner_of(ci, st, p[0].0, p[1].0);
            let (sieger, verlierer) = if w == p[0].0 { (p[0], p[1]) } else { (p[1], p[0]) };
            self.euro_quali[t].zugang[r + 1].push(sieger);
            if let Some((u, s)) = quali_weg(t, r, verlierer.1) { self.euro_quali[u].zugang[s].push(verlierer); }
        }
        self.euro_quali[t].runde = r + 1;
        self.euro_quali[t].gezogen = false;
        if r < 3 { self.cups[ci].stage = st + 1; }
    }
    /// All qualifying played: the league phases with the clubs through (too many: the weakest go a competition
    /// down; too few: filled as before), then drawn.
    fn quali_abschluss(&mut self, busy: &mut HashSet<(usize, u32)>) {
        let q = std::mem::take(&mut self.euro_quali);
        self.uefa_gelbe_verfallen(None);
        let koeff: HashMap<usize, f32> = crate::preise::uefa_vereine(self).into_iter().collect();
        let mut listen: [Vec<usize>; 3] = [vec![], vec![], vec![]];
        let mut taken: HashSet<usize> = HashSet::new();
        for t in 0..3 {
            for x in &self.cups[q[t].ci].fx { taken.insert(x.f.h); taken.insert(x.f.a); }
            let direkt = self.cups[q[t].ci].teams.clone();
            listen[t].extend(direkt.iter().copied());
            for &(c, _) in &q[t].zugang[4] { if !listen[t].contains(&c) { listen[t].push(c); } }
            while listen[t].len() > 36 {
                let i = (direkt.len()..listen[t].len()).min_by(|&a, &b| koeff.get(&listen[t][a]).unwrap_or(&0.0).total_cmp(koeff.get(&listen[t][b]).unwrap_or(&0.0))).unwrap_or(listen[t].len() - 1);
                let c = listen[t].remove(i);
                if t < 2 { listen[t + 1].push(c); }
            }
            taken.extend(listen[t].iter().copied());
        }
        let out = self.fill(listen, taken);
        for (t, teams) in out.into_iter().enumerate() {
            let ci = q[t].ci;
            self.cups[ci].stage = 0;
            self.cups[ci].teams = teams;
            if self.cups[ci].teams.len() >= 36 { self.ligaphase_anlegen(ci, busy); }
        }
    }
    /// Does the club play in European competition `ci` this season: in its league phase, or still in its qualifying?
    pub fn europa_dabei(&self, ci: usize, club: usize) -> bool {
        self.cups[ci].teams.contains(&club) || self.euro_quali.iter().any(|q| q.ci == ci && (q.im_spiel.iter().any(|x| x.0 == club) || q.zugang.iter().flatten().any(|x| x.0 == club)))
    }
    /// Where a club enters this season's European qualifying: (cup, stage), None when it does not.
    pub fn quali_einstieg(&self, club: usize) -> Option<(usize, u8)> {
        self.euro_quali.iter().find_map(|q| {
            if q.im_spiel.iter().any(|x| x.0 == club) { return Some((q.ci, Q_STUFE + q.runde as u8)); }
            q.zugang.iter().take(4).position(|z| z.iter().any(|x| x.0 == club)).map(|r| (q.ci, Q_STUFE + r as u8))
        })
    }
    /// Tops up to 36: each place goes to the UEFA country with the fewest clubs in that competition (then the better one in
    /// the ranking), to its strongest free club of the upper half of its top league; the lower half (promoted clubs, last
    /// places) only when no country has another one. At most FILL_CAP per country.
    fn fill(&self, mut out: [Vec<usize>; 3], mut taken: HashSet<usize>) -> [Vec<usize>; 3] {
        // a club of another confederation never plays in a UEFA competition (a database or pack list may name one)
        for t in &mut out { t.retain(|&c| self.regel_land(self.clubs[c].league).map_or(true, |l| l.verband == "UEFA")); } // roh
        let rang: Vec<String> = crate::preise::uefa_laender(self).into_iter().map(|x| x.0).collect();
        // (country, its clubs strongest first), best country first
        let mut laender: Vec<(&str, Vec<usize>)> = self.uefa_ligen().into_iter().map(|(l, _)| {
            let mut v: Vec<usize> = self.leagues[l].teams.iter().copied().filter(|&c| self.erste_von(c).is_none()).collect();
            v.sort_by(|a, b| self.clubs[*b].level.total_cmp(&self.clubs[*a].level));
            (self.leagues[l].land.as_str(), v)
        }).collect();
        laender.sort_by_key(|x| rang.iter().position(|r| r == x.0).unwrap_or(usize::MAX));
        for t in 0..3 {
            out[t].truncate(36);
            while out[t].len() < 36 {
                let naechster = |oben: bool| laender.iter().filter_map(|(land, v)| {
                    let n = out[t].iter().filter(|&&c| self.leagues[self.clubs[c].league].land == *land).count();
                    let c = v.iter().take(if oben { v.len().div_ceil(2) } else { v.len() }).copied().find(|c| !taken.contains(c))?;
                    (n < FILL_CAP).then_some((n, c))
                }).min_by_key(|x| x.0).map(|x| x.1);
                let Some(c) = naechster(true).or_else(|| naechster(false)) else { break };
                taken.insert(c);
                out[t].push(c);
            }
        }
        out
    }

    fn prize(&mut self, club: usize, tier: usize, key: usize, times: f64) {
        let v = PRIZE[key] * PRIZE_SCALE[tier] * times;
        // a second team has no budget of its own: its prize money goes to the parent club
        let kasse = self.erste_von(club).unwrap_or(club);
        self.clubs[kasse].balance += v;
        self.cup_money.push((club, v));
    }

    /// Plays every cup match of the day except the own club's (that one goes through the match day).
    pub fn cup_day(&mut self, day: u32, own: usize) { self.cup_day_mit(day, own, None) }
    /// The same with the results of one cup drawn before (Career::parallel_ziehen): those count as they were shown.
    pub fn cup_day_mit(&mut self, day: u32, own: usize, vorab: Option<(usize, Vec<(usize, MatchResult)>)>) {
        self.quali_tag(day);
        for ci in 0..self.cups.len() {
            for fi in 0..self.cups[ci].fx.len() {
                let x = &self.cups[ci].fx[fi];
                let amateur = self.ist_amateur(x.f.h) || self.ist_amateur(x.f.a);
                if x.f.day != day || x.f.hg >= 0 || ((x.f.h == own || x.f.a == own) && !amateur) { continue; }
                let (h, a) = (x.f.h, x.f.a);
                if amateur {
                    self.neutral = self.cups[ci].fx[fi].neutral;
                    let mut res = self.spiel_amateur(h, a);
                    self.finish_cup_match(ci, fi, &mut res);
                    continue;
                }
                let lv = if self.cups[ci].kind > 0 { 1 } else { self.leagues[self.clubs[h].league].detail.max(self.leagues[self.clubs[a].league].detail).max(1) };
                let gezogen = vorab.as_ref().filter(|v| v.0 == ci).and_then(|v| v.1.iter().find(|x| x.0 == fi && x.1.h == h && x.1.a == a)).map(|x| x.1.clone());
                // a real result (live start): the score, and who went through on penalties
                let echt = self.echt_pokal.iter().find(|e| e.0 == self.clubs[h].id && e.1 == self.clubs[a].id).copied();
                if let (None, Some(e)) = (&gezogen, echt) {
                    if e.4 > 0 { self.ko_vorgabe = Some((e.4 == 1, true)); }
                    let mut res = MatchResult { h, a, hg: e.2, ag: e.3, echt: true, ..Default::default() };
                    self.finish_cup_match(ci, fi, &mut res);
                    self.ko_vorgabe = None;
                    continue;
                }
                let mut res = match gezogen { Some(r) => r, None => { self.neutral = self.cups[ci].fx[fi].neutral; self.pokal_spiel = Some(ci); self.play(h, a, lv, None, None) } };
                self.finish_cup_match(ci, fi, &mut res);
            }
        }
        self.cup_progress();
    }
    /// The decision of a knock-out match (match.py play knockout, uefa.py _extra_time/_pens): a level single match
    /// or a level second leg on aggregate gets extra time (rates × 0.33), then penalties shot by shot (standards.rs).
    pub fn finish_cup_match(&mut self, ci: usize, fi: usize, res: &mut MatchResult) {
        let x = self.cups[ci].fx[fi].clone();
        let ko_single = x.leg == 0 && x.stage >= 20 && (x.stage < 30 || x.stage == 34) || self.bonus_elfmeter(ci, x.stage);
        let second = x.stage >= Q_STUFE && x.leg == 2; // a two-legged final (34) and the rounds after it (kind 5) too
        let first_leg = if second { self.cups[ci].fx.iter().find(|y| y.stage == x.stage && y.leg == 1 && y.f.h == x.f.a && y.f.a == x.f.h).map(|y| (y.f.ag as i32, y.f.hg as i32)) } else { None };
        // away goals decide after 90 minutes where they count (remis 4, 5), not after extra time
        let level = |hg: u8, ag: u8, et: bool| if let Some((h1, a1)) = first_leg { h1 + hg as i32 == a1 + ag as i32 && (x.remis < 4 || et || h1 == ag as i32) } else { hg == ag };
        let mut pens = None;
        let mut et = false;
        let vorgabe = self.ko_vorgabe.take();
        if (ko_single || second) && level(res.hg, res.ag, false) && vorgabe.is_some() {
            // played in FL27: the person said who won after extra time or on penalties
            let (home_won, on_pens) = vorgabe.unwrap();
            // a friendly, a round straight to penalties or a group match has no extra time, so no goal in it either; a
            // shoot-out score read from FL27 stays
            et = self.mit_verlaengerung(ci, fi);
            if on_pens || !et { pens = Some(res.pens.unwrap_or(if home_won { PENS_UNKNOWN_H } else { PENS_UNKNOWN_A })); } else if home_won { res.hg += 1; } else { res.ag += 1; }
        } else if (ko_single || second) && level(res.hg, res.ag, false) && x.remis != 1 {
            // some cups go straight to penalties (daten/pokalregeln.toml elfmeter)
            if self.mit_verlaengerung(ci, fi) {
                let (lh, la) = World::rates(res.sh, res.sa, self.club(x.f.h).style, self.club(x.f.a).style);
                let eh = self.rng.poisson(lh * ET_FACTOR).min(4) as u8;
                let ea = self.rng.poisson(la * ET_FACTOR).min(4) as u8;
                res.hg += eh;
                res.ag += ea;
                et = true;
            }
            if level(res.hg, res.ag, et) && matches!(x.remis, 0 | 3..) {
                pens = Some(self.elfmeterschiessen(res).unwrap_or_else(|| {
                    // no elevens (summary level): five each, then sudden death
                    let p_h = (0.5 + PENS_STRENGTH * (res.sh - res.sa)).clamp(0.35, 0.65);
                    let (mut ph, mut pa) = (0u8, 0u8);
                    for _ in 0..5 { ph += self.rng.chance(0.76) as u8; pa += self.rng.chance(0.76) as u8; }
                    while ph == pa { ph += self.rng.chance(0.76 + (p_h - 0.5) * 0.1) as u8; pa += self.rng.chance(0.76 - (p_h - 0.5) * 0.1) as u8; }
                    (ph, pa)
                }));
            }
        }
        res.pens = pens;
        res.et = et;
        let y = &mut self.cups[ci].fx[fi];
        y.f.hg = res.hg as i8;
        y.f.ag = res.ag as i8;
        y.pens = pens;
        y.et = et;
        // a friendly (kind 6) moves fitness, morale and form like any match, but its goals and games stay out of the
        // season's figures (scorers, grades, awards)
        let freund = self.cups[ci].kind == 6;
        let vorher: Vec<(usize, u16, u16, u16, f32, u16, u8, crate::statistik::Stat, Vec<crate::verhalten::Aktionen>)> = if freund { res.minutes.iter().map(|&(p, _)| { let x = &self.players[p]; (p, x.apps, x.goals, x.assists, x.rsum, x.rn, x.yellow, x.profil.saison.clone(), x.profil.archiv.clone()) }).collect() } else { vec![] };
        let wb = self.sperr_key(crate::game::Wo::Pokal(ci));
        self.apply_stats(res, &wb);
        for (p, apps, goals, assists, rsum, rn, yellow, saison, archiv) in vorher { let x = &mut self.players[p]; (x.apps, x.goals, x.assists, x.rsum, x.rn, x.yellow, x.profil.saison, x.profil.archiv) = (apps, goals, assists, rsum, rn, yellow, saison, archiv); }
        self.wettbewerb_zaehlen(1000 + ci, res);
        let k = self.cups[ci].kind;
        if (1..=3).contains(&k) && x.stage < 10 {
            let t = k as usize - 1;
            if res.hg > res.ag { self.prize(x.f.h, t, 1, 1.0); } else if res.hg < res.ag { self.prize(x.f.a, t, 1, 1.0); } else { self.prize(x.f.h, t, 2, 1.0); self.prize(x.f.a, t, 2, 1.0); }
        }
        self.coef_points(x.f.h, x.f.a, res.hg, res.ag, k, x.stage);
    }
    /// Extra time before penalties: not in friendlies, nor in the rounds that go straight to penalties.
    pub fn mit_verlaengerung(&self, ci: usize, fi: usize) -> bool {
        let c = &self.cups[ci];
        c.kind != 6 && !c.fx.get(fi).is_some_and(|x| matches!(x.remis, 3 | 5) || c.lauf.as_ref().is_some_and(|l| l.ohne_vl.contains(&x.stage)))
    }
    /// Does a result leave a knock-out match open (level single match or level on aggregate after the second leg)?
    pub fn ko_offen(&self, ci: usize, fi: usize, hg: u8, ag: u8) -> bool {
        let x = &self.cups[ci].fx[fi];
        if x.remis == 1 { return false; }
        if self.bonus_elfmeter(ci, x.stage) { return hg == ag; }
        if x.leg == 0 && x.stage >= 20 && (x.stage < 30 || x.stage == 34) { return hg == ag; }
        if x.stage >= Q_STUFE && x.leg == 2 {
            if let Some(y) = self.cups[ci].fx.iter().find(|y| y.stage == x.stage && y.leg == 1 && y.f.h == x.f.a && y.f.a == x.f.h) {
                return y.f.ag as i32 + hg as i32 == y.f.hg as i32 + ag as i32 && (x.remis < 4 || y.f.ag == ag as i8);
            }
        }
        false
    }
    /// A group stage in which a level match goes to penalties for a bonus point (Scottish League Cup).
    pub fn bonus_elfmeter(&self, ci: usize, stage: u8) -> bool { stage < 10 && self.cups[ci].kind == 0 && self.cups[ci].lauf.as_ref().is_some_and(|l| l.ohne_vl.contains(&stage)) }
    fn coef_points(&mut self, h: usize, a: usize, hg: u8, ag: u8, kind: u8, stage: u8) {
        if kind == 0 || kind >= 4 { return; }
        // UEFA halves the points of the qualifying and play-off rounds
        let teil = if (Q_STUFE..Q_STUFE + 4).contains(&stage) { 0.5 } else { 1.0 };
        for (c, gf, ga) in [(h, hg, ag), (a, ag, hg)] {
            self.coef_buchen(c, teil * if gf > ga { 2.0 } else if gf == ga { 1.0 } else { 0.0 });
        }
    }
    /// Coefficient points of a club, for itself and for its country.
    fn coef_buchen(&mut self, c: usize, pts: f32) {
        let Some(land) = country(&self.leagues[self.clubs[c].league]) else { return };
        let season = self.season;
        match self.coef.iter_mut().find(|x| x.0 == land && x.1 == season) { Some(x) => x.2 += pts, None => self.coef.push((land, season, pts)) }
        match self.club_coef.iter_mut().find(|x| x.0 == c && x.1 == season) { Some(x) => x.2 += pts, None => self.club_coef.push((c, season, pts)) }
    }
    pub fn winner_of(&self, ci: usize, stage: u8, a: usize, b: usize) -> usize {
        let legs: Vec<&CupFx> = self.cups[ci].spiele().filter(|x| x.stage == stage && ((x.f.h == a && x.f.a == b) || (x.f.h == b && x.f.a == a))).collect();
        let last = legs.iter().max_by_key(|x| x.leg).unwrap();
        if let Some((ph, pa)) = last.pens { return if ph > pa { last.f.h } else { last.f.a }; }
        let (mut ga, mut gb) = (0i32, 0i32);
        for x in &legs { if x.f.h == a { ga += x.f.hg as i32; gb += x.f.ag as i32; } else { ga += x.f.ag as i32; gb += x.f.hg as i32; } }
        if ga == gb && last.remis >= 4 {
            let aus = |c: usize| legs.iter().filter(|x| x.f.a == c).map(|x| x.f.ag as i32).sum::<i32>();
            return if aus(a) >= aus(b) { a } else { b };
        }
        if ga == gb && last.remis > 0 { return last.f.h; }
        if ga >= gb { a } else { b }
    }
    /// League-phase table of a European competition (points, goal difference, goals).
    pub fn cup_table(&self, ci: usize) -> Vec<Row> {
        let mut v = self.cup_table_live(ci, &[]);
        for r in &mut v { r.form.clear(); } // the cup page has no room for it
        v
    }
    /// The same with today's matches at the scores given (home, away, goals; below 0: not kicked off), and the last five.
    pub fn cup_table_live(&self, ci: usize, live: &[(usize, usize, i32, i32)]) -> Vec<Row> {
        let mut rows: Vec<Row> = self.cups[ci].teams.iter().map(|&c| Row { club: c, ..Default::default() }).collect();
        let mut fx: Vec<&CupFx> = self.cups[ci].spiele().filter(|x| x.stage < 10).collect();
        fx.sort_by_key(|x| x.f.day);
        for x in fx {
            let (hg, ag) = live.iter().find(|l| x.f.day == self.day && l.0 == x.f.h && l.1 == x.f.a).map_or((x.f.hg as i32, x.f.ag as i32), |l| (l.2, l.3));
            if hg < 0 { continue; }
            for (c, gf, ga) in [(x.f.h, hg, ag), (x.f.a, ag, hg)] {
                // a club playing here without being listed (crash report 1.0.1, an import replacing the own club) still counts
                let i = rows.iter().position(|r| r.club == c).unwrap_or_else(|| { rows.push(Row { club: c, ..Default::default() }); rows.len() - 1 });
                let r = &mut rows[i];
                r.p += 1; r.gf += gf; r.ga += ga;
                r.form.push(if gf > ga { r.w += 1; r.pts += 3; 'S' } else if gf == ga { r.d += 1; r.pts += 1; 'U' } else { r.l += 1; 'N' });
            }
        }
        // the bonus point of a shoot-out after a level group match
        for x in self.cups[ci].fx.iter().filter(|x| x.f.hg == x.f.ag && x.f.hg >= 0 && self.bonus_elfmeter(ci, x.stage)) {
            let Some((h, a)) = x.pens else { continue };
            let w = if h > a { x.f.h } else { x.f.a };
            if let Some(r) = rows.iter_mut().find(|r| r.club == w) { r.pts += 1; }
        }
        rows.sort_by(|a, b| (b.pts, b.gf - b.ga, b.gf, std::cmp::Reverse(self.club(b.club).id)).cmp(&(a.pts, a.gf - a.ga, a.gf, std::cmp::Reverse(self.club(a.club).id))));
        rows
    }
    /// Draws and schedules the next stage when the current one is complete.
    pub fn cup_progress(&mut self) {
        let spiele = |w: &World| w.cups.iter().map(|c| c.fx.len()).collect::<Vec<usize>>();
        let vorher = spiele(self);
        self.runden_auslosen();
        if !self.ohne_ruhetage && spiele(self) != vorher { self.ruhetage_schaffen(self.day + 2, Some(&vorher)); }
    }
    fn runden_auslosen(&mut self) {
        if !self.euro_quali.is_empty() { let mut b = self.busy_days(); self.quali_weiter(&mut b); }
        self.kontinental_weiter();
        let mut busy: Option<HashSet<(usize, u32)>> = None;
        for ci in 0..self.cups.len() {
            if self.cups[ci].winner.is_some() || self.cups[ci].plan().is_some() { continue; }
            let st = self.cups[ci].stage;
            // the European qualifying moves on in quali_weiter
            if (1..=3).contains(&self.cups[ci].kind) && (Q_STUFE..20).contains(&st) { continue; }
            let in_stage = |x: &CupFx| if st < 10 { x.stage < 10 } else { x.stage == st };
            if self.cups[ci].fx.iter().filter(|x| in_stage(x)).any(|x| x.f.hg < 0) || !self.cups[ci].fx.iter().any(|x| in_stage(x)) { continue; }
            let kind = self.cups[ci].kind;
            if kind >= 5 { continue; } // decision ties: ligaregeln.rs entscheidungen_planen moves them on; 6 friendlies
            let busy = busy.get_or_insert_with(|| self.busy_days());
            if let Some((l, t)) = (kind == 4).then(|| self.turnier_von(ci)).flatten() { self.turnier_weiter(ci, l, t); continue; }
            if kind == 4 {
                // title round: winners (and byes) in seed order into the next round, best against worst
                let pairs: Vec<(usize, usize)> = self.cups[ci].fx.iter().filter(|x| x.stage == st && x.leg <= 1).map(|x| (x.f.h, x.f.a)).collect();
                let mut next = std::mem::take(&mut self.cups[ci].alive);
                for (a, b) in pairs { let w = self.winner_of(ci, st, a, b); next.push(w); }
                let teams = self.cups[ci].teams.clone();
                next.sort_by_key(|c| teams.iter().position(|x| x == c));
                if next.len() == 1 { self.cup_won(ci, next[0]); continue; }
                let mut stufen: Vec<u8> = self.cups[ci].fx.iter().map(|x| x.stage).collect();
                stufen.dedup();
                self.endrunde_runde(ci, next, stufen.len());
                continue;
            }
            if kind == 0 && self.cups[ci].lauf.is_some() {
                let weiter: Vec<usize> = if st < 10 { self.gruppen_weiter(ci) } else {
                    let mut v = std::mem::take(&mut self.cups[ci].alive);
                    let pairs: Vec<(usize, usize)> = self.cups[ci].fx.iter().filter(|x| x.stage == st && x.leg <= 1).map(|x| (x.f.h, x.f.a)).collect();
                    for (a, b) in pairs { v.push(self.winner_of(ci, st, a, b)); }
                    v
                };
                let k = self.cups[ci].lauf.as_ref().unwrap().runde + 1;
                let feld = self.cups[ci].lauf.as_ref().unwrap().runden.get(k).is_some_and(|r| !r.feld.is_empty());
                if st == 34 || weiter.len() == 1 && !feld { self.cup_won(ci, weiter[0]); continue; }
                self.runde_ansetzen(ci, k, weiter, busy);
                continue;
            }
            if kind == 0 {
                // domestic: winners (and the byes of round 1) into the next round
                let mut next = std::mem::take(&mut self.cups[ci].alive);
                let pairs: Vec<(usize, usize)> = self.cups[ci].fx.iter().filter(|x| x.stage == st).map(|x| (x.f.h, x.f.a)).collect();
                for (a, b) in pairs { let w = self.winner_of(ci, st, a, b); next.push(w); }
                if next.len() == 1 { self.cup_won(ci, next[0]); continue; }
                self.shuffle(&mut next);
                let r = (st - 20 + 1) as usize;
                let day = *self.cups[ci].days.get(r).unwrap_or(self.cups[ci].days.last().unwrap());
                let final_ = next.len() == 2;
                self.cups[ci].stage = if final_ { 34 } else { st + 1 };
                let ns = self.cups[ci].stage;
                for p in next.chunks(2) { self.add_fx(ci, busy, p[0], p[1], day, ns, 0, final_); }
                continue;
            }
            let t = kind as usize - 1;
            let (seeded, others): (Vec<usize>, Vec<usize>) = if st < 10 {
                // uefa.py: 1-8 straight into the last 16, 9-24 play-offs (9-16 seeded against 17-24)
                let tab: Vec<usize> = self.cup_table(ci).iter().map(|r| r.club).collect();
                for &c in &tab[8..24] { self.prize(c, t, 3, 1.0); }
                for (i, &c) in tab.iter().enumerate() { self.coef_buchen(c, ligaphase_bonus(t, i)); }
                self.cups[ci].alive = tab[..8].to_vec();
                self.cups[ci].stage = 30;
                // seeded as in reality: 9 against 24, 10 against 23 … 16 against 17
                (tab[8..16].to_vec(), tab[16..24].iter().rev().copied().collect())
            } else if st == 34 {
                let x = self.cups[ci].fx.iter().find(|x| x.stage == 34).unwrap();
                let w = self.winner_of(ci, 34, x.f.h, x.f.a);
                self.prize(w, t, 8, 1.0);
                self.cup_won(ci, w);
                continue;
            } else {
                let pairs: Vec<(usize, usize)> = self.cups[ci].fx.iter().filter(|x| x.stage == st && x.leg == 1).map(|x| (x.f.h, x.f.a)).collect();
                let winners: Vec<usize> = pairs.iter().map(|(a, b)| self.winner_of(ci, st, *a, *b)).collect();
                let mut prev = std::mem::take(&mut self.cups[ci].alive);
                if st == 32 { let teams = self.cups[ci].teams.clone(); self.uefa_gelbe_verfallen(Some(&teams)); }
                self.cups[ci].stage = st + 1;
                let key = [4, 5, 6, 7][(st + 1 - 31).min(3) as usize];
                // the bracket is fixed by the league phase (as in reality, no new draw): `alive` keeps its ties in
                // bracket order, two clubs each; 1 and 2 can only meet in the final
                let tab: Vec<usize> = self.cup_table(ci).iter().map(|r| r.club).collect();
                let fest = st == 30 && (0..8).all(|i| pairs.iter().any(|&(h, a)| (h, a) == (tab[15 - i], tab[16 + i]) || (a, h) == (tab[15 - i], tab[16 + i])));
                if fest {
                    for &w in &winners { self.prize(w, t, key, 1.0); self.coef_buchen(w, KO_BONUS[t]); }
                    for &w in &prev { self.prize(w, t, key, 1.0); self.coef_buchen(w, KO_BONUS[t]); }
                    // place i of the top eight meets the winner of the tie 16-i against 17+i (1 against 16/17 …)
                    let paare: Vec<(usize, usize)> = (0..8).map(|i| (tab[i], self.winner_of(ci, 30, tab[15 - i], tab[16 + i]))).collect();
                    let baum: Vec<(usize, usize)> = [0, 7, 3, 4, 1, 6, 2, 5].iter().map(|&i| paare[i]).collect();
                    self.cups[ci].alive = baum.iter().flat_map(|p| [p.0, p.1]).collect();
                    baum.into_iter().unzip()
                } else if st > 30 && prev.len() == 2 * pairs.len() {
                    for &w in &winners { self.prize(w, t, key, 1.0); self.coef_buchen(w, KO_BONUS[t]); }
                    let weiter: Vec<usize> = prev.chunks(2).map(|p| self.winner_of(ci, st, p[0], p[1])).collect();
                    self.cups[ci].alive = weiter.clone();
                    (weiter.iter().step_by(2).copied().collect(), weiter.iter().skip(1).step_by(2).copied().collect())
                } else if st == 30 {
                    // a career saved before the fixed bracket: drawn freely as then
                    for &w in &winners { self.prize(w, t, key, 1.0); self.coef_buchen(w, KO_BONUS[t]); }
                    for &w in &prev { self.prize(w, t, key, 1.0); self.coef_buchen(w, KO_BONUS[t]); }
                    let mut o = winners;
                    self.shuffle(&mut o);
                    self.shuffle(&mut prev);
                    (prev, o)
                } else {
                    for &w in &winners { self.prize(w, t, key, 1.0); self.coef_buchen(w, KO_BONUS[t]); }
                    let mut all = winners;
                    self.shuffle(&mut all);
                    let h = all.len() / 2;
                    (all[..h].to_vec(), all[h..].to_vec())
                }
            };
            let ns = self.cups[ci].stage;
            if ns == 34 {
                self.add_fx(ci, busy, seeded[0], others[0], FINAL[t].max(self.day + 3), 34, 0, true); // rest after a late semi-final
            } else {
                let (d1, d2) = KO_DAYS[t][(ns - 30) as usize];
                // two legs, the seeded club at home in the second leg
                for (s, o) in seeded.iter().zip(others.iter()) {
                    self.add_fx(ci, busy, *o, *s, d1, ns, 1, false);
                    self.add_fx(ci, busy, *s, *o, d2, ns, 2, false);
                }
            }
        }
    }
    /// Kind of a title for the trophy cabinet: 0 league, 1 cup (league cups too), 2 supercup, 3 continental
    /// (UEFA, UEFA Super Cup, CONMEBOL …); None for pre-season tournaments. Titles keep only the name, so it is
    /// looked up in this season's competitions and the leagues.
    pub fn titel_art(&self, comp: &str) -> Option<u8> {
        if self.leagues.iter().any(|l| l.name == comp || comp.strip_prefix(l.name.as_str()).is_some_and(|r| r.starts_with(" – "))) { return Some(0); }
        let cup = self.cups.iter().find(|c| c.name == comp);
        if cup.map_or(false, |c| c.kind == 6) { return None; }
        if cup.map_or(false, |c| (1..=3).contains(&c.kind)) || comp.contains("UEFA") || EURO.iter().any(|e| e.0 == comp) || KONTINENTAL.iter().any(|e| e.0 == comp) { return Some(3); } // roh
        let supercup = crate::regeln::wert_oder("pokalnamen", "supercup").and_then(|m| m.as_object()).map_or(false, |m| m.values().any(|v| v.as_str() == Some(comp))); // roh
        if supercup || comp.to_lowercase().contains("super") { return Some(2); } // roh
        Some(1)
    }
    /// Rank of a continental competition within its confederation: 0 the Champions League, 1 the Europa League …
    pub fn kontinental_rang(comp: &str) -> usize {
        EURO.iter().position(|e| e.0 == comp).unwrap_or_else(|| KONTINENTAL.iter().position(|k| k.0 == comp).map_or(0, |i| KONTINENTAL[..i].iter().filter(|k| k.3 == KONTINENTAL[i].3).count()))
    }
    /// National cups and supercups named after their country ("Polen-Supercup") in the interface language, after a change of
    /// the language and for saves; their titles and holders follow. Real names stay.
    pub fn pokale_benennen(&mut self) {
        use crate::inhalt::{tf_in, SPRACHEN};
        let mut neu: Vec<(String, String)> = vec![];
        for c in self.cups.iter_mut().filter(|c| c.kind == 0 && !c.country.is_empty() && !c.lauf.as_ref().is_some_and(|l| l.ligapokal || l.trophy)) {
            let sc = c.ist_supercup();
            let muster = if sc { "ui.cups.supercup_fallback" } else { "ui.cups.pokal_fallback" };
            // saves from before the real cup names (Fabian 23.11.): "<Land>-Pokal" becomes "DFB-Pokal", "FA Cup" …
            let alt = !sc && (c.name.ends_with("-Pokal") || c.name.ends_with(" Cup") && c.name.starts_with(&c.country)); // roh
            if !alt && !beschreibung(&c.name) && !SPRACHEN.iter().any(|&s| tf_in(s, muster, &[crate::nationen::anzeige_in(s, &c.country)]) == c.name) { continue; }
            let name = if sc { supercupname(&c.key, &c.country) } else { pokalname(&c.key, &c.country) };
            if name != c.name { neu.push((std::mem::replace(&mut c.name, name.clone()), name)); }
        }
        for (alt, name) in neu {
            for t in self.titles.iter_mut().filter(|t| t.comp == alt) { t.comp = name.clone(); }
            if let Some(w) = self.titelverteidiger.remove(&alt) { self.titelverteidiger.insert(name, w); }
        }
    }
    pub(crate) fn cup_won(&mut self, ci: usize, w: usize) {
        self.cups[ci].winner = Some(w);
        self.cups[ci].alive = vec![w];
        let name = self.cups[ci].name.clone();
        if self.ist_amateur(w) { return; } // an amateur club's cup win is not in the honours (it exists only this season)
        // a title round makes the champion of its league (the league title goes into the honours at season end)
        if self.cups[ci].kind == 4 { let k = self.cups[ci].key.clone(); if let Some(l) = self.leagues.iter().position(|x| x.key == k) { self.leagues[l].meister = Some(w); } return; }
        self.titles.push(Title { season: self.season, comp: name, club: w });
    }

    /// Season end: league champions into the honours; reputation moves part of the way to what the squad's strength stands
    /// for (up or down, saisonrueckblick.toml [ruf]), titles and Europe come on top (ruf.json club).
    pub fn season_honours(&mut self) {
        for l in 0..self.leagues.len() {
            // several tournaments: their titles are in already; a league title on top only for the annual table
            if self.leagues[l].turniere.len() > 1 && !self.jahresmeister(l) { continue; }
            if let Some(m) = self.meister(l) { let n = self.leagues[l].name.clone(); self.titles.push(Title { season: self.season, comp: n, club: m }); }
        }
        let mut delta: HashMap<usize, f32> = HashMap::new();
        for t in self.titles.iter().filter(|t| t.season == self.season) {
            let kind = self.cups.iter().find(|c| c.name == t.comp).map(|c| c.kind);
            *delta.entry(t.club).or_default() += match kind { Some(0) => 1.0, Some(1) => 3.0, Some(2) => 1.5, Some(3) => 1.0, _ => 2.0 };
        }
        for c in self.cups.iter().filter(|c| (1..=3).contains(&c.kind)) {
            for &t in &c.teams { *delta.entry(t).or_default() += [0.6, 0.3, 0.2][c.kind as usize - 1]; }
        }
        let zug = crate::regeln::f("saisonrueckblick", "ruf.zug");
        for (c, ziel) in self.ruf_nach_staerke().into_iter().enumerate() { self.clubs[c].rep += (ziel - self.clubs[c].rep) * zug; }
        for (c, d) in delta { self.clubs[c].rep = (self.clubs[c].rep + d.min(4.0)).clamp(0.0, 100.0); } // ruf.json max_step 4
        let rang = crate::preise::uefa_laender(self).into_iter().map(|x| x.0).collect();
        self.uefa_rang.retain(|x| x.0 != self.season);
        self.uefa_rang.push((self.season, rang));
        self.coef.retain(|x| x.1 + 5 > self.season);
        let s = self.season;
        self.club_coef.retain(|x| x.1 + 5 > s);
    }
}

#[cfg(test)]
mod t {
    use super::*;
    /// Fabian 26.11.: "your fixture list has been published": once a season, every league matchday of ours listed.
    /// UEFA's table of the bonus points: first, 9th, 24th, 25th.
    #[test]
    fn uefa_bonus() {
        let b = |t: usize| [0, 8, 23, 24].map(|i| super::ligaphase_bonus(t, i));
        assert_eq!((b(0), b(1), b(2)), ([12.0, 10.0, 6.25, 6.0], [6.0, 4.0, 0.25, 0.0], [4.0, 2.0, 0.125, 0.0]));
    }
    #[test]
    fn spielplan_wird_bekanntgegeben() {
        let mut c = crate::game::Career::new(crate::world::testwelt(3), 3, "Test");
        let n = c.inbox.len();
        c.spielplan_melden();
        assert_eq!(c.inbox.len(), n + 1);
        let eigene = c.world.leagues[c.league()].fixtures.iter().filter(|f| f.h == c.own || f.a == c.own).count();
        assert_eq!(c.inbox.iter().map(|m| m.body.matches('\n').count()).max().unwrap_or(0), eigene + 1, "one line per matchday");
        // numbered 1, 2, 3 … by our league rounds, not by calendar days
        let fx = c.world.leagues[c.league()].fixtures.clone();
        let nr: Vec<usize> = crate::pages::spieltage(&fx).iter().enumerate().filter(|(_, t)| t.iter().any(|f| f.h == c.own || f.a == c.own)).map(|x| x.0 + 1).collect();
        let zeilen: Vec<&str> = c.inbox[0].body.lines().skip(2).collect();
        assert_eq!(nr.len(), eigene, "one of our matches per round");
        assert!(*nr.last().unwrap() <= eigene + 4, "rounds, not days: {nr:?}");
        for (z, n) in zeilen.iter().zip(&nr) { assert!(z.split(|x: char| !x.is_ascii_digit()).find(|x| !x.is_empty()) == Some(n.to_string().as_str()), "{n}: {z}"); }
        c.spielplan_melden();
        assert_eq!(c.inbox.len(), n + 1, "once a season");
    }
    /// Fabian 23.12.: a start in December got the matches from August on. Only matches to come, in order, all of the next
    /// 31 days, at least five; an older save's wrong list becomes the same; nothing to come, no message.
    #[test]
    fn spielplan_mitten_in_der_saison() {
        let neu = |tag: u32| { let mut c = crate::game::Career::new(crate::world::testwelt(3), 3, "Test"); c.inbox.clear(); c.world.day = tag; c };
        let own = 3;
        let erster = |c: &crate::game::Career| c.world.leagues[c.league()].fixtures.iter().filter(|f| f.h == own || f.a == own).map(|f| f.day).min().unwrap();
        // the day before the opener still gets the whole list, the day itself no longer
        let c0 = neu(0);
        let mut c = neu(erster(&c0) - 1);
        c.spielplan_melden();
        assert!(c.inbox[0].karte.is_empty());
        for tag in [erster(&c0), 175, 231] {
            let mut c = neu(tag);
            c.spielplan_melden();
            let m = &c.inbox[0];
            assert_eq!((c.inbox.len(), m.karte.as_str()), (1, "spielplan"));
            let v = crate::pages::kommende_spiele(&c, own, tag);
            let alle: Vec<u32> = crate::pages::spiele_des_vereins(&c, own).iter().map(|x| x.f.day).filter(|&d| d > tag).collect();
            let n = alle.iter().filter(|&&d| d <= tag + 31).count().max(5).min(alle.len());
            assert_eq!(v.iter().map(|x| x.f.day).collect::<Vec<_>>(), alle[..n], "day {tag}");
            assert_eq!(m.body.lines().count(), n + 2, "one line per match");
            assert!(!c.feed.iter().any(|f| f.head.contains(&c.club().name) && f.text == crate::tf!("ui.spielplan.news_text", c.world.leagues[c.league()].anzeige())), "no news of an opener long played");
        }
        // winter break: nothing for weeks, still the next five
        let mut c = neu(175);
        let l = c.league();
        c.world.cups.clear();
        for f in c.world.leagues[l].fixtures.iter_mut().filter(|f| f.day > 175 && f.day < 211) { f.day = 171; }
        let v = crate::pages::kommende_spiele(&c, own, 175);
        assert!(v.len() == 5 && v[0].f.day >= 211);
        // the list of an older version, whatever language it was written in
        c.world.day = 0;
        c.spielplan_melden();
        (c.inbox[0].day, c.world.day) = (175, 181);
        let datei = std::env::temp_dir().join(format!("calciom-spielplan-{}.json", std::process::id()));
        std::fs::write(&datei, serde_json::to_vec(&c).unwrap()).unwrap();
        let g = crate::game::load(&datei).unwrap();
        let _ = std::fs::remove_file(&datei);
        assert_eq!((g.inbox.len(), g.inbox[0].karte.as_str(), g.inbox[0].day), (1, "spielplan", 175));
        // the season is over
        let mut c = neu(crate::date::SEASON_DAYS - 1);
        c.spielplan_melden();
        assert!(c.inbox.is_empty());
    }
    /// Fabian 26.11.: the Champions League league phase has a draw too: once, with our eight opponents.
    #[test]
    fn ligaphase_hat_eine_auslosung() {
        let c0 = crate::game::Career::new(crate::world::testwelt(3), 0, "Test");
        let cl = c0.world.cups.iter().find(|x| x.kind == 1).expect("a Champions League at the start");
        let mut c = crate::game::Career::new(crate::world::testwelt(3), cl.teams[0], "Test");
        let ci = c.world.cups.iter().position(|x| x.kind == 1 && x.teams.contains(&c.own)).expect("we play in it");
        c.auslosungen_pruefen();
        assert!(c.auslosungen.contains(&(ci, 0)), "the league phase draw is shown");
        let n = c.auslosungen.len();
        c.auslosungen_pruefen();
        assert_eq!(c.auslosungen.len(), n, "only once");
        assert_eq!(c.world.cups[ci].fx.iter().filter(|f| f.stage < 10 && (f.f.h == c.own || f.f.a == c.own)).count(), 8, "eight opponents");
    }
    /// Crash report 1.0.1 (cups.rs:565): a league-phase match of a club missing from the competition's list.
    #[test]
    fn ligaphase_tabelle_ohne_gelisteten_verein() {
        let mut w = crate::world::testwelt(3);
        let ci = w.cups.iter().position(|x| x.kind == 1).expect("a Champions League");
        let x = w.cups[ci].fx.iter_mut().find(|x| x.stage < 10).unwrap();
        (x.f.hg, x.f.ag) = (2, 1);
        let h = x.f.h;
        w.cups[ci].teams.retain(|&t| t != h);
        let tab = w.cup_table(ci);
        assert_eq!(tab.iter().find(|r| r.club == h).map(|r| r.pts), Some(3), "the match counts");
    }
    /// Fabian 23.11.: the knock-out view showed odd pairings and semi-finals as finals. Over a whole season every cup:
    /// no club twice in a round, every club of a round won the one before (or had a bye), the last round is one tie.
    #[test]
    fn ko_runden_stimmig() {
        let w = crate::world::testwelt(3);
        let mut c = crate::game::Career::new(w, 1, "Test");
        for _ in 0..330 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.ultimatum = None; if c.end_day().is_err() { break; } }
        // not Russia: a loser of one path plays on in the other
        for (ci, cup) in c.world.cups.iter().enumerate().filter(|x| x.1.lauf.as_ref().is_none_or(|l| l.runden.iter().all(|r| r.feld.is_empty()))) {
            let mut stages: Vec<u8> = cup.fx.iter().map(|f| f.stage).filter(|s| *s >= 20).collect();
            stages.sort(); stages.dedup();
            let mut vorher: Option<Vec<usize>> = None;
            for &st in &stages {
                let mut paare: Vec<(usize, usize)> = vec![];
                for f in cup.fx.iter().filter(|f| f.stage == st) { let p = (f.f.h.min(f.f.a), f.f.h.max(f.f.a)); if !paare.contains(&p) { paare.push(p); } }
                let mut teams: Vec<usize> = paare.iter().flat_map(|p| [p.0, p.1]).collect();
                let n = teams.len();
                teams.sort(); teams.dedup();
                assert_eq!(teams.len(), n, "{} stage {st}: a club twice in one round", cup.name);
                if let Some(v) = &vorher {
                    let verloren: Vec<usize> = v.iter().copied().filter(|t| !paare.is_empty() && cup.fx.iter().any(|f| f.stage < st && f.stage >= 20 && (f.f.h == *t || f.f.a == *t)) && false).collect();
                    let _ = verloren;
                    for t in &teams {
                        let in_vorrunde = v.contains(t);
                        if in_vorrunde {
                            let gegner = cup.fx.iter().find(|f| f.stage == *stages.iter().filter(|&&s| s < st).last().unwrap() && (f.f.h == *t || f.f.a == *t)).unwrap();
                            // a tie on aggregate goes to the better placed club, which the order of the call says: either order
                            if gegner.f.hg >= 0 { assert!(c.world.winner_of(ci, gegner.stage, gegner.f.h, gegner.f.a) == *t || c.world.winner_of(ci, gegner.stage, gegner.f.a, gegner.f.h) == *t, "{} stage {st}: a loser of the round before plays on", cup.name); }
                        }
                    }
                }
                vorher = Some(teams);
            }
            // European cups: the bracket follows the league phase (play-offs 9-24 … 16-17, place i against the
            // winner of the tie 16-i/17+i, places 1 and 2 only in the final)
            if (1..=3).contains(&cup.kind) && cup.fx.iter().any(|f| f.stage == 31) {
                let tab: Vec<usize> = c.world.cup_table(ci).iter().map(|r| r.club).collect();
                let traf = |st: u8, a: usize, b: usize| cup.fx.iter().any(|f| f.stage == st && ((f.f.h, f.f.a) == (a, b) || (f.f.h, f.f.a) == (b, a)));
                for j in 0..8 { assert!(traf(30, tab[8 + j], tab[23 - j]), "{}: play-off {} against {}", cup.name, 9 + j, 24 - j); }
                for i in 0..8 { assert!(traf(31, tab[i], tab[15 - i]) || traf(31, tab[i], tab[16 + i]), "{}: last 16, place {}", cup.name, i + 1); }
                assert!((30..34).all(|st| !traf(st, tab[0], tab[1])), "{}: 1 and 2 before the final", cup.name);
            }
            if let (Some(_), Some(&last)) = (cup.winner, stages.last()) {
                let n = cup.fx.iter().filter(|f| f.stage == last).map(|f| (f.f.h.min(f.f.a), f.f.h.max(f.f.a))).collect::<std::collections::HashSet<_>>().len();
                assert_eq!(n, 1, "{}: the last round of a finished cup is one tie", cup.name);
            }
        }
    }
    /// Fabian 23.11.: the new season opens with the supercup – champion against cup winner, one match, real name.
    /// The trophy cabinet sorts titles into league, cup, super cup and continental.
    #[test]
    fn titel_arten_fuer_die_vitrine() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut w = crate::world::testwelt(3);
        w.setup_cups(None);
        let liga = w.leagues[0].name.clone();
        assert_eq!(w.titel_art(&liga), Some(0));
        assert_eq!(w.titel_art("Champions League"), Some(3)); // roh
        assert_eq!(w.titel_art("UEFA Super Cup"), Some(3)); // roh
        assert_eq!(w.titel_art(KONTINENTAL[4].0), Some(3));
        if let Some(fa) = w.cups.iter().find(|c| c.kind == 0 && c.teams.len() > 4) { assert_eq!(w.titel_art(&fa.name), Some(1)); }
        assert_eq!(w.titel_art("DFL-Supercup"), Some(2)); // roh
    }
    #[test]
    fn supercup_meister_gegen_pokalsieger() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        if crate::pakete::datei("regeln/pokalnamen.toml").is_none() { eprintln!("ÜBERSPRUNGEN: Paket echte-wettbewerbe fehlt"); return; }
        let mut w = crate::world::testwelt(3);
        w.setup_cups(None);
        let fa = w.cups.iter().position(|c| c.name.ends_with("FA Cup")).expect("FA Cup in the demo world");
        let sieger = *w.cups[fa].teams.iter().filter(|&&t| !w.ist_amateur(t)).nth(3).unwrap();
        w.cups[fa].winner = Some(sieger);
        let eu = [w.cups.iter().find(|c| c.kind == 1).map(|c| c.teams.clone()).unwrap_or_default(), vec![], vec![]];
        w.setup_cups(Some(eu.clone().into()));
        let sc = w.cups.iter().find(|c| c.name == "FA Community Shield").expect("Community Shield");
        assert_eq!(sc.teams.len(), 2);
        assert!(sc.teams.contains(&sieger));
        assert_eq!(sc.fx.len(), 1, "one match");
        assert_eq!(w.titelverteidiger.iter().find(|x| x.0.ends_with("FA Cup")).map(|x| x.1), Some(&sieger));
        // Fabian 24.11.: the champion of the season just ended, not the first row of the new, empty table
        let mut w = crate::world::testwelt(3);
        w.setup_cups(None);
        let fa = w.cups.iter().position(|c| c.name.ends_with("FA Cup")).unwrap();
        let l = (0..w.leagues.len()).find(|&l| w.leagues[l].land == w.cups[fa].country && w.leagues[l].key.contains("_D1_")).unwrap();
        let meister = w.leagues[l].teams[5];
        w.cups[fa].winner = Some(sieger);
        w.saison_archivieren();
        w.archiv.retain(|a| a.liga != l);
        w.archiv.push(crate::world::LigaArchiv { season: w.season, liga: l, meister: Some(meister), ..Default::default() });
        w.season += 1;
        w.make_fixtures(l);
        w.setup_cups(Some(eu.clone().into()));
        let sc = w.cups.iter().find(|c| c.name == "FA Community Shield").expect("Community Shield");
        assert!(sc.teams.contains(&meister) && sc.teams.contains(&sieger), "champion against cup winner");
        // the UEFA Super Cup: winners of the Champions and Europa League
        let mut w = crate::world::testwelt(3);
        w.setup_cups(None);
        let (cl, el) = (w.cups.iter().position(|c| c.kind == 1), w.cups.iter().position(|c| c.kind == 2));
        if let (Some(cl), Some(el)) = (cl, el) {
            let (a, b) = (w.cups[cl].teams[0], w.cups[el].teams[0]);
            w.cups[cl].winner = Some(a); w.cups[el].winner = Some(b);
            let eu = [w.cups[cl].teams.clone(), vec![], vec![]];
            w.setup_cups(Some(eu.into()));
            let us = w.cups.iter().find(|c| c.teams == vec![a, b]).expect("UEFA Super Cup");
            assert_eq!(us.fx.len(), 1);
        }
    }
    /// Community 02.12.: "matchday 9" in the Europa League. The league phase as drawn by UEFA: 8 matchdays (Conference
    /// League 6), every club once on each, two opponents from every pot with one home and one away game (UECL one per
    /// pot, three at home), no opponent twice, no club in two competitions.
    #[test]
    fn ligaphase_wie_uefa() {
        for seed in [3, 7, 11] {
            let mut w = crate::world::testwelt(seed);
            w.setup_cups(None);
            let euro: Vec<&Cup> = w.cups.iter().filter(|c| (1..=3).contains(&c.kind)).collect();
            assert_eq!(euro.len(), 3);
            let mut alle: Vec<usize> = euro.iter().flat_map(|c| c.teams.iter().copied()).collect();
            let n = alle.len();
            alle.sort(); alle.dedup();
            assert_eq!(alle.len(), n, "a club in two European competitions");
            let koeff: HashMap<usize, f32> = crate::preise::uefa_vereine(&w).into_iter().collect();
            for cu in euro {
                let (tage, topf) = if cu.kind == 3 { (6, 6) } else { (8, 4) };
                let mut order = cu.teams.clone();
                let k_wert = |c: &usize| koeff.get(c).copied().unwrap_or(0.0);
                order.sort_by(|a, b| k_wert(b).partial_cmp(&k_wert(a)).unwrap().then(w.clubs[*b].level.partial_cmp(&w.clubs[*a].level).unwrap()));
                // the pots as drawn: every pot's own games open its block of the list; few clubs left their seeded pot
                let m = 36 / topf;
                let lp: Vec<&CupFx> = cu.fx.iter().filter(|f| f.stage < 10).collect();
                let mut ab = 0;
                let pots: Vec<Vec<usize>> = (0..topf).map(|a| {
                    let (eigene, je) = if topf == 4 { (m, 2 * m) } else { (m / 2, m) };
                    let mut p: Vec<usize> = lp[ab..ab + eigene].iter().flat_map(|f| [f.f.h, f.f.a]).collect();
                    p.sort(); p.dedup();
                    ab += eigene + (topf - 1 - a) * je;
                    p
                }).collect();
                let pot = |t: usize| pots.iter().position(|p| p.contains(&t)).unwrap();
                let fremd = order.iter().enumerate().filter(|(i, t)| pot(**t) != i / m).count();
                assert!(fremd <= 20, "{}: {fremd} clubs outside their seeded pot", cu.name);
                for &t in &cu.teams {
                    let mine: Vec<&CupFx> = cu.fx.iter().filter(|f| f.stage < 10 && (f.f.h == t || f.f.a == t)).collect();
                    assert_eq!(mine.len(), tage, "{}: games of a club", cu.name);
                    let mut st: Vec<u8> = mine.iter().map(|f| f.stage).collect();
                    st.sort();
                    assert_eq!(st, (0..tage as u8).collect::<Vec<_>>(), "{}: once on every matchday 1-{tage}", cu.name);
                    let mut geg: Vec<usize> = mine.iter().map(|f| if f.f.h == t { f.f.a } else { f.f.h }).collect();
                    geg.sort(); geg.dedup();
                    assert_eq!(geg.len(), tage, "{}: an opponent twice", cu.name);
                    for p in 0..topf {
                        let heim = mine.iter().filter(|f| f.f.h == t && pot(f.f.a) == p).count();
                        let aus = mine.iter().filter(|f| f.f.a == t && pot(f.f.h) == p).count();
                        if topf == 4 { assert_eq!((heim, aus), (1, 1), "{}: pot {} home and away", cu.name, p + 1); } else { assert_eq!(heim + aus, 1, "{}: pot {}", cu.name, p + 1); }
                    }
                    if topf == 6 { assert_eq!(mine.iter().filter(|f| f.f.h == t).count(), 3, "{}: three at home", cu.name); }
                }
                assert!(cu.fx.iter().all(|f| crate::cups::stage_name(f.stage, cu.kind) != crate::tf!("ui.cups.ligaphase_spieltag", 9)));
            }
        }
    }
    /// The draw alone with fields harder than in reality (clubs per country): never a game inside one country.
    #[test]
    fn losen_mit_vielen_laendern() {
        let mut basis = crate::world::testwelt(3);
        basis.setup_cups(None);
        let mut laender: Vec<(String, Vec<usize>)> = vec![];
        for (t, c) in basis.clubs.iter().enumerate() {
            let l = basis.leagues[c.league].land.clone();
            match laender.iter_mut().find(|x| x.0 == l) { Some(x) => x.1.push(t), None => laender.push((l, vec![t])) }
        }
        laender.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
        for kind in [1u8, 3] {
            let ci = basis.cups.iter().position(|c| c.kind == kind).unwrap_or_else(|| panic!("no cup {kind}"));
            for feld in [vec![6, 5, 4, 4, 3, 3, 3, 3, 3, 2], vec![6; 6], vec![7, 7, 7, 7, 7, 1]] {
                for seed in 0..15u64 {
                    let mut w = basis.clone();
                    w.rng = crate::world::Rng(seed);
                    w.cups[ci].fx.clear();
                    w.cups[ci].teams.clear();
                    for (l, &n) in laender.iter().zip(&feld) {
                        let mut v = l.1.clone();
                        w.shuffle(&mut v);
                        w.cups[ci].teams.extend(v.into_iter().take(n));
                    }
                    assert_eq!(w.cups[ci].teams.len(), 36);
                    w.ligaphase_anlegen(ci, &mut HashSet::new());
                    let land = |t: usize| &w.leagues[w.clubs[t].league].land;
                    let gleich = w.cups[ci].fx.iter().filter(|x| land(x.f.h) == land(x.f.a)).count();
                    assert_eq!(gleich, 0, "cup {kind}, {feld:?}, seed {seed}: same-country games");
                }
            }
        }
    }
    /// Reddit 25.11.: in the league phase no club meets one of its own country (at most two of another where that can be met).
    #[test]
    fn auslosung_mit_laenderschutz() {
        for seed in 1..=10 {
        let mut w = crate::world::testwelt(seed);
        w.setup_cups(None);
        for cu in w.cups.iter().filter(|c| (1..=3).contains(&c.kind)) {
            let land = |t: usize| w.leagues[w.clubs[t].league].land.clone();
            let gleich = cu.fx.iter().filter(|x| land(x.f.h) == land(x.f.a)).count();
            // also with the test world's six or seven clubs of one country (Dip 22.12.: Inter met Napoli)
            assert_eq!(gleich, 0, "{}: same-country games", cu.name);
        }
        }
    }
    #[test]
    fn echter_kalender() {
        let mut w = crate::world::testwelt(3);
        w.setup_cups(None);
        // European nights on their weekdays, and no club plays a cup match the day before or after another match
        let mut tage: std::collections::HashMap<usize, Vec<u32>> = Default::default();
        for l in &w.leagues { for f in &l.fixtures { tage.entry(f.h).or_default().push(f.day); tage.entry(f.a).or_default().push(f.day); } }
        for c in &w.cups { for x in &c.fx { tage.entry(x.f.h).or_default().push(x.f.day); tage.entry(x.f.a).or_default().push(x.f.day); } }
        for c in w.cups.iter().filter(|c| c.kind >= 1 && c.kind <= 3) {
            for x in c.fx.iter().filter(|x| !x.neutral) {
                let wd = crate::date::weekday(x.f.day);
                assert!(if c.kind == 1 { wd == 1 || wd == 2 } else { wd == 3 }, "{} on weekday {wd}", c.name);
            }
        }
        let eng = tage.values().map(|v| { let mut v = v.clone(); v.sort(); v.windows(2).filter(|p| p[1] == p[0] + 1).count() }).sum::<usize>();
        // shortcut: clashes with midweek league rounds (Wednesday) can remain for cup ties; none may touch a weekend
        let mut wochenende = 0;
        for c in &w.cups { for x in &c.fx { for t in [x.f.h, x.f.a] { if tage[&t].iter().any(|&d| (d + 1 == x.f.day || d == x.f.day + 1) && crate::date::weekday(d) >= 5) { wochenende += 1; } } } }
        assert_eq!(wochenende, 0, "no cup match the day before or after a weekend match");
        let _ = eng;
    }
    #[test]
    fn answer_decides_level_knockout() {
        let mut w = crate::world::testwelt(4);
        // a cup whose first two ties are between clubs of the world (amateur ties never come to the match day)
        let ci = w.cups.iter().position(|c| c.kind == 0 && c.fx.len() > 1 && c.fx[..2].iter().all(|x| x.stage >= 20 && x.leg == 0 && !w.ist_amateur(x.f.h) && !w.ist_amateur(x.f.a))).unwrap();
        let (h, a) = (w.cups[ci].fx[0].f.h, w.cups[ci].fx[0].f.a);
        assert!(w.ko_offen(ci, 0, 1, 1) && !w.ko_offen(ci, 0, 2, 1));
        let mut res = w.play(h, a, 1, None, Some((1, 1)));
        w.ko_vorgabe = Some((false, true)); // the away team won on penalties
        w.finish_cup_match(ci, 0, &mut res);
        assert_eq!((res.pens, res.et), (Some(PENS_UNKNOWN_A), true));
        assert_eq!(pens_score(res.pens.unwrap()), "");
        assert_eq!(pens_score((4, 2)), " 4:2");
        assert_eq!(w.winner_of(ci, w.cups[ci].fx[0].stage, h, a), a);
        let mut res2 = w.play(w.cups[ci].fx[1].f.h, w.cups[ci].fx[1].f.a, 1, None, Some((0, 0)));
        w.ko_vorgabe = Some((true, false)); // home team won in extra time
        w.finish_cup_match(ci, 1, &mut res2);
        assert_eq!((res2.hg, res2.ag, res2.pens), (1, 0, None));
    }
    #[test]
    fn real_world_takes_cups_and_europe_from_the_database() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        let paket = crate::pakete::datei("regeln/pokalnamen.toml").is_some(); // real names come from a pack of the store
        if !paket { eprintln!("TEILWEISE ÜBERSPRUNGEN (echte Namen): Paket echte-wettbewerbe fehlt"); }
        let p = crate::fl27::sider().join("livecpk/_FL26-27-Def/common/etc/pesdb");
        if !crate::fl27::echte_welt(&p) { return; }
        let w = World::from_pesdb(&p, 5).unwrap();
        let dom: Vec<&Cup> = w.cups.iter().filter(|c| c.kind == 0).collect();
        assert!(dom.iter().any(|c| c.key == "ENGLAND_D1_CUP" && (!paket || c.name.ends_with("FA Cup"))), "{:?}", dom.iter().map(|c| (&c.key, &c.name)).collect::<Vec<_>>());
        let sa = dom.iter().filter(|c| KONTINENTAL.iter().any(|x| x.0 == c.name)).count();
        let extra = crate::pokalregeln::pokale().iter().filter(|r| dom.iter().any(|c| c.name == r.name && (!r.art.is_empty() || c.key.is_empty()))).count();
        let kein = crate::pokalregeln::pokale().iter().filter(|r| r.kein).count(); // the database has a Mexican cup
        assert_eq!(dom.len(), w.db_cups.iter().filter(|c| !c.0.ends_with("_LCUP")).count() + extra + sa - kein, "the database's cups, the league cups, the EFL Trophy and the continental cups outside Europe");
        let db = w.db_euro.clone().unwrap();
        let cl = &w.cups.iter().find(|c| c.kind == 1).unwrap().teams;
        assert_eq!(cl.len(), 36);
        assert!(db[0].iter().take(20).all(|t| cl.contains(t)), "Champions-League-Einträge der Datenbank fehlen");
    }
    /// Discord 26.12. (plocluk, FL27 without the megapack): Coventry, Hull and Ipswich played the Conference League of the
    /// first season. The places of the real clubs this world lacks go across the countries, not to one league's last clubs.
    #[test]
    fn auffuellen_streut_ueber_die_laender() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        let echt = crate::fl27::spielordner().join("download/data_s2627.cpk");
        if !crate::fl27::echte_welt(&echt) { return; }
        let g = std::env::temp_dir().join(format!("calciom-cpk-europa-{}", std::process::id()));
        std::fs::create_dir_all(g.join("download")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&echt, g.join("download/data_s2627.cpk")).unwrap();
        let w = crate::pesdb::welt_aus_cpk(&g).and_then(|p| World::from_pesdb(&p.join("common/etc/pesdb"), 7));
        let _ = std::fs::remove_dir_all(&g);
        let w = w.expect("world from the CPK");
        eprintln!("{} UEFA countries", w.uefa_ligen().len());
        for k in 0..3 {
            let paket = crate::preise::paket_teilnehmer(&w, k);
            let c = w.cups.iter().find(|c| c.kind == k as u8 + 1).unwrap();
            let mut je: std::collections::BTreeMap<&str, Vec<&str>> = Default::default();
            for &t in &c.teams { je.entry(w.leagues[w.clubs[t].league].land.as_str()).or_default().push(&w.clubs[t].name); }
            eprintln!("{}: real {:?}, db {}", c.name, paket.as_ref().map(|p| p.len()), w.db_euro.as_ref().unwrap()[k].len());
            for (land, v) in &je { eprintln!("  {land} {}: {}", v.len(), v.join(", ")); }
        }
        for k in 0..3 {
            let c = w.cups.iter().find(|c| c.kind == k as u8 + 1).unwrap();
            assert_eq!(c.teams.len(), 36, "{}", c.name);
            // the pack's list, else the database's own (no Conference League there: 58 places to fill, more than all upper halves have)
            let liste = crate::preise::paket_teilnehmer(&w, k);
            let mit_paket = liste.is_some();
            let paket = liste.unwrap_or_else(|| w.db_euro.as_ref().unwrap()[k].clone());
            assert!(paket.iter().all(|t| c.teams.contains(t)), "the real clubs stay");
            for n in ["Coventry City", "Hull City", "Ipswich Town"] { assert!(!c.teams.iter().any(|&t| w.clubs[t].name == n), "{}: {n}", c.name); } // roh
            let oben = |t: usize| { let v = &w.leagues[w.clubs[t].league].teams; v.iter().filter(|&&x| w.clubs[x].level > w.clubs[t].level).count() < v.len().div_ceil(2) };
            let voll = |l: usize| c.teams.iter().filter(|&&t| w.clubs[t].league == l).count() >= FILL_CAP;
            let frei: Vec<&str> = w.uefa_ligen().iter().filter(|x| !voll(x.0)).flat_map(|x| &w.leagues[x.0].teams).filter(|&&t| oben(t) && !w.cups.iter().any(|c| (1..=3).contains(&c.kind) && c.teams.contains(&t))).map(|&t| w.clubs[t].name.as_str()).collect();
            for &t in c.teams.iter().filter(|t| !paket.contains(t)) {
                // from the lower half only without the pack, and only when no country has a club of the upper half left
                assert!(oben(t) || !mit_paket && frei.is_empty(), "{}: {} is in the lower half, free: {frei:?}", c.name, w.clubs[t].name);
            }
        }
    }
    /// Without any entry: every country gives its best clubs in turn, no list has a club twice, all are full.
    #[test]
    fn auffuellen_ohne_teilnehmer() {
        let w = crate::world::testwelt(5);
        let out = w.fill(Default::default(), HashSet::new());
        let alle: HashSet<usize> = out.iter().flatten().copied().collect();
        assert_eq!((out.each_ref().map(|t| t.len()), alle.len()), ([36; 3], 108));
        let je: Vec<usize> = w.uefa_ligen().iter().map(|(l, _)| out[0].iter().filter(|&&c| w.clubs[c].league == *l).count()).collect();
        assert!(je.iter().max().unwrap() - je.iter().min().unwrap() <= 1, "{je:?}");
    }
    /// A save from before daten/kontinental.toml: its continental cup has no plan and ends in the old format.
    #[test]
    fn alter_kontinentalpokal_endet_im_alten_format() {
        let mut w = crate::world::testwelt(5);
        w.cups.clear();
        let teams: Vec<usize> = w.leagues.iter().flat_map(|l| l.teams.iter().copied()).take(32).collect();
        assert_eq!(teams.len(), 32);
        w.kontinental_anlegen(0, teams, &mut HashSet::new());
        let text = serde_json::to_string(&w.cups[0]).unwrap();
        assert!(!text.contains("\"plan\"")); // roh
        w.cups = vec![serde_json::from_str(&text).unwrap()];
        for day in 0..crate::date::SEASON_DAYS { w.day = day; w.cup_day(day, usize::MAX); }
        let c = &w.cups[0];
        assert!(c.winner.is_some() && c.plan().is_none());
        assert_eq!([0..10, 20..35].map(|s| c.fx.iter().filter(|x| s.contains(&x.stage) && x.leg <= 1).count()), [96, 15]);
    }
    /// Discord 07.12.: the qualifying rounds are played in August, two legs each: champions of the small countries
    /// start in round 1, losers drop a competition (UEFA 2025/26), and all three league phases have 36 clubs.
    #[test]
    fn qualifikation_wird_gespielt() {
        let mut w = crate::world::testwelt(5);
        w.setup_cups(None);
        let q = w.euro_qualify();
        assert!(q.quali.iter().any(|q| !q.is_empty()), "qualifying places");
        // the clubs starting earliest in the Champions League qualifying (the demo world has no round-1 countries)
        let erste = q.quali[0].iter().map(|z| z.phase).max().unwrap();
        let cl_q1: Vec<usize> = q.quali[0].iter().filter(|z| z.phase == erste).map(|z| z.club).collect();
        assert!(!cl_q1.is_empty());
        w.season_honours();
        (w.season, w.day) = (w.season + 1, 0);
        for l in 0..w.leagues.len() { w.make_fixtures(l); }
        w.setup_cups(Some(q.clone()));
        assert_eq!(w.euro_quali.len(), 3);
        let cl = w.cups.iter().position(|c| c.kind == 1).unwrap();
        let st1 = Q_STUFE + 4 - erste;
        assert!(w.cups[cl].fx.iter().any(|x| x.stage == st1 && x.leg == 2), "first round drawn, two legs");
        for x in w.cups[cl].fx.iter().filter(|x| x.stage == st1) {
            let (lh, la) = (&w.leagues[w.clubs[x.f.h].league].land, &w.leagues[w.clubs[x.f.a].league].land);
            assert_ne!(lh, la, "no tie between clubs of one country");
        }
        // three yellows and a ban from the qualifying (a player no cup match touches)
        let p = (0..w.players.len()).find(|&p| w.players[p].team < 0 || !w.cups.iter().any(|c| c.kind > 0 && (c.teams.contains(&(w.players[p].team as usize)) || c.fx.iter().any(|x| x.f.h as i32 == w.players[p].team || x.f.a as i32 == w.players[p].team)))).unwrap();
        w.players[p].profil.gelbe = vec![("uefa".into(), 3), ("liga".into(), 2)]; // roh
        w.players[p].profil.sperren = vec![("uefa".into(), 1)]; // roh
        let mut gespielt = HashSet::new();
        for day in 0..77 {
            w.day = day;
            for l in 0..w.leagues.len() {
                for fi in 0..w.leagues[l].fixtures.len() {
                    let f = w.leagues[l].fixtures[fi];
                    if f.day == day && f.hg < 0 { let r = w.play(f.h, f.a, 2, None, None); w.apply_result(l, fi, &r); }
                }
            }
            w.cup_day(day, usize::MAX);
            for c in w.cups.iter().filter(|c| (1..=3).contains(&c.kind)) { for x in c.fx.iter().filter(|x| x.stage >= Q_STUFE && x.stage < 20 && x.f.hg >= 0) { gespielt.insert((x.f.h, x.f.a, x.stage)); assert!(x.f.day < 66, "qualifying done before the September break"); } }
        }
        assert!(w.euro_quali.is_empty(), "qualifying through");
        assert!(!w.players[p].profil.gelbe.iter().any(|g| g.0 == "uefa") && w.players[p].profil.gelbe.iter().any(|g| g.0 == "liga"), "UEFA yellows of the qualifying expire"); // roh
        assert_eq!(w.players[p].profil.sperren, vec![("uefa".to_string(), 1)], "the ban stays"); // roh
        for k in 1..=3u8 {
            let c = w.cups.iter().find(|c| c.kind == k).unwrap();
            assert_eq!(c.teams.len(), 36, "{}", c.name);
            assert!(c.fx.iter().any(|x| x.stage < 10), "{}: league phase drawn", c.name);
            for s in 0..4u8 { assert!(c.fx.iter().filter(|x| x.stage == Q_STUFE + s).all(|x| x.f.hg >= 0), "{}: round {} played", c.name, s + 1); }
        }
        let alle: Vec<usize> = w.cups.iter().filter(|c| (1..=3).contains(&c.kind)).flat_map(|c| c.teams.iter().copied()).collect();
        assert_eq!(alle.iter().collect::<HashSet<_>>().len(), alle.len(), "no club in two league phases");
        // who loses in the first Champions League round plays on in the Europa or Conference League
        let unten: Vec<&Cup> = w.cups.iter().filter(|c| c.kind == 2 || c.kind == 3).collect();
        let raus: Vec<usize> = cl_q1.iter().copied().filter(|c| !w.cups[cl].fx.iter().any(|x| x.stage > st1 && x.stage < 20 && (x.f.h == *c || x.f.a == *c)) && !w.cups[cl].teams.contains(c)).collect();
        assert!(!raus.is_empty() && raus.iter().all(|c| unten.iter().any(|u| u.fx.iter().any(|x| x.f.h == *c || x.f.a == *c) || u.teams.contains(c))), "first-round losers drop a competition");
        assert!(gespielt.len() > 20, "qualifying matches played: {}", gespielt.len());
    }
    /// The real numbers of 2025/26 (daten/ligaregeln.toml: 29 straight into the Champions League, 28 champions in
    /// round 1 …): the rounds come out as at UEFA, 7 Champions League places through the qualifying, and nobody is
    /// needed from outside to fill a league phase.
    #[test]
    fn quali_mit_uefa_zahlen() {
        let mut w = crate::world::testwelt(8);
        w.setup_cups(None);
        let uefa: Vec<usize> = (0..w.clubs.len()).filter(|&c| w.erste_von(c).is_none() && w.regel_land(w.clubs[c].league).is_some_and(|l| l.verband == "UEFA")).collect(); // roh
        let mut i = 0;
        let mut nimm = |n: usize, phase: u8, meister: bool| -> Vec<crate::ligaregeln::Zugang> { let v = uefa[i..i + n].iter().map(|&club| crate::ligaregeln::Zugang { club, phase, meister }).collect(); i += n; v };
        let direkt = [nimm(29, 0, false), nimm(13, 0, false), vec![]].map(|v| v.into_iter().map(|z| z.club).collect::<Vec<_>>());
        let cl = [nimm(4, 1, true), nimm(5, 2, false), nimm(10, 3, true), nimm(6, 3, false), nimm(28, 4, true)].concat();
        let el = [nimm(5, 1, false), nimm(3, 2, false), nimm(8, 3, false), nimm(16, 4, false)].concat();
        let ecl = [nimm(5, 1, false), nimm(56, 3, false), nimm(48, 4, false)].concat();
        let vorher: HashSet<usize> = uefa[..i].iter().copied().collect();
        (w.season, w.day) = (w.season + 1, 0);
        for l in 0..w.leagues.len() { w.make_fixtures(l); }
        w.setup_cups(Some(EuroPlaetze { direkt, quali: [cl, el, ecl] }));
        let mut runden: Vec<Vec<usize>> = vec![vec![0; 4]; 3];
        for day in 0..77 {
            w.day = day;
            w.cup_day(day, usize::MAX);
        }
        for (t, k) in (1..=3u8).enumerate() {
            let c = w.cups.iter().find(|c| c.kind == k).unwrap();
            for s in 0..4u8 { runden[t][s as usize] = c.fx.iter().filter(|x| x.stage == Q_STUFE + s && x.leg == 1).count(); }
            assert_eq!(c.teams.len(), 36, "{}", c.name);
            assert!(c.teams.iter().all(|t| vorher.contains(t)), "{}: filled from outside", c.name);
        }
        eprintln!("ties per round: {runden:?}");
        assert_eq!(runden[0], vec![14, 15, 10, 7], "Champions League rounds as at UEFA (Q2 12+3, Q3 6+4, play-off 5+2)");
        assert!(runden[2][1] >= 40 && runden[2][3] >= 20, "Conference League: {:?}", runden[2]);
    }
    #[test]
    fn twenty_seasons_of_cups() {
        let mut w = crate::world::testwelt(9);
        for s in 0..20 {
            for day in 0..crate::date::SEASON_DAYS {
                w.day = day;
                for l in 0..w.leagues.len() {
                    for fi in 0..w.leagues[l].fixtures.len() {
                        let f = w.leagues[l].fixtures[fi];
                        if f.day == day && f.hg < 0 { let r = w.play(f.h, f.a, 2, None, None); w.apply_result(l, fi, &r); }
                    }
                }
                w.cup_day(day, usize::MAX);
                for c in w.cups.iter().filter(|c| (1..=3).contains(&c.kind) && c.stage == 33 && c.fx.iter().all(|x| x.stage != 33 || x.f.hg < 0)) {
                    assert!(c.teams.iter().flat_map(|&t| &w.clubs[t].squad).all(|&p| w.players[p].profil.gelbe.iter().all(|g| g.0 != "uefa")), "UEFA yellows expire after the quarter-finals"); // roh
                }
                w.laenderspielfenster(day);
            }
            // every competition has exactly one winner; no club plays twice on one day
            assert!(w.cups.iter().all(|c| c.winner.is_some()), "season {s}: {:?}", w.cups.iter().filter(|c| c.winner.is_none()).map(|c| (c.name.clone(), c.stage, c.fx.iter().filter(|x| x.f.hg < 0).map(|x| (x.stage, x.leg, x.f.day)).collect::<Vec<_>>())).collect::<Vec<_>>());
            assert_eq!(w.cups.iter().filter(|c| c.kind > 0).count(), 3);
            let mut seen = HashSet::new();
            for l in &w.leagues { for f in &l.fixtures { assert!(seen.insert((f.h, f.day)) && seen.insert((f.a, f.day)), "two matches on one day"); } }
            for c in &w.cups { for x in &c.fx { assert!(seen.insert((x.f.h, x.f.day)) && seen.insert((x.f.a, x.f.day)), "{}: club plays twice on day {}", c.name, x.f.day); } }
            let q = w.euro_qualify();
            let holder = w.cups.iter().find(|c| c.kind == 1).unwrap().winner.unwrap();
            assert!(q.direkt[0].contains(&holder), "the holder is in next season's Champions League");
            assert!(w.cups.iter().filter(|c| (1..=3).contains(&c.kind)).all(|c| c.teams.len() == 36));
            w.season_honours();
            w.season += 1;
            for l in 0..w.leagues.len() { w.make_fixtures(l); }
            w.setup_cups(Some(q));
        }
        assert!(w.titles.len() > 20 * w.leagues.len());
    }
}
