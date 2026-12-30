//! Sandbox (Fabian 3.12., switched off by default): any open match of the world can be played in FL27. The result
//! replaces the simulation of exactly that match and is booked like any simulated match of another club; the career
//! (own club, money, morale, board, manager figures) never sees it.
use crate::game::{abs_day, Career, Wo};
use crate::world::{Fixture, MatchResult};

impl Career {
    /// Can this match be played in the sandbox: switched on, open, not ours, no amateurs (they are not in FL27).
    pub fn sandbox_moeglich(&self, f: &Fixture) -> bool {
        self.feature("sandbox") && f.hg < 0 && f.day >= self.world.day && f.h != self.own && f.a != self.own // roh
            && !self.world.ist_amateur(f.h) && !self.world.ist_amateur(f.a)
    }
    pub fn sandbox_gewaehlt(&self, wo: Wo, f: &Fixture) -> bool {
        let tag = abs_day(self.world.season, f.day);
        self.sandbox.iter().any(|x| x.0 == wo && x.1 == f.h && x.2 == f.a && x.3 == tag)
    }
    pub fn sandbox_umschalten(&mut self, wo: Wo, f: &Fixture) {
        let tag = abs_day(self.world.season, f.day);
        if self.sandbox_gewaehlt(wo, f) { self.sandbox.retain(|x| !(x.0 == wo && x.1 == f.h && x.2 == f.a && x.3 == tag)); } else { self.sandbox.push((wo, f.h, f.a, tag)); }
    }
    /// Index of an open match in its competition.
    pub fn sandbox_index(&self, wo: Wo, day: u32, h: usize, a: usize) -> Option<usize> {
        let passt = |x: &Fixture| x.day == day && x.h == h && x.a == a && x.hg < 0;
        match wo { Wo::Liga(l) => self.world.leagues.get(l)?.fixtures.iter().position(passt), Wo::Pokal(c) => self.world.cups.get(c)?.fx.iter().position(|x| passt(&x.f)) }
    }
    /// The picked matches of today still open.
    pub fn sandbox_heute(&self) -> Vec<(Wo, usize)> {
        if !self.feature("sandbox") { return vec![]; } // roh
        let heute = self.abs();
        self.sandbox.iter().filter(|x| x.3 == heute).filter_map(|x| self.sandbox_index(x.0, self.world.day, x.1, x.2).map(|i| (x.0, i))).collect()
    }
    /// The match FL27 played (sandbox_aktiv): booked like a simulated match of others; `vorgabe` decides a level
    /// knock-out match as with our own (home team won, on penalties), None lets the simulation decide.
    pub fn sandbox_uebernehmen(&mut self, d: &crate::fl27::SpielDoc, vorgabe: Option<(bool, bool)>) -> Result<String, String> {
        let t = self.sandbox_aktiv.ok_or(crate::inhalt::t("ui.sandbox.kein_spiel"))?;
        let f = self.fixture(t);
        if f.hg >= 0 { self.sandbox_aktiv = None; return Err(crate::inhalt::t("ui.sandbox.schon_gespielt").into()); }
        let mut d = d.clone();
        let elfer = self.fl27_elfer(t, &mut d);
        let mut res = self.fl27_ergebnis(&d, f)?;
        // the shoot-out FL27 played decides, as in apply_fl27
        let vorgabe = elfer.map(|p| { res.pens = Some(p); (p.0 > p.1, true) }).or(vorgabe);
        self.sandbox_buchen(t, res, vorgabe);
        Ok(crate::tf!("ui.sandbox.uebernommen", self.world.clubs[f.h].name, d.hg, d.ag, self.world.clubs[f.a].name))
    }
    /// Books a result as the day's end or cup day would (world::apply_result, finish_cup_match).
    pub fn sandbox_buchen(&mut self, t: (Wo, usize), mut res: MatchResult, vorgabe: Option<(bool, bool)>) {
        let f = self.fixture(t);
        let tag = abs_day(self.world.season, f.day);
        match t.0 {
            Wo::Liga(l) => self.world.apply_result(l, t.1, &res),
            Wo::Pokal(ci) => { self.world.ko_vorgabe = vorgabe; self.world.finish_cup_match(ci, t.1, &mut res); self.world.ko_vorgabe = None; }
        }
        self.sandbox.retain(|x| !(x.0 == t.0 && x.1 == f.h && x.2 == f.a && x.3 == tag));
        self.sandbox_aktiv = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fl27;

    /// A foreign league match played in FL27: its score stands in the table, the day's end keeps it, our money,
    /// matches and inbox stay as they were; picked, it is not drawn for the other grounds.
    #[test]
    fn fremdspiel_aus_fl27_wie_simuliert() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.set_feature("sandbox", true); // roh
        assert!(c.feature("sandbox") && !Career::new(crate::world::testwelt(7), 0, "T").feature("sandbox")); // roh
        let fremd = |c: &Career| -> Option<(usize, usize)> {
            let l = c.league();
            c.world.leagues[l].fixtures.iter().position(|f| f.day == c.world.day && f.hg < 0 && f.h != c.own && f.a != c.own).map(|i| (l, i))
        };
        for _ in 0..120 { if matches!(c.today_match(), Some((Wo::Liga(_), _))) && fremd(&c).is_some() { break; } if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); c.press = None; } c.ultimatum = None; c.end_day().unwrap(); }
        let (l, fi) = fremd(&c).expect("a league day");
        let f = c.world.leagues[l].fixtures[fi];
        c.sandbox_umschalten(Wo::Liga(l), &f);
        assert_eq!(c.sandbox_heute(), vec![(Wo::Liga(l), fi)]);
        assert!(c.parallel_ziehen().iter().all(|x| x.0 != fi), "a picked match is not drawn for the other grounds");
        let (geld, spiele, post) = (c.club().balance, c.spiele.len(), c.inbox.len());
        let punkte = |c: &Career, k: usize| c.world.table(l).iter().find(|r| r.club == k).map(|r| (r.p, r.w)).unwrap();
        let (vh, va) = (punkte(&c, f.h), punkte(&c, f.a));
        let side = |club: usize, tore: u32| -> Vec<fl27::Spieler> {
            c.world.clubs[club].squad.iter().take(11).enumerate().map(|(i, &p)| {
                let mut w = vec![(fl27::PASS, [3, 3, 3, 3, 3, 3, 0, 0, 0])];
                if i == 10 { w.push((fl27::GOAL, [0, tore, 0, 0, 0, 0, 0, 0, 0])); }
                fl27::Spieler { platz: i as u8, pid: c.world.players[p].id, w }
            }).collect()
        };
        let st = fl27::Stand { s: [side(f.h, 3), side(f.a, 1)] };
        let d = fl27::doc(&st, format!("sandbox-{}", std::process::id()), c.world.clubs[f.h].id, c.world.clubs[f.a].id, &Default::default(), None);
        c.sandbox_aktiv = Some((Wo::Liga(l), fi));
        c.sandbox_uebernehmen(&d, None).unwrap();
        assert_eq!((c.world.leagues[l].fixtures[fi].hg, c.world.leagues[l].fixtures[fi].ag), (3, 1));
        assert_eq!(punkte(&c, f.h), (vh.0 + 1, vh.1 + 1));
        assert_eq!(punkte(&c, f.a), (va.0 + 1, va.1));
        assert!(c.sandbox.is_empty() && c.sandbox_aktiv.is_none());
        assert_eq!((c.club().balance, c.spiele.len(), c.inbox.len()), (geld, spiele, post));
        assert!(c.sandbox_uebernehmen(&d, None).is_err());
        if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); c.press = None; }
        c.ultimatum = None;
        c.end_day().unwrap();
        assert_eq!((c.world.leagues[l].fixtures[fi].hg, c.world.leagues[l].fixtures[fi].ag), (3, 1));
        let _ = std::fs::remove_dir_all(c.karriere_dir());
    }
}
