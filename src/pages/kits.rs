use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// The KIT window was opened once in this session (the first visit of the page opens it by itself).
static GEOEFFNET: AtomicBool = AtomicBool::new(false);

fn fenster_oeffnen(v: &mut View, c: &Career) {
    match crate::kitstudio::oeffnen() {
        Ok(()) => { crate::kitstudio::lage_setzen(c, true); v.toast(crate::inhalt::t("kit.fenster_offen"), true) }
        Err(e) => v.toast(&crate::tf!("kit.fenster_fehler", e), false),
    }
}

/// KIT (26.11.2026): the club's kits. The 3D view and the editor (PES Kit Studio) run in their own app window; this
/// page shows what was found (season, source, mapping, main kits with their combinations, ERROR / WARNING lines).
pub(super) fn kits_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let cl = c.club().clone();
    if !GEOEFFNET.swap(true, Ordering::Relaxed) {
        // previews (CALCIOM_PAGE) open no window; CALCIOM_KIT_SERVER=1 still starts the server (checks in a browser)
        if std::env::var(crate::id("CALCIOM_PAGE")).is_err() { fenster_oeffnen(v, c); }
        else if let Ok(s) = std::env::var(crate::id("CALCIOM_KIT_SERVER")) { if s == "2" { fenster_oeffnen(v, c); } else { let _ = crate::kitstudio::starten(); } } // roh
    }
    crate::kitstudio::lage_setzen(c, false);
    let scan = crate::kitstudio::scan_bereit(cl.id);

    // Windows: the view is embedded in this page, right of the menu over the whole width; until it has drawn its kits
    // the page shows a loader in the theme. Windows of CalcioM (dialogs, menus) hide it while they are open.
    if matches!(crate::kitstudio::anzeige(), crate::kitstudio::Anzeige::Laedt | crate::kitstudio::Anzeige::Eingebettet) {
        let r = Rect::new(x0() + 4.0, 56.0, cbreite(), hoehe() - 66.0);
        ui.card(r);
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0 - 24.0);
        let t = get_time() as f32;
        for i in 0..12 {
            let a = i as f32 / 12.0 * std::f32::consts::TAU;
            let f = (i as f32 / 12.0 - t * 1.1).rem_euclid(1.0);
            draw_circle(cx + a.cos() * 28.0, cy + a.sin() * 28.0, 5.0, alpha(Theme::akzent(), 0.12 + 0.88 * f));
        }
        ui.text_center(crate::inhalt::t("kit.lade_3d"), cx, cy + 74.0, 18.0, Theme::text2());
        let frei = v.modal == Modal::None && v.ds_frage == 0 && c.feiern.is_empty() && c.auslosungen.is_empty() && v.kontext.is_none() && v.verein_kontext.is_none();
        if frei {
            let k = crate::ui::px_je_einheit();
            let o = crate::ui::versatz();
            let rechteck = if crate::kitstudio::vollbild() {
                (0, 0, (screen_width() * screen_dpi_scale()).round() as i32, (screen_height() * screen_dpi_scale()).round() as i32)
            } else {
                (((r.x + o) * k).round() as i32, (r.y * k).round() as i32, (r.w * k).round() as i32, (r.h * k).round() as i32)
            };
            crate::kitstudio::platz(rechteck);
        }
        return;
    }
    let (l, r) = links_rechts();

    // left: the club and where its kits come from
    ui.card_titled(l, &cl.name, Theme::akzent());
    let jahr = crate::date::START_YEAR + c.world.season as i32;
    let quelle = match scan.as_ref().map(|s| s.quelle) {
        Some("kitserver") => crate::inhalt::t("kit.quelle.kitserver"), // roh
        Some("spiel") => crate::inhalt::t("kit.quelle.spiel"), // roh
        Some(_) => crate::inhalt::t("kit.quelle.keine"),
        None => crate::inhalt::t("kit.lese"),
    };
    let ordner = scan.as_ref().and_then(|s| s.ordner.as_ref().map(|p| p.display().to_string()).or_else(|| (s.quelle == "spiel").then(|| crate::inhalt::t("kit.ordner_spiel").to_string()))).unwrap_or_else(|| "–".into()); // roh
    let karte = scan.as_ref().and_then(|s| s.karte.as_ref().map(|(k, z, _)| format!("{} · {}", k.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), crate::tf!("kit.zeile", z)))).unwrap_or_else(|| "–".into()); // roh
    let zeilen = [
        (crate::inhalt::t("kit.info.saison"), crate::kitstudio::saison_kurz(jahr)),
        (crate::inhalt::t("kit.info.team"), cl.id.to_string()),
        (crate::inhalt::t("kit.info.quelle"), quelle.to_string()),
        (crate::inhalt::t("kit.info.karte"), karte),
        (crate::inhalt::t("kit.info.ordner"), ordner),
    ];
    for (i, (k, w)) in zeilen.iter().enumerate() {
        let yy = l.y + 66.0 + i as f32 * 32.0;
        ui.text(k, l.x + 16.0, yy, 16.0, Theme::text2());
        ui.text(&ui.fit(w, 16.0, l.w - 190.0), l.x + 170.0, yy, 16.0, Theme::text());
    }
    let y = l.y + 66.0 + zeilen.len() as f32 * 32.0 + 8.0;
    ui.paragraph(crate::inhalt::t("kit.erklaerung"), l.x + 16.0, y, 15.0, l.w - 32.0, Theme::text2());
    let by = l.y + l.h - 58.0;
    if ui.button(Rect::new(l.x + 16.0, by, 300.0, 40.0), crate::inhalt::t("kit.oeffnen"), true) { fenster_oeffnen(v, c); }
    if ui.button(Rect::new(l.x + 328.0, by, 220.0, 40.0), crate::inhalt::t("kit.neu_laden"), false) { crate::kitstudio::neu_lesen(cl.id); v.toast(crate::inhalt::t("kit.lese"), true); }
    if let Some(a) = crate::kitstudio::adresse() { ui.text(&crate::tf!("kit.adresse", a), l.x + 16.0, by - 12.0, 13.0, Theme::gedaempft()); }

    // right: main kits with their combinations, then the messages
    ui.card_titled(r, crate::inhalt::t("kit.liste"), Theme::gold());
    let mut y = r.y + 66.0;
    let Some(s) = scan else { ui.text(crate::inhalt::t("kit.lese"), r.x + 16.0, y, 16.0, Theme::text2()); return; };
    let haupt = s.hauptkits();
    if haupt.is_empty() { ui.text(crate::inhalt::t("kit.keine_kits"), r.x + 16.0, y, 16.0, Theme::problem()); y += 30.0; }
    for (h, n) in &haupt {
        if y > r.y + r.h * 0.55 { break; }
        rrect(r.x + 16.0, y - 15.0, 44.0, 20.0, 10.0, if h.starts_with('g') { Theme::achtung() } else { Theme::akzent() });
        ui.text_center(&h.to_uppercase(), r.x + 38.0, y, 13.0, if h.starts_with('g') { hex(0x111111) } else { Theme::auf_akzent() });
        ui.text_semi(&crate::kitstudio::bezeichnung(h), r.x + 72.0, y, 16.0, Theme::text());
        ui.text_right(&if *n == 1 { crate::inhalt::t("kit.kombination").to_string() } else { crate::tf!("kit.kombinationen", n) }, r.x + r.w - 16.0, y, 15.0, Theme::text2());
        y += 28.0;
    }
    y += 14.0;
    draw_rectangle(r.x + 16.0, y - 14.0, r.w - 32.0, 1.0, Theme::linie());
    ui.text_semi(crate::inhalt::t("kit.meldungen"), r.x + 16.0, y + 6.0, 15.0, Theme::text());
    y += 32.0;
    for (art, text) in &s.meldungen {
        if y > r.y + r.h - 20.0 { break; }
        let (marke, farbe) = match *art { "error" => ("ERROR", Theme::problem()), "warning" => ("WARNING", Theme::achtung()), _ => ("INFO", Theme::gut()) }; // roh
        ui.text_semi(marke, r.x + 16.0, y, 13.0, farbe);
        y = ui.paragraph(text, r.x + 104.0, y, 14.0, r.w - 120.0, Theme::text2()) + 6.0;
    }
}
