//! Bug reports and opt-in statistics (Fabian 29.11.): "Report a bug" in Settings › Save packs version, system, the
//! FL27 state and the end of calciom.log into one text without personal data (home folder, user name, e-mail
//! addresses removed). The person sees the whole text and sends it themselves: a prefilled GitHub issue or the text
//! copied for Discord. A crash (panic) leaves absturz.txt; the next start asks whether to send it, only a yes opens it.
//! Statistics are off unless switched on: version, system, FL27 started yes/no, the feature areas on, at most once a
//! day, no id, to the receiver in docs/STATISTIK-EMPFANG.md (live since 29.11., Fabian's yes).
use crate::fl27::{datenordner, sider, spielordner, EXE};
use crate::ui::*;
use macroquad::prelude::*;
use std::sync::Mutex;

const ISSUE: &str = "https://github.com/FabianZettl/calciom/issues/new";
/// The receiver (Cloudflare Worker, tools/statistik-empfang); empty would send nothing.
pub const STATISTIK_ZIEL: &str = "https://calciom-statistik.statistik-empfang.workers.dev";

/// The report on screen: its text, whether it comes from a crash, the scroll position.
static OFFEN: Mutex<Option<(String, bool, f32)>> = Mutex::new(None);

fn absturz_datei() -> std::path::PathBuf { datenordner().join(crate::id("absturz.txt")) }
fn statistik_datei() -> std::path::PathBuf { datenordner().join(crate::id("statistik.json")) }

/// Home folder, user name and e-mail addresses out of a text.
pub fn bereinigen(t: &str) -> String {
    let mut t = t.to_string();
    for k in ["HOME", "USERPROFILE"] { if let Ok(h) = std::env::var(k) { if h.len() > 3 { t = t.replace(&h, "~").replace(&h.replace('\\', "/"), "~"); } } } // roh
    for k in ["USERNAME", "USER", "LOGNAME"] { if let Ok(n) = std::env::var(k) { if n.len() >= 3 { t = t.replace(&n, "<user>"); } } } // roh
    // any word with an @ and a dot after it counts as an address
    t.split_inclusive(|c: char| c.is_whitespace()).map(|w| {
        let k = w.trim_end().trim_end_matches([',', ';', ')', '.']);
        match k.find('@') { Some(i) if i > 0 && k[i + 1..].contains('.') => format!("<email>{}", &w[k.len()..]), _ => w.to_string() } // roh
    }).collect()
}

/// The whole report: version, system, FL27 state, crash (if any), the last lines of calciom.log; cleaned.
pub fn bericht_text(absturz: Option<&str>) -> String {
    let ja = |b: bool| if b { "yes" } else { "no" }; // roh
    let g = spielordner();
    let welten = std::fs::read_dir(sider().join("livecpk")).map(|r| r.flatten().count()).unwrap_or(0); // roh
    let mut t = format!("CalcioM {}\nSystem: {} {}\nFL27 found: {} | sider: {} | direct start module: {} | worlds in livecpk: {}\n", // roh
        crate::update::VERSION, std::env::consts::OS, std::env::consts::ARCH, ja(g.join(EXE).is_file()), ja(sider().join("sider.ini").is_file()), // roh
        ja(sider().join("modules/calciom_direktmatch.lua").is_file()), welten); // roh
    if let Some(a) = absturz { t += &format!("\n--- crash ---\n{}\n", a.trim_end()); } // roh
    let log = std::fs::read_to_string(datenordner().join("calciom.log")).unwrap_or_default(); // roh
    let zeilen: Vec<&str> = log.lines().collect();
    t += &format!("\n--- calciom.log (last lines) ---\n{}\n", zeilen[zeilen.len().saturating_sub(60)..].join("\n")); // roh
    bereinigen(&t)
}

/// "Report a bug": the report on screen.
pub fn zeigen() { *OFFEN.lock().unwrap() = Some((bericht_text(None), false, 0.0)); }
pub fn offen() -> bool { OFFEN.lock().unwrap().is_some() }

/// What absturz.txt holds. Version and time (UTC, as in calciom.log) are those of the crash: the report is shown at the next
/// start, maybe after an update, and its head names the version running then (a 2.1.0 crash looked like one of 2.1.1, 25.12.).
fn absturz_text(info: &str, faden: &str, spur: &str) -> String {
    format!("crashed: CalcioM {}, {}\n{info}\nthread: {faden}\n{spur}", crate::update::VERSION, crate::fl27::zeit()) // roh
}
/// At start: a panic writes absturz.txt (the default message still goes to the console).
pub fn absturz_haken() {
    let vorher = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let faden = std::thread::current().name().unwrap_or("?").to_string();
        let _ = std::fs::write(absturz_datei(), absturz_text(&info.to_string(), &faden, &std::backtrace::Backtrace::force_capture().to_string()));
        vorher(info);
    }));
}
/// At start: a crash last time asks "send a report?"; the file goes either way, so it asks once.
pub fn absturz_pruefen() {
    let Ok(a) = std::fs::read_to_string(absturz_datei()) else { return };
    if let Err(e) = std::fs::remove_file(absturz_datei()) { crate::fl27::log(&format!("absturz.txt bleibt liegen: {e}")); } // roh
    *OFFEN.lock().unwrap() = Some((bericht_text(Some(&a)), true, 0.0));
}

/// The address of a new GitHub issue with title and report; the body is cut to stay within the URL length browsers take.
pub fn issue_url(text: &str) -> String {
    let kopf: String = text.lines().next().unwrap_or(crate::id("CalcioM")).chars().take(80).collect();
    let mut body = text.to_string();
    // shortcut: keeps the head (version, system, FL27) and the last ~4400 characters; the full text is in the clipboard as well
    if body.len() > 5000 { let mut i = body.len() - 4400; while !body.is_char_boundary(i) { i += 1; } body = format!("{}\n[…]\n{}", text.chars().take(600).collect::<String>(), &body[i..]); } // roh
    let body = format!("**What happened?**\n\n\n**Report**\n```\n{body}\n```"); // roh
    format!("{ISSUE}?title={}&body={}", kodieren(&format!("Bug: {kopf}")), kodieren(&body)) // roh
}
fn kodieren(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// The report as a window over everything: the full text, GitHub, copy for Discord, close.
pub fn fenster(ui: &mut Ui) {
    let mut g = OFFEN.lock().unwrap();
    let Some((text, absturz, scroll)) = g.as_mut() else { return };
    let (w, h) = (breite(), hoehe());
    ui.fokus_oben();
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.75));
    let r = Rect::new(w / 2.0 - 460.0, (h / 2.0 - 340.0).max(20.0), 920.0, 680.0f32.min(h - 40.0));
    ui.tafel(r);
    let (x, bw) = (r.x + 32.0, r.w - 64.0);
    let t = crate::inhalt::t;
    ui.title(t(if *absturz { "ui.bericht.absturz_titel" } else { "ui.bericht.titel" }), x, r.y + 56.0, 28.0, Theme::text());
    let y = ui.paragraph(t(if *absturz { "ui.bericht.absturz_text" } else { "ui.bericht.text" }), x, r.y + 92.0, 15.0, bw, Theme::text2());
    // the report itself, scrollable with the wheel
    let kasten = Rect::new(x, y + 4.0, bw, r.y + r.h - 96.0 - y);
    rrect(kasten.x, kasten.y, kasten.w, kasten.h, 8.0, Theme::grund_tief());
    let zeilen: Vec<String> = text.lines().flat_map(|l| ui.wrap(l, 12.0, bw - 24.0)).collect();
    let sichtbar = ((kasten.h - 16.0) / 15.6) as usize;
    let vor = *scroll as usize;
    *scroll = (*scroll - crate::controller::rollt(ui, kasten) * 3.0).clamp(0.0, zeilen.len().saturating_sub(sichtbar) as f32);
    crate::controller::liste(ui, kasten, vor, *scroll as usize, zeilen.len(), sichtbar);
    for (i, l) in zeilen.iter().skip(*scroll as usize).take(sichtbar).enumerate() { ui.text(l, kasten.x + 12.0, kasten.y + 22.0 + i as f32 * 15.6, 12.0, Theme::text()); }
    let bt = Rect::new(x, r.y + r.h - 72.0, (bw - 32.0) / 3.0, 44.0);
    let mut zu = false;
    if ui.button_gold(bt, t("ui.bericht.github")) { macroquad::miniquad::window::clipboard_set(text); crate::update::oeffnen(&issue_url(text)); zu = true; }
    if ui.button(Rect::new(bt.x + bt.w + 16.0, bt.y + 4.0, bt.w, 36.0), t("ui.bericht.discord"), false) { macroquad::miniquad::window::clipboard_set(text); zu = true; }
    if ui.button(Rect::new(bt.x + 2.0 * (bt.w + 16.0), bt.y + 4.0, bt.w, 36.0), t(if *absturz { "ui.bericht.nein" } else { "ui.bericht.schliessen" }), false) { zu = true; }
    if zu { *g = None; }
}

/// Statistics switched on (Settings › Save); off by default.
pub fn statistik_an() -> bool { stand()["an"].as_bool().unwrap_or(false) }
pub fn statistik_setzen(an: bool) { let mut s = stand(); s["an"] = an.into(); schreiben(&s); }
fn stand() -> serde_json::Value { std::fs::read_to_string(statistik_datei()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| serde_json::json!({})) }
fn schreiben(s: &serde_json::Value) { let _ = std::fs::write(statistik_datei(), s.to_string()); }
/// FL27 was started from CalcioM (remembered for the next statistics, only while they are on).
pub fn fl27_gestartet() { if statistik_an() { let mut s = stand(); s["fl27"] = true.into(); schreiben(&s); } }

/// What the statistics send, all of it: nothing that tells who or which career.
pub fn statistik_inhalt(features: &[&str], fl27: bool) -> serde_json::Value {
    serde_json::json!({"version": crate::update::VERSION, "os": std::env::consts::OS, "fl27": fl27, "features": features}) // roh
}
/// Once a day with a career open, only when switched on and a receiver exists; in the background, errors stay silent.
pub fn statistik(c: &crate::game::Career) {
    static GETAN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if STATISTIK_ZIEL.is_empty() || cfg!(test) || std::env::var("CALCIOM_KARRIEREN").is_ok() || GETAN.swap(true, std::sync::atomic::Ordering::Relaxed) || !statistik_an() { return; }
    let mut s = stand();
    let tag = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) / 86400) as i64;
    if s["tag"].as_i64() == Some(tag) { return; }
    let features: Vec<&str> = crate::game::FEATURES.iter().copied().filter(|f| c.feature(f)).collect();
    let inhalt = statistik_inhalt(&features, s["fl27"].as_bool().unwrap_or(false)).to_string();
    s["tag"] = tag.into();
    s["fl27"] = false.into();
    schreiben(&s);
    std::thread::spawn(move || { let _ = crate::fl27::still(std::process::Command::new(crate::id("curl")).args([crate::id("-s"), crate::id("-m"), "8", crate::id("-H"), "Content-Type: application/json", "--data-binary", &inhalt, STATISTIK_ZIEL])).output(); }); // roh
}

#[cfg(test)]
mod tests {
    #[test]
    fn bericht_ohne_persoenliches() {
        let heim = std::env::var("HOME").unwrap_or_default();
        let t = super::bereinigen(&format!("{heim}/Spiele/x.log fehlt\nmail max.muster@example.org, ok\n"));
        assert!(!t.contains(&heim) || heim.len() <= 3, "{t}");
        assert!(t.contains("~/Spiele/x.log") && t.contains("<email>,") && !t.contains("example.org"), "{t}");
        let u = super::issue_url("CalcioM v1\nSystem: linux\n&?#");
        assert!(u.starts_with("https://github.com/FabianZettl/calciom/issues/new?title=Bug%3A%20CalcioM%20v1&body=") && u.matches('&').count() == 1, "{u}");
        assert!(super::issue_url(&"x".repeat(20000)).len() < 16000);
    }
    /// The report of an old crash names the version and time of the crash, not only those of the start that shows it.
    #[test]
    fn absturz_nennt_version_und_zeit() {
        let a = super::absturz_text("panicked at x.rs:1:1:\nboom", "main", "0: a");
        let kopf = a.lines().next().unwrap();
        let zeit = kopf.strip_prefix(&format!("crashed: CalcioM {}, ", crate::update::VERSION)).unwrap();
        assert!(zeit.len() == 15 && zeit.as_bytes()[8] == b'_', "{kopf}");
        // a report left by an older version keeps that version next to the running one
        let alt = super::bericht_text(Some(&a.replace(crate::update::VERSION, "v0.0.1")));
        assert!(alt.starts_with(&format!("CalcioM {}\n", crate::update::VERSION)) && alt.contains("--- crash ---\ncrashed: CalcioM v0.0.1, "), "{alt}");
        assert!(alt.contains("boom\nthread: main\n0: a"), "{alt}");
    }
    #[test]
    fn statistik_nur_das_genannte() {
        let v = super::statistik_inhalt(&["medien"], true);
        let mut k: Vec<&String> = v.as_object().unwrap().keys().collect();
        k.sort();
        assert_eq!(k, ["features", "fl27", "os", "version"]);
        assert!(super::STATISTIK_ZIEL.starts_with("https://"), "only over https");
    }
}

