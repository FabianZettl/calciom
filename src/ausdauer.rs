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
    /// The share of his strength a player loses today at fitness `fit`: in a simulated match and in the overall shown.
    pub fn fitness_abzug(&self, fit: f32) -> f32 {
        static K: std::sync::OnceLock<Vec<(f32, f32)>> = std::sync::OnceLock::new();
        if self.ausdauer.is_none() { return FITNESS_WEIGHT * (1.0 - fit / 100.0); }
        let z = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
        crate::vereinsprofil::kurve(K.get_or_init(|| crate::mensch::arr("ausdauer", "spiel.leistung_abzug").iter().map(|p| (z(&p[0]), z(&p[1]))).collect()), fit)
    }
    /// The risk of a muscle injury from overload for a player who starts a match at fitness `fit` (0 switched off).
    pub fn ueberlastung_risiko(&self, p: usize, fit: f32) -> f32 {
        if self.ausdauer.is_none() { return 0.0; }
        let beine = crate::belastung::ueber(self.players[p].profil.beine);
        ((a("ueberlastung.je_punkt") * (a("ueberlastung.unter_fitness") - fit).max(0.0) + a("ueberlastung.je_spiel_beine") * beine) * self.verletzung_faktor(crate::id("spiel"))).min(a("ueberlastung.hoechstens"))
    }
    /// After a match: fitness off for everybody who played; with the switch on the overloaded ones may pull a muscle.
    pub(crate) fn ermueden_nach_spiel(&mut self, res: &MatchResult) {
        // on the pitch at the end: neither substituted nor sent off
        let am_ende = |p: usize| !res.events.iter().any(|e| (e.kind == 5 || e.kind == 3) && e.pid == p);
        let wetter = self.wetter_faktor(res.h, res.a, crate::wetter::Wirkung::Kraft);
        for &(p, m) in &res.minutes {
            let vorher = self.players[p].fit;
            let ab = self.ermuedung(p, m as f32, res.et && am_ende(p)) * wetter;
            let pl = &mut self.players[p];
            pl.fit = (pl.fit - ab).max(20.0);
            // hurt in this very match (booked right after this): no second injury on top. Only FL27 matches, simulated ones stay as they were
            let schon = res.fl27.is_some() && res.injuries.iter().any(|i| i.0 == p);
            if (m as f32) < a("ueberlastung.ab_minuten") || pl.inj > 0 || schon { continue; }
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
    /// AI clubs train too (Fabian 20.12., Discord: only the own squad came into FL27 tired, the AI side was always fresh):
    /// every other club with players gets the day its co-trainer would plan (trainingsplan.rs co_tag, the same rules as
    /// the own co-trainer: match, recovery after, light the day before, rotation; a tired squad trains lighter) and that
    /// unit's fitness effect, like training_day. Only with realistic stamina on (off: the old behaviour exactly).
    /// Base fitness (vorbereitung.rs, Konzept 3.3) for AI players too: the same start value from age and professionalism,
    /// the same build-up per unit and slip on days without endurance work, so their condition is capped like the own
    /// squad's (world.rs recover_all). In pre-season they build it as in an average camp. Own decision (änderbar): no
    /// training injuries for AI clubs.
    pub fn ki_training_tag(&mut self) {
        if self.world.ausdauer.is_none() { return; }
        let heute = self.world.day;
        // match days of every club around today (yesterday, today, tomorrow): that is all co_tag looks at
        let mut spiele: std::collections::HashMap<usize, Vec<u32>> = Default::default();
        let mut nimm = |f: &crate::world::Fixture| if f.day + 1 >= heute && f.day <= heute + 1 { spiele.entry(f.h).or_default().push(f.day); spiele.entry(f.a).or_default().push(f.day); };
        for l in &self.world.leagues { for f in &l.fixtures { nimm(f); } }
        for c in &self.world.cups { for x in &c.fx { nimm(&x.f); } }
        let unter = crate::regeln::f("einheiten", "co.muede_unter");
        let g = |k: &str| crate::regeln::f("vorbereitung", &format!("grundfitness.{k}"));
        let basis: Vec<f32> = crate::mensch::arr("vorbereitung", "grundfitness.basis").iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect();
        let saison = heute >= crate::world::LEAGUE_START;
        let keine = vec![];
        // the rule values once per day, not per player (each lookup walks the JSON)
        let (st, st_prof, st_jahr, st_ab, k_basis, k_gf) = (g(crate::id("start")), g("start_je_prof"), g("start_je_jahr"), g("start_alter_ab"), g("kondition_basis"), g("kondition_je_gf"));
        let gf_lager = g("lager_je_tag");
        let gf_basispunkt = g("je_basispunkt");
        let gf_abbau = g("abbau_tag");
        for c in 0..self.world.clubs.len() {
            if c == self.own || self.world.clubs[c].squad.is_empty() || self.world.beobachtet(c) { continue; }
            let sq = self.world.clubs[c].squad.clone();
            let mude = sq.iter().map(|&p| self.world.players[p].fit).sum::<f32>() / (sq.len() as f32) < unter;
            let mut k = (heute as usize + c) % 4; // the rotation, different from club to club
            let tag = crate::trainingsplan::co_tag(heute, spiele.get(&c).unwrap_or(&keine), mude, &mut k);
            let u = crate::trainingsplan::tageseinheit(&tag);
            let (fit, _, _, _) = crate::game::unit_effect(u);
            let b = basis.get(u as usize).copied().unwrap_or(0.0);
            // the base fitness of the day: endurance work builds it, pre-season as in a camp, a day without slips
            let gf_tag = if !saison { gf_lager } else if b > 0.0 { gf_basispunkt * b } else { -gf_abbau };
            for p in sq {
                let pl = &mut self.world.players[p];
                if pl.inj > 0 || pl.team != c as i32 { continue; }
                if pl.gf <= 0.0 { pl.gf = (st + st_prof * (crate::mensch::cw(pl, crate::mensch::PROF) - 50.0) - st_jahr * (pl.age as f32 - st_ab).max(0.0)).clamp(40.0, 95.0); }
                let d = if gf_tag > 0.0 && pl.gf > 85.0 { gf_tag * 0.5 } else { gf_tag };
                pl.gf = (pl.gf + d).clamp(20.0, 100.0);
                let older = if pl.age >= 31 { 1.15 } else { 1.0 };
                pl.fit = (pl.fit + if fit < 0.0 { fit * older } else { fit }).clamp(20.0, 100.0);
                pl.fit = pl.fit.min(k_basis + k_gf * pl.gf);
            }
        }
    }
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
        for fit in [0.0, 50.0, 85.0, 100.0] { assert_eq!(w.fitness_abzug(fit), FITNESS_WEIGHT * (1.0 - fit / 100.0)); }
        assert_eq!(w.ueberlastung_risiko(p, 30.0), 0.0);
        w.players[p].fit = 90.0;
        w.recover_all();
        assert_eq!(w.players[p].fit, 95.0);
    }
    /// What a player of 80 loses: nothing to see from 90 % on, about 1 at 85, 2 at 80, 4 at 70, and from 50 % down as much as
    /// before (a quarter of the missing share). Falling fitness never helps and no single per cent costs a jump.
    #[test]
    fn fitness_abzug_kurve() {
        let (w, _) = welt(true);
        let ab = |fit: f32| 80.0 * w.fitness_abzug(fit);
        for (fit, soll) in [(100.0, 0.0), (90.0, 0.4), (85.0, 1.0), (80.0, 2.0), (70.0, 4.0), (60.0, 7.0), (50.0, 10.0), (20.0, 16.0)] {
            assert!((ab(fit) - soll).abs() < 0.01, "{fit} %: {} instead of {soll}", ab(fit));
        }
        assert!(99.0 * w.fitness_abzug(90.0) < 0.5, "not even the best shows a point less at 90 %");
        for i in 0..1000 {
            let fit = i as f32 / 10.0;
            let schritt = ab(fit) - ab(fit + 0.1);
            assert!(schritt > 0.0 && schritt < 0.05, "{fit} %: step {schritt}");
            assert!(ab(fit) <= 20.0 * (1.0 - fit / 100.0) + 0.01, "{fit} %: never harder than before");
        }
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
    /// AI clubs train with realistic stamina on (Discord 20.12.: the AI side came into FL27 always fresh): on training
    /// days their players lose fitness like the own squad, the own squad is left to training_day; switched off nothing.
    #[test]
    fn ki_vereine_trainieren() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        for l in c.world.leagues.iter_mut() { l.fixtures.clear(); }
        for cup in c.world.cups.iter_mut() { cup.fx.clear(); }
        let ki = (0..c.world.clubs.len()).find(|&k| k != c.own && !c.world.clubs[k].squad.is_empty()).unwrap();
        let own = c.own as i32;
        let frisch = |c: &mut Career, gf: f32| for p in c.world.players.iter_mut() { p.fit = 100.0; p.inj = 0; if p.team != own { p.gf = gf; } };
        c.set_feature("ausdauer_real", false); // roh
        c.ausdauer_setzen();
        frisch(&mut c, 0.0);
        c.ki_training_tag();
        assert!(c.world.players.iter().all(|p| p.fit == 100.0) && c.world.clubs[ki].squad.iter().all(|&p| c.world.players[p].gf == 0.0), "off: nothing changes");
        c.set_feature("ausdauer_real", true); // roh
        c.ausdauer_setzen();
        let mut gesunken = false;
        for _ in 0..4 {
            frisch(&mut c, 100.0);
            c.ki_training_tag();
            gesunken |= c.world.clubs[ki].squad.iter().any(|&p| c.world.players[p].fit < 100.0);
            assert!(c.world.clubs[c.own].squad.iter().all(|&p| c.world.players[p].fit == 100.0), "own squad: training_day");
            c.world.day += 1;
        }
        assert!(gesunken, "AI players lose fitness in training");
        // base fitness: AI players get one and their condition stays below its cap, like the own squad
        let p = c.world.clubs[ki].squad[0];
        c.world.players[p].gf = 0.0;
        c.ki_training_tag();
        assert!((40.0..=95.5).contains(&c.world.players[p].gf), "start value from age and professionalism");
        c.world.players[p].gf = 50.0;
        c.world.players[p].fit = 100.0;
        c.ki_training_tag();
        for _ in 0..10 { c.world.recover_all(); }
        assert!(c.world.players[p].fit <= 81.0, "capped at 60 + 0.4 × base fitness: {}", c.world.players[p].fit);
        // a match tomorrow: a light day, nobody gets much more tired than on a normal training day
        frisch(&mut c, 100.0);
        let morgen = c.world.day + 1;
        let (h, a) = (ki, (0..c.world.clubs.len()).find(|&k| k != ki && k != c.own && !c.world.clubs[k].squad.is_empty()).unwrap());
        c.world.leagues[0].fixtures.push(crate::world::Fixture { day: morgen, h, a, hg: -1, ag: -1, zeit: 0 });
        c.ki_training_tag();
        assert!(c.world.clubs[ki].squad.iter().all(|&p| c.world.players[p].fit >= 99.0), "day before a match is light");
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
