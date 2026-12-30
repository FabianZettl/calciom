//! CalcioM steers the match in FL27 while it runs: what the opponent's bench would change now (the same coach types and
//! plans as in gegnerplan.rs), worked out from the live view, and our own Plan B as we set it. With the feature gegner_fl27
//! (on by default) off, or where CalcioM may not write (`bereit`), fl27-taktik.log only says "would now …". Else the
//! opponent's sliders, switches, instructions, formation and subs go into the match while the ball rolls (fl27taktik.rs,
//! checked and read back). The attack level is only logged: FL27's own coach changes it too. A formation is written once and
//! never again: FL27 fills the tactic with the old one, though its menu shows the new one (docs/LIVE-WECHSEL.md).
//! One writer only: with the feature on, the half-time plan of the LivePatch stays off (Career::halbzeitplan_an).
//! With the feature gegner_mutig his whole plan goes in once when the ball rolls (FL27 often starts him very deep), and a
//! later change moves the sliders from there by as many steps as his plan moves, so opening up never lowers his line.
//! Formation and instructions stay out of it then: in 19 matches FL27 took neither over (25./26.12.).
//! Numbers in gegner.toml [plan_live], all estimated.
use crate::fl27::{Extra, Mem};
use crate::fl27taktik::{self as ft, Art as F, Feld, Kopie};
use crate::game::Career;
use crate::gegnerplan::{plan_nach, Art};
use crate::taktik9::Taktik9;
use pesm_coaching_zone::live::{EventKind, MatchView};
use std::collections::HashMap;

fn g(k: &str) -> f32 { crate::regeln::f("gegner", &format!("plan_live.{k}")) }

/// Can CalcioM write into FL27 here? Windows: yes, until it refuses at the first write (fl27::schreiben_verweigert). Linux:
/// directly where the system allows it, else through a memory helper that has its right and knows the operation. Asked
/// once per start: FL27 is told at its start who changes the opponent's plan, that must not turn over in a match.
pub fn bereit() -> bool {
    static B: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    cfg!(test) || cfg!(windows) || cfg!(unix) && *B.get_or_init(|| direkt_erlaubt(std::fs::read_to_string("/proc/sys/kernel/yama/ptrace_scope").ok().as_deref()) || helfer_bereit(&crate::fl27::helfer_pfad()))
}
/// Without Yama, or with its scope 0, CalcioM reaches FL27 without the helper (fl27::finder tries that first).
fn direkt_erlaubt(scope: Option<&str>) -> bool { scope.is_none_or(|s| s.trim() == "0") }
/// The helper is started for a moment without a question: its own status tells whether it got the right.
fn helfer_bereit(p: &std::path::Path) -> bool {
    use std::process::{Command, Stdio};
    if !std::fs::read(p).is_ok_and(|b| kennt_taktik(&b)) { return false; }
    let Ok(mut k) = crate::fl27::still(&mut Command::new(p)).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { return false };
    let status = std::fs::read_to_string(format!("/proc/{}/status", k.id())).unwrap_or_default();
    let _ = k.kill();
    let _ = k.wait();
    darf_ptrace(&status)
}
/// An older helper answers every tactic with "unknown": a sentence of fl27taktik.rs tells the new one.
const KENNZEICHEN: &str = "gehört nicht zum Gegner"; // roh
fn kennt_taktik(helfer: &[u8]) -> bool { helfer.windows(KENNZEICHEN.len()).any(|w| w == KENNZEICHEN.as_bytes()) }
/// CAP_SYS_PTRACE (bit 19) among the effective rights of /proc/<pid>/status.
fn darf_ptrace(status: &str) -> bool { status.lines().find_map(|l| l.strip_prefix(crate::id("CapEff:"))).and_then(|x| u64::from_str_radix(x.trim(), 16).ok()).is_some_and(|c| c >> 19 & 1 == 1) }

/// The match as his bench sees it.
#[derive(Clone, Debug)]
pub struct Lage { pub minute: u32,
    /// His goals minus ours, his squad strength minus ours.
    pub diff: i32, pub abstand: f32,
    pub heim: bool, pub pokal: bool,
    /// Red cards: his, ours.
    pub rot: [usize; 2],
    /// Mean stamina of his men on the pitch.
    pub kraft: Option<f32>,
    /// Whose chances they were so far, −1 ours … 1 his (kidenkt.rs).
    pub druck: f32,
    /// Our game as he sees it (lesart.rs).
    pub bild: crate::lesart::Bild,
    /// His men on the pitch now, with their places (empty: not known).
    pub elf: Vec<(&'static str, usize)> }
/// How he plays now; the default is his plan from the kick-off.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Haltung { pub art: Option<Art>,
    /// Behind in the closing minutes: one step more.
    pub schluss: bool, pub muede: bool,
    /// What he found in our game and answers (lesart.rs).
    pub lesart: Option<crate::lesart::Lesart>,
    /// Steps of line and pressing the men now on the pitch allow more or less than his first eleven (gegnerelf.rs).
    pub leute: [i8; 2] }
/// What the bench did so far in this match, so that it does not change its mind every minute.
#[derive(Clone, Debug, Default)]
pub struct Merker { pub haltung: Haltung, pub seit: u32, pub anzahl: u32, pub plan_b: bool,
    /// Minute of the last sub idea, and the player ids of everybody it was to bring on.
    pub wechsel: Option<u32>, pub gewollt: Vec<u32>,
    /// The formation he changed to (world::FORMATIONS; None: his own), and how often he changed.
    pub formation: Option<usize>, pub formation_zahl: u32,
    /// His kick-off plan was sent.
    pub anstoss: bool,
    /// His look at our game.
    pub notiz: crate::lesart::Notiz }
/// One decision: values of the running preset that differ from his kick-off plan (everything else goes back to what the
/// match started with), the attack level in steps from there.
#[derive(Clone, Debug, PartialEq)]
pub struct Entscheid { pub werte: Vec<(F, usize, u32)>, pub stufe: i32, pub text: String,
    /// His kick-off plan's values: the sliders move by the difference to it (feature gegner_mutig; else empty).
    pub plan: Vec<(F, usize, u32)>,
    /// Another formation: one of world::FORMATIONS, or back to his own. None: it stays.
    pub formation: Option<Option<usize>>,
    /// He just answered our game: a hint for the person.
    pub lesart: Option<crate::lesart::Lesart> }

impl Career {
    fn live_haltung(&self, club: usize, l: &Lage, jetzt: Haltung) -> Haltung {
        // a clear favourite and the home side do not wait as long when behind; the first half stays as it is
        let mutig = self.feature("gegner_mutig"); // roh
        let eile = if l.diff < 0 && l.minute > 46 { (if mutig && l.diff < -1 { g("mutig_zwei_frueher") } else { 0.0 }) + (if l.abstand >= g("stark_ab") { g("stark_frueher") } else { 0.0 }) + if l.heim { g("heim_frueher") } else { 0.0 } } else { 0.0 };
        let m = (l.minute as f32 + eile).min(120.0) as u8;
        let unterzahl = l.rot[0] > l.rot[1];
        let fragen = |m: u8| self.gegner_reaktion(club, m, l.diff, unterzahl, l.pokal);
        let pause = (46..=g("pause_bis") as u32).contains(&l.minute);
        // the plan of the break (kidenkt.rs) holds as long as it fits the score; his later reactions go before it
        let halbzeit = self.feature("ki_halbzeit").then(|| jetzt.art.filter(|a| a.pausenplan(l.diff)).or_else(|| if pause { self.gegner_pause(club, &self.pause_lage(club, l.diff, l.druck, Self::muede_fl27(l.kraft))).0 } else { None })).flatten(); // roh
        let mut art = if pause { fragen(46).or_else(|| fragen(m)) } else { fragen(m) };
        if let Some(h) = halbzeit { if matches!((h, art), (_, None) | (Art::Pressen, Some(Art::Aufmachen)) | (Art::Dicht, Some(Art::Verwalten))) { art = Some(h); } }
        // what he began at the break he goes on with while behind; a man more and not ahead: go for it
        if art.is_none() && l.diff < 0 && matches!(jetzt.art, Some(Art::Pause | Art::Aufmachen | Art::Pressen)) { art = jetzt.art; }
        if art == Some(Art::Aufmachen) && jetzt.art == Some(Art::Pause) { art = jetzt.art; }
        if art.is_none() && l.rot[1] > l.rot[0] && l.diff <= 0 && l.minute as f32 >= g("ueberzahl_ab") { art = Some(Art::Aufmachen); }
        // only a narrow lead late in the match is worth sitting on
        if mutig && matches!(art, Some(Art::Verwalten | Art::Dicht)) && !(l.diff == 1 && l.minute as f32 >= g("mutig_halten_ab")) { art = None; }
        let ab = if mutig && l.diff < -1 { g("mutig_schluss_zwei") } else { g("schluss_ab") };
        let schluss = l.diff < 0 && l.minute as f32 >= ab && matches!(art, Some(Art::Aufmachen | Art::Pause | Art::Pressen));
        // tired legs stay tired
        if mutig { return Haltung { art, schluss, muede: l.diff >= 0 && l.minute as f32 >= g("mutig_muede_ab") && (jetzt.muede || l.kraft.is_some_and(|k| k < g("mutig_kraft_unter"))), lesart: jetzt.lesart, leute: jetzt.leute }; }
        Haltung { art, schluss, muede: jetzt.muede || l.kraft.is_some_and(|k| k < g("kraft_unter")), lesart: jetzt.lesart, leute: jetzt.leute }
    }
    /// What the opponent changes now; None: he leaves it. At least `abstand` minutes between two changes (a red card does
    /// not wait), at most `hoechstens` in a match.
    pub fn gegner_live(&self, club: usize, l: &Lage, mk: &mut Merker) -> Option<Entscheid> {
        if !self.feature("gegner_plan_b") { return None; } // roh
        let mut neu = self.live_haltung(club, l, mk.haltung);
        // how we play: only while enough of his changes are left for the score and the closing minutes
        let will = self.liest(club, l.minute, &l.bild, &mut mk.notiz);
        if mk.anzahl as f32 + crate::regeln::f("gegner", "liest.rest") < g(crate::id("hoechstens")) { neu.lesart = will; }
        neu.leute = self.leute_schub(club, l, mk.haltung.leute);
        if neu == mk.haltung { return None; }
        let sofort = neu.art == Some(Art::Rot) && mk.haltung.art != Some(Art::Rot);
        if !sofort && (mk.anzahl >= g(crate::id("hoechstens")) as u32 || mk.anzahl > 0 && l.minute < mk.seit + g(crate::id("abstand")) as u32) { return None; }
        let k = self.gegner_plan(club)?.k;
        let mutig = self.feature("gegner_mutig"); // roh
        let mut n = k.clone();
        let mut anweisung = 0;
        if let Some(a) = neu.art {
            n = plan_nach(&n, a);
            // FL27's defence module already drops a leading side's line: not twice
            if matches!(a, Art::Verwalten | Art::Dicht) && self.gegner_nach_elf() && abwehr_modul_da() { let um = k.r("linie") as i8 - n.r("linie") as i8; crate::gegnerplan::add(&mut n, "linie", um); } // roh
            if neu.schluss { n = plan_nach(&n, a); }
            anweisung = match a { Art::Aufmachen | Art::Pause | Art::Pressen => g("anweisung_aufmachen"), Art::Verwalten | Art::Rot | Art::Dicht => g("anweisung_verwalten"), Art::Umbau => 0.0 } as u32;
        }
        if neu.muede { crate::gegnerplan::add(&mut n, "pressing", crate::regeln::f("gegner", "plan.muede_pressing") as i8); } // roh
        for (x, um) in ["linie", "pressing"].iter().zip(neu.leute) { crate::gegnerplan::add(&mut n, x, um); } // roh
        let bereich = neu.lesart.and_then(|x| x.bereich());
        let kann = self.lese_koennen(club) >= crate::regeln::f("gegner", "liest.schalter_ab");
        if let Some(x) = neu.lesart { n = x.plan(&n); }
        let mut ziel = self.spielwerte(&n);
        // the defensive zone: a good coach sets it, a weaker one only moves the lines
        if let (Some(b), Some(w)) = (bereich, ziel.iter_mut().find(|w| (w.0, w.1) == (F::Schalter, 5))) {
            w.2 = if kann { b } else { self.spielwerte(&k).iter().find(|y| (y.0, y.1) == (F::Schalter, 5)).map_or(w.2, |y| y.2) };
        }
        let mut werte: Vec<(F, usize, u32)> = ziel.into_iter().zip(self.spielwerte(&k)).filter(|(a, b)| a != b).map(|x| x.0).collect();
        if anweisung > 0 && !mutig { werte.push((F::Anweisung, 3, anweisung)); }
        let mk_vorher = mk.haltung;
        *mk = Merker { haltung: neu, seit: l.minute, anzahl: mk.anzahl + 1, ..mk.clone() };
        // a man down the formation stays: its places are eleven
        let ziel = match neu.art { _ if l.rot[0] > 0 || mutig => mk.formation, None => None,
            Some(Art::Aufmachen | Art::Pause) => formation_nr(if neu.schluss { "formation_schluss" } else { "formation_aufmachen" }), // roh
            // pressing higher or closing the shop is no change of shape, a new shape is
            Some(Art::Pressen) if neu.schluss => formation_nr("formation_schluss"), Some(Art::Pressen | Art::Dicht) => None, Some(Art::Umbau) => formation_nr("formation_umbau"), // roh
            Some(Art::Verwalten) => formation_nr("formation_verwalten"), Some(Art::Rot) => mk.formation }; // roh
        let formation = (ziel != mk.formation && mk.formation_zahl < g("formation_hoechstens") as u32).then_some(ziel); // roh
        if formation.is_some() { mk.formation = ziel; mk.formation_zahl += 1; }
        let stufe = match neu.art { None | Some(Art::Umbau) => 0, Some(Art::Aufmachen | Art::Pause | Art::Pressen) => 1 + neu.schluss as i32, Some(Art::Verwalten | Art::Rot | Art::Dicht) => -1 };
        let liest = (neu.lesart != mk_vorher.lesart).then_some(neu.lesart);
        let was = match neu.art { None if neu.lesart.is_some() => "bleibt beim Plan", None if neu.leute != mk_vorher.leute => "stellt sich auf die Leute auf dem Platz ein", None => "zurück zum Plan vom Anstoß", Some(Art::Aufmachen) => "macht auf", Some(Art::Pause) => "macht nach der Pause auf", Some(Art::Verwalten) => "verwaltet die Führung", Some(Art::Rot) => "ordnet sich in Unterzahl", Some(Art::Pressen) => "presst nach der Pause höher", Some(Art::Dicht) => "macht nach der Pause dicht", Some(Art::Umbau) => "baut zur Pause um" }; // roh
        Some(Entscheid { lesart: liest.flatten(), werte, stufe, formation, plan: if mutig { self.spielwerte(&k) } else { vec![] }, text: format!("Gegner {was}{}{}{} (Trainertyp {}, Tore {:+}, Stärke {:+.1})", if neu.schluss { ", Schlussphase" } else { "" }, if neu.muede { ", müde Beine" } else { "" }, match liest { None => String::new(), Some(None) => ", unser Spiel ist wieder gemischt".into(), Some(Some(x)) => format!(", liest unser Spiel: {}", x.key()) }, crate::ki::TYPEN[self.ki_typ(club)], l.diff, l.abstand) }) // roh
    }
    /// After a sub or a red card: what the men now on the pitch allow, against his first eleven; small differences stay as they are.
    fn leute_schub(&self, club: usize, l: &Lage, jetzt: [i8; 2]) -> [i8; 2] {
        if !self.gegner_nach_elf() || l.elf.len() < 7 { return jetzt; }
        let (Some(a), Some(b)) = (self.gegner_plan(club), self.gegner_plan_mit(club, Some(&l.elf))) else { return jetzt };
        let ab = crate::regeln::f("gegner", "elf.wechsel_ab");
        std::array::from_fn(|i| { let u = b.roh[i].clamp(1.0, 5.0) - a.roh[i].clamp(1.0, 5.0); if (u - jetzt[i] as f32).abs() < ab { jetzt[i] } else { u.round().clamp(-1.0, 1.0) as i8 } })
    }
    /// His whole plan for the first minute the live view sees (feature gegner_mutig), with its way of playing for the log.
    pub fn gegner_anstoss(&self, club: usize, l: &Lage) -> Option<Entscheid> {
        if !self.feature("gegner_mutig") { return None; } // roh
        let p = self.gegner_plan(club)?;
        let f = self.world.clubs[club].trainer.as_ref().map(|t| crate::fl27::formation_name(&t.formation)).unwrap_or_default();
        Some(Entscheid { lesart: None, werte: self.spielwerte(&p.k), stufe: 0, formation: None, plan: vec![], text: format!("Spielweise {} (Idee {}, Trainertyp {}, eigene Formation {f}, Stärke {:+.1}, {})", p.stil?, crate::taktik9::IDEEN[(p.k.idee as usize).min(crate::taktik9::FREI)], crate::ki::TYPEN[self.ki_typ(club)], l.abstand, if l.heim { "daheim" } else { "auswärts" }) }) // roh
    }
    /// Our own side: only the Plan B we set ourselves, once, when its minute has come. The steps of the attack level.
    pub fn eigen_live(&self, minute: u32, diff: i32, mk: &mut Merker) -> Option<i32> {
        let pb = &self.plan_b;
        if !pb.an || mk.plan_b || minute < pb.minute as u32 { return None; }
        mk.plan_b = true;
        (match pb.wenn { 0 => diff < 0, 1 => diff <= 0, _ => diff > 0 } && pb.mentalitaet != 0).then_some(pb.mentalitaet as i32)
    }
}
/// Is the FL27 module installed that moves a team's back line by the score?
fn abwehr_modul_da() -> bool {
    static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *T.get_or_init(|| ["CalcioM_FootballAI.lua", "CalcioM_DefensiveAI.lua", "calciom_ki_abwehr.lua"].iter().any(|m| crate::fl27::sider().join("modules").join(m).is_file())) // roh
}
fn formation_nr(k: &str) -> Option<usize> { Some(g(k)).filter(|f| *f >= 0.0).map(|f| f as usize) }
type Platz = (u8, u8, u8);
/// Another formation for his ten men, as FL27's places (position code, depth, width).
#[derive(Clone, Debug)]
pub enum Umbau { Zurueck,
    Neu { name: &'static str, plaetze: [Platz; 10],
        /// Per squad place how good he is on each of these places.
        wert: HashMap<u8, [f32; 10]>, offensiv: bool } }
fn plaetze(f: usize) -> [Platz; 10] {
    let (s, o) = (crate::world::formation_slots(f), crate::world::formation_spots(f));
    std::array::from_fn(|i| crate::fl27::platz_aus_lage(crate::pesdb::pos_index(s[i + 1]), o[i + 1].0, o[i + 1].1))
}
/// Who goes where: `wer` stands on `jetzt`, and changes places as long as that makes the eleven better; a long way costs a little.
fn zuordnen(wer: &[u8], jetzt: &[Platz; 10], ziel: &[Platz; 10], wert: &HashMap<u8, [f32; 10]>) -> [Platz; 10] {
    let gut = |i: usize, j: usize| wert.get(&wer[i]).map_or(0.0, |w| w[j]) - 0.05 * (jetzt[i].1 as f32 - ziel[j].1 as f32).hypot(jetzt[i].2 as f32 - ziel[j].2 as f32);
    let mut nach: [usize; 10] = std::array::from_fn(|i| i);
    // every swap makes the sum bigger, so this ends; the number is only a belt
    for _ in 0..50 {
        let mut besser = false;
        for a in 0..10 { for b in a + 1..10 {
            if gut(a, nach[b]) + gut(b, nach[a]) > gut(a, nach[a]) + gut(b, nach[b]) + 0.001 { nach.swap(a, b); besser = true; }
        } }
        if !besser { break; }
    }
    nach.map(|j| ziel[j])
}
/// A plan as the values of FL27's preset: three sliders and the seven switches (the other two sliders are not understood).
impl Career { fn spielwerte(&self, k: &Taktik9) -> Vec<(F, usize, u32)> {
    let t = self.gegner_fl27(k);
    let mut v = vec![(F::Regler, 0, crate::taktik9::unterstuetzung(k) as u32), (F::Regler, 2, t.linie as u32), (F::Regler, 3, t.kompakt as u32)];
    v.extend([t.angriff, t.aufbau, t.breite, t.stellung, t.abwehr, t.kontrolle, t.pressing].into_iter().enumerate().map(|(i, x)| (F::Schalter, i, x as u32)));
    v
} }

/// The running preset and its three sliders CalcioM writes, for the log.
fn regler_text(k: &Kopie) -> String {
    let felder = ft::felder();
    let p = k.wert(&felder[0]).unwrap_or(9) as usize;
    let w = |i| felder.iter().find(|f| (f.art, f.p, f.i) == (F::Regler, p, i)).and_then(|f| k.wert(f).ok()).map_or("?".into(), |v| v.to_string()); // roh
    format!("Preset {}: Abstand {}, Abwehrlinie {}, Kompaktheit {}", p + 1, w(0), w(2), w(3)) // roh
}

/// For the thread beside the match: the side, the decision, and whether it may write.
#[derive(Clone, Debug, Default)]
pub struct Auftrag { pub kopf: String, pub seite: usize,
    /// The opponent's player ids: a write needs them to know his side.
    pub kader: Vec<u32>,
    /// Sliders, switches and instructions stay out of it: our own side always, a sub alone.
    pub ohne_werte: bool, pub werte: Vec<(F, usize, u32)>,
    /// Sliders relative to this plan (`Entscheid::plan`), and: this is his plan from the kick-off.
    pub plan: Vec<(F, usize, u32)>, pub anstoss: bool,
    /// Attack level in steps from the start of the match; None leaves it.
    pub stufe: Option<i32>, pub formation: Option<Umbau>,
    /// Squad places going off and coming on, and the sentence for the log.
    pub wechsel: Option<(u32, u32, String)>, pub schreiben: bool }

/// Reads the running match for the log, works out what a decision changes there, and writes it when allowed.
#[derive(Default)]
struct Ausfuehrer {
    /// The match object and both sides' tactic as first read: what "back to the kick-off plan" means.
    basis: Option<(u64, [Kopie; 2])>,
    /// Places (side, offset) CalcioM changed (or would have): only these go back, what FL27's own coach changes stays his.
    gesetzt: Vec<(usize, usize)>,
    listen: [String; 2],
    /// The opponent's side and his sliders after our last write: what FL27 changes itself goes into the log.
    gesehen: Option<(usize, String)>,
    /// A write failed: nothing more in this match.
    gestoppt: bool,
    /// The sub entered last, until FL27's own line-up has it: side, going off, coming on, since.
    warte: Option<(usize, u32, u32, std::time::Instant)>,
    /// The players' records at the last look (`rollt`).
    stat: Vec<Vec<u8>> }
impl Ausfuehrer {
    /// The substitution lists, when they changed; takes the kick-off values on the first good reading of a match.
    fn beobachten(&mut self, m: &mut dyn Mem) -> Vec<String> {
        let Ok(sp) = ft::spiel(m) else { return vec![] };
        let (Ok(h), Ok(a)) = (ft::seite(m, sp, 0), ft::seite(m, sp, 1)) else { return vec![] };
        let mut out = vec![];
        for (s, x) in [&h, &a].into_iter().enumerate() {
            let l = x.schreib.wechsel_text();
            if l != self.listen[s] { out.push(format!("Wechsel-Liste {}: {l}", crate::taktiklesen::SEITEN[s])); self.listen[s] = l; } // roh
        }
        if let (true, Some((s, alt))) = (self.basis.as_ref().is_some_and(|b| b.0 == sp), &mut self.gesehen) {
            let neu = regler_text(&[&h, &a][*s].lese);
            if neu != *alt { out.push(format!("  FL27 meldet beim Gegner jetzt {neu} (vorher {alt})")); *alt = neu; } // roh
        }
        if self.basis.as_ref().map(|b| b.0) != Some(sp) { self.basis = Some((sp, [h.lese, a.lese])); self.gesetzt.clear(); self.gestoppt = false; self.warte = None; self.gesehen = None; }
        if let Some((s, raus, rein, seit)) = self.warte {
            let da = crate::fl27::live_elf(m).is_ok_and(|e| e.schlange[s].contains(&(rein, raus, 0x101)) || e.liste[s][..11].contains(&(rein as u8)));
            if da { out.push(format!("  FL27 hat gewechselt: Platz {raus} geht, Platz {rein} kommt")); } // roh
            // no stoppage yet, or FL27 left it: no reason to give up his tactics (that ended 11 of 19 matches)
            let zu_lang = seit.elapsed().as_secs() > 300;
            if !da && zu_lang { out.push("  Wechsel nach 5 Minuten noch nicht in FL27s Aufstellung".into()); } // roh
            if da || zu_lang { self.warte = None; }
        }
        out
    }
    /// Is the ball rolling: did the records of at least three men on the pitch change since the last look?
    fn rollt(&mut self, m: &mut dyn Mem) -> bool {
        let neu = (|| {
            let sp = ft::spiel(m).ok()?;
            let ab = ft::statistik(m, sp).ok()?;
            let e = crate::fl27::live_elf(m).ok()?;
            (0..2).flat_map(|s| e.liste[s][..11].iter().map(move |p| ab + (s * crate::fl27::SEITE + *p as usize * crate::fl27::REC) as u64)).map(|a| m.read(a, crate::fl27::REC)).collect::<Option<Vec<_>>>()
        })().unwrap_or_default();
        let r = neu.len() == self.stat.len() && neu.iter().zip(&self.stat).filter(|(a, b)| a != b).count() >= 3;
        self.stat = neu;
        r
    }
    /// The change of formation as values, with its name; Ok(None): nothing to do.
    fn umbau(&self, m: &mut dyn Mem, a: &Auftrag, u: &Umbau) -> Result<Option<(Vec<(Feld, u32, u32)>, String)>, String> {
        let sp = ft::spiel(m)?;
        let elf = ft::gegner(m, sp, a.seite, &a.kader)?;
        let live = ft::seite(m, sp, a.seite)?.lese;
        let p = live.wert(&ft::felder()[0])? as usize;
        let (ziel, name) = match u {
            Umbau::Zurueck => (ft::formation(&self.basis.as_ref().filter(|b| b.0 == sp).ok_or("kein Ausgangswert")?.1[a.seite], p, &[])?, "zurück zur eigenen".to_string()), // roh
            Umbau::Neu { name, plaetze, wert, offensiv } => {
                let jetzt = ft::formation(&live, p, &[])?[0];
                let tiefe = |x: &[Platz; 10]| x.iter().map(|p| p.1 as i32).sum::<i32>();
                if (tiefe(plaetze) > tiefe(&jetzt)) != *offensiv { return Ok(None); }
                ([zuordnen(&elf.liste[a.seite][1..11], &jetzt, plaetze, wert); 3], name.to_string())
            }
        };
        // back: FL27's tactic holds the old one again anyway, but its own place may not, so all of it is written
        let w = if matches!(u, Umbau::Zurueck) { ft::formation_alle(&live, p, &ziel)? } else { ft::formation_werte(&live, p, &ziel)? };
        Ok((!w.is_empty()).then_some((w, name)))
    }
    /// The result of a write for the log; only one that went wrong halfway or that Windows does not allow ends it for this
    /// match, a refusal by a check does not.
    fn ergebnis(&mut self, r: Result<(), String>, gut: String) -> String {
        match r {
            Ok(()) => format!("  {gut}"),
            Err(e) => { if e.contains(ft::HALB) || crate::fl27::schreiben_verweigert() { self.gestoppt = true; } format!("  NICHT geschrieben: {e}") } // roh
        }
    }
    fn auftrag(&mut self, m: &mut dyn Mem, a: &Auftrag) -> Vec<String> {
        let mut out = vec![a.kopf.clone()];
        out.extend(self.beobachten(m));
        let b = self.befehle(m, a);
        if let Ok((l, s)) = &b { self.gesetzt.extend(l.iter().chain(s).map(|x| (a.seite, x.0.ab))); }
        match b {
            Err(e) => out.push(format!("  nichts möglich: {e}")), // roh
            Ok((liste, stufe)) => {
                let text = |l: &[(Feld, u32, u32)]| l.iter().map(|(f, alt, neu)| format!("{} {} → {}", f.name(), f.text(*alt), f.text(*neu))).collect::<Vec<_>>().join(" · ");
                if let Some(s) = stufe { out.push(format!("  würde jetzt (nur Protokoll): {}", text(&[s]))); } // roh
                if liste.is_empty() { if !a.ohne_werte { out.push("  Regler, Schalter und Anweisungen stehen schon so".into()); } } // roh
                else if !a.schreiben || self.gestoppt { out.push(format!("  würde jetzt: {}", text(&liste))); } // roh
                else {
                    match ft::schreiben(m, a.seite, &a.kader, &liste) {
                        Ok(()) => out.push(format!("  geschrieben und zurückgelesen: {}", text(&liste))), // roh
                        Err(e) => { self.gestoppt = true; out.push(format!("  NICHT geschrieben, für dieses Spiel gestoppt: {e}")); } // roh
                    }
                }
            }
        }
        if !a.ohne_werte && a.schreiben && !self.gestoppt {
            if let Some(x) = ft::spiel(m).ok().and_then(|sp| ft::seite(m, sp, a.seite).ok()) {
                self.gesehen = Some((a.seite, regler_text(&x.lese)));
                // his plan stands: from now on this is what "back to the kick-off plan" means
                if let (true, Some(b)) = (a.anstoss, &mut self.basis) { b.1[a.seite] = x.lese; self.gesetzt.retain(|g| g.0 != a.seite); }
            }
        }
        if let Some(u) = &a.formation {
            match self.umbau(m, a, u) {
                Err(e) => out.push(format!("  Formation nicht möglich: {e}")), // roh
                Ok(None) => out.push("  Formation bleibt: die jetzige geht schon in diese Richtung".into()), // roh
                Ok(Some((_, n))) if !a.schreiben || self.gestoppt => out.push(format!("  würde jetzt: Formation {n}")), // roh
                Ok(Some((w, n))) => { let r = ft::schreiben(m, a.seite, &a.kader, &w); let z = self.ergebnis(r, format!("Formation {n} geschrieben, von FL27 nicht bestätigt")); out.push(z); } // roh
            }
        }
        if let Some((raus, rein, text)) = &a.wechsel {
            if !a.schreiben || self.gestoppt || self.warte.is_some() { out.push(format!("  würde jetzt: {text}")); } // roh
            else {
                let r = ft::wechsel_eintragen(m, a.seite, &a.kader, *raus, *rein);
                if r.is_ok() { self.warte = Some((a.seite, *raus, *rein, std::time::Instant::now())); }
                let z = self.ergebnis(r, format!("eingetragen: {text}")); // roh
                out.push(z);
            }
        }
        out
    }
    /// The decision against what the match has now: (place, value now, new value), and the attack level apart.
    #[allow(clippy::type_complexity)]
    fn befehle(&self, m: &mut dyn Mem, a: &Auftrag) -> Result<(Vec<(Feld, u32, u32)>, Option<(Feld, u32, u32)>), String> {
        let sp = ft::spiel(m)?;
        let live = ft::seite(m, sp, a.seite)?.lese;
        let basis = &self.basis.as_ref().filter(|b| b.0 == sp).ok_or("kein Ausgangswert")?.1[a.seite]; // roh
        let felder = ft::felder();
        let p = live.wert(&felder[0])? as usize;
        let mut out = vec![];
        for f in felder.iter().filter(|f| !a.ohne_werte && f.p == p && (f.art == F::Regler || f.art == F::Schalter || f.art == F::Anweisung && f.i == 3)) {
            let (jetzt, anfang) = (live.wert(f)?, basis.wert(f)?);
            let ziel = a.werte.iter().find(|w| (w.0, w.1) == (f.art, f.i)).map(|w| w.2);
            // from where he really started, by as much as his plan moves
            let ziel = match (ziel, a.plan.iter().find(|w| (w.0, w.1) == (f.art, f.i))) { (Some(z), Some(p)) if f.art == F::Regler => Some((anfang as i32 + z as i32 - p.2 as i32).clamp(1, 10) as u32), _ => ziel };
            // an instruction only goes into a free place, and not twice
            let ziel = if f.art == F::Anweisung { ziel.filter(|z| anfang == 0 && !felder.iter().any(|x| x.art == F::Anweisung && x.p == p && x.i == 2 && live.wert(x) == Ok(*z))) } else { ziel };
            let neu = ziel.unwrap_or(if self.gesetzt.contains(&(a.seite, f.ab)) { anfang } else { jetzt });
            if neu != jetzt { out.push((*f, jetzt, neu)); }
        }
        let f = felder[1];
        let (jetzt, anfang) = (live.wert(&f)?, basis.wert(&f)?);
        let stufe = a.stufe.filter(|s| *s != 0 || self.gesetzt.contains(&(a.seite, f.ab))).map(|s| (anfang as i32 + s).clamp(0, 4) as u32);
        Ok((out, stufe.filter(|neu| *neu != jetzt).map(|neu| (f, jetzt, neu))))
    }
}

/// The live control of one match: decisions from the view, a thread that reads FL27 beside it. Ends when dropped.
pub struct Steuerung { tag: u32, minute: u32, mk: Merker, tx: std::sync::mpsc::Sender<Auftrag> }
impl Steuerung {
    fn start(tag: u32) -> Steuerung {
        let (tx, rx) = std::sync::mpsc::channel::<Auftrag>();
        std::thread::spawn(move || {
            use std::sync::mpsc::RecvTimeoutError::{Disconnected, Timeout};
            let (mut a, mut m): (Ausfuehrer, Option<Box<dyn Mem>>) = Default::default();
            protokoll(&["Neues Spiel".into()]); // roh
            // what may be written waits here until the ball rolls: a menu could write its own version over it
            let mut offen: Vec<(std::time::Instant, Auftrag)> = vec![];
            loop {
                let auftrag = match rx.recv_timeout(std::time::Duration::from_secs(2)) { Ok(x) => Some(x), Err(Timeout) => None, Err(Disconnected) => return };
                if m.as_mut().is_none_or(|x| !x.alive()) { m = crate::fl27::finder().ok().flatten(); }
                let auftrag = match auftrag { Some(x) if x.schreiben => { offen.push((std::time::Instant::now(), x)); None } x => x };
                if offen.is_empty() { a.stat.clear(); }
                else if let Some(m) = m.as_mut() {
                    let mut z = a.beobachten(m.as_mut());
                    if a.rollt(m.as_mut()) { for (_, x) in offen.drain(..) { z.extend(a.auftrag(m.as_mut(), &x)); } }
                    protokoll(&z);
                }
                offen.retain(|(seit, x)| { let gilt = x.anstoss || seit.elapsed().as_secs() < 180; if !gilt { protokoll(&[x.kopf.clone(), "  verfallen: der Ball rollte 3 Minuten nicht".into()]); } gilt }); // roh
                let zeilen = match (m.as_mut(), auftrag) {
                    (Some(m), Some(x)) => a.auftrag(m.as_mut(), &x),
                    (Some(m), None) => a.beobachten(m.as_mut()),
                    (None, Some(x)) => vec![x.kopf, "  FL27 nicht lesbar".into()], // roh
                    (None, None) => vec![],
                };
                protokoll(&zeilen);
            }
        });
        Steuerung { tag, minute: 0, mk: Merker::default(), tx }
    }
}
/// fl27-taktik.log beside calciom.log.
fn protokoll(zeilen: &[String]) {
    use std::io::Write;
    if zeilen.is_empty() { return; }
    let uhr = crate::game::zeittext(std::time::SystemTime::now()).unwrap_or_default();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(crate::fl27::datenordner().join("fl27-taktik.log")) { for z in zeilen { let _ = writeln!(f, "{uhr} {z}"); } }
}
/// A new reading of the live view: once per match minute both benches are asked, and what comes out goes to the thread.
/// When his coach just answered our game, that comes back: the person sees it.
pub fn nach_ansicht(c: &Career, h: usize, a: usize, m: &MatchView, e: &Extra, st: &mut Option<Steuerung>) -> Option<crate::lesart::Lesart> {
    // the reader knows the minute only after FL27's first quarter of an hour: his plan from kick-off must not wait for it
    let minute_bekannt = m.minute > 0 && m.minute_tracked;
    if st.as_ref().is_none_or(|s| s.tag != c.abs()) { *st = Some(Steuerung::start(c.abs())); }
    let s = st.as_mut()?;
    if s.mk.anstoss && (!minute_bekannt || s.minute == m.minute) { return None; }
    if minute_bekannt { s.minute = m.minute; }
    let (gs, geg) = if h == c.own { (1usize, a) } else { (0, h) };
    let diff = m.score[gs] as i32 - m.score[1 - gs] as i32;
    let rot = [gs, 1 - gs].map(|x| m.events.iter().filter(|e| e.side == x && matches!(e.kind, EventKind::Red | EventKind::SecondYellow)).count());
    let kraft: Vec<f32> = e.plaetze.iter().filter(|p| p.side as usize == gs && p.auf && p.pos != 0).filter_map(|p| p.kraft.map(f32::from)).collect();
    let l = Lage { minute: m.minute, diff, heim: gs == 0, abstand: crate::mensch::kaderstaerke(&c.world, geg) - crate::mensch::kaderstaerke(&c.world, c.own), rot,
        kraft: (!kraft.is_empty()).then(|| kraft.iter().sum::<f32>() / kraft.len() as f32), pokal: matches!(c.today_match(), Some((crate::game::Wo::Pokal(_), _))), druck: crate::kidenkt::anteil(m.xg[gs], m.xg[1 - gs]), bild: crate::lesart::Bild::aus(m, e, 1 - gs), elf: vec![] };
    let kopf = |t: &str| format!("Minute {}, Stand {}:{}: {t}", m.minute, m.score[0], m.score[1]); // roh
    let idx = crate::livespiel::index(c, h, a);
    let l = Lage { elf: e.plaetze.iter().filter(|p| p.side as usize == gs && p.auf).filter_map(|p| Some((*crate::pesdb::POS.get(p.pos as usize)?, *idx.get(&p.pid)?))).collect(), ..l };
    let kader: Vec<u32> = c.world.clubs[geg].squad.iter().map(|&p| c.world.players[p].id).collect();
    if !std::mem::replace(&mut s.mk.anstoss, true) {
        if let Some(e) = c.gegner_anstoss(geg, &l) { let _ = s.tx.send(Auftrag { kopf: kopf(&e.text), seite: gs, kader: kader.clone(), werte: e.werte, anstoss: true, schreiben: c.gegner_live_an(), ..Default::default() }); }
    }
    if !minute_bekannt { return None; }
    let ent = c.gegner_live(geg, &l, &mut s.mk);
    let lesart = ent.as_ref().and_then(|x| x.lesart).filter(|_| c.gegner_live_an());
    let wechsel = gegner_wechsel(c, &idx, m, e, gs, ent.as_ref().and(s.mk.haltung.art), &mut s.mk);
    if ent.is_some() || wechsel.is_some() {
        let k = ent.as_ref().map_or_else(|| kopf("Gegner wechselt"), |x| kopf(&x.text)); // roh
        // a sub alone changes nothing in the plan: only the text
        let nur_wechsel = ent.is_none();
        let (werte, stufe, formation, plan) = ent.map(|x| (x.werte, Some(x.stufe), x.formation, x.plan)).unwrap_or_default();
        let formation = formation.map(|f| f.map_or(Umbau::Zurueck, |f| {
            let ziel = plaetze(f);
            let wert = m.players.iter().filter(|p| p.side == gs).filter_map(|p| Some((p.slot as u8, *idx.get(&p.id)?))).map(|(platz, q)| (platz, ziel.map(|z| c.world.eff(q, crate::pesdb::POS[z.0 as usize])))).collect();
            Umbau::Neu { name: crate::world::FORMATIONS[f], plaetze: ziel, wert, offensiv: s.mk.haltung.art != Some(Art::Verwalten) }
        }));
        let _ = s.tx.send(Auftrag { kopf: k, seite: gs, kader, ohne_werte: nur_wechsel, werte, plan, stufe, formation, wechsel, schreiben: c.gegner_live_an(), anstoss: false });
    }
    if let Some(stufe) = c.eigen_live(m.minute, -diff, &mut s.mk) {
        let _ = s.tx.send(Auftrag { kopf: kopf("unser Plan B"), seite: 1 - gs, ohne_werte: true, stufe: Some(stufe), ..Default::default() }); // roh
    }
    lesart
}
/// The sub his bench would make now, as squad places (off, on) with its sentence: with a new plan the one that fits it (as in
/// the simulation), else for the sub ideas of the live view (booked, poor, out of form) or the most tired man, always
/// someone who knows the position. FL27's own subs count for the limit and the distance.
fn gegner_wechsel(c: &Career, idx: &HashMap<u32, usize>, m: &MatchView, e: &Extra, gs: usize, art: Option<Art>, mk: &mut Merker) -> Option<(u32, u32, String)> {
    let limit = c.fl27_wechselgrenze(&m.subs, gs);
    let gemacht: Vec<u32> = m.events.iter().filter(|e| e.kind == EventKind::Sub && e.side == gs).map(|e| e.minute).collect();
    let zuletzt = gemacht.iter().copied().chain(mk.wechsel).max();
    // FL27 may leave one out: only who really came on counts
    let gekommen = m.players.iter().filter(|p| p.side == gs && p.came_on && mk.gewollt.contains(&p.id)).count() as u32;
    if m.minute < g("wechsel_ab") as u32 || gemacht.len() >= limit || gekommen >= g("wechsel_hoechstens") as u32 || zuletzt.is_some_and(|w| m.minute < w + g("wechsel_abstand") as u32) { return None; } // roh
    let wer = |f: &dyn Fn(&&pesm_coaching_zone::live::PlayerView) -> bool| -> Vec<usize> { m.players.iter().filter(|p| p.side == gs && !p.sent_off).filter(|p| f(p)).filter_map(|p| idx.get(&p.id).copied()).collect() };
    let tor = |p: &usize| c.world.players[*p].pos == crate::id("GK");
    let elf: Vec<usize> = wer(&|p| p.on_pitch && !p.came_on).into_iter().filter(|p| !tor(p)).collect();
    let bank: Vec<usize> = wer(&|p| p.slot >= 11 && !p.on_pitch && !p.went_off && !p.came_on).into_iter().filter(|p| !tor(p) && c.world.verfuegbar(*p)).collect();
    // a sent-off defender is not known by position here: Rot makes no sub of its own
    let (raus, rein, grund) = art.and_then(|a| c.wechsel_waehlen(&bank, &elf, &[], a, None)).map(|(raus, rein)| (raus, rein, "passt zum neuen Plan".to_string())) // roh
        .or_else(|| {
            let mut muede: Vec<(u8, usize)> = e.plaetze.iter().filter(|p| p.side as usize == gs && p.auf).filter_map(|p| Some((p.kraft.filter(|k| f32::from(*k) < g("wechsel_kraft"))?, *idx.get(&p.pid)?))).collect(); // roh
            muede.sort();
            let ideen = crate::livespiel::wechselideen(c, idx, m, gs).into_iter().map(|x| (x.0, x.2));
            ideen.chain(muede.into_iter().map(|(k, p)| (p, format!("Kondition {k}")))).filter(|x| elf.contains(&x.0)).find_map(|(raus, grund)| { // roh
                let pos = &c.world.players[raus].pos;
                let rein = bank.iter().copied().filter(|&p| crate::world::platz_stufe(&c.world.players[p], pos) <= g("wechsel_stufe") as i32).max_by(|a, b| c.world.eff(*a, pos).total_cmp(&c.world.eff(*b, pos)))?; // roh
                Some((raus, rein, grund))
            })
        })?;
    let platz = |q: usize| m.players.iter().find(|p| p.side == gs && idx.get(&p.id) == Some(&q)).map(|p| p.slot as u32);
    let w = (platz(raus)?, platz(rein)?, format!("Wechsel {} für {} ({grund})", c.world.players[rein].name, c.world.players[raus].name)); // roh
    mk.wechsel = Some(m.minute);
    mk.gewollt.push(c.world.players[rein].id);
    Some(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fl27taktik::{felder, formation, formation_werte, schreiben, seite, wechsel_eintragen, EINTRAG_STATISTIK, LESEKOPIE, MATCH_ZEIGER, SCHREIBKOPIE, WECHSEL};
    use crate::taktiklesen::tests::{gueltig, puffer_ab, Nachbau};
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") } // roh
    fn vom_typ(c: &Career, typ: &str) -> usize { let t = crate::ki::TYPEN.iter().position(|x| *x == typ).unwrap(); (0..c.world.clubs.len()).find(|&k| k != c.own && c.ki_typ(k) == t).expect("a coach of this type") }
    fn lage(minute: u32, diff: i32) -> Lage { Lage { minute, diff, abstand: 0.0, heim: false, pokal: false, rot: [0, 0], kraft: Some(90.0), druck: 0.0, bild: Default::default(), elf: vec![] } }

    /// A FL27 that can be written to: `kaputt` = the write with this number does nothing; `zahl` counts the writes.
    struct Schreib { n: Nachbau, zahl: usize, kaputt: Option<usize>, zu: bool }
    impl Mem for Schreib {
        fn regions(&mut self) -> Vec<(u64, u64)> { vec![] }
        fn read(&mut self, adr: u64, n: usize) -> Option<Vec<u8>> { self.n.read(adr, n) }
        fn alive(&mut self) -> bool { true }
        fn schreibrecht(&mut self) -> Result<(), String> { if self.zu { Err("zu".into()) } else { Ok(()) } }
        fn schreiben(&mut self, adr: u64, b: &[u8]) -> bool { self.zahl += 1; if self.kaputt != Some(self.zahl) { self.n.setzen(adr, b); } true }
    }
    const G: u64 = 0x5000_0000;
    const STAT: u64 = 0x6000_0000;
    /// The away side's squad: places 0..15.
    const KADER: [u32; 16] = [100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115];
    fn spieler_ab(s: usize, platz: usize) -> u64 { STAT + 8 + 0x750d0 + 0x64d8 + (s * crate::fl27::SEITE + platz * crate::fl27::REC) as u64 }
    /// The valid match plus the line-ups: home the person's, away the computer's.
    fn spielbar() -> Schreib {
        use pesm_coaching_zone::lineup::{AWAY, QUEUE};
        let mut d = vec![0u8; 0x1000];
        let l = 0x1f8usize;
        for t in [l, l + AWAY as usize] {
            for i in 0..40 { d[t + i] = i as u8; }
            for i in 0..6 { d[t + 0x28 + i] = i as u8; }
            d[t + 0x2e..t + 0x31].fill(0xff);
            for i in 0..11 { d[t + 0x38 + i * 4] = i as u8; }
        }
        for (q, k) in QUEUE.iter().zip([0xffu8, 0xff]) {
            let q = l + *q as usize;
            d[q - 4..q].copy_from_slice(&[k, 0xff, 0, 5]);
            for e in 0..6 { d[q + e * 12] = 0xff; d[q + e * 12 + 4] = 0xff; }
        }
        let mut n = gueltig();
        n.0.push((crate::fl27::AUFSTELLUNG_ZEIGER, G.to_le_bytes().to_vec()));
        n.0.push((G, d));
        // the statistics block: who sits on which place
        n.0.push((0x2300_0000, [vec![0; 0x10], STAT.to_le_bytes().to_vec()].concat()));
        let e = 0x2000_0000 + EINTRAG_STATISTIK;
        n.setzen(e + 8, &[1]);
        n.setzen(e + 0x10, &0x2300_0000u64.to_le_bytes());
        n.0.push((STAT, vec![0; 0x750d0 + 0x64d8 + 8 + 2 * crate::fl27::SEITE]));
        for s in 0..2 { for (platz, id) in KADER.iter().enumerate() {
            n.setzen(spieler_ab(s, platz), &crate::fl27::KOPF[s].to_le_bytes());
            n.setzen(spieler_ab(s, platz) + 4, &(if s == 1 { *id } else { id + 900 }).to_le_bytes());
        } }
        // an empty list as FL27 has it
        for s in 0..2 { for k in [LESEKOPIE, SCHREIBKOPIE] {
            for (i, v) in [0u32, 0, 255, 255].iter().enumerate() { n.setzen(puffer_ab(s) + k + (WECHSEL + 4 * i) as u64, &v.to_le_bytes()); }
            n.setzen(puffer_ab(s) + k + WECHSEL as u64 - 3, &[5]);
        } }
        Schreib { n, zahl: 0, kaputt: None, zu: false }
    }
    fn feld(art: F, p: usize, i: usize) -> Feld { felder().into_iter().find(|f| (f.art, f.p, f.i) == (art, p, i)).unwrap() }
    fn stand(m: &mut Schreib) -> Vec<Vec<u8>> { m.n.0.iter().map(|x| x.1.clone()).collect() }

    #[test]
    fn schreiben_nur_geprueft() {
        let (linie, abwehr) = (feld(F::Regler, 0, 2), feld(F::Schalter, 0, 4));
        let gut = [(linie, 3, 7), (abwehr, 0, 1)];
        let mut m = spielbar();
        schreiben(&mut m, 1, &KADER, &gut).unwrap();
        let x = seite(&mut m, 0x2000_0000, 1).unwrap();
        assert!(x.lese == x.schreib && x.lese.wert(&linie) == Ok(7) && x.lese.wert(&abwehr) == Ok(1));
        assert_eq!(m.zahl, 4, "two values in two copies");
        // refused without a single write
        type Stoeren = fn(&mut Schreib);
        let faelle: [(&str, usize, Vec<(Feld, u32, u32)>, Stoeren); 10] = [
            ("the person's side", 0, gut.to_vec(), |_| ()),
            ("someone else changed it", 1, vec![(linie, 4, 7)], |_| ()),
            ("out of range", 1, vec![(linie, 3, 11)], |_| ()),
            ("another preset", 1, vec![(feld(F::Regler, 1, 2), 4, 7)], |_| ()),
            ("not a value for writing", 1, vec![(feld(F::Stufe, 0, 0), 2, 3)], |_| ()),
            ("copies differ", 1, gut.to_vec(), |m| { let f = feld(F::Regler, 2, 0); m.n.setzen(puffer_ab(1) + SCHREIBKOPIE + f.ab as u64, &[9]); }),
            ("implausible elsewhere", 1, gut.to_vec(), |m| for k in [LESEKOPIE, SCHREIBKOPIE] { m.n.setzen(puffer_ab(1) + k + feld(F::Formation, 1, 3).ab as u64, &[99]); }),
            ("no match", 1, gut.to_vec(), |m| m.n.setzen(MATCH_ZEIGER, &[0; 8])),
            ("one of his men is not in the squad", 1, gut.to_vec(), |m| m.n.setzen(spieler_ab(1, 4) + 4, &[1, 0, 0, 0])),
            ("no line-ups", 1, gut.to_vec(), |m| m.n.setzen(crate::fl27::AUFSTELLUNG_ZEIGER, &[0; 8])),
        ];
        for (was, s, w, stoeren) in faelle {
            let mut m = spielbar();
            stoeren(&mut m);
            let vorher = stand(&mut m);
            assert!(schreiben(&mut m, s, &KADER, &w).is_err(), "{was}");
            assert!(m.zahl == 0 && stand(&mut m) == vorher, "{was}");
        }
        // no right to write (Windows): its own message, nothing tried, for a sub as well
        let mut m = spielbar();
        m.zu = true;
        assert_eq!(schreiben(&mut m, 1, &KADER, &gut), Err("zu".into()));
        assert_eq!(wechsel_eintragen(&mut m, 1, &KADER, 9, 13), Err("zu".into()));
        assert_eq!(m.zahl, 0);
        // a write that does not arrive: the old values come back
        for n in 1..=4 {
            let mut m = spielbar();
            let vorher = stand(&mut m);
            m.kaputt = Some(n);
            assert!(schreiben(&mut m, 1, &KADER, &gut).unwrap_err().contains("alten Werte stehen wieder"));
            assert!(stand(&mut m) == vorher, "write {n}");
        }
    }
    /// Three forwards more: the whole formation in one go, back again, and nothing outside a zone or in goal.
    #[test]
    fn formation_hin_und_zurueck() {
        let mut m = spielbar();
        let vorher = stand(&mut m);
        let x = seite(&mut m, 0x2000_0000, 1).unwrap();
        let alt = formation(&x.lese, 0, &[]).unwrap();
        assert_eq!((alt[0][0], alt[2][9]), ((1, 10, 63), (12, 43, 52)));
        let mut wild = alt;
        for s in wild.iter_mut() { s[2] = (10, 40, 88); s[4] = (12, 45, 40); }
        let w = formation_werte(&x.lese, 0, &wild).unwrap();
        schreiben(&mut m, 1, &KADER, &w).unwrap();
        let x = seite(&mut m, 0x2000_0000, 1).unwrap();
        assert!(x.lese == x.schreib && formation(&x.lese, 0, &[]) == Ok(wild) && formation(&x.lese, 1, &[]) == Ok(alt));
        let mut falsch = wild;
        falsch[1][4] = (12, 10, 40);
        for z in [falsch, { let mut z = wild; z[0][0].0 = 0; z }] {
            let w = formation_werte(&x.lese, 0, &z).unwrap();
            assert!(schreiben(&mut m, 1, &KADER, &w).unwrap_err().contains("außerhalb der Zone"));
        }
        assert!(schreiben(&mut m, 1, &KADER, &[(feld(F::Formation, 0, 0), 0, 1)]).is_err(), "the keeper stays");
        let w = formation_werte(&x.lese, 0, &alt).unwrap();
        schreiben(&mut m, 1, &KADER, &w).unwrap();
        assert!(stand(&mut m) == vorher);
    }
    #[test]
    fn wechsel_nur_geprueft() {
        let mut m = spielbar();
        wechsel_eintragen(&mut m, 1, &KADER, 9, 13).unwrap();
        let x = seite(&mut m, 0x2000_0000, 1).unwrap();
        assert!(x.lese == x.schreib && x.lese.wechsel() == Ok(vec![[1, 9, 13]]) && m.zahl == 4);
        type Stoeren = fn(&mut Schreib);
        let q = |i: u64| G + 0x1f8 + 0x5f4 + i * 4;
        assert_eq!(q(0), 0x5000_07ec);
        let faelle: [(&str, usize, u32, u32, Stoeren); 9] = [
            ("the person's side", 0, 9, 13, |_| ()), ("the keeper", 1, 0, 13, |_| ()), ("not on the pitch", 1, 12, 13, |_| ()), ("not on the bench", 1, 9, 8, |_| ()),
            ("no such player", 1, 9, 30, |_| ()), ("no subs left", 1, 9, 13, |m| for k in [LESEKOPIE, SCHREIBKOPIE] { m.n.setzen(puffer_ab(1) + k + WECHSEL as u64 - 3, &[0]); }),
            ("a sub waits in the list", 1, 9, 13, |m| for k in [LESEKOPIE, SCHREIBKOPIE] { m.n.setzen(puffer_ab(1) + k + WECHSEL as u64, &[1]); }),
            ("a sub waits in the queue", 1, 9, 13, |m| for (i, v) in [12u32, 3, 1].iter().enumerate() { m.n.setzen(0x5000_07ec + i as u64 * 4, &v.to_le_bytes()); }),
            ("he went off before", 1, 9, 13, |m| for (i, v) in [12u32, 13, 0x101].iter().enumerate() { m.n.setzen(0x5000_07ec + i as u64 * 4, &v.to_le_bytes()); }),
        ];
        for (was, s, raus, rein, stoeren) in faelle {
            let mut m = spielbar();
            stoeren(&mut m);
            let vorher = stand(&mut m);
            assert!(wechsel_eintragen(&mut m, s, &KADER, raus, rein).is_err(), "{was}");
            assert!(m.zahl == 0 && stand(&mut m) == vorher, "{was}");
        }
        for n in 1..=4 {
            let mut m = spielbar();
            let vorher = stand(&mut m);
            m.kaputt = Some(n);
            assert!(wechsel_eintragen(&mut m, 1, &KADER, 9, 13).unwrap_err().contains("alten Werte stehen wieder"), "write {n}");
            assert!(stand(&mut m) == vorher, "write {n}");
        }
    }
    /// He reads our game: the centre closed, and back when we mix again. The score stays more important.
    #[test]
    fn liest_unser_spiel() {
        let mut c = karriere();
        let k = vom_typ(&c, "reaktiv"); // roh
        c.world.clubs[k].trainer.get_or_insert_with(Default::default).fame = 5;
        let mit = |m, diff, seiten| Lage { bild: crate::lesart::Bild { seiten, laenge: None }, ..lage(m, diff) };
        let mut mk = Merker::default();
        assert!(c.gegner_live(k, &mit(20, 0, [2, 10, 2]), &mut mk).is_none());
        let e = c.gegner_live(k, &mit(30, 0, [2, 60, 2]), &mut mk).expect("he sees it");
        assert_eq!((e.lesart, e.stufe, mk.anzahl), (Some(crate::lesart::Lesart::Mitte), 0, 1));
        let anstoss = c.spielwerte(&c.gegner_plan(k).unwrap().k);
        let wert = |v: &[(F, usize, u32)], f: (F, usize)| v.iter().find(|w| (w.0, w.1) == f).map(|w| w.2);
        assert!(wert(&e.werte, (F::Schalter, 5)).or(wert(&anstoss, (F::Schalter, 5))) == Some(0) && e.text.contains("mitte"), "{e:?}");
        assert!(c.gegner_live(k, &mit(31, 0, [2, 61, 2]), &mut mk).is_none(), "nothing new");
        assert!(c.gegner_live(k, &mit(45, 0, [12, 90, 12]), &mut mk).unwrap().lesart.is_none(), "mixed again");
        // the last changes are kept for the score
        mk.anzahl = 3;
        assert!(c.gegner_live(k, &mit(70, 0, [22, 200, 22]), &mut mk).is_none_or(|e| e.lesart.is_none()));
        c.set_feature("gegner_liest", false); // roh
        assert!(c.gegner_live(k, &mit(30, 0, [2, 60, 2]), &mut Merker::default()).is_none());
    }
    /// Behind he opens up: another formation goes in with each man where he is good, and only in that direction.
    #[test]
    fn formation_aus_dem_entscheider() {
        let mut c = karriere();
        let k = vom_typ(&c, "pragmatisch"); // roh
        assert_eq!(c.gegner_live(k, &lage(60, -1), &mut Merker::default()).unwrap().formation, None, "with his own way of playing the shape stays his");
        c.set_feature("gegner_mutig", false); // roh
        let mut mk = Merker::default();
        assert_eq!(c.gegner_live(k, &lage(60, -1), &mut mk).unwrap().formation, Some(Some(0)));
        assert_eq!(c.gegner_live(k, &lage(g("schluss_ab") as u32, -1), &mut mk).unwrap().formation, Some(Some(3)));
        assert_eq!(c.gegner_live(k, &Lage { rot: [1, 0], ..lage(60, 0) }, &mut Merker::default()).unwrap().formation, None, "a man down: it stays");
        for f in 0..crate::world::FORMATIONS.len() { assert!(plaetze(f).iter().all(|p| p.0 > 0 && crate::fl27::in_zone(*p) == *p)); }
        let mut m = spielbar();
        let mut a = Ausfuehrer::default();
        a.beobachten(&mut m);
        let ziel = plaetze(0);
        // place 1 is good at the centre-forward's place only
        let cf = ziel.iter().position(|p| p.0 == 12).unwrap();
        let wert = HashMap::from([(1u8, std::array::from_fn(|j| if j == cf { 90.0 } else { 10.0 }))]);
        let auf = |offensiv, schreiben| Auftrag { kopf: "k".into(), seite: 1, kader: KADER.to_vec(), ohne_werte: true, schreiben,
            formation: Some(Umbau::Neu { name: "4-3-3", plaetze: ziel, wert: wert.clone(), offensiv }), ..Default::default() };
        let live = |m: &mut Schreib| formation(&seite(m, 0x2000_0000, 1).unwrap().lese, 0, &[]).unwrap();
        let alt = live(&mut m);
        let tiefer = ziel.iter().map(|p| p.1 as i32).sum::<i32>() > alt[0].iter().map(|p| p.1 as i32).sum::<i32>();
        assert!(a.auftrag(&mut m, &auf(tiefer, false)).join("\n").contains("würde jetzt: Formation 4-3-3") && m.zahl == 0);
        assert!(a.auftrag(&mut m, &auf(!tiefer, true)).join("\n").contains("Formation bleibt") && m.zahl == 0);
        assert!(a.auftrag(&mut m, &auf(tiefer, true)).join("\n").contains("nicht bestätigt"));
        let neu = live(&mut m);
        assert!(neu[0][0].0 == 12 && neu[0] == neu[1] && neu[1] == neu[2], "{neu:?}");
        let (mut x, mut y) = (neu[0], ziel);
        x.sort(); y.sort();
        assert_eq!(x, y, "every place once");
        a.auftrag(&mut m, &Auftrag { formation: Some(Umbau::Zurueck), ..auf(true, true) });
        assert_eq!(live(&mut m), alt);
    }
    /// His subs in the match: the right men, their squad places, and never too many.
    #[test]
    fn wechsel_aus_dem_entscheider() {
        let mut c = karriere();
        for _ in 0..400 { if c.today_match().is_some() { break; } let _ = c.end_day(); }
        let mut m = crate::livespiel::beispiel(&c).expect("a match day");
        let f = c.fixture(c.today_match().unwrap());
        let (h, a) = (f.h, f.a);
        let gs = (h == c.own) as usize;
        let idx = crate::livespiel::index(&c, h, a);
        m.events.retain(|e| e.kind != EventKind::Sub);
        for p in m.players.iter_mut() { (p.on_pitch, p.came_on, p.went_off) = (p.slot < 11, false, false); }
        let q = |m: &MatchView, platz: u32| idx[&m.players.iter().find(|p| p.side == gs && p.slot as u32 == platz).unwrap().id];
        for art in [None, Some(Art::Aufmachen), Some(Art::Verwalten)] {
            let mut mk = Merker::default();
            // everybody is tired: somebody goes for sure
            let e = Extra { plaetze: m.players.iter().filter(|p| p.on_pitch).map(|p| crate::fl27::Platz { side: p.side as u8, platz: p.slot as u8, pid: p.id, auf: true, kraft: Some(20), ..Default::default() }).collect(), ..Default::default() };
            let Some((raus, rein, _)) = gegner_wechsel(&c, &idx, &m, &e, gs, art, &mut mk) else { assert!(art.is_some() || m.players.iter().filter(|p| p.side == gs && p.slot > 10).count() < 5); continue };
            assert!((1..11).contains(&raus) && rein > 10);
            let (r, n) = (q(&m, raus), q(&m, rein));
            assert!(c.world.players[r].pos != "GK" && c.world.players[n].pos != "GK" && c.world.verfuegbar(n));
            if art.is_none() { assert!(crate::world::platz_stufe(&c.world.players[n], &c.world.players[r].pos) <= g("wechsel_stufe") as i32); }
            assert!(gegner_wechsel(&c, &idx, &m, &e, gs, art, &mut mk).is_none(), "not two at once");
            // his ideas alone do not count, only who really came on
            let bank: Vec<u32> = m.players.iter().filter(|p| p.side == gs && p.slot > 10).map(|p| p.id).take(g("wechsel_hoechstens") as usize).collect();
            let mut drauf = m.clone();
            for p in drauf.players.iter_mut().filter(|p| bank.contains(&p.id)) { p.came_on = true; }
            assert!(gegner_wechsel(&c, &idx, &m, &e, gs, art, &mut Merker { gewollt: bank.clone(), ..Default::default() }).is_some());
            assert!(gegner_wechsel(&c, &idx, &drauf, &e, gs, art, &mut Merker { gewollt: bank, ..Default::default() }).is_none());
            let mut voll = m.clone();
            let s = crate::livespiel::beispiel(&c).unwrap().events.into_iter().find(|e| e.kind == EventKind::Sub).unwrap();
            voll.events.extend((0..5).map(|_| pesm_coaching_zone::live::Event { side: gs, minute: 50, ..s.clone() }));
            assert!(gegner_wechsel(&c, &idx, &voll, &e, gs, art, &mut Merker::default()).is_none(), "FL27's own count");
            let mut raus_alle = m.clone();
            for p in raus_alle.players.iter_mut().filter(|p| p.slot > 10) { p.went_off = true; }
            assert!(gegner_wechsel(&c, &idx, &raus_alle, &e, gs, art, &mut Merker::default()).is_none(), "who was off stays off");
        }
    }
    #[test]
    fn ball_und_bestaetigung() {
        let mut m = spielbar();
        let mut a = Ausfuehrer::default();
        a.beobachten(&mut m);
        assert!(!a.rollt(&mut m) && !a.rollt(&mut m), "nothing moves");
        for p in 1..4 { m.n.setzen(spieler_ab(0, p) + 0x100, &[1]); }
        assert!(a.rollt(&mut m) && !a.rollt(&mut m));
        let auf = Auftrag { kopf: "k".into(), seite: 1, kader: KADER.to_vec(), ohne_werte: true, wechsel: Some((9, 13, "Wechsel".into())), schreiben: true, ..Default::default() };
        assert!(a.auftrag(&mut m, &auf).join("\n").contains("eingetragen: Wechsel"));
        let n = m.zahl;
        assert!(a.auftrag(&mut m, &auf).join("\n").contains("würde jetzt: Wechsel") && m.zahl == n, "one at a time");
        for (i, v) in [13u32, 9, 0x101].iter().enumerate() { m.n.setzen(G + 0x1f8 + 0x5f4 + i as u64 * 4, &v.to_le_bytes()); }
        assert!(a.beobachten(&mut m).join("\n").contains("FL27 hat gewechselt") && a.warte.is_none());
        // a refusal (the list is not empty) does not end it, a write that did not hold does
        assert!(a.auftrag(&mut m, &auf).join("\n").contains("nicht leer") && !a.gestoppt && m.zahl == n);
    }
    #[test]
    fn anstossplan_wartet_nicht_auf_die_minute() {
        // before the first quarter of an hour is over the reader has no minute (minute_tracked false)
        let mut c = karriere();
        for _ in 0..400 { if c.today_match().is_some() { break; } let _ = c.end_day(); }
        let mut m = crate::livespiel::beispiel(&c).expect("a match day");
        let e = crate::livespiel::beispiel_extra(&m);
        let f = c.fixture(c.today_match().unwrap());
        let (h, a) = (f.h, f.a);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut st = Some(Steuerung { tag: c.abs(), minute: 0, mk: Merker::default(), tx });
        m.minute_tracked = false;
        for _ in 0..3 { nach_ansicht(&c, h, a, &m, &e, &mut st); }
        let alle: Vec<Auftrag> = rx.try_iter().collect();
        assert!(alle.len() == 1 && alle[0].anstoss && !alle[0].werte.is_empty(), "his plan once, nothing else");
        m.minute_tracked = true;
        nach_ansicht(&c, h, a, &m, &e, &mut st);
        assert_eq!(st.unwrap().minute, m.minute);
        assert!(rx.try_iter().all(|x| !x.anstoss));
    }
    /// His plan goes in at the kick-off, and what comes later moves from there: opening up never lowers the line.
    #[test]
    fn anstoss_und_schritte() {
        let mut m = spielbar();
        let mut a = Ausfuehrer::default();
        a.beobachten(&mut m);
        let linie = |m: &mut Schreib| seite(m, 0x2000_0000, 1).unwrap().lese.wert(&feld(F::Regler, 0, 2)).unwrap();
        let auf = |ziel: Option<u32>, plan: u32, anstoss| Auftrag { kopf: "k".into(), seite: 1, kader: KADER.to_vec(), werte: ziel.map(|z| (F::Regler, 2, z)).into_iter().collect(), plan: if anstoss { vec![] } else { vec![(F::Regler, 2, plan)] }, anstoss, schreiben: true, ..Default::default() };
        // without the kick-off write FL27's own 3 is the start: two steps up from there, not the plan's number
        a.auftrag(&mut m, &auf(Some(6), 4, false));
        assert_eq!(linie(&mut m), 5);
        a.auftrag(&mut m, &auf(Some(8), 0, true));
        assert_eq!(linie(&mut m), 8);
        a.auftrag(&mut m, &auf(Some(10), 8, false));
        assert_eq!(linie(&mut m), 10);
        a.auftrag(&mut m, &auf(None, 8, false));
        assert_eq!(linie(&mut m), 8, "back to his plan, not to FL27's start");
        // FL27 pulls him back on its own: the log says so, once
        for k in [LESEKOPIE, SCHREIBKOPIE] { m.n.setzen(puffer_ab(1) + k + feld(F::Regler, 0, 2).ab as u64, &[2]); }
        assert!(a.beobachten(&mut m).join("\n").contains("Abwehrlinie 2") && a.beobachten(&mut m).is_empty());
        // a sub that does not come leaves his tactics alone
        a.warte = std::time::Instant::now().checked_sub(std::time::Duration::from_secs(301)).map(|t| (1, 9, 13, t));
        assert!(a.beobachten(&mut m).join("\n").contains("noch nicht") && !a.gestoppt && a.warte.is_none());
    }
    #[test]
    fn mutig_in_stufen() {
        let c = karriere();
        let k = vom_typ(&c, "pragmatisch"); // roh
        let h = |m: u32, d: i32, kraft: f32| c.live_haltung(k, &Lage { kraft: Some(kraft), ..lage(m, d) }, Haltung::default());
        assert!(!h(66, -1, 90.0).schluss && h(66, -2, 90.0).schluss && h(85, -1, 90.0).schluss, "two down he goes all in earlier");
        assert!(h(52, -1, 90.0).art != Some(Art::Aufmachen) && h(52, -2, 90.0).art == Some(Art::Aufmachen), "and opens up earlier");
        assert_eq!([h(60, 1, 90.0).art, h(80, 1, 90.0).art, h(80, 2, 90.0).art], [None, Some(Art::Verwalten), None], "only a narrow lead, only late");
        assert!(!h(40, 0, 30.0).muede && !h(75, 0, 50.0).muede && h(75, 0, 30.0).muede && !h(75, -1, 30.0).muede, "tired only late, and never while behind");
    }
    #[test]
    fn trockenlauf_schreibt_nie() {
        let mut m = spielbar();
        let mut a = Ausfuehrer::default();
        a.beobachten(&mut m);
        let vorher = stand(&mut m);
        let auf = |schreiben| Auftrag { kopf: "k".into(), seite: 1, kader: KADER.to_vec(), ohne_werte: false, werte: vec![(F::Regler, 2, 8), (F::Anweisung, 3, 13)], stufe: Some(1), wechsel: Some((9, 13, "Wechsel".into())), schreiben, ..Default::default() };
        let z = a.auftrag(&mut m, &auf(false)).join("\n");
        assert!(z.contains("würde jetzt: Abwehrlinie 3 → 8") && z.contains("Angriffsstufe 2 → 3") && z.contains("würde jetzt: Wechsel"), "{z}");
        assert!(!z.contains("Abwehr 2"), "13 is his first instruction already: {z}");
        assert!(m.zahl == 0 && stand(&mut m) == vorher);
        // allowed: written; back to the kick-off plan: only what CalcioM changed
        let z = a.auftrag(&mut m, &auf(true)).join("\n");
        assert!(z.contains("geschrieben und zurückgelesen"), "{z}");
        let f = feld(F::Regler, 0, 3);
        for k in [LESEKOPIE, SCHREIBKOPIE] { m.n.setzen(puffer_ab(1) + k + f.ab as u64, &[9]); }
        a.auftrag(&mut m, &Auftrag { werte: vec![], stufe: Some(0), ..auf(true) });
        let x = seite(&mut m, 0x2000_0000, 1).unwrap();
        assert_eq!((x.lese.wert(&feld(F::Regler, 0, 2)), x.lese.wert(&f)), (Ok(3), Ok(9)), "FL27's own change stays");
        // our own side: no sliders, whatever is in it
        let n = m.zahl;
        let z = a.auftrag(&mut m, &Auftrag { seite: 0, ohne_werte: true, ..auf(true) }).join("\n");
        assert!(m.zahl == n && !z.contains("Abwehrlinie") && z.contains("Angriffsstufe 2 → 3"), "{z}");
        // the home side's attack level was in play, the away side's is back where it started: neither moves the other
        assert!(!a.auftrag(&mut m, &Auftrag { werte: vec![], ohne_werte: true, stufe: None, ..auf(true) }).join("\n").contains("Angriffsstufe"));
        // a failed write ends it for this match
        m.kaputt = Some(m.zahl + 1);
        assert!(a.auftrag(&mut m, &auf(true)).join("\n").contains("gestoppt"));
        let n = m.zahl;
        assert!(a.auftrag(&mut m, &auf(true)).join("\n").contains("würde jetzt: Abwehrlinie") && m.zahl == n);
        // a sub in FL27's list shows up in the log
        m.n.setzen(puffer_ab(0) + SCHREIBKOPIE + WECHSEL as u64, &1u32.to_le_bytes());
        assert_eq!(a.beobachten(&mut m), ["Wechsel-Liste Heim: Art 0 geht 255 kommt 255"]);
    }
    #[test]
    fn bank_entscheidet_mit_abstand() {
        let c = karriere();
        let k = vom_typ(&c, "pragmatisch"); // roh
        let (mut mk, ab) = (Merker::default(), g("abstand") as u32);
        assert!((1..=45).all(|m| c.gegner_live(k, &lage(m, -1), &mut mk).is_none()), "the first half stays as it is");
        assert!(c.gegner_live(k, &lage(50, 0), &mut mk).is_none(), "level: nothing to do");
        let e = c.gegner_live(k, &lage(60, -1), &mut mk).expect("behind from his minute on");
        assert!(e.stufe > 0 && !e.werte.is_empty() && e.werte.len() <= 11, "{e:?}");
        assert!(e.werte.iter().all(|(a, i, v)| match a { F::Regler => [0, 2, 3].contains(i) && (1..=10).contains(v), F::Schalter => *i < 7 && *v < 2, _ => *v == 13 }));
        // an equaliser right after: he waits, then goes back to his plan
        assert!((61..60 + ab).all(|m| c.gegner_live(k, &lage(m, 0), &mut mk).is_none()));
        let e = c.gegner_live(k, &lage(60 + ab, 0), &mut mk).unwrap();
        assert!(e.werte.is_empty() && e.stufe == 0);
        // a red card does not wait
        assert!(c.gegner_live(k, &Lage { rot: [1, 0], ..lage(61 + ab, 0) }, &mut mk).is_some_and(|e| e.stufe < 0));
        // never more than allowed in a match, whatever the score does
        let (mut mk, mut n) = (Merker::default(), 0);
        for m in 46..=95 { n += c.gegner_live(k, &lage(m, if m / 3 % 2 == 0 { -1 } else { 1 }), &mut mk).is_some() as u32; }
        assert!(n >= 2 && n <= g("hoechstens") as u32, "{n}");
    }
    #[test]
    fn typ_und_lage_zaehlen() {
        // the rule without the plans of the break (kidenkt.rs)
        let mut c = karriere();
        c.set_feature("ki_halbzeit", false);
        let erste = |k: usize, f: &dyn Fn(Lage) -> Lage| { let mut mk = Merker::default(); (46..=95).find(|&m| c.gegner_live(k, &f(lage(m, -1)), &mut mk).is_some()).unwrap() };
        let (starr, prag) = (vom_typ(&c, "starr"), vom_typ(&c, "pragmatisch")); // roh
        assert!(erste(starr, &|l| l) > erste(prag, &|l| l));
        assert!(erste(starr, &|l| Lage { abstand: 20.0, heim: true, ..l }) < erste(starr, &|l| l), "a favourite at home is in a hurry");
        // the change of the break is found, and kept afterwards
        let mut mk = Merker::default();
        assert_eq!(erste(prag, &|l| l), 46);
        c.gegner_live(prag, &lage(47, -1), &mut mk).unwrap();
        assert!((48..g("schluss_ab") as u32).all(|m| c.gegner_live(prag, &lage(m, -1), &mut mk).is_none()));
        assert!(c.gegner_live(prag, &lage(g("schluss_ab") as u32, -1), &mut mk).is_some_and(|e| e.stufe == 2), "all in at the end");
        // tired legs once
        let mut mk = Merker::default();
        assert!(c.gegner_live(starr, &Lage { kraft: Some(30.0), ..lage(72, 0) }, &mut mk).is_some());
        assert!(c.gegner_live(starr, &Lage { kraft: Some(90.0), ..lage(80, 0) }, &mut mk).is_none());
    }
    /// The plans of the break in FL27: clubs answer differently, and a plan holds until the score or the closing stage ends it.
    #[test]
    fn halbzeitplan_in_fl27() {
        let c = karriere();
        let clubs: Vec<usize> = c.world.leagues[c.world.clubs[c.own].league].teams.iter().copied().filter(|&k| k != c.own).collect();
        let mut stufen = std::collections::HashSet::new();
        for &k in &clubs { for diff in [-1, 0, 1] { for druck in [-0.6, 0.0, 0.6] {
            let lage = |m: u32, d: i32| Lage { druck, ..lage(m, d) };
            let mut mk = Merker::default();
            let plan = c.gegner_live(k, &lage(47, diff), &mut mk).map(|e| e.stufe);
            stufen.insert((diff, plan));
            assert!(diff <= 0 || plan != Some(1), "nobody opens up in front");
            assert!((48..54).all(|m| c.gegner_live(k, &lage(m, diff), &mut mk).is_none()), "kept after the window");
        } } }
        assert!([-1, 0].iter().all(|d| stufen.iter().filter(|x| x.0 == *d).count() >= 2), "{stufen:?}");
    }
    #[test]
    fn eigenes_team_nur_plan_b() {
        let mut c = karriere();
        let mut mk = Merker::default();
        assert!((1..=90).all(|m| c.eigen_live(m, -3, &mut mk).is_none()), "never unasked");
        c.plan_b = crate::game::PlanB { an: true, minute: 60, wenn: 0, mentalitaet: 1 };
        assert!(c.eigen_live(59, -1, &mut mk).is_none());
        assert_eq!(c.eigen_live(60, -1, &mut mk), Some(1));
        assert!(c.eigen_live(61, -1, &mut mk).is_none(), "once");
        assert!(c.eigen_live(61, 1, &mut Merker::default()).is_none(), "ahead: not his condition");
    }
    /// One switch, on for everyone: also in a save with the two earlier test switches on, or neither. Off from now on stays off.
    #[test]
    fn ein_schalter_standard_an() {
        for alt in [vec![], vec!["+gegner_pause_fl27", "+gegner_satz2"], vec!["+gegner_live_fl27"]] { // roh
            let mut c = karriere();
            c.aus = alt.into_iter().map(String::from).collect();
            assert!(c.gegner_live_an() && !c.halbzeitplan_an() && !c.feature("live_wechsel"), "our own subs stay a test"); // roh
            c.set_feature("gegner_fl27", false); // roh
            let c: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
            assert!(!c.gegner_live_an() && !c.halbzeitplan_an());
        }
    }
    /// No helper, an old one or one without its right: not ready, and no error.
    #[cfg(unix)]
    #[test]
    fn ohne_passenden_helfer_nicht_bereit() {
        assert!(include_str!("fl27taktik.rs").contains(KENNZEICHEN));
        assert!(darf_ptrace("Name:\tx\nCapEff:\t0000000000080000\n") && !darf_ptrace("CapEff:\t0000000000000000\n") && !darf_ptrace(""));
        assert!(direkt_erlaubt(None) && direkt_erlaubt(Some("0\n")) && !direkt_erlaubt(Some("1\n")));
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("calciom-helfer-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("calciom-speicher");
        assert!(!helfer_bereit(&p), "missing");
        for (text, was) in [("cat", "old"), (&format!("# {KENNZEICHEN}\ncat"), "new without the right")] {
            std::fs::write(&p, format!("#!/bin/sh\n{text}\n")).unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            assert!(!helfer_bereit(&p), "{was}");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }
}
