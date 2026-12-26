use super::*;
use crate::zustaendig::*;

/// Club › Staff › Responsibilities: who decides what for good, the limits for it, and what was done lately.
pub(super) fn zustaendigkeiten(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    c.stab_an();
    let ganz = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let w = (ganz.w * 0.6).round();
    let r = Rect::new(ganz.x, ganz.y, w, ganz.h);
    ui.card_titled(r, t("ui.zst.wer"), Theme::akzent());
    let la = innen(r);
    let s = bereich(ui, v, la);
    let mut y = r.y + 50.0 - s;
    y = ui.paragraph(t("ui.zst.hinweis"), r.x + 16.0, y + 12.0, 14.0, r.w - 32.0, Theme::text2()) + 6.0;
    for a in [VERTRAEGE, LEIHEN, JUGEND, TESTSPIELE, TRAINING, AUFSTELLUNG, PRESSE] {
        let an = c.zst_an(a);
        ui.text_semi(t(&format!("ui.zst.bereich.{a}")), r.x + 16.0, y + 22.0, 18.0, Theme::text());
        ui.paragraph(t(&format!("ui.zst.tut.{a}")), r.x + 16.0, y + 42.0, 13.0, r.w - 330.0, Theme::text2());
        let wer = ui.fit(&c.zst_wer(a), 15.0, 130.0);
        if let Some(k) = ui.segment(Rect::new(r.x + r.w - 296.0, y + 12.0, 280.0, 34.0), &[t("ui.zst.du"), &wer], an as usize) { c.zst_setzen(a, k == 1); }
        draw_rectangle(r.x + 16.0, y + 72.0, r.w - 32.0, 1.0, Theme::linie());
        y += 76.0;
    }
    bereich_ende(la, s, y);
    let r = Rect::new(ganz.x + w + 12.0, ganz.y, ganz.w - w - 12.0, 238.0);
    ui.card_titled(r, t("ui.zst.grenzen"), Theme::gold());
    let g = c.zst_gehalt();
    let zeilen = [("ui.zst.grenze.gehalt", crate::world::lohn(g)), ("ui.zst.grenze.jahre", c.zst.jahre.to_string()), ("ui.zst.grenze.leihe", format!("{} %", c.zst.leih_anteil)), ("ui.zst.grenze.tests", c.zst.testspiele.to_string())]; // roh
    for (i, (k, wert)) in zeilen.iter().enumerate() {
        let y = r.y + 54.0 + i as f32 * 44.0;
        ui.text(&ui.fit(t(k), 15.0, r.w - 262.0), r.x + 16.0, y + 22.0, 15.0, Theme::text());
        ui.text_semi(wert, r.x + r.w - 232.0, y + 22.0, 16.0, Theme::text());
        let mut d = 0i32;
        if ui.button(Rect::new(r.x + r.w - 104.0, y, 40.0, 32.0), "−", false) { d = -1; } // roh
        if ui.button(Rect::new(r.x + r.w - 56.0, y, 40.0, 32.0), "+", false) { d = 1; } // roh
        if d == 0 { continue; }
        let u = |x: u32, n: i32, a: i32, b: i32| (x as i32 + n * d).clamp(a, b) as u32;
        match i {
            0 => c.zst.gehalt = crate::world::round_money(g * (1.0 + d as f64 * crate::regeln::f("zustaendig", "grenzen.gehalt_schritt") as f64)).max(300.0),
            1 => c.zst.jahre = u(c.zst.jahre, 1, 1, 4),
            2 => c.zst.leih_anteil = u(c.zst.leih_anteil, 10, 0, 100),
            _ => c.zst.testspiele = u(c.zst.testspiele, 1, 0, 6),
        }
    }
    let r = Rect::new(r.x, r.y + r.h + 12.0, r.w, ganz.h - r.h - 12.0);
    ui.card_titled(r, t("ui.zst.zuletzt"), Theme::akzent());
    if c.zst.log.is_empty() { ui.paragraph(t("ui.zst.leer"), r.x + 16.0, r.y + 66.0, 15.0, r.w - 32.0, Theme::text2()); return; }
    let mut y = r.y + 64.0;
    for (abs, a, text) in c.zst.log.iter().rev() {
        if y > r.y + r.h - 40.0 { break; }
        let tag = crate::date::short(abs / crate::date::SEASON_DAYS, abs % crate::date::SEASON_DAYS);
        ui.text(&format!("{tag} · {}", t(&format!("ui.zst.bereich.{a}"))), r.x + 16.0, y, 13.0, Theme::text2()); // roh
        y = ui.paragraph(text, r.x + 16.0, y + 19.0, 15.0, r.w - 32.0, Theme::text()) + 14.0;
    }
}
