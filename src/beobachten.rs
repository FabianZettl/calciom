//! Watched leagues ("watch only", chosen per country and tier at the career start): their clubs and players stay in the
//! world (search, scouting, profiles, transfers), but the league plays no matches, its clubs don't train, buy or rest
//! day by day. Once a season they grow older and develop in one step (season_end), and their table is estimated from
//! the clubs' strength with a little luck, so European places, qualifying rounds and continental cups stay as they are.
use crate::game::Career;
use crate::world::World;

/// How far luck moves a club in the estimated table (strength points, one standard deviation).
const STREUUNG: f32 = 2.5;

impl World {
    /// Club `c` plays in a watched league.
    pub fn beobachtet(&self, c: usize) -> bool { self.leagues[self.clubs[c].league].beobachten }
    /// Per club: plays in a watched league (one look-up per day instead of one per player).
    pub fn beobachtete_vereine(&self) -> Vec<bool> { self.clubs.iter().map(|c| self.leagues[c.league].beobachten).collect() }
    /// Marks the leagues `ligen` (indices) as watched at the career start: no fixtures, no national cup of their own;
    /// the cups are set up again without them.
    pub fn beobachten_setzen(&mut self, ligen: &[usize]) {
        if ligen.is_empty() { return; }
        for &l in ligen {
            self.leagues[l].beobachten = true;
            self.leagues[l].detail = 2;
            self.make_fixtures(l);
        }
        self.setup_cups(None);
    }
    /// The final table of every watched league, estimated from the clubs' strength with a little luck: it stands as the
    /// table base (League::basis) until the next season's fixtures, so European places and the archive read it.
    pub fn tabellen_schaetzen(&mut self) {
        for l in 0..self.leagues.len() {
            if !self.leagues[l].beobachten { continue; }
            let n = self.leagues[l].teams.len();
            if n < 2 { continue; }
            let mut st: Vec<(f32, usize)> = self.leagues[l].teams.clone().into_iter().map(|c| (self.clubs[c].level + self.rng.gauss(STREUUNG), c)).collect();
            st.sort_by(|a, b| b.0.total_cmp(&a.0));
            let g = 2 * (n as i32 - 1);
            self.leagues[l].basis = st.iter().enumerate().map(|(i, &(_, c))| {
                // points per game from 2.3 for the first down to 0.8 for the last, about a quarter of the games drawn
                let ppg = 2.3 - 1.5 * i as f32 / (n - 1) as f32;
                let pts = (ppg * g as f32).round() as i32;
                let w = (pts - (g / 4).min(pts)) / 3;
                let d = pts - 3 * w;
                let gf = (g as f32 * (0.7 + 0.45 * ppg)).round() as i32;
                let ga = (g as f32 * (2.1 - 0.5 * ppg)).round() as i32;
                (c, [g, w, d, (g - w - d).max(0), gf, ga, pts])
            }).collect();
        }
    }
}

impl Career {
    /// Season end, before the archive and the European places: the estimated tables of the watched leagues, and their
    /// players' whole season of development in one step (ageing, contracts and retirements follow with everyone's).
    pub fn beobachtet_saisonende(&mut self) {
        if !self.world.leagues.iter().any(|l| l.beobachten) { return; }
        self.world.tabellen_schaetzen();
        self.world.entwickeln(self.own, self.tempo, true);
    }
}

#[cfg(test)]
mod t {
    use super::*;
    /// The test world with every country but the own club's watched.
    fn welt() -> (Career, Vec<usize>) {
        let mut w = crate::world::testwelt(3);
        let own = 0;
        let land = w.leagues[w.clubs[own].league].land.clone();
        let ligen: Vec<usize> = (0..w.leagues.len()).filter(|&l| w.leagues[l].land != land).collect();
        assert!(!ligen.is_empty(), "test world has one country only");
        w.beobachten_setzen(&ligen);
        (Career::new(w, own, crate::id("T")), ligen)
    }
    #[test]
    fn beobachtete_liga_spielt_nicht_und_bleibt_kaufbar() {
        let (mut c, ligen) = welt();
        for &l in &ligen { assert!(c.world.leagues[l].fixtures.is_empty(), "{}", c.world.leagues[l].name); }
        let beob = c.world.beobachtete_vereine();
        // no national cup of watched clubs only (continental cups keep them, like the European ones)
        for x in c.world.cups.iter().filter(|x| x.kind == 0 && !x.country.is_empty()) { assert!(!x.teams.iter().all(|&t| t < beob.len() && beob[t]), "{}", x.name); }
        // their players stay in the world with their clubs: a look at the market finds them
        let l = ligen[0];
        let t = c.world.leagues[l].teams[0];
        let p = c.world.clubs[t].squad[0];
        assert_eq!(c.world.players[p].team, t as i32);
        assert!(!c.detailliert(t), "watched clubs don't trade daily");
        // twenty days: no match of theirs, nobody hurt in training
        for _ in 0..20 { c.ultimatum = None; c.press = None; if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.end_day().unwrap(); }
        for &l in &ligen { assert!(c.world.leagues[l].fixtures.is_empty()); }
    }
    #[test]
    fn geschaetzte_tabelle_nach_staerke() {
        let (mut c, ligen) = welt();
        let l = ligen.iter().copied().max_by_key(|&l| c.world.leagues[l].teams.len()).unwrap();
        c.world.tabellen_schaetzen();
        let t = c.world.table(l);
        let n = t.len();
        assert_eq!(t[0].p as usize, 2 * (n - 1));
        assert!(t.windows(2).all(|x| x[0].pts >= x[1].pts));
        let stark = |r: &crate::world::Row| c.world.clubs[r.club].level;
        let oben: f32 = t[..n / 2].iter().map(stark).sum::<f32>();
        let unten: f32 = t[n - n / 2..].iter().map(stark).sum::<f32>();
        assert!(oben > unten, "the stronger half finishes on top");
        // a new season's fixtures leave the base behind
        c.world.make_fixtures(l);
        assert!(c.world.leagues[l].basis.is_empty() && c.world.leagues[l].fixtures.is_empty());
    }
    /// The Megapack with the ten strongest countries (and England) active, the rest watched: the estimated tables give
    /// every European competition its 36 clubs through the qualifying rounds, watched clubs among them.
    #[test]
    fn europapokal_mit_beobachteten_laendern() {
        let p = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack");
        if !crate::fl27::echte_welt(&p) { return; }
        let mut w = World::from_pesdb(&p.join("common/etc/pesdb"), 7).unwrap();
        let mut laender: Vec<(String, f32)> = vec![];
        for l in w.leagues.iter().filter(|l| l.stufe <= 1) { match laender.iter_mut().find(|x| x.0 == l.land) { Some(x) => x.1 = x.1.max(l.level), None => laender.push((l.land.clone(), l.level)) } }
        laender.sort_by(|a, b| b.1.total_cmp(&a.1));
        let own = w.clubs.iter().position(|c| c.name.contains(crate::id("Chelsea"))).unwrap();
        let mut aktiv: Vec<String> = laender.iter().take(10).map(|x| x.0.clone()).collect();
        aktiv.push(w.leagues[w.clubs[own].league].land.clone());
        let ligen: Vec<usize> = (0..w.leagues.len()).filter(|&l| !aktiv.contains(&w.leagues[l].land)).collect();
        assert!(ligen.len() > 100, "{} watched leagues", ligen.len());
        w.beobachten_setzen(&ligen);
        w.tabellen_schaetzen();
        let euro = w.euro_qualify();
        let beob = w.beobachtete_vereine();
        for t in 0..3 {
            assert!(euro.direkt[t].len() + euro.quali[t].len() >= 36, "competition {t}: {} + {}", euro.direkt[t].len(), euro.quali[t].len());
            assert!(euro.quali[t].iter().any(|z| beob[z.club]), "competition {t}: no watched club in the qualifying");
        }
        w.season += 1;
        for l in 0..w.leagues.len() { w.make_fixtures(l); }
        w.setup_cups(Some(euro));
        assert_eq!(w.euro_quali.len(), 3, "qualifying rounds planned");
        for d in 0..80 { w.day = d; w.cup_day_mit(d, own, None); }
        for k in 1..=3u8 {
            let c = w.cups.iter().find(|c| c.kind == k).unwrap();
            let ligaphase = c.fx.iter().filter(|x| x.stage < crate::cups::Q_STUFE).flat_map(|x| [x.f.h, x.f.a]).collect::<std::collections::HashSet<usize>>();
            assert_eq!(ligaphase.len(), 36, "{}: {} clubs in the league phase", c.name, ligaphase.len());
            assert!(ligaphase.iter().any(|&t| beob[t]), "{}: no watched club", c.name);
        }
    }
    /// A whole season with watched leagues: at its end they have an estimated table in the archive, their players are a
    /// year older, nobody moved between watched and active leagues, and the new season gives them no fixtures again.
    #[test]
    fn saisonwechsel_mit_beobachteten_ligen() {
        let (mut c, ligen) = welt();
        let teams: Vec<Vec<usize>> = c.world.leagues.iter().map(|l| l.teams.clone()).collect();
        let p = c.world.clubs[c.world.leagues[ligen[0]].teams[0]].squad[0];
        let alter = c.world.players[p].age;
        while c.world.season == 0 {
            c.ultimatum = None; c.press = None; c.fired = false;
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.end_day().unwrap();
        }
        for &l in &ligen {
            assert!(c.world.leagues[l].fixtures.is_empty() && c.world.leagues[l].basis.is_empty(), "{}", c.world.leagues[l].name);
            let a = c.world.archiv.iter().find(|a| a.liga == l && a.season == 0).expect("estimated table archived");
            assert!(a.tabelle.iter().all(|r| r.p > 0));
            let mut vorher = teams[l].clone(); vorher.sort();
            let mut jetzt = c.world.leagues[l].teams.clone(); jetzt.sort();
            assert_eq!(vorher, jetzt, "no promotion or relegation in a watched league");
        }
        if c.world.players[p].team >= 0 { assert_eq!(c.world.players[p].age, alter + 1); }
    }
    #[test]
    fn alter_spielstand_ohne_feld() {
        let w = crate::world::testwelt(1);
        let mut v = serde_json::to_value(&w.leagues[0]).unwrap();
        v.as_object_mut().unwrap().remove(crate::id("beobachten"));
        let l: crate::world::League = serde_json::from_value(v).unwrap();
        assert!(!l.beobachten);
    }
}
