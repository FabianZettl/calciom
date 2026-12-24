//! "Edit details" on the profile of an own player (spielerdetails.rs): shirt name, number and boots with a preview of the shirt.
use super::*;

/// The open window: nothing of it counts before Save.
struct Fenster { karriere: String, id: u32, name: String, original: String, nr: u8, schuh: Option<u32>, liste: Vec<(Option<u32>, String)>, fokus: bool, auswahl: Option<usize> }
thread_local! { static FENSTER: std::cell::RefCell<Option<Fenster>> = const { std::cell::RefCell::new(None) }; }

fn oeffnen(c: &Career, p: usize) -> Fenster {
    let pl = &c.world.players[p];
    let (sider, spiel) = (crate::fl27::sider(), crate::fl27::spielordner());
    let schuhe = crate::spielerdetails::schuh_liste(&sider, &spiel);
    let name = |s: u32| schuhe.iter().find(|x| x.0 == s).map(|x| x.1.clone()).unwrap_or_else(|| crate::tf!("ui.details.schuh_nr", s));
    let wie = c.schuh_original(pl.id, &sider, &spiel).map(name).unwrap_or_else(|| crate::inhalt::t("ui.details.standard").into());
    let schuh = c.spieler_details.get(&pl.id).and_then(|d| d.schuh).filter(|s| schuhe.iter().any(|x| x.0 == *s));
    let liste = std::iter::once((None, crate::tf!("ui.details.wie_fl27", wie))).chain(schuhe.iter().map(|x| (Some(x.0), x.1.clone()))).collect();
    let original = c.trikot_original(p);
    Fenster { karriere: c.save_name.clone(), id: pl.id, name: c.trikot_eigen(pl.id).map(String::from).unwrap_or_else(|| original.clone()), original, nr: pl.no, schuh, liste, fokus: false, auswahl: None }
}

pub fn details_modal(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize) {
    let t = crate::inhalt::t;
    let id = c.world.players[p].id;
    let mut w = FENSTER.with(|w| w.borrow_mut().take()).filter(|w| w.karriere == c.save_name && w.id == id).unwrap_or_else(|| oeffnen(c, p));
    let r = Rect::new(x0() + cbreite() / 2.0 - 400.0, hoehe() / 2.0 - 220.0, 800.0, 440.0);
    let club = c.world.players[p].team.max(0) as usize;
    ui.card_titled(r, &crate::tf!("ui.details.titel", c.world.players[p].name.clone()), club_color(c, club).0);
    let (x, b) = (r.x + 290.0, r.w - 314.0);
    // the boots' list lies over the window and takes the click first; Esc closes it before the window
    let war_offen = w.auswahl.is_some();
    let felder = [Auswahl { r: Rect::new(x, r.y + 226.0, b, 44.0), titel: t("ui.details.schuhe").into(), items: w.liste.iter().map(|s| s.1.clone()).collect(), sel: w.liste.iter().position(|s| s.0 == w.schuh).unwrap_or(0) }];
    std::mem::swap(&mut v.auswahl, &mut w.auswahl);
    if let Some((_, i)) = auswahl_vorher(ui, v, &felder) { w.schuh = w.liste[i].0; }
    if v.auswahl.is_some() { w.fokus = false; }

    let buehne = Rect::new(r.x + 24.0, r.y + 56.0, 242.0, r.h - 136.0);
    rrect(buehne.x, buehne.y, buehne.w, buehne.h, 8.0, club_color(c, club).0);
    crate::ui::trikot_buehne(ui, Rect::new(buehne.x + 16.0, buehne.y + 40.0, buehne.w - 32.0, 220.0), &trikot_farben(c, club, c.world.players[p].pos == crate::id("GK")), w.nr, w.name.trim());

    ui.text(t("ui.details.name"), x, r.y + 70.0, 15.0, Theme::text2());
    let feld = Rect::new(x, r.y + 78.0, b, 42.0);
    if ui.hit(feld) { w.fokus = true; } else if ui.clicked { w.fokus = false; }
    let vorher = w.name.clone();
    if ui.input_max(feld, &mut w.name, w.fokus, &w.original, crate::spielerdetails::TRIKOT_MAX) { w.fokus = false; }
    if w.name != vorher { w.name = crate::spielerdetails::trikot_zeichen(&w.name); }

    ui.text(t("ui.details.nummer"), x, r.y + 148.0, 15.0, Theme::text2());
    if c.in_window().is_some() {
        for (i, (z, d)) in [("−", -1), ("+", 1)].into_iter().enumerate() { if ui.button(Rect::new(x + i as f32 * 104.0, r.y + 158.0, 44.0, 40.0), z, false) { w.nr = c.naechste_nummer(p, w.nr, d); } }
        ui.title_center(&w.nr.to_string(), x + 74.0, r.y + 188.0, 28.0, Theme::text());
    } else {
        ui.title(&w.nr.to_string(), x, r.y + 188.0, 28.0, Theme::text());
        ui.paragraph(t("ui.nummer.nur_im_fenster"), x + 54.0, r.y + 182.0, 14.0, b - 54.0, Theme::text2());
    }
    ui.paragraph(t("ui.details.hinweis"), x, r.y + 296.0, 14.0, b, Theme::text2());

    let y = r.y + r.h - 56.0;
    if ui.button(Rect::new(r.x + 24.0, y, 242.0, 40.0), t("ui.details.zuruecksetzen"), false) { w.name = w.original.clone(); w.schuh = None; w.nr = c.world.players[p].no; }
    let ab = ui.button(Rect::new(r.x + r.w - 384.0, y, 170.0, 40.0), t("st.abbrechen"), false) || (is_key_pressed(KeyCode::Escape) && !war_offen);
    let mut zu = ab;
    if ui.button(Rect::new(r.x + r.w - 204.0, y, 180.0, 40.0), t("ui.details.speichern"), true) && !ab {
        match c.details_setzen(id, &w.name, &w.original, w.schuh) {
            Ok(()) => {
                if w.nr != c.world.players[p].no && c.in_window().is_some() { c.nummer_neuzugang(p, w.nr); }
                v.toast(&crate::tf!("ui.details.fertig", c.world.players[p].name.clone()), true);
                zu = true;
            }
            Err(e) => v.toast(&e, false),
        }
    }
    auswahl_zeichnen(ui, v, &felder);
    std::mem::swap(&mut v.auswahl, &mut w.auswahl);
    if zu { v.modal = Modal::None; v.auswahl_suche.clear(); } else { FENSTER.with(|f| *f.borrow_mut() = Some(w)); }
}
