use super::*;

pub(super) fn trainerteam(ui: &mut Ui, v: &mut View, c: &mut Career) {
    c.stab_an();
    // only the people employed; applicants are on the staff market (Personalmarkt)
    let r = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card_titled(r, crate::inhalt::t("ui.pages.unser_trainerteam"), Theme::akzent());
    ui.text(&crate::tf!("ui.pages.trainingsqualitaet_medizin_neue_leute_fi", format!("{:.0}", c.trainingsqualitaet()), format!("{:.0}", c.medizinqualitaet())), r.x + 14.0, r.y + 56.0, 16.0, Theme::text2());
    let spalte = (r.w - 28.0) / 2.0;
    let ra = Rect::new(r.x, r.y + 70.0, r.w, r.h - 74.0);
    let sr = bereich(ui, v, ra);
    let n = c.stab.len();
    for i in 0..n {
        if i >= c.stab.len() { break; }
        let (sx, yy) = (r.x + 14.0 + (i % 2) as f32 * spalte, r.y + 106.0 + (i / 2) as f32 * 72.0 - sr);
        let s = c.stab[i].clone();
        ui.personal_kopf(sx + 24.0, yy + 5.0, 24.0, &c.club().name, &s.name, crate::ui::Rolle::Stab);
        ui.text_semi(&s.name, sx + 62.0, yy, 19.0, Theme::text());
        // his contract's last day, and how much he got better since he is with us
        let rest = s.bis.saturating_sub(c.abs());
        let nx = sx + 62.0 + ui.measure_semi(&s.name, 19.0) + 12.0;
        let plus = (s.f.round() - s.leben.start.round()) as i32;
        let mut info = crate::tf!("ui.stab.bis", crate::date::short(s.bis / crate::date::SEASON_DAYS, s.bis % crate::date::SEASON_DAYS));
        if s.leben.start > 0.0 && plus > 0 { info = format!("{info} · {}", crate::tf!("ui.stab.plus", plus)); }
        ui.text(&ui.fit(&info, 14.0, sx + spalte - 24.0 - 240.0 - nx), nx, yy, 14.0, if rest <= 120 { Theme::achtung() } else { Theme::text2() });
        if c.stab_verlaengerbar(&s.name) && ui.button(Rect::new(sx + spalte - 244.0, yy - 14.0, 106.0, 28.0), crate::inhalt::t("ui.pages.verlaengern"), false) {
            let lohn = c.stab_wunsch(&s.name);
            c.stab_verlaengern(&s.name, lohn);
            v.toast(&crate::tf!("ui.stab.verlaengert_toast", s.name.clone(), crate::world::lohn(lohn)), true);
        }
        draw_rectangle(sx, yy + 40.0, spalte - 24.0, 1.0, Theme::linie());
        let sx = sx + 62.0;
        let spalte = spalte - 62.0;
        let bereich = if s.rolle == 0 { format!(" ({})", crate::personal::bereiche_t()[s.bereich as usize % 5]) } else { String::new() };
        let jahre = s.bis.saturating_sub(c.abs()) / crate::date::SEASON_DAYS;
        ui.text(&crate::tf!(crate::world::lohn_key("ui.pages.koennen_im_jahr_vertrag_noch", "ui.lohn.personal_zeile"), crate::personal::rollen_de_t()[s.rolle as usize % 5], bereich, format!("{:.0}", s.f), crate::world::lohn(s.gehalt), jahre.max(1), if jahre <= 1 { crate::inhalt::t("vertraege.jahr") } else { crate::inhalt::t("gl.kd.alter.unter") }), sx, yy + 20.0, 14.0, Theme::text2());
        if ui.button(Rect::new(sx + spalte - 130.0, yy - 14.0, 106.0, 28.0), crate::inhalt::t("aka.entlassen.ja"), false) { c.stab_entlassen(i); v.toast(crate::inhalt::t("aka.entlassen.ja"), true); break; }
    }
    bereich_ende(ra, sr, r.y + 106.0 + ((n + 1) / 2) as f32 * 72.0 - sr);
}

/// The staff market: applicants and free people for every role, with their values, salary and a hire button.
pub(super) fn personalmarkt(ui: &mut Ui, v: &mut View, c: &mut Career) {
    c.stab_an();
    let w = (cbreite() - 24.0) / 3.0;
    let karte = |k: usize, titel: &str, ui: &mut Ui| { let r = Rect::new(x0() + 4.0 + k as f32 * (w + 10.0), seite_oben(), w, hoehe() - seite_oben() - 16.0); ui.card_titled(r, titel, if k == 1 { Theme::gold() } else { Theme::akzent() }); r };
    // name, value lines and salary on the left; the right column stays free for the button
    let zeile = |ui: &mut Ui, r: Rect, yy: f32, rolle: crate::ui::Rolle, name: &str, werte: &[String], gehalt: f64| -> bool {
        ui.figur(r.x + 36.0, yy + 8.0, 22.0, name, rolle);
        draw_rectangle(r.x + 14.0, yy + 8.0 + 18.0 * (werte.len() + 1) as f32, r.w - 28.0, 1.0, Theme::linie());
        ui.text_semi(&ui.fit(name, 17.0, r.w - 196.0), r.x + 70.0, yy, 17.0, Theme::text());
        for (k, w) in werte.iter().chain(std::iter::once(&if crate::world::geldanzeige().woche { crate::world::lohn(gehalt) } else { crate::tf!("uebersicht.gehalt_jahr", money(gehalt)) })).enumerate() {
            ui.text(&ui.fit(w, 14.0, r.w - 196.0), r.x + 70.0, yy + 20.0 + 18.0 * k as f32, 14.0, Theme::text2());
        }
        ui.button(Rect::new(r.x + r.w - 120.0, yy - 14.0, 106.0, 28.0), crate::inhalt::t("menu.staff.reiter.1"), false)
    };
    let bewerber = c.stab_bewerber();
    let spalten: [(&str, &[u8]); 2] = [(crate::inhalt::t("ui.pages.trainer_und_co_trainer"), &[0, 1]), (crate::inhalt::t("ui.pages.aerzte_physios_jugendleiter"), &[2, 3, 4])];
    for (k, (titel, rollen)) in [(0usize, spalten[0]), (2, spalten[1])] {
        let r = karte(k, titel, ui);
        let ra = innen(r);
        let sr = bereich(ui, v, ra);
        let mut yy = r.y + 64.0 - sr;
        for (i, s) in bewerber.iter().enumerate().filter(|(_, s)| rollen.contains(&s.rolle)) {
            let bereich = if s.rolle == 0 { format!(" ({})", crate::personal::bereiche_t()[s.bereich as usize % 5]) } else { String::new() };
            let name = c.ehemaliger_vermerk(&s.name).map_or(s.name.clone(), |x| format!("{} · {x}", s.name));
            if zeile(ui, r, yy, crate::ui::Rolle::Stab, &name, &[crate::tf!("ui.pages.koennen", crate::personal::rollen_de_t()[s.rolle as usize % 5], bereich, format!("{:.0}", s.f))], s.gehalt) {
                match c.stab_einstellen(i) { Ok(()) => v.toast(crate::inhalt::t("ui.pages.eingestellt"), true), Err(e) => v.toast(&e, false) }
                return;
            }
            yy += 72.0;
        }
        bereich_ende(ra, sr, yy);
    }
    let r = karte(1, crate::inhalt::t("scouting.scouts"), ui);
    let ra = innen(r);
    let sr = bereich(ui, v, ra);
    let mut yy = r.y + 64.0 - sr;
    for (i, (name, pe)) in c.bewerber().into_iter().enumerate() {
        let w: Vec<String> = crate::scouting::faehigkeiten_t().iter().zip(pe.f.iter()).map(|(n, x)| format!("{n} {x:.0}")).collect();
        let name = c.ehemaliger_vermerk(&name).map_or(name.clone(), |x| format!("{name} · {x}"));
        if zeile(ui, r, yy, crate::ui::Rolle::Scout, &name, &[w[..2].join(" · "), w[2..].join(" · ")], pe.gehalt) {
            match c.scout_einstellen(i) { Ok(()) => v.toast(crate::inhalt::t("ui.pages.scout_eingestellt"), true), Err(e) => v.toast(&e, false) }
            return;
        }
        yy += 90.0;
    }
    bereich_ende(ra, sr, yy);
}

/// How an application stands, in a few words.
fn bewerbung_stand(x: &crate::bewerbung::Bewerbung) -> String {
    let tag = |abs: u32| date::short(abs / date::SEASON_DAYS, abs % date::SEASON_DAYS);
    if x.angebot { crate::tf!("tm.stand.zusage", tag(x.halten_bis)) } else if !x.frei { crate::tf!("tm.stand.wartet", tag(crate::bewerbung::verfall(x.seit))) } else if x.entscheid > 0 { crate::tf!("tm.stand.beraet", tag(x.entscheid)) } else { crate::inhalt::t("tm.stand.fragen").into() }
}
/// Opens the plan for a club, filled with the own formation and style.
pub fn bewerbung_oeffnen(v: &mut View, c: &Career, cl: usize) { v.plan = c.plan_vorlage(); v.modal = Modal::Bewerbung(cl); }
/// The plan for a club: what one sees of the club, then formation, style, one or two aims and the season goal.
pub fn bewerbung_modal(ui: &mut Ui, v: &mut View, c: &mut Career, cl: usize) {
    use crate::bewerbung::{vorhaben_t, ziel_t, ziele, VORHABEN};
    let t = crate::inhalt::t;
    let k = &c.world.clubs[cl];
    let frei = k.manager == "Interimstrainer"; // roh
    let r = Rect::new(breite() / 2.0 - 440.0, (hoehe() / 2.0 - 320.0).max(20.0), 880.0, 640.0);
    rrect(r.x, r.y, r.w, r.h, 6.0, Theme::flaeche());
    let (x, w) = (r.x + 24.0, r.w - 48.0);
    crate::ui::buehne(Rect::new(r.x, r.y, r.w, 96.0), club_color(c, cl).0);
    ui.club_crest(r.x + 60.0, r.y + 48.0, 32.0, k.id, club_color(c, cl).0, &k.short);
    ui.kursiv(&ui.fit(&k.name, 30.0, w - 90.0), r.x + 112.0, r.y + 46.0, 30.0, WHITE);
    ui.text_passend(&crate::tf!("tm.plan.lage", c.world.leagues[k.league].anzeige(), c.world.rank_of(cl), k.goal_pos, t(&format!("tm.persona.{}", c.persona_von(cl)))), r.x + 112.0, r.y + 74.0, 15.0, w - 92.0, 1, alpha(WHITE, 0.88)); // roh
    let kader: Vec<&crate::world::Player> = k.squad.iter().map(|&p| &c.world.players[p]).filter(|p| p.youth == 0).collect();
    let anzahl = |teil: usize| kader.iter().filter(|p| crate::world::part_of(&p.pos) == teil).count();
    let alter = kader.iter().map(|p| p.age as f32).sum::<f32>() / kader.len().max(1) as f32;
    ui.text_passend(&crate::tf!("tm.plan.kader", anzahl(1), anzahl(2), anzahl(3), crate::entwicklung::komma(alter), money(k.balance)), x, r.y + 124.0, 15.0, w, 1, Theme::text2());
    let mut y = r.y + 158.0;
    let titel = |ui: &Ui, s: &str, y: f32| ui.text_semi(s, x, y, 14.0, Theme::gedaempft());
    titel(ui, t("tm.plan.formation"), y);
    if let Some(i) = ui.segment(Rect::new(x, y + 8.0, w, 36.0), &crate::world::FORMATIONS, v.plan.formation) { v.plan.formation = i; }
    y += 74.0;
    titel(ui, t("tm.plan.stil"), y);
    let bw = (w - 3.0 * 8.0) / 4.0;
    for (i, s) in crate::taktik9::IDEEN.iter().enumerate() {
        let br = Rect::new(x + (i % 4) as f32 * (bw + 8.0), y + 8.0 + (i / 4) as f32 * 40.0, bw, 34.0);
        if ui.button(br, t(&format!("ui.t9.idee.{s}")), v.plan.stil == i) { v.plan.stil = i; } // roh
    }
    y += 154.0;
    titel(ui, t("tm.plan.vorhaben"), y);
    for i in 0..VORHABEN.len() {
        let an = v.plan.vorhaben.contains(&i);
        if ui.button(Rect::new(x + i as f32 * (bw + 8.0), y + 8.0, bw, 36.0), vorhaben_t(i), an) {
            if an { v.plan.vorhaben.retain(|&q| q != i); } else { v.plan.vorhaben.push(i); if v.plan.vorhaben.len() > 2 { v.plan.vorhaben.remove(0); } }
        }
    }
    y += 74.0;
    titel(ui, t("tm.plan.ziel"), y);
    let zl = ziele(&c.world, cl);
    let namen: Vec<String> = zl.iter().map(|z| if z.1 > 1 { crate::tf!("tm.plan.ziel_platz", ziel_t(z.0), z.1) } else { ziel_t(z.0).to_string() }).collect();
    if let Some(i) = ui.segment(Rect::new(x, y + 8.0, w, 36.0), &namen.iter().map(|s| s.as_str()).collect::<Vec<_>>(), zl.iter().position(|z| Some(z.0) == v.plan.ziel).unwrap_or(usize::MAX)) { v.plan.ziel = Some(zl[i].0); }
    y += 72.0;
    ui.text_passend(t(if frei { "tm.plan.hinweis_frei" } else { "tm.plan.hinweis_wackelt" }), x, y, 14.0, w, 2, Theme::text2());
    let by = r.y + r.h - 60.0;
    if ui.button_gold(Rect::new(x, by, 300.0, 44.0), t(if frei { "tm.plan.senden" } else { "tm.interesse" })) {
        match c.bewerben(cl, v.plan.clone()) {
            Ok(()) => { v.modal = Modal::None; v.toast(t(if frei { "ui.pages.bewerbung_laeuft_fragen_im_posteingang" } else { "tm.vorgemerkt" }), true); }
            Err(e) => { v.toast(&e, false); ui.play(crate::id("fehler")); }
        }
        return;
    }
    if ui.button(Rect::new(r.x + r.w - 160.0, by, 136.0, 44.0), t("aktion.schliessen"), false) || is_key_pressed(KeyCode::Escape) { v.modal = Modal::None; }
}

// ================================================================ Trainerprofil
/// The coach market: vacant posts and hot seats with league, place, board, budget and goal; apply where we may.
pub(super) fn trainermarkt(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    let r = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card_titled(r, t("tm.titel"), Theme::akzent());
    let hinweis = if c.fired { t("tm.hinweis_frei") } else { t("tm.hinweis_im_amt") };
    ui.text(hinweis, r.x + 14.0, r.y + 56.0, 14.0, Theme::text2());
    let markt = c.trainermarkt();
    if markt.is_empty() { ui.text(t("ui.pages.gerade_ist_kein_passender_posten"), r.x + 14.0, r.y + 90.0, 16.0, Theme::text2()); return; }
    let kopf = [(t("ui.wort.gross_verein"), 60.0), (t("tm.liga"), 320.0), (t("tm.platz"), 500.0), (t("tm.praesidium"), 555.0), (t("tm.budget"), 665.0), (t("tm.ziel"), 765.0)];
    for (n, x) in kopf { ui.text(n, r.x + x, r.y + 86.0, 13.0, Theme::gedaempft()); }
    let area = Rect::new(r.x, r.y + 96.0, r.w, r.h - 100.0);
    let vis = ((area.h - 8.0) / 44.0) as usize;
    let start = scroll_rows(ui, v, area, markt.len(), vis);
    for (k, &(cl, frei, ok, grund)) in markt.iter().skip(start).take(vis).enumerate() {
        let y = area.y + 6.0 + k as f32 * 44.0;
        let k_ = &c.world.clubs[cl];
        if ui.hover(Rect::new(r.x + 6.0, y, r.w - 12.0, 40.0)) { rrect(r.x + 6.0, y, r.w - 12.0, 40.0, 6.0, Theme::erhoehung()); }
        draw_rectangle(r.x + 6.0, y + 42.0, r.w - 12.0, 1.0, Theme::linie());
        let (c1, _) = club_color(c, cl);
        ui.club_crest(r.x + 30.0, y + 20.0, 15.0, k_.id, c1, &k_.short);
        ui.text_semi(&ui.fit(&k_.name, 16.0, 245.0), r.x + 60.0, y + 26.0, 16.0, Theme::text());
        ui.text(&ui.fit(&c.world.leagues[k_.league].anzeige(), 14.0, 170.0), r.x + 320.0, y + 26.0, 14.0, Theme::text2());
        ui.text(&c.world.rank_of(cl).to_string(), r.x + 500.0, y + 26.0, 14.0, Theme::text());
        ui.text(t(&format!("tm.persona.{}", c.persona_von(cl))), r.x + 555.0, y + 26.0, 14.0, Theme::text2()); // roh
        ui.text(&money(c.world.job_budget(cl)), r.x + 665.0, y + 26.0, 14.0, Theme::text());
        ui.text(&crate::tf!("jv.platz", k_.goal_pos), r.x + 765.0, y + 26.0, 14.0, Theme::text2());
        let bx = Rect::new(r.x + r.w - 190.0, y + 5.0, 176.0, 30.0);
        // no coach's name here: invented pressure never stands next to a real person
        if let Some(x) = c.bewerbung_bei(cl) {
            let stand = bewerbung_stand(x);
            let ganz = ui.einzeilig(&stand, 13.0, bx.x - r.x - 857.0).2;
            ui.text_passend(&stand, r.x + 845.0, y + if ganz { 26.0 } else { 19.0 }, 13.0, bx.x - r.x - 857.0, 2, Theme::akzent());
            if ui.button(bx, t("tm.zurueckziehen"), false) { c.bewerbung_zurueckziehen(cl); v.toast(t("tm.zurueckgezogen"), true); return; }
            continue;
        }
        ui.text_passend(t(if frei { "tm.frei" } else if k_.pressure >= 0.7 * k_.patience { "tm.wackelt_stark" } else { "tm.wackelt" }), r.x + 845.0, y + 26.0, 13.0, bx.x - r.x - 857.0, 1, if frei { Theme::gut() } else { Theme::achtung() });
        if ok {
            if ui.button(bx, t(if frei { "lb.antwort.bewerben" } else { "tm.interesse" }), frei) { bewerbung_oeffnen(v, c, cl); }
        } else {
            ui.text_passend(t(&format!("tm.grund.{grund}")), bx.x, y + 19.0, 13.0, bx.w, 2, Theme::gedaempft()); // roh
        }
    }
}
