//! What FL27 measures beyond the counted figures, worked out for a match (Fabian 14.12.): distance, where everyone was,
//! pass direction, shots by body part, pressing (PPDA), field tilt, the momentum curve and the player of the match; the
//! season sums of the own players. Values that failed the checks in fl27.rs stay empty and nothing shows them. Estimates
//! (no pass has a place or a target in the memory): progressive passes and entries into the last third.
use crate::fl27::{self, SpielDoc, RASTER_SPALTEN};
use crate::game::Career;
use crate::world::{MatchResult, World};
use serde::{Deserialize, Serialize};

fn r(k: &str) -> f32 { crate::regeln::f("live_spiel", k) }
/// Metres per grid row (14 rows over 105 m).
const REIHE_M: f32 = 7.5;
/// Grid rows of the attacking third (as in the side grid) and the stretch before it, where an entry starts.
const DRITTEL: usize = 9;
const VOR_DRITTEL: usize = 6;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct SpielerWerte { pub p: usize, pub pid: u32, pub side: u8, pub minuten: u32, pub km: Option<f32>,
    /// Distance per minute against the outfield average of the match, in per cent (also without a known unit).
    pub lauf: Option<f32>, pub kraft: Option<u8>,
    /// Shots: header, strong foot, weak foot, from the box.
    pub schuesse: Option<[u32; 4]>,
    /// Passes tried / arrived: forward, sideways, backward.
    pub paesse: Option<[u32; 6]>,
    /// Estimates: progressive passes, entries into the last third.
    pub prog: f32, pub eintritte: f32,
    /// Mean place on the pitch: metres from the own goal line, 0..1 from the left.
    pub mitte: Option<[f32; 2]>, pub raster: Vec<u32> }
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct TeamWerte {
    /// Opponent passes per own defensive action (balls won, passes cut out, fouls) on the whole pitch.
    pub ppda: Option<f32>, pub km: Option<f32>,
    /// Share (per cent) of both sides' actions in the last third.
    pub tilt: Option<f32>,
    /// Passes forward, sideways, backward in per cent.
    pub richtung: Option<[f32; 3]>,
    /// Shots: header, strong foot, weak foot, from the box.
    pub schuesse: Option<[u32; 4]>,
    /// Metres from the own goal line to the last line (the four deepest outfield players on average).
    pub linie: Option<f32>, pub prog: Option<f32>, pub eintritte: Option<f32>,
    /// Attacks in the last third over the left, the centre and the right (per cent, from the attacking side's view).
    pub seiten: Option<[f32; 3]> }
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct SpielWerte { pub spieler: Vec<SpielerWerte>, pub team: [TeamWerte; 2], pub druck: Vec<[f32; 2]>,
    /// Where the parts of the match end in `druck` (fl27::Extra::pausen; empty in matches from before 30.12.2026).
    #[serde(default)] pub pausen: Vec<u32> }

/// The share of a grid's values in some rows.
fn anteil(raster: &[u32], reihen: std::ops::Range<usize>) -> f32 {
    let n: f64 = raster.iter().map(|x| *x as f64).sum();
    if n <= 0.0 { return 0.0; }
    (raster.iter().skip(reihen.start * RASTER_SPALTEN).take(reihen.len() * RASTER_SPALTEN).map(|x| *x as f64).sum::<f64>() / n) as f32
}

/// Everything from the last reading. `idx`: FL27 player id → player.
pub fn aus(d: &SpielDoc, idx: &std::collections::HashMap<u32, usize>) -> SpielWerte {
    let alle = |k: u8| d.team(k).iter().sum::<u32>();
    let ende = if d.st.s.iter().flatten().any(|x| [fl27::PASS, fl27::BALLTOUCH].iter().any(|&k| x.art(k)[7..].iter().any(|v| *v > 0))) { 120 } else { 90 };
    // the parts must add up to the whole, else the kinds are not what they are taken for
    let gleich = |teile: u32, ganz: u32| ganz > 0 && teile.abs_diff(ganz) <= ganz / 50;
    let pr = fl27::PASS_RICHTUNG;
    let paesse_gut = gleich(alle(pr[0]) + alle(pr[2]) + alle(pr[4]), alle(fl27::PASS)) && gleich(alle(pr[1]) + alle(pr[3]) + alle(pr[5]), alle(fl27::PASS_OK));
    let schuesse_gut = gleich(alle(fl27::KOPFSCHUSS) + alle(fl27::STARKER_FUSS) + alle(fl27::SCHWACHER_FUSS), alle(fl27::SHOOT));
    let km = d.extra.km_mass(ende);
    let schnitt: Vec<f32> = d.extra.plaetze.iter().filter(|x| x.pos != 0 && x.minuten(ende) >= 15).filter_map(|x| x.weg.map(|w| w[0] / x.minuten(ende) as f32)).collect();
    let schnitt = schnitt.iter().sum::<f32>() / schnitt.len().max(1) as f32;
    let mut w = SpielWerte { druck: d.extra.druck.clone(), pausen: d.extra.pausen.clone(), ..Default::default() };
    let tilt = d.extra.tilt();
    for side in 0..2usize {
        let v = &d.st.s[side];
        // pass length against the team's average, where the distances could be read
        let laenge = |x: &fl27::Spieler| d.extra.platz(side, x.platz as usize).and_then(|y| y.weg).filter(|_| x.sum(fl27::PASS_OK) > 0).map(|y| y[2] / x.sum(fl27::PASS_OK) as f32);
        let l: Vec<f32> = v.iter().filter_map(laenge).collect();
        let l_mittel = l.iter().sum::<f32>() / l.len().max(1) as f32;
        let ab = w.spieler.len();
        for x in v.iter().filter(|x| x.im_spiel()) {
            let Some(&p) = idx.get(&x.pid) else { continue };
            let pl = d.extra.platz(side, x.platz as usize);
            let raster = pl.map(|y| y.raster.clone()).unwrap_or_default();
            let mut s = SpielerWerte { p, pid: x.pid, side: side as u8, minuten: pl.map_or(0, |y| y.minuten(ende)), kraft: pl.and_then(|y| y.kraft), ..Default::default() };
            if let Some(weg) = pl.and_then(|y| y.weg) {
                s.km = km.and(pl).and_then(|y| d.extra.km(y, ende));
                if schnitt > 0.0 && s.minuten >= 15 { s.lauf = Some(100.0 * weg[0] / s.minuten as f32 / schnitt); }
            }
            s.schuesse = schuesse_gut.then(|| [fl27::KOPFSCHUSS, fl27::STARKER_FUSS, fl27::SCHWACHER_FUSS, fl27::SCHUSS_BOX].map(|k| x.sum(k)));
            s.paesse = paesse_gut.then(|| pr.map(|k| x.sum(k)));
            if paesse_gut {
                let weit = laenge(x).filter(|_| l_mittel > 0.0).map_or(1.0, |y| (y / l_mittel).clamp(0.5, 1.5));
                let (zone, vor) = if raster.is_empty() { (1.0, 0.3) } else { (0.5 + anteil(&raster, 5..14), anteil(&raster, VOR_DRITTEL..DRITTEL)) };
                s.prog = x.sum(pr[1]) as f32 * r("werte.prog_anteil") * weit * zone;
                s.eintritte = (x.sum(pr[1]) + x.sum(fl27::DRIBBLE_OK)) as f32 * vor;
            }
            s.mitte = fl27::reihe(&raster).zip(fl27::spalte(&raster)).map(|(a, b)| [(a + 0.5) * REIHE_M, (b + 0.5) / RASTER_SPALTEN as f32]);
            s.raster = raster;
            w.spieler.push(s);
        }
        let t = &mut w.team[side];
        let s = |k: u8| d.team(k)[side];
        let aktionen = s(fl27::TACKLE_OK) + s(fl27::CUTPASS) + s(fl27::FOUL).saturating_sub(s(fl27::OFFSIDE));
        t.ppda = (aktionen >= 5).then(|| d.team(fl27::PASS)[1 - side] as f32 / aktionen as f32);
        t.km = km.and_then(|_| d.extra.km_team(side, ende));
        t.tilt = tilt.map(|x| if side == 0 { x } else { 100.0 - x });
        t.seiten = d.extra.angriff.map(|a| a[side].map(|x| x as f32)).filter(|a| a.iter().sum::<f32>() >= r("werte.seiten_ab")).map(|a| { let n: f32 = a.iter().sum(); a.map(|x| 100.0 * x / n) });
        t.schuesse = schuesse_gut.then(|| [fl27::KOPFSCHUSS, fl27::STARKER_FUSS, fl27::SCHWACHER_FUSS, fl27::SCHUSS_BOX].map(s));
        let teile = [0, 2, 4].map(|i| s(pr[i]) as f32);
        let summe: f32 = teile.iter().sum();
        if paesse_gut && summe > 0.0 {
            t.richtung = Some(teile.map(|x| 100.0 * x / summe));
            t.prog = Some(w.spieler[ab..].iter().map(|x| x.prog).sum());
            t.eintritte = Some(w.spieler[ab..].iter().map(|x| x.eintritte).sum());
        }
        // the keeper is the deepest of all and left out; short appearances say nothing about the line
        let mut tief: Vec<f32> = w.spieler[ab..].iter().filter(|x| x.minuten >= 30 && d.extra.plaetze.iter().any(|y| y.pid == x.pid && y.pos != 0)).filter_map(|x| x.mitte.map(|m| m[0])).collect();
        tief.sort_by(f32::total_cmp);
        if tief.len() >= 7 { t.linie = Some(tief[..4].iter().sum::<f32>() / 4.0); }
    }
    w
}

/// The momentum curve, one value per minute from −1 (all away) to 1 (all home): the pressure of both sides, older
/// minutes fading out, over no break (`pausen`): nobody is under pressure from the half before. A quiet match keeps a flat curve.
pub fn momentum(druck: &[[f32; 2]], pausen: &[u32]) -> Vec<f32> {
    let halb = 0.5f32.powf(1.0 / r("momentum.halbwert"));
    let mut x = 0.0;
    let v: Vec<f32> = druck.iter().enumerate().map(|(i, d)| { x = if pausen.contains(&(i as u32)) { 0.0 } else { x * halb } + d[0] - d[1]; x }).collect();
    let top = v.iter().fold(r("momentum.mindestens"), |a, b| a.max(b.abs()));
    v.into_iter().map(|x| x / top).collect()
}

/// The player of the match: grade plus goals, assists, saves and balls won, minus balls lost; the winners a little ahead.
/// Only who is close to the best grade, and nobody with an own goal while there is another.
/// Works for every match with statistics (FL27's own grade where it was read).
pub fn mann_des_spiels(res: &MatchResult) -> Option<usize> {
    use crate::statistik::*;
    let m = |k: &str| r(&format!("mann.{k}"));
    let wert = |p: usize, note: f32| {
        let z = |i: usize| res.stat.iter().find(|x| x.0 == p).map_or(0, |x| get(&x.1, i)) as f32;
        let (wir, die) = if res.seite(p) == 0 { (res.hg, res.ag) } else { (res.ag, res.hg) };
        note + m(crate::id("tor")) * z(TORE) + m(crate::id("vorlage")) * z(VORLAGEN) + m(crate::id("parade")) * z(PARADEN) + m(crate::id("ballgewinn")) * (z(TACKL_OK) + z(ABGEF)) - m(crate::id("ballverlust")) * z(BALLVERL) + if wir > die { m(crate::id("sieger")) } else { 0.0 }
    };
    let mut v: Vec<(usize, f32)> = res.ratings.iter().filter(|x| res.minutes.iter().any(|y| y.0 == x.0 && y.1 as f32 >= m("ab_minuten"))).copied().collect();
    let eigentor = |p: usize| res.events.iter().any(|e| e.kind == 1 && e.pid == p);
    if v.iter().any(|x| !eigentor(x.0)) { v.retain(|x| !eigentor(x.0)); }
    // the grade holds all of this already: the extras only decide among those close to the best grade
    let beste = v.iter().fold(0.0f32, |a, x| a.max(x.1));
    v.into_iter().filter(|x| x.1 >= beste - m(crate::id("note_abstand")) - 0.001).map(|x| (x.0, wert(x.0, x.1))).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
}

/// An own player's season in FL27 matches (by player id in `Career::fl27_saison`).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct SaisonWerte { pub spiele: u32, pub minuten: u32, pub km: f32, pub km_spiele: u32, pub km_minuten: u32, pub schuesse: [u32; 4], pub paesse: [u32; 6], pub prog: f32, pub raster: Vec<u32> }
/// An own FL27 match: [we, they].
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct TeamZeile { pub abs: u32, pub gegner: usize, pub team: [TeamWerte; 2] }

impl Career {
    /// Adds a match read from FL27 to the season of the own players and the club (nothing for a simulated match).
    pub fn fl27_werte_buchen(&mut self, res: &MatchResult) {
        let Some(w) = &res.fl27 else { return };
        let wir = (res.a == self.own) as usize;
        for x in w.spieler.iter().filter(|x| x.side as usize == wir) {
            let s = self.fl27_saison.entry(x.pid).or_default();
            s.spiele += 1;
            s.minuten += x.minuten;
            if let Some(k) = x.km { s.km += k; s.km_spiele += 1; s.km_minuten += x.minuten; }
            for (a, b) in s.schuesse.iter_mut().zip(x.schuesse.unwrap_or_default()) { *a += b; }
            for (a, b) in s.paesse.iter_mut().zip(x.paesse.unwrap_or_default()) { *a += b; }
            s.prog += x.prog;
            if s.raster.len() < x.raster.len() { s.raster.resize(x.raster.len(), 0); }
            for (a, b) in s.raster.iter_mut().zip(&x.raster) { *a = a.saturating_add(*b); }
        }
        let gegner = if wir == 0 { res.a } else { res.h };
        self.fl27_team.push(TeamZeile { abs: self.abs(), gegner, team: [w.team[wir].clone(), w.team[1 - wir].clone()] });
    }
    /// Did the plan show on the pitch? Sentences from FL27's measured values with a verdict; empty when nothing was read.
    pub fn fl27_urteil(&self, res: &MatchResult) -> Vec<(String, bool)> {
        let Some(w) = res.fl27.as_ref().filter(|_| self.feature("fl27_werte")) else { return vec![] }; // roh
        let (b, t) = (|k: &str| crate::regeln::f("taktikwirkung", &format!("bilanz.{k}")), &w.team[(res.a == self.own) as usize]);
        let mut v = vec![];
        if let Some(x) = t.ppda.filter(|_| self.tactic.pressing == 0) { let gut = x <= b(crate::id("ppda")); v.push((crate::tf!(if gut { "ui.tb.ppda_gut" } else { "ui.tb.ppda_schlecht" }, dez1(x), dez1(b(crate::id("ppda")))), gut)); }
        if let Some(x) = t.linie {
            let (hoch, tief) = (self.tactic.linie >= b(crate::id("linie_ab")) as i32, self.tactic.linie <= b(crate::id("linie_bis")) as i32);
            if hoch { let gut = x >= b(crate::id("linie_hoch")); v.push((crate::tf!(if gut { "ui.tb.linie_hoch_gut" } else { "ui.tb.linie_hoch_schlecht" }, format!("{x:.0}")), gut)); }
            if tief { let gut = x <= b(crate::id("linie_tief")); v.push((crate::tf!(if gut { "ui.tb.linie_tief_gut" } else { "ui.tb.linie_tief_schlecht" }, format!("{x:.0}")), gut)); }
        }
        if let Some(x) = t.richtung {
            if x[1] >= b(crate::id("quer")) { v.push((crate::tf!("ui.tb.quer", format!("{:.0}", x[1])), false)); }
            else if x[0] >= b(crate::id("vorwaerts")) { v.push((crate::tf!("ui.tb.vorwaerts", format!("{:.0}", x[0])), true)); }
        }
        v
    }
    /// The own team over the last matches with FL27 values (at least `werte.trend_spiele` of them), or the opponent `g`
    /// in our last matches against him (one is enough): each value the mean of the matches that have it.
    pub fn fl27_profil(&self, g: Option<usize>) -> Option<(usize, TeamWerte)> {
        let n = r("werte.trend_spiele") as usize;
        if !self.feature("fl27_werte") { return None; } // roh
        let z: Vec<&TeamWerte> = match g {
            None => self.fl27_team.iter().rev().take(n).map(|x| &x.team[0]).collect(),
            Some(g) => self.fl27_team.iter().rev().filter(|x| x.gegner == g).take(n).map(|x| &x.team[1]).collect(),
        };
        if z.len() < if g.is_none() { n } else { 1 } { return None; }
        let m = |f: &dyn Fn(&TeamWerte) -> Option<f32>| { let v: Vec<f32> = z.iter().filter_map(|x| f(x)).collect(); (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32) };
        let seiten = m(&|x| x.seiten.map(|s| s[0])).zip(m(&|x| x.seiten.map(|s| s[1]))).zip(m(&|x| x.seiten.map(|s| s[2]))).map(|((a, b), c)| [a, b, c]);
        let richtung = m(&|x| x.richtung.map(|s| s[0])).zip(m(&|x| x.richtung.map(|s| s[1]))).zip(m(&|x| x.richtung.map(|s| s[2]))).map(|((a, b), c)| [a, b, c]);
        Some((z.len(), TeamWerte { ppda: m(&|x| x.ppda), km: m(&|x| x.km), tilt: m(&|x| x.tilt), linie: m(&|x| x.linie), seiten, richtung, ..Default::default() }))
    }
    /// The assistant's reading of the last matches with FL27 values against the current tactic: does the team play
    /// the pressing, the line and the width it was told to?
    pub fn fl27_trend(&self) -> Vec<String> {
        let Some((n, p)) = self.fl27_profil(None) else { return vec![] };
        let (b, t) = (|k: &str| crate::regeln::f("taktikwirkung", &format!("bilanz.{k}")), &self.tactic);
        let mut v = vec![];
        if let Some(x) = p.ppda.filter(|x| t.pressing == 0 && *x > b(crate::id("ppda"))) { v.push(crate::tf!("ui.taktik.ppda_trend", n, dez1(x), dez1(b(crate::id("ppda"))))); }
        if let Some(x) = p.linie {
            if t.linie >= b(crate::id("linie_ab")) as i32 && x < b(crate::id("linie_hoch")) { v.push(crate::tf!("ui.taktik.linie_trend_tief", n, format!("{x:.0}"))); }
            if t.linie <= b(crate::id("linie_bis")) as i32 && x > b(crate::id("linie_tief")) { v.push(crate::tf!("ui.taktik.linie_trend_hoch", n, format!("{x:.0}"))); }
        }
        if let Some(s) = p.seiten {
            if t.breite == 0 && s[1] >= k("fl27.mitte_ab") { v.push(crate::tf!("ui.taktik.breite_trend_mitte", n, format!("{:.0}", s[1]))); }
            if t.breite == 1 && s[0] + s[2] >= k("fl27.fluegel_ab") { v.push(crate::tf!("ui.taktik.breite_trend_fluegel", n, format!("{:.0}", s[0] + s[2]))); }
        }
        v
    }
    /// What FL27 measured of the next opponent in our matches against him, as one line of the report.
    pub fn fl27_gegnerzeile(&self, g: usize) -> Option<String> {
        let (n, p) = self.fl27_profil(Some(g))?;
        let mut v = vec![];
        if let Some(x) = p.ppda { if x <= k("fl27.presst_ab") { v.push(crate::tf!("ui.taktik.g.presst", dez1(x))); } else if x >= k("fl27.laesst_ab") { v.push(crate::tf!("ui.taktik.g.laesst", dez1(x))); } }
        if let Some(x) = p.linie { if x >= k("fl27.linie_hoch") { v.push(crate::tf!("ui.taktik.g.linie_hoch", format!("{x:.0}"))); } else if x <= k("fl27.linie_tief") { v.push(crate::tf!("ui.taktik.g.linie_tief", format!("{x:.0}"))); } }
        // their left is our right
        if let Some(s) = p.seiten {
            let (i, x) = s.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, x)| (i, *x)).unwrap_or((1, 0.0));
            if x >= k("fl27.seite_ab") { v.push(crate::tf!(["ui.taktik.g.ueber_rechts", "ui.taktik.g.ueber_mitte", "ui.taktik.g.ueber_links"][i], format!("{x:.0}"))); }
        }
        (!v.is_empty()).then(|| crate::tf!(if n == 1 { "ui.taktik.g.gemessen1" } else { "ui.taktik.g.gemessen" }, n, v.join(", ")))
    }
    /// Suggestions from what FL27 measured: against the opponent's pressing and line, and where the own line drops off.
    pub fn fl27_vorschlaege(&self, g: usize) -> Vec<(String, crate::taktik::Vorschlag)> {
        use crate::taktik::Vorschlag as V;
        let (t, tc) = (|k: &str| crate::inhalt::t(k).to_string(), &self.tactic);
        let mut v = vec![];
        if let Some((_, p)) = self.fl27_profil(Some(g)) {
            if p.ppda.is_some_and(|x| x <= k("fl27.presst_ab")) && tc.aufbau != 0 { v.push((crate::tf!("ui.gv.fl27_presst", dez1(p.ppda.unwrap_or(0.0))), V::Aufbau(0))); }
            if p.linie.is_some_and(|x| x >= k("fl27.linie_hoch")) && tc.angriff != 0 { v.push((crate::tf!("ui.gv.fl27_linie_hoch", format!("{:.0}", p.linie.unwrap_or(0.0))), V::Angriff(0))); }
            if p.linie.is_some_and(|x| x <= k("fl27.linie_tief")) && tc.breite != 0 { v.push((crate::tf!("ui.gv.fl27_linie_tief", format!("{:.0}", p.linie.unwrap_or(0.0))), V::Breite(0))); }
        }
        let b = |k: &str| crate::regeln::f("taktikwirkung", &format!("bilanz.{k}"));
        if let Some(x) = self.fl27_profil(None).and_then(|p| p.1.linie) {
            if tc.linie >= b(crate::id("linie_ab")) as i32 && x < b(crate::id("linie_hoch")) { v.push((t("ui.gv.fl27_eigene_linie"), V::Linie(tc.linie - 2))); }
        }
        v
    }
}
fn k(p: &str) -> f32 { crate::regeln::f("taktikwirkung", p) }
/// One decimal with the language's separator.
pub fn dez1(x: f32) -> String { let s = format!("{x:.1}"); if crate::inhalt::sprache() == crate::inhalt::Sprache::En { s } else { s.replace('.', ",") } }
/// What the last third, the line … say in one sentence for the report in the inbox (nothing without FL27 values).
pub fn satz(w: &World, res: &MatchResult, own: usize) -> Option<String> {
    let t = &res.fl27.as_ref()?.team[(res.a == own) as usize];
    let mut v = vec![];
    if let Some(x) = t.ppda { v.push(crate::tf!("ui.werte.satz.ppda", dez1(x))); }
    if let Some(x) = t.tilt { v.push(crate::tf!("ui.werte.satz.tilt", format!("{x:.0}"))); }
    if let Some(x) = t.km { v.push(crate::tf!("ui.werte.satz.km", dez1(x))); }
    (!v.is_empty()).then(|| crate::tf!("ui.werte.satz", w.clubs[own].name, v.join(", ")))
}

/// Made-up values for the preview (CALCIOM_LIVE=1) and the tests: places, distances, grids and pressure that pass the checks.
pub fn beispiel_extra(pids: [&[u32]; 2], minute: u32) -> fl27::Extra {
    let mut e = fl27::Extra { angriff: Some([[41, 33, 58], [22, 30, 19]]), besitz: Some((0..120).map(|i| if i < minute as usize { let h = 30.0 + (i % 7) as f32 * 2.0; [h, 60.0 - h] } else { [0.0, 0.0] }).collect()), ..Default::default() };
    // row and column where the eleven places of a 4-3-3 spend their time
    const ORT: [(f32, f32); 11] = [(0.6, 4.5), (3.6, 3.2), (3.6, 5.8), (4.8, 0.9), (4.8, 8.1), (5.6, 4.5), (6.8, 2.8), (6.8, 6.2), (8.6, 1.0), (8.6, 8.0), (9.4, 4.5)];
    for (side, l) in pids.iter().enumerate() {
        for (i, &pid) in l.iter().enumerate().take(11) {
            let (a, b) = (ORT[i].0 + if side == 1 && i > 0 { -0.8 } else { 0.0 }, ORT[i].1);
            let raster = (0..fl27::RASTER_REIHEN * RASTER_SPALTEN).map(|z| { let (x, y) = ((z / RASTER_SPALTEN) as f32 - a, (z % RASTER_SPALTEN) as f32 - b); (900.0 * (-(x * x) / 5.0 - (y * y) / 3.0).exp()) as u32 }).collect();
            let m = if i == 0 { 45.0 } else { 112.0 + (pid % 23) as f32 };
            e.plaetze.push(fl27::Platz { side: side as u8, platz: i as u8, pid, auf: true, pos: i as u8, von: 0, bis: None, kraft: Some(if i == 0 { 96 } else { 58 + (pid % 31) as u8 }), weg: Some([m * minute as f32, 9.0 * minute as f32, 500.0]), sek: 60 * minute, raster });
        }
    }
    e.druck = (0..minute).map(|m| { let x = (m as f32 / 9.0).sin(); [(1.0 + x) * 0.6, (1.0 - x) * 0.45] }).collect();
    e
}

/// A made-up finished match for the preview and the tests: everyone 20 passes (10 forward, 6 sideways, 4 back, 16 arrived),
/// the home side with four tackles won each, the away side one, the home striker with a header goal.
pub fn beispiel(c: &Career, h: usize, a: usize) -> (SpielDoc, std::collections::HashMap<u32, usize>) {
    let elf = [h, a].map(|k| c.world.lineup(k, 0, &[]).0.into_iter().map(|x| x.1).collect::<Vec<_>>());
    let eins = |n: u32| [n, 0, 0, 0, 0, 0, 0, 0, 0];
    let st = fl27::Stand { s: [0usize, 1].map(|side| elf[side].iter().enumerate().map(|(i, &p)| {
        let mut w: Vec<(u8, [u32; 9])> = [(fl27::PASS, 20), (fl27::PASS_OK, 16), (40, 10), (41, 7), (42, 6), (43, 5), (44, 4), (45, 4), (fl27::TACKLE_OK, if side == 0 { 4 } else { 1 }), (fl27::CUTPASS, 1)].map(|(k, n)| (k, eins(n))).to_vec();
        if i == 10 && side == 0 { w.extend([fl27::SHOOT, fl27::SHOOT_INFRAME, fl27::GOAL, fl27::KOPFSCHUSS, fl27::SCHUSS_BOX].map(|k| (k, eins(1)))); }
        fl27::Spieler { platz: i as u8, pid: c.world.players[p].id, w }
    }).collect()) };
    let ids = [0usize, 1].map(|s| elf[s].iter().map(|&p| c.world.players[p].id).collect::<Vec<_>>());
    let mut d = fl27::doc(&st, String::new(), c.world.clubs[h].id, c.world.clubs[a].id, &Default::default(), None);
    d.extra = beispiel_extra([&ids[0], &ids[1]], 90);
    (d, elf.iter().flatten().map(|&p| (c.world.players[p].id, p)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn spiel(c: &Career) -> (SpielDoc, MatchResult, std::collections::HashMap<u32, usize>) {
        let (h, a) = (c.own, if c.own == 0 { 1 } else { 0 });
        let (d, idx) = beispiel(c, h, a);
        let elf = |k: usize| c.world.lineup(k, 0, &[]).0.into_iter().map(|x| (x.0, x.1)).collect::<Vec<_>>();
        (d, MatchResult { h, a, hg: 1, ag: 0, xi_h: elf(h), xi_a: elf(a), ..Default::default() }, idx)
    }
    #[test]
    fn werte_saison_und_urteil() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let (d, mut res, idx) = spiel(&c);
        let w = aus(&d, &idx);
        assert_eq!(w.spieler.len(), 22);
        // 220 opponent passes to 55 own actions, 22 the other way
        assert_eq!((w.team[0].ppda, w.team[1].ppda), (Some(4.0), Some(10.0)));
        assert_eq!((w.team[0].richtung, w.team[0].schuesse, w.team[1].schuesse), (Some([50.0, 30.0, 20.0]), Some([1, 0, 0, 1]), Some([0; 4])));
        assert!((w.team[0].tilt.unwrap() + w.team[1].tilt.unwrap() - 100.0).abs() < 1e-3 && w.team[0].tilt.unwrap() > 60.0);
        let km = w.team[0].km.unwrap();
        assert!((95.0..=130.0).contains(&km), "{km} km of eleven players");
        let l = w.team[0].linie.unwrap();
        assert!((28.0..=45.0).contains(&l) && w.team[1].linie.unwrap() < l, "{l} m");
        let sx = w.team[0].seiten.unwrap();
        assert!((sx[2] - 100.0 * 58.0 / 132.0).abs() < 1e-3 && w.team[1].seiten.is_some(), "attacks per side from the side grid");
        assert!(w.team[0].prog.unwrap() > 10.0 && w.team[0].prog.unwrap() < 77.0 && w.team[0].eintritte.unwrap() > 0.0);
        // the season: two matches add up, the opponent's players stay out
        res.fl27 = Some(Box::new(w));
        c.fl27_werte_buchen(&res);
        c.fl27_werte_buchen(&res);
        assert_eq!((c.fl27_saison.len(), c.fl27_team.len()), (11, 2));
        let st = &c.fl27_saison[&d.st.s[0][10].pid];
        assert!(st.spiele == 2 && st.schuesse == [2, 0, 0, 2] && st.paesse[0] == 20 && st.km > 15.0 && st.raster.len() == 140);
        // pressing on: the verdict is on the PPDA; nothing without the feature
        c.tactic.pressing = 0;
        assert!(c.fl27_urteil(&res).iter().any(|x| x.1 && x.0.contains('4')));
        assert!(satz(&c.world, &res, c.own).is_some());
        c.set_feature("fl27_werte", false); // roh
        assert!(c.fl27_urteil(&res).is_empty());
    }
    /// Several FL27 matches make a profile: our line and width against the plan, the opponent's pressing and line in the
    /// report and the suggestions.
    #[test]
    fn profil_trend_und_gegner() {
        let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let g = c.naechster_gegner().expect("a next match");
        let wir = TeamWerte { ppda: Some(9.0), linie: Some(31.0), seiten: Some([20.0, 60.0, 20.0]), ..Default::default() };
        let die = TeamWerte { ppda: Some(4.0), linie: Some(44.0), seiten: Some([50.0, 30.0, 20.0]), ..Default::default() };
        c.fl27_team.push(TeamZeile { abs: 0, gegner: g, team: [wir.clone(), die.clone()] });
        assert!(c.fl27_profil(None).is_none() && c.fl27_trend().is_empty(), "one match is no trend");
        assert_eq!(c.fl27_profil(Some(g)).map(|x| x.0), Some(1));
        for _ in 0..2 { c.fl27_team.push(TeamZeile { abs: 0, gegner: g + 1, team: [wir.clone(), TeamWerte::default()] }); }
        (c.tactic.pressing, c.tactic.linie, c.tactic.breite, c.tactic.aufbau, c.tactic.angriff) = (0, 8, 0, 1, 1);
        let (n, p) = c.fl27_profil(None).unwrap();
        assert_eq!((n, p.linie, p.seiten), (3, Some(31.0), Some([20.0, 60.0, 20.0])));
        assert_eq!(c.fl27_trend().len(), 3, "pressing, line and width all miss the plan: {:?}", c.fl27_trend());
        let z = c.fl27_gegnerzeile(g).unwrap();
        assert!(z.contains("4") && z.contains("44") && z.contains("50"), "{z}");
        let v = c.gegner_vorschlaege();
        use crate::taktik::Vorschlag as V;
        assert!(matches!(v[0].1, V::Aufbau(0)) && matches!(v[1].1, V::Angriff(0)) && v.iter().any(|x| matches!(x.1, V::Linie(6))), "{:?}", v.iter().map(|x| &x.0).collect::<Vec<_>>());
        assert!(v.iter().filter(|x| matches!(x.1, V::Aufbau(_))).count() <= 1, "one suggestion per setting");
        assert!(c.gegnerbericht().unwrap().1.iter().any(|x| x == &z));
        c.set_feature("fl27_werte", false); // roh
        assert!(c.fl27_trend().is_empty() && c.fl27_gegnerzeile(g).is_none() && c.fl27_vorschlaege(g).is_empty());
    }
    /// Kinds that don't add up and places that failed the checks leave their values empty.
    #[test]
    fn unpassendes_bleibt_leer() {
        let c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let (mut d, _, idx) = spiel(&c);
        d.extra = Default::default();
        for x in d.st.s[1].iter_mut() { x.w.retain(|w| w.0 != 42); }
        let w = aus(&d, &idx);
        let t = &w.team[0];
        assert!(t.ppda.is_some() && t.schuesse.is_some());
        assert!(t.km.is_none() && t.tilt.is_none() && t.linie.is_none() && t.richtung.is_none() && t.prog.is_none() && momentum(&w.druck, &[]).is_empty());
        assert!(w.spieler.iter().all(|x| x.km.is_none() && x.paesse.is_none() && x.raster.is_empty()));
    }
    #[test]
    fn momentum_und_mann_des_spiels() {
        let mut d = vec![[0.0, 0.0]; 60];
        for m in 10..14 { d[m][0] = 4.0; }
        d[50][1] = 4.0;
        let m = momentum(&d, &[]);
        assert!(m.len() == 60 && m[5] == 0.0 && m[13] == 1.0 && m[30] > 0.0 && m[30] < 0.2 && m[50] < -0.2, "{m:?}");
        assert!(momentum(&[[0.5, 0.0]], &[])[0] < 0.2, "little pressure stays small");
        let p = momentum(&d, &[14]);
        assert!(p[13] == 1.0 && p[14] == 0.0, "the pressure before the break ends with it");
        let c = Career::new(crate::world::testwelt(7), 3, "Test"); // roh
        let (_, mut res, _) = spiel(&c);
        let (held, joker, anderer) = (res.xi_h[10].1, res.xi_h[9].1, res.xi_a[5].1);
        res.ratings = vec![(held, 7.4), (anderer, 7.5), (joker, 9.5)];
        res.minutes = vec![(held, 90), (anderer, 90), (joker, 12)];
        let mut s = vec![0; crate::statistik::N];
        s[crate::statistik::TORE] = 1;
        res.stat = vec![(held, s)];
        assert_eq!(mann_des_spiels(&res), Some(held), "a goal and the win; twelve minutes are too few");
        // 6.9 with an own goal and many balls won was chosen before 7.6
        let mut s = vec![0; crate::statistik::N];
        (s[crate::statistik::TACKL_OK], s[crate::statistik::ABGEF]) = (15, 12);
        res.stat = vec![(held, s)];
        (res.hg, res.ag) = (2, 1);
        res.ratings = vec![(held, 6.9), (joker, 7.6)];
        res.minutes = vec![(held, 90), (joker, 90)];
        assert_eq!(mann_des_spiels(&res), Some(joker), "the clearly better grade");
        res.ratings[0].1 = 7.6;
        assert_eq!(mann_des_spiels(&res), Some(held), "the same grade: what he did counts");
        res.events = vec![crate::world::MatchEvent { min: 20, side: 1, kind: 1, pid: held, pid2: None }];
        assert_eq!(mann_des_spiels(&res), Some(joker), "never with an own goal while there is another");
        assert_eq!(mann_des_spiels(&MatchResult::default()), None);
    }
}
