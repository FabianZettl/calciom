//! CalcioM rating (Fabian 04.12.): an own formula for the overall that is SHOWN (Settings › Features › player comparison).
//! The overall is the weighted mean of what counts on his position and in the player type he fills best (wertung.toml).
//! Display only: simulation, market value, wages, AI, line-ups and development keep using Player.ovr (FL27).
use crate::world::{Player, World};
use std::sync::atomic::{AtomicU8, Ordering};

/// Short names of the 25 abilities in pesdb::ATTRS order (the keys of the rule file).
const KURZ: [&str; 25] = ["OffAw", "BallCtl", "Drib", "Tight", "LowP", "LoftP", "Fin", "Head", "PK", "Curl", "Speed", "Acc", "KickP", "Jump", "Phys", "Bal", "Stam", "DefAw", "BallW", "Aggr", "GKAw", "GKCat", "GKCl", "GKRef", "GKReach"]; // roh

/// The overall that is shown (Settings › Display): FL27's number, the CalcioM formula (the standard since 26.12.), or FL27's calculation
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
/// The place in SKALEN of the person's choice; past its end: never chosen.
static WAHL: AtomicU8 = AtomicU8::new(u8::MAX);
pub fn skala() -> Skala { SKALEN[mit_jetzt(|j| j.load(Ordering::Relaxed)) as usize].0 }
/// The CalcioM formula is shown.
pub fn an() -> bool { skala() == Skala::CalcioM }
/// The scale for realistic lower leagues is shown.
pub fn untere() -> bool { skala() == Skala::Untere }
pub fn setzen(x: Skala) { mit_jetzt(|j| j.store(x as u8, Ordering::Relaxed)) }
/// The scale the person chose; None: never chosen.
pub fn gewaehlt() -> Option<Skala> { SKALEN.get(WAHL.load(Ordering::Relaxed) as usize).map(|s| s.0) }
/// The scale to show for the open career (the frame sets `skala` from it). Without a choice CalcioM's formula is the
/// standard, for every career (Fabian 29.12.). The formula is shown only while the career has the feature spielervergleich on
/// (Fabian 04.12.: it belongs to that feature).
pub fn fuer(wahl: Option<Skala>, c: Option<&crate::game::Career>) -> Skala {
    match wahl.unwrap_or(Skala::CalcioM) {
        Skala::CalcioM if c.is_some_and(|c| !c.feature(crate::id("spielervergleich"))) => Skala::Fl27,
        x => x,
    }
}
pub fn waehlen(x: Skala) { WAHL.store(x as u8, Ordering::Relaxed); setzen(x) }
/// The scale of a saved or given name; anything else means FL27.
pub fn skala_aus(t: &str) -> Skala { SKALEN.iter().find(|s| s.1 == t.trim()).map_or(Skala::Fl27, |s| s.0) }
/// The saved choice ("fl27", "calciom" or "lower"); a missing file means never chosen (`fuer`).
pub fn datei() -> std::path::PathBuf { crate::game::save_dir().join("../gesamtwert.txt") } // roh
pub fn laden() {
    match std::fs::read_to_string(datei()) { Ok(t) => waehlen(skala_aus(&t)), Err(_) => { WAHL.store(u8::MAX, Ordering::Relaxed); setzen(fuer(None, None)); } }
}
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
/// The two tables of the CalcioM scale (gesamtwert.toml [calciom]): raw value to shown value, Player.ovr to its typical raw value.
fn tafeln() -> &'static [Vec<(f32, f32)>; 2] {
    static T: std::sync::OnceLock<[Vec<(f32, f32)>; 2]> = std::sync::OnceLock::new();
    T.get_or_init(|| ["calciom.kurve", "calciom.typisch"].map(|k| crate::regeln::wert("gesamtwert", k).as_array().into_iter().flatten().map(|p| (p[0].as_f64().unwrap_or(0.0) as f32, p[1].as_f64().unwrap_or(0.0) as f32)).collect())) // roh
}
/// Straight lines through the points of table `t`, the end ones go on; `rueck`: from the second number to the first.
fn linear(t: usize, x: f32, rueck: bool) -> f32 {
    let p = |i: usize| { let (a, b) = tafeln()[t][i]; if rueck { (b, a) } else { (a, b) } };
    let n = tafeln()[t].len();
    let i = (1..n - 1).find(|&i| x < p(i).0).unwrap_or(n - 1);
    let ((a, b), (c, d)) = (p(i - 1), p(i));
    b + (x - a) * (d - b) / (c - a)
}
/// What position `pos` gets on the raw value `x` before the curve (wertung.toml), so no position stands above the others on
/// the whole.
fn ausgleich(pos: &str, x: f32) -> f32 {
    static T: std::sync::OnceLock<Vec<(f32, f32)>> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| crate::pesdb::POS.iter().map(|n| { let v = crate::regeln::wert("wertung", &format!("ausgleich.{n}")); (v[0].as_f64().unwrap_or(0.0) as f32, v[1].as_f64().unwrap_or(0.0) as f32) }).collect()); // roh
    zwischen(t[crate::pesdb::pos_index(pos) as usize], x)
}
/// Between a correction at the raw value 55 and one at 80, level outside.
fn zwischen((schwach, stark): (f32, f32), x: f32) -> f32 { schwach + (stark - schwach) * ((x - 55.0) / 25.0).clamp(0.0, 1.0) }
/// A raw CalcioM value (`skalenwert`, `roh`) as shown: the best of the world at 90 and more, the lowest leagues at 10 to 40.
pub fn kurve(roh: f32) -> f32 { linear(0, roh, false).clamp(1.0, 99.0) }
/// The raw value players of this Player.ovr typically have.
fn typisch(ovr: f32) -> f32 { linear(1, ovr, false) }
/// How many points on the shown scale one point of Player.ovr is worth at the shown value `v`.
pub fn je_punkt(v: f32) -> f32 {
    if an() { let o = linear(1, linear(0, v, true), true); return kurve(typisch(o + 0.5)) - kurve(typisch(o - 0.5)); }
    let (ab, faktor) = streckung();
    if untere() && v < ab { faktor } else { 1.0 }
}
/// The same for the points of a day (form bonus, a strange position, new neighbours): they count on the finished CalcioM scale as they are.
pub fn je_abzug(v: f32) -> f32 { if an() { 1.0 } else { je_punkt(v) } }

/// A player type of CalcioM (Fabian 26.12., wertung.toml [[typ]]): what kind of player he is on a position. Which playing
/// style FL27 gets (Player.style) has nothing to do with it. A type is kept and passed on as its place in `typen_liste`.
pub struct Typ { pub id: String, pub symbol: u8, stile: Vec<u8>, pub neutral: bool, fuss: Fuss, auf: [Option<(f32, f32)>; 13] }
/// Which wing a type plays on, seen from his strong foot.
#[derive(Clone, Copy, PartialEq)]
enum Fuss { Egal, Gleich, Gegen }
/// Every type, keeper to striker, in the order of the file.
pub fn typen_liste() -> &'static [Typ] {
    static T: std::sync::OnceLock<Vec<Typ>> = std::sync::OnceLock::new();
    T.get_or_init(|| crate::regeln::wert("wertung", "typ").as_array().into_iter().flatten().map(|t| { // roh
        let z = |v: &serde_json::Value, i: usize| v[i].as_f64().unwrap_or(0.0) as f32;
        Typ {
            id: t["id"].as_str().unwrap_or_default().into(),
            symbol: t["symbol"].as_u64().unwrap_or(0) as u8,
            stile: t["stile"].as_array().into_iter().flatten().filter_map(|x| x.as_u64()).map(|x| x as u8).collect(),
            neutral: !t["gewichte"].is_object(),
            fuss: match t["fuss"].as_str() { Some("gleich") => Fuss::Gleich, Some("gegen") => Fuss::Gegen, _ => Fuss::Egal }, // roh
            auf: std::array::from_fn(|k| Some(&t["auf"][crate::pesdb::POS[k]]).filter(|v| v.is_array()).map(|v| (z(v, 0), z(v, 1)))),
        }
    }).collect())
}
/// The types he can be on slot `slot`: those of the position, on the wing also by his strong foot (unknown: both kinds).
pub fn moegliche<'a>(p: &'a Player, slot: &str) -> impl Iterator<Item = u8> + 'a {
    let k = crate::pesdb::pos_index(slot) as usize;
    let links = match slot { "LMF" | "LWF" => Some(true), "RMF" | "RWF" => Some(false), _ => None }; // roh
    let gleich = links.filter(|_| p.profil.koerper[0] > 0).map(|l| l == (p.profil.koerper[2] == 1));
    typen_liste().iter().enumerate().filter(move |(_, t)| t.auf[k].is_some() && gleich.is_none_or(|g| match t.fuss { Fuss::Egal => true, Fuss::Gleich => g, Fuss::Gegen => !g })).map(|(i, _)| i as u8)
}
/// Whether type `t` belongs to a position (POS code), on either foot.
pub fn auf_position(t: u8, pos: &str) -> bool { typen_liste()[t as usize].auf[crate::pesdb::pos_index(pos) as usize].is_some() }
/// The styles the game allows on a position (spielstile.toml).
pub fn erlaubt(pos: &str) -> Vec<u8> { crate::taktik9::spielstile(pos) }
/// The weights of style 0..=21 (spielideen.toml [spielstil.N], shared with the tactics' stars), summing to 1.
pub fn gewichte(stil: u8) -> &'static [f32; 25] {
    static T: std::sync::OnceLock<Vec<[f32; 25]>> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| (0..22u8).map(|n| gelesen("spielideen", &format!("spielstil.{n}.gewichte"))).collect()); // roh
    t.get(stil as usize).unwrap_or(&t[0])
}
/// The weights under `pfad` of a rule file, summing to 1.
fn gelesen(datei: &str, pfad: &str) -> [f32; 25] { crate::regeln::wert_oder(datei, pfad).map_or([0.0; 25], summe_eins) }
fn summe_eins(v: &serde_json::Value) -> [f32; 25] {
    let mut w = [0.0f32; 25];
    for (k, x) in v.as_object().into_iter().flatten() {
        if let Some(i) = crate::entwicklung::NAMEN.iter().position(|m| m == k) { w[i] = x.as_f64().unwrap_or(0.0) as f32; }
    }
    let s: f32 = w.iter().sum::<f32>().max(1e-6);
    w.map(|x| x / s)
}
/// The weights of the CalcioM value on position `pos` for type `typ` (wertung.toml): what the position asks for and what
/// the type is about, mixed. A type without weights of its own is the position alone.
pub fn gewichte_cm(pos: &str, typ: u8) -> &'static [f32; 25] {
    static T: std::sync::OnceLock<Vec<[f32; 25]>> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| {
        let a = crate::regeln::f("wertung", "positionsanteil"); // roh
        crate::pesdb::POS.iter().flat_map(|n| {
            let p = gelesen("wertung", &format!("position.{n}")); // roh
            crate::regeln::wert("wertung", "typ").as_array().into_iter().flatten().map(move |t| if t["gewichte"].is_object() { let w = summe_eins(&t["gewichte"]); std::array::from_fn(|i| a * p[i] + (1.0 - a) * w[i]) } else { p }) // roh
        }).collect()
    });
    &t[crate::pesdb::pos_index(pos) as usize * typen_liste().len() + typ as usize]
}
/// The value (0–99) of player `p` in style `s`: the weighted mean of the abilities that count for it.
/// His FL27 value without abilities.
pub fn stilwert(p: &Player, s: u8) -> f32 {
    if p.attrs.len() != 25 { return p.ovr; }
    gewichte(s).iter().zip(&p.attrs).map(|(a, b)| a * b).sum()
}
/// The mean of his abilities as weighted on position `pos` for type `t`.
pub fn mittel(p: &Player, pos: &str, t: u8) -> f32 { gewichte_cm(pos, t).iter().zip(&p.attrs).map(|(a, b)| a * b).sum() }
/// The mean of his abilities by the weights `g` less the part for weaknesses (see `mit_schwaechen`).
fn ohne_schwaechen(p: &Player, g: &[f32; 25]) -> f32 {
    static T: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    let m: f32 = g.iter().zip(&p.attrs).map(|(a, b)| a * b).sum();
    m - T.get_or_init(|| crate::regeln::f("wertung", "schwaeche")) * g.iter().zip(&p.attrs).map(|(a, b)| a * (m - b).max(0.0)).sum::<f32>() // roh
}
/// That mean less a part of what the abilities below it lack: a strength does not make up fully for a weakness that counts.
/// Then the type's own correction, so the types of a position can be compared.
fn mit_schwaechen(p: &Player, pos: &str, t: u8) -> f32 {
    let x = ohne_schwaechen(p, gewichte_cm(pos, t));
    x + typen_liste()[t as usize].auf[crate::pesdb::pos_index(pos) as usize].map_or(0.0, |a| zwischen(a, x))
}
/// The type he fills best on this slot and his value there as kept in the save; None without abilities.
fn bester_typ(p: &Player, slot: &str) -> Option<(u8, f32)> {
    if p.attrs.len() != 25 { return None; }
    moegliche(p, slot).map(|t| (t, mit_schwaechen(p, slot, t))).max_by(|a, b| a.1.total_cmp(&b.1))
}
/// The type the manager chose for him (Profil.typ), while it is possible on this slot.
pub fn gewaehlter_typ(p: &Player, slot: &str) -> Option<u8> {
    if p.profil.typ.is_empty() || p.attrs.len() != 25 { return None; }
    moegliche(p, slot).find(|&t| typen_liste()[t as usize].id == p.profil.typ)
}
/// The type he plays as on this slot: the chosen one, else the one he fills best.
pub fn gespielter_typ(p: &Player, slot: &str) -> Option<u8> { gewaehlter_typ(p, slot).or_else(|| bester_typ(p, slot).map(|x| x.0)) }
/// FL27's playing style goes with the type he plays as: his own while it suits the type (wertung.toml `stile`), else the first
/// of them the game allows on this slot; a type that names none leaves it.
pub fn stil_mitziehen(p: &mut Player, slot: &str) {
    let Some(t) = gespielter_typ(p, slot) else { return };
    let (st, erlaubt) = (&typen_liste()[t as usize].stile, erlaubt(slot));
    if let Some(&s) = st.iter().find(|s| erlaubt.contains(s)).filter(|_| !(st.contains(&p.style) && erlaubt.contains(&p.style))) { p.style = s; }
}
/// The types that describe him on this slot, best first: the best one and up to two more that are close to it (a neutral type says
/// nothing beside another one). From his
/// abilities themselves, never from the form of a day; none without abilities.
pub fn typen(p: &Player, slot: &str) -> Vec<u8> {
    static T: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    let nah = *T.get_or_init(|| crate::regeln::f("wertung", "nah")); // roh
    let Some((t0, oben)) = bester_typ(p, slot) else { return vec![] };
    let mut v: Vec<(u8, f32)> = moegliche(p, slot).map(|t| (t, mit_schwaechen(p, slot, t))).filter(|x| x.0 == t0 || oben - x.1 <= nah && !typen_liste()[x.0 as usize].neutral).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().take(3).map(|x| x.0).collect()
}
/// How well he fits type `t` on slot `slot`, on the scale shown: his best type there has the number of his card without
/// a choice and of today, every other one is as much lower as it fits less.
pub fn typwert(p: &Player, slot: &str, t: u8) -> f32 {
    let basis = karte_beste(p, slot);
    let Some((_, oben)) = bester_typ(p, slot) else { return basis };
    let z = |x: f32| { let x = x + ausgleich(slot, x); if an() { kurve(x) } else { linear(1, x, true) } };
    (basis + (z(mit_schwaechen(p, slot, t)) - z(oben))).clamp(1.0, 99.0)
}
/// What carries him in type `t` on this slot and what holds him back: up to three abilities each (their places in pesdb::ATTRS), the
/// one that moves his value there most first, measured against the mean of what counts for the type.
pub fn typ_staerken(p: &Player, slot: &str, t: u8) -> [Vec<usize>; 2] {
    let (g, m) = (gewichte_cm(slot, t), mittel(p, slot, t));
    [1.0f32, -1.0].map(|z| {
        let mut v: Vec<(usize, f32)> = p.attrs.iter().enumerate().map(|(i, a)| (i, (a - m) * z)).filter(|x| g[x.0] > 0.0 && x.1 >= if z > 0.0 { 1.0 } else { 2.5 }).map(|(i, d)| (i, d * g[i])).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.into_iter().take(3).map(|x| x.0).collect()
    })
}
/// The shape of a generated player before it is moved to his strength (`World::werte_erzeugen`): the more an ability counts for
/// his position and a type drawn from his id, the higher, up to `breite` points; what does not count lies at the share
/// `neben` of it, what is foreign to the position (a striker's defending, a defender's finishing, a keeper's field play) below
/// all that. Up to 3 points of chance on each. A field player's goalkeeping is 40 as in FL27's data. `schwaeche` points come off
/// his weak spot, less off two more: abilities that count for him, but never the three that count most nor what the position
/// lives from; a young keeper's is his body. The chance is drawn once, the caller tries the three numbers.
pub fn profil_erzeugen(p: &Player) -> impl Fn(f32, f32, f32) -> Vec<f32> {
    let z = |k: &str| crate::mensch::zufall(&["werte", k, &p.id.to_string()]); // roh
    let typen: Vec<u8> = moegliche(p, &p.pos).collect();
    let g = gewichte_cm(&p.pos, typen[(z("typ") * typen.len() as f32) as usize % typen.len()]); // roh
    let oben = g.iter().copied().fold(0.0, f32::max);
    let pos = crate::pesdb::pos_index(&p.pos);
    let fremd = |i: usize| match pos { 0 => i < 20 && i != 13 && i != 14, 1..=4 => i == 0 || i == 6, 5 => i == 6, 6 | 7 => i == 18, _ => i == 17 || i == 18 };
    // the weak spots: where he can have one, in the order of his id
    let mut schwach: Vec<usize> = (0..20).filter(|&i| match pos {
        0 => i == 14,
        1..=4 => i != 17,
        5 => i != 4,
        6 | 7 => ![2, 10, 11].contains(&i),
        _ => i != 6 && i != 11,
    } && g[i] > 0.0 && !fremd(i) && (pos == 0 || g.iter().filter(|&&x| x > g[i]).count() >= 3)).collect();
    schwach.sort_by(|a, b| z(&format!("schwach{a}")).total_cmp(&z(&format!("schwach{b}")))); // roh
    // the share of `breite` (None: `neben`), the share of `schwaeche` and the chance; no entry: always 40
    let form: Vec<Option<(Option<f32>, f32, f32)>> = (0..25).map(|i| {
        if crate::pesdb::tw_fremd(i, pos) { return None; }
        let wurzel = (g[i] / oben).sqrt();
        let anteil = match (g[i] > 0.0, fremd(i)) {
            // a keeper's own abilities never fall to those of a field player
            (true, false) => Some(if pos == 0 && i >= 20 { wurzel.max(0.75) } else { wurzel }),
            (true, true) => Some(wurzel - if pos == 0 { 0.1 } else { 0.3 }),
            (false, true) => Some(if (5..8).contains(&pos) { 0.0 } else { -0.4 }),
            (false, false) => if pos == 0 && i >= 20 { Some(0.75) } else { None },
        };
        let ab = schwach.iter().position(|&s| s == i).map_or(0.0, |k| [1.0, 0.7, 0.4].get(k).copied().unwrap_or(0.0));
        Some((anteil, ab, 6.0 * z(&i.to_string()) - 3.0))
    }).collect();
    move |breite, neben, schwaeche| form.iter().map(|x| x.map_or(40.0, |(anteil, ab, zufall)| 60.0 + breite * anteil.unwrap_or(neben) - schwaeche * ab + zufall)).collect()
}
/// The type he fills best on this slot, whatever was chosen; None without abilities.
pub fn bester_typ_auf(p: &Player, slot: &str) -> Option<u8> { bester_typ(p, slot).map(|x| x.0) }
/// Every type he could be on this slot with `typwert`, best first.
#[cfg(test)]
pub fn typen_werte(p: &Player, slot: &str) -> Vec<(u8, f32)> { typen_passung(p, slot).into_iter().map(|(t, _)| (t, typwert(p, slot, t))).collect() }
/// The same with how well he fills them in points of his abilities, whatever scale is shown (at its bottom they are all 1).
pub fn typen_passung(p: &Player, slot: &str) -> Vec<(u8, f32)> {
    let mut v: Vec<(u8, f32)> = moegliche(p, slot).map(|t| (t, if p.attrs.len() == 25 { mit_schwaechen(p, slot, t) } else { 0.0 })).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v
}
/// The CalcioM value on position `pos` in his best type before the curve, also for someone without abilities.
fn roh(p: &Player, pos: &str) -> f32 { bester_typ(p, pos).map_or_else(|| typisch(p.ovr), |x| x.1 + ausgleich(pos, x.1)) }
/// His value in FL27's playing style `s` on slot `slot`: the plain mean of the style less what the slot costs him.
#[cfg(test)]
pub fn stilwert_platz(p: &Player, slot: &str, s: u8) -> f32 { (stilwert(p, s) - crate::world::pos_penalty(p, slot)).clamp(1.0, 99.0) }
/// Today's change on top of it in CalcioM's own match simulation (World::eff: fitness, morale, form, self-confidence,
/// team spirit), not what FL27 shows: FL27 only gets the form bonus, written into the abilities (see `im_spiel`).
pub fn heute(w: &World, p: usize, slot: &str) -> f32 { let pl = &w.players[p]; w.eff(p, slot) - (pl.ovr - crate::world::pos_penalty(pl, slot)) }
/// FL27's calculation for him on this slot with the abilities `attrs`, without its floor of 40; none without abilities.
pub fn fl27_mit(p: &Player, attrs: &[f32], slot: &str) -> Option<f32> {
    let i = crate::pesdb::pos_index;
    (attrs.len() == 25).then(|| crate::pesdb::fl27_ungekappt(attrs, p.profil.koerper[4].saturating_sub(1), i(&p.pos), &p.pp, i(slot)).min(99) as f32)
}
/// Such a number as shown: cut off at 40 as in the game, or on the scale for lower leagues.
fn gezeigt(x: f32) -> f32 { if untere() { gestreckt(x).round() } else { x.max(40.0) } }
/// The overall the game itself shows for him on this slot now: from exactly the values CalcioM writes (form bonus included).
pub fn im_spiel(p: &Player, slot: &str) -> Option<f32> { fl27_mit(p, &crate::world::attrs_mit_zuschlag(p), slot).map(|x| x.max(40.0)) }
/// The same without the form bonus on the scale shown.
pub fn fl27_basis(p: &Player, slot: &str) -> Option<f32> { fl27_mit(p, &p.attrs, slot).map(gezeigt) }
/// "FL27 shows 40": with the scale for lower leagues the number the game shows for him on this slot.
pub fn spiel_hinweis(p: &Player, slot: &str, abzug: f32) -> Option<String> { im_spiel(p, slot).filter(|_| untere()).map(|x| crate::tf!("ui.wertung.im_spiel", format!("{:.0}", (x - abzug).max(40.0)))) }
/// The one of `stile` he fills best by the plain means of the styles; the first without abilities.
pub fn bester(p: &Player, stile: Vec<u8>) -> u8 {
    if p.attrs.len() != 25 { return stile.first().copied().unwrap_or(0); }
    stile.into_iter().max_by(|a, b| stilwert(p, *a).total_cmp(&stilwert(p, *b))).unwrap_or(0)
}
/// The CalcioM value as kept in the save: before the position's correction and the curve, so those can still change.
pub fn wert_spieler(p: &Player) -> f32 { bester_typ(p, &p.pos).map_or_else(|| typisch(p.ovr), |x| x.1) }
/// Saves from before the player types kept a value that moved with FL27's playing style: a new style looked like
/// development. Once, every kept value is counted anew from the strength of then, which no style touches.
pub fn umstellen(p: &mut Player) {
    if p.attrs.len() != 25 { return; }
    let (neu, heute) = (wert_spieler(p), p.ovr);
    for w in p.ent.verlauf.iter_mut().filter(|w| w.ovr_cm > 0.0 && w.ovr > 0.0) { w.ovr_cm = neu + typisch(w.ovr) - typisch(heute); }
    // whole points: the whole point of today stays the one of today
    for x in p.profil.staerke.iter_mut().filter(|x| x.2 > 0) { x.2 = (neu + typisch(x.1 as f32) - typisch(heute.round())).round().clamp(1.0, 99.0) as u8; }
}
/// Types were added to the list since the kept values were counted (`vorher`: how many there were): whoever fills a new one
/// better would seem to have developed. His kept values move with him, once.
pub fn neue_typen(p: &mut Player, vorher: usize) {
    if p.attrs.len() != 25 { return; }
    let alt = moegliche(p, &p.pos).filter(|&t| (t as usize) < vorher).map(|t| mit_schwaechen(p, &p.pos, t)).fold(f32::MIN, f32::max);
    let d = wert_spieler(p) - alt;
    if d <= 0.0 || alt == f32::MIN { return; }
    for w in p.ent.verlauf.iter_mut().filter(|w| w.ovr_cm > 0.0) { w.ovr_cm += d; }
    for x in p.profil.staerke.iter_mut().filter(|x| x.2 > 0) { x.2 = (x.2 as f32 + d).round().min(99.0) as u8; }
}
/// The CalcioM overall in his best type before the curve: `kurve` makes the shown one of it.
fn skalenwert(p: &Player) -> f32 { roh(p, &p.pos) }
/// A value kept earlier (`wert_spieler` of then) before the curve.
fn damals(p: &Player, cm: f32) -> f32 { if p.attrs.len() == 25 { cm + ausgleich(&p.pos, cm) } else { cm } }
/// The CalcioM value of player `p` of this world as kept in the save (`wert_spieler`).
pub fn wert(w: &World, p: usize) -> f32 { wert_spieler(&w.players[p]) }
/// His base as shown: FL27's number or the CalcioM value (`skala`) on his main position in the type he fills best, whatever was
/// chosen for him. The history and the potential are on it; today's one number is `Career::gesamt`.
pub fn anzeige(p: &Player) -> f32 { if an() { kurve(skalenwert(p)) } else { fl27_basis(p, &p.pos).unwrap_or(p.ovr) } }
/// The style he plays on this slot: his own when the game allows it there, else the allowed one he fills best.
pub fn stil_auf(p: &Player, slot: &str) -> u8 {
    let st = erlaubt(slot);
    if st.contains(&p.style) || st.is_empty() { p.style } else { bester(p, st) }
}
/// His overall on this slot today (gesamtwert.rs), without new neighbours: another club's eleven and what a move would bring.
pub fn karte(w: &World, p: usize, slot: &str) -> f32 { crate::gesamtwert::auf(w, p, slot, None, 0.0).wert }
/// Such a number with the points off for neighbours he does not know yet (eingespielt.rs).
pub fn mit_abzug(wert: f32, ab: f32) -> f32 { (wert - ab * je_abzug(wert)).max(1.0) }
/// His base on this slot in the type he fills best there. With the CalcioM value on a position he does not play fully: what the
/// game takes for it, or what he lacks for that position's own demands if that is more, never both.
pub fn karte_beste(p: &Player, slot: &str) -> f32 {
    let ab = crate::world::pos_penalty(p, slot);
    if !an() { return fl27_basis(p, slot).unwrap_or(p.ovr - ab); }
    let x = anzeige(p) - ab;
    (if slot == p.pos { x } else { x.min(kurve(roh(p, slot))) }).clamp(1.0, 99.0)
}
/// The same in the type he plays as: the one chosen for him while it is possible on this slot, else the best.
#[cfg(test)]
pub fn karte_basis(p: &Player, slot: &str) -> f32 { gewaehlter_typ(p, slot).filter(|_| an()).map_or_else(|| karte_beste(p, slot), |t| typwert(p, slot, t)) }
/// FL27's number with form on his main position before the floor and the scale: kept from one weekly report to the next.
pub fn woche_roh(p: &Player) -> Option<f32> { fl27_mit(p, &crate::world::attrs_mit_zuschlag(p), &p.pos) }
/// The change of his base with the form since such a kept one; with the CalcioM overall since the week before. Neither fitness nor
/// a chosen role or place is in it: they are no development.
pub fn woche_schritt(p: &Player, vorher: f32) -> Option<f32> {
    if an() {
        let w = p.ent.verlauf.iter().rev().nth(1).filter(|w| w.ovr_cm > 0.0)?;
        return Some((anzeige(p) + crate::world::form_zuschlag(p)).clamp(1.0, 99.0) - (kurve(damals(p, w.ovr_cm)) + w.zuschlag).clamp(1.0, 99.0));
    }
    woche_roh(p).filter(|_| vorher > 0.0).map(|x| gezeigt(x) - gezeigt(vorher))
}
/// A value on the scale of Player.ovr (potential, scout's estimate, an earlier strength) on the scale shown: moved by the
/// same distance as his overall; on the CalcioM scale and the one for lower leagues it goes through the scale itself, in whole
/// points like him, so the potential is never below the overall.
pub fn auf_skala(p: &Player, x: f32) -> f32 {
    if an() { return kurve(skalenwert(p) + (typisch(x.round()) - typisch(p.ovr.round()))); }
    match fl27_mit(p, &p.attrs, &p.pos) {
        Some(roh) if untere() => gestreckt(x.round() + roh - p.ovr.round()).round(),
        // the game's floor lifts him to 40, not what he can become
        Some(roh) if roh < 40.0 => (x + roh - p.ovr.round()).max(40.0),
        _ => x + anzeige(p).round() - p.ovr.round(),
    }
}
/// The values kept of an earlier week or season (Player.ovr and the raw CalcioM value of then, 0 = none) on the scale shown today.
pub fn frueher(p: &Player, ovr: f32, cm: f32) -> f32 {
    if !an() || cm <= 0.0 { return auf_skala(p, ovr).max(1.0); }
    // a season's end is kept in whole points: the same whole point as now is no change
    if cm == wert_spieler(p).round() { anzeige(p).round() } else { kurve(damals(p, cm)) }
}
/// A change `d` of Player.ovr in points of the scale shown.
// shortcut: the slope at today's value, a change across the start of the stretch is a point off; use auf_skala on both ends then
pub fn schritt(p: &Player, d: f32) -> f32 {
    if an() { let x = skalenwert(p); return kurve(x) - kurve(x + typisch(p.ovr - d) - typisch(p.ovr)); }
    d * je_punkt(anzeige(p))
}
/// The potential as shown; on the CalcioM scale never below the overall, also where the data has it lower.
pub fn potenzial(p: &Player) -> f32 { auf_skala(p, if an() { p.pot.max(p.ovr) } else { p.pot }) }
/// The overall shown of someone without abilities (the other clubs' youngsters), from a strength like Player.ovr.
pub fn ohne_werte(x: f32) -> f32 { match skala() { Skala::Fl27 => x.max(40.0), Skala::CalcioM => kurve(typisch(x)), Skala::Untere => gestreckt(x) } }
/// A club's strength as SHOWN: the rule of World::club_level (the best 16 without the youth) with the players' shown values.
pub fn verein(w: &World, c: usize) -> f32 {
    let mut o: Vec<f32> = w.clubs[c].squad.iter().map(|&p| &w.players[p]).filter(|p| p.youth == 0).map(anzeige).collect();
    o.sort_by(|a, b| b.total_cmp(a));
    o.iter().take(16).sum::<f32>() / o.len().clamp(1, 16) as f32
}
/// The mean of an eleven (slot, player, strength in the simulation) as shown: the numbers of the line-up cards.
pub fn elf(w: &World, xi: &[(String, usize, f32)]) -> f32 { xi.iter().map(|x| karte(w, x.1, &x.0)).sum::<f32>() / xi.len().max(1) as f32 }

// ---- Player comparison by CalcioM (Fabian 04.12., Einstellungen › Features › spielervergleich): the lists sort and
// filter by one ability, an ability group (wertegruppen.toml) or a player type. Display and comparison only, like above.

/// The ability groups of wertegruppen.toml: (id, ability indices), in the file's order.
pub fn wertegruppen() -> &'static Vec<(String, Vec<usize>)> {
    static T: std::sync::OnceLock<Vec<(String, Vec<usize>)>> = std::sync::OnceLock::new();
    T.get_or_init(|| crate::regeln::wert("wertegruppen", "gruppe").as_array().into_iter().flatten().map(|g| {
        let ix = g["werte"].as_array().into_iter().flatten().filter_map(|k| k.as_str().and_then(|k| KURZ.iter().position(|n| *n == k))).collect();
        (g["id"].as_str().unwrap_or_default().to_string(), ix)
    }).collect())
}
/// What the lists compare by: the overall as today, an ability group, the player type or one ability (pesdb::ATTRS index).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wahl { Gesamt, Gruppe(usize), Typ, Wert(usize) }
/// The choices in the order of the selection: the overall, the groups, the player type, then every ability by group.
pub fn wahlen() -> Vec<Wahl> {
    let g = wertegruppen();
    let mut v = vec![Wahl::Gesamt];
    v.extend((0..g.len()).map(Wahl::Gruppe));
    v.push(Wahl::Typ);
    v.extend(g.iter().flat_map(|x| x.1.iter().map(|&k| Wahl::Wert(k))));
    v
}
/// His main position and those he plays fully.
fn plaetze(p: &Player) -> impl Iterator<Item = &str> {
    std::iter::once(p.pos.as_str()).chain(crate::pesdb::POS.iter().enumerate().filter(|(k, s)| **s != p.pos && p.pp.get(*k).copied().unwrap_or(0) >= 2).map(|(_, s)| *s))
}
/// Where he can be type `t`: on his main position or on one he plays fully. Says nothing about his abilities.
pub fn typ_platz(p: &Player, t: u8) -> Option<&str> { plaetze(p).find(|s| moegliche(p, s).any(|x| x == t)) }
/// Type `t` describes him (`typen`) on such a position.
pub fn hat_typ(p: &Player, t: u8) -> bool { plaetze(p).any(|s| typen(p, s).contains(&t)) }
/// The value (0–99) to compare player `p` by, with the type it belongs to for `Wahl::Typ`.
/// None: no abilities, a value the person does not know yet (`kennt`, bekannte_werte), or a type he cannot be.
/// `typ`: None = his best type, Some(t) = type t.
pub fn vergleichswert(p: &Player, kennt: &[bool], w: Wahl, typ: Option<u8>) -> Option<(f32, Option<u8>)> {
    if p.attrs.len() != 25 { return None; }
    let k = |i: usize| kennt.get(i).copied().unwrap_or(false);
    match w {
        Wahl::Gesamt => None,
        Wahl::Wert(i) => k(i).then(|| (p.attrs[i], None)),
        Wahl::Gruppe(g) => {
            let ix = &wertegruppen().get(g)?.1;
            (!ix.is_empty() && ix.iter().all(|&i| k(i))).then(|| (ix.iter().map(|&i| p.attrs[i]).sum::<f32>() / ix.len() as f32, None))
        }
        Wahl::Typ => {
            // a type tells what his strengths are: only with every ability known
            if !(0..25).all(k) { return None; }
            let t = match typ { Some(t) => t, None => bester_typ(p, &p.pos)?.0 };
            Some((typwert(p, typ_platz(p, t)?, t), Some(t)))
        }
    }
}
/// The sort key, higher first: players are grouped by type first (a type's value is compared only within the type),
/// unknown values last.
pub fn sortwert(x: Option<(f32, Option<u8>)>) -> f32 { x.map_or(-1.0e9, |(w, t)| w - t.unwrap_or(0) as f32 * 1000.0) }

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
        assert!(!typen(&w.players[mit[0]], &w.players[mit[0]].pos).is_empty());
        // a weighted mean of his values: the weights of every style sum to 1, the value lies within his values
        for s in 0..22u8 { assert!((gewichte(s).iter().sum::<f32>() - 1.0).abs() < 1e-4, "Stil {s}"); }
        for (&p, x) in mit.iter().zip(&a) {
            let at = &w.players[p].attrs;
            // the correction of a type moves it a little
            assert!(*x >= at.iter().cloned().fold(99.0, f32::min) - 4.0 && *x <= at.iter().cloned().fold(0.0, f32::max) + 4.0);
        }
        let mut z = w.players[mit[0]].clone();
        z.attrs = vec![50.0; 25];
        z.attrs[17] = 90.0; // defensive awareness counts for a destroyer, not for a goal poacher
        assert!(stilwert(&z, 9) > stilwert(&z, 1));
        // FL27's playing style does not touch the CalcioM value
        let mut q = w.players[mit[0]].clone();
        let vor = wert_spieler(&q);
        for s in 0..22 { q.style = s; assert_eq!(wert_spieler(&q), vor); }
        // a settings folder without the file: no choice, the standard is the CalcioM formula (careers from before: schalter.rs)
        let _ = std::fs::remove_file(datei());
        laden();
        assert!(gewaehlt().is_none() && an(), "without a choice: the CalcioM formula");
        setzen(Skala::Fl27);
    }
    /// The style list of the line-up card: his value in a style on his slot plus today's change (form,
    /// morale, fitness), the same change as in the FL27 matchday strength.
    #[test]
    fn karte_und_liste_gleiche_zahl() {
        let mut w = crate::world::testwelt(3);
        let i = w.players.iter().position(|p| p.pos == "CF").unwrap(); // roh
        w.players[i].attrs = (0..25).map(|k| 50.0 + k as f32).collect();
        let p = w.players[i].clone();
        for s in erlaubt("CF") { assert_eq!(stilwert_platz(&p, "CF", s), stilwert(&p, s)); } // roh
        assert!(stilwert_platz(&p, "CB", 1) < stilwert(&p, 1), "fremder Platz kostet"); // roh
        let ohne = heute(&w, i, "CF"); // roh
        assert!((stilwert_platz(&p, "CF", 1) + ohne - (stilwert(&p, 1) + w.eff(i, "CF") - p.ovr)).abs() < 1e-3, "wie die Spieltagsstärke"); // roh
        w.players[i].form = 8.0;
        w.players[i].morale = 95.0;
        assert!(heute(&w, i, "CF") > ohne, "gute Form und Moral heben"); // roh
    }
    /// A chosen type is his number wherever he can be it, never above his best one; what is kept of earlier weeks moves with
    /// it, so the choice is no development, and the scale of FL27 and the simulation do not know it.
    #[test]
    fn gewaehlter_typ_zaehlt() {
        let w = crate::world::testwelt(3);
        let mut p = w.players.iter().find(|p| p.pos == "CF").unwrap().clone(); // roh
        p.attrs = vec![70.0; 25];
        for k in [7, 13, 14] { p.attrs[k] = 90.0; } // header, jump, physical contact: a target man
        for i in 0..2 { p.ent.verlauf.push(crate::entwicklung::Woche { tag: 7 * i, ovr: p.ovr, ovr_cm: wert_spieler(&p), ..Default::default() }); }
        setzen(Skala::CalcioM);
        let id = |t: u8| typen_liste()[t as usize].id.clone();
        let (beste, cm, pot) = (anzeige(&p), wert_spieler(&p), potenzial(&p));
        for slot in ["CF", "SS", "AMF"] { // roh
            let ohne = karte_basis(&p, slot);
            let l = typen_werte(&p, slot);
            for &(t, wert) in &l {
                p.profil.typ = id(t);
                assert!((karte_basis(&p, slot) - wert).abs() < 1e-3 && wert <= ohne + 1e-3, "{slot} {}", id(t));
                assert_eq!(typen_werte(&p, slot), l, "the list itself does not move");
                assert_eq!((gespielter_typ(&p, slot), wert_spieler(&p), potenzial(&p)), (Some(t), cm, pot));
                if slot == "CF" { // roh
                    assert_eq!(anzeige(&p), beste, "the base is his best role");
                    assert!((frueher(&p, p.ovr, cm) - anzeige(&p)).abs() < 1e-2 && (woche_schritt(&p, 0.0).unwrap() - crate::world::form_zuschlag(&p)).abs() < 1e-2);
                }
            }
            p.profil.typ.clear();
        }
        // the false nine a target man is not: lower as a striker, and where nobody can be one his best type counts
        p.profil.typ = "false_nine".into(); // roh
        assert!(karte_basis(&p, "CF") < beste - 1.0); // roh
        let mit = karte_basis(&p, "CB"); // roh
        setzen(Skala::Fl27);
        let fl27 = anzeige(&p);
        p.profil.typ.clear();
        assert_eq!(fl27, anzeige(&p));
        setzen(Skala::CalcioM);
        assert_eq!(mit, karte_basis(&p, "CB")); // roh
        p.profil.typ = "sweeper_keeper".into(); // roh
        assert_eq!(karte_basis(&p, "CF"), beste); // roh
        setzen(Skala::Fl27);
    }
    /// FL27's playing style goes with the type: always one the game allows on the slot, his own stays when it suits.
    #[test]
    fn stil_folgt_dem_typ() {
        let mut p = crate::world::testwelt(3).players[0].clone();
        p.attrs = vec![70.0; 25];
        p.profil.koerper[0] = 0;
        for slot in crate::pesdb::POS { for t in moegliche(&p, slot).collect::<Vec<_>>() {
            let typ = &typen_liste()[t as usize];
            p.profil.typ = typ.id.clone();
            p.style = 0;
            stil_mitziehen(&mut p, slot);
            if typ.stile.is_empty() { assert_eq!(p.style, 0); continue; }
            assert!(erlaubt(slot).contains(&p.style) && typ.stile.contains(&p.style), "{slot} {}", typ.id);
            for &s in typ.stile.iter().filter(|s| erlaubt(slot).contains(s)) { p.style = s; stil_mitziehen(&mut p, slot); assert_eq!(p.style, s); }
        } }
    }
    /// A type added to the list lifts what was kept of earlier weeks with him: no leap in the history.
    #[test]
    fn neuer_typ_ist_keine_entwicklung() {
        let mut p = crate::world::testwelt(3).players[0].clone();
        p.pos = "AMF".into(); // roh
        p.attrs = vec![70.0; 25];
        (p.attrs[0], p.attrs[16]) = (85.0, 85.0);
        let alt = moegliche(&p, "AMF").filter(|t| *t < 29).map(|t| mit_schwaechen(&p, "AMF", t)).fold(0.0, f32::max); // roh
        assert!(wert_spieler(&p) > alt + 0.1);
        p.ent.verlauf = vec![crate::entwicklung::Woche { ovr: p.ovr, ovr_cm: alt, ..Default::default() }];
        neue_typen(&mut p, 29);
        assert!((p.ent.verlauf[0].ovr_cm - wert_spieler(&p)).abs() < 1e-3);
        let v = p.ent.verlauf[0].ovr_cm;
        neue_typen(&mut p, typen_liste().len());
        assert_eq!(p.ent.verlauf[0].ovr_cm, v);
    }
    /// The mean of our eleven is the mean of its cards, new neighbours included, on every scale.
    #[test]
    fn elf_ist_das_mittel_der_karten() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        for (k, p) in c.world.players.iter_mut().enumerate() { let b = p.ovr.clamp(45.0, 90.0); p.attrs = (0..25).map(|i| b + ((k * 7 + i * 13) % 11) as f32 - 5.0).collect(); }
        for s in [Skala::Fl27, Skala::CalcioM, Skala::Untere] {
            setzen(s);
            let xi = c.current_xi();
            let m = xi.iter().map(|x| c.gesamt(x.1).wert).sum::<f32>() / 11.0;
            assert!((c.elf_anzeige() - m).abs() < 1e-3, "{s:?}");
        }
        setzen(Skala::Fl27);
    }
    /// FL27's own calculation (read from FL_2027.exe) for the four kinds of position: main, natural, learned, strange.
    #[test]
    fn fl27_wert_auf_dem_platz() {
        let w = crate::world::testwelt(3);
        let mut p = w.players.iter().find(|p| p.pos == "CF").unwrap().clone(); // roh
        p.attrs.clear();
        assert_eq!(im_spiel(&p, "CF"), None); // roh
        p.attrs = (0..25).map(|k| 50.0 + k as f32).collect();
        p.pos = "AMF".into(); // roh
        p.pp = vec![0; 13];
        for (s, l) in [("AMF", 2), ("CMF", 2), ("RMF", 1)] { p.pp[crate::pesdb::pos_index(s) as usize] = l; } // roh
        p.form = 0.0; p.morale = 60.0; p.fit = 100.0;
        assert_eq!(crate::world::form_zuschlag(&p), 0.0);
        p.profil.koerper[4] = 3;
        let e: Vec<f32> = ["AMF", "CMF", "RMF", "DMF"].iter().map(|s| im_spiel(&p, s).unwrap()).collect(); // roh
        assert_eq!(e, [50.0, 46.0, 45.0, 46.0]);
        assert_eq!(anzeige(&p), e[0]);
        p.profil.koerper[4] = 1;
        assert_eq!(im_spiel(&p, "RMF"), Some(44.0), "der schwache Fuß zählt"); // roh
        p.form = -5.0;
        assert!(im_spiel(&p, "AMF").unwrap() < anzeige(&p)); // roh
    }
    /// The weekly report names the overall every page shows on the same day and his base, on every scale, also after a confirmed run; the
    /// change of the week is the step of his base with the form between two reports.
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
            let mit_form = |pl: &Player| if an() { anzeige(pl) + crate::world::form_zuschlag(pl) } else { gezeigt(woche_roh(pl).unwrap()) };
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
                let jetzt: Vec<f32> = kader.iter().map(|&p| c.gesamt(p).wert).collect();
                for (k, &p) in kader.iter().enumerate() {
                    let pl = &c.world.players[p];
                    let b = format!("{:.0}", anzeige(pl));
                    if let Some(z) = text.lines().find(|z| z.starts_with(&format!("• {} ", pl.name))) {
                        let d = z[format!("• {} ", pl.name).len()..].split(' ').next().unwrap().to_string();
                        let mit = crate::tf!("ui.ent.woche.zeile", &pl.name, &d, format!("{:.0}", jetzt[k]), &b);
                        let ohne = crate::tf!("ui.ent.woche.zeile_basis", &pl.name, &d, &b);
                        assert!(z.contains(&mit) || (jetzt[k] == anzeige(pl).round() && z.contains(&ohne)), "{skala:?}: {z} | Gesamtwert {}, Basis {b}", jetzt[k]);
                        if woche > 0 { let x = d.replace('−', "-").parse::<f32>().unwrap(); assert!((x - (mit_form(pl) - vorher[k])).abs() < 0.51, "{skala:?}: {z} | {} {}", mit_form(pl), vorher[k]); }
                        zeilen += 1;
                    }
                    if text.contains(&crate::tf!("ui.ent.woche.dauer_hoch", &pl.name, &b)) { dauer += 1; }
                }
                vorher = kader.iter().map(|&p| mit_form(&c.world.players[p])).collect();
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
        assert_eq!(pl.style, bester(pl, erlaubt(&pl.pos)));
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
            assert_eq!(spiel_hinweis(&p, &p.pos, 0.0), None);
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
    /// The CalcioM scale: strictly rising without jumps, the potential never below the overall, the order of the players as
    /// in the raw values, every way to a number the same one, and the points of a day come off once.
    #[test]
    fn calciom_skala_von_der_weltspitze_bis_ganz_unten() {
        setzen(Skala::CalcioM);
        let k: Vec<f32> = (400..=990).map(|x| kurve(x as f32 / 10.0)).collect();
        assert!(k.windows(2).all(|q| q[1] > q[0] && q[1] - q[0] < 0.35), "rising, no jumps");
        assert_eq!([kurve(20.0), k[0], k[590]], [1.0, 1.0, 99.0]);
        assert!(tafeln()[1].windows(2).all(|q| q[1].0 > q[0].0 && q[1].1 > q[0].1));
        // a better value stays better with the position's correction too
        for s in crate::pesdb::POS { assert!((400..990).all(|x| { let g = |x: f32| x + ausgleich(s, x); g((x + 1) as f32 / 10.0) > g(x as f32 / 10.0) }), "{s}"); }
        for s in crate::pesdb::POS { for t in 0..typen_liste().len() as u8 { assert!((gewichte_cm(s, t).iter().sum::<f32>() - 1.0).abs() < 1e-4, "{s} {t}"); } }
        let mut w = crate::world::testwelt(3);
        let mut v = vec![];
        for (k, p) in w.players.iter_mut().enumerate().take(4000) {
            let b = 40.0 + (k % 58) as f32;
            p.attrs = (0..25).map(|i| (b + ((k * 7 + i * 13) % 11) as f32 - 5.0).clamp(40.0, 99.0)).collect();
            p.ovr = crate::pesdb::ovr(&p.attrs, crate::pesdb::pos_index(&p.pos)).clamp(30.0, 99.0);
            p.pot = p.ovr + (k % 9) as f32 / 4.0 - 0.5;
            let x = anzeige(p);
            assert!(potenzial(p) >= x - 1e-3, "{} {x}", potenzial(p));
            assert_eq!([auf_skala(p, p.ovr), auf_skala(p, p.ovr.round())], [x, x]);
            assert!((karte_basis(p, &p.pos) - x).abs() < 1e-3 && (typen_werte(p, &p.pos)[0].1 - x).abs() < 1e-3);
            // a season's end kept as a whole number is no change, a weaker one is one
            let ganz = wert_spieler(p).round();
            assert_eq!(frueher(p, p.ovr, ganz), x.round());
            assert!(x <= 1.0 || frueher(p, p.ovr, ganz - 1.0) < x);
            // a step of the development joins the two numbers shown
            assert!((x - schritt(p, 2.0) - kurve(skalenwert(p) + typisch(p.ovr - 2.0) - typisch(p.ovr))).abs() < 1e-3);
            v.push((skalenwert(p), x));
            // the best type is the first of the list and has the number of the card, the others not a higher one
            let l = typen_werte(p, "AMF"); // roh
            assert!(p.pos == "GK" || (l[0].1 - karte_basis(p, "AMF")).abs() < 1e-3 && l[0].0 == typen(p, "AMF")[0]); // roh
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(v.windows(2).all(|q| q[0].1 < q[1].1 || q[1].0 - q[0].0 < 1e-4 || q[1].1 == 1.0), "order");
        assert!(v[0].1 < 5.0 && v[v.len() - 1].1 > 90.0);
        // a strange position and new neighbours cost the same points for a good and a weak player
        for b in [60.0, 85.0] {
            let i = w.players.iter().position(|p| p.pos == "CF").unwrap(); // roh
            w.players[i].attrs = vec![b; 25];
            let p = &w.players[i];
            assert!((anzeige(p) - karte_basis(p, "CB") - crate::world::pos_penalty(p, "CB")).abs() < 2.0); // roh
            let e = [("CF".to_string(), i, 0.0)]; // roh
            assert_eq!(elf(&w, &e), karte(&w, i, "CF")); // roh
            assert_eq!(mit_abzug(kurve(b), 3.0), kurve(b) - 3.0);
        }
        // in defensive midfield even a ball winner needs to pass, in the centre of defence much less; every ability helps
        let i = w.players.iter().position(|p| p.pos == "DMF").unwrap(); // roh
        let p = &mut w.players[i];
        p.attrs = vec![80.0; 25];
        for k in [17, 18, 19] { p.attrs[k] = 92.0; }
        let voll = [karte_basis(p, "DMF"), kurve(roh(p, "CB"))]; // roh
        for k in [1, 3, 4, 5] { p.attrs[k] = 60.0; }
        let schwach = [karte_basis(p, "DMF"), kurve(roh(p, "CB"))]; // roh
        assert!(voll[0] - schwach[0] > 5.0 && voll[1] - schwach[1] < 0.7 * (voll[0] - schwach[0]), "{voll:?} {schwach:?}");
        assert!(karte_basis(p, "CB") < anzeige(p), "never better on a strange position"); // roh
        for k in 0..25 { let vor = roh(p, "DMF"); p.attrs[k] += 1.0; assert!(roh(p, "DMF") >= vor); p.attrs[k] -= 1.0; } // roh
        // an old save: a week of the same strength is no change, also when a new style had moved the kept value
        p.ovr = 70.0;
        p.ent.verlauf = [(70.0, 61.0), (70.0, 77.0), (67.0, 77.0), (67.0, 0.0)].map(|(ovr, ovr_cm)| crate::entwicklung::Woche { ovr, ovr_cm, ..Default::default() }).into();
        p.profil.staerke = vec![(0, 70, 61), (1, 66, 0)];
        umstellen(p);
        let x: Vec<f32> = p.ent.verlauf.iter().map(|w| frueher(p, w.ovr, w.ovr_cm)).collect();
        assert!((x[0] - anzeige(p)).abs() < 1e-3 && x[0] == x[1] && x[2] < x[1] && (x[2] - x[3]).abs() < 0.1, "{x:?}");
        assert_eq!(p.ent.verlauf[3].ovr_cm, 0.0, "not kept then");
        assert_eq!((frueher(p, 70.0, p.profil.staerke[0].2 as f32), p.profil.staerke[1].2), (anzeige(p).round(), 0));
        // without abilities: the value typical for his strength
        w.players[0].attrs.clear();
        assert_eq!(anzeige(&w.players[0]), ohne_werte(w.players[0].ovr));
        setzen(Skala::Fl27);
    }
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

    /// Every position has types (two and more), every type has its texts in every language and an icon of its own on a position; the strong
    /// foot decides on the wing; one to three types, close to the best; a plain player gets a neutral type.
    #[test]
    fn spielertypen_je_position() {
        let w = crate::world::testwelt(3);
        let mut p = w.players[0].clone();
        p.attrs = vec![70.0; 25];
        p.form = 0.0;
        let id = |t: u8| typen_liste()[t as usize].id.as_str();
        let gibt = |p: &Player, s: &str, n: &str| moegliche(p, s).any(|t| id(t) == n);
        for s in crate::pesdb::POS {
            p.pos = s.into();
            let m: Vec<u8> = moegliche(&p, s).collect();
            let zeichen: std::collections::HashSet<u8> = m.iter().map(|&t| typen_liste()[t as usize].symbol).collect();
            assert!(m.len() >= 3 && zeichen.len() == m.len(), "{s}");
            assert!((1..=3).contains(&typen(&p, s).len()));
        }
        for t in typen_liste() { for k in [format!("ui.typ.{}", t.id), format!("ui.typ.{}.text", t.id)] { assert_ne!(crate::inhalt::t(&k), k); } }
        p.profil.koerper = [180, 75, 1, 2, 2]; // left-footed
        assert!(gibt(&p, "RWF", "inverted_winger") && !gibt(&p, "RWF", "traditional_winger")); // roh
        assert!(gibt(&p, "LWF", "traditional_winger") && !gibt(&p, "LWF", "inverted_winger")); // roh
        p.profil.koerper[0] = 0;
        assert!(gibt(&p, "LWF", "traditional_winger") && gibt(&p, "LWF", "inverted_winger"), "foot unknown"); // roh
        // what players of FL27 strength 67 to 71 have on average (measured 26.12.2026): no clear profile; then one clear strength each
        let schnitt: [(&str, [u8; 20]); 7] = [
            ("LWF", [67, 73, 74, 71, 69, 68, 68, 60, 64, 67, 77, 78, 69, 63, 63, 72, 71, 52, 53, 59]), // roh
            ("AMF", [69, 74, 73, 71, 73, 72, 68, 60, 67, 70, 72, 73, 70, 63, 63, 72, 71, 56, 58, 62]), // roh
            ("CB", [56, 65, 61, 63, 67, 67, 55, 73, 57, 59, 72, 69, 70, 74, 77, 63, 74, 73, 74, 76]),
            ("LB", [63, 69, 68, 67, 68, 70, 58, 61, 62, 66, 76, 75, 68, 66, 67, 69, 75, 66, 68, 69]),
            ("DMF", [64, 70, 66, 66, 72, 71, 60, 64, 61, 63, 70, 70, 71, 67, 71, 68, 76, 70, 71, 71]), // roh
            ("CMF", [67, 72, 70, 69, 73, 72, 65, 61, 64, 67, 71, 72, 71, 65, 67, 70, 75, 65, 66, 69]), // roh
            ("CF", [73, 70, 69, 69, 67, 63, 73, 72, 62, 65, 74, 72, 74, 71, 74, 69, 72, 50, 51, 63])];
        let mit = |pos: &str, werte: &[usize]| {
            let (mut q, b) = (p.clone(), schnitt.iter().find(|x| x.0 == pos).unwrap().1);
            q.attrs = (0..25).map(|i| b.get(i).map_or(40.0, |x| *x as f32) + if werte.contains(&i) { 12.0 } else { 0.0 }).collect();
            id(typen(&q, pos)[0])
        };
        for (pos, werte, typ) in [("CB", &[][..], "classic_centre_back"), ("LB", &[], "classic_fullback"), ("DMF", &[], "balanced_midfielder"), ("CMF", &[], "balanced_midfielder"), // roh
            ("CB", &[4, 5, 1], "ball_playing_defender"), ("CB", &[10, 11], "cover_defender"), ("CB", &[18, 19, 14], "stopper"), ("LB", &[4, 1, 3], "inverted_fullback"), // roh
            ("DMF", &[18, 19, 16], "ball_winning_midfielder"), ("CMF", &[2, 0, 6], "mezzala"), // roh
            ("CF", &[7, 14, 13], "target_man"), ("CF", &[4, 3, 2], "false_nine"), ("CF", &[10, 11], "advanced_forward"), ("CF", &[16, 19, 18], "pressing_forward"), ("CF", &[0, 6], "poacher")] { // roh
            assert_eq!(mit(pos, werte), typ, "{pos} {werte:?}");
        }
        // awareness without pace: the runner on the last line; with pace the advanced forward. Running and awareness: the Raumdeuter,
        // with quick feet instead the shadow striker
        for (pos, werte, typ) in [("CF", &[0, 15][..], "offside_runner"), ("CF", &[0, 10, 11], "advanced_forward"), ("AMF", &[0, 16], "raumdeuter"), ("AMF", &[0, 11, 2, 6], "shadow_striker"), ("LWF", &[2, 3, 15], "dribbling_winger"), ("LWF", &[5, 10, 16], "traditional_winger")] { // roh
            assert_eq!(mit(pos, werte), typ, "{pos} {werte:?}");
        }
        // the six of 29.12.2026 against their neighbours: carrying the ball against passing it, crossing without pace, heading and
        // passing against holding the middle, running into the channel against pure pace
        for (pos, werte, typ) in [("CB", &[2, 3, 10][..], "ball_carrying_centre_back"), ("LB", &[5, 9], "crossing_specialist"), ("LWF", &[5, 9], "crossing_specialist"), ("DMF", &[7, 4, 5], "half_back"), ("DMF", &[17, 14, 18], "holding_midfielder"), // roh
            ("CMF", &[2, 3, 11], "ball_carrying_midfielder"), ("LWF", &[4, 5, 0], "wide_playmaker"), ("LWF", &[4, 3, 1], "free_roaming_playmaker"), ("CF", &[16, 10, 2], "channel_forward")] { // roh
            assert_eq!(mit(pos, werte), typ, "{pos} {werte:?}");
        }
        assert_eq!(typen_liste().len(), 38);
        // an attacker retrained as a centre-back: his dribbling alone lifts him hardly above the types before (real values, defending 40 and 42)
        let mut q = p.clone();
        q.attrs = [68, 69, 71, 73, 64, 60, 70, 60, 58, 64, 74, 72, 75, 62, 57, 63, 71, 40, 42, 63, 40, 40, 40, 40, 40].map(|x| x as f32).to_vec();
        let (alt, neu): (Vec<_>, Vec<_>) = typen_passung(&q, "CB").into_iter().partition(|x| x.0 < 32); // roh
        assert!(neu[0].1 - alt[0].1 < 0.5, "{} {}", neu[0].1, alt[0].1);
        // form of the day does not touch the type
        let vor = typen(&p, "CMF"); // roh
        p.form = 9.0;
        assert_eq!(typen(&p, "CMF"), vor); // roh
        p.attrs.clear();
        assert!(typen(&p, "CMF").is_empty()); // roh
    }

    /// The groups cover every ability exactly once; unknown values stay unknown; a chosen type only for those who can be it;
    /// the best type groups the list by type.
    #[test]
    fn spielervergleich_gruppen_typen_und_wissen() {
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
        assert_eq!(vergleichswert(&p, &teils, Wahl::Typ, None), None, "a type would tell what the scouts do not know");
        let (wert, typ) = vergleichswert(&p, &alle_k, Wahl::Typ, None).unwrap();
        assert_eq!((wert, typ), (anzeige(&p), typen(&p, "CF").first().copied())); // roh
        let nr = |n: &str| typen_liste().iter().position(|t| t.id == n).unwrap() as u8;
        assert_eq!(vergleichswert(&p, &alle_k, Wahl::Typ, Some(nr("classic_goalkeeper"))), None, "no type of his"); // roh
        let ss = nr("shadow_striker"); // roh
        assert!(vergleichswert(&p, &alle_k, Wahl::Typ, Some(ss)).is_none() && !hat_typ(&p, ss));
        p.pp[crate::pesdb::pos_index("SS") as usize] = 2; // roh
        assert!(vergleichswert(&p, &alle_k, Wahl::Typ, Some(ss)).is_some(), "a position he plays fully counts");
        // grouped by type: a weaker player of the first type sorts above a stronger one of a later type
        assert!(sortwert(Some((60.0, Some(0)))) > sortwert(Some((90.0, Some(1)))));
        assert!(sortwert(Some((90.0, Some(0)))) > sortwert(Some((60.0, Some(0)))));
        assert!(sortwert(None) < sortwert(Some((1.0, Some(typen_liste().len() as u8 - 1)))));
    }

    fn mit_skala<T>(s: Skala, f: impl FnOnce() -> T) -> T { let alt = skala(); setzen(s); let x = f(); setzen(alt); x }
    /// The CalcioM scale on a COPY of a career: every player with his raw and his shown value and the clubs' strengths, as CSV.
    /// CALCIOM_SPIELSTAND=<copy .json> cargo test --release skala_messen -- --ignored --nocapture
    #[test]
    #[ignore]
    fn skala_messen() {
        let Ok(f) = std::env::var("CALCIOM_SPIELSTAND") else { return }; // roh
        let w = crate::game::load(std::path::Path::new(&f)).unwrap().world;
        setzen(Skala::CalcioM);
        for p in w.players.iter().filter(|p| p.team >= 0) {
            let c = &w.clubs[p.team as usize];
            println!("S;{};{};{};{};{};{};{:.1};{:.1};{:.1};{:.1};{:.1};{:.1}", p.name, p.pos, c.name, c.league, p.youth, typen(p, &p.pos).iter().map(|&t| typen_liste()[t as usize].id.as_str()).collect::<Vec<_>>().join("+"), p.ovr, wert_spieler(p), anzeige(p), potenzial(p), karte_basis(p, "CB"), mit_skala(Skala::Fl27, || karte_basis(p, "CB"))); // roh
        }
        // on every position but his own: how well he knows it, shown there and FL27's number there
        for p in w.players.iter().filter(|p| p.team >= 0 && p.attrs.len() == 25 && p.ovr >= 75.0) {
            for (k, s) in crate::pesdb::POS.iter().enumerate().filter(|x| *x.1 != p.pos && *x.1 != "GK" && p.pos != "GK") { println!("P;{};{};{s};{};{:.1};{:.1};{:.1}", p.name, p.pos, p.pp.get(k).copied().unwrap_or(0), anzeige(p), karte_basis(p, s), mit_skala(Skala::Fl27, || karte_basis(p, s))); } // roh
        }
        for c in 0..w.clubs.len() { println!("V;{};{};{:.1};{:.1}", w.clubs[c].name, w.clubs[c].league, verein(&w, c), mit_skala(Skala::Fl27, || verein(&w, c))); } // roh
        setzen(Skala::Fl27);
    }

    /// Check list for Fabian before main (run by hand on a COPY of a career): winners and losers against FL27 and the
    /// top 10 of each type. CALCIOM_SPIELSTAND=<copy .json> cargo test --release wertung_liste -- --ignored --nocapture
    #[test]
    #[ignore]
    fn wertung_liste() {
        let Ok(f) = std::env::var("CALCIOM_SPIELSTAND") else { return }; // roh
        let c = crate::game::load(std::path::Path::new(&f)).unwrap();
        setzen(Skala::CalcioM);
        let mit: Vec<&Player> = c.world.players.iter().filter(|p| p.team >= 0 && p.attrs.len() == 25).collect();
        let verein = |p: &Player| c.world.clubs[p.team as usize].name.clone();
        let mut d: Vec<(f32, &Player)> = mit.iter().filter(|p| p.ovr >= 75.0).map(|p| (anzeige(p) - p.ovr, *p)).collect();
        d.sort_by(|a, b| b.0.total_cmp(&a.0));
        let zeile = |x: &(f32, &Player)| println!("{:+5.1}  {:<28} {:<22} {:<4} FL27 {:.0} CalcioM {:.1}  {}", x.0, x.1.name, verein(x.1), x.1.pos, x.1.ovr, anzeige(x.1), typen(x.1, &x.1.pos).iter().map(|&t| typen_liste()[t as usize].id.as_str()).collect::<Vec<_>>().join(", ")); // roh
        let n = d.len() as f32;
        println!("Spieler mit Verein und Werten: {}; ab FL27 75: {}; mittlere Abweichung {:+.1}", mit.len(), d.len(), d.iter().map(|x| x.0).sum::<f32>() / n); // roh
        println!("\n== Gewinner (ab FL27 75)"); // roh
        d.iter().take(20).for_each(zeile);
        println!("\n== Verlierer (ab FL27 75)"); // roh
        d.iter().rev().take(20).for_each(zeile);
        for (n, t) in typen_liste().iter().enumerate() {
            let mut v: Vec<&&Player> = mit.iter().filter(|p| typen(p, &p.pos).first() == Some(&(n as u8))).collect();
            v.sort_by(|a, b| anzeige(b).total_cmp(&anzeige(a)));
            println!("\n== {}: {} Spieler", t.id, v.len()); // roh
            for p in v.iter().take(10) { println!("{:5.1}  {:<28} {:<22} {:<4} FL27 {:.0}", anzeige(p), p.name, verein(p), p.pos, p.ovr); } // roh
        }
        setzen(Skala::Fl27);
    }
}
