//! Bans per competition (Fabian 01.12.): a red card counts in the competition it was shown in. Bans are served and block
//! only there. Keys: "liga" (every league and its title round / play-offs, so a ban follows through promotion and a
//! transfer), "uefa" (the three European cups and their Super Cup), "test" (friendlies), else the cup's own key.
//! `Player::susp` stays the general ban for the next match, whatever it is (strike, left out, fifth yellow).
use crate::game::{Career, Wo};
use crate::world::{Profil, World};

/// Yellow cards and bans of a league (ligaregeln.toml `gelb`) or a cup (pokalregeln.toml `gelb`); without an entry every
/// fifth bans for one match.
#[derive(serde::Deserialize, Clone, Debug)]
pub struct Gelb {
    /// the yellows that ban, the matches of each ban (1 without an entry), and the club's league match up to which each counts
    pub schwelle: Vec<u8>,
    #[serde(default)] pub spiele: Vec<u8>,
    #[serde(default)] pub bis: Vec<usize>,
    /// after the last one every `je`-th bans for one match, 0: no more
    #[serde(default)] pub je: u8,
    /// the yellows (not the bans) expire: at the split, with the end of each tournament of a season, in a cup when a round
    /// with so many clubs is drawn; `ende`: from a round with so many clubs on a yellow bans no more
    #[serde(default)] pub split_loescht: bool,
    #[serde(default)] pub turnier_loescht: bool,
    #[serde(default)] pub loeschen: Vec<usize>,
    #[serde(default)] pub ende: usize,
}
impl Gelb {
    /// Matches the `n`-th yellow bans for, in the club's `spiel`-th match.
    pub fn sperre(&self, n: u8, spiel: usize) -> u8 {
        if let Some(i) = self.schwelle.iter().position(|&x| x == n) { return if self.bis.get(i).is_some_and(|&b| spiel > b) { 0 } else { self.spiele.get(i).copied().unwrap_or(1) }; }
        let l = self.schwelle.last().copied().unwrap_or(0);
        (self.je > 0 && n > l && (n - l) % self.je == 0) as u8
    }
}

impl Profil {
    /// A yellow card in competition `wb`: counted there, how many he has now.
    pub fn gelbe_dazu(&mut self, wb: &str) -> u8 {
        match self.gelbe.iter_mut().find(|g| g.0 == wb) { Some(g) => { g.1 += 1; g.1 } None => { self.gelbe.push((wb.to_string(), 1)); 1 } }
    }
    pub fn sperre_dazu(&mut self, wb: &str, n: u8) {
        if n == 0 { return; }
        match self.sperren.iter_mut().find(|s| s.0 == wb) { Some(s) => s.1 += n, None => self.sperren.push((wb.to_string(), n)) }
    }
    /// One match of competition `wb` is over: one match of that ban is served.
    pub fn sperre_abbauen(&mut self, wb: &str) {
        if let Some(s) = self.sperren.iter_mut().find(|s| s.0 == wb) { s.1 = s.1.saturating_sub(1); }
        self.sperren.retain(|s| s.1 > 0);
    }
}

impl World {
    /// Matches the player's `n`-th yellow in competition `wb` bans for, shown on day `tag`. UEFA: the fourth, then every
    /// second (6th, 8th …), new in 2026/27 (uefa.com, 9.12.2026), in the qualifying rounds still the 3rd, 5th, 7th;
    /// friendlies never; leagues and cups by their rules (`Gelb`).
    pub fn gelb_spiele(&self, p: usize, wb: &str, n: u8, tag: u32) -> u8 {
        let Some(c) = self.players.get(p).filter(|x| x.team >= 0).map(|x| x.team as usize) else { return 0 };
        let runde = |x: &crate::cups::Cup| x.fx.iter().find(|f| f.f.day == tag && (f.f.h == c || f.f.a == c)).map(|f| f.stage);
        let fuenf = Gelb { schwelle: vec![5], spiele: vec![], bis: vec![], je: 5, split_loescht: false, turnier_loescht: false, loeschen: vec![], ende: 0 };
        if wb == "test" { return 0; } // roh
        if wb == "uefa" { // roh
            let quali = self.cups.iter().any(|x| (1..=3).contains(&x.kind) && runde(x).is_some_and(|s| (10..20).contains(&s)));
            return if quali { n >= 3 && n % 2 == 1 } else { n >= 4 && n % 2 == 0 } as u8;
        }
        if let Some(key) = wb.strip_prefix("pokal:") { // roh
            let Some(x) = self.cups.iter().find(|x| x.kind == 0 && (x.key == key || x.key.is_empty() && x.name == key)) else { return fuenf.sperre(n, 0) };
            let Some(g) = crate::pokalregeln::regel_von(x).and_then(|r| r.gelb.as_ref()) else { return fuenf.sperre(n, 0) };
            let spaet = g.ende > 0 && runde(x).is_some_and(|s| s >= 20 && !x.kommen_noch(s) && x.fx.iter().filter(|f| f.stage == s && f.leg <= 1).count() * 2 <= g.ende);
            return if spaet { 0 } else { g.sperre(n, 0) };
        }
        let l = self.clubs[c].league;
        let Some(g) = self.leagues.get(l).and_then(|_| self.regel_liga(l)).and_then(|r| r.gelb.as_ref()) else { return fuenf.sperre(n, 0) };
        g.sperre(n, if g.bis.is_empty() { 0 } else { self.leagues[l].fixtures.iter().filter(|f| f.hg >= 0 && f.day <= tag && (f.h == c || f.a == c)).count() })
    }
    /// The yellows of competition `wb` expire for these clubs (None: for all); a ban already given stays.
    pub fn gelbe_loeschen(&mut self, wb: &str, clubs: Option<&[usize]>) {
        for p in self.players.iter_mut().filter(|p| clubs.is_none_or(|c| p.team >= 0 && c.contains(&(p.team as usize)))) { p.profil.gelbe.retain(|g| g.0 != wb); }
    }
    /// The UEFA yellows expire before the league phase and after the quarter-finals; a ban already given stays.
    pub fn uefa_gelbe_verfallen(&mut self, clubs: Option<&[usize]>) { self.gelbe_loeschen(crate::id("uefa"), clubs); }
    pub fn sperr_key(&self, wo: Wo) -> String {
        let Wo::Pokal(ci) = wo else { return crate::id("liga").into() };
        let c = &self.cups[ci];
        match c.kind {
            1..=3 => crate::id("uefa").into(),
            4 | 5 => crate::id("liga").into(),
            6 => crate::id("test").into(),
            // the UEFA Super Cup has neither key nor country
            _ if c.key.is_empty() && c.country.is_empty() => crate::id("uefa").into(),
            _ => format!("pokal:{}", if c.key.is_empty() { &c.name } else { &c.key }), // roh
        }
    }
    /// The club's match of today or the next one to come, or (`zurueck`) the last one played.
    fn spiel_von(&self, c: usize, zurueck: bool) -> Option<Wo> {
        let dabei = |f: &crate::world::Fixture| (f.h == c || f.a == c) && if zurueck { f.hg >= 0 && f.day <= self.day } else { f.hg < 0 && f.day >= self.day };
        let liga = self.leagues.iter().enumerate().flat_map(|(l, x)| x.fixtures.iter().map(move |f| (Wo::Liga(l), f)));
        let pokal = self.cups.iter().enumerate().flat_map(|(ci, x)| x.fx.iter().map(move |f| (Wo::Pokal(ci), &f.f)));
        let alle = liga.chain(pokal).filter(|x| dabei(x.1));
        if zurueck { alle.max_by_key(|x| x.1.day) } else { alle.min_by_key(|x| x.1.day) }.map(|x| x.0)
    }
    /// Banned for his club's next match (today's included)?
    pub fn gesperrt(&self, p: usize) -> bool {
        let pl = &self.players[p];
        if pl.susp > 0 { return true; }
        if pl.profil.sperren.is_empty() || pl.team < 0 { return false; }
        self.spiel_von(pl.team as usize, false).is_some_and(|wo| { let k = self.sperr_key(wo); pl.profil.sperren.iter().any(|s| s.0 == k) })
    }
    /// Fit, not banned for his club's next match and not away with a national team.
    pub fn verfuegbar(&self, p: usize) -> bool { self.players[p].inj == 0 && !self.gesperrt(p) && self.abgestellt_bis(p).is_none() }
    fn wb_name<'a>(&'a self, k: &'a str) -> (&'static str, &'a str) {
        match k.strip_prefix("pokal:") { // roh
            None => (match k { "liga" => "liga", "uefa" => "uefa", "test" => "test", _ => "allg" }, ""), // roh
            Some(key) => ("pokal", self.cups.iter().find(|c| c.key == key || c.name == key).map_or(key, |c| &c.name)), // roh
        }
    }
    /// His yellow cards of the season by competition: "League 3, FA Cup 1".
    pub fn gelbe_text(&self, p: usize) -> String {
        self.players[p].profil.gelbe.iter().map(|(k, n)| { let (art, name) = self.wb_name(k); crate::tf!(&format!("ui.sperre.gelb_{art}"), n, name) }).collect::<Vec<_>>().join(", ")
    }
    /// His open bans in words: "1 league match, 2 cup matches (FA Cup)".
    pub fn sperren_text(&self, p: usize) -> String {
        let wort = |art: &str, n: u8, wb: &str| if n == 1 { crate::tf!(&format!("ui.sperre.{art}_1"), wb) } else { crate::tf!(&format!("ui.sperre.{art}_n"), n, wb) };
        let pl = &self.players[p];
        let mut v: Vec<String> = pl.profil.sperren.iter().map(|(k, n)| { let (art, name) = self.wb_name(k); wort(art, *n, name) }).collect();
        if pl.susp > 0 { v.push(wort("allg", pl.susp, "")); } // roh
        v.join(", ")
    }
    /// Saves from before: an open ban goes to the competition of the club's last match; none played: it stays general.
    pub fn sperren_nachtragen(&mut self) {
        if self.sperren_an { return; }
        self.sperren_an = true;
        for p in 0..self.players.len() {
            // the season's yellows so far belong to the league
            let y = self.players[p].yellow;
            if y > 0 { self.players[p].profil.gelbe = vec![(crate::id("liga").into(), y)]; }
            let pl = &self.players[p];
            // a player on strike is kept out by the strike, not by a card
            if pl.susp == 0 || pl.team < 0 || pl.ps.streik >= 3 { continue; }
            let Some(wo) = self.spiel_von(pl.team as usize, true) else { continue };
            let k = self.sperr_key(wo);
            let pl = &mut self.players[p];
            let n = std::mem::take(&mut pl.susp);
            pl.profil.sperre_dazu(&k, n);
        }
    }
}

impl Career {
    /// The tooltip of a suspension mark: how many matches and where, and the yellows by competition.
    pub fn sperr_hinweis(&self, p: usize) -> Option<String> {
        let t = self.world.sperren_text(p);
        (!t.is_empty()).then(|| self.gelb_zusatz(p, crate::tf!("ui.sperre.hinweis", t)))
    }
    /// `vor` and, when he has any, a line with his yellow cards by competition.
    pub fn gelb_zusatz(&self, p: usize, vor: String) -> String {
        let g = self.world.gelbe_text(p);
        if g.is_empty() { vor } else if vor.is_empty() { crate::tf!("ui.sperre.gelbe", g) } else { format!("{vor}\n{}", crate::tf!("ui.sperre.gelbe", g)) }
    }
}

#[cfg(test)]
mod tests {
    use crate::cups::{Cup, CupFx};
    use crate::game::*;
    use crate::world::{Fixture, MatchEvent, MatchResult};

    fn res(h: usize, a: usize, rot: Option<usize>) -> MatchResult {
        MatchResult { h, a, events: rot.into_iter().map(|pid| MatchEvent { min: 80, side: 0, kind: 3, pid, pid2: None }).collect(), minutes: rot.into_iter().map(|p| (p, 80)).collect(), ..Default::default() }
    }
    /// A world where club 2 meets club 1 in the league on day 10 and in a cup on day 13.
    fn welt() -> (Career, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test");
        let l = c.league();
        c.world.day = 10;
        for x in c.world.leagues.iter_mut() { x.fixtures.clear(); }
        c.world.cups.clear();
        let f = |day| Fixture { day, h: 2, a: 1, hg: -1, ag: -1, zeit: 0 };
        let (f1, f2, f3) = (f(10), f(13), f(17));
        c.world.leagues[l].fixtures = vec![f1, f3];
        c.world.cups.push(Cup { name: "FA Cup".into(), key: "K".into(), kind: 0, country: "X".into(), teams: vec![2, 1], fx: vec![CupFx { f: f2, stage: 34, leg: 0, neutral: true, pens: None, et: false, remis: 0 }], stage: 20, alive: vec![], winner: None, days: vec![], lauf: None });
        let p = c.squad()[0];
        c.world.players[p].inj = 0;
        c.world.players[p].susp = 0;
        (c, l, p)
    }
    /// Fabian 01.12.: a league ban does not block the cup match and only a league match serves it.
    #[test]
    fn ligasperre_gilt_nur_in_der_liga() {
        let (mut c, l, p) = welt();
        c.world.apply_result(l, 0, &res(2, 1, Some(p)));
        assert_eq!(c.world.players[p].profil.sperren, vec![("liga".to_string(), 1)]);
        // the next match is the cup: free to play
        c.world.day = 13;
        assert!(!c.world.gesperrt(p) && c.world.lineup_slots(2, crate::world::formation_slots(0), &[p]).0[0].1 == p);
        c.world.finish_cup_match(0, 0, &mut res(2, 1, None));
        assert_eq!(c.world.players[p].profil.sperren.len(), 1, "a cup match serves no league ban");
        // the next league match: out, and served with it
        c.world.day = 17;
        assert!(c.world.gesperrt(p) && !c.world.lineup_slots(2, crate::world::formation_slots(0), &[p]).0.iter().any(|x| x.1 == p));
        c.world.apply_result(l, 1, &res(2, 1, None));
        assert!(c.world.players[p].profil.sperren.is_empty());
        assert!(!c.world.gesperrt(p));
    }
    /// Fabian 02.12.: five league yellows ban in the league, not in the cup; cup yellows do not count for the league.
    #[test]
    fn gelbe_je_wettbewerb() {
        let (mut c, l, p) = welt();
        let gelb = |h: usize, a: usize| MatchResult { h, a, events: vec![MatchEvent { min: 30, side: 0, kind: 2, pid: p, pid2: None }], minutes: vec![(p, 90)], ..Default::default() };
        for _ in 0..4 { c.world.apply_stats(&gelb(2, 1), "liga"); }
        let k = c.world.sperr_key(Wo::Pokal(0));
        c.world.apply_stats(&gelb(2, 1), &k);
        assert!(c.world.players[p].profil.sperren.is_empty(), "4 league + 1 cup yellow: no ban");
        assert_eq!(c.world.players[p].profil.gelbe, vec![("liga".to_string(), 4), ("pokal:K".to_string(), 1)]);
        c.world.apply_result(l, 0, &gelb(2, 1));
        assert_eq!(c.world.players[p].profil.sperren, vec![("liga".to_string(), 1)], "the fifth league yellow");
        c.world.day = 13;
        assert!(!c.world.gesperrt(p), "the cup is free");
        let uefa = |c: &Career| (1..=9).filter(|&n| c.world.gelb_spiele(p, "uefa", n, 13) > 0).collect::<Vec<u8>>(); // roh
        assert_eq!(uefa(&c), vec![4, 6, 8]);
        assert_eq!(c.world.gelb_spiele(p, "test", 5, 13), 0);
        // a UEFA qualifying round: still 3, 5, 7
        (c.world.cups[0].kind, c.world.cups[0].fx[0].stage) = (1, 11);
        assert_eq!(uefa(&c), vec![3, 5, 7, 9]);
    }
    /// Package 5: the rules of the leagues and cups by country (ligaregeln.toml, pokalregeln.toml `gelb`).
    #[test]
    fn gelbsperren_je_land() {
        let (mut c, l, p) = welt();
        let sperren = |c: &Career, wb: &str, tag: u32| (1..=16).filter_map(|n| Some((n, c.world.gelb_spiele(p, wb, n, tag))).filter(|x| x.1 > 0)).collect::<Vec<(u8, u8)>>();
        c.world.leagues[l].key = String::new(); // the entry by country and tier
        for (land, stufe, soll) in [("Deutschland", 1, vec![(5, 1), (10, 1), (15, 1)]), ("England", 1, vec![(5, 1), (10, 2), (15, 3)]), ("Türkei", 1, vec![(4, 1), (8, 1), (12, 1), (16, 1)]),
            ("Österreich", 1, vec![(5, 1), (9, 1), (13, 1)]), ("Niederlande", 1, vec![(5, 1), (10, 1), (11, 1), (12, 1), (13, 1), (14, 1), (15, 1), (16, 1)]), ("USA", 1, vec![(5, 1), (8, 1), (11, 1), (13, 1), (15, 1)]),
            ("Portugal", 1, vec![(5, 1), (9, 1), (12, 1), (14, 1)]), ("Schweden", 2, vec![(3, 1), (6, 1), (9, 1), (12, 1), (15, 1)])] {
            (c.world.leagues[l].land, c.world.leagues[l].stufe, c.world.leagues[l].land_nr) = (land.into(), stufe, 0);
            assert_eq!(sperren(&c, "liga", 10), soll, "{land}");
        }
        // England: the fifth counts up to the club's 19th match, the tenth up to the 32nd, in the Championship up to the 37th
        for (stufe, spiele, soll) in [(1, 20, vec![(10, 2), (15, 3)]), (1, 33, vec![(15, 3)]), (2, 33, vec![(10, 2), (15, 3)])] {
            (c.world.leagues[l].land, c.world.leagues[l].stufe) = ("England".into(), stufe);
            c.world.leagues[l].fixtures = (0..spiele).map(|d| Fixture { day: d, h: 2, a: 1, hg: 0, ag: 0, zeit: 0 }).collect();
            assert_eq!(sperren(&c, "liga", 100), soll, "tier {stufe}, match {spiele}");
        }
        // the FA Cup: every second, none from the semi-finals on
        c.world.cups[0].country = "England".into();
        c.world.cups[0].lauf = Some(Default::default());
        c.world.cups[0].teams = (0..8).collect(); // up to four clubs are a supercup
        let k = c.world.sperr_key(Wo::Pokal(0));
        assert!(sperren(&c, &k, 13).is_empty(), "a yellow in the final bans no more");
        for i in 0..3 { let mut x = c.world.cups[0].fx[0].clone(); (x.f.h, x.f.a, x.stage) = (10 + i, 20 + i, 34); c.world.cups[0].fx.push(x); }
        assert_eq!(sperren(&c, &k, 13)[..2], [(2, 1), (4, 1)]);
        // yellows expire, a ban stays
        c.world.players[p].profil.gelbe = vec![(k.clone(), 1), ("liga".into(), 3)];
        c.world.players[p].profil.sperren = vec![(k.clone(), 1)];
        c.world.gelbe_loeschen(&k, None);
        assert_eq!((c.world.players[p].profil.gelbe.len(), c.world.players[p].profil.sperren.len()), (1, 1));
    }
    /// A save without the new fields loads; its ban goes to the competition of the last match, once.
    #[test]
    fn alter_spielstand() {
        let (mut c, l, p) = welt();
        c.world.day = 13;
        c.world.leagues[l].fixtures[0].hg = 1;
        c.world.players[p].susp = 1;
        let q = c.squad()[1];
        (c.world.players[q].susp, c.world.players[q].ps.streik) = (1, 3);
        c.world.players[q].yellow = 3;
        let mut j = serde_json::to_value(&c).unwrap();
        j["world"].as_object_mut().unwrap().remove("sperren_an").unwrap();
        for x in j["world"]["players"].as_array_mut().unwrap() { let o = x["profil"].as_object_mut().unwrap(); o.remove("sperren"); o.remove("gelbe"); }
        let pfad = std::env::temp_dir().join(format!("calciom-sperren-{}.json", std::process::id()));
        std::fs::write(&pfad, j.to_string()).unwrap();
        let mut c = load(&pfad).unwrap();
        let _ = std::fs::remove_file(&pfad);
        assert_eq!((c.world.players[p].susp, &c.world.players[p].profil.sperren), (0, &vec![("liga".to_string(), 1)]));
        assert_eq!((c.world.players[q].susp, c.world.players[q].profil.sperren.len()), (1, 0), "a strike stays general");
        assert_eq!(c.world.players[q].profil.gelbe, vec![("liga".to_string(), 3)], "the yellows so far count for the league");
        c.world.players[p].susp = 1;
        c.world.sperren_nachtragen();
        assert_eq!(c.world.players[p].susp, 1, "only once");
    }
}
