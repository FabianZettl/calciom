//! Free photos for the players a live start creates (Fabian 22.12.): Wikidata finds the player by his name and his exact
//! birth date, Wikimedia Commons gives the picture with its licence (netzbilder.rs: CC0, public domain, CC BY, CC BY-SA).
//! The head is cut out as a 128×128 portrait like FL27's own and kept in the career (passfotos/<id>.dds, kifoto.rs brings
//! it into the game) with its credit (passfotos/<id>.json). Rather no photo than a wrong one: a namesake, a picture
//! without a clear face or with several people is left out. An existing photo is never replaced.
//! One thread asks 40 players at a time with long pauses; answers, also "none", are kept in the cache folder.
use crate::game::Career;
use crate::netzbilder::{cache, offline, treffer_aus, Treffer, COMMONS, UA};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SPARQL: &str = "https://query.wikidata.org/sparql"; // roh
/// SeetaFace's frontal model (BSD-2-Clause), read by rustface.
static MODELL: &[u8] = include_bytes!("../assets/gesicht/seeta_fd_frontal_v1.0.bin");
const PORTRAET: u32 = 128;
/// Wikimedia after a "too many requests" without a time of its own: an hour of silence.
const RUHE: u64 = 3600;
/// "No free photo" is asked again after thirty days.
const FEHLT_TAGE: u64 = 30;

pub fn null(n: &u32) -> bool { *n == 0 }

#[derive(Clone, Debug)]
struct Gesucht { id: u32, espn: u32, name: String, geburt: String }

thread_local! {
    /// The career looked after, its finished photos, and whether its search is over.
    static LAUF: std::cell::RefCell<Option<(String, Receiver<(u32, PathBuf)>, bool)>> = const { std::cell::RefCell::new(None) };
}
/// Once per frame: starts the search when a career was opened, returns a photo that just got finished.
pub fn takt(c: &mut Career) -> Option<(u32, PathBuf)> {
    LAUF.with(|l| {
        let mut l = l.borrow_mut();
        if l.as_ref().is_none_or(|x| x.0 != c.save_name) {
            let (tx, rx) = channel();
            let liste = gesuchte(c);
            if !liste.is_empty() && !offline() {
                let karriere = c.karriere_dir();
                std::thread::spawn(move || suchen(liste, &karriere, &|x| tx.send(x).is_ok()));
            }
            *l = Some((c.save_name.clone(), rx, false));
        }
        let (_, rx, fertig) = l.as_mut()?;
        match rx.try_recv() {
            Ok(x) => return (!crate::eigenfoto::hat(c, x.0)).then_some(x),
            Err(TryRecvError::Disconnected) if !*fertig => { *fertig = true; ki_luecken(c); }
            _ => {}
        }
        None
    })
}
/// The live start's players without a photo whose birth date is known. 1 January is Wikidata's "only the year is known".
fn gesuchte(c: &Career) -> Vec<Gesucht> {
    c.world.players.iter().filter(|p| p.profil.espn > 0 && p.team != -2 && p.profil.geburt.len() == 10 && !p.profil.geburt.ends_with("-01-01") && !crate::kifoto::hat_foto(c, p.id)) // roh
        .map(|p| Gesucht { id: p.id, espn: p.profil.espn, name: p.name.clone(), geburt: p.profil.geburt.clone() }).collect()
}
/// Feature "ki_foto_live" (off by default): who found no free photo is painted (kifoto.rs), the own club first. His
/// face in the game is chosen before (gesichter.rs does it at the first match only), so the photo fits it.
fn ki_luecken(c: &mut Career) {
    if !c.feature("ki_foto_live") || crate::kifoto::werkzeug().is_none() { return; } // roh
    let t0 = std::time::Instant::now();
    c.gesichter_ergaenzen(&std::fs::read_to_string(crate::fl27::sider().join(crate::id("modules/fl26world.txt"))).unwrap_or_default());
    crate::fl27::log(&format!("Spielerfotos: Gesichter gewählt in {} ms", t0.elapsed().as_millis())); // roh
    let mut l: Vec<(bool, u32)> = c.world.players.iter().filter(|p| p.profil.espn > 0 && p.team >= 0 && c.world.gesichter.contains_key(&p.id) && !c.ki_fotos.contains(&p.id) && !crate::kifoto::hat_foto(c, p.id))
        .map(|p| (p.team != c.own as i32, p.id)).collect();
    l.sort();
    c.ki_fotos.extend(l.into_iter().map(|x| x.1));
}
/// Credit line and Commons page of a free photo; None for any other photo.
pub fn nachweis(c: &Career, id: u32) -> Option<(String, String)> {
    if crate::eigenfoto::hat(c, id) { return None; }
    let j: Value = serde_json::from_slice(&std::fs::read(crate::kifoto::karriere_datei(c, id).with_extension("json")).ok()?).ok()?; // roh
    Some((j["nachweis"].as_str()?.to_string(), j["seite"].as_str()?.to_string()))
}

fn suchen(liste: Vec<Gesucht>, karriere: &Path, fertig: &dyn Fn((u32, PathBuf)) -> bool) {
    // one search at a time: another career opened meanwhile waits its turn
    static EINER: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _g = EINER.lock();
    let d = cache().join(crate::id("spieler"));
    if std::fs::create_dir_all(&d).is_err() { return; }
    let mut offen = vec![];
    for g in liste {
        match merk_lesen(&d, g.espn) {
            Some(None) => {}
            Some(Some((bild, j))) => if let Some(z) = ablegen(karriere, g.id, &bild, &j) { if !fertig((g.id, z)) { return; } },
            None => offen.push(g),
        }
    }
    for teil in offen.chunks(40) {
        // no answer: over for this run (the next start tries again, after the pause Wikimedia asked for)
        let Some(funde) = nachschlagen(&d, teil) else { return };
        for g in teil {
            let Some(t) = funde.get(&g.espn) else { merken(&d, g.espn, None); continue };
            let Some(b) = abruf(&d, 2, &[], &t.url) else { return };
            let Some(bild) = portraet(&b) else { merken(&d, g.espn, None); continue };
            let j = serde_json::json!({ crate::id("name"): g.name, crate::id("datei"): t.datei, crate::id("lizenz"): t.lizenz, crate::id("urheber"): t.urheber, crate::id("seite"): t.seite, crate::id("zugeschnitten"): true,
                crate::id("nachweis"): nachweis_text(t) });
            let dds = crate::kifoto::dds_dxt5(&bild);
            merken(&d, g.espn, Some((&dds, &j)));
            if let Some(z) = ablegen(karriere, g.id, &dds, &j) { if !fertig((g.id, z)) { return; } }
        }
    }
}
/// The credit in the app, for free files too (their author when known); CC BY and BY-SA ask for the note of the change.
fn nachweis_text(t: &Treffer) -> String {
    let wer = if t.urheber.is_empty() { String::new() } else { format!("{} · ", t.urheber) }; // roh
    format!("{wer}{} · Wikimedia Commons · {}", t.lizenz, crate::inhalt::t("ui.netzfoto.zugeschnitten")) // roh
}
/// Into the career, unless the player has a photo by now. The credit comes first: no photo without it.
fn ablegen(karriere: &Path, id: u32, dds: &[u8], j: &Value) -> Option<PathBuf> {
    let z = karriere.join(crate::id("passfotos")).join(format!("{id}.dds"));
    if z.exists() || !karriere.is_dir() { return None; }
    std::fs::create_dir_all(z.parent()?).ok()?;
    crate::fl27::atomic_write(&z.with_extension("json"), j.to_string().as_bytes()).ok()?; // roh
    crate::fl27::atomic_write(&z, dds).ok()?;
    Some(z)
}
/// What the cache knows of a player: None nothing (yet, or too old), Some(None) no free photo, else portrait and credit.
#[allow(clippy::type_complexity)]
fn merk_lesen(d: &Path, espn: u32) -> Option<Option<(Vec<u8>, Value)>> {
    let datei = d.join(format!("{espn}.json"));
    let j: Value = serde_json::from_slice(&std::fs::read(&datei).ok()?).ok()?;
    if j["fehlt"].as_bool() == Some(true) {
        let alt = std::fs::metadata(&datei).and_then(|m| m.modified()).ok()?.elapsed().unwrap_or_default();
        return (alt.as_secs() < FEHLT_TAGE * 86400).then_some(None);
    }
    Some(Some((std::fs::read(d.join(format!("{espn}.dds"))).ok()?, j)))
}
fn merken(d: &Path, espn: u32, fund: Option<(&[u8], &Value)>) {
    let j = match fund { Some((b, j)) => { if crate::fl27::atomic_write(&d.join(format!("{espn}.dds")), b).is_err() { return; } j.clone() } None => serde_json::json!({ crate::id("fehlt"): true }) };
    let _ = crate::fl27::atomic_write(&d.join(format!("{espn}.json")), j.to_string().as_bytes());
}

fn jetzt() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
/// One request after `pause` seconds. "Too many requests" or "forbidden" silences this module for as long as the site
/// asks (Retry-After), also over a restart. None: no usable answer.
fn abruf(d: &Path, pause: u64, args: &[String], url: &str) -> Option<Vec<u8>> {
    let sperre = d.join(crate::id("pause"));
    if std::fs::read_to_string(&sperre).ok().and_then(|t| t.trim().parse::<u64>().ok()).is_some_and(|bis| jetzt() < bis) { return None; }
    std::thread::sleep(Duration::from_secs(pause));
    let (kopf, aus) = (d.join(crate::id("kopf.tmp")), d.join(crate::id("antwort.tmp")));
    let o = crate::fl27::still(std::process::Command::new(crate::id("curl")).args(["-sL", "-m", "60", "--max-filesize", "8000000", "-A", UA, "-w", "%{http_code}", "-D"]).arg(&kopf).arg("-o").arg(&aus).args(args).arg(url)).output().ok()?; // roh
    let code = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if code == "429" || code == "403" {
        let s = ruhe(&std::fs::read_to_string(&kopf).unwrap_or_default());
        let _ = std::fs::write(&sperre, (jetzt() + s).to_string());
        crate::fl27::log(&format!("Spielerfotos: {code}, Pause {s} s")); // roh
        return None;
    }
    (o.status.success() && code == "200").then(|| std::fs::read(&aus).ok()).flatten()
}
/// The seconds of a Retry-After header, an hour without one (or with a date).
fn ruhe(kopf: &str) -> u64 {
    kopf.lines().filter_map(|l| l.split_once(':')).filter(|(k, _)| k.eq_ignore_ascii_case(crate::id("retry-after"))).last().and_then(|(_, v)| v.trim().parse().ok()).unwrap_or(RUHE)
}

/// The free pictures of these players by ESPN number. None: a site did not answer.
fn nachschlagen(d: &Path, teil: &[Gesucht]) -> Option<HashMap<u32, Treffer>> {
    let feld = |k: &str, v: &str| [crate::id("--data-urlencode").to_string(), format!("{k}={v}")];
    let mut args = vec!["-H".to_string(), "Accept: application/sparql-results+json".to_string()]; // roh
    args.extend(feld(crate::id("query"), &abfrage(teil)));
    let r: Value = serde_json::from_slice(&abruf(d, 10, &args, SPARQL)?).ok()?;
    let dateien = zuordnen(&r, teil);
    if dateien.is_empty() { return Some(HashMap::new()); }
    let titel = dateien.values().map(|f| format!("File:{f}")).collect::<Vec<_>>().join("|"); // roh
    let mut args = vec![crate::id("--get").to_string()];
    for (k, v) in [("action", "query"), ("format", "json"), ("prop", "imageinfo"), ("iiprop", "url|extmetadata"), ("iiurlwidth", "960"), ("titles", titel.as_str())] { args.extend(feld(k, v)); } // roh
    let r: Value = serde_json::from_slice(&abruf(d, 10, &args, COMMONS)?).ok()?;
    let seiten: Vec<&Value> = r["query"]["pages"].as_object().map(|p| p.values().collect()).unwrap_or_default();
    Some(dateien.into_iter().filter_map(|(espn, f)| {
        let s = seiten.iter().find(|s| s["title"].as_str().and_then(|t| t.split_once(':')).is_some_and(|t| t.1 == f))?;
        Some((espn, treffer_aus(&s["imageinfo"][0], &f, false)?))
    }).collect())
}
/// Footballers of these names (label or alias in the big languages) with birth date and picture.
fn abfrage(teil: &[Gesucht]) -> String {
    let namen: Vec<String> = teil.iter().flat_map(|g| ["en", "de", "es", "fr", "it", "pt", "nl", "mul"].map(|l| format!("{}@{l}", Value::from(g.name.as_str())))).collect(); // roh
    format!("SELECT ?p ?n ?dob ?bild WHERE {{ VALUES ?n {{ {} }} ?p rdfs:label|skos:altLabel ?n ; wdt:P106 wd:Q937857 ; wdt:P569 ?dob ; wdt:P18 ?bild . }}", namen.join(" ")) // roh
}
/// ESPN number → file on Commons: the same name and the same birth date, and only one such person.
fn zuordnen(r: &Value, teil: &[Gesucht]) -> HashMap<u32, String> {
    let zeilen: Vec<[&str; 4]> = r["results"]["bindings"].as_array().into_iter().flatten().filter_map(|b| { let f = |k: &str| b[k]["value"].as_str(); Some([f("p")?, f("n")?, f("dob")?, f("bild")?]) }).collect();
    teil.iter().filter_map(|g| {
        let z: Vec<&[&str; 4]> = zeilen.iter().filter(|z| z[1] == g.name && z[2].get(..10) == Some(g.geburt.as_str())).collect();
        let erste = z.first()?;
        if z.iter().any(|x| x[0] != erste[0]) { return None; }
        Some((g.espn, entschluesseln(erste[3].rsplit('/').next()?).replace('_', " ")))
    }).collect()
}
/// "%C3%A9" → "é".
fn entschluesseln(s: &str) -> String {
    let b = s.as_bytes();
    let (mut aus, mut i) = (vec![], 0);
    while i < b.len() {
        match b.get(i + 1..i + 3).filter(|_| b[i] == b'%').and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok()) {
            Some(x) => { aus.push(x); i += 3; }
            None => { aus.push(b[i]); i += 1; }
        }
    }
    String::from_utf8_lossy(&aus).into_owned()
}

/// Head and shoulders as FL27's portraits show them, 128×128; None without one clear face (none, too small, or a
/// second one nearly as big). shortcut: the background stays (FL27's own are cut free), cut it when a matting tool is there.
fn portraet(b: &[u8]) -> Option<image::RgbaImage> {
    let b = image::load_from_memory(b).ok()?;
    let (w, h) = (b.width(), b.height());
    let mut finder = rustface::create_detector_with_model(rustface::model::read_model(MODELL).ok()?);
    finder.set_min_face_size(40);
    finder.set_score_thresh(5.0);
    finder.set_pyramid_scale_factor(0.8);
    let grau = b.to_luma8();
    let mut g: Vec<rustface::Rectangle> = finder.detect(&rustface::ImageData::new(&grau, w, h)).iter().map(|f| *f.bbox()).collect();
    g.sort_by_key(|f| std::cmp::Reverse(f.width()));
    let f = g.first()?;
    if f.width() < 60 || g.get(1).is_some_and(|z| z.width() * 3 > f.width() * 2) { return None; }
    let (x, y, k) = (f.x() as f32, f.y() as f32, f.width() as f32);
    let s = (k * 1.9).min(w as f32).min(h as f32);
    let links = (x + k / 2.0 - s / 2.0).clamp(0.0, w as f32 - s);
    let oben = (y - k * 0.4).clamp(0.0, h as f32 - s);
    // the whole face must be inside
    if s < k * 1.3 { return None; }
    let a = image::imageops::crop_imm(&b.to_rgba8(), links as u32, oben as u32, s as u32, s as u32).to_image();
    Some(image::imageops::resize(&a, PORTRAET, PORTRAET, image::imageops::FilterType::Lanczos3))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn g(espn: u32, name: &str, geburt: &str) -> Gesucht { Gesucht { id: espn + 1000, espn, name: name.into(), geburt: geburt.into() } }
    /// Only the exact name with the exact birth date, and one person only.
    #[test]
    fn zuordnung_streng() {
        let z = |p: &str, n: &str, d: &str, b: &str| serde_json::json!({ "p": { "value": p }, "n": { "value": n }, "dob": { "value": d }, "bild": { "value": format!("http://commons.wikimedia.org/wiki/Special:FilePath/{b}") } });
        let r = serde_json::json!({ "results": { "bindings": [
            z("Q1", "José Uno", "2006-03-04T00:00:00Z", "Jos%C3%A9%20Uno.jpg"), z("Q1", "José Uno", "2006-03-04T00:00:00Z", "Jos%C3%A9%20Uno.jpg"),
            z("Q2", "Dos Dos", "1990-03-04T00:00:00Z", "Alt.jpg"),
            z("Q3", "Tres Tres", "2006-05-05T00:00:00Z", "A.jpg"), z("Q4", "Tres Tres", "2006-05-05T00:00:00Z", "B.jpg")] } });
        let f = zuordnen(&r, &[g(1, "José Uno", "2006-03-04"), g(2, "Dos Dos", "2006-03-04"), g(3, "Tres Tres", "2006-05-05"), g(4, "Niemand", "2006-05-05")]);
        assert_eq!(f, HashMap::from([(1, "José Uno.jpg".to_string())]));
        assert!(abfrage(&[g(1, "A \"B\" C", "2006-03-04")]).contains("\"A \\\"B\\\" C\"@en"), "quotes in a name stay inside it");
        assert_eq!((ruhe("HTTP/2 429\r\nRetry-After: 77\r\n"), ruhe("HTTP/2 429\r\n")), (77, RUHE));
    }
    /// The cache remembers a miss; a photo goes into the career with its credit and never over one that is there; the
    /// game's folder gets photos only.
    #[test]
    fn ablage() {
        let t = std::env::temp_dir().join(format!("calciom-spielerfotos-{}", std::process::id()));
        std::fs::create_dir_all(&t).unwrap();
        merken(&t, 5, None);
        assert_eq!(merk_lesen(&t, 5), Some(None));
        assert_eq!(merk_lesen(&t, 6), None);
        let j = serde_json::json!({ "nachweis": "X", "seite": "Y" });
        merken(&t, 6, Some((b"neu", &j)));
        assert_eq!(merk_lesen(&t, 6), Some(Some((b"neu".to_vec(), j.clone()))));
        assert!(ablegen(&t, 9, b"neu", &j).is_some());
        assert!(ablegen(&t, 9, b"anders", &j).is_none(), "an existing photo stays");
        assert_eq!(std::fs::read(t.join("passfotos/9.dds")).unwrap(), b"neu");
        assert_eq!(crate::kifoto::fotos(&t), vec![(9, t.join("passfotos/9.dds"))], "the credit is no photo");
        let _ = std::fs::remove_dir_all(&t);
    }
    /// A picture without a face gives no portrait.
    #[test]
    fn ohne_gesicht_kein_bild() {
        let mut b = std::io::Cursor::new(vec![]);
        image::RgbImage::from_fn(300, 300, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, 90])).write_to(&mut b, image::ImageOutputFormat::Png).unwrap();
        assert!(portraet(b.get_ref()).is_none());
    }
    /// Portraits of local pictures to look at: SPIELERFOTO_PROBE=<folder> with *.jpg/*.png; writes <name>.mini.png.
    #[test]
    #[ignore]
    fn portraet_probe() {
        let d = PathBuf::from(std::env::var("SPIELERFOTO_PROBE").unwrap());
        for p in std::fs::read_dir(&d).unwrap().flatten().map(|e| e.path()).filter(|p| !p.to_string_lossy().contains(".mini.") && matches!(p.extension().and_then(|e| e.to_str()), Some("jpg" | "png"))) {
            let r = portraet(&std::fs::read(&p).unwrap());
            eprintln!("{} {}", p.display(), r.is_some());
            if let Some(b) = r { image::load_from_memory(&crate::kifoto::dds_dxt5(&b)).unwrap().save(p.with_extension("mini.png")).unwrap(); }
        }
    }
    /// A copy of a real career still loads, its live players have no number yet and nothing is searched for them:
    /// SPIELERFOTO_KARRIERE=<copy.json>.
    #[test]
    #[ignore]
    fn alte_karriere() {
        let c = crate::game::load(Path::new(&std::env::var("SPIELERFOTO_KARRIERE").unwrap())).unwrap();
        assert!(c.world.players.iter().any(|p| p.profil.live_geschaetzt) && gesuchte(&c).is_empty());
        let mut c: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        let p = c.world.players.iter_mut().rfind(|p| p.profil.live_geschaetzt).unwrap();
        (p.profil.espn, p.profil.geburt) = (7, "2006-03-04".into());
        let id = p.id;
        let c: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        let g = gesuchte(&c);
        assert!(g.len() == 1 && g[0].id == id && g[0].espn == 7 && g[0].geburt == "2006-03-04");
    }
    /// The whole way against Wikimedia (network): players "ESPN number;name;birth date" per line in SPIELERFOTO_LISTE,
    /// photos and credits to SPIELERFOTO_ZIEL, cache in CALCIOM_NETZBILDER_DIR.
    #[test]
    #[ignore]
    fn netz_spieler() {
        let t = std::fs::read_to_string(std::env::var("SPIELERFOTO_LISTE").unwrap()).unwrap();
        let l: Vec<Gesucht> = t.lines().filter_map(|z| { let f: Vec<&str> = z.split(';').collect(); Some(g(f[0].parse().ok()?, f.get(1)?, f.get(2)?)) }).collect();
        let n = std::cell::Cell::new(0);
        suchen(l.clone(), Path::new(&std::env::var("SPIELERFOTO_ZIEL").unwrap()), &|(id, d)| { eprintln!("{id} {}", d.display()); n.set(n.get() + 1); true });
        eprintln!("{} of {}", n.get(), l.len());
    }
}
