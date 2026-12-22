//! Tactic styles and tactic fit (Fabian 29.11.): the style list with intensity, complexity, the staff's view and a
//! thumbs up when the squad carries it; mentality in seven steps; the formations with and without the ball; roles per
//! slot with and without the ball, with the player's stars, and the list of who fits a slot best.
use super::*;
use crate::taktik9::{self, FREI, IDEEN};

/// A drawn thumbs up (the fonts have no emoji): fist and raised thumb.
fn daumen(x: f32, y: f32, col: Color) {
    rrect(x, y + 6.0, 14.0, 12.0, 3.0, col);
    rrect(x + 1.0, y - 2.0, 5.0, 11.0, 2.5, col);
}

/// The name of a role: a game playing style ("stil:<n>", the game's own names) or one without the ball.
pub(super) fn rollen_name(id: &str) -> String {
    match id.strip_prefix("stil:") { // roh
        Some(n) => tx_liste("spp.stil").get(n.parse::<usize>().unwrap_or(0)).copied().unwrap_or("?").to_string(),
        None => crate::inhalt::t(&format!("ui.eignung.ohne.{id}")).to_string(),
    }
}

fn stufe_wort(n: u8) -> &'static str { crate::inhalt::t(&format!("ui.stil.stufe.{}", n.clamp(1, 3))) }

/// Tab "Style": the list on the left, the chosen style, mentality and formations on the right.
pub(super) fn stil_seite(ui: &mut Ui, c: &mut Career) {
    let t = crate::inhalt::t;
    if !c.t9.aktiv { c.t9 = taktik9::Taktik9::aus_tactic(&c.tactic); c.taktik9_anwenden(); }
    let h = hoehe() - seite_oben() - 16.0;
    let l = Rect::new(x0() + 4.0, seite_oben(), cbreite() * 0.42, h);
    ui.card_titled(l, t("ui.stil.titel"), Theme::akzent());
    let zh = ((l.h - 52.0) / IDEEN.len() as f32).min(76.0);
    let gross = zh >= 62.0;
    for (i, k) in IDEEN.iter().enumerate() {
        let r = Rect::new(l.x, l.y + 44.0 + i as f32 * zh, l.w, zh);
        let gewaehlt = c.t9.idee as usize == i;
        zeilen_grund(ui, r, "", gewaehlt);
        if gewaehlt { draw_rectangle(r.x, r.y, 4.0, r.h, Theme::akzent()); }
        let name = t(&format!("ui.t9.idee.{k}"));
        let name = if gewaehlt && c.t9.angepasst { crate::tf!("ui.t9.angepasst", name) } else { name.to_string() };
        let (g1, g2, y1) = if gross { (19.0, 14.0, r.y + 27.0) } else { (15.0, 11.5, r.y + 19.0) };
        ui.text_semi(&ui.fit(&name, g1, r.w - 60.0), r.x + 16.0, y1, g1, Theme::text());
        // what the style stands for, in one or two short sentences (Fabian 29.11.: instead of the tags)
        ui.text_passend(t(&format!("ui.stil.{k}.text")), r.x + 16.0, y1 + g2 + 5.0, g2, r.w - 66.0, 2, Theme::text2());
        if i != FREI && c.stil_luecken(i).map_or(false, |l| l.is_empty()) { daumen(r.x + r.w - 30.0, r.y + r.h / 2.0 - 10.0, Theme::gut()); }
        if ui.hit(r) && !gewaehlt { c.stil_waehlen(i); }
    }
    // right: the chosen style
    let rr = Rect::new(l.x + l.w + 12.0, seite_oben(), cbreite() - l.w - 12.0, h);
    let i = (c.t9.idee as usize).min(FREI);
    ui.card_titled(rr, t(&format!("ui.t9.idee.{}", IDEEN[i])), Theme::gold());
    let (x, w) = (rr.x + 16.0, rr.w - 32.0);
    let mut y = rr.y + 66.0;
    if i == FREI {
        y = ui.paragraph(t("ui.stil.frei_text"), x, y, 15.0, w, Theme::text2()) + 14.0;
    } else {
        // the staff's view: two strengths, two risks, in football words
        ui.text_semi(&crate::tf!("ui.stil.stab", c.co_name), x, y, 14.0, Theme::akzent());
        y += 22.0;
        for (vorz, farbe, art) in [("+", Theme::gut(), "plus"), ("−", Theme::problem(), "minus")] { // roh
            for n in 1..=2 {
                ui.text_semi(vorz, x, y + 2.0, 16.0, farbe);
                y = ui.paragraph(t(&format!("ui.stil.{}.{art}.{n}", IDEEN[i])), x + 18.0, y, 14.0, w - 18.0, Theme::text()) + 6.0;
            }
        }
        let luecken = c.stil_luecken(i);
        let fehlt: Vec<&str> = luecken.iter().flatten().map(|k| t(k)).collect();
        y += 8.0;
        if luecken.is_none() { y = ui.paragraph(t("ui.stil.passt_unbekannt"), x, y, 14.0, w, Theme::gedaempft()) + 16.0; }
        else if fehlt.is_empty() { daumen(x, y - 14.0, Theme::gut()); ui.text(t("ui.stil.passt"), x + 22.0, y, 14.0, Theme::gut()); y += 34.0; }
        else { y = ui.paragraph(&crate::tf!("ui.stil.passt_nicht", fehlt.join(", ")), x, y, 14.0, w, Theme::achtung()) + 16.0; }
    }
    // mentality: the style sets the default, changeable
    ui.text_semi(t("ui.live.mentalitaet"), x, y + 4.0, 14.0, Theme::text2());
    ui.text_right(t(&format!("ui.t9.ment.{}", c.t9.mentalitaet.clamp(1, 7))), x + w, y + 4.0, 14.0, Theme::akzent());
    if let Some(m) = ui.slider(Rect::new(x, y + 12.0, w, 14.0), c.t9.mentalitaet.clamp(1, 7) as i32, 1, 7) { c.t9.mentalitaet = m as u8; c.t9.angepasst = true; c.taktik9_anwenden(); }
    y += 44.0;
    // transitions (Fabian 29.11.): after losing the ball counter-press or regroup (the gegenpressing switch, into FL27
    // through the defensive style); after winning it as the sliders say, counter at once or hold shape (attack style)
    let hw = (w - 12.0) / 2.0;
    ui.text_semi(t("ui.umschalten.verlust"), x, y + 4.0, 13.0, Theme::text2());
    ui.text_semi(t("ui.umschalten.gewinn"), x + hw + 12.0, y + 4.0, 13.0, Theme::text2());
    if let Some(j) = ui.segment(Rect::new(x, y + 12.0, hw, 28.0), &[t("ui.umschalten.auto"), t("ui.t9.s.gegenpressing"), t("ui.umschalten.ordnen")], if c.t9.schalter[0] { 1 } else if c.t9.ordnen { 2 } else { 0 }) { c.t9.schalter[0] = j == 1; c.t9.ordnen = j == 2; c.t9.angepasst = true; c.taktik9_anwenden(); }
    if let Some(j) = ui.segment(Rect::new(x + hw + 12.0, y + 12.0, hw, 28.0), &[t("ui.umschalten.auto"), t("ui.umschalten.kontern"), t("ui.umschalten.ruhe")], c.t9.nach_gewinn.min(2) as usize) { c.t9.nach_gewinn = j as u8; c.t9.angepasst = true; c.taktik9_anwenden(); }
    y += 58.0;
    // formations with and without the ball: the style's three suggestions, below them the whole choice
    for (k, titel) in [t("ui.taktik.mit_ball"), t("ui.taktik.gegen_ball")].iter().enumerate() {
        let wert = if k == 0 { c.formation_ball } else { c.formation_gegen };
        ui.text_semi(titel, x, y + 4.0, 14.0, Theme::text2());
        let vor = taktik9::stil_formationen(i, if k == 0 { "ip" } else { "oop" }); // roh
        let mut neu: Option<Option<usize>> = None;
        if !vor.is_empty() {
            ui.text(t("ui.stil.vorschlag"), x + 150.0, y + 4.0, 12.0, Theme::gedaempft());
            let namen: Vec<&str> = vor.iter().map(|&f| FORMATIONS[f]).collect();
            let sel = wert.and_then(|f| vor.iter().position(|&v| v == f)).unwrap_or(usize::MAX);
            if let Some(j) = ui.segment(Rect::new(x, y + 12.0, w, 28.0), &namen, sel) { neu = Some(Some(vor[j])); }
            y += 34.0;
        }
        let mut alle: Vec<&str> = vec![t("ui.taktik.wie_grund")];
        alle.extend(FORMATIONS.iter().copied());
        if let Some(j) = ui.segment(Rect::new(x, y + 12.0, w, 26.0), &alle, wert.map_or(0, |f| f + 1)) { neu = Some(if j == 0 { None } else { Some(j - 1) }); }
        if let Some(f) = neu { if k == 0 { c.formation_ball = f; c.frei_ball.clear(); } else { c.formation_gegen = f; c.frei_gegen.clear(); } }
        y += 62.0;
    }
    // rest defence: who stays behind the ball when we attack (formation with the ball, attacking full-backs go)
    let hinten = c.absicherung_mit_ball();
    let soll = crate::regeln::f("spielideen", "wirkung.absicherung_soll") as usize;
    ui.text(&crate::tf!("ui.absicherung.zeile", hinten), x, y + 4.0, 14.0, if hinten >= soll { Theme::gut() } else if hinten + 1 >= soll { Theme::achtung() } else { Theme::problem() });
    y += 26.0;
    // familiarity: how well the team knows the plan and how fast it learns this one
    let fam = c.club().fam;
    let lernt = if i == FREI { t("ui.stil.stufe.2") } else { stufe_wort(taktik9::stil_zahl(i, "komplex")) };
    ui.text(&crate::tf!("ui.stil.vertraut", format!("{fam:.0}"), lernt), x, y + 4.0, 14.0, Theme::text());
    ui.bar(x, y + 12.0, w, 6.0, fam / 100.0, Theme::akzent());
    ui.paragraph(t("ui.stil.hinweis"), x, (y + 34.0).max(rr.y + rr.h - 60.0), 12.0, w, Theme::gedaempft());
}
