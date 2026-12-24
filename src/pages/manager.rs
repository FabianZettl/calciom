use super::*;

pub(super) fn manager_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    c.manager_an();
    let (l, r) = links_rechts();
    ui.card_titled(l, crate::inhalt::t("uebersicht.faehigkeiten"), Theme::akzent());
    for i in 0..7 {
        let yy = l.y + 72.0 + i as f32 * 56.0;
        draw_rectangle(l.x + 14.0, yy + 19.0, l.w - 28.0, 1.0, Theme::linie());
        ui.text(crate::rest3::werte_de_t()[i], l.x + 14.0, yy, 17.0, Theme::text());
        ui.bar(l.x + 220.0, yy - 10.0, l.w - 300.0, 10.0, c.mgr_wert(i) / 100.0, Theme::akzent());
        ui.title_right(&format!("{:.0}", c.mgr_wert(i)), l.x + l.w - 14.0, yy + 4.0, 28.0, Theme::text());
    }
    ui.card_titled(r, crate::inhalt::t("ui.seiten.zustand_und_stil"), Theme::gold());
    for (i, (n, w)) in [(crate::inhalt::t("ui.seiten.energie"), c.mgr.energie), (crate::inhalt::t("ui.seiten.stress"), c.mgr.stress), (crate::inhalt::t("manager.wert.motivation"), c.mgr.motivation)].iter().enumerate() {
        let yy = r.y + 72.0 + i as f32 * 56.0;
        draw_rectangle(r.x + 14.0, yy + 19.0, r.w - 28.0, 1.0, Theme::linie());
        ui.text(n, r.x + 14.0, yy, 17.0, Theme::text());
        ui.bar(r.x + 160.0, yy - 10.0, r.w - 240.0, 10.0, w / 100.0, if (i == 1) == (*w > 60.0) { Theme::problem() } else { Theme::gut() });
        ui.title_right(&format!("{:.0}", w), r.x + r.w - 14.0, yy + 4.0, 28.0, Theme::text());
    }
    ui.text(&crate::tf!("gm.mg.hero.stil", c.stil().map(|i| crate::rest3::stile_de_t()[i]).unwrap_or(crate::inhalt::t("ui.seiten.noch_nicht_erkennbar"))), r.x + 14.0, r.y + 260.0, 20.0, Theme::text());
    ui.paragraph(crate::inhalt::t("ui.seiten.ab_stress_70_oder_energie"), r.x + 14.0, r.y + 296.0, 16.0, r.w - 28.0, Theme::text2());
    if ui.button(Rect::new(r.x + 14.0, r.y + 370.0, 240.0, 40.0), crate::inhalt::t("ui.seiten.freizeit_nehmen"), false) { match c.freizeit() { Ok(()) => v.toast(crate::inhalt::t("ui.seiten.durchatmen"), true), Err(e) => v.toast(&e, false) } }
}

pub(super) fn tagebuch(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let area = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card_titled(area, crate::inhalt::t("ui.seiten.tagebuch_jede_wirkung_mit_ihrem"), Theme::akzent());
    let vis = ((area.h - 70.0) / 28.0) as usize;
    let n = c.mensch.gruende.len();
    let start = scroll_rows(ui, v, area, n, vis);
    for (k, g) in c.mensch.gruende.iter().rev().skip(start).take(vis).enumerate() {
        let yy = area.y + 64.0 + k as f32 * 28.0;
        ui.text(&date::short(g.abs / date::SEASON_DAYS, g.abs % date::SEASON_DAYS), area.x + 14.0, yy, 15.0, Theme::gedaempft());
        ui.text(&ui.fit(&crate::tf!("profil.kurz_text", crate::inhalt::anzeige(&g.bezug), crate::inhalt::anzeige(&g.was)), 15.0, 300.0), area.x + 110.0, yy, 15.0, Theme::text());
        draw_rectangle(area.x + 14.0, yy + 9.0, area.w - 28.0, 1.0, Theme::linie());
        ui.text(&ui.fit(&g.grund, 15.0, area.w - 560.0), area.x + 430.0, yy, 15.0, Theme::text2());
        if g.wert != 0.0 { ui.text_right(&format!("{:+.1}", g.wert), area.x + area.w - 14.0, yy, 15.0, if g.wert > 0.0 { Theme::gut() } else { Theme::problem() }); }
    }
}

/// The coach's all-time record (Fabian 28.11.): tiles with the totals, the share of wins, draws and defeats, and one
/// row per club and season.
pub(super) fn bilanz_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    let zeilen = c.karrierebilanz();
    let mut s = [0u32; 5];
    for z in &zeilen { for i in 0..5 { s[i] += z.2[i]; } }
    let n = s[0] + s[1] + s[2];
    let (x, w) = (x0() + 4.0, cbreite());
    // the tiles: matches, won, drawn, lost, goals, win rate
    let quote = if n > 0 { format!("{:.0} %", 100.0 * s[0] as f32 / n as f32) } else { "–".into() }; // roh
    let kacheln = [(t("ui.bilanz.spiele"), n.to_string(), Theme::verein()), (t("ui.bilanz.siege"), s[0].to_string(), Theme::gut()), (t("ui.bilanz.remis"), s[1].to_string(), Theme::achtung()),
        (t("ui.bilanz.niederlagen"), s[2].to_string(), Theme::problem()), (t("ui.bilanz.tore"), format!("{}:{}", s[3], s[4]), Theme::akzent()), (t("ui.bilanz.quote"), quote, Theme::gold())]; // roh
    let kw = (w - 5.0 * 12.0) / 6.0;
    for (i, (label, wert, farbe)) in kacheln.iter().enumerate() {
        let r = Rect::new(x + i as f32 * (kw + 12.0), seite_oben(), kw, 104.0);
        ui.card(r);
        draw_rectangle(r.x + 12.0, r.y, r.w - 24.0, 3.0, *farbe);
        ui.title(&ui.fit(wert, 34.0, r.w - 28.0), r.x + 16.0, r.y + 56.0, 34.0, Theme::text());
        ui.text(&ui.fit(label, 15.0, r.w - 28.0), r.x + 16.0, r.y + 86.0, 15.0, Theme::text2());
    }
    // wins, draws and defeats as one bar
    let by = seite_oben() + 124.0;
    rrect(x, by, w, 10.0, 5.0, Theme::ueberlagerung());
    if n > 0 {
        let mut bx = x;
        for (k, farbe) in [(s[0], Theme::gut()), (s[1], Theme::achtung()), (s[2], Theme::problem())] { let bw = w * k as f32 / n as f32; draw_rectangle(bx, by, bw, 10.0, farbe); bx += bw; }
    }
    // one row per club and season
    let r = Rect::new(x, by + 28.0, w, hoehe() - by - 44.0);
    ui.card_titled(r, t("ui.bilanz.stationen"), Theme::verein());
    if zeilen.is_empty() { ui.paragraph(t("ui.bilanz.keine"), r.x + 16.0, r.y + 70.0, 16.0, r.w - 32.0, Theme::text2()); return; }
    let sp = [r.w * 0.42, r.w * 0.50, r.w * 0.58, r.w * 0.66, r.w * 0.74, r.w * 0.84, r.w - 16.0];
    let kopf = [t("ui.bilanz.spiele"), t("ui.bilanz.siege"), t("ui.bilanz.remis"), t("ui.bilanz.niederlagen"), t("ui.bilanz.tore"), t("ui.bilanz.schnitt")];
    for (i, k) in kopf.iter().enumerate() { ui.text_right(&ui.fit(k, 13.0, r.w * 0.08 - 6.0), r.x + sp[i + 1], r.y + 62.0, 13.0, Theme::gedaempft()); }
    let zh = 34.0;
    let sichtbar = ((r.h - 110.0) / zh).max(1.0) as usize;
    let start = scroll_rows(ui, v, r, zeilen.len(), sichtbar);
    for (k, (verein, saison, b)) in zeilen.iter().skip(start).take(sichtbar).enumerate() {
        let y = r.y + 96.0 + k as f32 * zh;
        if k % 2 == 0 { rrect(r.x + 8.0, y - 22.0, r.w - 16.0, zh - 2.0, 6.0, Theme::erhoehung()); }
        if let Some(i) = c.world.clubs.iter().position(|x| &x.name == verein) { ui.club_crest(r.x + 30.0, y - 6.0, 11.0, c.world.clubs[i].id, club_color(c, i).0, &c.world.clubs[i].short); }
        ui.text_semi(&ui.fit(verein, 16.0, r.w * 0.28), r.x + 52.0, y, 16.0, Theme::text());
        ui.text(&date::season_label(*saison), r.x + r.w * 0.32, y, 15.0, Theme::text2());
        let spiele = b[0] + b[1] + b[2];
        let schnitt = if spiele > 0 { format!("{:.2}", (3 * b[0] + b[1]) as f32 / spiele as f32) } else { "–".into() }; // roh
        let werte = [spiele.to_string(), b[0].to_string(), b[1].to_string(), b[2].to_string(), format!("{}:{}", b[3], b[4]), schnitt]; // roh
        for (i, wv) in werte.iter().enumerate() { ui.text_right(wv, r.x + sp[i + 1], y, 16.0, Theme::text()); }
    }
    ui.text(t("ui.bilanz.hinweis"), r.x + 16.0, r.y + r.h - 14.0, 13.0, Theme::gedaempft());
}
