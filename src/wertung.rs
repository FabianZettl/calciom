//! CalcioM rating (Fabian 04.12.): an own formula for the overall that is SHOWN (Settings › Features › player comparison).
//! A player's role is his FL27 playing style; the overall is the weighted mean of the abilities that count for it.
//! Display only: simulation, market value, wages, AI, line-ups and development keep using Player.ovr (FL27).
use crate::world::{Player, World};
use std::sync::atomic::{AtomicBool, Ordering};

/// Short names of the 25 abilities in pesdb::ATTRS order (the keys of the rule file).
const KURZ: [&str; 25] = ["OffAw", "BallCtl", "Drib", "Tight", "LowP", "LoftP", "Fin", "Head", "PK", "Curl", "Speed", "Acc", "KickP", "Jump", "Phys", "Bal", "Stam", "DefAw", "BallW", "Aggr", "GKAw", "GKCat", "GKCl", "GKRef", "GKReach"]; // roh

static AN: AtomicBool = AtomicBool::new(false);
static WAHL: AtomicBool = AtomicBool::new(false);
/// The CalcioM formula is shown (false: the FL27 value, the default).
pub fn an() -> bool { AN.load(Ordering::Relaxed) }
pub fn setzen(x: bool) { AN.store(x, Ordering::Relaxed) }
/// The formula as chosen; it is shown only while the career has the feature spielervergleich on (Fabian 04.12.: the
/// switch belongs to that feature), the frame sets `an` from both.
pub fn gewaehlt() -> bool { WAHL.load(Ordering::Relaxed) }
pub fn waehlen(x: bool) { WAHL.store(x, Ordering::Relaxed); setzen(x) }
/// The saved choice ("calciom" or "fl27"); a missing file means FL27.
pub fn datei() -> std::path::PathBuf { crate::game::save_dir().join("../gesamtwert.txt") } // roh
pub fn laden() { waehlen(std::fs::read_to_string(datei()).is_ok_and(|t| t.trim() == "calciom")); } // roh
pub fn speichern(x: bool) {
    waehlen(x);
    let _ = std::fs::create_dir_all(crate::game::save_dir());
    let _ = std::fs::write(datei(), if x { "calciom" } else { "fl27" }); // roh
}

/// The playing styles of the game (Player.style) in a fixed order, keeper to striker: a role is a style (Fabian 04.12.),
/// a role index is a place in this list. 0 (balanced) is no role of its own.
pub const STILE: [u8; 21] = [17, 16, 15, 9, 10, 12, 11, 21, 8, 20, 7, 14, 5, 6, 4, 18, 19, 2, 1, 3, 13];
/// The styles the game allows on a position (spielstile.toml).
pub fn erlaubt(pos: &str) -> Vec<u8> { crate::taktik9::spielstile(pos) }
/// The weights of style 0..=21 (spielideen.toml [spielstil.N], shared with the tactics' stars), summing to 1.
pub fn gewichte(stil: u8) -> &'static [f32; 25] {
    static T: std::sync::OnceLock<Vec<[f32; 25]>> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| (0..22u8).map(|n| {
        let mut w = [0.0f32; 25];
        for (k, x) in crate::regeln::wert_oder("spielideen", &format!("spielstil.{n}.gewichte")).and_then(|v| v.as_object()).into_iter().flatten() { // roh
            if let Some(i) = crate::entwicklung::NAMEN.iter().position(|m| m == k) { w[i] = x.as_f64().unwrap_or(0.0) as f32; }
        }
        let s: f32 = w.iter().sum::<f32>().max(1e-6);
        w.map(|x| x / s)
    }).collect());
    t.get(stil as usize).unwrap_or(&t[0])
}
/// The value (0–99) of player `p` in style `s`: the weighted mean of the abilities that count for it.
/// His FL27 value without abilities.
pub fn stilwert(p: &Player, s: u8) -> f32 {
    if p.attrs.len() != 25 { return p.ovr; }
    gewichte(s).iter().zip(&p.attrs).map(|(a, b)| a * b).sum()
}
/// His value in style `s` on slot `slot`: the role value less what the game takes for a position he does not play fully.
pub fn rollenwert_platz(p: &Player, slot: &str, s: u8) -> f32 { (stilwert(p, s) - crate::world::pos_penalty(&p.pos, slot)).clamp(1.0, 99.0) }
/// Today's change on top of it in CalcioM's own match simulation (World::eff: fitness, morale, form, self-confidence,
/// team spirit), not what FL27 shows: FL27 only gets the form bonus, written into the abilities (see `fl27`).
pub fn heute(w: &World, p: usize, slot: &str) -> f32 { let pl = &w.players[p]; w.eff(p, slot) - (pl.ovr - crate::world::pos_penalty(&pl.pos, slot)) }
/// FL27's cut for a position he does not fully play, by his position level in Player.bin (`pp`): natural (2)
/// none, learned (1) 4, not his (0) 10 (user report 20.12.: Bruno Fernandes, AMF, model 89 at DMF, FL27 79).
/// Without position levels (demo world) the misfit penalty of the match simulation.
pub const FL27_ABZUG_GELERNT: f32 = 4.0;
pub const FL27_ABZUG_FREMD: f32 = 10.0;
pub fn fl27_abzug(p: &Player, slot: &str) -> f32 {
    if p.pos == slot { return 0.0; }
    if p.pp.len() != 13 { return crate::world::pos_penalty(&p.pos, slot); }
    match p.pp[crate::pesdb::pos_index(slot) as usize] { 2.. => 0.0, 1 => FL27_ABZUG_GELERNT, _ => FL27_ABZUG_FREMD }
}
/// The overall FL27 shows for him on this slot: the rating model on the abilities CalcioM writes (form bonus
/// included), at the slot's position, less FL27's cut for a position he does not fully play (`fl27_abzug`).
pub fn fl27(p: &Player, slot: &str) -> Option<f32> {
    (p.attrs.len() == 25).then(|| (crate::pesdb::ovr(&crate::world::attrs_mit_zuschlag(p), crate::pesdb::pos_index(slot)) - fl27_abzug(p, slot)).round().clamp(1.0, 99.0))
}
/// His style is one the game allows on his position (0, balanced, is none).
pub fn stil_passt(p: &Player) -> bool { p.style != 0 && erlaubt(&p.pos).contains(&p.style) }
/// The allowed style of his position he fills best; the first allowed without abilities.
pub fn empfohlen(p: &Player) -> u8 {
    let e = erlaubt(&p.pos);
    if p.attrs.len() != 25 { return e.first().copied().unwrap_or(0); }
    e.into_iter().max_by(|a, b| stilwert(p, *a).total_cmp(&stilwert(p, *b))).unwrap_or(0)
}
/// The style his overall is rated in: his own when it fits his position, else the recommended one.
pub fn bewertet(p: &Player) -> u8 { if stil_passt(p) { p.style } else { empfohlen(p) } }
/// The CalcioM overall: his value in his style (`bewertet`); his FL27 value without abilities.
pub fn wert_spieler(p: &Player) -> f32 { stilwert(p, bewertet(p)) }
/// Each allowed style of his position with its value, best first (the profile's role fit).
pub fn rollen_werte(p: &Player) -> Vec<(u8, f32)> {
    let mut v: Vec<(u8, f32)> = erlaubt(&p.pos).into_iter().map(|s| (s, stilwert(p, s))).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v
}
/// The CalcioM value of player `p` of this world.
pub fn wert(w: &World, p: usize) -> f32 { wert_spieler(&w.players[p]) }
/// The overall to SHOW: FL27 by default, the CalcioM value when chosen.
pub fn anzeige(p: &Player) -> f32 { if an() { wert_spieler(p) } else { p.ovr } }
/// How far the shown overall lies from the FL27 value (for the scout's ranges).
pub fn versatz(p: &Player) -> f32 { anzeige(p).round() - p.ovr.round() }

// ---- Player comparison by CalcioM (Fabian 04.12., Einstellungen › Features › spielervergleich): the lists sort and
// filter by one ability, an ability group (wertegruppen.toml) or a role value. Display and comparison only, like above.

/// The ability groups of wertegruppen.toml: (id, ability indices), in the file's order.
pub fn wertegruppen() -> &'static Vec<(String, Vec<usize>)> {
    static T: std::sync::OnceLock<Vec<(String, Vec<usize>)>> = std::sync::OnceLock::new();
    T.get_or_init(|| crate::regeln::wert("wertegruppen", "gruppe").as_array().into_iter().flatten().map(|g| {
        let ix = g["werte"].as_array().into_iter().flatten().filter_map(|k| k.as_str().and_then(|k| KURZ.iter().position(|n| *n == k))).collect();
        (g["id"].as_str().unwrap_or_default().to_string(), ix)
    }).collect())
}
/// What the lists compare by: the overall as today, an ability group, the role value or one ability (pesdb::ATTRS index).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wahl { Gesamt, Gruppe(usize), Rolle, Wert(usize) }
/// The choices in the order of the selection: the overall, the groups, the role value, then every ability by group.
pub fn wahlen() -> Vec<Wahl> {
    let g = wertegruppen();
    let mut v = vec![Wahl::Gesamt];
    v.extend((0..g.len()).map(Wahl::Gruppe));
    v.push(Wahl::Rolle);
    v.extend(g.iter().flat_map(|x| x.1.iter().map(|&k| Wahl::Wert(k))));
    v
}
/// Can he play role `i` (STILE): the style is allowed on his main position or on a position he plays fully.
pub fn spielt_rolle(p: &Player, i: usize) -> bool {
    let Some(s) = STILE.get(i) else { return false };
    erlaubt(&p.pos).contains(s) || crate::pesdb::POS.iter().enumerate().any(|(k, ps)| p.pp.get(k).copied().unwrap_or(0) >= 2 && erlaubt(ps).contains(s))
}
/// The value (0–99) to compare player `p` by, with the role it belongs to (index in STILE) for the role value.
/// None: no abilities, a value the person does not know yet (`kennt`, bekannte_werte), or a role he cannot play.
/// `rolle`: None = his role (his style, `bewertet`), Some(i) = role i.
pub fn vergleichswert(p: &Player, kennt: &[bool], w: Wahl, rolle: Option<usize>) -> Option<(f32, Option<usize>)> {
    if p.attrs.len() != 25 { return None; }
    let k = |i: usize| kennt.get(i).copied().unwrap_or(false);
    match w {
        Wahl::Gesamt => None,
        Wahl::Wert(i) => k(i).then(|| (p.attrs[i], None)),
        Wahl::Gruppe(g) => {
            let ix = &wertegruppen().get(g)?.1;
            (!ix.is_empty() && ix.iter().all(|&i| k(i))).then(|| (ix.iter().map(|&i| p.attrs[i]).sum::<f32>() / ix.len() as f32, None))
        }
        Wahl::Rolle => {
            // the role weighs every ability (base share): only with all of them known
            if !(0..25).all(k) { return None; }
            let i = match rolle {
                Some(i) => { if !spielt_rolle(p, i) { return None; } i }
                None => STILE.iter().position(|s| *s == bewertet(p))?,
            };
            Some((stilwert(p, STILE[i]), Some(i)))
        }
    }
}
/// The sort key, higher first: players are grouped by role first (a role value is compared only within its role),
/// unknown values last.
pub fn sortwert(x: Option<(f32, Option<usize>)>) -> f32 { x.map_or(-1.0e9, |(w, r)| w - r.unwrap_or(0) as f32 * 1000.0) }

#[cfg(test)]
mod tests {
    use super::*;
    /// The formula is deterministic, a weighted mean of his values in his style, and FL27 is shown by default.
    /// The switch is global: the tests that touch it take turns.
    static SCHALTER: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[test]
    fn calciom_wertung_aus_den_werten_und_standard_fl27() {
        let _g = SCHALTER.lock().unwrap_or_else(|e| e.into_inner());
        let mut w = crate::world::testwelt(3);
        // the built-in world has no abilities: spread them around each player's value, deterministically
        for (k, p) in w.players.iter_mut().enumerate() {
            let b = p.ovr.clamp(45.0, 95.0);
            p.attrs = (0..25).map(|i| (b + ((k * 7 + i * 13) % 11) as f32 - 5.0).clamp(40.0, 99.0)).collect();
        }
        assert!(!an(), "Standard: FL27");
        let mit: Vec<usize> = (0..w.players.len()).filter(|&p| w.players[p].team >= 0).collect();
        let a: Vec<f32> = mit.iter().map(|&p| wert(&w, p)).collect();
        assert_eq!(a, mit.iter().map(|&p| wert(&w, p)).collect::<Vec<_>>(), "deterministisch");
        assert!(mit.iter().all(|&p| anzeige(&w.players[p]) == w.players[p].ovr), "ohne Umschalter zeigt die Anzeige FL27");
        assert!(!rollen_werte(&w.players[mit[0]]).is_empty());
        // a weighted mean of his values: the weights of every style sum to 1, the value lies within his values
        for s in 0..22u8 { assert!((gewichte(s).iter().sum::<f32>() - 1.0).abs() < 1e-4, "Stil {s}"); }
        for (&p, x) in mit.iter().zip(&a) {
            let at = &w.players[p].attrs;
            assert!(*x >= at.iter().cloned().fold(99.0, f32::min) - 1e-3 && *x <= at.iter().cloned().fold(0.0, f32::max) + 1e-3);
        }
        let mut z = w.players[mit[0]].clone();
        z.attrs = vec![50.0; 25];
        z.attrs[17] = 90.0; // defensive awareness counts for a destroyer, not for a goal poacher
        assert!(stilwert(&z, 9) > stilwert(&z, 1));
        // the overall is rated in his own style when it fits, else in the recommended one
        let mut q = w.players[mit[0]].clone();
        q.style = 0;
        assert_eq!(bewertet(&q), empfohlen(&q));
        assert!(erlaubt(&q.pos).contains(&empfohlen(&q)));
        for s in erlaubt(&q.pos) { q.style = s; assert_eq!(bewertet(&q), s); }
        // an old settings folder without the file shows FL27
        let _ = std::fs::remove_file(datei());
        laden();
        assert!(!an(), "alte Optionen: FL27");
    }
    /// The line-up card and its role list show the same number: his role value on his slot plus today's change (form,
    /// morale, fitness), the same change as in the FL27 matchday strength.
    #[test]
    fn karte_und_liste_gleiche_zahl() {
        let mut w = crate::world::testwelt(3);
        let i = w.players.iter().position(|p| p.pos == "CF").unwrap(); // roh
        w.players[i].attrs = (0..25).map(|k| 50.0 + k as f32).collect();
        let p = w.players[i].clone();
        for s in erlaubt("CF") { assert_eq!(rollenwert_platz(&p, "CF", s), stilwert(&p, s)); } // roh
        assert!(rollenwert_platz(&p, "CB", 1) < stilwert(&p, 1), "fremder Platz kostet"); // roh
        let ohne = heute(&w, i, "CF"); // roh
        assert!((rollenwert_platz(&p, "CF", 1) + ohne - (stilwert(&p, 1) + w.eff(i, "CF") - p.ovr)).abs() < 1e-3, "wie die Spieltagsstärke"); // roh
        w.players[i].form = 8.0;
        w.players[i].morale = 95.0;
        assert!(heute(&w, i, "CF") > ohne, "gute Form und Moral heben"); // roh
    }
    /// The card's FL27 number: his model overall at the slot with the form bonus in the abilities; none without abilities.
    #[test]
    fn fl27_wert_auf_dem_platz() {
        let w = crate::world::testwelt(3);
        let mut p = w.players.iter().find(|p| p.pos == "CF").unwrap().clone(); // roh
        p.attrs.clear();
        assert_eq!(fl27(&p, "CF"), None); // roh
        p.attrs = (0..25).map(|k| 50.0 + k as f32).collect();
        p.ovr = crate::pesdb::ovr(&p.attrs, crate::pesdb::pos_index(&p.pos));
        let z = crate::world::form_zuschlag(&p);
        assert!((fl27(&p, "CF").unwrap() - (p.ovr + z).round()).abs() <= 1.0, "Basis plus Form"); // roh
        let gk = crate::pesdb::ovr(&crate::world::attrs_mit_zuschlag(&p), crate::pesdb::pos_index("GK")); // roh
        assert_eq!(fl27(&p, "GK"), Some((gk - fl27_abzug(&p, "GK")).round().clamp(1.0, 99.0)), "am Platz bewertet"); // roh
    }
    /// FL27's cut by position level: none where he is natural, 4 where learned, 10 elsewhere; the simulation's without levels.
    #[test]
    fn fl27_abzug_fremde_position() {
        let mut p = crate::world::testwelt(3).players[0].clone();
        p.attrs = (0..25).map(|k| 50.0 + k as f32).collect();
        p.pos = "AMF".into(); // roh
        p.pp = vec![0; 13];
        for (s, l) in [("AMF", 2), ("CMF", 2), ("RMF", 1)] { p.pp[crate::pesdb::pos_index(s) as usize] = l; } // roh
        let modell = |p: &Player, s: &str, ab: f32| Some((crate::pesdb::ovr(&crate::world::attrs_mit_zuschlag(p), crate::pesdb::pos_index(s)) - ab).round().clamp(1.0, 99.0));
        for (s, ab) in [("AMF", 0.0), ("CMF", 0.0), ("RMF", 4.0), ("DMF", 10.0)] { assert_eq!(fl27(&p, s), modell(&p, s, ab), "{s}"); } // roh
        p.pp.clear();
        assert_eq!(fl27(&p, "DMF"), modell(&p, "DMF", crate::world::pos_penalty("AMF", "DMF")), "ohne Stufen"); // roh
    }
    /// An academy talent without a style gets the one of his position he fills best when promoted; a style stays.
    #[test]
    fn akademie_talent_bekommt_stil() {
        let mut c = crate::game::Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        let sq = c.squad();
        let (p, q) = (sq[0], sq[1]);
        for &x in &[p, q] { let pl = &mut c.world.players[x]; pl.youth = 1; pl.attrs = (0..25).map(|i| 50.0 + i as f32).collect(); }
        c.world.players[p].style = 0;
        let eigen = crate::taktik9::spielstile(&c.world.players[q].pos).last().copied().unwrap_or(0);
        c.world.players[q].style = eigen;
        c.promote(p);
        c.promote(q);
        let pl = &c.world.players[p];
        assert_eq!(pl.style, empfohlen(pl));
        assert!(erlaubt(&pl.pos).contains(&pl.style));
        assert_eq!(c.world.players[q].style, eigen, "ein Stil bleibt");
    }
    /// Display only: with the CalcioM formula shown, a week of the world plays exactly as with FL27's.
    #[test]
    fn umschalter_aendert_nur_die_anzeige() {
        let _g = SCHALTER.lock().unwrap_or_else(|e| e.into_inner());
        let lauf = |calciom: bool| {
            setzen(calciom);
            let mut c = crate::game::Career::new(crate::world::testwelt(9), 0, "Test");
            for p in c.squad() { let pl = &mut c.world.players[p]; pl.attrs = vec![pl.ovr.clamp(45.0, 90.0).round(); 25]; }
            for _ in 0..10 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.ultimatum = None; c.end_day().unwrap(); }
            setzen(false);
            c.world.players.iter().map(|p| (p.ovr, p.value, p.wage, p.team)).collect::<Vec<_>>()
        };
        assert!(lauf(false) == lauf(true), "Simulation, Marktwert und Gehalt unabhängig von der Anzeige");
    }

    /// The groups cover every ability exactly once; unknown values stay unknown; a chosen role only for those who play it;
    /// the best role groups the list by role.
    #[test]
    fn spielervergleich_gruppen_rollen_und_wissen() {
        let g = wertegruppen();
        assert_eq!(g.len(), 6);
        let mut alle: Vec<usize> = g.iter().flat_map(|x| x.1.clone()).collect();
        alle.sort();
        assert_eq!(alle, (0..25).collect::<Vec<_>>(), "jede Fähigkeit genau einmal");
        assert_eq!(wahlen().len(), 1 + 6 + 1 + 25);
        let w = crate::world::testwelt(3);
        let mut p = w.players.iter().find(|p| p.pos == "CF").unwrap().clone(); // roh
        p.attrs = (0..25).map(|i| 50.0 + i as f32).collect();
        p.pp = vec![0; 13];
        let alle_k = vec![true; 25];
        assert_eq!(vergleichswert(&p, &alle_k, Wahl::Wert(10), None), Some((60.0, None)));
        let tempo = g.iter().position(|x| x.0 == "athletik").unwrap(); // roh
        let m = g[tempo].1.iter().map(|&i| p.attrs[i]).sum::<f32>() / g[tempo].1.len() as f32;
        assert_eq!(vergleichswert(&p, &alle_k, Wahl::Gruppe(tempo), None), Some((m, None)));
        let mut teils = alle_k.clone();
        teils[10] = false;
        assert_eq!(vergleichswert(&p, &teils, Wahl::Wert(10), None), None, "unbekannt bleibt unbekannt");
        assert_eq!(vergleichswert(&p, &teils, Wahl::Gruppe(tempo), None), None);
        assert_eq!(vergleichswert(&p, &teils, Wahl::Rolle, None), None);
        let (wert, rolle) = vergleichswert(&p, &alle_k, Wahl::Rolle, None).unwrap();
        let r = rolle.unwrap();
        assert!(erlaubt("CF").contains(&STILE[r]), "seine Rolle aus seiner Position"); // roh
        assert!((30.0..=99.0).contains(&wert));
        let tw = STILE.iter().position(|x| *x == 17).unwrap();
        assert_eq!(vergleichswert(&p, &alle_k, Wahl::Rolle, Some(tw)), None, "keine fremde Rolle");
        let ss = STILE.iter().position(|x| *x == 5).unwrap();
        assert!(vergleichswert(&p, &alle_k, Wahl::Rolle, Some(ss)).is_none());
        p.pp[crate::pesdb::pos_index("SS") as usize] = 2; // roh
        assert!(vergleichswert(&p, &alle_k, Wahl::Rolle, Some(ss)).is_some(), "voll gespielte Nebenposition zählt");
        // grouped by role: a weaker player of the first role sorts above a stronger one of a later role
        assert!(sortwert(Some((60.0, Some(0)))) > sortwert(Some((90.0, Some(1)))));
        assert!(sortwert(Some((90.0, Some(0)))) > sortwert(Some((60.0, Some(0)))));
        assert!(sortwert(None) < sortwert(Some((1.0, Some(STILE.len() - 1)))));
    }

    /// Check list for Fabian before main (run by hand on a COPY of a career): winners and losers against FL27 and the
    /// top 10 of each style. CALCIOM_SPIELSTAND=<copy .json> cargo test --release wertung_liste -- --ignored --nocapture
    #[test]
    #[ignore]
    fn wertung_liste() {
        let Ok(f) = std::env::var("CALCIOM_SPIELSTAND") else { return }; // roh
        let c = crate::game::load(std::path::Path::new(&f)).unwrap();
        let mit: Vec<&Player> = c.world.players.iter().filter(|p| p.team >= 0 && p.attrs.len() == 25).collect();
        let verein = |p: &Player| c.world.clubs[p.team as usize].name.clone();
        let mut d: Vec<(f32, &Player)> = mit.iter().filter(|p| p.ovr >= 75.0).map(|p| (wert_spieler(p) - p.ovr, *p)).collect();
        d.sort_by(|a, b| b.0.total_cmp(&a.0));
        let zeile = |x: &(f32, &Player)| println!("{:+5.1}  {:<28} {:<22} {:<4} FL27 {:.0} CalcioM {:.1}  Stil {}{}", x.0, x.1.name, verein(x.1), x.1.pos, x.1.ovr, wert_spieler(x.1), x.1.style, if stil_passt(x.1) { "" } else { " (unpassend)" }); // roh
        let n = d.len() as f32;
        println!("Spieler mit Verein und Werten: {}; ab FL27 75: {}; mittlere Abweichung {:+.1}", mit.len(), d.len(), d.iter().map(|x| x.0).sum::<f32>() / n); // roh
        println!("\n== Gewinner (ab FL27 75)"); // roh
        d.iter().take(20).for_each(zeile);
        println!("\n== Verlierer (ab FL27 75)"); // roh
        d.iter().rev().take(20).for_each(zeile);
        for s in STILE {
            let mut v: Vec<&&Player> = mit.iter().filter(|p| p.style == s).collect();
            let m = v.iter().map(|p| stilwert(p, s) - p.ovr).sum::<f32>() / v.len().max(1) as f32;
            v.sort_by(|a, b| stilwert(b, s).total_cmp(&stilwert(a, s)));
            println!("\n== Stil {s}: {} Spieler, Rollenwert minus FL27 im Mittel {m:+.1} (nur zur Info)", v.len()); // roh
            for p in v.iter().take(10) { println!("{:5.1}  {:<28} {:<22} {:<4} FL27 {:.0}", stilwert(p, s), p.name, verein(p), p.pos, p.ovr); } // roh
        }
    }
}
