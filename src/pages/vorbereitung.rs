use super::*;

/// Their probable eleven for the next match: the formation's name and per player his slot and spot (x 0 left … 1 right,
/// y 0 own goal … 1 theirs). The coach's formation as FL27 gets it, else the world's own, else the simulation's 4-3-3.
pub(super) fn gegner_elf(c: &Career, g: usize) -> (String, Vec<(String, usize, (f32, f32))>) {
    // a club whose coach has no formation plays the world's own, which FL27 keeps (read once per world and club)
    thread_local! { static WELT_FORMATION: std::cell::RefCell<((std::path::PathBuf, u32), Option<Vec<(u8, u8, u8)>>)> = Default::default(); }
    let wahl = c.world.formation_wahl(g, c.own, c.abs()).filter(|f| f.len() == 11).or_else(|| WELT_FORMATION.with(|m| {
        if c.fl27_welt.is_empty() { return None; }
        let k = (c.welt(), c.world.clubs[g].id);
        let mut m = m.borrow_mut();
        if m.0 != k { m.1 = crate::fl27::formation_satz(&k.0.join("common/etc/pesdb"), k.1, 0); m.0 = k; } // roh
        m.1.clone()
    }));
    let mut slots = crate::world::formation_slots(0);
    let mut lagen = crate::world::formation_spots(0);
    if let Some(f) = &wahl { for (i, x) in f.iter().enumerate() { slots[i] = crate::pesdb::POS[(x.0 as usize).min(12)]; lagen[i] = (x.2 as f32 / 104.0, x.1 as f32 / 47.0); } }
    // a thin squad leaves slots empty: every player goes to the next spot of his own slot
    let mut i = 0;
    let elf = c.world.lineup_slots(g, slots, &[]).0.into_iter().filter_map(|(slot, p, _)| {
        while i < 11 && slots[i] != slot { i += 1; }
        i += 1;
        lagen.get(i - 1).map(|&l| (slot, p, l))
    }).collect();
    (wahl.map_or_else(|| FORMATIONS[0].to_string(), |f| crate::fl27::formation_name(&f)), elf)
}
/// The opponent report (Fabian 24.11.: "stats, stats, stats; how they line up, how they play, what the assistant
/// would do, and do it at once"): their probable eleven, both sides' season numbers, the report, the suggestions.
pub(super) fn gegner_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    let r = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let (Some(g), Some((gn, zeilen))) = (c.naechster_gegner(), c.gegnerbericht()) else {
        ui.card_titled(r, t("gegner.bericht"), Theme::akzent()); ui.text(t("vorbereitung.kein_spiel"), r.x + 14.0, r.y + 64.0, 18.0, Theme::text2()); return;
    };
    let (gc, _) = club_color(c, g);
    let (uc, _) = club_color(c, c.own);
    let sw = r.w * 0.36;
    let schluessel = c.schluesselspieler();
    // left: their probable eleven with faces, by line; key players ringed in gold; under it the danger men as cards
    let lr = Rect::new(r.x, r.y, sw, r.h);
    ui.card_titled(lr, &gn, gc);
    ui.club_crest(lr.x + lr.w - 28.0, lr.y + 22.0, 14.0, c.world.clubs[g].id, gc, &c.world.clubs[g].short);
    let trainer = crate::inhalt::anzeige(&c.world.clubs[g].manager).to_string();
    if !trainer.is_empty() { ui.text(&ui.fit(&crate::tf!("ui.duell.trainer", trainer), 14.0, lr.w * 0.4), lr.x + 14.0, lr.y + 62.0, 14.0, Theme::text2()); }
    let feld = Rect::new(lr.x + 12.0, lr.y + 74.0, lr.w - 24.0, (lr.h * 0.58).max(300.0));
    rrect(feld.x, feld.y, feld.w, feld.h, 8.0, hex(0x1e5a35));
    for i in 0..6 { if i % 2 == 0 { draw_rectangle(feld.x, feld.y + i as f32 * feld.h / 6.0, feld.w, feld.h / 6.0, hex(0x226440)); } }
    let lc = Color::new(1.0, 1.0, 1.0, 0.35);
    draw_rectangle_lines(feld.x + 6.0, feld.y + 6.0, feld.w - 12.0, feld.h - 12.0, 1.5, lc);
    draw_line(feld.x + 6.0, feld.y + feld.h / 2.0, feld.x + feld.w - 6.0, feld.y + feld.h / 2.0, 1.5, lc);
    draw_circle_lines(feld.x + feld.w / 2.0, feld.y + feld.h / 2.0, feld.h * 0.12, 1.5, lc);
    // their coach's formation for this match as FL27 gets it (Fabian 29.11.: it always showed 4-3-3), the players on
    // its spots; without a coach formation (no game world) the simulation's 4-3-3
    if !c.fl27_welt.is_empty() && c.world.trainer_an { let p = c.welt().join("common/etc/pesdb"); c.world.trainer_formationen(&p); } // once; returns at once later // roh
    let (name, elf) = gegner_elf(c, g);
    // and the plan he will play against us (his coach's style, adapted to us when the feature is on)
    let plan = match c.gegner_taktik(g) { Some((gk, _)) => format!("{name} · {} · {}", t(&format!("ui.t9.idee.{}", crate::taktik9::IDEEN[(gk.idee as usize).min(crate::taktik9::FREI)])), t(&format!("ui.t9.ment.{}", gk.mentalitaet.clamp(1, 7)))), None => name.clone() };
    ui.text_right(&ui.fit(&plan, 14.0, lr.w * 0.55), lr.x + lr.w - 14.0, lr.y + 62.0, 14.0, Theme::akzent());
    {
        for (slot, p, (lx, ly)) in &elf {
            let (x, y) = (feld.x + feld.w * (0.1 + 0.8 * lx), feld.y + feld.h * (0.9 - 0.78 * ly));
            let pl = &c.world.players[*p];
            let gold = schluessel.contains(p);
            ui.player_photo(x, y, 17.0, pl.id, &pl.name);
            draw_circle_lines(x, y, 17.0, if gold { 3.0 } else { 2.0 }, if gold { Theme::gold() } else { Theme::teil(slot) });
            let wert = c.platz_range(*p, crate::wertung::jetzt_auf(pl, slot));
            let (text, farbe) = (crate::scouting::spanne_text(wert), Theme::stufe((wert.0 + wert.1) / 2.0));
            let b = if text.chars().count() > 3 { 36.0 } else { 22.0 };
            rrect(x + 8.0, y - 22.0, b, 14.0, 3.0, farbe);
            ui.text_center(&text, x + 8.0 + b / 2.0, y - 11.0, 11.0, on(farbe));
            schaetz_tipp(ui, c, *p, Rect::new(x + 8.0, y - 22.0, b, 14.0));
            let kurz = pl.name.split_whitespace().last().unwrap_or(&pl.name).to_string();
            ui.text_center(&ui.fit(&kurz, 11.0, feld.w / 5.5), x, y + 30.0, 11.0, hex(0xffffff));
        }
    }
    // the danger men: up to three cards with photo, position, goals and assists
    let dy = feld.y + feld.h + 14.0;
    ui.text_semi(t("ui.gv.gefahr"), lr.x + 14.0, dy + 6.0, 13.0, Theme::gedaempft());
    let dw = (lr.w - 28.0 - 16.0) / 3.0;
    for (k, &p) in schluessel.iter().take(3).enumerate() {
        let pl = &c.world.players[p];
        let kr = Rect::new(lr.x + 14.0 + k as f32 * (dw + 8.0), dy + 14.0, dw, (lr.y + lr.h - dy - 26.0).max(80.0));
        rrect(kr.x, kr.y, kr.w, kr.h, 8.0, Theme::erhoehung());
        // the face takes the room above the three lines
        let fr = ((kr.h - 78.0) / 2.0).clamp(20.0, 70.0).min(kr.w / 2.0 - 10.0);
        ui.player_photo(kr.x + kr.w / 2.0, kr.y + 8.0 + fr, fr, pl.id, &pl.name);
        let ky = kr.y + 2.0 * fr - 32.0;
        let nm = ui.fit(pl.name.split_whitespace().last().unwrap_or(&pl.name), 16.0, kr.w - 8.0);
        ui.text_center(&nm, kr.x + kr.w / 2.0, ky + 64.0, 16.0, Theme::text());
        name_link(ui, v, p, &nm, kr.x + kr.w / 2.0 - ui.measure(&nm, 16.0) / 2.0, ky + 64.0, 16.0);
        ui.pos_tag(kr.x + kr.w / 2.0 - 18.0, ky + 80.0, pos_de(&pl.pos));
        if kr.h > 100.0 { ui.text_center(&crate::tf!("ui.duell.tore_vorlagen", pl.goals, pl.assists), kr.x + kr.w / 2.0, ky + 104.0, 13.0, Theme::text2()); }
    }
    // middle: the numbers them against us, then their last five results
    let mr = Rect::new(r.x + sw + 12.0, r.y, r.w - 2.0 * sw - 24.0, r.h);
    let zr = Rect::new(mr.x, mr.y, mr.w, mr.h * 0.62);
    ui.card_titled(zr, t("ui.gv.zahlen"), Theme::akzent());
    let (zg, zu) = (c.verein_zahlen(g), c.verein_zahlen(c.own));
    ui.club_crest(zr.x + zr.w * 0.38, zr.y + 66.0, 12.0, c.world.clubs[g].id, gc, &c.world.clubs[g].short);
    ui.club_crest(zr.x + zr.w * 0.72, zr.y + 66.0, 12.0, c.world.clubs[c.own].id, uc, &c.world.clubs[c.own].short);
    let namen = ["ui.gv.tore", "ui.gv.gegentore", "ui.gv.punkte", "ui.gv.xg", "ui.gv.schuesse", "ui.gv.passquote", "ui.gv.tacklings"];
    let zh = ((zr.h - 120.0) / 7.0).clamp(30.0, 46.0);
    for (k, key) in namen.iter().enumerate() {
        let y = zr.y + 96.0 + k as f32 * zh;
        ui.text_passend(t(key), zr.x + 14.0, y, 14.0, zr.w * 0.3 - 20.0, 2, Theme::text2());
        let max = zg[k].max(zu[k]).max(0.01);
        let bw = zr.w * 0.3;
        for (j, (wert, col)) in [(zg[k], gc), (zu[k], uc)].into_iter().enumerate() {
            let x = zr.x + zr.w * (0.3 + 0.34 * j as f32);
            ui.bar(x, y + 8.0, bw - 10.0, 8.0, wert / max, col);
            ui.text(&if k == 5 { format!("{wert:.0} %") } else { format!("{wert:.2}") }, x, y + 4.0, 13.0, Theme::text());
        }
    }
    ui.text(t("ui.gv.je_spiel"), zr.x + 14.0, zr.y + zr.h - 14.0, 12.0, Theme::gedaempft());
    // the record against them (0.9): above their last results
    let mut oben = zr.y + zr.h + 12.0;
    if c.feature("gedaechtnis") { // roh
        let d = c.direktvergleich(g);
        let dr = Rect::new(mr.x, oben, mr.w, 92.0);
        ui.card_titled(dr, t("ui.gd.reiter_direkt"), gc);
        if d.spiele.is_empty() { ui.text(t("ui.gd.noch_nie"), dr.x + 14.0, dr.y + 64.0, 14.0, Theme::text2()); } else {
            ui.text(&super::verein::bilanz_text(&d.bilanz), dr.x + 14.0, dr.y + 62.0, 15.0, Theme::text());
            super::verein::bilanz_balken(dr.x + 14.0, dr.y + 74.0, dr.w - 28.0, 6.0, &d.bilanz);
            if let Some(x) = d.spiele.first() { ui.text_right(&crate::tf!("ui.gd.zuletzt", x.tore, x.gegentore, date::season_label(x.season)), dr.x + dr.w - 14.0, dr.y + 62.0, 13.0, Theme::text2()); }
        }
        oben += 104.0;
    }
    let er = Rect::new(mr.x, oben, mr.w, mr.y + mr.h - oben);
    ui.card_titled(er, t("ui.duell.letzte"), gc);
    let l = c.world.clubs[g].league;
    let mut fx: Vec<crate::world::Fixture> = c.world.leagues[l].fixtures.iter().filter(|f| f.hg >= 0 && (f.h == g || f.a == g)).cloned().collect();
    fx.sort_by_key(|f| std::cmp::Reverse(f.day));
    let mut siege = 0;
    for (i, f) in fx.iter().take(5).enumerate() {
        let y = er.y + 70.0 + i as f32 * 26.0;
        if y > er.y + er.h - 8.0 { break; }
        let heim = f.h == g;
        let (gg, ga) = if heim { (f.hg, f.ag) } else { (f.ag, f.hg) };
        if gg > ga { siege += 1; }
        let geg = if heim { f.a } else { f.h };
        let col = if gg > ga { Theme::gut() } else if gg == ga { Theme::achtung() } else { Theme::problem() };
        wo_streifen(c, Wo::Liga(l), er.x + 4.0, y - 15.0, 21.0);
        rrect(er.x + 14.0, y - 14.0, 40.0, 19.0, 4.0, col);
        ui.text_center(&format!("{gg}:{ga}"), er.x + 34.0, y + 1.0, 13.0, hex(0xffffff));
        ui.club_crest(er.x + 72.0, y - 4.0, 8.0, c.world.club(geg).id, club_color(c, geg).0, &c.world.club(geg).short);
        ui.text(&ui.fit(&format!("{} {}", if heim { t("ui.duell.gegen") } else { "@" }, c.world.club(geg).name), 13.0, er.w - 110.0), er.x + 88.0, y + 1.0, 13.0, Theme::text()); // roh
    }
    // right: the assistant's assessment in his words, then his suggestions to apply
    let rr = Rect::new(r.x + r.w - sw, r.y, sw, r.h);
    ui.card_titled(rr, &crate::tf!("ui.gv.co_titel", c.co_name.clone()), Theme::gold());
    ui.personal_kopf(rr.x + 40.0, rr.y + 86.0, 26.0, &c.club().name, &c.co_name, crate::ui::Rolle::Stab);
    let einschaetzung = c.co_einschaetzung(g, siege.min(fx.len().min(5)), &zeilen);
    let mut y = rr.y + 70.0;
    for satz in &einschaetzung {
        let n = ui.text_passend(&crate::tf!("ui.duell.zitat", satz.clone()), rr.x + 78.0, y, 14.0, rr.w - 92.0, 3, Theme::text());
        y += 10.0 + 19.0 * n as f32;
    }
    y = y.max(rr.y + 130.0) + 6.0;
    draw_rectangle(rr.x + 14.0, y, rr.w - 28.0, 1.0, Theme::kontur());
    ui.text_semi(t("ui.gv.vorschlaege"), rr.x + 14.0, y + 22.0, 13.0, Theme::gedaempft());
    y += 30.0;
    let vs = c.gegner_vorschlaege();
    if vs.is_empty() { ui.paragraph(t("ui.gv.nichts"), rr.x + 14.0, y + 16.0, 14.0, rr.w - 28.0, Theme::text2()); }
    for (text, s) in vs {
        if y > rr.y + rr.h - 70.0 { break; }
        let n = ui.text_passend(&text, rr.x + 14.0, y + 16.0, 13.0, rr.w - 28.0, 3, Theme::text());
        let by = y + 20.0 + 17.0 * n as f32;
        if ui.button(Rect::new(rr.x + 14.0, by, 150.0, 28.0), t("ui.gv.umsetzen"), true) { let m = c.vorschlag_umsetzen(s); v.toast(&m, true); }
        y = by + 40.0;
    }
}
// ================================================================ Vorbereitung (Punkt 14)
/// Friendlies, trips with tournaments and team events: plan them, see them, enter the score of one played in FL27.
pub(super) fn vorbereitung_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    let (bw, bh) = ((cbreite() - 12.0) / 2.0, (hoehe() - seite_oben() - 28.0) / 2.0);
    let felder = [Rect::new(x0() + 4.0, seite_oben(), bw, bh), Rect::new(x0() + 16.0 + bw, seite_oben(), bw, bh), Rect::new(x0() + 4.0, seite_oben() + bh + 12.0, bw, bh), Rect::new(x0() + 16.0 + bw, seite_oben() + bh + 12.0, bw, bh)];
    // dates: friendlies with simulate / play in FL27 (default simulate), trips; results
    let r = felder[0];
    ui.card_titled(r, t("ui.vorb.termine"), Theme::akzent());
    if c.lager_laeuft().is_some() && ui.button(Rect::new(r.x + r.w - 230.0, r.y + 4.0, 220.0, 28.0), t("ui.lager.vorspulen"), true) { match c.lager_vorspulen() { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) } }
    let mut ix: Vec<usize> = (0..c.termine.len()).collect();
    ix.sort_by_key(|&i| (c.termine[i].ergebnis.is_some(), c.termine[i].tag));
    if ix.is_empty() { ui.paragraph(t("ui.vorb.keine_termine"), r.x + 14.0, r.y + 64.0, 15.0, r.w - 28.0, Theme::text2()); }
    let ra = innen(r);
    let sr = bereich(ui, v, ra);
    let mut y = r.y + 50.0 - sr;
    for i in ix {
        let tm = c.termine[i].clone();
        let was = if tm.art == 3 { crate::touren::name(&tm.turnier).to_string() } else if tm.art == 0 && !tm.turnier.is_empty() { format!("{}: {}", crate::touren::name(&tm.turnier), c.world.clubs[tm.gegner].name) } else if tm.art == 2 { crate::vorbereitung::lager_orte().iter().find(|x| x["id"].as_str() == Some(tm.turnier.as_str())).and_then(|x| x["name"].as_str()).unwrap_or("").to_string() } else if tm.art == 0 { crate::tf!("ui.vorb.testspiel_gegen", c.world.clubs[tm.gegner].name) } else { crate::vorbereitung::turniere().iter().find(|x| x["id"].as_str() == Some(tm.turnier.as_str())).and_then(|x| x["name"].as_str()).unwrap_or("").to_string() };
        ui.text(&date::short(c.world.season, tm.tag), r.x + 14.0, y + 20.0, 14.0, Theme::text2());
        ui.text(&ui.fit(&was, 15.0, r.w * 0.42), r.x + 90.0, y + 20.0, 15.0, Theme::text());
        let rx = r.x + r.w * 0.6;
        if let Some(_) = tm.ergebnis { ui.text(&ui.fit(&tm.text, 13.0, r.w * 0.38), rx, y + 20.0, 13.0, Theme::text2()); }
        else if tm.art == 0 && tm.selbst && tm.tag <= c.world.day {
            // played in FL27: the score by hand
            let (a, b) = v.vorb_tore;
            if ui.button(Rect::new(rx, y + 2.0, 26.0, 26.0), "+", false) { v.vorb_tore.0 = (a + 1).min(9); }
            ui.text_center(&format!("{a}:{b}"), rx + 46.0, y + 20.0, 16.0, Theme::text());
            if ui.button(Rect::new(rx + 66.0, y + 2.0, 26.0, 26.0), "+", false) { v.vorb_tore.1 = (b + 1).min(9); }
            if ui.button(Rect::new(rx + 98.0, y + 2.0, r.x + r.w - rx - 112.0, 26.0), t("ui.vorb.eintragen"), true) { c.testspiel_eintragen(i, a, b); v.vorb_tore = (0, 0); }
        } else if tm.art == 0 {
            if let Some(k) = ui.segment(Rect::new(rx, y + 2.0, r.x + r.w - rx - 14.0, 26.0), &[t("ui.vorb.simulieren"), t("ui.vorb.selbst")], tm.selbst as usize) { c.termine[i].selbst = k == 1; c.testspiel_als_spieltag(i); }
        } else { ui.text(t("ui.vorb.geplant"), rx, y + 20.0, 13.0, Theme::gedaempft()); }
        y += 34.0;
    }
    bereich_ende(ra, sr, y);
    // ask for a friendly: a free day, then one of three opponents
    let r = felder[1];
    ui.card_titled(r, t("ui.vorb.anfragen"), Theme::gut());
    let tage = c.freie_tage(5, 1);
    if tage.is_empty() { ui.text(t("ui.vorb.kein_tag"), r.x + 14.0, r.y + 64.0, 15.0, Theme::text2()); } else {
        v.vorb_tag = v.vorb_tag.min(tage.len() - 1);
        let namen: Vec<String> = tage.iter().map(|d| date::short(c.world.season, *d)).collect();
        let nr: Vec<&str> = namen.iter().map(|s| s.as_str()).collect();
        if let Some(k) = ui.segment(Rect::new(r.x + 14.0, r.y + 48.0, r.w - 28.0, 30.0), &nr, v.vorb_tag) { v.vorb_tag = k; }
        ui.text(t("ui.vorb.abstand"), r.x + 14.0, r.y + 100.0, 13.0, Theme::gedaempft());
        for (k, g) in c.testspiel_gegner().into_iter().enumerate() {
            let b = Rect::new(r.x + 14.0, r.y + 114.0 + k as f32 * 42.0, r.w - 28.0, 36.0);
            let label = crate::tf!("ui.vorb.gegner_zeile", c.world.clubs[g].name, stufe_wort(crate::mensch::kaderstaerke(&c.world, g)));
            if ui.button(b, &label, false) { match c.testspiel_anfragen(g, tage[v.vorb_tag]) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) } }
        }
    }
    // trips with a small tournament (turniere.toml: real and invented names)
    let r = felder[2];
    ui.card_titled(r, t("ui.vorb.reisen"), Theme::gold());
    if let Some(k) = ui.segment(Rect::new(r.x + r.w - 330.0, r.y + 6.0, 316.0, 26.0), &[t("ui.vorb.reisen"), t("ui.lager.titel")], v.lager_reiter as usize) { v.lager_reiter = k as u8; }
    if v.lager_reiter == 1 { lager_karte(ui, v, c, r); } else {
    let mut y = r.y + 50.0;
    // open invitations first (touren.rs), answered in the inbox
    for x in c.touren.iter().filter(|x| x.stand < 2 && x.verein == c.own) {
        if y + 40.0 > r.y + r.h - 6.0 { break; }
        ui.text_semi(&ui.fit(crate::touren::name(&x.id), 15.0, r.w * 0.55), r.x + 14.0, y + 16.0, 15.0, Theme::text());
        ui.text(&ui.fit(&format!("{} · {}", date::long(x.season, x.tage[0]), money(x.antritt)), 12.0, r.w * 0.62), r.x + 14.0, y + 33.0, 12.0, Theme::text2());
        ui.text_right(t(if x.stand == 0 { "ui.tour.im_posteingang" } else { "ui.vorb.geplant" }), r.x + r.w - 14.0, y + 22.0, 13.0, Theme::gold_text());
        y += 42.0;
    }
    for tu in crate::vorbereitung::turniere() {
        // these come as invitations with a fixed plan
        if c.feature("touren") && matches!(tu["id"].as_str(), Some("asien_tour" | "usa_tour" | "emirates_cup" | "gamper")) { continue; } // roh
        if y + 40.0 > r.y + r.h - 6.0 { break; }
        let id = tu["id"].as_str().unwrap_or("");
        let tage = tu["tage"].as_u64().unwrap_or(5) as u32;
        let kennz = if tu["echt"].as_bool().unwrap_or(false) { t("ui.vorb.echt") } else { t("ui.vorb.erfunden") };
        ui.text(&ui.fit(tu["name"].as_str().unwrap_or(id), 15.0, r.w * 0.55), r.x + 14.0, y + 16.0, 15.0, Theme::text());
        ui.text(&ui.fit(&crate::tf!("ui.vorb.reise_zeile", kennz, tu["region"].as_str().unwrap_or(""), tage, tu["teams"].as_u64().unwrap_or(4), money(tu["kosten"].as_f64().unwrap_or(0.0))), 12.0, r.w * 0.62), r.x + 14.0, y + 33.0, 12.0, Theme::text2());
        if ui.button(Rect::new(r.x + r.w - 124.0, y + 4.0, 110.0, 30.0), t("ui.vorb.buchen"), false) {
            match c.freie_tage(1, tage).first() { Some(&d) => match c.reise_buchen(id, d) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }, None => v.toast(t("ui.vorb.kein_tag"), false) }
        }
        y += 42.0;
    }
    }
    // team events
    let r = felder[3];
    ui.card_titled(r, t("ui.vorb.teamevents"), hex(0xa78bfa));
    ui.text(&crate::tf!("ui.vorb.summand", format!("{:+.1}", c.event_summand())), r.x + 14.0, r.y + 58.0, 13.0, Theme::gedaempft());
    let abs = c.abs();
    let mut y = r.y + 70.0;
    for e in crate::vorbereitung::events() {
        if y + 40.0 > r.y + r.h - 6.0 { break; }
        let id = e["id"].as_str().unwrap_or("");
        let frei = c.teamevents.iter().find(|x| x.0 == id).map(|x| x.1 + e["sperre"].as_u64().unwrap_or(30) as u32).unwrap_or(0);
        ui.text(t(&format!("ui.vorb.event.{id}")), r.x + 14.0, y + 16.0, 15.0, Theme::text());
        let zeile = if abs < frei { crate::tf!("ui.vorb.event_gesperrt", frei - abs) } else { crate::tf!("ui.vorb.event_zeile", money(e["kosten"].as_f64().unwrap_or(0.0)), format!("{:.0}", e["teamgeist"].as_f64().unwrap_or(0.0))) };
        ui.text(&ui.fit(&zeile, 12.0, r.w * 0.6), r.x + 14.0, y + 33.0, 12.0, Theme::text2());
        if abs >= frei && ui.button(Rect::new(r.x + r.w - 124.0, y + 4.0, 110.0, 30.0), t("ui.vorb.ausrichten"), false) {
            match c.teamevent(id) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
        }
        y += 42.0;
    }
}


/// Training camps (Konzept Teil 4): the places that fit now with costs, the length, booking on the next free days.
fn lager_karte(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect) {
    use crate::inhalt::t;
    let laengen = [3u32, 5, 7, 10];
    let namen: Vec<String> = laengen.iter().map(|n| crate::tf!("ui.lager.tage", n)).collect();
    let nr: Vec<&str> = namen.iter().map(|s| s.as_str()).collect();
    let sel = laengen.iter().position(|&n| n == v.lager_tage).unwrap_or(2);
    if let Some(k) = ui.segment(Rect::new(r.x + 14.0, r.y + 44.0, r.w - 28.0, 28.0), &nr, sel) { v.lager_tage = laengen[k]; }
    let tage = laengen[sel];
    let mut y = r.y + 82.0;
    let orte = c.lager_passend();
    if orte.is_empty() { ui.text(t("ui.lager.keine"), r.x + 14.0, y + 16.0, 15.0, Theme::text2()); }
    for o in orte {
        if y + 40.0 > r.y + r.h - 6.0 { break; }
        let id = o["id"].as_str().unwrap_or("");
        ui.text(&ui.fit(o["name"].as_str().unwrap_or(id), 15.0, r.w * 0.58), r.x + 14.0, y + 16.0, 15.0, Theme::text());
        let klima = t(&format!("ui.lager.klima.{}", o["klima"].as_str().unwrap_or("mild")));
        let zeile = crate::tf!("ui.lager.zeile", klima, o["plaetze"].as_u64().unwrap_or(3), o["ruhe"].as_u64().unwrap_or(3), money(c.lager_kosten(id, tage)));
        ui.text(&ui.fit(&zeile, 12.0, r.w * 0.62), r.x + 14.0, y + 33.0, 12.0, Theme::text2());
        if ui.button(Rect::new(r.x + r.w - 124.0, y + 4.0, 110.0, 30.0), t("ui.vorb.buchen"), false) {
            match c.freie_tage(1, tage).first() { Some(&d) => match c.lager_buchen(id, d, tage) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }, None => v.toast(t("ui.vorb.kein_tag"), false) }
        }
        y += 42.0;
    }
}
