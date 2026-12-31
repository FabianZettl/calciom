use super::*;

pub(super) fn ranglisten(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    // every league has its rankings (Fabian 22.11.): country and league chosen in the banner like on the table page
    // leagues, cups and European competitions alike (Fabian 24.11.): a cup is 1000 + its index
    let gruppen: Vec<(String, Vec<usize>)> = crate::pages::wettbewerb_gruppen(c);
    let gueltig = |x: usize| if x >= 1000 { x - 1000 < c.world.cups.len() } else { x < c.world.leagues.len() };
    let l = v.table_league.filter(|&x| gueltig(x)).unwrap_or(c.liga_vorgabe());
    let felder = crate::pages::wettbewerb_felder(c, &gruppen, l, Rect::new(x0() + 4.0 + cbreite() - 480.0, seite_oben() - 40.0, 470.0, 36.0));
    if let Some((f, i)) = crate::pages::auswahl_vorher(ui, v, &felder) { v.table_league = Some(crate::pages::wahl_umsetzen(&gruppen, l, f, i)); }
    let l = v.table_league.filter(|&x| gueltig(x)).unwrap_or(c.liga_vorgabe());
    let wo = if l >= 1000 { Wo::Pokal(l - 1000) } else { Wo::Liga(l) };
    let mut lk = crate::pages::wo_look(c, wo);
    seite_an(&mut lk);
    let name = match wo { Wo::Liga(x) => c.world.leagues[x].anzeige(), Wo::Pokal(x) => c.world.cups[x].name.clone() };
    let _ = crate::pages::wettbewerb_banner(ui, Rect::new(x0() + 4.0, seite_oben() - 44.0, cbreite(), 46.0), &lk, c.comp_cid(wo), &name);
    // amateur clubs of a cup (ids from pokalregeln::AMA on) have no squad here: they stay out of the club lists
    let teams: Vec<usize> = match wo { Wo::Liga(x) => c.world.leagues[x].teams.clone(), Wo::Pokal(x) => c.world.cups[x].teams.iter().copied().filter(|&t| t < crate::pokalregeln::AMA).collect() };
    // only what was scored in this league counts (Fabian 23.11.: youth and U23 games stay out)
    let ls: std::collections::HashMap<usize, crate::world::LigaStat> = c.world.players.iter().enumerate().filter_map(|(p, pl)| pl.profil.ligen.iter().find(|x| x.l as usize == l).map(|x| (p, x.clone()))).collect();
    let mut alle: Vec<usize> = ls.keys().copied().collect();
    alle.sort_unstable();
    let (w3, h2) = ((cbreite() - 24.0) / 3.0, (hoehe() - seite_oben() - 36.0) / 2.0);
    let feld = |k: usize| Rect::new(x0() + 4.0 + (k % 3) as f32 * (w3 + 12.0), seite_oben() + 8.0 + (k / 3) as f32 * (h2 + 12.0), w3, h2);
    let kurz = |p: usize| c.world.clubs[c.world.players[p].team.max(0) as usize].short.clone();
    // a ranking card (Fabian 22.11.: more spectacular): the top three as podium cards with photo (players) or crest
    // (clubs), gold/silver/bronze edge and the big value, then the rest as rows with crest
    let mut liste = |ui: &mut Ui, k: usize, titel: &str, farbe: Color, z: Vec<(Option<usize>, usize, String, String)>, satz: String| {
        let r = feld(k);
        ui.card_titled(r, titel, farbe);
        ui.text(&ui.fit(&satz, 14.0, r.w - 28.0), r.x + 14.0, r.y + 56.0, 14.0, Theme::text2());
        let medaille = [hex(0xD4AF37), hex(0xB8C0CC), hex(0xCD7F32)];
        let bw = (r.w - 28.0 - 16.0) / 3.0;
        let bh = 132.0;
        for (j, (sp, club, name, wert)) in z.iter().take(3).enumerate() {
            // the first in the middle and a little higher, like a podium
            let pos = [1usize, 0, 2][j];
            let hx = r.x + 14.0 + pos as f32 * (bw + 8.0);
            let hy = r.y + 68.0 + if j == 0 { 0.0 } else { 14.0 };
            let hh = bh - if j == 0 { 0.0 } else { 14.0 };
            rrect(hx, hy, bw, hh, 10.0, alpha(medaille[j], 0.16));
            rrect_line(hx, hy, bw, hh, 10.0, medaille[j]);
            // our players stand out (Fabian 24.11.: so we find them)
            if *club == c.own { rrect(hx, hy, bw, hh, 10.0, alpha(Theme::akzent(), 0.14)); rrect_line(hx - 2.0, hy - 2.0, bw + 4.0, hh + 4.0, 11.0, Theme::akzent()); }
            if let Some(p) = *sp {
                let hr = Rect::new(hx, hy, bw, hh);
                if ui.hover(hr) { rrect(hx, hy, bw, hh, 10.0, alpha(Theme::text(), 0.10)); }
                if ui.hit(hr) { v.modal = Modal::Player(p); }
            }
            let cl = &c.world.clubs[*club];
            let mx = hx + bw / 2.0;
            match sp {
                Some(p) => { ui.player_photo(mx, hy + 36.0, 26.0, c.world.players[*p].id, &c.world.players[*p].name); ui.club_crest(mx + 22.0, hy + 54.0, 9.0, cl.id, hex(cl.c1), &cl.short); }
                None => { ui.club_crest(mx, hy + 36.0, 26.0, cl.id, hex(cl.c1), &cl.short); }
            }
            draw_circle(hx + 16.0, hy + 16.0, 11.0, medaille[j]);
            ui.text_center(&format!("{}", j + 1), hx + 16.0, hy + 21.0, 14.0, hex(0x10141c));
            let kurzname = name.split(" (").next().unwrap_or(name);
            ui.text_center(&ui.fit(kurzname, 13.0, bw - 10.0), mx, hy + hh - 30.0, 13.0, Theme::text());
            ui.title(wert, mx - ui.measure_title(wert, 20.0) / 2.0, hy + hh - 8.0, 20.0, medaille[j]);
        }
        let start_y = r.y + 68.0 + bh + 18.0;
        let platz = ((r.y + r.h - start_y) / 24.0).max(0.0) as usize;
        // our best player below the visible rows takes the last row, with his real place
        let eigen_unten = z.iter().enumerate().skip(3 + platz.saturating_sub(1)).find(|(_, x)| x.1 == c.own).map(|(i, _)| i);
        let mut zeilen: Vec<usize> = (3..z.len()).take(platz).collect();
        if let (Some(i), Some(letzte)) = (eigen_unten, zeilen.last_mut()) { if !(3..3 + platz).contains(&i) { *letzte = i; } }
        for (j, &idx) in zeilen.iter().enumerate() {
            let (sp, club, a, b) = &z[idx];
            let y = start_y + j as f32 * 24.0;
            let rr = Rect::new(r.x + 1.0, y - 17.0, r.w - 2.0, 24.0);
            let (t1, t2) = ui.zeile(rr, j, *club == c.own);
            if let Some(p) = *sp {
                if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, alpha(t1, 0.10)); }
                if ui.hit(rr) { v.modal = Modal::Player(p); }
            }
            ui.text(&format!("{}.", idx + 1), r.x + 14.0, y, 14.0, t2);
            let cl = &c.world.clubs[*club];
            ui.club_crest(r.x + 48.0, y - 5.0, 8.0, cl.id, hex(cl.c1), &cl.short);
            let vx = if let Some(p) = *sp { ui.player_photo(r.x + 72.0, y - 5.0, 10.0, c.world.players[p].id, &c.world.players[p].name); 88.0 } else { 62.0 };
            ui.text(&ui.fit(a, 14.0, r.w - vx - 58.0), r.x + vx, y, 14.0, t1);
            ui.text_right(b, r.x + r.w - 14.0, y, 14.0, t1);
        }
    };
    let leer = || t("ui.liga.noch_leer").to_string();
    // no scorers: a league that plays no matches here, or one of which only the results are known, says so
    let ohne_tore = || t(match wo { Wo::Liga(x) if c.world.leagues[x].ohne_spiele() => "ui.liga.tore_beobachtet", Wo::Liga(x) if c.world.leagues[x].fixtures.iter().any(|f| f.hg > 0 || f.ag > 0) => "ui.liga.tore_unbekannt", _ => "ui.liga.noch_leer" }).to_string();
    // scorers and assists
    let mut tore = alle.clone();
    tore.sort_by_key(|&p| std::cmp::Reverse(ls[&p].goals));
    let satz = tore.first().filter(|&&p| ls[&p].goals > 0).map(|&p| crate::tf!("ui.liga.torjaeger_satz", c.world.players[p].name, ls[&p].goals)).unwrap_or_else(ohne_tore);
    liste(ui, 0, t("ui.seiten.torjaeger_der_liga"), Theme::gold(), tore.iter().map(|&p| (Some(p), c.world.players[p].team.max(0) as usize, if ls[&p].st.is_empty() { format!("{} ({})", c.world.players[p].name, kurz(p)) } else { format!("{} ({}) · xG {:.1}", c.world.players[p].name, kurz(p), crate::statistik::get(&ls[&p].st, crate::statistik::XG) as f32 / 1000.0) }, ls[&p].goals.to_string())).collect(), satz);
    let mut vorl = alle.clone();
    vorl.sort_by_key(|&p| std::cmp::Reverse(ls[&p].assists));
    let satz = vorl.first().filter(|&&p| ls[&p].assists > 0).map(|&p| crate::tf!("ui.liga.vorlagen_satz", c.world.players[p].name, ls[&p].assists)).unwrap_or_else(leer);
    liste(ui, 1, t("ui.liga.vorlagen"), Theme::akzent(), vorl.iter().map(|&p| (Some(p), c.world.players[p].team.max(0) as usize, format!("{} ({})", c.world.players[p].name, kurz(p)), ls[&p].assists.to_string())).collect(), satz);
    // grades (at least five)
    let mut noten: Vec<usize> = alle.iter().copied().filter(|&p| ls[&p].rn >= if l >= 1000 { 3 } else { 5 }).collect();
    noten.sort_by(|a, b| ls[b].note().partial_cmp(&ls[a].note()).unwrap());
    let satz = noten.first().map(|&p| crate::tf!("ui.liga.noten_satz", c.world.players[p].name, dez2(ls[&p].note()))).unwrap_or_else(|| t("ui.liga.noten_leer").to_string());
    liste(ui, 2, t("ui.seiten.beste_noten_der_liga"), hex(0xa78bfa), noten.iter().map(|&p| (Some(p), c.world.players[p].team.max(0) as usize, format!("{} ({})", c.world.players[p].name, kurz(p)), dez2(ls[&p].note()))).collect(), satz);
    // clean sheets per club (played league matches without a goal against)
    let fx: Vec<crate::world::Fixture> = match wo { Wo::Liga(x) => c.world.leagues[x].fixtures.clone(), Wo::Pokal(x) => c.world.cups[x].fx.iter().map(|y| y.f.clone()).collect() };
    let mut null: Vec<(usize, usize)> = teams.iter().map(|&t| (t, fx.iter().filter(|f| f.hg >= 0 && ((f.h == t && f.ag == 0) || (f.a == t && f.hg == 0))).count())).collect();
    null.sort_by_key(|x| std::cmp::Reverse(x.1));
    let satz = null.first().filter(|x| x.1 > 0).map(|x| crate::tf!("ui.liga.zu_null_satz", c.world.clubs[x.0].name, x.1)).unwrap_or_else(leer);
    liste(ui, 3, t("ui.liga.zu_null"), Theme::gut(), null.iter().map(|x| (None, x.0, c.world.clubs[x.0].name.clone(), x.1.to_string())).collect(), satz);
    // fair play: fewest yellow cards of the squad (red cards are counted in suspensions, not kept per player)
    let mut fair: Vec<(usize, u32)> = teams.iter().map(|&t| (t, c.world.clubs[t].squad.iter().map(|&p| c.world.players[p].yellow as u32).sum())).collect();
    fair.sort_by_key(|x| x.1);
    let satz = fair.first().map(|x| crate::tf!("ui.liga.fair_satz", c.world.clubs[x.0].name, x.1)).unwrap_or_else(leer);
    liste(ui, 4, t("ui.liga.fairness"), hex(0xf5d90a), fair.iter().map(|x| (None, x.0, c.world.clubs[x.0].name.clone(), x.1.to_string())).collect(), satz);
    // the own club among them: places in every table
    let r = feld(5);
    ui.card_titled(r, &crate::tf!("ui.liga.wir", c.club().name), Theme::verein());
    let pos = |v: &[usize], p: usize| v.iter().position(|&x| x == p).map(|i| i + 1);
    let best = |v: &[usize]| v.iter().copied().filter(|&p| c.world.players[p].team == c.own as i32).next();
    let z = vec![
        (t("ui.liga.bester_torschuetze").to_string(), best(&tore).map(|p| format!("{} · {}.", c.world.players[p].name, pos(&tore, p).unwrap_or(0))).unwrap_or_default()),
        (t("ui.liga.bester_vorbereiter").to_string(), best(&vorl).map(|p| format!("{} · {}.", c.world.players[p].name, pos(&vorl, p).unwrap_or(0))).unwrap_or_default()),
        (t("ui.liga.zu_null").to_string(), null.iter().position(|x| x.0 == c.own).map(|i| format!("{} · {}.", null[i].1, i + 1)).unwrap_or_default()),
        (t("ui.liga.fairness").to_string(), fair.iter().position(|x| x.0 == c.own).map(|i| format!("{} · {}.", fair[i].1, i + 1)).unwrap_or_default()),
    ];
    for (j, (a, b)) in z.iter().enumerate() {
        let y = r.y + 64.0 + j as f32 * 30.0;
        ui.text(a, r.x + 14.0, y, 15.0, Theme::text2());
        ui.text_right(&ui.fit(b, 15.0, r.w * 0.55), r.x + r.w - 14.0, y, 15.0, Theme::text());
    }
    crate::pages::auswahl_zeichnen(ui, v, &felder);
}

pub(super) fn vereine(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // the club's page over the whole width (Fabian 26.12.: no list of clubs beside it): three fields on top lead to a
    // club by country, competition and team, the search in the head line is the other way; below them a hero in the club's
    // colours over its stadium and the open tab (vereinsseite.rs)
    // the triggers walk the tabs and, past either end, on to the other page of this entry, whose switch they would hide
    let rand = [(0, crate::controller::LT), (vereinsseite::REITER.len() - 1, crate::controller::RT)];
    if rand.into_iter().any(|(tab, taste)| v.tab == tab && ui.pad.druck(taste)) { v.go(Page::Vereinswelt); return; }
    v.tab = v.tab.min(vereinsseite::REITER.len() - 1);
    // the fields always show the open club: its league, or a cup chosen here that it plays in
    let mut gruppen = crate::pages::wettbewerb_gruppen(c);
    for g in &mut gruppen { g.1.retain(|&i| !crate::pages::wettbewerb_vereine(c, i).is_empty()); }
    gruppen.retain(|g| !g.1.is_empty());
    let t = v.sel_club.unwrap_or(c.own);
    let wahl = wettbewerb_von(c, v.vereine_liga, t);
    let fb = (cbreite() - 330.0).min(1000.0);
    let fr = Rect::new(x0() + 4.0 + cbreite() - fb, crate::pages::KOPF_H + 12.0, fb, 36.0);
    let mut felder = crate::pages::wettbewerb_felder(c, &gruppen, wahl, Rect::new(fr.x, fr.y, fb * 0.62, fr.h));
    let mut teams = crate::pages::wettbewerb_vereine(c, wahl);
    teams.sort_by_cached_key(|&k| crate::world::falten(&c.world.clubs[k].name));
    felder.push(Auswahl { r: Rect::new(fr.x + fb * 0.62 + 10.0, fr.y, fb * 0.38 - 10.0, fr.h), titel: crate::inhalt::t("ui.vs.team").into(), items: teams.iter().map(|&k| c.world.clubs[k].name.clone()).collect(), sel: teams.iter().position(|&k| k == t).unwrap_or(usize::MAX) });
    if let Some((f, i)) = crate::pages::auswahl_vorher(ui, v, &felder) {
        let neu = if f == 2 { wahl } else { crate::pages::wahl_umsetzen(&gruppen, wahl, f, i) };
        let k = if f == 2 { teams.get(i).copied() } else { verein_fuer(c, neu, t) };
        if let Some(k) = k { v.verein_oeffnen(c, k, v.tab); v.vereine_liga = Some(neu); } // drawn from the next frame on
    }
    tabs(ui, v, &vereinsseite::REITER.map(crate::inhalt::t));
    let r = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let cl = c.world.clubs[t].clone();
    // the club colour for the hero: the first colour, the second when the first is too light for white text, else darkened
    let farbe = { let (a, b) = (club_color(c, t).0, hex(cl.c1)); if crate::ui::kontrast(a, WHITE) >= 3.0 { a } else if crate::ui::kontrast(b, WHITE) >= 3.0 { b } else { crate::ui::with_light(a, 0.25, 0.8) } };
    ui.card(r);
    // the hero: stadium, gradient in the club colour, big crest, name and the line with league, strength and coach
    let hero = Rect::new(r.x, r.y, r.w, if v.tab == 0 { 128.0 } else { 76.0 });
    // the overview has the big one, the other tabs a slim one with crest, name and line
    let (wx, wy, wr, nx, ny, ng) = if v.tab == 0 { (74.0, 61.0, 43.0, 146.0, 44.0, 34.0) } else { (46.0, 36.0, 26.0, 92.0, 34.0, 26.0) };
    let bild = ui.stadion_bild(hero, cl.id, &cl.name);
    gradient_h(hero.x, hero.y, hero.w, hero.h, alpha(farbe, if bild { 0.96 } else { 1.0 }), alpha(farbe, if bild { 0.25 } else { 0.75 }));
    draw_rectangle(hero.x, hero.y + hero.h - 5.0, hero.w, 5.0, hex(cl.c2));
    draw_circle(hero.x + wx, hero.y + wy, wr * 1.2, alpha(WHITE, 0.92));
    ui.club_crest(hero.x + wx, hero.y + wy, wr, cl.id, hex(cl.c1), &cl.short);
    let weiss = hex(0xffffff);
    let nm = ui.fit(&cl.name, ng, hero.w - nx - 90.0);
    ui.title(&nm, hero.x + nx, hero.y + ny, ng, weiss);
    // its strength beside the name
    let staerke = crate::wertung::verein(&c.world, t);
    let sx = hero.x + nx + ui.measure_title(&nm, ng) + 14.0;
    rrect(sx, hero.y + ny - 23.0, 42.0, 28.0, 6.0, Theme::grund());
    ui.pill(sx + 21.0, hero.y + ny - 9.0, staerke, 34.0);
    let lg = &c.world.leagues[cl.league];
    let zeile = format!("{} · {} · {}", lg.anzeige(), stufe_wort(staerke), crate::inhalt::anzeige(&cl.manager));
    ui.text(&ui.fit(&zeile, 17.0, hero.w - nx - 32.0), hero.x + nx, hero.y + ny + 25.0, 17.0, alpha(weiss, 0.9));
    // fact chips: founded, stadium, champion titles, place in the table, the coach's formation
    let rd = crate::realdaten::verein(&cl.name);
    let mut chips: Vec<String> = vec![];
    if let Some(rd) = rd { if let Some(g) = rd.gruendung { chips.push(crate::tf!("ui.verein.chip_gegruendet", g)); } if !rd.stadion.is_empty() { chips.push(rd.stadion.clone()); } if rd.meister > 0 { chips.push(crate::tf!("ui.real.meister", rd.meister)); } }
    // the own ground as the plan has it (stadion.rs)
    if t == c.own && c.stadion_aktiv() { chips.push(crate::tf!("st.plaetze", format!("{:.0}", c.kapazitaet()))); }
    chips.push(crate::tf!("ui.verein.chip_platz", c.world.rank_of(t)));
    if let Some(tr) = cl.trainer.as_ref().filter(|x| x.formation.len() == 11) { chips.push(crate::fl27::formation_name(&tr.formation)); }
    if v.tab > 0 { chips.clear(); }
    let mut cx = hero.x + nx;
    for ch in chips {
        let w = ui.measure(&ch, 14.0) + 20.0;
        if cx + w > hero.x + hero.w - 12.0 { break; }
        rrect(cx, hero.y + 84.0, w, 26.0, 13.0, alpha(BLACK, 0.35));
        ui.text(&ch, cx + 10.0, hero.y + 102.0, 14.0, weiss);
        cx += w + 8.0;
    }
    let inhalt = Rect::new(r.x + 16.0, hero.y + hero.h + 14.0, r.w - 32.0, r.h - hero.h - 24.0);
    vereinsseite::inhalt(ui, v, c, t, inhalt, farbe);
    // the teams with crest and, in the open list, strength
    let c = &*c;
    crate::pages::auswahl_zeichnen_mit(ui, v, &felder, &|ui, f, i, r, offen| {
        let Some(&k) = teams.get(i).filter(|_| f == 2) else { return (0.0, 0.0) };
        let cl = &c.world.clubs[k];
        ui.club_crest(r.x + 17.0, r.y + 13.0, 8.0, cl.id, hex(cl.c1), &cl.short);
        if offen { ui.pill(r.x + r.w - 20.0, r.y + 13.0, crate::wertung::verein(&c.world, k), 30.0); }
        (22.0, if offen { 36.0 } else { 0.0 })
    });
}
/// The competition the fields show for club `t`: the one chosen, as long as the club plays in it, else its league.
fn wettbewerb_von(c: &Career, wahl: Option<usize>, t: usize) -> usize {
    wahl.filter(|&i| crate::pages::wettbewerb_vereine(c, i).contains(&t)).unwrap_or(c.world.clubs[t].league)
}
/// The club to open with a new competition: the open one when it plays there, else the strongest.
fn verein_fuer(c: &Career, wettbewerb: usize, offen: usize) -> Option<usize> {
    let ts = crate::pages::wettbewerb_vereine(c, wettbewerb);
    if ts.contains(&offen) { return Some(offen); }
    ts.into_iter().max_by(|&a, &b| crate::wertung::verein(&c.world, a).total_cmp(&crate::wertung::verein(&c.world, b)))
}
#[cfg(test)]
mod felder_tests {
    use super::*;
    /// Fabian 26.12.: the fields never leave the page without a club and always show the open one.
    #[test]
    fn felder_folgen_dem_verein() {
        let c = Career::new(crate::world::testwelt(3), 2, "Test"); // roh
        let (a, liga) = (5, c.world.clubs[5].league);
        let fremd = (0..c.world.leagues.len()).find(|&l| l != liga && !c.world.leagues[l].teams.is_empty()).unwrap();
        // a new league opens its strongest club, a cup the open club plays in keeps it
        let k = verein_fuer(&c, fremd, a).unwrap();
        assert!(c.world.clubs[k].league == fremd && c.world.leagues[fremd].teams.iter().all(|&x| crate::wertung::verein(&c.world, x) <= crate::wertung::verein(&c.world, k)));
        let cup = 1000 + c.world.cups.iter().position(|x| x.teams.iter().any(|&t| t < c.world.clubs.len())).unwrap();
        let t = crate::pages::wettbewerb_vereine(&c, cup)[0];
        assert_eq!(verein_fuer(&c, cup, t), Some(t));
        assert_eq!(wettbewerb_von(&c, Some(cup), t), cup);
        // a club from elsewhere (search, table, Back) or a cup that is gone: its own league
        assert_eq!((wettbewerb_von(&c, Some(fremd), a), wettbewerb_von(&c, Some(99999), a), wettbewerb_von(&c, None, a)), (liga, liga, liga));
    }
}
/// The coach on a club's page: photo, since when, how he works, his formations and his style; the y below.
pub(super) fn trainer_block(ui: &mut Ui, cl: &Club, links: Rect, mut y: f32, farbe: Color) -> f32 {
    let ueberschrift = |ui: &Ui, t: &str, y: f32| vereinsseite::abschnitt(ui, links, t, y, farbe);
    if let Some(tr) = cl.trainer.clone() {
        y = ueberschrift(ui, crate::inhalt::t("ui.verein.trainer"), y);
        let seit = match tr.seit.strip_prefix('S') { Some(s) => date::season_label(s.parse().unwrap_or(0)), None => tr.seit.clone() };
        // the coach's photo from the game files, when there is one; the text moves beside it
        let y0 = y;
        let foto = ui.trainer_id(&tr.name).is_some_and(|id| ui.trainer_foto(crate::ui::FotoArt::Kreis(links.x + 28.0, y + 30.0, 28.0), id));
        let (tx, tw) = if foto { (links.x + 68.0, links.w - 68.0) } else { (links.x, links.w) };
        y += 17.0 * (ui.text_passend(&crate::tf!("ui.trainer.zeile", tr.name, crate::nationen::anzeige(&tr.nat), crate::tf!("tb.seit", seit)), tx, y + 12.0, 15.0, tw, 2, Theme::text()) - 1) as f32;
        let tags = tr.tag_texte();
        let formation = if tr.formation.len() == 11 { crate::tf!("ui.trainer.formation", crate::fl27::formation_name(&tr.formation), crate::fl27::formation_name(&tr.ausweich)) } else { String::new() };
        let zeile = [tags, formation].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
        y += 15.0 * (ui.text_passend(&zeile, tx, y + 32.0, 13.0, tw, 2, farbe_lesbar(farbe)) - 1) as f32;
        y = if tr.stil_text().is_empty() { y + 44.0 } else { ui.paragraph(tr.stil_text(), tx, y + 52.0, 13.0, tw, Theme::text2()) + 8.0 };
        if foto { y = y.max(y0 + 66.0); }
    }
    y
}
/// The club's real history up to the start of the game; the y below.
pub(super) fn echte_geschichte(ui: &mut Ui, cl: &Club, links: Rect, mut y: f32, farbe: Color) -> f32 {
    let rd = crate::realdaten::verein(&cl.name);
    let ueberschrift = |ui: &Ui, t: &str, y: f32| vereinsseite::abschnitt(ui, links, t, y, farbe);
    if let Some(rd) = rd {
        y = ueberschrift(ui, crate::inhalt::t("ui.real.titel"), y);
        let mut zeilen: Vec<String> = vec![];
        if let Some(g) = rd.gruendung { zeilen.push(crate::tf!("ui.real.gruendung", g, crate::realdaten::ort(rd))); }
        if let Some((n, s)) = &rd.rekordspieler { zeilen.push(crate::tf!("ui.real.rekordspieler", n, s)); }
        if let Some((n, s)) = &rd.rekordtorschuetze { zeilen.push(crate::tf!("ui.real.rekordtorschuetze", n, s)); }
        if !rd.europa_frueher.is_empty() { zeilen.push(crate::realdaten::europa_text(&rd.europa_frueher)); }
        if !rd.legenden.is_empty() { zeilen.push(crate::tf!("ui.real.legenden", rd.legenden.iter().take(6).map(|l| l.0.clone()).collect::<Vec<_>>().join(", "))); }
        for z in zeilen { y = ui.paragraph(&z, links.x, y + 12.0, 13.0, links.w, Theme::text2()) + 2.0; }
    }
    y
}
/// The real rivals with the name of the duel; those in this world open with a click. The y below.
pub(super) fn rivalen_block(ui: &mut Ui, v: &mut View, c: &Career, t: usize, links: Rect, mut y: f32, farbe: Color) -> f32 {
    let rd = crate::realdaten::verein(&c.world.clubs[t].name);
    let ueberschrift = |ui: &Ui, t: &str, y: f32| vereinsseite::abschnitt(ui, links, t, y, farbe);
    if let Some(rd) = rd {
        // rivals with their crests when they are in this world
        if !rd.rivalen.is_empty() {
            y = ueberschrift(ui, crate::inhalt::t("ui.verein.rivalen"), y + 6.0);
            for (name, duell) in rd.rivalen.iter().take(4) {
                if let Some(k) = c.world.clubs.iter().position(|x| crate::trainerbank::norm(&x.name) == crate::trainerbank::norm(name)) { let rc = &c.world.clubs[k]; ui.club_crest(links.x + 10.0, y + 8.0, 9.0, rc.id, hex(rc.c1), &rc.short); if ui.hit(Rect::new(links.x, y - 3.0, links.w, 24.0)) { v.verein_oeffnen(c, k, 0); } }
                ui.text(&ui.fit(&format!("{name} · {}", crate::inhalt::anzeige(duell)), 14.0, links.w - 26.0), links.x + 26.0, y + 13.0, 14.0, Theme::text());
                y += 24.0;
            }
        }
    }
    y
}

pub(super) fn vereinswelt(ui: &mut Ui, _v: &mut View, c: &mut Career) {
    let (l, r) = links_rechts();
    ui.card_titled(l, crate::inhalt::t("ui.seiten.die_welt_in_zahlen"), Theme::akzent());
    let aktiv = c.world.players.iter().filter(|p| p.team >= 0).count();
    let z = vec![(crate::inhalt::t("kurve.saison").to_string(), date::season_label(c.world.season)), (crate::inhalt::t("liga.art.liga_mz").into(), c.world.leagues.len().to_string()), (crate::inhalt::t("gs.partner.verein").into(), c.world.clubs.len().to_string()), (crate::inhalt::t("ui.seiten.spieler_mit_verein").into(), aktiv.to_string()),
        (crate::inhalt::t("sc.profil.vereinslos").into(), c.world.players.iter().filter(|p| p.team == -1).count().to_string()), (crate::inhalt::anzeige("Interimstrainer").into(), c.world.clubs.iter().filter(|x| x.manager == "Interimstrainer").count().to_string()), // roh
        (crate::inhalt::t("zentrale.wettbewerbe").into(), c.world.cups.len().to_string())];
    zeilen_hoch(ui, l, &z, 64.0, 36.0);
    ui.card_titled(r, crate::inhalt::t("ui.seiten.was_in_der_welt_passiert"), Theme::gold());
    let own = c.club().name.clone();
    let z: Vec<(String, String)> = c.feed.iter().filter(|n| !n.betrifft(c.own, &own)).take(16).map(|n| (n.head.clone(), date::short(n.season, n.day))).collect();
    zeilen_hoch(ui, r, &z, 64.0, 36.0);
}

pub(super) fn portal(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let (l, r) = links_rechts();
    ui.card_titled(l, crate::inhalt::t("ui.portal.welt"), Theme::akzent());
    let welt = if c.fl27_welt.is_empty() { crate::inhalt::t("ui.main.eingebaute_probewelt_2").to_string() } else { std::path::Path::new(&c.fl27_welt).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default() };
    let z = vec![(crate::inhalt::t("ticker.kat.welt").to_string(), welt), (crate::inhalt::t("liga.art.liga_mz").into(), c.world.leagues.len().to_string()), (crate::inhalt::t("gs.partner.verein").into(), c.world.clubs.len().to_string()), (crate::inhalt::t("ui.pages.eigene_liga").into(), c.world.leagues[c.league()].anzeige())];
    zeilen_hoch(ui, l, &z, 64.0, 36.0);
    if ui.button(Rect::new(l.x + 14.0, l.y + 216.0, 220.0, 36.0), crate::inhalt::t("ui.seiten.zu_den_einstellungen"), false) { v.go(Page::Optionen); }
    ui.card_titled(r, crate::inhalt::t("ui.seiten.in_fl27_gespielt"), Theme::gold());
    let z: Vec<(String, String)> = c.fl27_spiele.iter().rev().take(16).map(|s| (s.clone(), String::new())).collect();
    if z.is_empty() { ui.text(crate::inhalt::t("ui.seiten.noch_kein_spiel_in_fl27"), r.x + 14.0, r.y + 64.0, 16.0, Theme::text2()); }
    zeilen_hoch(ui, r, &z, 64.0, 36.0);
}
