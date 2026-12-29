use super::*;

/// Tab „Entwicklung“: history per group with the reasons of the last weeks, phase, focus, traits and progress paths (entwicklung.rs).
/// One row of the statistics tab: text key, how the value is made, fewer is better.
#[derive(Clone, Copy)]
enum StatWert { Zahl(usize), Tausendstel(usize), Quote(usize, usize), JeSchuss, ToreMinusXg, PsxgMinusGt, Einfluss }
const STAT_ZEILEN: [(&str, &[(&str, StatWert, bool)]); 4] = [
    (crate::id("angriff"), &[(crate::id("einfluss"), StatWert::Einfluss, false), (crate::id("tore"), StatWert::Zahl(crate::statistik::TORE), false), (crate::id("xg"), StatWert::Tausendstel(crate::statistik::XG), false), ("tore_minus_xg", StatWert::ToreMinusXg, false),
        (crate::id("schuesse"), StatWert::Zahl(crate::statistik::SCHUESSE), false), ("aufs_tor", StatWert::Zahl(crate::statistik::AUFS_TOR), false), ("xg_je_schuss", StatWert::JeSchuss, false),
        (crate::id("vorlagen"), StatWert::Zahl(crate::statistik::VORLAGEN), false), (crate::id("xa"), StatWert::Tausendstel(crate::statistik::XA), false), (crate::id("schluesselpaesse"), StatWert::Zahl(crate::statistik::SCHLUESSEL), false),
        (crate::id("strafraum"), StatWert::Zahl(crate::statistik::STRAFRAUM), false)]),
    (crate::id("aufbau"), &[(crate::id("paesse"), StatWert::Zahl(crate::statistik::PAESSE), false), (crate::id("passquote"), StatWert::Quote(crate::statistik::PAESSE_OK, crate::statistik::PAESSE), false),
        ("prog_paesse", StatWert::Zahl(crate::statistik::PROG_PAESSE), false), ("prog_laeufe", StatWert::Zahl(crate::statistik::PROG_LAEUFE), false),
        (crate::id("dribblings"), StatWert::Zahl(crate::statistik::DRIBB), false), ("dribbling_quote", StatWert::Quote(crate::statistik::DRIBB_OK, crate::statistik::DRIBB), false),
        (crate::id("flanken"), StatWert::Zahl(crate::statistik::FLANKEN), false), ("flanken_quote", StatWert::Quote(crate::statistik::FLANKEN_OK, crate::statistik::FLANKEN), false),
        (crate::id("ballverluste"), StatWert::Zahl(crate::statistik::BALLVERL), true)]),
    (crate::id("abwehr"), &[(crate::id("tacklings"), StatWert::Zahl(crate::statistik::TACKL), false), ("tackling_quote", StatWert::Quote(crate::statistik::TACKL_OK, crate::statistik::TACKL), false),
        (crate::id("abgefangen"), StatWert::Zahl(crate::statistik::ABGEF), false), (crate::id("blocks"), StatWert::Zahl(crate::statistik::BLOCKS), false), (crate::id("klaerungen"), StatWert::Zahl(crate::statistik::KLAER), false),
        (crate::id("kopfball"), StatWert::Zahl(crate::statistik::KOPF), false), ("kopfball_quote", StatWert::Quote(crate::statistik::KOPF_OK, crate::statistik::KOPF), false),
        (crate::id("fouls"), StatWert::Zahl(crate::statistik::FOULS), true), (crate::id("gelb"), StatWert::Zahl(crate::statistik::GELB), true), (crate::id("rot"), StatWert::Zahl(crate::statistik::ROT), true)]),
    (crate::id("torwart"), &[(crate::id("einfluss"), StatWert::Einfluss, false), (crate::id("gegentore"), StatWert::Zahl(crate::statistik::GEGENTORE), true), (crate::id("paraden"), StatWert::Zahl(crate::statistik::PARADEN), false),
        ("paraden_quote", StatWert::Quote(crate::statistik::PARADEN, crate::statistik::AUFS_TOR), false), ("psxg_minus_gt", StatWert::PsxgMinusGt, false)]),
];
impl StatWert {
    /// The season value and whether it can be shown per 90 (counts) — quotes and per-shot values stay as they are.
    fn wert(self, s: &crate::statistik::Stat) -> Option<(f32, bool)> {
        use crate::statistik::get;
        let g = |i| get(s, i) as f32;
        Some(match self {
            StatWert::Zahl(i) => (g(i), true),
            StatWert::Tausendstel(i) => (g(i) / 1000.0, true),
            // quotes only from 30 attempts on (Konzept 6.1); the keepers' save rate counts the shots on target they faced
            StatWert::Quote(a, b) => {
                let n = if a == crate::statistik::PARADEN { g(crate::statistik::PARADEN) + g(crate::statistik::GEGENTORE) } else { g(b) };
                if n < if a == crate::statistik::PARADEN { 15.0 } else { 30.0 } { return None; }
                (g(a) / n * 100.0, false)
            }
            StatWert::JeSchuss => { if g(crate::statistik::SCHUESSE) < 10.0 { return None; } (g(crate::statistik::XG) / 1000.0 / g(crate::statistik::SCHUESSE), false) }
            StatWert::ToreMinusXg => (g(crate::statistik::TORE) - g(crate::statistik::XG) / 1000.0, false),
            StatWert::PsxgMinusGt => (g(crate::statistik::PSXG) / 1000.0 - g(crate::statistik::GEGENTORE), false),
            StatWert::Einfluss => (crate::statistik::einfluss90(s)?, false),
        })
    }
}
impl StatWert {
    /// The value as compared: counts per 90 (from 90 minutes on), the rest as they are.
    fn p90(self, s: &crate::statistik::Stat) -> Option<f32> {
        let m = crate::statistik::get(s, crate::statistik::MIN) as f32;
        let (v, j) = self.wert(s)?;
        if !j { return Some(v); }
        (m >= 90.0).then(|| v * 90.0 / m)
    }
}
use crate::statistik::pz_von;
/// The open ranking window: player * 1024 + area * 32 + row + 1, 0 when closed.
static STAT_FENSTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static STAT_VORSAISON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static STAT_UMGERECHNET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static STAT_AEHNLICH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Third switch of the view: the values measured in FL27 (fl27_werte.rs).
static STAT_FL27: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static STAT_RAD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn stat_fl27_an() { STAT_FL27.store(true, std::sync::atomic::Ordering::Relaxed); }
pub fn stat_rad_an() { STAT_RAD.store(true, std::sync::atomic::Ordering::Relaxed); }
pub fn stat_fenster_offen(p: usize) -> bool { let f = STAT_FENSTER.load(std::sync::atomic::Ordering::Relaxed); f > 0 && (f - 1) / 1024 == p }
pub fn stat_fenster_auf(p: usize, b: usize, z: usize) { STAT_FENSTER.store(p * 1024 + b * 32 + z + 1, std::sync::atomic::Ordering::Relaxed); }

static STAT_KURZ: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The wheel's comparison group: 0 own league, 1 top 5 leagues, 2 top 10 leagues.
static STAT_TOP: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn stat_rad_top(m: usize) { STAT_TOP.store(m, std::sync::atomic::Ordering::Relaxed); }
/// The comparison on the wheel: (player, compared with); the picker open for a player + 1.
static RAD_VGL: std::sync::Mutex<Option<(usize, usize)>> = std::sync::Mutex::new(None);
static RAD_WAHL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static RAD_SUCHE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
pub fn stat_rad_kurz() { STAT_KURZ.store(true, std::sync::atomic::Ordering::Relaxed); }
/// Preview: the wheel compared with the group's player with most minutes.
pub fn stat_rad_vergleich(c: &Career, p: usize) {
    let pl = &c.world.players[p];
    let liga = if pl.team >= 0 { c.world.clubs[pl.team as usize].league } else { return };
    let gr = crate::scoutbericht::gruppe(&pl.pos);
    let q = crate::statistik::liga_vergleich_spieler(&c.world, liga, gr).0.into_iter().filter(|x| x.0 != p).max_by_key(|x| crate::statistik::get(&x.1, crate::statistik::MIN)).map(|x| x.0);
    *RAD_VGL.lock().unwrap_or_else(|e| e.into_inner()) = q.map(|q| (p, q));
}

/// One wedge: text key, area, percentile, value as shown (per 90 or quote), possession-adjusted, the compared player's
/// percentile, the league ranking it opens (area, row of STAT_ZEILEN).
#[derive(Clone)]
struct Keil { name: String, bereich: usize, pz: Option<f32>, wert: Option<f32>, quote: bool, besitz: bool, vgl: Option<f32>, rang: Option<(usize, usize)> }
/// The wheel as computed once per player, day and setting (the top-league groups take a moment).
#[derive(Clone, Default)]
struct RadDaten { keile: Vec<Keil>, kandidaten: Vec<(usize, u32)>, n: usize, min: u32 }
fn rad_daten(c: &Career, p: usize, st: &crate::statistik::Stat, liga: usize, kurz: bool, top: usize, vgl: Option<usize>) -> RadDaten {
    use crate::statistik as sx;
    let w = &c.world;
    let gr = crate::scoutbericht::gruppe(&w.players[p].pos);
    let kz = sx::rad_kennzahlen(gr, kurz);
    let ligen = if top == 0 { vec![liga] } else { sx::top_ligen(w, top * 5) };
    let g = sx::rad_gruppe(w, liga, gr, &kz, &ligen);
    let gv: Vec<Vec<Option<f32>>> = g.iter().map(|x| x.2.clone()).collect();
    let besitz = |q: usize| if w.players[q].team >= 0 { sx::ballbesitz(w, w.players[q].team as usize, liga) } else { None };
    let min = sx::get(st, sx::MIN);
    let eigen = sx::rad_werte(&kz, st, besitz(p));
    let geglaettet = sx::rad_geglaettet(&eigen, min, &gv);
    let nb = sx::rad_bereiche(gr, kurz).len();
    let pz = |e: &[Option<f32>]| if kurz { sx::bereich_perzentile(&kz, nb, e, &gv) } else { sx::rad_perzentile(&kz, e, &gv) };
    // the compared player is one of the group: his values as ranked there
    let vgl_pz = vgl.and_then(|q| g.iter().find(|x| x.0 == q)).map(|x| pz(&sx::rad_geglaettet(&x.2, x.1, &gv)));
    let eigen_pz = pz(&geglaettet);
    let keile = if kurz {
        (0..nb).map(|b| Keil { name: crate::inhalt::t(&format!("ui.stat.rad_bereich.{}", sx::rad_bereiche(gr, true)[b].0)).to_string(), bereich: b, pz: eigen_pz[b], wert: None, quote: false, besitz: kz.iter().any(|z| z.bereich == b && z.besitz), vgl: vgl_pz.as_ref().and_then(|v| v[b]), rang: None }).collect()
    } else {
        kz.iter().enumerate().map(|(k, z)| Keil { name: crate::inhalt::t(&format!("ui.stat.{}", z.key)).to_string(), bereich: z.bereich, pz: eigen_pz[k], wert: eigen[k], quote: z.quote, besitz: z.besitz, vgl: vgl_pz.as_ref().and_then(|v| v[k]),
            rang: STAT_ZEILEN.iter().enumerate().find_map(|(b, zeilen)| zeilen.1.iter().position(|x| x.0 == z.key).map(|r| (b, r))).filter(|_| !z.besitz) }).collect()
    };
    let mut kandidaten: Vec<(usize, u32)> = g.iter().filter(|x| x.0 != p).map(|x| (x.0, x.1)).collect();
    kandidaten.sort_by_key(|x| std::cmp::Reverse(x.1));
    kandidaten.dedup_by_key(|x| x.0);
    RadDaten { keile, kandidaten, n: g.len(), min }
}

/// Statistik Teil 10.4, the performance wheel: one wedge per number (or per area in "Kurz"), its length the percentile
/// against the comparison group, coloured by area, the value in a box at its end; rings at 25/50/75/100; a compared
/// player as a dashed arc. Returns the clicked wedge.
fn perzentil_rad(ui: &mut Ui, r: Rect, keile: &[Keil], farben: &[Color]) -> Option<usize> {
    let mut geklickt = None;
    let n = keile.len().max(1);
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let rmax = ((r.w - 300.0).min(r.h - 96.0) / 2.0).max(60.0);
    let keil = |a0: f32, a1: f32, rad: f32, col: Color| {
        let schritte = 12;
        for k in 0..schritte {
            let (u, v) = (a0 + (a1 - a0) * k as f32 / schritte as f32, a0 + (a1 - a0) * (k + 1) as f32 / schritte as f32);
            draw_triangle(vec2(cx, cy), vec2(cx + rad * u.cos(), cy + rad * u.sin()), vec2(cx + rad * v.cos(), cy + rad * v.sin()), col);
        }
    };
    let schritt = std::f32::consts::TAU / n as f32;
    let winkel = |i: usize| { let a0 = -std::f32::consts::FRAC_PI_2 + i as f32 * schritt + 0.015; (a0, a0 + schritt - 0.03) };
    for (i, k) in keile.iter().enumerate() {
        let (a0, a1) = winkel(i);
        keil(a0, a1, rmax, alpha(Theme::text(), 0.05));
        if let Some(pz) = k.pz { keil(a0, a1, rmax * (pz / 100.0).clamp(0.03, 1.0), alpha(farben[k.bereich], 0.88)); }
    }
    for q in [0.25, 0.5, 0.75, 1.0] { draw_circle_lines(cx, cy, rmax * q, 1.0, alpha(Theme::text(), if q == 1.0 { 0.3 } else { 0.16 })); }
    for (q, t) in [(0.25, "25"), (0.5, "50"), (0.75, "75")] { ui.text_center(t, cx + 3.0, cy - rmax * q + 11.0, 10.0, Theme::gedaempft()); } // roh
    for (i, k) in keile.iter().enumerate() {
        let (a0, a1) = winkel(i);
        let am = (a0 + a1) / 2.0;
        // the compared player: a dashed arc over the wedge
        if let Some(v) = k.vgl {
            let rv = rmax * (v / 100.0).clamp(0.03, 1.0);
            let teile = 7;
            for j in (0..teile).step_by(2) {
                let (u, w) = (a0 + (a1 - a0) * j as f32 / teile as f32, a0 + (a1 - a0) * (j + 1) as f32 / teile as f32);
                draw_line(cx + rv * u.cos(), cy + rv * u.sin(), cx + rv * w.cos(), cy + rv * w.sin(), 3.0, Theme::text());
            }
        }
        // the value per 90 (or the quote) in a small box at the wedge's end
        let txt = match (k.wert, k.pz) {
            (Some(x), _) if k.quote => format!("{x:.0}%"),
            (Some(x), _) => if x.abs() >= 10.0 { format!("{x:.1}") } else { format!("{x:.2}") },
            (None, Some(pz)) => format!("{pz:.0}"),
            _ => "–".into(),
        };
        let rb = (rmax * k.pz.unwrap_or(0.0) / 100.0 - 16.0).max(rmax * 0.42);
        let bw = ui.measure(&txt, 12.0) + 10.0;
        let (bx, by) = (cx + rb * am.cos(), cy + rb * am.sin());
        rrect(bx - bw / 2.0, by - 10.0, bw, 20.0, 5.0, Theme::flaeche());
        rrect_line(bx - bw / 2.0, by - 10.0, bw, 20.0, 5.0, farben[k.bereich]);
        ui.text_center(&txt, bx, by + 4.5, 12.0, Theme::text());
        // name outside, the percentile in a pill of the area's colour
        // on an ellipse, pushed sideways by the root of the cosine so the two wedges at the top and bottom don't meet
        let (lx, ly) = (cx + (rmax + 16.0) * am.cos() + 64.0 * am.cos().signum() * am.cos().abs().sqrt(), cy + (rmax + 26.0) * am.sin());
        let name = format!("{}{}", k.name, if k.besitz { "*" } else { "" });
        ui.text_center(&ui.fit(&name, 13.0, 128.0), lx, ly - 2.0, 13.0, Theme::text());
        let pt = k.pz.map_or("–".to_string(), |x| format!("{x:.0}"));
        let pw = ui.measure(&pt, 12.0) + 14.0;
        rrect(lx - pw / 2.0, ly + 4.0, pw, 18.0, 9.0, farben[k.bereich]);
        ui.text_center(&pt, lx, ly + 17.0, 12.0, hex(0xffffff));
        let lr = Rect::new(lx - 66.0, ly - 18.0, 132.0, 42.0);
        if k.rang.is_some() {
            if ui.hover(lr) { rrect_line(lr.x, lr.y, lr.w, lr.h, 6.0, alpha(farben[k.bereich], 0.7)); }
            if ui.hit(lr) { geklickt = Some(i); }
        }
    }
    geklickt
}

/// The wheel tab view: switches, the wheel, its legend and the picker of the compared player. Returns the ranking to open.
#[allow(clippy::too_many_arguments)]
fn leistungsrad(ui: &mut Ui, v: &mut View, c: &Career, p: usize, r: Rect, st: &crate::statistik::Stat, liga: usize, erweitert: bool) -> Option<(usize, usize)> {
    use std::sync::atomic::Ordering::Relaxed;
    let pl = &c.world.players[p];
    let gr = crate::scoutbericht::gruppe(&pl.pos);
    ui.card_titled(r, &crate::tf!("ui.stat.rad_titel", pl.name.clone()), Theme::akzent());
    let (kurz, top) = (STAT_KURZ.load(Relaxed), STAT_TOP.load(Relaxed));
    // the switches on the right of the title band
    let mut x = r.x + r.w - 14.0;
    let vgl_jetzt = RAD_VGL.lock().unwrap_or_else(|e| e.into_inner()).filter(|x| x.0 == p).map(|x| x.1);
    let wahl_offen = RAD_WAHL.load(Relaxed) == p + 1;
    x -= 170.0;
    if ui.button(Rect::new(x, r.y + 6.0, 170.0, 30.0), crate::inhalt::t(if vgl_jetzt.is_some() { "ui.stat.rad_vergleich_aus" } else { "ui.stat.rad_vergleichen" }), wahl_offen) {
        if vgl_jetzt.is_some() { *RAD_VGL.lock().unwrap_or_else(|e| e.into_inner()) = None; } else { RAD_WAHL.store(if wahl_offen { 0 } else { p + 1 }, Relaxed); RAD_SUCHE.lock().unwrap_or_else(|e| e.into_inner()).clear(); }
    }
    x -= 390.0;
    if let Some(i) = ui.segment(Rect::new(x, r.y + 6.0, 380.0, 30.0), &[crate::inhalt::t("ui.stat.rad_liga"), crate::inhalt::t("ui.stat.rad_top5"), crate::inhalt::t("ui.stat.rad_top10")], top) { STAT_TOP.store(i, Relaxed); }
    x -= 270.0;
    if let Some(i) = ui.segment(Rect::new(x, r.y + 6.0, 260.0, 30.0), &[crate::inhalt::t("ui.stat.rad_ausfuehrlich"), crate::inhalt::t("ui.stat.rad_kurz")], kurz as usize) { STAT_KURZ.store(i == 1, Relaxed); }
    let innen = Rect::new(r.x + 14.0, r.y + 48.0, r.w - 28.0, r.h - 56.0);
    if !erweitert { ui.paragraph(crate::inhalt::t("ui.stat.nur_basis"), innen.x, innen.y + 20.0, 15.0, innen.w, Theme::text2()); return None; }
    let min = crate::statistik::get(st, crate::statistik::MIN);
    if liga >= c.world.leagues.len() { ui.paragraph(crate::inhalt::t("ui.stat.rad_leer"), innen.x, innen.y + 20.0, 15.0, innen.w, Theme::text2()); return None; }
    if min < 300 { ui.paragraph(&crate::tf!("ui.stat.rad_zu_wenig", min), innen.x, innen.y + 20.0, 15.0, innen.w, Theme::text2()); return None; }
    // computed once per player, day and setting, not every frame (the top-league groups go through up to ten leagues)
    static CACHE: std::sync::Mutex<Option<((usize, u32, bool, usize, Option<usize>), RadDaten)>> = std::sync::Mutex::new(None);
    let key = (p, c.abs(), kurz, top, vgl_jetzt);
    let d = {
        let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if g.as_ref().map(|x| x.0) != Some(key) { *g = Some((key, rad_daten(c, p, st, liga, kurz, top, vgl_jetzt))); }
        g.as_ref().map(|x| x.1.clone()).unwrap_or_default()
    };
    let farben: Vec<Color> = crate::statistik::rad_bereiche(gr, kurz).iter().map(|x| hex(x.1)).collect();
    let liga_name = c.world.leagues[liga].anzeige();
    let gruppe_text = if top > 0 { crate::tf!("ui.stat.rad_gruppe_top", d.n, crate::inhalt::t(&format!("ui.stat.gruppe_lang.{gr}")), top * 5, liga_name) } else { crate::tf!("ui.stat.rad_gruppe_liga", d.n, crate::inhalt::t(&format!("ui.stat.gruppe_lang.{gr}")), liga_name) };
    // a column on the left (the wheel's corners are free): what he is compared with, few minutes, the legend
    let lw = 250.0;
    let mut y = innen.y + 16.0;
    y += ui.paragraph(&gruppe_text, innen.x, y, 13.0, lw, Theme::text2()) + 10.0;
    if d.min < 900 { ui.paragraph(&crate::tf!("ui.stat.rad_wenig", d.min), innen.x, y, 13.0, lw, Theme::achtung()); }
    let rechts = if wahl_offen { 380.0 } else { 0.0 };
    let rr = Rect::new(innen.x + lw * 0.6, innen.y, innen.w - lw * 0.6 - rechts, innen.h);
    let mut oeffnen = None;
    if d.keile.iter().filter(|k| k.pz.is_some()).count() < 3 || d.n < 5 { ui.paragraph(crate::inhalt::t("ui.stat.rad_leer"), innen.x + lw + 20.0, innen.y + 20.0, 15.0, innen.w - lw - 20.0, Theme::text2()); }
    else if let Some(i) = perzentil_rad(ui, rr, &d.keile, &farben) { oeffnen = d.keile[i].rang; }
    let bereiche = crate::statistik::rad_bereiche(gr, kurz);
    let zeilen = bereiche.len() + d.keile.iter().any(|k| k.besitz) as usize + vgl_jetzt.is_some() as usize;
    let mut ly = innen.y + innen.h - 8.0 - (zeilen as f32 - 1.0) * 22.0;
    for (i, (k, _)) in bereiche.iter().enumerate() {
        rrect(innen.x, ly - 11.0, 12.0, 12.0, 3.0, farben[i]);
        ui.text(crate::inhalt::t(&format!("ui.stat.rad_bereich.{k}")), innen.x + 20.0, ly, 13.0, Theme::text());
        ly += 22.0;
    }
    if d.keile.iter().any(|k| k.besitz) { ui.text(crate::inhalt::t("ui.stat.rad_besitz"), innen.x, ly, 13.0, Theme::text2()); ly += 22.0; }
    if let Some(q) = vgl_jetzt {
        for j in 0..2 { draw_line(innen.x + j as f32 * 8.0, ly - 5.0, innen.x + j as f32 * 8.0 + 5.0, ly - 5.0, 3.0, Theme::text()); }
        ui.text(&ui.fit(&crate::tf!("ui.stat.rad_vergleich_mit", c.world.players[q].name.clone()), 13.0, lw - 20.0), innen.x + 20.0, ly, 13.0, Theme::text());
    }
    // the picker: players of the comparison group by minutes, with a search
    if wahl_offen {
        let pr = Rect::new(innen.x + innen.w - 366.0, innen.y + 4.0, 366.0, innen.h - 8.0);
        rrect(pr.x, pr.y, pr.w, pr.h, 10.0, Theme::erhoehung());
        ui.text_semi(&ui.fit(&crate::tf!("ui.stat.rad_wahl_titel", pl.name.clone()), 15.0, pr.w - 24.0), pr.x + 12.0, pr.y + 24.0, 15.0, Theme::text());
        let mut s = RAD_SUCHE.lock().unwrap_or_else(|e| e.into_inner()).clone();
        ui.input(Rect::new(pr.x + 12.0, pr.y + 36.0, pr.w - 24.0, 32.0), &mut s, true, crate::inhalt::t("ui.stat.rad_suche"));
        *RAD_SUCHE.lock().unwrap_or_else(|e| e.into_inner()) = s.clone();
        let sl = s.to_lowercase();
        let ra = Rect::new(pr.x, pr.y + 76.0, pr.w, pr.h - 80.0);
        let sr = bereich(ui, v, ra);
        let mut yy = ra.y + 22.0 - sr;
        for &(q, m) in d.kandidaten.iter().filter(|x| sl.is_empty() || c.world.players[x.0].name.to_lowercase().contains(&sl)).take(200) {
            let pq = &c.world.players[q];
            let zr = Rect::new(pr.x + 6.0, yy - 19.0, pr.w - 12.0, 28.0);
            if ui.hover(zr) { rrect(zr.x, zr.y, zr.w, zr.h, 5.0, Theme::ueberlagerung()); }
            ui.pos_tag(pr.x + 12.0, yy - 5.0, pos_de(&pq.pos));
            let club = if pq.team >= 0 { c.world.clubs[pq.team as usize].short.clone() } else { "–".into() };
            ui.text(&ui.fit(&format!("{} · {club}", pq.name), 14.0, pr.w - 140.0), pr.x + 56.0, yy, 14.0, Theme::text());
            ui.text_right(&crate::tf!("ui.stat.rad_minuten", m), pr.x + pr.w - 14.0, yy, 13.0, Theme::text2());
            if ui.hit(zr) { *RAD_VGL.lock().unwrap_or_else(|e| e.into_inner()) = Some((p, q)); RAD_WAHL.store(0, Relaxed); }
            yy += 30.0;
        }
        bereich_ende(ra, sr, yy);
        if is_key_pressed(KeyCode::Escape) { RAD_WAHL.store(0, Relaxed); }
    }
    oeffnen
}

/// Statistics tab (konzepte/spielerstatistiken.md Teil 10.1): context, then per area the season value, per 90 and the
/// percentile against the same position group of his league. Extended numbers for the own league, own players and players
/// the scouts know well; others show only the basics.
pub(super) fn statistik_reiter(ui: &mut Ui, v: &mut View, c: &Career, p: usize, own: bool, cy: f32, ch: f32) {
    use crate::statistik::{get, MIN, SPIELE};
    let pl = &c.world.players[p];
    let vor = STAT_VORSAISON.load(std::sync::atomic::Ordering::Relaxed);
    let liga = if pl.team >= 0 { c.world.clubs[pl.team as usize].league } else { usize::MAX };
    // a summary-level league has no match trace: projected numbers, marked so (Konzept 5.2)
    let hoch = !vor && pl.profil.saison.is_empty() && liga < c.world.leagues.len() && c.world.leagues[liga].detail == 2;
    let geschaetzt = if hoch { crate::statistik::hochrechnen(&c.world, p) } else { vec![] };
    let vor_geschaetzt = vor && pl.profil.vorsaison.is_empty() && c.world.season == 0;
    let geschaetzt = if vor_geschaetzt { crate::statistik::vorsaison_geschaetzt(&c.world, p) } else { geschaetzt };
    let st = if vor_geschaetzt || hoch { &geschaetzt } else if vor { &pl.profil.vorsaison } else { &pl.profil.saison };
    // the table shows the league figures, the same the percentile ranks (Fabian 24.11.: value and percentile disagreed,
    // the table had all competitions); results-only leagues and last season keep their own figures
    let st_liga: crate::statistik::Stat = if vor || hoch { st.clone() } else { pl.in_liga(liga).st };
    let st: &crate::statistik::Stat = if liga < c.world.leagues.len() && !vor && !hoch { &st_liga } else { st };
    let erweitert = own || crate::pages::markt_erweitert(c, p);
    let kopf = Rect::new(x0() + 4.0, cy, cbreite(), 64.0);
    ui.card(kopf);
    let min = get(st, MIN);
    let ampel = if min >= 1800 { Theme::gut() } else if min >= 900 { Theme::achtung() } else { Theme::problem() };
    draw_circle(kopf.x + 22.0, kopf.y + 24.0, 6.0, ampel);
    // the two lines stop before the switches on the right (Fabian 24.11.: the pills lay over the minutes)
    let platz = (kopf.w - 1010.0 - 52.0).max(120.0);
    let kontext = crate::tf!("ui.stat.kontext", min, get(st, SPIELE), if liga < c.world.leagues.len() { c.world.leagues[liga].anzeige() } else { "–".into() });
    ui.text(&ui.fit(&kontext, 16.0, platz), kopf.x + 36.0, kopf.y + 29.0, 16.0, Theme::text());
    let quelle = crate::inhalt::t(if vor_geschaetzt { "ui.stat.vorsaison_geschaetzt" } else if hoch { "ui.stat.quelle_hochgerechnet" } else if min == 0 { "ui.stat.keine_daten" } else if min < 900 { "ui.stat.wackeln" } else { "ui.stat.quelle_simuliert" });
    ui.text(&ui.fit(quelle, 13.0, platz), kopf.x + 36.0, kopf.y + 52.0, 13.0, Theme::gedaempft());
    if ui.info(Rect::new(kopf.x + 30.0, kopf.y + 10.0, platz, 50.0)) { *ui.tooltip.borrow_mut() = Some(format!("{kontext}\n{quelle}")); }
    if let Some(i) = ui.segment(Rect::new(kopf.x + kopf.w - 300.0, kopf.y + 14.0, 286.0, 32.0), &[crate::inhalt::t("ui.saison.diese_saison"), crate::inhalt::t("ui.stat.vorsaison")], vor as usize) {
        STAT_VORSAISON.store(i == 1, std::sync::atomic::Ordering::Relaxed);
    }
    // Konzept 6.3: "what would that be with us?" for a player of another league
    let fremd = liga < c.world.leagues.len() && liga != c.league();
    let um = fremd && STAT_UMGERECHNET.load(std::sync::atomic::Ordering::Relaxed);
    if fremd {
        let d = crate::statistik::liga_staerke(&c.world, liga) - crate::statistik::liga_staerke(&c.world, c.league());
        let br = Rect::new(kopf.x + kopf.w - 600.0, kopf.y + 14.0, 286.0, 32.0);
        if ui.button(br, &crate::tf!("ui.stat.umrechnen", format!("{:+.0}", d).replace('-', "−")), um) { STAT_UMGERECHNET.store(!um, std::sync::atomic::Ordering::Relaxed); }
    }
    // Konzept 7.3: "Finde einen wie ihn" — the look-alikes by numbers among players whose numbers we see
    let aehnlich = STAT_AEHNLICH.load(std::sync::atomic::Ordering::Relaxed);
    // one switch for the three views: numbers, percentile wheel, look-alikes
    let rad = STAT_RAD.load(std::sync::atomic::Ordering::Relaxed);
    let fl27 = own && c.feature("fl27_werte"); // roh
    let ansicht = if fl27 && STAT_FL27.load(std::sync::atomic::Ordering::Relaxed) { 3 } else if aehnlich { 2 } else { rad as usize };
    let mut wahl = vec![crate::inhalt::t("ui.stat.zahlen"), crate::inhalt::t("ui.stat.rad"), crate::inhalt::t("ui.stat.wie_ihn")];
    if fl27 { wahl.push(crate::inhalt::t("ui.werte.reiter")); }
    if let Some(i) = ui.segment(Rect::new(kopf.x + kopf.w - 1010.0, kopf.y + 14.0, if fl27 { 680.0 } else { 396.0 }, 32.0), &wahl, ansicht) {
        STAT_FL27.store(i == 3, std::sync::atomic::Ordering::Relaxed);
        STAT_RAD.store(i == 1, std::sync::atomic::Ordering::Relaxed);
        STAT_AEHNLICH.store(i == 2, std::sync::atomic::Ordering::Relaxed);
    }
    if ansicht == 3 { werte_profil(ui, c, p, Rect::new(x0() + 4.0, cy + 76.0, cbreite(), ch - 76.0)); return; }
    if aehnlich {
        STAT_FENSTER.store(0, std::sync::atomic::Ordering::Relaxed);
        let r = Rect::new(x0() + 4.0, cy + 76.0, cbreite(), ch - 76.0);
        ui.card_titled(r, &crate::tf!("ui.stat.wie_titel", pl.name.clone()), Theme::akzent());
        // computed once per player and day, not every frame (Fabian 24.11.: the page hung and was hard to leave)
        static CACHE: std::sync::Mutex<Option<((usize, u32), Vec<(usize, f32)>)>> = std::sync::Mutex::new(None);
        let key = (p, c.abs());
        let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if g.as_ref().map(|x| x.0) != Some(key) {
            let kand: Vec<usize> = (0..c.world.players.len()).filter(|&q| !c.gehoert_uns(q) && crate::pages::markt_erweitert(c, q)).collect();
            *g = Some((key, crate::statistik::aehnliche(&c.world, p, &kand, 15)));
        }
        let liste = g.as_ref().map(|x| x.1.clone()).unwrap_or_default();
        drop(g);
        if liste.is_empty() { ui.paragraph(crate::inhalt::t("ui.stat.wie_leer"), r.x + 14.0, r.y + 60.0, 15.0, r.w - 28.0, Theme::text2()); return; }
        // the best three as cards (Fabian 24.11.: "still loveless"): photo, club, age, value, the similarity, and his key
        // numbers per 90 next to the model's, so the likeness shows
        let gr = crate::scoutbericht::gruppe(&pl.pos);
        let kern = crate::statistik::kernzahlen(gr);
        let (vorbild, _) = crate::statistik::saison_von(&c.world, p);
        let kw = (r.w - 28.0 - 24.0) / 3.0;
        let kh = 300.0f32.min(r.h * 0.6);
        for (k, &(q, sim)) in liste.iter().take(3).enumerate() {
            let pq = &c.world.players[q];
            let kr = Rect::new(r.x + 14.0 + k as f32 * (kw + 12.0), r.y + 54.0, kw, kh);
            let farbe = crate::pages::spieler_farben(c, q).0;
            rrect(kr.x, kr.y, kr.w, kr.h, 12.0, Theme::erhoehung());
            rrect(kr.x, kr.y, kr.w, 70.0, 12.0, alpha(farbe, 0.85));
            if ui.hover(kr) { rrect_line(kr.x, kr.y, kr.w, kr.h, 12.0, Theme::akzent()); }
            ui.player_photo(kr.x + 44.0, kr.y + 52.0, 32.0, pq.id, &pq.name);
            ui.title(&ui.fit(&pq.name, 20.0, kr.w - 170.0), kr.x + 86.0, kr.y + 32.0, 20.0, hex(0xffffff));
            if pq.team >= 0 { let cl = &c.world.clubs[pq.team as usize]; ui.club_crest(kr.x + kr.w - 30.0, kr.y + 30.0, 16.0, cl.id, farbe, &cl.short); }
            ui.text(&ui.fit(&if pq.team >= 0 { c.world.clubs[pq.team as usize].name.clone() } else { crate::inhalt::t("ui.wort.vereinslos").to_string() }, 13.0, kr.w - 140.0), kr.x + 86.0, kr.y + 54.0, 13.0, alpha(hex(0xffffff), 0.85));
            ui.pos_tag(kr.x + 86.0, kr.y + 84.0, pos_de(&pq.pos));
            ui.text(&format!("{} · {}", crate::tf!("ui.wort.jahre_alt", pq.age), c.wert_text(q)), kr.x + 130.0, kr.y + 89.0, 13.0, Theme::text2());
            ui.title(&format!("{sim:.0} %"), kr.x + kr.w - 76.0, kr.y + 94.0, 24.0, Theme::akzent());
            ui.text_right(crate::inhalt::t("ui.stat.aehnlich"), kr.x + kr.w - 12.0, kr.y + 108.0, 11.0, Theme::gedaempft());
            let (sq, _) = crate::statistik::saison_von(&c.world, q);
            let mut y = kr.y + 132.0;
            for (key, f, quote) in kern.iter().take(6) {
                let (a, b) = (f(&sq), f(&vorbild));
                let fmt = |x: Option<f32>| x.map(|v| if *quote { format!("{v:.0} %") } else { format!("{v:.2}") }).unwrap_or_else(|| "–".into());
                ui.text(&ui.fit(crate::inhalt::t(&format!("ui.stat.{key}")), 12.0, kr.w * 0.5), kr.x + 12.0, y, 12.0, Theme::text2());
                ui.text_right(&fmt(a), kr.x + kr.w * 0.78, y, 13.0, Theme::text());
                ui.text_right(&fmt(b), kr.x + kr.w - 12.0, y, 12.0, Theme::gedaempft());
                y += 22.0;
                if y > kr.y + kr.h - 40.0 { break; }
            }
            ui.text_right(&crate::tf!("ui.stat.vorbild_spalte", pl.kurz()), kr.x + kr.w - 12.0, kr.y + 124.0 - 4.0, 10.0, Theme::gedaempft());
            if let Some(m) = c.machbar(q, false) { ui.text(&ui.fit(crate::inhalt::t(m), 12.0, kr.w - 24.0), kr.x + 12.0, kr.y + kr.h - 14.0, 12.0, Theme::problem()); }
            if ui.hit(kr) { v.sel_player = Some(q); v.modal = crate::pages::Modal::Player(q); }
        }
        let ra = Rect::new(r.x, r.y + 54.0 + kh + 8.0, r.w, r.h - (54.0 + kh + 12.0));
        let sr = bereich(ui, v, ra);
        let mut y = r.y + 54.0 + kh + 34.0 - sr;
        for (q, sim) in liste.into_iter().skip(3) {
            let pq = &c.world.players[q];
            let rr = Rect::new(r.x + 8.0, y - 20.0, r.w - 16.0, 30.0);
            if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, Theme::ueberlagerung()); }
            ui.text(&format!("{sim:.0} %"), r.x + 16.0, y, 15.0, Theme::akzent());
            ui.pos_tag(r.x + 80.0, y - 5.0, pos_de(&pq.pos));
            ui.text(&ui.fit(&format!("{} · {}", pq.name, pq.age), 15.0, r.w * 0.35 - 44.0), r.x + 124.0, y, 15.0, Theme::text());
            let club = if pq.team >= 0 { c.world.clubs[pq.team as usize].name.clone() } else { String::new() };
            ui.text(&ui.fit(&club, 14.0, r.w * 0.25), r.x + r.w * 0.42, y, 14.0, Theme::text2());
            ui.text(&c.wert_text(q), r.x + r.w * 0.70, y, 14.0, Theme::text());
            if let Some(k) = c.machbar(q, false) { ui.text_right(crate::inhalt::t(k), r.x + r.w - 16.0, y, 13.0, Theme::problem()); }
            if ui.hit(rr) { v.sel_player = Some(q); v.modal = crate::pages::Modal::Player(q); }
            y += 32.0;
        }
        bereich_ende(ra, sr, y);
        return;
    }
    let um_art = |b: usize, w: StatWert| -> u8 { if matches!(w, StatWert::Quote(..)) { 4 } else { [0u8, 1, 2, 3][b] } };
    let um_f = |b: usize, w: StatWert, x: f32| -> f32 { if um && !matches!(w, StatWert::Zahl(crate::statistik::GELB) | StatWert::Zahl(crate::statistik::ROT)) { crate::statistik::umrechnen(&c.world, x, liga, c.league(), um_art(b, w)) } else { x } };
    // the comparison group: same position group in his league, at least 900 league minutes (earlier in the season: at
    // least 45 % of the most-used player's minutes, so the bars mean something from the first weeks)
    let gr = crate::scoutbericht::gruppe(&pl.pos);
    let (gruppe, schwelle) = if liga < c.world.leagues.len() && !vor { crate::statistik::liga_vergleich_spieler(&c.world, liga, gr) } else { (vec![], 0) };
    let liga_name = if liga < c.world.leagues.len() { c.world.leagues[liga].anzeige() } else { "–".into() };
    let bereiche: Vec<usize> = if gr == crate::id("tw") { vec![3, 1] } else { vec![0, 1, 2] };
    // always say what he is compared with (Fabian 24.11.)
    let vergleich = if gruppe.len() >= 5 { crate::tf!("ui.stat.vergleich", gruppe.len(), crate::inhalt::t(&format!("ui.stat.gruppe_lang.{gr}")), liga_name.clone(), schwelle) }
        else if vor { crate::inhalt::t("ui.stat.vergleich_vorsaison").to_string() } else { crate::inhalt::t("ui.stat.vergleich_zu_klein").to_string() };
    let rad = STAT_RAD.load(std::sync::atomic::Ordering::Relaxed);
    // the wheel says itself what it compares with (league or world)
    if !rad { ui.text(&ui.fit(&vergleich, 14.0, cbreite() - 24.0), x0() + 16.0, cy + 92.0, 14.0, Theme::text2()); }
    let oben = if rad { cy + 76.0 } else { cy + 104.0 };
    // the ranking window is modal: everything under it gets no mouse until it closes
    // over the whole profile below the tabs, so the rankings have room
    let fr = { let w = (cbreite() - 80.0).min(900.0); let y = seite_oben() + 36.0; Rect::new(x0() + 4.0 + (cbreite() - w) / 2.0, y, w, (cy + ch - y).min(720.0)) };
    let fenster = STAT_FENSTER.load(std::sync::atomic::Ordering::Relaxed);
    let offen = (fenster > 0 && (fenster - 1) / 1024 == p).then(|| ((fenster - 1) % 1024 / 32, (fenster - 1) % 32));
    let (maus, klick) = (ui.mouse, ui.clicked);
    if offen.is_some() { ui.mouse = vec2(-1.0e4, -1.0e4); ui.clicked = false; }
    let mut oeffnen: Option<(usize, usize)> = None;
    if STAT_RAD.load(std::sync::atomic::Ordering::Relaxed) {
        let r = Rect::new(x0() + 4.0, oben, cbreite(), ch - (oben - cy));
        if vor { ui.card_titled(r, &crate::tf!("ui.stat.rad_titel", pl.name.clone()), Theme::akzent()); ui.paragraph(crate::inhalt::t("ui.stat.rad_leer"), r.x + 14.0, r.y + 62.0, 15.0, r.w - 28.0, Theme::text2()); }
        else { oeffnen = leistungsrad(ui, v, c, p, r, &st_liga, liga, erweitert); }
    } else {
    let spalten = if bereiche.len() == 3 { 3 } else { 2 };
    let bw = (cbreite() - 12.0 * (spalten as f32 - 1.0)) / spalten as f32;
    for (k, &b) in bereiche.iter().enumerate() {
        let r = Rect::new(x0() + 4.0 + k as f32 * (bw + 12.0), oben, bw, ch - (oben - cy));
        let (name, zeilen) = STAT_ZEILEN[b];
        ui.card_titled(r, crate::inhalt::t(&format!("ui.stat.bereich.{name}")), [Theme::problem(), Theme::akzent(), Theme::verein(), Theme::gold()][b]);
        if !erweitert && b != 0 {
            ui.paragraph(crate::inhalt::t("ui.stat.nur_basis"), r.x + 14.0, r.y + 62.0, 14.0, r.w - 28.0, Theme::text2());
            continue;
        }
        player_row_head(ui, r.x, r.y + 52.0, &[("", 14.0), (crate::inhalt::t("ui.stat.saison"), r.w * 0.47), (crate::inhalt::t("ui.stat.pro90"), r.w * 0.61), (crate::inhalt::t("ui.stat.perzentil"), r.w * 0.74)]);
        let ra = Rect::new(r.x, r.y + 60.0, r.w, r.h - 62.0);
        let sr = bereich(ui, v, ra);
        let mut y = r.y + 80.0 - sr;
        for (z, &(key, wert, weniger)) in zeilen.iter().enumerate() {
            if !erweitert && !matches!(key, "tore" | "vorlagen" | "gelb" | "rot") { continue; }
            // a click on the row opens the league ranking of this number
            let zr = Rect::new(r.x + 6.0, y - 18.0, r.w - 12.0, 25.0);
            if gruppe.len() >= 5 {
                if ui.hover(zr) { rrect(zr.x, zr.y, zr.w, zr.h, 4.0, Theme::ueberlagerung()); }
                if ui.hit(zr) { oeffnen = Some((b, z)); }
            }
            ui.text(&ui.fit(crate::inhalt::t(&format!("ui.stat.{key}")), 14.0, r.w * 0.45 - 16.0), r.x + 14.0, y, 14.0, Theme::text());
            // an "i" with the one-sentence explanation of the number (Statistik Teil 4, catalogue)
            let erkl = crate::inhalt::t(&format!("ui.stat.erkl.{key}"));
            if !erkl.is_empty() {
                let iw = ui.measure(&ui.fit(crate::inhalt::t(&format!("ui.stat.{key}")), 14.0, r.w * 0.45 - 16.0), 14.0);
                let ix = r.x + 22.0 + iw;
                draw_circle_lines(ix, y - 5.0, 6.0, 1.0, Theme::gedaempft());
                ui.text_center("i", ix, y - 1.0, 10.0, Theme::gedaempft()); // roh
                if ui.info(Rect::new(r.x + 10.0, y - 16.0, r.w * 0.45, 22.0)) { *ui.tooltip.borrow_mut() = Some(erkl.to_string()); }
            }
            let Some((v, je90)) = wert.wert(st) else { ui.text("–", r.x + r.w * 0.47, y, 14.0, Theme::gedaempft()); y += 25.0; continue };
            let v = um_f(b, wert, v);
            let fmt = |x: f32| if matches!(wert, StatWert::Quote(..)) { format!("{x:.0} %") } else if matches!(wert, StatWert::Zahl(_)) && !je90 { format!("{x:.0}") } else if x.fract() == 0.0 && matches!(wert, StatWert::Zahl(_)) { format!("{x:.0}") } else { format!("{x:.2}") };
            ui.text(&fmt(v), r.x + r.w * 0.47, y, 14.0, Theme::text());
            let m = get(st, MIN) as f32;
            if je90 && m >= 90.0 { ui.text(&format!("{:.2}", v * 90.0 / m), r.x + r.w * 0.61, y, 14.0, Theme::text2()); }
            // percentile against the group (league figures only)
            if let Some(eigen) = wert.p90(&st_liga) {
                let werte: Vec<f32> = gruppe.iter().filter_map(|s| wert.p90(&s.1)).collect();
                if werte.len() >= 5 {
                    let pz = pz_von(&werte, eigen, weniger);
                    let bx = r.x + r.w * 0.74;
                    let bl = r.w * 0.26 - 44.0;
                    rrect(bx, y - 10.0, bl, 10.0, 3.0, alpha(Theme::text(), 0.08));
                    rrect(bx, y - 10.0, bl * pz / 100.0, 10.0, 3.0, pz_farbe(pz));
                    ui.text_right(&format!("{pz:.0}"), r.x + r.w - 12.0, y, 13.0, Theme::text2());
                }
            }
            y += 25.0;
        }
        bereich_ende(ra, sr, y);
    }
    }
    ui.mouse = maus;
    ui.clicked = klick;
    if let Some((b, z)) = oeffnen { STAT_FENSTER.store(p * 1024 + b * 32 + z + 1, std::sync::atomic::Ordering::Relaxed); }
    if let Some((b, z)) = offen {
        ui.fokus_oben();
        let zu = rangliste_fenster(ui, v, c, p, fr, b, z, &gruppe, wert_eigen(b, z, &st_liga), (gr, &liga_name, schwelle));
        if zu { STAT_FENSTER.store(0, std::sync::atomic::Ordering::Relaxed); }
    }
}

fn wert_eigen(b: usize, z: usize, st: &crate::statistik::Stat) -> Option<f32> { STAT_ZEILEN[b].1[z].1.p90(st) }
fn pz_farbe(pz: f32) -> Color { if pz >= 70.0 { Theme::gut() } else if pz >= 35.0 { Theme::achtung() } else { Theme::problem() } }

/// The league ranking of one number (Fabian 24.11.): who he is compared with, the top three of the league, and the players
/// next to him in the ranking. Returns true when it closes.
#[allow(clippy::too_many_arguments)]
fn rangliste_fenster(ui: &mut Ui, v: &mut View, c: &Career, p: usize, r: Rect, b: usize, z: usize, gruppe: &[(usize, crate::statistik::Stat)], eigen: Option<f32>, (gr, liga, schwelle): (&str, &str, u32)) -> bool {
    let (key, wert, weniger) = STAT_ZEILEN[b].1[z];
    let quote = !matches!(wert, StatWert::Zahl(_) | StatWert::Tausendstel(_));
    let fmt = |x: f32| if matches!(wert, StatWert::Quote(..)) { format!("{x:.0} %") } else { format!("{x:.2}") };
    rrect(r.x - 8.0, r.y - 8.0, r.w + 16.0, r.h + 16.0, 20.0, alpha(hex(0x000000), 0.35));
    // texts measure against the window, not the cards under it
    let rahmen_vorher = std::mem::take(&mut *ui.rahmen.borrow_mut());
    // the league's ranking wears the league's look
    let vorher = match wo_von_name(c, liga) { Some(wo) => look_an(&wo_look(c, wo)), None => crate::ui::seite_stil() };
    ui.card_titled(r, &crate::tf!("ui.stat.fenster_titel", crate::inhalt::t(&format!("ui.stat.{key}"))), [Theme::problem(), Theme::akzent(), Theme::verein(), Theme::gold()][b]);
    // best first; ties by index so the order stays put from frame to frame
    let mut rang: Vec<(usize, f32)> = gruppe.iter().filter_map(|(q, s)| Some((*q, wert.p90(s)?))).collect();
    rang.sort_by(|a, b| (if weniger { a.1.partial_cmp(&b.1) } else { b.1.partial_cmp(&a.1) }).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    let werte: Vec<f32> = rang.iter().map(|x| x.1).collect();
    let mut y = r.y + 62.0;
    let art = crate::inhalt::t(if quote { "ui.stat.fenster_wie_sie_sind" } else { "ui.stat.fenster_pro90" });
    let gruppe_text = crate::tf!("ui.stat.fenster_gruppe", rang.len(), crate::inhalt::t(&format!("ui.stat.gruppe_lang.{gr}")), liga.to_string(), schwelle, art);
    ui.text(&ui.fit(&gruppe_text, 14.0, r.w - 32.0), r.x + 16.0, y, 14.0, Theme::text2());
    y += 24.0;
    let name = c.world.players[p].name.clone();
    let platz = rang.iter().position(|x| x.0 == p);
    let er = match eigen {
        Some(e) if rang.len() >= 5 => match platz {
            Some(i) => crate::tf!("ui.stat.fenster_er", name, fmt(e), format!("{:.0}", pz_von(&werte, e, weniger)), i + 1, rang.len()),
            None => crate::tf!("ui.stat.fenster_ausser", name, fmt(e), format!("{:.0}", pz_von(&werte, e, weniger))),
        },
        _ => crate::inhalt::t("ui.stat.fenster_kein_wert").to_string(),
    };
    ui.text_semi(&ui.fit(&er, 16.0, r.w - 32.0), r.x + 16.0, y, 16.0, Theme::text());
    y += 22.0;
    ui.text(&ui.fit(crate::inhalt::t("ui.stat.fenster_hinweis"), 13.0, r.w - 32.0), r.x + 16.0, y, 13.0, Theme::gedaempft());
    y += 30.0;
    let mut zu = false;
    if rang.len() < 5 {
        ui.paragraph(crate::inhalt::t("ui.stat.fenster_zu_wenig"), r.x + 16.0, y, 15.0, r.w - 32.0, Theme::text2());
    } else {
        // one row: rank, position, name, club, value, percentile bar
        let reihe = |ui: &mut Ui, y: f32, platz: Option<usize>, q: usize, x: f32| -> bool {
            let pq = &c.world.players[q];
            let rr = Rect::new(r.x + 10.0, y - 21.0, r.w - 20.0, 30.0);
            let (t1, t2) = ui.zeile(rr, platz.unwrap_or(0), q == p);
            if q != p && ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 6.0, alpha(t1, 0.12)); }
            ui.text_right(&platz.map_or("–".to_string(), |i| format!("{}.", i + 1)), r.x + 52.0, y, 15.0, t2);
            ui.pos_tag(r.x + 62.0, y - 5.0, pos_de(&pq.pos));
            ui.text(&ui.fit(&pq.name, 15.0, r.w * 0.30), r.x + 108.0, y, 15.0, t1);
            let club = if pq.team >= 0 { c.world.clubs[pq.team as usize].name.clone() } else { crate::inhalt::t("ui.wort.vereinslos").to_string() };
            ui.text(&ui.fit(&club, 14.0, r.w * 0.26), r.x + 108.0 + r.w * 0.31, y, 14.0, t2);
            ui.text_right(&fmt(x), r.x + r.w * 0.76, y, 15.0, t1);
            let pz = pz_von(&werte, x, weniger);
            let (bx, bl) = (r.x + r.w * 0.79, r.w * 0.21 - 56.0);
            rrect(bx, y - 10.0, bl, 10.0, 3.0, alpha(t1, 0.15));
            rrect(bx, y - 10.0, bl * pz / 100.0, 10.0, 3.0, pz_farbe(pz));
            ui.text_right(&format!("{pz:.0}"), r.x + r.w - 18.0, y, 14.0, t2);
            q != p && ui.hit(rr)
        };
        let mut gewaehlt = None;
        ui.text_semi(crate::inhalt::t("ui.stat.fenster_top3"), r.x + 16.0, y, 14.0, Theme::gedaempft());
        ui.text_right(crate::inhalt::t("ui.stat.perzentil"), r.x + r.w - 18.0, y, 12.0, Theme::gedaempft());
        y += 30.0;
        for (i, &(q, x)) in rang.iter().enumerate().take(3) { if reihe(ui, y, Some(i), q, x) { gewaehlt = Some(q); } y += 32.0; }
        y += 14.0;
        // the neighbours: him in the middle, two better, two worse (he is put in by value when he is not in the group)
        let mut liste: Vec<(Option<usize>, usize, f32)> = rang.iter().enumerate().map(|(i, &(q, x))| (Some(i), q, x)).collect();
        let mitte = match (platz, eigen) {
            (Some(i), _) => Some(i),
            (None, Some(e)) => { let k = rang.iter().filter(|x| if weniger { x.1 < e } else { x.1 > e }).count(); liste.insert(k, (None, p, e)); Some(k) }
            _ => None,
        };
        if let Some(m) = mitte {
            // five around him, after the top three when he is up there himself
            let ab = 3.min(liste.len().saturating_sub(5));
            let ende = (m.saturating_sub(2).max(ab) + 5).min(liste.len());
            let start = ende.saturating_sub(5).max(ab);
            ui.text_semi(crate::inhalt::t(if m >= start { "ui.stat.fenster_nachbarn" } else { "ui.stat.fenster_danach" }), r.x + 16.0, y, 14.0, Theme::gedaempft());
            y += 30.0;
            for &(pl, q, x) in &liste[start..ende] {
                if y > r.y + r.h - 56.0 { break; }
                if reihe(ui, y, pl, q, x) { gewaehlt = Some(q); }
                y += 32.0;
            }
        }
        if let Some(q) = gewaehlt { v.sel_player = Some(q); v.modal = crate::pages::Modal::Player(q); zu = true; }
    }
    if ui.button(Rect::new(r.x + r.w - 156.0, r.y + r.h - 50.0, 140.0, 38.0), crate::inhalt::t("aktion.schliessen"), false) { zu = true; }
    if is_key_pressed(KeyCode::Escape) || (ui.clicked && !r.contains(ui.mouse)) { ui.clicked = false; zu = true; }
    let _ = crate::ui::seite_setzen(vorher);
    // clicks inside the window go nowhere else
    if r.contains(ui.mouse) { ui.clicked = false; }
    *ui.rahmen.borrow_mut() = rahmen_vorher;
    zu
}

thread_local! { static ANSICHT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

/// Market value over the last months as a curve (Profil::mw), today's value as its end.
fn marktwert_karte(ui: &mut Ui, c: &Career, p: usize, r: Rect) {
    let pl = &c.world.players[p];
    ui.card_titled(r, crate::inhalt::t("ui.mw.titel"), Theme::gut());
    let mut v = pl.profil.mw.clone();
    if v.last().map_or(true, |x| x.1 != pl.value as f32) { v.push((c.abs(), pl.value as f32)); }
    // as far as we know him: without the exact value no curve that would give it away
    if !(c.gehoert_uns(p) || c.sicht(p) >= 4) || v.len() < 2 {
        ui.paragraph(crate::inhalt::t("ui.mw.leer"), r.x + 14.0, r.y + 64.0, 15.0, r.w - 28.0, Theme::text2());
        return;
    }
    let (lo, hi) = v.iter().fold((f32::MAX, 0.0f32), |a, x| (a.0.min(x.1), a.1.max(x.1)));
    let (gx, gy, gw, gh) = (r.x + 110.0, r.y + 52.0, r.w - 130.0, r.h - 80.0);
    let (a, b) = (v[0].0, v[v.len() - 1].0.max(v[0].0 + 1));
    let punkt = |x: &(u32, f32)| vec2(gx + (x.0 - a) as f32 / (b - a) as f32 * gw, gy + gh - if hi > lo { (x.1 - lo) / (hi - lo) * gh } else { gh / 2.0 });
    ui.text_right(&money(hi as f64), gx - 10.0, gy + 5.0, 13.0, Theme::text2());
    ui.text_right(&money(lo as f64), gx - 10.0, gy + gh + 5.0, 13.0, Theme::text2());
    for w in v.windows(2) { let (p1, p2) = (punkt(&w[0]), punkt(&w[1])); draw_line(p1.x, p1.y, p2.x, p2.y, 2.0, Theme::gut()); }
    let tag = |abs: u32| crate::date::long(abs / crate::date::SEASON_DAYS, abs % crate::date::SEASON_DAYS);
    for x in &v {
        let m = punkt(x);
        draw_circle(m.x, m.y, 3.0, Theme::gut());
        if ui.info(Rect::new(m.x - 7.0, m.y - 7.0, 14.0, 14.0)) { *ui.tooltip.borrow_mut() = Some(format!("{}: {}", tag(x.0), money(x.1 as f64))); }
    }
    ui.text(&tag(a), gx, gy + gh + 22.0, 13.0, Theme::gedaempft());
    ui.text_right(&tag(b), gx + gw, gy + gh + 22.0, 13.0, Theme::gedaempft());
}

pub(super) fn entwicklung_reiter(ui: &mut Ui, c: &Career, p: usize, cy: f32, ch: f32) {
    use crate::entwicklung::PHASEN;
    let pl = &c.world.players[p];
    let (l, r) = (Rect::new(x0() + 4.0, cy, cbreite() * 0.62 - 6.0, ch), Rect::new(x0() + cbreite() * 0.62 + 10.0, cy, cbreite() * 0.38 - 6.0, ch));
    // the market value below the strength curve, for every player
    let mh = (ch * 0.32).clamp(150.0, 230.0);
    marktwert_karte(ui, c, p, Rect::new(l.x, l.y + l.h - mh, l.w, mh));
    let l = Rect::new(l.x, l.y, l.w, l.h - mh - 12.0);
    let e = &pl.ent;
    if !c.gehoert_uns(p) || !e.an || e.verlauf.is_empty() {
        ui.card_titled(l, crate::inhalt::t("ui.wv.titel"), Theme::akzent());
        ui.paragraph(crate::inhalt::t(if c.gehoert_uns(p) { "ui.ent.noch_kein_verlauf" } else { "ui.ent.nur_eigene" }), l.x + 14.0, l.y + 64.0, 15.0, l.w - 28.0, Theme::text2());
        ui.card_titled(r, crate::inhalt::t("ui.ent.stand"), Theme::gold());
        prognose(ui, c, p, Rect::new(r.x + 14.0, r.y + 56.0, r.w - 28.0, 200.0));
        return;
    }
    // the strength curve with its account, or the earlier lines per ability group
    let ansicht = ANSICHT.with(|a| a.get());
    ui.card_titled(l, crate::inhalt::t(if ansicht == 0 { "ui.wv.titel" } else { "ui.ent.verlauf" }), Theme::akzent());
    let teile = [crate::inhalt::t("ui.wv.ansicht.staerke"), crate::inhalt::t("ui.wv.ansicht.bereiche")];
    if let Some(i) = ui.segment(Rect::new(l.x + l.w - 274.0, l.y + 6.0, 260.0, 24.0), &teile, ansicht) { ANSICHT.with(|a| a.set(i)); }
    if ansicht == 0 { wertung_karte(ui, c, p, l); } else { bereiche_karte(ui, c, p, l); }
    // state: phase, expected development, focus, load, outlook, traits, progress paths
    ui.card_titled(r, crate::inhalt::t("ui.ent.stand"), Theme::gold());
    let abs = c.abs();
    let phase = crate::inhalt::t(&format!("en3.phase.{}", PHASEN[e.phase as usize]));
    let phase = if (1..=3).contains(&e.phase) && e.bis > abs { crate::tf!("ui.ent.phase_bis", phase, (e.bis - abs) / 7 + 1) } else { phase.to_string() };
    let fokus = crate::entwicklung::fokus_von(pl);
    let z: Vec<(String, String)> = vec![
        (crate::inhalt::t("ui.ent.phase").into(), phase),
        (crate::inhalt::t("ui.ent.fokus").into(), if fokus.is_empty() { crate::inhalt::t("ui.ent.kein_fokus").into() } else { crate::inhalt::t(&format!("ui.ent.fokus.{fokus}")).into() }),
        (crate::inhalt::t("ui.ent.belastung").into(), format!("{:.0}", pl.ps.last)),
    ];
    let z: Vec<(String, String)> = z.into_iter().chain(c.kurve_text(p).map(|t| (crate::inhalt::t("ui.nw.titel").into(), t))).collect();
    // his role and his value in it, when all his abilities are known
    let rolle = bekannte_rolle(c, p).map(|t| format!("{} {:.0}", typ_name(t), typ_zahl(c, p, &c.rollen_slot(p), t))); // roh
    let z: Vec<(String, String)> = z.into_iter().chain(rolle.map(|r| (crate::inhalt::t("ui.rolle.titel").into(), r))).collect();
    zeilen(ui, r, &z, 64.0);
    let mut y = r.y + 64.0 + z.len() as f32 * 30.0;
    ui.text(crate::inhalt::t("ui.ent.erwartet"), r.x + 14.0, y, 15.0, Theme::text2());
    entwicklung_pfeil(ui, r.x + 220.0, y - 5.0, c.ent_erwartung(p));
    y += 16.0;
    y += prognose(ui, c, p, Rect::new(r.x + 14.0, y, r.w - 28.0, 200.0));
    y += 14.0;
    ui.text_semi(crate::inhalt::t("ui.ent.merkmale"), r.x + 14.0, y, 14.0, Theme::gedaempft());
    y += 10.0;
    let mut x = r.x + 14.0;
    for m in &e.merkmale {
        let t = crate::inhalt::t(&format!("mk.{m}"));
        let w = ui.measure(t, 14.0) + 20.0;
        if x + w > r.x + r.w - 14.0 { x = r.x + 14.0; y += 30.0; }
        rrect(x, y, w, 24.0, 12.0, alpha(Theme::akzent(), 0.16));
        ui.text(t, x + 10.0, y + 17.0, 14.0, Theme::text());
        x += w + 8.0;
    }
    y += 46.0;
    ui.text_semi(crate::inhalt::t("ui.ent.wege"), r.x + 14.0, y, 14.0, Theme::gedaempft());
    y += 20.0;
    let bis = crate::regeln::f("entwicklung2", "wege.treffer_bis");
    if e.wege.is_empty() { ui.text(crate::inhalt::t("ui.ent.keine_wege"), r.x + 14.0, y + 4.0, 14.0, Theme::text2()); }
    for (id, t, _) in &e.wege {
        if y > r.y + r.h - 20.0 { break; }
        ui.text(&ui.fit(crate::inhalt::t(&format!("en2.weg.{id}")), 15.0, r.w * 0.5), r.x + 14.0, y + 4.0, 15.0, Theme::text());
        if *t as f32 >= bis { ui.text_right(crate::inhalt::t("ui.ent.erreicht"), r.x + r.w - 14.0, y + 4.0, 14.0, Theme::gut()); }
        else { ui.bar(r.x + r.w * 0.55, y - 4.0, r.w * 0.45 - 14.0, 8.0, *t as f32 / bis, Theme::akzent()); }
        y += 26.0;
    }
}

/// A number with sign and one decimal in the language's style (−, decimal comma in German).
fn plus_eins(x: f32) -> String {
    let s = format!("{x:+.1}").replace('-', "−");
    if crate::inhalt::sprache() == crate::inhalt::Sprache::De { s.replace('.', ",") } else { s }
}
/// A cause's name inside a sentence: German nouns keep their capital, the other languages start small.
fn satz_name(k: &str) -> String {
    let n = crate::entwicklung::anteil_name(k);
    if crate::inhalt::sprache() == crate::inhalt::Sprache::De { return n.to_string(); }
    let mut ch = n.chars();
    ch.next().map(|f| f.to_lowercase().chain(ch).collect()).unwrap_or_default()
}
/// What happened on the curve (abs day, colour, text), oldest first: phases begun, leaps, runs made permanent,
/// injuries and loans in the weeks shown.
fn kurven_ereignisse(c: &Career, p: usize, von: u32) -> Vec<(u32, Color, String)> {
    let pl = &c.world.players[p];
    let mut v: Vec<(u32, Color, String)> = vec![];
    let mut vorher = 0u8;
    for w in pl.ent.verlauf.iter().filter(|w| w.tag >= von) {
        if (1..=3).contains(&w.phase) && w.phase != vorher { v.push((w.tag, [Theme::gut(), Theme::achtung(), Theme::problem()][w.phase as usize - 1], crate::inhalt::t(&format!("ui.wv.ev.phase.{}", w.phase)).into())); }
        vorher = w.phase;
        if w.gruende.iter().any(|g| g == "sprung+") { v.push((w.tag, Theme::gold(), crate::inhalt::t("ui.wv.ev.sprung").into())); }
        if w.gruende.iter().any(|g| g == "dauer+") { v.push((w.tag, Theme::gut(), crate::inhalt::t("ui.wv.ev.dauer_hoch").into())); }
        if w.gruende.iter().any(|g| g == "dauer-") { v.push((w.tag, Theme::problem(), crate::inhalt::t("ui.wv.ev.dauer_runter").into())); }
    }
    for (s, d, name, tage) in &pl.profil.verletzungen {
        let t = crate::game::abs_day(*s, *d);
        if t >= von { v.push((t, Theme::problem(), crate::tf!("ui.wv.ev.verletzung", name, tage))); }
    }
    let verein = |t: i32| if t >= 0 { c.world.clubs[t as usize].name.clone() } else { "–".into() };
    for w in c.world.wechsel.iter().filter(|w| w.p == p && w.art == 1 && w.abs >= von) { v.push((w.abs, Theme::akzent(), crate::tf!("ui.wv.ev.leihe", verein(w.von), verein(w.nach)))); }
    v.sort_by_key(|x| x.0);
    v
}

/// The strength curve (base as steps, with form dashed, phases as bands, events marked), the events beside it and
/// below the season's account: the change by cause as bars and two sentences.
fn wertung_karte(ui: &mut Ui, c: &Career, p: usize, l: Rect) {
    let pl = &c.world.players[p];
    let e = &pl.ent;
    let ws: Vec<&crate::entwicklung::Woche> = e.verlauf.iter().filter(|w| w.ovr > 0.0).collect();
    // the overall as chosen in the settings (FL27 or the CalcioM formula, both kept per week)
    let wv = |w: &crate::entwicklung::Woche| crate::wertung::frueher(pl, w.ovr, w.ovr_cm);
    // the same with that week's form bonus
    let wz = |w: &crate::entwicklung::Woche| if crate::wertung::untere() { crate::wertung::auf_skala(pl, w.ovr + w.zuschlag) } else { wv(w) + w.zuschlag };
    let je = crate::wertung::je_punkt(crate::wertung::anzeige(pl));
    let (gx, gy, gw, gh) = (l.x + 48.0, l.y + 52.0, l.w * 0.6 - 60.0, (l.h * 0.36).clamp(130.0, 240.0));
    if !crate::ui::flach() { rrect(gx, gy, gw, gh, 4.0, Theme::erhoehung()); }
    let (ex, ew) = (l.x + l.w * 0.6 + 4.0, l.w * 0.4 - 18.0);
    ui.text_semi(crate::inhalt::t("ui.wv.ereignisse"), ex, gy + 10.0, 14.0, Theme::gedaempft());
    if ws.len() < 2 {
        ui.paragraph(crate::inhalt::t("ui.ent.noch_kein_verlauf"), gx + 12.0, gy + 30.0, 15.0, gw - 24.0, Theme::text2());
    } else {
        let (t0, t1) = (ws[0].tag.saturating_sub(7), ws[ws.len() - 1].tag);
        let werte = ws.iter().flat_map(|w| [wv(w).round(), wz(w).round()]);
        let (lo, hi) = werte.fold((99.0f32, 0.0f32), |(a, b), x| (a.min(x), b.max(x)));
        let (lo, hi) = (lo - 1.0, hi + 1.0);
        let xv = |t: u32| gx + 6.0 + (t.saturating_sub(t0)) as f32 / (t1 - t0).max(1) as f32 * (gw - 12.0);
        let yv = |v: f32| gy + 8.0 + (hi - v) / (hi - lo) * (gh - 16.0);
        // the limited phases as bands: upswing, slump, crisis
        for (i, w) in ws.iter().enumerate() {
            if !(1..=3).contains(&w.phase) { continue; }
            let a = if i > 0 { ws[i - 1].tag } else { t0 };
            let f = [Theme::gut(), Theme::achtung(), Theme::problem()][w.phase as usize - 1];
            draw_rectangle(xv(a), gy, xv(w.tag) - xv(a), gh, alpha(f, 0.13));
        }
        for v in [hi - 1.0, ((hi + lo) / 2.0).round(), lo + 1.0] {
            draw_line(gx, yv(v), gx + gw, yv(v), 1.0, alpha(Theme::linie(), 0.6));
            ui.text_right(&format!("{v:.0}"), gx - 6.0, yv(v) + 4.0, 12.0, Theme::gedaempft());
        }
        // the base strength as steps; the strength with the form bonus dashed
        let mut a = (xv(t0), yv(wv(ws[0]).round() - (ws[0].anteile.iter().map(|x| x.1).sum::<f32>() * je).round()));
        for w in &ws {
            let (x, y) = (xv(w.tag), yv(wv(w).round()));
            draw_line(a.0, a.1, x, a.1, 2.5, Theme::akzent());
            draw_line(x, a.1, x, y, 2.5, Theme::akzent());
            a = (x, y);
        }
        draw_circle(a.0, a.1, 4.0, Theme::akzent());
        for k in 1..ws.len() {
            let (x0_, y0_, x1_, y1_) = (xv(ws[k - 1].tag), yv(wz(ws[k - 1]).round()), xv(ws[k].tag), yv(wz(ws[k]).round()));
            let n = (((x1_ - x0_).powi(2) + (y1_ - y0_).powi(2)).sqrt() / 7.0).max(1.0) as usize;
            for j in (0..n).step_by(2) {
                let (f0, f1) = (j as f32 / n as f32, ((j + 1) as f32 / n as f32).min(1.0));
                draw_line(x0_ + (x1_ - x0_) * f0, y0_ + (y1_ - y0_) * f0, x0_ + (x1_ - x0_) * f1, y0_ + (y1_ - y0_) * f1, 1.6, Theme::gold());
            }
        }
        // markers: a dot on the top edge, its text on hover and in the list beside
        let ev = kurven_ereignisse(c, p, t0);
        for (t, f, text) in &ev {
            let x = xv((*t).clamp(t0, t1));
            draw_line(x, gy + 12.0, x, gy + gh, 1.0, alpha(*f, 0.35));
            draw_circle(x, gy + 8.0, 5.0, *f);
            if ui.info(Rect::new(x - 7.0, gy, 14.0, 16.0)) { *ui.tooltip.borrow_mut() = Some(format!("{} · {}", date::short(*t / date::SEASON_DAYS, *t % date::SEASON_DAYS), text)); }
        }
        // legend
        let ly = gy + gh + 18.0;
        draw_line(gx, ly - 4.0, gx + 18.0, ly - 4.0, 2.5, Theme::akzent());
        let t = format!("{} {:.0}", crate::inhalt::t("ui.wv.legende.basis"), crate::wertung::anzeige(pl));
        ui.text(&t, gx + 24.0, ly, 13.0, Theme::text2());
        let x = gx + 40.0 + ui.measure(&t, 13.0);
        for j in 0..3 { draw_line(x + j as f32 * 7.0, ly - 4.0, x + j as f32 * 7.0 + 4.0, ly - 4.0, 1.6, Theme::gold()); }
        ui.text(crate::inhalt::t("ui.wv.legende.form"), x + 26.0, ly, 13.0, Theme::text2());
        // the events, newest first
        let mut y = gy + 34.0;
        if ev.is_empty() { ui.paragraph(crate::inhalt::t("ui.wv.ev.keine"), ex, y, 14.0, ew, Theme::text2()); }
        for (t, f, text) in ev.iter().rev() {
            if y > gy + gh + 10.0 { break; }
            draw_circle(ex + 5.0, y - 5.0, 4.5, *f);
            ui.text(&date::short(*t / date::SEASON_DAYS, *t % date::SEASON_DAYS), ex + 16.0, y, 13.0, Theme::gedaempft());
            ui.text(&ui.fit(text, 14.0, ew - 80.0), ex + 80.0, y, 14.0, Theme::text());
            y += 22.0;
        }
    }
    // the season's account: every week's change by cause, summed
    let (von, bis) = (crate::game::abs_day(c.world.season, 0), c.abs() + 1);
    let mut y = gy + gh + 50.0;
    ui.text_semi(crate::inhalt::t("ui.wv.bilanz"), l.x + 14.0, y, 14.0, Theme::gedaempft());
    let summe: f32 = e.verlauf.iter().filter(|w| w.tag >= von && w.tag < bis).flat_map(|w| w.anteile.iter().map(|a| a.1)).sum::<f32>() * je;
    let mut bil = crate::entwicklung::bilanz(e, von, bis);
    for x in bil.iter_mut() { x.1 *= je; }
    if bil.is_empty() { ui.text(crate::inhalt::t("ui.wv.bilanz_leer"), l.x + 14.0, y + 26.0, 14.0, Theme::text2()); return; }
    ui.text_right(&crate::tf!("ui.wv.summe", plus_eins(summe)), l.x + l.w - 14.0, y, 14.0, Theme::text());
    y += 12.0;
    let gross = bil.iter().map(|x| x.1.abs()).fold(0.1f32, f32::max);
    let (bx, bw) = (l.x + 200.0, l.w - 280.0);
    let mitte = bx + bw / 2.0;
    let platz = ((l.y + l.h - 64.0 - y) / 22.0).max(1.0) as usize;
    for (k, x) in bil.iter().take(platz) {
        y += 22.0;
        ui.text(&ui.fit(crate::entwicklung::anteil_name(k), 14.0, 180.0), l.x + 14.0, y, 14.0, Theme::text());
        let len = x.abs() / gross * (bw / 2.0 - 4.0);
        let f = if k == "offen" { Theme::gedaempft() } else if *x >= 0.0 { Theme::gut() } else { Theme::problem() }; // roh
        if *x >= 0.0 { rrect(mitte, y - 12.0, len.max(2.0), 12.0, 3.0, f); } else { rrect(mitte - len.max(2.0), y - 12.0, len.max(2.0), 12.0, 3.0, f); }
        ui.text_right(&plus_eins(*x), l.x + l.w - 14.0, y, 14.0, Theme::text2());
    }
    draw_line(mitte, y - 22.0 * bil.len().min(platz) as f32 - 4.0, mitte, y + 2.0, 1.0, Theme::kontur());
    // two sentences in football words: the main cause, then what pulled the other way or added to it
    let ohne: Vec<&(String, f32)> = bil.iter().filter(|x| x.0 != "offen").collect(); // roh
    let vk = |basis: &str| crate::inhalt::variante_key(basis, (pl.id as usize + c.world.season as usize) % crate::inhalt::varianten(basis));
    let haupt = ohne.iter().find(|x| x.1 * summe > 0.0);
    let s1 = match haupt {
        Some(h) if summe.abs() >= 0.5 => crate::tf!(&vk(if summe > 0.0 { "ui.wv.s1.auf" } else { "ui.wv.s1.ab" }), plus_eins(summe), satz_name(&h.0)),
        _ => crate::tf!(&vk("ui.wv.s1.gleich"), plus_eins(summe)),
    };
    let gegen = ohne.iter().find(|x| x.1 * summe < 0.0 && x.1.abs() >= 0.3);
    let mit = ohne.iter().filter(|x| x.1 * summe > 0.0).nth(1).filter(|x| x.1.abs() >= 0.3);
    let s2 = match (gegen, mit) {
        (Some(g), _) => crate::tf!(&vk(if summe >= 0.0 { "ui.wv.s2.bremse" } else { "ui.wv.s2.halt" }), satz_name(&g.0), plus_eins(g.1)),
        (None, Some(m)) => crate::tf!(&vk("ui.wv.s2.mit"), satz_name(&m.0), plus_eins(m.1)),
        _ => String::new(),
    };
    // a sentence that starts with a cause's name starts with a capital
    let gross_anfang = |t: String| { let mut ch = t.chars(); ch.next().map(|f| f.to_uppercase().chain(ch).collect::<String>()).unwrap_or_default() };
    ui.paragraph(&format!("{} {}", gross_anfang(s1), gross_anfang(s2)).trim().to_string(), l.x + 14.0, y + 28.0, 15.0, l.w - 28.0, Theme::text());
}

/// The outlook of a player up to 23: a band to age 27 from his strength (the scout's range for others), the expected
/// change per season, the growth profile by age and game time (top of the band with it, bottom without), capped by the
/// potential. Returns the height used (0 when not shown).
fn prognose(ui: &mut Ui, c: &Career, p: usize, r: Rect) -> f32 {
    let pl = &c.world.players[p];
    if pl.age > 23 || pl.attrs.len() != 25 || pl.team == -2 { return 0.0; }
    let ((olo, ohi), (plo, phi)) = (c.basis_range(p), c.anzeige_pot_range(p));
    let streu = (ohi - olo) / 2.0;
    let decke_mitte = (plo + phi) / 2.0;
    let erw = c.ent_erwartung(p) * crate::wertung::je_punkt((olo + ohi) / 2.0);
    let ei = |k: &str| crate::regeln::f("entwicklung3", &format!("einsatz.{k}"));
    let l = c.ent_lage(p);
    let fq = crate::entwicklung::faktoren(&l, 0).iter().find(|x| x.0 == "spielzeit").map(|x| x.1).unwrap_or(1.0).max(0.1); // roh
    let kurve = |a: f32| crate::sofifa::kurve(pl.profil.wachstum, a);
    let (mut lo, mut mitte, mut hi) = ((olo + ohi) / 2.0, (olo + ohi) / 2.0, (olo + ohi) / 2.0);
    let mut band = vec![(pl.age, lo - streu, mitte, hi + streu)];
    for a in pl.age..27 {
        let g = erw * kurve(a as f32) / kurve(pl.age as f32).max(0.1);
        let (x, y) = (g * ei("faktor_oben") / fq, g * ei("faktor_unten") / fq);
        hi = (hi + x.max(y)).min(phi);
        mitte = (mitte + g).min(decke_mitte.max(mitte));
        lo = (lo + x.min(y)).min(phi);
        band.push((a + 1, lo.min(mitte) - streu, mitte, hi.max(mitte) + streu));
    }
    ui.text_semi(crate::inhalt::t("ui.wv.prognose"), r.x, r.y + 14.0, 14.0, Theme::gedaempft());
    let ende = band.last().unwrap();
    ui.text_right(&crate::tf!("ui.wv.prognose_ziel", format!("{:.0}–{:.0}", ende.1.round(), ende.3.round())), r.x + r.w, r.y + 14.0, 14.0, Theme::text());
    let (gx, gy, gw, gh) = (r.x + 30.0, r.y + 26.0, r.w - 36.0, 96.0);
    if !crate::ui::flach() { rrect(gx, gy, gw, gh, 4.0, Theme::erhoehung()); }
    let ymin = band.iter().map(|b| b.1).fold(99.0f32, f32::min).floor() - 1.0;
    let ymax = band.iter().map(|b| b.3).fold(phi, f32::max).ceil() + 1.0;
    let xv = |a: u8| gx + 8.0 + (a - pl.age) as f32 / (27 - pl.age).max(1) as f32 * (gw - 16.0);
    let yv = |v: f32| gy + 6.0 + (ymax - v) / (ymax - ymin).max(1.0) * (gh - 12.0);
    for k in 1..band.len() {
        let (a, b) = (band[k - 1], band[k]);
        let f = alpha(Theme::akzent(), 0.22);
        draw_triangle(vec2(xv(a.0), yv(a.3)), vec2(xv(b.0), yv(b.3)), vec2(xv(b.0), yv(b.1)), f);
        draw_triangle(vec2(xv(a.0), yv(a.3)), vec2(xv(b.0), yv(b.1)), vec2(xv(a.0), yv(a.1)), f);
        draw_line(xv(a.0), yv(a.2), xv(b.0), yv(b.2), 2.0, Theme::akzent());
    }
    // the ceiling: the potential (the scout's upper estimate for others)
    let mut x = gx;
    while x < gx + gw { draw_line(x, yv(phi), (x + 5.0).min(gx + gw), yv(phi), 1.2, Theme::gold()); x += 9.0; }
    ui.text_right(&format!("{:.0}", phi), gx - 4.0, yv(phi) + 4.0, 11.0, Theme::gold_text());
    ui.text_right(&format!("{:.0}", band[0].2), gx - 4.0, yv(band[0].2) + 4.0, 11.0, Theme::gedaempft());
    for a in [pl.age, 27] { ui.text_center(&crate::tf!("ui.wv.prognose_alter", a), xv(a).clamp(gx + 24.0, gx + gw - 24.0), gy + gh + 14.0, 11.0, Theme::gedaempft()); }
    ui.text_center(&crate::tf!("ui.wv.prognose_deckel", format!("{phi:.0}")), gx + gw / 2.0, gy + gh + 14.0, 11.0, Theme::gold_text());
    let satz = crate::inhalt::t("ui.wv.prognose_satz");
    ui.paragraph(satz, r.x, gy + gh + 34.0, 13.0, r.w, Theme::text2());
    gh + 62.0 + ui.wrap(satz, 13.0, r.w).len() as f32 * 18.0
}

/// The earlier view: the change per ability group as lines and the reasons of the last weeks.
fn bereiche_karte(ui: &mut Ui, c: &Career, p: usize, l: Rect) {
    use crate::entwicklung::{GRUPPEN, PHASEN};
    let pl = &c.world.players[p];
    let e = &pl.ent;
    let farben = [hex(0xE04A4A), hex(0xE0A526), hex(0x3BA3DA), hex(0x8E44AD), hex(0x27AE60)];
    let gruppe_name = |g: usize| crate::inhalt::t(&format!("ui.ent.gruppe.{}", GRUPPEN[g]));
    let zahl = |x: f32| { let s = format!("{x:+.1}"); if crate::inhalt::sprache() == crate::inhalt::Sprache::De { s.replace('.', ",") } else { s } };
    let torwart = pl.pos == "GK";
    // cumulative change per group, one line each (a field player's goalkeeping abilities hardly move and are left out)
    let mut summe = [0.0f32; 5];
    let reihen: Vec<[f32; 5]> = e.verlauf.iter().map(|w| { for g in 0..5 { summe[g] += w.gruppen[g]; } summe }).collect();
    let zeigen: Vec<usize> = (0..5).filter(|&g| torwart || g != 4).collect();
    let (gx, gy, gw, gh) = (l.x + 50.0, l.y + 60.0, l.w - 70.0, (l.h * 0.34).clamp(110.0, 200.0));
    let lo = reihen.iter().flat_map(|x| zeigen.iter().map(move |&g| x[g])).fold(-0.3f32, f32::min);
    let hi = reihen.iter().flat_map(|x| zeigen.iter().map(move |&g| x[g])).fold(0.3f32, f32::max);
    let yv = |v: f32| gy + gh - (v - lo) / (hi - lo) * gh;
    if !crate::ui::flach() { rrect(gx, gy, gw, gh, 4.0, Theme::erhoehung()); }
    draw_line(gx, yv(0.0), gx + gw, yv(0.0), 1.0, Theme::kontur());
    ui.text_right(&zahl(hi), gx - 6.0, gy + 10.0, 12.0, Theme::gedaempft());
    ui.text_right(&zahl(lo), gx - 6.0, gy + gh, 12.0, Theme::gedaempft());
    let n = reihen.len();
    let xv = |i: usize| gx + 6.0 + if n > 1 { i as f32 / (n - 1) as f32 * (gw - 12.0) } else { 0.0 };
    for &g in &zeigen {
        for i in 1..n { draw_line(xv(i - 1), yv(reihen[i - 1][g]), xv(i), yv(reihen[i][g]), 2.0, farben[g]); }
        if let Some(last) = reihen.last() { draw_circle(xv(n - 1), yv(last[g]), 3.0, farben[g]); }
    }
    // legend with the change over the shown weeks
    let mut x = gx;
    for &g in &zeigen {
        draw_rectangle(x, gy + gh + 14.0, 12.0, 4.0, farben[g]);
        let t = crate::tf!("ui.ent.legende_gruppe", gruppe_name(g), zahl(summe[g]));
        ui.text(&t, x + 16.0, gy + gh + 21.0, 13.0, Theme::text2());
        x += ui.measure(&t, 13.0) + 34.0;
    }
    // the last weeks: their biggest change and its reasons
    let mut y = gy + gh + 52.0;
    ui.text_semi(crate::inhalt::t("ui.ent.letzte_wochen"), l.x + 14.0, y, 14.0, Theme::gedaempft());
    y += 24.0;
    for w in e.verlauf.iter().rev().take(crate::regeln::f("entwicklung_pesm", "anzeige.gruende_wochen") as usize) {
        if y > l.y + l.h - 12.0 { break; }
        let g = zeigen.iter().copied().max_by(|a, b| w.gruppen[*a].abs().partial_cmp(&w.gruppen[*b].abs()).unwrap()).unwrap();
        let gruende: Vec<&str> = w.gruende.iter().map(|k| crate::inhalt::t(&format!("ui.ent.grund.{}", k.replace('+', "_plus").replace('-', "_minus")))).filter(|s| !s.is_empty()).take(3).collect();
        let warum = if gruende.is_empty() { crate::inhalt::t(&format!("en3.phase.{}", PHASEN[w.phase as usize])).to_string() } else { gruende.join(", ") };
        let n_gruppe = crate::entwicklung::GRUPPE.iter().filter(|&&x| x == g).count() as f32;
        let wert = w.gruppen[g] * n_gruppe;
        // a small weekly change keeps two decimals, so it doesn't read as „+0,0“
        let text = if wert.abs() < 0.1 { let s = format!("{wert:+.2}"); if crate::inhalt::sprache() == crate::inhalt::Sprache::De { s.replace('.', ",") } else { s } } else { zahl(wert) };
        let zeile = crate::tf!("ui.ent.zeile", text, gruppe_name(g), warum);
        ui.text(&date::short(c.world.season, w.tag % date::SEASON_DAYS), l.x + 14.0, y, 14.0, Theme::text2());
        ui.text(&ui.fit(&zeile, 15.0, l.w - 120.0), l.x + 100.0, y, 15.0, if w.gruppen[g] >= 0.0 { Theme::text() } else { Theme::problem() });
        y += 22.0;
    }
}
