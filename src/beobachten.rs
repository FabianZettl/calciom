//! Watched leagues ("watch only", chosen per country and tier at the career start): their clubs and players stay in the
//! world (search, scouting, profiles, transfers), but the league plays no matches, its clubs don't train, buy or rest
//! day by day. Once a season they grow older and develop in one step (season_end), and their table is estimated from
//! the clubs' strength with a little luck, so European places, qualifying rounds and continental cups stay as they are.
//! In the own club's country they play after all, as results only (`eigenes_land_spielen`).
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
    /// The watched leagues of the own club's country play their matches as results only (Kai, Discord 23.12.): a real table,
    /// and promotion and relegation by it. A season under way is played up to today by the same match model. The own
    /// league is never watched. Called at the start, on loading, after a change of club and at the turn of the season.
    pub fn eigenes_land_spielen(&mut self, own: usize) {
        let liga = self.clubs[own].league;
        let land = self.leagues[liga].land.clone();
        for l in 0..self.leagues.len() {
            if !self.leagues[l].ohne_spiele() || (l != liga && (land.is_empty() || self.leagues[l].land != land)) { continue; }
            self.leagues[l].mitspielen = true;
            self.make_fixtures(l);
            self.anstoss_verteilen(l);
            let heute = self.day;
            for d in 0..heute {
                self.day = d;
                for fi in 0..self.leagues[l].fixtures.len() {
                    let f = self.leagues[l].fixtures[fi];
                    if f.day != d || f.hg >= 0 { continue; }
                    let res = self.play(f.h, f.a, 2, None, None);
                    self.apply_result(l, fi, &res);
                }
                self.split_liga(l);
            }
            self.day = heute;
        }
        self.leagues[liga].beobachten = false;
    }
    /// The final table of every watched league without matches, estimated from the clubs' strength with a little luck: it stands as the
    /// table base (League::basis) until the next season's fixtures, so European places and the archive read it.
    pub fn tabellen_schaetzen(&mut self) {
        for l in 0..self.leagues.len() {
            if !self.leagues[l].ohne_spiele() { continue; }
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
    /// A club of the lowest tier with the rest of its country and all others watched.
    fn untere_liga() -> (Career, Vec<usize>, Vec<usize>) {
        let mut w = crate::world::testwelt(3);
        let eigene = (0..w.leagues.len()).filter(|&l| w.ueber_index(l).is_some()).max_by_key(|&l| w.leagues[l].stufe).expect("a second tier");
        let own = w.leagues[eigene].teams[0];
        let land = w.leagues[eigene].land.clone();
        w.beobachten_setzen(&(0..w.leagues.len()).filter(|&l| l != eigene).collect::<Vec<_>>());
        let (inland, ausland): (Vec<usize>, Vec<usize>) = (0..w.leagues.len()).filter(|&l| l != eigene).partition(|&l| w.leagues[l].land == land);
        assert!(!inland.is_empty() && !ausland.is_empty());
        (Career::new(w, own, crate::id("T")), inland, ausland)
    }
    fn bis_saisonende(c: &mut Career) {
        let s = c.world.season;
        while c.world.season == s {
            c.ultimatum = None; c.press = None; c.fired = false;
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.end_day().unwrap();
        }
    }
    /// Kai, Discord 23.12.: watched leagues of the own country have a played table, and who goes up and down follows it.
    #[test]
    fn eigenes_land_mit_tabelle_und_aufstieg() {
        let (mut c, inland, ausland) = untere_liga();
        for &l in &inland { assert!(c.world.leagues[l].beobachten && !c.world.leagues[l].fixtures.is_empty(), "{}", c.world.leagues[l].name); }
        for &l in &ausland { assert!(c.world.leagues[l].fixtures.is_empty(), "{}", c.world.leagues[l].name); }
        let (eigene, own) = (c.league(), c.own);
        let oben = c.world.ueber_index(eigene).unwrap();
        // the own club runs away with it: it goes up into the watched league, which is active from then on
        c.world.leagues[eigene].basis = vec![(own, [0, 0, 0, 0, 0, 0, 500])];
        bis_saisonende(&mut c);
        for &l in &inland {
            let a = c.world.archiv.iter().find(|a| a.liga == l && a.season == 0).expect("table archived");
            assert!(a.tabelle.iter().all(|r| r.p > 0 && r.p == r.w + r.d + r.l && r.pts == (3 * r.w + r.d) as i32), "{}", c.world.leagues[l].name);
            assert_eq!(a.tabelle.iter().map(|r| r.gf).sum::<i32>(), a.tabelle.iter().map(|r| r.ga).sum::<i32>(), "every goal belongs to a match");
        }
        assert_eq!(c.league(), oben, "promoted into the watched league");
        assert!(!c.world.leagues[oben].beobachten && c.world.leagues[oben].detail == 0);
        let letzter = c.world.archiv.iter().find(|a| a.liga == oben).unwrap().tabelle.last().unwrap().club;
        assert_eq!(c.world.clubs[letzter].league, eigene, "the last of the table goes down");
        for &l in inland.iter().chain([&eigene]) { assert!(c.world.leagues[l].fixtures.iter().all(|f| f.hg < 0) && !c.world.leagues[l].fixtures.is_empty(), "a new season for {}", c.world.leagues[l].name); }
    }
    /// A save from before 23.12. in the middle of a season: the matches due are played on loading, once.
    #[test]
    fn laufende_karriere_bekommt_tabellen() {
        let (mut c, inland, ausland) = untere_liga();
        for _ in 0..120 { c.ultimatum = None; c.press = None; c.fired = false; if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.end_day().unwrap(); }
        let mut v = serde_json::to_value(&c.world).unwrap();
        for &l in &inland {
            let lg = v["leagues"][l].as_object_mut().unwrap(); // roh
            lg.remove(crate::id("mitspielen"));
            lg.insert(crate::id("fixtures").into(), serde_json::json!([]));
        }
        c.world = serde_json::from_value(v).unwrap();
        c.ligaregeln_laden();
        let (own, tag) = (c.own, c.world.day);
        assert!(inland.iter().all(|&l| c.world.leagues[l].ohne_spiele()), "as in the old save");
        c.world.eigenes_land_spielen(own);
        assert_eq!(c.world.day, tag);
        for &l in &inland {
            let fx = &c.world.leagues[l].fixtures;
            assert!(fx.iter().any(|f| f.hg >= 0) && fx.iter().any(|f| f.hg < 0));
            assert!(fx.iter().all(|f| (f.hg >= 0) == (f.day < tag)), "played up to yesterday");
        }
        for &l in &ausland { assert!(c.world.leagues[l].fixtures.is_empty()); }
        let vorher = serde_json::to_string(&c.world.leagues).unwrap();
        c.world.eigenes_land_spielen(own);
        assert_eq!(vorher, serde_json::to_string(&c.world.leagues).unwrap(), "loading again changes nothing");
    }
    /// The case itself on the Megapack: sixth tier of Hungary, one active tier per country.
    #[test]
    fn ungarn_sechste_liga() {
        let p = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack");
        if !crate::fl27::echte_welt(&p) { return; }
        let mut w = World::from_pesdb(&p.join("common/etc/pesdb"), 7).unwrap();
        let land = crate::id("Ungarn");
        let l6 = (0..w.leagues.len()).find(|&l| w.leagues[l].land == land && w.leagues[l].stufe == 6).expect("tier 6");
        let own = w.leagues[l6].teams[0];
        let (_, b) = crate::start_beobachten(&w, &[], &[], Some(land), Some(l6), 1);
        assert!(b.len() >= 7, "{} watched", b.len());
        w.beobachten_setzen(&b);
        let c = Career::new(w, own, crate::id("T"));
        // the third tier has four groups: they share the places above like groups of an active league
        let gruppen: Vec<usize> = b.iter().copied().filter(|&l| c.world.leagues[l].stufe == 3).collect();
        let mut aktiv = c.world.clone();
        for l in aktiv.leagues.iter_mut() { l.beobachten = false; }
        assert!(gruppen.len() > 1 && gruppen.iter().all(|&l| c.world.aufstieg_plaetze(l) == aktiv.aufstieg_plaetze(l)));
        for &l in &b { assert!(c.world.leagues[l].beobachten && !c.world.leagues[l].fixtures.is_empty() && c.world.table(l).len() == c.world.leagues[l].teams.len(), "{}", c.world.leagues[l].name); }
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
