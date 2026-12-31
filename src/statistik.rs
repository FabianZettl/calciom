//! Spielerstatistiken (konzepte/spielerstatistiken.md, Teil 3, 23.11.2026): every detailed match leaves a trace of actions
//! per player (passes, runs, duels, shots with xG, saves …). Team values are the sums of the players; every goal is a shot
//! with a shooter and an xG; the goalkeeper's saves plus goals against are the opponent's shots on target. Numbers in
//! assets/regeln/statistik.toml.
use crate::world::{MatchResult, Rng, World};
use std::sync::OnceLock;

// ---------------------------------------------------------------- the numbers kept per player and match
pub const MIN: usize = 0;
pub const SPIELE: usize = 1;
pub const TORE: usize = 2;
pub const SCHUESSE: usize = 3;
pub const AUFS_TOR: usize = 4;
/// Thousandths of a goal.
pub const XG: usize = 5;
/// Thousandths of a goal.
pub const XA: usize = 6;
pub const VORLAGEN: usize = 7;
pub const SCHLUESSEL: usize = 8;
pub const PAESSE: usize = 9;
pub const PAESSE_OK: usize = 10;
pub const PROG_PAESSE: usize = 11;
pub const PROG_LAEUFE: usize = 12;
pub const DRIBB: usize = 13;
pub const DRIBB_OK: usize = 14;
pub const FLANKEN: usize = 15;
pub const FLANKEN_OK: usize = 16;
pub const STRAFRAUM: usize = 17;
pub const TACKL: usize = 18;
pub const TACKL_OK: usize = 19;
pub const ABGEF: usize = 20;
pub const KOPF: usize = 21;
pub const KOPF_OK: usize = 22;
pub const KLAER: usize = 23;
pub const BLOCKS: usize = 24;
pub const FOULS: usize = 25;
pub const BALLVERL: usize = 26;
pub const GELB: usize = 27;
pub const ROT: usize = 28;
pub const PARADEN: usize = 29;
pub const GEGENTORE: usize = 30;
/// Thousandths of a goal (post-shot xG of the shots on target he faced).
pub const PSXG: usize = 31;
pub const EIGENTORE: usize = 32;
pub const GEBLOCKT: usize = 33;
pub const N: usize = 34;
/// Text keys (ui.stat.<key>) in the order of the indices.
pub const KEYS: [&str; N] = [crate::id("minuten"), crate::id("spiele"), crate::id("tore"), crate::id("schuesse"), "aufs_tor", crate::id("xg"), crate::id("xa"), crate::id("vorlagen"), crate::id("schluesselpaesse"), crate::id("paesse"), "paesse_ok",
    "prog_paesse", "prog_laeufe", crate::id("dribblings"), "dribblings_ok", crate::id("flanken"), "flanken_ok", crate::id("strafraum"), crate::id("tacklings"), "tacklings_ok", crate::id("abgefangen"),
    crate::id("kopfball"), "kopfball_ok", crate::id("klaerungen"), crate::id("blocks"), crate::id("fouls"), crate::id("ballverluste"), crate::id("gelb"), crate::id("rot"), crate::id("paraden"), crate::id("gegentore"), crate::id("psxg"), crate::id("eigentore"), crate::id("geblockt")];

pub type Stat = Vec<u32>;
/// One shot of a match: minute, side, shooter, xG in thousandths, outcome (0 wide, 1 saved, 2 goal, 3 blocked).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Schuss { pub min: u8, pub side: u8, pub pid: usize, pub xg: u16, pub aus: u8,
    /// The kind of chance (index into statistik.toml `arten` + 1, 0 unknown) and who set it up.
    #[serde(default)] pub art: u8, #[serde(default)] pub vor: Option<usize> }
impl Schuss {
    /// The id of the kind of chance ("" unknown).
    pub fn art_id(&self) -> &'static str { crate::regeln::wert("statistik", "chancen.arten").as_array().and_then(|a| a.get((self.art as usize).wrapping_sub(1))).and_then(|a| a["id"].as_str()).unwrap_or("") }
}
pub const DANEBEN: u8 = 0;
pub const GEHALTEN: u8 = 1;
pub const TOR: u8 = 2;
pub const GEBLOCKT_S: u8 = 3;
/// Value i of a statistic (0 when it was never filled).
pub fn get(s: &Stat, i: usize) -> u32 { s.get(i).copied().unwrap_or(0) }
pub fn add(a: &mut Stat, b: &Stat) {
    if a.len() < N { a.resize(N, 0); }
    for (i, x) in b.iter().enumerate().take(N) { a[i] += x; }
}

// ---------------------------------------------------------------- families of actions (statistik.toml `familien`)
pub const F_PAESSE: usize = 0;
pub const F_PROGP: usize = 1;
pub const F_PROGL: usize = 2;
pub const F_DRIBB: usize = 3;
pub const F_FLANK: usize = 4;
pub const F_SCHUSS: usize = 5;
pub const F_STRAF: usize = 6;
pub const F_SCHLUESSEL: usize = 7;
pub const F_TACKL: usize = 8;
pub const F_ABGEF: usize = 9;
pub const F_KOPF: usize = 10;
pub const F_KLAER: usize = 11;
pub const F_BLOCKS: usize = 12;
pub const F_FOULS: usize = 13;
pub const F_BALLV: usize = 14;
pub const NF: usize = 15;

struct Art { anteil: f32, xg: f32, block: f32, tor: f32, schuetze: usize, vorbereiter: Option<usize> }
struct Cfg {
    rate: [f32; NF],
    profil: Vec<(String, [f32; NF])>,
    werte: Vec<Vec<usize>>,
    exp: f32, fmin: f32, fmax: f32, spielweise: f32,
    erfolg: Vec<Option<(f32, f32, f32)>>,
    arten: Vec<Art>,
    xg_sd: f32, xg_min: f32, xg_max: f32, tor_je10: f32, k: f32, weitere_min: f32, team_sd: f32, vorlage_quote: f32, ziel_f: f32,
    poss_exp: f32, tech_basis: f32, stil_off: [f32; NF], stil_def: [f32; NF],
}
fn cfg() -> &'static Cfg {
    static C: OnceLock<Cfg> = OnceLock::new();
    C.get_or_init(|| {
        let w = |k: &str| crate::regeln::wert("statistik", k);
        let fam: Vec<String> = w(crate::id("familien")).as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
        let idx = |n: &str| fam.iter().position(|x| x == n).unwrap_or_else(|| panic!("statistik: Familie {n}")); // roh
        let zahl = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
        let mut rate = [0.0; NF];
        for (k, v) in w(crate::id("teamrate")).as_object().unwrap() { rate[idx(k)] = zahl(v); }
        let profil = w(crate::id("profil")).as_object().unwrap().iter().map(|(g, v)| {
            let mut a = [0.0; NF];
            for (i, x) in v.as_array().unwrap().iter().enumerate().take(NF) { a[i] = zahl(x); }
            (g.clone(), a)
        }).collect();
        let mut werte = vec![vec![]; NF];
        for (k, v) in w(crate::id("familienwerte")).as_object().unwrap() { werte[idx(k)] = v.as_array().unwrap().iter().filter_map(|x| x.as_u64().map(|x| x as usize)).collect(); }
        let mut erfolg = vec![None; NF];
        for (k, v) in w(crate::id("erfolg")).as_object().unwrap() { let a = v.as_array().unwrap(); erfolg[idx(k)] = Some((zahl(&a[0]), zahl(&a[1]), zahl(&a[2]))); }
        let c = w(crate::id("chancen"));
        let arten = c["arten"].as_array().unwrap().iter().map(|a| Art {
            anteil: zahl(&a["anteil"]), xg: zahl(&a["xg"]), block: zahl(&a["block"]), tor: zahl(&a["tor"]),
            schuetze: idx(a["schuetze"].as_str().unwrap()),
            vorbereiter: a["vorbereiter"].as_str().filter(|s| !s.is_empty()).map(idx),
        }).collect();
        let stil = |k: &str| { let mut a = [1.0; NF]; for (n, v) in w(crate::id("lage"))[k].as_object().unwrap() { a[idx(n)] = zahl(v); } a };
        Cfg {
            rate, profil, werte,
            exp: zahl(&w(crate::id("verteilung"))["exponent"]), fmin: zahl(&w(crate::id("verteilung"))["faktor_min"]), fmax: zahl(&w(crate::id("verteilung"))["faktor_max"]), spielweise: zahl(&w(crate::id("verteilung"))["spielweise"]),
            erfolg, arten,
            xg_sd: zahl(&c["xg_streuung"]), xg_min: zahl(&c["xg_min"]), xg_max: zahl(&c["xg_max"]), tor_je10: zahl(&c["aufs_tor_je_10"]),
            k: zahl(&c["psxg_k"]), weitere_min: zahl(&c["weitere_schuesse_min"]), team_sd: zahl(&c["xg_streuung_team"]), vorlage_quote: zahl(&c["vorlage_quote"]), ziel_f: zahl(&c["xg_ziel_faktor"]),
            poss_exp: zahl(&w(crate::id("lage"))["ballbesitz_exp"]), tech_basis: zahl(&w(crate::id("lage"))["technik_basis"]),
            stil_off: stil(crate::id("stil_offensiv")), stil_def: stil(crate::id("stil_defensiv")),
        }
    })
}

/// One player in the match: index, side, minutes, role profile, family values.
struct Sp { p: usize, side: u8, min: f32, prof: [f32; NF], wert: [f32; NF], gk: bool, menge: Menge }
/// How his values move the number of his actions: a factor of his own and the exponent on value / mean per family. In the
/// old way (saves from before) both are the same for everyone.
struct Menge { mal: [f32; NF], exp: [f32; NF] }
impl Menge {
    fn von(w: &World, p: usize, slot: &str) -> Menge {
        match crate::verhalten::menge(w, p, slot) { Some((mal, exp)) => Menge { mal, exp }, None => Menge { mal: [1.0; NF], exp: [cfg().exp; NF] } }
    }
    /// `mittel`: the value the others have. More of it means fewer balls lost, else more of the action.
    fn faktor(&self, f: usize, wert: f32, mittel: f32) -> f32 {
        let r = if f == F_BALLV { mittel / wert.max(1.0) } else { wert / mittel };
        self.mal[f] * r.powf(self.exp[f]).clamp(cfg().fmin, cfg().fmax)
    }
}
/// Base, slope on his value and slope on his value against the opponent's, per action with a success rate.
fn erfolg_zahlen(w: &World, f: usize) -> (f32, f32, f32) { (w.verhalten > 0).then(|| crate::verhalten::erfolg(f)).flatten().or(cfg().erfolg[f]).unwrap() }

fn familienwerte(w: &World, p: usize) -> [f32; NF] {
    let c = cfg();
    let pl = &w.players[p];
    let mut a = [pl.ovr; NF];
    if pl.attrs.len() == 25 { for f in 0..NF { let ix = &c.werte[f]; if !ix.is_empty() { a[f] = ix.iter().map(|&i| pl.attrs[i]).sum::<f32>() / ix.len() as f32; } } }
    a
}

/// The role profile of a player's position group times his own playing style: a fixed factor per player and family
/// (lognormal, mean 1), so players of one position differ the way real ones do, and the same ones stay dribblers or crossers.
/// With the new way to play (World::verhalten) his type says what he looks for (verhalten.rs), chance only a little.
fn profil_von(w: &World, p: usize, slot: &str, t: &crate::verhalten::Tafel) -> [f32; NF] {
    let c = cfg();
    let pl = &w.players[p];
    let gr = crate::scoutbericht::gruppe(if w.verhalten > 0 { slot } else { &pl.pos });
    let mut prof = c.profil.iter().find(|x| x.0 == gr).map(|x| x.1).unwrap_or([1.0; NF]);
    let mut rng = Rng(pl.id as u64 * 0x2545_F491 + 0x51ED);
    let sd = if w.verhalten > 0 { crate::verhalten::streuung() } else { c.spielweise };
    for x in prof.iter_mut() { *x *= (rng.gauss(sd) - sd * sd / 2.0).exp(); }
    if let Some(n) = (w.verhalten > 0).then(|| crate::verhalten::neigung(w, p, slot, t)).flatten() { for (x, n) in prof.iter_mut().zip(n) { *x *= n; } }
    prof
}
/// How likely a player gets to the ball in the box after a corner.
pub fn kopf_gewicht(w: &World, p: usize, slot: &str, t: &crate::verhalten::Tafel) -> f32 {
    if w.players[p].pos == "GK" { return 0.0; }
    profil_von(w, p, slot, t)[F_KOPF] * (familienwerte(w, p)[F_KOPF] / 70.0).powf(cfg().exp)
}
/// A lognormal xG around `mittel` (mean kept), clamped.
fn xg_ziehen(rng: &mut Rng, mittel: f32) -> f32 {
    let c = cfg();
    (mittel * (rng.gauss(c.xg_sd)).exp() / (c.xg_sd * c.xg_sd / 2.0).exp()).clamp(c.xg_min, c.xg_max)
}
fn binomial(rng: &mut Rng, n: u32, p: f32) -> u32 { (0..n).filter(|_| rng.chance(p)).count() as u32 }

/// The statistics of a played detailed match (both sides). Empty for summary-level matches (no minutes).
/// Goals stay as the match drew them; each becomes a shot with an xG, and shots without a goal fill the team's expected
/// goals, so over a league goals ≈ xG while good finishers beat their xG (they are picked as scorers more often).
/// After an intervention in minute `ab` (0: the whole match) the shots up to it stay as they were, only the rest is drawn.
pub struct Ablauf { pub ab: u8, /// Goal rates of both sides for a whole match.
    pub rate: [f32; 2], /// Weights of the kinds of chances per side (empty: as in statistik.toml).
    pub misch: [Vec<f32>; 2] }
impl Ablauf { pub fn voll(res: &MatchResult, ab: u8) -> Ablauf { Ablauf { ab, rate: [res.lh, res.la], misch: [vec![], vec![]] } } }
/// The statistics and shots of a match, see Ablauf for a match under way.
pub fn spiel(w: &World, res: &MatchResult, rng: &mut Rng, lauf: &Ablauf) -> (Vec<(usize, Stat)>, Vec<Schuss>) {
    if res.minutes.is_empty() { return (vec![], vec![]); }
    let mut schuesse: Vec<Schuss> = vec![];
    let ab = lauf.ab;
    // when a player was on the pitch: from kick-off or his substitution to the end, his substitution off or a red card
    let fenster = |p: usize| -> (u8, u8) {
        let ein = res.events.iter().find(|e| e.kind == 5 && e.pid2 == Some(p)).map_or(1, |e| e.min.max(1));
        let aus = res.events.iter().filter(|e| (e.kind == 5 || e.kind == 3) && e.pid == p).map(|e| e.min).min().unwrap_or(90);
        (ein, aus.max(ein))
    };
    let c = cfg();
    let side_of = |p: usize| -> u8 {
        if res.xi_h.iter().any(|x| x.1 == p) { 0 } else if res.xi_a.iter().any(|x| x.1 == p) { 1 }
        else { res.events.iter().find(|e| e.kind == 5 && e.pid2 == Some(p)).map_or(0, |e| e.side) }
    };
    let tafel = [crate::verhalten::tafel(w, res.h, res.a), crate::verhalten::tafel(w, res.a, res.h)];
    let mut sp: Vec<Sp> = res.minutes.iter().map(|&(p, m)| {
        let (side, slot) = (side_of(p), crate::verhalten::platz(w, res, p));
        Sp { p, side, min: m as f32, prof: profil_von(w, p, slot, &tafel[side as usize]), wert: familienwerte(w, p), gk: w.players[p].pos == "GK", menge: Menge::von(w, p, slot) }
    }).collect();
    let mut st: Vec<Stat> = sp.iter().map(|_| vec![0; N]).collect();
    for (i, s) in sp.iter().enumerate() { st[i][MIN] = s.min as u32; st[i][SPIELE] = 1; }
    // minutes-weighted team means per family
    let mittel = |side: u8, f: usize| -> f32 {
        let (mut s, mut n) = (0.0, 0.0);
        for x in sp.iter().filter(|x| x.side == side && !x.gk) { s += x.wert[f] * x.min; n += x.min; }
        if n > 0.0 { s / n } else { 70.0 }
    };
    let mw: [[f32; NF]; 2] = [std::array::from_fn(|f| mittel(0, f)), std::array::from_fn(|f| mittel(1, f))];
    // the man opposite (verhalten.rs): how much better in tackling and in dribbling he is than one of his position usually is
    let neu = w.verhalten > 0;
    let platz: Vec<&str> = sp.iter().map(|x| crate::verhalten::platz(w, res, x.p)).collect();
    let gegen: Vec<[f32; 2]> = if !neu { vec![[0.0; 2]; sp.len()] } else { sp.iter().zip(&platz).map(|(x, s)| {
        let (mut d, mut n) = ([0.0; 2], 0.0);
        for (y, t) in sp.iter().zip(&platz).filter(|(y, t)| y.side != x.side && y.min > 0.0 && w.players[y.p].attrs.len() == 25 && crate::verhalten::gegenueber(s).contains(t)) {
            let u = crate::verhalten::ueblich(t);
            for (k, f) in [F_TACKL, F_DRIBB].into_iter().enumerate() { d[k] += y.min * (y.wert[f] - u[k] * mw[y.side as usize][f]); }
            n += y.min;
        }
        if n > 0.0 { d.map(|x| x / n) } else { d }
    }).collect() };
    let (duell, menge) = crate::verhalten::gegenspieler();
    if neu { for (x, d) in sp.iter_mut().zip(&gegen) {
        // past a strong defender he tries it less often, against a strong dribbler there is more to tackle
        let f = |d: f32| (menge * d / 10.0).clamp(-0.2, 0.2).exp();
        for k in [F_DRIBB, F_PROGL] { x.menge.mal[k] /= f(d[0]); }
        x.menge.mal[F_TACKL] *= f(d[1]);
    } }
    let anteil = |x: &Sp, f: usize| -> f32 {
        x.prof[f] * x.menge.faktor(f, x.wert[f], mw[x.side as usize][f].max(1.0)) * x.min / 90.0
    };
    let summe = |side: u8, f: usize| -> f32 { sp.iter().filter(|x| x.side == side).map(|x| anteil(x, f)).sum::<f32>().max(1e-6) };
    let poss = [res.possession.clamp(20, 80) as f32 / 50.0, (100 - res.possession.clamp(20, 80)) as f32 / 50.0];
    let stil = [w.clubs[res.h].style, w.clubs[res.a].style];
    let tech = [(mw[0][F_PAESSE] / c.tech_basis).min(1.1), (mw[1][F_PAESSE] / c.tech_basis).min(1.1)];
    let fehl = w.wetter_faktor(res.h, res.a, crate::wetter::Wirkung::Fehlpaesse);
    let erfolg = |f: usize, v: f32, gegen: f32| -> f32 { let (b, a, bb) = erfolg_zahlen(w, f); (b + a * (v - 70.0) / 10.0 + bb * (v - gegen) / 10.0).clamp(0.05, 0.97) };
    // who does how much of it, stretch by stretch with the score and the men on the pitch
    let (je, lage) = if !neu { (vec![], [[1.0; NF]; 2]) } else {
        let m: Vec<crate::verhalten::Mann> = sp.iter().zip(&platz).map(|(x, s)| {
            let von = res.events.iter().find(|e| e.kind == 5 && e.pid2 == Some(x.p)).map_or(0.0, |e| e.min as f32);
            let bis = fenster(x.p).1 as f32;
            crate::verhalten::Mann { side: x.side, von, bis, anteil: (x.min / (bis - von).max(1.0)).min(1.0), gewicht: if x.min > 0.0 { std::array::from_fn(|f| anteil(x, f) * 90.0 / x.min) } else { [0.0; NF] }, gruppe: crate::scoutbericht::gruppe(s) }
        }).collect();
        crate::verhalten::verteilung(res, &m)
    };
    // mass actions, once per match: each player Poisson(team rate × his share)
    for side in 0..2u8 {
        let s = side as usize;
        let o = 1 - s;
        for f in [F_PAESSE, F_PROGP, F_PROGL, F_DRIBB, F_FLANK, F_STRAF, F_TACKL, F_ABGEF, F_KLAER, F_FOULS, F_BALLV] {
            let mut rate = c.rate[f];
            rate *= match f {
                F_PAESSE | F_PROGP => poss[s].powf(c.poss_exp),
                F_PROGL | F_DRIBB | F_STRAF => poss[s].sqrt(),
                F_TACKL | F_ABGEF | F_KLAER => poss[o],
                _ => 1.0,
            };
            if f == F_PAESSE { rate *= 0.8 + 0.2 * tech[s]; }
            if w.verhalten > 0 { rate *= tafel[s].team[f]; }
            rate *= match stil[s] { 1 => c.stil_off[f], -1 => c.stil_def[f], _ => 1.0 };
            let sum = summe(side, f);
            for (i, x) in sp.iter().enumerate().filter(|(_, x)| x.side == side) {
                let n = rng.poisson(rate * if neu { je[i][f] } else { anteil(x, f) / sum });
                if n == 0 { continue; }
                let v = x.wert[f];
                match f {
                    F_PAESSE => { st[i][PAESSE] += n; st[i][PAESSE_OK] += binomial(rng, n, 1.0 - (1.0 - erfolg(F_PAESSE, v, mw[o][F_TACKL])) * fehl); }
                    F_PROGP => { st[i][PROG_PAESSE] += n; st[i][PAESSE] += n; st[i][PAESSE_OK] += binomial(rng, n, 1.0 - (1.0 - erfolg(F_PROGP, v, mw[o][F_ABGEF])) * fehl); }
                    F_PROGL => st[i][PROG_LAEUFE] += n,
                    F_DRIBB => { st[i][DRIBB] += n; st[i][DRIBB_OK] += binomial(rng, n, erfolg(F_DRIBB, v, mw[o][F_TACKL] + duell * gegen[i][0])); }
                    F_FLANK => { st[i][FLANKEN] += n; st[i][FLANKEN_OK] += binomial(rng, n, erfolg(F_FLANK, v, mw[o][F_KLAER])); }
                    F_STRAF => st[i][STRAFRAUM] += n,
                    F_TACKL => { st[i][TACKL] += n; st[i][TACKL_OK] += binomial(rng, n, erfolg(F_TACKL, v, mw[o][F_DRIBB] + duell * gegen[i][1])); }
                    F_ABGEF => st[i][ABGEF] += n,
                    F_KLAER => st[i][KLAER] += n,
                    F_FOULS => st[i][FOULS] += n,
                    _ => st[i][BALLVERL] += n,
                }
            }
        }
    }
    // aerial duels are shared: every duel has a winner on one side and a loser on the other
    let hoch = if w.verhalten > 0 { (tafel[0].team[F_KOPF] + tafel[1].team[F_KOPF]) / 2.0 } else { 1.0 };
    let duelle = rng.poisson(2.0 * c.rate[F_KOPF] * hoch * (1.2 - 0.2 * (tech[0] + tech[1]) / 2.0));
    let gew = |side: u8| -> Vec<f32> { sp.iter().map(|x| if x.side == side { anteil(x, F_KOPF) } else { 0.0 }).collect() };
    let (g0, g1) = (gew(0), gew(1));
    if g0.iter().sum::<f32>() > 0.0 && g1.iter().sum::<f32>() > 0.0 {
        for _ in 0..duelle {
            let (i, j) = (rng.weighted(&g0), rng.weighted(&g1));
            st[i][KOPF] += 1; st[j][KOPF] += 1;
            let p = erfolg(F_KOPF, sp[i].wert[F_KOPF], sp[j].wert[F_KOPF]);
            if rng.chance(p) { st[i][KOPF_OK] += 1; } else { st[j][KOPF_OK] += 1; }
        }
    }
    // cards from the match events
    for e in &res.events { if let Some(i) = sp.iter().position(|x| x.p == e.pid) { match e.kind { 2 => st[i][GELB] += 1, 3 => st[i][ROT] += 1, 1 => st[i][EIGENTORE] += 1, _ => {} } } }
    // the goalkeeper of each side: the keeper with most minutes
    let tw = |side: u8| sp.iter().enumerate().filter(|(_, x)| x.side == side && x.gk).max_by(|a, b| a.1.min.partial_cmp(&b.1.min).unwrap()).map(|(i, _)| i);
    let keeper = [tw(0), tw(1)];
    // chances: the goals first, then the shots without a goal until the side's expected goals are reached
    for side in 0..2u8 {
        let s = side as usize;
        let o = 1 - s;
        let ziel = c.ziel_f * lauf.rate[s] * lage[s][F_SCHUSS] * (1.0 + rng.gauss(c.team_sd)).max(0.2);
        let mut xg_summe = 0.0f32;
        let wahl = |rng: &mut Rng, f: usize, ohne: Option<usize>| -> Option<usize> {
            let wv: Vec<f32> = sp.iter().enumerate().map(|(i, x)| if x.side == side && Some(i) != ohne && !x.gk { anteil(x, f) } else { 0.0 }).collect();
            (wv.iter().sum::<f32>() > 0.0).then(|| rng.weighted(&wv))
        };
        for x in res.schuesse.iter().filter(|x| x.side == side && x.min <= ab) {
            let Some(i) = sp.iter().position(|y| y.p == x.pid) else { continue };
            st[i][SCHUESSE] += 1; st[i][XG] += x.xg as u32;
            if let Some(j) = x.vor.and_then(|v| sp.iter().position(|y| y.p == v)) { st[j][SCHLUESSEL] += 1; st[j][XA] += x.xg as u32; if x.aus == TOR { st[j][VORLAGEN] += 1; } }
            let psxg = ((x.xg as f32 * c.k) as u32).min(980);
            match x.aus {
                TOR => { st[i][AUFS_TOR] += 1; st[i][TORE] += 1; if let Some(g) = keeper[o] { st[g][GEGENTORE] += 1; st[g][PSXG] += psxg; } }
                GEHALTEN => { st[i][AUFS_TOR] += 1; if let Some(g) = keeper[o] { st[g][PARADEN] += 1; st[g][PSXG] += psxg; } }
                GEBLOCKT_S => {
                    st[i][GEBLOCKT] += 1;
                    let wb: Vec<f32> = sp.iter().map(|y| if y.side as usize == o && !y.gk { y.prof[F_BLOCKS] * y.min / 90.0 } else { 0.0 }).collect();
                    if wb.iter().sum::<f32>() > 0.0 { let b = rng.weighted(&wb); st[b][BLOCKS] += 1; }
                }
                _ => {}
            }
            schuesse.push(x.clone());
        }
        for e in res.events.iter().filter(|e| e.side == side && e.kind == 0 && e.min > ab) {
            let Some(i) = sp.iter().position(|x| x.p == e.pid) else { continue };
            // the kind of chance by its share, its xG and how well it suits the scorer
            let wa: Vec<f32> = c.arten.iter().map(|a| a.anteil * a.xg * sp[i].prof[a.schuetze].max(0.05)).enumerate().map(|(i, w)| if crate::standards::schuetzen_art(i).is_some() { 0.0 } else { w * lauf.misch[s].get(i).copied().unwrap_or(1.0) }).collect();
            // a set piece the match drew (standards.rs), else a move from open play
            let standard = res.standard_tore.iter().find(|x| (x.0, x.1, x.2) == (e.min, side, e.pid)).map(|x| x.3 as usize - 1);
            let ai = standard.unwrap_or_else(|| rng.weighted(&wa));
            let art = &c.arten[ai];
            // a goal tends to come from a better chance: of three draws the one picked by its size
            let k: Vec<f32> = (0..3).map(|_| xg_ziehen(rng, art.xg)).collect();
            let xg = if crate::standards::ist_elfmeter(ai) { art.xg } else { k[rng.weighted(&k)] };
            xg_summe += xg;
            st[i][SCHUESSE] += 1; st[i][AUFS_TOR] += 1; st[i][TORE] += 1; st[i][XG] += (xg * 1000.0) as u32;
            schuesse.push(Schuss { min: e.min, side, pid: e.pid, xg: (xg * 1000.0) as u16, aus: TOR, art: ai as u8 + 1, vor: e.pid2 });
            if let Some(j) = e.pid2.and_then(|a| sp.iter().position(|x| x.p == a)) { st[j][VORLAGEN] += 1; st[j][SCHLUESSEL] += 1; st[j][XA] += (xg * 1000.0) as u32; }
            if let Some(g) = keeper[o] { st[g][GEGENTORE] += 1; st[g][PSXG] += ((xg * c.k).min(0.98) * 1000.0) as u32; }
        }
        // own goals of the other side count against this side's keeper
        if let Some(g) = keeper[s] { st[g][GEGENTORE] += res.events.iter().filter(|e| e.side as usize == o && e.kind == 1).count() as u32; }
        let mindest = rng.poisson(c.weitere_min);
        // a match under way: the shots of a whole match are drawn, those of the minutes played fall away
        xg_summe += res.schuesse.iter().filter(|x| x.side == side && x.min <= ab && x.aus == TOR).map(|x| x.xg as f32 / 1000.0).sum::<f32>();
        // the penalties here are the missed ones, twice as many as an average taker misses (he keeps half of them below)
        let wa: Vec<f32> = c.arten.iter().enumerate().map(|(i, a)| a.anteil * lauf.misch[s].get(i).copied().unwrap_or(1.0) * if crate::standards::ist_elfmeter(i) { 2.0 * (1.0 - a.xg) * crate::standards::vergeben() } else { 1.0 }).collect();
        let club = if side == 0 { res.h } else { res.a };
        let elf = |side: u8, min: u8| crate::szene::elf_um(res, side, min as f32).into_iter().flatten().collect::<Vec<usize>>();
        let mut n = 0;
        while (xg_summe < ziel || n < mindest) && n < 40 {
            n += 1;
            let ai = rng.weighted(&wa);
            let art = &c.arten[ai];
            // a set piece belongs to its taker while he is on the pitch
            let wann = rng.int(1, 90) as u8;
            let nr = crate::standards::schuetzen_art(ai).and_then(|a| w.standard_schuetze(club, &elf(side, wann), a)).and_then(|p| sp.iter().position(|x| x.p == p));
            let elfer = crate::standards::ist_elfmeter(ai);
            let (i, min) = match nr.filter(|_| crate::standards::schiesst_selbst(ai)) {
                Some(i) => (i, wann),
                None => { let Some(i) = wahl(rng, art.schuetze, nr) else { break }; let (ein, aus) = fenster(sp[i].p); (i, rng.int(ein as i32, aus as i32) as u8) }
            };
            // the better the taker, the fewer penalties he misses
            if elfer && !rng.chance((1.0 - w.elfmeter_quote(sp[i].p, &elf(o as u8, wann))) / (1.0 - art.xg) / 2.0) { continue; }
            let xg = if elfer { art.xg } else { xg_ziehen(rng, art.xg) };
            xg_summe += xg;
            if min <= ab { continue; }
            st[i][SCHUESSE] += 1; st[i][XG] += (xg * 1000.0) as u32;
            schuesse.push(Schuss { min, side, pid: sp[i].p, xg: (xg * 1000.0) as u16, aus: DANEBEN, art: ai as u8 + 1, vor: None });
            if let Some(vf) = art.vorbereiter { if rng.chance(c.vorlage_quote) { if let Some(j) = nr.filter(|j| *j != i).or_else(|| wahl(rng, vf, Some(i))) { st[j][SCHLUESSEL] += 1; st[j][XA] += (xg * 1000.0) as u32; schuesse.last_mut().unwrap().vor = Some(sp[j].p); } } }
            if rng.chance(art.block) {
                st[i][GEBLOCKT] += 1;
                let wb: Vec<f32> = sp.iter().map(|x| if x.side as usize == o && !x.gk { x.prof[F_BLOCKS] * x.min / 90.0 } else { 0.0 }).collect();
                if wb.iter().sum::<f32>() > 0.0 { let b = rng.weighted(&wb); st[b][BLOCKS] += 1; }
                schuesse.last_mut().unwrap().aus = GEBLOCKT_S;
                continue;
            }
            let fin = sp[i].wert[F_SCHUSS];
            if rng.chance((art.tor + c.tor_je10 * (fin - 70.0) / 10.0).clamp(0.1, 0.8)) {
                st[i][AUFS_TOR] += 1;
                schuesse.last_mut().unwrap().aus = GEHALTEN;
                if let Some(g) = keeper[o] { st[g][PARADEN] += 1; st[g][PSXG] += ((xg * c.k).min(0.98) * 1000.0) as u32; }
            }
        }
    }
    schuesse.sort_by_key(|x| x.min);
    (sp.iter().map(|x| x.p).zip(st).collect(), schuesse)
}

/// Konzept 5.2: a player of a summary-level league has no match trace; his season is projected when someone looks:
/// minutes from his place in the squad (regular 88 % of the matches, rotation 50 %, else 15 %) and the team's matches,
/// every number from his role profile and values as a rate per 90, with a fixed noise per player and season (the same
/// number every time, larger with few minutes). Quotes from the success model against an average opponent.
pub fn hochrechnen(w: &World, p: usize) -> Stat { hochrechnen_saison(w, p, None) }
/// Konzept 5.4: the season before the career, estimated the same way over a whole season (no real figures exist), so
/// scouting has numbers from day one. Never stored: drawn with a fixed noise each time it is looked at.
pub fn vorsaison_geschaetzt(w: &World, p: usize) -> Stat {
    let l = if w.players[p].team >= 0 { w.clubs[w.players[p].team as usize].league } else { return vec![0; N] };
    if l >= w.leagues.len() { return vec![0; N]; }
    let n = w.leagues[l].teams.len().saturating_sub(1) as f32 * 2.0;
    hochrechnen_saison(w, p, Some(n))
}
fn hochrechnen_saison(w: &World, p: usize, spiele_vorgabe: Option<f32>) -> Stat {
    let c = cfg();
    let pl = &w.players[p];
    let mut s = vec![0u32; N];
    if pl.team < 0 { return s; }
    let club = pl.team as usize;
    let l = w.clubs[club].league;
    if l >= w.leagues.len() { return s; }
    let spiele = spiele_vorgabe.unwrap_or_else(|| w.leagues[l].fixtures.iter().filter(|f| f.hg >= 0 && (f.h == club || f.a == club)).count() as f32);
    let mut kader: Vec<usize> = w.clubs[club].squad.iter().copied().filter(|&q| w.players[q].youth == 0).collect();
    kader.sort_by(|a, b| w.players[*b].ovr.partial_cmp(&w.players[*a].ovr).unwrap());
    let rang = kader.iter().position(|&q| q == p).unwrap_or(kader.len());
    // one keeper plays: the best; the others hardly
    let quote = if pl.pos == "GK" { if kader.iter().find(|&&q| w.players[q].pos == "GK") == Some(&p) { 0.95 } else { 0.05 } } else if rang < 12 { 0.88 } else if rang < 17 { 0.5 } else { 0.15 };
    let einsaetze = (spiele * quote).round();
    let min = einsaetze * if quote >= 0.8 { 84.0 } else { 55.0 };
    if min <= 0.0 { return s; }
    let t = crate::verhalten::tafel(w, club, usize::MAX);
    let prof = profil_von(w, p, &pl.pos, &t);
    let wert = familienwerte(w, p);
    let mittel = 70.0f32.max(crate::statistik::liga_staerke(w, l) - 2.0);
    let menge = Menge::von(w, p, &pl.pos);
    let wf = |f: usize| -> f32 { menge.faktor(f, wert[f], mittel) };
    let mut rng = Rng(pl.id as u64 * 0x9E37 + w.season as u64 * 0x85EB + spiele_vorgabe.is_some() as u64 * 0x5151);
    let rausch = |rng: &mut Rng| (1.0 + rng.gauss(0.25 / (min / 90.0).sqrt().max(0.3))).max(0.0);
    let je90 = |f: usize| c.rate[f] * if w.verhalten > 0 { t.team[f] } else { 1.0 } * prof[f] * wf(f) / 10.5;
    let mut zahl = |rng: &mut Rng, f: usize| -> u32 { (je90(f) * min / 90.0 * rausch(rng)).round() as u32 };
    let erfolg = |f: usize| -> f32 { let (b, a, _) = erfolg_zahlen(w, f); (b + a * (wert[f] - 70.0) / 10.0).clamp(0.05, 0.97) };
    s[MIN] = min as u32;
    s[SPIELE] = einsaetze as u32;
    s[PAESSE] = zahl(&mut rng, F_PAESSE); s[PAESSE_OK] = (s[PAESSE] as f32 * erfolg(F_PAESSE)) as u32;
    s[PROG_PAESSE] = zahl(&mut rng, F_PROGP); s[PROG_LAEUFE] = zahl(&mut rng, F_PROGL);
    s[DRIBB] = zahl(&mut rng, F_DRIBB); s[DRIBB_OK] = (s[DRIBB] as f32 * erfolg(F_DRIBB)) as u32;
    s[FLANKEN] = zahl(&mut rng, F_FLANK); s[FLANKEN_OK] = (s[FLANKEN] as f32 * erfolg(F_FLANK)) as u32;
    s[STRAFRAUM] = zahl(&mut rng, F_STRAF);
    s[TACKL] = zahl(&mut rng, F_TACKL); s[TACKL_OK] = (s[TACKL] as f32 * erfolg(F_TACKL)) as u32;
    s[ABGEF] = zahl(&mut rng, F_ABGEF); s[KLAER] = zahl(&mut rng, F_KLAER); s[FOULS] = zahl(&mut rng, F_FOULS); s[BALLVERL] = zahl(&mut rng, F_BALLV);
    s[KOPF] = zahl(&mut rng, F_KOPF); s[KOPF_OK] = (s[KOPF] as f32 * erfolg(F_KOPF)) as u32;
    // shots and xG: the team's expected goals spread by the shot profile (an eleven sums to about 10,5 profile units)
    let team_xg = 1.35;
    let xg = team_xg * prof[F_SCHUSS] * wf(F_SCHUSS) / 10.5 * min / 90.0 * rausch(&mut rng);
    s[XG] = (xg * 1000.0) as u32;
    s[SCHUESSE] = (xg / 0.105).round() as u32;
    s[AUFS_TOR] = (s[SCHUESSE] as f32 * (0.36 + c.tor_je10 * (wert[F_SCHUSS] - 70.0) / 10.0).clamp(0.2, 0.6)) as u32;
    s[TORE] = pl.goals.max((xg * (1.0 + 0.04 * (wert[F_SCHUSS] - 70.0) / 10.0) * rausch(&mut rng)).round() as u16) as u32;
    let xa = team_xg * prof[F_SCHLUESSEL] * wf(F_SCHLUESSEL) / 10.5 * 0.75 * min / 90.0 * rausch(&mut rng);
    s[XA] = (xa * 1000.0) as u32;
    s[SCHLUESSEL] = (xa / 0.105).round() as u32;
    s[VORLAGEN] = pl.assists.max((xa * rausch(&mut rng)).round() as u16) as u32;
    s[GELB] = if spiele_vorgabe.is_some() { (min / 90.0 * 0.18 * prof[F_FOULS] * rausch(&mut rng)).round() as u32 } else { pl.yellow as u32 };
    if spiele_vorgabe.is_some() {
        s[TORE] = (xg * (1.0 + 0.04 * (wert[F_SCHUSS] - 70.0) / 10.0) * rausch(&mut rng)).round() as u32;
        s[VORLAGEN] = (xa * rausch(&mut rng)).round() as u32;
    } else if let Some(x) = pl.profil.ligen.iter().find(|x| x.l as usize == l && x.apps > 0) {
        // the goals and assists are known from the match reports (world.rs bericht_zaehlen), only the rest is projected
        (s[TORE], s[VORLAGEN]) = (x.goals as u32, x.assists as u32);
        s[SCHUESSE] = s[SCHUESSE].max(s[TORE]);
        s[AUFS_TOR] = s[AUFS_TOR].clamp(s[TORE], s[SCHUESSE]);
    }
    if pl.pos == "GK" {
        let gegen = 1.35 * min / 90.0;
        s[GEGENTORE] = (gegen * rausch(&mut rng)).round() as u32;
        s[PSXG] = (gegen * 1000.0) as u32;
        s[PARADEN] = (gegen * 2.1 * rausch(&mut rng)).round() as u32;
    }
    s
}

/// Imported careers (altimport.rs, Fabian 24.11.): the old matches left season totals (games, goals, assists, grades)
/// but no trace. The missing games in a detailed league get numbers like the projection (role profile, values, fixed
/// noise), scaled to the real games, with the real goals and assists. Returns the number of players filled.
pub fn nachtragen(w: &mut World) -> usize {
    let mut n = 0;
    for p in 0..w.players.len() {
        let mut neu = false;
        for i in 0..w.players[p].profil.ligen.len() {
            let ls = w.players[p].profil.ligen[i].clone();
            let l = ls.l as usize;
            if l >= w.leagues.len() || w.leagues[l].detail > 1 { continue; }
            let fehlt = (ls.apps as u32).saturating_sub(get(&ls.st, SPIELE));
            if fehlt == 0 { continue; }
            let voll = w.leagues[l].teams.len().saturating_sub(1) as f32 * 2.0;
            let mut s = hochrechnen_saison(w, p, Some(voll));
            if s.len() < N { s = vec![0; N]; }
            let f = fehlt as f32 / get(&s, SPIELE).max(1) as f32;
            for x in s.iter_mut() { *x = (*x as f32 * f).round() as u32; }
            if s[MIN] == 0 { s[MIN] = fehlt * 70; }
            s[SPIELE] = fehlt;
            s[TORE] = (ls.goals as u32).saturating_sub(get(&ls.st, TORE));
            s[VORLAGEN] = (ls.assists as u32).saturating_sub(get(&ls.st, VORLAGEN));
            s[SCHUESSE] = s[SCHUESSE].max(s[TORE]);
            s[AUFS_TOR] = s[AUFS_TOR].clamp(s[TORE], s[SCHUESSE]);
            for (ok, alle) in [(PAESSE_OK, PAESSE), (DRIBB_OK, DRIBB), (FLANKEN_OK, FLANKEN), (TACKL_OK, TACKL), (KOPF_OK, KOPF)] { s[ok] = s[ok].min(s[alle]); }
            add(&mut w.players[p].profil.ligen[i].st, &s);
            add(&mut w.players[p].profil.saison, &s);
            neu = true;
        }
        n += neu as usize;
    }
    n
}

/// Konzept 2.5: Einfluss per 90 in goals — danger created (npxG, xA, progression) plus danger prevented (won duels,
/// interceptions, blocks, saves above expectation) minus danger given away (ball losses, fouls). None under 90 minutes.
pub fn einfluss90(s: &Stat) -> Option<f32> {
    let m = get(s, MIN) as f32;
    if m < 90.0 { return None; }
    let g = |i| get(s, i) as f32;
    let e = |k: &str| crate::regeln::f("statistik", &format!("einfluss.{k}"));
    let wert = g(XG) / 1000.0 + e(crate::id("xa")) * g(XA) / 1000.0 + e("prog_pass") * g(PROG_PAESSE) + e("prog_lauf") * g(PROG_LAEUFE)
        + e(crate::id("tackling")) * g(TACKL_OK) + e(crate::id("abgefangen")) * g(ABGEF) + e(crate::id("block")) * g(BLOCKS)
        + (g(PSXG) / 1000.0 - g(GEGENTORE)) - e(crate::id("ballverlust")) * g(BALLVERL) - e(crate::id("foul")) * g(FOULS);
    Some(wert * 90.0 / m)
}

/// A count per 90 minutes (xG-type values in goals); None under 90 minutes.
pub fn pro90(s: &Stat, i: usize) -> Option<f32> { je90(s, i) }
fn je90(s: &Stat, i: usize) -> Option<f32> { let m = get(s, MIN) as f32; (m >= 90.0).then(|| get(s, i) as f32 * if i == XG || i == XA || i == PSXG { 0.001 } else { 1.0 } * 90.0 / m) }
fn quote(s: &Stat, a: usize, b: usize, mindest: u32) -> Option<f32> { (get(s, b) >= mindest).then(|| get(s, a) as f32 / get(s, b) as f32 * 100.0) }
/// One key number of a position group: text key (ui.stat.*), its value per 90 or as a quote, whether it is a quote.
pub type Kern = (&'static str, fn(&Stat) -> Option<f32>, bool);
/// Konzept Spielerstatistiken 7.1/8.2: the six numbers that count for a position group, the core one first.
pub fn kernzahlen(gr: &str) -> Vec<Kern> {
    match gr {
        "tw" => vec![("psxg_minus_gt", |s| je90(s, PSXG).map(|x| x - je90(s, GEGENTORE).unwrap_or(0.0)), false), (crate::id("paraden"), |s| je90(s, PARADEN), false),
            ("paraden_quote", |s| (get(s, PARADEN) + get(s, GEGENTORE) >= 15).then(|| get(s, PARADEN) as f32 / (get(s, PARADEN) + get(s, GEGENTORE)) as f32 * 100.0), true),
            (crate::id("passquote"), |s| quote(s, PAESSE_OK, PAESSE, 30), true), (crate::id("einfluss"), einfluss90, false)],
        "iv" => vec![("kopfball_quote", |s| quote(s, KOPF_OK, KOPF, 30), true), (crate::id("abgefangen"), |s| je90(s, ABGEF), false), (crate::id("tacklings"), |s| je90(s, TACKL), false),
            (crate::id("klaerungen"), |s| je90(s, KLAER), false), ("prog_paesse", |s| je90(s, PROG_PAESSE), false), (crate::id("einfluss"), einfluss90, false)],
        "av" => vec![("prog_laeufe", |s| je90(s, PROG_LAEUFE), false), (crate::id("flanken"), |s| je90(s, FLANKEN), false), (crate::id("xa"), |s| je90(s, XA), false),
            (crate::id("tacklings"), |s| je90(s, TACKL), false), (crate::id("abgefangen"), |s| je90(s, ABGEF), false), (crate::id("einfluss"), einfluss90, false)],
        "dm" | "zm" => vec![("prog_paesse", |s| je90(s, PROG_PAESSE), false), (crate::id("passquote"), |s| quote(s, PAESSE_OK, PAESSE, 30), true), (crate::id("paesse"), |s| je90(s, PAESSE), false),
            (crate::id("tacklings"), |s| je90(s, TACKL), false), (crate::id("abgefangen"), |s| je90(s, ABGEF), false), (crate::id("einfluss"), einfluss90, false)],
        "om" | "fl" => vec![(crate::id("xa"), |s| je90(s, XA), false), (crate::id("schluesselpaesse"), |s| je90(s, SCHLUESSEL), false), (crate::id("xg"), |s| je90(s, XG), false),
            (crate::id("dribblings"), |s| je90(s, DRIBB), false), ("prog_laeufe", |s| je90(s, PROG_LAEUFE), false), (crate::id("einfluss"), einfluss90, false)],
        _ => vec![(crate::id("xg"), |s| je90(s, XG), false), (crate::id("schuesse"), |s| je90(s, SCHUESSE), false), (crate::id("strafraum"), |s| je90(s, STRAFRAUM), false),
            (crate::id("xa"), |s| je90(s, XA), false), ("kopfball_quote", |s| quote(s, KOPF_OK, KOPF, 20), true), (crate::id("einfluss"), einfluss90, false)],
    }
}
/// The comparison group of a position group in a league: league figures of the detailed matches (at least 900 minutes,
/// earlier in the season 45 % of the most-used player's), or the projections of a results-only league.
pub fn liga_vergleich(w: &World, l: usize, gr: &str) -> Vec<Stat> { liga_vergleich_spieler(w, l, gr).0.into_iter().map(|x| x.1).collect() }
/// The same group with the player of each figure, and the minutes it took to be in it.
pub fn liga_vergleich_spieler(w: &World, l: usize, gr: &str) -> (Vec<(usize, Stat)>, u32) {
    if l >= w.leagues.len() { return (vec![], 0); }
    let alle: Vec<(usize, Stat)> = if w.leagues[l].detail == 2 {
        w.leagues[l].teams.iter().flat_map(|&t| w.clubs[t].squad.iter().copied()).filter(|&q| crate::scoutbericht::gruppe(&w.players[q].pos) == gr).map(|q| (q, hochrechnen(w, q))).collect()
    } else {
        w.players.iter().enumerate().filter(|(_, q)| crate::scoutbericht::gruppe(&q.pos) == gr).filter_map(|(i, q)| q.profil.ligen.iter().find(|x| x.l as usize == l).map(|x| (i, x.st.clone()))).collect()
    };
    let hoechst = alle.iter().map(|s| get(&s.1, MIN)).max().unwrap_or(0);
    let schwelle = 900.min((hoechst as f32 * 0.45) as u32).max(90);
    (alle.into_iter().filter(|s| get(&s.1, MIN) >= schwelle).collect(), schwelle)
}
/// Percentile 0–100 of `wert` among the group's values (`weniger`: fewer is better). None with fewer than five.
pub fn perzentil(gruppe: &[Stat], f: fn(&Stat) -> Option<f32>, wert: f32, weniger: bool) -> Option<f32> {
    let v: Vec<f32> = gruppe.iter().filter_map(f).collect();
    if v.len() < 5 { return None; }
    let unter = v.iter().filter(|&&x| if weniger { x > wert } else { x < wert }).count() as f32 + 0.5 * v.iter().filter(|&&x| x == wert).count() as f32;
    Some((unter / v.len() as f32 * 100.0).clamp(0.0, 100.0))
}
/// A player's season figures as the scouts see them: his league figures, or projected for a results-only league.
pub fn saison_von(w: &World, p: usize) -> (Stat, bool) {
    let pl = &w.players[p];
    let l = if pl.team >= 0 { w.clubs[pl.team as usize].league } else { usize::MAX };
    if l < w.leagues.len() && w.leagues[l].detail == 2 && pl.profil.saison.is_empty() { return (hochrechnen(w, p), true); }
    (if l < w.leagues.len() { pl.in_liga(l).st } else { pl.profil.saison.clone() }, false)
}

/// Konzept 7.3 "Finde einen wie …": the players whose key numbers (per 90, scaled by the spread of all candidates) lie
/// closest to the model's, with similarity 0–100. Only candidates with the same position group and at least 450 minutes.
pub fn aehnliche(w: &World, vorbild: usize, kandidaten: &[usize], n: usize) -> Vec<(usize, f32)> {
    let gr = crate::scoutbericht::gruppe(&w.players[vorbild].pos);
    let kern = kernzahlen(gr);
    let vek = |p: usize| -> Option<Vec<f32>> {
        let (st, _) = saison_von(w, p);
        if get(&st, MIN) < 450 { return None; }
        kern.iter().map(|k| k.1(&st)).collect()
    };
    let Some(v0) = vek(vorbild) else { return vec![] };
    let alle: Vec<(usize, Vec<f32>)> = kandidaten.iter().copied().filter(|&q| q != vorbild && crate::scoutbericht::gruppe(&w.players[q].pos) == gr).filter_map(|q| vek(q).map(|v| (q, v))).collect();
    if alle.len() < 3 { return vec![]; }
    let sd: Vec<f32> = (0..v0.len()).map(|i| { let m = alle.iter().map(|x| x.1[i]).sum::<f32>() / alle.len() as f32; (alle.iter().map(|x| (x.1[i] - m).powi(2)).sum::<f32>() / alle.len() as f32).sqrt().max(1e-3) }).collect();
    let mut r: Vec<(usize, f32)> = alle.iter().map(|(q, v)| {
        let d = (0..v.len()).map(|i| ((v[i] - v0[i]) / sd[i]).powi(2) * if i == 0 { 2.0 } else { 1.0 }).sum::<f32>().sqrt();
        (*q, (100.0 * (-d / 3.0).exp()).clamp(0.0, 100.0))
    }).collect();
    r.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    r.truncate(n);
    r
}

/// A league's strength: the mean level of its clubs (Konzept 6.3 uses the regulars' role strength; the club level is its
/// cheap stand-in). shortcut: club level instead of regulars' role strength, switch once a weekly league figure exists.
pub fn liga_staerke(w: &World, l: usize) -> f32 {
    let t = &w.leagues[l].teams;
    if t.is_empty() { return 70.0; }
    t.iter().map(|&c| w.clubs[c].level).sum::<f32>() / t.len() as f32
}
/// Konzept 6.3: a value from league `von` as it would be in league `nach`. `art`: 0 attack (β 0,25), 1 progression (0,18),
/// 2 defence (0,08), 3 goalkeeper (0,15), 4 a quote in percent (−3 points per 10 strength points).
pub fn umrechnen(w: &World, wert: f32, von: usize, nach: usize, art: u8) -> f32 {
    if von >= w.leagues.len() || nach >= w.leagues.len() || von == nach { return wert; }
    let d = liga_staerke(w, von) - liga_staerke(w, nach);
    let beta = |k: &str| crate::regeln::f("statistik", &format!("umrechnung.{k}"));
    match art {
        4 => (wert + beta(crate::id("quote_je_10")) * d / 10.0).clamp(0.0, 100.0),
        _ => wert * (beta([crate::id("angriff"), crate::id("aufbau"), crate::id("abwehr"), crate::id("torwart")][art as usize]) * d / 10.0).exp(),
    }
}

// ---------------------------------------------------------------- the performance wheel (Leistungsrad)
/// One number of the wheel: text key (ui.stat.*), its area (index into rad_bereiche), the value per 90 or as a quote,
/// fewer is better, a quote in percent, adjusted for possession, kind for umrechnen (0 attack … 3 keeper, 4 quote).
#[derive(Clone, Copy)]
pub struct RadWert { pub key: &'static str, pub bereich: usize, pub f: fn(&Stat) -> Option<f32>, pub weniger: bool, pub quote: bool, pub besitz: bool, pub art: u8 }
const fn rw(key: &'static str, bereich: usize, f: fn(&Stat) -> Option<f32>, art: u8) -> RadWert { RadWert { key, bereich, f, weniger: false, quote: false, besitz: false, art } }
const fn rq(key: &'static str, bereich: usize, f: fn(&Stat) -> Option<f32>) -> RadWert { RadWert { key, bereich, f, weniger: false, quote: true, besitz: false, art: 4 } }
const fn rb(key: &'static str, bereich: usize, f: fn(&Stat) -> Option<f32>) -> RadWert { RadWert { key, bereich, f, weniger: false, quote: false, besitz: true, art: 2 } }
fn abwehraktionen(s: &Stat) -> Option<f32> { let m = get(s, MIN) as f32; (m >= 90.0).then(|| (get(s, TACKL) + get(s, ABGEF) + get(s, BLOCKS) + get(s, KLAER)) as f32 * 90.0 / m) }
fn paraden_quote(s: &Stat) -> Option<f32> { let n = get(s, PARADEN) + get(s, GEGENTORE); (n >= 15).then(|| get(s, PARADEN) as f32 / n as f32 * 100.0) }
fn psxg_minus_gt(s: &Stat) -> Option<f32> { je90(s, PSXG).map(|x| x - je90(s, GEGENTORE).unwrap_or(0.0)) }
/// The areas of a wheel: text key (ui.stat.rad_bereich.*) and a fixed colour, the same in every theme and club colour.
pub fn rad_bereiche(gr: &str, kurz: bool) -> Vec<(&'static str, u32)> {
    match (gr == "tw", kurz) {
        (true, _) => vec![(crate::id("torverhinderung"), 0xE0564A), (crate::id("paraden"), 0xD9A520), (crate::id("spielaufbau"), 0x3B8FDA), (crate::id("strafraum"), 0x2EA866)],
        (false, false) => vec![(crate::id("abschluss"), 0xE0564A), (crate::id("vorbereitung"), 0xD9A520), (crate::id("ballfuehrung"), 0x3B8FDA), (crate::id("abwehr"), 0x2EA866)],
        (false, true) => vec![(crate::id("abschluss"), 0xE0564A), (crate::id("spielgestaltung"), 0xD9A520), (crate::id("progression"), 0x3B8FDA), (crate::id("ballsicherheit"), 0x8E6BD8), (crate::id("abwehr"), 0x2EA866), (crate::id("zweikampf"), 0x2BA3A0)],
    }
}
/// The numbers of the wheel for a position group, "Ausführlich" (16 for field players, 7 for keepers) or "Kurz" (the
/// numbers behind the 6 or 4 areas, each area ranked as a whole).
pub fn rad_kennzahlen(gr: &str, kurz: bool) -> Vec<RadWert> {
    if gr == "tw" {
        return vec![rw("psxg_minus_gt", 0, psxg_minus_gt, 3), rw(crate::id("einfluss"), 0, einfluss90, 3), rw(crate::id("paraden"), 1, |s| je90(s, PARADEN), 3), rq("paraden_quote", 1, paraden_quote),
            rq(crate::id("passquote"), 2, |s| quote(s, PAESSE_OK, PAESSE, 30)), rw(crate::id("paesse"), 2, |s| je90(s, PAESSE), 1), rw(crate::id("klaerungen"), 3, |s| je90(s, KLAER), 3)];
    }
    let abschluss = [rw(crate::id("tore"), 0, |s| je90(s, TORE), 0), rw(crate::id("xg"), 0, |s| je90(s, XG), 0), rw(crate::id("schuesse"), 0, |s| je90(s, SCHUESSE), 0), rw(crate::id("strafraum"), 0, |s| je90(s, STRAFRAUM), 0)];
    let abwehr = |b: usize| [rb(crate::id("tacklings"), b, |s| je90(s, TACKL)), rb(crate::id("abgefangen"), b, |s| je90(s, ABGEF)), rb(crate::id("abwehraktionen"), b, abwehraktionen)];
    let mut v = abschluss.to_vec();
    if !kurz {
        v.extend([rw(crate::id("vorlagen"), 1, |s| je90(s, VORLAGEN), 0), rw(crate::id("xa"), 1, |s| je90(s, XA), 0), rw(crate::id("schluesselpaesse"), 1, |s| je90(s, SCHLUESSEL), 0), rw(crate::id("einfluss"), 1, einfluss90, 1),
            rw("prog_paesse", 2, |s| je90(s, PROG_PAESSE), 1), rw("prog_laeufe", 2, |s| je90(s, PROG_LAEUFE), 1), rw("dribblings_ok", 2, |s| je90(s, DRIBB_OK), 1), rq(crate::id("passquote"), 2, |s| quote(s, PAESSE_OK, PAESSE, 30))]);
        v.extend(abwehr(3));
        v.push(rw("kopfball_gew", 3, |s| je90(s, KOPF_OK), 2));
    } else {
        v.extend([rw(crate::id("vorlagen"), 1, |s| je90(s, VORLAGEN), 0), rw(crate::id("xa"), 1, |s| je90(s, XA), 0), rw(crate::id("schluesselpaesse"), 1, |s| je90(s, SCHLUESSEL), 0), rw(crate::id("einfluss"), 1, einfluss90, 1),
            rw("prog_paesse", 2, |s| je90(s, PROG_PAESSE), 1), rw("prog_laeufe", 2, |s| je90(s, PROG_LAEUFE), 1), rw("dribblings_ok", 2, |s| je90(s, DRIBB_OK), 1),
            rq(crate::id("passquote"), 3, |s| quote(s, PAESSE_OK, PAESSE, 30)), RadWert { weniger: true, ..rw(crate::id("ballverluste"), 3, |s| je90(s, BALLVERL), 1) }]);
        v.extend(abwehr(4));
        v.extend([rw("kopfball_gew", 5, |s| je90(s, KOPF_OK), 2), rq("tackling_quote", 5, |s| quote(s, TACKL_OK, TACKL, 10))]);
    }
    v
}
/// A defensive count brought to 50 % possession (a side that has the ball less defends more): value × 0,5 / (1 − own
/// possession share). Unadjusted without possession figures.
pub fn besitz_bereinigt(wert: f32, besitz: Option<f32>) -> f32 { match besitz { Some(b) if (0.2..=0.8).contains(&b) => wert * 0.5 / (1.0 - b), _ => wert } }
/// A club's possession share (0–1) in a league from its detailed matches; None without any.
pub fn ballbesitz(w: &World, club: usize, l: usize) -> Option<f32> {
    w.vstat.iter().find(|x| x.club == club && x.l as usize == l && x.spiele > 0).map(|x| x.besitz as f32 / x.spiele as f32 / 100.0)
}
/// The wheel's values of one player's figures (None where the number has too little behind it).
pub fn rad_werte(kz: &[RadWert], s: &Stat, besitz: Option<f32>) -> Vec<Option<f32>> {
    kz.iter().map(|k| (k.f)(s).map(|x| if k.besitz { besitz_bereinigt(x, besitz) } else { x })).collect()
}
/// Few minutes: a value pulled toward the group's median as if 600 minutes at the median were added.
pub fn glaetten(wert: f32, min: f32, median: f32) -> f32 { (wert * min + median * 600.0) / (min + 600.0) }
pub fn median(v: &[f32]) -> Option<f32> {
    if v.is_empty() { return None; }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(if s.len() % 2 == 1 { s[s.len() / 2] } else { (s[s.len() / 2 - 1] + s[s.len() / 2]) / 2.0 })
}
/// Percentile 0–100 of `eigen` among `werte` (`weniger`: fewer is better): the share he is better than, ties half.
pub fn pz_von(werte: &[f32], eigen: f32, weniger: bool) -> f32 {
    let unter = werte.iter().filter(|&&x| if weniger { x > eigen } else { x < eigen }).count() as f32 + 0.5 * werte.iter().filter(|&&x| x == eigen).count() as f32;
    (unter / werte.len().max(1) as f32 * 100.0).clamp(0.0, 100.0)
}
/// The group's values of number `k`.
fn spalte(gruppe: &[Vec<Option<f32>>], k: usize) -> Vec<f32> { gruppe.iter().filter_map(|g| g.get(k).copied().flatten()).collect() }
/// The values of a player with `min` minutes as the wheel ranks them: under 900 minutes pulled toward the group's median.
pub fn rad_geglaettet(eigen: &[Option<f32>], min: u32, gruppe: &[Vec<Option<f32>>]) -> Vec<Option<f32>> {
    eigen.iter().enumerate().map(|(k, v)| v.map(|x| if min < 900 { median(&spalte(gruppe, k)).map_or(x, |m| glaetten(x, min as f32, m)) } else { x })).collect()
}
/// Percentile of each value against the group's (None with fewer than five group values or no own value).
pub fn rad_perzentile(kz: &[RadWert], eigen: &[Option<f32>], gruppe: &[Vec<Option<f32>>]) -> Vec<Option<f32>> {
    kz.iter().enumerate().map(|(k, z)| { let w = spalte(gruppe, k); eigen[k].filter(|_| w.len() >= 5).map(|e| pz_von(&w, e, z.weniger)) }).collect()
}
/// "Kurz": per area the mean of the single percentiles, and that mean ranked again against the means of the group, so an
/// area reads like a number of its own.
pub fn bereich_perzentile(kz: &[RadWert], n: usize, eigen: &[Option<f32>], gruppe: &[Vec<Option<f32>>]) -> Vec<Option<f32>> {
    let mittel = |pz: &[Option<f32>]| -> Vec<Option<f32>> {
        (0..n).map(|b| { let v: Vec<f32> = kz.iter().zip(pz).filter(|(z, _)| z.bereich == b).filter_map(|x| *x.1).collect(); (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32) }).collect()
    };
    let gm: Vec<Vec<Option<f32>>> = gruppe.iter().map(|g| mittel(&rad_perzentile(kz, g, gruppe))).collect();
    let em = mittel(&rad_perzentile(kz, eigen, gruppe));
    (0..n).map(|b| { let w = spalte(&gm, b); em[b].filter(|_| w.len() >= 5).map(|e| pz_von(&w, e, false)) }).collect()
}
/// The `n` strongest leagues of the world by liga_staerke, strongest first: first divisions only (tier 0 or 1), at most
/// one per country (a league without a country counts as its own). shortcut: a league with unknown tier (0) counts as a
/// first division, fine while worlds from fl26world carry country and tier.
pub fn top_ligen(w: &World, n: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (0..w.leagues.len()).filter(|&l| w.leagues[l].stufe < 2 && !w.leagues[l].teams.is_empty()).collect();
    v.sort_by(|&a, &b| liga_staerke(w, b).partial_cmp(&liga_staerke(w, a)).unwrap_or(std::cmp::Ordering::Equal));
    let mut laender = std::collections::HashSet::new();
    v.retain(|&l| laender.insert(if w.leagues[l].land.is_empty() { w.leagues[l].key.clone() } else { w.leagues[l].land.clone() }));
    v.truncate(n);
    v
}
/// The wheel's comparison group of a player in league `l`: (player, minutes, values) of the same position group in
/// `ligen` (his own league, or the top 5 / top 10) with enough minutes, the values of other leagues brought to league `l`
/// (Konzept 6.3).
pub fn rad_gruppe(w: &World, l: usize, gr: &str, kz: &[RadWert], ligen: &[usize]) -> Vec<(usize, u32, Vec<Option<f32>>)> {
    let mut v = vec![];
    for &li in ligen {
        for (q, s) in liga_vergleich_spieler(w, li, gr).0 {
            let besitz = if w.players[q].team >= 0 { ballbesitz(w, w.players[q].team as usize, li) } else { None };
            let werte = rad_werte(kz, &s, besitz).into_iter().zip(kz).map(|(x, z)| x.map(|x| umrechnen(w, x, li, l, z.art))).collect();
            v.push((q, get(&s, MIN), werte));
        }
    }
    v
}

/// Big chances [home, away]: shots of at least statistik.toml grosschance xG.
pub fn grosschancen(schuesse: &[Schuss]) -> [u16; 2] {
    let ab = (crate::regeln::f("statistik", "grosschance") * 1000.0) as u16;
    [0, 1].map(|s| schuesse.iter().filter(|x| x.side == s && x.xg >= ab).count() as u16)
}
/// FL27 matches (Fabian often plays 8 minutes): FL27 counts only some numbers, and at the level of the minutes really
/// played. The match model (spiel) runs with the real score, scorers, minutes, substitutions and possession; the numbers
/// FL27 does not count come from it, the counted ones keep each player's real share but are brought to the model's team
/// total (a 90-minute level). Goals, assists, cards, own goals and goals against stay as they were; xG keeps the match's
/// xG per shot. `res.stat` holds the measured figures.
pub fn fl27_ergaenzen(w: &World, res: &mut MatchResult, rng: &mut Rng) {
    if res.lh <= 0.0 && res.la <= 0.0 {
        let staerke = |xi: &[(String, usize)]| xi.iter().map(|x| w.eff(x.1, &x.0)).sum::<f32>() / xi.len().max(1) as f32;
        (res.lh, res.la) = World::rates(staerke(&res.xi_h), staerke(&res.xi_a), w.clubs[res.h].style, w.clubs[res.a].style);
    }
    let (modell, schuesse) = spiel(w, res, rng, &Ablauf::voll(res, 0));
    res.gross_geschaetzt = Some(grosschancen(&schuesse));
    let seite: Vec<u8> = res.stat.iter().map(|x| res.seite(x.0)).collect();
    let mut st: Vec<Stat> = res.stat.iter().map(|x| x.1.clone()).collect();
    let mo: Vec<Stat> = res.stat.iter().map(|x| modell.iter().find(|m| m.0 == x.0).map_or(vec![0; N], |m| m.1.clone())).collect();
    // not counted by FL27: the model's numbers (its assists are the real ones, so xA and key passes fit them)
    for i in 0..st.len() {
        for k in [XA, SCHLUESSEL, PROG_LAEUFE, STRAFRAUM, KOPF, KOPF_OK, KLAER, BLOCKS, PSXG, GEBLOCKT] { st[i][k] = mo[i][k]; }
        st[i][SCHLUESSEL] = st[i][SCHLUESSEL].max(st[i][VORLAGEN]);
    }
    // counted: per side brought to the model's team total, the players' shares as in FL27; the successful ones with the
    // same factor, so the quotes stay
    for side in 0..2u8 {
        let ix: Vec<usize> = (0..st.len()).filter(|&i| seite[i] == side).collect();
        let summe = |v: &[Stat], k: usize| ix.iter().map(|&i| v[i][k]).sum::<u32>();
        for (k, ok) in [(SCHUESSE, Some(AUFS_TOR)), (PAESSE, Some(PAESSE_OK)), (FLANKEN, None), (TACKL_OK, None), (ABGEF, None), (FOULS, None), (PARADEN, None), (DRIBB, Some(DRIBB_OK)), (BALLVERL, None), (PROG_PAESSE, None)] {
            // the goals are shots on target that stay as they were: only the shots without a goal are scaled
            let fest: Vec<u32> = ix.iter().map(|&i| if k == SCHUESSE { st[i][TORE] } else { 0 }).collect();
            let tore: u32 = fest.iter().sum();
            let (gemessen, ziel) = (summe(&st, k).saturating_sub(tore), summe(&mo, k).saturating_sub(tore));
            if gemessen == 0 {
                // FL27 counted nothing of it: the model's numbers, so no number stays at 0 for FL27 players
                for &i in &ix { st[i][k] = mo[i][k]; if let Some(o) = ok { st[i][o] = mo[i][o]; } if k == SCHUESSE { st[i][XG] = mo[i][XG]; } }
                continue;
            }
            let f = ziel as f32 / gemessen as f32;
            let neu = fair_runden(&ix.iter().enumerate().map(|(j, &i)| st[i][k].saturating_sub(fest[j]) as f32 * f).collect::<Vec<_>>());
            let neu_ok = ok.map(|o| fair_runden(&ix.iter().enumerate().map(|(j, &i)| st[i][o].saturating_sub(fest[j]) as f32 * f).collect::<Vec<_>>()));
            for (j, &i) in ix.iter().enumerate() {
                if k == SCHUESSE { st[i][XG] = (st[i][XG] as f32 * f) as u32; }
                st[i][k] = neu[j] + fest[j];
                if let (Some(o), Some(n)) = (ok, &neu_ok) { st[i][o] = (n[j] + fest[j]).min(st[i][k]); }
            }
        }
        // FL27 counts won tackles only: the attempts from the model's success rate of this side
        let (tv, tok) = (summe(&mo, TACKL), summe(&mo, TACKL_OK));
        let q = if tv > 0 { tok as f32 / tv as f32 } else { 0.6 };
        for &i in &ix { st[i][TACKL] = (st[i][TACKL_OK] as f32 / q.max(0.05)).round() as u32; }
        let (fv, fok) = (summe(&mo, FLANKEN), summe(&mo, FLANKEN_OK));
        let q = if fv > 0 { fok as f32 / fv as f32 } else { 0.25 };
        for &i in &ix { st[i][FLANKEN_OK] = ((st[i][FLANKEN] as f32 * q).round() as u32).min(st[i][FLANKEN]); }
    }
    for s in st.iter_mut() {
        s[SCHUESSE] = s[SCHUESSE].max(s[TORE]);
        s[AUFS_TOR] = s[AUFS_TOR].clamp(s[TORE], s[SCHUESSE]);
        s[TACKL] = s[TACKL].max(s[TACKL_OK]);
        s[PROG_PAESSE] = s[PROG_PAESSE].min(s[PAESSE_OK]);
    }
    for (x, s) in res.stat.iter_mut().zip(st) { x.1 = s; }
}
/// Rounds shares to whole numbers so their sum stays the rounded sum (largest remainders get the rest).
pub fn fair_runden(v: &[f32]) -> Vec<u32> {
    let ziel = v.iter().sum::<f32>().round() as u32;
    let mut r: Vec<u32> = v.iter().map(|x| x.max(0.0).floor() as u32).collect();
    let mut rest: Vec<(usize, f32)> = v.iter().enumerate().map(|(i, x)| (i, x - x.floor())).collect();
    rest.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    let fehlt = ziel.saturating_sub(r.iter().sum());
    for &(i, _) in rest.iter().take(fehlt as usize) { r[i] += 1; }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nachtragen_aus_summen() {
        let mut w = crate::world::testwelt(7);
        let p = w.clubs[0].squad.iter().copied().find(|&q| w.players[q].pos == "CF").unwrap();
        let l = w.clubs[0].league;
        w.leagues[l].detail = 0;
        w.players[p].profil.ligen.push(crate::world::LigaStat { l: l as u16, apps: 20, goals: 9, assists: 3, rsum: 140.0, rn: 20, st: vec![] });
        assert_eq!(nachtragen(&mut w), 1);
        let s = &w.players[p].profil.ligen[0].st;
        assert!(get(s, SPIELE) == 20 && get(s, TORE) == 9 && get(s, VORLAGEN) == 3 && get(s, SCHUESSE) >= 9 && get(s, PAESSE) > 0 && get(s, MIN) > 900, "{s:?}");
        assert_eq!(&w.players[p].profil.saison, s);
        assert_eq!(nachtragen(&mut w), 0, "only once");
    }
    /// Fabian 24.11.: club figures per competition: the team's sums, the opponent's sums mirror the other club.
    #[test]
    fn vereinsstatistik() {
        let mut w = crate::world::testwelt(11);
        let r = w.play(0, 1, 0, None, None);
        w.wettbewerb_zaehlen(0, &r);
        if r.stat.is_empty() { return; }
        let v = |c: usize| w.vstat.iter().find(|x| x.club == c && x.l == 0).unwrap().clone();
        let (h, a) = (v(0), v(1));
        assert_eq!((h.spiele, a.spiele), (1, 1));
        assert_eq!(get(&h.eigen, TORE), r.hg as u32);
        assert_eq!(h.eigen, a.gegen, "the opponent's sums are the other club's own");
        assert_eq!(h.besitz + a.besitz, 100);
        assert_eq!(h.gross, a.gross_gegen);
        assert_eq!(get(&h.eigen, XG), r.summe(0, XG));
    }
    /// Discord 30.12.: 31 matches played in FL27 left both big-chance columns at 0; and the keeper's card has to
    /// show the opponents' xG of the same report.
    #[test]
    fn fl27_grosschancen_und_torwart_xg() {
        let mut w = crate::world::testwelt(11);
        let mut rng = Rng(5);
        let (mut karten, mut daneben) = (0, 0);
        for k in 0..60 {
            let mut r = w.play(k % 9, 9 + k % 7, 0, None, None);
            r.schuesse.clear(); // FL27 keeps no single shots
            for (_, s) in r.stat.iter_mut() { s[PSXG] = 0; }
            fl27_ergaenzen(&w, &mut r, &mut rng);
            assert!(r.schuesse.is_empty(), "no made-up shots in the report");
            for z in crate::herausragend::aus_ergebnis(&r).iter().filter(|z| get(&z.s, PSXG) > 0) {
                assert_eq!(get(&z.s, PSXG), r.summe(1 - z.seite, XG));
                karten += 1;
                // more than PSXG can be on the same shots (psxg_k): the model's shots are not the match's
                daneben += (r.stat.iter().find(|x| x.0 == z.p).map_or(0, |x| get(&x.1, PSXG)) as f32 > cfg().k * get(&z.s, PSXG) as f32) as u32;
            }
            w.wettbewerb_zaehlen(0, &r);
        }
        let (g, gg) = w.vstat.iter().fold((0, 0), |a, v| (a.0 + v.gross as u32, a.1 + v.gross_gegen as u32));
        eprintln!("big chances per team and match {:.2}, keepers with an impossible PSXG {daneben} of {karten}", g as f32 / 120.0);
        assert!(g > 0 && g == gg && karten > 100, "{g} {gg} {karten}");
    }
    #[test]
    fn aehnlichkeit() {
        let mut w = crate::world::testwelt(11);
        for k in 0..120 { let (h, a) = (k % 18, (k * 5 + 1) % 18); if h != a { let r = w.play(h, a, 0, None, None); w.apply_stats(&r, "liga"); for (p, st) in &r.stat { let l = w.clubs[w.players[*p].team.max(0) as usize].league as u16; let x = &mut w.players[*p].profil.ligen; if x.is_empty() { x.push(crate::world::LigaStat { l, ..Default::default() }); } add(&mut x[0].st, st); } } }
        let alle: Vec<usize> = (0..w.players.len()).collect();
        let st = alle.iter().copied().find(|&p| w.players[p].pos == "CF" && get(&saison_von(&w, p).0, MIN) >= 450).unwrap();
        let r = aehnliche(&w, st, &alle, 10);
        assert!(!r.is_empty() && r.iter().all(|&(q, s)| crate::scoutbericht::gruppe(&w.players[q].pos) == "st" && (0.0..=100.0).contains(&s)), "a striker's look-alikes are strikers");
    }
    #[test]
    fn hochrechnung_ist_fest() {
        let w = crate::world::testwelt(3);
        let p = w.clubs[0].squad[3];
        assert_eq!(hochrechnen(&w, p), hochrechnen(&w, p), "the same number every time");
    }
    #[test]
    fn umrechnung_auf_andere_liga() {
        let w = crate::world::testwelt(3);
        let n = w.leagues.len();
        let (stark, schwach) = (0..n).fold((0, 0), |(a, b), l| (if liga_staerke(&w, l) > liga_staerke(&w, a) { l } else { a }, if liga_staerke(&w, l) < liga_staerke(&w, b) { l } else { b }));
        assert_eq!(umrechnen(&w, 0.5, stark, stark, 0), 0.5);
        if liga_staerke(&w, stark) > liga_staerke(&w, schwach) {
            assert!(umrechnen(&w, 0.5, schwach, stark, 0) < 0.5, "numbers from a weaker league count less");
            assert!(umrechnen(&w, 80.0, schwach, stark, 4) < 80.0);
        }
    }
    #[test]
    fn stimmigkeit_und_liga_xg() {
        let mut w = crate::world::testwelt(11);
        let (mut tore, mut xg, mut schuesse, mut spiele) = (0u32, 0u32, 0u32, 0u32);
        for k in 0..1600 { // 400 matches scatter by 0.035, too much for the limit of 0.1 below
            let (h, a) = (k % 18, (k * 7 + 3) % 18);
            if h == a { continue; }
            let res = w.play(h, a, 0, None, None);
            assert!(!res.stat.is_empty());
            assert_eq!(res.schuesse.iter().filter(|x| x.aus == TOR).count(), res.events.iter().filter(|e| e.kind == 0).count(), "every goal is a shot");
            for side in 0..2u8 {
                let seite = |p: usize| if res.xi_h.iter().any(|x| x.1 == p) { 0 } else if res.xi_a.iter().any(|x| x.1 == p) { 1 } else { res.events.iter().find(|e| e.kind == 5 && e.pid2 == Some(p)).map_or(0, |e| e.side) };
                let eigen: Vec<&(usize, Stat)> = res.stat.iter().filter(|(p, _)| seite(*p) == side).collect();
                let t: u32 = eigen.iter().map(|x| get(&x.1, TORE)).sum();
                let og = res.events.iter().filter(|e| e.side == side && e.kind == 1).count() as u32;
                let team = if side == 0 { res.hg } else { res.ag } as u32;
                assert_eq!(t + og, team, "goals of a side = its players' goals + own goals of the other side");
                let v: u32 = eigen.iter().map(|x| get(&x.1, VORLAGEN)).sum();
                assert!(v <= t);
                let (s, at) = (eigen.iter().map(|x| get(&x.1, SCHUESSE)).sum::<u32>(), eigen.iter().map(|x| get(&x.1, AUFS_TOR)).sum::<u32>());
                assert!(at <= s && t <= at);
                // the other keeper: saves + goals = shots on target of this side (own goals extra)
                let gegner: Vec<&(usize, Stat)> = res.stat.iter().filter(|(p, _)| w.players[*p].pos == "GK" && !eigen.iter().any(|e| e.0 == *p)).collect();
                if let Some(g) = gegner.iter().max_by_key(|x| get(&x.1, MIN)) { assert_eq!(get(&g.1, PARADEN) + get(&g.1, GEGENTORE), at + og); }
                tore += t; xg += eigen.iter().map(|x| get(&x.1, XG)).sum::<u32>(); schuesse += s;
            }
            // aerial duels are shared
            let kopf: u32 = res.stat.iter().map(|x| get(&x.1, KOPF)).sum();
            let gew: u32 = res.stat.iter().map(|x| get(&x.1, KOPF_OK)).sum();
            assert_eq!(kopf, 2 * gew);
            spiele += 1;
        }
        let q = tore as f32 / (xg as f32 / 1000.0);
        let s = schuesse as f32 / (2 * spiele) as f32;
        eprintln!("Tore/xG {q:.3}, Schüsse je Team {s:.1}");
        assert!((0.9..=1.1).contains(&q), "goals / xG {q:.2}");
        assert!((9.0..=17.0).contains(&s), "shots per team {s:.1}");
    }
    /// The same matches once fully simulated and once as FL27 would count an 8-minute match (about 35 % of the actions,
    /// the players' real shares, only the counted numbers), completed by fl27_ergaenzen: per position group and 90 minutes
    /// within ±15 %, and no number stays at 0 for the FL27 players.
    #[test]
    fn fl27_kurzspiele_vergleichbar() {
        let mut w = crate::world::testwelt(13);
        let mut rng = Rng(77);
        let gemessen = [MIN, SPIELE, TORE, VORLAGEN, GELB, ROT, EIGENTORE, GEGENTORE];
        let duenn = [SCHUESSE, PAESSE, FLANKEN, TACKL_OK, ABGEF, FOULS, PARADEN];
        let mut voll: std::collections::BTreeMap<&str, Stat> = Default::default();
        let mut kurz = voll.clone();
        // enough matches that even the small groups (second strikers, attacking midfielders) settle
        for k in 0..9000 {
            let (h, a) = (k % 18, (k * 7 + k / 18 + 3) % 18);
            if h == a { continue; }
            let res = w.play(h, a, 0, None, None);
            let mut f = res.clone();
            f.lh = 0.0; f.la = 0.0;
            for (_, s) in f.stat.iter_mut() {
                let mut n = vec![0u32; N];
                for i in gemessen { n[i] = s[i]; }
                for i in duenn { n[i] = binomial(&mut rng, s[i], 0.35); }
                // the goals happened in the short match too: shots without a goal thinned, the goals kept
                n[SCHUESSE] = s[TORE] + binomial(&mut rng, s[SCHUESSE] - s[TORE], 0.35);
                n[AUFS_TOR] = s[TORE] + binomial(&mut rng, s[AUFS_TOR] - s[TORE], 0.35);
                n[PAESSE_OK] = binomial(&mut rng, s[PAESSE_OK], 0.35).min(n[PAESSE]);
                n[TACKL] = n[TACKL_OK];
                n[XG] = (s[XG] as f32 * 0.35) as u32;
                n[SCHUESSE] = n[SCHUESSE].max(n[TORE]); n[AUFS_TOR] = n[AUFS_TOR].clamp(n[TORE], n[SCHUESSE]);
                *s = n;
            }
            fl27_ergaenzen(&w, &mut f, &mut rng);
            for (ziel, r) in [(&mut voll, &res), (&mut kurz, &f)] {
                for (p, s) in &r.stat {
                    let e = ziel.entry(crate::scoutbericht::gruppe(&w.players[*p].pos)).or_insert_with(|| vec![0; N]);
                    add(e, s);
                    assert!(get(s, SCHUESSE) >= get(s, TORE) && get(s, AUFS_TOR) >= get(s, TORE) && get(s, PAESSE_OK) <= get(s, PAESSE) && get(s, TACKL_OK) <= get(s, TACKL));
                }
            }
            for (p, s) in &f.stat { let v = res.stat.iter().find(|x| x.0 == *p).unwrap(); for i in [TORE, VORLAGEN, GELB, ROT, EIGENTORE, GEGENTORE, MIN] { assert_eq!(s[i], v.1[i], "{} never scaled", KEYS[i]); } assert!(s[SCHLUESSEL] >= s[VORLAGEN]); }
        }
        for (gr, v) in &voll {
            let k = &kurz[gr];
            for i in [PAESSE, SCHUESSE, TACKL, DRIBB, KOPF] {
                let (a, b) = (get(v, i) as f32 * 90.0 / get(v, MIN) as f32, get(k, i) as f32 * 90.0 / get(k, MIN) as f32);
                eprintln!("{gr:>3} {:>6} min {:<12} simuliert {a:6.2}  FL27 {b:6.2}  {:+.0} %", get(v, MIN), KEYS[i], (b / a - 1.0) * 100.0);
                if a >= 0.3 { assert!((b / a - 1.0).abs() <= 0.15, "{gr} {}: {a:.2} vs {b:.2}", KEYS[i]); }
            }
            for i in 0..N { if get(v, i) >= 20 && ![EIGENTORE, ROT].contains(&i) { assert!(get(k, i) > 0, "{gr} {} systematically 0", KEYS[i]); } }
        }
    }
    /// The numbers of verhalten.toml [abgleich], to be measured with every 1.00 there: what a position did on average in the old
    /// way over what it does now, from the elevens of the top leagues. CALCIOM_WELT=<pesdb folder> … abgleich_messen -- --ignored --nocapture
    #[test]
    #[ignore]
    fn abgleich_messen() {
        let mut w = World::from_pesdb(std::path::Path::new(&std::env::var("CALCIOM_WELT").expect("CALCIOM_WELT")), 1).unwrap(); // roh
        w.trainer_ausstatten(None);
        let klubs: Vec<usize> = w.leagues.iter().filter(|l| l.detail <= 1).flat_map(|l| l.teams.clone()).collect();
        let mut summe: std::collections::BTreeMap<&str, [[f32; NF]; 2]> = Default::default();
        let mut werte: std::collections::BTreeMap<&str, [f32; 3]> = Default::default();
        for c in klubs {
            let elf: Vec<usize> = w.lineup(c, 0, &[]).0.iter().map(|x| x.1).collect();
            let t = crate::verhalten::tafel(&w, c, usize::MAX);
            let wert: Vec<[f32; NF]> = elf.iter().map(|&p| familienwerte(&w, p)).collect();
            let feld = |p: usize| w.players[p].pos != "GK";
            let mw: [f32; NF] = std::array::from_fn(|f| { let v: Vec<f32> = elf.iter().zip(&wert).filter(|x| feld(*x.0)).map(|x| x.1[f]).collect(); v.iter().sum::<f32>() / v.len() as f32 });
            for (&p, v) in elf.iter().zip(&wert) {
                if w.players[p].attrs.len() != 25 { continue; }
                let e = summe.entry(crate::scoutbericht::gruppe(&w.players[p].pos)).or_insert([[0.0; NF]; 2]);
                let (neu, n) = (Menge::von(&w, p, &w.players[p].pos), crate::verhalten::neigung(&w, p, &w.players[p].pos, &t).unwrap());
                let alt = Menge { mal: [1.0; NF], exp: [cfg().exp; NF] };
                let z = werte.entry(crate::scoutbericht::gruppe(&w.players[p].pos)).or_default();
                for (a, b) in z.iter_mut().zip([v[F_TACKL] / mw[F_TACKL], v[F_DRIBB] / mw[F_DRIBB], 1.0]) { *a += b; }
                for f in 0..NF { e[0][f] += alt.faktor(f, v[f], mw[f]); e[1][f] += neu.faktor(f, v[f], mw[f]) * n[f]; }
            }
        }
        println!("ueblich = {{ {} }}", werte.iter().map(|(g, x)| format!("{g} = [{:.2}, {:.2}]", x[0] / x[2], x[1] / x[2])).collect::<Vec<_>>().join(", "));
        for (g, x) in summe { println!("{g} = [ {} ]", (0..NF).map(|f| format!("{:.2}", x[0][f] / x[1][f])).collect::<Vec<_>>().join(", ")); }
    }
    #[test]
    fn fair_gerundet() {
        let r = fair_runden(&[1.4, 1.4, 1.2]);
        assert_eq!(r.iter().sum::<u32>(), 4);
        assert_eq!(r, vec![2, 1, 1]);
        assert_eq!(fair_runden(&[0.3, 0.3, 0.3]).iter().sum::<u32>(), 1);
    }
    fn stat(werte: &[(usize, u32)]) -> Stat { let mut s = vec![0; N]; for &(i, v) in werte { s[i] = v; } s }
    #[test]
    fn rad_kennzahlen_richtung_und_mindestmengen() {
        for gr in ["iv", "av", "zm", "om", "st"] {
            let a = rad_kennzahlen(gr, false);
            assert_eq!(a.len(), 16);
            assert!((0..4).all(|b| a.iter().filter(|k| k.bereich == b).count() == 4), "four per area");
            assert!(a.iter().all(|k| !k.weniger), "every detailed number: more is better");
            let k = rad_kennzahlen(gr, true);
            assert!((0..6).all(|b| k.iter().any(|x| x.bereich == b)));
            assert!(k.iter().find(|x| x.key == "ballverluste").unwrap().weniger, "ball losses: fewer is better");
        }
        let tw = rad_kennzahlen("tw", false);
        assert_eq!(tw.len(), 7);
        assert!((0..4).all(|b| tw.iter().any(|x| x.bereich == b)));
        // quotes need enough attempts, counts 90 minutes
        let pq = |s: &Stat| (rad_kennzahlen("zm", false).iter().find(|x| x.key == "passquote").unwrap().f)(s);
        assert_eq!(pq(&stat(&[(MIN, 900), (PAESSE, 29), (PAESSE_OK, 25)])), None);
        assert_eq!(pq(&stat(&[(MIN, 900), (PAESSE, 40), (PAESSE_OK, 30)])), Some(75.0));
        let tq = |s: &Stat| (rad_kennzahlen("zm", true).iter().find(|x| x.key == "tackling_quote").unwrap().f)(s);
        assert_eq!(tq(&stat(&[(MIN, 900), (TACKL, 9), (TACKL_OK, 5)])), None);
        assert_eq!(rad_werte(&rad_kennzahlen("st", false), &stat(&[(MIN, 80), (TORE, 3)]), None)[0], None);
        let t = rad_werte(&rad_kennzahlen("st", false), &stat(&[(MIN, 900), (TORE, 5), (XG, 4000)]), None);
        assert!((t[0].unwrap() - 0.5).abs() < 1e-4 && (t[1].unwrap() - 0.4).abs() < 1e-4);
    }
    #[test]
    fn ballbesitz_bereinigung() {
        assert_eq!(besitz_bereinigt(3.0, Some(0.5)), 3.0);
        assert!((besitz_bereinigt(3.0, Some(0.6)) - 3.75).abs() < 1e-5, "more of the ball: fewer chances to defend, counts go up");
        assert!((besitz_bereinigt(3.0, Some(0.4)) - 2.5).abs() < 1e-5);
        assert_eq!(besitz_bereinigt(3.0, None), 3.0);
        let kz = rad_kennzahlen("iv", false);
        let s = stat(&[(MIN, 900), (TACKL, 20), (TORE, 2)]);
        let (a, b) = (rad_werte(&kz, &s, None), rad_werte(&kz, &s, Some(0.6)));
        let ti = kz.iter().position(|k| k.key == "tacklings").unwrap();
        assert!(b[ti].unwrap() > a[ti].unwrap() && a[0] == b[0], "only the marked defensive numbers move");
    }
    #[test]
    fn glaettung_zur_mitte() {
        assert_eq!(glaetten(1.0, 600.0, 0.0), 0.5);
        assert!((glaetten(1.0, 5400.0, 0.0) - 0.9).abs() < 1e-5);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[1.0, 2.0, 3.0, 4.0]), Some(2.5));
        let gruppe: Vec<Vec<Option<f32>>> = (0..10).map(|i| vec![Some(i as f32)]).collect();
        assert_eq!(rad_geglaettet(&[Some(9.0)], 600, &gruppe)[0], Some((9.0 + 4.5) / 2.0));
        assert_eq!(rad_geglaettet(&[Some(9.0)], 900, &gruppe)[0], Some(9.0), "from 900 minutes as it is");
    }
    /// Fabian 02.12.: the top 5 / top 10 groups: first divisions by strength, one per country; a Premier League regular is
    /// no longer at 95–100 everywhere against the top leagues (the world group with every weak league did that).
    #[test]
    fn top_ligen_vergleich() {
        // one season scatters by 7 percentiles: the mean of five
        let mut top5 = [vec![], vec![]];
        for saat in 1..=5 {
        let mut w = crate::world::testwelt(saat);
        let t10 = top_ligen(&w, 10);
        assert_eq!(t10.len(), 10);
        assert!(t10.windows(2).all(|x| liga_staerke(&w, x[0]) >= liga_staerke(&w, x[1])), "strongest first");
        let laender: std::collections::HashSet<_> = t10.iter().filter(|&&l| !w.leagues[l].land.is_empty()).map(|&l| w.leagues[l].land.clone()).collect();
        assert_eq!(laender.len(), t10.iter().filter(|&&l| !w.leagues[l].land.is_empty()).count(), "one league per country");
        assert!(t10.iter().all(|&l| w.leagues[l].stufe < 2));
        assert_eq!(top_ligen(&w, 5), t10[..5]);
        // every club of the top 10 plays everyone once, the figures go to its league
        for &l in &t10 {
            w.leagues[l].detail = 0;
            let t = w.leagues[l].teams.clone();
            for i in 0..t.len() { for j in i + 1..t.len() {
                let (h, a) = if (i + j) % 2 == 0 { (t[i], t[j]) } else { (t[j], t[i]) };
                let r = w.play(h, a, 0, None, None);
                w.wettbewerb_zaehlen(l, &r);
                for (p, st) in &r.stat {
                    let x = &mut w.players[*p].profil.ligen;
                    if !x.iter().any(|y| y.l as usize == l) { x.push(crate::world::LigaStat { l: l as u16, ..Default::default() }); }
                    add(&mut x.iter_mut().find(|y| y.l as usize == l).unwrap().st, st);
                }
            } }
        }
        let median_pz = |name: &str, ligen: &[usize]| -> Option<f32> {
            let p = w.players.iter().position(|x| x.name == name && x.team >= 0)?;
            let l = w.clubs[w.players[p].team as usize].league;
            let gr = crate::scoutbericht::gruppe(&w.players[p].pos);
            let kz = rad_kennzahlen(gr, false);
            let g = rad_gruppe(&w, l, gr, &kz, if ligen.is_empty() { std::slice::from_ref(&l) } else { ligen });
            let gv: Vec<Vec<Option<f32>>> = g.iter().map(|x| x.2.clone()).collect();
            // as the wheel does: his own figures, also under the group's minute threshold
            let st = w.players[p].in_liga(l).st;
            let e = rad_werte(&kz, &st, ballbesitz(&w, w.players[p].team as usize, l));
            let pz: Vec<f32> = rad_perzentile(&kz, &rad_geglaettet(&e, get(&st, MIN), &gv), &gv).into_iter().flatten().collect();
            median(&pz)
        };
        let namen: Vec<String> = t10.iter().map(|&l| w.leagues[l].name.clone()).collect();
        eprintln!("top 10: {namen:?}");
        for (i, n) in ["Moisés Caicedo", "Cole Palmer"].into_iter().enumerate() {
            let (a, b, c) = (median_pz(n, &[]), median_pz(n, &t10[..5]), median_pz(n, &t10));
            eprintln!("{n}: league {a:?} top5 {b:?} top10 {c:?}");
            top5[i].extend(b);
        }
        }
        for v in top5.iter().filter(|v| !v.is_empty()) { let m = v.iter().sum::<f32>() / v.len() as f32; assert!(m < 90.0, "median percentile against the top 5: {m} {v:?}"); }
    }
    #[test]
    fn kurz_bereich_wird_neu_gerankt() {
        let kz = [rw("a", 0, |_| None, 0), rw("b", 0, |_| None, 0), rw("c", 1, |_| None, 0)];
        // ten players; number a and b go together, so player 9 is best in area 0 by both
        let gruppe: Vec<Vec<Option<f32>>> = (0..10).map(|i| vec![Some(i as f32), Some(i as f32), Some(9.0 - i as f32)]).collect();
        let r = bereich_perzentile(&kz, 2, &gruppe[9], &gruppe);
        assert_eq!(r[0], Some(95.0), "best of ten area means");
        assert_eq!(r[1], Some(5.0));
        assert_eq!(rad_perzentile(&kz, &gruppe[9], &gruppe[..4])[0], None, "fewer than five: no percentile");
        // the area mean is ranked again: a mean percentile of 50 can be the top when everyone else is spread
        let g2: Vec<Vec<Option<f32>>> = (0..10).map(|i| vec![Some(i as f32), Some(9.0 - i as f32), None]).collect();
        let r = bereich_perzentile(&kz, 2, &[Some(4.5), Some(9.0), None], &g2);
        assert!(r[0].unwrap() > 90.0, "{r:?}");
        assert_eq!(r[1], None);
    }
}
#[cfg(test)]
mod noten_mittel {
    #[test]
    #[ignore]
    fn notenschnitt_messen() {
        let mut w = crate::world::testwelt(5);
        let (mut s, mut n) = (0.0, 0);
        for k in 0..300 { let r = w.play(k % 18, (k + 5) % 18, 0, None, None); for x in &r.ratings { s += x.1; n += 1; } }
        eprintln!("Notenschnitt {:.3}", s / n as f32);
    }
}
#[cfg(test)]
/// Grade level per full league after TAGE days (default 300, about half the league matches): mean, top 1/5/10/20 with at least 8 grades.
mod noten_liga {
    #[test]
    #[ignore]
    fn liga_top20_messen() {
        let w = crate::world::testwelt(5);
        let own = w.clubs.iter().position(|c| c.name.contains("Chelsea")).unwrap_or(0);
        let mut c = crate::game::Career::new(w, own, "Test");
        let tage: u32 = std::env::var("TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(300);
        for _ in 0..tage {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); c.answer_press(Some(1)); }
            if c.fired { if let Some(j) = c.inbox.iter().position(|m| matches!(m.action, crate::game::Action::JobOffer { .. }) && !m.done) { c.answer(j, true, 0); } }
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.end_day().unwrap_or_else(|e| panic!("{e}"));
        }
        for (l, lg) in c.world.leagues.iter().enumerate() {
            if lg.detail > 1 { continue; }
            let alle: Vec<&crate::world::Player> = c.world.players.iter().filter(|p| p.team >= 0 && c.world.clubs[p.team as usize].league == l && p.rn > 0).collect();
            if alle.is_empty() { continue; }
            let mittel = alle.iter().map(|p| p.rsum).sum::<f32>() / alle.iter().map(|p| p.rn as f32).sum::<f32>();
            let mut top: Vec<(f32, &str, u16)> = alle.iter().filter(|p| p.rn >= 8).map(|p| (p.avg_rating(), p.pos.as_str(), p.goals)).collect();
            top.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            let t = |i: usize| top.get(i).map_or(0.0, |x| x.0);
            eprintln!("{:<28} Mittel {:.2}  Top1 {:.2}  Top5 {:.2}  Top10 {:.2}  Top20 {:.2}  (n>=8: {})", lg.name, mittel, t(0), t(4), t(9), t(19), top.len());
            if top.len() >= 20 { eprintln!("  Top 20: {}", top[..20].iter().map(|x| format!("{} {:.2} ({}T)", x.1, x.0, x.2)).collect::<Vec<_>>().join(", ")); }
            // mean grade per position (players with 8+ grades)
            let mut je: Vec<(&str, f32, u32)> = vec![];
            for x in &top { match je.iter_mut().find(|y| y.0 == x.1) { Some(y) => { y.1 += x.0; y.2 += 1; } None => je.push((x.1, x.0, 1)) } }
            je.sort_by_key(|y| y.0);
            eprintln!("  je Position: {}", je.iter().map(|y| format!("{} {:.2}", y.0, y.1 / y.2 as f32)).collect::<Vec<_>>().join(", "));
        }
    }
}
