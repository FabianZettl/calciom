//! Standout players of a match (Fabian 02.12.): up to three player cards, each for the one thing a player did far above
//! the usual (threat on goal, playmaking, winning the ball, saves). The same pick for the match report and the TV picture
//! over FL27; the numbers come from the match statistics or live from the game's memory. Thresholds in
//! assets/regeln/herausragend.toml.
use crate::game::Career;
use crate::statistik::{self as st, Stat};
use crate::world::MatchResult;
use pesm_coaching_zone::live::{EventKind, MatchView};

fn r(k: &str) -> f32 { crate::regeln::f("herausragend", k) }

/// One player's numbers in a match: CalcioM player, side (0 home, 1 away), statistics (statistik.rs indices), grade.
pub struct Zeile { pub p: usize, pub seite: u8, pub s: Stat, pub note: Option<f32> }

/// A card: who, for which category, how far above the threshold (1.0 = just on it).
#[derive(Clone, Debug, PartialEq)]
pub struct Karte { pub p: usize, pub seite: u8, pub kat: &'static str, pub mass: f32, pub s: Stat, pub note: Option<f32> }

pub const KATEGORIEN: [&str; 4] = ["torgefahr", "spielgestalter", "abraeumer", "rueckhalt"]; // roh

/// The rows of a simulated or read-back match. The keeper's card says "xG against him" next to the match xG, so it gets
/// the opponents' xG; PSXG counts only shots on target, higher, and after FL27 comes from the model's own shots.
pub fn aus_ergebnis(res: &MatchResult) -> Vec<Zeile> {
    res.stat.iter().map(|(p, s)| {
        let (seite, mut s) = (res.seite(*p), s.clone());
        if st::get(&s, st::PSXG) > 0 { s[st::PSXG] = res.summe(1 - seite, st::XG); }
        Zeile { p: *p, seite, s, note: res.ratings.iter().find(|x| x.0 == *p).map(|x| x.1) }
    }).collect()
}

/// The rows of the running FL27 match. Minutes from the subs; xG per player estimated from his shots as in the read-back
/// (game.rs, on target ×1,25, wide ×0,85) and scaled to the match xG; no key passes live.
pub fn aus_live(c: &Career, m: &MatchView, h: usize, a: usize) -> Vec<Zeile> {
    let idx = crate::livespiel::index(c, h, a);
    let wechsel = |side: usize, slot: usize, kam: bool| m.events.iter().find(|e| matches!(e.kind, EventKind::Sub) && e.side == side && if kam { e.slot == slot } else { e.other == Some(slot) }).map(|e| e.minute);
    let schaetzung = |on: u32, alle: u32| 0.10 * (1.25 * on as f32 + 0.85 * alle.saturating_sub(on) as f32);
    let mut v = vec![];
    for side in 0..2 {
        let summe: f32 = m.players.iter().filter(|x| x.side == side).map(|x| schaetzung(x.on_target, x.shots)).sum();
        let faktor = if summe > 0.0 { m.xg[side] / summe } else { 0.0 };
        for x in m.players.iter().filter(|x| x.side == side && (x.starter || x.came_on)) {
            let Some(&p) = idx.get(&x.id) else { continue };
            let mut s = vec![0u32; st::N];
            s[st::MIN] = if x.came_on { m.minute.saturating_sub(wechsel(side, x.slot, true).unwrap_or(m.minute)) } else if x.went_off { wechsel(side, x.slot, false).unwrap_or(m.minute) } else { m.minute };
            s[st::TORE] = x.goals; s[st::SCHUESSE] = x.shots; s[st::AUFS_TOR] = x.on_target;
            s[st::XG] = (schaetzung(x.on_target, x.shots) * faktor * 1000.0) as u32;
            s[st::PAESSE] = x.passes; s[st::PAESSE_OK] = x.passes_ok;
            s[st::TACKL_OK] = x.duels_won; s[st::ABGEF] = x.interceptions; s[st::PARADEN] = x.saves;
            if c.world.players[p].pos == "GK" { s[st::GEGENTORE] = m.score[1 - side] as u32; } // roh
            v.push(Zeile { p, seite: side as u8, s, note: x.rating });
        }
    }
    v
}

/// How far a player is towards the threshold of a category: 1.0 is just on it, from there on he is on the card list.
fn mass(kat: &str, s: &Stat) -> f32 {
    let g = |i| st::get(s, i) as f32;
    let k = |x: &str| r(&format!("{kat}.{x}"));
    match kat {
        "torgefahr" => (g(st::AUFS_TOR) / k("aufs_tor")).max(g(st::XG) / 1000.0 / k("xg")), // roh
        "spielgestalter" => { // roh
            let quote = if g(st::PAESSE) > 0.0 { g(st::PAESSE_OK) / g(st::PAESSE) } else { 0.0 };
            (if quote >= k(crate::id("quote")) { g(st::PAESSE) / k(crate::id("paesse")) } else { 0.0 }).max(g(st::SCHLUESSEL) / k(crate::id("schluessel")))
        }
        "abraeumer" => (g(st::TACKL_OK) + g(st::ABGEF)) / k("erobert"), // roh
        _ => g(st::PARADEN) / k(crate::id("paraden")),
    }
}
/// The card of one player whatever his numbers: his strongest category. None without match statistics of him.
pub fn von(z: &[Zeile], p: usize) -> Option<Karte> { z.iter().find(|x| x.p == p).and_then(|x| staerkste(x, 0.0)) }
/// His card for the category he is furthest in, when that is above `ab`.
fn staerkste(x: &Zeile, ab: f32) -> Option<Karte> {
    KATEGORIEN.iter().map(|&k| (k, mass(k, &x.s))).filter(|m| m.1 > 0.0 && m.1 >= ab).max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(kat, mass)| Karte { p: x.p, seite: x.seite, kat, mass, s: x.s.clone(), note: x.note })
}

/// Every player above a threshold with his strongest category, furthest above first; the first `max_karten` are the cards.
pub fn alle(z: &[Zeile]) -> Vec<Karte> {
    let mut v: Vec<Karte> = z.iter().filter(|x| st::get(&x.s, st::MIN) as f32 >= r("min_minuten")).filter_map(|x| staerkste(x, 1.0)).collect();
    v.sort_by(|a, b| b.mass.total_cmp(&a.mass));
    v
}
pub fn auswahl(z: &[Zeile]) -> Vec<Karte> { let mut v = alle(z); v.truncate(r("max_karten") as usize); v }

/// A number with decimals, with a comma outside English.
pub fn dez(x: f32, n: usize) -> String { let s = format!("{x:.n$}"); if crate::inhalt::sprache() == crate::inhalt::Sprache::En { s } else { s.replace('.', ",") } }

/// The card's texts: big value, its label, and one line more.
pub fn texte(k: &Karte) -> (String, String, String) {
    let g = |i| st::get(&k.s, i);
    let t = crate::inhalt::t;
    let quote = |s: &Stat| (st::get(s, st::PAESSE_OK) * 100).checked_div(st::get(s, st::PAESSE)).unwrap_or(0);
    match k.kat {
        "torgefahr" => (g(st::AUFS_TOR).to_string(), t("ui.hr.aufs_tor").into(), crate::tf!("ui.hr.xg_tore", dez(g(st::XG) as f32 / 1000.0, 2), g(st::TORE))), // roh
        "spielgestalter" if g(st::SCHLUESSEL) as f32 >= r("spielgestalter.schluessel") => // roh
            (g(st::SCHLUESSEL).to_string(), t("ui.hr.schluessel").into(), crate::tf!("ui.hr.paesse_quote", g(st::PAESSE_OK), g(st::PAESSE), quote(&k.s))),
        "spielgestalter" => (format!("{} %", quote(&k.s)), crate::tf!("ui.hr.paesse", g(st::PAESSE_OK), g(st::PAESSE)), // roh
            if g(st::SCHLUESSEL) > 0 { crate::tf!("ui.hr.schluessel_n", g(st::SCHLUESSEL)) } else { String::new() }),
        "abraeumer" => ((g(st::TACKL_OK) + g(st::ABGEF)).to_string(), t("ui.hr.erobert").into(), crate::tf!("ui.hr.tackl_abgef", g(st::TACKL_OK), g(st::ABGEF))), // roh
        _ => (g(st::PARADEN).to_string(), t("ui.hr.paraden").into(),
            if g(st::PSXG) > 0 { crate::tf!("ui.hr.psxg", dez(g(st::PSXG) as f32 / 1000.0, 1)) } else { crate::tf!("ui.hr.gegentore", g(st::GEGENTORE)) }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn z(p: usize, min: u32, f: &[(usize, u32)]) -> Zeile {
        let mut s = vec![0u32; st::N];
        s[st::MIN] = min;
        for &(i, x) in f { s[i] = x; }
        Zeile { p, seite: 0, s, note: None }
    }
    #[test]
    fn niemand_drueber_leer() {
        assert!(auswahl(&[z(1, 90, &[(st::AUFS_TOR, 2), (st::PAESSE, 40), (st::PAESSE_OK, 39), (st::PARADEN, 3)])]).is_empty());
        assert!(auswahl(&[]).is_empty());
    }
    #[test]
    fn stuermer_mit_sechs_aufs_tor() {
        let k = auswahl(&[z(7, 90, &[(st::AUFS_TOR, 6), (st::XG, 1240), (st::TORE, 2), (st::TACKL_OK, 5)])]);
        assert_eq!((k.len(), k[0].p, k[0].kat), (1, 7, "torgefahr"), "only his strongest category"); // roh
        assert_eq!(texte(&k[0]).0, "6");
    }
    #[test]
    fn mann_des_spiels_auch_unter_der_schwelle() {
        let v = [z(1, 90, &[(st::AUFS_TOR, 2), (st::TORE, 2)]), z(2, 90, &[])];
        assert!(auswahl(&v).is_empty());
        assert_eq!(von(&v, 1).unwrap().kat, "torgefahr"); // roh
        assert_eq!((von(&v, 2), von(&v, 3)), (None, None), "nothing to show");
    }
    #[test]
    fn hoechstens_drei_staerkste_zuerst() {
        let v: Vec<Zeile> = (0..5).map(|i| z(i, 90, &[(st::PARADEN, 5 + i as u32)])).collect();
        let k = auswahl(&v);
        assert_eq!(k.iter().map(|x| x.p).collect::<Vec<_>>(), [4, 3, 2]);
    }
    #[test]
    fn unter_mindestminuten_raus() {
        assert!(auswahl(&[z(1, 20, &[(st::AUFS_TOR, 6)])]).is_empty());
    }
    #[test]
    fn spielgestalter_braucht_quote() {
        assert!(auswahl(&[z(1, 90, &[(st::PAESSE, 80), (st::PAESSE_OK, 64)])]).is_empty(), "80 % is not enough");
        assert_eq!(auswahl(&[z(1, 90, &[(st::PAESSE, 76), (st::PAESSE_OK, 71)])])[0].kat, "spielgestalter"); // roh
    }
}
