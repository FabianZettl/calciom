use super::*;

/// Nationalteams › Teams (Fabian 26.11.: own menu group, built like the club page): the nations on the left, the chosen
/// one on the right with its stadium, coach and squad.
pub(super) fn nationalteams_seite(ui: &mut Ui, v: &mut View, c: &mut Career) { nation_seite(ui, v, c, false) }
/// U21 › Teams: the same for the U21 squads.
pub(super) fn u21_seite(ui: &mut Ui, v: &mut View, c: &mut Career) { nation_seite(ui, v, c, true) }

/// The U21 coach of a nation: an invented name from the nation's own players (first name of one, surname of another),
/// fixed per nation.
fn u21_trainer(c: &Career, n: u16) -> String {
    let namen: Vec<&str> = c.world.players.iter().filter(|p| p.nat == n).map(|p| p.name.as_str()).filter(|x| x.contains(' ')).collect();
    if namen.len() < 2 { return String::new(); }
    let a = namen[(n as usize * 7) % namen.len()].split_whitespace().next().unwrap_or("");
    let b = namen[(n as usize * 13 + 5) % namen.len()].split_whitespace().last().unwrap_or("");
    format!("{a} {b}")
}

/// The competitions of the A teams (or the U21): from nationalwettbewerbe.toml, the tournaments and the Nations League.
fn wettbewerbe(u21: bool) -> Vec<serde_json::Value> {
    crate::regeln::wert("nationalwettbewerbe", crate::id("wettbewerb")).as_array().cloned().unwrap_or_default().into_iter().filter(|w| {
        let kz = w["kuerzel"].as_str().unwrap_or("");
        let jung = kz.starts_with(crate::id("u2")) || kz == "olympia";
        let fmt = w["format"].as_str().unwrap_or("");
        jung == u21 && (fmt == "gruppen_ko" || kz == "nations_league")
    }).collect()
}

/// Nationalteams › Wettbewerbe (and the same for the U21): a dropdown with the tournaments; the next edition with its
/// groups once drawn (or the teams it would take today), and the winners so far. The Nations League shows its groups.
pub(super) fn nt_wettbewerbe(ui: &mut Ui, v: &mut View, c: &mut Career, u21: bool) {
    let t = crate::inhalt::t;
    let liste = wettbewerbe(u21);
    if liste.is_empty() { return; }
    let k = u21 as usize;
    let wahl = v.nt_wb[k].min(liste.len() - 1);
    let kz = liste[wahl]["kuerzel"].as_str().unwrap_or("");
    let mut lk = wettbewerb_look(c, &format!("NT_{kz}"), 9, "");
    seite_an(&mut lk);
    let _ = wettbewerb_banner(ui, Rect::new(x0() + 4.0, seite_oben(), cbreite(), 46.0), &lk, None, liste[wahl]["name"].as_str().unwrap_or(""));
    let felder = vec![Auswahl { r: Rect::new(x0() + cbreite() - 430.0, seite_oben() + 5.0, 420.0, 36.0), titel: t("zentrale.wettbewerbe").into(), items: liste.iter().map(|w| w["name"].as_str().unwrap_or("").to_string()).collect(), sel: wahl }];
    if let Some((_, i)) = auswahl_vorher(ui, v, &felder) { v.nt_wb[k] = i; }
    let w = liste[v.nt_wb[k].min(liste.len() - 1)].clone();
    let name = w["name"].as_str().unwrap_or("").to_string();
    let kz = w["kuerzel"].as_str().unwrap_or("");
    let top = seite_oben() + 54.0;
    if kz == "nations_league" { nl_seite(ui, v, c, top); auswahl_zeichnen(ui, v, &felder); return; }
    let h = hoehe() - top - 16.0;
    let lw = cbreite() * 0.62;
    let (l, r) = (Rect::new(x0() + 4.0, top, lw, h), Rect::new(x0() + lw + 16.0, top, cbreite() - lw - 12.0, h));
    // the next edition
    let (jahr, _, _) = crate::date::ymd(c.world.season, c.world.day);
    let (erst, rh) = (w["erstes_jahr"].as_i64().unwrap_or(0) as i32, w["rhythmus"].as_i64().unwrap_or(4).max(1) as i32);
    let mut j = erst.max(jahr);
    while (j - erst) % rh != 0 { j += 1; }
    if c.world.turniere.iter().any(|x| x.jahr == j && x.name == name) { j += rh; }
    let vb = w["verband"].as_str().unwrap_or("FIFA").to_string(); // roh
    let teams = w["teams"].as_u64().unwrap_or(16) as usize;
    ui.card_titled(l, &crate::tf!("ui.nt.wb_naechste", name.clone(), j), Theme::akzent());
    ui.text(&crate::tf!("ui.nt.wb_fakten", vb.clone(), teams, rh), l.x + 16.0, l.y + 62.0, 14.0, Theme::text2());
    let eigene: Vec<u16> = c.squad().into_iter().map(|p| c.world.players[p].nat).collect();
    let gruppen: Option<Vec<Vec<u16>>> = c.world.turnier_lose.iter().find(|x| x.0 == name && x.1 == j).map(|x| x.2.clone());
    let nat_zeile = |ui: &Ui, n: u16, x: f32, y: f32, w: f32| {
        if eigene.contains(&n) { rrect(x - 4.0, y - 16.0, w, 22.0, 5.0, alpha(Theme::akzent(), 0.16)); }
        ui.text(&ui.fit(&crate::nationen::name_anzeige(&c.world, n), 14.0, w - 10.0), x, y, 14.0, Theme::text());
    };
    match gruppen {
        Some(g) => {
            // the drawn groups, four columns
            let sp = 4usize;
            let gw = (l.w - 32.0) / sp as f32;
            for (i, gr) in g.iter().enumerate() {
                let (gx, gy) = (l.x + 16.0 + (i % sp) as f32 * gw, l.y + 96.0 + (i / sp) as f32 * 118.0);
                if gy > l.y + l.h - 100.0 { break; }
                ui.text_semi(&crate::tf!("ui.nt.gruppe_kurz", ((b'A' + i as u8) as char).to_string()), gx, gy, 13.0, Theme::akzent());
                for (z, &n) in gr.iter().enumerate() { nat_zeile(ui, n, gx, gy + 22.0 + z as f32 * 22.0, gw - 8.0); }
            }
        }
        None => {
            // not drawn yet: who would be there today, by ranking (A) or by the U21 squads' strength
            ui.paragraph(t("ui.nt.wb_noch_nicht"), l.x + 16.0, l.y + 92.0, 14.0, l.w - 32.0, Theme::text2());
            let mut nats: Vec<(u16, f32)> = c.world.nationalteams.iter().map(|x| x.nat).filter(|&n| (vb == "FIFA" || crate::nationalteams::verband(n) == vb) && !crate::nationen::name(&c.world, n).is_empty()).map(|n| (n, if u21 { u21_staerke(c, n) } else { c.world.fifa_punkte(n) })).collect();
            nats.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            nats.truncate(teams);
            let sp = 3usize;
            let zeilen = nats.len().div_ceil(sp).max(1);
            let cw = (l.w - 32.0) / sp as f32;
            for (i, (n, _)) in nats.iter().enumerate() {
                let (x, y) = (l.x + 16.0 + (i / zeilen) as f32 * cw, l.y + 140.0 + (i % zeilen) as f32 * 22.0);
                if y > l.y + l.h - 10.0 { continue; }
                ui.text(&format!("{}.", i + 1), x, y, 12.0, Theme::gedaempft());
                nat_zeile(ui, *n, x + 30.0, y, cw - 36.0);
            }
        }
    }
    if u21 { ui.paragraph(t("ui.nt.u21_noch_nicht_gespielt"), l.x + 16.0, l.y + l.h - 30.0, 13.0, l.w - 32.0, Theme::gedaempft()); }
    // the winners so far
    ui.card_titled(r, t("ui.nt.geschichte"), Theme::gold());
    let mut y = r.y + 62.0;
    let sieger: Vec<_> = c.world.turniere.iter().rev().filter(|x| x.name == name).collect();
    if sieger.is_empty() { ui.text(t("ui.cup.keine"), r.x + 16.0, y, 14.0, Theme::gedaempft()); }
    for x in sieger {
        if y > r.y + r.h - 12.0 { break; }
        ui.text_semi(&format!("{}", x.jahr), r.x + 16.0, y, 14.0, Theme::akzent());
        ui.text(&ui.fit(&crate::nationen::name_anzeige(&c.world, x.sieger), 14.0, r.w * 0.45), r.x + 70.0, y, 14.0, Theme::text());
        if x.zweiter > 0 { ui.text(&ui.fit(&crate::tf!("ui.nt.wb_finale_gegen", crate::nationen::name_anzeige(&c.world, x.zweiter)), 12.0, r.w * 0.4), r.x + r.w * 0.58, y, 12.0, Theme::text2()); }
        y += 24.0;
    }
    auswahl_zeichnen(ui, v, &felder);
}
/// The strength of a nation's U21 squad: the mean of its best eleven.
fn u21_staerke(c: &Career, n: u16) -> f32 {
    let Some(t) = c.world.nationalteams.iter().find(|x| x.nat == n) else { return 0.0 };
    let mut o: Vec<f32> = t.u21.iter().map(|&p| c.world.players[p].ovr).collect();
    o.sort_by(|a, b| b.partial_cmp(a).unwrap());
    o.iter().take(11).sum::<f32>() / 11.0f32.min(o.len().max(1) as f32)
}

/// Nationalteams › Länder, built like the club page (Fabian 23.11.): the ranking on the left, on the right the nation's
/// hero with facts, the coach and his philosophy, titles and the squad by lines.
fn nation_seite(ui: &mut Ui, v: &mut View, c: &mut Career, u21: bool) {
    let t = crate::inhalt::t;
    let h = hoehe() - seite_oben() - 16.0;
    let lw = (cbreite() * 0.30).max(280.0);
    let l = Rect::new(x0() + 4.0, seite_oben(), lw, h);
    let r = Rect::new(x0() + lw + 16.0, seite_oben(), cbreite() - lw - 12.0, h);
    // every nation with enough players, also before the first international break (then ranked by strength)
    let mut zahl: std::collections::HashMap<u16, usize> = Default::default();
    for p in &c.world.players { if p.nat > 0 && p.team != -2 { *zahl.entry(p.nat).or_default() += 1; } }
    let mut nats: Vec<u16> = zahl.into_iter().filter(|&(n, k)| k >= 16 || c.world.nationalteams.iter().any(|x| x.nat == n)).map(|x| x.0).filter(|&n| !crate::nationen::name(&c.world, n).is_empty()).collect();
    let punkte: std::collections::HashMap<u16, f32> = nats.iter().map(|&n| (n, c.world.fifa_punkte(n))).collect();
    nats.sort_by(|a, b| punkte[b].partial_cmp(&punkte[a]).unwrap());
    // the world rank before filtering, then grouped by confederation and sorted by strength or name (Fabian 23.11.)
    let weltrang: std::collections::HashMap<u16, usize> = nats.iter().enumerate().map(|(i, &n)| (n, i + 1)).collect();
    const VERBAENDE: [&str; 6] = ["UEFA", "CONMEBOL", "CONCACAF", "CAF", "AFC", "OFC"]; // roh
    ui.card_titled(l, t("ui.nt.rangliste"), Theme::gold());
    let alle = t("ui.wort.alle");
    let vt: Vec<&str> = std::iter::once(alle).chain(VERBAENDE.iter().copied()).collect();
    if let Some(i) = ui.segment(Rect::new(l.x + 8.0, l.y + 44.0, l.w - 16.0, 28.0), &vt, v.nt_verband) { v.nt_verband = i; v.nt_scroll = 0; }
    if let Some(i) = ui.segment(Rect::new(l.x + 8.0, l.y + 78.0, l.w - 16.0, 28.0), &[t("ui.nt.sort_staerke"), t("ui.nt.sort_name")], v.nt_sort) { v.nt_sort = i; }
    if v.nt_verband > 0 { nats.retain(|&n| crate::nationalteams::verband(n) == VERBAENDE[v.nt_verband - 1]); }
    if v.nt_sort == 1 { nats.sort_by_cached_key(|&n| crate::nationen::name_anzeige(&c.world, n)); }
    let l = Rect::new(l.x, l.y + 68.0, l.w, l.h - 68.0);
    if nats.is_empty() { ui.paragraph(t("ui.nt.noch_keine"), l.x + 14.0, l.y + 60.0, 14.0, l.w - 28.0, Theme::text2()); return; }
    if nats.is_empty() { return; }
    let wahl = v.nt_wahl.filter(|n| nats.contains(n)).unwrap_or_else(|| { let e = c.world.land_nat(c.league()); if nats.contains(&e) { e } else { nats[0] } });
    let platz = ((l.h - 60.0) / 26.0).max(1.0) as usize;
    let (vor, rad) = (v.nt_scroll, crate::controller::rollt(ui, l));
    if rad != 0.0 { v.nt_scroll = (v.nt_scroll as i32 - rad.signum() as i32 * 3).clamp(0, nats.len().saturating_sub(platz) as i32) as usize; }
    crate::controller::liste(ui, l, vor, v.nt_scroll, nats.len(), platz);
    for (i, &n) in nats.iter().enumerate().skip(v.nt_scroll).take(platz) {
        let rr = Rect::new(l.x + 6.0, l.y + 48.0 + (i - v.nt_scroll) as f32 * 26.0, l.w - 12.0, 24.0);
        if n == wahl { rrect(rr.x, rr.y, rr.w, rr.h, 6.0, alpha(Theme::akzent(), 0.16)); } else if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 6.0, Theme::erhoehung()); }
        ui.text(&format!("{}.", weltrang[&n]), rr.x + 6.0, rr.y + 17.0, 13.0, Theme::gedaempft());
        ui.text(&ui.fit(&crate::nationen::name_anzeige(&c.world, n), 14.0, rr.w * 0.6), rr.x + 44.0, rr.y + 17.0, 14.0, Theme::text());
        ui.text_right(&format!("{:.0}", punkte[&n]), rr.x + rr.w - 8.0, rr.y + 17.0, 13.0, Theme::text2());
        if ui.hit(rr) { v.nt_wahl = Some(n); }
    }
    // the hero in a colour of the nation's own (no flag data yet: fixed from its number)
    ui.card(r);
    let farbe = macroquad::color::hsl_to_rgb((wahl as f32 * 0.137).fract(), 0.55, 0.32);
    let hero = Rect::new(r.x, r.y, r.w, 170.0);
    // the home ground of the national team, like the club page (Wikidata: the team's home venue)
    let bild = ui.stadion_bild(hero, 0xFFFF_0000 | wahl as u32, &format!("{} national football team", crate::nationen::englisch(&crate::nationen::name(&c.world, wahl)))); // roh
    gradient_h(hero.x, hero.y, hero.w, hero.h, alpha(farbe, if bild { 0.96 } else { 1.0 }), alpha(farbe, if bild { 0.25 } else { 0.7 }));
    let weiss = hex(0xffffff);
    let name = crate::nationen::name_anzeige(&c.world, wahl);
    let rang = weltrang[&wahl];
    let titel_name = if u21 { crate::tf!("ui.nt.u21_name", name.clone()) } else { name.clone() };
    ui.title(&ui.fit(&titel_name, 36.0, hero.w - 40.0), hero.x + 24.0, hero.y + 62.0, 36.0, weiss);
    let team = c.world.nationalteams.iter().find(|x| x.nat == wahl).cloned().unwrap_or_default();
    ui.text(&crate::tf!("ui.nt.held_zeile", crate::nationalteams::verband(wahl), rang, format!("{:.0}", c.world.fifa_punkte(wahl)), stufe_wort(c.world.nat_staerke(wahl))), hero.x + 24.0, hero.y + 92.0, 17.0, alpha(weiss, 0.9));
    let titel = c.world.turniere.iter().filter(|x| x.sieger == wahl).count();
    let chips = [crate::tf!("ui.nt.chip_bilanz", team.spiele, team.siege, team.remis, team.spiele.saturating_sub(team.siege + team.remis)), crate::tf!("ui.nt.chip_titel", titel), crate::tf!("ui.nt.chip_kader", if u21 { team.u21.len() } else { team.kader.len() })];
    let mut cx = hero.x + 24.0;
    for ch in chips { let w = ui.measure(&ch, 14.0) + 20.0; rrect(cx, hero.y + 114.0, w, 26.0, 13.0, alpha(BLACK, 0.35)); ui.text(&ch, cx + 10.0, hero.y + 132.0, 14.0, weiss); cx += w + 8.0; }
    let sp = r.w * 0.42;
    let links = Rect::new(r.x + 16.0, hero.y + hero.h + 14.0, sp - 24.0, r.h - hero.h - 24.0);
    let rechts = Rect::new(r.x + sp + 8.0, hero.y + hero.h + 14.0, r.w - sp - 22.0, r.h - hero.h - 24.0);
    // the coach and what he looks for (Teil 2.2)
    let tr = crate::nationalteams::trainer(&c.world, wahl);
    let mut y = links.y;
    ui.text_semi(&t(if u21 { "ui.nt.u21_trainer" } else { "ui.verein.trainer" }).to_uppercase(), links.x, y + 12.0, 13.0, Theme::akzent());
    let tn = if u21 { u21_trainer(c, wahl) } else { tr.name.clone() };
    ui.text_semi(if tn.is_empty() { t("ui.nt.trainer_unbekannt") } else { &tn }, links.x, y + 36.0, 16.0, Theme::text());
    y += 50.0;
    if u21 { y = ui.paragraph(t("ui.nt.u21_philosophie"), links.x, y + 12.0, 13.0, links.w, Theme::text2()); }
    for (k, w) in if u21 { vec![] } else { vec![("treue", tr.treue), ("form", tr.form), ("spielzeit", tr.spielzeit), ("jugend", tr.jugend), ("liga", tr.liga), ("disziplin", tr.disziplin)] } { // roh
        ui.text(t(&format!("ui.nt.phil.{k}")), links.x, y + 12.0, 13.0, Theme::text2());
        ui.bar(links.x + links.w * 0.45, y + 4.0, links.w * 0.55, 8.0, w, Theme::akzent());
        y += 22.0;
    }
    y += 12.0;
    ui.text_semi(&t("ui.nt.geschichte").to_uppercase(), links.x, y + 12.0, 13.0, Theme::akzent());
    y += 30.0;
    let erfolge: Vec<_> = c.world.turniere.iter().rev().filter(|x| x.sieger == wahl || x.zweiter == wahl).collect();
    if erfolge.is_empty() { ui.text(t("ui.cup.keine"), links.x, y + 6.0, 14.0, Theme::gedaempft()); }
    for x in erfolge { if y > links.y + links.h - 20.0 { break; } ui.text(&ui.fit(&crate::tf!(if x.sieger == wahl { "ui.nt.erfolg_sieg" } else { "ui.nt.erfolg_finale" }, x.jahr, x.name.clone()), 14.0, links.w), links.x, y + 6.0, 14.0, Theme::text()); y += 20.0; }
    // the squad by lines, own players marked; a click opens the profile
    ui.text_semi(&t("ui.nt.aktueller_kader").to_uppercase(), rechts.x, rechts.y + 12.0, 13.0, Theme::akzent());
    let mut kader = if u21 { team.u21.clone() } else { team.kader.clone() };
    kader.sort_by(|a, b| (part_of(&c.world.players[*a].pos), -(c.world.players[*a].ovr as i32)).cmp(&(part_of(&c.world.players[*b].pos), -(c.world.players[*b].ovr as i32))));
    if kader.is_empty() { ui.paragraph(t("ui.nt.kein_kader"), rechts.x, rechts.y + 40.0, 14.0, rechts.w, Theme::text2()); }
    // column heads, and a gap with the line's name between keepers, defence, midfield and attack
    if !kader.is_empty() {
        ui.text(t("ui.wort.gross_name"), rechts.x + 80.0, rechts.y + 40.0, 12.0, Theme::gedaempft());
        ui.text(t("ui.wort.gross_verein"), rechts.x + rechts.w * 0.52, rechts.y + 40.0, 12.0, Theme::gedaempft());
        ui.text_right(t("ui.nt.spiele_kurz"), rechts.x + rechts.w - 44.0, rechts.y + 40.0, 12.0, Theme::gedaempft());
    }
    let ra = Rect::new(rechts.x - 6.0, rechts.y + 46.0, rechts.w + 12.0, rechts.h - 46.0);
    let sr = bereich(ui, v, ra);
    let mut yy = rechts.y + 48.0 - sr;
    let mut klick = None;
    let mut teil_vor = usize::MAX;
    for p in kader {
        let pl = &c.world.players[p];
        let teil = part_of(&pl.pos) as usize;
        if teil != teil_vor { if teil_vor != usize::MAX { yy += 6.0; } draw_rectangle(rechts.x, yy, rechts.w, 1.0, Theme::kontur()); yy += 4.0; teil_vor = teil; }
        let rr = Rect::new(rechts.x, yy, rechts.w, 24.0);
        if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, Theme::erhoehung()); }
        ui.pos_tag(rr.x + 4.0, rr.y + 12.0, pos_de(&pl.pos));
        let eigen = pl.team == c.own as i32;
        ui.player_photo(rr.x + 62.0, rr.y + 12.0, 10.5, pl.id, &pl.name);
        ui.text(&ui.fit(&pl.name, 14.0, rr.w * 0.52 - 88.0), rr.x + 80.0, rr.y + 17.0, 14.0, if eigen { Theme::gold_text() } else { Theme::text() });
        let club = if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { String::new() };
        ui.text(&ui.fit(&club, 13.0, rr.w * 0.3), rr.x + rr.w * 0.52, rr.y + 17.0, 13.0, Theme::text2());
        ui.text_right(&format!("{}", pl.profil.laenderspiele), rr.x + rr.w - 44.0, rr.y + 17.0, 13.0, Theme::text2());
        ui.pill(rr.x + rr.w - 18.0, rr.y + 12.0, crate::wertung::anzeige(pl), 30.0);
        if ui.hit(rr) { klick = Some(p); }
        yy += 26.0;
    }
    bereich_ende(ra, sr, yy);
    if let Some(p) = klick { v.modal = Modal::Player(p); }
}

/// The Nations League (Fabian 24.11.): every group of the chosen league with its table and the results by matchday;
/// nations with our players marked, their squad of the last window as faces.
fn nl_seite(ui: &mut Ui, v: &mut View, c: &mut Career, top: f32) {
    use crate::inhalt::t;
    let r = Rect::new(x0() + 4.0, top, cbreite(), hoehe() - top - 16.0);
    if c.world.nl.is_empty() { ui.card_titled(r, t("ui.nl.seite"), Theme::akzent()); ui.text(t("ui.nl.noch_nicht"), r.x + 16.0, r.y + 64.0, 15.0, Theme::text2()); return; }
    let ligen = ["A", "B", "C", "D"];
    let n_ligen = c.world.nl.iter().map(|g| g.liga as usize + 1).max().unwrap_or(1);
    let refs: Vec<String> = (0..n_ligen).map(|k| crate::tf!("ui.nl.liga", ligen[k])).collect();
    let rr: Vec<&str> = refs.iter().map(|x| x.as_str()).collect();
    let wahl = v.nt_verband.min(n_ligen - 1);
    if let Some(k) = ui.segment(Rect::new(r.x, r.y, 120.0 * n_ligen as f32, 34.0), &rr, wahl) { v.nt_verband = k; }
    let eigene: Vec<u16> = c.squad().into_iter().map(|p| c.world.players[p].nat).collect();
    let gruppen: Vec<crate::nationalteams::NlGruppe> = c.world.nl.iter().filter(|g| g.liga as usize == wahl).cloned().collect();
    let sp = 2usize;
    let gw = (r.w - 12.0) / sp as f32;
    let gh = ((r.h - 50.0) / gruppen.len().div_ceil(sp).max(1) as f32 - 12.0).max(150.0);
    for (k, g) in gruppen.iter().enumerate() {
        let gr = Rect::new(r.x + (k % sp) as f32 * (gw + 12.0), r.y + 46.0 + (k / sp) as f32 * (gh + 12.0), gw, gh);
        if gr.y > r.y + r.h { break; }
        ui.card_titled(gr, &crate::tf!("ui.nl.gruppe", ligen[wahl], k + 1), Theme::akzent());
        let tab = c.world.nl_tabelle(g);
        for (i, row) in tab.iter().enumerate() {
            let y = gr.y + 64.0 + i as f32 * 24.0;
            if eigene.contains(&row.0) { rrect(gr.x + 8.0, y - 17.0, gr.w * 0.55, 22.0, 5.0, alpha(Theme::akzent(), 0.16)); }
            ui.text(&format!("{}. {}", i + 1, crate::nationen::name_anzeige(&c.world, row.0)), gr.x + 16.0, y, 14.0, Theme::text());
            ui.text_right(&format!("{}  {}:{}  {}", row.1, row.5, row.6, row.7), gr.x + gr.w * 0.55, y, 14.0, Theme::text2());
        }
        // the results, newest matchday first
        let mut gespielt: Vec<&crate::nationalteams::NlSpiel> = g.spiele.iter().filter(|x| x.hg >= 0).collect();
        gespielt.sort_by_key(|x| std::cmp::Reverse(x.runde));
        for (i, x) in gespielt.iter().take(((gh - 70.0) / 20.0) as usize).enumerate() {
            let y = gr.y + 64.0 + i as f32 * 20.0;
            let kurz = |n: u16| crate::nationen::name_anzeige(&c.world, n).chars().take(12).collect::<String>();
            ui.text(&ui.fit(&format!("{}. {} {}:{} {}", x.runde + 1, kurz(x.h), x.hg, x.ag, kurz(x.a)), 12.0, gr.w * 0.42), gr.x + gr.w * 0.57, y, 12.0, Theme::text2());
        }
    }
}
