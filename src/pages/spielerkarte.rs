use super::*;

/// The way into talks about a player: for one of another club the choice between transfer and loan, else the talks at once.
pub fn anfrage_oeffnen(v: &mut View, c: &mut Career, p: usize, leihe: bool) {
    match anfrage_fenster(c, p, leihe) { Ok(m) => v.modal = m, Err(e) => v.toast(&e, false) }
}
/// The window it opens, or why none. Every way to him (menus, lists, messages, the controller) ends here once he has a
/// move agreed.
pub(crate) fn anfrage_fenster(c: &mut Career, p: usize, leihe: bool) -> Result<Modal, String> {
    if let Some(g) = c.schon_vergeben(p) { return Err(g); }
    let pl = &c.world.players[p];
    if pl.team >= 0 && pl.team != c.own as i32 && pl.leihe.is_none() { return Ok(Modal::Anfrage(p, leihe)); }
    c.open_neg(p).map(Modal::Neg)
}
/// Transfer or loan in one window (Fabian 14.12.); a loan with its duration and buy terms. It comes before the talks,
/// because a club also lends players it would never sell.
pub fn anfrage_modal(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize, leihe: bool) {
    const MONATE: [u32; 4] = [6, 12, 18, 24];
    let t = crate::inhalt::t;
    let pl = c.world.players[p].clone();
    if pl.team < 0 { v.modal = Modal::None; return; }
    // what would refuse the click stands here at once (Kai), the button is off
    let grund = if leihe { c.schon_vergeben(p).or_else(|| c.vertrag_kurz_grund(p)).or_else(|| c.kaderregel_verstoss(c.own, p)) } else { c.neg_grund(p) };
    // the work permit (England): the verdict and its points, before any offer
    let erlaubnis = c.erlaubnis_zeilen(p);
    // with the window shut the day he would come stands here before anything is asked
    let termin = c.vollzug_am().filter(|_| grund.is_none() && !(c.vorvertrag_moeglich(p) && !leihe));
    let th = if termin.is_some() { 26.0 } else { 0.0 };
    let r = Rect::new(breite() / 2.0 - 300.0, 220.0, 600.0, th + if !leihe { 396.0 } else if grund.is_some() { 498.0 } else { 474.0 } + if erlaubnis.is_some() { 52.0 } else { 0.0 });
    rrect(r.x, r.y, r.w, r.h, 6.0, Theme::flaeche());
    let (x, w) = (r.x + 24.0, r.w - 48.0);
    fenster_buehne(ui, c, p, Rect::new(r.x, r.y, r.w, 132.0), &crate::tf!("ui.pages.jahre_verein", pl.age, c.world.clubs[pl.team as usize].name.clone()));
    if let Some(i) = ui.segment(Rect::new(x, r.y + 148.0, w, 40.0), &[t("ui.anfrage.transfer"), t("ui.verein.art_leihe")], leihe as usize) { v.modal = Modal::Anfrage(p, i == 1); }
    if leihe {
        let (m, k) = v.leih_wahl;
        if let Some(i) = ui.segment(Rect::new(x, r.y + 216.0, w, 36.0), &[t("ui.leihe.m6"), t("ui.leihe.m12"), t("ui.leihe.m18"), t("ui.leihe.m24")], m) { v.leih_wahl.0 = i; }
        if let Some(i) = ui.segment(Rect::new(x, r.y + 264.0, w, 36.0), &[t("ui.leihe.ohne_kauf"), t("ui.leihe.kaufoption"), t("ui.leihe.kaufpflicht")], k) { v.leih_wahl.1 = i; }
        for (i, z) in c.leih_kosten_zeilen(p, MONATE[m.min(3)], k.min(2) as u8).iter().enumerate() { ui.text_passend(z, x, r.y + 330.0 + i as f32 * 26.0, 16.0, w, 1, Theme::text()); }
    } else {
        ui.text(&crate::tf!("ui.pages.wert_gehalt", c.wert_text(p), c.lohn_text(p)), x, r.y + 232.0, 16.0, Theme::text());
        ui.text(&crate::tf!("ui.pages.vertrag_bis_preis", date::START_YEAR as u32 + pl.contract_end + 1, money(c.ask_price(p))), x, r.y + 258.0, 16.0, Theme::text());
    }
    if let Some(ab) = termin { ui.text_passend(&crate::tf!("ui.anfrage.termin", crate::wechseltermin::tag(ab)), x, r.y + if leihe { 408.0 } else { 284.0 }, 16.0, w, 1, Theme::achtung()); }
    let by = r.y + r.h - 64.0;
    let (knopf, wort) = (Rect::new(x, by, 260.0, 44.0), t(if leihe { "ui.leihe.anfragen" } else { "ui.wort.gross_verhandeln" }));
    if let Some((urteil, teile, ok)) = &erlaubnis {
        let y = th + if leihe { r.y + 412.0 } else { r.y + 286.0 };
        ui.text_passend(urteil, x, y, 16.0, w, 1, if *ok { Theme::gut() } else { Theme::problem() });
        ui.text_passend(teile, x, y + 23.0, 14.0, w, 1, Theme::text2());
    }
    if let Some(g) = &grund {
        // the red line above says it already
        if c.erlaubnis_verstoss(c.own, p).as_ref() != Some(g) { ui.paragraph(g, x, if leihe { by - 18.0 } else { by - 44.0 }, 15.0, w, Theme::problem()); }
        rrect(knopf.x, knopf.y, knopf.w, knopf.h, 6.0, Theme::ueberlagerung());
        ui.text_center(wort, knopf.x + knopf.w / 2.0, knopf.y + 28.0, 17.0, Theme::gedaempft());
    } else if ui.button_gold(knopf, wort) {
        let (m, k) = v.leih_wahl;
        match if leihe { c.leihanfrage(p, MONATE[m.min(3)], k.min(2) as u8) } else { c.open_neg(p) } {
            Ok(i) => { v.modal = Modal::Neg(i); ui.play(crate::id("angebot")); }
            Err(e) => { v.toast(&e, false); ui.play(crate::id("fehler")); }
        }
        return;
    }
    if ui.button(Rect::new(r.x + r.w - 160.0, by, 136.0, 44.0), t("aktion.schliessen"), false) || is_key_pressed(KeyCode::Escape) { v.modal = Modal::None; }
}

// ================================================================ player profile modal
pub fn player_modal(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize) {
    let r = Rect::new(breite() / 2.0 - 380.0, 110.0, 760.0, 640.0);
    rrect(r.x, r.y, r.w, r.h, 6.0, Theme::flaeche());
    let pl = c.world.players[p].clone();
    let clubname = if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else if pl.team == -1 { crate::inhalt::t("ui.wort.vereinslos").into() } else { crate::inhalt::t("ui.pages.karriereende").into() };
    fenster_buehne(ui, c, p, Rect::new(r.x, r.y, r.w, 132.0), &crate::tf!("ui.pages.jahre_verein", pl.age, clubname));
    let (lo, hi) = c.anzeige_range(p);
    let mut y = r.y + 170.0;
    let items = [
        (crate::inhalt::t("ui.pages.staerke"), c.staerke_text(p)),
        (crate::inhalt::t("ui.kader.kopf.potenzial"), crate::scouting::spanne_text(c.anzeige_pot_range(p))),
        (crate::inhalt::t("ui.kader.kopf.marktwert"), c.wert_text(p)),
        (crate::inhalt::t("ui.kader.kopf.gehalt"), c.lohn_text(p)),
        (crate::inhalt::t("ui.kader.kopf.vertrag"), if pl.team >= 0 { crate::tf!("zentrale.bis", c.vertrag_text(p)) } else { c.vertrag_text(p) }),
    ];
    for (i, (k, val)) in items.iter().enumerate() {
        let x = r.x + 24.0 + i as f32 * 146.0;
        ui.text_semi(k, x, y, 13.0, Theme::gedaempft());
        ui.title(val, x, y + 30.0, (24.0 * 140.0 / ui.measure_title(val, 24.0).max(1.0)).min(24.0), if i == 0 { Theme::wert_spanne((lo, hi)) } else { Theme::text() });
    }
    gesamt_tipp(ui, c, p, Rect::new(r.x + 24.0, y - 14.0, 130.0, 50.0));
    y += 70.0;
    let own = pl.team == c.own as i32;
    let unser = c.gehoert_uns(p);
    if unser || c.know_of(p) >= 0.6 {
        for (i, (k, val, col)) in [(crate::inhalt::t("uebersicht.fitness"), pl.fit, Theme::gut()), (crate::inhalt::t("kader.moral"), pl.morale, Theme::akzent()), (crate::inhalt::t("zentrale.k.form"), (pl.form + 6.0) / 12.0 * 100.0, Theme::achtung())].iter().enumerate() {
            let yy = y + i as f32 * 30.0;
            ui.text(k, r.x + 24.0, yy + 12.0, 16.0, Theme::text2());
            ui.bar(r.x + 110.0, yy + 2.0, 260.0, 8.0, val / 100.0, *col);
        }
        if unser && pl.ps.an {
            let typ = c.charaktertyp(p).map(|t| crate::mensch::typ_name(t)).unwrap_or(crate::inhalt::t("gs.kontext.form.mittel"));
            ui.text(&crate::tf!("profil.kurz_text", typ, crate::mensch::rolle_name(pl.ps.rolle)), r.x + 400.0, y + 12.0, 16.0, Theme::text());
        } else {
            let pers = [crate::inhalt::t("ui.pages.sachlich_und_fair"), crate::inhalt::t("ui.pages.hat_den_blick_fuers_geld"), crate::inhalt::t("ui.pages.treu_und_loyal"), crate::inhalt::t("ui.pages.sehr_ehrgeizig"), crate::id("heimatverbunden")][pl.persona as usize];
            ui.text(&crate::tf!("pm.zeile.persoenlichkeit", c.charaktertyp(p).map_or(pers, crate::mensch::typ_name)), r.x + 400.0, y + 12.0, 16.0, Theme::text());
        }
        ui.text(&crate::tf!("ui.pages.ins", ideas_t()[c.tactic.idea()], fit_text(c.system_fit(p))), r.x + 400.0, y + 42.0, 16.0, Theme::text());
        if pl.inj > 0 { ui.text(&crate::tf!("ui.pages.verletzt_tage", pl.inj_name, pl.inj), r.x + 400.0, y + 72.0, 16.0, Theme::problem()); }
    } else {
        // what the knowledge shows (scouting.toml sterne.stufen): stars, then 30 % / 60 % / all abilities, character, traits
        let st = c.sicht(p);
        let (lo2, hi2) = c.anzeige_range(p);
        let mut zeilen = vec![];
        if st >= 1 { zeilen.push(crate::tf!("ui.pages.einschaetzung_bis", crate::scouting::sterne_text(crate::scouting::sterne(lo2)), crate::scouting::sterne_text(crate::scouting::sterne(hi2)))); }
        if st >= 2 && pl.attrs.len() == 25 {
            let anteil = crate::mensch::arr("scouting", "sterne.einzelwerte_anteil")[st].as_f64().unwrap();
            let n = (25.0 * anteil).round() as usize;
            let mut idx: Vec<usize> = (0..25).collect();
            idx.sort_by(|a, b| pl.attrs[*b].partial_cmp(&pl.attrs[*a]).unwrap());
            let w: Vec<String> = idx.iter().take(n.min(6)).map(|&k| format!("{} {:.0}", crate::pesdb::attr_de_t()[k], pl.attrs[k])).collect();
            zeilen.push(crate::tf!("ui.pages.bekannt_von_25_werten", n, w.join(", ")));
        }
        if st >= 3 { if let Some(t) = c.charaktertyp(p) { zeilen.push(crate::tf!("pm.zeile.persoenlichkeit", crate::mensch::typ_name(t))); } }
        if st >= 5 { zeilen.push(crate::tf!("ui.pages.verletzungsanfaellig", if pl.inj > 0 || pl.age >= 31 { crate::inhalt::t("ui.pages.eher_ja") } else { crate::inhalt::t("ui.wort.nein") })); }
        if zeilen.is_empty() { zeilen.push(crate::inhalt::t("ui.pages.ueber_ihn_weisst_du_noch").into()); }
        for (k, z) in zeilen.iter().enumerate() { ui.text(&ui.fit(z, 16.0, r.w - 48.0), r.x + 24.0, y + 12.0 + k as f32 * 24.0, 16.0, Theme::text2()); }
    }
    y += 100.0;
    if own && pl.ps.an {
        let mut tr = pl.ps.treiber.clone();
        tr.sort_by(|a, b| b.1.abs().partial_cmp(&a.1.abs()).unwrap());
        let words: Vec<String> = tr.iter().take(4).filter(|x| x.1.abs() >= 0.5).map(|x| format!("{} {}", crate::mensch::treiber_name(&x.0), if x.1 > 0.0 { crate::inhalt::t("ui.pages.hebt") } else { crate::inhalt::t("ui.pages.drueckt") })).collect();
        let mut st: Vec<(usize, f32)> = (0..9).map(|i| (i, crate::mensch::cw(&pl, i))).collect();
        st.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let stark = crate::tf!("ui.pages.ausgepraegt", crate::mensch::wert_name(st[0].0), crate::mensch::wert_name(st[1].0));
        ui.text(&if words.is_empty() { crate::inhalt::t("ui.pages.nichts_drueckt_auf_seine_stimmung").to_string() } else { crate::tf!("ui.pages.was_ihn_bewegt", words.join(", ")) }, r.x + 24.0, y, 15.0, Theme::text2());
        ui.text(&crate::tf!("ui.pages.vertrauen_in_dich", stark, match c.vertrauen(p) as i32 { 0..=29 => crate::inhalt::t("ui.wort.niedrig"), 30..=59 => crate::inhalt::t("ui.wort.mittel"), _ => crate::inhalt::t("ui.wort.hoch") }), r.x + 24.0, y + 22.0, 15.0, Theme::text2());
    }
    y += 44.0;
    ui.text_semi(crate::inhalt::t("ui.wort.gross_saison"), r.x + 24.0, y, 14.0, Theme::gedaempft());
    let (spiele, tore, vorlagen) = pl.saison_zahlen();
    ui.text(&crate::tf!("ui.pages.spiele_tore_vorlagen_note", spiele, tore, vorlagen, if pl.rn > 0 { format!("{:.2}", pl.avg_rating()) } else { "–".into() }), r.x + 24.0, y + 26.0, 18.0, Theme::text());
    for (j, rt) in pl.last.iter().enumerate() { ui.note_pill(r.x + 50.0 + j as f32 * 52.0, y + 56.0, *rt); }
    y += 90.0;
    if c.know_of(p) < 1.0 && !own {
        let rep = c.report_text(p);
        ui.paragraph(&rep, r.x + 24.0, y, 15.0, r.w - 48.0, Theme::text2());
    }
    let by = r.y + r.h - 60.0;
    if own {
        if ui.button(Rect::new(r.x + 24.0, by, 180.0, 40.0), crate::inhalt::t("aktion.verlaengern"), false) { match c.open_neg(p) { Ok(i) => { v.modal = Modal::Neg(i); return; } Err(e) => v.toast(&e, false) } }
        if ui.button(Rect::new(r.x + 216.0, by, 180.0, 40.0), if pl.listed { crate::inhalt::t("kue.btn.liste_aus") } else { crate::inhalt::t("ui.pages.auf_transferliste") }, pl.listed) { c.wieder_verkaeuflich(p); c.world.players[p].listed = !pl.listed; }
        ui.text(&crate::tf!("liga.nummer", pl.no), r.x + 560.0, by - 72.0, 15.0, Theme::text2());
        if ui.button(Rect::new(r.x + 676.0, by - 90.0, 26.0, 26.0), "−", false) { if let Err(e) = c.rueckennummer(p, -1) { v.toast(&e, false); } }
        if ui.button(Rect::new(r.x + 706.0, by - 90.0, 26.0, 26.0), "+", false) { if let Err(e) = c.rueckennummer(p, 1) { v.toast(&e, false); } }
        if pl.leihe.as_ref().map_or(false, |l| l.von != c.own && l.option > 0.0) {
            if ui.button_gold(Rect::new(r.x + 24.0, by - 50.0, 260.0, 40.0), &crate::tf!("ui.pages.kaufoption", money(pl.leihe.as_ref().unwrap().option))) { match c.kaufoption(p) { Ok(()) => v.toast(crate::inhalt::t("ui.pages.kaufoption_gezogen"), true), Err(e) => v.toast(&e, false) } }
        } else if pl.leihe.is_none() && ui.button(Rect::new(r.x + 24.0, by - 50.0, 180.0, 40.0), crate::inhalt::t(if pl.ps.leihliste { "ui.leihe.von_liste" } else { "ui.leihe.auf_leihliste" }), pl.ps.leihliste) {
            if pl.ps.leihliste { c.world.players[p].ps.leihliste = false; } else { match c.leihe_abgeben(p) { Ok(()) => { c.partner_fragen(p, true); v.toast(crate::inhalt::t("ui.leihe.auf_liste"), true) }, Err(e) => v.toast(&e, false) } }
        }
        // first or extended squad
        if ui.button(Rect::new(r.x + 24.0, by - 94.0, 260.0, 34.0), crate::inhalt::t(if pl.ps.erweitert { "ui.kader.in_erste" } else { "ui.kader.in_erweitert" }), pl.ps.erweitert) { c.world.players[p].ps.erweitert = !pl.ps.erweitert; }
        if pl.youth > 0 && ui.button(Rect::new(r.x + 296.0, by - 94.0, 220.0, 34.0), crate::inhalt::t("ui.pages.zu_den_profis"), false) { akademie::hochziehen(v, c, p); v.modal = Modal::None; return; }
        // a young first-team player back to the U19 (t2-ecom, Discord 26.11.)
        if pl.age <= 19 && pl.youth == 0 && ui.button(Rect::new(r.x + 296.0, by - 94.0, 220.0, 34.0), crate::inhalt::t(if c.amateurjugend() { "ui.jugend.amateure.u19_knopf" } else { "ui.u19.knopf" }), false) { match c.zur_u19(p) { Ok(t) => { v.toast(&t, true); v.modal = Modal::None; return; } Err(e) => v.toast(&e, false) } }
        if let Some((pos, bis)) = &pl.ps.umschulung {
            ui.text(&crate::tf!("ui.pages.lernt_noch_tage", pos_de(pos), bis.saturating_sub(c.abs())), r.x + 300.0, by - 26.0, 15.0, Theme::text2());
            if ui.button(Rect::new(r.x + 640.0, by - 44.0, 120.0, 28.0), crate::inhalt::t("ui.personal.abbrechen"), false) { c.umschulung_abbrechen(p); }
        }
        else {
            ui.text(crate::inhalt::t("ui.pages.umschulen"), r.x + 300.0, by - 42.0, 14.0, Theme::gedaempft());
            for (k, pos) in [crate::id("GK"), crate::id("CB"), crate::id("LB"), crate::id("RB"), crate::id("DMF"), crate::id("CMF"), crate::id("AMF"), crate::id("LMF"), crate::id("RMF"), crate::id("LWF"), crate::id("RWF"), crate::id("SS"), crate::id("CF")].into_iter().filter(|x| *x != pl.pos).enumerate() {
                // three letters in some languages: written over the button, whose own margins are too wide for them
                let kn = Rect::new(r.x + 298.0 + k as f32 * 37.0, by - 34.0, 35.0, 26.0);
                let los = ui.button(kn, "", false);
                ui.text_center(pos_de(pos), kn.x + kn.w / 2.0, kn.y + 17.5, 13.0, Theme::text());
                if los { match c.umschulen(p, pos) { Ok(t) => v.toast(&crate::tf!("ui.pages.umschulung_dauert_tage", t), true), Err(e) => v.toast(&e, false) } }
            }
        }
        if ui.button(Rect::new(r.x + 408.0, by, 160.0, 40.0), crate::inhalt::t("aka.entlassen.ja"), false) { match c.entlassung_gesperrt(p) { None => { v.modal = Modal::Entlassen(p); return; } Some(g) => v.toast(&g, false) } }
    } else if pl.team != -2 && !unser {
        let knopf = Rect::new(r.x + 24.0, by, 200.0, 40.0);
        if knopf_vergeben(ui, c, p, knopf) {} else if ui.button_gold(knopf, crate::inhalt::t("ui.wort.gross_verhandeln")) { anfrage_oeffnen(v, c, p, false); return; }
        if pl.team >= 0 && pl.profil.klauseln.ausstieg > 0.0 && c.fester_wechsel(p).is_none() && c.feature("berater") && c.know_of(p) >= 0.6 // roh
            && ui.button(Rect::new(r.x + 24.0, by - 94.0, 300.0, 36.0), &crate::tf!("ui.wm.klausel.knopf", money(pl.profil.klauseln.ausstieg)), false) {
            match c.klausel_ziehen(p) { Ok(i) => { v.modal = Modal::Neg(i); return; } Err(e) => v.toast(&e, false) }
        }
    }
    if ui.button(Rect::new(r.x + r.w - 160.0, by, 136.0, 40.0), crate::inhalt::t("aktion.schliessen"), false) || is_key_pressed(KeyCode::Escape) { v.modal = Modal::None; }
    if ui.button(Rect::new(r.x + r.w - 160.0, r.y + 12.0, 136.0, 30.0), crate::inhalt::t("ui.pages.ganze_seite"), false) { v.sel_player = Some(p); v.modal = Modal::None; v.go(Page::Spielerprofil); }
}
