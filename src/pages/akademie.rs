use super::*;

pub(super) fn akademie(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // Akademie-Konzept: overview, U19, U17, mentors; with a real second team its tab comes last (farm.rs)
    let zweite = c.zweite_mannschaft().is_some();
    // without a youth league (lower tiers) all youngsters are one group
    let amateure = c.amateurjugend();
    let mut reiter = vec![(0, crate::inhalt::t("reiter.uebersicht"))];
    if amateure { reiter.push((1, crate::inhalt::t("ui.jugend.amateure"))); } else { reiter.extend([(1, crate::inhalt::t("ui.wort.gross_u19")), (2, crate::inhalt::t("ui.wort.gross_u17"))]); }
    reiter.push((3, crate::inhalt::t("ui.jugend.reiter.mentoren")));
    if zweite { reiter.push((4, crate::inhalt::t("ui.game.zweite_mannschaft"))); }
    tabs(ui, v, &reiter.iter().map(|r| r.1).collect::<Vec<_>>());
    let wahl = reiter.get(v.tab).map_or(0, |r| r.0);
    match wahl { 0 => { akademie_uebersicht(ui, v, c); return; } 3 => { mentoren_seite(ui, v, c); return; } 4 => { zweite_mannschaft_tab(ui, v, c); return; } _ => {} }
    let k = if wahl == 1 { 1 } else { 0 };
    let mut sq = c.youth_squad(if k == 1 { 19 } else { 17 });
    if amateure { sq.extend(c.youth_squad(17)); c.nach_staerke(&mut sq); }
    let lw = cbreite() * 0.58;
    let area = Rect::new(x0() + 4.0, seite_oben(), lw, hoehe() - seite_oben() - 16.0);
    ui.card_titled(area, &crate::tf!("ui.pages.spieler", c.club().name, if amateure { crate::inhalt::t("ui.jugend.amateure") } else if k == 1 { crate::inhalt::t("ui.wort.gross_u19") } else { crate::inhalt::t("ui.wort.gross_u17") }, sq.len()), Theme::akzent());
    let vis = ((area.h - 38.0) / 46.0) as usize;
    let start = scroll_rows(ui, v, area, sq.len(), vis);
    for (j, &p) in sq.iter().skip(start).take(vis).enumerate() {
        let pl = c.world.players[p].clone();
        let r = Rect::new(area.x, area.y + 37.0 + j as f32 * 46.0, area.w - 14.0, 46.0);
        zeilen_grund(ui, r, &pl.pos, false);
        ui.player_photo(r.x + 28.0, r.y + 23.0, 18.0, pl.id, &pl.name);
        ui.pos_tag(r.x + 52.0, r.y + 23.0, pos_de(&pl.pos));
        // a leap or a standstill below the name, the reason in the profile
        let kurve = c.kurve_text(p).or_else(|| c.trainee_text(p));
        let ny = r.y + if kurve.is_some() { 22.0 } else { 29.0 };
        ui.text_passend(&pl.name, r.x + 98.0, ny, 17.0, 160.0, 1, Theme::text());
        name_link(ui, v, p, &ui.fit(&pl.name, 17.0, 160.0), r.x + 98.0, ny, 17.0);
        if let Some(t) = &kurve { ui.text_passend(t, r.x + 98.0, r.y + 38.0, 12.0, 160.0, 1, if pl.ent.nw.kurve == 1 { Theme::gut() } else { lesbar(Theme::achtung(), Theme::grund(), 3.0) }); }
        ui.text(&crate::tf!("ui.wort.alter_kurz", pl.age), r.x + 266.0, r.y + 29.0, 16.0, Theme::text2());
        staerke_schmal(ui, c, p, r.x + 326.0, r.y + 23.0, 34.0);
        // never below his base: at the game's lower limit that can lie above the estimate
        let (o, (pa, pb)) = (crate::wertung::anzeige(&pl).round(), c.anzeige_pot_range(p));
        ui.text(&crate::tf!("ui.pages.pot", pa.max(o), pb.max(o)), r.x + 348.0, r.y + 29.0, 15.0, lesbar(Theme::gold(), Theme::grund(), 3.0));
        entwicklung_pfeil_mit(ui, r.x + 436.0, r.y + 23.0, c.ent_erwartung(p), false);
        if pl.ps.mentor.is_some() { ui.text_semi("M", r.x + 452.0, r.y + 29.0, 15.0, lesbar(Theme::gold(), Theme::grund(), 3.0)); } // roh
        if ui.button(Rect::new(r.x + r.w - 338.0, r.y + 8.0, 120.0, 30.0), crate::inhalt::t(if pl.ps.gast { "ui.jugend.gast.beenden" } else { "ui.jugend.gast.knopf" }), pl.ps.gast) {
            match c.gast_setzen(p, !pl.ps.gast) { Ok(t) => v.toast(&t, true), Err(e) => v.toast(&e, false) }
        }
        if ui.button(Rect::new(r.x + r.w - 212.0, r.y + 8.0, 120.0, 30.0), crate::inhalt::t("ui.pages.zu_den_profis"), false) { hochziehen(v, c, p); }
        if ui.button(Rect::new(r.x + r.w - 86.0, r.y + 8.0, 86.0, 30.0), crate::inhalt::t("ui.pages.abgeben"), false) { v.modal = Modal::Entlassen(p); }
    }
    let rt = Rect::new(x0() + lw + 18.0, seite_oben(), cbreite() - lw - 14.0, hoehe() - seite_oben() - 16.0);
    if c.youth[k].rows.len() < 2 {
        ui.card_titled(rt, crate::inhalt::t("ui.jugend.ohne_liga"), Theme::akzent());
        ui.paragraph(crate::inhalt::t(if amateure { "ui.jugend.amateure.text" } else { "ui.jugend.ohne_u17" }), rt.x + 14.0, rt.y + 62.0, 15.0, rt.w - 28.0, Theme::text());
        return;
    }
    ui.card_titled(rt, &crate::tf!("ui.pages.jugendliga", ["U17", "U19"][k.min(1)]), Theme::akzent());
    let yl = c.youth[k].clone();
    let mut y = rt.y + 62.0;
    // a click on a rival shows its real academy squad (FC-26 wish), scoutable and signable
    if let Some(row) = v.jugend_verein.filter(|&r| r < yl.rows.len() && !yl.rows[r].own) {
        let r = &yl.rows[row];
        ui.text_semi(&r.name, rt.x + 14.0, y, 16.0, Theme::akzent());
        if ui.button(Rect::new(rt.x + rt.w - 110.0, y - 20.0, 96.0, 26.0), crate::inhalt::t("karrieren.zurueck"), false) { v.jugend_verein = None; }
        y += 26.0;
        let mut kader: Vec<(usize, &crate::game::YSpieler)> = r.kader.iter().enumerate().collect();
        kader.sort_by(|a, b| (b.1.pot).partial_cmp(&a.1.pot).unwrap());
        let mut aktion = None;
        let ka = Rect::new(rt.x, y - 22.0, rt.w, rt.y + rt.h - 4.0 - (y - 22.0));
        let sk = bereich(ui, v, ka);
        y -= sk;
        for (i, s) in kader {
            jugend_zeile(ui, s, rt.x + 14.0, y, rt.w);
            if ui.button(Rect::new(rt.x + rt.w - 100.0, y - 17.0, 86.0, 24.0), crate::inhalt::t("ui.jugend.fremd.holen"), false) { aktion = Some(i); }
            y += 26.0;
        }
        bereich_ende(ka, sk, y);
        if let Some(i) = aktion { match c.jugend_verpflichten(k, row, i) { Ok(t) => v.toast(&t, true), Err(e) => if !e.is_empty() { v.toast(&e, false) } } }
        return;
    }
    for (i, r) in yl.rows.iter().enumerate().take(12) {
        if !r.own && ui.hit(Rect::new(rt.x + 6.0, y - 21.0, rt.w - 12.0, 30.0)) { v.jugend_verein = Some(i); }
        ui.zeile(Rect::new(rt.x + 6.0, y - 21.0, rt.w - 12.0, 30.0), i, r.own);
        ui.text(&format!("{}", i + 1), rt.x + 14.0, y, 16.0, Theme::text2());
        let nm = ui.fit(&r.name, 16.0, rt.w - 170.0);
        ui.text(&nm, rt.x + 40.0, y, 16.0, Theme::text());
        ui.text_right(&format!("{}  {:+}  {}", r.p, r.gf - r.ga, r.pts), rt.x + rt.w - 14.0, y, 16.0, Theme::text());
        y += 31.0;
    }
    // the league's top scorers, own and rival academies together
    let mut tj: Vec<(String, String, u16)> = yl.rows.iter().filter(|r| !r.own).flat_map(|r| r.kader.iter().filter(|s| s.tore > 0).map(move |s| (s.name.clone(), r.name.clone(), s.tore))).collect();
    let g = if k == 0 { 17 } else { 19 };
    tj.extend(c.youth_squad(g).into_iter().filter(|&p| c.world.players[p].ps.jugend_tore > 0).map(|p| (c.world.players[p].name.clone(), c.club().name.clone(), c.world.players[p].ps.jugend_tore)));
    tj.sort_by(|a, b| b.2.cmp(&a.2));
    if !tj.is_empty() {
        ui.text_semi(crate::inhalt::t("ui.jugend.fremd.torjaeger"), rt.x + 14.0, y + 10.0, 15.0, Theme::akzent());
        for (n, cl, t) in tj.iter().take(3) { y += 22.0; ui.text(&ui.fit(&format!("{t} · {n} ({cl})"), 14.0, rt.w - 28.0), rt.x + 14.0, y + 10.0, 14.0, Theme::text()); }
        y += 24.0;
    }
    ui.text_semi(crate::inhalt::t("spielbericht.letztes"), rt.x + 14.0, y + 20.0, 15.0, Theme::text2());
    ui.paragraph(if yl.last.is_empty() { crate::inhalt::t("ui.pages.noch_nicht_gespielt_sonntags") } else { &yl.last }, rt.x + 14.0, y + 42.0, 15.0, rt.w - 28.0, Theme::text());
}

/// "To the first team": the same on every page with the button.
pub(super) fn hochziehen(v: &mut View, c: &mut Career, p: usize) {
    c.promote(p);
    v.toast(&crate::tf!("ui.game.rueckt_zu_den_profis_auf", c.world.players[p].name), true);
}

/// A player of a rival academy at the baseline `y`; the potential as a range: an estimate, the scouting of foreign youths is not exact.
pub(super) fn jugend_zeile(ui: &Ui, s: &crate::game::YSpieler, x: f32, y: f32, b: f32) {
    let w = crate::wertung::ohne_werte;
    ui.pos_tag(x, y - 6.0, pos_de(&s.pos));
    ui.text(&ui.fit(&s.name, 14.0, b * 0.4), x + 48.0, y, 14.0, Theme::text());
    ui.text(&crate::tf!("ui.jugend.fremd.zeile", s.age, format!("{:.0}", w(s.ovr)), format!("{:.0}", w(s.pot - 4.0)), format!("{:.0}", w(s.pot + 4.0)), s.tore), x + b * 0.45 - 14.0, y, 13.0, Theme::text2());
}
/// The four parts of a youth strength as bars from `r`'s top on; returns the y below them.
pub(super) fn jugend_teile(ui: &Ui, j: &crate::jugend::Jugend, r: Rect) -> f32 {
    let jugend_farbe = hex(0x2dd4bf);
    let mut y = r.y;
    for (key, w, g) in [("ui.jugend.teil.anlagen", j.anlagen, "staerke.anlagen"), ("ui.jugend.teil.stab", j.stab, "staerke.stab"), ("ui.jugend.teil.region", j.region, "staerke.region"), ("ui.jugend.teil.tradition", j.tradition, "staerke.tradition")] {
        ui.text(crate::inhalt::t(key), r.x, y + 4.0, 15.0, Theme::text());
        ui.bar(r.x + 144.0, y - 6.0, r.w - 228.0, 10.0, w / 10.0, jugend_farbe);
        ui.text_right(&format!("{:.1} · {:.0} %", w, crate::regeln::f("jugendakademie", g) * 100.0), r.x + r.w, y + 4.0, 14.0, Theme::text2());
        y += 34.0;
    }
    y
}

/// Akademie overview: youth strength with its four parts, youth reputation, the training guests and who is ready.
fn akademie_uebersicht(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let jugend_farbe = hex(0x2dd4bf);
    let j = c.jugendstaerke(c.own);
    let lw = cbreite() * 0.42;
    let l = Rect::new(x0() + 4.0, seite_oben(), lw, 330.0);
    ui.card_titled(l, crate::inhalt::t("ui.jugend.staerke"), Theme::akzent());
    ui.title(&format!("{:.1}", j.wert), l.x + 16.0, l.y + 92.0, 56.0, lesbar(jugend_farbe, Theme::grund(), 3.0));
    for s in 0..5 { draw_poly(l.x + 140.0 + s as f32 * 24.0, l.y + 80.0, 5, 10.0, -90.0, if s < c.jugend_ruf() as usize { Theme::gold() } else { Theme::ueberlagerung() }); }
    ui.text(crate::inhalt::t("ui.jugend.ruf"), l.x + 130.0, l.y + 62.0, 13.0, Theme::gedaempft());
    let mut y = l.y + 130.0;
    y = jugend_teile(ui, &j, Rect::new(l.x + 16.0, y, l.w - 32.0, 0.0));
    if let Some(b) = j.bekannt.filter(|b| *b >= 7.0) { ui.text(&crate::tf!("ui.jugend.bekannt", b), l.x + 16.0, y + 6.0, 13.0, Theme::gedaempft()); }
    // the scouting tournament, once a season
    let schon = c.sichtung_saison == c.world.season + 1;
    if ui.button(Rect::new(l.x + l.w - 264.0, l.y + 54.0, 250.0, 34.0), crate::inhalt::t(if schon { "ui.jugend.sichtung.erledigt" } else { "ui.jugend.sichtung.knopf" }), !schon) && !schon {
        match c.sichtungsturnier() { Ok(t) => v.toast(&t, true), Err(e) => v.toast(&e, false) }
    }
    // right: training guests and who is ready for the first team
    let r = Rect::new(x0() + lw + 16.0, seite_oben(), cbreite() - lw - 12.0, hoehe() - seite_oben() - 16.0);
    let jung: Vec<usize> = c.world.clubs[c.own].squad.iter().copied().filter(|&p| c.world.players[p].youth > 0).collect();
    let gaeste: Vec<usize> = jung.iter().copied().filter(|&p| c.world.players[p].ps.gast).collect();
    ui.card_titled(r, &crate::tf!("ui.jugend.gaeste", gaeste.len(), crate::regeln::f("jugendakademie", "hochziehen.gast_hoechstens")), Theme::akzent());
    let mut y = r.y + 58.0;
    for &p in &gaeste { let pl = &c.world.players[p]; ui.pos_tag(r.x + 16.0, y - 5.0, pos_de(&pl.pos)); ui.text(&format!("{} · {:.0}", pl.name, c.gesamt(p).wert), r.x + 60.0, y, 15.0, Theme::text2()); name_link(ui, v, p, &pl.name, r.x + 60.0, y, 15.0); y += 24.0; }
    if gaeste.is_empty() { y -= 8.0; }
    ui.card_titled(Rect::new(r.x, y - 8.0, r.w, r.y + r.h - y + 8.0), crate::inhalt::t("ui.jugend.talente"), Theme::akzent());
    y += 29.0;
    let mut beste = jung.clone();
    beste.sort_by(|a, b| c.world.players[*b].pot.partial_cmp(&c.world.players[*a].pot).unwrap());
    let la = Rect::new(r.x, y, r.w, r.y + r.h - y);
    let vis = ((la.h / 42.0) as usize).max(1);
    let start = scroll_rows(ui, v, la, beste.len(), vis);
    for &p in beste.iter().skip(start).take(vis) {
        let pl = c.world.players[p].clone();
        let rr = Rect::new(r.x, y, r.w - 14.0, 42.0);
        zeilen_grund(ui, rr, &pl.pos, false);
        ui.player_photo(rr.x + 28.0, rr.y + 21.0, 17.0, pl.id, &pl.name);
        ui.pos_tag(rr.x + 52.0, rr.y + 21.0, pos_de(&pl.pos));
        ui.text_passend(&pl.name, rr.x + 98.0, rr.y + 27.0, 17.0, 180.0, 1, Theme::text());
        if c.amateurjugend() { ui.text(&crate::tf!("ui.wort.alter_kurz", pl.age), rr.x + 290.0, rr.y + 27.0, 15.0, Theme::text2()); } else { ui.text(&format!("{} · {}", pl.age, if pl.youth == 17 { crate::inhalt::t("ui.wort.gross_u17") } else { crate::inhalt::t("ui.wort.gross_u19") }), rr.x + 290.0, rr.y + 27.0, 15.0, Theme::text2()); }
        staerke_schmal(ui, c, p, rr.x + 384.0, rr.y + 21.0, 34.0);
        let (pa, pb) = c.pot_range(p);
        let st = (((pa + pb) / 2.0 - 50.0) / 9.0).round().clamp(1.0, 5.0) as usize;
        for s in 0..5 { draw_poly(rr.x + 420.0 + s as f32 * 16.0, rr.y + 21.0, 5, 6.0, -90.0, if s < st { Theme::gold() } else { Theme::ueberlagerung() }); }
        ui.text(crate::jugend::stufe_wort((pa + pb) / 2.0), rr.x + 508.0, rr.y + 27.0, 14.0, Theme::text2());
        if pl.ent.merkmale.iter().any(|m| m == "spaetzuender" || m == "fruehentwickler") { let m = pl.ent.merkmale.iter().find(|m| *m == "spaetzuender" || *m == "fruehentwickler").unwrap(); ui.text(crate::inhalt::t(&format!("ui.jugend.merkmal.{m}")), rr.x + 680.0, rr.y + 27.0, 14.0, Theme::gedaempft()); }
        if ui.hit(rr) { v.modal = Modal::Player(p); }
        y += 42.0;
    }
    // below left: the youth tables in short
    let t = Rect::new(x0() + 4.0, seite_oben() + 342.0, lw, hoehe() - seite_oben() - 358.0);
    let mut y = t.y;
    if c.amateurjugend() {
        ui.card_titled(Rect::new(t.x, y, t.w, 160.0), crate::inhalt::t("ui.jugend.amateure"), Theme::akzent());
        ui.paragraph(crate::inhalt::t("ui.jugend.amateure.text"), t.x + 14.0, y + 58.0, 15.0, t.w - 28.0, Theme::text2());
    }
    for k in (0..2).filter(|&k| c.youth[k].rows.len() > 1) {
        let yl = &c.youth[k];
        let platz = yl.rows.iter().position(|r| r.own).map(|x| x + 1).unwrap_or(0);
        ui.card_titled(Rect::new(t.x, y, t.w, 120.0), &yl.name, Theme::akzent());
        ui.text_right(&crate::tf!("ui.jugend.platz", platz, yl.rows.len()), t.x + t.w - 14.0, y + 26.0, 16.0, lesbar(jugend_farbe, Theme::grund(), 3.0));
        y += 58.0;
        if !yl.last.is_empty() { y = ui.paragraph(&yl.last, t.x + 14.0, y, 15.0, t.w - 28.0, Theme::text2()); }
        y += 12.0;
    }
}

/// Mentors: the pairs with their fit, and the co-trainer's proposals on request.
fn mentoren_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let area = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card_titled(area, crate::inhalt::t("ui.jugend.reiter.mentoren"), Theme::akzent());
    if ui.button(Rect::new(area.x + area.w - 298.0, area.y - 4.0, 284.0, 32.0), crate::inhalt::t("ui.jugend.mentor.vorschlagen"), true) {
        let n = c.mentor_vorschlaege();
        v.toast(&if n == 0 { crate::inhalt::t("ui.jugend.mentor.keine").to_string() } else { crate::tf!("ui.jugend.mentor.neu", n) }, n > 0);
    }
    ui.paragraph(crate::inhalt::t("ui.jugend.mentor.regel"), area.x + 14.0, area.y + 58.0, 14.0, area.w - 28.0, Theme::text2());
    let sq = c.squad();
    let paare: Vec<(usize, usize)> = sq.iter().filter_map(|&s| c.world.players[s].ps.mentor.and_then(|m| c.pid(m)).map(|m| (m, s))).collect();
    let mut y = area.y + 100.0;
    if paare.is_empty() { ui.text(crate::inhalt::t("ui.jugend.mentor.leer"), area.x + 16.0, y + 20.0, 15.0, Theme::text2()); }
    let mut weg = None;
    for (m, s) in paare {
        let (pa, gr) = c.mentor_paar(m, s);
        let (mn, sn) = (c.world.players[m].name.clone(), c.world.players[s].name.clone());
        // both faces, how well they fit, the reasons
        let r = Rect::new(area.x, y, area.w - 14.0, 92.0);
        zeilen_grund(ui, r, "", false); // roh
        for (p, name, x) in [(m, &mn, r.x + 46.0), (s, &sn, r.x + 396.0)] {
            ui.player_photo(x, r.y + 46.0, 34.0, c.world.players[p].id, name);
            ui.title(&ui.fit(name, 24.0, 220.0), x + 48.0, r.y + 44.0, 24.0, Theme::text());
            name_link(ui, v, p, &ui.fit(name, 24.0, 220.0), x + 48.0, r.y + 44.0, 24.0);
            ui.pos_tag(x + 48.0, r.y + 62.0, pos_de(&c.world.players[p].pos));
            ui.text(&crate::tf!("ui.wort.alter_kurz", c.world.players[p].age), x + 94.0, r.y + 68.0, 15.0, Theme::text2());
        }
        ui.title("→", r.x + 326.0, r.y + 54.0, 26.0, Theme::gedaempft()); // roh
        let bx = r.x + 720.0;
        let bw = (r.w - 720.0 - 170.0).max(120.0);
        ui.title(&format!("{:.0} %", pa * 100.0), bx, r.y + 40.0, 26.0, Theme::text());
        ui.bar(bx + 70.0, r.y + 27.0, bw - 70.0, 9.0, pa, if pa >= 0.6 { Theme::gut() } else if pa >= 0.35 { Theme::achtung() } else { Theme::problem() });
        ui.text_passend(&gr.iter().map(|g| crate::inhalt::t(g)).collect::<Vec<_>>().join(" "), bx, r.y + 62.0, 14.0, bw, 2, Theme::text2());
        if ui.button(Rect::new(r.x + r.w - 140.0, r.y + 30.0, 128.0, 32.0), crate::inhalt::t("ui.jugend.mentor.trennen"), false) { weg = Some(s); }
        y += 92.0;
    }
    if let Some(s) = weg { c.world.players[s].ps.mentor = None; }
}

/// The countries of the youth network that match the search: the strongest first (so the home country at the start), equal
/// ones by the name shown.
fn netz_liste(netz: &[(String, f32, u8)], such: &str, s: crate::inhalt::Sprache) -> Vec<(String, f32, u8)> {
    let namen: Vec<String> = netz.iter().map(|r| crate::nationen::anzeige_in(s, &r.0)).collect();
    let mut v: Vec<usize> = treffer(&namen, such);
    v.sort_by_cached_key(|&i| crate::world::falten(&namen[i]));
    v.sort_by(|&a, &b| netz[b].1.total_cmp(&netz[a].1));
    v.into_iter().map(|i| netz[i].clone()).collect()
}
pub(super) fn jugendnetz(ui: &mut Ui, v: &mut View, c: &mut Career) {
    c.netz_an();
    c.talente_gesehen();
    let t = crate::inhalt::t;
    let (l, r) = links_rechts();
    ui.card_titled(l, t("ui.seiten.netz_je_land"), Theme::akzent());
    let kasse = c.club().balance;
    // the search, and above each level what it costs
    let sf = Rect::new(l.x + 10.0, l.y + 42.0, 264.0, 32.0);
    if ui.hit(sf) { v.market_focus = true; } else if ui.clicked { v.market_focus = false; }
    let (fokus, alt) = (v.market_focus, v.netz_suche.clone());
    ui.input(sf, &mut v.netz_suche, fokus, t("ui.start.land_suchen"));
    if fokus && is_key_pressed(KeyCode::Escape) { v.netz_suche.clear(); }
    if v.netz_suche != alt { v.scrolls.clear(); }
    let (sx, sw) = (l.x + 290.0, l.w - 304.0);
    ui.text_center(&ui.fit(t("ui.jn.kosten_kopf"), 13.0, sw), sx + sw / 2.0, l.y + 52.0, 13.0, Theme::text2());
    for (i, k) in Career::netz_stufenkosten().iter().enumerate() { ui.text_center(&money(*k), sx + 3.0 + (i as f32 + 0.5) * (sw - 6.0) / 4.0, l.y + 72.0, 15.0, Theme::text()); }
    let liste = netz_liste(&c.mgr.netz, &v.netz_suche, crate::inhalt::sprache());
    let la = Rect::new(l.x, l.y + 80.0, l.w, l.h - 80.0 - 56.0);
    let sl = bereich(ui, v, la);
    for (k, (land, st, inv)) in liste.iter().enumerate() {
        let yy = la.y + 26.0 + k as f32 * 38.0 - sl;
        draw_rectangle(l.x, yy + 12.0, l.w - 14.0, 1.0, Theme::linie());
        ui.text(&ui.fit(&crate::nationen::anzeige(land), 16.0, 130.0), l.x + 14.0, yy, 16.0, Theme::text());
        ui.bar(l.x + 150.0, yy - 10.0, 120.0, 8.0, st / 100.0, if *st >= 35.0 { Theme::gut() } else if *st >= 20.0 { Theme::achtung() } else { Theme::ueberlagerung() });
        if let Some(i) = ui.segment(Rect::new(sx, yy - 22.0, sw, 28.0), &[t("ui.seiten.kein_geld"), t("ui.wort.wenig"), t("ui.wort.mittel"), t("ui.wort.viel")], *inv as usize) { c.netz_stufe(land, i as u8); }
    }
    if liste.is_empty() { ui.text(t("ui.suche.nichts"), l.x + 14.0, la.y + 26.0, 14.0, Theme::text2()); }
    bereich_ende(la, sl, la.y + 26.0 + liste.len() as f32 * 38.0 - sl);
    let fy = la.y + la.h;
    draw_rectangle(l.x, fy, l.w, 1.0, Theme::linie());
    ui.text_passend(&crate::tf!("ui.jn.summe", money(c.netz_kosten()), c.mgr.netz.iter().filter(|r| r.2 > 0).count()), l.x + 14.0, fy + 22.0, 16.0, l.w - 28.0, 1, Theme::text());
    ui.text_passend(&crate::tf!("ui.jn.topf", money(kasse)), l.x + 14.0, fy + 42.0, 13.0, l.w - 28.0, 1, Theme::text2());

    let regel = |k: &str| format!("{:.0}", crate::regeln::f("jugend", k)); // roh
    ui.card_titled(r, &crate::tf!("ui.jn.talente_titel", regel("netz.sicht_ab"), regel("netz.anwerben_ab")), Theme::gold());
    let ey = ui.paragraph(&crate::tf!("ui.jn.talent_topf", money(kasse), regel("anwerbung.dauer_tage"), c.talente_tage()), r.x + 14.0, r.y + 54.0, 13.0, r.w - 28.0, Theme::text2());
    let ey = c.abwerbe_frist().map_or(ey, |f| ui.paragraph(&f, r.x + 14.0, ey, 13.0, r.w - 28.0, lesbar(Theme::achtung(), Theme::grund(), 4.5)));
    let ra = Rect::new(r.x, ey - 6.0, r.w, r.y + r.h - 4.0 - ey + 6.0);
    let sr = bereich(ui, v, ra);
    let talente = c.talente_seite();
    let n = talente.len();
    for (k, x) in talente.into_iter().enumerate() {
        let yy = ra.y + 27.0 + k as f32 * 74.0 - sr;
        zeilen_grund(ui, Rect::new(r.x, yy - 27.0, r.w - 14.0, 74.0), &x.pos, false);
        ui.pos_tag(r.x + 14.0, yy - 5.0, pos_de(&x.pos));
        ui.text(&crate::tf!("ui.wort.name_alter_land", x.name, x.alter, crate::nationen::anzeige(&x.land)), r.x + 58.0, yy, 17.0, Theme::text());
        ui.text(&crate::tf!("ui.seiten.potenzial", stufe_wort(x.ovr + 20.0), stufe_wort(x.pot)), r.x + 58.0, yy + 18.0, 14.0, Theme::text2());
        let (abloese, gehalt, jahre) = Career::talent_kosten(&x);
        let kosten = crate::tf!("ui.jn.talent_kosten", money(abloese), if crate::world::geldanzeige().woche { crate::world::lohn(gehalt) } else { format!("{} {}", crate::world::lohn(gehalt), crate::inhalt::t("ui.lohn.jahr")) }, jahre);
        let (kosten, farbe) = if abloese > kasse { (format!("{kosten} · {}", t("ui.jn.zu_teuer")), Theme::problem()) } else { (kosten, Theme::text()) };
        ui.text_passend(&kosten, r.x + 58.0, yy + 37.0, 14.0, r.w - 86.0, 1, farbe);
        let laeuft = c.mgr.anwerbung.iter().any(|a| a.0 == x.key);
        if laeuft { ui.text_right(t("ui.seiten.wird_angeworben"), r.x + r.w - 28.0, yy, 14.0, Theme::achtung()); }
        else if ui.button(Rect::new(r.x + r.w - 154.0, yy - 15.0, 126.0, 30.0), t("jn.ui.anwerben"), false) { match c.anwerben(&x) { Ok(()) => v.toast(t("ui.seiten.anwerbung_laeuft_28_tage"), true), Err(e) => v.toast(&e, false) } }
    }
    // signed elsewhere this month
    let weg = c.mgr.weggeholt.clone();
    let wy = ra.y + 27.0 + n as f32 * 74.0 - sr;
    for (k, (x, club, _)) in weg.iter().enumerate() {
        let yy = wy + k as f32 * 38.0;
        ui.pos_tag(r.x + 14.0, yy - 5.0, pos_de(&x.pos));
        ui.text_passend(&crate::tf!("ui.jn.weg_zeile", crate::tf!("ui.wort.name_alter_land", x.name, x.alter, crate::nationen::anzeige(&x.land)), c.world.clubs[*club].name), r.x + 58.0, yy, 15.0, r.w - 86.0, 1, Theme::gedaempft());
    }
    bereich_ende(ra, sr, wy + weg.len() as f32 * 38.0);
}

/// The countries by the name shown in that language, accents as their plain letter; the home country (the strongest) first.
#[test]
fn netz_liste_nach_angezeigtem_namen() {
    use crate::inhalt::Sprache::*;
    let netz: Vec<(String, f32, u8)> = ["Ägypten", "Albanien", "Österreich", "Tschad", "Tschechien", "Ungarn", "Wales", "Zypern", "Griechenland"].map(|l| (l.to_string(), if l == "Ungarn" { 25.0 } else { 4.0 }, 0)).to_vec(); // roh
    let namen = |s, such: &str| netz_liste(&netz, such, s).into_iter().map(|r| crate::nationen::anzeige_in(s, &r.0)).collect::<Vec<_>>();
    assert_eq!(namen(En, ""), ["Hungary", "Albania", "Austria", "Chad", "Cyprus", "Czechia", "Egypt", "Greece", "Wales"]); // roh
    assert_eq!(namen(De, ""), ["Ungarn", "Ägypten", "Albanien", "Griechenland", "Österreich", "Tschad", "Tschechien", "Wales", "Zypern"]); // roh
    // Greek names come after the ones without a Greek form
    assert_eq!(namen(El, "").last().unwrap(), "Ελλάδα"); // roh
    assert_eq!((namen(En, "cz"), namen(De, "oster"), namen(En, "xyz").len()), (vec!["Czechia".to_string()], vec!["Österreich".to_string()], 0)); // roh
}
