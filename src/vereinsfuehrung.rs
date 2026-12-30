//! Real club leadership and staff (assets/vereinsfuehrung.toml, collected from Wikipedia 23.11., 153 clubs). Names with
//! `sicher = false` are old or disputed: they are only used when no confirmed name for the role exists. Nothing here
//! is stored in the save, so running careers get the names on the next start too.
use crate::netzbilder::Bild;
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

/// (role, name, sure, date of the entry as YYYYMMDD, 0 unknown) of one person.
type Eintrag = (String, String, bool, u32);
/// The people per club, keyed by a normalised club name.
fn tabelle() -> &'static HashMap<String, Vec<Eintrag>> {
    static T: OnceLock<HashMap<String, Vec<Eintrag>>> = OnceLock::new();
    T.get_or_init(|| lesen(&crate::pakete::oder("vereinsfuehrung.toml", include_str!("../assets/vereinsfuehrung.toml"))))
}
fn lesen(text: &str) -> HashMap<String, Vec<Eintrag>> {
    let v: toml::Value = toml::from_str(text).unwrap_or(toml::Value::Integer(0));
    let mut m = HashMap::new();
    for (name, c) in v.get("clubs").and_then(|x| x.as_table()).into_iter().flatten() {
        let leute: Vec<Eintrag> = c.get("people").and_then(|x| x.as_array()).into_iter().flatten().filter_map(|p| {
            Some((p.get("role")?.as_str()?.to_string(), p.get("name")?.as_str()?.to_string(), p.get("sicher").and_then(|x| x.as_bool()).unwrap_or(false),
                p.get("stand").and_then(|x| x.as_str()).and_then(|s| format!("{:0<8}", s.replace('-', "")).parse().ok()).unwrap_or(0))) // roh
        }).collect();
        for n in [Some(name.as_str()), c.get("name_local").and_then(|x| x.as_str())].into_iter().flatten() { m.entry(norm(n)).or_insert_with(|| leute.clone()); }
    }
    m
}

/// Lower case, no accents, no club-form words (FC, CF, AFC …), German and English city names alike.
pub fn norm(s: &str) -> String {
    let s: String = s.to_lowercase().chars().map(|c| match c {
        'ä' | 'á' | 'à' | 'â' | 'ã' => 'a', 'ö' | 'ó' | 'ò' | 'ô' | 'õ' | 'ø' => 'o', 'ü' | 'ú' | 'ù' | 'û' => 'u', 'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' | 'ı' => 'i', 'ç' => 'c', 'ñ' => 'n', 'ş' => 's', 'ğ' => 'g', '.' | '-' | '\'' | '&' => ' ', c => c }).collect();
    let s = s.replace(crate::id("munchen"), crate::id("munich")).replace(crate::id("koln"), crate::id("cologne")).replace(crate::id("ß"), crate::id("ss"));
    let weg = ["fc", "cf", "afc", "f c", "sc", "ac", "sv", "tsg", "vfl", "vfb", "ssc", "as", "ss", "cd", "rc", "rcd", "sd", "ud", "ca", "sl", "fk", "sk", "club", "de", "1", "04", "05", "09", "1899", "1846", "1848", "1860", "1907", "1910", "1913", "and", "hove"]; // roh
    s.split_whitespace().filter(|w| !weg.contains(w)).collect::<Vec<_>>().join(" ")
}

/// The person of a club in one of the roles (first match wins), confirmed names before disputed ones.
pub fn person(club: &str, rollen: &[&str]) -> Option<String> {
    let leute = tabelle().get(&norm(club))?;
    for sicher in [true, false] {
        for r in rollen { if let Some(p) = leute.iter().find(|p| p.0 == *r && p.2 == sicher) { return Some(p.1.clone()); } }
    }
    None
}
/// All people of a club in a role, confirmed first.
pub fn personen(club: &str, rolle: &str) -> Vec<String> {
    let Some(leute) = tabelle().get(&norm(club)) else { return vec![] };
    let mut v: Vec<&Eintrag> = leute.iter().filter(|p| p.0 == rolle).collect();
    v.sort_by_key(|p| !p.2);
    v.into_iter().map(|p| p.1.clone()).collect()
}
/// The sporting directors of a club the list can be trusted with, the leading one first (the file's order).
pub fn sportdirektoren(club: &str) -> Vec<String> { tabelle().get(&norm(club)).map_or(vec![], |l| verlaesslich(l)) }
/// Only who is marked as sure or was looked up recently enough (sportdirektor.toml [liste]).
fn verlaesslich(leute: &[Eintrag]) -> Vec<String> {
    let ab = crate::regeln::wert("sportdirektor", "liste.stand_ab").as_u64().unwrap_or(u64::MAX); // roh
    leute.iter().filter(|p| p.0 == "sporting_director" && (p.2 || p.3 as u64 >= ab)).map(|p| p.1.clone()).collect() // roh
}
/// Every name the list has for a role, of all clubs.
pub fn namen(rolle: &str) -> Vec<String> { tabelle().values().flatten().filter(|p| p.0 == rolle).map(|p| p.1.clone()).collect() }
/// The photo of one of a club's people with its credit line, from the pack echte-personalfotos; None without the pack,
/// without a free photo, or for a namesake at another club.
pub fn foto(club: &str, name: &str) -> Option<Bild> {
    static F: OnceLock<HashMap<(String, String), Bild>> = OnceLock::new();
    F.get_or_init(|| crate::pakete::datei("personalfotos.json").and_then(|d| Some(fotos(&std::fs::read_to_string(&d).ok()?, d.parent()?))).unwrap_or_default())
        .get(&(norm(club), norm(name))).cloned()
}
/// personalfotos.json by (club, person); the pictures lie in fotos/ next to it (only the file name counts, so a pack can't
/// point anywhere else).
fn fotos(json: &str, ordner: &Path) -> HashMap<(String, String), Bild> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let mut m = HashMap::new();
    for f in v["fotos"].as_array().into_iter().flatten() {
        let s = |k: &str| f[k].as_str().unwrap_or_default();
        let Some(datei) = Path::new(s(crate::id("datei"))).file_name().map(|n| ordner.join(crate::id("fotos")).join(n)) else { continue };
        let bild = Bild { datei, nachweis: crate::tf!("ui.foto.nachweis", s("urheber"), s("lizenz")) }; // roh
        for verein in [s(crate::id("verein")), s("verein_lokal")].into_iter().filter(|x| !x.is_empty()) { m.entry((norm(verein), norm(s(crate::id("name"))))).or_insert_with(|| bild.clone()); }
    }
    m
}
/// Inbox sender role (posteingang.toml [von]) to the roles of the list.
pub fn amt(rolle: &str) -> &'static [&'static str] {
    match rolle {
        "praesident" => &["president", "chairman"], // roh
        "sportdirektor" => &["sporting_director"], // roh
        "finanzen" => &["finance_director", "ceo"], // roh
        "arzt" => &["doctor"], // roh
        "jugendtrainer" => &["academy_head", "youth_coach"], // roh
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    /// Which listed clubs find no club of a real world: CALCIOM_WELT=<world> cargo test --release abgleich -- --ignored --nocapture
    #[test]
    #[ignore]
    fn abgleich_mit_welt() {
        let Ok(d) = std::env::var("CALCIOM_WELT") else { return };
        let w = crate::world::World::from_pesdb(std::path::Path::new(&d), 1).unwrap();
        let welt: std::collections::HashSet<String> = w.clubs.iter().map(|c| super::norm(&c.name)).collect();
        let fehlt: Vec<&String> = super::tabelle().keys().filter(|k| !welt.contains(*k)).collect();
        let treffer = w.clubs.iter().filter(|c| super::tabelle().contains_key(&super::norm(&c.name))).count();
        eprintln!("{treffer} Vereine der Welt mit Namen; Schlüssel ohne Verein: {fehlt:?}");
    }
    /// A person's photo is found under both names of the club; a namesake at another club, or no pack, gets none.
    #[test]
    fn foto_nur_beim_eigenen_verein() {
        let j = r#"{"fotos":[{"verein":"Bayern Munich","verein_lokal":"FC Bayern München","name":"Hans Muster","datei":"../../fotos/a.png","urheber":"Jane Doe","lizenz":"CC BY-SA 4.0"}]}"#; // roh
        let m = super::fotos(j, std::path::Path::new("/p"));
        let hat = |club: &str, name: &str| m.get(&(super::norm(club), super::norm(name)));
        let b = hat("Bayern München", "Hans Muster").unwrap(); // roh
        assert_eq!(b.datei, std::path::Path::new("/p/fotos/a.png"), "only files of the pack");
        assert!(b.nachweis.contains("Jane Doe") && b.nachweis.contains("CC BY-SA 4.0"), "{}", b.nachweis); // roh
        assert!(hat("Arsenal", "Hans Muster").is_none() && hat("Bayern München", "Hans Meier").is_none()); // roh
        assert!(super::fotos("", std::path::Path::new("/p")).is_empty(), "no pack: the drawn figure");
    }
    /// An old sporting director counts only when he is sure, a recent one always; without date and mark nobody counts.
    #[test]
    fn alte_sportdirektoren_zaehlen_nicht() {
        let mut t = "[clubs.\"Musterstadt\"]\n".to_string(); // roh
        for (name, rest) in [("Tag davor", "sicher = false\nstand = \"2026-05-31\""), ("Stichtag", "sicher = false\nstand = \"2026-06-01\""), ("Alt sicher", "sicher = true\nstand = \"2019-04-09\""), // roh
            ("Ohne beides", ""), ("Nur Monat", "stand = \"2026-05\""), ("Ohne Marke", "stand = \"2026-11-23\"")] { // roh
            t += &format!("[[clubs.\"Musterstadt\".people]]\nrole = \"sporting_director\"\nname = \"{name}\"\n{rest}\n"); // roh
        }
        t += "[[clubs.\"Musterstadt\".people]]\nrole = \"president\"\nname = \"Chefin\"\nsicher = true\n"; // roh
        assert_eq!(super::verlaesslich(&super::lesen(&t)[&super::norm("Musterstadt")]), ["Stichtag", "Alt sicher", "Ohne Marke"]); // roh
    }
    /// Every photo of the pack belongs to someone the boards list names at that club, is a PNG that opens, and has a free licence.
    #[test]
    fn fotos_des_pakets_passen() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        let (Some(d), Some(_)) = (crate::pakete::datei("personalfotos.json"), crate::pakete::datei("vereinsfuehrung.toml")) else { eprintln!("ÜBERSPRUNGEN: Paket echte-personalfotos fehlt"); return };
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&d).unwrap()).unwrap();
        let alle = v["fotos"].as_array().unwrap();
        assert!(alle.len() > 50);
        for f in alle {
            let s = |k: &str| f[k].as_str().unwrap_or_else(|| panic!("{k} fehlt: {f}"));
            assert!(super::tabelle()[&super::norm(s("verein"))].iter().any(|p| p.1 == s("name")), "{f}");
            let b = super::foto(s("verein"), s("name")).unwrap();
            let i = image::open(&b.datei).unwrap();
            assert!(i.width() == i.height() && i.width() >= 192, "{f}");
            assert!(["CC0", "CC BY ", "CC BY-SA ", "Public domain"].iter().any(|l| s("lizenz").starts_with(l)) && !s("urheber").is_empty() && s("seite").starts_with("https://commons.wikimedia.org/"), "{f}"); // roh
        }
    }
    #[test]
    fn namen_gefunden() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        if crate::pakete::datei("vereinsfuehrung.toml").is_none() { eprintln!("ÜBERSPRUNGEN: Paket echte-vereinsfuehrung fehlt"); return; }
        assert!(super::tabelle().len() >= 150);
        assert_eq!(super::norm("Bayern München"), super::norm("Bayern Munich"));
        assert!(super::person("Bayern München", &["president"]).is_some());
        assert!(super::person("Arsenal", &["president", "chairman"]).is_some());
        assert!(super::person("Gibt es nicht", &["president"]).is_none()); // roh
    }
}
