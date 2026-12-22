//! Timing of a career: CALCIOM_TEMPO_STAND=<save> [CALCIOM_TEMPO_TAGE=n] [CALCIOM_TEMPO_WELT=<pesdb>] (ignored test, prints only).
//! With a world: CALCIOM_TEMPO_LAENDER=<n> keeps the n strongest countries (and the own) active and the rest watched
//! (beobachten.rs), or off with CALCIOM_TEMPO_REST=aus.
use crate::game::*;
fn ms(t: std::time::Instant) -> f64 { t.elapsed().as_secs_f64() * 1000.0 }
fn zeit<T>(n: &str, f: impl FnOnce() -> T) -> T { let t = std::time::Instant::now(); let r = f(); eprintln!("{n}: {:.0} ms", ms(t)); r }
fn groesse(c: &Career) {
    let v: serde_json::Value = serde_json::to_value(c).unwrap();
    let mut z: Vec<(usize, String)> = v.as_object().unwrap().iter().flat_map(|(k, x)| if k == "world" { x.as_object().unwrap().iter().map(|(k, x)| (x.to_string().len(), format!("world.{k}"))).collect::<Vec<_>>() } else { vec![(x.to_string().len(), k.clone())] }).collect();
    z.sort_by(|a, b| b.0.cmp(&a.0));
    eprintln!("{} MB, biggest: {:?}", z.iter().map(|x| x.0).sum::<usize>() / 1_000_000, &z[..8]);
    if let Some(p) = v["world"]["players"].as_array() {
        let mut m: std::collections::HashMap<String, usize> = Default::default();
        for x in p { for (k, y) in x.as_object().unwrap() { *m.entry(k.clone()).or_default() += y.to_string().len() + k.len() + 4; if k == "profil" { for (k, y) in y.as_object().unwrap() { *m.entry(format!("profil.{k}")).or_default() += y.to_string().len() + k.len() + 4; } } } }
        let mut m: Vec<_> = m.into_iter().collect(); m.sort_by(|a, b| b.1.cmp(&a.1));
        eprintln!("player fields: {:?}", &m[..14.min(m.len())]);
    }
}
#[test]
#[ignore]
fn messen() {
    zeit(crate::id("regeln"), || crate::regeln::f("medien", "relevanz.grosser_verein_ab"));
    zeit(crate::id("texte"), || crate::inhalt::t("zentrale.k.kader"));
    zeit(crate::id("mensch"), || crate::inhalt::eigen("mensch"));
    let mut c = match std::env::var("CALCIOM_TEMPO_STAND") {
        Ok(p) => { let p = std::path::PathBuf::from(p); let b = zeit(crate::id("lesen"), || std::fs::read(&p).unwrap()); zeit(crate::id("json"), || serde_json::from_slice::<Career>(&b).unwrap()); drop(b); zeit("load ganz", || load(&p).unwrap()) } // roh
        _ => {
            let p = std::env::var("CALCIOM_TEMPO_WELT").unwrap();
            let mut w = zeit("from_pesdb", || crate::world::World::from_pesdb(std::path::Path::new(&p), 7).unwrap());
            if let Some(n) = std::env::var("CALCIOM_TEMPO_LAENDER").ok().and_then(|x| x.parse::<usize>().ok()) {
                let mut laender: Vec<(String, f32)> = vec![];
                for l in w.leagues.iter().filter(|l| l.stufe <= 1) { match laender.iter_mut().find(|x| x.0 == l.land) { Some(x) => x.1 = x.1.max(l.level), None => laender.push((l.land.clone(), l.level)) } }
                laender.sort_by(|a, b| b.1.total_cmp(&a.1));
                let own = w.clubs.iter().position(|c| c.name.contains(crate::id("Chelsea"))).unwrap();
                let mut aktiv: Vec<String> = laender.iter().take(n).map(|x| x.0.clone()).collect();
                aktiv.push(w.leagues[w.clubs[own].league].land.clone());
                if std::env::var("CALCIOM_TEMPO_REST").as_deref() == Ok("aus") { // roh
                    let keys = w.leagues.iter().filter(|l| aktiv.contains(&l.land)).map(|l| l.key.clone()).collect();
                    w = zeit("from_pesdb_nur", || crate::world::World::from_pesdb_nur(std::path::Path::new(&p), 7, &keys).unwrap()); // roh
                } else {
                    let b: Vec<usize> = (0..w.leagues.len()).filter(|&l| !aktiv.contains(&w.leagues[l].land)).collect();
                    zeit("beobachten_setzen", || w.beobachten_setzen(&b)); // roh
                }
            }
            let own = w.clubs.iter().position(|c| c.name.contains(crate::id("Chelsea"))).unwrap();
            zeit(crate::id("Career::new"), || Career::new(w, own, crate::id("T")))
        }
    };
    c.save_name = crate::id("tempo").into();
    eprintln!("{} players, {} clubs, {} leagues, day {}, own {}", c.world.players.len(), c.world.clubs.len(), c.world.leagues.len(), c.world.day, c.club().name);
    let b = zeit("to_vec", || serde_json::to_vec(&c).unwrap());
    eprintln!("{} MB", b.len() / 1_000_000);
    zeit(crate::id("save"), || c.save().unwrap());
    zeit("clone (undo)", || c.undo_merken()); // roh
    groesse(&c);
    drop(b);
    c.undo = None;
    let n: u32 = std::env::var("CALCIOM_TEMPO_TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(30);
    let mut tage: Vec<(f64, f64, f64, u32, u32, bool, usize)> = vec![];
    for _ in 0..n {
        let spiel = c.today_match().is_some();
        let t = std::time::Instant::now();
        if spiel { let r = c.prepare_match(None); c.apply_own_match(r); }
        let s = ms(t);
        c.ultimatum = None; c.press = None; c.fired = false;
        let (d, sn) = (c.world.day, c.world.season);
        let nl = c.world.leagues.iter().flat_map(|l| l.fixtures.iter()).filter(|f| f.day == d && f.hg < 0).count();
        let fenster = c.in_window().is_some();
        let t = std::time::Instant::now(); let k = c.clone(); let kl = ms(t); drop(k);
        let t = std::time::Instant::now();
        c.end_day().unwrap();
        tage.push((ms(t), s, kl, sn, d, fenster, nl));
    }
    let m = |n: &str, v: Vec<f64>| if !v.is_empty() { eprintln!("{n}: n={} mean {:.1} max {:.0} ms", v.len(), v.iter().sum::<f64>() / v.len() as f64, v.iter().cloned().fold(0.0, f64::max)) };
    m(crate::id("all"), tage.iter().map(|x| x.0).collect());
    m("no match, no window", tage.iter().filter(|x| x.6 == 0 && !x.5).map(|x| x.0).collect()); // roh
    m("window, no match", tage.iter().filter(|x| x.6 == 0 && x.5).map(|x| x.0).collect()); // roh
    m("match days (>200)", tage.iter().filter(|x| x.6 > 200).map(|x| x.0).collect()); // roh
    m("own match", tage.iter().filter(|x| x.1 > 0.5).map(|x| x.1).collect()); // roh
    m("undo clone", tage.iter().map(|x| x.2).collect()); // roh
    m("season change", tage.iter().filter(|x| x.4 + 1 >= crate::date::SEASON_DAYS).map(|x| x.0).collect()); // roh
    let mut t2 = tage.clone(); t2.sort_by(|a, b| b.0.total_cmp(&a.0));
    for x in t2.iter().take(12) { eprintln!("  season {} day {} {:.0} ms, weekday {}, fixtures {}, window {}", x.3, x.4, x.0, crate::date::weekday(x.4), x.6, x.5); }
    groesse(&c);
    zeit("to_vec end", || serde_json::to_vec(&c).unwrap()); // roh
    zeit("save end", || c.save().unwrap()); // roh
    eprintln!("save file {} MB", std::fs::metadata(c.save_path()).map(|m| m.len() / 1_000_000).unwrap_or(0)); // roh
    zeit("load end", || load(&c.save_path()).unwrap()); // roh
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    if let serde_json::Value::Object(o) = serde_json::to_value(&c).unwrap() { for (k, x) in o { k.hash(&mut h); x.to_string().hash(&mut h); } }
    eprintln!("state {:016x}", h.finish());
}
