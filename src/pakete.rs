//! Data packs and the mod store (docs/intern/konzepte/MODSTORE.md; Fabian 28.11.: CalcioM ships without real data,
//! users load it themselves in Einstellungen › Pakete). A pack is a folder <data folder>/pakete/<id>/ with
//! calciom-paket.toml and data files only. Packs come from sources: the address of a katalog.json listing each pack
//! with every file's size and sha256 (the official one is the public data repo FabianZettl/calciom-mods). Without packs,
//! or with CALCIOM_OHNE_ECHTE_DATEN, the neutral files built into the program count.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

pub const OFFIZIELL: &str = "https://raw.githubusercontent.com/FabianZettl/calciom-mods/main/katalog.json";
const ERLAUBT: [&str; 7] = [crate::id("toml"), crate::id("json"), crate::id("png"), crate::id("dds"), crate::id("ogg"), crate::id("txt"), crate::id("csv")];
const GRENZE: u64 = 50 * 1024 * 1024;

/// Goes up with every installed, removed or switched pack: a reader that keeps its data compares it and reads again.
pub static STAND: AtomicU32 = AtomicU32::new(0);

fn wurzel() -> PathBuf { crate::fl27::datenordner().join(crate::id("pakete")) }
/// The local data repo next to this one, or the working copy of it that CALCIOM_MODS names (tests only).
#[cfg(test)]
fn mods_ordner() -> PathBuf { std::env::var("CALCIOM_MODS").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../mods"))) } // roh
/// Where packs are looked for: the data folder; tests also read the local data repo next to this one.
fn wurzeln() -> Vec<PathBuf> {
    let mut v = vec![wurzel()];
    #[cfg(test)]
    v.push(mods_ordner().join("pakete"));
    v
}

/// An installed pack, as its manifest says.
#[derive(Clone, Debug, Default)]
pub struct Paket { pub id: String, pub name: String, pub version: String, pub lizenz: String, pub beschreibung: String, pub hinweis: String, pub ordner: PathBuf }
fn manifest(ordner: &Path) -> Option<Paket> {
    let v: toml::Value = toml::from_str(&std::fs::read_to_string(ordner.join(crate::id("calciom-paket.toml"))).ok()?).ok()?;
    let p = v.get(crate::id("paket"))?;
    let s = |k: &str| sprachfeld(|x| p.get(x).and_then(|v| v.as_str()).map(str::to_string), k);
    Some(Paket { id: s("id"), name: s("name"), version: s("version"), lizenz: s("lizenz"), beschreibung: s("beschreibung"), hinweis: s("hinweis"), ordner: ordner.to_path_buf() }) // roh
}
/// A text of a manifest or catalogue in the chosen language (Reddit 07.12.: the packs showed in German in an English
/// CalcioM): `<field>_<language>` when it is there (e.g. name_de), else the field itself, which is English.
fn sprachfeld(get: impl Fn(&str) -> Option<String>, k: &str) -> String { sprachfeld_in(crate::inhalt::sprache().code(), get, k) }
fn sprachfeld_in(sprache: &str, get: impl Fn(&str) -> Option<String>, k: &str) -> String {
    get(&format!("{k}_{sprache}")).filter(|x| !x.trim().is_empty()).or_else(|| get(k)).unwrap_or_default() // roh
}
/// All installed packs (first root wins for the same id), sorted by id.
pub fn installiert() -> Vec<Paket> {
    let mut v: Vec<Paket> = vec![];
    for w in wurzeln() {
        let Ok(rd) = std::fs::read_dir(&w) else { continue };
        for e in rd.flatten() {
            if let Some(p) = manifest(&e.path()).filter(|p| !p.id.is_empty() && !v.iter().any(|x| x.id == p.id)) { v.push(p); }
        }
    }
    v.sort_by(|a, b| a.id.cmp(&b.id));
    v
}
fn aus_datei() -> PathBuf { wurzel().join(crate::id("aus.txt")) }
fn aus() -> Vec<String> { std::fs::read_to_string(aus_datei()).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect() }
pub fn an(id: &str) -> bool { !aus().iter().any(|x| x == id) }
/// Switches a pack on or off (takes effect at the next start: the data is read once).
pub fn setzen(id: &str, an: bool) {
    let mut a = aus();
    a.retain(|x| x != id);
    if !an { a.push(id.to_string()); }
    let _ = std::fs::create_dir_all(wurzel());
    let _ = std::fs::write(aus_datei(), a.join(crate::id("\n")));
    STAND.fetch_add(1, Ordering::SeqCst);
}
/// The file of a switched-on pack (path inside the pack), the first pack that has it.
pub fn datei(rel: &str) -> Option<PathBuf> {
    if std::env::var(crate::id("CALCIOM_OHNE_ECHTE_DATEN")).is_ok() || !pfad_ok(rel) { return None; }
    installiert().into_iter().filter(|p| an(&p.id)).map(|p| p.ordner.join(rel)).find(|f| f.is_file())
}
/// A file of a pack, or None: then the neutral built-in one counts.
pub fn echt(rel: &str) -> Option<String> { std::fs::read_to_string(datei(rel)?).ok() }
/// The pack's file, else the neutral text compiled into the program.
pub fn oder(rel: &str, neutral: &'static str) -> std::borrow::Cow<'static, str> { echt(rel).map(std::borrow::Cow::Owned).unwrap_or(std::borrow::Cow::Borrowed(neutral)) }

/// A path inside a pack: relative, no way out of the pack folder, only data file types.
fn pfad_ok(rel: &str) -> bool {
    let p = Path::new(rel);
    !rel.is_empty() && p.is_relative() && p.components().all(|c| matches!(c, std::path::Component::Normal(_)))
        && p.extension().and_then(|e| e.to_str()).is_some_and(|e| ERLAUBT.contains(&e.to_ascii_lowercase().as_str()))
}

// ---------------------------------------------------------------- sources and store
fn quellen_datei() -> PathBuf { wurzel().join(crate::id("quellen.txt")) }
/// The sources: the official one unless removed, then the ones the user added.
pub fn quellen() -> Vec<String> {
    match std::fs::read_to_string(quellen_datei()) { Ok(t) => t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect(), Err(_) => vec![OFFIZIELL.to_string()] }
}
fn quellen_schreiben(q: &[String]) { let _ = std::fs::create_dir_all(wurzel()); let _ = std::fs::write(quellen_datei(), q.join(crate::id("\n"))); }
/// Adds a source (http(s) or file:// address of a katalog.json); false when it is no such address.
pub fn quelle_dazu(url: &str) -> bool {
    let url = url.trim();
    if !(url.starts_with(crate::id("https://")) || url.starts_with(crate::id("http://")) || url.starts_with(crate::id("file://"))) { return false; }
    let mut q = quellen();
    if !q.iter().any(|x| x == url) { q.push(url.to_string()); }
    quellen_schreiben(&q);
    true
}
pub fn quelle_weg(url: &str) { let mut q = quellen(); q.retain(|x| x != url); quellen_schreiben(&q); }

/// A pack offered by a source.
#[derive(Clone, Debug, Default)]
pub struct Angebot { pub quelle: String, pub quelle_name: String, pub id: String, pub name: String, pub version: String, pub lizenz: String, pub beschreibung: String, pub hinweis: String, pub groesse: u64, pub dateien: Vec<(String, u64, String)> }
#[derive(Default)]
pub struct Store { pub laedt: bool, pub geladen: bool, pub angebote: Vec<Angebot>, pub fehler: Vec<String>, pub installiert_gerade: Option<String> }
pub static STORE: Mutex<Store> = Mutex::new(Store { laedt: false, geladen: false, angebote: vec![], fehler: vec![], installiert_gerade: None });

pub(crate) fn holen(url: &str) -> Result<Vec<u8>, String> { holen_still(url).map_err(|_| crate::tf!("ui.pakete.fehler_laden", url)) }
/// The same; the error says whether the site was not reached at all (true: no connection, no answer in time) or
/// answered with an error (false: a page it does not have).
pub(crate) fn holen_still(url: &str) -> Result<Vec<u8>, bool> {
    let o = crate::fl27::still(std::process::Command::new(crate::id("curl")).args([crate::id("-sfL"), crate::id("--compressed"), crate::id("-m"), "30", crate::id("-H"), "User-Agent: calciom", url])).output().map_err(|_| true)?; // roh
    // curl's code 22: the site answered with an HTTP error
    if !o.status.success() { return Err(o.status.code() != Some(22)); }
    Ok(o.stdout)
}
fn katalog_lesen(quelle: &str, daten: &[u8]) -> Result<Vec<Angebot>, String> {
    let v: serde_json::Value = serde_json::from_slice(daten).map_err(|e| format!("{quelle}: {e}"))?;
    let s = |x: &serde_json::Value, k: &str| sprachfeld(|f| x[f].as_str().map(str::to_string), k);
    let mut aus = vec![];
    for p in v[crate::id("pakete")].as_array().into_iter().flatten() {
        let dateien: Vec<(String, u64, String)> = p[crate::id("dateien")].as_array().into_iter().flatten().map(|d| (s(d, "pfad"), d[crate::id("groesse")].as_u64().unwrap_or(0), s(d, "sha256"))).collect(); // roh
        let a = Angebot { quelle: quelle.to_string(), quelle_name: s(&v, "name"), id: s(p, "id"), name: s(p, "name"), version: s(p, "version"), lizenz: s(p, "lizenz"), beschreibung: s(p, "beschreibung"), hinweis: s(p, "hinweis"), groesse: dateien.iter().map(|d| d.1).sum(), dateien }; // roh
        // no licence, a bad id or a file that is no plain data: not offered (MODSTORE.md 2 and 6)
        let id_ok = !a.id.is_empty() && a.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !id_ok || a.lizenz.trim().is_empty() || a.groesse > GRENZE || !a.dateien.iter().any(|d| d.0 == crate::id("calciom-paket.toml")) || a.dateien.iter().any(|d| !pfad_ok(&d.0) || d.2.len() != 64) { continue; }
        aus.push(a);
    }
    Ok(aus)
}
/// Reads every source's catalogue in the background.
pub fn katalog_laden() {
    { let mut s = STORE.lock().unwrap(); if s.laedt { return; } s.laedt = true; }
    std::thread::spawn(|| {
        let (mut angebote, mut fehler) = (vec![], vec![]);
        for q in quellen() { match holen(&q).and_then(|d| katalog_lesen(&q, &d)) { Ok(a) => angebote.extend(a), Err(e) => fehler.push(e) } }
        let mut s = STORE.lock().unwrap();
        (s.angebote, s.fehler, s.laedt, s.geladen) = (angebote, fehler, false, true);
    });
}
fn sha(d: &[u8]) -> String { use sha2::{Digest, Sha256}; Sha256::digest(d).iter().map(|b| format!("{b:02x}")).collect() }
/// Downloads a pack file by file next to its catalogue, checks size and checksum, and only then replaces the old one.
pub fn installieren_jetzt(a: &Angebot) -> Result<(), String> {
    let basis = a.quelle.rsplit_once('/').map(|x| x.0).unwrap_or(&a.quelle);
    let neu = wurzel().join(format!(".neu-{}", a.id));
    let _ = std::fs::remove_dir_all(&neu);
    for (rel, groesse, summe) in &a.dateien {
        let d = holen(&format!("{basis}/{}/{}/{rel}", crate::id("pakete"), a.id))?;
        if d.len() as u64 != *groesse || sha(&d) != *summe { let _ = std::fs::remove_dir_all(&neu); return Err(crate::tf!("ui.pakete.fehler_pruefsumme", rel)); }
        let ziel = neu.join(rel);
        std::fs::create_dir_all(ziel.parent().unwrap()).and_then(|_| std::fs::write(&ziel, &d)).map_err(|e| e.to_string())?;
    }
    let fertig = wurzel().join(&a.id);
    let _ = std::fs::remove_dir_all(&fertig);
    std::fs::rename(&neu, &fertig).map_err(|e| e.to_string())?;
    STAND.fetch_add(1, Ordering::SeqCst);
    Ok(())
}
/// Installs packs one after the other in the background.
pub fn installieren(liste: Vec<Angebot>) {
    std::thread::spawn(move || for a in liste {
        STORE.lock().unwrap().installiert_gerade = Some(a.name.clone());
        let r = installieren_jetzt(&a);
        let mut s = STORE.lock().unwrap();
        s.installiert_gerade = None;
        if let Err(e) = r { s.fehler.push(format!("{}: {e}", a.name)); }
    });
}
/// The packs a live start needs, from the catalogue of the sources set (read first when not yet read).
pub fn live_laden() {
    std::thread::spawn(|| {
        { STORE.lock().unwrap().installiert_gerade = Some(crate::inhalt::t("ui.pakete.laedt").into()); }
        let mut angebote = vec![];
        for q in quellen() { if let Ok(a) = holen(&q).and_then(|d| katalog_lesen(&q, &d)) { angebote.extend(a); } }
        let liste: Vec<Angebot> = angebote.into_iter().filter(|a| [crate::id("live-quellen"), crate::id("echte-saison-live")].contains(&a.id.as_str())).collect();
        if liste.is_empty() { let mut s = STORE.lock().unwrap(); s.installiert_gerade = None; s.fehler.push(crate::inhalt::t("ui.pakete.nichts_gewaehlt").into()); return; }
        for a in &liste { if let Err(e) = installieren_jetzt(a) { STORE.lock().unwrap().fehler.push(format!("{}: {e}", a.name)); } }
        STORE.lock().unwrap().installiert_gerade = None;
    });
}
/// Removes an installed pack from the data folder (never the local data repo).
pub fn entfernen(id: &str) { if !id.is_empty() && !id.contains(['/', '\\', '.']) { let _ = std::fs::remove_dir_all(wurzel().join(id)); STAND.fetch_add(1, Ordering::SeqCst); } }
fn hinweis_datei() -> PathBuf { wurzel().join(crate::id("hinweis_version")) }
/// The start screen points to the store at the first start and at the first start of each new version (Fabian 29.11.).
pub fn hinweis_offen() -> bool { std::fs::read_to_string(hinweis_datei()).ok().as_deref() != Some(env!("CARGO_PKG_VERSION")) }
pub fn hinweis_gesehen() { let _ = std::fs::create_dir_all(wurzel()); let _ = std::fs::write(hinweis_datei(), env!("CARGO_PKG_VERSION")); }
fn gefragt_datei() -> PathBuf { wurzel().join(crate::id("gefragt")) }
/// Whether the first-time window (which packs to load) was answered.
pub fn gefragt() -> bool { gefragt_datei().is_file() }
pub fn gefragt_setzen() { let _ = std::fs::create_dir_all(wurzel()); let _ = std::fs::write(gefragt_datei(), ""); }
fn bekannt_datei() -> PathBuf { wurzel().join(crate::id("bekannt")) }
/// The packs of the catalogue that were neither installed nor offered before (one id a line in `bekannt`; without the
/// file, from before it existed, the installed ones count as known).
pub fn neue(angebote: &[Angebot]) -> Vec<Angebot> {
    let inst: Vec<String> = installiert().into_iter().map(|p| p.id).collect();
    let bekannt = std::fs::read_to_string(bekannt_datei()).unwrap_or_default();
    // "*": everything counts as offered (previews)
    angebote.iter().filter(|a| !inst.contains(&a.id) && !bekannt.lines().any(|l| l == a.id || l == "*")).cloned().collect()
}
/// Every pack of the catalogue read counts as offered from now on.
pub fn bekannt_setzen() {
    let mut ids: Vec<String> = std::fs::read_to_string(bekannt_datei()).unwrap_or_default().lines().map(str::to_string).collect();
    for a in STORE.lock().unwrap().angebote.iter() { if !ids.contains(&a.id) { ids.push(a.id.clone()); } }
    let _ = std::fs::create_dir_all(wurzel());
    let _ = std::fs::write(bekannt_datei(), ids.join("\n"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn neue_pakete_einmal_anbieten() {
        let _g = crate::fl27::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // the data folder is one for all tests
        let vorher = std::env::var("CALCIOM_KARRIEREN").ok();
        let d = std::env::temp_dir().join(format!("calciom-neu-{}", std::process::id()));
        std::env::set_var("CALCIOM_KARRIEREN", &d);
        let a = |id: &str| super::Angebot { id: id.into(), ..Default::default() };
        let katalog = vec![a("eins"), a("zwei")];
        assert_eq!(super::neue(&katalog).len(), 2, "nothing offered before: both are new");
        super::STORE.lock().unwrap().angebote = katalog.clone();
        super::bekannt_setzen();
        assert!(super::neue(&katalog).is_empty(), "offered once, not again");
        assert_eq!(super::neue(&[a("eins"), a("drei")]).iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["drei"]);
        match vorher { Some(v) => std::env::set_var("CALCIOM_KARRIEREN", v), None => std::env::remove_var("CALCIOM_KARRIEREN") }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The neutral built-in files read without the pack: nothing real in them, and the code that reads them gets
    /// valid, empty data (Fabian 26.11.: a release without real data must run).
    #[test]
    fn neutral_ohne_paket() {
        let t: serde_json::Value = serde_json::from_str(include_str!("../assets/inhalt/pesm/core/config/scouting/trainerbank.json")).unwrap();
        assert!(t["trainer"].as_array().unwrap().is_empty());
        let v: toml::Value = toml::from_str(include_str!("../assets/vereinsfuehrung.toml")).unwrap();
        assert!(v["clubs"].as_table().unwrap().is_empty());
        let n: toml::Value = toml::from_str(include_str!("../assets/regeln/nationaltrainer.toml")).unwrap();
        assert!(n["trainer"].as_array().unwrap().iter().all(|x| x["name"].as_str() == Some("")) && n.get("pes_m").is_some());
        let p: toml::Value = toml::from_str(include_str!("../assets/regeln/pokalnamen.toml")).unwrap();
        assert!(p["pokal"].as_table().unwrap().is_empty() && p.get("gala_tag").is_some());
        assert!(include_str!("../assets/wettbewerbsnamen.json").trim() == "{}");
        // no real data in the program's own folder any more (Fabian 28.11.: only from the store)
        assert!(!std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/pakete")).exists());
    }
    /// Texts in the chosen language: <field>_<code> first, else the field itself (English); empty counts as missing.
    #[test]
    fn sprachfelder() {
        let v: serde_json::Value = serde_json::from_str(r#"{"name": "Real press", "name_de": "Echte Presse", "hinweis": "Note", "hinweis_de": " "}"#).unwrap();
        let get = |f: &str| v[f].as_str().map(str::to_string);
        assert_eq!(super::sprachfeld_in("de", get, "name"), "Echte Presse");
        assert_eq!(super::sprachfeld_in("en", get, "name"), "Real press");
        assert_eq!(super::sprachfeld_in("it", get, "name"), "Real press", "no Italian text: the English one");
        assert_eq!(super::sprachfeld_in("de", get, "hinweis"), "Note", "an empty translation counts as missing");
        assert_eq!(super::sprachfeld_in("de", get, "fehlt"), "");
    }
    #[test]
    fn pfade_nur_daten_im_paket() {
        assert!(super::pfad_ok("regeln/pokalnamen.toml") && super::pfad_ok("medienpool.json"));
        for p in ["../x.json", "/etc/passwd.txt", "a/../../b.json", "mod.lua", "x.exe", ""] { assert!(!super::pfad_ok(p), "{p}"); }
    }
    /// Store round trip with a local source: catalogue, install with checksums, a broken checksum refused, on/off, remove.
    #[test]
    fn store_von_ordnerquelle() {
        if std::env::var("CALCIOM_KARRIEREN").is_err() || std::env::var("CALCIOM_OHNE_ECHTE_DATEN").is_ok() { return; } // writes into the data folder: only a temp one; without packs nothing is read back
        let tmp = std::env::temp_dir().join(format!("calciom-store-{}", std::process::id()));
        let q = tmp.join("quelle");
        std::fs::create_dir_all(q.join("pakete/test-paket")).unwrap();
        let man = "[paket]\nid = \"test-paket\"\nname = \"Test\"\nlizenz = \"CC0\"\n";
        let daten = "{\"a\": 1}";
        std::fs::write(q.join("pakete/test-paket/calciom-paket.toml"), man).unwrap();
        std::fs::write(q.join("pakete/test-paket/test.json"), daten).unwrap();
        let eintrag = |summe: String| format!(r#"{{"name":"Q","pakete":[{{"id":"test-paket","name":"Test","lizenz":"CC0","dateien":[{{"pfad":"calciom-paket.toml","groesse":{},"sha256":"{}"}},{{"pfad":"test.json","groesse":{},"sha256":"{summe}"}}]}}]}}"#, man.len(), super::sha(man.as_bytes()), daten.len());
        let url = format!("file://{}/katalog.json", q.display());
        // a catalogue whose checksum does not match: refused, nothing installed
        std::fs::write(q.join("katalog.json"), eintrag("0".repeat(64))).unwrap();
        let a = super::katalog_lesen(&url, &super::holen(&url).unwrap()).unwrap();
        assert_eq!(a.len(), 1);
        assert!(super::installieren_jetzt(&a[0]).is_err());
        assert!(!super::wurzel().join("test-paket").exists());
        std::fs::write(q.join("katalog.json"), eintrag(super::sha(daten.as_bytes()))).unwrap();
        let a = super::katalog_lesen(&url, &super::holen(&url).unwrap()).unwrap();
        super::installieren_jetzt(&a[0]).unwrap();
        assert_eq!(super::echt("test.json").as_deref(), Some(daten));
        super::setzen("test-paket", false);
        assert!(super::echt("test.json").is_none());
        super::setzen("test-paket", true);
        // the store hint: open until seen for this version
        let _ = std::fs::remove_file(super::hinweis_datei());
        assert!(super::hinweis_offen());
        super::hinweis_gesehen();
        assert!(!super::hinweis_offen());
        super::entfernen("test-paket");
        assert!(super::echt("test.json").is_none());
        // a pack without licence or with a program file is not offered
        let schlecht = r#"{"pakete":[{"id":"x","lizenz":"","dateien":[{"pfad":"calciom-paket.toml","groesse":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}]},{"id":"y","lizenz":"CC0","dateien":[{"pfad":"calciom-paket.toml","groesse":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"},{"pfad":"a.lua","groesse":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}]}]}"#;
        assert!(super::katalog_lesen("q", schlecht.as_bytes()).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&tmp);
    }
    /// The local data repo's catalogue is complete and matches its files (run tools/katalog.py after a change there).
    #[test]
    fn mods_katalog_passt() {
        let k = super::mods_ordner().join("katalog.json");
        if !k.exists() { return; } // another computer: the data repo is not next to this one
        let a = super::katalog_lesen("q", &std::fs::read(&k).unwrap()).unwrap();
        assert!(a.len() >= 5, "the five packs, and whatever came later");
        for p in &a { for (rel, n, s) in &p.dateien {
            let d = std::fs::read(k.parent().unwrap().join("pakete").join(&p.id).join(rel)).unwrap();
            assert!(d.len() as u64 == *n && super::sha(&d) == *s, "{}/{rel}: katalog.json veraltet", p.id);
        } }
    }
}
