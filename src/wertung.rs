//! CalcioM rating (Fabian 04.12.): an own formula for the overall that is SHOWN (Settings › Features › player comparison).
//! A player's role is his FL27 playing style; the overall is the weighted mean of the abilities that count for it.
//! Display only: simulation, market value, wages, AI, line-ups and development keep using Player.ovr (FL27).
use crate::world::{Player, World};
use std::sync::atomic::{AtomicU8, Ordering};

/// Short names of the 25 abilities in pesdb::ATTRS order (the keys of the rule file).
const KURZ: [&str; 25] = ["OffAw", "BallCtl", "Drib", "Tight", "LowP", "LoftP", "Fin", "Head", "PK", "Curl", "Speed", "Acc", "KickP", "Jump", "Phys", "Bal", "Stam", "DefAw", "BallW", "Aggr", "GKAw", "GKCat", "GKCl", "GKRef", "GKReach"]; // roh

/// The overall that is shown (Settings › Display): FL27's number (default), the CalcioM formula, or FL27's calculation
/// without its floor of 40 and stretched below 60 (gesamtwert.toml), so weak clubs and leagues look weak.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Skala { Fl27, CalcioM, Untere }
const SKALEN: [(Skala, &str); 3] = [(Skala::Fl27, "fl27"), (Skala::CalcioM, "calciom"), (Skala::Untere, "lower")]; // roh

#[cfg(not(test))]
static JETZT: AtomicU8 = AtomicU8::new(0);
// the tests run side by side: each has its own scale, or one that switches changes the numbers of another
#[cfg(test)]
thread_local! { static JETZT: AtomicU8 = const { AtomicU8::new(0) }; }
#[cfg(not(test))]
fn mit_jetzt<R>(f: impl FnOnce(&AtomicU8) -> R) -> R { f(&JETZT) }
#[cfg(test)]
fn mit_jetzt<R>(f: impl FnOnce(&AtomicU8) -> R) -> R { JETZT.with(f) }
static WAHL: AtomicU8 = AtomicU8::new(0);
pub fn skala() -> Skala { SKALEN[mit_jetzt(|j| j.load(Ordering::Relaxed)) as usize].0 }
/// The CalcioM formula is shown.
pub fn an() -> bool { skala() == Skala::CalcioM }
/// The scale for realistic lower leagues is shown.
pub fn untere() -> bool { skala() == Skala::Untere }
/// Runs `f` with the scale `x` shown, then the scale is as before.
pub fn mit_skala<R>(x: Skala, f: impl FnOnce() -> R) -> R { let alt = skala(); setzen(x); let r = f(); setzen(alt); r }
pub fn setzen(x: Skala) { mit_jetzt(|j| j.store(x as u8, Ordering::Relaxed)) }
/// The scale as chosen; the CalcioM formula is shown only while the career has the feature spielervergleich on (Fabian
/// 04.12.: it belongs to that feature), the frame sets `skala` from both.
pub fn gewaehlt() -> Skala { SKALEN[WAHL.load(Ordering::Relaxed) as usize].0 }
pub fn waehlen(x: Skala) { WAHL.store(x as u8, Ordering::Relaxed); setzen(x) }
/// The scale of a saved or given name; anything else means FL27.
pub fn skala_aus(t: &str) -> Skala { SKALEN.iter().find(|s| s.1 == t.trim()).map_or(Skala::Fl27, |s| s.0) }
/// The saved choice ("fl27", "calciom" or "lower"); a missing file means FL27.
pub fn datei() -> std::path::PathBuf { crate::game::save_dir().join("../gesamtwert.txt") } // roh
pub fn laden() { waehlen(skala_aus(&std::fs::read_to_string(datei()).unwrap_or_default())); }
pub fn speichern(x: Skala) {
    waehlen(x);
    let _ = std::fs::create_dir_all(crate::game::save_dir());
    let _ = std::fs::write(datei(), SKALEN[x as usize].1);
}
/// Where the stretch starts and how strong it is (gesamtwert.toml).
fn streckung() -> (f32, f32) {
    static T: std::sync::OnceLock<(f32, f32)> = std::sync::OnceLock::new();
    *T.get_or_init(|| { let f = |k: &str| crate::regeln::f("gesamtwert", &format!("untere_ligen.{k}")); (f("ab"), f("faktor")) }) // roh
}
/// An FL27 overall without the floor of 40 on the scale for realistic lower leagues.
pub fn gestreckt(x: f32) -> f32 { let (ab, faktor) = streckung(); if x >= ab { x } else { (ab - (ab - x) * faktor).max(1.0) } }
/// How many points on the shown scale one point of Player.ovr is worth at the shown value `v`.
pub fn je_punkt(v: f32) -> f32 { let (ab, faktor) = streckung(); if untere() && v < ab { faktor } else { 1.0 } }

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
/// FL27's calculation for him on this slot with the abilities `attrs`, without its floor of 40; none without abilities.
pub fn fl27_mit(p: &Player, attrs: &[f32], slot: &str) -> Option<f32> {
    let i = crate::pesdb::pos_index;
    (attrs.len() == 25).then(|| crate::pesdb::fl27_ungekappt(attrs, p.profil.koerper[4].saturating_sub(1), i(&p.pos), &p.pp, i(slot)).min(99) as f32)
}
/// Such a number as shown: cut off at 40 as in the game, or on the scale for lower leagues.
fn gezeigt(x: f32) -> f32 { if untere() { gestreckt(x).round() } else { x.max(40.0) } }
/// The overall the game itself shows for him on this slot now: from exactly the values CalcioM writes (form bonus included).
pub fn im_spiel(p: &Player, slot: &str) -> Option<f32> { fl27_mit(p, &crate::world::attrs_mit_zuschlag(p), slot).map(|x| x.max(40.0)) }
/// The same number on the scale shown.
pub fn fl27(p: &Player, slot: &str) -> Option<f32> { fl27_mit(p, &crate::world::attrs_mit_zuschlag(p), slot).map(gezeigt) }
/// The same without the form bonus.
pub fn fl27_basis(p: &Player, slot: &str) -> Option<f32> { fl27_mit(p, &p.attrs, slot).map(gezeigt) }
/// "FL27 shows 40": with the scale for lower leagues the number the game shows for him on this slot.
pub fn spiel_hinweis(p: &Player, slot: &str) -> Option<String> { im_spiel(p, slot).filter(|_| untere()).map(|x| crate::tf!("ui.wertung.im_spiel", format!("{x:.0}"))) }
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
pub fn anzeige(p: &Player) -> f32 { if an() { wert_spieler(p) } else { fl27_basis(p, &p.pos).unwrap_or(p.ovr) } }
/// The overall to show on this slot today, with the form bonus: FL27's own number, with the CalcioM value his plus the bonus.
pub fn jetzt_auf(p: &Player, slot: &str) -> f32 { fl27(p, slot).filter(|_| !an()).unwrap_or_else(|| anzeige(p) + crate::world::form_zuschlag(p)) }
pub fn jetzt(p: &Player) -> f32 { jetzt_auf(p, &p.pos) }
/// The style he plays on this slot: his own when the game allows it there, else the allowed one he fills best.
pub fn stil_auf(p: &Player, slot: &str) -> u8 {
    let st = erlaubt(slot);
    if st.contains(&p.style) || st.is_empty() { p.style } else { st.into_iter().max_by(|a, b| stilwert(p, *a).total_cmp(&stilwert(p, *b))).unwrap_or(0) }
}
/// The number on his line-up card on this slot, also in the weekly report: with the CalcioM overall his role value plus
/// today's change; with FL27 (default) the overall FL27 itself shows for him there.
pub fn karte(w: &World, p: usize, slot: &str) -> f32 {
    let pl = &w.players[p];
    if an() && pl.attrs.len() == 25 { (rollenwert_platz(pl, slot, stil_auf(pl, slot)) + heute(w, p, slot)).clamp(1.0, 99.0) } else { fl27(pl, slot).unwrap_or_else(|| w.eff(p, slot)) }
}
/// Such a number with the points off for neighbours he does not know yet (eingespielt.rs).
pub fn mit_abzug(wert: f32, ab: f32) -> f32 { (wert - ab * je_punkt(wert)).max(1.0) }
/// The same number without today's form.
pub fn karte_basis(p: &Player, slot: &str) -> f32 {
    if an() && p.attrs.len() == 25 { rollenwert_platz(p, slot, stil_auf(p, slot)) } else { fl27_basis(p, slot).unwrap_or(p.ovr - crate::world::pos_penalty(&p.pos, slot)) }
}
/// FL27's number with form on his main position before the floor and the scale: kept from one weekly report to the next.
pub fn woche_roh(p: &Player) -> Option<f32> { fl27_mit(p, &crate::world::attrs_mit_zuschlag(p), &p.pos) }
/// The change of the card's number since such a kept one; none with the CalcioM overall, where tiredness moves the card too.
pub fn woche_schritt(p: &Player, vorher: f32) -> Option<f32> { woche_roh(p).filter(|_| !an() && vorher > 0.0).map(|x| gezeigt(x) - gezeigt(vorher)) }
/// A value on the scale of Player.ovr (potential, scout's estimate, an earlier strength) on the scale shown: moved by the
/// same distance as his overall; on the scale for lower leagues it goes through the scale itself, in whole points like him.
pub fn auf_skala(p: &Player, x: f32) -> f32 {
    match fl27_mit(p, &p.attrs, &p.pos) {
        Some(roh) if untere() => gestreckt(x.round() + roh - p.ovr.round()).round(),
        // the game's floor lifts him to 40, not what he can become
        Some(roh) if !an() && roh < 40.0 => (x + roh - p.ovr.round()).max(40.0),
        _ => x + anzeige(p).round() - p.ovr.round(),
    }
}
/// A kept FL27 value of an earlier week or season (Player.ovr of then) on the scale shown today.
pub fn frueher(p: &Player, ovr: f32) -> f32 { if an() { ovr } else { auf_skala(p, ovr) } }
/// A change `d` of Player.ovr in points of the scale shown.
// shortcut: the slope at today's value, a change across the start of the stretch is a point off; use auf_skala on both ends then
pub fn schritt(p: &Player, d: f32) -> f32 { d * je_punkt(anzeige(p)) }
/// The potential as shown.
pub fn potenzial(p: &Player) -> f32 { auf_skala(p, p.pot) }
/// The overall shown of someone without abilities (the other clubs' youngsters), from a strength like Player.ovr.
pub fn ohne_werte(x: f32) -> f32 { match skala() { Skala::Fl27 => x.max(40.0), Skala::CalcioM => x, Skala::Untere => gestreckt(x) } }
/// Best first by the overall shown, then by Player.ovr (lists that show the number).
pub fn beste_zuerst(a: &Player, b: &Player) -> std::cmp::Ordering { anzeige(b).total_cmp(&anzeige(a)).then(b.ovr.total_cmp(&a.ovr)) }
/// A club's strength as SHOWN: the rule of World::club_level (the best 16 without the youth) with the players' shown values.
pub fn verein(w: &World, c: usize) -> f32 {
    let mut o: Vec<f32> = w.clubs[c].squad.iter().map(|&p| &w.players[p]).filter(|p| p.youth == 0).map(anzeige).collect();
    o.sort_by(|a, b| b.total_cmp(a));
    o.iter().take(16).sum::<f32>() / o.len().clamp(1, 16) as f32
}
/// The mean of an eleven (slot, player, strength in the simulation) as shown: FL27's numbers on the slots, with the CalcioM
/// formula the simulation's.
pub fn elf(w: &World, xi: &[(String, usize, f32)]) -> f32 { xi.iter().map(|x| platzwert(w, x)).sum::<f32>() / xi.len().max(1) as f32 }
/// One of them.
pub fn platzwert(w: &World, x: &(String, usize, f32)) -> f32 { fl27(&w.players[x.1], &x.0).filter(|_| !an()).unwrap_or(x.2) }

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
        assert!(mit.iter().all(|&p| { let pl = &w.players[p]; Some(anzeige(pl)) == fl27_basis(pl, &pl.pos) }), "ohne Umschalter zeigt die Anzeige FL27");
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
    /// FL27's own calculation (read from FL_2027.exe) for the four kinds of position: main, natural, learned, strange.
    #[test]
    fn fl27_wert_auf_dem_platz() {
        let w = crate::world::testwelt(3);
        let mut p = w.players.iter().find(|p| p.pos == "CF").unwrap().clone(); // roh
        p.attrs.clear();
        assert_eq!(fl27(&p, "CF"), None); // roh
        p.attrs = (0..25).map(|k| 50.0 + k as f32).collect();
        p.pos = "AMF".into(); // roh
        p.pp = vec![0; 13];
        for (s, l) in [("AMF", 2), ("CMF", 2), ("RMF", 1)] { p.pp[crate::pesdb::pos_index(s) as usize] = l; } // roh
        p.form = 0.0; p.morale = 60.0; p.fit = 100.0;
        assert_eq!(crate::world::form_zuschlag(&p), 0.0);
        p.profil.koerper[4] = 3;
        let e: Vec<f32> = ["AMF", "CMF", "RMF", "DMF"].iter().map(|s| fl27(&p, s).unwrap()).collect(); // roh
        assert_eq!(e, [50.0, 46.0, 45.0, 46.0]);
        assert_eq!(anzeige(&p), e[0]);
        p.profil.koerper[4] = 1;
        assert_eq!(fl27(&p, "RMF"), Some(44.0), "der schwache Fuß zählt"); // roh
        p.form = -5.0;
        assert!(jetzt(&p) < anzeige(&p));
        assert_eq!(jetzt(&p), fl27(&p, "AMF").unwrap(), "Bank und Karte sind dieselbe Zahl"); // roh
    }
    /// The weekly report names the numbers of the line-up card (main position) of the same day, on every scale, also after
    /// a confirmed run; the change of the week is the step between the numbers of two reports.
    #[test]
    fn wochenbilanz_nennt_die_zahlen_der_karte() {
        let _g = SCHALTER.lock().unwrap_or_else(|e| e.into_inner());
        for skala in [Skala::Fl27, Skala::CalcioM, Skala::Untere] {
            setzen(skala);
            let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
            let kader: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].youth == 0).collect();
            for (k, &p) in kader.iter().enumerate() {
                let pl = &mut c.world.players[p];
                pl.attrs = (0..25).map(|i| (pl.ovr + ((k * 7 + i * 13) % 11) as f32 - 5.0).clamp(40.0, 95.0)).collect();
                pl.ovr = crate::pesdb::ovr(&pl.attrs, crate::pesdb::pos_index(&pl.pos)).clamp(30.0, 99.0);
            }
            let (mut zeilen, mut dauer) = (0, 0);
            let mut vorher: Vec<f32> = vec![];
            for woche in 0..4 {
                for (k, &p) in kader.iter().enumerate() {
                    let ps = &mut c.world.players[p].ps;
                    ps.dyn_z = [3.4, -3.4, 1.6, 4.6][(k + woche) % 4];
                    // a run about to be confirmed
                    ps.dyn_tage = if (k + woche) % 4 == 0 { 200 } else { 0 };
                }
                c.world.day += 7;
                c.world.recover_all();
                c.inbox.clear();
                c.entwicklung_woche();
                let text = c.inbox.iter().find(|m| m.title == crate::inhalt::t("ui.ent.woche.titel")).expect("Wochenbilanz").body.clone();
                assert!(text.contains(&crate::date::long(c.world.season, c.world.day)), "the day the numbers are from");
                let jetzt: Vec<f32> = kader.iter().map(|&p| karte(&c.world, p, &c.world.players[p].pos)).collect();
                for (k, &p) in kader.iter().enumerate() {
                    let pl = &c.world.players[p];
                    let b = format!("{:.0}", karte_basis(pl, &pl.pos));
                    if let Some(z) = text.lines().find(|z| z.starts_with(&format!("• {} ", pl.name))) {
                        let d = z[format!("• {} ", pl.name).len()..].split(' ').next().unwrap().to_string();
                        let mit = crate::tf!("ui.ent.woche.zeile", &pl.name, &d, format!("{:.0}", jetzt[k]), &b);
                        let ohne = crate::tf!("ui.ent.woche.zeile_basis", &pl.name, &d, &b);
                        assert!(z.contains(&mit) || (jetzt[k].round() == karte_basis(pl, &pl.pos).round() && z.contains(&ohne)), "{skala:?}: {z} | Karte {}, Basis {b}", jetzt[k]);
                        if woche > 0 && skala != Skala::CalcioM { assert_eq!(d.replace('−', "-").parse::<f32>().unwrap(), jetzt[k] - vorher[k], "{skala:?}: {z}"); }
                        zeilen += 1;
                    }
                    if text.contains(&crate::tf!("ui.ent.woche.dauer_hoch", &pl.name, &b)) { dauer += 1; }
                }
                vorher = jetzt;
            }
            setzen(Skala::Fl27);
            assert!(zeilen > 10 && dauer > 0, "{skala:?}: {zeilen} Zeilen, {dauer} bestätigte Läufe");
        }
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
    /// The scale for lower leagues: FL27's numbers from 60 up, below stretched, continuous and in the same order; the
    /// default stays FL27's number; the potential never falls below the overall; old settings files keep their meaning.
    #[test]
    fn untere_ligen_gestreckt() {
        let _g = SCHALTER.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!([gestreckt(99.0), gestreckt(60.0), gestreckt(50.0), gestreckt(40.0), gestreckt(0.0)], [99.0, 60.0, 44.0, 28.0, 1.0]);
        assert!((gestreckt(60.0) - gestreckt(59.99)).abs() < 0.1, "stetig");
        setzen(Skala::Fl27);
        assert_eq!([ohne_werte(33.0), ohne_werte(70.0)], [40.0, 70.0], "other clubs' youngsters");
        setzen(Skala::Untere);
        assert_eq!([ohne_werte(33.0), ohne_werte(70.0)], [gestreckt(33.0), 70.0]);
        let w = crate::world::testwelt(3);
        let mut v = vec![];
        for (k, p) in w.players.iter().enumerate().take(4000) {
            let mut p = p.clone();
            let b = 40.0 + (k % 45) as f32;
            p.attrs = (0..25).map(|i| (b + ((k * 7 + i * 13) % 11) as f32 - 5.0).clamp(40.0, 99.0)).collect();
            p.ovr = crate::pesdb::ovr(&p.attrs, crate::pesdb::pos_index(&p.pos));
            p.pot = p.ovr + (k % 9) as f32;
            let roh = fl27_mit(&p, &p.attrs, &p.pos).unwrap();
            setzen(Skala::Fl27);
            let spiel = crate::pesdb::fl27_gesamt(&p.attrs, p.profil.koerper[4].saturating_sub(1), crate::pesdb::pos_index(&p.pos), &p.pp, crate::pesdb::pos_index(&p.pos)).min(99) as f32;
            assert_eq!(anzeige(&p), spiel, "Standard: die Zahl des Spiels");
            assert_eq!(spiel_hinweis(&p, &p.pos), None);
            assert!(potenzial(&p).round() >= spiel);
            assert_eq!(auf_skala(&p, p.ovr.round() + 30.0), roh + 30.0, "the floor does not lift the potential");
            setzen(Skala::Untere);
            let x = anzeige(&p);
            assert_eq!(im_spiel(&p, &p.pos), Some(jetzt_im_spiel(&p)));
            if roh >= 60.0 { assert_eq!(x, roh); } else { assert!(x < roh); }
            assert!(potenzial(&p).round() >= x, "Potenzial {} unter Stärke {x}", potenzial(&p));
            assert_eq!(auf_skala(&p, p.ovr), x);
            v.push((roh, x));
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(v.windows(2).all(|q| (q[0].0 < q[1].0) == (q[0].1 < q[1].1) || q[1].1 == 1.0), "Reihenfolge bleibt");
        assert!(v.iter().any(|q| q.0 < 40.0) && v.iter().any(|q| q.0 > 60.0));
        setzen(Skala::Fl27);
        for (t, x) in [("fl27", Skala::Fl27), ("calciom\n", Skala::CalcioM), ("lower", Skala::Untere), ("", Skala::Fl27), ("?", Skala::Fl27)] { assert_eq!(skala_aus(t), x); } // roh
    }
    fn jetzt_im_spiel(p: &Player) -> f32 { crate::pesdb::fl27_gesamt(&crate::world::attrs_mit_zuschlag(p), p.profil.koerper[4].saturating_sub(1), crate::pesdb::pos_index(&p.pos), &p.pp, crate::pesdb::pos_index(&p.pos)).min(99) as f32 }
    /// A club's shown strength is the mean of its best 16 grown-ups as shown, and with FL27's numbers never below 40.
    #[test]
    fn verein_auf_der_skala_der_spieler() {
        let _g = SCHALTER.lock().unwrap_or_else(|e| e.into_inner());
        let mut w = crate::world::testwelt(3);
        for p in w.players.iter_mut() { p.attrs = vec![41.0; 25]; p.youth = 0; }
        let jung = w.clubs[0].squad[0];
        w.players[jung].attrs = vec![90.0; 25];
        w.players[jung].youth = 19;
        assert!((40.0..45.0).contains(&verein(&w, 0)), "{}", verein(&w, 0));
        setzen(Skala::Untere);
        let u = verein(&w, 0);
        setzen(Skala::Fl27);
        assert!(u < 35.0, "{u}");
    }
    /// Display only: with the CalcioM formula or the lower leagues' scale shown, a week of the world plays exactly as with FL27's.
    #[test]
    fn umschalter_aendert_nur_die_anzeige() {
        let _g = SCHALTER.lock().unwrap_or_else(|e| e.into_inner());
        let lauf = |skala: Skala| {
            setzen(skala);
            let mut c = crate::game::Career::new(crate::world::testwelt(9), 0, "Test");
            for p in c.squad() { let pl = &mut c.world.players[p]; pl.attrs = vec![pl.ovr.clamp(45.0, 90.0).round(); 25]; }
            for _ in 0..10 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.ultimatum = None; c.end_day().unwrap(); }
            setzen(Skala::Fl27);
            c.world.players.iter().map(|p| (p.ovr, p.value, p.wage, p.team)).collect::<Vec<_>>()
        };
        let fl27 = lauf(Skala::Fl27);
        for x in [Skala::CalcioM, Skala::Untere] { assert!(fl27 == lauf(x), "Simulation, Marktwert und Gehalt unabhängig von der Anzeige: {x:?}"); }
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
