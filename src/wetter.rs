//! Weather in the simulated matches (feature "wetter_sim"): rain, snow and heat move goals, misplaced passes, tired legs
//! and injuries a little. The numbers in wetter.toml are relative; they are divided by their mean over a season, so a
//! season as a whole stays as it was. The weather is the one FL27 gets for the same match.
use crate::game::*;
use crate::world::{Fixture, World};

/// The names for FL27 (fl27::WETTER) and, behind them, heat: a sunny day in the summer.
const ARTEN: [&str; 5] = ["sunny", "cloudy", "rainy", "snowy", "hitze"]; // roh
#[derive(Clone, Copy)]
pub enum Wirkung { Tore, Fehlpaesse, Kraft, Verletzungen }

/// The weather of a month by a roll of 0 to 99. Estimated rule.
fn nach_monat(monat: u32, wurf: u64) -> usize {
    match monat {
        12 | 1 | 2 => if wurf < 15 { 3 } else if wurf < 50 { 2 } else if wurf < 80 { 1 } else { 0 },
        3 | 4 | 10 | 11 => if wurf < 30 { 2 } else if wurf < 65 { 1 } else { 0 },
        m => if wurf < 15 { 2 } else if wurf < 40 { 1 } else if (6..=8).contains(&m) { 4 } else { 0 },
    }
}
fn roh(art: usize, w: Wirkung) -> f32 {
    let k = match w { Wirkung::Tore => "tore", Wirkung::Fehlpaesse => "fehlpaesse", Wirkung::Kraft => "kraft", Wirkung::Verletzungen => "verletzungen" }; // roh
    crate::regeln::f("wetter", &format!("{}.{k}", ARTEN[art]))
}
/// The factor of a weather, 1.0 on average over the days of a season (August to May).
fn faktor(art: usize, w: Wirkung) -> f32 {
    static TAB: std::sync::OnceLock<[[f32; 4]; 5]> = std::sync::OnceLock::new();
    TAB.get_or_init(|| {
        let alle = [Wirkung::Tore, Wirkung::Fehlpaesse, Wirkung::Kraft, Wirkung::Verletzungen];
        let tage: Vec<usize> = [8, 9, 10, 11, 12, 1, 2, 3, 4, 5].into_iter().flat_map(|m| (0..100).map(move |r| nach_monat(m, r))).collect();
        std::array::from_fn(|a| std::array::from_fn(|i| roh(a, alle[i]) / (tage.iter().map(|&t| roh(t, alle[i])).sum::<f32>() / tage.len() as f32)))
    })[art][w as usize]
}

impl World {
    /// The weather at the home club on a day of the running season.
    pub fn wetter_art(&self, day: u32, h: usize) -> usize {
        let (_, m, _) = crate::date::ymd(self.season, day);
        nach_monat(m, (day as u64 * 2654435761 + self.season as u64 * 97 + h as u64 * 19) % 100)
    }
    /// Its name for FL27, which knows no heat.
    pub fn wetter_fl27(&self, day: u32, h: usize) -> &'static str { ARTEN[self.wetter_art(day, h) % 4] }
    /// The weather of a match: the one picked for FL27 counts for the own matches.
    fn wetter_spiel(&self, day: u32, h: usize, a: usize) -> usize {
        match self.wetter { Some((own, wahl @ 1..=4)) if h == own || a == own => wahl as usize - 1, _ => self.wetter_art(day, h) }
    }
    /// The factor of the weather on today's match of `h` against `a` (1.0 switched off).
    pub fn wetter_faktor(&self, h: usize, a: usize, w: Wirkung) -> f32 {
        if self.wetter.is_none() { return 1.0; }
        faktor(self.wetter_spiel(self.day, h, a), w)
    }
}
impl Career {
    pub(crate) fn wetter_setzen(&mut self) { self.world.wetter = self.feature("wetter_sim").then_some((self.own, self.wetter_wahl)); } // roh
    /// The weather line of the opponent report.
    pub fn wetter_zeile(&self, f: &Fixture) -> Option<&'static str> {
        if !self.feature("wetter_sim") { return None; } // roh
        let w = World::wetter_spiel;
        let art = if (1..=4).contains(&self.wetter_wahl) { self.wetter_wahl as usize - 1 } else { w(&self.world, f.day, f.h, f.a) };
        Some(crate::inhalt::t(&format!("ui.wetter.{}", ARTEN[art])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A season of one league, every match of it several times: with and without weather the same on average, and by
    /// weather as the numbers say. Prints before and after.
    #[test]
    fn saison_bleibt_im_schnitt_gleich() {
        let mut w = crate::world::testwelt(7);
        let l = w.leagues.iter().position(|l| l.detail <= 1 && l.fixtures.len() > 200).unwrap();
        let spiele: Vec<(u32, usize, usize)> = w.leagues[l].fixtures.iter().map(|f| (f.day, f.h, f.a)).collect();
        // goals expected, goals, share of misplaced passes, fatigue, injuries; in all and by weather
        let mut messen = |an: bool| {
            w.wetter = an.then_some((usize::MAX, 0));
            let mut s = [[0f64; 6]; 6];
            for _ in 0..12 { for &(day, h, a) in &spiele {
                w.day = day;
                let r = w.play(h, a, 1, None, None);
                let (ok, alle) = (0..2).fold((0, 0), |x, i| (x.0 + r.summe(i, crate::statistik::PAESSE_OK), x.1 + r.summe(i, crate::statistik::PAESSE)));
                let kraft = w.ermuedung(r.xi_h[5].1, 90.0, false) * w.wetter_faktor(h, a, Wirkung::Kraft);
                let art = w.wetter_art(day, h);
                for z in [art, 5] { for (i, x) in [1.0, (r.lh + r.la) as f64, (r.hg + r.ag) as f64, 1.0 - ok as f64 / alle as f64, kraft as f64, r.injuries.len() as f64].into_iter().enumerate() { s[z][i] += x; } }
            } }
            s.map(|z| std::array::from_fn::<f64, 6, _>(|i| if i == 0 || z[0] == 0.0 { z[i] } else { z[i] / z[0] }))
        };
        let (aus, an) = (messen(false), messen(true));
        for (n, z) in [("off", aus[5]), ("on", an[5]), ("sunny", an[0]), ("cloudy", an[1]), ("rainy", an[2]), ("snowy", an[3]), ("heat", an[4])] { // roh
            eprintln!("{n:>7}: {:>5} matches, expected goals {:.3}, goals {:.3}, misplaced {:.4}, fatigue {:.2}, injuries {:.3}", z[0], z[1], z[2], z[3], z[4], z[5]); // roh
        }
        let gleich = |i: usize, um: f64| assert!((an[5][i] / aus[5][i] - 1.0).abs() < um, "value {i}: {} against {}", an[5][i], aus[5][i]);
        gleich(1, 0.01); gleich(2, 0.04); gleich(3, 0.01); gleich(4, 0.01); gleich(5, 0.12);
        assert!(an[3][1] < an[0][1] && an[2][3] > an[0][3] && an[4][4] > an[1][4], "snow, rain and heat are felt");
    }
    #[test]
    fn schalter_wahl_und_zeile() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test");
        let f = c.next_match().unwrap();
        assert!(c.wetter_zeile(&f).is_some());
        c.wetter_wahl = 4;
        c.wetter_setzen();
        assert!(c.world.wetter_faktor(f.h, f.a, Wirkung::Tore) < 1.0, "the snow picked for FL27 counts");
        c.set_feature("wetter_sim", false);
        c.wetter_setzen();
        assert!(c.wetter_zeile(&f).is_none() && c.world.wetter_faktor(f.h, f.a, Wirkung::Tore) == 1.0);
        // FL27 knows the four names only
        assert!((0..365).all(|d| crate::fl27::WETTER[..4].contains(&c.world.wetter_fl27(d, 0))));
    }
}
