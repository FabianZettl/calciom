use super::*;

// ================================================================ Medizin
pub(super) fn medizin(ui: &mut Ui, v: &mut View, c: &mut Career) {
    tabs(ui, v, &[crate::inhalt::t("gl.kz.verletzte"), crate::inhalt::t("vorschau.belastung"), crate::inhalt::t("ui.bp.reiter")]);
    if v.tab == 2 { belastungsplan(ui, v, c); return; }
    let mut sq = c.squad();
    let area = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card(area);
    if v.tab == 0 {
        sq.retain(|&p| c.world.players[p].inj > 0);
        if sq.is_empty() { ui.title(crate::inhalt::t("pk.karte.keine_ausfaelle"), area.x + 20.0, area.y + 50.0, 28.0, Theme::gut()); ui.text(crate::inhalt::t("ui.pages.der_mannschaftsarzt_meldet_keine_ausfael"), area.x + 20.0, area.y + 80.0, 18.0, Theme::text2()); }
        // one row per injured player: rehab phase, the physio's estimate and the doctor's options (medizin.rs)
        let mut meldung = None;
        let s = bereich(ui, v, area);
        for (k, &p) in sq.iter().enumerate() {
            let y = area.y + 16.0 + k as f32 * 104.0 - s;
            let Some(st) = c.verletzung_stand(p) else { continue };
            let (von, bis) = c.prognose(p);
            let colw = (area.w - 616.0 - 300.0 - 20.0).clamp(160.0, 380.0);
            let pl = &c.world.players[p];
            ui.pos_tag(area.x + 16.0, y + 22.0, pos_de(&pl.pos));
            ui.player_photo(area.x + 70.0, y + 22.0, 18.0, pl.id, &pl.name);
            ui.text_semi(&pl.name, area.x + 96.0, y + 20.0, 20.0, Theme::text());
            name_link(ui, v, p, &pl.name, area.x + 96.0, y + 20.0, 20.0);
            ui.text_passend(&pl.inj_name, area.x + 96.0, y + 44.0, 16.0, 196.0, 2, Theme::problem());
            ui.text(&crate::tf!("med.hinweis.prognose", crate::tf!("med.dauer.tage", von, bis)), area.x + 300.0, y + 20.0, 16.0, Theme::text());
            ui.text_passend(&crate::tf!("med.hinweis.phase", crate::inhalt::t(&format!("med.phase.{}", ["behandlung", "aufbau", "mannschaftstraining", "einsatzbereit"][st.phase])), st.phase_rest), area.x + 300.0, y + 44.0, 15.0, colw, 1, Theme::text2()); // roh
            // the four phases as a bar
            let bw = colw;
            for i in 0..4 {
                let x = area.x + 300.0 + i as f32 * (bw / 4.0);
                draw_rectangle(x, y + 58.0, bw / 4.0 - 4.0, 8.0, if i < st.phase { Theme::gut() } else if i == st.phase { Theme::achtung() } else { Theme::ueberlagerung() });
            }
            let bx = area.x + area.w - 16.0;
            let risiko = if st.rueckfall > 1.0 { crate::tf!("med.hinweis.rueckfall_frueh", format!("{:.1}", st.rueckfall), crate::regeln::f("medizin", "reha.rueckfall_tage")) } else { crate::inhalt::t("med.hinweis.frueh_ohne").to_string() };
            if ui.button(Rect::new(bx - 600.0, y + 6.0, 190.0, 32.0), crate::inhalt::t("ui.med.einsetzen"), false) { meldung = Some((p, c.frueh_einsetzen(p))); }
            ui.text_passend(&risiko, bx - 600.0, y + 58.0, 13.0, 190.0, 2, Theme::gedaempft());
            if let Some((_, _, _, kosten)) = c.reha_wirkung(p) {
                if ui.button(Rect::new(bx - 400.0, y + 6.0, 190.0, 32.0), crate::inhalt::t("med.akt.reha"), false) { meldung = Some((p, c.reha_programm(p))); }
                ui.text_passend(&crate::tf!("ui.med.kosten", money(kosten)), bx - 400.0, y + 58.0, 13.0, 190.0, 2, Theme::gedaempft());
            }
            if c.fitspritze_moeglich(p) {
                if ui.button(Rect::new(bx - 200.0, y + 6.0, 190.0, 32.0), crate::inhalt::t("med.akt.fitspritze"), false) { meldung = Some((p, c.fitspritze(p))); }
                ui.text_passend(&crate::tf!("med.hinweis.fit_rueckfall", format!("{:.0}", crate::regeln::f("medizin", "fitspritze.rueckfall_faktor")), crate::regeln::f("medizin", "fitspritze.rueckfall_tage")), bx - 200.0, y + 58.0, 13.0, 190.0, 2, Theme::gedaempft());
            }
            draw_rectangle(area.x + 14.0, y + 96.0, area.w - 28.0, 1.0, Theme::kontur());
        }
        bereich_ende(area, s, area.y + 16.0 + sq.len() as f32 * 104.0 - s);
        if let Some((p, r)) = meldung {
            match r {
                Ok(text) => { let n = c.world.players[p].name.clone(); c.msg(3, crate::inhalt::t("med.vg.absender"), &crate::tf!("ui.med.entscheidung", n), &text, Action::None); v.toast(&text, true); }
                Err(e) => v.toast(&e, false),
            }
        }
    } else {
        sq.sort_by(|a, b| c.world.players[*a].fit.partial_cmp(&c.world.players[*b].fit).unwrap());
        let vis = (area.h / 42.0) as usize;
        let start = scroll_rows(ui, v, area, sq.len(), vis);
        for (k, &p) in sq.iter().skip(start).take(vis).enumerate() {
            let pl = &c.world.players[p];
            let r = Rect::new(area.x, area.y + k as f32 * 42.0, area.w - 14.0, 42.0);
            let y = r.y + 7.0;
            spieler_zeile_kopf(ui, v, c, p, r);
            let col = if pl.fit >= 80.0 { Theme::gut() } else if pl.fit >= 60.0 { Theme::achtung() } else { Theme::problem() };
            ui.bar(area.x + 320.0, y + 10.0, 400.0, 10.0, pl.fit / 100.0, col);
            ui.text(&format!("{:.0} %", pl.fit), area.x + 730.0, y + 20.0, 16.0, col);
            ui.text(if c.world.schont(p) && pl.inj == 0 { crate::inhalt::t("ui.bl.schonen") } else if c.world.belastung_an(crate::belastung::DICHTE) && pl.profil.beine >= crate::regeln::f("belastung", "dichte.hinweis_ab") { crate::inhalt::t("ui.bl.viele_spiele") } else if pl.fit < 60.0 { crate::inhalt::t("ui.pages.pause_empfohlen") } else if pl.fit < 80.0 { crate::inhalt::t("ui.wort.belastet") } else { crate::inhalt::t("ui.wort.frisch") }, area.x + 820.0, y + 20.0, 16.0, Theme::text2());
            // strain light: colour and the biggest driver (medizin.py ampel)
            let (_, farbe, treiber) = c.ampel_von(p);
            let fc = [Theme::gut(), Theme::achtung(), Theme::problem()][farbe as usize];
            draw_circle(area.x + 1010.0, y + 14.0, 8.0, fc);
            ui.text(&format!("{} · {}", crate::inhalt::t(&format!("med.ampel.{}", ["gruen", "gelb", "rot"][farbe as usize])), crate::inhalt::t(&format!("med.ampel.{}", treiber[0].0))), area.x + 1026.0, y + 20.0, 16.0, Theme::text2()); // roh
        }
    }
}

/// The load plan (belastungsplan.rs): the estimated fitness on the next match days; a click on a number sets a rest.
fn belastungsplan(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    let area = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let spiele = c.plan_spiele();
    if spiele.is_empty() { ui.paragraph(t("ui.bp.keine"), area.x + 14.0, area.y + 30.0, 16.0, area.w - 28.0, Theme::text2()); return; }
    ui.text(&ui.fit(t("ui.bp.hinweis"), 14.0, area.w - 420.0), area.x + 10.0, area.y + 22.0, 14.0, Theme::text2());
    if ui.button(Rect::new(area.x + area.w - 224.0, area.y, 214.0, 34.0), t("ui.bp.uebernehmen"), true) {
        let n = c.pausen_uebernehmen();
        v.toast(&if n == 0 { t("ui.bp.niemand").to_string() } else { crate::tf!("ui.bp.gesetzt", n) }, true);
    }
    if !c.belastungsplan.pause.is_empty() && ui.button(Rect::new(area.x + area.w - 400.0, area.y, 164.0, 34.0), t("ui.bp.leeren"), false) { c.belastungsplan.pause.clear(); }
    let links = 300.0;
    let bw = (area.w - links - 14.0) / spiele.len() as f32;
    let kopf = area.y + 48.0;
    for (k, s) in spiele.iter().enumerate() {
        let (x, g) = (area.x + links + k as f32 * bw, &c.world.clubs[s.gegner]);
        let tag = crate::date::short(s.abs / crate::date::SEASON_DAYS, s.abs % crate::date::SEASON_DAYS);
        ui.text_center(&tag, x + bw / 2.0, kopf + 14.0, 13.0, Theme::text2());
        ui.text_center(&ui.fit(&crate::tf!(if s.heim { "ui.bp.heim" } else { "ui.bp.aus" }, g.name.clone()), 16.0, bw - 10.0), x + bw / 2.0, kopf + 34.0, 16.0, Theme::text());
        if ui.button(Rect::new(x + 8.0, kopf + 42.0, bw - 16.0, 26.0), t(if s.wichtig { "ui.bp.wichtig" } else { "ui.bp.normal" }), s.wichtig) { c.spiel_wichtig_setzen(s.abs, !s.wichtig); }
    }
    let elf: Vec<usize> = c.current_xi().iter().map(|x| x.1).collect();
    // who is out today for his rest still belongs to the eleven
    let elf: Vec<usize> = c.belastungsplan.stamm.as_ref().map_or(elf, |s| s.1.clone());
    let mut sq = elf.clone();
    let mut bank: Vec<usize> = c.squad().into_iter().filter(|p| !elf.contains(p) && c.world.players[*p].youth == 0).collect();
    bank.sort_by(|a, b| crate::wertung::beste_zuerst(&c.world.players[*a], &c.world.players[*b]));
    sq.extend(bank);
    let liste = Rect::new(area.x, kopf + 76.0, area.w, area.h - 124.0);
    let vis = (liste.h / 36.0) as usize;
    let start = scroll_rows(ui, v, liste, sq.len(), vis);
    let grenze = crate::regeln::f("belastung", "plan.pause_unter");
    for (k, &p) in sq.iter().skip(start).take(vis).enumerate() {
        let stamm = elf.contains(&p);
        let r = Rect::new(liste.x, liste.y + k as f32 * 36.0, liste.w - 14.0, 36.0);
        let pl = &c.world.players[p];
        zeilen_grund(ui, r, &pl.pos, false);
        ui.player_photo(r.x + 24.0, r.y + 18.0, 14.0, pl.id, &pl.name);
        ui.pos_tag(r.x + 46.0, r.y + 18.0, pos_de(&pl.pos));
        let name = ui.fit(&pl.name, 16.0, links - 100.0);
        ui.text(&name, r.x + 92.0, r.y + 23.0, 16.0, if stamm { Theme::text() } else { Theme::text2() });
        if ui.hit(Rect::new(r.x, r.y, links - 8.0, r.h)) { v.modal = Modal::Player(p); }
        let fit = c.plan_fitness(p, &spiele, stamm);
        for (i, s) in spiele.iter().enumerate() {
            let z = Rect::new(area.x + links + i as f32 * bw + 8.0, r.y + 4.0, bw - 16.0, 28.0);
            let Some(f) = fit[i] else { ui.text_center(t("ui.bp.verletzt"), z.x + z.w / 2.0, z.y + 19.0, 14.0, Theme::problem()); continue };
            let col = if f >= 80.0 { Theme::gut() } else if f >= grenze { Theme::achtung() } else { Theme::problem() };
            let pause = c.pause_am(p, s.abs);
            if stamm && ui.hover(z) { rrect(z.x, z.y, z.w, z.h, 5.0, Theme::ueberlagerung()); }
            if pause { rrect_line(z.x, z.y, z.w, z.h, 5.0, Theme::akzent()); }
            let text = if pause { crate::tf!("ui.bp.pause", format!("{f:.0}")) } else { format!("{f:.0} %") };
            ui.text_center(&text, z.x + z.w / 2.0, z.y + 19.0, 15.0, col);
            if stamm && ui.hit(z) { c.pause_setzen(p, s.abs, !pause); }
        }
    }
}
