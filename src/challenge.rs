//! Challenge mode (Reddit 21.12.): a career starts inside a set situation, with building blocks (points deduction,
//! transfer embargo, money trouble, injuries, only home-grown players, no sacking) and one goal, checked to the end.
//! Scenarios are TOML: built in (assets/szenarien), the person's own in the data folder (szenarien/), later packs.
//! Money values in a scenario are shares of the club's yearly turnover, so one scenario fits every club.
use crate::game::Career;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const EINGEBAUT: [&str; 7] = [
    include_str!("../assets/szenarien/great_escape.toml"),
    include_str!("../assets/szenarien/punktabzug.toml"),
    include_str!("../assets/szenarien/finanzkrise.toml"),
    include_str!("../assets/szenarien/verletzungskrise.toml"),
    include_str!("../assets/szenarien/transfersperre.toml"),
    include_str!("../assets/szenarien/eigene_jungs.toml"),
    include_str!("../assets/szenarien/treble.toml"),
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
    /// "ausgeschieden": out of every cup and European competition, only the league is left (ewankirky 22.12.);
    /// "dabei": still in the national cup and in Europe (the Champions League if the club is in no European cup).
    pub pokale: String,
}
impl Default for Bausteine {
    fn default() -> Self { Bausteine { punktabzug: 0, transfersperre: String::new(), kasse: None, transferbudget: None, gehaltsgrenze_faktor: 1.0, verletzte: Verletzte::default(), nur_land: false, entlassung: true, pokale: String::new() } }
}
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Verletzte { pub anzahl: usize, pub tage: u16, pub nur_stammspieler: bool }
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Ziel {
    /// "platz_hoechstens", "punkte_mindestens", "aufholen" (end level with or above the club on place `wert` at the
    /// start), "kasse_mindestens" (share of the turnover) or "titel_alle" (the league and every cup still played at the start).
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
    /// titel_alle: the cups to win (indices of World::cups).
    pub pokale: Vec<usize>,
    pub ergebnis: Option<bool>,
    pub gesehen: bool,
}

impl Szenario {
    pub fn lesen(text: &str) -> Result<Szenario, String> {
        let s: Szenario = toml::from_str(text).map_err(|e| e.to_string())?;
        if s.szenario.id.is_empty() { return Err(crate::id("id").into()); }
        if !["platz_hoechstens", "punkte_mindestens", "aufholen", "kasse_mindestens", "titel_alle"].contains(&s.ziel.art.as_str()) { return Err(format!("ziel.art: {}", s.ziel.art)); } // roh
        if !["", "ausgeschieden", "dabei"].contains(&s.bausteine.pokale.as_str()) { return Err(format!("pokale: {}", s.bausteine.pokale)); } // roh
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

/// Club `t` still in the cup: alive, in an open tie, or entering a later round of a national cup's plan.
fn im_pokal(cu: &crate::cups::Cup, t: usize) -> bool {
    cu.winner.is_none() && (cu.alive.contains(&t) || cu.fx.iter().any(|x| x.f.hg < 0 && (x.f.h == t || x.f.a == t))
        || cu.lauf.as_ref().is_some_and(|l| l.wartend.contains(&t) || l.zugang.iter().skip(l.runde + 1).any(|z| z.contains(&t))))
}
/// Every place a club stands in a cup, changed by `f` (its matches so far included).
fn ersetzen(cu: &mut crate::cups::Cup, f: impl Fn(&mut usize)) {
    cu.teams.iter_mut().chain(cu.alive.iter_mut()).for_each(&f);
    for x in cu.fx.iter_mut() { f(&mut x.f.h); f(&mut x.f.a); }
    if let Some(l) = cu.lauf.as_mut() { l.zugang.iter_mut().chain(l.gruppen.iter_mut()).flatten().chain(l.wartend.iter_mut()).for_each(&f); }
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
        // a split league plays more after the split (Scotland 33 + 5): those days count too (ewankirky 22.12.)
        if let Some(sp) = self.world.split_fuer(l).filter(|_| self.world.leagues[l].gruppen.is_empty()) { eigene.extend(self.world.spieltage(l).into_iter().skip(sp.nach_spieltagen)); }
        eigene.sort();
        let tag = if s.szenario.rest_spiele > 0 { eigene.get(eigene.len().saturating_sub(s.szenario.rest_spiele as usize)).copied().unwrap_or(0) } else { s.szenario.tag };
        if tag > self.world.day {
            let ligen: Vec<usize> = (0..self.world.leagues.len()).filter(|&x| !self.world.leagues[x].ohne_spiele()).collect();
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
        if s.bausteine.pokale == crate::id("ausgeschieden") { self.pokale_ausgeschieden(); }
        let dabei = if s.bausteine.pokale == crate::id("dabei") { self.pokale_dabei() } else { vec![] };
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
        s.lauf = Lauf { start_spiele: self.liga_gespielt(l), umsatz, pokale: dabei, ..Default::default() };
        s.lauf.ziel_platz = if s.ziel.vorstandsziel { self.club().goal_pos } else if s.ziel.relativ { (platz_jetzt as i64 + s.ziel.wert as i64).max(1) as usize } else if s.ziel.wert <= 0.0 { (self.letzter_sicherer(l) as i64 + s.ziel.wert as i64).max(1) as usize } else { s.ziel.wert as usize };
        if s.ziel.art == crate::id("aufholen") { s.lauf.ziel_verein = self.world.table(l).get((s.ziel.wert as usize).max(1) - 1).map(|r| r.club); }
        s.lauf.ziel_kasse = s.ziel.wert * umsatz;
        if !s.bausteine.entlassung { self.ultimatum = None; }
        self.auto_lineup();
        let text = crate::tf!("challenge.start", s.feld(crate::id("name")), s.feld(crate::id("text")), self.szenario_ziel_text(&s));
        self.msg(5, crate::inhalt::t("meldung.absender.praesident"), &crate::tf!("challenge.betreff", s.feld(crate::id("name"))), &text, crate::game::Action::None);
        self.szenario = Some(s);
    }

    /// Out of every cup still running: a club of the same country that is not in it takes the own club's place there,
    /// with its matches so far (as the import of a save does for Europe, mlimport.rs); else the own club's open ties go
    /// to the opponent.
    fn pokale_ausgeschieden(&mut self) {
        let own = self.own;
        let land = self.world.leagues[self.league()].land.clone();
        for ci in 0..self.world.cups.len() {
            let cu = &self.world.cups[ci];
            if cu.kind > 3 || !im_pokal(cu, own) { continue; }
            let drin: std::collections::HashSet<usize> = cu.teams.iter().chain(cu.alive.iter()).copied().collect();
            let mut frei = (0..self.world.clubs.len()).filter(|&k| k != own && !drin.contains(&k) && !self.world.leagues[self.world.clubs[k].league].beobachten);
            let ersatz = frei.find(|&k| self.world.leagues[self.world.clubs[k].league].land == land).or_else(|| (0..self.world.clubs.len()).find(|&k| k != own && !drin.contains(&k)));
            let Some(e) = ersatz else { continue };
            ersetzen(&mut self.world.cups[ci], |t| if *t == own { *t = e });
        }
    }
    /// Still in the country's cup and in Europe (Treble Hunter): where the own club is out, it swaps places with the
    /// strongest club still in it, with its matches so far. Returns the cups (national first, then European).
    fn pokale_dabei(&mut self) -> Vec<usize> {
        let own = self.own;
        let land = self.world.leagues[self.league()].land.clone();
        let national = self.world.cups.iter().position(|c| c.kind == 0 && c.country == land && c.winner.is_none() && c.lauf.as_ref().is_none_or(|l| !l.ligapokal && !l.trophy));
        let euro = self.world.cups.iter().position(|c| (1..=3).contains(&c.kind) && im_pokal(c, own))
            .or_else(|| self.world.cups.iter().position(|c| c.kind == 1 && c.winner.is_none()));
        let mut aus = vec![];
        for i in [national, euro].into_iter().flatten() {
            if !im_pokal(&self.world.cups[i], own) {
                let cu = &self.world.cups[i];
                // in Europe rather one whose league-phase games, once swapped, bring no two clubs of a country together
                let l = |t: usize| &self.world.leagues[self.world.clubs[t].league].land;
                let passt = |k: usize| cu.kind == 0 || l(k) == l(own) || !cu.fx.iter().filter(|x| x.stage < crate::cups::Q_STUFE).any(|x| [(x.f.h, x.f.a), (x.f.a, x.f.h)].iter().any(|&(t, g)| (t == k && l(g) == l(own)) || (t == own && l(g) == l(k))));
                let Some(x) = (0..self.world.clubs.len()).filter(|&k| k != own && im_pokal(cu, k)).max_by(|&a, &b| passt(a).cmp(&passt(b)).then(self.world.clubs[a].rep.total_cmp(&self.world.clubs[b].rep))) else { continue };
                ersetzen(&mut self.world.cups[i], |t| if *t == own { *t = x } else if *t == x { *t = own });
            }
            aus.push(i);
        }
        aus
    }
    /// The goal in words ("Finish 17th or better by the end of the season").
    pub fn szenario_ziel_text(&self, s: &Szenario) -> String {
        let bis = if s.ziel.spiele > 0 { crate::tf!("challenge.bis_spiele", s.ziel.spiele) } else { crate::inhalt::t("challenge.bis_saisonende").to_string() };
        match s.ziel.art.as_str() {
            "punkte_mindestens" => crate::tf!("challenge.ziel.punkte", s.ziel.wert, bis), // roh
            "aufholen" => crate::tf!("challenge.ziel.aufholen", s.lauf.ziel_verein.map(|k| self.world.clubs[k].name.clone()).unwrap_or_default(), bis), // roh
            "kasse_mindestens" => crate::tf!("challenge.ziel.kasse", crate::world::money(s.lauf.ziel_kasse), bis), // roh
            "titel_alle" => crate::tf!("challenge.ziel.titel", std::iter::once(self.world.leagues[self.league()].anzeige()).chain(s.lauf.pokale.iter().map(|&i| self.world.cups[i].name.clone())).collect::<Vec<_>>().join(", ")), // roh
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
        // a split still to come is no season's end (Scotland after 33 rounds)
        let split_offen = self.world.split_fuer(l).is_some() && self.world.leagues[l].gruppen.is_empty();
        // titel_alle: when the league and every cup of the goal are decided
        let pokale_fertig = s.lauf.pokale.iter().all(|&i| self.world.cups.get(i).is_none_or(|c| c.winner.is_some()));
        let faellig = pokale_fertig && if s.ziel.spiele > 0 { gespielt >= s.lauf.start_spiele + s.ziel.spiele } else { !split_offen && !self.world.leagues[l].fixtures.iter().any(|f| f.hg < 0 && (f.h == self.own || f.a == self.own)) };
        if !faellig { return; }
        let tab = self.world.table(l);
        let pkt = |k: usize| tab.iter().find(|r| r.club == k).map_or(0, |r| r.pts);
        let geschafft = match s.ziel.art.as_str() {
            "punkte_mindestens" => pkt(self.own) as f64 >= s.ziel.wert, // roh
            "aufholen" => s.lauf.ziel_verein.is_none_or(|k| pkt(self.own) >= pkt(k)), // roh
            "kasse_mindestens" => self.club().balance >= s.lauf.ziel_kasse, // roh
            "titel_alle" => self.platz() == 1 && s.lauf.pokale.iter().all(|&i| self.world.cups.get(i).is_some_and(|c| c.winner == Some(self.own))), // roh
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

    /// ewankirky 22.12.: after the start every player had 20 % fitness and 16 were injured (the days up to the start were
    /// played without a day passing for the players).
    #[test]
    fn nach_dem_start_fit_und_kaum_verletzt() {
        let mut c = karriere("Borussia Mönchengladbach"); // roh
        let s = alle().into_iter().find(|s| s.szenario.id == "great_escape").unwrap(); // roh
        c.szenario_starten(s);
        let kader: Vec<usize> = c.club().squad.iter().copied().filter(|&p| c.world.players[p].youth == 0).collect();
        let verletzt = kader.iter().filter(|&&p| c.world.players[p].inj > 0).count();
        let fit = kader.iter().filter(|&&p| c.world.players[p].fit >= 80.0).count();
        let alle_fit = c.world.players.iter().filter(|p| p.team >= 0 && p.fit < 50.0).count();
        assert!(verletzt <= 4, "{verletzt} injured");
        assert!(fit * 10 >= kader.len() * 8, "{fit} of {} fit", kader.len());
    }
    /// ewankirky 22.12. (Celtic): Scotland's 33 rounds ended on 6 March and the split was squeezed into the last weeks;
    /// now 33 + 5 rounds, the split in April and May, the cup weekends free, and "four left" counts the split's matches.
    #[test]
    fn schottland_mit_split() {
        let w = crate::world::testwelt(7);
        let l = w.leagues.iter().position(|x| x.name == "Schottland 1").unwrap(); // roh
        let mut c = Career::new(w, 0, "T"); // roh
        c.own = c.world.leagues[l].teams[0];
        let tage = c.world.spieltage(l);
        assert_eq!(tage.len(), 38, "33 + 5");
        let datum = |d: u32| crate::date::ymd(c.world.season, d);
        let (m33, m38) = (datum(tage[32]), datum(tage[37]));
        assert!(m33.1 == 4 && m33.2 >= 4, "the 33rd round in April: {m33:?}");
        assert!(m38.1 == 5, "the last in May: {m38:?}");
        for w in crate::pokalregeln::pokal_wochenenden("Schottland", 1) { assert!(!tage.iter().any(|&d| d >= w.0 && d <= w.1), "a league match on a Scottish Cup weekend {:?}", datum(w.0)); } // roh
        let s = alle().into_iter().find(|s| s.szenario.id == "great_escape").unwrap(); // roh
        c.szenario_starten(s);
        let gespielt = c.liga_gespielt(l);
        assert_eq!(gespielt, 34, "four left of 38, the split's included");
        assert!(!c.world.leagues[l].gruppen.is_empty(), "the table split on its day before the start");
        // a split still to come is no season's end: the verdict waits
        let mut d = karriere("Borussia Mönchengladbach"); // roh
        d.own = d.world.leagues[l].teams[0];
        let mut s = alle().into_iter().find(|s| s.szenario.id == "great_escape").unwrap(); // roh
        s.szenario.rest_spiele = 6;
        d.szenario_starten(s);
        assert!(d.world.leagues[l].gruppen.is_empty());
        for f in d.world.leagues[l].fixtures.iter_mut() { if f.hg < 0 { f.hg = 0; f.ag = 0; } }
        d.szenario_pruefen();
        assert_eq!(d.szenario.as_ref().unwrap().lauf.ergebnis, None, "not judged before the split's matches");
    }
    /// ewankirky 22.12.: Great Escape left Celtic in the Scottish Cup and the Europa League, Coventry in two finals.
    #[test]
    fn great_escape_ohne_pokale() {
        let mut c = karriere("Coventry City"); // roh
        let s = alle().into_iter().find(|s| s.szenario.id == "great_escape").unwrap(); // roh
        assert_eq!(s.bausteine.pokale, "ausgeschieden"); // roh
        c.szenario_starten(s);
        let own = c.own;
        for cu in c.world.cups.iter().filter(|cu| cu.kind <= 3) {
            assert!(!cu.alive.contains(&own), "{} still alive", cu.name);
            assert!(!cu.fx.iter().any(|x| x.f.hg < 0 && (x.f.h == own || x.f.a == own)), "{}: an open tie", cu.name);
        }
        // the League Cup final in March, the FA Cup's in May (both finals were three days apart)
        // by kind, not by name (packs call the cup "FA Cup", the test world "England-Pokal")
        let fin = |liga: bool| c.world.cups.iter().find(|cu| cu.kind == 0 && cu.country == "England" && cu.lauf.as_ref().is_some_and(|l| l.ligapokal == liga && !l.trophy)).map(|cu| crate::date::ymd(c.world.season, cu.days[cu.lauf.as_ref().unwrap().slot.last().copied().unwrap()]).1); // roh
        assert_eq!(fin(true), Some(3), "League Cup final in March");
        assert_eq!(fin(false), Some(5), "FA Cup final in May");
    }
    /// Treble Hunter (ewankirky 22.12.): early March, three points behind the leader, still in the cup and in Europe;
    /// judged when the league and both cups are decided.
    #[test]
    fn treble_hunter() {
        let mut c = karriere("Borussia Mönchengladbach"); // roh
        let s = alle().into_iter().find(|s| s.szenario.id == "treble_hunter").unwrap(); // roh
        c.szenario_starten(s);
        let (_, m, _) = crate::date::ymd(c.world.season, c.world.day);
        assert_eq!(m, 3, "early March");
        let tab = c.world.table(c.league());
        let erster = tab.iter().filter(|r| r.club != c.own).map(|r| r.pts).max().unwrap();
        assert_eq!(tab.iter().find(|r| r.club == c.own).unwrap().pts, erster - 3, "three behind the leader");
        let sz = c.szenario.clone().unwrap();
        assert_eq!(sz.lauf.pokale.len(), 2, "the cup and Europe");
        for &i in &sz.lauf.pokale {
            let cu = &c.world.cups[i];
            assert!(im_pokal(cu, c.own), "still in {}", cu.name);
            // the swap brings no two clubs of a country together in the league phase (Dip 22.12.)
            let land = |t: usize| &c.world.leagues[c.world.clubs[t].league].land;
            if cu.kind > 0 { assert!(cu.fx.iter().filter(|x| x.stage < 10).all(|x| land(x.f.h) != land(x.f.a)), "{}: same country", cu.name); }
            // both legs of a tie are one pairing
            let mut paare: Vec<(usize, usize)> = cu.fx.iter().filter(|x| x.f.hg < 0).map(|x| (x.f.h.min(x.f.a), x.f.h.max(x.f.a))).collect();
            paare.sort(); paare.dedup();
            let offen: Vec<usize> = paare.iter().flat_map(|p| [p.0, p.1]).collect();
            let mut a = offen.clone(); a.sort(); a.dedup();
            assert_eq!(a.len(), offen.len(), "{}: nobody in two open ties", cu.name);
        }
        assert!(c.szenario_ziel_text(&sz).contains(&c.world.cups[sz.lauf.pokale[0]].name));
        // not judged while a cup is open, even when the league is over
        let l = c.league();
        for f in c.world.leagues[l].fixtures.iter_mut() { if f.hg < 0 { f.hg = 1; f.ag = 0; } }
        c.szenario_pruefen();
        assert_eq!(c.szenario.as_ref().unwrap().lauf.ergebnis, None);
        for &i in &sz.lauf.pokale { c.world.cups[i].winner = Some(c.own); }
        c.szenario_pruefen();
        assert_eq!(c.szenario.as_ref().unwrap().lauf.ergebnis, Some(c.platz() == 1));
    }
    /// A whole Scottish season with the cup weekends (league matches make way): every club at most once a day, the
    /// Premiership never on a Scottish Cup weekend, 38 matches each, the cup decided.
    #[test]
    fn schottland_eine_saison() {
        let mut w = crate::world::testwelt(7);
        let l = w.leagues.iter().position(|x| x.name == "Schottland 1").unwrap(); // roh
        for d in 0..crate::date::SEASON_DAYS {
            w.day = d;
            for li in [l] { for fi in 0..w.leagues[li].fixtures.len() { let f = w.leagues[li].fixtures[fi]; if f.day == d && f.hg < 0 { let r = w.play(f.h, f.a, 2, None, None); w.apply_result(li, fi, &r); } } }
            w.cup_day(d, usize::MAX);
            w.split_pruefen();
        }
        let teams = w.leagues[l].teams.clone();
        for &t in &teams { assert_eq!(w.leagues[l].fixtures.iter().filter(|f| f.h == t || f.a == t).count(), 38, "{}", w.clubs[t].name); }
        let wochenenden = crate::pokalregeln::pokal_wochenenden("Schottland", 1); // roh
        assert_eq!(wochenenden.len(), 5);
        let mut tage = std::collections::HashSet::new();
        for f in &w.leagues[l].fixtures {
            assert!(!wochenenden.iter().any(|x| f.day >= x.0 && f.day <= x.1), "league match on a cup weekend, day {}", f.day);
            assert!(tage.insert((f.h, f.day)) && tage.insert((f.a, f.day)));
        }
        let cup = w.cups.iter().find(|c| c.kind == 0 && c.country == "Schottland").unwrap(); // roh
        for x in &cup.fx { for t in [x.f.h, x.f.a].into_iter().filter(|t| teams.contains(t)) { assert!(tage.insert((t, x.f.day)), "{} twice on day {}", w.clubs[t].name, x.f.day); } }
        assert!(cup.winner.is_some(), "the Scottish Cup is decided");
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
