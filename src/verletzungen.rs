//! How often players get hurt (Settings › Features, Discord 22.12.): Realistic, Normal, Reduced, Minimal, for the whole
//! world. Rates, days out and the factor per level: verletzungen.toml. Normal is the old behaviour to the last draw.
use crate::world::{MatchResult, World};

/// The levels in the order of the setting (the saved number, the end of the text key "ui.verlh.…").
pub const VERLETZUNG_STUFEN: [u8; 4] = [3, 0, 1, 2];
fn v(k: &str) -> f32 { crate::regeln::f("verletzungen", k) } // roh

impl World {
    /// The factor of the chosen level: `spiel` or `training`.
    pub fn verletzung_faktor(&self, art: &str) -> f32 {
        crate::regeln::wert("verletzungen", &format!("stufen.{art}")).as_array().and_then(|a| a.get(self.verletzungen as usize)).and_then(|x| x.as_f64()).unwrap_or(1.0) as f32 // roh
    }
    /// The risk of a new injury in a match for the share `anteil` of 90 minutes.
    pub fn spielrisiko(&self, res: &MatchResult, p: usize, anteil: f32) -> f32 {
        v("spiel.je_spieler") * self.muede_beine_risiko(p) * anteil * self.verletzung_faktor("spiel") * self.wetter_faktor(res.h, res.a, crate::wetter::Wirkung::Verletzungen) // roh
    }
    /// A match played in FL27: the factor on the match risk for each of `res.minutes`, from the stamina FL27 showed at the
    /// end against the outfield players of the same team. Weighted by minutes the mean of a team is 1. Keepers, a team with
    /// too few values and a match not read almost to its end: 1.
    pub fn fl27_faktoren(&self, res: &MatchResult, e: &crate::fl27::Extra) -> Vec<f32> {
        let g = |k: &str| v(&format!("fl27.{k}"));
        let mut f = vec![1.0; res.minutes.len()];
        // the pressure is kept per minute up to the last reading, the first half's added time has its own minutes there
        if (e.druck.len() as f32 - e.pausen.first().map_or(0.0, |&p| p as f32 - 45.0)) < g("gelesen_ab") { return f; } // roh
        for seite in 0..2u8 {
            // (place in `minutes`, minutes, stamina)
            let da: Vec<(usize, f32, f32)> = res.minutes.iter().enumerate().filter_map(|(i, &(p, m))| {
                let pl = &self.players[p];
                let x = e.plaetze.iter().find(|x| x.side == seite && x.pid == pl.id)?;
                let k = x.kraft.filter(|k| x.auf || (1..100).contains(k))?; // off the pitch: 0 and 100 are no reading but an emptied place
                (m > 0 && x.pos != 0 && pl.pos != crate::id("GK")).then_some((i, m as f32, k as f32))
            }).collect();
            if (da.len() as f32) < g("mindestens") { continue; } // roh
            let (von, bis, je) = (g("von"), g("bis"), g("je_punkt")); // roh
            let faktor = |mitte: f32, k: f32| (1.0 + je * (mitte - k)).clamp(von, bis);
            // the balance point that makes the weighted mean 1 with the limits in place: the mean rises with it
            let minuten: f32 = da.iter().map(|x| x.1).sum();
            let (mut u, mut o) = (0.0f32, 100.0f32);
            for _ in 0..30 { let m = (u + o) / 2.0; if da.iter().map(|x| x.1 * faktor(m, x.2)).sum::<f32>() < minuten { u = m } else { o = m } }
            for (i, _, k) in da { f[i] = faktor((u + o) / 2.0, k); }
        }
        // together with the overload that is rolled after the match (ausdauer.rs, where this match is in the legs already)
        for (f, &(p, m)) in f.iter_mut().zip(&res.minutes).filter(|x| *x.0 > 1.0) {
            let grund = self.spielrisiko(res, p, m as f32 / 90.0);
            let a = |k: &str| crate::regeln::f("ausdauer", &format!("ueberlastung.{k}"));
            let ueber = if self.ausdauer.is_some() && m as f32 >= a("ab_minuten") { self.ueberlastung_risiko(p, self.players[p].fit) + a("je_spiel_beine") * m as f32 / 90.0 * self.verletzung_faktor("spiel") } else { 0.0 }; // roh
            if grund > 0.0 { *f = f.min(((g("hoechstens") - ueber) / grund).max(1.0)); } // roh
        }
        f
    }
    /// Days out of a new injury in a match (`spiel`) or in training (`training`).
    pub fn verletzung_tage(&mut self, art: &str) -> u16 {
        let l = |k: &str| crate::mensch::arr("verletzungen", &format!("{art}.{k}")).iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect::<Vec<f32>>(); // roh
        let (tage, w) = (l("tage"), l("gewichte")); // roh
        tage[self.rng.weighted(&w).min(tage.len() - 1)] as u16
    }
    /// The training load that counts for the injury risk of a unit with the factor `inj` (game.rs unit_effect). Above 1
    /// the level adds the same for normal and intensive work; below it takes its share of everything.
    pub fn trainingsrisiko(&self, inj: f32) -> f32 {
        let f = self.verletzung_faktor("training"); // roh
        v("training.je_woche") / 6.0 * if f > 1.0 { inj + (f - 1.0) * inj.min(1.0) } else { inj * f }
    }
    /// AI clubs train without injuries on Normal; a level above gives them the extra risk of the own club (no draw otherwise).
    pub fn ki_trainingsverletzungen(&mut self, own: usize) {
        let r = v("training.je_woche") / 6.0 * (self.verletzung_faktor("training") - 1.0) * v("stufen.ki_einheit"); // roh
        if r <= 0.0 { return; }
        for c in 0..self.clubs.len() {
            let l = &self.leagues[self.clubs[c].league];
            // summary leagues have no match injuries either
            if c == own || l.detail > 1 || l.beobachten { continue; }
            for p in self.clubs[c].squad.clone() {
                if self.players[p].inj > 0 || self.players[p].youth != 0 || !self.rng.chance(r) { continue; }
                let d = self.verletzung_tage("training"); // roh
                let e = (self.season, self.day, crate::world::injury_names(d)[0].to_string(), d);
                let pl = &mut self.players[p];
                pl.inj = d;
                pl.inj_name = e.2.clone();
                pl.profil.verletzungen.push(e);
                if pl.profil.verletzungen.len() > 30 { pl.profil.verletzungen.remove(0); }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Career;
    /// Injuries of 60 matches between two clubs, and the state of the dice afterwards.
    fn spiele(stufe: u8) -> (Vec<(usize, u16)>, u64) {
        let mut w = crate::world::testwelt(7);
        w.verletzungen = stufe;
        let mut out = vec![];
        for _ in 0..60 { out.extend(w.play(0, 1, 1, None, None).injuries); }
        (out, w.rng.0)
    }
    /// Normal: the numbers of before the setting, and no draw more.
    #[test]
    fn normal_ist_wie_bisher() {
        let mut w = crate::world::testwelt(7);
        assert_eq!((w.verletzungen, w.verletzung_faktor("spiel"), w.verletzung_faktor("training")), (0, 1.0, 1.0));
        for inj in [0.0f32, 0.4, 0.5, 0.8, 1.0, 2.5] { assert_eq!(w.trainingsrisiko(inj), 0.0015 / 6.0 * inj); }
        assert_eq!(v("spiel.je_spieler"), 0.02);
        let vorher = w.rng.0;
        w.ki_trainingsverletzungen(0);
        assert_eq!(w.rng.0, vorher);
        for (art, alt) in [("spiel", &[(3u16, 0.3f32), (7, 0.25), (14, 0.2), (28, 0.12), (56, 0.08), (120, 0.05)][..]), ("training", &[(3, 0.45), (7, 0.3), (14, 0.15), (28, 0.07), (60, 0.03)][..])] {
            let mut r = crate::world::Rng(w.rng.0);
            let g: Vec<f32> = alt.iter().map(|x| x.1).collect();
            for _ in 0..200 { assert_eq!(w.verletzung_tage(art), alt[r.weighted(&g)].0); }
        }
    }
    /// Fewer from level to level, in matches, in training, in overload and for AI clubs; never none.
    #[test]
    fn stufen_fallen() {
        let n: Vec<usize> = VERLETZUNG_STUFEN.iter().map(|&s| spiele(s).0.len()).collect();
        assert!(n.windows(2).all(|x| x[0] > x[1]) && n[3] > 0, "{n:?}");
        let mut w = crate::world::testwelt(7);
        w.ausdauer = Some(Default::default());
        for inj in [0.5, 1.0, 2.5] {
            let r: Vec<f32> = VERLETZUNG_STUFEN.iter().map(|&s| { w.verletzungen = s; w.trainingsrisiko(inj) }).collect();
            assert!(r.windows(2).all(|x| x[0] > x[1]) && r[3] > 0.0, "{r:?}");
        }
        let r: Vec<f32> = VERLETZUNG_STUFEN.iter().map(|&s| { w.verletzungen = s; w.ueberlastung_risiko(0, 60.0) }).collect();
        assert!(r.windows(2).all(|x| x[0] > x[1]) && r[3] > 0.0, "{r:?}");
        w.verletzungen = 3;
        assert!(w.ueberlastung_risiko(0, 20.0) <= crate::regeln::f("ausdauer", "ueberlastung.hoechstens"), "the cap holds on every level");
        for _ in 0..20 { w.ki_trainingsverletzungen(0); }
        assert!(w.players.iter().any(|p| p.inj > 0 && p.team > 0) && w.clubs[0].squad.iter().all(|&p| w.players[p].inj == 0));
    }
    /// A save from before the setting has no such field: it loads on Normal, and a chosen level is kept.
    #[test]
    fn alter_spielstand_normal() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.verletzungen = 2;
        let mut j = serde_json::to_value(&c).unwrap();
        let neu: Career = serde_json::from_value(j.clone()).unwrap();
        assert_eq!(neu.world.verletzungen, 2);
        j["world"].as_object_mut().unwrap().remove("verletzungen").unwrap();
        let alt: Career = serde_json::from_value(j).unwrap();
        assert_eq!(alt.world.verletzungen, 0);
    }
    /// A match as FL27 hands it over: both elevens 90 minutes, on each side one man replaced at 60, the stamina given by
    /// `kraft(place)`, read up to minute `bis`.
    fn fl27_spiel(w: &World, bis: usize, kraft: impl Fn(usize) -> Option<u8>) -> (MatchResult, crate::fl27::Extra) {
        let mut res = MatchResult { h: 0, a: 1, fl27: Some(Default::default()), ..Default::default() };
        let mut e = crate::fl27::Extra { druck: vec![[0.0; 2]; bis], ..Default::default() };
        for (side, club) in [0usize, 1].into_iter().enumerate() {
            let (tor, feld): (Vec<usize>, Vec<usize>) = w.clubs[club].squad.iter().partition(|&&p| w.players[p].pos == "GK");
            for (i, p) in tor.into_iter().take(1).chain(feld).take(12).enumerate() {
                let raus = i == 10;
                res.minutes.push((p, match i { 10 => 60, 11 => 30, _ => 90 }));
                e.plaetze.push(crate::fl27::Platz { side: side as u8, platz: i as u8, pid: w.players[p].id, auf: !raus, pos: if raus { 13 } else { i as u8 }, bis: raus.then_some(60), kraft: kraft(i), ..Default::default() });
            }
        }
        (res, e)
    }
    /// The tired get hurt more often than the fresh, the mean of a team by minutes stays 1, also when nearly all are tired.
    #[test]
    fn fl27_muede_oefter() {
        let w = crate::world::testwelt(7);
        for kraft in [|i: usize| Some(95 - 5 * i as u8), |i: usize| Some(8 + i as u8), |i: usize| Some(if i == 3 { 5 } else { 90 }), |_: usize| Some(40)] {
            let (res, e) = fl27_spiel(&w, 90, kraft);
            let f = w.fl27_faktoren(&res, &e);
            for t in [0, 12] {
                assert_eq!(f[t], 1.0, "keeper");
                let summe = |g: &dyn Fn(usize) -> f32| (1..12).map(|i| res.minutes[t + i].1 as f32 * g(i)).sum::<f32>();
                assert!((summe(&|i| f[t + i]) / summe(&|_| 1.0) - 1.0).abs() < 0.001, "{f:?}");
                for i in 1..12 { for j in 1..12 { assert!(kraft(i) >= kraft(j) || f[t + i] >= f[t + j]); } }
                assert!(f[t..t + 12].iter().all(|x| (0.7..=1.6).contains(x)));
            }
        }
        let (res, e) = fl27_spiel(&w, 90, |i| Some(95 - 5 * i as u8));
        let f = w.fl27_faktoren(&res, &e);
        assert!(f[1] < 0.9 && f[9] > 1.1, "{f:?}");
    }
    /// Without stamina, with too few values or a reading that ended early the draws are those of before, to the last bit.
    #[test]
    fn fl27_ohne_werte_wie_bisher() {
        let mut w = crate::world::testwelt(7);
        let gut = |i: usize| Some(95 - 5 * i as u8);
        let faelle = [fl27_spiel(&w, 90, |_| None), fl27_spiel(&w, 79, gut), fl27_spiel(&w, 90, |i| gut(i).filter(|_| i < 7)), (fl27_spiel(&w, 90, gut).0, Default::default())];
        for (res, e) in faelle {
            let f = w.fl27_faktoren(&res, &e);
            assert!(f.iter().all(|x| *x == 1.0));
            let start = w.rng.0;
            let mut ziehen = |f: &[f32]| { w.rng.0 = start; let mut r = res.clone(); for (&(p, m), f) in res.minutes.iter().zip(f) { w.verletzung_im_spiel(&mut r, p, m as f32 / 90.0 * f); } (r.injuries, w.rng.0) };
            let neu = ziehen(&f);
            w.rng.0 = start;
            let mut r = res.clone();
            for &(p, m) in &res.minutes { w.verletzung_im_spiel(&mut r, p, m as f32 / 90.0); }
            assert_eq!(neu, (r.injuries, w.rng.0));
        }
        // a man who went off and whose place FL27 has emptied counts 1, the others go on without him
        for leer in [0, 100] {
            let (res, e) = fl27_spiel(&w, 90, |i| if i == 10 { Some(leer) } else { gut(i) });
            let f = w.fl27_faktoren(&res, &e);
            assert!(f[10] == 1.0 && f[1] < 1.0 && f[9] > 1.0, "{f:?}");
        }
    }
    /// Tired before the kick-off and at the end: match risk and overload together stay below the common limit, and who got
    /// hurt in the match is not hurt a second time by the overload.
    #[test]
    fn fl27_mit_ueberlastung() {
        let mut w = crate::world::testwelt(7);
        w.ausdauer = Some(Default::default());
        w.verletzungen = 3; // realistic, the highest rates
        let (res, e) = fl27_spiel(&w, 90, |i| Some(if i == 5 { 5 } else { 80 }));
        let p = res.minutes[5].0;
        let grund = w.spielrisiko(&res, p, 1.0);
        let grenze = v("fl27.hoechstens");
        let mut gedeckelt = 0;
        for fit in 30..=100 {
            w.players[p].fit = fit as f32;
            let f = w.fl27_faktoren(&res, &e)[5];
            let beine = w.players[p].profil.beine;
            w.players[p].profil.beine += 1.0;
            let ueber = w.ueberlastung_risiko(p, fit as f32);
            w.players[p].profil.beine = beine;
            assert!(f >= 1.0 && (grund * f + ueber <= grenze + 1e-6 || f == 1.0), "{fit}: {f}");
            gedeckelt += (f < 1.6) as u32;
        }
        assert!(gedeckelt > 0 && gedeckelt < 71, "{gedeckelt}");
        let mut r = res.clone();
        r.injuries = vec![(p, 3)];
        for _ in 0..300 { w.players[p].fit = 30.0; w.ermueden_nach_spiel(&r); assert_eq!(w.players[p].inj, 0); }
        r.injuries.clear();
        assert!((0..300).any(|_| { w.players[p].fit = 30.0; w.ermueden_nach_spiel(&r); w.players[p].inj > 0 }));
    }
    /// Measurement: 400 seasons of 50 FL27 matches, injuries per season of both teams with and without the factor.
    #[test]
    fn fl27_zahl_bleibt() {
        let mut w = crate::world::testwelt(7);
        let mut zufall = crate::world::Rng(99);
        let (mut mit, mut ohne) = (vec![], vec![]);
        for _ in 0..400 {
            let (mut a, mut b) = (0, 0);
            for _ in 0..50 {
                let kraft: Vec<u8> = (0..12).map(|_| (45.0 + zufall.gauss(18.0)).clamp(3.0, 99.0) as u8).collect();
                let (res, e) = fl27_spiel(&w, 90, |i| Some(kraft[i]));
                let f = w.fl27_faktoren(&res, &e);
                let mut r = MatchResult { h: 0, a: 1, ..Default::default() };
                for (&(p, m), f) in res.minutes.iter().zip(f) {
                    a += w.verletzung_im_spiel(&mut r, p, m as f32 / 90.0 * f) as u32;
                    b += w.verletzung_im_spiel(&mut r, p, m as f32 / 90.0) as u32;
                }
            }
            mit.push(a); ohne.push(b);
        }
        let s = |v: &[u32]| v.iter().sum::<u32>() as f32 / v.len() as f32;
        println!("je Saison mit {:.2}, ohne {:.2}, die ersten zehn {:?} {:?}", s(&mit), s(&ohne), &mit[..10], &ohne[..10]);
        // about 8,800 injuries each: chance alone moves the ratio by 1.5 %
        assert!((s(&mit) / s(&ohne) - 1.0).abs() < 0.05, "{} {}", s(&mit), s(&ohne));
    }
}
