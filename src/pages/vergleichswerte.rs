use super::*;
use crate::wertung::Wahl;

// ---------------------------------------------------------------- Player comparison by CalcioM (Fabian 04.12.)
// Feature spielervergleich (off by default): squad, scouting, market and profile sort and filter by one ability, an
// ability group or a role value. A row of choices above the list; the strength column then shows the chosen value.

/// The feature is on.
pub(super) fn vg_an(c: &Career) -> bool { c.feature(crate::id("spielervergleich")) }
fn wahl(v: &View) -> Wahl { crate::wertung::wahlen().get(v.vg.0).copied().unwrap_or(Wahl::Gesamt) }
fn rolle(v: &View) -> Option<usize> { v.vg.1.checked_sub(1) }
/// A choice other than the overall is active (the feature on).
pub(super) fn vg_aktiv(v: &View, c: &Career) -> bool { vg_an(c) && wahl(v) != Wahl::Gesamt }
/// The name of a playing style (the game's own list, spielerprofil texts).
pub(super) fn stil_name(s: u8) -> &'static str { tx_liste("spp.stil").get(s as usize).copied().unwrap_or("?") }
/// The name of role `i` (STILE).
fn rollen_name(i: usize) -> &'static str { crate::wertung::STILE.get(i).map_or("", |s| stil_name(*s)) }
/// Shows how his value in style `s` comes about (drawn last in the frame by rechnung_zeichnen): each ability that
/// counts with its weight, and a note when his own style does not suit his position or he has none.
pub(super) fn rechnung(ui: &Ui, pl: &Player, s: u8) {
    let wert = crate::wertung::stilwert(pl, s);
    let g = crate::wertung::gewichte(s);
    let mut ix: Vec<usize> = (0..25).filter(|&i| g[i] > 0.0).collect();
    ix.sort_by(|a, b| g[*b].total_cmp(&g[*a]));
    let zeilen = ix.iter().map(|&i| (crate::pesdb::attr_de_t()[i].to_string(), pl.attrs[i], g[i])).collect();
    let mut hinweis = None;
    if pl.style == s || !crate::wertung::stil_passt(pl) && crate::wertung::bewertet(pl) == s {
        if pl.style == 0 { hinweis = Some(crate::tf!("ui.svg.empfohlen", stil_name(s))); }
        else if !crate::wertung::stil_passt(pl) { hinweis = Some(crate::tf!("ui.svg.passt_nicht", stil_name(pl.style), stil_name(s))); }
    }
    *ui.rechnung.borrow_mut() = Some(crate::ui::Rechnung { stil: s, kopf: stil_name(s).to_string(), wert, hinweis, zeilen });
}
/// The block of `rechnung` at the mouse: the role's icon, name and value on top, then one line per ability with its name,
/// his value in the usual value colour, its weight, and a mark green where it lifts the role value, red where it pulls
/// it down; the note that the weights are provisional below.
pub fn rechnung_zeichnen(ui: &Ui) {
    let Some(r) = ui.rechnung.borrow_mut().take() else { return };
    let w = 300.0;
    let hinweis: Vec<String> = r.hinweis.as_deref().map(|h| ui.wrap(h, 13.0, w - 24.0)).unwrap_or_default();
    let fuss = ui.wrap(crate::inhalt::t("ui.svg.vorlaeufig"), 12.0, w - 24.0);
    let h = 44.0 + hinweis.len() as f32 * 17.0 + 22.0 + r.zeilen.len() as f32 * 20.0 + 8.0 + fuss.len() as f32 * 15.0 + 8.0;
    let x = (ui.mouse.x + 14.0).min(crate::ui::breite() - w - 4.0);
    let y = (ui.mouse.y + 22.0).min(crate::ui::hoehe() - h - 4.0).max(4.0);
    rrect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 10.0, Theme::schatten());
    rrect(x, y, w, h, 8.0, Theme::flaeche());
    rrect_line(x, y, w, h, 8.0, Theme::akzent());
    rollen_icon(r.stil, x + 22.0, y + 22.0, Theme::akzent());
    let (kopf, g, _) = ui.zweizeilig(&r.kopf, 16.0, w - 98.0);
    for (i, l) in kopf.iter().enumerate() { ui.text_semi(l, x + 40.0, y + 22.0 + g * 0.35 + (i as f32 - (kopf.len() - 1) as f32 / 2.0) * g * 1.15, g, Theme::text()); }
    ui.pill(x + w - 34.0, y + 22.0, r.wert, 38.0);
    let mut yy = y + 44.0;
    for z in &hinweis { ui.text(z, x + 12.0, yy + 12.0, 13.0, Theme::achtung()); yy += 17.0; }
    ui.text(&ui.fit(crate::inhalt::t("ui.svg.rechnung"), 12.0, w - 24.0), x + 12.0, yy + 14.0, 12.0, Theme::gedaempft());
    yy += 22.0;
    for (name, v, g) in &r.zeilen {
        let hoch = *v >= r.wert;
        draw_rectangle(x + 12.0, yy + 4.0, 3.0, 14.0, if hoch { Theme::gut() } else { Theme::problem() });
        ui.text(&ui.fit(name, 14.0, 150.0), x + 22.0, yy + 16.0, 14.0, Theme::text());
        ui.text_right(&format!("{v:.0}"), x + 200.0, yy + 16.0, 14.0, Theme::skala(*v));
        ui.text_right(&format!("{:.0} %", g * 100.0), x + 252.0, yy + 16.0, 13.0, Theme::text2()); // roh
        ui.text_right(if hoch { "+" } else { "−" }, x + w - 12.0, yy + 16.0, 15.0, if hoch { Theme::gut() } else { Theme::problem() }); // roh
        yy += 20.0;
    }
    yy += 8.0;
    for z in &fuss { ui.text(z, x + 12.0, yy + 11.0, 12.0, Theme::gedaempft()); yy += 15.0; }
}
/// The name of a choice; `kurz`: for a column head.
fn wahl_name(w: Wahl, kurz: bool) -> String {
    match w {
        Wahl::Gesamt => crate::inhalt::t("ui.svg.gesamt").into(),
        Wahl::Gruppe(g) => crate::inhalt::t(&format!("ui.svg.gruppe.{}", crate::wertung::wertegruppen()[g].0)).into(),
        Wahl::Rolle => crate::inhalt::t(if kurz { "ui.svg.rolle_kurz" } else { "ui.svg.rolle" }).into(),
        Wahl::Wert(i) => crate::pesdb::attr_de_t()[i].into(),
    }
}
/// The value of player `p` under the current choice and the role it belongs to; None: not known or not his role.
pub(super) fn vg_wert(v: &View, c: &Career, p: usize) -> Option<(f32, Option<usize>)> {
    crate::wertung::vergleichswert(&c.world.players[p], &bekannte_werte(c, p), wahl(v), rolle(v))
}
/// The sort key of player `p` (higher first, grouped by role, unknown last).
pub(super) fn vg_sort(v: &View, c: &Career, p: usize) -> Sk { Sk::N(crate::wertung::sortwert(vg_wert(v, c, p))) }
/// Keeps who can play a chosen role and reaches the minimum (unknown values do not reach it).
pub(super) fn vg_filtern(v: &View, c: &Career, liste: &mut Vec<usize>) {
    if !vg_aktiv(v, c) { return; }
    if let (Wahl::Rolle, Some(r)) = (wahl(v), rolle(v)) { liste.retain(|&p| crate::wertung::spielt_rolle(&c.world.players[p], r)); }
    if v.vg.2 > 0 { liste.retain(|&p| vg_wert(v, c, p).is_some_and(|x| x.0.round() >= v.vg.2 as f32)); }
}
/// The head of the strength column: the chosen value while one is active.
/// `breite`: room up to the next column (a long name is shortened, the arrow of the sorting still fits).
pub(super) fn vg_kopf(ui: &Ui, v: &View, c: &Career, sonst: &'static str, breite: f32) -> String { if vg_aktiv(v, c) { ui.fit(&wahl_name(wahl(v), true), 14.0, breite - 22.0) } else { sonst.into() } }
/// The cell of the strength column for the chosen value: a pill (a "?" while unknown), the role's name beside it for the
/// best role; the mouse shows the whole name. `breite`: room right of the pill for the role's name.
pub(super) fn vg_zelle(ui: &Ui, v: &View, c: &Career, p: usize, cx: f32, cy: f32, breite: f32) {
    match vg_wert(v, c, p) {
        None => ui.text_center("?", cx, cy + 6.0, 16.0, Theme::gedaempft()),
        Some((w, r)) => {
            ui.pill(cx, cy, w, 38.0);
            let Some(r) = r else { return };
            rollen_icon(crate::wertung::STILE[r], cx + 30.0, cy, Theme::teil(&c.world.players[p].pos));
            if breite > 40.0 { ui.text(&ui.fit(rollen_name(r), 11.0, breite - 18.0), cx + 41.0, cy + 4.0, 11.0, Theme::text2()); }
            if ui.info(Rect::new(cx - 19.0, cy - 11.0, 42.0 + breite, 22.0)) { rechnung(ui, &c.world.players[p], crate::wertung::STILE[r]); }
        }
    }
}
/// A small drawn icon for each playing style (the fonts have none), centred at (x, y), about 14 px: the area's shape
/// (goal, shield, diamond, circle, wing, target) and a mark for the way he plays. 0 (balanced): a dashed circle.
pub(super) fn rollen_icon(stil: u8, x: f32, y: f32, c: Color) {
    let l = |a: f32, b: f32, d: f32, e: f32| draw_line(x + a, y + b, x + d, y + e, 1.6, c);
    let k = |a: f32, b: f32, r: f32| draw_circle_lines(x + a, y + b, r, 1.6, c);
    let punkt = |a: f32, b: f32| draw_circle(x + a, y + b, 2.2, c);
    let pfeil = |a: f32, unten: f32, oben: f32| { l(a, unten, a, oben); l(a - 2.5, oben + 2.5, a, oben); l(a + 2.5, oben + 2.5, a, oben); };
    let tor = || { l(-7.0, 6.0, -7.0, -5.0); l(-7.0, -5.0, 7.0, -5.0); l(7.0, -5.0, 7.0, 6.0); };
    let schild = || { l(-6.0, -6.0, 6.0, -6.0); l(-6.0, -6.0, -6.0, 1.0); l(6.0, -6.0, 6.0, 1.0); l(-6.0, 1.0, 0.0, 7.0); l(6.0, 1.0, 0.0, 7.0); };
    let halb = || { l(-7.0, -6.0, -2.0, -6.0); l(-7.0, -6.0, -7.0, 1.0); l(-7.0, 1.0, -4.5, 5.0); };
    let raute = || { l(0.0, -7.0, 7.0, 0.0); l(7.0, 0.0, 0.0, 7.0); l(0.0, 7.0, -7.0, 0.0); l(-7.0, 0.0, 0.0, -7.0); };
    let kreuz = |r: f32| { l(-r, -r, r, r); l(-r, r, r, -r); };
    match stil {
        17 => { tor(); punkt(0.0, 1.5); }
        16 => { tor(); pfeil(0.0, 6.0, -6.0); }
        15 => { schild(); pfeil(0.0, 3.0, -3.5); }
        9 => { schild(); kreuz(2.5); }
        10 => { schild(); pfeil(-2.0, 3.0, -3.5); pfeil(2.0, 3.0, -3.5); }
        12 => { halb(); l(1.0, 0.0, 7.0, 0.0); }
        11 => { halb(); pfeil(4.0, 6.0, -6.0); }
        21 => { halb(); k(4.0, 0.0, 3.5); draw_circle(x + 4.0, y, 1.2, c); }
        8 => { raute(); l(-3.5, 0.0, 3.5, 0.0); }
        20 => { raute(); pfeil(0.0, 3.0, -3.5); }
        7 => { l(0.0, -7.0, 0.0, 7.0); l(-3.0, -4.0, 0.0, -7.0); l(3.0, -4.0, 0.0, -7.0); l(-3.0, 4.0, 0.0, 7.0); l(3.0, 4.0, 0.0, 7.0); }
        14 => { k(0.0, 1.0, 6.0); l(0.0, 1.0, 5.0, -6.0); l(2.0, -6.0, 5.0, -6.0); l(5.0, -6.0, 5.0, -3.0); }
        5 => { k(0.0, 0.0, 7.0); l(-3.5, -3.0, -3.5, 3.5); k(2.5, 0.0, 2.6); }
        6 => { raute(); punkt(0.0, -2.0); }
        4 => { l(-6.0, -7.0, -6.0, 7.0); l(-3.0, 5.0, 5.0, -3.0); l(1.0, -3.0, 5.0, -3.0); l(5.0, -3.0, 5.0, 1.0); }
        18 => { l(-6.0, -7.0, -6.0, 7.0); l(-2.0, 4.0, 1.0, 0.0); l(1.0, 0.0, 4.0, 4.0); l(4.0, 4.0, 7.0, 0.0); l(-2.0, -2.0, 1.0, -6.0); l(1.0, -6.0, 4.0, -2.0); }
        19 => { l(-6.0, -7.0, -6.0, 7.0); l(-3.0, 5.0, 0.0, -3.0); l(0.0, -3.0, 4.0, -6.0); l(3.0, -1.0, 7.0, -1.0); l(3.0, -1.0, 3.0, 6.0); l(7.0, -1.0, 7.0, 6.0); }
        1 => { k(0.0, 0.0, 6.5); k(0.0, 0.0, 2.8); draw_circle(x, y, 1.2, c); }
        2 => { l(-5.0, -7.0, -5.0, -1.0); l(-5.0, 3.0, -5.0, 7.0); l(5.0, -7.0, 5.0, -1.0); l(5.0, 3.0, 5.0, 7.0); pfeil(0.0, 7.0, -7.0); }
        3 => { l(-7.0, -5.0, 7.0, -5.0); l(-7.0, -5.0, -7.0, 5.0); l(7.0, -5.0, 7.0, 5.0); l(-7.0, 5.0, 7.0, 5.0); punkt(0.0, 0.0); }
        13 => { k(0.0, -4.0, 3.0); l(0.0, -1.0, 0.0, 7.0); l(-6.0, 7.0, 6.0, 7.0); }
        _ => { for n in 0..8 { let a = n as f32 * std::f32::consts::FRAC_PI_4; let (s0, c0) = a.sin_cos(); let (s1, c1) = (a + 0.45).sin_cos(); l(c0 * 6.5, s0 * 6.5, c1 * 6.5, s1 * 6.5); } }
    }
}
/// The role shown beside a player: the chosen one when he plays it, else his own (his style, or the recommended one); None while his values are not known.
pub(super) fn vg_rolle(v: &View, c: &Career, p: usize) -> Option<(usize, f32)> {
    let pl = &c.world.players[p];
    let k = bekannte_werte(c, p);
    let x = crate::wertung::vergleichswert(pl, &k, Wahl::Rolle, rolle(v)).or_else(|| crate::wertung::vergleichswert(pl, &k, Wahl::Rolle, None))?;
    Some((x.1?, x.0))
}
/// The role icon of player `p` at (x, y), in his position's colour; the mouse shows how the value comes about.
pub(super) fn vg_rolle_zeichen(ui: &Ui, v: &View, c: &Career, p: usize, x: f32, y: f32) {
    let Some((r, w)) = vg_rolle(v, c, p) else { return };
    let pl = &c.world.players[p];
    let s = crate::wertung::STILE[r];
    // his own style when it fits, else the recommended one dashed (none) or with a warning mark (one that does not fit)
    if pl.style == 0 && s == crate::wertung::bewertet(pl) { rollen_icon(0, x, y, Theme::gedaempft()); }
    rollen_icon(s, x, y, Theme::teil(&pl.pos));
    if pl.style != 0 && !crate::wertung::stil_passt(pl) { draw_circle(x + 7.0, y - 7.0, 3.0, Theme::achtung()); }
    if ui.info(Rect::new(x - 9.0, y - 9.0, 18.0, 18.0)) { rechnung(ui, pl, s); }
    let _ = w;
}
/// Room a position tag takes (ui.pos_tag), to put the role icon right after it.
pub(super) fn pos_breite(ui: &Ui, pos: &str) -> f32 { ui.measure_semi(pos, 13.0) + 10.0 }
/// The row of choices at (x, y): the value, the role (for the role value only); give them to auswahl_vorher/zeichnen.
pub(super) fn vg_felder(v: &View, x: f32, y: f32) -> Vec<Auswahl> {
    let mut f = vec![Auswahl { r: Rect::new(x, y, 230.0, 36.0), titel: crate::inhalt::t("ui.svg.vergleich").into(), items: crate::wertung::wahlen().into_iter().map(|w| wahl_name(w, false)).collect(), sel: v.vg.0 }];
    if wahl(v) == Wahl::Rolle {
        let items = std::iter::once(crate::inhalt::t("ui.svg.beste_rolle").to_string()).chain((0..crate::wertung::STILE.len()).map(|i| rollen_name(i).to_string())).collect();
        f.push(Auswahl { r: Rect::new(x + 238.0, y, 200.0, 36.0), titel: crate::inhalt::t("ui.svg.rolle_feld").into(), items, sel: v.vg.1 });
    }
    f
}
/// A choice in field `f` of vg_felder: the list `liste` then sorts by its strength column `spalte`, highest first.
pub(super) fn vg_setzen(v: &mut View, f: usize, i: usize, liste: u8, spalte: usize) {
    if f == 0 { v.vg.0 = i; if wahl(v) != Wahl::Rolle { v.vg.1 = 0; } } else { v.vg.1 = i; }
    if wahl(v) == Wahl::Gesamt { v.vg.2 = 0; v.sortierung.remove(&liste); } else { v.sortierung.insert(liste, (spalte, false)); }
    v.scroll = 0.0;
    v.scrolls.clear();
}
/// Right of the fields (from x): the minimum as a slider while a value is chosen, and the note that role values are provisional.
pub(super) fn vg_minimum(ui: &mut Ui, v: &mut View, c: &Career, x: f32, y: f32, bis: f32) {
    if !vg_aktiv(v, c) { return; }
    let x = x + if wahl(v) == Wahl::Rolle { 446.0 } else { 238.0 };
    ui.text(crate::inhalt::t("ui.svg.minimum"), x, y + 14.0, 13.0, Theme::text2());
    let wert = if v.vg.2 == 0 { crate::inhalt::t("ui.svg.egal").to_string() } else { format!("≥ {}", v.vg.2) };
    ui.text_semi(&wert, x, y + 32.0, 15.0, Theme::text());
    let sw = (bis - x - 90.0).clamp(60.0, 220.0);
    if let Some(n) = ui.slider(Rect::new(x + 82.0, y + 12.0, sw, 14.0), v.vg.2 as i32, 0, 99) { v.vg.2 = n as u8; v.scroll = 0.0; v.scrolls.clear(); }
    if wahl(v) == Wahl::Rolle && bis - (x + 100.0 + sw) > 80.0 { ui.text_passend(crate::inhalt::t("ui.svg.vorlaeufig"), x + 100.0 + sw, y + 23.0, 12.0, bis - (x + 100.0 + sw), 2, Theme::achtung()); }
}

/// Profile: the ability groups (0–99) and the role values of his positions, best first and marked provisional; known
/// values only (`kennt`). Returns the y below.
pub(super) fn vg_profil(ui: &Ui, v: &View, pl: &Player, kennt: &[bool], x: f32, mut y: f32, w: f32, unten: f32) -> f32 {
    use crate::wertung::{spielt_rolle, vergleichswert, wertegruppen, STILE};
    let zeile = |y: f32, name: &str, wert: Option<f32>, hell: bool| {
        ui.text(&ui.fit(name, 13.0, 170.0), x, y, 13.0, if hell { Theme::akzent() } else { Theme::text2() });
        match wert {
            Some(w2) => { ui.bar(x + 180.0, y - 8.0, w - 220.0, 7.0, w2 / 99.0, Theme::skala(w2)); ui.text_right(&format!("{w2:.0}"), x + w, y, 14.0, Theme::skala(w2)); }
            None => ui.text_right("?", x + w, y, 14.0, Theme::gedaempft()),
        }
    };
    ui.text_semi(crate::inhalt::t("ui.svg.gruppen_titel"), x, y, 14.0, Theme::text2());
    y += 22.0;
    for g in 0..wertegruppen().len() {
        if y > unten { return y; }
        let hell = wahl(v) == Wahl::Gruppe(g);
        zeile(y, &wahl_name(Wahl::Gruppe(g), false), vergleichswert(pl, kennt, Wahl::Gruppe(g), None).map(|x| x.0), hell);
        y += 20.0;
    }
    y += 8.0;
    if y > unten { return y; }
    ui.text_semi(crate::inhalt::t("ui.svg.rollen_titel"), x, y, 14.0, Theme::text2());
    y += 22.0;
    let mut r: Vec<(usize, Option<f32>)> = (0..STILE.len()).filter(|&i| spielt_rolle(pl, i)).map(|i| (i, vergleichswert(pl, kennt, Wahl::Rolle, Some(i)).map(|x| x.0))).collect();
    // his own role (style, or the recommended one) first, then the others best first
    let eigen = STILE.iter().position(|s| *s == crate::wertung::bewertet(pl));
    r.sort_by(|a, b| (Some(b.0) == eigen).cmp(&(Some(a.0) == eigen)).then(b.1.unwrap_or(0.0).total_cmp(&a.1.unwrap_or(0.0))));
    for (i, w2) in r {
        if y > unten { break; }
        rollen_icon(STILE[i], x + 6.0, y - 4.0, Theme::teil(&pl.pos));
        let name = format!("      {}", rollen_name(i)); // roh
        zeile(y, &name, w2, rolle(v) == Some(i));
        if w2.is_some() && ui.info(Rect::new(x, y - 14.0, w, 20.0)) { rechnung(ui, pl, STILE[i]); }
        y += 20.0;
    }
    y
}
