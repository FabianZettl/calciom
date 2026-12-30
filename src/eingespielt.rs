//! Playing together (Fabian 25.12.): two neighbours on the pitch who never played side by side are a little weaker until
//! they know each other. Only where one of the two is new at the club or up from the academy: men who have been there for
//! long know each other, whatever the count says. The own club counts the real minutes of every pair, all other clubs are
//! estimated from the day the later one came. The strength in CalcioM's own match simulation, the numbers of the line-up page and the abilities
//! written for today's match in FL27 change (`fl27_abzuege`), never Player.ovr or Player.attrs. Also the cohesion per formation (`Club::fam` is always the current
//! formation's, the others wait here). Switch "eingespielt"; numbers in eingespielt.toml.
use crate::game::{abs_day, Career};
use crate::realdaten::Station;
use crate::world::{MatchResult, Player, World, LEAGUE_END, LEAGUE_START};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

struct Zahlen { spiele: f32, malus: [f32; 10], hoechstens: f32, rot_bis: f32, zm_abstand: f32, testspiel: f32, tage: f32, verein: f32, linien: usize, neu_anteil: f32, unten: f32, woche: f32 }
fn z() -> &'static Zahlen {
    static Z: std::sync::OnceLock<Zahlen> = std::sync::OnceLock::new();
    Z.get_or_init(|| {
        let f = |k: &str| crate::regeln::f("eingespielt", k);
        let p = |k: &str| f(&format!("paar.{k}"));
        Zahlen { spiele: p(crate::id("spiele")), malus: [crate::id("iv"), "tw_iv", "iv_av", crate::id("zm"), crate::id("fluegel"), crate::id("sturm"), "sechser_iv", "zehner_sturm", "zm_zehner", "fluegel_sturm"].map(p), hoechstens: p(crate::id("hoechstens")), rot_bis: p("rot_bis"), zm_abstand: p("zm_abstand"), testspiel: p(crate::id("testspiel")), tage: p("tage_je_spiel"), verein: p("tage_im_verein"), linien: p("linien_je_spieler") as usize,
            neu_anteil: f("formation.neu_anteil"), unten: f("formation.unten"), woche: f("formation.woche") }
    })
}

/// Saved in the world. Everything but `aus` belongs to the club in `seit` and starts again at a new one.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Eingespielt {
    /// The switch is off.
    #[serde(default)] pub aus: bool,
    /// The coach's club and the day its matches began to count; time together before that day is estimated.
    #[serde(default)] pub seit: Option<(usize, u32)>,
    /// Matches together since then (90 minutes = 1): both player ids in one key, the lower one first.
    #[serde(default)] pub spiele: BTreeMap<u64, f32>,
    /// Up from an academy, at any club: player id → day he came up.
    #[serde(default)] pub ab: BTreeMap<u32, u32>,
    /// The day of a live start: who came up to then is part of the team already (the real season was running).
    #[serde(default)] pub vorher: u32,
    /// Cohesion of the formations not in use now.
    #[serde(default)] pub formationen: BTreeMap<usize, f32>,
    /// Slots and spots of the club in `seit`, set before its matches; every other club plays formation 0.
    #[serde(skip)] pub lage: Option<Lage>,
}
pub type Lage = ([&'static str; 11], [(f32, f32); 11]);
/// Two slots that work together, and the kind (index in Zahlen::malus).
pub type Paar = (usize, usize, usize);
/// A pair of the own eleven that does not know each other yet: matches together, how far they are (in matches, with the
/// time at the club), points off each, and whether the board has room for their line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Duo { pub i: usize, pub j: usize, pub spiele: f32, pub stand: f32, pub malus: f32, pub linie: bool }
impl Duo {
    /// Hardly ever played together (red), else getting used to each other (orange).
    pub fn rot(&self) -> bool { self.stand <= z().rot_bis }
    pub fn fehlt(&self) -> f32 { (z().spiele - self.stand).ceil().max(1.0) }
}

fn schluessel(a: u32, b: u32) -> u64 { (a.min(b) as u64) << 32 | a.max(b) as u64 }
/// Days of the season's matches up to an absolute day.
fn spieltage(abs: u32) -> u32 { let (s, d) = (abs / crate::date::SEASON_DAYS, abs % crate::date::SEASON_DAYS); s * (LEAGUE_END - LEAGUE_START) + d.clamp(LEAGUE_START, LEAGUE_END) - LEAGUE_START }

/// The stations can be his: the packs know some made-up players by the number of another man, whose career began when he was a child.
fn glaubhaft(st: &[Station], alter: i32) -> bool { st.iter().map(|s| s.von as i32).min().is_some_and(|v| crate::date::START_YEAR - v <= alter - 14) }
/// His real career ends elsewhere in the summer the game begins: a new signing. A station still open, or one at this
/// club or its second team, says he has been here. A shared word in the names is enough: they are spelled differently
/// (Celta, Celta de Vigo), and in doubt he is settled.
fn sommerneu(st: &[Station], club: &str, alter: u8) -> bool {
    st.iter().all(|s| s.bis.is_some()) && st.iter().any(|s| !s.leihe && s.bis == Some(crate::date::START_YEAR as u32)) && glaubhaft(st, alter as i32)
        && { let n = crate::spielerwerte::vereinswoerter(club); st.iter().all(|s| n.is_disjoint(&crate::spielerwerte::vereinswoerter(&s.verein))) }
}
/// At least one season at the same club at the same time.
fn gleicher_verein(a: &[Station], b: &[Station]) -> bool {
    let bis = |s: &Station| s.bis.unwrap_or(crate::date::START_YEAR as u32);
    a.iter().any(|s| b.iter().any(|t| s.von.max(t.von) < bis(s).min(bis(t)) && crate::trainerbank::norm(&s.verein) == crate::trainerbank::norm(&t.verein)))
}

/// The neighbours who really work together, from the roles and spots (so back three, back five and freely moved players
/// come out right by themselves).
pub fn paare((slots, spots): &Lage) -> Vec<Paar> {
    let x = |i: usize| spots[i].0;
    let alle = |namen: &[&str]| { let mut v: Vec<usize> = (0..11).filter(|&i| namen.contains(&slots[i])).collect(); v.sort_by(|a, b| x(*a).total_cmp(&x(*b))); v };
    let (iv, av, zm, st) = (alle(&["CB"]), alle(&["LB", "RB"]), alle(&["DMF", "CMF", "AMF"]), alle(&["CF", "SS"])); // roh
    let mut v: Vec<Paar> = iv.windows(2).map(|w| (w[0], w[1], 0)).collect();
    v.extend(iv.iter().map(|&i| (0, i, 1)));
    let weit = |i: usize, j: usize| (x(i) - x(j)).hypot(spots[i].1 - spots[j].1);
    let nah = |i: usize| iv.iter().copied().min_by(|a, b| (x(*a) - x(i)).abs().total_cmp(&(x(*b) - x(i)).abs()));
    v.extend(av.iter().filter_map(|&i| Some((nah(i)?, i, 2))));
    for (k, &i) in zm.iter().enumerate() { for &j in &zm[k + 1..] {
        if weit(i, j) <= z().zm_abstand { v.push((i, j, if (slots[i] == "AMF") != (slots[j] == "AMF") { 8 } else { 3 })); } // roh
    } }
    // the wide man has the full-back of his side, or in a back three the outer centre-back
    for i in alle(&["LMF", "RMF", "LWF", "RWF"]) { // roh
        if let Some(&a) = av.iter().find(|&&a| (x(a) < 0.5) == (x(i) < 0.5)) { v.push((a, i, 4)); }
        else if let Some(a) = nah(i).filter(|_| slots[i].ends_with("MF")) { v.push((a, i, 2)); } // roh
    }
    v.extend(st.windows(2).map(|w| (w[0], w[1], 5)));
    // up and down the middle: the holding man and the centre-backs behind him, the ten and the strikers, winger and striker
    for i in alle(&["DMF"]) { v.extend(iv.iter().filter(|&&j| (x(i) - x(j)).abs() < 0.19 && weit(i, j) < 0.35).map(|&j| (j, i, 6))); } // roh
    for i in alle(&["AMF"]) { v.extend(st.iter().filter(|&&j| weit(i, j) < 0.35).map(|&j| (i, j, 7))); } // roh
    for i in alle(&["LWF", "RWF"]) { v.extend(st.iter().min_by(|a, b| weit(i, **a).total_cmp(&weit(i, **b))).filter(|&&j| weit(i, j) < 0.45).map(|&j| (i, j, 9))); } // roh
    // neighbours only: no pair with a third man standing between them
    let dazwischen = |a: usize, b: usize| {
        let ((ax, ay), (bx, by)) = (spots[a], spots[b]);
        let l = weit(a, b).max(1e-3);
        (0..11).filter(|&k| k != a && k != b).any(|k| { let (dx, dy) = (spots[k].0 - ax, spots[k].1 - ay); let t = (dx * (bx - ax) + dy * (by - ay)) / (l * l); (0.1..0.9).contains(&t) && ((dx * (by - ay) - dy * (bx - ax)) / l).abs() < 0.05 })
    };
    v.retain(|p| !dazwischen(p.0, p.1));
    v
}

impl World {
    /// The day he came to his club or up from the academy; None: he has been there for long. What is not known counts as long.
    fn neu_seit(&self, x: &Player) -> Option<u32> {
        let e = &self.eingespielt;
        let club = |c: i32| self.clubs.get(c as usize).map_or("", |c| c.name.as_str());
        let kam = match &x.leihe {
            Some(l) if l.von as i32 != x.team && l.beginn > 0 => Some(l.beginn),
            // back from a loan: the day he first came counts
            None if x.profil.daheim.is_some_and(|d| d.0 as i32 == x.team) => x.profil.daheim.map(|d| d.1).filter(|&d| d > e.vorher),
            // here from the start of the career: new only if his real career says that he changed clubs that summer
            _ if x.joined == 0 => (self.season == 0 && x.db && x.youth == 0 && x.team >= 0 && crate::realdaten::spieler(x.id).is_some_and(|s| sommerneu(&s.stationen, club(x.team), x.age))).then_some(0),
            _ if x.joined <= e.vorher => None,
            // played for this club in an earlier season
            _ => Some(x.joined).filter(|&j| x.team < 0 || !x.profil.laufbahn.iter().any(|l| l.0 < j / crate::date::SEASON_DAYS && l.1 == club(x.team))),
        };
        kam.max(e.ab.get(&x.id).copied())
    }
    /// How far the two are, in matches: what they played together or, slower, the time both have been at the club.
    pub fn vertraut(&self, p: usize, q: usize) -> f32 {
        let (a, b) = (&self.players[p], &self.players[q]);
        let Some(von) = self.neu_seit(a).max(self.neu_seit(b)) else { return z().spiele };
        let zeit = z().spiele * abs_day(self.season, self.day).saturating_sub(von) as f32 / z().verein;
        let v = self.spiele_zusammen(p, q).max(zeit).min(z().spiele);
        if v < z().spiele && self.frueher_zusammen(a, b) { z().spiele } else { v }
    }
    /// A season at the same club before, by the seasons of this career or their real careers.
    fn frueher_zusammen(&self, a: &Player, b: &Player) -> bool {
        a.profil.laufbahn.iter().any(|x| b.profil.laufbahn.iter().any(|y| x.0 == y.0 && x.1 == y.1))
            || a.db && b.db && match (crate::realdaten::spieler(a.id), crate::realdaten::spieler(b.id)) {
                (Some(s), Some(t)) => { let g = |x: &Player| x.age as i32 - self.season as i32; glaubhaft(&s.stationen, g(a)) && glaubhaft(&t.stationen, g(b)) && gleicher_verein(&s.stationen, &t.stationen) }
                _ => false,
            }
    }
    /// Matches the two have played together for the club they are at, counted from the day the later one came.
    pub fn spiele_zusammen(&self, p: usize, q: usize) -> f32 {
        let (a, b, e) = (&self.players[p], &self.players[q], &self.eingespielt);
        let eigen = e.seit.filter(|s| s.0 as i32 == a.team);
        let von = self.neu_seit(a).max(self.neu_seit(b)).unwrap_or(0);
        let bis = eigen.map_or(abs_day(self.season, self.day), |s| s.1);
        spieltage(bis).saturating_sub(spieltage(von)) as f32 / z().tage + if eigen.is_some() { e.spiele.get(&schluessel(a.id, b.id)).copied().unwrap_or(0.0) } else { 0.0 }
    }
    fn paar_malus(&self, art: usize, p: usize, q: usize) -> f32 { z().malus[art] * (1.0 - self.vertraut(p, q) / z().spiele).max(0.0) }
    /// The points the player on slot `i` of `elf` loses because of his neighbours.
    pub fn duo_abzug(&self, paare: &[Paar], elf: &[Option<usize>], i: usize) -> f32 {
        if self.eingespielt.aus { return 0.0; }
        paare.iter().filter(|p| p.0 == i || p.1 == i).filter_map(|p| Some(self.paar_malus(p.2, (*elf.get(p.0)?)?, (*elf.get(p.1)?)?))).sum::<f32>().min(z().hoechstens)
    }
    pub fn duo_lage(&self, club: usize) -> Lage {
        self.eingespielt.lage.filter(|_| self.eingespielt.seit.is_some_and(|s| s.0 == club)).unwrap_or_else(|| (crate::world::formation_slots(0), crate::world::formation_spots(0)))
    }
    /// What the new pairs cost the strength of the whole eleven (the men on slots 0..11, None: sent off).
    pub fn duo_schnitt(&self, club: usize, elf: &[Option<usize>]) -> f32 {
        if self.eingespielt.aus || elf.len() != 11 { return 0.0; }
        let p = paare(&self.duo_lage(club));
        (0..11).map(|i| self.duo_abzug(&p, elf, i)).sum::<f32>() / 11.0
    }
    /// The same for a line-up of `lineup`; one with an empty slot is not judged.
    pub fn duo_elf(&self, club: usize, xi: &[(String, usize, f32)]) -> f32 { self.duo_schnitt(club, &xi.iter().map(|x| Some(x.1)).collect::<Vec<_>>()) }
}

impl Career {
    /// Keep the switch and the club of the count current; a new club starts from nothing.
    pub fn eingespielt_stand(&mut self) {
        let (own, abs, aus) = (self.own, self.abs(), !self.feature("eingespielt")); // roh
        let e = &mut self.world.eingespielt;
        if e.seit.is_none_or(|s| s.0 != own) { *e = Eingespielt { seit: Some((own, abs)), ab: std::mem::take(&mut e.ab), vorher: e.vorher, ..Default::default() }; }
        e.aus = aus;
        self.world.spieltiefe_aus = !self.feature("spieltiefe"); // roh
        self.world.ki_ziel_aus = !self.feature("ki_saisonziel"); // roh
        self.world.ki_rotation_aus = !self.feature("ki_rotation"); // roh
    }
    /// Before an own match: the simulation judges the pairs of the tactics board.
    pub fn eingespielt_vor_spiel(&mut self) {
        self.eingespielt_stand();
        self.world.eingespielt.lage = Some((self.eigene_slots(), self.eigene_spots()));
    }
    fn zusammen_dazu(&mut self, p: usize, q: usize, spiele: f32) {
        let k = schluessel(self.world.players[p].id, self.world.players[q].id);
        if p != q && spiele > 0.0 { *self.world.eingespielt.spiele.entry(k).or_insert(0.0) += spiele; }
    }
    /// After an own match, simulated or from FL27: every pair's minutes on the pitch together.
    pub fn eingespielt_merken(&mut self, res: &MatchResult, freundschaft: bool) {
        self.eingespielt_stand();
        // from which minute to which each was on: starters from 0, the others to the end
        let von_bis: Vec<(usize, f32, f32)> = res.minutes.iter().filter(|m| self.world.players[m.0].team == self.own as i32).map(|&(p, m)| {
            let m = (m as f32).min(90.0);
            if res.events.iter().any(|e| e.kind == 5 && e.pid2 == Some(p)) { (p, 90.0 - m, 90.0) } else { (p, 0.0, m) }
        }).collect();
        let g = if freundschaft { z().testspiel } else { 1.0 };
        for (k, a) in von_bis.iter().enumerate() { for b in &von_bis[k + 1..] { self.zusammen_dazu(a.0, b.0, (a.2.min(b.2) - a.1.max(b.1)) / 90.0 * g); } }
        let abs = self.abs();
        // whoever left for good is forgotten
        let ids: std::collections::HashSet<u32> = (0..self.world.players.len()).filter(|&p| self.gehoert_uns(p)).map(|p| self.world.players[p].id).collect();
        let e = &mut self.world.eingespielt;
        e.spiele.retain(|k, _| ids.contains(&((k >> 32) as u32)) && ids.contains(&(*k as u32)));
        // after so long everybody is settled
        e.ab.retain(|_, d| abs < *d + z().verein as u32);
    }
    /// A friendly of the preparation: those of `elf` were on together for `minuten`.
    pub fn eingespielt_test(&mut self, elf: &[usize], minuten: f32) {
        self.eingespielt_stand();
        for (k, &p) in elf.iter().enumerate() { for &q in &elf[k + 1..] { self.zusammen_dazu(p, q, minuten / 90.0 * z().testspiel); } }
    }
    /// Up from the academy: he has not played with any of them yet.
    pub fn eingespielt_hochgezogen(&mut self, p: usize) {
        self.eingespielt_stand();
        let (id, abs) = (self.world.players[p].id, self.abs());
        self.world.eingespielt.ab.insert(id, abs);
    }
    /// The pairs of the eleven on the tactics board that do not know each other yet, and every player's points off.
    pub fn duos(&self, xi: &[(String, usize, f32)]) -> (Vec<Duo>, [f32; 11]) {
        if self.world.eingespielt.aus || xi.len() != 11 { return (vec![], [0.0; 11]); }
        let p = paare(&(self.eigene_slots(), self.eigene_spots()));
        let elf: Vec<Option<usize>> = xi.iter().map(|x| Some(x.1)).collect();
        let mut v: Vec<Duo> = p.iter().map(|&(i, j, art)| { let (a, b) = (xi[i].1, xi[j].1); Duo { i, j, spiele: self.world.spiele_zusammen(a, b), stand: self.world.vertraut(a, b), malus: self.world.paar_malus(art, a, b), linie: true } }).filter(|d| d.malus > 0.0).collect();
        // the lines that cost most first; the rest stands in the player's tooltip only
        v.sort_by(|a, b| b.malus.total_cmp(&a.malus));
        let mut n = [0; 11];
        for d in &mut v { d.linie = n[d.i].max(n[d.j]) < z().linien; if d.linie { n[d.i] += 1; n[d.j] += 1; } }
        (v, std::array::from_fn(|i| self.world.duo_abzug(&p, &elf, i)))
    }
    /// Today's match in FL27: who of the two elevens is written weaker, or stronger against his old club (< 0; exverein.rs):
    /// slot, player, points off. Empty on every other day, so the next write brings back the true values.
    pub fn fl27_abzuege(&self) -> Vec<(String, usize, f32)> {
        if self.world.eingespielt.aus && !self.feature("exverein") { return vec![]; } // roh
        let Some(f) = self.sandbox_aktiv.or_else(|| self.today_match()).map(|t| self.fixture(t)) else { return vec![] };
        let mut v = vec![];
        for club in [f.h, f.a] {
            let xi = if club == self.own { self.current_xi() } else { self.gegner_elf(club) };
            if xi.len() != 11 { continue; }
            let lage = if club == self.own { (self.eigene_slots(), self.eigene_spots()) } else { self.gegner_lage(club) };
            let (p, elf) = (paare(&lage), xi.iter().map(|x| Some(x.1)).collect::<Vec<_>>());
            v.extend(xi.into_iter().enumerate().map(|(i, (slot, q, _))| (slot, q, self.world.duo_abzug(&p, &elf, i) - self.exverein(q, if club == f.h { f.a } else { f.h }, club == f.a))).filter(|x| x.2 != 0.0));
        }
        v
    }
    /// The mean of those points over the own eleven.
    pub fn duos_schnitt(&self, xi: &[(String, usize, f32)]) -> f32 { self.duos(xi).1.iter().sum::<f32>() / 11.0 }

    /// Change the formation. Each keeps its own cohesion: a new one starts lower, a known one comes back as it is.
    /// `pauschal`: what the change costs with the switch off.
    pub fn formation_wechseln(&mut self, f: usize, pauschal: f32) {
        let alt = std::mem::replace(&mut self.formation, f);
        if alt == f { return; }
        self.eingespielt_stand();
        let fam = self.world.clubs[self.own].fam;
        let e = &mut self.world.eingespielt;
        self.world.clubs[self.own].fam = if e.aus { (fam - pauschal).max(0.0) } else {
            e.formationen.insert(alt, fam);
            let neu = (fam * z().neu_anteil).max(z().unten.min(fam));
            e.formationen.remove(&f).map_or(neu, |x| x.max(neu))
        };
    }
    /// Weekly: formations not in use fade slowly; after the summer break they fall like the current one (`faktor`).
    pub fn formationen_verblassen(&mut self, faktor: Option<f32>) {
        for x in self.world.eingespielt.formationen.values_mut() { *x = faktor.map_or(*x - z().woche, |f| *x * f).max(z().unten.min(*x)); }
    }
}

/// The abilities to write for a player of today's eleven: with the form bonus as always, then lowered (`ab` < 0: raised) until FL27's own
/// calculation on his slot shows what his card shows (its number less `ab`, rounded the same way).
pub fn attrs_fuer_fl27(p: &crate::world::Player, slot: &str, ab: f32) -> Vec<f32> {
    let form = crate::world::attrs_mit_zuschlag(p);
    let wert = |a: &[f32]| crate::wertung::fl27_mit(p, a, slot);
    let (Some(jetzt), pos) = (wert(&form), crate::pesdb::pos_index(slot)) else { return form };
    let ziel = (jetzt - ab).round_ties_even();
    if jetzt == ziel || (ziel < jetzt) != (ab > 0.0) { return form; }
    let s = -ab.signum();
    // FL27 counts whole abilities: move them in small steps and one after the other, or several fall at once and the
    // number a point too far. One alone can still move it by two (its share of the rounded average): then the nearer one
    let mut a = form.clone();
    for k in 1..=80 {
        let mut neu = form.clone();
        crate::pesdb::shift(&mut neu, pos, s * 0.1 * k as f32);
        for (x, n) in neu.into_iter().enumerate().filter(|(x, n)| n.round() != form[*x].round()) {
            let alt = std::mem::replace(&mut a[x], n);
            let Some(w) = wert(&a).filter(|&w| (w - ziel) * s >= 0.0) else { continue };
            let mut davor = a.clone();
            davor[x] = alt;
            if w == ziel { return a; }
            // another ability instead of this one may hit the number
            for j in 0..a.len() {
                let mut b = davor.clone();
                b[j] = (b[j].round() + s).clamp(40.0, 99.0);
                if wert(&b) == Some(ziel) { return b; }
            }
            return if wert(&davor).is_some_and(|v| (v - (jetzt - ab)).abs() <= (jetzt - ab - w).abs()) { davor } else { a };
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{formation_slots, formation_spots, FORMATIONS};
    fn karriere() -> Career { let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); c.auto_lineup(); c }
    /// Slots of the two centre-backs in 4-3-3.
    const IV: (usize, usize) = (2, 3);
    fn zugang(c: &mut Career, i: usize) -> usize { let p = c.current_xi()[i].1; c.world.players[p].joined = c.abs(); p }

    #[test]
    fn start_ohne_linien_und_neues_duo() {
        let mut c = karriere();
        c.world.day = 60;
        let vorher = c.team_strength();
        assert!(c.duos(&c.current_xi()).0.is_empty(), "a new career knows itself");
        c.eingespielt_stand();
        zugang(&mut c, IV.0);
        let xi = c.current_xi();
        let (d, ab) = c.duos(&xi);
        let iv = d.iter().find(|d| (d.i, d.j) == IV || (d.j, d.i) == IV).expect("a new pair of centre-backs");
        assert_eq!((iv.spiele, iv.malus, iv.rot()), (0.0, 3.0, true));
        assert_eq!((ab[IV.0], ab[IV.1]), (3.0, 3.0), "at most three a player, whatever else is new");
        assert_eq!((ab[4], ab[0], ab[9]), (0.0, 1.5, 0.0), "his own neighbours only");
        assert!((vorher - c.team_strength() - ab.iter().sum::<f32>() / 11.0).abs() < 1e-3);
        // the strength the match is drawn with is the same number; ovr stays
        c.eingespielt_vor_spiel();
        assert!((c.world.duo_elf(c.own, &xi) - ab.iter().sum::<f32>() / 11.0).abs() < 1e-5);
        // off: exactly as before
        c.set_feature("eingespielt", false);
        assert_eq!(c.team_strength(), vorher);
        assert!(c.duos(&xi).0.is_empty() && c.world.duo_elf(c.own, &xi) == 0.0);
    }
    /// The points fall evenly with the minutes together; a friendly counts half, a substitute only his minutes.
    #[test]
    fn spielt_sich_ein() {
        let mut c = karriere();
        c.world.day = 60;
        c.eingespielt_stand();
        let p = zugang(&mut c, IV.0);
        let xi = c.current_xi();
        let q = xi[IV.1].1;
        let elf: Vec<usize> = xi.iter().map(|x| x.1).collect();
        let bank = c.squad().into_iter().find(|p| !elf.contains(p)).unwrap();
        let mut res = MatchResult { h: c.own, a: 0, minutes: elf.iter().map(|&p| (p, 90)).collect(), ..Default::default() };
        res.minutes[9].1 = 60;
        res.minutes.push((bank, 30));
        res.events.push(crate::world::MatchEvent { min: 60, side: 0, kind: 5, pid: elf[9], pid2: Some(bank) });
        c.eingespielt_merken(&res, false);
        assert_eq!(c.world.spiele_zusammen(p, q), 1.0);
        let k = |a: usize, b: usize| c.world.eingespielt.spiele.get(&schluessel(c.world.players[a].id, c.world.players[b].id)).copied().unwrap_or(0.0);
        assert!((k(p, bank) - 1.0 / 3.0).abs() < 1e-5 && k(elf[9], bank) == 0.0, "never on together");
        c.eingespielt_merken(&res, true);
        c.eingespielt_test(&elf, 90.0);
        assert_eq!(c.world.spiele_zusammen(p, q), 2.0);
        let d = |c: &Career| c.duos(&c.current_xi()).0.into_iter().find(|d| (d.i, d.j) == IV || (d.j, d.i) == IV);
        let zwei = d(&c).unwrap();
        assert!((zwei.malus - 2.0).abs() < 1e-5 && !zwei.rot() && zwei.fehlt() == 4.0, "{zwei:?}");
        for _ in 0..4 { c.eingespielt_merken(&res, false); }
        assert!(d(&c).is_none(), "six matches: they know each other");
        // sold: forgotten
        c.world.players[p].team = 0;
        c.eingespielt_merken(&MatchResult::default(), false);
        let id = c.world.players[p].id;
        assert!(!c.world.eingespielt.spiele.keys().any(|k| (k >> 32) as u32 == id || *k as u32 == id));
    }
    /// A save from before: no lines for those who have been here a while, and the count goes on from today.
    #[test]
    fn alter_spielstand_und_andere_vereine() {
        let mut c = karriere();
        c.world.day = 120;
        let xi = c.current_xi();
        let (p, q) = (xi[IV.0].1, xi[IV.1].1);
        c.world.players[p].joined = c.abs() - 90;
        let mut v = serde_json::to_value(&c).unwrap();
        v["world"].as_object_mut().unwrap().remove("eingespielt").expect("saved");
        let mut c: Career = serde_json::from_value(v).unwrap();
        assert!(c.duos(&c.current_xi()).0.is_empty());
        c.eingespielt_stand();
        c.world.day += 30;
        assert!(c.duos(&c.current_xi()).0.is_empty());
        c.world.players[p].joined = c.abs() - 7;
        assert_eq!(c.world.spiele_zusammen(p, q), 0.0, "came after the count began: only real minutes");
        // another club: by the date, nothing to count
        let fremd = c.world.lineup(0, 0, &[]).0;
        let (a, b) = (fremd[IV.0].1, fremd[IV.1].1);
        c.world.players[a].joined = c.abs() - 21;
        assert_eq!(c.world.spiele_zusammen(a, b), 3.0);
        assert!(c.world.duo_elf(0, &fremd) > 0.0);
        c.world.players[a].joined = c.abs() - 60;
        assert_eq!(c.world.duo_elf(0, &fremd), 0.0);
        // and the save with it comes back the same
        c.eingespielt_test(&[p, q], 90.0);
        let d: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(d.world.eingespielt.spiele, c.world.eingespielt.spiele);
        // up from the academy: new to all
        c.eingespielt_hochgezogen(q);
        c.world.players[p].joined = 0;
        assert_eq!(c.world.spiele_zusammen(p, q), 0.5);
    }
    fn station(verein: &str, von: u32, bis: Option<u32>, leihe: bool) -> Station { Station { verein: verein.into(), von, bis, leihe, ..Default::default() } }
    /// Fabian 25.12.: two who have been here for long fit, even when they hardly ever played together.
    #[test]
    fn nur_neue_und_jugend() {
        let mut c = karriere();
        c.world.season = 2;
        c.world.day = 60;
        c.eingespielt_stand();
        let abs = c.abs();
        let xi = c.current_xi();
        let (p, q) = (xi[IV.0].1, xi[IV.1].1);
        let voll = z().spiele;
        // came long ago, never a match together
        c.world.players[p].joined = abs - 400;
        c.world.eingespielt.seit = Some((c.own, abs - 500));
        assert_eq!((c.world.spiele_zusammen(p, q), c.world.vertraut(p, q)), (0.0, voll));
        assert!(c.duos(&xi).0.is_empty());
        // a new signing starts at nothing; half a season on the bench brings him half the way
        c.world.players[p].joined = abs;
        assert_eq!(c.world.vertraut(p, q), 0.0);
        c.world.players[p].joined = abs - 182;
        assert!((c.world.vertraut(p, q) - voll * 182.0 / 365.0).abs() < 1e-4);
        // up from the academy, though his id was here all the time
        c.world.players[p].joined = 0;
        assert_eq!(c.world.vertraut(p, q), voll);
        c.eingespielt_hochgezogen(p);
        assert_eq!(c.world.vertraut(p, q), 0.0);
        c.world.eingespielt.ab.clear();
        // a season together somewhere else counts
        c.world.players[p].joined = abs;
        for x in [p, q] { c.world.players[x].profil.laufbahn = vec![(0, "Elsewhere".into(), 20, 0, 7.0)]; }
        assert_eq!(c.world.vertraut(p, q), voll);
        c.world.players[q].profil.laufbahn[0].0 = 1;
        assert_eq!(c.world.vertraut(p, q), 0.0, "not in the same season");
        // here before: no new man
        let verein = c.club().name.clone();
        c.world.players[p].profil.laufbahn = vec![(0, verein, 20, 0, 7.0)];
        assert_eq!(c.world.vertraut(p, q), voll);
        // a live start: who came before it is part of the team
        c.world.players[p].profil.laufbahn.clear();
        c.world.eingespielt.vorher = abs;
        assert_eq!(c.world.vertraut(p, q), voll);
    }
    #[test]
    fn leihe_hin_und_zurueck() {
        let mut c = karriere();
        c.world.season = 1;
        c.world.day = 60;
        let (heim, partner) = (0, 1);
        let elf = |c: &Career, k: usize| c.world.lineup(k, 0, &[]).0;
        let (p, da, dort) = (elf(&c, heim)[IV.0].1, elf(&c, heim)[IV.1].1, elf(&c, partner)[IV.1].1);
        c.world.an_partner(p, heim, partner, true);
        assert_eq!(c.world.vertraut(p, dort), 0.0, "on loan: new there");
        c.world.day += 30;
        c.world.umziehen(p, partner, heim);
        c.world.players[p].leihe = None;
        assert_eq!(c.world.vertraut(p, da), z().spiele, "back: he was here all along");
    }
    #[test]
    fn echte_laufbahn_sagt_wer_neu_ist() {
        let neu = [station("Eintracht Frankfurt", 2024, Some(2026), false), station("1. FC Nürnberg", 2022, Some(2024), false)];
        assert!(sommerneu(&neu, "Bayern München", 23));
        assert!(!sommerneu(&neu, "Eintracht Frankfurt", 23), "the world has him where he was");
        assert!(!sommerneu(&[station("Celta", 2020, Some(2026), false)], "Celta de Vigo", 25) && !sommerneu(&[station("Jong Ajax", 2022, Some(2026), false)], "Ajax Amsterdam", 20), "same club");
        assert!(!sommerneu(&neu, "Bayern München", 16), "another man's career");
        assert!(!sommerneu(&[station("Bayern Munich", 2015, None, false), station("RB Leipzig", 2013, Some(2026), false)], "Bayern München", 31), "still open: here");
        assert!(!sommerneu(&[station("PSV", 2020, Some(2025), false)], "Bayern München", 25) && !sommerneu(&[], "Bayern München", 25), "nothing known: settled");
        assert!(!sommerneu(&[station("Leeds", 2025, Some(2026), true)], "Bayern München", 25), "only a loan ended");
        assert!(gleicher_verein(&neu, &[station("Eintracht Frankfurt", 2025, None, false)]));
        assert!(!gleicher_verein(&neu, &[station("Eintracht Frankfurt", 2020, Some(2024), false)]), "one left when the other came");
    }
    /// The board shows at most three lines at a player; the points off do not change by that.
    #[test]
    fn nicht_zu_viele_linien() {
        let mut c = karriere();
        c.eingespielt_stand();
        c.world.day = 60;
        zugang(&mut c, IV.0);
        zugang(&mut c, 5);
        let (d, ab) = c.duos(&c.current_xi());
        for i in 0..11 { assert!(d.iter().filter(|x| x.linie && (x.i == i || x.j == i)).count() <= z().linien); }
        assert!(d.iter().any(|x| !x.linie) && ab.iter().all(|&x| x <= z().hoechstens));
        assert!(d.iter().any(|x| x.linie && x.malus == 3.0), "the centre-backs first");
    }
    /// By hand: who has a line in a new career of the real world (every club) and in a saved one.
    /// CALCIOM_STAND=<copy of a save> cargo test linien_zaehlen -- --ignored --nocapture
    #[test]
    #[ignore]
    fn linien_zaehlen() {
        let zeigen = |c: &Career, wo: &str| {
            let xi = c.current_xi();
            let d = c.duos(&xi).0;
            println!("{wo}: {} Linien, {} rot, {} orange", d.len(), d.iter().filter(|d| d.rot()).count(), d.iter().filter(|d| !d.rot()).count());
            for d in &d { let n = |k: usize| { let p = &c.world.players[xi[k].1]; format!("{} ({:?})", p.name, c.world.neu_seit(p)) }; println!("   {} – {}: {:.1}", n(d.i), n(d.j), d.stand); }
        };
        if let Ok(p) = std::env::var("CALCIOM_STAND") {
            let mut c: Career = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
            c.eingespielt_stand();
            zeigen(&c, "Spielstand");
            for p in c.squad() { let x = &c.world.players[p]; if let Some(n) = c.world.neu_seit(x) { println!("   neu im Kader: {} seit {n}", x.name); } }
        }
        let Ok(welt) = std::env::var("CALCIOM_PESDB") else { return };
        let w = World::from_pesdb(std::path::Path::new(&welt), 7).unwrap();
        let neu: Vec<&Player> = w.players.iter().filter(|p| p.team >= 0 && w.neu_seit(p).is_some()).collect();
        println!("neu zum Start: {} von {}", neu.len(), w.players.iter().filter(|p| p.team >= 0).count());
        let mut gross = neu.clone();
        gross.sort_by(|a, b| b.ovr.total_cmp(&a.ovr));
        for p in gross.iter() { println!("   {} → {}: {:?}", p.name, w.clubs[p.team as usize].name, crate::realdaten::spieler(p.id).and_then(|s| s.stationen.iter().max_by_key(|s| s.bis)).map(|s| (s.verein.as_str(), s.bis))); }
        let (mut n, mut mit, mut ab) = (0, 0, 0.0);
        for k in 0..w.leagues[0].teams.len() { let c = w.leagues[0].teams[k]; let x = w.lineup(c, 0, &[]).0; let a = w.duo_elf(c, &x); n += 1; mit += (a > 0.0) as usize; ab += a; println!("   {}: {a:.2}", w.clubs[c].name); }
        println!("erste Liga: {mit} von {n} Vereinen mit Abzug, im Schnitt {:.2}", ab / n as f32);
        let own = w.clubs.iter().position(|c| c.name == "Bayern München").unwrap();
        let mut c = Career::new(w, own, "Test");
        c.auto_lineup();
        c.eingespielt_stand();
        zeigen(&c, "neue Karriere");
    }
    #[test]
    fn nachbarn_je_formation() {
        for f in 0..FORMATIONS.len() {
            let v = paare(&(formation_slots(f), formation_spots(f)));
            let n = |art: usize| v.iter().filter(|p| p.2 == art).count();
            let (iv, aussen, sturm) = [(1, 2, 0), (1, 2, 1), (1, 2, 0), (2, 2, 1), (2, 2, 1)][f];
            assert_eq!((n(0), n(1), n(2), n(5)), (iv, iv + 1, aussen, sturm), "{}: {v:?}", FORMATIONS[f]);
            assert_eq!(n(4), if f < 3 { 2 } else { 0 }, "{}", FORMATIONS[f]);
            assert!(n(3) >= 1 && v.iter().all(|p| p.0 != p.1));
            // holding man and centre-back, ten and striker, midfielder and ten, winger and striker
            assert_eq!([n(6), n(7), n(8), n(9)], [[2, 0, 0, 2], [0; 4], [2, 1, 2, 2], [1, 0, 0, 0], [1, 0, 0, 0]][f], "{}", FORMATIONS[f]);
            let sp = formation_spots(f);
            assert!(v.iter().all(|p| p.2 == 4 || (sp[p.0].0 - sp[p.1].0).hypot(sp[p.0].1 - sp[p.1].1) < 0.46), "{}: no line across the pitch", FORMATIONS[f]);
        }
        // the right centre-back moved into midfield is no centre-back any more
        let mut s = formation_spots(0);
        s[2] = (0.6, 0.42);
        assert!(!paare(&(crate::world::rollen_aus_lagen(&s), s)).iter().any(|p| p.2 == 0));
    }
    #[test]
    fn jede_formation_hat_ihre_eingespieltheit() {
        let mut c = karriere();
        let fam = |c: &Career| c.club().fam;
        c.world.clubs[c.own].fam = 80.0;
        c.formation_wechseln(1, 2.5);
        assert_eq!(fam(&c), 40.0, "never trained: starts lower");
        c.world.clubs[c.own].fam = 50.0;
        for _ in 0..4 { c.formationen_verblassen(None); }
        c.formation_wechseln(0, 2.5);
        assert_eq!(fam(&c), 78.0, "comes back, faded a little");
        c.formation_wechseln(1, 2.5);
        assert_eq!(fam(&c), 50.0);
        c.formation_wechseln(1, 2.5);
        assert_eq!(fam(&c), 50.0, "no change, no loss");
        c.set_feature("eingespielt", false);
        c.formation_wechseln(0, 2.5);
        assert_eq!(fam(&c), 47.5, "off: the flat loss of before");
    }
    /// Measures a season of one league with fresh signings everywhere, with the switch on and off (run by hand).
    #[test]
    #[ignore]
    fn saison_messen() {
        for neu in [3] { for aus in [true, false] {
            let (mut tore, mut heim, mut n, mut abzug) = (0u32, 0u32, 0u32, 0.0f32);
            let t = std::time::Instant::now();
            for saat in 0..40 {
                let mut w = crate::world::testwelt(saat);
                w.eingespielt.aus = aus;
                let teams = w.leagues[0].teams.clone();
                for &c in &teams { for k in 0..neu { let p = w.lineup(c, 0, &[]).0[(k * 3 + c) % 11].1; w.players[p].joined = 5; } }
                for (r, &h) in teams.iter().cycle().take(teams.len() * 2).enumerate() { for &a in &teams { if h == a { continue; }
                    w.day = 45 + (r as u32 * 287 / (teams.len() as u32 * 2));
                    let x = w.lineup(h, 0, &[]).0;
                    abzug += w.duo_elf(h, &x);
                    let m = w.play(h, a, 0, None, None);
                    tore += (m.hg + m.ag) as u32; heim += (m.hg > m.ag) as u32; n += 1;
                } }
            }
            println!("neu {neu} aus {aus}: {n} Spiele, {:.3} Tore, {:.1} % Heimsiege, Abzug {:.3}, {:.2} ms/Spiel", tore as f32 / n as f32, heim as f32 * 100.0 / n as f32, abzug / n as f32, t.elapsed().as_secs_f32() * 1000.0 / n as f32);
        } }
    }
    /// Into the real FL27 database (a copy in a temp folder) and out again: both elevens show there what their cards show, the
    /// bench keeps its values, writing twice adds nothing up, and after the match, with the switch off or on a day without a
    /// match the file is what it would be without all this. The career's own values never move.
    #[test]
    fn abzug_in_fl27_und_wieder_weg() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let src = crate::fl27::welt_ordner(&crate::fl27::sider()).join("common/etc/pesdb");
        if !crate::fl27::echte_welt(&src) { return; }
        let tmp = std::env::temp_dir().join(format!("calciom-duo-{}", std::process::id()));
        std::env::set_var("HOME", &tmp);
        let w = World::from_pesdb(&src, 7).unwrap();
        let own = w.leagues[0].teams[0];
        let mut c = Career::new(w, own, "Test"); // roh
        let ordner = c.karriere_dir().join("original").join(crate::fl27::WELT_ROOT).join("common/etc/pesdb"); // roh
        std::fs::create_dir_all(&ordner).unwrap();
        for e in std::fs::read_dir(&src).unwrap() { let e = e.unwrap(); std::fs::copy(e.path(), ordner.join(e.file_name())).unwrap(); }
        while c.today_match().is_none() { c.end_day().unwrap(); }
        c.auto_lineup();
        let f = c.fixture(c.today_match().unwrap());
        let gegner = if f.h == own { f.a } else { f.h };
        let lies = |c: &Career| crate::pesdb::PlayerBin::load(&crate::fl27::karriere_pesdb(&c.karriere_dir()).join("Player.bin")).unwrap();
        let schalter = |c: &mut Career, an: bool| { c.set_feature("eingespielt", an); c.eingespielt_stand(); };
        schalter(&mut c, false);
        c.fl27_vorbereiten().unwrap();
        let ohne = lies(&c).data;
        // everybody of both clubs is new
        schalter(&mut c, true);
        let abs = c.abs();
        let alle: Vec<usize> = [own, gegner].iter().flat_map(|&k| c.world.clubs[k].squad.clone()).collect();
        for &p in &alle {
            c.world.players[p].joined = abs;
            c.world.players[p].profil.laufbahn.clear();
        }
        // no real career either: with the packs, two who played together before would not be strangers. Writing FL27's
        // files sets the flag again, so this goes before every write and every look at the points
        let fremd = |c: &mut Career| for &p in &alle { c.world.players[p].db = false; };
        fremd(&mut c);
        c.world.eingespielt.seit = Some((own, abs));
        // a live start with the packs counts everybody there on its first day as settled
        c.world.eingespielt.vorher = 0;
        let echt: Vec<(f32, Vec<f32>)> = c.world.players.iter().map(|p| (p.ovr, p.attrs.clone())).collect();
        let ruhe = c.db_fingerabdruck();
        c.fl27_vorbereiten().unwrap();
        let pb = lies(&c);
        fremd(&mut c);
        let ab = c.fl27_abzuege();
        assert!(ab.len() >= 18, "both elevens: {}", ab.len());
        let (mut mal, mut genau_heute) = ([0usize; 2], 0);
        for club in [own, gegner] {
            let xi = if club == own { c.current_xi() } else { c.gegner_elf(club) };
            for &p in &c.world.clubs[club].squad {
                let pl = &c.world.players[p];
                let (Some(&i), 25) = (pb.index.get(&pl.id), pl.attrs.len()) else { continue };
                let a: Vec<f32> = pb.attrs(i).iter().map(|&x| x as f32).collect();
                match ab.iter().find(|x| x.1 == p) {
                    Some((slot, _, x)) => {
                        let spiel = crate::pesdb::fl27_gesamt(&a, pb.koerper(i)[4] - 1, pb.position(i), &pb.positions(i), crate::pesdb::pos_index(slot)) as f32;
                        let karte = (crate::wertung::im_spiel(pl, slot).unwrap() - x).max(40.0).round_ties_even();
                        assert!((karte - spiel).abs() <= 1.0, "{} on {slot}: card {karte}, FL27 {spiel}", pl.name);
                        genau_heute += (karte == spiel) as usize;
                        assert!(xi.iter().any(|y| y.1 == p));
                        mal[0] += 1;
                    }
                    None => { assert_eq!(a, crate::world::attrs_mit_zuschlag(pl).iter().map(|x| x.round().clamp(40.0, 99.0)).collect::<Vec<_>>(), "{} is as always", pl.name); mal[1] += 1; }
                }
            }
        }
        assert!(mal[0] >= 18 && mal[1] >= 10 && genau_heute * 10 >= mal[0] * 9, "{mal:?} {genau_heute}");
        assert!(pb.data != ohne);
        // a second start: from the true values again, nothing adds up
        fremd(&mut c);
        c.fl27_vorbereiten().unwrap();
        assert!(lies(&c).data == pb.data, "written twice");
        // switched off: to the bit what was written before this existed
        schalter(&mut c, false);
        c.fl27_vorbereiten().unwrap();
        assert!(lies(&c).data == ohne, "switch off");
        schalter(&mut c, true);
        fremd(&mut c);
        c.fl27_vorbereiten().unwrap();
        assert!(lies(&c).data == pb.data);
        // broken off, the match is not today any more: the live write notices it and the points are back
        let heute = c.world.day;
        c.world.day = (1..300).map(|d| heute + d).find(|&d| { c.world.day = d; c.today_match().is_none() }).unwrap();
        assert!(c.fl27_abzuege().is_empty());
        assert_ne!(c.db_fingerabdruck(), ruhe, "a change for the live write");
        c.fl27_vorbereiten().unwrap();
        assert!(lies(&c).data == ohne, "no match, no points off");
        c.world.day = heute;
        assert!(c.world.players.iter().zip(&echt).all(|(p, e)| p.ovr == e.0 && p.attrs == e.1), "the career keeps the true values");
        // every club of the world with new neighbours everywhere: FL27's number against the card's
        let (mut n, mut genau, mut weit, mut soll, mut ist) = (0, 0, 0, 0.0f32, 0.0f32);
        for k in 0..c.world.clubs.len() {
            let xi = c.world.lineup(k, 0, &[]).0;
            if xi.len() != 11 { continue; }
            for (i, (slot, p, _)) in xi.iter().enumerate() {
                let pl = &c.world.players[*p];
                let Some(vorher) = crate::wertung::fl27_mit(pl, &crate::world::attrs_mit_zuschlag(pl), slot) else { continue };
                let x = [3.0, 1.5, 2.5, 1.0, 0.5, 2.0][(i + k) % 6];
                let nachher = crate::wertung::fl27_mit(pl, &attrs_fuer_fl27(pl, slot, x), slot).unwrap();
                assert!((nachher - (vorher - x).round_ties_even()).abs() <= 2.0, "{} on {slot}: {vorher} − {x} → {nachher}", pl.name);
                weit += ((nachher - (vorher - x)).abs() > 1.0) as usize;
                n += 1; genau += (nachher == (vorher - x).round_ties_even()) as usize; soll += x; ist += vorher - nachher;
            }
        }
        eprintln!("{n} players: {genau} exactly the card's number, {weit} more than a point off, points off {:.3} in CalcioM, {:.3} in FL27's calculation", soll / n as f32, ist / n as f32); // roh
        assert!(n > 1000 && genau * 100 >= n * 94, "{genau} of {n}");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
