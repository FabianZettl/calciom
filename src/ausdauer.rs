//! Realistic stamina (Discord 16.12.2026, feature "ausdauer_real", on by default since Fabian 16.12.): players tire more in a match and
//! recover more slowly, the stamina value, age, morale and the own medical staff make the difference, extra time costs
//! more, and a tired player can pick up a muscle injury from overload. Numbers: ausdauer.toml. Switched off every
//! function here gives the old values.
use crate::game::Career;
use crate::world::{MatchResult, Player, World, FATIGUE_PER_MATCH, FITNESS_WEIGHT};

fn a(k: &str) -> f32 { crate::regeln::f("ausdauer", k) }
/// What the career hands the world each day while the switch is on: the own club and its staff's share on recovery.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Default, Debug, PartialEq)]
pub struct Ausdauer { pub eigen: usize, pub stab: f32 }

fn ausdauerwert(p: &Player) -> f32 { p.attrs.get(16).copied().unwrap_or(a("spiel.ausdauer_mitte")) }

impl World {
    /// Fitness lost for `min` minutes on the pitch, `et` = on the pitch at the end of a match with extra time.
    pub fn ermuedung(&self, p: usize, min: f32, et: bool) -> f32 {
        if self.ausdauer.is_none() { return FATIGUE_PER_MATCH * min / 90.0; }
        let pl = &self.players[p];
        let min = min + if et { a("spiel.verlaengerung_minuten") * a("spiel.verlaengerung_faktor") } else { 0.0 };
        let mut f = 1.0 - a("spiel.ausdauer_je_10") * (ausdauerwert(pl) - a("spiel.ausdauer_mitte")) / 10.0;
        f *= 1.0 + a("spiel.alter_je") * (pl.age as f32 - a("spiel.alter_ab")).max(0.0);
        if pl.pos == crate::id("GK") { f *= a("spiel.torwart"); }
        a("spiel.verlust_90") * min / 90.0 * f.max(0.3)
    }
    /// The share of the daily recovery (1.0 switched off).
    pub fn erholung_faktor(&self, p: usize) -> f32 {
        let Some(au) = self.ausdauer else { return 1.0 };
        let pl = &self.players[p];
        let mut f = a("erholung.grund") * (1.0 + a("erholung.ausdauer_je_10") * (ausdauerwert(pl) - a("spiel.ausdauer_mitte")) / 10.0);
        f *= 1.0 - a("erholung.alter_je") * (pl.age as f32 - a("erholung.alter_ab")).max(0.0);
        f *= 1.0 + a("erholung.moral_je_10") * (pl.morale - 50.0) / 10.0;
        if pl.team == au.eigen as i32 { f *= 1.0 + au.stab; }
        f.clamp(a("erholung.mindestens"), a("erholung.hoechstens"))
    }
    /// The weight of missing fitness on the strength in a simulated match.
    pub fn fitness_gewicht(&self) -> f32 { if self.ausdauer.is_some() { a("spiel.leistung_gewicht") } else { FITNESS_WEIGHT } }
    /// The risk of a muscle injury from overload for a player who starts a match at fitness `fit` (0 switched off).
    pub fn ueberlastung_risiko(&self, p: usize, fit: f32) -> f32 {
        if self.ausdauer.is_none() { return 0.0; }
        let beine = crate::belastung::ueber(self.players[p].profil.beine);
        (a("ueberlastung.je_punkt") * (a("ueberlastung.unter_fitness") - fit).max(0.0) + a("ueberlastung.je_spiel_beine") * beine).min(a("ueberlastung.hoechstens"))
    }
    /// After a match: fitness off for everybody who played; with the switch on the overloaded ones may pull a muscle.
    pub(crate) fn ermueden_nach_spiel(&mut self, res: &MatchResult) {
        // on the pitch at the end: neither substituted nor sent off
        let am_ende = |p: usize| !res.events.iter().any(|e| (e.kind == 5 || e.kind == 3) && e.pid == p);
        for &(p, m) in &res.minutes {
            let vorher = self.players[p].fit;
            let ab = self.ermuedung(p, m as f32, res.et && am_ende(p));
            let pl = &mut self.players[p];
            pl.fit = (pl.fit - ab).max(20.0);
            if (m as f32) < a("ueberlastung.ab_minuten") || pl.inj > 0 { continue; }
            let r = self.ueberlastung_risiko(p, vorher);
            if r <= 0.0 || !self.rng.chance(r) { continue; }
            let w: Vec<f32> = crate::mensch::arr("ausdauer", "ueberlastung.gewichte").iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect();
            let tage: Vec<u16> = crate::mensch::arr("ausdauer", "ueberlastung.tage").iter().map(|x| x.as_f64().unwrap_or(3.0) as u16).collect();
            let d = tage[self.rng.weighted(&w).min(tage.len() - 1)];
            let pl = &mut self.players[p];
            pl.inj = d;
            pl.inj_name = crate::inhalt::t("ui.au.verletzung").to_string();
            pl.profil.verletzungen.push((self.season, self.day, pl.inj_name.clone(), d));
            if pl.profil.verletzungen.len() > 30 { pl.profil.verletzungen.remove(0); }
        }
    }
}

impl Career {
    /// Hand the switch and the own staff to the world (daily and before an own match).
    pub fn ausdauer_setzen(&mut self) {
        self.world.ausdauer = self.feature("ausdauer_real").then(|| Ausdauer { // roh
            eigen: self.own,
            stab: a("erholung.stab_je") * (self.medizinqualitaet() - 50.0) / 50.0 + a("erholung.anlagen_je_stufe") * (self.wi.stufen[4].max(1) as f32 - 1.0),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A regular playing 90 minutes on the given weekdays (0..7) for `tage` days: his fitness before the last match.
    fn lauf(w: &mut World, p: usize, tage_der_woche: &[u32], tage: u32) -> f32 {
        let mut vor = 100.0;
        for t in 0..tage {
            if tage_der_woche.contains(&(t % 7)) {
                vor = w.players[p].fit;
                let res = MatchResult { minutes: vec![(p, 90)], ..Default::default() };
                w.ermueden_nach_spiel(&res);
                w.players[p].profil.beine += 1.0;
                w.players[p].inj = 0;
            }
            w.recover_all();
        }
        vor
    }
    fn welt(an: bool) -> (World, usize) {
        let mut w = crate::world::testwelt(7);
        for p in w.players.iter_mut() { p.gf = 0.0; p.fit = 100.0; p.morale = 50.0; p.age = 26; }
        let p = w.clubs[0].squad.iter().copied().find(|&p| w.players[p].pos != "GK").unwrap(); // roh
        w.players[p].attrs = vec![70.0; 25];
        w.ausdauer = an.then(|| Ausdauer { eigen: 0, stab: 0.0 });
        (w, p)
    }
    /// Switched off: the old numbers, to the decimal.
    #[test]
    fn aus_ist_wie_bisher() {
        let (mut w, p) = welt(false);
        assert_eq!(w.ermuedung(p, 90.0, true), FATIGUE_PER_MATCH);
        assert_eq!(w.erholung_faktor(p), 1.0);
        assert_eq!(w.fitness_gewicht(), FITNESS_WEIGHT);
        assert_eq!(w.ueberlastung_risiko(p, 30.0), 0.0);
        w.players[p].fit = 90.0;
        w.recover_all();
        assert_eq!(w.players[p].fit, 95.0);
    }
    /// One match a week keeps a regular fresh, two a week leave him clearly tired after three weeks; the old model
    /// shows less of it.
    #[test]
    fn rotation_wird_noetig() {
        let (mut w, p) = welt(true);
        let woche = lauf(&mut w, p, &[0], 50);
        let (mut w, p) = welt(true);
        let zwei = lauf(&mut w, p, &[0, 3], 22);
        let (mut w, p) = welt(false);
        let zwei_alt = lauf(&mut w, p, &[0, 3], 22);
        assert!(woche >= 97.0, "one a week stays fresh: {woche}");
        assert!((70.0..85.0).contains(&zwei), "two a week, three weeks: {zwei}");
        assert!(zwei < zwei_alt - 8.0, "realistic {zwei} vs old {zwei_alt}");
    }
    #[test]
    #[ignore]
    fn ausdauer_messen() {
        for an in [false, true] { for (n, plan) in [("1/w", &[0u32][..]), ("2/w", &[0, 3][..]), ("2+1/w", &[0, 3, 5][..])] { for st in [55.0, 70.0, 85.0] {
            let v: Vec<String> = [8, 15, 22, 29, 43].iter().map(|&t| { let (mut w, p) = welt(an); w.players[p].attrs[16] = st; format!("{:.0}", lauf(&mut w, p, plan, t)) }).collect();
            println!("an={an} {n} st={st}: {}", v.join(" "));
        } } }
    }
    /// Extra time, stamina, keepers, age, morale and staff each move the numbers the right way.
    #[test]
    fn einfluesse_wirken() {
        let (mut w, p) = welt(true);
        let normal = w.ermuedung(p, 90.0, false);
        assert!(w.ermuedung(p, 90.0, true) > normal * 1.35, "extra time");
        w.players[p].attrs[16] = 90.0;
        let fit = w.ermuedung(p, 90.0, false);
        let erh = w.erholung_faktor(p);
        w.players[p].attrs[16] = 50.0;
        assert!(fit < normal && w.ermuedung(p, 90.0, false) > normal && erh > w.erholung_faktor(p), "stamina value");
        w.players[p].attrs[16] = 70.0;
        w.players[p].age = 34;
        assert!(w.ermuedung(p, 90.0, false) > normal, "age");
        w.players[p].age = 26;
        let basis = w.erholung_faktor(p);
        w.players[p].morale = 90.0;
        assert!(w.erholung_faktor(p) > basis, "morale");
        w.players[p].morale = 50.0;
        w.ausdauer = Some(Ausdauer { eigen: w.players[p].team as usize, stab: 0.15 });
        assert!(w.erholung_faktor(p) > basis, "staff");
        // the career hands over a good medical staff as a plus
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.set_feature("ausdauer_real", true); // roh
        c.ausdauer_setzen();
        assert!(c.world.ausdauer.is_some_and(|x| x.eigen == c.own));
        c.set_feature("ausdauer_real", false); // roh
        c.ausdauer_setzen();
        assert!(c.world.ausdauer.is_none());
    }
    /// A tired player in a busy run pulls a muscle now and then; a fresh one never.
    #[test]
    fn ueberlastung_verletzt() {
        let (mut w, p) = welt(true);
        assert_eq!(w.ueberlastung_risiko(p, 95.0), 0.0);
        let mut n = 0;
        for _ in 0..2000 {
            w.players[p].fit = 55.0;
            w.players[p].inj = 0;
            w.ermueden_nach_spiel(&MatchResult { minutes: vec![(p, 90)], ..Default::default() });
            if w.players[p].inj > 0 { n += 1; }
        }
        assert!((80..160).contains(&n), "about 6 per cent at 55: {n}");
        assert_eq!(w.players[p].profil.verletzungen.last().unwrap().2, crate::inhalt::t("ui.au.verletzung"));
    }
}
