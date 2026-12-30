//! Against the old club (Fabian 29.12.): who was long at the opponent's club is a little better or a little worse in this
//! match. How much it means to him comes from his seasons and matches there and fades with the years; whether it drives him
//! or makes him nervous comes from his character and from how he left, and many stay neutral. The same formula for both
//! teams. It counts in CalcioM's own simulation of our match and in the abilities written for today's match in FL27
//! (`Career::fl27_abzuege`), never in Player.ovr or Player.attrs. The opponent report says it the day before.
//! A former player of ours gets a line of his own there, however short his time was, and one in the match report when he
//! scores against us. These lines are text only and change no number.
//! Switch "exverein"; numbers in exverein.toml.
use crate::game::Career;
use crate::mensch::{EHRGEIZ, LOYAL, NERVEN, TEMPERAMENT};

fn r(k: &str) -> f32 { crate::regeln::f("exverein", k) }

/// How much the old club means to him (0..1): seasons there, matches there, seasons since.
fn bindung(jahre: f32, spiele: f32, her: f32) -> f32 {
    let b = 0.5 * (jahre / r("bindung.jahre")).min(1.0) + 0.5 * (spiele / r("bindung.spiele")).min(1.0);
    b * (1.0 - r("bindung.verblasst") * her).max(r("bindung.rest"))
}
/// The points on his overall, > 0 motivated, < 0 nervous. `ch`: ambition, temper, nerves, loyalty (0..100).
fn punkte(bindung: f32, ch: [f32; 4], abgegeben: bool, auswaerts: bool) -> f32 {
    if bindung < r("bindung.ab") { return 0.0; }
    let [e, t, n, l] = ch.map(|x| (x - 50.0) / 50.0);
    let s = r("gemuet.ehrgeiz") * e + r("gemuet.nerven") * n + r("gemuet.loyal") * l
        + if abgegeben { r("gemuet.abgegeben") } else { 0.0 } + if auswaerts { r("gemuet.auswaerts") } else { 0.0 };
    let s = s * (1.0 + r("gemuet.temperament") * t.max(0.0));
    if s.abs() < r("gemuet.neutral") { return 0.0; }
    let x = s.clamp(-1.0, 1.0) * bindung * r("wirkung.hoechstens");
    if x.abs() < r("wirkung.mindestens") { 0.0 } else { x }
}

impl crate::world::World {
    /// The mean of those points over an eleven.
    pub fn exverein_schnitt(&self, xi: &[(String, usize, f32)]) -> f32 { self.exverein.iter().filter(|e| xi.iter().any(|x| x.1 == e.0)).map(|e| e.1).sum::<f32>() / 11.0 }
}

impl Career {
    /// The points player `p` gains or loses against club `gegen`, 0 for most.
    pub fn exverein(&self, p: usize, gegen: usize, auswaerts: bool) -> f32 {
        let pl = &self.world.players[p];
        if !self.feature("exverein") || pl.team == gegen as i32 { return 0.0; } // roh
        let heute = crate::date::START_YEAR as u32 + self.world.season;
        let (mut jahre, mut spiele, mut her) = (0.0, 0.0, None::<u32>);
        for a in self.laufbahn(p).iter().filter(|a| a.club == Some(gegen)) {
            let (bis, g) = (a.bis.unwrap_or(heute), if a.leihe { r("bindung.leihe") } else { 1.0 });
            jahre += g * bis.saturating_sub(a.von) as f32;
            spiele += g * a.summe().0.map_or(0, |s| s.0) as f32;
            her = Some(her.unwrap_or(99).min(heute.saturating_sub(bis)));
        }
        let Some(her) = her else { return 0.0 };
        let abgegeben = self.world.wechsel.iter().rev().find(|w| w.p == p && w.von == gegen as i32 && w.art != 2).is_some_and(|w| w.art == 3);
        let ch = crate::mensch::wesen(pl, r("gemuet.spanne"), self.mensch.charakter_modell == 1);
        punkte(bindung(jahre, spiele, her as f32), [EHRGEIZ, TEMPERAMENT, NERVEN, LOYAL].map(|i| ch[i]), abgegeben, auswaerts)
    }
    /// Who of the two elevens of our match h–a plays against his old club, the strongest feeling first.
    pub fn exverein_elf(&self, h: usize, a: usize) -> Vec<(usize, f32)> {
        if !self.feature("exverein") { return vec![]; } // roh
        let mut v: Vec<(usize, f32)> = [(h, a, false), (a, h, true)].into_iter().flat_map(|(club, gegen, aus)| {
            let xi = if club == self.own { self.current_xi() } else { self.gegner_elf(club) };
            xi.into_iter().map(move |x| (x.1, gegen, aus))
        }).map(|(p, gegen, aus)| (p, self.exverein(p, gegen, aus))).filter(|x| x.1 != 0.0).collect();
        v.sort_by(|x, y| y.1.abs().total_cmp(&x.1.abs()));
        v
    }
    /// Of these players the one who once played for us with the most matches for us, and those matches (0: none known).
    fn frueher_bei_uns(&self, wer: impl Iterator<Item = usize>) -> Option<(usize, u32)> {
        wer.filter_map(|p| {
            let da: Vec<_> = self.laufbahn(p).into_iter().filter(|a| a.club == Some(self.own)).collect();
            (!da.is_empty()).then(|| (p, da.iter().map(|a| a.summe().0.map_or(0, |s| s.0)).sum()))
        }).max_by_key(|x| x.1)
    }
    /// A former player of ours in the opponent's eleven: how he left (as far as it is recorded) and his matches for us.
    fn wiedersehen(&mut self, gegen: usize) -> Option<String> {
        if !self.feature("exverein") { return None; } // roh
        let (p, spiele) = self.frueher_bei_uns(self.gegner_elf(gegen).into_iter().map(|x| x.1))?;
        let own = self.own;
        let pl = &self.world.players[p];
        let weg = self.world.wechsel.iter().rev().find(|w| w.p == p && w.von == own as i32);
        let art = match weg {
            _ if pl.leihe.as_ref().is_some_and(|l| l.von == own) => "leihe", // roh
            Some(w) if w.art == 0 && w.fee > 0.0 => "verkauft", // roh
            Some(w) if w.art == 3 => "frei", // roh
            _ => "neutral", // roh
        };
        let (saison, fee) = weg.map_or((String::new(), String::new()), |w| (crate::date::season_label(w.abs / crate::date::SEASON_DAYS), crate::world::money(w.fee)));
        let (id, name) = (pl.id, pl.name.clone());
        let k = self.vkey(&format!("ui.exverein.zurueck.{art}"), &format!("{id}{}", self.abs())); // roh
        let s = crate::tf!(&k, name, saison, fee);
        Some(if spiele > 1 { format!("{s} {}", crate::tf!("ui.exverein.spiele", spiele)) } else { s })
    }
    /// The line for the match report when a former player of ours scored against us; one player at most.
    pub fn exverein_tor(&mut self, res: &crate::world::MatchResult) -> Option<String> {
        if !self.feature("exverein") { return None; } // roh
        let gegen = if res.h == self.own { res.a } else { res.h };
        let tore: Vec<(usize, u8)> = res.events.iter().filter(|e| e.kind == 0 && self.world.players.get(e.pid).is_some_and(|x| x.team == gegen as i32)).map(|e| (e.pid, e.min)).collect();
        let (p, _) = self.frueher_bei_uns(tore.iter().map(|x| x.0))?;
        let min = tore.iter().find(|x| x.0 == p)?.1;
        let (id, name) = (self.world.players[p].id, self.world.players[p].name.clone());
        let k = self.vkey("ui.exverein.tor", &format!("{id}{}", self.abs())); // roh
        Some(crate::tf!(&k, name, min))
    }
    /// The lines for the opponent report, the day before the match.
    pub fn exverein_zeilen(&mut self, h: usize, a: usize) -> Vec<String> {
        let zurueck = self.wiedersehen(if h == self.own { a } else { h });
        let mut v = self.exverein_elf(h, a);
        v.truncate(r("wirkung.saetze") as usize);
        zurueck.into_iter().chain(v.into_iter().map(|(p, x)| {
            let pl = &self.world.players[p];
            let (id, name, alt) = (pl.id, pl.name.clone(), self.world.clubs[if pl.team == h as i32 { a } else { h }].name.clone());
            let k = self.vkey(if x > 0.0 { "ui.exverein.motiviert" } else { "ui.exverein.nervoes" }, &format!("{id}{}", self.abs())); // roh
            crate::tf!(&k, name, alt)
        })).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::realdaten::Station;
    fn karriere() -> Career { let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); c.auto_lineup(); c } // roh
    /// `p` spent `jahre` seasons with `n` matches each at `club`, until this season.
    fn frueher(c: &mut Career, p: usize, club: usize, jahre: u32, n: u16) {
        let name = c.world.clubs[club].name.clone();
        c.world.season = c.world.season.max(jahre);
        let s = c.world.season;
        c.world.players[p].profil.laufbahn = (s - jahre..s).map(|s| (s, name.clone(), n, 0, 6.5)).collect();
    }
    fn wesen(c: &mut Career, p: usize, e: f32, t: f32, n: f32, l: f32) {
        let pl = &mut c.world.players[p];
        (pl.ps.an, pl.ps.ch, pl.ps.sh) = (true, vec![50.0; 10], vec![]);
        for (i, x) in [(EHRGEIZ, e), (TEMPERAMENT, t), (NERVEN, n), (LOYAL, l)] { pl.ps.ch[i] = x; }
    }

    #[test]
    fn formel() {
        let voll = bindung(5.0, 150.0, 0.0);
        assert_eq!(voll, 1.0);
        assert!(bindung(5.0, 150.0, 3.0) < voll && bindung(5.0, 150.0, 30.0) == r("bindung.rest"));
        assert_eq!(punkte(voll, [50.0; 4], false, false), 0.0, "neutral");
        let gut = punkte(voll, [80.0, 50.0, 80.0, 50.0], false, false);
        let nervoes = punkte(voll, [50.0, 50.0, 30.0, 80.0], false, false);
        assert!(gut > 0.6 && nervoes < -0.6, "{gut} {nervoes}");
        assert!(punkte(voll, [80.0, 90.0, 80.0, 50.0], false, false) > gut && punkte(voll, [50.0, 90.0, 30.0, 80.0], false, false) < nervoes, "a hot temper makes both stronger");
        assert!(punkte(voll, [50.0, 50.0, 50.0, 50.0], true, false) > 0.0 || r("gemuet.abgegeben") * r("wirkung.hoechstens") < r("wirkung.mindestens"), "let go for nothing");
        assert_eq!(punkte(bindung(1.0, 5.0, 0.0), [100.0, 100.0, 100.0, 0.0], true, false), 0.0, "hardly ever there");
        for i in 0..81 { let c = |k: u32| (i / 3u32.pow(k) % 3) as f32 * 50.0; for (a, b) in [(false, false), (true, false), (false, true), (true, true)] { let x = punkte(voll, [c(0), c(1), c(2), c(3)], a, b); assert!(x == 0.0 || (r("wirkung.mindestens")..=r("wirkung.hoechstens")).contains(&x.abs()), "{x}"); } }
    }
    #[test]
    fn beide_mannschaften_gleich_und_im_bericht() {
        let mut c = karriere();
        let g = (0..c.world.clubs.len()).find(|&g| g != c.own && c.world.clubs[g].league == c.world.clubs[c.own].league).unwrap();
        for p in 0..c.world.players.len() { c.world.players[p].db = false; }
        let (p, q) = (c.current_xi()[5].1, c.gegner_elf(g)[5].1);
        let own = c.own;
        let ruhig = |c: &Career| c.exverein_elf(own, g);
        assert!(ruhig(&c).is_empty(), "nobody was at the other club");
        for (p, alt) in [(p, g), (q, own)] { frueher(&mut c, p, alt, 5, 34); wesen(&mut c, p, 90.0, 50.0, 90.0, 50.0); }
        let (x, y) = (c.exverein(p, g, false), c.exverein(q, own, false));
        assert!(x > 1.0 && x == y, "the same rule for both: {x} {y}");
        assert!(c.exverein(p, own, false) == 0.0, "only against that club");
        wesen(&mut c, q, 40.0, 60.0, 20.0, 80.0);
        assert!(c.exverein(q, own, true) < -1.0);
        assert_eq!(ruhig(&c).len(), 2);
        let z = c.exverein_zeilen(own, g);
        assert!(z.len() == 3 && z[0].contains(&c.world.players[q].name) && z.iter().any(|s| s.contains(&c.world.players[p].name) && s.contains(&c.world.clubs[g].name)) && z.iter().any(|s| s.contains(&c.world.players[q].name) && s.contains(&c.world.clubs[own].name)), "{z:?}");
        // the simulation: the mean over the eleven, for our match only
        c.world.exverein = c.exverein_elf(own, g);
        assert!((c.world.exverein_schnitt(&c.current_xi()) - x / 11.0).abs() < 1e-5);
        let a = c.world.play(g, own, 0, None, None);
        assert!(!c.world.exverein.is_empty() && a.h == g, "a match of others does not use it");
        let wahl = Some((own, c.formation, c.xi.clone(), 0));
        c.world.play(own, g, 0, wahl, None);
        assert!(c.world.exverein.is_empty(), "used once");
        c.set_feature("exverein", false); // roh
        assert!(ruhig(&c).is_empty() && c.exverein_zeilen(own, g).is_empty());
    }
    /// A former player of ours: named before the match by how he left, named again only if he scores against us.
    #[test]
    fn wiedersehen_und_tor() {
        let mut c = karriere();
        let own = c.own;
        let g = (0..c.world.clubs.len()).find(|&g| g != own && c.world.clubs[g].league == c.world.clubs[own].league).unwrap();
        for p in 0..c.world.players.len() { c.world.players[p].db = false; }
        let (q, r) = (c.gegner_elf(g)[5].1, c.gegner_elf(g)[6].1);
        assert!(c.wiedersehen(g).is_none(), "nobody was here");
        frueher(&mut c, q, own, 1, 12);
        let abs = c.abs();
        let texte = |art: &str, c: &Career| (0..2).map(|i| crate::tf!(&format!("ui.exverein.zurueck.{art}.{i}"), c.world.players[q].name, crate::date::season_label(c.world.season), crate::world::money(8e6))).collect::<Vec<_>>(); // roh
        for (art, wechsel) in [("neutral", None), ("verkauft", Some((0, 8e6))), ("frei", Some((3, 0.0)))] { // roh
            c.world.wechsel.clear();
            if let Some((a, fee)) = wechsel { c.world.wechsel.push(crate::world::Wechsel { p: q, von: own as i32, nach: g as i32, abs, fee, art: a, grund: 0 }); }
            let s = c.wiedersehen(g).unwrap();
            assert!(texte(art, &c).iter().any(|t| s.starts_with(t.as_str())) && s.contains("12"), "{art}: {s}");
        }
        let mut res = c.world.play(own, g, 0, None, None);
        res.events.retain(|e| e.kind != 0);
        let tor = |pid| crate::world::MatchEvent { min: 33, side: 1, kind: 0, pid, pid2: None };
        res.events.push(tor(r));
        assert!(c.exverein_tor(&res).is_none(), "a goal of somebody else");
        res.events.push(crate::world::MatchEvent { kind: 1, ..tor(q) });
        assert!(c.exverein_tor(&res).is_none(), "an own goal is not against us");
        res.events.push(tor(q));
        let s = c.exverein_tor(&res).unwrap();
        assert!(s.contains(&c.world.players[q].name) && s.contains("33"), "{s}");
        c.set_feature("exverein", false); // roh
        assert!(c.exverein_tor(&res).is_none() && c.wiedersehen(g).is_none());
    }
    /// With the characters players really have, in any club: some burn, some are nervous, many play as always.
    #[test]
    fn echte_charaktere_wirken() {
        let c = karriere();
        let v: Vec<f32> = c.world.players.iter().filter(|p| p.team >= 0 && p.team != c.own as i32).map(|p| { let ch = crate::mensch::wesen(p, r("gemuet.spanne"), c.mensch.charakter_modell == 1); punkte(0.8, [EHRGEIZ, TEMPERAMENT, NERVEN, LOYAL].map(|i| ch[i]), false, false) }).collect();
        let (n, plus, minus) = (v.len(), v.iter().filter(|x| **x > 0.0).count(), v.iter().filter(|x| **x < 0.0).count());
        assert!(n > 200 && plus * 10 > n && minus * 10 > n && (plus + minus) * 10 < n * 7, "{n}: {plus} up, {minus} down");
    }
    /// The number FL27 shows goes up as it goes down, and the career keeps the true values.
    #[test]
    fn bonus_kommt_in_fl27_an() {
        let c = karriere();
        let (mut n, mut genau) = (0, 0);
        for k in 0..c.world.clubs.len() {
            for (i, (slot, p, _)) in c.world.lineup(k, 0, &[]).0.iter().enumerate() {
                let mut pl = c.world.players[*p].clone();
                if pl.attrs.len() != 25 { pl.attrs = vec![pl.ovr.min(90.0); 25]; }
                let Some(vor) = crate::wertung::fl27_mit(&pl, &crate::world::attrs_mit_zuschlag(&pl), slot) else { continue };
                let x = [0.6, 1.0, 1.5, 2.0][(i + k) % 4];
                let nach = crate::wertung::fl27_mit(&pl, &crate::eingespielt::attrs_fuer_fl27(&pl, slot, -x), slot).unwrap();
                assert!((nach - (vor + x).round_ties_even()).abs() <= 2.0 && nach >= vor, "{vor} + {x} → {nach}");
                n += 1; genau += (nach == (vor + x).round_ties_even()) as usize;
            }
        }
        eprintln!("{n} players, {genau} exactly"); // roh
        assert!(n > 200 && genau * 100 >= n * 90, "{genau} of {n}");
    }
    /// What the sum costs in a real career (CALCIOM_STAND = a save): it runs with the look for changes, once a second.
    #[test]
    #[ignore]
    fn kosten() {
        let c: Career = serde_json::from_str(&std::fs::read_to_string(std::env::var("CALCIOM_STAND").unwrap()).unwrap()).unwrap();
        let gegner: Vec<usize> = (0..c.world.clubs.len()).filter(|&g| g != c.own && c.world.clubs[g].league == c.world.clubs[c.own].league).take(5).collect();
        for g in gegner { let t = std::time::Instant::now(); let v = c.exverein_elf(c.own, g); println!("{}: {:.1} ms, {:?}", c.world.clubs[g].name, t.elapsed().as_secs_f64() * 1000.0, v.iter().map(|x| (&c.world.players[x.0].name, x.1)).collect::<Vec<_>>()); }
        let l: Vec<usize> = (0..c.world.clubs.len()).filter(|&g| c.world.clubs[g].league == c.world.clubs[c.own].league).collect();
        let (mut spiele, mut frueher, mut wirkt) = (0, vec![], vec![]);
        for &h in &l { for &a in &l { if h != a {
            spiele += 1;
            for (k, g, aus) in [(h, a, false), (a, h, true)] { for x in c.gegner_elf(k) {
                let v = c.exverein(x.1, g, aus);
                if v != 0.0 { wirkt.push(format!("{} {} {v:+.1}", c.world.players[x.1].name, c.world.clubs[g].name)); }
                if c.laufbahn(x.1).iter().any(|s| s.club == Some(g)) { frueher.push(format!("{} {}", c.world.players[x.1].name, c.world.clubs[g].name)); }
            } }
        } } }
        println!("{spiele} matches, {} times an old club, {} with an effect: {:?}\n{:?}", frueher.len(), wirkt.len(), wirkt.iter().take(30).collect::<Vec<_>>(), frueher.iter().take(20).collect::<Vec<_>>());
        let t = std::time::Instant::now(); c.db_fingerabdruck(); println!("whole look: {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    }
    #[test]
    fn echte_stationen_zaehlen() { let s = Station { verein: "x".into(), von: 2018, bis: Some(2023), spiele: Some(160), ..Default::default() }; assert!(bindung((s.bis.unwrap() - s.von) as f32, s.spiele.unwrap() as f32, 3.0) > r("bindung.ab")); }
}
