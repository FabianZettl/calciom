//! Supporters (Fabian 21.12.): CalcioM stays free and open source (MIT), nothing is locked behind a payment. People
//! who chip in for the development costs can be named in Einstellungen › Supporters, and a button in the side bar
//! leads to the donation page. The names come from assets/supporter.json, built in and updated with each release:
//! only people who said yes to being named are in it, and anyone can ask to be taken out again.
//! The button stays hidden until `SPENDEN_URL` is set, and players can hide it in Einstellungen › Supporters.
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::OnceLock;

/// The donation page (Ko-fi, Fabian 21.12.). Empty would hide both the side-bar button and the page button.
pub const SPENDEN_URL: &str = "https://ko-fi.com/hollywoodkills";

/// One person on the list, as they asked to be named.
#[derive(serde::Deserialize, Clone, Debug)]
pub struct Supporter {
    pub name: String,
}

#[derive(serde::Deserialize, Default)]
struct Datei {
    #[serde(default)]
    namen: Vec<Supporter>,
}

/// The built-in list, in the order of the file (first supporters first); blank names are left out.
pub fn liste() -> &'static [Supporter] {
    static L: OnceLock<Vec<Supporter>> = OnceLock::new();
    L.get_or_init(|| lesen(include_str!("../assets/supporter.json")))
}

fn lesen(text: &str) -> Vec<Supporter> {
    let d: Datei = serde_json::from_str(text).unwrap_or_default();
    d.namen.into_iter().map(|s| Supporter { name: s.name.trim().to_string() }).filter(|s| !s.name.is_empty()).collect()
}

/// Whether the donation page is set at all.
pub fn seite_da() -> bool { !SPENDEN_URL.is_empty() }

/// The side-bar button: only with a page, and not when the player hid it.
pub fn knopf_sichtbar() -> bool { seite_da() && !knopf_aus() }

/// 0 = not read yet, 1 = shown, 2 = hidden (read once: the side bar asks every frame).
static AUS: AtomicU8 = AtomicU8::new(0);
fn datei() -> std::path::PathBuf { crate::fl27::datenordner().join(crate::id("supporter.json")) }

pub fn knopf_aus() -> bool {
    match AUS.load(Relaxed) {
        0 => {
            let aus = std::fs::read_to_string(datei()).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).and_then(|v| v[crate::id("knopf_aus")].as_bool()).unwrap_or(false);
            AUS.store(if aus { 2 } else { 1 }, Relaxed);
            aus
        }
        x => x == 2,
    }
}

pub fn knopf_aus_setzen(aus: bool) {
    AUS.store(if aus { 2 } else { 1 }, Relaxed);
    let _ = std::fs::write(datei(), serde_json::json!({ "knopf_aus": aus }).to_string()); // roh
}

/// Opens the donation page (nothing without one).
pub fn oeffnen() { if seite_da() { crate::update::oeffnen(SPENDEN_URL); } }

#[cfg(test)]
mod tests {
    #[test]
    fn liste_liest_nur_namen() {
        assert!(super::lesen("{}").is_empty());
        assert!(super::lesen("not json").is_empty());
        let l = super::lesen(r#"{"namen": [{"name": " Anna "}, {"name": ""}, {"name": "Ben"}]}"#);
        assert_eq!(l.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Anna", "Ben"]);
        // the built-in file must stay readable
        let _ = super::liste();
        assert!(serde_json::from_str::<serde_json::Value>(include_str!("../assets/supporter.json")).is_ok());
    }

    #[test]
    fn ohne_seite_kein_knopf() {
        if super::SPENDEN_URL.is_empty() { assert!(!super::knopf_sichtbar()); }
        else { assert!(super::SPENDEN_URL.starts_with("https://")); }
    }
}
