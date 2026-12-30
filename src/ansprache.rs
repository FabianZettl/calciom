//! The half-time talk in the running FL27 match (Fabian 29.12.): what a talk does to each player by his character, for both
//! teams by the same formula, as a small factor on his values in the second half. It can help and it can harm. CalcioM
//! only writes the numbers into a small file; the FL27 module CalcioM_HalfTimeTalk.lua puts them on, lets them fade until
//! minute 70 and takes them away. Without the module, with the switch off or without a talk nothing is written.
//! Morale and form in the career stay with `halbzeit_antwort` (rest3.rs); a match running in FL27 does not see those, so
//! nothing counts twice. Switch "ansprache_fl27"; numbers in kabine.toml [fl27].
use crate::game::Career;
use std::path::Path;

const DATEI: &str = "CalcioM_HalfTime.txt"; // roh
const MODUL: &str = "CalcioM_HalfTimeTalk.lua"; // roh

fn k(x: &str) -> f32 { crate::regeln::f("kabine", x) }
/// Mood points of the talk → per cent on his values.
fn prozent(x: f32) -> f32 { if x.abs() < k("fl27.ab") { 0.0 } else { (x * k("fl27.je_punkt")).clamp(-k("fl27.hoechstens"), k("fl27.hoechstens")) } }

impl Career {
    /// What the tone does to player `p` at this score. `koennen`: 1.0 = an average speaker.
    fn ansprache_wirkung(&self, p: usize, ton: &str, stand: &str, vertrauen: f32, koennen: f32) -> f32 {
        // what counts is how he takes it compared with an average man, and whether the tone fits the score: no tone lifts everybody
        let ch = crate::mensch::wesen(&self.world.players[p], k("fl27.spanne"), self.mensch.charakter_modell == 1);
        let wie = |ch: &[f32], v: f32| crate::mensch::ton_aenderung(ton, ch, 50.0, v);
        let passt = crate::regeln::f_oder("kabine", &format!("halbzeit_passung.{stand}.{ton}"), 0.0);
        prozent(wie(&ch, vertrauen) * koennen - wie(&[50.0; 10], 50.0) + passt)
    }
    /// The tone the opponent's coach takes: a good one the best for his players, a weak one often a wrong one.
    fn gegner_ton(&self, club: usize, elf: &[usize], stand: &str, vertrauen: f32) -> String {
        let mut v: Vec<(String, f32)> = Career::halbzeit_optionen().into_iter().map(|(t, _)| { let s = elf.iter().map(|&p| self.ansprache_wirkung(p, &t, stand, vertrauen, 1.0)).sum(); (t, s) }).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        let i = ((1.0 - self.lese_koennen(club)) * v.len() as f32) as usize;
        v.swap_remove(i.min(v.len() - 1)).0
    }
    /// Per cent for everyone on the pitch after our talk: ours, then theirs.
    pub fn ansprache_fl27(&self, ton: &str, tore: (u8, u8), gegner: usize, wir: &[usize], sie: &[usize]) -> [Vec<(usize, f32)>; 2] {
        let vertrauen = crate::regeln::f("gespraeche", "motor.vertrauen_start");
        let (stand, seiner) = (Career::halbzeit_stand(tore.0, tore.1), Career::halbzeit_stand(tore.1, tore.0));
        let (sein, kann) = (self.gegner_ton(gegner, sie, seiner, vertrauen), 0.9 + 0.2 * self.lese_koennen(gegner));
        [wir.iter().map(|&p| (p, self.ansprache_wirkung(p, ton, stand, self.vertrauen(p), self.mgr_faktor(0)))).collect(),
         sie.iter().map(|&p| (p, self.ansprache_wirkung(p, &sein, seiner, vertrauen, kann))).collect()]
    }
    /// Hands the talk to the module when it is there; the sentence for the person says what it does.
    pub fn ansprache_schreiben(&self, sider: &Path, zeit: u64, w: &[Vec<(usize, f32)>; 2]) -> Result<Option<String>, String> {
        let o = sider.join("modules"); // roh
        if !self.feature("ansprache_fl27") || !o.join(MODUL).is_file() { return Ok(None); } // roh
        let mut z = format!("# CalcioM: half-time talk, player id and factor\ntime {zeit}\n"); // roh
        for (p, x) in w.iter().flatten().filter(|x| x.1 != 0.0) { z += &format!("{} {:.4}\n", self.world.players[*p].id, 1.0 + x / 100.0); } // roh
        crate::fl27::atomic_write(&o.join(DATEI), (z + "end\n").as_bytes())?; // roh
        let n = |s: usize, plus: bool| w[s].iter().filter(|x| if plus { x.1 > 0.0 } else { x.1 < 0.0 }).count();
        Ok(Some(crate::tf!("ui.halbzeit.fl27", n(0, true), n(0, false), n(1, true), n(1, false))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> (Career, usize) { let mut c = Career::new(crate::world::testwelt(7), 3, "Test"); c.auto_lineup(); let g = (0..c.world.clubs.len()).find(|&g| g != c.own).unwrap(); (c, g) } // roh
    fn elf(c: &Career, k: usize) -> Vec<usize> { if k == c.own { c.current_xi() } else { c.gegner_elf(k) }.into_iter().map(|x| x.1).collect() }
    #[test]
    fn klein_nach_charakter_und_fuer_beide_gleich() {
        let (mut c, g) = karriere();
        let (wir, sie) = (elf(&c, c.own), elf(&c, g));
        let (mut alle, mut plus, mut minus, mut gross) = (0, 0, 0, 0);
        for tore in [(0, 1), (1, 1), (2, 0)] { for (ton, _) in Career::halbzeit_optionen() {
            for (_, x) in c.ansprache_fl27(&ton, tore, g, &wir, &sie).iter().flatten() {
                assert!(x.abs() <= 3.0, "{x}");
                alle += 1; plus += (*x > 0.0) as i32; minus += (*x < 0.0) as i32; gross += (x.abs() > 2.0) as i32;
            }
        } }
        println!("{alle}: {plus} up, {minus} down, {gross} over 2 per cent");
        assert!(plus * 10 > alle && minus * 20 > alle && gross * 5 < alle, "{alle}: {plus} up, {minus} down, {gross} over 2 per cent");
        // the same man, the same tone, the same score and speaker: the same effect in either team
        let v = crate::regeln::f("gespraeche", "motor.vertrauen_start");
        c.mensch.versprechen.clear();
        assert_eq!(c.ansprache_wirkung(sie[4], "warm", "remis", c.vertrauen(sie[4]), 1.0), c.ansprache_wirkung(sie[4], "warm", "remis", v, 1.0)); // roh
        // a good coach finds a better tone than a weak one
        let summe = |c: &Career| { let t = c.gegner_ton(g, &sie, "rueckstand", v); sie.iter().map(|&p| c.ansprache_wirkung(p, &t, "rueckstand", v, 1.0)).sum::<f32>() }; // roh
        let mut mit = |f| { c.world.clubs[g].trainer.get_or_insert_with(Default::default).fame = f; summe(&c) };
        assert!(mit(5) > mit(1));
    }
    #[test]
    fn datei_nur_mit_modul_und_schalter() {
        let (mut c, g) = karriere();
        let d = std::env::temp_dir().join(format!("calciom_ansprache_{}", std::process::id())); // roh
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("modules")).unwrap(); // roh
        let w = c.ansprache_fl27("warm", (0, 1), g, &elf(&c, c.own), &elf(&c, g)); // roh
        assert_eq!(c.ansprache_schreiben(&d, 5, &w), Ok(None));
        assert!(!d.join("modules").join(DATEI).exists());
        std::fs::write(d.join("modules").join(MODUL), "").unwrap();
        assert!(c.ansprache_schreiben(&d, 1767012345, &w).unwrap().is_some());
        let t = std::fs::read_to_string(d.join("modules").join(DATEI)).unwrap();
        // as the module reads it
        assert!(t.contains("\ntime 1767012345\n") && t.ends_with("\nend\n"));
        let z: Vec<(u32, f32)> = t.lines().filter(|l| l.starts_with(|x: char| x.is_ascii_digit())).map(|l| { let (a, b) = l.split_once(' ').unwrap(); assert_eq!(b.len(), 6); (a.parse().unwrap(), b.parse().unwrap()) }).collect();
        assert!(!z.is_empty() && z.len() <= 22 && z.iter().all(|x| (0.97..=1.03).contains(&x.1)));
        c.set_feature("ansprache_fl27", false); // roh
        assert_eq!(c.ansprache_schreiben(&d, 6, &w), Ok(None));
        let _ = std::fs::remove_dir_all(&d);
    }
}
