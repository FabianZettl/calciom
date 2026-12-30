//! Measuring runs for how players behave in the simulated matches (ignored tests, prints numbers only): the same seeds
//! before and after a change. `CALCIOM_WELT=<pesdb folder> CALCIOM_N=<seasons> cargo test --release
//! verhalten_messen -- --ignored --nocapture`; the days of a career: `saisontag_messen` with CALCIOM_SPIELSTAND=<copy of a save>.
use crate::statistik as sx;
use crate::world::{Rng, World};
use std::collections::HashMap;

/// What one league season left: goals, home wins, draws, the points, the scorers, the sums and each player's figures.
struct Saison { liga: usize, spiele: f64, tore: f64, heim: f64, remis: f64, punkte: Vec<f64>, schuetzen: Vec<u32>, vorlagen: Vec<u32>, st: Vec<u64>, spieler: Vec<(usize, sx::Stat)>, ms: f64 }

fn saison(w: &mut World, l: usize, saat: u64) -> Saison {
    w.rng = Rng(saat * 7919 + l as u64 + 1);
    let teams = w.leagues[l].teams.clone();
    for &c in &teams { for p in w.clubs[c].squad.clone() { w.players[p].goals = 0; } }
    let mut z = Saison { liga: l, spiele: 0.0, tore: 0.0, heim: 0.0, remis: 0.0, punkte: vec![], schuetzen: vec![], vorlagen: vec![], st: vec![0; sx::N], spieler: vec![], ms: 0.0 };
    let (mut punkte, mut tore, mut vor, mut st) = (HashMap::<usize, u32>::new(), HashMap::<usize, u32>::new(), HashMap::<usize, u32>::new(), std::collections::BTreeMap::<usize, sx::Stat>::new());
    let t0 = std::time::Instant::now();
    for r in 1..teams.len() { for i in 0..teams.len() {
        let (h, a) = (teams[i], teams[(i + r) % teams.len()]);
        let m = w.play(h, a, 0, None, None);
        z.spiele += 1.0; z.tore += (m.hg + m.ag) as f64; z.heim += (m.hg > m.ag) as u8 as f64; z.remis += (m.hg == m.ag) as u8 as f64;
        *punkte.entry(h).or_default() += if m.hg > m.ag { 3 } else { (m.hg == m.ag) as u32 };
        *punkte.entry(a).or_default() += if m.ag > m.hg { 3 } else { (m.hg == m.ag) as u32 };
        for e in m.events.iter().filter(|e| e.kind == 0) { w.players[e.pid].goals += 1; *tore.entry(e.pid).or_default() += 1; if let Some(q) = e.pid2 { *vor.entry(q).or_default() += 1; } }
        for (p, s) in &m.stat { sx::add(st.entry(*p).or_default(), s); for (x, y) in z.st.iter_mut().zip(s) { *x += *y as u64; } }
    } }
    z.ms = t0.elapsed().as_secs_f64() * 1000.0 / z.spiele;
    let top = |v: HashMap<usize, u32>| { let mut v: Vec<u32> = v.into_values().collect(); v.sort_by_key(|x| std::cmp::Reverse(*x)); v };
    z.punkte = punkte.into_values().map(f64::from).collect();
    z.punkte.sort_by(|a, b| b.total_cmp(a));
    (z.schuetzen, z.vorlagen, z.spieler) = (top(tore), top(vor), st.into_iter().collect());
    z
}
fn mittel(v: impl Iterator<Item = f64>) -> f64 { let (s, n) = v.fold((0.0, 0.0), |x, y| (x.0 + y, x.1 + 1.0)); s / f64::max(n, 1.0) }
fn streuung(v: &[f64]) -> f64 { let m = mittel(v.iter().copied()); mittel(v.iter().map(|x| (x - m).powi(2))).sqrt() }

/// What a type could show in: the volumes per 90 minutes, no success rates.
const ZEICHEN: [usize; 14] = [sx::PAESSE, sx::PROG_PAESSE, sx::PROG_LAEUFE, sx::DRIBB, sx::FLANKEN, sx::SCHUESSE, sx::STRAFRAUM, sx::SCHLUESSEL, sx::TACKL, sx::ABGEF, sx::KOPF, sx::KLAER, sx::FOULS, sx::BALLVERL];
/// How often the type is guessed right from the season's figures alone: per position the nearest mean of a type among the
/// other players (five parts), each figure by its spread. Returns right, the share of always naming the commonest type, players.
fn erraten(w: &World, v: &[(usize, sx::Stat)], typ: &dyn Fn(usize) -> Option<u8>) -> (f64, f64, usize) {
    let (mut richtig, mut haeufig, mut n) = (0.0, 0.0, 0);
    for pos in crate::pesdb::POS {
        let x: Vec<(usize, u8, Vec<f64>)> = v.iter().filter(|x| w.players[x.0].pos == pos && sx::get(&x.1, sx::MIN) >= 900)
            .filter_map(|x| Some((x.0, typ(x.0)?, ZEICHEN.iter().map(|&i| sx::pro90(&x.1, i).unwrap() as f64).collect()))).collect();
        if x.len() < 40 { continue; }
        let sd: Vec<f64> = (0..ZEICHEN.len()).map(|k| streuung(&x.iter().map(|y| y.2[k]).collect::<Vec<_>>()).max(1e-6)).collect();
        for teil in 0..5 {
            let mut m: HashMap<u8, (f64, Vec<f64>)> = HashMap::new();
            for y in x.iter().filter(|y| y.0 % 5 != teil) { let e = m.entry(y.1).or_insert((0.0, vec![0.0; ZEICHEN.len()])); e.0 += 1.0; for (a, b) in e.1.iter_mut().zip(&y.2) { *a += b; } }
            m.retain(|_, e| e.0 >= 8.0);
            let Some(oft) = m.iter().max_by(|a, b| a.1.0.total_cmp(&b.1.0).then(b.0.cmp(a.0))).map(|x| *x.0) else { continue };
            for y in x.iter().filter(|y| y.0 % 5 == teil) {
                let weit = |e: &(f64, Vec<f64>)| (0..sd.len()).map(|k| ((e.1[k] / e.0 - y.2[k]) / sd[k]).powi(2)).sum::<f64>();
                let t = *m.iter().min_by(|a, b| weit(a.1).total_cmp(&weit(b.1))).unwrap().0;
                richtig += (t == y.1) as u8 as f64; haeufig += (oft == y.1) as u8 as f64; n += 1;
            }
        }
    }
    (100.0 * richtig / n.max(1) as f64, 100.0 * haeufig / n.max(1) as f64, n)
}

#[test]
#[ignore]
fn verhalten_messen() {
    let zahl = |k: &str, d: u64| std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d);
    let (n, faeden) = (zahl("CALCIOM_N", 3), zahl("CALCIOM_FADEN", 6));
    let mut basis = World::from_pesdb(std::path::Path::new(&std::env::var("CALCIOM_WELT").expect("CALCIOM_WELT")), 1).unwrap();
    basis.trainer_ausstatten(None);
    let ligen: Vec<usize> = (0..basis.leagues.len()).filter(|&l| basis.leagues[l].detail <= 1 && basis.leagues[l].teams.len() >= 16).collect();
    let arbeit: Vec<(usize, u64)> = (0..n).flat_map(|s| ligen.iter().map(move |&l| (l, s))).collect();
    let naechste = std::sync::atomic::AtomicUsize::new(0);
    let mut alle: Vec<(usize, Saison)> = std::thread::scope(|sc| {
        let f: Vec<_> = (0..faeden).map(|_| sc.spawn(|| { let (mut w, mut v) = (basis.clone(), vec![]); while let Some(&(l, s)) = arbeit.get(naechste.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) { v.push((l * 1000 + s as usize, saison(&mut w, l, s))); } v })).collect();
        f.into_iter().flat_map(|f| f.join().unwrap()).collect()
    });
    alle.sort_by_key(|x| x.0);
    let alle: Vec<Saison> = alle.into_iter().map(|x| x.1).collect();
    println!("{} leagues, {} league seasons", ligen.len(), alle.len());
    let zeile = |name: &str, v: &[&Saison]| {
        let m = |f: &dyn Fn(&Saison) -> f64| mittel(v.iter().map(|s| f(s)));
        println!("{name:<30} goals {:.3}  home {:.1} %  draws {:.1} %  points sd {:.1} first {:.1} last {:.1}  top scorer {:.1} top five {:.1}  best assists {:.1}", m(&|s| s.tore / s.spiele), m(&|s| 100.0 * s.heim / s.spiele), m(&|s| 100.0 * s.remis / s.spiele),
            m(&|s| streuung(&s.punkte)), m(&|s| s.punkte[0]), m(&|s| *s.punkte.last().unwrap()), m(&|s| s.schuetzen[0] as f64), m(&|s| s.schuetzen.iter().take(5).sum::<u32>() as f64 / 5.0), m(&|s| s.vorlagen[0] as f64));
    };
    zeile(crate::id("ALL"), &alle.iter().collect::<Vec<_>>());
    for &l in &ligen { zeile(&basis.leagues[l].name, &alle.iter().filter(|s| s.liga == l).collect::<Vec<_>>()); }
    let sum = |i: usize| alle.iter().map(|s| s.st[i]).sum::<u64>() as f64;
    let (spiele, tore) = (alle.iter().map(|s| s.spiele).sum::<f64>(), alle.iter().map(|s| s.tore).sum::<f64>());
    print!("{}", crate::kalibrieren::ampel(&[("tore_je_spiel", tore / spiele), (crate::id("heimsieg"), alle.iter().map(|s| s.heim).sum::<f64>() / spiele), (crate::id("remis"), alle.iter().map(|s| s.remis).sum::<f64>() / spiele),
        ("xg_je_tor", sum(sx::XG) / 1000.0 / tore), ("schuesse_je_team", sum(sx::SCHUESSE) / spiele / 2.0), ("aufs_tor_quote", sum(sx::AUFS_TOR) / sum(sx::SCHUESSE)), (crate::id("passquote"), sum(sx::PAESSE_OK) / sum(sx::PAESSE)),
        ("paesse_je_team", sum(sx::PAESSE) / spiele / 2.0), ("tacklings_je_team", sum(sx::TACKL) / spiele / 2.0), ("gelb_je_team", sum(sx::GELB) / spiele / 2.0)]));
    println!("per team and match: {}", (sx::VORLAGEN..sx::N).map(|i| format!("{} {:.2}", sx::KEYS[i], sum(i) / spiele / 2.0)).collect::<Vec<_>>().join(", "));
    // one season is what a scout has: every league season on its own, together over the leagues
    let beste = |p: usize| crate::wertung::typen_passung(&basis.players[p], &basis.players[p].pos).first().filter(|_| basis.players[p].attrs.len() == 25).map(|x| x.0);
    let rolle = |p: usize| basis.rolle_im_spiel(p);
    for (was, typ) in [("best type", &beste as &dyn Fn(usize) -> Option<u8>), ("type his coach wants", &rolle)] { // roh
        let e: Vec<(f64, f64, usize)> = (0..n as usize).map(|s| erraten(&basis, &alle.iter().skip(s).step_by(n as usize).flat_map(|x| x.spieler.clone()).collect::<Vec<_>>(), typ)).collect();
        println!("{was} guessed from a season's figures: {:.1} % (always the commonest of the position: {:.1} %), {} players", mittel(e.iter().map(|x| x.0)), mittel(e.iter().map(|x| x.1)), e[0].2);
    }
    // 10/50/90/100 % per 90 minutes by position group: how far players of one position lie apart
    for gr in [crate::id("iv"), crate::id("av"), crate::id("dm"), crate::id("zm"), crate::id("om"), crate::id("fl"), crate::id("hs"), crate::id("st")] {
        let g: Vec<&sx::Stat> = alle.iter().flat_map(|s| &s.spieler).filter(|x| crate::scoutbericht::gruppe(&basis.players[x.0].pos) == gr && sx::get(&x.1, sx::MIN) >= 900).map(|x| &x.1).collect();
        if g.is_empty() { continue; }
        println!("{gr} n={} {}", g.len(), ZEICHEN.iter().chain(&[sx::TORE, sx::VORLAGEN, sx::XG]).map(|&i| { let mut v: Vec<f32> = g.iter().filter_map(|s| sx::pro90(s, i)).collect(); v.sort_by(f32::total_cmp); let q = |x: f32| v[((v.len() - 1) as f32 * x) as usize]; format!("{} {:.2}/{:.2}/{:.2}/{:.2}", sx::KEYS[i], q(0.1), q(0.5), q(0.9), q(1.0)) }).collect::<Vec<_>>().join("  "));
    }
    println!("{:.3} ms a match ({faeden} threads)", mittel(alle.iter().map(|s| s.ms)));
}

/// Milliseconds per day of a career (CALCIOM_SPIELSTAND, only a copy) over CALCIOM_TAGE days, and the size of its save before and after.
#[test]
#[ignore]
fn saisontag_messen() {
    let pfad = std::path::PathBuf::from(std::env::var("CALCIOM_SPIELSTAND").unwrap());
    assert!(!pfad.starts_with(std::env::var("HOME").unwrap()), "only a copy");
    let mut c = crate::game::load(&pfad).unwrap();
    c.world.rng = Rng(4711);
    if std::env::var_os("CALCIOM_NEU").is_some() { c.world.verhalten = 1; } // the new way at once, for the time a day takes
    let mb = |c: &crate::game::Career| serde_json::to_vec(c).unwrap().len() as f64 / 1e6;
    println!("season {} day {}: {} players, save {:.2} MB", c.world.season, c.world.day, c.world.players.len(), mb(&c));
    let (mut ms, mut spiele) = (vec![], 0);
    for _ in 0..std::env::var("CALCIOM_TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(30) {
        if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
        for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done && matches!(c.inbox[i].action, crate::game::Action::Wahl { .. }) { c.answer(i, true, 0); } }
        (c.ultimatum, c.fired, c.press) = (None, false, None);
        let tag = c.world.day;
        let t = std::time::Instant::now();
        c.end_day().unwrap();
        ms.push(t.elapsed().as_secs_f64() * 1000.0);
        spiele += c.world.berichte.iter().filter(|b| b.day == tag && b.season == c.world.season && !b.simuliert && !b.echt).count();
    }
    let summe: f64 = ms.iter().sum();
    ms.sort_by(f64::total_cmp);
    println!("{} days, {spiele} matches with line-ups: median {:.0} ms, mean {:.0} ms, longest {:.0} ms; save {:.2} MB", ms.len(), ms[ms.len() / 2], summe / ms.len() as f64, ms[ms.len() - 1], mb(&c));
    let mut archiv = std::collections::BTreeMap::new();
    for x in c.world.players.iter().flat_map(|p| &p.profil.archiv) { *archiv.entry((x.season, x.quelle)).or_insert(0) += 1; }
    println!("season {} day {}, way to play {}, archive per (season, source): {archiv:?}", c.world.season, c.world.day, c.world.verhalten);
}
