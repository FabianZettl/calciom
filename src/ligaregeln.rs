//! League rules from daten/ligaregeln.toml (a ligaregeln.toml in the career folder wins): promotion and relegation,
//! play-offs, relegation ties, playouts, split seasons, rounds, second-team limits and the European places.
//! Country: [[land]] by pes_land (= fl26world country=), else by Competition.bin key (schluessel), else the country of
//! the league below, else the country name. League: [[land.liga]] by schluessel, else by stufe. Missing → [standard].
use crate::game::Career;
use crate::world::{Fixture, Row, World};
use serde::Deserialize;
use std::sync::{Arc, OnceLock};

#[derive(Deserialize, Default, Clone, Debug)]
pub struct Datei { #[serde(default)] pub standard: Standard, #[serde(default)] pub uefa: Uefa, #[serde(default)] pub land: Vec<Land> }
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Standard { #[serde(flatten)] pub wechsel: WechselDatei, #[serde(flatten)] pub finanz: FinanzDatei, pub meldeschluss: Option<[String; 2]>, #[serde(default)] pub absteiger_nach_vereinen: Vec<Groesse>, pub runden: Option<usize>, #[serde(default)] pub gleichstand: Vec<String>, #[serde(default)] pub zweite_mannschaften: Zweite }
/// Substitution rules in the file ([standard], [uefa], [[land.liga]]); what a league leaves out comes from [standard].
#[derive(Deserialize, Default, Clone, Debug)]
pub struct WechselDatei { pub wechsel: Option<u8>, pub wechsel_verlaengerung: Option<u8>, pub wechselfenster: Option<u8>, pub bank: Option<u8> }
/// Money rules in the file ([standard], [uefa], [[land.liga]]), see ffp.rs; what a league leaves out comes from [standard].
#[derive(Deserialize, Default, Clone, Debug)]
pub struct FinanzDatei { pub verlustgrenze: Option<f64>, pub kaderkosten: Option<f64>, pub kaderkosten_sperre: Option<bool>, pub gehaltsquote: Option<f64>, pub gehaltsdeckel: Option<f64>, pub deckel_ausnahmen: Option<usize>, pub tv_spreizung: Option<f64> }
/// The rules of one match: substitutions in 90 minutes, one more in extra time, stoppages for them (half-time is free), bench size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WechselRegel { pub max: u8, pub verlaengerung: u8, pub fenster: u8, pub bank: u8 }
impl WechselRegel {
    /// May `side` still substitute at minute `m`? Same minute = same stoppage, the break (45) uses none.
    pub fn fenster_frei(&self, events: &[crate::world::MatchEvent], side: u8, m: u8) -> bool {
        let t: std::collections::HashSet<u8> = events.iter().filter(|e| e.side == side && e.kind == 5 && e.min <= m && e.min != 45).map(|e| e.min).collect();
        m == 45 || t.contains(&m) || t.len() < self.fenster as usize
    }
}
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Groesse { pub ab_vereine: usize, pub absteiger: usize }
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Zweite { pub erlaubt: Option<bool>, pub hoechste_stufe: Option<u8>, #[serde(default)] pub erkennung: Vec<String> }
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Uefa { #[serde(flatten)] pub wechsel: WechselDatei, #[serde(flatten)] pub finanz: FinanzDatei, pub liste_fremde: Option<usize>, #[serde(default)] pub leistungsplaetze_eps: usize, #[serde(default)] pub meisterweg: Vec<f32> }
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Land {
    #[serde(default)] pub code: String,
    #[serde(default)] pub name: String,
    #[serde(default)] pub pes_land: u32,
    #[serde(default)] pub verband: String,
    pub zweite_mannschaften: Option<Zweite>,
    pub europa: Option<Plaetze>,
    pub kontinental: Option<Plaetze>,
    #[serde(default)] pub liga: Vec<Liga>,
}
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Plaetze { #[serde(default)] pub plaetze: Vec<Platz> }
#[derive(Deserialize, Clone, Debug)]
pub struct Platz { pub wettbewerb: String, pub plaetze: Vec<Ort>, #[serde(default)] pub phase: String }
impl Platz {
    /// The round these places enter: 0 league phase, 1 play-off, 2… the qualifying rounds from the third to the first.
    pub fn runde(&self) -> u8 { ["ligaphase", "playoff", "quali_3", "quali_2", "quali_1"].iter().position(|x| *x == self.phase).unwrap_or(0) as u8 } // roh
    /// The places in words, one line each: (competition, "Place 4", "Third qualifying round").
    pub fn zeilen(&self) -> Vec<(usize, String, String)> {
        use crate::inhalt::t;
        let (k, r) = (self.stufe(), self.runde());
        let runde = if r == 0 { t("ui.pages.ligaphase").to_string() } else { crate::cups::stage_name(crate::cups::Q_STUFE + 4 - r, k as u8 + 1) };
        self.plaetze.iter().map(|o| (k, match o {
            Ort::Platz(1) => t("ui.uefa.meister").to_string(),
            Ort::Platz(n) => crate::tf!("ui.uefa.platz", n),
            Ort::Pokal(s) => t(if s == "ligapokal" { "ui.uefa.ligapokal" } else { "ui.uefa.pokal" }).to_string(),
        }, runde.clone())).collect()
    }
    /// 0 Champions League, 1 Europa League, 2 Conference League.
    pub fn stufe(&self) -> usize { [crate::id("cl"), crate::id("el"), crate::id("uecl")].iter().position(|w| *w == self.wettbewerb).unwrap_or(2) }
}
/// A club's way into a UEFA competition: the round it enters (0 = league phase) and whether it is a champion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zugang { pub club: usize, pub phase: u8, pub meister: bool }
/// A place: a table position, or "pokal" / "ligapokal".
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Ort { Platz(usize), Pokal(String) }
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Liga {
    pub stufe: u8,
    #[serde(default)] pub name: String,
    /// From a pack for one world (regeln/ligaregeln_welt.toml): this entry is for the world's league of this name only.
    #[serde(default)] pub welt_name: String,
    pub schluessel: Option<String>,
    pub vereine: Option<usize>,
    pub staffeln: Option<usize>,
    pub runden: Option<usize>,
    pub aufsteiger_direkt: Option<usize>,
    pub absteiger_direkt: Option<usize>,
    pub sicher: Option<bool>,
    #[serde(flatten)] pub wechsel: WechselDatei,
    /// Bans for yellow cards (sperren.rs).
    pub gelb: Option<crate::sperren::Gelb>,
    #[serde(flatten)] pub finanz: FinanzDatei,
    /// Squad rules (kaderliste.rs) and the registration deadlines [summer, winter] as month-day.
    pub kader: Option<Kader>,
    pub meldeschluss: Option<[String; 2]>,
    /// Order of clubs level on points (diff, tore, siege, direkt_punkte, direkt_diff, direkt_tore).
    pub gleichstand: Option<Vec<String>>,
    pub playoffs: Option<Playoffs>,
    pub relegation: Option<Relegation>,
    pub playout: Option<Playout>,
    pub split: Option<Split>,
    /// Several tournaments in one season, the fixed groups of clubs they use, derby partners meeting once more, the
    /// annual table as a title of its own, and who goes down: "" the bottom of the table, "schnitt" / "schnitt_tabelle"
    /// by the points per match over three seasons (turniere.rs). `split` stays for saves in the middle of a season.
    #[serde(default)] pub turnier: Vec<crate::turniere::TurnierRegel>,
    #[serde(default)] pub einteilung: Vec<crate::turniere::Einteilung>,
    #[serde(default)] pub derbys: Vec<[String; 2]>,
    #[serde(default)] pub jahresmeister: bool,
    #[serde(default)] pub abstieg: String,
    /// Italy's Serie A: level on points for the title or the last safe place, a decider is played.
    #[serde(default)] pub entscheidungsspiel: bool,
    /// Groups whose champions don't all go up the same way (Regionalliga): "direkt", or "reihum" when `direktaufstieg_reihum`
    /// ("2026/27" = "Nordost") names the group for the season; the other champions play for the places left.
    #[serde(default)] pub staffel: Vec<Staffel>,
    #[serde(default)] pub direktaufstieg_reihum: std::collections::BTreeMap<String, String>,
}
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Staffel { pub name: String, #[serde(default)] pub aufstieg: String }
impl Liga {
    /// Does this group's champion go up without a promotion tie in the season starting in `jahr`?
    fn meister_direkt(&self, gruppe: &str, jahr: i32) -> bool {
        let Some(s) = self.staffel.iter().find(|s| s.name == gruppe) else { return false };
        if s.aufstieg != crate::id("reihum") { return s.aufstieg == crate::id("direkt"); }
        let plan: std::collections::BTreeMap<i32, &str> = self.direktaufstieg_reihum.iter().filter_map(|(k, v)| Some((k.get(..4)?.parse().ok()?, v.as_str()))).collect();
        // after the last season named the turns go on in the same order
        let runde = plan.values().collect::<std::collections::BTreeSet<_>>().len() as i32;
        let Some(&letztes) = plan.keys().next_back() else { return false };
        let j = if jahr > letztes { letztes - (runde - 1) + (jahr - letztes - 1) % runde } else { jahr };
        plan.get(&j).is_some_and(|v| gruppe.rsplit(' ').next() == Some(*v))
    }
}
/// Squad rules of a league; what is missing is no limit (the fields are explained in the file under [standard]).
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Kader {
    pub liste: Option<usize>, pub frei_bis: u8, pub fremde_max: Option<usize>, pub eigen_min: Option<usize>, pub eigen_nationen: Vec<u16>,
    pub nicht_eu_max: Option<usize>, pub nicht_eu_auch: Vec<u16>, pub nicht_eu_neu: Option<usize>, pub akp: bool, pub einbuergerung: u32,
    pub auslaender_max: Option<usize>, pub auslaender_aeltere: Option<usize>, pub aeltere_ab: u8, pub sicher: bool,
}
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Playoffs { #[serde(default)] pub plaetze: Vec<usize>, #[serde(default)] pub aufsteiger: usize, #[serde(default)] pub format: String, pub ziel: Option<String>,
    /// The rounds one by one; empty: `format` says it (ko_runde).
    #[serde(default)] pub runden: Vec<PoRunde>,
    /// The club on the relegation place above plays in the bracket itself, as the best placed one (Scotland, Eredivisie).
    #[serde(default)] pub mit_oberem: bool,
    /// More points than this between the first two places: no play-off, the first goes straight up (Serie B: 14).
    pub abstand_max: Option<i32> }
/// One round of a play-off. The lowest placed clubs start, `neu` more (always the lowest left) come in with every round;
/// the best meets the worst, an odd number gives the best a bye.
#[derive(serde::Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct PoRunde {
    pub neu: usize,
    /// "hin_rueck" (the better placed at home second), "heim" (one match at the better placed), "neutral" (one match)
    pub spiel: String,
    /// level: "" extra time and penalties, "besser" the better placed goes through at once, "vl_besser" after extra time,
    /// "elfmeter" penalties without extra time, "punkte" as "besser" unless both ended the league level on points
    pub remis: String,
}
impl PoRunde {
    /// Days the round takes ("gruppen": two groups of four, home and away).
    pub fn tage(&self) -> usize { match self.spiel.as_str() { "hin_rueck" => 2, "gruppen" => 6, _ => 1 } } // roh
    /// CupFx::remis of its ties.
    pub fn remis_code(&self) -> u8 { remis_code(&self.remis) }
}
fn remis_code(s: &str) -> u8 { match s { "besser" | "punkte" => 1, "vl_besser" => 2, "elfmeter" => 3, _ => 0 } } // roh
/// How a tie is played (duell_mit): two legs, or one match at the better placed club or on neutral ground, with the
/// round it belongs to (cup stage, None: by the number of the round) and who goes through when it ends level.
#[derive(Clone, Copy, Default)]
struct Spielart { einzel: Option<bool>, stufe: Option<u8>, remis: u8 }
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Relegation { pub platz: usize, #[serde(default)] pub gegen: String, #[serde(default)] pub format: String, #[serde(default)] pub anzahl: Option<usize> }
impl Relegation {
    /// The places playing a relegation tie (anzahl: several in a row, Ukraine 13 and 14, Discord 07.12.).
    pub fn plaetze(&self) -> std::ops::Range<usize> { self.platz..self.platz + self.anzahl.unwrap_or(1).max(1) }
}
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Playout { #[serde(default)] pub plaetze: Vec<usize>, #[serde(default)] pub absteiger: usize, #[serde(default)] pub format: String,
    /// More points than this between the two: no tie, the lower one goes down (Serie B 4, Serie C 8). `remis` as in PoRunde.
    pub abstand_max: Option<i32>, #[serde(default)] pub remis: String }
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Split {
    pub nach_spieltagen: usize, #[serde(default)] pub gruppen: Vec<Gruppe>, #[serde(default)] pub punkte: String,
    /// Round robins each group plays after the split (default 2; Scotland 1: five more matches, ewankirky 22.12.).
    #[serde(default)] pub durchgaenge: Option<usize>,
}
impl Split {
    fn durchgaenge_in(&self, g: &Gruppe) -> usize { g.durchgaenge.or(self.durchgaenge).unwrap_or(2) }
    fn danach(&self, g: &Gruppe, n: usize) -> usize { self.durchgaenge_in(g) * runden_je_durchgang(n) }
}
#[derive(Deserialize, Default, Clone, Debug)]
pub struct Gruppe { #[serde(default)] pub name: String, pub plaetze: [usize; 2],
    /// A knock-out over two legs instead of league rounds (Czechia, places 7 to 10).
    #[serde(default)] pub ko: bool,
    /// Round robins and points of this group where they differ from the split's (Israel's lower group plays one; the
    /// Greek places 5 to 8 carry half their points).
    #[serde(default)] pub durchgaenge: Option<usize>, #[serde(default)] pub punkte: String }

/// The rules of one league, with the standard filled in.
#[derive(Clone, Debug, Default)]
pub struct Regel {
    pub auf: usize,
    pub ab: usize,
    pub runden: usize,
    pub playoffs: Option<Playoffs>,
    pub relegation: Option<Relegation>,
    pub playout: Option<Playout>,
    pub split: Option<Split>,
    /// false: estimated in the file, or no entry at all (standard rules) → "Regel geschätzt".
    pub sicher: bool,
    pub aus_datei: bool,
    /// The file's club count, only to compare with the world.
    pub vereine: Option<usize>,
}

/// One move at the season end: `ab` goes from `oben` down to `ziel` (its regional group), `auf` from `unten` up; `grund` direkt, Play-off, Relegation, Playout.
#[derive(Clone, Debug)]
pub struct Wechsel { pub ab: usize, pub auf: usize, pub oben: usize, pub unten: usize, pub grund: &'static str, pub ziel: usize, pub geschaetzt: bool }

/// A club name for the region lists: without club words (FC, SV …) and without year numbers.
fn name_ohne_zahlen(n: &str) -> String { crate::farm::kern(n).split(' ').filter(|w| !w.chars().all(|c| c.is_ascii_digit())).collect::<Vec<_>>().join(" ") }
/// A tie not decided yet (while planning the decision matches).
pub const OFFEN: usize = usize::MAX;

/// assets/regionen.json (a copy in the data folder adds to it): regional group name → clubs of that region.
pub fn regionen() -> &'static Vec<(String, Vec<String>)> {
    static R: OnceLock<Vec<(String, Vec<String>)>> = OnceLock::new();
    R.get_or_init(|| {
        let mut v: Vec<(String, Vec<String>)> = vec![];
        let mut lesen = |t: &str| if let Ok(j) = serde_json::from_str::<serde_json::Value>(t) { if let Some(o) = j["staffeln"].as_object() { for (k, w) in o {
            let namen: Vec<String> = w.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            match v.iter_mut().find(|x| &x.0 == k) { Some(x) => x.1.extend(namen), None => v.push((k.clone(), namen)) }
        } } };
        lesen(include_str!("../assets/regionen.json"));
        if !cfg!(test) { if let Ok(t) = std::fs::read_to_string(crate::game::save_dir().join(crate::id("../regionen.json"))) { lesen(&t); } }
        v
    })
}
pub fn eingebaut() -> Arc<Datei> {
    static D: OnceLock<Arc<Datei>> = OnceLock::new();
    D.get_or_init(|| Arc::new(mit_paket(include_str!("../daten/ligaregeln.toml")).unwrap_or_else(|e| panic!("daten/ligaregeln.toml: {e}")))).clone() // roh
}
/// The rules with a pack's additions for one world (regeln/ligaregeln_welt.toml, e.g. liga-regeln-gigapack).
fn mit_paket(text: &str) -> Result<Datei, toml::de::Error> {
    let mut d: toml::Value = toml::from_str(text)?;
    if let Some(p) = crate::pakete::echt("regeln/ligaregeln_welt.toml") { paket_anwenden(&mut d, &p); }
    d.try_into()
}
/// Each [[liga]] of the pack names its country (land = [[land]] name) and tier; its fields go over the file's league
/// of that tier (the rest, such as squad rules, stays). With welt_name it becomes an entry of its own for the world's
/// league of that name (several leagues on one tier: Regionalliga Nord, Bayern …). A pack that doesn't read changes nothing.
fn paket_anwenden(d: &mut toml::Value, paket: &str) {
    let Ok(p) = toml::from_str::<toml::Value>(paket) else { return };
    let Some(laender) = d.get_mut(crate::id("land")).and_then(|x| x.as_array_mut()) else { return };
    for e in p.get("liga").and_then(|x| x.as_array()).into_iter().flatten() {
        let (Some(land), Some(stufe), Some(felder)) = (e.get("land").and_then(|x| x.as_str()), e.get("stufe").and_then(|x| x.as_integer()), e.as_table()) else { continue };
        let Some(ligen) = laender.iter_mut().find(|x| x.get("name").and_then(|n| n.as_str()) == Some(land)).and_then(|x| x.as_table_mut())
            .and_then(|t| t.entry("liga").or_insert(toml::Value::Array(vec![])).as_array_mut()) else { continue };
        let basis = ligen.iter().position(|g| g.get("stufe").and_then(|s| s.as_integer()) == Some(stufe) && g.get("welt_name").is_none());
        let mut neu = basis.map(|i| ligen[i].clone()).unwrap_or_else(|| toml::Value::Table(Default::default()));
        let Some(t) = neu.as_table_mut() else { continue };
        for (k, v) in felder.iter().filter(|(k, _)| k.as_str() != "land") { t.insert(k.clone(), v.clone()); }
        match (felder.contains_key("welt_name"), basis) { (false, Some(i)) => ligen[i] = neu, _ => ligen.insert(0, neu) }
    }
}
/// The career folder's ligaregeln.toml if there is one and it reads, else the built-in file (with the error).
pub fn laden(karriere: &std::path::Path) -> (Arc<Datei>, Option<String>) {
    let p = karriere.join("ligaregeln.toml");
    let Ok(t) = std::fs::read_to_string(&p) else { return (eingebaut(), None) };
    match mit_paket(&t) { Ok(d) => (Arc::new(d), None), Err(e) => (eingebaut(), Some(format!("{}: {e}", p.display()))) }
}

impl World {
    /// Has this world a league below `l` (else nobody goes down, and no relegation tie is played)?
    pub fn hat_unter(&self, l: usize) -> bool { self.unter(l).next().is_some() }
    fn unter(&self, l: usize) -> impl Iterator<Item = usize> + '_ {
        let k = self.leagues[l].key.clone();
        (0..self.leagues.len()).filter(move |&u| self.leagues[u].ueber.as_deref() == Some(k.as_str()))
    }
    pub fn ueber_index(&self, l: usize) -> Option<usize> { let k = self.leagues[l].ueber.as_deref()?; self.leagues.iter().position(|o| o.key == k) }
    /// Tier of a league; a base league without its own line is one above the league below it.
    pub fn stufe_von(&self, l: usize) -> u8 {
        let s = self.leagues[l].stufe;
        if s > 0 { return s; }
        self.unter(l).map(|u| self.leagues[u].stufe).find(|&s| s > 1).map_or(0, |s| s - 1)
    }
    pub fn regel_land(&self, l: usize) -> Option<&Land> {
        let (d, lg) = (&*self.ligaregeln, &self.leagues[l]);
        let nr = if lg.land_nr != 0 { lg.land_nr } else { self.unter(l).map(|u| self.leagues[u].land_nr).find(|&n| n != 0).unwrap_or(0) };
        d.land.iter().find(|x| nr != 0 && x.pes_land == nr)
            .or_else(|| d.land.iter().find(|x| x.liga.iter().any(|g| g.schluessel.as_deref() == Some(lg.key.as_str()))))
            .or_else(|| d.land.iter().find(|x| !lg.land.is_empty() && x.name == lg.land))
    }
    pub fn regel_liga(&self, l: usize) -> Option<&Liga> {
        let land = self.regel_land(l)?;
        let key = self.leagues[l].key.as_str();
        let st = self.stufe_von(l);
        land.liga.iter().find(|g| !g.welt_name.is_empty() && g.welt_name == self.leagues[l].name).or_else(|| land.liga.iter().find(|g| g.schluessel.as_deref() == Some(key) && g.welt_name.is_empty())).or_else(|| land.liga.iter().find(|g| st > 0 && g.stufe == st && g.welt_name.is_empty()))
    }
    /// Direct relegations: the file, else by size ([standard]); a league with nothing below relegates nobody.
    pub fn ab_von(&self, l: usize) -> usize {
        if self.unter(l).next().is_none() { return 0; }
        let n = self.leagues[l].teams.len();
        self.regel_liga(l).and_then(|g| g.absteiger_direkt)
            .unwrap_or_else(|| self.ligaregeln.standard.absteiger_nach_vereinen.iter().find(|s| n >= s.ab_vereine).map_or(0, |s| s.absteiger))
    }
    /// The criteria for clubs level on points in this league (0.9); empty = goal difference, goals, as before.
    pub fn gleichstand(&self, l: usize) -> &[String] {
        if self.gleichstand_einfach { return &[]; }
        self.regel_liga(l).and_then(|g| g.gleichstand.as_deref()).unwrap_or(&self.ligaregeln.standard.gleichstand)
    }
    /// Sorts rows level on everything before `krit`. Head-to-head counts between the clubs level when its first
    /// criterion comes up (`direkt`), and only once all their matches against each other are played.
    /// shortcut: away goals and fair play are not built.
    fn gleichstand_ordnen(&self, rows: &mut [Row], krit: &[String], fx: &[(usize, usize, i32, i32)], direkt: Option<Vec<usize>>) {
        if rows.len() < 2 { return; }
        let Some(k) = krit.first() else { rows.sort_by_key(|r| self.clubs[r.club].id); return };
        let satz = k.starts_with(crate::id("direkt")).then(|| direkt.unwrap_or_else(|| rows.iter().map(|r| r.club).collect()));
        let wert = |r: &Row| -> i32 {
            let Some(satz) = &satz else { return match k.as_str() { "diff" => r.gf - r.ga, "tore" => r.gf, "siege" => r.w as i32, _ => 0 } }; // roh
            fx.iter().filter(|f| satz.contains(&f.0) && satz.contains(&f.1) && (f.0 == r.club || f.1 == r.club)).map(|f| {
                let (g, gg) = if f.0 == r.club { (f.2, f.3) } else { (f.3, f.2) };
                match k.as_str() { "direkt_punkte" => if g > gg { 3 } else { (g == gg) as i32 }, "direkt_diff" => g - gg, _ => g }
            }).sum()
        };
        let offen = satz.as_ref().is_some_and(|s| fx.iter().any(|f| f.2 < 0 && s.contains(&f.0) && s.contains(&f.1)) || s.iter().any(|a| s.iter().any(|b| a < b && !fx.iter().any(|f| (f.0, f.1) == (*a, *b) || (f.0, f.1) == (*b, *a)))));
        if offen { return self.gleichstand_ordnen(rows, &krit[1..], fx, satz); }
        let mut paare: Vec<(i32, Row)> = rows.iter().map(|r| (wert(r), r.clone())).collect();
        paare.sort_by_key(|x| std::cmp::Reverse(x.0));
        let mut von = 0;
        for i in 1..=paare.len() {
            if i < paare.len() && paare[i].0 == paare[von].0 { continue; }
            for j in von..i { rows[j] = paare[j].1.clone(); }
            self.gleichstand_ordnen(&mut rows[von..i], &krit[1..], fx, satz.clone());
            von = i;
        }
    }
    /// The table in order: points, then the league's criteria for clubs level on points.
    pub fn tabelle_ordnen(&self, l: usize, rows: &mut [Row], fx: &[(usize, usize, i32, i32)]) {
        let krit = self.gleichstand(l);
        rows.sort_by(|a, b| (b.pts, b.gf - b.ga, b.gf, self.clubs[a.club].id as i32 * -1).cmp(&(a.pts, a.gf - a.ga, a.gf, self.clubs[b.club].id as i32 * -1)));
        // an imported table base hides the matches behind it: no head-to-head this season
        let krit: Vec<String> = krit.iter().filter(|k| self.leagues[l].basis.is_empty() || !k.starts_with(crate::id("direkt"))).cloned().collect();
        if krit.is_empty() { return; }
        let mut von = 0;
        for i in 1..=rows.len() {
            if i < rows.len() && rows[i].pts == rows[von].pts { continue; }
            if rows[von].p > 0 { self.gleichstand_ordnen(&mut rows[von..i], &krit, fx, None); }
            von = i;
        }
    }
    /// Substitution rules of a match at club `h`: its league; in a cup the country's top league, in the European cups [uefa]
    /// (the UEFA Super Cup too); a national cup or supercup may have values of its own.
    /// shortcut: friendlies (kind 6) follow the league; change when friendlies get rules of their own.
    pub fn wechsel_regel(&self, cup: Option<usize>, h: usize) -> WechselRegel {
        let std = &self.ligaregeln.standard.wechsel;
        let kind = cup.map(|ci| self.cups[ci].kind);
        let sc = cup.map(|ci| &self.cups[ci]).filter(|c| c.ist_supercup());
        let mut e = if matches!(kind, Some(1..=3)) || sc.is_some_and(|c| c.ist_uefa_supercup()) { self.ligaregeln.uefa.wechsel.clone() } else {
            let mut l = self.clubs[h].league;
            if kind == Some(0) { for _ in 0..12 { match self.leagues.get(l).and_then(|_| self.ueber_index(l)) { Some(u) => l = u, None => break } } }
            self.leagues.get(l).and_then(|_| self.regel_liga(l)).map(|g| g.wechsel.clone()).unwrap_or_default()
        };
        let w = |a: Option<u8>, b: Option<u8>, sonst: u8| a.or(b).unwrap_or(sonst);
        // a national cup with a bench of its own
        if let Some(b) = cup.filter(|_| kind == Some(0)).and_then(|ci| crate::pokalregeln::regel_von(&self.cups[ci])).and_then(|r| r.bank) { e.bank = Some(b); }
        if let Some(r) = sc.and_then(|c| crate::cups::supercup_wechsel(&c.country)) {
            e = WechselDatei { wechsel: r.wechsel.or(e.wechsel), wechsel_verlaengerung: r.wechsel_verlaengerung.or(e.wechsel_verlaengerung), wechselfenster: r.wechselfenster.or(e.wechselfenster), bank: r.bank.or(e.bank) };
        }
        WechselRegel { max: w(e.wechsel, std.wechsel, 5), verlaengerung: w(e.wechsel_verlaengerung, std.wechsel_verlaengerung, 1),
            fenster: w(e.wechselfenster, std.wechselfenster, 3), bank: w(e.bank, std.bank, 9) }
    }
    /// Money rules of a league, with the standard filled in.
    pub fn finanz(&self, l: usize) -> FinanzDatei {
        let s = &self.ligaregeln.standard.finanz;
        let g = self.leagues.get(l).and_then(|_| self.regel_liga(l)).map(|g| g.finanz.clone()).unwrap_or_default();
        FinanzDatei { verlustgrenze: g.verlustgrenze.or(s.verlustgrenze), kaderkosten: g.kaderkosten.or(s.kaderkosten), kaderkosten_sperre: g.kaderkosten_sperre.or(s.kaderkosten_sperre), gehaltsquote: g.gehaltsquote.or(s.gehaltsquote),
            gehaltsdeckel: g.gehaltsdeckel.or(s.gehaltsdeckel), deckel_ausnahmen: g.deckel_ausnahmen.or(s.deckel_ausnahmen), tv_spreizung: g.tv_spreizung.or(s.tv_spreizung) }
    }
    pub fn regel(&self, l: usize) -> Regel {
        let g = self.regel_liga(l);
        let auf = g.and_then(|g| g.aufsteiger_direkt).unwrap_or_else(|| self.ueber_index(l).map_or(0, |u| self.ab_von(u)));
        let runden = g.and_then(|g| g.runden).or(self.ligaregeln.standard.runden).unwrap_or(2).max(1);
        Regel {
            auf, ab: self.ab_von(l), runden,
            playoffs: g.and_then(|g| g.playoffs.clone()), relegation: g.and_then(|g| g.relegation.clone()), playout: g.and_then(|g| g.playout.clone()), split: g.and_then(|g| g.split.clone()),
            sicher: g.and_then(|g| g.sicher).unwrap_or(false), aus_datei: g.is_some(), vereine: g.and_then(|g| g.vereine),
        }
    }
    /// The highest tier a second team of this league may reach (0: none, not in the league system).
    pub fn zweite_hoechste_stufe(&self, l: usize) -> u8 {
        let s = &self.ligaregeln.standard.zweite_mannschaften;
        let z = self.regel_land(l).and_then(|x| x.zweite_mannschaften.as_ref());
        if !z.and_then(|z| z.erlaubt).or(s.erlaubt).unwrap_or(true) { return 0; }
        z.and_then(|z| z.hoechste_stufe).or(s.hoechste_stufe).unwrap_or(0)
    }
    /// Name parts that mark a second team: "Jong " is a prefix, everything else a suffix (" II", " B", " U23").
    pub fn zweite_namensteile(&self) -> Vec<(bool, String)> {
        self.ligaregeln.standard.zweite_mannschaften.erkennung.iter().map(|e| if e.ends_with(' ') { (true, e.clone()) } else { (false, format!(" {}", e.trim_start())) }).collect()
    }

    /// The split of a league when its groups cover every club: the last group reaches the end of the table (a world
    /// with more or fewer clubs than the file). Title rounds of only the best (Liguilla, Apertura/Clausura) don't
    /// cover everyone and are left out: those leagues play their normal schedule.
    pub fn split_fuer(&self, l: usize) -> Option<Split> {
        let r = self.regel(l);
        let mut s = r.split?;
        let n = self.leagues[l].teams.len();
        let ende = s.gruppen.last()?.plaetze[1];
        if ende == r.vereine.unwrap_or(n) || ende > n { s.gruppen.last_mut()?.plaetze[1] = n; }
        // whole round robins before the split stay whole with another club count (Gigapack: Belgium 18 instead of 16
        // played 30 of 34 rounds, Bulgaria 14 instead of 16 a third round of four days); the file may count an odd league's
        // round robin in matches per club (Egypt, 21 clubs: 20)
        let v = r.vereine.unwrap_or(n);
        if let Some(k) = [runden_je_durchgang(v), v.saturating_sub(1)].into_iter().find(|&x| x > 0 && s.nach_spieltagen % x == 0) { s.nach_spieltagen = s.nach_spieltagen / k * runden_je_durchgang(n); }
        let mut bis = 0;
        for g in &s.gruppen { if g.plaetze[0] != bis + 1 || g.plaetze[1] < g.plaetze[0] { return None; } bis = g.plaetze[1]; }
        (bis == n).then_some(s)
    }
    /// Rounds of the season (before a split) and the rounds of the longest split group after it.
    fn runden_plan(&self, l: usize) -> (usize, usize) {
        let n = self.leagues[l].teams.len();
        let r = self.regel(l);
        match &self.split_fuer(l) {
            Some(s) => (s.nach_spieltagen, s.gruppen.iter().map(|g| s.danach(g, (g.plaetze[1] + 1).saturating_sub(g.plaetze[0]))).max().unwrap_or(0)),
            None => (r.runden * runden_je_durchgang(n), 0),
        }
    }
    pub fn spieltage(&self, l: usize) -> Vec<u32> {
        if !self.leagues[l].turniere.is_empty() { return self.leagues[l].turniere.iter().flat_map(|t| t.tage.iter().chain(&t.ko_tage)).copied().collect(); }
        let (a, b) = self.runden_plan(l);
        let n = self.leagues[l].teams.len();
        let no_winter = ["England", "Schottland", "Türkei"].contains(&self.leagues[l].land.as_str()); // roh
        if n < 2 { return vec![]; }
        let runden = a + b + self.endrunde_tage(l);
        let e = self.anstoss_eintrag(l);
        let tag = |k: &str| e.as_ref().and_then(|e| e.get(k)).and_then(|v| v.as_str()).and_then(tag_lesen);
        let pause = match (tag("pause_von"), tag("pause_bis")) { (Some(x), Some(y)) => Some((x, y)), _ => (e.is_none() && n <= 18 && !no_winter).then_some(crate::world::WINTER_BREAK) };
        // the weekends of the national cup's big rounds stay free of league matches (FA Cup: Premier League, Championship)
        let mut pausen = self.pausen().to_vec();
        let wochenenden = crate::pokalregeln::pokal_wochenenden(&self.leagues[l].land, self.leagues[l].stufe.max(1));
        // in a top league the rounds those weekends push into midweek stay out of the European weeks, or a club's European
        // night moves a week and splits the match day (release run 21.12.: 5 of 18 Champions League openers a week late);
        // lower tiers keep their dates (the Championship's FA Cup ties on a Tuesday need its old midweeks)
        if !wochenenden.is_empty() && self.leagues[l].stufe <= 1 {
            let plan = self.echter_plan.as_ref().filter(|p| p.saison == self.season);
            for k in 0..3 { for s in 0..10 { let d = plan.map_or(crate::cups::L_DAYS[k][s], |p| p.europa[k][s]); pausen.push((d.saturating_sub(1), d + 1)); } }
        }
        pausen.extend(wochenenden);
        World::match_days_in(runden, tag(crate::id("start")).unwrap_or(crate::world::LEAGUE_START), tag(crate::id("ende")).unwrap_or(crate::world::LEAGUE_END), pause, &pausen)
    }
    /// A real fixture list from a data pack (spielplan.json), read for the pack's season only; test builds read none, so
    /// the local data repo next to this one does not change their worlds.
    pub fn spielplan_laden(&mut self) {
        if cfg!(test) { return; }
        if let Some(p) = crate::pakete::echt("spielplan.json") { self.spielplan_setzen(&p); }
    }
    pub fn spielplan_setzen(&mut self, text: &str) {
        self.echter_plan = serde_json::from_str::<PlanDatei>(text).ok().and_then(|d| {
            let ab = |d: u32| d + crate::date::KARRIERE_START; // the file counts from 1 August
            let p: Vec<(u32, u32)> = d.laenderspielpausen.iter().map(|x| (ab(x[0]), ab(x[1]))).collect();
            let saison = d.saison.checked_sub(crate::date::START_YEAR as u32)?;
            Some(PlanTage { saison, pausen: p.try_into().ok()?, europa: d.europa.into_iter().map(|e| e.into_iter().map(ab).collect()).collect(), ligen: d.ligen.into_iter().map(|mut l| { for s in &mut l.spiele { s.0 = ab(s.0); } l }).collect() })
        }).filter(|p| p.saison == self.season && p.europa.len() == 3 && p.europa.iter().all(|e| e.len() == 10));
    }
    /// This league's real fixtures, when the pack has it with exactly these clubs (else None: the own plan). A match
    /// without a time gets one from the league's pattern with the others (zeit 0).
    fn spielplan_echt(&self, l: usize) -> Option<Vec<Fixture>> {
        let p = self.echter_plan.as_ref().filter(|p| p.saison == self.season)?;
        let lg = &self.leagues[l];
        let nr: std::collections::HashMap<u32, usize> = lg.teams.iter().map(|&t| (self.clubs[t].id, t)).collect();
        let liga = p.ligen.iter().find(|x| x.land == lg.land && x.stufe == lg.stufe)?;
        let fx: Option<Vec<Fixture>> = liga.spiele.iter().map(|(day, z, h, a)| Some(Fixture { day: *day, h: *nr.get(h)?, a: *nr.get(a)?, hg: -1, ag: -1, zeit: if z.is_empty() { 0 } else { zeit_lesen(z) } })).collect();
        let fx = fx?;
        let paare: std::collections::HashSet<(usize, usize)> = fx.iter().map(|f| (f.h, f.a)).collect();
        let n = nr.len();
        (paare.len() == n * (n - 1) && fx.len() == paare.len() && paare.iter().all(|(h, a)| h != a) && fx.iter().all(|f| f.day <= crate::world::LEAGUE_END + 2)).then_some(fx)
    }
    /// The season's fixtures: `runden` round robins (home and away alternate per round robin), or up to the split.
    pub fn make_fixtures(&mut self, l: usize) {
        self.profil_cache.clear();
        self.leagues[l].basis.clear(); // an imported table base belongs to its season only
        // a watched league abroad plays no matches (beobachten.rs); its table is estimated at the season's end
        if self.leagues[l].ohne_spiele() { self.leagues[l].fixtures.clear(); self.leagues[l].gruppen.clear(); self.leagues[l].turniere.clear(); self.leagues[l].meister = None; return; }
        if self.turniere_ansetzen(l) { self.leagues[l].gruppen.clear(); self.leagues[l].meister = None; return; }
        let mut ts = self.leagues[l].teams.clone();
        let mut r = crate::world::Rng(self.rng.next());
        for i in (1..ts.len()).rev() { let j = (r.next() % (i as u64 + 1)) as usize; ts.swap(i, j); }
        let days = self.spieltage(l);
        let basis = self.runden_plan(l).0;
        let mut fx: Vec<Fixture> = rundenplan(&ts, basis).into_iter().map(|(rd, h, a)| Fixture { day: days[rd], h, a, hg: -1, ag: -1, zeit: 0 }).collect();
        if let Some(echt) = self.spielplan_echt(l) { fx = echt; }
        self.leagues[l].fixtures = fx;
        self.leagues[l].gruppen.clear();
        self.leagues[l].meister = None;
    }
    /// Saves from before the fix for odd leagues (10.12.: 17 clubs met only 8 of the others, four times each): a league
    /// whose pairs don't meet `runden` times gets its plan anew while none of its matches is played and its first match
    /// day is after tomorrow; a league already under way keeps its plan to the season's end (the next one is right).
    /// A league with an imported table base (a season taken over midway) is left alone. Returns the leagues planned anew.
    pub fn spielplan_ungerade_nachtragen(&mut self) -> Vec<usize> {
        let mut out = vec![];
        for l in 0..self.leagues.len() {
            let lg = &self.leagues[l];
            if lg.teams.len() % 2 == 0 || !lg.turniere.is_empty() || !lg.gruppen.is_empty() || !lg.basis.is_empty() || lg.fixtures.is_empty() || lg.fixtures.iter().any(|f| f.hg >= 0 || f.day <= self.day + 1) { continue; }
            if self.split_fuer(l).is_some() { continue; }
            let mut z: std::collections::HashMap<(usize, usize), usize> = Default::default();
            for f in &lg.fixtures { *z.entry((f.h.min(f.a), f.h.max(f.a))).or_default() += 1; }
            let n = lg.teams.len();
            let runden = self.regel(l).runden;
            if z.len() == n * (n - 1) / 2 && z.values().all(|&k| k == runden) { continue; }
            self.make_fixtures(l);
            self.anstoss_verteilen(l);
            out.push(l);
        }
        out
    }
    /// Split seasons: when every match before the split is played, the table is cut into its groups, the points
    /// change by the rule, and each group plays its round robins (`durchgaenge`) on the days kept free. Returns the leagues split.
    pub fn split_pruefen(&mut self) -> Vec<usize> { (0..self.leagues.len()).filter(|&l| self.split_liga(l)).collect() }
    /// The same for league `l` alone; true when it is split now.
    pub fn split_liga(&mut self, l: usize) -> bool {
        let lg = &self.leagues[l];
        if !lg.gruppen.is_empty() || !lg.turniere.is_empty() || lg.fixtures.is_empty() || lg.fixtures.iter().any(|f| f.hg < 0) { return false; }
        let Some(s) = self.split_fuer(l) else { return false };
        let days = self.spieltage(l);
        let rest = days.get(s.nach_spieltagen..).unwrap_or(&[]).to_vec();
        // an old schedule without free days (or days already past): no split this season
        if rest.is_empty() || rest[0] <= self.day { return false; }
        let table = self.table(l);
        let gruppen = split_gruppen(&table, &s);
        for (club, alt, neu) in split_punkte(&table, &s) { if alt != neu { self.leagues[l].deduct.push((club, alt - neu)); } }
        for (g, def) in gruppen.iter().zip(&s.gruppen).filter(|x| !x.1.ko) {
            let mut plan = rundenplan(g, s.danach(def, g.len()));
            if s.durchgaenge_in(def) % 2 == 1 { heim_ausgleichen(&self.leagues[l].fixtures, &mut plan); }
            for (rd, h, a) in plan { if let Some(&d) = rest.get(rd) { self.leagues[l].fixtures.push(Fixture { day: d, h, a, hg: -1, ag: -1, zeit: 0 }); } }
        }
        if self.regel_liga(l).and_then(|r| r.gelb.as_ref()).is_some_and(|g| g.split_loescht) { let t = self.leagues[l].teams.clone(); self.gelbe_loeschen(crate::id("liga"), Some(&t)); }
        self.leagues[l].gruppen = gruppen; // before the kick-offs: the last day may differ per group
        self.anstoss_verteilen(l);
        true
    }

    /// A title round of only the best (Liguilla, Apertura/Clausura finals): split groups in the file that don't cover
    /// every club. Its size: the end of the last group.
    pub fn endrunde(&self, l: usize) -> Option<usize> {
        let s = self.regel(l).split?;
        if self.split_fuer(l).is_some() { return None; }
        let k = s.gruppen.last()?.plaetze[1].min(self.leagues[l].teams.len());
        (k >= 2).then_some(k)
    }
    /// Two legs per tie in this country's title round (assets/regeln/endrunden.toml, by country code).
    pub fn endrunde_hin_rueck(&self, l: usize) -> bool {
        let d: toml::Value = toml::from_str(include_str!("../assets/regeln/endrunden.toml")).expect("endrunden.toml");
        let code = self.regel_land(l).map(|x| x.code.clone()).unwrap_or_default();
        d.get(&code).or_else(|| d.get("standard")).and_then(|x| x.get("hin_rueck")).and_then(|x| x.as_bool()).unwrap_or(true)
    }
    /// Rounds and match days the title round needs (kept free at the end of the schedule).
    fn endrunde_tage(&self, l: usize) -> usize {
        let Some(k) = self.endrunde(l) else { return 0 };
        let runden = (k as f32).log2().ceil() as usize;
        runden * if self.endrunde_hin_rueck(l) { 2 } else { 1 }
    }
    /// The champion of a plain league as soon as nobody can catch up (Fabian 29.12.: not only at the season's change).
    /// Leagues with tournaments, a title round or a split still to come are decided elsewhere.
    pub(crate) fn meister_sicher(&self, l: usize) -> Option<usize> {
        let lg = &self.leagues[l];
        if lg.meister.is_some() || !lg.turniere.is_empty() || lg.ohne_spiele() || self.endrunde(l).is_some() || self.split_fuer(l).is_some() && lg.gruppen.is_empty() { return None; }
        if !lg.fixtures.iter().any(|f| f.hg >= 0) { return None; }
        let t = self.table(l);
        let erster = t.first()?;
        let offen = |c: usize| lg.fixtures.iter().filter(|f| f.hg < 0 && (f.h == c || f.a == c)).count() as i32;
        t.iter().skip(1).all(|r| erster.pts as i32 > r.pts as i32 + 3 * offen(r.club)).then_some(erster.club)
    }
    /// After the last match day of the main round: the best of the table start the title round, a competition of
    /// its own (cup kind 4) on the days kept free: best against worst, byes for the best when the number is no
    /// power of two. Returns the leagues whose title round starts today.
    pub fn endrunden_pruefen(&mut self) -> Vec<usize> {
        let mut out = vec![];
        for l in 0..self.leagues.len() {
            if !self.leagues[l].turniere.is_empty() { if self.turniere_pruefen(l) { out.push(l); } continue; }
            let lg = &self.leagues[l];
            if lg.meister.is_some() || lg.fixtures.is_empty() || lg.fixtures.iter().any(|f| f.hg < 0) { continue; }
            let Some(k) = self.endrunde(l) else { continue };
            if self.cups.iter().any(|c| c.kind == 4 && c.key == lg.key) { continue; }
            let teil: Vec<usize> = self.table(l).iter().take(k).map(|r| r.club).collect();
            let a = self.runden_plan(l).0;
            let mut days: Vec<u32> = self.spieltage(l).get(a..).unwrap_or(&[]).to_vec();
            // a schedule made before the title rounds (older save): a match every fourth day from now
            let noetig = self.endrunde_tage(l);
            if days.len() < noetig || days.first().map_or(true, |&d| d <= self.day) { days = (1..=noetig as u32).map(|i| self.day + 4 * i).collect(); }
            let name = crate::tf!("ui.ligaregeln.endrunde", lg.anzeige());
            self.cups.push(crate::cups::Cup { name, key: lg.key.clone(), kind: 4, country: String::new(), teams: teil.clone(), fx: vec![], stage: 0, alive: vec![], winner: None, days, lauf: None });
            let ci = self.cups.len() - 1;
            self.endrunde_runde(ci, teil, 0);
            out.push(l);
        }
        out
    }
    /// One round of a title round: the clubs in seed order (table order), the best get byes up to a power of two,
    /// then best against worst. Two legs: the worse placed at home first; one match: at the better placed club,
    /// the final on neutral ground.
    pub fn endrunde_runde(&mut self, ci: usize, teil: Vec<usize>, r: usize) {
        let Some(l) = self.leagues.iter().position(|x| x.key == self.cups[ci].key) else { return };
        let legs = if self.endrunde_hin_rueck(l) { 2 } else { 1 };
        let runden = (self.cups[ci].teams.len() as f32).log2().ceil() as usize;
        let groesse = 1usize << (runden - r);
        let freilos = groesse.saturating_sub(teil.len());
        let (frei, spielen) = teil.split_at(freilos.min(teil.len()));
        self.cups[ci].alive = frei.to_vec();
        let final_ = groesse == 2;
        let stage = (if legs == 2 { 34 - runden + r } else if final_ { 34 } else { 24 - runden + r }) as u8;
        self.cups[ci].stage = stage;
        let days = self.cups[ci].days.clone();
        let heute = self.day;
        let tag = |i: usize| *days.get(i).or(days.last()).unwrap_or(&heute);
        let mut busy = self.busy_days();
        for i in 0..spielen.len() / 2 {
            let (a, b) = (spielen[i], spielen[spielen.len() - 1 - i]);
            if legs == 2 {
                self.add_fx(ci, &mut busy, b, a, tag(2 * r), stage, 1, false);
                self.add_fx(ci, &mut busy, a, b, tag(2 * r + 1), stage, 2, false);
            } else {
                self.add_fx(ci, &mut busy, a, b, tag(r), stage, 0, final_);
            }
        }
    }
    /// The champion: the winner of the title round, else the first of the table.
    pub fn meister(&self, l: usize) -> Option<usize> { self.leagues[l].meister.or_else(|| self.table(l).first().map(|r| r.club)) }
    /// This season's titles as the awards count them: (club, kind as in titel_art
    /// with 4 and 5 for a continent's second and third competition, share). The champions enter the honours
    /// only after the awards (season_honours): a league already decided counts here before that, and never twice. Where the
    /// season has several tournaments each of their titles is a share of a league title.
    pub fn saison_titel(&self) -> Vec<(usize, u8, f32)> {
        let mut v: Vec<(usize, u8, f32)> = self.titles.iter().filter(|t| t.season == self.season).filter_map(|t| {
            let teil = self.leagues.iter().find(|l| l.turniere.len() > 1 && l.turniere.iter().any(|x| t.comp == format!("{} – {}", l.name, x.regel.name)));
            let art = match self.titel_art(&t.comp)? {
                3 if t.comp.to_lowercase().contains("super") || self.cups.iter().any(|c| c.name == t.comp && c.ist_supercup()) => 2, // roh
                3 => 3 + World::kontinental_rang(&t.comp).min(2) as u8,
                a => a,
            };
            Some((t.club, art, teil.map_or(1.0, |l| 1.0 / l.turniere.len() as f32)))
        }).collect();
        v.extend(self.offene_meister().into_iter().map(|(_, m)| (m, 0, 1.0)));
        v
    }
    /// The champions of this season who are decided but not in the honours yet (season_honours enters them): (league, club).
    pub fn offene_meister(&self) -> Vec<(usize, usize)> {
        let mut v = vec![];
        for (l, lg) in self.leagues.iter().enumerate() {
            let jahr = self.jahresmeister(l);
            if lg.turniere.len() > 1 && !jahr || self.titles.iter().any(|t| t.season == self.season && t.comp == lg.name) { continue; }
            // no champion named yet: the first of the final table, unless a tournament, title round or split is to come
            let offen = !lg.turniere.is_empty() && !jahr || lg.turniere.is_empty() && self.endrunde(l).is_some() || self.split_fuer(l).is_some() && lg.gruppen.is_empty() || lg.fixtures.iter().any(|f| f.hg < 0);
            let m = lg.meister.or_else(|| if offen { None } else { self.table(l).first().filter(|r| r.p as usize >= if lg.ohne_spiele() { lg.teams.len() - 1 } else { 1 }).map(|r| r.club) });
            if let Some(m) = m { v.push((l, m)); }
        }
        v
    }
    /// Two legs (the better placed `a` at home second); level on aggregate: penalties, the stronger side slightly favoured.
    /// A tie already decided this season (played as real matches) is taken as it is; while planning, a tie becomes
    /// two real matches and stays OFFEN until both are played.
    pub fn duell(&mut self, a: usize, b: usize) -> usize { self.duell_mit(a, b, Spielart::default()) }
    /// The same with `einzel`: one match instead of two legs, Some(true) on neutral ground (a final at Wembley),
    /// Some(false) at the better placed `a` (the Championship's eliminators).
    fn duell_mit(&mut self, a: usize, b: usize, art: Spielart) -> usize {
        if a == OFFEN || b == OFFEN { return OFFEN; }
        if let Some(x) = self.entscheid.iter().find(|x| (x.0 == a && x.1 == b) || (x.0 == b && x.1 == a)) { return x.2; }
        if let Some((oben, name)) = self.planen { return self.duell_planen(a, b, oben, name, art); }
        if let Some(neutral) = art.einzel {
            self.neutral = neutral;
            let r = self.play(a, b, 2, None, None);
            if r.hg != r.ag { return if r.hg > r.ag { a } else { b }; }
            if matches!(art.remis, 1 | 2) { return a; }
            let p = (0.5 + crate::cups::PENS_STRENGTH * (r.sh - r.sa)).clamp(0.35, 0.65);
            return if self.rng.chance(p) { a } else { b };
        }
        self.neutral = false;
        let r1 = self.play(b, a, 2, None, None);
        let r2 = self.play(a, b, 2, None, None);
        let (ga, gb) = (r1.ag as i32 + r2.hg as i32, r1.hg as i32 + r2.ag as i32);
        if ga != gb { return if ga > gb { a } else { b }; }
        if matches!(art.remis, 1 | 2) { return a; }
        let p = (0.5 + crate::cups::PENS_STRENGTH * (r2.sh - r2.sa)).clamp(0.35, 0.65);
        if self.rng.chance(p) { a } else { b }
    }
    fn duell_planen(&mut self, a: usize, b: usize, oben: usize, art: &'static str, spiel: Spielart) -> usize {
        let einzel = spiel.einzel;
        let key = self.leagues[oben].key.clone();
        let name = crate::tf!("ui.entscheid.name", self.leagues[oben].anzeige(), crate::inhalt::t(&format!("ui.entscheid.{art}")));
        let ci = match self.cups.iter().position(|c| c.kind == 5 && c.name == name) {
            Some(i) => i,
            None => { self.cups.push(crate::cups::Cup { name, key, kind: 5, country: String::new(), teams: vec![], fx: vec![], stage: 33, alive: vec![], winner: None, days: vec![], lauf: None }); self.cups.len() - 1 }
        };
        let paar = |x: &crate::cups::CupFx| (x.f.h == a && x.f.a == b) || (x.f.h == b && x.f.a == a);
        // each round of a play-off its own stage (23.11.: semi-finals and the final shared one and looked like one round)
        // a single match: eliminators 20, a final 34 (cups.rs finish_cup_match plays both as one-off ties)
        let neu = spiel.stufe.unwrap_or(match einzel { Some(false) => 20 + self.ko_runde_nr, Some(true) => 34, None => 33 + self.ko_runde_nr });
        let stufe = self.cups[ci].fx.iter().find(|x| paar(x)).map_or(neu, |x| x.stage);
        if !self.cups[ci].fx.iter().any(paar) {
            // two legs after the league season, the better placed `a` at home second
            let mut busy = self.busy_days();
            let t = if art == crate::id("platz") { self.day + 7 } else { self.day.max(crate::world::LEAGUE_END) + 3 }; // four rounds fit before 30 June
            self.cups[ci].teams.extend([a, b]);
            if let Some(neutral) = einzel { self.add_fx(ci, &mut busy, a, b, t, stufe, 0, neutral); self.cups[ci].fx.last_mut().unwrap().remis = spiel.remis; return OFFEN; }
            self.add_fx(ci, &mut busy, b, a, t, stufe, 1, false);
            self.add_fx(ci, &mut busy, a, b, t + 4, stufe, 2, false);
            self.cups[ci].fx.last_mut().unwrap().remis = spiel.remis;
            return OFFEN;
        }
        if self.cups[ci].fx.iter().filter(|x| paar(x)).any(|x| x.f.hg < 0) { return OFFEN; }
        let w = self.winner_of(ci, stufe, a, b);
        self.entscheid.push((a, b, w));
        w
    }
    /// Every day once all leagues are played: the play-offs, playouts and relegation ties the season end needs become
    /// real matches (calendar, statistics, playable in FL27), round by round; the season end then takes their winners.
    pub fn entscheidungen_planen(&mut self) {
        self.platzierung_planen();
        if self.leagues.iter().any(|l| l.fixtures.iter().any(|f| f.hg < 0)) { return; }
        let tables: Vec<Vec<Row>> = (0..self.leagues.len()).map(|l| self.table(l)).collect();
        self.planen = Some((0, ""));
        for l in 0..self.leagues.len() {
            if self.leagues[l].meister.is_some() || self.leagues[l].ohne_spiele() { continue; }
            // one match at the better placed, penalties without extra time (FIGC C.U. 244/A 2026)
            if let Some((a, b)) = self.punktgleich_um(l, &tables[l], 1) {
                self.art(l, crate::id("titel"));
                let m = self.duell_mit(a, b, Spielart { einzel: Some(false), stufe: Some(34), remis: 3 });
                if m != OFFEN { self.leagues[l].meister = Some(m); }
            }
        }
        let _ = self.wechsel_rechnen(&tables);
        self.europa_spiele(&tables);
        self.planen = None;
    }
    /// The clubs on place `k` and the next one when their league plays a decider and both are level on points. None with
    /// a finalist of a European cup among them (then the table decides).
    fn punktgleich_um(&self, l: usize, t: &[Row], k: usize) -> Option<(usize, usize)> {
        if !self.regel_liga(l)?.entscheidungsspiel { return None; }
        let (a, b) = (t.get(k.checked_sub(1)?)?, t.get(k)?);
        let finalist = |c: usize| self.cups.iter().filter(|x| (1..=3).contains(&x.kind)).flat_map(|x| &x.fx).any(|x| x.stage == 34 && (x.f.h == c || x.f.a == c));
        (a.pts > 0 && a.pts == b.pts && !finalist(a.club) && !finalist(b.club)).then_some((a.club, b.club))
    }
    /// A split group that plays a knock-out (`ko`): its ties over two legs from a week after the split on.
    fn platzierung_planen(&mut self) {
        for l in 0..self.leagues.len() {
            if self.leagues[l].gruppen.is_empty() || !self.regel_liga(l).and_then(|g| g.split.as_ref()).is_some_and(|s| s.gruppen.iter().any(|g| g.ko)) { continue; }
            let Some(s) = self.split_fuer(l) else { continue };
            for (i, _) in s.gruppen.iter().enumerate().filter(|g| g.1.ko) {
                let Some(teil) = self.leagues[l].gruppen.get(i).cloned().filter(|t| t.len() > 1) else { continue };
                // a season split before this rule: the group already plays league rounds
                let paar = |f: &&Fixture| [(teil[0], teil[1]), (teil[1], teil[0])].contains(&(f.h, f.a));
                if self.leagues[l].fixtures.iter().filter(paar).count() > self.regel(l).runden { continue; }
                let runden = vec![PoRunde { spiel: "hin_rueck".into(), ..Default::default() }; teil.len().next_power_of_two().trailing_zeros() as usize]; // roh
                self.planen = Some((l, crate::id("platz")));
                self.ko_nach_runden(&teil, &runden);
                self.planen = None;
            }
        }
    }
    /// How a level tie ends (CupFx::remis): "punkte" asks the league table of the two.
    fn remis_fuer(&self, remis: &str, a: usize, b: usize) -> u8 {
        if remis != "punkte" || a == OFFEN || b == OFFEN { return remis_code(remis); } // roh
        let t = self.table(self.clubs[a].league);
        let pts = |c: usize| t.iter().find(|r| r.club == c).map(|r| r.pts);
        (pts(a) != pts(b)) as u8
    }
    /// The play-offs for a country's last Conference League place (`ziel = "uecl"`): the club that would get it by the
    /// table and the next ones without a European place of their own (Eredivisie 5th to 8th, or 6th to 9th when the
    /// cup winner is among them). They start once the national cup is won.
    fn europa_spiele(&mut self, tables: &[Vec<Row>]) {
        let ligen: Vec<(usize, Playoffs)> = (0..self.leagues.len()).filter(|&l| !self.leagues[l].ohne_spiele() && !self.europa_playoff.iter().any(|x| x.0 == l))
            .filter_map(|l| Some((l, self.regel(l).playoffs.filter(|p| p.ziel.as_deref() == Some(crate::id("uecl")) && p.plaetze.len() > 1)?))).collect();
        if ligen.is_empty() { return; }
        let euro = self.euro_qualify();
        for (l, po) in ligen {
            let mut pokal = None;
            if let Some(c) = self.cups.iter().find(|c| c.kind == 0 && !c.ist_supercup() && c.country == self.leagues[l].land && c.lauf.as_ref().is_none_or(|x| !x.ligapokal && !x.trophy)) {
                if c.winner.is_none() { continue; }
                pokal = c.winner;
            }
            let folge: Vec<usize> = tables[l].iter().map(|r| r.club).filter(|&c| self.erste_von(c).is_none()).collect();
            let uecl = |c: usize| euro.direkt[2].contains(&c) || euro.quali[2].iter().any(|z| z.club == c);
            let Some(i) = folge.iter().rposition(|&c| Some(c) != pokal && uecl(c)) else { continue };
            let mut teil: Vec<usize> = vec![folge[i]];
            // places in a row: the next clubs; single places (Denmark: the 4th against the 7th): these, or the next free one
            let reihe = po.plaetze.windows(2).all(|p| p[1] == p[0] + 1);
            for &p in &po.plaetze[1..] {
                let ab = if reihe { i + 1 } else { (p - 1).max(i + 1) };
                if let Some(&c) = folge.iter().skip(ab).find(|&&c| !euro.enthaelt(c) && !teil.contains(&c)) { teil.push(c); }
            }
            if teil.len() < 2 { continue; }
            self.art(l, crate::id("europa"));
            if let [w] = self.ko_runde(&teil, &po)[..] { if w != OFFEN { self.europa_playoff.push((l, w)); } }
        }
    }
    /// A knock-out among clubs in table order: best against worst, each tie over two legs (unknown formats too).
    /// `format` from the rules: "vorrunde_…" first lets the last four play one match at the better placed club
    /// (5th v 8th, 6th v 7th) and the winners join the top two; "…finale_wembley" / "…finale_einzel": a one-off final on neutral ground.
    /// More than eight clubs: one match at the better placed club until eight or fewer are left. Ends with `sieger` clubs.
    /// With `runden` in the rules those say it all.
    pub fn ko_runde(&mut self, teil: &[usize], po: &Playoffs) -> Vec<usize> {
        if !po.runden.is_empty() { return self.ko_nach_runden(teil, &po.runden); }
        let (format, sieger) = (po.format.as_str(), po.aufsteiger);
        let einmal = |neutral: bool| Spielart { einzel: Some(neutral), ..Default::default() };
        let mut v = teil.to_vec();
        self.ko_runde_nr = 0;
        if format.starts_with(crate::id("vorrunde")) && v.len() >= 6 {
            let rest = v.split_off(v.len() - 4);
            v.push(self.duell_mit(rest[0], rest[3], einmal(false)));
            v.push(self.duell_mit(rest[1], rest[2], einmal(false)));
            v.sort_by_key(|c| teil.iter().position(|x| x == c)); // the semi-finals: the best against the worst placed winner
        }
        let einzel_finale = format.ends_with("finale_wembley") || format.ends_with("finale_einzel");
        while v.len() > sieger.max(1) {
            let mut next = vec![];
            if v.len() % 2 == 1 { next.push(v.remove(0)); } // odd: the best has a bye
            let einzel = if v.len() + next.len() > 8 { Some(false) } else { (v.len() == 2 && next.is_empty() && einzel_finale).then_some(true) };
            for i in 0..v.len() / 2 { let (a, b) = (v[i], v[v.len() - 1 - i]); next.push(self.duell_mit(a, b, Spielart { einzel, ..Default::default() })); }
            // no tie of the next round before every one of this round is decided
            if next.contains(&OFFEN) { v = vec![OFFEN; sieger.max(1)]; break; }
            next.sort_by_key(|c| teil.iter().position(|x| x == c));
            v = next;
            self.ko_runde_nr += 1;
        }
        self.ko_runde_nr = 0;
        v
    }
    /// A play-off by its rounds in the rules (PoRunde). Fewer clubs than places (a second team left out): the first round
    /// has fewer, the later ones keep their clubs.
    fn ko_nach_runden(&mut self, teil: &[usize], runden: &[PoRunde]) -> Vec<usize> {
        let mut rest = teil.to_vec();
        let mut v: Vec<usize> = vec![];
        for (i, r) in runden.iter().enumerate() {
            let spaeter: usize = runden[i + 1..].iter().map(|x| x.neu).sum();
            let ab = if i == 0 { spaeter.min(rest.len()) } else { rest.len().saturating_sub(r.neu) };
            v.extend(rest.split_off(ab));
            v.sort_by_key(|c| teil.iter().position(|x| x == c));
            if v.len() < 2 { continue; }
            let mut next = vec![];
            if v.len() % 2 == 1 { next.push(v.remove(0)); }
            let einzel = match r.spiel.as_str() { "heim" => Some(false), "neutral" => Some(true), _ => None }; // roh
            // stages: 34 the last round, 29 or 33 two semi-finals before it, else 20 or 30 on (cups.rs runden_name)
            let stufe = if i + 1 == runden.len() { 34 } else if i + 2 == runden.len() && v.len() == 4 && next.is_empty() { if einzel.is_some() { 29 } else { 33 } } else { (if einzel.is_some() { 20 } else { 30 }) + i as u8 };
            for j in 0..v.len() / 2 {
                let (a, b) = (v[j], v[v.len() - 1 - j]);
                next.push(self.duell_mit(a, b, Spielart { einzel, stufe: Some(stufe), remis: self.remis_fuer(&r.remis, a, b) }));
            }
            if next.contains(&OFFEN) { return vec![OFFEN]; }
            next.sort_by_key(|c| teil.iter().position(|x| x == c));
            v = next;
        }
        v
    }
    /// More clubs than places: promotion ties, the best go through without one, the best of the others against the worst.
    fn aufstiegsspiele(&mut self, oben: usize, mut v: Vec<usize>, plaetze: usize) -> Vec<usize> {
        if plaetze == 0 { return vec![]; }
        self.art(oben, crate::id("aufstieg"));
        let folge = v.clone();
        self.ko_runde_nr = 0;
        while v.len() > plaetze {
            let k = (v.len() - plaetze).min(v.len() / 2);
            let spielen = v.split_off(v.len() - 2 * k);
            for i in 0..k { v.push(self.duell(spielen[i], spielen[2 * k - 1 - i])); }
            v.sort_by_key(|c| folge.iter().position(|x| x == c));
            self.ko_runde_nr += 1;
        }
        self.ko_runde_nr = 0;
        v
    }
    fn tauschen(&mut self, w: &Wechsel) {
        self.leagues[w.oben].teams.retain(|&x| x != w.ab);
        self.leagues[w.unten].teams.retain(|&x| x != w.auf);
        self.leagues[w.oben].teams.push(w.auf);
        self.leagues[w.ziel].teams.push(w.ab);
        self.clubs[w.ab].league = w.ziel;
        self.clubs[w.auf].league = w.oben;
        // leaving one of several regional groups: remember it, a later relegation brings the club back there
        if self.unter(w.oben).nth(1).is_some() { self.clubs[w.auf].heimat = Some(self.leagues[w.unten].key.clone()); }
        if self.unter(w.oben).nth(1).is_some() { self.clubs[w.ab].heimat = Some(self.leagues[w.ziel].key.clone()); }
    }
    /// The regional group a club goes down into: the group it played in before, its first team's group, the
    /// group of its region (assets/regionen.json, by its or its first team's name). Nothing fits: `sonst`, and
    /// true for "Staffel geschätzt".
    pub fn region_fuer(&self, c: usize, gruppen: &[usize], sonst: usize) -> (usize, bool) {
        if gruppen.len() < 2 { return (sonst, false); }
        let e = self.erste_von(c);
        let hat = |k: &str| gruppen.iter().copied().find(|&u| self.leagues[u].key == k);
        if let Some(u) = [Some(c), e].into_iter().flatten().find_map(|x| self.clubs[x].heimat.as_deref().and_then(hat)) { return (u, false); }
        let namen: Vec<String> = [Some(c), e].into_iter().flatten().map(|x| name_ohne_zahlen(&self.clubs[x].name)).collect();
        for (staffel, vereine) in regionen() {
            if !vereine.iter().any(|v| namen.contains(&name_ohne_zahlen(v))) { continue; }
            if let Some(u) = gruppen.iter().copied().find(|&u| self.leagues[u].name == *staffel) { return (u, false); }
        }
        (sonst, true)
    }
    /// Clubs playing in one of several groups of a tier get that group as home (start of a world, older saves).
    pub fn heimat_setzen(&mut self) {
        for o in 0..self.leagues.len() {
            let gruppen: Vec<usize> = self.unter(o).collect();
            if gruppen.len() < 2 { continue; }
            for u in gruppen { for c in self.leagues[u].teams.clone() { if self.clubs[c].heimat.is_none() { self.clubs[c].heimat = Some(self.leagues[u].key.clone()); } } }
        }
    }
    /// Which places go straight up and which play for it, for the table: over several groups only as many as there are
    /// places above, as in wechsel_rechnen (a champion who plays a promotion tie, play-offs with no place left).
    pub fn aufstieg_plaetze(&self, l: usize) -> (usize, Vec<usize>) {
        let r = self.regel(l);
        let mut po: Vec<usize> = r.playoffs.as_ref().map(|p| p.plaetze.clone()).unwrap_or_default();
        let Some(oben) = self.ueber_index(l) else { return (0, po) };
        let gruppen: Vec<usize> = self.unter(oben).filter(|&u| !self.leagues[u].ohne_spiele()).collect();
        if gruppen.len() < 2 { return (r.auf, po); }
        if gruppen.len() == 2 && r.playoffs.as_ref().is_some_and(|p| p.format == crate::id("finale_und_reducido")) { po.insert(0, 1); return (0, po); }
        let ro = self.regel(oben);
        let mut frei = ro.ab + ro.playout.as_ref().map_or(0, |p| p.absteiger.max(1).min(p.plaetze.len() / 2));
        for k in 0..r.auf {
            let n = gruppen.iter().filter(|&&u| self.regel(u).auf > k).count();
            if n <= frei { frei -= n; continue; }
            let direkt = k == 0 && self.regel_liga(l).is_some_and(|g| g.meister_direkt(&self.leagues[l].name, crate::date::START_YEAR + self.season as i32));
            return (k + direkt as usize, if frei > 0 && !direkt { vec![k + 1] } else { vec![] });
        }
        if frei == 0 && ro.relegation.is_none() { po.clear(); }
        (r.auf, po)
    }
    /// Season end over the final tables: direct moves, playouts, play-offs and relegation ties per league pair,
    /// second teams skipped (the next club moves up). Moves the clubs and returns what happened.
    pub fn saisonwechsel(&mut self, tables: &[Vec<Row>]) -> Vec<Wechsel> {
        let out = self.wechsel_rechnen(tables);
        for w in &out { self.tauschen(w); }
        self.entscheid.clear();
        self.europa_playoff.clear();
        out
    }
    fn art(&mut self, oben: usize, art: &'static str) { if self.planen.is_some() { self.planen = Some((oben, art)); } }
    fn wechsel_rechnen(&mut self, tables: &[Vec<Row>]) -> Vec<Wechsel> {
        let mut out = vec![];
        for oben in 0..self.leagues.len() {
            // no moves into or out of a league without matches (beobachten.rs)
            if self.leagues[oben].ohne_spiele() { continue; }
            let unten: Vec<usize> = self.unter(oben).filter(|&u| !self.leagues[u].ohne_spiele()).collect();
            if unten.is_empty() { continue; }
            let ro = self.regel(oben);
            let to: Vec<usize> = tables[oben].iter().map(|r| r.club).collect();
            let mut ab: Vec<(usize, &'static str)> = self.absteiger(oben, &tables[oben], ro.ab).into_iter().map(|c| (c, crate::id("direkt"))).collect();
            let punkte = |c: usize| tables.iter().flatten().find(|r| r.club == c).map_or(0, |r| r.pts);
            // level on points around the last safe place: two legs, penalties without extra time, the loser goes down
            if let Some((a, b)) = self.punktgleich_um(oben, &tables[oben], to.len().saturating_sub(ab.len())).filter(|x| ab.iter().any(|d| d.0 == x.1)) {
                self.art(oben, crate::id("playout"));
                if self.duell_mit(a, b, Spielart { remis: 3, ..Default::default() }) == b { for d in ab.iter_mut().filter(|d| d.0 == b) { *d = (a, "Playout"); } } // roh
            }
            if let Some(po) = &ro.playout {
                let p: Vec<usize> = po.plaetze.iter().filter_map(|&x| to.get(x.wrapping_sub(1)).copied()).filter(|c| !ab.iter().any(|d| d.0 == *c)).collect();
                self.art(oben, crate::id("playout"));
                for i in 0..(p.len() / 2).min(po.absteiger.max(1)) {
                    let (a, b) = (p[i], p[p.len() - 1 - i]);
                    if po.abstand_max.is_some_and(|m| punkte(a) - punkte(b) > m) { ab.push((b, crate::id("direkt"))); continue; }
                    let sieger = self.duell_mit(a, b, Spielart { remis: self.remis_fuer(&po.remis, a, b), ..Default::default() });
                    ab.push((if sieger == a { b } else { a }, "Playout")); // roh
                }
            }
            let direkt = crate::id("direkt");
            let mut auf: Vec<(usize, usize, &'static str)> = vec![];
            let regeln: Vec<Regel> = unten.iter().map(|&u| self.regel(u)).collect();
            let order: Vec<Vec<usize>> = unten.iter().map(|&u| tables[u].iter().map(|r| r.club).filter(|&c| self.darf_aufsteigen(c, oben)).collect()).collect();
            // over several groups: all champions first, then all second places …, each time the best record first
            let jahr = crate::date::START_YEAR + self.season as i32;
            let vorn: Vec<bool> = unten.iter().map(|&u| self.regel_liga(u).is_some_and(|g| g.meister_direkt(&self.leagues[u].name, jahr))).collect();
            let gruppe = |c: usize| order.iter().position(|o| o.contains(&c)).map(|g| unten[g]);
            let bilanz = |c: usize| tables.iter().flatten().find(|r| r.club == c).map_or((0.0, 0), |r| (r.pts as f32 / r.p.max(1) as f32, r.gf - r.ga));
            let sortiert = |mut v: Vec<usize>| { v.sort_by(|&a, &b| bilanz(b).partial_cmp(&bilanz(a)).unwrap()); v };
            let platz = |k: usize, darf: &dyn Fn(usize) -> bool| {
                let mut v = sortiert((0..unten.len()).filter(|&g| darf(g)).filter_map(|g| order[g].get(k).copied()).collect());
                if k == 0 { v.sort_by_key(|c| !order.iter().zip(&vorn).any(|(o, d)| *d && o.first() == Some(c))); }
                v
            };
            // Argentina's second tier: the two zone winners play one neutral match for the first place, its loser joins the
            // seven winners of the first round (2nd to 8th, across the zones) for the second (AFA Boletín 6823, 2026)
            let reducido = regeln[0].playoffs.clone().filter(|p| unten.len() == 2 && p.format == crate::id("finale_und_reducido") && order.iter().all(|o| o.len() > 7));
            if let Some(po) = &reducido {
                self.art(oben, crate::id("aufstieg"));
                let m = platz(0, &|_| true);
                let s = self.duell_mit(m[0], m[1], Spielart { einzel: Some(true), stufe: Some(34), remis: 0 });
                self.art(oben, crate::id("playoff"));
                let mut v = vec![];
                for (g, k) in [(0, 1), (1, 1), (0, 2), (1, 2), (0, 3), (1, 3), (0, 4)] {
                    let mut p = vec![order[g][k], order[1 - g][8 - k]];
                    if k == 4 { p = sortiert(p); }
                    v.push(self.duell_mit(p[0], p[1], Spielart { einzel: Some(false), stufe: Some(20), remis: 1 }));
                }
                let z = if s == OFFEN || v.contains(&OFFEN) { OFFEN } else {
                    let teil: Vec<usize> = m.iter().copied().filter(|&c| c != s).chain((1..8).flat_map(|k| platz(k, &|_| true)).filter(|c| v.contains(c))).collect();
                    self.ko_runde(&teil, po).first().copied().unwrap_or(OFFEN)
                };
                auf.extend([s, z].map(|c| (c, gruppe(c).unwrap_or(unten[0]), crate::id("Play-off"))));
            }
            for k in 0..if reducido.is_some() { 0 } else { regeln.iter().map(|r| r.auf).max().unwrap_or(0) } {
                let v = platz(k, &|g| k < regeln[g].auf);
                let frei = ab.len() - auf.len().min(ab.len());
                if v.len() <= frei || unten.len() == 1 { auf.extend(v.into_iter().filter_map(|c| Some((c, gruppe(c)?, direkt)))); continue; }
                // the first of the list go through without a tie
                let ohne = if frei > 0 { v[..v.len() - 2 * (v.len() - frei).min(v.len() / 2)].to_vec() } else { vec![] };
                for c in self.aufstiegsspiele(oben, v, frei) { auf.push((c, gruppe(c).unwrap_or(unten[0]), if ohne.contains(&c) { direkt } else { crate::id("Play-off") })); }
            }
            // the play-offs: each group its own, or one across the groups ("…ueber_alle_staffeln"); with a relegation tie
            // above, the winner plays it, else it goes up when the rule says so and a place is left
            let n_rel = ro.relegation.as_ref().map_or(0, |r| r.plaetze().len());
            let mut gegner: Vec<usize> = vec![];
            let mut weiter: Vec<usize> = regeln.iter().zip(&order).map(|(r, o)| r.auf.min(o.len())).collect();
            let mut sieger: Vec<usize> = vec![];
            let mut gesamt: Vec<(usize, usize, usize)> = vec![];
            let mut mit_oberem = None;
            for g in 0..unten.len() {
                let Some(po) = regeln[g].playoffs.as_ref().filter(|p| p.ziel.is_none() && reducido.is_none()) else { continue };
                let teil: Vec<usize> = order[g][weiter[g]..].iter().take(po.plaetze.len()).copied().collect();
                weiter[g] += teil.len();
                if teil.len() < 2 || unten.len() > 1 && ro.relegation.is_none() && auf.len() >= ab.len() { continue; }
                if po.format.ends_with(crate::id("ueber_alle_staffeln")) && unten.len() > 1 { gesamt.extend(teil.iter().enumerate().map(|(i, &c)| (i, g, c))); continue; }
                if po.abstand_max.is_some_and(|m| punkte(teil[0]) - punkte(teil[1]) > m) { auf.push((teil[0], unten[g], direkt)); continue; }
                self.art(unten[g], crate::id("playoff"));
                // the club above defends its place in the bracket: it stays, or the winner takes it
                if let Some(&c) = ro.relegation.as_ref().filter(|_| po.mit_oberem && unten.len() == 1).and_then(|r| to.get(r.platz.wrapping_sub(1))) {
                    let alle: Vec<usize> = [c].into_iter().chain(teil).collect();
                    mit_oberem = Some((c, self.ko_runde(&alle, po).first().copied().unwrap_or(c)));
                    continue;
                }
                let s = self.ko_runde(&teil, po);
                if ro.relegation.is_some() || po.aufsteiger > 0 { sieger.extend(s); }
            }
            if let Some(&(_, g, _)) = gesamt.first() {
                let mut teil = vec![];
                for i in 0..=gesamt.iter().map(|x| x.0).max().unwrap_or(0) { teil.extend(sortiert(gesamt.iter().filter(|x| x.0 == i).map(|x| x.2).collect())); }
                let po = regeln[g].playoffs.clone().unwrap_or_default();
                self.art(oben, crate::id("aufstieg"));
                sieger.extend(self.ko_runde(&teil, &po));
            }
            // a tie still open while planning has no group yet; nothing is moved then
            if ro.relegation.is_some() { gegner = sieger; } else {
                let frei = ab.len() - auf.len().min(ab.len());
                if unten.len() > 1 && sieger.len() > frei { sieger = self.aufstiegsspiele(oben, sieger, frei); }
                auf.extend(sieger.into_iter().map(|c| (c, gruppe(c).unwrap_or(unten[0]), crate::id("Play-off"))));
            }
            // the challengers for the relegation ties: play-off winners, else the next places (several groups: they play for it)
            if gegner.len() > n_rel && unten.len() > 1 { gegner = self.aufstiegsspiele(oben, gegner, n_rel); }
            let mut k = 0;
            while gegner.len() < n_rel && !auf.iter().any(|a| a.0 == OFFEN) && order.iter().any(|o| k < o.len()) {
                let mut v: Vec<usize> = platz(k, &|g| unten.len() > 1 && k < regeln[g].auf || k >= weiter[g]);
                v.retain(|c| !auf.iter().any(|a| a.0 == *c));
                let frei = n_rel - gegner.len();
                gegner.extend(if v.len() > frei { self.aufstiegsspiele(oben, v, frei) } else { v });
                k += 1;
            }
            let n = ab.len().min(auf.len());
            for j in 0..n { let (ziel, geschaetzt) = self.region_fuer(ab[j].0, &unten, auf[j].1); out.push(Wechsel { ab: ab[j].0, auf: auf[j].0, oben, unten: auf[j].1, grund: if auf[j].2 == direkt { ab[j].1 } else { auf[j].2 }, ziel, geschaetzt }); }
            if let Some((c, s)) = mit_oberem {
                if s != c && s != OFFEN { let (ziel, geschaetzt) = self.region_fuer(c, &unten, unten[0]); out.push(Wechsel { ab: c, auf: s, oben, unten: unten[0], grund: "Relegation", ziel, geschaetzt }); } // roh
            } else if let Some(rel) = &ro.relegation {
                // one match on neutral ground (Ireland), or the second leg at the club from below (Bundesliga)
                let art = Spielart { einzel: (rel.format == "einzel_neutral").then_some(true), ..Default::default() }; // roh
                let tausch = rel.format == "hin_rueck_ende_unten"; // roh
                // the higher place meets the weaker challenger (Ukraine: 13th against the 4th, 14th against the 3rd)
                let plaetze: Vec<usize> = rel.plaetze().collect();
                for (j, &platz) in plaetze.iter().enumerate() {
                    let Some(&g) = gegner.get(plaetze.len() - 1 - j).or(gegner.first().filter(|_| plaetze.len() == 1)) else { continue };
                    let Some(&c) = to.get(platz.wrapping_sub(1)) else { continue };
                    self.art(oben, crate::id("relegation"));
                    if !ab[..n].iter().any(|d| d.0 == c) && (if tausch { self.duell_mit(g, c, art) } else { self.duell_mit(c, g, art) }) == g { let u = gruppe(g).unwrap_or(unten[0]); let (ziel, geschaetzt) = self.region_fuer(c, &unten, u); out.push(Wechsel { ab: c, auf: g, oben, unten: u, grund: "Relegation", ziel, geschaetzt }); } // roh
                }
            }
        }
        out
    }

    /// Next season's places in the UEFA competitions by the file: places in order, a place already taken (or a cup
    /// winner already in) passes to the next league place; `eps` countries (codes) get one more CL place.
    pub fn uefa_plaetze(&self, ranks: &std::collections::HashMap<String, Vec<usize>>, pokal: &std::collections::HashMap<String, usize>, eps: &[String], out: &mut [Vec<usize>; 3], taken: &mut std::collections::HashSet<usize>) {
        for (t, e) in self.uefa_zugang(ranks, pokal, eps, taken).into_iter().enumerate() { out[t].extend(e.into_iter().map(|x| x.club)); }
    }
    /// The same places with their entry round (0 league phase, 1 play-off, 2… the qualifying rounds, by [uefa] phasen)
    /// and whether the club comes as its country's champion.
    pub fn uefa_zugang(&self, ranks: &std::collections::HashMap<String, Vec<usize>>, pokal: &std::collections::HashMap<String, usize>, eps: &[String], taken: &mut std::collections::HashSet<usize>) -> [Vec<Zugang>; 3] {
        let mut out: [Vec<Zugang>; 3] = [vec![], vec![], vec![]];
        for (l, code, plaetze) in self.europa_plaetze(self.season as i64 - 1) {
            let rang: Vec<usize> = ranks.get(&self.leagues[l].key).map(|v| v.iter().copied().filter(|&c| self.erste_von(c).is_none()).collect()).unwrap_or_default();
            let cup = pokal.get(&self.leagues[l].land).copied().filter(|&c| self.erste_von(c).is_none());
            let naechster = |taken: &std::collections::HashSet<usize>| rang.iter().copied().find(|c| !taken.contains(c));
            let meister = rang.first().copied();
            let mut add = |t: usize, c: Option<usize>, ph: u8, taken: &mut std::collections::HashSet<usize>| if let Some(c) = c { if taken.insert(c) { out[t].push(Zugang { club: c, phase: ph, meister: Some(c) == meister }); } };
            // the performance place comes after the country's own CL places and before the others: the 5th goes up, the rest moves
            let mut eps_frei = eps.contains(&code);
            // the last Conference League place by the table goes to the winner of the play-offs for it
            let playoff = self.europa_playoff.iter().find(|x| x.0 == l).map(|x| x.1);
            let letzter = plaetze.iter().rposition(|p| p.wettbewerb == crate::id("uecl") && p.plaetze.iter().any(|o| matches!(o, Ort::Platz(_))));
            for (i, p) in plaetze.iter().enumerate() {
                if eps_frei && p.wettbewerb != crate::id("cl") { let c = naechster(taken); add(0, c, 0, taken); eps_frei = false; }
                let Some(t) = [crate::id("cl"), crate::id("el"), crate::id("uecl")].iter().position(|w| *w == p.wettbewerb) else { continue };
                for o in &p.plaetze {
                    let c = match o { Ort::Platz(_) if playoff.is_some() && Some(i) == letzter => playoff, Ort::Platz(n) => rang.get(n.wrapping_sub(1)).copied(), Ort::Pokal(s) if s == "pokal" => cup, Ort::Pokal(s) if s == "ligapokal" => pokal.get(&format!("{}|ligapokal", self.leagues[l].land)).copied(), Ort::Pokal(_) => None }.filter(|c| !taken.contains(c));
                    let c = c.or_else(|| naechster(taken));
                    add(t, c, p.runde(), taken);
                }
            }
            if eps_frei { let c = naechster(taken); add(0, c, 0, taken); }
        }
        out
    }
    /// The top league of every UEFA country with European places in the file.
    pub fn uefa_ligen(&self) -> Vec<(usize, &Land)> {
        let mut v: Vec<(usize, &Land)> = vec![];
        for l in 0..self.leagues.len() {
            if self.stufe_von(l) != 1 { continue; }
            let Some(land) = self.regel_land(l) else { continue };
            if land.verband != "UEFA" || land.europa.as_ref().map_or(true, |e| e.plaetze.is_empty()) || v.iter().any(|x| x.1.code == land.code) { continue; }
            v.push((l, land));
        }
        v
    }
    /// The places of every top league by the UEFA ranking with season `bis` as its last one, best country first (league,
    /// country code, places). The file lists the countries by rank: the first country of the ranking gets the first
    /// one's places and entry rounds and so on, so the number of clubs per round stays the same whoever moves. Like at
    /// UEFA the ranking of one season counts for the season after next: next season's places follow `season - 1`.
    pub fn europa_plaetze(&self, bis: i64) -> Vec<(usize, String, Vec<Platz>)> {
        let mut ligen = self.uefa_ligen();
        ligen.sort_by_key(|x| self.ligaregeln.land.iter().position(|y| y.code == x.1.code));
        let pakete: Vec<&Vec<Platz>> = ligen.iter().map(|x| &x.1.europa.as_ref().unwrap().plaetze).collect();
        let rang: std::collections::HashMap<String, usize> = crate::preise::uefa_laender_bis(self, bis).into_iter().enumerate().map(|(i, x)| (x.0, i)).collect();
        let mut folge: Vec<usize> = (0..ligen.len()).collect();
        folge.sort_by_key(|&i| rang.get(&self.leagues[ligen[i].0].land).copied().unwrap_or(usize::MAX));
        folge.into_iter().zip(&pakete).map(|(i, p)| (ligen[i].0, ligen[i].1.code.clone(), paket_fuer(p, hat_ligapokal(pakete[i])))).collect()
    }
    /// Performance places (EPS): the countries with the best average European points of this season.
    pub fn eps_berechnen(&self) -> Vec<String> {
        let ligen = self.uefa_ligen();
        let mut v: Vec<(String, f32)> = crate::preise::uefa_laender(self).into_iter()
            .filter_map(|(land, je, _)| Some((ligen.iter().find(|x| self.leagues[x.0].land == land)?.1.code.clone(), je[4]))).filter(|x| x.1 > 0.0).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.into_iter().take(self.ligaregeln.uefa.leistungsplaetze_eps).map(|x| x.0).collect()
    }
}
fn hat_ligapokal(p: &[Platz]) -> bool { p.iter().any(|x| x.plaetze.iter().any(|o| matches!(o, Ort::Pokal(s) if s == "ligapokal"))) }
/// A rank's places for a country: the league cup's place belongs to the country (England), not to the rank.
fn paket_fuer(p: &[Platz], ligapokal: bool) -> Vec<Platz> {
    let mut p = p.to_vec();
    let naechster = p.iter().flat_map(|x| &x.plaetze).filter_map(|o| if let Ort::Platz(n) = o { Some(*n) } else { None }).max().unwrap_or(0) + 1;
    match (hat_ligapokal(&p), ligapokal) {
        (true, false) => for o in p.iter_mut().flat_map(|x| x.plaetze.iter_mut()) { if matches!(o, Ort::Pokal(s) if s == "ligapokal") { *o = Ort::Platz(naechster); } },
        (false, true) => if let Some(o) = p.iter_mut().rev().find(|x| x.wettbewerb == crate::id("uecl")).and_then(|x| x.plaetze.last_mut()) { *o = Ort::Pokal(crate::id("ligapokal").into()); },
        _ => {}
    }
    p
}

/// The points of each club at the split: (club, before, after).
pub fn split_punkte(table: &[Row], s: &Split) -> Vec<(usize, i32, i32)> {
    let punkte = |i: usize| s.gruppen.iter().find(|g| i + 1 >= g.plaetze[0] && i + 1 <= g.plaetze[1]).map(|g| if g.punkte.is_empty() { s.punkte.as_str() } else { g.punkte.as_str() });
    table.iter().enumerate().map(|(i, r)| {
        let neu = match punkte(i).unwrap_or("") { "halbiert_aufgerundet" => (r.pts + 1).div_euclid(2), "halbiert_abgerundet" => r.pts.div_euclid(2), "neu" => 0, _ => r.pts };
        (r.club, r.pts, neu)
    }).collect()
}
pub fn split_gruppen(table: &[Row], s: &Split) -> Vec<Vec<usize>> {
    s.gruppen.iter().map(|g| table.iter().skip(g.plaetze[0].saturating_sub(1)).take((g.plaetze[1] + 1).saturating_sub(g.plaetze[0])).map(|r| r.club).collect()).collect()
}
/// A single round robin after a split (Scotland's five rounds): who plays at home, so that first every club has two or
/// three of them, then its season's home and away matches come out even (19/19), then the last two rounds are one at home and one away, then no
/// pair meets too often on the same ground. `vorher`: the matches before the split.
/// shortcut: tries every way for up to 15 matches (a group of six), a longer plan stays as it is; a real search when a league needs one.
fn heim_ausgleichen(vorher: &[Fixture], plan: &mut [(usize, usize, usize)]) {
    if plan.len() > 15 { return; }
    let mut clubs: Vec<usize> = plan.iter().flat_map(|p| [p.1, p.2]).collect();
    clubs.sort_unstable();
    clubs.dedup();
    let nr = |c: usize| clubs.binary_search(&c).unwrap();
    let start: Vec<i32> = clubs.iter().map(|&c| vorher.iter().map(|f| (f.h == c) as i32 - (f.a == c) as i32).sum()).collect();
    let spiele: Vec<(usize, usize, usize, i32)> = plan.iter().map(|&(rd, h, a)| (rd, nr(h), nr(a), vorher.iter().map(|f| ((f.h, f.a) == (h, a)) as i32 - ((f.h, f.a) == (a, h)) as i32).sum())).collect();
    let schluss = plan.iter().map(|p| p.0).max().unwrap_or(0).saturating_sub(1);
    let kosten = |m: &u32| {
        let (mut neu, mut letzte, mut paare) = (vec![0i32; clubs.len()], vec![0i32; clubs.len()], 0);
        for (i, &(rd, h, a, p)) in spiele.iter().enumerate() {
            let v = if m >> i & 1 == 0 { 1 } else { -1 };
            neu[h] += v; neu[a] -= v;
            if rd >= schluss { letzte[h] += v; letzte[a] -= v; }
            paare += (p + v).pow(2);
        }
        (neu.iter().map(|x| x * x).sum::<i32>(), neu.iter().zip(&start).map(|(x, y)| (x + y).pow(2)).sum::<i32>(), letzte.iter().map(|x| x * x).sum::<i32>(), paare)
    };
    let beste = (0..1u32 << plan.len()).min_by_key(kosten).unwrap_or(0);
    for (i, p) in plan.iter_mut().enumerate() { if beste >> i & 1 == 1 { *p = (p.0, p.2, p.1); } }
}
/// Circle method: (round, home, away) for `runden` rounds; every second round robin swaps home and away.
/// Rounds of one round robin: an odd league needs one more, each club sits out once.
pub fn runden_je_durchgang(n: usize) -> usize { (n + n % 2).saturating_sub(1) }
pub fn rundenplan(ts: &[usize], runden: usize) -> Vec<(usize, usize, usize)> {
    if ts.len() < 2 { return vec![]; }
    // an odd league gets a free slot (usize::MAX): the circle method only pairs everyone with an even number (with 17 clubs
    // each met only 8 others, four times a season: Regionalliga Nordost); in the fixed first place home and away
    // still alternate (at the end: three home matches in a row around the free round)
    let mut arr = ts.to_vec();
    if arr.len() % 2 == 1 { arr.insert(0, usize::MAX); }
    let n = arr.len();
    let half = n - 1;
    let mut paare: Vec<Vec<(usize, usize)>> = vec![];
    for round in 0..half {
        // home and away swap every round for each slot: a club moving along one side then alternates (with (round + i) it
        // kept the same side round after round, Fabian 23.11.: six away matches in a row)
        paare.push((0..n / 2).map(|i| { let (a, b) = (arr[i], arr[n - 1 - i]); if round % 2 == 0 { (a, b) } else { (b, a) } }).collect());
        let last = arr.pop().unwrap();
        arr.insert(1, last);
    }
    (0..runden).flat_map(|rd| paare[rd % half].iter().filter(|p| p.0 != usize::MAX && p.1 != usize::MAX).map(move |&(h, a)| if (rd / half) % 2 == 0 { (rd, h, a) } else { (rd, a, h) }).collect::<Vec<_>>()).collect()
}

impl Career {
    /// Career start and load: the league rules (the career folder's own file wins) and corrections of the second-team
    /// list (zweite_mannschaften.json in the career folder: {"paare": {"second": "first", "not a second team": ""}}).
    pub fn ligaregeln_laden(&mut self) {
        let dir = self.karriere_dir();
        let (d, fehler) = laden(&dir);
        self.world.ligaregeln = d;
        if let Some(e) = fehler { self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), crate::inhalt::t("ui.ligaregeln.ligaregeln_aus_der_karriere_nicht"), &crate::tf!("ui.ligaregeln.es_gelten_die_eingebauten_regeln", e), crate::game::Action::None); }
        let Ok(t) = std::fs::read_to_string(dir.join("zweite_mannschaften.json")) else { return };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) else { return };
        let Some(o) = v["paare"].as_object() else { return };
        let finde = |n: &str| self.world.clubs.iter().position(|c| c.name == n);
        let paare: Vec<(Option<usize>, Option<usize>)> = o.iter().map(|(k, w)| (finde(k), w.as_str().and_then(|w| finde(w)))).collect();
        for (z, e) in paare {
            let Some(z) = z else { continue };
            self.world.zweite.retain(|x| x.0 != z);
            if let Some(e) = e { self.world.zweite.push((z, e)); }
        }
    }
}

#[cfg(test)]
mod tests {
    /// Every pair meets once per round robin, once at home per double; odd leagues (Regionalliga Nordost, 17 clubs) too.
    fn paarungen_pruefen(fx: &[(usize, usize, usize)], ts: &[usize], runden: usize) {
        let mut z: std::collections::HashMap<(usize, usize), usize> = Default::default();
        let mut tag: std::collections::HashSet<(usize, usize)> = Default::default();
        for &(rd, h, a) in fx { *z.entry((h, a)).or_default() += 1; assert!(tag.insert((rd, h)) && tag.insert((rd, a)), "one match per round"); }
        let n = ts.len();
        for &h in ts { for &a in ts { if h != a { assert_eq!(z.get(&(h, a)).copied().unwrap_or(0) + z.get(&(a, h)).copied().unwrap_or(0), runden, "{n} clubs: {h}-{a}"); } } }
        if runden == 2 { assert!(z.values().all(|&k| k == 1), "{n} clubs: each at home once"); }
    }
    /// Every league of the Gigapack world against fl26world.txt (clubs, legs, split, poff) and what CalcioM plays:
    /// CALCIOM_MODUS_AUS=<file.tsv>, one row per league.
    #[test]
    #[ignore]
    fn gigapack_modus_liste() {
        let wd = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack");
        let text = std::fs::read_to_string(wd.join("fl26world.txt")).unwrap();
        let feld = |z: &str, k: &str| z.split_whitespace().find_map(|x| x.strip_prefix(&format!("{k}="))).unwrap_or("").to_string();
        let mut w = crate::world::World::from_pesdb(&wd.join("common/etc/pesdb"), 3).unwrap();
        let mut aus = String::from("fl_id\tname\tland\tstufe\tn_welt\tfl_clubs\tfl_legs\tfl_promote\tfl_demote\tfl_split\tfl_poff\tregel_liga\tdatei_vereine\tdatei_runden\tdatei_split\tsplit_aktiv\tendrunde\tplayoffs\trelegation\tplayout\tauf\tab\tspiele_je_team\tsicher\n");
        let namen: std::collections::HashSet<&str> = text.lines().filter_map(|z| z.strip_prefix("league ")).filter_map(|z| z.split_once("name=")).map(|x| x.1.trim()).collect();
        let basis: Vec<String> = w.leagues.iter().filter(|x| !namen.contains(x.name.as_str())).map(|x| format!("league - name={}", x.name)).collect();
        for z in text.lines().filter(|z| z.starts_with("league ")).chain(basis.iter().map(|x| x.as_str())) {
            let id = z.split_whitespace().nth(1).unwrap().to_string();
            let name = z.split_once("name=").map(|x| x.1.trim()).unwrap_or("");
            let fl_split = text.lines().find(|y| y.starts_with(&format!("split {id} "))).map(|y| feld(y, "groups").split(',').count().to_string()).unwrap_or_default();
            let fl_poff: Vec<String> = text.lines().filter(|y| y.starts_with("poff ") && (feld(y, "up") == id || feld(y, "low") == id)).map(|y| if feld(y, "up") == id { format!("oben:{}", feld(y, "entry")) } else { format!("unten:{}", feld(y, "entry")) }).collect();
            let Some(l) = w.leagues.iter().position(|x| x.name == name) else { aus += &format!("{id}\t{name}\tFEHLT IN WELT\n"); continue };
            w.make_fixtures(l);
            let r = w.regel(l);
            let g = w.regel_liga(l).cloned();
            let lg = &w.leagues[l];
            let spiele = lg.teams.first().map_or(0, |&t| lg.fixtures.iter().filter(|f| f.h == t || f.a == t).count());
            aus += &format!("{id}\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{fl_split}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{spiele}\t{}\n",
                lg.land, w.stufe_von(l), lg.teams.len(), feld(z, "clubs"), feld(z, "legs"), feld(z, "promote"), feld(z, "demote"), fl_poff.join(" "),
                g.as_ref().map_or("-".to_string(), |g| g.name.clone()), r.vereine.map_or("-".into(), |v| v.to_string()), g.as_ref().and_then(|g| g.runden).map_or("-".into(), |v| v.to_string()),
                r.split.as_ref().map_or("-".into(), |s| format!("nach {} {:?}", s.nach_spieltagen, s.gruppen.iter().map(|g| g.plaetze).collect::<Vec<_>>())),
                w.split_fuer(l).is_some(), w.endrunde(l).map_or("-".into(), |k| k.to_string()),
                r.playoffs.as_ref().map_or("-".into(), |p| format!("{:?} auf {} {}", p.plaetze, p.aufsteiger, p.format)),
                r.relegation.as_ref().map_or("-".into(), |p| format!("{} {}", p.platz, p.format)),
                r.playout.as_ref().map_or("-".into(), |p| format!("{:?} ab {}", p.plaetze, p.absteiger)), r.auf, r.ab, r.sicher);
        }
        std::fs::write(std::env::var("CALCIOM_MODUS_AUS").unwrap(), aus).unwrap();
    }
    /// A pack for one world: fields over the league of the tier, the rest kept; welt_name an entry of its own.
    #[test]
    fn paket_fuer_eine_welt() {
        let mut d: toml::Value = toml::from_str(include_str!("../daten/ligaregeln.toml")).unwrap();
        super::paket_anwenden(&mut d, r#"
[[liga]]
land = "Schottland"
stufe = 2
runden = 4
[[liga]]
land = "Dänemark"
stufe = 3
welt_name = "2. division"
split = { nach_spieltagen = 20, gruppen = [{ name = "Aufstieg", plaetze = [1, 6] }, { name = "Abstieg", plaetze = [7, 12] }] }
[[liga]]
land = "Nirgendwo"
stufe = 1
runden = 3
"#);
        let d: super::Datei = d.try_into().unwrap();
        let land = |n: &str| d.land.iter().find(|x| x.name == n).unwrap();
        let sco: Vec<_> = land("Schottland").liga.iter().filter(|g| g.stufe == 2).collect();
        assert_eq!((sco.len(), sco[0].runden), (1, Some(4)), "over the entry of the tier");
        assert!(sco[0].relegation.is_some(), "the rest stays");
        let dk = &land("Dänemark").liga;
        assert_eq!(dk[0].welt_name, "2. division");
        assert_eq!(dk[0].split.as_ref().unwrap().nach_spieltagen, 20);
        assert_eq!(dk.iter().filter(|g| g.stufe == 3).count(), 2, "the tier's own entry stays for other worlds");
        let mut w = crate::world::testwelt(3);
        w.ligaregeln = std::sync::Arc::new(d);
        let l = w.leagues.iter().position(|x| w.leagues.iter().all(|u| u.ueber.as_deref() != Some(x.key.as_str()))).unwrap();
        w.leagues[l].key = "DK2".into();
        w.leagues[l].land = "Dänemark".into();
        w.leagues[l].land_nr = 0;
        w.leagues[l].stufe = 3;
        w.leagues[l].name = "2. division".into();
        assert_eq!(w.regel(l).split.map(|s| s.nach_spieltagen), Some(20), "the world's league finds its entry by name");
        w.leagues[l].name = "Andere Liga".into();
        assert_eq!(w.regel(l).split.map(|s| s.nach_spieltagen), Some(22), "another league of the tier: the built-in entry");
    }
    /// The pack liga-regeln-gigapack (data repo next to this one), read as the program reads it, on the real Gigapack world, with the built-in corrections
    /// (Scotland, Switzerland four rounds; Serbia 2, Denmark 3 split).
    #[test]
    fn gigapack_mit_paket_und_regeln() {
        let wd = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack");
        if crate::pakete::echt("regeln/ligaregeln_welt.toml").is_none() { eprintln!("ÜBERSPRUNGEN: Paket liga-regeln-gigapack fehlt"); return; } // roh
        if !crate::fl27::echte_welt(&wd) { eprintln!("ÜBERSPRUNGEN: keine Gigapack-Welt"); return; }
        let mut w = crate::world::World::from_pesdb(&wd.join("common/etc/pesdb"), 3).unwrap();
        w.ligaregeln = super::eingebaut();
        let mut spiele = |name: &str| { let l = w.leagues.iter().position(|x| x.name == name).unwrap_or_else(|| panic!("{name}")); w.make_fixtures(l); let t = w.leagues[l].teams[0]; (w.leagues[l].fixtures.iter().filter(|f| f.h == t || f.a == t).count(), w.split_fuer(l).map(|s| s.nach_spieltagen)) };
        for (name, soll) in [("Scottish Championship", (36, None)), ("Scottish League Two", (36, None)), ("Challenge League", (36, None)), ("Jordanian Pro League", (27, None)),
            ("Brasileirão Série C", (19, None)), ("Saudi Second Division", (31, None)), ("Primera C", (18, None)), ("Prva liga Srbije", (30, Some(30))), ("2. division", (22, Some(22))), ("Liga 2 România", (21, Some(21)))] {
            assert_eq!(spiele(name), soll, "{name}");
        }
        assert_eq!(spiele("Regionalliga Nordost"), (32, None), "untouched");
    }
    #[test]
    fn rundenplan_jeder_gegen_jeden() {
        for n in 2..=21 {
            let ts: Vec<usize> = (0..n).map(|i| 100 + i).collect();
            let r = super::runden_je_durchgang(n);
            paarungen_pruefen(&super::rundenplan(&ts, 2 * r), &ts, 2);
            paarungen_pruefen(&super::rundenplan(&ts, 4 * r), &ts, 4);
        }
    }
    /// The Regionalliga Nordost of the Gigapack world (17 clubs): with the real world on the disk, a whole season.
    #[test]
    fn regionalliga_nordost_gigapack() {
        let w = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack");
        if !crate::fl27::echte_welt(&w) { eprintln!("ÜBERSPRUNGEN: keine Gigapack-Welt"); return; }
        let mut w = crate::world::World::from_pesdb(&w.join("common/etc/pesdb"), 3).unwrap();
        let mut ungerade = 0;
        for l in 0..w.leagues.len() {
            if w.endrunde(l).is_some() { continue; }
            w.make_fixtures(l);
            if !w.leagues[l].turniere.is_empty() { continue; } // conferences, two halves: plans of their own (turniere.rs tests)
            if let Some(s) = w.split_fuer(l) {
                // before the split: whole round robins, every pair alike (Belgium 18, Bulgaria 14, Wales 16 clubs)
                let n = w.leagues[l].teams.len();
                let r = super::runden_je_durchgang(n);
                assert_eq!(s.nach_spieltagen % r, 0, "{}", w.leagues[l].name);
                let mut z: std::collections::HashMap<(usize, usize), usize> = Default::default();
                for f in &w.leagues[l].fixtures { *z.entry((f.h.min(f.a), f.h.max(f.a))).or_default() += 1; }
                assert!(z.len() == n * (n - 1) / 2 && z.values().all(|&k| k == s.nach_spieltagen / r), "{}: {:?}", w.leagues[l].name, z.values().collect::<std::collections::HashSet<_>>());
                continue;
            }
            let ts = w.leagues[l].teams.clone();
            ungerade += ts.len() % 2;
            let tage: Vec<u32> = { let mut d: Vec<u32> = w.leagues[l].fixtures.iter().map(|f| f.day).collect(); d.sort(); d.dedup(); d };
            let fx: Vec<(usize, usize, usize)> = w.leagues[l].fixtures.iter().map(|f| (tage.binary_search(&f.day).unwrap(), f.h, f.a)).collect();
            paarungen_pruefen(&fx, &ts, w.regel(l).runden);
        }
        let l = w.leagues.iter().position(|x| x.name == "Regionalliga Nordost").expect("Regionalliga Nordost");
        assert_eq!(w.leagues[l].teams.len(), 17);
        assert!(ungerade > 0);
        // a save from before: the old plan (17 clubs, 32 rounds) is made anew while nothing is played, else it stays
        assert!(w.spielplan_ungerade_nachtragen().is_empty(), "right plans stay");
        let alt = |w: &mut crate::world::World| { let ts = w.leagues[l].teams.clone(); let d = w.spieltage(l); w.leagues[l].fixtures = super::rundenplan(&ts[..16], 30).into_iter().map(|(rd, h, a)| super::Fixture { day: d[rd], h, a, hg: -1, ag: -1, zeit: 0 }).collect(); };
        alt(&mut w);
        assert_eq!(w.spielplan_ungerade_nachtragen(), vec![l]);
        assert_eq!(w.leagues[l].fixtures.len(), 17 * 16);
        alt(&mut w);
        w.leagues[l].fixtures[0].hg = 1;
        w.leagues[l].fixtures[0].ag = 0;
        assert!(w.spielplan_ungerade_nachtragen().is_empty(), "a season under way keeps its plan");
    }
    /// Fabian 25.11.: a Bundesliga round spreads over Friday to Sunday with real kick-off times; nobody plays twice a day.
    #[test]
    fn anstoss_wie_echt() {
        let mut w = crate::world::testwelt(3);
        let l = 0;
        w.leagues[l].land = "Deutschland".into();
        w.leagues[l].stufe = 1;
        w.make_fixtures(l);
        w.anstoss_verteilen(l);
        let fx = &w.leagues[l].fixtures;
        assert!(fx.iter().all(|f| f.zeit > 0));
        let wt: std::collections::BTreeSet<usize> = fx.iter().map(|f| crate::date::weekday(f.day)).collect();
        assert!(wt.contains(&4) && wt.contains(&5) && wt.contains(&6), "Friday, Saturday and Sunday: {wt:?}");
        for f in fx { assert_eq!(fx.iter().filter(|g| g.day == f.day && (g.h == f.h || g.a == f.h || g.h == f.a || g.a == f.a)).count(), 1); }
        assert_eq!(super::zeit_text(20 * 60 + 30), "20:30");
    }

    /// Fabian 30.11.: a tidy calendar. Every league with an entry: few midweek rounds, the strongest match of a Bundesliga
    /// weekend in the top slot, the last day at one time, nobody on two days in a row.
    #[test]
    fn kalender_ordentlich() {
        let mut w = crate::world::testwelt(7);
        for l in 0..w.leagues.len() { w.make_fixtures(l); w.anstoss_verteilen(l); }
        let zeigen = std::env::var("CALCIOM_ZEIGEN").is_ok();
        let (mut bl, mut ohne) = (false, vec![]);
        for l in 0..w.leagues.len() {
            let lg = &w.leagues[l];
            if w.anstoss_eintrag(l).is_none() { ohne.push(format!("{} {}", lg.land, lg.stufe)); continue; }
            let mut tage: std::collections::HashMap<usize, Vec<u32>> = Default::default();
            for f in &lg.fixtures { assert!(f.zeit > 0); for c in [f.h, f.a] { tage.entry(c).or_default().push(f.day); } }
            let (mut eng, mut spiele) = (0, 0);
            for v in tage.values_mut() { v.sort_unstable(); spiele += v.len(); eng += v.windows(2).filter(|x| x[1] < x[0] + 2).count(); }
            let woche = lg.fixtures.iter().filter(|f| (1..=3).contains(&crate::date::weekday(f.day))).count() as f32 / lg.fixtures.len().max(1) as f32;
            if zeigen { let x = |v: Option<&crate::world::Fixture>| v.map_or(String::new(), |f| crate::date::short(0, f.day)); eprintln!("{} {} ({} Spiele, {} bis {}): unter der Woche {:.0} %, eng {eng}", lg.land, lg.stufe, lg.fixtures.len(), x(lg.fixtures.first()), x(lg.fixtures.last()), woche * 100.0); }
            assert!(eng * 200 <= spiele, "{} {}: {eng} of {spiele} on consecutive days", lg.land, lg.stufe);
            if lg.land == "Deutschland" && lg.stufe == 1 {
                bl = true;
                assert!(woche < 0.12, "Bundesliga midweek {woche}");
                let letzte: Vec<_> = lg.fixtures.iter().filter(|f| f.day == lg.fixtures.last().unwrap().day).collect();
                assert!(letzte.len() == lg.teams.len() / 2 && letzte.iter().all(|f| f.zeit == 15 * 60 + 30), "last day together");
                let top: Vec<_> = lg.fixtures.iter().filter(|f| crate::date::weekday(f.day) == 5 && f.zeit == 18 * 60 + 30).collect();
                assert!(top.len() >= 25, "a top match most weekends: {}", top.len());
                let st = |f: &crate::world::Fixture| w.club(f.h).level + w.club(f.a).level;
                let alle = lg.fixtures.iter().map(st).sum::<f32>() / lg.fixtures.len() as f32;
                assert!(top.iter().map(|f| st(f)).sum::<f32>() / top.len() as f32 > alle + 1.0, "the strongest pairing plays at 18:30");
                for &c in &lg.teams { assert!(top.iter().filter(|f| f.h == c || f.a == c).count() <= 14, "nobody always plays the top match"); }
                assert!(lg.fixtures.iter().filter(|f| crate::date::weekday(f.day) == 5 && f.zeit == 15 * 60 + 30).count() > 100);
            }
        }
        if zeigen { eprintln!("ohne Eintrag: {ohne:?}"); }
        assert!(bl);
    }
    /// Fabian 02.12.: a Champions League evening has early and late matches (18:45 and 21:00 CET), an English home
    /// match shows the local time, the Europa League plays at both times, a Premier League weekend spreads.
    #[test]
    fn anstoss_europa_und_premier_league() {
        let mut w = crate::world::testwelt(3);
        let l = w.leagues.iter().position(|x| x.land == "England" && x.stufe == 1).unwrap_or(0);
        w.leagues[l].land = "England".into();
        w.leagues[l].stufe = 1;
        w.setup_cups(None);
        let land = |c: usize| w.leagues[w.clubs[c].league].land.clone();
        let mez = |z: u16, c: usize| z as i64 - 60 * crate::regeln::wert_oder("anstoss", &format!("zeitzone.{}", land(c))).and_then(|v| v.as_i64()).unwrap_or(0); // roh
        for kind in [1u8, 2] {
            let cup = w.cups.iter().find(|c| c.kind == kind).unwrap();
            let mut abende: std::collections::HashMap<u32, std::collections::BTreeSet<i64>> = Default::default();
            for x in cup.fx.iter().filter(|x| x.stage < 10) { abende.entry(x.f.day).or_default().insert(mez(x.f.zeit, x.f.h)); }
            assert!(abende.values().all(|z| z.is_subset(&[18 * 60 + 45, 21 * 60].into())), "{}: {abende:?}", cup.name);
            assert!(abende.values().filter(|z| z.len() == 2).count() * 2 >= abende.len(), "{}: early and late on most evenings {abende:?}", cup.name);
        }
        let cl = w.cups.iter().find(|c| c.kind == 1).unwrap();
        let england: Vec<u16> = cl.fx.iter().filter(|x| land(x.f.h) == "England" && x.stage < 10).map(|x| x.f.zeit).collect();
        assert!(!england.is_empty() && england.iter().all(|&z| z == 17 * 60 + 45 || z == 20 * 60), "{england:?}");
        let fx = &w.leagues[l].fixtures;
        let wochenende: Vec<_> = fx.iter().filter(|f| matches!(crate::date::weekday(f.day), 4 | 5 | 6 | 0)).collect();
        let sa15 = wochenende.iter().filter(|f| crate::date::weekday(f.day) == 5 && f.zeit == 15 * 60).count();
        let zeiten: std::collections::BTreeSet<(usize, u16)> = wochenende.iter().map(|f| (crate::date::weekday(f.day), f.zeit)).collect();
        assert!(sa15 * 2 < wochenende.len() && zeiten.len() >= 6, "{sa15} of {} on Saturday 15:00, {zeiten:?}", wochenende.len());
        assert!(zeiten.iter().any(|z| z.0 == 4) && zeiten.iter().any(|z| z.0 == 0), "Friday and Monday sometimes: {zeiten:?}");
    }
    /// An older save (every time 0): the future matches get their times, nothing played, today or tomorrow changes,
    /// no match lands before the day after tomorrow, nobody plays twice within a day.
    #[test]
    fn anstoss_nachtrag_nur_kuenftig() {
        let mut w = crate::world::testwelt(5);
        // as an old save: the league rounds on their plain days without a time
        for l in 0..w.leagues.len() { w.make_fixtures(l); }
        w.day = 91;
        for l in w.leagues.iter_mut() { for f in l.fixtures.iter_mut() { f.zeit = 0; if f.day <= 91 { f.hg = 1; f.ag = 0; } } }
        for c in w.cups.iter_mut() { for x in c.fx.iter_mut() { x.f.zeit = 0; if x.f.day <= 91 { x.f.hg = 1; x.f.ag = 0; } } }
        let alt = |w: &crate::world::World| { let mut v: Vec<(usize, usize, u32, u16)> = w.leagues.iter().flat_map(|l| l.fixtures.iter()).chain(w.cups.iter().flat_map(|c| c.fx.iter().map(|x| &x.f))).filter(|f| f.day < 93).map(|f| (f.h, f.a, f.day, f.zeit)).collect(); v.sort(); v };
        // days on which a club has two matches (from the day after tomorrow)
        let doppelt = |w: &crate::world::World| {
            let mut tage: std::collections::HashMap<usize, Vec<u32>> = Default::default();
            for f in w.leagues.iter().flat_map(|l| l.fixtures.iter()).chain(w.cups.iter().flat_map(|c| c.fx.iter().map(|x| &x.f))) { for c in [f.h, f.a] { tage.entry(c).or_default().push(f.day); } }
            tage.values_mut().map(|v| { v.sort_unstable(); v.windows(2).filter(|x| x[0] >= 93 && x[1] == x[0]).count() }).sum::<usize>()
        };
        let (vorher, doppelt_vorher) = (alt(&w), doppelt(&w));
        let n = w.anstoss_nachtragen();
        assert!(n > 0 && w.anstoss_neu);
        assert_eq!(alt(&w), vorher, "played, today and tomorrow unchanged");
        assert!(w.leagues.iter().flat_map(|l| l.fixtures.iter()).chain(w.cups.iter().flat_map(|c| c.fx.iter().map(|x| &x.f))).all(|f| f.day < 93 || f.zeit > 0), "every future match has a time");
        assert!(doppelt(&w) <= doppelt_vorher, "no new match on a day a club already plays");
        assert_eq!(w.anstoss_nachtragen(), 0, "a second run changes nothing");
    }
    /// A pack's fixture list: taken for a league with exactly these clubs in its season, else the own plan.
    #[test]
    fn spielplan_aus_paket() {
        let mut w = crate::world::testwelt(3);
        let l = w.leagues.iter().position(|x| x.land == "Deutschland" && x.stufe == 1).unwrap();
        let t = w.leagues[l].teams.clone();
        let spiele: Vec<serde_json::Value> = super::rundenplan(&t, 2 * (t.len() - 1)).into_iter().map(|(r, h, a)| serde_json::json!([28 + 7 * r as u32, if r == 0 { "19:17" } else { "" }, w.clubs[h].id, w.clubs[a].id])).collect();
        let datei = |spiele: &[serde_json::Value], saison: u32| serde_json::json!({"saison": saison, "laenderspielpausen": [[51, 57], [58, 66], [100, 108], [233, 241]], "europa": vec![vec![40; 10]; 3], "ligen": [{"land": "Deutschland", "stufe": 1, "spiele": spiele}]}).to_string();
        w.spielplan_setzen(&datei(&spiele, 2026));
        assert_eq!(w.pausen()[0], (82, 88));
        w.make_fixtures(l);
        w.anstoss_verteilen(l);
        let fx = &w.leagues[l].fixtures;
        assert_eq!(fx.len(), spiele.len());
        assert_eq!(fx.iter().filter(|f| f.day == 59 && f.zeit == 19 * 60 + 17).count(), t.len() / 2, "the pack's own time stays");
        assert!(fx.iter().all(|f| f.zeit > 0), "matches without a time get one");
        // a list that does not fit the league: the own plan, no crash
        w.spielplan_setzen(&datei(&spiele[1..], 2026));
        w.make_fixtures(l);
        assert_eq!(w.leagues[l].fixtures.len(), spiele.len());
        for kaputt in ["", "{}", &datei(&spiele, 2025)] { w.spielplan_setzen(kaputt); assert!(w.echter_plan.is_none()); }
        // the next season is CalcioM's own again
        w.spielplan_setzen(&datei(&spiele, 2026));
        w.season = 1;
        assert_eq!(w.pausen(), crate::world::INTL_BREAKS);
    }
    /// Checks a pack's real list: CALCIOM_SPIELPLAN=<spielplan.json>; which leagues take it, and who plays on consecutive days.
    #[test]
    #[ignore]
    fn spielplan_pruefen() {
        let text = std::fs::read_to_string(std::env::var("CALCIOM_SPIELPLAN").unwrap()).unwrap();
        let mut w = crate::world::testwelt(7);
        w.spielplan_setzen(&text);
        let p = w.echter_plan.clone().expect("the list reads");
        w.cups.clear();
        for l in 0..w.leagues.len() { w.make_fixtures(l); }
        w.setup_cups(None);
        for x in &p.ligen {
            let l = w.leagues.iter().position(|g| g.land == x.land && g.stufe == x.stufe).unwrap();
            let fx = &w.leagues[l].fixtures;
            let erstes = &x.spiele[0];
            assert!(w.spielplan_echt(l).is_some() && fx.len() == x.spiele.len(), "{} {}", x.land, x.stufe);
            assert!(fx.iter().any(|f| w.clubs[f.h].id == erstes.2 && w.clubs[f.a].id == erstes.3 && f.day.abs_diff(erstes.0) <= 2));
            let busy: std::collections::HashSet<(usize, u32)> = w.cups.iter().flat_map(|c| c.fx.iter().flat_map(|y| [(y.f.h, y.f.day), (y.f.a, y.f.day)])).collect();
            let (mut gleich, mut neben, mut pause) = (0, 0, 0);
            for f in fx { for c in [f.h, f.a] { gleich += busy.contains(&(c, f.day)) as u32; neben += (busy.contains(&(c, f.day + 1)) || busy.contains(&(c, f.day.saturating_sub(1)))) as u32; } pause += w.pausen().iter().any(|(a, b)| f.day >= *a && f.day <= *b) as u32; }
            let mut t: std::collections::HashMap<usize, Vec<u32>> = Default::default();
            for f in fx { for c in [f.h, f.a] { t.entry(c).or_default().push(f.day); } }
            let eng: usize = t.values_mut().map(|v| { v.sort_unstable(); v.windows(2).filter(|x| x[1] < x[0] + 2).count() }).sum();
            eprintln!("P {} {}: {} Spiele, am Pokaltag {gleich}, Tag daneben {neben}, in Pausen {pause}, Liga an Folgetagen {eng}", x.land, x.stufe, fx.len());
        }
        for c in w.cups.iter().filter(|c| (1..=3).contains(&c.kind)) { let mut d: Vec<String> = c.fx.iter().map(|x| crate::date::short(0, x.f.day)).collect(); d.dedup(); eprintln!("P {} {:?}", c.name, d); }
    }
    #[test]
    fn heim_und_auswaerts_wechseln_sich_ab() {
        // no club plays more than two home or two away matches in a row in a double round robin
        for n in [10usize, 17, 18, 20] {
            let ts: Vec<usize> = (0..n).collect();
            let r = super::runden_je_durchgang(n);
            let plan = super::rundenplan(&ts, 2 * r);
            for t in 0..n {
                let folge: Vec<bool> = (0..2 * r).filter_map(|rd| plan.iter().find(|x| x.0 == rd && (x.1 == t || x.2 == t)).map(|x| x.1 == t)).collect();
                let mut serie = 1; let mut max = 1;
                for k in 1..folge.len() { if folge[k] == folge[k - 1] { serie += 1; max = max.max(serie); } else { serie = 1; } }
                assert!(max <= 2, "{n} clubs, club {t}: {max} in a row {folge:?}");
                assert_eq!(folge.iter().filter(|x| **x).count(), n - 1, "half at home");
            }
        }
    }

    use super::*;
    fn welt() -> World { let mut w = crate::world::testwelt(5); w.zweite.clear(); w }
    fn liga(w: &World, k: &str) -> usize { w.leagues.iter().position(|l| l.key == k).unwrap() }
    fn als(w: &mut World, l: usize, land: &str, stufe: u8, ueber: Option<usize>) {
        w.leagues[l].land = land.into();
        w.leagues[l].stufe = stufe;
        w.leagues[l].ueber = ueber.map(|u| w.leagues[u].key.clone());
    }
    /// A final table in the order of the team list: club j gets 100 − j points.
    fn ordnen(w: &mut World, l: usize) -> Vec<usize> {
        let t = w.leagues[l].teams.clone();
        w.leagues[l].fixtures.clear();
        w.leagues[l].deduct = t.iter().enumerate().map(|(j, &c)| (c, j as i32 - 100)).collect();
        t
    }
    fn deutschland() -> (World, [usize; 3]) {
        let mut w = welt();
        let (bl, zwei, drei) = (liga(&w, "GERMANY_D1_LEAGUE"), liga(&w, "FL_011_LEAGUE"), liga(&w, "FL_049_LEAGUE"));
        als(&mut w, zwei, "Deutschland", 2, Some(bl));
        als(&mut w, drei, "Deutschland", 3, Some(zwei));
        (w, [bl, zwei, drei])
    }
    fn tabellen(w: &World) -> Vec<Vec<Row>> { (0..w.leagues.len()).map(|l| w.table(l)).collect() }

    #[test]
    fn relegation_wird_echt_gespielt() {
        let (mut w, [bl, zwei, _]) = deutschland();
        let t1 = ordnen(&mut w, bl);
        let t2 = ordnen(&mut w, zwei);
        for l in 0..w.leagues.len() { w.leagues[l].fixtures.clear(); }
        w.day = crate::world::LEAGUE_END;
        w.entscheidungen_planen();
        // the 16th of the Bundesliga against the 3rd of the 2. Bundesliga: two real matches, nothing decided yet
        let ci = w.cups.iter().position(|c| c.kind == 5 && c.key == w.leagues[bl].key).expect("Relegation als Wettbewerb");
        assert_eq!(w.cups[ci].fx.len(), 2);
        assert!(w.cups[ci].fx.iter().all(|x| [t1[15], t2[2]].contains(&x.f.h) && x.f.day > crate::world::LEAGUE_END));
        w.entscheidungen_planen();
        assert_eq!(w.cups[ci].fx.len(), 2, "nie doppelt angesetzt");
        // play the days; the season end takes the winner of the real matches
        for d in w.day..crate::date::SEASON_DAYS { w.day = d; w.cup_day(d, OFFEN); w.entscheidungen_planen(); }
        assert!(w.cups[ci].fx.iter().all(|x| x.f.hg >= 0));
        let sieger = w.winner_of(ci, 33, t1[15], t2[2]);
        let wechsel = w.saisonwechsel(&tabellen(&w));
        let rel = wechsel.iter().find(|x| x.grund == "Relegation" && x.oben == bl); // the Bundesliga tie (the 2. Bundesliga has one too)
        assert_eq!(rel.is_some(), sieger == t2[2], "Relegation folgt dem echten Ergebnis");
        assert!(w.entscheid.is_empty());
    }

    /// Discord 07.12. (Ukraine, Romania, Czechia, Georgia …): two places play relegation ties, the higher one against
    /// the weaker challenger; both are real matches and decide who goes down. No zone where nothing is below.
    #[test]
    fn zwei_relegationsplaetze() {
        let (mut w, [bl, zwei, drei]) = deutschland();
        let ger = std::sync::Arc::make_mut(&mut w.ligaregeln).land.iter_mut().find(|l| l.code == "GER").unwrap(); // roh
        let r = ger.liga.iter_mut().find(|g| g.stufe == 1).unwrap().relegation.as_mut().unwrap();
        r.platz = 15;
        r.anzahl = Some(2);
        assert_eq!(w.regel(bl).relegation.unwrap().plaetze().collect::<Vec<_>>(), vec![15, 16]);
        let t1 = ordnen(&mut w, bl);
        let t2 = ordnen(&mut w, zwei);
        for l in 0..w.leagues.len() { w.leagues[l].fixtures.clear(); }
        w.day = crate::world::LEAGUE_END;
        w.entscheidungen_planen();
        let ci = w.cups.iter().position(|c| c.kind == 5 && c.key == w.leagues[bl].key).expect("Relegation als Wettbewerb");
        let paar = |a: usize, b: usize| w.cups[ci].fx.iter().filter(|x| (x.f.h, x.f.a) == (a, b) || (x.f.h, x.f.a) == (b, a)).count();
        assert_eq!((paar(t1[14], t2[3]), paar(t1[15], t2[2])), (2, 2), "15th against the 4th, 16th against the 3rd, two legs each");
        for d in w.day..crate::date::SEASON_DAYS { w.day = d; w.cup_day(d, OFFEN); w.entscheidungen_planen(); }
        let unten: Vec<bool> = [(t1[14], t2[3]), (t1[15], t2[2])].iter().map(|&(a, b)| w.winner_of(ci, 33, a, b) == b).collect();
        let wechsel = w.saisonwechsel(&tabellen(&w));
        assert_eq!(wechsel.iter().filter(|x| x.grund == "Relegation" && x.oben == bl).count(), unten.iter().filter(|x| **x).count());
        assert_eq!(w.leagues[bl].teams.len(), 18);
        assert!(w.hat_unter(zwei) && !w.hat_unter(drei) || w.hat_unter(drei));
    }
    /// TicTac 20.12.: the Championship has six play-off places from 2026/27; League One keeps four.
    #[test]
    fn meister_sobald_keiner_mehr_aufholt() {
        let mut w = crate::world::testwelt(3);
        let c = w.leagues[0].teams[0];
        for f in &mut w.leagues[0].fixtures { f.hg = -1; f.ag = -1; }
        assert_eq!(w.meister_sicher(0), None);
        let n = w.leagues[0].fixtures.len();
        for f in w.leagues[0].fixtures.iter_mut().take(n - 2) { (f.hg, f.ag) = if f.a == c { (0, 3) } else if f.h == c { (3, 0) } else { (1, 1) }; }
        assert_eq!(w.meister_sicher(0), Some(c));
    }
    #[test]
    fn championship_sechs_playoff_plaetze() {
        let mut w = welt();
        let (pl, ch, l1) = (liga(&w, "ENGLAND_D1_LEAGUE"), liga(&w, "ENGLAND_D2_LEAGUE"), liga(&w, "FL_011_LEAGUE"));
        als(&mut w, pl, "England", 1, None);
        als(&mut w, ch, "England", 2, Some(pl));
        als(&mut w, l1, "England", 3, Some(ch));
        assert_eq!((w.regel(ch).playoffs.unwrap().plaetze.len(), w.regel(l1).playoffs.unwrap().plaetze.len()), (6, 4));
        ordnen(&mut w, pl);
        let t = ordnen(&mut w, ch);
        let t3 = ordnen(&mut w, l1);
        for l in 0..w.leagues.len() { w.leagues[l].fixtures.clear(); }
        w.day = crate::world::LEAGUE_END;
        w.entscheidungen_planen();
        let po = |w: &World, l: usize| w.cups.iter().position(|c| c.kind == 5 && c.key == w.leagues[l].key).unwrap();
        let ci = po(&w, ch);
        // eliminators: 5th v 8th and 6th v 7th, one match at the better placed club
        let mut el: Vec<(usize, usize)> = w.cups[ci].fx.iter().map(|x| { assert_eq!((x.stage, x.leg), (20, 0)); (x.f.h, x.f.a) }).collect();
        el.sort();
        let mut soll = vec![(t[4], t[7]), (t[5], t[6])];
        soll.sort();
        assert_eq!(el, soll);
        // League One: four clubs, semi-finals over two legs straight away
        let c1 = po(&w, l1);
        assert!(w.cups[c1].fx.iter().all(|x| t3[2..6].contains(&x.f.h) && x.leg > 0) && w.cups[c1].fx.len() == 4);
        for d in w.day..crate::date::SEASON_DAYS { w.day = d; w.cup_day(d, OFFEN); w.entscheidungen_planen(); }
        let ci = po(&w, ch);
        let fx = &w.cups[ci].fx;
        let sieger: Vec<usize> = [(t[4], t[7]), (t[5], t[6])].iter().map(|&(a, b)| w.winner_of(ci, 20, a, b)).collect();
        let schlechter = *sieger.iter().max_by_key(|c| t.iter().position(|x| x == *c)).unwrap();
        let besser = *sieger.iter().find(|&&c| c != schlechter).unwrap();
        let hf = |a: usize, b: usize| fx.iter().filter(|x| x.stage == 33 && x.leg > 0 && [a, b].contains(&x.f.h) && [a, b].contains(&x.f.a)).count();
        assert_eq!((hf(t[2], schlechter), hf(t[3], besser)), (2, 2), "3rd against the worst placed winner, two legs each");
        let fin: Vec<_> = fx.iter().filter(|x| x.stage == 34).collect();
        assert!(fin.len() == 1 && fin[0].leg == 0 && fin[0].neutral, "one final on neutral ground");
        let wechsel = w.saisonwechsel(&tabellen(&w));
        assert_eq!(wechsel.iter().filter(|x| x.oben == pl && x.grund == "Play-off").count(), 1); // roh
        assert_eq!(wechsel.iter().filter(|x| x.oben == ch && x.grund == "Play-off").count(), 1); // roh
    }
    /// Groups below `oben`, each with its final table (list order).
    fn staffeln(w: &mut World, land: &str, stufe: u8, oben: usize, gruppen: &[(&str, &str)]) -> Vec<(usize, Vec<usize>)> {
        gruppen.iter().map(|(k, name)| { let l = liga(w, k); als(w, l, land, stufe, Some(oben)); w.leagues[l].name = (*name).into(); (l, ordnen(w, l)) }).collect()
    }
    /// The days after the leagues: every tie is played as real matches until none is open.
    fn entscheiden(w: &mut World) {
        for l in 0..w.leagues.len() { w.leagues[l].fixtures.clear(); }
        for d in crate::world::LEAGUE_END..crate::date::SEASON_DAYS { w.day = d; w.entscheidungen_planen(); w.cup_day(d, OFFEN); }
        assert!(w.cups.iter().filter(|c| c.kind == 5).flat_map(|c| &c.fx).all(|x| x.f.hg >= 0), "every tie is over before the season ends");
    }
    /// The clubs going up into `oben`; the league keeps its size, so does everything below it together.
    fn hoch(w: &mut World, oben: usize, gruppen: &[(usize, Vec<usize>)]) -> Vec<usize> {
        let zahl = |w: &World| (w.leagues[oben].teams.len(), gruppen.iter().map(|g| w.leagues[g.0].teams.len()).sum::<usize>());
        let vorher = zahl(w);
        let t = tabellen(w);
        let auf: Vec<usize> = w.saisonwechsel(&t).iter().filter(|x| x.oben == oben).map(|x| x.auf).collect();
        assert_eq!(zahl(w), vorher);
        assert!(auf.iter().all(|&c| w.clubs[c].league == oben));
        auf
    }
    /// Serie C: the winners of all three groups go up and one club from the play-offs across the groups (before 23.12. the
    /// play-off winners of groups A and B took the third winner's place).
    #[test]
    fn serie_c_drei_staffelsieger_und_ein_playoff() {
        let mut w = welt();
        let b = liga(&w, "ITALY_D2_LEAGUE");
        als(&mut w, b, "Italien", 2, None);
        ordnen(&mut w, b);
        let g = staffeln(&mut w, "Italien", 3, b, &[("FL_060_LEAGUE", "Serie C A"), ("FL_061_LEAGUE", "Serie C B"), ("FL_049_LEAGUE", "Serie C C")]);
        entscheiden(&mut w);
        let auf = hoch(&mut w, b, &g);
        assert_eq!(auf.len(), 4);
        for (_, t) in &g { assert!(auf.contains(&t[0]), "every group winner goes up"); }
        assert_eq!(auf.iter().filter(|c| g.iter().any(|(_, t)| t[1..10].contains(c))).count(), 1, "one more from places 2 to 10");
    }
    /// Argentina's second tier (AFA 2026): the zone winners' final for the first place, its loser joins the Reducido.
    #[test]
    fn primera_nacional_finale_und_reducido() {
        let mut w = welt();
        let b = liga(&w, "ITALY_D2_LEAGUE");
        als(&mut w, b, "Argentinien", 1, None);
        w.leagues[b].turniere.clear();
        ordnen(&mut w, b);
        let g = staffeln(&mut w, "Argentinien", 2, b, &[("FL_060_LEAGUE", "Primera Nacional Zona A"), ("FL_061_LEAGUE", "Primera Nacional Zona B")]);
        assert_eq!(w.aufstieg_plaetze(g[0].0), (0, (1..=8).collect()));
        entscheiden(&mut w);
        let fx: Vec<_> = w.cups.iter().filter(|c| c.kind == 5 && c.key == w.leagues[b].key).flat_map(|c| c.fx.clone()).filter(|x| g.iter().any(|(_, t)| t.contains(&x.f.h))).collect();
        let finale = fx.iter().find(|x| x.neutral).expect("the final of the zone winners");
        let paar = [g[0].1[0], g[1].1[0]];
        assert!(paar.contains(&finale.f.h) && paar.contains(&finale.f.a));
        let erste: Vec<_> = fx.iter().filter(|x| x.stage == 20).collect();
        assert_eq!(erste.len(), 7);
        for x in &erste {
            let p = |c: usize| g.iter().enumerate().find_map(|(z, (_, t))| Some((z, t.iter().position(|&y| y == c)? + 1))).unwrap();
            let (h, a) = (p(x.f.h), p(x.f.a));
            assert!(h.0 != a.0 && h.1 + a.1 == 10 && h.1 <= a.1, "2A-8B to 5A-5B at the better placed: {h:?} {a:?}");
        }
        assert_eq!(fx.len(), 1 + 7 + 8 + 4 + 2, "quarter-finals, semi-finals and final over two legs: {:?}", fx.iter().map(|x| (x.f.day, x.stage, x.leg, x.f.h, x.f.a)).collect::<Vec<_>>());
        let auf = hoch(&mut w, b, &g);
        assert_eq!(auf.len(), 2);
        assert_eq!(auf.iter().filter(|c| paar.contains(c)).count().max(1), if auf.iter().all(|c| paar.contains(c)) { 2 } else { 1 });
    }
    /// Italy (FIGC 2026/27): deciders in Serie A, the points gaps that cancel Serie B's play-off and play-out.
    #[test]
    fn italien_entscheidungsspiele_und_abstaende() {
        let mut w = welt();
        let (a, b) = (liga(&w, "ITALY_D1_LEAGUE"), liga(&w, "ITALY_D2_LEAGUE"));
        als(&mut w, a, "Italien", 1, None);
        als(&mut w, b, "Italien", 2, Some(a));
        w.cups.clear();
        ordnen(&mut w, a);
        ordnen(&mut w, b);
        // the table: 1st and 2nd level, 17th and 18th level; in Serie B 3rd 20 points clear of the 4th, 17th 6 behind the 16th
        for (l, p) in [(a, [90, 90, 70, 69, 60, 59, 58, 57, 56, 55, 54, 53, 52, 51, 50, 45, 40, 40, 30, 20]), (b, [90, 85, 80, 60, 59, 58, 57, 56, 55, 54, 53, 52, 51, 50, 49, 46, 40, 39, 30, 20])] {
            let t = w.leagues[l].teams.clone();
            assert_eq!(t.len(), 20);
            w.leagues[l].deduct = t.iter().zip(p).map(|(&c, p)| (c, -p)).collect();
        }
        let (ta, tb): (Vec<usize>, Vec<usize>) = (w.table(a).iter().map(|r| r.club).collect(), w.table(b).iter().map(|r| r.club).collect());
        entscheiden(&mut w);
        let fx: Vec<_> = w.cups.iter().filter(|c| c.kind == 5).flat_map(|c| c.fx.clone()).collect();
        let titel: Vec<_> = fx.iter().filter(|x| x.f.h == ta[0]).collect();
        assert!(titel.len() == 1 && titel[0].f.a == ta[1] && titel[0].remis == 3, "one match at the better placed");
        assert!(w.leagues[a].meister.is_some_and(|m| ta[..2].contains(&m)));
        assert_eq!(fx.iter().filter(|x| ta[16..18].contains(&x.f.h) && ta[16..18].contains(&x.f.a)).count(), 2);
        assert!(!fx.iter().any(|x| tb.contains(&x.f.h)), "no play-off, no play-out in Serie B");
        let t = tabellen(&w);
        let wechsel = w.saisonwechsel(&t);
        let auf: Vec<usize> = wechsel.iter().filter(|x| x.oben == a).map(|x| x.auf).collect();
        assert_eq!(auf, tb[..3]);
        let ab: Vec<usize> = wechsel.iter().filter(|x| x.oben == a).map(|x| x.ab).collect();
        assert!(ab.contains(&ta[18]) && ab.contains(&ta[19]) && ta[16..18].iter().filter(|c| ab.contains(c)).count() == 1);
    }
    /// Czechia: after the split places 7 to 10 play a knock-out over two legs, no league rounds.
    #[test]
    fn tschechien_plaetze_7_bis_10_ko() {
        let mut w = welt();
        let l = liga(&w, "BELGIUM_D1_LEAGUE");
        als(&mut w, l, "Tschechien", 1, None);
        (w.leagues[l].name, w.leagues[l].land_nr) = ("Chance Liga".into(), 0);
        w.leagues[l].teams.truncate(16);
        w.cups.clear();
        w.day = 0;
        w.make_fixtures(l);
        for f in &mut w.leagues[l].fixtures { (f.hg, f.ag) = ((f.h % 3) as i8, (f.a % 2) as i8); }
        w.day = w.leagues[l].fixtures.iter().map(|f| f.day).max().unwrap();
        assert!(w.split_liga(l));
        let g = w.leagues[l].gruppen[1].clone();
        assert!(g.len() == 4 && !w.leagues[l].fixtures.iter().any(|f| f.hg < 0 && g.contains(&f.h)));
        for d in w.day..crate::date::SEASON_DAYS { w.day = d; w.entscheidungen_planen(); w.cup_day(d, OFFEN); }
        let c: Vec<_> = w.cups.iter().filter(|c| c.kind == 5 && c.key == w.leagues[l].key).flat_map(|c| c.fx.clone()).collect();
        assert_eq!(c.len(), 6, "two semi-finals and a final over two legs");
        assert!(c.iter().all(|x| x.f.hg >= 0) && (c[0].f.h, c[0].f.a) == (g[3], g[0]), "the first leg at the lower placed club");
        // a season split before the rule plays its league rounds on
        w.cups.clear();
        w.entscheid.clear();
        let f = Fixture { day: 300, h: g[0], a: g[1], hg: -1, ag: -1, zeit: 0 };
        w.leagues[l].fixtures.push(f);
        w.entscheidungen_planen();
        assert!(w.cups.is_empty());
    }
    /// Regionalliga 2026/27: West, Südwest and Nordost straight up, Nord and Bayern play for the fourth place.
    #[test]
    fn regionalliga_vier_aufsteiger_aus_fuenf_staffeln() {
        let (mut w, [_, _, drei]) = deutschland();
        ordnen(&mut w, drei);
        let g = staffeln(&mut w, "Deutschland", 4, drei, &[("FL_060_LEAGUE", "Regionalliga Nord"), ("FL_061_LEAGUE", "Regionalliga Bayern"), ("FL_062_LEAGUE", "Regionalliga Nordost"), ("FL_074_LEAGUE", "Regionalliga West"), ("FL_112_LEAGUE", "Regionalliga Südwest")]);
        entscheiden(&mut w);
        let (nord, bayern) = (g[0].1[0], g[1].1[0]);
        let spiele: Vec<_> = w.cups.iter().filter(|c| c.kind == 5 && c.key == w.leagues[drei].key).flat_map(|c| &c.fx).filter(|x| [nord, bayern].contains(&x.f.h) && [nord, bayern].contains(&x.f.a)).map(|x| x.leg).collect();
        let auf = hoch(&mut w, drei, &g);
        assert_eq!(auf.len(), 4);
        assert!(g[2..].iter().all(|(_, t)| auf[..3].contains(&t[0])), "straight up");
        assert!(auf.contains(&nord) != auf.contains(&bayern), "one of the other two champions");
        assert_eq!(spiele, vec![1, 2], "two real matches between them");
    }
    /// The turns after the last season named in the file: Nord, Nordost, Bayern again. And what the tables show.
    #[test]
    fn regionalliga_reihum_und_zonen() {
        let (mut w, [_, _, drei]) = deutschland();
        let g = staffeln(&mut w, "Deutschland", 4, drei, &[("FL_060_LEAGUE", "Regionalliga Nord"), ("FL_061_LEAGUE", "Regionalliga Bayern"), ("FL_062_LEAGUE", "Regionalliga Nordost"), ("FL_074_LEAGUE", "Regionalliga West"), ("FL_112_LEAGUE", "Regionalliga Südwest")]);
        for (saison, wer) in [(0, 2), (1, 1), (2, 0), (3, 2), (4, 1), (5, 0)] {
            w.season = saison;
            for i in 0..5 { assert_eq!(w.aufstieg_plaetze(g[i].0), if i == wer || i > 2 { (1, vec![]) } else { (0, vec![1]) }, "season {saison}, group {i}"); }
        }
    }
    /// Five champions for three places (Croatia's 3. NL) and the runners-up of two groups for one relegation tie (Ettan).
    #[test]
    fn mehr_anwaerter_als_plaetze() {
        let mut w = welt();
        let o = liga(&w, "FL_100_LEAGUE");
        als(&mut w, o, "Kroatien", 3, None);
        ordnen(&mut w, o);
        let g = staffeln(&mut w, "Kroatien", 4, o, &[("FL_060_LEAGUE", "A"), ("FL_061_LEAGUE", "B"), ("FL_062_LEAGUE", "C"), ("FL_074_LEAGUE", "D"), ("FL_112_LEAGUE", "E")]);
        let s = liga(&w, "FL_114_LEAGUE");
        als(&mut w, s, "Schweden", 2, None);
        let ts = ordnen(&mut w, s);
        let e = staffeln(&mut w, "Schweden", 3, s, &[("FL_110_LEAGUE", "Norra"), ("FL_109_LEAGUE", "Södra")]);
        entscheiden(&mut w);
        let zweite = [e[0].1[1], e[1].1[1]];
        let fx: Vec<_> = w.cups.iter().filter(|c| c.kind == 5 && c.key == w.leagues[s].key).flat_map(|c| &c.fx).map(|x| (x.f.h, x.f.a)).collect();
        assert_eq!(fx.iter().filter(|x| zweite.contains(&x.0) && zweite.contains(&x.1)).count(), 2, "the runners-up play for the tie");
        assert_eq!(fx.iter().filter(|x| zweite.contains(&x.0) != zweite.contains(&x.1) && (x.0 == ts[13] || x.1 == ts[13])).count(), 2);
        let auf = hoch(&mut w, o, &g);
        assert_eq!(auf.len(), 3);
        assert!(auf.iter().all(|c| g.iter().any(|(_, t)| t[0] == *c)), "champions only");
        assert!(e.iter().all(|(_, t)| w.clubs[t[0]].league == s), "both Ettan champions up");
    }
    /// The Gigapack world: after one season end every league keeps its size (several groups of a tier together), every
    /// tie is over in time, and each group's champion is up or lost a promotion tie.
    #[test]
    fn gigapack_vereinszahlen_bleiben() {
        let p = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack");
        if !crate::fl27::echte_welt(&p) { eprintln!("ÜBERSPRUNGEN: Megapack fehlt"); return; } // roh
        let mut w = World::from_pesdb(&p.join("common/etc/pesdb"), 3).unwrap();
        for l in 0..w.leagues.len() { ordnen(&mut w, l); }
        entscheiden(&mut w);
        let zahl = |w: &World| { let mut z: std::collections::BTreeMap<String, usize> = Default::default(); for l in &w.leagues { *z.entry(l.ueber.clone().unwrap_or(l.key.clone())).or_default() += l.teams.len(); } z };
        let vorher = zahl(&w);
        let t = tabellen(&w);
        let wechsel = w.saisonwechsel(&t);
        assert_eq!(zahl(&w), vorher);
        for o in 0..w.leagues.len() {
            let g: Vec<usize> = w.unter(o).collect();
            if g.len() < 2 { continue; }
            let auf: Vec<usize> = wechsel.iter().filter(|x| x.oben == o).map(|x| x.auf).collect();
            println!("{}: {} up from {} groups: {:?}", w.leagues[o].name, auf.len(), g.len(), wechsel.iter().filter(|x| x.oben == o).map(|x| (&w.clubs[x.auf].name, x.grund)).collect::<Vec<_>>());
            let meister: Vec<usize> = g.iter().filter_map(|&u| t[u].iter().map(|r| r.club).find(|&c| w.darf_aufsteigen(c, o) || auf.contains(&c))).collect();
            // Argentina: of the two zone winners one is up, the other plays for the second place
            let sicher = if w.regel(g[0]).playoffs.is_some_and(|p| p.format == crate::id("finale_und_reducido")) { 1 } else { auf.len().min(g.len()) };
            assert!(meister.iter().filter(|c| auf.contains(c)).count() >= sicher, "{}: champions first", w.leagues[o].name);
        }
    }
    /// Série B from 2026: two straight up, 3rd v 6th and 4th v 5th over two legs, both winners up, four down.
    #[test]
    fn serie_b_brasilien_zwei_playoff_sieger() {
        let mut w = welt();
        let (a, b) = (liga(&w, "BRAZIL_D1_LEAGUE"), liga(&w, "BRAZIL_D2_LEAGUE"));
        als(&mut w, a, "Brasilien", 1, None);
        als(&mut w, b, "Brasilien", 2, Some(a));
        let c = liga(&w, "FL_060_LEAGUE");
        als(&mut w, c, "Brasilien", 3, Some(b));
        assert_eq!((w.regel(b).auf, w.regel(b).ab), (2, 4));
        for l in [a, c] { ordnen(&mut w, l); }
        let t = ordnen(&mut w, b);
        entscheiden(&mut w);
        let fx: Vec<_> = w.cups.iter().filter(|c| c.kind == 5 && c.key == w.leagues[b].key && t.contains(&c.fx[0].f.h) && c.fx.iter().all(|x| t[2..6].contains(&x.f.h))).flat_map(|c| &c.fx).map(|x| (x.leg, x.f.h, x.f.a)).collect();
        assert_eq!(fx.len(), 4, "two ties over two legs, no final");
        assert!(fx.contains(&(2, t[2], t[5])) && fx.contains(&(2, t[3], t[4])), "the better placed at home last");
        let auf = hoch(&mut w, a, &[(b, t.clone())]);
        assert_eq!(auf.len(), 4);
        assert!(auf.contains(&t[0]) && auf.contains(&t[1]) && auf.contains(&t[2]) != auf.contains(&t[5]) && auf.contains(&t[3]) != auf.contains(&t[4]));
    }
    /// Ligue 3 (2026/27): two up, places 3 to 6 play for the tie against the 16th of Ligue 2. The Turkish 1. Lig has ten on the bench.
    #[test]
    fn ligue_3_playoffs_und_bank_tff() {
        let mut w = welt();
        let (l2, l3) = (liga(&w, "FRANCE_D2_LEAGUE"), liga(&w, "FL_011_LEAGUE"));
        als(&mut w, l2, "Frankreich", 2, None);
        als(&mut w, l3, "Frankreich", 3, Some(l2));
        let (t2, t3) = (ordnen(&mut w, l2), ordnen(&mut w, l3));
        entscheiden(&mut w);
        let rel: Vec<_> = w.cups.iter().filter(|c| c.kind == 5 && c.key == w.leagues[l2].key).flat_map(|c| &c.fx).filter(|x| x.f.h == t2[15] || x.f.a == t2[15]).collect();
        assert_eq!(rel.len(), 2);
        assert!(rel.iter().all(|x| t3[2..6].contains(&x.f.h) || t3[2..6].contains(&x.f.a)));
        let auf = hoch(&mut w, l2, &[(l3, t3.clone())]);
        assert!(auf.starts_with(&t3[..2]) && auf.len() == 2 + (w.clubs[t2[15]].league == l3) as usize, "two straight up, a third only through the tie");
        let tr = liga(&w, "FL_112_LEAGUE");
        als(&mut w, tr, "Türkei", 2, None);
        assert_eq!(w.wechsel_regel(None, w.leagues[tr].teams[0]).bank, 10);
    }
    /// Every play-off described round by round takes in exactly its places, with words the code knows.
    #[test]
    fn playoff_runden_passen_zu_den_plaetzen() {
        let mut n = 0;
        for (land, l) in eingebaut().land.iter().flat_map(|x| x.liga.iter().map(move |l| (x, l))) {
            let Some(po) = l.playoffs.as_ref().filter(|p| !p.runden.is_empty()) else { continue };
            n += 1;
            let je: usize = po.runden.iter().map(|r| r.neu).sum();
            assert_eq!(if po.runden[0].neu == 0 { po.plaetze.len() } else { je }, po.plaetze.len() + (po.mit_oberem || po.format == crate::id("finale_und_reducido")) as usize, "{} {}", land.name, l.stufe);
            for r in &po.runden { assert!(["heim", "neutral", "hin_rueck"].contains(&r.spiel.as_str()) && ["", "besser", "vl_besser", "elfmeter", "punkte"].contains(&r.remis.as_str()), "{} {}", land.name, l.stufe); }
        }
        assert!(n >= 28, "{n}");
    }
    /// The ties of the leagues below `l`, by the clubs' places there: (stage, leg, neutral, home, away).
    fn spiele(w: &World, l: usize, t: &[usize]) -> Vec<(u8, u8, bool, usize, usize)> {
        let p = |c: usize| t.iter().position(|&x| x == c).map_or(0, |i| i + 1);
        w.cups.iter().filter(|c| c.kind == 5 && c.key == w.leagues[l].key).flat_map(|c| &c.fx).filter(|x| p(x.f.h) > 0 && p(x.f.a) > 0).map(|x| (x.stage, x.leg, x.neutral, p(x.f.h), p(x.f.a))).collect()
    }
    /// TFF 1. Lig: 4th v 7th and 5th v 6th once at the better placed, the winners over two legs, then the 3rd on neutral ground.
    #[test]
    fn tuerkei_der_dritte_wartet_im_finale() {
        let mut w = welt();
        let (a, b) = (liga(&w, "BRAZIL_D1_LEAGUE"), liga(&w, "BRAZIL_D2_LEAGUE"));
        als(&mut w, a, "Türkei", 1, None);
        als(&mut w, b, "Türkei", 2, Some(a));
        ordnen(&mut w, a);
        let t = ordnen(&mut w, b);
        entscheiden(&mut w);
        let sp = spiele(&w, b, &t);
        assert!(sp.iter().any(|x| (x.1, x.2, x.3, x.4) == (0, false, 4, 7)) && sp.iter().any(|x| (x.1, x.2, x.3, x.4) == (0, false, 5, 6)), "{sp:?}");
        assert_eq!(sp.iter().filter(|x| x.1 > 0).count(), 2, "{sp:?}");
        let fin: Vec<_> = sp.iter().filter(|x| x.0 == 34).collect();
        assert!(fin.len() == 1 && fin[0].1 == 0 && fin[0].2 && fin[0].3 == 3, "{sp:?}");
        let auf = hoch(&mut w, a, &[(b, t.clone())]);
        assert!(auf.len() == 3 && auf.contains(&t[0]) && auf.contains(&t[1]) && t[2..7].contains(&auf[2]));
    }
    /// Scotland: the 9th of the Championship plays the 4th of League One, 2nd v 3rd, then a final, all over two legs; it
    /// stays up or the winner takes its place.
    #[test]
    fn schottland_der_neunte_spielt_mit() {
        let mut w = welt();
        let (a, b) = (liga(&w, "FL_011_LEAGUE"), liga(&w, "FL_049_LEAGUE"));
        als(&mut w, a, "Schottland", 2, None);
        als(&mut w, b, "Schottland", 3, Some(a));
        let (ta, tb) = (ordnen(&mut w, a), ordnen(&mut w, b));
        entscheiden(&mut w);
        let alle: Vec<_> = w.cups.iter().filter(|c| c.kind == 5 && [&w.leagues[a].key, &w.leagues[b].key].contains(&&c.key)).flat_map(|c| &c.fx).filter(|x| x.f.h == ta[8] || x.f.a == ta[8] || tb[1..4].contains(&x.f.h)).map(|x| (x.leg, x.f.h, x.f.a)).collect();
        assert!(alle.contains(&(2, ta[8], tb[3])) && alle.contains(&(2, tb[1], tb[2])), "{alle:?}");
        assert_eq!(alle.len(), 6, "two semi-finals and a final over two legs");
        let auf = hoch(&mut w, a, &[(b, tb.clone())]);
        let oben = w.clubs[ta[8]].league == a;
        assert_eq!(auf.len(), 1 + !oben as usize);
        assert!(auf.contains(&tb[0]) && (oben || tb[1..4].iter().any(|c| auf.contains(c))));
    }
    /// The Eredivisie play-offs: the club on the last Conference League place and the next three without a place, single
    /// matches at the better placed; the winner gets the place, whoever it is.
    #[test]
    fn europa_playoffs_der_eredivisie() {
        let mut gewonnen = std::collections::HashSet::new();
        for seed in 0..6 {
            let mut w = crate::world::testwelt(seed);
            w.zweite.clear();
            let l = liga(&w, "NETHERLANDS_D1_LEAGUE");
            if seed % 2 == 0 { w.leagues[l].teams.reverse(); } // strong and weak clubs on the places
            let t = ordnen(&mut w, l);
            for c in w.cups.iter_mut().filter(|c| c.kind == 0 && c.country == "Niederlande" && !c.ist_supercup()) { c.winner = Some(t[0]); }
            let vorher = w.euro_qualify();
            let platz = (0..t.len()).rev().find(|&i| vorher.direkt[2].contains(&t[i]) || vorher.quali[2].iter().any(|z| z.club == t[i])).unwrap();
            entscheiden(&mut w);
            let sp: Vec<_> = spiele(&w, l, &t).into_iter().filter(|x| x.3 <= platz + 4 && x.4 <= platz + 4).collect();
            let p = platz + 1;
            assert_eq!(sp.len(), 3, "{sp:?}");
            assert!(sp.iter().all(|x| x.1 == 0 && !x.2 && x.3 < x.4), "one match each at the better placed club: {sp:?}");
            assert!(sp.iter().any(|x| (x.3, x.4) == (p, p + 3)) && sp.iter().any(|x| (x.3, x.4) == (p + 1, p + 2)));
            let s = w.europa_playoff.iter().find(|x| x.0 == l).expect("decided").1;
            let q = w.euro_qualify();
            let drin: Vec<usize> = t[platz..platz + 4].iter().copied().filter(|&c| q.enthaelt(c)).collect();
            assert_eq!(drin, [s], "only the winner of the play-offs");
            gewonnen.insert(t.iter().position(|&c| c == s).unwrap());
            let r = tabellen(&w);
            w.saisonwechsel(&r);
            assert!(w.europa_playoff.is_empty());
        }
        assert!(gewonnen.len() > 1, "not always the same place");
    }
    #[test]
    fn datei_laedt() {
        let d = eingebaut();
        assert_eq!(d.land.len(), 195);
        assert_eq!(d.land.iter().map(|l| l.liga.iter().filter(|g| g.welt_name.is_empty()).count()).sum::<usize>(), 308);
    }
    #[test]
    fn bundesliga_relegation_und_absteiger() {
        let (mut w, [bl, zwei, _]) = deutschland();
        let r = w.regel(bl);
        assert_eq!((r.ab, r.relegation.as_ref().map(|x| x.platz)), (2, Some(16)));
        assert_eq!(w.regel(zwei).auf, 2);
        let (tb, tz) = (ordnen(&mut w, bl), ordnen(&mut w, zwei));
        let t = tabellen(&w);
        let wechsel = w.saisonwechsel(&t);
        assert!(w.clubs[tb[16]].league == zwei && w.clubs[tb[17]].league == zwei, "17. und 18. steigen ab");
        assert!(w.clubs[tz[0]].league == bl && w.clubs[tz[1]].league == bl, "1. und 2. steigen auf");
        assert!((w.clubs[tb[15]].league == bl) != (w.clubs[tz[2]].league == bl), "16. gegen 3.: genau einer spielt oben");
        assert!(w.clubs[tb[14]].league == bl, "der 15. bleibt");
        assert_eq!(w.leagues[bl].teams.len(), 18);
        if w.clubs[tz[2]].league == bl { assert!(wechsel.iter().any(|x| x.grund == "Relegation" && x.auf == tz[2])); }
    }
    #[test]
    fn zweite_mannschaft_als_meister_steigt_nicht_auf() {
        let (mut w, [bl, zwei, drei]) = deutschland();
        let (tb, td) = (ordnen(&mut w, bl), ordnen(&mut w, drei));
        ordnen(&mut w, zwei);
        w.zweite = vec![(td[0], tb[0])];
        assert!(!w.darf_aufsteigen(td[0], zwei), "kein Aufstieg in die 2. Bundesliga");
        let t = tabellen(&w);
        w.saisonwechsel(&t);
        assert_eq!(w.clubs[td[0]].league, drei, "der Meister bleibt in der 3. Liga");
        assert!(w.clubs[td[1]].league == zwei && w.clubs[td[2]].league == zwei, "2. und 3. rücken auf");
    }
    /// Belgium since 2026/27: 18 clubs, home and away, no split (it played 34 + 10 with the old groups).
    #[test]
    fn belgien_ohne_split() {
        let mut w = welt();
        let b = liga(&w, "BELGIUM_D1_LEAGUE");
        assert_eq!(w.leagues[b].teams.len(), 18);
        w.make_fixtures(b);
        assert!(w.split_fuer(b).is_none());
        assert_eq!((w.spieltage(b).len(), w.leagues[b].fixtures.len()), (34, 34 * 9));
    }
    /// Belgium since 2026/27: two go straight down, the second tier's champion and its play-off winner (2 to 5) come up.
    #[test]
    fn belgien_zwei_ab_zwei_auf() {
        let mut w = welt();
        let (b, u) = (liga(&w, "BELGIUM_D1_LEAGUE"), liga(&w, "FL_062_LEAGUE"));
        als(&mut w, b, "Belgien", 1, None);
        als(&mut w, u, "Belgien", 2, Some(b));
        let (oben, unten) = (ordnen(&mut w, b), ordnen(&mut w, u));
        let n = unten.len();
        let t = tabellen(&w);
        let wechsel: Vec<_> = w.saisonwechsel(&t).into_iter().filter(|x| x.oben == b).collect();
        assert_eq!(wechsel.iter().map(|x| x.ab).collect::<std::collections::HashSet<_>>(), oben[16..].iter().copied().collect());
        assert!(wechsel.len() == 2 && wechsel.iter().any(|x| x.auf == unten[0]) && wechsel.iter().any(|x| unten[1..5].contains(&x.auf)));
        assert_eq!((w.leagues[b].teams.len(), w.leagues[u].teams.len()), (18, n));
    }
    /// The splits of 2026/27: matches of each group after it, and what happens to the points.
    #[test]
    fn splits_2026_27() {
        for (land, name, n, vorher, danach) in [("Österreich", "Bundesliga", 12, 22, vec![(6, 10), (6, 10)]), ("Tschechien", "Chance Liga", 16, 30, vec![(6, 5), (4, 0), (6, 5)]), ("Wales", "Cymru Premier", 16, 30, vec![(6, 5), (4, 3), (6, 5)])] { // roh
            let mut w = welt();
            let l = liga(&w, "BELGIUM_D1_LEAGUE");
            als(&mut w, l, land, 1, None);
            (w.leagues[l].name, w.leagues[l].land_nr) = (name.into(), 0);
            w.leagues[l].teams.truncate(n);
            w.day = 0;
            w.make_fixtures(l);
            assert_eq!(w.leagues[l].fixtures.len(), vorher * n / 2, "{land}");
            for i in 0..w.leagues[l].fixtures.len() { let g = w.rng.next(); let f = &mut w.leagues[l].fixtures[i]; (f.hg, f.ag) = ((g % 4) as i8, (g / 7 % 3) as i8); }
            let punkte: std::collections::HashMap<usize, i32> = w.table(l).iter().map(|r| (r.club, r.pts)).collect();
            assert_eq!(w.split_pruefen(), vec![l], "{land}");
            for r in w.table(l) { assert_eq!(r.pts, punkte[&r.club], "{land}: points are kept"); }
            let lg = &w.leagues[l];
            let ist: Vec<(usize, usize)> = lg.gruppen.iter().map(|g| (g.len(), lg.fixtures.iter().filter(|f| f.hg < 0 && (f.h == g[0] || f.a == g[0])).count())).collect();
            assert_eq!(ist, danach, "{land}");
            // each group's last round at one time
            for g in lg.gruppen.iter().zip(&danach).filter(|x| x.1.1 > 0).map(|x| x.0) {
                let d = lg.fixtures.iter().filter(|f| g.contains(&f.h)).map(|f| (f.day, f.zeit)).max().unwrap();
                assert_eq!(lg.fixtures.iter().filter(|f| g.contains(&f.h) && (f.day, f.zeit) == d).count(), g.len() / 2, "{land}");
            }
        }
    }
    /// Package 5: groups with round robins of their own (matches after the split of the first club), and Greece's points.
    #[test]
    fn splits_je_gruppe() {
        for (land, stufe, name, n, vorher, danach) in [("Griechenland", 1, "Super League", 14, 26, vec![6, 6, 10]), ("Israel", 1, "Ligat ha'Al", 14, 26, vec![10, 7]), ("Israel", 2, "Liga Leumit", 16, 30, vec![7, 7]),
            ("Serbien", 1, "SuperLiga Srbije", 14, 26, vec![5, 7]), ("Serbien", 2, "Prva liga Srbije", 16, 30, vec![5, 9]), ("Bulgarien", 1, "Parva Liga", 14, 26, vec![6, 6, 5]), ("Finnland", 1, "Veikkausliiga", 12, 22, vec![10, 5]),
            ("Island", 1, "Besta deild karla", 12, 22, vec![5, 5]), ("Zypern", 1, "Cypriot First Division", 14, 26, vec![10, 7]), ("Zypern", 2, "Cypriot Second Division", 16, 15, vec![14, 14]),
            ("Ecuador", 1, "LigaPro Serie A", 16, 30, vec![10, 6, 10]), ("Ecuador", 2, "LigaPro Serie B", 12, 22, vec![10, 10])] {
            let mut w = welt();
            let l = liga(&w, "BELGIUM_D1_LEAGUE");
            als(&mut w, l, land, stufe, None);
            (w.leagues[l].name, w.leagues[l].land_nr) = (name.into(), 0);
            w.leagues[l].teams.truncate(n);
            w.day = 0;
            w.make_fixtures(l);
            assert_eq!(w.leagues[l].fixtures.len(), vorher * n / 2, "{land} {stufe}");
            for i in 0..w.leagues[l].fixtures.len() { let g = w.rng.next(); let f = &mut w.leagues[l].fixtures[i]; (f.hg, f.ag) = ((g % 4) as i8, (g / 7 % 3) as i8); }
            let alt = w.table(l);
            assert_eq!(w.split_pruefen(), vec![l], "{land} {stufe}");
            let lg = &w.leagues[l];
            assert_eq!(lg.gruppen.iter().map(|g| lg.fixtures.iter().filter(|f| f.hg < 0 && (f.h == g[0] || f.a == g[0])).count()).collect::<Vec<_>>(), danach, "{land} {stufe}");
            let neu = w.table(l);
            for (i, r) in alt.iter().enumerate() { let halb = land == "Griechenland" && (4..8).contains(&i); assert_eq!(neu.iter().find(|x| x.club == r.club).unwrap().pts, if halb { (r.pts + 1) / 2 } else { r.pts }, "{land} {stufe}: place {}", i + 1); }
        }
    }
    /// Romania's groups on a league of 16 clubs: the split after 30 rounds, points halved and rounded up.
    #[test]
    fn rumaenien_teilt_nach_30_spieltagen() {
        let mut w = welt();
        let b = liga(&w, "BELGIUM_D1_LEAGUE");
        let weg: Vec<usize> = w.leagues[b].teams.split_off(16);
        let ziel = liga(&w, "FL_062_LEAGUE");
        for c in weg { w.clubs[c].league = ziel; w.leagues[ziel].teams.push(c); }
        als(&mut w, b, "Rumänien", 1, None);
        w.leagues[b].name = "SuperLiga".into(); // roh
        w.leagues[b].land_nr = 0;
        w.day = 0;
        w.make_fixtures(b);
        assert_eq!(w.leagues[b].fixtures.len(), 30 * 8, "30 Spieltage bis zur Teilung");
        // results: the first club of each pairing in the team list wins, the table spreads out
        let teams = w.leagues[b].teams.clone();
        for f in w.leagues[b].fixtures.iter_mut() { let (ih, ia) = (teams.iter().position(|&x| x == f.h).unwrap(), teams.iter().position(|&x| x == f.a).unwrap()); (f.hg, f.ag) = if ih < ia { (2, 0) } else if (ih + ia) % 3 == 0 { (1, 1) } else { (0, 1) }; }
        let vorher = w.table(b);
        assert_eq!(w.split_pruefen(), vec![b]);
        let g = &w.leagues[b].gruppen;
        assert_eq!(g.iter().map(|x| x.len()).collect::<Vec<_>>(), vec![6, 10]);
        assert_eq!(g[0], vorher[..6].iter().map(|r| r.club).collect::<Vec<_>>(), "Plätze 1–6");
        assert_eq!(g[1], vorher[6..].iter().map(|r| r.club).collect::<Vec<_>>(), "Plätze 7–16");
        let nachher = w.table(b);
        for r in &vorher { assert_eq!(nachher.iter().find(|x| x.club == r.club).unwrap().pts, (r.pts + 1) / 2, "halbiert, aufgerundet"); }
        assert_eq!(w.leagues[b].fixtures.len(), 240 + 30 + 45, "the top six twice, places 7 to 16 once against each other");
        assert!(w.leagues[b].fixtures[240..].iter().all(|f| g.iter().any(|x| x.contains(&f.h) && x.contains(&f.a))), "nur innerhalb der Gruppen");
        assert_eq!(nachher[..6].iter().map(|r| r.club).collect::<std::collections::HashSet<_>>(), g[0].iter().copied().collect(), "die Meisterrunde steht oben");
    }
    /// ewankirky 23.12.: the Premiership plays 33 + 5, once against each club of the own six, home and away as even as it
    /// goes; the last day at one time per group (anstoss.toml: the top six on Saturday, the bottom six on Sunday).
    #[test]
    fn schottland_33_und_5() {
        for saat in [3, 5, 7, 11] {
            let mut w = crate::world::testwelt(saat);
            let l = liga(&w, "SCOTLAND_D1_LEAGUE");
            w.make_fixtures(l);
            w.anstoss_verteilen(l);
            let zahl = |w: &World, d: u32| w.leagues[l].fixtures.iter().filter(|f| f.day == d).count();
            let d33 = w.leagues[l].fixtures.last().unwrap().day;
            assert!(zahl(&w, d33) < 6, "round 33 is no last match day");
            for i in 0..w.leagues[l].fixtures.len() { let g = w.rng.next(); let f = &mut w.leagues[l].fixtures[i]; (f.hg, f.ag) = ((g % 4) as i8, (g / 7 % 3) as i8); }
            w.day = w.leagues[l].fixtures.iter().map(|f| f.day).max().unwrap();
            let vorher: std::collections::HashMap<usize, i32> = w.table(l).iter().map(|r| (r.club, r.pts)).collect();
            assert_eq!(w.split_pruefen(), vec![l]);
            for r in w.table(l) { assert_eq!(r.pts, vorher[&r.club], "points are kept"); }
            let lg = &w.leagues[l];
            assert_eq!(lg.fixtures.len(), 38 * 6);
            let danach: Vec<_> = lg.fixtures.iter().filter(|f| f.hg < 0).copied().collect();
            for g in &lg.gruppen { for &a in g {
                let spiele: Vec<_> = lg.fixtures.iter().filter(|f| f.h == a || f.a == a).collect();
                assert_eq!(spiele.len(), 38);
                let heim = spiele.iter().filter(|f| f.h == a).count();
                assert!((18..=20).contains(&heim), "{heim} home matches");
                for &b in g { if a != b { assert_eq!(danach.iter().filter(|f| (f.h, f.a) == (a, b) || (f.h, f.a) == (b, a)).count(), 1, "each rival once"); } }
                let nach: Vec<bool> = danach.iter().filter(|f| f.h == a || f.a == a).map(|f| f.h == a).collect();
                assert_eq!(nach.len(), 5);
                assert!((2..=3).contains(&nach.iter().filter(|h| **h).count()));
                assert_ne!(nach[3], nach[4], "rounds 37 and 38: one at home, one away");
            } }
            for (g, wt, zeit) in [(0, 5, 12 * 60 + 30), (1, 6, 15 * 60)] {
                let mut letzte: Vec<_> = danach.iter().filter(|f| lg.gruppen[g].contains(&f.h)).collect();
                letzte.sort_by_key(|f| f.day);
                let runde = &letzte[12..];
                assert!(runde.iter().all(|f| crate::date::weekday(f.day) == wt && f.zeit == zeit && f.day == runde[0].day), "group {g}: {:?}", runde.iter().map(|f| (f.day, f.zeit)).collect::<Vec<_>>());
            }
            // the bottom cannot pass the top any more
            let (unten, oben) = (lg.gruppen[1].clone(), lg.gruppen[0].clone());
            for f in w.leagues[l].fixtures.iter_mut().filter(|f| f.hg < 0) { (f.hg, f.ag) = if unten.contains(&f.h) { (9, 0) } else { (0, 0) }; }
            assert!(w.table(l)[..6].iter().all(|r| oben.contains(&r.club)));
        }
    }
    /// Fabian 23.12.: the last match day of every league at one time (without a title round, a split still to come).
    #[test]
    fn letzter_spieltag_gemeinsam() {
        let mut w = crate::world::testwelt(7);
        // tiers the test world has no country for
        for (k, land, stufe) in [("FL_011_LEAGUE", "Deutschland", 2), ("FL_076_LEAGUE", "Kroatien", 1)] { let l = liga(&w, k); als(&mut w, l, land, stufe, None); w.make_fixtures(l); }
        w.setup_cups(None);
        let mut termine: std::collections::HashMap<String, (usize, u16)> = Default::default();
        for l in 0..w.leagues.len() {
            if w.schluss_offen(l) { continue; }
            let lg = &w.leagues[l];
            let d = lg.fixtures.iter().map(|f| f.day).max().unwrap();
            let runde: Vec<_> = lg.fixtures.iter().filter(|f| f.day == d).collect();
            if std::env::var("CALCIOM_ZEIGEN").is_ok() { eprintln!("{} {}: {} ({}), {} matches at {}", lg.land, lg.stufe, crate::date::short(0, d), crate::date::wd(d), runde.len(), super::zeit_text(runde[0].zeit)); }
            assert!(runde.len() == lg.teams.len() / 2 && runde.iter().all(|f| f.zeit == runde[0].zeit), "{} {}: {} matches on the last day", lg.land, lg.stufe, runde.len());
            termine.insert(format!("{} {}", lg.land, lg.stufe), (crate::date::weekday(d), runde[0].zeit));
        }
        for (k, wt, zeit) in [("Deutschland 1", 5, "15:30"), ("Deutschland 2", 6, "15:30"), ("England 1", 6, "16:00"), ("Spanien 1", 5, "21:00"), ("Italien 1", 6, "20:45"), ("Frankreich 1", 5, "21:00"), ("Niederlande 1", 6, "14:30"), ("Belgien 1", 5, "20:45"), ("Kroatien 1", 5, "17:00")] {
            assert_eq!(termine[k], (wt, super::zeit_lesen(zeit)), "{k}");
        }
        // the round before stays spread
        let l = liga(&w, "GERMANY_D1_LEAGUE");
        let mut fx = w.leagues[l].fixtures.clone();
        fx.sort_by_key(|f| (f.day, f.zeit));
        assert!(fx[fx.len() - 18..fx.len() - 9].iter().any(|f| (f.day, f.zeit) != (fx[fx.len() - 18].day, fx[fx.len() - 18].zeit)));
    }
    /// A running save: the last round moves to one time while it is a week away and unplayed, else it stays.
    #[test]
    fn schluss_in_laufender_karriere() {
        let mut w = crate::world::testwelt(7);
        let l = liga(&w, "SPAIN_D1_LEAGUE");
        w.make_fixtures(l);
        w.anstoss_verteilen(l);
        assert!(!w.schluss_nachtragen().contains(&l), "a new schedule is right already");
        let n = w.leagues[l].fixtures.len();
        let gut: Vec<_> = w.leagues[l].fixtures[n - 10..].iter().map(|f| (f.day, f.zeit)).collect();
        let sa = gut[0].0;
        let alt = |w: &mut World| for (k, f) in w.leagues[l].fixtures[n - 10..].iter_mut().enumerate() { (f.day, f.zeit, f.hg, f.ag) = (sa - 1 + k as u32 / 3, 900 + k as u16, -1, -1); };
        let stand = |w: &World| w.leagues[l].fixtures[n - 10..].iter().map(|f| (f.day, f.zeit)).collect::<Vec<_>>();
        alt(&mut w);
        let davor: Vec<_> = w.leagues[l].fixtures[..n - 10].iter().map(|f| (f.day, f.zeit, f.h, f.a)).collect();
        w.day = sa - 8;
        assert!(w.schluss_nachtragen().contains(&l));
        assert_eq!(stand(&w), gut);
        assert_eq!(w.leagues[l].fixtures[..n - 10].iter().map(|f| (f.day, f.zeit, f.h, f.a)).collect::<Vec<_>>(), davor, "only the last round");
        assert!(!w.schluss_nachtragen().contains(&l), "nothing more to do");
        // too near, or a match of the round played: as it was
        alt(&mut w);
        w.day = sa - 5;
        let vor = stand(&w);
        w.schluss_nachtragen();
        assert_eq!(stand(&w), vor);
        w.day = sa - 30;
        (w.leagues[l].fixtures[n - 10].hg, w.leagues[l].fixtures[n - 10].ag) = (1, 0);
        w.schluss_nachtragen();
        assert_eq!(stand(&w), vor);
        // a cup match of one of the clubs that Saturday: the round goes to the Sunday after, never onto it
        alt(&mut w);
        w.setup_cups(None);
        w.leagues[l].fixtures.sort_by_key(|f| (f.day, f.zeit));
        let f = w.leagues[l].fixtures[n - 1];
        let ci = w.cups.iter().position(|c| c.kind == 0).unwrap();
        w.cups[ci].fx.push(crate::cups::CupFx { f: super::Fixture { day: sa - 1, h: f.h, a: f.a, hg: -1, ag: -1, zeit: 0 }, stage: 34, leg: 0, neutral: true, pens: None, et: false, remis: 0 });
        w.schluss_nachtragen();
        assert!(stand(&w).iter().all(|x| *x == (sa + 1, gut[0].1)), "{:?}", stand(&w));
    }
    /// Level on points (0.9): head-to-head first in Spain and Italy once all its matches are played, goal difference in
    /// England; three clubs level, the live score, an imported base, the switch.
    #[test]
    fn gleichstand_nach_ligaregel() {
        let mut w = welt();
        let l = liga(&w, "FL_062_LEAGUE");
        let t: Vec<usize> = w.leagues[l].teams.iter().copied().take(3).collect();
        let (a, b, d) = (t[0], t[1], t[2]);
        let f = |h, a, hg, ag| crate::world::Fixture { day: 1, h, a, hg, ag, zeit: 0 };
        let reihe = |w: &World| -> Vec<usize> { w.table(l).iter().map(|r| r.club).filter(|c| t.contains(c)).collect() };
        w.day = 1;
        w.leagues[l].basis.clear();
        // a and b both 3 points from each other, b far ahead on goal difference through d
        w.leagues[l].fixtures = vec![f(a, b, 2, 0), f(b, a, 1, 0), f(b, d, 5, 0), f(d, a, 0, 1)];
        als(&mut w, l, "Spanien", 1, None);
        assert_eq!(w.gleichstand(l)[0], "direkt_punkte");
        assert_eq!(reihe(&w), vec![a, b, d], "a 2:0 and 0:1 against b");
        als(&mut w, l, "England", 1, None);
        assert_eq!(reihe(&w), vec![b, a, d], "goal difference in England");
        als(&mut w, l, "Spanien", 1, None);
        w.gleichstand_einfach = true;
        assert_eq!(reihe(&w), vec![b, a, d], "switched off: as before");
        w.gleichstand_einfach = false;
        // the second meeting still open: goal difference for now
        w.leagues[l].fixtures = vec![f(a, b, 1, 0), f(b, a, -1, -1), f(b, d, 5, 0)];
        assert_eq!(reihe(&w), vec![b, a, d]);
        // at the live score of that match: level on points again, all played
        assert_eq!(w.table_live(l, &[(b, a, 0, 0)]).iter().map(|r| r.club).filter(|c| t.contains(c)).next(), Some(a));
        // three level: the mini table of all three, b out on its goal difference there
        w.leagues[l].fixtures = vec![f(a, b, 3, 0), f(b, a, 0, 0), f(b, d, 2, 0), f(d, b, 0, 0), f(d, a, 1, 0), f(a, d, 0, 0)];
        assert_eq!(reihe(&w), vec![a, b, d], "5 points each: +2, -1, -1; b by its goals overall");
        // an imported base hides the matches: goal difference
        w.leagues[l].fixtures = vec![f(a, b, 2, 0), f(b, a, 1, 0), f(b, d, 5, 0), f(d, a, 0, 1)];
        w.leagues[l].basis = vec![(d, [1, 0, 0, 1, 0, 1, 0])];
        assert_eq!(reihe(&w), vec![b, a, d]);
    }
    /// Users (1.12.): the number of substitutions follows the league's rules, in cups and Europe, in the simulation and for FL27.
    #[test]
    fn wechsel_nach_ligaregeln() {
        let mut w = crate::world::testwelt(5);
        let (l, h) = (w.clubs[0].league, 0);
        let std = w.wechsel_regel(None, h);
        assert_eq!((std.max, std.verlaengerung, std.fenster), (5, 1, 3));
        let euro = w.cups.iter().position(|c| c.kind == 1).unwrap();
        assert_eq!(w.wechsel_regel(Some(euro), h).bank, 12);
        for k in 0..w.clubs.len() { let r = w.wechsel_regel(None, k); assert!((3..=5).contains(&r.max) && (3..=15).contains(&r.bank), "{}", w.clubs[k].name); }
        // the league's own value wins over [standard]; Europe keeps its own
        let mut d = (*w.ligaregeln).clone();
        let (land, stufe) = (w.regel_land(l).unwrap().name.clone(), w.regel_liga(l).unwrap().stufe);
        let g = d.land.iter_mut().find(|x| x.name == land).unwrap().liga.iter_mut().find(|g| g.stufe == stufe).unwrap();
        g.wechsel = WechselDatei { wechsel: Some(3), wechselfenster: Some(2), bank: Some(7), ..Default::default() };
        w.ligaregeln = std::sync::Arc::new(d);
        for (cup, max, fenster) in [(None, 3, 2), (Some(euro), 5, 3)] {
            let mut hoechst = 0;
            for _ in 0..30 {
                w.pokal_spiel = cup;
                let res = w.play(0, 1, 0, None, None);
                for s in 0..2u8 {
                    let e: Vec<u8> = res.events.iter().filter(|e| e.side == s && e.kind == 5).map(|e| e.min).collect();
                    assert!(e.len() <= max && e.iter().collect::<std::collections::HashSet<_>>().len() <= fenster);
                    hoechst = hoechst.max(e.len());
                }
            }
            assert_eq!(hoechst, max);
        }
        let z = Career::new(crate::world::testwelt(3), 2, "Test").direktmatch_text().unwrap();
        assert!(z.contains(" ws=5 wv=1"), "{z}");
        // three stoppages used: only the same minute or the break is still free
        let e: Vec<_> = [50u8, 60, 70].iter().map(|&min| crate::world::MatchEvent { min, side: 0, kind: 5, pid: 1, pid2: Some(2) }).collect();
        assert!(!std.fenster_frei(&e, 0, 75) && std.fenster_frei(&e, 0, 70) && std.fenster_frei(&e, 0, 45) && std.fenster_frei(&e, 1, 75) && std.fenster_frei(&e[..2], 0, 75));
    }
    #[test]
    fn gleichstand_nur_bekannte_kriterien() {
        let d = eingebaut();
        let ok = ["diff", "tore", "siege", "direkt_punkte", "direkt_diff", "direkt_tore"];
        assert!(!d.standard.gleichstand.is_empty());
        for k in d.land.iter().flat_map(|x| &x.liga).filter_map(|l| l.gleichstand.as_ref()).chain([&d.standard.gleichstand]).flatten() { assert!(ok.contains(&k.as_str()), "{k}"); }
    }
    #[test]
    fn liga_ohne_eintrag_bekommt_den_standard() {
        let mut w = welt();
        let (a, b) = (liga(&w, "FL_062_LEAGUE"), liga(&w, "FL_074_LEAGUE"));
        als(&mut w, a, "Atlantis", 1, None);
        als(&mut w, b, "Atlantis", 2, Some(a));
        let (ra, rb) = (w.regel(a), w.regel(b));
        assert!(!ra.aus_datei && !ra.sicher && ra.playoffs.is_none() && ra.relegation.is_none() && ra.split.is_none());
        assert_eq!((w.leagues[a].teams.len(), ra.ab, ra.runden), (16, 2, 2), "16 Vereine: 2 Absteiger, Doppelrunde");
        assert_eq!((rb.auf, rb.ab), (2, 0), "so viele Aufsteiger wie oben absteigen; darunter keine Liga");
    }
    #[test]
    fn alte_endrunde_laeuft_zu_ende() {
        let mut w = welt();
        let l = liga(&w, "FL_062_LEAGUE");
        als(&mut w, l, "Mexiko", 1, None);
        // a season planned before the tournaments (turniere.rs) came in ends in its old format
        let neu = w.ligaregeln.clone();
        for x in std::sync::Arc::make_mut(&mut w.ligaregeln).land.iter_mut().flat_map(|x| x.liga.iter_mut()) { x.turnier.clear(); }
        assert_eq!(w.endrunde(l), Some(8), "Liguilla der besten 8");
        assert!(w.endrunde_hin_rueck(l), "Mexiko: Hin- und Rückspiel");
        w.make_fixtures(l);
        assert_eq!(w.leagues[l].fixtures.len(), 15 * 8, "Liga MX: eine einfache Runde");
        w.ligaregeln = neu;
        let letzter = w.leagues[l].fixtures.iter().map(|f| f.day).max().unwrap();
        for f in w.leagues[l].fixtures.iter_mut() { (f.hg, f.ag) = if f.h < f.a { (2, 1) } else { (0, 0) }; }
        w.day = letzter;
        assert_eq!(w.endrunden_pruefen(), vec![l]);
        assert!(w.endrunden_pruefen().is_empty(), "nur einmal je Saison");
        let ci = w.cups.iter().position(|c| c.kind == 4).expect("eigener Wettbewerb Endrunde");
        let top: Vec<usize> = w.table(l).iter().take(8).map(|r| r.club).collect();
        assert_eq!(w.cups[ci].teams, top);
        // the own club (the first of the table) plays its quarter-final in two single matches after the main round
        let own = top[0];
        let mut c = crate::game::Career::new(w, own, "Test");
        let eigene: Vec<u32> = c.world.cups[ci].fx.iter().filter(|x| x.f.h == own || x.f.a == own).map(|x| x.f.day).collect();
        assert_eq!(eigene.len(), 2, "Viertelfinale mit Hin- und Rückspiel");
        assert!(eigene[0] != eigene[1] && eigene.iter().all(|&d| d > letzter), "eigene Termine nach der Hauptrunde");
        assert_eq!(crate::cups::stage_name(c.world.cups[ci].stage, 4), "Viertelfinale");
        c.world.day = eigene[0];
        assert!(matches!(c.today_match(), Some((crate::game::Wo::Pokal(x), _)) if x == ci), "am Spieltag steht die Liguilla-Partie");
        // the rounds follow one another until a champion is found
        let mut runden = 0;
        while c.world.cups[ci].winner.is_none() && runden < 10 {
            for x in c.world.cups[ci].fx.iter_mut().filter(|x| x.f.hg < 0) { (x.f.hg, x.f.ag) = if x.f.h < x.f.a { (2, 0) } else { (1, 1) }; }
            c.world.cup_progress();
            runden += 1;
        }
        let m = c.world.cups[ci].winner.expect("ein Sieger");
        assert_eq!(c.world.leagues[l].meister, Some(m), "der Sieger der Endrunde ist Meister");
        assert!(top.contains(&m));
        let stufen: std::collections::BTreeSet<u8> = c.world.cups[ci].fx.iter().map(|x| x.stage).collect();
        assert_eq!(stufen.len(), 3, "Viertelfinale, Halbfinale, Finale");
        assert_eq!(c.world.cups[ci].fx.len(), 2 * (4 + 2 + 1), "alles mit Hin- und Rückspiel");
    }
    #[test]
    fn abgestiegene_zweite_kommt_in_ihre_regionalliga() {
        let (mut w, [bl, zwei, drei]) = deutschland();
        let (west, bayern) = (liga(&w, "FL_060_LEAGUE"), liga(&w, "FL_061_LEAGUE"));
        als(&mut w, west, "Deutschland", 4, Some(drei));
        als(&mut w, bayern, "Deutschland", 4, Some(drei));
        w.leagues[west].name = "Regionalliga West".into();
        w.leagues[bayern].name = "Regionalliga Bayern".into();
        let fcb = w.clubs.iter().position(|c| crate::farm::kern(&c.name) == crate::farm::kern("Bayern München")).expect("Bayern München in der Probewelt");
        let td = ordnen(&mut w, drei);
        for l in [bl, zwei, west, bayern] { ordnen(&mut w, l); }
        let letzter = *td.last().unwrap();
        w.zweite = vec![(letzter, fcb)];
        let t = tabellen(&w);
        let wechsel = w.saisonwechsel(&t);
        assert!(wechsel.iter().any(|x| x.ab == letzter), "der Letzte steigt ab");
        assert_eq!(w.clubs[letzter].league, bayern, "Bayerns zweite Mannschaft geht in die Regionalliga Bayern, nicht in den Westen");
        assert_eq!(w.clubs[letzter].heimat.as_deref(), Some(w.leagues[bayern].key.as_str()));
    }
    #[test]
    fn ohne_region_heisst_es_staffel_geschaetzt() {
        let (mut w, [_, _, drei]) = deutschland();
        let (a, b) = (liga(&w, "FL_060_LEAGUE"), liga(&w, "FL_061_LEAGUE"));
        als(&mut w, a, "Deutschland", 4, Some(drei));
        als(&mut w, b, "Deutschland", 4, Some(drei));
        let fremd = w.leagues[liga(&w, "BRAZIL_D1_LEAGUE")].teams[0];
        assert_eq!(w.region_fuer(fremd, &[a, b], b), (b, true), "keine Zuordnung: Staffel geschätzt");
        let c = w.leagues[a].teams[0];
        w.clubs[c].heimat = None;
        w.heimat_setzen();
        assert_eq!(w.region_fuer(c, &[a, b], b), (a, false), "wer in einer Staffel spielt, hat sie als Heimat");
    }
    /// Every tier with several groups in the FL worlds: each club of the league above has a group from the data,
    /// or the move says "Staffel geschätzt". Germany, Austria, Spain, Italy, England and France have no gaps.
    #[test]
    fn jede_staffel_hat_zuordnung_oder_hinweis() {
        for welt in ["_FL26Megapack", "_FL26-27-Def", "_FL26MyWorld"] {
            let p = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk").join(welt);
            if !crate::fl27::echte_welt(&p) { continue; }
            let w = World::from_pesdb(&p.join("common/etc/pesdb"), 3).unwrap();
            for o in 0..w.leagues.len() {
                let gruppen: Vec<usize> = w.unter(o).collect();
                if gruppen.len() < 2 { continue; }
                let land = w.leagues[gruppen[0]].land.clone();
                let geschaetzt: Vec<String> = w.leagues[o].teams.iter().filter(|&&c| w.region_fuer(c, &gruppen, gruppen[0]).1).map(|&c| w.clubs[c].name.clone()).collect();
                let pflicht = ["Deutschland", "Österreich", "Spanien", "Italien", "England", "Frankreich"].iter().any(|x| land.contains(x)) || gruppen.iter().any(|&g| w.leagues[g].name.contains("(AUT)"));
                if pflicht { assert!(geschaetzt.is_empty(), "{welt} {}: ohne Zuordnung {:?}", w.leagues[o].name, geschaetzt); }
                eprintln!("{welt} {} → {} Staffeln, {} von {} Vereinen geschätzt", w.leagues[o].name, gruppen.len(), geschaetzt.len(), w.leagues[o].teams.len());
            }
        }
    }
    #[test]
    fn england_pokalsieger_schon_dabei() {
        let w = welt();
        let pl = liga(&w, "ENGLAND_D1_LEAGUE");
        let r = w.leagues[pl].teams.clone();
        let ranks = [(w.leagues[pl].key.clone(), r.clone())].into_iter().collect();
        let pokal = [("England".to_string(), r[2])].into_iter().collect();
        let (mut out, mut taken) = ([vec![], vec![], vec![]], Default::default());
        w.uefa_plaetze(&ranks, &pokal, &[], &mut out, &mut taken);
        let eng = |t: usize| out[t].iter().copied().filter(|c| r.contains(c)).collect::<Vec<_>>();
        assert_eq!(eng(0), r[..4].to_vec(), "1.–4. in die Champions League, der fünfte Platz kommt nur über die EPS dazu");
        assert_eq!(eng(1), vec![r[4], r[5]], "der Pokalplatz geht an den 5., der 5. Platz an den 6.");
        assert_eq!(eng(2), vec![r[6]], "kein Ligapokal: der nächste Ligaplatz");
        let (mut out, mut taken) = ([vec![], vec![], vec![]], Default::default());
        w.uefa_plaetze(&ranks, &pokal, &["ENG".to_string()], &mut out, &mut taken);
        let eng: Vec<usize> = out[0].iter().copied().filter(|c| r.contains(c)).collect();
        assert_eq!((eng, out[1].contains(&r[5])), (r[..5].to_vec(), true), "mit EPS fünf, der 6. in die Europa League");
    }
}

// ---------------------------------------------------------------- kick-off days and times (assets/regeln/anstoss.toml)
fn zeit_lesen(s: &str) -> u16 { let mut t = s.split(':'); let h: u16 = t.next().and_then(|x| x.parse().ok()).unwrap_or(15); let m: u16 = t.next().and_then(|x| x.parse().ok()).unwrap_or(30); h * 60 + m }
/// A slot "day:HH:MM[:weight]" of anstoss.toml: days from the round's Saturday or Wednesday, minutes, weight.
fn slot_lesen(s: &str) -> Option<(i32, u16, u32)> { let t: Vec<&str> = s.split(':').collect(); Some((t.first()?.parse().ok()?, zeit_lesen(&format!("{}:{}", t.get(1)?, t.get(2)?)), t.get(3).and_then(|g| g.parse().ok()).unwrap_or(1))) }
/// The slots `art` (wochenende, woche) of a league's entry, else the standard's.
fn anstoss_slots(eintrag: Option<&serde_json::Value>, art: &str) -> Vec<(i32, u16, u32)> {
    let v = eintrag.and_then(|e| e[art].as_array().cloned()).or_else(|| crate::regeln::wert_oder("anstoss", &format!("standard.{art}")).and_then(|v| v.as_array().cloned())).unwrap_or_default(); // roh
    v.iter().filter_map(|x| x.as_str().and_then(slot_lesen)).collect()
}
/// The file spielplan.json of a pack and what the world keeps of it for its season.
#[derive(serde::Deserialize)]
struct PlanDatei { saison: u32, laenderspielpausen: Vec<[u32; 2]>, europa: Vec<Vec<u32>>, ligen: Vec<PlanLiga> }
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct PlanLiga { pub land: String, pub stufe: u8, pub spiele: Vec<(u32, String, u32, u32)> }
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct PlanTage { pub saison: u32, pub pausen: [(u32, u32); 4], pub europa: Vec<Vec<u32>>, pub ligen: Vec<PlanLiga> }
/// "MM-DD" as a day of the season (day 0 = 1 July).
pub(crate) fn tag_lesen(s: &str) -> Option<u32> { let (m, d) = s.split_once('-')?; let z: (u32, u32) = (m.parse().ok()?, d.parse().ok()?); (0..crate::date::SEASON_DAYS).find(|&t| { let x = crate::date::ymd(0, t); (x.1, x.2) == z }) }
/// "HH:MM" of a kick-off (0 = not set: an old save, shown as "15:30").
pub fn zeit_text(z: u16) -> String { let z = if z == 0 { 15 * 60 + 30 } else { z }; format!("{:02}:{:02}", z / 60, z % 60) }
impl World {
    /// Kick-off of match `i` of cup `ci` (anstoss.toml [pokal]). European nights (Fabian 02.12.: every match of an
    /// evening had the same time): the evening's matches go through the list in turn from a start that differs per
    /// day, in CET, shown in the home club's local time ([zeitzone]); finals on neutral ground stay in CET. National
    /// cups: one time per match from the day's list.
    pub fn anstoss_pokal(&self, ci: usize, i: usize) -> u16 {
        let (cup, x) = (&self.cups[ci], &self.cups[ci].fx[i]);
        let (d, h, a) = (x.f.day, x.f.h, x.f.a);
        let w = |k: &str| crate::regeln::wert_oder("anstoss", &format!("pokal.{k}")); // roh
        let liste = |k: &str| -> Vec<String> { w(k).map(|v| v.as_array().cloned().unwrap_or_else(|| vec![v.clone()])).unwrap_or_default().iter().filter_map(|x| x.as_str().map(String::from)).collect() };
        let wahl = |l: Vec<String>, n: u64| if l.is_empty() { "20:30".to_string() } else { l[n as usize % l.len()].clone() };
        let mix = |v: u64| v.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33;
        let zone = |c: usize| self.zeitzone(c);
        let wt = crate::date::weekday(d);
        let s = match cup.kind {
            k @ 1..=3 if x.stage == 34 => wahl(liste(&format!("k{k}_finale")), 0),
            3 if zone(h) >= 2 && !x.neutral => wahl(liste("k3_frueh"), 0),
            k @ 1..=3 => {
                let l = match (k, x.stage) { (1, 31) => liste("k1_achtel"), (1, 32 | 33) => liste("k1_ko"), _ => liste(&format!("k{k}")) };
                // the n-th match of this evening in this cup
                let n = cup.fx[..i].iter().filter(|y| y.f.day == d).count() as u64;
                wahl(l, n + mix(d as u64))
            }
            0 if cup.key.is_empty() && cup.country.is_empty() && x.stage == 34 => wahl(liste("supercup"), 0),
            0 if x.stage == 34 => wahl(liste("k0_finale"), 0),
            0 => wahl(liste(match wt { 6 => "k0_sonntag", 4 | 5 => "k0_wochenende", _ => "k0_woche" }), mix(h as u64 * 7919 + a as u64 * 104_729 + d as u64 * 31)),
            k => wahl(liste(&format!("k{k}")), 0),
        };
        let ort = if (1..=3).contains(&cup.kind) && !x.neutral { zone(h) * 60 } else { 0 };
        (zeit_lesen(&s) as i64 + ort).clamp(1, 24 * 60 - 1) as u16
    }
    /// Hours from CET of club `c`'s home ground (anstoss.toml [zeitzone], by the country of its league).
    pub fn zeitzone(&self, c: usize) -> i64 {
        self.leagues.get(self.clubs[c].league).and_then(|l| crate::regeln::wert_oder("anstoss", &format!("zeitzone.{}", l.land))).and_then(|v| v.as_i64()).unwrap_or(0) // roh
    }
    /// Saves from before the spread kick-offs (Fabian 02.12.: everything at 15:30, a whole European evening at one
    /// time): future rounds without a time spread over the league's days and times, future cup matches their time by
    /// the rules (the day stays). Played matches, today and tomorrow stay as they are. Returns the matches changed.
    pub fn anstoss_nachtragen(&mut self) -> usize {
        self.anstoss_neu = true;
        let ab = self.day + 2;
        let mut n = 0;
        for ci in 0..self.cups.len() {
            for i in 0..self.cups[ci].fx.len() {
                let f = &self.cups[ci].fx[i].f;
                if f.hg >= 0 || f.day < ab { continue; }
                let z = self.anstoss_pokal(ci, i);
                if z != self.cups[ci].fx[i].f.zeit { self.cups[ci].fx[i].f.zeit = z; n += 1; }
            }
        }
        let pokal: std::collections::HashSet<(usize, u32)> = self.cups.iter().flat_map(|c| c.fx.iter().flat_map(|x| [(x.f.h, x.f.day), (x.f.a, x.f.day)])).collect();
        for l in 0..self.leagues.len() {
            let offen = |w: &World| w.leagues[l].fixtures.iter().filter(|f| f.zeit == 0 && f.hg < 0 && f.day >= ab).count();
            let vor = offen(self);
            if vor == 0 { continue; }
            self.anstoss_mit(l, &pokal, ab);
            n += vor - offen(self);
        }
        n
    }
    /// The matches of each round spread over the league's real days and times: weekend rounds Friday to Monday,
    /// midweek rounds Tuesday to Thursday, in proportion to the slots' weights; the same order every season.
    pub fn anstoss_verteilen(&mut self, l: usize) {
        let pokal: std::collections::HashSet<(usize, u32)> = self.cups.iter().flat_map(|c| c.fx.iter().flat_map(|x| [(x.f.h, x.f.day), (x.f.a, x.f.day)])).collect();
        self.anstoss_mit(l, &pokal, 0);
    }
    /// All leagues, with the cup days counted once.
    pub fn anstoss_alle(&mut self) {
        let pokal: std::collections::HashSet<(usize, u32)> = self.cups.iter().flat_map(|c| c.fx.iter().flat_map(|x| [(x.f.h, x.f.day), (x.f.a, x.f.day)])).collect();
        for l in 0..self.leagues.len() { self.anstoss_mit(l, &pokal, 0); }
    }
    /// The league's entry in anstoss.toml.
    fn anstoss_eintrag(&self, l: usize) -> Option<serde_json::Value> {
        let lg = &self.leagues[l];
        crate::regeln::wert_oder("anstoss", "liga")?.as_array()?.iter().find(|e| e["land"].as_str() == Some(lg.land.as_str()) && e["stufe"].as_u64() == Some(lg.stufe as u64)).cloned()
    }
    /// The last match day (anstoss.toml `schluss`, ewankirky and Fabian 23.12.): day and time everybody plays at, for the
    /// matches `runde` of group `g` on match day `d`; without an entry the league's main weekend slot. Next to a cup or
    /// league match of one of the clubs the other day of the weekend; None when that is taken too.
    fn schluss_termin(&self, l: usize, g: usize, d: u32, runde: &[Fixture], ab: u32, pokal: &std::collections::HashSet<(usize, u32)>, belegt: &std::collections::HashSet<(usize, u32)>) -> Option<(u32, u16)> {
        let e = self.anstoss_eintrag(l);
        let wochenende = crate::date::weekday(d) >= 4;
        let feld = |k: &str| e.as_ref().and_then(|e| e.get(k)).and_then(|v| v.as_str()).and_then(slot_lesen).filter(|_| wochenende);
        let haupt = || {
            let v = anstoss_slots(e.as_ref(), if wochenende { "wochenende" } else { "woche" }); // roh
            let tag = |s: &(i32, u16, u32)| (0..=1).contains(&s.0);
            v.iter().rev().filter(|s| tag(s)).max_by_key(|s| s.2).or_else(|| v.iter().rev().max_by_key(|s| s.2)).copied()
        };
        let oben = if g == 0 && !self.leagues[l].gruppen.is_empty() { feld("schluss_oben") } else { None }; // roh
        let (t, zeit, _) = oben.or_else(|| feld("schluss")).or_else(haupt)?; // roh
        // a round set on another day than Saturday (a real fixture list) keeps its day
        let tage = if wochenende && crate::date::weekday(d) != 5 { vec![0] } else { vec![t, 0, 1] };
        let frei = |x: u32| x >= ab && runde.iter().flat_map(|f| [f.h, f.a]).all(|c| (x.saturating_sub(1)..=x + 1).all(|y| !pokal.contains(&(c, y)) && !belegt.contains(&(c, y))));
        tage.into_iter().map(|t| (d as i64 + t as i64).max(1) as u32).find(|&x| frei(x)).map(|x| (x, zeit))
    }
    /// The group of a match after a split (0 without one).
    fn gruppe_von(&self, l: usize, f: &Fixture) -> usize { self.leagues[l].gruppen.iter().position(|g| g.contains(&f.h)).unwrap_or(0) }
    /// No last match day yet: the split or the title round is still to come.
    fn schluss_offen(&self, l: usize) -> bool { !self.leagues[l].turniere.is_empty() || (self.leagues[l].gruppen.is_empty() && self.split_fuer(l).is_some()) || self.endrunde(l).is_some() }
    /// Saves from before the common last match day, and a live start's real fixtures: a league's (or split group's) last
    /// round moves to its day and time while none of it is played and it is a week away or more. Returns the leagues changed.
    pub fn schluss_nachtragen(&mut self) -> Vec<usize> {
        let pokal: std::collections::HashSet<(usize, u32)> = self.cups.iter().flat_map(|c| c.fx.iter().flat_map(|x| [(x.f.h, x.f.day), (x.f.a, x.f.day)])).collect();
        let mut out = vec![];
        for l in 0..self.leagues.len() {
            if self.leagues[l].ohne_spiele() || self.schluss_offen(l) { continue; }
            let gruppen = if self.leagues[l].gruppen.is_empty() { vec![self.leagues[l].teams.clone()] } else { self.leagues[l].gruppen.clone() };
            for (g, teams) in gruppen.iter().enumerate() {
                let fx = &self.leagues[l].fixtures;
                // the last round: the matches that are the last one for both clubs, complete
                let mut letztes: std::collections::HashMap<usize, usize> = Default::default();
                let mut reihe: Vec<usize> = (0..fx.len()).collect();
                reihe.sort_by_key(|&i| (fx[i].day, fx[i].zeit));
                for i in reihe { letztes.insert(fx[i].h, i); letztes.insert(fx[i].a, i); }
                let runde: Vec<usize> = (0..fx.len()).filter(|i| teams.contains(&fx[*i].h) && letztes.get(&fx[*i].h) == Some(i) && letztes.get(&fx[*i].a) == Some(i)).collect();
                if runde.is_empty() || runde.len() != teams.len() / 2 || runde.iter().any(|&i| fx[i].hg >= 0 || fx[i].day < self.day + 7) { continue; }
                // its Saturday; a round spread over more than a weekend stays
                let (von, bis) = (runde.iter().map(|&i| fx[i].day).min().unwrap(), runde.iter().map(|&i| fx[i].day).max().unwrap());
                let sa = crate::date::samstag(von.saturating_sub(1));
                if bis > sa + 2 { continue; }
                let belegt = (0..fx.len()).filter(|i| !runde.contains(i)).flat_map(|i| [(fx[i].h, fx[i].day), (fx[i].a, fx[i].day)]).collect();
                let spiele: Vec<Fixture> = runde.iter().map(|&i| fx[i]).collect();
                let Some((tag, zeit)) = self.schluss_termin(l, g, sa, &spiele, self.day + 5, &pokal, &belegt) else { continue };
                if spiele.iter().all(|f| (f.day, f.zeit) == (tag, zeit)) { continue; }
                for i in runde { let f = &mut self.leagues[l].fixtures[i]; (f.day, f.zeit) = (tag, zeit); }
                if out.last() != Some(&l) { out.push(l); }
            }
        }
        for &l in &out { self.leagues[l].fixtures.sort_by_key(|f| (f.day, f.zeit)); }
        out
    }
    /// Only rounds and days from `ab` on (0: all; a save made up later: from the day after tomorrow).
    fn anstoss_mit(&mut self, l: usize, pokal: &std::collections::HashSet<(usize, u32)>, ab: u32) {
        let eintrag = self.anstoss_eintrag(l);
        // days already taken by this league's matches with a time (a split's second part, the round before)
        let mut belegt: std::collections::HashSet<(usize, u32)> = self.leagues[l].fixtures.iter().filter(|f| f.zeit > 0 || f.day < ab).flat_map(|f| [(f.h, f.day), (f.a, f.day)]).collect();
        let mut tops: std::collections::HashMap<usize, u32> = Default::default();
        // the last match day, per split group
        let mut letzter: std::collections::HashMap<usize, u32> = Default::default();
        if !self.schluss_offen(l) { for f in &self.leagues[l].fixtures { let t = letzter.entry(self.gruppe_von(l, f)).or_default(); *t = f.day.max(*t); } }
        let (wochenende, woche) = (anstoss_slots(eintrag.as_ref(), "wochenende"), anstoss_slots(eintrag.as_ref(), "woche")); // roh
        // clubs with a cup or European match: no league match the day before or after it (Fabian 25.11.: Thursday in
        // Europe, then not on Friday)
        let frei = |h: usize, a: usize, tag: u32| ![h, a].iter().any(|&t| (tag.saturating_sub(1)..=tag + 1).any(|d| pokal.contains(&(t, d))));
        let mut tage: Vec<u32> = self.leagues[l].fixtures.iter().filter(|f| f.zeit == 0 && f.hg < 0 && f.day >= ab).map(|f| f.day).collect();
        tage.sort_unstable();
        tage.dedup();
        // nothing before a career begins: a round of 1 August has no Friday match in its first season
        let erster = if self.season == 0 { crate::date::KARRIERE_START as i64 + 1 } else { 1 };
        for d in tage {
            let liste = if crate::date::weekday(d) >= 4 { &wochenende } else { &woche };
            if liste.is_empty() { continue; }
            let mut idx: Vec<usize> = (0..self.leagues[l].fixtures.len()).filter(|&i| self.leagues[l].fixtures[i].day == d && self.leagues[l].fixtures[i].zeit == 0 && self.leagues[l].fixtures[i].hg < 0).collect();
            // the last match day: everybody (of a split group) at the same time
            for g in 0..self.leagues[l].gruppen.len().max(1) {
                if letzter.get(&g) != Some(&d) { continue; }
                let (runde, rest): (Vec<usize>, Vec<usize>) = idx.iter().partition(|&&i| self.gruppe_von(l, &self.leagues[l].fixtures[i]) == g);
                let spiele: Vec<Fixture> = runde.iter().map(|&i| self.leagues[l].fixtures[i]).collect();
                let Some((tag, zeit)) = self.schluss_termin(l, g, d, &spiele, ab, pokal, &belegt) else { continue };
                for i in runde { let f = &mut self.leagues[l].fixtures[i]; (f.day, f.zeit) = (tag, zeit); belegt.insert((f.h, tag)); belegt.insert((f.a, tag)); }
                idx = rest;
            }
            // a fixed shuffle per round, so nobody always plays on Friday; the strongest pairing first, it gets the top slot
            let los = |f: &Fixture| ((f.h as u64 * 7919 + f.a as u64 * 104_729 + d as u64 * 31) ^ 0x9e37).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20;
            idx.sort_by_key(|&i| los(&self.leagues[l].fixtures[i]));
            // not the same club every week: each top slot a club had counts against it
            let staerke = |i: usize| { let f = &self.leagues[l].fixtures[i]; let hatte = |c: usize| *tops.get(&c).unwrap_or(&0) as f32; self.club(f.h).level + self.club(f.a).level - 2.5 * (hatte(f.h) + hatte(f.a)) };
            let topspiel = idx.iter().copied().max_by(|&x, &y| staerke(x).total_cmp(&staerke(y)));
            let gesamt: u32 = liste.iter().map(|s| s.2).sum::<u32>().max(1);
            let n = idx.len().max(1) as u32;
            // the slots of this round, in proportion to the weights; `top` first when the league names one
            // more weight than matches: which slots stay empty changes from round to round (a Monday match only sometimes)
            let off = (los(&Fixture { day: d, h: 0, a: 0, hg: -1, ag: -1, zeit: 0 }) % gesamt as u64) as u32;
            let mut plaetze: Vec<(i32, u16, u32)> = (0..n).map(|k| { let ziel = (k * gesamt / n + off) % gesamt; let mut summe = 0; liste.iter().find(|s| { summe += s.2; ziel < summe }).copied().unwrap_or(liste[0]) }).collect();
            let top = eintrag.as_ref().and_then(|e| e.get("top")).and_then(|v| v.as_str()).filter(|_| crate::date::weekday(d) >= 4).and_then(|t| { let x: Vec<&str> = t.splitn(2, ':').collect(); Some((x.first()?.parse::<i32>().ok()?, zeit_lesen(x.get(1)?))) });
            if let (Some(t), Some(i)) = (top, topspiel) {
                { let f = &self.leagues[l].fixtures[i]; for c in [f.h, f.a] { *tops.entry(c).or_default() += 1; } }
                idx.retain(|&x| x != i);
                idx.insert(0, i);
                if let Some(p) = plaetze.iter().position(|s| (s.0, s.1) == t) { let s = plaetze.remove(p); plaetze.insert(0, s); }
            }
            let tag = |s: &(i32, u16, u32)| (d as i64 + s.0 as i64).max(erster) as u32;
            for i in idx {
                let (h, a) = (self.leagues[l].fixtures[i].h, self.leagues[l].fixtures[i].a);
                // own slot order first, then any other day of the round; never within a day of another match of either club
                let ok = |t: u32, b: &std::collections::HashSet<(usize, u32)>| t >= ab && frei(h, a, t) && ![h, a].iter().any(|&c| (t.saturating_sub(1)..=t + 1).any(|e| b.contains(&(c, e))));
                let p = plaetze.iter().position(|s| ok(tag(s), &belegt));
                let s = match p { Some(p) => plaetze.remove(p), None => { if !plaetze.is_empty() { plaetze.pop(); } liste.iter().find(|x| ok(tag(x), &belegt)).copied().unwrap_or((0, liste[0].1, 1)) } };
                let t = tag(&s);
                belegt.insert((h, t));
                belegt.insert((a, t));
                let f = &mut self.leagues[l].fixtures[i];
                f.day = t;
                f.zeit = s.1;
            }
        }
        self.leagues[l].fixtures.sort_by_key(|f| (f.day, f.zeit));
    }
}
