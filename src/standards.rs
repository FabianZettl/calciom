//! Set-piece takers in CalcioM's own matches (approved 25.12.2026): penalties, direct free kicks and corners are taken by
//! the men the coach chose (AI clubs and an open choice: the best on the pitch). They score or set up those goals, a good
//! taker brings a few more, a bad one fewer, and the penalty shoot-out goes shot by shot. Numbers: standards.toml.
use crate::mensch::NERVEN;
use crate::statistik::kopf_gewicht;
use crate::world::{scorer_weight, MatchEvent, MatchResult, World, OWN_GOAL};

fn z(k: &str) -> f32 { crate::regeln::f("standards", k) }
/// The kinds of chances a taker decides (ids of statistik.toml `arten`): who takes it (0 penalty, 1 free kick, 2 corner
/// as in Career::schuetze).
const ARTEN: [(&str, u8); 4] = [("elfmeter", 0), ("freistoss", 1), ("ecke", 2), ("fs_flanke", 1)]; // roh

/// Index in `arten` and share of all goals of each of ARTEN.
fn anteile() -> &'static [(usize, f32); 4] {
    static A: std::sync::OnceLock<[(usize, f32); 4]> = std::sync::OnceLock::new();
    A.get_or_init(|| {
        let arten = crate::regeln::wert("statistik", "chancen.arten");
        let a = arten.as_array().unwrap();
        let g = |x: &serde_json::Value| (x["anteil"].as_f64().unwrap() * x["xg"].as_f64().unwrap()) as f32;
        let summe: f32 = a.iter().map(g).sum();
        ARTEN.map(|(id, _)| { let i = a.iter().position(|x| x["id"] == id).unwrap(); (i, g(&a[i]) / summe) })
    })
}
/// Is the kind of chance `i` (index in `arten`) a set piece, and who takes it?
pub fn schuetzen_art(i: usize) -> Option<u8> { anteile().iter().position(|x| x.0 == i).map(|k| ARTEN[k].1) }
pub fn ist_elfmeter(i: usize) -> bool { anteile()[0].0 == i }
/// Penalties, direct free kicks: the taker shoots himself. Else he brings the ball in.
pub fn schiesst_selbst(i: usize) -> bool { anteile()[..2].iter().any(|x| x.0 == i) }

/// Weight of the missed penalties among the shots without a goal.
pub fn vergeben() -> f32 { z("elfmeter.vergeben") }

/// Preview: the first goal as a penalty.
pub fn vorschau(res: &mut MatchResult) {
    let (Some(e), art) = (res.events.iter_mut().find(|e| e.kind == 0), anteile()[0].0 as u8 + 1) else { return };
    e.pid2 = None;
    for s in res.schuesse.iter_mut().filter(|s| (s.min, s.side, s.pid, s.aus) == (e.min, e.side, e.pid, crate::statistik::TOR)) { s.art = art; s.vor = None; }
    res.standard_tore.push((e.min, e.side, e.pid, art));
}

impl World {
    /// How good a player is as a taker (0 penalty, 1 free kick, 2 corner).
    fn schuetzen_wert(&self, p: usize, art: u8) -> f32 { crate::taktik::schuetzen_wert(&self.players[p], art) }
    fn tw_wert(&self, elf: &[usize]) -> f32 {
        let Some(p) = elf.iter().map(|&p| &self.players[p]).find(|p| p.pos == "GK") else { return 50.0 };
        if p.attrs.len() == 25 { p.attrs[20..].iter().sum::<f32>() / 5.0 } else { p.ovr }
    }
    /// The taker of an eleven on the pitch: the coach's choice while he plays, else the best.
    pub fn standard_schuetze(&self, club: usize, elf: &[usize], art: u8) -> Option<usize> {
        let wahl = self.standards_eigen.filter(|x| x.0 == club).and_then(|x| x.1[art as usize]);
        elf.iter().copied().find(|&p| Some(self.players[p].id) == wahl)
            .or_else(|| elf.iter().copied().filter(|&p| self.players[p].pos != "GK").max_by(|&a, &b| self.schuetzen_wert(a, art).total_cmp(&self.schuetzen_wert(b, art))))
    }
    /// How likely `p` scores a penalty against this eleven's keeper.
    pub fn elfmeter_quote(&self, p: usize, gegner: &[usize]) -> f32 { self.quote(p, gegner, z("elfmeter.versatz")) }
    fn quote(&self, p: usize, gegner: &[usize], versatz: f32) -> f32 {
        if self.players[p].attrs.len() != 25 { return z("elfmeter.quote"); }
        (z("elfmeter.quote") + z("elfmeter.je_10") * (self.schuetzen_wert(p, 0) - self.tw_wert(gegner) - versatz) / 10.0).clamp(z("elfmeter.von"), z("elfmeter.bis"))
    }
    /// How much more or less often each of ARTEN brings a goal with these takers (1 average).
    fn standard_guete(&self, club: usize, elf: &[usize], gegner: &[usize]) -> [f32; 4] {
        let staerke = gegner.iter().map(|&p| self.players[p].ovr).sum::<f32>() / gegner.len().max(1) as f32;
        ARTEN.map(|(id, art)| {
            // without abilities (the built-in world) every taker is an average one
            let Some(p) = self.standard_schuetze(club, elf, art).filter(|&p| self.players[p].attrs.len() == 25) else { return 1.0 };
            if art == 0 { return self.elfmeter_quote(p, gegner) / z("elfmeter.quote"); }
            let (k, gegen) = if id == ARTEN[1].0 { (id, self.tw_wert(gegner)) } else { (ARTEN[2].0, staerke) };
            (1.0 + z(&format!("{k}.je_10")) * (self.schuetzen_wert(p, art) - gegen - z(&format!("{k}.versatz"))) / 10.0).clamp(z("grenzen.von"), z("grenzen.bis"))
        })
    }
    /// The takers' factor on a side's expected goals.
    pub fn standard_faktor(&self, club: usize, elf: &[usize], gegner: &[usize]) -> f32 {
        1.0 + self.standard_guete(club, elf, gegner).iter().zip(anteile()).map(|(f, a)| (f - 1.0) * a.1).sum::<f32>()
    }
    /// One goal of the side `side` in minute `min`: own goal, set piece or open play, who scored and who set it up.
    pub fn tor_ziehen(&mut self, res: &mut MatchResult, min: u8, side: u8, elf: &[usize], gegner: &[usize]) {
        if self.rng.chance(OWN_GOAL) && !gegner.is_empty() {
            let i = self.rng.int(0, gegner.len() as i32 - 1) as usize;
            res.events.push(MatchEvent { min, side, kind: 1, pid: gegner[i], pid2: None });
            return;
        }
        if elf.is_empty() { return; }
        let club = if side == 0 { res.h } else { res.a };
        let guete = self.standard_guete(club, elf, gegner);
        // what each looks for on his place under this plan counts beside how good he is at it (verhalten.rs)
        let plan = crate::verhalten::tafel(self, club, if side == 0 { res.a } else { res.h }).into_owned();
        let mut w: Vec<f32> = guete.iter().zip(anteile()).map(|(f, a)| f * a.1).collect();
        w.push(1.0 - anteile().iter().map(|a| a.1).sum::<f32>());
        let k = self.rng.weighted(&w);
        if let Some(p) = ARTEN.get(k).and_then(|x| self.standard_schuetze(club, elf, x.1)) {
            let i = anteile()[k].0;
            let (sc, vor) = if schiesst_selbst(i) { (p, None) } else {
                let w: Vec<f32> = elf.iter().map(|&q| if q == p { 0.0 } else { kopf_gewicht(self, q, crate::verhalten::platz(self, res, q), &plan) }).collect();
                if w.iter().sum::<f32>() <= 0.0 { (p, None) } else { (elf[self.rng.weighted(&w)], Some(p)) }
            };
            res.events.push(MatchEvent { min, side, kind: 0, pid: sc, pid2: vor });
            res.standard_tore.push((min, side, sc, i as u8 + 1));
            return;
        }
        // nobody takes the lion's share of his team's goals: above 35 % of them his weight falls off steeply
        let team_tore: f32 = self.clubs[club].squad.iter().map(|&q| self.players[q].goals as f32).sum::<f32>().max(8.0);
        let neigung: Vec<(f32, f32)> = elf.iter().map(|&p| crate::verhalten::torneigung(self, p, crate::verhalten::platz(self, res, p), &plan)).collect();
        let w: Vec<f32> = elf.iter().zip(&neigung).map(|(&p, n)| { let pl = &self.players[p]; let q = pl.goals as f32 / team_tore; n.0 * scorer_weight(&pl.pos) * (self.torwert(p) / 75.0).powi(3) * if q > 0.35 { (0.35 / q).powi(4) } else { 1.0 } }).collect();
        let sc = elf[self.rng.weighted(&w)];
        // assist: weighted towards creative positions
        let vor = (self.rng.chance(z("vorlage.offen")) && elf.len() > 1).then(|| {
            let w: Vec<f32> = elf.iter().zip(&neigung).map(|(&p, n)| if p == sc { 0.0 } else { n.1 * (match self.players[p].pos.as_str() { "AMF" | "LWF" | "RWF" => 3.0, "CMF" | "LMF" | "RMF" | "SS" => 2.2, "CF" => 1.6, "LB" | "RB" => 1.2, "GK" => 0.05, _ => 0.6 }) * self.vorlagenwert(p) }).collect(); // roh
            elf[self.rng.weighted(&w)]
        });
        res.events.push(MatchEvent { min, side, kind: 0, pid: sc, pid2: vor });
    }
    /// The penalty shoot-out, shot by shot: the coach's penalty taker first, then the best of those still on the pitch, the
    /// keeper last; five each, over as soon as it is decided, then sudden death. None without elevens (summary level).
    pub fn elfmeterschiessen(&mut self, res: &mut MatchResult) -> Option<(u8, u8)> {
        let elf = [0u8, 1].map(|s| crate::szene::elf_um(res, s, 90.0).into_iter().flatten().collect::<Vec<usize>>());
        if elf.iter().any(|e| e.is_empty()) { return None; }
        let reihe = [0usize, 1].map(|s| {
            let club = if s == 0 { res.h } else { res.a };
            let erster = self.standard_schuetze(club, &elf[s], 0);
            let mut v: Vec<(usize, f32)> = elf[s].iter().map(|&p| {
                let ch = &self.players[p].ps.ch;
                (p, (self.quote(p, &elf[1 - s], z("schiessen.versatz")) + z("schiessen.nerven_je_10") * (ch.get(NERVEN).copied().unwrap_or(50.0) - 50.0) / 10.0).clamp(z("elfmeter.von"), z("elfmeter.bis")))
            }).collect();
            v.sort_by(|a, b| (Some(b.0) == erster).cmp(&(Some(a.0) == erster)).then((self.players[a.0].pos == "GK").cmp(&(self.players[b.0].pos == "GK"))).then(b.1.total_cmp(&a.1)));
            v
        });
        let zuerst = self.rng.chance(0.5) as usize;
        let (mut tore, mut n) = ([0u8; 2], [0u8; 2]);
        res.elfer.clear();
        loop {
            for s in [zuerst, 1 - zuerst] {
                let (p, q) = reihe[s][n[s] as usize % reihe[s].len()];
                let drin = self.rng.chance(q);
                n[s] += 1;
                tore[s] += drin as u8;
                res.elfer.push((s as u8, p, drin));
                let rest = |x: usize| 5u8.saturating_sub(n[x]);
                if n[0].max(n[1]) <= 5 && (tore[0] > tore[1] + rest(1) || tore[1] > tore[0] + rest(0)) { return Some((tore[0], tore[1])); }
            }
            if n[0] >= 5 && tore[0] != tore[1] { return Some((tore[0], tore[1])); }
        }
    }
}
impl crate::game::Career {
    /// The coach's takers for the match simulation, and what both plans ask of the players of our match.
    pub fn standards_setzen(&mut self) {
        self.world.standards_eigen = Some((self.own, [self.std.elfer, self.std.freistoss, self.std.ecken]));
        use crate::verhalten::Tafel;
        self.world.spielplan = self.today_match().map(|t| self.fixture(t)).map(|f| if f.h == self.own { f.a } else { f.h }).filter(|&g| g < self.world.clubs.len())
            .map(|g| [(self.own, Tafel::aus(&self.plan_jetzt())), (g, Tafel::aus(&self.trainer_plan(g)))]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Career;
    /// Our club against another, everybody with average abilities; the best taker of us has `wert` for every set piece.
    fn karriere(wert: f32) -> (Career, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test"); // roh
        for p in &mut c.world.players { p.attrs = vec![70.0; 25]; }
        let feld: Vec<usize> = c.current_xi().iter().map(|x| x.1).filter(|&p| c.world.players[p].pos != "GK").collect();
        let (gut, wahl) = (feld[3], feld[7]);
        for i in [6, 8, 9, 12] { c.world.players[gut].attrs[i] = wert; }
        (c, gut, wahl)
    }
    #[test]
    fn gewaehlte_schuetzen_treffen_und_bereiten_vor() {
        let (mut c, gut, wahl) = karriere(90.0);
        for gewaehlt in [None, Some(wahl)] {
            let id = gewaehlt.map(|p| c.world.players[p].id);
            (c.std.elfer, c.std.freistoss, c.std.ecken) = (id, id, id);
            c.standards_setzen();
            let soll = gewaehlt.unwrap_or(gut);
            let mut n = [0; 4];
            for k in 0..900 {
                let own = Some((0, c.formation, c.xi.clone(), 0));
                let r = c.world.play(0, 1 + k % 17, 1, own, None);
                for &(min, side, p, art) in r.standard_tore.iter().filter(|x| x.1 == 0) {
                    // he may score twice in one minute: one of his goals then has the set piece's man
                    let vor = |q: Option<usize>| r.events.iter().any(|e| (e.min, e.side, e.pid, e.kind, e.pid2) == (min, side, p, 0, q));
                    let k = anteile().iter().position(|a| a.0 == art as usize - 1).unwrap();
                    n[k] += 1;
                    if k < 2 { assert_eq!(p, soll); assert!(vor(None)); } else { assert!(p != soll && vor(Some(soll))); }
                }
                for s in r.schuesse.iter().filter(|s| s.side == 0 && s.art > 0 && schiesst_selbst(s.art as usize - 1)) {
                    // sent off: somebody else takes it
                    if !r.events.iter().any(|e| e.kind == 3 && e.pid == soll && e.min <= s.min) { assert_eq!(s.pid, soll, "missed ones too"); }
                }
            }
            assert!(n.iter().all(|&x| x > 5), "every kind happens: {n:?}");
        }
        // the coach's man is off: the best on the pitch takes over
        let elf: Vec<usize> = c.current_xi().iter().map(|x| x.1).filter(|&p| p != wahl).collect();
        assert_eq!(c.world.standard_schuetze(0, &elf, 0), Some(gut));
    }
    #[test]
    fn guter_schuetze_bringt_etwas_mehr() {
        let faktor = |wert: f32| { let (c, gut, _) = karriere(wert); let elf: Vec<usize> = c.current_xi().iter().map(|x| x.1).collect(); let g: Vec<usize> = c.world.lineup(1, 0, &[]).0.iter().map(|x| x.1).collect(); (c.world.standard_faktor(0, &elf, &g), c.world.elfmeter_quote(gut, &g)) };
        let (gut, normal) = (faktor(95.0), faktor(70.0));
        assert!(gut.0 > normal.0 && gut.1 > normal.1 + 0.08 && gut.1 <= 0.92, "{gut:?} {normal:?}");
        assert!((0.97..1.06).contains(&gut.0) && (0.97..1.03).contains(&normal.0), "a nuance, no new match: {gut:?} {normal:?}");
        // the built-in world has no abilities: nobody is better than the average
        let w = crate::world::testwelt(5);
        let xi = |k| w.lineup(k, 0, &[]).0.iter().map(|x| x.1).collect::<Vec<usize>>();
        assert!((w.standard_faktor(0, &xi(0), &xi(1)) - 1.0).abs() < 1e-6);
    }
    #[test]
    fn elfmeterschiessen_der_reihe_nach() {
        let (mut c, gut, wahl) = karriere(90.0);
        c.std.elfer = Some(c.world.players[wahl].id);
        c.standards_setzen();
        let own = Some((0, c.formation, c.xi.clone(), 0));
        let mut r = c.world.play(0, 1, 0, own, Some((1, 1)));
        let elf: Vec<usize> = crate::szene::elf_um(&r, 0, 90.0).into_iter().flatten().collect();
        let (mut drin, mut n) = (0, 0);
        for _ in 0..500 {
            let (h, a) = c.world.elfmeterschiessen(&mut r).unwrap();
            let von = |s: u8| r.elfer.iter().filter(|x| x.0 == s).map(|x| x.1).collect::<Vec<_>>();
            let tore = |s: u8| r.elfer.iter().filter(|x| x.0 == s && x.2).count() as u8;
            assert!(h != a && (tore(0), tore(1)) == (h, a));
            assert!(von(0).len().abs_diff(von(1).len()) <= 1);
            for w in r.elfer.windows(2) { assert_ne!(w[0].0, w[1].0, "in turns"); }
            let v = von(0);
            if elf.contains(&wahl) { assert_eq!(v[0], wahl, "the coach's man first"); }
            if elf.contains(&wahl) && elf.contains(&gut) { assert_eq!(v[1], gut, "then the best"); }
            let mut e = v.clone(); e.truncate(elf.len()); let l = e.len(); e.sort(); e.dedup();
            assert_eq!(e.len(), l, "nobody twice before everybody had his turn");
            if v.len() < elf.len() { assert!(v.iter().all(|&p| c.world.players[p].pos != "GK")); }
            n += r.elfer.len(); drin += (h + a) as usize;
        }
        assert!((0.66..0.86).contains(&(drin as f32 / n as f32)));
        // without elevens there is only a score; old matches load without the lists
        assert!(c.world.elfmeterschiessen(&mut MatchResult::default()).is_none());
        let mut j = serde_json::to_value(&r).unwrap();
        for k in ["elfer", "standard_tore"] { j.as_object_mut().unwrap().remove(k); } // roh
        assert!(serde_json::from_value::<MatchResult>(j).unwrap().elfer.is_empty());
    }
    /// By hand, before and after a change: cargo test standards_messen -- --ignored --nocapture
    #[test]
    #[ignore]
    fn standards_messen() {
        let n = std::env::var("CALCIOM_N").ok().and_then(|x| x.parse().ok()).unwrap_or(10000usize);
        let (mut z, mut torj, mut laeufe) = ([0f64; 9], 0f64, 0f64);
        let mut arten = std::collections::BTreeMap::<&str, (u32, u32)>::new();
        let (mut elfer, mut schuss, mut guete) = ([0u32; 4], [0u32; 2], [0f64; 4]);
        let mut start = 1;
        while start * 380 <= n + 380 {
            // CALCIOM_WELT: a real database (only read); the built-in world has no abilities
            let mut w = match std::env::var("CALCIOM_WELT") { Ok(d) => crate::world::World::from_pesdb(std::path::Path::new(&d), start as u64).unwrap(), Err(_) => crate::world::testwelt(start as u64) };
            let gross: Vec<usize> = (0..w.leagues.len()).filter(|&l| w.leagues[l].teams.len() >= 16).collect();
            let teams = w.leagues[gross[start % gross.len()]].teams.clone();
            start += 1;
            let mut tore = std::collections::HashMap::<usize, u32>::new();
            for &h in &teams { for &a in &teams {
                if h == a { continue; }
                let mut r = w.play(h, a, 0, None, None);
                let e = |k: u8| r.events.iter().filter(|e| e.kind == k).count() as f64;
                let v = r.events.iter().filter(|e| e.kind == 0 && e.pid2.is_some()).count() as f64;
                let xg = (r.summe(0, crate::statistik::XG) + r.summe(1, crate::statistik::XG)) as f64 / 1000.0;
                for (i, x) in [1.0, (r.hg + r.ag) as f64, (r.hg > r.ag) as u8 as f64, (r.hg == r.ag) as u8 as f64, v / e(0).max(1.0) * (e(0) > 0.0) as u8 as f64, (r.shots.0 + r.shots.1) as f64, xg, (e(0) > 0.0) as u8 as f64, v].into_iter().enumerate() { z[i] += x; }
                for s in &r.schuesse { let x = arten.entry(s.art_id()).or_default(); x.0 += 1; x.1 += (s.aus == crate::statistik::TOR) as u32; }
                for e in r.events.iter().filter(|e| e.kind == 0) { *tore.entry(e.pid).or_default() += 1; }
                // the same match level in a knock-out
                let [eh, ea] = [&r.xi_h, &r.xi_a].map(|x| x.iter().map(|x| x.1).collect::<Vec<usize>>());
                for (g, x) in guete.iter_mut().zip(w.standard_guete(h, &eh, &ea)) { *g += x as f64; }
                (r.hg, r.ag) = (1, 1);
                if let Some(ci) = w.cups.iter().position(|c| c.kind == 0 && !c.fx.is_empty()) {
                    let x = w.cups[ci].fx[0].clone();
                    w.cups[ci].fx[0] = crate::cups::CupFx { stage: 20, leg: 0, remis: 3, f: crate::world::Fixture { h, a, hg: -1, ag: -1, ..x.f }, ..x.clone() };
                    w.finish_cup_match(ci, 0, &mut r);
                    if let Some((p, q)) = r.pens { elfer[0] += 1; elfer[1] += (p > q) as u32; elfer[2] += (p + q) as u32; elfer[3] += (r.elfer.len() > 10) as u32; for x in &r.elfer { schuss[0] += 1; schuss[1] += x.2 as u32; } }
                    w.cups[ci].fx[0] = x;
                }
            } }
            let mut t: Vec<u32> = tore.into_values().collect();
            t.sort_by_key(|x| std::cmp::Reverse(*x));
            torj += t.iter().take(5).sum::<u32>() as f64 / 5.0; laeufe += 1.0;
        }
        let m = z[0];
        eprintln!("{m} matches: {:.3} goals, home {:.1} %, draws {:.1} %, assisted {:.1} %, shots {:.2}, xG {:.3}, top five scorers {:.1} goals", z[1] / m, z[2] / m * 100.0, z[3] / m * 100.0, z[8] / z[1] * 100.0, z[5] / m, z[6] / m, torj / laeufe); // roh
        for (k, (a, t)) in &arten { eprintln!("  {k:10} {:.3} shots, {:.3} goals a match, {:.1} % in", *a as f64 / m, *t as f64 / m, *t as f64 / *a as f64 * 100.0); } // roh
        eprintln!("shoot-outs {}: home wins {:.1} %, goals {:.2} each, sudden death {:.1} %", elfer[0], elfer[1] as f64 / elfer[0].max(1) as f64 * 100.0, elfer[2] as f64 / elfer[0].max(1) as f64, elfer[3] as f64 / elfer[0].max(1) as f64 * 100.0); // roh
        eprintln!("shoot-out rate {:.4}, takers' factor (penalty, free kick, corner, free kick into the box) {:.4?}", schuss[1] as f64 / schuss[0].max(1) as f64, guete.map(|x| x / m)); // roh
    }
}
