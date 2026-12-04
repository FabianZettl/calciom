//! Redaktions-Feed (texts zeitung_artikel.json / zeitung_marken.json, zt.art.*): articles in the voice of five papers
//! (boulevard, quality paper, local paper, fan forum, ticker), only from real events of the day: our match, a big
//! transfer, a long injury of ours, the table and the top scorer of our league.
use crate::game::{Career, News};

/// The five papers; the ticker has no closing line of its own.
const BLAETTER: [&str; 5] = ["boulevard", "qualitaet", "regional", "fan", "ticker"]; // roh

impl Career {
    /// One variant of `basis` with its {placeholders} filled; variants needing a value we do not have (the stadium name,
    /// for one) are left out. Empty when no variant fits.
    fn zt(&mut self, basis: &str, werte: &[(&str, String)]) -> String {
        let passt: Vec<String> = (0..crate::inhalt::varianten(basis)).map(|i| crate::inhalt::t(&crate::inhalt::variante_key(basis, i)).to_string())
            .filter(|s| !s.is_empty()).map(|s| werte.iter().fold(s, |s, (k, v)| s.replace(&format!("{{{k}}}"), v))).filter(|s| !s.contains('{')).collect();
        if passt.is_empty() { return String::new(); }
        let i = self.variante(basis, passt.len(), basis);
        passt[i].clone()
    }
    /// The paper's name for a paper id.
    pub fn blatt_name(blatt: &str) -> String { crate::inhalt::t(&format!("zt.art.blatt.{blatt}")).to_string() } // roh
    /// A paper chosen for the story (shuffle bag per kind, so the voices take turns).
    fn blatt_fuer(&mut self, art: &str) -> &'static str { BLAETTER[self.variante(&format!("zt_blatt_{art}"), BLAETTER.len(), art)] } // roh
    /// Lead, facts and the paper's closing line of a story kind as one text (`ohne_tore`: the facts line for 0:0).
    fn zt_text(&mut self, art: &str, blatt: &str, werte: &[(&str, String)], ohne_tore: bool) -> String {
        let mut teile = vec![self.zt(&format!("zt.art.{art}.{blatt}.einstieg"), werte)]; // roh
        let fakten = if ohne_tore { format!("zt.art.{art}.fakten_ohne_tore") } else { format!("zt.art.{art}.fakten") }; // roh
        teile.push(self.zt(&fakten, werte));
        teile.push(self.zt(&format!("zt.art.ton.{blatt}.schluss"), werte)); // roh
        teile.retain(|s| !s.is_empty());
        teile.join(" ")
    }
    /// Puts a finished article into the paper (stories of other clubs through the same relevance filter as all news).
    fn artikel(&mut self, blatt: &str, head: String, text: String, eigen: bool) -> bool {
        if head.is_empty() || text.is_empty() || (!eigen && !self.nachricht_relevant(&format!("{head} {text}"))) { return false; }
        self.feed.insert(0, News { day: self.world.day, season: self.world.season, paper: Self::blatt_name(blatt), medium: String::new(), head, text, sammel: None, verein: eigen.then_some(self.own), transfer: false });
        if self.feed.len() > 200 { self.feed.truncate(200); }
        true
    }
    /// A story kind with its own headline: title of the chosen paper (else the quality paper's), lead, facts, close.
    fn zt_artikel(&mut self, art: &str, werte: &[(&str, String)], eigen: bool) -> bool {
        let blatt = self.blatt_fuer(art);
        let mut head = self.zt(&format!("zt.art.{art}.{blatt}.titel"), werte); // roh
        if head.is_empty() { head = self.zt(&format!("zt.art.{art}.qualitaet.titel"), werte); } // roh
        let text = self.zt_text(art, blatt, werte, false);
        self.artikel(blatt, head, text, eigen)
    }

    /// The match report's text in a paper's voice: lead and scorers before the facts of the match, the coach's word after.
    /// Returns the paper's name and the text.
    pub fn redaktion_spiel(&mut self, res: &crate::world::MatchResult, wettbewerb: &str, sachlich: &str) -> (String, String) {
        let (h, a) = (self.world.clubs[res.h].name.clone(), self.world.clubs[res.a].name.clone());
        let ergebnis = format!("{}:{}", res.hg, res.ag);
        let (sieger, verlierer) = if res.hg >= res.ag { (h.clone(), a.clone()) } else { (a.clone(), h.clone()) };
        let schuetzen: Vec<String> = res.events.iter().filter(|e| e.kind == 0).map(|e| format!("{} ({}.)", self.world.players[e.pid].name, e.min)).collect();
        let own = self.club().name.clone();
        let werte = [("heim", h), ("gast", a), ("ergebnis", ergebnis), ("sieger", sieger), ("verlierer", verlierer), ("wettbewerb", wettbewerb.to_string()), ("schuetzen", schuetzen.join(", ")), ("verein", own.clone())]; // roh
        // a rout goes to the boulevard, otherwise the papers take turns
        let blatt = if res.hg.abs_diff(res.ag) >= 3 { "boulevard" } else { self.blatt_fuer("spiel") }; // roh
        let mut text = self.zt_text(crate::id("spiel"), blatt, &werte, schuetzen.is_empty());
        if !sachlich.is_empty() { text = format!("{text}\n\n{sachlich}"); }
        let zitat = self.zt("zt.art.zitat.spiel", &[]);
        let wer = self.zt("zt.art.wer.trainer", &[("verein", own)]); // roh
        if !zitat.is_empty() { text = format!("{text}\n\n„{zitat}“ – {wer}"); }
        (Self::blatt_name(blatt), text)
    }
    /// A long injury of one of ours (two weeks or more) as an article.
    pub fn redaktion_verletzung(&mut self, p: usize, tage: u16) {
        if tage < 14 { return; }
        let dauer = crate::inhalt::t(match tage { 0..=20 => "zt.art.dauer.kurz", 21..=45 => "zt.art.dauer.mittel", 46..=100 => "zt.art.dauer.lang", _ => "zt.art.dauer.sehr_lang" }).to_string();
        let werte = [("name", self.world.players[p].name.clone()), ("verein", self.club().name.clone()), ("dauer", dauer)]; // roh
        let name = werte[0].1.clone();
        if self.zt_artikel(crate::id("verletzung"), &werte, true) && !self.schwerer_ausfall(p) { self.feed_sammeln("n_verletzung", Some(p), &name, &[]); }
    }
    /// Once a day after the market: the day's biggest transfer (if it is big enough to be news), on Mondays the table
    /// of our league, on Thursdays its top scorer (from five goals).
    pub fn redaktion_tag(&mut self) {
        let ab = crate::regeln::f("medien", "relevanz.geruecht_ab_mio") as f64 * 1e6;
        if let Some(&(p, von, nach, _)) = self.welt_tag.iter().filter(|x| x.3 >= ab).max_by(|a, b| a.3.partial_cmp(&b.3).unwrap()) {
            let werte = [("name", self.world.players[p].name.clone()), ("von", self.world.clubs[von].name.clone()), ("nach", self.world.clubs[nach].name.clone())]; // roh
            self.zt_artikel(crate::id("wechsel"), &werte, von == self.own || nach == self.own);
        }
        let l = self.club().league;
        let tab = self.world.table(l);
        if tab.first().map_or(true, |r| r.p == 0) { return; }
        let wd = crate::date::weekday(self.world.day);
        if wd == 0 {
            let n = |i: usize| tab.get(i).map(|r| self.world.clubs[r.club].name.clone()).unwrap_or_default();
            let werte = [(crate::id("liga"), self.world.leagues[l].name.clone()), (crate::id("erster"), n(0)), ("spitze_zwei", n(1)), (crate::id("spitze"), [n(0), n(1), n(2)].join(", ")), ("punkte_erster", tab[0].pts.to_string()),
                ("verein", self.club().name.clone()), ("platz", self.world.rank_of(self.own).to_string())]; // roh
            self.zt_artikel(crate::id("tabelle"), &werte, true);
        } else if wd == 3 {
            let teams = self.world.leagues[l].teams.clone();
            let best = self.world.players.iter().filter(|pl| pl.team >= 0 && teams.contains(&(pl.team as usize))).max_by_key(|pl| pl.goals);
            if let Some(pl) = best.filter(|pl| pl.goals >= 5) {
                let werte = [("name", pl.name.clone()), ("verein", self.world.clubs[pl.team as usize].name.clone()), ("tore", pl.goals.to_string())]; // roh
                self.zt_artikel(crate::id("rekord"), &werte, true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::game::Career;
    #[test]
    fn artikel_aus_echten_ereignissen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        // placeholders all filled, variants needing unknown values left out
        let t = c.zt("zt.art.spiel.fakten", &[("schuetzen", "A (3.)".into())]);
        assert!(t.contains("A (3.)") && !t.contains('{'), "{t}");
        assert!(c.zt("zt.art.foto.stadion", &[]).is_empty(), "no stadium name, no stadium caption");
        let p = c.world.clubs[0].squad[0];
        let n = c.feed.len();
        c.redaktion_verletzung(p, 30);
        assert_eq!(c.feed.len(), n + 1);
        let a = &c.feed[0];
        assert!(!a.head.is_empty() && a.text.contains(&c.world.players[p].name) && !a.text.contains('{'), "{} / {}", a.head, a.text);
        c.redaktion_verletzung(p, 3);
        assert_eq!(c.feed.len(), n + 1, "short knocks are no story");
    }
}
