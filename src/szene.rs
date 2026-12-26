//! The scenes of the simulated match (Fabian 30.11.: the 2D view has to look like football that fits the tactics). The
//! match result decides what happens (a chance of a kind, its shooter, its outcome); a scene shows how it came about:
//! touches of the ball from player to player, and 22 players who move with limited speed on the spots of their
//! formation with and without the ball. Drawn from its own dice, so no result changes. Pure logic, drawn in pages/live.rs.
//! Metres: 105 × 68, the home side attacks to the right.
use crate::taktik9::Taktik9;
use crate::world::{MatchEvent, MatchResult, Rng};

pub const L: f32 = 105.0;
pub const B: f32 = 68.0;
/// Simulation step in seconds.
const DT: f32 = 1.0 / 30.0;
type Spots = [(f32, f32); 11];

/// How a side plays in the scenes: its spots with and against the ball, the plan and the playing styles of the slots.
#[derive(Clone)]
pub struct Plan { pub ball: Spots, pub gegen: Spots, pub k: Taktik9, pub stil: [u8; 11], /// Live mentality −1, 0, 1.
    pub ment: i8 }
/// A side on the pitch: the player per slot (None after a red card) and its plan.
#[derive(Clone)]
pub struct Seite { pub elf: [Option<usize>; 11], pub plan: Plan }

/// One touch of the ball: at `t` player `i` of side `s` has it at (x, y).
#[derive(Clone, Copy, Debug)]
pub struct Beruehrung { pub t: f32, pub s: usize, pub i: usize, pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pos { pub x: f32, pub y: f32, pub vx: f32, pub vy: f32 }
/// A piece of the ball's way: kept by a player, passed on or shot.
#[derive(Clone, Copy, Debug)]
pub struct Strecke { pub von: f32, pub bis: f32, pub a: (usize, usize), pub b: Option<(usize, usize)>, pub halten: bool }

#[derive(Clone)]
pub struct Szene {
    /// The kind of chance (statistik.toml id), "eigentor", or "ruhe" for the play between the chances. // roh
    pub art: &'static str,
    pub ereignis: Option<MatchEvent>,
    /// Outcome of the shot (statistik.rs), None without a shot.
    pub aus: Option<u8>,
    pub beruehrungen: Vec<Beruehrung>,
    pub strecken: Vec<Strecke>,
    /// Where and when the ball ends.
    pub ende: (f32, f32, f32),
    pub dauer: f32,
    pub t: f32,
    bilder: Vec<[[Pos; 11]; 2]>,
    pub elf: [[Option<usize>; 11]; 2],
    /// Players and ball of the moment before, for a soft cut.
    vorher: Option<([[Pos; 11]; 2], (f32, f32))>,
}

/// Which events are shown as scenes: goals, own goals and the ticker's chances.
pub fn ist_moment(e: &MatchEvent) -> bool { matches!(e.kind, 0 | 1 | 6) }
/// The eleven of a side at minute `m`, each player on his slot: a substitute takes the slot, a red card leaves it empty.
pub fn elf_um(res: &MatchResult, side: u8, m: f32) -> [Option<usize>; 11] {
    let xi = if side == 0 { &res.xi_h } else { &res.xi_a };
    let mut elf: [Option<usize>; 11] = std::array::from_fn(|i| xi.get(i).map(|x| x.1));
    for e in res.events.iter().filter(|e| e.side == side && e.min as f32 <= m && matches!(e.kind, 3 | 5)) {
        if let Some(i) = elf.iter().position(|p| *p == Some(e.pid)) { elf[i] = if e.kind == 5 { e.pid2 } else { None }; }
    }
    elf
}

/// The spots `ziel` for players who stand on `von`: each gets the nearest free one (the keeper keeps his).
pub fn zuordnen(von: &Spots, ziel: &Spots) -> Spots {
    let mut paare: Vec<(f32, usize, usize)> = (1..11).flat_map(|i| (1..11).map(move |j| (i, j))).map(|(i, j)| ((von[i].0 - ziel[j].0).powi(2) + (von[i].1 - ziel[j].1).powi(2), i, j)).collect();
    paare.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut out, mut vi, mut vj) = (*ziel, [false; 11], [false; 11]);
    for (_, i, j) in paare { if !vi[i] && !vj[j] { out[i] = ziel[j]; vi[i] = true; vj[j] = true; } }
    out
}

impl crate::game::Career {
    /// Plan of a club for the scenes: ours from the tactics page, the opponent's as his coach plays against us, on his
    /// coach's formations. The slots are those the simulation lined the eleven up on.
    pub fn szenen_plan(&self, club: usize, elf: &[Option<usize>; 11], ment: i8, gegner: Option<&Taktik9>) -> Plan {
        let stil = std::array::from_fn(|i| elf[i].map_or(0, |p| self.world.players[p].style));
        if club == self.own {
            let k = self.plan_jetzt();
            return Plan { ball: self.satz_spots(1), gegen: self.satz_spots(2), k, stil, ment };
        }
        let s = self.trainer_stil(club);
        let k = gegner.cloned().or_else(|| self.gegner_taktik(club).map(|x| x.0)).unwrap_or_else(|| Taktik9::aus_idee(s));
        let basis = crate::world::formation_spots(0);
        let f = |feld| zuordnen(&basis, &crate::world::formation_spots(crate::taktik9::stil_formationen(s, feld).first().copied().unwrap_or(0)));
        Plan { ball: f("ip"), gegen: f("oop"), k, stil, ment }
    }
}

fn spiegeln(s: usize, x: f32, y: f32) -> (f32, f32) { if s == 0 { (x, y) } else { (L - x, B - y) } }

/// Writes the touches of a scene, in the attacking side's view (x 0 own goal .. 105 theirs).
struct Regie<'a> { s: usize, seiten: &'a [Seite; 2], v: Vec<Beruehrung>, t: f32, rng: Rng }
impl Regie<'_> {
    fn k(&self) -> &Taktik9 { &self.seiten[self.s].plan.k }
    /// The player of a side whose spot (across, along; own view) is nearest; never the keeper.
    fn nahe(&self, s: usize, ohne: &[usize], quer: f32, tief: f32) -> Option<usize> {
        let sp = &self.seiten[s].plan.ball;
        (1..11).filter(|i| self.seiten[s].elf[*i].is_some() && !ohne.contains(i)).min_by(|a, b| {
            let d = |i: usize| (sp[i].0 - quer).powi(2) + 1.6 * (sp[i].1 - tief).powi(2);
            d(*a).total_cmp(&d(*b))
        })
    }
    /// The next touch; the time follows from the way: passes by length, the same player runs with the ball.
    fn an(&mut self, s: usize, i: usize, x: f32, y: f32) {
        let (wx, wy) = spiegeln(self.s, x.clamp(2.0, 104.6), y.clamp(0.6, B - 0.6));
        if let Some(l) = self.v.last().copied() {
            let d = (l.x - wx).hypot(l.y - wy);
            self.t += if (l.s, l.i) == (s, i) { (d / 6.0).max(0.4) } else { d / if d > 25.0 { 19.0 } else { 14.0 } + 0.45 + 0.14 * (5 - self.k().r("tempo").min(5)) as f32 }; // roh
        }
        self.v.push(Beruehrung { t: self.t, s, i, x: wx, y: wy });
    }
    fn w(&mut self, a: f32, b: f32) -> f32 { self.rng.range(a, b) }
    /// The way to the chance: patient through the lines, long, or straight after winning the ball high up.
    fn vorlauf(&mut self, bis: f32, quer: f32, ohne: &[usize]) {
        let (g, s) = (1 - self.s, self.s);
        let k = self.k().clone();
        let (hoch, lang, ruhig) = (k.r("pressing") >= 4 || k.s("gegenpressing"), k.r("passweg") >= 4, k.r("tempo") <= 2); // roh
        let mitte = B * quer;
        if hoch && bis > 66.0 && self.rng.chance(0.45) {
            // the opponent builds up, we win it high
            let (a, b) = (self.nahe(g, &[], 0.6, 0.18), self.nahe(g, &[], 0.15, 0.25));
            let wir = self.nahe(s, ohne, quer, 0.6);
            if let (Some(a), Some(b), Some(wir)) = (a, b, wir) {
                let (xa, xb) = (self.w(88.0, 92.0), self.w(80.0, 85.0));
                self.an(g, a, xa, 34.0);
                let y = if mitte > 34.0 { 52.0 } else { 16.0 };
                if a != b { self.an(g, b, xb, y); }
                let x = (bis - 4.0).min(78.0);
                self.an(s, wir, x, y + (34.0 - y) * 0.3);
                return;
            }
        }
        if lang {
            let Some(a) = self.nahe(s, ohne, 0.62, 0.2) else { return };
            let x = self.w(22.0, 30.0);
            self.an(s, a, x, 40.0);
            let mut o = ohne.to_vec(); o.push(a);
            if let Some(b) = self.nahe(s, &o, 0.5, 0.9) { let x = (bis - 6.0).min(70.0); let y = self.w(26.0, 42.0); self.an(s, b, x, y); }
            return;
        }
        let mut stationen = vec![(0.38, 0.2, 24.0, 24.0), (0.5, 0.42, 38.0, 32.0)];
        if ruhig { stationen.insert(1, (0.62, 0.2, 28.0, 44.0)); stationen.push((0.85, 0.3, 52.0, 58.0)); }
        stationen.push((quer * 0.6 + 0.2, 0.56, 58.0, 20.0 + 28.0 * quer));
        let mut o = ohne.to_vec();
        for (q, t, x, y) in stationen.into_iter().filter(|x| x.2 < bis - 6.0) {
            let (q, y) = if self.k().r("seite") >= 4 && quer < 0.5 { (1.0 - q, B - y) } else { (q, y) }; // roh
            if let Some(i) = self.nahe(s, &o, q, t) {
                let (dx, dy) = (self.w(-3.0, 3.0), self.w(-4.0, 4.0));
                self.an(s, i, x + dx, y + dy);
                o.push(i);
            }
        }
    }
}

/// A scene for an event of the match (goal, own goal, chance).
pub fn moment(res: &MatchResult, e: &MatchEvent, seiten: &[Seite; 2], saat: u64) -> Szene {
    let schuss = res.schuesse.iter().find(|x| x.min == e.min && x.side == e.side && x.pid == e.pid && (x.aus == crate::statistik::TOR) == (e.kind == 0));
    let eigentor = e.kind == 1;
    let art = if eigentor { crate::id("eigentor") } else { match schuss.map_or("", |x| x.art_id()) { "" => crate::id("aufbau"), a => a } };
    let aus = if e.kind <= 1 { crate::statistik::TOR } else { schuss.map_or(crate::statistik::DANEBEN, |x| x.aus) };
    let s = e.side as usize;
    let rng = Rng(saat ^ (e.min as u64) << 32 ^ (e.pid as u64) << 8 ^ e.kind as u64);
    let mut r = Regie { s, seiten, v: vec![], t: 0.0, rng };
    let platz = |p: usize| seiten[s].elf.iter().position(|x| *x == Some(p));
    let sch = if eigentor { None } else { platz(e.pid) }.or_else(|| r.nahe(s, &[], 0.5, 0.86)).unwrap_or(9);
    let spot = |i: usize| seiten[s].plan.ball[i];
    // who sets it up: the one the match drew, else the one who stands right for this kind of chance
    let links = r.rng.chance(0.5);
    let quer0 = if links { 0.12 } else { 0.88 };
    let vor = e.pid2.filter(|_| e.kind == 0).or(schuss.and_then(|x| x.vor)).and_then(platz).filter(|v| *v != sch)
        .or_else(|| match art { "kopf" | "flach" | "eigentor" | "fs_flanke" | "ecke" => r.nahe(s, &[sch], quer0, 0.7), _ => r.nahe(s, &[sch], 0.5, 0.6) }).unwrap_or(if sch == 6 { 7 } else { 6 }); // roh
    let quer = { let q = spot(vor).0; if (q - 0.5).abs() < 0.12 { quer0 } else { q } };
    let aussen = if quer < 0.5 { 5.5 } else { B - 5.5 };
    let ohne = [sch, vor];
    let dy = r.w(-5.0, 5.0);
    match art {
        "ecke" => { // roh
            let y = if quer < 0.5 { 0.6 } else { B - 0.6 };
            r.an(s, vor, 104.5, y); r.t += 1.6; r.an(s, vor, 104.5, y);
            let x = r.w(95.5, 99.0);
            r.an(s, sch, x, 34.0 + dy * 0.8);
        }
        "freistoss" => { // roh
            let x = r.w(78.0, 84.0);
            r.an(s, sch, x, 34.0 + dy * 1.8); r.t += 1.8; r.an(s, sch, x + 0.8, 34.0 + dy * 1.7);
        }
        "elfmeter" => { r.an(s, sch, 94.0, 34.0); r.t += 1.8; r.an(s, sch, 94.0, 34.0); } // roh
        "fs_flanke" => { // roh
            let y = if quer < 0.5 { 10.0 } else { B - 10.0 };
            r.an(s, vor, 76.0, y); r.t += 1.6; r.an(s, vor, 76.0, y);
            r.an(s, sch, 96.0, 34.0 + dy);
        }
        "konter" => { // roh
            let g = 1 - s;
            if let (Some(a), Some(b)) = (r.nahe(g, &[], 0.5, 0.8), r.nahe(s, &ohne, 0.5, 0.35)) {
                let x = r.w(26.0, 36.0);
                r.an(g, a, x + 6.0, 34.0 + dy); r.an(s, b, x, 33.0 + dy);
            }
            let x = r.w(52.0, 60.0);
            r.an(s, vor, x, B * (0.5 + (quer - 0.5) * 0.7));
            r.an(s, vor, x + 18.0, B * (0.5 + (quer - 0.5) * 0.6));
            r.an(s, sch, 91.0, 34.0 + dy);
        }
        "steil" => { r.vorlauf(62.0, quer, &ohne); let x = r.w(62.0, 70.0); r.an(s, vor, x, B * (0.5 + (quer - 0.5) * 0.4)); r.an(s, sch, 90.0, 34.0 + dy * 1.4); } // roh
        "kopf" | "flach" | "eigentor" => { // roh
            // wide play (early crosses from further back, cut-backs from the byline)
            let frueh = r.k().flanken >= 4 && art == crate::id("kopf");
            r.vorlauf(70.0, quer, &ohne);
            if frueh { r.an(s, vor, 80.0, aussen); } else { r.an(s, vor, 82.0, aussen); r.an(s, vor, if art == crate::id("kopf") { 94.0 } else { 99.0 }, aussen + (34.0 - aussen) * 0.2); }
            if eigentor {
                if let Some(g) = seiten[1 - s].elf.iter().position(|x| *x == Some(e.pid)) { r.an(1 - s, g, 100.5, 34.0 + dy * 0.6); }
            } else { let x = if art == crate::id("kopf") { r.w(95.0, 98.5) } else { r.w(91.0, 96.0) }; r.an(s, sch, x, 34.0 + dy); }
        }
        "distanz" => { r.vorlauf(72.0, quer, &ohne); r.an(s, vor, 74.0, 34.0 + (quer - 0.5) * 34.0); let x = r.w(78.0, 83.0); r.an(s, sch, x, 34.0 + dy * 1.6); } // roh
        "abpraller" => { // roh
            r.vorlauf(72.0, quer, &ohne);
            r.an(s, vor, 86.0, 34.0 + (quer - 0.5) * 26.0);
            if seiten[1 - s].elf[0].is_some() { r.an(1 - s, 0, 103.0, 34.0); }
            r.an(s, sch, 96.5, 34.0 + dy * 0.8);
        }
        _ => { r.vorlauf(74.0, quer, &ohne); r.an(s, vor, 78.0, 34.0 + (quer - 0.5) * 24.0); let x = r.w(88.0, 93.0); r.an(s, sch, x, 34.0 + dy * 1.3); }
    }
    let l = *r.v.last().unwrap();
    let z = match aus {
        crate::statistik::TOR => (L + 0.8, r.w(31.4, 36.6)),
        crate::statistik::GEHALTEN => (L - 1.6, r.w(31.8, 36.2)),
        _ => (L + 2.0, if r.rng.chance(0.5) { r.w(26.0, 29.4) } else { r.w(38.6, 42.0) }),
    };
    let (zx, zy) = spiegeln(s, z.0, z.1);
    let halt = if matches!(art, "kopf" | "ecke" | "fs_flanke" | "abpraller" | "eigentor") { 0.12 } else { 0.45 }; // roh
    let ende = (l.t + halt + (l.x - zx).hypot(l.y - zy) / 24.0, zx, zy);
    let standard = matches!(art, "ecke" | "freistoss" | "fs_flanke" | "elfmeter"); // roh
    let v = std::mem::take(&mut r.v);
    Szene::neu(art, Some(e.clone()), Some(aus), v, ende, 1.8, s, standard, seiten)
}

/// Play between the chances: a side keeps the ball the way its plan says until the other one gets it.
pub fn ruhe(seiten: &[Seite; 2], s: usize, saat: u64) -> Szene {
    let mut r = Regie { s, seiten, v: vec![], t: 0.0, rng: Rng(saat ^ 0x5EED) };
    let quer = if r.rng.chance(0.5) { 0.2 } else { 0.8 };
    r.vorlauf(66.0, quer, &[]);
    let letzte: Vec<usize> = r.v.iter().filter(|b| b.s == s).map(|b| b.i).collect();
    if let Some(i) = r.nahe(s, &letzte, quer, 0.75) { let x = r.w(66.0, 76.0); r.an(s, i, x, B * quer); }
    if let Some(i) = r.nahe(1 - s, &[], 1.0 - quer, 0.25) { let x = r.w(76.0, 82.0); r.an(1 - s, i, x, B * (0.5 + (quer - 0.5) * 0.6)); }
    if r.v.is_empty() { r.v.push(Beruehrung { t: 0.0, s, i: 0, x: spiegeln(s, 8.0, 34.0).0, y: 34.0 }); }
    let l = *r.v.last().unwrap();
    let v = std::mem::take(&mut r.v);
    Szene::neu(crate::id("ruhe"), None, None, v, (l.t + 0.8, l.x, l.y), 0.0, s, false, seiten)
}

impl Szene {
    #[allow(clippy::too_many_arguments)]
    fn neu(art: &'static str, ereignis: Option<MatchEvent>, aus: Option<u8>, v: Vec<Beruehrung>, ende: (f32, f32, f32), nach: f32, s: usize, standard: bool, seiten: &[Seite; 2]) -> Szene {
        let mut sz = Szene { art, ereignis, aus, beruehrungen: v, strecken: vec![], ende, dauer: ende.0 + nach, t: 0.0, bilder: vec![], elf: [seiten[0].elf, seiten[1].elf], vorher: None };
        sz.laufen(seiten, s, standard);
        let n = sz.beruehrungen.len();
        for j in 0..n {
            let q = sz.beruehrungen[j];
            let nx = sz.beruehrungen.get(j + 1).copied();
            let t1 = nx.map_or(ende.0, |x| x.t);
            if nx.map_or(aus.is_none(), |x| (x.s, x.i) == (q.s, q.i)) { sz.strecken.push(Strecke { von: q.t, bis: t1, a: (q.s, q.i), b: None, halten: true }); continue; }
            let d = nx.map_or((ende.1 - q.x).hypot(ende.2 - q.y), |x| (x.x - q.x).hypot(x.y - q.y));
            let ab = (t1 - d / if nx.is_none() { 24.0 } else if d > 25.0 { 19.0 } else { 14.0 }).clamp(q.t + 0.1, (t1 - 0.05).max(q.t + 0.1));
            sz.strecken.push(Strecke { von: q.t, bis: ab, a: (q.s, q.i), b: None, halten: true });
            sz.strecken.push(Strecke { von: ab, bis: t1, a: (q.s, q.i), b: nx.map(|x| (x.s, x.i)), halten: false });
        }
        sz
    }
    /// Roughly where the ball is while the players' ways are worked out, and whose it is.
    fn ball_grob(&self, t: f32) -> (f32, f32, usize) {
        let b = &self.beruehrungen;
        let i = b.iter().rposition(|x| x.t <= t).unwrap_or(0);
        let (q, n) = (b[i], b.get(i + 1).map_or(self.ende, |x| (x.t, x.x, x.y)));
        let f = ((t - q.t) / (n.0 - q.t).max(0.01)).clamp(0.0, 1.0);
        (q.x + (n.1 - q.x) * f, q.y + (n.2 - q.y) * f, q.s)
    }
    /// Where a player belongs: his spot of the formation, shifted with the ball (own view in, pitch out).
    fn grund(sd: usize, i: usize, seite: &Seite, bx: f32, by: f32, ball: bool) -> (f32, f32) {
        let (u, uy) = spiegeln(sd, bx, by);
        if i == 0 {
            let x = if !ball && u < 30.0 { (u * 0.14).clamp(1.2, 4.5) } else { (3.0 + u * 0.1).clamp(3.0, 12.0) };
            return spiegeln(sd, x, 34.0 + (uy - 34.0) * if u < 35.0 { 0.16 } else { 0.06 });
        }
        let p = &seite.plan;
        let f = if ball { p.ball[i] } else { p.gegen[i] };
        let entlang = ((f.1 - 0.18) / 0.68).clamp(-0.05, 1.05);
        let (linie, komp) = (p.k.r("linie") as f32, p.k.r("kompakt") as f32); // roh
        let m = (p.k.mentalitaet as f32 - 4.0) * 0.8 + p.ment as f32 * 3.0;
        let (hinten, laenge, breite) = if ball {
            let hinten = (u - 30.0 + m).clamp(16.0, 56.0);
            (hinten, (88.0 - hinten).clamp(36.0, 48.0), 46.0 + 3.0 * p.k.r("seite") as f32) // roh
        } else {
            let hinten = (u - 32.5 + 2.5 * linie + m).clamp(9.0, 16.0 + 7.0 * linie);
            (if u < 22.0 { hinten.min((u - 5.0).max(5.0)) } else { hinten }, 39.0 - 3.0 * komp, 46.0 - 2.5 * komp)
        };
        let mut x = hinten + entlang * laenge;
        // attacking full-backs (playing styles Offensive Full-back, Full-back Finisher) go forward with the ball
        if ball && f.1 < 0.35 && (f.0 - 0.5).abs() > 0.3 && [11, 21].contains(&p.stil[i]) { x += 12.0; }
        let y = 34.0 + (f.0 - 0.5) / 0.7 * breite + (uy - 34.0) * if ball { 0.14 } else { 0.36 };
        spiegeln(sd, x.clamp(3.0, 101.0), y.clamp(2.5, B - 2.5))
    }
    /// Work out the ways of all 22 players: they aim for their place, run for the ball that comes to them, press,
    /// mark and stay onside, with limited speed and acceleration.
    fn laufen(&mut self, seiten: &[Seite; 2], s: usize, standard: bool) {
        let n = (self.dauer / DT).ceil() as usize + 1;
        let an = |sd: usize, i: usize| seiten[sd].elf[i].is_some();
        for k in 0..n {
            let t = k as f32 * DT;
            let (bx, by, hat) = self.ball_grob(t);
            let mut ziel: [[(f32, f32); 11]; 2] = std::array::from_fn(|sd| std::array::from_fn(|i| Self::grund(sd, i, &seiten[sd], bx, by, hat == sd)));
            let prev = k.checked_sub(1).map(|k| self.bilder[k]);
            if standard {
                // a set piece: both sides wait in and around the box
                const VORN: [(f32, f32); 11] = [(8.0, 34.0), (56.0, 44.0), (92.0, 30.0), (91.0, 38.0), (56.0, 24.0), (80.0, 34.0), (84.0, 43.0), (84.0, 25.0), (93.0, 42.0), (96.0, 35.0), (93.0, 26.0)];
                const HINTEN: [(f32, f32); 11] = [(1.2, 34.0), (6.0, 29.5), (8.0, 32.5), (8.0, 36.5), (6.0, 40.0), (11.0, 30.0), (11.0, 38.0), (14.0, 26.0), (17.0, 34.0), (14.0, 43.0), (34.0, 34.0)];
                for i in 0..11 { ziel[s][i] = spiegeln(s, VORN[i].0, VORN[i].1); ziel[1 - s][i] = spiegeln(1 - s, HINTEN[i].0, HINTEN[i].1); }
                // a penalty: only the taker and the keeper in the box
                if self.art == crate::id("elfmeter") { for i in 1..11 { ziel[s][i] = spiegeln(s, VORN[i].0.min(84.0 - (i % 3) as f32), VORN[i].1 * 1.6 - 20.0); ziel[1 - s][i] = spiegeln(1 - s, HINTEN[i].0.max(21.5 + (i % 3) as f32), HINTEN[i].1 * 1.8 - 26.0); } }
                // the wall in front of a direct free kick
                if self.art == crate::id("freistoss") { let b = self.beruehrungen[0]; let (x, y) = spiegeln(s, b.x, b.y); let d = (L - x).hypot(34.0 - y); for (q, i) in [5usize, 6, 7, 9].into_iter().enumerate() { ziel[1 - s][i] = spiegeln(s, x + (L - x) / d * 9.15, y + (34.0 - y) / d * 9.15 + (q as f32 - 1.5) * 1.5); } }
            } else {
                let ab = prev.unwrap_or_else(|| std::array::from_fn(|sd| std::array::from_fn(|i| Pos { x: ziel[sd][i].0, y: ziel[sd][i].1, vx: 0.0, vy: 0.0 })));
                let d = 1 - hat;
                let gx = if d == 0 { 0.0 } else { L };
                let mut o: Vec<usize> = (1..11).filter(|&i| an(d, i)).collect();
                let ent = |i: &usize| (ab[d][*i].x - bx).hypot(ab[d][*i].y - by);
                o.sort_by(|a, b| ent(a).total_cmp(&ent(b)));
                let pr = &seiten[d].plan.k;
                let presser = if pr.r("pressing") >= 4 { 3 } else if pr.r("pressing") <= 2 { 1 } else { 2 }; // roh
                let h = (gx - bx).hypot(34.0 - by).max(1.0);
                for (j, &i) in o.iter().take(presser).enumerate() {
                    let g = [2.2, 5.5, 8.0][j];
                    ziel[d][i] = (bx + (gx - bx) / h * g, by + (34.0 - by) / h * g + if j == 2 { 4.0 } else { 0.0 });
                }
                // near the own goal the others pick up their men, goal side
                if h < 34.0 { for &i in o.iter().skip(presser).take(5) {
                    let m = (1..11).filter(|&q| an(hat, q)).map(|q| (ab[hat][q], (ab[hat][q].x - ab[d][i].x).hypot(ab[hat][q].y - ab[d][i].y))).filter(|x| x.1 < 9.0).min_by(|a, b| a.1.total_cmp(&b.1));
                    if let Some((m, _)) = m { let z = (gx - m.x).hypot(34.0 - m.y).max(1.0); ziel[d][i] = (m.x + (gx - m.x) / z * 1.8, m.y + (34.0 - m.y) / z * 1.8); }
                } }
                // the line of offside in the view of the side with the ball
                let grenze = self.abseits(&ab, hat, bx, seiten) - 0.6;
                for i in 1..11 { let (x, y) = spiegeln(hat, ziel[hat][i].0, ziel[hat][i].1); if x > grenze { ziel[hat][i] = spiegeln(hat, grenze, y); } }
                // two more attack the box when the ball comes in
                if hat == s && self.aus.is_some() && t > self.ende.0 - 2.6 {
                    let mut vorn: Vec<usize> = (1..11).filter(|&i| an(s, i)).collect();
                    vorn.sort_by(|a, b| seiten[s].plan.ball[*b].1.total_cmp(&seiten[s].plan.ball[*a].1));
                    for (j, &i) in vorn.iter().take(3).enumerate() { ziel[s][i] = spiegeln(s, [95.0, 93.0, 88.0][j], [38.0, 29.0, 34.0][j]); }
                }
            }
            // the keeper goes for the shot
            if self.aus.is_some() && t > self.ende.0 - 0.7 { let d = 1 - s; let y = if self.aus == Some(crate::statistik::GEHALTEN) { self.ende.2 } else { 34.0 + (self.ende.2 - 34.0).clamp(-2.6, 2.6) * 0.7 }; ziel[d][0] = spiegeln(d, 1.6, if d == 0 { y } else { B - y }); }
            // the ball: who has it or gets it next runs to the spot
            let mut zeit: [[Option<f32>; 11]; 2] = [[None; 11]; 2];
            let mut wartet = [[false; 11]; 2];
            for (j, q) in self.beruehrungen.iter().enumerate() {
                let vor = if j > 0 { self.beruehrungen[j - 1].t } else { -9.0 };
                let nach = self.beruehrungen.get(j + 1).map_or(self.ende.0, |x| x.t);
                // he sets off early enough to be there in time
                let weg = prev.map_or(0.0, |p| (p[q.s][q.i].x - q.x).hypot(p[q.s][q.i].y - q.y));
                let kommt = t <= q.t && (t >= vor.min(q.t - 3.0) || (q.t - t) * 5.5 <= weg + 5.0);
                if (kommt || t > q.t && t < nach.min(q.t + 0.5)) && zeit[q.s][q.i].is_none() {
                    let rest = (q.t - t).max(0.0);
                    // he waits onside until the pass is about to be played
                    let (mut x, y) = spiegeln(q.s, q.x, q.y);
                    // when the pass to him leaves the foot (as the ball's way below)
                    let ab = if j > 0 { let l = self.beruehrungen[j - 1]; let d = (l.x - q.x).hypot(l.y - q.y); (q.t - d / if d > 25.0 { 19.0 } else { 14.0 }).max(l.t + 0.1) } else { 0.0 };
                    let pass = !standard && j > 0 && self.beruehrungen[j - 1].s == q.s && t < ab + 0.04;
                    if pass { if let Some(p) = prev { x = x.min(self.abseits(&p, q.s, bx, seiten) - 0.6); } }
                    if standard && j > 0 && rest > 1.4 && q.i != self.beruehrungen[0].i { continue; }
                    ziel[q.s][q.i] = spiegeln(q.s, x, y);
                    zeit[q.s][q.i] = Some(rest);
                    wartet[q.s][q.i] = pass;
                }
            }
            // nobody starts offside
            let start = self.abseits(&std::array::from_fn(|sd| std::array::from_fn(|i| Pos { x: ziel[sd][i].0, y: ziel[sd][i].1, vx: 0.0, vy: 0.0 })), s, bx, seiten);
            let mut bild: [[Pos; 11]; 2] = std::array::from_fn(|sd| std::array::from_fn(|i| {
                let z = ziel[sd][i];
                let Some(p) = prev.map(|p| p[sd][i]) else {
                    // the start: his place, but not further from his first touch than he can run
                    let mut a = z;
                    if let Some(q) = self.beruehrungen.iter().find(|q| (q.s, q.i) == (sd, i)) { let d = (z.0 - q.x).hypot(z.1 - q.y); if d > 0.1 { let w = d.min(4.2 * q.t) / d; a = (q.x + (z.0 - q.x) * w, q.y + (z.1 - q.y) * w); } }
                    if !standard && sd == s && i > 0 && self.beruehrungen[0].i != i { let (x, y) = spiegeln(sd, a.0, a.1); a = spiegeln(sd, x.min(start - 0.8), y); }
                    return Pos { x: a.0, y: a.1, vx: 0.0, vy: 0.0 };
                };
                let (dx, dy) = (z.0 - p.x, z.1 - p.y);
                let d = dx.hypot(dy);
                let max = if zeit[sd][i].is_some() { 8.8 } else { 7.0 };
                let v = match zeit[sd][i] { Some(r) if r > 0.05 => (d / r).min(max), _ => (d * 2.4).min(max) };
                let (wx, wy) = if d > 0.01 { (dx / d * v, dy / d * v) } else { (0.0, 0.0) };
                let (ex, ey) = (wx - p.vx, wy - p.vy);
                let a = ex.hypot(ey);
                let m = if a > 10.0 * DT { 10.0 * DT / a } else { 1.0 };
                let (vx, vy) = (p.vx + ex * m, p.vy + ey * m);
                let (mut x, y) = (p.x + vx * DT, p.y + vy * DT);
                if wartet[sd][i] {
                    let grenze = self.abseits(&prev.unwrap(), sd, bx, seiten) - 0.3;
                    let (jetzt, vorher) = (spiegeln(sd, x, y).0, spiegeln(sd, p.x, p.y).0);
                    if jetzt > grenze { x = spiegeln(sd, grenze.max(vorher - 8.0 * DT).min(jetzt), y).0; }
                }
                Pos { x, y, vx, vy }
            }));
            // nobody stands inside another player; the man on the ball and the receiver keep their line
            if k > 0 { for a in 1..22usize { for b in 0..a {
                let ((sa, ia), (sb, ib)) = ((a / 11, a % 11), (b / 11, b % 11));
                if !an(sa, ia) || !an(sb, ib) { continue; }
                let (dx, dy) = (bild[sa][ia].x - bild[sb][ib].x, bild[sa][ia].y - bild[sb][ib].y);
                let d = dx.hypot(dy).max(0.01);
                if d >= 2.4 { continue; }
                let z = ((2.4 - d) * 0.5).min(0.12);
                if zeit[sa][ia].is_none() && ia != 0 { bild[sa][ia].x += dx / d * z; bild[sa][ia].y += dy / d * z; }
                if zeit[sb][ib].is_none() && ib != 0 { bild[sb][ib].x -= dx / d * z; bild[sb][ib].y -= dy / d * z; }
            } } }
            for p in bild.iter_mut().flatten() { p.x = p.x.clamp(-1.0, L + 1.0); p.y = p.y.clamp(-1.0, B + 1.0); }
            self.bilder.push(bild);
        }
    }
    /// The offside line in the attacking side's view: the second-last defender, the ball or the halfway line.
    fn abseits(&self, b: &[[Pos; 11]; 2], s: usize, bx: f32, seiten: &[Seite; 2]) -> f32 {
        let mut v: Vec<f32> = (0..11).filter(|&i| seiten[1 - s].elf[i].is_some()).map(|i| spiegeln(s, b[1 - s][i].x, 0.0).0).collect();
        v.sort_by(|a, b| b.total_cmp(a));
        v.get(1).copied().unwrap_or(L).max(spiegeln(s, bx, 0.0).0).max(L / 2.0)
    }
    fn bild(&self, t: f32) -> &[[Pos; 11]; 2] { &self.bilder[((t / DT).round().max(0.0) as usize).min(self.bilder.len() - 1)] }
    /// Share of the soft cut still to go (1 at the start, 0 after half a second).
    fn schnitt(&self) -> f32 { if self.vorher.is_some() { (1.0 - self.t / 0.5).max(0.0) } else { 0.0 } }
    /// Where a player is at time t of the scene.
    pub fn wo(&self, t: f32, (s, i): (usize, usize)) -> Pos { self.bild(t)[s][i] }
    /// All players now.
    pub fn jetzt(&self) -> [[Pos; 11]; 2] {
        let (mut b, f) = (*self.bild(self.t), self.schnitt());
        if let Some((v, _)) = &self.vorher { for s in 0..2 { for i in 0..11 { let p = &mut b[s][i]; p.x += (v[s][i].x - p.x) * f; p.y += (v[s][i].y - p.y) * f; } } }
        b
    }
    /// The ball at time t: at the foot of its man, or on its way from one player to the next (height 0..1 on long balls).
    pub fn ball(&self, t: f32) -> (f32, f32, f32) {
        for x in &self.strecken {
            if t >= x.bis && !std::ptr::eq(x, self.strecken.last().unwrap()) { continue; }
            if x.halten { let p = self.wo(t, x.a); let v = p.vx.hypot(p.vy).max(1.0); return (p.x + p.vx / v * 0.9, p.y + p.vy / v * 0.9, 0.0); }
            let a = self.wo(x.von, x.a);
            let z = x.b.map(|b| self.wo(x.bis, b)).map_or((self.ende.1, self.ende.2), |p| (p.x, p.y));
            let f = ((t - x.von) / (x.bis - x.von).max(0.01)).clamp(0.0, 1.0);
            let e = if x.b.is_some() { 1.0 - (1.0 - f).powf(1.4) } else { f };
            let hoch = if (a.x - z.0).hypot(a.y - z.1) > 24.0 { (f * std::f32::consts::PI).sin() } else { 0.0 };
            return (a.x + (z.0 - a.x) * e, a.y + (z.1 - a.y) * e, hoch);
        }
        (self.ende.1, self.ende.2, 0.0)
    }
    pub fn ball_jetzt(&self) -> (f32, f32, f32) {
        let (mut b, f) = (self.ball(self.t), self.schnitt());
        if let Some((_, v)) = &self.vorher { b.0 += (v.0 - b.0) * f; b.1 += (v.1 - b.1) * f; }
        b
    }
    /// Take over from the scene before: players and ball glide to their new places.
    pub fn nach(mut self, alt: Option<&Szene>) -> Szene { self.vorher = alt.map(|a| { let b = a.ball_jetzt(); (a.jetzt(), (b.0, b.1)) }); self }
    /// The player on the ball now (side, slot), None while it is on its way.
    pub fn am_ball(&self) -> Option<(usize, usize)> { self.strecken.iter().find(|x| self.t >= x.von && self.t < x.bis).filter(|x| x.halten).map(|x| x.a) }
    pub fn vorbei(&self) -> bool { self.t >= self.dauer }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seiten(c: &crate::game::Career, r: &MatchResult, m: f32) -> [Seite; 2] {
        std::array::from_fn(|s| { let elf = elf_um(r, s as u8, m); Seite { elf, plan: c.szenen_plan(if s == 0 { r.h } else { r.a }, &elf, 0, None) } })
    }
    #[test]
    fn szenen_sind_echter_fussball() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let mut arten = std::collections::BTreeSet::new();
        let mut schuss_fern = std::collections::BTreeMap::new();
        let (mut n, mut fern, mut abseits, mut schnell) = (0, 0, 0, 0.0f32);
        for k in 0..240usize {
            if k % 60 == 0 && k > 0 { c = crate::game::Career::new(crate::world::testwelt(7 + k as u64 / 60), 0, "Test"); } // roh
            c.stil_waehlen(k % 10);
            let g = 1 + k % 17;
            let r = if k % 2 == 0 { c.world.play(0, g, 0, None, None) } else { c.world.play(g, 0, 0, None, None) };
            for e in r.events.iter().filter(|e| ist_moment(e)) {
                let se = seiten(&c, &r, e.min as f32 - 0.01);
                let z = moment(&r, e, &se, k as u64);
                n += 1;
                arten.insert(z.art);
                assert!(z.dauer < 24.0, "{} {}", z.art, z.dauer); // roh
                // the scorer takes the last touch, the outcome is the match's
                let l = *z.beruehrungen.last().unwrap();
                if se[0].elf.contains(&Some(e.pid)) || se[1].elf.contains(&Some(e.pid)) { assert_eq!(se[l.s].elf[l.i], Some(e.pid), "{}", z.art); } // roh
                if e.kind <= 1 { let (x, y) = spiegeln(e.side as usize, z.ende.1, z.ende.2); assert!(x > L && (30.3..=37.7).contains(&y)); }
                for b in z.bilder.windows(2) { for s in 0..2 { for i in 0..11 { schnell = schnell.max((b[1][s][i].x - b[0][s][i].x).hypot(b[1][s][i].y - b[0][s][i].y) / DT); } } }
                for b in &z.bilder { for s in 0..2 { for p in b[s] { assert!((-4.0..=L + 4.0).contains(&p.x) && (-3.0..=B + 3.0).contains(&p.y), "{} {p:?}", z.art); } } } // roh
                for x in z.beruehrungen.iter() { let p = z.wo(x.t, (x.s, x.i)); let w = (p.x - x.x).hypot(p.y - x.y); if w > 6.0 { fern += 1; if x.t == l.t { *schuss_fern.entry(z.art).or_insert(0) += 1; } } }
                // passes of the attacking side in open play: the receiver was not offside when it was played
                if !matches!(z.art, "ecke" | "fs_flanke" | "freistoss" | "elfmeter") { for x in z.strecken.iter().filter(|x| !x.halten) { if let Some(b) = x.b.filter(|b| b.0 == x.a.0) { // roh
                    let lim = z.abseits(z.bild(x.von), b.0, z.ball(x.von).0, &se);
                    if spiegeln(b.0, z.wo(x.von, b).x, 0.0).0 > lim + 1.0 { abseits += 1; }
                } } }
            }
        }
        eprintln!("{n} Szenen {arten:?}, weit weg {fern}, Schütze {schuss_fern:?}, abseits {abseits}, schnellster {schnell:.1} m/s"); // roh
        assert!(n > 300 && arten.len() >= 9);
        assert!(fern * 5 < n, "{fern}");
        assert!(schnell < 16.0, "{schnell}");
        assert!(abseits * 20 < n, "abseits {abseits} von {n}"); // roh
    }
    #[test]
    fn taktik_aendert_die_szene() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let r = c.world.play(0, 1, 0, None, None);
        let hoehe = |c: &crate::game::Career| { let se = seiten(c, &r, 0.0); let z = ruhe(&se, 1, 5); let b = z.bild(1.0); (1..11).map(|i| b[0][i].x).sum::<f32>() / 10.0 };
        c.stil_waehlen(0); let hoch = hoehe(&c);
        c.stil_waehlen(3); let tief = hoehe(&c);
        assert!(hoch > tief + 5.0, "{hoch} {tief}");
        // a red card leaves the slot empty, a substitute takes it over
        let mut q = r.clone();
        q.events = vec![MatchEvent { min: 10, side: 0, kind: 3, pid: q.xi_h[4].1, pid2: None }, MatchEvent { min: 20, side: 0, kind: 5, pid: q.xi_h[7].1, pid2: Some(9999) }];
        let e = elf_um(&q, 0, 30.0);
        assert_eq!((e[4], e[7], e[5]), (None, Some(9999), Some(q.xi_h[5].1)));
    }
    #[test]
    fn eingriff_laesst_gespieltes_stehen() {
        let mut w = crate::world::testwelt(3);
        for k in 0..30usize {
            let mut r = w.play(k % 18, (k + 5) % 18, 0, None, None);
            let alt: Vec<_> = r.schuesse.iter().filter(|x| x.min <= 50).cloned().collect();
            let elf: Vec<usize> = elf_um(&r, 0, 50.0).into_iter().flatten().collect();
            w.rest_neu(&mut r, 50, 0, &elf, 1.1, 0.9);
            let neu: Vec<_> = r.schuesse.iter().filter(|x| x.min <= 50).cloned().collect();
            assert_eq!(alt.len(), neu.len());
            assert!(alt.iter().all(|x| neu.contains(x)));
            for x in 0..2u8 { assert_eq!(r.summe(x, crate::statistik::SCHUESSE) as usize, r.schuesse.iter().filter(|y| y.side == x).count()); }
        }
    }
}
