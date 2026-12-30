//! Measuring run for club profiles and characters (ignored test, prints numbers only): the same seeds and days before and
//! after a change. `CALCIOM_SAMEN=7,11 CALCIOM_JAHRE=3 cargo test --release identitaet_messen -- --ignored --nocapture`.
//! `CALCIOM_OHNE=charaktere` switches a feature off, so one binary measures both sides; `CALCIOM_VEREIN=<n>` picks the club.
use crate::game::*;
use crate::mensch::{charakter, typen, EGO, FUEHRUNG};
use crate::world::testwelt;

fn verteilung(c: &Career) -> String {
    let mut o: Vec<f32> = c.world.players.iter().filter(|p| p.team >= 0).map(|p| p.ovr).collect();
    o.sort_by(f32::total_cmp);
    let (mut n, mut mit, mut ego, mut fuehrt) = (0, 0, 0, 0);
    let mut je: std::collections::BTreeMap<&str, usize> = Default::default();
    for p in c.world.players.iter().filter(|p| p.team >= 0 && p.youth == 0) {
        let mut q = p.clone();
        q.ps.ch = charakter(p.id, p.age, o.partition_point(|&x| x < p.ovr) as f32 / o.len() as f32 * 100.0, c.mensch.charakter_modell == 1);
        (q.ps.an, q.ps.sh) = (true, vec![0.0; 10]);
        n += 1;
        ego += (q.ps.ch[EGO] >= 65.0) as usize;
        fuehrt += (q.ps.ch[FUEHRUNG] >= 70.0) as usize;
        let t = typen(&q);
        mit += !t.is_empty() as usize;
        if let Some(t) = t.first() { *je.entry(t).or_default() += 1; }
    }
    let z = |x: usize| format!("{:.1} %", x as f32 / n as f32 * 100.0);
    format!("{n} players, with a type {}, ego from 65 {}, leadership from 70 {}; {}", z(mit), z(ego), z(fuehrt), je.iter().map(|(k, v)| format!("{k} {}", z(*v))).collect::<Vec<_>>().join(", "))
}

/// The types in the own squad, as the profile names them.
fn kader(c: &Career) -> String {
    let mut je: std::collections::BTreeMap<&str, usize> = Default::default();
    for p in c.squad() { *je.entry(c.charaktertyp(p).unwrap_or("none")).or_default() += 1; } // roh
    format!("{je:?}")
}

#[test]
#[ignore]
fn identitaet_messen() {
    let env = |k: &str, s: &str| std::env::var(k).unwrap_or(s.into());
    let jahre: u32 = env("CALCIOM_JAHRE", "3").parse().unwrap();
    let samen: Vec<u64> = env("CALCIOM_SAMEN", "7,11").split(',').map(|x| x.parse().unwrap()).collect();
    // one after the other: the time per day is measured
    for saat in samen {
        let mut c = Career::new(testwelt(saat), env("CALCIOM_VEREIN", "0").parse().unwrap(), crate::id("Test"));
        for f in env("CALCIOM_OHNE", "").split(',').filter(|f| !f.is_empty()) { c.set_feature(f, false); }
        println!("seed {saat} characters: {}", verteilung(&c));
        println!("seed {saat} own squad, {} level {:.0}: {}", c.club().name, c.club().level, kader(&c));
        let mut o: Vec<f32> = c.world.players.iter().filter(|p| p.team >= 0 && p.youth == 0).map(|p| p.ovr).collect();
        o.sort_by(f32::total_cmp);
        // "good": the best tenth of the world on the first day
        let gut = o[o.len() * 9 / 10];
        println!("seed {saat}: {} clubs, {} players, good from {gut:.1}", c.world.clubs.len(), o.len());
        let mut s = Saison::default();
        // free agents under 34 without the placeholders: since when, how long until a club took them
        let mut frei: std::collections::HashMap<usize, u32> = Default::default();
        let (mut dauer, mut lage): (Vec<u32>, String) = Default::default();
        let profile: Vec<_> = c.world.clubs.iter().map(|k| k.profil.clone()).collect();
        for _ in 0..jahre * crate::date::SEASON_DAYS {
            let team: Vec<i32> = c.world.players.iter().map(|p| p.team).collect();
            let stand: Vec<(f32, bool, bool)> = c.world.players.iter().map(|p| (p.ovr, p.leihe.is_some(), p.listed)).collect();
            let level: Vec<f32> = c.world.clubs.iter().map(|k| k.level).collect();
            let wunsch: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].ps.wunsch).collect();
            let (strafen, saison) = (c.mensch.strafen.len(), c.world.season);
            let spieltag = c.today_match().is_some();
            if spieltag { let r = c.prepare_match(None); c.apply_own_match(r); }
            for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done {
                if let Action::Wahl { art, .. } = &c.inbox[i].action { *s.vorfall.entry(art.split(':').next().unwrap_or(art).to_string()).or_default() += 1; c.answer(i, true, 0); }
            } }
            (c.ultimatum, c.fired, c.press) = (None, false, None);
            let (heute, zu) = (c.abs(), c.in_window().is_none());
            let t = std::time::Instant::now();
            c.end_day().unwrap();
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            let wechsel = c.world.season != saison;
            if zu && !wechsel { s.zeit.push(ms); }
            s.strafen += c.mensch.strafen.len().saturating_sub(strafen);
            s.konflikte += c.mensch.konflikte.iter().filter(|k| k.seit == heute || k.seit == heute + 1).count();
            s.wuensche += c.squad().into_iter().filter(|&p| c.world.players[p].ps.wunsch && !wunsch.contains(&p)).count();
            let sq = c.squad();
            s.moral.push(sq.iter().map(|&p| c.world.players[p].morale).sum::<f32>() / sq.len() as f32);
            s.geist.push(c.mensch.teamgeist);
            for p in 0..team.len() {
                let pl = &c.world.players[p];
                let (von, nach) = (team[p], pl.team);
                if von < 0 || nach == von || von == c.own as i32 || nach == c.own as i32 || stand[p].1 || pl.leihe.is_some() { continue; }
                if wechsel && nach == -1 { s.frei += 1; s.frei_gut += (stand[p].0 >= gut) as usize; continue; }
                if nach < 0 { continue; }
                let (v, n) = (von as usize, nach as usize);
                if c.world.erste_von(v) == Some(n) || c.world.erste_von(n) == Some(v) { continue; }
                s.wechsel += 1;
                s.geld += c.world.abloese.get(&p).copied().unwrap_or(0.0);
                if pl.age < 30 && stand[p].0 >= gut && level[v] - level[n] >= 4.0 && stand[p].0 > level[n] + 2.0 {
                    s.tief += 1;
                    s.tief_gelistet += stand[p].2 as usize;
                    if s.beispiele.len() < 6 { s.beispiele.push(format!("{} {} ({:.0}) {} {:.0} -> {} {:.0}{}", pl.name, pl.age, stand[p].0, c.world.clubs[v].name, level[v], c.world.clubs[n].name, level[n], if stand[p].2 { crate::id(" listed") } else { "" })); }
                }
            }
            for p in 0..c.world.players.len() {
                let pl = &c.world.players[p];
                if pl.team == -1 && pl.youth == 0 && !pl.ist_platzhalter() { frei.entry(p).or_insert(c.abs()); }
                else if let Some(t) = frei.remove(&p) { if pl.team >= 0 && pl.ovr >= 70.0 && pl.age < 34 { dauer.push(c.abs() - t); } }
            }
            if [1, 42, 62, 120, 240, 360].contains(&c.world.day) {
                let da = |ab: f32| { let mut v: Vec<u32> = frei.iter().filter(|(p, _)| c.world.players[**p].ovr >= ab && c.world.players[**p].age < 34).map(|x| c.abs() - x.1).collect(); v.sort(); (v.len(), v.get(v.len() / 2).copied().unwrap_or(0)) };
                let (a, b) = (da(70.0), da(78.0));
                lage += &format!(" | day {}: {} from 70 ({} d), {} from 78 ({} d)", c.world.day, a.0, a.1, b.0, b.1);
            }
            if wechsel {
                dauer.sort();
                println!("seed {saat} season {saison} free agents, median days so far{lage}; found a club {} from 70, after a median of {} days", dauer.len(), dauer.get(dauer.len() / 2).copied().unwrap_or(0));
                (dauer, lage) = Default::default();
            }
            if wechsel { assert!(c.world.clubs.iter().zip(&profile).all(|(k, p)| k.profil == *p), "a club keeps its profile"); }
            if wechsel {
                let ki: Vec<usize> = (0..c.world.clubs.len()).filter(|&k| k != c.own && c.world.erste_von(k).is_none()).collect();
                let k: Vec<usize> = ki.iter().map(|&k| c.world.profis(k)).collect();
                let ohne = c.world.players.iter().filter(|p| p.team == -1 && p.ovr >= gut && p.age < 33).count();
                let mittel = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
                s.zeit.sort_by(f64::total_cmp);
                println!("seed {saat} season {saison}: moves {} ({:.0} M), squads {}..{} mean {:.1}, clubs in the red {} of {}, good under 30 to a clearly weaker club {} (listed {})", s.wechsel, s.geld / 1e6, k.iter().min().unwrap(), k.iter().max().unwrap(), k.iter().sum::<usize>() as f32 / k.len() as f32,
                    ki.iter().filter(|&&k| c.world.clubs[k].balance < 0.0).count(), ki.len(), s.tief, s.tief_gelistet);
                println!("  contracts run out: {} left, {} of them good; good without a club after the change {ohne}; day with the window shut: median {:.0} ms, mean {:.0} ms", s.frei, s.frei_gut, s.zeit[s.zeit.len() / 2], s.zeit.iter().sum::<f64>() / s.zeit.len() as f64);
                println!("  morale {:.1}, team spirit mean {:.1} lowest {:.1}, wishes to leave {}, discipline cases {}, conflicts {}", mittel(&s.moral), mittel(&s.geist), s.geist.iter().fold(100.0f32, |a, &b| a.min(b)), s.wuensche, s.strafen, s.konflikte);
                let unz = c.squad().into_iter().filter(|&p| c.world.players[p].ps.unzufrieden).count();
                println!("  own squad: {}; unhappy at the end {unz}; questions to the manager {}: {:?}", kader(&c), s.vorfall.values().sum::<usize>(), s.vorfall);
                for b in &s.beispiele { println!("    {b}"); }
                s = Saison::default();
            }
        }
        println!("seed {saat}: save {:.2} MB", serde_json::to_vec(&c).unwrap().len() as f64 / 1e6);
    }
}

#[derive(Default)]
struct Saison { wechsel: usize, geld: f64, tief: usize, tief_gelistet: usize, frei: usize, frei_gut: usize, zeit: Vec<f64>, strafen: usize, konflikte: usize, wuensche: usize, moral: Vec<f32>, geist: Vec<f32>, vorfall: std::collections::BTreeMap<String, usize>, beispiele: Vec<String> }

/// Milliseconds per day: 30 days of autumn (window shut) and July after the first change of season, CALCIOM_SAMEN as above.
/// Run it alone on a quiet machine: `cargo test --release tage_messen -- --ignored --nocapture`.
#[test]
#[ignore]
fn tage_messen() {
    let saat = std::env::var("CALCIOM_SAMEN").ok().and_then(|x| x.parse().ok()).unwrap_or(7);
    let mut c = Career::new(testwelt(saat), 0, crate::id("Test"));
    let (mut herbst, mut juli): (Vec<f64>, Vec<f64>) = Default::default();
    let start = c.world.season;
    while c.world.season == start || c.world.day <= 31 {
        if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
        for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done && matches!(c.inbox[i].action, Action::Wahl { .. }) { c.answer(i, true, 0); } }
        (c.ultimatum, c.fired, c.press) = (None, false, None);
        let (tag, neu) = (c.world.day, c.world.season != start);
        let t = std::time::Instant::now();
        c.end_day().unwrap();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if neu { juli.push(ms); } else if (100..130).contains(&tag) { herbst.push(ms); }
    }
    for (n, mut v) in [(crate::id("autumn"), herbst), (crate::id("July"), juli)] {
        let summe: f64 = v.iter().sum();
        v.sort_by(f64::total_cmp);
        println!("TAGE {saat} {n}: {} days, median {:.0} ms, mean {:.0} ms, longest {:.0} ms", v.len(), v[v.len() / 2], summe / v.len() as f64, v[v.len() - 1]);
    }
}

/// An older career (a copy in CALCIOM_KARRIEREN, its name in CALCIOM_NAME): loads, converted once with a copy beside it, not
/// again on the next loading; squads, money and contracts as before; then CALCIOM_TAGE days.
#[test]
#[ignore]
fn alte_karriere_laden() {
    let ordner = std::path::PathBuf::from(std::env::var("CALCIOM_KARRIEREN").expect("CALCIOM_KARRIEREN"));
    assert!(ordner.is_absolute() && !ordner.starts_with(std::env::var("HOME").unwrap()), "only a copy");
    let name = std::env::var("CALCIOM_NAME").unwrap();
    let pfad = ordner.join(format!("{name}.json"));
    let roh: serde_json::Value = serde_json::from_slice(&std::fs::read(&pfad).unwrap()).unwrap();
    assert!(roh["mensch"]["charakter_modell"].is_null() && roh["world"]["clubs"][0]["profil"].is_null(), "a save from before");
    let mut c = crate::game::load(&pfad).unwrap();
    let sicherung = ordner.join(crate::id("sicherungen")).join(format!("{name}.vor-charakteren.json"));
    assert!(sicherung.exists() && std::fs::read(&sicherung).unwrap() == std::fs::read(&pfad).unwrap());
    assert_eq!(c.mensch.charakter_modell, 1);
    assert!(c.world.clubs.iter().all(|k| k.profil.is_some()));
    // the save against the loaded world: nothing but the new things may differ here
    let mut anders: Vec<String> = vec![];
    for (i, k) in c.world.clubs.iter().enumerate() {
        let r = &roh["world"]["clubs"][i];
        let kader: Vec<u64> = r["squad"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect();
        if kader != k.squad.iter().map(|&x| x as u64).collect::<Vec<_>>() { anders.push(format!("squad {}", k.name)); }
        if (r["balance"].as_f64().unwrap() - k.balance).abs() > 0.01 { anders.push(format!("money {}", k.name)); }
        if r["rep"].as_f64().unwrap() as f32 != k.rep { anders.push(format!("reputation {}", k.name)); }
    }
    let (mut vertrag, mut gemischt) = (0, 0);
    for (i, p) in c.world.players.iter().enumerate() {
        let r = &roh["world"]["players"][i];
        vertrag += (r["contract_end"].as_u64() != Some(p.contract_end as u64) || r["wage"].as_f64().unwrap() != p.wage || r["team"].as_i64() != Some(p.team as i64)) as usize;
        gemischt += (r["ps"]["an"].as_bool() == Some(true) && (r["ps"]["sh"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect::<Vec<_>>() != p.ps.sh || r["morale"].as_f64().unwrap() as f32 != p.morale)) as usize;
    }
    println!("LADEN {name}: {} clubs, {} players; different after loading: {} clubs {:?}, contracts {vertrag}, shifts or morale {gemischt}", c.world.clubs.len(), c.world.players.len(), anders.len(), anders.iter().take(6).collect::<Vec<_>>());
    println!("LADEN {name}: own squad {}", kader(&c));
    c.save().unwrap();
    let werte: Vec<Vec<f32>> = c.world.players.iter().map(|p| p.ps.ch.clone()).collect();
    let alter = std::fs::metadata(&sicherung).unwrap().modified().unwrap();
    let mut d = crate::game::load(&pfad).unwrap();
    assert_eq!(std::fs::metadata(&sicherung).unwrap().modified().unwrap(), alter);
    assert!(!d.charaktere_veraltet() && d.world.players.iter().map(|p| &p.ps.ch).eq(werte.iter()), "converted once");
    assert!(d.world.clubs.iter().zip(&c.world.clubs).all(|(a, b)| a.profil == b.profil && a.squad == b.squad && a.balance == b.balance));
    let sq = |c: &Career| c.squad().iter().map(|&p| c.world.players[p].morale).sum::<f32>() / c.squad().len() as f32;
    let (vorher, geist) = (sq(&d), d.mensch.teamgeist);
    for _ in 0..std::env::var("CALCIOM_TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(14) {
        if d.today_match().is_some() { let r = d.prepare_match(None); d.apply_own_match(r); }
        d.end_day().unwrap();
    }
    for (k, cl) in d.world.clubs.iter().enumerate() { for &p in &cl.squad { assert_eq!(d.world.players[p].team, k as i32); } }
    d.save().unwrap();
    println!("LADEN {name}: plays on to season {} day {}; morale {vorher:.1} -> {:.1}, team spirit {geist:.1} -> {:.1}", d.world.season, d.world.day, sq(&d), d.mensch.teamgeist);
}

/// Morale of the own squad over CALCIOM_TAGE days in a copy of a career (CALCIOM_KARRIEREN, CALCIOM_NAME, CALCIOM_SAMEN).
#[test]
#[ignore]
fn moral_verlauf_karriere() {
    let ordner = std::path::PathBuf::from(std::env::var("CALCIOM_KARRIEREN").expect("CALCIOM_KARRIEREN"));
    assert!(ordner.is_absolute() && !ordner.starts_with(std::env::var("HOME").unwrap()), "only a copy");
    let name = std::env::var("CALCIOM_NAME").unwrap();
    let mut d = crate::game::load(&ordner.join(format!("{name}.json"))).unwrap();
    d.world.rng.0 ^= std::env::var("CALCIOM_SAMEN").ok().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0) << 20;
    let sq = |c: &Career| { let s = c.squad(); let n = s.len() as f32; (s.iter().map(|&p| c.world.players[p].morale).sum::<f32>() / n, s.iter().filter(|&&p| c.world.players[p].morale < 40.0).count(), s.iter().filter(|&&p| c.world.players[p].ps.wunsch).count()) };
    let mut aus = vec![];
    for t in 0..=std::env::var("CALCIOM_TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(74) {
        if [0, 7, 14, 30, 45, 60, 74].contains(&t) { let (m, u, w) = sq(&d); aus.push(format!("d{t}: {m:.1}/{:.1} low{u} wish{w}", d.mensch.teamgeist)); }
        if d.today_match().is_some() { let r = d.prepare_match(None); d.apply_own_match(r); }
        d.end_day().unwrap();
    }
    println!("LADEN {name}: {}", aus.join(" | "));
}

/// Time of every day in a copy of a career (CALCIOM_KARRIEREN, CALCIOM_NAME): from its own day, or from CALCIOM_AB (day of
/// the season, for the summer), CALCIOM_TAGE days. The check value has every squad in it: the same moves, the same value.
#[test]
#[ignore]
fn tage_karriere() {
    use std::hash::{Hash, Hasher};
    let ordner = std::path::PathBuf::from(std::env::var("CALCIOM_KARRIEREN").expect("CALCIOM_KARRIEREN"));
    assert!(ordner.is_absolute() && !ordner.starts_with(std::env::var("HOME").unwrap()), "only a copy");
    let zahl = |k: &str| std::env::var(k).ok().and_then(|x| x.parse::<u32>().ok());
    let mut d = crate::game::load(&ordner.join(format!("{}.json", std::env::var("CALCIOM_NAME").unwrap()))).unwrap();
    if let Some(t) = zahl("CALCIOM_AB") { d.world.day = t; }
    let mut zeiten = vec![];
    for _ in 0..zahl("CALCIOM_TAGE").unwrap_or(28) {
        if d.today_match().is_some() { let r = d.prepare_match(None); d.apply_own_match(r); }
        let (tag, t) = (d.world.day, std::time::Instant::now());
        d.end_day().unwrap();
        zeiten.push((t.elapsed().as_millis(), tag));
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for c in &d.world.clubs { c.squad.hash(&mut h); c.balance.to_bits().hash(&mut h); }
    let summe: u128 = zeiten.iter().map(|z| z.0).sum();
    println!("LADEN days {} ms in all, check value {:x}; day: ms {}", summe, h.finish(), zeiten.iter().map(|z| format!("{}:{}", z.1, z.0)).collect::<Vec<_>>().join(" "));
}

/// Sporting directors and reputation in a copy of a career (CALCIOM_KARRIEREN, CALCIOM_NAME) over CALCIOM_TAGE days; CALCIOM_OHNE
/// and CALCIOM_SAMEN as above. Prints one JSON line per move, day and season (tools/direktoren_auswerten.py reads them).
#[test]
#[ignore]
fn direktoren_messen() {
    let ordner = std::path::PathBuf::from(std::env::var("CALCIOM_KARRIEREN").expect("CALCIOM_KARRIEREN"));
    assert!(ordner.is_absolute() && !ordner.starts_with(std::env::var("HOME").unwrap()), "only a copy");
    let zahl = |k: &str| std::env::var(k).ok().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let mut c = crate::game::load(&ordner.join(format!("{}.json", std::env::var("CALCIOM_NAME").unwrap()))).unwrap();
    for f in std::env::var("CALCIOM_OHNE").unwrap_or_default().split(',').filter(|f| !f.is_empty()) { c.set_feature(f, false); }
    c.world.rng.0 ^= zahl("CALCIOM_SAMEN") << 20;
    let vereine = |c: &Career| println!("MESS {}", serde_json::json!({"season": c.world.season, "day": c.world.day, "own": c.own, "clubs": (0..c.world.clubs.len()).map(|k| { let x = &c.world.clubs[k];
        serde_json::json!({"n": x.name, "rep": x.rep, "level": x.level, "pros": c.world.profis(k), "second": c.world.erste_von(k).is_some(), "country": crate::transferki::land(&c.world, x.league), "tier": c.world.leagues[x.league].stufe,
            "director": serde_json::to_value(x).unwrap()["sportdirektor"]}) }).collect::<Vec<_>>()}));
    vereine(&c);
    for _ in 0..zahl("CALCIOM_TAGE") {
        let vorher: Vec<(i32, f32, bool)> = c.world.players.iter().map(|p| (p.team, p.ovr, p.leihe.is_some())).collect();
        let level: Vec<f32> = c.world.clubs.iter().map(|k| k.level).collect();
        if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
        for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done && matches!(c.inbox[i].action, Action::Wahl { .. }) { c.answer(i, true, 0); } }
        (c.ultimatum, c.fired, c.press) = (None, false, None);
        let (saison, tag, fenster) = (c.world.season, c.world.day, c.in_window().is_some());
        let t = std::time::Instant::now();
        c.end_day().unwrap();
        println!("MESS {}", serde_json::json!({"ms": t.elapsed().as_secs_f64() * 1000.0, "window": fenster, "season": saison, "day": tag}));
        for (p, (von, ovr, leihe)) in vorher.into_iter().enumerate() {
            let pl = &c.world.players[p];
            if von < 0 || pl.team < 0 || pl.team == von || leihe || pl.leihe.is_some() || von == c.own as i32 || pl.team == c.own as i32 { continue; }
            let (v, n) = (von as usize, pl.team as usize);
            if c.world.erste_von(v) == Some(n) || c.world.erste_von(n) == Some(v) { continue; }
            println!("MESS {}", serde_json::json!({"move": pl.name, "age": pl.age, "ovr": ovr, "pot": pl.pot, "nat": pl.nat, "from": v, "to": n, "lf": level[v], "lt": level[n], "land": crate::transferki::land(&c.world, c.world.clubs[v].league), "value": pl.value, "fee": c.world.abloese.get(&p), "season": saison, "day": tag}));
        }
        if c.world.season != saison { vereine(&c); }
    }
    vereine(&c);
}

/// What the person in office changes, without the luck of a season: every first-division club of a copy of a career looks once per
/// position group at the same market, with its own director, without, and with two opposite ones. Prints the five best each.
#[test]
#[ignore]
fn direktoren_urteile() {
    let ordner = std::path::PathBuf::from(std::env::var("CALCIOM_KARRIEREN").expect("CALCIOM_KARRIEREN"));
    assert!(ordner.is_absolute() && !ordner.starts_with(std::env::var("HOME").unwrap()), "only a copy");
    let mut c = crate::game::load(&ordner.join(format!("{}.json", std::env::var("CALCIOM_NAME").unwrap()))).unwrap();
    let klubs: Vec<usize> = (0..c.world.clubs.len()).filter(|&k| k != c.own && c.detailliert(k) && c.world.clubs[k].sportdirektor.as_ref().is_some_and(|d| d.id.is_some())).collect();
    let gegensatz = |maerkte: &[&str], jung: bool| { let mut d = c.world.clubs[klubs[0]].sportdirektor.clone().unwrap();
        d.profil.alter = if jung { [18, 21] } else { [27, 31] };
        (d.profil.werte[2], d.profil.werte[3]) = if jung { (95, 20) } else { (20, 95) };
        d.profil.maerkte = maerkte.iter().map(|x| x.to_string()).collect();
        (d.profil.will, d.profil.will_nicht) = if jung { (vec!["high_potential".into()], vec![crate::id("declining").into()]) } else { (vec![crate::id("proven").into()], vec!["high_potential".into()]) };
        d };
    let (a, b) = (gegensatz(&[crate::id("FRA"), crate::id("BEL")], true), gegensatz(&[crate::id("ENG"), crate::id("ITA")], false));
    let echt = c.world.clubs.iter().map(|k| k.sportdirektor.clone()).collect::<Vec<_>>();
    for wer in [crate::id("on"), crate::id("off"), "young_FRA_BEL", "old_ENG_ITA"] {
        c.set_feature(crate::id("sportdirektoren"), wer != "off");
        for &k in &klubs { c.world.clubs[k].sportdirektor = match wer { "young_FRA_BEL" => Some(a.clone()), "old_ENG_ITA" => Some(b.clone()), _ => echt[k].clone() }; }
        for &k in &klubs { for g in 0..6 {
            let budget = c.ki_budget(k).max(2e7);
            let mut v: Vec<(f32, usize)> = (0..c.world.players.len()).filter(|&p| { let pl = &c.world.players[p]; crate::kimarkt::gruppe(&pl.pos) == g && (pl.ovr - c.world.clubs[k].level).abs() <= 6.0 })
                .filter_map(|p| c.passung(k, g, p, c.world.players[p].value, budget).map(|x| (x, p))).collect();
            v.sort_by(|a, b| b.0.total_cmp(&a.0));
            let best: Vec<_> = v.iter().take(5).map(|&(x, p)| { let pl = &c.world.players[p]; serde_json::json!({"p": p, "x": x, "age": pl.age, "ovr": pl.ovr, "nat": pl.nat, "land": crate::transferki::land(&c.world, c.world.clubs[pl.team as usize].league)}) }).collect();
            println!("MESS {}", serde_json::json!({"who": wer, "club": k, "group": g, "best": best, "alter": echt[k].as_ref().unwrap().profil.alter, "maerkte": echt[k].as_ref().unwrap().profil.maerkte}));
        } }
    }
}

/// Players far too weak that strong clubs (upper half of a first league) take in over a season's change, in a copy of a career
/// (CALCIOM_KARRIEREN, CALCIOM_NAME) or in the test world (CALCIOM_SAMEN): 12 or more under the club and no room to grow into it.
#[test]
#[ignore]
fn zu_schwache_zugaenge() {
    let zahl = |k: &str| std::env::var(k).ok().and_then(|x| x.parse::<u64>().ok());
    let mut c = match std::env::var("CALCIOM_NAME") {
        Ok(n) => crate::game::load(&std::path::PathBuf::from(std::env::var("CALCIOM_KARRIEREN").unwrap()).join(format!("{n}.json"))).unwrap(),
        _ => Career::new(crate::world::testwelt(zahl("CALCIOM_SAMEN").unwrap_or(7)), 3, crate::id("Test")),
    };
    let start = c.abs();
    let ziel = c.world.season + zahl("CALCIOM_SAISONS").unwrap_or(1) as u32;
    c.db_live = false;
    while c.world.season < ziel || c.world.day < 65 {
        if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
        (c.ultimatum, c.hard_streak, c.world.clubs[c.own].pressure, c.world.clubs[c.own].patience) = (None, 0, 0.0, 100.0); c.fired = false; // nobody is dismissed here
        if c.end_day().is_err() { println!("LADEN stopped (dismissed) season {} day {}", c.world.season, c.world.day); break; }
    }
    let mut stark = std::collections::HashSet::new();
    for l in &c.world.leagues { if l.stufe <= 1 && l.level >= 70.0 { let mut t = l.teams.clone(); t.sort_by(|a, b| c.world.clubs[*b].level.total_cmp(&c.world.clubs[*a].level)); stark.extend(t[..t.len() / 2].iter().copied()); } }
    let (mut alle, mut schwach, mut wer) = (0, 0, vec![]);
    for w in &c.world.wechsel {
        if w.abs <= start || w.nach < 0 || w.nach as usize == c.own || w.art == 1 || w.art == 2 || !stark.contains(&(w.nach as usize)) { continue; }
        alle += 1;
        let (pl, k) = (&c.world.players[w.p], &c.world.clubs[w.nach as usize]);
        if pl.ovr < k.level - 12.0 && pl.pot < k.level - 6.0 { schwach += 1; wer.push(format!("{} {} {} {:.0}/{:.0} -> {} {:.0} fee {:.1}", pl.name, pl.pos, pl.age, pl.ovr, pl.pot, k.name, k.level, w.fee / 1e6)); }
    }
    println!("LADEN {} strong clubs, {alle} signings, {schwach} far too weak: {wer:?}", stark.len());
}

/// What the market's own rules say about a purchase of the clubs CALCIOM_VEREINE (indices) on the last day of the summer
/// window: per need the best candidates that pass every check, "s" marks a regular whom only the weekly throw would stop.
#[test]
#[ignore]
fn kandidaten_im_sommer() {
    let v = |k: &str| std::env::var(k).unwrap();
    let mut c = crate::game::load(&std::path::PathBuf::from(v("CALCIOM_KARRIEREN")).join(format!("{}.json", v("CALCIOM_NAME")))).unwrap();
    let neu = c.world.season * crate::date::SEASON_DAYS;
    let moved: std::collections::HashSet<usize> = c.world.wechsel.iter().filter(|w| w.abs >= neu).map(|w| w.p).collect();
    c.world.day = 61;
    c.world.wechsel.retain(|w| w.abs < neu); // the cap of arrivals is left out on purpose: every big club has used it up
    for k in v("CALCIOM_VEREINE").split(',').map(|x| x.parse::<usize>().unwrap()) {
        let budget = c.ki_budget(k);
        println!("LADEN # {} {} level {:.0} budget {:.0} arrivals {:?} cap {:?} needs {:?}", k, c.world.clubs[k].name, c.world.clubs[k].level, budget / 1e6, c.zugaenge_fenster(k), c.fenster_deckel(k), c.bedarf(k));
        for (g, _, _) in c.bedarf(k) {
            let mut l: Vec<(f32, usize, f64, bool)> = (0..c.world.players.len()).filter_map(|p| {
                let pl = &c.world.players[p];
                if pl.team < 0 || pl.team as usize == c.own || crate::kimarkt::gruppe(&pl.pos) != g || moved.contains(&p) || pl.ovr < c.world.clubs[k].level - 4.0 || !c.world.clubs[pl.team as usize].squad.contains(&p) { return None; }
                let fee = (pl.value * 1.2 / 100_000.0).round() * 100_000.0;
                let note = c.passung(k, g, p, fee, budget)?;
                let r = c.ki_kauf_verstoss(p, pl.team as usize, k, fee);
                let stamm = r == Some(crate::id("stamm"));
                if r.is_some() && !(stamm && c.ki_wechsel_verstoss(p, Some(pl.team as usize), k, fee, false).is_none()) { return None; }
                Some((note, p, fee, stamm))
            }).collect();
            l.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (note, p, fee, s) in l.into_iter().take(9) { let pl = &c.world.players[p]; let w = &c.world.clubs[pl.team as usize]; println!("LADEN   g{g} {note:.0}{} {p} {} {} {} {:.0}/{:.0} {} {:.0} fee {:.1} apps {} until {}", if s { "s" } else { "" }, pl.name, pl.pos, pl.age, pl.ovr, pl.pot, w.name, w.level, fee / 1e6, pl.apps, pl.contract_end); }
        }
    }
}
