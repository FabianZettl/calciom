// Read-only memory helper for CalcioM (FL27-Anbindung §1.1). The person gives it the read right once
// (capability cap_sys_ptrace, see the settings page of CalcioM for the exact command).
// It answers JSON lines on stdin/stdout and can only search statistics blocks, read bytes and ask FL27 for one substitution
// (fl27::wechsel, checked against FL27's own line-up) or change tactic values or enter a sub for the opponent's side
// (fl27taktik.rs, checked and read back); it writes nothing else. Any program of the person can start it, so
// it answers for FL27 only (fl27::helfer_darf).
/// An identifier in the code (see src/main.rs).
pub const fn id(s: &'static str) -> &'static str { s }
#[path = "../fl27.rs"]
mod fl27;
#[path = "../fl27taktik.rs"]
#[allow(dead_code)]
mod fl27taktik;
#[path = "../cpk.rs"]
mod cpk;
#[path = "../inhalt.rs"]
#[allow(dead_code)]
mod inhalt;
#[path = "../pakete.rs"]
#[allow(dead_code)]
mod pakete;
#[allow(dead_code)]
#[path = "../update.rs"]
mod update;
#[cfg(unix)]
use std::io::{BufRead, Write};

/// Windows reads FL27 directly from CalcioM; the helper is only needed on Linux.
#[cfg(windows)]
fn main() {}
#[cfg(unix)]
fn main() {
    // CalcioM shows the errors of this helper: in its language
    if let Ok(c) = std::env::var("CALCIOM_SPRACHE") { inhalt::sprache_setzen(inhalt::sprache_aus(&c)); }
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    let mut mem: Option<fl27::ProcMem> = None;
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let q: serde_json::Value = serde_json::from_str(&line).unwrap_or_default();
        let pid = q["pid"].as_u64().and_then(|p| u32::try_from(p).ok()).unwrap_or(0);
        // asked before every command and again after opening: the number may belong to another program by now
        if !fl27::helfer_darf(pid) { mem = None; }
        else if mem.as_ref().map(|m| m.pid != pid).unwrap_or(true) { mem = fl27::ProcMem::open(pid).ok().filter(|_| fl27::helfer_darf(pid)); }
        use fl27::Mem;
        let r = match (q["op"].as_str(), mem.as_mut()) {
            (_, None) => serde_json::json!({"ok": false, "fehler": inhalt::t("ui.speicher.prozess_nicht_lesbar")}),
            (Some("offen"), Some(m)) => {
                let ok = m.regions().first().map(|r| m.read(r.0, 4).is_some()).unwrap_or(false);
                if ok { serde_json::json!({"ok": true}) } else { serde_json::json!({"ok": false, "fehler": inhalt::t("ui.speicher.leserecht_fehlt")}) }
            }
            (Some("bloecke"), Some(m)) => serde_json::json!({"ok": true, "bloecke": fl27::bloecke(m)}),
            (Some("lesen"), Some(m)) => {
                let n = (q["laenge"].as_u64().unwrap_or(0) as usize).min(4 << 20);
                match m.read(q["adresse"].as_u64().unwrap_or(0), n) {
                    Some(b) => serde_json::json!({"ok": true, "daten": b.iter().map(|x| format!("{x:02x}")).collect::<String>()}),
                    None => serde_json::json!({"ok": false, "fehler": inhalt::t("ui.speicher.nicht_lesbar")}),
                }
            }
            (Some("wechsel"), Some(m)) => match fl27::wechsel(m, q["seite"].as_u64().unwrap_or(9) as usize, q["rein"].as_u64().unwrap_or(99) as u32, q["raus"].as_u64().unwrap_or(99) as u32) {
                Ok(()) => serde_json::json!({"ok": true}),
                Err(e) => serde_json::json!({"ok": false, "fehler": e}),
            },
            (Some("taktik"), Some(m)) => {
                let felder = fl27taktik::felder();
                let werte: Option<Vec<_>> = serde_json::from_value::<Vec<(usize, u32, u32)>>(q["werte"].clone()).ok().and_then(|v| v.into_iter().map(|(ab, alt, neu)| Some((*felder.iter().find(|f| f.ab == ab)?, alt, neu))).collect());
                let kader: Vec<u32> = serde_json::from_value(q["kader"].clone()).unwrap_or_default();
                let wechsel: Option<(u32, u32)> = serde_json::from_value(q["wechsel"].clone()).unwrap_or_default();
                let seite = q["seite"].as_u64().unwrap_or(9) as usize;
                match werte.ok_or_else(|| crate::id("unbekannt").to_string()).and_then(|w| match wechsel { Some((raus, rein)) => fl27taktik::wechsel_eintragen(m, seite, &kader, raus, rein), None => fl27taktik::schreiben(m, seite, &kader, &w) }) {
                    Ok(()) => serde_json::json!({"ok": true}),
                    Err(e) => serde_json::json!({"ok": false, "fehler": e}),
                }
            }
            _ => serde_json::json!({"ok": false, "fehler": crate::id("unbekannt")}),
        };
        if writeln!(out, "{r}").is_err() || out.flush().is_err() { break; }
    }
}
