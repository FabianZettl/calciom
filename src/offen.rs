//! The open match (Fabian 30.11.: "what we do in the match must have consequences"): the own simulated match is not
//! settled at kick-off. Every few minutes the goals, cards and chances still to come are drawn again from how things
//! stand on the pitch: both elevens with their stamina and missing men, mentality, shouts, the tactics as they are now
//! against the opponent's plan, and what he changes himself. Without any intervention the results keep the same spread:
//! the rest is drawn under the same rates and the same weight of draws as at kick-off. Numbers: taktikwirkung.toml [offen].
use crate::game::{Career, Tactic};
use crate::szene::elf_um;
use crate::taktik9::Taktik9;
use crate::world::{MatchEvent, MatchResult, World, OWN_GOAL, RED_PER_TEAM, YELLOW_PER_TEAM};

fn r(k: &str) -> f32 { crate::regeln::f("taktikwirkung", &format!("offen.{k}")) }
fn paar(k: &str) -> (f32, f32) { let v = crate::regeln::wert("taktikwirkung", &format!("offen.{k}")); let x = |i: usize| v[i].as_f64().unwrap_or(1.0) as f32; (x(0), x(1)) }
pub const ZURUFE: [&str; 6] = ["antreiben", "beruhigen", "konzentration", "fluegel", "pressing", "zeit"]; // roh

/// What the running match remembers.
#[derive(Clone)]
pub struct Offen {
    /// The last block drawn (minute).
    pub bis: u8,
    /// Our plan and the opponent's at kick-off, and the opponent's now.
    start: Taktik9, taktik_start: Tactic, gegner_start: Taktik9,
    pub gegner: Taktik9,
    /// Goal factors of our tactics at kick-off (they are in the match's rates already).
    tw0: (f32, f32),
    saetze: Vec<String>,
    /// What the half-time talk gave, the running shout (index, until), when we last changed the tactics.
    pub halbzeit: f32,
    pub zuruf: Option<(usize, f32)>,
    pub geaendert: Option<f32>,
    plan_b: bool,
    /// The opponent's mentality now, −1, 0, 1.
    pub gegner_ment: i8,
    /// What works at the moment: text, good for us or not.
    pub gruende: Vec<(String, bool)>,
    /// News for the ticker (minute, text).
    pub meldungen: Vec<(u8, String)>,
}

/// The state of play the rest is drawn from: goal rates of both sides for a whole match, how likely each side gets
/// cards, and the weights of the kinds of chances (statistik.toml `arten`).
#[derive(Clone)]
pub struct Lage { pub rate: [f32; 2], pub karten: [f32; 2], pub misch: [Vec<f32>; 2] }

/// Weights of the kinds of chances from a plan against the other one.
fn mischung(k: &Taktik9, g: &Taktik9, fluegel: bool) -> Vec<f32> {
    let d = |t: &Taktik9, n: &str| t.r(n) as f32 - 3.0;
    let (tempo, seite, pass, linie) = (d(k, "tempo"), d(k, "seite") + if fluegel { 1.5 } else { 0.0 }, d(k, "passweg"), d(g, "linie")); // roh
    let flanken = k.flanken.clamp(1, 5) as f32 - 3.0;
    crate::regeln::wert("statistik", "chancen.arten").as_array().into_iter().flatten().map(|a| (1.0 + match a["id"].as_str().unwrap_or("") {
        "aufbau" => -0.2 * tempo - 0.1 * pass, // roh
        "steil" => 0.15 * tempo + 0.2 * linie, // roh
        "kopf" => 0.3 * flanken + 0.2 * seite, // roh
        "flach" => 0.25 * seite - 0.15 * flanken, // roh
        "konter" => 0.2 * tempo + 0.15 * linie + match k.nach_gewinn { 1 => 0.4, 2 => -0.4, _ => 0.0 }, // roh
        "distanz" => -0.2 * linie + 0.1 * pass, // roh
        _ => 0.0,
    }).clamp(0.25, 2.5)).collect()
}

/// Moves of one plan against the other: (our goals, theirs) in steps, with the text key of each.
fn gegenspiel(k: &Taktik9, g: &Taktik9) -> Vec<(i8, i8, &'static str)> {
    let mut v = vec![];
    let (w, o) = (|n: &str| k.r(n), |n: &str| g.r(n));
    if w("tempo") >= 4 && o("linie") >= 4 { v.push((1, 0, "ui.offen.raum_dahinter")); } // roh
    if w("passweg") >= 4 && o("pressing") >= 4 { v.push((1, 0, "ui.offen.pressing_ueberspielt")); } // roh
    if w("passweg") <= 2 && o("pressing") >= 4 { v.push((0, 1, "ui.offen.im_pressing")); } // roh
    if o("linie") <= 2 && (w("seite") >= 4 || k.flanken >= 4) { v.push((1, 0, "ui.offen.ueber_aussen")); } // roh
    if o("linie") <= 2 && w("tempo") >= 4 && w("passweg") >= 4 { v.push((-1, 0, "ui.offen.kein_raum")); } // roh
    if w("linie") >= 4 && o("tempo") >= 4 { v.push((0, 1, "ui.offen.raum_hinter_uns")); } // roh
    if w("pressing") >= 4 && o("passweg") <= 2 { v.push((1, 0, "ui.offen.aufbau_gestoert")); } // roh
    if w("kompakt") >= 4 && o("seite") >= 4 { v.push((0, 1, "ui.offen.fluegel_offen")); } // roh
    if w("linie") <= 2 && w("kompakt") >= 4 && o("tempo") >= 4 { v.push((0, -1, "ui.offen.dicht")); } // roh
    v
}

/// The players' stamina: the plan's pressing costs legs.
pub fn verbrauch(k: &Taktik9) -> f32 { 1.0 + r("kraft_pressing") * (k.r("pressing") as f32 - 3.0) } // roh

impl World {
    /// Strength of a side's eleven at minute `m`, each on his slot, tired legs and missing men counted.
    fn staerke_um(&self, res: &MatchResult, side: u8, m: f32, verbrauch: f32) -> f32 {
        let xi = if side == 0 { &res.xi_h } else { &res.xi_a };
        let elf = elf_um(res, side, m);
        xi.iter().zip(elf).filter_map(|((slot, _), p)| p.map(|p| {
            let fit = self.players[p].fit;
            self.eff(p, slot) - r("kraft_je_punkt") * verbrauch * (fit - crate::pages::live_kraft(res, side, p, m, fit))
        })).sum::<f32>() / 11.0
    }
    /// Draw everything after minute `ab` from the state of play: cards, goals, chances and the shots with their figures.
    pub fn rest_offen(&mut self, res: &mut MatchResult, ab: u8, l: &Lage) {
        let ab = ab.min(89);
        let rest = (90 - ab) as f32 / 90.0;
        res.events.retain(|e| e.min <= ab || matches!(e.kind, 4 | 5));
        // whoever went off before cannot come on, go off or get hurt later
        for s in 0..2u8 { loop {
            let i = res.events.iter().position(|e| e.side == s && e.min > ab && matches!(e.kind, 4 | 5) && {
                let vor = elf_um(res, s, e.min as f32 - 0.5);
                !vor.contains(&Some(e.pid)) || e.kind == 5 && e.pid2.is_some_and(|p| vor.contains(&Some(p)))
            });
            match i { Some(i) => { res.events.remove(i); } None => break }
        } }
        for s in 0..2usize {
            let feld: Vec<usize> = elf_um(res, s as u8, ab as f32).into_iter().flatten().collect();
            if feld.is_empty() { continue; }
            for _ in 0..self.rng.poisson(YELLOW_PER_TEAM * rest * l.karten[s]) { let p = feld[self.rng.int(0, feld.len() as i32 - 1) as usize]; let min = self.rng.int(ab as i32 + 1, 90) as u8; if elf_um(res, s as u8, min as f32).contains(&Some(p)) { res.events.push(MatchEvent { min, side: s as u8, kind: 2, pid: p, pid2: None }); } }
            if self.rng.chance(RED_PER_TEAM * rest * l.karten[s]) { let p = feld[self.rng.int(0, feld.len() as i32 - 1) as usize]; let min = self.rng.int(ab as i32 + 1, 90) as u8; if elf_um(res, s as u8, min as f32).contains(&Some(p)) && !res.events.iter().any(|e| e.min > min && e.pid == p && e.kind != 4) { res.events.push(MatchEvent { min, side: s as u8, kind: 3, pid: p, pid2: None }); } }
        }
        res.events.sort_by_key(|e| e.min);
        // the goals still to come, with the same weight of level results the match was drawn with
        let remis = self.remis_gewicht(res.h);
        let stand = |res: &MatchResult, s: u8| res.events.iter().filter(|e| e.side == s && e.kind <= 1).count();
        let (h0, a0) = (stand(res, 0), stand(res, 1));
        let z = Self::pmf(l.rate[0] * rest, l.rate[1] * rest);
        let w: Vec<f32> = z.iter().map(|x| if h0 + x.0 > crate::world::MAX_GOALS.max(h0) || a0 + x.1 > crate::world::MAX_GOALS.max(a0) { 0.0 } else if h0 + x.0 == a0 + x.1 { x.2 * remis } else { x.2 }).collect();
        let (hn, an, _) = z[self.rng.weighted(&w)];
        for (s, n) in [(0u8, hn), (1u8, an)] {
            let club = if s == 0 { res.h } else { res.a };
            let team_tore = self.clubs[club].squad.iter().map(|&q| self.players[q].goals as f32).sum::<f32>().max(8.0);
            for _ in 0..n {
                let min = self.rng.int(ab as i32 + 1, 90) as u8;
                let elf: Vec<usize> = elf_um(res, s, min as f32).into_iter().flatten().collect();
                let opp: Vec<usize> = elf_um(res, 1 - s, min as f32).into_iter().flatten().collect();
                if self.rng.chance(OWN_GOAL) && !opp.is_empty() { let i = self.rng.int(0, opp.len() as i32 - 1) as usize; res.events.push(MatchEvent { min, side: s, kind: 1, pid: opp[i], pid2: None }); continue; }
                if elf.is_empty() { continue; }
                let w: Vec<f32> = elf.iter().map(|&p| { let pl = &self.players[p]; let q = pl.goals as f32 / team_tore; crate::world::scorer_weight(&pl.pos) * (pl.ovr / 75.0).powi(3) * if q > 0.35 { (0.35 / q).powi(4) } else { 1.0 } }).collect();
                let sc = elf[self.rng.weighted(&w)];
                let vor = (self.rng.chance(0.7) && elf.len() > 1).then(|| {
                    let w: Vec<f32> = elf.iter().map(|&p| if p == sc { 0.0 } else { match self.players[p].pos.as_str() { "AMF" | "LWF" | "RWF" => 3.0, "CMF" | "LMF" | "RMF" | "SS" => 2.2, "CF" => 1.6, "LB" | "RB" => 1.2, "GK" => 0.05, _ => 0.6 } }).collect(); // roh
                    elf[self.rng.weighted(&w)]
                });
                res.events.push(MatchEvent { min, side: s, kind: 0, pid: sc, pid2: vor });
            }
        }
        res.events.sort_by_key(|e| e.min);
        self.rest_abschliessen(res, ab, &crate::statistik::Ablauf { ab, rate: l.rate, misch: l.misch.clone() });
    }
}

impl Career {
    /// Kick-off of the open match: what is in the match's rates already.
    pub fn offen_start(&self, res: &MatchResult) -> Offen {
        let geg = if res.h == self.own { res.a } else { res.h };
        let g = self.gegner_taktik(geg).map(|x| x.0).unwrap_or_else(|| Taktik9::aus_idee(self.trainer_stil(geg)));
        let (fe, fg, saetze) = self.taktik_wirkung(geg);
        Offen { bis: 0, start: self.plan_jetzt(), taktik_start: self.tactic.clone(), gegner_start: g.clone(), gegner: g, tw0: (fe, fg), saetze, halbzeit: 0.0, zuruf: None, geaendert: None, plan_b: false, gegner_ment: 0, gruende: vec![], meldungen: vec![] }
    }
    /// Our plan as it stands (from the game's switches when the CalcioM tactic was never used).
    pub fn plan_jetzt(&self) -> Taktik9 { if self.t9.aktiv { self.t9.clone() } else { Taktik9::aus_tactic(&self.tactic) } }
    /// After the final whistle: the plan from before the match is back.
    pub fn offen_ende(&mut self, o: &Offen, res: &mut MatchResult) {
        if o.geaendert.is_some() { self.t9 = o.start.clone(); self.tactic = o.taktik_start.clone(); }
        if !o.saetze.is_empty() { res.reason = format!("{} {}", res.reason, o.saetze.join(" ")); }
    }
    /// The state of play at minute `m`, with what works at the moment for the panel.
    pub fn offen_lage(&self, res: &MatchResult, m: f32, o: &mut Offen, ment: i8) -> Lage {
        let s = if res.h == self.own { 0usize } else { 1 };
        let geg = if s == 0 { res.a } else { res.h };
        let (k, g) = (self.plan_jetzt(), o.gegner.clone());
        o.gruende.clear();
        let (mut fe, mut fg) = (1.0f32, 1.0f32);
        // the men: strength of both elevens now against kick-off (tired legs, substitutes, red cards)
        let vb = |x: usize| verbrauch(if x == s { &k } else { &g });
        let d = |x: usize| self.world.staerke_um(res, x as u8, m, vb(x)) - self.world.staerke_um(res, x as u8, 0.0, 1.0);
        let dd = d(s) - d(1 - s);
        fe *= (0.06 * dd).exp(); fg *= (-0.06 * dd).exp();
        if dd.abs() >= 0.8 { o.gruende.push((crate::tf!(if dd > 0.0 { "ui.offen.beine_gut" } else { "ui.offen.beine_schlecht" }, format!("{:+.0}", ((0.06 * dd).exp() - 1.0) * 100.0)), dd > 0.0)); }
        let mut dazu = |(a, b): (f32, f32), t: String, gut: bool| { fe *= a; fg *= b; o.gruende.push((t, gut)); };
        let t = |k: &str| crate::inhalt::t(k).to_string();
        match ment { 1 => dazu(paar("offensiv"), t("ui.offen.offensiv"), true), -1 => dazu(paar("defensiv"), t("ui.offen.defensiv"), true), _ => {} } // roh
        match o.gegner_ment { 1 => { let (a, b) = paar("offensiv"); dazu((b, a), t("ui.offen.gegner_offensiv"), false) } -1 => { let (a, b) = paar("defensiv"); dazu((b, a), t("ui.offen.gegner_defensiv"), false) } _ => {} } // roh
        let mut fluegel = false;
        if let Some((z, bis)) = o.zuruf { if m < bis { fluegel = z == 3; dazu(paar(ZURUFE[z]), crate::tf!("ui.offen.zuruf", crate::inhalt::t(&format!("ui.live.zuruf.{}", ZURUFE[z])), format!("{bis:.0}")), true); } }
        if o.halbzeit.abs() > 0.005 && m >= 45.0 { dazu((1.0 + o.halbzeit, 1.0 - o.halbzeit / 2.0), t(if o.halbzeit > 0.0 { "ui.offen.ansprache_gut" } else { "ui.offen.ansprache_schlecht" }), o.halbzeit > 0.0); }
        // the tactics: against what they were at kick-off, so the plan one starts with counts once
        let (a, b, _) = self.taktik_wirkung(geg);
        let v = r(crate::id("taktik"));
        let (ta, tb) = ((a / o.tw0.0).powf(v), (b / o.tw0.1).powf(v));
        fe *= ta; fg *= tb;
        if (ta - 1.0).abs() > 0.02 || (tb - 1.0).abs() > 0.02 { o.gruende.push((crate::tf!("ui.offen.taktik", format!("{:+.0}", (ta - 1.0) * 100.0), format!("{:+.0}", (tb - 1.0) * 100.0)), ta >= tb)); }
        let summe = |v: &[(i8, i8, &str)]| v.iter().fold((0i8, 0i8), |x, y| (x.0 + y.0, x.1 + y.1));
        let jetzt = gegenspiel(&k, &g);
        let (j, w) = (summe(&jetzt), summe(&gegenspiel(&o.start, &o.gegner_start)));
        let q = 1.0 + r(crate::id("gegenspiel"));
        fe *= q.powi((j.0 - w.0) as i32); fg *= q.powi((j.1 - w.1) as i32);
        for x in &jetzt { o.gruende.push((t(x.2), x.0 > 0 || x.1 < 0)); }
        let h = r(crate::id("hoechstens"));
        let (fe, fg) = (fe.clamp(1.0 / h, h), fg.clamp(1.0 / h, h));
        let f = if s == 0 { [fe, fg] } else { [fg, fe] };
        let haerte = |t: &Taktik9| 1.0 + r("karten_haerte") * (t.r("haerte") as f32 - 3.0); // roh
        let mut karten = [haerte(&g); 2]; karten[s] = haerte(&k) * if o.zuruf.is_some_and(|z| z.0 == 4 && m < z.1) { 1.2 } else { 1.0 };
        let mut misch = [mischung(&g, &k, false), mischung(&g, &k, false)]; misch[s] = mischung(&k, &g, fluegel);
        Lage { rate: [(res.lh, f[0]), (res.la, f[1])].map(|(l, f)| World::torerwartung(World::torerwartung_roh(l) * f)), karten, misch }
    }
    /// The opponent's bench at minute `m`: behind he opens up, ahead late he closes, and he adapts to a new plan of ours.
    fn offen_gegner(&self, res: &MatchResult, m: f32, o: &mut Offen) {
        let (s, geg) = if res.h == self.own { (0u8, res.a) } else { (1, res.h) };
        let tore = |x: u8| res.events.iter().filter(|e| e.side == x && e.kind <= 1 && e.min as f32 <= m).count() as i32;
        let d = tore(1 - s) - tore(s);
        // when his bench reacts depends on his coach (gegnerplan.rs; 60 and 75 with the feature off)
        let (auf, zu) = if self.feature("gegner_plan_b") { self.gegner_minuten(geg) } else { (60.0, 75.0) }; // roh
        let neu = if d < 0 && m >= auf { 1 } else if d > 0 && m >= zu { -1 } else { 0 };
        if neu != o.gegner_ment {
            o.gegner_ment = neu;
            o.meldungen.push((m as u8, crate::tf!(match neu { 1 => "ui.offen.m_auf", -1 => "ui.offen.m_zu", _ => "ui.offen.m_normal" }, self.world.clubs[geg].name.clone())));
        }
        if o.geaendert.is_some_and(|t| m - t >= r("gegner_reagiert") && m - t < r("gegner_reagiert") + r(crate::id("block"))) {
            if let Some((g, _)) = self.gegner_taktik(geg) { if g.regler != o.gegner.regler { o.gegner = g; o.meldungen.push((m as u8, crate::tf!("ui.offen.m_umgestellt", self.world.clubs[geg].name.clone()))); } }
        }
    }
    /// The clock reached minute `m`: at the start of each block the rest is drawn from the state of play; `sofort`
    /// after an intervention. Plan B looks at the score at its minute.
    pub fn offen_takt(&mut self, res: &mut MatchResult, m: f32, o: &mut Offen, ment: &mut i8, sofort: bool) {
        let m = m.floor().min(90.0);
        let block = r(crate::id("block")).max(1.0) as u8;
        if m as u8 >= 90 || !sofort && (m as u8) < o.bis + block { return; }
        if !sofort { o.bis = m as u8 / block * block; self.offen_gegner(res, m, o); }
        let pb = self.plan_b.clone();
        if pb.an && !o.plan_b && m as u8 >= pb.minute {
            o.plan_b = true;
            let s = if res.h == self.own { 0u8 } else { 1 };
            let tore = |x: u8| res.events.iter().filter(|e| e.side == x && e.kind <= 1 && e.min as f32 <= m).count() as i32;
            let d = tore(s) - tore(1 - s);
            if match pb.wenn { 0 => d < 0, 1 => d <= 0, _ => d > 0 } {
                *ment = pb.mentalitaet;
                o.saetze.push(crate::tf!("ui.planb.bericht", pb.minute, crate::inhalt::t(&format!("ui.live.ment.{}", pb.mentalitaet + 1))));
            }
        }
        let l = self.offen_lage(res, m, o, *ment);
        self.world.rest_offen(res, m as u8, &l);
    }
    /// Play the rest without the pictures ("to the final whistle"): block by block, the bench of the opponent included.
    pub fn offen_zu_ende(&mut self, res: &mut MatchResult, ab: f32, o: &mut Offen, ment: &mut i8) {
        let mut m = ab.floor();
        while m < 90.0 { self.offen_takt(res, m, o, ment, false); m += 1.0; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") } // roh
    /// n open matches, `tu` intervenes at its minute: own goals, theirs, wins and draws per match, chances, shots.
    fn spielen(n: usize, minute: f32, tu: &dyn Fn(&mut Career, &mut MatchResult, &mut Offen, &mut i8)) -> [f32; 6] {
        let mut c = karriere();
        c.aus.push("gegnertaktik".into()); // roh
        let mut z = [0.0f32; 6];
        for i in 0..n {
            let k = 1 + i % 17;
            let heim = i % 2 == 0;
            let (t9, t) = (c.t9.clone(), c.tactic.clone());
            let own = Some((c.own, c.formation, c.xi.clone(), c.tactic.style()));
            let mut res = if heim { c.world.play(0, k, 0, own, None) } else { c.world.play(k, 0, 0, own, None) };
            let mut o = c.offen_start(&res);
            let mut ment = 0;
            let mut m = 0.0;
            while m < 90.0 { if m == minute { tu(&mut c, &mut res, &mut o, &mut ment); c.offen_takt(&mut res, m, &mut o, &mut ment, true); } c.offen_takt(&mut res, m, &mut o, &mut ment, false); m += 1.0; }
            c.t9 = t9; c.tactic = t;
            let (e, g) = if heim { (res.hg, res.ag) } else { (res.ag, res.hg) };
            for (j, x) in [e as f32, g as f32, (e > g) as u8 as f32, (e == g) as u8 as f32, res.events.iter().filter(|e| e.kind == 6).count() as f32, (res.shots.0 + res.shots.1) as f32].into_iter().enumerate() { z[j] += x / n as f32; }
            assert_eq!(res.hg as usize, res.events.iter().filter(|e| e.side == 0 && e.kind <= 1).count());
            for e in res.events.iter().filter(|e| e.kind == 0) { assert!(elf_um(&res, e.side, e.min as f32).contains(&Some(e.pid)) || res.events.iter().any(|x| x.min == e.min && x.pid == e.pid && matches!(x.kind, 3 | 5))); }
        }
        z
    }
    /// Run by hand with the numbers: cargo test offen_messen -- --ignored --nocapture
    #[test]
    #[ignore]
    fn offen_messen() {
        let n = std::env::var("CALCIOM_N").ok().and_then(|x| x.parse().ok()).unwrap_or(3000);
        let mut c = karriere();
        c.aus.push("gegnertaktik".into()); // roh
        let mut z = [0.0f32; 6];
        for i in 0..n {
            let k = 1 + i % 17;
            let own = Some((c.own, c.formation, c.xi.clone(), c.tactic.style()));
            let r = if i % 2 == 0 { c.world.play(0, k, 0, own, None) } else { c.world.play(k, 0, 0, own, None) };
            let (e, g) = if i % 2 == 0 { (r.hg, r.ag) } else { (r.ag, r.hg) };
            for (j, x) in [e as f32, g as f32, (e > g) as u8 as f32, (e == g) as u8 as f32, r.events.iter().filter(|e| e.kind == 6).count() as f32, (r.shots.0 + r.shots.1) as f32].into_iter().enumerate() { z[j] += x / n as f32; }
        }
        eprintln!("wie bisher, sofort         {z:.2?}"); // roh
        let zeige = |n: &str, z: [f32; 6]| eprintln!("{n:26} {z:.2?}");
        zeige("offen, nichts getan", spielen(n, 99.0, &|_, _, _, _| {})); // roh
        if std::env::var("CALCIOM_KURZ").is_ok() { return; }
        zeige("offensiv ab 45", spielen(n, 45.0, &|_, _, _, m| *m = 1)); // roh
        zeige("defensiv ab 45", spielen(n, 45.0, &|_, _, _, m| *m = -1)); // roh
        for k in 0..6 { zeige(ZURUFE[k], spielen(n, 45.0, &move |_, _, o, _| o.zuruf = Some((k, 60.0)))); }
        zeige("drei frische ab 60", spielen(n, 60.0, &|c, r, _, _| wechseln(c, r))); // roh
        zeige("wir zu zehnt ab 45", spielen(n, 45.0, &|c, r, _, _| { let s = if r.h == c.own { 0 } else { 1 }; let p = elf_um(r, s, 45.0).into_iter().skip(2).flatten().next().unwrap(); r.events.push(MatchEvent { min: 45, side: s, kind: 3, pid: p, pid2: None }); })); // roh
        for i in 0..10 { zeige(crate::taktik9::IDEEN[i], spielen(n, 45.0, &move |c, _, o, _| { c.stil_waehlen(i); o.geaendert = Some(45.0); })); }
    }
    fn wechseln(c: &Career, r: &mut MatchResult) {
        let s = if r.h == c.own { 0 } else { 1 };
        r.events.retain(|e| !(e.side == s && e.kind == 5 && e.min > 60));
        let drin: Vec<usize> = elf_um(r, s, 60.0).into_iter().flatten().collect();
        let mut bank: Vec<usize> = c.squad().into_iter().filter(|p| !drin.contains(p) && !r.events.iter().any(|e| e.pid == *p || e.pid2 == Some(*p))).collect();
        for p in drin.into_iter().skip(1) { if r.events.iter().filter(|e| e.side == s && e.kind == 5).count() >= 5 { break; } let pos = c.world.players[p].pos.clone(); if let Some(i) = bank.iter().position(|&q| c.world.players[q].pos == pos) { let q = bank.remove(i); r.events.push(MatchEvent { min: 60, side: s, kind: 5, pid: p, pid2: Some(q) }); } }
        r.events.sort_by_key(|e| e.min);
    }
    /// Lurchi 23.12.: 7-0, 7-0 and 8-4 within four league matches of a strong club. In top shape against the weakest club
    /// of the league, with everything that lifts the own goals switched on for 90 minutes, a side still scores seven or
    /// more only now and then, and the better side stays the better one.
    #[test]
    fn kantersiege_bleiben_selten() {
        let mut c = karriere();
        c.aus.push("gegnertaktik".into()); // roh
        c.mensch.teamgeist = 95.0;
        c.world.teamgeist_eigen = Some((c.own, 95.0));
        let l = c.league();
        let g = c.world.leagues[l].teams.iter().copied().filter(|&k| k != c.own).min_by(|a, b| c.world.clubs[*a].level.total_cmp(&c.world.clubs[*b].level)).unwrap();
        for p in c.squad() { let pl = &mut c.world.players[p]; pl.ovr += 6.0; pl.form = 5.0; pl.morale = 90.0; pl.fit = 100.0; pl.ps.an = true; pl.ps.sv = 95.0; }
        let n = 1500;
        let mut z = |offensiv: bool| {
            let (mut hoch, mut tore, mut siege) = (0, 0, 0);
            for _ in 0..n {
                let own = Some((c.own, c.formation, c.xi.clone(), c.tactic.style()));
                let mut res = c.world.play(c.own, g, 0, own, None);
                let (mut o, mut ment, mut m) = (c.offen_start(&res), offensiv as i8, 0.0f32);
                while m < 90.0 { if offensiv { o.zuruf = Some((0, 99.0)); } c.offen_takt(&mut res, m, &mut o, &mut ment, false); m += 1.0; }
                hoch += (res.hg >= 7) as usize; tore += res.hg as usize; siege += (res.hg > res.ag) as usize;
            }
            eprintln!("offensive {offensiv}: 7+ goals {:.1} %, goals {:.2}, wins {:.0} %", hoch as f32 * 100.0 / n as f32, tore as f32 / n as f32, siege as f32 * 100.0 / n as f32); // roh
            (hoch as f32 / n as f32, tore as f32 / n as f32, siege as f32 / n as f32)
        };
        let (still, off) = (z(false), z(true));
        // without the brake (torerwartung) 71 % and 87 % of these matches, with it 6 % and 7 %
        assert!(off.0 < 0.10 && still.0 < 0.10, "seven or more: {still:?} {off:?}");
        assert!(still.1 > 2.4 && off.1 > still.1 && still.2 > 0.7, "the strong side still wins, attacking still brings goals: {still:?} {off:?}");
        for x in [0.3f32, 1.9, 2.0, 2.4, 3.5, 5.0] { let y = World::torerwartung(x); assert!(y <= x && y < 3.5 && (World::torerwartung_roh(y) - x).abs() < 0.01 && World::torerwartung(x + 0.1) > y, "{x} {y}"); }
    }
    #[test]
    fn eingriffe_haben_folgen() {
        let n = 500;
        let nichts = spielen(n, 99.0, &|_, _, _, _| {});
        let off = spielen(n, 30.0, &|_, _, _, m| *m = 1);
        let def = spielen(n, 30.0, &|_, _, _, m| *m = -1);
        // the first outfield player still on: slot 2 may be empty after an early red card
        let zehn = spielen(n, 30.0, &|c, r, _, _| { let s = if r.h == c.own { 0 } else { 1 }; let p = elf_um(r, s, 30.0).into_iter().skip(2).flatten().next().unwrap(); r.events.push(MatchEvent { min: 30, side: s, kind: 3, pid: p, pid2: None }); });
        assert!(off[0] > def[0] && off[1] > def[1], "{off:?} {def:?}");
        assert!(zehn[1] > nichts[1] && zehn[0] < nichts[0], "{zehn:?} {nichts:?}");
    }
    #[test]
    fn taktik_und_zuruf_wirken_und_enden() {
        let mut c = karriere();
        let res = c.world.play(0, 1, 0, None, None);
        let mut o = c.offen_start(&res);
        let basis = c.offen_lage(&res, 0.0, &mut o, 0);
        assert!((basis.rate[0] - res.lh).abs() < 0.02 && (basis.rate[1] - res.la).abs() < 0.02, "nothing done: the match's own rates");
        o.zuruf = Some((0, 15.0));
        assert!(c.offen_lage(&res, 5.0, &mut o, 0).rate[0] > basis.rate[0] * 1.1);
        let spaet = c.offen_lage(&res, 20.0, &mut o, 0).rate[0];
        o.zuruf = None;
        assert!((spaet - c.offen_lage(&res, 20.0, &mut o, 0).rate[0]).abs() < 1e-6, "a shout ends"); // roh
        // wing play brings more crosses, and the plan from before comes back after the match
        let vorher = c.t9.clone();
        c.stil_waehlen(4); o.geaendert = Some(20.0);
        let l = c.offen_lage(&res, 20.0, &mut o, 0);
        assert!(l.misch[0][2] > basis.misch[0][2] * 1.3, "{:?}", l.misch);
        let mut r2 = res.clone();
        c.offen_ende(&o, &mut r2);
        assert_eq!(c.t9.regler, if vorher.aktiv { vorher.regler } else { o.start.regler });
        // pressing costs legs
        let mut k = Taktik9::aus_idee(0); k.regler[5] = 5;
        assert!(verbrauch(&k) > 1.1);
    }
}
