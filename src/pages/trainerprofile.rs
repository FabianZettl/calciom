use super::*;
use crate::taktik9::{IDEEN, REGLER, SCHALTER};

// Coaches of the world (mysteini 26.12.): Welt › Vereine › Trainer shows every coach's profile (formations, playing
// idea, the nine sliders, mentality, after winning the ball, crosses, switches, where it comes from), the club page shows
// it in its middle panel, and Settings › Advanced › Coach profiles (admin) edits it, during the season too.

fn t(k: &str) -> &'static str { crate::inhalt::t(k) }

thread_local! {
    /// Every formation of the world by name (for the admin steppers), filled once.
    static FORMATIONEN: std::cell::RefCell<Vec<(String, Vec<(u8, u8, u8)>)>> = const { std::cell::RefCell::new(vec![]) };
}
fn formationen(c: &Career) -> Vec<(String, Vec<(u8, u8, u8)>)> {
    FORMATIONEN.with(|f| {
        if f.borrow().is_empty() {
            let mut v: Vec<(String, Vec<(u8, u8, u8)>)> = vec![];
            for k in 0..c.world.clubs.len() {
                if let Some((h, z)) = c.world.trainer_zwei_formationen(k) {
                    for x in [h, z] { let n = crate::fl27::formation_name(x); if !n.is_empty() && !v.iter().any(|y| y.0 == n) { v.push((n, x.to_vec())); } }
                }
            }
            v.sort_by(|a, b| a.0.cmp(&b.0));
            *f.borrow_mut() = v;
        }
        f.borrow().clone()
    })
}

/// The coach's head: photo, name and nation, tags, both formations, the bank's description. Returns the new y.
pub(super) fn trainer_kopf(ui: &mut Ui, c: &Career, k: usize, x: f32, y: f32, w: f32, farbe: Color, text_max: usize) -> f32 {
    let cl = &c.world.clubs[k];
    let name = cl.trainer.as_ref().map_or(cl.manager.clone(), |t| t.name.clone());
    if name.is_empty() { ui.text(t("tt.kein_trainer"), x, y + 14.0, 14.0, Theme::text2()); return y + 26.0; }
    let foto = ui.trainer_id(&name).is_some_and(|id| ui.trainer_foto(crate::ui::FotoArt::Kreis(x + 28.0, y + 30.0, 28.0), id));
    let (tx, tw) = if foto { (x + 68.0, w - 68.0) } else { (x, w) };
    let zeile = match cl.trainer.as_ref() {
        Some(tr) => { let seit = match tr.seit.strip_prefix('S') { Some(s) => date::season_label(s.parse().unwrap_or(0)), None => tr.seit.clone() }; crate::tf!("ui.trainer.zeile", tr.name, tr.nat, crate::tf!("tb.seit", seit)) }
        None => format!("{} · {}", crate::inhalt::anzeige(&cl.manager), t("tt.erfunden")),
    };
    ui.text_semi(&ui.fit(&zeile, 15.0, tw), tx, y + 12.0, 15.0, Theme::text());
    let mut teile: Vec<String> = cl.trainer.as_ref().map(|tr| tr.tags.iter().take(4).map(|x| t(&format!("tb.tag.{x}")).to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
    if let Some((h, z)) = c.world.trainer_zwei_formationen(k) { teile.push(crate::tf!("ui.trainer.formation", crate::fl27::formation_name(h), crate::fl27::formation_name(z))); }
    ui.text(&ui.fit(&teile.join(" · "), 13.0, tw), tx, y + 32.0, 13.0, farbe_lesbar(farbe));
    let stil = cl.trainer.as_ref().map(|tr| tr.stil.clone()).unwrap_or_default();
    let mut yy = if stil.is_empty() || text_max == 0 { y + 44.0 } else {
        let s: String = if stil.chars().count() > text_max { format!("{}…", stil.chars().take(text_max).collect::<String>()) } else { stil };
        ui.paragraph(&s, tx, y + 52.0, 13.0, tw, Theme::text2()) + 8.0
    };
    if foto { yy = yy.max(y + 66.0); }
    yy
}

/// A formation on a small upright pitch (attacking upwards): depth 0…50 from the own goal, width 0…100 left to right.
fn formation_bild(ui: &Ui, r: Rect, f: &[(u8, u8, u8)], titel: &str, farbe: Color) {
    let h = r.h - 26.0;
    let w = (h * 68.0 / 105.0).min(r.w);
    let p = Rect::new(r.x + (r.w - w) / 2.0, r.y, w, h);
    rrect(p.x, p.y, p.w, p.h, 6.0, hex(0x1e5a35));
    let lc = Color::new(1.0, 1.0, 1.0, 0.35);
    draw_rectangle_lines(p.x + 4.0, p.y + 4.0, p.w - 8.0, p.h - 8.0, 1.5, lc);
    draw_line(p.x + 4.0, p.y + p.h / 2.0, p.x + p.w - 4.0, p.y + p.h / 2.0, 1.5, lc);
    draw_circle_lines(p.x + p.w / 2.0, p.y + p.h / 2.0, p.w * 0.13, 1.5, lc);
    for y in [p.y + 4.0, p.y + p.h - 4.0 - p.h * 0.16] { draw_rectangle_lines(p.x + p.w * 0.22, y, p.w * 0.56, p.h * 0.16, 1.5, lc); }
    for &(code, tiefe, quer) in f {
        let x = p.x + 12.0 + (quer.min(100) as f32 / 100.0) * (p.w - 24.0);
        let y = p.y + p.h - 14.0 - (tiefe.min(50) as f32 / 50.0) * (p.h - 28.0);
        draw_circle(x, y, 7.0, if code == 0 { Theme::gold() } else { farbe });
        draw_circle_lines(x, y, 7.0, 1.5, WHITE);
    }
    ui.text_center(titel, r.x + r.w / 2.0, r.y + r.h - 6.0, 14.0, Theme::text());
}

/// Five small marks for a value 1…5.
fn punkte(x: f32, y: f32, n: u8, farbe: Color) {
    for i in 0..5u8 { rrect(x + i as f32 * 12.0, y, 9.0, 9.0, 2.0, if i < n { farbe } else { alpha(Theme::text2(), 0.25) }); }
}

/// The playing style: idea, mentality, after winning the ball, then the sliders with marks (two columns when `spalten`),
/// crosses, the switches that are on and the source. Returns the new y.
pub(super) fn spielweise(ui: &mut Ui, c: &Career, k: usize, x: f32, y: f32, w: f32, farbe: Color, spalten: bool) -> f32 {
    let (pl, quelle) = c.world.trainer_taktik_von(k).unwrap_or_else(|| (c.world.trainer_taktik(k), 0));
    let fl = farbe_lesbar(farbe);
    let kopf = format!("{} · {} · {}", t(&format!("ui.t9.idee.{}", IDEEN[(pl.idee as usize).min(IDEEN.len() - 1)])), t(&format!("ui.t9.ment.{}", pl.mentalitaet.clamp(1, 7))), crate::tf!("tt.nach_gewinn_ist", t(["ui.umschalten.auto", "ui.umschalten.kontern", "ui.umschalten.ruhe"][pl.nach_gewinn.min(2) as usize])));
    ui.text_semi(&ui.fit(&kopf, 14.0, w), x, y + 14.0, 14.0, Theme::text());
    let mut y = y + 26.0;
    let n_sp = if spalten { 2 } else { 1 };
    let sw = (w - (n_sp - 1) as f32 * 16.0) / n_sp as f32;
    let mut reihen: Vec<(String, u8)> = REGLER.iter().enumerate().map(|(i, r)| (t(&format!("ui.t9.r.{r}")).to_string(), pl.regler[i])).collect();
    reihen.push((t("tt.flanken").to_string(), pl.flanken.clamp(1, 5)));
    let pro = reihen.len().div_ceil(n_sp);
    for (i, (name, wert)) in reihen.iter().enumerate() {
        let (sp, z) = (i / pro, i % pro);
        let (rx, ry) = (x + sp as f32 * (sw + 16.0), y + z as f32 * 20.0);
        ui.text(&ui.fit(name, 13.0, sw - 70.0), rx, ry + 14.0, 13.0, Theme::text2());
        if !spalten {
            let wort = if i < REGLER.len() { t(&format!("ui.t9.r.{}.{}", REGLER[i], wert)) } else { t(&format!("ui.t9.flanken.{wert}")) };
            ui.text_right(&ui.fit(wort, 13.0, sw * 0.35), rx + sw - 72.0, ry + 14.0, 13.0, Theme::text());
        }
        punkte(rx + sw - 60.0, ry + 5.0, *wert, fl);
    }
    y += pro as f32 * 20.0 + 6.0;
    let an: Vec<&str> = SCHALTER.iter().enumerate().filter(|(i, _)| pl.schalter[*i]).map(|(_, s)| t(&format!("ui.t9.s.{s}"))).collect();
    if !an.is_empty() { ui.text(&ui.fit(&an.join(" · "), 13.0, w), x, y + 12.0, 13.0, fl); y += 20.0; }
    let _ = quelle; // the source is shown on the admin page only (mysteini 26.12.)
    y
}

/// The left column of both pages: country and league, the league's clubs with their coaches. Returns the fields of
/// the league choice (drawn at the end of the page) and the chosen club.
fn liste(ui: &mut Ui, v: &mut View, c: &Career, l: Rect) -> (Vec<Auswahl>, usize) {
    let gruppen: Vec<(String, Vec<usize>)> = crate::pages::ligen_gruppen(c, |_| true);
    let liga = v.vereine_liga.unwrap_or(c.league());
    let felder = crate::pages::wettbewerb_felder(c, &gruppen, liga, Rect::new(l.x + 10.0, l.y + 10.0, l.w - 20.0, 36.0));
    if let Some((f, i)) = crate::pages::auswahl_vorher(ui, v, &felder) { let neu = crate::pages::wahl_umsetzen(&gruppen, liga, f, i); v.vereine_liga = Some(neu); v.sel_club = c.world.leagues[neu].teams.first().copied(); v.league_scroll = 0; }
    let liga = v.vereine_liga.unwrap_or(c.league());
    ui.card(l);
    let ts = c.world.leagues[liga].teams.clone();
    let platz = ((l.h - 64.0) / 30.0).max(1.0) as usize;
    let liste_r = Rect::new(l.x, l.y + 50.0, l.w, l.h - 54.0);
    let (vor, rad) = (v.league_scroll, crate::controller::rollt(ui, liste_r));
    if rad != 0.0 { v.league_scroll = (v.league_scroll as i32 - rad.signum() as i32).clamp(0, ts.len().saturating_sub(platz) as i32) as usize; }
    v.league_scroll = v.league_scroll.min(ts.len().saturating_sub(platz));
    crate::controller::liste(ui, liste_r, vor, v.league_scroll, ts.len(), platz);
    let gewaehlt = v.sel_club.filter(|x| ts.contains(x)).or(ts.first().copied()).unwrap_or(c.own);
    for (i, &k) in ts.iter().enumerate().skip(v.league_scroll).take(platz) {
        let yy = l.y + 56.0 + (i - v.league_scroll) as f32 * 30.0;
        let rr = Rect::new(l.x + 6.0, yy, l.w - 12.0, 28.0);
        if gewaehlt == k { rrect(rr.x, rr.y, rr.w, rr.h, 6.0, alpha(Theme::akzent(), 0.16)); } else if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 6.0, Theme::erhoehung()); }
        let cl = &c.world.clubs[k];
        ui.club_crest(rr.x + 14.0, rr.y + 14.0, 10.0, cl.id, hex(cl.c1), &cl.short);
        ui.text(&ui.fit(&cl.name, 14.0, rr.w * 0.45), rr.x + 30.0, rr.y + 19.0, 14.0, Theme::text());
        let name = cl.trainer.as_ref().map_or(crate::inhalt::anzeige(&cl.manager).to_string(), |t| t.name.clone());
        ui.text_right(&ui.fit(&name, 13.0, rr.w * 0.42), rr.x + rr.w - 24.0, rr.y + 19.0, 13.0, Theme::text2());
        // a mark for a hand-set profile
        if c.world.trainer_taktik_von(k).is_some_and(|x| x.1 == 3) { draw_circle(rr.x + rr.w - 10.0, rr.y + 14.0, 4.0, Theme::gold()); }
        if ui.hit(rr) { v.sel_club = Some(k); }
    }
    (felder, gewaehlt)
}

fn spalten() -> (Rect, Rect) {
    let h = hoehe() - seite_oben() - 16.0;
    let lw = (cbreite() * 0.34).max(300.0);
    (Rect::new(x0() + 4.0, seite_oben(), lw, h), Rect::new(x0() + lw + 16.0, seite_oben(), cbreite() - lw - 12.0, h))
}

/// Welt › Vereine › Trainer: every coach's profile, league by league.
pub(super) fn trainerwelt(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let (l, r) = spalten();
    let (felder, k) = liste(ui, v, c, l);
    let farbe = club_color(c, k).0;
    ui.card_titled(r, &c.world.clubs[k].name.clone(), farbe);
    let (x, w) = (r.x + 18.0, r.w - 36.0);
    let mut y = trainer_kopf(ui, c, k, x, r.y + 50.0, w, farbe, 600);
    y += 8.0;
    ui.text_semi(&t("tt.spielweise").to_uppercase(), x, y + 12.0, 13.0, farbe_lesbar(farbe));
    draw_rectangle(x, y + 18.0, w, 2.0, alpha(farbe_lesbar(farbe), 0.5));
    let y_stil = y;
    y = spielweise(ui, c, k, x, y + 30.0, w.min(620.0), farbe, false);
    ui.paragraph(t("tt.wirkung"), x, y + 14.0, 13.0, w.min(620.0), Theme::text2());
    // both formations beside it when there is room
    let frei = w - 660.0;
    if frei >= 260.0 {
        if let Some((h, z)) = c.world.trainer_zwei_formationen(k) {
            let bw = ((frei - 20.0) / 2.0).min(220.0);
            let bx = x + w - 2.0 * bw - 20.0;
            let bh = bw * 105.0 / 68.0 + 26.0;
            let fl = farbe_lesbar(farbe);
            formation_bild(ui, Rect::new(bx, y_stil + 30.0, bw, bh), h, &format!("{} · {}", t("tt.haupt"), crate::fl27::formation_name(h)), fl);
            formation_bild(ui, Rect::new(bx + bw + 20.0, y_stil + 30.0, bw, bh), z, &format!("{} · {}", t("tt.zweit"), crate::fl27::formation_name(z)), fl);
        }
    }
    if ui.button(Rect::new(r.x + r.w - 200.0, r.y + r.h - 52.0, 182.0, 36.0), t("tt.bearbeiten"), false) { v.sel_club = Some(k); v.go(Page::TrainerAdmin); }
    crate::pages::auswahl_zeichnen(ui, v, &felder);
}

/// Settings › Advanced › Coach profiles (admin): every value of a coach's profile, also during the season. A change
/// counts at once (simulation, opponent plan, FL27 kick-off) and marks the profile as set by hand (source 3).
pub(super) fn trainer_admin(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let (l, r) = spalten();
    let (felder, k) = liste(ui, v, c, l);
    let farbe = club_color(c, k).0;
    let titel = format!("{} · {}", t("tt.admin.seite"), c.world.clubs[k].name);
    ui.card_titled(r, &titel, Theme::gold());
    let (x, w) = (r.x + 18.0, r.w - 36.0);
    let y0 = trainer_kopf(ui, c, k, x, r.y + 50.0, w, farbe, 0) + 6.0;
    let mut pl = c.world.trainer_taktik(k);
    let vorher = pl.clone();
    let (sp_w, zh) = ((w - 24.0) / 2.0, 34.0);
    let zeile = |ui: &mut Ui, sp: usize, z: usize, name: &str, wert: &str, zur: bool, vor: bool| -> Option<i32> {
        let (rx, ry) = (x + sp as f32 * (sp_w + 24.0), y0 + z as f32 * (zh + 6.0));
        ui.text(&ui.fit(name, 14.0, sp_w * 0.38), rx, ry + 22.0, 14.0, Theme::text2());
        stufe(ui, Rect::new(rx + sp_w * 0.4, ry, sp_w * 0.6, zh), wert, zur, vor)
    };
    // left: formations, idea, mentality, after winning, crosses; right: the nine sliders
    let fo = formationen(c);
    let (h, z) = c.world.trainer_zwei_formationen(k).map(|(h, z)| (h.to_vec(), z.to_vec())).unwrap_or_default();
    let pos = |f: &[(u8, u8, u8)]| { let n = crate::fl27::formation_name(f); fo.iter().position(|x| x.0 == n) };
    let mut neue_form: Option<(Vec<(u8, u8, u8)>, Vec<(u8, u8, u8)>)> = None;
    for (z_i, (titel, f)) in [(t("tt.haupt"), &h), (t("tt.zweit"), &z)].into_iter().enumerate() {
        let i = pos(f);
        let name = if f.len() == 11 { crate::fl27::formation_name(f) } else { "–".to_string() };
        if let Some(d) = zeile(ui, 0, z_i, titel, &name, !fo.is_empty(), !fo.is_empty()) {
            let j = (i.unwrap_or(0) as i32 + d).rem_euclid(fo.len().max(1) as i32) as usize;
            if let Some(n) = fo.get(j) { neue_form = Some(if z_i == 0 { (n.1.clone(), z.clone()) } else { (h.clone(), n.1.clone()) }); }
        }
    }
    let ideen = IDEEN.len();
    if let Some(d) = zeile(ui, 0, 2, t("tt.idee"), t(&format!("ui.t9.idee.{}", IDEEN[(pl.idee as usize).min(ideen - 1)])), true, true) { pl.idee = (pl.idee as i32 + d).rem_euclid(ideen as i32) as u8; }
    if let Some(d) = zeile(ui, 0, 3, t("tt.ment"), t(&format!("ui.t9.ment.{}", pl.mentalitaet.clamp(1, 7))), pl.mentalitaet > 1, pl.mentalitaet < 7) { pl.mentalitaet = (pl.mentalitaet as i32 + d).clamp(1, 7) as u8; }
    let ng = ["ui.umschalten.auto", "ui.umschalten.kontern", "ui.umschalten.ruhe"];
    if let Some(d) = zeile(ui, 0, 4, t("tt.nach_gewinn"), t(ng[pl.nach_gewinn.min(2) as usize]), true, true) { pl.nach_gewinn = (pl.nach_gewinn as i32 + d).rem_euclid(3) as u8; }
    if let Some(d) = zeile(ui, 0, 5, t("tt.flanken"), t(&format!("ui.t9.flanken.{}", pl.flanken.clamp(1, 5))), pl.flanken > 1, pl.flanken < 5) { pl.flanken = (pl.flanken as i32 + d).clamp(1, 5) as u8; }
    for (i, n) in REGLER.iter().enumerate() {
        let wert = pl.regler[i];
        if let Some(d) = zeile(ui, 1, i, t(&format!("ui.t9.r.{n}")), t(&format!("ui.t9.r.{n}.{wert}")), wert > 1, wert < 5) { pl.regler[i] = (wert as i32 + d).clamp(1, 5) as u8; }
    }
    // the switches below the left column
    let sy = y0 + 6.0 * (zh + 6.0) + 4.0;
    let bw = (sp_w - 8.0) / 2.0;
    for (i, s) in SCHALTER.iter().enumerate() {
        let b = Rect::new(x + (i % 2) as f32 * (bw + 8.0), sy + (i / 2) as f32 * (zh + 6.0), bw, zh);
        if ui.button(b, t(&format!("ui.t9.s.{s}")), pl.schalter[i]) { pl.schalter[i] = !pl.schalter[i]; }
    }
    let quelle = c.world.trainer_taktik_von(k).map_or(0, |x| x.1);
    let hy = y0 + 10.0 * (zh + 6.0) + 6.0;
    let mut q = crate::tf!("tt.quelle", t(&format!("tt.quelle.{}", crate::trainertaktik::QUELLEN[quelle.min(3) as usize])));
    let cl = &c.world.clubs[k];
    if let Some(f) = crate::trainertaktik::fifa_von(cl.trainer.as_ref().map_or(&cl.manager, |x| &x.name)).filter(|_| quelle == 2) { q = format!("{q} · {}", crate::tf!("tt.fifa", f.fifa, f.verein.clone())); }
    ui.text(&ui.fit(&q, 13.0, w), x, hy + 12.0, 13.0, if quelle == 3 { Theme::gold() } else { Theme::text2() });
    ui.paragraph(t("tt.admin.hinweis"), x, hy + 34.0, 13.0, w, Theme::text2());
    // back to what the data say
    if ui.button(Rect::new(r.x + r.w - 260.0, r.y + r.h - 52.0, 242.0, 36.0), t("tt.neu_berechnen"), false) {
        let p = c.pesdb_original();
        let plaene = p.as_deref().map(crate::trainertaktik::fl27_plaene).unwrap_or_default();
        let id = c.world.clubs[c.world.erste_von(k).unwrap_or(k)].id;
        // the idea of the data, not the one set by hand
        if let Some(cl) = c.world.clubs.get_mut(k) { if let Some(tr) = cl.trainer.as_mut() { tr.taktik = None; } else { cl.taktik_eigen = None; } }
        let (neu, q) = c.world.trainer_taktik_aus_daten(k, plaene.get(&id));
        c.world.trainer_taktik_setzen(k, neu, q);
        v.toast(t("tt.neu_berechnet"), true);
        crate::pages::auswahl_zeichnen(ui, v, &felder);
        return;
    }
    if ui.button(Rect::new(r.x + r.w - 460.0, r.y + r.h - 52.0, 182.0, 36.0), t("tt.ansehen"), false) { v.go(Page::Trainerwelt); }
    if let Some((h, z)) = neue_form { c.world.trainer_formationen_setzen(k, h, z); }
    if pl.regler != vorher.regler || pl.schalter != vorher.schalter || pl.idee != vorher.idee || pl.mentalitaet != vorher.mentalitaet || pl.nach_gewinn != vorher.nach_gewinn || pl.flanken != vorher.flanken {
        pl.angepasst = true;
        c.world.trainer_taktik_setzen(k, pl, 3);
    }
    crate::pages::auswahl_zeichnen(ui, v, &felder);
}
