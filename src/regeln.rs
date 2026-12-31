//! The rule numbers of the Python original (core/**/*.toml, core/config/*.json), copied unchanged into
//! assets/regeln/. Code asks for a number by file and dotted path; a missing number is a bug (test `alle_zahlen_da`).
use std::sync::OnceLock;

const DATEIEN: &[(&str, &str)] = &[
    (crate::id("entwicklung"), include_str!("../assets/regeln/entwicklung.toml")),
    (crate::id("gespraeche"), include_str!("../assets/regeln/gespraeche.toml")),
    (crate::id("vereinswelt"), include_str!("../assets/regeln/vereinswelt.toml")),
    (crate::id("laufbahn"), include_str!("../assets/regeln/laufbahn.toml")),
    (crate::id("manager"), include_str!("../assets/regeln/manager.toml")),
    (crate::id("medien"), include_str!("../assets/regeln/medien.toml")),
    (crate::id("transfers"), include_str!("../assets/regeln/transfers.toml")),
    (crate::id("scouting"), include_str!("../assets/regeln/scouting.toml")),
    (crate::id("assistent"), include_str!("../assets/regeln/regeln.toml")),
    (crate::id("akademie"), include_str!("../assets/regeln/akademie.toml")),
    (crate::id("jugend"), include_str!("../assets/regeln/jugend.toml")),
    ("nachwuchs", include_str!("../assets/regeln/nachwuchs.toml")), // roh
    (crate::id("jugendakademie"), include_str!("../assets/regeln/jugendakademie.toml")),
    (crate::id("trainingszentren"), include_str!("../assets/regeln/trainingszentren.toml")),
    (crate::id("positionsrollen"), include_str!("../assets/regeln/positionsrollen.toml")),
    ("standards", include_str!("../assets/regeln/standards.toml")), // roh
    ("spieltiefe", include_str!("../assets/regeln/spieltiefe.toml")), // roh
    ("ki_denkt", include_str!("../assets/regeln/ki_denkt.toml")), // roh
    (crate::id("statistik"), include_str!("../assets/regeln/statistik.toml")),
    ("verhalten", include_str!("../assets/regeln/verhalten.toml")), // roh
    ("spieler_dna", include_str!("../assets/regeln/spieler_dna.toml")), // roh
    ("herausragend", include_str!("../assets/regeln/herausragend.toml")), // roh
    (crate::id("nationaltrainer"), include_str!("../assets/regeln/nationaltrainer.toml")),
    (crate::id("nationalwettbewerbe"), include_str!("../assets/regeln/nationalwettbewerbe.toml")),
    (crate::id("praesidium"), include_str!("../assets/regeln/praesidium.toml")),
    (crate::id("handy"), include_str!("../assets/regeln/handy.toml")),
    (crate::id("taktikwirkung"), include_str!("../assets/regeln/taktikwirkung.toml")),
    ("ki_trainer", include_str!("../assets/regeln/ki_trainer.toml")),
    (crate::id("einheiten"), include_str!("../assets/regeln/einheiten.toml")),
    (crate::id("kabine"), include_str!("../assets/regeln/kabine.toml")),
    (crate::id("konflikte"), include_str!("../assets/regeln/konflikte.toml")),
    ("zustaendig", include_str!("../assets/regeln/zustaendig.toml")), // roh
    (crate::id("personal"), include_str!("../assets/regeln/personal.toml")),
    (crate::id("gegner"), include_str!("../assets/regeln/gegner.toml")),
    ("budget_start", include_str!("../assets/regeln/budget_start.toml")),
    (crate::id("vereinsgeld"), include_str!("../assets/regeln/vereinsgeld.toml")),
    ("pokalnamen", include_str!("../assets/regeln/pokalnamen.toml")), // roh
    ("spielstile", include_str!("../assets/regeln/spielstile.toml")), // roh
    ("gutgespraech", include_str!("../assets/regeln/gutgespraech.toml")), // roh
    ("zufall_ereignis", include_str!("../assets/regeln/zufall_ereignis.toml")), // roh
    ("statistik_ziele", include_str!("../assets/regeln/statistik_ziele.toml")), // roh
    ("spielideen", include_str!("../assets/regeln/spielideen.toml")), // roh
    ("korridore", include_str!("../assets/regeln/korridore.toml")), // roh
    ("ligapreise", include_str!("../assets/regeln/ligapreise.toml")), // roh
    ("privat", include_str!("../assets/regeln/privat.toml")), // roh
    ("uefa", include_str!("../assets/regeln/uefa.toml")), // roh
    ("skilltree", include_str!("../assets/regeln/skilltree.toml")), // roh
    ("anstoss", include_str!("../assets/regeln/anstoss.toml")), // roh
    ("kalender", include_str!("../assets/regeln/kalender.toml")), // roh
    (crate::id("farm"), include_str!("../assets/regeln/farm.toml")),
    (crate::id("belastung"), include_str!("../assets/regeln/belastung.toml")),
    ("eingespielt", include_str!("../assets/regeln/eingespielt.toml")), // roh
    ("exverein", include_str!("../assets/regeln/exverein.toml")), // roh
    ("ausdauer", include_str!("../assets/regeln/ausdauer.toml")), // roh
    ("verletzungen", include_str!("../assets/regeln/verletzungen.toml")), // roh
    (crate::id("medizin"), include_str!("../assets/regeln/medizin.toml")),
    (crate::id("praemien"), include_str!("../assets/regeln/praemien.toml")),
    (crate::id("arbeitserlaubnis"), include_str!("../assets/regeln/arbeitserlaubnis.toml")),
    (crate::id("wetter"), include_str!("../assets/regeln/wetter.toml")),
    (crate::id("spieltag"), include_str!("../assets/regeln/spieltag.toml")),
    (crate::id("ligaprofile"), include_str!("../assets/regeln/ligaprofile.toml")),
    (crate::id("namen"), include_str!("../assets/regeln/namen.toml")),
    (crate::id("entwicklung2"), include_str!("../assets/regeln/entwicklung2.toml")),
    (crate::id("entwicklung3"), include_str!("../assets/regeln/entwicklung3.toml")),
    ("entwicklung_pesm", include_str!("../assets/regeln/entwicklung_pesm.toml")),
    ("gesamtwert", include_str!("../assets/regeln/gesamtwert.toml")), // roh
    ("wertung", include_str!("../assets/regeln/wertung.toml")), // roh
    ("wertegruppen", include_str!("../assets/regeln/wertegruppen.toml")), // roh
    ("live_spiel", include_str!("../assets/regeln/live_spiel.toml")),
    ("ingame_bilder", include_str!("../assets/regeln/ingame_bilder.toml")), // roh
    (crate::id("posteingang"), include_str!("../assets/regeln/posteingang.toml")),
    (crate::id("drosselung"), include_str!("../assets/regeln/drosselung.toml")),
    (crate::id("spielgefuehl"), include_str!("../assets/regeln/spielgefuehl.toml")),
    (crate::id("klauseln"), include_str!("../assets/regeln/klauseln.toml")),
    (crate::id("meilensteine"), include_str!("../assets/regeln/meilensteine.toml")),
    (crate::id("kaderregeln"), include_str!("../assets/regeln/kaderregeln.toml")),
    ("kaderschutz", include_str!("../assets/regeln/kaderschutz.toml")), // roh
    ("vereinsprofile", include_str!("../assets/regeln/vereinsprofile.toml")), // roh
    ("sportdirektor", include_str!("../assets/regeln/sportdirektor.toml")), // roh
    ("weltgeschehen", include_str!("../assets/regeln/weltgeschehen.toml")), // roh
    (crate::id("vorbereitung"), include_str!("../assets/regeln/vorbereitung.toml")),
    (crate::id("touren"), include_str!("../assets/regeln/touren.toml")),
    (crate::id("turniere"), include_str!("../assets/regeln/turniere.toml")),
    (crate::id("berater"), include_str!("../assets/regeln/berater.toml")),
    ("amtisch", include_str!("../assets/regeln/amtisch.toml")), // roh
    (crate::id("trainingslager"), include_str!("../assets/regeln/trainingslager.toml")),
    (crate::id("wettbewerbslook"), include_str!("../assets/regeln/wettbewerbslook.toml")),
    (crate::id("sponsoren"), include_str!("../assets/regeln/sponsoren.toml")),
    ("ruhestand", include_str!("../assets/regeln/ruhestand.toml")), // roh
    ("saisonrueckblick", include_str!("../assets/regeln/saisonrueckblick.toml")), // roh
    ("teamprofil", include_str!("../assets/regeln/teamprofil.toml")), // roh
];
const JSON: &[(&str, &str)] = &[
    (crate::id("persoenlichkeit"), include_str!("../assets/regeln/persoenlichkeit.json")),
    (crate::id("hierarchie"), include_str!("../assets/regeln/hierarchie.json")),
    (crate::id("klima"), include_str!("../assets/regeln/klima.json")),
    (crate::id("rollen"), include_str!("../assets/regeln/rollen.json")),
    (crate::id("rollenwissen"), include_str!("../assets/regeln/rollenwissen.json")),
    (crate::id("profilseite"), include_str!("../assets/regeln/profilseite.json")),
    (crate::id("kalibrierung"), include_str!("../assets/regeln/kalibrierung.json")),
    (crate::id("merkmale"), include_str!("../assets/regeln/merkmale.json")),
    (crate::id("texte"), include_str!("../assets/texte/mensch.json")),
];

fn alle() -> &'static Vec<(&'static str, serde_json::Value)> {
    static R: OnceLock<Vec<(&'static str, serde_json::Value)>> = OnceLock::new();
    R.get_or_init(|| {
        let mut v: Vec<(&str, serde_json::Value)> = DATEIEN.iter().map(|(n, t)| {
            let tv: toml::Value = toml::from_str(t).unwrap_or_else(|e| panic!("{n}.toml: {e}")); // roh
            (*n, serde_json::to_value(tv).unwrap())
        }).collect();
        v.extend(JSON.iter().map(|(n, t)| (*n, serde_json::from_str(t).unwrap_or_else(|e| panic!("{n}.json: {e}"))))); // roh
        // the real-data pack (src/pakete.rs) lays its rule files over the neutral built-in ones
        for (n, w) in v.iter_mut() {
            for (rel, toml_art) in [(format!("regeln/{n}.toml"), true), (format!("regeln/{n}.json"), false)] {
                let Some(text) = crate::pakete::echt(&rel) else { continue };
                let neu: Result<serde_json::Value, String> = if toml_art { toml::from_str::<toml::Value>(&text).map_err(|e| e.to_string()).map(|t| serde_json::to_value(t).unwrap()) } else { serde_json::from_str(&text).map_err(|e| e.to_string()) };
                match neu { Ok(mut x) => { alte_tage(n, &mut x); mischen(w, x) } Err(e) => FEHLER.lock().unwrap().push(format!("{rel}: {e}")) }
            }
        }
        // Paket 6: a copy in the data folder (never the game folder) overrides the built-in values; broken copies are ignored and reported
        let ordner = if cfg!(test) { std::env::var_os("CALCIOM_TEST_REGELN").map(Into::into) } else { Some(eigene_regeln()) };
        if let Some(o) = ordner { let f = eigene_anwenden(&mut v, &o); FEHLER.lock().unwrap().extend(f); }
        v
    })
}

static FEHLER: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
fn mischen(a: &mut serde_json::Value, b: serde_json::Value) {
    match (a, b) { (serde_json::Value::Object(x), serde_json::Value::Object(y)) => { for (k, w) in y { mischen(x.entry(k).or_insert(serde_json::Value::Null), w); } } (a, b) => *a = b }
}
fn lesen(text: &str, toml_art: bool) -> Result<serde_json::Value, String> {
    let text = text.trim_start_matches('\u{feff}'); // some Windows editors put a mark at the start
    if toml_art { toml::from_str::<toml::Value>(text).map_err(|e| e.to_string()).and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string())) } else { serde_json::from_str(text).map_err(|e| e.to_string()) }
}
/// Season days in a rule file of a data pack or in the person's copy from before the season began on 1 July (28.12.2026;
/// without `saison_ab_juli`) count from 1 August: they move by 31 days, so packs keep working with every version.
fn alte_tage(datei: &str, x: &mut serde_json::Value) {
    const TAGE: [(&str, &[&str]); 5] = [(crate::id("pokalnamen"), &["supercup_tag", "gala_tag"]), (crate::id("ligapreise"), &["ballon_nominierung", "ballon_gala", "best_shortlist", "best_gala"]),
        ("laufbahn", &["verfall_saisontag"]), ("touren", &["sommer_tag", "winter_tag", "von", "bis"]), ("transfers", &["vertrag_ab"])]; // roh
    fn weiter(x: &mut serde_json::Value, tage: &[&str]) {
        match x {
            serde_json::Value::Object(m) => for (k, w) in m.iter_mut() {
                // 1 July stays the first day after the season's change (touren.toml sommer_tag)
                match w.as_u64() { Some(d) if tage.contains(&k.as_str()) => *w = ((d as u32 + crate::date::KARRIERE_START) % crate::date::SEASON_DAYS).max(1).into(), _ => weiter(w, tage) }
            },
            serde_json::Value::Array(a) => a.iter_mut().for_each(|w| weiter(w, tage)),
            _ => {}
        }
    }
    if x.get("saison_ab_juli").is_some() { return; } // roh
    if let Some((_, tage)) = TAGE.iter().find(|t| t.0 == datei) { weiter(x, tage); }
    // shortcut: the windows per country were cut at 1 August: an old copy's are left out, the built-in ones count
    if datei == "korridore" { if let Some(m) = x.as_object_mut() { m.remove("fenster"); } } // roh
}
/// The person's copies in `ordner` over the rules `v`. A copy made by an older version lacks what came later, and a
/// number may be mistyped: what is missing or does not fit stays built in (`ueberlagern`), a broken file is left out.
/// Returns the broken files (the rules page shows them); calciom.log names every value that was filled in.
fn eigene_anwenden(v: &mut [(&'static str, serde_json::Value)], ordner: &std::path::Path) -> Vec<String> {
    let mut fehler = vec![];
    for (n, w) in v.iter_mut() {
        let Some((pfad, toml_art)) = eigene_datei_in(ordner, n) else { continue };
        let neu = std::fs::read_to_string(&pfad).map_err(|e| e.to_string()).and_then(|t| lesen(&t, toml_art)).and_then(|x| if x.is_object() == w.is_object() { Ok(x) } else { Err("no table".into()) }); // roh
        match neu {
            Ok(mut x) => {
                alte_tage(n, &mut x);
                let mut meld = vec![];
                ueberlagern(w, x, "", &mut meld);
                if !meld.is_empty() { crate::fl27::log(&format!("Eigene Regeldatei {}, eingebaut genommen: {}", pfad.display(), meld.join("; "))); } // roh
            }
            Err(e) => { crate::fl27::log(&format!("Eigene Regeldatei {} nicht lesbar, eingebaute genommen: {e}", pfad.display())); fehler.push(format!("{}: {e}", pfad.display())); } // roh
        }
    }
    fehler
}
/// Lays the person's value `b` over the built-in `a`. Tables: key by key. Lists: the person's, but of the built-in shape:
/// - entries with an `id` or `kuerzel`: the built-in ones that are missing come at the end, because the code asks for them by id
/// - an entry that lacks a field every built-in entry has gets it from its counterpart, without one it is left out
/// - numbers: a shorter list keeps the built-in rest
/// `meld` collects the places where the built-in value counts.
fn ueberlagern(a: &mut serde_json::Value, b: serde_json::Value, pfad: &str, meld: &mut Vec<String>) {
    use serde_json::Value as W;
    let zu = |k: &str| if pfad.is_empty() { k.to_string() } else { format!("{pfad}.{k}") };
    match (a, b) {
        (W::Object(x), W::Object(y)) => for (k, w) in y { match x.get_mut(&k) { Some(alt) => ueberlagern(alt, w, &zu(&k), meld), None => { x.insert(k, w); } } },
        (W::Array(x), W::Array(y)) if x.is_empty() => *x = y,
        (W::Array(x), W::Array(y)) if x.iter().all(W::is_object) => {
            let pflicht: Vec<String> = x[0].as_object().unwrap().keys().filter(|k| x.iter().all(|e| e.get(k.as_str()).is_some())).cloned().collect();
            let hat = |k: &str| pflicht.iter().any(|p| p == k);
            let id = ["id", "kuerzel"].into_iter().find(|k| hat(k)); // roh
            let namen: Vec<&str> = id.map_or_else(|| ["name", "land", "stufe"].into_iter().filter(|k| hat(k)).collect(), |k| vec![k]); // roh
            let gleich = |p: &W, q: &W| !namen.is_empty() && namen.iter().all(|k| p.get(k) == q.get(k));
            let mut neu: Vec<W> = vec![];
            for (i, e) in y.into_iter().enumerate() {
                let hier = zu(&i.to_string());
                let partner = x.iter().find(|p| gleich(p, &e)).filter(|_| x.iter().filter(|p| gleich(p, &e)).count() == 1);
                let W::Object(mut e) = e else { meld.push(hier); continue };
                // without a counterpart there is nothing to take a value from
                if partner.is_none() && !pflicht.iter().all(|k| e.get(k).is_some_and(|w| x.iter().any(|p| art(w) == art(&p[k])))) { meld.push(hier); continue; }
                for (k, w) in e.iter_mut() {
                    let Some(alt) = partner.and_then(|p| p.get(k)) else { continue };
                    let mut z = alt.clone();
                    ueberlagern(&mut z, w.take(), &format!("{hier}.{k}"), meld);
                    *w = z;
                }
                for (k, p) in pflicht.iter().filter_map(|k| Some((k, partner?))) { if !e.contains_key(k) { meld.push(format!("{hier}.{k}")); e.insert(k.clone(), p[k].clone()); } }
                neu.push(W::Object(e));
            }
            if let Some(id) = id { for p in x.iter() { if !neu.iter().any(|e| gleich(p, e)) { meld.push(zu(&p[id].to_string())); neu.push(p.clone()); } } }
            if neu.is_empty() { meld.push(pfad.to_string()); } else { *x = neu; }
        }
        (W::Array(x), W::Array(mut y)) => {
            // rows ([age, factor]) as long as the shortest built-in one; every item of a kind the list has
            let zeile = x.iter().filter_map(W::as_array).map(Vec::len).min().unwrap_or(0);
            let passt = |w: &W| x.iter().any(|p| art(p) == art(w)) && w.as_array().is_none_or(|z| z.len() >= zeile && z.iter().zip(x[0].as_array().unwrap()).all(|(q, p)| art(q) == art(p)));
            if y.is_empty() || !y.iter().all(passt) { meld.push(pfad.to_string()); return; }
            if x.iter().all(W::is_number) && y.len() < x.len() { meld.push(zu(&y.len().to_string())); y.extend_from_slice(&x[y.len()..]); }
            *x = y;
        }
        (a, b) if a.is_null() => *a = b,
        // 3.0 for a whole number stays readable as one
        (a, b) if a.is_i64() && b.as_f64().is_some_and(|f| f.fract() == 0.0 && f.abs() < 1e15) => *a = (b.as_f64().unwrap() as i64).into(),
        (a, b) if art(a) == art(&b) => *a = b,
        _ => meld.push(pfad.to_string()),
    }
}
fn art(w: &serde_json::Value) -> u8 { use serde_json::Value::*; match w { Null => 0, Bool(_) => 1, Number(_) => 2, String(_) => 3, Array(_) => 4, Object(_) => 5 } }
/// The folder for the person's own rule files (next to the careers, never in the game folder).
pub fn eigene_regeln() -> std::path::PathBuf { crate::game::save_dir().join(crate::id("../regeln")) }
fn quelle(n: &str) -> Option<(&'static str, bool)> {
    DATEIEN.iter().find(|x| x.0 == n).map(|x| (x.1, true)).or_else(|| JSON.iter().find(|x| x.0 == n).map(|x| (x.1, false)))
}
fn eigene_datei(n: &str) -> Option<(std::path::PathBuf, bool)> { eigene_datei_in(&eigene_regeln(), n) }
fn eigene_datei_in(ordner: &std::path::Path, n: &str) -> Option<(std::path::PathBuf, bool)> { let (_, t) = quelle(n)?; let p = ordner.join(format!("{n}.{}", if t { crate::id("toml") } else { crate::id("json") })); p.exists().then_some((p, t)) }
/// Every rule file with whether the person has an own copy.
pub fn dateien() -> Vec<(String, bool)> { DATEIEN.iter().chain(JSON.iter()).filter(|x| x.0 != crate::id("texte")).map(|x| (x.0.to_string(), eigene_datei(x.0).is_some())).collect() }
/// Copy a built-in rule file into the own folder to edit it (works from the next start).
pub fn kopie_anlegen(n: &str) -> Result<std::path::PathBuf, String> {
    let (text, t) = quelle(n).ok_or(crate::inhalt::t("ui.regeln.unbekannte_regeldatei"))?;
    let d = eigene_regeln();
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let p = d.join(format!("{n}.{}", if t { crate::id("toml") } else { crate::id("json") }));
    if p.exists() { return Err(crate::inhalt::t("ui.regeln.die_kopie_gibt_es_schon").into()); }
    std::fs::write(&p, text).map_err(|e| e.to_string())?;
    Ok(p)
}
pub fn fehler() -> Vec<String> { FEHLER.lock().map(|x| x.clone()).unwrap_or_default() }
/// The value at `datei` / `a.b.c` (array items by number).
pub fn wert(datei: &str, pfad: &str) -> &'static serde_json::Value {
    // asked millions of times a day: one look-up per path (the rules never change while running)
    type Merk = std::collections::HashMap<&'static str, std::collections::HashMap<String, &'static serde_json::Value>>;
    thread_local! { static C: std::cell::RefCell<Merk> = Default::default(); }
    if let Some(v) = C.with(|c| c.borrow().get(datei).and_then(|m| m.get(pfad)).copied()) { return v; }
    let (name, mut v) = alle().iter().find(|x| x.0 == datei).map(|x| (x.0, &x.1)).unwrap_or_else(|| panic!("Regeldatei {datei} fehlt")); // roh
    for teil in pfad.split('.') {
        v = match v { serde_json::Value::Array(a) => &a[teil.parse::<usize>().unwrap()], _ => &v[teil] };
    }
    if v.is_null() { panic!("Regelwert {datei}:{pfad} fehlt"); } // roh
    C.with(|c| c.borrow_mut().entry(name).or_default().insert(pfad.to_string(), v));
    v
}
/// A value of assets/texte/mensch.json in the chosen language (crate::inhalt::eigen).
pub fn text_wert(pfad: &str) -> &'static serde_json::Value { pfad.split('.').fold(crate::inhalt::eigen("mensch"), |v, p| match v { serde_json::Value::Array(a) => &a[p.parse::<usize>().unwrap_or(0)], _ => &v[p] }) }
/// A text from assets/texte/mensch.json.
pub fn t(pfad: &str) -> &'static str { pfad.split('.').fold(crate::inhalt::eigen("mensch"), |v, p| match v { serde_json::Value::Array(a) => &a[p.parse::<usize>().unwrap_or(0)], _ => &v[p] }).as_str().unwrap_or_else(|| panic!("Text {pfad} fehlt")) } // roh
/// A number from the rules.
pub fn f(datei: &str, pfad: &str) -> f32 { wert(datei, pfad).as_f64().unwrap_or_else(|| panic!("{datei}:{pfad} ist keine Zahl")) as f32 } // roh
/// A value that may be missing.
pub fn wert_oder(datei: &str, pfad: &str) -> Option<&'static serde_json::Value> {
    let mut v = &alle().iter().find(|x| x.0 == datei)?.1;
    for teil in pfad.split('.') { v = &v[teil]; }
    (!v.is_null()).then_some(v)
}
/// A number that may be missing (then `ersatz`).
pub fn f_oder(datei: &str, pfad: &str, ersatz: f32) -> f32 {
    let mut v = &alle().iter().find(|x| x.0 == datei).unwrap().1;
    for teil in pfad.split('.') { v = &v[teil]; }
    v.as_f64().map(|x| x as f32).unwrap_or(ersatz)
}

#[cfg(test)]
mod tests {
    use super::{eigene_anwenden, quelle, lesen, ueberlagern, DATEIEN, JSON};
    use serde_json::Value;
    fn eingebaut(n: &str) -> Value { let (t, art) = quelle(n).unwrap(); lesen(t, art).unwrap() }
    fn mit(n: &str, eigen: Value) -> (Value, Vec<String>) { let (mut a, mut m) = (eingebaut(n), vec![]); ueberlagern(&mut a, eigen, "", &mut m); (a, m) }

    /// A pack or copy that counts its days from 1 August keeps its dates; one with the mark is taken as it is.
    #[test]
    fn alte_saisontage() {
        let um = |n: &str, t: &str| { let mut x = lesen(t, true).unwrap(); super::alte_tage(n, &mut x); x };
        let x = um("pokalnamen", "supercup_tag = 9\ngala_tag = 88\n[supercup]\nPokal = \"Cup\""); // roh
        assert_eq!((x["supercup_tag"].as_u64(), x["gala_tag"].as_u64(), x["supercup"]["Pokal"].as_str()), (Some(40), Some(119), Some("Cup")));
        assert_eq!(um("pokalnamen", "saison_ab_juli = true\ngala_tag = 119")["gala_tag"], 119); // roh
        let x = um("touren", "sommer_tag = 334\n[[tour]]\nvon = 4\nbis = 5\nabstand = 3"); // roh
        assert_eq!((&x["sommer_tag"], &x["tour"][0]["von"], &x["tour"][0]["bis"], &x["tour"][0]["abstand"]), (&1.into(), &35.into(), &36.into(), &3.into()));
        assert!(um("korridore", "[fenster]\nJapan = [[158, 242]]").get("fenster").is_none()); // roh
        for n in ["pokalnamen", "ligapreise", "laufbahn", "touren", "transfers", "korridore"] { assert_eq!(eingebaut(n)["saison_ab_juli"], true, "{n}: a copy of it is a new one"); } // roh
    }

    /// A copy of statistik.toml from before 2.2.0 has no penalty among the kinds of chances: the first match of the day
    /// crashed. In a process of its own, because the rules are read once.
    #[test]
    fn alte_kopie_uebersteht_einen_spieltag() {
        let t = std::env::temp_dir().join(format!("calciom-regeln-{}", std::process::id()));
        std::fs::create_dir_all(&t).unwrap();
        let alt: String = quelle("statistik").unwrap().0.lines().filter(|z| !z.contains("id = \"elfmeter\"")).map(|z| format!("{z}\n")).collect();
        std::fs::write(t.join("statistik.toml"), &alt).unwrap();
        let o = std::process::Command::new(std::env::current_exe().unwrap()).args(["regeln::tests::spieltag_mit_eigenen_regeln", "--exact", "--ignored"])
            .env("CALCIOM_TEST_REGELN", &t).env("CALCIOM_KARRIEREN", &t).output().unwrap();
        let (log, danach) = (std::fs::read_to_string(t.join("calciom.log")).unwrap_or_default(), std::fs::read_to_string(t.join("statistik.toml")).unwrap());
        std::fs::remove_dir_all(&t).unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
        assert!(log.contains("statistik.toml") && log.contains("chancen.arten.\"elfmeter\""), "{log}");
        assert_eq!(danach, alt, "the person's file is never rewritten");
    }
    #[test]
    #[ignore = "run by alte_kopie_uebersteht_einen_spieltag"]
    fn spieltag_mit_eigenen_regeln() {
        let mut c = crate::game::Career::new(crate::world::testwelt(3), 0, "Test");
        c.autosave = 2; // monthly: no save in these days
        for _ in 0..5 { c.weiter().unwrap(); }
    }

    /// Every rule file: one key less at a time, anywhere, gives the built-in rules again (in lists: fields every entry has).
    #[test]
    fn ein_fehlender_schluessel_bleibt_eingebaut() {
        fn wege(v: &Value, p: &str, raus: &mut Vec<String>) {
            match v {
                Value::Object(o) => for (k, w) in o { let q = format!("{p}/{}", k.replace('~', "~0").replace('/', "~1")); wege(w, &q, raus); raus.push(q); },
                Value::Array(l) => if let Some(e) = l.first().filter(|e| e.is_object()) {
                    let mut innen = vec![];
                    wege(e, "", &mut innen);
                    // the id says which entry it is
                    raus.extend(innen.into_iter().filter(|q| l.iter().all(|e| e.pointer(q).is_some()) && !["/id", "/kuerzel", "/name", "/land", "/stufe"].contains(&q.as_str()) && q.matches('/').count() == 1).map(|q| format!("{p}/0{q}")));
                },
                _ => {}
            }
        }
        for n in DATEIEN.iter().chain(JSON).map(|x| x.0) {
            let voll = eingebaut(n);
            assert_eq!(mit(n, voll.clone()), (voll.clone(), vec![]), "{n}: an unchanged copy changes nothing");
            let mut alle = vec![];
            wege(&voll, "", &mut alle);
            // big files: every n-th key
            for q in alle.iter().step_by(alle.len() / 60 + 1) {
                let mut eigen = voll.clone();
                let (o, k) = q.rsplit_once('/').unwrap();
                eigen.pointer_mut(o).unwrap().as_object_mut().unwrap().remove(&k.replace("~1", "/").replace("~0", "~")).unwrap();
                // a list whose entries are told apart by nothing leaves the changed one out
                let (neu, m) = mit(n, eigen);
                assert!(neu == voll || !m.is_empty(), "{n}: {q}");
                assert!(neu.pointer(q).is_some(), "{n}: {q} is gone");
            }
        }
    }

    #[test]
    fn eigene_werte_bleiben() {
        let mut eigen = eingebaut("statistik");
        let arten = eigen["chancen"]["arten"].as_array_mut().unwrap();
        arten.pop();
        arten[0]["anteil"] = 0.5.into();
        arten[1]["xg"] = "a lot".into();
        let (neu, m) = mit("statistik", eigen);
        let (a, alt) = (&neu["chancen"]["arten"], &eingebaut("statistik")["chancen"]["arten"]);
        assert_eq!((&a[0]["anteil"], &a[1]["xg"]), (&0.5.into(), &alt[1]["xg"]));
        assert_eq!(a.as_array().unwrap().last(), alt.as_array().unwrap().last(), "the penalty is back, at the end as in the built-in list");
        assert_eq!(m, ["chancen.arten.1.xg", "chancen.arten.\"elfmeter\""]);
        let lauf = |a: Value, b: Value| { let (mut a, mut m) = (a, vec![]); ueberlagern(&mut a, b, "", &mut m); (a, m.len()) };
        use serde_json::json;
        assert_eq!(lauf(json!({"n": [1, 2, 3], "w": ["a", "b"], "x": 1}), json!({"n": [7], "w": ["c"], "x": 2.0, "own": 1})), (json!({"n": [7, 2, 3], "w": ["c"], "x": 2, "own": 1}), 1));
        assert_eq!(lauf(json!({"r": [[16, 2.0], [20, 1.0]], "x": 1}), json!({"r": [[18, 3.0]], "x": [1]})), (json!({"r": [[18, 3.0]], "x": 1}), 1));
        assert_eq!(lauf(json!({"r": [[16, 2.0]]}), json!({"r": [[18]]})), (json!({"r": [[16, 2.0]]}), 1));
    }

    #[test]
    fn kaputte_datei_nimmt_die_eingebaute() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let vorher = std::env::var_os("CALCIOM_KARRIEREN");
        let t = std::env::temp_dir().join(format!("calciom-regeln-kaputt-{}", std::process::id()));
        std::fs::create_dir_all(&t).unwrap();
        std::env::set_var("CALCIOM_KARRIEREN", &t); // calciom.log
        std::fs::write(t.join("statistik.toml"), "[chancen\narten = ").unwrap();
        std::fs::write(t.join("klima.json"), b"\xff\xfe{").unwrap();
        std::fs::write(t.join("farm.toml"), "\u{feff}").unwrap();
        let namen = ["statistik", "klima", "farm"];
        let mut v: Vec<(&'static str, Value)> = namen.iter().map(|n| (*n, eingebaut(n))).collect();
        let fehler = eigene_anwenden(&mut v, &t);
        let log = std::fs::read_to_string(t.join("calciom.log")).unwrap();
        match vorher { Some(x) => std::env::set_var("CALCIOM_KARRIEREN", x), None => std::env::remove_var("CALCIOM_KARRIEREN") }
        std::fs::remove_dir_all(&t).unwrap();
        assert_eq!(fehler.len(), 2, "{fehler:?}");
        assert!(log.contains("statistik.toml") && log.contains("klima.json"));
        for (n, w) in v { assert_eq!(w, eingebaut(n)); }
    }
    #[test]
    fn alle_zahlen_da() {
        assert_eq!(super::f("entwicklung", "moral.rate"), 0.12);
        assert_eq!(super::f("klima", "je_takt"), 8.0);
        assert_eq!(super::f("vereinswelt", "praesidium.ultimatum_tage"), 60.0);
        assert_eq!(super::f("persoenlichkeit", "zufall.grenze"), 12.0);
        assert_eq!(super::f("laufbahn", "gehalt.basis"), 250000.0);
        let mut a = serde_json::json!({"x": {"y": 1, "z": 2}});
        super::mischen(&mut a, serde_json::json!({"x": {"y": 5}}));
        assert_eq!(a, serde_json::json!({"x": {"y": 5, "z": 2}}), "an own copy overrides only what it names");
        // the handbook describes this build, not the old flow of the Python version
        let hb = include_str!("../assets/texte/handbuch_texte.json");
        for alt in ["einlesen", "Einlesen", "vorgemerkt", "Lehrg", "Fitspritze", "Sandbox", "Preset", "Meister-Liga", "Spielstand einl"] { assert!(!hb.contains(alt), "Handbuch erwähnt noch „{alt}“"); }
        let h: serde_json::Value = serde_json::from_str(include_str!("../assets/texte/handbuch.json")).unwrap();
        let t: serde_json::Value = serde_json::from_str(hb).unwrap();
        for k in h["kapitel"].as_array().unwrap() { let id = k["id"].as_str().unwrap(); assert!(t[format!("handbuch.{id}.titel")].is_string(), "Kapitel {id} ohne Text"); }
    }
}
