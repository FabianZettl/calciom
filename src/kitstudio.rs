//! KIT (dcMario83, 11.2026): the PES Kit Studio as a page of CalcioM. The KIT page shows the studio embedded in
//! CalcioM's window (an app window of Edge / Chrome / Chromium made a child window: Win32 on Windows, X11 on Linux;
//! else a window of its own). A small web server on this PC only (127.0.0.1, never the home network) hands it the
//! career's club, season, theme and language, and the club's kits:
//! - the folder SiderAddons/content/kits/map.txt (FL27's kits.lua) names for the team id
//!   ("71687, \"_FL26Megapack\\Prva NL\\GNK Dinamo Zagreb II\""): its p1, p2, g1, p1xuefa, p1_2627 … folders;
//! - and the game's own kit textures (u0101p1.ftex …) from the livecpk folders and the CPK archives in Data/ and
//!   download/ (listed in the background, the archive lists cached in kit_spielindex.json).
//! - a folder the person picks in the system's folder window (/api/ordner), read only below that folder.
//! Reading never changes anything. Only "Save for Sider" writes: a new kit folder below content/kits/<world>/<league>/
//! <club>/<set>, the set's order.ini / gk_order.ini and the team's map.txt line (each file backed up once as
//! *.bak-calciom); the files of the kit that is open are never overwritten. Problems (no kits folder, team id not
//! mapped, folder missing) come back as ERROR / WARNING lines.
use crate::fl27::{self, Quelle};
use axum::extract::{ConnectInfo, Path as UrlPfad, Query, Request};
use axum::http::{header, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

/// The studio page (the player's PES Kit Studio with the KIT view of CalcioM built in).
const SEITE: &str = include_str!("../web/kit_studio.html");

static PORT: AtomicU16 = AtomicU16::new(0);
/// Changes whenever club, season, theme, language or the kits change: the open window then reloads what changed.
static STAND: AtomicU64 = AtomicU64::new(1);
static SCAN_NR: AtomicU64 = AtomicU64::new(0);
static LAGE: Mutex<Option<Value>> = Mutex::new(None);
static SCAN: Mutex<Option<(u32, Arc<Scan>)>> = Mutex::new(None);
static SCAN_LAEUFT: AtomicBool = AtomicBool::new(false);
/// The game's kit textures by team id (built once, on the first club without a kit server folder).
static SPIEL_INDEX: OnceLock<HashMap<u32, Vec<(String, Quelle)>>> = OnceLock::new();
static SPIEL_LAEUFT: AtomicBool = AtomicBool::new(false);

/// One kit folder of the club: "p1xuefa" → main kit "p1", variant "xuefa"; "p1_2627" → season "2627". `quelle`:
/// "kitserver" (a folder of the kits folder) or "spiel" (the game's own textures); `rel`: its path for the page.
#[derive(Clone, Debug, Default)]
pub struct KitOrdner { pub ordner: String, pub haupt: String, pub variante: String, pub saison: Option<String>, pub dateien: Vec<usize>, pub quelle: &'static str, pub rel: String }

/// What was found for one club: where the kits come from, the kit folders, every file (served by its index) and the
/// messages for the person.
#[derive(Clone, Debug, Default)]
pub struct Scan {
    /// "kitserver", "spiel" or "keine"
    pub quelle: &'static str,
    pub wurzel: Option<PathBuf>,
    /// map file, line (from 1), folder as written there
    pub karte: Option<(PathBuf, usize, String)>,
    pub ordner: Option<PathBuf>,
    /// the club folder as a relative path with "/" (for the brand report: its tail names the club)
    pub rel: String,
    pub kits: Vec<KitOrdner>,
    pub dateien: Vec<(String, Quelle)>,
    pub bericht: Option<usize>,
    /// ("error" | "warning" | "info", text)
    pub meldungen: Vec<(&'static str, String)>,
}

// ---------------------------------------------------------------- names
/// Short season label: 2026 → "26/27".
pub fn saison_kurz(jahr: i32) -> String { format!("{:02}/{:02}", jahr.rem_euclid(100), (jahr + 1).rem_euclid(100)) }
/// The name of a main kit (Fabian/Kit Studio naming): p1 HOME, p2 AWAY … g1 GK HOME …
pub fn bezeichnung(haupt: &str) -> String {
    const NAMEN: [&str; 9] = ["HOME", "AWAY", "THIRD", "FOURTH", "FIFTH", "SIXTH", "SEVENTH", "EIGHTH", "NINTH"]; // roh
    let n: usize = haupt.get(1..).and_then(|z| z.parse().ok()).unwrap_or(0);
    let name = if n >= 1 && n <= NAMEN.len() { NAMEN[n - 1].to_string() } else { format!("#{n}") };
    if haupt.starts_with('g') { format!("GK {name}") } else { name } // roh
}
/// A kit folder name → (main kit, variant, season): "p1" → ("p1", "", None), "p1xuefa" → ("p1", "xuefa", None),
/// "p2_2627" → ("p2", "", Some("2627")), "g1xepl_2526" → ("g1", "xepl", Some("2526")). Anything else: None.
pub fn zerlegen(name: &str) -> Option<(String, String, Option<String>)> {
    let l = name.to_ascii_lowercase();
    let art = l.chars().next()?;
    if art != 'p' && art != 'g' { return None; }
    let ziffern: String = l[1..].chars().take_while(|c| c.is_ascii_digit()).collect();
    if ziffern.is_empty() || ziffern.len() > 2 { return None; }
    let haupt = format!("{art}{}", ziffern.parse::<u32>().ok()?);
    let mut rest = name[1 + ziffern.len()..].to_string();
    let mut saison = None;
    let b = rest.as_bytes();
    let n = b.len();
    if n >= 5 && b[n - 4..].iter().all(u8::is_ascii_digit) && matches!(b[n - 5], b'_' | b'-' | b' ' | b'.') {
        saison = Some(rest[n - 4..].to_string());
        rest.truncate(n - 5);
    }
    let variante = rest.trim_matches(|c: char| c == '_' || c == '-' || c == ' ' || c == '.').to_string();
    Some((haupt, variante, saison))
}
/// A texture of the game's uniform folder: "u0101p1.ftex", "…/u0101g1_back.ftex" → (101, "p1" / "g1").
pub fn spiel_name(datei: &str) -> Option<(u32, String)> {
    let n = datei.rsplit('/').next()?.to_ascii_lowercase();
    let (stamm, ext) = n.rsplit_once('.')?;
    if !matches!(ext, "ftex" | "dds" | "png") { return None; } // roh
    let r = stamm.strip_prefix('u')?;
    let id: String = r.chars().take_while(|c| c.is_ascii_digit()).collect();
    if id.is_empty() { return None; }
    let r = &r[id.len()..];
    let art = r.chars().next()?;
    if art != 'p' && art != 'g' { return None; }
    let z: String = r[1..].chars().take_while(|c| c.is_ascii_digit()).collect();
    if z.is_empty() { return None; }
    Some((id.parse().ok()?, format!("{art}{}", z.parse::<u32>().ok()?)))
}
/// map.txt / map_teams.txt of a kit server: `team id, "folder"  # comment`; the line (from 1) and folder of the team.
/// Several lines for one team: the last one counts (kits.lua reads them in order and keeps the last).
pub fn karte_finden(text: &str, team: u32) -> Option<(usize, String)> {
    let mut fund = None;
    for (i, z) in text.lines().enumerate() {
        let z = z.trim_start_matches('\u{feff}').split('#').next().unwrap_or("").trim();
        let Some((id, pfad)) = z.split_once(',') else { continue };
        if id.trim().parse::<u32>().ok() != Some(team) { continue; }
        let p = pfad.trim();
        let p = if let Some(r) = p.strip_prefix('"') { r.split('"').next().unwrap_or("") } else { p.split(',').next().unwrap_or("") };
        let p = p.trim();
        if !p.is_empty() { fund = Some((i + 1, p.to_string())); }
    }
    fund
}

// ---------------------------------------------------------------- reading the kits
/// A folder below `base` by a path written with \ or /, whatever the case of its parts (Windows game folders).
fn ordner_ci(base: &Path, rel: &str) -> Option<PathBuf> {
    rel.split(['\\', '/']).filter(|t| !t.is_empty() && *t != ".").try_fold(base.to_path_buf(), |p, t| fl27::datei_ci(&p, t).filter(|x| x.is_dir()))
}
/// The kit server folders of SiderAddons/content: kit-server (Sider's kitserver) and kits (FL27's kits.lua).
fn kitserver_wurzeln(sider: &Path) -> Vec<PathBuf> {
    let content = sider.join(crate::id("content"));
    ["kit-server", "kits", "kitserver"].iter().filter_map(|n| fl27::datei_ci(&content, n)).filter(|p| p.is_dir()).collect() // roh
}
fn unterordner(d: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(d).map(|r| r.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default();
    v.sort();
    v
}
/// The kit folders of a club folder (p1, p2, g1, p1xuefa, p1_2627 …) with their files (not below them).
fn kit_ordner(team: &Path, dateien: &mut Vec<(String, Quelle)>) -> Vec<KitOrdner> {
    let mut v = vec![];
    for d in unterordner(team) {
        let name = d.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let Some((haupt, variante, saison)) = zerlegen(&name) else { continue };
        let mut fs: Vec<PathBuf> = std::fs::read_dir(&d).map(|r| r.flatten().map(|e| e.path()).filter(|p| p.metadata().map_or(false, |m| m.is_file() && m.len() <= 64 << 20)).collect()).unwrap_or_default();
        fs.sort();
        if fs.is_empty() { continue; }
        let idx = fs.into_iter().map(|p| { dateien.push((p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), Quelle::Datei(p))); dateien.len() - 1 }).collect();
        v.push(KitOrdner { ordner: name, haupt, variante, saison, dateien: idx, ..Default::default() });
    }
    v
}
/// KIT_LOGO_REPORT.xml (Kit Studio's brand report) in the club folder or a folder above it, up to the kit server folder.
fn bericht_finden(wurzel: &Path, ordner: &Path) -> Option<PathBuf> {
    for a in ordner.ancestors() {
        if !a.starts_with(wurzel) { break; }
        if let Some(p) = fl27::datei_ci(a, crate::id("KIT_LOGO_REPORT.xml")).filter(|p| p.is_file()) { return Some(p); }
    }
    None
}
fn text_lesen(p: &Path) -> Option<String> {
    let roh = std::fs::read(p).ok()?;
    // UTF-8 (FL27, Kit Studio); an old map in ANSI is read as Latin-1
    Some(match String::from_utf8(roh) { Ok(t) => t, Err(e) => e.into_bytes().iter().map(|&b| b as char).collect() })
}
fn sammeln(out: &mut HashMap<u32, Vec<(String, Quelle)>>, gesehen: &mut HashSet<String>, pfad: &str, q: Quelle) {
    let name = pfad.rsplit(['/', '\\']).next().unwrap_or(pfad).to_string();
    let Some((id, _)) = spiel_name(&name) else { return };
    // the first source wins (livecpk folders before the archives, a later archive before an earlier one)
    if !gesehen.insert(name.to_ascii_lowercase()) { return; }
    out.entry(id).or_default().push((name, q));
}
/// The uniform entries of one CPK archive as read last time, kept on disk (kit_spielindex.json): an archive with the
/// same size and time is not opened again – reading the tables of contents of all archives took several seconds.
#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct ArchivCache { pfad: String, laenge: u64, zeit: u64, eintraege: Vec<(String, u64, u64, u64)> }
fn cache_pfad() -> PathBuf { fl27::datenordner().join(crate::id("kit_spielindex.json")) }
/// The game's kit textures (…/uniform/texture/u<team><kit>.ftex): the livecpk folders (active cpk.root first), then the
/// archives of Data/ and download/ (a later archive wins, as in the game). File names only, nothing is read yet.
fn spiel_index(sider: &Path) -> HashMap<u32, Vec<(String, Quelle)>> {
    let mut out = HashMap::new();
    let mut gesehen = HashSet::new();
    let mut wurzeln = fl27::aktive_wurzeln(sider);
    for r in unterordner(&sider.join(crate::id("livecpk"))) { if !wurzeln.contains(&r) { wurzeln.push(r); } }
    let teile = ["common", "character0", "model", "character", "uniform", "texture"]; // roh
    for w in &wurzeln {
        let Some(d) = teile.iter().try_fold(w.clone(), |p, t| fl27::datei_ci(&p, t).filter(|x| x.is_dir())) else { continue };
        for f in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            if f.path().is_file() { sammeln(&mut out, &mut gesehen, &f.file_name().to_string_lossy(), Quelle::Datei(f.path())); }
        }
    }
    let spiel = sider.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut archive: Vec<PathBuf> = vec![];
    for sub in ["Data", "download"] { // roh
        let mut v: Vec<PathBuf> = std::fs::read_dir(spiel.join(sub)).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().map_or(false, |e| e.eq_ignore_ascii_case("cpk"))).collect()).unwrap_or_default(); // roh
        v.sort();
        archive.extend(v);
    }
    let alt: Vec<ArchivCache> = std::fs::read_to_string(cache_pfad()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let mut neu: Vec<ArchivCache> = vec![];
    for a in archive.iter().rev() {
        let md = std::fs::metadata(a).ok();
        let laenge = md.as_ref().map_or(0, |m| m.len());
        let zeit = md.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        let pfad = a.display().to_string();
        let eintraege = match alt.iter().find(|c| c.pfad == pfad && c.laenge == laenge && c.zeit == zeit) {
            Some(c) => c.eintraege.clone(),
            None => {
                let Ok(c) = pesm_coaching_zone::cpk::Cpk::open(a) else { continue };
                c.files.into_iter().filter(|(n, _)| n.to_ascii_lowercase().contains(crate::id("/uniform/"))).map(|(n, e)| (n, e.offset, e.size, e.extract_size)).collect()
            }
        };
        for (n, o, g, x) in &eintraege { sammeln(&mut out, &mut gesehen, n, Quelle::Cpk(a.clone(), (*o, *g, *x))); }
        neu.push(ArchivCache { pfad, laenge, zeit, eintraege });
    }
    let gleich = neu.len() == alt.len() && neu.iter().all(|n| alt.iter().any(|a| a.pfad == n.pfad && a.laenge == n.laenge && a.zeit == n.zeit));
    if !gleich { let _ = std::fs::create_dir_all(fl27::datenordner()); let _ = std::fs::write(cache_pfad(), serde_json::to_string(&neu).unwrap_or_default()); }
    out
}
/// The game's kits when they are known; else they are read in the background (from the cache in well under a second,
/// the first time a few seconds) and the club's kits are read again then (the window follows by itself).
fn spiel_index_holen() -> Option<&'static HashMap<u32, Vec<(String, Quelle)>>> {
    if let Some(i) = SPIEL_INDEX.get() { return Some(i); }
    if !SPIEL_LAEUFT.swap(true, Relaxed) {
        std::thread::spawn(|| {
            let _ = SPIEL_INDEX.set(spiel_index(&fl27::sider()));
            let team = sperre(&SCAN).as_ref().map(|(t, _)| *t);
            if let Some(t) = team { let _ = scan(t, true); }
        });
    }
    None
}
/// Reads the kits of one club: the folder the kits folder maps to the team id (first), and the game's own kits for that
/// team id; a main kit that both have shows the kits folder's first and the game's as another combination.
pub fn scannen(team: u32) -> Scan {
    let sider = fl27::sider();
    let mut s = Scan { quelle: "keine", ..Default::default() }; // roh
    if !sider.is_dir() { s.meldungen.push(("error", crate::tf!("kit.m.kein_spielordner", sider.display()))); return s; } // roh
    let wurzeln = kitserver_wurzeln(&sider);
    if wurzeln.is_empty() { s.meldungen.push(("warning", crate::tf!("kit.m.kein_kitserver", sider.join("content").display()))); } // roh
    let mut karten_namen: Vec<String> = vec![];
    let mut zugeordnet = false;
    'wurzeln: for w in &wurzeln {
        let karten: Vec<PathBuf> = ["map_teams.txt", "map.txt"].iter().filter_map(|n| fl27::datei_ci(w, n)).filter(|p| p.is_file()).collect(); // roh
        if karten.is_empty() { s.meldungen.push(("warning", crate::tf!("kit.m.keine_karte", w.display()))); continue; } // roh
        for k in &karten {
            karten_namen.push(k.display().to_string());
            let Some(text) = text_lesen(k) else { continue };
            let Some((zeile, pfad)) = karte_finden(&text, team) else { continue };
            zugeordnet = true;
            let Some(ordner) = ordner_ci(w, &pfad) else { s.meldungen.push(("error", crate::tf!("kit.m.ordner_fehlt", k.display(), zeile, pfad))); continue; }; // roh
            let mut kits = kit_ordner(&ordner, &mut s.dateien);
            if kits.is_empty() { s.meldungen.push(("error", crate::tf!("kit.m.ordner_leer", ordner.display()))); continue; } // roh
            s.meldungen.push(("info", crate::tf!("kit.m.zugeordnet", team, pfad, k.display(), zeile))); // roh
            s.quelle = "kitserver"; // roh
            s.wurzel = Some(w.clone());
            s.karte = Some((k.clone(), zeile, pfad.clone()));
            s.rel = pfad.replace('\\', "/").trim_matches('/').to_string();
            for kit in &mut kits { kit.quelle = "kitserver"; kit.rel = format!("{}/{}", s.rel, kit.ordner); } // roh
            s.kits = kits;
            s.ordner = Some(ordner.clone());
            if let Some(b) = bericht_finden(w, &ordner) {
                s.meldungen.push(("info", crate::tf!("kit.m.bericht", b.display()))); // roh
                s.dateien.push((crate::id("KIT_LOGO_REPORT.xml").into(), Quelle::Datei(b)));
                s.bericht = Some(s.dateien.len() - 1);
            }
            break 'wurzeln;
        }
    }
    if !wurzeln.is_empty() && !zugeordnet { s.meldungen.push(("warning", crate::tf!("kit.m.nicht_in_karte", team, karten_namen.join(", ")))); } // roh
    // the game's own kits of the team id, next to those of the kits folder
    match spiel_index_holen() {
        None => s.meldungen.push(("info", crate::inhalt::t("kit.m.spiel_liest").to_string())), // roh
        Some(idx) => {
            let mut je_kit: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            for (name, q) in idx.get(&team).into_iter().flatten() {
                let Some((_, kit)) = spiel_name(name) else { continue };
                s.dateien.push((name.clone(), q.clone()));
                je_kit.entry(kit).or_default().push(s.dateien.len() - 1);
            }
            if je_kit.is_empty() { if s.kits.is_empty() { s.meldungen.push(("error", crate::tf!("kit.m.spiel_keine", team))); } } // roh
            else {
                s.meldungen.push(("info", crate::tf!("kit.m.spiel_gefunden", je_kit.values().map(Vec::len).sum::<usize>(), team))); // roh
                if s.quelle == "keine" { s.quelle = "spiel"; s.rel = format!("{}/{team}", crate::inhalt::t("kit.quelle.spiel")); } // roh
                let basis = format!("{}/{team}", crate::id("game"));
                s.kits.extend(je_kit.into_iter().map(|(kit, d)| KitOrdner { ordner: kit.clone(), rel: format!("{basis}/{kit}"), haupt: kit, variante: String::new(), saison: None, dateien: d, quelle: "spiel" })); // roh
            }
        }
    }
    s
}
impl Scan {
    pub fn json(&self) -> Value {
        json!({ // roh
            "quelle": self.quelle, // roh
            "wurzel": self.wurzel.as_ref().map(|p| p.display().to_string()), // roh
            "karte": self.karte.as_ref().map(|(k, z, p)| json!({"datei": k.display().to_string(), "zeile": z, "pfad": p})), // roh
            "ordner": self.ordner.as_ref().map(|p| p.display().to_string()), // roh
            "rel": self.rel, // roh
            "bericht": self.bericht, // roh
            "kits": self.kits.iter().map(|k| json!({"ordner": k.ordner, "haupt": k.haupt, "variante": k.variante, "saison": k.saison, "quelle": k.quelle, "rel": k.rel, // roh
                "dateien": k.dateien.iter().map(|&i| json!({"i": i, "name": self.dateien[i].0})).collect::<Vec<_>>()})).collect::<Vec<_>>(), // roh
            "meldungen": self.meldungen.iter().map(|(a, t)| json!({"art": a, "text": t})).collect::<Vec<_>>(), // roh
        })
    }
    /// The main kits in order (p1 … p9, then g1 … g9) with how many folders (combinations) each has.
    pub fn hauptkits(&self) -> Vec<(String, usize)> {
        let mut v: Vec<(String, usize)> = vec![];
        for k in &self.kits { if let Some(h) = v.iter_mut().find(|h| h.0 == k.haupt) { h.1 += 1; } else { v.push((k.haupt.clone(), 1)); } }
        v.sort_by_key(|(h, _)| (h.starts_with('g'), h[1..].parse::<u32>().unwrap_or(99)));
        v
    }
}
fn sperre<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }
/// The kits of a club, read once and kept (`neu`: read again). Blocking.
pub fn scan(team: u32, neu: bool) -> Arc<Scan> {
    if !neu { if let Some((t, s)) = sperre(&SCAN).as_ref() { if *t == team { return s.clone(); } } }
    let s = Arc::new(scannen(team));
    *sperre(&SCAN) = Some((team, s.clone()));
    SCAN_NR.fetch_add(1, Relaxed);
    STAND.fetch_add(1, Relaxed);
    s
}
/// For the CalcioM page: the kits when they are read, else reading starts in the background (the page waits a frame).
pub fn scan_bereit(team: u32) -> Option<Arc<Scan>> {
    if let Some((t, s)) = sperre(&SCAN).as_ref() { if *t == team { return Some(s.clone()); } }
    if !SCAN_LAEUFT.swap(true, Relaxed) { std::thread::spawn(move || { let _ = scan(team, false); SCAN_LAEUFT.store(false, Relaxed); }); }
    None
}
/// "Read kits again" (a kit folder was added or changed while CalcioM runs).
pub fn neu_lesen(team: u32) {
    if SCAN_LAEUFT.swap(true, Relaxed) { return; }
    std::thread::spawn(move || { let _ = scan(team, true); SCAN_LAEUFT.store(false, Relaxed); });
}

// ---------------------------------------------------------------- the career's state for the window
/// The texts of the KIT window in the interface language (kit.w.*); the window shows English where one is missing.
const TEXTE: &[&str] = &["kit.w.titel", "kit.w.info", "kit.w.saison", "kit.w.marke", "kit.w.quelle", "kit.w.team", "kit.w.ordner", "kit.w.studio", "kit.w.zurueck",
    "kit.w.kombinationen", "kit.w.kombination", "kit.w.standard", "kit.w.saison_keine", "kit.w.keine_kits", "kit.w.laden", "kit.w.neu", "kit.w.waehle",
    "kit.w.verbindung", "kit.w.hat_kits", "kit.w.marke_bericht", "kit.w.marke_bild", "kit.w.marke_hand", "kit.w.marke_unbekannt", "kit.w.marke_suche",
    "kit.w.marke_auto", "kit.w.quelle_kitserver", "kit.w.quelle_spiel", "kit.w.quelle_keine", "kit.w.meldungen", "kit.w.ansicht", "kit.w.variante",
    "kit.w.keine_karriere", "kit.w.karte", "kit.w.bearbeiten"];
fn farbe(c: macroquad::prelude::Color) -> String {
    let k = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", k(c.r), k(c.g), k(c.b))
}
/// Called by the main loop every frame (cheap: every 20th frame, only while the server runs): club, season, theme
/// colours and language for the window; a change counts up STAND, so the window follows within two seconds.
pub fn lage_setzen(c: &crate::game::Career, sofort: bool) {
    static ZAEHLER: AtomicU64 = AtomicU64::new(0);
    if PORT.load(Relaxed) == 0 { return; }
    if !sofort && ZAEHLER.fetch_add(1, Relaxed) % 20 != 0 { return; }
    use crate::ui::Theme as T;
    let cl = c.club();
    let jahr = crate::date::START_YEAR + c.world.season as i32;
    let rgb = |v: u32| format!("#{:06x}", v & 0xff_ffff);
    let texte: serde_json::Map<String, Value> = TEXTE.iter().map(|k| (k.trim_start_matches("kit.w.").to_string(), json!(crate::inhalt::t(k)))).collect(); // roh
    let v = json!({ // roh
        "team": cl.id, "name": cl.name, "kurz": cl.short, "jahr": jahr, "saison": saison_kurz(jahr), // roh
        "liga": c.world.leagues.get(cl.league).map(|l| l.anzeige()).unwrap_or_default(), // roh
        "welt": fl27::welt_name(&c.welt()), // roh
        "dunkel": T::dark(), "sprache": crate::inhalt::sprache().code(), "texte": texte, // roh
        "sponsoren": sponsoren_lage(c), // roh
        "farben": { // roh
            "grund": farbe(T::grund()), "grund_tief": farbe(T::grund_tief()), "flaeche": farbe(T::flaeche()), "erhoehung": farbe(T::erhoehung()), // roh
            "ueberlagerung": farbe(T::ueberlagerung()), "linie": farbe(T::linie()), "text": farbe(T::text()), "text2": farbe(T::text2()), // roh
            "gedaempft": farbe(T::gedaempft()), "akzent": farbe(T::akzent()), "auf_akzent": farbe(T::auf_akzent()), // roh
            "kopf": farbe(T::verein()), "kopf_tief": farbe(T::verein_tief()), "kopf_auf": farbe(T::verein_auf()), // roh
            "verein1": rgb(cl.c1), "verein2": rgb(cl.c2), "gut": farbe(T::gut()), "achtung": farbe(T::achtung()), "problem": farbe(T::problem()), // roh
        },
    });
    let mut g = sperre(&LAGE);
    if g.as_ref() != Some(&v) { *g = Some(v); STAND.fetch_add(1, Relaxed); }
}

// ---------------------------------------------------------------- the club's sponsors (kit = contract)
/// The own club's running sponsors as the kit shows them: main sponsor on the chest, the two secondary sponsors on the
/// sleeves and the back, every contract, and the investor.
pub fn sponsoren_lage(c: &crate::game::Career) -> Value {
    let name = |art: u8, k: usize| c.wi.vertraege.iter().filter(|s| s.art == art).nth(k).map(|s| s.name.clone());
    json!({ // roh
        "brust": name(0, 0), "aermel": name(3, 0), "ruecken": name(3, 1), // roh
        "investor": c.wi.investor.as_ref().map(|i| json!({"name": i.name, "summe": i.summe, "anteil": i.anteil})), // roh
        "vertraege": c.wi.vertraege.iter().map(|s| json!({"art": crate::wirtschaft::SPONSOR_ARTEN[s.art as usize], "name": s.name})).collect::<Vec<_>>(), // roh
    })
}
/// The answer of /api/sponsoren: the career's sponsors (empty without a career) and every brand of the database with
/// the pack's logo file where one is shipped.
pub fn sponsoren_json(lage: Option<&Value>) -> Value {
    let mut v = lage.filter(|x| x.is_object()).cloned().unwrap_or_else(|| json!({"brust": null, "aermel": null, "ruecken": null, "investor": null, "vertraege": []})); // roh
    v["liste"] = crate::wirtschaft::sponsor_db().iter().map(|m| json!({"name": m.name, "logo": (!m.logo.is_empty()).then(|| m.logo.clone())})).collect(); // roh
    v
}
async fn sponsoren_antwort() -> Response {
    let lage = sperre(&LAGE).clone();
    ([(header::CACHE_CONTROL, "no-store")], Json(sponsoren_json(lage.as_ref().map(|l| &l["sponsoren"])))).into_response() // roh
}

// ---------------------------------------------------------------- brand chosen by hand
fn marken_pfad() -> PathBuf { fl27::datenordner().join(crate::id("kit_marken.json")) }
fn marken() -> serde_json::Map<String, Value> {
    std::fs::read_to_string(marken_pfad()).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}
/// The brand the person set for a club in the KIT window (corrects the report or the recognition).
pub fn marke_von(team: u32) -> Option<String> { marken().get(&team.to_string()).and_then(|v| v.as_str()).map(String::from) }

// ---------------------------------------------------------------- the server
pub fn port() -> u16 { PORT.load(Relaxed) }
/// The address of the running studio, for the page.
pub fn adresse() -> Option<String> { let p = port(); (p != 0).then(|| format!("http://127.0.0.1:{p}/")) } // roh
/// Starts the server once (127.0.0.1, port 8327 or the next free of ten; CALCIOM_KIT_PORT for tests).
pub fn starten() -> Result<u16, String> {
    let p = PORT.load(Relaxed);
    if p != 0 { return Ok(p); }
    let basis: u16 = std::env::var(crate::id("CALCIOM_KIT_PORT")).ok().and_then(|p| p.parse().ok()).unwrap_or(8327);
    let listener = (0..10u16).find_map(|i| std::net::TcpListener::bind(("127.0.0.1", basis.saturating_add(i))).ok()).ok_or_else(|| crate::tf!("kit.server_belegt", basis))?; // roh
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    PORT.store(port, Relaxed);
    // the game's kits are listed in the background right away (from the cache on disk: well under a second)
    let _ = spiel_index_holen();
    std::thread::spawn(move || {
        let Ok(rt) = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build() else { PORT.store(0, Relaxed); return };
        rt.block_on(async move {
            let Ok(l) = tokio::net::TcpListener::from_std(listener) else { PORT.store(0, Relaxed); return };
            let app = Router::new()
                .route("/", get(|| async { ([(header::CACHE_CONTROL, "no-store")], Html(seite_mit_lage())) })) // roh
                .route("/api/bereit", post(bereit_setzen)) // roh
                .route("/api/vollbild", post(vollbild_setzen)) // roh
                .route("/api/sider_ziel", get(sider_ziel_antwort)) // roh
                .route("/api/sider_fertig", post(sider_fertig_antwort)) // roh
                .route("/api/sider_datei", post(sider_datei_antwort).layer(axum::extract::DefaultBodyLimit::max(96 << 20))) // roh
                .route("/schrift/kopf.ttf", get(|| async { ([(header::CONTENT_TYPE, "font/ttf")], &include_bytes!("../assets/fonts/BarlowCondensed-ExtraBoldItalic.ttf")[..]) })) // roh
                .route("/schrift/text.ttf", get(|| async { ([(header::CONTENT_TYPE, "font/ttf")], &include_bytes!("../assets/fonts/BarlowSemiCondensed-Medium.ttf")[..]) })) // roh
                .route("/schrift/halb.ttf", get(|| async { ([(header::CONTENT_TYPE, "font/ttf")], &include_bytes!("../assets/fonts/BarlowSemiCondensed-SemiBold.ttf")[..]) })) // roh
                .route("/api/stand", get(|| async { ([(header::CACHE_CONTROL, "no-store")], Json(json!({"stand": STAND.load(Relaxed), "scan_nr": SCAN_NR.load(Relaxed)}))) })) // roh
                .route("/api/team", get(team_antwort)) // roh
                .route("/api/datei/{i}", get(datei_antwort)) // roh
                .route("/api/ordner", post(ordner_waehlen)) // roh
                .route("/api/ordner/liste", get(ordner_liste)) // roh
                .route("/api/ordner/datei", get(ordner_datei)) // roh
                .route("/api/marke", post(marke_setzen)) // roh
                .route("/api/sponsoren", get(sponsoren_antwort)) // roh
                .route("/marken/{datei}", get(marken_datei)) // roh
                .layer(middleware::from_fn(wache));
            let _ = axum::serve(l, app.into_make_service_with_connect_info::<SocketAddr>()).await;
        });
    });
    Ok(port)
}
/// The reference logos of kit brands come from a mod-store pack (kit/marken/: marken.json and the png files), not from
/// the program: they are trademarks (Fabian 02.12.). Without the pack: 404, the studio then searches Wikimedia Commons.
async fn marken_datei(axum::extract::Path(datei): axum::extract::Path<String>) -> Response {
    let ok = !datei.is_empty() && datei.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.') && !datei.starts_with('.');
    let Some(f) = ok.then(|| crate::pakete::datei(&format!("kit/marken/{datei}"))).flatten() else { return StatusCode::NOT_FOUND.into_response() }; // roh
    let Ok(d) = std::fs::read(f) else { return StatusCode::NOT_FOUND.into_response() };
    let typ = if datei.ends_with(".json") { "application/json" } else { "image/png" }; // roh
    ([(header::CONTENT_TYPE, typ)], d).into_response()
}
/// Only this PC, only our own host name (no DNS rebinding), POST only from the page itself.
async fn wache(ConnectInfo(von): ConnectInfo<SocketAddr>, req: Request, next: Next) -> Response {
    if !von.ip().is_loopback() { return (StatusCode::FORBIDDEN, "").into_response(); }
    let port = PORT.load(Relaxed);
    let host = req.headers().get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("").to_string();
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") { return (StatusCode::FORBIDDEN, "").into_response(); } // roh
    if req.method() == Method::POST {
        if let Some(o) = req.headers().get(header::ORIGIN).and_then(|h| h.to_str().ok()) { if o != format!("http://{host}") { return (StatusCode::FORBIDDEN, "").into_response(); } } // roh
    }
    next.run(req).await
}
async fn team_antwort(Query(q): Query<HashMap<String, String>>) -> Response {
    let lage = sperre(&LAGE).clone();
    let Some(lage) = lage else { return Json(json!({"fehler": crate::inhalt::t("kit.w.keine_karriere")})).into_response() }; // roh
    let team = lage["team"].as_u64().unwrap_or(0) as u32; // roh
    let mut a = json!({"lage": lage, "stand": STAND.load(Relaxed), "scan_nr": SCAN_NR.load(Relaxed)}); // roh
    if !q.contains_key("leicht") { // roh
        let neu = q.contains_key("neu"); // roh
        let Ok(s) = tokio::task::spawn_blocking(move || scan(team, neu)).await else { return StatusCode::INTERNAL_SERVER_ERROR.into_response() };
        a["scan"] = s.json(); // roh
        a["marke"] = json!(marke_von(team)); // roh
        a["scan_nr"] = json!(SCAN_NR.load(Relaxed)); // roh
        a["stand"] = json!(STAND.load(Relaxed)); // roh
    }
    ([(header::CACHE_CONTROL, "no-store")], Json(a)).into_response() // roh
}
/// A file of the current scan by its index (only files that were listed can be read).
async fn datei_antwort(UrlPfad(i): UrlPfad<usize>, Query(a): Query<HashMap<String, String>>) -> Response {
    // the index belongs to one reading of the kits: after a new reading (a kit was saved) an old index is refused
    if let Some(nr) = a.get("nr").and_then(|n| n.parse::<u64>().ok()) { if nr != SCAN_NR.load(Relaxed) { return StatusCode::CONFLICT.into_response(); } } // roh
    let q = sperre(&SCAN).as_ref().and_then(|(_, s)| s.dateien.get(i).map(|d| d.1.clone()));
    let Some(q) = q else { return StatusCode::NOT_FOUND.into_response() };
    match tokio::task::spawn_blocking(move || q.lesen()).await {
        Ok(Some(b)) => ([(header::CONTENT_TYPE, "application/octet-stream"), (header::CACHE_CONTROL, "no-store")], b).into_response(), // roh
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

// ---------------------------------------------------------------- a folder chosen in the system's folder window
/// The folders the person chose since the start; the page names them by their number, never by a path.
static GEWAEHLTE: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
static WAHL_OFFEN: AtomicBool = AtomicBool::new(false);
/// `rel` ("a/b") below a chosen folder; None for "..", absolute paths and links that lead out of it.
fn unterhalb(wurzel: &Path, rel: &str) -> Option<PathBuf> {
    if rel.is_empty() { return Some(wurzel.to_path_buf()); } // the choice itself: a folder or a single file
    let rel = Path::new(rel);
    if !rel.components().all(|k| matches!(k, std::path::Component::Normal(_))) { return None; }
    wurzel.join(rel).canonicalize().ok().filter(|p| p.starts_with(wurzel))
}
fn gewaehlter(q: &HashMap<String, String>) -> Option<PathBuf> {
    let wurzel = sperre(&GEWAEHLTE).get(param(q, "nr").parse::<usize>().ok()?).cloned()?; // roh
    unterhalb(&wurzel, &param(q, "pfad")) // roh
}
/// Opens the system's folder window (`datei`: its file window, only that file can be read then): {"nr", "name"},
/// {"offen": true} while one is open, {} when cancelled, {"fehler": path} when the chosen path cannot be opened.
async fn ordner_waehlen(Query(q): Query<HashMap<String, String>>) -> Response {
    let datei = q.contains_key("datei"); // roh
    if WAHL_OFFEN.swap(true, Relaxed) { return Json(json!({"offen": true})).into_response(); } // roh
    let p = tokio::task::spawn_blocking(move || { let p = if datei { fl27::datei_dialog(false) } else { fl27::ordner_dialog(crate::id("CalcioM")) }.recv().ok().flatten(); WAHL_OFFEN.store(false, Relaxed); p }).await.ok().flatten();
    let Some(p) = p else { return Json(json!({})).into_response() };
    let Ok(wurzel) = p.canonicalize() else { return Json(json!({"fehler": p.display().to_string()})).into_response() }; // roh
    let name = p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().to_string());
    let mut g = sperre(&GEWAEHLTE);
    g.push(wurzel);
    Json(json!({"nr": g.len() - 1, "name": name})).into_response() // roh
}
/// The names in one folder below the chosen one: {"dateien": [], "ordner": []}.
async fn ordner_liste(Query(q): Query<HashMap<String, String>>) -> Response {
    let r = tokio::task::spawn_blocking(move || {
        let d = gewaehlter(&q)?;
        let (mut dateien, mut ordner) = (vec![], vec![]);
        for e in std::fs::read_dir(&d).ok()?.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            // links are listed only when they lead deeper into this folder: never out of it, never in circles
            if e.file_type().map_or(true, |t| t.is_symlink()) && unterhalb(&d, &name).is_none() { continue; }
            if e.path().is_dir() { ordner.push(name) } else { dateien.push(name) }
        }
        Some(json!({"dateien": dateien, "ordner": ordner})) // roh
    }).await;
    match r { Ok(Some(j)) => ([(header::CACHE_CONTROL, "no-store")], Json(j)).into_response(), _ => StatusCode::NOT_FOUND.into_response() } // roh
}
async fn ordner_datei(Query(q): Query<HashMap<String, String>>) -> Response {
    let r = tokio::task::spawn_blocking(move || gewaehlter(&q).filter(|p| p.metadata().map_or(false, |m| m.is_file() && m.len() <= 96 << 20)).and_then(|p| std::fs::read(p).ok())).await;
    match r { Ok(Some(b)) => ([(header::CONTENT_TYPE, "application/octet-stream"), (header::CACHE_CONTROL, "no-store")], b).into_response(), _ => StatusCode::NOT_FOUND.into_response() } // roh
}

/// The brand set by hand in the window: {"team": id, "marke": "Nike"} ("" removes it).
async fn marke_setzen(Json(b): Json<Value>) -> Response {
    let Some(team) = b["team"].as_u64() else { return StatusCode::BAD_REQUEST.into_response() }; // roh
    let marke: String = b["marke"].as_str().unwrap_or("").trim().chars().take(40).collect(); // roh
    let mut m = marken();
    if marke.is_empty() { m.remove(&team.to_string()); } else { m.insert(team.to_string(), json!(marke)); }
    let _ = std::fs::create_dir_all(fl27::datenordner());
    let ok = std::fs::write(marken_pfad(), serde_json::to_string_pretty(&Value::Object(m)).unwrap_or_default()).is_ok();
    Json(json!({"ok": ok})).into_response() // roh
}

// ---------------------------------------------------------------- "Save for Sider" into the game's kits (FL27 kits.lua)
/// A folder or file name from the page or the database, safe on Windows: no path parts, no reserved characters.
pub fn sicherer_name(s: &str) -> String {
    let t: String = s.chars().map(|c| if matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() { '_' } else { c }).collect();
    let t = t.trim().trim_matches('.').trim().to_string();
    if t.is_empty() || t == ".." { "_".into() } else { t.chars().take(80).collect() }
}
/// Where a saved kit goes (FL27's kits.lua): SiderAddons/content/kits/<world>/<league>/<club>/<set>/<kit>, e.g.
/// _FL26Megapack\SuperSport HNL\GNK Dinamo Zagreb\2627_fantasy1\p1. The set is a complete kit folder of the club
/// (order.ini, gk_order.ini, p1, p2, g1 …); map.txt then names the set for the team id.
struct Ziel { kits: PathBuf, klub: PathBuf, set: PathBuf, kit: PathBuf, neue: Vec<String>, rel: String, team: u32 }
fn sider_ziel(set: &str, kit: &str) -> Option<Ziel> {
    let lage = sperre(&LAGE).clone()?;
    let content = fl27::sider().join(crate::id("content"));
    if !content.is_dir() { return None; }
    let team = lage["team"].as_u64()? as u32; // roh
    let kits = fl27::datei_ci(&content, crate::id("kits")).unwrap_or_else(|| content.join(crate::id("kits")));
    let welt = lage["welt"].as_str().map(sicherer_name).filter(|w| w != "_"); // roh
    let teile: Vec<String> = welt.into_iter().chain([sicherer_name(lage["liga"].as_str().unwrap_or("")), sicherer_name(lage["name"].as_str().unwrap_or("")), sicherer_name(set)]).collect(); // roh
    let mut neue = vec![];
    if !kits.is_dir() { neue.push(crate::id("kits").to_string()); }
    let mut p = kits.clone();
    let mut klub = kits.clone();
    let mut rel = vec![];
    for (i, teil) in teile.iter().enumerate() {
        match fl27::datei_ci(&p, teil).filter(|x| x.is_dir()) { Some(x) => p = x, None => { p = p.join(teil); neue.push(teil.clone()); } }
        rel.push(p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
        if i + 2 == teile.len() { klub = p.clone(); }
    }
    let kit = p.join(sicherer_name(kit));
    Some(Ziel { kits, klub, kit, set: p, neue, rel: rel.join("\\"), team })
}
/// Set folders that already exist in the club folder (folders with an order.ini or gk_order.ini).
fn sets_von(klub: &Path) -> Vec<String> {
    unterordner(klub).into_iter().filter(|d| fl27::datei_ci(d, crate::id("order.ini")).or_else(|| fl27::datei_ci(d, crate::id("gk_order.ini"))).is_some())
        .filter_map(|d| d.file_name().map(|n| n.to_string_lossy().to_string())).collect()
}
/// The next free name of the pattern <season>_fantasy<n> in the club folder.
fn naechster_set(klub: &Path, saison: &str) -> String {
    let s = sicherer_name(saison);
    (1..1000).map(|n| format!("{s}_fantasy{n}")).find(|n| fl27::datei_ci(klub, n).is_none()).unwrap_or_else(|| format!("{s}_fantasy")) // roh
}
/// order.ini / gk_order.ini: is `name` a kit of the default collection (the lines before any [section] or in [default])?
pub fn reihenfolge_hat(text: &str, name: &str) -> bool {
    let mut coll = String::from("default"); // roh
    for z in text.trim_start_matches('\u{feff}').lines() {
        let w = z.split([';', '#']).next().unwrap_or("").trim();
        if let Some(c) = w.strip_prefix('[') { coll = c.split(']').next().unwrap_or("").to_string(); continue; }
        if coll == "default" && w.eq_ignore_ascii_case(name) { return true; } // roh
    }
    false
}
/// The kit folders an order file lists (every collection), in order.
fn reihenfolge_namen(text: &str) -> Vec<String> {
    text.trim_start_matches('\u{feff}').lines().map(|z| z.split([';', '#']).next().unwrap_or("").trim().to_string()).filter(|w| !w.is_empty() && !w.starts_with('[')).collect()
}
/// The same file with `name` added at the end of the default collection (before the first other [section]).
pub fn reihenfolge_einfuegen(text: &str, name: &str) -> String {
    let nl = if text.contains("\r\n") || text.is_empty() { "\r\n" } else { "\n" }; // roh
    let zeilen: Vec<&str> = text.lines().collect();
    let (mut coll, mut nach) = (String::from("default"), None); // roh
    for (i, z) in zeilen.iter().enumerate() {
        let w = z.trim_start_matches('\u{feff}').split([';', '#']).next().unwrap_or("").trim();
        if let Some(c) = w.strip_prefix('[') { coll = c.split(']').next().unwrap_or("").to_string(); if coll == "default" { nach = Some(i); } continue; } // roh
        if !w.is_empty() && coll == "default" { nach = Some(i); } // roh
    }
    let mut v: Vec<String> = zeilen.iter().map(|s| s.to_string()).collect();
    // a BOM stays in front of the first line
    let pos = match nach { Some(i) => i + 1, None => usize::from(v.first().map_or(false, |f| f.starts_with('\u{feff}') && f.trim_start_matches('\u{feff}').trim().is_empty())) };
    v.insert(pos.min(v.len()), name.to_string());
    let mut s = v.join(nl);
    s.push_str(nl);
    s
}
/// map.txt with the team's line(s) set to `rel`: old lines of the team stay as comments, the new one goes at the end.
pub fn karte_setzen(text: &str, team: u32, rel: &str) -> String {
    let nl = if text.contains("\r\n") || text.is_empty() { "\r\n" } else { "\n" }; // roh
    let mut v: Vec<String> = text.lines().map(|z| {
        let ohne = z.trim_start_matches('\u{feff}').split('#').next().unwrap_or("");
        let id = ohne.split_once(',').and_then(|(a, _)| a.trim().parse::<u32>().ok());
        if id == Some(team) { format!("# CalcioM (before): {}", z.trim_start_matches('\u{feff}')) } else { z.to_string() } // roh
    }).collect();
    while v.last().map_or(false, |z| z.trim().is_empty()) { v.pop(); }
    v.push(format!("{team}, \"{rel}\"   # CalcioM")); // roh
    let mut s = v.join(nl);
    s.push_str(nl);
    s
}
/// A copy of a game file before CalcioM changes it the first time (name.bak-calciom; an older copy is kept).
fn sichern(p: &Path) {
    let b = PathBuf::from(format!("{}.bak-calciom", p.display())); // roh
    if p.is_file() && !b.exists() { let _ = std::fs::copy(p, b); }
}
fn param(q: &HashMap<String, String>, k: &str) -> String { q.get(k).cloned().unwrap_or_default() }
/// A set CalcioM made for the person (Save for Sider's own names: <season>_fantasy<n>, e.g. 2627_fantasy1): their own
/// kits, which they may edit and save again. Every other folder (the packs' kits) is an original and is never written over.
pub fn eigener_set(set: &Path) -> bool {
    let n = set.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    n.split_once("_fantasy").map_or(false, |(s, nr)| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()) && nr.bytes().all(|b| b.is_ascii_digit())) // roh
}
/// Is any file of the open kit (the current scan) one that `treffer` accepts?
fn offene_datei(treffer: impl Fn(&Path) -> bool) -> bool {
    sperre(&SCAN).as_ref().map_or(false, |(_, s)| s.dateien.iter().any(|(_, d)| d.datei().map_or(false, |p| treffer(p))))
}
/// Where "Save for Sider" will write: {"pfad", "set_pfad", "klub", "neu": [new folders], "karte": the new map.txt line,
/// "karte_alt": the club's line now, "liste", "vorhanden", "dateien", "sets": [existing sets], "vorschlag": next free set,
/// "kopie": kit folders of the current kits that can be copied into a new set, "offen": the open kit's files are in that
/// folder, "eigen": the set is one of the person's own (CalcioM made it), so the open kit may be saved over}.
async fn sider_ziel_antwort(Query(q): Query<HashMap<String, String>>) -> Response {
    let (set, kit) = (param(&q, "set"), param(&q, "kit")); // roh
    let Some(z) = sider_ziel(if set.trim().is_empty() { "_" } else { &set }, &kit) else { return Json(json!({"fehler": crate::inhalt::t("kit.w.kein_ziel")})).into_response() }; // roh
    let dateien = std::fs::read_dir(&z.kit).map(|d| d.flatten().count()).unwrap_or(0);
    let gk = zerlegen(&kit).map_or(false, |x| x.0.starts_with('g'));
    let alt = fl27::datei_ci(&z.kits, crate::id("map.txt")).and_then(|k| text_lesen(&k)).and_then(|t| karte_finden(&t, z.team)).map(|x| x.1);
    // what a new set can take over: the kit folders of the club's kits as they are read now (kit-server folders only)
    let kopie: Vec<String> = sperre(&SCAN).as_ref().filter(|(t, s)| *t == z.team && s.quelle == "kitserver").map(|(_, s)| s.kits.iter().filter(|k| k.quelle == "kitserver").map(|k| k.ordner.clone()).filter(|o| !o.eq_ignore_ascii_case(&kit)).collect()).unwrap_or_default(); // roh
    Json(json!({"pfad": z.kit.display().to_string(), "set_pfad": z.set.display().to_string(), "klub": z.klub.display().to_string(), "neu": z.neue, // roh
        "karte": format!("{}, \"{}\"", z.team, z.rel), "karte_alt": alt, "liste": if gk { "gk_order.ini" } else { "order.ini" }, // roh
        "vorhanden": z.kit.is_dir(), "dateien": dateien, "eigen": eigener_set(&z.set), // roh
        "offen": z.kit.is_dir() && offene_datei(|p| p.parent().map_or(false, |d| same(d, &z.kit))), // roh
        "sets": sets_von(&z.klub), "vorschlag": naechster_set(&z.klub, &param(&q, "saison")), "kopie": kopie})).into_response() // roh
}
/// One file of the new kit folder (the body is the file). Folders are made only where they are missing; a file of the
/// kit that is open (any file of the current scan) is never written; an existing file only with ueberschreiben=1.
async fn sider_datei_antwort(Query(q): Query<HashMap<String, String>>, body: axum::body::Bytes) -> Response {
    let (set, kit, name) = (param(&q, "set"), param(&q, "kit"), param(&q, "name")); // roh
    if set.trim().is_empty() || kit.trim().is_empty() || name.trim().is_empty() || sicherer_name(&name) != name.trim() { return (StatusCode::BAD_REQUEST, Json(json!({"fehler": "name"}))).into_response(); } // roh
    let Some(z) = sider_ziel(&set, &kit) else { return Json(json!({"fehler": crate::inhalt::t("kit.w.kein_ziel")})).into_response() }; // roh
    let ziel = z.kit.join(sicherer_name(&name));
    // a file of the open kit: an original stays untouched; the person's own CalcioM set (<season>_fantasy<n>) is
    // updated in place (with "Overwrite"), its first version kept as *.bak-calciom
    let offen = offene_datei(|p| p == ziel.as_path() || p.canonicalize().ok() == ziel.canonicalize().ok() && ziel.exists());
    if offen && !eigener_set(&z.set) { return Json(json!({"fehler": crate::tf!("kit.w.ist_original", ziel.display())})).into_response(); } // roh
    if ziel.exists() && !q.contains_key("ueberschreiben") { return Json(json!({"fehler": crate::tf!("kit.w.existiert", ziel.display())})).into_response(); } // roh
    if offen { sichern(&ziel); }
    let r = std::fs::create_dir_all(&z.kit).and_then(|_| std::fs::write(&ziel, &body));
    match r { Ok(()) => Json(json!({"ok": true, "pfad": ziel.display().to_string()})).into_response(), Err(e) => Json(json!({"fehler": e.to_string()})).into_response() } // roh
}
/// After the last file: with kopie=1 the other kit folders of the club's current kits are copied into the set (only those
/// not there yet, with the order files), the kit goes into the set's order.ini / gk_order.ini, map.txt names the set
/// for the team (old lines kept as comments; files backed up first), and the kits are read again.
async fn sider_fertig_antwort(Query(q): Query<HashMap<String, String>>) -> Response {
    let (set, kit) = (param(&q, "set"), param(&q, "kit")); // roh
    let Some(z) = sider_ziel(&set, &kit) else { return Json(json!({"fehler": crate::inhalt::t("kit.w.kein_ziel")})).into_response() }; // roh
    if !z.kit.is_dir() { return Json(json!({"fehler": crate::tf!("kit.m.ordner_leer", z.kit.display())})).into_response(); } // roh
    let name = z.kit.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let quelle = if q.contains_key("kopie") { sperre(&SCAN).as_ref().filter(|(t, s)| *t == z.team && s.quelle == "kitserver").and_then(|(_, s)| s.ordner.clone()) } else { None }; // roh
    let ergebnis = (|| -> std::io::Result<usize> {
        let mut kopiert = 0;
        for liste in [crate::id("order.ini"), crate::id("gk_order.ini")] {
            let op = fl27::datei_ci(&z.set, liste).unwrap_or_else(|| z.set.join(liste));
            let mut text = text_lesen(&op).unwrap_or_default();
            // the club's other kits: their folders and their place in the order files
            // (only into a set whose list is still empty: a set that has its kits is never filled up)
            if let Some(src) = quelle.as_ref().filter(|s| !same(s, &z.set) && text.trim().is_empty()) {
                if let Some(t) = fl27::datei_ci(src, liste).and_then(|p| text_lesen(&p)) {
                    for k in reihenfolge_namen(&t) {
                        let Some(von) = fl27::datei_ci(src, &k).filter(|d| d.is_dir()) else { continue };
                        let nach = z.set.join(sicherer_name(&k));
                        if !nach.exists() {
                            std::fs::create_dir_all(&nach)?;
                            for f in std::fs::read_dir(&von)?.flatten() { if f.path().is_file() { std::fs::copy(f.path(), nach.join(f.file_name()))?; } }
                            kopiert += 1;
                        }
                    }
                    if text.trim().is_empty() { text = t; }
                }
            }
            let gehoert = (liste == "gk_order.ini") == zerlegen(&name).map_or(false, |x| x.0.starts_with('g')); // roh
            let neu = if gehoert && !reihenfolge_hat(&text, &name) { reihenfolge_einfuegen(&text, &name) } else { text.clone() };
            if !neu.trim().is_empty() && Some(&neu) != text_lesen(&op).as_ref() { sichern(&op); std::fs::write(&op, neu)?; }
        }
        let mp = fl27::datei_ci(&z.kits, crate::id("map.txt")).unwrap_or_else(|| z.kits.join(crate::id("map.txt")));
        let alt = text_lesen(&mp).unwrap_or_default();
        if karte_finden(&alt, z.team).map(|x| x.1) != Some(z.rel.clone()) { sichern(&mp); std::fs::write(&mp, karte_setzen(&alt, z.team, &z.rel))?; }
        Ok(kopiert)
    })();
    // the page reads the kits again right after this answer (/api/team?neu=1), so nothing is read twice here
    match ergebnis {
        Ok(k) => Json(json!({"ok": true, "karte": format!("{}, \"{}\"", z.team, z.rel), "liste": if zerlegen(&name).map_or(false, |x| x.0.starts_with('g')) { "gk_order.ini" } else { "order.ini" }, "kopiert": k})).into_response(), // roh
        Err(e) => Json(json!({"fehler": e.to_string()})).into_response(), // roh
    }
}
fn same(a: &Path, b: &Path) -> bool { a.canonicalize().ok().zip(b.canonicalize().ok()).map_or(a == b, |(x, y)| x == y) }

/// The page signals that the KIT view is drawn (the embedded window may now be shown): {"an": true}.
async fn bereit_setzen(Json(b): Json<Value>) -> Response {
    // the height of the browser's own title bar in pixels (measured by the page): cut off above the view
    if let Some(k) = b["kopf"].as_u64() { KOPF.store(k.min(200) as u32, Relaxed); } // roh
    BEREIT.store(b["an"].as_bool().unwrap_or(true), Relaxed); // roh
    Json(json!({"ok": true})).into_response() // roh
}
/// Full screen of the embedded view (the whole CalcioM window): {"an": true|false}; tells whether the view is embedded
/// (else the page uses the browser's own full screen).
async fn vollbild_setzen(Json(b): Json<Value>) -> Response {
    VOLLBILD.store(b["an"].as_bool().unwrap_or(false), Relaxed); // roh
    Json(json!({"eingebettet": eingebettet()})).into_response() // roh
}
/// The page with the career's theme already in it: no flash of the studio's own red theme while it loads.
fn seite_mit_lage() -> String {
    let lage = sperre(&LAGE).clone().unwrap_or(Value::Null);
    let boot = format!("<script>window.__CALCIOM={};</script>", lage.to_string().replace("</", "<\\/")); // roh
    SEITE.replacen("<html lang=\"en\">", "<html lang=\"en\" class=\"calciom calciom-boot\">", 1).replacen("<head>", &format!("<head>\n{boot}"), 1) // roh
}

// ---------------------------------------------------------------- the window: embedded in CalcioM (Windows), else its own
/// The view has drawn its kits (set by the page), so the embedded window is shown.
static BEREIT: AtomicBool = AtomicBool::new(false);
/// Full screen asked by the page: the embedded window covers the whole CalcioM window.
static VOLLBILD: AtomicBool = AtomicBool::new(false);
/// Height of the app window's title bar (Edge draws it itself), cut off by the frame around the embedded window.
static KOPF: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Where the KIT page wants the view this frame (window pixels: x, y, w, h); None hides it.
static WUNSCH: Mutex<Option<(i32, i32, i32, i32)>> = Mutex::new(None);
pub fn vollbild() -> bool { VOLLBILD.load(Relaxed) }
/// Called by the KIT page every frame it is shown (and no window lies over it).
pub fn platz(r: (i32, i32, i32, i32)) { *sperre(&WUNSCH) = Some(r); }

/// What the KIT page shows under the view.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Anzeige { Aus, Laedt, Eingebettet, Fenster }
pub fn anzeige() -> Anzeige {
    let e = sperre(&ein::EIN);
    if e.kind != 0 { return if e.sichtbar { Anzeige::Eingebettet } else { Anzeige::Laedt }; }
    if e.seit.is_some() { return Anzeige::Laedt; }
    if e.fenster { return Anzeige::Fenster; }
    Anzeige::Aus
}
pub fn eingebettet() -> bool { sperre(&ein::EIN).kind != 0 }
/// Once per frame from the main loop: puts the embedded window where the KIT page wants it, or hides it.
pub fn takt() {
    let wunsch = sperre(&WUNSCH).take();
    ein::takt(wunsch);
}

/// Opens the studio: an app window of Edge / Chrome / Chromium with its own profile, made a child window of CalcioM
/// (Windows: Win32, Linux: X11; it moves, hides and closes with CalcioM). Without such a browser, or where the window
/// cannot be embedded (macOS, a pure Wayland session), its own window or the default browser.
pub fn oeffnen() -> Result<(), String> {
    let url = format!("http://127.0.0.1:{}/", starten()?); // roh
    ein::oeffnen(&url)
}

/// The embedding, the same on every system; `sys` does the window work (Win32 or X11), `sys::Fenster` is a window id.
mod ein {
    use super::*;
    use std::time::{Duration, Instant};
    #[cfg(windows)]
    use super::win as sys;
    #[cfg(target_os = "linux")]
    use super::x11 as sys;
    #[cfg(not(any(windows, target_os = "linux")))]
    use super::keins as sys;

    /// The browser window (0 = none yet), the frame around it (a child window of CalcioM that cuts off the browser's
    /// own title bar), since when it is searched, shown or not, the place it was put.
    pub struct Ein { pub kind: u64, rahmen: u64, pub seit: Option<Instant>, eingehaengt: Option<Instant>, pub sichtbar: bool, rechteck: (i32, i32, i32, i32, u32), pub fenster: bool, takt: u64 }
    pub static EIN: Mutex<Ein> = Mutex::new(Ein { kind: 0, rahmen: 0, seit: None, eingehaengt: None, sichtbar: false, rechteck: (0, 0, 0, 0, 0), fenster: false, takt: 0 });

    pub fn oeffnen(url: &str) -> Result<(), String> {
        {
            let e = sperre(&EIN);
            if (e.kind != 0 && sys::lebt(e.kind)) || e.seit.is_some() { return Ok(()); }
        }
        // its own profile: a browser process of its own (not a tab of the person's browser), nothing of theirs is touched
        let profil = fl27::datenordner().join(crate::id("kit_browser"));
        let _ = std::fs::create_dir_all(&profil);
        if sys::KANN {
            for k in sys::browser() {
                let ok = std::process::Command::new(&k).arg(format!("--app={url}")).arg(format!("--user-data-dir={}", profil.display())) // roh
                    .args(["--no-first-run", "--no-default-browser-check", "--disable-sync", "--disable-features=Translate,TranslateUI", "--lang=en", "--window-position=-32000,-32000", "--window-size=1200,800"]) // roh
                    .args(sys::EXTRA).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().is_ok();
                if ok { BEREIT.store(false, Relaxed); VOLLBILD.store(false, Relaxed); let mut e = sperre(&EIN); e.seit = Some(Instant::now()); e.fenster = false; return Ok(()); }
            }
        }
        sperre(&EIN).fenster = true;
        sys::anderswo(url)
    }
    pub fn takt(wunsch: Option<(i32, i32, i32, i32)>) {
        let mut e = sperre(&EIN);
        if e.kind == 0 && e.seit.is_none() { return; }
        e.takt += 1;
        if e.kind != 0 && e.takt % 30 == 0 && !sys::lebt(e.kind) {
            if e.rahmen != 0 { sys::weg(e.rahmen); }
            e.kind = 0; e.rahmen = 0; e.sichtbar = false; e.eingehaengt = None; VOLLBILD.store(false, Relaxed);
        }
        if let Some(t0) = e.seit {
            if e.takt % 6 == 0 {
                let titel = vec![crate::id("CalcioM KIT").to_string(), format!("127.0.0.1:{}", PORT.load(Relaxed))]; // roh
                if let (Some(p), Some(k)) = (sys::eigenes(), sys::browserfenster(&titel)) {
                    let r = sys::rahmen(p);
                    sys::einhaengen(k, if r != 0 { r } else { p });
                    e.kind = k; e.rahmen = r; e.seit = None; e.eingehaengt = Some(Instant::now()); e.sichtbar = false; e.rechteck = (0, 0, 0, 0, 0);
                } else if t0.elapsed() > Duration::from_secs(30) {
                    // not found (another system, Wayland): it stays a window of its own, on the screen
                    e.seit = None; e.fenster = true;
                    if let Some(k) = sys::browserfenster(&titel) { sys::zeigen(k, true); sys::setzen(k, (60, 60, 1500, 900)); }
                }
            }
        }
        if e.kind == 0 { return; }
        // shown once the page has drawn its kits (at the latest after 15 s, should the page never say so)
        let bereit = BEREIT.load(Relaxed) || e.eingehaengt.map_or(true, |t| t.elapsed() > Duration::from_secs(15));
        let aussen = if e.rahmen != 0 { e.rahmen } else { e.kind };
        match wunsch.filter(|_| bereit) {
            Some(r) => {
                let kopf = if e.rahmen != 0 { KOPF.load(Relaxed) } else { 0 };
                let soll = (r.0, r.1, r.2.max(1), r.3.max(1), kopf);
                if soll != e.rechteck || !e.sichtbar {
                    sys::setzen(aussen, (soll.0, soll.1, soll.2, soll.3));
                    // the browser inside the frame, its own title bar above the frame's top edge (cut off)
                    if e.rahmen != 0 { sys::setzen(e.kind, (0, -(kopf as i32), soll.2, soll.3 + kopf as i32)); }
                    e.rechteck = soll;
                }
                if !e.sichtbar { sys::zeigen(aussen, true); e.sichtbar = true; }
            }
            None => if e.sichtbar { sys::zeigen(aussen, false); e.sichtbar = false; },
        }
    }
}

/// Without Edge/Chrome: the default browser.
fn standardbrowser(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    let r = { use std::os::windows::process::CommandExt; std::process::Command::new("cmd").args(["/C", "start", "", url]).creation_flags(0x0800_0000).spawn() }; // roh
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url).spawn(); // roh
    #[cfg(not(any(windows, target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn(); // roh
    r.map(|_| ()).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- Win32
#[cfg(windows)]
mod win {
    type Hwnd = isize;
    #[link(name = "user32")]
    extern "system" { // roh
        fn EnumWindows(cb: unsafe extern "system" fn(Hwnd, isize) -> i32, l: isize) -> i32; // roh
        fn GetWindowThreadProcessId(h: Hwnd, pid: *mut u32) -> u32;
        fn GetWindowTextW(h: Hwnd, s: *mut u16, n: i32) -> i32;
        fn GetClassNameW(h: Hwnd, s: *mut u16, n: i32) -> i32;
        fn IsWindowVisible(h: Hwnd) -> i32;
        fn IsWindow(h: Hwnd) -> i32;
        fn SetParent(c: Hwnd, p: Hwnd) -> Hwnd;
        fn GetWindowLongPtrW(h: Hwnd, i: i32) -> isize;
        fn SetWindowLongPtrW(h: Hwnd, i: i32, v: isize) -> isize;
        fn SetWindowPos(h: Hwnd, nach: Hwnd, x: i32, y: i32, w: i32, hh: i32, f: u32) -> i32;
        fn ShowWindow(h: Hwnd, c: i32) -> i32;
        fn CreateWindowExW(ex: u32, klasse: *const u16, name: *const u16, stil: u32, x: i32, y: i32, w: i32, h: i32, eltern: Hwnd, menue: isize, inst: isize, p: *const std::ffi::c_void) -> Hwnd;
        fn DestroyWindow(h: Hwnd) -> i32;
    }
    pub const KANN: bool = true;
    pub const EXTRA: [&str; 0] = [];
    pub fn browser() -> Vec<std::path::PathBuf> {
        let mut v = vec![];
        for e in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] { // roh
            if let Ok(b) = std::env::var(e) {
                let b = std::path::PathBuf::from(b);
                v.push(b.join(r"Microsoft\Edge\Application\msedge.exe")); // roh
                v.push(b.join(r"Google\Chrome\Application\chrome.exe")); // roh
            }
        }
        v.into_iter().filter(|k| k.is_file()).collect()
    }
    pub fn anderswo(url: &str) -> Result<(), String> { super::standardbrowser(url) }
    struct Suche { pid: u32, eigen: bool, titel: Vec<String>, fund: Hwnd }
    fn text(h: Hwnd, klasse: bool) -> String {
        let mut b = [0u16; 256];
        let n = unsafe { if klasse { GetClassNameW(h, b.as_mut_ptr(), 256) } else { GetWindowTextW(h, b.as_mut_ptr(), 256) } };
        String::from_utf16_lossy(&b[..n.clamp(0, 256) as usize])
    }
    unsafe extern "system" fn rueckruf(h: Hwnd, l: isize) -> i32 { // roh
        let s = &mut *(l as *mut Suche);
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, &mut pid);
        let treffer = if s.eigen { pid == s.pid && IsWindowVisible(h) != 0 && !text(h, false).is_empty() }
            else { pid != s.pid && text(h, true) == "Chrome_WidgetWin_1" && { let t = text(h, false); s.titel.iter().any(|x| t.contains(x.as_str())) } }; // roh
        if treffer { s.fund = h; 0 } else { 1 }
    }
    fn suchen(eigen: bool, titel: &[String]) -> Option<u64> {
        let mut s = Suche { pid: std::process::id(), eigen, titel: titel.to_vec(), fund: 0 };
        unsafe { EnumWindows(rueckruf, &mut s as *mut Suche as isize); }
        (s.fund != 0).then_some(s.fund as u64)
    }
    pub fn eigenes() -> Option<u64> { suchen(true, &[]) }
    pub fn browserfenster(titel: &[String]) -> Option<u64> { suchen(false, titel) }
    pub fn lebt(h: u64) -> bool { unsafe { IsWindow(h as Hwnd) != 0 } }
    pub fn weg(h: u64) { unsafe { DestroyWindow(h as Hwnd); } }
    pub fn zeigen(h: u64, an: bool) { unsafe { ShowWindow(h as Hwnd, if an { 8 } else { 0 }); } } // SW_SHOWNA / SW_HIDE
    pub fn setzen(h: u64, r: (i32, i32, i32, i32)) { unsafe { SetWindowPos(h as Hwnd, 0, r.0, r.1, r.2.max(1), r.3.max(1), 0x0004 | 0x0010); } }
    /// The frame: a plain hidden child window of CalcioM (class STATIC) that the browser window sits in.
    pub fn rahmen(eltern: u64) -> u64 {
        const WS_CHILD: u32 = 0x4000_0000; const WS_CLIPCHILDREN: u32 = 0x0200_0000; const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
        let klasse: Vec<u16> = "STATIC\0".encode_utf16().collect(); // roh
        unsafe { CreateWindowExW(0, klasse.as_ptr(), std::ptr::null(), WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS, 0, 0, 10, 10, eltern as Hwnd, 0, 0, std::ptr::null()) as u64 }
    }
    pub fn einhaengen(kind: u64, eltern: u64) {
        const GWL_STYLE: i32 = -16;
        const WS_CHILD: u32 = 0x4000_0000; const WS_POPUP: u32 = 0x8000_0000; const WS_CAPTION: u32 = 0x00C0_0000; const WS_THICKFRAME: u32 = 0x0004_0000;
        const WS_SYSMENU: u32 = 0x0008_0000; const WS_MINIMIZEBOX: u32 = 0x0002_0000; const WS_MAXIMIZEBOX: u32 = 0x0001_0000; const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
        let k = kind as Hwnd;
        unsafe {
            ShowWindow(k, 0);
            let st = GetWindowLongPtrW(k, GWL_STYLE) as u32;
            let neu = (st & !(WS_POPUP | WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX)) | WS_CHILD | WS_CLIPSIBLINGS;
            SetWindowLongPtrW(k, GWL_STYLE, neu as isize);
            SetParent(k, eltern as Hwnd);
            SetWindowPos(k, 0, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0004 | 0x0010 | 0x0020); // no size, move, z-order, activate; frame changed
            ShowWindow(k, 8); // visible inside the hidden frame: the page keeps drawing
        }
    }
}

// ---------------------------------------------------------------- X11 (Linux; CalcioM's window is an X11 window, under Wayland through XWayland)
#[cfg(target_os = "linux")]
mod x11 {
    use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CStr};
    type Display = c_void;
    type Window = c_ulong;
    /// libX11 loaded at run time (as the window library does): no X11 headers or -dev package needed to build.
    struct X {
        dpy: *mut Display,
        root: unsafe extern "C" fn(*mut Display) -> Window, // roh
        query_tree: unsafe extern "C" fn(*mut Display, Window, *mut Window, *mut Window, *mut *mut Window, *mut c_uint) -> c_int, // roh
        free: unsafe extern "C" fn(*mut c_void) -> c_int, // roh
        fetch_name: unsafe extern "C" fn(*mut Display, Window, *mut *mut c_char) -> c_int, // roh
        intern_atom: unsafe extern "C" fn(*mut Display, *const c_char, c_int) -> c_ulong, // roh
        get_property: unsafe extern "C" fn(*mut Display, Window, c_ulong, c_long, c_long, c_int, c_ulong, *mut c_ulong, *mut c_int, *mut c_ulong, *mut c_ulong, *mut *mut u8) -> c_int, // roh
        reparent: unsafe extern "C" fn(*mut Display, Window, Window, c_int, c_int) -> c_int, // roh
        move_resize: unsafe extern "C" fn(*mut Display, Window, c_int, c_int, c_uint, c_uint) -> c_int, // roh
        map: unsafe extern "C" fn(*mut Display, Window) -> c_int, // roh
        unmap: unsafe extern "C" fn(*mut Display, Window) -> c_int, // roh
        create: unsafe extern "C" fn(*mut Display, Window, c_int, c_int, c_uint, c_uint, c_uint, c_ulong, c_ulong) -> Window, // roh
        destroy: unsafe extern "C" fn(*mut Display, Window) -> c_int, // roh
        attrs: unsafe extern "C" fn(*mut Display, Window, *mut [u8; 256]) -> c_int, // roh
        flush: unsafe extern "C" fn(*mut Display) -> c_int, // roh
        sync: unsafe extern "C" fn(*mut Display, c_int) -> c_int, // roh
    }
    unsafe impl Send for X {}
    static XLIB: std::sync::OnceLock<Option<std::sync::Mutex<X>>> = std::sync::OnceLock::new();
    /// Errors of our own calls (a window that went away) are ignored instead of ending the program (Xlib's default).
    unsafe extern "C" fn kein_abbruch(_: *mut Display, _: *mut c_void) -> c_int { 0 } // roh
    fn x() -> Option<std::sync::MutexGuard<'static, X>> {
        XLIB.get_or_init(|| unsafe {
            let lib = ["libX11.so.6\0", "libX11.so\0"].iter().map(|n| libc::dlopen(n.as_ptr() as *const c_char, libc::RTLD_NOW)).find(|h| !h.is_null())?; // roh
            let f = |n: &str| { let c = std::ffi::CString::new(n).ok()?; let p = libc::dlsym(lib, c.as_ptr()); (!p.is_null()).then_some(p) };
            macro_rules! hol { ($n:expr) => { std::mem::transmute(f($n)?) } }
            let open: unsafe extern "C" fn(*const c_char) -> *mut Display = hol!("XOpenDisplay"); // roh
            let fehler: unsafe extern "C" fn(Option<unsafe extern "C" fn(*mut Display, *mut c_void) -> c_int>) -> *mut c_void = hol!("XSetErrorHandler"); // roh
            let dpy = open(std::ptr::null());
            if dpy.is_null() { return None; }
            fehler(Some(kein_abbruch));
            Some(std::sync::Mutex::new(X {
                dpy, root: hol!("XDefaultRootWindow"), query_tree: hol!("XQueryTree"), free: hol!("XFree"), fetch_name: hol!("XFetchName"), // roh
                intern_atom: hol!("XInternAtom"), get_property: hol!("XGetWindowProperty"), reparent: hol!("XReparentWindow"), // roh
                move_resize: hol!("XMoveResizeWindow"), map: hol!("XMapWindow"), unmap: hol!("XUnmapWindow"), create: hol!("XCreateSimpleWindow"), // roh
                destroy: hol!("XDestroyWindow"), attrs: hol!("XGetWindowAttributes"), flush: hol!("XFlush"), sync: hol!("XSync"), // roh
            }))
        }).as_ref().map(|m| m.lock().unwrap_or_else(|e| e.into_inner()))
    }
    /// Only where an X display is there (X11, or XWayland under Wayland).
    pub const KANN: bool = true;
    /// Chromium on Wayland would open a Wayland window, which cannot be embedded: X11 like CalcioM.
    pub const EXTRA: [&str; 1] = ["--ozone-platform=x11"]; // roh
    pub fn browser() -> Vec<std::path::PathBuf> {
        if x().is_none() { return vec![]; }
        let pfad = std::env::var("PATH").unwrap_or_default();
        let mut v = vec![];
        for b in ["microsoft-edge", "microsoft-edge-stable", "google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "brave-browser"] { // roh
            if let Some(p) = pfad.split(':').map(|d| std::path::Path::new(d).join(b)).find(|p| p.is_file()) { v.push(p); }
        }
        v
    }
    pub fn anderswo(url: &str) -> Result<(), String> { super::standardbrowser(url) }
    unsafe fn pid_von(x: &X, w: Window, atom: c_ulong) -> Option<u32> {
        let (mut typ, mut format, mut n, mut rest, mut daten) = (0, 0, 0, 0, std::ptr::null_mut());
        if (x.get_property)(x.dpy, w, atom, 0, 1, 0, 6 /* XA_CARDINAL */, &mut typ, &mut format, &mut n, &mut rest, &mut daten) != 0 || daten.is_null() { return None; }
        let pid = if n >= 1 && format == 32 { Some(*(daten as *const c_ulong) as u32) } else { None };
        (x.free)(daten as *mut c_void);
        pid
    }
    unsafe fn name_von(x: &X, w: Window) -> String {
        let mut n: *mut c_char = std::ptr::null_mut();
        if (x.fetch_name)(x.dpy, w, &mut n) == 0 || n.is_null() { return String::new(); }
        let s = CStr::from_ptr(n).to_string_lossy().to_string();
        (x.free)(n as *mut c_void);
        s
    }
    /// Every window below `w` (window managers put the program windows into frames of their own).
    unsafe fn baum(x: &X, w: Window, tiefe: u32, out: &mut Vec<Window>) {
        if tiefe > 4 { return; }
        let (mut r, mut p, mut kinder, mut n) = (0, 0, std::ptr::null_mut(), 0u32);
        if (x.query_tree)(x.dpy, w, &mut r, &mut p, &mut kinder, &mut n) == 0 || kinder.is_null() { return; }
        let v: Vec<Window> = std::slice::from_raw_parts(kinder, n as usize).to_vec();
        (x.free)(kinder as *mut c_void);
        for k in v { out.push(k); baum(x, k, tiefe + 1, out); }
    }
    fn finden(eigen: bool, titel: &[String]) -> Option<u64> {
        let x = x()?;
        unsafe {
            let atom = (x.intern_atom)(x.dpy, "_NET_WM_PID\0".as_ptr() as *const c_char, 0); // roh
            let mut alle = vec![];
            baum(&x, (x.root)(x.dpy), 0, &mut alle);
            let ich = std::process::id();
            alle.into_iter().find(|&w| {
                let name = name_von(&x, w);
                if name.is_empty() { return false; }
                let pid = pid_von(&x, w, atom);
                if eigen { pid == Some(ich) } else { pid != Some(ich) && titel.iter().any(|t| name.contains(t.as_str())) }
            }).map(|w| w as u64)
        }
    }
    pub fn eigenes() -> Option<u64> { finden(true, &[]) }
    pub fn browserfenster(titel: &[String]) -> Option<u64> { finden(false, titel) }
    pub fn lebt(h: u64) -> bool { x().map_or(false, |x| unsafe { let mut a = [0u8; 256]; (x.attrs)(x.dpy, h as Window, &mut a) != 0 }) }
    pub fn weg(h: u64) { if let Some(x) = x() { unsafe { (x.destroy)(x.dpy, h as Window); (x.flush)(x.dpy); } } }
    pub fn zeigen(h: u64, an: bool) { if let Some(x) = x() { unsafe { if an { (x.map)(x.dpy, h as Window); } else { (x.unmap)(x.dpy, h as Window); } (x.flush)(x.dpy); } } }
    pub fn setzen(h: u64, r: (i32, i32, i32, i32)) { if let Some(x) = x() { unsafe { (x.move_resize)(x.dpy, h as Window, r.0, r.1, r.2.max(1) as c_uint, r.3.max(1) as c_uint); (x.flush)(x.dpy); } } }
    /// The frame: a plain child window of CalcioM's window (not mapped yet) that the browser window sits in.
    pub fn rahmen(eltern: u64) -> u64 { x().map_or(0, |x| unsafe { let w = (x.create)(x.dpy, eltern as Window, 0, 0, 10, 10, 0, 0, 0); (x.flush)(x.dpy); w as u64 }) }
    pub fn einhaengen(kind: u64, eltern: u64) {
        if let Some(x) = x() {
            unsafe {
                (x.unmap)(x.dpy, kind as Window);
                (x.sync)(x.dpy, 0);
                (x.reparent)(x.dpy, kind as Window, eltern as Window, 0, 0);
                (x.map)(x.dpy, kind as Window); // visible inside the unmapped frame: the page keeps drawing
                (x.flush)(x.dpy);
            }
        }
    }
}

// ---------------------------------------------------------------- other systems: a window of its own
#[cfg(not(any(windows, target_os = "linux")))]
mod keins {
    pub const KANN: bool = false;
    pub const EXTRA: [&str; 0] = [];
    pub fn browser() -> Vec<std::path::PathBuf> { vec![] }
    pub fn anderswo(url: &str) -> Result<(), String> {
        for b in ["Google Chrome", "Microsoft Edge", "Chromium"] { // roh
            if std::process::Command::new("open").args(["-na", b, "--args", &format!("--app={url}")]).spawn().is_ok() { return Ok(()); } // roh
        }
        super::standardbrowser(url)
    }
    pub fn eigenes() -> Option<u64> { None }
    pub fn browserfenster(_: &[String]) -> Option<u64> { None }
    pub fn lebt(_: u64) -> bool { false }
    pub fn weg(_: u64) {}
    pub fn zeigen(_: u64, _: bool) {}
    pub fn setzen(_: u64, _: (i32, i32, i32, i32)) {}
    pub fn rahmen(_: u64) -> u64 { 0 }
    pub fn einhaengen(_: u64, _: u64) {}
}



#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kit_ordner_namen() {
        assert_eq!(zerlegen("p1"), Some(("p1".into(), "".into(), None)));
        assert_eq!(zerlegen("P1xUEFA"), Some(("p1".into(), "xUEFA".into(), None)));
        assert_eq!(zerlegen("p2_2627"), Some(("p2".into(), "".into(), Some("2627".into()))));
        assert_eq!(zerlegen("g1xepl_2526"), Some(("g1".into(), "xepl".into(), Some("2526".into()))));
        assert_eq!(zerlegen("p1x2"), Some(("p1".into(), "x2".into(), None)));
        assert_eq!(zerlegen("gk_order.ini"), None);
        assert_eq!(zerlegen("Prva NL"), None);
        assert_eq!(bezeichnung("p1"), "HOME");
        assert_eq!(bezeichnung("g2"), "GK AWAY");
        assert_eq!(saison_kurz(2026), "26/27");
        assert_eq!(saison_kurz(2099), "99/00");
    }
    #[test]
    fn karten_und_spieldateien() {
        let t = "\u{feff}# SP Football life\n71581, \"_FL26Megapack\\Bangladesh\\Abahani\"   # FL26 Mod Studio\n101,Real Madrid\n";
        assert_eq!(karte_finden(t, 71581), Some((2, "_FL26Megapack\\Bangladesh\\Abahani".into())));
        assert_eq!(karte_finden(t, 101), Some((3, "Real Madrid".into())));
        assert_eq!(karte_finden(t, 5), None);
        assert_eq!(spiel_name("common/character0/model/character/uniform/texture/u0101p1.ftex"), Some((101, "p1".into())));
        assert_eq!(spiel_name("u71687g2_back.ftex"), Some((71687, "g2".into())));
        assert_eq!(spiel_name("UniColor.bin"), None);
    }
    /// order.ini of kits.lua: the new folder goes to the end of the default collection, never into [uefa] and the like.
    #[test]
    fn reihenfolge() {
        assert_eq!(reihenfolge_einfuegen("p1\r\np2\r\np3\r\n", "p1_2627"), "p1\r\np2\r\np3\r\np1_2627\r\n");
        assert_eq!(reihenfolge_einfuegen("", "g1_2627"), "g1_2627\r\n");
        assert_eq!(reihenfolge_einfuegen("p1\np2\n[uefa]\np1xuefa\n", "p4"), "p1\np2\np4\n[uefa]\np1xuefa\n");
        assert_eq!(reihenfolge_einfuegen("[uefa]\np1xuefa\n", "p1"), "p1\n[uefa]\np1xuefa\n");
        assert!(reihenfolge_hat("p1\r\nP2 ; away\r\n", "p2"));
        assert!(!reihenfolge_hat("p1\n[uefa]\np2\n", "p2"));
        assert_eq!(sicherer_name("SuperSport HNL"), "SuperSport HNL");
        assert_eq!(karte_setzen("# map\r\n71687, \"a\\b\"\r\n1203, \"x\\y\"  # old\r\n\r\n", 1203, "w\\l\\c\\2627_fantasy1"),
            "# map\r\n71687, \"a\\b\"\r\n# CalcioM (before): 1203, \"x\\y\"  # old\r\n1203, \"w\\l\\c\\2627_fantasy1\"   # CalcioM\r\n");
        assert_eq!(karte_finden(&karte_setzen("1203, \"old\"\n", 1203, "new"), 1203).map(|x| x.1), Some("new".to_string()));
        // a map that starts with a BOM: its first line is still recognised (and commented out); the last line counts
        assert_eq!(karte_setzen("\u{feff}101, \"Test\\Arsenal\"\r\n", 101, "w\\s"), "# CalcioM (before): 101, \"Test\\Arsenal\"\r\n101, \"w\\s\"   # CalcioM\r\n");
        assert_eq!(karte_finden("101, \"a\"\n101, \"b\"\n", 101), Some((2, "b".to_string())));
        assert_eq!(reihenfolge_namen("p1\r\n; c\r\n[uefa]\r\np1xuefa\r\n"), ["p1", "p1xuefa"]);
        assert_eq!(sicherer_name("..\\x/y:"), "_x_y_");
        // the person's own sets may be saved over, the packs' kits never
        assert!(eigener_set(Path::new("kits/W/L/Sunderland AFC/2627_fantasy1")));
        assert!(eigener_set(Path::new("2627_Fantasy12")));
        assert!(eigener_set(Path::new("2627_fantasy")));
        assert!(!eigener_set(Path::new("kits/Premier League/Sunderland")));
        assert!(!eigener_set(Path::new("p2_2627")));
        assert!(!eigener_set(Path::new("x2627_fantasy1")));
    }
    /// A kit server folder like FL27's content/kits: the club found by its team id, its kit folders and the report.
    #[test]
    fn kitserver_ordner() {
        let d = std::env::temp_dir().join(format!("calciom_kits_{}", std::process::id()));
        let team = d.join("content/kits/Liga/Klub");
        for k in ["p1", "p1xuefa", "p2_2627", "g1"] { std::fs::create_dir_all(team.join(k)).unwrap(); std::fs::write(team.join(k).join(format!("u0123{}.ftex", &k[..2])), b"x").unwrap(); }
        std::fs::write(d.join("content/kits/map.txt"), "123, \"Liga\\Klub\"\n").unwrap();
        std::fs::write(d.join("content/kits/KIT_LOGO_REPORT.xml"), "<clubs/>").unwrap();
        let w = kitserver_wurzeln(&d);
        assert_eq!(w.len(), 1);
        let o = ordner_ci(&w[0], "Liga\\Klub").unwrap();
        let mut dateien = vec![];
        let kits = kit_ordner(&o, &mut dateien);
        assert_eq!(kits.iter().map(|k| k.ordner.as_str()).collect::<Vec<_>>(), ["g1", "p1", "p1xuefa", "p2_2627"]);
        assert_eq!(dateien.len(), 4);
        assert!(bericht_finden(&w[0], &o).is_some());
        let _ = std::fs::remove_dir_all(&d);
    }
    /// A chosen folder: only what lies below it can be read.
    #[test]
    fn gewaehlter_ordner_bleibt_drin() {
        let d = std::env::temp_dir().join(format!("calciom_wahl_{}", std::process::id()));
        std::fs::create_dir_all(d.join("kits/Klub/p1")).unwrap();
        std::fs::write(d.join("geheim.txt"), b"x").unwrap();
        std::fs::write(d.join("kits/Klub/p1/u0101p1.png"), b"x").unwrap();
        let w = d.join("kits").canonicalize().unwrap();
        assert_eq!(unterhalb(&w, ""), Some(w.clone()));
        assert!(unterhalb(&w, "Klub/p1/u0101p1.png").is_some_and(|p| p.is_file()));
        assert_eq!(unterhalb(&w.join("Klub/p1/u0101p1.png"), ""), Some(w.join("Klub/p1/u0101p1.png")));
        assert_eq!(unterhalb(&w.join("Klub/p1/u0101p1.png"), "../u0101p1.png"), None);
        for r in ["..", "../geheim.txt", "Klub/../../geheim.txt", "/etc", "fehlt"] { assert_eq!(unterhalb(&w, r), None, "{r}"); }
        #[cfg(unix)]
        { std::os::unix::fs::symlink(&d, w.join("raus")).unwrap(); assert_eq!(unterhalb(&w, "raus/geheim.txt"), None); }
        let _ = std::fs::remove_dir_all(&d);
    }
    /// /api/sponsoren: chest, sleeve and back from the contracts, the investor, and the database with logo files.
    #[test]
    fn api_sponsoren_form() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        c.wirtschaft_an();
        let v = sponsoren_json(Some(&sponsoren_lage(&c)));
        for k in ["brust", "aermel", "ruecken", "investor", "vertraege", "liste"] { assert!(v.get(k).is_some(), "{k}"); }
        let haupt = c.wi.vertraege.iter().find(|s| s.art == 0).map(|s| s.name.clone());
        assert_eq!(v["brust"].as_str().map(String::from), haupt);
        assert!(v["liste"].as_array().is_some_and(|l| l.len() > 100 && l[0]["name"].is_string()));
        let leer = sponsoren_json(None);
        assert!(leer["brust"].is_null() && leer["liste"].as_array().is_some_and(|l| !l.is_empty()));
    }
}
