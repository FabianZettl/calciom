//! The person's own player photo (eigenfoto.rs): the buttons on the profile, the file dialog and the preview window.
use super::*;
use crate::eigenfoto::{einpassen, laden, Lage, Vorlage};

/// A picked picture: for which career and player, where it sits, and the portrait drawn from it.
struct Wahl { karriere: String, id: u32, v: Vorlage, lage: Lage, bild: Option<(Lage, image::RgbaImage, Option<crate::ui::Foto>)>, maus: Option<Vec2> }
type Antwort = Option<Result<Vorlage, &'static str>>;
thread_local! {
    static WAHL: std::cell::RefCell<Option<Wahl>> = const { std::cell::RefCell::new(None) };
    static DIALOG: std::cell::RefCell<Option<(String, u32, std::sync::mpsc::Receiver<Antwort>)>> = const { std::cell::RefCell::new(None) };
}

/// "Upload photo" and, with an own photo, "Reset photo" in the row `r`. `geteilt`: half the row stays free for "New photo".
pub(super) fn foto_knoepfe(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize, r: Rect, geteilt: bool, auf_buehne: bool) {
    let knopf = |ui: &mut Ui, r: Rect, t: &str| if auf_buehne { ui.button_buehne(r, t, false) } else { ui.button(r, t, false) };
    let id = c.world.players[p].id;
    let hat = crate::eigenfoto::hat(c, id);
    let b = if hat || geteilt { (r.w - 4.0) / 2.0 } else { r.w };
    if knopf(ui, Rect::new(r.x, r.y, b, r.h), crate::inhalt::t("ui.eigenfoto.hochladen")) && DIALOG.with(|d| d.borrow().is_none()) {
        // the picture is read beside the dialog, so a big one does not hold up the page
        let (tx, rx) = std::sync::mpsc::channel();
        let datei = crate::fl27::bild_dialog();
        std::thread::spawn(move || { let _ = tx.send(datei.recv().ok().flatten().map(|p| laden(&p))); });
        DIALOG.with(|d| *d.borrow_mut() = Some((c.save_name.clone(), id, rx)));
    }
    if hat && knopf(ui, Rect::new(r.x + b + 4.0, r.y, b, r.h), crate::inhalt::t("ui.eigenfoto.zuruecksetzen")) {
        match crate::eigenfoto::zuruecksetzen(c, id) {
            Ok(()) => { ui.bilder_neu(); v.toast(crate::inhalt::t("ui.eigenfoto.zurueck"), true); }
            Err(e) => v.toast(&crate::tf!("ui.eigenfoto.fehler", e), false),
        }
    }
    let da = DIALOG.with(|d| d.borrow().as_ref().and_then(|x| match x.2.try_recv() { Ok(a) => Some(a), Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(None), _ => None }));
    let Some(a) = da else { return };
    let Some((karriere, id, _)) = DIALOG.with(|d| d.borrow_mut().take()) else { return };
    match a { Some(Ok(b)) if karriere == c.save_name => foto_oeffnen(v, c, id, b), Some(Err(k)) => v.toast(crate::inhalt::t(k), false), _ => {} }
}
/// The preview window with a picture for the player of this id.
pub fn foto_oeffnen(v: &mut View, c: &Career, id: u32, b: Vorlage) {
    let Some(p) = c.world.players.iter().position(|x| x.id == id) else { return };
    WAHL.with(|w| *w.borrow_mut() = Some(Wahl { karriere: c.save_name.clone(), id, v: b, lage: Lage::default(), bild: None, maus: None }));
    v.modal = Modal::Foto(p);
}

/// The preview: the portrait as FL27 gets it and as CalcioM shows it, zoom and shift by slider, button, mouse or wheel.
pub fn foto_modal(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize) {
    let t = crate::inhalt::t;
    let Some(mut w) = WAHL.with(|w| w.borrow_mut().take()).filter(|w| w.karriere == c.save_name && c.world.players.get(p).is_some_and(|x| x.id == w.id)) else { v.modal = Modal::None; return };
    let r = Rect::new(x0() + cbreite() / 2.0 - 410.0, hoehe() / 2.0 - 250.0, 820.0, 500.0);
    let club = c.world.players[p].team.max(0) as usize;
    ui.card_titled(r, &crate::tf!("ui.eigenfoto.titel", c.world.players[p].name.clone()), club_color(c, club).0);
    let feld = Rect::new(r.x + 24.0, r.y + 84.0, 256.0, 256.0);
    // mouse: drag the picture, zoom with the wheel
    crate::controller::liste(ui, feld, 0, 0, 0, 0);
    let rad = crate::controller::rollt(ui, feld);
    if rad != 0.0 { w.lage.zoom += 5 * rad.signum() as i32; }
    if is_mouse_button_down(MouseButton::Left) && !ui.pad.an {
        if ui.hover(feld) && w.maus.is_none() && is_mouse_button_pressed(MouseButton::Left) { w.maus = Some(ui.mouse); }
        // two units of the window are one pixel of the portrait; what is left over waits for the next frame
        if let Some(m) = &mut w.maus { let d = ((ui.mouse - *m) / 2.0).trunc(); w.lage.x += d.x as i32; w.lage.y += d.y as i32; *m += d * 2.0; }
    } else { w.maus = None; }
    let sx = r.x + 524.0;
    for (i, (name, wert, von, bis, schritt)) in [("ui.eigenfoto.zoom", &mut w.lage.zoom, 50, 400, 5), ("ui.eigenfoto.seitlich", &mut w.lage.x, -64, 64, 1), ("ui.eigenfoto.hoehe", &mut w.lage.y, -64, 64, 1)].into_iter().enumerate() {
        let y = r.y + 84.0 + i as f32 * 82.0;
        ui.text(t(name), sx, y + 4.0, 15.0, Theme::text2());
        *wert -= schritt * ui.button_halten(Rect::new(sx, y + 14.0, 36.0, 32.0), "−");
        *wert += schritt * ui.button_halten(Rect::new(sx + 236.0, y + 14.0, 36.0, 32.0), "+");
        *wert = (*wert).clamp(von, bis);
        if let Some(n) = ui.slider(Rect::new(sx + 54.0, y + 18.0, 164.0, 24.0), *wert, von, bis) { *wert = n; }
    }
    if w.bild.as_ref().is_none_or(|b| b.0 != w.lage) {
        let b = einpassen(&w.v, w.lage);
        // through the finished file, so the preview shows what the compression leaves
        let tex = crate::ui::foto_aus(&crate::kifoto::dds_dxt5(&b));
        w.bild = Some((w.lage, b, tex));
    }
    ui.text_semi("FL27", feld.x, r.y + 70.0, 15.0, Theme::text()); // roh
    ui.text_semi("CalcioM", feld.x + 280.0, r.y + 70.0, 15.0, Theme::text()); // roh
    rrect(feld.x, feld.y, feld.w, feld.h, 6.0, Theme::knopf());
    if let Some((_, _, Some(f))) = &w.bild {
        draw_texture_ex(&f.0, feld.x, feld.y, WHITE, DrawTextureParams { dest_size: Some(vec2(feld.w, feld.h)), ..Default::default() });
        crate::ui::foto_zeichnen(f, crate::ui::FotoArt::Kreis(feld.x + 372.0, feld.y + 92.0, 90.0));
    }
    let mut y = r.y + 366.0;
    if w.v.deckend { y = ui.paragraph(t("ui.eigenfoto.ohne_alpha"), r.x + 24.0, y, 14.0, r.w - 48.0, Theme::achtung()) + 2.0; }
    ui.paragraph(t("ui.eigenfoto.hinweis"), r.x + 24.0, y, 14.0, r.w - 48.0, Theme::text2());
    let ab = ui.button(Rect::new(r.x + r.w - 384.0, r.y + r.h - 54.0, 170.0, 40.0), t("st.abbrechen"), false) || is_key_pressed(KeyCode::Escape);
    if ui.button(Rect::new(r.x + r.w - 204.0, r.y + r.h - 54.0, 180.0, 40.0), t("ui.eigenfoto.uebernehmen"), true) {
        let bild = w.bild.take().map(|b| b.1).unwrap_or_else(|| einpassen(&w.v, w.lage));
        v.modal = Modal::None;
        match crate::eigenfoto::speichern(c, w.id, &bild) {
            Ok(d) => { ui.foto_neu(w.id, d); v.toast(t("ui.eigenfoto.fertig"), true); }
            Err(e) => v.toast(&crate::tf!("ui.eigenfoto.fehler", e), false),
        }
        return;
    }
    if ab { v.modal = Modal::None; return; }
    WAHL.with(|x| *x.borrow_mut() = Some(w));
}
