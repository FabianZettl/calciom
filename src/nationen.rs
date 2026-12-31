//! Nationality (Player.bin bit 233): names and the country of a league (squad rules: kaderliste.rs).
use crate::world::World;
use std::collections::HashMap;

/// Is a nationality European (PES numbering: the European countries lie between 190 and 310)? A simplification of EU rules.
pub fn europaeisch(n: u16) -> bool { (190..=310).contains(&n) }

fn liste() -> &'static std::collections::HashMap<u16, String> {
    static T: std::sync::OnceLock<std::collections::HashMap<u16, String>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(include_str!("../assets/regeln/nationen.json")).expect("nationen.json");
        v.as_object().map(|m| m.iter().filter_map(|(k, x)| Some((k.parse().ok()?, x.as_str()?.to_string()))).collect()).unwrap_or_default()
    })
}
/// The nationality number of a country by its German name.
pub fn nummer(land: &str) -> Option<u16> { liste().iter().find(|x| x.1 == land).map(|x| *x.0) }
/// The continent of a league country (ui.kontinent.*): as the transfer corridors list it, else by the confederation of
/// its nationality number (its own, or the one most of its players have); "?" when neither is known.
pub fn kontinent(w: &World, land: &str) -> &'static str {
    let k = crate::transferki::land_info(land).0;
    if let Some(k) = KONTINENTE.into_iter().find(|x| *x == k) { return k; }
    let n = liste().iter().find(|x| x.1 == land).map(|x| *x.0).or_else(|| (0..w.leagues.len()).find(|&l| !land.is_empty() && w.leagues[l].land == land).map(|l| w.land_nat(l))).unwrap_or(0);
    if n == 0 { return "?"; }
    match crate::nationalteams::verband(n) { "UEFA" => "EU", "CONMEBOL" => "SA", "CONCACAF" => "NA", "CAF" => "AF", "OFC" => "OZ", _ => crate::id("AS") }
}
pub const KONTINENTE: [&str; 6] = [crate::id("EU"), crate::id("SA"), crate::id("NA"), crate::id("AF"), crate::id("AS"), crate::id("OZ")];
/// Name of a nationality: from the real data (304 players, 46 countries) or a league country; "" when unknown.
pub fn name(w: &World, n: u16) -> String {
    if n == 0 { return String::new(); }
    let x = if let Some(x) = liste().get(&n) { x.clone() } else { (0..w.leagues.len()).find(|&l| w.land_nat(l) == n && !w.leagues[l].land.is_empty()).map(|l| w.leagues[l].land.clone()).unwrap_or_default() };
    x
}
/// Every nationality number of the world by its English country name (trainerbank::norm): `name` for all numbers in one
/// pass over the leagues. Asked number by number, a live start with real squads stood still for minutes (Fabian 23.12.).
pub fn nummern(w: &World) -> HashMap<String, u16> {
    let mut ligen: HashMap<u16, &str> = HashMap::new();
    for (l, lg) in w.leagues.iter().enumerate() { if !lg.land.is_empty() { ligen.entry(w.land_nat(l)).or_insert(&lg.land); } }
    let mut aus = HashMap::new();
    for n in 1..=400u16 {
        let Some(d) = liste().get(&n).map(|x| x.as_str()).or(ligen.get(&n).copied()).filter(|d| !d.is_empty()) else { continue };
        aus.entry(crate::trainerbank::norm(&englisch(d))).or_insert(n);
    }
    aus
}
/// The name for the screen (English in the English interface); `name` stays the key for lookups.
pub fn name_anzeige(w: &World, n: u16) -> String { anzeige(&name(w, n)) }
/// A country name (German, as the lists keep it) in the interface language: English from the Natural Earth names
/// (assets/geo/laender.json) plus the home nations; unknown names stay as they are.
pub fn anzeige(de: &str) -> String { anzeige_in(crate::inhalt::sprache(), de) }
pub fn anzeige_in(s: crate::inhalt::Sprache, de: &str) -> String {
    if s == crate::inhalt::Sprache::De { return de.to_string(); }
    if de.contains(" / ") { return de.split(" / ").map(|l| anzeige_in(s, l)).collect::<Vec<_>>().join(" / "); } // a coach with two passports
    let fest = || FEST.iter().find(|(_, k)| crate::inhalt::t_in(crate::inhalt::Sprache::De, k) == de).map(|(_, k)| crate::inhalt::t_in(s, k).to_string());
    (s != crate::inhalt::Sprache::En).then(fest).flatten().unwrap_or_else(|| englisch(de))
}
/// Countries in the order of their names in the interface language, accents as their plain letter (Österreich at O);
/// one without a name last.
pub fn sortieren(laender: &mut [String]) { laender.sort_by_cached_key(|l| (l.is_empty(), crate::world::falten(&anzeige(l)))); }
/// The countries with a league, each once, in that order.
pub fn liga_laender(w: &World) -> Vec<String> {
    let mut v: Vec<String> = w.leagues.iter().map(|l| l.land.clone()).filter(|l| !l.is_empty()).collect();
    v.sort();
    v.dedup();
    sortieren(&mut v);
    v
}
/// The countries of the fixed league keys: key part and text.
pub const FEST: [(&str, &str); 16] = [(crate::id("CHILE"), "ui.world.chile"), (crate::id("CHINA"), "ui.world.china"), (crate::id("GERMANY"), "md.pool.land.DE"), (crate::id("SPAIN"), "md.pool.land.ES"), (crate::id("ITALY"), "md.pool.land.IT"), (crate::id("FRANCE"), "md.pool.land.FR"), (crate::id("NETHERLANDS"), "md.pool.land.NL"), (crate::id("PORTUGAL"), "md.pool.land.PT"), (crate::id("BELGIUM"), "md.pool.land.BE"), (crate::id("BRAZIL"), "md.pool.land.BR"), (crate::id("ARGENTINA"), "md.pool.land.AR"), (crate::id("JAPAN"), "md.pool.land.JP"), (crate::id("GREECE"), "ui.world.griechenland"), (crate::id("RUSSIA"), "ui.world.russland"), (crate::id("DENMARK"), "ui.world.daenemark"), (crate::id("COLOMBIA"), "ui.world.kolumbien")];
/// The German name, the key of all country lists (saves from before kept the fixed countries in the interface language).
pub fn schluessel(land: &str) -> &str {
    use crate::inhalt::{t_in, Sprache::*};
    // asked millions of times on a transfer day
    static T: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static str>> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        for (_, k) in FEST { for s in [En, Es, Fr, It] { m.entry(t_in(s, k)).or_insert(t_in(De, k)); } }
        m
    });
    t.get(land).copied().unwrap_or(land)
}
/// The English name of a country (for picture searches, whatever the interface language).
pub fn englisch(de: &str) -> String {
    static T: std::sync::OnceLock<std::collections::HashMap<String, String>> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(include_str!("../assets/geo/laender.json")).unwrap_or_default();
        let mut m: std::collections::HashMap<String, String> = v["laender"].as_array().into_iter().flatten()
            .filter_map(|l| Some((l["de"].as_str()?.to_string(), l["en"].as_str()?.to_string()))).collect();
        for (d, e) in [("Schottland", "Scotland"), ("Nordirland", "Northern Ireland"), ("Wales", "Wales"), ("England", "England"), ("Südkorea", "South Korea"), ("Elfenbeinküste", "Ivory Coast"), ("Tschechien", "Czechia"), ("Bosnien-Herzegowina", "Bosnia and Herzegovina"), ("Moldau", "Moldova"), ("Zypern", "Cyprus"), ("China", "China"), ("USA", "United States"), ("Gibraltar", "Gibraltar")] { m.insert(d.into(), e.into()); } // roh
        m
    });
    t.get(de).cloned().unwrap_or_else(|| de.to_string())
}

impl World {
    /// Leagues whose country the world file does not name („Land der A-League Men“) get the name of the nationality most
    /// of their players have, when it is known (nationen.json); cups of that country follow.
    pub fn laender_benennen(&mut self) {
        let vorsilbe = crate::inhalt::t("ui.pesdb.land_der").split("%1").next().unwrap_or("").to_string();
        if vorsilbe.trim().is_empty() { return; }
        for l in 0..self.leagues.len() {
            let alt = self.leagues[l].land.clone();
            if !alt.starts_with(&vorsilbe) { continue; }
            let n = self.land_nat(l);
            // the nationality's name, else the country most of its clubs are listed in at Wikidata (assets/geo)
            let liste = crate::regeln::wert_oder("kaderregeln", "liga_land").and_then(|m| m.get(&self.leagues[l].name)).and_then(|v| v.as_str()).map(|x| x.to_string());
            let neu = liste.unwrap_or_else(|| { let x = name(self, n); if x.is_empty() || x.starts_with(&vorsilbe) { crate::geo::liga_land_sicher(self, l).unwrap_or_default() } else { x } });
            if neu.is_empty() || neu.starts_with(&vorsilbe) { continue; }
            for k in 0..self.leagues.len() { if self.leagues[k].land == alt { self.leagues[k].land = neu.clone(); } }
            for cu in self.cups.iter_mut() { if cu.country == alt { cu.country = neu.clone(); if cu.kind == 0 && !cu.lauf.as_ref().map_or(false, |l| l.ligapokal || l.trophy) { cu.name = crate::cups::pokalname(&cu.key, &neu); } } }
        }
    }
    /// The nationality number of a league country (`League::land`): its own, else the one most players of its league have.
    pub fn nat_von_land(&self, land: &str) -> u16 {
        nummer(land).or_else(|| (0..self.leagues.len()).find(|&l| self.leagues[l].land == land).map(|l| self.land_nat(l))).unwrap_or(0)
    }
    /// The nationality most players of a league have: the league's country.
    pub fn land_nat(&self, l: usize) -> u16 {
        let mut z: std::collections::HashMap<u16, usize> = Default::default();
        for &c in &self.leagues[l].teams { for &p in &self.clubs[c].squad { let n = self.players[p].nat; if n > 0 { *z.entry(n).or_default() += 1; } } }
        z.into_iter().max_by_key(|x| (x.1, std::cmp::Reverse(x.0))).map(|x| x.0).unwrap_or(0) // a tie always the same way
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn laender_ohne_namen_bekommen_einen() {
        let d = crate::fl27::sider().join("livecpk/_FL26-27-Def/common/etc/pesdb");
        if !crate::fl27::echte_welt(&d) { return; }
        let w = crate::world::World::from_pesdb(&d, 7).unwrap();
        let vorsilbe = crate::inhalt::t("ui.pesdb.land_der").split("%1").next().unwrap().to_string();
        let rest: Vec<String> = w.leagues.iter().filter(|l| l.land.starts_with(&vorsilbe)).map(|l| l.land.clone()).collect();
        let alle = w.leagues.len();
        eprintln!("ohne Namen: {} von {}: {:?}", rest.len(), alle, rest);
        assert!(w.leagues.iter().any(|l| l.land == "Österreich" || l.land == "Schweden" || l.land == "Australien"), "bekannte Länder benannt");
    }

    use super::*;

    #[test]
    fn zwei_paesse_beide_uebersetzt() {
        assert_eq!(anzeige_in(crate::inhalt::Sprache::En, "Kroatien / Deutschland"), "Croatia / Germany");
        assert_eq!(anzeige_in(crate::inhalt::Sprache::De, "Kroatien / Deutschland"), "Kroatien / Deutschland");
    }

    /// The table in one pass gives every number `name` gives.
    #[test]
    fn nummern_wie_einzeln_gefragt() {
        let w = crate::world::testwelt(7);
        let alle = nummern(&w);
        let mut soll: HashMap<String, u16> = HashMap::new();
        for n in 1..=400u16 { let d = name(&w, n); if !d.is_empty() { soll.entry(crate::trainerbank::norm(&englisch(&d))).or_insert(n); } }
        assert!(soll.len() > 40);
        assert_eq!(alle, soll);
    }
    #[test]
    fn laender_nach_namen_sortiert() {
        let mut v: Vec<String> = ["Zypern", "", "Österreich", "Portugal", "Norwegen", "Ägypten", "Albanien"].map(String::from).to_vec();
        sortieren(&mut v);
        let de = crate::inhalt::sprache() == crate::inhalt::Sprache::De;
        // by the shown name: "Egypt", "Austria" and "Cyprus" in English
        let soll = if de { ["Ägypten", "Albanien", "Norwegen", "Österreich", "Portugal", "Zypern", ""] } else { ["Albanien", "Österreich", "Zypern", "Ägypten", "Norwegen", "Portugal", ""] };
        assert_eq!(v, soll);
    }

    #[test]
    fn schluessel_bleibt_deutsch() {
        assert_eq!((schluessel("Germany"), schluessel("Alemania"), schluessel("Deutschland"), schluessel("Norwegen")), ("Deutschland", "Deutschland", "Deutschland", "Norwegen"));
        assert_eq!(crate::world::fest_land("GERMANY_D1_LEAGUE").as_deref(), Some("Deutschland"));
        assert_eq!((englisch("Schottland"), englisch("Deutschland")), ("Scotland".into(), "Germany".into()));
    }

    /// Countries of a real world without an English name: CALCIOM_WELT=<pesdb folder> … ohne_englisch -- --ignored --nocapture
    #[test]
    #[ignore]
    fn ohne_englisch() {
        let Ok(d) = std::env::var("CALCIOM_WELT") else { return };
        crate::inhalt::sprache_setzen(crate::inhalt::Sprache::En); // the world built in the English interface keeps the German keys
        let w = World::from_pesdb(std::path::Path::new(&d), 7).unwrap();
        assert!(w.leagues.iter().all(|l| schluessel(&l.land) == l.land) && w.leagues.iter().any(|l| l.land == "Deutschland"));
        eprintln!("{:?}", w.leagues.iter().filter(|l| l.key.contains("_D1_")).map(|l| (&l.land, &l.name, anzeige(&l.land))).collect::<Vec<_>>());
        let v: serde_json::Value = serde_json::from_str(include_str!("../assets/regeln/nationen.json")).unwrap();
        let mut l: Vec<String> = w.leagues.iter().map(|l| l.land.clone()).chain(w.cups.iter().map(|c| c.country.clone())).chain(v.as_object().unwrap().values().filter_map(|x| x.as_str().map(str::to_string))).collect();
        l.sort();
        l.dedup();
        eprintln!("{} countries, same in English: {:?}", l.len(), l.iter().filter(|x| englisch(x) == **x).collect::<Vec<_>>());
    }

    #[test]
    fn nationalitaet_aus_player_bin() {
        let d = crate::fl27::sider().join("livecpk/_FL26-27-Def/common/etc/pesdb");
        if !crate::fl27::echte_welt(&d) { return; }
        let w = World::from_pesdb(&d, 7).unwrap();
        // every player with real data has the matching nationality number (Messi 144 Argentina)
        let messi = w.players.iter().find(|p| p.id == 7511).unwrap();
        assert_eq!((messi.nat, name(&w, messi.nat).as_str()), (144, "Argentinien"));
        let eng = w.leagues.iter().position(|l| l.key == "ENGLAND_D1_LEAGUE").unwrap();
        assert_eq!(w.land_nat(eng), 204, "England");
        assert!(europaeisch(204) && !europaeisch(144));
    }
}
