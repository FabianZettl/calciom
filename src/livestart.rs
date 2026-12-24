//! Live start (Reddit 21.12., Fabian 21.12.): a new career begins on today's date of the real season. Results, tables and
//! scorers come from free sources: OpenLigaDB (ODbL) read at the start, and the data pack echte-saison-live (Wikipedia,
//! CC BY-SA, built daily). An optional "Extended" source (ratings, absentees, form) is read locally and only when the
//! person switches it on; it sits behind the trait `Erweitert`, and when it is blocked the start falls back to the free
//! sources. The pack live-quellen holds only addresses and club lists: without it there is no live start.
//! Nothing is guessed: a player who is not exactly one member of his club's squad stays out and is listed.
use crate::game::Career;
use crate::world::World;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// The real season as read: leagues, player figures, absentees, form.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Saisonstand {
    /// CalcioM season (0 = 2026/27) and the last day of it with real results.
    pub saison: u32,
    pub stand: u32,
    /// What each source gave, for the preview.
    pub quellen: Vec<String>,
    pub ligen: Vec<LigaStand>,
    pub spieler: Vec<SpielerZahl>,
    pub fehlend: Vec<Ausfall>,
    pub form: Vec<FormInfo>,
    /// Cups and European cups: their real matches (Fabian 21.12.).
    pub pokale: Vec<PokalStand>,
    /// Real moves since the world's data: (player number, from club, to club, promoted from the club's own youth or
    /// second team), from the clubs' current squads.
    pub wechsel: Vec<(u32, u32, u32, bool)>,
    /// Players of a real squad the world does not have (created at the start, Fabian 21.12.).
    pub neu: Vec<Neu>,
    /// The real transfers were asked for (the switch in the wizard): SoFIFA's clubs and loans count too.
    pub echte_wechsel: bool,
    /// Names a source has that the world cannot place (club or player); shown at the end as "not taken over".
    pub offen: Vec<String>,
    /// ESPN leagues whose match reports are read after the start, in the background (the own league's come at once).
    pub nachladen: Vec<String>,
    /// Real moves agreed for later (Transfermarkt: the winter window, the coming summer).
    pub kuenftig: Vec<Kuenftig>,
    /// The real shirt numbers of the squads read (ESPN): the player by his number in the world or, new, by name.
    pub nummern: Vec<Nummer>,
    /// OpenLigaDB did not answer: its matches came from the pack.
    #[serde(skip)]
    pub offline: bool,
    /// The last day of the pack echte-saison-live, when it gave one.
    #[serde(skip)]
    pub paket_tag: Option<u32>,
}
/// A real move agreed for later: the club he joins (world number), the player (name, age, nationalities, short
/// position), the club he leaves (the source's name), the fee in euros, in the winter window (1 January) or the summer.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Nummer { pub verein: u32, pub pid: Option<u32>, pub name: String, pub nr: u8 }
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Kuenftig { pub nach: u32, pub name: String, pub alter: u8, pub nat: Vec<String>, pub pos: String, pub von: String, pub ablose: f64, pub winter: bool }
/// One league: its matches (club numbers of the world), deductions (points taken), and where only a table is known,
/// that table (club, [p, w, d, l, gf, ga, pts]); with matches too, the table holds only what they leave out. `voll`: the list holds the whole season, future matches included.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LigaStand { pub land: String, pub stufe: u8, pub quelle: String, pub spiele: Vec<Spiel>, pub abzug: Vec<(u32, i32)>, pub tabelle: Vec<(u32, [i32; 7])>, pub voll: bool }
/// A match: season day when known, home, away, score when played, scorers (club, name, minute; own goals left out).
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Spiel {
    pub tag: Option<u32>, pub h: u32, pub a: u32, pub tore: Option<(u8, u8)>, pub schuetzen: Vec<(u32, String, u8)>, pub karten: Vec<(u32, String, u8, bool)>,
    /// ESPN's number of the match, and from its match report who played (line-ups, substitutions, the players' figures)
    /// and who set up the goals (club, name, minute).
    pub espn: String, pub einsatz: Vec<Einsatz>, pub vorlagen: Vec<(u32, String, u8)>,
}
/// A player in a real match: club, name, on and off (minutes), goalkeeper, and his figures from the match report.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Einsatz {
    pub verein: u32, pub name: String, pub von: u8, pub bis: u8, pub torwart: bool, pub abwehr: bool,
    pub tore: u8, pub vorlagen: u8, pub schuesse: u8, pub aufs_tor: u8, pub paraden: u8, pub fouls: u8, pub gegentore: u8, pub eigentore: u8, pub gelb: u8, pub rot: u8,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SpielerZahl { pub verein: u32, pub name: String, pub tore: Option<u16>, pub vorlagen: Option<u16>, pub spiele: Option<u16>, pub note: Option<f32> }
/// A cup's real matches: `art` 0 a national cup (`land`, `nr` 0 the cup, 1 the league cup), 1 Champions League,
/// 2 Europa League, 3 Conference League. `spieltag`: the league phase's matchday (1–8), 0 a knock-out round.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PokalStand { pub art: u8, pub nr: u8, pub land: String, pub quelle: String, pub spiele: Vec<PokalSpiel>, pub fehlt: Vec<String> }
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PokalSpiel {
    pub tag: Option<u32>, pub h: u32, pub a: u32, pub tore: Option<(u8, u8)>, pub elfer: Option<(u8, u8)>, pub spieltag: u8,
    /// The source's names (a club the world lacks has number 0: an amateur club of the cup), the round (1 = the first
    /// the source lists; 0 unknown), scorers and cards as in a league match.
    pub hn: String, pub an: String, pub runde: u8, pub schuetzen: Vec<(u32, String, u8)>, pub karten: Vec<(u32, String, u8, bool)>,
}
/// Out: injured (days to return, kind) or banned.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ausfall { pub verein: u32, pub name: String, pub tage: u16, pub grund: String, pub sperre: bool, pub geschaetzt: bool }
/// Form of a player: his last grades (newest last), the season mean, minutes in the last three weeks, matches in a row
/// with a goal, an assist or a grade of 7.5 and more.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FormInfo { pub verein: u32, pub name: String, pub noten: Vec<f32>, pub schnitt: f32, pub minuten: u16, pub lauf: u8 }

// ---------------------------------------------------------------- the pack live-quellen
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Quellen { pub saison: i32, pub openligadb: Oldb, pub sofascore: Sofa, pub espn: Espn, pub transfermarkt: Tm, pub vereine: HashMap<String, u32> }
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Oldb { pub adresse: String, pub ligen: Vec<OldbLiga>, pub pokale: Vec<OldbPokal> }
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct OldbPokal { pub kuerzel: String, pub art: u8, pub land: String, pub nr: u8 }
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct OldbLiga { pub kuerzel: String, pub land: String, pub stufe: u8 }
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Sofa { pub adresse: String, pub ligen: Vec<SofaLiga> }
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct SofaLiga { pub id: u32, pub land: String, pub stufe: u8 }
/// ESPN (unofficial JSON, extended switch) and Transfermarkt (injured players, always): a league each by its code.
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Espn { pub adresse: String, pub ligen: Vec<OldbLiga>, pub kader: Vec<String>, pub pokale: Vec<OldbPokal>, pub berichte: Vec<String> }
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Tm { pub adresse: String, pub ligen: Vec<OldbLiga> }

/// The addresses and club lists of the pack live-quellen; None without it (no live start then).
pub fn quellen() -> Option<Quellen> { serde_json::from_str(&crate::pakete::echt(crate::id("live/quellen.json"))?).ok() }

/// Words of a name without accents, lower case.
fn woerter(s: &str) -> Vec<String> { crate::trainerbank::ohne_akzente(s).split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()).map(String::from).collect() }
// (a city after the name, as in "FC Twente Enschede", counts as filler too)
const FUELL: [&str; 42] = ["enschede", "fc", "cf", "afc", "sc", "ac", "as", "ss", "us", "cd", "ud", "sd", "rc", "club", "de", "the", "football", "futbol", "calcio", "f", "c", "a", "s", "if", "fk", "sk", "bk", "cp", "ec", "se", "sv", "vfl", "vfb", "tsg", "1", "sad", "rcd", "ca", "1899", "04", "05", "07"]; // roh
/// English city names of the sources and the local ones of the world.
/// (applied to both sides, so the German names of OpenLigaDB's European cups meet the world's too)
const STADT: [(&str, &str); 40] = [("munich", "munchen"), ("cologne", "koln"), ("nuremberg", "nurnberg"), ("rome", "roma"), ("rom", "roma"), ("turin", "torino"), ("lisbon", "lisboa"), ("lissabon", "lisboa"), ("vienna", "wien"), ("prague", "praha"), ("prag", "praha"), ("seville", "sevilla"), ("mailand", "milan"), ("milano", "milan"), ("brugge", "brugge"), ("piraus", "piraeus"), ("pireus", "piraeus"), ("nikosia", "nicosia"), ("kopenhagen", "kobenhavn"), ("copenhagen", "kobenhavn"), ("belgrad", "beograd"), ("belgrade", "beograd"), ("athen", "athens"), ("tiflis", "tbilisi"), ("st", "saint"), ("neapel", "napoli"), ("naples", "napoli"), ("florenz", "fiorentina"), ("roter", "crvena"), ("stern", "zvezda"), ("agf", "aarhus"), ("gf", "aarhus"), ("kuopion", "kuopio"), ("kups", "kuopio"), ("palloseura", "kuopio"), ("paphos", "pafos"), ("zska", "cska"), ("kairat", "qairat"), ("universitatea", "u"), ("pilsen", "plzen")]; // roh
/// Names of the sources (OpenLigaDB, Wikipedia, ESPN) whose words do not lead to the world's name of the club. A club
/// missing here costs every other club of its league a match or two (Reddit 23.12.: Ligue 1 without Lyon, Rennes, Brest).
const NAMEN: [(&str, &str); 50] = [("Real Sociedad II", "Sociedad B"), ("Lille OSC", "LOSC Lille"), ("Besiktas Istanbul", "Beşiktaş JK"), ("Ferencváros Budapest", "Ferencváros TC"), ("Hapoel Beer Scheva", "Hapoel Be'er-Sheva"), ("OFI Kreta", "OFI Crete"), ("FC Nordsjaelland", "FC Nordsjælland"), ("Lyon", "Olympique Lyonnais"), ("Rennes", "Stade Rennais FC"), ("Brest", "Stade Brestois"), ("Laval", "Stade Lavallois"), ("Stade Laval", "Stade Lavallois"), ("Rodez Aveyron", "Rodez AF"), ("Union SG", "Union Saint Gilloise"), ("OH Leuven", "Oud-Heverlee Leuven"), ("Racing Genk", "KRC Genk"), ("Royal Charleroi SC", "RSC Charleroi"), ("Sint-Truidense", "Sint-Truiden VV"), ("Waasland-Beveren", "SK Beveren"), ("Amedspor", "Amed SK"), ("Amed SFK", "Amed SK"), ("Erzurum BB", "Erzurumspor FK"), ("Genclerbirligi", "Gençlerbirliği SK"), ("Vitória de Guimarães", "Vitória Sport Clube"), ("Vitória de Guimaraes", "Vitória Sport Clube"), ("C.D. Nacional", "CD Nacional"), ("Celta B", "RC Celta Fortuna"), ("Deportivo", "Deportivo La Coruña"), ("Internazionale", "Inter Milan"), ("Hamburg SV", "Hamburger SV"), ("Hertha Berlin", "Hertha BSC"), ("Red Bull Salzburg", "RB Salzburg"), ("Rapid Wien", "Sportklub Rapid"), ("Rapid Vienna", "Sportklub Rapid"), ("SC Rheindorf Altach", "SCR Altach"), ("SV Josko Ried", "Sportvereinigung Ried"), ("Olympiacos", "Olympiakos Piraeus"), ("Asteras Tripoli", "Asteras Tripolis"), ("Volos NFC", "Volos NPS"), ("Athletico-PR", "Athletico Paranaense"), ("Atlético-MG", "Atlético Mineiro"), ("Belgrano (Córdoba)", "Club Atlético Belgrano"), ("Central Córdoba (Santiago del Estero)", "Central Córdoba SDE"), ("Sarmiento (Junín)", "CA Sarmiento"), ("Talleres (Córdoba)", "Club Atlético Talleres"), ("Unión (Santa Fe)", "Club Atlético Unión"), ("D.C. United", "DC United"), ("LA Galaxy", "Los Angeles Galaxy"), ("LAFC", "Los Angeles FC"), ("Red Bull New York", "New York RB")]; // roh
fn kern(s: &str) -> HashSet<String> { woerter(s).into_iter().filter(|w| !FUELL.contains(&w.as_str())).map(|w| STADT.iter().find(|x| x.0 == w).map_or(w, |x| x.1.to_string())).collect() }

/// The world's club number for a source's club name, always checked against the world that is loaded: the pack's list
/// only as a hint (its numbers come from the built-in world; another world gives them to other clubs), taken when that
/// club plays in the same country, at most one tier away, and its name fits; then the clubs of the same
/// country and tier, then of the neighbouring tiers (same core words, then one inside the other). Unique or None, and
/// never a club of another country (Fabian 21.12.: Bangladeshi clubs in the 2. Bundesliga of the megapack).
pub fn verein_nr(w: &World, q: &Quellen, land: &str, stufe: u8, name: &str) -> Option<u32> { verein_nr_mit(w, q, land, stufe, name, &|_| true) }
/// The same with a further condition on the world's club (the European cups: a club of a European country).
fn verein_nr_mit(w: &World, q: &Quellen, land: &str, stufe: u8, name: &str, auch: &dyn Fn(usize) -> bool) -> Option<u32> {
    let k = kern(name);
    let europa = land == crate::id("Europa");
    if let Some(x) = NAMEN.iter().find(|x| x.0 == name) {
        // (Europe without the condition: Israel plays in UEFA, its nation number lies outside Europe's)
        if let Some(n) = verein_nr_mit(w, q, land, stufe, x.1, if europa { &|_| true } else { auch }) { return Some(n); }
    }
    // in the European cups no second team ("Benfica B", "Juventus Next Gen")
    let zweite = |c: usize| { let n = &w.clubs[c].name; w.zweite.iter().any(|x| x.0 == c) || n.ends_with(crate::id(" B")) || n.contains(crate::id(" II")) || n.contains(crate::id("U2")) || n.contains(crate::id("Next Gen")) };
    let plausibel = |c: usize| { let l = &w.leagues[w.clubs[c].league]; !l.ohne_spiele() && auch(c) && (if europa { !zweite(c) } else { l.land == land && (stufe == 0 || l.stufe.abs_diff(stufe) <= 1) }) };
    if let Some(&n) = q.vereine.get(&format!("{land}|{name}")) { // roh
        if let Some(c) = w.clubs.iter().position(|c| c.id == n) {
            // the name must fit as in the search below (one shared word is not enough: Eintracht Braunschweig is not
            // Eintracht Frankfurt)
            let kk = kern(&w.clubs[c].name);
            // (a European club of the pack's list may carry the German city name: one word in common is enough there)
            if plausibel(c) && (kk == k || k.is_subset(&kk) || (kk.is_subset(&k) && kk.len() >= 2) || (europa && !kk.is_disjoint(&k))) { return Some(n); }
        }
    }
    if k.is_empty() { return None; }
    let kreis = |gleich: bool| -> Vec<usize> { (0..w.clubs.len()).filter(|&c| plausibel(c) && (europa || !gleich || w.leagues[w.clubs[c].league].stufe == stufe)).collect() };
    for kreis in [kreis(true), kreis(false)] {
        let gleich: Vec<usize> = kreis.iter().copied().filter(|&c| kern(&w.clubs[c].name) == k).collect();
        if gleich.len() == 1 { return Some(w.clubs[gleich[0]].id); }
        // a short world name inside a longer source name only with two words ("FC Köln" is not "Viktoria Köln")
        // (in the European cups a one-word world name may stand in a source name with the city: "Benfica Lissabon")
        let teil: Vec<usize> = kreis.iter().copied().filter(|&c| { let kk = kern(&w.clubs[c].name); !kk.is_empty() && (k.is_subset(&kk) || (kk.is_subset(&k) && (kk.len() >= 2 || europa))) }).collect();
        if teil.len() == 1 { return Some(w.clubs[teil[0]].id); }
        if gleich.len() > 1 || teil.len() > 1 { return None; }
    }
    None
}

/// The member of club `k`'s squad a source means by `name`: the same surname (the last word of the source name, found
/// among the words of the squad name, so "Hwang Hee-Chan" fits "Hee-Chan Hwang") and, where the source gives a first
/// name or an initial, a first name with that letter. Exactly one or None.
pub fn spieler_finden(w: &World, k: usize, name: &str) -> Option<usize> {
    let q = woerter(name);
    // "Cherki R.": the initial behind the surname
    let (nach, vor) = match q.as_slice() {
        [] => return None,
        [n] => (n, None),
        [n, i] if i.chars().count() == 1 => (n, i.chars().next()),
        _ => (q.last()?, q[0].chars().next()),
    };
    let passt: Vec<usize> = w.clubs[k].squad.iter().copied().filter(|&p| {
        let n = woerter(&w.players[p].name);
        n.contains(nach) && vor.is_none_or(|v| n.iter().any(|x| x != nach && x.starts_with(v)))
    }).collect();
    match passt.len() {
        1 => Some(passt[0]),
        0 => None,
        // two of the same surname: only the full name decides
        _ => { let voll: Vec<usize> = passt.into_iter().filter(|&p| woerter(&w.players[p].name) == q).collect(); (voll.len() == 1).then(|| voll[0]) }
    }
}

/// "2026-12-20…" as a season day of CalcioM season `saison`.
fn tag_aus(saison: u32, datum: &str) -> Option<u32> {
    let mut t = datum.get(..10)?.split('-').map(|x| x.parse::<u32>().ok());
    let (y, m, d) = (t.next()??, t.next()??, t.next()??);
    crate::mlimport::saisontag(saison, (y as i32, m, d))
}
/// Today as a season day of `saison` (None outside it).
pub fn heute(saison: u32) -> Option<u32> {
    let tage = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() / 86_400;
    // civil date from days since 1970-01-01 (Howard Hinnant's algorithm)
    let z = tage as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400 + if m <= 2 { 1 } else { 0 }) as i32;
    crate::mlimport::saisontag(saison, (y, m, d))
}

// ---------------------------------------------------------------- free sources
/// OpenLigaDB: every match of each league of the pack's list the world has, with scorers. A club the world cannot
/// place leaves the league out (its table would be wrong).
fn openligadb(w: &World, q: &Quellen, saison: u32, st: &mut Saisonstand, melden: &dyn Fn(String)) {
    for lg in &q.openligadb.ligen {
        if !w.leagues.iter().any(|l| l.land == lg.land && l.stufe == lg.stufe) { continue; }
        melden(crate::tf!("live.lade", format!("OpenLigaDB · {}", lg.kuerzel))); // roh
        let url = format!("{}/getmatchdata/{}/{}", q.openligadb.adresse, lg.kuerzel, q.saison); // roh
        let Some(spiele) = oldb_spiele(st, &lg.kuerzel, crate::pakete::holen(&url)) else { st.quellen.push(crate::tf!("live.quelle_fehlt", format!("OpenLigaDB · {}", lg.kuerzel))); continue }; // roh
        let mut aus = LigaStand { land: lg.land.clone(), stufe: lg.stufe, quelle: crate::id("OpenLigaDB").into(), voll: true, ..Default::default() };
        let mut fehlt = HashSet::new();
        let mut alle = HashSet::new();
        for s in &spiele {
            let name = |t: &str| s[t][crate::id("teamName")].as_str().unwrap_or_default().to_string();
            let (hn, an) = (name(crate::id("team1")), name(crate::id("team2")));
            alle.insert(hn.clone());
            alle.insert(an.clone());
            let (h, a) = (verein_nr(w, q, &lg.land, lg.stufe, &hn), verein_nr(w, q, &lg.land, lg.stufe, &an));
            let (Some(h), Some(a)) = (h, a) else { if h.is_none() { fehlt.insert(hn); } if a.is_none() { fehlt.insert(an); } continue };
            let tag = s[crate::id("matchDateTime")].as_str().and_then(|d| tag_aus(saison, d));
            let fertig = s[crate::id("matchIsFinished")].as_bool().unwrap_or(false);
            let ergebnis = s[crate::id("matchResults")].as_array().and_then(|r| r.iter().find(|x| x[crate::id("resultTypeID")] == 2).or(r.last()))
                .map(|r| (r[crate::id("pointsTeam1")].as_u64().unwrap_or(0) as u8, r[crate::id("pointsTeam2")].as_u64().unwrap_or(0) as u8));
            let id1 = s[crate::id("team1")][crate::id("teamId")].as_u64();
            let mut schuetzen = vec![];
            let mut vorher = (0, 0);
            for g in s[crate::id("goals")].as_array().into_iter().flatten() {
                let stand = (g[crate::id("scoreTeam1")].as_u64().unwrap_or(0), g[crate::id("scoreTeam2")].as_u64().unwrap_or(0));
                // the scoring side: given, or the score that went up
                let fuer_heim = match g[crate::id("scoringTeamId")].as_u64() { Some(t) => Some(t) == id1, None => stand.0 > vorher.0 };
                vorher = stand;
                if g[crate::id("isOwnGoal")].as_bool().unwrap_or(false) { continue; }
                let Some(n) = g[crate::id("goalGetterName")].as_str().filter(|n| !n.trim().is_empty()) else { continue };
                let min = g[crate::id("matchMinute")].as_u64().unwrap_or(0).min(120) as u8;
                schuetzen.push((if fuer_heim { h } else { a }, n.trim().to_string(), min));
            }
            aus.spiele.push(Spiel { tag, h, a, tore: if fertig { ergebnis } else { None }, schuetzen, ..Default::default() });
        }
        if !fehlt.is_empty() {
            let mut f: Vec<String> = fehlt.iter().cloned().collect();
            f.sort();
            let ganz = fehlt.len() as f32 > (1.0 - SICHER) * alle.len() as f32;
            st.offen.push(crate::tf!(if ganz { "live.liga_ohne" } else { "live.vereine_ohne" }, format!("OpenLigaDB · {}", lg.kuerzel), f.join(", "))); // roh
            if ganz { continue; }
            // a few clubs missing: their matches stay out, the world keeps its own list of fixtures
            aus.voll = false;
        }
        let n = aus.spiele.iter().filter(|s| s.tore.is_some()).count();
        st.quellen.push(crate::tf!("live.quelle", format!("OpenLigaDB · {}", lg.kuerzel), n)); // roh
        st.ligen.push(aus);
    }
}

/// OpenLigaDB's matches of a league or cup: the live answer, else (no internet) the copy in the pack
/// echte-saison-live, named once in the sources with the pack's date.
fn oldb_spiele(st: &mut Saisonstand, kuerzel: &str, live: Result<Vec<u8>, String>) -> Option<Vec<serde_json::Value>> {
    if let Ok(serde_json::Value::Array(a)) = live.and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string())) { return Some(a); }
    let paket: serde_json::Value = serde_json::from_str(&crate::pakete::echt(crate::id("live/openligadb.json"))?).ok()?;
    let a = paket.get(kuerzel)?.as_array()?.clone();
    if !st.offline {
        st.offline = true;
        let stand = crate::pakete::echt(crate::id("live/ergebnisse.json")).and_then(|t| serde_json::from_str::<PaketDatei>(&t).ok()).and_then(|d| d.stand).unwrap_or_default();
        st.quellen.insert(0, crate::tf!("live.offline", stand));
    }
    Some(a)
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct PaketDatei { saison: i32, stand: Option<String>, quelle: String, ligen: Vec<PaketLiga>, tabellen: Vec<PaketTabelle>, pokale: Vec<PaketPokal> }
/// A league's whole table of the pack (club, played, won, drawn, lost, goals, against, points without deductions): kept
/// up where the single results are not (since 1.3.0; an older pack has none, an older CalcioM does not read it).
#[derive(Deserialize, Default)]
#[serde(default)]
struct PaketTabelle { land: String, stufe: u8, artikel: String, vereine: Vec<(String, i32, i32, i32, i32, i32, i32, i32)>, abzug: Vec<(String, i32)> }
/// A national cup of the pack: its rounds with (home, away, -, -, goals, goals, date, penalties, penalties, scorers).
#[derive(Deserialize, Default)]
#[serde(default)]
struct PaketPokal { land: String, art: String, artikel: String, runden: Vec<PaketRunde> }
#[derive(Deserialize, Default)]
#[serde(default)]
struct PaketRunde { spiele: Vec<(String, String, serde_json::Value, serde_json::Value, Option<u8>, Option<u8>, Option<String>, Option<u8>, Option<u8>, serde_json::Value)> }
/// Clubs by the names of the source (the world that is loaded decides who they are).
#[derive(Deserialize, Default)]
#[serde(default)]
struct PaketLiga { land: String, stufe: u8, artikel: String, spiele: Vec<(String, String, u8, u8, Option<u32>)>, abzug: Vec<(String, i32)>, torjaeger: Vec<(String, String, u16)>, vorlagen: Vec<(String, String, u16)> }

/// The share of a league's clubs that must be placed in the world before it is taken over (else CalcioM plays it).
const SICHER: f32 = 0.8;

fn namen_liste(mut n: Vec<&String>) -> String { n.sort(); n.iter().map(|x| x.as_str()).collect::<Vec<_>>().join(", ") } // roh

/// The matches a source knows: its results and those behind its table.
fn spielzahl(s: &LigaStand) -> usize { s.spiele.iter().filter(|x| x.tore.is_some()).count() + s.tabelle.iter().map(|x| x.1[0] as usize).sum::<usize>() / 2 }
/// Takes the known results out of the whole table, so both together give it again. Where they contradict each other
/// (a wrong result, or one the table does not have yet) the table alone counts for that club.
fn tabelle_ohne_spiele(s: &mut LigaStand) {
    let mut rest: HashMap<u32, [i32; 7]> = s.tabelle.iter().copied().collect();
    for x in &s.spiele {
        let Some((hg, ag)) = x.tore else { continue };
        for (v, f, g) in [(x.h, hg as i32, ag as i32), (x.a, ag as i32, hg as i32)] {
            let Some(z) = rest.get_mut(&v) else { continue };
            for (z, n) in z.iter_mut().zip([1, (f > g) as i32, (f == g) as i32, (f < g) as i32, f, g, if f > g { 3 } else { (f == g) as i32 }]) { *z -= n; }
        }
    }
    let falsch = |v: u32| rest.get(&v).is_some_and(|z| z.iter().any(|&n| n < 0));
    if rest.keys().any(|&v| falsch(v)) { s.spiele.retain(|x| x.tore.is_none() || !falsch(x.h) && !falsch(x.a)); return tabelle_ohne_spiele(s); }
    for x in &mut s.tabelle { x.1 = rest[&x.0]; }
}
/// Which of the open matches lie behind a table that names none (`fehlt`: how many per club): the earliest ones, so
/// that each club keeps exactly its number of matches to the season's end. None when no choice fits.
fn hinter_der_tabelle(fx: &[crate::world::Fixture], mut fehlt: HashMap<usize, i32>) -> Option<HashSet<usize>> {
    let mut weg: HashSet<usize> = HashSet::new();
    let mut reihe: Vec<usize> = (0..fx.len()).filter(|&i| fx[i].hg < 0).collect();
    reihe.sort_by_key(|&i| fx[i].day);
    let n = |m: &HashMap<usize, i32>, k: usize| m.get(&k).copied().unwrap_or(0);
    for &i in &reihe {
        let (h, a) = (fx[i].h, fx[i].a);
        if n(&fehlt, h) > 0 && n(&fehlt, a) > 0 { weg.insert(i); *fehlt.get_mut(&h)? -= 1; *fehlt.get_mut(&a)? -= 1; }
    }
    // a club still short: exchange along a chain (take a match out, put one of the opponent's back in, and so on) up to
    // another club that is short
    while let Some(start) = fehlt.iter().filter(|x| *x.1 > 0).map(|x| *x.0).min() {
        *fehlt.get_mut(&start)? -= 1;
        let mut wege = std::collections::VecDeque::from([(start, vec![])]);
        let mut gesehen: HashSet<(usize, bool)> = HashSet::from([(start, true)]);
        let kette = 'suche: loop {
            let (k, weg_bis): (usize, Vec<usize>) = wege.pop_front()?;
            let raus = weg_bis.len() % 2 == 0;
            for &i in reihe.iter().filter(|&&i| (fx[i].h == k || fx[i].a == k) && weg.contains(&i) != raus && !weg_bis.contains(&i)) {
                let g = if fx[i].h == k { fx[i].a } else { fx[i].h };
                let kette: Vec<usize> = weg_bis.iter().copied().chain([i]).collect();
                if raus && n(&fehlt, g) > 0 { *fehlt.get_mut(&g)? -= 1; break 'suche kette; }
                if gesehen.insert((g, !raus)) { wege.push_back((g, kette)); }
            }
        };
        for i in kette { if !weg.remove(&i) { weg.insert(i); } }
    }
    Some(weg)
}

/// A results-only source with far fewer matches than were due by the season day `tag` (an article not kept up): CalcioM
/// plays the league, else the missing matches would all be moved after the start.
fn zu_wenig(w: &World, s: &LigaStand, tag: u32) -> bool {
    let faellig = w.leagues.iter().find(|x| x.land == s.land && x.stufe == s.stufe && !x.ohne_spiele()).map_or(0, |l| l.fixtures.iter().filter(|f| f.day < tag).count());
    !s.voll && s.tabelle.is_empty() && (s.spiele.iter().filter(|x| x.tore.is_some()).count() as f32) < 0.7 * faellig as f32
}
/// The source of the club's own league, or why there is none (no source, or too few results).
fn eigene_liga<'a>(w: &World, st: &'a Saisonstand, id: u32) -> Result<&'a LigaStand, String> {
    match st.ligen.iter().find(|l| l.spiele.iter().any(|s| s.h == id || s.a == id) || l.tabelle.iter().any(|t| t.0 == id)) {
        Some(l) if zu_wenig(w, l, st.stand + 1) => Err(crate::tf!("live.zu_wenig", format!("{} {}", crate::nationen::anzeige(&l.land), l.stufe), &l.quelle)), // roh
        Some(l) => Ok(l),
        None => Err(crate::inhalt::t("live.vorschau.liga_fehlt").into()),
    }
}

/// The pack echte-saison-live: results of the leagues the live read did not give, scorers and assists of all.
/// Returns the pack's last day.
fn paket(w: &World, q: &Quellen, saison: u32, st: &mut Saisonstand, text: &str) -> Option<u32> {
    let d: PaketDatei = serde_json::from_str(text).ok()?;
    if d.saison - crate::date::START_YEAR != saison as i32 { return None; }
    for l in d.ligen {
        if !w.leagues.iter().any(|x| x.land == l.land && x.stufe == l.stufe && !x.ohne_spiele()) { continue; }
        let namen: HashSet<&String> = l.spiele.iter().flat_map(|s| [&s.0, &s.1]).collect();
        let nr: HashMap<&String, u32> = namen.iter().filter_map(|n| Some((*n, verein_nr(w, q, &l.land, l.stufe, n)?))).collect();
        let quelle = format!("{} · {}", d.quelle, l.artikel); // roh
        let fehlt: Vec<&String> = namen.iter().copied().filter(|n| !nr.contains_key(n)).collect();
        if (nr.len() as f32) < SICHER * namen.len() as f32 {
            st.offen.push(crate::tf!("live.liga_ohne", quelle, namen_liste(fehlt)));
            continue;
        }
        let nr_von = |n: &String| nr.get(n).copied().or_else(|| verein_nr(w, q, &l.land, l.stufe, n));
        for (v, name, n) in &l.torjaeger { if let Some(v) = nr_von(v) { zahl_dazu(st, v, name, |z| z.tore = Some(z.tore.unwrap_or(0).max(*n))); } }
        for (v, name, n) in &l.vorlagen { if let Some(v) = nr_von(v) { zahl_dazu(st, v, name, |z| z.vorlagen = Some(z.vorlagen.unwrap_or(0).max(*n))); } }
        if st.ligen.iter().any(|x| x.land == l.land && x.stufe == l.stufe) { continue; }
        let spiele: Vec<Spiel> = l.spiele.iter().filter_map(|s| Some(Spiel { tag: s.4, h: *nr.get(&s.0)?, a: *nr.get(&s.1)?, tore: Some((s.2, s.3)), ..Default::default() })).collect();
        if !fehlt.is_empty() { st.offen.push(crate::tf!("live.vereine_ohne", &quelle, namen_liste(fehlt))); }
        st.quellen.push(crate::tf!("live.quelle", quelle, spiele.len()));
        st.ligen.push(LigaStand { land: l.land.clone(), stufe: l.stufe, quelle: d.quelle.clone(), spiele, abzug: l.abzug.iter().filter_map(|(n, p)| Some((nr_von(n)?, *p))).collect(), tabelle: vec![], voll: false });
    }
    for t in d.tabellen {
        if !w.leagues.iter().any(|x| x.land == t.land && x.stufe == t.stufe && !x.ohne_spiele()) { continue; }
        let mut neu = LigaStand { land: t.land.clone(), stufe: t.stufe, quelle: d.quelle.clone(), ..Default::default() };
        neu.tabelle = t.vereine.iter().filter_map(|z| Some((verein_nr(w, q, &t.land, t.stufe, &z.0)?, [z.1, z.2, z.3, z.4, z.5, z.6, z.7]))).collect();
        neu.abzug = t.abzug.iter().filter_map(|(n, p)| Some((verein_nr(w, q, &t.land, t.stufe, n)?, *p))).collect();
        // a club missing or found twice: no true table
        if neu.tabelle.iter().map(|x| x.0).collect::<HashSet<_>>().len() != t.vereine.len() { continue; }
        let i = st.ligen.iter().position(|x| x.land == t.land && x.stufe == t.stufe);
        if i.is_some_and(|i| st.ligen[i].voll || spielzahl(&st.ligen[i]) >= spielzahl(&neu)) { continue; }
        st.quellen.push(crate::tf!("live.quelle_tabelle", format!("{} · {}", d.quelle, t.artikel), neu.tabelle.len())); // roh
        match i {
            Some(i) => { neu.spiele = std::mem::take(&mut st.ligen[i].spiele); tabelle_ohne_spiele(&mut neu); st.ligen[i] = neu; }
            None => st.ligen.push(neu),
        }
    }
    // the national cups: the matches of clubs the world has (amateur clubs it lacks are many; anwenden names the rest)
    for p in d.pokale {
        let mut aus = PokalStand { art: 0, nr: (p.art == crate::id("ligapokal")) as u8, land: p.land.clone(), quelle: format!("{} · {}", d.quelle, p.artikel), ..Default::default() }; // roh
        for (ri, r) in p.runden.iter().enumerate() {
            for x in &r.spiele {
                let (hn, an) = (pokal_name(&x.0), pokal_name(&x.1));
                // a second team plays no national cup
                let nr = |n: &str| verein_nr_mit(w, q, &p.land, 0, n, &|c| w.erste_von(c).is_none()).unwrap_or(0);
                let (h, a) = (nr(&hn), nr(&an));
                let tag = x.6.as_deref().and_then(|d| { let t: Vec<u32> = d.split('-').filter_map(|v| v.parse().ok()).collect(); (t.len() == 3).then(|| crate::mlimport::saisontag(saison, (t[0] as i32, t[1], t[2]))).flatten() });
                // scorers: [home side, surname, goals]
                let mut schuetzen = vec![];
                for g in x.9.as_array().into_iter().flatten() {
                    let (Some(heim), Some(n)) = (g[0].as_bool(), g[1].as_str()) else { continue };
                    let v = if heim { h } else { a };
                    if v > 0 { for _ in 0..g[2].as_u64().unwrap_or(1).min(9) { schuetzen.push((v, n.to_string(), 0)); } }
                }
                for (v, n) in [(h, &hn), (a, &an)] { if v == 0 && !aus.fehlt.contains(n) { aus.fehlt.push(n.clone()); } }
                aus.spiele.push(PokalSpiel { tag, h, a, tore: x.4.zip(x.5), elfer: x.7.zip(x.8), hn, an, runde: ri as u8 + 1, schuetzen, ..Default::default() });
            }
        }
        st.quellen.push(crate::tf!("live.quelle_pokal", &aus.quelle, aus.spiele.iter().filter(|x| x.tore.is_some() && (x.h > 0 || x.a > 0)).count(), aus.fehlt.len()));
        if !aus.spiele.is_empty() { st.pokale.push(aus); }
    }
    d.stand.as_deref().and_then(|s| tag_aus(saison, s))
}
fn zahl_dazu(st: &mut Saisonstand, verein: u32, name: &str, f: impl FnOnce(&mut SpielerZahl)) {
    let i = match st.spieler.iter().position(|z| z.verein == verein && z.name == name) {
        Some(i) => i,
        None => { st.spieler.push(SpielerZahl { verein, name: name.to_string(), ..Default::default() }); st.spieler.len() - 1 }
    };
    f(&mut st.spieler[i]);
}

/// Reads the real season for a career in `w` (the own club `eigen`): the free sources, and with `erweitert` the extended
/// one on top. `melden` gets a line per step (shown while reading).
pub fn holen(w: &World, eigen: usize, erweitert: bool, melden: &dyn Fn(String)) -> Result<Saisonstand, String> { holen_mit(w, eigen, erweitert, false, melden) }
/// The same; `wechsel`: the real squads too (the real moves since the world's data).
pub fn holen_mit(w: &World, eigen: usize, erweitert: bool, wechsel: bool, melden: &dyn Fn(String)) -> Result<Saisonstand, String> {
    let q = quellen().ok_or_else(|| crate::inhalt::t("live.kein_paket").to_string())?;
    let saison = (q.saison - crate::date::START_YEAR).max(0) as u32;
    if saison != w.season { return Err(crate::inhalt::t("live.andere_saison").into()); }
    let mut st = Saisonstand { saison, ..Default::default() };
    // injured players: always part of the live start (Fabian 21.12.), read on this computer only; Transfermarkt
    // alongside the other sites (each keeps its own pauses), so the start waits for the slowest, not for the sum
    let tm = std::thread::scope(|s| {
        let tm = s.spawn(|| { let mut tm = Saisonstand { saison, ..Default::default() }; verletzte(w, &q, saison, &mut tm, &|_| {}); tm });
        openligadb(w, &q, saison, &mut st, melden);
        st.paket_tag = crate::pakete::echt(crate::id("live/ergebnisse.json")).and_then(|t| paket(w, &q, saison, &mut st, &t));
        pokale_oldb(w, &q, saison, &mut st, melden);
        if wechsel {
            st.echte_wechsel = true;
            kader_espn(w, &q, eigen, &mut st, melden);
        }
        rest(w, &q, eigen, erweitert, &mut st, melden);
        tm.join().unwrap_or_default()
    });
    st.fehlend.extend(tm.fehlend);
    st.fehlend = ausfaelle_einmal(w, std::mem::take(&mut st.fehlend));
    st.offen.extend(tm.offen);
    st.quellen.extend(tm.quellen);
    // the day after the last finished match, never after tomorrow
    let gespielt = st.ligen.iter().flat_map(|l| l.spiele.iter()).filter(|s| s.tore.is_some()).filter_map(|s| s.tag).max();
    let morgen = heute(saison).map(|d| d + 1).unwrap_or(crate::date::SEASON_DAYS - 1);
    st.stand = gespielt.into_iter().chain(st.paket_tag).max().unwrap_or(0).min(morgen.saturating_sub(1));
    if st.ligen.is_empty() { return Err(crate::inhalt::t("live.nichts").into()); }
    Ok(st)
}
/// The live start's sources after the squads: the new players' values and the extended sources.
fn rest(w: &World, q: &Quellen, eigen: usize, erweitert: bool, st: &mut Saisonstand, melden: &dyn Fn(String)) {
    if st.echte_wechsel {
        melden(crate::inhalt::t("live.lade_werte").into());
        let mut neu = std::mem::take(&mut st.neu);
        konverter_werte(w, &mut neu);
        st.neu = neu;
    }
    if erweitert {
        // one adapter after the other: each only adds, an error leaves the state as it was
        let quellen: [&dyn Erweitert; 2] = [&EspnQuelle, &Sofascore];
        for quelle in quellen {
            let mut probe = st.clone();
            match quelle.ergaenzen(w, q, eigen, &mut probe, melden) {
                Ok(()) => *st = probe,
                Err(e) => st.quellen.push(crate::tf!("live.erweitert_aus", quelle.name(), e)),
            }
        }
    }
}

// ---------------------------------------------------------------- the extended source (local only, off by default)
/// A further source behind one interface, so it can be swapped when it stops. It only adds to what the free sources
/// gave; an error leaves the free state as it was.
pub trait Erweitert {
    fn name(&self) -> &str;
    fn ergaenzen(&self, w: &World, q: &Quellen, eigen: usize, st: &mut Saisonstand, melden: &dyn Fn(String)) -> Result<(), String>;
}
/// Days out where Sofascore gives no return date.
const OHNE_DATUM: u16 = 14;
/// Sofascore: few requests, a pause between them, answers kept six hours in the data folder (never in a pack or the repo).
pub struct Sofascore;
fn cache_ordner() -> std::path::PathBuf { crate::fl27::datenordner().join(crate::id("live-cache")) }
/// A page read politely: from the cache while younger than `stunden`, else after a pause; kept in the data folder.
fn cache_datei(url: &str) -> std::path::PathBuf {
    use sha2::{Digest, Sha256};
    cache_ordner().join(Sha256::digest(url.as_bytes()).iter().map(|b| format!("{b:02x}")).collect::<String>()) // roh
}
/// A cached answer younger than `stunden`, without asking the site.
fn cache_lesen(url: &str, stunden: u64) -> Option<Vec<u8>> {
    let datei = cache_datei(url);
    let frisch = std::fs::metadata(&datei).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a.as_secs() < stunden * 3600);
    if frisch { std::fs::read(&datei).ok() } else { None }
}
fn hoeflich_roh(url: &str, stunden: u64, pause_ms: u64) -> Result<Vec<u8>, String> {
    use std::sync::{Mutex, OnceLock};
    // a site that did not answer is not asked again for ten minutes (without internet the start took two minutes of pauses)
    static STILL: OnceLock<Mutex<HashMap<String, std::time::Instant>>> = OnceLock::new();
    let datei = cache_datei(url);
    if let Some(t) = cache_lesen(url, stunden) { return Ok(t); }
    let seite: String = url.split('/').take(3).collect::<Vec<_>>().join("/"); // roh
    let still = STILL.get_or_init(|| Mutex::new(HashMap::new()));
    if still.lock().ok().and_then(|g| g.get(&seite).copied()).is_some_and(|t| t.elapsed().as_secs() < 600) { return Err(crate::tf!("live.quelle_fehlt", seite)); }
    std::thread::sleep(std::time::Duration::from_millis(pause_ms));
    let b = crate::pakete::holen_still(url).map_err(|nicht_erreicht| {
        if nicht_erreicht { if let Ok(mut g) = still.lock() { g.insert(seite.clone(), std::time::Instant::now()); } }
        crate::tf!("ui.pakete.fehler_laden", url)
    })?;
    let _ = std::fs::create_dir_all(cache_ordner());
    let _ = std::fs::write(&datei, &b);
    Ok(b)
}
fn hoeflich(url: &str) -> Result<serde_json::Value, String> { serde_json::from_slice(&hoeflich_roh(url, 6, 1200)?).map_err(|e| e.to_string()) }

// ---------------------------------------------------------------- injured players (always, read locally)
/// Transfermarkt's page of a league's injured players: player, club, injury and expected return where known. Read
/// on this computer only, once in six hours; a page that does not answer is left out and named.
fn verletzte(w: &World, q: &Quellen, saison: u32, st: &mut Saisonstand, melden: &dyn Fn(String)) {
    let heute = heute(saison).unwrap_or(st.stand);
    for lg in &q.transfermarkt.ligen {
        if !w.leagues.iter().any(|l| l.land == lg.land && l.stufe == lg.stufe && !l.ohne_spiele()) { continue; }
        let name = format!("Transfermarkt · {} {}", lg.land, lg.stufe); // roh
        melden(crate::tf!("live.lade", &name));
        let url = format!("{}/x/verletztespieler/wettbewerb/{}", q.transfermarkt.adresse, lg.kuerzel); // roh
        let Ok(html) = hoeflich_roh(&url, 6, 1500).map(|b| String::from_utf8_lossy(&b).into_owned()) else { st.quellen.push(crate::tf!("live.quelle_fehlt", name)); continue };
        let zeilen = tm_verletzte(&html);
        let mut drin = 0;
        for (spieler, verein, art, zurueck) in &zeilen {
            let Some(v) = verein_nr(w, q, &lg.land, lg.stufe, verein) else { st.offen.push(format!("{spieler} ({verein})")); continue }; // roh
            let bis = zurueck.as_deref().and_then(|d| { let t: Vec<u32> = d.split('/').filter_map(|x| x.parse().ok()).collect(); (t.len() == 3).then(|| crate::mlimport::saisontag(saison, (t[2] as i32, t[1], t[0]))).flatten() });
            let (tage, geschaetzt) = match bis { Some(b) => (b.saturating_sub(heute).max(1) as u16, false), None => (ausfall_schaetzen(art), true) };
            drin += 1;
            st.fehlend.push(Ausfall { verein: v, name: spieler.clone(), tage, grund: art.clone(), sperre: false, geschaetzt });
        }
        st.quellen.push(crate::tf!("live.quelle_verletzt", name, zeilen.len(), drin));
    }
}
/// Each player once among the injured (Fabian 23.12.: Kane twice, from the extended source and from Transfermarkt).
/// The sources give no day of their report, so a return date wins over an estimate, else the later return. A ban stays
/// beside an injury.
fn ausfaelle_einmal(w: &World, liste: Vec<Ausfall>) -> Vec<Ausfall> {
    let mut aus: Vec<(Option<usize>, Ausfall)> = vec![];
    for a in liste {
        let p = w.clubs.iter().position(|c| c.id == a.verein).and_then(|k| spieler_finden(w, k, &a.name));
        match aus.iter_mut().find(|(q, b)| b.verein == a.verein && b.sperre == a.sperre && if p.is_some() { *q == p } else { b.name == a.name }) {
            Some((_, b)) => if (!a.geschaetzt, a.tage) > (!b.geschaetzt, b.tage) { *b = a; },
            None => aus.push((p, a)),
        }
    }
    aus.into_iter().map(|x| x.1).collect()
}
/// Saves from live starts before 23.12.: an own player both sources named stands twice in the history on the day of
/// the start, and the extended source's flat 14 days could have replaced the real return.
pub fn doppelte_ausfaelle_bereinigen(c: &mut Career) {
    if c.live_stand == 0 { return; }
    let tag = (c.live_stand + 1).min(crate::date::SEASON_DAYS - 1);
    let her = c.abs().saturating_sub(tag); // a live start is always in season 0
    for p in c.squad() {
        let pl = &mut c.world.players[p];
        let v = &mut pl.profil.verletzungen;
        // only the sources' own words: an injury CalcioM drew on that day stays
        let live: Vec<usize> = (0..v.len()).filter(|&i| (v[i].0, v[i].1) == (0, tag) && !crate::inhalt::SPRACHEN.iter().any(|&s| v[i].2 == crate::inhalt::t_in(s, "ui.au.verletzung")) && !crate::world::injury_names(v[i].3).contains(&v[i].2.as_str())).collect();
        let &[a, b] = live.as_slice() else { continue };
        let weg = if v[a].3 == OHNE_DATUM || (v[b].3 != OHNE_DATUM && v[a].3 < v[b].3) { a } else { b };
        let bleibt = v[a + b - weg].clone();
        v.remove(weg);
        // still out as one of the two said (no other injury, no treatment since): the kept one's days and name
        let rest = |tage: u16| (tage as u32).saturating_sub(her) as u16;
        if pl.inj > 0 && (pl.inj == rest(OHNE_DATUM) || pl.inj == rest(bleibt.3)) { pl.inj = rest(bleibt.3).max(1); pl.inj_name = bleibt.2; }
    }
}
/// The rows of the injured players' table: (player, club, injury, return as dd/mm/yyyy).
fn tm_verletzte(html: &str) -> Vec<(String, String, String, Option<String>)> {
    let titel = |s: &str| s.split_once(crate::id("title=\"")).and_then(|(_, r)| r.split_once('"')).map(|(t, _)| t.replace(crate::id("&amp;"), "&").replace(crate::id("&#039;"), "'"));
    let zelle = |s: &str, k: &str| s.split_once(k).and_then(|(_, r)| r.split_once('>')).and_then(|(_, r)| r.split_once(crate::id("</td>"))).map(|(t, _)| t.trim().to_string());
    let mut aus = vec![];
    for z in html.split(crate::id("<tr class=\"")).skip(1).filter(|z| z.starts_with(crate::id("odd")) || z.starts_with(crate::id("even"))) {
        let Some(spieler) = z.split_once(crate::id("class=\"hauptlink\"")).and_then(|(_, r)| titel(r)) else { continue };
        let Some(verein) = z.split_once(crate::id("/startseite/verein/")).and_then(|(v, _)| v.rsplit_once(crate::id("<a "))).and_then(|(_, r)| titel(r)) else { continue };
        let art = zelle(z, crate::id("<td class=\"links\"")).unwrap_or_default();
        let zurueck = z.split(crate::id("<td class=\"zentriert\">")).nth(1).and_then(|r| r.split_once(crate::id("</td>"))).map(|(t, _)| t.trim().to_string()).filter(|t| t.matches('/').count() == 2);
        aus.push((spieler, verein, art, zurueck));
    }
    aus
}
/// Real moves agreed for later (Fabian 21.12.), from Transfermarkt's transfer pages of the leagues (read on this
/// computer, once in twelve hours): the arrivals of the winter window still to come and of the coming summer. Loans
/// and returns from loans are left out (the squads have them).
fn kuenftige_wechsel(w: &World, q: &Quellen, saison: u32, stand: u32) -> Vec<Kuenftig> {
    let mut aus = vec![];
    for (winter, url, land, stufe) in kuenftige_seiten(w, q, saison, stand) {
        // only what the background thread put in the cache: this runs in the game's frame
        let Some(html) = cache_lesen(&url, 12).map(|b| String::from_utf8_lossy(&b).into_owned()) else { continue };
        for (verein, zeilen) in tm_zugaenge(&html) {
            let Some(nach) = verein_nr(w, q, &land, stufe, &verein) else { continue };
            for mut k in zeilen { k.nach = nach; k.winter = winter; aus.push(k); }
        }
    }
    aus
}
/// The transfer pages to read: (winter window, address, country, tier) of each league the world plays; the winter
/// window only before 1 January.
fn kuenftige_seiten(w: &World, q: &Quellen, saison: u32, stand: u32) -> Vec<(bool, String, String, u8)> {
    let jahr = crate::date::START_YEAR + saison as i32;
    let winter_noch = heute(saison).unwrap_or(stand) < crate::termine::AB_TAG;
    let mut aus = vec![];
    for lg in q.transfermarkt.ligen.iter().filter(|lg| w.leagues.iter().any(|l| l.land == lg.land && l.stufe == lg.stufe && !l.ohne_spiele())) {
        if winter_noch { aus.push((true, format!("{}/x/transfers/wettbewerb/{}/saison_id/{jahr}/s_w/w", q.transfermarkt.adresse, lg.kuerzel), lg.land.clone(), lg.stufe)); } // roh
        aus.push((false, format!("{}/x/transfers/wettbewerb/{}/saison_id/{}", q.transfermarkt.adresse, lg.kuerzel, jahr + 1), lg.land.clone(), lg.stufe)); // roh
    }
    aus
}
/// The line naming the agreed moves taken over, if any.
fn kuenftig_text(c: &Career, kuenftig: &[(usize, usize, usize, bool)]) -> Option<String> {
    if kuenftig.is_empty() { return None; }
    let zeilen: Vec<String> = kuenftig.iter().take(40).map(|&(p, v, n, winter)| format!("{} ({} → {}, {})", c.world.players[p].name, c.world.clubs[v].name, c.world.clubs[n].name, crate::inhalt::t(if winter { "live.kuenftig.winter" } else { "live.kuenftig.sommer" }))).collect(); // roh
    Some(crate::tf!("live.kuenftig_liste", kuenftig.len(), zeilen.join(", ")))
}
/// In the background list: the agreed moves of Transfermarkt (an entry next to the ESPN leagues).
const KUENFTIG: &str = "transfermarkt"; // roh
/// The arrivals of each club on a Transfermarkt transfer page: (club, players), loans and returns from loans left out.
fn tm_zugaenge(html: &str) -> Vec<(String, Vec<Kuenftig>)> {
    let titel = |s: &str| s.split_once(crate::id("title=\"")).and_then(|(_, r)| r.split_once('"')).map(|(t, _)| t.replace(crate::id("&amp;"), "&").replace(crate::id("&#039;"), "'"));
    let zelle = |z: &str, k: &str| z.split_once(k).and_then(|(_, r)| r.split_once(crate::id("</td>"))).map(|(t, _)| t.to_string()).unwrap_or_default();
    let text = |s: &str| { let mut o = String::new(); let mut tag = false; for ch in s.chars() { match ch { '<' => tag = true, '>' => { tag = false; o.push(' ') } _ if !tag => o.push(ch), _ => {} } } o.split_whitespace().collect::<Vec<_>>().join(" ") };
    let mut aus = vec![];
    for teil in html.split(crate::id("<h2 class=\"content-box-headline")).skip(1) {
        let Some(verein) = teil.split_once(crate::id("id=\"to-")).and_then(|(_, r)| titel(r)) else { continue };
        // the first table is the arrivals
        let Some(tabelle) = teil.split(crate::id("<table")).nth(1) else { continue };
        let mut zeilen = vec![];
        for z in tabelle.split(crate::id("<tr>")).skip(1) {
            let Some(name) = z.split_once(crate::id("<div class=\"di nowrap\">")).and_then(|(_, r)| titel(r)) else { continue };
            let zellen: Vec<&str> = z.split(crate::id("<td")).collect();
            let gebuehr = text(&format!("<{}", zellen.last().copied().unwrap_or_default().split(crate::id("</td>")).next().unwrap_or_default()));
            let g = gebuehr.to_lowercase();
            if g.contains(crate::id("loan")) || g.contains(crate::id("leih")) { continue; }
            let nat: Vec<String> = zelle(z, crate::id("nat-transfer-cell\">")).split(crate::id("title=\"")).skip(1).filter_map(|r| r.split_once('"').map(|(t, _)| t.to_string())).collect();
            let von = z.split_once(crate::id("verein-flagge-transfer-cell")).and_then(|(_, r)| r.split_once(crate::id("<a "))).and_then(|(_, r)| titel(r)).unwrap_or_default();
            zeilen.push(Kuenftig {
                name, nat, von,
                alter: text(&zelle(z, crate::id("alter-transfer-cell\">"))).parse().unwrap_or(0),
                pos: text(&zelle(z, crate::id("kurzpos-transfer-cell zentriert\">"))),
                ablose: geldbetrag(&gebuehr), ..Default::default()
            });
        }
        aus.push((verein, zeilen));
    }
    aus
}
/// "€46.70M" -> 46 700 000, "€850K" -> 850 000; anything else (free, "-", "?") 0.
fn geldbetrag(s: &str) -> f64 {
    let t: String = s.chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == 'm' || *c == 'M' || *c == 'k' || *c == 'K').collect();
    let (zahl, faktor) = if let Some(z) = t.strip_suffix(['m', 'M']) { (z, 1e6) } else if let Some(z) = t.strip_suffix(['k', 'K']) { (z, 1e3) } else { (t.as_str(), 1.0) };
    zahl.parse::<f64>().map_or(0.0, |x| x * faktor)
}
/// The real moves agreed for later as pre-contracts: the player found in the world by name, age (one year either
/// side) and nationality, one only; carried out on 1 January (winter) or at the season's change. Returns the moves
/// taken over (player, from, to, winter).
fn kuenftige_anwenden(c: &mut Career, st: &Saisonstand, ix: &HashMap<u32, usize>, offen: &mut Vec<String>) -> Vec<(usize, usize, usize, bool)> {
    let mut aus = vec![];
    let alle: Vec<usize> = (0..c.world.clubs.len()).filter(|&k| !c.world.clubs[k].squad.is_empty()).collect();
    for k in &st.kuenftig {
        let Some(&nach) = ix.get(&k.nach) else { continue };
        let nat_passt = |w: &World, p: usize| { let e = crate::trainerbank::norm(&crate::nationen::englisch(&crate::nationen::name(w, w.players[p].nat))); k.nat.is_empty() || e.is_empty() || k.nat.iter().any(|n| crate::trainerbank::norm(n) == e) };
        let mut treffer: Vec<usize> = alle.iter().filter_map(|&v| spieler_finden(&c.world, v, &k.name)).filter(|&p| (k.alter == 0 || c.world.players[p].age.abs_diff(k.alter) <= 1) && nat_passt(&c.world, p)).collect();
        treffer.sort();
        treffer.dedup();
        // several: the one at a club of the source's name
        if treffer.len() > 1 { let kv = kern(&k.von); treffer.retain(|&p| kern(&c.world.clubs[c.world.players[p].team.max(0) as usize].name).iter().any(|x| x.len() >= 4 && kv.contains(x))); }
        let [p] = treffer[..] else { offen.push(crate::tf!("live.kuenftig_offen", &k.name, &k.von, c.world.clubs[nach].name.clone())); continue };
        let von = c.world.players[p].team;
        if von < 0 || von as usize == nach || c.vorvertraege.iter().any(|v| v.pid == p) { continue; }
        let lv = c.world.leagues[c.world.clubs[nach].league].level;
        let (wage, years) = (crate::world::fair_wage(&c.world.players[p], lv), crate::world::contract_years(c.world.players[p].age));
        let ab = if k.winter { crate::game::abs_day(c.world.season, crate::termine::AB_TAG) } else { 0 };
        c.vorvertraege.push(crate::termine::Vorvertrag { pid: p, von: von as usize, nach, wage, years, tag: c.abs(), ab, ablose: k.ablose });
        aus.push((p, von as usize, nach, k.winter));
    }
    aus
}
/// The cups OpenLigaDB has (Champions League, Europa League, Conference League, DFB-Pokal): every match with the
/// matchday of the league phase; a European club found in any league of the world, a cup club in its country.
fn pokale_oldb(w: &World, q: &Quellen, saison: u32, st: &mut Saisonstand, melden: &dyn Fn(String)) {
    for pk in &q.openligadb.pokale {
        let name = format!("OpenLigaDB · {}", pk.kuerzel); // roh
        melden(crate::tf!("live.lade", &name));
        let url = format!("{}/getmatchdata/{}/{}", q.openligadb.adresse, pk.kuerzel, q.saison); // roh
        let Some(spiele) = oldb_spiele(st, &pk.kuerzel, hoeflich_roh(&url, 6, 600)) else { st.quellen.push(crate::tf!("live.quelle_fehlt", name)); continue };
        let land = if pk.land.is_empty() { crate::id("Europa").to_string() } else { pk.land.clone() };
        // a European club plays in a European country (the world has Lyon FC of Colombia too)
        let eu: Vec<bool> = (0..w.leagues.len()).map(|l| pk.art == 0 || crate::nationen::europaeisch(w.land_nat(l))).collect();
        let nr = |n: &str| verein_nr_mit(w, q, &land, 0, n, &|c| eu[w.clubs[c].league] && w.erste_von(c).is_none());
        let mut aus = PokalStand { art: pk.art, land: pk.land.clone(), quelle: name, ..Default::default() };
        for x in &spiele {
            let n = |t: &str| x[t][crate::id("teamName")].as_str().unwrap_or_default().to_string();
            let (hn, an) = (n(crate::id("team1")), n(crate::id("team2")));
            for x in [&hn, &an] { if nr(x).is_none() && !aus.fehlt.contains(x) { aus.fehlt.push(x.clone()); } }
            // a national cup keeps the clubs the world lacks (amateur clubs of the cup)
            let (h, a) = match (nr(&hn), nr(&an)) { (Some(h), Some(a)) => (h, a), (h, a) if pk.art == 0 => (h.unwrap_or(0), a.unwrap_or(0)), _ => continue };
            let fertig = x[crate::id("matchIsFinished")].as_bool().unwrap_or(false);
            let tore = x[crate::id("matchResults")].as_array().and_then(|r| r.iter().find(|y| y[crate::id("resultTypeID")] == 2).or(r.last())).map(|r| (r[crate::id("pointsTeam1")].as_u64().unwrap_or(0) as u8, r[crate::id("pointsTeam2")].as_u64().unwrap_or(0) as u8));
            let runde = x[crate::id("group")][crate::id("groupName")].as_str().unwrap_or_default().to_lowercase();
            let spieltag = if pk.art > 0 && runde.contains(crate::id("spieltag")) { x[crate::id("group")][crate::id("groupOrderID")].as_u64().unwrap_or(0).min(8) as u8 } else { 0 };
            let runde = if pk.art == 0 { x[crate::id("group")][crate::id("groupOrderID")].as_u64().unwrap_or(0).min(20) as u8 } else { 0 };
            aus.spiele.push(PokalSpiel { tag: x[crate::id("matchDateTime")].as_str().and_then(|d| tag_aus(saison, d)), h, a, tore: if fertig { tore } else { None }, spieltag, hn, an, runde, ..Default::default() });
        }
        st.quellen.push(crate::tf!("live.quelle_pokal", &aus.quelle, aus.spiele.iter().filter(|x| x.tore.is_some() && (x.h > 0 || x.a > 0)).count(), aus.fehlt.len()));
        if !aus.spiele.is_empty() { st.pokale.push(aus); }
    }
}
/// A player of a real squad the world lacks: what ESPN says of him, and his values from the FCFL Stats Converter
/// (source, 25 attributes of the game, overall and potential of the source) when it has him.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Neu { pub verein: u32, pub name: String, pub alter: Option<u8>, pub land: String, pub pos: String, pub groesse: Option<u8>, pub gewicht: Option<u8>, pub werte: Option<(String, Vec<f32>, f32, f32)>,
    /// His number and birth date (YYYY-MM-DD) there; 0 and "" when it gives none.
    #[serde(default)] pub espn: u32, #[serde(default)] pub geburt: String }

/// The values of the game for the new players (spielerwerte.rs): learned from the world, FMInside (pack) first, then
/// SoFIFA; a player no source has stays without (estimated later and marked).
fn konverter_werte(w: &World, neu: &mut [Neu]) {
    if neu.is_empty() { return; }
    let quellen = crate::spielerwerte::quellen(w);
    let verein = |v: u32| w.clubs.iter().find(|c| c.id == v).map(|c| c.name.clone()).unwrap_or_default();
    for n in neu.iter_mut() {
        let pos = crate::pesdb::pos_index(espn_pos(&n.pos)) as usize;
        n.werte = quellen.iter().find_map(|q| {
            let i = q.finden(&n.name, &verein(n.verein), n.alter, n.groesse.map(u16::from), &n.land, Some(pos))?;
            // ESPN without a birth date: the source's age
            if n.alter.is_none() { n.alter = q.alter(i); }
            let (a, ovr, pot) = q.werte(i, pos)?;
            Some((q.name.to_string(), a, ovr, pot))
        });
    }
}
/// ESPN's position (G, D, M, F) as a position of the game.
fn espn_pos(p: &str) -> &'static str { match p { "G" => crate::id("GK"), "D" => crate::id("CB"), "F" => crate::id("CF"), _ => crate::id("CMF") } } // roh
/// The line of a position of the game in ESPN's letters.
fn linie(pos: &str) -> &'static str { match pos { "GK" => "G", "CB" | "LB" | "RB" => "D", "CF" | "SS" | "LWF" | "RWF" => "F", _ => "M" } } // roh

/// The real squads (ESPN's club rosters) of the leagues the pack names and the own one (Fabian 21.12.: real
/// transfers): a player of the world found at another club has moved; a name the world does not have is listed. A
/// player counts only when his name is unique in the world.
/// Each club's family: the club and its second teams and youth sides (by the world's list of second teams and by the
/// name: "FC Bayern München II" holds every core word of "Bayern München"), as the first club's index.
fn familien(w: &World) -> Vec<usize> {
    let kerne: Vec<HashSet<String>> = w.clubs.iter().map(|c| kern(&c.name)).collect();
    // the first clubs by their core words: a reserve side's words hold all of one of them and more
    let mut nach_wort: HashMap<&String, Vec<usize>> = HashMap::new();
    for (i, k) in kerne.iter().enumerate() { for x in k { nach_wort.entry(x).or_default().push(i); } }
    (0..w.clubs.len()).map(|c| {
        if let Some(e) = w.erste_von(c) { return e; }
        let ok = |e: usize| e != c && !kerne[e].is_empty() && kerne[e].len() < kerne[c].len() && kerne[e].is_subset(&kerne[c]) && w.leagues[w.clubs[e].league].land == w.leagues[w.clubs[c].league].land
            && kerne[c].difference(&kerne[e]).all(|x| RESERVE.iter().any(|r| x == r || (r.starts_with('u') && x.starts_with(r))));
        kerne[c].iter().flat_map(|x| nach_wort.get(x).into_iter().flatten()).copied().filter(|&e| ok(e)).max_by_key(|&e| kerne[e].len()).unwrap_or(c)
    }).collect()
}
/// The words that mark a reserve or youth side.
const RESERVE: [&str; 11] = ["ii", "b", "u1", "u2", "reserve", "jugend", "youth", "academy", "primavera", "castilla", "atletic"]; // roh
/// The same person as a source's player where it gives age, nationality and position: the age within a year, the
/// nationality (when the world knows it) and the line of the pitch (a winger may be a midfielder there: only the
/// keeper and a defender against a forward count as different).
fn derselbe(w: &World, p: usize, alter: Option<i64>, land: Option<&str>, pos: Option<&str>) -> bool {
    alter.is_none_or(|a| (a - w.players[p].age as i64).abs() <= 1)
        && land.is_none_or(|l| { let e = crate::nationen::englisch(&crate::nationen::name(w, w.players[p].nat)); e.is_empty() || crate::trainerbank::norm(&e) == crate::trainerbank::norm(l) })
        && pos.is_none_or(|a| { let l = linie(&w.players[p].pos); (a == "G") == (l == "G") && !matches!((a, l), ("D", "F") | ("F", "D")) })
}
/// The player of the world a real squad means when club `k` lacks him: his surname (each word of the world's name but
/// the first, or the only one; "Santos Daiber", "Maycon") among the source's name words (display, full, first and last
/// name: swapped, double and short names), and the same person by `derselbe`. By tiers: `k`'s family (second team,
/// youth), its country, the world (these two only with the age and the nationality); the first tier with candidates
/// decides and must have exactly one. `nachnamen`: the
/// players by those words.
#[allow(clippy::too_many_arguments)]
fn spieler_welt(w: &World, familien: &[usize], nachnamen: &HashMap<String, Vec<usize>>, k: usize, lg: &OldbLiga, quelle: &[String], alter: Option<i64>, land: Option<&str>, pos: Option<&str>) -> Option<usize> {
    let mut alle: Vec<usize> = quelle.iter().filter_map(|x| nachnamen.get(x)).flatten().copied().filter(|&p| derselbe(w, p, alter, land, pos)).collect();
    alle.sort();
    alle.dedup();
    // a free agent (team -1) belongs to the country of his nationality; no family (Dani Carvajal, free in the Megapack)
    let verein = |p: usize| usize::try_from(w.players[p].team).ok();
    let land_von = |p: usize| verein(p).map_or_else(|| crate::nationen::name(w, w.players[p].nat), |v| w.leagues[w.clubs[v].league].land.clone());
    let stufen: [&dyn Fn(usize) -> bool; 3] = [&|p| verein(p).is_some_and(|v| familien[v] == familien[k]), &|p| crate::trainerbank::norm(&land_von(p)) == crate::trainerbank::norm(&lg.land), &|_| true];
    for (i, stufe) in stufen.into_iter().enumerate() {
        if i > 0 && (alter.is_none() || land.is_none()) { return None; }
        let t: Vec<usize> = alle.iter().copied().filter(|&p| stufe(p)).collect();
        if !t.is_empty() { return (t.len() == 1).then(|| t[0]); }
    }
    None
}
fn kader_espn(w: &World, q: &Quellen, eigen: usize, st: &mut Saisonstand, melden: &dyn Fn(String)) {
    if q.espn.adresse.is_empty() { return; }
    let eigene = (w.leagues[w.clubs[eigen].league].land.clone(), w.leagues[w.clubs[eigen].league].stufe);
    // every player of the world by the words of his name, and by each of his surname's words
    let mut namen: HashMap<String, Vec<usize>> = HashMap::new();
    for (p, pl) in w.players.iter().enumerate() { if pl.team >= 0 { namen.entry(woerter(&pl.name).join(" ")).or_default().push(p); } } // roh
    let familien = familien(w);
    let mut nachnamen: HashMap<String, Vec<usize>> = HashMap::new();
    for (p, pl) in w.players.iter().enumerate().filter(|x| x.1.team >= -1) {
        let n = woerter(&pl.name);
        for x in if n.len() > 1 { &n[1..] } else { &n[..] } { if x.chars().count() >= 3 { nachnamen.entry(x.clone()).or_default().push(p); } }
    }
    for lg in q.espn.ligen.iter().filter(|l| q.espn.kader.contains(&l.kuerzel) || (l.land.clone(), l.stufe) == eigene) {
        if !w.leagues.iter().any(|l| l.land == lg.land && l.stufe == lg.stufe && !l.ohne_spiele()) { continue; }
        let name = format!("ESPN · {} · Kader", lg.kuerzel); // roh
        melden(crate::tf!("live.lade", &name));
        let Ok(t) = hoeflich_roh(&format!("{}/{}/teams", q.espn.adresse, lg.kuerzel), 24, 600).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| e.to_string())) else { st.quellen.push(crate::tf!("live.quelle_fehlt", name)); continue }; // roh
        let teams: Vec<(String, String)> = t[crate::id("sports")][0][crate::id("leagues")][0][crate::id("teams")].as_array().into_iter().flatten()
            .filter_map(|x| Some((x[crate::id("team")][crate::id("id")].as_str()?.to_string(), x[crate::id("team")][crate::id("displayName")].as_str()?.to_string()))).collect();
        let (mut gelesen, mut wechsel) = (0, 0);
        for (tid, tn) in teams {
            let Some(v) = verein_nr(w, q, &lg.land, lg.stufe, &tn) else { st.offen.push(tn); continue };
            let Some(k) = w.clubs.iter().position(|c| c.id == v) else { continue };
            let Ok(r) = hoeflich_roh(&format!("{}/{}/teams/{tid}/roster", q.espn.adresse, lg.kuerzel), 12, 400).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| e.to_string())) else { continue }; // roh
            gelesen += 1;
            for x in r[crate::id("athletes")].as_array().into_iter().flatten() {
                let Some(n) = x[crate::id("displayName")].as_str() else { continue };
                // the real shirt number (Fabian 22.12.: several number 7s at Bayern), given out in anwenden
                let nr = x[crate::id("jersey")].as_str().and_then(|j| j.parse::<u8>().ok()).filter(|&j| j > 0);
                let mut nummer = |pid: Option<u32>| if let Some(nr) = nr { st.nummern.push(Nummer { verein: v, pid, name: n.to_string(), nr }); };
                if let Some(p) = spieler_finden(w, k, n) { nummer(Some(w.players[p].id)); continue; }
                // the age: ESPN's, else from the birth date
                let alter = x[crate::id("age")].as_u64().map(|a| a as i64).or_else(|| x[crate::id("dateOfBirth")].as_str().and_then(|d| d.get(..4)?.parse::<i64>().ok()).map(|j| (crate::date::START_YEAR + w.season as i32) as i64 - j));
                // the world may spell him otherwise ("Gabriel" for Gabriel Magalhães, "Zubimendi"): a word of the
                // name (4 letters or more) and the age within a year in the squad is him
                let wn: Vec<String> = woerter(n).into_iter().filter(|t| t.chars().count() >= 4).collect();
                let aehnlich = |p: usize| alter.is_none_or(|a| (a - w.players[p].age as i64).abs() <= 1) && woerter(&w.players[p].name).iter().any(|t| wn.contains(t));
                if let Some(&p) = w.clubs[k].squad.iter().find(|&&p| aehnlich(p)) { nummer(Some(w.players[p].id)); continue; }
                // elsewhere in the world: the full name, unique, else his surname by tiers (Fabian 22.12.: Santos
                // Daiber of Bayern's second team, "David Daiber" at ESPN, came twice)
                let land = x[crate::id("citizenship")].as_str();
                let pos = x[crate::id("position")][crate::id("abbreviation")].as_str();
                // beyond the club's family only with the age and the nationality, so a namesake does not move; the full
                // name in the club's own second team or youth is him whatever age the world gives (Maycon Cardozo: 16 there, 18)
                let fam = |p: usize| usize::try_from(w.players[p].team).is_ok_and(|v| familien[v] == familien[k]);
                let sicher = |p: usize| fam(p) || (alter.is_some() && land.is_some());
                let voll = match namen.get(&woerter(n).join(" ")).map(|v| v.as_slice()) { Some([p]) if (derselbe(w, *p, alter, land, pos) && sicher(*p)) || (fam(*p) && derselbe(w, *p, None, land, pos)) => Some(*p), _ => None }; // roh
                let quelle_namen: Vec<String> = [Some(n), x[crate::id("fullName")].as_str(), x[crate::id("firstName")].as_str(), x[crate::id("lastName")].as_str()].into_iter().flatten().flat_map(woerter).collect();
                let gefunden = voll.or_else(|| spieler_welt(w, &familien, &nachnamen, k, lg, &quelle_namen, alter, land, pos));
                match gefunden.map(|p| (p, w.players[p].team)) {
                    Some((p, -1)) => { nummer(Some(w.players[p].id)); st.wechsel.push((w.players[p].id, FREI, v, false)); wechsel += 1; }
                    Some((p, von)) if von as usize == k => nummer(Some(w.players[p].id)),
                    Some((p, von)) => {
                        let von = von as usize;
                        nummer(Some(w.players[p].id));
                        // a club's own second team or youth: moved up; a young squad of the same country too
                        let jung = { let sq = &w.clubs[von].squad; !sq.is_empty() && sq.iter().map(|&q| w.players[q].age as u32).sum::<u32>() <= 22 * sq.len() as u32 };
                        let hoch = familien[von] == familien[k] || (jung && w.leagues[w.clubs[von].league].land == lg.land);
                        st.wechsel.push((w.players[p].id, w.clubs[von].id, v, hoch));
                        wechsel += 1;
                    }
                    // several of that name in the world: not to be told apart
                    None if matches!(namen.get(&woerter(n).join(" ")).map(|v| v.len()), Some(2..)) => {} // roh
                    None => { nummer(None); st.neu.push(Neu {
                        verein: v, name: n.to_string(), alter: alter.map(|a| a.clamp(15, 45) as u8), land: x[crate::id("citizenship")].as_str().unwrap_or_default().to_string(),
                        pos: x[crate::id("position")][crate::id("abbreviation")].as_str().unwrap_or_default().to_string(),
                        groesse: x[crate::id("height")].as_f64().filter(|h| *h > 0.0).map(|h| (h * 2.54).round() as u8), gewicht: x[crate::id("weight")].as_f64().filter(|h| *h > 0.0).map(|h| (h * 0.4536).round() as u8), werte: None,
                        espn: x[crate::id("id")].as_str().and_then(|i| i.parse().ok()).unwrap_or(0), geburt: x[crate::id("dateOfBirth")].as_str().and_then(|d| d.get(..10)).unwrap_or_default().to_string(),
                    }) }
                }
            }
        }
        st.quellen.push(crate::tf!("live.quelle_kader", name, gelesen, wechsel));
    }
}
/// SoFIFA's club names as clubs of the world, by the players: a name is a club when most of its players found in
/// the world (three at least, two thirds) are at that club there. No guessing from the words of the names (Belgrano
/// is not Córdoba CF, a national team is no club).
fn sofifa_vereine(c: &Career, rows: &[crate::sofifa::Zeile], nach_id: &HashMap<u32, usize>) -> HashMap<String, usize> {
    let mut z: HashMap<&str, HashMap<usize, u32>> = HashMap::new();
    for pl in c.world.players.iter().filter(|p| p.team >= 0 && p.profil.sofifa > 0) {
        let Some(&i) = nach_id.get(&pl.profil.sofifa) else { continue };
        *z.entry(rows[i].verein.as_str()).or_default().entry(pl.team as usize).or_default() += 1;
    }
    z.into_iter().filter_map(|(n, m)| {
        let alle: u32 = m.values().sum();
        let (&k, &v) = m.iter().max_by_key(|x| *x.1)?;
        (v >= 3 && v * 3 >= alle * 2).then(|| (n.to_string(), k))
    }).collect()
}

/// A new player of a real squad at club `k`: values from the converter, or estimated from the club's level and marked.
/// Club `k`'s first-team shirt numbers, each once (Fabian 22.12.): who wears a number for real keeps it, the others keep
/// theirs where it is still free, else get the first free one of the usual numbers for their part (taktik.rs).
fn nummern_vergeben(c: &mut Career, k: usize, st: &Saisonstand, px: &HashMap<u32, usize>) {
    let erste: Vec<usize> = c.world.clubs[k].squad.iter().copied().filter(|&p| c.world.players[p].youth == 0).collect();
    let mut belegt: Vec<u8> = vec![];
    let mut echt: Vec<usize> = vec![];
    for x in st.nummern.iter().filter(|x| x.verein == c.world.clubs[k].id) {
        let p = match x.pid { Some(id) => px.get(&id).copied(), None => spieler_finden(&c.world, k, &x.name) };
        let Some(p) = p.filter(|p| erste.contains(p) && !echt.contains(p)) else { continue };
        if belegt.contains(&x.nr) { continue; }
        c.world.players[p].no = x.nr;
        belegt.push(x.nr);
        echt.push(p);
    }
    for p in erste.into_iter().filter(|p| !echt.contains(p)) {
        let pl = &c.world.players[p];
        let n = std::iter::once(pl.no).chain(crate::taktik::uebliche_nummern(&pl.pos).iter().copied()).chain(1..=99).find(|n| *n > 0 && !belegt.contains(n)).unwrap_or(99);
        c.world.players[p].no = n;
        belegt.push(n);
    }
}
/// Transfermarkt's quick search for a player's name (read after the start for new players without an age).
fn tm_suche_url(q: &Quellen, name: &str) -> String {
    let enc: String = name.bytes().map(|b| if b.is_ascii_alphanumeric() || b == b'-' { (b as char).to_string() } else if b == b' ' { "+".into() } else { format!("%{b:02X}") }).collect(); // roh
    format!("{}/schnellsuche/ergebnis/schnellsuche?query={enc}", q.transfermarkt.adresse) // roh
}
/// The player rows of Transfermarkt's quick search: (name, club, age, nationalities).
fn tm_suche(html: &str) -> Vec<(String, String, Option<u8>, Vec<String>)> {
    let titel = |s: &str| s.split_once(crate::id("title=\"")).and_then(|(_, r)| r.split_once('"')).map(|(t, _)| t.replace(crate::id("&amp;"), "&").replace(crate::id("&#039;"), "'").trim().to_string());
    let mut aus = vec![];
    for z in html.split(crate::id("<tr class=\"")).skip(1).filter(|z| z.starts_with(crate::id("odd")) || z.starts_with(crate::id("even"))) {
        let Some((_, r)) = z.split_once(crate::id("class=\"hauptlink\"")) else { continue };
        let Some(name) = titel(r) else { continue };
        if !r.contains(crate::id("/profil/spieler/")) { continue; }
        // the club: the link under the name
        let verein = r.split_once(crate::id("</tr>")).and_then(|(_, x)| titel(x)).unwrap_or_default();
        let zellen: Vec<&str> = z.split(crate::id("<td class=\"zentriert\">")).skip(1).collect();
        let alter = zellen.iter().filter_map(|c| c.split_once(crate::id("</td>")).map(|x| x.0.trim())).find_map(|t| t.parse::<u8>().ok());
        let nat: Vec<String> = zellen.iter().find(|c| c.contains(crate::id("flaggenrahmen"))).map(|c| c.split_once(crate::id("</td>")).map_or(*c, |x| x.0).split(crate::id("<img")).skip(1).filter_map(titel).collect()).unwrap_or_default();
        aus.push((name, verein, alter, nat));
    }
    aus
}
/// The search row of player `p` of club `k`: the same name word for word, one only, or of these the one at a club of
/// the same core words (Bayern's U19 for Bayern).
fn tm_treffer<'a>(w: &World, p: usize, k: usize, zeilen: &'a [(String, String, Option<u8>, Vec<String>)]) -> Option<&'a (String, String, Option<u8>, Vec<String>)> {
    let n = woerter(&w.players[p].name);
    let mut t: Vec<&(String, String, Option<u8>, Vec<String>)> = zeilen.iter().filter(|z| woerter(&z.0) == n && z.2.is_some()).collect();
    if t.len() > 1 { let kk = kern(&w.clubs[k].name); t.retain(|z| kern(&z.1).iter().any(|x| x.len() >= 4 && kk.contains(x))); }
    (t.len() == 1).then(|| t[0])
}
/// The "from" club of a move in `Saisonstand::wechsel` for a free agent.
const FREI: u32 = u32::MAX;
/// In the background list: Transfermarkt's search for the new players without an age.
const ALTER: &str = "transfermarkt-alter"; // roh
/// `laender`: nationen::nummern of the world, made once for all of them.
fn spieler_anlegen(c: &mut Career, k: usize, n: &Neu, laender: &HashMap<String, u16>) {
    let pos = espn_pos(&n.pos);
    let (attrs, pp, ovr, pot, geschaetzt) = match &n.werte {
        Some((_, a, _, pot)) => {
            let (_, pp) = c.world.template_attrs(pos, 70.0);
            let o = crate::pesdb::ovr(a, crate::pesdb::pos_index(pos));
            (a.clone(), pp, o, if *pot > 0.0 { (o + (pot - n.werte.as_ref().map_or(0.0, |x| x.2)).max(0.0)).min(99.0) } else { o }, false)
        }
        None => {
            // the squad's middle: a young one a little below it
            let mut s: Vec<f32> = c.world.clubs[k].squad.iter().map(|&p| c.world.players[p].ovr).collect();
            s.sort_by(|a, b| b.total_cmp(a));
            let mitte = s.get(s.len() / 2).copied().unwrap_or(c.world.clubs[k].level);
            // no source knows him: mostly a youngster from the academy
            let ovr = (mitte - if n.alter.unwrap_or(18) < 21 { 12.0 } else { 6.0 }).clamp(40.0, 85.0);
            let (a, pp) = c.world.template_attrs(pos, ovr);
            (a, pp, ovr, ovr + if n.alter.unwrap_or(18) < 23 { 8.0 } else { 2.0 }, true)
        }
    };
    // no birth date anywhere: ESPN lists academy players so (Fabian 22.12.: Podar-Stiube, 16, came as 24)
    // (a world without attributes, as the built-in one: the player plays in CalcioM only)
    let nat = laender.get(&crate::trainerbank::norm(&n.land)).copied().unwrap_or(0);
    let season = c.world.season;
    let idx = c.world.players.len();
    let mut p = c.world.players[0].clone();
    p.id = c.world.new_id(); p.attrs = attrs; p.pp = pp; p.db = false; p.skills = 0; p.style = 0; p.name = n.name.clone(); p.pos = pos.into(); p.age = n.alter.unwrap_or(18); p.ovr = ovr; p.pot = pot.max(ovr); p.talent = 1.0;
    p.nat = nat;
    p.profil = crate::world::Profil { koerper: crate::world::koerper_erzeugen(p.id, pos), live_geschaetzt: geschaetzt, espn: n.espn, geburt: n.geburt.clone(), live_alter_offen: n.alter.is_none(), ..Default::default() };
    if let Some(h) = n.groesse { p.profil.koerper[0] = h; }
    if let Some(g) = n.gewicht { p.profil.koerper[1] = g; }
    p.team = k as i32; p.youth = 0; p.contract_end = season + 2; p.know = 0.5; p.inj = 0; p.susp = 0; p.last.clear(); p.listed = false; p.program = 0; p.leihe = None;
    p.wage = crate::world::fair_wage(&p, c.world.leagues[c.world.clubs[k].league].level);
    c.world.players.push(p);
    c.world.clubs[k].squad.push(idx);
}

/// SoFIFA's clubs and loans (the converter's export of 24.11., read at every career start): a player at another club
/// there moves; a loaned one goes to the borrowing club with his own club and the loan's end. Only clubs whose name fits
/// exactly one club of the world; a move ESPN found since keeps its club, SoFIFA then only marks the loan.
fn sofifa_wechsel(c: &mut Career, rows: &[crate::sofifa::Zeile], bewegt: &std::collections::HashSet<usize>, offen: &mut Vec<String>) {
    let nach_id: HashMap<u32, usize> = rows.iter().enumerate().map(|(i, r)| (r.id, i)).collect();
    let verein = sofifa_vereine(c, rows, &nach_id);
    let verein = |n: &str| verein.get(n).copied();
    let (mut wechsel, mut leihen, mut liste) = (0, 0, vec![]);
    let abs = c.abs();
    for p in 0..c.world.players.len() {
        let pl = &c.world.players[p];
        if pl.team < 0 || pl.youth > 0 || pl.profil.sofifa == 0 || c.world.clubs[pl.team as usize].fremd { continue; }
        let Some(&i) = nach_id.get(&pl.profil.sofifa) else { continue };
        let r = &rows[i];
        let jetzt = pl.team as usize;
        let Some(dort) = verein(&r.verein) else { continue };
        let stamm = crate::sofifa::stammverein(r).and_then(verein);
        // the ESPN move put him at a club already: it stands
        let ziel = if bewegt.contains(&p) { jetzt } else { dort };
        if ziel != jetzt {
            if liste.len() < 40 { liste.push(format!("{} ({} → {})", c.world.players[p].name, c.world.clubs[jetzt].name, c.world.clubs[ziel].name)); } // roh
            c.world.umziehen(p, jetzt, ziel);
            c.world.players[p].joined = abs;
            wechsel += 1;
        }
        if let (Some(von), Some((y, m, d))) = (stamm, r.leihe_bis) {
            if von != ziel && c.world.players[p].leihe.is_none() {
                let ende_juni = m == 6 && d == 30;
                c.world.players[p].leihe = Some(crate::transfer::Leihe { von, bis: crate::sofifa::letzte_saison(y, m), anteil: crate::transfer::LEIH_ANTEIL, option: 0.0, spielzeit: false, grund: String::new(), start: c.world.players[p].ovr, bis_tag: if ende_juni { 0 } else { crate::sofifa::abs_tag(y, m, d) }, pflicht: false, gebuehr: 0.0, beginn: abs });
                leihen += 1;
            }
        }
    }
    offen.push(crate::tf!("live.sofifa_wechsel", wechsel, leihen) + &if liste.is_empty() { String::new() } else { format!(": {}", liste.join(", ")) }); // roh
}

/// Days out from the kind of injury when the source has no return date (marked as estimated).
fn ausfall_schaetzen(art: &str) -> u16 {
    let a = art.to_lowercase();
    const TABELLE: [(&str, u16); 16] = [("cruciate", 240), ("acl", 240), ("achilles", 180), ("fracture", 60), ("broken", 60), ("meniscus", 60), ("surgery", 75), ("knee", 30), ("ankle", 21), ("ligament", 35), ("hamstring", 21), ("thigh", 18), ("calf", 18), ("muscle", 18), ("groin", 14), ("knock", 5)]; // roh
    TABELLE.iter().find(|(k, _)| a.contains(k)).map_or(if a.contains(crate::id("ill")) || a.contains(crate::id("virus")) { 5 } else { 14 }, |x| x.1)
}
/// ESPN's public JSON (unofficial, no key; Fabian 21.12.): per league and month every match with scorers, minutes,
/// penalties, own goals and cards; for the leagues the pack lists under `kader` (and the own one) the club rosters with
/// the season's goals, assists and games. Injuries it does not give for football (checked 21.12.: empty everywhere).
struct EspnQuelle;
/// "45'+2'" -> 45, "90'+4'" -> 90.
fn minute(s: &str) -> u8 { s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u16>().unwrap_or(0).min(120) as u8 }
impl Erweitert for EspnQuelle {
    fn name(&self) -> &str { crate::id("ESPN") }
    fn ergaenzen(&self, w: &World, q: &Quellen, eigen: usize, st: &mut Saisonstand, melden: &dyn Fn(String)) -> Result<(), String> {
        if q.espn.adresse.is_empty() { return Err(crate::inhalt::t("live.kein_paket").into()); }
        // the months from July to the one of today; months gone are kept a month in the cache
        let monate = monate_bis(st.saison, heute(st.saison).unwrap_or(st.stand));
        let eigene_liga = (w.leagues[w.clubs[eigen].league].land.clone(), w.leagues[w.clubs[eigen].league].stufe);
        let mut gelesen = 0;
        for lg in &q.espn.ligen {
            if !w.leagues.iter().any(|l| l.land == lg.land && l.stufe == lg.stufe && !l.ohne_spiele()) { continue; }
            let quelle = format!("ESPN · {}", lg.kuerzel); // roh
            melden(crate::tf!("live.lade", &quelle));
            let (aus, namen, teams, alle) = espn_liga(w, q, lg, &monate, st.saison);
            // a season with a month missing would give a wrong table
            if !alle { st.quellen.push(crate::tf!("live.quelle_fehlt", quelle)); continue; }
            let fehlt: Vec<&String> = namen.iter().filter(|x| x.1.is_none()).map(|x| x.0).collect();
            if aus.spiele.is_empty() { continue; }
            if (fehlt.len() as f32) > (1.0 - SICHER) * namen.len() as f32 {
                st.offen.push(crate::tf!("live.liga_ohne", quelle, namen_liste(fehlt)));
                continue;
            }
            if !fehlt.is_empty() { st.offen.push(crate::tf!("live.vereine_ohne", &quelle, namen_liste(fehlt))); }
            gelesen += 1;
            let n = aus.spiele.iter().filter(|s| s.tore.is_some()).count();
            st.quellen.push(crate::tf!("live.quelle", &quelle, n));
            // the club rosters: season goals, assists and games of every player
            if q.espn.kader.contains(&lg.kuerzel) || (lg.land.clone(), lg.stufe) == eigene_liga {
                for (tid, &v) in &teams {
                    let url = format!("{}/{}/teams/{tid}/roster", q.espn.adresse, lg.kuerzel); // roh
                    let Ok(r) = hoeflich_roh(&url, 12, 400).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| e.to_string())) else { continue };
                    for x in r[crate::id("athletes")].as_array().into_iter().flatten() {
                        let Some(n) = x[crate::id("displayName")].as_str() else { continue };
                        let mut wert: HashMap<String, f64> = HashMap::new();
                        for k in x[crate::id("statistics")][crate::id("splits")][crate::id("categories")].as_array().into_iter().flatten() {
                            for s in k[crate::id("stats")].as_array().into_iter().flatten() { if let (Some(a), Some(b)) = (s[crate::id("name")].as_str(), s[crate::id("value")].as_f64()) { wert.insert(a.to_string(), b); } }
                        }
                        let z = |k: &str| wert.get(k).map(|x| *x as u16);
                        if z(crate::id("appearances")).unwrap_or(0) == 0 { continue; }
                        zahl_dazu(st, v, n, |s| { s.tore = z(crate::id("totalGoals")); s.vorlagen = z(crate::id("goalAssists")); s.spiele = z(crate::id("appearances")); });
                    }
                }
            }
            // the match reports: after the start in the background, the own league's first (they took 2½ minutes)
            if q.espn.berichte.contains(&lg.kuerzel) {
                if (lg.land.clone(), lg.stufe) == eigene_liga { st.nachladen.insert(0, lg.kuerzel.clone()); } else { st.nachladen.push(lg.kuerzel.clone()); }
            }
            // ESPN has scorers and cards: it takes the place of a source of the same league with no more results
            match st.ligen.iter().position(|x| x.land == aus.land && x.stufe == aus.stufe) {
                Some(i) if spielzahl(&st.ligen[i]) > n => {}
                Some(i) => st.ligen[i] = aus,
                None => st.ligen.push(aus),
            }
        }
        // the cups: the scorers and cards of the matches the free source has (by the pairing and the score)
        for pk in &q.espn.pokale {
            let Some(pi) = st.pokale.iter().position(|p| p.land == pk.land && p.art == pk.art && p.nr == pk.nr) else { continue };
            melden(crate::tf!("live.lade", format!("ESPN · {}", pk.kuerzel))); // roh
            let mut n = 0;
            for &(y, m, stunden) in &monate {
                let url = format!("{}/{}/scoreboard?dates={y}{m:02}&limit=500", q.espn.adresse, pk.kuerzel); // roh
                let Ok(v) = hoeflich_roh(&url, stunden, 600).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| e.to_string())) else { continue };
                for e in v[crate::id("events")].as_array().into_iter().flatten() {
                    let k = &e[crate::id("competitions")][0];
                    if e[crate::id("status")][crate::id("type")][crate::id("completed")].as_bool() != Some(true) { continue; }
                    let seite = |wo: &str| k[crate::id("competitors")].as_array().and_then(|c| c.iter().find(|x| x[crate::id("homeAway")] == wo).cloned()).unwrap_or_default();
                    let (hs, as_) = (seite(crate::id("home")), seite(crate::id("away")));
                    let name = |x: &serde_json::Value| x[crate::id("team")][crate::id("displayName")].as_str().unwrap_or_default().to_string();
                    let (Some(h), Some(a)) = (verein_nr(w, q, &pk.land, 0, &name(&hs)), verein_nr(w, q, &pk.land, 0, &name(&as_))) else { continue };
                    let tor = |x: &serde_json::Value| x[crate::id("score")].as_str().and_then(|t| t.parse::<u8>().ok());
                    let Some(x) = st.pokale[pi].spiele.iter_mut().find(|x| x.h == h && x.a == a && x.tore.is_some() && x.tore == tor(&hs).zip(tor(&as_))) else { continue };
                    let hid = hs[crate::id("team")][crate::id("id")].as_str().unwrap_or_default();
                    (x.schuetzen, x.karten) = espn_ereignisse(k, hid, h, a);
                    n += 1;
                }
            }
            if n > 0 { st.quellen.push(crate::tf!("live.quelle", format!("ESPN · {}", pk.kuerzel), n)); gelesen += 1; } // roh
        }
        if gelesen == 0 { return Err(crate::inhalt::t("live.nichts").into()); }
        Ok(())
    }
}
/// The months of a season from July to the one of `bis` (season day): (year, month, hours its cached answer counts). A
/// month gone counts for a month, but only when it was read after its end: read on the 22nd it lacks the last days.
fn monate_bis(saison: u32, bis: u32) -> Vec<(i32, u32, u64)> {
    let jahr = crate::date::START_YEAR + saison as i32;
    let tag1 = |y: i32, m: u32| crate::mlimport::saisontag(saison, (y, m, 1)).unwrap_or(0);
    let mut monate = vec![];
    for i in 0..12u32 {
        let (y, m) = (if i < 6 { jahr } else { jahr + 1 }, (6 + i) % 12 + 1);
        if i > 0 && tag1(y, m) > bis { break; }
        let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
        monate.push((y, m, (bis.saturating_sub(tag1(ny, nm)) as u64 * 24).clamp(3, 24 * 30)));
    }
    monate
}
/// One ESPN league's season from its monthly scoreboards: the matches of clubs of the world (scorers, cards, ESPN's
/// match number), the names it read (with their club or none), ESPN's team numbers of the world's clubs, and whether
/// every month came.
#[allow(clippy::type_complexity)]
fn espn_liga(w: &World, q: &Quellen, lg: &OldbLiga, monate: &[(i32, u32, u64)], saison: u32) -> (LigaStand, HashMap<String, Option<u32>>, HashMap<String, u32>, bool) {
    let mut aus = LigaStand { land: lg.land.clone(), stufe: lg.stufe, quelle: crate::id("ESPN").into(), ..Default::default() };
    let mut namen: HashMap<String, Option<u32>> = HashMap::new();
    let mut teams: HashMap<String, u32> = HashMap::new();
    let mut alle = true;
    for &(y, m, stunden) in monate {
        let url = format!("{}/{}/scoreboard?dates={y}{m:02}&limit=500", q.espn.adresse, lg.kuerzel); // roh
        let Ok(v) = hoeflich_roh(&url, stunden, 600).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| e.to_string())) else { alle = false; continue };
        for e in v[crate::id("events")].as_array().into_iter().flatten() {
            let k = &e[crate::id("competitions")][0];
            let seite = |wo: &str| k[crate::id("competitors")].as_array().and_then(|c| c.iter().find(|x| x[crate::id("homeAway")] == wo).cloned()).unwrap_or_default();
            let (hs, as_) = (seite(crate::id("home")), seite(crate::id("away")));
            let name = |x: &serde_json::Value| x[crate::id("team")][crate::id("displayName")].as_str().unwrap_or_default().to_string();
            let (hn, an) = (name(&hs), name(&as_));
            let mut nr = |n: &String| *namen.entry(n.clone()).or_insert_with(|| verein_nr(w, q, &lg.land, lg.stufe, n));
            let (Some(h), Some(a)) = (nr(&hn), nr(&an)) else { continue };
            let hid = hs[crate::id("team")][crate::id("id")].as_str().unwrap_or_default().to_string();
            teams.insert(hid.clone(), h);
            if let Some(i) = as_[crate::id("team")][crate::id("id")].as_str() { teams.insert(i.to_string(), a); }
            let fertig = e[crate::id("status")][crate::id("type")][crate::id("completed")].as_bool().unwrap_or(false);
            let tor = |x: &serde_json::Value| x[crate::id("score")].as_str().and_then(|t| t.parse::<u8>().ok());
            let tore = if fertig { tor(&hs).zip(tor(&as_)) } else { None };
            let (schuetzen, karten) = espn_ereignisse(k, &hid, h, a);
            let espn = e[crate::id("id")].as_str().unwrap_or_default().to_string();
            aus.spiele.push(Spiel { tag: e[crate::id("date")].as_str().and_then(|d| tag_aus(saison, d)), h, a, tore, schuetzen, karten, espn, ..Default::default() });
        }
    }
    (aus, namen, teams, alle)
}
/// ESPN's match report of each played match (a played match does not change: kept a year): who started, who came on
/// and went off when, each player's figures, who set up each goal. A report that does not come is left out.
fn espn_berichte(q: &Quellen, kuerzel: &str, spiele: &mut [Spiel], melden: &dyn Fn(String)) {
    let n = spiele.iter().filter(|x| x.tore.is_some() && !x.espn.is_empty()).count();
    let mut i = 0;
    for sp in spiele.iter_mut().filter(|x| x.tore.is_some() && !x.espn.is_empty()) {
        i += 1;
        if i % 10 == 1 { melden(crate::tf!("live.lade_berichte", kuerzel, i, n)); }
        let url = format!("{}/{kuerzel}/summary?event={}", q.espn.adresse, sp.espn); // roh
        let Ok(v) = hoeflich_roh(&url, 24 * 365, 700).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| e.to_string())) else { continue };
        (sp.einsatz, sp.vorlagen) = espn_bericht_lesen(&v, sp.h, sp.a);
    }
}
/// The line-ups and figures of one ESPN match report, by the club numbers of the home and away side.
#[allow(clippy::type_complexity)]
fn espn_bericht_lesen(v: &serde_json::Value, h: u32, a: u32) -> (Vec<Einsatz>, Vec<(u32, String, u8)>) {
    let mut einsatz = vec![];
    let mut team: HashMap<String, u32> = HashMap::new();
    for r in v[crate::id("rosters")].as_array().into_iter().flatten().take(2) {
        let heim = r[crate::id("homeAway")] == crate::id("home");
        let verein = if heim { h } else { a };
        if let Some(t) = r[crate::id("team")][crate::id("id")].as_str() { team.insert(t.to_string(), verein); }
        for x in r[crate::id("roster")].as_array().into_iter().flatten() {
            let start = x[crate::id("starter")].as_bool() == Some(true);
            let rein = x[crate::id("subbedIn")].as_bool() == Some(true);
            if !start && !rein { continue; }
            let Some(name) = x[crate::id("athlete")][crate::id("displayName")].as_str() else { continue };
            let z: HashMap<&str, u8> = x[crate::id("stats")].as_array().into_iter().flatten().filter_map(|s| Some((s[crate::id("name")].as_str()?, s[crate::id("value")].as_f64()?.clamp(0.0, 99.0) as u8))).collect();
            let wert = |k: &str| z.get(k).copied().unwrap_or(0);
            // the minutes of the player's substitution and red card (the report's plays of the player)
            let mut wechsel = vec![];
            let mut platzverweis = None;
            for p in x[crate::id("plays")].as_array().into_iter().flatten() {
                let m = minute(p[crate::id("clock")][crate::id("displayValue")].as_str().unwrap_or_default());
                if p[crate::id("substitution")].as_bool() == Some(true) { wechsel.push(m); }
                if p[crate::id("redCard")].as_bool() == Some(true) { platzverweis = Some(m); }
            }
            let von = if start { 0 } else { wechsel.first().copied().unwrap_or(90) };
            let raus = x[crate::id("subbedOut")].as_bool() == Some(true);
            let bis = platzverweis.or(if raus { wechsel.last().copied().filter(|&m| m >= von) } else { None }).unwrap_or(90).max(von);
            let pos = x[crate::id("position")][crate::id("abbreviation")].as_str().unwrap_or_default();
            let torwart = pos == crate::id("G") || pos == crate::id("GK");
            let abwehr = pos.starts_with(crate::id("CD")) || pos.ends_with('B');
            einsatz.push(Einsatz {
                verein, name: name.to_string(), von, bis, torwart, abwehr,
                tore: wert(crate::id("totalGoals")), vorlagen: wert(crate::id("goalAssists")), schuesse: wert(crate::id("totalShots")), aufs_tor: wert(crate::id("shotsOnTarget")),
                paraden: wert(crate::id("saves")), fouls: wert(crate::id("foulsCommitted")), gegentore: wert(crate::id("goalsConceded")), eigentore: wert(crate::id("ownGoals")),
                gelb: wert(crate::id("yellowCards")), rot: wert(crate::id("redCards")),
            });
        }
    }
    // who set up each goal: the goal's second participant
    let mut vorlagen = vec![];
    for k in v[crate::id("keyEvents")].as_array().into_iter().flatten() {
        if k[crate::id("scoringPlay")].as_bool() != Some(true) || k[crate::id("shootout")].as_bool() == Some(true) { continue; }
        let (Some(von), Some(n)) = (k[crate::id("team")][crate::id("id")].as_str().and_then(|t| team.get(t)), k[crate::id("participants")][1][crate::id("athlete")][crate::id("displayName")].as_str()) else { continue };
        vorlagen.push((*von, n.to_string(), minute(k[crate::id("clock")][crate::id("displayValue")].as_str().unwrap_or_default())));
    }
    (einsatz, vorlagen)
}
/// A grade worked out from a real match's figures (no free source has real grades; always shown as worked out):
/// 6.0, a goal +1.0, an assist +0.6, a shot on target +0.15, a save +0.25, a win +0.3 and a defeat −0.3; a goal
/// against −0.35 for the keeper and −0.15 for a defender, a clean sheet +0.5 for the keeper and +0.3 for a
/// defender (an hour played); a yellow card −0.3, a red one −1.0, an own goal −0.8, a foul −0.05. Under half an hour
/// counts half. Between 3.0 and 10.0.
pub fn note_berechnet(e: &Einsatz, eigene: u8, gegen: u8) -> f32 {
    let mut n = 6.0 + e.tore as f32 + 0.6 * e.vorlagen as f32 + 0.15 * e.aufs_tor as f32 + 0.25 * e.paraden as f32;
    n += if eigene > gegen { 0.3 } else if eigene < gegen { -0.3 } else { 0.0 };
    let stunde = e.bis.saturating_sub(e.von) >= 60;
    if e.torwart { n += if gegen == 0 && stunde { 0.5 } else { -0.35 * gegen as f32 }; }
    else if e.abwehr && stunde { n += if gegen == 0 { 0.3 } else { -0.15 * gegen as f32 }; }
    n -= 0.3 * e.gelb as f32 + 1.0 * e.rot as f32 + 0.8 * e.eigentore as f32 + 0.05 * e.fouls as f32;
    if e.bis.saturating_sub(e.von) < 30 { n = 6.0 + (n - 6.0) / 2.0; }
    (n.clamp(3.0, 10.0) * 10.0).round() / 10.0
}
/// The real match reports' line-ups in the career: the worked-out grades and the assists in the reports; for each
/// player his games and assists (the higher of what he has and what the reports count), his grades (added: nothing
/// else had them) and his form from the last of them. `tag`: the start day (minutes of the three weeks before count).
pub fn einsaetze_anwenden(c: &mut Career, ligen: &[LigaStand], ix: &HashMap<u32, usize>, tag: u32) {
    #[derive(Default)]
    struct Summe { liga: u16, spiele: u16, vorlagen: u16, noten: Vec<(u32, f32)>, minuten: u16, beteiligt: Vec<(u32, bool)> }
    let season = c.world.season;
    let mut je: HashMap<usize, Summe> = HashMap::new();
    for l in ligen {
        for x in l.spiele.iter().filter(|x| !x.einsatz.is_empty()) {
            let (Some(&h), Some(&a), Some((hg, ag))) = (ix.get(&x.h), ix.get(&x.a), x.tore) else { continue };
            let day = x.tag.unwrap_or(0);
            let mut noten = vec![];
            for e in &x.einsatz {
                let heim = e.verein == x.h;
                let Some(p) = spieler_finden(&c.world, if heim { h } else { a }, &e.name) else { continue };
                let n = if heim { note_berechnet(e, hg, ag) } else { note_berechnet(e, ag, hg) };
                noten.push((p, n));
                let s = je.entry(p).or_insert_with(|| Summe { liga: c.world.clubs[if heim { h } else { a }].league as u16, ..Default::default() });
                s.spiele += 1;
                s.vorlagen += e.vorlagen as u16;
                s.noten.push((day, n));
                if day + 21 >= tag { s.minuten += e.bis.saturating_sub(e.von) as u16; }
                s.beteiligt.push((day, e.tore + e.vorlagen > 0 || n >= 7.5));
            }
            let vorlagen: Vec<(u8, u8, Option<usize>)> = x.vorlagen.iter().map(|(v, n, m)| { let heim = *v == x.h; (!heim as u8, *m, spieler_finden(&c.world, if heim { h } else { a }, n)) }).collect();
            let Some(b) = c.world.berichte.iter_mut().rev().find(|b| b.echt && b.season == season && b.h == h && b.a == a) else { continue };
            b.noten = noten;
            for (side, min, p) in vorlagen {
                if let Some(e) = b.ev.iter_mut().filter(|e| e.kind == 0 && e.side == side && e.pid2.is_none()).min_by_key(|e| e.min.abs_diff(min)) { e.pid2 = p; }
            }
        }
    }
    for (p, mut s) in je {
        s.noten.sort_by_key(|x| x.0);
        s.beteiligt.sort_by_key(|x| x.0);
        let ns: Vec<f32> = s.noten.iter().map(|x| x.1).collect();
        let summe: f32 = ns.iter().sum();
        let pl = &mut c.world.players[p];
        pl.apps = pl.apps.max(s.spiele);
        pl.assists = pl.assists.max(s.vorlagen);
        pl.rsum += summe;
        pl.rn += ns.len() as u16;
        pl.form = form_pfeil(&ns, summe / ns.len() as f32);
        pl.last = ns.iter().rev().take(5).rev().copied().collect();
        pl.ps.einsatz = vec![(s.minuten as f32 / 270.0).min(1.0); 3];
        pl.profil.live_noten = true;
        let v = &mut pl.profil.ligen;
        let i = match v.iter().position(|x| x.l == s.liga) { Some(i) => i, None => { v.push(crate::world::LigaStat { l: s.liga, ..Default::default() }); v.len() - 1 } };
        v[i].apps = v[i].apps.max(s.spiele);
        v[i].assists = v[i].assists.max(s.vorlagen);
        v[i].rsum += summe;
        v[i].rn += ns.len() as u16;
    }
}

/// The match reports of the other big leagues after a live start (Fabian 21.12.: the career plays at once): a thread
/// reads them into the cache, the career takes each league in when it is there. The leagues still to come are kept
/// in the save, an app closed before goes on with the next start.
pub fn nachladen_tick(c: &mut Career) {
    use std::sync::{Mutex, OnceLock};
    // (leagues a thread reads or has read, leagues in the cache)
    static Z: OnceLock<Mutex<(Vec<String>, Vec<String>)>> = OnceLock::new();
    if c.live_nachladen.is_empty() { return; }
    let z = Z.get_or_init(|| Mutex::new((vec![], vec![])));
    let Ok(mut g) = z.lock() else { return };
    let neu: Vec<String> = c.live_nachladen.iter().filter(|k| !g.0.contains(k)).cloned().collect();
    if !neu.is_empty() {
        g.0.extend(neu.iter().cloned());
        let (saison, stand) = (c.world.season, c.live_stand);
        // Transfermarkt's pages on a thread of their own: another site, its own pauses
        // (entry, pages, hours kept)
        let tm: Vec<(String, Vec<String>, u64)> = quellen().map(|q| neu.iter().filter_map(|k| match k.as_str() {
            KUENFTIG => Some((k.clone(), kuenftige_seiten(&c.world, &q, saison, stand).into_iter().map(|x| x.1).collect(), 12)),
            ALTER => Some((k.clone(), c.world.players.iter().filter(|p| p.profil.live_alter_offen && p.team >= 0).map(|p| tm_suche_url(&q, &p.name)).collect(), 24 * 30)),
            _ => None,
        }).collect()).unwrap_or_default();
        if !tm.is_empty() {
            std::thread::spawn(move || {
                for (k, seiten, stunden) in tm {
                    for url in seiten { let _ = hoeflich_roh(&url, stunden, 1500); }
                    if let Ok(mut g) = Z.get_or_init(|| Mutex::new((vec![], vec![]))).lock() { g.1.push(k); }
                }
            });
        }
        let neu: Vec<String> = neu.into_iter().filter(|k| k != KUENFTIG && k != ALTER).collect();
        std::thread::spawn(move || {
            let Some(q) = quellen() else { return };
            for k in neu {
                for (y, m, stunden) in monate_bis(saison, stand) {
                    let url = format!("{}/{k}/scoreboard?dates={y}{m:02}&limit=500", q.espn.adresse); // roh
                    let Ok(v) = hoeflich_roh(&url, stunden, 600).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| e.to_string())) else { continue };
                    for e in v[crate::id("events")].as_array().into_iter().flatten() {
                        if e[crate::id("status")][crate::id("type")][crate::id("completed")].as_bool() != Some(true) { continue; }
                        let Some(id) = e[crate::id("id")].as_str() else { continue };
                        let _ = hoeflich_roh(&format!("{}/{k}/summary?event={id}", q.espn.adresse), 24 * 365, 700); // roh
                    }
                }
                if let Ok(mut g) = Z.get_or_init(|| Mutex::new((vec![], vec![]))).lock() { g.1.push(k); }
            }
        });
    }
    let da: Vec<String> = c.live_nachladen.iter().filter(|k| g.1.contains(k)).cloned().collect();
    drop(g);
    let Some(q) = quellen() else { return };
    for k in da {
        c.live_nachladen.retain(|x| *x != k);
        if k == ALTER {
            // from the cache: age and nationality of each new player the search names for certain
            let laender = crate::nationen::nummern(&c.world);
            for p in 0..c.world.players.len() {
                if !c.world.players[p].profil.live_alter_offen || c.world.players[p].team < 0 { continue; }
                c.world.players[p].profil.live_alter_offen = false;
                let Some(html) = cache_lesen(&tm_suche_url(&q, &c.world.players[p].name), 24 * 30) else { continue };
                let zeilen = tm_suche(&String::from_utf8_lossy(&html));
                let Some((_, _, Some(alter), nat)) = tm_treffer(&c.world, p, c.world.players[p].team as usize, &zeilen).cloned() else { continue };
                c.world.players[p].age = alter;
                if let Some(n) = nat.first().and_then(|l| laender.get(&crate::trainerbank::norm(l)).copied()) { c.world.players[p].nat = n; }
            }
        } else if k == KUENFTIG {
            // from the cache now: the moves as pre-contracts, and a message naming them
            let st = Saisonstand { kuenftig: kuenftige_wechsel(&c.world, &q, c.world.season, c.live_stand), ..Default::default() };
            let ix: HashMap<u32, usize> = c.world.clubs.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
            let mut offen = vec![];
            let l = kuenftige_anwenden(c, &st, &ix, &mut offen);
            let text = kuenftig_text(c, &l).into_iter().chain(offen).collect::<Vec<_>>().join(crate::id("\n\n"));
            if !text.is_empty() { c.msg(5, crate::inhalt::t("live.absender"), crate::inhalt::t("live.kuenftig.kopf"), &text, crate::game::Action::None); }
        } else if let Some(lg) = q.espn.ligen.iter().find(|l| l.kuerzel == k) {
            // from the cache: the season up to the start day, nothing played since
            let (mut aus, _, _, _) = espn_liga(&c.world, &q, lg, &monate_bis(c.world.season, c.live_stand), c.world.season);
            aus.spiele.retain(|x| x.tag.is_some_and(|t| t <= c.live_stand));
            espn_berichte(&q, &k, &mut aus.spiele, &|_| {});
            let ix: HashMap<u32, usize> = c.world.clubs.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
            einsaetze_anwenden(c, &[aus], &ix, c.live_stand + 1);
        }
        if c.live_nachladen.is_empty() { c.msg(5, crate::inhalt::t("live.absender"), crate::inhalt::t("live.nachladen.titel"), crate::inhalt::t("live.nachladen.fertig"), crate::game::Action::None); }
    }
}

/// An ESPN match's scorers (no own goals) and cards from its details, by the club numbers of the home and away side.
#[allow(clippy::type_complexity)]
fn espn_ereignisse(k: &serde_json::Value, hid: &str, h: u32, a: u32) -> (Vec<(u32, String, u8)>, Vec<(u32, String, u8, bool)>) {
    let (mut schuetzen, mut karten) = (vec![], vec![]);
    for d in k[crate::id("details")].as_array().into_iter().flatten() {
        // a penalty shoot-out's kicks are no goals
        if d[crate::id("shootout")].as_bool() == Some(true) { continue; }
        let Some(wer) = d[crate::id("athletesInvolved")][0][crate::id("displayName")].as_str() else { continue };
        let fuer = if d[crate::id("team")][crate::id("id")].as_str() == Some(hid) { h } else { a };
        let min = minute(d[crate::id("clock")][crate::id("displayValue")].as_str().unwrap_or_default());
        let art = d[crate::id("type")][crate::id("text")].as_str().unwrap_or_default();
        if d[crate::id("scoringPlay")].as_bool() == Some(true) && d[crate::id("ownGoal")].as_bool() != Some(true) { schuetzen.push((fuer, wer.to_string(), min)); }
        else if art.contains(crate::id("Yellow")) || art.contains(crate::id("Red")) { karten.push((fuer, wer.to_string(), min, art.contains(crate::id("Red")))); }
    }
    (schuetzen, karten)
}
impl Erweitert for Sofascore {
    fn name(&self) -> &str { crate::id("Sofascore") }
    fn ergaenzen(&self, w: &World, q: &Quellen, eigen: usize, st: &mut Saisonstand, melden: &dyn Fn(String)) -> Result<(), String> {
        let basis = &q.sofascore.adresse;
        let own_l = &w.leagues[w.clubs[eigen].league];
        // the own league always; other leagues only when no other source has enough of them (a table is enough there)
        let tag = heute(st.saison).unwrap_or(st.stand);
        let fehlt = |st: &Saisonstand, l: &SofaLiga| st.ligen.iter().find(|x| x.land == l.land && x.stufe == l.stufe).is_none_or(|x| zu_wenig(w, x, tag));
        let ligen: Vec<&SofaLiga> = q.sofascore.ligen.iter().filter(|l| (l.land == own_l.land && l.stufe == own_l.stufe)
            || (w.leagues.iter().any(|x| x.land == l.land && x.stufe == l.stufe && !x.ohne_spiele()) && fehlt(st, l))).collect();
        for lg in ligen {
            melden(crate::tf!("live.lade", format!("{} · {} {}", self.name(), crate::nationen::anzeige(&lg.land), lg.stufe))); // roh
            let saisons = hoeflich(&format!("{basis}/unique-tournament/{}/seasons", lg.id))?; // roh
            let sid = saisons[crate::id("seasons")][0][crate::id("id")].as_u64().ok_or(crate::id("seasons"))?;
            let tab = hoeflich(&format!("{basis}/unique-tournament/{}/season/{sid}/standings/total", lg.id))?; // roh
            let mut tabelle = vec![];
            let mut team_nr: HashMap<u64, u32> = HashMap::new();
            for r in tab[crate::id("standings")][0][crate::id("rows")].as_array().into_iter().flatten() {
                let name = r[crate::id("team")][crate::id("name")].as_str().unwrap_or_default();
                let Some(nr) = verein_nr(w, q, &lg.land, lg.stufe, name) else { st.offen.push(format!("{} ({})", name, self.name())); continue }; // roh
                if let Some(t) = r[crate::id("team")][crate::id("id")].as_u64() { team_nr.insert(t, nr); }
                let z = |k: &str| r[k].as_i64().unwrap_or(0) as i32;
                tabelle.push((nr, [z(crate::id("matches")), z(crate::id("wins")), z(crate::id("draws")), z(crate::id("losses")), z(crate::id("scoresFor")), z(crate::id("scoresAgainst")), z(crate::id("points"))]));
            }
            let eigene = lg.land == own_l.land && lg.stufe == own_l.stufe;
            if fehlt(st, lg) && !tabelle.is_empty() {
                st.ligen.retain(|x| x.land != lg.land || x.stufe != lg.stufe);
                st.quellen.push(crate::tf!("live.quelle_tabelle", format!("{} · {} {}", self.name(), crate::nationen::anzeige(&lg.land), lg.stufe), tabelle.len())); // roh
                st.ligen.push(LigaStand { land: lg.land.clone(), stufe: lg.stufe, quelle: self.name().into(), tabelle, ..Default::default() });
            }
            if !eigene { continue; }
            // the league's top players: goals, assists, matches, mean grade
            let top = hoeflich(&format!("{basis}/unique-tournament/{}/season/{sid}/top-players/overall", lg.id))?; // roh
            for (art, feld) in [(0, crate::id("goals")), (1, crate::id("assists")), (2, crate::id("rating"))] {
                for e in top[crate::id("topPlayers")][feld].as_array().into_iter().flatten() {
                    let (Some(n), Some(&v)) = (e[crate::id("player")][crate::id("name")].as_str(), e[crate::id("team")][crate::id("id")].as_u64().and_then(|t| team_nr.get(&t))) else { continue };
                    let s = &e[crate::id("statistics")];
                    let spiele = s[crate::id("appearances")].as_u64().map(|x| x as u16);
                    zahl_dazu(st, v, n, |z| {
                        match art { 0 => z.tore = s[crate::id("goals")].as_u64().map(|x| x as u16), 1 => z.vorlagen = s[crate::id("assists")].as_u64().map(|x| x as u16), _ => z.note = s[crate::id("rating")].as_f64().map(|x| x as f32) }
                        if spiele.is_some() { z.spiele = spiele; }
                    });
                }
            }
            // the own club: grades and minutes of its last five matches, who is out before the next one
            let Some(tid) = team_nr.iter().find(|(_, &nr)| nr == w.clubs[eigen].id).map(|(t, _)| *t) else { continue };
            melden(crate::tf!("live.lade", format!("{} · {}", self.name(), w.clubs[eigen].name))); // roh
            let letzte = hoeflich(&format!("{basis}/team/{tid}/events/last/0"))?; // roh
            let mut ev: Vec<&serde_json::Value> = letzte[crate::id("events")].as_array().into_iter().flatten().filter(|e| e[crate::id("status")][crate::id("type")] == crate::id("finished")).collect();
            ev.sort_by_key(|e| e[crate::id("startTimestamp")].as_i64().unwrap_or(0));
            let mut noten: HashMap<String, Vec<f32>> = HashMap::new();
            let mut minuten: HashMap<String, u16> = HashMap::new();
            let mut beteiligt: HashMap<String, Vec<bool>> = HashMap::new();
            let bis = ev.last().and_then(|e| e[crate::id("startTimestamp")].as_i64()).unwrap_or(0);
            for e in ev.iter().rev().take(5).rev() {
                let Some(eid) = e[crate::id("id")].as_u64() else { continue };
                let heim = e[crate::id("homeTeam")][crate::id("id")].as_u64() == Some(tid);
                let lu = hoeflich(&format!("{basis}/event/{eid}/lineups"))?; // roh
                let seite = &lu[if heim { crate::id("home") } else { crate::id("away") }];
                let neu = e[crate::id("startTimestamp")].as_i64().unwrap_or(0) + 21 * 86_400 > bis;
                for p in seite[crate::id("players")].as_array().into_iter().flatten() {
                    let Some(n) = p[crate::id("player")][crate::id("name")].as_str() else { continue };
                    let s = &p[crate::id("statistics")];
                    let r = s[crate::id("rating")].as_f64();
                    if let Some(r) = r { noten.entry(n.into()).or_default().push(r as f32); }
                    if neu { *minuten.entry(n.into()).or_default() += s[crate::id("minutesPlayed")].as_u64().unwrap_or(0) as u16; }
                    let tor = s[crate::id("goals")].as_u64().unwrap_or(0) + s[crate::id("goalAssist")].as_u64().unwrap_or(0) > 0;
                    beteiligt.entry(n.into()).or_default().push(tor || r.is_some_and(|r| r >= 7.5));
                }
            }
            // who is out before the next match (the own side of its line-ups), else the last one
            let naechst = hoeflich(&format!("{basis}/team/{tid}/events/next/0")).ok().and_then(|v| v[crate::id("events")].get(0).cloned()); // roh
            if let Some(e) = naechst.or_else(|| ev.last().map(|e| (*e).clone())) {
                let heim = e[crate::id("homeTeam")][crate::id("id")].as_u64() == Some(tid);
                if let Some(lu) = e[crate::id("id")].as_u64().and_then(|eid| hoeflich(&format!("{basis}/event/{eid}/lineups")).ok()) { // roh
                    for m in lu[if heim { crate::id("home") } else { crate::id("away") }][crate::id("missingPlayers")].as_array().into_iter().flatten() {
                        let Some(n) = m[crate::id("player")][crate::id("name")].as_str() else { continue };
                        let sperre = m[crate::id("type")] == crate::id("suspended") || m[crate::id("reason")] == 3;
                        let grund = m[crate::id("description")].as_str().unwrap_or(if sperre { crate::inhalt::t("live.gesperrt") } else { crate::inhalt::t("live.verletzt") }).to_string();
                        // the return day where given, else about two weeks (an estimate)
                        let ende = m[crate::id("expectedEndDateTimestamp")].as_i64().map(|t| ((t - bis) / 86_400).clamp(1, 300) as u16);
                        st.fehlend.push(Ausfall { verein: w.clubs[eigen].id, name: n.into(), tage: ende.unwrap_or(OHNE_DATUM), grund, sperre, geschaetzt: ende.is_none() });
                    }
                }
            }
            for (n, ns) in noten {
                let lauf = beteiligt.get(&n).map(|b| b.iter().rev().take_while(|&&x| x).count() as u8).unwrap_or(0);
                let schnitt = st.spieler.iter().find(|z| z.name == n).and_then(|z| z.note).unwrap_or(ns.iter().sum::<f32>() / ns.len() as f32);
                st.form.push(FormInfo { verein: w.clubs[eigen].id, minuten: minuten.get(&n).copied().unwrap_or(0), name: n, noten: ns, schnitt, lauf });
            }
            st.quellen.push(crate::tf!("live.quelle_form", self.name(), w.clubs[eigen].name.clone()));
        }
        Ok(())
    }
}

/// The preview before the start: the day, each source, the own league (place, last five, next opponent, top scorers)
/// and what CalcioM plays itself.
pub fn vorschau(w: &World, st: &Saisonstand, eigen: usize) -> String {
    let id = w.clubs[eigen].id;
    let name = |nr: u32| if nr == FREI { crate::inhalt::t("ui.vgl.vereinslos").to_string() } else { w.clubs.iter().find(|c| c.id == nr).map(|c| c.name.clone()).unwrap_or_default() };
    let mut z = vec![crate::tf!("live.vorschau.stand", crate::date::long(st.saison, st.stand + 1))];
    z.extend(st.quellen.iter().cloned());
    let l = match eigene_liga(w, st, id) { Ok(l) => l, Err(e) => { z.push(e); return z.join(crate::id("\n")); } };
    // the table: given, or from the results (points, goal difference, goals), deductions included
    let mut tab: HashMap<u32, (i32, i32, i32, i32)> = l.tabelle.iter().map(|(k, x)| (*k, (x[6], x[4] - x[5], x[4], x[0]))).collect();
    for s in &l.spiele {
        let Some((hg, ag)) = s.tore else { continue };
        let (hg, ag) = (hg as i32, ag as i32);
        for (k, f, g) in [(s.h, hg, ag), (s.a, ag, hg)] {
            let e = tab.entry(k).or_default();
            e.0 += if f > g { 3 } else if f == g { 1 } else { 0 };
            e.1 += f - g; e.2 += f; e.3 += 1;
        }
    }
    for (k, p) in &l.abzug { tab.entry(*k).or_default().0 += p; }
    let mut reihe: Vec<(u32, (i32, i32, i32, i32))> = tab.into_iter().collect();
    reihe.sort_by(|a, b| (b.1.0, b.1.1, b.1.2).cmp(&(a.1.0, a.1.1, a.1.2)));
    if let Some(i) = reihe.iter().position(|x| x.0 == id) { z.push(crate::tf!("live.vorschau.platz", i + 1, reihe.len(), reihe[i].1.0, reihe[i].1.3)); }
    let mut eigene: Vec<&Spiel> = l.spiele.iter().filter(|s| s.h == id || s.a == id).collect();
    eigene.sort_by_key(|s| s.tag.unwrap_or(0));
    let form: Vec<&str> = eigene.iter().filter_map(|s| { let (hg, ag) = s.tore?; let (f, g) = if s.h == id { (hg, ag) } else { (ag, hg) }; Some(crate::inhalt::t(if f > g { "live.s" } else if f == g { "live.u" } else { "live.n" })) }).collect(); // roh
    if !form.is_empty() { z.push(crate::tf!("live.vorschau.form", form[form.len().saturating_sub(5)..].join(" "))); }
    if let Some(n) = eigene.iter().find(|s| s.tore.is_none() && s.tag.is_some_and(|d| d > st.stand)) {
        z.push(crate::tf!("live.vorschau.naechster", name(if n.h == id { n.a } else { n.h }), crate::date::long(st.saison, n.tag.unwrap_or(0))));
    }
    // scorers: counted from the matches, or the source's totals
    let clubs: HashSet<u32> = reihe.iter().map(|x| x.0).collect();
    let mut tore: HashMap<(u32, String), u16> = HashMap::new();
    for s in &l.spiele { for (v, n, _) in &s.schuetzen { *tore.entry((*v, n.clone())).or_default() += 1; } }
    for x in st.spieler.iter().filter(|x| clubs.contains(&x.verein)) { if let Some(t) = x.tore { let e = tore.entry((x.verein, x.name.clone())).or_default(); *e = (*e).max(t); } }
    let beste = |nur: Option<u32>| tore.iter().filter(|(k, _)| nur.is_none_or(|v| k.0 == v)).max_by_key(|(k, t)| (**t, std::cmp::Reverse(k.1.clone()))).map(|(k, t)| format!("{} ({}, {t})", k.1, name(k.0))); // roh
    if let Some(b) = beste(None) { z.push(crate::tf!("live.vorschau.torjaeger", b)); }
    if let Some(b) = beste(Some(id)) { z.push(crate::tf!("live.vorschau.eigener", b)); }
    // the real moves: the own club's first, then all
    if !st.wechsel.is_empty() {
        let spieler = |nr: u32| w.players.iter().find(|p| p.id == nr).map(|p| p.name.clone()).unwrap_or_default();
        for hoch in [false, true] {
            let mut l: Vec<&(u32, u32, u32, bool)> = st.wechsel.iter().filter(|x| x.3 == hoch).collect();
            if l.is_empty() { continue; }
            l.sort_by_key(|x| (x.1 != id && x.2 != id, x.2));
            z.push(crate::tf!(if hoch { "live.vorschau.hochgezogen" } else { "live.vorschau.wechsel" }, l.len(), l.iter().take(40).map(|x| format!("{} ({} → {})", spieler(x.0), name(x.1), name(x.2))).collect::<Vec<_>>().join(", "))); // roh
        }
        if !st.kuenftig.is_empty() {
            let mut l: Vec<&Kuenftig> = st.kuenftig.iter().collect();
            l.sort_by_key(|x| x.nach != id);
            z.push(crate::tf!("live.vorschau.kuenftig", l.len(), l.iter().take(40).map(|x| format!("{} ({} → {}, {})", x.name, x.von, name(x.nach), crate::inhalt::t(if x.winter { "live.kuenftig.winter" } else { "live.kuenftig.sommer" }))).collect::<Vec<_>>().join(", "))); // roh
        }
        if !st.neu.is_empty() {
            let quelle = |n: &Neu| n.werte.as_ref().map_or(crate::inhalt::t("live.geschaetzt").to_string(), |x| x.0.clone());
            z.push(crate::tf!("live.vorschau.neu", st.neu.len(), st.neu.iter().filter(|x| x.verein == id).map(|x| format!("{} ({})", x.name, quelle(x))).collect::<Vec<_>>().join(", "), st.neu.iter().filter(|x| x.werte.is_some()).count())); // roh
        }
    }
    z.push(crate::inhalt::t("live.vorschau.rest").into());
    z.join(crate::id("\n"))
}

/// The own club's situation on the day, for the overview page of the live start.
#[derive(Default, Debug)]
pub struct Lage {
    /// The table: (club, points, goal difference, goals, played), the own place (0-based).
    pub tabelle: Vec<(u32, i32, i32, i32, i32)>,
    pub platz: usize,
    /// The last five: (opponent, own goals, their goals, at home); the next: (opponent, day, at home).
    pub letzte: Vec<(u32, u8, u8, bool)>,
    pub naechster: Option<(u32, u32, bool)>,
    /// Own players: (name, goals, assists), the best first; injured or banned; form best and worst (name, arrow).
    pub torjaeger: Vec<(String, u16, u16)>,
    pub fehlend: Vec<Ausfall>,
    pub form_top: Vec<(String, f32)>,
    pub form_flop: Vec<(String, f32)>,
}
pub fn lage(w: &World, st: &Saisonstand, eigen: usize) -> Result<Lage, String> {
    let id = w.clubs[eigen].id;
    let l = eigene_liga(w, st, id)?;
    let mut tab: HashMap<u32, (i32, i32, i32, i32)> = l.tabelle.iter().map(|(k, x)| (*k, (x[6], x[4] - x[5], x[4], x[0]))).collect();
    for s in &l.spiele {
        let Some((hg, ag)) = s.tore else { continue };
        let (hg, ag) = (hg as i32, ag as i32);
        for (k, f, g) in [(s.h, hg, ag), (s.a, ag, hg)] {
            let e = tab.entry(k).or_default();
            e.0 += if f > g { 3 } else if f == g { 1 } else { 0 };
            e.1 += f - g; e.2 += f; e.3 += 1;
        }
    }
    for (k, p) in &l.abzug { tab.entry(*k).or_default().0 += p; }
    let mut tabelle: Vec<(u32, i32, i32, i32, i32)> = tab.into_iter().map(|(k, x)| (k, x.0, x.1, x.2, x.3)).collect();
    tabelle.sort_by(|a, b| (b.1, b.2, b.3).cmp(&(a.1, a.2, a.3)).then(a.0.cmp(&b.0)));
    let platz = tabelle.iter().position(|x| x.0 == id).ok_or_else(|| crate::inhalt::t("live.vorschau.liga_fehlt").to_string())?;
    let mut eigene: Vec<&Spiel> = l.spiele.iter().filter(|s| s.h == id || s.a == id).collect();
    eigene.sort_by_key(|s| s.tag.unwrap_or(0));
    let mut letzte: Vec<(u32, u8, u8, bool)> = eigene.iter().filter_map(|s| { let (hg, ag) = s.tore?; Some(if s.h == id { (s.a, hg, ag, true) } else { (s.h, ag, hg, false) }) }).collect();
    letzte.drain(..letzte.len().saturating_sub(5));
    let naechster = eigene.iter().find(|s| s.tore.is_none() && s.tag.is_some_and(|d| d > st.stand)).map(|s| if s.h == id { (s.a, s.tag.unwrap_or(0), true) } else { (s.h, s.tag.unwrap_or(0), false) });
    // goals counted from the matches, or the source's totals when higher; assists from the source
    let mut z: HashMap<String, (u16, u16)> = HashMap::new();
    for s in &l.spiele { for (v, n, _) in &s.schuetzen { if *v == id { z.entry(n.clone()).or_default().0 += 1; } } }
    for x in st.spieler.iter().filter(|x| x.verein == id) {
        let e = z.entry(x.name.clone()).or_default();
        e.0 = e.0.max(x.tore.unwrap_or(0));
        e.1 = e.1.max(x.vorlagen.unwrap_or(0));
    }
    // one player under two spellings ("M. Olise" and "Michael Olise"): the short one goes into the long one
    let kurz: Vec<String> = z.keys().filter(|k| k.split_whitespace().next().is_some_and(|v| v.ends_with('.'))).cloned().collect();
    for k in kurz {
        let (v, rest) = k.split_once(' ').unwrap_or_default();
        let lang = z.keys().find(|n| **n != k && n.ends_with(rest) && n.starts_with(v.trim_end_matches('.'))).cloned();
        if let (Some(l), Some(x)) = (lang, z.remove(&k)) { let e = z.get_mut(&l).unwrap(); e.0 = e.0.max(x.0); e.1 = e.1.max(x.1); }
    }
    let mut torjaeger: Vec<(String, u16, u16)> = z.into_iter().filter(|x| x.1.0 + x.1.1 > 0).map(|(n, (t, v))| (n, t, v)).collect();
    torjaeger.sort_by(|a, b| (b.1, b.2).cmp(&(a.1, a.2)).then(a.0.cmp(&b.0)));
    let mut form: Vec<(String, f32)> = st.form.iter().filter(|f| f.verein == id && f.noten.len() >= 2).map(|f| (f.name.clone(), form_pfeil(&f.noten, f.schnitt))).collect();
    form.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let form_top = form.iter().filter(|x| x.1 > 0.0).take(3).cloned().collect();
    let form_flop = form.iter().rev().filter(|x| x.1 < 0.0).take(3).cloned().collect();
    Ok(Lage { tabelle, platz, letzte, naechster, torjaeger, fehlend: st.fehlend.iter().filter(|a| a.verein == id).cloned().collect(), form_top, form_flop })
}

// ---------------------------------------------------------------- the career on the day
/// Form arrow from the last five grades against the season mean (mlimport::FORM steps: −5 −2.3 0 2.3 5).
pub fn form_pfeil(noten: &[f32], schnitt: f32) -> f32 {
    if noten.is_empty() { return 0.0; }
    let n = &noten[noten.len().saturating_sub(5)..];
    let d = n.iter().sum::<f32>() / n.len() as f32 - schnitt;
    if d >= 0.5 { 5.0 } else if d >= 0.2 { 2.3 } else if d <= -0.5 { -5.0 } else if d <= -0.2 { -2.3 } else { 0.0 }
}

/// The real cups in the world (Fabian 21.12.): a European cup whose league phase has 80 % of its clubs in the world
/// gets the real draw (its clubs and pairings on the world's matchdays); every real result of a cup whose pairing the
/// world plays counts (World::echt_pokal), the others are played by CalcioM and named.
fn pokale_anwenden(c: &mut Career, st: &Saisonstand, ix: &HashMap<u32, usize>, tag: u32, offen: &mut Vec<String>) {
    let mut gesehen: HashSet<(u32, u32)> = HashSet::new();
    let mut aufgebaut: HashSet<usize> = HashSet::new();
    for p in &st.pokale {
        let passt = |cup: &crate::cups::Cup| cup.kind == p.art && (p.art > 0 || cup.country == p.land);
        let Some(ci) = c.world.cups.iter().enumerate().filter(|x| passt(x.1)).map(|x| x.0).nth(p.nr as usize) else {
            offen.push(crate::tf!("live.pokal_fehlt", &p.quelle));
            continue;
        };
        // a national cup as it really is: its rounds, its draw, its amateur clubs (one source per cup)
        if p.art == 0 && (aufgebaut.contains(&ci) || pokal_echt_aufbauen(c, ci, p, ix, tag, offen)) { aufgebaut.insert(ci); continue; }
        let w = &mut c.world;
        let name = w.cups[ci].name.clone();
        // a European league phase: the real clubs and pairings when enough of them are in the world
        let phase: Vec<&PokalSpiel> = p.spiele.iter().filter(|x| x.spieltag > 0).collect();
        if p.art > 0 && !phase.is_empty() {
            let real: HashSet<u32> = phase.iter().flat_map(|x| [x.h, x.a]).collect();
            let drin: Vec<usize> = real.iter().filter_map(|n| ix.get(n).copied()).collect();
            if drin.len() as f32 >= SICHER * 36.0 && w.cups[ci].fx.iter().any(|x| x.stage < 10) {
                let tage: HashMap<u8, u32> = w.cups[ci].fx.iter().filter(|x| x.stage < 10).map(|x| (x.stage, x.f.day)).collect();
                let cup = &mut w.cups[ci];
                cup.fx.retain(|x| x.stage >= 10);
                for x in &phase {
                    let (Some(&h), Some(&a)) = (ix.get(&x.h), ix.get(&x.a)) else { continue };
                    let stage = x.spieltag - 1;
                    let day = tage.get(&stage).copied().or(x.tag).unwrap_or(0);
                    cup.fx.push(crate::cups::CupFx { f: crate::world::Fixture { day, h, a, hg: -1, ag: -1, zeit: 0 }, stage, leg: 0, neutral: false, pens: None, et: false, remis: 0 });
                }
                cup.fx.sort_by_key(|x| (x.f.day, x.stage));
                let mut teams = drin.clone();
                teams.sort();
                cup.teams = teams.clone();
                cup.alive = teams;
                let fehlt = 36usize.saturating_sub(drin.len());
                // drawn in reality before the start: no ceremony
                c.auslosung_gesehen.push((name.clone(), w.season, 0));
                offen.push(crate::tf!("live.pokal_auslosung", &name, drin.len(), fehlt));
            }
        }
        // the results: on the world's day of that pairing
        let (mut da, mut nicht) = (0, 0);
        for x in p.spiele.iter().filter(|x| x.tore.is_some()) {
            if !gesehen.insert((x.h, x.a)) { continue; }
            let (Some(&h), Some(&a)) = (ix.get(&x.h), ix.get(&x.a)) else { nicht += 1; continue };
            if !w.cups[ci].fx.iter().any(|y| y.f.h == h && y.f.a == a) { nicht += 1; continue; }
            let (hg, ag) = x.tore.unwrap();
            w.echt_pokal.push((x.h, x.a, hg, ag, x.elfer.map_or(0, |e| if e.0 > e.1 { 1 } else { 2 })));
            da += 1;
        }
        offen.push(crate::tf!("live.pokal_stand", &name, da, da + nicht));
    }
}

/// A club's name in a cup list without the marks around it: "(4) Almkerk", "Köniz (2I)", "SK Bischofshofen (∅)".
fn pokal_name(n: &str) -> String {
    let mut aus = String::new();
    let mut tief = 0;
    for ch in n.chars() { match ch { '(' => tief += 1, ')' if tief > 0 => tief -= 1, _ if tief == 0 => aus.push(ch), _ => {} } }
    let aus = aus.split_whitespace().collect::<Vec<_>>().join(" ");
    if aus.is_empty() { n.trim().to_string() } else { aus }
}

/// A national cup rebuilt as it really is (Fabian 21.12.): from the first round with a club of the world up to the
/// round being played, the real pairings and results (penalties, two legs, the final), the clubs the world lacks as the
/// cup's amateur clubs, the scorers and cards of the source; the clubs out are out. CalcioM draws from the next round
/// on by the cup's plan (the world's clubs that enter later come in then). False when the cup has no plan or the source
/// no rounds: the results are then taken over where the pairing fits.
fn pokal_echt_aufbauen(c: &mut Career, ci: usize, p: &PokalStand, ix: &HashMap<u32, usize>, tag: u32, offen: &mut Vec<String>) -> bool {
    use crate::pokalregeln::AMA;
    if c.world.cups[ci].lauf.is_none() || p.spiele.iter().all(|x| x.runde == 0) { return false; }
    let land = c.world.cups[ci].country.clone();
    // a name that stands for a pairing not yet decided ("Winner of Match 37", "Charleroi or Genk") is no club
    let unklar = |n: &str| { let n = format!(" {} ", n.to_lowercase()); n.trim().is_empty() || [crate::id("winner"), crate::id("sieger"), crate::id("tbd"), crate::id(" or ")].iter().any(|x| n.contains(x)) };
    let mut runden: Vec<u8> = p.spiele.iter().map(|x| x.runde).filter(|&r| r > 0).collect();
    runden.sort();
    runden.dedup();
    let Some(erste) = runden.iter().copied().find(|&r| p.spiele.iter().any(|x| x.runde == r && (x.h > 0 || x.a > 0))) else { return false };
    // every round up to the last one drawn in full (one still waiting for a pairing's winner ends it); the last is the
    // current one; an earlier match without a score (the source lacks it, a later round is drawn) stays out
    let mut bis: Vec<Vec<&PokalSpiel>> = vec![];
    for &r in runden.iter().filter(|&&r| r >= erste) {
        let mut sp: Vec<&PokalSpiel> = p.spiele.iter().filter(|x| x.runde == r).collect();
        if sp.is_empty() || sp.iter().any(|x| [(x.h, &x.hn), (x.a, &x.an)].iter().any(|(v, n)| (*v == 0 || !n.is_empty()) && unklar(n))) { break; }
        sp.sort_by_key(|x| x.tag);
        bis.push(sp);
    }
    let n = bis.len();
    for sp in bis.iter_mut().take(n.saturating_sub(1)) { sp.retain(|x| x.tore.is_some()); }
    if bis.is_empty() { return false; }
    let ama_vor = c.world.amateure.len();
    let w = &mut c.world;
    let verein = |w: &mut World, nr: u32, name: &str| -> Option<usize> { if nr > 0 { ix.get(&nr).copied() } else { w.amateur_holen(&land, name) } };
    let tage = w.cups[ci].days.clone();
    let (mut fx, mut teams, mut quelle): (Vec<crate::cups::CupFx>, Vec<usize>, Vec<&PokalSpiel>) = (vec![], vec![], vec![]);
    for (i, sp) in bis.iter().enumerate() {
        let hin_rueck = sp.iter().any(|x| sp.iter().any(|y| y.hn == x.an && y.an == x.hn));
        let finale = sp.len() == 1;
        let stage = if finale { 34 } else if hin_rueck { 33 } else { (20 + i).min(29) as u8 };
        let mut paar: HashSet<(usize, usize)> = HashSet::new();
        for x in sp {
            let (Some(h), Some(a)) = (verein(w, x.h, &x.hn), verein(w, x.a, &x.an)) else { continue };
            let leg = if !hin_rueck { 0 } else if paar.insert((h.min(a), h.max(a))) { 1 } else { 2 };
            // played: on its day before the start; to come: on its day, else the cup's next day, after the start
            let naechster = tage.iter().copied().find(|&d| d > tag).unwrap_or(tag + 7);
            let day = match x.tore { Some(_) => x.tag.unwrap_or(tage.get(i).copied().unwrap_or(0)).min(tag.saturating_sub(1)), None => x.tag.unwrap_or(naechster).max(tag + 1) };
            let (hg, ag) = x.tore.map_or((-1, -1), |t| (t.0 as i8, t.1 as i8));
            fx.push(crate::cups::CupFx { f: crate::world::Fixture { day, h, a, hg, ag, zeit: 0 }, stage, leg, neutral: finale, pens: x.tore.and(x.elfer), et: false, remis: 0 });
            for t in [h, a] { if !teams.contains(&t) { teams.push(t); } }
            quelle.push(x);
        }
    }
    let Some(stage) = fx.last().map(|x| x.stage) else { return false };
    // the plan's round of the current one, counted from the final back; the world's clubs not seen yet enter after it
    let paare = fx.iter().filter(|x| x.stage == stage && x.leg <= 1).count();
    let l = w.cups[ci].lauf.as_ref().unwrap();
    let k = l.runden.len().saturating_sub((2 * paare).next_power_of_two().trailing_zeros() as usize);
    let spaeter: Vec<usize> = w.cups[ci].teams.iter().copied().filter(|t| *t < AMA && !teams.contains(t) && l.zugang.iter().position(|z| z.contains(t)).is_some_and(|r| r > k)).collect();
    let n_runden = bis.len();
    {
        let cup = &mut w.cups[ci];
        let l = cup.lauf.as_mut().unwrap();
        l.zugang = vec![vec![]; l.runden.len()];
        if let Some(z) = l.zugang.get_mut(k + 1) { *z = spaeter.clone(); }
        (l.runde, l.ko_nr, l.wartend, l.gruppen) = (k, n_runden.min(9) as u8, vec![], vec![]);
        cup.fx = fx;
        cup.fx.sort_by_key(|x| (x.f.day, x.stage, x.leg));
        cup.stage = stage;
        cup.alive = vec![];
        cup.winner = None;
        cup.teams = teams.iter().copied().chain(spaeter.iter().copied()).collect();
        // the rounds CalcioM draws come after the start and after the current round: spread up to the final's day
        let l = cup.lauf.as_ref().unwrap();
        // (the day slot of the next round as runde_ansetzen finds it, also past the end of a short plan)
        let j0 = l.slot.get(k + 1).copied().unwrap_or(l.slot.last().map_or(0, |s| s + k + 2 - l.slot.len())).min(cup.days.len().saturating_sub(1));
        let ab = cup.fx.iter().map(|x| x.f.day).max().unwrap_or(tag).max(tag) + 14;
        let n = cup.days.len().saturating_sub(j0);
        if n > 0 && cup.days[j0] < ab {
            let ende = cup.days.last().copied().unwrap_or(0).max(ab + 7 * n as u32);
            for (i, d) in cup.days[j0..].iter_mut().enumerate() { *d = if n == 1 { ende } else { ab + (ende - ab) * i as u32 / (n as u32 - 1) }; }
        }
    }
    // the played matches: report with the source's scorers and cards, goals counted for the cup, bans from the cards
    let wb = w.sperr_key(crate::game::Wo::Pokal(ci));
    let letztes: HashMap<usize, u32> = w.cups[ci].fx.iter().filter(|x| x.f.hg >= 0).flat_map(|x| [(x.f.h, x.f.day), (x.f.a, x.f.day)]).fold(HashMap::new(), |mut m, (k, d)| { let e = m.entry(k).or_insert(d); *e = (*e).max(d); m });
    let fxs = w.cups[ci].fx.clone();
    for x in quelle.iter().filter(|x| x.tore.is_some()) {
        let (Some(h), Some(a)) = (if x.h > 0 { ix.get(&x.h).copied() } else { w.amateur_holen(&land, &x.hn) }, if x.a > 0 { ix.get(&x.a).copied() } else { w.amateur_holen(&land, &x.an) }) else { continue };
        let Some(f) = fxs.iter().find(|y| y.f.h == h && y.f.a == a && y.f.hg >= 0) else { continue };
        let mut ev = vec![];
        let mut fremd = vec![];
        for (v, n, min) in &x.schuetzen {
            let side = (*v != x.h) as u8;
            let k = if side == 0 { h } else { a };
            match (k < AMA).then(|| spieler_finden(w, k, n)).flatten() { Some(p) => ev.push(crate::world::MatchEvent { min: *min, side, kind: 0, pid: p, pid2: None }), None => fremd.push((side, *min, n.clone())) }
        }
        for (v, n, min, rot) in &x.karten {
            let side = (*v != x.h) as u8;
            let k = if side == 0 { h } else { a };
            let Some(p) = (k < AMA).then(|| spieler_finden(w, k, n)).flatten() else { continue };
            ev.push(crate::world::MatchEvent { min: *min, side, kind: if *rot { 3 } else { 2 }, pid: p, pid2: None });
            let pl = &mut w.players[p];
            let zuletzt = letztes.get(&k) == Some(&f.f.day);
            if *rot { if zuletzt { pl.profil.sperre_dazu(&wb, 1); } continue; }
            let g = match pl.profil.gelbe.iter_mut().find(|g| g.0 == wb) { Some(g) => { g.1 += 1; g.1 } None => { pl.profil.gelbe.push((wb.clone(), 1)); 1 } };
            if zuletzt && crate::sperren::gelbsperre(&wb, g) { pl.profil.sperre_dazu(&wb, 1); }
        }
        ev.sort_by_key(|e| e.min);
        let res = crate::world::MatchResult { h, a, hg: f.f.hg as u8, ag: f.f.ag as u8, events: ev.clone(), echt: true, ..Default::default() };
        w.wettbewerb_zaehlen(1000 + ci, &res);
        if h < AMA && a < AMA { w.berichte.push(crate::world::Spielbericht { season: w.season, day: f.f.day, h, a, hg: res.hg, ag: res.ag, ev, fremd, echt: true, ..Default::default() }); }
    }
    let name = w.cups[ci].name.clone();
    let gespielt = w.cups[ci].fx.iter().filter(|x| x.f.hg >= 0).count();
    let offen_spiele = w.cups[ci].fx.len() - gespielt;
    // drawn in reality before the start: no ceremony
    c.auslosung_gesehen.push((name.clone(), w.season, stage));
    offen.push(crate::tf!("live.pokal_echt", name, gespielt, offen_spiele, w.amateure.len() - ama_vor));
    true
}

/// The first free day from `ab` on where neither club has a league match two days around it.
fn freier_tag(fx: &[crate::world::Fixture], h: usize, a: usize, ab: u32) -> u32 {
    (ab..crate::date::SEASON_DAYS - 20).find(|&d| !fx.iter().any(|f| (f.h == h || f.a == h || f.h == a || f.a == a) && f.day + 2 >= d && f.day <= d + 2)).unwrap_or(ab)
}

/// Puts the career on the real day: league members, fixtures and results, tables, player figures, absentees and form,
/// the season's money so far and the board's goal; everything else played by CalcioM up to the day. `verletzte`: own
/// players the person marked as out (player, days). `echt_folgen`: other matches take real results later on.
/// Returns what was not taken over.
pub fn anwenden(c: &mut Career, st: &Saisonstand, verletzte: &[(usize, u16)], echt_folgen: bool) -> Vec<String> {
    let mut offen = st.offen.clone();
    let tag = (st.stand + 1).min(crate::date::SEASON_DAYS - 1);
    let ix: HashMap<u32, usize> = c.world.clubs.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
    // which league each source belongs to, and who plays in it now (promoted and relegated clubs move)
    let mut quelle_von: Vec<Option<usize>> = vec![None; c.world.leagues.len()];
    for (si, s) in st.ligen.iter().enumerate() {
        if let Some(l) = c.world.leagues.iter().position(|x| x.land == s.land && x.stufe == s.stufe && !x.ohne_spiele()) { quelle_von[l] = Some(si); }
    }
    let mut ziel: HashMap<usize, usize> = HashMap::new();
    for (l, q) in quelle_von.iter().enumerate() {
        let Some(si) = q else { continue };
        let s = &st.ligen[*si];
        let drin: HashSet<u32> = s.spiele.iter().flat_map(|x| [x.h, x.a]).chain(s.tabelle.iter().map(|x| x.0)).collect();
        for nr in drin { if let Some(&k) = ix.get(&nr) { ziel.insert(k, l); } }
    }
    let ursprung: Vec<Vec<usize>> = c.world.leagues.iter().map(|l| l.teams.clone()).collect();
    let liga_zuvor = c.league();
    let mut geaendert = vec![];
    for (l, teams) in crate::mlimport::teams_danach(&ursprung, &ziel).into_iter().enumerate() {
        if teams.iter().collect::<HashSet<_>>() != ursprung[l].iter().collect::<HashSet<_>>() { geaendert.push(l); }
        for &k in &teams { c.world.clubs[k].league = l; }
        c.world.leagues[l].teams = teams;
    }
    for &l in &geaendert { c.world.make_fixtures(l); c.world.anstoss_verteilen(l); }
    let liga = c.league();
    if liga != liga_zuvor { c.world.leagues[liga_zuvor].detail = if c.world.leagues[liga_zuvor].key.contains(crate::id("D1_LEAGUE")) { 1 } else { 2 }; }
    c.world.leagues[liga].detail = 0;

    // fixtures and results of the leagues with a source
    let mut nachholen = vec![];
    for l in 0..c.world.leagues.len() {
        let Some(si) = quelle_von[l] else { if !c.world.leagues[l].ohne_spiele() { nachholen.push(l); } continue };
        let s = &st.ligen[si];
        if zu_wenig(&c.world, s, tag) {
            offen.push(crate::tf!("live.zu_wenig", format!("{} {}", s.land, s.stufe), s.quelle.clone())); // roh
            nachholen.push(l);
            continue;
        }
        let alt = c.world.leagues[l].fixtures.clone();
        let zeit = |h: usize, a: usize| alt.iter().find(|f| f.h == h && f.a == a).map(|f| f.zeit).unwrap_or(0);
        let paar = |x: &Spiel| Some((*ix.get(&x.h)?, *ix.get(&x.a)?));
        c.world.leagues[l].deduct = s.abzug.iter().filter_map(|(nr, p)| Some((*ix.get(nr)?, -p))).filter(|x| x.1 != 0).collect();
        c.world.leagues[l].basis = s.tabelle.iter().filter(|x| x.1 != [0; 7]).filter_map(|(nr, z)| Some((*ix.get(nr)?, *z))).collect();
        let mut fx: Vec<crate::world::Fixture> = if s.voll {
            s.spiele.iter().filter_map(|x| { let (h, a) = paar(x)?; let day = x.tag?; Some(crate::world::Fixture { day, h, a, hg: -1, ag: -1, zeit: zeit(h, a) }) }).collect()
        } else { alt.clone() };
        for x in s.spiele.iter().filter(|x| x.tore.is_some()) {
            let Some((h, a)) = paar(x) else { continue };
            let (hg, ag) = x.tore.unwrap();
            // a result: on its real day, else on the planned one when that has passed, else the day before the start
            let day = x.tag.filter(|&d| d < tag).or_else(|| fx.iter().find(|f| f.h == h && f.a == a).map(|f| f.day).filter(|&d| d < tag)).unwrap_or(tag.saturating_sub(1));
            match fx.iter_mut().find(|f| f.h == h && f.a == a) {
                Some(f) => { f.day = day; f.hg = hg as i8; f.ag = ag as i8; }
                None => fx.push(crate::world::Fixture { day, h, a, hg: hg as i8, ag: ag as i8, zeit: zeit(h, a) }),
            }
        }
        // the matches behind the table: out of the list, or (no choice fits, a season of another rhythm) all of the past
        if !s.tabelle.is_empty() {
            let weg = hinter_der_tabelle(&fx, c.world.leagues[l].basis.iter().map(|x| (x.0, x.1[0])).collect());
            let mut i = 0;
            fx.retain(|f| { i += 1; f.hg >= 0 || weg.as_ref().map_or(f.day >= tag, |w| !w.contains(&(i - 1))) });
        }
        // a match not played by now (postponed) gets a new day after the start
        for i in 0..fx.len() {
            if fx[i].hg >= 0 || fx[i].day >= tag { continue; }
            let d = freier_tag(&fx, fx[i].h, fx[i].a, tag + 1);
            fx[i].day = d;
        }
        fx.sort_by_key(|f| (f.day, f.zeit));
        c.world.leagues[l].fixtures = fx;
    }
    // the real moves: the player to his new club (the career's database follows the world at its next write)
    let px: HashMap<u32, usize> = c.world.players.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
    let abs = c.abs();
    // SoFIFA's export (the FCFL Stats Converter's, of 24.11.): clubs and loans as of then
    let sofi = if st.echte_wechsel { crate::sofifa::laden_aus(&crate::sofifa::ordner()).map(|x| x.1) } else { None };
    let sofi_ix: HashMap<u32, usize> = sofi.iter().flatten().enumerate().map(|(i, r)| (r.id, i)).collect();
    let sofi_map = sofi.as_ref().map(|r| sofifa_vereine(c, r, &sofi_ix)).unwrap_or_default();
    // still at his old club in November: by the clubs of its players, or a long word of the name in common (enough to keep him)
    let vt: Vec<Vec<String>> = c.world.clubs.iter().map(|k| crate::sofifa::teile(&k.name)).collect();
    let noch_dort = |sid: u32, v: usize| -> bool {
        let Some(r) = sofi.as_ref().and_then(|x| Some(&x[*sofi_ix.get(&sid)?])) else { return false };
        sofi_map.get(&r.verein) == Some(&v) || crate::sofifa::teile(&r.verein).iter().any(|t| t.chars().count() >= 5 && vt[v].contains(t))
    };
    let mut bewegt = std::collections::HashSet::new();
    for &(pid, von, nach, hoch) in &st.wechsel {
        let (Some(&p), Some(&n)) = (px.get(&pid), ix.get(&nach)) else { continue };
        if von == FREI {
            // a free agent of the world in the real squad: signed
            if c.world.players[p].team != -1 { continue; }
            c.world.players[p].team = n as i32;
            c.world.players[p].youth = 0;
            c.world.clubs[n].squad.push(p);
        } else {
        let Some(&v) = ix.get(&von) else { continue };
        if c.world.players[p].team != v as i32 { continue; }
        // no window between September and December (season days 31 to 152): a move SoFIFA did not have in November is a namesake
        if !hoch && (31..=152).contains(&tag) && noch_dort(c.world.players[p].profil.sofifa, v) {
            offen.push(crate::tf!("live.wechsel_zweifel", c.world.players[p].name, c.world.clubs[v].name, c.world.clubs[n].name));
            continue;
        }
        c.world.umziehen(p, v, n);
        }
        bewegt.insert(p);
        let lv = c.world.leagues[c.world.clubs[n].league].level;
        let season = c.world.season;
        let pl = &mut c.world.players[p];
        pl.joined = abs;
        pl.listed = false;
        pl.contract_end = pl.contract_end.max(season + crate::world::contract_years(pl.age) - 1);
        pl.wage = crate::world::fair_wage(pl, lv);
    }
    if let Some(rows) = &sofi { sofifa_wechsel(c, rows, &bewegt, &mut offen); }
    // the real moves agreed for later: pre-contracts carried out on their day
    let kuenftig = kuenftige_anwenden(c, st, &ix, &mut offen);
    if let Some(t) = kuenftig_text(c, &kuenftig) { offen.insert(0, t); }
    let laender = crate::nationen::nummern(&c.world);
    for n in &st.neu { if let Some(&k) = ix.get(&n.verein) { spieler_anlegen(c, k, n, &laender); } }
    let alter_offen = st.neu.iter().any(|n| n.alter.is_none());
    // the shirt numbers of every squad that got players or real numbers
    let mut vereine: Vec<usize> = st.nummern.iter().map(|x| x.verein).chain(st.neu.iter().map(|x| x.verein)).chain(st.wechsel.iter().map(|x| x.2)).filter_map(|v| ix.get(&v).copied()).collect();
    vereine.sort();
    vereine.dedup();
    for k in vereine { nummern_vergeben(c, k, st, &px); }
    // the cups and Europe: real results where the pairing is in the world, the European league phases as drawn
    pokale_anwenden(c, st, &ix, tag, &mut offen);
    // the rest of the world, the cups and Europe: played by CalcioM up to the day
    crate::mlimport::nachspielen(c, tag, &nachholen);
    c.mgr_since = c.abs(); // he takes over today: the days and results before were his predecessor's
    // the real matches' reports: the score and the scorers the source names, nothing made up (Fabian 21.12.: invented
    // scorers and grades on a real Arsenal – Manchester United)
    for l in &st.ligen {
        for x in l.spiele.iter().filter(|x| x.tore.is_some()) {
            let (Some(&h), Some(&a)) = (ix.get(&x.h), ix.get(&x.a)) else { continue };
            let Some(f) = c.world.leagues[c.world.clubs[h].league].fixtures.iter().find(|f| f.h == h && f.a == a && f.hg >= 0).copied() else { continue };
            let mut b = crate::world::Spielbericht { season: c.world.season, day: f.day, h, a, hg: f.hg as u8, ag: f.ag as u8, echt: true, ..Default::default() };
            for (v, n, min) in &x.schuetzen {
                let side = (*v != x.h) as u8;
                let k = if side == 0 { h } else { a };
                match spieler_finden(&c.world, k, n) {
                    Some(p) => b.ev.push(crate::world::MatchEvent { min: *min, side, kind: 0, pid: p, pid2: None }),
                    None => b.fremd.push((side, *min, n.clone())),
                }
            }
            for (v, n, min, rot) in &x.karten {
                let side = (*v != x.h) as u8;
                if let Some(p) = spieler_finden(&c.world, if side == 0 { h } else { a }, n) { b.ev.push(crate::world::MatchEvent { min: *min, side, kind: if *rot { 3 } else { 2 }, pid: p, pid2: None }); }
            }
            b.ev.sort_by_key(|e| e.min);
            c.world.berichte.push(b);
        }
    }
    // cards: yellow cards counted per player; a ban only from the club's last match (a red card, or the yellow that
    // reached the league's limit), the older ones are served
    for l in st.ligen.iter() {
        let mut spiele: Vec<&Spiel> = l.spiele.iter().filter(|x| x.tore.is_some()).collect();
        spiele.sort_by_key(|x| x.tag);
        let letztes: HashMap<u32, usize> = spiele.iter().enumerate().flat_map(|(i, x)| [(x.h, i), (x.a, i)]).collect();
        let liga = crate::id("liga");
        for (i, x) in spiele.iter().enumerate() {
            for (v, n, _, rot) in &x.karten {
                let (Some(&k), true) = (ix.get(v), letztes.get(v) == Some(&i) || !*rot) else { continue };
                let Some(p) = spieler_finden(&c.world, k, n) else { continue };
                let pl = &mut c.world.players[p];
                if *rot { pl.profil.sperre_dazu(liga, 1); continue; }
                pl.yellow += 1;
                let g = match pl.profil.gelbe.iter_mut().find(|g| g.0 == liga) { Some(g) => { g.1 += 1; g.1 } None => { pl.profil.gelbe.push((liga.into(), 1)); 1 } };
                if letztes.get(v) == Some(&i) && crate::sperren::gelbsperre(liga, g) { pl.profil.sperre_dazu(liga, 1); }
            }
        }
    }

    // player figures: from the sources only, everyone else starts from zero
    let mut zahlen: Vec<SpielerZahl> = st.spieler.clone();
    let mut gezaehlt: HashMap<(u32, String), u16> = HashMap::new();
    for x in st.ligen.iter().flat_map(|l| l.spiele.iter()) { for (v, n, _) in &x.schuetzen { *gezaehlt.entry((*v, n.clone())).or_default() += 1; } }
    for ((v, n), t) in gezaehlt {
        match zahlen.iter_mut().find(|z| z.verein == v && z.name == n) { Some(z) => z.tore = Some(z.tore.unwrap_or(0).max(t)), None => zahlen.push(SpielerZahl { verein: v, name: n, tore: Some(t), ..Default::default() }) }
    }
    // one player can come under two spellings ("T. Kleindienst", "Kleindienst"): the higher figure counts
    let mut je_spieler: HashMap<usize, SpielerZahl> = HashMap::new();
    for z in &zahlen {
        let Some(&k) = ix.get(&z.verein) else { continue };
        let Some(p) = spieler_finden(&c.world, k, &z.name) else { offen.push(format!("{} ({})", z.name, c.world.clubs[k].name)); continue }; // roh
        let e = je_spieler.entry(p).or_insert_with(|| SpielerZahl { verein: z.verein, ..Default::default() });
        let max = |a: Option<u16>, b: Option<u16>| a.max(b);
        (e.tore, e.vorlagen, e.spiele) = (max(e.tore, z.tore), max(e.vorlagen, z.vorlagen), max(e.spiele, z.spiele));
        if z.note.is_some() { e.note = z.note; }
    }
    for (p, z) in je_spieler {
        let k = ix[&z.verein];
        let l = c.world.clubs[k].league as u16;
        let pl = &mut c.world.players[p];
        if let Some(t) = z.tore { pl.goals = t; }
        if let Some(t) = z.vorlagen { pl.assists = t; }
        if let Some(t) = z.spiele { pl.apps = t; }
        if let (Some(n), Some(s)) = (z.note, z.spiele) { pl.rsum = n * s as f32; pl.rn = s; }
        let v = &mut pl.profil.ligen;
        let i = match v.iter().position(|x| x.l == l) { Some(i) => i, None => { v.push(crate::world::LigaStat { l, ..Default::default() }); v.len() - 1 } };
        if let Some(t) = z.tore { v[i].goals = t; }
        if let Some(t) = z.vorlagen { v[i].assists = t; }
        if let Some(t) = z.spiele { v[i].apps = t; }
        if let (Some(n), Some(s)) = (z.note, z.spiele) { v[i].rsum = n * s as f32; v[i].rn = s; }
    }
    // the match reports' line-ups (ESPN): games, minutes, assists, worked-out grades and form; the other big leagues'
    // come in the background after the start
    einsaetze_anwenden(c, &st.ligen, &ix, tag);
    c.live_nachladen = st.nachladen.clone();
    c.live_stand = st.stand;
    // the real moves agreed for later: read after the start too (they took over a minute), carried out on their day
    let mut text = if st.nachladen.is_empty() { String::new() } else { crate::tf!("live.nachladen.text", st.nachladen.join(", ")) };
    // new players without an age anywhere: Transfermarkt's search after the start (Fabian 22.12.: Podar-Stiube, 16)
    if alter_offen { c.live_nachladen.push(ALTER.into()); }
    if st.echte_wechsel && st.kuenftig.is_empty() {
        c.live_nachladen.push(KUENFTIG.into());
        text = format!("{text} {}", crate::inhalt::t("live.nachladen.wechsel")).trim().to_string();
    }
    if !c.live_nachladen.is_empty() { c.msg(5, crate::inhalt::t("live.absender"), crate::inhalt::t("live.nachladen.titel"), &text, crate::game::Action::None); }
    // who is out: the extended source for every club, the person's own list for the own squad (it wins)
    // once more: after the real moves a name can belong to a player the reading did not find
    for a in &ausfaelle_einmal(&c.world, st.fehlend.clone()) {
        let Some(&k) = ix.get(&a.verein) else { continue };
        let Some(p) = spieler_finden(&c.world, k, &a.name) else { offen.push(format!("{} ({})", a.name, c.world.clubs[k].name)); continue }; // roh
        if a.sperre { c.world.players[p].profil.sperre_dazu(crate::id("liga"), 1); }
        else {
            let (season, day) = (c.world.season, c.world.day);
            let pl = &mut c.world.players[p];
            pl.inj = a.tage.max(1);
            pl.inj_name = if a.geschaetzt { crate::tf!("live.verletzt_geschaetzt", &a.grund) } else { a.grund.clone() };
            pl.profil.verletzungen.push((season, day, a.grund.clone(), a.tage));
        }
    }
    // the person's own list for the own squad: a change from the source's days is theirs
    for &(p, tage) in verletzte {
        if p >= c.world.players.len() || c.world.players[p].inj == tage { continue; }
        c.world.players[p].inj = tage;
        c.world.players[p].inj_name = if tage == 0 { String::new() } else { crate::inhalt::t("live.verletzt").into() };
    }
    // form: the arrow from the last grades, a real run raises the swing (form rules: never past the limit) for a while
    let grenze = crate::regeln::f("entwicklung_pesm", "dynamik.grenze");
    let heute_abs = crate::game::abs_day(c.world.season, tag);
    for f in &st.form {
        let Some(&k) = ix.get(&f.verein) else { continue };
        let Some(p) = spieler_finden(&c.world, k, &f.name) else { continue };
        let pl = &mut c.world.players[p];
        pl.form = form_pfeil(&f.noten, f.schnitt);
        pl.last = f.noten.iter().rev().take(5).rev().copied().collect();
        pl.ps.einsatz = vec![(f.minuten as f32 / 270.0).min(1.0); 3];
        if f.lauf >= 4 {
            pl.ps.dyn_z = (pl.ps.dyn_z + 3.0).clamp(-grenze, grenze);
            pl.ps.dyn_tage = 7 * f.lauf as i16;
            pl.ps.dyn_gruende.push((heute_abs, crate::id("lauf_echt").into(), 3.0));
        }
    }
    // the own club's last five: team spirit, fans and board
    let own = c.own;
    let mut letzte: Vec<crate::world::Fixture> = c.world.leagues[liga].fixtures.iter().copied().filter(|f| f.hg >= 0 && (f.h == own || f.a == own)).collect();
    letzte.sort_by_key(|f| f.day);
    let punkte: i32 = letzte.iter().rev().take(5).map(|f| { let (g, a) = if f.h == own { (f.hg, f.ag) } else { (f.ag, f.hg) }; if g > a { 3 } else if g == a { 1 } else { 0 } }).sum();
    let schwung = (punkte - 7) as f32;
    c.mensch.teamgeist = (c.mensch.teamgeist + schwung * 1.5).clamp(5.0, 95.0);
    c.fans = (c.fans + schwung * 1.2).clamp(5.0, 95.0);
    c.mensch.vorstand = (c.mensch.vorstand + schwung).clamp(5.0, 95.0);
    // the season's money so far: income, wages and running costs for the days gone; the transfer budget is what is left
    let anteil = tag as f64 / crate::date::SEASON_DAYS as f64;
    let netto = (c.world.revenue(own) - c.world.wage_bill(own) - c.world.clubs[own].opex) * anteil;
    c.book(crate::inhalt::t("live.saison_bisher"), netto);
    // the transfer budget: what is left of the season's for the winter
    c.transfer_budget = crate::world::round_money(c.transfer_budget * (1.0 - anteil));
    // the board's goal from the table: below its target the goal becomes the place now (at worst staying up)
    let tab = c.world.table(liga);
    let n = tab.len().max(1);
    let platz = tab.iter().position(|r| r.club == own).map(|i| i + 1).unwrap_or(n);
    let rettung = n.saturating_sub(c.world.leagues[liga].ab as usize).max(1);
    let alt_ziel = c.world.clubs[own].goal_pos;
    if platz > alt_ziel {
        let z = platz.min(rettung).max(alt_ziel);
        c.world.clubs[own].goal_pos = z;
        c.world.clubs[own].goal_kind = crate::mensch::ziel_wort(z, n).to_string();
    }
    if echt_folgen { c.set_feature(crate::id("echte_ergebnisse"), true); }
    c.auto_lineup();
    // the message: from when, from where, what was left out
    offen.sort();
    offen.dedup();
    let ziel_t = crate::tf!("ui.game.das_praesidium_erwartet_mindestens_platz", c.club().goal_kind.clone(), c.club().goal_pos);
    let mut text = crate::tf!("live.nachricht", crate::date::long(c.world.season, tag), st.quellen.join(crate::id("\n")), platz, ziel_t);
    if !offen.is_empty() { text.push_str(&crate::tf!("live.nicht_uebernommen", offen.len(), offen.iter().take(40).cloned().collect::<Vec<_>>().join(", "))); }
    c.msg(5, crate::inhalt::t("meldung.absender.praesident"), crate::inhalt::t("live.betreff"), &text, crate::game::Action::None);
    c.world.schluss_nachtragen(); // the real fixture lists still have the last round on open or different times
    offen
}

/// "Other matches follow reality": the real score of a league match without the own club, when a source had it
/// played (read at the start and again on loading). Club numbers of the world.
pub fn echtes_ergebnis(c: &Career, h: usize, a: usize) -> Option<(u8, u8)> {
    if !c.feature(crate::id("echte_ergebnisse")) || h == c.own || a == c.own { return None; }
    let (hn, an) = (c.world.clubs[h].id, c.world.clubs[a].id);
    c.echt.iter().find(|x| x.0 == hn && x.1 == an).map(|x| (x.2, x.3))
}
/// Reads the free sources again and keeps the real results of matches still to come in the career (on loading a
/// career that follows reality; quiet when offline).
pub fn auffrischen(c: &mut Career) {
    if !c.feature(crate::id("echte_ergebnisse")) || quellen().is_none() { return; }
    let Ok(st) = holen(&c.world, c.own, false, &|_| {}) else { return };
    let offen: HashSet<(u32, u32)> = c.world.leagues.iter().flat_map(|l| l.fixtures.iter()).filter(|f| f.hg < 0).map(|f| (c.world.clubs[f.h].id, c.world.clubs[f.a].id)).collect();
    c.echt = st.ligen.iter().flat_map(|l| l.spiele.iter()).filter_map(|x| { let (hg, ag) = x.tore?; offen.contains(&(x.h, x.a)).then_some((x.h, x.a, hg, ag)) }).collect();
}

#[cfg(test)]
mod tests {
    /// Kleindienst (Gladbach) by his id: the public test world has made-up names, so the spellings come from the world
    /// (full name, "T. Surname", "Surname").
    fn kd(w: &crate::world::World) -> (usize, String, String, String) {
        let p = w.players.iter().position(|p| p.id == 139785).unwrap();
        let n = w.players[p].name.clone();
        let nach = n.rsplit(' ').next().unwrap().to_string();
        (p, n.clone(), format!("{}. {nach}", n.chars().next().unwrap()), nach)
    }
    use super::*;
    fn stand_mit(c: &Career, l: usize, n: usize, tag: u32) -> Saisonstand {
        // the first n rounds of the world's own list "played" 2:1 at home, as a source would give them
        let lg = &c.world.leagues[l];
        let mut spiele: Vec<Spiel> = lg.fixtures.iter().map(|f| Spiel { tag: Some(f.day), h: c.world.clubs[f.h].id, a: c.world.clubs[f.a].id, tore: None, ..Default::default() }).collect();
        spiele.sort_by_key(|s| s.tag);
        for s in spiele.iter_mut().take(n) { s.tore = Some((2, 1)); }
        Saisonstand { saison: 0, stand: tag, quellen: vec!["Test".into()], ligen: vec![LigaStand { land: lg.land.clone(), stufe: lg.stufe, quelle: "Test".into(), spiele, voll: true, ..Default::default() }], ..Default::default() } // roh
    }

    #[test]
    fn namen_finden_nur_eindeutig() {
        let w = crate::world::testwelt(7);
        let k = w.clubs.iter().position(|c| c.name == "Borussia Mönchengladbach").unwrap(); // roh
        let (soll, voll, kurz, nach) = kd(&w);
        let p = spieler_finden(&w, k, &kurz).expect("initial + surname");
        assert_eq!(w.players[p].name, voll);
        assert_eq!(spieler_finden(&w, k, &nach), Some(p), "surname alone");
        assert_eq!(spieler_finden(&w, k, &format!("{nach} {}.", &kurz[..1])), Some(p), "initial behind");
        let falsch = if kurz.starts_with('X') { 'Q' } else { 'X' };
        assert_eq!(spieler_finden(&w, k, &format!("{falsch}. {nach}")), None, "wrong initial: left out");
        assert_eq!(p, soll);
        assert_eq!(spieler_finden(&w, k, "Erfundener Name"), None); // roh
        let q = Quellen::default();
        assert_eq!(verein_nr(&w, &q, "Deutschland", 1, "1. FSV Mainz 05"), Some(436)); // roh
        assert_eq!(verein_nr(&w, &q, "England", 1, "FC Liverpool"), w.clubs.iter().find(|c| c.name == "Liverpool FC").map(|c| c.id)); // roh
    }

    #[test]
    fn karriere_am_stichtag() {
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.name == "Borussia Mönchengladbach").unwrap(); // roh
        let mut c = Career::new(w, own, "T"); // roh
        let l = c.league();
        let teams = c.world.leagues[l].teams.len();
        let runden = 10;
        let mut st = stand_mit(&c, l, teams / 2 * runden, 0);
        let letzter = st.ligen[0].spiele.iter().filter(|s| s.tore.is_some()).filter_map(|s| s.tag).max().unwrap();
        st.stand = letzter;
        let (kd, _, kurz, nach) = kd(&c.world);
        st.ligen[0].spiele[0].schuetzen = vec![(c.world.clubs[own].id, kurz, 12), (c.world.clubs[own].id, "Niemand Bekannt".into(), 80)]; // roh
        st.spieler.push(SpielerZahl { verein: c.world.clubs[own].id, name: nach, tore: Some(9), vorlagen: Some(2), ..Default::default() });
        let kranker = c.club().squad[3];
        let offen = anwenden(&mut c, &st, &[(kranker, 20)], true);
        assert_eq!(c.world.day, letzter + 1);
        let tab = c.world.table(l);
        assert!(tab.iter().all(|r| r.p as usize == runden), "every club has played the rounds: {:?}", tab.iter().map(|r| r.p).collect::<Vec<_>>());
        assert!(tab.iter().all(|r| r.pts == (r.w * 3 + r.d) as i32));
        assert_eq!((c.world.players[kd].goals, c.world.players[kd].assists), (9, 2), "the source's total wins over counted goals");
        assert!(offen.iter().any(|o| o.contains("Niemand Bekannt")), "an unknown scorer is listed, not invented: {offen:?}"); // roh
        assert_eq!(c.world.players[kranker].inj, 20);
        assert!(c.feature("echte_ergebnisse")); // roh
        // the other leagues have played up to the day too
        let andere = (0..c.world.leagues.len()).find(|&x| x != l && !c.world.leagues[x].fixtures.is_empty()).unwrap();
        assert!(c.world.leagues[andere].fixtures.iter().filter(|f| f.day < c.world.day).all(|f| f.hg >= 0));
    }

    /// Fabian 23.12.: five days after a live start in December the first club called, then one every week.
    #[test]
    fn keine_trainerjob_anfrage_in_der_ersten_woche() {
        use crate::game::Action;
        let mut c = Career::new(crate::world::testwelt(7), 0, "T"); // roh
        let l = c.league();
        let st = stand_mit(&c, l, 0, 143);
        anwenden(&mut c, &st, &[], false);
        assert_eq!((c.world.day, c.mgr_since, c.eigene_bilanz().0), (144, 144, 0), "in office from today, nothing played yet");
        // every post is free, the coach has a name, even matches enough: only the days are missing
        for k in 0..c.world.clubs.len() { if k != c.own { c.world.clubs[k].manager = "Interimstrainer".into(); } } // roh
        c.trainerprofil = crate::trainerprofil::Trainerprofil { vorwissen: 4, karriere: 4, ..Default::default() };
        c.mgr_rep = 90.0;
        c.lockruf_bis = 365;
        for _ in 0..12 { let abs = c.abs(); c.spiele.push(crate::spielgefuehl::SpielZeile { abs, tore: 2, ..Default::default() }); }
        let ruft = |c: &Career| c.inbox.iter().any(|m| matches!(m.action, Action::JobOffer { .. }));
        for _ in 0..21 { c.world.day += 1; c.jobangebote_woche(); }
        assert!(!ruft(&c));
        // a save from before the fix: no commitment field, in office "since the first day"
        c.mgr_since = 0;
        let ordner = std::env::temp_dir().join(format!("calciom-jobangebote-{}", std::process::id())); // roh
        std::fs::create_dir_all(&ordner).unwrap();
        let datei = ordner.join("alt.json"); // roh
        let mut j = serde_json::to_value(&c).unwrap();
        j.as_object_mut().unwrap().remove("bleibt_bis").unwrap(); // roh
        std::fs::write(&datei, serde_json::to_vec(&j).unwrap()).unwrap();
        let alt = crate::game::load(&datei);
        let _ = std::fs::remove_dir_all(&ordner);
        let mut alt = alt.unwrap();
        assert_eq!((alt.bleibt_bis, alt.mgr_since), (0, 144));
        alt.jobangebote_woche();
        assert!(!ruft(&alt));
    }

    #[test]
    fn nur_ergebnisse_ohne_termine() {
        // a results-only source (Wikipedia): played pairs take their score, a match left over moves after the start
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.name == "Real Madrid CF").unwrap(); // roh
        let mut c = Career::new(w, own, "T"); // roh
        let l = c.league();
        let mut st = stand_mit(&c, l, 40, 0);
        st.ligen[0].voll = false;
        for s in st.ligen[0].spiele.iter_mut() { s.tag = None; }
        st.ligen[0].spiele.retain(|s| s.tore.is_some());
        let ausfall = st.ligen[0].spiele.remove(0);
        let mut tage: Vec<u32> = c.world.leagues[l].fixtures.iter().map(|f| f.day).collect();
        tage.sort();
        st.stand = tage[39];
        st.ligen[0].abzug = vec![(c.world.clubs[own].id, -3)];
        anwenden(&mut c, &st, &[], false);
        let fx = &c.world.leagues[l].fixtures;
        assert_eq!(fx.iter().filter(|f| f.hg >= 0).count(), 39);
        let (h, a) = (c.world.clubs.iter().position(|k| k.id == ausfall.h).unwrap(), c.world.clubs.iter().position(|k| k.id == ausfall.a).unwrap());
        assert!(fx.iter().any(|f| f.h == h && f.a == a && f.hg < 0 && f.day > c.world.day), "the postponed match comes later");
        assert!(fx.iter().filter(|f| f.hg < 0).all(|f| f.day >= c.world.day));
        assert_eq!(c.world.leagues[l].deduct, vec![(own, 3)]);
        assert!(!c.feature("echte_ergebnisse")); // roh
    }

    /// The real reading with the packs of the data repo next to this one (CALCIOM_MODS) and the network:
    /// `CALCIOM_MODS=<mods> CALCIOM_VEREIN="Real Madrid CF" cargo test --release echter_abruf -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn echter_abruf() {
        let w = crate::world::testwelt(7);
        let name = std::env::var("CALCIOM_VEREIN").unwrap_or("Borussia Mönchengladbach".into()); // roh
        let own = w.clubs.iter().position(|c| c.name == name).unwrap();
        let st = holen(&w, own, std::env::var("CALCIOM_ERWEITERT").is_ok(), &|m| eprintln!("{m}")).expect("reading"); // roh
        println!("{}", vorschau(&w, &st, own));
        let mut c = Career::new(w, own, "T"); // roh
        let offen = anwenden(&mut c, &st, &[], true);
        for &p in &c.club().squad {
            let p = &c.world.players[p];
            if p.inj > 0 { println!("{} {} {} {:?}", p.name, p.inj, p.inj_name, p.profil.verletzungen); } // roh
        }
        assert!(c.world.players.iter().all(|p| p.profil.verletzungen.iter().filter(|v| v.1 == c.world.day && st.fehlend.iter().any(|a| a.grund == v.2)).count() < 2), "nobody out twice");
        let l = c.league();
        for (i, r) in c.world.table(l).iter().enumerate() { println!("{:2}. {:28} {:2} {:3}:{:<3} {:3}", i + 1, c.world.clubs[r.club].name, r.p, r.gf, r.ga, r.pts); } // roh
        let mut beste: Vec<usize> = (0..c.world.players.len()).filter(|&p| c.world.players[p].team >= 0 && c.world.clubs[c.world.players[p].team as usize].league == l).collect();
        beste.sort_by_key(|&p| std::cmp::Reverse(c.world.players[p].goals));
        for &p in beste.iter().take(5) { println!("{} {}", c.world.players[p].name, c.world.players[p].goals); } // roh
        println!("Tag {} · nicht übernommen {}: {:?}", crate::date::long(c.world.season, c.world.day), offen.len(), offen.iter().take(30).collect::<Vec<_>>()); // roh
        assert!(c.world.day > 100);
    }

    /// The names of the sources that are no words of the world's name lead to their club.
    #[test]
    fn namen_der_quellen_finden_ihren_verein() {
        let w = crate::world::testwelt(7);
        for (land, name, ziel) in [("Frankreich", "Lyon", "Olympique Lyonnais"), ("Frankreich", "Rennes", "Stade Rennais FC"), ("Frankreich", "Brest", "Stade Brestois"), ("Belgien", "Union SG", "Union Saint Gilloise"), ("Türkei", "Amedspor", "Amed SK"), ("Portugal", "Vitória de Guimarães", "Vitória Sport Clube"), ("Spanien", "Deportivo", "Deportivo La Coruña"), ("Italien", "Internazionale", "Inter Milan")] { // roh
            let n = verein_nr(&w, &Quellen::default(), land, 1, name);
            assert_eq!(n.and_then(|n| w.clubs.iter().find(|c| c.id == n)).map(|c| c.name.as_str()), Some(ziel), "{name}");
            assert_eq!(verein_nr(&w, &Quellen::default(), "Norwegen", 1, name), None, "never a club of another country"); // roh
        }
        // (the second team is not the first: it pulled Real Sociedad down into the second tier)
        let n = verein_nr(&w, &Quellen::default(), "Spanien", 2, "Real Sociedad II"); // roh
        assert_eq!(n.and_then(|n| w.clubs.iter().find(|c| c.id == n)).map(|c| c.name.as_str()), Some("Sociedad B")); // roh
    }
    /// A league with far too few results shows no half table in the preview: it says that CalcioM plays the league.
    #[test]
    fn halbe_liga_ohne_falsche_tabelle() {
        let w = crate::world::testwelt(7);
        let c = Career::new(w.clone(), 0, "T"); // roh
        let l = w.leagues.iter().position(|l| l.land == "Türkei" && l.stufe == 1).unwrap(); // roh
        let tag = 140;
        let faellig = w.leagues[l].fixtures.iter().filter(|f| f.day <= tag).count();
        for (n, geht) in [(faellig / 3, false), (faellig, true)] {
            let mut st = stand_mit(&c, l, n, tag);
            st.ligen[0].voll = false;
            assert_eq!(lage(&w, &st, w.leagues[l].teams[0]).is_ok(), geht);
            assert_eq!(vorschau(&w, &st, w.leagues[l].teams[0]).contains(&eigene_liga(&w, &st, w.clubs[w.leagues[l].teams[0]].id).err().unwrap_or("\0".into())), !geht);
        }
    }
    /// The pack's table where its single results are incomplete: the career has exactly that table, no pairing twice,
    /// and every club plays its full number of matches. A pack without tables reads as before.
    #[test]
    fn tabelle_des_pakets_fuellt_luecken() {
        let w = crate::world::testwelt(7);
        for (land, ergebnisse) in [("Türkei", true), ("Schottland", false)] { // roh
            let l = w.leagues.iter().position(|l| l.land == land && l.stufe == 1).unwrap();
            // the first 15 rounds played 2:1 at home, every third result known (the first one wrong), one club with a match in hand
            let t = w.leagues[l].teams.clone();
            let mut fx = w.leagues[l].fixtures.clone();
            fx.sort_by_key(|f| f.day);
            fx.truncate(15 * t.len() / 2 - 1);
            let tag = w.leagues[l].fixtures.iter().map(|f| f.day).nth(17 * t.len() / 2).unwrap(); // CalcioM's list is two rounds ahead
            let mut z: HashMap<usize, [i32; 7]> = t.iter().map(|&k| (k, [0; 7])).collect();
            for f in &fx { for (k, x) in [(f.h, [1, 1, 0, 0, 2, 1, 3]), (f.a, [1, 0, 0, 1, 1, 2, 0])] { for i in 0..7 { z.get_mut(&k).unwrap()[i] += x[i]; } } }
            let name = |k: usize| w.clubs[k].name.clone();
            let spiele: Vec<_> = fx.iter().step_by(3).filter(|_| ergebnisse).enumerate().map(|(i, f)| serde_json::json!([name(f.h), name(f.a), if i == 0 { 1 } else { 2 }, 1, null])).collect();
            let vereine: Vec<_> = t.iter().map(|k| { let z = z[k]; serde_json::json!([name(*k), z[0], z[1], z[2], z[3], z[4], z[5], z[6]]) }).collect();
            let abzug = serde_json::json!([[name(t[0]), -3]]);
            let mut d = serde_json::json!({"saison": 2026, "quelle": "W", "ligen": [{"land": land, "stufe": 1, "artikel": "x", "spiele": spiele, "abzug": abzug}], "tabellen": [{"land": land, "stufe": 1, "artikel": "x", "vereine": vereine, "abzug": abzug}]}); // roh
            let mut st = Saisonstand { stand: tag - 1, ..Default::default() };
            paket(&w, &Quellen::default(), 0, &mut st, &d.to_string());
            assert_eq!(st.ligen.len(), 1);
            assert_eq!(spielzahl(&st.ligen[0]), fx.len());
            assert_eq!(st.ligen[0].spiele.len() > spiele.len() / 2, ergebnisse, "one wrong result does not cost the others");
            let platz: HashMap<u32, i32> = lage(&w, &st, t[1]).unwrap().tabelle.iter().map(|x| (x.0, x.1)).collect();
            let mut c = Career::new(w.clone(), t[1], "T"); // roh
            anwenden(&mut c, &st, &[], false);
            let lg = &c.world.leagues[l];
            for r in c.world.table(l) {
                let (z, minus) = (z[&r.club], if r.club == t[0] { 3 } else { 0 });
                assert_eq!([r.p as i32, r.w as i32, r.d as i32, r.l as i32, r.gf, r.ga, r.pts], [z[0], z[1], z[2], z[3], z[4], z[5], z[6] - minus]);
                assert_eq!(platz[&c.world.clubs[r.club].id], z[6] - minus, "the preview shows the same");
                let ganz = |fx: &[crate::world::Fixture], offen: bool| fx.iter().filter(|f| (!offen || f.hg < 0) && (f.h == r.club || f.a == r.club)).count();
                assert_eq!(r.p as usize + ganz(&lg.fixtures, true), ganz(&w.leagues[l].fixtures, false), "{land}: {}", c.world.clubs[r.club].name);
            }
            assert!(lg.fixtures.iter().all(|f| f.hg >= 0 || f.day >= tag));
            for f in &lg.fixtures { let n = |x: &[crate::world::Fixture]| x.iter().filter(|g| g.h == f.h && g.a == f.a).count(); assert!(n(&lg.fixtures) <= n(&w.leagues[l].fixtures), "a pairing twice"); }
            // an older pack
            d.as_object_mut().unwrap().remove("tabellen"); // roh
            let mut st = Saisonstand::default();
            paket(&w, &Quellen::default(), 0, &mut st, &d.to_string());
            assert!(st.ligen.iter().all(|l| l.tabelle.is_empty()));
        }
    }
    /// A month read before its end is read again after it (its last matches are missing in the cached answer).
    #[test]
    fn monat_vor_seinem_ende_gelesen_gilt_nicht() {
        let tag = |m, d| crate::mlimport::saisontag(0, (if m > 6 { 2026 } else { 2027 }, m, d)).unwrap();
        assert_eq!(monate_bis(0, tag(12, 22)).last(), Some(&(2026, 12, 3)), "running: three hours");
        let m = monate_bis(0, tag(1, 5));
        assert_eq!(m[5], (2026, 12, 4 * 24), "only read since 1 January");
        assert_eq!(m[0], (2026, 7, 24 * 30));
    }

    /// How complete each league of a live start is, with the packs and the network (CALCIOM_ERWEITERT: ESPN and
    /// Sofascore too): source, results, matches per club, taken over or played by CalcioM, matches moved past the start.
    /// `CALCIOM_KARRIEREN=$(mktemp -d) CALCIOM_MODS=<mods> cargo test --release tabellen_pruefen -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn tabellen_pruefen() {
        let w = match std::env::var("CALCIOM_WELT") { Ok(d) => World::from_pesdb(std::path::Path::new(&d), 7).unwrap(), Err(_) => crate::world::testwelt(7) }; // roh
        let own = w.clubs.iter().position(|c| c.name.contains("Manchester United")).unwrap_or(0); // roh
        let st = holen(&w, own, std::env::var("CALCIOM_ERWEITERT").is_ok(), &|_| {}).expect("reading"); // roh
        let faellig: HashMap<(String, u8), usize> = w.leagues.iter().filter(|l| !l.ohne_spiele()).map(|l| ((l.land.clone(), l.stufe), l.fixtures.iter().filter(|f| f.day <= st.stand).count())).collect();
        let mut c = Career::new(w, own, "T"); // roh
        anwenden(&mut c, &st, &[], false);
        let spanne = |n: &HashMap<usize, u32>| format!("{}-{}", n.values().min().unwrap_or(&0), n.values().max().unwrap_or(&0)); // roh
        for q in st.quellen.iter().chain(&st.offen) { println!("  {q}"); } // roh
        for l in &c.world.leagues {
            let Some(s) = st.ligen.iter().find(|s| s.land == l.land && s.stufe == l.stufe && !l.ohne_spiele()) else { continue };
            let nr = |k: usize| c.world.clubs[k].id;
            let (mut echt, mut danach) = (HashMap::new(), HashMap::new());
            for x in s.spiele.iter().filter(|x| x.tore.is_some()) { for v in [x.h, x.a] { *echt.entry(v as usize).or_default() += 1; } }
            for f in l.fixtures.iter().filter(|f| f.hg >= 0) { for v in [f.h, f.a] { *danach.entry(v).or_default() += 1; } }
            let n = s.spiele.iter().filter(|x| x.tore.is_some()).count();
            let drin = l.fixtures.iter().filter(|f| f.hg >= 0 && s.spiele.iter().any(|x| x.h == nr(f.h) && x.a == nr(f.a) && x.tore == Some((f.hg as u8, f.ag as u8)))).count();
            let gespielt = l.fixtures.iter().filter(|f| f.hg >= 0).count();
            println!("TABELLE {} {} | {} | echt {n}, je Verein {} ({} von {}) | {} | nach dem Start gespielt {gespielt}, je Verein {}, davon echt {drin}, verlegt {}", l.land, l.stufe, s.quelle, spanne(&echt), echt.len(), l.teams.len(),
                if !s.tabelle.is_empty() { "nur Tabelle" } else if drin == gespielt { "übernommen" } else { "simuliert" }, spanne(&danach), if s.tabelle.is_empty() { faellig[&(l.land.clone(), l.stufe)].saturating_sub(gespielt) } else { 0 }); // roh
            // the career's table and each club's matches to the season's end (before a split)
            let ganz: Vec<u32> = c.world.table(c.world.leagues.iter().position(|x| std::ptr::eq(x, l)).unwrap()).iter().map(|r| {
                if !s.tabelle.is_empty() { println!("    STAND {} {}|{}|{}|{}|{}|{}|{}|{}|{}", l.land, l.stufe, c.world.clubs[r.club].name, r.p, r.w, r.d, r.l, r.gf, r.ga, r.pts); } // roh
                r.p + l.fixtures.iter().filter(|f| f.hg < 0 && (f.h == r.club || f.a == r.club)).count() as u32
            }).collect();
            println!("    Spiele bis Saisonende je Verein {}-{}, ohne Termin in der Zukunft {}", ganz.iter().min().unwrap(), ganz.iter().max().unwrap(), l.fixtures.iter().filter(|f| f.hg < 0 && f.day <= st.stand).count()); // roh
            // clubs of the world's league the source did not name: a name that is not matched
            let ohne: Vec<&str> = l.teams.iter().filter(|&&k| s.tabelle.is_empty() && !echt.contains_key(&(nr(k) as usize))).map(|&k| c.world.clubs[k].name.as_str()).collect();
            if !ohne.is_empty() { println!("    ohne echtes Spiel: {}", ohne.join(", ")); } // roh
        }
    }

    /// Which club each live league takes over, in the world given (read only) or the built-in one, with the network:
    /// `CALCIOM_MODS=<mods> CALCIOM_WELT=<pesdb folder> cargo test --release zuordnung_pruefen -- --ignored --nocapture`.
    /// Fails when a league would get a club of another country or more than one tier away.
    #[test]
    #[ignore]
    fn zuordnung_pruefen() {
        let w = match std::env::var("CALCIOM_WELT") { Ok(d) => World::from_pesdb(std::path::Path::new(&d), 7).unwrap(), Err(_) => crate::world::testwelt(7) }; // roh
        let own = w.clubs.iter().position(|c| c.name.contains("Manchester United")).unwrap_or(0); // roh
        let st = holen_mit(&w, own, std::env::var("CALCIOM_ERWEITERT").is_ok(), std::env::var("CALCIOM_WECHSEL").is_ok(), &|m| eprintln!("{m}")).expect("reading"); // roh
        let ix: HashMap<u32, usize> = w.clubs.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
        for q in &st.quellen { println!("{q}"); }
        let px: HashMap<u32, usize> = w.players.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        for (p, v, n, _) in st.wechsel.iter().take(60) { println!("Wechsel {}: {} -> {}", w.players[px[p]].name, w.clubs[ix[v]].name, w.clubs[ix[n]].name); } // roh
        println!("Wechsel {} · neu {}", st.wechsel.len(), st.neu.len()); // roh
        for o in &st.offen { println!("  offen: {o}"); } // roh
        for l in &st.ligen {
            let mut v: Vec<usize> = l.spiele.iter().flat_map(|s| [s.h, s.a]).filter_map(|n| ix.get(&n).copied()).collect::<HashSet<_>>().into_iter().collect();
            v.sort();
            let welt = w.leagues.iter().find(|x| x.land == l.land && x.stufe == l.stufe && !x.ohne_spiele()).map_or(0, |x| x.teams.len());
            println!("{} {} ({} Vereine, Welt {}): {}", l.land, l.stufe, v.len(), welt, v.iter().map(|&c| w.clubs[c].name.as_str()).collect::<Vec<_>>().join(", ")); // roh
            for &c in &v {
                let lg = &w.leagues[w.clubs[c].league];
                assert!(lg.land == l.land && lg.stufe.abs_diff(l.stufe) <= 1, "{} ({} {}) in {} {}", w.clubs[c].name, lg.land, lg.stufe, l.land, l.stufe);
            }
        }
        let tor: usize = st.spieler.iter().filter(|z| z.tore.is_some()).count();
        println!("Torjäger-Einträge {tor}"); // roh
        // the cups: placed clubs per source, and what the career takes over
        for p in &st.pokale { println!("Pokal {} {} {}: {} Spiele mit Weltvereinen, ohne: {}", p.quelle, p.art, p.land, p.spiele.len(), p.fehlt.join(", ")); } // roh
        let mut c = Career::new(w, own, "Test".into()); // roh
        let ix: HashMap<u32, usize> = c.world.clubs.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
        let mut offen = vec![];
        pokale_anwenden(&mut c, &st, &ix, st.stand + 1, &mut offen);
        for o in &offen { println!("  {o}"); } // roh
        for cup in c.world.cups.iter().filter(|x| (1..=3).contains(&x.kind)) { println!("{}: {}", cup.name, cup.teams.iter().map(|&t| format!("{} ({})", c.world.clubs[t].name, c.world.leagues[c.world.clubs[t].league].land)).collect::<Vec<_>>().join(", ")); } // roh
        if st.echte_wechsel {
            // the real transfers as the start makes them (Career::new takes SoFIFA over outside the tests only)
            let mut c = Career::new(World::from_pesdb(std::path::Path::new(&std::env::var("CALCIOM_WELT").unwrap()), 7).unwrap(), own, "Test".into()); // roh
            if let Some((q, r)) = crate::sofifa::laden_aus(&crate::sofifa::ordner()) { c.world.sofifa_uebernehmen(&q, &r); }
            let vor = c.world.players.len();
            for o in anwenden(&mut c, &st, &[], false).iter().filter(|o| !o.contains("League")) { println!("  {o}"); } // roh
            for cup in c.world.cups.iter().filter(|x| x.kind == 0 && x.lauf.is_some()) {
                let (g, o) = (cup.fx.iter().filter(|x| x.f.hg >= 0).count(), cup.fx.iter().filter(|x| x.f.hg < 0).count());
                let n = |t: usize| c.world.club(t).name.clone();
                let naechste: Vec<String> = cup.fx.iter().filter(|x| x.f.hg < 0).take(6).map(|x| format!("{}-{} T{}", n(x.f.h), n(x.f.a), x.f.day)).collect(); // roh
                let ci = c.world.cups.iter().position(|x| std::ptr::eq(x, cup)).unwrap_or(0);
                let tore: u32 = c.world.players.iter().flat_map(|p| p.profil.ligen.iter()).filter(|x| x.l as usize == 1000 + ci).map(|x| x.goals as u32).sum();
                let gelb = c.world.players.iter().filter(|p| p.profil.gelbe.iter().any(|g| g.0 == c.world.sperr_key(crate::game::Wo::Pokal(ci)))).count();
                let echt: i32 = cup.fx.iter().filter(|x| x.f.hg >= 0).map(|x| (x.f.hg + x.f.ag) as i32).sum();
                println!("POKAL {} {}: Stufe {} gespielt {g} offen {o} Runde {} Tore {tore}/{echt} Gelb {gelb} | {}", cup.country, cup.name, cup.stage, cup.lauf.as_ref().unwrap().runde, naechste.join(", ")); // roh
            }
            let leihen: Vec<String> = c.world.players.iter().filter(|p| p.leihe.as_ref().is_some_and(|l| l.beginn == c.abs())).take(25).map(|p| format!("{} {} <- {}", p.name, c.world.clubs[p.team as usize].name, c.world.clubs[p.leihe.as_ref().unwrap().von].name)).collect(); // roh
            println!("Leihen: {}", leihen.join(" | ")); // roh
            println!("Neu {} · mit Werten {} · geschätzt {}", c.world.players.len() - vor, st.neu.iter().filter(|n| n.werte.is_some()).count(), c.world.players[vor..].iter().filter(|p| p.profil.live_geschaetzt).count()); // roh
            for p in c.world.players[vor..].iter().take(12) { println!("  neu {} {} {} ovr {:.0} {}", p.name, p.pos, p.age, p.ovr, c.world.clubs[p.team as usize].name); } // roh
            // the match reports: the own league at once, the others in the background
            let zeige = |c: &Career| {
                let n = c.world.players.iter().filter(|p| p.profil.live_noten).count();
                let b = c.world.berichte.iter().filter(|b| b.echt && !b.noten.is_empty()).count();
                let v = c.world.berichte.iter().filter(|b| b.echt).flat_map(|b| b.ev.iter()).filter(|e| e.kind == 0 && e.pid2.is_some()).count();
                println!("BERICHTE Spieler mit Noten {n} · Berichte mit Noten {b} · Tore mit Vorlage {v} · offen {:?}", c.live_nachladen); // roh
            };
            zeige(&c);
            if let Some(b) = c.world.berichte.iter().find(|b| b.echt && !b.noten.is_empty() && (b.h == own || b.a == own)) {
                let mut n = b.noten.clone();
                n.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
                println!("  {} {}:{} {} | {}", c.world.clubs[b.h].name, b.hg, b.ag, c.world.clubs[b.a].name, n.iter().take(8).map(|(p, x)| format!("{} {x:.1}", c.world.players[*p].name)).collect::<Vec<_>>().join(", ")); // roh
            }
            if std::env::var("CALCIOM_NACHLADEN").is_ok() {
                let t0 = std::time::Instant::now();
                while !c.live_nachladen.is_empty() && t0.elapsed().as_secs() < 1800 { nachladen_tick(&mut c); std::thread::sleep(std::time::Duration::from_secs(2)); }
                println!("nachgeladen in {} s", t0.elapsed().as_secs()); // roh
                zeige(&c);
            }
        }
    }

    #[test]
    fn form_aus_noten() {
        assert_eq!(form_pfeil(&[8.0, 8.0, 7.9, 8.1, 8.0], 7.0), 5.0);
        assert_eq!(form_pfeil(&[6.0, 6.2], 7.0), -5.0);
        assert_eq!(form_pfeil(&[7.0, 7.1], 7.0), 0.0);
        assert_eq!(form_pfeil(&[], 7.0), 0.0);
    }

    #[test]
    fn paket_liest_wikipedia_stand() {
        let w = crate::world::testwelt(7);
        let mut st = Saisonstand::default();
        // the league's clubs by their world names, one more the world does not know: above the 80 per cent
        let es = w.leagues.iter().position(|l| l.land == "Spanien" && l.stufe == 1).unwrap(); // roh
        let n: Vec<String> = w.leagues[es].teams.iter().map(|&t| format!("{:?}", w.clubs[t].name)).collect();
        let paare: Vec<String> = n.chunks(2).map(|p| format!("[{},{},2,1,null]", p[0], p[1])).chain([format!("[\"Kein Verein\",{},0,0,null]", n[0])]).collect(); // roh
        let text = format!(r#"{{"saison":2026,"stand":"2026-12-20","quelle":"Wikipedia","ligen":[{{"land":"Spanien","stufe":1,"artikel":"2026–27 La Liga","spiele":[{}],"abzug":[],"torjaeger":[["Barcelona","Raphinha",24]],"vorlagen":[]}}]}}"#, paare.join(",")); // roh
        let bis = paket(&w, &Quellen::default(), 0, &mut st, &text);
        assert_eq!(bis, crate::mlimport::saisontag(0, (2026, 12, 20)));
        assert_eq!(st.ligen.len(), 1, "{:?}", st.offen);
        assert_eq!(st.ligen[0].spiele.len(), n.len() / 2, "a club the world does not have is left out");
        assert_eq!(st.spieler[0].tore, Some(24));
        // a league with too few clubs placed is not taken over
        let mut st = Saisonstand::default();
        let text = r#"{"saison":2026,"quelle":"W","ligen":[{"land":"Spanien","stufe":1,"artikel":"x","spiele":[["Kein A","Kein B",1,0,null],["Kein C","Real Madrid",0,0,null]]}]}"#; // roh
        paket(&w, &Quellen::default(), 0, &mut st, text);
        assert!(st.ligen.is_empty() && !st.offen.is_empty());
    }

    /// A real move agreed for the winter window: read off the transfer page (loans and returns left out), found in the
    /// world by name, age and nationality, kept as a pre-contract and carried out on 1 January with its fee.
    #[test]
    fn spieler_der_zweiten_mannschaft_wird_gefunden_nicht_doppelt_angelegt() {
        let mut w = crate::world::testwelt(2);
        let k = 0;
        let (land, liga) = (w.leagues[w.clubs[k].league].land.clone(), w.clubs[k].league);
        // a club of the same league becomes k's second team, one of another country holds a namesake
        let z = w.leagues[liga].teams.iter().copied().find(|&t| t != k).unwrap();
        w.clubs[z].name = format!("{} II", w.clubs[k].name); // roh
        let fremd = w.clubs.iter().position(|c| w.leagues[c.league].land != land && !c.squad.is_empty()).unwrap();
        let (p, namensvetter) = (w.clubs[z].squad[0], w.clubs[fremd].squad[0]);
        for (q, n) in [(p, "Santos Daiber"), (namensvetter, "Paulo Daiber")] { w.players[q].name = n.into(); w.players[q].age = 18; w.players[q].pos = "CMF".into(); } // roh
        w.players[namensvetter].nat = w.players[p].nat;
        let nat = crate::nationen::englisch(&crate::nationen::name(&w, w.players[p].nat));
        let lg = OldbLiga { land: land.clone(), ..Default::default() };
        let fam = familien(&w);
        assert_eq!(fam[z], k, "the II side belongs to the club");
        let mut nn: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, pl) in w.players.iter().enumerate().filter(|x| x.1.team >= 0) { let n = woerter(&pl.name); for x in if n.len() > 1 { &n[1..] } else { &n[..] } { nn.entry(x.clone()).or_default().push(i); } }
        // ESPN: "David Daiber", first names "David Michael", surname "Santos Daiber", 19
        let quelle: Vec<String> = ["David Daiber", "David Michael", "Santos Daiber"].iter().flat_map(|x| woerter(x)).collect(); // roh
        assert_eq!(spieler_welt(&w, &fam, &nn, k, &lg, &quelle, Some(19), Some(&nat), Some("M")), Some(p), "the club's own II side first");
        // without age and nationality nobody outside the club's family is taken
        w.players[p].team = fremd as i32;
        assert_eq!(spieler_welt(&w, &fam, &nn, k, &lg, &quelle, None, None, Some("M")), None);
        // a free agent of the world (Daniel Carvajal, free in the Megapack; "Dani Carvajal" at Real Madrid): his
        // surname, age and nationality find him
        let frei = w.clubs[fremd].squad[1];
        w.players[frei].team = -1;
        w.players[frei].name = "Daniel Carvajal".into(); // roh
        w.players[frei].age = 33;
        w.players[frei].pos = "RB".into(); // roh
        let nat = crate::nationen::englisch(&crate::nationen::name(&w, w.players[frei].nat));
        nn.entry("carvajal".into()).or_default().push(frei); // roh
        let quelle = woerter("Dani Carvajal"); // roh
        assert_eq!(spieler_welt(&w, &fam, &nn, k, &lg, &quelle, Some(34), Some(&nat), Some("D")), Some(frei));
        assert_eq!(spieler_welt(&w, &fam, &nn, k, &lg, &quelle, Some(34), None, Some("D")), None, "not without the nationality");
    }
    #[test]
    fn rueckennummern_einmal_im_kader_die_echte_gewinnt() {
        let w = crate::world::testwelt(2);
        let mut c = Career::new(w, 0, "Max Muster".into());
        let k = c.own;
        let erste: Vec<usize> = c.world.clubs[k].squad.iter().copied().filter(|&p| c.world.players[p].youth == 0).collect();
        let (a, b) = (erste[0], erste[1]);
        for &p in &erste[..3] { c.world.players[p].no = 7; }
        // a keeper of the real squad without a birth date anywhere (Podar-Stiube, 16): an academy age, not 24
        let neu_spieler = Neu { verein: c.world.clubs[k].id, name: "David Podar-Stiube".into(), pos: "G".into(), ..Default::default() }; // roh
        let laender = crate::nationen::nummern(&c.world);
        spieler_anlegen(&mut c, k, &neu_spieler, &laender);
        let neu = c.world.players.len() - 1;
        assert_eq!(c.world.players[neu].age, 18);
        c.world.players[neu].no = 7;
        let erste: Vec<usize> = erste.into_iter().chain([neu]).collect();
        let st = Saisonstand { nummern: vec![Nummer { verein: c.world.clubs[k].id, pid: Some(c.world.players[b].id), name: String::new(), nr: 7 },
            Nummer { verein: c.world.clubs[k].id, pid: None, name: "David Podar-Stiube".into(), nr: 38 }], ..Default::default() }; // roh
        let px: HashMap<u32, usize> = c.world.players.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        nummern_vergeben(&mut c, k, &st, &px);
        assert_eq!(c.world.players[b].no, 7, "the real holder keeps it");
        assert_ne!(c.world.players[a].no, 7);
        assert_eq!(c.world.players[neu].no, 38, "the new player's real number");
        let mut nr: Vec<u8> = erste.iter().map(|&p| c.world.players[p].no).collect();
        let n = nr.len();
        nr.sort();
        nr.dedup();
        assert_eq!(nr.len(), n, "no number twice");
        assert!(!nr.contains(&0));
    }
    /// The squads of five big clubs and Getafe (Dani Carvajal, a free agent in the Megapack) against ESPN (Megapack, CALCIOM_WELT; cached answers in CALCIOM_KARRIEREN):
    /// who is created, who moves up, and no shirt number twice afterwards.
    #[test] #[ignore]
    fn abgleich_zaehlen() {
        let w = World::from_pesdb(std::path::Path::new(&std::env::var("CALCIOM_WELT").unwrap()), 7).unwrap();
        let q = quellen().unwrap();
        let klubs = ["Bayern München", "Borussia Dortmund", "Real Madrid CF", "FC Barcelona", "Manchester United", "Getafe"]; // roh
        let own = w.clubs.iter().position(|c| c.name == klubs[0]).unwrap();
        let mut st = Saisonstand { saison: w.season, ..Default::default() };
        kader_espn(&w, &q, own, &mut st, &|_| {});
        let mut c = Career::new(w, own, "Max Muster".into()); // roh
        let ix: HashMap<u32, usize> = c.world.clubs.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
        let px: HashMap<u32, usize> = c.world.players.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        for &(pid, von, nach, _) in &st.wechsel {
            let (Some(&p), Some(&n)) = (px.get(&pid), ix.get(&nach)) else { continue };
            if von == FREI { c.world.players[p].team = n as i32; c.world.clubs[n].squad.push(p); } else if let Some(&v) = ix.get(&von) { c.world.umziehen(p, v, n); }
        }
        let laender = crate::nationen::nummern(&c.world);
        for n in &st.neu { if let Some(&k) = ix.get(&n.verein) { spieler_anlegen(&mut c, k, n, &laender); } }
        for name in klubs {
            let k = c.world.clubs.iter().position(|x| x.name == name).or_else(|| c.world.clubs.iter().position(|x| x.name.contains(name))).unwrap();
            let name = c.world.clubs[k].name.clone();
            let id = c.world.clubs[k].id;
            nummern_vergeben(&mut c, k, &st, &px);
            let neu: Vec<String> = st.neu.iter().filter(|n| n.verein == id).map(|n| format!("{} ({:?}, {})", n.name, n.alter, n.pos)).collect(); // roh
            let hoch: Vec<String> = st.wechsel.iter().filter(|x| x.2 == id).map(|x| format!("{}{}", c.world.players[px[&x.0]].name, if x.1 == FREI { " (frei)" } else { "" })).collect(); // roh
            println!("ABGLEICH {name}: neu {} · hochgezogen/geholt {}\n  neu: {}\n  geholt: {}", neu.len(), hoch.len(), neu.join("; "), hoch.join("; ")); // roh
            let mut nr: Vec<u8> = c.world.clubs[k].squad.iter().filter(|&&p| c.world.players[p].youth == 0).map(|&p| c.world.players[p].no).collect();
            let n = nr.len();
            nr.sort();
            nr.dedup();
            assert_eq!(nr.len(), n, "{name}: a shirt number twice");
        }
    }
    #[test]
    fn alter_aus_der_transfermarkt_suche() {
        let mut w = crate::world::testwelt(2);
        let k = 0;
        let p = w.clubs[k].squad[0];
        w.players[p].name = "David Podar-Stiube".into(); // roh
        w.players[p].age = 18;
        let zeile = |n: &str, verein: &str, alter: u8| format!(r#"<tr class="odd"><td><table class="inline-table"><tr><td class="hauptlink"><a title="{n}" href="/x/profil/spieler/1">{n}</a></td></tr><tr><td><a title="{verein} " href="/v">{verein}</a></td></tr></table></td><td class="zentriert">GK</td><td class="zentriert"><a title="{verein}" href="/v"></a></td><td class="zentriert">{alter}</td><td class="zentriert"><img title="Germany" class="flaggenrahmen" /><br /><img title="Romania" class="flaggenrahmen" /></td></tr>"#); // roh
        let verein = format!("{} U19", w.clubs[k].name); // roh
        let html = format!("<table>{}{}</table>", zeile("David Podar-Stiube", &verein, 16), zeile("David Podar", "Anderswo", 30)); // roh
        let z = tm_suche(&html);
        assert_eq!(z.len(), 2);
        assert_eq!((z[0].1.as_str(), z[0].2, z[0].3.clone()), (verein.as_str(), Some(16), vec!["Germany".to_string(), "Romania".to_string()])); // roh
        assert_eq!(tm_treffer(&w, p, k, &z).map(|t| t.2), Some(Some(16)), "the same name word for word");
        assert!(tm_suche_url(&Quellen::default(), "Òscar Gistau").ends_with("query=%C3%92scar+Gistau")); // roh
    }
    #[test]
    fn openligadb_live_vor_dem_paket() {
        let mut st = Saisonstand::default();
        assert_eq!(oldb_spiele(&mut st, "bl1", Ok(br#"[{"matchIsFinished": true}]"#.to_vec())).map(|a| a.len()), Some(1)); // roh
        assert!(!st.offline && st.quellen.is_empty(), "a live answer is no offline start");
    }
    #[test]
    fn kuenftiger_wechsel_zum_ersten_januar() {
        let w = crate::world::testwelt(2);
        let mut c = Career::new(w, 0, "Max Muster".into());
        let andere = c.world.leagues[c.league()].teams.iter().copied().find(|&t| t != c.own).unwrap();
        let p = c.world.clubs[andere].squad[0];
        let (name, alter, nat) = (c.world.players[p].name.clone(), c.world.players[p].age, crate::nationen::englisch(&crate::nationen::name(&c.world, c.world.players[p].nat)));
        let zeile = |n: &str, gebuehr: &str| format!(r#"<tr><td><div class="di nowrap"><span><a title="{n}" href="/x/profil/spieler/1">{n}</a></span></div></td><td class="zentriert alter-transfer-cell">{alter}</td><td class="zentriert nat-transfer-cell"><img title="{nat}" /></td><td class="kurzpos-transfer-cell zentriert">CF</td><td class="no-border-links verein-flagge-transfer-cell"><img title="Land" /> <a title="Irgendwo FC" href="/y">Irgendwo</a></td><td class="rechts "><a href="/z">{gebuehr}</a></td></tr>"#); // roh
        let html = format!(r#"<h2 class="content-box-headline" id="to-1"><a title="Neuer Verein" href="/v">Neuer Verein</a></h2><table><thead></thead><tbody>{}{}{}{}</tbody><div>Average age of arrivals: 22.5</div></table><table><tbody>{}</tbody></table>"#, // roh
            zeile("Leih Spieler", "loan transfer"), zeile(&name, "€12.50M"), zeile("Zurueck Spieler", "End of loan<br /><i>01/01/2027</i>"), zeile("Ohne Spieler", "-"), zeile("Abgang Spieler", "€1.00M")); // roh
        let v = tm_zugaenge(&html);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].0, "Neuer Verein"); // roh
        assert_eq!(v[0].1.len(), 2, "loans, returns and departures left out");
        assert_eq!(v[0].1[1].ablose, 0.0, "the table's foot is no fee");
        let k = &v[0].1[0];
        assert_eq!((k.name.as_str(), k.alter, k.ablose, k.von.as_str()), (name.as_str(), alter, 12_500_000.0, "Irgendwo FC")); // roh
        assert_eq!(geldbetrag("€850K"), 850_000.0);
        // the move: to the own club in the winter window
        let st = Saisonstand { kuenftig: vec![Kuenftig { nach: c.world.clubs[c.own].id, winter: true, ..k.clone() }], ..Default::default() };
        let ix: HashMap<u32, usize> = c.world.clubs.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
        let mut offen = vec![];
        assert_eq!(kuenftige_anwenden(&mut c, &st, &ix, &mut offen), vec![(p, andere, c.own, true)], "{offen:?}");
        let kasse = c.world.clubs[c.own].balance;
        c.world.day = crate::termine::AB_TAG - 1;
        c.vorvertraege_faellig();
        assert_eq!(c.world.players[p].team, andere as i32, "not before 1 January");
        c.world.day = crate::termine::AB_TAG;
        c.vorvertraege_faellig();
        assert_eq!(c.world.players[p].team, c.own as i32);
        assert!(c.world.clubs[c.own].balance < kasse, "the fee is paid");
    }

    /// An ESPN match report: who played how long, his figures, who set up the goal; the grades worked out from them
    /// land in the real match's report, the assist on its goal, the games, assists, grades and form on the players.
    #[test]
    fn spielbericht_einsaetze_und_berechnete_noten() {
        let w = crate::world::testwelt(2);
        let mut c = Career::new(w, 0, "Max Muster".into());
        let (h, a) = (c.own, c.world.leagues[c.league()].teams.iter().copied().find(|&t| t != c.own).unwrap());
        let (hid, aid) = (c.world.clubs[h].id, c.world.clubs[a].id);
        let tor = c.world.clubs[h].squad[1];
        let vor = c.world.clubs[h].squad[2];
        let (tn, vn) = (c.world.players[tor].name.clone(), c.world.players[vor].name.clone());
        let stat = |n: &str, v: u8| serde_json::json!({ "name": n, "value": v as f64 }); // roh
        let v = serde_json::json!({ // roh
            "rosters": [
                { "homeAway": "home", "team": { "id": "1" }, "roster": [ // roh
                    { "starter": true, "athlete": { "displayName": tn }, "position": { "abbreviation": "F" }, "stats": [stat("totalGoals", 2), stat("shotsOnTarget", 3)], // roh
                      "subbedOut": true, "plays": [{ "clock": { "displayValue": "80'" }, "substitution": true }] }, // roh
                    { "starter": false, "subbedIn": true, "athlete": { "displayName": vn }, "position": { "abbreviation": "SUB" }, "stats": [stat("goalAssists", 1)], // roh
                      "plays": [{ "clock": { "displayValue": "46'" }, "substitution": true }] }, // roh
                    { "starter": false, "athlete": { "displayName": "Bank Sitzer" }, "stats": [] } ] }, // roh
                { "homeAway": "away", "team": { "id": "2" }, "roster": [] } ], // roh
            "keyEvents": [ { "scoringPlay": true, "team": { "id": "1" }, "clock": { "displayValue": "60'" }, "participants": [ { "athlete": { "displayName": tn } }, { "athlete": { "displayName": vn } } ] } ] // roh
        });
        let (einsatz, vorlagen) = espn_bericht_lesen(&v, hid, aid);
        assert_eq!(einsatz.len(), 2, "the bench player did not play");
        assert_eq!((einsatz[0].von, einsatz[0].bis, einsatz[0].tore), (0, 80, 2));
        assert_eq!((einsatz[1].von, einsatz[1].bis, einsatz[1].vorlagen), (46, 90, 1));
        assert_eq!(vorlagen, vec![(hid, vn.clone(), 60)]);
        assert!(note_berechnet(&einsatz[0], 2, 0) >= 8.0 && note_berechnet(&einsatz[1], 2, 0) > 6.5 && note_berechnet(&Einsatz { torwart: true, bis: 90, ..Default::default() }, 0, 3) < 5.5);
        // the career: a real report of the match is there (as the start writes it), the lineups come in
        let mut b = crate::world::Spielbericht { season: c.world.season, day: 30, h, a, hg: 2, ag: 0, echt: true, ..Default::default() };
        b.ev.push(crate::world::MatchEvent { min: 60, side: 0, kind: 0, pid: tor, pid2: None });
        c.world.berichte.push(b);
        let (apps, rn) = (c.world.players[tor].apps, c.world.players[tor].rn);
        let liga = LigaStand { spiele: vec![Spiel { tag: Some(30), h: hid, a: aid, tore: Some((2, 0)), einsatz, vorlagen, ..Default::default() }], ..Default::default() };
        let ix: HashMap<u32, usize> = c.world.clubs.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
        einsaetze_anwenden(&mut c, &[liga], &ix, 40);
        let b = c.world.berichte.last().unwrap();
        assert_eq!(b.noten.len(), 2);
        assert_eq!(b.ev[0].pid2, Some(vor));
        let p = &c.world.players[tor];
        assert!(p.apps >= apps.max(1) && p.rn == rn + 1 && p.profil.live_noten && p.ps.einsatz[0] > 0.0);
    }

    /// A national cup rebuilt by the real draw: the played round with its results, scorers and an amateur club the
    /// world lacks, the drawn round after the start, the loser out; CalcioM plays on from there to a winner.
    #[test]
    fn pokal_nach_echter_auslosung() {
        let w = crate::world::testwelt(2);
        let mut c = Career::new(w, 0, "Max Muster".into());
        let ci = c.world.cups.iter().position(|x| x.kind == 0 && x.lauf.is_some()).expect("a national cup with a plan");
        let land = c.world.cups[ci].country.clone();
        let vt: Vec<usize> = c.world.cups[ci].teams.iter().copied().filter(|&t| !c.world.ist_amateur(t) && !c.world.clubs[t].squad.is_empty()).take(3).collect();
        let id = |t: usize| c.world.clubs[t].id;
        let schuetze = c.world.players[c.world.clubs[vt[0]].squad[0]].name.clone();
        let tag = 120;
        let st = Saisonstand { stand: tag - 1, pokale: vec![PokalStand { art: 0, land, quelle: "Test".into(), spiele: vec![ // roh
            PokalSpiel { tag: Some(60), h: id(vt[0]), a: id(vt[1]), tore: Some((2, 1)), runde: 1, schuetzen: vec![(id(vt[0]), schuetze.clone(), 10), (id(vt[0]), schuetze, 70)], ..Default::default() },
            PokalSpiel { tag: Some(60), h: id(vt[2]), a: 0, hn: c.world.clubs[vt[2]].name.clone(), an: "FC Nirgendwo".into(), tore: Some((1, 1)), elfer: Some((2, 4)), runde: 1, ..Default::default() }, // roh
            PokalSpiel { h: id(vt[0]), a: 0, hn: c.world.clubs[vt[0]].name.clone(), an: "FC Nirgendwo".into(), runde: 2, ..Default::default() }, // roh
        ], ..Default::default() }], ..Default::default() };
        let ix: HashMap<u32, usize> = c.world.clubs.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
        let mut offen = vec![];
        pokale_anwenden(&mut c, &st, &ix, tag, &mut offen);
        let cup = &c.world.cups[ci];
        let ama = c.world.amateure.iter().position(|a| a.0.name == "FC Nirgendwo").unwrap_or_else(|| panic!("{offen:?} {:?}", c.world.amateure.iter().map(|a| &a.0.name).collect::<Vec<_>>())) + crate::pokalregeln::AMA; // roh
        assert_eq!(cup.fx.iter().filter(|x| x.f.hg >= 0).count(), 2, "{offen:?}");
        let naechstes = cup.fx.iter().find(|x| x.f.hg < 0).expect("the drawn round");
        assert_eq!((naechstes.f.h, naechstes.f.a), (vt[0], ama));
        assert!(naechstes.f.day > tag && cup.fx.iter().filter(|x| x.f.hg >= 0).all(|x| x.f.day < tag));
        assert!(!cup.fx.iter().any(|x| x.f.hg < 0 && [vt[1], vt[2]].contains(&x.f.h)), "the losers are out");
        c.own = vt[0];
        c.auslosungen_pruefen();
        assert!(!c.auslosungen.iter().any(|x| x.0 == ci), "a round drawn in reality is not drawn again");
        let tore: u16 = c.world.players[c.world.clubs[vt[0]].squad[0]].profil.ligen.iter().filter(|x| x.l as usize == 1000 + ci).map(|x| x.goals).sum();
        assert_eq!(tore, 2);
        crate::mlimport::nachspielen(&mut c, crate::date::SEASON_DAYS - 1, &[]);
        assert!(c.world.cups[ci].winner.is_some(), "CalcioM plays the cup on to a winner");
    }

    /// Fabian 23.12.: a live start on 24 December showed the draw of the Champions League's league phase again. The real
    /// pairings and results stand, no draw is shown for them; what CalcioM draws itself keeps its ceremony.
    #[test]
    fn keine_neue_auslosung_der_ligaphase() {
        for kind in 1..=3u8 {
            // (a) mid-season, the results in; (b) drawn, not a match played yet; (c) the source has no league phase yet
            for (stand, echt) in [(144, true), (30, true), (30, false)] {
                let mut c = Career::new(crate::world::testwelt(3), 0, "Test".into()); // roh
                let ci = c.world.cups.iter().position(|x| x.kind == kind).expect("a European cup");
                if !c.world.cups[ci].fx.iter().any(|x| x.stage < 10) { continue; }
                c.own = c.world.cups[ci].teams[0];
                // another draw than the world's: every club takes the place of the next one in the list
                let teams = c.world.cups[ci].teams.clone();
                let id = |t: usize| c.world.clubs[teams[(teams.iter().position(|&x| x == t).unwrap() + 1) % teams.len()]].id;
                let spiele: Vec<PokalSpiel> = c.world.cups[ci].fx.iter().filter(|x| x.stage < 10).map(|x| PokalSpiel { tag: Some(x.f.day), h: id(x.f.h), a: id(x.f.a), tore: (x.f.day <= stand).then_some((3, 1)), spieltag: x.stage + 1, ..Default::default() }).collect();
                let st = Saisonstand { stand, pokale: if echt { vec![PokalStand { art: kind, quelle: "Test".into(), spiele: spiele.clone(), ..Default::default() }] } else { vec![] }, ..Default::default() }; // roh
                anwenden(&mut c, &st, &[], false);
                if echt {
                    let nr = |t: usize| c.world.clubs[t].id;
                    let phase: Vec<_> = c.world.cups[ci].fx.iter().filter(|x| x.stage < 10).collect();
                    assert_eq!(phase.len(), spiele.len());
                    for x in &spiele {
                        let f = phase.iter().find(|y| nr(y.f.h) == x.h && nr(y.f.a) == x.a).expect("the real pairing");
                        assert_eq!((f.stage + 1, f.f.hg, f.f.ag), (x.spieltag, x.tore.map_or(-1, |t| t.0 as i8), x.tore.map_or(-1, |t| t.1 as i8)));
                    }
                }
                c.auslosungen_pruefen();
                assert_eq!(c.auslosungen.contains(&(ci, 0)), !echt, "kind {kind}, day {stand}, real draw {echt}");
                if !echt || stand < 100 { continue; }
                // the next season draws as always
                c.auslosungen.clear();
                c.world.season += 1;
                c.world.setup_cups(None);
                let ci = c.world.cups.iter().position(|x| x.kind == kind).unwrap();
                if !c.world.cups[ci].fx.iter().any(|x| x.stage < 10) { continue; }
                c.own = c.world.cups[ci].teams[0];
                c.auslosungen_pruefen();
                assert!(c.auslosungen.contains(&(ci, 0)), "kind {kind}: the next season's draw is shown");
            }
        }
    }
    /// The same with the real sources, over the first day (Fabian 23.12.: Bayern, 24 December: the league phase and the
    /// quarter-final of the DFB-Pokal), run like zuordnung_pruefen.
    #[test]
    #[ignore]
    fn erster_tag_ohne_neue_auslosung() {
        let w = match std::env::var("CALCIOM_WELT") { Ok(d) => World::from_pesdb(std::path::Path::new(&d), 7).unwrap(), Err(_) => crate::world::testwelt(7) }; // roh
        let own = w.clubs.iter().position(|c| c.name == "Bayern München").unwrap(); // roh
        let st = holen(&w, own, false, &|_| {}).expect("reading");
        let mut c = Career::new(w, own, "Test".into()); // roh
        anwenden(&mut c, &st, &[], false);
        let von_quelle = c.auslosung_gesehen.clone();
        println!("{} · {von_quelle:?}", crate::date::long(c.world.season, c.world.day)); // roh
        // without the note a drawn round not yet played would open: the check below looks at a real case
        let mut ohne = c.clone();
        ohne.auslosung_gesehen.clear();
        ohne.auslosungen_pruefen();
        println!("without the note: {:?}", ohne.auslosungen.iter().map(|x| (&c.world.cups[x.0].name, x.1)).collect::<Vec<_>>()); // roh
        c.end_day().unwrap();
        assert!(c.auslosungen.iter().all(|x| { let k = &c.world.cups[x.0]; !(1..=3).contains(&k.kind) && k.country != "Deutschland" }), "{:?}", c.auslosungen); // roh
        println!("first day: {:?}", c.auslosungen); // roh
    }
    /// OpenLigaDB's names of six clubs of the European cups 2026/27 the search did not find (their matches were left out,
    /// Bayern's against Lille too).
    #[test]
    fn europapokal_vereine_mit_deutschem_namen() {
        let mut w = crate::world::testwelt(2);
        // (the big worlds have these two under these names, the built-in one lacks them)
        w.clubs[0].name = "Ferencváros TC".into(); // roh
        w.clubs[1].name = "Hapoel Be'er-Sheva".into(); // roh
        for (quelle, welt) in [("Lille OSC", "LOSC Lille"), ("Besiktas Istanbul", "Beşiktaş JK"), ("OFI Kreta", "OFI Crete"), ("FC Nordsjaelland", "FC Nordsjælland"), ("Ferencváros Budapest", "Ferencváros TC"), ("Hapoel Beer Scheva", "Hapoel Be'er-Sheva")] { // roh
            let n = verein_nr_mit(&w, &Quellen::default(), crate::id("Europa"), 0, quelle, &|_| false);
            assert_eq!(n.and_then(|n| w.clubs.iter().find(|c| c.id == n)).map(|c| c.name.as_str()), Some(welt), "{quelle}");
        }
    }

    /// The pack's club numbers come from the built-in world; in another world (megapack) they belong to other clubs.
    /// A number only counts for a club of the same country and tier band whose name fits (Fabian 21.12.).
    #[test]
    fn echte_pokalergebnisse() {
        let w = crate::world::testwelt(2);
        let mut c = Career::new(w, 0, "Max Muster".into());
        let ci = c.world.cups.iter().position(|x| x.kind == 0 && x.fx.iter().any(|y| y.f.hg < 0 && !c.world.ist_amateur(y.f.h) && !c.world.ist_amateur(y.f.a))).expect("a national cup with a first round");
        let fx = c.world.cups[ci].fx.iter().find(|y| y.f.hg < 0 && !c.world.ist_amateur(y.f.h) && !c.world.ist_amateur(y.f.a)).unwrap().clone();
        let (h, a) = (c.world.clubs[fx.f.h].id, c.world.clubs[fx.f.a].id);
        let land = c.world.cups[ci].country.clone();
        let st = Saisonstand { pokale: vec![PokalStand { art: 0, land, quelle: "Test".into(), spiele: vec![PokalSpiel { h, a, tore: Some((1, 1)), elfer: Some((3, 4)), ..Default::default() }, PokalSpiel { h: a, a: h, tore: Some((2, 0)), ..Default::default() }], ..Default::default() }], ..Default::default() };
        let ix: HashMap<u32, usize> = c.world.clubs.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
        let mut offen = vec![];
        pokale_anwenden(&mut c, &st, &ix, st.stand + 1, &mut offen);
        assert_eq!(c.world.echt_pokal, vec![(h, a, 1, 1, 2)], "only the pairing the world plays");
        assert!(offen.iter().any(|o| o.contains("1") && o.contains("2")), "{offen:?}");
        let own = c.own;
        c.world.cup_day(fx.f.day, if fx.f.h == own || fx.f.a == own { usize::MAX } else { own });
        let f = c.world.cups[ci].fx.iter().find(|y| y.f.h == fx.f.h && y.f.a == fx.f.a).unwrap();
        assert_eq!((f.f.hg, f.f.ag), (1, 1));
        assert!(f.pens.is_some(), "decided on penalties");
        assert!(!c.world.cups[ci].alive.contains(&fx.f.h) || c.world.cups[ci].alive.contains(&fx.f.a), "the away side went through");
    }
    #[test]
    fn echte_wechsel_uebernehmen() {
        let w = crate::world::testwelt(4);
        let mut c = Career::new(w, 0, "Max Muster".into());
        let (von, nach) = (1, 2);
        let p = c.world.clubs[von].squad[0];
        let st = Saisonstand { stand: 3, wechsel: vec![(c.world.players[p].id, c.world.clubs[von].id, c.world.clubs[nach].id, false)], neu: vec![Neu { verein: c.world.clubs[nach].id, name: "Niemand Neu".into(), alter: Some(19), pos: "F".into(), ..Default::default() }], ..Default::default() };
        let offen = anwenden(&mut c, &st, &[], false);
        assert_eq!(c.world.players[p].team, nach as i32);
        assert!(c.world.clubs[nach].squad.contains(&p) && !c.world.clubs[von].squad.contains(&p));
        // the new one: at his club, estimated (no converter in the test) and marked
        let n = c.world.players.iter().position(|p| p.name == "Niemand Neu").expect("created");
        assert!(c.world.clubs[nach].squad.contains(&n) && c.world.players[n].profil.live_geschaetzt && c.world.players[n].pos == "CF", "{offen:?}");
    }
    /// Both sources name the same injured player (Fabian 23.12.): once in the list, the history and the squad.
    #[test]
    fn ausfall_aus_zwei_quellen_nur_einmal() {
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.name == "Borussia Mönchengladbach").unwrap(); // roh
        let mut c = Career::new(w, own, "T"); // roh
        let ki = c.world.leagues[c.league()].teams.iter().copied().find(|&k| k != own).unwrap();
        let eindeutig = |c: &Career, k: usize| c.world.clubs[k].squad.iter().copied().filter(|&p| spieler_finden(&c.world, k, &c.world.players[p].name) == Some(p)).take(4).collect::<Vec<_>>();
        let (e, g) = (eindeutig(&c, own), eindeutig(&c, ki)[0]);
        let aus = |c: &Career, p: usize, tage, grund: &str, geschaetzt| Ausfall { verein: c.world.clubs[c.world.players[p].team as usize].id, name: c.world.players[p].name.clone(), tage, grund: grund.into(), geschaetzt, ..Default::default() };
        let mut st = stand_mit(&c, c.league(), 9, 0);
        st.stand = 20;
        let mut sperre = aus(&c, e[0], 1, "Red", false);
        sperre.sperre = true;
        st.fehlend = vec![
            aus(&c, e[0], 14, "Ankle Injury", true), sperre, aus(&c, e[1], 14, "Foot Injury", true), aus(&c, e[2], 14, "Knee Injury", true), aus(&c, g, 30, "Knee", false),
            aus(&c, e[0], 35, "Syndesmotic", false), aus(&c, e[1], 6, "Foot", false), aus(&c, g, 40, "Cruciate", false),
        ];
        let einmal = ausfaelle_einmal(&c.world, st.fehlend.clone());
        let kurz: Vec<(&str, u16)> = einmal.iter().map(|a| (a.grund.as_str(), a.tage)).collect();
        assert_eq!(kurz, [("Syndesmotic", 35), ("Red", 1), ("Foot", 6), ("Knee Injury", 14), ("Cruciate", 40)], "a date beats the estimate, else the later one; the ban stays"); // roh
        // read a second time on top: nothing more
        assert_eq!(ausfaelle_einmal(&c.world, einmal.iter().cloned().chain(st.fehlend.clone()).collect()).len(), 5);
        // the start page's list, one player set to fit by a click
        let eigene: Vec<(usize, u16)> = vec![(e[0], 35), (e[1], 0), (e[2], 14)];
        anwenden(&mut c, &st, &eigene, true);
        let pl = |p: usize| &c.world.players[p];
        let tag = c.world.day;
        for p in [e[0], e[1], e[2], g] { assert_eq!(pl(p).profil.verletzungen.iter().filter(|v| v.1 == tag).count(), 1); }
        assert_eq!((pl(e[0]).inj, pl(e[0]).inj_name.as_str()), (35, "Syndesmotic"));
        assert_eq!(pl(e[1]).inj, 0, "the click counts");
        assert_eq!(pl(e[2]).inj_name, crate::tf!("live.verletzt_geschaetzt", "Knee Injury"));
        assert_eq!(pl(g).inj, 40);
    }
    /// A save from before: the double entries go on loading, the real return counts, what CalcioM drew stays.
    #[test]
    fn alte_karriere_doppelte_ausfaelle_bereinigt() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "T"); // roh
        let s = c.club().squad.clone();
        let eigen = crate::world::injury_names(14)[0];
        (c.live_stand, c.world.day) = (20, 26); // five days after the start
        let mut setze = |p: usize, inj: u16, v: &[(u32, &str, u16)]| {
            let pl = &mut c.world.players[p];
            (pl.inj, pl.inj_name) = (inj, "alt".into());
            pl.profil.verletzungen = v.iter().map(|x| (0, x.0, x.1.to_string(), x.2)).collect();
        };
        setze(s[0], 9, &[(21, "Syndesmotic", 35), (21, "Ankle Injury", 14)]); // the flat 14 days won
        setze(s[1], 16, &[(21, "Ankle Injury", 14), (21, "Ankle", 21)]); // the name got lost
        setze(s[2], 55, &[(21, "Foot", 14), (21, "Foot Injury", 14), (26, "Neu", 55)]); // a new injury since
        setze(s[3], 9, &[(21, "Knee", 30), (21, eigen, 14)]); // the second one drawn by CalcioM
        setze(s[4], 0, &[(21, "Knee", 4), (21, "Knee Injury", 14)]); // fit again
        c.save_name = "ausfaelle-doppelt".into();
        c.save().unwrap();
        let mut c = crate::game::load(&c.save_path()).unwrap();
        for _ in 0..2 {
            let x: Vec<(u16, &str, usize)> = s[..5].iter().map(|&p| { let p = &c.world.players[p]; (p.inj, p.inj_name.as_str(), p.profil.verletzungen.len()) }).collect();
            assert_eq!(x, [(30, "Syndesmotic", 1), (16, "Ankle", 1), (55, "alt", 2), (9, "alt", 2), (0, "alt", 1)]);
            doppelte_ausfaelle_bereinigen(&mut c); // a second time changes nothing
        }
        let _ = std::fs::remove_file(c.save_path());
    }
    #[test]
    fn lage_aus_dem_stand() {
        let w = crate::world::testwelt(1);
        let l = w.leagues.iter().position(|l| l.teams.len() >= 4).unwrap();
        let t: Vec<u32> = w.leagues[l].teams.iter().map(|&c| w.clubs[c].id).collect();
        let sp = |tag, h, a, tore: Option<(u8, u8)>| Spiel { tag: Some(tag), h, a, tore, ..Default::default() };
        let mut erstes = sp(1, t[0], t[1], Some((2, 0)));
        erstes.schuetzen = vec![(t[0], "Anna Tor".into(), 10), (t[0], "Anna Tor".into(), 80)];
        let st = Saisonstand { stand: 10, ligen: vec![LigaStand { land: w.leagues[l].land.clone(), stufe: w.leagues[l].stufe, spiele: vec![erstes, sp(5, t[2], t[0], Some((1, 1))), sp(6, t[3], t[1], Some((3, 0))), sp(20, t[0], t[3], None)], ..Default::default() }],
            spieler: vec![SpielerZahl { verein: t[0], name: "Bert Vorlage".into(), vorlagen: Some(3), ..Default::default() }, SpielerZahl { verein: t[0], name: "A. Tor".into(), tore: Some(2), ..Default::default() }],
            fehlend: vec![Ausfall { verein: t[0], name: "Carl Knie".into(), tage: 30, grund: "Knee".into(), ..Default::default() }], ..Default::default() };
        let eigen = w.leagues[l].teams[0];
        let x = lage(&w, &st, eigen).unwrap();
        assert_eq!(x.platz, 0, "4 points, +2");
        assert_eq!(x.tabelle[0].1, 4);
        assert_eq!(x.letzte, vec![(t[1], 2, 0, true), (t[2], 1, 1, false)]);
        assert_eq!(x.naechster, Some((t[3], 20, true)));
        assert_eq!(x.torjaeger[0], ("Anna Tor".to_string(), 2, 0));
        assert_eq!(x.torjaeger[1], ("Bert Vorlage".to_string(), 0, 3));
        assert_eq!(x.fehlend.len(), 1);
    }
    #[test]
    fn fremde_nummern_zaehlen_nicht() {
        let w = crate::world::testwelt(7);
        let fremd = w.clubs.iter().find(|c| w.leagues[c.league].land != "Deutschland" && !w.leagues[c.league].beobachten).unwrap().id; // roh
        let mut q = Quellen::default();
        q.vereine.insert("Deutschland|SV Darmstadt 98".into(), fremd); // roh
        let n = verein_nr(&w, &q, "Deutschland", 2, "SV Darmstadt 98"); // roh
        assert_ne!(n, Some(fremd), "never a club of another country");
        if let Some(n) = n { let c = w.clubs.iter().find(|c| c.id == n).unwrap(); assert_eq!(w.leagues[c.league].land, "Deutschland"); } // roh
        // every club a German league source names lands in a German league one tier away at most
        for c in w.clubs.iter().filter(|c| w.leagues[c.league].land == "Deutschland" && !w.leagues[c.league].beobachten) { // roh
            let st = w.leagues[c.league].stufe;
            if let Some(n) = verein_nr(&w, &q, "Deutschland", st, &c.name) { // roh
                let k = w.clubs.iter().find(|x| x.id == n).unwrap();
                assert_eq!(w.leagues[k.league].land, "Deutschland"); // roh
                assert!(w.leagues[k.league].stufe.abs_diff(st) <= 1);
            }
        }
        assert_eq!(verein_nr(&w, &q, "Deutschland", 1, "Viktoria Köln"), None, "FC Köln is not Viktoria Köln"); // roh
    }

    /// A real result has the source's scorers and nothing else: no made-up scorers, no grades (Fabian 21.12.).
    #[test]
    fn echte_spiele_ohne_erfundenes() {
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.name == "Borussia Mönchengladbach").unwrap(); // roh
        let mut c = Career::new(w, own, "T"); // roh
        let l = c.league();
        let mut st = stand_mit(&c, l, 9, 0);
        st.stand = st.ligen[0].spiele.iter().filter(|s| s.tore.is_some()).filter_map(|s| s.tag).max().unwrap();
        let x = st.ligen[0].spiele.iter_mut().find(|x| x.tore.is_some() && (x.h == c.world.clubs[own].id || x.a == c.world.clubs[own].id)).unwrap();
        let (kd, voll, kurz, _) = kd(&c.world);
        x.schuetzen = vec![(c.world.clubs[own].id, kurz, 12), (c.world.clubs[own].id, "Niemand Bekannt".into(), 80)]; // roh
        let (h, a) = (x.h, x.a);
        anwenden(&mut c, &st, &[], true);
        let hi = c.world.clubs.iter().position(|k| k.id == h).unwrap();
        let ai = c.world.clubs.iter().position(|k| k.id == a).unwrap();
        let b = c.world.berichte.iter().find(|b| b.h == hi && b.a == ai).expect("a report of the real match");
        assert!(b.echt && b.noten.is_empty() && !b.simuliert);
        assert_eq!(b.ev.len(), 1, "the one scorer the world has");
        assert_eq!((b.ev[0].pid, c.world.players[b.ev[0].pid].name.as_str()), (kd, voll.as_str()));
        assert_eq!(b.fremd, vec![(if h == c.world.clubs[own].id { 0 } else { 1 }, 80, "Niemand Bekannt".to_string())]); // roh
        assert!(c.world.berichte.iter().filter(|b| b.echt).all(|b| b.noten.is_empty()));
        // a real result coming in later ("Other matches follow reality"): only the score
        let mut w2 = crate::world::testwelt(7);
        w2.apply_stats(&crate::world::MatchResult { h: 0, a: 1, hg: 3, ag: 2, echt: true, ..Default::default() }, "liga"); // roh
        let b = w2.berichte.last().unwrap();
        assert!(b.echt && b.ev.is_empty() && b.noten.is_empty());
        // the board talks the goal over on the first day; nothing is dated before it
        c.stichtag_start();
        let heute = c.abs();
        assert!(c.inbox.iter().all(|m| m.season * crate::date::SEASON_DAYS + m.day >= heute));
        assert!(c.inbox.iter().any(|m| matches!(&m.action, crate::game::Action::Wahl { art, .. } if art.starts_with("vziel")))); // roh
        // the goal fits the table as it stands
        let (rang, ziel, d) = (c.world.rank_of(c.own), c.club().goal_pos, (c.world.leagues[c.league()].teams.len() / 10).max(1));
        let gespielt = c.world.table(c.league()).iter().find(|r| r.club == c.own).map_or(0, |r| r.p);
        assert!(gespielt < 6 || (ziel + d >= rang && ziel <= rang + d), "goal {ziel} for place {rang} after {gespielt}");
    }
}
