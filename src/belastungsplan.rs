//! Load plan: the estimated fitness of every player on the next match days, who should have a rest, and the rests the
//! coach (or his assistant's suggestion) has set. On the match day the resting ones are left out of the eleven, their places
//! filled anew; after the match the old eleven is back. Nothing happens without a rest set by the person.
use crate::game::*;
use crate::inhalt::t;
use serde::{Deserialize, Serialize};

fn r(k: &str) -> f32 { crate::regeln::f("belastung", &format!("plan.{k}")) }

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Belastungsplan {
    /// (abs match day, player): he rests that day.
    pub pause: Vec<(u32, usize)>,
    /// Matches the person marked himself, or unmarked.
    pub wichtig: Vec<(u32, bool)>,
    /// (abs match day, the eleven before, the eleven with the rests), until the match is over.
    pub stamm: Option<(u32, Vec<usize>, Vec<usize>)>,
}
pub struct Spieltag { pub abs: u32, pub gegner: usize, pub heim: bool, pub wo: Wo, pub wichtig: bool }

impl Career {
    /// The next own matches (up to `plan.spiele`), today's included.
    pub fn plan_spiele(&self) -> Vec<Spieltag> {
        let jahr = self.abs() - self.world.day;
        let eigen = &self.club();
        self.own_fixtures().into_iter().filter(|(_, f)| f.hg < 0 && f.day >= self.world.day).take(r(crate::id("spiele")) as usize).map(|(wo, f)| {
            let (heim, abs) = (f.h == self.own, jahr + f.day);
            let gegner = if heim { f.a } else { f.h };
            let g = &self.world.clubs[gegner];
            // a derby or an opponent of our own strength counts, until the person says otherwise
            let von_selbst = g.level >= eigen.level - r("gegner_unter") || crate::realdaten::derby(&eigen.name, &g.name).is_some();
            let wichtig = self.belastungsplan.wichtig.iter().find(|x| x.0 == abs).map_or(von_selbst, |x| x.1);
            Spieltag { abs, gegner, heim, wo, wichtig }
        }).collect()
    }
    pub fn pause_am(&self, p: usize, abs: u32) -> bool { self.belastungsplan.pause.contains(&(abs, p)) }
    pub fn pause_setzen(&mut self, p: usize, abs: u32, an: bool) {
        self.belastungsplan.pause.retain(|x| *x != (abs, p));
        if an { self.belastungsplan.pause.push((abs, p)); }
    }
    pub fn spiel_wichtig_setzen(&mut self, abs: u32, an: bool) {
        self.belastungsplan.wichtig.retain(|x| x.0 != abs);
        self.belastungsplan.wichtig.push((abs, an));
    }
    /// The estimated fitness of `p` at kick-off on the days `tage` (abs, in order) when he plays the ones in `spielt` in
    /// full: the rules of the daily recovery, the training week and the tiredness of a match (world.rs, game.rs, ausdauer.rs)
    /// without luck. None while he is injured on that day.
    pub fn fitness_prognose(&self, p: usize, tage: &[u32], spielt: &[bool]) -> Vec<Option<f32>> {
        let w = &self.world;
        let pl = &w.players[p];
        let bl = |k: &str| crate::regeln::f("belastung", &format!("dichte.{k}"));
        let dichte = w.belastung_an(crate::belastung::DICHTE);
        let (mut fit, mut beine, heute) = (pl.fit, pl.profil.beine, self.abs());
        let deckel = self.kondition_max(p).unwrap_or(100.0).min(100.0);
        let (verlust, faktor) = (w.ermuedung(p, 90.0, false), w.erholung_faktor(p));
        let relativ: Vec<u32> = tage.iter().map(|&x| self.world.day + x - heute).collect();
        let extra = match pl.program { 1 => -2.0 / 6.0, 2 => -4.0 / 6.0, _ => 0.0 };
        let mut aus = vec![];
        for d in 0..=tage.last().map_or(0, |&x| x - heute) {
            if let Some(k) = tage.iter().position(|&x| x == heute + d) {
                let da = pl.inj as u32 <= d;
                aus.push(da.then_some(fit));
                if da && spielt.get(k) == Some(&true) { fit = (fit - verlust).max(20.0); beine += 1.0; }
            }
            let tag = self.world.day + d;
            if pl.inj as u32 <= d {
                let u = if self.co_training { crate::trainingsplan::tageseinheit(&crate::trainingsplan::co_tag(tag, &relativ, false, &mut (d as usize))) } else { self.plan[crate::date::weekday(tag)] };
                let e = unit_effect(u).0;
                fit = (fit + if e < 0.0 && pl.age >= 31 { e * 1.15 } else { e } + extra).clamp(20.0, 100.0).min(deckel);
            }
            beine *= bl(crate::id("abklingen"));
            let erholung = if dichte { (1.0 - bl("erholung_je") * crate::belastung::ueber(beine)).max(bl("erholung_mindestens")) } else { 1.0 };
            fit = (fit + crate::world::RECOVERY_PER_DAY * erholung * faktor).min(deckel.max(fit.min(100.0)));
        }
        aus
    }
    /// His fitness on each of the days with the rests as set; `elf`: he belongs to the eleven.
    pub fn plan_fitness(&self, p: usize, spiele: &[Spieltag], elf: bool) -> Vec<Option<f32>> {
        let tage: Vec<u32> = spiele.iter().map(|s| s.abs).collect();
        let spielt: Vec<bool> = spiele.iter().map(|s| elf && !self.pause_am(p, s.abs)).collect();
        self.fitness_prognose(p, &tage, &spielt)
    }
    /// The assistant's rests for the coming matches: whoever would be too tired sits out, and before an important match
    /// already the match before it. The weakest first, a few per match only, and never one who was promised play time.
    pub fn pausen_vorschlag(&self) -> Vec<(u32, usize)> {
        let spiele = self.plan_spiele();
        let tage: Vec<u32> = spiele.iter().map(|s| s.abs).collect();
        let elf: Vec<usize> = self.current_xi().iter().map(|x| x.1).collect();
        let zugesagt = |p: usize| self.co_wort(p, true) || self.mensch.versprechen.iter().any(|v| v.pid == p && v.stand == 0 && matches!(v.art.as_str(), "spielzeit" | "rolle")); // roh
        // enough others for the position: a keeper needs a second one
        let ersatz = |p: usize| { let g = crate::scoutbericht::gruppe(&self.world.players[p].pos); self.squad().iter().any(|&q| !elf.contains(&q) && self.world.players[q].youth == 0 && self.world.verfuegbar(q) && crate::scoutbericht::gruppe(&self.world.players[q].pos) == g) };
        let mut aus: Vec<(u32, usize)> = vec![];
        for (k, s) in spiele.iter().enumerate() {
            let mut muede: Vec<(f32, usize)> = elf.iter().copied().filter(|&p| !zugesagt(p) && ersatz(p)).filter_map(|p| {
                let spielt: Vec<bool> = tage.iter().map(|&x| !aus.contains(&(x, p))).collect();
                let f = self.fitness_prognose(p, &tage, &spielt);
                let jetzt = f[k]?;
                let grenze = if s.wichtig { r("pause_unter_wichtig") } else { r("pause_unter") };
                // the next match is an important one and he would come into it tired
                let davor = !s.wichtig && spiele.get(k + 1).is_some_and(|n| n.wichtig && n.abs <= s.abs + r("davor_tage") as u32) && f[k + 1].is_some_and(|x| x < r("wichtig_ziel"));
                (jetzt < grenze || davor).then_some((jetzt, p))
            }).collect();
            muede.sort_by(|a, b| a.0.total_cmp(&b.0));
            aus.extend(muede.into_iter().take(r("je_spiel") as usize).map(|x| (s.abs, x.1)));
        }
        aus
    }
    /// Takes the suggestion over for the matches shown; returns the number of rests.
    pub fn pausen_uebernehmen(&mut self) -> usize {
        let v = self.pausen_vorschlag();
        let n = v.len();
        self.belastungsplan.pause = v;
        n
    }
    /// Daily: on a match day with rests they are left out of the eleven, and the assistant says who comes in.
    pub fn belastungsplan_tag(&mut self) {
        let heute = self.abs();
        // a match that was called off: the old eleven again
        if self.belastungsplan.stamm.as_ref().is_some_and(|s| s.0 < heute) { self.belastungsplan_zurueck(); }
        self.belastungsplan.pause.retain(|x| x.0 >= heute);
        self.belastungsplan.wichtig.retain(|x| x.0 >= heute);
        if self.fired || self.today_match().is_none() || self.xi.len() != 11 || self.belastungsplan.stamm.is_some() { return; }
        let vorher = self.xi.clone();
        let raus: Vec<usize> = vorher.iter().copied().filter(|&p| p < self.world.players.len() && self.pause_am(p, heute)).collect();
        for &p in &raus { self.co_nimmt_raus(p); }
        let rein: Vec<usize> = self.xi.iter().copied().filter(|p| !vorher.contains(p)).collect();
        let raus: Vec<usize> = raus.into_iter().filter(|p| !self.xi.contains(p)).collect();
        if raus.is_empty() || rein.is_empty() { return; }
        self.belastungsplan.stamm = Some((heute, vorher, self.xi.clone()));
        let namen = |l: &[usize]| l.iter().map(|&p| self.world.players[p].name.clone()).collect::<Vec<_>>().join(", ");
        let (a, b, co) = (namen(&raus), namen(&rein), self.co_name.clone());
        let k = self.vkey("ui.bp.text", &heute.to_string());
        self.msg(1, &co, t("ui.bp.titel"), &crate::tf!(&k, a, b), Action::None);
    }
    /// After the match: the eleven from before, unless the person changed it in between.
    pub(crate) fn belastungsplan_zurueck(&mut self) {
        let Some((_, vorher, mit)) = self.belastungsplan.stamm.take() else { return };
        if self.xi == mit && vorher.iter().all(|&p| self.world.players.get(p).is_some_and(|x| x.team == self.own as i32)) { self.xi = vorher; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.auto_lineup();
        while c.next_match().unwrap().day > c.world.day { c.ultimatum = None; c.end_day().unwrap(); }
        c
    }
    /// The estimate against what the days really bring.
    #[test]
    fn prognose_trifft_die_wirklichkeit() {
        let mut c = karriere();
        let tage: Vec<u32> = c.plan_spiele().iter().map(|s| s.abs).take(3).collect();
        assert_eq!(tage.len(), 3);
        let elf: Vec<usize> = c.xi.clone();
        for &p in &elf { c.world.players[p].fit = 85.0; }
        let soll: Vec<Vec<Option<f32>>> = elf.iter().map(|&p| c.fitness_prognose(p, &tage, &[false; 3])).collect();
        let mit: Vec<Option<f32>> = c.fitness_prognose(elf[5], &tage, &[true; 3]);
        assert!(mit[1].unwrap() <= soll[5][1].unwrap(), "a match costs fitness");
        let (mut ab, mut n) = (0.0f32, 0);
        // nobody of them plays: only recovery and training
        for k in 1..3 {
            while c.abs() < tage[k] { c.ultimatum = None; let i = c.today_match(); if let Some((wo, i)) = i { if let Wo::Liga(l) = wo { let f = &mut c.world.leagues[l].fixtures[i]; (f.hg, f.ag) = (0, 0); } else { break; } } c.end_day().unwrap(); }
            for (j, &p) in elf.iter().enumerate() { let pl = &c.world.players[p]; if pl.inj == 0 { if let Some(s) = soll[j][k] { ab += (pl.fit - s).abs(); n += 1; } } }
        }
        assert!(n > 10 && ab / (n as f32) < 4.0, "off by {} on average ({n})", ab / n as f32);
    }
    #[test]
    fn pause_gilt_am_spieltag_und_danach_ist_die_elf_zurueck() {
        let mut c = karriere();
        let vorher = c.xi.clone();
        let p = vorher[5];
        let heute = c.abs();
        c.pause_setzen(p, heute, true);
        c.belastungsplan_tag();
        assert!(!c.xi.contains(&p) && c.xi.len() == 11);
        assert_eq!(c.xi.iter().filter(|x| vorher.contains(x)).count(), 10, "only his place changes");
        c.belastungsplan_tag();
        let m = c.prepare_match(None);
        assert!(!m.minutes.iter().any(|x| x.0 == p && x.1 >= 60));
        c.apply_own_match(m);
        assert_eq!(c.xi, vorher, "back to the eleven from before");
        // the line-up handed over: the assistant keeps to the rest as well
        c.co_lineup = true;
        c.pause_setzen(p, heute, true);
        c.auto_lineup();
        assert!(!c.xi.contains(&p));
        // an older save without the plan
        let alt: Belastungsplan = serde_json::from_str("{}").unwrap();
        assert!(alt.pause.is_empty() && alt.stamm.is_none());
    }
    #[test]
    fn vorschlag_schont_die_mueden() {
        let mut c = karriere();
        let spiele = c.plan_spiele();
        for s in &spiele { c.spiel_wichtig_setzen(s.abs, false); }
        for p in c.squad() { let pl = &mut c.world.players[p]; (pl.fit, pl.inj, pl.gf) = (100.0, 0, 95.0); pl.profil.beine = 0.0; }
        assert!(!c.pausen_vorschlag().iter().any(|x| x.0 == spiele[0].abs), "everyone fresh");
        let m = c.xi[6];
        c.world.players[m].fit = 40.0;
        assert!(c.pausen_vorschlag().contains(&(spiele[0].abs, m)));
        c.versprechen_geben(m, "spielzeit");
        assert!(!c.pausen_vorschlag().iter().any(|x| x.1 == m), "play time was promised to him");
        c.mensch.versprechen.clear();
        // the assistant gave his word when the line-up was handed over; a rest the coach sets himself still counts
        c.co_lineup = true;
        c.mensch.co_sperre.push((c.wort_key(m, true), c.abs() + 7));
        assert!(!c.pausen_vorschlag().iter().any(|x| x.1 == m), "the assistant's word");
        c.pause_setzen(m, c.abs(), true);
        assert_eq!(c.co_zuschlag(m), Some(-30.0));
        (c.co_lineup, c.belastungsplan.pause) = (false, vec![]);
        c.mensch.co_sperre.clear();
        assert!(c.pausen_uebernehmen() > 0 && c.pause_am(m, spiele[0].abs));
        for &p in &c.xi.clone() { c.world.players[p].fit = 40.0; }
        let v = c.pausen_vorschlag();
        assert!(v.iter().filter(|x| x.0 == spiele[0].abs).count() <= r("je_spiel") as usize);
    }
}
