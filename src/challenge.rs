//! Challenge mode (Reddit 21.12.): a career starts inside a set situation, with building blocks (points deduction,
//! transfer embargo, money trouble, injuries, only home-grown players, no sacking) and one goal, checked to the end.
//! Scenarios are TOML: built in (assets/szenarien), the person's own in the data folder (szenarien/), later packs.
//! Money values in a scenario are shares of the club's yearly turnover, so one scenario fits every club.
use crate::game::Career;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const EINGEBAUT: [&str; 6] = [
    include_str!("../assets/szenarien/great_escape.toml"),
    include_str!("../assets/szenarien/punktabzug.toml"),
    include_str!("../assets/szenarien/finanzkrise.toml"),
    include_str!("../assets/szenarien/verletzungskrise.toml"),
    include_str!("../assets/szenarien/transfersperre.toml"),
    include_str!("../assets/szenarien/eigene_jungs.toml"),
];

#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Szenario {
    pub szenario: Kopf,
    pub tabelle: Tabelle,
    pub bausteine: Bausteine,
    pub ziel: Ziel,
    /// The state while it is played (not in the file).
    pub lauf: Lauf,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Kopf {
    pub id: String,
    /// CalcioM season (0 = 2026/27) and the season day the career starts on; or `rest_spiele`: just before the own
    /// club's last N league matches.
    pub saison: u32,
    pub tag: u32,
    pub rest_spiele: u32,
    /// A fixed club (number of the FL world) or "wahl": the club the person picks.
    pub verein: Option<toml::Value>,
    pub liga: Liga,
    /// name, name_de, text, text_de … (the language's field, else the English one).
    #[serde(flatten)]
    pub texte: BTreeMap<String, String>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Liga { pub land: String, pub stufe: u8 }
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Tabelle {
    /// Own points against the club on place `abstand_zu` (0 = the last safe place); negative = behind.
    pub eigener_abstand: Option<i32>,
    pub abstand_zu: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Bausteine {
    pub punktabzug: i32,
    /// "keine", "kaeufe" (no signings) or "alle" (no signings, no sales).
    pub transfersperre: String,
    /// Cash and transfer budget as shares of the yearly turnover (None = as the club has it).
    pub kasse: Option<f64>,
    pub transferbudget: Option<f64>,
    pub gehaltsgrenze_faktor: f64,
    pub verletzte: Verletzte,
    /// Only players of the club's own country may be signed.
    pub nur_land: bool,
    /// The board may sack the coach (false: the challenge decides alone).
    pub entlassung: bool,
}
impl Default for Bausteine {
    fn default() -> Self { Bausteine { punktabzug: 0, transfersperre: String::new(), kasse: None, transferbudget: None, gehaltsgrenze_faktor: 1.0, verletzte: Verletzte::default(), nur_land: false, entlassung: true } }
}
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Verletzte { pub anzahl: usize, pub tage: u16, pub nur_stammspieler: bool }
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Ziel {
    /// "platz_hoechstens", "punkte_mindestens", "aufholen" (end level with or above the club on place `wert` at the
    /// start) or "kasse_mindestens" (share of the turnover).
    pub art: String,
    pub wert: f64,
    /// platz_hoechstens: `wert` counted from the start place (0 = at least where you start), or the board's goal.
    pub relativ: bool,
    pub vorstandsziel: bool,
    /// "saisonende", or after `spiele` league matches.
    pub bis: String,
    pub spiele: u32,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Lauf {
    pub start_spiele: u32,
    /// The goal in numbers when it began (place, points, club, cash), for the check and the texts.
    pub ziel_platz: usize,
    pub ziel_verein: Option<usize>,
    pub ziel_kasse: f64,
    pub umsatz: f64,
    pub ergebnis: Option<bool>,
    pub gesehen: bool,
}

impl Szenario {
    pub fn lesen(text: &str) -> Result<Szenario, String> {
        let s: Szenario = toml::from_str(text).map_err(|e| e.to_string())?;
        if s.szenario.id.is_empty() { return Err(crate::id("id").into()); }
        if !["platz_hoechstens", "punkte_mindestens", "aufholen", "kasse_mindestens"].contains(&s.ziel.art.as_str()) { return Err(format!("ziel.art: {}", s.ziel.art)); } // roh
        if !["", "keine", "kaeufe", "alle"].contains(&s.bausteine.transfersperre.as_str()) { return Err(format!("transfersperre: {}", s.bausteine.transfersperre)); } // roh
        Ok(s)
    }
    /// The text field `k` in the current language, else the English one.
    pub fn feld(&self, k: &str) -> String {
        let t = &self.szenario.texte;
        t.get(&format!("{k}_{}", crate::inhalt::sprache().code())).or_else(|| t.get(k)).cloned().unwrap_or_default() // roh
    }
    /// The fixed club's number, or None for the person's choice.
    pub fn verein(&self) -> Option<u32> { self.szenario.verein.as_ref().and_then(|v| v.as_integer()).map(|n| n as u32) }
    pub fn sperre(&self) -> &str { &self.bausteine.transfersperre }
}

/// Every scenario: the built-in ones, then the person's own (data folder szenarien/*.toml; broken files are skipped).
pub fn alle() -> Vec<Szenario> {
    let mut v: Vec<Szenario> = EINGEBAUT.iter().filter_map(|t| Szenario::lesen(t).ok()).collect();
    let ordner = crate::fl27::datenordner().join(crate::id("szenarien"));
    let mut eigene: Vec<_> = std::fs::read_dir(ordner).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == crate::id("toml"))).collect();
    eigene.sort();
    for p in eigene { if let Some(s) = std::fs::read_to_string(&p).ok().and_then(|t| Szenario::lesen(&t).ok()) { if !v.iter().any(|x| x.szenario.id == s.szenario.id) { v.push(s); } } }
    v
}

impl Career {
    fn liga_gespielt(&self, l: usize) -> u32 { self.world.leagues[l].fixtures.iter().filter(|f| f.hg >= 0 && (f.h == self.own || f.a == self.own)).count() as u32 }
    fn platz(&self) -> usize { let l = self.league(); self.world.table(l).iter().position(|r| r.club == self.own).map_or(usize::MAX, |i| i + 1) }
    fn letzter_sicherer(&self, l: usize) -> usize { let n = self.world.leagues[l].teams.len(); n.saturating_sub(self.world.leagues[l].ab as usize).max(1) }

    /// Puts a new career into the scenario: the day, the table, the building blocks, the goal. A fresh career only.
    pub fn szenario_starten(&mut self, mut s: Szenario) {
        let l = self.league();
        let own = self.own;
        // the day: fixed, or just before the own club's last N league matches
        let mut eigene: Vec<u32> = self.world.leagues[l].fixtures.iter().filter(|f| f.h == own || f.a == own).map(|f| f.day).collect();
        eigene.sort();
        let tag = if s.szenario.rest_spiele > 0 { eigene.get(eigene.len().saturating_sub(s.szenario.rest_spiele as usize)).copied().unwrap_or(0) } else { s.szenario.tag };
        if tag > 0 {
            let ligen: Vec<usize> = (0..self.world.leagues.len()).filter(|&x| !self.world.leagues[x].beobachten).collect();
            crate::mlimport::nachspielen(self, tag, &ligen);
        }
        // the table: the own points set against the reference place (the others' table without us)
        if let Some(abstand) = s.tabelle.eigener_abstand {
            let tab = self.world.table(l);
            let andere: Vec<i32> = tab.iter().filter(|r| r.club != own).map(|r| r.pts).collect();
            let platz = if s.tabelle.abstand_zu == 0 { self.letzter_sicherer(l) } else { s.tabelle.abstand_zu };
            let bezug = andere.get(platz.saturating_sub(1).min(andere.len().saturating_sub(1))).copied().unwrap_or(0);
            let jetzt = tab.iter().find(|r| r.club == own).map_or(0, |r| r.pts);
            // own points never below zero: what is left over comes as a deduction
            let ziel = bezug + abstand + s.bausteine.punktabzug;
            let d = ziel.max(0) - jetzt;
            if d != 0 {
                match self.world.leagues[l].basis.iter_mut().find(|b| b.0 == own) { Some(b) => b.1[6] += d, None => self.world.leagues[l].basis.push((own, [0, 0, 0, 0, 0, 0, d])) }
            }
        }
        if s.bausteine.punktabzug != 0 { self.world.leagues[l].deduct.push((own, s.bausteine.punktabzug)); }
        let umsatz = self.world.revenue(own).max(1.0);
        if let Some(k) = s.bausteine.kasse { self.world.clubs[own].balance = k * umsatz; }
        if let Some(t) = s.bausteine.transferbudget { self.transfer_budget = (t * umsatz).max(0.0); }
        // injuries: the regulars first (the best eleven), else anyone of the squad
        let v = s.bausteine.verletzte.clone();
        if v.anzahl > 0 && v.tage > 0 {
            let mut kader: Vec<usize> = self.club().squad.iter().copied().filter(|&p| self.world.players[p].youth == 0 && self.world.players[p].inj == 0).collect();
            kader.sort_by(|a, b| self.world.players[*b].ovr.total_cmp(&self.world.players[*a].ovr));
            if !v.nur_stammspieler { kader.sort_by_key(|&p| crate::mensch::zufall(&[&s.szenario.id, &self.world.players[p].id.to_string()]).to_bits()); }
            for (i, &p) in kader.iter().take(v.anzahl).enumerate() {
                let pl = &mut self.world.players[p];
                pl.inj = v.tage + (i as u16 * 3) % 15;
                pl.inj_name = crate::inhalt::t("challenge.verletzung").into();
            }
        }
        // the goal in numbers
        let platz_jetzt = self.platz();
        s.lauf = Lauf { start_spiele: self.liga_gespielt(l), umsatz, ..Default::default() };
        s.lauf.ziel_platz = if s.ziel.vorstandsziel { self.club().goal_pos } else if s.ziel.relativ { (platz_jetzt as i64 + s.ziel.wert as i64).max(1) as usize } else if s.ziel.wert <= 0.0 { (self.letzter_sicherer(l) as i64 + s.ziel.wert as i64).max(1) as usize } else { s.ziel.wert as usize };
        if s.ziel.art == crate::id("aufholen") { s.lauf.ziel_verein = self.world.table(l).get((s.ziel.wert as usize).max(1) - 1).map(|r| r.club); }
        s.lauf.ziel_kasse = s.ziel.wert * umsatz;
        if !s.bausteine.entlassung { self.ultimatum = None; }
        self.auto_lineup();
        let text = crate::tf!("challenge.start", s.feld(crate::id("name")), s.feld(crate::id("text")), self.szenario_ziel_text(&s));
        self.msg(5, crate::inhalt::t("meldung.absender.praesident"), &crate::tf!("challenge.betreff", s.feld(crate::id("name"))), &text, crate::game::Action::None);
        self.szenario = Some(s);
    }

    /// The goal in words ("Finish 17th or better by the end of the season").
    pub fn szenario_ziel_text(&self, s: &Szenario) -> String {
        let bis = if s.ziel.spiele > 0 { crate::tf!("challenge.bis_spiele", s.ziel.spiele) } else { crate::inhalt::t("challenge.bis_saisonende").to_string() };
        match s.ziel.art.as_str() {
            "punkte_mindestens" => crate::tf!("challenge.ziel.punkte", s.ziel.wert, bis), // roh
            "aufholen" => crate::tf!("challenge.ziel.aufholen", s.lauf.ziel_verein.map(|k| self.world.clubs[k].name.clone()).unwrap_or_default(), bis), // roh
            "kasse_mindestens" => crate::tf!("challenge.ziel.kasse", crate::world::money(s.lauf.ziel_kasse), bis), // roh
            _ => crate::tf!("challenge.ziel.platz", s.lauf.ziel_platz, bis),
        }
    }

    /// Once a day after the matches: is the goal due, and is it reached? Then the verdict (inbox; the end screen
    /// reads `lauf.ergebnis`).
    pub fn szenario_pruefen(&mut self) {
        let Some(s) = self.szenario.as_ref() else { return };
        if s.lauf.ergebnis.is_some() { return; }
        let l = self.league();
        let gespielt = self.liga_gespielt(l);
        let faellig = if s.ziel.spiele > 0 { gespielt >= s.lauf.start_spiele + s.ziel.spiele } else { !self.world.leagues[l].fixtures.iter().any(|f| f.hg < 0 && (f.h == self.own || f.a == self.own)) };
        if !faellig { return; }
        let tab = self.world.table(l);
        let pkt = |k: usize| tab.iter().find(|r| r.club == k).map_or(0, |r| r.pts);
        let geschafft = match s.ziel.art.as_str() {
            "punkte_mindestens" => pkt(self.own) as f64 >= s.ziel.wert, // roh
            "aufholen" => s.lauf.ziel_verein.is_none_or(|k| pkt(self.own) >= pkt(k)), // roh
            "kasse_mindestens" => self.club().balance >= s.lauf.ziel_kasse, // roh
            _ => self.platz() <= s.lauf.ziel_platz,
        };
        let name = s.feld(crate::id("name"));
        let ziel = self.szenario_ziel_text(s);
        let platz = self.platz();
        if let Some(s) = self.szenario.as_mut() { s.lauf.ergebnis = Some(geschafft); }
        let k = if geschafft { "challenge.geschafft" } else { "challenge.verfehlt" }; // roh
        self.msg(5, crate::inhalt::t("meldung.absender.praesident"), &crate::tf!(&format!("{k}.betreff"), name), &crate::tf!(k, ziel, platz, pkt(self.own)), crate::game::Action::None); // roh
    }
    /// Transfer embargo of the scenario: the reason, when signings (`kauf`) or sales are barred.
    pub fn szenario_sperre(&self, kauf: bool) -> Option<String> {
        let s = self.szenario.as_ref()?.sperre();
        (s == crate::id("alle") || (kauf && s == crate::id("kaeufe"))).then(|| crate::inhalt::t("challenge.transfersperre").to_string())
    }
    /// "Only players of our country": the reason a signing breaks it.
    pub fn szenario_land(&self, p: usize) -> Option<String> {
        if !self.szenario.as_ref()?.bausteine.nur_land { return None; }
        let heim = self.land_nr(self.own);
        (heim > 0 && self.world.players[p].nat != heim).then(|| crate::tf!("challenge.nur_land", crate::nationen::anzeige(&self.world.leagues[self.league()].land)))
    }
    pub fn szenario_gehalt_faktor(&self) -> f64 { self.szenario.as_ref().map_or(1.0, |s| s.bausteine.gehaltsgrenze_faktor) }
    pub fn szenario_entlassung(&self) -> bool { self.szenario.as_ref().is_none_or(|s| s.bausteine.entlassung) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere(name: &str) -> Career {
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.name == name).unwrap();
        Career::new(w, own, "T") // roh
    }

    #[test]
    fn eingebaute_lesen() {
        let a = alle();
        assert!(a.len() >= 6, "{}", a.len());
        for s in &a {
            assert!(!s.feld("name").is_empty() && !s.feld("text").is_empty(), "{}", s.szenario.id); // roh
            assert!(s.verein().is_none(), "built-in scenarios fit every club");
        }
        assert!(Szenario::lesen("[szenario]\nid = \"x\"\n[ziel]\nart = \"irgendwas\"").is_err()); // roh
    }

    #[test]
    fn great_escape_fuenf_hinter_der_rettung() {
        let mut c = karriere("Borussia Mönchengladbach"); // roh
        let s = alle().into_iter().find(|s| s.szenario.id == "great_escape").unwrap(); // roh
        c.szenario_starten(s);
        let l = c.league();
        let offen = c.world.leagues[l].fixtures.iter().filter(|f| f.hg < 0 && (f.h == c.own || f.a == c.own)).count();
        assert_eq!(offen, 4, "four matches to go");
        let tab = c.world.table(l);
        let sicher = c.letzter_sicherer(l);
        let andere: Vec<i32> = tab.iter().filter(|r| r.club != c.own).map(|r| r.pts).collect();
        let eigen = tab.iter().find(|r| r.club == c.own).unwrap().pts;
        assert_eq!(eigen, andere[sicher - 1] - 5, "five points behind safety");
        assert!(!c.szenario_entlassung());
        // the goal decides at the end of the season, not before
        c.szenario_pruefen();
        assert_eq!(c.szenario.as_ref().unwrap().lauf.ergebnis, None);
        for f in c.world.leagues[l].fixtures.iter_mut() { if f.hg < 0 { f.hg = 0; f.ag = 0; } }
        c.szenario_pruefen();
        let erg = c.szenario.as_ref().unwrap().lauf.ergebnis;
        assert_eq!(erg, Some(c.platz() <= sicher));
    }

    #[test]
    fn bausteine_wirken() {
        let mut c = karriere("Real Madrid CF"); // roh
        let kauf = c.world.players.iter().position(|p| p.team >= 0 && p.team != c.own as i32).unwrap();
        let heim = c.land_nr(c.own);
        assert!(heim > 0, "the test world knows Spain");
        c.world.players[kauf].nat = heim + 1;
        let mut s = alle().into_iter().find(|s| s.szenario.id == "transfer_embargo").unwrap(); // roh
        s.bausteine.nur_land = true;
        s.bausteine.verletzte = Verletzte { anzahl: 3, tage: 30, nur_stammspieler: true };
        s.bausteine.kasse = Some(-0.2);
        c.szenario_starten(s);
        assert!(c.can_open_klausel(kauf).is_err(), "embargo blocks signings");
        assert!(c.szenario_land(kauf).is_some());
        assert!(c.szenario_sperre(false).is_some(), "embargo \"alle\" blocks sales");
        assert_eq!(c.club().squad.iter().filter(|&&p| c.world.players[p].inj >= 30 && c.world.players[p].inj_name == crate::inhalt::t("challenge.verletzung")).count(), 3);
        assert!(c.club().balance < 0.0);
        // a deduction counts in the table
        let mut d = karriere("Real Madrid CF"); // roh
        let mut p = alle().into_iter().find(|s| s.szenario.id == "points_deduction").unwrap(); // roh
        p.tabelle.eigener_abstand = None;
        let vor = d.world.table(d.league()).iter().find(|r| r.club == d.own).unwrap().pts;
        d.szenario_starten(p.clone());
        let nach = d.world.table(d.league()).iter().find(|r| r.club == d.own).unwrap().pts;
        let r = d.world.table(d.league()).iter().find(|r| r.club == d.own).unwrap().clone();
        assert!(nach <= vor + (r.w * 3 + r.d) as i32 - p.bausteine.punktabzug, "{vor} {nach}");
    }

    #[test]
    fn ziel_kasse_und_punkte() {
        let mut c = karriere("Real Madrid CF"); // roh
        let mut s = alle().into_iter().find(|s| s.szenario.id == "financial_crisis").unwrap(); // roh
        s.ziel.bis = String::new();
        s.ziel.spiele = 1;
        c.szenario_starten(s);
        assert_eq!(c.szenario.as_ref().unwrap().lauf.ergebnis, None);
        let l = c.league();
        let i = c.world.leagues[l].fixtures.iter().position(|f| f.hg < 0 && (f.h == c.own || f.a == c.own)).unwrap();
        c.world.leagues[l].fixtures[i].hg = 1; c.world.leagues[l].fixtures[i].ag = 1;
        let ziel = c.szenario.as_ref().unwrap().lauf.ziel_kasse;
        c.world.clubs[c.own].balance = ziel + 1.0;
        c.szenario_pruefen();
        assert_eq!(c.szenario.as_ref().unwrap().lauf.ergebnis, Some(true));
    }
}
