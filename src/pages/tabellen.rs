use super::*;

/// Zone of a table place: 0 CL, 1 EL, 2 Conference League, 3 promotion, 4 play-offs, 5 relegation / playout, 6 relegated.
pub fn tabellen_zone(pl: usize, rows: usize, ab: usize, rel: &[usize], pout: &[usize], auf: usize, po: &[usize], euro: &[(usize, usize)]) -> Option<u8> {
    if ab > 0 && pl + ab > rows { return Some(6); }
    if rel.contains(&pl) || pout.contains(&pl) { return Some(5); }
    if let Some(e) = euro.iter().find(|e| e.0 == pl) { return Some(e.1.min(2) as u8); }
    if pl <= auf { return Some(3); }
    if po.contains(&pl) { return Some(4); }
    None
}
/// A league's zones for tabellen_zone: (down, relegation tie, playout, up, play-offs, Europe).
#[allow(clippy::type_complexity)]
pub fn liga_zonen(c: &Career, l: usize) -> (usize, Vec<usize>, Vec<usize>, usize, Vec<usize>, Vec<(usize, usize)>) { liga_zonen_w(&c.world, l) }
pub fn liga_zonen_w(w: &crate::world::World, l: usize) -> (usize, Vec<usize>, Vec<usize>, usize, Vec<usize>, Vec<(usize, usize)>) {
    let regel = w.regel(l);
    let ((auf, po), ab) = (w.aufstieg_plaetze(l), regel.ab);
    // relegation ties and playouts only where this world has a league below (Discord 07.12.: zones shown that the
    // season end never plays)
    let unten = w.hat_unter(l);
    let rel: Vec<usize> = regel.relegation.as_ref().filter(|_| unten).map(|r| r.plaetze().collect()).unwrap_or_default();
    let pout: Vec<usize> = regel.playout.as_ref().filter(|_| unten).map(|p| p.plaetze.clone()).unwrap_or_default();
    let euro: Vec<(usize, usize)> = w.europa_plaetze(w.season as i64 - 1).iter().find(|x| x.0 == l).map(|x| x.2.iter().flat_map(|p| {
        let t = p.stufe();
        p.plaetze.iter().filter_map(move |o| if let crate::ligaregeln::Ort::Platz(n) = o { Some((*n, t)) } else { None })
    }).collect()).unwrap_or_default();
    (ab, rel, pout, auf, po, euro)
}
pub fn zone_farbe(z: u8) -> Color {
    match z { 0 => hex(0x1E6BFF), 1 => hex(0xF28C28), 2 => hex(0x2EB872), 3 => hex(0x18A058), 4 => hex(0x7C5CFF), 5 => Theme::achtung(), _ => Theme::problem() }
}

// ================================================================ Tabellen
thread_local! { static VORSAISON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; static ANSICHT: std::cell::Cell<Option<(usize, usize)>> = const { std::cell::Cell::new(None) }; static SAISON_ZURUECK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
/// Preview: the tables open that many seasons back.
pub fn saison_zurueck(n: usize) { SAISON_ZURUECK.with(|x| x.set(n)); }
pub(super) fn tabellen(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // no list on the left any more (Fabian 22.11.): country and competition are chosen in the banner, the page has the
    // whole width for table, scorers, form and news
    let gruppen = wettbewerb_gruppen(c);
    let l = v.table_league.unwrap_or(c.liga_vorgabe());
    let x = x0() + 4.0;
    let tw = cbreite();
    let felder = wettbewerb_felder(c, &gruppen, l, Rect::new(x + tw - 480.0, seite_oben() - 40.0, 470.0, 36.0));
    if let Some((f, i)) = auswahl_vorher(ui, v, &felder) { v.table_league = Some(wahl_umsetzen(&gruppen, l, f, i)); v.league_scroll = 0; }
    let l = v.table_league.unwrap_or(c.liga_vorgabe());
    if l >= 1000 && l - 1000 < c.world.cups.len() {
        if let Some(f) = cup_view(ui, v, c, l - 1000, x, tw) { super::sandbox::klick(v, c, Wo::Pokal(l - 1000), f); }
        auswahl_zeichnen(ui, v, &felder);
        return;
    }
    let lg = &c.world.leagues[l];
    let mut lk = wettbewerb_look(c, &lg.key, 9, &lg.land);
    seite_an(&mut lk);
    let lx = wettbewerb_banner(ui, Rect::new(x, seite_oben() - 44.0, tw, 46.0), &lk, c.world.cids.get(&lg.key).copied(), &lg.anzeige());
    let bilanz = lk.seite.as_ref().is_some_and(|s| !s.kugeln);
    let kugeln = lk.seite.as_ref().is_some_and(|s| s.kugeln);
    // zones from daten/ligaregeln.toml: up, play-offs, relegation tie, playout, down; Europe for a top league
    let regel = c.world.regel(l);
    let oben = c.world.ueber_index(l);
    let (ab, rel, pout, auf, po, euro) = liga_zonen(c, l);
    let hinweis = if lg.beobachten { crate::inhalt::t(if lg.mitspielen { "ui.pages.beobachtet_land" } else { "ui.pages.beobachtet_kurz" }) } else { match lg.detail { 0 => crate::inhalt::t("ui.pages.deine_liga_jedes_spiel_mit"), 1 => crate::inhalt::t("ui.pages.detailliert_torschuetzen_und_verletzunge"), _ => crate::inhalt::t("ui.pages.nur_ergebnisse") } };
    let hx = (x + 260.0).max(lx + ui.measure_title(&lg.anzeige(), 26.0) + 16.0);
    // left of the two choice fields: the season's stepper, then the one for tournament and group
    let links = if c.world.archiv.iter().any(|a| a.liga == l) { 780.0 } else { 500.0 };
    let platz = x + tw - links - if lg.turniere.is_empty() { 0.0 } else { 280.0 } - hx;
    let hinweis = if platz < 120.0 { String::new() } else { ui.fit(hinweis, 15.0, platz) };
    ui.text(&hinweis, hx, seite_oben() - 14.0, 15.0, lk.text2);
    // estimated in daten/ligaregeln.toml (sicher = false) or no entry there: the standard rules
    if !regel.sicher && hx + ui.measure(&hinweis, 15.0) + 200.0 < hx + platz { ui.text(crate::inhalt::t("ui.pages.regel_geschaetzt"), hx + ui.measure(&hinweis, 15.0), seite_oben() - 14.0, 15.0, Theme::achtung()); }
    // this season or the season before (Fabian 24.11.: last season's table and scorers stay readable)
    // 0.9 (feature gedaechtnis): every season kept, one step back per click
    let gedaechtnis = c.feature("gedaechtnis"); // roh
    let mut alte: Vec<&crate::world::LigaArchiv> = c.world.archiv.iter().filter(|a| a.liga == l).collect();
    alte.sort_by_key(|a| std::cmp::Reverse(a.season));
    let zurueck = if gedaechtnis { SAISON_ZURUECK.with(|x| x.get()).min(alte.len()) } else { VORSAISON.with(|x| x.get()) as usize };
    let archiv = alte.get(zurueck.saturating_sub(1)).map(|a| (*a).clone());
    let vorsaison = archiv.is_some() && zurueck > 0;
    if gedaechtnis && !alte.is_empty() {
        let text = if vorsaison { date::season_label(alte[zurueck - 1].season) } else { crate::inhalt::t("ui.saison.diese_saison").to_string() };
        if let Some(d) = stufe(ui, Rect::new(x + tw - 760.0, seite_oben() - 38.0, 270.0, 32.0), &text, zurueck < alte.len(), zurueck > 0) { SAISON_ZURUECK.with(|x| x.set((zurueck as i32 - d) as usize)); }
    } else if let Some(a) = &archiv {
        let titel = [crate::inhalt::t("ui.saison.diese_saison").to_string(), crate::date::season_label(a.season)];
        let refs: Vec<&str> = titel.iter().map(|x| x.as_str()).collect();
        if let Some(i) = ui.segment(Rect::new(x + tw - 760.0, seite_oben() - 38.0, 270.0, 32.0), &refs, vorsaison as usize) { VORSAISON.with(|x| x.set(i == 1)); }
    }
    // a watched league abroad (beobachten.rs) has no table before its estimate at the season's end: a short note instead
    let leer = !vorsaison && lg.ohne_spiele() && lg.basis.is_empty();
    let ansichten = if vorsaison { vec![] } else { c.world.tabellen_ansichten(l) };
    let ansicht = if ansichten.is_empty() { None } else {
        let jetzt = c.world.turnier_jetzt(l);
        let std = ansichten.iter().position(|a| a.1 == jetzt && a.2.is_none_or(|g| c.world.leagues[l].teams.contains(&c.own) && c.world.leagues[l].turniere[jetzt.unwrap_or(0)].gruppen.get(g).is_some_and(|g| g.1.contains(&c.own)))).or(ansichten.iter().position(|a| a.1 == jetzt)).unwrap_or(0);
        let i = ANSICHT.with(|x| x.get()).filter(|x| x.0 == l && x.1 < ansichten.len()).map_or(std, |x| x.1);
        // tournament and group, one step per click
        if let Some(d) = stufe(ui, Rect::new(x + tw - links - 260.0, seite_oben() - 38.0, 270.0, 32.0), &ansichten[i].0, i > 0, i + 1 < ansichten.len()) { ANSICHT.with(|x| x.set(Some((l, (i as i32 + d).clamp(0, ansichten.len() as i32 - 1) as usize)))); }
        Some((ansichten[i].1, ansichten[i].2))
    };
    let table = if let Some((Some(t), g)) = ansicht { c.world.turnier_tabelle(l, t, g) } else if vorsaison { archiv.as_ref().map(|a| a.tabelle.clone()).unwrap_or_default() } else if leer { vec![] } else { c.world.table(l) };
    let rows = table.len();
    let area = Rect::new(x, seite_oben() + 6.0, tw * 0.64, hoehe() - seite_oben() - 22.0);
    ui.card(area);
    if leer { ui.paragraph(&crate::tf!("ui.pages.beobachtet_text", lg.teams.len()), area.x + 20.0, area.y + 60.0, 16.0, area.w - 40.0, Theme::text2()); }
    draw_rectangle(area.x + 10.0, area.y, area.w - 20.0, 3.0, lk.akzent_lesbar);
    if bilanz { player_row_head(ui, area.x, area.y + 22.0, &[("#", 10.0), (crate::inhalt::t("ui.wort.gross_verein"), 70.0), (crate::inhalt::t("ui.wort.gross_sp"), 330.0), (crate::inhalt::t("ui.tabelle.bilanz"), 386.0), (crate::inhalt::t("ui.wort.gross_tore"), 462.0), (crate::inhalt::t("ui.tabelle.diff"), 520.0), (crate::inhalt::t("ui.wort.gross_pkt"), 572.0), (crate::inhalt::t("ui.wort.gross_form"), 620.0)]); } else {
    player_row_head(ui, area.x, area.y + 22.0, &[("#", 10.0), (crate::inhalt::t("ui.wort.gross_verein"), 70.0), (crate::inhalt::t("ui.wort.gross_sp"), 330.0), (crate::inhalt::t("ui.wort.buchstabe_s"), 370.0), (crate::inhalt::t("ui.wort.buchstabe_u"), 400.0), (crate::inhalt::t("ui.wort.buchstabe_n"), 430.0), (crate::inhalt::t("ui.wort.gross_tore"), 462.0), (crate::inhalt::t("ui.tabelle.diff"), 520.0), (crate::inhalt::t("ui.wort.gross_pkt"), 572.0), (crate::inhalt::t("ui.wort.gross_form"), 620.0)]); }
    // rows keep a readable height (26 to 32); a long table (league phase, 36 teams) scrolls instead of being squeezed
    let rh = ((area.h - 36.0) / rows as f32).clamp(26.0, 32.0);
    let vis = ((area.h - 36.0) / rh) as usize;
    let start = scroll_rows(ui, v, area, rows, vis);
    let mut zonen: Vec<u8> = vec![];
    // a tournament's table marks the places in its title round, the annual one who goes down (by averages: not the last)
    let unter = c.world.absteiger_zone(l, ab);
    let titel = ansicht.and_then(|a| a.0).map(|t| c.world.turnier_plaetze(l, t, ansicht.and_then(|a| a.1)));
    let zone_von = |pl: usize, k: usize| match (&titel, &unter) {
        (Some(v), _) => v.contains(&k).then_some(4),
        (None, Some(u)) => if u.contains(&k) { Some(6) } else { tabellen_zone(pl, rows, 0, &rel, &pout, auf, &po, &euro) },
        _ => tabellen_zone(pl, rows, ab, &rel, &pout, auf, &po, &euro),
    };
    for (i, r) in table.iter().enumerate().skip(start).take(vis) {
        let y = area.y + 30.0 + (i - start) as f32 * rh;
        let rr = Rect::new(area.x + 4.0, y, area.w - 8.0, rh - 2.0);
        // TV look: full rows in turn, the own club highlighted, the text in whatever reads on it
        let bg = lk.seite.as_ref().map(|s| s.zeile(i, r.club == c.own));
        let tf = bg.map_or(Theme::text(), crate::ui::on);
        if let Some(b) = bg { draw_rectangle(rr.x, y, rr.w, rh, b); } else if r.club == c.own { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, alpha(Theme::akzent(), 0.16)); }
        let pl = i + 1;
        // the zone of the place (Fabian 23.11.: plainly visible who goes to Europe, up, into the play-offs or down)
        let zone = zone_von(pl, r.club);
        if let Some(z) = zone {
            let col = zone_farbe(z);
            if !zonen.contains(&z) { zonen.push(z); }
            if r.club != c.own && bg.is_none() { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, alpha(col, 0.09)); }
            draw_rectangle(rr.x, rr.y + 1.0, 5.0, rr.h - 2.0, col);
        }
        // a line between two zones
        if i + 1 < rows && table.get(pl).is_some_and(|x| zone != zone_von(pl + 1, x.club)) && i + 1 < start + vis { draw_rectangle(rr.x, rr.y + rh - 2.0, rr.w, 1.0, alpha(Theme::text2(), 0.35)); }
        let ty = y + rh * 0.7;
        let fs = (rh * 0.55).min(17.0);
        if bg.is_some() { ui.title(&format!("{}", i + 1), area.x + 14.0, ty, fs + 1.0, tf); } else { ui.text(&format!("{}", i + 1), area.x + 12.0, ty, fs, Theme::text2()); }
        let (c1, _) = club_color(c, r.club);
        let k = &c.world.clubs[r.club];
        if let Some(b) = bg { seite_wappen(ui, area.x + 52.0, y + rh / 2.0, rh * 0.38, k, b); } else { ui.club_crest(area.x + 52.0, y + rh / 2.0 - 1.0, rh * 0.4, k.id, c1, &k.short); }
        let sperre = oben.map_or(false, |o| !c.world.darf_aufsteigen(r.club, o));
        let nm = ui.fit(&c.world.clubs[r.club].name, fs, if sperre { 170.0 } else { 250.0 });
        let gross = ui.fit_title(&c.world.clubs[r.club].name.to_uppercase(), fs + 1.0, if sperre { 160.0 } else { 235.0 });
        if bg.is_some() { ui.title(&gross, area.x + 72.0, ty, fs + 1.0, tf); } else { ui.text_semi(&nm, area.x + 70.0, ty, fs, Theme::text()); }
        if sperre { let w = if ui.eigene_schrift(&gross) { ui.measure_title(&gross, fs + 1.0) } else { ui.measure_semi(&nm, fs) }; ui.text(crate::inhalt::t("ui.pages.kein_aufstieg"), area.x + 78.0 + w, ty, 12.0, alpha(tf, 0.7)); }
        ui.text(&format!("{}", r.p), area.x + 330.0, ty, fs, tf);
        if bilanz { ui.text_center(&format!("{}-{}-{}", r.w, r.d, r.l), area.x + 408.0, ty, fs, tf); }
        else { for (val, cx) in [(r.w, 370.0), (r.d, 400.0), (r.l, 430.0)] { ui.text(&format!("{val}"), area.x + cx, ty, fs, tf); } }
        ui.text(&format!("{}:{}", r.gf, r.ga), area.x + 462.0, ty, fs, tf);
        // goal difference with its sign (Fabian 24.11.)
        let d = r.gf - r.ga;
        ui.text(&format!("{d:+}").replace('-', "−"), area.x + 520.0, ty, fs, if bg.is_some() { tf } else if d > 0 { Theme::gut() } else if d < 0 { Theme::problem() } else { Theme::text2() });
        if bg.is_some() { ui.title(&format!("{}", r.pts), area.x + 572.0, ty, fs + 4.0, tf); } else { ui.text_semi(&format!("{}", r.pts), area.x + 572.0, ty, fs, Theme::text()); }
        if kugeln {
            // the last five as round marks with the letter, then the next opponent's crest
            for (j, ch) in r.form.iter().skip(r.form.len().saturating_sub(5)).enumerate() {
                let (col, t) = match ch { 'S' => (hex(0x2e8b4f), "ui.wort.buchstabe_s"), 'N' => (hex(0xe5152f), "ui.wort.buchstabe_n"), _ => (hex(0x8d8799), "ui.wort.buchstabe_u") };
                let (cx, cy) = (area.x + 628.0 + j as f32 * 18.0, y + rh / 2.0 - 1.0);
                draw_circle(cx, cy, 8.0, col);
                ui.text_center(crate::inhalt::t(t), cx, cy + 4.0, 10.0, crate::ui::on(col));
            }
            if let Some(f) = (!vorsaison).then(|| lg.fixtures.iter().filter(|f| f.hg < 0 && (f.h == r.club || f.a == r.club)).min_by_key(|f| f.day)).flatten() {
                let o = c.world.club(if f.h == r.club { f.a } else { f.h });
                if area.w > 734.0 { seite_wappen(ui, area.x + 724.0, y + rh / 2.0, 9.0, o, bg.unwrap_or(Theme::flaeche())); }
            }
        } else { for (j, ch) in r.form.iter().enumerate() { let col = match ch { 'S' => Theme::gut(), 'N' => Theme::problem(), _ => Theme::achtung() }; rrect(area.x + 620.0 + j as f32 * 14.0, y + rh * 0.25, 10.0, rh * 0.45, 2.0, col); } }
        if ui.hit(rr) { v.verein_oeffnen(c, r.club, 0); }
    }
    // legend of the zones shown, under the table
    zonen.sort();
    let mut lx = area.x + 12.0;
    for z in zonen {
        let col = zone_farbe(z);
        let t = crate::inhalt::t(&format!("ui.tabelle.zone.{z}"));
        draw_rectangle(lx, area.y + area.h - 18.0, 12.0, 10.0, col);
        ui.text(t, lx + 16.0, area.y + area.h - 8.0, 13.0, Theme::text2());
        lx += ui.measure(t, 13.0) + 34.0;
    }
    // how clubs level on points are ordered, when it is not goal difference first
    let gl = match c.world.gleichstand(l).first().map(|k| k.as_str()) { Some("direkt_punkte") => crate::inhalt::t("ui.tabelle.gleichstand_direkt"), Some("siege") => crate::inhalt::t("ui.tabelle.gleichstand_siege"), _ => "" }; // roh
    if !gl.is_empty() && !vorsaison && lx + ui.measure(gl, 13.0) < area.x + area.w - 12.0 { ui.text_right(gl, area.x + area.w - 12.0, area.y + area.h - 8.0, 13.0, Theme::text2()); }
    // right: scorers and scorer points side by side, the form table and the league's news (Fabian 22.11.)
    let rx = x + tw * 0.64 + 12.0;
    let rw = tw * 0.36 - 12.0;
    let hoch = hoehe() - seite_oben() - 22.0;
    // only goals and assists of this league (Fabian 23.11.)
    let spieler: Vec<usize> = (0..c.world.players.len()).filter(|&p| c.world.players[p].profil.ligen.iter().any(|x| x.l as usize == l)).collect();
    let r1 = Rect::new(rx, seite_oben() + 6.0, rw, hoch * 0.42);
    ui.card_titled(r1, crate::inhalt::t("statistik.torjaeger_hinweis"), lk.c1);
    let halb = (r1.w - 36.0) / 2.0;
    for (seite, titel) in [crate::inhalt::t("ui.liga.tore"), crate::inhalt::t("ui.liga.scorer")].iter().enumerate() {
        let sx = r1.x + 14.0 + seite as f32 * (halb + 8.0);
        ui.text_semi(&titel.to_uppercase(), sx, r1.y + 56.0, 12.0, Theme::gedaempft());
        let alt = |p: usize| archiv.as_ref().and_then(|a| a.torjaeger.iter().find(|x| x.0 == p)).map(|x| (x.1 as u32, x.2 as u32)).unwrap_or((0, 0));
        let wert = |p: usize| { let (g, a) = if vorsaison { alt(p) } else { let x = c.world.players[p].in_liga(l); (x.goals as u32, x.assists as u32) }; if seite == 0 { g } else { g + a } };
        let quelle: Vec<usize> = if vorsaison { archiv.as_ref().map(|a| a.torjaeger.iter().map(|x| x.0).collect()).unwrap_or_default() } else { spieler.clone() };
        let mut l2: Vec<usize> = quelle.iter().copied().filter(|&p| wert(p) > 0).collect();
        l2.sort_by_key(|&p| std::cmp::Reverse(wert(p)));
        if l2.is_empty() {
            // a league without scorers says why: it plays no matches here, or only its results are known
            let grund = if leer { "ui.liga.tore_beobachtet" } else if table.iter().any(|r| r.gf > 0) { "ui.liga.tore_unbekannt" } else { "statistik.keine_tore" };
            ui.paragraph(crate::inhalt::t(grund), sx, r1.y + 80.0, 13.0, halb, Theme::text2());
        }
        let n = ((r1.h - 76.0) / 24.0) as usize;
        for (j, &p) in l2.iter().take(n).enumerate() {
            let pl = &c.world.players[p];
            let yy = r1.y + 80.0 + j as f32 * 24.0;
            if pl.team == c.own as i32 { rrect(sx - 4.0, yy - 16.0, halb + 8.0, 22.0, 5.0, alpha(Theme::akzent(), 0.16)); }
            let rr = Rect::new(sx - 4.0, yy - 16.0, halb + 8.0, 22.0);
            if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 5.0, alpha(Theme::text(), 0.10)); }
            if ui.hit(rr) { v.modal = Modal::Player(p); }
            ui.player_photo(sx + 9.0, yy - 5.0, 9.0, pl.id, &pl.name);
            let cl = &c.world.clubs[pl.team.max(0) as usize];
            ui.club_crest(sx + 26.0, yy - 5.0, 6.0, cl.id, hex(cl.c1), &cl.short);
            ui.text(&ui.fit(&pl.name, 13.0, halb - 70.0), sx + 36.0, yy, 13.0, if pl.team == c.own as i32 { Theme::gold_text() } else { Theme::text() });
            ui.text_right(&format!("{}", wert(p)), sx + halb, yy, 14.0, lk.akzent_lesbar);
        }
    }
    // the form table: points from the last five matches
    let r2 = Rect::new(rx, r1.y + r1.h + 10.0, rw, hoch * 0.3);
    ui.card_titled(r2, crate::inhalt::t("ui.liga.form"), lk.c1);
    let mut form: Vec<(usize, i32, Vec<char>)> = table.iter().map(|r| (r.club, r.form.iter().map(|ch| match ch { 'S' => 3, 'U' => 1, _ => 0 }).sum(), r.form.clone())).collect();
    form.sort_by_key(|x| std::cmp::Reverse(x.1));
    let n = ((r2.h - 56.0) / 24.0) as usize;
    for (j, (k, pkt, f)) in form.iter().take(n).enumerate() {
        let yy = r2.y + 60.0 + j as f32 * 24.0;
        let cl = &c.world.clubs[*k];
        ui.club_crest(r2.x + 22.0, yy - 5.0, 8.0, cl.id, hex(cl.c1), &cl.short);
        ui.verein(&cl.name, r2.x + 36.0, yy, 13.0, r2.w - 190.0, if *k == c.own { Theme::gold_text() } else { Theme::text() }, false, 0.0);
        for (q, ch) in f.iter().enumerate() { let col = match ch { 'S' => Theme::gut(), 'N' => Theme::problem(), _ => Theme::achtung() }; rrect(r2.x + r2.w - 120.0 + q as f32 * 14.0, yy - 11.0, 10.0, 12.0, 2.0, col); }
        ui.text_right(&format!("{pkt}"), r2.x + r2.w - 14.0, yy, 14.0, Theme::text2());
    }
    // an archived season: the league's champions so far instead of today's news (0.9)
    if vorsaison && gedaechtnis {
        let r3 = Rect::new(rx, r2.y + r2.h + 10.0, rw, seite_oben() + 6.0 + hoch - (r2.y + r2.h + 10.0));
        ui.card_titled(r3, crate::inhalt::t("ui.gd.meister"), Theme::gold());
        let m: Vec<&crate::cups::Title> = c.world.titles.iter().rev().filter(|x| x.comp == lg.name).collect();
        let n = ((r3.h - 56.0) / 26.0).max(1.0) as usize;
        let start = scroll_rows(ui, v, r3, m.len(), n);
        for (j, x) in m.iter().skip(start).take(n).enumerate() {
            let yy = r3.y + 62.0 + j as f32 * 26.0;
            let k = c.world.club(x.club);
            if archiv.as_ref().is_some_and(|a| a.season == x.season) { rrect(r3.x + 8.0, yy - 17.0, r3.w - 20.0, 24.0, 5.0, alpha(Theme::gold(), 0.16)); }
            ui.text(&date::season_label(x.season), r3.x + 14.0, yy, 14.0, Theme::text2());
            ui.club_crest(r3.x + 112.0, yy - 5.0, 9.0, k.id, club_color(c, x.club).0, &k.short);
            ui.verein(&k.name, r3.x + 128.0, yy, 14.0, r3.w - 150.0, if x.club == c.own { Theme::gold_text() } else { Theme::text() }, false, 0.0);
        }
        auswahl_zeichnen(ui, v, &felder);
        return;
    }
    // news of this league: the newspaper items naming one of its clubs, newest first
    let r3 = Rect::new(rx, r2.y + r2.h + 10.0, rw, seite_oben() + 6.0 + hoch - (r2.y + r2.h + 10.0));
    ui.card_titled(r3, crate::inhalt::t("ui.liga.news"), lk.c1);
    let namen: Vec<String> = lg.teams.iter().map(|&t| c.world.clubs[t].name.clone()).collect();
    let ra = innen(r3);
    let sr = bereich(ui, v, ra);
    let mut yy = r3.y + 56.0 - sr;
    let mut gezeigt = 0;
    // shortcut: the 30 newest items, more would cost frames; a news page lists all
    for nw in c.feed.iter().filter(|nw| nw.verein.is_some_and(|k| lg.teams.contains(&k)) || namen.iter().any(|n| nw.head.contains(n.as_str()) || nw.text.contains(n.as_str()))).take(30) {
        ui.text(&date::short(nw.season, nw.day), r3.x + 14.0, yy, 12.0, Theme::gedaempft());
        yy = ui.paragraph(&ui.fit(&nw.head, 13.0, (r3.w - 28.0) * 2.0), r3.x + 14.0, yy + 16.0, 13.0, r3.w - 28.0, Theme::text()) + 8.0;
        gezeigt += 1;
    }
    // the league's own news when the papers say little: the leader and the last matchday's results
    if gezeigt < 3 {
        if let Some(erster) = c.world.table(l).first().filter(|r| r.p > 0) {
            ui.text_passend(&crate::tf!("ui.liga.fuehrer", c.world.clubs[erster.club].name.clone(), erster.pts, erster.p), r3.x + 14.0, yy + 4.0, 13.0, r3.w - 28.0, 1, Theme::text());
            yy += 24.0;
            gezeigt += 1;
        }
        if let Some(tag) = lg.fixtures.iter().filter(|f| f.hg >= 0).map(|f| f.day).max() {
            ui.text(&crate::tf!("ui.liga.zuletzt", date::short(c.world.season, tag)), r3.x + 14.0, yy + 4.0, 12.0, Theme::gedaempft());
            yy += 20.0;
            for f in lg.fixtures.iter().filter(|f| f.day == tag && f.hg >= 0) {
                ui.text_passend(&format!("{} – {} {}:{}", c.world.clubs[f.h].short, c.world.clubs[f.a].short, f.hg, f.ag), r3.x + 14.0, yy + 4.0, 13.0, r3.w - 28.0, 1, Theme::text2());
                yy += 20.0;
                gezeigt += 1;
            }
        }
    }
    if gezeigt == 0 { ui.text(crate::inhalt::t("ui.liga.keine_news"), r3.x + 14.0, yy, 13.0, Theme::text2()); }
    bereich_ende(ra, sr, yy + 10.0);
    auswahl_zeichnen(ui, v, &felder);
}

/// A cup or European competition: league-phase table (Europe) and the knock-out rounds with results.
static CUP_REITER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Bracket (0) or list (1) of the knock-out rounds (Discord 06.12.: the early rounds stay reachable).
static CUP_BAUM: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// "Save as image" pressed: the next frame draws the card without its buttons and hands it to main.rs to save.
static BILD_WUNSCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static BILD_BEREIT: std::sync::Mutex<Option<(Rect, std::path::PathBuf)>> = std::sync::Mutex::new(None);
/// The bracket card drawn this frame and the file it goes to (main.rs saves the screen part after the frame).
pub fn turnierbaum_bild() -> Option<(Rect, std::path::PathBuf)> { BILD_BEREIT.lock().ok()?.take() }
pub fn turnierbaum_bild_wuenschen() { BILD_WUNSCH.store(true, std::sync::atomic::Ordering::Relaxed); }
/// The latest results and the next fixtures of a competition (Fabian 23.11.: always on the schedule); the own club's
/// matches highlighted, the latest stage of play first.
fn cup_spiele_kasten(ui: &mut Ui, v: &mut View, c: &Career, ci: usize, r: Rect, lk: &Look) {
    let cup = &c.world.cups[ci];
    ui.card_titled(r, crate::inhalt::t("ui.cup.spiele"), lk.c1);
    let mut gespielt: Vec<&crate::cups::CupFx> = cup.spiele().filter(|f| f.f.hg >= 0).collect();
    gespielt.sort_by_key(|f| (cup.vor_wechsel(f.stage), std::cmp::Reverse(f.f.day)));
    let mut offen: Vec<&crate::cups::CupFx> = cup.spiele().filter(|f| f.f.hg < 0).collect();
    offen.sort_by_key(|f| f.f.day);
    let n = (((r.h - 110.0) / 2.0) / 20.0).max(1.0) as usize;
    let ka = innen(r);
    let sc = bereich(ui, v, ka);
    let mut y = r.y + 54.0 - sc;
    for (titel, liste) in [(crate::inhalt::t("ui.cup.letzte"), gespielt), (crate::inhalt::t("ui.cup.naechste"), offen)] {
        ui.text_semi(titel, r.x + 14.0, y, 14.0, lk.akzent_lesbar);
        y += 22.0;
        if liste.is_empty() { ui.text(crate::inhalt::t("ui.cup.keine"), r.x + 14.0, y, 14.0, Theme::gedaempft()); y += 22.0; }
        // the own matches first, then the rest of that day
        let mut l = liste.clone();
        l.sort_by_key(|f| !(f.f.h == c.own || f.f.a == c.own));
        let tag = l.first().map(|f| f.f.day);
        let mut auswahl: Vec<&&crate::cups::CupFx> = l.iter().filter(|f| f.f.h == c.own || f.f.a == c.own).take(2).collect();
        auswahl.extend(liste.iter().filter(|f| Some(f.f.day) == tag && !(f.f.h == c.own || f.f.a == c.own)));
        for f in auswahl.into_iter().take(n) {
            let mine = f.f.h == c.own || f.f.a == c.own;
            // both teams with crest and name (Fabian 25.11.), the date and kick-off or the score on the right
            let res = if f.f.hg < 0 { format!("{} {}", date::short(c.world.season, f.f.day), crate::ligaregeln::zeit_text(f.f.zeit)) } else { format!("{}:{}", f.f.hg, f.f.ag) };
            let rw = ui.measure(&res, 13.0) + 8.0;
            let halb = (r.w - 28.0 - rw - 60.0) / 2.0;
            let farbe = if mine { Theme::gold() } else { Theme::text() };
            for (k, club) in [f.f.h, f.f.a].into_iter().enumerate() {
                let kl = c.world.club(club);
                let x = r.x + 14.0 + k as f32 * (halb + 30.0);
                ui.club_crest(x + 9.0, y - 5.0, 9.0, kl.id, hex(kl.c1), &kl.short);
                ui.verein(&kl.name, x + 24.0, y, 14.0, halb - 24.0, farbe, false, 0.0);
            }
            verein_klick(ui, v, c, &f.f, Rect::new(r.x + 14.0, y - 17.0, 2.0 * halb + 30.0, 22.0), r.x + 14.0 + halb + 15.0);
            ui.text_center("–", r.x + 14.0 + halb + 15.0, y, 14.0, Theme::gedaempft());
            ui.text_right(&res, r.x + r.w - 14.0, y, 13.0, Theme::text2());
            y += 24.0;
        }
        y += 14.0;
    }
    bereich_ende(ka, sc, y);
}
/// A cup's page; the fixture a sandbox button was pressed for (the caller has the career to change).
fn cup_view(ui: &mut Ui, v: &mut View, c: &Career, ci: usize, x: f32, tw: f32) -> Option<Fixture> {
    let cup = &c.world.cups[ci];
    let mut lk = wo_look(c, Wo::Pokal(ci));
    seite_an(&mut lk);
    let nach_name = wettbewerb_banner(ui, Rect::new(x, seite_oben() - 44.0, tw, 46.0), &lk, c.world.cids.get(&cup.key).copied(), &cup.name);
    let status = match cup.winner { Some(w) => crate::tf!("ui.pages.sieger", c.world.club(w).name), None => crate::tf!("ui.pages.laeuft", if cup.stage < 10 && cup.plan().is_none() { crate::inhalt::t("ui.pages.ligaphase").to_string() } else if cup.plan().is_some() { cup.runde_jetzt() } else { crate::cups::runden_name(cup, cup.stage, cup.spiele().filter(|x| x.stage == cup.stage && x.leg <= 1).count()) }) };
    // more about the competition (Fabian 23.11.): title holder, clubs in it, where the final is played
    let mut info = vec![status];
    if let Some(&t) = c.world.titelverteidiger.get(&cup.name) { info.push(crate::tf!("ui.cup.titelverteidiger", c.world.club(t).name.clone())); }
    info.push(crate::tf!("ui.cup.teilnehmer", cup.teams.len()));
    if let Some(o) = crate::regeln::wert("pokalnamen", "finale").get(&cup.name).and_then(|x| x.as_str()) { info.push(crate::tf!("ui.cup.finalort", crate::inhalt::anzeige(o))); } // roh
    let status = info.join(" · ");
    ui.text(&ui.fit(&status, 15.0, (x + tw - 500.0 - nach_name - 16.0).max(60.0)), nach_name + 16.0, seite_oben() - 14.0, 15.0, lk.text);
    // league phase and knock-out rounds in two tabs (Fabian 23.11.), the matches box always on the right
    // groups or a league phase per region outside Europe (kontinental.rs), one league phase in Europe: 8 through, 24 in the play-offs
    let gruppen = cup.gruppen_tabellen();
    let liga = (1..=3).contains(&cup.kind) || !gruppen.is_empty();
    let mut reiter = if liga { CUP_REITER.load(std::sync::atomic::Ordering::Relaxed) } else { 1 };
    let mut top = seite_oben() + 6.0;
    if liga {
        if let Some(i) = ui.segment_in(Rect::new(x, seite_oben() + 6.0, 360.0, 30.0), &[crate::inhalt::t(if gruppen.is_empty() { "ui.pages.ligaphase" } else { "ui.cup.tabellen" }), crate::inhalt::t("wb.liste.runden")], reiter, lk.akzent_lesbar) { reiter = i; CUP_REITER.store(i, std::sync::atomic::Ordering::Relaxed); }
        top += 40.0;
    }
    // before the bracket (and as its list): the rounds as matchdays in the cup's look, like a league's (Fabian 07.12.)
    let baum = baum_start(cup).is_some();
    let modus = if baum { CUP_BAUM.load(std::sync::atomic::Ordering::Relaxed) } else { 1 };
    if let (1, 1, Some(s)) = (reiter, modus, &lk.seite) {
        if baum {
            if let Some(i) = ui.segment_in(Rect::new(x + tw - 230.0, seite_oben() + 10.0, 220.0, 30.0), &[crate::inhalt::t("ui.cup.baum"), crate::inhalt::t("ui.cup.liste")], modus, lk.akzent_lesbar) { CUP_BAUM.store(i, std::sync::atomic::Ordering::Relaxed); }
        }
        return spieltag_seite(ui, v, c, 1000 + ci, &pokal_runden(cup, if liga { 10 } else { 0 }), s, &lk);
    }
    let kw = (tw * 0.30).max(280.0);
    cup_spiele_kasten(ui, v, c, ci, Rect::new(x + tw - kw, top, kw, hoehe() - top - 16.0), &lk);
    let (rx, rw) = (x, tw - kw - 12.0);
    if reiter == 0 {
        // the detailed league-phase table: played, won, drawn, lost, goals, difference, points, form
        let area = Rect::new(rx, top, rw, hoehe() - top - 16.0);
        ui.card_titled(area, crate::inhalt::t(if gruppen.is_empty() { "ui.pages.ligaphase" } else { "ui.cup.tabellen" }), lk.c1);
        let tab = c.world.cup_table(ci);
        // every row with its place and zone; a group's name in front of its first
        let mut zeilen: Vec<(Option<&str>, usize, Color, &crate::world::Row)> = vec![];
        let farbe = |i: usize, a: usize, b: usize| if i < a { Theme::gut() } else if i < a + b { Theme::achtung() } else { Theme::problem() };
        if gruppen.is_empty() { zeilen.extend(tab.iter().enumerate().map(|(i, r)| (None, i, farbe(i, 8, 16), r))); }
        for (name, clubs, a, b) in &gruppen { zeilen.extend(tab.iter().filter(|r| clubs.contains(&r.club)).enumerate().map(|(i, r)| ((i == 0).then_some(name.as_str()), i, farbe(i, *a, *b), r))); }
        let rh = 26.0;
        let ta = Rect::new(area.x, area.y + 64.0, area.w, area.h - 68.0);
        let spalten = [(crate::inhalt::t("ui.cup.sp"), 0.50), (crate::inhalt::t("ui.cup.s"), 0.57), (crate::inhalt::t("ui.cup.u"), 0.63), (crate::inhalt::t("ui.cup.n"), 0.69), (crate::inhalt::t("ui.cup.tore"), 0.76), (crate::inhalt::t("ui.cup.diff"), 0.84), (crate::inhalt::t("ui.cup.pkt"), 0.91)];
        for (t, f) in spalten { ui.text_center(t, area.x + area.w * f, area.y + 58.0, 12.0, Theme::gedaempft()); }
        let sc = bereich(ui, v, ta);
        let mut kopf = 0.0;
        for (nr, &(name, i, zone, r)) in zeilen.iter().enumerate() {
            if let Some(n) = name { ui.text_semi(n, area.x + 12.0, area.y + 66.0 + nr as f32 * rh + kopf - sc + rh * 0.72, 14.0, lk.akzent_lesbar); kopf += rh; }
            let y = area.y + 66.0 + nr as f32 * rh + kopf - sc;
            let bg = lk.seite.as_ref().map_or(Theme::flaeche(), |s| s.zeile(i, r.club == c.own));
            let tf = crate::ui::on(bg);
            draw_rectangle(area.x + 4.0, y, area.w - 8.0, rh, bg);
            draw_rectangle(area.x + 4.0, y + 2.0, 3.0, rh - 4.0, zone);
            let fs = (rh * 0.66).min(15.0);
            ui.title(&format!("{}", i + 1), area.x + 12.0, y + rh * 0.75, fs, tf);
            let k = c.world.club(r.club);
            seite_wappen(ui, area.x + 44.0, y + rh / 2.0, rh * 0.38, k, bg);
            ui.title(&ui.fit_title(&k.name.to_uppercase(), fs, area.w * 0.44 - 60.0), area.x + 58.0, y + rh * 0.75, fs, tf);
            let werte = [r.p.to_string(), r.w.to_string(), r.d.to_string(), r.l.to_string(), format!("{}:{}", r.gf, r.ga), format!("{:+}", r.gf - r.ga), r.pts.to_string()];
            for (k2, (_, f)) in spalten.iter().enumerate() { ui.text_center(&werte[k2], area.x + area.w * f, y + rh * 0.75, fs, if k2 == 6 { tf } else { alpha(tf, 0.8) }); }
            let form: String = r.form.iter().rev().take(5).collect();
            ui.text_right(&form, area.x + area.w - 10.0, y + rh * 0.75, fs * 0.9, alpha(tf, 0.7));
            let rr = Rect::new(area.x + 4.0, y, area.w - 8.0, rh);
            if ui.hover(rr) { draw_rectangle(rr.x, rr.y, rr.w, rr.h, alpha(tf, 0.06)); }
            if ui.hit(rr) { v.verein_oeffnen(c, r.club, 0); }
        }
        bereich_ende(ta, sc, area.y + 66.0 + tab.len() as f32 * rh + kopf - sc);
        return None;
    }
    let rr = Rect::new(rx, top, rw, hoehe() - top - 16.0);
    let aufnahme = BILD_WUNSCH.swap(false, std::sync::atomic::Ordering::Relaxed);
    let titel = if aufnahme { format!("{} {}", cup.name, date::season_label(c.world.season)) } else { crate::inhalt::t("wb.liste.runden").to_string() };
    ui.card_titled(rr, &titel, lk.c1);
    // the European qualifying rounds (stages 10–13) below the knock-out rounds
    let mut stages: Vec<u8> = cup.spiele().map(|f| f.stage).filter(|s| *s >= 20 || (liga && *s >= crate::cups::Q_STUFE)).collect();
    stages.sort();
    stages.dedup();
    stages.reverse();
    let mut y = rr.y + 54.0;
    if stages.is_empty() { ui.text(crate::inhalt::t("ui.pages.die_k_o_runden_folgen"), rr.x + 14.0, y, 15.0, Theme::text2()); }
    // from the last 16 on: a bracket, one half left, the other right, the final in the middle (Fabian 22.11.)
    if baum_start(cup).is_some() {
        let mut modus = CUP_BAUM.load(std::sync::atomic::Ordering::Relaxed);
        if !aufnahme {
            if let Some(i) = ui.segment_in(Rect::new(rr.x + rr.w - 230.0, rr.y + 8.0, 220.0, 28.0), &[crate::inhalt::t("ui.cup.baum"), crate::inhalt::t("ui.cup.liste")], modus, lk.akzent_lesbar) { modus = i; CUP_BAUM.store(i, std::sync::atomic::Ordering::Relaxed); }
            if modus == 0 && ui.button(Rect::new(rr.x + rr.w - 420.0, rr.y + 8.0, 180.0, 28.0), crate::inhalt::t("ui.cup.bild_speichern"), false) { BILD_WUNSCH.store(true, std::sync::atomic::Ordering::Relaxed); }
        }
        if modus == 0 && turnierbaum(ui, v, c, ci, Rect::new(rr.x + 8.0, rr.y + 44.0, rr.w - 16.0, rr.h - 52.0), &lk) {
            if aufnahme {
                let name: String = format!("{}_{}", cup.name, date::season_label(c.world.season)).chars().map(|z| if z.is_alphanumeric() { z } else { '_' }).collect();
                if let Ok(mut b) = BILD_BEREIT.lock() { *b = Some((rr, crate::fl27::datenordner().join(crate::id("turnierbaum")).join(format!("{name}.png")))); }
            }
            return None;
        }
    }
    let ra = innen(rr);
    let sr = bereich(ui, v, ra);
    y -= sr;
    for st in stages {
        let n = cup.spiele().filter(|f| f.stage == st).map(|f| (f.f.h.min(f.f.a), f.f.h.max(f.f.a))).collect::<std::collections::HashSet<_>>().len();
        ui.text_semi(&crate::cups::runden_name(cup, st, n), rr.x + 14.0, y, 15.0, Theme::akzent());
        y += 22.0;
        for f in cup.spiele().filter(|f| f.stage == st) {
            if y < ra.y - 20.0 || y > ra.y + ra.h + 20.0 { y += 20.0; continue; } // hidden rows cost nothing (FA Cup: 370 ties)
            let res = if f.f.hg < 0 { date::short(c.world.season, f.f.day) } else { format!("{}:{}{}{}", f.f.hg, f.f.ag, if f.et { crate::inhalt::t("ui.pages.kurz_nv") } else { "" }, f.pens.map(|p| crate::tf!("ui.pages.kurz_ie", crate::cups::pens_score(p))).unwrap_or_default()) };
            let t = format!("{} – {}", c.world.club(f.f.h).short, c.world.club(f.f.a).short);
            let mine = f.f.h == c.own || f.f.a == c.own;
            ui.verein(&t, rr.x + 14.0, y, 15.0, rr.w - 28.0, if mine { Theme::gold_text() } else { Theme::text() }, false, 0.0);
            ui.text_right(&res, rr.x + rr.w - 14.0, y, 15.0, Theme::text2());
            y += 20.0;
        }
        y += 8.0;
    }
    bereich_ende(ra, sr, y);
    None
}

/// One tie of a knock-out round: the two clubs (None = not decided yet), the score text and the winner.
#[derive(Clone)]
struct Paarung { a: Option<usize>, b: Option<usize>, text: String, sieger: Option<usize> }

/// The bracket of a cup from the first round with at most eight ties: the rounds as columns from both sides towards
/// the final in the middle; ties of a round sit next to the tie of the next round their winners met in, rounds not
/// drawn yet as empty boxes. False when no round is small enough yet (then the list is shown).
/// The knock-out stages in order and the index of the bracket's first round, None while no round fits.
pub(super) fn baum_start(cup: &crate::cups::Cup) -> Option<(Vec<u8>, usize)> {
    let mut stages: Vec<u8> = cup.spiele().map(|f| f.stage).filter(|s| *s >= 20 && !cup.vor_gruppen(*s)).collect();
    stages.sort();
    stages.dedup();
    let zahl: Vec<usize> = stages.iter().map(|&st| cup.spiele().filter(|f| f.stage == st).map(|f| (f.f.h.min(f.f.a), f.f.h.max(f.f.a))).collect::<std::collections::HashSet<_>>().len()).collect();
    // the bracket starts at a round of 2, 4 or 8 ties after which every round halves (23.11.: a preliminary round
    // with byes, e.g. 2 ties among 18 clubs, was taken as the semi-finals and the next round shown as the final), and
    // no club comes in later
    let erste = (0..stages.len()).find(|&i| {
        let n = zahl[i];
        n > 0 && n <= 8 && n.is_power_of_two() && !cup.kommen_noch(stages[i]) && zahl[i + 1..].iter().enumerate().all(|(k, &m)| m == n >> (k + 1))
    })?;
    Some((stages, erste))
}

fn turnierbaum(ui: &mut Ui, v: &mut View, c: &Career, ci: usize, r: Rect, lk: &Look) -> bool {
    let cup = &c.world.cups[ci];
    let Some((stages, erste)) = baum_start(cup) else { return false };
    let paare = |st: u8| -> Vec<Paarung> {
        let mut v: Vec<Paarung> = vec![];
        for f in cup.spiele().filter(|f| f.stage == st) {
            let (h, a) = (f.f.h, f.f.a);
            if v.iter().any(|p| (p.a == Some(h) && p.b == Some(a)) || (p.a == Some(a) && p.b == Some(h))) { continue; }
            let legs: Vec<&crate::cups::CupFx> = cup.spiele().filter(|x| x.stage == st && ((x.f.h == h && x.f.a == a) || (x.f.h == a && x.f.a == h))).collect();
            let gespielt = legs.iter().all(|x| x.f.hg >= 0);
            let text = if !gespielt { legs.iter().find(|x| x.f.hg < 0).map(|x| date::short(c.world.season, x.f.day)).unwrap_or_default() } else {
                let (mut ta, mut tb) = (0i32, 0i32);
                for x in &legs { if x.f.h == h { ta += x.f.hg as i32; tb += x.f.ag as i32; } else { ta += x.f.ag as i32; tb += x.f.hg as i32; } }
                let pens = legs.iter().find_map(|x| x.pens).map(|p| crate::tf!("ui.pages.kurz_ie", crate::cups::pens_score(p)).trim().to_string()).unwrap_or_default();
                format!("{ta}:{tb}{}", if pens.is_empty() { String::new() } else { format!(" {pens}") })
            };
            let sieger = if gespielt { Some(c.world.winner_of(ci, st, h, a)) } else { None };
            v.push(Paarung { a: Some(h), b: Some(a), text, sieger });
        }
        v
    };
    let n0 = paare(stages[erste]).len().next_power_of_two();
    let runden = (n0 as f32).log2() as usize + 1;
    let mut baum: Vec<Vec<Paarung>> = (0..runden).map(|k| stages.get(erste + k).map(|&st| paare(st)).unwrap_or_default()).collect();
    // empty boxes for rounds still to come, then order every round after the next one (backwards from the final)
    for k in 0..runden { let soll = n0 >> k; while baum[k].len() < soll { baum[k].push(Paarung { a: None, b: None, text: String::new(), sieger: None }); } }
    for k in (0..runden - 1).rev() {
        let mut neu: Vec<Paarung> = vec![];
        let mut rest = baum[k].clone();
        for p in &baum[k + 1] {
            for t in [p.a, p.b] {
                let pos = t.and_then(|t| rest.iter().position(|x| x.sieger == Some(t) || x.a == Some(t) || x.b == Some(t)));
                if let Some(i) = pos { neu.push(rest.remove(i)); } else if !rest.is_empty() { neu.push(rest.remove(0)); }
            }
        }
        neu.extend(rest);
        baum[k] = neu;
    }
    // columns: rounds 0..runden-2 on the left (first half of each), the final in the middle, the right half mirrored
    let spalten = 2 * (runden - 1) + 1;
    let sw = r.w / spalten as f32;
    let bw = (sw - 10.0).min(150.0);
    let bh = 40.0;
    let mitte_y = |k: usize, i: usize, n: usize| -> f32 { let h = r.h - 30.0; r.y + 24.0 + h * (i as f32 + 0.5) / n as f32 };
    let mut kasten = |ui: &mut Ui, x: f32, y: f32, p: &Paarung, finale: bool| {
        let br = Rect::new(x - bw / 2.0, y - bh / 2.0, bw, bh);
        rrect(br.x, br.y, br.w, br.h, 6.0, if finale { alpha(lk.c1, 0.9) } else { Theme::erhoehung() });
        if p.a == Some(c.own) || p.b == Some(c.own) { rrect_line(br.x, br.y, br.w, br.h, 6.0, Theme::gold()); } else if finale { rrect_line(br.x, br.y, br.w, br.h, 6.0, lk.akzent); }
        let farbe = if finale { lk.text } else { Theme::text() };
        for (j, t) in [p.a, p.b].iter().enumerate() {
            let yy = br.y + 14.0 + j as f32 * 18.0;
            match t {
                Some(k) => {
                    let cl = c.world.club(*k);
                    ui.club_crest(br.x + 11.0, yy - 4.0, 7.0, cl.id, hex(cl.c1), &cl.short);
                    let raus = p.sieger.is_some() && p.sieger != Some(*k);
                    let col = if *k == c.own { Theme::gold() } else if raus { alpha(farbe, 0.45) } else { farbe };
                    ui.verein(&cl.short, br.x + 22.0, yy, 13.0, bw - 30.0, col, false, 0.0);
                    if ui.hit(Rect::new(br.x, br.y + 2.0 + j as f32 * 18.0, br.w, 18.0)) { v.verein_oeffnen(c, *k, 0); }
                }
                None => { ui.text("–", br.x + 22.0, yy, 13.0, alpha(farbe, 0.4)); }
            }
        }
        if !p.text.is_empty() { ui.text_right(&ui.fit(&p.text, 11.0, bw * 0.5), br.x + br.w - 6.0, br.y + 22.0, 11.0, if finale { lk.text2 } else { Theme::text2() }); }
    };
    let linie = alpha(Theme::text2(), 0.45);
    for k in 0..runden {
        let n = baum[k].len();
        if k == runden - 1 {
            let x = r.x + sw * (runden - 1) as f32 + sw / 2.0;
            ui.text_center(&crate::cups::stage_name(34, cup.kind), x, r.y + 12.0, 13.0, lk.akzent_lesbar);
            if let Some(w) = baum[k][0].sieger { let cl = c.world.club(w); ui.club_crest(x, r.y + r.h / 2.0 - 70.0, 26.0, cl.id, hex(cl.c1), &cl.short); ui.text_center(&crate::tf!("ui.pages.sieger", cl.name), x, r.y + r.h / 2.0 - 34.0, 13.0, Theme::gold_text()); }
            kasten(ui, x, (r.y + 24.0 + r.y + r.h - 6.0) / 2.0, &baum[k][0], true);
            continue;
        }
        let haelfte = n / 2;
        // a round not drawn yet is named by its size (07.12.: the semi-final columns had no heading): 34 final, 33 semi, ...
        let name = crate::cups::runden_name(cup, stages.get(erste + k).copied().unwrap_or(34 - n.trailing_zeros() as u8), n);
        for seite in 0..2 {
            let spalte = if seite == 0 { k } else { spalten - 1 - k };
            let x = r.x + sw * spalte as f32 + sw / 2.0;
            ui.text_center(&ui.fit(&name, 12.0, sw), x, r.y + 12.0, 12.0, Theme::gedaempft());
            for i in 0..haelfte {
                let p = &baum[k][seite * haelfte + i];
                let y = mitte_y(k, i, haelfte);
                // connector towards the next round
                let nx = if seite == 0 { x + sw / 2.0 } else { x - sw / 2.0 };
                let kante = if seite == 0 { x + bw / 2.0 } else { x - bw / 2.0 };
                // the own club's way through the rounds in gold (Discord 06.12.)
                let (lf, ld) = if p.sieger.is_some() && p.sieger == Some(c.own) { (Theme::gold(), 3.0) } else { (linie, 1.5) };
                draw_line(kante, y, nx, y, ld, lf);
                let ny = if k + 2 == runden { (r.y + 24.0 + r.y + r.h - 6.0) / 2.0 } else { mitte_y(k + 1, i / 2, (haelfte / 2).max(1)) };
                draw_line(nx, y, nx, ny, ld, lf);
                kasten(ui, x, y, p, false);
            }
        }
    }
    true
}

/// A cup's rounds in playing order, the two legs of a tie as two rounds.
/// `ab`: the first stage taken (10: a European cup's knock-out rounds without the league phase).
pub(super) fn pokal_runden(cup: &crate::cups::Cup, ab: u8) -> Vec<(String, Vec<Fixture>)> {
    let mut k: Vec<(u8, u8)> = cup.spiele().filter(|x| x.stage >= ab).map(|x| (x.stage, x.leg)).collect();
    k.sort_unstable();
    k.dedup();
    // preliminary rounds before the groups (kontinental.rs): in the order they are played
    if cup.plan().is_some() { k.sort_by_key(|&(st, leg)| (!cup.vor_wechsel(st), cup.spiele().filter(|x| x.stage == st && x.leg == leg).map(|x| x.f.day).min())); }
    k.into_iter().map(|(st, leg)| {
        let mut f: Vec<Fixture> = cup.spiele().filter(|x| x.stage == st && x.leg == leg).map(|x| x.f).collect();
        f.sort_by_key(|f| (f.day, f.zeit));
        let mut name = crate::cups::runden_name(cup, st, f.len());
        if leg > 0 && st >= 10 { name = format!("{name} · {}", crate::inhalt::t(if leg == 1 { "ui.vk.hinspiel" } else { "ui.vk.rueckspiel" })); } // roh
        (name, f)
    }).collect()
}
thread_local! { static SPIELTAG: std::cell::Cell<Option<(usize, usize)>> = const { std::cell::Cell::new(None) }; }
/// A league's fixtures in its own colours: one matchday with a switcher, the matches by day, the score in two boxes
/// (bilanz look) or one (kugeln look); opens at the running matchday.
fn spieltag_seite(ui: &mut Ui, v: &mut View, c: &Career, l: usize, runden: &[(String, Vec<Fixture>)], s: &Seite, lk: &Look) -> Option<Fixture> {
    let x = x0() + 4.0;
    let tw = cbreite();
    if runden.is_empty() { ui.text(crate::inhalt::t("ui.spielplan.leer"), x + 16.0, seite_oben() + 60.0, 15.0, Theme::text2()); return None; }
    let wo = if l >= 1000 { Wo::Pokal(l - 1000) } else { Wo::Liga(l) };
    let mut klick = None;
    // sandbox: room for the button on the right of each row
    let knopf_b = if c.feature("sandbox") { 150.0 } else { 0.0 }; // roh
    let laufend = runden.iter().position(|r| r.1.iter().any(|f| f.hg < 0 && f.day >= c.world.day)).unwrap_or(runden.len() - 1);
    let n = SPIELTAG.with(|x| x.get()).filter(|x| x.0 == l).map_or(laufend, |x| x.1).min(runden.len() - 1);
    let mut wahl = None;
    let mx = x + tw / 2.0;
    if n > 0 && ui.button(Rect::new(mx - 190.0, seite_oben() + 10.0, 44.0, 34.0), "<", false) { wahl = Some(n - 1); }
    if n + 1 < runden.len() && ui.button(Rect::new(mx + 146.0, seite_oben() + 10.0, 44.0, 34.0), ">", false) { wahl = Some(n + 1); }
    let titel = ui.fit_title(&runden[n].0, 26.0, 280.0);
    ui.title(&titel, mx - ui.measure_title(&titel, 26.0) / 2.0, seite_oben() + 30.0, 26.0, Theme::text());
    let (von, bis) = (runden[n].1.iter().map(|f| f.day).min().unwrap_or(0), runden[n].1.iter().map(|f| f.day).max().unwrap_or(0));
    let datum = if von == bis { date::short(c.world.season, von) } else { format!("{} – {}", date::short(c.world.season, von), date::short(c.world.season, bis)) };
    ui.text_center(&datum, mx, seite_oben() + 48.0, 13.0, Theme::text2());
    let area = Rect::new(x, seite_oben() + 58.0, tw, hoehe() - seite_oben() - 74.0);
    ui.card(area);
    let innen = Rect::new(area.x, area.y + 4.0, area.w, area.h - 8.0);
    let sc = bereich(ui, v, innen);
    let mut y = area.y + 12.0 - sc;
    let mut tag = None;
    let mut nr = 0;
    for f in &runden[n].1 {
        if tag != Some(f.day) { nr = 0; }
        if tag != Some(f.day) {
            tag = Some(f.day);
            ui.title(&date::long(c.world.season, f.day), area.x + 18.0, y + 22.0, 18.0, if s.kugeln { Theme::text() } else { lk.akzent_lesbar });
            y += 32.0;
        }
        let r = Rect::new(area.x + 12.0, y, area.w - 28.0, 44.0);
        if y < area.y - 60.0 || y > area.y + area.h { nr += 1; y += 46.0; continue; } // hidden rows cost nothing (FA Cup: 370 ties)
        let bg = s.zeile(nr, f.h == c.own || f.a == c.own);
        let tf = crate::ui::on(bg);
        nr += 1;
        draw_rectangle(r.x, r.y, r.w, r.h + 2.0, bg);
        let (h, a) = (c.world.club(f.h), c.world.club(f.a));
        let ty = r.y + 27.0;
        if !s.kugeln || f.hg >= 0 { ui.text(&crate::ligaregeln::zeit_text(f.zeit), r.x + 14.0, ty, 13.0, alpha(tf, 0.75)); }
        let nw = area.w / 2.0 - 180.0 - knopf_b;
        let hn = ui.fit_title(&h.name.to_uppercase(), 18.0, nw);
        ui.title(&hn, mx - 84.0 - ui.measure_title(&hn, 18.0), ty, 18.0, tf);
        seite_wappen(ui, mx - 62.0, r.y + 21.0, 14.0, h, bg);
        seite_wappen(ui, mx + 62.0, r.y + 21.0, 14.0, a, bg);
        ui.title(&ui.fit_title(&a.name.to_uppercase(), 18.0, nw), mx + 84.0, ty, 18.0, tf);
        let tor = |t: i8| if f.hg >= 0 { t.to_string() } else { "–".into() };
        if s.kugeln {
            rrect(mx - 30.0, r.y + 7.0, 60.0, 28.0, 4.0, Theme::grund());
            ui.text_center(&if f.hg >= 0 { format!("{} - {}", f.hg, f.ag) } else { crate::ligaregeln::zeit_text(f.zeit) }, mx, ty, 16.0, if f.hg >= 0 { Theme::text() } else { Theme::text2() }); // roh
        } else {
            for (k, (t, kz)) in [(tor(f.hg), &h.short), (tor(f.ag), &a.short)].iter().enumerate() {
                let b = Rect::new(mx - 41.0 + k as f32 * 42.0, r.y + 2.0, 40.0, 38.0);
                draw_rectangle(b.x, b.y, b.w, b.h, Theme::grund());
                ui.text_center(&ui.fit(kz, 10.0, 38.0), b.x + 20.0, b.y + 12.0, 10.0, Theme::text2());
                ui.title(t, b.x + 20.0 - ui.measure_title(t, 22.0) / 2.0, b.y + 33.0, 22.0, Theme::text());
            }
        }
        if super::sandbox::knopf(ui, v, c, wo, f, Rect::new(r.x + r.w - knopf_b, r.y + 6.0, knopf_b - 8.0, 30.0)) { klick = Some(*f); }
        verein_klick(ui, v, c, f, Rect::new(r.x, r.y, r.w - knopf_b, r.h), mx);
        y += 46.0;
    }
    bereich_ende(innen, sc, y);
    if let Some(k) = wahl { SPIELTAG.with(|x| x.set(Some((l, k)))); }
    klick
}

/// A click on a fixture's row `r`: left of `mx` opens the home club, right of it the away club.
fn verein_klick(ui: &mut Ui, v: &mut View, c: &Career, f: &Fixture, r: Rect, mx: f32) {
    for (k, h) in [(f.h, Rect::new(r.x, r.y, mx - r.x, r.h)), (f.a, Rect::new(mx, r.y, r.x + r.w - mx, r.h))] {
        if k >= crate::pokalregeln::AMA { continue; }
        if ui.hover(h) { draw_rectangle(h.x, h.y, h.w, h.h, alpha(Theme::text(), 0.06)); }
        if ui.hit(h) { v.verein_oeffnen(c, k, 0); }
    }
}

/// Competitions › Fixtures (Fabian 24.11.): the whole schedule of the chosen competition by matchday (by day for a
/// cup), played results and the dates still to come; ours marked; the list opens at the next round.
pub(super) fn spielplan(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let gruppen = wettbewerb_gruppen(c);
    let l = v.table_league.unwrap_or(c.liga_vorgabe());
    let x = x0() + 4.0;
    let tw = cbreite();
    let mut felder = wettbewerb_felder(c, &gruppen, l, Rect::new(x + tw - 480.0, seite_oben() - 40.0, 470.0, 36.0));
    let n = felder.len();
    felder.extend(super::sandbox::felder(v, c));
    match auswahl_vorher(ui, v, &felder) {
        Some((f, i)) if f < n => { v.table_league = Some(wahl_umsetzen(&gruppen, l, f, i)); v.league_scroll = 0; v.scrolls.clear(); }
        Some((f, i)) => super::sandbox::feld_gewaehlt(c, f - n, i),
        None => {}
    }
    let l = v.table_league.unwrap_or(c.liga_vorgabe());
    let wo = if l >= 1000 && l - 1000 < c.world.cups.len() { Wo::Pokal(l - 1000) } else { Wo::Liga(l.min(c.world.leagues.len() - 1)) };
    let (name, fx): (String, Vec<Fixture>) = match wo {
        Wo::Liga(k) => (c.world.leagues[k].anzeige(), c.world.leagues[k].fixtures.clone()),
        Wo::Pokal(k) => (c.world.cups[k].name.clone(), c.world.cups[k].fx.iter().map(|y| y.f.clone()).collect()),
    };
    let mut lk = wo_look(c, wo);
    seite_an(&mut lk);
    let _ = wettbewerb_banner(ui, Rect::new(x, seite_oben() - 44.0, tw, 46.0), &lk, c.comp_cid(wo), &name);
    if let Some(s) = &lk.seite {
        // a league by matchdays; a cup by its rounds, two legs apart
        let runden: Vec<(String, Vec<Fixture>)> = match wo {
            Wo::Liga(_) => spieltage(&fx).into_iter().enumerate().map(|(n, r)| (crate::tf!("ui.spielplan.spieltag", n + 1), r)).collect(),
            Wo::Pokal(k) => pokal_runden(&c.world.cups[k], 0),
        };
        if let Some(f) = spieltag_seite(ui, v, c, l, &runden, s, &lk) { super::sandbox::klick(v, c, wo, f); }
        super::sandbox::leiste(ui, v, c);
        auswahl_zeichnen(ui, v, &felder);
        return;
    }
    // the days with matches, each a block: a heading and its matches
    let mut tage: Vec<u32> = fx.iter().map(|f| f.day).collect();
    tage.sort_unstable();
    tage.dedup();
    let area = Rect::new(x, seite_oben() + 6.0, tw, hoehe() - seite_oben() - 22.0);
    ui.card(area);
    if tage.is_empty() { ui.text(crate::inhalt::t("ui.spielplan.leer"), area.x + 16.0, area.y + 40.0, 15.0, Theme::text2()); auswahl_zeichnen(ui, v, &felder); return; }
    // rows: a heading per day, then its matches; the list starts at the next day with an open match
    let mut zeilen: Vec<(Option<u32>, Option<Fixture>)> = vec![];
    for (k, &d) in tage.iter().enumerate() {
        zeilen.push((Some(k as u32 + 1), None));
        for f in fx.iter().filter(|f| f.day == d) { zeilen.push((None, Some(f.clone()))); }
    }
    let rh = 28.0;
    let vis = ((area.h - 16.0) / rh) as usize;
    let key = (area.x as i32, area.y as i32);
    if !v.scrolls.contains_key(&key) {
        let naechster = zeilen.iter().position(|z| z.1.as_ref().is_some_and(|f| f.hg < 0)).unwrap_or(0).saturating_sub(1);
        v.scrolls.insert(key, naechster.min(zeilen.len().saturating_sub(vis)) as f32);
    }
    let start = scroll_rows(ui, v, area, zeilen.len(), vis);
    let mut y = area.y + 24.0;
    let mut klick = None;
    let knopf_b = if c.feature("sandbox") { 150.0 } else { 0.0 }; // roh
    for (runde, f) in zeilen.iter().skip(start).take(vis) {
        if let Some(n) = runde {
            let d = tage[*n as usize - 1];
            ui.text_semi(&format!("{} · {}", crate::tf!("ui.spielplan.runde", n), date::long(c.world.season, d)), area.x + 16.0, y, 15.0, lk.akzent_lesbar);
        } else if let Some(f) = f {
            let eigen = f.h == c.own || f.a == c.own;
            if eigen { rrect(area.x + 8.0, y - 19.0, area.w - 16.0, rh - 2.0, 5.0, alpha(Theme::akzent(), 0.16)); }
            let mx = area.x + area.w / 2.0;
            let (hc, ac) = (c.world.club(f.h), c.world.club(f.a));
            ui.verein(&hc.name, mx - 46.0, y, 15.0, area.w / 2.0 - 90.0, Theme::text(), false, 1.0);
            ui.club_crest(mx - 30.0, y - 5.0, 9.0, hc.id, hex(hc.c1), &hc.short);
            let erg = if f.hg >= 0 { format!("{}:{}", f.hg, f.ag) } else { "–:–".into() };
            ui.text_center(&erg, mx, y, 15.0, if f.hg >= 0 { Theme::text() } else { Theme::gedaempft() });
            ui.club_crest(mx + 30.0, y - 5.0, 9.0, ac.id, hex(ac.c1), &ac.short);
            ui.verein(&ac.name, mx + 46.0, y, 15.0, area.w / 2.0 - 90.0 - knopf_b, Theme::text(), false, 0.0);
            if super::sandbox::knopf(ui, v, c, wo, f, Rect::new(area.x + area.w - knopf_b - 8.0, y - 20.0, knopf_b - 8.0, rh - 4.0)) { klick = Some(*f); }
            verein_klick(ui, v, c, f, Rect::new(area.x + 8.0, y - 19.0, area.w - 24.0 - knopf_b, rh - 2.0), mx);
        }
        y += rh;
    }
    if let Some(f) = klick { super::sandbox::klick(v, c, wo, f); }
    super::sandbox::leiste(ui, v, c);
    auswahl_zeichnen(ui, v, &felder);
}

thread_local! { static VSTAT: std::cell::Cell<(usize, bool)> = const { std::cell::Cell::new((5, false)) }; }
/// Club statistics of a competition (Fabian 24.11.: xG and co for clubs too): every club with detailed matches, its
/// goals and xG for and against, shots, possession, big chances and pass accuracy; a click on a heading sorts.
pub(super) fn vereinsstatistik(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::statistik::{get, AUFS_TOR, PAESSE, PAESSE_OK, SCHUESSE, TACKL_OK, TORE, EIGENTORE, XG};
    let gruppen = wettbewerb_gruppen(c);
    let l = v.table_league.unwrap_or(c.liga_vorgabe());
    let x = x0() + 4.0;
    let tw = cbreite();
    let felder = wettbewerb_felder(c, &gruppen, l, Rect::new(x + tw - 480.0, seite_oben() - 40.0, 470.0, 36.0));
    if let Some((f, i)) = auswahl_vorher(ui, v, &felder) { v.table_league = Some(wahl_umsetzen(&gruppen, l, f, i)); v.scrolls.clear(); }
    let l = v.table_league.unwrap_or(c.liga_vorgabe());
    let wo = if l >= 1000 && l - 1000 < c.world.cups.len() { Wo::Pokal(l - 1000) } else { Wo::Liga(l.min(c.world.leagues.len() - 1)) };
    let name = match wo { Wo::Liga(k) => c.world.leagues[k].anzeige(), Wo::Pokal(k) => c.world.cups[k].name.clone() };
    let mut lk = wo_look(c, wo);
    seite_an(&mut lk);
    let lx = wettbewerb_banner(ui, Rect::new(x, seite_oben() - 44.0, tw, 46.0), &lk, c.comp_cid(wo), &name);
    // this season or the one before
    let (sortiert, vor) = VSTAT.with(|s| s.get());
    let quelle = if vor { &c.world.vstat_vor } else { &c.world.vstat };
    let titel = [crate::inhalt::t("ui.saison.diese_saison"), crate::inhalt::t("ui.stat.vorsaison")];
    let sx = (lx + ui.measure_title(&name, 26.0) + 24.0).min(x + tw - 780.0);
    if let Some(i) = ui.segment(Rect::new(sx, seite_oben() - 38.0, 270.0, 32.0), &titel, vor as usize) { VSTAT.with(|s| s.set((sortiert, i == 1))); }
    let area = Rect::new(x, seite_oben() + 6.0, tw, hoehe() - seite_oben() - 22.0);
    ui.card(area);
    let mut rows: Vec<&crate::world::VereinStat> = quelle.iter().filter(|s| s.l as usize == l && s.spiele > 0).collect();
    if rows.is_empty() { ui.text(crate::inhalt::t("ui.vstat.leer"), area.x + 16.0, area.y + 40.0, 15.0, Theme::text2()); auswahl_zeichnen(ui, v, &felder); return; }
    // the columns: heading, value, decimals, higher is better
    let xg = |s: &crate::statistik::Stat| get(s, XG) as f32 / 1000.0;
    let quote = |s: &crate::statistik::Stat| if get(s, PAESSE) > 0 { get(s, PAESSE_OK) as f32 / get(s, PAESSE) as f32 * 100.0 } else { 0.0 };
    type Spalte<'a> = (&'a str, Box<dyn Fn(&crate::world::VereinStat) -> f32 + 'a>, usize, bool);
    let spalten: Vec<Spalte> = vec![
        ("ui.vstat.sp", Box::new(|s| s.spiele as f32), 0, true),
        ("ui.vstat.tore", Box::new(|s| (get(&s.eigen, TORE) + get(&s.gegen, EIGENTORE)) as f32), 0, true),
        ("ui.vstat.xg", Box::new(move |s| xg(&s.eigen)), 1, true),
        ("ui.vstat.gegentore", Box::new(|s| (get(&s.gegen, TORE) + get(&s.eigen, EIGENTORE)) as f32), 0, false),
        ("ui.vstat.xga", Box::new(move |s| xg(&s.gegen)), 1, false),
        ("ui.vstat.xgd", Box::new(move |s| xg(&s.eigen) - xg(&s.gegen)), 1, true),
        ("ui.vstat.schuesse", Box::new(|s| get(&s.eigen, SCHUESSE) as f32), 0, true),
        ("ui.vstat.aufs_tor", Box::new(|s| get(&s.eigen, AUFS_TOR) as f32), 0, true),
        ("ui.vstat.schuesse_gegen", Box::new(|s| get(&s.gegen, SCHUESSE) as f32), 0, false),
        ("ui.vstat.gross", Box::new(|s| s.gross as f32), 0, true),
        ("ui.vstat.gross_gegen", Box::new(|s| s.gross_gegen as f32), 0, false),
        ("ui.vstat.besitz", Box::new(|s| s.besitz as f32 / s.spiele.max(1) as f32), 0, true),
        ("ui.vstat.passquote", Box::new(move |s| quote(&s.eigen)), 0, true),
        ("ui.vstat.tacklings", Box::new(|s| get(&s.eigen, TACKL_OK) as f32), 0, true),
    ];
    let sortiert = sortiert.min(spalten.len() - 1);
    let (f, hoch) = (&spalten[sortiert].1, spalten[sortiert].3);
    rows.sort_by(|a, b| { let (x, y) = (f(a), f(b)); if hoch { y.partial_cmp(&x) } else { x.partial_cmp(&y) }.unwrap_or(std::cmp::Ordering::Equal) });
    let name_w = 300.0;
    let cw = (area.w - name_w - 40.0) / spalten.len() as f32;
    let kopf_y = area.y + 38.0;
    for (k, (key, _, _, _)) in spalten.iter().enumerate() {
        let r = Rect::new(area.x + 16.0 + name_w + k as f32 * cw, kopf_y - 18.0, cw, 24.0);
        let an = k == sortiert;
        if ui.hit(r) { VSTAT.with(|s| s.set((k, vor))); }
        ui.text_right(crate::inhalt::t(key), r.x + cw - 6.0, kopf_y, 13.0, if an { lk.akzent_lesbar } else { Theme::text2() });
    }
    ui.text(crate::inhalt::t("ui.vstat.fl27"), area.x + 16.0, kopf_y - 17.0, 13.0, Theme::gedaempft());
    ui.text(crate::inhalt::t("ui.vstat.hinweis"), area.x + 16.0, kopf_y, 13.0, Theme::gedaempft());
    let rh = 30.0;
    let liste = Rect::new(area.x, kopf_y + 12.0, area.w, area.h - (kopf_y + 12.0 - area.y));
    let vis = ((liste.h - 8.0) / rh) as usize;
    let start = scroll_rows(ui, v, liste, rows.len(), vis);
    let mut y = liste.y + 20.0;
    for (n, s) in rows.iter().enumerate().skip(start).take(vis) {
        let k = &c.world.clubs[s.club];
        let (t1, t2) = ui.zeile(Rect::new(area.x + 1.0, y - 20.0, area.w - 2.0, rh), n, s.club == c.own);
        ui.text_right(&format!("{}", n + 1), area.x + 40.0, y, 14.0, t2);
        ui.club_crest(area.x + 60.0, y - 5.0, 9.0, k.id, hex(k.c1), &k.short);
        ui.verein(&k.name, area.x + 78.0, y, 15.0, name_w - 80.0, t1, false, 0.0);
        for (j, (_, f, nk, _)) in spalten.iter().enumerate() {
            let w = f(s);
            let t = if *nk == 0 { format!("{w:.0}") } else if j == 5 && w > 0.0 { format!("+{w:.1}") } else { format!("{w:.1}") };
            ui.text_right(&t, area.x + 16.0 + name_w + (j + 1) as f32 * cw - 6.0, y, 15.0, if j == sortiert { t1 } else { t2 });
        }
        y += rh;
    }
    auswahl_zeichnen(ui, v, &felder);
}
