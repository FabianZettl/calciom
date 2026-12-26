//! The depth of CalcioM's own match simulation (feature "spieltiefe", Fabian 26.12.2026): attack, build-up, defence and
//! keeper of both elevens from the 25 abilities, the duels on the wings and in the air, special abilities and playing
//! styles, and between AI clubs the coaches' styles act on both sides' expected goals; goals and assists go to those who
//! finish and pass well. Measured against an eleven of the same strength, together capped. Numbers: spieltiefe.toml.
//! Without the 25 abilities (the built-in world) everything stays as it was.
use crate::pesdb::pos_index;
use crate::taktik9::Taktik9;
use crate::world::{MatchResult, World};

/// The parts of a team, in the order of `Zahlen::erwartung`: the last two are the special abilities in attack and defence.
const TEILE: [&str; 6] = ["angriff", "aufbau", "abwehr", "tor", "faeh_angriff", "faeh_abwehr"]; // roh
const ANGRIFF: usize = 0;
const AUFBAU: usize = 1;
const ABWEHR: usize = 2;
const TOR: usize = 3;
/// An eleven on its places: position index of the place and player.
pub type Elf = Vec<(usize, usize)>;
/// Why a side's goals move: kind (text key), the side it helps, how much, and the two men of a duel.
#[derive(Clone, Debug)]
pub struct Grund { pub art: &'static str, pub side: u8, pub wert: f32, pub duell: Option<(usize, usize)> }

struct Zahlen {
    deckel: f32, faeh_deckel: f32, duell_deckel: f32,
    je: [f32; 4], duell: [f32; 2], faeh: f32, duell_versatz: [f32; 2],
    gewicht: [[f32; 13]; 3],
    /// Per part and place [a, b]: a + b * strength of the eleven.
    erwartung: [[(f32, f32); 13]; 6],
    skills: [Vec<(u64, f32)>; 2], stile: [[f32; 32]; 2],
    tor: (f32, [f32; 13]), vorlage: (f32, [f32; 13], f32),
    plaene: Vec<[(Taktik9, crate::game::Tactic); 2]>,
    ki: [f32; 4],
}
fn z() -> &'static Zahlen {
    static Z: std::sync::OnceLock<Zahlen> = std::sync::OnceLock::new();
    Z.get_or_init(|| {
        let f = |k: &str| crate::regeln::f("spieltiefe", k); // roh
        let reihe = |k: &str| -> [f32; 13] { let v = crate::regeln::wert("spieltiefe", k); std::array::from_fn(|i| v[i].as_f64().unwrap_or(0.0) as f32) }; // roh
        let faeh = |k: &str| crate::regeln::wert("spieltiefe", &format!("faehigkeiten.{k}")).as_object().unwrap().iter().map(|(n, v)| (n.as_str(), v.as_f64().unwrap_or(0.0) as f32)).collect::<Vec<_>>(); // roh
        let seiten = [faeh(TEILE[ANGRIFF]), faeh(TEILE[ABWEHR])];
        for n in seiten.iter().flatten() { assert!(crate::pesdb::SKILLS.iter().any(|s| s.0 == n.0) || crate::pesdb::STYLES.contains(&n.0), "spieltiefe: {}", n.0); }
        Zahlen {
            deckel: f("deckel.gesamt"), faeh_deckel: f("deckel.faehigkeiten"), duell_deckel: f("deckel.duell"),
            je: std::array::from_fn(|i| f(&format!("je_punkt.{}", TEILE[i]))),
            duell: [f("je_punkt.duell_tempo"), f("je_punkt.duell_luft")], faeh: f("je_punkt.faehigkeit"),
            duell_versatz: [f("erwartung.duell_tempo"), f("erwartung.duell_luft")],
            gewicht: std::array::from_fn(|i| reihe(&format!("gewicht.{}", TEILE[i]))),
            erwartung: TEILE.map(|t| { let v = crate::regeln::wert("spieltiefe", &format!("erwartung.{t}")); std::array::from_fn(|i| { let x = |j: usize| v[i][j].as_f64().unwrap_or(0.0) as f32; (x(0), x(1)) }) }), // roh
            skills: std::array::from_fn(|s| seiten[s].iter().filter_map(|(n, v)| Some((1u64 << crate::pesdb::SKILLS.iter().position(|x| x.0 == *n)?, *v))).collect()),
            stile: std::array::from_fn(|s| std::array::from_fn(|i| crate::pesdb::STYLES.get(i).and_then(|n| seiten[s].iter().find(|x| x.0 == *n)).map_or(0.0, |x| x.1))),
            tor: (f("tor.anteil"), reihe("tor.versatz")), vorlage: (f("vorlage.anteil"), reihe("vorlage.versatz"), f("vorlage.hoch")),
            plaene: (0..crate::taktik9::IDEEN.len()).map(|i| [false, true].map(|ziel| { let k = Taktik9::aus_idee(i); let mut t = crate::game::Tactic::default(); crate::taktik9::uebersetzen(&k, &mut t, ziel); (k, t) })).collect(),
            ki: [f("ki.gegenspiel"), f("ki.passt"), f("ki.fehlt"), f("ki.versatz")],
        }
    })
}
fn mittel(a: &[f32], ix: &[usize]) -> f32 { ix.iter().map(|&i| a[i]).sum::<f32>() / ix.len() as f32 }
fn tempo(a: &[f32]) -> f32 { mittel(a, &[10, 11]) }
fn luft(a: &[f32]) -> f32 { mittel(a, &[7, 13]) }

impl World {
    fn teile_von(&self, p: usize) -> [f32; 6] {
        let (pl, z) = (&self.players[p], z());
        let a = &pl.attrs;
        let faeh = |s: usize| z.skills[s].iter().filter(|x| pl.skills & x.0 != 0).map(|x| x.1).sum::<f32>() + z.stile[s][pl.style as usize & 31];
        [(a[0] + a[6] + a[2] + tempo(a)) / 4.0, mittel(a, &[4, 5, 1]), mittel(a, &[17, 18, 14]), mittel(a, &[20, 21, 22, 23, 24]), faeh(0), faeh(1)]
    }
    fn elf_staerke(&self, elf: &Elf) -> f32 { elf.iter().map(|x| self.players[x.1].ovr).sum::<f32>() / elf.len().max(1) as f32 }
    /// How far each part of the eleven is above what an eleven of its strength has.
    fn mannschaft(&self, elf: &Elf) -> [f32; 6] {
        let (z, s) = (z(), self.elf_staerke(elf));
        let (mut summe, mut gew) = ([0.0f32; 6], [1e-6f32; 6]);
        for &(platz, p) in elf {
            let v = self.teile_von(p);
            for i in 0..6 {
                let g = match i { TOR => (platz == 0) as u8 as f32, 4 => z.gewicht[ANGRIFF][platz], 5 => z.gewicht[ABWEHR][platz], _ => z.gewicht[i][platz] };
                let e = z.erwartung[i][platz];
                summe[i] += g * (v[i] - e.0 - e.1 * s);
                gew[i] += g;
            }
        }
        std::array::from_fn(|i| summe[i] / gew[i])
    }
    /// The duels of `h` going forward against `a`: kind, how much better (above their teams' strength), the two men.
    fn duelle_von(&self, h: &Elf, a: &Elf) -> Vec<(usize, f32, usize, usize)> {
        let (sh, sa) = (self.elf_staerke(h), self.elf_staerke(a));
        let auf = |e: &Elf, plaetze: &[&str]| e.iter().filter(|x| plaetze.iter().any(|n| pos_index(n) as usize == x.0)).map(|x| x.1).collect::<Vec<_>>();
        let w = |p: usize, f: fn(&[f32]) -> f32| f(&self.players[p].attrs);
        let mut v = vec![];
        for (vorn, hinten) in [(["LWF", "LMF"], "RB"), (["RWF", "RMF"], "LB")] { // roh
            if let (Some(&p), Some(&q)) = (auf(h, &vorn).first(), auf(a, &[hinten]).first()) { v.push((0, w(p, tempo) - sh - w(q, tempo) + sa, p, q)); }
        }
        let iv = auf(a, &["CB"]); // roh
        let hoch = |v: Vec<usize>| v.into_iter().max_by(|&p, &q| w(p, luft).total_cmp(&w(q, luft)));
        let mitte = iv.iter().map(|&q| w(q, luft)).sum::<f32>() / iv.len().max(1) as f32;
        if let (Some(p), Some(q)) = (hoch(auf(h, &["CF"])), hoch(iv)) { v.push((1, w(p, luft) - sh - mitte + sa, p, q)); } // roh
        v
    }
    /// What the elevens do to both sides' expected goals (as logarithms) and why. None: switched off or unknown abilities.
    fn kader_wirkung(&self, elf: [&Elf; 2]) -> Option<([f32; 2], Vec<Grund>)> {
        if self.spieltiefe_aus || elf.iter().any(|e| e.is_empty() || e.iter().any(|x| self.players[x.1].attrs.len() != 25)) { return None; }
        let z = z();
        let m = elf.map(|e| self.mannschaft(e));
        let (mut l, mut gruende) = ([0.0f32; 2], vec![]);
        for s in 0..2usize {
            let (wir, die) = (&m[s], &m[1 - s]);
            let faeh = |x: f32| (z.faeh * x).clamp(-z.faeh_deckel / 2.0, z.faeh_deckel / 2.0);
            let mut dazu = |art: &'static str, fuer: usize, w: f32, duell: Option<(usize, usize)>| { l[s] += if fuer == s { w } else { -w }; gruende.push(Grund { art, side: fuer as u8, wert: w, duell }); };
            dazu(TEILE[ANGRIFF], s, z.je[ANGRIFF] * wir[ANGRIFF] + faeh(wir[4]), None);
            dazu(TEILE[AUFBAU], s, z.je[AUFBAU] * wir[AUFBAU], None);
            dazu(TEILE[ABWEHR], 1 - s, z.je[ABWEHR] * die[ABWEHR] + faeh(die[5]), None);
            dazu(TEILE[TOR], 1 - s, z.je[TOR] * die[TOR], None);
            for (art, d, p, q) in self.duelle_von(elf[s], elf[1 - s]) {
                dazu(["duell_tempo", "duell_luft"][art], s, (z.duell[art] * (d - z.duell_versatz[art])).clamp(-z.duell_deckel, z.duell_deckel), Some((p, q))); // roh
            }
        }
        Some((l, gruende))
    }
    /// Two AI clubs: what their coaches' styles do to both sides' expected goals (as logarithms), by the rules of the own tactics.
    fn ki_plaene(&self, klub: [usize; 2], elf: [&Elf; 2]) -> [f32; 2] { self.ki_plaene_d(klub, elf, 0.0) }
    /// ki_plaene with the gap `d` (how much stronger the away side is, World::lage_abstand): each coach leaves his
    /// principle where the gap asks for it (taktik9 ki_plan: clearly weaker deeper, compact, on the counter and longer;
    /// clearly stronger bolder), switch spielideen.toml kiplan.an (mysteini 07.12.).
    fn ki_plaene_d(&self, klub: [usize; 2], elf: [&Elf; 2], d: f32) -> [f32; 2] {
        let z = z();
        let stil = klub.map(|c| self.trainer_stil(c));
        let spieler = elf.map(|e| e.iter().map(|x| x.1).collect::<Vec<usize>>());
        let angepasst = crate::regeln::wert_oder("spielideen", "kiplan.an").and_then(|v| v.as_bool()).unwrap_or(false); // roh
        let eigen: [Option<(Taktik9, crate::game::Tactic)>; 2] = std::array::from_fn(|s| {
            // the coach's own tactic (trainertaktik.rs), adapted to the gap when kiplan.an
            let k = if angepasst { self.ki_plan(klub[s], if s == 0 { d } else { -d }) } else { self.trainer_taktik(klub[s]) };
            let basis = Taktik9::aus_idee(stil[s]);
            if k.regler == basis.regler && k.mentalitaet == basis.mentalitaet && k.nach_gewinn == basis.nach_gewinn { return None; }
            let mut t = crate::game::Tactic::default();
            crate::taktik9::uebersetzen(&k, &mut t, crate::taktik9::zielspieler(self, &spieler[s]));
            Some((k, t))
        });
        let plan: [&(Taktik9, crate::game::Tactic); 2] = std::array::from_fn(|s| eigen[s].as_ref().unwrap_or(&z.plaene[stil[s]][crate::taktik9::zielspieler(self, &spieler[s]) as usize]));
        let mut l = [-z.ki[3]; 2];
        for s in 0..2 {
            let (mut fe, mut fg) = (1.0f32, 1.0f32);
            crate::taktikwirkung::grundwirkung(self, &spieler[s], &plan[s].1, &plan[s].0, &mut fe, &mut fg);
            crate::taktikwirkung::schalterwirkung(&plan[s].0, &mut fe, &mut fg);
            let (a, b) = crate::offen::gegenspiel(&plan[s].0, &plan[1 - s].0).iter().fold((0i8, 0i8), |x, y| (x.0 + y.0, x.1 + y.1));
            let passt = if crate::taktik9::braucht(stil[s]).is_none_or(|b| b.is_empty()) { 0.0 } else { match self.stil_luecken_bei(klub[s], &spieler[s], stil[s]).map_or(0, |v| v.len()) { 0 => z.ki[1], n => -z.ki[2] * n as f32 } };
            l[s] += fe.ln() + z.ki[0] * a as f32 + passt;
            l[1 - s] += fg.ln() + z.ki[0] * b as f32;
        }
        l
    }
    /// The factors on both sides' expected goals at kick-off; `ki`: two AI clubs, their coaches' styles count too. The own
    /// match has its tactics from taktikwirkung.rs.
    pub fn tiefe_faktor(&self, klub: [usize; 2], elf: [&Elf; 2], ki: bool) -> [f32; 2] { self.tiefe_faktor_d(klub, elf, ki, 0.0) }
    /// tiefe_faktor with the gap between the two AI clubs (their coaches adapt their plans to it, mysteini 07.12.).
    pub fn tiefe_faktor_d(&self, klub: [usize; 2], elf: [&Elf; 2], ki: bool, d: f32) -> [f32; 2] {
        let Some((l, _)) = self.kader_wirkung(elf) else { return [1.0; 2] };
        let k = if ki { self.ki_plaene_d(klub, elf, d) } else { [0.0; 2] };
        let d = z().deckel;
        std::array::from_fn(|s| (l[s] + k[s]).exp().clamp(1.0 - d, 1.0 + d))
    }
    /// The factors of the men on the pitch at minute `m` against those of the kick-off, for a redraw of the rest: the same
    /// elevens change nothing.
    pub fn tiefe_jetzt(&self, res: &MatchResult, m: f32) -> [f32; 2] {
        let elf = |m: f32| [0u8, 1].map(|s| tiefe_elf(res, s, m));
        let (start, jetzt) = (elf(0.0), elf(m));
        if self.spieltiefe_aus || start == jetzt { return [1.0; 2]; }
        let klub = [res.h, res.a];
        let (a, b) = (self.tiefe_faktor(klub, [&start[0], &start[1]], false), self.tiefe_faktor(klub, [&jetzt[0], &jetzt[1]], false));
        [b[0] / a[0], b[1] / a[1]]
    }
    fn anteil_wert(&self, p: usize, v: f32, anteil: f32, versatz: &[f32; 13]) -> f32 { let pl = &self.players[p]; pl.ovr + anteil * (v - pl.ovr - versatz[pos_index(&pl.pos) as usize]) }
    /// What counts for scoring in open play: the rating, shifted towards finishing, attacking awareness and heading.
    pub fn torwert(&self, p: usize) -> f32 {
        let pl = &self.players[p];
        if self.spieltiefe_aus || pl.attrs.len() != 25 { return pl.ovr; }
        self.anteil_wert(p, torschuetze(&pl.attrs), z().tor.0, &z().tor.1).max(1.0)
    }
    /// The factor on a player's weight as the man who sets a goal up, from his passes.
    pub fn vorlagenwert(&self, p: usize) -> f32 {
        let a = &self.players[p].attrs;
        if self.spieltiefe_aus || a.len() != 25 { return 1.0; }
        (self.anteil_wert(p, vorbereiter(a), z().vorlage.0, &z().vorlage.1) / 75.0).max(0.01).powf(z().vorlage.2)
    }
    /// What spoke most for the winner (in a draw for either side), when it is worth a word and fits the score.
    fn tiefe_grund(&self, res: &MatchResult) -> Option<Grund> {
        let elf = [0u8, 1].map(|s| tiefe_elf(res, s, 0.0));
        let tore = [res.hg, res.ag];
        self.kader_wirkung([&elf[0], &elf[1]])?.1.into_iter().filter(|g| {
            let s = g.side as usize;
            g.wert >= crate::regeln::f("spieltiefe", "deckel.satz_ab") && tore[s] >= tore[1 - s] && if [TEILE[ABWEHR], TEILE[TOR]].contains(&g.art) { tore[1 - s] <= 1 } else { tore[s] >= 1 } // roh
        }).max_by(|a, b| a.wert.total_cmp(&b.wert))
    }
}
fn torschuetze(a: &[f32]) -> f32 { 0.5 * a[6] + 0.3 * a[0] + 0.2 * a[7] }
fn vorbereiter(a: &[f32]) -> f32 { mittel(a, &[4, 5, 9, 1]) }
/// The eleven of a side at minute `m` on its places.
fn tiefe_elf(res: &MatchResult, side: u8, m: f32) -> Elf {
    let xi = if side == 0 { &res.xi_h } else { &res.xi_a };
    xi.iter().zip(crate::szene::elf_um(res, side, m)).filter_map(|(x, p)| Some((pos_index(&x.0) as usize, p?))).collect()
}
/// A line-up of World::lineup as an `Elf`.
pub fn elf(xi: &[(String, usize, f32)]) -> Elf { xi.iter().map(|x| (pos_index(&x.0) as usize, x.1)).collect() }

impl crate::game::Career {
    /// The match report's sentence for our simulated match: which strength of the elevens counted most.
    pub fn tiefe_satz(&mut self, res: &MatchResult) -> Option<String> {
        let g = self.world.tiefe_grund(res)?;
        let (wir, die) = if g.side == 0 { (res.h, res.a) } else { (res.a, res.h) };
        let name = |c: usize| self.world.clubs[c].name.clone();
        let (a, b) = match g.duell { Some((p, q)) => (self.world.players[p].name.clone(), self.world.players[q].name.clone()), None => (name(wir), name(die)) };
        let key = self.vkey(&format!("ui.tiefe.{}", g.art), &a); // roh
        Some(crate::tf!(&key, a, b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A real database (only read), given by hand in CALCIOM_WELT.
    fn echt(seed: u64) -> World {
        let mut w = World::from_pesdb(std::path::Path::new(&std::env::var("CALCIOM_WELT").expect("CALCIOM_WELT")), seed).unwrap(); // roh
        w.trainer_ausstatten(None);
        w
    }
    /// The built-in world with the abilities every place has on average; two clubs of one league with their elevens.
    fn welt() -> (World, [usize; 2], [Elf; 2]) {
        let mut w = crate::world::testwelt(5);
        for p in &mut w.players {
            let e = |i: usize| { let x = z().erwartung[i][pos_index(&p.pos) as usize]; x.0 + x.1 * p.ovr };
            p.attrs = vec![p.ovr; 25];
            for (i, werte) in [(ANGRIFF, &[0, 2, 6, 10, 11][..]), (AUFBAU, &[1, 4, 5]), (ABWEHR, &[14, 17, 18]), (TOR, &[20, 21, 22, 23, 24])] { for &k in werte { p.attrs[k] = e(i); } }
        }
        let e = [0, 1].map(|c| elf(&w.lineup(c, 0, &[]).0));
        (w, [0, 1], e)
    }
    fn platz(e: &Elf, pos: &str) -> Vec<usize> { e.iter().filter(|x| x.0 == pos_index(pos) as usize).map(|x| x.1).collect() }
    fn faktor(w: &World, k: [usize; 2], e: &[Elf; 2], ki: bool) -> [f32; 2] { w.tiefe_faktor(k, [&e[0], &e[1]], ki) }

    #[test]
    fn bessere_werte_bei_gleicher_staerke() {
        let (w, k, e) = welt();
        let v = faktor(&w, k, &e, false);
        let mit = |wer: &[&str], werte: &[usize]| { let mut x = w.clone(); for pos in wer { for p in platz(&e[0], pos) { for &i in werte { x.players[p].attrs[i] += 8.0; } } } faktor(&x, k, &e, false) };
        let vorn = mit(&["CF", "LWF", "RWF"], &[0, 2, 6]);
        assert!(vorn[0] > v[0] * 1.01 && vorn[1] == v[1], "attack: more own goals {v:?} {vorn:?}");
        let pass = mit(&["CMF", "DMF"], &[4, 5]);
        assert!(pass[0] > v[0] * 1.005 && pass[1] == v[1], "build-up {v:?} {pass:?}");
        let hinten = mit(&["CB", "LB", "RB"], &[17, 18]);
        assert!(hinten[0] == v[0] && hinten[1] < v[1] * 0.99, "defence: fewer against {v:?} {hinten:?}");
        let tw = mit(&["GK"], &[20, 21, 22, 23, 24]);
        assert!(tw[0] == v[0] && tw[1] < v[1] * 0.99, "keeper {v:?} {tw:?}");
        // special abilities: a small step, never above their own cap
        let mut x = w.clone();
        for y in &e[0] { x.players[y.1].skills = u64::MAX; }
        let f = faktor(&x, k, &e, false)[0] / v[0];
        assert!(f > 1.0 && f < 1.031, "{f}");
    }
    #[test]
    fn duelle_wirken_klein() {
        let (w, k, e) = welt();
        let v = faktor(&w, k, &e, false);
        // our left winger meets their right back
        let mut x = w.clone();
        for i in [10, 11] { x.players[platz(&e[1], "RB")[0]].attrs[i] -= 10.0; }
        let schnell = faktor(&x, k, &e, false);
        assert!(schnell[0] > v[0] * 1.005 && schnell[0] < v[0] * 1.031, "{v:?} {schnell:?}");
        let mut x = w.clone();
        for p in platz(&e[1], "CB") { for i in [7, 13] { x.players[p].attrs[i] += 10.0; } }
        assert!(faktor(&x, k, &e, false)[0] < v[0], "strong in the air at the back");
    }
    #[test]
    fn passender_stil_zwischen_ki_vereinen() {
        let (mut w, k, e) = welt();
        // the coach counters: he needs fast wide players (spielideen.toml)
        for c in k { w.clubs[c].trainer = None; w.clubs[c].style = 0; }
        w.clubs[0].style = -1;
        let tempo = |d: f32| { let mut x = w.clone(); for p in x.clubs[0].squad.clone() { if matches!(x.players[p].pos.as_str(), "LB" | "RB" | "LWF" | "RWF" | "LMF" | "RMF") { for i in [10, 11] { x.players[p].attrs[i] += d; } } } faktor(&x, k, &e, true)[0] / faktor(&x, k, &e, false)[0] };
        assert!(tempo(15.0) > tempo(-5.0) * 1.03, "{} {}", tempo(15.0), tempo(-5.0));
        // our own match has its tactics from the tactics board: the coaches' styles stay out
        let own = Some((0, 0, vec![], 0i8));
        let (mut a, mut b) = (w.clone(), w.clone());
        b.spieltiefe_aus = true;
        let (ra, rb) = (a.play(0, 1, 1, own.clone(), None), b.play(0, 1, 1, own, None));
        let q = World::torerwartung_roh(ra.lh) / World::torerwartung_roh(rb.lh);
        assert!((q - faktor(&w, k, &e, false)[0]).abs() < 1e-3, "{} {}", ra.lh, rb.lh);
    }
    #[test]
    fn deckel_schalter_und_welt_ohne_werte() {
        let (mut w, k, e) = welt();
        for x in &e[0] { w.players[x.1].attrs = vec![99.0; 25]; w.players[x.1].skills = u64::MAX; }
        for x in &e[1] { w.players[x.1].attrs = vec![40.0; 25]; }
        let f = faktor(&w, k, &e, true);
        assert_eq!(f, [1.15, 0.85]);
        w.spieltiefe_aus = true;
        assert_eq!(faktor(&w, k, &e, true), [1.0; 2]);
        assert_eq!((w.torwert(e[0][9].1), w.vorlagenwert(e[0][9].1)), (w.players[e[0][9].1].ovr, 1.0));
        w.spieltiefe_aus = false;
        w.players[e[1][3].1].attrs.clear();
        assert_eq!(faktor(&w, k, &e, true), [1.0; 2], "one man without abilities: as before");
        let mut c = crate::game::Career::new(crate::world::testwelt(5), 0, "Test");
        c.set_feature("spieltiefe", false);
        assert!(c.world.spieltiefe_aus);
        c.aus.clear(); c.eingespielt_stand();
        assert!(!c.world.spieltiefe_aus);
    }
    /// The rest of a running match: the same elevens change nothing, a substitute does.
    #[test]
    fn auswechslung_im_laufenden_spiel() {
        let (mut w, _, e) = welt();
        let mut r = w.play(0, 1, 1, None, Some((0, 0)));
        r.events.clear();
        assert_eq!(w.tiefe_jetzt(&r, 60.0), [1.0; 2]);
        let raus = platz(&e[0], "CF")[0];
        let rein = w.clubs[0].squad.iter().copied().find(|p| !e[0].iter().any(|x| x.1 == *p)).unwrap();
        w.players[rein] = crate::world::Player { id: w.players[rein].id, ..w.players[raus].clone() };
        for i in [0, 2, 6] { w.players[rein].attrs[i] += 12.0; }
        r.events.push(crate::world::MatchEvent { min: 60, side: 0, kind: 5, pid: raus, pid2: Some(rein) });
        assert_eq!(w.tiefe_jetzt(&r, 59.0), [1.0; 2]);
        let f = w.tiefe_jetzt(&r, 60.0);
        assert!(f[0] > 1.005 && f[1] == 1.0, "{f:?}");
        // both redraws use it: with the finisher on more goals than with the switch off
        let mut tore = |w: &mut World| { w.rng = crate::world::Rng(9); (0..6000).map(|_| { let mut x = r.clone(); let elf: Vec<usize> = crate::szene::elf_um(&x, 0, 60.0).into_iter().flatten().collect(); w.rest_neu(&mut x, 60, 0, &elf, 1.0, 1.0); x.hg as u32 }).sum::<u32>() };
        for i in [0, 2, 6] { w.players[rein].attrs[i] = 99.0; }
        let mit = tore(&mut w);
        w.spieltiefe_aus = true;
        assert!(mit > tore(&mut w));
    }
    #[test]
    fn wer_trifft_und_wer_vorlegt() {
        let (mut w, _, e) = welt();
        let (elf, gegner): (Vec<usize>, Vec<usize>) = (e[0].iter().map(|x| x.1).collect(), e[1].iter().map(|x| x.1).collect());
        let (st, zm) = (platz(&e[0], "LWF")[0], platz(&e[0], "CMF")[0]);
        let mut zaehlen = |w: &mut World| { w.rng = crate::world::Rng(4); let mut r = MatchResult { h: 0, a: 1, ..Default::default() }; for _ in 0..8000 { w.tor_ziehen(&mut r, 1, 0, &elf, &gegner); } let offen: Vec<_> = r.events.iter().filter(|e| e.kind == 0).collect(); (offen.iter().filter(|e| e.pid == st).count(), offen.iter().filter(|e| e.pid2 == Some(zm)).count()) };
        let vor = zaehlen(&mut w);
        for i in [0, 6] { w.players[st].attrs[i] += 15.0; }
        for i in [4, 5, 9] { w.players[zm].attrs[i] += 15.0; }
        let nach = zaehlen(&mut w);
        assert!(nach.0 as f32 > vor.0 as f32 * 1.08 && nach.1 as f32 > vor.1 as f32 * 1.03, "{vor:?} {nach:?}");
    }
    #[test]
    fn spielbericht_nennt_den_grund() {
        let (mut w, _, e) = welt();
        for x in &e[1] { for a in &mut w.players[x.1].attrs { *a -= 3.0; } }
        for i in [10, 11] { w.players[platz(&e[1], "RB")[0]].attrs[i] = 45.0; }
        let mut c = crate::game::Career::new(w, 0, "Test");
        let r = c.world.play(0, 1, 0, None, Some((2, 1)));
        let s = c.tiefe_satz(&r).unwrap();
        assert!(!s.contains('%') && s.len() > 20, "{s}");
        // nothing that speaks for the side that lost, and nothing with the switch off
        let v = MatchResult { hg: 0, ag: 3, ..r.clone() };
        assert!(c.world.tiefe_grund(&v).is_none_or(|g| g.side == 1));
        c.set_feature("spieltiefe", false);
        assert!(c.tiefe_satz(&r).is_none());
    }
    /// The tables [erwartung], tor.versatz, vorlage.versatz and ki.versatz of spieltiefe.toml from a real database:
    /// CALCIOM_WELT=… cargo test erwartung_messen -- --ignored --nocapture
    #[test]
    #[ignore]
    fn erwartung_messen() {
        let w = echt(1);
        let klubs: Vec<usize> = (0..w.clubs.len()).filter(|&c| w.leagues[w.clubs[c].league].detail <= 1 && w.clubs[c].squad.len() >= 16 && w.clubs[c].squad.iter().all(|&p| w.players[p].attrs.len() == 25)).collect();
        // the formation AI clubs play counts for its places, the others only for the places it lacks
        let mut punkte: [Vec<(f32, [f32; 6])>; 13] = Default::default();
        for f in 0..5 { for &c in &klubs {
            let e = elf(&w.lineup(c, f, &[]).0);
            let s = w.elf_staerke(&e);
            for (platz, p) in e { if f == 0 || !crate::world::formation_slots(0).iter().any(|n| pos_index(n) as usize == platz) { punkte[platz].push((s, w.teile_von(p))); } }
        } }
        let gerade = |v: &[(f32, f32)]| { let n = v.len().max(1) as f32; let (mx, my) = (v.iter().map(|x| x.0).sum::<f32>() / n, v.iter().map(|x| x.1).sum::<f32>() / n); let b = v.iter().map(|x| (x.0 - mx) * (x.1 - my)).sum::<f32>() / v.iter().map(|x| (x.0 - mx).powi(2)).sum::<f32>().max(1e-6); (my - b * mx, b) };
        for (i, t) in TEILE.iter().enumerate() {
            let mut r: Vec<(f32, f32)> = punkte.iter().map(|v| gerade(&v.iter().map(|x| (x.0, x.1[i])).collect::<Vec<_>>())).collect();
            r[11] = ((r[8].0 + r[12].0) / 2.0, (r[8].1 + r[12].1) / 2.0); // no formation has a second striker: between AMF and CF
            println!("{t} = [{}]", r.iter().map(|x| format!("[{:.2}, {:.4}]", x.0, x.1)).collect::<Vec<_>>().join(", "));
        }
        for (n, f) in [("tor", torschuetze as fn(&[f32]) -> f32), ("vorlage", vorbereiter)] {
            let v: Vec<String> = crate::pesdb::POS.iter().map(|pos| { let d: Vec<f32> = klubs.iter().flat_map(|&c| &w.clubs[c].squad).map(|&p| &w.players[p]).filter(|p| p.pos == *pos).map(|p| f(&p.attrs) - p.ovr).collect(); format!("{:.1}", d.iter().sum::<f32>() / d.len().max(1) as f32) }).collect();
            println!("{n}.versatz = [{}]", v.join(", "));
        }
        let elfen: std::collections::HashMap<usize, Elf> = w.leagues.iter().filter(|l| l.detail <= 1).flat_map(|l| &l.teams).map(|&c| (c, elf(&w.lineup(c, 0, &[]).0))).collect();
        let (mut d, mut ki, mut n) = ([(0.0f32, 0.0f32); 2], 0.0f32, 0.0f32);
        for l in w.leagues.iter().filter(|l| l.detail <= 1) { for &h in &l.teams { for &a in &l.teams {
            if h == a { continue; }
            let (eh, ea) = (&elfen[&h], &elfen[&a]);
            for x in w.duelle_von(eh, ea) { d[x.0].0 += x.1; d[x.0].1 += 1.0; }
            let k = w.ki_plaene([h, a], [eh, ea]); ki += k[0] + k[1] + 2.0 * z().ki[3]; n += 2.0;
        } } }
        println!("duell_tempo = {:.2}\nduell_luft = {:.2}\nki.versatz = {:.4}", d[0].0 / d[0].1, d[1].0 / d[1].1, ki / n);
    }
    /// Whole seasons of every top league, each with the switch off and on from the same seeds: means over the league seasons
    /// and the difference with its standard error. CALCIOM_WELT=… CALCIOM_N=<seasons> cargo test tiefe_messen -- --ignored --nocapture
    #[test]
    #[ignore]
    fn tiefe_messen() {
        const WAS: [&str; 12] = ["goals", "home wins %", "draws %", "wins with 5+ goals %", "wins with 7+ goals %", "points first", "points last", "top scorer", "top five scorers", "clear favourite wins %", "best assists", "ms a match"];
        let n = std::env::var("CALCIOM_N").ok().and_then(|x| x.parse().ok()).unwrap_or(8u64);
        let basis = echt(1);
        let ligen: Vec<usize> = (0..basis.leagues.len()).filter(|&l| basis.leagues[l].detail <= 1 && basis.leagues[l].teams.len() >= 16).collect();
        let saison = |w: &mut World, l: usize, saat: u64| -> ([f64; 12], f64) {
            w.rng = crate::world::Rng(saat * 7919 + l as u64 + 1);
            let teams = w.leagues[l].teams.clone();
            for &c in &teams { for p in w.clubs[c].squad.clone() { w.players[p].goals = 0; } }
            let (mut z, mut fav, mut punkte) = ([0.0f64; 12], 0.0, std::collections::HashMap::<usize, u32>::new());
            let (mut tore, mut vor) = (std::collections::HashMap::<usize, u32>::new(), std::collections::HashMap::<usize, u32>::new());
            let t0 = std::time::Instant::now();
            for r in 1..teams.len() { for i in 0..teams.len() {
                let (h, a) = (teams[i], teams[(i + r) % teams.len()]);
                let m = w.play(h, a, 1, None, None);
                let (x, y) = (m.hg, m.ag);
                z[0] += (x + y) as f64; z[1] += (x > y) as u8 as f64; z[2] += (x == y) as u8 as f64;
                z[3] += (x != y && x.max(y) >= 5) as u8 as f64; z[4] += (x != y && x.max(y) >= 7) as u8 as f64;
                *punkte.entry(h).or_default() += if x > y { 3 } else { (x == y) as u32 };
                *punkte.entry(a).or_default() += if y > x { 3 } else { (x == y) as u32 };
                if (m.sh - m.sa).abs() >= 6.0 { fav += 1.0; z[9] += ((m.sh > m.sa) == (x > y) && x != y) as u8 as f64; }
                for e in m.events.iter().filter(|e| e.kind == 0) { w.players[e.pid].goals += 1; *tore.entry(e.pid).or_default() += 1; if let Some(q) = e.pid2 { *vor.entry(q).or_default() += 1; } }
            } }
            let sp = (teams.len() * (teams.len() - 1)) as f64;
            z[11] = t0.elapsed().as_secs_f64() * 1000.0;
            z[0] /= sp; z[11] /= sp;
            for i in 1..5 { z[i] *= 100.0 / sp; }
            z[5] = *punkte.values().max().unwrap() as f64; z[6] = *punkte.values().min().unwrap() as f64;
            let mut t: Vec<u32> = tore.into_values().collect(); t.sort_by_key(|x| std::cmp::Reverse(*x));
            z[7] = t[0] as f64; z[8] = t.iter().take(5).sum::<u32>() as f64 / 5.0; z[10] = vor.into_values().max().unwrap_or(0) as f64;
            (z, fav)
        };
        // the strengths are the same before and after, so is the number of matches with a clear favourite (6 points)
        let roh: Vec<(([f64; 12], f64), ([f64; 12], f64))> = std::thread::scope(|sc| {
            let faeden: Vec<_> = (0..6u64).map(|f| { let (basis, ligen, saison) = (&basis, &ligen, &saison); sc.spawn(move || {
                let mut w = basis.clone();
                (0..n).filter(|s| s % 6 == f).flat_map(|s| ligen.iter().map(|&l| { w.spieltiefe_aus = true; let a = saison(&mut w, l, s); w.spieltiefe_aus = false; (a, saison(&mut w, l, s)) }).collect::<Vec<_>>()).collect::<Vec<_>>()
            }) }).collect();
            faeden.into_iter().flat_map(|f| f.join().unwrap()).collect()
        });
        let k = roh.len() as f64 * 100.0 / roh.iter().map(|p| p.0.1).sum::<f64>();
        let paare: Vec<([f64; 12], [f64; 12])> = roh.iter().map(|p| { let (mut a, mut b) = (p.0.0, p.1.0); a[9] *= k; b[9] *= k; (a, b) }).collect();
        println!("{} leagues, {} league seasons", ligen.len(), paare.len());
        for (i, was) in WAS.iter().enumerate() {
            let v: Vec<(f64, f64)> = paare.iter().map(|p| (p.0[i], p.1[i])).collect();
            let m = |f: &dyn Fn(&(f64, f64)) -> f64| { let k = v.len() as f64; let m = v.iter().map(f).sum::<f64>() / k; (m, (v.iter().map(|x| (f(x) - m).powi(2)).sum::<f64>() / (k - 1.0) / k).sqrt()) };
            let (a, b, d) = (m(&|x| x.0), m(&|x| x.1), m(&|x| x.1 - x.0));
            println!("{was:24} before {:7.3} (se {:.3})  after {:7.3} (se {:.3})  difference {:+.3} (se {:.3})", a.0, a.1, b.0, b.1, d.0, d.1);
        }
        // how much each reason moves a side's goals, and all together
        let mut arten = std::collections::BTreeMap::<&str, Vec<f32>>::new();
        for &l in &ligen { let t: Vec<(usize, Elf)> = basis.leagues[l].teams.iter().map(|&c| (c, elf(&basis.lineup(c, 0, &[]).0))).collect(); for (h, eh) in &t { for (a, ea) in &t {
            if h == a { continue; }
            for g in basis.kader_wirkung([eh, ea]).unwrap().1 { arten.entry(g.art).or_default().push(g.wert); }
            for x in basis.ki_plaene([*h, *a], [eh, ea]) { arten.entry("coaches").or_default().push(x); }
            for x in basis.tiefe_faktor([*h, *a], [eh, ea], true) { arten.entry("together").or_default().push(x.ln()); }
        } } }
        for (k, v) in arten { let m = v.iter().sum::<f32>() / v.len() as f32; println!("{k:14} mean {m:+.4}, spread {:.4}, largest {:.3}", (v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt(), v.iter().fold(0.0f32, |a, x| a.max(x.abs()))); }
    }
    /// The mean of all factors (as logarithms) over the pairings of the top leagues as they are now, and of each reason.
    fn lage(w: &World) -> (f32, std::collections::BTreeMap<&'static str, f32>) {
        let (mut s, mut n, mut je) = (0.0f32, 0.0f32, std::collections::BTreeMap::new());
        for l in w.leagues.iter().filter(|l| l.detail <= 1) { let t: Vec<(usize, Elf)> = l.teams.iter().map(|&c| (c, elf(&w.lineup(c, 0, &[]).0))).collect(); for (h, eh) in &t { for (a, ea) in &t {
            if h == a { continue; }
            for x in w.tiefe_faktor([*h, *a], [eh, ea], true) { s += x.ln(); }
            for g in w.kader_wirkung([eh, ea]).map(|x| x.1).unwrap_or_default() { *je.entry(g.art).or_default() += g.wert; }
            *je.entry("coaches").or_default() += w.ki_plaene([*h, *a], [eh, ea]).iter().sum::<f32>();
            n += 2.0;
        } } }
        for x in je.values_mut() { *x /= n; }
        (s / n, je)
    }
    /// How long a career's days take with a real database, and what the season looks like with form, injuries and
    /// transfers. CALCIOM_AUS=1: switch off. CALCIOM_TAGE=<days>, CALCIOM_SAAT=<seed>
    #[test]
    #[ignore]
    fn saison_dauer() {
        let w = echt(std::env::var("CALCIOM_SAAT").ok().and_then(|x| x.parse().ok()).unwrap_or(2));
        let own = w.leagues[0].teams[0];
        let mut c = crate::game::Career::new(w, own, "Test");
        c.mensch.vertrag_bis = u32::MAX;
        let aus = std::env::var("CALCIOM_AUS").is_ok();
        c.set_feature("spieltiefe", !aus);
        let tage = std::env::var("CALCIOM_TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(crate::world::LEAGUE_END + 2);
        let t = std::time::Instant::now();
        while c.world.day < tage {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.ultimatum = None; c.fired = false;
            c.end_day().unwrap();
        }
        c.world.spieltiefe_aus = false;
        let (m, je) = lage(&c.world);
        println!("day {tage}: together mean {m:+.4}, {je:?}");
        let f: Vec<_> = c.world.leagues.iter().filter(|l| l.detail <= 1).flat_map(|l| &l.fixtures).filter(|f| f.hg >= 0).collect();
        let n = f.len() as f32;
        println!("off {aus}: {tage} days in {:.1} s; {n} matches, goals {:.3}, home {:.1} %, draws {:.1} %", t.elapsed().as_secs_f32(), f.iter().map(|f| (f.hg + f.ag) as f32).sum::<f32>() / n, f.iter().filter(|f| f.hg > f.ag).count() as f32 * 100.0 / n, f.iter().filter(|f| f.hg == f.ag).count() as f32 * 100.0 / n);
    }
}
