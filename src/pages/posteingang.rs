use super::*;

// ================================================================ Posteingang
pub(super) fn posteingang(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // filter by kind: all, must decide, then the kind groups of postkarten.rs (Art::gruppe)
    let filters = [crate::inhalt::t("suche.gruppe.alle"), crate::inhalt::t("gm.in.kz.muss"), crate::inhalt::t("menu.posteingang.reiter.6"), crate::inhalt::t("zentrale.k.kader"), crate::inhalt::t("bereich.transfers"), crate::inhalt::t("ui.anzeige.Präsidium"), crate::inhalt::t("feed.art.journalist"), crate::inhalt::t("md.ui.posteingang.ungelesen")];
    tabs(ui, v, &filters);
    v.msg_filter = v.tab;
    let briefe: Vec<_> = c.briefe().collect();
    let list: Vec<usize> = briefe.iter().filter(|(_, m)| {
        // after 120 days a message is only in „Alle“ (medien.toml posteingang.bestand_tage)
        let frisch = abs_day(m.season, m.day) + 120 > c.abs();
        match v.msg_filter { 0 => true, 1 => m.action != Action::None && !m.done && !matches!(m.action, Action::Report { .. }), 7 => !m.read, g => frisch && art_von(m).gruppe() == g }
    }).map(|x| x.0).collect();
    let lw = 400.0;
    let area = Rect::new(x0() - 8.0, seite_oben(), lw, hoehe() - seite_oben() - 8.0);
    // Posteingang, five questions (1) and (2): one sentence on what waits, and this week's progress as a bar
    let abs = c.abs();
    let braucht = |m: &Msg| m.action != Action::None && !matches!(m.action, Action::Report { .. });
    let offen = briefe.iter().filter(|(_, m)| braucht(m) && !m.done).count();
    let heute = briefe.iter().filter(|(_, m)| braucht(m) && !m.done && m.pflicht > 0 && m.frist <= abs).count();
    let woche: Vec<&Msg> = briefe.iter().map(|(_, m)| &**m).filter(|m| braucht(m) && abs_day(m.season, m.day) + 7 > abs).collect();
    let erledigt = woche.iter().filter(|m| m.done).count();
    let satz = if offen == 0 { crate::inhalt::t("ui.post.kopf_nichts").to_string() } else { crate::tf!(if offen == 1 { "ui.post.kopf_eins" } else { "ui.post.kopf" }, offen, heute) };
    ui.text_semi(&ui.fit(&satz, 15.0, area.w - 28.0), area.x + 14.0, area.y + 24.0, 15.0, if heute > 0 { Theme::problem() } else { Theme::text() });
    let anteil = if woche.is_empty() { 1.0 } else { erledigt as f32 / woche.len() as f32 };
    rrect(area.x + 14.0, area.y + 34.0, area.w - 28.0, 6.0, 3.0, Theme::ueberlagerung());
    rrect(area.x + 14.0, area.y + 34.0, (area.w - 28.0) * anteil.max(0.02), 6.0, 3.0, Theme::gut());
    ui.text(&crate::tf!("ui.post.kopf_woche", erledigt, woche.len()), area.x + 14.0, area.y + 56.0, 12.0, Theme::gedaempft());
    let oben = 64.0;
    let vis = ((area.h - oben - 10.0) / 64.0) as usize;
    let start = scroll_rows(ui, v, area, list.len(), vis);
    if list.is_empty() { ui.title(crate::inhalt::t("pe.hub.leer"), area.x + 16.0, area.y + oben + 40.0, 22.0, Theme::text2()); }
    // the offers of a day are one row (angebote.rs)
    let gewaehlt = v.sel_msg.and_then(|id| c.inbox.iter().position(|m| m.id == id)).map(|i| c.brief_platz(i));
    for (k, &i) in list.iter().skip(start).take(vis).enumerate() {
        let r = Rect::new(area.x + 6.0, area.y + oben + 6.0 + k as f32 * 64.0, area.w - 22.0, 60.0);
        meldung_zeile(ui, c, r, &c.brief(i), gewaehlt == Some(i));
        if ui.hit(r) { v.sel_msg = Some(c.inbox[i].id); v.post_folgen = None; }
    }
    // the message fills the rest of the page to its edges
    let rx = area.x + lw + 8.0;
    let rd = Rect::new(rx, seite_oben() - 4.0, breite() - rx, hoehe() - seite_oben() + 4.0);
    draw_rectangle(rd.x, rd.y, 1.0, rd.h, Theme::linie());
    let Some(i) = v.sel_msg.and_then(|id| c.inbox.iter().position(|m| m.id == id)).map(|i| c.brief_platz(i)) else {
        ui.text(crate::inhalt::t("meldung.waehlen"), rd.x + 20.0, rd.y + 40.0, 19.0, Theme::text2());
        return;
    };
    c.brief_gelesen(i);
    meldung_zeichnen(ui, v, c, rd, i);
}
