//! Real club and player data up to summer 2026 (pesm/fl/sim/realdaten.py; data realdaten/vereine.json and spieler.json
//! of the pack echte-vereinsgeschichte; without it there are none). Read only, never copied into a save: founding year, town, stadium, record players,
//! league titles, legends, rivals and titles of 145 clubs; career stations and titles of 305 players. The pack
//! echte-laufbahnen (realdaten/laufbahnen.json, Wikipedia seasons up to 2025-26) replaces the stations of every player it has.
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Default)]
pub struct Verein {
    pub gruendung: Option<u32>,
    pub ort: String,
    pub stadion: String,
    /// (name, games) and (name, goals).
    pub rekordspieler: Option<(String, u32)>,
    pub rekordtorschuetze: Option<(String, u32)>,
    pub meister: u32,
    /// (name, player id in the database if known).
    pub legenden: Vec<(String, Option<u32>)>,
    /// (club, name of the duel).
    pub rivalen: Vec<(String, String)>,
    pub europa_frueher: String,
    /// Kind of title ("meister", "pokal", "cl" …) → years (season end).
    pub titel: Vec<(String, Vec<u32>)>,
}

#[derive(Default)]
pub struct Station {
    pub verein: String, pub von: u32, pub bis: Option<u32>, pub spiele: Option<u32>, pub tore: Option<u32>,
    /// On loan there; "alle" (all competitions), "liga" (league only) or "" (unknown).
    pub leihe: bool, pub art: String,
    /// Assists if the source counts them (in the pack for later pages, not shown yet).
    #[allow(dead_code)]
    pub vorlagen: Option<u32>,
}
pub struct Spieler { pub stationen: Vec<Station>, pub titel: Vec<(String, Vec<u32>)> }

pub struct Daten { pub stand: String, vereine: HashMap<String, Verein>, norm: Vec<(String, String)>, spieler: HashMap<u32, Spieler> }

pub fn daten() -> &'static Daten {
    static D: OnceLock<Daten> = OnceLock::new();
    D.get_or_init(|| lesen(&crate::pakete::oder("realdaten/vereine.json", "{}"), &crate::pakete::oder("realdaten/spieler.json", "{}"),
        &crate::pakete::oder("realdaten/laufbahnen.json", "{}")))
}

/// The data from the three pack files (each "{}" when its pack is missing).
fn lesen(vereine_json: &str, spieler_json: &str, laufbahnen_json: &str) -> Daten {
    let v: serde_json::Value = serde_json::from_str(vereine_json).unwrap_or_default();
    let s = |x: &serde_json::Value| x.as_str().unwrap_or("").to_string();
    let paar = |x: &serde_json::Value| x.as_array().and_then(|a| Some((a.first()?.as_str()?.to_string(), a.get(1)?.as_u64()? as u32)));
    let titel = |x: &serde_json::Value| -> Vec<(String, Vec<u32>)> { x.as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_array().map(|a| a.iter().filter_map(|y| y.as_u64().map(|y| y as u32)).collect()).unwrap_or_default())).collect()).unwrap_or_default() };
    let mut vereine = HashMap::new();
    for (name, d) in v["vereine"].as_object().into_iter().flatten() {
        vereine.insert(name.clone(), Verein {
            gruendung: d["g"].as_u64().map(|x| x as u32), ort: s(&d["ort"]), stadion: s(&d["st"]),
            rekordspieler: paar(&d["rs"]), rekordtorschuetze: paar(&d["rt"]), meister: d["lg"].as_u64().unwrap_or(0) as u32,
            legenden: d["leg"].as_array().map(|a| a.iter().map(|l| (s(&l["name"]), l["pid"].as_u64().map(|x| x as u32))).collect()).unwrap_or_default(),
            rivalen: d["riv"].as_array().map(|a| a.iter().filter_map(|r| Some((r.get(0)?.as_str()?.to_string(), r.get(1)?.as_str()?.to_string()))).collect()).unwrap_or_default(),
            europa_frueher: s(&d["euro_hist"]), titel: titel(&d["titel"]),
        });
    }
    let norm = vereine.keys().map(|n| (crate::trainerbank::norm(n), n.clone())).collect();
    let zahl = |x: &serde_json::Value| x.as_u64().map(|y| y as u32);
    let stationen = |e: &serde_json::Value| -> Vec<Station> { e["stationen"].as_array().map(|a| a.iter().map(|x| Station {
        verein: { let w = s(&x["w"]); if w.is_empty() { s(&x["v"]) } else { w } },
        von: x["von"].as_u64().unwrap_or(0) as u32, bis: zahl(&x["bis"]), spiele: zahl(&x["spiele"]), tore: zahl(&x["tore"]),
        leihe: x["leihe"].as_bool().unwrap_or(false), vorlagen: zahl(&x["vorlagen"]), art: s(&x["art"]),
    }).collect()).unwrap_or_default() };
    let sp: serde_json::Value = serde_json::from_str(spieler_json).unwrap_or_default();
    let mut spieler: HashMap<u32, Spieler> = sp["spieler"].as_object().into_iter().flatten()
        .filter_map(|(k, e)| Some((k.parse().ok()?, Spieler { stationen: stationen(e), titel: titel(&e["titel"]) }))).collect();
    // the season-exact careers replace the stations; titles stay
    let lb: serde_json::Value = serde_json::from_str(laufbahnen_json).unwrap_or_default();
    for (k, e) in lb["spieler"].as_object().into_iter().flatten() {
        let (Ok(id), st) = (k.parse::<u32>(), stationen(e)) else { continue };
        if st.is_empty() { continue; }
        spieler.entry(id).or_insert_with(|| Spieler { stationen: vec![], titel: vec![] }).stationen = st;
    }
    Daten { stand: s(&v["stand"]), vereine, norm, spieler }
}

/// Career total: the real stations, the finished seasons of this save and the running one (games, goals, and whether a
/// real station has no numbers, so the total is only a lower bound). The real data ends with 2025-26 and the save
/// begins with 2026-27, so nothing is counted twice.
pub fn gesamt<'a>(echt: impl IntoIterator<Item = &'a Station>, gespielt: &[(u32, String, u16, u16, f32)], laufend: (u16, u16)) -> (u32, u32, bool) {
    let mut s = (laufend.0 as u32, laufend.1 as u32, false);
    for st in echt { s.0 += st.spiele.unwrap_or(0); s.1 += st.tore.unwrap_or(0); s.2 |= st.spiele.is_none(); }
    for x in gespielt { s.0 += x.2 as u32; s.1 += x.3 as u32; }
    s
}

/// The real data of a club by its name in the world: exact, otherwise the same normalized name (FC, years and
/// accents ignored, like the coach bank).
pub fn verein(name: &str) -> Option<&'static Verein> {
    let d = daten();
    if let Some(v) = d.vereine.get(name) { return Some(v); }
    let n = crate::trainerbank::norm(name);
    d.norm.iter().find(|(k, _)| *k == n).and_then(|(_, orig)| d.vereine.get(orig))
}

/// The real career of a player (database id) or None.
pub fn spieler(id: u32) -> Option<&'static Spieler> { daten().spieler.get(&id) }

/// The name of the duel between two clubs from the real data (both directions), or None.
pub fn derby(a: &str, b: &str) -> Option<&'static str> {
    let passt = |x: &str, y: &str| x == y || crate::trainerbank::norm(x) == crate::trainerbank::norm(y);
    for (eins, zwei) in [(a, b), (b, a)] {
        if let Some(v) = verein(eins) {
            if let Some((_, label)) = v.rivalen.iter().find(|(c, _)| passt(c, zwei)) { return Some(label.as_str()); }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vereine_und_spieler_aus_den_echtdaten() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        if crate::pakete::datei("realdaten/vereine.json").is_none() { assert!(daten().vereine.is_empty()); eprintln!("ÜBERSPRUNGEN: Paket echte-vereinsgeschichte fehlt"); return; }
        let mu = verein("Manchester United").unwrap();
        assert_eq!((mu.gruendung, mu.stadion.as_str(), mu.meister), (Some(1878), "Old Trafford", 20));
        assert_eq!(mu.rekordspieler.as_ref().unwrap(), &("Bobby Charlton".to_string(), 758));
        // tolerant name: the world may write "FC Bayern München"
        assert!(verein("FC Bayern München").is_some());
        assert_eq!(derby("Liverpool FC", "Manchester United"), Some("Nordwest-Derby"));
        assert_eq!(derby("Sunderland AFC", "Newcastle United"), Some("Tyne-Wear-Derby"));
        assert!(derby("Sunderland AFC", "Arsenal FC").is_none());
        let messi = spieler(7511).unwrap();
        // from echte-vereinsgeschichte ("FC Barcelona") or, with echte-laufbahnen, from the season table ("Barcelona")
        assert!(messi.stationen.iter().any(|s| s.verein.contains("Barcelona") && s.spiele == Some(778)));
        assert!(messi.titel.iter().any(|(k, j)| k == "Champions League" && j.len() == 4));
    }

    const SPIELER: &str = r#"{"spieler":{"7511":{"stationen":[{"v":"Barcelona","w":"FC Barcelona","von":2004,"bis":2021,"spiele":778,"tore":672}],"titel":{"Champions League":[2006,2009]}}}}"#;
    const LAUFBAHNEN: &str = r#"{"spieler":{"7511":{"stationen":[{"v":"FC Barcelona","von":2004,"bis":2021,"spiele":778,"tore":672,"art":"alle"},{"v":"Inter Miami CF","von":2023,"spiele":64,"tore":50,"vorlagen":30,"art":"alle"}]},
        "127544":{"stationen":[{"v":"Arsenal FC","von":2018,"spiele":280,"tore":75,"art":"alle"},{"v":"Hull City","von":2017,"bis":2018,"leihe":true}]}}}"#;

    #[test]
    fn laufbahnen_ersetzen_nur_die_stationen() {
        // without the pack: exactly as before
        let ohne = lesen("{}", SPIELER, "{}");
        let m = &ohne.spieler[&7511];
        assert_eq!((m.stationen.len(), m.stationen[0].verein.as_str(), m.stationen[0].leihe, m.stationen[0].art.as_str()), (1, "FC Barcelona", false, ""));
        assert!(!ohne.spieler.contains_key(&127544));
        // with it: its stations replace the old ones, the titles stay, new players come in
        let mit = lesen("{}", SPIELER, LAUFBAHNEN);
        let m = &mit.spieler[&7511];
        assert_eq!(m.stationen.len(), 2);
        assert_eq!((m.stationen[1].bis, m.stationen[1].vorlagen, m.stationen[1].art.as_str()), (None, Some(30), "alle"));
        assert_eq!(m.titel.len(), 1, "titles from spieler.json stay");
        let s = &mit.spieler[&127544];
        assert!(s.stationen[1].leihe && s.stationen[1].spiele.is_none() && s.titel.is_empty());
        // both files broken or missing: nothing, no panic
        assert!(lesen("{}", "kaputt", "auch kaputt").spieler.is_empty());
    }

    #[test]
    fn laufbahn_gesamt_zaehlt_nichts_doppelt() {
        let mit = lesen("{}", SPIELER, LAUFBAHNEN);
        let gespielt = vec![(0, "Inter Miami CF".to_string(), 30, 20, 7.1)];
        // real 778 + 64, season 2026-27 finished in the save 30, running season 5
        assert_eq!(gesamt(&mit.spieler[&7511].stationen, &gespielt, (5, 2)), (877, 744, false));
        // a real station without numbers makes it a lower bound
        assert_eq!(gesamt(&mit.spieler[&127544].stationen, &[], (0, 0)), (280, 75, true));
        assert_eq!(gesamt(&[], &[], (3, 1)), (3, 1, false));
    }
}
