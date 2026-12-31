use super::*;

// ---------------------------------------------------------------- Spielerprofil (Python: SpielerprofilSeite.qml, Spieleruebersicht.qml)
/// A text of assets/texte/spielerprofil.json (copied from core/texts/spielerprofil.json, own keys added).
pub(super) fn tx(k: &str) -> &'static str { profil_texte()[k].as_str().unwrap_or("") }
pub(super) fn tx_liste(k: &str) -> Vec<&'static str> { profil_texte()[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default() }
fn profil_texte() -> &'static serde_json::Value { crate::inhalt::eigen("spielerprofil") }
fn pw(k: &str) -> &'static serde_json::Value { crate::regeln::wert("profilseite", k) }
use crate::regeln::f;
fn indizes(v: &serde_json::Value) -> Vec<usize> { v.as_array().map(|a| a.iter().filter_map(|x| x.as_u64().map(|x| x as usize)).collect()).unwrap_or_default() }
/// Groups of the 25 abilities: (id, indices, colour), all of them for the list of values.
pub(super) fn gruppen() -> Vec<(&'static str, Vec<usize>, Color)> { gruppen_aus("gruppen", false) }
/// The axes of the spider: the field groups without those marked "spinne": false, keepers their own (profilseite.json gruppen_tw).
pub(super) fn achsen(tw: bool) -> Vec<(&'static str, Vec<usize>, Color)> {
    gruppen_aus(match (tw, spinne_fl27()) { (true, false) => "gruppen_tw", (true, true) => "gruppen_tw_fl27", (false, true) => "gruppen_fl27", _ => "gruppen" }, true)
}
/// The name of a spider axis: its group's, else the player DNA's (the FL27 arrangement takes finishing and build-up from there).
pub(super) fn achsen_name(id: &str) -> &'static str { let n = tx(&format!("spp.gruppe.{id}")); if n.is_empty() { tx(&format!("spp.dna.{id}")) } else { n } }
/// The feature spinne_fl27 (Settings › Display or › Features, set each frame from the career): the spider with attack at
/// the top and defence at the bottom, keepers with their build-up at the top and the saving at the bottom; field players with
/// CalcioM's categories and values in a layout resembling FL27's hexagon (finishing, build-up, physical, defence, movement, technique where the
/// game has shooting, passing, physical, defence, speed, dribbling); only the drawing, the value list keeps its groups.
static SPINNE_FL27: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn spinne_fl27() -> bool { SPINNE_FL27.load(std::sync::atomic::Ordering::Relaxed) }
pub fn spinne_fl27_setzen(an: bool) { SPINNE_FL27.store(an, std::sync::atomic::Ordering::Relaxed) }
fn gruppen_aus(k: &str, spinne: bool) -> Vec<(&'static str, Vec<usize>, Color)> {
    pw(k).as_array().unwrap().iter().filter(|g| !spinne || g["spinne"].as_bool() != Some(false)).map(|g| (g["id"].as_str().unwrap(), indizes(&g["werte"]), hex(u32::from_str_radix(g["farbe"].as_str().unwrap(), 16).unwrap()))).collect()
}
/// The small pitch with the positions a player can play: own position, played well, played somewhat.
pub(super) fn positionsfeld(ui: &Ui, pf: Rect, stufe: &dyn Fn(usize) -> u8) {
    let lc = alpha(Theme::text(), 0.35);
    crate::ui::rrect_rand(pf.x, pf.y, pf.w, pf.h, 4.0, 1.5, lc);
    draw_line(pf.x, pf.y + pf.h / 2.0, pf.x + pf.w, pf.y + pf.h / 2.0, 1.0, lc);
    crate::ui::ring(pf.x + pf.w / 2.0, pf.y + pf.h / 2.0, pf.h * 0.13, 1.2, 1.0, lc);
    for y in [pf.y, pf.y + pf.h * 0.85] { draw_rectangle_lines(pf.x + pf.w * 0.3, y, pf.w * 0.4, pf.h * 0.15, 2.0, lc); }
    let lage = pw("feldlage").as_array().unwrap();
    for k in 0..13 {
        let (fx, fy) = (lage[k][0].as_f64().unwrap() as f32, lage[k][1].as_f64().unwrap() as f32);
        let (x, y) = (pf.x + fx * pf.w, pf.y + fy * pf.h);
        let col = match stufe(k) { 3 => Theme::akzent(), 2 => Theme::gut(), 1 => Theme::achtung(), _ => { draw_circle(x, y, 4.4, alpha(Theme::text(), 0.3)); continue } };
        // the disc is as wide as its tag needs (LWF, MCD …), at any text size
        let tag = pos_de(crate::pesdb::POS[k]);
        draw_circle(x, y, (ui.measure_semi(tag, 10.0) / 2.0 + 2.5).max(if stufe(k) == 3 { 11.5 } else { 10.0 }), col);
        ui.text_center(tag, x, y + 3.5, 10.0, on(col));
    }
}
/// The spider diagram of the ability groups (field player or keeper axes); `werte`: each group's mean under its name.
pub(super) fn spinne(ui: &Ui, pl: &Player, mx: f32, my: f32, rad: f32, werte: bool) { spinne_vergleich(ui, pl, None, mx, my, rad, werte) }
/// The spider with a second player's shape under it in gold (tactics board: the picked player against the one under the
/// mouse), his value beside each group's; only when both have the same axes (two keepers or two field players).
pub(super) fn spinne_vergleich(ui: &Ui, pl: &Player, gegen: Option<&Player>, mx: f32, my: f32, rad: f32, werte: bool) {
    let tw = pl.pos == crate::id("GK");
    let gr = achsen(tw);
    let n = gr.len();
    let pt = |i: usize, t: f32| { let w = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / n as f32; vec2(mx + w.cos() * rad * t, my + w.sin() * rad * t) };
    for ring in [0.33, 0.66, 1.0] { for i in 0..n { let (p1, p2) = (pt(i, ring), pt((i + 1) % n, ring)); draw_line(p1.x, p1.y, p2.x, p2.y, 1.0, alpha(Theme::text(), 0.15)); } }
    let mw: Vec<f32> = gr.iter().map(|g| mittel(pl, &g.1).unwrap_or(40.0)).collect();
    let wert: Vec<f32> = mw.iter().map(|m| ((m - 40.0) / 59.0).clamp(0.05, 1.0)).collect();
    let mw2: Option<Vec<f32>> = gegen.filter(|g| g.attrs.len() == 25 && (g.pos == crate::id("GK")) == tw).map(|g| gr.iter().map(|x| mittel(g, &x.1).unwrap_or(40.0)).collect());
    if let Some(m2) = &mw2 {
        let w2: Vec<f32> = m2.iter().map(|m| ((m - 40.0) / 59.0).clamp(0.05, 1.0)).collect();
        for i in 0..n {
            let j = (i + 1) % n;
            let (p1, p2) = (pt(i, w2[i]), pt(j, w2[j]));
            draw_triangle(vec2(mx, my), p1, p2, alpha(gegenfarbe(), 0.14));
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let (p1, p2) = (pt(i, wert[i]), pt(j, wert[j]));
        draw_triangle(vec2(mx, my), p1, p2, alpha(Theme::akzent(), 0.25));
        draw_line(p1.x, p1.y, p2.x, p2.y, 2.5, Theme::akzent());
        let e = pt(i, 1.0);
        draw_line(mx, my, e.x, e.y, 1.0, alpha(Theme::text(), 0.12));
        let name = achsen_name(gr[i].0);
        if werte {
            // the name with the values below it, outside the web: left and right of it beside the corner, else centred
            let (dx, dy) = ((e.x - mx) / rad, (e.y - my) / rad);
            let (gn, gw) = if rad >= 60.0 { (14.0, 18.0) } else { (12.0, 14.0) };
            let (a, b) = (format!("{:.0}", mw[i]), mw2.as_ref().map(|m| format!("{:.0}", m[i])).unwrap_or_default());
            let vb = ui.measure_title(&a, gw) + if b.is_empty() { 0.0 } else { 6.0 + ui.measure_title(&b, gw) };
            let nb = ui.measure(name, gn);
            let (nx, vx) = if dx > 0.3 { (e.x + 8.0, e.x + 8.0) } else if dx < -0.3 { (e.x - 8.0 - nb, e.x - 8.0 - vb) } else { (e.x - nb / 2.0, e.x - vb / 2.0) };
            let ny = if dx.abs() > 0.3 { e.y + dy * 6.0 - 1.0 } else if dy < 0.0 { e.y - gw - 6.0 } else { e.y + gn + 4.0 };
            ui.text(name, nx, ny, gn, Theme::text2());
            ui.title(&a, vx, ny + gw * 0.92, gw, if b.is_empty() { Theme::wert(mw[i]) } else { Theme::akzent() });
            if !b.is_empty() { ui.title(&b, vx + ui.measure_title(&a, gw) + 6.0, ny + gw * 0.92, gw, gegenfarbe()); }
        } else { let l = pt(i, 1.28); ui.text_center(name, l.x, l.y + 4.0, 10.0, lesbar(gr[i].2, Theme::flaeche(), 4.0)); }
    }
    // the other's edge last and dashed, so it shows where both lie on each other
    if let Some(m2) = &mw2 {
        let w2: Vec<f32> = m2.iter().map(|m| ((m - 40.0) / 59.0).clamp(0.05, 1.0)).collect();
        for i in 0..n {
            let (a, b) = (pt(i, w2[i]), pt((i + 1) % n, w2[(i + 1) % n]));
            let z = ((b - a).length() / 9.0).ceil().max(1.0);
            for k in 0..z as usize { let (p, q) = (a.lerp(b, k as f32 / z), a.lerp(b, (k as f32 + 0.6) / z)); draw_line(p.x, p.y, q.x, q.y, 2.5, gegenfarbe()); }
        }
    }
}
/// Stars of a value as on the template (40 → ½, every 11 points one star, at most 5).
pub(super) fn profil_sterne(w: f32) -> f32 { (((w - f("profilseite", "sterne.von")) / f("profilseite", "sterne.je_stern") * 2.0).round() / 2.0).clamp(0.5, 5.0) }
/// Which of the 25 values the person knows: all for own players and from knowledge level 4, the best share of them before
/// (scouting.toml sterne.einzelwerte_anteil, as the short view), none below level 2.
pub fn bekannte_werte(c: &Career, p: usize) -> Vec<bool> {
    let pl = &c.world.players[p];
    if pl.attrs.len() != 25 { return vec![false; 25]; }
    let st = if c.gehoert_uns(p) { 5 } else { c.sicht(p) };
    if st >= 4 { return vec![true; 25]; }
    if st < 2 { return vec![false; 25]; }
    let n = (25.0 * crate::mensch::arr("scouting", "sterne.einzelwerte_anteil")[st].as_f64().unwrap() as f32).round() as usize;
    let mut idx: Vec<usize> = (0..25).collect();
    idx.sort_by(|a, b| pl.attrs[*b].partial_cmp(&pl.attrs[*a]).unwrap());
    let mut v = vec![false; 25];
    for &k in idx.iter().take(n) { v[k] = true; }
    v
}
fn mittel(pl: &Player, ix: &[usize]) -> Option<f32> { if pl.attrs.len() != 25 || ix.is_empty() { None } else { Some(ix.iter().map(|&i| pl.attrs[i]).sum::<f32>() / ix.len() as f32) } }
/// Injury resistance is not decoded in Player.bin: estimated from age, physical contact and stamina (profilseite.json robust).
pub fn robustheit(pl: &Player) -> Option<f32> {
    if pl.attrs.len() != 25 { return None; }
    let r = |k: &str| f("profilseite", &format!("robust.{k}"));
    Some((r(crate::id("basis")) + r(crate::id("koerper")) * (pl.attrs[14] - r(crate::id("basis"))) + r(crate::id("ausdauer")) * (pl.attrs[16] - r(crate::id("basis"))) - r("je_jahr") * (pl.age as f32 - r("alter_ab")).max(0.0)).clamp(1.0, 99.0))
}
/// Same position, similar strength (as we know it) and age (profilseite.json aehnliche), closest first.
pub fn aehnliche(c: &Career, p: usize) -> Vec<usize> {
    let pl = &c.world.players[p];
    let (ds, da, n) = (f("profilseite", "aehnliche.staerke"), f("profilseite", "aehnliche.alter") as i32, f("profilseite", "aehnliche.anzahl") as usize);
    let mitte = |i: usize| c.staerke_schluessel(i) as f32 / 2.0;
    let hier = mitte(p);
    let mut v: Vec<(f32, usize)> = c.world.players.iter().enumerate().filter(|(i, q)| *i != p && q.team != -2 && q.youth == 0 && q.pos == pl.pos && (q.age as i32 - pl.age as i32).abs() <= da)
        .map(|(i, q)| ((mitte(i) - hier).abs(), q, i)).filter(|x| x.0 <= ds).map(|(d, q, i)| (d + (q.age as f32 - pl.age as f32).abs(), i)).collect();
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
    v.into_iter().take(n).map(|x| x.1).collect()
}
/// Squad status: the role for own players with a character, else the rank by strength in his club.
fn kaderstatus(c: &Career, p: usize) -> String {
    let pl = &c.world.players[p];
    if pl.team == c.own as i32 && pl.ps.an { return crate::mensch::rolle_name(pl.ps.rolle).into(); }
    if pl.team >= 0 && c.zweite_mannschaft() == Some(pl.team as usize) { return tx("spp.kader.zweite").into(); }
    if pl.team != c.own as i32 && c.gehoert_uns(p) { return if pl.team >= 0 && c.world.koop_index(c.own, pl.team as usize).is_some() { tx("spp.kader.partner").into() } else { tx("spp.kader.verliehen").into() }; }
    if pl.team < 0 { return tx("spp.unbekannt").into(); }
    let mut sq = c.world.clubs[pl.team as usize].squad.clone();
    sq.sort_by(|a, b| c.world.players[*b].ovr.partial_cmp(&c.world.players[*a].ovr).unwrap());
    let r = sq.iter().position(|&x| x == p).unwrap_or(99);
    tx(if r < f("profilseite", "kader.stamm") as usize { "spp.kader.stamm" } else if r < f("profilseite", "kader.rotation") as usize { "spp.kader.rotation" } else { "spp.kader.ergaenzung" }).into()
}
/// News ticker: the latest headlines, one at a time.
fn ticker(ui: &mut Ui, c: &Career, r: Rect) {
    draw_rectangle(r.x, r.y, r.w, 1.0, Theme::linie());
    let wort = crate::inhalt::t("ui.wort.gross_ticker");
    ui.text_semi(wort, r.x, r.y + r.h / 2.0 + 6.0, 15.0, Theme::akzent());
    let x = r.x + ui.measure_semi(wort, 15.0) + 14.0;
    let n = c.feed.len().min(6);
    if n == 0 { return; }
    let k = (ui.time / 5.0) as usize % n;
    let z = format!("{} · {}", c.feed[k].head, c.feed[k].paper);
    let z = ui.fit(&z, 15.0, r.x + r.w - x);
    ui.text(&z, x, r.y + r.h / 2.0 + 6.0, 15.0, Theme::text());
}

/// How far the content moves to the right for the 3D figure (at most, at least: a window beside others or 16:10, Fabian
/// 29.12.: 2180x1376 showed none), and the width that must be left for it.
const FIGUR_B: (f32, f32) = (472.0, 220.0);
const FIGUR_REST: f32 = 1100.0;
/// His picture from head to hips (figur_lang) in widths of his column: height and width; it starts at the menu. He stands a
/// little right of the middle, for his arms reach further to the left (0.40 heights) than to the right (0.33,
/// `masse_im_profil` in figur.rs): to the right they end before the values, to the left at most an elbow is cut. What a
/// keeper stretches further fades out there.
const FIGUR_MASS: (f32, f32) = (1.55, 1.05);
/// Below him in his column, counted from the lower edge `h` of the window: where he ends, the line of number and age, the
/// first of the three lines of his body, the row "Edit details" and number (`oben`: there is one) and that of the photo.
struct Unten { figur: f32, nummer: f32, koerper: f32, details: f32, foto: f32 }
const NUMMER_G: f32 = 72.0;
const KOERPER_Z: f32 = 21.0;
fn figur_unten(h: f32, oben: bool) -> Unten {
    let foto = h - 48.0;
    let details = foto - if oben { 36.0 } else { 0.0 };
    let koerper = details - 20.0 - 2.0 * KOERPER_Z;
    let nummer = koerper - 28.0;
    Unten { figur: nummer - 0.75 * NUMMER_G - 8.0, nummer, koerper, details, foto }
}
impl Unten {
    /// Number, age and body right below him, who ends at `ende`.
    fn folgen(&mut self, ende: f32) {
        let hoch = (self.figur - ende).max(0.0);
        self.figur -= hoch; self.nummer -= hoch; self.koerper -= hoch;
    }
}
/// The width of his column with `platz` for all, None without room for him.
fn figur_spalte(platz: f32) -> Option<f32> { Some((platz - FIGUR_REST).min(FIGUR_B.0)).filter(|b| *b >= FIGUR_B.1) }
/// The player in 3D (`figuren`), picture, place and the width of his column: None without room for him and while a reward
/// moment covers the page (it may show the same player).
fn figur(ui: &Ui, c: &Career, p: usize, bis: f32) -> Option<(Texture2D, Rect, f32)> {
    let b = figur_spalte(cbreite())?;
    if !c.feiern.is_empty() { return None; }
    let mass = figur_lang(b * FIGUR_MASS.1, b * FIGUR_MASS.0, bis - KOPF_H);
    let r = Rect::new(leiste_breite(), KOPF_H, mass.0.x, mass.0.y);
    figuren(ui, c, &[(p, c.world.players[p].team, 0.0)], mass)?.pop().map(|t| (t, r, b))
}
/// The same in the place of the photo on a stage `k` times the usual height, where there is no room for his column.
pub(super) fn klein_mass(k: f32) -> (Vec2, f32) { let b = 190.0 * k; figur_lang(b * 1.254, b * 1.75, 214.0 * k) }
/// His number in FL27's Player.bin, which also names his face folder (face/real/<id>) and his photo (symbol/player/<id>.dds).
/// None without a record there: the demo world, a new player before the next write, a club added from another world.
fn fl27_nummer(w: &crate::world::World, p: usize) -> Option<u32> {
    let pl = &w.players[p];
    (pl.db && !(pl.team >= 0 && w.clubs[pl.team as usize].fremd)).then_some(pl.id)
}
pub(super) fn spielerprofil(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let sq = c.squad();
    let p = v.sel_player.filter(|&p| p < c.world.players.len()).unwrap_or(sq[0]);
    let mut pl = c.world.players[p].clone();
    (pl.apps, pl.goals, pl.assists) = pl.saison_zahlen(); // the page only shows them
    let own = c.gehoert_uns(p);
    // own players: the values he plays with now (form bonus on top of the base, Fabian 2.12.); the base stays for the marks
    let basis = pl.attrs.clone();
    if own && crate::world::form_zuschlag(&pl) != 0.0 && pl.attrs.len() == 25 { pl.attrs = crate::world::attrs_mit_zuschlag(&pl); }
    let im_kader = pl.team == c.own as i32;
    let ohne_werte = pl.attrs.len() != 25;
    let sicht = if own { 5 } else { c.sicht(p) };
    let kennt = bekannte_werte(c, p);
    let alle = kennt.iter().all(|x| *x) && pl.attrs.len() == 25;
    let unbek = tx("spp.unbekannt");
    // why values are missing: the world has none (demo world), or the scout does not know them yet
    let luecke = if ohne_werte { tx("spp.ohne_werte").to_string() } else { format!("{} {}", tx("spp.scout_fehlt"), tx("spp.sicht_ab")) };
    // an open league ranking on the statistics tab is modal: the page under it gets no mouse
    let (maus, klick) = (ui.mouse, ui.clicked);
    let stat_modal = v.tab == 5 && stat_fenster_offen(p);
    if stat_modal { ui.mouse = vec2(-1.0e4, -1.0e4); ui.clicked = false; }

    // ---- the stage: face, shirt, names, body, club, buttons, strength
    let hoch = (hoehe() * 0.252).clamp(196.0, 252.0);
    let k = hoch / 252.0;
    let (sx, sy) = (leiste_breite(), KOPF_H);
    let sr = Rect::new(sx, sy, breite() - sx, hoch);
    let farbe = spieler_farben(c, p).0;
    let details = im_kader && pl.youth == 0 && c.feature("spieler_details"); // roh
    let mut unten = figur_unten(hoehe(), details || im_kader && c.in_window().is_some());
    let figur = figur(ui, c, p, unten.figur);
    // in a narrow column he ends higher up (his legs end at the thighs): number and body follow him, the buttons stay
    if let Some((_, r, _)) = &figur { unten.folgen(r.y + r.h); }
    let figur_b = figur.as_ref().map_or(0.0, |f| f.2);
    if let Some((bild, r, _)) = &figur {
        spalte_setzen(figur_b);
        buehne_figur(sr, figur_b, hoehe(), farbe);
        figur_im(bild, *r, *r, 1.0);
    } else { buehne(sr, farbe); }
    ui.rahmen(sr);
    let fg = WHITE;
    let ringx = breite() - 138.0;
    crate::ui::clip_setzen(Some(sr));
    crate::ui::ring(ringx, sy + 126.0 * k, 166.0 * k, 2.5, 1.0, alpha(WHITE, 0.18));
    crate::ui::clip_setzen(None);
    // the photos are small (128 pixels): never wider than 184. Without one the shirt stands alone, larger
    let (fx, fy, fr) = (x0() + 104.0, sy + 126.0 * k, 90.0 * k);
    let (hemd, nr) = trikot_von(c, p);
    let (vor, nach) = namen_teilen(&pl);
    // in a narrow window in 3D here instead, from head to chest
    let klein = if figur.is_none() && figur_spalte(cbreite()).is_none() && c.feiern.is_empty() { figuren(ui, c, &[(p, pl.team, 0.0)], klein_mass(k)).and_then(|mut f| f.pop()) } else { None };
    if let Some(f) = &klein { let gr = klein_mass(k).0; figur_im(f, Rect::new(fx - 95.0 * k - (gr.x - 190.0 * k), sy + 3.0 * k, gr.x, gr.y), sr, 1.0); }
    let hat_foto = klein.is_some() || figur.is_none() && ui.portraet(Rect::new(fx - 96.0, sy + 8.0 * k, 192.0, 206.0 * k), pl.id);
    let tr = if hat_foto { Rect::new(x0() + 206.0, sy + 124.0 * k, 88.0, 90.0 * k) } else { Rect::new(x0() + 14.0, sy + 26.0 * k, 190.0, 190.0 * k) };
    if figur.is_none() { crate::ui::trikot_buehne(ui, tr, &hemd, nr, c.trikot_eigen(pl.id).unwrap_or(&nach)); }
    // beside the 3D figure the buttons of the shirt and the photo stand in two rows below him, on the page's ground
    let knopf_links = |ui: &mut Ui, r: Rect, t: &str| if figur.is_some() { ui.button(r, t, false) } else { ui.button_buehne(r, t, false) };
    let (ux, ub) = (sx + 24.0, figur_b - 34.0);
    // shirt name, number and boots for FL27 (spielerdetails.rs)
    if details {
        let r = if figur.is_some() { Rect::new(ux, unten.details, (ub - 76.0).min(200.0), 30.0) } else { Rect::new(x0() + 202.0, sy + 84.0 * k, 108.0, 30.0 * k) };
        if knopf_links(ui, r, crate::inhalt::t("ui.details.knopf")) { v.modal = Modal::Details(p); }
    }
    // the shirt number changes right here, only while a window is open (Fabian 24.11.); taken numbers are skipped
    if pl.team == c.own as i32 && c.in_window().is_some() {
        for (i, (t, d)) in [("−", -1), ("+", 1)].into_iter().enumerate() {
            let r = if figur.is_some() { Rect::new(ux + if details { (ub - 76.0).min(200.0) + 6.0 } else { 0.0 } + i as f32 * 36.0, unten.details, 34.0, 30.0) } else { Rect::new(tr.x + tr.w / 2.0 - 32.0 + i as f32 * 34.0, tr.y + tr.h + 4.0, 30.0, 22.0) };
            if knopf_links(ui, r, t) { if let Err(e) = c.rueckennummer(p, d) { v.toast(&e, false); } }
        }
    }
    let fr = Rect::new(fx - fr, fy - fr, fr * 2.0, fr * 2.0);
    // an academy graduate's AI photo (kifoto.rs): paint a new one; one promoted before the feature can ask for his first
    // (home-grown, or one of CalcioM's own made-up players: older careers did not note the home-grown ones)
    let eigen = pl.youth == 0 && (c.world.eigen.contains_key(&pl.id) || c.world.gesichter.contains_key(&pl.id)) && crate::kifoto::werkzeug().is_some();
    // a free photo from the web (spielerfotos.rs): its credit on the picture, whole under the mouse, a click opens its page;
    // it is never painted over
    let frei = crate::spielerfotos::nachweis(c, pl.id);
    let malbar = frei.is_none() && !crate::eigenfoto::hat(c, pl.id) && pl.team == c.own as i32 && (crate::kifoto::hat_foto(c, pl.id) || eigen);
    // the photo's buttons below it; above the shirt when that stands alone and has its number buttons there
    let oben = figur.is_none() && !hat_foto && pl.team == c.own as i32 && c.in_window().is_some();
    let zeile = if figur.is_some() { Rect::new(ux, unten.foto, ub.min(300.0), 30.0) } else { Rect::new(x0() + 4.0, sy + if oben { 1.0 } else { 219.0 * k }, 200.0, if oben { 25.0 * k } else { 30.0 * k }) };
    // before the credit, whose click takes the whole picture
    foto_knoepfe(ui, v, c, p, zeile, malbar, figur.is_none());
    if let (Some((text, seite)), None) = (&frei, figur.as_ref().map(|f| &f.0).or(klein.as_ref())) {
        ui.nachweise.borrow_mut().push((fr, text.clone()));
        if ui.info(fr) { *ui.tooltip.borrow_mut() = Some(text.clone()); }
        if ui.hit(fr) && seite.starts_with("https://commons.wikimedia.org/") { crate::update::oeffnen(seite); } // roh
    }
    if malbar {
        let warte = c.ki_fotos.contains(&pl.id);
        if knopf_links(ui, Rect::new(zeile.x + (zeile.w + 4.0) / 2.0, zeile.y, (zeile.w - 4.0) / 2.0, zeile.h), crate::inhalt::t(if warte { "ui.kifoto.wird_gemalt" } else { "ui.kifoto.neues_foto" })) && !warte { crate::kifoto::neu_malen(c, pl.id); }
    }
    let tx0 = x0() + if figur.is_some() { 4.0 } else { 318.0 };
    let platz = ringx - 150.0 - tx0;
    let (g1, g2) = (34.0 * k, 80.0 * k);
    let vb = if vor.is_empty() { 0.0 } else { ui.measure_title(&vor, g1) + 14.0 };
    let e = (platz / (vb + ui.measure_kursiv(&nach, g2)).max(1.0)).min(1.0);
    ui.title(&vor, tx0, sy + 102.0 * k, g1 * e, fg);
    ui.kursiv(&nach, tx0 + vb * e, sy + 102.0 * k, g2 * e, fg);
    let kp = pl.profil.koerper;
    let koerper = if kp[0] > 0 { crate::tf!("ui.seiten.cm_kg", kp[0], kp[1], tx(if kp[2] == 1 { "spp.fuss.links" } else { "spp.fuss.rechts" })) } else { crate::tf!("ui.seiten.groesse_gewicht_fuss", unbek) };
    // number and age below him, then his body, a line each
    if figur.is_some() {
        let mut x = ux;
        if nr > 0 { let t = nr.to_string(); ui.title(&t, x, unten.nummer, NUMMER_G, Theme::text()); x += ui.measure_title(&t, NUMMER_G) + 20.0; }
        ui.text(crate::inhalt::t("ui.vgl.alter"), x, unten.nummer - 34.0, 14.0, Theme::text2());
        ui.title(&pl.age.to_string(), x, unten.nummer - 4.0, 28.0, Theme::text());
        let werte = if kp[0] > 0 { koerper.split(" · ").collect() } else { vec![unbek; 3] }; // roh
        for (i, (t, w)) in ["spp.d.groesse", "spp.d.gewicht", "spp.d.fuss"].iter().zip(werte).enumerate() { // roh
            let (y, wb) = (unten.koerper + i as f32 * KOERPER_Z, ui.measure_semi(w, 15.0));
            let b = ub.min(300.0);
            ui.text(&ui.fit(tx(t), 15.0, b - wb - 8.0), ux, y, 15.0, Theme::text2());
            ui.text_semi(w, ux + b - wb, y, 15.0, Theme::text());
        }
    }
    let clubname = if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else if pl.team == -1 { crate::inhalt::t("ui.wort.vereinslos").into() } else { c.ruhestand_kurz(p) };
    // position in its line's colour, number, crest and club, age and body
    let iy = sy + 134.0 * k;
    let pt = pos_de(&pl.pos);
    let pb = ui.measure_semi(pt, 15.0) + 14.0;
    rrect(tx0, iy - 16.0, pb, 21.0, 4.0, lesbar(Theme::teil(&pl.pos), WHITE, 3.0));
    ui.text_semi(pt, tx0 + 7.0, iy, 15.0, fg);
    let mut ix = tx0 + pb + 10.0;
    if nr > 0 && figur.is_none() { let t = crate::tf!("liga.nummer", pl.no); ui.text_semi(&t, ix, iy, 17.0, fg); ix += ui.measure_semi(&t, 17.0) + 14.0; }
    if pl.team >= 0 { let cl = &c.world.clubs[pl.team as usize]; buehnen_wappen(ui, ix + 11.0, iy - 6.0, 12.0, cl, farbe); ix += 30.0; }
    let zeile = if figur.is_some() { clubname } else { format!("{clubname} · {}", crate::tf!("as.ent.talent", pl.age, koerper)) }; // roh
    ui.text(&ui.fit(&zeile, 17.0, tx0 + platz - ix), ix, iy, 17.0, fg);
    // nationality, caps and standing with the national coach (nationalteams.rs)
    let land = crate::nationen::name_anzeige(&c.world, pl.nat);
    let nat = if land.is_empty() { String::new() } else if let Some(st) = c.world.nat_status(p) { crate::tf!(&format!("ui.nt.status.{st}"), land, pl.profil.laenderspiele, pl.profil.nat_tore) } else { land };
    let iy = iy + 24.0 * k;
    let blass = alpha(fg, 0.88);
    // his FL27 number small behind it, for face folders; a click copies it
    let nummer = fl27_nummer(&c.world, p).map(|id| (id.to_string(), format!("ID {id}"))); // roh
    let nb = nummer.as_ref().map_or(0.0, |n| ui.measure(&n.1, 13.0) + 14.0);
    let nat = ui.fit(&nat, 15.0, platz - nb);
    ui.text(&nat, tx0, iy, 15.0, blass);
    if let Some((id, t)) = nummer {
        let x = if nat.is_empty() { tx0 } else { tx0 + ui.measure(&nat, 15.0) + 14.0 };
        let r = Rect::new(x - 4.0, iy - 14.0, nb - 6.0, 19.0);
        let hell = ui.hover(r);
        ui.text(&t, x, iy, 13.0, alpha(fg, if hell { 1.0 } else { 0.65 }));
        if ui.hit(r) { macroquad::miniquad::window::clipboard_set(&id); v.toast(&crate::tf!("ui.spp.id_kopiert", id), true); }
    }
    // buttons (own: talk, watch, transfer list, club; foreign: club, watch, scout, offer, three ways to sound out; former
    // players: a comeback), as wide as their text; a second row when they do not fit. What there is to say stands behind
    let breit: f32 = [tx("spp.k.gespraech"), tx("spp.k.beobachten"), tx("spp.k.liste_angebote"), tx("spp.k.liste_mindest"), tx("spp.k.zum_verein"), crate::inhalt::t("ui.spp.mehr_aktionen")].iter().map(|t| ui.measure_semi(t, 17.6) + 40.0).sum::<f32>()
        // the "not for sale" button below takes room too (mysteini 26.12.: the German row broke into two)
        + if own && im_kader && pl.leihe.is_none() { ui.measure_semi(tx("spp.k.unverkaeuflich"), 17.6) + 40.0 } else { 0.0 };
    let jung = im_kader && pl.youth > 0; // one button more: small ones, room for two rows
    let eng = pl.team != c.own as i32 && pl.team >= 0 || k < 0.9 || jung;
    // one row for own players: a little smaller when a language needs it
    let (kh, mut kx, mut ky) = (if eng { 32.0 } else { (44.0 * (platz - 48.0) / (breit - 40.0)).clamp(32.0, 44.0) }, tx0, sy + if eng { 172.0 } else { 184.0 } * k);
    let rechts = tx0 + platz;
    // set before a button that is switched off: the reason for the mouse text
    let zu = std::cell::Cell::new(None::<String>);
    let mut knopf = |ui: &mut Ui, text: &str, hell: bool| -> bool {
        let g = kh * 0.4;
        let b = ui.measure_semi(text, g) + kh * 0.72;
        if kx + b > rechts && kx > tx0 { kx = tx0; ky += kh + 6.0; }
        let r = Rect::new(kx, ky, b, kh);
        kx += b + 8.0;
        if let Some(g) = zu.take() { ui.button_buehne_zu(r, text); if ui.info(r) { *ui.tooltip.borrow_mut() = Some(g); } return false; }
        ui.button_buehne(r, text, hell)
    };
    let mut hinweis = String::new();
    if own && knopf(ui, tx("spp.k.gespraech"), true) {
        let thema = if pl.last.last().map_or(false, |&r| r >= 7.75) { crate::id("lob") } else if pl.last.last().map_or(false, |&r| r < 5.75) { crate::id("kritik") } else if pl.benched >= 3 { crate::id("spielzeit") } else if c.monate_rest(p) <= 8.0 { crate::id("zukunft") } else if pl.form < 0.0 { crate::id("form") } else { crate::id("rolle") };
        let n = c.inbox.len();
        c.anliegen(p, thema, true);
        if c.inbox.len() > n { v.sel_msg = Some(c.inbox[0].id); v.go(Page::Posteingang); return; } else { v.toast(crate::inhalt::t("ui.seiten.ihr_habt_ueber_dieses_thema"), false); }
    }
    if jung && knopf(ui, crate::inhalt::t("ui.pages.zu_den_profis"), true) { akademie::hochziehen(v, c, p); }
    let gemerkt = c.merkliste.contains(&p);
    if knopf(ui, tx(if gemerkt { "spp.k.beobachtet" } else { "spp.k.beobachten" }), gemerkt) { if gemerkt { c.merkliste.retain(|&x| x != p); } else { c.merkliste.push(p); v.toast(crate::inhalt::t("ui.seiten.auf_die_merkliste_gesetzt"), true); } }
    if own && im_kader && pl.leihe.is_none() {
        // not for sale (mysteini 26.12.): no club makes an offer for him
        let u = c.unverkaeuflich.contains(&pl.id);
        if knopf(ui, tx(if u { "spp.k.verkaeuflich" } else { "spp.k.unverkaeuflich" }), u) {
            if u { c.unverkaeuflich.retain(|&x| x != pl.id); } else { c.unverkaeuflich.push(pl.id); c.world.players[p].listed = false; c.world.players[p].profil.mindestpreis = 0.0; v.toast(&crate::tf!("ui.transfer.gesperrt.unverkaeuflich", pl.name.clone()), true); }
        }
    }
    if own {
        if !im_kader {
            // the overview has it in its notes
            if let Some(le) = pl.leihe.as_ref().filter(|_| v.tab != 0) { hinweis = crate::tf!("ui.seiten.verliehen_bis", le.rueckkehr()); }
        } else if pl.listed {
            if knopf(ui, tx("spp.k.von_liste"), true) { c.world.players[p].listed = false; c.world.players[p].profil.mindestpreis = 0.0; }
            if pl.profil.mindestpreis > 0.0 { hinweis = crate::tf!("tf.liste.modus.preis", money(pl.profil.mindestpreis)); }
        } else if let Some(g) = c.verkauf_gesperrt(p) { hinweis = g; }
        else {
            if knopf(ui, tx("spp.k.liste_angebote"), false) { c.world.players[p].listed = true; c.world.players[p].profil.mindestpreis = 0.0; v.toast(crate::inhalt::t("ui.seiten.auf_der_transferliste_du_pruefst"), true); }
            if knopf(ui, tx("spp.k.liste_mindest"), false) { c.world.players[p].listed = true; c.world.players[p].profil.mindestpreis = round_money(pl.value); v.toast(&crate::tf!("ui.seiten.auf_der_transferliste_angebote_unter", money(round_money(pl.value))), true); }
        }
    } else if pl.team != -2 {
        // Konzept Scouting 3.2: "Scouten" starts a watch assignment with a free scout; once a report exists the button
        // asks another scout for a second opinion
        let (laeuft, zweite) = beobachtet(c, p);
        let label = if laeuft { crate::inhalt::t("ui.auftrag.laeuft") } else if zweite { crate::inhalt::t("ui.auftrag.art.zweite") } else { tx("spp.k.scouten") };
        if knopf(ui, label, laeuft) && !laeuft { beobachten(v, c, p); }
        zu.set(c.schon_vergeben(p));
        let vergeben = c.fester_wechsel(p).is_some();
        if knopf(ui, if vergeben { crate::inhalt::t("ui.auftrag.grund.vergeben") } else { tx("spp.k.angebot") }, true) { anfrage_oeffnen(v, c, p, false); return; }
        // sounding out before the offer (sondierung.rs); what is known so far behind the buttons
        if pl.team >= 0 {
            let mut r = None;
            for (k, key) in ["sd.anfragen", "sd.sprechen", "sd.interesse"].iter().enumerate() { // roh
                if knopf(ui, crate::inhalt::t(key), false) { r = Some(match k { 0 => c.sondierung_verein(p), 1 => c.sondierung_spieler(p), _ => c.sondierung_interesse(p) }); }
            }
            if let Some(r) = r { match r { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) } }
            if let Some(st) = c.sond_status(p) { hinweis = st; }
        }
    } else {
        // after the career (ruhestand.rs): last club and what he does today; in the first seasons a comeback for a lot of money
        hinweis = c.ruhestand_zeile(p);
        match c.comeback_grund(p) {
            None => {
                let (handgeld, _) = c.comeback_preis(p);
                if knopf(ui, &crate::tf!("ru.cb.knopf", money(handgeld)), true) { match c.comeback(p) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) } }
            }
            Some(g) => { if c.saisons_weg(p).is_some_and(|w| w <= crate::regeln::f("ruhestand", "comeback.bis_saisons") as u32 + 1) { hinweis = format!("{hinweis} · {g}"); } } // roh
        }
    }
    if pl.team >= 0 && knopf(ui, tx("spp.k.zum_verein"), false) { v.verein_oeffnen(c, pl.team as usize, 0); return; }
    if knopf(ui, crate::inhalt::t("ui.spp.mehr_aktionen"), false) { v.modal = Modal::Aktionen(p); }
    if !hinweis.is_empty() {
        // behind the last button when there is room, else as a line below
        let (hx, hy) = if ky + kh + 18.0 > sy + hoch || rechts - kx > ui.measure(&hinweis, 14.0) { (kx + 6.0, ky + kh / 2.0 + 5.0) } else { (tx0, ky + kh + 15.0) };
        ui.text_passend(&hinweis, hx, hy, 14.0, rechts - hx, 1, fg);
    }

    // ---- boxes: strength, role, squad status, market value, wage
    let (lo, hi) = c.anzeige_range(p);
    // his role under the one name it has everywhere (typ_name); FL27's own word for the style only in the mouse text
    let rolle_jetzt = bekannte_rolle(c, p);
    let rolle_slot = c.rollen_slot(p);
    // on another position than his own the box says for which
    let rolle_titel = if rolle_slot == pl.pos { crate::inhalt::t("ui.rolle.titel").to_string() } else { format!("{} · {}", crate::inhalt::t("ui.rolle.titel"), pos_de(&rolle_slot)) }; // roh
    let rolle_name = rolle_jetzt.map_or(unbek, typ_name).to_string();
    let (marktwert, lohn) = (c.wert_text(p), c.lohn_text(p));
    let staerke = c.staerke_text(p);
    // "Contract until" needs a year, without a club it is only "Contract"
    let vertrag = (if pl.team < 0 { crate::inhalt::t("ui.vh.abschnitt.vertrag") } else { tx("spp.d.vertrag") }, c.vertrag_text(p));
    let kaesten = [(tx("spp.staerke"), staerke), (rolle_titel.as_str(), rolle_name), (tx("spp.kaderstatus"), kaderstatus(c, p)),
        (tx("spp.marktwert"), marktwert.clone()), (tx("spp.gehalt"), if pl.team < 0 || crate::world::geldanzeige().woche { lohn.clone() } else { tx("spp.pro_jahr").replace("%1", &lohn) }),
        (vertrag.0, vertrag.1.clone()),
        (tx("spp.saison"), format!("{} {} · {} {}", tx("spp.k.tore"), pl.goals, tx("spp.k.spiele"), pl.apps))]; // roh
    // the overall in a ring on the stage; below it what another position costs him, else his base when today moves it
    let (rr, ry) = (72.0 * k, sy + 104.0 * k);
    let wert = (lo + hi) / 2.0;
    crate::ui::ring(ringx, ry, rr, 7.0, 1.0, alpha(WHITE, 0.25));
    crate::ui::ring(ringx, ry, rr, 7.0, (wert / 99.0).clamp(0.02, 1.0), WHITE);
    let zahl = &kaesten[0].1;
    let zg = if zahl.chars().count() > 3 { 38.0 } else { 68.0 } * k;
    ui.title_center(zahl, ringx, ry + zg * 0.3, zg, WHITE);
    ui.text_center(kaesten[0].0, ringx, ry + 44.0 * k, 14.0, WHITE);
    gesamt_tipp(ui, c, p, Rect::new(ringx - rr, ry - rr, 2.0 * rr, 2.0 * rr));
    let g = (sicht >= 4).then(|| c.gesamt(p));
    let unter: Vec<String> = g.iter().flat_map(|g| g.platz_text().or_else(|| (g.wert != g.basis).then(|| crate::tf!("ui.gesamt.basis", format!("{:.0}", g.basis)))).into_iter().chain(crate::wertung::spiel_hinweis(&c.world.players[p], &g.slot, 0.0))).collect();
    if !unter.is_empty() { ui.text_center(&unter.join(" · "), ringx, sy + 202.0 * k, 15.0, WHITE); }
    // how fresh and how well known the data is
    let stand = if own { tx("spp.stand_aktuell").to_string() } else { tx("spp.stand").replace("%1", &date::long(c.world.season, c.world.day)).replace("%2", &format!("{:.0}", c.know_of(p) * 100.0)) };
    ui.text_center(&ui.fit(&stand, 13.0, 260.0), ringx, sy + 224.0 * k, 13.0, blass);

    // ---- facts in one line
    let fy = sy + hoch + 18.0;
    let kw = (cbreite() + 4.0) / 6.0;
    // his role is chosen here too, from the list of the line-up card: the role box is the field
    let (rollen, felder) = if rolle_waehlbar(c, p) {
        let (ids, akt, items) = rollen_wahl(c, p, &rolle_slot, &pl, &|t| c.gesamt_auf(p, &rolle_slot, Some(t)).wert);
        let sel = ids.iter().position(|x| *x == akt).unwrap_or(0);
        (ids, vec![Auswahl { r: Rect::new(x0() + 4.0, fy, kw - 8.0, 50.0), titel: String::new(), items, sel }])
    } else { (vec![], vec![]) };
    if let Some((_, i)) = auswahl_vorher(ui, v, &felder) { c.rolle_waehlen(p, &rolle_slot, rollen[i].strip_prefix("typ:").and_then(|t| t.parse().ok())); } // roh
    for (i, (t, w)) in kaesten.iter().enumerate().skip(1) {
        let r = Rect::new(x0() + 4.0 + (i - 1) as f32 * kw, fy, kw - 8.0, 50.0);
        ui.rahmen(r);
        draw_rectangle(r.x, r.y, 1.0, r.h, Theme::linie());
        ui.text(t, r.x + 14.0, r.y + 15.0, 14.0, Theme::text2());
        if i == 1 && !felder.is_empty() {
            let b = r.w - 48.0 - ui.measure(t, 14.0);
            ui.text_right(&ui.fit(crate::inhalt::t("ui.rolle.waehlen"), 13.0, b), r.x + r.w - 22.0, r.y + 15.0, 13.0, Theme::akzent());
            let (ax, ay) = (r.x + r.w - 12.0, r.y + 10.0);
            draw_triangle(vec2(ax - 5.0, ay - 3.0), vec2(ax + 5.0, ay - 3.0), vec2(ax, ay + 3.0), Theme::akzent());
        }
        let mut wx = r.x + 14.0;
        if let (1, Some(t)) = (i, rolle_jetzt) {
            rollen_icon(typ_symbol(t), wx + 9.0, r.y + 36.0, lesbar(Theme::teil(&pl.pos), Theme::grund(), 4.0));
            wx += 26.0;
            if ui.info(r) { *ui.tooltip.borrow_mut() = Some(format!("{}\n{}", if felder.is_empty() { typ_text(t).to_string() } else { mit_modulhinweis(crate::inhalt::t("ui.rolle.waehlen_tipp")) }, crate::tf!("ui.rolle.stil_fl27", stil_name(pl.style)))); }
        }
        let g = (22.0 * (r.x + r.w - 4.0 - wx) / ui.measure_title(w, 22.0).max(1.0)).clamp(14.0, 22.0);
        ui.title(w, wx, r.y + 43.0, g, Theme::text());
    }

    let cy = fy + 66.0;
    let ch = hoehe() - cy - 46.0;
    ticker(ui, c, Rect::new(x0() + 4.0, hoehe() - 36.0, cbreite(), 32.0));
    match v.tab {
        0 => {
            let oben = hinweis_leiste(ui, v, c, p, cy);
            let (cy, ch) = (cy + oben, ch - oben);
            let w = cbreite();
            let dw = (w * 0.285).clamp(318.0, 430.0);
            let (aw, luft) = (230.0, 28.0);
            let titel = |ui: &Ui, t: &str, x: f32| ui.title(t, x, cy + 22.0, 21.0, Theme::text());
            // beside the 3D figure the positions lie below the abilities, unless the window is too low for that
            const POS_H: f32 = 190.0;
            let quer = figur.is_some() && ch >= 490.0;
            // the card of his role below positions and abilities; in a low window it stands with the other roles on the right
            let voll = ch;
            let kb = w - dw - luft;
            let rolle = rolle_jetzt.filter(|_| vg_an(c)).map(|t| (t, rollenkarte_breit(ui, c, p, &pl, &rolle_slot, t, kb, None))).filter(|x| ch - x.1 - 14.0 >= if quer { 490.0 } else { 300.0 });
            let ch = rolle.map_or(ch, |x| ch - x.1 - 14.0);
            if let Some((t, h)) = rolle { rollenkarte_breit(ui, c, p, &pl, &rolle_slot, t, kb, Some((x0() + 4.0, cy + voll - h))); }
            // positions: small pitch and suitability per position
            let a = if quer { Rect::new(x0() + 4.0, cy + ch - POS_H, aw, POS_H) } else { Rect::new(x0() + 4.0, cy, aw, ch) };
            ui.rahmen(Rect::new(a.x, a.y, if quer { kb } else { a.w } + 14.0, a.h));
            ui.title(tx("spp.positionen"), a.x, a.y + 22.0, 21.0, Theme::text());
            let pf = Rect::new(a.x, a.y + 36.0, a.w, if quer { 124.0 } else { (ch * 0.32).clamp(110.0, 176.0) });
            let haupt = crate::pesdb::POS.iter().position(|x| *x == pl.pos).unwrap_or(12);
            let stufe = |k: usize| if k == haupt { 3 } else if sicht >= 2 { pl.pp.get(k).copied().unwrap_or(0) } else { 0 };
            positionsfeld(ui, pf, &stufe);
            let ly = pf.y + pf.h + 20.0;
            let legende = [(tx("spp.legende.haupt"), Theme::akzent()), (tx("spp.legende.voll"), Theme::gut()), (tx("spp.legende.halb"), Theme::achtung())];
            let lb: f32 = legende.iter().map(|x| ui.measure(x.0, 13.0) + 14.0).sum();
            let (lg, lb) = if lb > a.w - 12.0 { (11.0, lb * 11.0 / 13.0) } else { (13.0, lb) };
            let mut x = a.x;
            for (t, col) in legende {
                draw_circle(x + 5.0, ly - 4.0, 5.0, col);
                ui.text(t, x + 13.0, ly, lg, Theme::text2());
                x += ui.measure(t, lg) + 14.0 + (a.w - lb) / 2.0;
            }
            let mut ps: Vec<usize> = (0..13).filter(|&k| stufe(k) > 0).collect();
            let eig: Vec<f32> = (0..13).map(|k| if alle || own { c.gesamt_auf(p, crate::pesdb::POS[k], None).wert } else { -pos_penalty(&pl, crate::pesdb::POS[k]) }).collect();
            ps.sort_by(|x, y| eig[*y].total_cmp(&eig[*x]));
            // the list below the pitch, or beside it
            let (lx, lw, ly) = if quer { (a.x + a.w + luft, kb - a.w - luft, a.y - 8.0) } else { (a.x, a.w, ly) };
            let zh = ((a.y + a.h - ly - 34.0) / 6.0).clamp(20.0, 33.0);
            ui.text(tx("spp.eignung"), lx, ly + 24.0, 13.0, Theme::text2());
            for (j, &k) in ps.iter().take(6).enumerate() {
                let y = ly + 32.0 + j as f32 * zh;
                draw_rectangle(lx, y, lw, 1.0, Theme::linie());
                let my = y + zh / 2.0;
                ui.text_semi(pos_de(crate::pesdb::POS[k]), lx, my + 5.0, 14.0, lesbar(Theme::teil(crate::pesdb::POS[k]), Theme::grund(), 4.5));
                if alle || own {
                    ui.sterne(lx + 56.0, my, profil_sterne(eig[k]), 7.0);
                    ui.title_right(&format!("{:.0}", eig[k]), lx + lw, my + 7.0, 20.0, Theme::wert(eig[k]));
                } else { ui.text_right(unbek, lx + lw, my + 5.0, 14.0, Theme::gedaempft()); }
            }
            // abilities by group in three columns, the group's mean beside its name
            let links = if quer { 0.0 } else { aw + luft };
            let ch = if quer { ch - POS_H - 14.0 } else { ch };
            let bx = a.x + links;
            let sb = (w - links - dw - 3.0 * luft) / 3.0;
            if pl.attrs.len() != 25 || sicht < 2 { titel(ui, tx("spp.attribute"), bx); ui.paragraph(&luecke, bx, cy + 60.0, 16.0, sb * 3.0, Theme::text2()); }
            else {
                let gr = gruppen();
                let zh = ((ch - 3.0 * 46.0) / 9.0).clamp(17.0, 31.0);
                let kz = (zh * 1.45).clamp(28.0, 46.0);
                let mut spalte = [cy; 3];
                for (gi, (id, ix, _)) in gr.iter().enumerate() {
                    let s = [0, 0, 1, 1, 1, 2, 2][gi.min(6)];
                    let x = bx + s as f32 * (sb + luft);
                    let y = spalte[s] + 22.0;
                    ui.rahmen(Rect::new(x, spalte[s], sb + 14.0, ch));
                    ui.title(tx(&format!("spp.gruppe.{id}")), x, y, 20.0, Theme::text());
                    if ix.iter().all(|&k| kennt[k]) { let m = mittel(&pl, ix).unwrap_or(0.0); ui.title_right(&format!("{m:.0}"), x + sb, y, 22.0, Theme::wert(m)); }
                    draw_rectangle(x, y + 8.0, sb, 1.5, Theme::linie());
                    let mut yy = y + 8.0 + zh * 0.5;
                    // a narrow column has no room for the bar
                    let bb = if sb >= 205.0 { 42.0 } else { 0.0 };
                    for &k in ix {
                        let y = yy + 5.0;
                        ui.text(&ui.fit(crate::pesdb::attr_de_t()[k], 15.0, sb - 46.0 - if bb > 0.0 { bb + 8.0 } else { 0.0 }), x, y, 15.0, Theme::text());
                        if kennt[k] {
                            if bb > 0.0 { ui.bar(x + sb - 46.0 - bb, y - 7.0, bb, 5.0, pl.attrs[k] / 99.0, if crate::ui::wert_stufe(pl.attrs[k]) == 0 { Theme::text2() } else { Theme::wert(pl.attrs[k]) }); }
                            ui.wert_rechts(pl.attrs[k], x + sb, y, 16.0);
                            // changed by the form: a small arrow, the base on hover
                            let d = pl.attrs[k].round() - basis.get(k).copied().unwrap_or(pl.attrs[k]).round();
                            if d != 0.0 {
                                let (fc, ax, r) = (if d > 0.0 { Theme::gut() } else { Theme::problem() }, x + sb - 33.0, if d > 0.0 { -2.0 } else { 2.0 });
                                draw_line(ax - 4.0, y - 5.0 - r, ax, y - 5.0 + r, 1.6, fc); draw_line(ax, y - 5.0 + r, ax + 4.0, y - 5.0 - r, 1.6, fc);
                                if ui.info(Rect::new(x, y - 14.0, sb, 18.0)) { *ui.tooltip.borrow_mut() = Some(crate::tf!("ui.wellen.basis_tip", format!("{:.0}", basis[k]), format!("{d:+.0}").replace('-', "−"))); }
                            }
                        } else { ui.text_right(&crate::scouting::spanne_text(c.wert_spanne(p, k)), x + sb, y, 15.0, Theme::gedaempft()); }
                        yy += zh;
                    }
                    spalte[s] = yy - zh * 0.5 + kz - 30.0;
                }
            }
            // player DNA: spider of the groups with their values, five bars, strengths and weaknesses
            let ch = voll;
            let d = Rect::new(x0() + 4.0 + w - dw, cy, dw, ch);
            ui.rahmen(Rect::new(d.x, d.y, d.w + 12.0, d.h));
            titel(ui, tx("spp.dna"), d.x);
            // from the radar to the comparison (Fabian 23.11.): this player in the first column
            if ui.button(Rect::new(d.x + d.w - 120.0, d.y, 120.0, 28.0), crate::inhalt::t("ui.vgl.vergleichen"), false) { v.vergleich[0] = Some(p); v.go(Page::Vergleich); }
            if !alle { ui.paragraph(&luecke, d.x, d.y + 60.0, 16.0, d.w, Theme::text2()); }
            else {
                let bw = 122.0;
                let sm = (d.w - bw) / 2.0;
                let rad = (sm - 70.0).clamp(42.0, 76.0).min(ch * 0.14);
                let my = d.y + 74.0 + rad;
                spinne(ui, &pl, d.x + sm, my, rad, true);
                // DNA: 5 bars of 10 cells (means of related values)
                let tw = pl.pos == crate::id("GK");
                let mut dna: Vec<(String, Vec<usize>)> = pw(if tw { "dna_torwart" } else { "dna_feld" }).as_array().unwrap().iter().chain(pw("dna").as_array().unwrap().iter()).map(|x| (x["id"].as_str().unwrap().to_string(), indizes(&x["werte"]))).collect();
                dna.truncate(5);
                let dh = ((rad * 2.0 + 60.0) / 5.0).min(39.0);
                for (j, (id, ix)) in dna.iter().enumerate() {
                    let (x, y) = (d.x + d.w - bw, my - dh * 2.5 + 14.0 + j as f32 * dh);
                    let w = mittel(&pl, ix).unwrap_or(40.0);
                    ui.text(&ui.fit(tx(&format!("spp.dna.{id}")), 14.0, bw), x, y, 14.0, Theme::text());
                    for z in 0..10 { draw_rectangle(x + z as f32 * 12.2, y + 5.0, 10.0, 8.0, if z < (w / 10.0).round() as usize { if crate::ui::wert_stufe(w) == 0 { Theme::text2() } else { Theme::wert(w) } } else { Theme::ueberlagerung() }); }
                }
                // strengths and weaknesses: three highest and lowest of the values that count for his position
                // positionsrollen.toml: strengths from everything that counts for his role group, weaknesses only from kern and rolle
                let rg = crate::scoutbericht::gruppe(&pl.pos);
                let mut zaehlen: Vec<usize> = (0..25).filter(|&k| crate::scoutbericht::wichtig(rg, k) >= 1).collect();
                zaehlen.sort_by(|x, y| pl.attrs[*y].partial_cmp(&pl.attrs[*x]).unwrap());
                let mut schwach: Vec<usize> = (0..25).filter(|&k| crate::scoutbericht::wichtig(rg, k) >= 2).collect();
                schwach.sort_by(|x, y| pl.attrs[*x].partial_cmp(&pl.attrs[*y]).unwrap());
                let n3 = f("profilseite", "staerken_anzahl") as usize;
                let y0 = my + rad + 50.0;
                draw_rectangle(d.x, y0, d.w, 1.0, Theme::linie());
                ui.text(tx("spp.staerken_schwaechen"), d.x, y0 + 21.0, 14.0, Theme::text2());
                let halb = d.w / 2.0;
                let stark: Vec<usize> = zaehlen.into_iter().take(n3).collect();
                let schwach: Vec<usize> = schwach.into_iter().take(n3).filter(|k| !stark.contains(k)).collect();
                for (s, (liste, zeichen, farbe)) in [(&stark, "+", Theme::gut()), (&schwach, "−", Theme::problem())].into_iter().enumerate() {
                    for (j, &k) in liste.iter().enumerate() {
                        let (x, y) = (d.x + s as f32 * halb, y0 + 44.0 + j as f32 * 23.0);
                        ui.text_semi(zeichen, x, y, 16.0, farbe);
                        ui.text(&ui.fit(&format!("{} {:.0}", crate::pesdb::attr_de_t()[k], pl.attrs[k]), 15.0, halb - 24.0), x + 17.0, y, 15.0, Theme::text()); // roh
                    }
                }
                // player comparison by CalcioM (feature): player types and ability groups below, scrolls when it does not fit
                if vg_an(c) {
                    let y = y0 + 52.0 + n3 as f32 * 23.0;
                    let ra = Rect::new(d.x, y, d.w + 12.0, (d.y + d.h - y).max(40.0));
                    let s = bereich(ui, v, ra);
                    let ende = vg_profil(ui, v, c, p, &pl, &kennt, rolle_jetzt.map(|t| (rolle_slot.as_str(), t)), rolle.is_none(), d.x, y + 16.0 - s, d.w - 4.0);
                    bereich_ende(ra, s, ende);
                }
            }
        }
        1 => {
            // details and character
            let (l, r) = (Rect::new(x0() + 4.0, cy, cbreite() * 0.5 - 6.0, ch), Rect::new(x0() + cbreite() * 0.5 + 10.0, cy, cbreite() * 0.5 - 6.0, ch));
            ui.card_titled(l, tx("spp.details"), Theme::akzent());
            let wissen = |ok: bool, s: String| if ok { s } else { unbek.to_string() };
            let form = |x: f32| if x >= 3.0 { crate::inhalt::t("vhd.wort.sehr_gut") } else if x >= 1.0 { crate::inhalt::t("ui.wort.gut") } else if x > -1.0 { crate::inhalt::t("ui.wort.normal") } else if x > -3.0 { crate::inhalt::t("ui.wort.schwach") } else { crate::inhalt::t("ui.seiten.sehr_schwach") };
            let stimmung = if own && pl.ps.an {
                let mut tr = pl.ps.treiber.clone();
                tr.sort_by(|a, b| b.1.abs().partial_cmp(&a.1.abs()).unwrap());
                let wort = if pl.morale >= 70.0 { crate::inhalt::t("ui.wort.zufrieden") } else if pl.morale >= 50.0 { crate::inhalt::t("ui.wort.ruhig") } else { crate::inhalt::t("ui.wort.unzufrieden") };
                match tr.first().filter(|x| x.1.abs() >= 0.5) { Some(t) => tx("spp.stimmung_grund").replace("%1", wort).replace("%2", crate::mensch::treiber_name(&t.0)), None => wort.to_string() }
            } else if own { format!("{:.0}", pl.morale) } else { unbek.into() };
            let z: Vec<(String, String)> = vec![
                (tx("spp.d.name").into(), pl.name.clone()),
                (tx("spp.d.groesse").into(), if kp[0] > 0 { crate::tf!("profilspiel.cm", kp[0]) } else { unbek.into() }),
                (tx("spp.d.gewicht").into(), if kp[0] > 0 { crate::tf!("profilspiel.kg", kp[1]) } else { unbek.into() }),
                (tx("spp.d.fuss").into(), if kp[0] > 0 { tx(if kp[2] == 1 { "spp.fuss.links" } else { "spp.fuss.rechts" }).into() } else { unbek.into() }),
                (format!("{} ({})", tx("spp.d.schwachfuss"), tx("spp.schwachfuss_hinweis")), wissen(kp[3] > 0 && (own || sicht >= 3), crate::tf!("ui.seiten.von_4_von_4", kp[3], kp[4]))),
                (crate::inhalt::t("ui.nation").into(), { let n = crate::nationen::name_anzeige(&c.world, pl.nat); if n.is_empty() { "–".to_string() } else { n } }),
                (tx("spp.d.form").into(), wissen(own || sicht >= 3, form(pl.form).into())),
                (tx("spp.d.stimmung").into(), stimmung),
                (tx("spp.d.fitness").into(), wissen(own || sicht >= 3, if pl.inj > 0 { tx("spp.verletzt").replace("%1", &pl.inj.to_string()) } else { format!("{:.0} %", pl.fit) })),
                (tx("spp.d.anfaellig").into(), wissen(own || sicht >= 5, robustheit(&pl).map(|r| format!("{r:.0} ({})", tx("spp.geschaetzt"))).unwrap_or(unbek.into()))),
                (crate::inhalt::t("ui.rolle.titel").into(), kaesten[1].1.clone()),
                (tx("spp.marktwert").into(), marktwert.clone()),
                (vertrag.0.into(), vertrag.1.clone()),
            ];
            zeilen(ui, l, &z, 64.0);
            ui.text(tx("spp.robust_hinweis"), l.x + 14.0, l.y + l.h - 14.0, 13.0, Theme::gedaempft());
            ui.card_titled(r, tx("spp.charakter"), Theme::gold());
            let mut y = r.y + 64.0;
            if pl.ps.an && own || !own && sicht >= 3 && c.kennt_charakter(p) {
                let typ = c.charaktertyp(p).map(crate::mensch::typ_name).unwrap_or(crate::inhalt::t("gs.kontext.form.mittel"));
                for (t, w) in [(tx("spp.typ"), typ.to_string()), (tx("spp.rolle"), kaderstatus(c, p))] { ui.text(t, r.x + 14.0, y, 15.0, Theme::text2()); ui.text_semi(&w, r.x + 200.0, y, 16.0, Theme::text()); y += 26.0; }
                y += 6.0;
                // of another club's player an impression in words, never the values
                for i in if own { 0..10 } else { 0..0 } {
                    let w = crate::mensch::cw(&pl, i);
                    ui.text(crate::mensch::wert_name(i), r.x + 14.0, y, 14.0, Theme::text2());
                    ui.bar(r.x + 200.0, y - 8.0, r.w - 270.0, 7.0, w / 100.0, Theme::akzent());
                    ui.text_right(&format!("{w:.0}"), r.x + r.w - 16.0, y, 14.0, Theme::text());
                    y += 22.0;
                }
            } else { ui.paragraph(&luecke, r.x + 14.0, y, 16.0, r.w - 28.0, Theme::text2()); y += 50.0; }
            y += 10.0;
            ui.text_semi(tx("spp.spezial"), r.x + 14.0, y, 14.0, Theme::text2());
            let sk: Vec<&str> = crate::pesdb::SKILLS.iter().enumerate().filter(|(i, _)| *i < 35 && pl.skills >> i & 1 == 1).map(|(_, s)| s.0).collect();
            let st = if !(own || sicht >= 5) { unbek.to_string() } else if sk.is_empty() { tx("spp.keine").into() } else { sk.join(", ") };
            ui.paragraph(&st, r.x + 14.0, y + 20.0, 15.0, r.w - 28.0, Theme::text());
        }
        2 => {
            // form of the last 5 games, season values; similar players
            let (l, r) = (Rect::new(x0() + 4.0, cy, cbreite() * 0.5 - 6.0, ch), Rect::new(x0() + cbreite() * 0.5 + 10.0, cy, cbreite() * 0.5 - 6.0, ch));
            let saison_noten = c.noten_verlauf.get(&pl.id).cloned().unwrap_or_default();
            // the graph takes what the card leaves after the season boxes (150 units at full height, at least 70 on 21:9)
            let gh = (l.h - 190.0).clamp(70.0, 150.0);
            let zeitraum = if saison_noten.len() >= 3 { crate::inhalt::t("ui.saison.diese_saison") } else { tx("spp.letzte5") };
            ui.card_titled(l, &format!("{} · {}", tx("spp.spielform"), zeitraum), Theme::akzent());
            let letzte: Vec<f32> = pl.last.iter().rev().take(5).rev().copied().collect();
            if letzte.is_empty() { ui.text(tx("spp.keine_spiele"), l.x + 14.0, l.y + 64.0, 16.0, Theme::text2()); }
            // own players with three grades or more: the whole season's grades as a curve instead of the last five bars
            if saison_noten.len() >= 3 {
                ui.text(&crate::tf!("ui.saison.notenverlauf", saison_noten.len()), l.x + 14.0, l.y + 62.0, 13.0, Theme::gedaempft());
                ui.kurve(Rect::new(l.x + 14.0, l.y + 72.0, l.w - 28.0, gh), &saison_noten, Theme::akzent(), false, &|x| format!("{x:.1}"));
            } else {
            for (j, n) in letzte.iter().enumerate() {
                let x = l.x + 40.0 + j as f32 * 96.0;
                let hgt = ((n - 4.0) / 6.0).clamp(0.05, 1.0) * (gh - 40.0);
                rrect(x - 18.0, l.y + 36.0 + gh - hgt, 36.0, hgt, 4.0, alpha(Theme::akzent(), 0.6));
                ui.note_pill(x, l.y + 56.0 + gh, *n);
            }
            }
            ui.text_semi(tx("spp.saison"), l.x + 14.0, l.y + 100.0 + gh, 14.0, Theme::text2());
            // youth-league numbers stay out of the first-team tiles: a line of their own
            if pl.ps.jugend_spiele > 0 { ui.text_right(&crate::tf!("ui.jugend.profil_zeile", pl.ps.jugend_spiele, pl.ps.jugend_tore), l.x + l.w - 14.0, l.y + 100.0 + gh, 13.0, Theme::gedaempft()); }
            let werte = [(tx("spp.k.spiele"), pl.apps.to_string()), (tx("spp.k.tore"), pl.goals.to_string()), (tx("spp.k.vorlagen"), pl.assists.to_string()), (tx("spp.k.note"), if pl.rn > 0 { format!("{:.2}", pl.avg_rating()) } else { "–".into() }), (tx("spp.k.gelb"), pl.yellow.to_string())];
            let bw = (l.w - 28.0 - 4.0 * 8.0) / 5.0;
            for (i, (t, w)) in werte.iter().enumerate() {
                let r2 = Rect::new(l.x + 14.0 + i as f32 * (bw + 8.0), l.y + 114.0 + gh, bw, 64.0);
                rrect(r2.x, r2.y, r2.w, r2.h, 6.0, Theme::erhoehung());
                ui.text_semi(&t.to_uppercase(), r2.x + 10.0, r2.y + 18.0, 11.0, Theme::gedaempft());
                ui.title(w, r2.x + 10.0, r2.y + 52.0, 24.0, Theme::text());
            }
            // the season per competition (own players): matches, minutes, goals, assists, cards, grade
            let wb: Vec<&crate::spielgefuehl::SpielerWb> = c.spieler_saison.iter().filter(|x| x.pid == pl.id).collect();
            if !wb.is_empty() && l.h > 230.0 + gh {
                let y0 = l.y + 196.0 + gh;
                player_row_head(ui, l.x, y0, &[(crate::inhalt::t("ui.saison.wettbewerb"), 14.0), (tx("spp.k.spiele"), l.w * 0.46), (crate::inhalt::t("ui.saison.minuten"), l.w * 0.56), (tx("spp.k.tore"), l.w * 0.68), (tx("spp.k.vorlagen"), l.w * 0.78), (tx("spp.k.note"), l.w * 0.9)]);
                for (k, x) in wb.iter().enumerate() {
                    let y = y0 + 26.0 + k as f32 * 24.0;
                    if y > l.y + l.h - 10.0 { break; }
                    if let Some(wo) = wo_von_name(c, &x.wettbewerb) { wo_streifen(c, wo, l.x + 4.0, y - 14.0, 18.0); }
                    ui.text(&ui.fit(&crate::world::liga_anzeige(&x.wettbewerb), 14.0, l.w * 0.42), l.x + 14.0, y, 14.0, Theme::text());
                    for (i, w) in [x.spiele.to_string(), x.minuten.to_string(), x.tore.to_string(), x.vorlagen.to_string(), if x.noten > 0 { format!("{:.2}", x.notensumme / x.noten as f32) } else { "–".into() }].iter().enumerate() {
                        ui.text(w, l.x + l.w * [0.46, 0.56, 0.68, 0.78, 0.9][i], y, 14.0, Theme::text2());
                    }
                }
            }
            // own players: morale over the weeks with its reasons; the similar players below
            let r = if own && pl.ps.an { moral_karte(ui, c, p, Rect::new(r.x, r.y, r.w, 210.0)); Rect::new(r.x, r.y + 220.0, r.w, r.h - 220.0) } else { r };
            aehnliche_karte(ui, v, c, p, r);
        }
        4 => entwicklung_reiter(ui, c, p, cy, ch),
        7 if c.feature("ingame_bilder") => bilder_reiter(ui, v, c, p, cy, ch), // roh
        6 if own => skilltree_reiter(ui, v, c, p, cy, ch),
        6 => { ui.card(Rect::new(x0() + 4.0, cy, cbreite(), ch)); ui.text(crate::inhalt::t("ui.st.nur_eigene"), x0() + 20.0, cy + 40.0, 16.0, Theme::text2()); }
        5 => { if stat_modal { ui.mouse = maus; ui.clicked = klick; } statistik_reiter(ui, v, c, p, own, cy, ch) }
        _ => {
            // career stations per season and the contract
            let (l, r) = (Rect::new(x0() + 4.0, cy, cbreite() * 0.62 - 6.0, ch), Rect::new(x0() + cbreite() * 0.62 + 10.0, cy, cbreite() * 0.38 - 6.0, ch));
            ui.card_titled(l, tx("spp.laufbahn"), Theme::akzent());
            player_row_head(ui, l.x, l.y + 56.0, &[(tx("spp.t.saison"), 14.0), (tx("spp.t.verein"), 150.0), (tx("spp.t.spiele"), 430.0), (tx("spp.t.tore"), 510.0), (tx("spp.t.note"), 580.0), (crate::inhalt::t("ui.wv.laufbahn_kopf"), 650.0)]);
            // strength at a season's end with the change to the one before; for others only as exact as the scout knows
            // his base: today's form and a role or place are no part of a career
            let (olo, ohi) = c.basis_range(p);
            let (dlo, dhi) = (olo - crate::wertung::anzeige(&c.world.players[p]).round(), ohi - crate::wertung::anzeige(&c.world.players[p]).round());
            let st = &pl.profil.staerke;
            // the overall as chosen in the settings: FL27 or the CalcioM formula (kept for each season end)
            let wahl = |x: &(u32, u8, u8)| crate::wertung::frueher(&pl, x.1 as f32, x.2 as f32);
            let staerke = |s: u32, jetzt: Option<f32>| -> String {
                let Some(w) = jetzt.or_else(|| st.iter().find(|x| x.0 == s).map(|x| wahl(x))) else { return "–".into() };
                if dlo != dhi { return format!("{:.0}–{:.0}", w + dlo, w + dhi); }
                match st.iter().find(|x| x.0 + 1 == s) { Some(v) => format!("{w:.0} ({})", format!("{:+.0}", w - wahl(v)).replace('-', "−")), None => format!("{w:.0}") }
            };
            // the real career up to summer 2026 (packs echte-vereinsgeschichte / echte-laufbahnen) and this save, one line per
            // station (laufbahn.rs); its seasons open with a click
            let stationen = c.laufbahn(p);
            let echte: &[crate::realdaten::Station] = crate::realdaten::spieler(pl.id).map(|r| r.stationen.as_slice()).unwrap_or_default();
            let echt_leer = echte.is_empty();
            // which games the real numbers count: all competitions, league only or a mix
            let (alle, liga) = (echte.iter().any(|x| x.art == "alle"), echte.iter().any(|x| x.art == "liga"));
            let art = match (alle, liga) { (true, false) => Some("ui.real.alle"), (false, true) => Some("ui.real.liga"), (true, true) => Some("ui.real.gemischt"), _ => None };
            let laufend = c.laufende_saison(p).iter().fold((0, 0), |a, x| (a.0 + x.spiele as u16, a.1 + x.tore as u16));
            let (ges_sp, ges_to, mind) = crate::realdaten::gesamt(echte, &pl.profil.laufbahn, laufend);
            let la = Rect::new(l.x, l.y + 64.0, l.w, l.h - if echt_leer { 96.0 } else { 122.0 });
            let sl = bereich(ui, v, la);
            let mut y = l.y + 84.0 - sl;
            let jahre = |von: u32, bis: Option<u32>| match bis { Some(b) if b != von => format!("{von}–{b}"), Some(_) => von.to_string(), None => crate::tf!("ui.laufbahn.seit", von) };
            let wann = |t: &crate::laufbahn::Teil| match t.saison { Some(s) if t.laeuft => crate::tf!("ui.seiten.laeuft", date::season_label(s)), Some(s) => date::season_label(s), None => jahre(t.von, Some(t.bis)) };
            let zahl = |n: u32, mind: bool| if mind { crate::tf!("ui.real.mind", n) } else { n.to_string() };
            let staerke_von = |t: &crate::laufbahn::Teil| t.saison.map_or("–".to_string(), |s| staerke(s, t.laeuft.then(|| crate::wertung::anzeige(&c.world.players[p]).round())));
            let werte = |ui: &Ui, y: f32, g: f32, farbe: Color, zahlen: Option<(u32, u32)>, mind: bool, note: f32, stk: &str| {
                for (x, t) in [(430.0, zahlen.map(|z| zahl(z.0, mind))), (510.0, zahlen.map(|z| zahl(z.1, mind))), (580.0, (note > 0.0).then(|| format!("{note:.2}"))), (650.0, Some(stk.to_string()))] {
                    ui.text(t.as_deref().unwrap_or("–"), l.x + x, y, g, farbe);
                }
            };
            for a in &stationen {
                let (key, mehr) = ((pl.id, a.von, a.verein.clone()), a.teile.len() > 1);
                let auf = mehr && (LAUFBAHN_AUF.with(|o| o.borrow().contains(&key)) || std::env::var("CALCIOM_LAUFBAHN_AUF").is_ok()); // the variable: preview for screenshots
                let zeile = Rect::new(l.x + 6.0, y - 18.0, l.w - 20.0, 26.0);
                if mehr {
                    if ui.hover(zeile) { rrect(zeile.x, zeile.y, zeile.w, zeile.h, 4.0, Theme::erhoehung()); }
                    let (ax, ay) = (l.x + 18.0, y - 5.0);
                    if auf { draw_triangle(vec2(ax - 5.0, ay - 2.5), vec2(ax + 5.0, ay - 2.5), vec2(ax, ay + 3.5), Theme::text2()); } else { draw_triangle(vec2(ax - 2.5, ay - 5.0), vec2(ax - 2.5, ay + 5.0), vec2(ax + 3.5, ay), Theme::text2()); }
                }
                // without the real career nobody knows since when he has been there: only the season
                ui.text_passend(&if echt_leer && !mehr { wann(&a.teile[0]) } else { jahre(a.von, a.bis) }, l.x + 32.0, y, 15.0, 114.0, 1, Theme::text2());
                let zusatz = if a.leihe { format!(" ({})", crate::inhalt::t("ui.real.leihe")) } else { String::new() };
                let zb = ui.measure(&zusatz, 15.0);
                let name = ui.fit(&a.verein, 15.0, 264.0 - zb);
                verein_link(ui, v, c, &name, l.x + 150.0, y, 15.0, a.club);
                ui.text(&zusatz, l.x + 150.0 + ui.measure_semi(&name, 15.0), y, 15.0, Theme::text2());
                // a grade only for a single season: the games each grade counts are not kept, so none for the sum
                let (summe, unten) = a.summe();
                let letzter = &a.teile[0];
                werte(ui, y, 15.0, Theme::text(), summe, unten, if mehr { 0.0 } else { letzter.note }, &staerke_von(letzter));
                if mehr && ui.hit(zeile) { LAUFBAHN_AUF.with(|o| { let mut o = o.borrow_mut(); if !o.remove(&key) { o.insert(key); } }); }
                y += 26.0;
                for t in a.teile.iter().filter(|_| auf) {
                    ui.text(&wann(t), l.x + 44.0, y - 2.0, 14.0, Theme::gedaempft());
                    if let Some(n) = &t.verein { ui.text(&ui.fit(n, 14.0, 252.0), l.x + 162.0, y - 2.0, 14.0, Theme::gedaempft()); }
                    werte(ui, y - 2.0, 14.0, Theme::gedaempft(), t.zahlen, false, t.note, &staerke_von(t));
                    y += 22.0;
                }
            }
            bereich_ende(la, sl, y);
            if pl.profil.laufbahn.is_empty() && echt_leer { ui.paragraph(tx("spp.laufbahn_leer"), l.x + 14.0, l.y + l.h - 40.0, 14.0, l.w - 28.0, Theme::gedaempft()); }
            if !echt_leer {
                // career total: real seasons up to 2025-26, this save's finished ones and the running one
                let y = l.y + l.h - 40.0;
                ui.text_semi(&crate::inhalt::t("ui.real.gesamt"), l.x + 150.0, y, 15.0, Theme::text());
                ui.text_semi(&zahl(ges_sp, mind), l.x + 430.0, y, 15.0, Theme::text());
                ui.text_semi(&zahl(ges_to, mind), l.x + 510.0, y, 15.0, Theme::text());
                let fuss = match art { Some(k) => format!("{} · {}", crate::inhalt::t("ui.real.titel"), crate::inhalt::t(k)), None => crate::inhalt::t("ui.real.titel").to_string() };
                ui.text(&fuss, l.x + 14.0, l.y + l.h - 14.0, 12.0, Theme::gedaempft());
            }
            ui.card_titled(r, tx("spp.d.vertrag"), Theme::gold());
            let mut z: Vec<(String, String)> = vec![(vertrag.0.into(), vertrag.1.clone()), (tx("spp.gehalt").into(), lohn.clone()), (tx("spp.marktwert").into(), marktwert.clone())];
            if let Some(le) = &pl.leihe { z.push((crate::inhalt::t("dlg.punkt.leihe").into(), crate::tf!("ui.seiten.von_bis", c.world.clubs[le.von].name, le.rueckkehr()))); }
            z.extend(c.klausel_zeilen(p));
            // created by a live start without a source: his values are an estimate
            if pl.profil.live_geschaetzt { z.push((crate::inhalt::t("live.werte").into(), crate::inhalt::t("live.geschaetzt").into())); }
            // an agreed move: where to and when
            if let Some(v) = c.fester_wechsel(p) {
                let wann = crate::date::long(v.ab / crate::date::SEASON_DAYS, v.ab % crate::date::SEASON_DAYS);
                z.push((crate::inhalt::t("live.kuenftig.kopf").into(), crate::tf!("live.kuenftig.profil", c.world.clubs[v.nach].name.clone(), wann)));
                if let Some(l) = c.rueckleihe_text(p, &v) { z.push((String::new(), l)); }
            }
            if pl.profil.live_noten { z.push((crate::inhalt::t("ui.vk.noten").into(), crate::inhalt::t("live.noten_berechnet").into())); }
            // real titles up to summer 2026: the three biggest collections
            if let Some(rs) = crate::realdaten::spieler(pl.id) {
                let mut t: Vec<&(String, Vec<u32>)> = rs.titel.iter().filter(|x| !x.1.is_empty()).collect();
                t.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
                if !t.is_empty() { z.push((crate::inhalt::t("ui.real.titel_spieler").into(), t.iter().take(3).map(|(k, j)| format!("{}× {k}", j.len())).collect::<Vec<_>>().join(", "))); }
            }
            let eh = c.ehrungen_von(p);
            if !eh.is_empty() { z.push((crate::inhalt::t("ui.ehrung.ehrungen").into(), crate::tf!("ui.ehrung.anzahl", eh.len(), eh[0].titel.split(':').next().unwrap_or("").to_string()))); }
            if let Some(n) = c.elf_der_woche.iter().find(|x| x.0 == pl.id).map(|x| x.1) { z.push((crate::inhalt::t("ui.ehrung.elf_der_woche").into(), crate::tf!("ui.ehrung.mal", n))); }
            // the injury history, newest first (FC-26 wish)
            if pl.profil.verletzungen.is_empty() { z.push((crate::inhalt::t("ui.verl.historie").into(), crate::inhalt::t("ui.verl.keine").into())); }
            for (k, (s, d, name, tage)) in pl.profil.verletzungen.iter().rev().take(5).enumerate() {
                z.push((if k == 0 { crate::inhalt::t("ui.verl.historie").to_string() } else { String::new() }, crate::tf!("ui.verl.zeile", date::short(*s, *d), name.clone(), tage)));
            }
            if pl.listed { z.push((crate::inhalt::t("gl.chip.transferliste").into(), if pl.profil.mindestpreis > 0.0 { crate::tf!("ui.seiten.ja_mindestpreis", money(pl.profil.mindestpreis)) } else { crate::inhalt::t("ui.seiten.ja_jedes_angebot_wird_geprueft").into() })); }
            zeilen(ui, r, &z, 64.0);
            // second team and farm teams: move, loan to a partner (with or without play time), call back
            let mut y = r.y + 64.0 + z.len() as f32 * 30.0 + 16.0;
            // a buy-back option of ours (klauseln.rs): bring him back for the agreed fee
            if pl.profil.klauseln.rueckkauf.map_or(false, |x| x.0 == c.own && c.world.season <= x.2) && pl.team >= 0 && pl.team != c.own as i32 {
                if ui.button(Rect::new(r.x + 14.0, y, r.w - 28.0, 32.0), crate::inhalt::t("ui.klausel.ziehen"), true) {
                    match c.rueckkauf_ziehen(p) { Ok(t) => v.toast(&t, true), Err(e) => v.toast(&e, false) }
                }
                y += 40.0;
            }
            if let Some(g) = &pl.leihe { if !g.grund.is_empty() { ui.paragraph(&g.grund, r.x + 14.0, y, 14.0, r.w - 28.0, Theme::text2()); y += 40.0; } }
            let bw = r.w - 28.0;
            let mut t: Option<Result<String, String>> = None;
            if own && pl.leihe.is_none() && c.zweite_mannschaft().is_some() {
                if ui.button(Rect::new(r.x + 14.0, y, bw, 30.0), if im_kader { crate::inhalt::t("ui.seiten.in_die_zweite_mannschaft") } else { crate::inhalt::t("ui.seiten.in_die_erste_mannschaft") }, false) { t = Some(c.mannschaft_wechseln(p)); }
                y += 38.0;
            }
            if own && pl.leihe.is_none() {
                for partner in c.world.partner_von(c.own) {
                    let n = c.world.clubs[partner].name.clone();
                    if ui.button(Rect::new(r.x + 14.0, y, bw * 0.55, 30.0), &crate::tf!("ui.seiten.an_verleihen", ui.fit(&n, 15.0, bw * 0.4)), false) { t = Some(c.leihe_an_partner(p, partner, false)); }
                    if ui.button(Rect::new(r.x + 22.0 + bw * 0.55, y, bw * 0.45 - 8.0, 30.0), crate::inhalt::t("ui.seiten.mit_spielzeit_zusage"), false) { t = Some(c.leihe_an_partner(p, partner, true)); }
                    y += 38.0;
                }
            }
            if pl.leihe.as_ref().is_some_and(|l| l.von == c.own) && pl.team >= 0 && c.world.koop_index(c.own, pl.team as usize).is_some() && ui.button(Rect::new(r.x + 14.0, y, bw, 30.0), crate::inhalt::t("ui.seiten.zurueckrufen"), false) { t = Some(c.leihe_zurueckrufen(p)); }
            match t { Some(Ok(s)) => v.toast(&s, true), Some(Err(e)) => v.toast(&e, false), None => {} }
        }
    }
    rollen_liste_zeichnen(ui, v, &felder, &|_, i| rollen[i].as_str());
}
thread_local! {
    /// The career stations opened in the table: player, first year, club.
    static LAUFBAHN_AUF: std::cell::RefCell<std::collections::HashSet<(u32, u32, String)>> = std::cell::RefCell::new(Default::default());
}
/// The one way from the profile to a club's page.
/// The line below a club's name that can be clicked, stronger with the mouse on `feld`.
fn link_strich(ui: &mut Ui, x: f32, y: f32, w: f32, feld: Rect) {
    let c = if ui.hover(feld) { Theme::akzent() } else { alpha(Theme::text2(), 0.5) };
    draw_rectangle(x, y + 3.0, w, 1.5, c);
}
/// A club's name that opens its page; plain text when the club is not known for certain.
fn verein_link(ui: &mut Ui, v: &mut View, c: &Career, name: &str, x: f32, y: f32, g: f32, club: Option<usize>) {
    ui.text_semi(name, x, y, g, Theme::text());
    let Some(k) = club else { return };
    let w = ui.measure_semi(name, g);
    let feld = Rect::new(x, y - g, w, g + 6.0);
    link_strich(ui, x, y, w, feld);
    ui.pad.link(feld);
    if ui.hit(feld) { v.verein_oeffnen(c, k, 0); }
}
/// What stands out about him now (hinweise.rs) on top of the overview: side by side, at most three rows, the rest under
/// the mouse of the last one. A click on a club's note opens its page. Returns the height it took, 0 without notes.
fn hinweis_leiste(ui: &mut Ui, v: &mut View, c: &Career, p: usize, y: f32) -> f32 {
    const ZH: f32 = 32.0;
    const LUFT: f32 = 8.0;
    let l = c.spieler_hinweise(p);
    let (links, breit) = (x0() + 4.0, cbreite());
    let weite = |ui: &Ui, text: &str, wappen: bool| (ui.measure_semi(text, 16.0) + if wappen { 56.0 } else { 28.0 }).min(breit);
    let (mut x, mut reihe, mut k) = (0.0, 0, 0);
    while k < l.len() {
        let b = weite(ui, &l[k].text, l[k].verein.is_some());
        if x > 0.0 && x + b > breit { (x, reihe) = (0.0, reihe + 1); }
        // the last row keeps room for the word on what is left
        let mehr = crate::tf!("ui.hinw.mehr", l.len() - k);
        let passt = reihe < 2 || k + 1 == l.len() || x + b + LUFT + weite(ui, &mehr, false) <= breit;
        if reihe > 2 || !passt {
            let r = Rect::new(links + x, y + reihe.min(2) as f32 * (ZH + LUFT), weite(ui, &mehr, false), ZH);
            rrect(r.x, r.y, r.w, r.h, 4.0, Theme::erhoehung());
            ui.text_semi(&mehr, r.x + 14.0, r.y + 21.5, 16.0, Theme::text2());
            if ui.info(r) { *ui.tooltip.borrow_mut() = Some(l[k..].iter().map(|h| h.text.as_str()).collect::<Vec<_>>().join("\n")); }
            break;
        }
        let h = &l[k];
        let r = Rect::new(links + x, y + reihe as f32 * (ZH + LUFT), b, ZH);
        let farbe = match h.ton { crate::hinweise::Ton::Problem => Theme::problem(), crate::hinweise::Ton::Achtung => Theme::achtung(), crate::hinweise::Ton::Neutral => Theme::akzent() };
        let ziel = h.verein.is_some() || h.art == crate::id("punkte");
        rrect(r.x, r.y, r.w, r.h, 4.0, if ziel && ui.hover(r) { Theme::ueberlagerung() } else { Theme::erhoehung() });
        rrect(r.x, r.y, 4.0, r.h, 2.0, farbe);
        let mut tx0 = r.x + 14.0;
        if let Some(t) = h.verein { seite_wappen(ui, r.x + 24.0, r.y + ZH / 2.0, 11.0, &c.world.clubs[t], Theme::flaeche()); tx0 += 28.0; }
        ui.text_semi(&h.text, tx0, r.y + 21.5, 16.0, Theme::text());
        if let Some((vor, n)) = h.verein.and_then(|t| { let n = c.world.clubs[t].name.as_str(); Some((&h.text[..h.text.find(n)?], n)) }) { link_strich(ui, tx0 + ui.measure_semi(vor, 16.0), r.y + 21.5, ui.measure_semi(n, 16.0), r); }
        if ziel && ui.hit(r) { match h.verein { Some(t) => v.verein_oeffnen(c, t, 0), None => v.tab = 6 } }
        x += b + LUFT;
        k += 1;
    }
    if l.is_empty() { 0.0 } else { (reihe.min(2) + 1) as f32 * (ZH + LUFT) + 4.0 }
}
/// Morale of the last weeks as a curve, the reasons as points on it (green good, red bad) and the latest reasons in words.
fn moral_karte(ui: &mut Ui, c: &Career, p: usize, r: Rect) {
    let pl = &c.world.players[p];
    ui.card_titled(r, crate::inhalt::t("ui.wellen.moral_verlauf"), Theme::akzent());
    let mut werte = c.moral_verlauf.get(&pl.id).cloned().unwrap_or_default();
    werte.push(pl.morale);
    let (gx, gy, gw, gh) = (r.x + 14.0, r.y + 52.0, r.w * 0.5 - 20.0, r.h - 66.0);
    if !crate::ui::flach() { rrect(gx, gy, gw, gh, 4.0, Theme::erhoehung()); }
    let n = werte.len();
    let heute = c.abs();
    let start = heute.saturating_sub(7 * (n as u32 - 1));
    let xv = |i: f32| gx + 6.0 + if n > 1 { i / (n - 1) as f32 * (gw - 12.0) } else { gw / 2.0 };
    let yv = |m: f32| gy + gh - 4.0 - m.clamp(0.0, 100.0) / 100.0 * (gh - 8.0);
    for i in 1..n { draw_line(xv((i - 1) as f32), yv(werte[i - 1]), xv(i as f32), yv(werte[i]), 2.0, Theme::akzent()); }
    let gruende: Vec<&crate::mensch::Grund> = c.mensch.gruende.iter().filter(|g| g.bezug == pl.name && g.wert.abs() >= 0.3 && g.abs >= start).collect();
    for g in &gruende {
        let i = (g.abs - start) as f32 / 7.0;
        let m = werte[(i.round() as usize).min(n - 1)];
        draw_circle(xv(i.min((n - 1) as f32)), yv(m), 4.0, if g.wert > 0.0 { Theme::gut() } else { Theme::problem() });
    }
    let mut y = gy + 14.0;
    for g in gruende.iter().rev().take(6) {
        let t = crate::tf!("ui.wellen.grund_zeile", format!("{:+.1}", g.wert).replace('-', "−"), &g.grund);
        ui.text(&ui.fit(&t, 13.0, r.w * 0.5 - 20.0), r.x + r.w * 0.5 + 4.0, y, 13.0, if g.wert > 0.0 { Theme::text() } else { Theme::problem() });
        y += 22.0;
    }
    if gruende.is_empty() { ui.text(crate::inhalt::t("ui.wellen.keine_gruende"), r.x + r.w * 0.5 + 4.0, y, 13.0, Theme::gedaempft()); }
}
fn aehnliche_karte(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize, r: Rect) {
    ui.card_titled(r, tx("spp.aehnliche"), Theme::gold());
    ui.text(tx("spp.aehnliche_hinweis"), r.x + 14.0, r.y + 60.0, 14.0, Theme::gedaempft());
    let ra = Rect::new(r.x, r.y + 70.0, r.w, r.h - 74.0);
    let sr = bereich(ui, v, ra);
    let liste = aehnliche(c, p);
    let n = liste.len();
    for (j, q) in liste.into_iter().enumerate() {
        let rr = Rect::new(r.x + 10.0, r.y + 74.0 + j as f32 * 46.0 - sr, r.w - 20.0, 42.0);
        zeilen_grund(ui, Rect::new(rr.x, rr.y - 2.0, rr.w, 46.0), &c.world.players[q].pos, false);
        let ql = &c.world.players[q];
        let club = if ql.team >= 0 { c.world.clubs[ql.team as usize].name.clone() } else { crate::inhalt::t("ui.wort.vereinslos").into() };
        let (lo, hi) = c.anzeige_range(q);
        ui.player_photo(rr.x + 24.0, rr.y + 21.0, 15.0, ql.id, &ql.name);
        let nm = ui.fit(&ql.name, 16.0, rr.w - 250.0);
        ui.text_semi(&nm, rr.x + 46.0, rr.y + 18.0, 16.0, Theme::text());
        let cl = ui.fit(&club, 13.0, rr.w - 300.0);
        ui.text(&crate::tf!("finanzen.zeile", cl, ql.age), rr.x + 46.0, rr.y + 36.0, 13.0, Theme::text2());
        ui.text_right(&c.staerke_text(q), rr.x + rr.w - 14.0, rr.y + 27.0, 18.0, Theme::wert_spanne((lo, hi)));
        if ui.hit(rr) { v.sel_player = Some(q); v.tab = 0; }
    }
    bereich_ende(ra, sr, r.y + 74.0 + n as f32 * 46.0 - sr);
}

/// The in-game pictures given to the player (Gallery › picture › assign), newest first; a click shows one full size.
fn bilder_reiter(ui: &mut Ui, v: &mut View, c: &Career, p: usize, cy: f32, ch: f32) {
    let ganz = Rect::new(x0() + 4.0, cy, cbreite(), ch);
    let mut l: Vec<&crate::ingamebilder::Bild> = c.ingame_bilder.iter().filter(|b| b.zu == Some(p)).collect();
    if l.is_empty() { ui.card(ganz); ui.empty(ganz, crate::inhalt::t("ui.galerie.spieler_leer")); return; }
    l.sort_by_key(|b| (std::cmp::Reverse(b.abs), std::cmp::Reverse(b.minute)));
    let sr = bereich(ui, v, ganz);
    let spalten = ((ganz.w + 12.0) / 312.0).floor().max(1.0) as usize;
    let bw = (ganz.w - 12.0 * (spalten - 1) as f32 - 14.0) / spalten as f32;
    let (bh, zh) = (bw * 9.0 / 16.0, 30.0);
    let mut unten = ganz.y;
    for (k, b) in l.iter().enumerate() {
        let r = Rect::new(ganz.x + (k % spalten) as f32 * (bw + 12.0), ganz.y + (k / spalten) as f32 * (bh + zh + 12.0) - sr, bw, bh + zh);
        unten = unten.max(r.y + r.h);
        if r.y + r.h < ganz.y || r.y > ganz.y + ganz.h { continue; }
        ui.card(r);
        let bild = Rect::new(r.x, r.y, r.w, bh);
        match crate::ingamebilder::textur(c, &b.datei, true) { Some(tx) => crate::ingamebilder::zeichnen(&tx, bild, WHITE), None => rrect(bild.x, bild.y, bild.w, bild.h, 10.0, Theme::erhoehung()) }
        let zeile = format!("{}' · {} – {} · {}", b.minute, c.world.clubs[b.h].short, c.world.clubs[b.a].short, date::short(b.abs / date::SEASON_DAYS, b.abs % date::SEASON_DAYS)); // roh
        ui.text(&ui.fit(&zeile, 13.0, r.w - 20.0), r.x + 10.0, r.y + bh + 20.0, 13.0, Theme::text2());
        if ui.hit(bild) { crate::ingamebilder::gross_oeffnen(&b.datei); }
    }
    bereich_ende(ganz, sr, unten);
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The classic radar: attack at the top, defence at the bottom; keepers keep their seven axes with the saving below.
    #[test]
    fn klassisches_radar_angriff_oben() {
        let ids = |k: &str| gruppen_aus(k, true).iter().map(|g| g.0).collect::<Vec<_>>();
        let feld = ids("gruppen_fl27");
        assert_eq!((feld.len(), feld[0], feld[3]), (6, "abschluss", "abwehr")); // roh
        let (mut a, mut b) = (ids("gruppen_tw"), ids("gruppen_tw_fl27"));
        assert_eq!((b[0], b[3], b[4]), ("tw_aufbau", "tw_reflexe", "tw_gespuer")); // roh
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }
}
#[cfg(test)]
mod nummer_tests {
    use super::*;
    /// The number for face folders only stands there when FL27's database has the player.
    #[test]
    fn fl27_nummer_nur_mit_datensatz() {
        let mut w = crate::world::testwelt(3);
        let p = w.clubs[0].squad[0];
        (w.players[p].id, w.players[p].db) = (47287, false);
        assert_eq!(fl27_nummer(&w, p), None, "no record yet");
        w.players[p].db = true;
        assert_eq!(fl27_nummer(&w, p), Some(47287));
        w.clubs[0].fremd = true;
        assert_eq!(fl27_nummer(&w, p), None, "a club FL27 does not know");
        w.players[p].team = -1;
        assert_eq!(fl27_nummer(&w, p), Some(47287), "without a club");
    }
}
#[cfg(test)]
mod figur_tests {
    use super::*;
    /// Room is never the reason for a photo (Fabian 29.12.): in every window, with the menu folded and unfolded, each place
    /// has a picture large enough to see him from head to chest.
    #[test]
    fn figur_in_jedem_fenster() {
        use super::super::{kaderplanung::vergleich_mass, overlays::neuzugang_mass, spieltag::neben_mass, zentrale::szene_mass};
        for (w, h) in [(1100f32, 700f32), (1280.0, 1376.0), (1686.0, 1376.0), (2180.0, 1376.0), (1920.0, 1080.0), (3440.0, 1440.0), (1280.0, 720.0), (1400.0, 760.0)] { for skala in [1.0f32, 1.5] {
            // the layout's units, as in ui::hoehe_setzen
            let ppu = (h / 1000.0 * skala).min(w / crate::ui::W_BASIS).min(h / 760.0);
            let (b, hoch) = (w / ppu, h / ppu);
            for leiste in [104.0, 214.0] {
                let (stage, body) = (b - leiste, b - leiste - 48.0);
                let gross = |was: &str, (gr, l): (Vec2, f32), klein: f32| {
                    assert!(gr.y >= klein && gr.x >= klein && (0.54..=crate::figur::LANG).contains(&l), "{was} in {w}x{h}, menu {leiste}: {gr} {l}");
                };
                match figur_spalte(body) {
                    Some(s) => gross("profile", figur_lang(s * FIGUR_MASS.1, s * FIGUR_MASS.0, figur_unten(hoch, true).figur - KOPF_H), 200.0),
                    None => gross("profile, small", klein_mass((hoch * 0.252).clamp(196.0, 252.0) / 252.0), 160.0),
                }
                let hb = (hoch * 0.33).clamp(236.0, 330.0);
                gross("start page", szene_mass(stage / 2.0, hb / 330.0).1, 200.0);
                for n in [2, 3] { gross("comparison", vergleich_mass(stage / n as f32, hoch - 180.0, (hoch * 0.2).clamp(160.0, 210.0), n).1, 150.0); }
                let bw = 1160f32.min(b - 40.0);
                let neu = neuzugang_mass(b - bw, 740f32.min(hoch - 30.0));
                gross("signing", neu, 300.0);
                assert!(neu.0.x * (FIGUR_14.1 - FIGUR_14.0) <= b - bw + 0.1);
                gross("player of the match", neben_mass(116.0, 94.0), 90.0);
            }
        } }
    }
    /// Number, age, body and buttons lay over each other in a narrow column (Fabian 29.12.2026).
    #[test]
    fn unter_der_figur_liegt_nichts_uebereinander() {
        for h in [760.0f32, 800.0, 1000.0, 1376.0] { for oben in [true, false] {
            for ende in [h, 500.0] {
            let mut u = figur_unten(h, oben);
            assert!(u.figur > h * 0.6, "{h}");
            u.folgen(ende);
            // each thing's upper and lower edge, from the figure down
            let mut v = vec![(KOPF_H, u.figur), (u.nummer - 0.75 * NUMMER_G, u.nummer)];
            v.extend((0..3).map(|i| u.koerper + i as f32 * KOERPER_Z).map(|y| (y - 14.0, y + 4.0)));
            if oben { v.push((u.details, u.details + 30.0)); } else { assert_eq!(u.details, u.foto); }
            v.push((u.foto, u.foto + 30.0));
            assert!(v.windows(2).all(|w| w[0].1 + 3.0 <= w[1].0), "{h} {oben}: {v:?}");
            assert!(v.last().unwrap().1 <= h - 10.0, "{h}");
            }
        } }
        // his arms: to the right they end before the values (24 beside the column), to the left at most an elbow is cut
        for b in [FIGUR_B.0, FIGUR_B.1] {
            let mitte = b * FIGUR_MASS.1 / 2.0;
            assert!(mitte + 0.339 * b * FIGUR_MASS.0 <= b + 24.0);
            assert!(mitte - 0.41 * b * FIGUR_MASS.0 > -0.12 * b);
        }
    }
    #[test]
    fn spalte_auch_im_kleineren_fenster() {
        // width of the layout less the narrow menu and the edges, as in cbreite()
        let b = |w: f32, h: f32| figur_spalte(w / (h / 1000.0) - 104.0 - 20.0 - 28.0);
        assert_eq!(b(1920.0, 1080.0), Some(472.0));
        assert!(b(2180.0, 1376.0).is_some() && b(1920.0, 1200.0).is_some());
        assert_eq!(b(1400.0, 1000.0), None);
        // the menu unfolded (110 units more) in Fabian's window
        assert!(figur_spalte(2180.0 / 1.376 - 262.0).is_some_and(|b| b < 300.0));
        // the lower the window the less of him, never below the thighs, his head always the same size
        for platz in [400.0, 826.0, 930.0, 2000.0] {
            let (gr, l) = figur_lang(592.0, 826.0, platz);
            assert!((gr.y / l - 826.0).abs() < 0.1 && gr.y <= platz + 0.1 && l <= crate::figur::LANG, "{platz}: {gr} {l}");
        }
    }
}
