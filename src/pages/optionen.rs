use super::*;

thread_local! { static FOTO_DIALOG: std::cell::RefCell<Option<std::sync::mpsc::Receiver<Option<std::path::PathBuf>>>> = const { std::cell::RefCell::new(None) }; }
/// "Own photo folder" (fotoordner.rs): pick, remove, and how many photos were found and matched.
fn foto_ordner(ui: &mut Ui, v: &mut View, x: f32, y: f32, w: f32) {
    use crate::fotoordner::{ordner, setzen, stand, Stand};
    let t = crate::inhalt::t;
    let da = ordner();
    ui.text_semi(t("ui.fotoordner.titel"), x, y, 17.0, Theme::text());
    if ui.button(Rect::new(x, y + 10.0, 162.0, 32.0), t("ui.fotoordner.waehlen"), false) && FOTO_DIALOG.with(|d| d.borrow().is_none()) { FOTO_DIALOG.with(|d| *d.borrow_mut() = Some(crate::fl27::ordner_dialog("CalcioM"))); }
    if da.is_some() && ui.button(Rect::new(x + 168.0, y + 10.0, 162.0, 32.0), t("ui.fotoordner.entfernen"), false) { setzen(None); }
    let antwort = FOTO_DIALOG.with(|d| d.borrow().as_ref().and_then(|rx| match rx.try_recv() { Ok(a) => Some(a), Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(None), _ => None }));
    if let Some(a) = antwort {
        FOTO_DIALOG.with(|d| *d.borrow_mut() = None);
        match a { Some(p) if p.is_dir() => setzen(Some(p)), Some(_) => v.toast(t("ui.fotoordner.fehlt"), false), None => {} }
    }
    let (zeile, farbe) = match stand() {
        Stand::Aus => (t("ui.fotoordner.hinweis").to_string(), Theme::text2()),
        Stand::Liest => (t("ui.fotoordner.liest").to_string(), Theme::text2()),
        Stand::OrdnerFehlt => (t("ui.fotoordner.fehlt").to_string(), Theme::achtung()),
        Stand::PaketFehlt => (t("ui.fotoordner.ohne_paket").to_string(), Theme::achtung()),
        Stand::Da { fotos: 0, .. } => (t("ui.fotoordner.leer").to_string(), Theme::achtung()),
        Stand::Da { fotos, spieler } => (crate::tf!("ui.fotoordner.stand", fotos, spieler), Theme::text2()),
    };
    ui.paragraph(&zeile, x, y + 58.0, 13.0, w, farbe);
}

// ================================================================ Optionen
pub(super) fn optionen(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // Fabian 23.11.: one area per topic instead of everything on one card
    let t = crate::inhalt::t;
    let mut reiter = vec![t("ui.einst.reiter.spielstand"), t("ui.einst.reiter.anzeige"), t("ui.einst.reiter.klang"), t("ui.einst.reiter.spiel"), t("ui.einst.reiter.fl27"), t("ui.einst.reiter.features"), t("ui.einst.reiter.pakete")];
    if crate::handy::AKTIV { reiter.push(t("ui.einst.reiter.handy")); }
    let rfi_reiter = reiter.len();
    reiter.push(t("ui.einst.reiter.rfi"));
    // the supporters always come last, whatever tabs come before them
    let supporter_reiter = reiter.len();
    reiter.push(t("ui.einst.reiter.supporter"));
    tabs(ui, v, &reiter);
    let r = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    match v.tab {
        n if n == supporter_reiter => supporter(ui, v, r),
        n if n == rfi_reiter => rfi::gameplay(ui, v, r),
        0 => {
            ui.card_titled(r, t("ui.einst.reiter.spielstand"), Theme::akzent());
    ui.text(&crate::tf!("ui.pages.gespeichert_wird_in", c.save_path().display()), r.x + 16.0, r.y + 64.0, 16.0, Theme::text2());
    ui.text(crate::inhalt::t("ui.pages.autosave"), r.x + 16.0, r.y + 100.0, 16.0, Theme::text2());
    if let Some(a) = ui.segment(Rect::new(r.x + 16.0, r.y + 112.0, 300.0, 36.0), &[crate::inhalt::t("ui.pages.autosave.montags"), crate::inhalt::t("ui.pages.autosave.taeglich"), crate::inhalt::t("ui.pages.autosave.monatlich")], c.autosave as usize) { c.autosave = a as u8; c.save_gemeldet(); }
    if ui.button_gold(Rect::new(r.x + 16.0, r.y + 164.0, 240.0, 44.0), crate::inhalt::t("ui.pages.jetzt_sichern")) { match c.save() { Ok(_) => v.toast(crate::inhalt::t("ui.pages.gesichert"), true), Err(e) => v.toast(&crate::tf!("ui.pages.fehler_beim_sichern", e), false) } }
            // rename, second copy, back to the start screen (also to load another career)
            ui.text_semi(t("ui.spielstand.name"), r.x + 16.0, r.y + 250.0, 17.0, Theme::text());
            let nr = Rect::new(r.x + 16.0, r.y + 262.0, 360.0, 40.0);
            let mut name = v.name_neu.clone().unwrap_or_else(|| c.save_name.clone());
            if ui.hit(nr) && v.name_neu.is_none() { v.name_neu = Some(c.save_name.clone()); }
            ui.input(nr, &mut name, v.name_neu.is_some(), "");
            if v.name_neu.is_some() { v.name_neu = Some(name.clone()); }
            if ui.button(Rect::new(r.x + 390.0, r.y + 264.0, 180.0, 36.0), t("ui.spielstand.umbenennen"), false) {
                match c.umbenennen(&name) { Ok(()) => { v.name_neu = None; v.toast(&crate::tf!("ui.spielstand.umbenannt", c.save_name.clone()), true); } Err(e) => v.toast(&e, false) }
            }
            let laeuft = KOPIE.lock().unwrap().is_some();
            if ui.button(Rect::new(r.x + 16.0, r.y + 320.0, 260.0, 40.0), t(if laeuft { "ui.spielstand.kopie_laeuft" } else { "ui.spielstand.kopie" }), laeuft) && !laeuft {
                match c.kopie() { Ok((n, rx)) => { *KOPIE.lock().unwrap() = Some(rx); v.toast(&crate::tf!("ui.spielstand.kopie_angelegt", n), true); } Err(e) => v.toast(&e, false) }
            }
            if laeuft {
                use std::sync::atomic::Ordering::Relaxed;
                let (f, g) = (crate::fl27::FORT_FERTIG.load(Relaxed), crate::fl27::FORT_GESAMT.load(Relaxed));
                if g > 0 { ui.bar(r.x + 290.0, r.y + 334.0, 300.0, 10.0, f as f32 / g as f32, Theme::akzent()); }
                let fertig = KOPIE.lock().unwrap().as_ref().and_then(|rx| rx.try_recv().ok());
                if let Some(e) = fertig { *KOPIE.lock().unwrap() = None; match e { Ok(_) => v.toast(t("ui.spielstand.kopie_fertig"), true), Err(e) => v.toast(&e, false) } }
            }
            ui.paragraph(t("ui.spielstand.kopie_hinweis"), r.x + 16.0, r.y + 384.0, 13.0, 600.0, Theme::text2());
            if ui.button_gold(Rect::new(r.x + 16.0, r.y + 430.0, 320.0, 44.0), t("ui.spielstand.zum_start")) { v.zum_start = true; }
            // logs for a bug report in one archive, the folder opened right away
            if ui.button(Rect::new(r.x + 360.0, r.y + 434.0, 280.0, 36.0), t("ui.diagnose.knopf"), false) {
                match crate::fl27::diagnose_paket() { Ok(p) => { v.toast(&crate::tf!("ui.diagnose.fertig", p.display()), true); if let Some(d) = p.parent() { crate::update::oeffnen(&d.display().to_string()); } } Err(e) => v.toast(&e, false) }
            }
            ui.paragraph(t("ui.spielstand.zum_start_hinweis"), r.x + 16.0, r.y + 494.0, 13.0, 600.0, Theme::text2());
            // a slim world backup for new careers (only the database), off unless switched on
            let schlank = crate::fl27::sicherung_schlank();
            if ui.button(Rect::new(r.x + 16.0, r.y + 520.0, 420.0, 34.0), t("ui.sicherung.schlank"), schlank) { crate::fl27::sicherung_schlank_setzen(!schlank); }
            ui.paragraph(t("ui.sicherung.schlank_hinweis"), r.x + 450.0, r.y + 528.0, 13.0, 460.0, Theme::text2());
            // bug report with the text shown first, and the anonymous statistics, off unless switched on (bericht.rs)
            if ui.button(Rect::new(r.x + 660.0, r.y + 434.0, 240.0, 36.0), t("ui.bericht.knopf"), false) { crate::bericht::zeigen(); }
            let stat = crate::bericht::statistik_an();
            if ui.button(Rect::new(r.x + 16.0, r.y + 568.0, 420.0, 34.0), t("ui.bericht.statistik"), stat) { crate::bericht::statistik_setzen(!stat); }
            ui.paragraph(t("ui.bericht.statistik_hinweis"), r.x + 450.0, r.y + 576.0, 13.0, 460.0, Theme::text2());
        }
        1 => {
            ui.card_titled(r, t("ui.einst.reiter.anzeige"), Theme::akzent());
            // taller than the page: it scrolls below the title band
            let ra = innen(r);
            let sr = bereich(ui, v, ra);
            let r = Rect::new(r.x, r.y - sr, r.w, r.h);
    ui.text_semi(crate::inhalt::t("ui.pages.thema"), r.x + 16.0, r.y + 64.0, 17.0, Theme::text());
    if let Some(t) = ui.segment(Rect::new(r.x + 16.0, r.y + 82.0, 580.0, 38.0), &[crate::inhalt::t("ui.pages.sonntag_hell"), crate::inhalt::t("ui.pages.flutlicht_dunkel"), crate::inhalt::t("ui.pages.oled_schwarz")], v.thema) {
        v.thema = t;
        let _ = std::fs::create_dir_all(save_dir());
        let _ = std::fs::write(theme_file(), THEMEN[t]);
    }
    // the controller's signs, or no controller at all (Fabian 22.12.)
    ui.text_semi(t("ui.pad.titel"), r.x + 640.0, r.y + 64.0, 17.0, Theme::text());
    if let Some(k) = ui.segment(Rect::new(r.x + 640.0, r.y + 82.0, 330.0, 38.0), &[t("ui.pad.automatisch"), "Xbox", "PlayStation", t("ui.pad.aus")], crate::controller::wahl() as usize) { // roh
        crate::controller::wahl_setzen(k as u8);
        let _ = std::fs::create_dir_all(save_dir());
        let _ = std::fs::write(controller_file(), k.to_string());
    }
    // on a matchday the competition's colours (Fabian 24.11.), on other days light or dark as chosen
    ui.text_semi(crate::inhalt::t("ui.thema.spieltag"), r.x + 16.0, r.y + 154.0, 17.0, Theme::text());
    if let Some(t) = ui.segment(Rect::new(r.x + 16.0, r.y + 172.0, 580.0, 38.0), &[crate::inhalt::t("ui.thema.immer_gleich"), crate::inhalt::t("ui.thema.wettbewerb")], c.thema_wettbewerb as usize) { c.thema_wettbewerb = t == 1; }
    ui.text_semi(crate::inhalt::t("optionen.sprache"), r.x + 16.0, r.y + 474.0, 17.0, Theme::text());
    // Fabian 26.11.: Spanish and French as well; their own names, so everyone finds theirs (in the order of SPRACHEN)
    let sprachen = [crate::inhalt::t("sprache.de"), crate::inhalt::t("sprache.en"), "Español", "Français", "Italiano", "Ελληνικά", "Português"]; // roh
    // seven names: as wide as they need, but never into the wage choice at r.x + 640
    let breite = ((sprachen.iter().map(|s| ui.measure(s, 19.0)).fold(0.0f32, f32::max) + 12.0) * sprachen.len() as f32 + 6.0 * (sprachen.len() - 1) as f32).clamp(580.0, 608.0);
    if let Some(t) = ui.segment(Rect::new(r.x + 16.0, r.y + 492.0, breite, 38.0), &sprachen, crate::inhalt::sprache() as usize) {
        let s = crate::inhalt::SPRACHEN[t];
        crate::inhalt::sprache_setzen(s);
        c.world.pokale_benennen();
        let _ = std::fs::create_dir_all(save_dir());
        let _ = std::fs::write(sprache_file(), s.code());
    }
    ui.text_semi(crate::inhalt::t("ui.akzent.titel"), r.x + 16.0, r.y + 244.0, 17.0, Theme::text());
    // crest, default blue, or an own colour (Fabian 23.11.: let users adjust it themselves)
    let modus = if c.akzent_wappen { 0 } else if eigener_akzent().is_some() { 2 } else { 1 };
    if let Some(t) = ui.segment(Rect::new(r.x + 16.0, r.y + 262.0, 580.0, 38.0), &[crate::inhalt::t("ui.akzent.wappen"), crate::inhalt::t("ui.akzent.standard"), crate::inhalt::t("ui.akzent.eigene")], modus) {
        c.akzent_wappen = t == 0;
        if t == 1 { akzent_setzen(None); } else if t == 2 && eigener_akzent().is_none() { akzent_setzen(Some(0x38bdf8)); }
    }
    if modus == 2 || (!c.akzent_wappen && eigener_akzent().is_some()) {
        const FARBEN: [u32; 12] = [0x38bdf8, 0x2563eb, 0x7c3aed, 0xdb2777, 0xdc2626, 0xea580c, 0xd97706, 0x65a30d, 0x16a34a, 0x0d9488, 0x475569, 0x111827];
        for (k, &f) in FARBEN.iter().enumerate() {
            let b = Rect::new(r.x + 16.0 + k as f32 * 36.0, r.y + 314.0, 30.0, 30.0);
            rrect(b.x, b.y, b.w, b.h, 15.0, hex(f));
            if eigener_akzent() == Some(f) { rrect_line(b.x - 3.0, b.y - 3.0, b.w + 6.0, b.h + 6.0, 18.0, Theme::text()); }
            if ui.hit(b) { akzent_setzen(Some(f)); }
        }
        let hr = Rect::new(r.x + 460.0, r.y + 310.0, 160.0, 38.0);
        let mut h = v.name_neu.clone().filter(|s| s.starts_with('#')).unwrap_or_else(|| format!("#{:06x}", eigener_akzent().unwrap_or(0)));
        // a click starts an empty field (Fabian 23.11.: typing or pasting onto the old code gave nothing valid)
        if ui.hit(hr) { h = "#".into(); v.name_neu = Some(h.clone()); }
        ui.input(hr, &mut h, v.name_neu.as_deref().map_or(false, |s| s.starts_with('#')), crate::id("#rrggbb"));
        if v.name_neu.as_deref().map_or(false, |s| s.starts_with('#')) {
            h = format!("#{}", h.chars().filter(|c| c.is_ascii_hexdigit()).take(6).collect::<String>());
            if let Ok(x) = u32::from_str_radix(&h[1..], 16).ok().filter(|_| h.len() == 7).ok_or(()) { akzent_setzen(Some(x)); v.name_neu = None; } else { v.name_neu = Some(h); }
        }
    }
    // the UI scale (75–150 %), saved for every start
    ui.text_semi(crate::inhalt::t("ui.skala.titel"), r.x + 16.0, r.y + 384.0, 17.0, Theme::text());
    let stufen = [0.75f32, 0.9, 1.0, 1.15, 1.3, 1.5];
    let namen: Vec<String> = stufen.iter().map(|s| format!("{:.0} %", s * 100.0)).collect();
    let nr: Vec<&str> = namen.iter().map(|s| s.as_str()).collect();
    let jetzt = stufen.iter().position(|s| (s - crate::ui::ui_skala()).abs() < 0.01).unwrap_or(2);
    if let Some(k) = ui.segment(Rect::new(r.x + 16.0, r.y + 402.0, 580.0, 38.0), &nr, jetzt) {
        crate::ui::ui_skala_setzen(stufen[k]);
        let _ = std::fs::create_dir_all(save_dir());
        let _ = std::fs::write(skala_file(), format!("{}", stufen[k]));
    }
    // the text size (jibibi 03.12.): only the letters grow, also where the interface size stops (Steam Deck)
    ui.text_semi(crate::inhalt::t("ui.textgroesse.titel"), r.x + 640.0, r.y + 384.0, 17.0, Theme::text());
    let stufen = [1.0f32, 1.15, 1.3];
    let namen: Vec<String> = stufen.iter().map(|s| format!("{:.0} %", s * 100.0)).collect();
    let nr: Vec<&str> = namen.iter().map(|s| s.as_str()).collect();
    let jetzt = stufen.iter().position(|s| (s - crate::ui::text_groesse()).abs() < 0.01).unwrap_or(0);
    if let Some(k) = ui.segment(Rect::new(r.x + 640.0, r.y + 402.0, 330.0, 38.0), &nr, jetzt) {
        crate::ui::text_groesse_setzen(stufen[k]);
        let _ = std::fs::create_dir_all(save_dir());
        let _ = std::fs::write(textgroesse_file(), format!("{}", stufen[k]));
    }
    // photo zoom (Joacoo 21.12.: minifaces looked small in their frames); lower it if a face pack gets cut off
    ui.text_semi(crate::inhalt::t("ui.fotozoom.titel"), r.x + 640.0, r.y + 154.0, 17.0, Theme::text());
    let stufen = [1.0f32, 1.1, 1.2, 1.35, 1.5];
    let namen: Vec<String> = stufen.iter().map(|s| format!("{:.0} %", s * 100.0)).collect();
    let nr: Vec<&str> = namen.iter().map(|s| s.as_str()).collect();
    let jetzt = stufen.iter().position(|s| (s - crate::ui::foto_zoom()).abs() < 0.01).unwrap_or(2);
    if let Some(k) = ui.segment(Rect::new(r.x + 640.0, r.y + 172.0, 330.0, 38.0), &nr, jetzt) {
        crate::ui::foto_zoom_setzen(stufen[k]);
        let _ = std::fs::create_dir_all(save_dir());
        let _ = std::fs::write(fotozoom_file(), format!("{}", stufen[k]));
    }
    ui.paragraph(t("ui.fotozoom.hinweis"), r.x + 640.0, r.y + 226.0, 13.0, 330.0, Theme::text2());
    foto_ordner(ui, v, r.x + 640.0, r.y + 270.0, (r.w - 656.0).min(620.0));
    // the radar of the abilities (user wish 22.12.): the same switch as Settings › Features
    ui.text_semi(t("ui.radar.titel"), r.x + 16.0, r.y + 756.0, 17.0, Theme::text());
    if let Some(k) = ui.segment(Rect::new(r.x + 16.0, r.y + 770.0, 580.0, 38.0), &["CalcioM", t("ui.radar.klassisch")], c.feature("spinne_fl27") as usize) { c.set_feature("spinne_fl27", k == 1); } // roh
    // the app's font (Fabian 30.12.), beside it a font per competition (29.12., schriften.rs)
    ui.text_semi(t("ui.grundschrift.titel"), r.x + 16.0, r.y + 846.0, 17.0, Theme::text());
    if let Some(k) = ui.segment(Rect::new(r.x + 16.0, r.y + 864.0, 580.0, 38.0), &["Barlow", "Sofia Sans Condensed"], crate::schriften::sofia() as usize) { // roh
        crate::schriften::sofia_setzen(k == 1);
        let _ = std::fs::create_dir_all(save_dir());
        let _ = std::fs::write(grundschrift_file(), if k == 1 { "sofia" } else { "barlow" }); // roh
    }
    ui.text_semi(t("ui.wettbewerbsschrift.titel"), r.x + 640.0, r.y + 756.0, 17.0, Theme::text());
    if let Some(k) = ui.segment(Rect::new(r.x + 640.0, r.y + 770.0, 330.0, 38.0), &[t("ui.features.an"), t("ui.features.aus")], !crate::schriften::an() as usize) {
        crate::schriften::setzen(k == 0);
        let _ = std::fs::create_dir_all(save_dir());
        let _ = std::fs::write(schrift_file(), if k == 0 { "1" } else { "0" });
    }
    let unten = ui.paragraph(t("ui.wettbewerbsschrift.hinweis"), r.x + 640.0, r.y + 824.0, 13.0, (r.w - 656.0).min(620.0), Theme::text2());
    // the overall shown (wertung::Skala); the CalcioM formula belongs to the player comparison (Fabian 04.12.):
    // choosing it switches that feature on
    {
        use crate::wertung::Skala;
        let skalen = [(Skala::CalcioM, t("ui.einst.gesamtwert.calciom")), (Skala::Fl27, t("ui.einst.gesamtwert.fl27")), (Skala::Untere, t("ui.einst.gesamtwert.untere"))];
        let namen: Vec<&str> = skalen.iter().map(|x| x.1).collect();
        ui.text_semi(t("ui.einst.gesamtwert"), r.x + 16.0, r.y + 674.0, 17.0, Theme::text());
        if let Some(k) = ui.segment(Rect::new(r.x + 16.0, r.y + 692.0, 580.0, 38.0), &namen, skalen.iter().position(|x| x.0 == crate::wertung::skala()).unwrap_or(0)) {
            crate::wertung::speichern(skalen[k].0);
            if k == 0 { c.set_feature("spielervergleich", true); } // roh
        }
        let hinweis = if crate::wertung::skala() == Skala::Fl27 { "ui.einst.gesamtwert.hinweis_fl27" } else if crate::wertung::untere() { "ui.einst.gesamtwert.hinweis_untere" } else { "ui.einst.gesamtwert.hinweis" };
        ui.paragraph(t(hinweis), r.x + 640.0, r.y + 684.0, 13.0, (r.w - 656.0).min(620.0), Theme::text2());
    }
    // money (TicTac 15.12.): wages per week instead of a year, and another currency at a fixed rate; display only, the game counts in euros
    let mut g = crate::world::geldanzeige();
    let alt = g;
    ui.text_semi(t("ui.lohn.titel"), r.x + 640.0, r.y + 474.0, 17.0, Theme::text());
    if let Some(k) = ui.segment(Rect::new(r.x + 640.0, r.y + 492.0, 330.0, 38.0), &[t("ui.lohn.jahr"), t("ui.lohn.woche")], g.woche as usize) { g.woche = k == 1; }
    ui.text_semi(t("ui.geld.waehrung"), r.x + 16.0, r.y + 564.0, 17.0, Theme::text());
    let namen = ["€ EUR", "£ GBP", "$ USD", "CHF"]; // roh
    if let Some(k) = ui.segment(Rect::new(r.x + 16.0, r.y + 582.0, 580.0, 38.0), &namen, g.waehrung) { g.waehrung = k; }
    if g.waehrung > 0 {
        let w = g.waehrung;
        ui.text(&crate::tf!("ui.geld.kurs", format!("{:.2} {}", g.kurse[w], crate::world::WAEHRUNGEN[w].0)), r.x + 640.0, r.y + 606.0, 16.0, Theme::text());
        // in cents, never zero
        if ui.button(Rect::new(r.x + 860.0, r.y + 584.0, 50.0, 36.0), "−", false) { g.kurse[w] = (g.kurse[w] * 100.0 - 1.0).round().max(1.0) / 100.0; } // roh
        if ui.button(Rect::new(r.x + 920.0, r.y + 584.0, 50.0, 36.0), "+", false) { g.kurse[w] = (g.kurse[w] * 100.0 + 1.0).round() / 100.0; } // roh
    }
    ui.paragraph(t("ui.geld.hinweis"), r.x + 16.0, r.y + 636.0, 13.0, 600.0, Theme::text2());
    if g != alt {
        crate::world::geldanzeige_setzen(g);
        let _ = std::fs::create_dir_all(save_dir());
        let _ = std::fs::write(geld_file(), g.text());
    }
            bereich_ende(ra, sr, unten.max(r.y + 902.0));
        }
        2 => {
            ui.card_titled(r, t("ui.einst.reiter.klang"), Theme::akzent());
    ui.text_semi(crate::inhalt::t("ui.klang.titel"), r.x + 16.0, r.y + 64.0, 17.0, Theme::text());
    let stufen = [crate::id("aus"), crate::id("leise"), crate::id("normal")];
    let jetzt = stufen.iter().position(|s| (klang_wert(s) - ui.lautstaerke).abs() < 0.01).unwrap_or(1);
    if let Some(k) = ui.segment(Rect::new(r.x + 16.0, r.y + 78.0, 380.0, 34.0), &[crate::inhalt::t("ui.klang.aus"), crate::inhalt::t("ui.klang.leise"), crate::inhalt::t("ui.klang.normal")], jetzt) {
        ui.lautstaerke = klang_wert(stufen[k]);
        let _ = std::fs::create_dir_all(save_dir());
        let _ = std::fs::write(klang_file(), stufen[k]);
        ui.play(crate::id("bestaetigt"));
    }
    // background music (musik.rs): a radio stream or YouTube playlist, pasted from the clipboard; paused during a match
    {
        let url = crate::musik::url();
        let (mpv, ytdlp) = crate::musik::programme();
        ui.text_semi(crate::inhalt::t("ui.musik.titel"), r.x + 16.0, r.y + 140.0, 17.0, Theme::text());
        if ui.button(Rect::new(r.x + 16.0, r.y + 154.0, 300.0, 34.0), crate::inhalt::t("ui.musik.einfuegen"), false) {
            let neu = macroquad::miniquad::window::clipboard_get().unwrap_or_default().trim().to_string();
            if neu.starts_with(crate::id("http")) { crate::musik::setzen(&neu); ui.play(crate::id("bestaetigt")); } else { v.toast(crate::inhalt::t("ui.musik.keine_url"), false); }
        }
        if ui.button(Rect::new(r.x + 328.0, r.y + 154.0, 120.0, 34.0), crate::inhalt::t("ui.klang.aus"), url.is_empty()) { crate::musik::setzen(""); }
        if !url.is_empty() && ui.button(Rect::new(r.x + 460.0, r.y + 154.0, 150.0, 34.0), crate::inhalt::t("ui.musik.weiter"), false) { crate::musik::weiter(); }
        let zeile = if !mpv { crate::inhalt::t("ui.musik.ohne_mpv").to_string() }
            else if url.is_empty() { crate::inhalt::t("ui.musik.hinweis").to_string() }
            else if crate::musik::ist_youtube(&url) && !ytdlp { crate::inhalt::t("ui.musik.ohne_ytdlp").to_string() }
            else { crate::tf!("ui.musik.spielt", ui.fit(&url, 13.0, r.w - 500.0)) };
        ui.paragraph(&zeile, r.x + 624.0, r.y + 156.0, 13.0, r.w - 640.0, if mpv { Theme::text2() } else { Theme::achtung() });
        // music volume, saved for every start (Fabian 24.11.)
        ui.text_semi(crate::inhalt::t("ui.musik.lautstaerke"), r.x + 16.0, r.y + 222.0, 17.0, Theme::text());
        let laut = crate::musik::lautstaerke().round() as i32;
        if let Some(n) = ui.slider(Rect::new(r.x + 24.0, r.y + 236.0, 360.0, 24.0), laut, 0, 100) { crate::musik::lautstaerke_setzen(n as f32); }
        ui.text(&format!("{laut} %"), r.x + 400.0, r.y + 254.0, 15.0, Theme::text2());
    }
        }
        3 => {
            ui.card_titled(r, t("ui.einst.reiter.spiel"), Theme::akzent());
    // FC-26 wish: what AI clubs may do with our players
    if ui.button(Rect::new(r.x + 16.0, r.y + 280.0, 360.0, 34.0), crate::inhalt::t(if c.ohne_ki_vorvertraege { "ui.einst.ki_vv_aus" } else { "ui.einst.ki_vv_an" }), !c.ohne_ki_vorvertraege) { c.ohne_ki_vorvertraege = !c.ohne_ki_vorvertraege; }
    if ui.button(Rect::new(r.x + 390.0, r.y + 280.0, 360.0, 34.0), crate::inhalt::t(if c.ohne_ki_klauseln { "ui.einst.ki_kl_aus" } else { "ui.einst.ki_kl_an" }), !c.ohne_ki_klauseln) { c.ohne_ki_klauseln = !c.ohne_ki_klauseln; }
    // moves between two AI clubs (luismás 22.12.)
    ui.text_semi(t("ui.kitransfers.titel"), r.x + 16.0, r.y + 344.0, 17.0, Theme::text());
    if let Some(k) = ui.segment(Rect::new(r.x + 16.0, r.y + 358.0, 560.0, 34.0), &[t("ui.kitransfers.0"), t("ui.kitransfers.1"), t("ui.kitransfers.2")], c.ki_transfers.min(2) as usize) { c.ki_transfers = k as u8; }
    ui.paragraph(t("ui.kitransfers.info"), r.x + 16.0, r.y + 410.0, 13.0, (r.w - 32.0).min(900.0), Theme::text2());
    // the summer window of this season shut for everyone (t2-ecom, Discord 26.11.)
    let zu = c.world.sommerfenster_aus == Some(c.world.season);
    if ui.button(Rect::new(r.x + 16.0, r.y + 558.0, 420.0, 34.0), crate::inhalt::t(if zu { "ui.einst.sommerfenster_aus" } else { "ui.einst.sommerfenster_an" }), zu) { c.world.sommerfenster_aus = if zu { None } else { Some(c.world.season) }; }
    // market-value era: the game's values or an inflated modern market (prices and values; wages stay)
    ui.text_semi(crate::inhalt::t("ui.aera.titel"), r.x + 16.0, r.y + 490.0, 17.0, Theme::text());
    let stufen = [100u32, 150, 220];
    let jetzt = stufen.iter().position(|&s| s == if c.marktwert_aera == 0 { 100 } else { c.marktwert_aera }).unwrap_or(0);
    if let Some(i) = ui.segment(Rect::new(r.x + 16.0, r.y + 504.0, 560.0, 34.0), &[crate::inhalt::t("ui.aera.klassisch"), crate::inhalt::t("ui.aera.heute"), crate::inhalt::t("ui.aera.modern")], jetzt) {
        c.marktwert_aera = stufen[i];
        crate::world::WERT_AERA.store(stufen[i], std::sync::atomic::Ordering::Relaxed);
        c.world.update_values();
    }
    ui.text_semi(crate::inhalt::t("ui.tempo.titel"), r.x + 16.0, r.y + 214.0, 17.0, Theme::text());
    if let Some(k) = ui.segment(Rect::new(r.x + 16.0, r.y + 228.0, 560.0, 34.0), &[crate::inhalt::t("ui.tempo.sofort"), crate::inhalt::t("ui.tempo.zuegig"), crate::inhalt::t("ui.tempo.realistisch")], c.verhandlungstempo.min(2) as usize) { c.verhandlungstempo = k as u8; }
    ui.text_semi(crate::inhalt::t("ui.kaderregel.titel"), r.x + 16.0, r.y + 64.0, 17.0, Theme::text());
    if let Some(k) = ui.segment(Rect::new(r.x + 16.0, r.y + 78.0, 300.0, 34.0), &[crate::inhalt::t("ui.kaderregel.an"), crate::inhalt::t("ui.kaderregel.aus")], (!c.kaderregeln) as usize) { if (k == 0) != c.kaderregeln { c.kaderregeln_setzen(k == 0); } }
    ui.text_semi(crate::inhalt::t("ui.pages.co_trainer_uebernimmt"), r.x + 16.0, r.y + 144.0, 17.0, Theme::text());
    let mut x = r.x + 16.0;
    for (i, (label, on)) in [(crate::inhalt::t("aktion.aufstellung"), c.co_lineup), (crate::inhalt::t("status.training"), c.co_training), (crate::inhalt::t("md.ui.presse.verlauf"), c.co_press)].iter().enumerate() {
        if ui.button(Rect::new(x, r.y + 158.0, 220.0, 36.0), &format!("{} {}", label, if *on { "✓" } else { "" }), *on) {
            match i { 0 => c.co_lineup = !on, 1 => c.co_training = !on, _ => c.co_press = !on }
        }
        x += 232.0;
    }
        }
        4 => {
    let r2 = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card_titled(r2, crate::inhalt::t("ui.pages.football_life_2027"), Theme::gold());
    let mut on = c.fl27_erlaubt;
    if ui.button(Rect::new(r2.x + 16.0, r2.y + 48.0, 240.0, 34.0), if on { crate::inhalt::t("ui.pages.spielstart_erlaubt") } else { crate::inhalt::t("ui.pages.spielstart_erlaubt_2") }, on) { on = !on; c.fl27_erlaubt = on; }
    let live = c.db_live;
    if ui.button(Rect::new(r2.x + 268.0, r2.y + 48.0, 290.0, 34.0), if live { crate::inhalt::t("ui.pages.datenbank_live_mitschreiben") } else { crate::inhalt::t("ui.pages.datenbank_live_mitschreiben_2") }, live) { c.db_live = !live; }
    // BlankState222's start_stamina module (installed by the user): CalcioM writes the start fitness for it
    if ui.button(Rect::new(r2.x + 16.0, r2.y + 90.0, 420.0, 34.0), crate::inhalt::t(if c.start_stamina { "ui.fl27.start_stamina_an" } else { "ui.fl27.start_stamina_aus" }), c.start_stamina) { c.start_stamina = !c.start_stamina; }
    // direct and quick start are one switch (Fabian 26.11.): FL27 starts into the match and stays open between matches
    if ui.button(Rect::new(r2.x + 450.0, r2.y + 90.0, 300.0, 34.0), crate::inhalt::t(if c.direktstart { "ui.fl27.direktstart_an" } else { "ui.fl27.direktstart_aus" }), c.direktstart) { c.direktstart = !c.direktstart; }
    let auto = c.fl27_auto_ende;
    if ui.button(Rect::new(r2.x + 570.0, r2.y + 48.0, 320.0, 34.0), if auto { crate::inhalt::t("ui.pages.fl27_nach_dem_abpfiff_beenden") } else { crate::inhalt::t("ui.pages.fl27_nach_dem_abpfiff_beenden_2") }, auto) { c.fl27_auto_ende = !auto; }
    // right column under „Rückbau“: the career database after the match, and presets still lying in the game folder
    // "career database off after the match" is no switch any more: sider.ini always goes back after the match (Fabian 26.11.)
    let liegen: Vec<&str> = crate::fl27::VORGABEN.iter().copied().filter(|n| crate::fl27::sider().join(crate::id("flw")).join(n).exists()).collect();
    if !liegen.is_empty() && !v.fl27_laeuft {
        ui.paragraph(&crate::tf!("ui.fl27.vorgaben_liegen", liegen.len()), r2.x + r2.w - 260.0, r2.y + 148.0, 13.0, 244.0, Theme::achtung());
        if ui.button(Rect::new(r2.x + r2.w - 260.0, r2.y + 186.0, 244.0, 34.0), crate::inhalt::t("ui.fl27.vorgaben_entfernen"), false) {
            match crate::fl27::vorgaben_schreiben(&crate::fl27::sider(), None, None, None, None) { Ok(_) => { c.vorgaben_gesetzt.clear(); v.toast(crate::inhalt::t("ui.fl27.vorgaben_zurueck"), true) } Err(e) => v.toast(&e, false) }
        }
    }
    let s = crate::fl27::sider();
    let ok = |b: bool| if b { crate::id("ok") } else { crate::id("fehlt") };
    let welt = c.welt().join("common/etc/pesdb/PlayerAssignment.bin").exists();
    let ini = std::fs::read_to_string(s.join("sider.ini")).unwrap_or_default();
    let zeile = !c.fl27_cpk.is_empty() && ini.lines().any(|l| l.trim_start().starts_with("cpk.root") && l.contains(&format!("\\{}\"", c.fl27_cpk)));
    let module = crate::fl27::MODULE.iter().filter(|(rel, _)| std::fs::read_to_string(s.join(rel)).map(|t| crate::fl27::von_uns(&t)).unwrap_or(false)).count(); // roh
    let mut lines = vec![
        crate::tf!("ui.pages.spielordner_und_welt_datenbank", ok(welt)),
        crate::tf!("ui.pages.karriere_zeile_in_sider_ini", if zeile { crate::inhalt::t("ui.wort.aktiv") } else { crate::inhalt::t("ui.pages.noch_nicht_eingerichtet") }, module),
        if cfg!(windows) { crate::tf!("ui.pages.speicher_direkt", crate::fl27::freischalten_hinweis()) } else { crate::tf!("ui.pages.speicher_helfer", if crate::fl27::helfer_pfad().exists() { crate::inhalt::t("ui.wort.gebaut") } else { crate::inhalt::t("ui.wort.fehlt") }, crate::fl27::freischalten_hinweis()) },
        crate::tf!("ui.pages.original_sicherung", if c.karriere_dir().join("original/inhalt.json").exists() { crate::inhalt::t("ui.wort.vorhanden") } else { crate::inhalt::t("ui.pages.wird_beim_ersten_start_angelegt") }),
        if c.db_zuletzt.is_empty() { crate::inhalt::t("ui.pages.zuletzt_geschrieben_noch_nicht").to_string() } else { c.db_zuletzt.clone() },
    ];
    // a quiet line only: without it the matches run as before
    if crate::fl27::schreiben_verweigert() { lines.insert(3, crate::inhalt::t("ui.fl27.zugriff_windows").to_string()); }
    else if c.feature("gegner_fl27") && !crate::livetaktik::bereit() { lines.insert(3, crate::inhalt::t("ui.fl27.gegner_live.helfer").to_string()); } // roh
    let mut y = r2.y + 152.0;
    for l in lines { y = ui.paragraph(&l, r2.x + 16.0, y, 15.0, r2.w - 300.0, Theme::text2()) + 2.0; }
    if cfg!(unix) {
        ui.text_semi(crate::inhalt::t("ui.fl27.startweg"), r2.x + 16.0, y + 22.0, 16.0, Theme::text());
        let w = [0, 1, 2, 3, 4].map(|i| crate::inhalt::t(["ui.fl27.startweg.0", "ui.fl27.startweg.1", "ui.fl27.startweg.2", "ui.fl27.startweg.3", "ui.fl27.startweg.4"][i]));
        if let Some(i) = ui.segment(Rect::new(r2.x + 16.0, y + 34.0, 700.0, 34.0), &w, crate::fl27::startweg()) { crate::fl27::startweg_setzen(i); }
    }
    if cfg!(windows) {
        let an = crate::fl27::launcher_ueberspringen();
        if ui.button(Rect::new(r2.x + 16.0, y + 12.0, 420.0, 34.0), crate::inhalt::t(if an { "ui.fl27.ohne_launcher_an" } else { "ui.fl27.ohne_launcher_aus" }), an) { crate::fl27::launcher_ueberspringen_setzen(!an); }
        ui.paragraph(crate::inhalt::t("ui.fl27.ohne_launcher_info"), r2.x + 16.0, y + 64.0, 13.0, r2.w - 300.0, Theme::text2());
    }
    if ui.button(Rect::new(r2.x + r2.w - 260.0, r2.y + 48.0, 244.0, 34.0), crate::inhalt::t("ui.pages.rueckbau_karriere_aus_fl27"), false) {
        let k = c.karriere_dir();
        let cpk = c.fl27_cpk.clone();
        let r = crate::fl27::sider_ini_anwenden(&k, &s, |t| Ok(crate::fl27::sider_ini_rueckbau(t, &cpk))).and_then(|_| crate::fl27::vorgaben_schreiben(&s, None, None, None, None));
        match r { Ok(_) => { c.vorgaben_gesetzt.clear(); v.toast(crate::inhalt::t("ui.pages.karriere_zeile_und_vorgaben_entfernt"), true) } Err(e) => v.toast(&e, false) }
    }
        }
        5 => {
            // Fabian 25.11.: whole feature areas on or off, also in a running save; off = the world runs on with defaults
            ui.card_titled(r, t("ui.einst.reiter.features"), Theme::akzent());
            let ra = innen(r);
            let sr = bereich(ui, v, ra);
            let r = Rect::new(r.x, r.y - sr, r.w, r.h);
            let y = ui.paragraph(t("ui.features.hinweis"), r.x + 16.0, r.y + 56.0, 13.0, r.w - 32.0, Theme::text2());
            let y = schalter(ui, v, c, r, y);
            // "I'm staying" (Fabian 23.12.): no job offers until then; also an answer to an offer in the inbox
            let mut y = y;
            if !c.fired {
                y += 8.0;
                let jetzt = c.bleibt_saisons();
                ui.text_semi(t("ui.bleiben.titel"), r.x + 16.0, y + 14.0, 16.0, Theme::text());
                let info = if jetzt == 0 { t("ui.bleiben.info").to_string() } else { crate::tf!("ui.bleiben.aktiv", c.bleibt_datum()) };
                ui.text(&info, r.x + 16.0, y + 32.0, 12.0, Theme::text2());
                if let Some(k) = ui.segment(Rect::new(r.x + 16.0, y + 44.0, 640.0, 34.0), &[t("ui.bleiben.0"), t("ui.bleiben.1"), t("ui.bleiben.2")], jetzt.min(2) as usize) { c.bleiben_zusagen(k as u32); }
                y += 84.0;
            }
            // how much drama (Fabian 29.11.): Realistisch is the new default
            let y = y + 8.0;
            ui.text_semi(t("ui.drama.titel"), r.x + 16.0, y + 14.0, 16.0, Theme::text());
            ui.text(t("ui.drama.info"), r.x + 16.0, y + 32.0, 12.0, Theme::text2());
            if let Some(k) = ui.segment(Rect::new(r.x + 16.0, y + 44.0, 520.0, 34.0), &[t("ui.drama.0"), t("ui.drama.1"), t("ui.drama.2")], c.drama.min(2) as usize) { c.drama = k as u8; }
            // injury frequency (Discord 22.12.), for every club of the world; the line explains the chosen level
            let y = y + 92.0;
            let stufen = crate::verletzungen::VERLETZUNG_STUFEN;
            let jetzt = stufen.iter().position(|&s| s == c.world.verletzungen).unwrap_or(1);
            ui.text_semi(t("ui.verlh.titel"), r.x + 16.0, y + 14.0, 16.0, Theme::text());
            ui.text(t(&format!("ui.verlh.info.{}", stufen[jetzt])), r.x + 16.0, y + 32.0, 12.0, Theme::text2());
            if let Some(k) = ui.segment(Rect::new(r.x + 16.0, y + 44.0, 520.0, 34.0), &stufen.map(|s| t(&format!("ui.verlh.{s}"))), jetzt) { c.world.verletzungen = stufen[k]; }
            let y = y + 92.0;
            ui.text_semi(t("ui.enttempo.titel"), r.x + 16.0, y + 14.0, 16.0, Theme::text());
            ui.text(t("ui.enttempo.info"), r.x + 16.0, y + 32.0, 12.0, Theme::text2());
            if let Some(k) = ui.segment(Rect::new(r.x + 16.0, y + 44.0, 520.0, 34.0), &[t("ui.enttempo.0"), t("ui.enttempo.1"), t("ui.enttempo.2"), t("ui.enttempo.3")], c.tempo.min(3) as usize) { c.tempo = k as u8; }
            // AI pass photos for academy graduates (kifoto.rs): optional, a one-off download nobody gets unasked
            let y = y + 92.0;
            ui.text_semi(t("ui.kifoto.titel"), r.x + 16.0, y + 14.0, 16.0, Theme::text());
            ui.paragraph(t("ui.kifoto.info"), r.x + 16.0, y + 34.0, 12.0, r.w - 32.0, Theme::text2());
            let knopf = Rect::new(r.x + 16.0, y + 84.0, 240.0, 34.0);
            if crate::kifoto::laedt() {
                let gb = |b: u64| format!("{:.1}", b as f64 / 1e9);
                ui.text(&crate::tf!("ui.kifoto.laedt", gb(crate::kifoto::geladen()), gb(crate::kifoto::MODELL_GROESSE)), knopf.x, knopf.y + 22.0, 14.0, Theme::text());
            } else if crate::kifoto::werkzeug().is_some() {
                ui.text(t("ui.kifoto.bereit"), knopf.x, knopf.y + 22.0, 14.0, Theme::text());
                if ui.button(Rect::new(knopf.x + 420.0, knopf.y, 140.0, 34.0), t("ui.kifoto.entfernen"), false) { crate::kifoto::entfernen(); }
            } else {
                if ui.button(knopf, t("ui.kifoto.laden"), false) { crate::kifoto::installieren(); }
                if let Some(e) = crate::kifoto::ladefehler() { ui.text(&crate::tf!("ui.kifoto.fehler", e), knopf.x + 256.0, knopf.y + 22.0, 13.0, Theme::achtung()); }
            }
            let hoch = crate::tv::einstellung(ui, v, r.x + 16.0, knopf.y + 58.0, r.w - 32.0);
            bereich_ende(ra, sr, knopf.y + 58.0 + hoch);
        }
        7 if crate::handy::AKTIV => {
            ui.card_titled(r, t("ui.einst.reiter.handy"), Theme::akzent());
    // phone access (konzepte/mobile-ansicht.md): switch, address, pairing code with QR, paired phones
    {
        let hr = Rect::new(r.x + 16.0, r.y + 50.0, 364.0, 60.0);
        let an = crate::handy::an();
        if ui.button(Rect::new(hr.x, hr.y + 14.0, 170.0, 34.0), crate::inhalt::t(if an { "ui.handy.an" } else { "ui.handy.aus" }), an) { crate::handy::setzen(!an); }
        if let Some((adr, code, verbunden)) = crate::handy::info() {
            ui.text_semi(&code, hr.x + 184.0, hr.y + 40.0, 26.0, Theme::akzent());
            if verbunden { ui.text(crate::inhalt::t("ui.handy.verbunden"), hr.x + 290.0, hr.y + 38.0, 13.0, Theme::gut()); }
            let url = format!("{adr}?c={code}");
            ui.text(&crate::tf!("ui.handy.hinweis", adr.clone()), r.x + 16.0, r.y + 130.0, 12.0, Theme::text2());
            if let Ok(q) = qrcode::QrCode::new(url.as_bytes()) {
                let farben = q.to_colors();
                let n = q.width();
                let px = 3.0;
                let (qx, qy) = (r.x + 420.0, r.y + 60.0);
                draw_rectangle(qx - 6.0, qy - 6.0, n as f32 * px + 12.0, n as f32 * px + 12.0, hex(0xffffff));
                for (i, f) in farben.iter().enumerate() { if *f == qrcode::Color::Dark { draw_rectangle(qx + (i % n) as f32 * px, qy + (i / n) as f32 * px, px, px, hex(0x000000)); } }
            }
        }
        let g = crate::handy::geraete();
        if !g.is_empty() {
            ui.text(&crate::tf!("ui.handy.geraete", g.iter().map(|x| x.name.clone()).collect::<Vec<_>>().join(", ")), hr.x, hr.y + 4.0, 12.0, Theme::text2());
            if ui.button(Rect::new(hr.x + 184.0 + 0.0, hr.y - 30.0, 180.0, 26.0), crate::inhalt::t("ui.handy.entfernen"), false) { crate::handy::geraete_speichern(&[]); }
        }
    }
        }
        _ => pakete(ui, v, r),
    }
}
/// Einstellungen › Features: the presets, then the switches in their groups (schalter.rs). Returns the lower edge.
fn schalter(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect, y: f32) -> f32 {
    use crate::schalter as s;
    let t = crate::inhalt::t;
    let mut y = y;
    // the presets as cards, the one the career matches marked
    let aktiv = c.preset_aktiv();
    let eigenes_an = |v: &View, c: &Career| v.eigenes_preset.as_ref().is_some_and(|e| c.eigenes_aktiv(e));
    let karten = s::PRESETS.len() + v.eigenes_preset.is_some() as usize;
    let kb = (r.w - 32.0 - (karten - 1) as f32 * 12.0) / karten as f32;
    let info = |i: usize| t(&format!("ui.preset.{}.info", s::preset_name(i))); // roh
    let kh = 48.0 + (0..karten).map(|i| ui.wrap(info(i), 13.0, kb - 28.0).len()).max().unwrap_or(1) as f32 * 18.0;
    for i in 0..karten {
        let k = Rect::new(r.x + 16.0 + i as f32 * (kb + 12.0), y, kb, kh);
        let an = if i == s::EIGENES { eigenes_an(v, c) } else { aktiv == Some(i) };
        rrect(k.x, k.y, k.w, k.h, 10.0, if an { Theme::wahl() } else { Theme::linie() });
        rrect(k.x + 2.0, k.y + 2.0, k.w - 4.0, k.h - 4.0, 9.0, if an { Theme::wahl_grund() } else if ui.hover(k) { Theme::erhoehung() } else { Theme::flaeche() });
        ui.text_semi(t(&format!("ui.preset.{}", s::preset_name(i))), k.x + 14.0, k.y + 26.0, 17.0, Theme::text());
        ui.paragraph(info(i), k.x + 14.0, k.y + 48.0, 13.0, kb - 28.0, Theme::text2());
        if ui.hit(k) && !an { v.preset_vorher = Some(match &v.eigenes_preset { Some(e) if i == s::EIGENES => c.eigenes_anwenden(e), _ => c.preset_anwenden(i) }); ui.play(crate::id("klick")); }
    }
    y += kh + 12.0;
    let meins = eigenes_an(v, c);
    let stand = match if meins { Some(s::EIGENES) } else { c.preset_aktiv() } { Some(i) => crate::tf!("ui.preset.aktiv", t(&format!("ui.preset.{}", s::preset_name(i)))), None => t("ui.preset.eigene").to_string() }; // roh
    ui.text_semi(&stand, r.x + 16.0, y + 22.0, 16.0, Theme::text());
    if v.preset_vorher.is_some() && ui.button(Rect::new(r.x + 356.0, y, 180.0, 34.0), t("ui.preset.zurueck"), false) { if let Some(x) = v.preset_vorher.take() { c.preset_zurueck(&x); } }
    if !meins && ui.button(Rect::new(r.x + r.w - 548.0, y, 220.0, 34.0), t("ui.preset.speichern"), false) {
        let e = c.eigenes_preset();
        match e.speichern(&s::Eigenes::datei()) { Ok(()) => { v.eigenes_preset = Some(e); v.toast(t("ui.preset.gespeichert"), true); } Err(f) => v.toast(&f, false) }
    }
    // the search over the switches; the space bar belongs to the field while it has the focus (v.market_focus)
    let sf = Rect::new(r.x + r.w - 16.0 - 300.0, y, 300.0, 34.0);
    if ui.hit(sf) { v.market_focus = true; } else if ui.clicked { v.market_focus = false; }
    let fokus = v.market_focus;
    ui.input(sf, &mut v.schalter_suche, fokus, t("ui.preset.suche"));
    y += 50.0;
    // elementary features this career switched off before they lost their switch
    let alt = c.elementar_aus();
    if !alt.is_empty() {
        let namen: Vec<&str> = alt.iter().map(|f| t(&s::teil_key(f))).collect();
        if ui.button(Rect::new(r.x + r.w - 196.0, y, 180.0, 34.0), t("ui.preset.elementar_an"), false) { for f in &alt { c.set_feature(f, true); } }
        y = ui.paragraph(&crate::tf!("ui.preset.elementar", namen.join(", ")), r.x + 16.0, y + 16.0, 13.0, r.w - 236.0, Theme::text2()).max(y + 40.0) + 8.0;
    }
    let suche = !v.schalter_suche.trim().is_empty();
    let mut treffer = 0;
    // groups with a master switch (Fabian 2.12.): On/Off switches the whole group, Mixed only shows a mix
    for (g, (name, alle)) in s::FEATURE_GRUPPEN.iter().enumerate() {
        let zeigen: Vec<&s::Schalter> = alle.iter().filter(|x| x.passt(&v.schalter_suche)).collect();
        if zeigen.is_empty() { continue; }
        treffer += zeigen.len();
        let (n, stand) = c.gruppe_stand(alle);
        let offen = suche || v.features_offen & (1 << g) != 0;
        let kopf = Rect::new(r.x + 16.0, y, r.w - 32.0, 44.0);
        rrect(kopf.x, kopf.y, kopf.w, kopf.h, 8.0, if ui.hover(kopf) { Theme::erhoehung() } else { Theme::flaeche() });
        let (ax, ay) = (kopf.x + 18.0, kopf.y + 22.0);
        if offen { draw_triangle(vec2(ax - 6.0, ay - 3.0), vec2(ax + 6.0, ay - 3.0), vec2(ax, ay + 4.0), Theme::text2()); }
        else { draw_triangle(vec2(ax - 3.0, ay - 6.0), vec2(ax - 3.0, ay + 6.0), vec2(ax + 4.0, ay), Theme::text2()); }
        ui.text_semi(t(&format!("ui.schalter.gruppe.{name}")), kopf.x + 36.0, kopf.y + 28.0, 17.0, Theme::text());
        ui.text(&crate::tf!("ui.features.zaehler", n, alle.len()), kopf.x + 340.0, kopf.y + 28.0, 13.0, Theme::text2());
        // not while searching: it would also switch the rows the search hides
        if !suche { if let Some(k) = ui.segment(Rect::new(kopf.x + kopf.w - 300.0, kopf.y + 5.0, 290.0, 34.0), &[t("ui.features.an"), t("ui.features.teils"), t("ui.features.aus")], stand) {
            if k != 1 { c.gruppe_setzen(alle, k == 0); }
            if k == 0 && c.gruppe_stand(alle).1 != 0 { v.toast(t("ui.schalter.einzeln"), true); }
        } }
        if ui.hit(kopf) && !suche { v.features_offen ^= 1 << g; }
        y += 52.0;
        if !offen { continue; }
        if alle.iter().any(|x| x.opt_in()) { y = ui.paragraph(t("ui.schalter.einzeln"), r.x + 40.0, y + 12.0, 12.0, r.w - 72.0, Theme::text2()) + 8.0; }
        for x in zeigen {
            let stand = c.schalter_stand(x);
            // as wide as the group's switch: three labels fit in every language ("Desativado")
            let feld = Rect::new(r.x + 40.0, y, 290.0, 34.0);
            // "Mixed" only where an older save has it; a click makes the parts the same
            let neu = if stand == 1 { ui.segment(feld, &[t("ui.features.an"), t("ui.features.teils"), t("ui.features.aus")], 1) } else { ui.segment(feld, &[t("ui.features.an"), t("ui.features.aus")], stand / 2).map(|k| k * 2) };
            if let Some(k) = neu.filter(|k| *k != 1) { c.schalter_setzen(x, k == 0); }
            let (tx, tw) = (r.x + 346.0, r.w - 378.0);
            ui.text_semi(t(&x.key()), tx, y + 14.0, 16.0, Theme::text());
            // Mac/CrossOver: following the match makes FL27 stutter there, so the switch recommends off (the save is not changed)
            let wine = x.id == "live_mitlesen" && stand == 0 && crate::fl27::unter_wine(); // roh
            let mut unten = ui.paragraph(t(&format!("{}.info{}", x.key(), if wine { ".wine" } else { "" })), tx, y + 32.0, 12.0, tw, if wine { Theme::achtung() } else { Theme::text2() }); // roh
            if stand == 1 {
                let aus: Vec<&str> = x.teile.iter().filter(|f| !c.teil_an(f)).map(|f| t(&s::teil_key(f))).collect();
                unten = ui.paragraph(&crate::tf!("ui.schalter.teile_aus", aus.join(", ")), tx, unten, 12.0, tw, Theme::achtung());
            }
            y = (y + 56.0).max(unten + 8.0);
        }
        y += 4.0;
    }
    if treffer == 0 { ui.text(t("ui.preset.nichts"), r.x + 16.0, y + 18.0, 14.0, Theme::text2()); y += 34.0; }
    y
}
/// Einstellungen › Pakete: the packs of the setup in their four groups, with every single pack under "Details", then the
/// packs of other sources and the sources (src/pakete.rs).
fn pakete(ui: &mut Ui, v: &mut View, r: Rect) {
    use crate::pakete as p;
    let t = crate::inhalt::t;
    if !p::STORE.lock().unwrap().geladen { p::katalog_laden(); }
    let (angebote, fehler, laedt, gerade, defekt, fort) = { let s = p::STORE.lock().unwrap(); (s.angebote.clone(), s.fehler.clone(), s.laedt, s.gerade.clone(), s.defekt.clone(), s.fort.clone()) };
    let inst = p::installiert();
    let neuer = p::updates(&angebote, &inst);
    // nothing to click while packs are loading: one download at a time
    let frei = gerade.is_none();
    ui.card_titled(r, t("ui.einst.reiter.pakete"), Theme::akzent());
    let ra = innen(r);
    let sr = bereich(ui, v, ra);
    let mut y = ui.paragraph(t("ui.pakete.einleitung"), r.x + 16.0, ra.y - sr + 28.0, 13.0, r.w - 200.0, Theme::text2()) - 4.0;
    if ui.button(Rect::new(r.x + r.w - 176.0, ra.y - sr + 10.0, 160.0, 30.0), t("ui.pakete.neu_laden"), false) && !laedt { p::STORE.lock().unwrap().fehler.clear(); p::katalog_laden(); }
    let status = if let Some(g) = &gerade {
        let (f, g_) = (fort.iter().map(|x| x.fertig).sum(), fort.iter().map(|x| x.gesamt).sum());
        format!("{}  {}", crate::tf!("ui.pakete.installiert_gerade", g), crate::tf!("ui.pakete.einr.gesamt", groesse(f), groesse(g_))) // roh
    } else if laedt { t("ui.pakete.laedt").to_string() } else { String::new() };
    if !status.is_empty() { ui.text(&status, r.x + 16.0, y + 16.0, 14.0, Theme::akzent()); y += 26.0; }
    for e in &fehler { y = ui.paragraph(e, r.x + 16.0, y + 16.0, 13.0, r.w - 32.0, Theme::achtung()) - 12.0; }
    y += 8.0;
    for (g, (name, ids)) in p::GRUPPEN.iter().enumerate() {
        // the group's packs: what the official catalogue offers in it, before that the built-in list
        let mut alle: Vec<String> = angebote.iter().filter(|a| a.gruppe() == Some(g)).map(|a| a.id.clone()).collect();
        if alle.is_empty() { alle = ids.iter().map(|x| x.to_string()).collect(); }
        alle.extend(inst.iter().filter(|i| p::gruppe_von(&i.id) == Some(g) && !alle.contains(&i.id)).map(|i| i.id.clone()).collect::<Vec<_>>());
        let fehlt = alle.iter().filter(|x| !inst.iter().any(|i| &i.id == *x)).count();
        let kaputt = alle.iter().filter(|x| defekt.contains(x)).count();
        let alt = alle.iter().filter(|x| neuer.iter().any(|a| &a.id == *x)).count();
        let aus = alle.iter().filter(|x| inst.iter().any(|i| &i.id == *x) && !p::an(x)).count();
        let zeile = Rect::new(r.x + 16.0, y, r.w - 32.0, 72.0);
        rrect(zeile.x, zeile.y, zeile.w, zeile.h, 8.0, Theme::erhoehung());
        rrect(zeile.x, zeile.y, 5.0, zeile.h, 2.0, gruppen_farbe(g));
        let tb = zeile.w - 350.0;
        let titel = t(&format!("ui.pakete.gruppe.{name}"));
        ui.text_semi(titel, zeile.x + 20.0, y + 27.0, 18.0, Theme::text());
        let (zustand, farbe) = if fehlt > 0 { (crate::tf!("ui.pakete.zustand.fehlt", fehlt, alle.len()), Theme::achtung()) } else if kaputt > 0 { (t("ui.pakete.zustand.defekt").to_string(), Theme::problem()) }
            else if alt > 0 { (t("ui.pakete.zustand.update").to_string(), Theme::achtung()) } else { (t("ui.pakete.installiert").to_string(), Theme::gut()) };
        let zx = zeile.x + 34.0 + ui.measure_semi(titel, 18.0);
        ui.text(&zustand, zx, y + 27.0, 14.0, farbe);
        if aus > 0 { ui.text(&crate::tf!("ui.pakete.zustand.aus", aus), zx + ui.measure(&zustand, 14.0) + 14.0, y + 27.0, 14.0, Theme::text2()); }
        ui.text_passend(t(&format!("ui.pakete.gruppe.{name}.text")), zeile.x + 20.0, y + 47.0, 13.0, tb, 2, Theme::text2());
        // one button for the group: what is missing or damaged first, then the updates
        let liste: Vec<p::Angebot> = alle.iter().filter(|x| !inst.iter().any(|i| &i.id == *x) || defekt.contains(x) || neuer.iter().any(|a| &a.id == *x)).filter_map(|x| p::angebot(&angebote, x)).filter(|a| a.braucht_neuer().is_none()).cloned().collect();
        let knopf = if fehlt > 0 { "ui.pakete.laden" } else if kaputt > 0 { "ui.pakete.reparieren" } else { "ui.pakete.aktualisieren" };
        if !liste.is_empty() && frei && ui.button(Rect::new(zeile.x + zeile.w - 316.0, y + 18.0, 150.0, 36.0), t(knopf), true) { p::installieren(liste); }
        let offen = OFFEN.load(std::sync::atomic::Ordering::Relaxed) & (1 << g) != 0;
        if ui.button(Rect::new(zeile.x + zeile.w - 156.0, y + 18.0, 140.0, 36.0), t(if offen { "ui.pakete.details_zu" } else { "ui.pakete.details" }), false) { OFFEN.fetch_xor(1 << g, std::sync::atomic::Ordering::Relaxed); }
        y += 80.0;
        if offen { for id in &alle { y = paket_zeile(ui, v, Rect::new(r.x + 36.0, y, r.w - 52.0, 0.0), id, &angebote, &inst, defekt.contains(id), frei); } y += 8.0; }
    }
    // packs of other sources: never part of the setup
    let eigen: Vec<String> = { let mut e: Vec<String> = inst.iter().map(|i| i.id.clone()).chain(angebote.iter().map(|a| a.id.clone())).filter(|x| p::gruppe_von(x).is_none() && p::angebot(&angebote, x).is_none_or(|a| a.gruppe().is_none())).collect(); e.sort(); e.dedup(); e };
    if !eigen.is_empty() {
        ui.text_semi(t("ui.pakete.weitere"), r.x + 16.0, y + 24.0, 17.0, Theme::text());
        y += 38.0;
        for id in &eigen { y = paket_zeile(ui, v, Rect::new(r.x + 16.0, y, r.w - 32.0, 0.0), id, &angebote, &inst, defekt.contains(id), frei); }
    }
    // sources: the official one and own ones; a foreign source needs a confirmed warning (MODSTORE.md 2)
    y += 12.0;
    ui.text_semi(t("ui.pakete.quellen"), r.x + 16.0, y + 20.0, 17.0, Theme::text());
    y += 32.0;
    for q in p::quellen() {
        ui.text(&ui.fit(&q, 13.0, r.w - 220.0), r.x + 16.0, y + 18.0, 13.0, Theme::text2());
        if ui.button(Rect::new(r.x + r.w - 176.0, y, 160.0, 28.0), t("ui.pakete.entfernen"), false) { p::quelle_weg(&q); p::STORE.lock().unwrap().geladen = false; }
        y += 34.0;
    }
    let mut neu = NEUE_QUELLE.lock().unwrap();
    if let Some(url) = neu.clone() {
        y = ui.paragraph(&crate::tf!("ui.pakete.fremd_warnung", url), r.x + 16.0, y + 16.0, 14.0, r.w - 32.0, Theme::achtung()) - 12.0;
        if ui.button(Rect::new(r.x + 16.0, y + 24.0, 220.0, 34.0), t("ui.pakete.fremd_ja"), true) { if !p::quelle_dazu(&url) { v.toast(t("ui.pakete.keine_quelle"), false); } *neu = None; p::STORE.lock().unwrap().geladen = false; }
        if ui.button(Rect::new(r.x + 250.0, y + 24.0, 160.0, 34.0), t("ui.pakete.abbrechen"), false) { *neu = None; }
        y += 20.0;
    } else {
        if ui.button(Rect::new(r.x + 16.0, y + 4.0, 360.0, 34.0), t("ui.pakete.quelle_einfuegen"), false) {
            let url = macroquad::miniquad::window::clipboard_get().unwrap_or_default().trim().to_string();
            if url.starts_with(crate::id("http")) || url.starts_with(crate::id("file://")) { *neu = Some(url); } else { v.toast(t("ui.pakete.keine_quelle"), false); }
        }
        if !p::quellen().iter().any(|q| *q == p::offiziell()) && ui.button(Rect::new(r.x + 390.0, y + 4.0, 300.0, 34.0), t("ui.pakete.offiziell"), false) { p::quelle_dazu(&p::offiziell()); p::STORE.lock().unwrap().geladen = false; }
    }
    bereich_ende(ra, sr, y + 46.0);
}
/// One pack with everything known about it: on/off, version, size, text, licence, note, source, and its buttons. Returns
/// the y below it.
fn paket_zeile(ui: &mut Ui, v: &mut View, r: Rect, id: &str, angebote: &[crate::pakete::Angebot], inst: &[crate::pakete::Paket], defekt: bool, frei: bool) -> f32 {
    use crate::pakete as p;
    let t = crate::inhalt::t;
    let (i, a) = (inst.iter().find(|i| i.id == id), p::angebot(angebote, id));
    let y = r.y;
    let x = r.x + 36.0;
    let breit = r.w - 380.0;
    if let Some(i) = i {
        let an = p::an(id);
        let b = Rect::new(r.x, y + 2.0, 24.0, 24.0);
        rrect_line(b.x, b.y, b.w, b.h, 5.0, Theme::text2());
        if an { rrect(b.x + 5.0, b.y + 5.0, 14.0, 14.0, 3.0, Theme::akzent()); }
        if ui.hit(b) { p::setzen(id, !an); v.toast(t("ui.pakete.neustart"), true); }
        // the local data repo (tests, development) is never removed from here
        if i.ordner.starts_with(crate::fl27::datenordner()) && frei && ui.button(Rect::new(r.x + r.w - 156.0, y, 140.0, 30.0), t("ui.pakete.entfernen"), false) { p::entfernen(id); v.toast(t("ui.pakete.neustart"), true); }
    }
    // the installed pack's own words, else the catalogue's
    let (name, version, lizenz, text, hinweis) = match (i, a) {
        (Some(i), _) => (&i.name, &i.version, &i.lizenz, &i.beschreibung, &i.hinweis),
        (None, Some(a)) => (&a.name, &a.version, &a.lizenz, &a.beschreibung, &a.hinweis),
        // not installed and the catalogue not read: only the id is known
        _ => { ui.text(id, x, y + 20.0, 15.0, Theme::gedaempft()); return y + 34.0; }
    };
    let update = i.zip(a).is_some_and(|(i, a)| crate::update::neuer(&a.version, &i.version));
    let mut kopf = format!("{name}  {version}"); // roh
    if update { kopf += &format!(" → {}", a.unwrap().version); }
    if let Some(a) = a { kopf += &format!("  ·  {}", groesse(a.groesse)); } // roh
    ui.text_passend(&kopf, x, y + 20.0, 15.0, breit, 1, Theme::text());
    if let Some(a) = a {
        if let Some(min) = a.braucht_neuer().filter(|_| i.is_none() || update) { ui.text_passend(&crate::tf!("ui.pakete.fehler.version", min), r.x + r.w - 330.0, y + 48.0, 12.0, 314.0, 1, Theme::achtung()); }
        else if (i.is_none() || defekt || update) && frei {
            let k = if i.is_none() { "ui.pakete.laden" } else if defekt { "ui.pakete.reparieren" } else { "ui.pakete.aktualisieren" };
            if ui.button(Rect::new(r.x + r.w - 316.0, y, 150.0, 30.0), t(k), true) { p::installieren(vec![a.clone()]); }
        }
    }
    let mut yy = ui.paragraph(text, x, y + 40.0, 13.0, breit, Theme::text2());
    yy = ui.paragraph(&crate::tf!("ui.pakete.lizenz", lizenz), x, yy, 12.0, breit, Theme::text2());
    if !hinweis.is_empty() { yy = ui.paragraph(hinweis, x, yy, 12.0, breit, Theme::gedaempft()); }
    if let Some(a) = a { yy = ui.paragraph(&crate::tf!("ui.pakete.quelle", format!("{} · {}", a.quelle_name, a.quelle)), x, yy, 12.0, breit, Theme::gedaempft()); } // roh
    yy + 8.0
}
fn gruppen_farbe(g: usize) -> Color { [Theme::akzent(), Theme::gold(), crate::ui::hex(0x4a8fd6), Theme::problem()][g % 4] }
/// The setup on the start page in place of the new career (Fabian 23.12.: the packs belong to CalcioM, no "not now"): the
/// four groups with their size, one button, the progress, and what to do when it failed. Also the updates at the start.
pub fn einrichtung(ui: &mut Ui, r: Rect) {
    use crate::pakete as p;
    use p::{Art, Phase};
    let t = crate::inhalt::t;
    let fehlt = p::pflicht_fehlt();
    let (phase, art, fort, fehler, gerade, angebote) = { let s = p::STORE.lock().unwrap(); (s.phase, s.art, s.fort.clone(), s.fehler.clone(), s.gerade.clone(), s.angebote.clone()) };
    // looking for updates with packs missing: the setup can begin at once
    let phase = if phase == Phase::Pruefen && !fehlt.is_empty() { Phase::Ruhe } else { phase };
    let update = art == Art::Update && phase == Phase::Laden || phase == Phase::Pruefen;
    let (x, w) = (r.x + 24.0, r.w - 48.0);
    ui.card_titled(r, t(if update { "ui.pakete.einr.update" } else if phase == Phase::Fertig { "ui.pakete.einr.fertig" } else { "ui.pakete.einr.titel" }), Theme::gold());
    if phase == Phase::Pruefen { ui.text(t("ui.pakete.einr.pruefen"), x, r.y + 74.0, 17.0, Theme::text2()); return; }
    let kopf = if update { "ui.pakete.einr.update_text" } else if phase == Phase::Fertig { "ui.pakete.einr.fertig_text" } else { "ui.pakete.einr.text" };
    let y = ui.paragraph(t(kopf), x, r.y + 72.0, 17.0, w, Theme::text2()) + 4.0;
    // the four groups
    let (kw, kh) = ((w - 16.0) / 2.0, 142.0);
    for (g, (name, _)) in p::GRUPPEN.iter().enumerate() {
        let k = Rect::new(x + (g % 2) as f32 * (kw + 16.0), y + (g / 2) as f32 * (kh + 14.0), kw, kh);
        rrect(k.x, k.y, k.w, k.h, 8.0, Theme::erhoehung());
        rrect(k.x, k.y, 5.0, k.h, 2.0, gruppen_farbe(g));
        ui.title(t(&format!("ui.pakete.gruppe.{name}")), k.x + 20.0, k.y + 32.0, 24.0, Theme::text());
        ui.text_passend(t(&format!("ui.pakete.gruppe.{name}.text")), k.x + 20.0, k.y + 56.0, 14.0, k.w - 36.0, 2, Theme::text2());
        let teile: Vec<&p::Fort> = fort.iter().filter(|f| f.gruppe == Some(g)).collect();
        let (da, soll): (u64, u64) = (teile.iter().map(|f| f.fertig).sum(), teile.iter().map(|f| f.gesamt).sum());
        let offen: Vec<&String> = fehlt.iter().filter(|id| p::angebot(&angebote, id).and_then(|a| a.gruppe()).or_else(|| p::gruppe_von(id)) == Some(g)).collect();
        let fuss = k.y + k.h - 16.0;
        if phase == Phase::Laden && soll > 0 && da < soll {
            ui.bar(k.x + 20.0, k.y + 92.0, k.w - 40.0, 10.0, da as f32 / soll as f32, Theme::akzent());
            ui.text(&crate::tf!("ui.pakete.einr.gesamt", groesse(da), groesse(soll)), k.x + 20.0, fuss, 14.0, Theme::text2());
        } else if offen.is_empty() || (phase == Phase::Laden && soll > 0) {
            ui.text_semi(t("ui.pakete.installiert"), k.x + 20.0, fuss, 15.0, Theme::gut());
        } else {
            let b: u64 = offen.iter().filter_map(|id| p::angebot(&angebote, id)).map(|a| a.groesse).sum();
            if b > 0 { ui.text_semi(&groesse(b), k.x + 20.0, fuss, 15.0, Theme::text()); }
        }
    }
    let mut y = y + 2.0 * kh + 14.0 + 22.0;
    let knopf = |y: f32| Rect::new(x, y, 380.0_f32.min(w * 0.5), 52.0);
    match phase {
        Phase::Laden => {
            let (da, soll): (u64, u64) = (fort.iter().map(|f| f.fertig).sum(), fort.iter().map(|f| f.gesamt).sum());
            ui.bar(x, y, w, 16.0, da as f32 / soll.max(1) as f32, Theme::akzent());
            let links = match &gerade { Some(g) => crate::tf!("ui.pakete.installiert_gerade", g), None => t("ui.pakete.laedt").to_string() };
            if soll > 0 { ui.text_right(&crate::tf!("ui.pakete.einr.gesamt", groesse(da), groesse(soll)), x + w, y + 40.0, 16.0, Theme::text()); }
            ui.text_passend(&links, x, y + 40.0, 16.0, w - 190.0, 1, Theme::text());
            y = ui.paragraph(t(if update { "ui.pakete.einr.update_warten" } else { "ui.pakete.einr.warten" }), x, y + 66.0, 14.0, w, Theme::text2());
            if update && ui.button(Rect::new(x, y, 320.0, 38.0), t("ui.pakete.einr.update_ohne"), false) { p::abbrechen(); }
            if update { y += 38.0; }
        }
        Phase::Fehler => {
            y = ui.paragraph(&format!("{} {}", t("ui.pakete.einr.fehler"), fehler.join(" · ")), x, y + 8.0, 15.0, w, Theme::problem()); // roh
            let k = knopf(y);
            if ui.button_gold(k, t("ui.pakete.einr.nochmal")) { p::einrichten(); }
            if ui.button(Rect::new(k.x + k.w + 16.0, y + 6.0, 260.0, 40.0), t("ui.pakete.einr.trotzdem"), false) { p::trotzdem_weiter(); }
            y = ui.paragraph(t("ui.pakete.einr.trotzdem_text"), x, y + 76.0, 14.0, w, Theme::text2()) - 6.0;
        }
        Phase::Fertig => {
            if p::neustart_noetig() {
                y = ui.paragraph(t("ui.pakete.einr.neustart"), x, y + 8.0, 16.0, w, Theme::achtung());
                if ui.button_gold(knopf(y), t("ui.pakete.einr.neustart_knopf")) {
                    if let Ok(exe) = std::env::current_exe() { if std::process::Command::new(exe).args(std::env::args_os().skip(1)).spawn().is_ok() { std::process::exit(0); } }
                }
            } else if ui.button_gold(knopf(y), t("ui.pakete.einr.los")) { p::fertig_gesehen(); }
            y += 52.0;
        }
        _ => {
            let b: u64 = fehlt.iter().filter_map(|id| p::angebot(&angebote, id)).map(|a| a.groesse).sum();
            let text = if b > 0 { crate::tf!("ui.pakete.einr.knopf", groesse(b)) } else { t("ui.pakete.einr.knopf0").to_string() };
            if ui.button_gold(knopf(y), &text) { p::einrichten(); }
            y += 52.0;
        }
    }
    ui.paragraph(t("ui.pakete.einr.herkunft"), x, y + 26.0, 13.0, w, Theme::gedaempft());
}
/// Einstellungen › Supporters (supporter.rs): what the support is for, the button to the page, the names.
fn supporter(ui: &mut Ui, v: &mut View, r: Rect) {
    use crate::supporter as s;
    let t = crate::inhalt::t;
    ui.card_titled(r, t("ui.einst.reiter.supporter"), Theme::akzent());
    let ra = innen(r);
    let sr = bereich(ui, v, ra);
    let x = r.x + 16.0;
    let breit = (r.w - 32.0).min(900.0);
    let mut y = ui.paragraph(t("ui.supporter.einleitung"), x, ra.y - sr + 28.0, 14.0, breit, Theme::text2());
    if s::seite_da() {
        if ui.button_gold(Rect::new(x, y + 4.0, 300.0, 44.0), t("ui.supporter.knopf")) { s::oeffnen(); }
        let aus = s::knopf_aus();
        if ui.button(Rect::new(x + 320.0, y + 8.0, 340.0, 36.0), t("ui.supporter.seitenleiste"), !aus) { s::knopf_aus_setzen(!aus); }
        y += 64.0;
    }
    y = ui.paragraph(t("ui.supporter.aufnahme"), x, y + 8.0, 13.0, breit, Theme::gedaempft());
    ui.text_semi(t("ui.supporter.danke"), x, y + 26.0, 18.0, Theme::text());
    y += 40.0;
    let namen = s::liste();
    if namen.is_empty() {
        ui.text(t("ui.supporter.leer"), x, y + 18.0, 14.0, Theme::text2());
        y += 30.0;
    }
    // names in columns, as many as fit side by side
    let spalte = 260.0;
    let spalten = ((r.w - 32.0) / spalte).floor().max(1.0) as usize;
    for (i, n) in namen.iter().enumerate() {
        let (sx, sy) = (x + (i % spalten) as f32 * spalte, y + (i / spalten) as f32 * 28.0);
        ui.text(&ui.fit(&n.name, 16.0, spalte - 16.0), sx, sy + 18.0, 16.0, Theme::text());
    }
    if !namen.is_empty() { y += namen.len().div_ceil(spalten) as f32 * 28.0; }
    bereich_ende(ra, sr, y + 8.0);
}
fn groesse(b: u64) -> String { if b < 100_000 { format!("{} KB", b.div_ceil(1000)) } else { format!("{:.1} MB", b as f64 / 1e6) } }
/// The groups of Einstellungen › Pakete whose details are open, one bit each.
static OFFEN: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
/// A source waiting for the warning to be confirmed.
static NEUE_QUELLE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
/// The career copy running in the background (Einstellungen › Spielstand).
static KOPIE: std::sync::Mutex<Option<std::sync::mpsc::Receiver<Result<usize, String>>>> = std::sync::Mutex::new(None);

pub(super) fn handbuch(ui: &mut Ui, v: &mut View, _c: &mut Career) {
    let h = crate::inhalt::eigen("handbuch");
    let kap: Vec<String> = h["kapitel"].as_array().map(|a| a.iter().filter_map(|x| x["id"].as_str().map(String::from)).collect()).unwrap_or_default();
    let (kap, t) = (&kap, crate::inhalt::eigen("handbuch_texte"));
    let tx = |k: &str| t[k].as_str().unwrap_or("").to_string();
    let l = Rect::new(x0() + 4.0, seite_oben(), 300.0, hoehe() - seite_oben() - 16.0);
    ui.card_titled(l, crate::inhalt::t("ui.seiten.kapitel"), Theme::akzent());
    for (i, k) in kap.iter().enumerate() {
        let r = Rect::new(l.x + 6.0, l.y + 48.0 + i as f32 * 30.0, l.w - 12.0, 28.0);
        if v.tab == i { rrect(r.x, r.y, r.w, r.h, 4.0, alpha(Theme::akzent(), 0.15)); }
        ui.text(&tx(&format!("handbuch.{k}.titel")), r.x + 8.0, r.y + 20.0, 15.0, Theme::text());
        if ui.hit(r) { v.tab = i; }
    }
    let r = Rect::new(x0() + 316.0, seite_oben(), cbreite() - 312.0, hoehe() - seite_oben() - 16.0);
    let k = kap.get(v.tab).cloned().unwrap_or_default();
    ui.card_titled(r, &tx(&format!("handbuch.{k}.titel")), Theme::gold());
    let mut yy = r.y + 64.0;
    for teil in [crate::id("kurz"), crate::id("was"), crate::id("ablauf"), crate::id("wirkung"), crate::id("mehr"), crate::id("tipps")] {
        let s = tx(&format!("handbuch.{k}.{teil}"));
        if s.is_empty() { continue; }
        if teil != crate::id("kurz") { ui.text_semi(&tx(&format!("handbuch.abschnitt.{teil}")), r.x + 14.0, yy, 15.0, Theme::akzent()); yy += 22.0; }
        let n = ui.wrap(&s, 15.0, r.w - 28.0).len() as f32;
        ui.paragraph(&s, r.x + 14.0, yy, 15.0, r.w - 28.0, Theme::text());
        yy += n * 21.0 + 12.0;
        if yy > r.y + r.h - 20.0 { break; }
    }
}

pub(super) fn regeln_seite(ui: &mut Ui, v: &mut View, _c: &mut Career) {
    let ordner = crate::regeln::eigene_regeln();
    let (l, r) = links_rechts();
    ui.card_titled(l, crate::inhalt::t("ui.seiten.regeldateien"), Theme::akzent());
    ui.paragraph(&crate::tf!("ui.seiten.alle_zahlen_stehen_in_regeldateien", ordner.display()), l.x + 14.0, l.y + 60.0, 15.0, l.w - 28.0, Theme::text2());
    for (i, (n, eigen)) in crate::regeln::dateien().iter().enumerate() {
        let yy = l.y + 150.0 + i as f32 * 26.0;
        if yy > l.y + l.h - 10.0 { break; }
        ui.text(n, l.x + 14.0, yy, 15.0, Theme::text());
        if *eigen { ui.text_right(crate::inhalt::t("ui.wort.angepasst"), l.x + l.w - 150.0, yy, 14.0, Theme::achtung()); }
        else if ui.button(Rect::new(l.x + l.w - 130.0, yy - 18.0, 116.0, 24.0), crate::inhalt::t("ui.seiten.anpassen"), false) { match crate::regeln::kopie_anlegen(n) { Ok(p) => v.toast(&crate::tf!("ui.seiten.kopie", p.display()), true), Err(e) => v.toast(&e, false) } }
    }
    ui.card_titled(r, crate::inhalt::t("ui.seiten.so_geht_s"), Theme::gold());
    ui.paragraph(crate::inhalt::t("ui.seiten.anpassen_legt_eine_kopie_der"), r.x + 14.0, r.y + 60.0, 15.0, r.w - 28.0, Theme::text2());
    for (k, f) in crate::regeln::fehler().iter().enumerate() { ui.paragraph(f, r.x + 14.0, r.y + 200.0 + k as f32 * 40.0, 15.0, r.w - 28.0, Theme::problem()); }
}

pub(super) fn profi(ui: &mut Ui, _v: &mut View, c: &mut Career) {
    let (l, r) = links_rechts();
    ui.card_titled(l, crate::inhalt::t("pm.f.diagnose"), Theme::akzent());
    let t = TAGESZEIT.lock().map(|x| x.clone()).unwrap_or_default();
    let mittel = if t.is_empty() { 0.0 } else { t.iter().sum::<f32>() / t.len() as f32 };
    let max = t.iter().cloned().fold(0.0, f32::max);
    let groesse = std::fs::metadata(c.save_path()).map(|m| m.len()).unwrap_or(0);
    let z = vec![(crate::inhalt::t("ui.seiten.tagesschritt_im_mittel").to_string(), crate::tf!("ui.seiten.ms", format!("{:.0}", mittel))), (crate::inhalt::t("ui.seiten.laengster_tagesschritt").into(), crate::tf!("ui.seiten.ms", format!("{:.0}", max))), (crate::inhalt::t("ui.seiten.gemessene_tage").into(), t.len().to_string()),
        (crate::inhalt::t("quelle.spielstand").into(), crate::tf!("spielstand.groesse", format!("{:.1}", groesse as f64 / 1e6))), (crate::inhalt::t("ui.seiten.spieler_in_der_welt").into(), c.world.players.len().to_string()), (crate::inhalt::t("gm.zt.z.meldungen").into(), c.inbox.len().to_string()),
        (crate::inhalt::t("ui.seiten.gruende_im_tagebuch").into(), c.mensch.gruende.len().to_string()), (crate::inhalt::t("reiter.beziehungen").into(), c.mensch.beziehungen.len().to_string()), (crate::inhalt::t("ui.seiten.angepasste_regeldateien").into(), crate::regeln::dateien().iter().filter(|x| x.1).count().to_string())];
    zeilen(ui, l, &z, 64.0);
    ui.card_titled(r, crate::id("FL27"), Theme::gold()); // roh: product name
    let z = vec![(crate::inhalt::t("ticker.kat.welt").to_string(), if c.fl27_welt.is_empty() { crate::inhalt::t("ui.main.eingebaute_probewelt_2").into() } else { c.fl27_welt.clone() }), (crate::inhalt::t("ui.seiten.spiel_starten_erlaubt").into(), if c.fl27_erlaubt { crate::inhalt::t("ui.wort.ja").into() } else { crate::inhalt::t("ui.wort.nein").into() }), (crate::inhalt::t("ui.seiten.karriere_ordner_im_spiel").into(), c.fl27_cpk.clone()), (crate::inhalt::t("ui.seiten.in_fl27_gespielte_spiele").into(), c.fl27_spiele.len().to_string())];
    zeilen(ui, r, &z, 64.0);
}
