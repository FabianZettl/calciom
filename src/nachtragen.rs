//! Countries added to a running career from another world (Fabian 02.12.: the Sunderland career on MyWorld should get
//! leagues of the GigaPack). Only what is new comes in: whole countries the career does not have, their leagues, clubs,
//! players and cups. Everything already in the career stays as it is (indices of clubs, players and leagues too, the new
//! ones are appended). The new clubs are `fremd`: FL27's database of the career never sees them (nothing written, no
//! match there); a player who moves from them to a club of the game gets his own record like a new youth player.
//! Decisions (changeable): the new leagues play this season, the matches already due are caught up on free days from
//! the day after; whole countries only (more tiers of a country the career has would need the promotion chain joined).

use crate::world::World;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Default)]
pub struct Ergebnis {
    pub laender: Vec<String>,
    pub ligen: usize,
    pub vereine: usize,
    pub spieler: usize,
    /// Players of the other world already in the career (same id and name): not taken twice.
    pub schon_da: usize,
    /// Players and clubs whose id the career already used for someone else: a new id.
    pub neue_ids: usize,
    pub pokale: usize,
}

/// `stamm` + `ende` when free, else `stamm`_2`ende`, _3 … (keys stay ending in _LEAGUE / _CUP).
fn frei(key: &str, ende: &str, belegt: &mut HashSet<String>) -> String {
    let stamm = key.strip_suffix(ende).unwrap_or(key);
    let k = std::iter::once(key.to_string()).chain((2..).map(|n| format!("{stamm}_{n}{ende}"))).find(|k| !belegt.contains(k)).unwrap();
    belegt.insert(k.clone());
    k
}

impl World {
    /// Takes the countries `laender` (names as in League::land) from `quelle` into this world; countries this world
    /// already has, or `quelle` lacks, are left out.
    pub fn laender_nachtragen(&mut self, quelle: &World, laender: &[String]) -> Ergebnis {
        let da: HashSet<&str> = self.leagues.iter().map(|l| l.land.as_str()).collect();
        let mut neu: Vec<String> = vec![];
        for x in laender { if !x.is_empty() && !da.contains(x.as_str()) && !neu.contains(x) && quelle.leagues.iter().any(|l| &l.land == x) { neu.push(x.clone()); } }
        let mut e = Ergebnis { laender: neu.clone(), ..Default::default() };
        let ligen: Vec<usize> = (0..quelle.leagues.len()).filter(|&l| neu.contains(&quelle.leagues[l].land)).collect();
        if ligen.is_empty() { return e; }
        // the world's dice stay where they were (the fixtures draw their own)
        let wuerfel = crate::world::Rng(self.rng.0);
        let d = self.season.saturating_sub(quelle.season);
        // keys: the FL_nnn keys of a league builder mean other leagues in every world
        let mut belegt: HashSet<String> = self.leagues.iter().map(|l| l.key.clone()).chain(self.db_cups.iter().map(|c| c.0.clone())).chain(self.cids.keys().cloned()).collect();
        let lkey: HashMap<&str, String> = ligen.iter().map(|&l| { let k = quelle.leagues[l].key.as_str(); (k, frei(k, "_LEAGUE", &mut belegt)) }).collect();
        let neu_l: HashMap<usize, usize> = ligen.iter().enumerate().map(|(i, &l)| (l, self.leagues.len() + i)).collect();
        // clubs: a club id the career uses already gets a new one, above every id of both worlds
        let mut club_ids: HashSet<u32> = self.clubs.iter().map(|c| c.id).chain(self.amateure.iter().map(|a| a.0.id)).collect();
        // free ids from 900 000 on, past every id of both worlds (the GigaPack has ids near u32::MAX, max + 1 overflows)
        let alle: HashSet<u32> = club_ids.iter().copied().chain(quelle.clubs.iter().map(|c| c.id)).collect();
        let mut frei_ids = (900_000u32..).filter(move |i| !alle.contains(i));
        let mut spieler: HashMap<u32, String> = self.players.iter().map(|p| (p.id, p.name.clone())).collect();
        let mut neu_c: HashMap<usize, usize> = HashMap::new();
        for &l in &ligen {
            for &q in &quelle.leagues[l].teams {
                let mut c = quelle.clubs[q].clone();
                let ci = self.clubs.len();
                neu_c.insert(q, ci);
                if !club_ids.insert(c.id) { c.id = frei_ids.next().unwrap(); club_ids.insert(c.id); e.neue_ids += 1; }
                (c.league, c.fremd, c.squad) = (neu_l[&l], true, vec![]);
                c.heimat = c.heimat.and_then(|h| lkey.get(h.as_str()).cloned());
                for &pi in &quelle.clubs[q].squad {
                    let mut p = quelle.players[pi].clone();
                    match spieler.get(&p.id) {
                        Some(n) if *n == p.name => { e.schon_da += 1; continue; }
                        Some(_) => { p.id = self.new_id(); e.neue_ids += 1; }
                        None => {}
                    }
                    spieler.insert(p.id, p.name.clone());
                    // the other world stands at its first season: one year older per season of the career
                    p.age = p.age.saturating_add(d as u8);
                    p.contract_end += d;
                    (p.team, p.leihe) = (ci as i32, None);
                    p.profil.ligen.clear();
                    c.squad.push(self.players.len());
                    self.players.push(p);
                    e.spieler += 1;
                }
                self.clubs.push(c);
                e.vereine += 1;
            }
        }
        // new players' ids may lie above the career's counter: new youth players must not get them again
        self.next_id = self.next_id.max(self.players.iter().map(|p| p.id).max().unwrap_or(0) + 1);
        for &l in &ligen {
            let mut lg = quelle.leagues[l].clone();
            lg.key = lkey[lg.key.as_str()].clone();
            lg.teams = lg.teams.iter().map(|t| neu_c[t]).collect();
            lg.ueber = lg.ueber.and_then(|u| lkey.get(u.as_str()).cloned());
            (lg.fixtures, lg.deduct, lg.gruppen, lg.meister, lg.basis) = (vec![], vec![], vec![], None, vec![]);
            if lg.key == quelle.leagues[l].key { if let Some(&cid) = quelle.cids.get(&lg.key) { self.cids.entry(lg.key.clone()).or_insert(cid); } }
            self.leagues.push(lg);
        }
        // the national cups of the new countries, from next season (this season's cups are drawn)
        let mut pkey: HashMap<String, String> = HashMap::new();
        for (k, ts) in &quelle.db_cups {
            let t: Vec<usize> = ts.iter().filter_map(|t| neu_c.get(t).copied()).collect();
            if t.len() < 8 || t.len() < ts.len() { continue; }
            let nk = frei(k, "_CUP", &mut belegt);
            if nk == *k { if let Some(&cid) = quelle.cids.get(k) { self.cids.entry(k.clone()).or_insert(cid); } }
            pkey.insert(k.clone(), nk.clone());
            self.db_cups.push((nk, t));
            e.pokale += 1;
        }
        for &l in &ligen {
            let n = neu_l[&l];
            self.leagues[n].pokal = self.leagues[n].pokal.as_ref().and_then(|p| pkey.get(p).cloned());
        }
        // strength, value and this season's fixtures; the match days already gone are caught up from the day after
        let neue: Vec<usize> = ligen.iter().map(|l| neu_l[l]).collect();
        for &l in &neue {
            for c in self.leagues[l].teams.clone() { self.clubs[c].level = self.club_level(c); }
            let ts = &self.leagues[l].teams;
            self.leagues[l].level = ts.iter().map(|&t| self.clubs[t].level).sum::<f32>() / ts.len().max(1) as f32;
        }
        for &l in &neue {
            let lv = self.leagues[l].level;
            for c in self.leagues[l].teams.clone() { for p in self.clubs[c].squad.clone() { self.players[p].value = crate::world::market_value(&self.players[p], self.season, lv); } }
            self.make_fixtures(l);
            self.nachholen(l);
            self.anstoss_verteilen(l);
            // the kick-off slots move a match up to two days; none may land on a day already gone
            let heute = self.day;
            for f in self.leagues[l].fixtures.iter_mut() { f.day = f.day.max(heute + 1); }
        }
        self.rng = wuerfel;
        e.ligen = neue.len();
        e
    }
    /// Match days of league `l` on or before today move to free days after today, each one at least three days from
    /// another match day of the league (two matches a week), in their order.
    fn nachholen(&mut self, l: usize) {
        let heute = self.day;
        let tage: HashSet<u32> = self.leagues[l].fixtures.iter().map(|f| f.day).collect();
        let mut alt: Vec<u32> = tage.iter().copied().filter(|&t| t <= heute).collect();
        alt.sort();
        let mut belegt: Vec<u32> = tage.iter().copied().filter(|&t| t > heute).collect();
        let mut neu: HashMap<u32, u32> = HashMap::new();
        let mut t = heute + 3;
        for a in alt {
            while belegt.iter().any(|&b| b.abs_diff(t) < 3) { t += 1; }
            neu.insert(a, t);
            belegt.push(t);
        }
        for f in self.leagues[l].fixtures.iter_mut() { if let Some(&t) = neu.get(&f.day) { f.day = t; } }
    }
}

impl crate::game::Career {
    /// World::laender_nachtragen, then the new clubs that came short (players already in the career) get young players.
    pub fn laender_nachtragen(&mut self, quelle: &World, laender: &[String]) -> Ergebnis {
        let n = self.world.clubs.len();
        let mut e = self.world.laender_nachtragen(quelle, laender);
        let m = self.world.players.len();
        for c in n..self.world.clubs.len() { self.kader_regens(c); }
        e.spieler += self.world.players.len() - m;
        e
    }
}

/// The command line (`--laender-nachtragen`): the save is kept as sicherungen/<name>.vor-nachtragen.json (not next to it:
/// every .json there is listed as a career), then written
/// with the new countries. CalcioM must be closed (it would save its own state over it).
pub fn kommando(spielstand: &str, welt: &str, laender: &str) -> Result<String, String> {
    let pfad = std::path::Path::new(spielstand);
    let mut c = crate::game::load(pfad)?;
    let q = World::from_pesdb(&std::path::Path::new(welt).join("common/etc/pesdb"), c.world.rng.0 ^ 0x6e61)?;
    let laender: Vec<String> = laender.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
    let e = c.laender_nachtragen(&q, &laender);
    if e.ligen == 0 { return Err(format!("Nichts nachgetragen: {} sind schon in der Karriere oder nicht in {welt}.", laender.join(", "))); } // roh
    let ordner = pfad.parent().unwrap_or(std::path::Path::new(".")).join(crate::id("sicherungen"));
    std::fs::create_dir_all(&ordner).map_err(|e| e.to_string())?;
    let sicherung = ordner.join(pfad.with_extension(crate::id("vor-nachtragen.json")).file_name().unwrap_or_default());
    std::fs::copy(pfad, &sicherung).map_err(|e| e.to_string())?;
    let tmp = pfad.with_extension(crate::id("tmp"));
    std::fs::write(&tmp, serde_json::to_vec(&c).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, pfad).map_err(|e| e.to_string())?;
    Ok(format!("{} Länder, {} Ligen, {} Vereine, {} Spieler, {} Pokale nachgetragen ({} schon da, {} neue Ids). Sicherung: {}", e.laender.len(), e.ligen, e.vereine, e.spieler, e.pokale, e.schon_da, e.neue_ids, sicherung.display())) // roh
}

/// The own club's next matches as text lines (day, time, competition, pairing): the first `n`, or the European ones.
fn naechste(c: &crate::game::Career, n: usize, nur_europa: bool) -> Vec<String> {
    let w = &c.world;
    let mut v: Vec<(u32, u16, String, usize, usize)> = vec![];
    if !nur_europa { for l in &w.leagues { for f in l.fixtures.iter().filter(|f| f.hg < 0 && (f.h == c.own || f.a == c.own)) { v.push((f.day, f.zeit, l.name.clone(), f.h, f.a)); } } }
    for cup in w.cups.iter().filter(|x| !nur_europa || (1..=3).contains(&x.kind)) { for x in cup.fx.iter().filter(|x| x.f.hg < 0 && (x.f.h == c.own || x.f.a == c.own)) { v.push((x.f.day, x.f.zeit, cup.name.clone(), x.f.h, x.f.a)); } }
    v.sort_by_key(|x| (x.0, x.1));
    v.into_iter().take(n).map(|(d, z, wb, h, a)| format!("  {} {} {}  {} – {} ({wb})", crate::date::wd(d), crate::date::short(w.season, d), crate::ligaregeln::zeit_text(z), w.clubs[h].name, w.clubs[a].name)).collect() // roh
}

/// The command line (`--anstoss-nachtragen <save.json>`): kick-off times of the future matches by today's rules
/// (World::anstoss_nachtragen), the save kept first as sicherungen/<name>.vor-anstoss.json. CalcioM must be closed.
pub fn anstoss_kommando(spielstand: &str) -> Result<String, String> {
    let pfad = std::path::Path::new(spielstand);
    // before: the save as it is on disk (load would already make the times up)
    let mut roh: crate::game::Career = serde_json::from_slice(&std::fs::read(pfad).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let (vorher, euro_vorher) = (naechste(&roh, 5, false), naechste(&roh, 4, true));
    let n = roh.world.anstoss_nachtragen();
    drop(roh);
    let mut c = crate::game::load(pfad)?;
    c.world.anstoss_nachtragen(); // a save already made up: the same times again
    let ordner = pfad.parent().unwrap_or(std::path::Path::new(".")).join(crate::id("sicherungen"));
    std::fs::create_dir_all(&ordner).map_err(|e| e.to_string())?;
    let sicherung = ordner.join(pfad.with_extension(crate::id("vor-anstoss.json")).file_name().unwrap_or_default());
    std::fs::copy(pfad, &sicherung).map_err(|e| e.to_string())?;
    let tmp = pfad.with_extension(crate::id("tmp"));
    std::fs::write(&tmp, serde_json::to_vec(&c).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, pfad).map_err(|e| e.to_string())?;
    Ok(format!("{n} künftige Spiele mit neuer Anstoßzeit. Sicherung: {}\nNächste Spiele vorher:\n{}\nnachher:\n{}\nEuropapokal vorher:\n{}\nnachher:\n{}", sicherung.display(), vorher.join("\n"), naechste(&c, 5, false).join("\n"), euro_vorher.join("\n"), naechste(&c, 4, true).join("\n"))) // roh
}

#[cfg(test)]
mod t {
    use std::collections::{HashMap, HashSet};
    const LIVECPK: &str = "/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk";
    const TOP10: [&str; 10] = ["Paraguay", "Polen", "Uruguay", "Peru", "Ungarn", "Südkorea", "Rumänien", "Zypern", "Israel", "Serbien"];

    /// Everything that was there stays byte for byte; the new part is complete and plays from tomorrow.
    fn pruefen(vor: &crate::world::World, w: &crate::world::World, e: &super::Ergebnis) {
        fn j<T: serde::Serialize + ?Sized>(x: &T) -> String { serde_json::to_string(x).unwrap() }
        assert_eq!(j(&vor.clubs[..]), j(&w.clubs[..vor.clubs.len()]), "clubs unchanged");
        assert_eq!(j(&vor.players[..]), j(&w.players[..vor.players.len()]), "players unchanged");
        assert_eq!(j(&vor.leagues[..]), j(&w.leagues[..vor.leagues.len()]), "leagues unchanged");
        assert_eq!(j(&vor.cups[..]), j(&w.cups[..]), "cups unchanged");
        assert_eq!((w.season, w.day), (vor.season, vor.day));
        assert!(e.ligen > 0 && w.leagues.len() == vor.leagues.len() + e.ligen && w.clubs.len() == vor.clubs.len() + e.vereine && w.players.len() == vor.players.len() + e.spieler);
        let ids: HashSet<u32> = w.players.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), w.players.len(), "no player id twice");
        assert!(w.next_id > *ids.iter().max().unwrap());
        let mut cids: HashSet<u32> = HashSet::new();
        for (i, c) in w.clubs.iter().enumerate() { if !cids.insert(c.id) { eprintln!("doppelt: {} {} {} (neu ab {})", i, c.id, c.name, vor.clubs.len()); } }
        assert_eq!(cids.len(), w.clubs.len(), "no club id twice");
        let keys: HashSet<&str> = w.leagues.iter().map(|l| l.key.as_str()).collect();
        assert_eq!(keys.len(), w.leagues.len(), "no league key twice");
        for l in &w.leagues[vor.leagues.len()..] {
            let n = l.teams.len();
            assert!(n >= 10 && l.fixtures.len() >= n * (n - 1) / 2, "{} {}", l.name, l.fixtures.len());
            assert!(l.fixtures.iter().all(|f| f.day > w.day && f.hg < 0), "{}: only matches still to play", l.name);
            for &c in &l.teams {
                let k = &w.clubs[c];
                assert!(k.fremd && w.leagues[k.league].key == l.key && k.squad.len() >= 11, "{} {}", k.name, k.squad.len());
                assert!(k.squad.iter().all(|&p| w.players[p].team == c as i32));
            }
        }
    }
    fn tage(c: &mut crate::game::Career, n: u32) -> std::time::Duration {
        let t = std::time::Instant::now();
        for _ in 0..n {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            (c.ultimatum, c.press, c.fired) = (None, None, false);
            c.end_day().unwrap();
        }
        t.elapsed()
    }

    /// MyWorld career on day 60, ten GigaPack countries added: the old world unchanged, the new leagues play.
    #[test]
    fn myworld_plus_gigapack() {
        let (my, giga) = (std::path::Path::new(LIVECPK).join("_FL26MyWorld"), std::path::Path::new(LIVECPK).join("_FL26Megapack"));
        if !crate::fl27::echte_welt(&my) || !crate::fl27::echte_welt(&giga) { return; }
        let w = crate::world::World::from_pesdb(&my.join("common/etc/pesdb"), 3).unwrap();
        let own = w.clubs.iter().position(|c| c.name.contains("Sunderland")).unwrap();
        let mut c = crate::game::Career::new(w, own, "Test");
        c.mensch.vertrag_bis = u32::MAX;
        c.db_live = false;
        c.world.day = 60;
        let q = crate::world::World::from_pesdb(&giga.join("common/etc/pesdb"), 3).unwrap();
        let vor = c.world.clone();
        let laender: Vec<String> = TOP10.iter().map(|x| x.to_string()).chain(["England".into()]).collect();
        let e = c.laender_nachtragen(&q, &laender);
        eprintln!("{e:?}");
        assert!(!e.laender.contains(&"England".to_string()) && e.laender.len() == 10, "a country already there stays out");
        pruefen(&vor, &c.world, &e);
        // the FL27 sync leaves the new clubs out
        let mut a = vec![];
        let known: HashSet<u32> = c.world.players.iter().map(|p| p.id).collect();
        crate::game::asg_abgleichen(&c.world, &mut a, &known, &[]).unwrap();
        let fremd: HashSet<u32> = c.world.clubs.iter().filter(|k| k.fremd).map(|k| k.id).collect();
        assert!(!a.iter().any(|x| fremd.contains(&x.team)), "nothing assigned to a club FL27 does not know");
        tage(&mut c, 10);
        let neu = &c.world.leagues[vor.leagues.len()..];
        assert!(neu.iter().all(|l| l.fixtures.iter().any(|f| f.hg >= 0)), "every new league has played");
        // twice: nothing more
        let n = c.world.clubs.len();
        assert_eq!(c.laender_nachtragen(&q, &laender).ligen, 0);
        assert_eq!(c.world.clubs.len(), n);
    }

    /// On a copy of a career (never the real one): ten GigaPack countries in, saved and loaded, 30 days on, compared with
    /// 30 days of the same copy without them. CALCIOM_KARRIEREN=<temp> CALCIOM_SPIELSTAND=<copy> cargo test --release
    /// nachtragen::t::kopie -- --ignored --nocapture
    #[test]
    #[ignore]
    fn kopie() {
        let p = std::path::PathBuf::from(std::env::var("CALCIOM_SPIELSTAND").expect("CALCIOM_SPIELSTAND"));
        assert!(std::env::var("CALCIOM_KARRIEREN").is_ok(), "only with a temporary careers folder");
        let mut ohne = crate::game::load(&p).unwrap();
        ohne.db_live = false;
        let own = ohne.own;
        let vorher = (ohne.world.clubs[own].squad.clone(), ohne.world.clubs[own].balance, ohne.world.table(ohne.league()).iter().map(|r| (r.club, r.pts)).collect::<Vec<_>>(), ohne.world.day);
        let t = std::time::Instant::now();
        let q = crate::world::World::from_pesdb(&std::path::Path::new(LIVECPK).join("_FL26Megapack/common/etc/pesdb"), 11).unwrap();
        let mut mit = ohne.clone();
        // CALCIOM_LAENDER=alle: every country of the GigaPack (for the speed), else the ten strongest missing
        let laender: Vec<String> = if std::env::var("CALCIOM_LAENDER").is_ok_and(|x| x == "alle") { q.leagues.iter().map(|l| l.land.clone()).collect() } else { TOP10.map(String::from).to_vec() };
        let e = mit.laender_nachtragen(&q, &laender);
        eprintln!("nachgetragen in {:?}: {e:?}", t.elapsed());
        pruefen(&ohne.world, &mit.world, &e);
        assert_eq!(vorher, (mit.world.clubs[own].squad.clone(), mit.world.clubs[own].balance, mit.world.table(mit.league()).iter().map(|r| (r.club, r.pts)).collect::<Vec<_>>(), mit.world.day));
        // saved and loaded like the game does
        mit.save().unwrap();
        let groesse = (std::fs::metadata(mit.save_path()).unwrap().len(), std::fs::metadata(&p).unwrap().len());
        let mut mit = crate::game::load(&mit.save_path()).unwrap();
        mit.db_live = false;
        pruefen(&ohne.world, &mit.world, &e);
        eprintln!("Spielstand {} MB statt {} MB", groesse.0 / 1_000_000, groesse.1 / 1_000_000);
        let (a, b) = (tage(&mut ohne, 30), tage(&mut mit, 30));
        eprintln!("30 Tage: ohne {:?} ({} ms/Tag), mit {:?} ({} ms/Tag)", a, a.as_millis() / 30, b, b.as_millis() / 30);
        let neu = &mit.world.leagues[ohne.world.leagues.len()..];
        for l in neu { eprintln!("{} – {}: {} Vereine, {} von {} Spielen gespielt", l.land, l.name, l.teams.len(), l.fixtures.iter().filter(|f| f.hg >= 0).count(), l.fixtures.len()); }
        assert!(neu.iter().all(|l| l.fixtures.iter().any(|f| f.hg >= 0)));
        let (o, m) = (ohne.world.clubs[own].squad.len(), mit.world.clubs[own].squad.len());
        eprintln!("Sunderland nach 30 Tagen (ohne/mit): Kader {o}/{m}, Platz {}/{}, Kasse {:.0}/{:.0}", ohne.world.rank_of(own), mit.world.rank_of(own), ohne.world.clubs[own].balance, mit.world.clubs[own].balance);
        // CALCIOM_SPIELSTAND_TAGE=<n>: further on with the new countries (season change: promotion, cups, Europe)
        let n: u32 = std::env::var("CALCIOM_SPIELSTAND_TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
        if n > 0 {
            let s0 = mit.world.season;
            let t = tage(&mut mit, n);
            eprintln!("{n} Tage weiter in {t:?}: Saison {} Tag {}", mit.world.season, mit.world.day);
            if mit.world.season > s0 {
                let laender: HashSet<&str> = TOP10.into_iter().collect();
                for c in mit.world.cups.iter().filter(|c| laender.contains(c.country.as_str()) || c.teams.iter().any(|&t| mit.world.club(t).fremd)) {
                    eprintln!("Wettbewerb {} ({}): {} Teilnehmer, davon {} nachgetragen", c.name, c.country, c.teams.len(), c.teams.iter().filter(|&&t| mit.world.club(t).fremd).count());
                }
                for l in &mit.world.leagues[ohne.world.leagues.len()..] { assert!(l.fixtures.len() >= l.teams.len() * (l.teams.len() - 1) / 2, "{} has a new season", l.name); }
            }
        }
    }

    /// Only reading: which countries the GigaPack has beyond a career, and whether club and player ids clash.
    /// CALCIOM_SPIELSTAND=<copy> cargo test --release nachtragen::t::analyse -- --ignored --nocapture
    #[test]
    #[ignore]
    fn analyse() {
        let p = std::path::PathBuf::from(std::env::var("CALCIOM_SPIELSTAND").expect("CALCIOM_SPIELSTAND"));
        let c: crate::game::Career = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        let w = &c.world;
        let t = std::time::Instant::now();
        let g = crate::world::World::from_pesdb(&std::path::Path::new(LIVECPK).join("_FL26Megapack/common/etc/pesdb"), 7).unwrap();
        let my = crate::pesdb::read_world(&std::path::Path::new(LIVECPK).join("_FL26MyWorld/common/etc/pesdb")).unwrap();
        eprintln!("GigaPack gelesen in {:?}: {} Ligen, {} Vereine, {} Spieler; Karriere Saison {} Tag {}: {} Ligen", t.elapsed(), g.leagues.len(), g.clubs.len(), g.players.len(), w.season, w.day, w.leagues.len());
        let laender: HashSet<&str> = w.leagues.iter().map(|l| l.land.as_str()).collect();
        let mut fehlen: Vec<(String, f32, Vec<String>, usize)> = vec![];
        for l in &g.leagues {
            if laender.contains(l.land.as_str()) { continue; }
            match fehlen.iter_mut().find(|x| x.0 == l.land) {
                Some(x) => { x.1 = x.1.max(if l.stufe <= 1 { l.level } else { 0.0 }); x.2.push(format!("{} ({} V.)", l.name, l.teams.len())); x.3 += l.teams.len(); }
                None => fehlen.push((l.land.clone(), if l.stufe <= 1 { l.level } else { 0.0 }, vec![format!("{} ({} V.)", l.name, l.teams.len())], l.teams.len())),
            }
        }
        fehlen.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (land, lv, ls, n) in &fehlen { eprintln!("FEHLT\t{land}\t{lv:.1}\t{n}\t{}", ls.join("; ")); }
        // countries in both: leagues the career lacks
        for l in g.leagues.iter().filter(|l| laender.contains(l.land.as_str()) && !w.leagues.iter().any(|x| x.land == l.land && x.name == l.name)) {
            eprintln!("TEIL\t{}\t{}\t{} V.", l.land, l.name, l.teams.len());
        }
        // ids: GigaPack clubs against the career and MyWorld
        let wc: HashMap<u32, &str> = w.clubs.iter().map(|c| (c.id, c.name.as_str())).collect();
        let myc: HashMap<u32, &str> = my.teams.iter().map(|t| (t.id, t.name.as_str())).collect();
        let neu: Vec<&crate::world::Club> = g.clubs.iter().filter(|c| !laender.contains(g.leagues[c.league].land.as_str())).collect();
        let (mut gleich, mut anders, mut my_anders) = (0, vec![], 0);
        for c in &neu {
            match wc.get(&c.id) { Some(n) if *n == c.name => gleich += 1, Some(n) => anders.push(format!("{} = {} / {}", c.id, c.name, n)), None => {} }
            if myc.get(&c.id).is_some_and(|n| *n != c.name) { my_anders += 1; }
        }
        eprintln!("neue Vereine {}: Id schon in Karriere gleich {gleich}, anders {} {:?}; Id in MyWorld mit anderem Verein {my_anders}", neu.len(), anders.len(), &anders[..anders.len().min(8)]);
        // the same clubs (by name) in both worlds: same id?
        let gn: HashMap<&str, u32> = g.clubs.iter().map(|c| (c.name.as_str(), c.id)).collect();
        let (mut ja, mut nein) = (0, vec![]);
        for c in &w.clubs { match gn.get(c.name.as_str()) { Some(&i) if i == c.id => ja += 1, Some(&i) => nein.push(format!("{} {}≠{}", c.name, c.id, i)), None => {} } }
        eprintln!("Karrierevereine im GigaPack (Name): gleiche Id {ja}, andere Id {} {:?}", nein.len(), &nein[..nein.len().min(8)]);
        // players
        let wp: HashMap<u32, &crate::world::Player> = w.players.iter().map(|p| (p.id, p)).collect();
        let myp: HashSet<u32> = my.teams.iter().flat_map(|t| t.squad.iter().map(|p| p.id)).chain(my.pool.iter().map(|p| p.id)).collect();
        let (mut np, mut drin_gleich, mut drin_anders, mut in_my) = (0, 0, vec![], 0);
        for c in &neu { for &i in &c.squad {
            let p = &g.players[i];
            np += 1;
            match wp.get(&p.id) { Some(q) if q.name == p.name => drin_gleich += 1, Some(q) => drin_anders.push(format!("{} {} / {}", p.id, p.name, q.name)), None => {} }
            if myp.contains(&p.id) { in_my += 1; }
        } }
        eprintln!("neue Spieler {np}: schon in Karriere (gleicher Name) {drin_gleich}, Id mit anderem Spieler {} {:?}; in MyWorld-Player.bin {in_my}; Karriere next_id {}", drin_anders.len(), &drin_anders[..drin_anders.len().min(5)], w.next_id);
        let fk: HashSet<&str> = g.leagues.iter().filter(|l| !laender.contains(l.land.as_str())).map(|l| l.key.as_str()).collect();
        eprintln!("Ligaschlüssel doppelt: {:?}", w.leagues.iter().filter(|l| fk.contains(l.key.as_str())).map(|l| &l.key).collect::<Vec<_>>());
    }
}
