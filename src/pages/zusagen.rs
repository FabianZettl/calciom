use super::*;
use super::common::*;
use crate::inhalt::t;
use crate::zusagen::Lage;

/// My promises: to whom, what, until when, how it stands, what a broken word costs. A row opens the player, the message
/// or the page it belongs to.
pub(super) fn zusagen(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let l = c.zusagen();
    let (x, y, w) = (x0() + 4.0, seite_oben(), cbreite() - 8.0);
    let laufend = l.iter().filter(|z| !matches!(z.lage, Lage::Gehalten | Lage::Gebrochen)).count();
    let offen = l.iter().filter(|z| z.lage == Lage::Offen).count();
    let r = Rect::new(x, y, w, hoehe() - y - 16.0);
    ui.card(r);
    if l.is_empty() { ui.title(t("ui.zusagen.leer"), r.x + 18.0, r.y + 40.0, 20.0, Theme::text()); ui.paragraph(t("ui.zusagen.leer_text"), r.x + 18.0, r.y + 70.0, 15.0, r.w - 36.0, Theme::text2()); return; }
    ui.text_semi(&crate::tf!("ui.zusagen.kopf", laufend, offen), r.x + 18.0, r.y + 30.0, 17.0, if offen > 0 { Theme::achtung() } else { Theme::text() });
    // columns as shares of the width
    let sp = [0.0, 0.19, 0.40, 0.52, 0.735].map(|a| r.x + 18.0 + a * (r.w - 40.0));
    let breit = |k: usize| sp.get(k + 1).copied().unwrap_or(r.x + r.w - 22.0) - sp[k] - 14.0;
    for (k, s) in ["wem", "was", "frist", "stand", "folge"].iter().enumerate() { ui.text(t(&format!("ui.zusagen.spalte.{s}")), sp[k], r.y + 58.0, 13.0, Theme::gedaempft()); } // roh
    const ZH: f32 = 66.0;
    let area = Rect::new(r.x, r.y + 68.0, r.w, r.h - 76.0);
    let vis = ((area.h / ZH) as usize).max(1);
    let start = scroll_rows(ui, v, area, l.len(), vis);
    let abs = c.abs();
    for (k, z) in l.iter().skip(start).take(vis).enumerate() {
        let rr = Rect::new(area.x + 6.0, area.y + k as f32 * ZH, area.w - 20.0, ZH);
        if ui.hover(rr) { rrect(rr.x, rr.y + 2.0, rr.w, rr.h - 4.0, 6.0, Theme::ueberlagerung()); }
        draw_rectangle(rr.x + 12.0, rr.y, rr.w - 24.0, 1.0, Theme::linie());
        let cy = rr.y + ZH * 0.5;
        if let Some(p) = z.pid { let pl = &c.world.players[p]; ui.player_photo(sp[0] + 18.0, cy, 18.0, pl.id, &pl.name); } else { ui.avatar(sp[0] + 18.0, cy, 18.0, &z.wem); }
        ui.text_passend(&z.wem, sp[0] + 46.0, cy + 5.0, 16.0, breit(0) - 46.0, 2, Theme::text());
        ui.text_passend(&z.was, sp[1], cy + 5.0, 16.0, breit(1), 2, Theme::text());
        let farbe = match z.lage { Lage::Offen => Theme::achtung(), Lage::Gut | Lage::Gehalten => Theme::gut(), Lage::Neutral => Theme::text2(), Lage::Gebrochen => Theme::problem() };
        let fertig = matches!(z.lage, Lage::Gehalten | Lage::Gebrochen);
        let rest = z.frist.filter(|_| !fertig).map(|f| f.saturating_sub(abs));
        let dringend = z.lage == Lage::Offen && rest.is_some_and(|n| n <= 7);
        ui.text_passend(&z.frist_text, sp[2], if rest.is_some() { cy - 3.0 } else { cy + 5.0 }, 15.0, breit(2), 1, if dringend { Theme::problem() } else { Theme::text() });
        if let Some(n) = rest { ui.text(&if n == 0 { t("ui.frist.heute").to_string() } else { crate::tf!("ui.frist.tage", n) }, sp[2], cy + 17.0, 13.0, if dringend { Theme::problem() } else { Theme::gedaempft() }); }
        draw_circle(sp[3] + 5.0, cy, 5.0, if dringend { Theme::problem() } else { farbe });
        let stand = match z.lage { Lage::Gehalten => t("ui.zusage.stand.gehalten"), Lage::Gebrochen => t("ui.zusage.stand.gebrochen"), _ => &z.stand };
        ui.text_passend(stand, sp[3] + 18.0, cy + 5.0, 15.0, breit(3) - 18.0, 2, Theme::text());
        if !fertig {
            let zeilen = ui.wrap(&z.folge, 13.0, breit(4));
            let oben = cy + 5.0 - (zeilen.len().min(3) as f32 - 1.0) * 8.5;
            for (i, s) in zeilen.iter().take(3).enumerate() { ui.text(s, sp[4], oben + i as f32 * 17.0, 13.0, Theme::text2()); }
        }
        if ui.hit(rr) {
            let brief = c.inbox.iter().find(|m| !z.meldung.is_empty() && m.action_art() == Some(z.meldung)).map(|m| m.id);
            if let Some(p) = z.pid { v.sel_player = Some(p); v.go(Page::Spielerprofil); }
            else if let Some(id) = brief { v.sel_msg = Some(id); v.go(Page::Posteingang); }
            else { v.go(if z.wem == c.club().name { Page::Optionen } else { Page::Praesidium }); }
            return;
        }
    }
}
