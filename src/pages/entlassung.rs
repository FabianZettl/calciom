//! The question before a player is released (entlassung.rs): what it costs by agreement and one-sided. Cancel is the default.
use super::*;

fn fenster() -> Rect { Rect::new(breite() / 2.0 - 360.0, hoehe() / 2.0 - 285.0, 720.0, 570.0) }
fn abbrechen() -> Rect { let r = fenster(); Rect::new(r.x + r.w - 204.0, r.y + r.h - 60.0, 180.0, 40.0) }
/// Where the selection frame starts.
pub fn entlassen_start() -> Vec2 { abbrechen().center() }

fn restzeit(tage: u32) -> String {
    let m = (tage as f32 * 12.0 / date::SEASON_DAYS as f32).round() as u32;
    if m == 0 { crate::tf!("ui.abf.rest_t", tage) } else if m < 12 { crate::tf!("ui.abf.rest_m", m) } else { crate::tf!("ui.abf.rest_jm", m / 12, m % 12) }
}

pub fn entlassen_modal(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize) {
    let t = crate::inhalt::t;
    let r = fenster();
    rrect(r.x, r.y, r.w, r.h, 6.0, Theme::flaeche());
    let pl = &c.world.players[p];
    let club = if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.wort.vereinslos").into() };
    fenster_buehne(ui, c, p, Rect::new(r.x, r.y, r.w, 132.0), &crate::tf!("ui.pages.jahre_verein", pl.age, club));
    let (a, kasse, x, w) = (c.abfindung(p), c.club().balance, r.x + 24.0, r.w - 48.0);
    ui.title(&ui.fit(&crate::tf!("ui.abf.titel", pl.name.clone()), 24.0, w), x, r.y + 168.0, 24.0, Theme::text());
    for (i, (k, z)) in [(t("ui.abf.restzeit").to_string(), restzeit(a.tage)), (format!("{} · {}", t("ui.abf.gehalt"), t(crate::world::lohn_key("ui.lohn.jahr", "ui.lohn.woche"))), crate::world::lohn_betrag(pl.wage)), (t("ui.abf.kasse").to_string(), money(kasse))].into_iter().enumerate() {
        let xx = x + i as f32 * w / 3.0;
        ui.text_passend(&k, xx, r.y + 198.0, 13.0, w / 3.0 - 12.0, 1, Theme::gedaempft());
        ui.text_passend(&z, xx, r.y + 222.0, 19.0, w / 3.0 - 12.0, 1, Theme::text());
    }
    let gesperrt = c.entlassung_gesperrt(p);
    let ohne = a.voll <= 0.0;
    let mut wahl = None;
    // (agreement?, amount, what stands below it)
    let mut karten = vec![];
    if !ohne {
        let warum = match a.einig {
            Some(e) => format!("{} {}", crate::tf!("ui.abf.fordert", format!("{:.0}", e / a.voll * 100.0)), a.gruende.iter().map(|g| t(g)).collect::<Vec<_>>().join(" ")),
            None => t("ui.abf.will_bleiben").to_string(),
        };
        karten.push((true, a.einig, warum));
    }
    karten.push((false, Some(a.voll), t(if ohne { "ui.abf.umsonst" } else { "ui.abf.voll" }).to_string()));
    let kw = (w - 12.0 * (karten.len() - 1) as f32) / karten.len() as f32;
    for (i, (einig, betrag, text)) in karten.into_iter().enumerate() {
        let k = Rect::new(x + i as f32 * (kw + 12.0), r.y + 240.0, kw, 256.0);
        rrect(k.x, k.y, k.w, k.h, 8.0, Theme::erhoehung());
        ui.text_passend(t(if einig { "ui.abf.einig" } else { "ui.abf.einseitig" }), k.x + 14.0, k.y + 24.0, 15.0, k.w - 28.0, 1, Theme::text2());
        let mut y = k.y + 38.0;
        if let Some(b) = betrag {
            ui.title(&money(b), k.x + 14.0, k.y + 54.0, 26.0, Theme::text());
            ui.text_passend(&crate::tf!("ui.abf.danach", money(kasse - b)), k.x + 14.0, k.y + 76.0, 14.0, k.w - 28.0, 1, if kasse < b { Theme::problem() } else { Theme::text2() });
            y = k.y + 84.0;
        }
        ui.paragraph(&text, k.x + 14.0, y + 18.0, 14.0, k.w - 28.0, Theme::text2());
        let Some(b) = betrag else { continue };
        let kr = Rect::new(k.x + 14.0, k.y + k.h - 46.0, k.w - 28.0, 36.0);
        match gesperrt.clone().or_else(|| c.abfindung_fehlt(b)) {
            Some(g) => { ui.text_passend(&g, kr.x, kr.y + 14.0, 14.0, kr.w, 2, Theme::problem()); }
            None => if ui.button(kr, t(if einig { "ui.abf.knopf_einig" } else { "aka.entlassen.ja" }), false) { wahl = Some(einig); }
        }
    }
    if ui.button(abbrechen(), t("st.abbrechen"), true) || is_key_pressed(KeyCode::Escape) { v.modal = Modal::None; return; }
    if let Some(einig) = wahl {
        match c.entlassen(p, einig) {
            Ok(b) => { v.toast(&if b > 0.0 { crate::tf!("ui.abf.fertig", money(b)) } else { t("ui.pages.vertrag_aufgeloest").into() }, true); v.modal = Modal::None; }
            Err(e) => v.toast(&e, false),
        }
    }
}
