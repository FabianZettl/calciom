//! One message for several players (Fabian 29.11.): the same kind of message on the same day becomes one, "Müller,
//! Meier und Kaya debütieren", with every player's own text in it. Inbox, paper and full-screen moments share it.
//! Messages that need an answer of their own stay apart, and so does a starter's long injury (`schwerer_ausfall`).
use crate::game::*;
use crate::meilensteine::Feier;
use serde::{Deserialize, Serialize};

/// One player's part of a collected message.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Teil { pub name: String, pub pid: Option<usize>, pub text: String, pub gewicht: f32 }

/// What a message collects: its kind (text key `ui.sammel.<art>`), the title's values after the names, the players.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sammel { pub art: String, pub key: String, pub args: Vec<String>, pub teile: Vec<Teil> }

impl Sammel {
    /// The other's players join (the most important first). `None` stays apart: another kind, or the same player again.
    fn passt(&self, o: &Sammel) -> bool { self.art == o.art && self.args == o.args && !o.teile.iter().any(|x| self.teile.iter().any(|y| y.name == x.name && y.pid == x.pid)) }
    fn dazu(&mut self, o: Sammel) {
        self.teile.extend(o.teile);
        self.teile.sort_by(|a, b| b.gewicht.total_cmp(&a.gewicht));
    }
    pub fn mehrere(&self) -> bool { self.teile.len() > 1 }
    pub fn spieler(&self) -> Vec<usize> { self.teile.iter().filter_map(|x| x.pid).collect() }
    fn titel(&self) -> String {
        let namen: Vec<&str> = self.teile.iter().map(|x| x.name.as_str()).collect();
        let mut werte = vec![aufzaehlung(&namen)];
        werte.extend(self.args.iter().cloned());
        crate::inhalt::tf(&self.key, &werte)
    }
    /// Every player's own text under the other, nobody left out.
    fn text(&self) -> String {
        let trenner = if self.teile.iter().any(|x| x.text.contains('\n')) { crate::id("\n\n") } else { crate::id("\n") };
        self.teile.iter().map(|x| x.text.as_str()).collect::<Vec<_>>().join(trenner)
    }
}

/// "A", "A und B", "A, B, C und D", from five on "A, B, C und 2 weitere".
pub fn aufzaehlung(namen: &[&str]) -> String {
    match namen {
        [] => String::new(),
        [a] => a.to_string(),
        [vorn @ .., letzter] if namen.len() <= 4 => {
            // Spanish: "y" becomes "e" before an i sound
            let l = letzter.to_lowercase();
            let e = ["i", "í", "hi", "hí"].iter().any(|x| l.starts_with(x)) && !l.starts_with("hie") && !l.starts_with("ia") && !l.starts_with("io"); // roh
            crate::tf!(if e { "ui.sammel.und_i" } else { "ui.sammel.und" }, vorn.join(", "), letzter)
        }
        _ => crate::tf!("ui.sammel.weitere", namen[..3].join(", "), namen.len() - 3),
    }
}

impl Career {
    fn sammel_neu(&self, art: &str, pid: Option<usize>, name: &str, titel: &str, text: &str, args: &[String]) -> Sammel {
        // the longest injury first, otherwise the strongest player
        let gewicht = pid.map_or(0.0, |p| { let pl = &self.world.players[p]; if art.contains(crate::id("verletzung")) { pl.inj as f32 } else { pl.ovr } });
        let text = if text.is_empty() { titel.to_string() } else if text.contains(name) { text.to_string() } else { format!("{name}: {text}") };
        Sammel { art: art.into(), key: String::new(), args: args.to_vec(), teile: vec![Teil { name: name.into(), pid, text, gewicht }] }
    }
    /// `neu` joins `alt`: the collected title is drawn once from its shuffle bag and then stays.
    fn sammel_vereinen(&mut self, alt: Sammel, neu: Sammel) -> (Sammel, String, String) {
        let mut s = alt;
        if s.key.is_empty() { s.key = self.vkey(&format!("ui.sammel.{}", s.art), &neu.teile[0].name); }
        s.dazu(neu);
        let (titel, text) = (s.titel(), s.text());
        (s, titel, text)
    }
    /// The newest inbox message is of kind `art` about this player: an unread one of the same kind and day joins it.
    pub fn msg_sammeln(&mut self, art: &str, pid: Option<usize>, name: &str) {
        let Some(m) = self.inbox.first() else { return };
        let neu = self.sammel_neu(art, pid, name, &m.title, &m.body, &[]);
        let (tag, season) = (m.day, m.season);
        let Some(i) = (1..self.inbox.len()).find(|&i| { let o = &self.inbox[i]; !o.read && o.day == tag && o.season == season && o.sammel.as_ref().is_some_and(|s| s.passt(&neu)) }) else { self.inbox[0].sammel = Some(neu); return };
        let alt = self.inbox.remove(i);
        let (s, titel, text) = self.sammel_vereinen(alt.sammel.unwrap_or_default(), neu);
        let m = &mut self.inbox[0];
        m.title = titel;
        m.body = text;
        m.spieler = s.spieler();
        m.stufe = m.stufe.max(alt.stufe);
        m.pflicht = m.pflicht.max(alt.pflicht);
        m.action = Action::None; // a single player's profile button; the names in the text are links
        m.sammel = Some(s);
    }
    /// A headline about one player of `verein` (the relevance filter goes by the club); another of the same kind (and club, `args`) from today joins it.
    pub fn news_sammeln(&mut self, art: &str, verein: usize, pid: Option<usize>, name: &str, args: &[String], head: &str, text: &str) {
        if self.news_verein(verein, head, text) { self.feed_sammeln(art, pid, name, args); }
    }
    /// The newest article is of kind `art` about this player.
    pub fn feed_sammeln(&mut self, art: &str, pid: Option<usize>, name: &str, args: &[String]) {
        let Some(n) = self.feed.first() else { return };
        let neu = self.sammel_neu(art, pid, name, &n.head, &n.text, args);
        let (tag, season) = (n.day, n.season);
        let Some(i) = (1..self.feed.len()).find(|&i| { let o = &self.feed[i]; o.day == tag && o.season == season && o.sammel.as_ref().is_some_and(|s| s.passt(&neu)) }) else { self.feed[0].sammel = Some(neu); return };
        let alt = self.feed.remove(i);
        let (s, head, text) = self.sammel_vereinen(alt.sammel.unwrap_or_default(), neu);
        let n = &mut self.feed[0];
        n.head = head;
        n.text = text;
        n.sammel = Some(s);
    }
    /// A full-screen moment about one player; a waiting one of the same kind and day takes him in instead.
    pub fn feier_sammeln(&mut self, art: &str, mut f: Feier) {
        let Some(p) = f.spieler else { self.feiern.push(f); return };
        let name = self.world.players[p].name.clone();
        let neu = self.sammel_neu(art, Some(p), &name, &f.titel, &f.text, &[]);
        f.tag = self.abs();
        let Some(i) = self.feiern.iter().position(|o| o.tag == f.tag && o.sammel.as_ref().is_some_and(|s| s.passt(&neu))) else { f.sammel = Some(neu); self.feiern.push(f); return };
        let alt = self.feiern[i].sammel.take().unwrap_or_default();
        let (s, titel, text) = self.sammel_vereinen(alt, neu);
        let o = &mut self.feiern[i];
        o.titel = titel;
        o.text = text;
        o.spieler = s.spieler().first().copied();
        o.stimmen.clear(); // the voices speak about one player
        o.sammel = Some(s);
    }
    /// A key player (captain to starter) out for weeks: his injury keeps its own message, article and full screen.
    pub fn schwerer_ausfall(&self, p: usize) -> bool {
        let pl = &self.world.players[p];
        pl.team == self.own as i32 && pl.inj as f32 >= crate::regeln::f("medizin", "einzeln_ab_tagen") && ((pl.ps.an && pl.ps.rolle <= 3) || self.xi.contains(&p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") }
    /// A player of the squad gets an injury message like the real ones.
    fn verletzt(c: &mut Career, p: usize, tage: u16) {
        c.world.players[p].inj = tage;
        let n = c.world.players[p].name.clone();
        c.msg(1, "Arzt", &format!("Einzeln {n}"), &format!("{n} fehlt {tage} Tage."), Action::Report { pid: p });
        c.meldung_art(crate::pages::Art::Verletzung, vec![p]);
        if !c.schwerer_ausfall(p) { c.msg_sammeln("verletzung", Some(p), &n); }
    }
    /// Three bench players: no starters, so nothing stays apart.
    fn bank(c: &mut Career, n: usize) -> Vec<usize> {
        let v: Vec<usize> = c.squad().into_iter().rev().take(n).collect();
        c.xi.retain(|p| !v.contains(p));
        for &p in &v { c.world.players[p].ps.rolle = 6; }
        v
    }

    #[test]
    fn namen_aufgezaehlt() {
        let z = |n: &[&str]| aufzaehlung(n);
        assert_eq!(z(&[]), "");
        assert_eq!(z(&["A"]), "A");
        assert_eq!(z(&["A", "B"]), crate::tf!("ui.sammel.und", "A", "B"));
        assert_eq!(z(&["A", "B", "C", "D"]), crate::tf!("ui.sammel.und", "A, B, C", "D"));
        // never "and 1 more": five names are the first shortened list
        assert_eq!(z(&["A", "B", "C", "D", "E"]), crate::tf!("ui.sammel.weitere", "A, B, C", 2));
        use crate::inhalt::{tf_in, Sprache};
        let w = ["A".to_string(), "Iker".to_string()];
        assert_eq!(tf_in(Sprache::De, "ui.sammel.und", &w), "A und Iker");
        assert_eq!(tf_in(Sprache::Es, "ui.sammel.und", &w), "A y Iker");
        assert_eq!(tf_in(Sprache::Es, "ui.sammel.und_i", &w), "A e Iker");
    }
    /// Every collected kind has a text with the names in every language, in German and English the same variants.
    #[test]
    fn texte_in_allen_sprachen() {
        let datei = |s: &str| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/assets/texte/ui.{s}.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap() };
        let alle: Vec<serde_json::Value> = ["de", "en", "es", "fr", "it", "el"].iter().map(|s| datei(s)).collect();
        let keys: Vec<&String> = alle[0].as_object().unwrap().keys().filter(|k| k.starts_with("ui.sammel.")).collect();
        for k in &keys { for (i, v) in alle.iter().enumerate() { assert!(v[k.as_str()].as_str().is_some_and(|x| x.contains("%1")), "{k} in language {i}"); } }
        for id in crate::mensch::arr("meilensteine", "spieler").iter().filter_map(|m| m["id"].as_str()) { assert!(alle[0].get(format!("ui.sammel.{id}")).is_some(), "milestone {id}"); }
        // every kind used in the code has its text
        for e in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap().flatten().filter(|e| e.path().is_file() && !e.path().ends_with("sammeln.rs")) {
            let t = std::fs::read_to_string(e.path()).unwrap();
            for r in t.split("_sammeln(").skip(1) {
                let r = r.trim_start_matches("crate::id(");
                let Some(art) = r.strip_prefix('"').and_then(|x| x.split('"').next()) else { continue };
                assert!(alle[0].get(format!("ui.sammel.{art}")).is_some(), "{:?}: {art}", e.path());
            }
        }
    }
    #[test]
    fn einer_bleibt_wie_er_war() {
        let mut c = karriere();
        let p = bank(&mut c, 1)[0];
        verletzt(&mut c, p, 5);
        assert!(c.inbox[0].title.starts_with("Einzeln"));
        assert!(c.inbox[0].action == Action::Report { pid: p });
        assert!(!c.inbox[0].sammel.as_ref().unwrap().mehrere());
    }
    #[test]
    fn mehrere_werden_eine_nachricht() {
        let mut c = karriere();
        let v = bank(&mut c, 6);
        let n0 = c.inbox.len();
        for (k, &p) in v.iter().enumerate() { verletzt(&mut c, p, 3 + k as u16 * 2); }
        assert_eq!(c.inbox.len(), n0 + 1, "one message for six");
        let m = c.inbox[0].clone();
        for &p in &v { assert!(m.body.contains(&c.world.players[p].name), "nobody is hidden: {}", m.body); }
        assert_eq!(m.spieler.len(), 6);
        assert_eq!(m.spieler[0], v[5], "the longest injury first");
        assert!(m.title.contains(&c.world.players[v[5]].name) && m.title.contains('3'), "{}", m.title);
        assert!(m.action == Action::None);
        assert!(m.id == c.msg_id && !m.read);
    }
    #[test]
    fn getrennt_bleiben_tag_art_gelesen_und_derselbe() {
        let mut c = karriere();
        let v = bank(&mut c, 4);
        verletzt(&mut c, v[0], 3);
        let n = c.inbox.len();
        c.inbox[0].read = true;
        verletzt(&mut c, v[1], 3);
        assert_eq!(c.inbox.len(), n + 1, "a read message stays as it was read");
        c.world.day += 1;
        verletzt(&mut c, v[2], 3);
        assert_eq!(c.inbox.len(), n + 2, "another day");
        let name = c.world.players[v[3]].name.clone();
        c.msg(1, "x", "Umschulung", &name, Action::None);
        c.msg_sammeln("umschulung_fertig", Some(v[3]), &name);
        assert_eq!(c.inbox.len(), n + 3, "another kind");
        let name = c.world.players[v[2]].name.clone();
        c.msg(1, "x", "Noch einmal", &name, Action::None);
        c.msg_sammeln("verletzung", Some(v[2]), &name);
        assert_eq!(c.inbox.len(), n + 4, "the same player is not counted twice");
    }
    /// A starter out for weeks keeps his own message and full screen, the knocks of the others are collected.
    #[test]
    fn schwere_verletzung_bleibt_einzeln() {
        let mut c = karriere();
        c.world.day = 45; // in the season: the full screen needs a missed match, and the leagues start late in August
        let v = bank(&mut c, 2);
        let star = *c.xi.first().unwrap_or(&c.squad()[0]);
        c.world.players[star].ps.an = true;
        c.world.players[star].ps.rolle = 2;
        let (n, f) = (c.inbox.len(), c.feiern.len());
        for (p, t) in [(v[0], 20), (star, 90), (v[1], 20)] { verletzt(&mut c, p, t); }
        assert_eq!(c.inbox.len(), n + 2);
        let name = c.world.players[star].name.clone();
        assert!(c.inbox.iter().any(|m| m.title == format!("Einzeln {name}")));
        assert_eq!(c.feiern.len() - f, 2);
        assert!(c.feiern.iter().any(|x| x.spieler == Some(star) && x.sammel.is_none()));
    }
    #[test]
    fn vollbild_eines_fuer_alle() {
        let mut c = karriere();
        let v = bank(&mut c, 3);
        c.feiern.clear();
        for &p in &v { c.world.players[p].susp = 1; c.feier_ausfall(p, true); c.feier_ausfall(p, true); }
        assert_eq!(c.feiern.len(), 1);
        let s = c.feiern[0].sammel.clone().unwrap();
        assert_eq!(s.teile.len(), 3);
        for &p in &v { assert!(c.feiern[0].text.contains(&c.world.players[p].name)); }
        // another day is another moment, also when the first one was not closed yet
        c.world.day += 1;
        let q = c.squad()[0];
        c.world.players[q].susp = 1;
        c.feier_ausfall(q, true);
        assert_eq!(c.feiern.len(), 2);
    }
    #[test]
    fn schlagzeile_je_verein() {
        let mut c = karriere();
        let v = bank(&mut c, 3);
        let (a, b) = (c.world.clubs[c.own].name.clone(), c.world.clubs[1].name.clone());
        let n0 = c.feed.len();
        for (p, club) in [(v[0], &a), (v[1], &a), (v[2], &b)] {
            let n = c.world.players[p].name.clone();
            c.news_sammeln("n_verlaengert", if club == &a { 0 } else { 1 }, Some(p), &n, &[club.clone()], &format!("{n} verlängert bei {club}"), "");
        }
        assert!(c.feed.len() - n0 <= 2, "one per club");
        let f = c.feed.iter().find(|f| f.sammel.as_ref().is_some_and(|s| s.mehrere())).unwrap();
        assert!(f.head.contains(&a));
        for &p in &v[..2] { assert!(f.head.contains(&c.world.players[p].name) && f.text.contains(&c.world.players[p].name), "{} / {}", f.head, f.text); }
    }
    /// Headlines without a club name: ours are printed and shown, so are clubs the paper covers, the rest stays out.
    #[test]
    fn schlagzeile_ohne_vereinsnamen() {
        let mut c = karriere();
        let p = c.squad()[0];
        let n = c.world.players[p].name.clone();
        c.feed.clear();
        c.news(&format!("{n} streikt"), "");
        assert!(c.feed.is_empty(), "by the headline alone nobody knows the club");
        c.news_eigen(&format!("{n} streikt"), "x");
        assert_eq!(c.feed.len(), 1);
        let a = c.feed[0].clone();
        assert!(c.artikel_relevant(&a), "and the press page shows it");
        assert!(a.betrifft(c.own, &c.club().name.clone()));
        // a club far away: neither its name nor its number gets in
        let ids: Vec<usize> = (0..c.world.clubs.len()).filter(|&k| k != c.own).collect();
        let mut drin = 0;
        for k in ids {
            let name = c.world.clubs[k].name.clone();
            let per_id = c.verein_relevant(k);
            if per_id { drin += 1; assert!(c.nachricht_relevant(&name), "the number never lets in more than the name: {name}"); }
            c.feed.clear();
            assert_eq!(c.news_verein(k, "Jemand beendet seine Karriere", ""), per_id);
            assert_eq!(c.feed.len(), per_id as usize);
        }
        assert!(drin > 0);
        // whatever is not in the list of covered names stays out
        c.rel_cache.1.retain(|x| x == &c.world.clubs[c.own].name);
        let fremd = (0..c.world.clubs.len()).find(|&k| c.world.clubs[k].name != c.world.clubs[c.own].name).unwrap();
        c.feed.clear();
        assert!(!c.news_verein(fremd, "Jemand beendet seine Karriere", "") && c.feed.is_empty());
    }
    /// The real paths: a first call-up and a promoted talent are in the paper.
    #[test]
    fn nominierung_und_hochzug_in_der_zeitung() {
        let mut c = karriere();
        let v = c.squad()[..2].to_vec();
        c.feed.clear();
        c.laenderspiel_folgen(&v.iter().map(|&p| (p, true, true, false, 0, 0)).collect::<Vec<_>>());
        assert_eq!(c.feed.iter().filter(|n| n.sammel.as_ref().is_some_and(|s| s.art == "n_nominiert" && s.teile.len() == 2)).count(), 1);
        for &p in &v { assert!(c.feed[0].head.contains(&c.world.players[p].name), "{}", c.feed[0].head); }
        let j = c.squad()[2];
        c.world.players[j].youth = 19;
        c.feed.clear();
        c.promote(j);
        assert!(c.feed.iter().any(|n| n.sammel.as_ref().is_some_and(|s| s.art == "n_aufgerueckt")));
    }
    /// Loans: ours coming back are news, another club's are not.
    #[test]
    fn leihrueckkehr_nur_eigene() {
        let mut c = karriere();
        let eigen = c.squad()[0];
        let fremd = c.world.clubs[1].squad[0];
        for (p, von, bei) in [(eigen, 0usize, 2usize), (fremd, 1, 2)] {
            c.world.clubs[von].squad.retain(|&x| x != p);
            c.world.clubs[bei].squad.push(p);
            c.world.players[p].team = bei as i32;
            c.world.players[p].leihe = Some(crate::transfer::Leihe { von, bis: 0, anteil: 1.0, option: 0.0, spielzeit: false, grund: String::new(), start: 60.0, bis_tag: 1, pflicht: false, gebuehr: 0.0, beginn: 0 });
        }
        c.world.day = 10;
        c.feed.clear();
        c.leihen_tag();
        assert_eq!(c.feed.len(), 1, "{:?}", c.feed.iter().map(|n| &n.head).collect::<Vec<_>>());
        assert!(c.feed[0].head.contains(&c.world.players[eigen].name));
    }
    /// The real path: two newcomers make their debut on the same day, one message.
    #[test]
    fn zwei_debuets() {
        let mut c = karriere();
        c.spieler_meilensteine();
        let neu: Vec<usize> = c.world.clubs[1].squad.iter().copied().filter(|&p| c.world.players[p].youth == 0).take(2).collect();
        for &p in &neu { c.world.clubs[1].squad.retain(|&x| x != p); c.world.clubs[0].squad.push(p); let pl = &mut c.world.players[p]; pl.team = 0; pl.apps = 0; pl.goals = 0; pl.profil.laufbahn.clear(); pl.profil.laenderspiele = 0; }
        c.spieler_meilensteine();
        let n = c.inbox.len();
        for &p in &neu { c.world.players[p].apps = 1; }
        c.spieler_meilensteine();
        assert_eq!(c.inbox.len(), n + 1, "{:?}", c.inbox.iter().map(|m| &m.title).collect::<Vec<_>>());
        assert_eq!(c.inbox[0].art, "meilenstein");
        for &p in &neu { assert!(c.inbox[0].title.contains(&c.world.players[p].name)); }
        // and it survives a save
        let m: Msg = serde_json::from_str(&serde_json::to_string(&c.inbox[0]).unwrap()).unwrap();
        assert_eq!(m.sammel.unwrap().teile.len(), 2);
    }
}
