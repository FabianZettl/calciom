use super::*;

/// Kaderplanung (Fabian 23.11.: "unspectacular, needs much more info, assessments and ideas"): the depth chart per
/// position group with a traffic light, the timeline of contracts and age, and suggestions with their reasons.
pub(super) fn kaderplanung(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    tabs(ui, v, &[t("ui.kp.jetzt"), t("ui.kp.naechste")]);
    if v.tab == 1 { naechste_saison(ui, v, c); return; }
    use crate::kaderplan::GRUPPEN as GR;
    let sq: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].youth == 0).collect();
    let season = c.world.season;
    let w3 = (cbreite() - 24.0) / 3.0;
    let h = hoehe() - seite_oben() - 16.0;
    let (l, m, r) = (Rect::new(x0() + 4.0, seite_oben(), w3, h), Rect::new(x0() + 16.0 + w3, seite_oben(), w3, h), Rect::new(x0() + 28.0 + 2.0 * w3, seite_oben(), w3, h));
    // 1) depth chart
    ui.card_titled(l, t("ui.kp.tiefe"), Theme::akzent());
    let la = innen(l);
    let sl = bereich(ui, v, la);
    let mut y = l.y + 56.0 - sl;
    let mut klick = None;
    for gr in GR {
        let mut ps: Vec<usize> = sq.iter().copied().filter(|&p| crate::scoutbericht::gruppe(&c.world.players[p].pos) == gr).collect();
        c.nach_staerke(&mut ps);
        let ampel = c.kaderluecke(gr);
        let farbe = [Theme::gut(), Theme::achtung(), Theme::problem()][ampel.min(2) as usize];
        draw_circle(l.x + 20.0, y - 5.0, 6.0, farbe);
        ui.text_semi(t(&format!("ui.auftrag.gruppe.{gr}")), l.x + 34.0, y, 17.0, Theme::text());
        ui.text_right(&crate::tf!("ui.kp.anzahl", ps.len()), l.x + l.w - 14.0, y, 14.0, Theme::text2());
        y += 27.0;
        for p in ps.iter() {
            let pl = &c.world.players[*p];
            let rr = Rect::new(l.x, y - 19.0, l.w - 6.0, 29.0);
            zeilen_grund(ui, rr, &pl.pos, false);
            ui.player_photo(l.x + 22.0, y - 5.0, 12.0, pl.id, &pl.name);
            let ende = pl.contract_end <= season;
            ui.text(&ui.fit(&pl.name, 15.0, l.w - 130.0), l.x + 42.0, y, 15.0, if ende { Theme::achtung() } else { Theme::text() });
            ui.text_right(&format!("{} · {:.0}", pl.age, c.gesamt(*p).wert), l.x + l.w - 14.0, y, 15.0, Theme::text2());
            gesamt_tipp(ui, c, *p, Rect::new(l.x + l.w - 38.0, y - 15.0, 28.0, 20.0));
            if ui.hit(rr) { klick = Some(*p); }
            y += 29.0;
        }
        y += 8.0;
    }
    bereich_ende(la, sl, y);
    // 2) timeline: contracts, age, wages
    ui.card_titled(m, t("ui.kp.zeitachse"), Theme::gold());
    let ma = innen(m);
    let sm = bereich(ui, v, ma);
    let mut y = m.y + 56.0 - sm;
    let abschnitt = |ui: &mut Ui, y: &mut f32, titel: &str| { ui.text_semi(&titel.to_uppercase(), m.x + 14.0, *y, 13.0, lesbar(Theme::akzent(), Theme::grund(), 4.5)); *y += 27.0; };
    let enden_jetzt: Vec<usize> = sq.iter().copied().filter(|&p| c.world.players[p].contract_end <= season).collect();
    let enden_naechst: Vec<usize> = sq.iter().copied().filter(|&p| c.world.players[p].contract_end == season + 1).collect();
    let alt: Vec<usize> = sq.iter().copied().filter(|&p| c.world.players[p].age >= 31).collect();
    let talente: Vec<usize> = c.world.clubs[c.own].squad.iter().copied().filter(|&p| { let pl = &c.world.players[p]; pl.age <= 21 && pl.pot >= pl.ovr + 8.0 }).collect();
    for (titel, liste) in [(t("ui.kp.vertrag_endet"), &enden_jetzt), (t("ui.kp.vertrag_naechstes"), &enden_naechst), (t("ui.kp.aelter"), &alt), (t("ui.kp.talente"), &talente)] {
        abschnitt(ui, &mut y, &crate::tf!("ui.kp.titel_anzahl", titel, liste.len()));
        if liste.is_empty() { ui.text(t("ui.kp.niemand"), m.x + 14.0, y, 13.0, Theme::gedaempft()); y += 22.0; continue; }
        for p in liste.iter() {
            let pl = &c.world.players[*p];
            let rr = Rect::new(m.x, y - 19.0, m.w - 6.0, 29.0);
            zeilen_grund(ui, rr, &pl.pos, false);
            ui.player_photo(m.x + 22.0, y - 5.0, 12.0, pl.id, &pl.name);
            ui.pos_tag(m.x + 40.0, y - 4.5, pos_de(&pl.pos));
            ui.text(&ui.fit(&pl.name, 15.0, m.w * 0.62 - 76.0), m.x + 82.0, y, 15.0, Theme::text());
            ui.text_right(&format!("{} · {:.0}/{:.0} · {}", pl.age, c.gesamt(*p).wert, crate::wertung::potenzial(pl), crate::world::lohn(pl.wage)), m.x + m.w - 14.0, y, 13.0, Theme::text2());
            if ui.hit(rr) { klick = Some(*p); }
            y += 29.0;
        }
        y += 10.0;
    }
    let lohn = c.gehaelter();
    abschnitt(ui, &mut y, t("ui.kp.geld"));
    ui.text(&crate::tf!("ui.kp.geld_zeile", crate::world::lohn(lohn), crate::world::lohn(c.gehalt_frei()), money(c.transfer_budget)), m.x + 14.0, y, 13.0, Theme::text2());
    bereich_ende(ma, sm, y + 10.0);
    // 3) ideas with reasons
    ui.card_titled(r, t("ui.kp.ideen"), Theme::akzent());
    let mut ideen: Vec<(String, Option<usize>, Option<&str>)> = vec![];
    // a missing group only counts when the formation plays it (no second striker in a 4-3-3 is no gap)
    let slots: Vec<&str> = c.eigene_slots().iter().map(|s| crate::scoutbericht::gruppe(s)).collect();
    for gr in GR { if c.kaderluecke(gr) == 2 && slots.contains(&gr) { ideen.push((crate::tf!("ui.kp.idee_kaufen", t(&format!("ui.auftrag.gruppe.{gr}"))), None, Some(gr))); } }
    for &p in &enden_jetzt { let pl = &c.world.players[p]; if pl.ovr >= c.team_strength() - 2.0 && pl.age <= 30 { ideen.push((crate::tf!("ui.kp.idee_verlaengern", pl.name.clone()), Some(p), None)); } }
    for &p in &sq { let pl = &c.world.players[p]; if pl.age >= 30 && pl.apps < 5 && pl.wage > lohn / sq.len().max(1) as f64 * 1.3 && c.world.day > 91 { ideen.push((crate::tf!(crate::world::lohn_key("ui.kp.idee_verkaufen", "ui.lohn.idee_verkaufen"), pl.name.clone(), crate::world::lohn(pl.wage)), Some(p), None)); } }
    for &p in &sq { let pl = &c.world.players[p]; if pl.age <= 21 && pl.pot >= pl.ovr + 8.0 && pl.apps < 3 && c.world.day > 76 && pl.leihe.is_none() && c.verleih_ratsam(p) { ideen.push((crate::tf!("ui.kp.idee_leihen", pl.name.clone()), Some(p), None)); } }
    for &p in &talente { let pl = &c.world.players[p]; if pl.youth > 0 && pl.ovr >= c.team_strength() - 8.0 { ideen.push((crate::tf!("ui.kp.idee_hochziehen", pl.name.clone()), Some(p), None)); } }
    for &p in &alt { let pl = &c.world.players[p]; if pl.ps.rolle <= 3 && pl.age >= 33 { ideen.push((crate::tf!("ui.kp.idee_nachfolger", pl.name.clone()), Some(p), None)); } }
    if ideen.is_empty() { ui.paragraph(t("ui.kp.keine_ideen"), r.x + 14.0, r.y + 60.0, 14.0, r.w - 28.0, Theme::text2()); }
    let ra = innen(r);
    let sr = bereich(ui, v, ra);
    let mut y = r.y + 58.0 - sr;
    for (text, p, gruppe) in ideen.into_iter() {
        let hh = ui.paragraph(&text, r.x + 14.0, y, 15.0, r.w - 120.0, Theme::text()) - y;
        let br = Rect::new(r.x + r.w - 98.0, y - 18.0, 84.0, 28.0);
        if ui.button(br, t(if gruppe.is_some() { "ui.kp.suchen" } else { "ui.kp.ansehen" }), false) {
            if let Some(p) = p { klick = Some(p); } else if let Some(g) = gruppe { let _ = g; v.go(Page::Scouting); }
        }
        y += hh.max(24.0) + 14.0;
    }
    bereich_ende(ra, sr, y);
    if let Some(p) = klick { v.modal = Modal::Player(p); }
}
/// The coming season (kaderplan.rs): every position now and then, who leaves and who comes, each with the reason.
fn naechste_saison(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    let k = c.kaderplan();
    let w3 = (cbreite() - 24.0) / 3.0;
    let h = hoehe() - seite_oben() - 16.0;
    let karte = |i: f32| Rect::new(x0() + 4.0 + i * (w3 + 12.0), seite_oben(), w3, h);
    let (l, m, r) = (karte(0.0), karte(1.0), karte(2.0));
    let farbe = |a: u8| [Theme::gut(), Theme::achtung(), Theme::problem()][a.min(2) as usize];
    ui.card_titled(l, t("ui.kp.n.positionen"), Theme::akzent());
    let la = innen(l);
    let sl = bereich(ui, v, la);
    let mut y = l.y + 58.0 - sl;
    let mut suche = None;
    // a group nobody plays in the own formation is no gap (no second striker in a 4-3-3)
    let slots: Vec<&str> = c.eigene_slots().iter().map(|s| crate::scoutbericht::gruppe(s)).collect();
    for &(gr, a, b, jetzt, dann) in &k.gruppen {
        let spielt = slots.contains(&gr);
        if a + b == 0 && !spielt { continue; }
        ui.text_semi(t(&format!("ui.auftrag.gruppe.{gr}")), l.x + 14.0, y, 17.0, Theme::text());
        for (x, n, ampel) in [(90.0, a, jetzt), (170.0, b, dann)] {
            draw_circle(l.x + x, y - 5.0, 6.0, if spielt { farbe(ampel) } else { Theme::gedaempft() });
            ui.text(&n.to_string(), l.x + x + 14.0, y, 17.0, Theme::text());
        }
        ui.text("→", l.x + 138.0, y, 15.0, Theme::text2()); // roh
        if spielt && dann > 0 && ui.button(Rect::new(l.x + l.w - 104.0, y - 20.0, 90.0, 28.0), t("ui.kp.suchen"), false) { suche = Some(gr); }
        y += 38.0;
    }
    y += 8.0;
    let grenze = c.gehalt_grenze();
    for (titel, a, b, warn) in [
        (t("ui.kp.n.kader"), k.kader.0.to_string(), k.kader.1.to_string(), false),
        (t("ui.kp.n.alter"), format!("{:.1}", k.alter.0), format!("{:.1}", k.alter.1), false),
        (t("ui.kp.n.gehaelter"), crate::world::lohn(k.lohn.0), crate::world::lohn(k.lohn.1), k.lohn.1 > grenze),
    ] {
        ui.text(titel, l.x + 14.0, y, 15.0, Theme::text2());
        ui.text_right(&format!("{a} → {b}"), l.x + l.w - 14.0, y, 16.0, if warn { Theme::problem() } else { Theme::text() });
        y += 28.0;
    }
    ui.text(&crate::tf!("ui.kp.n.grenze", crate::world::lohn(grenze)), l.x + 14.0, y, 13.0, Theme::text2());
    bereich_ende(la, sl, y + 12.0);
    let mut klick = None;
    let mut liste = |ui: &mut Ui, v: &mut View, r: Rect, titel: &str, teile: &[(Option<&str>, &Vec<(usize, String)>)]| {
        ui.card_titled(r, titel, Theme::akzent());
        let ra = innen(r);
        let s = bereich(ui, v, ra);
        let mut y = r.y + 58.0 - s;
        for (kopf, zeilen) in teile {
            if let Some(k) = kopf { y += 8.0; ui.text_semi(&k.to_uppercase(), r.x + 14.0, y, 13.0, lesbar(Theme::akzent(), Theme::grund(), 4.5)); y += 27.0; }
            if zeilen.is_empty() { ui.text(t("ui.kp.niemand"), r.x + 14.0, y, 14.0, Theme::text2()); y += 28.0; }
            for (p, warum) in zeilen.iter() {
                let pl = &c.world.players[*p];
                let rr = Rect::new(r.x, y - 20.0, r.w - 6.0, 42.0);
                zeilen_grund(ui, rr, &pl.pos, false);
                ui.player_photo(r.x + 24.0, y + 1.0, 15.0, pl.id, &pl.name);
                ui.pos_tag(r.x + 46.0, y - 3.5, pos_de(&pl.pos));
                let zahl = format!("{} · {}", pl.age, c.staerke_text(*p));
                ui.text(&ui.fit(&pl.name, 16.0, r.w - 104.0 - ui.measure(&zahl, 15.0) - 12.0), r.x + 88.0, y, 16.0, Theme::text());
                ui.text_right(&zahl, r.x + r.w - 16.0, y, 15.0, Theme::text2());
                ui.text(&ui.fit(warum, 13.0, r.w - 104.0), r.x + 88.0, y + 16.0, 13.0, Theme::text2());
                if ui.hit(rr) { klick = Some(*p); }
                y += 44.0;
            }
        }
        bereich_ende(ra, s, y);
    };
    liste(ui, v, m, &crate::tf!("ui.kp.titel_anzahl", t("ui.kp.n.geht"), k.geht.len()), &[(None, &k.geht)]);
    liste(ui, v, r, &crate::tf!("ui.kp.titel_anzahl", t("ui.kp.n.kommt"), k.kommt.len()), &[(None, &k.kommt), (Some(t("ui.kp.n.offen")), &k.offen)]);
    if let Some(p) = klick { v.modal = Modal::Player(p); }
    if let Some(gr) = suche {
        // the search profiles with the positions of the group
        v.go(Page::Merkliste);
        v.tab = 1;
        v.sp_edit = crate::suchprofil::Suchprofil { pos: crate::suchprofil::POSITIONEN.iter().filter(|p| crate::scoutbericht::gruppe(p) == gr).map(|p| p.to_string()).collect(), ..Default::default() };
    }
}
/// The comparison's stage with 3D players: its height (`usual`: with photos) with `frei` below its upper edge, of which the values
/// keep 460, and the picture (figur_bis) of each of the `n` in his part `bw` wide, where his name keeps its room.
pub(super) fn vergleich_mass(bw: f32, frei: f32, usual: f32, n: usize) -> (f32, (Vec2, f32)) {
    let h = (frei - 460.0).clamp(usual, 300.0);
    (h, figur_bis((h / 0.55).min(if n == 2 { (bw - 414.0) / 0.56 } else { (bw - 264.0) / 0.52 }), h))
}
/// Player comparison (Fabian 23.11.): up to three players side by side, each chosen by a search over all players; photo,
/// club, age, height, weight, foot, values, contract, season numbers, skills and all 25 abilities with the best marked.
pub(super) fn vergleich(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    if v.vergleich.iter().all(|x| x.is_none()) { v.vergleich[0] = v.sel_player.or_else(|| c.squad().first().copied()); }
    // a second player to start with: the strongest other one of the same position in the squad
    if let (Some(a), None, None) = (v.vergleich[0], v.vergleich[1], v.vergleich[2]) {
        v.vergleich[1] = c.squad().into_iter().filter(|&p| p != a && c.world.players[p].pos == c.world.players[a].pos).max_by(|x, y| c.world.players[*x].ovr.partial_cmp(&c.world.players[*y].ovr).unwrap());
    }
    let spieler: Vec<Option<usize>> = v.vergleich.to_vec();
    let aktive: Vec<(usize, usize)> = spieler.iter().enumerate().filter_map(|(k, p)| p.map(|p| (k, p))).collect();
    let farben = [Theme::akzent(), gegenfarbe(), lesbar(hex(0xa78bfa), Theme::grund(), 4.0)];
    // the stage: two players face each other, a third gets his own part
    let plaetze = if spieler[2].is_some() { 3 } else { 2 };
    let mut b = Rect::new(leiste_breite(), seite_oben() - 4.0, breite() - leiste_breite(), (hoehe() * 0.2).clamp(160.0, 210.0));
    let e = b.h / 210.0;
    let bw = b.w / plaetze as f32;
    // in 3D (figur.rs), two turned to each other, on a higher stage where the values keep their room below it, smaller in a
    // small window; not under a reward moment (it may show one of them)
    let (hoch, mass) = vergleich_mass(bw, hoehe() - b.y, b.h, plaetze);
    let gr = mass.0;
    let wer: Vec<(usize, i32, f32)> = aktive.iter().map(|&(k, p)| (p, c.world.players[p].team, if plaetze == 2 && k == 1 { -70.0 } else { 28.0 })).collect();
    let mut figuren: [Option<Texture2D>; 3] = Default::default();
    if c.feiern.is_empty() { for (&(k, _), f) in aktive.iter().zip(figuren_einzeln(ui, c, &wer, mass)) { figuren[k] = f; } }
    if figuren.iter().any(|f| f.is_some()) { b.h = hoch; }
    crate::ui::buehne(b, Theme::verein());
    ui.rahmen(b);
    for k in 0..plaetze {
        let r = Rect::new(b.x + k as f32 * bw, b.y, bw, b.h);
        if k > 0 { draw_rectangle(r.x - 1.0, r.y, 2.0, r.h, alpha(WHITE, 0.3)); }
        let Some(p) = spieler[k] else { ui.text_center(t("ui.vgl.leer"), r.x + bw / 2.0, r.y + r.h / 2.0, 17.0, alpha(WHITE, 0.85)); continue };
        let pl = &c.world.players[p];
        // the right one of two is mirrored: his face at the outer edge
        let links = plaetze == 2 && k == 1;
        let fr = if plaetze == 2 { 84.0 } else { 58.0 } * e;
        let rand = if plaetze == 2 { 30.0 } else { 18.0 };
        let fx = if links { r.x + bw - rand - fr } else { r.x + rand + fr };
        // he stands on the colour his values have below
        if let Some(f) = &figuren[k] { figur_im(f, Rect::new(if links { r.x + bw - 16.0 - gr.x * 0.75 } else { r.x + 16.0 - gr.x * 0.17 }, r.y, gr.x, gr.y), r, 1.0); }
        else { gesicht_mit_trikot(ui, c, p, Rect::new(fx - fr, r.y + r.h - 5.0 - fr * 2.3, fr * 2.0, fr * 2.3), links); }
        draw_rectangle(r.x, r.y + r.h - 5.0, bw, 5.0, farben[k]);
        // strength towards the middle, the name between it and the shirt
        let (innen, aussen) = (if plaetze == 2 { 86.0 } else { 20.0 }, if figuren[k].is_some() { 28.0 + gr.x * if links { 0.61 } else { 0.56 } } else { rand + fr * 3.2 + 12.0 });
        let zg = if plaetze == 2 { 96.0 } else { 58.0 } * e;
        let zahl = c.staerke_text(p);
        let zg = if zahl.chars().count() > 3 { zg * 0.6 } else { zg };
        let zb = ui.measure_title(&zahl, zg);
        let platz = bw - aussen - innen - zb - 16.0;
        ui.title(&zahl, if links { r.x + innen } else { r.x + bw - innen - zb }, r.y + r.h / 2.0 + zg * 0.36, zg, WHITE);
        gesamt_tipp(ui, c, p, Rect::new(if links { r.x + innen } else { r.x + bw - innen - zb }, r.y + (r.h - zg) / 2.0, zb, zg));
        let x = |w: f32| if links { r.x + bw - aussen - w } else { r.x + aussen };
        let (vor, nach) = namen_teilen(pl);
        let my = r.y + r.h / 2.0;
        let vor = ui.fit(&vor, 21.0 * e, platz);
        ui.text_semi(&vor, x(ui.measure_semi(&vor, 21.0 * e)), my - 42.0 * e, 21.0 * e, WHITE);
        let gmax = if plaetze == 2 { 52.0 } else { 34.0 } * e;
        let g = (gmax * platz / ui.measure_kursiv(&nach, gmax).max(1.0)).min(gmax);
        let nb = ui.measure_kursiv(&nach, g);
        let nr = Rect::new(x(nb), my - 36.0 * e, nb, 44.0 * e);
        if ui.hover(nr) { draw_rectangle(nr.x, my + 12.0 * e, nb, 2.0, WHITE); }
        ui.kursiv(&nach, nr.x, my + 6.0 * e, g, WHITE);
        if ui.hit(nr) { v.modal = Modal::Player(p); }
        let club = if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.vgl.vereinslos").to_string() };
        let fuss = if pl.profil.koerper[0] > 0 { format!(" · {}", tx(if pl.profil.koerper[2] == 1 { "spp.fuss.links" } else { "spp.fuss.rechts" })) } else { String::new() }; // roh
        for (i, z) in [format!("{} · {}{fuss}", pos_de(&pl.pos), crate::tf!("ui.wort.alter_kurz", pl.age)), club].iter().enumerate() { // roh
            let z = ui.fit(z, 15.0, platz);
            ui.text(&z, x(ui.measure(&z, 15.0)), my + (34.0 + i as f32 * 21.0) * e, 15.0, alpha(WHITE, 0.9));
        }
        if aktive.len() > 1 {
            let w = Rect::new(if links { r.x + bw - 36.0 } else { r.x + 8.0 }, r.y + 8.0, 28.0, 28.0);
            if ui.button_buehne(w, "", false) { v.vergleich[k] = None; } // roh
            let m = w.center();
            for d in [5.0, -5.0] { draw_line(m.x - 5.0, m.y - d, m.x + 5.0, m.y + d, 2.0, WHITE); }
        }
    }
    if plaetze == 2 {
        let (mx, my) = (b.x + bw, b.y + b.h / 2.0);
        draw_poly(mx, my, 72, 50.0 * e, 0.0, crate::ui::buehnen_farbe(Theme::verein()));
        crate::ui::ring(mx, my, 50.0 * e, 2.0, 1.0, alpha(WHITE, 0.5));
        ui.kursiv("vs", mx - ui.measure_kursiv("vs", 34.0 * e) / 2.0, my + 11.0 * e, 34.0 * e, WHITE); // roh
    }
    let area = Rect::new(x0() + 4.0, b.y + b.h + 12.0, cbreite(), hoehe() - b.y - b.h - 24.0);
    // a search for each player, its results over what follows (drawn last)
    let sw = (area.w - 24.0) / 3.0;
    let mut liste = vec![];
    for k in 0..3 {
        let feld = Rect::new(area.x + k as f32 * (sw + 12.0), area.y, sw, 34.0);
        let aktiv = v.vergleich_suche.0 == k;
        if ui.hit(feld) { v.vergleich_suche = (k, String::new()); }
        let mut q = if aktiv { v.vergleich_suche.1.clone() } else { String::new() };
        ui.input(feld, &mut q, aktiv, t("ui.vgl.suchen"));
        draw_rectangle(feld.x + 12.0, feld.y + feld.h + 2.0, feld.w - 24.0, 3.0, farben[k]);
        if !aktiv { continue; }
        v.vergleich_suche.1 = q.clone();
        if q.chars().count() < 2 { continue; }
        let ql = q.to_lowercase();
        liste = (0..c.world.players.len()).filter(|&p| c.world.players[p].team != -2 && c.world.players[p].name.to_lowercase().contains(&ql)).take(8).enumerate().map(|(i, p)| (k, p, Rect::new(feld.x, feld.y + 40.0 + i as f32 * 30.0, feld.w, 28.0))).collect();
    }
    // a click on a result is his alone, nothing under the list gets it
    if let Some(&(k, p, _)) = liste.iter().find(|x| ui.hit(x.2)) { v.vergleich[k] = Some(p); v.vergleich_suche = (usize::MAX, String::new()); ui.clicked = false; return; }
    vergleich_werte(ui, c, Rect::new(area.x, area.y + 54.0, area.w, area.h - 54.0), &aktive, &farben);
    if let (Some(a), Some(z)) = (liste.first(), liste.last()) { rrect(a.2.x - 4.0, a.2.y - 4.0, a.2.w + 8.0, z.2.y + z.2.h - a.2.y + 8.0, 6.0, Theme::flaeche()); }
    for (_, p, rr) in liste {
        rrect(rr.x, rr.y, rr.w, rr.h, 4.0, if ui.hover(rr) { Theme::ueberlagerung() } else { Theme::erhoehung() });
        rrect_line(rr.x, rr.y, rr.w, rr.h, 4.0, Theme::linie());
        let pl = &c.world.players[p];
        let club = if pl.team >= 0 { c.world.clubs[pl.team as usize].short.clone() } else { "–".into() };
        ui.text(&ui.fit(&format!("{} · {} · {}", pl.name, club, c.staerke_text(p)), 15.0, rr.w - 16.0), rr.x + 8.0, rr.y + 19.0, 15.0, Theme::text());
    }
}

/// The names of the facts below the spider, in the order of `fakten`.
const FAKTEN: [&str; 10] = ["ui.vgl.alter", "ui.vgl.groesse", "ui.vgl.gewicht", "ui.vgl.position", "ui.vgl.staerke", "ui.vgl.potenzial", "ui.vgl.marktwert", "ui.vgl.gehalt", "ui.vgl.vertrag", "ui.vgl.spiele_tore"];
/// The facts of player `i` as his profile shows them, each with what decides who leads (NaN: nobody); a range by its middle.
fn fakten(c: &Career, i: usize) -> [(String, f32); 10] {
    let p = &c.world.players[i];
    let k = &p.profil.koerper;
    let mitte = |x: f64, art: &str| { let (a, b) = c.geld_range(i, x, art); ((a + b) / 2.0) as f32 };
    let (a, b) = c.anzeige_pot_range(i);
    [
        (p.age.to_string(), -(p.age as f32)),
        (if k[0] > 0 { format!("{} cm", k[0]) } else { "–".into() }, k[0] as f32),
        (if k[1] > 0 { format!("{} kg", k[1]) } else { "–".into() }, f32::NAN),
        (pos_de(&p.pos).to_string(), f32::NAN),
        (c.staerke_text(i), c.staerke_schluessel(i) as f32),
        (crate::scouting::spanne_text((a, b)), a + b),
        (c.wert_text(i), mitte(p.value, "wert")),
        (c.lohn_text(i), if p.team >= 0 { -mitte(p.wage, "lohn") } else { f32::NAN }),
        (c.vertrag_text(i), f32::NAN),
        (format!("{} / {}", p.apps, p.goals), p.goals as f32),
    ]
}
/// Ability `i` of player `p` as his profile shows it; while unknown (`kennt`, bekannte_werte) the scouts' range and NaN, "?"
/// without any knowledge.
fn einzelwert(c: &Career, p: usize, kennt: &[bool], i: usize) -> (String, f32) {
    if kennt[i] { let w = c.world.players[p].attrs[i]; (format!("{w:.0}"), w) } else if c.sicht(p) >= 2 { (crate::scouting::spanne_text(c.wert_spanne(p, i)), f32::NAN) } else { ("?".into(), f32::NAN) }
}
/// Below the stage: spider and facts at the left, the 25 abilities by group and the skills at the right. Two players read
/// from the middle outwards, three as columns.
fn vergleich_werte(ui: &mut Ui, c: &Career, area: Rect, aktive: &[(usize, usize)], farben: &[Color; 3]) {
    let t = crate::inhalt::t;
    if aktive.is_empty() { return; }
    let zwei = aktive.len() == 2;
    let lw = (area.w * 0.33).clamp(400.0, 520.0);
    // one row: label in the middle for two players, else at the left
    let zeile = |ui: &Ui, r: Rect, y: f32, name: &str, werte: &[(String, f32)], g: f32| {
        let best = werte.iter().filter(|w| !w.1.is_nan()).map(|w| w.1).fold(f32::MIN, f32::max);
        // nobody leads when all are equal
        let mehrere = werte.iter().any(|w| w.1 < best);
        for (i, (txt, w)) in werte.iter().enumerate() {
            let f = if mehrere && *w == best { farben[aktive[i].0] } else { Theme::text() };
            let b = ui.measure_semi(txt, g);
            let x = if zwei { if i == 0 { r.x } else { r.x + r.w - b } } else { r.x + r.w - (werte.len() - 1 - i) as f32 * r.w * 0.21 - b };
            ui.text_semi(txt, x, y, g, f);
        }
        let n = ui.fit(name, g, if zwei { r.w * 0.5 } else { r.w * (1.0 - 0.21 * werte.len() as f32) });
        ui.text(&n, if zwei { r.x + (r.w - ui.measure(&n, g)) / 2.0 } else { r.x }, y, g, Theme::text2());
    };
    // what we know of each, as in his profile
    let kennt: Vec<Vec<bool>> = aktive.iter().map(|&(_, p)| bekannte_werte(c, p)).collect();
    let hat_werte = aktive.iter().all(|&(_, p)| c.world.players[p].attrs.len() == 25);
    let fz = ((area.h * 0.45) / FAKTEN.len() as f32).clamp(17.0, 27.0);
    let oben = area.y + area.h - fz * FAKTEN.len() as f32;
    let spalten: Vec<_> = aktive.iter().map(|&(_, p)| fakten(c, p)).collect();
    for (i, name) in FAKTEN.iter().enumerate() {
        let y = oben + i as f32 * fz;
        draw_rectangle(area.x, y, lw, 1.0, Theme::linie());
        let werte: Vec<_> = spalten.iter().map(|f| f[i].clone()).collect();
        zeile(ui, Rect::new(area.x, y, lw, fz), y + fz * 0.72, t(name), &werte, (fz * 0.62).min(16.0));
    }
    // the spider of the ability groups, all players on top of each other in their colours (Fabian 23.11.)
    if hat_werte {
        // keeper axes only when all compared players are keepers, a keeper against a field player on the field axes
        let gr = achsen(aktive.iter().all(|&(_, p)| c.world.players[p].pos == crate::id("GK")));
        let n = gr.len();
        let rad = ((oben - area.y - 92.0) / 2.0).clamp(50.0, 124.0);
        let (mx, my) = (area.x + lw / 2.0, area.y + (oben - area.y) / 2.0 - 2.0);
        let pt = |i: usize, t: f32| { let w = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / n as f32; vec2(mx + w.cos() * rad * t, my + w.sin() * rad * t) };
        for ring in [0.33, 0.66, 1.0] { for i in 0..n { let (a, b) = (pt(i, ring), pt((i + 1) % n, ring)); draw_line(a.x, a.y, b.x, b.y, 1.0, alpha(Theme::text(), 0.18)); } }
        // only players whose abilities we all know, the reason for the others below
        let offen: Vec<(usize, usize)> = aktive.iter().zip(&kennt).filter(|(_, k)| k.iter().all(|x| *x)).map(|(a, _)| *a).collect();
        if offen.len() < aktive.len() { ui.paragraph(&format!("{} {}", tx("spp.scout_fehlt"), tx("spp.sicht_ab")), area.x, area.y + 14.0, 13.0, lw * 0.4, Theme::gedaempft()); }
        let wert: Vec<Vec<f32>> = offen.iter().map(|&(_, p)| gr.iter().map(|(_, ix, _)| ix.iter().map(|&i| c.world.players[p].attrs[i]).sum::<f32>() / ix.len().max(1) as f32).collect()).collect();
        for (a, &(k, _)) in offen.iter().enumerate() {
            let ort = |i: usize| pt(i, ((wert[a][i] - 40.0) / 59.0).clamp(0.05, 1.0));
            for i in 0..n {
                let (p, q) = (ort(i), ort((i + 1) % n));
                draw_triangle(vec2(mx, my), p, q, alpha(farben[k], 0.14));
                draw_line(p.x, p.y, q.x, q.y, 2.5, farben[k]);
            }
        }
        for (i, (id, _, _)) in gr.iter().enumerate() {
            let q = pt(i, 1.0);
            let (dx, dy) = ((q.x - mx) / rad, (q.y - my) / rad);
            let name = achsen_name(id);
            let zahlen: Vec<String> = wert.iter().map(|w| format!("{:.0}", w[i])).collect();
            let vb: f32 = zahlen.iter().map(|z| ui.measure_title(z, 18.0) + 7.0).sum::<f32>() - 7.0;
            let x = |b: f32| if dx > 0.3 { q.x + 9.0 } else if dx < -0.3 { q.x - 9.0 - b } else { q.x - b / 2.0 };
            let ny = if dx.abs() > 0.3 { q.y + dy * 6.0 - 1.0 } else if dy < 0.0 { q.y - 25.0 } else { q.y + 18.0 };
            ui.text(name, x(ui.measure(name, 14.0)), ny, 14.0, Theme::text2());
            let mut vx = x(vb);
            for (z, &(k, _)) in zahlen.iter().zip(&offen) { ui.title(z, vx, ny + 18.0, 18.0, farben[k]); vx += ui.measure_title(z, 18.0) + 7.0; }
        }
    }
    let re = Rect::new(area.x + lw + 36.0, area.y, area.w - lw - 36.0, area.h);
    let mut skill_y = re.y + 24.0;
    if hat_werte {
        // the 25 abilities in three columns of whole groups
        // (the longest group first into the shortest column, then back into their usual order)
        let alle = gruppen();
        let lang = |s: &Vec<usize>| s.iter().map(|&g| alle[g].1.len() + 1).sum::<usize>();
        let mut folge: Vec<usize> = (0..alle.len()).collect();
        folge.sort_by_key(|&g| std::cmp::Reverse(alle[g].1.len()));
        let mut spalten = vec![vec![]; 3];
        for g in folge { let k = (0..3).min_by_key(|&k| lang(&spalten[k])).unwrap(); spalten[k].push(g); }
        for s in &mut spalten { s.sort(); }
        spalten.sort();
        let lang = spalten.iter().map(lang).max().unwrap_or(1).max(1) as f32;
        let zh = ((re.h - 96.0) / lang).clamp(22.0, 38.0);
        let g = (zh * 0.45).clamp(12.0, 16.0);
        let bw = (re.w - 2.0 * 28.0) / 3.0;
        for (s, spalte) in spalten.iter().enumerate() {
            let x = re.x + s as f32 * (bw + 28.0);
            let mut y = re.y;
            for (id, ix, _) in spalte.iter().map(|&g| &alle[g]) {
                ui.title(tx(&format!("spp.gruppe.{id}")), x, y + zh * 0.62, g + 4.0, Theme::text());
                draw_rectangle(x, y + zh * 0.82, bw, 1.0, Theme::linie());
                y += zh;
                for &i in ix {
                    let werte: Vec<_> = aktive.iter().zip(&kennt).map(|(&(_, p), k)| einzelwert(c, p, k, i)).collect();
                    // an unknown one has no bar
                    let w: Vec<f32> = werte.iter().map(|w| if w.1.is_nan() { 0.0 } else { w.1 }).collect();
                    zeile(ui, Rect::new(x, y, bw, zh), y + zh * 0.5, crate::pesdb::attr_de_t()[i], &werte, g);
                    if zwei {
                        let (mx, halb) = (x + bw / 2.0, bw / 2.0 - 34.0);
                        draw_rectangle(mx - 1.0 - halb * w[0] / 99.0, y + zh * 0.62, halb * w[0] / 99.0, 4.0, farben[aktive[0].0]);
                        draw_rectangle(mx + 1.0, y + zh * 0.62, halb * w[1] / 99.0, 4.0, farben[aktive[1].0]);
                    } else {
                        let d = if w.len() == 1 { 4.0 } else { (zh * 0.1).min(3.0) };
                        for (a, w) in w.iter().enumerate() { ui.bar(x, y + zh * 0.6 + a as f32 * (d + 1.0), bw, d, w / 99.0, farben[aktive[a].0]); }
                    }
                    y += zh;
                }
            }
            skill_y = skill_y.max(y + 12.0);
        }
    } else { ui.text(t("ui.seiten.fuer_diese_spieler_sind_keine"), re.x, re.y + 20.0, 15.0, Theme::text2()); skill_y += 24.0; }
    // skills
    ui.title(t("ui.vgl.skills"), re.x, skill_y + 14.0, 18.0, Theme::text());
    let sb = re.w / aktive.len() as f32;
    for (a, &(k, p)) in aktive.iter().enumerate() {
        let pl = &c.world.players[p];
        let sk: Vec<&str> = crate::pesdb::SKILLS.iter().enumerate().filter(|(i, _)| pl.skills >> i & 1 == 1).map(|(_, s)| s.0).collect();
        let x = re.x + a as f32 * sb;
        draw_rectangle(x, skill_y + 26.0, sb - 16.0, 3.0, farben[k]);
        ui.paragraph(&if !c.gehoert_uns(p) && c.sicht(p) < 5 { tx("spp.unbekannt").to_string() } else if sk.is_empty() { "–".to_string() } else { sk.join(", ") }, x, skill_y + 46.0, 13.0, sb - 16.0, Theme::text());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The comparison shows of another club's player what his profile shows and nowhere the true value; ours stay exact.
    #[test]
    fn vergleich_zeigt_scouting_stand() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let p = c.world.clubs[1].squad[0];
        let pl = &mut c.world.players[p];
        (pl.know, pl.value, pl.wage) = (0.54, 7.0e5, 2.6e5);
        pl.attrs = (0..25).map(|i| 50.0 + i as f32).collect();
        let kennt = bekannte_werte(&c, p);
        assert!(kennt.iter().any(|x| *x) && kennt.iter().any(|x| !*x), "part known");
        for i in 0..25 {
            let (text, w) = einzelwert(&c, p, &kennt, i);
            if kennt[i] { assert_eq!(text, format!("{}", 50 + i)); } else { assert!(text == crate::scouting::spanne_text(c.wert_spanne(p, i)) && text.contains('–') && w.is_nan(), "{text} {w}"); }
        }
        let f = fakten(&c, p);
        let pl = &c.world.players[p];
        assert_eq!([&f[4].0, &f[5].0, &f[6].0, &f[7].0], [&c.staerke_text(p), &crate::scouting::spanne_text(c.anzeige_pot_range(p)), &c.wert_text(p), &c.lohn_text(p)]);
        // the range holds the true amount, and no fixed factor leads from its ends back to it
        let mut unten: Vec<f64> = c.world.clubs[1].squad.iter().chain(&c.world.clubs[2].squad).flat_map(|&q| ["wert", "lohn"].map(|art| (q, art))).filter(|x| c.sicht(x.0) < 5).map(|(q, art)| {
            let (a, b) = c.geld_range(q, 1.0, art);
            assert!(a < 0.99 && b > 1.01 && (b / a - 1.15 / 0.9).abs() < 1e-9, "{a} {b}");
            a
        }).collect();
        unten.sort_by(|a, b| a.total_cmp(b));
        assert!(unten[unten.len() - 1] - unten[0] > 0.1, "{unten:?}");
        for (k, echt) in [(4, format!("{:.0}", crate::wertung::anzeige(pl))), (5, format!("{:.0}", crate::wertung::potenzial(pl))), (6, money(pl.value)), (7, crate::world::lohn(pl.wage))] {
            assert!(f[k].0 != echt && f[k].0.contains('–'), "{}: {} shows {echt}", FAKTEN[k], f[k].0);
        }
        assert!(f[6].1 != pl.value as f32 && f[7].1 != -(pl.wage as f32), "who leads comes from the range too");
        // ours: everything exact
        let q = c.squad()[0];
        c.world.players[q].know = 0.0;
        c.world.players[q].attrs = vec![60.0; 25];
        let (pl, f) = (&c.world.players[q], fakten(&c, q));
        assert_eq!([&f[4].0, &f[6].0, &f[7].0], [&format!("{:.0}", c.gesamt(q).wert), &money(pl.value), &crate::world::lohn(pl.wage)]);
        assert!((0..25).all(|i| einzelwert(&c, q, &bekannte_werte(&c, q), i).1 == 60.0));
    }
}
