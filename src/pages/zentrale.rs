use super::*;

/// Saisonreise (Maßnahme 2): the stages of the season on a band, today's marker, the season goal as a bar.
fn saisonreise_karte(ui: &mut Ui, c: &Career, r: Rect) {
    ui.card_titled(r, crate::inhalt::t("ui.reise.titel"), Theme::akzent());
    let (etappen, letzt, (ziel, platz, teams)) = c.saisonreise();
    let (bx, bw, by) = (r.x + 22.0, r.w - 44.0, r.y + 56.0);
    let pos = |d: u32| bx + bw * (d.min(letzt) as f32 / letzt as f32);
    rrect(bx, by - 2.0, bw, 4.0, 2.0, Theme::linie());
    rrect(bx, by - 2.0, pos(c.world.day) - bx, 4.0, 2.0, Theme::verein());
    for (k, (key, tag)) in etappen.iter().enumerate() {
        let x = pos(*tag);
        let erreicht = c.world.day >= *tag;
        draw_circle(x, by, 5.0, if erreicht { Theme::verein() } else { Theme::flaeche() });
        draw_circle_lines(x, by, 5.0, 1.5, if erreicht { Theme::verein() } else { Theme::gedaempft() });
        // labels alternate above and below the band so neighbours never overlap
        let ly = if k % 2 == 0 { by + 18.0 } else { by - 9.0 };
        let l = crate::inhalt::t(key);
        let lw = ui.measure(l, 11.0);
        ui.text(l, (x - lw / 2.0).clamp(r.x + 6.0, r.x + r.w - lw - 6.0), ly, 11.0, if erreicht { Theme::text2() } else { Theme::gedaempft() });
    }
    let hx = pos(c.world.day);
    draw_triangle(vec2(hx - 6.0, by - 12.0), vec2(hx + 6.0, by - 12.0), vec2(hx, by - 4.0), Theme::problem());
    // season goal: full when the place is reached, else how far up the table there is still to go
    let anteil = if platz <= ziel { 1.0 } else { (teams.saturating_sub(platz)) as f32 / (teams.saturating_sub(ziel)).max(1) as f32 };
    let col = if anteil >= 1.0 { Theme::gut() } else if anteil >= 0.6 { Theme::achtung() } else { Theme::problem() };
    // the goal on its own line under the stage labels: text on the left, bar on the right
    let gy = r.y + r.h - 16.0;
    let zt = crate::tf!("ui.reise.ziel", ziel, platz);
    let tw = ui.measure(&zt, 12.0) + 12.0;
    ui.text(&zt, r.x + 16.0, gy + 3.0, 12.0, Theme::text2());
    rrect(r.x + 16.0 + tw, gy - 4.0, r.w - 32.0 - tw, 7.0, 3.5, Theme::ueberlagerung());
    rrect(r.x + 16.0 + tw, gy - 4.0, (r.w - 32.0 - tw) * anteil.clamp(0.02, 1.0), 7.0, 3.5, col);
}
/// Geführte erste Woche (Maßnahme 9): five steps with ticks, the count, and a button to hide it.
fn erste_woche_karte(ui: &mut Ui, c: &mut Career, r: Rect) {
    let n = c.erste_woche.iter().filter(|x| **x).count();
    ui.card_titled(r, &crate::tf!("profil.kurz_text", crate::inhalt::t("ui.woche.titel"), crate::tf!("ui.woche.stand", n)), Theme::gold());
    for (i, key) in crate::spielgefuehl::SCHRITTE.iter().enumerate() {
        let y = r.y + 56.0 + i as f32 * 20.0;
        let fertig = c.erste_woche[i];
        if fertig { draw_circle(r.x + 22.0, y - 4.0, 4.5, Theme::gut()); } else { draw_circle_lines(r.x + 22.0, y - 4.0, 4.5, 1.2, Theme::gedaempft()); }
        ui.text(crate::inhalt::t(key), r.x + 34.0, y, 13.0, if fertig { Theme::gedaempft() } else { Theme::text() });
    }
    if ui.button(Rect::new(r.x + r.w - 92.0, r.y + r.h - 30.0, 80.0, 22.0), crate::inhalt::t("ui.woche.aus"), false) { c.erste_woche_aus = true; }
}

/// The start page of the office (Fabian 01.12.: hub and overview in one): the next match, what has to be done, form and
/// club on the left; season, table, scorers and fixtures on the right. What comes from a competition wears its look,
/// on a match day the whole page does.
/// The name-sync steps, only when F8 has written a live dump. Hide puts the card away, a finished sync does too.
fn sync_karte(ui: &mut Ui, r: Rect) {
    ui.card_titled(r, crate::inhalt::t("ui.fl27.sync"), Theme::gold());
    ui.paragraph(crate::inhalt::t("ui.fl27.sync_hinweis"), r.x + 16.0, r.y + 46.0, 13.0, r.w - 130.0, Theme::text2());
    if ui.button(Rect::new(r.x + r.w - 100.0, r.y + 44.0, 84.0, 26.0), crate::inhalt::t("ui.woche.aus"), false) { crate::spielersync::hinweis_gesehen(); }
}

pub(super) fn zentrale(ui: &mut Ui, v: &mut View, c: &mut Career) {
    if let Some(wo) = spieltag_wo(c) { seite_an(&mut wo_look(c, wo)); }
    let band = if !cfg!(test) && crate::spielersync::hinweis_offen() && crate::spielersync::neuester(&crate::fl27::sider()).is_some() { 124.0 } else { 0.0 };
    let (x, y0, b, h0) = (x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    if band > 0.0 { sync_karte(ui, Rect::new(x, y0, b, band - 8.0)); }
    let (y, h) = (y0 + band, h0 - band);
    let lw = (b - 12.0) * 0.63;
    let (rx, rw) = (x + lw + 12.0, b - lw - 12.0);
    naechstes_spiel(ui, v, c, Rect::new(x, y, lw, 228.0));
    let h2 = ((h - 252.0) * 0.48).max(150.0);
    ansteht(ui, v, c, Rect::new(x, y + 240.0, lw, h2));
    let (y3, h3) = (y + 252.0 + h2, h - 252.0 - h2);
    let w2 = (lw - 12.0) / 2.0;
    form_karte(ui, v, c, Rect::new(x, y3, w2, h3));
    let r4 = Rect::new(x + w2 + 12.0, y3, w2, h3);
    if c.erste_woche_offen() { erste_woche_karte(ui, c, r4); } else { verein_karte(ui, v, c, r4); }
    managerfoto(ui, v, c, Rect::new(rx, y, 92.0, 112.0));
    saisonreise_karte(ui, c, Rect::new(rx + 104.0, y, rw - 104.0, 112.0));
    let rest = (h - 112.0 - 36.0).max(300.0);
    let liga = c.league();
    let vorher = look_an(&wo_look(c, Wo::Liga(liga)));
    tabelle_karte(ui, v, c, Rect::new(rx, y + 124.0, rw, rest * 0.40));
    torjaeger_karte(ui, v, c, Rect::new(rx, y + 136.0 + rest * 0.40, rw, rest * 0.30));
    let _ = crate::ui::seite_setzen(vorher);
    termine_karte(ui, v, c, Rect::new(rx, y + 148.0 + rest * 0.70, rw, rest * 0.30));
}

/// The next match: crests, form, competition and kick-off, the way to the line-up or the match.
fn naechstes_spiel(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect) {
    ui.card_titled(r, crate::inhalt::t("zentrale.spiel_naechstes"), Theme::akzent());
    let table = c.world.table(c.league());
    let form_of = |club: usize| table.iter().find(|x| x.club == club).map(|x| x.form.clone()).unwrap_or_default();
    if let Some((wo, f)) = c.own_fixtures().into_iter().find(|x| x.1.hg < 0) {
        let (h, a) = (f.h, f.a);
        // competition logo and "Bundesliga, Spieltag 2" between the crests (Fabian 26.11.); later a small kit view here
        let comp = match wo {
            Wo::Liga(_) => format!("{} {}", c.comp_name((wo, 0)), crate::tf!("wettbewerbe.spieltag", c.own_fixtures().iter().filter(|x| x.0 == wo && x.1.day <= f.day).count())),
            Wo::Pokal(k) => c.world.cups[k].fx.iter().position(|x| x.f.day == f.day && x.f.h == h && x.f.a == a).map(|i| c.comp_name((wo, i))).unwrap_or_else(|| c.world.cups[k].name.clone()),
        };
        ui.wettbewerb_logo_auf(r.x + r.w / 2.0, r.y + 66.0, 20.0, c.comp_cid(wo), Some(wo_look(c, wo).c1));
        ui.text_center(&ui.fit(&comp, 15.0, r.w - 380.0), r.x + r.w / 2.0, r.y + 106.0, 15.0, Theme::text2());
        for (k, club) in [h, a].iter().enumerate() {
            let cx = if k == 0 { r.x + 120.0 } else { r.x + r.w - 120.0 };
            let cl = &c.world.clubs[*club];
            ui.club_crest(cx, r.y + 92.0, 36.0, cl.id, hex(cl.c1), &cl.short);
            let nm = ui.fit(&cl.name, 22.0, 220.0);
            let w = measure_text(&nm, Some(&ui.head), 22, 1.0).width;
            ui.title(&nm, cx - w / 2.0, r.y + 160.0, 22.0, Theme::text());
            let fm = form_of(*club);
            form_squares(ui, cx - fm.len() as f32 * 13.0, r.y + 172.0, &fm);
        }
        let w = measure_text(crate::inhalt::t("ui.wort.gross_gegen"), Some(&ui.head), 34, 1.0).width;
        ui.title(crate::inhalt::t("ui.wort.gross_gegen"), r.x + r.w / 2.0 - w / 2.0, r.y + 140.0, 34.0, Theme::wahl());
        let when = if f.day == c.world.day { crate::id("heute").to_string() } else { crate::tf!("zentrale.in_tagen.viele", f.day - c.world.day) };
        ui.text_center(&crate::tf!("ui.pages.anstoss_15_30", date::long(c.world.season, f.day), when, crate::ligaregeln::zeit_text(f.zeit)), r.x + r.w / 2.0, r.y + 166.0, 16.0, Theme::text2());
        let label = if c.today_match().is_some() { crate::inhalt::t("pm.zum_spiel") } else { crate::inhalt::t("ui.pages.elf_vorbereiten") };
        if ui.button_gold(Rect::new(r.x + r.w / 2.0 - 130.0, r.y + 178.0, 260.0, 40.0), label) { v.go(if c.today_match().is_some() { Page::Spieltag } else { Page::Aufstellung }); }
    } else {
        ui.empty(Rect::new(r.x, r.y + 40.0, r.w, r.h - 40.0), crate::inhalt::t("ui.pages.die_saison_ist_gespielt_die"));
    }
}

/// What waits: first the one thing to do now with its reason, then the open matters, last the assistant's view.
fn ansteht(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect) {
    ui.card_titled(r, crate::inhalt::t("ui.pages.aufgaben_des_tages"), Theme::akzent());
    let w = c.was_jetzt();
    let farbe = if w.vorrang { Theme::problem() } else { Theme::akzent() };
    let ra = innen(r);
    let s = bereich(ui, v, ra);
    let mut y = r.y + 42.0 - s;
    let kw = 190.0;
    rrect(r.x + 8.0, y, r.w - 16.0, 46.0, 8.0, Theme::erhoehung());
    draw_rectangle(r.x + 8.0, y + 4.0, 5.0, 38.0, farbe);
    let frist = if w.frist.is_empty() { String::new() } else { format!(" · {}", w.frist) }; // roh
    ui.text_semi(&ui.fit(&format!("{}{frist}", w.titel), 17.0, r.w - kw - 60.0), r.x + 24.0, y + 20.0, 17.0, Theme::text());
    ui.text(&ui.fit(&w.grund, 13.0, r.w - kw - 60.0), r.x + 24.0, y + 38.0, 13.0, Theme::text2());
    if !w.knopf.is_empty() && ui.button(Rect::new(r.x + r.w - kw - 16.0, y + 7.0, kw, 32.0), &w.knopf, w.vorrang) {
        if let Some(p) = w.ziel { v.go(p); }
        if let Some(i) = w.msg { v.sel_msg = c.inbox.get(i).map(|m| m.id); }
    }
    y += 52.0;
    let mut tasks: Vec<(String, Page, Color)> = vec![];
    if c.fired { tasks.push((crate::inhalt::t("ui.pages.du_bist_ohne_verein_angebote").into(), Page::Posteingang, Theme::problem())); }
    if c.today_match().is_some() { tasks.push((crate::inhalt::t("ui.pages.heute_ist_spieltag").into(), Page::Spieltag, Theme::wahl())); }
    if c.press.is_some() { tasks.push((crate::inhalt::t("vorbereitung.pk_offen").into(), Page::Presse, hex(0x38bdf8))); }
    let dec = c.open_decisions();
    if dec > 0 { tasks.push((crate::tf!("ui.pages.entscheidungen_im_posteingang", dec), Page::Posteingang, Theme::achtung())); }
    let negs = c.negs.iter().filter(|n| n.am_zug()).count();
    if negs > 0 { tasks.push((crate::tf!("ui.pages.verhandlungen_warten_auf_dein_angebot", negs), Page::Verhandlungen, hex(0xfb923c))); }
    let sad = c.squad().iter().filter(|&&p| c.world.players[p].morale < 40.0).count();
    if sad > 0 { tasks.push((crate::tf!("ui.pages.spieler_sind_unzufrieden", sad), Page::Kabine, hex(0xa78bfa))); }
    let inj = c.squad().iter().filter(|&&p| c.world.players[p].inj > 0).count();
    if inj > 0 { tasks.push((crate::tf!("ui.pages.spieler_fallen_verletzt_aus", inj), Page::Medizin, hex(0xf472b6))); }
    // the first row already says it
    tasks.retain(|x| Some(x.1) != w.ziel);
    for (t, pg, col) in &tasks {
        let rr = Rect::new(r.x + 8.0, y, r.w - 16.0, 30.0);
        rrect(rr.x, rr.y, rr.w, rr.h, 8.0, if ui.hover(rr) { Theme::ueberlagerung() } else { Theme::erhoehung() });
        draw_rectangle(rr.x, rr.y + 4.0, 5.0, rr.h - 8.0, Theme::marke(*col));
        ui.text_semi(t, rr.x + 16.0, rr.y + 20.0, 15.0, Theme::text());
        ui.text_right("»", rr.x + rr.w - 12.0, rr.y + 21.0, 17.0, Theme::text2());
        if ui.hit(rr) { v.go(*pg); }
        y += 34.0;
    }
    let co = format!("{}: {}", c.co_name, c.co_opinion()); // roh
    y = ui.paragraph(&co, r.x + 16.0, y + 18.0, 14.0, r.w - 36.0, Theme::text2());
    bereich_ende(ra, s, y);
}

/// One player row of a card: photo, position, name, value. `i`: the row in a competition's colours.
fn spieler_zeile(ui: &mut Ui, v: &mut View, c: &Career, r: Rect, p: usize, wert: &str, farbe: Option<Color>, i: Option<usize>) {
    let pl = &c.world.players[p];
    let (t1, _) = match i { Some(i) => ui.zeile(r, i, pl.team == c.own as i32), None => (Theme::text(), Theme::text2()) };
    if ui.hover(r) { rrect(r.x, r.y, r.w, r.h, 4.0, alpha(t1, 0.10)); }
    let y = r.y + r.h * 0.5 + 5.0;
    ui.player_photo(r.x + 22.0, y - 5.0, 10.0, pl.id, &pl.name);
    ui.pos_tag(r.x + 38.0, y - 5.0, pos_de(&pl.pos));
    ui.text(&ui.fit(&pl.name, 15.0, r.w - 154.0), r.x + 82.0, y, 15.0, t1);
    ui.text_right(wert, r.x + r.w - 14.0, y, 15.0, farbe.unwrap_or(t1));
    if ui.hit(r) { v.modal = Modal::Player(p); }
}

/// Our players' form: the best and the weakest of the last matches.
fn form_karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    let t = crate::inhalt::t;
    ui.card_titled(r, t("ui.zd.form"), Theme::akzent());
    let mut sq: Vec<(usize, f32)> = c.squad().into_iter().filter_map(|p| { let l: Vec<f32> = c.world.players[p].last.iter().rev().take(3).copied().collect(); (!l.is_empty()).then(|| (p, l.iter().sum::<f32>() / l.len() as f32)) }).collect();
    sq.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    if sq.is_empty() { ui.text(t("ui.zd.noch_keine_noten"), r.x + 14.0, r.y + 60.0, 14.0, Theme::text2()); return; }
    let je = ((((r.h - 88.0) / 26.0) as usize) / 2).max(1);
    let mut y = r.y + 40.0;
    ui.text_semi(t("ui.zd.beste_form"), r.x + 14.0, y + 14.0, 12.0, Theme::gedaempft()); y += 20.0;
    for &(p, f) in sq.iter().take(je) { spieler_zeile(ui, v, c, Rect::new(r.x + 2.0, y, r.w - 4.0, 26.0), p, &format!("{f:.1}"), Some(Theme::gut()), None); y += 26.0; }
    ui.text_semi(t("ui.zd.schwaechste_form"), r.x + 14.0, y + 16.0, 12.0, Theme::gedaempft()); y += 22.0;
    for &(p, f) in sq.iter().rev().take(je.min(sq.len().saturating_sub(je))) { spieler_zeile(ui, v, c, Rect::new(r.x + 2.0, y, r.w - 4.0, 26.0), p, &format!("{f:.1}"), Some(Theme::problem()), None); y += 26.0; }
}

/// The club in figures: board, goal, fans, money, the season so far. A row leads to its page.
fn verein_karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    let t = crate::inhalt::t;
    ui.card_titled(r, t("ui.menu.verein"), Theme::akzent());
    let ampel = |x: f32| if x >= 60.0 { Theme::gut() } else if x >= 40.0 { Theme::achtung() } else { Theme::problem() };
    let sq = c.squad();
    let n = sq.len().max(1) as f32;
    let mor = sq.iter().map(|&p| c.world.players[p].morale).sum::<f32>() / n;
    let fit = sq.iter().map(|&p| c.world.players[p].fit).sum::<f32>() / n;
    let tab = c.world.table(c.league());
    let own = tab.iter().find(|x| x.club == c.own);
    let sp = own.map_or(0, |x| x.p).max(1) as f32;
    let zeilen: Vec<(&str, String, Color, Page)> = vec![
        (t("ui.menu.vorstand"), format!("{:.0}", c.confidence()), ampel(c.confidence()), Page::Praesidium),
        (t("ui.ueb.moral"), format!("{mor:.0}"), ampel(mor), Page::Kabine),
        (t("ui.ueb.fitness"), format!("{fit:.0} %"), ampel(fit - 10.0), Page::Medizin), // roh
        (t("ui.zd.punkte_spiel"), format!("{:.2}", own.map_or(0, |x| x.pts) as f32 / sp), Theme::text(), Page::Analyse),
        (t("ui.zd.tore_spiel"), format!("{:.1}", own.map_or(0, |x| x.gf) as f32 / sp), Theme::text(), Page::Analyse),
        (t("ui.zd.gegentore_spiel"), format!("{:.1}", own.map_or(0, |x| x.ga) as f32 / sp), Theme::text(), Page::Analyse),
    ];
    let zh = ((r.h - 44.0) / zeilen.len() as f32).min(34.0);
    for (i, (n, w, col, p)) in zeilen.into_iter().enumerate() {
        let rr = Rect::new(r.x + 2.0, r.y + 38.0 + i as f32 * zh, r.w - 4.0, zh);
        if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, Theme::erhoehung()); }
        ui.text(n, r.x + 14.0, rr.y + zh * 0.5 + 5.0, 15.0, Theme::text2());
        ui.text_right(&w, r.x + r.w - 14.0, rr.y + zh * 0.5 + 5.0, 16.0, lesbar(col, Theme::flaeche(), 3.0));
        if ui.hit(rr) { v.go(p); }
    }
}

/// The league table around us; a click opens the whole one.
fn tabelle_karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    let l = c.league();
    ui.card_titled(r, &c.world.leagues[l].name, Theme::akzent());
    let tab = c.world.table(l);
    let pos = tab.iter().position(|x| x.club == c.own).unwrap_or(0);
    let zh = 26.0;
    let n = (((r.h - 40.0) / zh) as usize).max(1);
    let ab = pos.saturating_sub(n / 2).min(tab.len().saturating_sub(n));
    for (k, row) in tab.iter().enumerate().skip(ab).take(n) {
        let rr = Rect::new(r.x + 1.0, r.y + 37.0 + (k - ab) as f32 * zh, r.w - 2.0, zh);
        let (t1, t2) = ui.zeile(rr, k, row.club == c.own);
        let y = rr.y + 18.0;
        let cl = &c.world.clubs[row.club];
        ui.text(&format!("{}", k + 1), r.x + 14.0, y, 14.0, t2);
        ui.club_crest(r.x + 50.0, y - 5.0, 8.0, cl.id, hex(cl.c1), &cl.short);
        ui.text(&ui.fit(&cl.name, 15.0, r.w - 190.0), r.x + 66.0, y, 15.0, t1);
        ui.text_right(&format!("{}", row.p), r.x + r.w - 96.0, y, 14.0, t2);
        ui.text_right(&format!("{:+}", row.gf - row.ga), r.x + r.w - 52.0, y, 14.0, t2);
        ui.text_right(&format!("{}", row.pts), r.x + r.w - 14.0, y, 15.0, t1);
    }
    if ui.hit(r) { v.table_league = Some(l); v.go(Page::Tabellen); }
}

/// The league's top scorers (league goals only); the head opens the rankings.
fn torjaeger_karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    let l = c.league();
    ui.card_titled(r, crate::inhalt::t("ui.zd.liga_tore"), Theme::akzent());
    let mut tore: Vec<(usize, u16)> = c.world.players.iter().enumerate().filter_map(|(p, pl)| pl.profil.ligen.iter().find(|x| x.l as usize == l && x.goals > 0).map(|x| (p, x.goals))).collect();
    tore.sort_by_key(|x| std::cmp::Reverse(x.1));
    if tore.is_empty() { ui.text(crate::inhalt::t("statistik.keine_tore"), r.x + 14.0, r.y + 60.0, 14.0, Theme::text2()); }
    for (i, &(p, g)) in tore.iter().take(((r.h - 40.0) / 26.0) as usize).enumerate() { spieler_zeile(ui, v, c, Rect::new(r.x + 1.0, r.y + 37.0 + i as f32 * 26.0, r.w - 2.0, 26.0), p, &g.to_string(), None, Some(i)); }
    if ui.hit(Rect::new(r.x, r.y, r.w, 36.0)) { v.table_league = Some(l); v.go(Page::Ranglisten); }
}

/// The last results and the next matches, each row in its competition's colours; a click opens the fixtures.
fn termine_karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    let t = crate::inhalt::t;
    ui.card_titled(r, t("ui.zd.spiele"), Theme::akzent());
    let n = (((r.h - 40.0) / 28.0) as usize).max(1);
    let fx = c.own_fixtures();
    let naechste = fx.iter().position(|x| x.1.hg < 0).unwrap_or(fx.len());
    let ab = naechste.saturating_sub((n / 2).max(1)).min(fx.len().saturating_sub(n));
    if fx.is_empty() { ui.text(t("ui.ueb.noch_keine_spiele"), r.x + 14.0, r.y + 60.0, 14.0, Theme::text2()); }
    for (i, (wo, f)) in fx.iter().skip(ab).take(n).enumerate() {
        let vorher = look_an(&wo_look(c, *wo));
        let rr = Rect::new(r.x + 1.0, r.y + 37.0 + i as f32 * 28.0, r.w - 2.0, 28.0);
        let (t1, t2) = ui.zeile(rr, 0, false);
        wo_streifen(c, *wo, rr.x, rr.y, rr.h);
        let heim = f.h == c.own;
        let cl = &c.world.clubs[if heim { f.a } else { f.h }];
        let y = rr.y + 19.0;
        ui.text(&date::short(c.world.season, f.day), rr.x + 14.0, y, 13.0, t2);
        ui.club_crest(rr.x + 100.0, y - 5.0, 9.0, cl.id, hex(cl.c1), &cl.short);
        ui.text(&ui.fit(&cl.name, 15.0, rr.w - 210.0), rr.x + 116.0, y, 15.0, t1);
        if f.hg >= 0 {
            let (g, gg) = if heim { (f.hg, f.ag) } else { (f.ag, f.hg) };
            let col = if g > gg { Theme::gut() } else if g < gg { Theme::problem() } else { Theme::achtung() };
            rrect(rr.x + rr.w - 54.0, rr.y + 5.0, 44.0, 18.0, 4.0, col);
            ui.text_center(&format!("{g}:{gg}"), rr.x + rr.w - 32.0, y, 13.0, on(col));
        } else { ui.text_right(t(if heim { "ui.vk.heim" } else { "ui.vk.auswaerts" }), rr.x + rr.w - 14.0, y, 14.0, t2); }
        let _ = crate::ui::seite_setzen(vorher);
    }
    if ui.hit(r) { v.go(Page::Spiele); }
}

static FOTO_DIALOG: std::sync::Mutex<Option<std::sync::mpsc::Receiver<Option<std::path::PathBuf>>>> = std::sync::Mutex::new(None);
thread_local! { static FOTO: std::cell::RefCell<Option<(std::time::SystemTime, Texture2D)>> = const { std::cell::RefCell::new(None) }; }
fn managerfoto(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect) {
    let datei = c.karriere_dir().join("manager.png");
    let fertig = FOTO_DIALOG.lock().unwrap().as_ref().and_then(|rx| rx.try_recv().ok());
    if let Some(g) = fertig {
        *FOTO_DIALOG.lock().unwrap() = None;
        if let Some(p) = g {
            match std::fs::read(&p).ok().filter(|b| Image::from_file_with_format(b, Some(ImageFormat::Png)).is_ok()) {
                Some(b) => { let _ = std::fs::create_dir_all(c.karriere_dir()); let _ = std::fs::write(&datei, b); FOTO.with(|f| *f.borrow_mut() = None); }
                None => v.toast(crate::inhalt::t("ui.manager.nur_png"), false),
            }
        }
    }
    ui.card(r);
    let zeit = std::fs::metadata(&datei).and_then(|m| m.modified()).ok();
    let tex = zeit.and_then(|z| FOTO.with(|f| {
        let mut f = f.borrow_mut();
        if f.as_ref().map_or(true, |x| x.0 != z) { *f = std::fs::read(&datei).ok().and_then(|b| Image::from_file_with_format(&b, Some(ImageFormat::Png)).ok()).map(|i| { let t = Texture2D::from_image(&i); t.set_filter(FilterMode::Linear); (z, t) }); }
        f.as_ref().map(|x| x.1.clone())
    }));
    let bild = Rect::new(r.x + 8.0, r.y + 8.0, r.w - 16.0, r.h - 30.0);
    match tex {
        Some(t) => {
            // centre crop to the box's shape
            let (tw, th) = (t.width(), t.height());
            let ziel = bild.w / bild.h;
            let (sw, sh) = if tw / th > ziel { (th * ziel, th) } else { (tw, tw / ziel) };
            draw_texture_ex(&t, bild.x, bild.y, WHITE, DrawTextureParams { dest_size: Some(vec2(bild.w, bild.h)), source: Some(Rect::new((tw - sw) / 2.0, (th - sh) / 2.0, sw, sh)), ..Default::default() });
        }
        None => {
            rrect(bild.x, bild.y, bild.w, bild.h, 6.0, Theme::erhoehung());
            ui.paragraph(crate::inhalt::t("ui.manager.foto_waehlen"), bild.x + 6.0, bild.y + bild.h / 2.0 - 8.0, 12.0, bild.w - 12.0, Theme::gedaempft());
        }
    }
    ui.text_center(&ui.fit(&c.coach, 13.0, r.w - 8.0), r.x + r.w / 2.0, r.y + r.h - 8.0, 13.0, Theme::text());
    if ui.hit(bild) && FOTO_DIALOG.lock().unwrap().is_none() { *FOTO_DIALOG.lock().unwrap() = Some(crate::fl27::bild_dialog()); }
}
