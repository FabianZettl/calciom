//! FL27's placeholder players (user report 23.12.: Bebeto, Ronaldo and D. Maradona as weak free agents): its Player.bin
//! has 79 copies of old legends and famous coaches and 18 "Face Edit" dummies without any club, the same in every world
//! built on it. They are no free agents: a new career leaves them out, a running one hides them when it loads.
//! Hidden = career ended (-2), so every rule for former players holds and no list index moves, but shown nowhere.
//! One who has a contract with a club stays a normal player.
use crate::game::Career;
use crate::world::Player;
use std::collections::{HashMap, HashSet};

/// Id and name together: a pack may give one of the ids to a real player. The names only as `world::hash`, because
/// the public copy carries no real players' names.
fn liste() -> &'static HashMap<u32, u64> {
    static L: std::sync::OnceLock<HashMap<u32, u64>> = std::sync::OnceLock::new();
    L.get_or_init(|| include_str!("../assets/platzhalter_fl27.txt").lines().filter_map(|z| { let (id, n) = z.split_once(' ')?; Some((id.parse().ok()?, u64::from_str_radix(n, 16).ok()?)) }).collect())
}

impl Player {
    pub fn ist_platzhalter(&self) -> bool { liste().get(&self.id).is_some_and(|&n| n == crate::world::hash(&self.name)) }
    /// Taken off the market by `platzhalter_ausblenden`: in no search and no list of former players.
    pub fn ausgeblendet(&self) -> bool { self.team == -2 && self.ist_platzhalter() }
}

impl Career {
    /// Hides the placeholders without a club, those already retired included, with everything open about them.
    /// Runs at every load; returns how many were new.
    pub fn platzhalter_ausblenden(&mut self) -> usize {
        let mut n = 0;
        let mut weg: HashSet<usize> = HashSet::new();
        for (i, p) in self.world.players.iter_mut().enumerate().filter(|(_, p)| p.team < 0 && p.ist_platzhalter()) {
            weg.insert(i);
            // without the year of his career end he is no applicant, no coach to be and cannot come back (ruhestand.rs)
            if p.team == -2 && p.profil.ende == 0 { continue; }
            (p.team, p.profil.ende, p.listed) = (-2, 0, false);
            n += 1;
        }
        if n == 0 { return 0; }
        let ids: HashSet<u32> = weg.iter().map(|&i| self.world.players[i].id).collect();
        self.world.trainer_pool.retain(|t| !ids.contains(&t.spieler));
        self.negs.retain(|x| !weg.contains(&x.pid));
        self.geplant.retain(|x| !weg.contains(&x.pid));
        self.sondierungen.retain(|x| !weg.contains(&x.pid));
        self.gespraech_termine.retain(|x| !weg.contains(&x.1));
        self.probetrainings.retain(|x| !weg.contains(&x.0));
        self.merkliste.retain(|x| !weg.contains(x));
        self.analyst_liste.retain(|x| !weg.contains(x));
        self.auftraege.retain(|a| !a.spieler.is_some_and(|p| weg.contains(&p)));
        for a in self.auftraege.iter_mut() { a.im_blick.retain(|x| !weg.contains(x)); a.vorschlaege.retain(|x| !weg.contains(&x.0)); }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    fn als(p: &mut Player, id: u32, name: &str) { (p.id, p.name) = (id, name.into()); }

    /// Id and name must both fit: a real free agent with one of the ids stays, a namesake too.
    #[test]
    fn liste_prueft_id_und_name() {
        assert_eq!(liste().len(), 97);
        let mut p = crate::world::testwelt(3).players[0].clone();
        als(&mut p, 65341, "Bebeto");
        assert!(p.ist_platzhalter());
        als(&mut p, 65341, "Timo Brand");
        assert!(!p.ist_platzhalter(), "another player with the id");
        als(&mut p, 28383, "Bebeto");
        assert!(!p.ist_platzhalter(), "a namesake");
    }

    /// The real database: exactly the 97 are missing, every squad is the same, namesakes with a club are there.
    #[test]
    fn neue_welt_ohne_platzhalter() {
        let d = std::path::PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack");
        if !crate::fl27::echte_welt(&d) { return; }
        let d = d.join("common/etc/pesdb");
        let alle = World::from_pesdb_alle(&d, 7, &Default::default()).unwrap();
        let w = World::from_pesdb(&d, 7).unwrap();
        let da: HashSet<u32> = w.players.iter().map(|p| p.id).collect();
        let weg: Vec<&Player> = alle.players.iter().filter(|p| !da.contains(&p.id)).collect();
        assert_eq!((weg.len(), alle.players.len() - w.players.len()), (97, 97));
        assert!(weg.iter().all(|p| p.team == -1 && p.ist_platzhalter()));
        assert!([65340, 65341, 65405].iter().all(|i| !da.contains(i)));
        assert!(w.players.iter().any(|p| p.name == "Bebeto" && p.team >= 0), "a namesake with a club stays");
        for (a, b) in alle.clubs.iter().zip(&w.clubs) {
            assert!(a.squad == b.squad && a.squad.iter().all(|&p| alle.players[p].id == w.players[p].id && alle.players[p].wage == w.players[p].wage), "{}", a.name);
        }
    }

    /// A running career: the clubless ones and the retired ones go, with everything open about them; one under contract,
    /// a real free agent with such an id and everybody's index stay; the second load changes nothing.
    #[test]
    fn laden_nimmt_platzhalter_vom_markt() {
        let mut c = Career::new(crate::world::testwelt(5), 3, "Test");
        c.save_name = "Test".into();
        let aus = |c: &mut Career, k: usize, team: i32| { let p = c.world.clubs[k].squad.pop().unwrap(); c.world.players[p].team = team; p };
        let (frei, alt, echt) = (aus(&mut c, 1, -1), aus(&mut c, 2, -2), aus(&mut c, 4, -1));
        let (unser, fremd) = (c.world.clubs[3].squad[0], c.world.clubs[5].squad[0]);
        for (p, id, n) in [(frei, 64703, "Face Edit"), (alt, 64704, "Face Edit"), (echt, 64705, "Timo Brand"), (unser, 64706, "Face Edit"), (fremd, 64707, "Face Edit")] { als(&mut c.world.players[p], id, n); }
        c.world.players[alt].profil.ende = 1;
        c.world.trainer_pool.push(crate::trainerbank::Trainer { name: "Face Edit".into(), spieler: 64704, ..Default::default() });
        let pool = c.world.trainer_pool.len();
        c.open_neg(frei).unwrap();
        let echte = c.open_neg(echt).unwrap();
        assert_eq!((c.negs.len(), c.negs[echte].pid), (2, echt));
        c.merkliste = vec![frei, echt];
        c.probetrainings = vec![(frei, 9)];

        let dir = std::env::temp_dir().join(format!("calciom-platzhalter-{}", std::process::id())); // roh
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("Test.json");
        std::fs::write(&f, serde_json::to_vec(&c).unwrap()).unwrap();
        let namen: Vec<(u32, String)> = c.world.players.iter().map(|p| (p.id, p.name.clone())).collect();
        let mut c = crate::game::load(&f).unwrap();
        assert_eq!(namen, c.world.players[..namen.len()].iter().map(|p| (p.id, p.name.clone())).collect::<Vec<_>>(), "no index moves");
        assert!(c.world.players[frei].ausgeblendet() && c.world.players[alt].ausgeblendet());
        assert_eq!((c.world.players[echt].team, c.world.players[unser].team, c.world.players[fremd].team), (-1, 3, 5));
        assert_eq!(c.world.trainer_pool.len(), pool - 1);
        assert_eq!((c.negs.len(), c.negs[0].pid), (1, echt));
        assert_eq!((c.merkliste.clone(), c.probetrainings.len()), (vec![echt], 0));
        assert!(c.comeback_grund(alt).is_some() && c.open_neg(frei).is_err() && c.ehemaliger_vermerk("Face Edit").is_none());
        assert_eq!(c.platzhalter_ausblenden(), 0);
        let teams: Vec<i32> = c.world.players.iter().map(|p| p.team).collect();
        std::fs::write(&f, serde_json::to_vec(&c).unwrap()).unwrap();
        let mut c = crate::game::load(&f).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!((c.platzhalter_ausblenden(), teams), (0, c.world.players.iter().map(|p| p.team).collect::<Vec<_>>()), "the second load changes nothing");
        for _ in 0..5 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.end_day().unwrap(); }
    }

    /// `CALCIOM_KOPIE=<copy of a save> cargo test --release kopie_messen -- --ignored --nocapture`: the counts before and after.
    #[test]
    #[ignore]
    fn kopie_messen() {
        let f = std::path::PathBuf::from(std::env::var("CALCIOM_KOPIE").unwrap());
        let zahl = |c: &Career| {
            let z = |t: i32| c.world.players.iter().filter(|p| p.team == t && p.ist_platzhalter()).count();
            (c.world.players.len(), c.world.players.iter().filter(|p| p.team == -1).count(), z(-1), z(-2), c.world.players.iter().filter(|p| p.team >= 0 && p.ist_platzhalter()).count(), c.negs.len(), c.world.trainer_pool.len())
        };
        let roh: Career = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        eprintln!("(players, free, placeholders free, hidden/retired, with a club, talks, coach pool)\nfile: {:?}", zahl(&roh));
        let ids: Vec<u32> = roh.world.players.iter().map(|p| p.id).collect();
        drop(roh);
        let mut c = crate::game::load(&f).unwrap();
        eprintln!("loaded: {:?}, same order: {}", zahl(&c), ids[..] == c.world.players.iter().map(|p| p.id).collect::<Vec<_>>()[..ids.len()]);
        assert_eq!(c.platzhalter_ausblenden(), 0);
        std::fs::write(&f, serde_json::to_vec(&c).unwrap()).unwrap();
        drop(c);
        let mut c = crate::game::load(&f).unwrap();
        eprintln!("again: {:?}", zahl(&c));
        let t = std::time::Instant::now();
        let mut tage = 0;
        while t.elapsed().as_secs() < 40 && tage < 30 {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.end_day().unwrap();
            tage += 1;
        }
        eprintln!("after {tage} days: {:?}", zahl(&c));
    }
}
