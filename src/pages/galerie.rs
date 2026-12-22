use super::*;

/// Gallery (Club › History, feature "ingame_bilder"): the pictures of the own matches taken in FL27 and the full-screen
/// moments of a season, newest first; a click shows a picture full size.
pub(super) fn galerie_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    use crate::ingamebilder::{Bild, Moment};
    thread_local! { static SAISON: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) }; }
    let ganz = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let mut saisons: Vec<u32> = c.ingame_bilder.iter().map(|b| b.season).chain(c.momente.iter().map(|m| m.season)).collect();
    saisons.sort_unstable();
    saisons.dedup();
    let Some(&neueste) = saisons.last() else { ui.card(ganz); ui.empty(ganz, t("ui.galerie.leer")); return };
    let s = SAISON.with(|x| x.get()).filter(|s| saisons.contains(s)).unwrap_or(neueste);
    let i = saisons.iter().position(|x| *x == s).unwrap_or(0);
    if let Some(d) = stufe(ui, Rect::new(ganz.x + ganz.w - 200.0, ganz.y, 200.0, 30.0), &date::season_label(s), i > 0, i + 1 < saisons.len()) {
        SAISON.with(|x| x.set(Some(saisons[(i as i32 + d) as usize])));
        return;
    }
    // kept pictures lie outside the limit
    let mb: u64 = c.ingame_bilder.iter().filter(|b| !b.behalten).map(|b| b.groesse).sum::<u64>() / 1_000_000;
    let behalten = c.ingame_bilder.iter().filter(|b| b.behalten).count();
    let mut kopf = crate::tf!("ui.galerie.platz", c.ingame_bilder.len(), mb, crate::regeln::f("ingame_bilder", "max_mb") as u32); // roh
    if behalten > 0 { kopf = format!("{kopf} · {}", crate::tf!("ui.galerie.behalten_zahl", behalten)); }
    ui.text(&kopf, ganz.x + 4.0, ganz.y + 20.0, 14.0, Theme::text2());
    // pictures and moments of the season, newest first
    enum E<'a> { B(&'a Bild), M(&'a Moment) }
    let mut l: Vec<(u32, E)> = c.ingame_bilder.iter().filter(|b| b.season == s).map(|b| (b.abs, E::B(b))).chain(c.momente.iter().filter(|m| m.season == s).map(|m| (m.abs, E::M(m)))).collect();
    // a day's big moment leads its pictures
    l.sort_by_key(|x| (std::cmp::Reverse(x.0), matches!(x.1, E::B(_))));
    let ra = Rect::new(ganz.x, ganz.y + 40.0, ganz.w, ganz.h - 40.0);
    let sr = bereich(ui, v, ra);
    let spalten = ((ra.w + 12.0) / 312.0).floor().max(1.0) as usize;
    let bw = (ra.w - 12.0 * (spalten - 1) as f32 - 14.0) / spalten as f32;
    let (bh, zh) = (bw * 9.0 / 16.0, 48.0);
    let mut unten = ra.y;
    for (k, (abs, e)) in l.iter().enumerate() {
        let r = Rect::new(ra.x + (k % spalten) as f32 * (bw + 12.0), ra.y + (k / spalten) as f32 * (bh + zh + 12.0) - sr, bw, bh + zh);
        unten = unten.max(r.y + r.h);
        // only what is on screen loads its picture
        if r.y + r.h < ra.y || r.y > ra.y + ra.h { continue; }
        ui.card(r);
        let bild = Rect::new(r.x, r.y, r.w, bh);
        let datei = match e { E::B(b) => Some(b.datei.as_str()), E::M(m) => m.bild.as_deref() };
        match datei.and_then(|d| crate::ingamebilder::textur(c, d, true)) {
            Some(tx) => crate::ingamebilder::zeichnen(&tx, bild, if matches!(e, E::M(_)) { Color::new(0.5, 0.5, 0.5, 1.0) } else { WHITE }),
            None => rrect(bild.x, bild.y, bild.w, bild.h, 10.0, match e { E::M(m) => club_color(c, m.feier.club.unwrap_or(c.own)).0, E::B(_) => Theme::erhoehung() }),
        }
        let datum = date::short(*abs / date::SEASON_DAYS, *abs % date::SEASON_DAYS);
        let (zeile1, zeile2) = match e {
            E::B(b) => {
                let wer = b.spieler.map(|p| c.world.players[p].name.clone()).unwrap_or_default();
                (format!("{}' · {} {}", b.minute, t(&format!("ui.galerie.art.{}", b.art)), wer), format!("{} – {} · {datum}", c.world.clubs[b.h].short, c.world.clubs[b.a].short)) // roh
            }
            E::M(m) => {
                // milestones and the rest under the milestone word, as on the full-screen card
                let art = if matches!(m.feier.art.as_str(), "verletzung" | "sperre" | "neuzugang" | "titel" | "lizenz" | "gala" | "vertrag" | "derby" | "finale" | "siegerehrung") { t(&format!("ui.feier.art.{}", m.feier.art)) } else { t("ui.meilenstein.titel") }; // roh
                ui.text_center(&art.to_uppercase(), bild.x + bild.w / 2.0, bild.y + bild.h / 2.0 - 8.0, 13.0, Theme::gold_text()); // roh
                ui.text_center(&ui.fit(&m.feier.titel, 22.0, bild.w - 24.0), bild.x + bild.w / 2.0, bild.y + bild.h / 2.0 + 20.0, 22.0, WHITE);
                (m.feier.titel.clone(), datum)
            }
        };
        ui.text(&ui.fit(&zeile1, 14.0, r.w - 20.0), r.x + 10.0, r.y + bh + 20.0, 14.0, Theme::text());
        ui.text(&ui.fit(&zeile2, 12.0, r.w - 20.0), r.x + 10.0, r.y + bh + 38.0, 12.0, Theme::gedaempft());
        if let Some(d) = datei { if ui.hover(bild) { draw_rectangle_lines(bild.x, bild.y, bild.w, bild.h, 2.0, Theme::akzent()); } if ui.hit(bild) { crate::ingamebilder::gross_oeffnen(d); } }
    }
    bereich_ende(ra, sr, unten);
}
