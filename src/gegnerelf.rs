//! The opponent's own men shape his plan (Fabian 29.12.: "it must depend on the team, its players, their roles, abilities and
//! the tactics"). His coach's football gives the direction, the gap in strength moves it smoothly, without a threshold, and
//! his eleven decides what is possible: quick, sound centre-backs and a sweeping keeper carry a high line, running and ball
//! winning up front carry the press, quick forwards make sitting deep a weapon. No values change, only his sliders.
//! Switch "gegner_spieler" (on top of gegner_mutig; off: gegnerplan.rs works as before). Numbers in gegner.toml [elf].
use crate::game::Career;

fn g(k: &str) -> f32 { crate::regeln::f("gegner", &format!("elf.{k}")) }

/// What an eleven is made for, in spreads from what a team of its strength usually has (0: ordinary).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Elfbild { pub iv_tempo: f32, pub iv_abwehr: f32, pub spitzen_tempo: f32, pub ausdauer: f32, pub tempo: f32, pub ball: f32,
    /// A sweeping keeper 1, a classic one −1.
    pub torwart: f32,
    /// What the roles of his men add: line, pressing, compactness, passing, counter.
    pub rollen: [f32; 5] }
/// What the gap in strength and his eleven move, in steps of the sliders (`mentalitaet` 1–7), with the reasons for the report.
#[derive(Clone, Debug, Default)]
pub struct Schub { pub linie: f32, pub pressing: f32, pub kompakt: f32, pub tempo: f32, pub passweg: f32, pub mentalitaet: f32, pub gruende: Vec<(f32, &'static str)> }

const ROLLEN: [&str; 5] = ["linie", "pressing", "kompakt", "passweg", "konter"]; // roh
/// 0 to 1, slow at both ends: no single point of strength turns his plan over.
fn weich(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }

/// `d`: our squad strength minus his. `ueberzeugt`: a coach of the press or the ball. `trainer`: how much he adapts (1 as asked).
pub fn schub(b: &Elfbild, d: f32, daheim: bool, ueberzeugt: bool, trainer: f32) -> Schub {
    let d = d - if daheim { g(crate::id("heim")) } else { 0.0 };
    let unter = weich((d - g(crate::id("ab"))) / (g(crate::id("spanne")) * if ueberzeugt { g(crate::id("ueberzeugt")) } else { 1.0 }));
    let ueber = weich((-d - g(crate::id("ab"))) / g("spanne_favorit"));
    let t = (0.5 + 0.5 * trainer).clamp(0.5, 1.3); // even a stubborn one sees the gap
    let f = |n: &str| t * (unter * g(&format!("unterlegen.{n}")) + if n == "kompakt" { 0.0 } else { ueber * g(&format!("favorit.{n}")) }); // roh
    let linie = (g("linie_tempo") * b.iv_tempo + g("linie_abwehr") * b.iv_abwehr + g("linie_torwart") * b.torwart + b.rollen[0]).clamp(-g("linie_max"), g("linie_max"));
    let pressing = (g("pressing_ausdauer") * b.ausdauer + g("pressing_tempo") * b.tempo + g("pressing_ball") * b.ball + b.rollen[1]).clamp(-g("pressing_max"), g("pressing_max"));
    let konter = (g("konter_tempo") * b.spitzen_tempo + b.rollen[4]).clamp(0.0, g("konter_max"));
    let mut s = Schub { linie: f("linie") + linie - unter * konter * g("konter_tief"), pressing: f("pressing") + pressing, kompakt: f("kompakt") + b.rollen[2], // roh
        tempo: 0.5 * konter, passweg: 0.3 * konter + b.rollen[3], mentalitaet: f("mentalitaet"), gruende: vec![] }; // roh
    let ab = g("grund_ab");
    for (w, plus, minus) in [(linie, "linie_hoch", "linie_tief"), (pressing, "pressing_hoch", "pressing_tief"), (konter * (0.5 + unter), "konter", ""), (b.rollen[3], "zielspieler", "")] { // roh
        let k = if w > 0.0 { plus } else { minus };
        if w.abs() >= ab && !k.is_empty() { s.gruende.push((1.0 + w.abs(), k)); }
    }
    s
}

impl Career {
    /// The switch: it works on top of the ways of playing.
    pub fn gegner_nach_elf(&self) -> bool { self.feature("gegner_spieler") && self.feature("gegner_mutig") } // roh
    /// The picture of these men on these places; without abilities (the built-in world) an ordinary side.
    pub fn elfbild<'a>(&self, elf: impl Iterator<Item = (&'a str, usize)>) -> Elfbild {
        let elf: Vec<(&str, &crate::world::Player)> = elf.map(|(s, p)| (s, &self.world.players[p])).filter(|(_, p)| p.attrs.len() == 25).collect();
        let mut b = Elfbild::default();
        if elf.len() < 7 { return b; }
        let ovr = elf.iter().map(|x| x.1.ovr).sum::<f32>() / elf.len() as f32;
        let teil = |s: &str| match s { "GK" => 0, "CB" => 1, "LB" | "RB" => 2, "DMF" | "CMF" => 3, "AMF" | "LMF" | "RMF" => 4, _ => 5 }; // roh
        let mass = |wer: &[u8], werte: &[usize], k: &str| {
            let v: Vec<f32> = elf.iter().filter(|x| wer.contains(&teil(x.0))).map(|x| werte.iter().map(|&i| x.1.attrs[i]).sum::<f32>() / werte.len() as f32).collect();
            let m = crate::regeln::wert("gegner", &format!("elf.mass.{k}"));
            let z = |i: usize| m[i].as_f64().unwrap_or(1.0) as f32;
            if v.is_empty() { 0.0 } else { ((v.iter().sum::<f32>() / v.len() as f32 - z(0) - z(1) * ovr) / z(2)).clamp(-2.5, 2.5) }
        };
        // pace 10, acceleration 11, stamina 16, defensive awareness 17, ball winning 18, aggression 19
        b.iv_tempo = mass(&[1], &[10, 11], crate::id("iv_tempo"));
        b.iv_abwehr = mass(&[1], &[17, 18], crate::id("iv_abwehr"));
        b.spitzen_tempo = mass(&[5], &[10, 11], crate::id("spitzen_tempo"));
        b.ausdauer = mass(&[3, 4, 5], &[16], crate::id("ausdauer"));
        b.tempo = mass(&[3, 4, 5], &[10, 11], crate::id("tempo"));
        b.ball = mass(&[3, 4, 5], &[18, 19], crate::id("ball"));
        for (slot, p) in &elf {
            // what he does best, not what the coach gives him: that follows from this very plan
            let Some(t) = crate::wertung::typen_passung(p, slot).first().map(|x| &crate::wertung::typen_liste()[x.0 as usize].id) else { continue };
            match t.as_str() { "sweeper_keeper" => b.torwart = 1.0, "classic_goalkeeper" => b.torwart = -1.0, _ => {} } // roh
            if let Some(m) = crate::regeln::wert_oder("gegner", &format!("elf.rolle.{t}")).and_then(|v| v.as_object()) {
                for (n, v) in m { if let Some(i) = ROLLEN.iter().position(|x| x == n) { b.rollen[i] += v.as_f64().unwrap_or(0.0) as f32; } }
            }
        }
        b
    }
    /// His plan as FL27's switches and sliders. A middling press still goes for the ball in front, only without the harsh
    /// tackles: FL27's "wait deep" leaves out the front line's pressing altogether.
    pub fn gegner_fl27(&self, k: &crate::taktik9::Taktik9) -> crate::game::Tactic {
        let mut t = crate::game::Tactic::default();
        crate::taktik9::uebersetzen(k, &mut t, false);
        if self.gegner_nach_elf() && k.r("pressing") == 3 && !k.ordnen { t.abwehr = 0; } // roh
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); while c.today_match().is_none() { c.end_day().unwrap(); } c } // roh
    #[test]
    fn staerke_verschiebt_gleitend() {
        let b = Elfbild::default();
        let mut alt = schub(&b, -40.0, false, false, 1.0);
        for i in -399..=400 {
            let s = schub(&b, i as f32 / 10.0, false, false, 1.0);
            assert!(s.linie <= alt.linie && s.pressing <= alt.pressing && s.kompakt >= alt.kompakt, "{i}");
            assert!(alt.linie - s.linie < 0.03 && alt.pressing - s.pressing < 0.03, "a tenth of a point must not turn the plan over: {i}");
            alt = s;
        }
        assert!(schub(&b, 15.0, true, false, 1.0).linie > schub(&b, 15.0, false, false, 1.0).linie, "bolder at home");
        assert!(schub(&b, 15.0, false, true, 1.0).linie > schub(&b, 15.0, false, false, 1.0).linie, "a coach of the ball gives his football up later");
    }
    #[test]
    fn elf_entscheidet() {
        let o = Elfbild::default();
        let s = |b: Elfbild, d: f32| schub(&b, d, false, false, 1.0);
        assert!(s(Elfbild { iv_tempo: 1.5, torwart: 1.0, ..o }, 8.0).linie > s(o, 8.0).linie + 0.8);
        assert!(s(Elfbild { iv_tempo: -1.5, torwart: -1.0, ..o }, 8.0).linie < s(o, 8.0).linie - 0.8);
        assert!(s(Elfbild { ausdauer: 1.5, ball: 1.0, ..o }, 8.0).pressing > s(o, 8.0).pressing + 0.6);
        let schnell = Elfbild { spitzen_tempo: 2.0, ..o };
        assert!(s(schnell, 15.0).linie < s(o, 15.0).linie && s(schnell, 15.0).tempo > 0.5, "the underdog with quick forwards waits and breaks");
        assert_eq!(s(schnell, 0.0).linie, s(o, 0.0).linie, "between equals quick forwards do not move the line");
        let max = s(Elfbild { iv_tempo: 9.0, iv_abwehr: 9.0, ausdauer: 9.0, ball: 9.0, ..o }, 0.0);
        assert!(max.linie <= g("linie_max") + 0.01 && max.pressing <= g("pressing_max") + 0.01);
        assert!(s(schnell, 15.0).gruende.iter().any(|x| x.1 == "konter")); // roh
    }
    #[test]
    fn schalter_und_mittleres_pressing() {
        let mut c = karriere();
        let mut k = crate::taktik9::Taktik9::aus_idee(6);
        k.regler[5] = 3; k.schalter[0] = false; k.ordnen = false;
        assert_eq!(c.gegner_fl27(&k).abwehr, 0);
        c.set_feature("gegner_spieler", false); // roh
        assert_eq!(c.gegner_fl27(&k).abwehr, 1, "switched off: as before");
        assert_eq!(crate::taktik9::REGLER[5], "pressing"); // roh
    }
    /// His own men move his plan, and only his: the same club once with quick centre-backs, once with slow ones.
    #[test]
    fn schnelle_innenverteidiger_stehen_hoeher() {
        let mut c = karriere();
        let mut besser = 0;
        for k in (0..c.world.clubs.len()).filter(|&k| k != c.own && c.world.clubs[k].squad.len() > 13).take(20).collect::<Vec<_>>() {
            let kader = c.world.clubs[k].squad.clone();
            let mit = |c: &mut Career, v: f32| {
                for &p in &kader { let pl = &mut c.world.players[p]; let o = pl.ovr; pl.attrs = vec![o; 25]; for i in [10, 11] { pl.attrs[i] = if pl.pos == "CB" { v } else { o }; } } // roh
                c.gegner_plan(k).unwrap().k.r("linie") // roh
            };
            let (hoch, tief) = (mit(&mut c, 95.0), mit(&mut c, 45.0));
            assert!(hoch >= tief, "{hoch} {tief}");
            besser += (hoch > tief) as usize;
        }
        assert!(besser >= 15, "{besser}");
    }
    /// CALCIOM_SPIELSTAND=<save> CALCIOM_VEREINE="FC Schalke 04,…": old and new plan side by side, away at our club.
    #[test]
    #[ignore]
    fn vergleich() {
        let mut c = crate::game::load(std::path::Path::new(&std::env::var("CALCIOM_SPIELSTAND").unwrap())).unwrap();
        println!("own club: {}", c.club().name);
        for n in std::env::var("CALCIOM_VEREINE").unwrap().split(',') {
            let Some(k) = c.world.clubs.iter().position(|x| x.name == n) else { println!("{n}: ?"); continue };
            let d = crate::mensch::kaderstaerke(&c.world, c.own) - crate::mensch::kaderstaerke(&c.world, k);
            println!("{n} | gap {d:+.1} | coach {} ({})", crate::taktik9::IDEEN[c.trainer_stil(k)], crate::ki::TYPEN[c.ki_typ(k)]);
            for neu in [false, true] {
                c.set_feature("gegner_spieler", neu); // roh
                let p = c.gegner_plan(k).unwrap();
                println!("  {} | {:?} | line {} compact {} pressing {} tempo {} passing {} mentality {} | FL27 line {} compact {} front {} hard {} | {}", if neu { "new" } else { "old" }, p.stil, p.k.r("linie"), p.k.r("kompakt"), p.k.r("pressing"), p.k.r("tempo"), p.k.r("passweg"), p.k.mentalitaet, p.t.linie, p.t.kompakt, p.t.abwehr == 0, p.t.pressing == 0, p.gruende.join("; ")); // roh
            }
            println!("  {:.1?}", c.elfbild(c.gegner_elf_heute(k).iter().map(|x| (x.0.as_str(), x.1))));
        }
        let mut z = [[0usize; 6]; 4];
        for k in (0..c.world.clubs.len()).filter(|&k| k != c.own && c.world.clubs[k].squad.len() > 13).take(600).collect::<Vec<_>>() {
            for neu in [0, 1] { c.set_feature("gegner_spieler", neu == 1); let p = c.gegner_plan(k).unwrap().k; z[2 * neu][p.r("linie") as usize] += 1; z[2 * neu + 1][p.r("pressing") as usize] += 1; } // roh
        }
        println!("600 clubs, old line/pressing, new line/pressing by step 0..5: {z:?}");
    }
}
