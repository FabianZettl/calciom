use super::*;
use crate::wertung::Wahl;

// ---------------------------------------------------------------- Player comparison by CalcioM (Fabian 04.12.)
// Feature spielervergleich (on in new careers): squad, scouting, market and profile sort and filter by one ability, an
// ability group or a player type. A row of choices above the list; the strength column then shows the chosen value.

/// The feature is on.
pub(super) fn vg_an(c: &Career) -> bool { c.feature(crate::id("spielervergleich")) }
fn wahl(v: &View) -> Wahl { crate::wertung::wahlen().get(v.vg.0).copied().unwrap_or(Wahl::Gesamt) }
fn typ(v: &View) -> Option<u8> { v.vg.1.checked_sub(1).map(|t| t as u8) }
/// A choice other than the overall is active (the feature on).
pub(super) fn vg_aktiv(v: &View, c: &Career) -> bool { vg_an(c) && wahl(v) != Wahl::Gesamt }
/// The name of a playing style (the game's own list, spielerprofil texts): only where FL27's style itself is meant. A player's
/// role is always named by `typ_name`.
pub(super) fn stil_name(s: u8) -> &'static str { tx_liste("spp.stil").get(s as usize).copied().unwrap_or("?") }
/// The name of player type `t` (wertung.toml), and in one sentence what he does on the pitch.
pub(super) fn typ_name(t: u8) -> &'static str { crate::inhalt::t(&format!("ui.typ.{}", crate::wertung::typen_liste()[t as usize].id)) }
pub(crate) fn typ_text(t: u8) -> &'static str { crate::inhalt::t(&format!("ui.typ.{}.text", crate::wertung::typen_liste()[t as usize].id)) }
/// His role on `slot` with the ball: icon and name; without abilities there is only FL27's playing style.
pub(super) fn rolle_auf(c: &Career, p: usize, slot: &str) -> (u8, &'static str) {
    c.typ_platz(p, slot).map_or_else(|| { let s = crate::wertung::stil_auf(&c.world.players[p], slot); (s, stil_name(s)) }, |t| (typ_symbol(t), typ_name(t)))
}
/// The icon of a type.
pub(super) fn typ_symbol(t: u8) -> u8 { crate::wertung::typen_liste()[t as usize].symbol }
/// His overall in type `t` on `slot` (gesamtwert.rs). Only for someone whose abilities are all known.
pub(super) fn typ_zahl(c: &Career, p: usize, slot: &str, t: u8) -> f32 {
    c.gesamt_auf(p, slot, Some(t)).wert
}
/// Shows what type `t` is and how the number `wert` beside it comes about (drawn last in the frame by rechnung_zeichnen): the parts
/// of his overall in this type and each ability that counts with its weight, our own men's with today's form.
pub(super) fn rechnung(ui: &Ui, c: &Career, p: usize, slot: &str, t: u8, wert: f32) {
    let pl = &c.world.players[p];
    let (dort, roh) = (crate::wertung::typwert(pl, slot, t), crate::wertung::mittel(pl, slot, t));
    let zeilen = zeilen(&pl.attrs, &if c.gehoert_uns(p) { crate::world::attrs_mit_zuschlag(pl) } else { pl.attrs.clone() }, crate::wertung::gewichte_cm(slot, t));
    // the mean of the abilities is not the number shown: say how the two belong together
    let hinweis = Some({
        let mittel = (dort.round() != roh.round()).then(|| crate::tf!("ui.svg.auf_skala_basis", format!("{roh:.0}"), format!("{dort:.0}")));
        std::iter::once(c.gesamt_auf(p, slot, Some(t)).text()).chain(mittel).collect::<Vec<_>>().join("\n") // roh
    });
    *ui.rechnung.borrow_mut() = Some(crate::ui::Rechnung { symbol: typ_symbol(t), kopf: typ_name(t).to_string(), text: typ_text(t), wert, hinweis, zeilen });
}
/// The lines of `rechnung`, the heaviest ability first: `jetzt` is shown, the change is against `basis`, both in the whole
/// numbers shown (and written into FL27).
fn zeilen(basis: &[f32], jetzt: &[f32], g: &[f32; 25]) -> Vec<(String, f32, f32, f32)> {
    let mut ix: Vec<usize> = (0..jetzt.len()).filter(|&i| g[i] > 0.0).collect();
    ix.sort_by(|a, b| g[*b].total_cmp(&g[*a]));
    ix.into_iter().map(|i| (crate::pesdb::attr_de_t()[i].to_string(), jetzt[i], g[i], jetzt[i].round() - basis[i].round())).collect()
}
/// "+6", "−2"
pub(super) fn vorzeichen(x: f32) -> String { format!("{x:+.0}").replace('-', "−") }
/// The block of `rechnung` at the mouse: the type's icon, name and value on top, what he does, then one line per ability with its name,
/// his value in the usual value colour, today's change, its weight, and a mark green where it lifts the value, red where it pulls
/// it down; the note that the fit is an estimate below.
pub fn rechnung_zeichnen(ui: &Ui) {
    let Some(r) = ui.rechnung.borrow_mut().take() else { return };
    let w = 320.0;
    let text = ui.wrap(r.text, 14.0, w - 24.0);
    let hinweis: Vec<String> = r.hinweis.as_deref().map(|h| ui.wrap(h, 13.0, w - 24.0)).unwrap_or_default();
    let fuss = ui.wrap(crate::inhalt::t("ui.svg.einschaetzung"), 12.0, w - 24.0);
    let h = 44.0 + text.len() as f32 * 18.0 + 4.0 + hinweis.len() as f32 * 17.0 + 22.0 + r.zeilen.len() as f32 * 20.0 + 8.0 + fuss.len() as f32 * 15.0 + 8.0;
    let x = (ui.mouse.x + 14.0).min(crate::ui::breite() - w - 4.0);
    let y = (ui.mouse.y + 22.0).min(crate::ui::hoehe() - h - 4.0).max(4.0);
    rrect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 10.0, Theme::schatten());
    rrect(x, y, w, h, 8.0, Theme::flaeche());
    rrect_line(x, y, w, h, 8.0, Theme::akzent());
    rollen_icon(r.symbol, x + 22.0, y + 22.0, Theme::akzent());
    let (kopf, g, _) = ui.zweizeilig(&r.kopf, 16.0, w - 98.0);
    for (i, l) in kopf.iter().enumerate() { ui.text_semi(l, x + 40.0, y + 22.0 + g * 0.35 + (i as f32 - (kopf.len() - 1) as f32 / 2.0) * g * 1.15, g, Theme::text()); }
    ui.pill(x + w - 34.0, y + 22.0, r.wert, 38.0);
    let mut yy = y + 44.0;
    for z in &text { ui.text(z, x + 12.0, yy + 12.0, 14.0, Theme::text2()); yy += 18.0; }
    yy += 4.0;
    for z in &hinweis { ui.text(z, x + 12.0, yy + 12.0, 13.0, Theme::achtung()); yy += 17.0; }
    ui.text(&ui.fit(crate::inhalt::t("ui.svg.rechnung"), 12.0, w - 24.0), x + 12.0, yy + 14.0, 12.0, Theme::gedaempft());
    yy += 22.0;
    let schnitt: f32 = r.zeilen.iter().map(|z| z.1 * z.2).sum();
    for (name, v, g, d) in &r.zeilen {
        let hoch = *v >= schnitt;
        draw_rectangle(x + 12.0, yy + 4.0, 3.0, 14.0, if hoch { Theme::gut() } else { Theme::problem() });
        ui.text(&ui.fit(name, 14.0, 150.0), x + 22.0, yy + 16.0, 14.0, Theme::text());
        ui.wert_rechts(*v, x + 200.0, yy + 16.0, 14.0);
        if *d != 0.0 { ui.text(&vorzeichen(*d), x + 204.0, yy + 15.0, 12.0, if *d > 0.0 { Theme::gut() } else { Theme::problem() }); }
        ui.text_right(&format!("{:.0} %", g * 100.0), x + 272.0, yy + 16.0, 13.0, Theme::text2()); // roh
        ui.text_right(if hoch { "+" } else { "−" }, x + w - 12.0, yy + 16.0, 15.0, if hoch { Theme::gut() } else { Theme::problem() }); // roh
        yy += 20.0;
    }
    yy += 8.0;
    for z in &fuss { ui.text(z, x + 12.0, yy + 11.0, 12.0, Theme::gedaempft()); yy += 15.0; }
}
/// The name of a choice.
fn wahl_name(w: Wahl) -> String {
    match w {
        Wahl::Gesamt => crate::inhalt::t("ui.svg.gesamt").into(),
        Wahl::Gruppe(g) => crate::inhalt::t(&format!("ui.svg.gruppe.{}", crate::wertung::wertegruppen()[g].0)).into(),
        Wahl::Typ => crate::inhalt::t("ui.svg.typ").into(),
        Wahl::Wert(i) => crate::pesdb::attr_de_t()[i].into(),
    }
}
/// The value of player `p` under the current choice and the type it belongs to; None: not known or not his type.
pub(super) fn vg_wert(v: &View, c: &Career, p: usize) -> Option<(f32, Option<u8>)> {
    let pl = &c.world.players[p];
    let (w, t) = crate::wertung::vergleichswert(pl, &bekannte_werte(c, p), wahl(v), typ(v))?;
    Some((t.and_then(|t| Some(typ_zahl(c, p, crate::wertung::typ_platz(pl, t)?, t))).unwrap_or(w), t))
}
/// The sort key of player `p` (higher first, grouped by type, unknown last).
pub(super) fn vg_sort(v: &View, c: &Career, p: usize) -> Sk { Sk::N(crate::wertung::sortwert(vg_wert(v, c, p))) }
/// Keeps who is a chosen type and reaches the minimum (unknown values do not reach it). Someone whose abilities are not all
/// known stays with a "?" when his positions allow the type, whatever he is: else the filter would tell.
pub(super) fn vg_filtern(v: &View, c: &Career, liste: &mut Vec<usize>) {
    if !vg_aktiv(v, c) { return; }
    if let (Wahl::Typ, Some(t)) = (wahl(v), typ(v)) { liste.retain(|&p| { let pl = &c.world.players[p]; if bekannte_werte(c, p).iter().all(|&b| b) { crate::wertung::hat_typ(pl, t) } else { crate::wertung::typ_platz(pl, t).is_some() } }); }
    if v.vg.2 > 0 { liste.retain(|&p| vg_wert(v, c, p).is_some_and(|x| x.0.round() >= v.vg.2 as f32)); }
}
/// The head of the strength column: the chosen value while one is active.
/// `breite`: room up to the next column (a long name is shortened, the arrow of the sorting still fits).
pub(super) fn vg_kopf(ui: &Ui, v: &View, c: &Career, sonst: &'static str, breite: f32) -> String { if vg_aktiv(v, c) { ui.fit(&wahl_name(wahl(v)), 14.0, breite - 22.0) } else { sonst.into() } }
/// The cell of the strength column for the chosen value: a pill (a "?" while unknown), the type's icon beside it for
/// the player type, with the name where it fits whole; the mouse shows the whole name. `breite`: room right of the pill for the name.
pub(super) fn vg_zelle(ui: &Ui, v: &View, c: &Career, p: usize, cx: f32, cy: f32, breite: f32) {
    match vg_wert(v, c, p) {
        None => ui.text_center("?", cx, cy + 6.0, 16.0, Theme::gedaempft()),
        Some((w, r)) => {
            ui.pill(cx, cy, w, 38.0);
            let (pl, Some(t)) = (&c.world.players[p], r) else { return };
            rollen_icon(typ_symbol(t), cx + 30.0, cy, Theme::teil(&pl.pos));
            if ui.fit(typ_name(t), 11.0, breite - 18.0) == typ_name(t) { ui.text(typ_name(t), cx + 41.0, cy + 4.0, 11.0, Theme::text2()); }
            if ui.info(Rect::new(cx - 19.0, cy - 11.0, 42.0 + breite, 22.0)) { rechnung(ui, c, p, crate::wertung::typ_platz(pl, t).unwrap_or(&pl.pos), t, w); }
        }
    }
}
/// A small drawn icon for each playing style and player type (the fonts have none), centred at (x, y), about 14 px: the area's shape
/// (goal, shield, diamond, circle, wing, target) and a mark for the way he plays. 0 (balanced): a dashed circle.
pub(super) fn rollen_icon(stil: u8, x: f32, y: f32, c: Color) { rollen_icon_mal(stil, x, y, c, 1.0) }
/// The same `m` times as large.
fn rollen_icon_mal(stil: u8, x: f32, y: f32, c: Color, m: f32) {
    let l = |a: f32, b: f32, d: f32, e: f32| draw_line(x + a * m, y + b * m, x + d * m, y + e * m, 1.6 * m, c);
    let k = |a: f32, b: f32, r: f32| draw_circle_lines(x + a * m, y + b * m, r * m, 1.6 * m, c);
    let punkt = |a: f32, b: f32| draw_circle(x + a * m, y + b * m, 2.2 * m, c);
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
        21 => { halb(); k(4.0, 0.0, 3.5); draw_circle(x + 4.0 * m, y, 1.2 * m, c); }
        8 => { raute(); l(-3.5, 0.0, 3.5, 0.0); }
        20 => { raute(); pfeil(0.0, 3.0, -3.5); }
        7 => { l(0.0, -7.0, 0.0, 7.0); l(-3.0, -4.0, 0.0, -7.0); l(3.0, -4.0, 0.0, -7.0); l(-3.0, 4.0, 0.0, 7.0); l(3.0, 4.0, 0.0, 7.0); }
        14 => { k(0.0, 1.0, 6.0); l(0.0, 1.0, 5.0, -6.0); l(2.0, -6.0, 5.0, -6.0); l(5.0, -6.0, 5.0, -3.0); }
        5 => { k(0.0, 0.0, 7.0); l(-3.5, -3.0, -3.5, 3.5); k(2.5, 0.0, 2.6); }
        6 => { raute(); punkt(0.0, -2.0); }
        4 => { l(-6.0, -7.0, -6.0, 7.0); l(-3.0, 5.0, 5.0, -3.0); l(1.0, -3.0, 5.0, -3.0); l(5.0, -3.0, 5.0, 1.0); }
        18 => { l(-6.0, -7.0, -6.0, 7.0); l(-2.0, 4.0, 1.0, 0.0); l(1.0, 0.0, 4.0, 4.0); l(4.0, 4.0, 7.0, 0.0); l(-2.0, -2.0, 1.0, -6.0); l(1.0, -6.0, 4.0, -2.0); }
        19 => { l(-6.0, -7.0, -6.0, 7.0); l(-3.0, 5.0, 0.0, -3.0); l(0.0, -3.0, 4.0, -6.0); l(3.0, -1.0, 7.0, -1.0); l(3.0, -1.0, 3.0, 6.0); l(7.0, -1.0, 7.0, 6.0); }
        1 => { k(0.0, 0.0, 6.5); k(0.0, 0.0, 2.8); draw_circle(x, y, 1.2 * m, c); }
        2 => { l(-5.0, -7.0, -5.0, -1.0); l(-5.0, 3.0, -5.0, 7.0); l(5.0, -7.0, 5.0, -1.0); l(5.0, 3.0, 5.0, 7.0); pfeil(0.0, 7.0, -7.0); }
        3 => { l(-7.0, -5.0, 7.0, -5.0); l(-7.0, -5.0, -7.0, 5.0); l(7.0, -5.0, 7.0, 5.0); l(-7.0, 5.0, 7.0, 5.0); punkt(0.0, 0.0); }
        13 => { k(0.0, -4.0, 3.0); l(0.0, -1.0, 0.0, 7.0); l(-6.0, 7.0, 6.0, 7.0); }
        // only for player types
        22 => { tor(); k(0.0, 1.5, 3.2); }
        23 => { schild(); l(0.0, -3.5, 0.0, 3.0); l(-2.5, 0.5, 0.0, 3.0); l(2.5, 0.5, 0.0, 3.0); }
        24 => schild(),
        25 => { halb(); l(7.0, 0.0, -1.0, 0.0); l(1.5, -2.5, -1.0, 0.0); l(1.5, 2.5, -1.0, 0.0); }
        26 => { raute(); kreuz(2.2); }
        27 => raute(),
        28 => { k(0.0, 0.0, 6.5); l(-3.5, 0.0, 3.5, 0.0); l(0.0, -3.5, 0.0, 3.5); }
        29 => { k(0.0, 0.0, 6.5); l(0.0, -3.5, 0.0, 3.0); l(-2.5, 0.5, 0.0, 3.0); l(2.5, 0.5, 0.0, 3.0); }
        30 => { for a in [-5.0, -0.5, 4.0] { l(a - 2.0, 3.0, a, -3.0 + 1.0); l(a + 2.0, 3.0, a, -3.0 + 1.0); } l(-7.0, 6.5, 7.0, 6.5); }
        31 => { k(0.0, 0.0, 6.5); punkt(-2.5, 1.5); punkt(2.5, -1.5); }
        32 => { l(-7.0, -2.0, 7.0, -2.0); pfeil(0.0, 7.0, -7.0); }
        33 => { l(-6.0, -7.0, -6.0, 7.0); l(4.0, 7.0, -1.0, 3.5); l(-1.0, 3.5, 4.0, 0.0); pfeil(4.0, 0.0, -7.0); }
        34 => { schild(); punkt(-2.2, 0.5); pfeil(2.0, 3.0, -3.5); }
        35 => { l(-6.0, -7.0, -6.0, 7.0); l(-3.0, 5.0, -1.0, -1.5); l(-1.0, -1.5, 3.0, -4.0); l(3.0, -4.0, 7.0, -3.0); punkt(6.0, 3.0); }
        36 => { raute(); l(0.0, -3.5, 0.0, 3.0); l(-2.5, 0.5, 0.0, 3.0); l(2.5, 0.5, 0.0, 3.0); }
        37 => { raute(); punkt(-1.5, 1.5); l(-1.5, 1.5, 3.0, -3.0); }
        38 => { l(-6.0, -7.0, -6.0, 7.0); k(2.0, 0.0, 4.5); punkt(2.0, 0.0); }
        39 => { punkt(-5.0, 0.0); punkt(5.0, 0.0); pfeil(0.0, 7.0, -7.0); }
        _ => { for n in 0..8 { let a = n as f32 * std::f32::consts::FRAC_PI_4; let (s0, c0) = a.sin_cos(); let (s1, c1) = (a + 0.45).sin_cos(); l(c0 * 6.5, s0 * 6.5, c1 * 6.5, s1 * 6.5); } }
    }
}
/// The type shown beside a player: the one filtered for when he is it, else the role he plays; None while his values are not all known.
pub(super) fn vg_typ(v: &View, c: &Career, p: usize) -> Option<u8> {
    let pl = &c.world.players[p];
    if !bekannte_werte(c, p).iter().all(|&b| b) { return None; }
    typ(v).filter(|&t| crate::wertung::hat_typ(pl, t)).or_else(|| c.rolle_beim_verein(p))
}
/// The icon of his type at (x, y), in his position's colour; the mouse shows what it is and how the value comes about.
pub(super) fn vg_typ_zeichen(ui: &Ui, v: &View, c: &Career, p: usize, x: f32, y: f32) {
    let Some(t) = vg_typ(v, c, p) else { return };
    let pl = &c.world.players[p];
    rollen_icon(typ_symbol(t), x, y, Theme::teil(&pl.pos));
    if ui.info(Rect::new(x - 9.0, y - 9.0, 18.0, 18.0)) { let slot = crate::wertung::typ_platz(pl, t).unwrap_or(&pl.pos); rechnung(ui, c, p, slot, t, typ_zahl(c, p, slot, t)); }
}
/// Room a position tag takes (ui.pos_tag), to put the type's icon right after it.
pub(super) fn pos_breite(ui: &Ui, pos: &str) -> f32 { ui.measure_semi(pos, 13.0) + 10.0 }
/// The row of choices at (x, y): the value, the type (for the player type only); give them to auswahl_vorher/zeichnen.
pub(super) fn vg_felder(v: &View, x: f32, y: f32) -> Vec<Auswahl> {
    let mut f = vec![Auswahl { r: Rect::new(x, y, 230.0, 36.0), titel: crate::inhalt::t("ui.svg.vergleich").into(), items: crate::wertung::wahlen().into_iter().map(|w| wahl_name(w)).collect(), sel: v.vg.0 }];
    if wahl(v) == Wahl::Typ {
        let items = std::iter::once(crate::inhalt::t("ui.svg.bester_typ").to_string()).chain((0..crate::wertung::typen_liste().len()).map(|t| typ_name(t as u8).to_string())).collect();
        f.push(Auswahl { r: Rect::new(x + 238.0, y, 200.0, 36.0), titel: crate::inhalt::t("ui.svg.typ").into(), items, sel: v.vg.1 });
    }
    f
}
/// A choice in field `f` of vg_felder: the list `liste` then sorts by its strength column `spalte`, highest first.
pub(super) fn vg_setzen(v: &mut View, f: usize, i: usize, liste: u8, spalte: usize) {
    if f == 0 { v.vg.0 = i; if wahl(v) != Wahl::Typ { v.vg.1 = 0; } } else { v.vg.1 = i; }
    if wahl(v) == Wahl::Gesamt { v.vg.2 = 0; v.sortierung.remove(&liste); } else { v.sortierung.insert(liste, (spalte, false)); }
    v.scroll = 0.0;
    v.scrolls.clear();
}
/// Right of the fields (from x): the minimum as a slider while a value is chosen, and the note that a type is an estimate.
pub(super) fn vg_minimum(ui: &mut Ui, v: &mut View, c: &Career, x: f32, y: f32, bis: f32) {
    if !vg_aktiv(v, c) { return; }
    let x = x + if wahl(v) == Wahl::Typ { 446.0 } else { 238.0 };
    ui.text(crate::inhalt::t("ui.svg.minimum"), x, y + 14.0, 13.0, Theme::text2());
    let wert = if v.vg.2 == 0 { crate::inhalt::t("ui.svg.egal").to_string() } else { format!("≥ {}", v.vg.2) };
    ui.text_semi(&wert, x, y + 32.0, 15.0, Theme::text());
    let sw = (bis - x - 90.0).clamp(60.0, 220.0);
    if let Some(n) = ui.slider(Rect::new(x + 82.0, y + 12.0, sw, 14.0), v.vg.2 as i32, 0, 99) { v.vg.2 = n as u8; v.scroll = 0.0; v.scrolls.clear(); }
    if wahl(v) == Wahl::Typ && bis - (x + 100.0 + sw) > 80.0 { ui.text_passend(crate::inhalt::t("ui.svg.einschaetzung"), x + 100.0 + sw, y + 23.0, 12.0, bis - (x + 100.0 + sw), 2, Theme::gedaempft()); }
}

/// How he fills type `t` on `slot`, in sentences: how well the role suits him, the two abilities that carry it, and
/// what holds him back.
fn rolle_worte(pl: &Player, slot: &str, t: u8) -> String {
    let beste = crate::wertung::bester_typ_auf(pl, slot).unwrap_or(t);
    let ab = crate::wertung::typwert(pl, slot, beste).round() - crate::wertung::typwert(pl, slot, t).round();
    let stufe = if beste == t { 0 } else if ab <= 2.0 { 1 } else if ab <= 5.0 { 2 } else { 3 };
    let [stark, schwach] = crate::wertung::typ_staerken(pl, slot, t);
    let satz = |art: &str, i: usize| crate::inhalt::t(&format!("ui.rolle.{art}.{}", crate::entwicklung::NAMEN[i])).to_string(); // roh
    let mut z = vec![crate::tf!(&format!("ui.rolle.passt.{stufe}"), typ_name(beste))];
    z.extend(stark.iter().take(2).map(|&i| satz("stark", i))); // roh
    if stark.is_empty() { z.push(crate::inhalt::t("ui.rolle.ausgeglichen").into()); }
    z.push(schwach.first().map_or_else(|| crate::inhalt::t("ui.rolle.ohne_schwaeche").into(), |&i| satz("schwach", i))); // roh
    z.join(" ")
}
/// The card of the role he plays (Fabian 28.12.): its icon, name and value, what he does on the pitch, how he fills it with his
/// abilities (`pl`: he as the page shows them), and those that carry the role or hold him back. Only for someone whose abilities are all known. Returns its lower edge.
fn rollenkarte(ui: &Ui, c: &Career, p: usize, pl: &Player, slot: &str, t: u8, x: f32, y: f32, w: f32) -> f32 {
    let farbe = Theme::teil(&pl.pos);
    let (r, b) = (x + 12.0, w - 24.0);
    let absaetze = [("ui.rolle.platz", ui.wrap(typ_text(t), 14.0, b)), ("ui.rolle.ausfuellung", ui.wrap(&rolle_worte(pl, slot, t), 14.0, b))]; // roh
    let listen = crate::wertung::typ_staerken(pl, slot, t);
    let n = listen.iter().map(|l| l.len()).max().unwrap_or(0);
    let h = 58.0 + absaetze.iter().map(|a| 22.0 + a.1.len() as f32 * 18.0 + 6.0).sum::<f32>() + if n > 0 { 24.0 + n as f32 * 20.0 } else { 0.0 } + 6.0;
    rrect(x, y, w, h, 8.0, Theme::ueberlagerung());
    rrect_line(x, y, w, h, 8.0, alpha(farbe, 0.6));
    rollen_icon_mal(typ_symbol(t), x + 30.0, y + 29.0, farbe, 2.2);
    let (name, g, _) = ui.einzeilig(typ_name(t), 18.0, w - 112.0);
    ui.text_semi(&name, x + 56.0, y + 27.0, g, Theme::text());
    ui.text(&ui.fit(crate::inhalt::t(rolle_art(pl, slot, t)), 13.0, w - 112.0), x + 56.0, y + 46.0, 13.0, Theme::text2());
    let wert = c.gesamt_auf(p, slot, Some(t)).wert;
    ui.pill(x + w - 30.0, y + 29.0, wert, 40.0);
    if ui.info(Rect::new(x, y, w, 54.0)) { rechnung(ui, c, p, slot, t, wert); }
    let mut yy = y + 58.0;
    for (kopf, zeilen) in &absaetze {
        ui.text(crate::inhalt::t(kopf), r, yy + 14.0, 13.0, Theme::gedaempft());
        yy += 22.0;
        for z in zeilen { ui.text(z, r, yy + 12.0, 14.0, Theme::text()); yy += 18.0; }
        yy += 6.0;
    }
    if n > 0 {
        let halb = b / 2.0;
        for (s, (kopf, f)) in [("ui.rolle.traegt", Theme::gut()), ("ui.rolle.bremst", Theme::problem())].into_iter().enumerate() { // roh
            let sx = r + s as f32 * (halb + 4.0);
            if listen[s].is_empty() { continue; }
            ui.text(&ui.fit(crate::inhalt::t(kopf), 13.0, halb - 8.0), sx, yy + 14.0, 13.0, f);
            for (k, &i) in listen[s].iter().enumerate() {
                let zy = yy + 36.0 + k as f32 * 20.0;
                ui.text(&ui.fit(crate::pesdb::attr_de_t()[i], 14.0, halb - 40.0), sx, zy, 14.0, Theme::text());
                ui.wert_rechts(pl.attrs[i], sx + halb - 8.0, zy, 14.0);
            }
        }
    }
    y + h
}

/// The roles to choose from on `slot`, the same list on the line-up card and in the profile: their ids ("typ:<n>", the first one
/// "Automatic", leaves it to the one he fills best from day to day), the one in force and the entries. `zahl`: his overall in a type.
pub(super) fn rollen_wahl(c: &Career, p: usize, slot: &str, pl: &Player, zahl: &dyn Fn(u8) -> f32) -> (Vec<String>, String, Vec<String>) {
    let (w, gewaehlt) = (crate::wertung::typen_passung(pl, slot), c.typ_gewaehlt(p, slot));
    let zeile = |t: u8, name: String| crate::tf!("ui.svg.rolle_eintrag", format!("{:.0}", zahl(t)), name);
    let (mut ids, mut items) = (vec![], vec![]);
    if let Some(&(t, _)) = w.first() {
        ids.push(crate::id("typ:").to_string());
        items.push(zeile(t, format!("{}: {}", crate::inhalt::t("ui.pages.binde_auto"), typ_name(t)))); // roh
    }
    for (i, (t, _)) in w.into_iter().enumerate() {
        ids.push(format!("typ:{t}")); // roh
        items.push(zeile(t, if i == 0 { crate::tf!("ui.auf.rolle_auto", typ_name(t)) } else { typ_name(t).to_string() }));
    }
    (ids, gewaehlt.map_or("typ:".into(), |t| format!("typ:{t}")), items) // roh
}
/// The role he plays at his club (another club's coach gives it for the match) as far as our scouts know him: with every ability.
pub(crate) fn bekannte_rolle(c: &Career, p: usize) -> Option<u8> { c.rolle_beim_verein(p).filter(|_| bekannte_werte(c, p).iter().all(|x| *x)) }
/// "Icon Pressing Forward CF": the role first, his position small behind it, in the width `w`.
pub(crate) fn rolle_mit_position(ui: &Ui, t: u8, pos: &str, x: f32, y: f32, w: f32, mitte: bool) {
    let farbe = lesbar(Theme::teil(pos), Theme::erhoehung(), 4.5);
    let pw = ui.measure(pos_de(pos), 11.0);
    let (name, g, _) = ui.einzeilig(typ_name(t), 14.0, w - 26.0 - pw);
    let nw = ui.measure_semi(&name, g);
    let x = if mitte { x + (w - 26.0 - pw - nw).max(0.0) / 2.0 } else { x };
    rollen_icon(typ_symbol(t), x + 8.0, y - 5.0, farbe);
    ui.text_semi(&name, x + 20.0, y, g, Theme::text());
    ui.text(pos_de(pos), x + 26.0 + nw, y, 11.0, farbe);
}
/// Can the manager choose his role: our own, abilities known.
pub(super) fn rolle_waehlbar(c: &Career, p: usize) -> bool {
    let pl = &c.world.players[p];
    pl.team == c.own as i32 && pl.attrs.len() == 25
}
/// What a role does without the gameplay modules, below `text`; with a module installed there is nothing to add.
pub(super) fn mit_modulhinweis(text: &str) -> String {
    if crate::spielertypen::modul_da() { text.to_string() } else { format!("{text} {}", crate::inhalt::t("ui.rolle.ohne_modul")) }
}
/// The open list of roles; the entry under the mouse or the controller's frame says how such a player moves. `id`: of field and entry.
pub(super) fn rollen_liste_zeichnen<'a>(ui: &mut Ui, v: &View, felder: &[Auswahl], id: &dyn Fn(usize, usize) -> &'a str) {
    liste_zeichnen(ui, v, felder, &|ui, f, i, r, _| {
        if let Some(t) = id(f, i).strip_prefix("typ:").and_then(|t| t.parse().ok()).filter(|_| r.contains(ui.mouse)) { *ui.tooltip.borrow_mut() = Some(mit_modulhinweis(typ_text(t))); } // roh
        (0.0, 0.0)
    });
}

/// The same card across the page, `w` wide: icon, name, value and what he does on the left, how he fills the role in the middle, his
/// abilities on the right. Returns its height; `oben`: draw it there.
pub(super) fn rollenkarte_breit(ui: &Ui, c: &Career, p: usize, pl: &Player, slot: &str, t: u8, w: f32, oben: Option<(f32, f32)>) -> f32 {
    let (kb, lb) = (270.0, 134.0);
    let mb = w - kb - 2.0 * lb - 72.0;
    let (platz, worte) = (ui.wrap(typ_text(t), 14.0, kb), ui.wrap(&rolle_worte(pl, slot, t), 14.0, mb));
    let h = (56.0 + platz.len() as f32 * 18.0).max(28.0 + worte.len() as f32 * 18.0).max(88.0) + 12.0;
    let Some((x, y)) = oben else { return h };
    let farbe = Theme::teil(&pl.pos);
    rrect(x, y, w, h, 8.0, Theme::ueberlagerung());
    rrect_line(x, y, w, h, 8.0, alpha(farbe, 0.6));
    let kopf = |x: f32, k: &str, b: f32, f: Color| ui.text(&ui.fit(crate::inhalt::t(k), 13.0, b), x, y + 22.0, 13.0, f);
    let absatz = |x: f32, y: f32, z: &[String]| for (i, l) in z.iter().enumerate() { ui.text(l, x, y + i as f32 * 18.0, 14.0, Theme::text()); };
    let x1 = x + 14.0;
    rollen_icon_mal(typ_symbol(t), x1 + 16.0, y + 29.0, farbe, 2.2);
    let (name, g, _) = ui.einzeilig(typ_name(t), 18.0, kb - 90.0);
    ui.text_semi(&name, x1 + 42.0, y + 27.0, g, Theme::text());
    ui.text(&ui.fit(crate::inhalt::t(rolle_art(pl, slot, t)), 13.0, kb - 90.0), x1 + 42.0, y + 46.0, 13.0, Theme::text2());
    let wert = c.gesamt_auf(p, slot, Some(t)).wert;
    ui.pill(x1 + kb - 22.0, y + 29.0, wert, 40.0);
    absatz(x1, y + 69.0, &platz);
    let x2 = x1 + kb + 22.0;
    kopf(x2, "ui.rolle.ausfuellung", mb, Theme::gedaempft()); // roh
    absatz(x2, y + 43.0, &worte);
    for (s, (liste, (k, f))) in crate::wertung::typ_staerken(pl, slot, t).iter().zip([("ui.rolle.traegt", Theme::gut()), ("ui.rolle.bremst", Theme::problem())]).enumerate() { // roh
        let lx = x2 + mb + 22.0 + s as f32 * lb;
        if !liste.is_empty() { kopf(lx, k, lb - 12.0, f); }
        for (i, &a) in liste.iter().enumerate() { let ly = y + 44.0 + i as f32 * 20.0; ui.text(&ui.fit(crate::pesdb::attr_de_t()[a], 14.0, lb - 44.0), lx, ly, 14.0, Theme::text()); ui.wert_rechts(pl.attrs[a], lx + lb - 14.0, ly, 14.0); }
    }
    if ui.info(Rect::new(x, y, kb + 14.0, 54.0)) { rechnung(ui, c, p, slot, t, wert); }
    h
}
/// "Chosen by you", "His best role" or, at another club, "His coach's choice".
fn rolle_art(pl: &Player, slot: &str, t: u8) -> &'static str {
    if crate::wertung::gewaehlter_typ(pl, slot) == Some(t) { "ui.rolle.gewaehlt" } else if crate::wertung::bester_typ_auf(pl, slot) == Some(t) { "ui.rolle.beste" } else { "ui.rolle.trainer" } // roh
}

/// Profile: the types that describe him with what they mean, how well he would fit the other types of his positions (an
/// estimate), and the ability groups (0–99); known values only (`kennt`). `heute`: player `p` with
/// the form in his abilities, for the ability groups; `rolle`: the role he plays (None: not known); `karte`: his role card here too (no room for the wide one). Returns the y below.
pub(super) fn vg_profil(ui: &Ui, v: &View, c: &Career, p: usize, heute: &Player, kennt: &[bool], rolle: Option<(&str, u8)>, karte: bool, x: f32, mut y: f32, w: f32) -> f32 {
    use crate::wertung::{typ_platz, typen_liste, vergleichswert, wertegruppen};
    let zeile = |y: f32, dx: f32, name: &str, wert: Option<f32>, hell: bool| {
        let (n, g, _) = ui.einzeilig(name, 13.0, 170.0 - dx);
        ui.text(&n, x + dx, y, g, if hell { Theme::akzent() } else { Theme::text2() });
        match wert {
            Some(w2) => { ui.bar(x + 180.0, y - 8.0, w - 220.0, 7.0, w2 / 99.0, if crate::ui::wert_stufe(w2) == 0 { Theme::text2() } else { Theme::wert(w2) }); ui.wert_rechts(w2, x + w, y, 14.0); }
            None => ui.text_right("?", x + w, y, 14.0, Theme::gedaempft()),
        }
    };
    let pl = &c.world.players[p];
    let farbe = Theme::teil(&pl.pos);
    let wert = |t: u8| if kennt.iter().all(|x| *x) { typ_platz(pl, t).map(|s| typ_zahl(c, p, s, t)) } else { None };
    if karte || rolle.is_none() {
        ui.text_semi(crate::inhalt::t("ui.svg.typ"), x, y, 14.0, Theme::text2());
        y += 24.0;
        match rolle {
            Some((slot, t)) => y = rollenkarte(ui, c, p, heute, slot, t, x, y - 16.0, w) + 26.0,
            None => for l in ui.wrap(crate::inhalt::t("ui.svg.typ_unbekannt"), 13.0, w) { ui.text(&l, x, y, 13.0, Theme::gedaempft()); y += 18.0; },
        }
    }
    // what else he could be; the order says nothing about someone whose values are not known
    let mut r: Vec<(u8, Option<f32>)> = (0..typen_liste().len() as u8).filter(|t| rolle.map(|r| r.1) != Some(*t) && typ_platz(pl, *t).is_some()).map(|t| (t, wert(t))).collect();
    r.sort_by(|a, b| b.1.unwrap_or(0.0).total_cmp(&a.1.unwrap_or(0.0)));
    ui.text_semi(crate::inhalt::t("ui.svg.eignung"), x, y, 14.0, Theme::text2());
    y += 22.0;
    for (t, w2) in r {
        rollen_icon(typ_symbol(t), x + 8.0, y - 4.0, farbe);
        zeile(y, 24.0, typ_name(t), w2, typ(v) == Some(t));
        if let Some(w2) = w2.filter(|_| ui.info(Rect::new(x, y - 14.0, w, 20.0))) { rechnung(ui, c, p, typ_platz(pl, t).unwrap_or(&pl.pos), t, w2); }
        y += 20.0;
    }
    y += 8.0;
    ui.text_semi(crate::inhalt::t("ui.svg.gruppen_titel"), x, y, 14.0, Theme::text2());
    y += 22.0;
    for g in 0..wertegruppen().len() {
        zeile(y, 0.0, &wahl_name(Wahl::Gruppe(g)), vergleichswert(heute, kennt, Wahl::Gruppe(g), None).map(|x| x.0), wahl(v) == Wahl::Gruppe(g));
        y += 20.0;
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The role suggested as his best one stays once it is picked, even when another fits him better later; "Automatic" follows his abilities.
    #[test]
    fn beste_rolle_bleibt_gewaehlt() {
        let mut c = Career::new(crate::world::testwelt(1), 0, "Test");
        let (p, slot) = (c.world.clubs[c.own].squad[0], "DMF"); // roh
        let jaeger = crate::wertung::typen_liste().iter().position(|x| x.id == "ball_winning_midfielder").unwrap() as u8; // roh
        let als_jaeger = |c: &mut Career| { c.world.players[p].attrs = vec![70.0; 25]; for i in [16, 18, 19] { c.world.players[p].attrs[i] = 90.0; } };
        let klick = |c: &mut Career, name: String| {
            let (ids, _, items) = rollen_wahl(c, p, slot, &c.world.players[p], &|_| 70.0);
            let i = items.iter().position(|x| x.ends_with(&name)).unwrap();
            c.rolle_waehlen(p, slot, ids[i].strip_prefix("typ:").unwrap().parse().ok()); // roh
            assert_eq!(rollen_wahl(c, p, slot, &c.world.players[p], &|_| 70.0).1, ids[i], "the entry clicked is the one in force");
        };
        als_jaeger(&mut c);
        klick(&mut c, crate::tf!("ui.auf.rolle_auto", typ_name(jaeger)));
        assert_eq!(c.typ_platz(p, slot), Some(jaeger));
        c.world.players[p].attrs = vec![70.0; 25];
        let besser = crate::wertung::bester_typ_auf(&c.world.players[p], slot);
        assert_ne!(besser, Some(jaeger));
        assert_eq!(c.typ_platz(p, slot), Some(jaeger), "picked, so it stays");
        als_jaeger(&mut c);
        klick(&mut c, format!("{}: {}", crate::inhalt::t("ui.pages.binde_auto"), typ_name(jaeger))); // roh
        c.world.players[p].attrs = vec![70.0; 25];
        assert_eq!(c.typ_platz(p, slot), besser, "automatic goes on following him");
    }
    /// The role card has a sentence for every ability that counts in a type, and one for every player however flat his abilities are.
    #[test]
    fn rollenkarte_hat_fuer_alles_worte() {
        let mut p = crate::world::testwelt(5).players[0].clone();
        for pos in crate::pesdb::POS { for t in 0..crate::wertung::typen_liste().len() as u8 { for i in (0..25).filter(|&i| crate::wertung::gewichte_cm(pos, t)[i] > 0.0) { for art in ["stark", "schwach"] { // roh
            let k = format!("ui.rolle.{art}.{}", crate::entwicklung::NAMEN[i]);
            assert!(crate::inhalt::t(&k) != k && !crate::inhalt::t(&k).is_empty(), "{k}");
        } } } }
        p.pos = "CF".into(); // roh
        for (attrs, stark, schwach) in [(vec![70.0; 25], 0, 0), ((0..25).map(|i| if i == 7 { 90.0 } else if i == 11 { 40.0 } else { 70.0 }).collect(), 1, 1)] {
            p.attrs = attrs;
            for t in crate::wertung::moegliche(&p, "CF").collect::<Vec<_>>() { // roh
                let [a, b] = crate::wertung::typ_staerken(&p, "CF", t); // roh
                assert!(a.len() >= stark && b.len() == schwach && a.iter().all(|i| !b.contains(i)));
                let w = super::rolle_worte(&p, &p.pos, t);
                assert!(!w.contains("ui.") && !w.contains('%'), "{w}"); // roh
            }
        }
    }
    /// Base + change = value shown, for a good and a bad day; nothing on a neutral one or when the form is already in.
    #[test]
    fn rechnung_zeigt_die_werte_von_heute() {
        let mut p = crate::world::testwelt(5).players[0].clone();
        p.pos = "AMF".into(); // roh
        p.attrs = (0..25).map(|i| 60.4 + i as f32).collect();
        (p.morale, p.fit) = (60.0, 100.0);
        let g = crate::wertung::gewichte_cm("AMF", 5); // roh
        for (form, hoch) in [(5.0, 1.0), (-5.0, -1.0), (0.0, 0.0)] {
            p.form = form;
            let heute = crate::world::attrs_mit_zuschlag(&p);
            let z = super::zeilen(&p.attrs, &heute, g);
            assert_eq!(z.len(), g.iter().filter(|x| **x > 0.0).count());
            for (name, v, _, d) in &z {
                let i = (0..25).find(|&i| crate::pesdb::attr_de_t()[i] == name).unwrap();
                assert_eq!((p.attrs[i].round() + d, *v), (heute[i].round(), heute[i]), "{name}");
                assert!(*d == 0.0 || d.signum() == hoch, "{name} {d}");
            }
            assert_eq!(z.iter().any(|x| x.3 != 0.0), hoch != 0.0);
            // the profile hands over a player with the form in his abilities: shown as they are, not raised again
            assert!(super::zeilen(&heute, &heute, g).iter().zip(&z).all(|(a, b)| a.1 == b.1 && a.3 == 0.0));
        }
    }
}
