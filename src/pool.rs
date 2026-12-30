//! Inhaltspool im Posteingang (Punkt 5, Teil 1.2): port of pesm/core/inhalt/{komposition,pool,vorgang}.py and the pool
//! part of backend/vorgang.py. Themes (assets/inhalt/pesm/core/inhalt/themen/*.toml), catalogue (katalog.toml),
//! occasions (anlaesse.toml) and texts (pool_*.json, `pool.<thema>.<e|a|r|x>.<id>`, building blocks `pool.b.<slot>`)
//! are the original's, copied unchanged; the numbers that stood in its code are in assets/regeln/posteingang.toml.
//! A conversation: an opening coloured by the player's personality, 4–6 answers (at least one that solves, one that
//! makes it worse and one neutral, when the theme has them), the reaction (how the answer lands with this type) and
//! the outcome; the effects go through CalcioM's own ways (morale, relation, promises, money, board/fans/media).
use crate::game::*;
use crate::mensch::{arr, cw, zufall};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::OnceLock;

fn r(k: &str) -> f32 { crate::regeln::f("posteingang", k) }
fn t(k: &str) -> &'static str { crate::inhalt::t(k) }
fn r_d(k: &str) -> usize { crate::regeln::f("drosselung", k) as usize }

fn pfad(name: &str) -> std::path::PathBuf { crate::inhalt::ordner().join("pesm/core/inhalt").join(name) }
/// The catalogue: strategies, tones, groups, effect weights, limits.
pub fn katalog() -> &'static Value {
    static K: OnceLock<Value> = OnceLock::new();
    K.get_or_init(|| crate::inhalt::lesen(&pfad("katalog.toml")).unwrap_or(Value::Null))
}
fn anlaesse() -> &'static Value {
    static A: OnceLock<Value> = OnceLock::new();
    A.get_or_init(|| crate::inhalt::lesen(&pfad("anlaesse.toml")).map(|v| v["anlass"].clone()).unwrap_or(Value::Null))
}
/// All themes (id → theme with the original's defaults filled in); a theme id twice is an error of the data.
pub fn themen() -> &'static BTreeMap<String, Value> {
    static T: OnceLock<BTreeMap<String, Value>> = OnceLock::new();
    T.get_or_init(|| {
        let mut aus = BTreeMap::new();
        let mut dateien: Vec<_> = std::fs::read_dir(pfad(crate::id("themen"))).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().map_or(false, |e| e == "toml")).collect()).unwrap_or_default();
        dateien.sort();
        for f in dateien {
            let Ok(v) = crate::inhalt::lesen(&f) else { continue };
            for (tid, th) in v["thema"].as_object().cloned().unwrap_or_default() {
                let mut m: Map<String, Value> = serde_json::from_value(serde_json::json!({"id": tid, "wenn": [], "kanal": crate::id("mail"), "dringlichkeit": 1, "sperre_tage": 21,
                    "haeufigkeit": 1.0, "eroeffnung": [], "antwort": [], "reaktion": [], "ausgang": []})).unwrap();
                for (k, w) in th.as_object().cloned().unwrap_or_default() { m.insert(k, w); }
                assert!(aus.insert(tid.clone(), Value::Object(m)).is_none(), "Thema {tid} doppelt"); // roh
            }
        }
        aus
    })
}

// ---------------------------------------------------------------- komposition.py
/// Personality type from the traits, else from the character values (0…1); "neutral" when nothing stands out.
pub fn typ(merkmale: &[String], ch: &[f32]) -> &'static str {
    for paar in arr("posteingang", "typ.merkmale") {
        let name = paar[0].as_str().unwrap_or_default();
        if paar[1].as_array().map_or(false, |ids| ids.iter().any(|i| merkmale.iter().any(|m| Some(m.as_str()) == i.as_str()))) {
            return Box::leak(name.to_string().into_boxed_str());
        }
    }
    let w = |i: usize| ch.get(i).copied().unwrap_or(0.5);
    use crate::mensch::{EHRGEIZ, LOYAL, NERVEN, TEMPERAMENT};
    if w(TEMPERAMENT) >= r("typ.hitzig_temperament_ab") { return crate::id("hitzig"); }
    if w(LOYAL) <= r("typ.wechselfreudig_loyalitaet_bis") { return crate::id("wechselfreudig"); }
    if w(NERVEN) <= r("typ.sensibel_nerven_bis") { return crate::id("sensibel"); }
    if w(EHRGEIZ) >= r("typ.ehrgeizig_ehrgeiz_ab") { return crate::id("ehrgeizig"); }
    if w(LOYAL) >= r("typ.loyal_loyalitaet_ab") { return crate::id("loyal"); }
    if w(NERVEN) >= r("typ.gelassen_nerven_ab") && w(TEMPERAMENT) <= r("typ.gelassen_temperament_bis") { return crate::id("gelassen"); }
    crate::id("neutral")
}
/// One element, the same for the same seed; what was already said is skipped while there is something else.
pub fn waehle<'a, T>(liste: &'a [T], samen: &str, vermeide: &[String], schluessel: impl Fn(&T) -> String) -> Option<&'a T> {
    if liste.is_empty() { return None; }
    let i0 = (zufall(&[crate::id("waehle"), samen]) * liste.len() as f32) as usize % liste.len();
    (0..liste.len()).map(|o| &liste[(i0 + o) % liste.len()]).find(|x| !vermeide.contains(&schluessel(x))).or(Some(&liste[i0]))
}
/// The variants of a text: a list `key.0, key.1 …` or one text.
pub fn varianten(key: &str) -> Vec<&'static str> {
    let eins = t(key);
    if !eins.is_empty() { return vec![eins]; }
    (0..).map(|i| t(&format!("{key}.{i}"))).take_while(|s| !s.is_empty()).collect()
}
/// Building block `pool.b.<slot>`; a variant for the type (`pool.b.<slot>.<typ>`) goes first (colouring by personality).
fn baustein(slot: &str, tp: &str, samen: &str) -> &'static str {
    let mut v = varianten(&format!("pool.b.{slot}.{tp}"));
    if v.is_empty() { v = varianten(&format!("pool.b.{slot}")); }
    waehle(&v, &format!("{samen}|{slot}"), &[], |x| x.to_string()).copied().unwrap_or("")
}
/// Puts a template together: `{b.slot}` = building block (two levels deep), `{name}` = variable; spaces tidied.
pub fn komponiere(vorlage: &str, tp: &str, samen: &str, var: &BTreeMap<String, String>, tiefe: u8) -> String {
    let mut aus = String::new();
    let mut rest = vorlage;
    while let Some(a) = rest.find('{') {
        aus.push_str(&rest[..a]);
        let nach = &rest[a + 1..];
        match nach.find('}') {
            Some(e) if nach[..e].chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.') && !nach[..e].is_empty() => {
                let k = &nach[..e];
                if let Some(slot) = k.strip_prefix(crate::id("b.")) {
                    let b = baustein(slot, tp, samen);
                    aus.push_str(&if tiefe < 2 { komponiere(b, tp, &format!("{samen}|{k}"), var, tiefe + 1) } else { b.to_string() });
                } else { aus.push_str(var.get(k).map(|s| s.as_str()).unwrap_or("")); }
                rest = &nach[e + 1..];
            }
            _ => { aus.push('{'); rest = nach; }
        }
    }
    aus.push_str(rest);
    let mut s = aus.split_whitespace().collect::<Vec<_>>().join(" ");
    for z in [",", ".", "!", "?", ";", ":"] { s = s.replace(&format!(" {z}"), z); }
    s.trim().to_string()
}

// ---------------------------------------------------------------- pool.py
/// One condition against the context (missing value = not met): numbers with <, <=, >, >=; lists and texts `feld:a,b`.
pub fn bedingung(b: &str, k: &Map<String, Value>) -> bool {
    let i = b.find(|c: char| !(c.is_ascii_lowercase() || c == '_')).unwrap_or(b.len());
    let (feld, rest) = b.split_at(i);
    let (op, wert) = ["<=", ">=", "<", ">", ":"].iter().find_map(|o| rest.strip_prefix(o).map(|w| (*o, w))).unwrap_or(("?", ""));
    let Some(v) = k.get(feld) else { return false };
    if op == ":" {
        let gesucht: Vec<&str> = wert.split(',').collect();
        return match v { Value::Array(a) => a.iter().any(|x| x.as_str().map_or(false, |s| gesucht.contains(&s))), Value::String(s) => gesucht.contains(&s.as_str()), x => gesucht.contains(&x.to_string().as_str()) };
    }
    let (Some(v), Ok(z)) = (v.as_f64(), wert.parse::<f64>()) else { return false };
    match op { "<" => v < z, "<=" => v <= z, ">" => v > z, ">=" => v >= z, _ => false }
}
pub fn passt(wenn: &Value, k: &Map<String, Value>) -> bool { wenn.as_array().map_or(true, |w| w.iter().all(|b| b.as_str().map_or(true, |b| bedingung(b, k)))) }
/// Sum of the weighted effects (catalogue): positive solves, negative makes it worse.
pub fn bewertung(wirkungen: &Value) -> f32 {
    let kat = &katalog()["wirkung"];
    let mut s = 0.0;
    for w in wirkungen.as_array().into_iter().flatten() {
        let ziel = w["ziel"].as_str().unwrap_or_default();
        let Some(g) = kat[ziel]["gewicht"].as_f64() else { continue };
        let d = w["delta"].as_f64().unwrap_or(0.0);
        s += match ziel { "zusage" => g, "kosten" => g * w["betrag"].as_f64().unwrap_or(0.0) / 1_000_000.0, "nachlass" => g * d * 100.0 / 4.0, "rolle" => 0.0, _ => g * d / 4.0 };
    }
    s as f32
}
pub fn klasse(wirkungen: &Value) -> &'static str {
    let s = bewertung(wirkungen) as f64;
    let b = &katalog()["bewertung"];
    if s >= b["loesend"].as_f64().unwrap_or(2.0) { crate::id("loesend") } else if s <= b["verschlimmernd"].as_f64().unwrap_or(-2.0) { crate::id("verschlimmernd") } else { crate::id("neutral") }
}
/// The pool theme for an occasion: the first whose triggers hold; `erzwingen` (the talk is wanted anyway) takes the last, the general one.
pub fn thema_fuer(anlass: &str, k: &Map<String, Value>, erzwingen: bool) -> Option<String> {
    let liste: Vec<&str> = anlaesse()[anlass].as_array().into_iter().flatten().filter_map(|x| x.as_str()).filter(|x| themen().contains_key(*x)).collect();
    liste.iter().find(|x| passt(&themen()[**x]["wenn"], k)).or(if erzwingen { liste.last() } else { None }).map(|x| x.to_string())
}
/// Themes whose triggers hold, urgent ones first.
pub fn kandidaten(k: &Map<String, Value>) -> Vec<&'static Value> {
    let mut v: Vec<&Value> = themen().values().filter(|x| passt(&x["wenn"], k)).collect();
    v.sort_by_key(|x| (-x["dringlichkeit"].as_i64().unwrap_or(1), x["id"].as_str().unwrap_or_default().to_string()));
    v
}
fn text(key: &str, tp: &str, samen: &str, var: &BTreeMap<String, String>) -> String {
    let v = varianten(key);
    let vorlage = waehle(&v, &format!("{samen}|{key}"), &[], |x| x.to_string()).copied().unwrap_or("");
    komponiere(vorlage, tp, &format!("{samen}|{key}"), var, 0)
}
/// Of a list with `typ` and `wenn`: the ones for this type first, else the ones without a type, else any that hold.
fn nach_typ<'a>(liste: &'a Value, tp: &str, k: &Map<String, Value>) -> Vec<&'a Value> {
    let ok: Vec<&Value> = liste.as_array().into_iter().flatten().filter(|e| passt(&e["wenn"], k)).collect();
    let typisch: Vec<&Value> = ok.iter().copied().filter(|e| e["typ"].as_array().map_or(false, |a| a.iter().any(|x| x.as_str() == Some(tp)))).collect();
    if !typisch.is_empty() { return typisch; }
    let ohne: Vec<&Value> = ok.iter().copied().filter(|e| e["typ"].as_array().map_or(true, |a| a.is_empty())).collect();
    if ohne.is_empty() { ok } else { ohne }
}
/// The opening: an id not in `vermeide` (the ones shown last to this player) while there is another that fits; (id, text).
pub fn eroeffnung(tid: &str, k: &Map<String, Value>, tp: &str, samen: &str, var: &BTreeMap<String, String>, vermeide: &[String]) -> (String, String) {
    let l = nach_typ(&themen()[tid]["eroeffnung"], tp, k);
    let id = |x: &&Value| x["id"].as_str().unwrap_or_default().to_string();
    // the type's own openings first; when this player has seen them all, the general ones that fit come before a repeat
    let neu = |l: Vec<&'static Value>| -> Vec<&'static Value> { l.into_iter().filter(|x| !vermeide.contains(&id(x))).collect() };
    let alle: Vec<&Value> = themen()[tid]["eroeffnung"].as_array().into_iter().flatten().filter(|e| passt(&e["wenn"], k)).collect();
    let (a, b) = (neu(l.clone()), neu(alle));
    let wahl = if !a.is_empty() { a } else if !b.is_empty() { b } else { l };
    let Some(e) = waehle(&wahl, &format!("{samen}|e"), vermeide, id) else { return (String::new(), String::new()) };
    let id = e["id"].as_str().unwrap_or_default().to_string();
    let text = text(&format!("pool.{tid}.e.{id}"), tp, samen, var);
    (id, text)
}
/// One answer offered: id, strategy, tone, class (solves / neutral / worse) and its text.
#[derive(Clone, Debug)]
pub struct Option_ { pub id: String, pub strategie: String, pub ton: String, pub klasse: &'static str, pub text: String, pub wirkungen: Value }
/// 4 to 6 answers of this round: only offered ones, at least one per class (when the theme has it), different
/// strategies, at most two of one tone; ordered by strategy.
pub fn optionen(tid: &str, k: &Map<String, Value>, tp: &str, samen: &str, var: &BTreeMap<String, String>) -> Vec<Option_> {
    let gr = &katalog()["grenzen"]["optionen_je_runde"];
    let (lo, hi) = (gr[0].as_u64().unwrap_or(4) as usize, gr[1].as_u64().unwrap_or(6) as usize);
    let pool: Vec<(&Value, &'static str)> = themen()[tid]["antwort"].as_array().into_iter().flatten().filter(|a| passt(&a["wenn"], k)).map(|a| (a, klasse(&a["wirkungen"]))).collect();
    let n = lo + (zufall(&[samen, tid, crate::id("n")]) * (hi - lo + 1) as f32) as usize;
    let id = |a: &Value| a["id"].as_str().unwrap_or_default().to_string();
    let mut gew: Vec<(&Value, &'static str)> = vec![];
    for kl in [crate::id("loesend"), crate::id("verschlimmernd"), crate::id("neutral")] {
        let l: Vec<&(&Value, &str)> = pool.iter().filter(|x| x.1 == kl && !gew.iter().any(|g| id(g.0) == id(x.0))).collect();
        if let Some(x) = waehle(&l, &format!("{samen}|{kl}"), &[], |x| id(x.0)) { gew.push(**x); }
    }
    let mut rest: Vec<(&Value, &'static str)> = pool.iter().copied().filter(|x| !gew.iter().any(|g| id(g.0) == id(x.0))).collect();
    rest.sort_by(|a, b| zufall(&[samen, &id(a.0)]).partial_cmp(&zufall(&[samen, &id(b.0)])).unwrap());
    let s = |a: &Value| a["strategie"].as_str().unwrap_or_default().to_string();
    let ton = |a: &Value| a["ton"].as_str().unwrap_or_default().to_string();
    for x in &rest {
        if gew.len() >= n { break; }
        let strategien: Vec<String> = gew.iter().map(|g| s(g.0)).collect();
        if strategien.contains(&s(x.0)) && { let mut u = strategien.clone(); u.sort(); u.dedup(); u.len() } < 3 { continue; }
        if gew.iter().filter(|g| ton(g.0) == ton(x.0)).count() >= 2 { continue; }
        gew.push(*x);
    }
    for x in &rest { if gew.len() >= n.min(pool.len()) { break; } if !gew.iter().any(|g| id(g.0) == id(x.0)) { gew.push(*x); } }
    let reihe = |a: &Value| katalog()["strategien"].as_array().and_then(|l| l.iter().position(|x| x.as_str() == a["strategie"].as_str())).unwrap_or(99);
    gew.sort_by_key(|x| (reihe(x.0), id(x.0)));
    gew.into_iter().map(|(a, kl)| {
        let mut v = var.clone();
        if let Some(fr) = a["wirkungen"].as_array().into_iter().flatten().find(|w| w["ziel"] == "zusage").and_then(|w| w["frist"].as_u64()) { v.insert(crate::id("frist").into(), fr.to_string()); }
        Option_ { id: id(a), strategie: s(a), ton: ton(a), klasse: kl, text: text(&format!("pool.{tid}.a.{}", id(a)), tp, samen, &v), wirkungen: a["wirkungen"].clone() }
    }).collect()
}
/// How the answer lands: its class, moved by the personality type; moody players tip one way or the other by seed.
pub fn gruppe(o: &Option_, tp: &str, samen: &str) -> &'static str {
    let mut stufe: i32 = match o.klasse { "verschlimmernd" => 0, "neutral" => 1, _ => 2 };
    let tw = crate::regeln::wert("posteingang", &format!("typ_wirkung.{tp}"));
    stufe += tw[format!("ton:{}", o.ton).as_str()].as_i64().unwrap_or(0) as i32 + tw[format!("strategie:{}", o.strategie).as_str()].as_i64().unwrap_or(0) as i32;
    if tp == "launisch" {
        let z = zufall(&[samen, crate::id("laune")]);
        stufe += if z > r("typ.launisch_besser_ab") { 1 } else if z < r("typ.launisch_schlechter_unter") { -1 } else { 0 };
    }
    [crate::id("schlecht"), crate::id("neutral"), crate::id("gut")][stufe.clamp(0, 2) as usize]
}
pub fn reaktion(tid: &str, o: &Option_, g: &str, k: &Map<String, Value>, tp: &str, samen: &str, var: &BTreeMap<String, String>) -> String {
    let alle = &themen()[tid]["reaktion"];
    let passend = Value::Array(alle.as_array().into_iter().flatten().filter(|x| x["gruppe"] == g && x["fuer"].as_array().map_or(true, |f| f.is_empty() || f.iter().any(|s| s.as_str() == Some(&o.strategie)))).cloned().collect());
    let l = nach_typ(&passend, tp, k);
    let Some(x) = waehle(&l, &format!("{samen}|r"), &[], |x| x["id"].as_str().unwrap_or_default().to_string()) else { return String::new() };
    text(&format!("pool.{tid}.r.{}", x["id"].as_str().unwrap_or_default()), tp, samen, var)
}
/// The outcome: its kind (from the answer, else from the group) and its closing text with what was decided.
pub fn ausgang(tid: &str, o: &Option_, ausgang_art: Option<&str>, g: &str, tp: &str, samen: &str, var: &BTreeMap<String, String>) -> (String, String) {
    let art = ausgang_art.unwrap_or(match g { "gut" => "geloest", "neutral" => "offen", _ => crate::id("eskalation") }).to_string();
    let alle: Vec<&Value> = themen()[tid]["ausgang"].as_array().into_iter().flatten().collect();
    let ok: Vec<&Value> = alle.iter().copied().filter(|a| a["art"].as_str() == Some(&art)).collect();
    let l = if ok.is_empty() { alle } else { ok };
    let Some(a) = waehle(&l, &format!("{samen}|x"), &[], |x| x["id"].as_str().unwrap_or_default().to_string()) else { return (art, String::new()) };
    let mut v = var.clone();
    v.insert(crate::id("entscheidung").into(), entscheidung(o, var));
    (art, text(&format!("pool.{tid}.x.{}", a["id"].as_str().unwrap_or_default()), tp, samen, &v))
}
fn entscheidung(o: &Option_, var: &BTreeMap<String, String>) -> String {
    let frist = o.wirkungen.as_array().into_iter().flatten().find(|w| w["ziel"] == "zusage").and_then(|w| w["frist"].as_u64());
    let key = if o.strategie == "zusage" && frist.is_none() { "pool.entscheidung.zusage_wort".to_string() } else { format!("pool.entscheidung.{}", o.strategie) };
    let mut s = varianten(&key).first().copied().unwrap_or("").to_string();
    for (k, x) in var { s = s.replace(&format!("{{{k}}}"), x); }
    s.replace("{frist}", &frist.map(|f| f.to_string()).unwrap_or_default())
}
/// The person behind a sender without a player (Teil 2, faces and voices): "Präsidium" → its president, "Presse" → a
/// reporter … (posteingang.toml [von] and [namen], invented names of config/story/absender.json, picked by the club so
/// a career keeps the same people). (name, role word) or None for senders that are a person already.
pub fn absender_person(club_id: u32, from: &str) -> Option<(String, String)> {
    static A: OnceLock<Value> = OnceLock::new();
    let a = A.get_or_init(|| crate::inhalt::lesen(&crate::inhalt::ordner().join("pesm/core/config/story/absender.json")).unwrap_or(Value::Null));
    let rolle = crate::regeln::wert_oder("posteingang", &format!("von.{from}"))?.as_str()?;
    let n = crate::regeln::wert_oder("posteingang", &format!("namen.{rolle}"))?;
    let liste = a[n["liste"].as_str()?].as_array()?;
    if liste.is_empty() { return None; }
    let name = liste[(club_id as usize + n["versatz"].as_u64().unwrap_or(0) as usize) % liste.len()].as_str()?.to_string();
    let sp = if crate::inhalt::sprache() == crate::inhalt::Sprache::De { crate::id("de") } else { crate::id("en") };
    let wort = crate::regeln::wert_oder("posteingang", &format!("rolle.{sp}.{rolle}")).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    Some((name, wort))
}
/// Like `absender_person`, but the club's real president, sporting director or finance director where the list
/// (vereinsfuehrung.toml) knows one; the sporting director is the one in office in this career.
pub fn absender_echt(c: &Career, from: &str) -> Option<(String, String)> {
    let (name, wort) = absender_person(c.club().id, from)?;
    let rolle = crate::regeln::wert_oder("posteingang", &format!("von.{from}")).and_then(|v| v.as_str().map(|s| s.to_string())).unwrap_or_default();
    if let Some(d) = c.sportdirektor(c.own).filter(|_| rolle == "sportdirektor") { return Some((d.name.clone(), wort)); }
    Some((crate::vereinsfuehrung::person(&c.club().name, crate::vereinsfuehrung::amt(&rolle)).unwrap_or(name), wort))
}
pub fn titel(tid: &str) -> String { varianten(&format!("pool.{tid}.titel")).first().map(|s| s.to_string()).unwrap_or_else(|| tid.replace('_', " ")) }

/// What the last own matches say about one player (Fabian 26.11.: talks about real results and minutes), read from the
/// stored match reports: starts, appearances off the bench and their goals, goals, grades, the last match.
#[derive(Default, Debug)]
pub struct Spieldaten {
    pub starts: u32, pub joker: u32, pub joker_tore: u32, pub tore: u32, pub note: f32, pub zuletzt_bank: bool, pub torlos: u32,
    pub rot_zuletzt: bool, pub patzer: bool, pub tw_reserve: bool, pub serie_s: u32, pub serie_n: u32, pub letzter_gegner: Option<usize>,
    // the team's last matches (Fabian 26.11.: people from outside react to them)
    pub spaete_gt: u32, pub blamage: bool, pub derby_s: bool, pub derby_n: bool, pub auswaerts_n: bool, pub comeback: bool, pub sieg_zuletzt: bool,
    pub gegner_spieler: Option<usize>,
}
impl Career {
    /// He started our last competitive match, at most a week ago, and was poor. A friendly or an older grade is no reason
    /// for a talk (Kai 27.12.: criticism eleven days after a friendly, with a league match in between).
    pub fn zuletzt_schwach(&self, p: usize) -> bool {
        self.spiele.iter().rev().find(|x| !x.freundschaft).is_some_and(|x| self.abs() <= x.abs + 7) && self.spieldaten(p).patzer
    }
    pub fn spieldaten(&self, p: usize) -> Spieldaten {
        let own = self.own;
        // this season's competitive matches only: a friendly or last season proves nothing
        let test: Vec<u32> = self.spiele.iter().filter(|x| x.freundschaft).map(|x| x.abs).collect();
        let mut eigene: Vec<&crate::world::Spielbericht> = self.world.berichte.iter().filter(|b| (b.h == own || b.a == own) && b.season == self.world.season && !test.contains(&abs_day(b.season, b.day))).collect();
        eigene.sort_by_key(|b| (b.season, b.day));
        let mut d = Spieldaten::default();
        let (mut nsum, mut nn) = (0.0, 0);
        let eingewechselt = |b: &crate::world::Spielbericht| b.ev.iter().any(|e| e.kind == 5 && e.pid2 == Some(p));
        let gespielt = |b: &crate::world::Spielbericht| b.noten.iter().any(|x| x.0 == p) || eingewechselt(b);
        for b in eigene.iter().rev().take(5) {
            let tore = b.ev.iter().filter(|e| e.kind == 0 && e.pid == p).count() as u32;
            if eingewechselt(b) { d.joker += 1; d.joker_tore += tore; } else if gespielt(b) { d.starts += 1; }
            d.tore += tore;
            if let Some(n) = b.noten.iter().find(|x| x.0 == p) { nsum += n.1; nn += 1; }
        }
        if nn > 0 { d.note = nsum / nn as f32; }
        // late goals against in the last five: the legs go
        for b in eigene.iter().rev().take(5) {
            let wir = if b.h == own { 0 } else { 1 };
            d.spaete_gt += b.ev.iter().filter(|e| e.min >= 75 && e.kind <= 1 && e.side != wir).count() as u32;
        }
        if let Some(b) = eigene.last() {
            let wir = if b.h == own { 0u8 } else { 1 };
            let (gf, ga) = if wir == 0 { (b.hg, b.ag) } else { (b.ag, b.hg) };
            let geg = if wir == 0 { b.a } else { b.h };
            d.sieg_zuletzt = gf > ga;
            d.blamage = gf < ga && crate::mensch::kaderstaerke(&self.world, geg) + 3.0 < crate::mensch::kaderstaerke(&self.world, own);
            let derby = self.spiele.iter().rev().find(|z| !z.freundschaft).is_some_and(|z| z.derby && z.gegner == geg);
            d.derby_s = derby && gf > ga;
            d.derby_n = derby && gf < ga;
            d.auswaerts_n = wir == 1 && gf < ga;
            // behind at some point and still won
            let mut stand = 0i32;
            let mut hinten = false;
            for e in &b.ev { let fuer = match e.kind { 0 => e.side == wir, 1 => e.side != wir, _ => continue }; stand += if fuer { 1 } else { -1 }; hinten |= stand < 0; }
            d.comeback = hinten && gf > ga;
            d.gegner_spieler = b.noten.iter().filter(|x| self.world.players.get(x.0).is_some_and(|pl| pl.team == geg as i32)).max_by(|x, y| x.1.partial_cmp(&y.1).unwrap_or(std::cmp::Ordering::Equal)).filter(|x| x.1 >= 7.75).map(|x| x.0);
            d.zuletzt_bank = !gespielt(b) || eingewechselt(b);
            d.rot_zuletzt = b.ev.iter().any(|e| e.kind == 3 && e.pid == p);
            d.patzer = !eingewechselt(b) && b.noten.iter().any(|x| x.0 == p && x.1 < 5.75);
            d.letzter_gegner = Some(if b.h == own { b.a } else { b.h });
        }
        // starts in a row without a goal
        for b in eigene.iter().rev() { if !gespielt(b) || eingewechselt(b) { continue; } if b.ev.iter().any(|e| e.kind == 0 && e.pid == p) { break; } d.torlos += 1; }
        // a goalkeeper on the bench who is about as good as the one who plays
        let pl = &self.world.players[p];
        if pl.pos == "GK" && d.starts == 0 && eigene.len() >= crate::regeln::f("gespraeche", "lage.bank_tw") as usize { // roh
            let stamm = self.squad().into_iter().filter(|&q| q != p && self.world.players[q].pos == "GK").map(|q| self.world.players[q].ovr).fold(0.0, f32::max); // roh
            d.tw_reserve = pl.ovr + 3.0 >= stamm;
        }
        // the team's run of wins or defeats, newest first
        d.serie_s = self.serie(|x| x == 'S') as u32;
        d.serie_n = self.serie(|x| x == 'N') as u32;
        d
    }
}

// ---------------------------------------------------------------- CalcioM: context, start, answer, daily beat
impl Career {
    /// Context for the conditions, variables for the texts and the personality type of an own player (only read).
    pub fn pool_kontext(&self, p: usize) -> (Map<String, Value>, BTreeMap<String, String>, &'static str) {
        let pl = &self.world.players[p];
        let ch: Vec<f32> = (0..10).map(|i| cw(pl, i) / 100.0).collect();
        let merkmale = crate::entwicklung::merkmale_schaetzen(pl);
        // play time only counts when he has a case (kabinenlage.rs); until then it reads as full
        let klage = self.spielzeit_grund(p);
        let einsatz = if klage { self.einsatz_anteil(p) } else { 1.0 };
        let rivale = self.platzrivale(p);
        let g = |k: &str| crate::regeln::f("gespraeche", &format!("motor.{k}"));
        let stimmung = (g("stimmung_start") + (pl.morale - 50.0) * g("moral_einfluss") + pl.ps.bez * g("beziehung_einfluss")).clamp(5.0, 95.0);
        let haken: Vec<String> = self.mensch.versprechen.iter().filter(|v| v.pid == p).rev().take(6)
            .map(|v| format!("zusage_{}", [crate::id("offen"), crate::id("gehalten"), crate::id("gebrochen")][v.stand.min(2) as usize])).collect();
        use crate::mensch::{EGO, EHRGEIZ, FUEHRUNG, LOYAL, TEMPERAMENT};
        let sd = self.spieldaten(p);
        // themes about the whole team are asked for one player only, the first of the squad (else every player rolls)
        let anker = self.squad().first() == Some(&p);
        let heute = self.world.day;
        let kommend: Vec<(Wo, crate::world::Fixture)> = self.own_fixtures().into_iter().filter(|x| x.1.day >= heute && x.1.hg < 0).collect();
        let pokal_naechst = kommend.first().is_some_and(|x| matches!(x.0, Wo::Pokal(ci) if self.world.cups[ci].kind == 0));
        let dichte = kommend.iter().filter(|x| x.1.day < heute + 8).count() as u32;
        let naechster = kommend.first().map(|x| if x.1.h == self.own { x.1.a } else { x.1.h });
        // the scout's tip: the next opponent's best player whose contract runs out this season
        let tipp = naechster.and_then(|g| self.world.clubs[g].squad.iter().copied().filter(|&q| self.world.players[q].contract_end <= self.world.season && self.world.players[q].ovr >= crate::mensch::kaderstaerke(&self.world, self.own) - 2.0).max_by(|a, b| self.world.players[*a].ovr.partial_cmp(&self.world.players[*b].ovr).unwrap_or(std::cmp::Ordering::Equal)));
        // the youth coach's pick: the academy's best prospect old enough for the first-team training
        let talent = self.world.players.iter().enumerate().filter(|(_, q)| q.team == self.own as i32 && q.youth > 0 && q.age >= 17 && q.pot >= 78.0).max_by(|a, b| a.1.pot.partial_cmp(&b.1.pot).unwrap_or(std::cmp::Ordering::Equal)).map(|x| x.0);
        let k = serde_json::json!({
            "moral": pl.morale, "form": (crate::mensch::pfeil(pl.form) as f32 - 2.0) * 3.0, "rest": self.monate_rest(p), "alter": pl.age, "einsatz": einsatz,
            "wechsel": pl.ps.wb, "vorstand": self.mensch.vorstand, "fans": self.fans, "medien": self.media,
            "fuehrung": ch[FUEHRUNG], "ehrgeiz": ch[EHRGEIZ], "ego": ch[EGO], "loyalitaet": ch[LOYAL], "temperament": ch[TEMPERAMENT],
            "budget": self.world.clubs[self.own].balance, "potenzial_luecke": pl.pot - pl.ovr, "belastet": pl.ps.einsatz.iter().rev().take(5).filter(|x| **x > 0.9).count(),
            "stimmung": stimmung, "beziehung": pl.ps.bez, "rolle": [crate::mensch::ROLLEN[pl.ps.rolle.min(6) as usize]], "position": [pl.pos.clone()],
            "merkmal": merkmale.clone(), "haken": haken, "kanal": [crate::id("mail"), crate::id("chat"), crate::id("persoenlich")],
        });
        // the match data (Fabian 26.11.), as a second object: one json! of everything is too deep for the macro
        let spiel = serde_json::json!({
            "startelf": sd.starts, "joker": sd.joker, "joker_tore": sd.joker_tore, "tore_zuletzt": sd.tore, "note_zuletzt": sd.note, "zuletzt_bank": sd.zuletzt_bank as u8,
            "torlos": sd.torlos, "rot_zuletzt": sd.rot_zuletzt as u8, "patzer": sd.patzer as u8, "tw_reserve": sd.tw_reserve as u8,
            "serie_s": sd.serie_s, "serie_n": sd.serie_n, "fitness": pl.fit, "jung": (pl.age <= 21) as u8,
            "anker": anker as u8, "spaete_gt": sd.spaete_gt, "blamage": sd.blamage as u8, "derby_s": sd.derby_s as u8, "derby_n": sd.derby_n as u8,
            "auswaerts_n": sd.auswaerts_n as u8, "comeback": sd.comeback as u8, "sieg_zuletzt": sd.sieg_zuletzt as u8, "gegner_star": sd.gegner_spieler.is_some() as u8,
            "rivale": rivale.is_some() as u8, "neu": (pl.joined > 0 && self.abs() < pl.joined + 120) as u8, "pokal_naechst": pokal_naechst as u8, "dichte": dichte, "tipp": tipp.is_some() as u8, "talent_da": talent.is_some() as u8,
        });
        let mut k = k;
        if let (Some(o), Some(z)) = (k.as_object_mut(), spiel.as_object()) { o.extend(z.clone()); }
        let typ = typ(&merkmale, &ch);
        // the teammate a complaint is about: the rival for his place (Fabian 01.12.)
        let gegner = rivale.as_ref().map(|r| r.q);
        let var = BTreeMap::from([
            (crate::id("name").to_string(), pl.name.clone()), (crate::id("position").into(), crate::world::pos_de(&pl.pos).to_string()), (crate::id("verein").into(), self.club().name.clone()),
            (crate::id("monate").into(), format!("{:.0}", self.monate_rest(p))), (crate::id("spiele").into(), if self.bank_serie(p) > 1 { self.bank_serie(p).to_string() } else { t("ui.pool.mehreren").to_string() }),
            (crate::id("gegner").into(), gegner.map(|g| self.world.players[g].name.clone()).unwrap_or_else(|| t("ui.pool.mitspieler").to_string())),
            (crate::id("gegner_spiele").into(), gegner.map(|g| self.bank_serie(g).max(2).to_string()).unwrap_or_else(|| t("ui.pool.mehreren").to_string())),
            (crate::id("joker_tore").into(), sd.joker_tore.to_string()), (crate::id("tore_zuletzt").into(), sd.tore.to_string()), (crate::id("startelf").into(), sd.starts.to_string()),
            (crate::id("note_zuletzt").into(), format!("{:.1}", sd.note)), (crate::id("torlos").into(), sd.torlos.to_string()),
            (crate::id("serie_s").into(), sd.serie_s.to_string()), (crate::id("serie_n").into(), sd.serie_n.to_string()),
            (crate::id("letzter_gegner").into(), sd.letzter_gegner.map(|g| self.world.clubs[g].name.clone()).unwrap_or_default()),
            (crate::id("gegner_trainer").into(), sd.letzter_gegner.map(|g| crate::preise::trainer_name(self, g)).unwrap_or_default()),
            (crate::id("gegner_spieler").into(), sd.gegner_spieler.map(|q| self.world.players[q].name.clone()).unwrap_or_default()),
            (crate::id("naechster_gegner").into(), naechster.map(|g| self.world.clubs[g].name.clone()).unwrap_or_default()),
            (crate::id("tipp_spieler").into(), tipp.map(|q| self.world.players[q].name.clone()).unwrap_or_default()),
            (crate::id("talent").into(), talent.map(|q| self.world.players[q].name.clone()).unwrap_or_default()),
            (crate::id("dichte").into(), dichte.to_string()), (crate::id("spaete_gt").into(), sd.spaete_gt.to_string()),
        ]);
        (k.as_object().cloned().unwrap_or_default(), var, typ)
    }
    /// Talks about playing time and the place in the side do not start while he is injured (drosselung.toml [verletzt]).
    fn verletzt_schweigt(&self, p: usize, tid: &str) -> bool { self.world.players[p].inj > 0 && arr("drosselung", "verletzt.themen").iter().any(|x| x.as_str() == Some(tid)) }
    /// Starts a pool conversation with an own player in the inbox: opening and answers; false when nothing fits.
    pub fn pool_starten(&mut self, p: usize, tid: &str) -> bool {
        let Some(th) = themen().get(tid) else { return false };
        if self.verletzt_schweigt(p, tid) { return false; }
        let abs = self.abs();
        let (k, var, tp) = self.pool_kontext(p);
        let samen = format!("{abs}|{tid}|{}", self.world.players[p].id);
        // repeat protection (Teil 2): the openings this player last saw of this theme come again only after all others that fit
        let merk = format!("{tid}|{}", self.world.players[p].id);
        let gezeigt = self.pool_gezeigt.iter().find(|x| x.0 == merk).map(|x| x.1.clone()).unwrap_or_default();
        let (eid, text) = eroeffnung(tid, &k, tp, &samen, &var, &gezeigt);
        let ops = optionen(tid, &k, tp, &samen, &var);
        if text.is_empty() || ops.is_empty() { return false; }
        let n_e = th["eroeffnung"].as_array().map_or(1, |a| a.len()).min(r("wiederholung.merken") as usize);
        match self.pool_gezeigt.iter_mut().find(|x| x.0 == merk) {
            Some(x) => { x.1.retain(|i| *i != eid); x.1.push(eid); while x.1.len() >= n_e { x.1.remove(0); } }
            None => self.pool_gezeigt.push((merk, vec![eid])),
        }
        let sperre = th["sperre_tage"].as_u64().unwrap_or(21) as u32;
        let pl = &mut self.world.players[p];
        pl.ps.sperre.retain(|s| abs < s.1);
        pl.ps.sperre.push((format!("pool:{tid}"), abs + sperre));
        let n = pl.name.clone();
        let absender = th["absender"].as_str().unwrap_or(crate::id("spieler"));
        // who speaks is always named with his role (Fabian 24.11.: player or assistant was not clear); the captain
        // speaks about the player, so he is not the player himself
        let kap = self.kapitaen().filter(|&k| k != p).map(|k| self.world.players[k].name.clone());
        let from = if absender == "spieler" { n.clone() } else if let (true, Some(k)) = (absender == "kapitaen", kap) { crate::tf!("ui.pool.von_kapitaen", k) } else if absender == "co_trainer" || absender == "kapitaen" { crate::tf!("ui.pool.von_co", self.co_name.clone()) } else { { let sp = if crate::inhalt::sprache() == crate::inhalt::Sprache::De { crate::id("de") } else { crate::id("en") }; crate::regeln::wert_oder("posteingang", &format!("rolle.{sp}.{absender}")).and_then(|v| v.as_str()).unwrap_or(absender).to_string() } };
        let cat = crate::regeln::wert("posteingang", &format!("ordner.{}", th["kategorie"].as_str().unwrap_or(crate::id("spieler")))).as_u64().unwrap_or(1) as u8;
        let opts = ops.iter().map(|o| (o.id.clone(), o.text.clone())).collect();
        // a row names its ground with the real numbers
        let grund = match self.platzrivale(p) { Some(r) if matches!(tid, "kabinenstreit" | "rivalen_gleiche_position") => format!("\n\n{}", self.rivale_text(p, &r)), _ => String::new() }; // roh
        // a theme about the whole team carries no player's name in its title
        let kopf = if th["team"].as_bool() == Some(true) { titel(tid) } else { format!("{n} · {}", titel(tid)) };
        self.msg(cat, &from, &kopf, &format!("{text}{grund}"), Action::Wahl { art: format!("pool:{tid}:{samen}"), bezug: vec![p], optionen: opts });
        true
    }
    /// The answer to a pool conversation: reaction and outcome as text; the effects go through CalcioM's ways. After
    /// three answers of one player in seven days the mood effects stop (the original's limit), the rest still counts.
    pub fn pool_antwort(&mut self, rest: &str, p: usize, key: &str) -> String {
        let Some((tid, samen)) = rest.split_once(':') else { return String::new() };
        let Some(a) = themen().get(tid).and_then(|th| th["antwort"].as_array()).and_then(|l| l.iter().find(|a| a["id"].as_str() == Some(key))) else { return String::new() };
        let (k, var, tp) = self.pool_kontext(p);
        let o = Option_ { id: key.into(), strategie: a["strategie"].as_str().unwrap_or_default().into(), ton: a["ton"].as_str().unwrap_or_default().into(), klasse: klasse(&a["wirkungen"]), text: String::new(), wirkungen: a["wirkungen"].clone() };
        let samen = format!("{samen}|{key}");
        let g = gruppe(&o, tp, &samen);
        let reakt = reaktion(tid, &o, g, &k, tp, &samen, &var);
        let (art, schluss) = ausgang(tid, &o, a["ausgang"].as_str(), g, tp, &samen, &var);
        self.kette_weiter(tid, p, &art);
        let abs = self.abs();
        let id = self.world.players[p].id;
        self.pool_antworten.retain(|x| abs < x.1 + r("vorgang.stimmung_tage") as u32);
        // a theme about the whole team is no talk with him: `p` is only the first player of the squad
        let team = themen()[tid]["team"].as_bool() == Some(true);
        let zu_viel = !team && self.pool_antworten.iter().filter(|x| x.0 == id).count() >= r("vorgang.stimmung_max_je_woche") as usize;
        if !team { self.pool_antworten.push((id, abs)); }
        let grund = crate::tf!("ui.pool.grund", titel(tid));
        let vorher = (self.vertrauen(p), self.world.players[p].ps.bez, self.mensch.teamgeist);
        let tage = crate::regeln::f("gespraeche", "motor.folge_tage") as u32;
        let mf = r("vorgang.moral_faktor");
        let (mut d, mut zusage) = (0.0, None);
        for w in o.wirkungen.as_array().cloned().unwrap_or_default() {
            let x = w["delta"].as_f64().unwrap_or(0.0) as f32;
            // after three answers in a week the mood effects stop (backend/vorgang.py STIMMUNG)
            let ziel = w["ziel"].as_str().unwrap_or_default();
            let ziel = if zu_viel && matches!(ziel, "moral" | "wechselwunsch") { "" } else { ziel };
            match ziel {
                // a theme about the whole team moves the whole squad's mood, at half strength
                "moral" if themen().get(tid).is_some_and(|th| th["team"].as_bool() == Some(true)) => { for q in self.squad() { self.moral_wirkung(q, x * mf * 0.5, tage, &grund); } } // roh
                "moral" => { self.moral_wirkung(p, x * mf, tage, &grund); d += x * mf; }
                // the wish to leave follows the morale (entwicklung.toml [wechsel] moral_hebel 1.6)
                "wechselwunsch" => { let m = -x / 1.6 * mf; self.moral_wirkung(p, m, tage, &grund); d += m; }
                "beziehung" => self.beziehung(p, x, &grund),
                "zusage" => if let Some(art) = w["art"].as_str() { self.versprechen_geben(p, art); zusage = Some(art.to_string()); },
                "kosten" => self.book(t("ui.pool.buchung"), -w["betrag"].as_f64().unwrap_or(0.0)),
                "fanstimmung" => self.klima(x, 0.0, 0.0, &grund),
                "medienbild" => self.klima(0.0, x, 0.0, &grund),
                "vorstandsvertrauen" => self.klima(0.0, 0.0, x, &grund),
                _ => {}
            }
        }
        self.wellen(p, d, zusage.as_deref(), &grund, vorher);
        // the talk also shows on the pitch (Fabian 24.11.): a solved worry lifts his form, an escalation weighs on it
        let fo = match art.as_str() { _ if team => 0.0, "geloest" => crate::regeln::f_oder("gespraeche", "antwort.form_geloest", 0.4), "eskalation" => crate::regeln::f_oder("gespraeche", "antwort.form_eskalation", -0.5), _ => 0.0 }; // roh
        if fo != 0.0 { let pl = &mut self.world.players[p]; pl.form = (pl.form + fo).clamp(-3.0, 3.0); }
        let wirkung = if d != 0.0 || fo != 0.0 { crate::tf!("ui.pool.wirkung", format!("{d:+.0}"), format!("{fo:+.1}")) } else { String::new() };
        [reakt, schluss, wirkung].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
    }
    /// Stories in several steps (posteingang.toml [[kette]]): a conversation, then after some days a follow-up talk or a
    /// scene (a story rule). After the answer to the start theme or a step's theme, the next step whose `nur_nach` fits the
    /// outcome is scheduled; a scene ends the chain (it has its own follow-ups).
    pub fn kette_weiter(&mut self, tid: &str, p: usize, ausgang_art: &str) {
        let pid = self.world.players[p].id;
        let abs = self.abs();
        for k in arr("posteingang", "kette") {
            let kid = k["id"].as_str().unwrap_or_default().to_string();
            let schritte = k["schritte"].as_array().cloned().unwrap_or_default();
            let ab = if k["start"].as_str() == Some(tid) { 0 }
                else if let Some(i) = self.pool_ketten.iter().position(|x| x.0 == kid && x.1 == pid) {
                    let n = self.pool_ketten[i].2;
                    if schritte.get(n).and_then(|s| s["thema"].as_str()) != Some(tid) { continue; }
                    self.pool_ketten.remove(i);
                    n + 1
                } else { continue };
            let Some((j, s)) = schritte.iter().enumerate().skip(ab).find(|(_, s)| s["nur_nach"].as_array().map_or(true, |l| l.is_empty() || l.iter().any(|x| x.as_str() == Some(ausgang_art)))) else { continue };
            let faellig = abs + s["nach_tagen"].as_u64().unwrap_or(14) as u32;
            if let Some(th) = s["thema"].as_str() { self.pool_folgen.push((th.to_string(), pid, faellig)); self.pool_ketten.push((kid, pid, j)); }
            else if let Some(st) = s["story"].as_str() { self.mensch.story_folgen.push((st.to_string(), Some(p), faellig)); }
        }
    }
    /// Daily beat (backend/vorgang.py pool_auto, without the central throttle and the day phases): pool themes start by
    /// themselves for own players whose triggers hold, by frequency roll and lock time; at most `neu_je_tag` a day, one
    /// open conversation per player, and nothing new while `offen_hoechstens` are waiting. Urgent ones first.
    pub fn pool_tag(&mut self) {
        if !self.feature("gespraeche") { return; } // roh
        let abs = self.abs();
        if abs < self.ruhe_bis { return; }
        // due steps of a chain come first and are never throttled: the story was already begun
        let faellig: Vec<(String, u32)> = self.pool_folgen.iter().filter(|x| abs >= x.2).map(|x| (x.0.clone(), x.1)).collect();
        self.pool_folgen.retain(|x| abs < x.2);
        for (tid, pid) in faellig { if let Some(p) = self.squad().into_iter().find(|&q| self.world.players[q].id == pid) { self.pool_starten(p, &tid); } }
        let offen: Vec<usize> = self.inbox.iter().filter(|m| !m.done).filter_map(|m| match &m.action { Action::Wahl { art, bezug, .. } if art.starts_with("pool:") => bezug.first().copied(), _ => None }).collect();
        let platz = (r("vorgang.neu_je_tag") as usize).min((r("vorgang.offen_hoechstens") as usize).saturating_sub(offen.len()));
        if platz == 0 { return; }
        let nicht: Vec<String> = arr("posteingang", "vorgang.gremien").iter().chain(arr("posteingang", "vorgang.nicht_von_selbst")).chain(arr("posteingang", "vorgang.ohne_grund")).filter_map(|x| x.as_str().map(String::from)).collect();
        // the first matches have to be played before anybody has something to say about them; strikes and contracts can wait for nothing
        // (friendlies count here: people talk during the preparation too)
        let frueh = self.results.len() < crate::regeln::f("gespraeche", "lage.messbar_ab") as usize;
        let mut kand: Vec<(i64, f32, String, usize)> = vec![];
        for p in self.squad() {
            if offen.contains(&p) { continue; }
            let (k, _, _) = self.pool_kontext(p);
            let pid = self.world.players[p].id.to_string();
            // how often a player comes forward depends on him (Fabian 26.11.: talks came the same for everyone): ego,
            // temper and ambition push, a low mood pushes, a calm content player rarely knocks
            let f = |x: &str| k.get(x).and_then(|v| v.as_f64()).unwrap_or(0.5) as f32;
            let neigung = (0.4 + (f("ego") + f("temperament") + f("ehrgeiz")) / 3.0 * 0.8 + (55.0 - f("moral")).clamp(-30.0, 40.0) / 100.0).clamp(0.3, 1.6);
            let mut beste: Option<(i64, f32, String)> = None;
            for th in kandidaten(&k) {
                let tid = th["id"].as_str().unwrap_or_default();
                if self.verletzt_schweigt(p, tid) { continue; }
                if frueh && !matches!(th["kategorie"].as_str(), Some("drama" | "vertrag")) { continue; } // roh
                if nicht.iter().any(|n| th["kategorie"].as_str() == Some(n) || n == tid) { continue; }
                if self.world.players[p].ps.sperre.iter().any(|s| s.0 == format!("pool:{tid}") && abs < s.1) { continue; }
                // a row in the dressing room or a late arrival is an event, not a state: the same theme comes back in the
                // whole squad only after its lock time
                // less drama, longer quiet (drama.rs): the lock time grows as the factor shrinks
                let sperre = th["sperre_tage"].as_u64().unwrap_or(21) as f32 / self.drama_thema(tid).min(1.0);
                if self.pool_zuletzt.iter().any(|z| z.0 == tid && abs < z.1 + sperre as u32) { continue; }
                let wurf = zufall(&[&abs.to_string(), tid, &pid, &self.salz]);
                if wurf >= th["haeufigkeit"].as_f64().unwrap_or(1.0) as f32 * neigung * self.drama_thema(tid) { continue; }
                // one candidate per player: the most urgent theme that holds, among equals the luckiest roll (before, the
                // alphabetically first theme always won)
                let d = th["dringlichkeit"].as_i64().unwrap_or(1);
                if beste.as_ref().map_or(true, |b| (d, -wurf) > (b.0, -b.1)) { beste = Some((d, wurf, tid.to_string())); }
            }
            if let Some((d, w, tid)) = beste { kand.push((d, w, tid, p)); }
        }
        kand.sort_by(|a, b| (-a.0, a.1).partial_cmp(&(-b.0, b.1)).unwrap());
        let mut themen_heute: Vec<String> = vec![];
        let mut neu = 0;
        // central throttle (core/gespraeche/drosselung.py, drosselung.toml): important themes always; the others share the
        // day and week quota with the players' other concerns (Career::anliegen), at most one of the "noise" level a week
        let stufe = |tid: &str, s: &str| arr("drosselung", &format!("stufe.{s}")).iter().any(|x| x.as_str() == Some(tid));
        kand.sort_by_key(|x| !stufe(&x.2, crate::id("wichtig")));
        self.mensch.anliegen.retain(|&d| abs < d + 7);
        for (_, _, tid, p) in kand {
            if neu >= platz { break; }
            if themen_heute.contains(&tid) { continue; }
            // below "Absolutes Drama" the important dressing-room themes share the quota too; transfer and contract themes never
            let wichtig = stufe(&tid, crate::id("wichtig")) && (self.drama >= 2 || self.drama_thema(&tid) >= 1.0);
            if !wichtig {
                let tag = self.mensch.anliegen.iter().filter(|&&d| d == abs).count();
                let rauschen = stufe(&tid, crate::id("rauschen")) && self.pool_rauschen.iter().any(|&d| abs < d + 7);
                if tag >= r_d("deckel.tag") || self.mensch.anliegen.len() >= self.drama_woche() || rauschen { continue; }
            }
            if self.pool_starten(p, &tid) {
                neu += 1;
                self.pool_zuletzt.retain(|z| z.0 != tid);
                self.pool_zuletzt.push((tid.clone(), abs));
                themen_heute.push(tid.clone());
                if !wichtig { self.mensch.anliegen.push(abs); }
                if stufe(&tid, crate::id("rauschen")) { self.pool_rauschen.retain(|&d| abs < d + 7); self.pool_rauschen.push(abs); }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /// Kai 27.12.: criticism eleven days after a friendly. Only a poor start in our last competitive match counts, for a week.
    #[test]
    fn zuletzt_schwach_nur_im_letzten_pflichtspiel() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        let (p, q) = (c.squad()[0], c.squad()[1]);
        c.world.day = 40;
        let (heute, own) = (c.abs(), c.own);
        let spiel = |c: &mut crate::game::Career, vor: u32, noten: Vec<(usize, f32)>, freundschaft: bool| {
            c.spiele.push(crate::spielgefuehl::SpielZeile { abs: heute - vor, freundschaft, ..Default::default() });
            c.world.berichte.push(crate::world::Spielbericht { season: c.world.season, day: 40 - vor, h: own, a: 1, noten, ..Default::default() });
        };
        spiel(&mut c, 11, vec![(p, 5.0)], true);
        assert!(!c.zuletzt_schwach(p), "a friendly");
        spiel(&mut c, 9, vec![(p, 5.0)], false);
        assert!(!c.zuletzt_schwach(p), "too long ago");
        spiel(&mut c, 5, vec![(p, 5.0), (q, 7.0)], false);
        assert!(c.zuletzt_schwach(p) && !c.zuletzt_schwach(q));
        spiel(&mut c, 2, vec![(q, 7.0)], false);
        assert!(!c.zuletzt_schwach(p), "a match without him since");
    }
    /// Kai 27.12.: whoever talks about his future with 28 months left does not say that his contract is running out.
    #[test]
    fn vertrag_laeuft_aus_nur_wenn_er_auslaeuft() {
        for (rest, auslaufend) in [(2, false), (0, true)] {
            let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
            c.world.day = 271;
            let p = c.squad()[3];
            let pl = &mut c.world.players[p];
            (pl.age, pl.contract_end) = (16, rest);
            c.inbox.clear();
            c.anliegen(p, "zukunft", true);
            let crate::game::Action::Wahl { art, .. } = &c.inbox[0].action else { panic!("a talk") };
            assert_eq!(art.starts_with("pool:vertrag_laeuft_aus"), auslaufend, "{art}");
            assert!(auslaufend || art == "gespraech:zukunft" && !c.inbox[0].body.is_empty());
        }
    }
    /// An answer to a theme about the whole team leaves the form and the weekly limit of the squad's first player alone;
    /// a talk of his own still counts. The squad's morale moves.
    #[test]
    fn team_thema_trifft_nicht_den_ersten_spieler() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        let p = c.squad()[0];
        c.world.players[p].form = 0.0;
        // his own talks of the week are used up: the squad's morale moves all the same
        let (id, abs) = (c.world.players[p].id, c.abs());
        for _ in 0..super::r("vorgang.stimmung_max_je_woche") as usize { c.pool_antworten.push((id, abs)); }
        let (mut moral, n) = (0, c.pool_antworten.len());
        for (tid, th) in super::themen().iter().filter(|t| t.1["team"].as_bool() == Some(true)) {
            for a in th["antwort"].as_array().unwrap() {
                c.pool_antwort(&format!("{tid}:t"), p, a["id"].as_str().unwrap());
                assert_eq!((c.world.players[p].form, c.pool_antworten.len()), (0.0, n), "{tid}");
            }
            moral += th["antwort"].as_array().unwrap().iter().flat_map(|a| a["wirkungen"].as_array().unwrap()).filter(|w| w["ziel"] == "moral").count();
        }
        assert!(moral > 0 && c.squad().iter().all(|&q| c.world.players[q].ps.gespr.len() >= moral), "the squad's morale moves");
        let (tid, th) = super::themen().iter().find(|t| t.1["team"].as_bool() != Some(true) && !t.1["antwort"][0]["id"].is_null()).unwrap();
        c.pool_antwort(&format!("{tid}:t"), p, th["antwort"][0]["id"].as_str().unwrap());
        assert_eq!(c.pool_antworten.len(), n + 1);
    }
    /// Fabian 24.11.: after the season's end nobody complains about playing time.
    #[test]
    fn keine_spielzeitklage_nach_saisonende() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = crate::world::LEAGUE_END + 10;
        let p = c.squad()[20];
        c.world.players[p].ps.einsatz = vec![0.0; 8];
        c.world.players[p].benched = 8;
        assert_eq!(c.pool_kontext(p).0["einsatz"].as_f64(), Some(1.0));
        let n = c.inbox.len();
        c.anliegen(p, "spielzeit", true);
        assert_eq!(c.inbox.len(), n, "no playing-time complaint in the break");
    }
    #[test]
    fn keine_spielzeitklage_vor_dem_ersten_spieltag() {
        let w = crate::world::testwelt(7);
        let c = crate::game::Career::new(w, 0, "Test");
        for p in c.squad() { assert_eq!(c.pool_kontext(p).0["einsatz"].as_f64(), Some(1.0), "before matches play time counts as full"); }
    }

    use super::*;
    #[test]
    fn themen_katalog_und_komposition() {
        assert!(themen().len() > 50, "{} Themen", themen().len());
        assert_eq!(klasse(&serde_json::json!([{"ziel": "moral", "delta": 6}, {"ziel": "beziehung", "delta": 3}])), "loesend");
        assert_eq!(klasse(&serde_json::json!([{"ziel": "moral", "delta": -6}, {"ziel": "beziehung", "delta": -4}])), "verschlimmernd");
        let k: Map<String, Value> = serde_json::json!({"rolle": ["rotationsspieler"], "einsatz": 0.1, "alter": 27, "budget": 1e6, "beziehung": 5, "stimmung": 50}).as_object().unwrap().clone();
        assert!(bedingung("rolle:rotationsspieler,perspektivspieler", &k) && bedingung("einsatz<0.25", &k) && !bedingung("alter<25", &k) && !bedingung("gibtsnicht>1", &k));
        assert_eq!(thema_fuer("spielzeit", &k, false).as_deref(), Some("reservist_unzufrieden"));
        let var = BTreeMap::from([("name".to_string(), "Paul Test".to_string())]);
        let (eid, e) = eroeffnung("reservist_unzufrieden", &k, "hitzig", "s1", &var, &[]);
        assert!(e.len() > 20 && !e.contains('{') && !e.contains("  "), "{e}");
        assert_eq!(e, eroeffnung("reservist_unzufrieden", &k, "hitzig", "s1", &var, &[]).1, "the same seed gives the same text");
        assert_ne!(eroeffnung("reservist_unzufrieden", &k, "hitzig", "s1", &var, &[eid.clone()]).0, eid, "an opening shown last is avoided");
        let ops = optionen("reservist_unzufrieden", &k, "hitzig", "s1", &var);
        assert!((4..=6).contains(&ops.len()), "{}", ops.len());
        for kl in ["loesend", "verschlimmernd", "neutral"] { assert!(ops.iter().any(|o| o.klasse == kl), "class {kl} offered"); }
        assert!(ops.iter().all(|o| !o.text.is_empty() && !o.text.contains('{')));
        // a hothead takes a hard word badly, a caring answer well
        let hart = ops.iter().find(|o| o.ton == "hart").cloned().unwrap_or(Option_ { id: "a4".into(), strategie: "ablehnen".into(), ton: "hart".into(), klasse: "verschlimmernd", text: String::new(), wirkungen: Value::Null });
        assert_eq!(gruppe(&hart, "hitzig", "s"), "schlecht");
        let (art, x) = ausgang("reservist_unzufrieden", &hart, None, "schlecht", "hitzig", "s", &var);
        assert_eq!(art, "eskalation");
        assert!(!x.is_empty() && !x.contains('{'), "{x}");
    }
    /// The pool's texts of one language (de: pesm/core/texts/pool_*.json, en: texts/en): key → variants.
    fn pool_texte(en: bool) -> BTreeMap<String, Vec<String>> {
        let mut d = crate::inhalt::ordner().join("pesm/core/texts");
        if en { d = d.join("en"); }
        let mut aus = BTreeMap::new();
        fn flach(v: &Value, pfad: &str, aus: &mut BTreeMap<String, Vec<String>>) {
            match v {
                Value::Object(o) => for (k, w) in o { flach(w, &if pfad.is_empty() { k.clone() } else { format!("{pfad}.{k}") }, aus) },
                Value::Array(a) => { aus.insert(pfad.to_string(), a.iter().filter_map(|x| x.as_str().map(String::from)).collect()); }
                Value::String(s) => { aus.insert(pfad.to_string(), vec![s.clone()]); }
                _ => {}
            }
        }
        let mut dateien: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.path()).filter(|p| p.file_name().map_or(false, |n| n.to_string_lossy().starts_with("pool_") && n.to_string_lossy().ends_with(".json"))).collect();
        dateien.sort();
        for f in dateien { flach(&crate::inhalt::lesen(&f).unwrap(), "", &mut aus); }
        aus
    }
    fn platzhalter(s: &str) -> Vec<String> {
        let mut out = vec![];
        let mut rest = s;
        while let Some(a) = rest.find('{') {
            let nach = &rest[a + 1..];
            match nach.find('}') { Some(e) if !nach[..e].is_empty() && nach[..e].chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.') => { out.push(nach[..e].to_string()); rest = &nach[e + 1..]; } _ => rest = nach }
        }
        out
    }
    /// Teil 1.3: the content pool's quality rules (pesm/core/inhalt/pruefung.py), every finding listed.
    fn themenpruefung() -> Vec<String> {
        let kat = katalog();
        let g = &kat["grenzen"];
        let liste = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect() };
        let variablen = liste(crate::regeln::wert("posteingang", "pruefung.variablen"));
        let berecht = liste(crate::regeln::wert("posteingang", "pruefung.berechtigungen"));
        let stil = liste(crate::regeln::wert("posteingang", "pruefung.stilplatz"));
        let texte = [pool_texte(false), pool_texte(true)];
        let mut f: Vec<String> = vec![];
        let bed = |b: &str| -> Option<String> {
            let i = b.find(|c: char| !(c.is_ascii_lowercase() || c == '_')).unwrap_or(b.len());
            let (feld, rest) = b.split_at(i);
            let Some((op, z)) = ["<=", ">=", "<", ">", ":"].iter().find_map(|o| rest.strip_prefix(o).map(|w| (*o, w))) else { return Some("unlesbar".into()) };
            if feld.is_empty() || z.is_empty() { return Some("unlesbar".into()); }
            if op == ":" { return (kat["felder"].get(feld).is_none() && !liste(&kat["listen"]).iter().any(|l| l == feld)).then(|| "Feld unbekannt".into()); }
            let Some(sp) = kat["felder"].get(feld) else { return Some("Feld unbekannt".into()) };
            let Ok(z) = z.parse::<f64>() else { return Some("Zahl unlesbar".into()) };
            let (lo, hi) = (sp[0].as_f64().unwrap(), sp[1].as_f64().unwrap());
            (!(lo <= z && z <= hi)).then(|| format!("Zahl {z} außerhalb {lo}…{hi}"))
        };
        let arten = [("eroeffnung", "e"), ("antwort", "a"), ("reaktion", "r"), ("ausgang", "x")];
        for (tid, th) in themen() {
            for feld in ["kategorie", "absender", "kanal", "dringlichkeit"] { if th.get(feld).is_none() { f.push(format!("{tid}: Feld {feld} fehlt")); } }
            if let Some(b) = th["berechtigung"].as_str() { if !berecht.iter().any(|x| x == b) { f.push(format!("{tid}: Berechtigung {b} unbekannt")); } }
            if !liste(&kat["kanaele"]).iter().any(|k| Some(k.as_str()) == th["kanal"].as_str()) { f.push(format!("{tid}: Kanal {} unbekannt", th["kanal"])); }
            for x in th["variablen"].as_object().into_iter().flatten().map(|x| x.0) { if !variablen.contains(x) { f.push(format!("{tid}: Variable {x} unbekannt")); } }
            let wenn = liste(&th["wenn"]);
            if wenn.is_empty() { f.push(format!("{tid}: kein Auslöser")); }
            for b in &wenn { if let Some(e) = bed(b) { f.push(format!("{tid}: Bedingung {b}: {e}")); } }
            let kategorie = th["kategorie"].as_str().unwrap_or_default();
            let gk = |k: &str| kat["grenzen_kategorie"][kategorie].get(k).unwrap_or(&g[k]).clone();
            for (art, sp) in [("eroeffnung", "eroeffnungen"), ("antwort", "antworten"), ("ausgang", "ausgaenge")] {
                let n = th[art].as_array().map_or(0, |a| a.len()) as u64;
                let s = gk(sp);
                if !(s[0].as_u64().unwrap() <= n && n <= s[1].as_u64().unwrap()) { f.push(format!("{tid}: {n} {art}-Einträge (erlaubt {}–{})", s[0], s[1])); }
            }
            for gr in liste(&kat["gruppen"]) {
                let n = th["reaktion"].as_array().into_iter().flatten().filter(|r| r["gruppe"].as_str() == Some(&gr)).count() as u64;
                let s = gk("reaktionen");
                if !(s[0].as_u64().unwrap() <= n && n <= s[1].as_u64().unwrap()) { f.push(format!("{tid}: {n} Reaktionen der Gruppe {gr}")); }
            }
            for (art, _) in arten {
                let ids: Vec<&str> = th[art].as_array().into_iter().flatten().filter_map(|x| x["id"].as_str()).collect();
                let mut u = ids.clone(); u.sort(); u.dedup();
                if u.len() != ids.len() { f.push(format!("{tid}: doppelte Kennung bei {art}")); }
                for x in th[art].as_array().into_iter().flatten() { for b in liste(&x["wenn"]) { if let Some(e) = bed(&b) { f.push(format!("{tid}.{art}.{}: Bedingung {b}: {e}", x["id"])); } } }
            }
            let erlaubt = kat["kategorie_ziele"].get(kategorie).map(|v| liste(v));
            for a in th["antwort"].as_array().into_iter().flatten() {
                let aid = a["id"].as_str().unwrap_or_default();
                if !liste(&kat["strategien"]).iter().any(|x| Some(x.as_str()) == a["strategie"].as_str()) { f.push(format!("{tid}.{aid}: Strategie unbekannt")); }
                if !liste(&kat["toene"]).iter().any(|x| Some(x.as_str()) == a["ton"].as_str()) { f.push(format!("{tid}.{aid}: Ton unbekannt")); }
                if let Some(x) = a["ausgang"].as_str() { if !liste(&kat["ausgang_arten"]).iter().any(|y| y == x) { f.push(format!("{tid}.{aid}: Ausgang {x} unbekannt")); } }
                for w in a["wirkungen"].as_array().into_iter().flatten() {
                    let z = w["ziel"].as_str().unwrap_or_default();
                    let Some(k) = kat["wirkung"].get(z) else { f.push(format!("{tid}.{aid}: Wirkung {z} nicht im Katalog")); continue };
                    if let Some(e) = &erlaubt { if !e.iter().any(|x| x == z) { f.push(format!("{tid}.{aid}: Wirkung {z} passt nicht zur Kategorie {kategorie}")); } }
                    let im = |v: f64, b: &Value| b[0].as_f64().unwrap() <= v && v <= b[1].as_f64().unwrap();
                    let ok = match z {
                        "zusage" => liste(&k["arten"]).iter().any(|x| Some(x.as_str()) == w["art"].as_str()) && im(w["frist"].as_f64().unwrap_or(0.0), &k["frist"]),
                        "kosten" => im(w["betrag"].as_f64().unwrap_or(0.0), &k["bereich"]),
                        "rolle" => liste(&k["rollen"]).iter().any(|x| Some(x.as_str()) == w["nach"].as_str()),
                        _ => w.get("delta").is_some() && im(w["delta"].as_f64().unwrap_or(0.0), &k["bereich"]),
                    };
                    if !ok { f.push(format!("{tid}.{aid}: Wirkung {z} ungültig oder außerhalb des Bereichs")); }
                }
            }
            let klassen: Vec<&str> = th["antwort"].as_array().into_iter().flatten().map(|a| klasse(&a["wirkungen"])).collect();
            for kl in ["loesend", "verschlimmernd", "neutral"] { if !klassen.contains(&kl) { f.push(format!("{tid}: keine {kl}e Antwort")); } }
            let mut st: Vec<&str> = th["antwort"].as_array().into_iter().flatten().filter_map(|a| a["strategie"].as_str()).collect(); st.sort(); st.dedup();
            if st.len() < 3 { f.push(format!("{tid}: weniger als drei Strategien")); }
            let mut to: Vec<&str> = th["antwort"].as_array().into_iter().flatten().filter_map(|a| a["ton"].as_str()).collect(); to.sort(); to.dedup();
            if to.len() < 2 { f.push(format!("{tid}: weniger als zwei Töne")); }
            for (si, sp) in ["de", "en"].iter().enumerate() {
                let tx = &texte[si];
                if tx.get(&format!("pool.{tid}.titel")).map_or(true, |v| v.is_empty()) { f.push(format!("{sp} pool.{tid}.titel: Titel fehlt")); }
                for (art, kurz) in arten {
                    for x in th[art].as_array().into_iter().flatten() {
                        let key = format!("pool.{tid}.{kurz}.{}", x["id"].as_str().unwrap_or_default());
                        let v = tx.get(&key).cloned().unwrap_or_default();
                        if v.is_empty() { f.push(format!("{sp} {key}: Text fehlt")); }
                        for s in &v {
                            let n = s.chars().count() as u64;
                            if s.trim().is_empty() { f.push(format!("{sp} {key}: leerer Text")); }
                            else if !(g["text_min"].as_u64().unwrap() <= n && n <= g["text_max"].as_u64().unwrap()) { f.push(format!("{sp} {key}: Länge {n}")); }
                            let ohne: String = { let mut o = String::new(); let mut tief = 0; for ch in s.chars() { if ch == '{' { tief += 1; } else if ch == '}' { tief -= 1; } else if tief == 0 { o.push(ch); } } o };
                            if ohne.chars().any(|c| c.is_ascii_digit()) { f.push(format!("{sp} {key}: feste Zahl im Text")); }
                            if s.contains('%') || stil.iter().any(|w| s.to_lowercase().contains(w.as_str())) { f.push(format!("{sp} {key}: Platzhaltertext oder %-Zeichen")); }
                            for p in platzhalter(s) {
                                if let Some(b) = p.strip_prefix("b.") { if tx.get(&format!("pool.b.{b}")).map_or(true, |v| v.is_empty()) { f.push(format!("{sp} {key}: Baustein {p} fehlt")); } }
                                else if !variablen.contains(&p) { f.push(format!("{sp} {key}: Variable {{{p}}} unbekannt")); }
                            }
                        }
                    }
                }
            }
            for (art, kurz) in arten {
                for x in th[art].as_array().into_iter().flatten() {
                    let key = format!("pool.{tid}.{kurz}.{}", x["id"].as_str().unwrap_or_default());
                    let (a, b) = (texte[0].get(&key).cloned().unwrap_or_default(), texte[1].get(&key).cloned().unwrap_or_default());
                    if a.len() != b.len() { f.push(format!("{key}: de hat {} Varianten, en {}", a.len(), b.len())); }
                    else if a.iter().zip(&b).any(|(x, y)| { let (mut p, mut q) = (platzhalter(x), platzhalter(y)); p.sort(); q.sort(); p != q }) { f.push(format!("{key}: Platzhalter in de und en verschieden")); }
                }
            }
            // every type and group has a reaction (its own, or a neutral one whose building blocks are coloured for the type)
            for tp in liste(&kat["typen"]) {
                for gr in liste(&kat["gruppen"]) {
                    let ok = th["reaktion"].as_array().into_iter().flatten().filter(|r| r["gruppe"].as_str() == Some(&gr)).any(|r| {
                        if liste(&r["typ"]).contains(&tp) { return true; }
                        if !liste(&r["typ"]).is_empty() { return false; }
                        let key = format!("pool.{tid}.r.{}", r["id"].as_str().unwrap_or_default());
                        tp == "neutral" || texte[0].get(&key).into_iter().flatten().flat_map(|s| platzhalter(s)).filter_map(|p| p.strip_prefix("b.").map(String::from))
                            .any(|slot| texte[0].get(&format!("pool.b.{slot}.{tp}")).map_or(false, |v| !v.is_empty()))
                    });
                    if !ok { f.push(format!("{tid}: keine Reaktion für Typ {tp} in der Gruppe {gr}")); }
                }
            }
        }
        for key in texte[0].keys().chain(texte[1].keys()) { if !texte[0].contains_key(key) || !texte[1].contains_key(key) { f.push(format!("{key}: nur in einer Sprache")); } }
        for (si, sp) in ["de", "en"].iter().enumerate() {
            let mut gesehen: BTreeMap<&str, &str> = BTreeMap::new();
            for (key, v) in &texte[si] {
                for s in v { if let Some(k) = gesehen.get(s.as_str()) { if *k != key { f.push(format!("{sp} Dublette: {key} und {k}")); } } else { gesehen.insert(s, key); } }
            }
        }
        f.sort(); f.dedup();
        f
    }
    #[test]
    fn themenpruefung_wie_im_original() {
        let (de, en) = (pool_texte(false), pool_texte(true));
        assert!(de.len() > 2000 && en.len() == de.len(), "{} / {} pool texts", de.len(), en.len());
        let f = themenpruefung();
        assert!(f.is_empty(), "{} Befunde, z. B.:\n{}", f.len(), f.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
    }

    /// Teil 2: in 60 days no opening comes twice to the same player while the theme has others; every message has a
    /// sender; a chain's next step is scheduled after the answer.
    /// Fabian 26.11.: two new saves of the same club must not get the same talks on the same days.
    fn gespraeche(salz: &str) -> Vec<String> {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.salz = salz.into();
        let mut v = vec![];
        for _ in 0..40 {
            c.pool_tag();
            for m in c.inbox.iter_mut().filter(|m| !m.done) { if let Action::Wahl { art, bezug, .. } = &m.action { if art.starts_with("pool:") { v.push(format!("{} {art} {:?}", c.world.day, bezug)); } } m.done = true; }
            c.world.day += 1;
        }
        v
    }
    /// Fabian 26.11.: talks about real matches. A sub who scored twice off the bench wants to start; after three
    /// defeats the captain asks for a talk.
    #[test]
    fn szenarien_aus_spieldaten() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let sq = c.squad();
        let (p, raus, kap) = (sq.iter().copied().find(|&q| c.world.players[q].pos == "CF").unwrap_or(sq[1]), sq[2], sq[3]); // roh
        let s = c.world.season;
        for d in 1..=3u32 {
            let mut ev = vec![crate::world::MatchEvent { min: 60, side: 0, kind: 5, pid: raus, pid2: Some(p) }];
            if d <= 2 { ev.push(crate::world::MatchEvent { min: 75, side: 0, kind: 0, pid: p, pid2: None }); }
            c.world.berichte.push(crate::world::Spielbericht { season: s, day: d, h: c.own, a: 1, hg: 1, ag: 0, ev, noten: vec![(raus, 6.5), (p, 7.4)], simuliert: false, ..Default::default() });
        }
        let sd = c.spieldaten(p);
        assert_eq!((sd.joker, sd.joker_tore, sd.starts), (3, 2, 0), "{sd:?}");
        assert!(passt(&themen()["joker_will_starten"]["wenn"], &c.pool_kontext(p).0));
        c.world.players[kap].ps.rolle = 0;
        for _ in 0..3 { crate::game::gewertet(&mut c, 'L', 0, 1); }
        crate::game::gewertet(&mut c, 'T', 3, 0); // a friendly ends no run
        assert!(passt(&themen()["kapitaen_niederlagenserie"]["wenn"], &c.pool_kontext(kap).0));
        assert!(!passt(&themen()["kapitaen_niederlagenserie"]["wenn"], &c.pool_kontext(raus).0), "only the captain");
        assert!(c.pool_starten(p, "joker_will_starten"), "the talk opens with its texts");
        // a team theme: behind and still won (comeback), asked once for the first player, title without a name
        let s1 = c.squad()[0];
        c.world.berichte.push(crate::world::Spielbericht { season: s, day: 4, h: c.own, a: 1, hg: 2, ag: 1, ev: vec![
            crate::world::MatchEvent { min: 10, side: 1, kind: 0, pid: c.world.clubs[1].squad[0], pid2: None },
            crate::world::MatchEvent { min: 50, side: 0, kind: 0, pid: p, pid2: None }, crate::world::MatchEvent { min: 88, side: 0, kind: 0, pid: raus, pid2: None }], noten: vec![], simuliert: false, ..Default::default() });
        assert!(c.spieldaten(s1).comeback);
        assert!(passt(&themen()["fans_comeback"]["wenn"], &c.pool_kontext(s1).0) && !passt(&themen()["fans_comeback"]["wenn"], &c.pool_kontext(c.squad()[1]).0));
        assert!(c.pool_starten(s1, "fans_comeback"));
        let m = c.inbox.iter().rev().find(|m| matches!(&m.action, Action::Wahl { art, .. } if art.starts_with("pool:fans_comeback"))).expect("the fans' message");
        assert!(!m.title.contains(&c.world.players[s1].name), "{}", m.title);
    }
    #[test]
    fn jeder_spielstand_eigene_gespraeche() {
        let (a, b) = (gespraeche("a"), gespraeche("b"));
        assert!(!a.is_empty() && !b.is_empty(), "talks come at all: {} / {}", a.len(), b.len());
        assert_ne!(a, b, "another save, other talks");
        assert_eq!(a, gespraeche("a"), "the same save rolls the same");
    }
    #[test]
    fn sechzig_tage_ohne_wiederholung_und_ketten() {
        // 60 days of a club of Sunderland's league (`nachbar` places after it): its opened conversations (theme|player → openings)
        let lauf = |nachbar: usize| {
            let w = crate::world::testwelt(7);
            let s = w.clubs.iter().position(|c| c.name.contains("Sunderland")).unwrap_or(0); // roh
            let t = &w.leagues[w.clubs[s].league].teams;
            let own = t[(t.iter().position(|&x| x == s).unwrap_or(0) + nachbar) % t.len()];
            let mut c = Career::new(w, own, "Test"); // roh
            // measured without the stadium model: its home edge shifts results and moods (15 instead of 16+ on 18.12.)
            c.set_feature("stadion", false); // roh
            let mut eroeffnungen: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for _ in 0..60 {
                if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
                for i in 0..c.inbox.len() {
                    if c.inbox[i].done { continue; }
                    if let Action::Wahl { art, bezug, .. } = &c.inbox[i].action {
                        if let Some(rest) = art.strip_prefix("pool:") {
                            let tid = rest.split(':').next().unwrap().to_string();
                            eroeffnungen.entry(format!("{tid}|{}", bezug[0])).or_default().push(c.inbox[i].body.clone());
                        }
                        c.answer(i, true, 0);
                    }
                }
                while c.press.is_some() { c.answer_press(Some(0)); }
                c.ultimatum = None;
                c.end_day().unwrap();
            }
            (c, eroeffnungen)
        };
        let (mut c, eroeffnungen) = lauf(0);
        // how many talks come depends on a club's matches and moods: measured 02.12. over 10 seeds (Sunderland and the
        // three clubs after it, 60 days) about 4.7 a club, from 1 to 7, the four together 16 to 22; so the four count
        // together, at least 4 a club, and a shifted fixture list does not decide the test
        let andere: Vec<BTreeMap<String, Vec<String>>> = (1..4).map(|k| lauf(k).1).collect();
        let gesamt = eroeffnungen.len() + andere.iter().map(|e| e.len()).sum::<usize>();
        // 15 after the FA Cup weekends moved the Premier League (5, 2, 3, 5; Fabian 21.12.: limit 15)
        assert!(gesamt >= 15, "only {gesamt} pool conversations for four clubs in 60 days");
        // the weekly paper quotes the coach and sets it against the results since
        let woche: Vec<&crate::game::Msg> = c.inbox.iter().filter(|m| m.title == crate::inhalt::t("ui.zeitung.wochenschau")).collect();
        assert!(woche.len() >= 4, "{} weekly papers in 60 days", woche.len());
        assert!(woche.iter().any(|m| m.body.contains('„')), "a weekly paper quotes the coach");
        for (k, v) in std::iter::once(&eroeffnungen).chain(&andere).flatten() {
            let n = themen()[k.split('|').next().unwrap()]["eroeffnung"].as_array().unwrap().len();
            let mut u = v.clone(); u.sort(); u.dedup();
            assert!(u.len() == v.len() || v.len() > n, "{k}: an opening came twice: {v:?}");
        }
        assert!(c.inbox.iter().all(|m| !m.from.trim().is_empty()), "every message has a sender");
        // offices have a person with a role; a player is a person already
        let (name, rolle) = absender_person(42, "Präsidium").expect("the board has a president"); // roh
        assert!(!name.is_empty() && rolle == "Präsidium", "{name} {rolle}");
        assert_eq!(absender_person(42, "Präsidium"), absender_person(42, "Präsident"), "same person for the same club"); // roh
        assert!(absender_person(42, "David Raya").is_none()); // roh
        // a chain: the answer to its start theme schedules the next step
        let p = c.squad()[0];
        c.kette_weiter("neuzugang_aussen_vor", p, "offen");
        assert!(c.pool_folgen.iter().any(|x| x.0 == "mentor_vorschlag"), "the follow-up talk is scheduled");
    }

    #[test]
    fn jedes_thema_hat_texte() {
        // every theme's openings, answers, reactions and outcomes have a text that composes without leftovers
        let var = BTreeMap::new();
        for (tid, th) in themen() {
            for (teil, l) in [("e", "eroeffnung"), ("a", "antwort"), ("r", "reaktion"), ("x", "ausgang")] {
                for x in th[l].as_array().into_iter().flatten() {
                    let s = text(&format!("pool.{tid}.{teil}.{}", x["id"].as_str().unwrap()), "neutral", "t", &var);
                    assert!(!s.is_empty() && !s.contains("{b."), "{tid}.{teil}.{}: „{s}“", x["id"]);
                }
            }
        }
    }
}
