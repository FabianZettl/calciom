//! Data packs and the mod store (docs/intern/konzepte/MODSTORE.md; Fabian 28.11.: CalcioM ships without real data,
//! users load it themselves in Einstellungen › Pakete). A pack is a folder <data folder>/pakete/<id>/ with
//! calciom-paket.toml and data files only. Packs come from sources: the address of a katalog.json listing each pack
//! with every file's size and sha256 (the official one is the public data repo FabianZettl/calciom-mods). The official
//! packs are part of the setup (Fabian 23.12.): the start page installs them with one button and keeps them up to date.
//! Without packs, or with CALCIOM_OHNE_ECHTE_DATEN, the neutral files built into the program count.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

pub const OFFIZIELL: &str = "https://raw.githubusercontent.com/FabianZettl/calciom-mods/main/katalog.json";
const ERLAUBT: [&str; 8] = [crate::id("toml"), crate::id("json"), crate::id("png"), crate::id("dds"), crate::id("ogg"), crate::id("txt"), crate::id("csv"), crate::id("ttf")];
const GRENZE: u64 = 50 * 1024 * 1024;

/// The four groups of the official packs. A catalogue says group and duty itself (`gruppe`, `pflicht`); this list counts
/// where it does not (older catalogue) or could not be read yet.
pub const GRUPPEN: [(&str, &[&str]); 4] = [
    (crate::id("clubs"), &["echte-laufbahnen", "echte-vereinsfuehrung", "echte-sportdirektoren", "echte-trainer", "echte-vereinsgeschichte", "echte-presse", "echte-sponsoren", "echte-partnervereine"]), // roh
    (crate::id("competitions"), &["realistischer-spielplan", "echte-wertungen", "echte-wettbewerbe", "liga-regeln-gigapack"]), // roh
    (crate::id("stadiums"), &["kit-markenlogos", "stadien"]), // roh
    (crate::id("live"), &["live-quellen", "echte-saison-live", "spielerwerte-fminside"]), // roh
];
/// The group of an official pack by its id.
pub fn gruppe_von(id: &str) -> Option<usize> { GRUPPEN.iter().position(|g| g.1.contains(&id)) }

/// Goes up with every installed, removed or switched pack: a reader that keeps its data compares it and reads again.
pub static STAND: AtomicU32 = AtomicU32::new(0);

/// The official catalogue; CALCIOM_PAKETQUELLE names another one (previews and checks).
pub fn offiziell() -> String { std::env::var("CALCIOM_PAKETQUELLE").unwrap_or_else(|_| OFFIZIELL.to_string()) }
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
        // .neu-<id> and .alt-<id> are packs being installed or replaced
        for e in rd.flatten().filter(|e| !e.file_name().to_string_lossy().starts_with('.')) {
            if let Some(p) = manifest(&e.path()).filter(|p| !p.id.is_empty() && !v.iter().any(|x| x.id == p.id)) { v.push(p); }
        }
    }
    v.sort_by(|a, b| a.id.cmp(&b.id));
    v
}
/// The ids of the installed packs, switched off or not; read again only after a change (asked in every frame).
fn installierte_ids() -> Vec<String> {
    static I: Mutex<Option<(u32, PathBuf, Vec<String>)>> = Mutex::new(None);
    let (stand, w) = (STAND.load(Ordering::SeqCst), wurzel());
    let mut i = I.lock().unwrap();
    if let Some(x) = i.as_ref().filter(|x| x.0 == stand && x.1 == w) { return x.2.clone(); }
    let ids: Vec<String> = installiert().into_iter().map(|p| p.id).collect();
    *i = Some((stand, w, ids.clone()));
    ids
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
/// Every file asked for so far. Most readers keep what they read until the program ends, so a pack that brings one of
/// these files later needs a restart (NEUSTART).
static GELESEN: Mutex<std::collections::BTreeSet<String>> = Mutex::new(std::collections::BTreeSet::new());
/// The files whose readers read them again each time (or after a change of STAND).
const IMMER_NEU: [&str; 7] = ["live/", "kit/", "stadien.json", "spielplan.json", "kooperationen.json", "zweite_mannschaften.json", "werte/"]; // roh
static NEUSTART: AtomicBool = AtomicBool::new(false);
/// Whether a pack installed now only takes full effect after a restart.
pub fn neustart_noetig() -> bool { NEUSTART.load(Ordering::SeqCst) }
/// The file of a switched-on pack (path inside the pack), the first pack that has it.
pub fn datei(rel: &str) -> Option<PathBuf> {
    if std::env::var(crate::id("CALCIOM_OHNE_ECHTE_DATEN")).is_ok() || !pfad_ok(rel) { return None; }
    if !IMMER_NEU.iter().any(|x| rel.starts_with(x)) { GELESEN.lock().unwrap().insert(rel.to_string()); }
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
    match std::fs::read_to_string(quellen_datei()) { Ok(t) => t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect(), Err(_) => vec![offiziell()] }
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
pub struct Angebot { pub quelle: String, pub quelle_name: String, pub id: String, pub name: String, pub version: String, pub lizenz: String, pub beschreibung: String, pub hinweis: String, pub calciom: String, pub gruppe: String, pub pflicht: Option<bool>, pub groesse: u64, pub dateien: Vec<(String, u64, String)> }
impl Angebot {
    pub fn offiziell(&self) -> bool { self.quelle == offiziell() }
    /// Part of the setup: an official pack the catalogue marks so, or (without the mark) one of GRUPPEN. Never a foreign one.
    fn ist_pflicht(&self) -> bool { self.offiziell() && self.pflicht.unwrap_or_else(|| gruppe_von(&self.id).is_some()) }
    /// The group an official pack is shown in.
    pub fn gruppe(&self) -> Option<usize> {
        if !self.offiziell() { return None; }
        GRUPPEN.iter().position(|g| g.0 == self.gruppe).or_else(|| gruppe_von(&self.id)).or(self.ist_pflicht().then_some(0))
    }
    /// The oldest CalcioM the pack works with, when this one is older (`calciom = ">=2.1"`).
    pub fn braucht_neuer(&self) -> Option<&str> {
        let min = self.calciom.trim_start_matches(['>', '=', ' ']);
        crate::update::neuer(min, env!("CARGO_PKG_VERSION")).then_some(min)
    }
}

/// What the packs are doing. Pruefen: looking for updates at the start; Fehler and Fertig: how the setup ended.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { Ruhe, Pruefen, Laden, Fehler, Fertig }
/// Who asked for a download: the setup on the start page, the updates at the start, a button in the settings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Art { Einrichten, Update, Einzeln }
/// One pack of a running download: bytes there, bytes in all.
#[derive(Clone, Debug)]
pub struct Fort { pub gruppe: Option<usize>, pub fertig: u64, pub gesamt: u64 }
pub struct Store { pub laedt: bool, pub geladen: bool, pub angebote: Vec<Angebot>, pub fehler: Vec<String>, pub gerade: Option<String>, pub phase: Phase, pub art: Art, pub fort: Vec<Fort>, pub defekt: Vec<String>, seit: Option<std::time::Instant> }
pub static STORE: Mutex<Store> = Mutex::new(Store { laedt: false, geladen: false, angebote: vec![], fehler: vec![], gerade: None, phase: Phase::Ruhe, art: Art::Einzeln, fort: vec![], defekt: vec![], seit: None });

/// Why a pack was not loaded.
#[derive(Clone, PartialEq, Debug)]
pub enum Fehler { KeinCurl, Platte, Netz, Server(String), Pruefsumme(String), Version(String), Datei(String), Abbruch }
impl Fehler {
    pub fn text(&self) -> String {
        match self {
            Fehler::KeinCurl => crate::inhalt::t("ui.pakete.fehler.curl").into(),
            Fehler::Platte => crate::tf!("ui.pakete.fehler.platte", wurzel().display()),
            Fehler::Netz => crate::inhalt::t("ui.pakete.fehler.netz").into(),
            Fehler::Server(x) => crate::tf!("ui.pakete.fehler.server", x),
            Fehler::Pruefsumme(x) => crate::tf!("ui.pakete.fehler_pruefsumme", x),
            Fehler::Version(x) => crate::tf!("ui.pakete.fehler.version", x),
            Fehler::Datei(x) => crate::tf!("ui.pakete.fehler.datei", x),
            Fehler::Abbruch => String::new(),
        }
    }
    /// The next pack would fail the same way.
    fn alles_zu_ende(&self) -> bool { matches!(self, Fehler::KeinCurl | Fehler::Platte | Fehler::Netz | Fehler::Abbruch) }
}
impl From<std::io::Error> for Fehler {
    fn from(e: std::io::Error) -> Fehler { if matches!(e.kind(), std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded) { Fehler::Platte } else { Fehler::Datei(e.to_string()) } }
}

/// Set by "continue without updating": the running download stops, nothing half done is swapped in.
static ABBRUCH: AtomicBool = AtomicBool::new(false);
/// Runs curl for one address, at most `sek` seconds: into `ziel`, or into the returned bytes. `fort` hears the bytes so far.
fn curl(url: &str, sek: u64, ziel: Option<&Path>, fort: &dyn Fn(u64)) -> Result<Vec<u8>, Fehler> {
    // some curls of Windows 10 know no --compressed (exit code 2): the second try goes without
    for gepackt in [true, false] {
        let mut c = std::process::Command::new(crate::id("curl"));
        c.args(["-sfL", "--connect-timeout", "10", "--speed-limit", "500", "--speed-time", "20", "-m", &sek.to_string(), "-H", "User-Agent: calciom"]); // roh
        if gepackt { c.arg("--compressed"); } // roh
        if let Some(z) = ziel { c.arg("-o").arg(z); } // roh
        c.arg(url).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).stdout(if ziel.is_some() { std::process::Stdio::null() } else { std::process::Stdio::piped() });
        let mut k = crate::fl27::still(&mut c).spawn().map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { Fehler::KeinCurl } else { Fehler::Datei(e.to_string()) })?;
        let (code, aus) = if let Some(z) = ziel {
            let s = loop {
                if let Some(s) = k.try_wait()? { break s; }
                if ABBRUCH.load(Ordering::SeqCst) { let _ = k.kill(); let _ = k.wait(); return Err(Fehler::Abbruch); }
                fort(std::fs::metadata(z).map_or(0, |m| m.len()));
                std::thread::sleep(std::time::Duration::from_millis(10));
            };
            (s.code(), vec![])
        } else { let o = k.wait_with_output()?; (o.status.code(), o.stdout) };
        match code {
            Some(0) => return Ok(aus),
            Some(2) if gepackt => continue,
            // 22: the site answered with an HTTP error; 37: a file:// source without that file
            Some(22 | 37) => return Err(Fehler::Server(url.rsplit('/').next().unwrap_or(url).to_string())),
            // 23: curl could not write; what a write of our own says about it, else the disk is too full for this file
            Some(23) => { if let Some(z) = ziel { std::fs::write(z, [0u8; 65536])?; } return Err(Fehler::Platte); }
            _ => return Err(Fehler::Netz),
        }
    }
    Err(Fehler::Netz)
}
pub(crate) fn holen(url: &str) -> Result<Vec<u8>, String> { curl(url, 30, None, &|_| {}).map_err(|e| if e == Fehler::KeinCurl { e.text() } else { crate::tf!("ui.pakete.fehler_laden", url) }) }
/// The same; the error says whether the site was not reached at all (true: no connection, no answer in time) or
/// answered with an error (false: a page it does not have).
pub(crate) fn holen_still(url: &str) -> Result<Vec<u8>, bool> { curl(url, 30, None, &|_| {}).map_err(|e| !matches!(e, Fehler::Server(_))) }
/// Up to three tries with a short pause, for what a second try can mend.
fn versuche<T>(f: impl Fn() -> Result<T, Fehler>) -> Result<T, Fehler> {
    let mut n = 0;
    loop {
        n += 1;
        match f() { Err(Fehler::Netz | Fehler::Server(_) | Fehler::Pruefsumme(_)) if n < 3 && !ABBRUCH.load(Ordering::SeqCst) => std::thread::sleep(std::time::Duration::from_millis(if cfg!(test) { 5 } else { 1000 * n })), r => return r }
    }
}
fn katalog_lesen(quelle: &str, daten: &[u8]) -> Result<Vec<Angebot>, String> {
    let v: serde_json::Value = serde_json::from_slice(daten).map_err(|e| format!("{quelle}: {e}"))?;
    let s = |x: &serde_json::Value, k: &str| sprachfeld(|f| x[f].as_str().map(str::to_string), k);
    let mut aus = vec![];
    for p in v[crate::id("pakete")].as_array().into_iter().flatten() {
        let dateien: Vec<(String, u64, String)> = p[crate::id("dateien")].as_array().into_iter().flatten().map(|d| (s(d, "pfad"), d[crate::id("groesse")].as_u64().unwrap_or(0), s(d, "sha256"))).collect(); // roh
        let a = Angebot { quelle: quelle.to_string(), quelle_name: s(&v, "name"), id: s(p, "id"), name: s(p, "name"), version: s(p, "version"), lizenz: s(p, "lizenz"), beschreibung: s(p, "beschreibung"), hinweis: s(p, "hinweis"), calciom: s(p, "calciom"), gruppe: s(p, "gruppe"), pflicht: p["pflicht"].as_bool(), groesse: dateien.iter().map(|d| d.1).sum(), dateien }; // roh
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
        let defekt = defekte(&angebote, &installiert());
        let mut s = STORE.lock().unwrap();
        (s.angebote, s.fehler, s.defekt, s.laedt, s.geladen) = (angebote, fehler, defekt, false, true);
    });
}
/// The offer for a pack: the official one before a foreign one with the same id.
pub fn angebot<'a>(angebote: &'a [Angebot], id: &str) -> Option<&'a Angebot> { angebote.iter().filter(|a| a.id == id).min_by_key(|a| !a.offiziell()) }
/// The offers newer than the installed packs, as far as this CalcioM can use them (never for the local data repo).
pub fn updates(angebote: &[Angebot], inst: &[Paket]) -> Vec<Angebot> {
    inst.iter().filter(|i| i.ordner.starts_with(wurzel())).filter_map(|i| angebot(angebote, &i.id).filter(|a| crate::update::neuer(&a.version, &i.version) && a.braucht_neuer().is_none())).cloned().collect()
}
/// Installed packs of the catalogue's version with a missing or changed file.
fn defekte(angebote: &[Angebot], inst: &[Paket]) -> Vec<String> {
    inst.iter().filter(|i| angebot(angebote, &i.id).is_some_and(|a| a.version == i.version && !a.dateien.iter().all(|d| passt(&i.ordner.join(&d.0), d)))).map(|i| i.id.clone()).collect()
}
/// The packs of the setup that are not installed (switched off counts as installed). Before the catalogue is read: by GRUPPEN.
fn fehlt_in(angebote: &[Angebot], inst: &[String]) -> Vec<String> {
    let mut v: Vec<String> = if angebote.iter().any(|a| a.offiziell()) { angebote.iter().filter(|a| a.ist_pflicht() && a.braucht_neuer().is_none()).map(|a| a.id.clone()).collect() }
        else { GRUPPEN.iter().flat_map(|g| g.1).map(|x| x.to_string()).collect() };
    v.retain(|x| !inst.contains(x));
    v
}
pub fn pflicht_fehlt() -> Vec<String> { let i = installierte_ids(); fehlt_in(&STORE.lock().unwrap().angebote, &i) }

fn sha(d: &[u8]) -> String { use sha2::{Digest, Sha256}; Sha256::digest(d).iter().map(|b| format!("{b:02x}")).collect() }
/// The file is there as the catalogue lists it.
fn passt(f: &Path, d: &(String, u64, String)) -> bool { std::fs::metadata(f).is_ok_and(|m| m.len() == d.1) && std::fs::read(f).is_ok_and(|b| sha(&b) == d.2) }
/// Renames a folder; on Windows a virus scanner may hold a fresh file for a moment, so it tries for two seconds.
fn umbenennen(von: &Path, nach: &Path) -> std::io::Result<()> {
    let mut n = 0;
    loop { n += 1; match std::fs::rename(von, nach) { Err(e) if n < 10 && cfg!(windows) && e.kind() != std::io::ErrorKind::NotFound => std::thread::sleep(std::time::Duration::from_millis(200)), r => return r } }
}
/// Puts the finished folder in the pack's place; the old one goes only after that, and comes back when it fails.
fn tauschen(neu: &Path, da: &Path, alt: &Path) -> std::io::Result<()> {
    let war = da.exists();
    if war { let _ = std::fs::remove_dir_all(alt); umbenennen(da, alt)?; }
    if let Err(e) = umbenennen(neu, da) { if war { let _ = umbenennen(alt, da); } return Err(e); }
    let _ = std::fs::remove_dir_all(alt);
    Ok(())
}
/// A swap the program did not live to finish: the old pack comes back where the new one is missing.
fn aufraeumen() {
    for e in std::fs::read_dir(wurzel()).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Some(id) = name.strip_prefix(".alt-") else { continue }; // roh
        let da = wurzel().join(id);
        if da.exists() { let _ = std::fs::remove_dir_all(e.path()); } else { let _ = umbenennen(&e.path(), &da); }
    }
}
/// Downloads a pack file by file into .neu-<id>, checks size and checksum, and only then replaces the old one. Checked
/// files stay in .neu-<id> when it stops, so the next try goes on there; unchanged files come from the installed pack.
pub fn installieren_jetzt(a: &Angebot, fort: &dyn Fn(u64)) -> Result<(), Fehler> {
    if let Some(v) = a.braucht_neuer() { return Err(Fehler::Version(v.to_string())); }
    let basis = a.quelle.rsplit_once('/').map(|x| x.0).unwrap_or(&a.quelle);
    let (neu, da, alt) = (wurzel().join(format!(".neu-{}", a.id)), wurzel().join(&a.id), wurzel().join(format!(".alt-{}", a.id)));
    let mut fertig = 0;
    for d in &a.dateien {
        let ziel = neu.join(&d.0);
        if !passt(&ziel, d) {
            std::fs::create_dir_all(ziel.parent().unwrap())?;
            if passt(&da.join(&d.0), d) { std::fs::copy(da.join(&d.0), &ziel)?; } else {
                // the partial file has its own name: only checked files carry the right one
                let mut teil = ziel.clone().into_os_string();
                teil.push(".teil"); // roh
                let teil = PathBuf::from(teil);
                let r = versuche(|| {
                    // 20 KB/s is slow enough for every connection that works at all
                    curl(&format!("{basis}/{}/{}/{}", crate::id("pakete"), a.id, d.0), 30 + d.1 / 20_000, Some(&teil), &|n| fort(fertig + n.min(d.1)))?;
                    if passt(&teil, d) { Ok(()) } else { Err(Fehler::Pruefsumme(d.0.clone())) }
                });
                if let Err(e) = r { let _ = std::fs::remove_file(&teil); return Err(e); }
                umbenennen(&teil, &ziel)?;
            }
        }
        fertig += d.1;
        fort(fertig);
    }
    // left over from an attempt at an older version
    let soll: Vec<PathBuf> = a.dateien.iter().map(|d| neu.join(&d.0)).collect();
    let mut ordner = vec![neu.clone()];
    while let Some(o) = ordner.pop() { for e in std::fs::read_dir(&o)?.flatten() { let p = e.path(); if p.is_dir() { ordner.push(p); } else if !soll.contains(&p) { std::fs::remove_file(&p)?; } } }
    if ABBRUCH.load(Ordering::SeqCst) { return Err(Fehler::Abbruch); }
    tauschen(&neu, &da, &alt)?;
    if a.dateien.iter().any(|d| GELESEN.lock().unwrap().contains(&d.0)) { NEUSTART.store(true, Ordering::SeqCst); }
    STAND.fetch_add(1, Ordering::SeqCst);
    Ok(())
}
/// Installs packs one after the other; STORE shows how far it is and how it ended.
fn laden(art: Art, liste: &[Angebot]) {
    ABBRUCH.store(false, Ordering::SeqCst);
    { let mut s = STORE.lock().unwrap(); s.fort = liste.iter().map(|a| Fort { gruppe: a.gruppe(), fertig: 0, gesamt: a.groesse }).collect(); (s.phase, s.art) = (Phase::Laden, art); }
    let mut fehler = vec![];
    for (i, a) in liste.iter().enumerate() {
        STORE.lock().unwrap().gerade = Some(a.name.clone());
        match installieren_jetzt(a, &|n| STORE.lock().unwrap().fort[i].fertig = n) {
            Ok(()) => STORE.lock().unwrap().defekt.retain(|x| x != &a.id),
            Err(e) => {
                crate::fl27::log(&format!("Paket {}: {e:?}", a.id)); // roh
                if e != Fehler::Abbruch { fehler.push(if e.alles_zu_ende() { e.text() } else { format!("{}: {}", a.name, e.text()) }); }
                if e.alles_zu_ende() { break; }
            }
        }
    }
    let mut s = STORE.lock().unwrap();
    s.gerade = None;
    s.phase = match art {
        Art::Einrichten if !fehler.is_empty() => Phase::Fehler,
        Art::Einrichten => Phase::Fertig,
        Art::Update if neustart_noetig() => Phase::Fertig, // the start page asks for the restart
        _ => Phase::Ruhe,
    };
    // an update that failed changes nothing: the installed pack goes on, the log has the reason
    if art != Art::Update { s.fehler = fehler; }
}
/// Takes the store for a download; false while another one runs.
fn belegen(art: Art) -> bool {
    let mut s = STORE.lock().unwrap();
    if s.phase == Phase::Laden { return false; }
    (s.phase, s.art, s.gerade) = (Phase::Laden, art, None);
    s.fehler.clear();
    s.fort.clear();
    true
}
/// Installs the given packs in the background (the buttons in the settings).
pub fn installieren(liste: Vec<Angebot>) { if belegen(Art::Einzeln) { std::thread::spawn(move || laden(Art::Einzeln, &liste)); } }
/// The offers of every source, the official one always among them; Err when that one could not be read.
fn angebote_holen(sek: u64) -> Result<Vec<Angebot>, Fehler> {
    let off = offiziell();
    let mut v = katalog_lesen(&off, &curl(&off, sek, None, &|_| {})?).map_err(Fehler::Server)?;
    for q in quellen().iter().filter(|q| **q != off) { if let Ok(a) = holen(q).and_then(|d| katalog_lesen(q, &d)) { v.extend(a); } }
    Ok(v)
}
/// The setup's button: installs every pack of the setup that is missing, and updates the others.
pub fn einrichten() {
    if !belegen(Art::Einrichten) { return; }
    WEITER.store(false, Ordering::SeqCst);
    std::thread::spawn(|| match versuche(|| angebote_holen(30)) {
        Ok(angebote) => {
            let inst = installiert();
            let fehlt = fehlt_in(&angebote, &inst.iter().map(|i| i.id.clone()).collect::<Vec<_>>());
            let mut liste: Vec<Angebot> = fehlt.iter().filter_map(|id| angebot(&angebote, id)).cloned().collect();
            liste.extend(updates(&angebote, &inst));
            liste.sort_by_key(|a| a.gruppe()); // one group after the other, the biggest file last
            STORE.lock().unwrap().angebote = angebote;
            laden(Art::Einrichten, &liste);
        }
        Err(e) => { crate::fl27::log(&format!("Paketliste: {e:?}")); let mut s = STORE.lock().unwrap(); s.fehler = vec![e.text()]; s.phase = Phase::Fehler; } // roh
    });
}
/// "Continue anyway" after a failed setup: only until CalcioM is started again.
static WEITER: AtomicBool = AtomicBool::new(false);
pub fn trotzdem_weiter() { WEITER.store(true, Ordering::SeqCst); fertig_gesehen(); }
pub fn fertig_gesehen() { let mut s = STORE.lock().unwrap(); if matches!(s.phase, Phase::Fehler | Phase::Fertig) { s.phase = Phase::Ruhe; s.fehler.clear(); } }
/// Whether the start page shows the setup instead of the new career.
pub fn einrichtung_offen() -> bool {
    if wartet() || matches!(STORE.lock().unwrap().phase, Phase::Fehler | Phase::Fertig) { return true; }
    !WEITER.load(Ordering::SeqCst) && !pflicht_fehlt().is_empty()
}
/// How long the start waits for the look at the catalogue (the start picture takes most of it).
const PRUEFEN_MAX: f32 = 4.0;
/// Whether a saved career has to wait: packs are being replaced, or the look for updates is still on.
pub fn wartet() -> bool {
    let mut s = STORE.lock().unwrap();
    if s.phase == Phase::Pruefen && s.seit.is_none_or(|t| t.elapsed().as_secs_f32() > PRUEFEN_MAX) { s.phase = Phase::Ruhe; }
    matches!(s.phase, Phase::Pruefen | Phase::Laden)
}
pub fn abbrechen() { ABBRUCH.store(true, Ordering::SeqCst); }
/// At the program's start: finishes an interrupted swap and looks for updates of the installed packs. They load before a
/// career opens; without a connection, or when the catalogue takes too long, everything goes on with the packs there are.
pub fn beim_start() {
    aufraeumen();
    { let mut s = STORE.lock().unwrap(); (s.phase, s.seit) = (Phase::Pruefen, Some(std::time::Instant::now())); }
    std::thread::spawn(|| {
        let r = angebote_holen(8);
        let mut liste = vec![];
        {
            let inst = installiert();
            let mut s = STORE.lock().unwrap();
            if let Ok(a) = r { liste = updates(&a, &inst); s.angebote = a; }
            // too late, or the setup has begun: the updates wait for the next start
            if s.phase != Phase::Pruefen { return; }
            // with packs missing the setup's button does both
            let ids: Vec<String> = inst.into_iter().map(|i| i.id).collect();
            if liste.is_empty() || !fehlt_in(&s.angebote, &ids).is_empty() { s.phase = Phase::Ruhe; return; }
            s.phase = Phase::Laden;
        }
        laden(Art::Update, &liste);
    });
}
/// Removes an installed pack from the data folder (never the local data repo).
pub fn entfernen(id: &str) { if !id.is_empty() && !id.contains(['/', '\\', '.']) { let _ = std::fs::remove_dir_all(wurzel().join(id)); STAND.fetch_add(1, Ordering::SeqCst); } }

#[cfg(test)]
mod tests {
    use super::*;
    /// A data folder and an official source of their own for one test; the lock keeps the other users of the folder out.
    struct Probe { ordner: std::path::PathBuf, vorher: Option<String>, _g: std::sync::MutexGuard<'static, ()> }
    impl Probe {
        fn neu(name: &str) -> Probe {
            let _g = crate::fl27::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let ordner = std::env::temp_dir().join(format!("calciom-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&ordner);
            std::fs::create_dir_all(ordner.join("quelle/pakete")).unwrap();
            let vorher = std::env::var("CALCIOM_KARRIEREN").ok();
            std::env::set_var("CALCIOM_KARRIEREN", ordner.join("daten"));
            std::env::set_var("CALCIOM_PAKETQUELLE", format!("file://{}/quelle/katalog.json", ordner.display()));
            ABBRUCH.store(false, Ordering::SeqCst);
            WEITER.store(false, Ordering::SeqCst);
            Probe { ordner, vorher, _g }
        }
        fn quelldatei(&self, id: &str, rel: &str) -> PathBuf { self.ordner.join("quelle/pakete").join(id).join(rel) }
        /// Writes the source: per pack id, version, further fields of the catalogue and its files; the manifest comes last.
        fn quelle(&self, pakete: &[(&str, &str, &str, &[(&str, &str)])]) -> Vec<Angebot> {
            let mut k = vec![];
            for (id, version, felder, dateien) in pakete {
                let man = format!("[paket]\nid = \"{id}\"\nname = \"{id}\"\nversion = \"{version}\"\nlizenz = \"CC0\"\n");
                let d: Vec<String> = dateien.iter().copied().chain([("calciom-paket.toml", man.as_str())]).map(|(rel, text)| {
                    let z = self.quelldatei(id, rel);
                    std::fs::create_dir_all(z.parent().unwrap()).unwrap();
                    std::fs::write(z, text).unwrap();
                    format!(r#"{{"pfad":"{rel}","groesse":{},"sha256":"{}"}}"#, text.len(), sha(text.as_bytes()))
                }).collect();
                k.push(format!(r#"{{"id":"{id}","name":"{id}","version":"{version}","lizenz":"CC0"{felder},"dateien":[{}]}}"#, d.join(",")));
            }
            let text = format!(r#"{{"name":"Q","pakete":[{}]}}"#, k.join(","));
            std::fs::write(self.ordner.join("quelle/katalog.json"), &text).unwrap();
            katalog_lesen(&offiziell(), text.as_bytes()).unwrap()
        }
        fn version(&self, id: &str) -> Option<String> { manifest(&wurzel().join(id)).map(|p| p.version) }
    }
    impl Drop for Probe {
        fn drop(&mut self) {
            match &self.vorher { Some(v) => std::env::set_var("CALCIOM_KARRIEREN", v), None => std::env::remove_var("CALCIOM_KARRIEREN") }
            std::env::remove_var("CALCIOM_PAKETQUELLE");
            let mut s = STORE.lock().unwrap();
            (s.phase, s.angebote, s.fehler, s.geladen) = (Phase::Ruhe, vec![], vec![], false);
            drop(s);
            NEUSTART.store(false, Ordering::SeqCst);
            ABBRUCH.store(false, Ordering::SeqCst);
            let _ = std::fs::remove_dir_all(&self.ordner);
        }
    }
    fn warten(fertig: impl Fn(Phase) -> bool) -> Phase {
        for _ in 0..1000 { let p = STORE.lock().unwrap().phase; if fertig(p) { return p; } std::thread::sleep(std::time::Duration::from_millis(10)); }
        panic!("the download does not end: {:?}", STORE.lock().unwrap().phase);
    }
    fn ids(v: &[&str]) -> Vec<String> { v.iter().map(|x| x.to_string()).collect() }

    /// Group and duty from the catalogue; without its fields from the built-in list; a foreign source has no duty.
    #[test]
    fn gruppen_und_pflicht() {
        let p = Probe::neu("gruppen");
        assert_eq!(fehlt_in(&[], &[]).len(), 17, "no catalogue yet: the built-in list");
        assert_eq!(fehlt_in(&[], &ids(&["stadien", "echte-presse"])).len(), 15);
        // the catalogue online before the fields came
        let alt = p.quelle(&[("stadien", "1.0.1", "", &[]), ("live-quellen", "1.1.0", "", &[]), ("zugabe", "1.0.0", "", &[])]);
        assert_eq!(alt.iter().map(|a| a.gruppe()).collect::<Vec<_>>(), [Some(2), Some(3), None]);
        assert_eq!(fehlt_in(&alt, &[]), ids(&["stadien", "live-quellen"]));
        // with the fields: they decide, also for a pack this CalcioM does not know and one it takes for granted
        let neu = p.quelle(&[("stadien", "1.0.2", r#","gruppe":"stadiums","pflicht":false"#, &[]), ("ganz-neu", "1.0.0", r#","gruppe":"competitions","pflicht":true"#, &[]),
            ("zukunft", "1.0.0", r#","gruppe":"live","pflicht":true,"calciom":">=99.0""#, &[]), ("andere", "1.0.0", r#","gruppe":"unbekannt","pflicht":true"#, &[])]);
        assert_eq!(fehlt_in(&neu, &[]), ids(&["ganz-neu", "andere"]), "one for a newer CalcioM holds nobody up");
        assert_eq!((neu[1].gruppe(), neu[3].gruppe()), (Some(1), Some(0)), "an unknown group still shows the pack");
        // the same catalogue from a foreign address
        let fremd: Vec<Angebot> = neu.iter().cloned().map(|a| Angebot { quelle: "https://example.org/katalog.json".into(), ..a }).collect();
        assert!(fremd.iter().all(|a| !a.ist_pflicht() && a.gruppe().is_none()));
        assert_eq!(fehlt_in(&fremd, &[]).len(), 17, "a foreign catalogue says nothing about the setup");
        // the official offer comes first, whatever version a foreign one claims
        let beide: Vec<Angebot> = fremd.into_iter().map(|a| Angebot { version: "9.9.9".into(), ..a }).chain(neu).collect();
        assert_eq!(angebot(&beide, "stadien").unwrap().version, "1.0.2");
    }
    #[test]
    fn mindestversion() {
        let p = Probe::neu("mindestversion");
        for (min, zu_neu) in [("", false), (">=0.7", false), (concat!(">=", env!("CARGO_PKG_VERSION")), false), (">= 99.1", true)] {
            assert_eq!(Angebot { calciom: min.into(), ..Default::default() }.braucht_neuer().is_some(), zu_neu, "{min}");
        }
        let a = p.quelle(&[("zukunft", "1.0.0", r#","calciom":">=99.0""#, &[])]);
        assert_eq!(installieren_jetzt(&a[0], &|_| {}), Err(Fehler::Version("99.0".into())));
        assert!(!wurzel().join("zukunft").exists());
    }
    #[test]
    fn dreimal_versuchen() {
        let n = std::cell::Cell::new(0);
        let mal = |gut: i32, e: Fehler| { n.set(0); versuche(|| { n.set(n.get() + 1); if n.get() >= gut { Ok(()) } else { Err(e.clone()) } }) };
        let _p = Probe::neu("versuche");
        assert_eq!((mal(3, Fehler::Netz), n.get()), (Ok(()), 3));
        assert_eq!((mal(9, Fehler::Pruefsumme("x".into())), n.get()), (Err(Fehler::Pruefsumme("x".into())), 3));
        assert_eq!((mal(9, Fehler::Platte), n.get()), (Err(Fehler::Platte), 1), "a full disk does not get better by trying again");
    }
    /// It stops half way: the installed pack stays, checked files stay in .neu-<id>, and the next try loads only the rest.
    #[test]
    fn abbruch_und_fortsetzen() {
        let p = Probe::neu("fortsetzen");
        let a = p.quelle(&[("stadien", "1.0.0", "", &[("a.json", "alt"), ("gleich.json", "gleich")])]);
        installieren_jetzt(&a[0], &|_| {}).unwrap();
        let b = p.quelle(&[("stadien", "1.0.1", "", &[("a.json", "neu"), ("gleich.json", "gleich"), ("b/b.json", "auch neu")])]);
        std::fs::remove_file(p.quelldatei("stadien", "b/b.json")).unwrap();
        assert_eq!(installieren_jetzt(&b[0], &|_| {}), Err(Fehler::Server("b.json".into())));
        assert_eq!((p.version("stadien").as_deref(), std::fs::read_to_string(wurzel().join("stadien/a.json")).unwrap().as_str()), (Some("1.0.0"), "alt"));
        assert!(wurzel().join(".neu-stadien/a.json").is_file() && !wurzel().join(".neu-stadien/b/b.json.teil").exists());
        assert_eq!(installiert().iter().filter(|x| x.id == "stadien" && x.ordner.starts_with(wurzel())).count(), 1, "the half pack is not listed");
        // a broken file in there is loaded again, a good one and the unchanged one are not (their source is gone)
        p.quelle(&[("stadien", "1.0.1", "", &[("a.json", "neu"), ("gleich.json", "gleich"), ("b/b.json", "auch neu")])]);
        std::fs::write(wurzel().join(".neu-stadien/b/b.json"), "kaputt").unwrap();
        std::fs::write(wurzel().join(".neu-stadien/uebrig.json"), "").unwrap();
        for f in ["a.json", "gleich.json"] { std::fs::remove_file(p.quelldatei("stadien", f)).unwrap(); }
        // stopped by hand after the last file: nothing is swapped
        ABBRUCH.store(true, Ordering::SeqCst);
        assert_eq!(installieren_jetzt(&b[0], &|_| {}), Err(Fehler::Abbruch));
        assert_eq!(p.version("stadien").as_deref(), Some("1.0.0"));
        ABBRUCH.store(false, Ordering::SeqCst);
        let weit = std::cell::Cell::new(0);
        installieren_jetzt(&b[0], &|n| weit.set(n)).unwrap();
        assert_eq!((p.version("stadien").as_deref(), weit.get()), (Some("1.0.1"), b[0].groesse));
        assert_eq!(std::fs::read_to_string(wurzel().join("stadien/b/b.json")).unwrap(), "auch neu");
        assert!(!wurzel().join("stadien/uebrig.json").exists() && !wurzel().join(".neu-stadien").exists() && !wurzel().join(".alt-stadien").exists());
    }
    /// The old pack goes only once the new one is in its place, also when the program ends in between.
    #[test]
    fn tausch_verliert_nichts() {
        let p = Probe::neu("tausch");
        let a = p.quelle(&[("stadien", "1.0.0", "", &[])]);
        installieren_jetzt(&a[0], &|_| {}).unwrap();
        let (da, alt) = (wurzel().join("stadien"), wurzel().join(".alt-stadien"));
        assert!(tauschen(&wurzel().join(".neu-stadien"), &da, &alt).is_err(), "there is no new one");
        assert_eq!(p.version("stadien").as_deref(), Some("1.0.0"));
        std::fs::rename(&da, &alt).unwrap();
        aufraeumen();
        assert!(p.version("stadien").is_some() && !alt.exists());
        std::fs::create_dir_all(&alt).unwrap();
        aufraeumen();
        assert!(p.version("stadien").is_some() && !alt.exists(), "left over after a finished swap");
    }
    /// The start page's way: nothing there, a failure with a pack left, trying again, "continue anyway", then an update
    /// at the next start, with a pack that stays switched off.
    #[test]
    fn einrichtung_und_update_am_start() {
        if std::env::var("CALCIOM_OHNE_ECHTE_DATEN").is_ok() { return; }
        let p = Probe::neu("einrichtung");
        let pflicht = r#","gruppe":"live","pflicht":true"#;
        let (eins, zwei): (&[(&str, &str)], &[(&str, &str)]) = (&[("live/probe.json", "1")], &[("probe-einmal.json", "2")]);
        p.quelle(&[("probe-eins", "1.0.0", pflicht, eins), ("probe-zwei", "1.0.0", pflicht, zwei)]);
        std::fs::remove_file(p.quelldatei("probe-zwei", "probe-einmal.json")).unwrap();
        einrichten();
        assert_eq!(warten(|p| p != Phase::Laden), Phase::Fehler);
        assert!(p.version("probe-eins").is_some() && p.version("probe-zwei").is_none());
        assert_eq!((pflicht_fehlt(), STORE.lock().unwrap().fehler.len()), (ids(&["probe-zwei"]), 1));
        assert!(einrichtung_offen() && !wartet(), "saved careers open again");
        trotzdem_weiter();
        assert!(!einrichtung_offen(), "for this start");
        // again: a file nobody could read yet needs no restart
        p.quelle(&[("probe-eins", "1.0.0", pflicht, eins), ("probe-zwei", "1.0.0", pflicht, zwei)]);
        einrichten();
        assert_eq!(warten(|p| p != Phase::Laden), Phase::Fertig);
        assert!(einrichtung_offen() && !neustart_noetig() && pflicht_fehlt().is_empty());
        fertig_gesehen();
        assert!(!einrichtung_offen());
        // the next start: a new version of one pack, which is switched off
        setzen("probe-zwei", false);
        assert!(pflicht_fehlt().is_empty(), "switched off counts as installed");
        p.quelle(&[("probe-eins", "1.0.0", pflicht, eins), ("probe-zwei", "1.0.1", pflicht, &[("probe-einmal.json", "3")])]);
        beim_start();
        assert_eq!(warten(|p| !matches!(p, Phase::Pruefen | Phase::Laden)), Phase::Ruhe);
        assert_eq!(p.version("probe-zwei").as_deref(), Some("1.0.1"));
        assert!(!an("probe-zwei") && echt("probe-einmal.json").is_none());
        // read by the program before: the update asks for a restart; a file read anew each time does not
        assert!(echt("live/probe.json").is_some());
        p.quelle(&[("probe-eins", "1.0.1", pflicht, &[("live/probe.json", "4")]), ("probe-zwei", "1.0.1", pflicht, &[("probe-einmal.json", "3")])]);
        beim_start();
        assert_eq!(warten(|p| !matches!(p, Phase::Pruefen | Phase::Laden)), Phase::Ruhe);
        assert_eq!(echt("live/probe.json").as_deref(), Some("4"));
        p.quelle(&[("probe-eins", "1.0.1", pflicht, &[("live/probe.json", "4")]), ("probe-zwei", "1.0.2", pflicht, &[("probe-einmal.json", "5")])]);
        beim_start();
        assert_eq!(warten(|p| !matches!(p, Phase::Pruefen | Phase::Laden)), Phase::Fertig);
        assert!(neustart_noetig());
        fertig_gesehen();
        // a damaged pack is found, no source at all changes nothing
        let a = p.quelle(&[("probe-eins", "1.0.1", pflicht, &[("live/probe.json", "4")])]);
        std::fs::write(wurzel().join("probe-eins/live/probe.json"), "9").unwrap();
        assert_eq!(defekte(&a, &installiert()), ids(&["probe-eins"]));
        std::fs::remove_file(p.ordner.join("quelle/katalog.json")).unwrap();
        beim_start();
        assert_eq!(warten(|p| p != Phase::Pruefen), Phase::Ruhe);
        assert!(installiert().iter().any(|i| i.id == "probe-eins"));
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
        let _g = crate::fl27::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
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
        assert!(super::installieren_jetzt(&a[0], &|_| {}).is_err());
        assert!(!super::wurzel().join("test-paket").exists());
        std::fs::write(q.join("katalog.json"), eintrag(super::sha(daten.as_bytes()))).unwrap();
        let a = super::katalog_lesen(&url, &super::holen(&url).unwrap()).unwrap();
        super::installieren_jetzt(&a[0], &|_| {}).unwrap();
        assert_eq!(super::echt("test.json").as_deref(), Some(daten));
        super::setzen("test-paket", false);
        assert!(super::echt("test.json").is_none());
        super::setzen("test-paket", true);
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
        // all packs of the setup are there, in the group this CalcioM would put them in too
        for (g, (name, ids)) in GRUPPEN.iter().enumerate() { for id in *ids {
            let x = a.iter().find(|x| x.id == *id).unwrap_or_else(|| panic!("{id} fehlt"));
            assert!(x.gruppe.is_empty() || x.gruppe == *name && x.pflicht == Some(true), "{id}: {g} {} {:?}", x.gruppe, x.pflicht);
            assert!(x.braucht_neuer().is_none(), "{id}: {}", x.calciom);
        } }
        for p in &a { for (rel, n, s) in &p.dateien {
            let d = std::fs::read(k.parent().unwrap().join("pakete").join(&p.id).join(rel)).unwrap();
            assert!(d.len() as u64 == *n && super::sha(&d) == *s, "{}/{rel}: katalog.json veraltet", p.id);
        } }
    }
}
