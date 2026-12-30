//! Real Football Intelligence: the FL27 gameplay modules (public repo FabianZettl/calciom-gameplay-modules) installed,
//! updated, removed and set from Settings › Gameplay (Fabian 29.12.). Everything about a module comes from its description
//! file (<module>.json beside the .lua): files, checksums, sider.ini line, values, defaults, changed addresses. Written
//! only while FL27 and Sider are closed, with a backup that one button brings back. Other people's mods are only read.
use crate::fl27::{ini_bytes, ini_text, sha256_hex};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

const QUELLE: &str = "https://api.github.com/repos/FabianZettl/calciom-gameplay-modules/releases/latest";
const DOWNLOAD: &str = "https://github.com/FabianZettl/calciom-gameplay-modules/releases/download/";
/// The modules in the order their lines load well in sider.ini; one not listed comes last.
const REIHE: [&str; 3] = ["calciom-passing-shooting", "calciom-football-ai", "calciom-movement-control"]; // roh
/// Older versions crash FL27 at its start: never installed, never brought back from a backup.
const MINDEST: [(&str, &str); 2] = [("calciom-football-ai", "1.0.1"), ("calciom-movement-control", "1.0.1")]; // roh
/// Switches that only measure for the modules' makers: never shown, never written.
const MESSEN: [(&str, &str); 1] = [("KeeperAI", "count_only")]; // roh

fn t(k: &str) -> &'static str { crate::inhalt::t(k) }
fn zu_alt(id: &str, version: &str) -> bool { MINDEST.iter().any(|m| m.0 == id && crate::update::neuer(m.1, version)) }

// ---------------------------------------------------------------- the description file
#[derive(Clone, PartialEq, Debug)]
pub enum Art { Schalter, Regler { min: f64, max: f64, schritt: f64 }, Auswahl(Vec<(String, String)>), Taste }
/// One value of a module's ini. `wahlfrei`: its line is commented out until the person sets it, the level decides then.
#[derive(Clone, Debug)]
pub struct Wert { pub teil: String, pub key: String, pub art: Art, pub vorgabe: String, pub name: String, pub text: String, pub bestaetigt: bool, pub wahlfrei: bool }
#[derive(Clone, Debug)]
struct Datei { pfad: String, groesse: usize, sha: String, behalten: bool }
/// An old single module this one takes the place of.
#[derive(Clone, Debug)]
struct Vorgaenger { lua: String, dateien: Vec<String>, teil: String }
#[derive(Clone, Debug)]
pub struct Modul {
    pub id: String, pub name: String, pub version: String, pub text: String, pub werte: Vec<Wert>,
    lua: String, json: String, braucht: Vec<(String, String)>, dateien: Vec<Datei>, vorgaenger: Vec<Vorgaenger>, stellen: Vec<(u64, u64)>, spieldateien: Vec<String>,
}
/// Below SiderAddons/modules and nowhere else.
fn pfad_ok(p: &str) -> bool { p.starts_with("modules/") && !p.contains(['\\', ':']) && Path::new(p).components().all(|c| matches!(c, Component::Normal(_))) }
impl Modul {
    fn lesen(json: &str, roh: &[u8]) -> Result<Modul, String> {
        let v: serde_json::Value = serde_json::from_slice(roh).map_err(|e| format!("{json}: {e}"))?;
        if v["format"].as_u64() != Some(1) { return Err(t("ui.rfi.fehler.format").into()); }
        Self::aus_json(json, &v).ok_or_else(|| crate::tf!("ui.rfi.fehler.beschreibung", json))
    }
    fn aus_json(json: &str, v: &serde_json::Value) -> Option<Modul> {
        let s = |x: &serde_json::Value, k: &str| x[k].as_str().map(str::to_string);
        // numbers as the file writes them: 1, 0.05, 1.0
        let z = |x: &serde_json::Value| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string());
        let liste = |x: &serde_json::Value| x.as_array().cloned().unwrap_or_default();
        let zahl = |x: &serde_json::Value| u64::from_str_radix(x.as_str()?.trim_start_matches("0x"), 16).ok(); // roh
        let (id, version) = (s(v, crate::id("id"))?, s(v, crate::id("version"))?);
        let mut werte = vec![];
        for w in liste(&v["settings"]) {
            let art = match w["type"].as_str()? {
                "switch" => Art::Schalter,
                "slider" => {
                    let (min, max, schritt) = (w["min"].as_f64()?, w["max"].as_f64()?, w["step"].as_f64()?);
                    if min >= max || schritt <= 0.0 { return None; }
                    Art::Regler { min, max, schritt }
                }
                "choice" => Art::Auswahl(liste(&w["choices"]).iter().map(|c| Some((z(&c["value"]), s(c, crate::id("name"))?))).collect::<Option<Vec<_>>>()?),
                "key" | "modifiers" => Art::Taste, // roh
                _ => continue, // a kind this CalcioM does not know: it stays in the ini
            };
            let (teil, key, vorgabe) = (s(&w, crate::id("section")).unwrap_or_default(), s(&w, crate::id("key"))?, z(&w["default"]));
            if MESSEN.contains(&(teil.as_str(), key.as_str())) { continue; }
            werte.push(Wert { art, vorgabe, name: s(&w, crate::id("name")).unwrap_or_else(|| key.clone()), text: s(&w, crate::id("text")).unwrap_or_default(),
                bestaetigt: w["confirmed"].as_bool().unwrap_or(false), wahlfrei: w["optional"].as_bool().unwrap_or(false), teil, key });
        }
        let dateien: Vec<Datei> = liste(&v["files"]).iter().map(|d| Some(Datei { pfad: s(d, crate::id("path")).filter(|p| pfad_ok(p))?, groesse: d["size"].as_u64()? as usize, sha: s(d, crate::id("sha256"))?, behalten: d["keep_user_values"].as_bool().unwrap_or(false) })).collect::<Option<_>>()?;
        let lua = modul_zeile(v["sider_ini_lines"][0].as_str()?)?.0.to_string();
        if !dateien.iter().any(|d| d.pfad == format!("modules/{lua}")) { return None; }
        Some(Modul {
            name: s(v, crate::id("name"))?, text: s(v, crate::id("text")).unwrap_or_default(), json: json.to_string(), lua, dateien, werte,
            braucht: v["requires"]["sider_ini"].as_object().into_iter().flatten().map(|(k, x)| (k.clone(), z(x))).collect(),
            vorgaenger: liste(&v["replaces"]).iter().filter_map(|a| Some(Vorgaenger { lua: modul_zeile(a["sider_ini_line"].as_str()?)?.0.to_string(), dateien: liste(&a["files"]).iter().filter_map(|f| f.as_str().filter(|f| pfad_ok(f)).map(str::to_string)).collect(), teil: s(a, "ini_section")? })).collect(),
            stellen: liste(&v["patches"]).iter().filter_map(|p| Some((zahl(&p["address"])?, p["length"].as_u64()?))).collect(),
            spieldateien: liste(&v["game_files"]).iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
            id, version,
        })
    }
    pub fn ini(&self) -> Option<&str> { self.dateien.iter().find(|d| d.behalten).map(|d| d.pfad.as_str()) }
    /// The few values shown first: every part's main switch and level, and a part's only value.
    pub fn vorn(&self, w: &Wert) -> bool { matches!(w.key.as_str(), "enabled" | "level") || self.werte.iter().filter(|x| x.teil == w.teil).count() == 1 } // roh
}
fn sortieren(m: &mut [Modul]) { m.sort_by_key(|m| REIHE.iter().position(|r| *r == m.id).unwrap_or(REIHE.len())); }

// ---------------------------------------------------------------- ini text: only the value changes, every other byte stays
fn zeilen(text: &str) -> Vec<String> { text.split_inclusive('\n').map(str::to_string).collect() }
fn umbruch(text: &str) -> &'static str { if text.contains(crate::id("\r\n")) { crate::id("\r\n") } else { crate::id("\n") } }
/// Where the value of `name = value ; comment` stands.
fn wert_ort(z: &str) -> Option<std::ops::Range<usize>> {
    let ab = z.find('=')? + 1;
    let roh = z[ab..].split(';').next()?.trim_end_matches(['\r', '\n']);
    let von = ab + roh.len() - roh.trim_start().len();
    Some(von..von + roh.trim().len())
}
fn name_von(z: &str) -> Option<&str> { let n = z.split_once('=')?.0.trim(); (!n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then_some(n) }
fn teil_von(z: &str) -> Option<&str> { Some(z.trim_start().strip_prefix('[')?.split_once(']')?.0) }
fn wert_setzen(z: &mut String, v: &str) {
    let Some(r) = wert_ort(z) else { return };
    let luecke = z[..r.start].ends_with('='); // "key =" without a space
    z.replace_range(r, &if luecke { format!(" {v}") } else { v.to_string() });
}
/// A line of our own at `at`.
fn einsetzen(z: &mut Vec<String>, at: usize, zeile: &str, nl: &str) {
    if at > 0 && !z[at - 1].ends_with('\n') { z[at - 1].push_str(nl); }
    z.insert(at, format!("{zeile}{nl}"));
}
/// The line of a value (the last one counts, as in the modules), the line where it is commented out (";name = 1", a remark
/// has a space there), and the end of its section.
fn ort(z: &[String], teil: &str, key: &str) -> (Option<usize>, Option<usize>, Option<usize>) {
    let (mut an, mut aus, mut ende, mut drin) = (None, None, teil.is_empty().then_some(0), teil.is_empty());
    for (i, l) in z.iter().enumerate() {
        if let Some(x) = teil_von(l) { drin = x == teil; }
        if !drin || l.trim().is_empty() { continue; }
        ende = Some(i + 1);
        if name_von(l) == Some(key) { an = Some(i); }
        if l.trim_start().strip_prefix(';').filter(|r| !r.starts_with(char::is_whitespace)).and_then(name_von) == Some(key) { aus = Some(i); }
    }
    (an, aus, ende)
}
pub fn ini_wert(text: &str, teil: &str, key: &str) -> Option<String> {
    let z = zeilen(text);
    let l = &z[ort(&z, teil, key).0?];
    wert_ort(l).map(|r| l[r].to_string())
}
/// The text with the value set, or (None) its line commented out. A missing line goes to the end of its section.
pub fn ini_setzen(text: &str, teil: &str, key: &str, neu: Option<&str>, bemerkung: &str) -> String {
    let (mut z, nl) = (zeilen(text), umbruch(text));
    match (neu, ort(&z, teil, key)) {
        (None, (Some(i), ..)) => { let p = z[i].len() - z[i].trim_start().len(); z[i].insert(p, ';'); }
        (None, _) => {}
        (Some(v), (Some(i), ..)) => wert_setzen(&mut z[i], v),
        (Some(v), (None, Some(i), _)) => { let p = z[i].len() - z[i].trim_start().len(); z[i].remove(p); wert_setzen(&mut z[i], v); }
        (Some(v), (None, None, ende)) => {
            let at = ende.unwrap_or_else(|| { let n = z.len(); einsetzen(&mut z, n, &format!("[{teil}]"), nl); n + 1 });
            einsetzen(&mut z, at, &if bemerkung.is_empty() { format!("{key} = {v}") } else { format!("{key} = {v} ; {bemerkung}") }, nl);
        }
    }
    z.concat()
}
/// The same value, however it is written (0.6 and 0.60).
fn gleicher_wert(a: &str, b: &str) -> bool { match (a.parse::<f64>(), b.parse::<f64>()) { (Ok(x), Ok(y)) => (x - y).abs() < 1e-9, _ => a == b } }
/// The values of an old single module into its section, with the remark its successor leaves itself (take_over in the .lua):
/// then it does not do it again.
fn uebernehmen(text: &str, teil: &str, alt: &str, alt_name: &str) -> String {
    const MARKE: &str = "; values taken over from"; // roh
    let mut drin = false;
    if zeilen(text).iter().any(|l| { if let Some(x) = teil_von(l) { drin = x == teil; } drin && l.contains(MARKE) }) { return text.to_string(); }
    let mut neu = text.to_string();
    for l in alt.lines() { if let (Some(k), Some(r)) = (name_von(l), wert_ort(l)) { neu = ini_setzen(&neu, teil, k, Some(&l[r]), ""); } }
    let mut z = zeilen(&neu);
    if let Some(i) = z.iter().position(|l| teil_von(l) == Some(teil)) { einsetzen(&mut z, i + 1, &format!("{MARKE} {alt_name}"), umbruch(text)); }
    z.concat()
}
/// The ini for the new version: a new one as delivered; an existing one keeps its values and only gets the names it lacks,
/// what the installed version already knew as that version had it, new ones with their default.
fn ini_fuer(m: &Modul, geliefert: &str, vorhanden: Option<&str>, alt: Option<&Modul>) -> String {
    let mut text = vorhanden.unwrap_or(geliefert).to_string();
    for w in m.werte.iter().filter(|w| !w.wahlfrei) {
        if ini_wert(&text, &w.teil, &w.key).is_some() { continue; }
        let frueher = alt.filter(|_| vorhanden.is_some()).and_then(|a| a.werte.iter().find(|x| x.teil == w.teil && x.key == w.key)).map(|x| &x.vorgabe);
        text = ini_setzen(&text, &w.teil, &w.key, Some(frueher.unwrap_or(&w.vorgabe)), &w.text);
    }
    text
}
/// May this value go into the file?
fn gueltig(w: &Wert, v: &str) -> bool {
    match &w.art {
        Art::Schalter => v == "0" || v == "1",
        Art::Regler { min, max, .. } => v.parse::<f64>().is_ok_and(|x| x >= *min - 1e-9 && x <= *max + 1e-9),
        Art::Auswahl(a) => a.iter().any(|x| x.0 == v),
        Art::Taste => false, // no menu yet: the keys are set in the ini
    }
}
/// A value the file holds but the module does not allow: shown as it is, never changed silently.
pub fn fremder_wert(w: &Wert, v: &str) -> bool { w.art != Art::Taste && !gueltig(w, v) && !(matches!(w.art, Art::Schalter | Art::Auswahl(_)) && v.parse::<f64>().is_ok_and(|x| gueltig(w, &x.to_string()))) }

// ---------------------------------------------------------------- sider.ini
/// The file of a `lua.module = "…"` line, and whether the line is active.
fn modul_zeile(z: &str) -> Option<(&str, bool)> {
    let r = z.trim_start();
    let k = r.trim_start_matches([';', '#']).trim_start();
    let n = k.strip_prefix("lua.module")?.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?.split_once('"')?.0;
    Some((n, k.len() == r.len()))
}
fn gleiche_datei(a: &str, b: &str) -> bool { a.replace('\\', "/").eq_ignore_ascii_case(&b.replace('\\', "/")) }
fn ist(z: &str, namen: &[String], nur_aktiv: bool) -> bool { modul_zeile(z).is_some_and(|(n, an)| (an || !nur_aktiv) && namen.iter().any(|x| gleiche_datei(x, n))) }
fn einzug(z: &str) -> &str { &z[..z.len() - z.trim_start().len()] }
fn auskommentiert(z: &str) -> String { format!("{};{}", einzug(z), z.trim_start()) }
/// `k = v` as an active line: a wrong value changes, a commented line is switched on, else a new one before the modules.
fn schluessel(z: &mut Vec<String>, k: &str, v: &str, nl: &str) {
    let ist_k = |r: &str| r.strip_prefix(k).is_some_and(|r| r.trim_start().starts_with('='));
    let mut da = false;
    for l in z.iter_mut().filter(|l| ist_k(l.trim_start())) { da = true; if wert_ort(l).is_some_and(|r| &l[r] != v) { wert_setzen(l, v); } }
    if da { return; }
    if let Some(l) = z.iter_mut().find(|l| ist_k(l.trim_start().trim_start_matches([';', '#']).trim_start())) {
        *l = format!("{}{}", einzug(l), l.trim_start().trim_start_matches([';', '#']).trim_start());
        wert_setzen(l, v);
        return;
    }
    let at = z.iter().position(|l| modul_zeile(l).is_some()).unwrap_or(z.len());
    let e = z.get(at).map_or("", |l| einzug(l)).to_string();
    einsetzen(z, at, &format!("{e}{k} = {v}"), nl);
}
/// sider.ini with the module's line once, in the place of the first line of `alte` (these are commented out), else in the
/// good order beside our other modules, else below the last module. `reihe`: the files of our modules in that order.
fn sider_ein(text: &str, m: &Modul, reihe: &[String], alte: &[String]) -> String {
    let (mut z, nl) = (zeilen(text), umbruch(text));
    let mut da = false;
    // ours stays where it is; a second one and switched-off copies go
    z.retain(|l| match modul_zeile(l) { Some((n, an)) if gleiche_datei(n, &m.lua) => { let bleibt = an && !da; da |= an; bleibt } _ => true });
    let mut platz = None;
    for (i, l) in z.iter_mut().enumerate() { if ist(l, alte, true) { *l = auskommentiert(l); platz = platz.or(Some(i)); } }
    if !da {
        let r = reihe.iter().position(|x| gleiche_datei(x, &m.lua)).unwrap_or(reihe.len());
        let at = platz.or_else(|| z.iter().rposition(|l| ist(l, &reihe[..r], true)).map(|i| i + 1))
            .or_else(|| z.iter().position(|l| ist(l, reihe.get(r + 1..).unwrap_or(&[]), true)))
            .or_else(|| z.iter().rposition(|l| modul_zeile(l).is_some_and(|x| x.1)).map(|i| i + 1)).unwrap_or(z.len());
        let e = [at, at.wrapping_sub(1)].iter().filter_map(|&i| z.get(i)).find(|l| modul_zeile(l).is_some()).map_or("", |l| einzug(l)).to_string();
        einsetzen(&mut z, at, &format!("{e}lua.module = \"{}\"", m.lua), nl);
    }
    for (k, v) in &m.braucht { schluessel(&mut z, k, v, nl); }
    z.concat()
}
/// sider.ini with the lines of `namen` as they were in `vorher`; every other line stays as it is now.
fn sider_zurueck(jetzt: &str, vorher: &str, namen: &[String]) -> String {
    let (mut z, nl) = (zeilen(jetzt), umbruch(jetzt));
    z.retain(|l| !ist(l, namen, false));
    let v = zeilen(vorher);
    for (i, l) in v.iter().enumerate().filter(|(_, l)| ist(l, namen, false)) {
        // below the module it stood under
        let at = v[..i].iter().rev().filter(|a| modul_zeile(a).is_some()).find_map(|a| z.iter().position(|x| x.trim_end() == a.trim_end())).map(|p| p + 1)
            .or_else(|| z.iter().position(|x| modul_zeile(x).is_some())).unwrap_or(z.len());
        einsetzen(&mut z, at, l.trim_end(), nl);
    }
    z.concat()
}

// ---------------------------------------------------------------- the release on GitHub
/// What the newest release offers: its modules and their files by path below SiderAddons.
pub struct Angebot { pub module: Vec<Modul>, dateien: BTreeMap<String, Vec<u8>> }
/// The release's zips with their SHA-256 as GitHub states it. By the list, never by name (the names carry versions); other
/// files of the release are left alone.
fn zips(v: &serde_json::Value, basis: &str) -> Result<Vec<(String, String, String)>, String> {
    let mut aus = vec![];
    for a in v["assets"].as_array().into_iter().flatten() {
        let (Some(name), Some(url)) = (a["name"].as_str(), a["browser_download_url"].as_str()) else { continue };
        if !name.to_ascii_lowercase().ends_with(crate::id(".zip")) || !url.starts_with(basis) { continue; }
        let sha = a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).filter(|d| d.len() == 64).ok_or_else(|| crate::tf!("ui.rfi.fehler.summe", name))?; // roh
        aus.push((name.to_string(), url.to_string(), sha.to_ascii_lowercase()));
    }
    if aus.is_empty() { Err(t("ui.rfi.fehler.release").into()) } else { Ok(aus) }
}
impl Angebot {
    fn aus_zips(zips: &[Vec<u8>]) -> Result<Angebot, String> {
        let (mut dateien, mut module): (BTreeMap<String, Vec<u8>>, Vec<Modul>) = Default::default();
        for d in zips {
            let mut hier: BTreeMap<String, Vec<u8>> = BTreeMap::new();
            crate::kifoto::zip_lesen(d, "", &mut |name, roh| { if pfad_ok(name) { hier.insert(name.to_string(), roh); } Ok(()) })?;
            for (p, roh) in hier.iter().filter(|(p, _)| p.ends_with(crate::id(".json")) && p.matches('/').count() == 1) {
                let m = Modul::lesen(p, roh)?;
                // the newest wins when a zip with everything still holds an older one
                if zu_alt(&m.id, &m.version) || module.iter().any(|x| x.id == m.id && !crate::update::neuer(&m.version, &x.version)) { continue; }
                for f in m.dateien.iter().map(|f| &f.pfad).chain([&m.json]) { if let Some(b) = hier.get(f) { dateien.insert(f.clone(), b.clone()); } }
                module.retain(|x| x.id != m.id);
                module.push(m);
            }
        }
        sortieren(&mut module);
        if module.is_empty() { return Err(t("ui.rfi.fehler.release").into()); }
        Ok(Angebot { module, dateien })
    }
    fn holen() -> Result<Angebot, String> {
        // CALCIOM_RFI_QUELLE: another release description, for previews and checks
        let eigen = std::env::var("CALCIOM_RFI_QUELLE").ok();
        let v: serde_json::Value = serde_json::from_slice(&crate::pakete::holen(eigen.as_deref().unwrap_or(QUELLE))?).map_err(|e| e.to_string())?;
        let mut roh = vec![];
        for (name, url, sha) in zips(&v, if eigen.is_some() { "" } else { DOWNLOAD })? {
            let b = crate::pakete::holen(&url)?;
            if sha256_hex(&b) != sha { return Err(crate::tf!("ui.rfi.fehler.summe", name)); }
            roh.push(b);
        }
        Self::aus_zips(&roh)
    }
}

// ---------------------------------------------------------------- what is there
#[derive(Clone, Debug)]
pub struct Eingebaut { pub modul: Modul, pub aktiv: bool, pub werte: Vec<Option<String>> }
/// Something in sider.ini that does not go together with the modules.
#[derive(Clone, PartialEq, Debug)]
pub enum Fund {
    /// An old single module of ours still loads.
    Alt(String),
    /// The same module twice.
    Doppelt(String),
    /// Another mod names an address one of our modules changes (module name).
    Speicher(String, String),
    /// A livecpk folder with some of the game files our module brings (module name, how many).
    Dateien(String, String, usize),
}
/// A default that changed with an update while the person's value is still the old one.
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct NeueVorgabe { pub id: String, pub teil: String, pub key: String, pub alt: String, pub neu: String }
#[derive(Clone, Debug, Default)]
pub struct Lage { pub ordner: bool, pub da: Vec<Eingebaut>, pub funde: Vec<Fund>, pub neue_vorgaben: Vec<NeueVorgabe>, pub zurueck: bool }

fn sider_lesen(s: &Path) -> Result<String, String> { let p = s.join("sider.ini"); std::fs::read(&p).map(|b| ini_text(&b).0).map_err(|e| format!("{}: {e}", p.display())) }
fn aktive(ini: &str) -> Vec<String> { ini.lines().filter_map(modul_zeile).filter(|x| x.1).map(|x| x.0.to_string()).collect() }
/// The modules whose description lies in the game's modules folder.
fn eingebaute(s: &Path) -> Vec<Modul> {
    let mut v: Vec<Modul> = std::fs::read_dir(s.join(crate::id("modules"))).into_iter().flatten().flatten().filter_map(|e| {
        let n = e.file_name().to_string_lossy().to_string();
        if !n.ends_with(crate::id(".json")) { return None; }
        let m = Modul::lesen(&format!("modules/{n}"), &std::fs::read(e.path()).ok()?).ok()?;
        (m.id.starts_with("calciom-") && s.join("modules").join(&m.lua).is_file()).then_some(m) // roh
    }).collect();
    sortieren(&mut v);
    v
}
fn staende(s: &Path, m: &Modul) -> Vec<Option<String>> {
    let ini = m.ini().and_then(|p| std::fs::read(s.join(p)).ok()).map(|b| ini_text(&b).0).unwrap_or_default();
    m.werte.iter().map(|w| ini_wert(&ini, &w.teil, &w.key)).collect()
}
/// A path whatever its upper and lower case (the lines come from Windows).
fn pfad_ci(ab: &Path, rel: &str) -> Option<PathBuf> { rel.split(['/', '\\']).filter(|x| !x.is_empty() && *x != ".").try_fold(ab.to_path_buf(), |p, x| crate::fl27::datei_ci(&p, x)) }
/// The addresses 0x14……… a module's text names.
fn adressen(d: &[u8]) -> Vec<u64> {
    d.windows(11).enumerate().filter(|(i, w)| w[0] == b'0' && w[1] | 32 == b'x' && w[2..].iter().all(u8::is_ascii_hexdigit) && !d.get(i + 11).is_some_and(u8::is_ascii_hexdigit))
        .filter_map(|(_, w)| u64::from_str_radix(std::str::from_utf8(&w[2..]).ok()?, 16).ok()).filter(|a| a >> 28 == 0x14).collect()
}
/// Judged by content, without a list of other people's mods. A named address may also only be read, and a module that
/// searches its addresses goes unseen: hints, no verdicts.
fn funde(s: &Path, ini: &str, module: &[Modul]) -> Vec<Fund> {
    let mut v: Vec<Fund> = vec![];
    let mut gesehen: Vec<String> = vec![];
    for n in aktive(ini) {
        let doppelt = gesehen.iter().any(|x| gleiche_datei(x, &n));
        gesehen.push(n.clone());
        if module.iter().any(|m| gleiche_datei(&m.lua, &n)) { if doppelt { v.push(Fund::Doppelt(n)); } continue; }
        if doppelt { continue; }
        if module.iter().any(|m| m.vorgaenger.iter().any(|a| gleiche_datei(&a.lua, &n))) { v.push(Fund::Alt(n)); continue; }
        let Some(d) = pfad_ci(&s.join(crate::id("modules")), &n).and_then(|p| std::fs::read(p).ok()) else { continue };
        let a = adressen(&d);
        let Some(m) = module.iter().find(|m| m.stellen.iter().any(|(ab, l)| a.iter().any(|x| x >= ab && *x < ab + l))) else { continue };
        // our own modules from before their English names say so in their first line
        v.push(if d.starts_with(b"-- CalcioM ") { Fund::Alt(n) } else { Fund::Speicher(n, m.name.clone()) });
    }
    for m in module.iter().filter(|m| !m.spieldateien.is_empty()) {
        for w in crate::fl27::aktive_wurzeln(s) {
            let n = m.spieldateien.iter().filter(|f| pfad_ci(&w, f).is_some()).count();
            if n > 0 { v.push(Fund::Dateien(w.strip_prefix(s.join(crate::id("livecpk"))).unwrap_or(&w).display().to_string(), m.name.clone(), n)); }
        }
    }
    v
}
pub fn lage(s: &Path, ablage: &Path, angebot: Option<&Angebot>) -> Lage {
    let Ok(ini) = sider_lesen(s) else { return Lage::default() };
    let an = aktive(&ini);
    let da = eingebaute(s);
    let mut alle = da.clone();
    alle.extend(angebot.iter().flat_map(|a| &a.module).filter(|m| !da.iter().any(|d| d.id == m.id)).cloned());
    let da: Vec<Eingebaut> = da.into_iter().map(|m| Eingebaut { aktiv: an.iter().any(|n| gleiche_datei(n, &m.lua)), werte: staende(s, &m), modul: m }).collect();
    let mut l = Lage { ordner: true, funde: funde(s, &ini, &alle), zurueck: letzte(ablage, s).is_some(), neue_vorgaben: vec![], da };
    l.neue_vorgaben = vorgaben_lesen(ablage).into_iter()
        // not after going back to a version that does not want them
        .filter(|n| l.da.iter().filter(|e| e.modul.id == n.id).flat_map(|e| &e.modul.werte).any(|w| w.teil == n.teil && w.key == n.key && gleicher_wert(&w.vorgabe, &n.neu)))
        .filter(|n| l.wert(&n.id, &n.teil, &n.key).is_some_and(|w| gleicher_wert(w, &n.alt))).collect();
    l
}
impl Lage {
    fn wert(&self, id: &str, teil: &str, key: &str) -> Option<&str> {
        let e = self.da.iter().find(|e| e.modul.id == id)?;
        e.werte[e.modul.werte.iter().position(|w| w.teil == teil && w.key == key)?].as_deref()
    }
}
impl Eingebaut {
    pub fn gesperrt(&self) -> bool { zu_alt(&self.modul.id, &self.modul.version) }
    /// Its line in sider.ini is missing, switched off or there twice: installing the same version again mends that.
    pub fn zu_richten(&self, funde: &[Fund]) -> bool { !self.aktiv || funde.iter().any(|f| matches!(f, Fund::Doppelt(n) if gleiche_datei(n, &self.modul.lua))) }
    /// What a value counts as now; a name the ini lacks has its default.
    pub fn stand<'a>(&'a self, i: usize) -> &'a str { self.werte[i].as_deref().unwrap_or(&self.modul.werte[i].vorgabe) }
}

// ---------------------------------------------------------------- backups
/// CalcioM's own folder for them; the game's folder stays clean.
pub fn ablage() -> PathBuf { crate::fl27::datenordner().join("rfi-sicherung") } // roh
/// What a backup folder holds: the game it belongs to, the lua.module files whose lines changed, each file and whether it
/// was there. `gesperrt`: a version that crashes the game was installed, so nobody goes back to it.
#[derive(serde::Serialize, serde::Deserialize)]
struct Inhalt { spiel: PathBuf, namen: Vec<String>, dateien: Vec<(String, bool)>, gesperrt: bool }
const INHALT: &str = "inhalt.json";
const ERLEDIGT: &str = "erledigt"; // roh
fn text_von(e: std::io::Error, p: &Path) -> String { format!("{}: {e}", p.display()) }
fn kopieren(von: &Path, nach: &Path) -> Result<(), String> {
    if let Some(o) = nach.parent() { std::fs::create_dir_all(o).map_err(|e| text_von(e, o))?; }
    std::fs::copy(von, nach).map(|_| ()).map_err(|e| text_von(e, von))
}
fn sichern(s: &Path, ablage: &Path, namen: Vec<String>, pfade: &[String]) -> Result<PathBuf, String> {
    let name = crate::fl27::zeit();
    let dir = (0..).map(|n| ablage.join(format!("{name}-{n:02}"))).find(|d| !d.exists()).unwrap();
    let dateien: Vec<(String, bool)> = pfade.iter().map(|p| (p.clone(), s.join(p).is_file())).collect();
    kopieren(&s.join("sider.ini"), &dir.join("sider.ini"))?;
    for (p, _) in dateien.iter().filter(|d| d.1) { kopieren(&s.join(p), &dir.join(p))?; }
    let gesperrt = eingebaute(s).iter().any(|m| zu_alt(&m.id, &m.version) && pfade.contains(&m.json));
    let i = Inhalt { spiel: s.to_path_buf(), namen, dateien, gesperrt };
    // last: a backup without it is not complete and never offered
    crate::fl27::atomic_write(&dir.join(INHALT), &serde_json::to_vec_pretty(&i).map_err(|e| e.to_string())?)?;
    Ok(dir)
}
fn inhalt(dir: &Path) -> Option<Inhalt> { serde_json::from_slice(&std::fs::read(dir.join(INHALT)).ok()?).ok() }
/// The newest backup of this game nobody went back to yet; None also when it would bring back a version that crashes.
fn letzte(ablage: &Path, s: &Path) -> Option<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(ablage).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    v.sort();
    let (dir, i) = v.into_iter().rev().filter(|d| !d.join(ERLEDIGT).exists()).find_map(|d| inhalt(&d).filter(|i| i.spiel == s).map(|i| (d, i)))?;
    (!i.gesperrt).then_some(dir)
}
/// Files and lines as the backup has them. What stands there now goes to <backup>/danach first, so nothing is lost.
fn wiederherstellen(s: &Path, dir: &Path) -> Result<(), String> {
    let i = inhalt(dir).ok_or_else(|| crate::tf!("ui.rfi.fehler.beschreibung", dir.display()))?;
    let danach = dir.join("danach"); // roh
    for (p, war) in &i.dateien {
        let (ziel, alt) = (s.join(p), dir.join(p));
        let (jetzt, vorher) = (std::fs::read(&ziel).ok(), std::fs::read(&alt).ok());
        // already as before, from a first try that did not get to the end: its copy in `danach` stays
        if jetzt.is_some() && jetzt == vorher { continue; }
        // values set since the update stay; the older module passes over names it does not know
        if *war && p.ends_with(crate::id(".ini")) && std::fs::read(dir.join(crate::id("ini-danach")).join(p)).ok().is_some_and(|d| jetzt.as_ref().is_some_and(|j| *j != d)) { continue; }
        if ziel.is_file() { kopieren(&ziel, &danach.join(p))?; }
        if *war { crate::fl27::atomic_write(&ziel, &std::fs::read(&alt).map_err(|e| text_von(e, &alt))?)?; } else { loeschen(&ziel)?; }
    }
    let vorher = ini_text(&std::fs::read(dir.join("sider.ini")).map_err(|e| text_von(e, dir))?).0;
    let nachher = std::fs::read(dir.join("sider-danach.ini")).ok().map(|b| ini_text(&b).0);
    // nobody changed it since: back to every byte; else only our lines
    crate::fl27::sider_ini_anwenden(s, s, |t| Ok(if t == vorher || nachher.as_deref() == Some(t) { vorher.clone() } else { sider_zurueck(t, &vorher, &i.namen) }))?;
    Ok(())
}
/// Deletes a file that is in the backup (or was not there before), and its folder when nothing else is in it.
fn loeschen(p: &Path) -> Result<(), String> {
    crate::fl27::wache(p);
    match std::fs::remove_file(p) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(text_von(e, p)), _ => {} }
    if let Some(o) = p.parent().filter(|o| o.file_name().is_some_and(|n| n != "modules")) { let _ = std::fs::remove_dir(o); }
    Ok(())
}

// ---------------------------------------------------------------- changes
/// Only while the game and Sider are closed; asked right before every change.
fn frei() -> Result<(), String> { if crate::fl27::fl27_pid().is_some() || crate::fl27::sider_offen() { Err(t("ui.rfi.fehler.offen").into()) } else { Ok(()) } }
/// Backup, change, and everything back when a step fails.
fn aendern(s: &Path, ablage: &Path, namen: Vec<String>, pfade: &[String], dateien: impl FnOnce() -> Result<(), String>, sider: impl Fn(&str) -> String) -> Result<(), String> {
    frei()?;
    let dir = sichern(s, ablage, namen, pfade)?;
    let r = dateien().and_then(|_| frei()).and_then(|_| crate::fl27::sider_ini_anwenden(s, s, |t| Ok(sider(t))).map(|_| ())).and_then(|_| kopieren(&s.join("sider.ini"), &dir.join("sider-danach.ini")))
        .and_then(|_| pfade.iter().filter(|p| p.ends_with(crate::id(".ini")) && s.join(p).is_file()).try_for_each(|p| kopieren(&s.join(p), &dir.join(crate::id("ini-danach")).join(p))));
    if let Err(e) = r {
        let z = wiederherstellen(s, &dir);
        // a failed way back keeps the backup on offer
        if z.is_ok() { let _ = std::fs::write(dir.join(ERLEDIGT), ""); }
        return Err(match z { Ok(()) => e, Err(z) => crate::tf!("ui.rfi.fehler.zurueck", e, z, dir.display()) });
    }
    Ok(())
}
/// Installs or updates a module of the offer. Returns the files of the person that were left alone.
pub fn einbauen(s: &Path, ablage: &Path, a: &Angebot, id: &str) -> Result<Vec<String>, String> {
    let m = a.module.iter().find(|m| m.id == id).ok_or_else(|| t("ui.rfi.fehler.release").to_string())?;
    let ini = sider_lesen(s)?;
    let da = eingebaute(s);
    let vorher = da.iter().find(|x| x.id == id);
    let (mut neu, mut behalten): (Vec<(String, Vec<u8>)>, Vec<String>) = (vec![], vec![]);
    let mut vorgaben = vorgaben_lesen(ablage);
    for d in &m.dateien {
        let b = a.dateien.get(&d.pfad).filter(|b| b.len() == d.groesse && sha256_hex(b) == d.sha).ok_or_else(|| crate::tf!("ui.rfi.fehler.summe", d.pfad))?;
        let alt = match std::fs::read(s.join(&d.pfad)) { Ok(b) => Some(b), Err(e) if e.kind() == std::io::ErrorKind::NotFound => None, Err(e) => return Err(text_von(e, &s.join(&d.pfad))) };
        let b = if d.behalten {
            let (vorhanden, utf8) = alt.as_deref().map(ini_text).map_or((None, true), |(t, u)| (Some(t), u));
            if let (Some(t), Some(v)) = (&vorhanden, vorher) {
                // a list not answered yet goes on, with what the new version wants
                for n in vorgaben.iter_mut().filter(|n| n.id == id) { if let Some(w) = m.werte.iter().find(|w| w.teil == n.teil && w.key == n.key) { n.neu = w.vorgabe.clone(); } }
                for n in neue_vorgaben(v, m, t) { if !vorgaben.iter().any(|x| x.id == n.id && x.teil == n.teil && x.key == n.key) { vorgaben.push(n); } }
                vorgaben.retain(|n| !gleicher_wert(&n.alt, &n.neu));
            }
            let mut text = ini_fuer(m, &ini_text(b).0, vorhanden.as_deref(), vorher);
            for v in &m.vorgaenger {
                let Some(p) = v.dateien.iter().find(|p| p.ends_with(crate::id(".ini"))) else { continue };
                if let Ok(x) = std::fs::read(s.join(p)) { text = uebernehmen(&text, &v.teil, &ini_text(&x).0, p.rsplit('/').next().unwrap_or(p)); }
            }
            ini_bytes(&text, utf8)
        } else {
            // a list the person may add to (derbies): one that is not as it was delivered stays
            let geliefert = |x: &[u8]| { let h = sha256_hex(x); h == d.sha || vorher.is_some_and(|v| v.dateien.iter().any(|y| y.pfad == d.pfad && y.sha == h)) };
            if d.pfad.ends_with(crate::id(".txt")) && alt.as_deref().is_some_and(|x| !geliefert(x)) { behalten.push(d.pfad.clone()); continue; }
            b.clone()
        };
        if alt.as_deref() != Some(&b[..]) { neu.push((d.pfad.clone(), b)); }
    }
    let json = a.dateien.get(&m.json).ok_or_else(|| t("ui.rfi.fehler.release").to_string())?;
    // last: with it the module counts as installed
    neu.push((m.json.clone(), json.clone()));
    let mut reihe = a.module.clone();
    reihe.extend(da.iter().filter(|d| !a.module.iter().any(|m| m.id == d.id)).cloned());
    sortieren(&mut reihe);
    let reihe: Vec<String> = reihe.into_iter().map(|m| m.lua).collect();
    let alte: Vec<String> = funde(s, &ini, std::slice::from_ref(m)).into_iter().filter_map(|f| match f { Fund::Alt(n) if !reihe.iter().any(|r| gleiche_datei(r, &n)) => Some(n), _ => None }).collect();
    let namen = [vec![m.lua.clone()], alte.clone()].concat();
    let pfade: Vec<String> = neu.iter().map(|x| x.0.clone()).collect();
    aendern(s, ablage, namen, &pfade, || neu.iter().try_for_each(|(p, b)| crate::fl27::atomic_write(&s.join(p), b)), |t| sider_ein(t, m, &reihe, &alte))?;
    vorgaben_schreiben(ablage, &vorgaben)?;
    Ok(behalten)
}
/// Takes a module out: its line and its files, the ini too; they are in the backup. Other lines stay.
pub fn entfernen(s: &Path, ablage: &Path, id: &str) -> Result<(), String> {
    let Some(m) = eingebaute(s).into_iter().find(|m| m.id == id) else { return Ok(()) };
    let pfade: Vec<String> = m.dateien.iter().map(|d| d.pfad.clone()).chain([m.json.clone()]).collect();
    let namen = vec![m.lua.clone()];
    aendern(s, ablage, namen.clone(), &pfade, || pfade.iter().try_for_each(|p| loeschen(&s.join(p))), |t| zeilen(t).into_iter().filter(|l| !ist(l, &namen, false)).collect())
}
/// Switches the lines of our old single modules off. Their files stay: a module installed later takes the values from them.
pub fn alte_aus(s: &Path, ablage: &Path, namen: Vec<String>) -> Result<(), String> {
    let n = namen.clone();
    aendern(s, ablage, namen, &[], || Ok(()), |t| zeilen(t).into_iter().map(|l| if ist(&l, &n, true) { auskommentiert(&l) } else { l }).collect())
}
/// The last change of installing, removing or switching off taken back.
pub fn zurueck(s: &Path, ablage: &Path) -> Result<(), String> {
    frei()?;
    let Some(dir) = letzte(ablage, s) else { return Ok(()) };
    wiederherstellen(s, &dir)?;
    std::fs::write(dir.join(ERLEDIGT), "").map_err(|e| text_von(e, &dir))
}
/// Sets values in a module's ini (None: the line of an optional value is commented out, its level decides again).
pub fn werte_setzen(s: &Path, ablage: &Path, m: &Modul, neu: &[(&Wert, Option<String>)]) -> Result<(), String> {
    frei()?;
    for (w, v) in neu { if !v.as_ref().map_or(w.wahlfrei, |v| gueltig(w, v)) { return Err(crate::tf!("ui.rfi.fehler.wert", w.name, v.as_deref().unwrap_or(""))); } }
    let rel = m.ini().ok_or_else(|| crate::tf!("ui.rfi.fehler.beschreibung", m.json))?;
    let p = s.join(rel);
    // read right before writing: the person or the module may have changed it
    let b = std::fs::read(&p).map_err(|e| text_von(e, &p))?;
    let (mut text, utf8) = ini_text(&b);
    for (w, v) in neu { text = ini_setzen(&text, &w.teil, &w.key, v.as_deref(), &w.text); }
    let aus = ini_bytes(&text, utf8);
    if aus == b { return Ok(()); }
    kopieren(&p, &ablage.join("werte-vorher").join(p.file_name().unwrap_or_default()))?; // roh
    crate::fl27::atomic_write(&p, &aus)
}

// ---------------------------------------------------------------- defaults that changed with an update
fn vorgaben_datei(ablage: &Path) -> PathBuf { ablage.join("neue-vorgaben.json") } // roh
fn vorgaben_lesen(ablage: &Path) -> Vec<NeueVorgabe> { std::fs::read(vorgaben_datei(ablage)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn vorgaben_schreiben(ablage: &Path, v: &[NeueVorgabe]) -> Result<(), String> { crate::fl27::atomic_write(&vorgaben_datei(ablage), &serde_json::to_vec(v).map_err(|e| e.to_string())?) }
/// Only values that still stand on the old default, also those the ini does not name; what the person changed is not on the list.
fn neue_vorgaben(alt: &Modul, neu: &Modul, ini: &str) -> Vec<NeueVorgabe> {
    neu.werte.iter().filter(|w| !w.wahlfrei && w.art != Art::Taste).filter_map(|w| {
        let a = &alt.werte.iter().find(|a| a.teil == w.teil && a.key == w.key)?.vorgabe;
        (!gleicher_wert(a, &w.vorgabe) && ini_wert(ini, &w.teil, &w.key).is_none_or(|x| gleicher_wert(&x, a))).then(|| NeueVorgabe { id: neu.id.clone(), teil: w.teil.clone(), key: w.key.clone(), alt: a.clone(), neu: w.vorgabe.clone() })
    }).collect()
}
/// The person's answer to the list: take the new defaults over, or keep the values. Either way the list is done.
pub fn vorgaben_antwort(s: &Path, ablage: &Path, l: &Lage, ja: bool) -> Result<(), String> {
    if ja {
        // asked again on what the files hold now: a value changed since then stays
        let jetzt = lage(s, ablage, None).neue_vorgaben;
        for e in &l.da {
            let v: Vec<(&Wert, Option<String>)> = jetzt.iter().filter(|n| n.id == e.modul.id).filter_map(|n| Some((e.modul.werte.iter().find(|w| w.teil == n.teil && w.key == n.key)?, Some(n.neu.clone())))).collect();
            if !v.is_empty() { werte_setzen(s, ablage, &e.modul, &v)?; }
        }
    }
    vorgaben_schreiben(ablage, &[])
}

// ---------------------------------------------------------------- the page's worker: one job at a time, never in the window's thread
pub enum Auftrag { Laden, Einbauen(String), Entfernen(String), AlteAus(Vec<String>), Zurueck, Vorgaben(bool) }
#[derive(Default)]
pub struct Zustand { pub begonnen: bool, pub arbeitet: bool, pub lage: Option<Arc<Lage>>, pub angebot: Option<Arc<Angebot>>, pub fehler: Option<String>, pub meldung: Option<(String, bool)> }
static ZUSTAND: Mutex<Option<Zustand>> = Mutex::new(None);
pub fn zustand<T>(f: impl FnOnce(&mut Zustand) -> T) -> T { f(ZUSTAND.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Zustand::default)) }
pub fn starten(a: Auftrag) {
    let Some((angebot, alt)) = zustand(|z| { if z.arbeitet { return None; } (z.arbeitet, z.begonnen, z.fehler) = (true, true, None); Some((z.angebot.clone(), z.lage.clone().unwrap_or_default())) }) else { return };
    std::thread::spawn(move || {
        let (s, ab) = (crate::fl27::sider(), ablage());
        let name = |id: &str| alt.da.iter().map(|e| &e.modul).chain(angebot.iter().flat_map(|a| &a.module)).find(|m| m.id == id).map_or(String::new(), |m| m.name.clone());
        let r: Result<String, String> = match a {
            Auftrag::Laden => {
                let l = lage(&s, &ab, angebot.as_deref());
                zustand(|z| z.lage = Some(Arc::new(l)));
                // tests and previews stay offline unless they name a source
                if std::env::var("CALCIOM_KARRIEREN").is_err() || std::env::var("CALCIOM_RFI_QUELLE").is_ok() {
                    match Angebot::holen() {
                        Ok(a) => zustand(|z| z.angebot = Some(Arc::new(a))),
                        Err(e) => { crate::fl27::log(&format!("RFI: {e}")); zustand(|z| z.fehler = Some(e)); } // roh
                    }
                }
                Ok(String::new())
            }
            Auftrag::Einbauen(id) => match &angebot {
                Some(a) => einbauen(&s, &ab, a, &id).map(|b| if b.is_empty() { crate::tf!("ui.rfi.fertig.ein", name(&id)) } else { crate::tf!("ui.rfi.fertig.behalten", name(&id), b.join(", ")) }),
                None => Err(t("ui.rfi.fehler.release").into()),
            },
            Auftrag::Entfernen(id) => entfernen(&s, &ab, &id).map(|_| crate::tf!("ui.rfi.fertig.aus", name(&id))),
            Auftrag::AlteAus(n) => alte_aus(&s, &ab, n).map(|_| t("ui.rfi.fertig.alte").into()),
            Auftrag::Zurueck => zurueck(&s, &ab).map(|_| t("ui.rfi.fertig.zurueck").into()),
            Auftrag::Vorgaben(ja) => vorgaben_antwort(&s, &ab, &alt, ja).map(|_| t(if ja { "ui.rfi.fertig.vorgaben" } else { "ui.rfi.fertig.werte_bleiben" }).into()),
        };
        if let Err(e) = &r { crate::fl27::log(&format!("RFI: {e}")); } // roh
        let l = lage(&s, &ab, zustand(|z| z.angebot.clone()).as_deref());
        zustand(|z| {
            z.lage = Some(Arc::new(l));
            z.arbeitet = false;
            z.meldung = match r { Ok(x) if x.is_empty() => None, Ok(x) => Some((x, true)), Err(e) => Some((e, false)) };
        });
    });
}
/// The values of a part that are not on their default, with it (None: the level decides again). Keys have no menu yet.
pub fn abweichungen<'a>(e: &'a Eingebaut, teil: &str) -> Vec<(&'a Wert, Option<String>)> {
    e.modul.werte.iter().zip(&e.werte).enumerate().filter(|(i, (w, da))| w.teil == teil && w.art != Art::Taste && if w.wahlfrei { da.is_some() } else { !gleicher_wert(e.stand(*i), &w.vorgabe) })
        .map(|(_, (w, _))| (w, (!w.wahlfrei).then(|| w.vorgabe.clone()))).collect()
}
/// Values set on the page: written at once, then read back from the file.
pub fn setzen(m: &Modul, neu: &[(&Wert, Option<String>)]) -> Result<(), String> {
    if zustand(|z| z.arbeitet) { return Err(t("ui.rfi.arbeitet").into()); }
    let s = crate::fl27::sider();
    let r = werte_setzen(&s, &ablage(), m, neu);
    let w = staende(&s, m);
    zustand(|z| if let Some(e) = z.lage.as_mut().and_then(|l| Arc::make_mut(l).da.iter_mut().find(|e| e.modul.id == m.id)) { e.werte = w; });
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A game folder and a backup folder of their own for one test.
    struct Probe(PathBuf);
    impl Probe {
        fn neu(name: &str, sider: &str) -> Probe {
            let p = Probe(std::env::temp_dir().join(format!("calciom-rfi-{name}-{}", std::process::id())));
            let _ = std::fs::remove_dir_all(&p.0);
            p.legen("sider.ini", sider);
            std::fs::create_dir_all(p.s().join("modules")).unwrap();
            p
        }
        fn s(&self) -> PathBuf { self.0.join("SiderAddons") }
        fn ab(&self) -> PathBuf { self.0.join("sicherung") }
        fn legen(&self, rel: &str, text: &str) { let f = self.s().join(rel); std::fs::create_dir_all(f.parent().unwrap()).unwrap(); std::fs::write(f, text).unwrap(); }
        fn text(&self, rel: &str) -> String { std::fs::read_to_string(self.s().join(rel)).unwrap() }
        /// Every file of the game folder with its content, without the copies of sider.ini beside it.
        fn alles(&self) -> BTreeMap<PathBuf, Vec<u8>> {
            let (mut v, mut o) = (BTreeMap::new(), vec![self.s()]);
            while let Some(d) = o.pop() { for e in std::fs::read_dir(d).unwrap().flatten() { let p = e.path(); if p.is_dir() { o.push(p); } else if !p.to_string_lossy().contains(".bak-calciom") { v.insert(p.clone(), std::fs::read(&p).unwrap()); } } }
            v
        }
    }
    impl Drop for Probe { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    /// A zip with stored files, as small as the reader allows.
    fn zip(dateien: &[(String, Vec<u8>)]) -> Vec<u8> {
        let (mut d, mut z) = (vec![], vec![]);
        let kurz = |n: usize| (n as u16).to_le_bytes();
        let lang = |n: usize| (n as u32).to_le_bytes();
        for (n, b) in dateien {
            let mut c = flate2::Crc::new();
            c.update(b);
            let ab = d.len();
            let kopf = [&[0u8; 6][..], &[0; 4], &lang(c.sum() as usize), &lang(b.len()), &lang(b.len()), &kurz(n.len()), &kurz(0)].concat(); // flags, method and time are 0
            d.extend([b"PK\x03\x04\x14\0".as_slice(), &kopf[2..], n.as_bytes(), b].concat());
            z.extend([b"PK\x01\x02\x14\0\x14\0".as_slice(), &kopf[2..], &[0; 10], &lang(ab), n.as_bytes()].concat());
        }
        let ab = d.len();
        d.extend(&z);
        d.extend([b"PK\x05\x06".as_slice(), &[0; 4], &kurz(dateien.len()), &kurz(dateien.len()), &lang(z.len()), &lang(ab), &kurz(0)].concat());
        d
    }
    const INI: &str = "; head\n[HumanAI]\nenabled = 1   ; main\n;ai_error = 1.8 ; by level\nruns = 1.0\n\n[KeeperAI]\nenabled = 1\nparry = 0\n";
    /// A Football AI of this version; `parry` is its default there.
    fn paket(version: &str, parry: u8, mehr: &str) -> Vec<u8> {
        let ini = INI.replace("parry = 0", &format!("parry = {parry}"));
        let dateien = [("modules/CalcioM_FootballAI.lua", format!("-- CalcioM Football AI {version}\n0x140001000")), ("modules/CalcioM_FootballAI.ini", ini), ("modules/CalcioM_Derbies.txt", format!("derbies {version}\n")), ("modules/CalcioM_BaseValues/a.bin", "a".into())];
        let liste: Vec<_> = dateien.iter().map(|(p, t)| serde_json::json!({ "path": p, "size": t.len(), "sha256": sha256_hex(t.as_bytes()), "keep_user_values": p.ends_with(".ini") })).collect();
        let w = |teil: &str, key: &str, art: &str, vorgabe: serde_json::Value| serde_json::json!({ "section": teil, "key": key, "type": art, "default": vorgabe, "name": key, "text": "words", "min": 0, "max": 4, "step": 0.05, "confirmed": true, "optional": key == "ai_error" });
        let mut werte = vec![w("HumanAI", "enabled", "switch", 1.into()), w("HumanAI", "ai_error", "slider", 1.8.into()), w("HumanAI", "runs", "slider", 1.0.into()), w("KeeperAI", "enabled", "switch", 1.into()), w("KeeperAI", "parry", "switch", parry.into())];
        if !mehr.is_empty() { werte.push(w("KeeperAI", mehr, "switch", 1.into())); }
        let json = serde_json::json!({ "format": 1, "id": "calciom-football-ai", "name": "Football AI", "version": version, "text": "", "requires": { "sider_ini": { "lua.enabled": "1", "luajit.ext.enabled": "1" } },
            "sider_ini_lines": ["lua.module = \"CalcioM_FootballAI.lua\""], "files": liste, "patches": [{ "address": "0x140001000", "length": 5 }], "game_files": ["common/match/constant/a.bin"], "settings": werte,
            "replaces": [{ "sider_ini_line": "lua.module = \"CalcioM_HumanAI.lua\"", "files": ["modules/CalcioM_HumanAI.lua", "modules/CalcioM_HumanAI.ini"], "ini_section": "HumanAI" }] });
        zip(&dateien.into_iter().map(|(p, t)| (p.to_string(), t.into_bytes())).chain([("modules/CalcioM_FootballAI.json".to_string(), json.to_string().into_bytes()), ("README.txt".into(), b"x".to_vec())]).collect::<Vec<_>>())
    }
    fn angebot(version: &str, parry: u8, mehr: &str) -> Angebot { Angebot::aus_zips(&[paket(version, parry, mehr)]).unwrap() }
    const ID: &str = "calciom-football-ai";
    const SIDER: &str = "[sider]\r\n\tlua.enabled = 1 ; on\r\n\t;luajit.ext.enabled = 0\r\n\t;--- mods ---\r\n\tlua.module = \"other\\a.lua\"\r\n\t;lua.module = \"off.lua\"\r\n\toverlay.enabled = 1\r\n";

    #[test]
    fn ini_aendert_nur_den_wert() {
        assert_eq!(ini_setzen(INI, "HumanAI", "enabled", Some("0"), ""), INI.replacen("enabled = 1   ;", "enabled = 0   ;", 1));
        assert_eq!(ini_wert(&ini_setzen(INI, "KeeperAI", "enabled", Some("0"), ""), "HumanAI", "enabled").as_deref(), Some("1"));
        // an optional value: its line comes in and goes out again, the file is as before
        let an = ini_setzen(INI, "HumanAI", "ai_error", Some("1.80"), "");
        assert!(ini_wert(INI, "HumanAI", "ai_error").is_none() && an.contains("\nai_error = 1.80 ; by level\n"));
        assert_eq!(ini_setzen(&an, "HumanAI", "ai_error", None, "").replace("1.80", "1.8"), INI);
        // a missing line at the end of its section, a missing section at the end of the file; line ends stay
        let dos = INI.replace('\n', "\r\n");
        let neu = ini_setzen(&dos, "HumanAI", "neu", Some("2"), "words");
        assert_eq!(neu, dos.replace("runs = 1.0\r\n", "runs = 1.0\r\nneu = 2 ; words\r\n"));
        assert!(ini_setzen("a = 1", "Neu", "b", Some("2"), "").ends_with("a = 1\n[Neu]\nb = 2\n"));
        // no section at all (passing module), an empty value, no space, a remark that only looks like a line
        assert_eq!(ini_setzen("k = A ; x\n; k = B (as here)\n", "", "k", Some("C"), ""), "k = C ; x\n; k = B (as here)\n");
        assert_eq!(ini_setzen("k =\r\nl=1\r\n", "", "k", Some("C"), ""), "k = C\r\nl=1\r\n");
        assert_eq!(ini_setzen("k = ; x\n", "", "k", Some("C"), ""), "k = C; x\n");
        assert_eq!(ini_wert("k = 1\nk = 2\n", "", "k").as_deref(), Some("2"), "the last one counts, as in the modules");
    }
    #[test]
    fn alte_kodierung_bleibt() {
        let b = b"; M\xfcnchen\r\nk = 1\r\n";
        let (t, u) = ini_text(b);
        assert_eq!(ini_bytes(&ini_setzen(&t, "", "k", Some("2"), ""), u), b"; M\xfcnchen\r\nk = 2\r\n");
        assert_eq!(ini_bytes(&ini_text("; Ünal ş\n".as_bytes()).0, true), "; Ünal ş\n".as_bytes());
    }
    #[test]
    fn sider_zeilen() {
        let a = angebot("1.0.1", 0, "");
        let m = &a.module[0];
        let reihe: Vec<String> = ["pass.lua", "CalcioM_FootballAI.lua", "move.lua"].map(String::from).into();
        let neu = sider_ein(SIDER, m, &reihe, &[]);
        assert_eq!(neu, SIDER.replace("\t;luajit.ext.enabled = 0", "\tluajit.ext.enabled = 1").replace("a.lua\"\r\n", "a.lua\"\r\n\tlua.module = \"CalcioM_FootballAI.lua\"\r\n"));
        assert_eq!(sider_ein(&neu, m, &reihe, &[]), neu, "a second time changes nothing");
        // beside our other modules in the good order
        let z = |n: &str| format!("lua.module = \"{n}\"\n");
        let kopf = "lua.enabled = 1\nluajit.ext.enabled = 1\n";
        let ein = |v: &[&str], alte: &[String]| aktive(&sider_ein(&(kopf.to_string() + &v.iter().map(|n| z(n)).collect::<String>()), m, &reihe, alte));
        assert_eq!(ein(&["pass.lua", "x.lua"], &[]), ["pass.lua", "CalcioM_FootballAI.lua", "x.lua"]);
        assert_eq!(ein(&["x.lua", "move.lua", "y.lua"], &[]), ["x.lua", "CalcioM_FootballAI.lua", "move.lua", "y.lua"]);
        // the old module's place; twice becomes once
        assert_eq!(ein(&["x.lua", "calciom_humanai.lua", "y.lua"], &["CalcioM_HumanAI.lua".into()]), ["x.lua", "CalcioM_FootballAI.lua", "y.lua"]);
        assert_eq!(ein(&["CalcioM_FootballAI.lua", "x.lua", "CalcioM_FootballAI.lua"], &[]), ["CalcioM_FootballAI.lua", "x.lua"]);
        // back, although the switched-off lines are gone and somebody added one
        let vorher = kopf.to_string() + &z("x.lua") + &z("alt.lua") + &z("y.lua");
        let jetzt = kopf.to_string() + &z("neu.lua") + &z("x.lua") + &z("CalcioM_FootballAI.lua") + &z("y.lua");
        assert_eq!(aktive(&sider_zurueck(&jetzt, &vorher, &["alt.lua".into(), "CalcioM_FootballAI.lua".into()])), ["neu.lua", "x.lua", "alt.lua", "y.lua"]);
    }
    /// Install, set, update, take back, remove, take back: values stay, and every way back ends at the same bytes.
    #[test]
    fn ganzer_weg() {
        let p = Probe::neu("weg", SIDER);
        let (s, ab) = (p.s(), p.ab());
        let leer = p.alles();
        assert_eq!(einbauen(&s, &ab, &angebot("1.0.1", 0, ""), ID), Ok(vec![]));
        let l = lage(&s, &ab, None);
        assert!(l.da.len() == 1 && l.da[0].aktiv && l.zurueck && l.funde.is_empty() && l.neue_vorgaben.is_empty());
        assert_eq!(p.text("modules/CalcioM_FootballAI.ini"), INI);
        let m = l.da[0].modul.clone();
        let w = |teil: &str, key: &str| m.werte.iter().find(|w| w.teil == teil && w.key == key).unwrap();
        werte_setzen(&s, &ab, &m, &[(w("HumanAI", "runs"), Some("1.35".into())), (w("HumanAI", "ai_error"), Some("2.1".into()))]).unwrap();
        for (x, v) in [(w("HumanAI", "runs"), Some("9")), (w("HumanAI", "enabled"), Some("2")), (w("HumanAI", "enabled"), None)] { assert!(werte_setzen(&s, &ab, &m, &[(x, v.map(String::from))]).is_err()); }
        p.legen("modules/CalcioM_Derbies.txt", "my own derby\n");
        let e = &lage(&s, &ab, None).da[0];
        assert_eq!(abweichungen(e, "HumanAI").into_iter().map(|(w, v)| (w.key.as_str(), v)).collect::<Vec<_>>(), [("ai_error", None), ("runs", Some("1.0".to_string()))]);
        // the update: own values and lines stay, the new name comes with its default, the changed default is only offered
        let vor_update = p.alles();
        assert_eq!(einbauen(&s, &ab, &angebot("1.0.2", 1, "sweeper"), ID), Ok(vec!["modules/CalcioM_Derbies.txt".to_string()]));
        let l = lage(&s, &ab, None);
        assert_eq!(l.da[0].modul.version, "1.0.2");
        assert_eq!([l.wert(ID, "HumanAI", "runs"), l.wert(ID, "HumanAI", "ai_error"), l.wert(ID, "KeeperAI", "parry"), l.wert(ID, "KeeperAI", "sweeper")], [Some("1.35"), Some("2.1"), Some("0"), Some("1")]);
        assert_eq!(p.text("modules/CalcioM_Derbies.txt"), "my own derby\n");
        assert_eq!(l.neue_vorgaben, [NeueVorgabe { id: ID.into(), teil: "KeeperAI".into(), key: "parry".into(), alt: "0".into(), neu: "1".into() }]);
        let nach_update = p.alles();
        vorgaben_antwort(&s, &ab, &l, true).unwrap();
        let l = lage(&s, &ab, None);
        assert_eq!((l.wert(ID, "KeeperAI", "parry"), l.neue_vorgaben.len()), (Some("1"), 0));
        std::fs::write(s.join("modules/CalcioM_FootballAI.ini"), &nach_update[&s.join("modules/CalcioM_FootballAI.ini")]).unwrap();
        // removed and back, then the update back, then the first install back
        entfernen(&s, &ab, ID).unwrap();
        assert!(lage(&s, &ab, None).da.is_empty() && !p.text("sider.ini").contains("FootballAI") && !s.join("modules/CalcioM_BaseValues").exists());
        zurueck(&s, &ab).unwrap();
        assert_eq!(p.alles(), nach_update);
        zurueck(&s, &ab).unwrap();
        assert_eq!(p.alles(), vor_update);
        zurueck(&s, &ab).unwrap();
        assert_eq!(p.alles(), leer);
        assert!(!lage(&s, &ab, None).zurueck);
    }
    /// The old single module: its line goes, its values come over once, the remark keeps the module from doing it again.
    #[test]
    fn umstieg_von_einzelmodul() {
        let p = Probe::neu("umstieg", &SIDER.replace("off.lua", "x.lua").replace("other\\a.lua", "CalcioM_HumanAI.lua"));
        p.legen("modules/CalcioM_HumanAI.lua", "");
        p.legen("modules/CalcioM_HumanAI.ini", "enabled = 0 ; off\r\nruns = 1.7\r\nai_error = 2.0\r\nunknown = 3\r\n");
        let a = angebot("1.0.1", 0, "");
        assert_eq!(lage(&p.s(), &p.ab(), Some(&a)).funde, [Fund::Alt("CalcioM_HumanAI.lua".into())]);
        einbauen(&p.s(), &p.ab(), &a, ID).unwrap();
        let ini = p.text("modules/CalcioM_FootballAI.ini");
        assert!(ini.contains("[HumanAI]\n; values taken over from CalcioM_HumanAI.ini\nenabled = 0   ; main\nai_error = 2.0 ; by level\nruns = 1.7\nunknown = 3\n"), "{ini}");
        assert_eq!(aktive(&p.text("sider.ini")), ["CalcioM_FootballAI.lua"]);
        assert!(lage(&p.s(), &p.ab(), None).funde.is_empty() && p.s().join("modules/CalcioM_HumanAI.ini").exists());
        einbauen(&p.s(), &p.ab(), &a, ID).unwrap();
        assert_eq!(p.text("modules/CalcioM_FootballAI.ini"), ini, "only once");
    }
    /// 1.0 crashes the game: not offered, marked when it is there, and no way back to it.
    #[test]
    fn mindestversion() {
        assert!(zu_alt(ID, "1.0") && zu_alt("calciom-movement-control", "1.0.0") && !zu_alt(ID, "1.0.1") && !zu_alt(ID, "1.0.10") && !zu_alt("calciom-passing-shooting", "2.25"));
        assert!(Angebot::aus_zips(&[paket("1.0", 0, "")]).is_err());
        let p = Probe::neu("mindest", SIDER);
        let d = &paket("1.0", 0, "");
        crate::kifoto::zip_lesen(d, "", &mut |n, b| { p.legen(n, &String::from_utf8(b).unwrap()); Ok(()) }).unwrap();
        assert!(lage(&p.s(), &p.ab(), None).da[0].gesperrt());
        einbauen(&p.s(), &p.ab(), &angebot("1.0.1", 0, ""), ID).unwrap();
        let l = lage(&p.s(), &p.ab(), None);
        assert!(!l.da[0].gesperrt() && !l.zurueck);
    }
    /// A step that fails leaves the game folder as it was.
    #[cfg(unix)]
    #[test]
    fn fehler_nimmt_alles_zurueck() {
        let p = Probe::neu("fehler", SIDER);
        use std::os::unix::fs::PermissionsExt;
        // the last file cannot be written, the ones before it already are
        let zu = p.s().join("modules/CalcioM_BaseValues");
        std::fs::create_dir_all(&zu).unwrap();
        std::fs::set_permissions(&zu, std::fs::Permissions::from_mode(0o555)).unwrap();
        let vorher = p.alles();
        assert!(einbauen(&p.s(), &p.ab(), &angebot("1.0.1", 0, ""), ID).is_err());
        assert_eq!(p.alles(), vorher);
        // a file that is not what the description says is never copied
        let mut a = angebot("1.0.1", 0, "");
        a.dateien.get_mut("modules/CalcioM_FootballAI.lua").unwrap().push(b'x');
        assert!(einbauen(&p.s(), &p.ab(), &a, ID).is_err());
        assert_eq!(p.alles(), vorher);
    }
    /// By content: a foreign module on our address, an old one of ours under another name, a folder with the same game file.
    #[test]
    fn befunde() {
        let z = |n: &str| format!("lua.module = \"{n}\"\n");
        let p = Probe::neu("befunde", &["cpk.root = \".\\livecpk\\Mod\"\n".to_string(), z("sub\\Fremd.lua"), z("calciom_ki.lua"), z("harmlos.lua"), z("CalcioM_FootballAI.lua"), z("CalcioM_FootballAI.lua")].concat());
        p.legen("modules/Sub/fremd.lua", "local a = 0x140001004");
        p.legen("modules/calciom_ki.lua", "-- CalcioM KI 1.3\n x(0x140001000)");
        p.legen("modules/harmlos.lua", "0x140001005 0x1400010000 0x14000100");
        p.legen("livecpk/Mod/Common/match/constant/A.bin", "");
        let vorher = p.alles();
        assert_eq!(lage(&p.s(), &p.ab(), Some(&angebot("1.0.1", 0, ""))).funde, [Fund::Speicher("sub\\Fremd.lua".into(), "Football AI".into()), Fund::Alt("calciom_ki.lua".into()), Fund::Doppelt("CalcioM_FootballAI.lua".into()), Fund::Dateien("Mod".into(), "Football AI".into(), 1)]);
        assert_eq!(p.alles(), vorher, "looking changes nothing");
        alte_aus(&p.s(), &p.ab(), vec!["calciom_ki.lua".into()]).unwrap();
        assert_eq!(aktive(&p.text("sider.ini"))[..2], ["sub\\Fremd.lua", "harmlos.lua"]);
    }
    /// Values set after an update survive its way back; a line the ini lacks counts as the old default; a list of new
    /// defaults rests while the old version is back.
    #[test]
    fn zurueck_behaelt_spaetere_werte() {
        let p = Probe::neu("spaeter", SIDER);
        let (s, ab) = (p.s(), p.ab());
        einbauen(&s, &ab, &angebot("1.0.1", 0, ""), ID).unwrap();
        p.legen("modules/CalcioM_FootballAI.ini", &INI.replace("parry = 0\n", ""));
        einbauen(&s, &ab, &angebot("1.0.2", 1, ""), ID).unwrap();
        let l = lage(&s, &ab, None);
        assert_eq!((l.wert(ID, "KeeperAI", "parry"), l.neue_vorgaben.len()), (Some("0"), 1));
        let m = &l.da[0].modul;
        werte_setzen(&s, &ab, m, &[(m.werte.iter().find(|w| w.key == "runs").unwrap(), Some("1.35".into()))]).unwrap();
        zurueck(&s, &ab).unwrap();
        let l = lage(&s, &ab, None);
        assert_eq!((l.da[0].modul.version.as_str(), l.wert(ID, "HumanAI", "runs"), l.neue_vorgaben.len()), ("1.0.1", Some("1.35"), 0));
    }
    /// The zip with all modules may lag behind the single ones, whatever their order.
    #[test]
    fn neueste_fassung_gewinnt() {
        let (alt, neu) = (paket("1.0.9", 0, ""), paket("1.0.10", 1, ""));
        for z in [[alt.clone(), neu.clone()], [neu, alt]] {
            let a = Angebot::aus_zips(&z).unwrap();
            assert_eq!((a.module.len(), a.module[0].version.as_str()), (1, "1.0.10"));
            assert!(String::from_utf8_lossy(&a.dateien["modules/CalcioM_FootballAI.lua"]).contains("1.0.10"));
        }
    }
    #[test]
    fn release_liste() {
        let v = |url: &str, summe: &str| serde_json::json!({ "assets": [{ "name": "SHA256-2.0.1.txt", "browser_download_url": format!("{DOWNLOAD}s.txt") }, { "name": "Any_9.9.zip", "browser_download_url": url, "digest": summe }] });
        let summe = format!("sha256:{}", "a".repeat(64));
        assert_eq!(zips(&v(&format!("{DOWNLOAD}v2/a.zip"), &summe), DOWNLOAD).unwrap(), [("Any_9.9.zip".to_string(), format!("{DOWNLOAD}v2/a.zip"), "a".repeat(64))]);
        assert!(zips(&v("https://example.org/a.zip", &summe), DOWNLOAD).is_err(), "only from the own repo");
        assert!(zips(&v(&format!("{DOWNLOAD}a.zip"), ""), DOWNLOAD).is_err(), "no checksum, no install");
        assert!(!pfad_ok("modules/../x.lua") && !pfad_ok("modules\\x.lua") && !pfad_ok("sider.ini") && pfad_ok("modules/a/b.bin"));
    }
    /// The real zips, when the modules' repo lies beside this one: every value of the description stands in the ini with the
    /// default CalcioM names, and all of them install into an empty game.
    #[test]
    fn echtes_release() {
        let hier = Path::new(env!("CARGO_MANIFEST_DIR"));
        let Some(dist) = ["../gameplay-modules/dist", "../../gameplay-modules/dist"].iter().map(|x| hier.join(x)).find(|d| d.is_dir()) else { return };
        let roh: Vec<Vec<u8>> = std::fs::read_dir(dist).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "zip")).map(|p| std::fs::read(p).unwrap()).collect();
        let a = Angebot::aus_zips(&roh).unwrap();
        assert_eq!(a.module.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), REIHE);
        let p = Probe::neu("echt", SIDER);
        for m in &a.module { einbauen(&p.s(), &p.ab(), &a, &m.id).unwrap(); }
        let l = lage(&p.s(), &p.ab(), Some(&a));
        assert!(l.da.len() == 3 && l.funde.is_empty(), "{:?}", l.funde);
        for e in &l.da { for (w, da) in e.modul.werte.iter().zip(&e.werte) {
            let n = a.module.iter().find(|m| m.id == e.modul.id).unwrap().werte.iter().find(|x| x.teil == w.teil && x.key == w.key).unwrap();
            assert!(if w.wahlfrei { da.is_none() } else { da.as_ref().is_some_and(|d| gleicher_wert(d, &n.vorgabe) && !fremder_wert(w, d)) }, "{} {}: {da:?} {}", w.teil, w.key, n.vorgabe);
        } }
        assert!(a.module.iter().all(|m| m.werte.iter().all(|w| w.key != "count_only")) && p.text("modules/CalcioM_FootballAI.ini").contains("\ncount_only = 0"));
        assert_eq!(aktive(&p.text("sider.ini"))[1..], ["calciom_pass_schuss.lua", "CalcioM_FootballAI.lua", "CalcioM_MovementControl.lua"]);
    }
}
