//! The content of the Python CalcioM, copied unchanged into assets/inhalt/ (same folder layout, list in QUELLEN.txt):
//! text blocks de and en, the content pool (themes, catalogue, occasions), world texts, scenarios, story and config.
//! Read at runtime from the app folder; nothing is rewritten or shortened.
use std::path::{Path, PathBuf};

/// assets/inhalt next to the program (or in the project folder when started from there).
pub fn ordner() -> PathBuf {
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
    [PathBuf::from("assets/inhalt"), exe.join("../../assets/inhalt"), PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/inhalt"))]
        .into_iter().find(|p| p.is_dir()).unwrap_or_else(|| PathBuf::from("assets/inhalt"))
}
/// A JSON or TOML file as a JSON value.
pub fn lesen(p: &Path) -> Result<serde_json::Value, String> {
    let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    if p.extension().map_or(false, |e| e == "toml") {
        toml::from_str::<toml::Value>(&t).map_err(|e| format!("{}: {e}", p.display())).map(|v| serde_json::to_value(v).unwrap())
    } else {
        serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))
    }
}
/// Entries of a file: every value that is no object or list (texts, numbers, switches).
pub fn eintraege(v: &serde_json::Value) -> usize {
    match v { serde_json::Value::Object(o) => o.values().map(eintraege).sum(), serde_json::Value::Array(a) => a.iter().map(eintraege).sum(), _ => 1 }
}
/// The copied files (relative paths, as in QUELLEN.txt).
pub fn quellen() -> Vec<String> {
    std::fs::read_to_string(ordner().join("QUELLEN.txt")).unwrap_or_default().lines().skip(1).filter(|z| !z.trim().is_empty()).map(String::from).collect()
}

// ---------------------------------------------------------------- language (Einstellungen → Sprache)
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::OnceLock;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sprache { De, En, Es, Fr, It, El, Pt }
/// The order of the choice in Einstellungen and of the text columns: German, English, Spanish, French (Fabian 26.11.).
/// Italian appended (Fabian 2.12.), then Greek (translated by LampropoulosAntoine), then Brazilian Portuguese.
pub const SPRACHEN: [Sprache; 7] = [Sprache::De, Sprache::En, Sprache::Es, Sprache::Fr, Sprache::It, Sprache::El, Sprache::Pt];
/// How many languages (text columns per key).
const N: usize = SPRACHEN.len();
impl Sprache {
    pub fn code(self) -> &'static str { ["de", "en", "es", "fr", "it", "el", "pt"][self as usize] } // roh
}
static SPRACHE: AtomicU8 = AtomicU8::new(0);
pub fn sprache() -> Sprache { SPRACHEN[SPRACHE.load(Relaxed) as usize % SPRACHEN.len()] }
pub fn sprache_setzen(s: Sprache) { SPRACHE.store(s as u8, Relaxed) }
/// "de", "es", "fr", "it", "el", "pt" → that language, anything else → English (Fabian 23.11.: English first, also the default without a
/// choice; stored in sprache.txt and in CALCIOM_SPRACHE). "pt-BR"/"pt_br" count as "pt".
pub fn sprache_aus(s: &str) -> Sprache {
    let s = s.trim().to_ascii_lowercase();
    let s = if s == "pt-br" || s == "pt_br" { "pt" } else { s.as_str() }; // roh
    SPRACHEN.into_iter().find(|x| x.code() == s).unwrap_or(Sprache::En)
}

pub(crate) type Texte = HashMap<String, String>;
/// Texts of a file as dotted key paths (list entries by index); only texts, no numbers.
pub(crate) fn flach(v: &serde_json::Value, pfad: &str, out: &mut Texte) {
    let unter = |k: &str| if pfad.is_empty() { k.to_string() } else { format!("{pfad}.{k}") };
    match v {
        serde_json::Value::Object(o) => for (k, w) in o { flach(w, &unter(k), out) },
        serde_json::Value::Array(a) => for (i, w) in a.iter().enumerate() { flach(w, &unter(&i.to_string()), out) },
        serde_json::Value::String(s) => { out.insert(pfad.to_string(), s.clone()); }
        _ => {}
    }
}
/// Every file of pesm/core/texts: name (without .json) → its texts per language (index = Sprache as usize; German is
/// the file itself, the others sit in texts/<code>/). The English side of de gets the keys of texts/en/nachtrag.json
/// that the original English file lacks.
fn alle() -> &'static BTreeMap<String, [Texte; N]> {
    static T: OnceLock<BTreeMap<String, [Texte; N]>> = OnceLock::new();
    T.get_or_init(|| {
        let dir = ordner().join("pesm/core/texts");
        let mut m = BTreeMap::new();
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.extension().map_or(true, |x| x != "json") { continue; }
            let mut t: [Texte; N] = std::array::from_fn(|_| Texte::new());
            if let Ok(v) = lesen(&p) { flach(&v, "", &mut t[0]); }
            // English, Spanish, French (Fabian 26.11.), Italian (2.12.), Greek and Portuguese: texts/<code>/; missing files fall back to English
            for s in &SPRACHEN[1..] { if let Ok(v) = lesen(&dir.join(s.code()).join(p.file_name().unwrap())) { let (de, rest) = t.split_at_mut(1); let z = &mut rest[*s as usize - 1]; flach(&v, "", z); listen_auffuellen(&de[0], z); } } // roh
            m.insert(p.file_stem().unwrap().to_string_lossy().to_string(), t);
        }
        if let (Some(t), Ok(v)) = (m.get_mut("de"), lesen(&ordner().join("texts/en/nachtrag.json"))) {
            let mut n = Texte::new();
            flach(&v, "", &mut n);
            for (k, x) in n { t[1].entry(k).or_insert(x); }
        }
        m
    })
}
/// A translated variant list shorter than the German one: the missing entries `prefix.n` repeat the translation's own
/// `prefix.(n % m)` (m = its unbroken entries from `.0`), so a variant never falls back to German. A list the
/// translation lacks entirely stays as it is (the usual fallback applies).
fn listen_auffuellen(de: &Texte, t: &mut Texte) {
    let da = |t: &Texte, k: &str| t.get(k).map_or(false, |x| !x.trim().is_empty());
    // collected first: filling while counting would change m for the next key
    let neu: Vec<(String, String)> = de.keys().filter(|k| !da(t, k)).filter_map(|k| {
        let (praefix, n) = k.rsplit_once('.').and_then(|(p, n)| Some((p, n.parse::<usize>().ok()?)))?;
        let m = (0..).take_while(|i| da(t, &format!("{praefix}.{i}"))).count();
        (m > 0).then(|| (k.clone(), t[&format!("{praefix}.{}", n % m)].clone()))
    }).collect();
    t.extend(neu);
}
/// A text of pesm/core/texts/<datei>.json by its key (dotted path, list entries by index) in that language.
/// Missing or empty in English: the German text. Missing in both: "" – nothing is shown, never the key.
pub fn text(sprache: Sprache, datei: &str, schluessel: &str) -> String {
    let Some(t) = alle().get(datei.trim_end_matches(".json")) else { return String::new() };
    let eigen = (sprache as usize >= 2).then(|| t[sprache as usize].get(schluessel)).flatten();
    eigen.filter(|x| !x.trim().is_empty()).cloned().unwrap_or_else(|| waehlen(sprache, t[0].get(schluessel), t[1].get(schluessel)))
}
fn waehlen(sprache: Sprache, de: Option<&String>, en: Option<&String>) -> String {
    let gut = |t: Option<&String>| t.filter(|t| !t.trim().is_empty()).cloned();
    (if sprache != Sprache::De { gut(en) } else { None }).or_else(|| gut(de)).unwrap_or_default()
}
/// The code's texts per language (assets/texte/ui.<code>.json), built into the program; index = Sprache as usize.
const UI: [&str; N] = [include_str!("../assets/texte/ui.de.json"), include_str!("../assets/texte/ui.en.json"), include_str!("../assets/texte/ui.es.json"),
    include_str!("../assets/texte/ui.fr.json"), include_str!("../assets/texte/ui.it.json"), include_str!("../assets/texte/ui.el.json"), include_str!("../assets/texte/ui.pt.json")];
/// Every text by key in every language: the code's texts (assets/texte/ui.<code>.json) and the original's
/// (pesm/core/texts, de.json first, then the files by name; the others from texts/<code> and the nachtrag). Built once.
pub(crate) fn schluessel_tabelle() -> &'static HashMap<String, [&'static str; N]> {
    static T: OnceLock<HashMap<String, [&'static str; N]>> = OnceLock::new();
    T.get_or_init(|| {
        let leak = |s: &String| -> &'static str { Box::leak(s.clone().into_boxed_str()) };
        let mut m: HashMap<String, [&'static str; N]> = HashMap::new();
        let a = alle();
        for t in a.get("de").into_iter().chain(a.iter().filter(|(n, _)| n.as_str() != "de").map(|(_, x)| x)) {
            for k in t[0].keys() { m.entry(k.clone()).or_insert_with(|| std::array::from_fn(|i| t[i].get(k).map(leak).unwrap_or(""))); }
        }
        let ui: [Texte; N] = std::array::from_fn(|i| { let mut t = Texte::new(); flach(&serde_json::from_str(UI[i]).unwrap_or_else(|e| panic!("ui.{}.json: {e}", SPRACHEN[i].code())), "", &mut t); t });
        for k in ui[0].keys() { m.insert(k.clone(), std::array::from_fn(|i| ui[i].get(k).map(leak).unwrap_or(""))); }
        m
    })
}
/// The text of a key in the chosen language; English missing or empty → German; unknown key → "" (never the key).
pub fn t(key: &str) -> &'static str { t_in(sprache(), key) }
/// How many variants `basis.0`, `basis.1` … exist (`basis` itself counts as variant 0 when there is no `.0`).
pub fn varianten(basis: &str) -> usize {
    let start = if schluessel_tabelle().contains_key(&format!("{basis}.0")) { 0 } else { 1 };
    let mut n = start;
    while schluessel_tabelle().contains_key(&format!("{basis}.{n}")) { n += 1; }
    n.max(1)
}
/// The key of variant `i`: `basis.i`, or `basis` itself for variant 0 when the texts start at `.1`.
pub fn variante_key(basis: &str, i: usize) -> String { if i == 0 && !schluessel_tabelle().contains_key(&format!("{basis}.0")) { basis.to_string() } else { format!("{basis}.{i}") } }
/// The text of a key in a given language (same rules as `t`).
pub fn t_in(sprache: Sprache, key: &str) -> &'static str {
    let Some(z) = schluessel_tabelle().get(key) else { return "" };
    // the chosen language, else English (Spanish, French, Italian and Greek are translated from it), else German
    [sprache as usize, 1, 0].into_iter().map(|i| z[i]).find(|x| !x.trim().is_empty()).unwrap_or(z[0])
}
/// A text with placeholders %1, %2 … filled in (from the highest number down, so %1 never eats %10).
pub fn tf(key: &str, werte: &[String]) -> String { tf_in(sprache(), key, werte) }
pub fn tf_in(sprache: Sprache, key: &str, werte: &[String]) -> String {
    // a count of one takes the singular text when there is one (`<key>_eins`)
    let eins = werte.first().filter(|w| *w == "1").map(|_| format!("{key}_eins")).filter(|k| schluessel_tabelle().contains_key(k));
    let mut s = t_in(sprache, eins.as_deref().unwrap_or(key)).to_string();
    for (i, w) in werte.iter().enumerate().rev() { s = s.replace(&format!("%{}", i + 1), w); }
    s
}
/// One of the code's own text files (assets/texte/<name>.json and <name>.en.json) in the chosen language; in English
/// the German values fill every gap, so a missing English text shows the German one.
pub fn eigen(name: &str) -> &'static serde_json::Value {
    static T: OnceLock<HashMap<&'static str, [serde_json::Value; N]>> = OnceLock::new();
    let m = T.get_or_init(|| {
        fn mischen(de: &serde_json::Value, en: &serde_json::Value) -> serde_json::Value {
            match (de, en) {
                (serde_json::Value::Object(d), serde_json::Value::Object(e)) => serde_json::Value::Object(d.iter().map(|(k, v)| (k.clone(), e.get(k).map_or(v.clone(), |w| mischen(v, w)))).collect()),
                (serde_json::Value::Array(d), serde_json::Value::Array(e)) => serde_json::Value::Array(d.iter().enumerate().map(|(i, v)| e.get(i).map_or(v.clone(), |w| mischen(v, w))).collect()),
                (serde_json::Value::String(d), serde_json::Value::String(e)) => serde_json::Value::String(if e.trim().is_empty() { d.clone() } else { e.clone() }),
                (d, _) => d.clone(),
            }
        }
        // Spanish, French, Italian, Greek and Portuguese over English over German, so every gap shows the next language
        let paar = |t: [&str; N]| -> [serde_json::Value; N] {
            let d: serde_json::Value = serde_json::from_str(t[0]).expect("Textdatei");
            let lies = |t: &str| serde_json::from_str(t).unwrap_or(serde_json::Value::Null);
            let e = mischen(&d, &lies(t[1]));
            std::array::from_fn(|i| match i { 0 => d.clone(), 1 => e.clone(), _ => mischen(&e, &lies(t[i])) })
        };
        // <name>.json (German), then <name>.<code>.json in the order of SPRACHEN
        macro_rules! dateien { ($n:literal) => { [include_str!(concat!("../assets/texte/", $n, ".json")), include_str!(concat!("../assets/texte/", $n, ".en.json")),
            include_str!(concat!("../assets/texte/", $n, ".es.json")), include_str!(concat!("../assets/texte/", $n, ".fr.json")), include_str!(concat!("../assets/texte/", $n, ".it.json")),
            include_str!(concat!("../assets/texte/", $n, ".el.json")), include_str!(concat!("../assets/texte/", $n, ".pt.json"))] } }
        HashMap::from([
            ("mensch", paar(dateien!("mensch"))),
            ("presse", paar(dateien!("presse"))),
            ("spielerprofil", paar(dateien!("spielerprofil"))),
            ("farm", paar(dateien!("farm"))),
            ("handbuch", paar(dateien!("handbuch"))),
            ("handbuch_texte", paar(dateien!("handbuch_texte"))),
            ("geschichten", paar(dateien!("geschichten"))),
            ("storys", paar(dateien!("storys"))),
        ])
    });
    let p = m.get(name).unwrap_or_else(|| panic!("Textdatei {name} fehlt")); // roh
    &p[sprache() as usize]
}
/// A data value that is also shown (the sender of a message, the subject of a reason, a placeholder manager): its text
/// from the explicit list `ui.anzeige.<value>`; any other value (a name) is shown as it is.
pub fn anzeige(wert: &str) -> &str {
    let k = format!("ui.anzeige.{wert}");
    match schluessel_tabelle().get(&k) { Some(_) => t(&k), None => wert }
}
/// `tf!("key", a, b)`: the text of `key` with %1 = a, %2 = b (anything that implements Display).
#[macro_export]
macro_rules! tf { ($k:expr $(, $a:expr)* $(,)?) => { $crate::inhalt::tf($k, &[$(($a).to_string()),*]) } }

#[cfg(test)]
mod tests {
    use super::*;
    const PYTHON: &str = "../pesm/pesm-ml-raus";

    #[test]
    fn einzahl() {
        assert_eq!((tf_in(Sprache::En, "ui.pages.entscheidungen_im_posteingang", &["1".into()]), tf_in(Sprache::En, "ui.pages.entscheidungen_im_posteingang", &["2".into()])), ("1 decision in inbox".into(), "2 decisions in inbox".into()));
    }
    /// Counting test: every source file of the Python version is here with at least as many entries.
    #[test]
    fn zaehltest_python_gegen_rust() {
        let q = quellen();
        assert!(q.len() >= 545, "{} Dateien in QUELLEN.txt", q.len());
        let (mut py, mut rs, mut fehlt) = (0usize, 0usize, vec![]);
        for rel in &q {
            // real data moved into the pack (src/pakete.rs) counts from there; the program holds a neutral stand-in
            let real = rel.strip_prefix("pesm/fl/sim/config/").filter(|r| r.starts_with("realdaten/")); // moved into the pack echte-vereinsgeschichte, no stand-in
            let im_paket = if let Some(r) = real { crate::pakete::datei(r) } else { rel.starts_with("pesm/core/config/").then(|| crate::pakete::datei(Path::new(rel).file_name().unwrap().to_str().unwrap())).flatten() };
            if real.is_some() && im_paket.is_none() { continue; }
            let neutral = im_paket.is_none() && rel.ends_with("/trainerbank.json") | rel.ends_with("/trainer_zuordnung.json") | rel.ends_with("/medienpool.json"); // without the pack: only the stand-in, nothing to compare
            let hier = lesen(&im_paket.unwrap_or_else(|| ordner().join(rel))).unwrap_or_else(|e| panic!("{e}"));
            rs += eintraege(&hier);
            let quelle = Path::new(PYTHON).join(rel);
            if neutral || !quelle.exists() { continue; } // another computer: only the copy is checked
            let n = eintraege(&lesen(&quelle).unwrap());
            py += n;
            if eintraege(&hier) < n { fehlt.push(format!("{rel}: Python {n}, Rust {}", eintraege(&hier))); }
        }
        assert!(fehlt.is_empty(), "in Rust fehlt etwas:\n{}", fehlt.join("\n"));
        eprintln!("Zähltest: {} Dateien, Python {py} Einträge, Rust {rs} Einträge", q.len());
    }
    /// The English pool texts have the keys of the German ones, and no pool text is empty.
    #[test]
    fn texte_deutsch_und_englisch() {
        let de = ordner().join("pesm/core/texts");
        let mut befund = vec![];
        fn schluessel(v: &serde_json::Value, pfad: &str, out: &mut Vec<String>, leer: &mut Vec<String>) {
            match v {
                serde_json::Value::Object(o) => for (k, w) in o { schluessel(w, &format!("{pfad}.{k}"), out, leer) },
                serde_json::Value::String(s) => { out.push(pfad.to_string()); if s.trim().is_empty() { leer.push(pfad.to_string()); } }
                _ => out.push(pfad.to_string()),
            }
        }
        for e in std::fs::read_dir(&de).unwrap().flatten() {
            let p = e.path();
            if p.extension().map_or(true, |x| x != "json") { continue; }
            let en = de.join("en").join(p.file_name().unwrap());
            if !en.exists() { continue; }
            let (mut kd, mut ke, mut leer) = (vec![], vec![], vec![]);
            schluessel(&lesen(&p).unwrap(), "", &mut kd, &mut leer);
            schluessel(&lesen(&en).unwrap(), "", &mut ke, &mut leer);
            kd.sort(); ke.sort();
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            let stamm = name.trim_end_matches(".json");
            // keys the original English lacks: texts/en/nachtrag.json gives them English (de.json: all 44 of them)
            let alle_fehlenden = kd.iter().filter(|k| ke.binary_search(k).is_err()).count();
            let nur_de: Vec<&String> = kd.iter().filter(|k| ke.binary_search(k).is_err())
                .filter(|k| { let k = &k[1..]; text(Sprache::En, stamm, k) == text(Sprache::De, stamm, k) }).collect();
            if stamm == "de" {
                assert_eq!(alle_fehlenden, 44, "de.json: Schlüssel ohne Englisch im Original");
                assert!(nur_de.is_empty(), "de.json: ohne Englisch auch nach nachtrag.json: {nur_de:?}");
                assert_eq!(text(Sprache::En, "de", "kachel.in_tagen.eins"), "in %1 day");
                assert_eq!(text(Sprache::De, "de", "kachel.in_tagen.eins"), "in %1 Tag");
            }
            // like pesm/core/inhalt/pruefung.py: strict for the content pool; elsewhere the original has gaps, listed only
            let mut b = vec![];
            if !nur_de.is_empty() { b.push(format!("{name}: {} Schlüssel ohne Englisch, z. B. {}", nur_de.len(), nur_de[0])); }
            if !leer.is_empty() { b.push(format!("{name}: leerer Text bei {}", leer[0])); }
            if name.starts_with("pool_") { befund.extend(b); } else { for x in b { eprintln!("Hinweis (wie im Original): {x}"); } }
        }
        assert!(befund.is_empty(), "{}", befund.join("\n"));
    }
    /// No conversation text of the pool, the talks or the fans shows German in English (only texts with umlauts or ß
    /// count, so names and numbers that read the same in both languages are left out).
    #[test]
    fn sprache_gespraeche_englisch() {
        let deutsch = |t: &str| t.chars().any(|c| "äöüÄÖÜß".contains(c));
        let mut falsch = vec![];
        for (datei, [de, ..]) in alle().iter().filter(|(n, _)| n.starts_with("pool_") || *n == "gespraeche" || *n == "fans") {
            for (k, d) in de { if deutsch(d) && t_in(Sprache::En, k) == t_in(Sprache::De, k) { falsch.push(format!("{datei}: {k}")); } }
        }
        falsch.sort();
        assert!(falsch.is_empty(), "{} German in English, e.g. {:?}", falsch.len(), &falsch[..falsch.len().min(10)]);
    }
    /// A shorter translated variant list repeats its own entries; a list the translation lacks stays missing.
    #[test]
    fn sprache_listen_auffuellen() {
        let t = |p: &[(&str, &str)]| p.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Texte>();
        let de = t(&[("a.0", "A0"), ("a.1", "A1"), ("a.2", "A2"), ("a.3", "A3"), ("a.4", "A4"), ("b.0", "B0"), ("c.x", "C")]);
        let mut en = t(&[("a.0", "e0"), ("a.1", "e1"), ("a.2", " ")]);
        listen_auffuellen(&de, &mut en);
        assert_eq!((en["a.2"].as_str(), en["a.3"].as_str(), en["a.4"].as_str()), ("e0", "e1", "e0"));
        assert!(!en.contains_key("b.0") && !en.contains_key("c.x"));
    }
    /// Fallback: English missing or empty → the German text; missing in both (or an unknown file) → "" (nothing is
    /// drawn, never the key). The UI table keeps unknown texts as they are and German mode changes nothing.
    #[test]
    fn sprache_rueckfall() {
        let (d, e, leer) = ("Zentrale".to_string(), "Hub".to_string(), " ".to_string());
        assert_eq!(waehlen(Sprache::En, Some(&d), Some(&e)), "Hub");
        assert_eq!(waehlen(Sprache::En, Some(&d), Some(&leer)), "Zentrale");
        assert_eq!(waehlen(Sprache::En, None, None), "");
        assert_eq!(text(Sprache::En, "de", "bereich.zentrale"), "Hub");
        assert_eq!(t_in(Sprache::En, "bereich.zentrale"), "Hub", "keys of the original");
        assert_eq!(t_in(Sprache::De, "bereich.zentrale"), "Zentrale");
        assert_ne!(t_in(Sprache::El, "bereich.zentrale"), "Zentrale", "a missing Greek text shows English, never German");
        assert_eq!(t_in(Sprache::El, "ui.game.volles_vertrauen"), "πλήρης εμπιστοσύνη");
        assert_eq!(t_in(Sprache::En, "gibt.es.nicht"), "", "unknown key: nothing, never the key");
        // a club called "Training" stays "Training": names are placeholder values and never translated
        let k = schluessel_tabelle().iter().find(|(k, v)| k.starts_with("ui.") && v[0] == "%1").map(|(k, _)| k.clone())
            .or_else(|| schluessel_tabelle().iter().find(|(k, v)| k.starts_with("ui.") && v[0].contains("%1")).map(|(k, _)| k.clone())).unwrap();
        assert!(tf_in(Sprache::En, &k, &["Training".into()]).contains("Training"));
        assert!(!tf_in(Sprache::En, &k, &["Training".into()]).contains("%1"));
    }
    /// ABDECKUNG.md has one row per file of the Python version (tools/abdeckung.py); a new or removed file there
    /// means the list is out of date. Skipped without the Python version on this machine.
    #[test]
    fn abdeckung_vollstaendig() {
        let py = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Projects/pesm/pesm-ml-raus/pesm");
        if !py.is_dir() { return; }
        let liste = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/ABDECKUNG.md")).unwrap();
        let mut fehlt = vec![];
        let mut stapel = vec![py.clone()];
        while let Some(d) = stapel.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                let n = e.file_name().to_string_lossy().to_string();
                if p.is_dir() { if n != "__pycache__" && n != "tests" && !(n == "demo" && d.ends_with("ui")) { stapel.push(p); } continue; }
                if !n.ends_with(".py") { continue; }
                let rel = p.strip_prefix(&py).unwrap().to_string_lossy().to_string();
                if !liste.contains(&format!("| `{rel}` |")) { fehlt.push(rel); }
            }
        }
        assert!(fehlt.is_empty(), "ABDECKUNG.md fehlt: {fehlt:?} (python3 -I tools/abdeckung.py)");
    }
    /// 100 % of the fixed texts come from the text files, and every other word in the code is marked as an identifier
    /// (crate::id) or a raw name (`// roh`). One set of rules: tools/kennungen.py (it also marks new identifiers).
    #[test]
    fn sprache_abdeckung() {
        let dir = env!("CARGO_MANIFEST_DIR");
        let Ok(o) = std::process::Command::new("python3").args(["-I", &format!("{dir}/tools/kennungen.py"), "--nur-zaehlen"]).output() else { eprintln!("python3 fehlt: Prüfung übersprungen"); return };
        let aus = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(o.status.success() && aus.trim_end().ends_with("{'id': 0, 'text': 0}"), "feste Texte ohne Schlüssel oder Wörter ohne id():\n{aus}");
    }
    /// No logic on translated texts: no comparison with the result of t(...), no t(t(...)), no value of ui.*.json that is
    /// itself a key.
    #[test]
    fn keine_logik_auf_texten() {
        let mut fehler = vec![];
        for e in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap().flatten() {
            if e.path().ends_with("inhalt.rs") { continue; }
            let t = std::fs::read_to_string(e.path()).unwrap_or_default();
            for (nr, z) in t.split("\n#[cfg(test)]").next().unwrap().lines().enumerate() {
                let z: String = z.split("//").next().unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect();
                let schlecht = ["==crate::inhalt::t(", "!=crate::inhalt::t(", "==&crate::inhalt::t(", "!=&crate::inhalt::t(", "inhalt::t(crate::inhalt::t(", "inhalt::t(t(", ".contains(crate::inhalt::t(", ".contains(&crate::inhalt::t(", "==crate::tf!(", "!=crate::tf!("]
                    .iter().any(|m| z.contains(m))
                    || z.split("crate::inhalt::t(\"").skip(1).any(|r| { let nach = r.splitn(2, "\")").nth(1).unwrap_or(""); nach.starts_with("==") || nach.starts_with("!=") });
                if schlecht { fehler.push(format!("{}:{}", e.path().file_name().unwrap().to_string_lossy(), nr + 1)); }
            }
        }
        for name in ["ui.de.json", "ui.en.json"] {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{}/assets/texte/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
            for (k, w) in v.as_object().unwrap() {
                let w = w.as_str().unwrap_or("");
                if schluessel_tabelle().contains_key(w) { fehler.push(format!("{name} {k}: Wert ist selbst ein Schlüssel ({w})")); }
            }
        }
        assert!(fehler.is_empty(), "Logik auf übersetzten Texten:\n{}", fehler.join("\n"));
    }
    /// Every key in the code has a German text; ui.de.json and ui.en.json have the same keys, none empty, and the same
    /// placeholders; the own text files have the same structure and placeholders in both languages.
    #[test]
    fn schluessel_und_platzhalter() {
        let platz = |s: &str| { let mut v: Vec<String> = vec![]; let c: Vec<char> = s.chars().collect();
            for i in 0..c.len() { if c[i] == '%' && c.get(i + 1).map_or(false, |x| x.is_ascii_digit()) { v.push(format!("%{}", c[i + 1])); } if c[i] == '{' { if let Some(e) = c[i..].iter().position(|&x| x == '}') { v.push(c[i..i + e + 1].iter().collect()); } } }
            v.sort(); v };
        let (mut de, mut en) = (Texte::new(), Texte::new());
        flach(&serde_json::from_str(include_str!("../assets/texte/ui.de.json")).unwrap(), "", &mut de);
        flach(&serde_json::from_str(include_str!("../assets/texte/ui.en.json")).unwrap(), "", &mut en);
        let mut fehler = vec![];
        for (k, d) in &de {
            match en.get(k) { None => fehler.push(format!("{k}: kein Englisch")), Some(e) if e.trim().is_empty() && !d.trim().is_empty() => fehler.push(format!("{k}: Englisch leer")),
                Some(e) => if platz(d) != platz(e) { fehler.push(format!("{k}: Platzhalter {:?} / {:?}", platz(d), platz(e))) } }
        }
        for k in en.keys() { if !de.contains_key(k) { fehler.push(format!("{k}: nur Englisch")); } }
        for name in ["mensch", "presse", "spielerprofil", "farm", "handbuch", "handbuch_texte", "geschichten", "storys"] {
            let d = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(format!("{}/assets/texte/{name}.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
            let e = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(format!("{}/assets/texte/{name}.en.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
            let (mut fd, mut fe) = (Texte::new(), Texte::new());
            flach(&d, "", &mut fd); flach(&e, "", &mut fe);
            for (k, x) in &fd { match fe.get(k) { None => fehler.push(format!("{name}.{k}: kein Englisch")), Some(y) => if platz(x) != platz(y) { fehler.push(format!("{name}.{k}: Platzhalter")) } } }
        }
        // every key the code uses exists
        for e in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap().flatten() {
            if e.path().ends_with("inhalt.rs") { continue; } // its doc comments show tf!("key", …) as an example
            let t = std::fs::read_to_string(e.path()).unwrap_or_default();
            for teil in t.split("inhalt::t(\"").skip(1).chain(t.split("tf!(\"").skip(1)) {
                let k = teil.split('"').next().unwrap();
                if t_in(Sprache::De, k).is_empty() && !de.get(k).map_or(false, |x| x.is_empty()) { fehler.push(format!("Schlüssel ohne Text: {k}")); }
            }
        }
        assert!(fehler.is_empty(), "{} Befunde:\n{}", fehler.len(), fehler.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
    }


    /// The placeholders of a text, sorted: %1…%9 and {…}.
    fn platzhalter(s: &str) -> Vec<String> {
        let c: Vec<char> = s.chars().collect();
        let mut v: Vec<String> = vec![];
        for i in 0..c.len() {
            if c[i] == '%' && c.get(i + 1).map_or(false, |x| x.is_ascii_digit()) { v.push(format!("%{}", c[i + 1])); }
            if c[i] == '{' { if let Some(e) = c[i..].iter().position(|&x| x == '}') { v.push(c[i..i + e + 1].iter().collect()); } }
        }
        v.sort();
        v
    }
    /// Brazilian Portuguese: chosen by "pt" (also "pt-BR"), its texts load, a missing one shows English (never German or
    /// the key), and every Portuguese text has the placeholders of the English one (else of the German one).
    #[test]
    fn portugiesisch() {
        assert_eq!(sprache_aus("pt"), Sprache::Pt);
        assert_eq!(sprache_aus(" pt-BR\n"), Sprache::Pt);
        assert_eq!(Sprache::Pt.code(), "pt");
        assert_eq!(SPRACHEN[Sprache::Pt as usize], Sprache::Pt, "the index of a language is its place in SPRACHEN");
        assert!(SPRACHEN.iter().enumerate().all(|(i, s)| *s as usize == i));
        let dir = env!("CARGO_MANIFEST_DIR");
        let lade = |p: String| -> Texte { let mut t = Texte::new(); flach(&lesen(Path::new(&p)).unwrap_or_else(|e| panic!("{e}")), "", &mut t); t };
        let (de, en, pt) = (lade(format!("{dir}/assets/texte/ui.de.json")), lade(format!("{dir}/assets/texte/ui.en.json")), lade(format!("{dir}/assets/texte/ui.pt.json")));
        assert!(pt.len() * 2 > de.len(), "ui.pt.json: only {} of {} texts", pt.len(), de.len());
        let mut fehler = vec![];
        for (k, p) in &pt {
            let Some(d) = de.get(k) else { fehler.push(format!("ui.pt.json {k}: key not in ui.de.json")); continue };
            let quelle = en.get(k).filter(|e| !e.trim().is_empty()).unwrap_or(d);
            if !p.trim().is_empty() && platzhalter(p) != platzhalter(quelle) { fehler.push(format!("ui.pt.json {k}: placeholders {:?}, English {:?}", platzhalter(p), platzhalter(quelle))); }
            // what the game shows is the Portuguese text
            if !p.trim().is_empty() { assert_eq!(t_in(Sprache::Pt, k), p.as_str(), "{k}"); }
        }
        // a text without Portuguese shows English
        if let Some((k, e)) = de.keys().filter(|k| pt.get(*k).map_or(true, |p| p.trim().is_empty())).filter_map(|k| en.get(k).filter(|e| !e.trim().is_empty()).map(|e| (k, e))).next() {
            assert_eq!(t_in(Sprache::Pt, k), e.as_str(), "{k}: missing in Portuguese → English");
        }
        assert_ne!(t_in(Sprache::Pt, "bereich.zentrale"), "Zentrale", "never German");
        assert_eq!(t_in(Sprache::Pt, "gibt.es.nicht"), "");
        // the own text files: same placeholders as English
        for name in ["mensch", "presse", "spielerprofil", "farm", "handbuch", "handbuch_texte", "geschichten", "storys"] {
            let (e, p) = (lade(format!("{dir}/assets/texte/{name}.en.json")), lade(format!("{dir}/assets/texte/{name}.pt.json")));
            for (k, x) in &p { if let Some(y) = e.get(k) { if !x.trim().is_empty() && platzhalter(x) != platzhalter(y) { fehler.push(format!("{name}.pt.json {k}: placeholders {:?}, English {:?}", platzhalter(x), platzhalter(y))); } } }
        }
        // the original's texts (pesm/core/texts/pt, may still be partial): same placeholders as English, else German
        for (datei, t) in alle() {
            for (k, p) in &t[Sprache::Pt as usize] {
                let Some(q) = t[1].get(k).filter(|e| !e.trim().is_empty()).or(t[0].get(k)) else { continue };
                if !p.trim().is_empty() && platzhalter(p) != platzhalter(q) { fehler.push(format!("texts/pt/{datei}.json {k}: placeholders {:?}, English {:?}", platzhalter(p), platzhalter(q))); }
            }
        }
        assert!(fehler.is_empty(), "{} Befunde:\n{}", fehler.len(), fehler.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
    }

}
