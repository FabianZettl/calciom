//! Präsidium-Konzept (konzepte/co-trainer-und-praesidium.md Teil 5, 23.11.2026): the club type sets how strict the board is
//! (a world club fires faster than a family club), three people with their own stance and mood, the escalation stage in
//! words, and side goals per season that count at its end. Numbers in assets/regeln/praesidium.toml.
use crate::game::*;
use crate::mensch::zufall;
use crate::regeln::{f, wert};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Person { pub name: String, pub rolle: u8, pub haltung: String }
/// A side goal of the season: key, the season it belongs to.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Nebenziel { pub key: String, pub season: u32 }

pub const TYPEN: [&str; 5] = [crate::id("weltklub"), crate::id("spitzenklub"), crate::id("etabliert"), crate::id("aufstrebend"), crate::id("familienklub")];
const ZIELE: [&str; 4] = [crate::id("eigengewaechse"), crate::id("gehaltsquote"), crate::id("tore"), crate::id("jung")];

impl Career {
    /// The club type from reputation and league tier (Konzept 5.2).
    pub fn vereinstyp(&self) -> &'static str {
        let (rep, stufe) = (self.club().rep, self.world.leagues[self.league()].stufe.max(1));
        TYPEN.iter().copied().find(|t| { let w = &wert("praesidium", "typ")[*t]; rep >= w["ruf_ab"].as_f64().unwrap_or(0.0) as f32 && stufe as u64 <= w["stufe"].as_u64().unwrap_or(9) }).unwrap_or(crate::id("familienklub"))
    }
    /// Below this board confidence the ultimatum comes, by club type (a patient board 5 lower).
    pub fn ultimatum_schwelle(&self) -> f32 {
        f("praesidium", &format!("typ.{}.ultimatum", self.vereinstyp())) - if self.vision() == crate::id("geduldig") { 5.0 } else { 0.0 } + self.fan_rueckhalt()
    }
    /// The escalation stage 0 Ruhig, 1 Beobachtend, 2 Unruhig, 3 Krise, 4 Ultimatum.
    pub fn eskalation(&self) -> usize {
        if self.ultimatum.is_some() { return 4; }
        let v = self.mensch.vorstand;
        let s = wert("praesidium", &format!("typ.{}.stufen", self.vereinstyp())).as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect::<Vec<_>>()).unwrap_or_default();
        s.iter().position(|&g| v >= g).unwrap_or(3)
    }
    /// The three people of the board, made once per club (names from the country's players, a stance each).
    pub fn praesidium_an(&mut self) {
        let cid = self.club().id;
        if self.praesidium.len() == 3 && self.praesidium_verein == cid { self.praesidium_echt(); return; }
        let nat = self.world.land_nat(self.league());
        let namen: Vec<(String, String)> = self.world.players.iter().filter(|p| p.db && p.nat == nat).filter_map(|p| crate::spielername::vor_nach(&p.name, p.nat)).take(300).collect();
        let haltungen = wert("praesidium", "personen.haltungen").as_array().unwrap().iter().filter_map(|x| x.as_str()).collect::<Vec<_>>();
        self.praesidium = (0..3u8).map(|r| {
            let s = format!("praesidium:{cid}:{r}");
            let vor = namen.get((zufall(&[&s, "v"]) * namen.len().max(1) as f32) as usize).map_or("Klaus", |n| &n.0); // roh
            let nach = namen.get((zufall(&[&s, "n"]) * namen.len().max(1) as f32) as usize).map_or("Becker", |n| &n.1); // roh
            // the president carries the club's vision, the others draw their own
            let haltung = if r == 0 { self.vision().to_string() } else { haltungen[(zufall(&[&s, crate::id("h")]) * haltungen.len() as f32) as usize % haltungen.len()].to_string() };
            Person { name: format!("{vor} {nach}"), rolle: r, haltung }
        }).collect();
        self.praesidium_verein = cid;
        self.praesidium_echt();
    }
    /// The club's real president, sporting director and finance director where vereinsfuehrung.toml knows them
    /// (also for saves whose board was invented before, Fabian 24.11.).
    fn praesidium_echt(&mut self) {
        let (club, cid) = (self.club().name.clone(), self.club().id);
        let direktor = self.sportdirektor(self.own).map(|d| d.name.clone());
        for p in self.praesidium.iter_mut() {
            let r = p.rolle.min(2) as usize;
            let amt = ["praesident", "sportdirektor", "finanzen"][r]; // roh
            // the same person who writes to us in the inbox (real where known, else the invented office holder)
            let absender = ["Präsidium", "Transferabteilung", "Finanzabteilung"][r]; // roh
            if let Some(n) = direktor.clone().filter(|_| r == 1).or_else(|| crate::vereinsfuehrung::person(&club, crate::vereinsfuehrung::amt(amt))).or_else(|| crate::pool::absender_person(cid, absender).map(|x| x.0)) { p.name = n; }
        }
    }
    /// One person's mood 0–100: the board's confidence, seen through his role and stance.
    pub fn person_stimmung(&self, p: &Person) -> f32 {
        let v = self.mensch.vorstand;
        // the table only counts once a few matches are played
        let gespielt = self.world.table(self.league()).iter().find(|r| r.club == self.own).map_or(0, |r| r.p);
        let ziel = self.club().goal_pos as f32;
        let rank = if gespielt >= 5 { self.world.rank_of(self.own) as f32 } else { ziel };
        let kasse = if self.club().balance >= 0.0 { 4.0 } else { -8.0 };
        let mut m = v + match p.rolle { 1 => (ziel - rank) * 1.5, 2 => kasse, _ => 0.0 };
        m += match p.haltung.as_str() {
            "ehrgeizig" => if rank > ziel { -6.0 } else { 2.0 },
            "sparsam" => kasse,
            "geduldig" => 5.0,
            "investor" => (ziel - rank) * 1.0,
            "fanpraesident" => (self.fans - 50.0) / 5.0,
            _ => 0.0,
        };
        m.clamp(0.0, 100.0)
    }
    /// The side goals of a new season: two from the catalogue, drawn by the stances of the board.
    pub fn nebenziele_setzen(&mut self) {
        let season = self.world.season;
        if self.nebenziele.iter().any(|z| z.season == season) { return; }
        self.praesidium_an();
        let cid = self.club().id.to_string();
        let mut gewicht: Vec<f32> = ZIELE.iter().map(|z| match *z {
            "eigengewaechse" => if self.praesidium.iter().any(|p| p.haltung == "traditionell") { 3.0 } else { 1.0 },
            "gehaltsquote" => if self.praesidium.iter().any(|p| p.haltung == "sparsam") { 3.0 } else { 1.0 },
            "tore" => if self.praesidium.iter().any(|p| p.haltung == "fanpraesident") { 3.0 } else { 1.0 },
            _ => if self.praesidium.iter().any(|p| p.haltung == "investor") { 3.0 } else { 1.0 },
        }).collect();
        for k in 0..f("praesidium", "nebenziele.anzahl") as usize {
            let summe: f32 = gewicht.iter().sum();
            if summe <= 0.0 { break; }
            let mut x = zufall(&["nebenziel", &cid, &season.to_string(), &k.to_string()]) * summe; // roh
            let i = gewicht.iter().position(|&g| { x -= g; x < 0.0 }).unwrap_or(0);
            gewicht[i] = 0.0;
            self.nebenziele.push(Nebenziel { key: ZIELE[i].into(), season });
        }
        for key in self.pokalziele() { self.nebenziele.push(Nebenziel { key, season }); }
    }
    /// The name of a side goal (a cup goal carries its round: "pokal:8").
    pub fn nebenziel_name(&self, key: &str) -> &'static str { crate::inhalt::t(&format!("ui.pr.ziel.{}.name", key.split(':').next().unwrap_or(key))) }
    /// Whether a side goal is met now, and the line that says how far.
    pub fn nebenziel_stand(&self, key: &str) -> (bool, String) {
        let n = |k: &str| f("praesidium", &format!("nebenziele.{k}"));
        if let Some((art, n)) = key.split_once(':') {
            let soll: usize = n.parse().unwrap_or(0);
            let ist = self.pokalrunde(art == "europa"); // roh
            let runde = |x: usize| crate::inhalt::t(&format!("uf.runde.{}", match x { 0 => 0, 1 => 1, 2 => 2, 3..=4 => 4, 5..=8 => 8, 9..=16 => 16, _ => 99 }));
            return ((1..=soll).contains(&ist), crate::tf!("ui.pr.ziel.pokal", runde(soll), runde(ist)));
        }
        match key {
            "eigengewaechse" => {
                let cid = self.club().id;
                let x = self.squad().iter().filter(|&&p| self.world.eigen.get(&self.world.players[p].id) == Some(&cid) && self.saison_bei_uns(p).0 >= 5).count();
                (x as f32 >= n(crate::id("eigengewaechse")), crate::tf!("ui.pr.ziel.eigengewaechse", x, n(crate::id("eigengewaechse"))))
            }
            "gehaltsquote" => {
                let q = (self.gehaelter_netto() / self.umsatz_prognose().max(1.0)) as f32;
                (q <= n(crate::id("gehaltsquote")), crate::tf!("ui.pr.ziel.gehaltsquote", format!("{:.0}", q * 100.0), format!("{:.0}", n(crate::id("gehaltsquote")) * 100.0)))
            }
            "tore" => {
                let (t, s) = self.world.table(self.league()).iter().find(|r| r.club == self.own).map(|r| (r.gf, r.p)).unwrap_or((0, 0));
                let q = t as f32 / s.max(1) as f32;
                (q >= n("tore_je_spiel"), crate::tf!("ui.pr.ziel.tore", format!("{q:.1}"), format!("{:.1}", n("tore_je_spiel"))))
            }
            _ => {
                let a = self.xi.iter().map(|&p| self.world.players[p].age as f32).sum::<f32>() / self.xi.len().max(1) as f32;
                (a <= n(crate::id("altersschnitt")), crate::tf!("ui.pr.ziel.jung", format!("{a:.1}"), format!("{:.1}", n(crate::id("altersschnitt")))))
            }
        }
    }
    /// Season end: each side goal counts for the board's confidence, with its reason.
    pub fn nebenziele_abrechnen(&mut self) -> Vec<(bool, String)> {
        let season = self.world.season;
        let ziele: Vec<String> = self.nebenziele.iter().filter(|z| z.season == season).map(|z| z.key.clone()).collect();
        let mut out = vec![];
        for k in ziele {
            let (ok, zeile) = self.nebenziel_stand(&k);
            let w = f("praesidium", if ok { "nebenziele.erfuellt" } else { "nebenziele.verfehlt" });
            let grund = format!("{}: {zeile}", self.nebenziel_name(&k));
            self.klima(0.0, 0.0, w, &grund);
            out.push((ok, grund));
        }
        self.nebenziele.retain(|z| z.season > season);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vereinstyp_personen_nebenziele() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let streng = |c: &Career| c.ultimatum_schwelle();
        // a big club's board is stricter than a small one's
        c.world.clubs[c.own].rep = 95.0;
        let gross = streng(&c);
        c.world.clubs[c.own].rep = 10.0;
        let klein = streng(&c);
        if c.world.leagues[c.league()].stufe <= 1 { assert!(gross > klein, "{gross} > {klein}"); }
        c.praesidium_an();
        assert_eq!(c.praesidium.len(), 3);
        assert!(c.praesidium.iter().all(|p| !p.name.is_empty()));
        for p in c.praesidium.clone() { let m = c.person_stimmung(&p); assert!((0.0..=100.0).contains(&m)); }
        c.nebenziele_setzen();
        assert!(c.nebenziele.len() >= 2);
        assert_ne!(c.nebenziele[0].key, c.nebenziele[1].key);
        let g0 = c.mensch.gruende.len();
        c.nebenziele_abrechnen();
        assert!(c.nebenziele.is_empty() && c.mensch.gruende.len() >= g0 + 2, "side goals count at season end, each with its reason");
        assert!(c.eskalation() <= 4);
    }
}
