use super::*;

/// The card „So hat es gewirkt“ after a talk: arrows for morale, trust, relationship, team spirit and the teammates it reached.
pub fn wirkung_karte(ui: &mut Ui, c: &mut Career) {
    let Some(w) = c.wirkung.clone() else { return };
    if crate::ui::jetzt() - w.seit > crate::regeln::f("entwicklung_pesm", "wellen.anzeige_sekunden") as f64 { c.wirkung = None; return; }
    let n = w.andere.len().min(6);
    let r = Rect::new(breite() - 440.0, hoehe() - 200.0 - n as f32 * 30.0, 420.0, 160.0 + n as f32 * 30.0);
    rrect(r.x, r.y, r.w, r.h, 12.0, Theme::flaeche());
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, Theme::akzent());
    let pl = &c.world.players[w.pid];
    ui.player_photo(r.x + 34.0, r.y + 36.0, 20.0, pl.id, &pl.name);
    ui.title(crate::inhalt::t("ui.wellen.titel"), r.x + 64.0, r.y + 32.0, 20.0, Theme::text());
    ui.text(&ui.fit(&w.grund, 13.0, r.w - 80.0), r.x + 64.0, r.y + 52.0, 13.0, Theme::text2());
    let zahl = |d: f32| { let s = format!("{d:+.1}").replace('-', "−"); if crate::inhalt::sprache() == crate::inhalt::Sprache::De { s.replace('.', ",") } else { s } };
    let pfeil = |ui: &Ui, x: f32, y: f32, name: &str, d: f32| {
        let col = if d > 0.05 { Theme::gut() } else if d < -0.05 { Theme::problem() } else { Theme::gedaempft() };
        ui.text(name, x, y, 14.0, Theme::text2());
        let (ax, ay) = (x + 102.0, y - 5.0);
        if d > 0.05 { draw_triangle(vec2(ax - 6.0, ay + 4.0), vec2(ax + 6.0, ay + 4.0), vec2(ax, ay - 6.0), col); }
        else if d < -0.05 { draw_triangle(vec2(ax - 6.0, ay - 4.0), vec2(ax + 6.0, ay - 4.0), vec2(ax, ay + 6.0), col); }
        else { draw_rectangle(ax - 6.0, ay - 1.0, 12.0, 2.0, col); }
        ui.text(&zahl(d), x + 114.0, y, 14.0, col);
    };
    pfeil(ui, r.x + 18.0, r.y + 84.0, crate::inhalt::t("ui.wellen.moral"), w.moral);
    pfeil(ui, r.x + 218.0, r.y + 84.0, crate::inhalt::t("ui.wellen.vertrauen"), w.vertrauen);
    pfeil(ui, r.x + 18.0, r.y + 108.0, crate::inhalt::t("ui.wellen.beziehung"), w.beziehung);
    pfeil(ui, r.x + 218.0, r.y + 108.0, crate::inhalt::t("ui.wellen.teamgeist"), w.teamgeist);
    if n == 0 { ui.text(crate::inhalt::t("ui.wellen.niemand"), r.x + 18.0, r.y + 140.0, 13.0, Theme::gedaempft()); }
    for (k, (q, d, g)) in w.andere.iter().take(6).enumerate() {
        let y = r.y + 136.0 + k as f32 * 30.0;
        let ql = &c.world.players[*q];
        ui.player_photo(r.x + 30.0, y + 6.0, 11.0, ql.id, &ql.name);
        ui.text(&ui.fit(&format!("{}: {}", ql.name, g), 13.0, r.w - 120.0), r.x + 48.0, y + 11.0, 13.0, Theme::text());
        ui.text_right(&zahl(*d), r.x + r.w - 14.0, y + 11.0, 13.0, if *d >= 0.0 { Theme::gut() } else { Theme::problem() });
    }
    if ui.hit(r) { c.wirkung = None; }
}

// ================================================================ Suche als Overlay und Lesezeichen (Punkt 6)
/// Every page reachable from the menu, with its name (for the search and the bookmarks).
pub fn alle_seiten(c: &Career) -> Vec<(Page, String)> {
    let mut v: Vec<(Page, String)> = vec![];
    for (_, haupt) in MENU.iter().chain([&EINSTELLUNGEN]) {
        for h in haupt.iter() { for (p, n) in reiter(*h, c) { if !v.iter().any(|x| x.0 == p) { v.push((p, n.to_string())); } } }
    }
    v
}
/// The search over the page: players, clubs and pages whose name holds the text; Enter opens the first, Esc closes.
/// Empty, it shows the bookmarks.
pub fn suche_overlay(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let r = Rect::new(breite() / 2.0 - 340.0, 70.0, 680.0, 700f32.min(hoehe() - 100.0));
    ui.tafel(r);
    ui.tippen(&mut v.suche_text, 60);
    let feld = Rect::new(r.x + 16.0, r.y + 16.0, r.w - 32.0, 44.0);
    rrect(feld.x, feld.y, feld.w, feld.h, 22.0, Theme::erhoehung());
    let cursor = if (crate::ui::jetzt() * 2.0) as i64 % 2 == 0 { "|" } else { "" };
    let leer = v.suche_text.is_empty();
    ui.text(&if leer { crate::inhalt::t("ui.suche.hinweis").to_string() } else { format!("{}{cursor}", v.suche_text) }, feld.x + 20.0, feld.y + 29.0, 18.0, if leer { Theme::gedaempft() } else { Theme::text() });
    let seiten = alle_seiten(c);
    if v.suche_fuer != v.suche_text {
        v.suche_fuer = v.suche_text.clone();
        let q = v.suche_text.to_lowercase();
        let mut t: Vec<(u8, usize)> = vec![];
        if q.chars().count() >= 2 {
            t.extend(seiten.iter().enumerate().filter(|(_, x)| x.1.to_lowercase().contains(&q)).map(|(i, _)| (2u8, i)).take(4));
            t.extend(c.world.clubs.iter().enumerate().filter(|(_, x)| x.name.to_lowercase().contains(&q)).map(|(i, _)| (1u8, i)).take(5));
            // former players too (Fabian 3.12.), after the active ones; those by market value, which everyone knows
            let mut sp: Vec<usize> = c.world.players.iter().enumerate().filter(|(_, x)| x.name.to_lowercase().contains(&q) && !x.ausgeblendet()).map(|(i, _)| i).collect();
            sp.sort_by(|a, b| { let (x, y) = (&c.world.players[*a], &c.world.players[*b]); (x.team == -2).cmp(&(y.team == -2)).then(if x.team == -2 { y.ovr.total_cmp(&x.ovr) } else { y.value.total_cmp(&x.value) }) });
            t.extend(sp.into_iter().take(8).map(|i| (0u8, i)));
        }
        v.suche_treffer = t;
    }
    let mut oeffnen: Option<(u8, usize)> = None;
    let mut y = r.y + 76.0;
    if leer {
        ui.text_semi(crate::inhalt::t("ui.suche.lesezeichen"), r.x + 20.0, y + 6.0, 14.0, Theme::gedaempft());
        y += 16.0;
        let marken: Vec<usize> = c.lesezeichen.iter().filter_map(|m| seiten.iter().position(|s| format!("{:?}", s.0) == *m)).collect();
        if marken.is_empty() { ui.paragraph(crate::inhalt::t("ui.suche.keine_lesezeichen"), r.x + 20.0, y + 20.0, 15.0, r.w - 40.0, Theme::text2()); }
        for i in marken { let z = Rect::new(r.x + 12.0, y, r.w - 24.0, 40.0); if zeile_suche(ui, c, z, (2, i), &seiten[i].1, crate::inhalt::t("ui.suche.seite")) { oeffnen = Some((2, i)); } y += 40.0; }
    } else if v.suche_treffer.is_empty() {
        ui.text(crate::inhalt::t("ui.suche.nichts"), r.x + 20.0, y + 20.0, 15.0, Theme::text2());
    }
    let ra = Rect::new(r.x, y - 4.0, r.w, r.y + r.h - 8.0 - (y - 4.0));
    let sr = bereich(ui, v, ra);
    y -= sr;
    for &(art, i) in v.suche_treffer.clone().iter() {
        let z = Rect::new(r.x + 12.0, y, r.w - 30.0, 40.0);
        let (name, wo) = match art {
            0 => { let pl = &c.world.players[i]; (pl.name.clone(), if pl.team >= 0 { format!("{} · {}", crate::world::pos_de(&pl.pos), c.world.clubs[pl.team as usize].name) } else if pl.team == -2 { c.ruhestand_kurz(i) } else { crate::inhalt::t("sc.profil.vereinslos").to_string() }) }
            1 => (c.world.clubs[i].name.clone(), crate::inhalt::t("ui.suche.verein").to_string()),
            _ => (seiten[i].1.clone(), crate::inhalt::t("ui.suche.seite").to_string()),
        };
        if zeile_suche(ui, c, z, (art, i), &name, &wo) { oeffnen = Some((art, i)); }
        y += 40.0;
    }
    bereich_ende(ra, sr, y);
    if ui.key_enter { oeffnen = oeffnen.or(v.suche_treffer.first().copied()); }
    if let Some((art, i)) = oeffnen {
        v.modal = Modal::None;
        v.suche_text.clear();
        match art { 0 => v.modal = Modal::Player(i), 1 => v.verein_oeffnen(c, i, if v.page == Page::Vereine { v.tab } else { 0 }), _ => v.go(seiten[i].0) }
        return;
    }
    if is_key_pressed(KeyCode::Escape) || (ui.clicked && !r.contains(ui.mouse)) { v.modal = Modal::None; v.suche_text.clear(); }
}
/// A hit with the player's face or the club's crest; `was`: kind (0 player, 1 club, 2 page) and index.
fn zeile_suche(ui: &mut Ui, c: &Career, z: Rect, was: (u8, usize), name: &str, wo: &str) -> bool {
    zeilen_grund(ui, z, if was.0 == 0 { &c.world.players[was.1].pos } else { "" }, false);
    let my = z.y + z.h / 2.0;
    match was {
        (0, i) => ui.player_photo(z.x + 28.0, my, 16.0, c.world.players[i].id, &c.world.players[i].name),
        (1, i) => ui.club_crest(z.x + 28.0, my, 14.0, c.world.clubs[i].id, club_color(c, i).0, &c.world.clubs[i].short),
        _ => {}
    }
    ui.text_semi(&ui.fit(name, 17.0, z.w * 0.5), z.x + 54.0, my + 6.0, 17.0, Theme::text());
    ui.text_right(&ui.fit(wo, 14.0, z.w * 0.38), z.x + z.w - 12.0, my + 5.0, 14.0, Theme::text2());
    ui.hit(z)
}

/// The right-click menu of a club in a table, a cup or a list (Fabian 24.11.): profile, squad, fixtures, and the
/// opponent report when it is our next opponent.
pub fn verein_kontext_menue(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let Some((k, pos)) = v.verein_kontext else { return };
    let t = crate::inhalt::t;
    let naechster = c.naechster_gegner() == Some(k);
    let mut punkte: Vec<(u8, &str)> = vec![(0, t("ui.vk.profil")), (1, t("ui.vk.kader")), (2, t("ui.vk.spielplan"))];
    if naechster { punkte.push((3, t("ui.vk.gegnerbericht"))); }
    let w = 240.0;
    let r = Rect::new(pos.x.min(breite() - w - 8.0), pos.y.min(hoehe() - 40.0 * punkte.len() as f32 - 50.0), w, 44.0 + 36.0 * punkte.len() as f32);
    ui.tafel(r);
    let (farbe, _) = club_color(c, k);
    ui.club_crest(r.x + 22.0, r.y + 22.0, 11.0, c.world.clubs[k].id, farbe, &c.world.clubs[k].short);
    ui.text_semi(&ui.fit(&c.world.clubs[k].name, 15.0, w - 56.0), r.x + 40.0, r.y + 27.0, 15.0, Theme::text());
    let mut wahl = None;
    for (i, (id, txt)) in punkte.iter().enumerate() {
        let z = Rect::new(r.x + 6.0, r.y + 40.0 + i as f32 * 36.0, w - 12.0, 32.0);
        rrect(z.x, z.y, z.w, z.h, 6.0, if ui.hover(z) { Theme::ueberlagerung() } else { Theme::flaeche() });
        ui.text(txt, z.x + 10.0, z.y + 21.0, 15.0, Theme::text());
        if ui.hit(z) { wahl = Some(*id); }
    }
    match wahl {
        Some(i @ 0..=2) => { v.verein_kontext = None; v.verein_oeffnen(c, k, [0, vereinsseite::KADER, vereinsseite::SPIELPLAN][i as usize]); }
        Some(_) => { v.verein_kontext = None; v.go(Page::Vorbereitung); }
        None => if (ui.clicked && !r.contains(ui.mouse)) || is_key_pressed(KeyCode::Escape) { v.verein_kontext = None; },
    }
}
/// A club's matches of the season (Fabian 26.11., roadmap, after his example): left the list by month with time,
/// venue, result and competition; right the chosen match with scorers, cards and grades, and the earlier meetings.
pub fn spielplan_modal(ui: &mut Ui, v: &mut View, c: &Career, k: usize) {
    let w = (cbreite() - 40.0).min(1240.0);
    let r = Rect::new(x0() + cbreite() / 2.0 - w / 2.0, seite_oben() - 40.0, w, hoehe() - seite_oben() + 20.0);
    let (farbe, _) = club_color(c, k);
    ui.card_titled(r, &crate::tf!("ui.vk.spielplan_titel", c.world.clubs[k].name.clone()), farbe);
    spielplan_inhalt(ui, v, c, k, r);
    if ui.button(Rect::new(r.x + r.w - 160.0, r.y + r.h - 52.0, 140.0, 40.0), crate::inhalt::t("aktion.schliessen"), false) || is_key_pressed(KeyCode::Escape) { v.modal = Modal::None; v.spiel_wahl = None; }
}
/// The own fixtures as a page of the office (Fabian 28.11.): the same list and match report as a club's fixtures.
pub(super) fn eigener_spielplan(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let r = Rect::new(x0(), seite_oben() - 40.0, cbreite(), hoehe() - seite_oben() + 20.0);
    ui.card(r);
    ui.title(&crate::tf!("ui.spiele.saison", date::season_label(c.world.season)), r.x + 16.0, r.y + 34.0, 20.0, Theme::text());
    spielplan_inhalt(ui, v, c, c.own, r);
}
/// List by month on the left, the chosen match on the right, inside r (its top 50 px and bottom 60 px stay free).
fn spielplan_inhalt(ui: &mut Ui, v: &mut View, c: &Career, k: usize, r: Rect) {
    let t = crate::inhalt::t;
    let fx = spiele_des_vereins(c, k);
    // the chosen match: by click, else the last one played, else the first
    let wahl = v.spiel_wahl.and_then(|(d, h, a)| fx.iter().position(|x| x.f.day == d && x.f.h == h && x.f.a == a))
        .or_else(|| fx.iter().rposition(|x| x.f.hg >= 0)).unwrap_or(0);
    let lw = (r.w * 0.58).floor();
    if let Some(i) = spielliste(ui, v, c, k, &fx, wahl, Rect::new(r.x, r.y + 50.0, lw, r.h - 110.0)) { let f = &fx[i].f; v.spiel_wahl = Some((f.day, f.h, f.a)); }
    if let Some(x) = fx.get(wahl) { spiel_detail(ui, c, x, Rect::new(r.x + lw + 8.0, r.y + 50.0, r.w - lw - 24.0, r.h - 110.0)); }
}
/// A club's matches by month in `r`, `wahl` marked; the one clicked.
pub(super) fn spielliste(ui: &mut Ui, v: &mut View, c: &Career, k: usize, fx: &[VereinsSpiel], wahl: usize, r: Rect) -> Option<usize> {
    let t = crate::inhalt::t;
    let lw = r.w;
    let mut klick = None;
    let zh = 26.0;
    // the opponent's name takes no more than it needs, the rest is for the competition with its round
    let nw = (lw * 0.30).min(165.0);
    // rows: a month heading before the first match of each month
    let mut zeilen: Vec<Option<usize>> = vec![];
    let mut monat = 0;
    for (i, x) in fx.iter().enumerate() {
        let m = crate::date::ymd(c.world.season, x.f.day).1;
        if m != monat { zeilen.push(None); monat = m; }
        zeilen.push(Some(i));
    }
    let sichtbar = (r.h / zh) as usize;
    // it opens at the chosen match
    let da = zeilen.iter().position(|z| *z == Some(wahl)).unwrap_or(0);
    v.scrolls.entry((r.x as i32, r.y as i32)).or_insert(da.saturating_sub(sichtbar / 2) as f32);
    let start = scroll_rows(ui, v, r, zeilen.len(), sichtbar);
    for (n, z) in zeilen.iter().skip(start).take(sichtbar).enumerate() {
        let y = r.y + 24.0 + n as f32 * zh;
        let Some(i) = *z else {
            let i = zeilen.iter().skip(start + n).find_map(|z| *z).unwrap_or(0);
            let (yr, m, _) = crate::date::ymd(c.world.season, fx[i].f.day);
            ui.text_semi(&format!("{} {yr}", crate::date::month_name(m)), r.x + 16.0, y, 14.0, Theme::text()); // roh
            continue;
        };
        let x = &fx[i];
        let zr = Rect::new(r.x + 8.0, y - 17.0, lw - 16.0, zh - 2.0);
        if i == wahl { rrect(zr.x, zr.y, zr.w, zr.h, 6.0, Theme::ueberlagerung()); }
        wo_streifen(c, x.wo, r.x + 4.0, zr.y + 2.0, zr.h - 4.0);
        if ui.hit(zr) { klick = Some(i); }
        let heim = x.f.h == k;
        let geg = if heim { x.f.a } else { x.f.h };
        ui.text(&crate::date::short(c.world.season, x.f.day), r.x + 16.0, y, 13.0, Theme::text2());
        ui.text(&crate::ligaregeln::zeit_text(x.f.zeit), r.x + 86.0, y, 13.0, Theme::text2());
        ui.club_crest(r.x + 134.0, y - 4.0, 8.0, c.world.club(geg).id, club_color(c, geg).0, &c.world.club(geg).short);
        ui.text(&ui.fit(&c.world.club(geg).name, 14.0, nw), r.x + 148.0, y, 14.0, Theme::text());
        let ort = if x.neutral { t("ui.vk.neutral") } else if heim { t("ui.vk.heim") } else { t("ui.vk.auswaerts") };
        ui.text_center(ort, r.x + nw + 166.0, y, 13.0, Theme::text2());
        if x.f.hg >= 0 {
            let (g, gg) = if heim { (x.f.hg, x.f.ag) } else { (x.f.ag, x.f.hg) };
            let gewonnen = x.pens.map(|(ph, pa)| if heim { ph > pa } else { pa > ph });
            let col = match gewonnen { Some(true) => Theme::gut(), Some(false) => Theme::problem(), None if g > gg => Theme::gut(), None if g == gg => Theme::achtung(), None => Theme::problem() };
            draw_circle(r.x + nw + 194.0, y - 4.0, 5.0, col);
            // home goals first, as on the match page beside it (jondebeton 22.12.: the same away match read 2–1 here and 1–2 there)
            ui.text(&format!("{}{}–{}", if x.pens.is_some() { t("ui.vk.elfmeter_kurz") } else { "" }, x.f.hg, x.f.ag), r.x + nw + 204.0, y, 13.0, Theme::text()); // roh
        }
        let ww = lw - nw - 262.0;
        let g = (12.0 * ww / ui.measure(&x.wettbewerb, 12.0).max(1.0)).clamp(10.0, 12.0);
        ui.text(&ui.fit(&x.wettbewerb, g, ww), r.x + nw + 250.0, y, g, Theme::gedaempft());
    }
    klick
}
/// One match of a club's list: the fixture, its competition with round and leg, neutral ground and penalties.
pub struct VereinsSpiel { pub wo: Wo, pub f: crate::world::Fixture, pub wettbewerb: String, pub neutral: bool, pub pens: Option<(u8, u8)> }
pub fn spiele_des_vereins(c: &Career, k: usize) -> Vec<VereinsSpiel> {
    let mine = |f: &crate::world::Fixture| f.h == k || f.a == k;
    let l = c.world.clubs[k].league;
    let mut fx: Vec<VereinsSpiel> = c.world.leagues[l].fixtures.iter().filter(|f| mine(f)).map(|f| VereinsSpiel { wo: Wo::Liga(l), f: *f, wettbewerb: c.world.leagues[l].anzeige(), neutral: false, pens: None }).collect();
    for (ki, cu) in c.world.cups.iter().enumerate() {
        for x in cu.fx.iter().filter(|x| mine(&x.f)) {
            let paare = cu.fx.iter().filter(|y| y.stage == x.stage && y.leg <= 1).count();
            let mut w = format!("{} · {}", cu.name, crate::cups::runden_name(cu, x.stage, paare)); // roh
            if x.leg == 1 { w = format!("{w} · {}", crate::inhalt::t("ui.vk.hinspiel")); } else if x.leg == 2 { w = format!("{w} · {}", crate::inhalt::t("ui.vk.rueckspiel")); } // roh
            if k == c.own && x.f.hg < 0 && (c.world.ist_amateur(x.f.h) || c.world.ist_amateur(x.f.a)) { w = format!("{w} · {}", crate::inhalt::t("ui.kal.simuliert")); } // roh
            fx.push(VereinsSpiel { wo: Wo::Pokal(ki), f: x.f, wettbewerb: w, neutral: x.neutral, pens: x.pens });
        }
    }
    fx.sort_by_key(|x| (x.f.day, x.f.zeit));
    fx
}
/// A club's matches after day `nach`: those of the next 31 days, at least the next five (winter break), the league ones
/// with their matchday.
pub fn kommende_spiele(c: &Career, k: usize, nach: u32) -> Vec<VereinsSpiel> {
    let mut v = spiele_des_vereins(c, k);
    v.retain(|x| x.f.day > nach);
    let n = v.iter().filter(|x| x.f.day <= nach + 31).count().max(5);
    v.truncate(n);
    let tage = spieltage(&c.world.leagues[c.world.clubs[k].league].fixtures);
    for x in v.iter_mut().filter(|x| matches!(x.wo, Wo::Liga(_))) {
        if let Some(n) = tage.iter().position(|t| t.iter().any(|f| (f.day, f.h, f.a) == (x.f.day, x.f.h, x.f.a))) { x.wettbewerb = format!("{} · {}", x.wettbewerb, crate::tf!("ui.spielplan.spieltag", n + 1)); } // roh
    }
    v
}
/// The right side of the match page: score, scorers and cards of both sides, the grades, earlier meetings.
fn spiel_detail(ui: &mut Ui, c: &Career, x: &VereinsSpiel, r: Rect) {
    let vorher = look_an(&wo_look(c, x.wo));
    spiel_detail_innen(ui, c, x, r);
    let _ = crate::ui::seite_setzen(vorher);
}
fn spiel_detail_innen(ui: &mut Ui, c: &Career, x: &VereinsSpiel, r: Rect) {
    let t = crate::inhalt::t;
    ui.card_titled(r, &x.wettbewerb, Theme::akzent());
    let (h, a) = (x.f.h, x.f.a);
    ui.text_center(&crate::date::short(c.world.season, x.f.day), r.x + r.w / 2.0, r.y + 56.0, 13.0, Theme::text2());
    let my = r.y + 90.0;
    ui.club_crest(r.x + r.w / 2.0 - 46.0, my - 6.0, 16.0, c.world.club(h).id, club_color(c, h).0, &c.world.club(h).short);
    ui.club_crest(r.x + r.w / 2.0 + 46.0, my - 6.0, 16.0, c.world.club(a).id, club_color(c, a).0, &c.world.club(a).short);
    ui.verein(&c.world.club(h).name, r.x + 12.0, my, 16.0, r.w / 2.0 - 80.0, Theme::text(), true, 0.0);
    ui.verein(&c.world.club(a).name, r.x + r.w - 12.0, my, 16.0, r.w / 2.0 - 80.0, Theme::text(), true, 1.0);
    let stand = if x.f.hg >= 0 { format!("{}–{}", x.f.hg, x.f.ag) } else { crate::ligaregeln::zeit_text(x.f.zeit) }; // roh
    let sb = if ui.eigene_schrift(&stand) { ui.measure_title(&stand, 22.0) } else { ui.measure_semi(&stand, 22.0) };
    ui.title(&stand, r.x + r.w / 2.0 - sb / 2.0, my + 2.0, 22.0, Theme::text());
    if let Some((ph, pa)) = x.pens { ui.text_center(&crate::tf!("ui.vk.elfmeter", ph, pa), r.x + r.w / 2.0, my + 24.0, 12.0, Theme::text2()); }
    // a match known only by its score gets a report made up to fit it (Fabian 26.11.: like every other match, no mark)
    let sim = || c.world.bericht_simulieren(c.world.season, x.f.day, h, a, x.f.hg.max(0) as u8, x.f.ag.max(0) as u8);
    let mut b = c.world.berichte.iter().rev().find(|b| b.season == c.world.season && b.day == x.f.day && b.h == h && b.a == a).cloned()
        .or_else(|| (x.f.hg >= 0).then(sim));
    // light matches keep scorers but no grades: those come from the same made-up report
    if let Some(b) = b.as_mut().filter(|b| b.noten.is_empty() && !b.echt) { b.noten = sim().noten; }
    let mut y = my + 46.0;
    match b.as_ref() {
        Some(b) => {
            // goals and cards per side (an own goal carries the side it counts for)
            let name = |p: usize| c.world.players.get(p).map(|pl| pl.name.clone()).unwrap_or_default();
            let zeile = |e: &crate::world::MatchEvent| -> Option<(u8, String)> {
                let s = match e.kind { 0 => format!("{} {}'", name(e.pid), e.min), 1 => format!("{} {}' ({})", name(e.pid), e.min, t("ui.vk.eigentor")), 2 => format!("▮ {} {}'", name(e.pid), e.min), 3 => format!("▮▮ {} {}'", name(e.pid), e.min), _ => return None }; // roh
                Some((e.side, s))
            };
            let mut zl: Vec<(u8, String, bool)> = b.ev.iter().filter_map(|e| zeile(e).map(|(s, z)| (s, z, e.kind >= 2))).collect();
            // a real result: the source's scorers the world has no player for, by name; none known: said so
            zl.extend(b.fremd.iter().map(|(s, m, n)| (*s, crate::tf!("live.fremd", n, m), false)));
            if b.echt {
                let hinweis = if zl.is_empty() { t("live.echt_ohne") } else { t("live.echt") };
                ui.text_center(hinweis, r.x + r.w / 2.0, y, 12.0, Theme::text2());
                y += 20.0;
            }
            let mut yy = [y, y];
            for (s, z, karte) in zl.iter().take(16) {
                let xx = if *s == 0 { r.x + 12.0 } else { r.x + r.w / 2.0 + 6.0 };
                ui.text(&ui.fit(z, 12.0, r.w / 2.0 - 18.0), xx, yy[*s as usize], 12.0, if *karte { Theme::achtung() } else { Theme::text() });
                yy[*s as usize] += 17.0;
            }
            y = yy[0].max(yy[1]) + 10.0;
            // the grades, best first (only detailed matches have them)
            if !b.noten.is_empty() {
                // a real match's grades are worked out from its figures, and said so
                let kopf = if b.echt { crate::tf!("live.noten_kopf", t("ui.vk.noten"), t("live.noten_berechnet")) } else { t("ui.vk.noten").to_string() };
                ui.text_semi(&kopf, r.x + 12.0, y, 13.0, Theme::text2());
                y += 20.0;
                let platz = ((r.y + r.h - 120.0 - y) / 18.0).max(0.0) as usize;
                // home on the left, away on the right, each best first
                // shortcut: the side comes from the player's club today, a player sold since then is left out
                for (seite, club) in [h, a].into_iter().enumerate() {
                    let mut n: Vec<&(usize, f32)> = b.noten.iter().filter(|(p, _)| c.world.players.get(*p).is_some_and(|pl| pl.team == club as i32)).collect();
                    n.sort_by(|p, q| q.1.partial_cmp(&p.1).unwrap_or(std::cmp::Ordering::Equal));
                    let xx = r.x + 12.0 + seite as f32 * (r.w / 2.0);
                    for (i, (p, note)) in n.iter().take(platz).enumerate() {
                        let yy = y + i as f32 * 18.0;
                        ui.text(&ui.fit(&name(*p), 12.0, r.w / 2.0 - 60.0), xx, yy, 12.0, Theme::text());
                        ui.text(&format!("{note:.1}"), xx + r.w / 2.0 - 48.0, yy, 12.0, if *note >= 7.0 { Theme::gut() } else if *note < 6.0 { Theme::problem() } else { Theme::text2() }); // roh
                    }
                }
            }
        }
        None => {}
    }
    // earlier meetings of the two clubs: this season's other matches and last season's
    // an own match: the whole record with this club from the memory (0.9)
    if c.feature("gedaechtnis") && (h == c.own || a == c.own) { // roh
        let g = if h == c.own { a } else { h };
        let mut d = c.direktvergleich(g);
        // the match on show is no earlier one
        d.spiele.retain(|z| !(z.season == c.world.season && z.abs % crate::date::SEASON_DAYS == x.f.day));
        let fy = r.y + r.h - 92.0;
        let b = crate::gedaechtnis::bilanz_von(d.spiele.iter().copied());
        ui.text_semi(t("ui.vk.fruehere"), r.x + 12.0, fy, 13.0, Theme::text2());
        if d.spiele.is_empty() { ui.text(t("ui.vk.keine_frueheren"), r.x + 12.0, fy + 20.0, 12.0, Theme::gedaempft()); }
        else { ui.text_right(&bilanz_text(&b), r.x + r.w - 12.0, fy, 13.0, Theme::text()); }
        for (i, z) in d.spiele.iter().take(3).enumerate() {
            let (hh, aa, hg, ag) = if z.heim { (c.own, g, z.tore, z.gegentore) } else { (g, c.own, z.gegentore, z.tore) };
            ui.text(&format!("{}  {} {}  {hg}–{ag}", crate::date::short(z.season, z.abs % crate::date::SEASON_DAYS), c.world.club(hh).short, c.world.club(aa).short), r.x + 12.0, fy + 20.0 + i as f32 * 18.0, 12.0, Theme::text()); // roh
        }
        return;
    }
    let mut frueher: Vec<(u32, u32, usize, u8, u8)> = c.world.berichte.iter().filter(|b| (b.h == h && b.a == a || b.h == a && b.a == h) && !(b.season == c.world.season && b.day == x.f.day)).map(|b| (b.season, b.day, b.h, b.hg, b.ag)).collect();
    frueher.sort();
    let fy = r.y + r.h - 92.0;
    ui.text_semi(t("ui.vk.fruehere"), r.x + 12.0, fy, 13.0, Theme::text2());
    if frueher.is_empty() { ui.text(t("ui.vk.keine_frueheren"), r.x + 12.0, fy + 20.0, 12.0, Theme::gedaempft()); }
    for (i, (s, d, hh, hg, ag)) in frueher.iter().rev().take(3).enumerate() {
        let gegen = if *hh == h { a } else { h };
        ui.text(&format!("{}  {} {}  {hg}–{ag}", crate::date::short(*s, *d), c.world.club(*hh).short, c.world.club(gegen).short), r.x + 12.0, fy + 20.0 + i as f32 * 18.0, 12.0, Theme::text()); // roh
    }
}

/// The right-click menu of a player (Punkt 6): profile, watch list, negotiate (or renew for an own player).
pub fn kontext_menue(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let Some((p, pos)) = v.kontext else { return };
    let eigen = c.world.players[p].team == c.own as i32;
    let gemerkt = c.merkliste.contains(&p);
    let t = crate::inhalt::t;
    let punkte: Vec<(u8, &str)> = vec![(0, t("ui.kontext.profil")), (1, if gemerkt { t("ui.kontext.merkliste_weg") } else { t("ui.kontext.merkliste") }), (2, if eigen { t("ui.kontext.verlaengern") } else { t("ui.kontext.verhandeln") })];
    let w = 230.0;
    let r = Rect::new(pos.x.min(breite() - w - 8.0), pos.y.min(hoehe() - 40.0 * punkte.len() as f32 - 50.0), w, 48.0 + 36.0 * punkte.len() as f32);
    ui.tafel(r);
    let pl = &c.world.players[p];
    ui.player_photo(r.x + 24.0, r.y + 22.0, 14.0, pl.id, &pl.name);
    ui.text_semi(&ui.fit(&pl.name, 16.0, w - 56.0), r.x + 46.0, r.y + 28.0, 16.0, Theme::text());
    let mut wahl = None;
    for (k, (id, txt)) in punkte.iter().enumerate() {
        let z = Rect::new(r.x + 6.0, r.y + 42.0 + k as f32 * 36.0, w - 12.0, 32.0);
        rrect(z.x, z.y, z.w, z.h, 6.0, if ui.hover(z) { Theme::ueberlagerung() } else { Theme::flaeche() });
        if let Some(g) = c.schon_vergeben(p).filter(|_| *id == 2) {
            ui.text_passend(t("ui.auftrag.grund.vergeben"), z.x + 10.0, z.y + 21.0, 15.0, z.w - 20.0, 1, Theme::gedaempft());
            if ui.info(z) { *ui.tooltip.borrow_mut() = Some(g); }
            continue;
        }
        ui.text(txt, z.x + 10.0, z.y + 21.0, 15.0, Theme::text());
        if ui.hit(z) { wahl = Some(*id); }
    }
    match wahl {
        Some(0) => { v.kontext = None; v.modal = Modal::Player(p); }
        Some(1) => { v.kontext = None; if gemerkt { c.merkliste.retain(|&x| x != p); } else { c.merkliste.push(p); } v.toast(if gemerkt { t("ui.kontext.ist_weg") } else { t("ui.post.auf_merkliste") }, true); }
        Some(_) => { v.kontext = None; anfrage_oeffnen(v, c, p, false); }
        None => if (ui.clicked && !r.contains(ui.mouse)) || is_key_pressed(KeyCode::Escape) { v.kontext = None; },
    }
}

/// A reward moment full screen (SPIELGEFUEHL.md measure 3): a pulsing gold seal with the player's photo or the crest,
/// the title, one paragraph and "Weiter" (Enter, space or a click). The first frame plays the title jingle.
/// The draw as a ceremony: the balls come out one after the other, the ties appear, ours in gold; a click closes.
pub fn auslosung_overlay(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let Some(&(ci, st)) = c.auslosungen.first() else { return };
    if ci >= c.world.cups.len() { c.auslosungen.remove(0); return; }
    let t = get_time() as f32;
    // 0.0 = not started; "draw all" moves the start far back (negative is fine), so it never starts again
    if v.auslosung_t0 == 0.0 { v.auslosung_t0 = t; ui.play(crate::id("meilenstein")); }
    let dt = t - v.auslosung_t0;
    let cup = &c.world.cups[ci];
    let mut paare: Vec<(usize, usize)> = vec![];
    // European league phase: our opponents, sorted by pot (the pots by strength, as at the draw, cups.rs setup_cups)
    let liga = (1..=3).contains(&cup.kind) && st < 10;
    let mut toepfe: Vec<usize> = vec![];
    if liga {
        let mut order = cup.teams.clone();
        order.sort_by(|a, b| c.world.clubs[*b].level.partial_cmp(&c.world.clubs[*a].level).unwrap());
        let n_topf = if cup.kind == 3 { 6 } else { 4 };
        let m = (order.len() / n_topf).max(1);
        let topf = |t: usize| order.iter().position(|&x| x == t).unwrap_or(0) / m + 1;
        let mut eigene: Vec<(usize, usize, usize)> = cup.fx.iter().filter(|f| f.stage < 10 && (f.f.h == c.own || f.f.a == c.own)).map(|f| (topf(if f.f.h == c.own { f.f.a } else { f.f.h }), f.f.h, f.f.a)).collect();
        eigene.sort();
        toepfe = eigene.iter().map(|x| x.0).collect();
        paare = eigene.into_iter().map(|x| (x.1, x.2)).collect();
    } else {
        for f in cup.fx.iter().filter(|f| f.stage == st) { if !paare.iter().any(|p| (p.0 == f.f.h && p.1 == f.f.a) || (p.0 == f.f.a && p.1 == f.f.h)) { paare.push((f.f.h, f.f.a)); } }
    }
    let (w, h) = (breite(), hoehe());
    let lk = wo_look(c, Wo::Pokal(ci));
    crate::atmosphaere::buehne(c.feature("atmosphaere"), lk.c1); // roh
    let r = Rect::new(w / 2.0 - 420.0, 60.0, 840.0, h - 120.0);
    let vorher = look_an(&lk);
    rrect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 6.0, Theme::akzent());
    rrect(r.x, r.y, r.w, r.h, 4.0, Theme::grund());
    let runde = if liga { crate::inhalt::t("ui.losung.ligaphase").to_string() } else { crate::cups::runden_name(cup, st, paare.len()) };
    let _ = banner_mit(ui, Rect::new(r.x, r.y, r.w, 58.0), &lk, c.comp_cid(Wo::Pokal(ci)), &cup.name, 0.6, 0.6);
    let titel = format!("{} · {runde}", crate::inhalt::t("ui.losung.titel"));
    ui.title(&ui.fit_title(&titel, 24.0, r.w - 40.0), r.x + 24.0, r.y + 96.0, 24.0, Theme::text());
    // the bowl: balls moving in a circle, fewer as ties come out
    let (bx, by) = (r.x + r.w - 110.0, r.y + 150.0);
    draw_circle_lines(bx, by, 60.0, 3.0, alpha(Theme::text2(), 0.6));
    let gezogen = ((dt / 0.9) as usize).min(paare.len());
    for k in 0..(paare.len() - gezogen) * 2 { let a = t * 1.7 + k as f32 * 0.9; draw_circle(bx + a.cos() * (20.0 + (k % 3) as f32 * 12.0), by + a.sin() * (20.0 + (k % 3) as f32 * 12.0), 9.0, alpha(WHITE, 0.9)); }
    let zeilen = ((r.h - 170.0) / 34.0).max(1.0) as usize;
    let spalten = if paare.len() > zeilen { 2 } else { 1 };
    let sw = (r.w - 240.0) / spalten as f32;
    for (k, (a, b)) in paare.iter().take(gezogen).enumerate() {
        let (sp, z) = (k / zeilen, k % zeilen);
        let x = r.x + 24.0 + sp as f32 * sw;
        let y = r.y + 130.0 + z as f32 * 34.0;
        let unser = *a == c.own || *b == c.own;
        let (t1, t2) = ui.zeile(Rect::new(x - 6.0, y - 4.0, sw - 12.0, 30.0), z, unser && !liga);
        if let Some(tp) = toepfe.get(k) { ui.text(&crate::tf!("ui.losung.topf", tp), x - 2.0, y - 2.0, 11.0, t2); }
        for (j, club) in [*a, *b].iter().enumerate() {
            let cl = c.world.club(*club);
            let xx = x + j as f32 * (sw / 2.0);
            ui.club_crest(xx + 10.0, y + 11.0, 9.0, cl.id, hex(cl.c1), &cl.short);
            ui.verein(&cl.name, xx + 24.0, y + 16.0, 14.0, sw / 2.0 - 40.0, t1, false, 0.0);
        }
        ui.text_center("–", x + sw / 2.0 - 8.0, y + 16.0, 14.0, t2); // roh
    }
    let fertig = gezogen >= paare.len();
    if ui.button_gold(Rect::new(r.x + r.w / 2.0 - 120.0, r.y + r.h - 60.0, 240.0, 44.0), crate::inhalt::t(if fertig { "ui.losung.weiter" } else { "ui.losung.schneller" })) {
        if fertig { c.auslosungen.remove(0); v.auslosung_t0 = 0.0; } else { v.auslosung_t0 = t - 100_000.0; }
    }
    let _ = crate::ui::seite_setzen(vorher);
}
/// A gold trophy at (cx, cy), height h (Fabian 25.11.: football motifs instead of the sun).
fn pokal(cx: f32, cy: f32, h: f32, glanz: f32) {
    let g = Theme::gold();
    let s = h / 120.0;
    draw_circle(cx, cy - 20.0 * s, 34.0 * s, g);
    draw_rectangle(cx - 34.0 * s, cy - 54.0 * s, 68.0 * s, 34.0 * s, g);
    draw_circle_lines(cx - 40.0 * s, cy - 32.0 * s, 13.0 * s, 5.0 * s, g);
    draw_circle_lines(cx + 40.0 * s, cy - 32.0 * s, 13.0 * s, 5.0 * s, g);
    draw_rectangle(cx - 6.0 * s, cy + 12.0 * s, 12.0 * s, 22.0 * s, g);
    draw_rectangle(cx - 26.0 * s, cy + 32.0 * s, 52.0 * s, 10.0 * s, g);
    draw_rectangle(cx - 32.0 * s, cy + 42.0 * s, 64.0 * s, 14.0 * s, hex(0xb45309));
    // the shine running over the cup
    let x = cx - 30.0 * s + (glanz % 1.0) * 60.0 * s;
    draw_rectangle(x, cy - 52.0 * s, 6.0 * s, 60.0 * s, alpha(WHITE, 0.35));
}
/// A medal on its ribbon.
fn medaille(cx: f32, cy: f32, r: f32, band: Color) {
    draw_triangle(vec2(cx - r * 0.9, cy - r * 2.2), vec2(cx - r * 0.1, cy - r * 2.2), vec2(cx - r * 0.1, cy - r * 0.6), band);
    draw_triangle(vec2(cx + r * 0.9, cy - r * 2.2), vec2(cx + r * 0.1, cy - r * 2.2), vec2(cx + r * 0.1, cy - r * 0.6), alpha(band, 0.8));
    draw_circle(cx, cy, r, Theme::gold());
    draw_circle_lines(cx, cy, r * 0.78, 3.0, hex(0xb45309));
    draw_poly(cx, cy, 5, r * 0.42, -90.0, hex(0xb45309));
}
/// The shirt with (short) name and number around (`cx`, `cy`), with a light edge so it stands out on its own colour.
fn trikot(ui: &Ui, cx: f32, cy: f32, w: f32, hemd: &crate::ui::Hemd, nr: u8, name: &str) {
    let r = Rect::new(cx - w / 2.0, cy - w * 0.525, w, w * 1.05);
    crate::ui::trikot_buehne(ui, r, hemd, nr, name);
}
/// Floodlights: two masts with beams towards the middle.
fn flutlicht(r: Rect, t: f32) {
    for (x, seite) in [(r.x + 40.0, 1.0f32), (r.x + r.w - 40.0, -1.0)] {
        draw_rectangle(x - 3.0, r.y + 30.0, 6.0, r.h - 40.0, alpha(WHITE, 0.25));
        draw_rectangle(x - 16.0, r.y + 18.0, 32.0, 16.0, alpha(WHITE, 0.85));
        let flackern = 0.10 + 0.04 * (t * 2.0 + x).sin();
        draw_triangle(vec2(x, r.y + 26.0), vec2(x + seite * r.w * 0.55, r.y + r.h), vec2(x + seite * r.w * 0.20, r.y + r.h), alpha(WHITE, flackern));
    }
}
/// Confetti in the club colours, falling and turning, seeded per piece.
fn konfetti(r: Rect, t: f32, farben: [Color; 3]) {
    for k in 0..70 {
        let s = (k as f32 * 12.9898).sin() * 43758.547;
        let fx = s - s.floor();
        let speed = 50.0 + 70.0 * ((k * 7 % 11) as f32 / 11.0);
        let y = r.y + ((t * speed + k as f32 * 37.0) % (r.h + 40.0)) - 20.0;
        let x = r.x + fx * r.w + 12.0 * (t * 2.0 + k as f32).sin();
        let w = 6.0 + 4.0 * (t * 3.0 + k as f32).cos().abs();
        draw_rectangle(x, y, w, 4.0, farben[k % 3]);
    }
}

/// Full-screen moments (Fabian 25.11.: more spectacular, fitting a football manager, no sun): three levels.
/// Title and award: club band, trophy or golden ball, confetti. Big match ahead (derby, final): floodlights, both
/// crests, the competition's colour. Signing and new contract: the shirt with his number and a stamp. Milestone and
/// licence: a medal on a ribbon.
pub fn feier_overlay(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let Some(f) = c.feiern.first().cloned() else { return };
    if !v.feier_ton { ui.play(match f.art.as_str() { "meilenstein" | "lizenz" | "privat" => crate::id("meilenstein"), "verletzung" => crate::id("verletzung"), "sperre" => crate::id("karte"), _ => crate::id("titel") }); v.feier_ton = true; } // roh
    let (w, h) = (breite(), hoehe());
    let t = get_time() as f32;
    let art = f.art.as_str();
    let gross = matches!(art, "titel" | "gala" | "siegerehrung");
    let spiel = matches!(art, "derby" | "finale");
    let deal = matches!(art, "neuzugang" | "vertrag");
    let ausfall = matches!(art, "verletzung" | "sperre");
    // several players in one moment (sammeln.rs): the others as small photos, a line each; eleven hold every ban of a match
    const MAX: usize = 11;
    let alle = f.sammel.as_ref().filter(|s| s.mehrere());
    let zeilen = alle.map_or(0, |s| s.teile.len().min(MAX));
    let hoch = (if gross { 560.0 } else { 520.0 }) + zeilen.saturating_sub(3) as f32 * 24.0 + if alle.is_some_and(|s| s.teile.len() > MAX) { 24.0 } else { 0.0 } + if f.stimmen.is_empty() { 0.0 } else { 30.0 * f.stimmen.len() as f32 + 20.0 };
    let r = Rect::new(w / 2.0 - 400.0, h / 2.0 - hoch / 2.0, 800.0, hoch);
    // the colours: own club, or the competition for a big match
    let own = f.club.unwrap_or(c.own);
    let (k1, k2) = club_color(c, own);
    let mut vorher = crate::ui::seite_stil();
    let band = match f.wo { Some((pokal, i)) if spiel || (gross && art != "gala") => { let lk = wo_look(c, if pokal { Wo::Pokal(i) } else { Wo::Liga(i) }); vorher = look_an(&lk); lk.seite.as_ref().map_or(lk.c1, |s| if on(s.verlauf[0]) == WHITE { s.verlauf[0] } else { s.verlauf[1] }) } _ if ausfall => hex(0x2a2f38), _ => k1 };
    crate::atmosphaere::buehne(c.feature("atmosphaere") && !ausfall, band); // roh
    // a picture of our match from FL27 behind it, darkened (ingamebilder.rs)
    if c.feature("ingame_bilder") { if let Some(t) = crate::ingamebilder::passend(&c.ingame_bilder, art, f.spieler, c.abs()).and_then(|b| crate::ingamebilder::textur(c, &b.datei, false)) { crate::ingamebilder::zeichnen(&t, Rect::new(0.0, 0.0, w, h), Color::new(0.45, 0.45, 0.45, 1.0)); } } // roh
    // a single signing as the detailed announcement (switch "neuzugang_details", on by default)
    if let (true, None, Some(p)) = (art == "neuzugang" && c.feature(crate::id("neuzugang_details")), alle, f.spieler) {
        let weiter = neuzugang_details(ui, v, c, &f, p, band);
        if weiter || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) { feier_weg(v, c); }
        let _ = crate::ui::seite_setzen(vorher);
        return;
    }
    // appearing: the card drops in from a little above over a quarter second
    if v.feier_start <= 0.0 || v.feier_start > t { v.feier_start = t; }
    let auf = crate::ui::federn((t - v.feier_start) * 2.2);
    let r = Rect::new(r.x, r.y - 70.0 * (1.0 - auf), r.w, r.h);
    ui.rahmen(r);
    draw_rectangle(r.x, r.y, r.w, r.h, Theme::flaeche());
    // the stage in the colour of the moment
    let kopf = Rect::new(r.x, r.y, r.w, 250.0);
    let boden = crate::ui::buehne(kopf, band);
    crate::ui::clip_setzen(Some(kopf));
    crate::ui::ring(kopf.x + kopf.w / 2.0, kopf.y + 128.0, 170.0, 2.0, 1.0, alpha(WHITE, 0.16));
    crate::ui::clip_setzen(None);
    if gross { draw_rectangle(kopf.x, kopf.y + kopf.h - 4.0, kopf.w, 4.0, Theme::gold()); }
    let (cx, cy) = (r.x + r.w / 2.0, r.y + 128.0);
    if gross {
        konfetti(r, t, [k1, k2, Theme::gold()]);
        if art == "gala" {
            // the golden ball: a ball in gold with its pentagon
            draw_circle(cx, cy, 70.0, Theme::gold());
            draw_poly(cx, cy, 5, 22.0, -90.0 + t * 20.0, hex(0xb45309));
            for k in 0..5 { let a = (t * 20.0 - 90.0 + k as f32 * 72.0).to_radians(); draw_line(cx + 22.0 * a.cos(), cy + 22.0 * a.sin(), cx + 62.0 * a.cos(), cy + 62.0 * a.sin(), 3.0, hex(0xb45309)); }
            if let Some(p) = f.spieler { ui.portraet_oder_figur(Rect::new(cx + 76.0, boden.min(kopf.y + kopf.h - 4.0) - 150.0, 150.0, 150.0), c.world.players[p].id, &c.world.players[p].name); }
        } else {
            pokal(cx, cy + 10.0, 170.0 * (1.0 + 0.03 * (t * 2.5).sin()), t * 0.4);
            let k = &c.world.clubs[own];
            ui.club_crest(cx - 170.0, cy + 10.0, 44.0, k.id, hex(k.c1), &k.short.clone());
            // the ceremony shows the beaten finalist on the right, a little smaller
            let (rk, rr) = match f.gegner { Some(g) if art == "siegerehrung" => (&c.world.clubs[g], 34.0), _ => (k, 44.0) };
            ui.club_crest(cx + 170.0, cy + 10.0, rr, rk.id, hex(rk.c1), &rk.short.clone());
        }
    } else if spiel {
        flutlicht(kopf, t);
        let ko = &c.world.clubs[own];
        ui.club_crest(cx - 150.0, cy, 64.0, ko.id, hex(ko.c1), &ko.short.clone());
        if let Some(g) = f.gegner { let kg = &c.world.clubs[g]; ui.club_crest(cx + 150.0, cy, 64.0, kg.id, hex(kg.c1), &kg.short.clone()); }
        let vs = 1.0 + 0.06 * (t * 4.0).sin();
        ui.title("VS", cx - ui.measure_title("VS", 54.0 * vs) / 2.0, cy + 20.0, 54.0 * vs, WHITE); // roh
    } else if ausfall {
        // the player's photo, and a red cross (injury) or a red card (ban) that swings in
        if let Some(p) = f.spieler { ui.portraet_oder_figur(Rect::new(cx - 210.0, boden - 200.0, 200.0, 200.0), c.world.players[p].id, &c.world.players[p].name); }
        let (bx, by) = (cx + 120.0, cy);
        let s = 1.0 + 0.05 * (t * 3.0).sin();
        if art == "sperre" {
            let (kw, kh) = (70.0 * s, 100.0 * s);
            let neig = (1.0 - auf) * 0.6 + 0.15;
            let ecke = |dx: f32, dy: f32| vec2(bx + dx * neig.cos() - dy * neig.sin(), by + dx * neig.sin() + dy * neig.cos());
            let (a, b, cc, d) = (ecke(-kw / 2.0, -kh / 2.0), ecke(kw / 2.0, -kh / 2.0), ecke(kw / 2.0, kh / 2.0), ecke(-kw / 2.0, kh / 2.0));
            draw_triangle(a, b, cc, hex(0xdc2626));
            draw_triangle(a, cc, d, hex(0xdc2626));
        } else {
            draw_circle(bx, by, 62.0 * s, WHITE);
            draw_rectangle(bx - 14.0 * s, by - 42.0 * s, 28.0 * s, 84.0 * s, hex(0xdc2626));
            draw_rectangle(bx - 42.0 * s, by - 14.0 * s, 84.0 * s, 28.0 * s, hex(0xdc2626));
        }
    } else if deal {
        let nr = f.spieler.map(|p| c.world.players[p].no).filter(|n| *n > 0).unwrap_or(10);
        let hemd = trikot_farben(c, own, f.spieler.is_some_and(|p| c.world.players[p].pos == crate::id("GK")));
        trikot(ui, cx + 120.0, cy + 6.0, 130.0, &hemd, nr, f.spieler.map_or("", |p| c.world.players[p].kurz()));
        if let Some(p) = f.spieler { ui.portraet_oder_figur(Rect::new(cx - 194.0, boden - 208.0, 208.0, 208.0), c.world.players[p].id, &c.world.players[p].name); }
        // the stamp, turned a little
        let stempel = crate::inhalt::t(if art == "vertrag" { "ui.feier.stempel_vertrag" } else { "ui.feier.stempel_neu" });
        let sw = ui.measure_title(stempel, 26.0) + 24.0;
        rrect(cx + 120.0 - sw / 2.0, cy + 78.0, sw, 36.0, 4.0, Theme::gold());
        ui.title(stempel, cx + 120.0 - sw / 2.0 + 12.0, cy + 105.0, 26.0, hex(0x1b1f27));
    } else {
        medaille(cx, cy + 40.0, 58.0 * (1.0 + 0.04 * (t * 3.0).sin()), k2);
        if let Some(p) = f.spieler { ui.portraet_oder_figur(Rect::new(cx + 70.0, boden - 150.0, 150.0, 150.0), c.world.players[p].id, &c.world.players[p].name); }
    }
    let art_t = match art { "verletzung" => crate::inhalt::t("ui.feier.art.verletzung"), "sperre" => crate::inhalt::t("ui.feier.art.sperre"), "neuzugang" => crate::inhalt::t("ui.feier.art.neuzugang"), "titel" => crate::inhalt::t("ui.feier.art.titel"), "lizenz" => crate::inhalt::t("ui.feier.art.lizenz"), "gala" => crate::inhalt::t("ui.feier.art.gala"), "vertrag" => crate::inhalt::t("ui.feier.art.vertrag"), "derby" => crate::inhalt::t("ui.feier.art.derby"), "finale" => crate::inhalt::t("ui.feier.art.finale"), "siegerehrung" => crate::inhalt::t("ui.feier.art.siegerehrung"), _ => crate::inhalt::t("ui.meilenstein.titel") };
    ui.text_center(&art_t.to_uppercase(), cx, r.y + 286.0, 15.0, if gross { Theme::gold_text() } else { farbe_lesbar(band) });
    let size = if ui.measure_title(&f.titel, 42.0) > r.w - 60.0 { 30.0 } else { 42.0 };
    let size = if alle.is_some() { size * ((r.w - 40.0) / ui.measure_title(&f.titel, size)).min(1.0) } else { size }; // a list of long names
    let tw = ui.measure_title(&f.titel, size);
    ui.title(&f.titel, cx - tw / 2.0, r.y + 334.0, size, Theme::text());
    let mut y = r.y + 372.0;
    if let Some(s) = alle {
        // long lines get smaller (all alike) before they are cut
        let lang = s.teile.iter().take(MAX).map(|t| ui.measure(&t.text, 15.0)).fold(1.0, f32::max);
        let g = (15.0 * (r.w - 50.0) / lang).clamp(12.0, 15.0);
        for t in s.teile.iter().take(MAX) {
            ui.text_center(&ui.fit(&t.text, g, r.w - 40.0), cx, y, g, Theme::text2());
            y += 24.0;
        }
        if s.teile.len() > MAX { ui.text_center(&crate::tf!("ui.sammel.alle", s.teile.len() - MAX), cx, y, 15.0, Theme::gedaempft()); y += 24.0; }
        for (k, &p) in s.spieler().iter().skip(1).take(5).enumerate() { ui.player_photo(r.x + r.w - 40.0, r.y + 34.0 + k as f32 * 46.0, 20.0, c.world.players[p].id, &c.world.players[p].name.clone()); }
    } else {
        for z in ui.wrap(&f.text, 17.0, r.w - 100.0).into_iter().take(4) { ui.text_center(&z, cx, y, 17.0, Theme::text2()); y += 24.0; }
    }
    y += 14.0;
    for (wer, was) in &f.stimmen {
        let ww = ui.measure(wer, 15.0) + 12.0;
        ui.text(wer, r.x + 50.0, y, 15.0, Theme::gold_text());
        let was = if art == "siegerehrung" { was.clone() } else { format!("\"{was}\"") }; // scorers, not quotes
        ui.text(&ui.fit(&was, 15.0, r.w - 100.0 - ww), r.x + 50.0 + ww, y, 15.0, Theme::text());
        y += 30.0;
    }
    // an absence: straight to the line-up (and the doctor for an injury), or on
    let mut ziel = None;
    let weiter = if ausfall {
        let bw = 220.0;
        let knoepfe: Vec<(&str, Page)> = if art == "verletzung" { vec![("ui.feier.zur_aufstellung", Page::Aufstellung), ("ui.feier.zum_arzt", Page::Medizin)] } else { vec![("ui.feier.zur_aufstellung", Page::Aufstellung)] }; // roh
        let gesamt = (knoepfe.len() + 1) as f32 * (bw + 12.0) - 12.0;
        let mut x = cx - gesamt / 2.0;
        for (k, seite) in knoepfe { if ui.button(Rect::new(x, r.y + r.h - 70.0, bw, 48.0), crate::inhalt::t(k), false) { ziel = Some(seite); } x += bw + 12.0; }
        ui.button_gold(Rect::new(x, r.y + r.h - 70.0, bw, 48.0), crate::inhalt::t("ui.feier.weiter"))
    } else { ui.button_gold(Rect::new(cx - 120.0, r.y + r.h - 70.0, 240.0, 48.0), crate::inhalt::t(if spiel { "ui.feier.los" } else { "ui.feier.weiter" })) };
    if let Some(s) = ziel { v.go(s); }
    if weiter || ziel.is_some() || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Escape) { feier_weg(v, c); }
    let _ = crate::ui::seite_setzen(vorher);
}
fn feier_weg(v: &mut View, c: &mut Career) {
    let f = c.feiern.remove(0);
    c.moment_merken(f);
    v.feier_ton = false;
    v.feier_start = 0.0;
    v.feier_mehr = false;
}
/// The new signing's picture (figur_bis) beside his window `bh` high, with `frei` across for him.
pub(super) fn neuzugang_mass(frei: f32, bh: f32) -> (Vec2, f32) { figur_bis(bh.min(frei / ((FIGUR_14.1 - FIGUR_14.0) * 860.0 / 936.0)), bh) }
/// The detailed signing announcement (Fabian 16.12.): a short band with photo, name and shirt; below the contract,
/// the scouting facts and the shirt number he picks (taken at once, also outside a window) with the reactions.
/// Sized to fit a 760 high layout. Returns true on Continue.
fn neuzugang_details(ui: &mut Ui, v: &mut View, c: &mut Career, f: &crate::meilensteine::Feier, p: usize, band: Color) -> bool {
    let t = crate::inhalt::t;
    let (w, h) = (breite(), hoehe());
    let (bw, bh) = (1160f32.min(w - 40.0), 740f32.min(h - 30.0));
    let jetzt = get_time() as f32;
    if v.feier_start <= 0.0 || v.feier_start > jetzt { v.feier_start = jetzt; }
    let auf = crate::ui::federn((jetzt - v.feier_start) * 2.2);
    let mut r = Rect::new(w / 2.0 - bw / 2.0, h / 2.0 - bh / 2.0 - 70.0 * (1.0 - auf), bw, bh);
    // in 3D (figur.rs) beside the window, in the light of the background, already in our shirt: the window makes room
    // (in a narrower one he is smaller and shows more of his body)
    let mass = neuzugang_mass(w - bw, bh);
    let gr = mass.0;
    let neben = gr.x * (FIGUR_14.1 - FIGUR_14.0) - 40.0;
    let figur = figuren(ui, c, &[(p, f.club.unwrap_or(c.own) as i32, -14.0)], mass);
    if let Some(f) = &figur {
        r.x = (w - neben - bw) / 2.0 + neben;
        // before the window is drawn: hands a keeper stretches out go behind it, not over the contract
        figur_zeichnen(&f[0], Rect::new(r.x - neben - gr.x * FIGUR_14.0, r.y + r.h - gr.y, gr.x, gr.y), 1.0);
    }
    ui.rahmen(r);
    draw_rectangle(r.x, r.y, r.w, r.h, Theme::flaeche());
    // the stage: photo left, shirt right, the name in the middle
    let kh = 200.0;
    let boden = crate::ui::buehne(Rect::new(r.x, r.y, r.w, kh), band);
    let pl = c.world.players[p].clone();
    let fg = WHITE;
    if figur.is_none() { ui.portraet_oder_figur(Rect::new(r.x + 24.0, r.y + 6.0, 200.0, boden - r.y - 6.0), pl.id, &pl.name); }
    let hemd = trikot_farben(c, f.club.unwrap_or(c.own), pl.pos == crate::id("GK"));
    trikot(ui, r.x + r.w - 110.0, r.y + kh / 2.0, 150.0, &hemd, pl.no, pl.kurz());
    let cx = r.x + r.w / 2.0;
    let breit = r.w - 480.0;
    ui.text_center(&t("ui.feier.art.neuzugang").to_uppercase(), cx, r.y + 42.0, 15.0, alpha(fg, 0.85));
    let size = (52.0 * breit / ui.measure_title(&f.titel, 52.0).max(1.0)).min(52.0);
    ui.title(&f.titel, cx - ui.measure_title(&f.titel, size) / 2.0, r.y + 98.0, size, fg);
    let von = f.gegner.map_or_else(|| t("ui.wort.vereinslos").to_string(), |k| c.world.clubs[k].name.clone());
    let land = crate::nationen::name_anzeige(&c.world, pl.nat);
    let kopf: Vec<String> = [crate::world::pos_de(&pl.pos).to_string(), crate::tf!("ui.feier.d.alter", pl.age), land, crate::tf!("ui.feier.d.von", von.clone())].into_iter().filter(|x| !x.is_empty()).collect();
    ui.text_center(&ui.fit(&kopf.join(" · "), 16.0, breit), cx, r.y + 128.0, 16.0, alpha(fg, 0.9)); // roh
    let stempel = t("ui.feier.stempel_neu");
    let sw = ui.measure_title(stempel, 20.0) + 20.0;
    rrect(cx - sw / 2.0, r.y + 146.0, sw, 30.0, 4.0, Theme::gold());
    ui.title(stempel, cx - sw / 2.0 + 10.0, r.y + 168.0, 20.0, hex(0x1b1f27));
    // three columns under the band
    let (y0, unten) = (r.y + kh + 20.0, r.y + r.h - 84.0);
    let sp = (r.w - 48.0 - 32.0) / 3.0;
    let spalte = |i: usize| Rect::new(r.x + 24.0 + i as f32 * (sp + 16.0), y0, sp, unten - y0);
    let kasten = |ui: &Ui, q: Rect, kopf: &str| { ui.title(&ui.fit(kopf, 20.0, q.w - 32.0), q.x + 16.0, q.y + 22.0, 20.0, Theme::text()); draw_rectangle(q.x + 16.0, q.y + 31.0, q.w - 32.0, 1.0, Theme::linie()); };
    let zeile = |ui: &Ui, q: Rect, y: f32, l: &str, wert: &str| {
        ui.text(l, q.x + 16.0, y, 15.0, Theme::text2());
        let lw = ui.measure(l, 15.0) + 16.0;
        ui.text_right(&ui.fit(wert, 15.0, q.w - 32.0 - lw), q.x + q.w - 16.0, y, 15.0, Theme::text());
        draw_rectangle(q.x + 16.0, y + 9.0, q.w - 32.0, 1.0, Theme::linie());
    };
    // 1: the contract
    let q = spalte(0);
    kasten(ui, q, t("ui.feier.d.vertrag"));
    let mut y = q.y + 58.0;
    let ablose = match &pl.leihe {
        Some(l) if l.von != c.own => crate::tf!("ui.feier.d.leihe", l.rueckkehr()),
        _ if f.abloese > 0.0 => money(f.abloese),
        _ => t("ui.feier.d.ablosefrei").to_string(),
    };
    // a swap: who went the other way, and a fee only when there was one
    let mut zeilen: Vec<(String, String)> = f.tausch.iter().map(|q| (t("tf.gt.abschnitt").to_string(), q.clone())).collect();
    if f.tausch.is_none() || f.abloese > 0.0 { zeilen.push((t("ui.feier.d.abloese").to_string(), ablose)); }
    if let Some(l) = pl.leihe.as_ref().filter(|l| l.von != c.own && l.option > 0.0) { zeilen.push((t(if l.pflicht { "ui.feier.d.kaufpflicht" } else { "ui.feier.d.kaufoption" }).to_string(), money(l.option))); }
    zeilen.push((t("ui.feier.d.gehalt").to_string(), if crate::world::geldanzeige().woche { crate::world::lohn(pl.wage) } else { crate::tf!("ui.vh.pro_jahr", money(pl.wage)) }));
    zeilen.push((t("ui.feier.d.bis").to_string(), crate::date::short(pl.contract_end, crate::transfer::SAISON_ENDE)));
    zeilen.push((t("ui.feier.d.vorverein").to_string(), von));
    zeilen.extend(c.klausel_zeilen(p));
    for (l, wert) in zeilen.iter().take(((q.y + q.h - y) / 30.0) as usize) { zeile(ui, q, y, l, wert); y += 30.0; }
    // 2: what the scouts see: his three best abilities, his figures, his role here
    let q = spalte(1);
    kasten(ui, q, t("ui.feier.d.bericht"));
    let mut y = q.y + 56.0;
    let namen = crate::pesdb::attr_de_t();
    let torwart = pl.pos == crate::id("GK");
    let mut beste: Vec<usize> = (0..pl.attrs.len().min(25)).filter(|&i| (i >= 20) == torwart).collect();
    beste.sort_by(|a, b| pl.attrs[*b].total_cmp(&pl.attrs[*a]));
    if !beste.is_empty() { ui.text(&t("ui.feier.d.staerken").to_uppercase(), q.x + 16.0, y, 13.0, Theme::gedaempft()); y += 26.0; }
    for &i in beste.iter().take(3) {
        let wert = pl.attrs[i];
        ui.text(&ui.fit(namen[i], 15.0, q.w - 110.0), q.x + 16.0, y, 15.0, Theme::text());
        let bx = q.x + q.w - 90.0;
        rrect(bx, y - 10.0, 50.0, 8.0, 4.0, Theme::linie());
        rrect(bx, y - 10.0, 50.0 * (wert / 99.0).clamp(0.05, 1.0), 8.0, 4.0, if crate::ui::wert_stufe(wert) == 0 { Theme::text2() } else { Theme::wert(wert) });
        ui.wert_rechts(wert, q.x + q.w - 16.0, y, 15.0);
        y += 28.0;
    }
    if !beste.is_empty() { y += 12.0; }
    let (kopf, zahlen) = if pl.apps > 0 {
        (t("ui.feier.d.saison").to_string(), format!("{} · {} · {}", anzahl("ui.duell.spiele", pl.apps), tore_vorlagen(pl.goals, pl.assists), crate::tf!("ui.duell.note", format!("{:.1}", pl.rsum / pl.rn.max(1) as f32))))
    } else if let Some((_, verein, spiele, tore, note)) = pl.profil.laufbahn.last() {
        (crate::tf!("ui.feier.d.vorsaison", verein.clone()), crate::tf!("ui.feier.d.zahlen_kurz", spiele, tore, format!("{note:.1}")))
    } else { (t("ui.feier.d.saison").to_string(), t("ui.feier.d.keine_zahlen").to_string()) };
    ui.text(&ui.fit(&kopf.to_uppercase(), 13.0, q.w - 32.0), q.x + 16.0, y, 13.0, Theme::gedaempft());
    ui.text(&ui.fit(&zahlen, 15.0, q.w - 32.0), q.x + 16.0, y + 24.0, 15.0, Theme::text());
    y += 62.0;
    ui.text(&t("ui.feier.d.rolle").to_uppercase(), q.x + 16.0, y, 13.0, Theme::gedaempft());
    y += 24.0;
    for z in ui.wrap(t(&format!("ui.feier.rolle.{}", c.neuzugang_rolle(p))), 15.0, q.w - 32.0).into_iter().take(((q.y + q.h - y) / 22.0).max(0.0) as usize) { ui.text(&z, q.x + 16.0, y, 15.0, Theme::text()); y += 22.0; }
    // 3: the shirt number and the reactions
    let q = spalte(2);
    kasten(ui, q, t("ui.feier.d.nummer"));
    let frei = c.freie_nummern(p);
    let kw = (q.w - 32.0 - 4.0 * 8.0) / 5.0;
    let mut wahl = None;
    for (i, &n) in frei.iter().take(5).enumerate() {
        let k = Rect::new(q.x + 16.0 + i as f32 * (kw + 8.0), q.y + 40.0, kw, 44.0);
        let an = n == pl.no;
        let hov = ui.hover(k);
        rrect(k.x, k.y, k.w, k.h, 8.0, if an { Theme::akzent() } else if hov { Theme::ueberlagerung() } else { Theme::knopf() });
        let s = n.to_string();
        ui.title(&s, k.x + k.w / 2.0 - ui.measure_title(&s, 24.0) / 2.0, k.y + 32.0, 24.0, if an { Theme::auf_akzent() } else { Theme::text() });
        if ui.hit(k) { wahl = Some(n); }
    }
    // any other free number: step through them
    let i = frei.iter().position(|&n| n == pl.no);
    let schritt = |d: i32| i.map_or(frei.first().copied(), |i| frei.get((i as i32 + d).rem_euclid(frei.len() as i32) as usize).copied());
    let ny = q.y + 94.0;
    if ui.button(Rect::new(q.x + 16.0, ny, 40.0, 32.0), "‹", false) { wahl = schritt(-1); } // roh
    ui.text_center(&crate::tf!("ui.feier.d.nummer_jetzt", pl.no), q.x + q.w / 2.0, ny + 22.0, 15.0, Theme::text());
    if ui.button(Rect::new(q.x + q.w - 56.0, ny, 40.0, 32.0), "›", false) { wahl = schritt(1); } // roh
    if let Some(n) = wahl { c.nummer_neuzugang(p, n); }
    ui.text(&ui.fit(t("ui.feier.d.nummer_hinweis"), 13.0, q.w - 32.0), q.x + 16.0, ny + 54.0, 13.0, Theme::gedaempft());
    let mut y = ny + 86.0;
    ui.text(&t("ui.feier.d.stimmen").to_uppercase(), q.x + 16.0, y, 13.0, Theme::gedaempft());
    y += 24.0;
    // the player first, then fans, press and captain, then his old club and the assistant
    let alle: Vec<&(String, String)> = f.mehr.iter().take(1).chain(f.stimmen.iter()).chain(f.mehr.iter().skip(1)).collect();
    let mehr = alle.len() > 3;
    let zeigen: Vec<&&(String, String)> = if v.feier_mehr { alle.iter().skip(3).collect() } else { alle.iter().take(3).collect() };
    let platz = q.y + q.h - y - if mehr { 40.0 } else { 0.0 };
    let je = (platz / 3.0).max(40.0);
    for (wer, was) in zeigen {
        ui.text(&ui.fit(wer, 13.0, q.w - 32.0), q.x + 16.0, y, 13.0, Theme::gold_text());
        let zz = ui.wrap(&format!("\"{was}\""), 14.0, q.w - 32.0);
        let n = (((je - 18.0) / 18.0) as usize).max(1);
        for (k, z) in zz.iter().take(n).enumerate() {
            let z = if k + 1 == n && zz.len() > n { ui.fit(&format!("{z} …"), 14.0, q.w - 32.0) } else { z.clone() }; // roh
            ui.text(&z, q.x + 16.0, y + 18.0 + k as f32 * 18.0, 14.0, Theme::text());
        }
        y += je;
    }
    if mehr {
        let l = if v.feier_mehr { t("ui.feier.d.zurueck").to_string() } else { crate::tf!("ui.feier.d.mehr", alle.len() - 3) };
        if ui.button(Rect::new(q.x + 16.0, q.y + q.h - 42.0, q.w - 32.0, 30.0), &l, false) { v.feier_mehr = !v.feier_mehr; }
    }
    ui.button_gold(Rect::new(cx - 120.0, r.y + r.h - 66.0, 240.0, 48.0), t("ui.feier.weiter"))
}

/// Yes to the direct start: on for this career with everything it needs, then the guide (or the error page).
fn direktstart_einschalten(v: &mut View, c: &mut Career) {
    c.direktstart = true;
    // the yes covers the launch from CalcioM too: nothing more to allow on match day
    c.fl27_erlaubt = true;
    c.fl27_bestaetigt = true;
    // quick start (Fabian 26.11., "the game changer"): FL27 stays open and waits at the side selection
    c.schnellstart = true;
    c.fl27_auto_ende = false;
    let mut st = crate::game::Fl27Start { c: &mut *c, assets: crate::game::fl27_assets(), log: vec![] };
    let ok = st.direktstart_bauen();
    v.fl27_log = st.log;
    // the real reason on the error page (Fabian 26.11.: the Sunderland career only said "files not found")
    v.ds_grund = ok.as_ref().err().cloned();
    v.ds_frage = if matches!(ok, Ok(true)) { 2 } else { 3 };
}
/// The one-time question after the update with the direct start (Fabian 26.11.): yes builds the whole way at once
/// (flow files from the player's game, module, sider.ini line), then a short guide of what happens from now on.
pub fn direktstart_frage(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let (w, h) = (breite(), hoehe());
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.75));
    // the guide is as high as its texts in the language
    const SCHRITTE: [&str; 5] = ["ui.ds.schritt.1", "ui.ds.schritt.2", "ui.ds.schritt.3", "ui.ds.schritt.4", "ui.ds.schritt.5"]; // roh
    let bw = 760.0 - 64.0;
    let hoch = if v.ds_frage == 2 { SCHRITTE.iter().map(|k| 21.0 * ui.wrap(crate::inhalt::t(k), 16.0, bw - 44.0).len().max(1) as f32 + 14.0).sum::<f32>() + 20.0 * ui.wrap(crate::inhalt::t("ui.ds.luecken"), 15.0, bw).len() as f32 + 210.0 } else { 460.0 };
    let r = Rect::new(w / 2.0 - 380.0, (h / 2.0 - hoch / 2.0).max(20.0), 760.0, hoch);
    ui.tafel(r);
    let x = r.x + 32.0;
    let titel = ["ui.ds.frage.titel", "ui.ds.fertig.titel", "ui.ds.fehler.titel", "ui.ds.ohne.titel"][(v.ds_frage as usize).clamp(1, 4) - 1]; // roh
    ui.title(&ui.fit(crate::inhalt::t(titel), 30.0, bw), x, r.y + 60.0, 30.0, Theme::text());
    let mut y = r.y + 100.0;
    match v.ds_frage {
        1 => {
            ui.paragraph(crate::inhalt::t("ui.ds.frage.text"), x, y, 17.0, bw, Theme::text2());
            let bt = Rect::new(x, r.y + r.h - 76.0, bw / 2.0 - 8.0, 48.0);
            if ui.button_gold(bt, crate::inhalt::t("ui.ds.ja")) {
                direktstart_einschalten(v, c);
                let _ = std::fs::write(direktstart_file(), "ja"); // roh
            }
            if ui.button(Rect::new(bt.x + bw / 2.0 + 8.0, bt.y + 7.0, bw / 2.0 - 8.0, 34.0), crate::inhalt::t("ui.ds.nein"), false) {
                let _ = std::fs::write(direktstart_file(), "nein"); // roh
                v.ds_frage = 0;
            }
        }
        // a career without the direct start (Fabian 26.11.): what it misses; later again, unless "only simulate"
        4 => {
            ui.paragraph(crate::inhalt::t("ui.ds.ohne.text"), x, y, 17.0, bw, Theme::text2());
            let bt = Rect::new(x, r.y + r.h - 124.0, bw / 2.0 - 8.0, 48.0);
            if ui.button_gold(bt, crate::inhalt::t("ui.ds.ohne.ja")) { direktstart_einschalten(v, c); }
            if ui.button(Rect::new(bt.x + bw / 2.0 + 8.0, bt.y + 7.0, bw / 2.0 - 8.0, 34.0), crate::inhalt::t("ui.ds.ohne.spaeter"), false) { v.ds_frage = 0; }
            if ui.button(Rect::new(x, r.y + r.h - 62.0, bw, 34.0), crate::inhalt::t("ui.ds.ohne.nie"), false) { c.ds_nicht_erinnern = true; v.ds_frage = 0; }
        }
        2 => {
            for (i, k) in SCHRITTE.iter().enumerate() {
                draw_circle(x + 13.0, y + 11.0, 13.0, Theme::gold());
                ui.text_center(&(i + 1).to_string(), x + 13.0, y + 17.0, 15.0, Theme::flaeche());
                let zeilen = ui.wrap(crate::inhalt::t(k), 16.0, bw - 44.0);
                for (j, z) in zeilen.iter().enumerate() { ui.text(z, x + 40.0, y + 16.0 + j as f32 * 21.0, 16.0, Theme::text()); }
                y += 21.0 * zeilen.len().max(1) as f32 + 14.0;
            }
            ui.paragraph(crate::inhalt::t("ui.ds.luecken"), x, y + 10.0, 15.0, bw, Theme::text2());
            if ui.button_gold(Rect::new(x, r.y + r.h - 76.0, bw, 48.0), crate::inhalt::t("ui.ds.ok")) { v.ds_frage = 0; }
        }
        _ => {
            match &v.ds_grund {
                Some(g) => { ui.paragraph(&crate::tf!("ui.ds.fehler.grund", g.clone()), x, y, 17.0, bw, Theme::text2()); }
                None => { ui.paragraph(crate::inhalt::t("ui.ds.fehler.text"), x, y, 17.0, bw, Theme::text2()); }
            }
            if ui.button_gold(Rect::new(x, r.y + r.h - 76.0, bw, 48.0), crate::inhalt::t("ui.ds.ok")) { v.ds_frage = 0; }
        }
    }
}

/// A day running in the background (mysteini 02.12.): the picture of the page dimmed, a turning ring in the middle and
/// the text below; it stays exactly as long as the work, the page takes clicks again right after.
pub fn ladekreis(ui: &mut Ui, text: &str) {
    let t = get_time() as f32;
    let (w, h) = (breite(), hoehe());
    draw_rectangle(-crate::ui::versatz(), 0.0, w + 2.0 * crate::ui::versatz(), h, alpha(Theme::grund(), 0.55));
    let (cx, cy, r) = (w / 2.0, h / 2.0 - 10.0, 30.0);
    draw_circle(cx, cy, r + 22.0, alpha(Theme::erhoehung(), 0.95));
    draw_circle_lines(cx, cy, r, 5.0, alpha(Theme::text(), 0.12));
    // the arc: dots along the ring, the head bright, the tail fading
    let n = 36;
    let kopf = (t * 1.4).fract() * std::f32::consts::TAU;
    for i in 0..n {
        let a = kopf - i as f32 / n as f32 * std::f32::consts::PI * 1.3;
        let staerke = 1.0 - i as f32 / n as f32;
        draw_circle(cx + r * a.cos(), cy + r * a.sin(), 2.8, alpha(Theme::akzent(), staerke));
    }
    let tw = ui.measure_semi(text, 16.0);
    ui.text_semi(text, cx - tw / 2.0, cy + r + 46.0, 16.0, Theme::text());
}

/// "The app is working" (Fabian 26.11.): three pulsing dots and a word. `gross`: a card in the middle that covers the
/// screen (loading), else a small badge at the bottom left (saving in the background, the game goes on).
pub fn arbeitet(ui: &mut Ui, text: &str, gross: bool) {
    let t = get_time() as f32;
    let (w, h) = (breite(), hoehe());
    let (bx, by, bw, bh) = if gross { (w / 2.0 - 180.0, h / 2.0 - 50.0, 360.0, 100.0) } else { (x0() + 12.0, h - 52.0, 190.0, 40.0) };
    if gross { draw_rectangle(0.0, 0.0, w, h, alpha(Theme::grund(), 0.85)); }
    rrect(bx, by, bw, bh, 12.0, Theme::erhoehung());
    let mitte_y = by + bh / 2.0;
    for i in 0..3 {
        let phase = ((t * 3.0 - i as f32 * 0.6).sin() + 1.0) / 2.0;
        draw_circle(bx + 22.0 + i as f32 * 14.0, mitte_y, 3.0 + phase * 2.5, alpha(Theme::akzent(), 0.4 + 0.6 * phase));
    }
    ui.text_semi(text, bx + 72.0, mitte_y + 6.0, if gross { 18.0 } else { 15.0 }, Theme::text());
}
