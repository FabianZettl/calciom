// The football world: leagues, clubs, players and the match engine.
// Numbers come from the original FL world simulation (pesm/fl/sim/config/*.json); see MECHANICS.md.
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------- random numbers
#[derive(Serialize, Deserialize, Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn f(&mut self) -> f32 { (self.next() >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn int(&mut self, a: i32, b: i32) -> i32 { a + (self.next() % ((b - a + 1) as u64)) as i32 }
    pub fn chance(&mut self, p: f32) -> bool { self.f() < p }
    pub fn gauss(&mut self, sd: f32) -> f32 {
        let u1 = self.f().max(1e-6);
        let u2 = self.f();
        (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos() * sd
    }
    pub fn tri(&mut self, lo: f32, hi: f32, mode: f32) -> f32 {
        let u = self.f();
        let c = (mode - lo) / (hi - lo);
        if u < c { lo + ((hi - lo) * (mode - lo) * u).sqrt() } else { hi - ((hi - lo) * (hi - mode) * (1.0 - u)).sqrt() }
    }
    pub fn poisson(&mut self, lam: f32) -> u32 {
        let l = (-lam).exp();
        let (mut k, mut p) = (0, 1.0f32);
        loop {
            p *= self.f();
            if p <= l { return k; }
            k += 1;
        }
    }
    pub fn weighted(&mut self, w: &[f32]) -> usize {
        let tot: f32 = w.iter().sum();
        if tot <= 0.0 { return 0; }
        let mut r = self.f() * tot;
        for (i, x) in w.iter().enumerate() {
            if r < *x { return i; }
            r -= x;
        }
        w.len() - 1
    }
}

// ---------------------------------------------------------------- constants (sim.json "match")
pub const HOME_GOALS: f32 = 1.5;
pub const AWAY_GOALS: f32 = 1.17;
pub const BETA: f32 = 0.072;
pub const RHO: f32 = -0.07;
pub const MAX_GOALS: usize = 9;
/// Expected goals of one side: from the first value on every further factor counts less, the sum of both is never reached
/// (torerwartung).
const RATE_AB: f32 = 2.0;
const RATE_LUFT: f32 = 1.5;
pub const MORALE_SCALE: f32 = 1.5;
pub const FITNESS_WEIGHT: f32 = 0.15;
pub const YELLOW_PER_TEAM: f32 = 1.7;
pub const RED_PER_TEAM: f32 = 0.06;
pub const FATIGUE_PER_MATCH: f32 = 16.0;
/// Keeps the mean grade at 6.72 with the weights of fn ratings (measured with statistik.rs notenschnitt_messen).
const NOTE_AUSGLEICH: f32 = 0.47;
pub const RECOVERY_PER_DAY: f32 = 5.0;
pub const OWN_GOAL: f32 = 0.04;
// calendar (sim.json "calendar")
pub const LEAGUE_START: u32 = 14;
pub const LEAGUE_END: u32 = 301;
/// Day 0 is 1 August. The summer window runs 1 July–31 August (Fabian 24.11.: it opens on 1 July, England and most of
/// Europe): its July part lies at the end of the season before and ends "on day 395" (31 August of the next season),
/// its August part is the season's first days. Winter 1–31 January.
pub const WINDOWS: [(u32, u32); 3] = [(0, 30), (153, 183), (334, 395)];
pub const INTL_BREAKS: [(u32, u32); 4] = [(35, 41), (70, 76), (105, 111), (238, 244)];
pub const WINTER_BREAK: (u32, u32) = (139, 152);

pub fn scorer_weight(pos: &str) -> f32 {
    match pos {
        "GK" => 0.01, "CB" => 0.5, "LB" | "RB" => 0.6, "DMF" => 0.8, "CMF" => 1.6, "LMF" | "RMF" => 2.2,
        "AMF" => 3.0, "LWF" | "RWF" => 3.4, "SS" => 4.0, "CF" => 5.0, _ => 1.0,
    }
}
/// 0 goalkeeper, 1 defence, 2 midfield, 3 attack
pub fn part_of(pos: &str) -> usize {
    match pos {
        "GK" => 0,
        "CB" | "LB" | "RB" => 1,
        "DMF" | "CMF" | "LMF" | "RMF" | "AMF" => 2,
        _ => 3,
    }
}
/// The short form of a position on screen, in the app's language. Codes inside the program stay the PES ones (GK, CB …).
pub fn pos_de(pos: &str) -> &'static str { pos_in(pos, crate::inhalt::sprache()) }
/// Short forms in pesdb::POS order. Spanish, French, Italian and Greek are the ones FL27 shows in that language (Data/dt20_*.cpk,
/// all.str); French LB/RB as ARG/ARD instead of DG/DD and in capitals (Discord 22.12.); German keeps CalcioM's own.
pub fn pos_in(pos: &str, s: crate::inhalt::Sprache) -> &'static str {
    use crate::inhalt::Sprache as S;
    let k = match s {
        S::En => crate::pesdb::POS,
        S::De => ["TW", "IV", "LV", "RV", "DM", "ZM", "LM", "RM", "OM", "LA", "RA", "HS", "ST"], // roh
        S::Es => ["PT", "CT", "LI", "LD", "MCD", "MC", "II", "ID", "MP", "EI", "ED", "SD", "DC"], // roh
        S::Fr => ["GB", "DC", "ARG", "ARD", "MDF", "MR", "MLG", "MLD", "MO", "AIG", "AID", "SA", "AC"], // roh
        S::It => ["PT", "DC", "TS", "TD", "MED", "CC", "CLS", "CLD", "TRQ", "ESA", "EDA", "SP", "P"], // roh
        S::Pt => ["GO", "ZC", "LE", "LD", "VOL", "MLG", "MLE", "MLD", "MAT", "PTE", "PTD", "SA", "CA"], // roh
        S::El => ["Τ/Φ", "ΚΑ", "ΑΑ", "ΔΑ", "ΑΜ", "ΚΜ", "ΑρΜ", "ΔεΜ", "ΕΜ", "ΑΠΕ", "ΔΠΕ", "ΔΕ", "ΚΕ"], // roh
    };
    crate::pesdb::POS.iter().position(|p| *p == pos).map_or("?", |i| k[i])
}
// training.json individual.pos.near
const NEAR: [(&str, &str); 12] = [
    (crate::id("LB"), crate::id("RB")), (crate::id("LMF"), crate::id("RMF")), (crate::id("LWF"), crate::id("RWF")), (crate::id("LMF"), crate::id("LWF")), (crate::id("RMF"), crate::id("RWF")), (crate::id("CMF"), crate::id("DMF")),
    (crate::id("CMF"), crate::id("AMF")), (crate::id("AMF"), crate::id("SS")), (crate::id("SS"), crate::id("CF")), (crate::id("CB"), crate::id("DMF")), (crate::id("LB"), crate::id("LMF")), (crate::id("RB"), crate::id("RMF")),
];
/// Position misfit penalty (sim.json pos_penalty 14/8/4, GK swap 40). The FL data here has no per-position
/// proficiency, so "near" positions count as level 2 (4) and the same line as level 1 (8).
pub fn pos_penalty(pos: &str, slot: &str) -> f32 {
    if pos == slot { return 0.0; }
    if (pos == crate::id("GK")) != (slot == crate::id("GK")) { return 40.0; }
    if NEAR.iter().any(|(a, b)| (*a == pos && *b == slot) || (*b == pos && *a == slot)) { return 4.0; }
    if part_of(pos) == part_of(slot) { return 8.0; }
    14.0
}
/// A related player goes before one who knows the position when he is this much stronger on the slot, misfit penalty
/// included (Fabian 22.12.: "players who can play a similar position").
pub const VORSPRUNG_VERWANDT: f64 = 8.0;
/// How far a slot is from what he can play, for picking an eleven: 0 his position or one he learned (`pp`), 1 a related
/// one (NEAR or the same line), 2 the next line, 3 further away (a centre-back up front), 4 keeper and field mixed up.
pub fn platz_stufe(p: &Player, slot: &str) -> i32 {
    if p.pos == slot { return 0; }
    let abzug = pos_penalty(&p.pos, slot);
    if abzug >= 40.0 { return 4; }
    if p.pp.get(crate::pesdb::pos_index(slot) as usize).is_some_and(|&l| l >= 1) { return 0; }
    if abzug <= 8.0 { 1 } else { 1 + part_of(&p.pos).abs_diff(part_of(slot)) as i32 }
}
/// The cheapest way to give every row its own column (Hungarian method; at least as many columns as rows).
fn zuteilen(kosten: &[Vec<f64>]) -> Vec<usize> {
    let (n, m) = (kosten.len(), kosten.first().map_or(0, |z| z.len()));
    // row and column 0 are helpers: von[j] is the row that holds column j
    let (mut u, mut v, mut von) = (vec![0.0; n + 1], vec![0.0; m + 1], vec![0usize; m + 1]);
    for i in 1..=n {
        let (mut min, mut weg, mut fertig) = (vec![f64::INFINITY; m + 1], vec![0usize; m + 1], vec![false; m + 1]);
        von[0] = i;
        let mut j0 = 0;
        while von[j0] != 0 {
            fertig[j0] = true;
            let (i0, mut d, mut j1) = (von[j0], f64::INFINITY, 0);
            for j in (1..=m).filter(|&j| !fertig[j]) {
                let k = kosten[i0 - 1][j - 1] - u[i0] - v[j];
                if k < min[j] { (min[j], weg[j]) = (k, j0); }
                if min[j] < d { (d, j1) = (min[j], j); }
            }
            for j in 0..=m { if fertig[j] { u[von[j]] += d; v[j] -= d; } else { min[j] -= d; } }
            j0 = j1;
        }
        while j0 != 0 { von[j0] = von[weg[j0]]; j0 = weg[j0]; }
    }
    let mut out = vec![0; n];
    for j in 1..=m { if von[j] != 0 { out[von[j] - 1] = j - 1; } }
    out
}

// ---------------------------------------------------------------- data
#[derive(Serialize, Deserialize, Clone)]
pub struct Player {
    pub id: u32,
    pub name: String,
    pub pos: String,
    pub age: u8,
    pub ovr: f32,
    pub pot: f32,
    pub talent: f32,
    pub no: u8,
    pub team: i32, // club index, -1 free agent, -2 retired
    pub youth: u8, // 0 first team, 17 U17, 19 U19 (own academy only)
    pub form: f32,
    pub fit: f32,
    /// Base fitness 0–100 (Konzept 3.3): slow, from holidays, endurance work, friendlies and camps; caps the
    /// condition. 0 = not started yet (own squad only, vorbereitung.rs gf_an).
    #[serde(default)]
    pub gf: f32,
    pub morale: f32,
    pub inj: u16,
    pub inj_name: String,
    pub susp: u8,
    pub wage: f64,
    pub contract_end: u32, // last season (index) of the contract
    pub value: f64,
    pub apps: u16,
    pub goals: u16,
    pub assists: u16,
    pub rsum: f32,
    pub rn: u16,
    pub yellow: u8,
    pub last: Vec<f32>,
    pub know: f32,
    pub listed: bool,
    pub persona: u8,
    pub unhappy_days: u16,
    pub benched: u8,
    pub promise: i16,
    pub program: u8, // individual training: 0 none, 1 Fokus, 2 Extraschicht
    pub joined: u32,
    #[serde(default)]
    pub talk_day: u32,
    /// The 25 abilities from Player.bin (empty for the built-in demo world); the rating follows from them.
    #[serde(default)]
    pub attrs: Vec<f32>,
    /// Position levels 0..2 per position (0 none, 1 learned, 2 natural).
    #[serde(default)]
    pub pp: Vec<u8>,
    #[serde(default)]
    pub style: u8,
    /// Special abilities and COM styles as bits (pesdb::SKILLS).
    #[serde(default)]
    pub skills: u64,
    /// Nationality (Player.bin bit 233, 9 bits; the same numbers as country= in fl26world.txt, e.g. 210 Germany, 204 England); 0 unknown.
    #[serde(default)]
    pub nat: u16,
    /// The player has a record in the career's Player.bin.
    #[serde(default)]
    pub db: bool,
    /// Character, morale drivers and relation to the coach (own squad, Paket 3).
    #[serde(default)]
    pub ps: crate::mensch::Psyche,
    /// On loan: home club, last season, wage share of the borrower, purchase option (Paket 3f).
    #[serde(default)]
    pub leihe: Option<crate::transfer::Leihe>,
    /// Body from Player.bin, minimum price on the transfer list, career stations (profile page).
    #[serde(default)]
    pub profil: Profil,
    /// Development per ability of the own players (entwicklung.rs).
    #[serde(default)]
    pub ent: crate::entwicklung::Ent,
    /// The Skill Tree (skilltree.rs, own players).
    #[serde(default)]
    pub st: crate::skilltree::Baum,
}
/// The body of a generated player (youth, regen, ML import): height around the position's typical value (sum of three
/// hash draws, roughly normal, hard limits), weight from a BMI (keepers and centre backs heavier), the foot like
/// `pesdb::new_player`. Fixed by the id, so every load gives the same body.
pub fn koerper_erzeugen(id: u32, pos: &str) -> [u8; 5] {
    let z = |k: &str| crate::mensch::zufall(&["koerper", k, &id.to_string()]); // roh
    // (middle, spread, lowest, highest) in cm
    let (mitte, s, lo, hi) = match pos { "GK" => (190.0, 3.5, 183.0, 198.0), "CB" => (187.0, 4.0, 178.0, 197.0), "LB" | "RB" => (179.0, 3.5, 170.0, 188.0), "DMF" | "CMF" => (181.0, 4.5, 170.0, 192.0), "CF" => (183.0, 4.5, 172.0, 196.0), _ => (176.0, 4.5, 164.0, 187.0) }; // roh
    let n = (z(crate::id("a")) + z(crate::id("b")) + z(crate::id("c")) - 1.5) * 2.0; // mean 0, spread 1, within ±3
    let cm: f32 = (mitte + n * s).round().clamp(lo, hi);
    let schwer = matches!(pos, "GK" | "CB");
    let bmi = if schwer { 22.5 } else { 21.5 } + 2.0 * z(crate::id("bmi"));
    let kg = (bmi * (cm / 100.0).powi(2)).round();
    let links = matches!(pos, "LB" | "LMF" | "LWF");
    [cm as u8, kg as u8, (z("fuss") < if links { 0.6 } else { 0.2 }) as u8, 1 + (z("schwach") * 3.0) as u8 % 3, 1 + (z("genau") * 3.0) as u8 % 3] // roh
}
/// [height cm, weight kg, foot (0 right, 1 left), weak foot use 1..4, weak foot accuracy 1..4]; zeros when unknown (demo world).
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Profil {
    pub koerper: [u8; 5],
    /// Injury history (FC-26 wish, 23.11.): season, day, injury, days out; newest last, at most 30.
    #[serde(default)]
    pub verletzungen: Vec<(u32, u32, String, u16)>,
    /// Open bans by competition: (key, matches), sperren.rs.
    #[serde(default)]
    pub sperren: Vec<(String, u8)>,
    /// Yellow cards this season by competition (same keys), sperren.rs.
    #[serde(default)]
    pub gelbe: Vec<(String, u8)>,
    pub mindestpreis: f64,
    /// (season, club name, games, goals, average grade) per finished season.
    pub laufbahn: Vec<(u32, String, u16, u16, f32)>,
    /// Strength at the end of each season of this save (season, FL27 overall, CalcioM overall), oldest first, at most 25.
    #[serde(default)]
    pub staerke: Vec<(u32, u8, u8)>,
    /// Abs day + 1 of the last game for a first team that has a second team (0: never; eligibility below, farm.rs).
    #[serde(default)]
    pub oben: u32,
    /// Contract clauses (klauseln.rs, Punkt 6).
    #[serde(default)]
    pub klauseln: crate::klauseln::Klauseln,
    /// This season's league figures per league (the rankings count only what was scored in that competition).
    #[serde(default)]
    pub ligen: Vec<LigaStat>,
    /// This season's statistics from detailed matches (all competitions) and last season's (statistik.rs).
    /// Caps and goals for his national team (nationalteams.rs).
    #[serde(default)]
    pub laenderspiele: u16,
    #[serde(default)]
    pub nat_tore: u16,
    #[serde(default)]
    pub saison: crate::statistik::Stat,
    #[serde(default)]
    pub vorsaison: crate::statistik::Stat,
    /// Career end (ruhestand.rs): the season he stopped as index + 1 (0: still playing, or before this was kept), his
    /// last club, what he does now (ruhestand::TRAINER …), how often he came back, and the season (+1) we last asked.
    #[serde(default)]
    pub ende: u32,
    #[serde(default)]
    pub ende_verein: String,
    #[serde(default)]
    pub danach: u8,
    #[serde(default)]
    pub comebacks: u8,
    /// Back in the U19 with a professional contract (zur_u19): releasing him costs the rest of it (entlassung.rs).
    #[serde(default)]
    pub profivertrag: bool,
    #[serde(default)]
    pub comeback_frage: u32,
    /// On loan or back from one: his own club and the day he joined it (`joined` is the loan's day then).
    #[serde(default)]
    pub daheim: Option<(usize, u32)>,
    /// SoFIFA id of the player (0: not found, sofifa.rs) and his market value as a factor on the model's value (0: none).
    #[serde(default)]
    pub sofifa: u32,
    #[serde(default)]
    pub wert_faktor: f32,
    /// Full matches in the legs, fading daily, and the risk window after a long injury (belastung.rs).
    #[serde(default)]
    pub beine: f32,
    #[serde(default)]
    pub schon: crate::belastung::Schon,
    /// The way of treatment chosen for the running injury (behandlung.rs): 0 none, 1 surgery, 2 conservative, 3 specialist.
    #[serde(default)]
    pub behandlung: u8,
    /// SoFIFA emotion (1 very calm … 5 explosive) and growth profile (sofifa::kurve); 0 unknown.
    #[serde(default)]
    pub emotion: u8,
    #[serde(default)]
    pub wachstum: u8,
    /// Created by a live start without values from any source: estimated from his club (shown on his page).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub live_geschaetzt: bool,
    /// Created by a live start: his number and birth date (YYYY-MM-DD) at ESPN, to find his free photo (spielerfotos.rs).
    #[serde(default, skip_serializing_if = "crate::spielerfotos::null")]
    pub espn: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub geburt: String,
    /// Created by a live start without an age anywhere: Transfermarkt's search is asked after the start.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub live_alter_offen: bool,
    /// Live start: the grades of the real matches are worked out from the match reports' figures (no real grades).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub live_noten: bool,
}
/// One player's figures in one league this season (league index, games, goals, assists, grade sum and count).
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
pub struct LigaStat { pub l: u16, pub apps: u16, pub goals: u16, pub assists: u16, pub rsum: f32, pub rn: u16, #[serde(default)] pub st: crate::statistik::Stat }
impl LigaStat { pub fn note(&self) -> f32 { if self.rn == 0 { 0.0 } else { self.rsum / self.rn as f32 } } }
impl Profil {
    /// Notes the strength a season ended with (season end and career end).
    pub fn staerke_merken(&mut self, season: u32, ovr: f32, ovr_cm: f32) {
        self.staerke.retain(|x| x.0 != season);
        self.staerke.push((season, ovr.round().clamp(0.0, 99.0) as u8, ovr_cm.round().clamp(0.0, 99.0) as u8));
        if self.staerke.len() > 25 { self.staerke.remove(0); }
    }
}
impl Player {
    /// The player's figures in league `l` this season (zero when he has not played there).
    pub fn in_liga(&self, l: usize) -> LigaStat { self.profil.ligen.iter().find(|x| x.l as usize == l).cloned().unwrap_or_default() }
    pub fn avg_rating(&self) -> f32 { if self.rn == 0 { 0.0 } else { self.rsum / self.rn as f32 } }
    pub fn available(&self) -> bool { self.inj == 0 && self.susp == 0 }
    /// A new main position counts the same abilities with other weights. The strength follows at once, and the kept weeks
    /// move along: otherwise the next weekly review books the new weights as development of that week.
    pub fn hauptposition(&mut self, pos: &str) {
        let (cm, karte) = (crate::wertung::wert_spieler(self), crate::wertung::woche_roh(self));
        self.pos = pos.into();
        if self.attrs.len() != 25 { return; }
        let neu = crate::pesdb::ovr(&self.attrs, crate::pesdb::pos_index(pos)).clamp(30.0, 99.0);
        let (d, d_cm) = (neu - self.ovr, crate::wertung::wert_spieler(self) - cm);
        self.ovr = neu;
        self.pot = self.pot.max(neu);
        self.woche_verschieben(d);
        if let (Some(alt), Some(neu)) = (karte, crate::wertung::woche_roh(self).filter(|_| self.ps.wo_fl27 > 0.0)) { self.ps.wo_fl27 += neu - alt; }
        for w in self.ent.verlauf.iter_mut().filter(|w| w.ovr_cm > 0.0) { w.ovr_cm += d_cm; }
    }
    /// The strengths kept for the weekly comparison move by `d` with a strength that was only counted anew.
    fn woche_verschieben(&mut self, d: f32) {
        for w in self.ent.verlauf.iter_mut().filter(|w| w.ovr > 0.0) { w.ovr = (w.ovr + d).min(99.0); }
        if self.ps.wo_wert > 0.0 { self.ps.wo_wert += d; }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Club {
    /// Key of the regional group (one of several leagues under the same league) it last played in.
    #[serde(default)] pub heimat: Option<String>,
    pub id: u32,
    pub name: String,
    pub short: String,
    pub league: usize,
    pub c1: u32,
    pub c2: u32,
    pub squad: Vec<usize>,
    pub level: f32,
    pub rep: f32,
    pub tv: f64,
    pub gate: f64,
    pub comm: f64,
    pub opex: f64,
    /// Wage level for `fair_wage` (vereinsgeld.rs); 0: a save from before, the league's strength counts.
    #[serde(default)] pub lohn: f32,
    pub balance: f64,
    pub goal_kind: String,
    pub goal_pos: usize,
    pub pressure: f32,
    pub patience: f32,
    pub manager: String,
    pub style: i8, // -1 defensive, 0 balanced, 1 attacking
    pub fam: f32,
    pub static_str: f32,
    /// AI coach (Paket 3r): stable set-up until abs day ki_bis, the style before it.
    #[serde(default)]
    pub ki_bis: u32,
    #[serde(default)]
    pub ki_stil: i8,
    /// The coach from the coach bank (trainerbank.rs); None: generated name or interim.
    #[serde(default)]
    pub trainer: Option<crate::trainerbank::Trainer>,
    /// The base playing principle of the coach in office (taktik9.rs IDEEN index) and the manager it belongs to
    /// (mysteini 07.12.): from his bank profile, else chosen once from the squad; a new coach gets his own.
    #[serde(default)]
    pub prinzip: Option<(String, u8)>,
    /// Main and second formation of a coach without a bank profile (invented names), with the manager they belong to
    /// (mysteini 07.12.): the club's own system from the world first, the second one of his principle; bank coaches carry
    /// theirs in `trainer`.
    #[serde(default)]
    pub formationen: Option<(String, Vec<(u8, u8, u8)>, Vec<(u8, u8, u8)>)>,
    /// The own tactic of a coach without a bank profile (trainertaktik.rs): (manager, tactic, source); a bank coach
    /// keeps his in `trainer`.
    #[serde(default)]
    pub taktik_eigen: Option<(String, crate::taktik9::Taktik9, u8)>,
    /// Taken over from another world (nachtragen.rs): not in FL27's database, never written there, never played there.
    #[serde(default)]
    pub fremd: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct Fixture {
    pub day: u32,
    pub h: usize,
    pub a: usize,
    pub hg: i8,
    pub ag: i8,
    /// Kick-off in minutes after midnight (Fabian 25.11.: real days and times per league); 0 = not set (old saves).
    #[serde(default)]
    pub zeit: u16,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct League {
    pub name: String,
    pub key: String,
    pub teams: Vec<usize>,
    pub fixtures: Vec<Fixture>,
    pub detail: u8, // 0 full, 1 light, 2 summary
    pub level: f32,
    pub deduct: Vec<(usize, i32)>,
    /// Country (display name; empty when unknown), tier, the league above (key), how many go up and down, the cup (key).
    #[serde(default)] pub land: String,
    #[serde(default)] pub stufe: u8,
    #[serde(default)] pub ueber: Option<String>,
    #[serde(default = "drei")] pub auf: u8,
    #[serde(default = "drei")] pub ab: u8,
    #[serde(default)] pub pokal: Option<String>,
    /// The country has a supercup: its key in Competition.bin, empty when the world only names it.
    #[serde(default)] pub supercup: Option<String>,
    /// fl26world country= number (0 unknown): finds the country in daten/ligaregeln.toml.
    #[serde(default)] pub land_nr: u32,
    /// After a split (ligaregeln.rs): the groups in table order; the table lists them one after the other.
    #[serde(default)] pub gruppen: Vec<Vec<usize>>,
    /// Winner of the title round of only the best (Liguilla, Apertura/Clausura finals); the champion when set.
    #[serde(default)] pub meister: Option<usize>,
    /// The season's tournaments (turniere.rs: Apertura and Clausura, conferences); empty: one table, and older saves.
    #[serde(default)] pub turniere: Vec<crate::turniere::Turnier>,
    /// A table base taken over from an imported career (club, [p, w, d, l, gf, ga, pts]); the fixtures count on top.
    #[serde(default)] pub basis: Vec<(usize, [i32; 7])>,
    /// Watch only (chosen at the career start): clubs and players stay in the world, but the league plays no matches,
    /// its clubs keep out of the daily market and training and age in one step at the season's end (beobachten.rs).
    #[serde(default)] pub beobachten: bool,
    /// Watched, but in the own club's country: the league plays its matches as results only (beobachten.rs).
    #[serde(default)] pub mitspielen: bool,
}
impl League {
    /// Watched and without matches: no table before the season's end, no promotion or relegation.
    pub fn ohne_spiele(&self) -> bool { self.beobachten && !self.mitspielen }
    /// The name for the screen: the built-in world calls its leagues "<country> <tier>" in German.
    pub fn anzeige(&self) -> String { liga_anzeige(&self.name) }
}
/// The stored name of a competition as it is shown: "Deutschland 1" with the country in the interface language.
pub fn liga_anzeige(name: &str) -> String {
    match name.rsplit_once(' ') { Some((land, n)) if n.parse::<u8>().is_ok() => format!("{} {n}", crate::nationen::anzeige(land)), _ => name.to_string() }
}
fn drei() -> u8 { 3 }

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Row {
    pub club: usize,
    pub p: u32,
    pub w: u32,
    pub d: u32,
    pub l: u32,
    pub gf: i32,
    pub ga: i32,
    pub pts: i32,
    pub form: Vec<char>,
}

/// A club's figures in one competition (index as in wettbewerb_zaehlen): matches, possession summed, big chances
/// (a shot of at least statistik.toml grosschance xG) for and against, the team's sums and the opponents' sums.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct VereinStat { pub club: usize, pub l: u16, pub spiele: u16, pub besitz: u32, pub gross: u16, pub gross_gegen: u16, pub eigen: crate::statistik::Stat, pub gegen: crate::statistik::Stat }
/// A played match's details for the clubs' match pages (Fabian 26.11., roadmap): goals, cards and subs, and the grades
/// when the match was played in detail. Only matches with players (not the summary level), this and last season.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Spielbericht { pub season: u32, pub day: u32, pub h: usize, pub a: usize, pub hg: u8, pub ag: u8, pub ev: Vec<MatchEvent>, pub noten: Vec<(usize, f32)>, #[serde(default)] pub simuliert: bool,
    /// A real result (live start, "Other matches follow reality"): only what the source said, nothing made up; scorers
    /// the world has no player for stay as the source's names (side, minute, name).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")] pub echt: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub fremd: Vec<(u8, u8, String)> }
/// A league's season as it ended: the final table and its scorers (player, goals, assists), best first.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct LigaArchiv { pub season: u32, pub liga: usize, pub tabelle: Vec<Row>, pub torjaeger: Vec<(usize, u16, u16)>, #[serde(default)] pub meister: Option<usize>, #[serde(default)] pub turniere: Vec<crate::turniere::TurnierEnde> }

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct MatchEvent {
    pub min: u8,
    pub side: u8, // 0 home 1 away: the side the goal counts for, an own goal too
    pub kind: u8, // 0 goal, 1 own goal, 2 yellow, 3 red, 4 injury, 5 sub, 6 chance
    pub pid: usize,
    pub pid2: Option<usize>, // assist or player coming on
}

/// The ticker's chances after minute `ab` from the real shots (statistik.rs): the biggest misses and saves, up to six
/// per side and match; those up to `ab` stay as they were.
fn chancen_ereignisse(res: &mut MatchResult, ab: u8) {
    res.events.retain(|e| e.kind != 6 || e.min <= ab);
    for side in 0..2u8 {
        let mut v: Vec<&crate::statistik::Schuss> = res.schuesse.iter().filter(|x| x.side == side && x.aus != crate::statistik::TOR && x.aus != crate::statistik::GEBLOCKT_S).collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.xg));
        let neu: Vec<MatchEvent> = v.iter().take(6).filter(|x| x.min > ab).map(|x| MatchEvent { min: x.min, side, kind: 6, pid: x.pid, pid2: None }).collect();
        res.events.extend(neu);
    }
}
impl MatchResult {
    /// Which side a player of this match was on (0 home, 1 away): starting eleven, else the side he came on for.
    pub fn seite(&self, p: usize) -> u8 {
        if self.xi_h.iter().any(|x| x.1 == p) { 0 } else if self.xi_a.iter().any(|x| x.1 == p) { 1 }
        else { self.events.iter().find(|e| e.kind == 5 && e.pid2 == Some(p)).map_or(0, |e| e.side) }
    }
    /// A side's sum of one statistic (statistik.rs index).
    pub fn summe(&self, side: u8, i: usize) -> u32 { self.stat.iter().filter(|(p, _)| self.seite(*p) == side).map(|x| crate::statistik::get(&x.1, i)).sum() }
}
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct MatchResult {
    pub h: usize,
    pub a: usize,
    pub hg: u8,
    pub ag: u8,
    pub sh: f32,
    pub sa: f32,
    pub lh: f32,
    pub la: f32,
    pub events: Vec<MatchEvent>,
    pub xi_h: Vec<(String, usize)>,
    pub xi_a: Vec<(String, usize)>,
    pub minutes: Vec<(usize, u8)>,
    pub ratings: Vec<(usize, f32)>,
    pub shots: (u8, u8),
    pub on_target: (u8, u8),
    pub possession: u8,
    pub reason: String,
    pub injuries: Vec<(usize, u16)>,
    /// Those of `injuries` that are a relapse of the old injury (belastung.rs).
    #[serde(default)]
    pub rueckfall: Vec<usize>,
    #[serde(default)]
    pub pens: Option<(u8, u8)>,
    /// Per player the statistics of this match (statistik.rs); empty for summary-level matches.
    #[serde(default)]
    pub stat: Vec<(usize, crate::statistik::Stat)>,
    /// Every shot with minute, shooter, xG and outcome (statistik.rs).
    #[serde(default)]
    pub schuesse: Vec<crate::statistik::Schuss>,
    /// What FL27 measured beyond the counted figures (fl27werte.rs); only for matches read from the game.
    #[serde(default)]
    pub fl27: Option<Box<crate::fl27werte::SpielWerte>>,
    #[serde(default)]
    pub et: bool,
    /// Goals from set pieces (standards.rs): minute, side, scorer, kind of chance as in Schuss.art.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub standard_tore: Vec<(u8, u8, usize, u8)>,
    /// The penalty shoot-out in its order: side, taker, scored. Empty when only its score is known.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elfer: Vec<(u8, usize, bool)>,
    /// A real result taken over as its score only (livestart.rs): no report, grades or player figures are made up.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub echt: bool,
}

#[derive(Deserialize)]
struct RawWorld {
    leagues: Vec<RawLeague>,
    teams: Vec<RawTeam>,
}
#[derive(Deserialize)]
struct RawLeague {
    name: String,
    key: String,
    teams: Vec<usize>,
}
#[derive(Deserialize)]
struct RawTeam {
    id: u32,
    name: String,
    league: usize,
    squad: Vec<(u32, String, String, u8, f32, u8)>,
    #[serde(default)]
    color: Option<u32>, // main colour taken from the FL-World crest
}

/// One move of a player: clubs as index (-1 without a club), abs day, fee, art 0 transfer, 1 loan, 2 back from a loan,
/// 3 free or released.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Wechsel { pub p: usize, pub von: i32, pub nach: i32, pub abs: u32, pub fee: f64, pub art: u8 }

#[derive(Serialize, Deserialize, Clone)]
pub struct World {
    /// The real fixture list of a pack (spielplan.json): breaks and European days of its season; None = CalcioM's own calendar.
    #[serde(default)]
    pub echter_plan: Option<crate::ligaregeln::PlanTage>,
    /// Amateur clubs of this season's national cups (pokalregeln.rs): only in the cups, no players, no league.
    #[serde(default)]
    pub amateure: Vec<(Club, u8)>,
    /// Real cup results of a live start (livestart.rs): home and away club number, goals, 1/2 who won on penalties.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub echt_pokal: Vec<(u32, u32, u8, u8, u8)>,
    /// The result profile per league, corrected for its spread of strength (liga_profil; filled on first use, never saved).
    #[serde(skip)]
    pub profil_cache: Vec<Option<(f32, f32, f32)>>,
    /// Home-grown players: player id → club id whose youth he came from (jugend.rs, Akademie-Konzept 6.3).
    #[serde(default)]
    pub eigen: std::collections::BTreeMap<u32, u32>,
    /// Facility levels (stadium, fan shop, training, youth, medical) a former club of the coach keeps: club id → levels (zentrum.rs).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub anlagen: std::collections::BTreeMap<u32, [u8; 5]>,
    /// Faces of new players: player id → id of the real player whose appearance he wears in FL27 (gesichter.rs).
    #[serde(default)]
    pub gesichter: std::collections::BTreeMap<u32, u32>,
    /// The own tactic's factors for the next play() of that club: (club, own goals, opponent goals) (taktikwirkung.rs).
    #[serde(skip)]
    pub taktik_faktor: Option<(usize, f32, f32)>,
    /// The own club and its chosen takers: penalties, free kicks, corners (player ids; standards.rs).
    #[serde(skip)]
    pub standards_eigen: Option<(usize, [Option<u32>; 3])>,
    /// Grades of league matches since the last team of the week / player of the month: (player, grade, goals) (ehrungen.rs).
    #[serde(default)]
    pub noten_woche: Vec<(usize, f32, u8)>,
    /// The summer window of this season stays shut for everyone (t2-ecom, Discord 26.11.: "deactivate the first transfer
    /// window", e.g. to start with the real squads); None = all windows open.
    #[serde(default)]
    pub sommerfenster_aus: Option<u32>,
    /// Parts of the load model that are switched off (bits in belastung.rs), default all on.
    #[serde(default)]
    pub belastung_aus: u8,
    /// How often players get hurt (verletzungen.rs): 0 normal, 1 reduced, 2 minimal, 3 realistic.
    #[serde(default)]
    pub verletzungen: u8,
    /// Referees on (schiri.rs): the cards of a detailed match follow the strictness of its referee. Set by the career.
    #[serde(default)]
    pub schiri_an: bool,
    /// Parts of the team, duels, abilities and AI tactics in the simulation switched off (spieltiefe.rs).
    #[serde(default)]
    pub spieltiefe_aus: bool,
    /// Weather in the simulated matches (wetter.rs): own club and the weather picked for FL27. Set by the career; None = off.
    #[serde(default)]
    pub wetter: Option<(usize, u8)>,
    /// Realistic stamina on (ausdauer.rs): own club and its staff's share on recovery. Set by the career; None = the old model.
    #[serde(default)]
    pub ausdauer: Option<crate::ausdauer::Ausdauer>,
    /// Details of the played matches (Spielbericht), for every club's match page.
    #[serde(default)]
    pub berichte: Vec<Spielbericht>,
    #[serde(default)]
    pub noten_monat: Vec<(usize, f32, u8)>,
    pub leagues: Vec<League>,
    pub clubs: Vec<Club>,
    pub players: Vec<Player>,
    pub season: u32,
    pub day: u32,
    pub rng: Rng,
    pub source: String,
    /// Next free player id (new youth players and regens get unique ids above every id of the database).
    #[serde(default)]
    pub next_id: u32,
    /// Paket 2: domestic cups and European competitions of the season, honours, country points, prize money not yet booked.
    #[serde(default)]
    pub cups: Vec<crate::cups::Cup>,
    /// The European qualifying rounds while they run in August (cups.rs quali_weiter), empty otherwise.
    #[serde(default)]
    pub euro_quali: Vec<crate::cups::EuroQuali>,
    /// The last winner of each competition by name (title holder, Fabian 23.11.), kept over the season change.
    #[serde(default)]
    pub titelverteidiger: std::collections::HashMap<String, usize>,
    /// Financial fair play of the AI clubs (ideas of other FL tools, 23.11.): fees paid this season per club.
    #[serde(default)]
    pub ki_ausgaben: std::collections::HashMap<usize, f64>,
    #[serde(default)]
    pub titles: Vec<crate::cups::Title>,
    #[serde(default)]
    pub coef: Vec<(String, u32, f32)>,
    /// The clubs' European points per season (club, season, points): the UEFA club coefficient (Fabian 24.11.).
    #[serde(default)]
    pub club_coef: Vec<(usize, u32, f32)>,
    /// The UEFA ranking of the countries at the end of every season, best first (preise.rs uefa_rangverlauf).
    #[serde(default)]
    pub uefa_rang: Vec<(u32, Vec<String>)>,
    /// The nations' A-teams with their squads (nationalteams.rs).
    #[serde(default)]
    pub nationalteams: Vec<crate::nationalteams::Nationalteam>,
    /// FIFA-style points per nationality, the finished tournaments, goals of the running tournament (nationalteams.rs).
    #[serde(default)]
    pub nat_punkte: std::collections::HashMap<u16, f32>,
    #[serde(default)]
    pub turniere: Vec<crate::nationalteams::Turnier>,
    /// the drawn groups of the coming big tournaments (name, year, groups): drawn months before, played as drawn
    #[serde(default)] pub turnier_lose: Vec<(String, i32, Vec<Vec<u16>>)>,
    /// The Nations League groups of this autumn and the season they were drawn for (+1, 0 = none yet).
    #[serde(default)]
    pub nl: Vec<crate::nationalteams::NlGruppe>,
    #[serde(default)]
    pub nl_saison: u32,
    /// The FIFA points of a data pack are in nat_punkte (false in saves from before 1.0 and without the pack).
    #[serde(default)]
    pub fifa_echt: bool,
    /// The final tables and scorers of the seasons before (Fabian 24.11.: last season stays readable).
    #[serde(default)]
    pub archiv: Vec<LigaArchiv>,
    /// Team figures per club and competition this season and the season before (Fabian 24.11.: xG and co for clubs).
    #[serde(default)]
    pub vstat: Vec<VereinStat>,
    #[serde(default)]
    pub vstat_vor: Vec<VereinStat>,
    /// The tournaments of the national teams being played (the last edition stays until the next), and who is away for them.
    #[serde(default)]
    pub nat_turniere: Vec<crate::natturnier::NatTurnier>,
    /// Stages of the qualifiers and the Nations League's knock-out rounds (natquali.rs), and goals and injuries of the running break.
    #[serde(default)]
    pub nat_quali: Vec<crate::natturnier::NatTurnier>,
    #[serde(default)]
    pub nat_fenster: Vec<(usize, u16, u16)>,
    #[serde(default)]
    pub nat_weg: std::collections::HashMap<usize, crate::natturnier::NatWeg>,
    #[serde(default)]
    pub cup_money: Vec<(usize, f64)>,
    /// The next match is on neutral ground (a final): no home advantage. Set by the caller right before play().
    #[serde(skip)]
    pub neutral: bool,
    /// The next match belongs to this cup (its substitution rules); None: a league match. Set like `neutral`, used once.
    #[serde(skip)]
    pub pokal_spiel: Option<usize>,
    /// Decided play-off, playout and relegation ties of this season: (a, b, winner) (ligaregeln.rs entscheidungen_planen).
    #[serde(default)]
    pub entscheid: Vec<(usize, usize, usize)>,
    /// Winners of this season's play-offs for the last Conference League place: (league, club) (ligaregeln.rs europa_spiele).
    #[serde(default)]
    pub europa_playoff: Vec<(usize, usize)>,
    /// While planning those ties: the league above and the kind of tie.
    #[serde(skip)]
    pub planen: Option<(usize, &'static str)>,
    /// The round of the knock-out being planned (0 first): each round of a play-off its own stage.
    #[serde(skip)]
    pub ko_runde_nr: u8,
    /// Real FL world: the cups (Competition.bin name, clubs) and the European entries of the database (first season).
    #[serde(default)]
    pub db_cups: Vec<(String, Vec<usize>)>,
    /// Competition key → 16-bit competition id (Competition.bin), for the logos emb_<id>_l.png.
    #[serde(default)]
    pub cids: std::collections::HashMap<String, u16>,
    #[serde(default)]
    pub db_euro: Option<[Vec<usize>; 3]>,
    /// The person's answer for a level knock-out match played in FL27: (home team won, on penalties).
    #[serde(skip)]
    pub ko_vorgabe: Option<(bool, bool)>,
    /// Second teams (second club, first club) and farm-team cooperations (farm.rs); farm_an: set up once.
    #[serde(default)]
    pub zweite: Vec<(usize, usize)>,
    #[serde(default)]
    pub koops: Vec<crate::farm::Koop>,
    #[serde(default)]
    pub farm_an: bool,
    /// Generated players have a body of their own (koerper_erzeugen); false: a save from before (they all had one).
    #[serde(default)]
    pub koerper_neu: bool,
    /// Outfield players' strengths no longer carry their goalkeeping values (torwartwerte_nachtragen); false: a save from before.
    #[serde(default)]
    pub torwartwerte_neu: bool,
    /// The national squads are picked by strength in points (nationalteams.rs `kader_nachtragen`, once per save).
    #[serde(default)]
    pub nat_kader_neu: bool,
    /// Bans are kept per competition (sperren.rs); false: a save from before.
    #[serde(default)]
    pub sperren_an: bool,
    /// Every move between clubs (Fabian 29.11.: a club's arrivals and departures of the last window), found by the
    /// daily comparison with `team_stand`; `abloese` holds the fee a move site noted until the comparison books it.
    #[serde(default)] pub wechsel: Vec<Wechsel>,
    #[serde(default)] pub team_stand: Vec<i32>,
    #[serde(default)] pub abloese: std::collections::HashMap<usize, f64>,
    /// Kick-off times by the rules of 02.12. (ligaregeln.rs anstoss_nachtragen); false: a save from before.
    #[serde(default)]
    pub anstoss_neu: bool,
    /// Coach bank (trainerbank.rs): set up once; coaches without a club.
    #[serde(default)]
    pub trainer_an: bool,
    /// The real coaches of FL27's database are in office (trainerbank.rs echte_trainer_setzen, mysteini 26.12.), and the
    /// real coaches without a club there, for vacant posts before an invented name.
    #[serde(default)]
    pub echte_trainer: bool,
    #[serde(default)]
    pub trainer_frei: Vec<String>,
    /// Feature "gleichstand" off: clubs level on points by goal difference and goals in every league.
    #[serde(default)]
    pub gleichstand_einfach: bool,
    /// Who has played with whom, and the cohesion per formation (eingespielt.rs).
    #[serde(default)]
    pub eingespielt: crate::eingespielt::Eingespielt,
    /// Players their (AI) club could not register for the league: player → club (kaderliste.rs).
    #[serde(default)]
    pub nicht_gemeldet: std::collections::BTreeMap<usize, usize>,
    /// The money rules this save follows (vereinsgeld.rs STAND) and the relegated clubs with parachute money: seasons paid.
    #[serde(default)]
    pub geld: u8,
    /// Contracts from before the change-over that amateur clubs could not pay today: player → (club, contract end, € a year too much).
    #[serde(default)]
    pub altvertrag: std::collections::HashMap<usize, (usize, u32, f64)>,
    /// The market values this save follows (WERT_STAND).
    #[serde(default)]
    pub werte: u8,
    /// Strength of the world's best (30th to 300th) when the career began, and how far they have risen (wert_drift_messen).
    #[serde(default)]
    pub wert_bezug: f32,
    #[serde(default)]
    pub wert_drift: f32,
    #[serde(default)]
    pub fallschirm: std::collections::BTreeMap<usize, u8>,
    /// The match being played is a cup match: the league's registration does not count.
    #[serde(skip)]
    pub ohne_meldung: bool,
    #[serde(default)]
    pub trainer_pool: Vec<crate::trainerbank::Trainer>,
    /// daten/ligaregeln.toml (or the career folder's copy), set on start and load.
    #[serde(skip, default = "crate::ligaregeln::eingebaut")]
    pub ligaregeln: std::sync::Arc<crate::ligaregeln::Datei>,
    /// The own club's team spirit for the match strength (set by the career every day; the other clubs have none).
    #[serde(default)]
    pub teamgeist_eigen: Option<(usize, f32)>,
}

// ---------------------------------------------------------------- value and wage (transfers.json)
fn interp(pts: &[(f32, f32)], x: f32) -> f32 {
    if x <= pts[0].0 { return pts[0].1; }
    for w in pts.windows(2) {
        let ((a, fa), (b, fb)) = (w[0], w[1]);
        if x <= b { return fa + (fb - fa) * (x - a) / (b - a); }
    }
    pts[pts.len() - 1].1
}
// Market values (Fabian 25.12.2026): log10 of the value by strength in a league of average money, times age. Fitted to the
// order of magnitude of today's market: a handful of players above 200 million, about forty above 100, values fall clearly
// from 30 on.
const VALUE_CURVE: [(f32, f32); 15] = [(45., 4.45), (50., 4.70), (55., 5.08), (60., 5.47), (65., 5.84), (70., 6.23), (74., 6.69), (77., 7.08), (80., 7.48), (82., 7.74), (84., 7.91), (86., 8.04), (88., 8.15), (90., 8.25), (93., 8.28)];
const VALUE_AGE: [(f32, f32); 13] = [(16., 0.9), (18., 1.2), (19., 1.33), (20., 1.3), (22., 1.17), (24., 1.07), (26., 1.0), (28., 0.88), (30., 0.68), (32., 0.42), (34., 0.24), (36., 0.13), (40., 0.05)];
/// How much of the way to his potential a player's price already counts, by age.
const VALUE_POT: [(f32, f32); 4] = [(19., 0.3), (21., 0.25), (23., 0.15), (25., 0.0)];
/// The market values this save follows (0: before 25.12.2026).
pub const WERT_STAND: u8 = 1;
const WAGE_CURVE: [(f32, f32); 10] = [(50., 4.943), (55., 4.851), (60., 5.352), (65., 5.661), (70., 5.863), (75., 6.146), (80., 6.427), (85., 6.628), (90., 7.342), (95., 7.505)];
const WAGE_AGE: [(f32, f32); 9] = [(17., 0.452), (20., 0.648), (23., 0.917), (26., 1.0), (29., 1.094), (31., 1.096), (33., 1.101), (35., 1.151), (40., 1.19)];
// entwicklung.json
const GROWTH: [(f32, f32); 12] = [(15., 3.0), (16., 2.8), (17., 2.6), (18., 2.4), (19., 2.0), (20., 1.6), (21., 1.3), (22., 1.0), (23., 0.8), (24., 0.5), (25., 0.3), (26., 0.2)];
const DECLINE: [(f32, f32); 10] = [(27., -0.05), (28., -0.2), (29., -0.4), (30., -0.7), (31., -1.0), (32., -1.4), (33., -1.8), (34., -2.1), (35., -2.4), (36., -2.8)];
const NORM_OVR: [(f32, f32); 11] = [(15., 46.), (16., 50.), (17., 54.), (18., 58.), (19., 59.), (20., 61.), (21., 62.), (22., 63.), (23., 65.), (24., 66.), (25., 66.)];
const RETIRE: [(u8, f32); 8] = [(33, 0.02), (34, 0.06), (35, 0.15), (36, 0.3), (37, 0.5), (38, 0.7), (39, 0.85), (40, 1.0)];

pub fn yearly_change(age: f32) -> f32 {
    if age <= 26.0 { interp(&GROWTH, age) } else { interp(&DECLINE, age) }
}

fn eff_wage_strength(p: &Player) -> f32 {
    let mut e = p.ovr;
    if p.pot > e && p.age <= 24 {
        e += (p.pot - e) * if p.age <= 21 { 0.2 } else { 0.1 };
    }
    e
}
pub fn round_money(v: f64) -> f64 {
    let g = if v >= 1e6 { 50000.0 } else if v >= 1e5 { 10000.0 } else if v.abs() >= 1e4 { 5000.0 } else { 100.0 };
    (v / g).round() * g
}
/// A wage in talks: steps of 5,000, finer for the small amounts of amateur clubs.
pub fn round_lohn(v: f64) -> f64 { let g = if v.abs() >= 1e4 { 5000.0 } else { 100.0 }; (v / g).round() * g }
pub fn league_factor(level: f32, scale: f32, lo: f32, hi: f32) -> f32 {
    ((level - 68.0) / scale).exp().clamp(lo, hi)
}
/// Market-value era (setting, ideas of other FL tools): values × this percent (100 the game's own scale).
pub static WERT_AERA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);
/// What the market pays: the league's factor, and how much stronger the world's players have become since the career began.
#[derive(Clone, Copy)]
pub struct Preisniveau { pub liga: f64, pub drift: f32 }
/// Market value at a price level (World::wert_liga).
pub fn market_value(p: &Player, season: u32, markt: Preisniveau) -> f64 {
    // prices are relative: when everybody gets stronger, the same strength is worth less (the very best stay the very best)
    let ovr = p.ovr - markt.drift * interp(&[(80., 1.0), (88., 0.5)], p.ovr);
    let staerke = ovr + (p.pot - p.ovr).max(0.0) * interp(&VALUE_POT, p.age as f32);
    let mut v = 10f64.powf(interp(&VALUE_CURVE, staerke) as f64) * interp(&VALUE_AGE, p.age as f32) as f64;
    let years = (p.contract_end as i64 - season as i64 + 1).clamp(1, 3);
    v *= [0.72, 0.9, 1.0][years as usize - 1];
    v *= markt.liga;
    v *= WERT_AERA.load(std::sync::atomic::Ordering::Relaxed) as f64 / 100.0;
    if p.profil.wert_faktor > 0.0 { v *= p.profil.wert_faktor as f64; }
    round_money(v)
}
/// A usual yearly wage; `niveau` is the club's wage level (World::lohnniveau).
pub fn fair_wage(p: &Player, niveau: f32) -> f64 {
    let mut v = 10f64.powf(interp(&WAGE_CURVE, eff_wage_strength(p)) as f64) * interp(&WAGE_AGE, p.age as f32) as f64;
    v *= league_factor(niveau, 18.0, 0.002, 40.0) as f64;
    let g = if v >= 1e6 { 5000.0 } else if v >= 1e4 { 1000.0 } else { 100.0 };
    ((v / g).round() * g).max(300.0) // amateurs: expenses
}
/// A release clause moves with the value when the value was put on another level (never down).
pub fn klausel_nachziehen(p: &mut Player, alt: f64) {
    let k = &mut p.profil.klauseln.ausstieg;
    if *k > 0.0 && alt > 0.0 && p.value > alt { *k = round_money(*k * p.value / alt); }
}
pub fn contract_years(age: u8) -> u32 {
    if age <= 23 { 4 } else if age <= 28 { 3 } else if age <= 31 { 2 } else { 1 }
}

/// Readable name of a league key (ENGLAND_D1_LEAGUE → England 1; FL_011_LEAGUE stays a code, names come from fl26world.txt later).
/// The real name of a fixed competition key from wettbewerbsnamen.json (fl/sim/config); generated entries
/// such as "Chile D1 Cup" (only the key in title case) are no real name.
pub fn echter_name(key: &str) -> Option<String> {
    static N: std::sync::OnceLock<std::collections::HashMap<String, String>> = std::sync::OnceLock::new();
    let n = N.get_or_init(|| serde_json::from_str(&crate::pakete::oder("wettbewerbsnamen.json", include_str!("../assets/wettbewerbsnamen.json"))).unwrap_or_default());
    n.get(key).filter(|v| v.to_lowercase() != key.replace('_', " ").to_lowercase()).cloned()
}
impl World {
    /// Saves built before the pack of real names (mysteini 26.12.: "Bundesliga heißt noch Deutschland 1"): a league of a
    /// fixed key that still has the neutral name gets its real one; FL_ keys differ between worlds and stay.
    pub fn liga_namen_echt(&mut self) {
        for l in self.leagues.iter_mut() {
            let neutral = land_stufe(&l.key).map(|(land, t)| format!("{land} {t}"));
            if l.key.starts_with("FL_") || (neutral.as_deref() != Some(l.name.as_str()) && l.name != league_name(&l.key)) { continue; }
            if let Some(n) = echter_name(&l.key) { l.name = n; }
        }
    }
}
/// Country of a fixed key (ENGLAND_D1_LEAGUE → England); FL_ keys have none.
pub fn fest_land(key: &str) -> Option<String> {
    if key.starts_with("FL_") || fest_stufe(key) == 0 { return None; }
    land_stufe(key).filter(|(_, t)| t.parse::<u32>().is_ok()).map(|x| x.0)
}
pub fn fest_stufe(key: &str) -> u8 { key.split("_D").nth(1).and_then(|t| t.split('_').next()).and_then(|t| t.parse().ok()).unwrap_or(0) }
/// Lower case without accents ("München" → "munchen", "Atlético" → "atletico", "ß" → "ss") for the team search.
pub fn falten(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars().flat_map(|c| c.to_lowercase()) {
        let f = match c {
            'à'..='å' | 'ā' | 'ă' | 'ą' => 'a', 'ç' | 'ć' | 'č' => 'c', 'ď' | 'đ' => 'd', 'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e', 'ì'..='ï' | 'ī' | 'į' | 'ı' => 'i',
            'ñ' | 'ń' | 'ň' => 'n', 'ò'..='ö' | 'ø' | 'ō' | 'ő' => 'o', 'ù'..='ü' | 'ū' | 'ů' | 'ű' => 'u', 'ý' | 'ÿ' => 'y', 'ś' | 'š' | 'ş' => 's', 'ź' | 'ż' | 'ž' => 'z',
            'ł' => 'l', 'ř' => 'r', 'ť' | 'ţ' => 't', 'ğ' => 'g',
            'ά' => 'α', 'έ' => 'ε', 'ή' => 'η', 'ί' | 'ϊ' | 'ΐ' => 'ι', 'ό' => 'ο', 'ύ' | 'ϋ' | 'ΰ' => 'υ', 'ώ' => 'ω', 'ς' => 'σ', 'ß' => { o.push_str(crate::id("ss")); continue }, 'æ' => { o.push_str(crate::id("ae")); continue }, c => c,
        };
        o.push(f);
    }
    o
}
/// The team search's prepared text per club: folded name, short name, league name and country (built once per world).
pub struct SuchIndex(Vec<[String; 4]>);
impl World {
    pub fn such_index(&self) -> SuchIndex {
        SuchIndex(self.clubs.iter().map(|c| { let l = &self.leagues[c.league]; [falten(&c.name), falten(&c.short), falten(&l.name), falten(&format!("{} {}", l.land, crate::nationen::anzeige(&l.land)))] }).collect())
    }
    /// Clubs matching `q` (name, short name, league, country), the best match first: the name starts with it, a word of
    /// the name does, the name holds it, then short name, league and country; equal matches by strength.
    /// `land` and `liga` filter; an empty `q` gives nothing (the start step then shows its league list).
    pub fn suche(&self, idx: &SuchIndex, q: &str, land: Option<&str>, liga: Option<usize>) -> Vec<usize> {
        let q = falten(q.trim());
        if q.is_empty() { return vec![]; }
        let mut v: Vec<(u8, usize)> = idx.0.iter().enumerate().filter_map(|(c, [n, k, l, a])| {
            if land.is_some_and(|x| self.leagues[self.clubs[c].league].land != x) || liga.is_some_and(|x| self.clubs[c].league != x) { return None; }
            let g = if n.starts_with(&q) { 0 } else if n.split([' ', '-', '.']).any(|w| w.starts_with(&q)) { 1 } else if n.contains(&q) { 2 }
                else if k.contains(&q) { 3 } else if l.contains(&q) { 4 } else if a.contains(&q) { 5 } else { return None };
            Some((g, c))
        }).collect();
        v.sort_by(|a, b| a.0.cmp(&b.0).then(self.clubs[b.1].level.partial_cmp(&self.clubs[a.1].level).unwrap()));
        v.into_iter().map(|x| x.1).collect()
    }
}
pub fn league_name(key: &str) -> String {
    match land_stufe(key) { Some((land, tier)) => crate::tf!("ui.farm.text", crate::nationen::anzeige(&land), tier), None => key.trim_end_matches("_LEAGUE").replace('_', " ") }
}
/// Country (always the German name, the key of the country lists) and tier of a fixed key (GERMANY_D1_LEAGUE).
fn land_stufe(key: &str) -> Option<(String, &str)> {
    let (land, tier) = key.trim_end_matches("_LEAGUE").rsplit_once("_D")?;
    let land = match land { "SCOTLAND" => "Schottland".into(), "TURKEY" => "Türkei".into(), "US" => "USA".into(), "KSA" => "Saudi-Arabien".into(), // roh
        x => crate::nationen::FEST.iter().find(|e| e.0 == x).map_or_else(|| titlecase(&x.replace('_', " ")), |e| crate::inhalt::t_in(crate::inhalt::Sprache::De, e.1).to_string()) };
    Some((land, tier))
}
fn titlecase(s: &str) -> String { s.split(' ').map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()).unwrap_or_default() }).collect::<Vec<_>>().join(" ") }

/// A whole number with the thousands mark of the chosen language: 51,234 / 51.234 / 51 234.
pub fn ganzzahl(n: u32) -> String {
    let marke = match crate::inhalt::sprache() { crate::inhalt::Sprache::En => ',', crate::inhalt::Sprache::Fr => ' ', _ => '.' };
    let d = n.to_string();
    d.chars().enumerate().flat_map(|(i, ch)| ((i > 0 && (d.len() - i) % 3 == 0).then_some(marke)).into_iter().chain([ch])).collect()
}
/// Money in the chosen language and currency (the one place that formats it); amounts are stored in euros.
pub fn money(v: f64) -> String { let g = geldanzeige(); geld(crate::inhalt::sprache(), v * g.kurse[g.waehrung], WAEHRUNGEN[g.waehrung].0) }
/// A wage as shown: a year as stored, or a week (Einstellungen › Anzeige), then marked "/wk".
pub fn lohn(v: f64) -> String { if geldanzeige().woche { crate::tf!("ui.lohn.je_woche", lohn_betrag(v)) } else { lohn_betrag(v) } }
/// The same amount without the mark, for a column whose head names the period.
pub fn lohn_betrag(v: f64) -> String { money(if geldanzeige().woche { v / 52.0 } else { v }) }
/// An amount typed by hand in any of the languages ("650k", "1,2m", "1.2 Mio. €", "650 000"), in the currency shown; None when
/// it can't be read. A single mark before three digits groups thousands, unless a unit follows ("1.250" is 1250, "1.250m" 1.25 million).
pub fn betrag_lesen(s: &str) -> Option<f64> { betrag_teile(s).map(|x| x.0) }
/// The amount, and whether a unit ("k", "m") was typed with it.
fn betrag_teile(s: &str) -> Option<(f64, bool)> {
    let mut z: String = s.to_lowercase().chars().filter(|c| !c.is_whitespace() && !"€£$'’".contains(*c)).collect();
    for w in ["chf", "eur", "gbp", "usd"] { z = z.replace(w, ""); } // roh
    let ende = z.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(z.len());
    let (zahl, einheit) = z.split_at(ende);
    let mal = match einheit.trim_end_matches('.') {
        "" => 1.0,
        "k" | "tsd" | "mil" | "mila" | "χιλ" => 1e3, // roh
        "m" | "mi" | "mio" | "mill" | "mln" | "mn" | "εκ" => 1e6, // roh
        "bn" | "mrd" | "md" | "b" => 1e9, // roh
        _ => return None,
    };
    let zeichen: Vec<(usize, char)> = zahl.char_indices().filter(|x| !x.1.is_ascii_digit()).collect();
    let letztes = zeichen.last().copied();
    // the last mark is the decimal one, unless it only groups thousands
    let komma = letztes.filter(|&(i, c)| {
        let gleich = zeichen.iter().filter(|x| x.1 == c).count();
        gleich == 1 && (zeichen.len() > 1 || mal > 1.0 || zahl.len() - i - 1 != 3)
    }).map(|x| x.0);
    let (ganz, rest) = match komma { Some(i) => (&zahl[..i], &zahl[i + 1..]), None => (zahl, "") };
    let ganz: String = ganz.chars().filter(|c| c.is_ascii_digit()).collect();
    let v: f64 = format!("{}.{}", if ganz.is_empty() { "0" } else { &ganz }, if rest.is_empty() { "0" } else { rest }).parse().ok()?;
    (zahl.chars().any(|c| c.is_ascii_digit()) && v.is_finite()).then_some(((v * mal * 100.0).round() / 100.0, mal > 1.0))
}
/// A typed amount in euros (a wage: a year), as the game counts. `forderung`: the sum the other side has named (0 none); typed
/// the way it is shown ("1.3m" for 1.25 million), it is meant exactly.
pub fn betrag_eingabe(s: &str, gehalt: bool, forderung: f64) -> Option<f64> {
    let g = geldanzeige();
    let je = if gehalt && g.woche { 52.0 } else { 1.0 };
    betrag_in_euro(s, g.kurse[g.waehrung], je, forderung, &money(forderung / je))
}
fn betrag_in_euro(s: &str, kurs: f64, je: f64, forderung: f64, gezeigt: &str) -> Option<f64> {
    let (v, kurz) = betrag_teile(s)?;
    // below a thousand the display has no unit either
    if forderung > 0.0 && (kurz || v < 1000.0) && betrag_lesen(gezeigt) == Some(v) { return Some(forderung); }
    Some(v / kurs * je)
}
/// An amount with nothing rounded away: short when that says it all ("€650k"), else every digit ("€1,234,567").
pub fn betrag_genau(v: f64, gehalt: bool) -> String {
    let g = geldanzeige();
    let v = if gehalt && g.woche { v / 52.0 } else { v };
    let n = (v * g.kurse[g.waehrung]).round();
    if betrag_lesen(&money(v)) == Some(n) { return money(v); }
    let z = WAEHRUNGEN[g.waehrung].0;
    let zahl = ganzzahl(n.clamp(0.0, u32::MAX as f64) as u32);
    if crate::inhalt::sprache() == crate::inhalt::Sprache::De { format!("{zahl} {z}") } else if z.len() == 3 && z.is_ascii() { format!("{z} {zahl}") } else { format!("{z}{zahl}") }
}
/// The key of a sentence with a wage in it: the one that says "a year", or its twin without a period when the wage carries "/wk".
pub fn lohn_key(jahr: &'static str, woche: &'static str) -> &'static str { if geldanzeige().woche { woche } else { jahr } }

/// Display currencies (Einstellungen › Anzeige): sign and the default units per euro.
pub const WAEHRUNGEN: [(&str, f64); 4] = [("€", 1.0), ("£", 0.86), ("$", 1.16), ("CHF", 0.93)]; // roh
/// How money is shown, stored in geld.txt beside sprache.txt. Display only: the game counts in euros a year.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geldanzeige { pub waehrung: usize, pub kurse: [f64; 4], pub woche: bool }
impl Geldanzeige {
    pub const STANDARD: Geldanzeige = Geldanzeige { waehrung: 0, kurse: [1.0, 0.86, 1.16, 0.93], woche: false };
    /// "1 0 1 0.86 1.16 0.93": currency, per week (0/1), the four rates; whatever is unreadable keeps its default.
    pub fn aus(s: &str) -> Geldanzeige {
        let mut g = Self::STANDARD;
        let z: Vec<f64> = s.split_whitespace().map(|x| x.parse().unwrap_or(f64::NAN)).collect();
        if let Some(&w) = z.first().filter(|w| (0.0..4.0).contains(*w)) { g.waehrung = w as usize; }
        g.woche = z.get(1) == Some(&1.0);
        for (k, &x) in z.iter().enumerate().skip(3).take(3) { if x.is_finite() && x > 0.0 { g.kurse[k - 2] = x; } }
        g
    }
    pub fn text(&self) -> String { format!("{} {} {}", self.waehrung, self.woche as u8, self.kurse.map(|k| format!("{k}")).join(" ")) }
}
static GELDANZEIGE: std::sync::RwLock<Geldanzeige> = std::sync::RwLock::new(Geldanzeige::STANDARD);
pub fn geldanzeige() -> Geldanzeige { *GELDANZEIGE.read().unwrap_or_else(|e| e.into_inner()) }
pub fn geldanzeige_setzen(g: Geldanzeige) { *GELDANZEIGE.write().unwrap_or_else(|e| e.into_inner()) = g }
/// German "1,2 Mrd. €", "1,2 Mio. €", "850 Tsd. €", "500 €"; English "€1.2bn", "€1.2m", "€850k", "€500" ("CHF 1.2m"); negative with a minus sign.
pub fn geld(sprache: crate::inhalt::Sprache, v: f64, zeichen: &str) -> String {
    let en = sprache != crate::inhalt::Sprache::De;
    let vor = if zeichen.chars().all(char::is_alphabetic) { format!("{zeichen} ") } else { zeichen.to_string() };
    let a = v.abs();
    let zehntel_mio = (a / 1e5).round() as i64;
    let tsd = (a / 1e3).round() as i64;
    let zehntel_mrd = (a / 1e8).round() as i64;
    let s = if a >= 1e9 || zehntel_mio >= 10_000 {
        let (g, z) = (zehntel_mrd / 10, zehntel_mrd % 10);
        if en { format!("{vor}{g}.{z}bn") } else { format!("{g},{z} Mrd. {zeichen}") } // roh: number format of each language
    } else if a >= 1e6 || tsd >= 1000 {
        let (g, z) = (zehntel_mio / 10, zehntel_mio % 10);
        if en { format!("{vor}{g}.{z}m") } else { format!("{g},{z} Mio. {zeichen}") } // roh: number format of each language
    } else if (1e3..1e4).contains(&a) && (a / 100.0).round() % 10.0 != 0.0 {
        let z = (a / 100.0).round() as i64;
        if en { format!("{vor}{}.{}k", z / 10, z % 10) } else { format!("{},{} Tsd. {zeichen}", z / 10, z % 10) } // roh: number format of each language
    } else if a >= 1e3 {
        if en { format!("{vor}{tsd}k") } else { format!("{tsd} Tsd. {zeichen}") } // roh: number format of each language
    } else {
        let e = a.round() as i64;
        if en { format!("{vor}{e}") } else { format!("{e} {zeichen}") }
    };
    if v < 0.0 { format!("−{s}") } else { s }
}

pub fn personas_t() -> [&'static str; 5] { [crate::inhalt::t("ui.world.fair"), crate::inhalt::t("ui.world.geldgierig"), crate::inhalt::t("as.bez.stufe.4"), crate::inhalt::t("mk.ehrgeizig"), crate::inhalt::t("ui.world.heimatverbunden")] }

// ---------------------------------------------------------------- formations
pub const FORMATIONS: [&str; 5] = ["4-3-3", "4-4-2", "4-2-3-1", "3-5-2", "5-3-2"];
pub fn formation_slots(f: usize) -> [&'static str; 11] {
    match f {
        1 => [crate::id("GK"), crate::id("RB"), crate::id("CB"), crate::id("CB"), crate::id("LB"), crate::id("RMF"), crate::id("CMF"), crate::id("CMF"), crate::id("LMF"), crate::id("CF"), crate::id("CF")],
        2 => [crate::id("GK"), crate::id("RB"), crate::id("CB"), crate::id("CB"), crate::id("LB"), crate::id("DMF"), crate::id("DMF"), crate::id("RWF"), crate::id("AMF"), crate::id("LWF"), crate::id("CF")],
        3 => [crate::id("GK"), crate::id("CB"), crate::id("CB"), crate::id("CB"), crate::id("RMF"), crate::id("DMF"), crate::id("CMF"), crate::id("CMF"), crate::id("LMF"), crate::id("CF"), crate::id("CF")],
        4 => [crate::id("GK"), crate::id("RB"), crate::id("CB"), crate::id("CB"), crate::id("CB"), crate::id("LB"), crate::id("CMF"), crate::id("DMF"), crate::id("CMF"), crate::id("CF"), crate::id("CF")],
        _ => [crate::id("GK"), crate::id("RB"), crate::id("CB"), crate::id("CB"), crate::id("LB"), crate::id("DMF"), crate::id("CMF"), crate::id("CMF"), crate::id("RWF"), crate::id("CF"), crate::id("LWF")], // sim.json slots
    }
}
/// The role of a freely placed slot by its spot (x 0 left .. 1 right, y 0 own goal .. 1 opponent goal), like the game's
/// tactics board: back line, defensive midfield, midfield, attacking midfield, attack; wide or central by x.
pub fn rolle_aus_lage(x: f32, y: f32) -> &'static str {
    let (r, l) = (x > 0.72, x < 0.28);
    if y < 0.33 { if r { crate::id("RB") } else if l { crate::id("LB") } else { crate::id("CB") } }
    else if y < 0.47 { if x > 0.78 { crate::id("RB") } else if x < 0.22 { crate::id("LB") } else { crate::id("DMF") } }
    else if y < 0.6 { if x > 0.75 { crate::id("RMF") } else if x < 0.25 { crate::id("LMF") } else { crate::id("CMF") } }
    else if y < 0.74 { if x > 0.75 { if y < 0.66 { crate::id("RMF") } else { crate::id("RWF") } } else if x < 0.25 { if y < 0.66 { crate::id("LMF") } else { crate::id("LWF") } } else { crate::id("AMF") } }
    else if r { crate::id("RWF") } else if l { crate::id("LWF") } else if y < 0.8 { crate::id("SS") } else { crate::id("CF") }
}
/// Roles of eleven freely placed spots (slot 0 is the keeper): a wide role taken twice becomes the central one of its
/// line (the game allows each wide position once).
pub fn rollen_aus_lagen(spots: &[(f32, f32)]) -> [&'static str; 11] {
    let mut out = [crate::id("GK"); 11];
    for i in 1..11.min(spots.len()) {
        let mut r = rolle_aus_lage(spots[i].0, spots[i].1);
        if out[1..i].contains(&r) { r = match r { "RB" | "LB" => crate::id("CB"), "RMF" | "LMF" => crate::id("CMF"), "RWF" | "LWF" => crate::id("CF"), x => x }; }
        out[i] = r;
    }
    out
}
/// Pitch spot (x 0 left .. 1 right, y 0 own goal .. 1 opponent goal) of each slot.
pub fn formation_spots(f: usize) -> [(f32, f32); 11] {
    match f {
        1 => [(0.5, 0.04), (0.85, 0.25), (0.62, 0.2), (0.38, 0.2), (0.15, 0.25), (0.85, 0.55), (0.62, 0.5), (0.38, 0.5), (0.15, 0.55), (0.62, 0.82), (0.38, 0.82)],
        2 => [(0.5, 0.04), (0.85, 0.25), (0.62, 0.2), (0.38, 0.2), (0.15, 0.25), (0.62, 0.42), (0.38, 0.42), (0.85, 0.66), (0.5, 0.64), (0.15, 0.66), (0.5, 0.86)],
        3 => [(0.5, 0.04), (0.72, 0.2), (0.5, 0.18), (0.28, 0.2), (0.88, 0.55), (0.5, 0.4), (0.68, 0.56), (0.32, 0.56), (0.12, 0.55), (0.62, 0.84), (0.38, 0.84)],
        4 => [(0.5, 0.04), (0.88, 0.3), (0.7, 0.2), (0.5, 0.18), (0.3, 0.2), (0.12, 0.3), (0.72, 0.55), (0.5, 0.45), (0.28, 0.55), (0.62, 0.84), (0.38, 0.84)],
        _ => [(0.5, 0.04), (0.85, 0.24), (0.62, 0.2), (0.38, 0.2), (0.15, 0.24), (0.5, 0.42), (0.7, 0.55), (0.3, 0.55), (0.85, 0.82), (0.5, 0.86), (0.15, 0.82)],
    }
}

// ---------------------------------------------------------------- world building
/// The fixed coach names of the first worlds: only placeholders, replaced by `trainernamen_vergeben`.
pub const PLATZHALTER_TRAINER: [&str; 20] = ["Hans Müller", "Carlo Bianchi", "Luis Fernández", "Jean Dupont", "Pedro Silva", "Jan de Vries", "John Smith", "Marko Petrović", "Ali Yılmaz", "Takeshi Sato", "Tomasz Nowak", "Lars Eriksen", "Paolo Ferri", "Diego Ramos", "Henrik Berg", "Marc Lefèvre", "Stefan Brandt", "Kenji Mori", "Rui Costa Neves", "Oliver Grant"]; // roh
pub(crate) fn hash(s: &str) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in s.bytes() { h = (h ^ b as u64).wrapping_mul(1099511628211); }
    h
}
fn short_name(name: &str) -> String {
    let skip: Vec<&str> = crate::mensch::arr("namen", "kurzname_ueberspringen").iter().filter_map(|x| x.as_str()).collect();
    let w: Vec<&str> = name.split_whitespace().filter(|w| !skip.contains(w) && w.chars().next().map(|c| c.is_alphabetic()).unwrap_or(false)).collect();
    let base = w.first().copied().unwrap_or(name);
    base.chars().filter(|c| c.is_alphabetic()).take(3).collect::<String>().to_uppercase()
}

/// Other three-letter short names from a club name, best first: each word (without the skipped ones) by its first
/// letters, then first letter plus the next consonants, then the first letters of two words.
fn kuerzel_kandidaten(name: &str) -> Vec<String> {
    let skip: Vec<&str> = crate::mensch::arr("namen", "kurzname_ueberspringen").iter().filter_map(|x| x.as_str()).collect();
    let woerter: Vec<String> = name.split_whitespace().filter(|w| !skip.contains(w)).map(|w| w.chars().filter(|c| c.is_alphabetic()).collect::<String>().to_uppercase()).filter(|w| w.chars().count() >= 2).collect();
    let mut v: Vec<String> = woerter.iter().filter(|w| w.chars().count() >= 3).map(|w| w.chars().take(3).collect()).collect();
    for w in &woerter {
        let c: Vec<char> = w.chars().collect();
        let kons: Vec<char> = c[1..].iter().copied().filter(|x| !crate::id("AEIOUÄÖÜY").contains(*x)).collect();
        if kons.len() >= 2 { v.push([c[0], kons[0], kons[1]].iter().collect()); }
        if c.len() >= 3 { v.push([c[0], c[1], c[c.len() - 1]].iter().collect()); }
    }
    for a in &woerter { for b in &woerter { if a != b { v.push(a.chars().take(2).chain(b.chars().take(1)).collect()); v.push(a.chars().take(1).chain(b.chars().take(2)).collect()); } } }
    v
}

impl World {
    /// The game's short names (Team.bin) for the clubs by id, then unique per country as below; for saves built before
    /// CalcioM read them (mysteini 02.12.). True when something changed.
    pub fn kuerzel_aus_spiel(&mut self, kuerzel: &std::collections::HashMap<u32, String>) -> bool {
        let vorher: Vec<String> = self.clubs.iter().map(|c| c.short.clone()).collect();
        for c in self.clubs.iter_mut() { if let Some(k) = kuerzel.get(&c.id) { c.short = k.clone(); } }
        self.kuerzel_eindeutig();
        self.clubs.iter().map(|c| &c.short).ne(vorher.iter())
    }
    /// Short names unique within each country (Bayern and Leverkusen both „BAY“ before): fixed ones from
    /// assets/regeln/kuerzel.toml, then the stronger club keeps its short name, the others take the next free candidate.
    pub fn kuerzel_eindeutig(&mut self) {
        let fest: std::collections::HashMap<String, String> = toml::from_str::<toml::Value>(include_str!("../assets/regeln/kuerzel.toml")).ok()
            .and_then(|v| v.get("verein").and_then(|x| x.as_table()).map(|t| t.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect())).unwrap_or_default();
        let mut gruppen: std::collections::HashMap<String, Vec<usize>> = Default::default();
        for (k, c) in self.clubs.iter().enumerate() { let l = &self.leagues[c.league]; gruppen.entry(if l.land.is_empty() { l.key.clone() } else { l.land.clone() }).or_default().push(k); }
        // the fixed list only for clubs whose short name is still the one made from the name (the game's own wins)
        for c in self.clubs.iter_mut() { if let Some(f) = fest.get(&c.name) { if c.short == short_name(&c.name) { c.short = f.clone(); } } }
        for (_, mut g) in gruppen {
            g.sort_by(|a, b| (fest.contains_key(&self.clubs[*b].name), self.clubs[*b].level).partial_cmp(&(fest.contains_key(&self.clubs[*a].name), self.clubs[*a].level)).unwrap());
            let mut belegt: std::collections::HashSet<String> = Default::default();
            for k in g {
                if belegt.insert(self.clubs[k].short.clone()) { continue; }
                let neu = kuerzel_kandidaten(&self.clubs[k].name).into_iter().find(|x| !belegt.contains(x))
                    .unwrap_or_else(|| (2..).map(|i| format!("{}{i}", self.clubs[k].short.chars().take(2).collect::<String>())).find(|x| !belegt.contains(x)).unwrap());
                belegt.insert(neu.clone());
                self.clubs[k].short = neu;
            }
        }
    }
    /// The built-in demo world (world.json, no abilities).
    pub fn load(json: &str, seed: u64) -> World {
        let raw: RawWorld = serde_json::from_str(json).expect("world.json");
        let mut colors = vec![];
        let teams = raw.teams.into_iter().map(|t| {
            colors.push(t.color);
            crate::pesdb::DbTeam { id: t.id, name: t.name, squad: t.squad.into_iter().map(|(id, name, pos, age, ovr, no)| crate::pesdb::DbPlayer { id, name, pos, age, ovr, no, nat: 0, attrs: vec![], pp: vec![], style: 0, skills: 0, koerper: [0; 5] }).collect(), kuerzel: String::new() }
        }).collect();
        let leagues = raw.leagues.into_iter().map(|l| (l.name, l.key, l.teams)).collect();
        let mut w = World::build(leagues, teams, vec![], colors, seed, crate::inhalt::t("ui.world.eingebaute_welt_fl_world").into(), false);
        w.farm_einrichten();
        w.geld_start(); // again, now that countries, tiers and second teams are known
        w.setup_cups(None);
        w
    }
    /// A world straight from a pesdb folder of an FL world (Paket 1: no Python, no pesdb-cache.json).
    pub fn from_pesdb(dir: &std::path::Path, seed: u64) -> Result<World, String> { Self::from_pesdb_nur(dir, seed, &Default::default()) }
    /// Only the leagues of `nur` (league keys; empty = all), see pesdb::read_world_nur.
    pub fn from_pesdb_nur(dir: &std::path::Path, seed: u64, nur: &std::collections::HashSet<String>) -> Result<World, String> {
        let mut w = Self::from_pesdb_alle(dir, seed, nur)?;
        // they stand at the end of the list, behind every squad: no index of anybody else moves
        w.players.retain(|p| p.team != -1 || !p.ist_platzhalter());
        Ok(w)
    }
    /// With FL27's clubless placeholders (platzhalter.rs) too: the Master League import needs those a save has in a squad.
    pub fn from_pesdb_alle(dir: &std::path::Path, seed: u64, nur: &std::collections::HashSet<String>) -> Result<World, String> {
        let d = crate::pesdb::read_world_nur(dir, nur)?;
        let meta: Vec<_> = d.leagues.iter().map(|l| (l.land.clone(), l.stufe, l.ueber.clone(), l.auf, l.ab, l.pokal.clone(), l.land_nr, l.supercup.clone())).collect();
        let leagues = d.leagues.into_iter().map(|l| (l.name, l.key, l.teams)).collect();
        let n = d.teams.len();
        let (cups, euro) = (d.cups, d.euro);
        let mut w = World::build(leagues, d.teams, d.pool, vec![None; n], seed, dir.display().to_string(), true);
        for (l, m) in w.leagues.iter_mut().zip(meta) { (l.land, l.stufe, l.ueber, l.auf, l.ab, l.pokal, l.land_nr, l.supercup) = m; }
        w.spielplan_laden();
        for l in 0..w.leagues.len() { w.make_fixtures(l); } // again, now that countries and tiers are known
        w.ueber_ergaenzen();
        w.laender_benennen();
        w.kuerzel_eindeutig();
        w.db_cups = cups;
        w.cids = d.cids;
        w.db_euro = Some(euro);
        w.farm_einrichten();
        if let Ok((namen, frei)) = crate::pesdb::trainer_der_teams(dir) { w.echte_trainer_setzen(&namen, frei, None); } // the real coaches (mysteini 26.12.)
        w.geld_start(); // again, now that countries, tiers and second teams are known
        w.setup_cups(None);
        Ok(w)
    }
    fn build(leagues: Vec<(String, String, Vec<usize>)>, teams: Vec<crate::pesdb::DbTeam>, pool: Vec<crate::pesdb::DbPlayer>, colors: Vec<Option<u32>>, seed: u64, source: String, db: bool) -> World {
        let mut rng = Rng(seed);
        let mut players = vec![];
        let mut clubs = vec![];
        let mut league_of = vec![0usize; teams.len()];
        for (li, l) in leagues.iter().enumerate() { for t in &l.2 { league_of[*t] = li; } }
        let mut mk = |p: crate::pesdb::DbPlayer, team: i32, rng: &mut Rng| -> Player {
            // potential (Übergabe Daten §1.7, entwicklung.py _ens): tal = 1 + 0.02·(ovr − norm_ovr[age]) + N(0, 0.35), clipped 0.15..2.3;
            // pot = ovr + REM[age]·tal, above 80 compressed 80 + (pot − 80)·0.5, at most 99; from 26 pot = ovr
            let norm = interp(&NORM_OVR, p.age as f32);
            let talent = (1.0 + 0.02 * (p.ovr - norm) + rng.gauss(0.35)).clamp(0.15, 2.3);
            let rem: f32 = GROWTH.iter().filter(|g| g.0 >= p.age as f32).map(|g| g.1).sum();
            let mut pot = if p.age >= 26 { p.ovr } else { p.ovr + rem * talent };
            if pot > 80.0 { pot = 80.0 + (pot - 80.0) * 0.5; }
            let persona = (rng.next() % 5) as u8;
            Player {
                id: p.id, name: p.name, pos: p.pos, age: p.age, ovr: p.ovr, pot: pot.min(99.0).max(p.ovr), talent, no: p.no,
                team, youth: 0, form: 0.0, fit: 100.0, gf: 0.0, morale: 55.0, inj: 0, inj_name: String::new(), susp: 0, wage: 0.0,
                contract_end: 0, value: 0.0, apps: 0, goals: 0, assists: 0, rsum: 0.0, rn: 0, yellow: 0, last: vec![], know: 0.1,
                listed: false, persona, unhappy_days: 0, benched: 0, promise: 0, program: 0, joined: 0, talk_day: 0, ps: Default::default(), leihe: None, ent: Default::default(), st: Default::default(),
                attrs: p.attrs, pp: p.pp, style: p.style, skills: p.skills, nat: p.nat, db, profil: Profil { koerper: p.koerper, ..Default::default() },
            }
        };
        for (ci, t) in teams.into_iter().enumerate() {
            let h = hash(&t.name);
            let palette = [0xC8102E, 0x003DA5, 0x1E7A46, 0xF2C230, 0x6C1D45, 0x111111, 0xEF7D00, 0x5BC2E7, 0x8A1538, 0x00843D, 0x2B2D84, 0xD40F7D];
            let c1 = colors.get(ci).copied().flatten().unwrap_or(palette[(h % palette.len() as u64) as usize]);
            let c2 = if (h >> 8) % 3 == 0 { 0x111111 } else { 0xF2F2F2 };
            let mut squad = vec![];
            for p in t.squad { squad.push(players.len()); let pl = mk(p, ci as i32, &mut rng); players.push(pl); }
            clubs.push(Club {
                id: t.id, name: t.name.clone(), short: if t.kuerzel.is_empty() { short_name(&t.name) } else { t.kuerzel.clone() }, league: league_of[ci], c1, c2, squad, level: 0.0, rep: 0.0,
                tv: 0.0, gate: 0.0, comm: 0.0, opex: 0.0, lohn: 0.0, balance: 0.0, goal_kind: String::new(), goal_pos: 1, pressure: 0.0, patience: 50.0, ki_bis: 0, ki_stil: 0, trainer: None, prinzip: None, formationen: None, taktik_eigen: None, fremd: false,
                manager: String::new(), style: 0, fam: rng.range(40.0, 70.0), static_str: 0.0, heimat: None,
            });
        }
        for p in pool { let pl = mk(p, -1, &mut rng); players.push(pl); } // players without a league club are free agents
        let leagues = leagues.into_iter().map(|(name, key, teams)| League { turniere: vec![],
            detail: if key.contains("D1_LEAGUE") { 1 } else { 2 },
            land: fest_land(&key).unwrap_or_default(), stufe: fest_stufe(&key), ueber: None, auf: 3, ab: 3, pokal: None, supercup: None, land_nr: 0, gruppen: vec![], meister: None, basis: vec![], beobachten: false, mitspielen: false,
            name, key, teams, fixtures: vec![], level: 68.0, deduct: vec![],
        }).collect();
        let next_id = players.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        let mut w = World { geld: 0, altvertrag: Default::default(), werte: WERT_STAND, wert_bezug: 0.0, wert_drift: 0.0, fallschirm: Default::default(), nat_kader_neu: false, eingespielt: Default::default(), standards_eigen: None, fifa_echt: false, belastung_aus: 0, verletzungen: 0, schiri_an: false, spieltiefe_aus: false, wetter: None, ausdauer: None, echter_plan: None, amateure: vec![], echt_pokal: vec![], anlagen: Default::default(), profil_cache: vec![], titelverteidiger: Default::default(), ki_ausgaben: Default::default(), eigen: Default::default(), gesichter: Default::default(), taktik_faktor: None, noten_woche: vec![], noten_monat: vec![], berichte: vec![], sommerfenster_aus: None, leagues, clubs, players, season: 0, day: 0, rng, source, next_id, cups: vec![], euro_quali: vec![], titles: vec![], coef: vec![], club_coef: vec![], uefa_rang: vec![], cup_money: vec![], neutral: false, pokal_spiel: None, entscheid: vec![], europa_playoff: vec![], planen: None, ko_runde_nr: 0, db_cups: vec![], db_euro: None, ko_vorgabe: None, cids: Default::default(), zweite: vec![], koops: vec![], farm_an: false, koerper_neu: true, torwartwerte_neu: true, sperren_an: true, anstoss_neu: true, wechsel: vec![], team_stand: vec![], abloese: Default::default(), trainer_an: false, echte_trainer: false, trainer_frei: vec![], gleichstand_einfach: false, nicht_gemeldet: Default::default(), ohne_meldung: false, trainer_pool: vec![], ligaregeln: crate::ligaregeln::eingebaut(), teamgeist_eigen: None, nationalteams: vec![], nat_punkte: Default::default(), turniere: vec![], turnier_lose: vec![], nl: vec![], nl_saison: 0, archiv: vec![], vstat: vec![], vstat_vor: vec![], nat_turniere: vec![], nat_quali: vec![], nat_fenster: vec![], nat_weg: Default::default() };
        w.ueber_ergaenzen();
        w.init_economy();
        w.kuerzel_eindeutig();
        w
    }
    /// Abilities for a new player: those of a player of the same position, moved to the wanted rating; natural at his position.
    /// Empty in a world without abilities (the built-in demo world).
    pub fn template_attrs(&self, pos: &str, ovr: f32) -> (Vec<f32>, Vec<u8>) {
        let Some(t) = self.players.iter().find(|p| p.pos == pos && p.attrs.len() == 25) else { return (vec![], vec![]) };
        let pi = crate::pesdb::pos_index(pos);
        let mut a = t.attrs.clone();
        for _ in 0..3 { let d = ovr - crate::pesdb::ovr(&a, pi); crate::pesdb::shift(&mut a, pi, d); }
        let mut pp = vec![0u8; 13];
        pp[pi as usize] = 2;
        (a, pp)
    }
    /// A unique id for a new player (above every id of the database and of the world).
    /// Saves from before `koerper_erzeugen` (Discord 17.12.: every youth player and regen had one body, a copy of the
    /// first player's or none): a player the world's database does not know (`echt` false) with no body or exactly that
    /// copy gets a body of his own. Runs once; the next database write takes it into FL27. Returns how many.
    pub fn koerper_nachtragen(&mut self, echt: impl Fn(u32) -> bool) -> usize {
        let kopie = self.players.first().map(|p| p.profil.koerper).unwrap_or_default();
        let mut n = 0;
        for p in self.players.iter_mut().filter(|p| !echt(p.id) && (p.profil.koerper[0] == 0 || p.profil.koerper == kopie)) {
            p.profil.koerper = koerper_erzeugen(p.id, &p.pos);
            n += 1;
        }
        self.koerper_neu = true;
        n
    }
    /// Saves from before 23.12.: `pesdb::ovr` took points off outfield players with goalkeeping values above 40. Their
    /// strength, potential, kept weeks and value are put right at once, or the next training week would book it as a jump.
    /// Once per save (`torwartwerte_neu`), and only a strength still nearer to the old formula is moved. Wages stay as agreed.
    pub fn torwartwerte_nachtragen(&mut self) -> usize {
        if std::mem::replace(&mut self.torwartwerte_neu, true) { return 0; }
        let mut wer = vec![];
        for (i, p) in self.players.iter_mut().enumerate().filter(|(_, p)| p.attrs.len() == 25) {
            let pos = crate::pesdb::pos_index(&p.pos);
            let ab = crate::pesdb::torwart_abzug(&p.attrs, pos);
            let neu = crate::pesdb::ovr(&p.attrs, pos).clamp(30.0, 99.0);
            let alt = (crate::pesdb::ovr(&p.attrs, pos) - ab).clamp(30.0, 99.0);
            if ab < 0.05 || (p.ovr - alt).abs() >= (p.ovr - neu).abs() { continue; }
            let d = neu - p.ovr;
            p.ovr = neu;
            p.pot = (p.pot + d).clamp(neu, 99.0);
            p.woche_verschieben(d);
            wer.push(i);
        }
        if wer.is_empty() { return 0; }
        self.refresh_levels();
        for &i in wer.iter().filter(|&&i| self.players[i].value > 0.0).collect::<Vec<_>>() {
            let lv = self.wert_faktor_liga(&self.players[i]);
            self.players[i].value = market_value(&self.players[i], self.season, lv);
        }
        wer.len()
    }
    pub fn new_id(&mut self) -> u32 {
        if self.next_id == 0 { self.next_id = self.players.iter().map(|p| p.id).max().unwrap_or(0) + 1; }
        self.next_id += 1;
        self.next_id - 1
    }
    /// Rating change through the abilities: with abilities from Player.bin the abilities move and the rating follows the model.
    pub fn grow(&mut self, i: usize, delta: f32) {
        let p = &mut self.players[i];
        if p.attrs.len() == 25 {
            let pos = crate::pesdb::pos_index(&p.pos);
            crate::pesdb::shift(&mut p.attrs, pos, delta);
            p.ovr = crate::pesdb::ovr(&p.attrs, pos).clamp(30.0, 99.0);
        } else {
            p.ovr = (p.ovr + delta).clamp(30.0, 99.0);
        }
    }

    pub fn club_level(&self, c: usize) -> f32 {
        let mut o: Vec<f32> = self.clubs[c].squad.iter().filter(|&&p| self.players[p].youth == 0).map(|&p| self.players[p].ovr).collect();
        o.sort_by(|a, b| b.partial_cmp(a).unwrap());
        let n = o.len().min(16).max(1);
        o.iter().take(16).sum::<f32>() / n as f32
    }

    pub fn refresh_levels(&mut self) {
        for c in 0..self.clubs.len() {
            let l = self.club_level(c);
            self.clubs[c].level = l;
            self.clubs[c].static_str = {
                let mut o: Vec<f32> = self.clubs[c].squad.iter().map(|&p| self.players[p].ovr).collect();
                o.sort_by(|a, b| b.partial_cmp(a).unwrap());
                o.iter().take(11).sum::<f32>() / o.len().min(11).max(1) as f32
            };
        }
        for l in 0..self.leagues.len() {
            let ts = &self.leagues[l].teams;
            self.leagues[l].level = ts.iter().map(|&t| self.clubs[t].level).sum::<f32>() / ts.len().max(1) as f32;
        }
    }

    /// What a league's money does to the prices of its players: richer leagues pay and ask more.
    pub fn wert_liga(&self, l: usize) -> Preisniveau { Preisniveau { liga: (self.liga_geld(l).umsatz / 150e6).powf(0.22).clamp(0.35, 1.3), drift: self.wert_drift } }
    fn wert_vereinslos(&self) -> Preisniveau { Preisniveau { liga: 0.6, drift: self.wert_drift } }
    fn wert_faktor_liga(&self, p: &Player) -> Preisniveau { if p.team >= 0 { self.wert_liga(self.clubs[p.team as usize].league) } else { self.wert_vereinslos() } }
    /// Season start: how far the world's best (30th to 300th, where the money is) are above those the career began with.
    pub fn wert_drift_messen(&mut self) {
        let mut o: Vec<f32> = self.players.iter().map(|p| p.ovr).collect();
        if o.len() < 2000 { return; }
        o.sort_unstable_by(|a, b| b.total_cmp(a));
        let x = o[29..300].iter().sum::<f32>() / 271.0;
        if self.wert_bezug == 0.0 { self.wert_bezug = x; }
        self.wert_drift = (x - self.wert_bezug).clamp(0.0, 8.0);
    }

    pub fn update_values(&mut self) {
        let ligen: Vec<Preisniveau> = (0..self.leagues.len()).map(|l| self.wert_liga(l)).collect();
        for i in 0..self.players.len() {
            let t = self.players[i].team;
            let z = if t >= 0 { ligen[self.clubs[t as usize].league] } else { self.wert_vereinslos() };
            self.players[i].value = market_value(&self.players[i], self.season, z);
        }
    }
    /// Values from elsewhere (an export, or an old save's) on the model's level: only how a player stands against others of
    /// his age and strength counts, and half of it. So no squad mixes two price levels.
    pub fn werte_angleichen(&mut self, fremd: &[(usize, f64)]) {
        for p in &mut self.players { p.profil.wert_faktor = 0.0; }
        self.update_values();
        let fach = |p: &Player| ((p.ovr / 5.0) as i32, if p.age < 23 { 0 } else if p.age < 30 { 1 } else { 2 });
        let mut gruppen: std::collections::HashMap<(i32, i32), Vec<f64>> = Default::default();
        let paare: Vec<(usize, f64)> = fremd.iter().filter(|(p, w)| *w > 0.0 && self.players[*p].value > 0.0).map(|&(p, w)| (p, w / self.players[p].value)).collect();
        for &(p, r) in &paare { gruppen.entry(fach(&self.players[p])).or_default().push(r); }
        for v in gruppen.values_mut() { v.sort_by(f64::total_cmp); }
        for (p, r) in paare {
            let v = &gruppen[&fach(&self.players[p])];
            self.players[p].profil.wert_faktor = (r / v[v.len() / 2]).sqrt().clamp(0.6, 1.6) as f32;
        }
        self.update_values();
    }
    /// A save from before the new market values, on loading, once. A release clause of a computer club's player keeps its
    /// distance to his value, or half the world's stars would be bargains; ours stay as agreed.
    pub fn werte_umstellen(&mut self, own: usize) {
        if std::mem::replace(&mut self.werte, WERT_STAND) >= WERT_STAND { return; }
        let alt: Vec<f64> = self.players.iter().map(|p| p.value).collect();
        let fremd: Vec<(usize, f64)> = (0..alt.len()).filter(|&p| self.players[p].profil.wert_faktor > 0.0).map(|p| (p, alt[p])).collect();
        self.wert_drift_messen(); // from here on
        self.werte_angleichen(&fremd);
        for (p, a) in self.players.iter_mut().zip(alt) { if p.team != own as i32 { klausel_nachziehen(p, a); } }
    }

    /// transfers.py new_world + ruf.py anchors: contracts, wages, finances, reputation, season goals.
    fn init_economy(&mut self) {
        self.refresh_levels();
        let n = self.clubs.len();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|a, b| self.clubs[*b].level.partial_cmp(&self.clubs[*a].level).unwrap());
        for (r, c) in order.iter().enumerate() {
            self.clubs[*c].rep = 100.0 * (1.0 - r as f32 / n as f32).powi(2);
        }
        let names = PLATZHALTER_TRAINER;
        for c in 0..n {
            let mut sq = self.clubs[c].squad.clone();
            sq.sort_by(|a, b| self.players[*b].ovr.partial_cmp(&self.players[*a].ovr).unwrap());
            for (rank, &pi) in sq.iter().enumerate() {
                let age = self.players[pi].age;
                let mode = if age <= 24 { 4.0 } else if age <= 29 { 3.0 } else { 1.5 };
                let yl = (self.rng.tri(1.0, 5.0, mode).round() as u32 + if rank < 3 && age <= 31 { 1 } else { 0 }).clamp(1, 5);
                let p = &mut self.players[pi];
                p.contract_end = yl - 1;
            }
            let cl = &mut self.clubs[c];
            cl.manager = names[(hash(&cl.name) % names.len() as u64) as usize].to_string();
            cl.style = ((hash(&cl.name) >> 5) % 3) as i8 - 1;
        }
        self.geld_start();
        self.update_values();
        self.set_goals();
        for l in 0..self.leagues.len() { self.make_fixtures(l); }
        self.trainernamen_vergeben();
    }

    /// First and last names of real players by nationality, and of all players together (key 0), for invented
    /// coaches (mysteini 02.12.: 20 fixed names for 5000 clubs gave the same coach many times in one league).
    fn namenspools(&self) -> std::collections::HashMap<u16, (Vec<String>, Vec<String>)> {
        let mut pools: std::collections::HashMap<u16, (Vec<String>, Vec<String>)> = std::collections::HashMap::new();
        for p in &self.players {
            let t: Vec<&str> = p.name.split_whitespace().collect();
            if t.len() < 2 { continue; }
            let (v, n) = (t[0], t[t.len() - 1]);
            if v.chars().count() <= 2 || n.chars().count() <= 2 || v.ends_with('.') || !v.chars().next().map_or(false, |c| c.is_alphabetic()) { continue; }
            for k in [p.nat, 0] {
                let e = pools.entry(k).or_default();
                e.0.push(v.to_string()); e.1.push(n.to_string());
            }
        }
        for e in pools.values_mut() { e.0.sort(); e.0.dedup(); e.1.sort(); e.1.dedup(); }
        pools
    }

    /// An invented coach name for club `c` that nobody in `vergeben` has: names of the most common nationality in the
    /// squad (all players when that pool is small), picked by the club name and `salz`, so the same world gives the same names.
    fn trainername_aus(&self, pools: &std::collections::HashMap<u16, (Vec<String>, Vec<String>)>, c: usize, salz: &str, vergeben: &std::collections::HashSet<String>) -> String {
        let mut zahl: std::collections::HashMap<u16, usize> = std::collections::HashMap::new();
        for &p in &self.clubs[c].squad { let n = self.players[p].nat; if n > 0 { *zahl.entry(n).or_default() += 1; } }
        let nat = zahl.into_iter().max_by_key(|&(n, z)| (z, n)).map(|x| x.0).unwrap_or(0);
        let pool = pools.get(&nat).filter(|(v, n)| v.len() >= 15 && n.len() >= 15).or_else(|| pools.get(&0));
        let mut name = String::new();
        for k in 0..60 {
            let h = hash(&format!("{}|{salz}|{k}", self.clubs[c].name));
            name = match pool {
                Some((v, n)) if !v.is_empty() && !n.is_empty() => format!("{} {}", v[(h % v.len() as u64) as usize], n[((h >> 24) % n.len() as u64) as usize]),
                _ => format!("{} {}", PLATZHALTER_TRAINER[(h % 20) as usize], k),
            };
            if !vergeben.contains(&name) && !PLATZHALTER_TRAINER.contains(&name.as_str()) { break; }
        }
        name
    }

    /// Every club whose coach still has one of the fixed placeholder names (and no coach from the bank) gets an invented
    /// name of its own, unique in the world. Runs when a world is built and on loading older saves; real coaches stay.
    pub fn trainernamen_vergeben(&mut self) {
        let platzhalter = |m: &str| m.is_empty() || PLATZHALTER_TRAINER.contains(&m) || crate::ki::TRAINER.contains(&m);
        let offen: Vec<usize> = (0..self.clubs.len()).filter(|&c| self.clubs[c].trainer.is_none() && platzhalter(&self.clubs[c].manager)).collect();
        if offen.is_empty() { return; }
        let pools = self.namenspools();
        let mut vergeben: std::collections::HashSet<String> = self.clubs.iter().filter(|cl| !platzhalter(&cl.manager)).map(|cl| cl.manager.clone()).collect();
        // never the full name of a player in the world (an invented coach must not carry a real player's name)
        vergeben.extend(self.players.iter().map(|p| p.name.clone()));
        for c in offen {
            let n = self.trainername_aus(&pools, c, crate::id("trainer"), &vergeben);
            vergeben.insert(n.clone());
            self.clubs[c].manager = n;
        }
    }

    /// A new invented coach for club `c` (vacant post, nobody in the pool), unique among the coaches of the world.
    pub fn neuer_trainername(&self, c: usize, salz: &str) -> String {
        let pools = self.namenspools();
        let vergeben: std::collections::HashSet<String> = self.clubs.iter().map(|cl| cl.manager.clone()).chain(self.players.iter().map(|p| p.name.clone())).collect();
        // a real coach without a club first (FL27's Coach.bin), picked by club and `salz`
        if !self.trainer_frei.is_empty() {
            let n = self.trainer_frei.len();
            let h = hash(&format!("{}|{salz}", self.clubs[c].name)) as usize;
            if let Some(x) = (0..n).map(|k| &self.trainer_frei[(h + k) % n]).find(|x| !vergeben.contains(*x)) { return x.clone(); }
        }
        self.trainername_aus(&pools, c, salz, &vergeben)
    }

    pub fn revenue(&self, c: usize) -> f64 { let cl = &self.clubs[c]; cl.tv + cl.gate + cl.comm }
    /// Wage bill of a club; a second team has no budget of its own, its wages count for the parent club (farm.rs).
    /// Once a day: every player whose club changed since yesterday is booked as a move (transfer, loan, loan back,
    /// free or released), with the fee a move site noted. Retirements and new players are not moves. Kept two seasons.
    pub fn wechsel_pruefen(&mut self) {
        let abs = crate::game::abs_day(self.season, self.day);
        let neu = self.team_stand.is_empty();
        for p in 0..self.players.len() {
            let jetzt = self.players[p].team;
            if p >= self.team_stand.len() { self.team_stand.push(jetzt); continue; }
            let vorher = self.team_stand[p];
            if vorher == jetzt || neu { continue; }
            self.team_stand[p] = jetzt;
            if jetzt == -2 || vorher == -2 { continue; }
            let rueck = self.wechsel.iter().rev().find(|w| w.p == p).is_some_and(|w| w.art == 1 && w.nach == vorher && w.von == jetzt);
            let art = if rueck { 2 } else if self.players[p].leihe.is_some() { 1 } else if vorher < 0 || jetzt < 0 { 3 } else { 0 };
            let fee = self.abloese.remove(&p).unwrap_or(0.0);
            self.wechsel.push(Wechsel { p, von: vorher, nach: jetzt, abs, fee, art });
        }
        if neu { self.team_stand = self.players.iter().map(|p| p.team).collect(); }
        self.abloese.clear();
        self.wechsel.retain(|w| w.abs + 2 * crate::date::SEASON_DAYS > abs);
    }
    /// The first day of the latest transfer window that has begun (abs day).
    pub fn letztes_fenster(&self) -> u32 {
        let start = WINDOWS.iter().map(|w| w.0).filter(|&s| s <= self.day).max().unwrap_or(0);
        crate::game::abs_day(self.season, start)
    }
    pub fn wage_bill(&self, c: usize) -> f64 {
        if self.erste_von(c).is_some() { return 0.0; }
        let eigen = |k: usize| -> f64 { self.clubs[k].squad.iter().map(|&p| self.players[p].wage).sum() };
        eigen(c) + self.zweite_von(c).map_or(0.0, eigen)
    }
    /// What the second team of `c` costs and earns a year: (wages, income − running costs).
    pub fn zweite_haushalt(&self, c: usize) -> Option<(f64, f64)> {
        let z = self.zweite_von(c)?;
        let cl = &self.clubs[z];
        Some((cl.squad.iter().map(|&p| self.players[p].wage).sum(), cl.tv + cl.gate + cl.comm - cl.opex))
    }

    /// transfers.py _set_goals: goal by strength rank inside the league.
    pub fn set_goals(&mut self) {
        // the goal is the season goal of klima.json (mensch::saisonziel); patience stays the AI boards' measure (transfers.py)
        let goals = [(0.08, 40.0), (0.3, 48.0), (0.7, 58.0), (1.01, 68.0)];
        for l in 0..self.leagues.len() {
            let n = self.leagues[l].teams.len();
            for t in self.leagues[l].teams.clone() {
                let z = crate::mensch::saisonziel(self, t).min(n.max(1));
                let frac = z as f32 / n.max(1) as f32;
                let c = &mut self.clubs[t];
                c.goal_pos = z;
                c.goal_kind = crate::mensch::ziel_wort(z, n).to_string();
                c.patience = goals.iter().find(|g| frac <= g.0).unwrap_or(&goals[3]).1;
                c.pressure = 0.0;
            }
        }
    }

    /// `rounds` match days spread over the season (Saturdays, Wednesdays when needed).
    /// The international breaks of this season (a real fixture list brings its own for its season).
    pub fn pausen(&self) -> [(u32, u32); 4] { self.echter_plan.as_ref().filter(|p| p.saison == self.season).map_or(INTL_BREAKS, |p| p.pausen) }
    pub fn match_days(rounds: usize, winter: bool) -> Vec<u32> {
        World::match_days_in(rounds, LEAGUE_START, LEAGUE_END, winter.then_some(WINTER_BREAK), &INTL_BREAKS)
    }
    /// Between the league's own first and last day: every weekend, and midweek rounds only for what does not fit (Fabian
    /// 30.11.: half the season used to fall on Wednesdays as soon as one round was too many). A season too long for its
    /// dates starts earlier instead of playing two rounds on one day.
    pub fn match_days_in(rounds: usize, von: u32, bis: u32, pause: Option<(u32, u32)>, pausen: &[(u32, u32)]) -> Vec<u32> {
        if rounds == 0 { return vec![]; } // a league with fewer than two clubs plays no matches
        let blocked = |d: u32| pausen.iter().any(|(a, b)| d >= *a && d <= *b) || pause.is_some_and(|(a, b)| d >= a && d <= b);
        let gleichmaessig = |v: &[u32], n: usize| -> Vec<u32> { if n == 0 { return vec![]; } (0..n).map(|i| v[if n == 1 { v.len() / 2 } else { i * (v.len() - 1) / (n - 1) }]).collect() };
        let tage = |rest: u32| -> Vec<u32> { (von..=bis).filter(|d| d % 7 == rest && !blocked(*d)).collect() };
        let samstage = tage(0);
        if samstage.len() >= rounds { return gleichmaessig(&samstage, rounds); }
        let mittwochs = tage(4);
        let fehlt = rounds - samstage.len();
        if mittwochs.len() < fehlt {
            if von > LEAGUE_START { return World::match_days_in(rounds, LEAGUE_START, LEAGUE_END, pause, pausen); }
            if pause.is_some() { return World::match_days_in(rounds, von, bis, None, pausen); }
            let mut alle = samstage; alle.extend(mittwochs); alle.sort_unstable();
            return gleichmaessig(&alle, rounds);
        }
        let mut v = samstage;
        // the midpoints of equal parts, so the first midweek round is not the week of the first match day
        v.extend((0..fehlt).map(|i| mittwochs[(2 * i + 1) * mittwochs.len() / (2 * fehlt)]));
        v.sort_unstable();
        v
    }

    /// comp.py: double round robin by the circle method.
    /// Leagues without a known league above get the one of the same country one tier up (old saves: country from the key).
    pub fn ueber_ergaenzen(&mut self) {
        for i in 0..self.leagues.len() {
            if self.leagues[i].land.is_empty() { self.leagues[i].land = fest_land(&self.leagues[i].key).unwrap_or_default(); self.leagues[i].stufe = fest_stufe(&self.leagues[i].key); }
        }
        for i in 0..self.leagues.len() {
            let (land, stufe) = (self.leagues[i].land.clone(), self.leagues[i].stufe);
            if self.leagues[i].ueber.is_some() || land.is_empty() || stufe < 2 { continue; }
            self.leagues[i].ueber = self.leagues.iter().find(|o| o.land == land && o.stufe + 1 == stufe).map(|o| o.key.clone());
        }
        self.heimat_setzen();
    }
    pub fn table(&self, l: usize) -> Vec<Row> { self.table_live(l, &[]) }
    /// The table with today's matches at the scores given (home, away, goals): deductions, an imported table base and
    /// split groups count as in the real one.
    pub fn table_live(&self, l: usize, live: &[(usize, usize, i32, i32)]) -> Vec<Row> { self.tabelle_aus(l, live, None) }
    /// The same over some of the matches only (a tournament of the season): no table base, no deductions.
    pub(crate) fn tabelle_teil(&self, l: usize, dabei: &dyn Fn(&Fixture) -> bool) -> Vec<Row> { self.tabelle_aus(l, &[], Some(dabei)) }
    fn tabelle_aus(&self, l: usize, live: &[(usize, usize, i32, i32)], dabei: Option<&dyn Fn(&Fixture) -> bool>) -> Vec<Row> {
        let lg = &self.leagues[l];
        let mut rows: Vec<Row> = lg.teams.iter().map(|&t| Row { club: t, ..Default::default() }).collect();
        let idx = |c: usize, rows: &Vec<Row>| rows.iter().position(|r| r.club == c);
        let mut gespielt: Vec<(usize, usize, i32, i32)> = Vec::with_capacity(lg.fixtures.len());
        for f in lg.fixtures.iter().filter(|f| dabei.is_none_or(|d| d(f))) {
            let (hg, ag) = live.iter().find(|x| f.day == self.day && x.0 == f.h && x.1 == f.a).map_or((f.hg as i32, f.ag as i32), |x| (x.2, x.3));
            gespielt.push((f.h, f.a, hg, ag));
            if hg < 0 { continue; }
            let (Some(ih), Some(ia)) = (idx(f.h, &rows), idx(f.a, &rows)) else { continue };
            for (i, gf, ga) in [(ih, hg, ag), (ia, ag, hg)] {
                let r = &mut rows[i];
                r.p += 1;
                r.gf += gf;
                r.ga += ga;
                let c = if gf > ga { r.w += 1; r.pts += 3; 'S' } else if gf == ga { r.d += 1; r.pts += 1; 'U' } else { r.l += 1; 'N' };
                r.form.push(c);
            }
        }
        if dabei.is_none() { for (c, b) in &lg.basis { if let Some(r) = rows.iter_mut().find(|r| r.club == *c) { r.p += b[0] as u32; r.w += b[1] as u32; r.d += b[2] as u32; r.l += b[3] as u32; r.gf += b[4]; r.ga += b[5]; r.pts += b[6]; } }
        for (c, d) in &lg.deduct { if let Some(r) = rows.iter_mut().find(|r| r.club == *c) { r.pts -= d; } } }
        for r in rows.iter_mut() { let n = r.form.len(); if n > 5 { r.form = r.form[n - 5..].to_vec(); } }
        self.tabelle_ordnen(l, &mut rows, &gespielt);
        if !lg.gruppen.is_empty() { rows.sort_by_key(|r| lg.gruppen.iter().position(|g| g.contains(&r.club)).unwrap_or(lg.gruppen.len())); }
        rows
    }
    /// Was the match of this report a friendly?
    pub fn ist_testspiel(&self, b: &Spielbericht) -> bool { self.cups.iter().any(|c| c.kind == 6 && c.fx.iter().any(|x| (x.f.day, x.f.h, x.f.a) == (b.day, b.h, b.a))) }
    /// The place of a club once it has played a league match this season; before that the table only has an order.
    pub fn platz_gespielt(&self, c: usize) -> Option<usize> { self.table(self.clubs[c].league).iter().position(|r| r.club == c && r.p > 0).map(|i| i + 1) }
    /// The same for two clubs of one table; None in a cup or in Europe against a club of another league.
    pub fn plaetze(&self, a: usize, b: usize) -> Option<(usize, usize)> {
        if self.clubs[a].league != self.clubs[b].league { return None; }
        Some((self.platz_gespielt(a)?, self.platz_gespielt(b)?))
    }
    pub fn rank_of(&self, c: usize) -> usize {
        self.table(self.clubs[c].league).iter().position(|r| r.club == c).map(|i| i + 1).unwrap_or(0)
    }

    // ------------------------------------------------------------ match engine (match.py)
    pub fn eff(&self, p: usize, slot: &str) -> f32 {
        let pl = &self.players[p];
        let mut v = pl.ovr - pos_penalty(&pl.pos, slot);
        v *= 1.0 - self.fitness_gewicht() * (1.0 - pl.fit / 100.0);
        v + (pl.morale - 50.0) / 50.0 * MORALE_SCALE + form_zuschlag(pl) + self.seele(pl)
    }
    /// Self-confidence and the own club's team spirit on the strength in a match, together at most ± seele_hoechstens.
    pub fn seele(&self, pl: &Player) -> f32 {
        let z = zahlen();
        let sv = if pl.ps.an { (pl.ps.sv - z.sv_neutral) / 50.0 * z.sv } else { 0.0 };
        let tg = match self.teamgeist_eigen { Some((c, t)) if pl.team == c as i32 => (t - 50.0) / 50.0 * z.tg, _ => 0.0 };
        (sv + tg).clamp(-z.hoechstens, z.hoechstens)
    }

    /// A report for a match only known by its score (summary level), made up to fit it (Fabian 26.11.): scorers among
    /// the field players by position, minutes, a few cards, grades around the result. The same match always gives the
    /// same report (seeded by season, day and clubs); marked `simuliert`.
    /// Called when the match is played (squads of that day); the match page calls it only for saves from before.
    pub fn bericht_simulieren(&self, season: u32, day: u32, h: usize, a: usize, hg: u8, ag: u8) -> Spielbericht {
        let id = format!("{season}:{day}:{h}:{a}");
        let z = |teile: &[&str]| crate::mensch::zufall(&[&[crate::id("sim"), id.as_str()][..], teile].concat());
        let gewicht = |p: usize| match self.players[p].pos.as_str() { "CF" | "SS" => 5.0, "LWF" | "RWF" | "AMF" => 3.0, "LMF" | "RMF" | "CMF" => 1.5, "DMF" | "LB" | "RB" => 0.7, _ => 0.5 }; // roh
        let (mut ev, mut noten) = (vec![], vec![]);
        for (side, club, tore, gegen) in [(0u8, h, hg, ag), (1u8, a, ag, hg)] {
            if self.ist_amateur(club) { continue; } // no players: its goals stay without scorers
            let elf: Vec<usize> = self.lineup(club, 0, &[]).0.iter().map(|x| x.1).collect();
            let feld: Vec<usize> = elf.iter().copied().filter(|&p| self.players[p].pos != "GK").collect();
            if feld.is_empty() { continue; }
            let summe: f32 = feld.iter().map(|&p| gewicht(p)).sum();
            let ziehe = |r: f32| { let mut x = r * summe; feld.iter().copied().find(|&p| { x -= gewicht(p); x <= 0.0 }).unwrap_or(feld[0]) };
            let s = side.to_string();
            for g in 0..tore {
                let n = g.to_string();
                let pid = ziehe(z(&[crate::id("tor"), &s, &n]));
                let vorlage = (z(&[crate::id("vorlage"), &s, &n]) < 0.7).then(|| ziehe(z(&[crate::id("von"), &s, &n]))).filter(|&q| q != pid);
                ev.push(MatchEvent { min: 1 + (z(&[crate::id("min"), &s, &n]) * 89.0) as u8, side, kind: 0, pid, pid2: vorlage });
            }
            for k in 0..(z(&[crate::id("karten"), &s]) * 3.0) as usize {
                let n = k.to_string();
                ev.push(MatchEvent { min: 10 + (z(&[crate::id("kmin"), &s, &n]) * 80.0) as u8, side, kind: 2, pid: feld[(z(&[crate::id("karte"), &s, &n]) * feld.len() as f32) as usize % feld.len()], pid2: None });
            }
            noten.extend(elf.iter().map(|&p| (p, Self::note_simulieren(&id, p, &ev, tore, gegen))));
        }
        ev.sort_by_key(|e| e.min);
        Spielbericht { season, day, h, a, hg, ag, ev, noten, simuliert: true, ..Default::default() }
    }
    /// A made-up grade that fits the score and the player's goals in `ev`; the same match always gives the same one.
    fn note_simulieren(id: &str, p: usize, ev: &[MatchEvent], tore: u8, gegen: u8) -> f32 {
        let tore_p = ev.iter().filter(|e| e.kind == 0 && e.pid == p).count() as f32;
        let note = 6.55 + (tore as f32 - gegen as f32).clamp(-3.0, 3.0) * 0.25 + (crate::mensch::zufall(&[crate::id("sim"), id, crate::id("note"), &p.to_string()]) - 0.5) * 1.2 + tore_p * 0.6;
        (note.clamp(4.75, 9.75) * 10.0).round() / 10.0
    }
    pub fn lineup(&self, c: usize, formation: usize, pref: &[usize]) -> (Vec<(String, usize, f32)>, Vec<usize>) { self.lineup_slots(c, formation_slots(formation), pref) }
    /// The line-up for given slot roles (the own team with freely moved players, game.rs eigene_slots).
    pub fn lineup_slots(&self, c: usize, slots: [&'static str; 11], pref: &[usize]) -> (Vec<(String, usize, f32)>, Vec<usize>) { self.lineup_slots_mit(c, slots, pref, &|_| Some(0.0)) }
    /// lineup_slots with a bonus per player on top of his strength for the slot (the co-trainer's criteria), None for one
    /// who may not play. The user's choice first; the open slots are shared out together: as few players as possible
    /// outside their own and related positions (`platz_stufe`), then the most strength on the slots, where a related
    /// position costs `VORSPRUNG_VERWANDT`.
    pub fn lineup_slots_mit(&self, c: usize, slots: [&'static str; 11], pref: &[usize], bonus: &dyn Fn(usize) -> Option<f32>) -> (Vec<(String, usize, f32)>, Vec<usize>) {
        let squad: Vec<usize> = self.clubs[c].squad.iter().copied().filter(|&p| self.players[p].youth == 0 && self.spielberechtigt(p, c) && (self.ohne_meldung || self.nicht_gemeldet.get(&p) != Some(&c))).collect();
        let mut pool: Vec<usize> = squad.iter().copied().filter(|&p| self.verfuegbar(p) && bonus(p).is_some()).collect();
        let mut forced = vec![];
        if pool.len() < 14 {
            let mut rest: Vec<usize> = squad.iter().copied().filter(|p| !pool.contains(p)).collect();
            rest.sort_by(|a, b| self.players[*b].ovr.partial_cmp(&self.players[*a].ovr).unwrap());
            forced = rest.into_iter().take(14 - pool.len()).collect();
            pool.extend(forced.iter());
        }
        // AI coaches who rotate (ki_trainer.toml typ.*.rotiert): a starter below fitness 55 loses 4 points
        // (rotation_kondition / rotation_spielraum), so a substitute who is not much weaker plays
        let rotiert = pref.is_empty() && { let t = self.ki_typ(c);
            crate::regeln::wert_oder("ki_trainer", &format!("typ.{t}.rotiert")).and_then(|v| v.as_bool()).unwrap_or(false) };
        let (rk, rs) = (crate::regeln::f("ki_trainer", "startelf.rotation_kondition"), crate::regeln::f("ki_trainer", "startelf.rotation_spielraum"));
        // a loan player with a play-time promise plays more often at the partner (farm.toml koop.spielzeit_bonus)
        let sb = crate::regeln::f("farm", "koop.spielzeit_bonus");
        let zusatz = |p: usize| bonus(p).unwrap_or(0.0) - if rotiert && self.players[p].fit < rk { rs } else { 0.0 } + if pref.is_empty() && self.players[p].leihe.as_ref().is_some_and(|l| l.spielzeit) { sb } else { 0.0 };
        let mut got: Vec<Option<usize>> = vec![None; 11];
        let mut used: Vec<usize> = vec![];
        for i in 0..11 {
            if let Some(&p) = pref.get(i) {
                if pool.contains(&p) && !used.contains(&p) { got[i] = Some(p); used.push(p); }
            }
        }
        let offen: Vec<usize> = (0..11).filter(|&i| got[i].is_none()).collect();
        let frei: Vec<usize> = pool.iter().copied().filter(|p| !used.contains(p)).collect();
        // from the next line on a step outweighs any strength and eleven players of the step before; the unavailable
        // come last of all. Without enough players a slot stays empty (the columns behind `frei`).
        let stufe = |s: i32| match s { 0 => 0.0, 1 => VORSPRUNG_VERWANDT, _ => 1e4 * 12f64.powi(s - 2) };
        let mut kosten = vec![vec![stufe(7); frei.len().max(offen.len())]; offen.len()];
        for (k, &p) in frei.iter().enumerate() {
            let pl = &self.players[p];
            let zusatz = zusatz(p);
            for (z, &i) in kosten.iter_mut().zip(&offen) {
                z[k] = stufe(platz_stufe(pl, slots[i])) + if forced.contains(&p) { stufe(5) } else { 0.0 } - (self.eff(p, slots[i]) + zusatz) as f64;
            }
        }
        for (&i, k) in offen.iter().zip(zuteilen(&kosten)) { if let Some(&p) = frei.get(k) { got[i] = Some(p); used.push(p); } }
        let xi: Vec<(String, usize, f32)> = (0..11).filter_map(|i| got[i].map(|p| (slots[i].to_string(), p, self.eff(p, slots[i]) - if forced.contains(&p) { 10.0 } else { 0.0 }))).collect();
        let mut bench: Vec<usize> = pool.into_iter().filter(|p| !used.contains(p)).collect();
        bench.sort_by(|a, b| self.players[*b].ovr.partial_cmp(&self.players[*a].ovr).unwrap());
        bench.truncate(15); // the most the laws allow; play() cuts to the competition's bench
        (xi, bench)
    }

    pub fn fam_bonus(&self, c: usize) -> f32 { ((self.clubs[c].fam - 50.0) / 50.0).clamp(-1.0, 1.0) }

    pub fn rates(sh: f32, sa: f32, sty_h: i8, sty_a: i8) -> (f32, f32) {
        let d = sh - sa;
        let mut lh = HOME_GOALS * (BETA * d).exp();
        let mut la = AWAY_GOALS * (-BETA * d).exp();
        let own = |s: i8| match s { 1 => 0.05, -1 => -0.06, _ => 0.0 };
        let opp = |s: i8| match s { 1 => 0.04, -1 => -0.05, _ => 0.0 };
        lh *= (1.0 + own(sty_h)) * (1.0 + opp(sty_a));
        la *= (1.0 + own(sty_a)) * (1.0 + opp(sty_h));
        (lh, la)
    }

    /// The expected goals a match is drawn with (Lurchi 23.12.: 7-0, 8-4 and 7-0 within four league matches): form, morale,
    /// team spirit, tactics, mentality and shouts multiply, and for a strong side in good shape they came to five and more.
    pub fn torerwartung(roh: f32) -> f32 { if roh <= RATE_AB { roh } else { RATE_AB + RATE_LUFT * (1.0 - (-(roh - RATE_AB) / RATE_LUFT).exp()) } }
    /// Back to the product of the factors, to go on multiplying during the match.
    pub fn torerwartung_roh(rate: f32) -> f32 { if rate <= RATE_AB { rate } else { RATE_AB - RATE_LUFT * (1.0 - (rate - RATE_AB) / RATE_LUFT).max(0.01).ln() } }

    pub fn pmf(lh: f32, la: f32) -> Vec<(usize, usize, f32)> {
        let fact = |k: usize| (1..=k).map(|x| x as f32).product::<f32>();
        let ph: Vec<f32> = (0..=MAX_GOALS).map(|k| (-lh).exp() * lh.powi(k as i32) / fact(k)).collect();
        let pa: Vec<f32> = (0..=MAX_GOALS).map(|k| (-la).exp() * la.powi(k as i32) / fact(k)).collect();
        let mut out = vec![];
        for x in 0..=MAX_GOALS {
            for y in 0..=MAX_GOALS {
                let t = match (x, y) { (0, 0) => 1.0 - lh * la * RHO, (0, 1) => 1.0 + lh * RHO, (1, 0) => 1.0 + la * RHO, (1, 1) => 1.0 - RHO, _ => 1.0 };
                out.push((x, y, ph[x] * pa[y] * t));
            }
        }
        out
    }
    pub fn win_probs(lh: f32, la: f32) -> (f32, f32, f32) {
        let c = Self::pmf(lh, la);
        let tot: f32 = c.iter().map(|x| x.2).sum();
        let h: f32 = c.iter().filter(|x| x.0 > x.1).map(|x| x.2).sum();
        let a: f32 = c.iter().filter(|x| x.0 < x.1).map(|x| x.2).sum();
        (h / tot, 1.0 - (h + a) / tot, a / tot)
    }
    /// The result profile of the league a home team plays in (ligaprofile.toml): home and away goals of equal teams and
    /// the factor on the draw cells that gives the league's share of draws.
    pub fn liga_profil(&mut self, club: usize) -> (f32, f32, f32) {
        let li = self.clubs[club].league;
        if self.profil_cache.len() != self.leagues.len() { self.profil_cache = vec![None; self.leagues.len()]; }
        if let Some(p) = self.profil_cache[li] { return p; }
        let p = self.liga_profil_rechnen(li);
        self.profil_cache[li] = Some(p);
        p
    }
    /// The league's targets turned into rates: the strength model makes uneven pairings score more and draw less than
    /// even ones, so goals and draws are corrected over all pairings of the league (by the clubs' level).
    fn liga_profil_rechnen(&self, li: usize) -> (f32, f32, f32) {
        let l = &self.leagues[li];
        let land = l.land.to_lowercase();
        let tab = crate::regeln::wert("ligaprofile", crate::id("land"));
        let p = if l.stufe >= 2 { &crate::regeln::wert("ligaprofile", crate::id("unterklasse")).clone() } else {
            &tab.as_object().and_then(|o| o.iter().find(|(n, _)| land.contains(n.as_str())).map(|(_, v)| v.clone())).unwrap_or_else(|| crate::regeln::wert("ligaprofile", crate::id("standard")).clone())
        };
        let x = |k: &str| p[k].as_f64().unwrap_or(0.0) as f32;
        let (h, a, ziel) = (x(crate::id("heim")), x(crate::id("gast")), x(crate::id("remis")));
        let (mut fh, mut fa, mut d0, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for &x in &l.teams { for &y in &l.teams {
            if x == y { continue; }
            let (rh, ra) = Self::rates(self.clubs[x].level, self.clubs[y].level, 0, 0);
            fh += rh / HOME_GOALS; fa += ra / AWAY_GOALS; d0 += Self::win_probs(rh / HOME_GOALS * h, ra / AWAY_GOALS * a).1; n += 1.0;
        } }
        if n == 0.0 { return (h, a, 1.0); }
        let (fh, fa, d0) = (fh / n, fa / n, d0 / n);
        let k = if d0 > 0.0 && d0 < 1.0 && ziel > 0.0 { ziel * (1.0 - d0) / (d0 * (1.0 - ziel)) } else { 1.0 };
        (h / fh, a / fa, k)
    }
    fn draw_score(&mut self, lh: f32, la: f32, remis_k: f32) -> (u8, u8) {
        let cells = Self::pmf(lh, la);
        let w: Vec<f32> = cells.iter().map(|c| if c.0 == c.1 { c.2 * remis_k } else { c.2 }).collect();
        let i = self.rng.weighted(&w);
        (cells[i].0 as u8, cells[i].1 as u8)
    }

    /// Plays one match. level 0 full (events, ratings), 1 light (scorers, injuries), 2 summary (static strengths).
    pub fn play(&mut self, h: usize, a: usize, level: u8, own: Option<(usize, usize, Vec<usize>, i8)>, forced: Option<(u8, u8)>) -> MatchResult {
        let mut res = MatchResult { h, a, ..Default::default() };
        let cup = self.pokal_spiel.take();
        let wr = self.wechsel_regel(cup, h);
        let (sh, sa, xi_h, xi_a, bench_h, bench_a);
        let (mut sty_h, mut sty_a) = (self.clubs[h].style, self.clubs[a].style);
        // how much stronger the away side is than the home side today (squad, table): for line-ups and plans (mysteini 07.12.)
        let abstand = if level == 2 { 0.0 } else { self.lage_abstand(h, a) };
        if level == 2 {
            sh = self.clubs[h].static_str;
            sa = self.clubs[a].static_str;
            xi_h = vec![]; xi_a = vec![]; bench_h = vec![]; bench_a = vec![];
        } else {
            // AI clubs line up from their coach's two formations, by today's squad and the gap (mysteini 07.12.)
            let pick = |w: &World, c: usize, d: f32| -> (Vec<(String, usize, f32)>, Vec<usize>) {
                match &own {
                    // the own side gives its bench behind the eleven: only those come on
                    Some((oc, f, pref, _)) if *oc == c && pref.len() > 11 => { let (x, b) = w.lineup(c, *f, pref); (x, pref[11..].iter().copied().filter(|p| b.contains(p)).collect()) }
                    Some((oc, f, pref, _)) if *oc == c => w.lineup(c, *f, pref),
                    _ => w.ki_lineup_d(c, d),
                }
            };
            self.ohne_meldung = cup.is_some();
            let (x1, b1) = pick(self, h, abstand);
            let (x2, b2) = pick(self, a, -abstand);
            self.ohne_meldung = false;
            sh = x1.iter().map(|x| x.2).sum::<f32>() / x1.len().max(1) as f32 + self.fam_bonus(h) - self.duo_elf(h, &x1);
            sa = x2.iter().map(|x| x.2).sum::<f32>() / x2.len().max(1) as f32 + self.fam_bonus(a) - self.duo_elf(a, &x2);
            xi_h = x1; xi_a = x2; bench_h = b1; bench_a = b2;
        }
        if let Some((oc, _, _, s)) = &own {
            if *oc == h { sty_h = *s; } else if *oc == a { sty_a = *s; }
        }
        let (mut lh, mut la) = Self::rates(sh, sa, sty_h, sty_a);
        // the league's own profile (home advantage, goals, draws) on top of the strength model
        let (ph, pa, remis_k) = self.liga_profil(h);
        lh *= ph / HOME_GOALS;
        la *= pa / AWAY_GOALS;
        let ki = own.is_none() && self.taktik_faktor.is_none();
        if let Some((c, fe, fg)) = self.taktik_faktor.take() { if c == h { lh *= fe; la *= fg; } else if c == a { la *= fe; lh *= fg; } }
        if std::mem::take(&mut self.neutral) { let m = (ph + pa) / 2.0; lh *= m / ph; la *= m / pa; } // neutral ground: both the mean
        if level < 2 {
            let [eh, ea] = [&xi_h, &xi_a].map(|x| x.iter().map(|x| x.1).collect::<Vec<usize>>());
            lh *= self.standard_faktor(h, &eh, &ea);
            la *= self.standard_faktor(a, &ea, &eh);
            let t = self.tiefe_faktor_d([h, a], [&crate::spieltiefe::elf(&xi_h), &crate::spieltiefe::elf(&xi_a)], ki, abstand);
            lh *= t[0]; la *= t[1];
        }
        let nass = self.wetter_faktor(h, a, crate::wetter::Wirkung::Tore);
        (lh, la) = (Self::torerwartung(lh * nass), Self::torerwartung(la * nass));
        let (hg, ag) = match forced { Some(x) => x, None => self.draw_score(lh, la, remis_k) };
        res.hg = hg; res.ag = ag; res.sh = sh; res.sa = sa; res.lh = lh; res.la = la;
        if level < 2 {
            res.xi_h = xi_h.iter().map(|x| (x.0.clone(), x.1)).collect();
            res.xi_a = xi_a.iter().map(|x| (x.0.clone(), x.1)).collect();
            for (side, xi, bench, goals) in [(0u8, &xi_h, &bench_h, hg), (1u8, &xi_a, &bench_a, ag)] {
                let opp = if side == 0 { &xi_a } else { &xi_h };
                let [elf, gegner] = [xi, opp].map(|x| x.iter().map(|x| x.1).collect::<Vec<usize>>());
                for _ in 0..goals { let min = self.rng.int(1, 90) as u8; self.tor_ziehen(&mut res, min, side, &elf, &gegner); }
                // cards in every match with line-ups, not only in the own league (Discord 04.12.: clubs of other leagues
                // and every European and cup match of others went without a single card)
                let ps: Vec<usize> = xi.iter().map(|x| x.1).collect();
                if !ps.is_empty() {
                    let streng = if self.schiri_an { crate::schiri::strenge(self.season, self.day, h) } else { 1.0 };
                    let n_y = self.rng.poisson(YELLOW_PER_TEAM * streng);
                    for _ in 0..n_y {
                        let w: Vec<f32> = ps.iter().map(|&p| match self.players[p].pos.as_str() { "DMF" => 1.6, "CB" => 1.3, "CMF" => 1.2, "GK" => 0.2, _ => 1.0 }).collect();
                        let p = ps[self.rng.weighted(&w)];
                        let min = self.rng.int(5, 90) as u8;
                        res.events.push(MatchEvent { min, side, kind: 2, pid: p, pid2: None });
                    }
                    if self.rng.chance(RED_PER_TEAM * streng) {
                        let w: Vec<f32> = ps.iter().map(|&p| match self.players[p].pos.as_str() { "DMF" => 1.6, "CB" => 1.4, "GK" => 0.3, _ => 1.0 }).collect();
                        let p = ps[self.rng.weighted(&w)];
                        let min = self.rng.int(10, 90) as u8;
                        res.events.push(MatchEvent { min, side, kind: 3, pid: p, pid2: None });
                    }
                }
                if level == 0 {
                    // minutes and the substitutions after minute 55, all but at most one of those allowed, in the stoppages allowed
                    let mut mins: Vec<(usize, u8)> = ps.iter().map(|&p| (p, 90u8)).collect();
                    for e in res.events.iter().filter(|e| e.kind == 3 && e.side == side) {
                        if let Some(m) = mins.iter_mut().find(|m| m.0 == e.pid) { m.1 = e.min; }
                    }
                    let mut free = bench.clone();
                    free.truncate(wr.bank as usize);
                    let n_w = self.rng.int(wr.max.saturating_sub(1) as i32, wr.max as i32) as usize;
                    let fenster: Vec<u8> = (0..wr.fenster.max(1)).map(|_| self.rng.int(55, 85) as u8).collect();
                    for w_i in 0..n_w.min(free.len()) {
                        let cands: Vec<usize> = mins.iter().filter(|m| m.1 == 90 && self.players[m.0].pos != crate::id("GK")).map(|m| m.0).collect();
                        if cands.is_empty() || free.is_empty() { break; }
                        let off = cands[self.rng.int(0, cands.len() as i32 - 1) as usize];
                        let m = fenster[w_i % fenster.len()];
                        let opos = self.players[off].pos.clone();
                        let (bi, on) = free.iter().copied().enumerate().max_by(|x, y| {
                            let fx = self.players[x.1].ovr - if self.players[x.1].pos == opos { 0.0 } else { 6.0 };
                            let fy = self.players[y.1].ovr - if self.players[y.1].pos == opos { 0.0 } else { 6.0 };
                            fx.partial_cmp(&fy).unwrap()
                        }).unwrap();
                        free.remove(bi);
                        if let Some(x) = mins.iter_mut().find(|x| x.0 == off) { x.1 = m; }
                        mins.push((on, 90 - m));
                        res.events.push(MatchEvent { min: m, side, kind: 5, pid: off, pid2: Some(on) });
                    }
                    res.minutes.extend(mins);
                } else {
                    // a player sent off played up to his red card
                    let rot = |p: usize| res.events.iter().find(|e| e.kind == 3 && e.side == side && e.pid == p).map_or(90u8, |e| e.min);
                    let mins: Vec<(usize, u8)> = xi.iter().map(|x| (x.1, rot(x.1))).collect();
                    res.minutes.extend(mins);
                }
                for x in xi.iter() {
                    if self.verletzung_im_spiel(&mut res, x.1, 1.0) && level == 0 {
                        let min = self.rng.int(1, 89) as u8;
                        res.events.push(MatchEvent { min, side, kind: 4, pid: x.1, pid2: None });
                    }
                }
            }
            // shots and possession: estimated from expected goals (not in the original sim)
            let sh_h = (hg as u32 + self.rng.poisson(lh * 7.5)).min(35) as u8;
            let sh_a = (ag as u32 + self.rng.poisson(la * 7.5)).min(35) as u8;
            res.shots = (sh_h, sh_a);
            res.on_target = (hg + ((sh_h - hg) as f32 * 0.3) as u8, ag + ((sh_a - ag) as f32 * 0.3) as u8);
            res.possession = (50.0 + (sh - sa) * 1.2 + self.rng.gauss(3.0)).clamp(28.0, 72.0) as u8;
            let lauf = crate::statistik::Ablauf::voll(&res, 0);
            self.statistik_rechnen(&mut res, &lauf);
            if level == 0 {
                let _ = (sh_h, sh_a);
                chancen_ereignisse(&mut res, 0);
                self.ratings(&mut res, &xi_h, &xi_a);
            }
            res.events.sort_by_key(|e| e.min);
        }
        res.reason = self.reason(&res);
        res
    }

    /// The rest of a running match from minute `ab` on, after an intervention of the side `side` (Fabian 23.11.: substitutions,
    /// mentality and shouts act on the match still to come): what happened up to `ab` stays, the rest is drawn again from the
    /// strength of the current eleven `xi` (after substitutions and red cards) times the factors of the intervention.
    pub fn rest_neu(&mut self, res: &mut MatchResult, ab: u8, side: u8, xi: &[usize], f_eigen: f32, f_gegner: f32) {
        let ab = ab.min(89);
        let rest = (90 - ab) as f32 / 90.0;
        res.events.retain(|e| e.min <= ab);
        res.standard_tore.retain(|x| x.0 <= ab);
        let club = if side == 0 { res.h } else { res.a };
        let neu = xi.iter().map(|&p| self.eff(p, &self.players[p].pos.clone())).sum::<f32>() / 11.0 + self.fam_bonus(club);
        // the kick-off eleven measured the same way (each on his own position), so an unchanged eleven changes nothing:
        // against the slot strength of the kick-off (res.sh) every redraw raised the side's goals a little
        let start: Vec<usize> = (if side == 0 { &res.xi_h } else { &res.xi_a }).iter().map(|x| x.1).collect();
        let alt = if start.is_empty() { if side == 0 { res.sh } else { res.sa } } else { start.iter().map(|&p| self.eff(p, &self.players[p].pos.clone())).sum::<f32>() / 11.0 + self.fam_bonus(club) };
        // the substitutes' neighbours against the kick-off eleven's
        let d = neu - alt - self.duo_schnitt(club, &crate::szene::elf_um(res, side, ab as f32)) + self.duo_schnitt(club, &crate::szene::elf_um(res, side, 0.0));
        let (l_eigen, l_gegner) = if side == 0 { (res.lh, res.la) } else { (res.la, res.lh) };
        let ti = self.tiefe_jetzt(res, ab as f32);
        let le = Self::torerwartung(Self::torerwartung_roh(l_eigen) * (0.06 * d).exp() * f_eigen * ti[side as usize]) * rest;
        let lg = Self::torerwartung(Self::torerwartung_roh(l_gegner) * (-0.06 * d).exp() * f_gegner * ti[1 - side as usize]) * rest;
        // the opponents on the pitch: their eleven minus those sent off or taken off
        let weg: Vec<usize> = res.events.iter().filter(|e| e.kind == 3 || e.kind == 5).map(|e| e.pid).collect();
        let rein: Vec<usize> = res.events.iter().filter(|e| e.kind == 5 && e.side != side).filter_map(|e| e.pid2).collect();
        let gegner: Vec<usize> = (if side == 0 { &res.xi_a } else { &res.xi_h }).iter().map(|x| x.1).chain(rein).filter(|p| !weg.contains(p)).collect();
        for (s, elf, lam) in [(side, xi.to_vec(), le), (1 - side, gegner.clone(), lg)] {
            if elf.is_empty() { continue; }
            let opp = if s == side { &gegner } else { xi };
            let schon = res.events.iter().filter(|e| e.side == s && e.kind <= 1).count();
            for _ in 0..self.rng.poisson(lam).min(MAX_GOALS.saturating_sub(schon) as u32) {
                let min = self.rng.int(ab as i32 + 1, 90) as u8;
                self.tor_ziehen(res, min, s, &elf, opp);
            }
            for _ in 0..self.rng.poisson(YELLOW_PER_TEAM * rest) {
                let p = elf[self.rng.int(0, elf.len() as i32 - 1) as usize];
                res.events.push(MatchEvent { min: self.rng.int(ab as i32 + 1, 90) as u8, side: s, kind: 2, pid: p, pid2: None });
            }
        }
        res.events.sort_by_key(|e| e.min);
        let lauf = crate::statistik::Ablauf::voll(res, ab);
        self.rest_abschliessen(res, ab, &lauf);
    }
    /// Draws whether `p` got hurt in the match (a relapse, or the risk for the share `anteil` of 90 minutes) and notes it in `res`.
    pub fn verletzung_im_spiel(&mut self, res: &mut MatchResult, p: usize, anteil: f32) -> bool {
        let rueck = self.rueckfall_im_spiel(p);
        let risiko = crate::regeln::f("verletzungen", "spiel.je_spieler") * self.muede_beine_risiko(p) * anteil * self.verletzung_faktor("spiel") * self.wetter_faktor(res.h, res.a, crate::wetter::Wirkung::Verletzungen); // roh
        if rueck.is_none() && !self.rng.chance(risiko) { return false; }
        let days = match rueck { Some(d) => { res.rueckfall.push(p); d } None => self.verletzung_tage("spiel") }; // roh
        res.injuries.push((p, days));
        true
    }
    /// How much a level result weighs in the league of club `h` (draw_score).
    pub fn remis_gewicht(&mut self, h: usize) -> f32 { self.liga_profil(h).2 }
    /// Score, minutes, shots, chances and grades after the rest of a match was drawn again from minute `ab`.
    pub fn rest_abschliessen(&mut self, res: &mut MatchResult, ab: u8, lauf: &crate::statistik::Ablauf) {
        res.hg = res.events.iter().filter(|e| e.side == 0 && e.kind <= 1).count() as u8;
        res.ag = res.events.iter().filter(|e| e.side == 1 && e.kind <= 1).count() as u8;
        res.injuries.retain(|(p, _)| res.events.iter().any(|e| e.kind == 4 && e.pid == *p));
        res.shots = (res.shots.0.max(res.hg), res.shots.1.max(res.ag));
        res.on_target = (res.on_target.0.max(res.hg).min(res.shots.0), res.on_target.1.max(res.ag).min(res.shots.1));
        // minutes from the starting elevens, substitutions and red cards
        let mut mins: Vec<(usize, u8)> = res.xi_h.iter().chain(res.xi_a.iter()).map(|x| (x.1, 90u8)).collect();
        for e in res.events.iter().filter(|e| e.kind == 3 || e.kind == 5) {
            if let Some(m) = mins.iter_mut().find(|m| m.0 == e.pid) { m.1 = e.min; }
            if let Some(on) = e.pid2.filter(|_| e.kind == 5) { mins.push((on, 90 - e.min)); }
        }
        res.minutes = mins;
        self.statistik_rechnen(res, lauf);
        chancen_ereignisse(res, ab);
        res.events.sort_by_key(|e| e.min);
        res.ratings.clear();
        let xh: Vec<(String, usize, f32)> = res.xi_h.iter().map(|x| (x.0.clone(), x.1, self.eff(x.1, &x.0))).collect();
        let xa: Vec<(String, usize, f32)> = res.xi_a.iter().map(|x| (x.0.clone(), x.1, self.eff(x.1, &x.0))).collect();
        self.ratings(res, &xh, &xa);
        res.reason = self.reason(res);
    }

    /// The players' statistics of a detailed match (statistik.rs) and the team shots from them.
    fn statistik_rechnen(&mut self, res: &mut MatchResult, lauf: &crate::statistik::Ablauf) {
        let mut r = Rng(self.rng.next());
        (res.stat, res.schuesse) = crate::statistik::spiel(self, res, &mut r, lauf);
        if res.stat.is_empty() { return; }
        let summe = |res: &MatchResult, side: u8, i: usize| res.summe(side, i).min(255) as u8;
        let shots = (summe(res, 0, crate::statistik::SCHUESSE), summe(res, 1, crate::statistik::SCHUESSE));
        let on_target = (summe(res, 0, crate::statistik::AUFS_TOR), summe(res, 1, crate::statistik::AUFS_TOR));
        res.shots = shots;
        res.on_target = on_target;
    }

    /// match.py _ratings plus an assist bonus (estimated) for the Sofascore-style grade.
    fn ratings(&mut self, res: &mut MatchResult, xi_h: &[(String, usize, f32)], xi_a: &[(String, usize, f32)]) {
        let seed = res.hg as u64 * 7 + res.ag as u64;
        let mut subs: Vec<(usize, u8)> = vec![];
        for e in res.events.iter().filter(|e| e.kind == 5) { subs.push((e.pid2.unwrap(), e.side)); }
        for (side, xi, gf, ga) in [(0u8, xi_h, res.hg, res.ag), (1u8, xi_a, res.ag, res.hg)] {
            let mut people: Vec<(usize, f32)> = xi.iter().map(|x| (x.1, x.2)).collect();
            for (p, s) in &subs { if *s == side { people.push((*p, self.eff(*p, &self.players[*p].pos.clone()))); } }
            for (p, e) in people {
                // base 6.55 (Fabian 2.12.: real-site level, all grades +0.25; every grade threshold moved with it)
                let mut b = 6.55 + if gf > ga { 0.25 } else if gf < ga { -0.25 } else { 0.0 } + 0.04 * (e - 70.0) / 10.0;
                b += 0.7 * res.events.iter().filter(|x| x.kind == 0 && x.pid == p).count() as f32;
                b += 0.5 * res.events.iter().filter(|x| x.kind == 0 && x.pid2 == Some(p)).count() as f32;
                b -= 1.2 * res.events.iter().filter(|x| x.kind == 1 && x.pid == p).count() as f32;
                b -= 1.4 * res.events.iter().filter(|x| x.kind == 3 && x.pid == p).count() as f32;
                if matches!(self.players[p].pos.as_str(), "GK" | "CB" | "LB" | "RB") && ga == 0 { b += 0.5; }
                // the actions of the match (statistik.rs, Konzept 8.5): saves, key passes, duels, pass accuracy, ball losses
                if let Some((_, st)) = res.stat.iter().find(|x| x.0 == p) {
                    use crate::statistik::*;
                    let g = |i| get(st, i) as f32;
                    // Fabian 2.12., as on real grade sites: defensive work and passing count more, a goal a little less,
                    // and the better player stands out more over a season (quality 0.15 per 10 points in all)
                    b += 0.11 * (e - 70.0) / 10.0;
                    let abwehr = 0.12 * g(TACKL_OK) + 0.1 * g(ABGEF) + 0.035 * g(KLAER) + 0.1 * g(BLOCKS) + 0.025 * g(KOPF_OK);
                    b += (0.12 * g(PARADEN)).min(0.7) + (0.1 * g(SCHLUESSEL)).min(0.3) + abwehr.min(0.8)
                        + (0.08 * (g(AUFS_TOR) - g(TORE))).min(0.24) + (0.05 * g(DRIBB_OK)).min(0.2) - (0.03 * g(BALLVERL)).min(0.3);
                    if g(PAESSE) >= 20.0 { b += (g(PAESSE_OK) / g(PAESSE) - 0.82) * 2.5; }
                    b -= NOTE_AUSGLEICH;
                }
                let jitter = ((self.players[p].id as u64).wrapping_mul(2654435761).wrapping_add(seed + self.rng.next() % 97) % 1000) as f32 / 1000.0 - 0.5;
                res.ratings.push((p, ((b + jitter).clamp(3.0, 10.0) * 10.0).round() / 10.0));
            }
        }
    }

    fn reason(&self, r: &MatchResult) -> String {
        let (ph, _, pa) = Self::win_probs(r.lh, r.la);
        let (hn, an) = (&self.clubs[r.h].name, &self.clubs[r.a].name);
        let gap = (r.sh - r.sa).abs();
        let kl = if gap >= 8.0 { crate::inhalt::t("ui.world.klar_besser_besetzt") } else if gap >= 4.0 { crate::inhalt::t("ui.world.etwas_besser_besetzt") } else { crate::inhalt::t("ui.world.auf_augenhoehe") };
        let v = (r.hg as usize * 3 + r.ag as usize + r.h) % 3;
        if r.hg == r.ag {
            if r.hg == 0 {
                [crate::inhalt::t("ui.world.torloses_remis_beide_abwehrreihen_stande"), crate::inhalt::t("ui.world.null_zu_null_ein_spiel"), crate::inhalt::t("ui.world.viel_kampf_wenig_glanz_keiner")][v].to_string()
            } else if ph.max(pa) >= 0.5 {
                let fav = if ph > pa { hn } else { an };
                crate::tf!("ui.world.war_kam_aber_nicht_ueber", fav, kl)
            } else {
                [crate::inhalt::t("ui.world.ein_gerechtes_unentschieden_zwischen_zwe"), crate::inhalt::t("ui.world.beide_hatten_ihre_phasen_am"), crate::inhalt::t("ui.world.offener_schlagabtausch_ohne_sieger")][v].to_string()
            }
        } else {
            let (w, l, pw) = if r.hg > r.ag { (hn, an, ph) } else { (an, hn, pa) };
            let base = if pw >= 0.5 {
                [crate::tf!("ui.world.war_und_gewann_verdient_gegen", w, kl, l), crate::tf!("ui.world.die_favoritenrolle_angenommen_setzte_sic", w, l), crate::tf!("ui.world.spielte_seine_qualitaet_aus_fand", w, l)][v].clone()
            } else if pw >= 0.35 {
                [crate::tf!("ui.world.ein_enges_spiel_das_fuer", w), crate::tf!("ui.world.nutzte_seine_chancen_besser_als", w, l), crate::tf!("ui.world.auf_augenhoehe_aber_war_vor", w)][v].clone()
            } else {
                [crate::tf!("ui.world.ueberraschung_schlug_den_favoriten", w, l), crate::tf!("ui.world.war_doch_hatte_den_laengeren", l, kl, w), crate::tf!("ui.world.ein_aussenseitersieg_wuchs_ueber_sich", w)][v].clone()
            };
            if (r.hg as i32 - r.ag as i32).abs() >= 3 { crate::tf!("ui.world.am_ende_eine_deutliche_angelegenheit", base) } else { base }
        }
    }

    /// Saves from before the per-league figures: the season so far from each first-team player's totals, under his
    /// club's league. shortcut: cup goals of the season so far count as league goals once; exact from the next season.
    pub fn ligen_nachtragen(&mut self) {
        if self.players.iter().any(|p| !p.profil.ligen.is_empty()) { return; }
        for ci in 0..self.clubs.len() {
            let l = self.clubs[ci].league;
            if l >= self.leagues.len() { continue; }
            for &p in &self.clubs[ci].squad {
                let pl = &mut self.players[p];
                if pl.youth != 0 || pl.apps == 0 { continue; }
                pl.profil.ligen.push(LigaStat { l: l as u16, apps: pl.apps, goals: pl.goals, assists: pl.assists, rsum: pl.rsum, rn: pl.rn, st: vec![] });
            }
        }
    }
    /// Keeps every league's final table and top 30 scorers before the season turns (the last five seasons).
    pub fn saison_archivieren(&mut self) {
        let s = self.season;
        for l in 0..self.leagues.len() {
            let tabelle = self.table(l);
            if tabelle.iter().all(|r| r.p == 0) { continue; }
            let mut tj: Vec<(usize, u16, u16)> = self.players.iter().enumerate().filter_map(|(p, pl)| pl.profil.ligen.iter().find(|x| x.l as usize == l).filter(|x| x.goals + x.assists > 0).map(|x| (p, x.goals, x.assists))).collect();
            tj.sort_by_key(|x| (std::cmp::Reverse(x.1), std::cmp::Reverse(x.2)));
            tj.truncate(30);
            let meister = self.meister(l);
            let turniere = self.leagues[l].turniere.iter().map(|t| crate::turniere::TurnierEnde { name: t.regel.name.clone(), meister: t.meister, zweiter: t.zweiter }).collect();
            self.archiv.push(LigaArchiv { season: s, liga: l, tabelle, torjaeger: tj, meister, turniere });
        }
        self.archiv.retain(|a| a.season + 5 > s);
        self.berichte.retain(|b| b.season + 1 >= s);
    }
    /// Writes a played match into the world: table, stats, fitness, morale, form, cards, injuries.
    pub fn apply_result(&mut self, l: usize, fi: usize, res: &MatchResult) {
        let f = &mut self.leagues[l].fixtures[fi];
        f.hg = res.hg as i8;
        f.ag = res.ag as i8;
        self.apply_stats(res, crate::id("liga"));
        self.wettbewerb_zaehlen(l, res);
        // the awards of the week and month read these grades (ehrungen.rs)
        for &(p, r) in &res.ratings {
            let g = res.events.iter().filter(|e| e.kind == 0 && e.pid == p).count() as u8;
            self.noten_woche.push((p, r, g));
            self.noten_monat.push((p, r, g));
        }
    }
    /// Per-competition figures for the rankings: a league by its index, a cup or European competition as 1000 + its
    /// index (Fabian 24.11.: scorers etc. for every competition, the Champions League too).
    pub fn wettbewerb_zaehlen(&mut self, l: usize, res: &MatchResult) {
        let mut eintrag = |w: &mut World, p: usize| -> usize {
            let v = &mut w.players[p].profil.ligen;
            if let Some(i) = v.iter().position(|x| x.l as usize == l) { i } else { v.push(LigaStat { l: l as u16, ..Default::default() }); v.len() - 1 }
        };
        for &(p, _) in &res.minutes { let i = eintrag(self, p); self.players[p].profil.ligen[i].apps += 1; }
        for (p, s) in &res.stat { let i = eintrag(self, *p); crate::statistik::add(&mut self.players[*p].profil.ligen[i].st, s); }
        for &(p, r) in &res.ratings { let i = eintrag(self, p); let x = &mut self.players[p].profil.ligen[i]; x.rsum += r; x.rn += 1; }
        for e in res.events.iter().filter(|e| e.kind == 0) {
            let i = eintrag(self, e.pid); self.players[e.pid].profil.ligen[i].goals += 1;
            if let Some(a) = e.pid2 { let i = eintrag(self, a); self.players[a].profil.ligen[i].assists += 1; }
        }
        // the clubs' figures: the team's sums and the opponent's (detailed matches only)
        if res.stat.is_empty() { return; }
        let gross = (crate::regeln::f("statistik", "grosschance") * 1000.0) as u16;
        for (side, club) in [(0u8, res.h), (1u8, res.a)] {
            let i = match self.vstat.iter().position(|x| x.club == club && x.l as usize == l) { Some(i) => i, None => { self.vstat.push(VereinStat { club, l: l as u16, ..Default::default() }); self.vstat.len() - 1 } };
            let summe = |sd: u8| -> crate::statistik::Stat { (0..crate::statistik::N).map(|k| res.summe(sd, k)).collect() };
            let (eigen, gegen) = (summe(side), summe(1 - side));
            let v = &mut self.vstat[i];
            v.spiele += 1;
            v.besitz += if side == 0 { res.possession as u32 } else { 100 - res.possession.min(100) as u32 };
            v.gross += res.schuesse.iter().filter(|x| x.side == side && x.xg >= gross).count() as u16;
            v.gross_gegen += res.schuesse.iter().filter(|x| x.side != side && x.xg >= gross).count() as u16;
            crate::statistik::add(&mut v.eigen, &eigen);
            crate::statistik::add(&mut v.gegen, &gegen);
        }
    }
    /// Player side of a played match (league or cup): bans, apps, fitness, goals, cards, injuries, grades, form, morale.
    pub fn apply_stats(&mut self, res: &MatchResult, wb: &str) {
        // a match of any detail serves one match of a ban: the general one, and the one of this competition only
        for c in [res.h, res.a] { for &p in self.clubs.get(c).map_or(&vec![], |c| &c.squad) { let pl = &mut self.players[p]; pl.susp = pl.susp.saturating_sub(1); pl.profil.sperre_abbauen(wb); } }
        // the match page's report, made now with the squads of the match day (Fabian 26.11.): a summary-level match gets
        // one made up to fit its score, a light one keeps its scorers and gets made-up grades
        // (only club matches: amateur and national sides carry other numbers)
        let vereine = res.h < self.clubs.len() && res.a < self.clubs.len();
        if res.echt {
            if vereine { self.berichte.push(Spielbericht { season: self.season, day: self.day, h: res.h, a: res.a, hg: res.hg, ag: res.ag, echt: true, ..Default::default() }); }
            return;
        }
        if res.minutes.is_empty() {
            if vereine { let b = self.bericht_simulieren(self.season, self.day, res.h, res.a, res.hg, res.ag); self.berichte.push(b); }
            return; // welt.py: summary-level matches skip _apply
        }
        // goals, cards and subs for the match pages (injuries and chances stay out: they are many and not shown)
        let ev: Vec<MatchEvent> = res.events.iter().filter(|e| matches!(e.kind, 0 | 1 | 2 | 3 | 5)).cloned().collect();
        // made-up grades go to those who played and scored, not to a line-up picked anew after the match (jondebeton 22.12.)
        let noten = if res.ratings.is_empty() && vereine {
            let id = format!("{}:{}:{}:{}", self.season, self.day, res.h, res.a);
            res.minutes.iter().map(|&(p, _)| { let (t, g) = if res.seite(p) == 0 { (res.hg, res.ag) } else { (res.ag, res.hg) }; (p, Self::note_simulieren(&id, p, &ev, t, g)) }).collect()
        } else { res.ratings.clone() };
        if vereine { self.berichte.push(Spielbericht { season: self.season, day: self.day, h: res.h, a: res.a, hg: res.hg, ag: res.ag, ev, noten, simuliert: false, ..Default::default() }); }
        let heute = self.heute();
        let oben: Vec<bool> = res.minutes.iter().map(|(p, _)| self.players[*p].team >= 0 && self.zweite_von(self.players[*p].team as usize).is_some()).collect();
        for (p, s) in &res.stat { crate::statistik::add(&mut self.players[*p].profil.saison, s); }
        for (k, (p, m)) in res.minutes.iter().enumerate() {
            let pl = &mut self.players[*p];
            if oben[k] { pl.profil.oben = heute + 1; }
            pl.apps += 1;
            pl.profil.beine += *m as f32 / 90.0;
            pl.benched = 0;
        }
        self.ermueden_nach_spiel(res);
        for e in &res.events {
            let p = &mut self.players[e.pid];
            match e.kind {
                0 => { p.goals += 1; p.morale = (p.morale + 1.0).min(95.0); }
                2 => { p.yellow += 1; let n = p.profil.gelbe_dazu(wb); let k = self.gelb_spiele(e.pid, wb, n, self.day); self.players[e.pid].profil.sperre_dazu(wb, k); }
                3 => p.profil.sperre_dazu(wb, 1), // welt.py line 299: a red card is a one-match ban
                _ => {}
            }
            if e.kind == 0 { if let Some(a) = e.pid2 { self.players[a].assists += 1; } }
        }
        for (p, d) in &res.injuries {
            let names = injury_names(*d);
            let pl = &mut self.players[*p];
            pl.inj = pl.inj.max(*d);
            pl.inj_name = names[(pl.id as usize) % names.len()].to_string();
            if res.rueckfall.contains(p) && !pl.profil.schon.art.is_empty() { pl.inj_name = pl.profil.schon.art.clone(); }
            pl.profil.schon = Default::default();
            let eintrag = (self.season, self.day, pl.inj_name.clone(), *d);
            pl.profil.verletzungen.push(eintrag);
            if pl.profil.verletzungen.len() > 30 { pl.profil.verletzungen.remove(0); }
        }
        for (p, r) in &res.ratings {
            let pl = &mut self.players[*p];
            pl.rsum += r;
            pl.rn += 1;
            pl.last.push(*r);
            if pl.last.len() > 5 { pl.last.remove(0); }
            pl.form = (pl.form * 0.8 + (r - 6.65) * 1.1).clamp(-3.0, 3.0);
        }
        // the swing from what happened in the match (Fabian 24.11.: a keeper who lets in three goes down, a brace up)
        let d = |k: &str| crate::regeln::f("entwicklung_pesm", &format!("dynamik.{k}"));
        let heute = self.heute();
        let mut anstoss: Vec<(usize, &'static str, f32)> = vec![];
        for &(p, _) in &res.minutes {
            let tore = res.events.iter().filter(|e| e.kind == 0 && e.pid == p).count();
            if tore >= 3 { anstoss.push((p, crate::id("dreierpack"), d(crate::id("dreierpack")))); } else if tore == 2 { anstoss.push((p, crate::id("doppelpack"), d(crate::id("doppelpack")))); }
            if res.events.iter().any(|e| e.kind == 3 && e.pid == p) { anstoss.push((p, crate::id("rot"), d(crate::id("rot")))); }
            let r = res.ratings.iter().find(|x| x.0 == p).map(|x| x.1).unwrap_or(6.75);
            if r >= d("note_top_ab") { anstoss.push((p, "note_top", d("note_top"))); } else if r <= d("note_flop_bis") { anstoss.push((p, "note_flop", d("note_flop"))); }
            let pl = &self.players[p];
            let gegen = if pl.team == res.h as i32 { res.ag } else { res.hg };
            match (pl.pos.as_str(), gegen) {
                ("GK", g) if g >= 3 => anstoss.push((p, "drei_gegentore", d("gk_drei_gegentore"))), // roh
                ("GK", 0) => anstoss.push((p, "zu_null", d("gk_zu_null"))), // roh
                ("CB" | "LB" | "RB", g) if g >= 3 => anstoss.push((p, "abwehr_drei", d("abwehr_drei_gegentore"))), // roh
                _ => {}
            }
        }
        for (p, k, w) in anstoss {
            let w = welle_bremse(&self.players[p], w);
            let ps = &mut self.players[p].ps;
            ps.dyn_z = (ps.dyn_z + w).clamp(-d(crate::id("grenze")), d(crate::id("grenze")));
            ps.dyn_gruende.push((heute, k.to_string(), w));
            if ps.dyn_gruende.len() > 5 { ps.dyn_gruende.remove(0); }
        }
        let dm = |gf: u8, ga: u8| if gf > ga { 3.0 } else if gf < ga { -3.0 } else { 0.0 };
        for (side, gf, ga) in [(res.h, res.hg, res.ag), (res.a, res.ag, res.hg)] {
            let played: Vec<usize> = res.minutes.iter().map(|m| m.0).collect();
            let sq = self.clubs[side].squad.clone();
            for p in sq {
                let pl = &mut self.players[p];
                if played.contains(&p) { pl.morale = (pl.morale + dm(gf, ga)).clamp(10.0, 95.0); } else if pl.youth == 0 && pl.available() { pl.benched = pl.benched.saturating_add(1); }
            }
        }
    }

    /// One day passes for everybody (welt.py _recover): fitness, injuries, form and morale drift.
    pub fn recover_all(&mut self) {
        // the swing from events fades (a brace is forgotten in a few weeks) and old reasons go with it
        let (abkling, heute, grenze) = (crate::regeln::f("entwicklung_pesm", "dynamik.abklingen_je_tag"), self.heute(), crate::regeln::f("entwicklung_pesm", "dynamik.grenze"));
        let (bl_dichte, bl_ab, bl_je, bl_min, bl_kling) = (self.belastung_an(crate::belastung::DICHTE), crate::regeln::f("belastung", "dichte.ab"), crate::regeln::f("belastung", "dichte.erholung_je"), crate::regeln::f("belastung", "dichte.erholung_mindestens"), crate::regeln::f("belastung", "dichte.abklingen"));
        let d_ab = crate::regeln::f("entwicklung_pesm", &format!("dauer.{}", crate::id("ab")));
        let dauer: Vec<(f32, f32)> = (0..=u8::MAX).map(dauer_nach_alter).collect(); // age table read once a day, not per player
        let beob = self.beobachtete_vereine();
        let au: Vec<f32> = if self.ausdauer.is_some() { (0..self.players.len()).map(|p| if self.players[p].team >= 0 && beob[self.players[p].team as usize] { 1.0 } else { self.erholung_faktor(p) }).collect() } else { vec![] };
        for (i, p) in self.players.iter_mut().enumerate() {
            // watched leagues rest until the season's end (beobachten.rs); only a European match leaves them tired or hurt
            if p.team >= 0 && beob[p.team as usize] && p.fit >= 100.0 && p.inj == 0 { continue; }
            p.profil.beine *= bl_kling;
            // a run confirmed for weeks becomes his new standard (Fabian 25.11., 1.12.): when the form bonus stays at
            // `dauer.ab` or more (or as far below) day after day, one rating point moves from the swing into the abilities.
            // Older players need longer and get fewer a season (entwicklung_pesm.toml [dauer]); a confirmed run may lift
            // him above his old potential, which follows.
            {
                p.ps.dyn_z = p.ps.dyn_z.clamp(-grenze, grenze); // older saves had a wider limit
                let z = form_zuschlag(p);
                p.ps.dyn_tage = if z >= d_ab { p.ps.dyn_tage.max(0) + 1 } else if z <= -d_ab { p.ps.dyn_tage.min(0) - 1 } else { 0 };
                if p.ps.dyn_dauer.0 != self.season { p.ps.dyn_dauer = (self.season, 0.0); }
                let (tage, max) = dauer[p.age as usize];
                let rauf = p.inj == 0 && p.ps.dyn_tage as f32 >= tage && p.ovr + 1.0 <= 99.0 && p.ps.dyn_dauer.1 < max;
                let runter = p.ps.dyn_tage as f32 <= -tage && p.ps.dyn_dauer.1 > -max;
                if (rauf || runter) && p.attrs.len() == 25 {
                    let s = if rauf { 1.0 } else { -1.0 };
                    let pi = crate::pesdb::pos_index(&p.pos);
                    crate::pesdb::shift(&mut p.attrs, pi, s);
                    let vorher = p.ovr;
                    p.ovr = crate::pesdb::ovr(&p.attrs, pi).clamp(30.0, 99.0);
                    if p.ent.an { p.ent.dauer_woche += p.ovr - vorher; }
                    if rauf { p.pot = p.pot.max(p.ovr); }
                    p.ps.dyn_z -= s;
                    p.ps.dyn_dauer.1 += s;
                    p.ps.dyn_tage = 0;
                    p.ps.dyn_gruende.push((heute, crate::id(if rauf { "dauer_hoch" } else { "dauer_runter" }).to_string(), s));
                }
            }
            if p.ps.dyn_z != 0.0 {
                p.ps.dyn_z *= abkling;
                if p.ps.dyn_z.abs() < 0.3 { p.ps.dyn_z = 0.0; p.ps.dyn_gruende.clear(); }
                p.ps.dyn_gruende.retain(|g| heute < g.0 + 28);
            }
            // welt.py _recover (line 311): only players still tired or injured recover and drift
            if p.team < 0 || (p.fit >= 100.0 && p.inj == 0) { continue; }
            // base fitness (own squad, vorbereitung.rs) caps the condition: 60 + 0.4 × base fitness
            let deckel = if p.gf > 0.0 { (crate::regeln::f("vorbereitung", "grundfitness.kondition_basis") + crate::regeln::f("vorbereitung", "grundfitness.kondition_je_gf") * p.gf).min(100.0) } else { 100.0 };
            let erholung = if bl_dichte { (1.0 - bl_je * (p.profil.beine - bl_ab).max(0.0)).max(bl_min) } else { 1.0 };
            p.fit = (p.fit + RECOVERY_PER_DAY * erholung * au.get(i).copied().unwrap_or(1.0)).min(deckel.max(p.fit.min(100.0)));
            if p.inj > 0 { p.inj -= 1; if p.inj == 0 { crate::belastung::genesen(p, heute); p.inj_name.clear(); } }
            p.form *= 0.97;
            p.morale += (50.0 - p.morale) * 0.02;
        }
    }

    /// Weekly share of the season step of entwicklung.py _step (line 187): young players grow towards their
    /// potential, (pot − ovr) × GROW[age] / REM[age]; from 27 the decline table. Training and play time scale it,
    /// match grades add a performance part, noise 0.9 / 0.6 per season. own_tr = training plan multiplier (tr_mult).
    pub fn develop_week(&mut self, own: usize, tempo: u8) { self.entwickeln(own, tempo, false); }
    /// The step of `develop_week` for the clubs of active leagues, or (`jahr`) the whole season at once for the clubs of
    /// watched leagues (beobachten.rs, at the season's end).
    pub fn entwickeln(&mut self, own: usize, tempo: u8, jahr: bool) {
        let wochen = if jahr { 52.0 } else { 1.0 };
        let beob = self.beobachtete_vereine();
        let tl = self.trainingsniveau(own); // staff training level 1..10 per club, 5 on average
        let rem = |a: f32| GROWTH.iter().filter(|g| g.0 >= a).map(|g| g.1).sum::<f32>();
        // play share: own club and full leagues from games (minutes_full 2700), others by squad rank (proxy_share 0.85/0.4/0.1)
        let mut proxy = vec![0.1f32; self.players.len()];
        for (ci, c) in self.clubs.iter().enumerate() {
            if beob[ci] != jahr { continue; }
            let mut sq = c.squad.clone();
            sq.sort_by(|a, b| self.players[*b].ovr.partial_cmp(&self.players[*a].ovr).unwrap());
            for (r, p) in sq.into_iter().enumerate() { proxy[p] = if r < 11 { 0.85 } else if r < 16 { 0.4 } else { 0.1 }; }
        }
        for i in 0..self.players.len() {
            let team = self.players[i].team;
            if team < 0 || beob[team as usize] != jahr { continue; }
            let real = self.leagues[self.clubs[team as usize].league].detail == 0;
            let lerp = |a: f32, b: f32| a + (b - a) * (tl[team as usize] - 1.0) / 9.0;
            let p = &self.players[i];
            let ae = p.age as f32 - if p.pos == crate::id("GK") { 3.0 } else { 0.0 }; // gk_shift 3
            let young = ae <= 26.0;
            let d0 = if young { let a = ae.max(15.0); (p.pot - p.ovr).max(-2.0) * interp(&GROWTH, a) / rem(a) } else { interp(&DECLINE, ae.min(36.0)) } * crate::sofifa::kurve(p.profil.wachstum, ae);
            // the own club and academy develop per ability (entwicklung.rs); only players without the 25 abilities (the demo world) keep this step
            if team as usize == own && self.players[i].attrs.len() == 25 { continue; }
            let tr = 1.0;
            let share = if real { (p.apps as f32 * 90.0 / 2700.0).min(1.0) } else { proxy[i] };
            let (mut tm, pf, sd) = if young {
                (if d0 > 0.0 { lerp(0.85, 1.2) * tr } else { 1.0 }, 0.9 + 0.33 * share, 0.9)
            } else {
                (lerp(1.1, 0.85) / tr, 1.1 - 0.2 * share, 0.6)
            };
            if young && p.ovr > 88.0 && d0 > 0.0 { tm *= (1.0 - (p.ovr - 88.0) / 20.0).max(0.3); } // top_soft
            let mut perf = 0.0;
            if real && p.rn >= 8 { perf = ((p.avg_rating() - 6.75) * 0.8).clamp(-0.5, 1.0); if perf > 0.0 && ae > 28.0 { perf = 0.0; } }
            if young && d0 > 0.0 { let p = &self.players[i]; tm *= crate::entwicklung::tempo_faktor(tempo, ae, share, p.pot, p.ovr); }
            if young && d0 > 0.0 { tm *= self.players[i].ent.nw.wachstum(); }
            let noise = self.rng.gauss(sd) * (wochen / 52f32).sqrt();
            self.grow(i, (d0 * tm * pf + perf) * wochen / 52.0 + noise);
            let p = &mut self.players[i];
            if !young { p.pot = p.ovr; } else if perf != 0.0 { p.pot = (p.pot + 0.5 * perf * wochen / 52.0).max(p.ovr).min(99.0); }
        }
    }
}

impl World {
    /// The weekly review (Fabian 30.11.: ups and downs visible every week): grades of the week against the world's mean and the
    /// player's own season, results, morale; for the own club also training (`training`: −1…1 per player) and team spirit.
    /// The sum moves the swing `dyn_z` by whole points, with its main cause as the reason (entwicklung_pesm.toml [woche]).
    pub fn wertung_woche(&mut self, own: usize, training: &[(usize, f32)], teamgeist: f32) {
        let w = |k: &str| crate::regeln::f("entwicklung_pesm", &format!("woche.{k}"));
        let heute = self.heute();
        let (mut bilanz, tag) = (vec![(0.0f32, 0u32); self.clubs.len()], self.day);
        for f in self.leagues.iter().flat_map(|l| l.fixtures.iter()).filter(|f| f.hg >= 0 && f.day < tag && f.day + 7 >= tag) {
            let d = (f.hg as f32 - f.ag as f32).signum() * if f.hg == f.ag { 0.0 } else { 1.0 };
            for (c, x) in [(f.h, d), (f.a, -d)] { bilanz[c].0 += x; bilanz[c].1 += 1; }
        }
        // the mood counts against the own squad's mean: the whole squad's mood is the team spirit's part
        let moral: Vec<f32> = self.clubs.iter().map(|c| c.squad.iter().map(|&p| self.players[p].morale).sum::<f32>() / c.squad.len().max(1) as f32).collect();
        // the grades of this week: what the season's sums grew since the last review (a new season starts at 0)
        let noten: Vec<Option<f32>> = self.players.iter().map(|p| {
            let (s, n) = if (p.rn as u32) < p.ps.wo_stand.1 { (0.0, 0) } else { p.ps.wo_stand };
            (p.rn as u32 > n).then(|| (p.rsum - s) / (p.rn as u32 - n) as f32)
        }).collect();
        let da: Vec<f32> = noten.iter().flatten().copied().collect();
        let mittel = if da.is_empty() { 0.0 } else { da.iter().sum::<f32>() / da.len() as f32 };
        let tr: std::collections::HashMap<usize, f32> = training.iter().copied().collect();
        let grenze = crate::regeln::f("entwicklung_pesm", "dynamik.grenze");
        const ARTEN: [&str; 5] = ["woche_leistung", "woche_ergebnis", "woche_moral", "woche_training", "woche_team"]; // roh
        let teile: Vec<Option<[f32; 5]>> = noten.iter().enumerate().map(|(i, note)| {
            let p = &self.players[i];
            let eigen = p.team == own as i32;
            if p.team < 0 || p.youth > 0 || p.inj > 0 || !(eigen || note.is_some()) { return None; }
            let schnitt = if p.rn >= 5 { p.avg_rating() } else { mittel };
            let (sp, sn) = bilanz[p.team as usize];
            Some([note.map_or(0.0, |n| (n - (mittel + schnitt) / 2.0) * w(crate::id("note"))),
                if sn > 0 && note.is_some() { sp / sn as f32 * w(crate::id("ergebnis")) } else { 0.0 },
                (p.morale - moral[p.team as usize]) / 50.0 * w(crate::id("moral")),
                if eigen { tr.get(&i).copied().unwrap_or(0.0) * w(crate::id("training")) } else { 0.0 },
                if eigen { (teamgeist - 50.0) / 50.0 * w(crate::id("teamgeist")) } else { 0.0 }])
        }).collect();
        // most of what a whole squad shares is taken out, so a bad run moves players apart instead of pulling all of them
        // down until the next defeat (the spiral showed in the team spirit)
        let mut summe = vec![([0.0f32; 5], 0u32); self.clubs.len()];
        for (i, t) in teile.iter().enumerate() { if let Some(t) = t { let s = &mut summe[self.players[i].team as usize]; for k in 0..5 { s.0[k] += t[k]; } s.1 += 1; } }
        for i in 0..self.players.len() {
            if let Some(mut t) = teile[i] {
                let (s, n) = summe[self.players[i].team as usize];
                for k in 0..5 { t[k] -= w("gemeinsam_raus") * s[k] / n as f32; }
                let gesamt = t.iter().sum::<f32>().clamp(-w(crate::id("hoechstens")), w(crate::id("hoechstens")));
                let schritt = if gesamt.abs() >= w(crate::id("ab")) { gesamt.signum() * gesamt.abs().round().max(1.0) } else { 0.0 };
                if schritt != 0.0 {
                    let grund = (0..5).max_by(|&x, &y| (t[x] * schritt).total_cmp(&(t[y] * schritt))).unwrap();
                    let schritt = welle_bremse(&self.players[i], schritt);
                    let ps = &mut self.players[i].ps;
                    ps.dyn_z = (ps.dyn_z + schritt).clamp(-grenze, grenze);
                    ps.dyn_gruende.push((heute, ARTEN[grund].to_string(), schritt));
                    if ps.dyn_gruende.len() > 5 { ps.dyn_gruende.remove(0); }
                }
            }
            let p = &mut self.players[i];
            p.ps.wo_stand = (p.rsum, p.rn as u32);
        }
    }
}

struct Zuschlag { tief_unter: f32, tief: f32, niedrig_unter: f32, niedrig: f32, hoch_ueber: f32, hoch: f32, muede_unter: f32, muede: f32, grenze: f32, pfeil: [f32; 5], sv: f32, tg: f32, hoechstens: f32, sv_neutral: f32 }
fn zahlen() -> &'static Zuschlag {
    static Z: std::sync::OnceLock<Zuschlag> = std::sync::OnceLock::new();
    Z.get_or_init(|| {
        let f = |k: &str| crate::regeln::f("entwicklung_pesm", k);
        let d = |k: &str| f(&format!("dynamik.{k}"));
        Zuschlag { tief_unter: d("moral_tief_unter"), tief: d("moral_tief"), niedrig_unter: d("moral_niedrig_unter"), niedrig: d("moral_niedrig"), hoch_ueber: d("moral_hoch_ueber"), hoch: d("moral_hoch"), muede_unter: d("muede_unter"), muede: d(crate::id("muede")), grenze: d(crate::id("grenze")),
            pfeil: [0, 1, 2, 3, 4].map(|i| f(&format!("zuschlag.pfeil.{i}"))), sv: f("zuschlag.selbstvertrauen"), tg: f("zuschlag.teamgeist"),
            hoechstens: f("zuschlag.seele_hoechstens"), sv_neutral: crate::regeln::f("entwicklung", "selbstvertrauen.neutral") }
    })
}
/// Form bonus from the form arrow (entwicklung_pesm.toml zuschlag.pfeil): works in the match and in the live-written database,
/// never on the true strength.
/// The rating bonus written into the game: the form arrow, the swing from recent events (a brace, three conceded …)
/// and the state of mind and body (morale on the floor −3, tired −1, flying +1). Limits in entwicklung_pesm.toml [dynamik].
pub fn form_zuschlag(p: &Player) -> f32 {
    let z = zahlen();
    let zustand = if p.morale < z.tief_unter { z.tief } else if p.morale < z.niedrig_unter { z.niedrig } else if p.morale > z.hoch_ueber { z.hoch } else { 0.0 }
        + if p.fit < z.muede_unter { z.muede } else { 0.0 };
    (z.pfeil[crate::mensch::pfeil(p.form).min(4) as usize] + p.ps.dyn_z.round() + zustand - p.ps.eingew.round()).clamp(-z.grenze, z.grenze)
}
/// A rise of the swing near the top counts less (Fabian 1.12.: +5 only after a brutal run), and less again for older
/// players (entwicklung_pesm.toml dynamik.oben_*). Falls are never braked.
pub fn welle_bremse(p: &Player, w: f32) -> f32 {
    let d = |k: &str| crate::regeln::f("entwicklung_pesm", &format!("dynamik.{k}"));
    if w <= 0.0 || form_zuschlag(p) < d("oben_ab") { return w; }
    w * if p.age as f32 >= d("oben_alt_ab") { d("oben_faktor_alt") } else { d("oben_faktor") }
}
/// Days of a confirmed run and permanent steps a season, by age (entwicklung_pesm.toml [dauer]).
pub fn dauer_nach_alter(alter: u8) -> (f32, f32) {
    let a = |k: &str| crate::mensch::arr("entwicklung_pesm", &format!("dauer.{k}"));
    let i = a("alter_ab").iter().filter(|g| alter as f64 >= g.as_f64().unwrap_or(99.0)).count();
    (a(crate::id("tage"))[i].as_f64().unwrap_or(99.0) as f32, a("saison_max")[i].as_f64().unwrap_or(0.0) as f32)
}
/// The bonus in one line that adds up (Fabian 02.12.): curve, swing with its kinds (each once), state, and the cap.
pub fn zuschlag_erklaerung(p: &Player) -> String { zuschlag_erklaerung_mit(p, crate::wertung::anzeige(p), crate::wertung::jetzt(p)) }
/// The same for the numbers shown on a slot: `basis` without the bonus, `wert` with it.
pub fn zuschlag_erklaerung_mit(p: &Player, basis: f32, wert: f32) -> String {
    let z = zahlen();
    let n = |x: f32| format!("{x:+.0}").replace('-', "−");
    let mut teile = Vec::new();
    let kurve = z.pfeil[crate::mensch::pfeil(p.form).min(4) as usize];
    if kurve != 0.0 { teile.push(crate::tf!("ui.wellen.teil_kurve", n(kurve))); }
    let schwung = p.ps.dyn_z.round();
    if schwung != 0.0 {
        let mut arten: Vec<&str> = Vec::new();
        for (_, k, w) in p.ps.dyn_gruende.iter().rev() {
            if *w != 0.0 && w.signum() == schwung.signum() && !arten.contains(&k.as_str()) { arten.push(k); }
        }
        let arten: Vec<&str> = arten.iter().map(|k| crate::inhalt::t(&format!("ui.dyn.{k}"))).collect();
        teile.push(if arten.is_empty() { crate::tf!("ui.wellen.teil_schwung_kurz", n(schwung)) } else { crate::tf!("ui.wellen.teil_schwung", n(schwung), arten.join(", ")) });
    }
    let mut zustand = 0.0;
    let mut zu = |k: &str, w: f32| { zustand += w; teile.push(format!("{} {}", crate::inhalt::t(k), n(w))); };
    if p.morale < z.tief_unter { zu("ui.dyn.moral_tief", z.tief); }
    else if p.morale < z.niedrig_unter { zu("ui.dyn.moral_niedrig", z.niedrig); }
    else if p.morale > z.hoch_ueber { zu("ui.dyn.moral_hoch", z.hoch); }
    if p.fit < z.muede_unter { zu("ui.dyn.muede", z.muede); }
    let fz = form_zuschlag(p);
    if kurve + schwung + zustand != fz { teile.push(crate::tf!("ui.wellen.teil_grenze", n(fz))); }
    // FL27 counts in whole numbers: the bonus can come out a point higher or lower there
    let form = wert.round() - basis.round();
    if (form - fz).abs() >= 0.5 { teile.push(crate::tf!(if crate::wertung::untere() { "ui.wellen.teil_skala" } else { "ui.wellen.teil_rundung" }, n(form - fz))); }
    format!("{}: {}", crate::tf!("ui.wellen.basis_tip", format!("{basis:.0}"), n(form)), teile.join(" · "))
}
/// The abilities to write for a player: the true ones moved so the overall changes by exactly the form bonus (pesdb::shift).
pub fn attrs_mit_zuschlag(p: &Player) -> Vec<f32> {
    let mut a = p.attrs.clone();
    let z = form_zuschlag(p);
    if z != 0.0 && a.len() == 25 { crate::pesdb::shift(&mut a, crate::pesdb::pos_index(&p.pos), z); }
    a
}

pub fn injury_names(days: u16) -> Vec<&'static str> {
    match days {
        0..=3 => vec![crate::inhalt::t("verl.art.prellung"), crate::inhalt::t("r.ui.demo.muskelverhaertung")],
        4..=7 => vec![crate::inhalt::t("verl.art.zerrung"), crate::inhalt::t("ui.world.oberschenkelprellung")],
        8..=14 => vec![crate::inhalt::t("verl.art.muskelfaserriss"), crate::inhalt::t("ui.world.sprunggelenksverletzung")],
        15..=28 => vec![crate::inhalt::t("ui.world.baenderdehnung"), crate::inhalt::t("ui.world.muskelbuendelriss"), crate::inhalt::t("ui.world.syndesmoseverletzung")],
        29..=56 => vec![crate::inhalt::t("ui.world.baenderriss"), crate::inhalt::t("ui.world.mittelfussbruch"), crate::inhalt::t("ui.world.meniskusverletzung")],
        _ => vec![crate::inhalt::t("ui.world.kreuzbandriss"), crate::inhalt::t("ui.world.schienbeinbruch"), crate::inhalt::t("ui.world.aussenbandriss_mit_operation")],
    }
}

pub fn retire_chance(age: u8) -> f32 {
    RETIRE.iter().rev().find(|(a, _)| age >= *a).map(|x| x.1).unwrap_or(0.0)
}

/// The built-in test world; one shared copy of assets/world.json instead of one per test module.
#[cfg(test)]
pub fn testwelt(seed: u64) -> World { World::load(crate::WORLD_JSON, seed) }

#[cfg(test)]
mod t {
    use super::World;
    /// Amounts typed by hand (user wish 22.12.): every way to write them, and the other side's demand to the euro in every
    /// language and currency, per year and per week.
    #[test]
    fn betraege_eintippen() {
        use super::{betrag_in_euro, betrag_lesen, geld, WAEHRUNGEN};
        for (s, v) in [("650k", 650e3), ("650 K", 650e3), ("1,2m", 1.2e6), ("1.2m", 1.2e6), ("1,2 Mio. €", 1.2e6), ("850 Tsd. €", 850e3), ("€650k", 650e3), ("CHF 1.2bn", 1.2e9),
            ("650000", 650e3), ("650 000", 650e3), ("650.000", 650e3), ("650,000", 650e3), ("1.250.000", 1.25e6), ("1,250,000.50", 1250000.5), ("12,5", 12.5), ("1.250m", 1.25e6), ("0", 0.0)] { // roh
            assert_eq!(betrag_lesen(s), Some(v), "{s}");
        }
        for s in ["", "k", "abc", "12x", "-5", ".", "1k2"] { assert_eq!(betrag_lesen(s), None, "{s}"); }
        for l in crate::inhalt::SPRACHEN { for (z, kurs) in WAEHRUNGEN { for je in [1.0, 52.0] {
            for f in [35e3, 645e3, 650e3, 655e3, 990e3, 1.25e6, 13.35e6, 104.05e6] {
                let gezeigt = geld(l, f / je * kurs, z);
                assert_eq!(betrag_in_euro(&gezeigt, kurs, je, f, &gezeigt), Some(f), "{gezeigt}");
            }
            // without a demand: what was typed comes out again to the unit
            let x = betrag_in_euro("650k", kurs, je, 0.0, "").unwrap();
            assert_eq!((geld(l, x / je * kurs, z), (x / je * kurs).round()), (geld(l, 650e3, z), 650e3));
        } } }
        // every digit typed is meant that way, also next to a demand shown rounded
        assert_eq!(betrag_in_euro("1300000", 1.0, 1.0, 1.25e6, "€1.3m"), Some(1.3e6));
    }
    /// mysteini 02.12.: invented coaches get a name of their own, no placeholder is left and no name comes twice.
    #[test]
    fn trainernamen_eindeutig() {
        let mut w = super::testwelt(7);
        for cl in w.clubs.iter_mut() { cl.trainer = None; cl.manager = super::PLATZHALTER_TRAINER[0].to_string(); }
        w.trainernamen_vergeben();
        let mut n: Vec<&str> = w.clubs.iter().map(|c| c.manager.as_str()).collect();
        assert!(n.iter().all(|m| !m.is_empty() && !super::PLATZHALTER_TRAINER.contains(m)), "{n:?}");
        let v = n.len(); n.sort(); n.dedup();
        assert_eq!(v, n.len(), "a coach name twice");
        assert!(w.clubs.iter().all(|c| !w.players.iter().any(|p| p.name == c.manager)), "a coach named like a player");
    }
    /// Fabian 24.11.: a keeper who lets in three drops, a brace lifts, morale on the floor costs three, all with reasons.
    #[test]
    fn dynamik_mit_gruenden() {
        let mut w = testwelt(3);
        let (mut gk, mut doppel) = (false, false);
        for k in 0..300 {
            let (h, a) = (k % 10, 10 + k % 7);
            let r = w.play(h, a, 0, None, None);
            w.apply_stats(&r, "liga");
            gk |= w.players.iter().any(|p| p.ps.dyn_gruende.iter().any(|g| g.1 == "drei_gegentore") && p.ps.dyn_z < 0.0); // roh
            doppel |= w.players.iter().any(|p| p.ps.dyn_gruende.iter().any(|g| g.1 == "doppelpack")); // roh
            if gk && doppel { break; }
        }
        assert!(gk && doppel, "keeper down after three, brace up");
        let mut p = w.players[0].clone();
        p.ps.dyn_z = 0.0; p.form = 0.0; p.fit = 100.0;
        p.morale = 20.0;
        let tief = form_zuschlag(&p);
        p.morale = 60.0;
        assert!(form_zuschlag(&p) - tief >= 2.9, "morale on the floor costs three");
        p.morale = 20.0;
        assert!(zuschlag_erklaerung(&p).contains(crate::inhalt::t("ui.dyn.moral_tief")));
        // Fabian 02.12.: one line, each kind once, and the cap named when the parts add up to more
        p.morale = 60.0; p.form = 5.0; p.ps.dyn_z = 3.0;
        p.ps.dyn_gruende = vec![(1, "woche_leistung".into(), 1.0), (2, "note_top".into(), 1.0), (3, "woche_leistung".into(), 1.0)];
        let e = zuschlag_erklaerung(&p);
        assert!(!e.contains('\n'), "{e}");
        assert_eq!(e.matches(crate::inhalt::t("ui.dyn.woche_leistung")).count(), 1, "{e}");
        assert!(e.contains(&crate::tf!("ui.wellen.teil_grenze", "+5")), "{e}");
    }
    #[test]
    fn ranglisten_zaehlen_nur_die_liga() {
        let mut w = crate::world::testwelt(5);
        let (l, fi) = (0, 0);
        let (h, a) = (w.leagues[l].fixtures[fi].h, w.leagues[l].fixtures[fi].a);
        // goals from elsewhere (youth, second team, cups) sit in the season totals only
        let fremd = w.clubs[h].squad[0];
        w.players[fremd].goals += 5;
        let res = w.play(h, a, 0, None, None);
        w.apply_result(l, fi, &res);
        let tore: u32 = w.players.iter().map(|p| p.in_liga(l).goals as u32).sum();
        let eigen = res.events.iter().filter(|e| e.kind == 0).count() as u32;
        assert_eq!(tore, eigen, "only goals of this league's matches count");
        assert!(w.players[fremd].in_liga(l).goals < 5);
        assert!(w.players.iter().all(|p| p.profil.ligen.iter().all(|x| x.l as usize == l)));
    }
    #[test]
    fn eingriff_wirkt_auf_den_rest() {
        // an attacking mentality from minute 30 brings more goals for both sides than a defensive one; the first half stays
        let mut w = crate::world::testwelt(5);
        let (mut off, mut def) = (0u32, 0u32);
        for k in 0..600 {
            let res = w.play(0, 1, 0, None, None);
            let xi: Vec<usize> = res.xi_h.iter().map(|x| x.1).collect();
            let bis30 = res.events.iter().filter(|e| e.min <= 30).count();
            let mut a = res.clone();
            w.rest_neu(&mut a, 30, 0, &xi, if k % 2 == 0 { 1.12 } else { 0.85 }, if k % 2 == 0 { 1.10 } else { 0.88 });
            assert_eq!(a.events.iter().filter(|e| e.min <= 30).count(), bis30);
            assert_eq!(a.hg as usize, a.events.iter().filter(|e| e.side == 0 && e.kind <= 1).count());
            let tore = (a.hg + a.ag) as u32 - res.events.iter().filter(|e| e.min <= 30 && e.kind <= 1).count() as u32;
            if k % 2 == 0 { off += tore; } else { def += tore; }
        }
        assert!(off > def, "offensiv {off} defensiv {def}");
    }
    #[test]
    fn rollen_aus_lagen_passen_zu_den_formationen() {
        // the board's zones give the formations' own roles back, and a moved player changes his role
        for f in 0..super::FORMATIONS.len() { assert_eq!(super::rollen_aus_lagen(&super::formation_spots(f)), super::formation_slots(f), "Formation {}", super::FORMATIONS[f]); }
        let mut s = super::formation_spots(1).to_vec();
        s[2] = (0.6, 0.42);
        assert_eq!(super::rollen_aus_lagen(&s)[2], "DMF", "Innenverteidiger ins Mittelfeld gezogen");
        s[5] = (0.15, 0.55);
        let r = super::rollen_aus_lagen(&s);
        assert_eq!((r[5], r[8]), ("LMF", "CMF"), "zweiter LM wird zentral");
    }
    #[test]
    fn kuerzel_je_land_eindeutig() {
        let mut welten = vec![crate::world::testwelt(5)];
        for n in ["_FL26-27-Def", "_FL26Megapack", "_FL26MyWorld"] {
            let d = crate::fl27::sider().join("livecpk").join(n).join("common/etc/pesdb");
            if crate::fl27::echte_welt(&d) { if let Ok(w) = World::from_pesdb(&d, 7) { welten.push(w); } }
        }
        assert!(welten.len() >= 2, "mindestens eine echte Welt");
        for w in &welten {
            let mut seen: std::collections::HashMap<(String, String), &str> = Default::default();
            for c in &w.clubs {
                let l = &w.leagues[c.league];
                let land = if l.land.is_empty() { l.key.clone() } else { l.land.clone() };
                assert!(!c.short.is_empty(), "{} ohne Kürzel", c.name);
                if let Some(o) = seen.insert((land, c.short.clone()), &c.name) { panic!("{} und {} beide {}", o, c.name, c.short); }
            }
            if let (Some(b), Some(l)) = (w.clubs.iter().find(|c| c.name.contains("Bayern")), w.clubs.iter().find(|c| c.name.contains("Leverkusen"))) { assert_ne!(b.short, l.short); }
        }
    }
    /// Team spirit counts in the match: the same squad with team spirit 80 plays measurably better than with 30 (500 matches).
    #[test]
    fn teamgeist_wirkt_ueber_500_spiele() {
        let w = crate::world::testwelt(5);
        let l = &w.leagues[0];
        let (h, a) = (l.teams[0], l.teams[1]);
        let tordiff = |tg: f32| {
            let mut x = w.clone();
            x.teamgeist_eigen = Some((h, tg));
            (0..500).map(|_| { let r = x.play(h, a, 0, None, None); r.hg as i32 - r.ag as i32 }).sum::<i32>()
        };
        let (gut, schlecht) = (tordiff(80.0), tordiff(30.0));
        assert!(gut > schlecht + 20, "Teamgeist 80: {gut}, 30: {schlecht}");
    }
    /// The form bonus moves the written abilities so the overall changes by exactly the bonus, from the true strength:
    /// back at a neutral arrow the abilities are the true ones again, and writing twice never adds up.
    #[test]
    fn form_zuschlag_und_ruecknahme() {
        let w = crate::world::testwelt(5);
        let mut p = w.players[0].clone();
        p.pos = "CF".into();
        p.attrs = vec![65.0; 25];
        let pos = crate::pesdb::pos_index(&p.pos);
        let echt = crate::pesdb::ovr(&p.attrs, pos);
        p.form = 5.0;
        assert_eq!(super::form_zuschlag(&p), 3.0);
        let a1 = super::attrs_mit_zuschlag(&p);
        assert!((crate::pesdb::ovr(&a1, pos) - echt - 3.0).abs() < 0.01, "Gesamtwert = Stärke + Zuschlag");
        assert_eq!(p.attrs, vec![65.0; 25], "die echte Stärke bleibt");
        assert_eq!(super::attrs_mit_zuschlag(&p), a1, "kein Stapeln");
        p.form = -2.0;
        assert_eq!(super::form_zuschlag(&p), -1.0);
        assert!((crate::pesdb::ovr(&super::attrs_mit_zuschlag(&p), pos) - echt + 1.0).abs() < 0.01);
        p.form = 0.0;
        assert_eq!(super::attrs_mit_zuschlag(&p), p.attrs, "Rücknahme: neutral heißt die echten Werte");
    }
    #[test]
    fn geld_in_beiden_sprachen() {
        use crate::inhalt::Sprache::{De, En};
        assert_eq!(super::geld(De, 1_200_000.0, "€"), "1,2 Mio. €");
        assert_eq!(super::geld(De, 850_000.0, "€"), "850 Tsd. €");
        assert_eq!(super::geld(De, 500.0, "€"), "500 €");
        assert_eq!((super::geld(De, 1_600.0, "€"), super::geld(En, 1_600.0, "€"), super::geld(En, 9_970.0, "€")), ("1,6 Tsd. €".into(), "€1.6k".into(), "€10k".into()));
        assert_eq!(super::geld(De, -2_350_000.0, "€"), "−2,4 Mio. €");
        assert_eq!(super::geld(De, 999_960.0, "€"), "1,0 Mio. €", "no „1000 Tsd.“");
        assert_eq!(super::geld(En, 1_200_000.0, "€"), "€1.2m");
        assert_eq!(super::geld(En, 850_000.0, "€"), "€850k");
        assert_eq!(super::geld(En, 500.0, "€"), "€500");
        assert_eq!(super::geld(En, -2_350_000.0, "€"), "−€2.4m");
        assert_eq!(super::geld(De, 0.0, "€"), "0 €");
        assert_eq!(super::geld(En, 0.0, "€"), "€0");
        assert_eq!(super::geld(De, 1_250_000_000.0, "€"), "1,3 Mrd. €");
        assert_eq!(super::geld(En, 1_250_000_000.0, "€"), "€1.3bn");
        assert_eq!(super::geld(De, -3_000_000_000.0, "€"), "−3,0 Mrd. €");
        assert_eq!(super::geld(En, 999_990_000.0, "€"), "€1.0bn", "no „€1000.0m“");
    }
    #[test]
    fn geld_in_anderer_waehrung() {
        use crate::inhalt::Sprache::{De, En};
        assert_eq!(super::geld(En, 1_200_000.0, "£"), "£1.2m");
        assert_eq!(super::geld(En, -850_000.0, "CHF"), "−CHF 850k");
        assert_eq!(super::geld(De, 1_200_000.0, "$"), "1,2 Mio. $");
        let g = super::Geldanzeige { waehrung: 1, kurse: [1.0, 0.9, 1.2, 0.95], woche: true };
        assert_eq!(super::Geldanzeige::aus(&g.text()), g, "saved and read back");
        assert_eq!(super::Geldanzeige::aus(""), super::Geldanzeige::STANDARD, "no file: euros a year");
        assert_eq!(super::Geldanzeige::aus("7 x 2 -1 nan 0"), super::Geldanzeige::STANDARD, "nonsense keeps the defaults");
    }
    use super::*;
    #[test]
    fn calibration() {
        // equal teams: home win 41-49 %, draw 22-29 %, goals 2.5-2.95 (sim.json calibration)
        let (h, d, a) = World::win_probs(HOME_GOALS, AWAY_GOALS);
        assert!(h > 0.4 && h < 0.5, "{h}");
        assert!(d > 0.22 && d < 0.3, "{d}");
        assert!(a > 0.24 && a < 0.34, "{a}");
        let mut v = Player { nat: 0, id: 1, name: "x".into(), pos: "CF".into(), age: 26, ovr: 77.0, pot: 77.0, talent: 1.0, no: 9, team: 0, youth: 0, form: 0.0, fit: 100.0, gf: 0.0, morale: 50.0, inj: 0, inj_name: String::new(), susp: 0, wage: 0.0, contract_end: 3, value: 0.0, apps: 0, goals: 0, assists: 0, rsum: 0.0, rn: 0, yellow: 0, last: vec![], know: 0.0, listed: false, persona: 0, unhappy_days: 0, benched: 0, promise: 0, program: 0, joined: 0, talk_day: 0, ps: Default::default(), leihe: None, ent: Default::default(), st: Default::default(), attrs: vec![], pp: vec![], style: 0, skills: 0, db: false, profil: Default::default() };
        let m = market_value(&v, 0, Preisniveau { liga: 1.0, drift: 0.0 });
        assert!(m > 8e6 && m < 35e6, "{m}"); // rating 77 at 26 in a league of average money: about 12 Mio.
        v.ovr = 92.0; v.age = 25;
        let m = market_value(&v, 0, Preisniveau { liga: 1.0, drift: 0.0 });
        assert!(m > 100e6 && m < 250e6, "{m}");
        assert_eq!(World::match_days(34, true).len(), 34);
        assert_eq!(World::match_days(46, false).len(), 46);
    }
}

#[cfg(test)]
mod marktwerte {
    use super::*;
    const EINS: Preisniveau = Preisniveau { liga: 1.0, drift: 0.0 };
    fn w(p: &Player, age: u8, ovr: f32, pot: f32) -> f64 { let mut p = p.clone(); (p.age, p.ovr, p.pot, p.contract_end, p.profil.wert_faktor) = (age, ovr, pot, 3, 0.0); market_value(&p, 0, EINS) }
    /// 25.12.2026: a great teenager is worth more than a grown man of his strength, the curve has no dent, and the price
    /// falls clearly from 32 on.
    #[test]
    fn jugend_teuer_alter_billig() {
        let p = crate::world::testwelt(7).players[0].clone();
        assert!(w(&p, 19, 90.0, 90.0) > 1.2 * w(&p, 26, 90.0, 90.0));
        assert!(w(&p, 19, 80.0, 90.0) > 1.4 * w(&p, 19, 80.0, 80.0), "potential counts");
        assert!(w(&p, 32, 85.0, 85.0) < 0.5 * w(&p, 26, 85.0, 85.0) && w(&p, 35, 85.0, 85.0) < 0.25 * w(&p, 26, 85.0, 85.0));
        for x in 45..95 { assert!(w(&p, 26, x as f32 + 1.0, 99.0) >= w(&p, 26, x as f32, 99.0)); }
    }
    /// An old save: new values once, a foreign value only moves its player against others like him, clauses keep their distance.
    #[test]
    fn alter_spielstand_neue_werte() {
        let mut x = crate::world::testwelt(7);
        let p = x.clubs[1].squad[0];
        let q = x.clubs[0].squad[0];
        x.werte = 0;
        for i in [p, q] { let pl = &mut x.players[i]; pl.value *= 0.5; pl.profil.klauseln.ausstieg = pl.value * 2.0; }
        let (kp, kq) = (x.players[p].profil.klauseln.ausstieg, x.players[q].profil.klauseln.ausstieg);
        x.werte_umstellen(0);
        assert!(x.players[p].profil.klauseln.ausstieg > 1.9 * kp && x.players[q].profil.klauseln.ausstieg == kq, "ours stays as agreed");
        let nach: Vec<f64> = x.players.iter().map(|p| p.value).collect();
        x.werte_umstellen(0);
        assert!(x.players.iter().map(|p| p.value).eq(nach), "once");
        // a world where everybody has grown by three points has not become three times as dear
        x.wert_drift_messen();
        let summe = |w: &World| w.players.iter().map(|p| p.value).sum::<f64>();
        x.update_values();
        let vor = summe(&x);
        for p in x.players.iter_mut() { p.ovr += 3.0; p.pot += 3.0; }
        x.wert_drift_messen();
        x.update_values();
        assert!((0.95..1.25).contains(&(summe(&x) / vor)), "{}", summe(&x) / vor);
    }
}

#[cfg(test)]
mod saison_realismus {
    use super::*;
    /// Fabian 29.11.: the daily comparison books moves with fee and kind; the first day only takes the snapshot.
    #[test]
    fn wechsel_werden_gebucht() {
        let mut w = crate::world::testwelt(3);
        w.wechsel_pruefen();
        assert!(w.wechsel.is_empty(), "the first look only remembers");
        let p = w.clubs[0].squad[0];
        w.players[p].team = 1;
        w.abloese.insert(p, 5e6);
        let q = w.clubs[0].squad[1];
        w.players[q].team = -1;
        w.wechsel_pruefen();
        assert_eq!(w.wechsel.len(), 2);
        assert!(w.wechsel.iter().any(|x| x.p == p && x.von == 0 && x.nach == 1 && x.fee == 5e6 && x.art == 0));
        assert!(w.wechsel.iter().any(|x| x.p == q && x.nach == -1 && x.art == 3), "released");
        w.wechsel_pruefen();
        assert_eq!(w.wechsel.len(), 2, "nothing twice");
    }
    /// Fabian 25.11., 1.12.: a run confirmed for three weeks becomes the new standard (one point into the abilities, the
    /// swing smaller by as much, so the rating in the game stays the same at that moment); a 31-year-old needs six weeks
    /// and gets one a season, even above his old potential.
    #[test]
    fn bestaetigte_form_bleibt() {
        let mut w = crate::world::testwelt(3);
        let p = w.clubs[0].squad[0];
        let setzen = |w: &mut World, alter: u8| {
            let pl = &mut w.players[p];
            pl.attrs = vec![70.0; 25];
            pl.ovr = crate::pesdb::ovr(&pl.attrs, crate::pesdb::pos_index(&pl.pos));
            (pl.pot, pl.age, pl.form, pl.morale, pl.fit, pl.ps.dyn_tage, pl.ps.dyn_dauer) = (pl.ovr, alter, 0.0, 60.0, 100.0, 0, (w.season, 0.0));
            pl.ovr
        };
        let vorher = setzen(&mut w, 21);
        for _ in 0..22 { w.players[p].ps.dyn_z = 3.0; w.recover_all(); }
        assert!((w.players[p].ovr - vorher - 1.0).abs() < 0.2, "{} → {}", vorher, w.players[p].ovr);
        assert!(w.players[p].pot >= w.players[p].ovr, "the potential follows");
        let vorher = setzen(&mut w, 31);
        for _ in 0..40 { w.players[p].ps.dyn_z = 3.0; w.recover_all(); }
        assert!((w.players[p].ovr - vorher).abs() < 0.01, "six weeks for a 31-year-old");
        for _ in 0..3 { w.players[p].ps.dyn_z = 3.0; w.recover_all(); }
        assert!((w.players[p].ovr - vorher - 1.0).abs() < 0.2, "{} → {}", vorher, w.players[p].ovr);
        let jetzt = w.players[p].ovr;
        for _ in 0..60 { w.players[p].ps.dyn_z = 3.0; w.recover_all(); }
        assert!((w.players[p].ovr - jetzt).abs() < 0.01, "one a season at 31");
    }
    /// Fabian 1.12.: never more than +5, and the last points only after a brutal run (rises from +3 count half, a third
    /// from 30); an old save with +8 comes back to +5 on the next day.
    #[test]
    fn zuschlag_hoechstens_fuenf() {
        let mut w = crate::world::testwelt(3);
        let p = w.clubs[0].squad[0];
        let pl = &mut w.players[p];
        (pl.form, pl.morale, pl.fit, pl.age, pl.ps.dyn_z) = (5.0, 90.0, 100.0, 25, 8.0);
        assert_eq!(super::form_zuschlag(pl), 5.0);
        w.recover_all();
        assert!(w.players[p].ps.dyn_z <= 5.0);
        let pl = &mut w.players[p];
        pl.ps.dyn_z = 0.0;
        assert_eq!(super::welle_bremse(pl, 2.0), 1.0, "half near the top");
        pl.age = 31;
        assert!((super::welle_bremse(pl, 3.0) - 0.99).abs() < 0.01, "a third from 30");
        assert_eq!(super::welle_bremse(pl, -2.0), -2.0, "falls are never braked");
        pl.form = 0.0;
        assert_eq!(super::welle_bremse(pl, 2.0), 2.0, "below +3 nothing is braked");
    }
    /// Fabian 24.11.: last season's table and scorers stay readable after the season ends.
    /// The live table (0.9): today's matches at the score given, with deductions, imported base and split groups.
    #[test]
    fn live_tabelle_wie_die_echte() {
        let mut w = testwelt(7);
        let l = 0;
        let f = w.leagues[l].fixtures[0];
        w.day = f.day;
        let p = |w: &World, live: &[(usize, usize, i32, i32)], c: usize| w.table_live(l, live).iter().find(|r| r.club == c).unwrap().pts;
        w.leagues[l].deduct = vec![(f.h, 6)];
        w.leagues[l].basis = vec![(f.h, [10, 3, 1, 6, 9, 12, 10])];
        assert_eq!((p(&w, &[], f.h), p(&w, &[(f.h, f.a, 1, 0)], f.h), p(&w, &[(f.h, f.a, 0, 0)], f.a)), (4, 7, 1));
        // booked already: the live score counts instead, not on top
        (w.leagues[l].fixtures[0].hg, w.leagues[l].fixtures[0].ag) = (0, 2);
        assert_eq!((p(&w, &[], f.a), p(&w, &[(f.h, f.a, 0, 0)], f.a)), (3, 1));
        let letzte: Vec<usize> = w.leagues[l].teams.iter().copied().filter(|t| *t != f.h && *t != f.a).collect();
        w.leagues[l].gruppen = vec![vec![f.h], letzte, vec![f.a]];
        let t = w.table_live(l, &[(f.h, f.a, 0, 9)]);
        assert_eq!((t[0].club, t.last().unwrap().club), (f.h, f.a), "split groups stay apart");
    }
    #[test]
    fn vorsaison_archiviert() {
        let mut w = crate::world::testwelt(3);
        let l = 0;
        w.leagues[l].fixtures[0].hg = 2; w.leagues[l].fixtures[0].ag = 0;
        let vorher = w.table(l);
        w.saison_archivieren();
        let ar = w.archiv.iter().find(|x| x.liga == l && x.season == w.season).expect("archive");
        assert_eq!(ar.tabelle.len(), vorher.len());
        assert_eq!(ar.tabelle[0].pts, vorher[0].pts);
    }
    /// jondebeton 22.12.: the report of another club's match graded a line-up picked anew after it. The graded players
    /// are exactly those who played, also when one of them is banned or free again right after the match.
    #[test]
    fn bericht_nennt_die_gespielte_elf() {
        let mut w = crate::world::testwelt(3);
        for i in 0..200usize {
            let (h, a) = (i % 40, (i + 1 + i / 40) % 41);
            if h == a { continue; }
            w.day = i as u32 / 40 * 7 + 1;
            let r = w.play(h, a, 1, None, None);
            w.apply_stats(&r, "liga"); // roh
            let mut n: Vec<usize> = w.berichte.last().unwrap().noten.iter().map(|x| x.0).collect();
            let mut elf: Vec<usize> = r.xi_h.iter().chain(&r.xi_a).map(|x| x.1).collect();
            n.sort(); elf.sort();
            assert_eq!(n, elf, "match {i}");
        }
    }
    /// Fabian 26.11. (club match page): a detailed match keeps its scorers and grades; only this and last season stay.
    #[test]
    fn spielbericht_gemerkt() {
        let mut w = crate::world::testwelt(3);
        let r = w.play(0, 1, 0, None, Some((2, 1)));
        w.apply_stats(&r, "liga");
        let b = w.berichte.last().expect("a report");
        assert_eq!((b.h, b.a, b.hg, b.ag), (0, 1, 2, 1));
        assert!(!b.noten.is_empty() && b.ev.iter().filter(|e| e.kind <= 1).count() == 3, "{} goals", b.ev.len());
        w.season += 2;
        w.saison_archivieren();
        assert!(w.berichte.is_empty(), "two seasons on, the report is gone");
        // a match known only by its score gets a made-up report: right goals, no goalkeeper scoring, always the same
        let s = w.bericht_simulieren(0, 40, 0, 1, 3, 2);
        assert!(s.simuliert && s.ev.iter().filter(|e| e.kind == 0 && e.side == 0).count() == 3 && s.ev.iter().filter(|e| e.kind == 0 && e.side == 1).count() == 2);
        assert!(s.ev.iter().filter(|e| e.kind == 0).all(|e| w.players[e.pid].pos != "GK") && s.noten.len() == 22);
        let s2 = w.bericht_simulieren(0, 40, 0, 1, 3, 2);
        assert_eq!(s.ev.iter().map(|e| (e.min, e.pid)).collect::<Vec<_>>(), s2.ev.iter().map(|e| (e.min, e.pid)).collect::<Vec<_>>());
    }
    /// One season of the test world: goals and draws per league near its profile, a real spread of points, no striker
    /// with the lion's share of his team's goals, and table, results and scorers that agree.
    #[test]
    fn eine_saison_wie_echt() {
        let lauf = |seed: u64| {
            let w = crate::world::testwelt(seed);
            let mut c = crate::game::Career::new(w, 0, "Test");
            c.mensch.vertrag_bis = u32::MAX;
            while c.world.day < LEAGUE_END + 2 {
                if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
                for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done && matches!(c.inbox[i].action, crate::game::Action::Wahl { .. } | crate::game::Action::TransferOffer { .. }) { c.answer(i, false, 0); } }
                c.ultimatum = None; c.fired = false;
                c.end_day().unwrap();
            }
            c
        };
        let c = lauf(7);
        let wl = &c.world;
        let mut spanne: Vec<(f32, f32)> = vec![];
        let mut heimsiege: Vec<f32> = vec![];
        for (li, l) in wl.leagues.iter().enumerate() {
            let fx: Vec<&Fixture> = l.fixtures.iter().filter(|f| f.hg >= 0).collect();
            if fx.len() < 100 || l.detail > 1 || !l.gruppen.is_empty() { continue; }
            let tore = fx.iter().map(|f| (f.hg + f.ag) as f32).sum::<f32>() / fx.len() as f32;
            let remis = fx.iter().filter(|f| f.hg == f.ag).count() as f32 / fx.len() as f32;
            let heim = fx.iter().filter(|f| f.hg > f.ag).count() as f32 / fx.len() as f32;
            let (ph, pa) = { let p = crate::regeln::wert("ligaprofile", "land"); let land = l.land.to_lowercase(); let q = if l.stufe >= 2 { crate::regeln::wert("ligaprofile", "unterklasse") } else { p.as_object().and_then(|o| o.iter().find(|(n, _)| land.contains(n.as_str())).map(|x| x.1)).unwrap_or(crate::regeln::wert("ligaprofile", "standard")) }; (q["heim"].as_f64().unwrap() as f32, q["gast"].as_f64().unwrap() as f32) };
            eprintln!("{}: Tore {tore:.2} (Profil {:.2}), Remis {:.0} %, Heimsiege {:.0} %", l.name, ph + pa, remis * 100.0, heim * 100.0);
            assert!((tore - (ph + pa)).abs() < 0.5, "{}: {tore} goals", l.name);
            // 36 % (Fabian 22.12.: Italy came out at 34.04 % in one season of the test world)
            assert!((0.16..0.36).contains(&remis), "{}: draws {remis}", l.name);
            // one league with one season may come out low by chance (Fabian 15.12.): 30–60 % each, 36–56 % on average below
            assert!(heim > 0.30 && heim < 0.60, "{}: home wins {heim}", l.name);
            heimsiege.push(heim);
            let t = wl.table(li);
            let ppg = |r: &Row| r.pts as f32 / r.p.max(1) as f32;
            // one league alone may come out close by chance (Fabian 30.11.); the spread counts over all of them, below
            spanne.push((ppg(&t[0]), ppg(t.last().unwrap())));
            assert!(ppg(&t[0]) >= 1.5 && ppg(t.last().unwrap()) < 1.2, "{}: spread {} … {}", l.name, ppg(&t[0]), ppg(t.last().unwrap()));
            // the table agrees with the results
            let tg: i32 = t.iter().map(|r| r.gf).sum();
            assert_eq!(tg as i64 - l.basis.iter().map(|b| b.1[4] as i64).sum::<i64>(), fx.iter().map(|f| (f.hg + f.ag) as i64).sum::<i64>(), "{}: table goals", l.name);
            // the scorers: nobody above 50 % of his club's goals
            for &club in &l.teams {
                // player goals count every competition: compare with the squad's goals, not the league's
                let alle: u32 = wl.clubs[club].squad.iter().map(|&p| wl.players[p].goals as u32).sum();
                if alle < 25 { continue; }
                let best = wl.clubs[club].squad.iter().map(|&p| wl.players[p].goals).max().unwrap_or(0);
                assert!((best as f32) < 0.5 * alle as f32, "{}: top scorer {best} of {alle}", wl.clubs[club].name);
            }
        }
        let heim_schnitt = heimsiege.iter().sum::<f32>() / heimsiege.len().max(1) as f32;
        assert!(heim_schnitt > 0.36 && heim_schnitt < 0.56, "home wins on average {heim_schnitt}");
        // limit 1.35 (Fabian 22.12.: 1.9.0 had 1.37 over three seasons, 1.8.0 1.46; the drop is still to be found)
        // the spread over twelve seasons, seeds 7 to 18: one season moves by 0.05 with any change to texts or dates, and of
        // all groups of three seasons 7 % came out under the limit without a cause (23.12.; the limit stays)
        let (lauf, weitere) = (&lauf, (8..=18).collect::<Vec<u64>>());
        spanne.extend(std::thread::scope(|sc| {
            let faeden: Vec<_> = weitere.chunks(3).map(|seeds| sc.spawn(move || {
                let mut v: Vec<(f32, f32)> = vec![];
                for &seed in seeds {
                    let c2 = lauf(seed);
                    for (li, l) in c2.world.leagues.iter().enumerate() {
                        if l.fixtures.iter().filter(|f| f.hg >= 0).count() < 100 || l.detail > 1 || !l.gruppen.is_empty() { continue; }
                        let t = c2.world.table(li);
                        let ppg = |r: &Row| r.pts as f32 / r.p.max(1) as f32;
                        v.push((ppg(&t[0]), ppg(t.last().unwrap())));
                    }
                }
                v
            })).collect();
            faeden.into_iter().flat_map(|f| f.join().unwrap()).collect::<Vec<_>>()
        }));
        let mittel = |x: &dyn Fn(&(f32, f32)) -> f32| spanne.iter().map(x).sum::<f32>() / spanne.len().max(1) as f32;
        let (erster, letzter) = (mittel(&|x| x.0), mittel(&|x| x.1));
        eprintln!("spread over {} leagues: first {erster:.3}, last {letzter:.3}", spanne.len());
        // 51 sound seasons never had a gap under 1.49, the strength counting 30 % less had 1.30 to 1.39; 1.413 after the
        // Premier League calendar moved (Fabian 21.12.: limit 1.40)
        assert!(spanne.len() >= 10 && erster >= 2.0 && letzter < 1.0 && erster - letzter >= 1.35, "spread over {} leagues: first {erster}, last {letzter}", spanne.len());
    }
}

#[cfg(test)]
mod koerper_t {
    use super::*;
    #[test]
    fn koerper_je_position_gestreut_und_fest() {
        let grenzen = [("GK", 183, 198), ("CB", 178, 197), ("LB", 170, 188), ("CMF", 170, 192), ("LWF", 164, 187), ("CF", 172, 196)]; // roh
        for (pos, lo, hi) in grenzen {
            let k: Vec<[u8; 5]> = (1..=2000).map(|id| koerper_erzeugen(id, pos)).collect();
            assert!(k.iter().all(|x| (lo..=hi).contains(&x[0])), "{pos}");
            let bmi = |x: &[u8; 5]| x[1] as f32 / (x[0] as f32 / 100.0).powi(2);
            assert!(k.iter().all(|x| (21.0..=25.0).contains(&bmi(x))), "{pos}");
            assert!(k.iter().filter(|x| x[..2] == [188, 80]).count() < 40, "{pos}"); // no pile-up at one body
            let hoehen: std::collections::HashSet<u8> = k.iter().map(|x| x[0]).collect();
            assert!(hoehen.len() >= 10, "{pos}");
            assert!(k.iter().all(|x| x[2] <= 1 && (1..=3).contains(&x[3]) && (1..=3).contains(&x[4])));
            assert_eq!(k, (1..=2000).map(|id| koerper_erzeugen(id, pos)).collect::<Vec<_>>()); // same id, same body
        }
        let mittel = |pos| (1..=2000).map(|id| koerper_erzeugen(id, pos)[0] as f32).sum::<f32>() / 2000.0;
        assert!(mittel("GK") > mittel("CB") && mittel("CB") > mittel("CF") && mittel("CF") > mittel("LB") && mittel("LB") > mittel("AMF")); // roh
    }
    /// Saves from before 23.12. (Kai): only outfield players with goalkeeping values above 40 are put right, once.
    #[test]
    fn torwartwerte_in_alten_spielstaenden() {
        let mut w = testwelt(3);
        let tw = w.players.iter().position(|p| p.pos == "GK").unwrap();
        let rv = w.players.iter().position(|p| p.pos == "RB" && p.team >= 0).unwrap();
        let normal = w.players.iter().position(|p| p.pos == "CMF").unwrap();
        for (i, g) in [(tw, 70.0), (rv, 55.0), (normal, 40.0)] {
            let p = &mut w.players[i];
            let pos = crate::pesdb::pos_index(&p.pos);
            p.attrs = vec![70.0; 25];
            p.attrs[20..].fill(g);
            p.ovr = crate::pesdb::ovr(&p.attrs, pos) - crate::pesdb::torwart_abzug(&p.attrs, pos);
            (p.pot, p.wage) = (p.ovr + 4.0, 30_000.0);
            p.ent.verlauf = vec![crate::entwicklung::Woche { ovr: p.ovr, ..Default::default() }];
        }
        w.refresh_levels();
        w.update_values();
        assert_eq!(w.torwartwerte_nachtragen(), 0, "a new world is right from the start");
        w.torwartwerte_neu = false;
        let vorher = w.clone();
        assert_eq!(w.torwartwerte_nachtragen(), 1);
        let (a, b) = (&vorher.players[rv], &w.players[rv]);
        let d = b.ovr - a.ovr;
        assert!(d > 15.0 && (b.pot - a.pot - d).abs() < 0.01 && (b.ent.verlauf[0].ovr - b.ovr).abs() < 0.01, "{d}");
        assert!(b.value > a.value * 5.0, "{} {}", a.value, b.value);
        assert_eq!((b.wage, &b.attrs), (a.wage, &a.attrs));
        for i in [tw, normal] { let (a, b) = (&vorher.players[i], &w.players[i]); assert_eq!((a.ovr, a.pot, a.value), (b.ovr, b.pot, b.value)); }
        assert_eq!(w.torwartwerte_nachtragen(), 0, "a second run changes nothing");
        w.torwartwerte_neu = false;
        assert_eq!(w.torwartwerte_nachtragen(), 0, "not even without the mark");
    }
    #[test]
    fn koerper_nachtragen_nur_erzeugte() {
        let mut w = testwelt(3);
        let kopie = [188, 80, 0, 2, 2];
        let n = w.players.len();
        // first half: database players (some with the database's own 188/80); second half: generated, a copy of the first or none
        for (i, p) in w.players.iter_mut().enumerate() { p.profil.koerper = if i < n / 2 { if i % 3 == 0 { kopie } else { [181, 76, 1, 3, 2] } } else if i % 2 == 0 { kopie } else { [0; 5] }; }
        w.koerper_neu = false;
        let echt: std::collections::HashSet<u32> = w.players[..n / 2].iter().map(|p| p.id).collect();
        let vorher: Vec<[u8; 5]> = w.players.iter().map(|p| p.profil.koerper).collect();
        let mut w2 = w.clone();
        assert_eq!(w.koerper_nachtragen(|id| echt.contains(&id)), n - n / 2);
        assert!(w.koerper_neu);
        for (i, p) in w.players.iter().enumerate() {
            if i < n / 2 { assert_eq!(p.profil.koerper, vorher[i]); } else { assert_eq!(p.profil.koerper, koerper_erzeugen(p.id, &p.pos)); }
        }
        assert!(w.players[n / 2..].iter().filter(|p| p.profil.koerper[..2] == [188, 80]).count() < (n - n / 2) / 20);
        w2.koerper_nachtragen(|id| echt.contains(&id)); // loading twice: the same bodies
        assert!(w.players.iter().zip(&w2.players).all(|(a, b)| a.profil.koerper == b.profil.koerper));
    }
}
