//! The calibration command (Statistik Teil 9, 21): `pesm --kalibrieren <seasons> [<league name>]` plays whole seasons of
//! the built-in world and compares the league's figures with the targets in statistik_ziele.toml, as a traffic light.
use crate::game::*;
use crate::statistik as sx;

pub fn lauf(saisons: usize, liga: Option<&str>) -> String {
    let w = crate::world::World::load(include_str!("../assets/world.json"), 11);
    let l = liga.and_then(|n| w.leagues.iter().position(|x| x.name == n)).unwrap_or(0);
    let own = w.leagues[l].teams.first().copied().unwrap_or(0);
    let mut c = Career::new(w, own, "Kalibrierung"); // roh
    // the figures of the running season, taken each day; when the season starts again they fall, so the last ones count
    let schnitt = |c: &Career| {
        let (mut sp, mut to, mut he, mut re) = (0usize, 0usize, 0usize, 0usize);
        for f in c.world.leagues[l].fixtures.iter().filter(|f| f.hg >= 0) {
            sp += 1; to += (f.hg + f.ag) as usize;
            if f.hg > f.ag { he += 1 } else if f.hg == f.ag { re += 1 }
        }
        let mut st = vec![0u64; sx::N];
        for p in &c.world.players { if let Some(x) = p.profil.ligen.iter().find(|x| x.l as usize == l) { for i in 0..sx::N.min(x.st.len()) { st[i] += x.st[i] as u64; } } }
        (sp, to, he, re, st)
    };
    let (mut spiele, mut tore, mut heim, mut remis) = (0usize, 0usize, 0usize, 0usize);
    let mut st = vec![0u64; sx::N];
    let mut letzt = schnitt(&c);
    let mut fertig = 0;
    while fertig < saisons {
        if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
        c.ultimatum = None;
        c.fired = false;
        if c.end_day().is_err() { break; }
        let jetzt = schnitt(&c);
        if jetzt.0 < letzt.0 {
            spiele += letzt.0; tore += letzt.1; heim += letzt.2; remis += letzt.3;
            for i in 0..sx::N { st[i] += letzt.4[i]; }
            fertig += 1;
        }
        letzt = jetzt;
    }
    let teams = (spiele * 2).max(1) as f64;
    let werte: Vec<(&str, f64)> = vec![
        ("tore_je_spiel", tore as f64 / spiele.max(1) as f64),
        (crate::id("heimsieg"), heim as f64 / spiele.max(1) as f64),
        (crate::id("remis"), remis as f64 / spiele.max(1) as f64),
        ("xg_je_tor", st[sx::XG] as f64 / 1000.0 / tore.max(1) as f64),
        ("schuesse_je_team", st[sx::SCHUESSE] as f64 / teams),
        ("aufs_tor_quote", st[sx::AUFS_TOR] as f64 / st[sx::SCHUESSE].max(1) as f64),
        (crate::id("passquote"), st[sx::PAESSE_OK] as f64 / st[sx::PAESSE].max(1) as f64),
        ("paesse_je_team", st[sx::PAESSE] as f64 / teams),
        ("tacklings_je_team", st[sx::TACKL] as f64 / teams),
        ("gelb_je_team", st[sx::GELB] as f64 / teams),
    ];
    let mut out = format!("Kalibrierung: {} · {saisons} Saison(en) · {spiele} Spiele\n", c.world.leagues[l].name); // roh
    out += &ampel(&werte);
    out
}
/// Each figure against its target in statistik_ziele.toml, a line each.
pub fn ampel(werte: &[(&str, f64)]) -> String {
    let mut out = String::new();
    for &(k, v) in werte {
        let z = crate::regeln::wert("statistik_ziele", k).as_array().cloned().unwrap_or_default();
        let (a, b) = (z.first().and_then(|x| x.as_f64()).unwrap_or(0.0), z.get(1).and_then(|x| x.as_f64()).unwrap_or(0.0));
        let ampel = if v >= a && v <= b { "GRÜN" } else if v >= a * 0.85 && v <= b * 1.15 { "GELB" } else { "ROT " }; // roh
        out += &format!("{ampel}  {k:<20} {v:>9.3}   Ziel {a}–{b}\n"); // roh
    }
    out
}

#[cfg(test)]
mod tests {
    /// Every result of whole seasons as a table for the outlier check (goals per match, 6+ goals, wins by five …), one
    /// line per match: seed, season, kind (liga, euro, pokal, plus -eigen for the own club), country, tier, day, home, away,
    /// score, extra time. `CALCIOM_WELT=<pesdb folder> CALCIOM_SEEDS=1-20 CALCIOM_AUS=<file> cargo test --release
    /// ergebnisse_messen -- --ignored --nocapture`; also CALCIOM_SAISONS, CALCIOM_VEREIN, CALCIOM_FADEN, and
    /// CALCIOM_LIVE=<day>: a live start on that day without a source, so everything before it is caught up.
    #[test]
    #[ignore]
    fn ergebnisse_messen() {
        use std::io::Write;
        let env = |k: &str| std::env::var(k).ok();
        let zahl = |k: &str, d: usize| env(k).and_then(|x| x.parse().ok()).unwrap_or(d);
        let (von, bis) = env("CALCIOM_SEEDS").and_then(|x| { let (a, b) = x.split_once('-')?; Some((a.parse().ok()?, b.parse().ok()?)) }).unwrap_or((1u64, 4u64));
        let (saisons, live) = (zahl("CALCIOM_SAISONS", 1) as u32, zahl("CALCIOM_LIVE", 0) as u32);
        let verein = env("CALCIOM_VEREIN").unwrap_or("Arsenal".into());
        let aus = std::sync::Mutex::new(std::fs::File::create(env("CALCIOM_AUS").expect("CALCIOM_AUS")).unwrap());
        // CALCIOM_LIGEN=<keys, comma>: only these leagues (much faster); CALCIOM_PROBEN=<n>: every own match drawn n more
        // times in each way to play it, with the goal rates (kind eigen-…)
        let ligen: std::collections::HashSet<String> = env("CALCIOM_LIGEN").iter().flat_map(|x| x.split(',')).map(String::from).collect();
        let (proben, gut) = (zahl("CALCIOM_PROBEN", 0), env("CALCIOM_GUT").is_some());
        let naechster = std::sync::atomic::AtomicU64::new(von);
        let lauf = |seed: u64| {
            let w = match env("CALCIOM_WELT") { Some(d) => crate::world::World::from_pesdb_nur(std::path::Path::new(&d), seed, &ligen).unwrap(), None => crate::world::testwelt(seed) };
            let own = w.clubs.iter().position(|c| c.name.contains(&verein)).unwrap();
            let mut c = crate::game::Career::new(w, own, "Test"); // roh
            c.mensch.vertrag_bis = u32::MAX;
            // CALCIOM_OHNE=<features, comma>: switched off, to measure what they change
            for f in env("CALCIOM_OHNE").iter().flat_map(|x| x.split(',')) { c.set_feature(f, false); }
            if live > 0 { crate::livestart::anwenden(&mut c, &crate::livestart::Saisonstand { stand: live - 1, ..Default::default() }, &[], false); }
            let start = c.world.season;
            let mut zeilen = vec![];
            while c.world.season < start + saisons && c.world.day < 361 || c.world.season + 1 < start + saisons {
                // CALCIOM_GUT: a club in good spirits, as a person who looks after it has it (nobody does here)
                if gut { c.mensch.teamgeist = c.mensch.teamgeist.max(85.0); for p in c.squad() { let pl = &mut c.world.players[p]; pl.morale = pl.morale.max(80.0); pl.ps.sv = pl.ps.sv.max(80.0); } }
                if let Some((wo, _)) = c.today_match() {
                    for k in 0..proben * 3 {
                        let mut r = c.prepare_match(None);
                        let art = ["eigen-sofort", "eigen-offen", "eigen-offensiv"][k % 3]; // roh
                        if k % 3 > 0 {
                            let (mut o, mut ment, mut m) = (c.offen_start(&r), (k % 3 == 2) as i8, 0.0f32);
                            while m < 90.0 { if ment == 1 { o.zuruf = Some((0, 99.0)); } c.offen_takt(&mut r, m, &mut o, &mut ment, false); m += 1.0; }
                            c.offen_ende(&o, &mut r);
                        }
                        let liga = matches!(wo, crate::game::Wo::Liga(_));
                        zeilen.push(format!("{seed}\t{}\t{art}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t0\t{:.2}\t{:.2}\t{:.3}\t{:.3}\n", c.world.season, if liga { "liga" } else { "pokal" }, 0, c.world.day, c.world.club(r.h).name, c.world.club(r.a).name, r.hg, r.ag, r.sh, r.sa, r.lh, r.la));
                    }
                    let mut r = c.prepare_match(None);
                    // every other season in the open match, played to the end without touching it
                    if seed % 2 == 0 { let (mut o, mut m) = (c.offen_start(&r), 0); c.offen_zu_ende(&mut r, 0.0, &mut o, &mut m); c.offen_ende(&o, &mut r); }
                    c.apply_own_match(r);
                }
                for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done && matches!(c.inbox[i].action, crate::game::Action::Wahl { .. } | crate::game::Action::TransferOffer { .. }) { c.answer(i, false, 0); } }
                c.ultimatum = None; c.fired = false; c.press = None;
                let (season, day) = (c.world.season, c.world.day);
                if day == 360 { zeilen.extend(ergebnisse(&c, seed)); }
                if c.end_day().is_err() { eprintln!("seed {seed}: stopped {season}/{day}"); break; } // roh
            }
            aus.lock().unwrap().write_all(zeilen.concat().as_bytes()).unwrap();
            eprintln!("seed {seed} done"); // roh
        };
        std::thread::scope(|s| for _ in 0..zahl("CALCIOM_FADEN", 4) { s.spawn(|| loop {
            let n = naechster.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n > bis { break; }
            lauf(n);
        }); });
    }
    fn ergebnisse(c: &crate::game::Career, seed: u64) -> Vec<String> {
        let w = &c.world;
        let zeile = |art: &str, land: &str, stufe: u8, f: &crate::world::Fixture, et: bool| {
            let eigen = if f.h == c.own || f.a == c.own { "-eigen" } else { "" }; // roh
            format!("{seed}\t{}\t{art}{eigen}\t{land}\t{stufe}\t{}\t{}\t{}\t{}\t{}\t{}\n", w.season, f.day, w.club(f.h).name, w.club(f.a).name, f.hg, f.ag, et as u8)
        };
        let ligen = w.leagues.iter().filter(|l| !l.beobachten).flat_map(|l| l.fixtures.iter().filter(|f| f.hg >= 0).map(|f| zeile("liga", &l.land, l.stufe, f, false)));
        let pokale = w.cups.iter().filter(|x| x.kind < 5).flat_map(|x| x.fx.iter().filter(|y| y.f.hg >= 0).map(|y| zeile(if (1..=3).contains(&x.kind) { "euro" } else { "pokal" }, &x.name, x.kind, &y.f, y.et))); // roh
        ligen.chain(pokale).collect()
    }
    #[test]
    #[ignore]
    fn eine_saison_kalibrieren() { eprintln!("{}", super::lauf(1, None)); }
    /// Plays the first league to its last match day and prints per position group the 10/50/90 % per-90 values of the key
    /// numbers (900+ league minutes), to see whether the statistics tab's numbers are plausible.
    #[test]
    #[ignore]
    fn verteilung_je_gruppe() {
        use crate::statistik as sx;
        let w = crate::world::World::load(include_str!("../assets/world.json"), 11);
        let own = w.leagues[0].teams[0];
        let mut c = crate::game::Career::new(w, own, "Kalibrierung"); // roh
        while c.world.leagues[0].fixtures.iter().any(|f| f.hg < 0) {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.ultimatum = None;
            c.fired = false;
            if c.end_day().is_err() { break; }
        }
        let werte = [("tore", sx::TORE), ("xg", sx::XG), ("schuesse", sx::SCHUESSE), ("vorlagen", sx::VORLAGEN), ("xa", sx::XA), ("schluessel", sx::SCHLUESSEL), ("paesse", sx::PAESSE), ("prog_paesse", sx::PROG_PAESSE), ("prog_laeufe", sx::PROG_LAEUFE), ("dribb", sx::DRIBB), ("flanken", sx::FLANKEN), ("ballverl", sx::BALLVERL), ("tackl", sx::TACKL), ("abgef", sx::ABGEF), ("klaer", sx::KLAER), ("kopf", sx::KOPF), ("paraden", sx::PARADEN)];
        for gr in ["tw", "iv", "av", "dm", "zm", "om", "fl", "hs", "st"] {
            let g = sx::liga_vergleich(&c.world, 0, gr);
            let mut zeile = format!("{gr:<3} n={:<3}", g.len()); // roh
            for (k, i) in werte {
                let mut v: Vec<f32> = g.iter().filter_map(|s| sx::pro90(s, i)).collect();
                v.sort_by(|a, b| a.partial_cmp(b).unwrap());
                if v.is_empty() { continue; }
                let q = |x: f32| v[((v.len() - 1) as f32 * x) as usize];
                zeile += &format!(" {k}={:.2}/{:.2}/{:.2}/{:.2}", q(0.1), q(0.5), q(0.9), q(1.0)); // roh
            }
            eprintln!("{zeile}");
        }
    }
}
