//! How a player behaves on the pitch: which actions he looks for more or less often than others in his position
//! (verhalten.toml). His type says what he tries, his abilities say how well it goes (statistik.rs), and the figures of a
//! match come from both.
use crate::statistik::{F_ABGEF, F_DRIBB, F_FLANK, F_PROGL, F_SCHLUESSEL, F_SCHUSS, F_STRAF, F_TACKL, NF};
use crate::world::{MatchResult, World};
use crate::taktik9::Taktik9;
use std::borrow::Cow;
use std::sync::OnceLock;

pub type Neigung = [f32; NF];
struct Cfg { typ: Vec<Neigung>, breite: f32, typen: usize, streuung: f32, exponent: Neigung, abgleich: Vec<(String, Neigung)>, erfolg: [Option<(f32, f32, f32)>; NF], tor: (f32, f32), vorlage: (f32, f32), rolle: (f32, f32), lage: Lage }
/// verhalten.toml [spiellage] and [gegenspieler]: ahead, behind, a man down, a man up.
struct Lage { faktor: [Neigung; 4], mitgehen: f32, mitarbeiten: f32, gegen: (f32, f32), ueblich: Vec<(String, [f32; 2])> }
fn cfg() -> &'static Cfg {
    static C: OnceLock<Cfg> = OnceLock::new();
    C.get_or_init(|| {
        let f = |k: &str| crate::regeln::f("verhalten", k); // roh
        let typ = crate::wertung::typen_liste().iter().map(|t| zeile(crate::regeln::wert("verhalten", &format!("typ.{}", t.id)))).collect(); // roh
        Cfg { typ, breite: f("mischung.breite"), typen: f("mischung.typen") as usize, streuung: f("mischung.streuung"), exponent: zeile(crate::regeln::wert("verhalten", "ausfuehrung.exponent")), // roh
            abgleich: zeilen("abgleich"), // roh
            erfolg: familien().map(|n| crate::regeln::wert_oder("verhalten", &format!("erfolg.{n}")).map(|v| { let z = |i: usize| v[i].as_f64().unwrap() as f32; (z(0), z(1), z(2)) })), // roh
            tor: (f("tore.schuss"), f("tore.staerke")), vorlage: (f("tore.schluessel"), f("tore.staerke_vorlage")),
            rolle: (f("taktik.rolle"), f("taktik.freiheit")),
            lage: Lage {
                faktor: ["fuehrung", "rueckstand", "unterzahl", "ueberzahl"].map(|k| familien().map(|n| crate::regeln::wert("verhalten", &format!("spiellage.{k}"))[n].as_f64().unwrap_or(1.0) as f32)), // roh
                mitgehen: f("spiellage.mitgehen"), mitarbeiten: f("spiellage.mitarbeiten"), gegen: (f("gegenspieler.anteil"), f("gegenspieler.menge")),
                ueblich: zeilen_zwei("gegenspieler.ueblich"), // roh
            } } // roh
    })
}
fn zeile(v: &serde_json::Value) -> Neigung { std::array::from_fn(|i| v[i].as_f64().unwrap_or(1.0) as f32) }

/// The names of the families in their order (statistik.toml).
fn familien() -> [&'static str; NF] { let v = crate::regeln::wert("statistik", crate::id("familien")); std::array::from_fn(|i| v[i].as_str().unwrap()) }
/// A line of numbers per position group.
fn zeilen(k: &str) -> Vec<(String, Neigung)> { crate::regeln::wert("verhalten", k).as_object().unwrap().iter().map(|(g, v)| (g.clone(), zeile(v))).collect() } // roh

fn zeilen_zwei(k: &str) -> Vec<(String, [f32; 2])> { crate::regeln::wert("verhalten", k).as_object().unwrap().iter().map(|(g, v)| (g.clone(), std::array::from_fn(|i| v[i].as_f64().unwrap() as f32))).collect() } // roh

/// How often he tries something, from his abilities: only a little more when he is good at it. The factor keeps every
/// position at the volume it always had; then the exponent per family. None: the old way, or no abilities.
pub fn menge(w: &World, p: usize, slot: &str) -> Option<(Neigung, Neigung)> {
    let pl = &w.players[p];
    if w.verhalten == 0 || pl.attrs.len() != 25 { return None; }
    let (c, gr) = (cfg(), crate::scoutbericht::gruppe(slot));
    Some((c.abgleich.iter().find(|x| x.0 == gr).map_or([1.0; NF], |x| x.1), c.exponent))
}
/// Base and slopes of an action's success where they differ from statistik.toml.
pub fn erfolg(f: usize) -> Option<(f32, f32, f32)> { cfg().erfolg[f] }
/// How much more or less often than others of his position he is where the goals are, and gives the pass before one: the
/// factors on his weight as scorer and as the man who sets a goal up. The number of goals has nothing to do with it.
pub fn torneigung(w: &World, p: usize, slot: &str, t: &Tafel) -> (f32, f32) {
    let Some(n) = (w.verhalten > 0).then(|| neigung(w, p, slot, t)).flatten() else { return (1.0, 1.0) };
    let c = cfg();
    let mix = |(anteil, staerke): (f32, f32), a: usize, b: usize| (anteil * n[a] + (1.0 - anteil) * n[b]).powf(staerke);
    (mix(c.tor, F_SCHUSS, F_STRAF), mix(c.vorlage, F_SCHLUESSEL, F_FLANK))
}

/// What a type looks for, per action (1 as usual for the position).
pub fn typ_neigung(t: u8) -> &'static Neigung { &cfg().typ[t as usize] }
/// How far a player's own habits still scatter beside his type.
pub fn streuung() -> f32 { cfg().streuung }

/// What a plan asks for: how much it wants each type (in points of how well a player fills it), how much the role counts beside
/// his own nature, and the factors on the team's actions.
#[derive(Clone)]
pub struct Tafel { pub wunsch: Vec<f32>, pub rolle: f32, pub team: Neigung }
impl Tafel {
    pub fn aus(k: &Taktik9) -> Tafel {
        let bonus = crate::regeln::f("gegner", "rollen.bonus");
        let wunsch = crate::wertung::typen_liste().iter().map(|t| bonus * crate::spielertypen::wuensche(k, crate::id("typen"), &t.id)).collect();
        let (anteil, freiheit) = cfg().rolle;
        let mut team = [1.0; NF];
        for (regler, je) in crate::regeln::wert("verhalten", "taktik.regler").as_object().unwrap() { // roh
            for (n, x) in je.as_object().unwrap() { if let Some(i) = familien().iter().position(|f| f == n) { team[i] += x.as_f64().unwrap() as f32 * (k.r(regler) as f32 - 3.0); } }
        }
        let h = crate::regeln::f("verhalten", "taktik.hoechstens"); // roh
        Tafel { wunsch, rolle: (anteil - freiheit * (k.r("freiheit") as f32 - 3.0)).clamp(0.0, 1.0), team: team.map(|x| x.clamp(1.0 - h, 1.0 + h)) } // roh
    }
}
/// What the coach of `club` asks for against `gegner`: in our match both plans as they are, else his style.
pub fn tafel(w: &World, club: usize, gegner: usize) -> Cow<'_, Tafel> {
    static T: OnceLock<Vec<Tafel>> = OnceLock::new();
    if let Some(s) = w.spielplan.as_ref().filter(|s| s.iter().all(|x| x.0 == club || x.0 == gegner)) { return Cow::Borrowed(&s.iter().find(|x| x.0 == club).unwrap_or(&s[0]).1); }
    let stil = if club < w.clubs.len() { w.trainer_stil(club) } else { crate::taktik9::FREI };
    Cow::Borrowed(&T.get_or_init(|| (0..crate::taktik9::IDEEN.len()).map(|i| Tafel::aus(&Taktik9::aus_idee(i))).collect())[stil])
}

/// A stretch of a match in which nothing changes: from, to (minutes), and per side the goals ahead and the men more.
struct Abschnitt { von: f32, bis: f32, tore: [i32; 2], mann: [i32; 2] }
fn abschnitte(res: &MatchResult) -> Vec<Abschnitt> {
    let ereignisse = || res.events.iter().filter(|e| matches!(e.kind, 0 | 1 | 3 | 5));
    let mut grenzen: Vec<u8> = ereignisse().map(|e| e.min.min(90)).chain([0, 90]).collect();
    grenzen.sort_unstable();
    grenzen.dedup();
    grenzen.windows(2).map(|g| {
        let n = |side: u8, rot: bool| ereignisse().filter(|e| e.side == side && e.min <= g[0] && if rot { e.kind == 3 } else { e.kind <= 1 }).count() as i32;
        let (t, r) = (n(0, false) - n(1, false), n(1, true) - n(0, true));
        Abschnitt { von: g[0] as f32, bis: g[1] as f32, tore: [t, -t], mann: [r, -r] }
    }).collect()
}
/// One man for `verteilung`: his side, when he was on (from, to), the share of it he really played, his weight per action,
/// and his position group.
pub struct Mann<'a> { pub side: u8, pub von: f32, pub bis: f32, pub anteil: f32, pub gewicht: Neigung, pub gruppe: &'a str }
/// How the actions of a match fall to its players, each as a share of what his team does in a whole match: stretch by
/// stretch among those on the pitch, more or less with the score and the men (verhalten.toml [spiellage]). Then per side how much
/// the state of play moves the team's number of each action.
pub fn verteilung(res: &MatchResult, m: &[Mann]) -> (Vec<Neigung>, [Neigung; 2]) {
    let l = &cfg().lage;
    let (mut aus, mut team) = (vec![[0.0; NF]; m.len()], [[0.0; NF]; 2]);
    for a in abschnitte(res) {
        let lang = (a.bis - a.von) / 90.0;
        for s in 0..2usize {
            let mut je = [lang; NF];
            for (an, k) in [(a.tore[s] > 0, 0), (a.tore[s] < 0, 1), (a.mann[s] < 0, 2), (a.mann[s] > 0, 3)] { if an { for (x, y) in je.iter_mut().zip(&l.faktor[k]) { *x *= y; } } }
            for (x, y) in team[s].iter_mut().zip(&je) { *x += y; }
            // behind, the men at the back join in; ahead, those up front help out
            let mit = |x: &Mann, f: usize| {
                let hinten = matches!(x.gruppe, "iv" | "av" | "dm"); // roh
                if a.tore[s] < 0 && hinten && [F_PROGL, F_DRIBB, F_FLANK, F_STRAF].contains(&f) { l.mitgehen } else if a.tore[s] > 0 && !hinten && [F_TACKL, F_ABGEF].contains(&f) { l.mitarbeiten } else { 1.0 }
            };
            let da: Vec<(usize, &Mann)> = m.iter().enumerate().filter(|(_, x)| x.side as usize == s && x.von <= a.von && x.bis >= a.bis).collect();
            for f in 0..NF {
                let w = |x: &Mann| x.gewicht[f] * x.anteil * mit(x, f);
                let summe: f32 = da.iter().map(|x| w(x.1)).sum();
                if summe > 0.0 { for (i, x) in &da { aus[*i][f] += je[f] * w(x) / summe; } }
            }
        }
    }
    (aus, team)
}
/// The places a man meets most.
pub fn gegenueber(slot: &str) -> &'static [&'static str] {
    match slot { "LB" => &["RWF", "RMF"], "RB" => &["LWF", "LMF"], "LWF" | "LMF" => &["RB", "RMF"], "RWF" | "RMF" => &["LB", "LMF"], "CB" => &["CF", "SS"], "CF" | "SS" => &["CB"], "DMF" => &["AMF", "SS", "CMF"], "AMF" => &["DMF", "CMF"], "CMF" => &["CMF", "DMF", "AMF"], _ => &[] } // roh
}
/// What a man of this position has in tackling and in dribbling on average, as a share of his team's mean.
pub fn ueblich(slot: &str) -> [f32; 2] { let gr = crate::scoutbericht::gruppe(slot); cfg().lage.ueblich.iter().find(|x| x.0 == gr).map_or([1.0; 2], |x| x.1) }
/// How much the man opposite counts for the success of a duel (the rest: the whole team), and how a better one moves how often it is tried.
pub fn gegenspieler() -> (f32, f32) { cfg().lage.gegen }

/// Where he plays in this match; a goalkeeper is one wherever he stands, and nobody else is.
pub fn platz<'a>(w: &'a World, res: &'a MatchResult, p: usize) -> &'a str {
    let pos = w.players[p].pos.as_str();
    res.platz(p).filter(|s| *s != "GK" && pos != "GK").unwrap_or(pos) // roh
}

/// What he leans to on this slot, 1 as usual for the position: his nature, that is his best type mixed with those he fills
/// nearly as well, and the role he plays there: ours as chosen, everyone else as his coach wants him. None without
/// abilities: then only the position counts.
pub fn neigung(w: &World, p: usize, slot: &str, t: &Tafel) -> Option<Neigung> {
    let pl = &w.players[p];
    if pl.attrs.len() != 25 { return None; }
    let v = crate::wertung::typen_passung(pl, slot);
    let n = natur(&v)?;
    let unser = !pl.profil.typ.is_empty() || w.standards_eigen.is_some_and(|s| s.0 as i32 == pl.team);
    let rolle = if unser { crate::wertung::gewaehlter_typ(pl, slot).or(v.first().map(|x| x.0)) } else { crate::spielertypen::trainer_typ(&v, |x| t.wunsch[x as usize]) };
    let r = &cfg().typ[rolle? as usize];
    Some(std::array::from_fn(|f| (1.0 - t.rolle) * n[f] + t.rolle * r[f]))
}
/// His nature from how well he fills each type (best first).
fn natur(v: &[(u8, f32)]) -> Option<Neigung> {
    let c = cfg();
    let oben = v.first()?.1;
    let (mut n, mut summe) = ([0.0; NF], 0.0);
    for &(t, x) in v.iter().take(c.typen) {
        let g = ((x - oben) / c.breite).exp();
        summe += g;
        for (a, b) in n.iter_mut().zip(&c.typ[t as usize]) { *a += g * b; }
    }
    Some(n.map(|x| x / summe))
}

/// Where the figures of a season come from: CalcioM's simulation, FL27, or the simulation of before the types counted.
pub const SIMULIERT: u8 = 0;
pub const FL27: u8 = 1;
pub const VORHER: u8 = 2;
/// One season of a player from one source: his actions with their minutes (statistik.rs indices). Only matches really played,
/// never projected figures.
#[derive(serde::Serialize, serde::Deserialize, Clone, Default, Debug, PartialEq)]
pub struct Aktionen { #[serde(rename = "s")] pub season: u32, #[serde(rename = "q", default)] pub quelle: u8, pub st: crate::statistik::Stat } // roh
/// Files a match in the players' archives; seasons older than `archiv.saisons` go.
pub fn archivieren(w: &mut World, res: &MatchResult) {
    if res.stat.is_empty() { return; }
    static N: OnceLock<u32> = OnceLock::new();
    let (season, bleiben) = (w.season, *N.get_or_init(|| crate::regeln::f("verhalten", "archiv.saisons") as u32)); // roh
    let quelle = if res.fl27.is_some() { FL27 } else if w.verhalten > 0 { SIMULIERT } else { VORHER };
    for (p, s) in &res.stat {
        let v = &mut w.players[*p].profil.archiv;
        let i = v.iter().position(|x| (x.season, x.quelle) == (season, quelle)).unwrap_or_else(|| { v.retain(|x| x.season + bleiben > season); v.push(Aktionen { season, quelle, st: vec![] }); v.len() - 1 });
        crate::statistik::add(&mut v[i].st, s);
    }
}
impl crate::game::Career {
    /// A career from before the types counted changes over with a new season, and only with a copy of its save: without one
    /// it plays on as before and tries again a season later.
    pub(crate) fn spielweise_umstellen(&mut self) {
        if self.world.verhalten > 0 { return; }
        let pfad = self.save_path();
        if pfad.exists() { if let Err(e) = crate::game::einmal_sichern(&pfad, "vor-spielweise.json") { crate::fl27::log(&format!("Spielweise nicht umgestellt, keine Sicherung: {e}")); return; } } // roh
        self.world.verhalten = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Player;
    /// A left winger with every ability at 70 but those given.
    fn spieler(werte: &[(usize, f32)]) -> Player {
        let mut p = crate::world::testwelt(3).players.iter().find(|p| p.pos == "LWF").unwrap().clone(); // roh
        p.attrs = vec![70.0; 25];
        for &(i, x) in werte { p.attrs[i] = x; }
        p
    }
    /// Every type has its line with a sane number per action, and no line belongs to nobody.
    #[test]
    fn tabelle_vollstaendig() {
        let t = crate::regeln::wert("verhalten", "typ").as_object().unwrap(); // roh
        assert_eq!(t.len(), crate::wertung::typen_liste().len());
        for x in crate::wertung::typen_liste() {
            let v = t.get(&x.id).unwrap_or_else(|| panic!("{}", x.id)).as_array().unwrap();
            assert!(v.len() == NF && v.iter().all(|x| x.as_f64().is_some_and(|x| (0.4..=2.5).contains(&x))), "{}", x.id);
        }
    }
    #[test]
    fn typ_bestimmt_die_neigung() {
        use crate::statistik::{F_DRIBB, F_PAESSE, F_SCHLUESSEL};
        let dribbler = natur(&crate::wertung::typen_passung(&spieler(&[(2, 90.0), (3, 90.0), (11, 85.0), (12, 85.0)]), "LWF")).unwrap(); // roh
        let passer = natur(&crate::wertung::typen_passung(&spieler(&[(4, 90.0), (1, 85.0), (5, 85.0), (0, 80.0)]), "LWF")).unwrap(); // roh
        assert!(dribbler[F_DRIBB] > 1.3 * passer[F_DRIBB], "{dribbler:?} {passer:?}");
        assert!(passer[F_PAESSE] > 1.2 * dribbler[F_PAESSE] && passer[F_SCHLUESSEL] > 1.1 * dribbler[F_SCHLUESSEL]);
        // no abilities known: only his position counts
        let w = crate::world::testwelt(3);
        assert!(neigung(&w, 0, &w.players[0].pos, &tafel(&w, 0, 1)).is_none());
    }
    /// Our career with abilities for everybody (70 each) and `n` home matches of ours; what player `p` did in all of them.
    fn spiele(c: &mut crate::game::Career, p: usize, n: usize) -> crate::statistik::Stat {
        let mut s = vec![0; crate::statistik::N];
        for k in 0..n {
            let own = Some((c.own, c.formation, c.xi.clone(), 0));
            let r = c.world.play(c.own, 1 + k % 17, 0, own, None);
            if let Some(x) = r.stat.iter().find(|x| x.0 == p) { crate::statistik::add(&mut s, &x.1); }
        }
        s
    }
    fn karriere() -> (crate::game::Career, usize) {
        let mut c = crate::game::Career::new(crate::world::testwelt(5), 0, "Test"); // roh
        for p in &mut c.world.players { p.attrs = vec![70.0; 25]; }
        c.standards_setzen();
        c.auto_lineup();
        c.xi = c.current_xi().iter().map(|x| x.1).collect();
        let p = c.current_xi().iter().find(|x| matches!(x.0.as_str(), "LWF" | "LMF" | "RWF" | "RMF")).unwrap().1; // roh
        (c, p)
    }
    fn je90(s: &crate::statistik::Stat, i: usize) -> f32 { crate::statistik::pro90(s, i).unwrap() }
    #[test]
    fn dribbler_65_und_90() {
        use crate::statistik::{get, DRIBB, DRIBB_OK};
        // the same man otherwise, then two who are dribblers by nature: each as much better at it as at the rest
        for sonst in [[70.0, 70.0], [45.0, 70.0]] {
        let je = [(65.0, sonst[0]), (90.0, sonst[1])].map(|(wert, rest)| {
            let (mut c, p) = karriere();
            c.world.players[p].attrs = vec![rest; 25];
            let slot = c.current_xi().iter().find(|x| x.1 == p).unwrap().0.clone();
            for i in [2, 3, 11] { c.world.players[p].attrs[i] = wert; }
            let t = crate::wertung::moegliche(&c.world.players[p], &slot).find(|&t| crate::wertung::typen_liste()[t as usize].id == "dribbling_winger").unwrap(); // roh
            c.typ_waehlen(p, Some(t));
            let s = spiele(&mut c, p, 400);
            (je90(&s, DRIBB), get(&s, DRIBB_OK) as f32 / get(&s, DRIBB) as f32)
        });
        eprintln!("dribbles per 90 and their success, 65 and 90: {je:?}");
        assert!((0.8..=1.25).contains(&(je[1].0 / je[0].0)), "both try it about as often: {je:?}");
        assert!(je[1].1 > je[0].1 + 0.12, "the better one gets past clearly more often: {je:?}");
        }
    }
    #[test]
    fn zwei_rollen_andere_zahlen() {
        use crate::statistik::{DRIBB, PAESSE};
        let je = ["dribbling_winger", "wide_playmaker"].map(|id| { // roh
            let (mut c, p) = karriere();
            let slot = c.current_xi().iter().find(|x| x.1 == p).unwrap().0.clone();
            let t = crate::wertung::moegliche(&c.world.players[p], &slot).find(|&t| crate::wertung::typen_liste()[t as usize].id == id).unwrap();
            c.typ_waehlen(p, Some(t));
            let s = spiele(&mut c, p, 200);
            (je90(&s, DRIBB), je90(&s, PAESSE))
        });
        eprintln!("dribbles and passes per 90 as dribbling winger and wide playmaker: {je:?}");
        assert!(je[0].0 > 1.2 * je[1].0 && je[1].1 > 1.1 * je[0].1, "{je:?}");
    }
    /// Behind a team crosses more than ahead, a man down it passes less, and the shares of a match without events add up to one.
    #[test]
    fn spiellage_verschiebt_die_aktionen() {
        use crate::statistik::{F_FLANK, F_PAESSE};
        use crate::world::MatchEvent;
        let m = |side: u8, gruppe: &'static str| Mann { side, von: 0.0, bis: 90.0, anteil: 1.0, gewicht: [1.0; NF], gruppe };
        let elf = || (0..2u8).flat_map(|s| (0..10).map(move |i| m(s, if i < 4 { "av" } else { "fl" }))).collect::<Vec<_>>(); // roh
        let e = |min, side, kind| MatchEvent { min, side, kind, pid: 999, pid2: None };
        let ruhig = verteilung(&MatchResult::default(), &elf());
        for s in 0..2 { for f in 0..NF { assert!((ruhig.0[s * 10..s * 10 + 10].iter().map(|x| x[f]).sum::<f32>() - 1.0).abs() < 1e-3 && (ruhig.1[s][f] - 1.0).abs() < 1e-3); } }
        let tor = verteilung(&MatchResult { events: vec![e(10, 0, 0)], ..Default::default() }, &elf());
        assert!(tor.1[1][F_FLANK] > 1.05 && tor.1[0][F_FLANK] < 0.95);
        assert!(tor.0[10][F_FLANK] > tor.0[19][F_FLANK], "the full-back joins in");
        let rot = verteilung(&MatchResult { events: vec![e(45, 0, 3)], ..Default::default() }, &elf());
        assert!(rot.1[0][F_PAESSE] < 0.95 && rot.1[1][F_PAESSE] > 1.05);
    }
    /// A save from before plays on in the old way, changes over with the next season and leaves one copy; its archive names the source.
    #[test]
    fn alter_spielstand_stellt_zur_neuen_saison_um() {
        let (mut c, p) = karriere();
        assert_eq!(c.world.verhalten, 1, "a new career has it at once");
        c.save_name = format!("spielweise-{}", std::process::id()); // roh
        c.save().unwrap();
        let pfad = c.save_path();
        let mut v: serde_json::Value = serde_json::from_slice(&std::fs::read(&pfad).unwrap()).unwrap();
        v["world"].as_object_mut().unwrap().remove("verhalten").unwrap(); // roh
        std::fs::write(&pfad, v.to_string()).unwrap();
        let mut d = crate::game::load(&pfad).unwrap();
        assert!(d.world.verhalten == 0 && d.world.players.iter().all(|p| p.profil.archiv.is_empty()));
        let spiel = |d: &mut crate::game::Career| { let own = Some((d.own, d.formation, d.xi.clone(), 0)); let r = d.world.play(d.own, 1, 0, own, None); d.world.apply_stats(&r, "liga"); r }; // roh
        spiel(&mut d);
        d.saisonwechsel(0);
        let kopie = crate::game::save_dir().join("sicherungen").join(format!("{}.vor-spielweise.json", d.save_name)); // roh
        assert!(d.world.verhalten == 1 && std::fs::read(&kopie).unwrap() == std::fs::read(&pfad).unwrap());
        d.auto_lineup();
        d.xi = d.current_xi().iter().map(|x| x.1).collect();
        let r = spiel(&mut d);
        let mut alle: Vec<u8> = d.world.players.iter().flat_map(|p| p.profil.archiv.iter().map(|x| x.quelle)).collect();
        alle.sort_unstable();
        alle.dedup();
        assert_eq!(alle, [SIMULIERT, VORHER]);
        let (q, s) = &r.stat[0];
        assert_eq!(&d.world.players[*q].profil.archiv.last().unwrap(), &&Aktionen { season: d.world.season, quelle: SIMULIERT, st: s.clone() });
        d.save().unwrap();
        assert_eq!(crate::game::load(&pfad).unwrap().world.players[p].profil.archiv, d.world.players[p].profil.archiv);
    }
}
