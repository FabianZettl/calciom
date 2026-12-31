//! What FL27 measured, on the pages: Analysis › FL27, the player profile's FL27 view, the momentum bars and the player of the match.
use super::*;
use crate::fl27::{RASTER_REIHEN, RASTER_SPALTEN};
use crate::fl27werte::{dez1, momentum, SpielerWerte, TeamWerte};
use crate::inhalt::t;

/// A small pitch, attacking to the right; returns the drawn area (105 : 68).
fn spielfeld_klein(r: Rect) -> Rect {
    let w = r.w.min(r.h * 105.0 / 68.0);
    let f = Rect::new(r.x + (r.w - w) / 2.0, r.y + (r.h - w * 68.0 / 105.0) / 2.0, w, w * 68.0 / 105.0);
    rrect(f.x, f.y, f.w, f.h, 4.0, hex(0x1e5a35));
    let lc = Color::new(1.0, 1.0, 1.0, 0.4);
    let m = w / 105.0;
    draw_rectangle_lines(f.x, f.y, f.w, f.h, 2.0, lc);
    draw_line(f.x + f.w / 2.0, f.y, f.x + f.w / 2.0, f.y + f.h, 1.5, lc);
    draw_circle_lines(f.x + f.w / 2.0, f.y + f.h / 2.0, 9.15 * m, 1.5, lc);
    for x in [f.x, f.x + f.w - 16.5 * m] { draw_rectangle_lines(x, f.y + 13.84 * m, 16.5 * m, 40.32 * m, 2.0, lc); }
    f
}
/// Where someone was: the grid over a pitch, his fullest cell the strongest.
fn waermebild(r: Rect, raster: &[u32]) {
    let f = spielfeld_klein(r);
    let top = raster.iter().copied().max().unwrap_or(0).max(1) as f32;
    let (zw, zh) = (f.w / RASTER_REIHEN as f32, f.h / RASTER_SPALTEN as f32);
    for (i, &x) in raster.iter().enumerate().take(RASTER_REIHEN * RASTER_SPALTEN).filter(|x| *x.1 > 0) {
        let s = (x as f32 / top).sqrt();
        draw_rectangle(f.x + (i / RASTER_SPALTEN) as f32 * zw, f.y + (i % RASTER_SPALTEN) as f32 * zh, zw + 0.5, zh + 0.5, Color::new(1.0, 0.85 - 0.65 * s, 0.1, 0.1 + 0.75 * s));
    }
}
/// The momentum curve as bars per minute: the home side up, the away side down; the breaks as thin lines.
/// `pausen`: where the parts of the match end, added time included (fl27::Extra::pausen).
pub fn momentum_balken(r: Rect, werte: &[f32], farben: [Color; 2], linie: Color, pausen: &[u32]) {
    let (striche, bis) = momentum_achse(werte.len(), pausen);
    let (m, bw) = (r.y + r.h / 2.0, r.w / bis as f32);
    for (i, x) in werte.iter().enumerate() {
        let h = (x.abs() * r.h / 2.0).max(0.5);
        draw_rectangle(r.x + i as f32 * bw, if *x >= 0.0 { m - h } else { m }, (bw - 0.6).max(0.8), h, farben[(*x < 0.0) as usize]);
    }
    draw_line(r.x, m, r.x + r.w, m, 1.0, linie);
    for p in striche { let x = r.x + p as f32 * bw; draw_line(x, r.y, x, r.y + r.h, 1.0, linie); }
}
/// The breaks to draw and the minutes the width stands for: what is played, plus what the match still has. Added time
/// makes the axis longer while it runs.
fn momentum_achse(n: usize, pausen: &[u32]) -> (Vec<usize>, usize) {
    let mut v: Vec<usize> = pausen.iter().map(|&p| p as usize).collect();
    // the first half still runs (its added time moves the line), or a match kept from before the breaks were noted
    if v.is_empty() { v.push(if n > 60 { 45 } else { n.max(45) }); }
    let rest = match v.len() { 1 => 45, 2 => 30, _ => 15 };
    let bis = (v[v.len() - 1] + rest).max(n);
    (v, bis)
}
/// The rows of two team's values side by side: label, both values as text, both as numbers for the bar.
fn team_reihen(a: &TeamWerte, b: &TeamWerte) -> Vec<(&'static str, [String; 2], [f32; 2])> {
    let mut v = vec![];
    let mut r = |k: &'static str, x: Option<f32>, y: Option<f32>, f: &dyn Fn(f32) -> String| if let (Some(x), Some(y)) = (x, y) { v.push((t(k), [f(x), f(y)], [x, y])); };
    let (p, n) = (|x: f32| format!("{x:.0} %"), |x: f32| format!("{x:.0}"));
    r("ui.werte.ppda", a.ppda, b.ppda, &dez1);
    r("ui.werte.tilt", a.tilt, b.tilt, &p);
    r("ui.werte.eintritte", a.eintritte, b.eintritte, &n);
    r("ui.werte.prog", a.prog, b.prog, &n);
    for (i, k) in ["ui.werte.vor", "ui.werte.quer", "ui.werte.rueck"].into_iter().enumerate() { r(k, a.richtung.map(|x| x[i]), b.richtung.map(|x| x[i]), &p); }
    r("ui.werte.km", a.km, b.km, &dez1);
    r("ui.werte.linie", a.linie, b.linie, &|x| format!("{x:.0} m"));
    for (i, k) in [(0, "ui.werte.kopf"), (2, "ui.werte.schwach"), (3, "ui.werte.box")] { r(k, a.schuesse.map(|x| x[i] as f32), b.schuesse.map(|x| x[i] as f32), &n); }
    v
}
/// Analysis › FL27: the last own match as the game measured it, and the season so far.
pub(super) fn werte_seite(ui: &mut Ui, v: &mut View, c: &Career) {
    let (l, r) = links_rechts();
    let Some((res, w)) = c.last_result.as_ref().and_then(|x| Some((x, x.fl27.as_ref()?))) else {
        ui.card_titled(l, t("ui.werte.titel"), Theme::akzent());
        ui.paragraph(t("ui.werte.leer"), l.x + 16.0, l.y + 64.0, 15.0, l.w - 32.0, Theme::text2());
        saison_karte(ui, c, r);
        return;
    };
    let farben = <[Color; 2]>::from(paar_farben(c, res.h, res.a)).map(|x| lesbar(x, Theme::flaeche(), 1.5));
    let unten = 190.0;
    let l1 = Rect::new(l.x, l.y, l.w, l.h - unten - 12.0);
    ui.card_titled(l1, &format!("{} {}:{} {}", c.world.clubs[res.h].short, res.hg, res.ag, c.world.clubs[res.a].short), Theme::akzent());
    let mut y = l1.y + 60.0;
    let kurve = momentum(&w.druck, &w.pausen);
    if c.feature("momentum") && kurve.len() > 1 { // roh
        ui.text_semi(t("ui.werte.momentum"), l1.x + 16.0, y, 14.0, Theme::text2());
        momentum_balken(Rect::new(l1.x + 16.0, y + 10.0, l1.w - 32.0, 90.0), &kurve, farben, Theme::linie(), &w.pausen);
        y += 128.0;
    }
    let reihen = team_reihen(&w.team[0], &w.team[1]);
    let urteil = c.fl27_urteil(res);
    let zh = ((l1.y + l1.h - y - 22.0 * urteil.len() as f32 - 30.0) / reihen.len().max(1) as f32).clamp(20.0, 36.0);
    for (name, txt, x) in &reihen {
        let (halb, mx) = (l1.w / 2.0 - 160.0, l1.x + l1.w / 2.0);
        ui.text_center(&ui.fit(name, 13.0, 180.0), mx, y, 13.0, Theme::text2());
        for s in 0..2 {
            let bw = halb * x[s] / (x[0] + x[1]).max(0.01);
            rrect(if s == 0 { mx - 94.0 - bw } else { mx + 94.0 }, y - 8.0, bw, 8.0, 4.0, farben[s]);
        }
        ui.text_semi(&txt[0], l1.x + 16.0, y, 14.0, Theme::text());
        ui.text_right(&txt[1], l1.x + l1.w - 16.0, y, 14.0, Theme::text());
        y += zh;
    }
    let mut y = l1.y + l1.h - 22.0 * urteil.len() as f32 - 10.0;
    for (z, ok) in &urteil {
        ui.text(if *ok { "+" } else { "–" }, l1.x + 16.0, y, 15.0, if *ok { Theme::gut() } else { Theme::problem() });
        ui.text(&ui.fit(z, 14.0, l1.w - 60.0), l1.x + 32.0, y, 14.0, Theme::text());
        y += 22.0;
    }
    ui.text(&ui.fit(t("ui.werte.hinweis"), 12.0, l1.w - 32.0), l1.x + 16.0, l1.y + l1.h - 8.0, 12.0, Theme::gedaempft());
    saison_karte(ui, c, Rect::new(l.x, l.y + l.h - unten, l.w, unten));
    // right: mean places or one player's heatmap, below every player of the chosen side
    static SEITE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static WER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);
    use std::sync::atomic::Ordering::Relaxed;
    let wir = (res.a == c.own) as usize;
    let side = if SEITE.load(Relaxed) == 0 { wir } else { 1 - wir };
    ui.card_titled(r, t("ui.werte.wo"), Theme::gold());
    if let Some(i) = ui.segment(Rect::new(r.x + r.w - 320.0, r.y + 6.0, 306.0, 24.0), &[&c.world.clubs[[res.h, res.a][wir]].short, &c.world.clubs[[res.h, res.a][1 - wir]].short], SEITE.load(Relaxed)) { SEITE.store(i, Relaxed); WER.store(usize::MAX, Relaxed); }
    let mut liste: Vec<&SpielerWerte> = w.spieler.iter().filter(|x| x.side as usize == side && x.p < c.world.players.len()).collect();
    liste.sort_by_key(|x| std::cmp::Reverse(x.minuten));
    let mut top = r.y + 50.0;
    if liste.iter().any(|x| x.mitte.is_some()) {
        let feld = Rect::new(r.x + 14.0, r.y + 44.0, r.w - 28.0, (r.h * 0.42).min((r.w - 28.0) * 68.0 / 105.0));
        if let Some(x) = liste.iter().find(|x| x.p == WER.load(Relaxed) && !x.raster.is_empty()) { waermebild(feld, &x.raster); }
        else {
            let f = spielfeld_klein(feld);
            for x in liste.iter().filter(|x| x.minuten >= 30) {
                let Some([m, q]) = x.mitte else { continue };
                let (px, py) = (f.x + f.w * m / 105.0, f.y + f.h * q);
                draw_circle(px, py, 12.0, WHITE);
                draw_circle(px, py, 10.5, farben[side]);
                ui.text_center(&nr_text(c.world.players[x.p].no), px, py + 4.0, 12.0, crate::ui::on(farben[side]));
            }
        }
        ui.text(&ui.fit(t(if WER.load(Relaxed) == usize::MAX { "ui.werte.wo_info" } else { "ui.werte.wo_spieler" }), 12.0, r.w - 28.0), r.x + 14.0, feld.y + feld.h + 16.0, 12.0, Theme::gedaempft());
        top = feld.y + feld.h + 40.0;
    }
    // columns only for what was measured
    let mut spalten: Vec<(&str, Box<dyn Fn(&SpielerWerte) -> String>)> = vec![(t("ui.werte.sp.min"), Box::new(|x| x.minuten.to_string()))];
    if liste.iter().any(|x| x.km.is_some()) { spalten.push((t("ui.werte.sp.km"), Box::new(|x| x.km.map(dez1).unwrap_or_default()))); }
    if liste.iter().any(|x| x.lauf.is_some()) { spalten.push((t("ui.werte.sp.lauf"), Box::new(|x| x.lauf.map(|y| format!("{y:.0} %")).unwrap_or_default()))); }
    if liste.iter().any(|x| x.kraft.is_some()) { spalten.push((t("ui.werte.sp.kraft"), Box::new(|x| x.kraft.map(|y| format!("{y} %")).unwrap_or_default()))); }
    if liste.iter().any(|x| x.paesse.is_some()) {
        spalten.push((t("ui.werte.sp.vor"), Box::new(|x| x.paesse.map(|p| format!("{}/{}", p[1], p[0])).unwrap_or_default())));
        spalten.push((t("ui.werte.sp.prog"), Box::new(|x| format!("{:.0}", x.prog))));
    }
    let (x1, sw) = (r.x + r.w * 0.36, (r.w * 0.64 - 14.0) / spalten.len() as f32);
    for (i, s) in spalten.iter().enumerate() { ui.text_right(s.0, x1 + sw * (i + 1) as f32, top, 12.0, Theme::gedaempft()); }
    let ra = Rect::new(r.x, top + 6.0, r.w, r.y + r.h - top - 12.0);
    let sr = bereich(ui, v, ra);
    let mut y = top + 28.0 - sr;
    for x in &liste {
        let rr = Rect::new(r.x + 8.0, y - 17.0, r.w - 16.0, 25.0);
        if x.p == WER.load(Relaxed) { rrect(rr.x, rr.y, rr.w, rr.h, 5.0, alpha(Theme::gold(), 0.18)); } else if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 5.0, Theme::ueberlagerung()); }
        let pl = &c.world.players[x.p];
        ui.player_photo(r.x + 24.0, y - 5.0, 9.0, pl.id, &pl.name);
        ui.text(&ui.fit(&format!("{} {}", nr_text(pl.no), pl.name), 14.0, r.w * 0.36 - 44.0), r.x + 40.0, y, 14.0, Theme::text());
        for (i, s) in spalten.iter().enumerate() { ui.text_right(&(s.1)(x), x1 + sw * (i + 1) as f32, y, 14.0, Theme::text2()); }
        if ui.hit(rr) { WER.store(if x.p == WER.load(Relaxed) { usize::MAX } else { x.p }, Relaxed); }
        y += 26.0;
    }
    bereich_ende(ra, sr, y);
}
/// Our matches in FL27 this season on average: we and the opponents.
fn saison_karte(ui: &mut Ui, c: &Career, r: Rect) {
    ui.card_titled(r, &crate::tf!("ui.werte.saison", c.fl27_team.len()), Theme::gut());
    let m = |s: usize, f: &dyn Fn(&TeamWerte) -> Option<f32>| { let v: Vec<f32> = c.fl27_team.iter().filter_map(|x| f(&x.team[s])).collect(); (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32) };
    let team = |s: usize| TeamWerte { ppda: m(s, &|x| x.ppda), tilt: m(s, &|x| x.tilt), km: m(s, &|x| x.km), prog: m(s, &|x| x.prog), linie: m(s, &|x| x.linie), eintritte: m(s, &|x| x.eintritte), ..Default::default() };
    let reihen = team_reihen(&team(0), &team(1));
    if reihen.is_empty() { ui.paragraph(t("ui.werte.saison_leer"), r.x + 16.0, r.y + 64.0, 15.0, r.w - 32.0, Theme::text2()); return; }
    ui.text_right(t("ui.werte.wir"), r.x + r.w * 0.74, r.y + 56.0, 12.0, Theme::gedaempft());
    ui.text_right(t("ui.werte.gegner"), r.x + r.w - 16.0, r.y + 56.0, 12.0, Theme::gedaempft());
    let zh = ((r.h - 78.0) / reihen.len() as f32).clamp(18.0, 30.0);
    for (i, (n, x, _)) in reihen.iter().enumerate() {
        let y = r.y + 76.0 + i as f32 * zh;
        ui.text(&ui.fit(n, 14.0, r.w * 0.6), r.x + 16.0, y, 14.0, Theme::text2());
        ui.text_right(&x[0], r.x + r.w * 0.74, y, 14.0, Theme::text());
        ui.text_right(&x[1], r.x + r.w - 16.0, y, 14.0, Theme::text2());
    }
}
/// Player profile › statistics › FL27: his season in the matches played in the game: distance, pass direction, shots, heatmap.
pub(super) fn werte_profil(ui: &mut Ui, c: &Career, p: usize, r: Rect) {
    ui.card_titled(r, t("ui.werte.titel"), Theme::akzent());
    let Some(s) = c.fl27_saison.get(&c.world.players[p].id) else { ui.paragraph(t("ui.werte.profil_leer"), r.x + 16.0, r.y + 64.0, 15.0, r.w - 32.0, Theme::text2()); return };
    let w = r.w * 0.42;
    let mut z = vec![(t("ui.werte.spiele").to_string(), s.spiele.to_string())];
    if s.km_spiele > 0 {
        z.push((t("ui.werte.km_gesamt").into(), dez1(s.km)));
        z.push((t("ui.werte.km_spiel").into(), dez1(s.km / s.km_spiele as f32)));
        if s.km_minuten > 0 { z.push((t("ui.werte.km_90").into(), dez1(s.km * 90.0 / s.km_minuten as f32))); }
    }
    let alle = s.paesse[0] + s.paesse[2] + s.paesse[4];
    if alle > 0 {
        for (k, i) in [("ui.werte.vor", 0), ("ui.werte.quer", 2), ("ui.werte.rueck", 4)] { z.push((t(k).into(), format!("{} % ({}/{})", s.paesse[i] * 100 / alle, s.paesse[i + 1], s.paesse[i]))); }
        z.push((t("ui.werte.prog").into(), format!("{:.0}", s.prog)));
    }
    if s.schuesse[..3].iter().sum::<u32>() > 0 { for (k, i) in [("ui.werte.kopf", 0), ("ui.werte.stark", 1), ("ui.werte.schwach", 2), ("ui.werte.box", 3)] { z.push((t(k).into(), s.schuesse[i].to_string())); } }
    zeilen(ui, Rect::new(r.x, r.y, w, r.h), &z, 66.0);
    let feld = Rect::new(r.x + w + 20.0, r.y + 60.0, r.w - w - 40.0, r.h - 96.0);
    if s.raster.iter().any(|x| *x > 0) {
        waermebild(feld, &s.raster);
        ui.text_center(t("ui.werte.wo_spieler"), feld.x + feld.w / 2.0, r.y + r.h - 14.0, 12.0, Theme::gedaempft());
    } else { ui.text(t("ui.werte.kein_raster"), feld.x, feld.y + 10.0, 14.0, Theme::gedaempft()); }
}
/// The line "Player of the match" of a match report: photo, name, grade.
pub(super) fn mann_zeile(ui: &mut Ui, v: &mut View, c: &Career, res: &MatchResult, x: f32, y: f32, w: f32) -> bool {
    let Some(p) = crate::fl27werte::mann_des_spiels(res).filter(|_| c.feature("mann_des_spiels")) else { return false }; // roh
    let pl = &c.world.players[p];
    rrect(x, y, w, 30.0, 8.0, alpha(Theme::gold(), 0.16));
    ui.player_photo(x + 18.0, y + 15.0, 11.0, pl.id, &pl.name);
    let s = t("ui.werte.mann");
    ui.text(s, x + 38.0, y + 20.0, 13.0, Theme::text2());
    let nx = x + 48.0 + ui.measure(s, 13.0);
    let nm = ui.fit(&pl.name, 15.0, x + w - 56.0 - nx);
    ui.text_semi(&nm, nx, y + 20.0, 15.0, Theme::text());
    name_link(ui, v, p, &nm, nx, y + 20.0, 15.0);
    if let Some(n) = res.ratings.iter().find(|n| n.0 == p) { ui.note_pill(x + w - 28.0, y + 15.0, n.1); }
    true
}

#[cfg(test)]
mod tests {
    use super::momentum_achse;
    /// User report 30.12.: the axis grows with added and extra time, and half-time stays where the first half ended.
    #[test]
    fn momentum_achse_waechst_mit() {
        assert_eq!(momentum_achse(20, &[]), (vec![45], 90));
        assert_eq!(momentum_achse(48, &[]), (vec![48], 93), "added time of the first half");
        assert_eq!(momentum_achse(60, &[48]), (vec![48], 93));
        assert_eq!(momentum_achse(97, &[48]), (vec![48], 97), "added time of the second half");
        assert_eq!(momentum_achse(98, &[48, 97]), (vec![48, 97], 127), "extra time");
        assert_eq!(momentum_achse(113, &[48, 97, 112]), (vec![48, 97, 112], 127));
        assert_eq!(momentum_achse(93, &[]), (vec![45], 93), "a match kept from before");
    }
}
