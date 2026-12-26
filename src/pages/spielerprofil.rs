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
            ui.title(&a, vx, ny + gw * 0.92, gw, if b.is_empty() { Theme::text() } else { Theme::akzent() });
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

pub(super) fn spielerprofil(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let sq = c.squad();
    let p = v.sel_player.filter(|&p| p < c.world.players.len()).unwrap_or(sq[0]);
    let mut pl = c.world.players[p].clone();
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
    buehne(sr, farbe);
    ui.rahmen(sr);
    let fg = WHITE;
    let ringx = breite() - 138.0;
    crate::ui::clip_setzen(Some(sr));
    crate::ui::ring(ringx, sy + 126.0 * k, 166.0 * k, 2.5, 1.0, alpha(WHITE, 0.18));
    crate::ui::clip_setzen(None);
    // the photos are small (128 pixels): never wider than 184. Without one the shirt stands alone, larger
    let (fx, fy, fr) = (x0() + 104.0, sy + 126.0 * k, 90.0 * k);
    let (hemd, nr) = trikot_von(c, p);
    let (vor, nach) = namen_teilen(&pl.name);
    let hat_foto = ui.portraet(Rect::new(fx - 96.0, sy + 8.0 * k, 192.0, 206.0 * k), pl.id);
    let tr = if hat_foto { Rect::new(x0() + 206.0, sy + 124.0 * k, 88.0, 90.0 * k) } else { Rect::new(x0() + 14.0, sy + 26.0 * k, 190.0, 190.0 * k) };
    crate::ui::trikot_buehne(ui, tr, &hemd, nr, c.trikot_eigen(pl.id).unwrap_or(&nach));
    // shirt name, number and boots for FL27 (spielerdetails.rs)
    if im_kader && pl.youth == 0 && c.feature("spieler_details") && ui.button_buehne(Rect::new(x0() + 202.0, sy + 84.0 * k, 108.0, 30.0 * k), crate::inhalt::t("ui.details.knopf"), false) { v.modal = Modal::Details(p); } // roh
    // the shirt number changes right here, only while a window is open (Fabian 24.11.); taken numbers are skipped
    if pl.team == c.own as i32 && c.in_window().is_some() {
        for (i, (t, d)) in [("−", -1), ("+", 1)].into_iter().enumerate() {
            if ui.button_buehne(Rect::new(tr.x + tr.w / 2.0 - 32.0 + i as f32 * 34.0, tr.y + tr.h + 4.0, 30.0, 22.0), t, false) { if let Err(e) = c.rueckennummer(p, d) { v.toast(&e, false); } }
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
    let oben = !hat_foto && pl.team == c.own as i32 && c.in_window().is_some();
    let zeile = Rect::new(x0() + 4.0, sy + if oben { 1.0 } else { 219.0 * k }, 200.0, if oben { 25.0 * k } else { 30.0 * k });
    // before the credit, whose click takes the whole picture
    foto_knoepfe(ui, v, c, p, zeile, malbar);
    if let Some((text, seite)) = &frei {
        ui.nachweise.borrow_mut().push((fr, text.clone()));
        if ui.info(fr) { *ui.tooltip.borrow_mut() = Some(text.clone()); }
        if ui.hit(fr) && seite.starts_with("https://commons.wikimedia.org/") { crate::update::oeffnen(seite); } // roh
    }
    if malbar {
        let warte = c.ki_fotos.contains(&pl.id);
        if ui.button_buehne(Rect::new(zeile.x + 102.0, zeile.y, 98.0, zeile.h), crate::inhalt::t(if warte { "ui.kifoto.wird_gemalt" } else { "ui.kifoto.neues_foto" }), false) && !warte { crate::kifoto::neu_malen(c, pl.id); }
    }
    let tx0 = x0() + 318.0;
    let platz = ringx - 150.0 - tx0;
    let (g1, g2) = (34.0 * k, 80.0 * k);
    let vb = if vor.is_empty() { 0.0 } else { ui.measure_title(&vor, g1) + 14.0 };
    let e = (platz / (vb + ui.measure_kursiv(&nach, g2)).max(1.0)).min(1.0);
    ui.title(&vor, tx0, sy + 102.0 * k, g1 * e, fg);
    ui.kursiv(&nach, tx0 + vb * e, sy + 102.0 * k, g2 * e, fg);
    let kp = pl.profil.koerper;
    let koerper = if kp[0] > 0 { crate::tf!("ui.seiten.cm_kg", kp[0], kp[1], tx(if kp[2] == 1 { "spp.fuss.links" } else { "spp.fuss.rechts" })) } else { crate::tf!("ui.seiten.groesse_gewicht_fuss", unbek) };
    let clubname = if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else if pl.team == -1 { crate::inhalt::t("ui.wort.vereinslos").into() } else { c.ruhestand_kurz(p) };
    // position in its line's colour, number, crest and club, age and body
    let iy = sy + 134.0 * k;
    let pt = pos_de(&pl.pos);
    let pb = ui.measure_semi(pt, 15.0) + 14.0;
    rrect(tx0, iy - 16.0, pb, 21.0, 4.0, lesbar(Theme::teil(&pl.pos), WHITE, 3.0));
    ui.text_semi(pt, tx0 + 7.0, iy, 15.0, fg);
    let mut ix = tx0 + pb + 10.0;
    if nr > 0 { let t = crate::tf!("liga.nummer", pl.no); ui.text_semi(&t, ix, iy, 17.0, fg); ix += ui.measure_semi(&t, 17.0) + 14.0; }
    if pl.team >= 0 { let cl = &c.world.clubs[pl.team as usize]; buehnen_wappen(ui, ix + 11.0, iy - 6.0, 12.0, cl, farbe); ix += 30.0; }
    let zeile = format!("{clubname} · {}", crate::tf!("as.ent.talent", pl.age, koerper)); // roh
    ui.text(&ui.fit(&zeile, 17.0, tx0 + platz - ix), ix, iy, 17.0, fg);
    // nationality, caps and standing with the national coach (nationalteams.rs), skin and hair colour from FL27's
    // appearance record (Fabian 25.11.): a colour dot and a word each
    let land = crate::nationen::name_anzeige(&c.world, pl.nat);
    let nat = if land.is_empty() { String::new() } else if let Some(st) = c.world.nat_status(p) { crate::tf!(&format!("ui.nt.status.{st}"), land, pl.profil.laenderspiele, pl.profil.nat_tore) } else { land };
    let iy = iy + 24.0 * k;
    let blass = alpha(fg, 0.88);
    ui.text(&nat, tx0, iy, 15.0, blass);
    let mut ix = tx0 + ui.measure(&nat, 15.0) + if nat.is_empty() { 0.0 } else { 18.0 };
    if let Some(l) = crate::gesichter::aussehen_von(pl.id) {
        let haar = if l.glatze() { crate::inhalt::t("ui.aussehen.glatze").to_string() } else { crate::inhalt::t(&format!("ui.aussehen.haar.{}", l.haar_stufe)).to_string() };
        for (wort, farbe) in [(crate::tf!("ui.aussehen.haut", crate::inhalt::t(&format!("ui.aussehen.haut.{}", l.haut))), crate::ui::haut_farbe(l.haut)), (crate::tf!("ui.aussehen.haar", haar), crate::ui::haar_farbe(l.haar))] {
            draw_circle(ix + 6.0, iy - 5.0, 6.5, alpha(fg, 0.7));
            draw_circle(ix + 6.0, iy - 5.0, 5.5, farbe);
            ui.text(&wort, ix + 17.0, iy, 15.0, blass);
            ix += 17.0 + ui.measure(&wort, 15.0) + 16.0;
        }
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
    let mut knopf = |ui: &mut Ui, text: &str, hell: bool| -> bool {
        let g = kh * 0.4;
        let b = ui.measure_semi(text, g) + kh * 0.72;
        if kx + b > rechts && kx > tx0 { kx = tx0; ky += kh + 6.0; }
        let r = Rect::new(kx, ky, b, kh);
        kx += b + 8.0;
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
            if let Some(le) = &pl.leihe { hinweis = crate::tf!("ui.seiten.verliehen_bis", le.rueckkehr()); }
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
        let laeuft = c.auftraege.iter().any(|x| !x.fertig && x.spieler == Some(p));
        let zweite = c.know_of(p) >= crate::regeln::f("scouting", "wissen.bericht_ab") / 100.0;
        let label = if laeuft { crate::inhalt::t("ui.auftrag.laeuft") } else if zweite { crate::inhalt::t("ui.auftrag.art.zweite") } else { tx("spp.k.scouten") };
        if knopf(ui, label, laeuft) && !laeuft {
            let belegt: Vec<String> = c.auftraege.iter().filter(|x| !x.fertig).map(|x| x.scout.clone()).collect();
            match c.scouts.iter().find(|s| !belegt.contains(&s.name)).map(|s| s.name.clone()) {
                Some(scout) => {
                    let art = if zweite { crate::auftraege::ZWEITE } else { crate::auftraege::BEOBACHTEN };
                    let x = crate::auftraege::Auftrag { art, scout, spieler: Some(p), ..Default::default() };
                    match c.auftrag_anlegen(x, 21) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
                }
                None => v.toast(crate::inhalt::t("ui.pages.alle_scouts_haben_schon_einen"), false),
            }
        }
        if knopf(ui, tx("spp.k.angebot"), true) { anfrage_oeffnen(v, c, p, false); return; }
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
    if pl.team >= 0 && knopf(ui, tx("spp.k.zum_verein"), false) { v.sel_club = Some(pl.team as usize); v.go(Page::Vereine); return; }
    if knopf(ui, crate::inhalt::t("ui.spp.mehr_aktionen"), false) { v.modal = Modal::Aktionen(p); }
    if !hinweis.is_empty() {
        // behind the last button when there is room, else as a line below
        let (hx, hy) = if ky + kh + 18.0 > sy + hoch || rechts - kx > ui.measure(&hinweis, 14.0) { (kx + 6.0, ky + kh / 2.0 + 5.0) } else { (tx0, ky + kh + 15.0) };
        ui.text_passend(&hinweis, hx, hy, 14.0, rechts - hx, 1, fg);
    }

    // ---- boxes: strength, playing style, squad status, market value, wage
    let (lo, hi) = c.anzeige_range(p);
    let stil = if pl.attrs.len() == 25 && (own || sicht >= 3) { tx_liste("spp.stil").get(pl.style as usize).copied().unwrap_or(unbek).to_string() } else { unbek.to_string() };
    let (marktwert, lohn) = (c.wert_text(p), c.lohn_text(p));
    // own players: the form bonus next to the strength (works in the match, not for good)
    let z = if own { crate::world::form_zuschlag(&pl) } else { 0.0 };
    let staerke = c.staerke_text(p);
    // "Contract until" needs a year, without a club it is only "Contract"
    let vertrag = (if pl.team < 0 { crate::inhalt::t("ui.vh.abschnitt.vertrag") } else { tx("spp.d.vertrag") }, c.vertrag_text(p));
    let kaesten = [(tx("spp.staerke"), staerke), (tx("spp.spielstil"), stil), (tx("spp.kaderstatus"), kaderstatus(c, p)),
        (tx("spp.marktwert"), marktwert.clone()), (tx("spp.gehalt"), if pl.team < 0 || crate::world::geldanzeige().woche { lohn.clone() } else { tx("spp.pro_jahr").replace("%1", &lohn) }),
        (vertrag.0, vertrag.1.clone()),
        (tx("spp.saison"), format!("{} {} · {} {}", tx("spp.k.tore"), pl.goals, tx("spp.k.spiele"), pl.apps))]; // roh
    // the strength in a ring on the stage; own players in form: with the form bonus, the base below
    let (rr, ry) = (72.0 * k, sy + 104.0 * k);
    let wert = (lo + hi) / 2.0 + z * crate::wertung::je_punkt((lo + hi) / 2.0);
    crate::ui::ring(ringx, ry, rr, 7.0, 1.0, alpha(WHITE, 0.25));
    crate::ui::ring(ringx, ry, rr, 7.0, (wert / 99.0).clamp(0.02, 1.0), WHITE);
    let zahl = if z != 0.0 { format!("{:.0}", crate::wertung::jetzt(&c.world.players[p])) } else { kaesten[0].1.clone() };
    let zg = if zahl.chars().count() > 3 { 38.0 } else { 68.0 } * k;
    ui.title_center(&zahl, ringx, ry + zg * 0.3, zg, WHITE);
    ui.text_center(kaesten[0].0, ringx, ry + 44.0 * k, 14.0, WHITE);
    schaetz_tipp(ui, c, p, Rect::new(ringx - rr, ry - rr, 2.0 * rr, 2.0 * rr));
    let im_spiel = if c.schaetz_hinweis(p).is_none() { crate::wertung::spiel_hinweis(&pl, &pl.pos) } else { None };
    let unter: Vec<String> = (z != 0.0).then(|| crate::tf!("ui.wellen.mit_zuschlag", &zahl, &kaesten[0].1)).into_iter().chain(im_spiel).collect();
    if !unter.is_empty() { ui.text_center(&unter.join(" · "), ringx, sy + 202.0 * k, 15.0, WHITE); }
    // how fresh and how well known the data is
    let stand = if own { tx("spp.stand_aktuell").to_string() } else { tx("spp.stand").replace("%1", &date::long(c.world.season, c.world.day)).replace("%2", &format!("{:.0}", c.know_of(p) * 100.0)) };
    ui.text_center(&ui.fit(&stand, 13.0, 260.0), ringx, sy + 224.0 * k, 13.0, blass);

    // ---- facts in one line
    let fy = sy + hoch + 18.0;
    let kw = (cbreite() + 4.0) / 6.0;
    for (i, (t, w)) in kaesten.iter().enumerate().skip(1) {
        let r = Rect::new(x0() + 4.0 + (i - 1) as f32 * kw, fy, kw - 8.0, 50.0);
        ui.rahmen(r);
        draw_rectangle(r.x, r.y, 1.0, r.h, Theme::linie());
        ui.text(t, r.x + 14.0, r.y + 15.0, 14.0, Theme::text2());
        let mut wx = r.x + 14.0;
        // the playing style is his role: its icon, the mouse shows how its value comes about
        if i == 1 && kaesten[1].1 != unbek {
            rollen_icon(pl.style, wx + 9.0, r.y + 36.0, lesbar(Theme::teil(&pl.pos), Theme::grund(), 4.0));
            wx += 26.0;
            // the sum names every ability: only when all are known
            if alle && ui.info(r) { rechnung(ui, &pl, crate::wertung::bewertet(&pl)); }
        }
        let g = (22.0 * (r.x + r.w - 4.0 - wx) / ui.measure_title(w, 22.0).max(1.0)).clamp(14.0, 22.0);
        ui.title(w, wx, r.y + 43.0, g, Theme::text());
    }

    let cy = fy + 66.0;
    let ch = hoehe() - cy - 46.0;
    ticker(ui, c, Rect::new(x0() + 4.0, hoehe() - 36.0, cbreite(), 32.0));
    match v.tab {
        0 => {
            let w = cbreite();
            let dw = (w * 0.285).clamp(318.0, 430.0);
            let (aw, luft) = (230.0, 28.0);
            let titel = |ui: &Ui, t: &str, x: f32| ui.title(t, x, cy + 22.0, 21.0, Theme::text());
            // positions: small pitch and suitability per position
            let a = Rect::new(x0() + 4.0, cy, aw, ch);
            ui.rahmen(Rect::new(a.x, a.y, a.w + 14.0, a.h));
            titel(ui, tx("spp.positionen"), a.x);
            let pf = Rect::new(a.x, a.y + 36.0, a.w, (ch * 0.32).clamp(110.0, 176.0));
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
            let eig = |k: usize| if pl.attrs.len() == 25 { crate::wertung::fl27_basis(&pl, crate::pesdb::POS[k]).unwrap_or(pl.ovr) } else { pl.ovr };
            ps.sort_by(|x, y| eig(*y).partial_cmp(&eig(*x)).unwrap());
            let zh = ((a.y + ch - ly - 34.0) / 6.0).clamp(20.0, 33.0);
            ui.text(tx("spp.eignung"), a.x, ly + 24.0, 13.0, Theme::text2());
            for (j, &k) in ps.iter().take(6).enumerate() {
                let y = ly + 32.0 + j as f32 * zh;
                draw_rectangle(a.x, y, a.w, 1.0, Theme::linie());
                let my = y + zh / 2.0;
                ui.text_semi(pos_de(crate::pesdb::POS[k]), a.x, my + 5.0, 14.0, lesbar(Theme::teil(crate::pesdb::POS[k]), Theme::grund(), 4.5));
                if alle || own {
                    ui.sterne(a.x + 56.0, my, profil_sterne(eig(k)), 7.0);
                    ui.title_right(&format!("{:.0}", eig(k)), a.x + a.w, my + 7.0, 20.0, Theme::text());
                } else { ui.text_right(unbek, a.x + a.w, my + 5.0, 14.0, Theme::gedaempft()); }
            }
            // abilities by group in three columns, the group's mean beside its name
            let bx = a.x + aw + luft;
            let sb = (w - aw - dw - 4.0 * luft) / 3.0;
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
                    if ix.iter().all(|&k| kennt[k]) { ui.title_right(&format!("{:.0}", mittel(&pl, ix).unwrap_or(0.0)), x + sb, y, 22.0, Theme::text()); }
                    draw_rectangle(x, y + 8.0, sb, 1.5, Theme::linie());
                    let mut yy = y + 8.0 + zh * 0.5;
                    // a narrow column has no room for the bar
                    let bb = if sb >= 205.0 { 42.0 } else { 0.0 };
                    for &k in ix {
                        let y = yy + 5.0;
                        ui.text(&ui.fit(crate::pesdb::attr_de_t()[k], 15.0, sb - 46.0 - if bb > 0.0 { bb + 8.0 } else { 0.0 }), x, y, 15.0, Theme::text());
                        if kennt[k] {
                            let gut = pl.attrs[k] >= 85.0;
                            if bb > 0.0 { ui.bar(x + sb - 46.0 - bb, y - 7.0, bb, 5.0, pl.attrs[k] / 99.0, if gut { Theme::gut() } else { Theme::text2() }); }
                            ui.text_right(&format!("{:.0}", pl.attrs[k]), x + sb, y, 16.0, if gut { Theme::gut() } else { Theme::text() });
                            // changed by the form: a small arrow, the base on hover
                            let d = pl.attrs[k].round() - basis.get(k).copied().unwrap_or(pl.attrs[k]).round();
                            if d != 0.0 {
                                let (fc, ax, r) = (if d > 0.0 { Theme::gut() } else { Theme::problem() }, x + sb - 33.0, if d > 0.0 { -2.0 } else { 2.0 });
                                draw_line(ax - 4.0, y - 5.0 - r, ax, y - 5.0 + r, 1.6, fc); draw_line(ax, y - 5.0 + r, ax + 4.0, y - 5.0 - r, 1.6, fc);
                                if ui.info(Rect::new(x, y - 14.0, sb, 18.0)) { *ui.tooltip.borrow_mut() = Some(crate::tf!("ui.wellen.basis_tip", format!("{:.0}", basis[k]), format!("{d:+.0}").replace('-', "−"))); }
                            }
                        } else { ui.text_right("?", x + sb, y, 15.0, Theme::gedaempft()); }
                        yy += zh;
                    }
                    spalte[s] = yy - zh * 0.5 + kz - 30.0;
                }
            }
            // player DNA: spider of the groups with their values, five bars, strengths and weaknesses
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
                    for z in 0..10 { draw_rectangle(x + z as f32 * 12.2, y + 5.0, 10.0, 8.0, if z < (w / 10.0).round() as usize { if w >= 75.0 { Theme::gut() } else if w >= 60.0 { Theme::achtung() } else { Theme::problem() } } else { Theme::ueberlagerung() }); }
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
                // player comparison by CalcioM (feature): ability groups and role values below, scrolls when it does not fit
                if vg_an(c) {
                    let y = y0 + 52.0 + n3 as f32 * 23.0;
                    let ra = Rect::new(d.x, y, d.w + 12.0, (d.y + d.h - y).max(40.0));
                    let s = bereich(ui, v, ra);
                    let ende = vg_profil(ui, v, &pl, &kennt, d.x, y + 16.0 - s, d.w - 4.0, f32::MAX);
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
                (tx("spp.spielstil").into(), kaesten[1].1.clone()),
                (tx("spp.marktwert").into(), marktwert.clone()),
                (vertrag.0.into(), vertrag.1.clone()),
            ];
            zeilen(ui, l, &z, 64.0);
            ui.text(tx("spp.robust_hinweis"), l.x + 14.0, l.y + l.h - 14.0, 13.0, Theme::gedaempft());
            ui.card_titled(r, tx("spp.charakter"), Theme::gold());
            let mut y = r.y + 64.0;
            if pl.ps.an && (own || sicht >= 3) {
                let typ = crate::mensch::typen(&pl).first().map(|t| crate::mensch::typ_name(t)).unwrap_or(crate::inhalt::t("gs.kontext.form.mittel"));
                for (t, w) in [(tx("spp.typ"), typ.to_string()), (tx("spp.rolle"), kaderstatus(c, p))] { ui.text(t, r.x + 14.0, y, 15.0, Theme::text2()); ui.text_semi(&w, r.x + 200.0, y, 16.0, Theme::text()); y += 26.0; }
                y += 6.0;
                for i in 0..10 {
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
            player_row_head(ui, l.x, l.y + 56.0, &[(tx("spp.t.saison"), 14.0), (tx("spp.t.verein"), 130.0), (tx("spp.t.spiele"), 430.0), (tx("spp.t.tore"), 510.0), (tx("spp.t.note"), 580.0), (crate::inhalt::t("ui.wv.laufbahn_kopf"), 650.0)]);
            // strength at a season's end with the change to the one before; for others only as exact as the scout knows
            let (olo, ohi) = c.anzeige_range(p);
            let (dlo, dhi) = (olo - crate::wertung::anzeige(&c.world.players[p]).round(), ohi - crate::wertung::anzeige(&c.world.players[p]).round());
            let st = &pl.profil.staerke;
            // the overall as chosen in the settings: FL27 or the CalcioM formula (kept for each season end)
            let wahl = |x: &(u32, u8, u8)| if crate::wertung::an() && x.2 > 0 { x.2 as f32 } else { crate::wertung::frueher(&pl, x.1 as f32) };
            let staerke = |s: u32, jetzt: Option<f32>| -> String {
                let Some(w) = jetzt.or_else(|| st.iter().find(|x| x.0 == s).map(|x| wahl(x))) else { return "–".into() };
                if dlo != dhi { return format!("{:.0}–{:.0}", w + dlo, w + dhi); }
                match st.iter().find(|x| x.0 + 1 == s) { Some(v) => format!("{w:.0} ({})", format!("{:+.0}", w - wahl(v)).replace('-', "−")), None => format!("{w:.0}") }
            };
            let mut stationen: Vec<(String, String, u16, u16, f32, String)> = pl.profil.laufbahn.iter().map(|(s, cl, a, g, n)| (date::season_label(*s), cl.clone(), *a, *g, *n, staerke(*s, None))).collect();
            stationen.push((crate::tf!("ui.seiten.laeuft", date::season_label(c.world.season)), clubname.clone(), pl.apps, pl.goals, pl.avg_rating(), staerke(c.world.season, Some(crate::wertung::anzeige(&c.world.players[p]).round()))));
            // before CalcioM: the real career up to summer 2026 (packs echte-vereinsgeschichte / echte-laufbahnen), oldest first
            let rs = crate::realdaten::spieler(pl.id);
            let mut echte: Vec<&crate::realdaten::Station> = rs.map(|r| r.stationen.iter().collect()).unwrap_or_default();
            echte.sort_by_key(|x| (x.von, x.bis.unwrap_or(9999)));
            let leihe = crate::inhalt::t("ui.real.leihe");
            let echt: Vec<(String, String, u16, u16, f32, String)> = echte.iter().map(|st| (match st.bis { Some(b) if b != st.von => format!("{}–{}", st.von, b), Some(_) => st.von.to_string(), None => format!("{}–", st.von) },
                if st.leihe { format!("{} ({leihe})", st.verein) } else { st.verein.clone() }, st.spiele.unwrap_or(0) as u16, st.tore.unwrap_or(0) as u16, 0.0, "–".to_string())).collect();
            let echt_leer = echt.is_empty();
            // which games the real numbers count: all competitions, league only or a mix
            let (alle, liga) = (echte.iter().any(|x| x.art == "alle"), echte.iter().any(|x| x.art == "liga"));
            let art = match (alle, liga) { (true, false) => Some("ui.real.alle"), (false, true) => Some("ui.real.liga"), (true, true) => Some("ui.real.gemischt"), _ => None };
            let (ges_sp, ges_to, mind) = crate::realdaten::gesamt(echte.iter().copied(), &pl.profil.laufbahn, (pl.apps, pl.goals));
            stationen.splice(0..0, echt);
            let la = Rect::new(l.x, l.y + 64.0, l.w, l.h - if echt_leer { 96.0 } else { 122.0 });
            let sl = bereich(ui, v, la);
            for (j, (s, cl, a, g, n, stk)) in stationen.iter().rev().enumerate() {
                let y = l.y + 84.0 + j as f32 * 26.0 - sl;
                ui.text(s, l.x + 14.0, y, 15.0, Theme::text2());
                let cl = ui.fit(cl, 15.0, 290.0);
                ui.text_semi(&cl, l.x + 130.0, y, 15.0, Theme::text());
                let leer = *a == 0 && *g == 0 && *n == 0.0; // a real station without numbers
                ui.text(&if leer { "–".into() } else { a.to_string() }, l.x + 430.0, y, 15.0, Theme::text());
                ui.text(&if leer { "–".into() } else { g.to_string() }, l.x + 510.0, y, 15.0, Theme::text());
                ui.text(&if *n > 0.0 { format!("{n:.2}") } else { "–".into() }, l.x + 580.0, y, 15.0, Theme::text());
                ui.text(stk, l.x + 650.0, y, 15.0, Theme::text());
            }
            bereich_ende(la, sl, l.y + 84.0 + stationen.len() as f32 * 26.0 - sl);
            if pl.profil.laufbahn.is_empty() && echt_leer { ui.paragraph(tx("spp.laufbahn_leer"), l.x + 14.0, l.y + l.h - 40.0, 14.0, l.w - 28.0, Theme::gedaempft()); }
            if !echt_leer {
                // career total: real seasons up to 2025-26, this save's finished ones and the running one
                let y = l.y + l.h - 40.0;
                let zahl = |n: u32| if mind { crate::tf!("ui.real.mind", n) } else { n.to_string() };
                ui.text_semi(&crate::inhalt::t("ui.real.gesamt"), l.x + 130.0, y, 15.0, Theme::text());
                ui.text_semi(&zahl(ges_sp), l.x + 430.0, y, 15.0, Theme::text());
                ui.text_semi(&zahl(ges_to), l.x + 510.0, y, 15.0, Theme::text());
                let fuss = match art { Some(k) => format!("{} · {}", crate::inhalt::t("ui.real.titel"), crate::inhalt::t(k)), None => crate::inhalt::t("ui.real.titel").to_string() };
                ui.text(&fuss, l.x + 14.0, l.y + l.h - 14.0, 12.0, Theme::gedaempft());
            }
            ui.card_titled(r, tx("spp.d.vertrag"), Theme::gold());
            let mut z: Vec<(String, String)> = vec![(vertrag.0.into(), vertrag.1.clone()), (tx("spp.gehalt").into(), lohn.clone()), (tx("spp.marktwert").into(), marktwert.clone())];
            if let Some(le) = &pl.leihe { z.push((crate::inhalt::t("dlg.punkt.leihe").into(), crate::tf!("ui.seiten.von_bis", c.world.clubs[le.von].name, le.rueckkehr()))); }
            z.extend(c.klausel_zeilen(p));
            // created by a live start without a source: his values are an estimate
            if pl.profil.live_geschaetzt { z.push((crate::inhalt::t("live.werte").into(), crate::inhalt::t("live.geschaetzt").into())); }
            // an agreed move (a real one of the live start, or a pre-contract): where to and when
            if let Some(v) = c.vorvertraege.iter().find(|v| v.pid == p) {
                let wann = if v.ab > 0 { crate::date::long(v.ab / crate::date::SEASON_DAYS, v.ab % crate::date::SEASON_DAYS) } else { crate::inhalt::t("live.kuenftig.sommer").to_string() };
                z.push((crate::inhalt::t("live.kuenftig.kopf").into(), crate::tf!("live.kuenftig.profil", c.world.clubs[v.nach].name.clone(), wann)));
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
        ui.text_right(&c.staerke_text(q), rr.x + rr.w - 14.0, rr.y + 27.0, 18.0, Theme::skala((lo + hi) / 2.0));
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
