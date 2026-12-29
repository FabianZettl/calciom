use super::*;

pub(super) fn kader(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // the list first, portraits as the alternative (Fabian 24.11.)
    tabs(ui, v, &[crate::inhalt::t("kalender.ansicht.liste"), crate::inhalt::t("ui.pages.portraets"), crate::inhalt::t("bericht.statistik"), crate::inhalt::t("as.reiter.vertraege"), crate::inhalt::t("ui.kader.reiter_verliehen")]);
    if v.tab == 3 { vertraege(ui, v, c); return; }
    if v.tab == 4 { verliehen_liste(ui, v, c); return; }
    if v.tab != 1 { kader_list(ui, v, c); return; }
    kopfzahlen(ui, c, blick_x() - 16.0);
    let gw = blick_x() - 16.0 - x0();
    let sq = teil_kacheln(ui, v, c, Rect::new(x0() + 4.0, seite_oben(), gw - 4.0, 44.0));
    let ch = 156.0;
    // as many columns of at least 182 as fit, then the cards share the whole width (no gap before „Im Blick“ on wide windows)
    let cols = ((gw + 12.0) / 194.0).max(1.0) as usize;
    let cw = (gw - 2.0) / cols as f32 - 12.0;
    let rows = ((hoehe() - seite_oben() - 56.0) / (ch + 12.0)) as usize;
    let area = Rect::new(x0(), seite_oben() + 52.0, gw + 10.0, hoehe() - seite_oben() - 66.0);
    let start = scroll_rows(ui, v, area, (sq.len() + cols - 1) / cols, rows) * cols;
    if sq.is_empty() { ui.empty(area, crate::inhalt::t("ui.pages.hier_ist_gerade_niemand_gutes")); }
    for (k, &p) in sq.iter().skip(start).take(rows * cols).enumerate() {
        let pl = &c.world.players[p];
        let r = Rect::new(x0() + 4.0 + (k % cols) as f32 * (cw + 12.0), seite_oben() + 56.0 + (k / cols) as f32 * (ch + 12.0), cw, ch);
        let sel = v.sel_player == Some(p);
        ui.card(r);
        if sel { rrect(r.x, r.y, r.w, 4.0, 2.0, Theme::verein()); }
        if ui.hover(r) { rrect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, 14.0, alpha(Theme::verein(), 0.08)); }
        ui.player_photo_nr(r.x + r.w / 2.0, r.y + 46.0, 34.0, pl.id, &pl.name, pl.no, Theme::verein());
        ui.smiley(r.x + r.w / 2.0 + 30.0, r.y + 66.0, 10.0, pl.morale);
        if pl.inj > 0 { rrect(r.x + 10.0, r.y + 10.0, 22.0, 22.0, 11.0, hex(0xf472b6)); ui.text_center("+", r.x + 21.0, r.y + 27.0, 20.0, hex(0xffffff)); }
        sperr_karte(ui, c, p, Rect::new(r.x + 12.0, r.y + 10.0, 14.0, 20.0));
        let nm = crate::spielername::passend(ui, pl.kurz(), pl, 20.0, r.w - 16.0);
        let w = measure_text(&nm, Some(&ui.head), 20, 1.0).width;
        ui.title(&nm, r.x + r.w / 2.0 - w / 2.0, r.y + 104.0, 20.0, Theme::text());
        ui.pos_tag(r.x + 12.0, r.y + 126.0, pos_de(&pl.pos));
        ui.text(&crate::tf!("ui.wort.alter_kurz", pl.age), r.x + 52.0, r.y + 131.0, 14.0, Theme::text2());
        strength_cell(ui, c, p, r.x + r.w - 28.0, r.y + 126.0);
        zuschlag_text(r.x + r.w - 72.0, r.y + 131.0, c.gesamt(p).tag());
        ui.bar(r.x + 12.0, r.y + ch - 12.0, r.w - 24.0, 5.0, pl.fit / 100.0, if pl.fit >= 80.0 { Theme::gut() } else if pl.fit >= 60.0 { Theme::achtung() } else { Theme::problem() });
        if ui.hit(r) { if sel { v.modal = Modal::Player(p); } else { v.sel_player = Some(p); } }
    }
    spieler_blick(ui, v, c);
}

/// The squad in one line beside the tabs: how many, how old, the mood, who is out.
fn kopfzahlen(ui: &Ui, c: &Career, rechts: f32) {
    let all = c.squad();
    let n = all.len().max(1) as f32;
    let avg_age = all.iter().map(|&p| c.world.players[p].age as f32).sum::<f32>() / n;
    let mood = all.iter().map(|&p| c.world.players[p].morale).sum::<f32>() / n;
    let inj = all.iter().filter(|&&p| c.world.players[p].inj > 0).count();
    let facts = crate::tf!("ui.pages.spieler_im_schnitt_jahre_stimmung", all.len(), format!("{:.0}", avg_age), mood_words(mood), if inj == 0 { crate::inhalt::t("ui.pages.alle_fit").to_string() } else { crate::tf!("zentrale.k.verletzt.viele", inj) });
    let (g, platz) = (15.0, rechts - x0() - 620.0);
    ui.text_right(&ui.fit(&facts, g, platz), rechts, seite_oben() - 22.0, g, Theme::text2());
}

/// Six tiles that filter the squad: all, the four lines (how many, their mean strength), the injured; returns the chosen ones.
fn teil_kacheln(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) -> Vec<usize> {
    use crate::inhalt::t;
    let all = c.squad();
    let teil = |f: usize| -> Vec<usize> { all.iter().copied().filter(|&p| { let pl = &c.world.players[p]; match f { 1..=4 => part_of(&pl.pos) + 1 == f, 5 => pl.inj > 0, _ => true } }).collect() };
    let namen = [t("suche.gruppe.alle"), t("aka.pos.tw"), t("achse.Abwehr"), t("gb2.vgl.mittel"), t("bericht.achse.angriff"), t("pille.verletzt")];
    let w = (r.w - 5.0 * 8.0) / 6.0;
    for (i, name) in namen.into_iter().enumerate() {
        let k = Rect::new(r.x + i as f32 * (w + 8.0), r.y, w, r.h);
        let an = v.market_pos.min(5) == i;
        let sq = teil(i);
        rrect(k.x, k.y, k.w, k.h, 6.0, if an { Theme::text() } else if ui.hover(k) { Theme::ueberlagerung() } else { Theme::flaeche() });
        let (fg, blass) = if an { (Theme::grund(), alpha(Theme::grund(), 0.7)) } else { (Theme::text(), Theme::text2()) };
        // the injured only counted; the others with their mean strength
        let zahl = if i == 5 || sq.is_empty() { sq.len().to_string() } else { format!("{:.0}", sq.iter().map(|&p| c.gesamt(p).wert).sum::<f32>() / sq.len() as f32) };
        let zb = ui.measure_title(&zahl, 26.0);
        ui.title(&zahl, k.x + k.w - 12.0 - zb, k.y + 31.0, 26.0, fg);
        let anzahl = if i == 5 { String::new() } else { sq.len().to_string() };
        let n = ui.fit(name, 16.0, k.w - 36.0 - zb - ui.measure(&anzahl, 14.0));
        ui.text_semi(&n, k.x + 12.0, k.y + 28.0, 16.0, fg);
        ui.text(&anzahl, k.x + 18.0 + ui.measure_semi(&n, 16.0), k.y + 28.0, 14.0, blass);
        if ui.hit(k) && !an { v.market_pos = i; v.scroll = 0.0; v.scrolls.clear(); }
    }
    teil(v.market_pos.min(5))
}

/// The red card of a ban: filled when he misses the next match, an outline when the ban counts in another competition;
/// the tooltip names competition and matches.
pub(super) fn sperr_karte(ui: &mut Ui, c: &Career, p: usize, r: Rect) {
    // away with a national team: an amber card with the day he is back
    if let Some(text) = c.nat_hinweis(p) {
        rrect(r.x, r.y, r.w, r.h, 2.0, Theme::achtung());
        if ui.info(r) { *ui.tooltip.borrow_mut() = Some(text); }
        return;
    }
    let Some(t) = c.sperr_hinweis(p) else { return };
    if c.world.gesperrt(p) { rrect(r.x, r.y, r.w, r.h, 2.0, Theme::problem()); } else { rrect_line(r.x, r.y, r.w, r.h, 2.0, Theme::problem()); }
    if ui.info(r) { *ui.tooltip.borrow_mut() = Some(t); }
}

/// The chosen player beside the squad (Fabian 01.12.): how he is, his contract and the usual actions.
fn spieler_blick(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    let dr = Rect::new(blick_x(), KOPF_H, breite() - blick_x(), hoehe() - KOPF_H);
    draw_rectangle(dr.x, dr.y, dr.w, dr.h, Theme::flaeche());
    draw_rectangle(dr.x, dr.y, 1.0, dr.h, Theme::linie());
    let Some(p) = v.sel_player.filter(|&p| c.world.players[p].team == c.own as i32) else {
        ui.title(t("sc.mentor.kachel"), dr.x + 16.0, dr.y + 34.0, 22.0, Theme::text());
        ui.empty(Rect::new(dr.x, dr.y + 36.0, dr.w, dr.h - 36.0), t("ui.pages.tipp_auf_ein_trikot_dann"));
        return;
    };
    let mut pl = c.world.players[p].clone();
    // the values he plays with now (form bonus on top of the base, Fabian 2.12.)
    let g = c.gesamt(p);
    if crate::world::form_zuschlag(&pl) != 0.0 && pl.attrs.len() == 25 { pl.attrs = crate::world::attrs_mit_zuschlag(&pl); }
    let k = spieler_buehne(ui, c, p, dr, Theme::verein(), &format!("{:.0}", g.wert));
    gesamt_tipp(ui, c, p, Rect::new(k.x, k.y, 130.0, 70.0));
    if g.tag() != 0 {
        let zx = k.x + 20.0 + ui.measure_title(&format!("{:.0}", g.wert), 58.0 * k.h / 286.0);
        rrect(zx - 4.0, k.y + 14.0, 22.0, 19.0, 9.0, Theme::flaeche());
        zuschlag_text(zx, k.y + 30.0, g.tag());
    }
    // tiles: value, wage, contract (a cell for each season left), potential
    let (x, w) = (dr.x + 12.0, dr.w - 24.0);
    let kw = (w - 8.0) / 2.0;
    let mut y = k.y + k.h + 10.0;
    let kachel = |ui: &Ui, i: usize, y: f32, titel: &str| { let r = Rect::new(x + (i % 2) as f32 * (kw + 8.0), y + (i / 2) as f32 * 48.0, kw, 44.0); rrect(r.x, r.y, r.w, r.h, 8.0, Theme::erhoehung()); ui.text(titel, r.x + 10.0, r.y + 15.0, 11.0, Theme::gedaempft()); r };
    let r = kachel(ui, 0, y, t("ui.kader.kopf.marktwert"));
    ui.title(&ui.fit(&money(pl.value), 19.0, kw - 20.0), r.x + 10.0, r.y + 36.0, 19.0, Theme::text());
    let r = kachel(ui, 1, y, t("ui.kader.kopf.gehalt"));
    ui.title(&ui.fit(&crate::world::lohn(pl.wage), 19.0, kw - 20.0), r.x + 10.0, r.y + 36.0, 19.0, Theme::text());
    let r = kachel(ui, 2, y, t("ui.kader.kopf.vertrag"));
    let rest = (pl.contract_end + 1).saturating_sub(c.world.season);
    let farbe = if rest <= 1 { Theme::problem() } else if rest == 2 { Theme::achtung() } else { Theme::gut() };
    ui.title(&(date::START_YEAR as u32 + pl.contract_end + 1).to_string(), r.x + 10.0, r.y + 36.0, 19.0, Theme::text());
    for i in 0..5 { rrect(r.x + 62.0 + i as f32 * 15.0, r.y + 24.0, 12.0, 10.0, 3.0, if (i as u32) < rest as u32 { farbe } else { Theme::ueberlagerung() }); }
    let r = kachel(ui, 3, y, t("ui.kader.kopf.potenzial"));
    ui.sterne(r.x + 10.0, r.y + 29.0, profil_sterne(pl.pot), 7.0);
    y += 98.0;
    // fitness and morale as bars, the last five grades
    let balken = |ui: &Ui, y: f32, titel: &str, wert: f32, farbe: Color| { ui.text(titel, x + 2.0, y + 11.0, 11.0, Theme::gedaempft()); ui.bar(x + 72.0, y + 2.0, w - 108.0, 9.0, wert / 100.0, farbe); ui.text_right(&format!("{wert:.0}"), x + w - 2.0, y + 12.0, 13.0, Theme::text()); };
    balken(ui, y, t("ui.kader.kopf.fitness"), pl.fit, if pl.fit >= 80.0 { Theme::gut() } else if pl.fit >= 60.0 { Theme::achtung() } else { Theme::problem() });
    balken(ui, y + 19.0, t("ui.kader.kopf.moral"), pl.morale, if pl.morale >= 60.0 { Theme::gut() } else if pl.morale >= 40.0 { Theme::achtung() } else { Theme::problem() });
    ui.text(t("ui.kader.kopf.form"), x + 2.0, y + 51.0, 11.0, Theme::gedaempft());
    if pl.last.is_empty() { form_arrow(ui, x + 74.0, y + 47.0, pl.form); }
    for (i, n) in pl.last.iter().rev().take(5).rev().enumerate() {
        let r = Rect::new(x + 72.0 + i as f32 * 40.0, y + 38.0, 35.0, 17.0);
        rrect(r.x, r.y, r.w, r.h, 5.0, Theme::note(*n));
        ui.text_center(&format!("{n:.1}"), r.x + r.w / 2.0, r.y + 13.0, 12.0, on(Theme::note(*n)));
    }
    y += 62.0;
    // what is left above the buttons: the season, the spider and the pitch, the words about him
    let unten = dr.y + dr.h - 148.0;
    if unten - y > 210.0 {
        let vw = (w - 18.0) / 4.0;
        for (i, (titel, wert)) in [(t("ui.kader.kopf.spiele"), pl.apps.to_string()), (t("ui.kader.kopf.tore"), pl.goals.to_string()), (t("ui.kader.kopf.vorlagen"), pl.assists.to_string()), (t("ui.pages.note"), if pl.rn > 0 { dez2(pl.avg_rating()) } else { "–".into() })].into_iter().enumerate() {
            let r = Rect::new(x + i as f32 * (vw + 6.0), y, vw, 44.0);
            rrect(r.x, r.y, r.w, r.h, 8.0, Theme::erhoehung());
            ui.text_center(&ui.fit(titel, 11.0, vw - 6.0), r.x + vw / 2.0, r.y + 15.0, 11.0, Theme::gedaempft());
            ui.title(&wert, r.x + vw / 2.0 - ui.measure_title(&wert, 19.0) / 2.0, r.y + 36.0, 19.0, Theme::text());
        }
        y += 50.0;
    }
    let h = (unten - y).clamp(120.0, 240.0);
    let sw = w * 0.67;
    let rad = ((h - 46.0) / 2.0).min(sw / 2.0 - 48.0);
    if pl.attrs.len() == 25 { spinne(ui, &pl, x + sw / 2.0, y + h / 2.0, rad, true); } else { ui.paragraph(tx("spp.ohne_werte"), x, y + 20.0, 13.0, sw - 8.0, Theme::text2()); }
    let haupt = crate::pesdb::POS.iter().position(|x| *x == pl.pos).unwrap_or(12);
    let stufe = |k: usize| if k == haupt { 3 } else { pl.pp.get(k).copied().unwrap_or(0) };
    positionsfeld(ui, Rect::new(x + sw + 4.0, y + 4.0, w - sw - 4.0, h - 8.0), &stufe);
    y += h + 14.0;
    let lines = [
        (if pl.inj > 0 { crate::tf!("ui.pages.faellt_noch_tage_aus", pl.inj, pl.inj_name) } else if pl.fit < 70.0 { t("ui.pages.wirkt_muede_eine_pause_taete").into() } else { t("ui.pages.koerperlich_frisch").into() }, if pl.inj > 0 { Theme::problem() } else { Theme::text2() }),
        (crate::tf!("ui.pages.er_ist", mood_words(pl.morale)), if pl.morale < 40.0 { Theme::problem() } else { Theme::text2() }),
        (if pl.benched >= 3 { t("ui.pages.wartet_seit_wochen_auf_einsaetze").into() } else { String::new() }, Theme::achtung()),
    ];
    for (l, col) in lines { if !l.is_empty() && y + 4.0 < unten { y = ui.paragraph(&l, x + 2.0, y, 14.0, w - 4.0, lesbar(col, Theme::flaeche(), 3.0)) + 2.0; } }
    // what is done with a player most often, without the way over his profile
    let (bw, by) = ((dr.w - 40.0) / 2.0, dr.y + dr.h - 58.0 - 2.0 * 42.0);
    let knopf = |i: usize| Rect::new(dr.x + 16.0 + (i % 2) as f32 * (bw + 8.0), by + (i / 2) as f32 * 40.0, bw, 34.0);
    if ui.button(knopf(0), crate::inhalt::t("ui.pages.verlaengern"), false) { match c.open_neg(p) { Ok(i) => v.modal = Modal::Neg(i), Err(e) => v.toast(&e, false) } }
    if ui.button(knopf(1), if pl.listed { crate::inhalt::t("ui.pages.von_liste") } else { crate::inhalt::t("gl.chip.transferliste") }, pl.listed) { c.wieder_verkaeuflich(p); c.world.players[p].listed = !pl.listed; }
    if ui.button(knopf(2), crate::inhalt::t("status.training"), false) { v.go(Page::Training); v.tab = 1; }
    if ui.button(knopf(3), crate::inhalt::t("kachel.medizin"), false) { v.go(Page::Medizin); v.tab = if pl.inj > 0 { 0 } else { 1 }; }
    if ui.button(Rect::new(dr.x + 16.0, dr.y + dr.h - 58.0, bw, 44.0), t("ui.vgl.vergleichen"), false) { v.vergleich = [Some(p), None, None]; v.go(Page::Vergleich); }
    if ui.button_gold(Rect::new(dr.x + 24.0 + bw, dr.y + dr.h - 58.0, bw, 44.0), t("ui.pages.profil_oeffnen")) { v.modal = Modal::Player(p); }
}

/// Where the squad list's columns start, for a list 958 wide: no., name, position, age, strength, potential, trend, form,
/// fitness, morale, value, wage, contract.
const SPALTEN: [f32; 13] = [14.0, 48.0, 246.0, 298.0, 340.0, 410.0, 486.0, 560.0, 630.0, 698.0, 742.0, 816.0, 886.0];
/// What column `col` of the list (or of the statistics) sorts by; `vg`: the player comparison is on.
fn liste_schluessel(v: &View, c: &Career, vg: bool, p: usize, col: usize) -> Sk {
    let pl = &c.world.players[p];
    let n = |x: f32| Sk::N(x);
    match (v.tab == 0, col) {
        (_, 0) => n(-(pl.no as f32)),
        (_, 1) => Sk::S(pl.name.to_lowercase()),
        // with the comparison on, the position column sorts by role (keeper to striker)
        (true, 2) if vg => n(-(vg_typ(v, c, p).unwrap_or(99) as f32)),
        (_, 2) => n(-(crate::pesdb::pos_index(&pl.pos) as f32)),
        (true, 3) => n(pl.age as f32), (true, 4) if vg && vg_aktiv(v, c) => vg_sort(v, c, p), (true, 4) => n(c.gesamt(p).wert), (true, 5) => n(pl.pot), (true, 6) => n(c.trend(p).1.unwrap_or(0.0)), (true, 7) => n(pl.form),
        (true, 8) => n(pl.fit), (true, 9) => n(pl.morale), (true, 10) => n(pl.value as f32), (true, 11) => n(pl.wage as f32), (true, _) => n(-(pl.contract_end as f32)),
        (false, 3) => n(pl.apps as f32), (false, 4) => n(pl.goals as f32), (false, 5) => n(pl.assists as f32), (false, 6) => n(pl.avg_rating()),
        (false, 7) => n(if pl.last.is_empty() { 0.0 } else { pl.last.iter().sum::<f32>() / pl.last.len() as f32 }),
        (false, 8) => n(pl.yellow as f32), (false, _) => n(pl.wage as f32),
    }
}

fn kader_list(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // the list shares its page with the chosen player's column, the statistics have the whole width
    let breit = if v.tab == 0 { blick_x() - 16.0 } else { x0() + cbreite() } - x0() - 4.0;
    kopfzahlen(ui, c, x0() + 4.0 + breit);
    let vg = v.tab == 0 && vg_an(c);
    let oben = seite_oben() + if vg { 46.0 } else { 0.0 };
    let mut sq = teil_kacheln(ui, v, c, Rect::new(x0() + 4.0, oben, breit, 44.0));
    let liste = 10 + if v.tab == 0 { 1 } else { 2 };
    // player comparison by CalcioM (feature): the choices above the list, the strength column shows the chosen value
    let felder = if vg { vg_felder(v, x0() + 4.0, seite_oben()) } else { vec![] };
    if let Some((f, i)) = auswahl_vorher(ui, v, &felder) { vg_setzen(v, f, i, liste, 4); }
    let vg_aktiv = vg && vg_aktiv(v, c);
    if vg_aktiv { vg_filtern(v, c, &mut sq); }
    sortieren(v, liste, &mut sq, |p, col| liste_schluessel(v, c, vg, p, col));
    if vg { vg_minimum(ui, v, c, x0() + 4.0, seite_oben(), x0() + 4.0 + breit); }
    let area = Rect::new(x0() + 4.0, oben + 48.0, breit, hoehe() - oben - 56.0);
    // the columns right of the name share what is left beside the player card
    let z = (area.w / 958.0).max(0.85);
    let sx = |i: usize| SPALTEN[i] * z;
    let st = c.feature("skilltree");
    let staerke_kopf = vg_kopf(ui, v, c, crate::inhalt::t("ui.pages.staerke"), sx(5) - sx(4));
    let head: Vec<(&str, f32)> = if v.tab == 0 {
        let t = crate::inhalt::t;
        vec![(t("ui.kader.kopf.nr"), SPALTEN[0]), (t("ui.kader.kopf.name"), SPALTEN[1]), (t("ui.kader.kopf.pos"), sx(2)), (t("ui.kader.kopf.alter"), sx(3)), (staerke_kopf.as_str(), sx(4)), (t("ui.kader.kopf.potenzial"), sx(5)), (t("ui.kader.kopf.trend"), sx(6)), (t("ui.kader.kopf.form"), sx(7)), (t("ui.kader.kopf.fitness"), sx(8)), (t("ui.kader.kopf.moral"), sx(9)), (t("ui.kader.kopf.marktwert"), sx(10)), (t("ui.kader.kopf.gehalt"), sx(11)), (t("ui.kader.kopf.vertrag"), sx(12))]
    } else {
        vec![(crate::inhalt::t("ui.kader.kopf.nr"), 14.0), (crate::inhalt::t("ui.kader.kopf.name"), 60.0), (crate::inhalt::t("ui.kader.kopf.pos"), 330.0), (crate::inhalt::t("ui.kader.kopf.spiele"), 400.0), (crate::inhalt::t("ui.kader.kopf.tore"), 480.0), (crate::inhalt::t("ui.kader.kopf.vorlagen"), 550.0), (crate::inhalt::t("ui.pages.note"), 650.0), (crate::inhalt::t("ui.pages.letzte_fuenf"), 740.0), (crate::inhalt::t("ui.kader.kopf.gelb"), 960.0), (crate::inhalt::t("ui.kader.kopf.gehalt"), 1030.0)]
    };
    sort_head(ui, v, liste, area.x, area.y + 24.0, &head);
    // a year or a week (settings), small above the wage: the amounts below stay short
    if v.tab == 0 { ui.text(crate::inhalt::t(crate::world::lohn_key("ui.lohn.jahr", "ui.lohn.woche")), area.x + sx(11), area.y + 8.0, 11.0, Theme::gedaempft()); }
    draw_rectangle(area.x, area.y + 33.0, area.w - 14.0, 1.0, Theme::linie());
    if sq.is_empty() { ui.empty(area, crate::inhalt::t("ui.pages.hier_ist_gerade_niemand_gutes")); }
    let vis = ((area.h - 36.0) / 42.0) as usize;
    let start = scroll_rows(ui, v, area, sq.len(), vis);
    for (k, &p) in sq.iter().skip(start).take(vis).enumerate() {
        let pl = &c.world.players[p];
        let r = Rect::new(area.x, area.y + 34.0 + k as f32 * 42.0, area.w - 14.0, 42.0);
        if v.tab == 0 && v.sel_player == Some(p) { draw_rectangle(r.x, r.y, r.w, r.h, alpha(Theme::akzent(), 0.14)); } else if ui.hover(r) { draw_rectangle(r.x, r.y, r.w, r.h, Theme::ueberlagerung()); }
        draw_rectangle(r.x, r.y + r.h - 1.0, r.w, 1.0, Theme::linie());
        draw_rectangle(r.x, r.y, 4.0, r.h, Theme::teil(&pl.pos));
        let cy = r.y + 27.0;
        ui.text_semi(&nr_text(pl.no), r.x + 12.0, cy, 17.0, Theme::text2());
        ui.player_photo(r.x + 52.0, r.y + 21.0, 17.0, pl.id, &pl.name);
        let schmal = v.tab == 0;
        // unspent Skill Points as a small gold "+2" right after the name
        let sp = if st { pl.st.konto } else { 0 };
        // a long name gets a little smaller before it is cut
        let (nm, ng, _) = ui.einzeilig(&pl.name, 18.0, if schmal { sx(2) - 116.0 } else { 204.0 } - if sp > 0 { 34.0 } else { 0.0 });
        ui.text_semi(&nm, r.x + 78.0, cy, ng, Theme::text());
        if sp > 0 {
            let b = Rect::new(r.x + 84.0 + ui.measure_semi(&nm, ng), cy - 15.0, 28.0, 18.0);
            rrect(b.x, b.y, b.w, b.h, 9.0, Theme::gold());
            ui.text_center(&format!("+{sp}"), b.x + b.w / 2.0, b.y + 13.5, 13.0, on(Theme::gold()));
            if ui.info(b) { *ui.tooltip.borrow_mut() = Some(crate::tf!("ui.st.konto", sp)); }
        }
        if pl.inj > 0 { ui.text_semi("+", if schmal { r.x + sx(2) - 34.0 } else { r.x + 300.0 }, cy, 20.0, Theme::problem()); }
        sperr_karte(ui, c, p, Rect::new(if schmal { r.x + sx(2) - 34.0 } else { r.x + 300.0 }, cy - 13.0, 10.0, 14.0));
        if pl.listed { ui.text_semi(crate::inhalt::t("ui.wort.buchstabe_t"), if schmal { r.x + sx(2) - 20.0 } else { r.x + 314.0 }, cy, 15.0, Theme::gold_text()); }
        let tag_x = if schmal { r.x + sx(2) - 4.0 } else { r.x + 326.0 };
        ui.pos_tag(tag_x, cy - 5.0, pos_de(&pl.pos));
        // the role (his FL27 playing style) always beside the position (Fabian 04.12.: roles are for everyone now)
        if v.tab == 0 { vg_typ_zeichen(ui, v, c, p, tag_x + pos_breite(ui, pos_de(&pl.pos)) + 10.0, cy - 5.0); }
        if v.tab == 0 {
            ui.text(&format!("{}", pl.age), r.x + sx(3) + 4.0, cy, 17.0, Theme::text());
            if vg_aktiv { vg_zelle(ui, v, c, p, r.x + sx(4) + 19.0, cy - 6.0, sx(5) - sx(4) - 44.0); } else {
                let g = c.gesamt(p);
                let zahl = format!("{:.0}", g.wert);
                ui.title(&zahl, r.x + sx(4) - 2.0, cy + 3.0, 26.0, Theme::wert(g.wert));
                zuschlag_text(r.x + sx(4) + 4.0 + ui.measure_title(&zahl, 26.0), cy, g.tag());
                gesamt_tipp(ui, c, p, Rect::new(r.x + sx(4) - 4.0, cy - 18.0, 52.0, 24.0));
            }
            let stars = ((pl.pot - 50.0) / 10.0).clamp(0.5, 5.0);
            for s in 0..5 { let full = (s as f32) < stars; draw_poly(r.x + sx(5) + 5.0 + s as f32 * (14.0 * z).clamp(12.0, 14.0), cy - 6.0, 24, 5.0, 0.0, if full { Theme::gold() } else { Theme::ueberlagerung() }); }
            // trend: the strength of the last eight weeks and the change since the season's start
            let (tv, seit) = c.trend(p);
            if tv.len() >= 2 {
                let (lo, hi) = tv.iter().fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
                let (tx, tw) = (r.x + sx(6), 40.0 * z);
                let ty = |v: f32| cy - 2.0 - if hi - lo < 0.5 { 7.0 } else { (v - lo) / (hi - lo) * 14.0 };
                let farbe = match seit { Some(d) if d >= 1.0 => Theme::gut(), Some(d) if d <= -1.0 => Theme::problem(), _ => Theme::gedaempft() };
                for j in 1..tv.len() { let f = |k: usize| tx + k as f32 / (tv.len() - 1) as f32 * tw; draw_line(f(j - 1), ty(tv[j - 1]), f(j), ty(tv[j]), 1.6, farbe); }
            }
            if let Some(d) = seit { ui.text(&if d == 0.0 { "±0".to_string() } else { format!("{d:+.0}").replace('-', "−") }, r.x + sx(6) + 46.0 * z, cy, 15.0, if d >= 1.0 { Theme::gut() } else if d <= -1.0 { Theme::problem() } else { Theme::text2() }); }
            // the grades of the last five games as bars (Fabian 24.11.), the arrow while there are none
            let bb = (13.0 * z).clamp(11.0, 13.0);
            if pl.last.is_empty() { form_arrow(ui, r.x + sx(7) + 20.0 * z, cy - 6.0, pl.form); }
            for (j, rt) in pl.last.iter().rev().take(5).rev().enumerate() { let h = ((rt - 3.0) / 7.0 * 24.0).clamp(3.0, 24.0); draw_rectangle(r.x + sx(7) - 2.0 + j as f32 * bb, cy + 2.0 - h, bb - 3.0, h, Theme::note(*rt)); }
            ui.bar(r.x + sx(8) - 2.0, cy - 10.0, 34.0 * z, 8.0, pl.fit / 100.0, if pl.fit >= 80.0 { Theme::gut() } else if pl.fit >= 60.0 { Theme::achtung() } else { Theme::problem() });
            ui.text(&format!("{:.0}", pl.fit), r.x + sx(8) - 2.0 + 34.0 * z + 5.0, cy, 15.0, Theme::text2());
            ui.smiley(r.x + sx(9) + 14.0, cy - 6.0, 10.0, pl.morale);
            // an amount keeps to its column: long ones („12,5 Mio. €“ in a narrow window) get smaller, never cut
            let betrag = |ui: &Ui, s: String, i: usize| { let g = (17.0 * (sx(i + 1) - sx(i) - 6.0) / ui.measure(&s, 17.0)).min(17.0); ui.text(&s, r.x + sx(i) - 2.0, cy, g, Theme::text()); };
            betrag(ui, money(pl.value), 10);
            betrag(ui, crate::world::lohn_betrag(pl.wage), 11);
            ui.text(&(date::START_YEAR as u32 + pl.contract_end + 1).to_string(), r.x + sx(12) - 2.0, cy, 17.0, if pl.contract_end <= c.world.season { Theme::achtung() } else { Theme::text() });
        } else {
            ui.text(&format!("{}", pl.apps), r.x + 410.0, cy, 17.0, Theme::text());
            ui.text(&format!("{}", pl.goals), r.x + 490.0, cy, 17.0, Theme::text());
            ui.text(&format!("{}", pl.assists), r.x + 570.0, cy, 17.0, Theme::text());
            if pl.rn > 0 { ui.note_pill(r.x + 676.0, cy - 6.0, pl.avg_rating()); } else { ui.text("–", r.x + 670.0, cy, 17.0, Theme::gedaempft()); }
            for (j, rt) in pl.last.iter().enumerate() { let h = (rt - 3.0) / 7.0 * 24.0; draw_rectangle(r.x + 744.0 + j as f32 * 26.0, cy + 2.0 - h, 18.0, h, Theme::note(*rt)); }
            ui.text(&format!("{}", pl.yellow), r.x + 970.0, cy, 17.0, Theme::achtung());
            if pl.yellow > 0 && ui.info(Rect::new(r.x + 960.0, cy - 18.0, 40.0, 24.0)) { *ui.tooltip.borrow_mut() = Some(c.gelb_zusatz(p, String::new())); }
            ui.text(&crate::world::lohn(pl.wage), r.x + 1030.0, cy, 17.0, Theme::text());
        }
        // beside the card the first click chooses, the second opens the profile (Fabian 01.12.)
        if ui.hit(r) { if v.tab == 0 && v.sel_player != Some(p) { v.sel_player = Some(p); } else { v.modal = Modal::Player(p); } }
    }
    if v.tab == 0 { spieler_blick(ui, v, c); }
    auswahl_zeichnen(ui, v, &felder);
}

/// Squad › Out on loan: our players at other clubs, where, until when, how they play and grow there.
fn verliehen_liste(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    let liste = c.verliehene();
    let area = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    kopfzahlen(ui, c, x0() + cbreite());
    let head = [(t("ui.kader.kopf.name"), 48.0), (t("ui.kader.kopf.pos"), 330.0), (t("ui.kader.kopf.leihverein"), 400.0), (t("ui.kader.kopf.bis"), 680.0), (t("ui.kader.kopf.spiele"), 790.0), (t("ui.kader.kopf.tore"), 870.0), (t("ui.kader.kopf.entwicklung"), 940.0), (t("ui.kader.kopf.kaufoption"), 1060.0)];
    player_row_head(ui, area.x, area.y + 24.0, &head);
    draw_rectangle(area.x, area.y + 33.0, area.w - 14.0, 1.0, Theme::linie());
    if liste.is_empty() { ui.empty(area, t("ui.kader.niemand_verliehen")); return; }
    let vis = ((area.h - 36.0) / 58.0) as usize;
    let start = scroll_rows(ui, v, area, liste.len(), vis);
    let mut ruf = None;
    for (k, &p) in liste.iter().skip(start).take(vis).enumerate() {
        let pl = &c.world.players[p];
        let Some(l) = pl.leihe.as_ref() else { continue };
        let r = Rect::new(area.x, area.y + 34.0 + k as f32 * 58.0, area.w - 14.0, 58.0);
        if ui.hover(r) { draw_rectangle(r.x, r.y, r.w, r.h, Theme::ueberlagerung()); }
        draw_rectangle(r.x, r.y + r.h - 1.0, r.w, 1.0, Theme::linie());
        draw_rectangle(r.x, r.y, 4.0, r.h, Theme::teil(&pl.pos));
        let cy = r.y + 27.0;
        ui.player_photo(r.x + 26.0, r.y + 29.0, 17.0, pl.id, &pl.name);
        ui.text_semi(&ui.fit(&pl.name, 18.0, 262.0), r.x + 52.0, r.y + 24.0, 18.0, Theme::text());
        // what was agreed and where it stands (Kai 28.12.)
        let (e, n, quote) = c.klausel_stand(p);
        let gebrochen = c.klausel_gebrochen(p);
        let klausel = crate::tf!(if gebrochen { "ui.kader.leih_klausel_gebrochen" } else { "ui.kader.leih_klausel" }, format!("{:.0}", quote * 100.0), e, n, format!("{:.0}", l.anteil * 100.0));
        ui.text(&ui.fit(&klausel, 12.0, 600.0), r.x + 52.0, r.y + 47.0, 12.0, if gebrochen { Theme::problem() } else { Theme::gedaempft() });
        ui.pos_tag(r.x + 326.0, cy - 5.0, pos_de(&pl.pos));
        ui.text(&ui.fit(&c.world.clubs[pl.team as usize].name, 17.0, 270.0), r.x + 396.0, cy, 17.0, Theme::text());
        ui.text(&l.rueckkehr(), r.x + 676.0, cy, 17.0, Theme::text2());
        ui.text(&pl.apps.to_string(), r.x + 786.0, cy, 17.0, Theme::text());
        ui.text(&pl.goals.to_string(), r.x + 866.0, cy, 17.0, Theme::text());
        // strength now against strength when the loan began (0: an old save without it)
        if l.start > 0.0 {
            let d = crate::wertung::schritt(pl, pl.ovr - l.start);
            ui.text_semi(&format!("{:+.0}", d), r.x + 936.0, cy, 17.0, if d >= 0.5 { Theme::gut() } else if d <= -0.5 { Theme::problem() } else { Theme::text2() });
        } else { ui.text("–", r.x + 936.0, cy, 17.0, Theme::gedaempft()); }
        let option = if l.option <= 0.0 { "–".to_string() } else if l.pflicht { crate::tf!("ui.kader.kaufpflicht", money(l.option)) } else { money(l.option) };
        ui.text(&option, r.x + 1056.0, cy, 17.0, Theme::text());
        let partner = c.world.koop_index(c.own, pl.team as usize).is_some();
        let kosten = c.rueckruf_kosten(p);
        let knopf = Rect::new(r.x + 936.0, r.y + 33.0, 230.0, 22.0);
        let label = if kosten > 0.0 && !partner { format!("{} ({})", t("ui.seiten.zurueckrufen"), money(kosten)) } else { t("ui.seiten.zurueckrufen").to_string() };
        if (partner || c.rueckruf_moeglich(p)) && ui.button(knopf, &label, false) { ruf = Some((p, partner)); }
        else if ui.hit(r) { v.modal = Modal::Player(p); }
    }
    if let Some((p, partner)) = ruf {
        if partner { match c.leihe_zurueckrufen(p) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) } }
        else { let m = c.leihstand_antwort(p, crate::id("holen")); v.toast(&m, c.world.players[p].leihe.is_none()); }
    }
}

/// Squad › Registration (Fabian 24.11.): for each European competition list A (at most 25) to tick, list B (own
/// players up to 21) free; when the list can change and how many winter changes are left.
thread_local! { static PLUS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// Squad registration (Fabian 25.11.: smarter, grouped, sorted by shirt number, list B explained, "+" for the second
/// team and the academy): three cards side by side, list A, list B and not registered; "+" swaps the third card for
/// the candidates of the second team and the academy, who get a free shirt number when registered.
pub(super) fn meldung_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    let wb = c.europa_wettbewerbe();
    let r = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let liga = c.kader_regel(c.own).cloned().filter(|k| k.liste.is_some() || k.eigen_min.is_some());
    if wb.is_empty() && liga.is_none() { ui.card_titled(r, t("ui.meldung.seite"), Theme::akzent()); ui.text(t("ui.meldung.kein_europa"), r.x + 16.0, r.y + 64.0, 15.0, Theme::text2()); return; }
    let mut namen: Vec<String> = wb.iter().map(|&k| c.world.cups[k].name.clone()).collect();
    if liga.is_some() { namen.push(c.world.leagues[c.league()].anzeige()); }
    let refs: Vec<&str> = namen.iter().map(|x| x.as_str()).collect();
    let wo = wb.get(v.tab).map_or(Wo::Liga(c.league()), |&k| Wo::Pokal(k));
    let mut lk = wo_look(c, wo);
    seite_an(&mut lk);
    tabs(ui, v, &refs);
    if let (Some(k), true) = (&liga, v.tab >= wb.len()) {
        let _ = wettbewerb_banner(ui, Rect::new(r.x, r.y, r.w, 46.0), &lk, c.comp_cid(wo), &c.world.leagues[c.league()].anzeige());
        liga_meldung(ui, v, c, k, Rect::new(r.x, r.y + 56.0, r.w, r.h - 56.0));
        return;
    }
    let ci = wb[v.tab.min(wb.len() - 1)];
    let _ = wettbewerb_banner(ui, Rect::new(r.x, r.y, r.w, 46.0), &lk, c.comp_cid(Wo::Pokal(ci)), &namen[v.tab.min(wb.len() - 1)]);
    let m = c.meldung(ci).clone();
    let offen = c.meldung_offen(ci);
    let max = crate::regeln::f("uefa", "meldung.liste_a") as usize;
    let alter_b = crate::regeln::f("uefa", "meldung.liste_b_alter") as u8;
    let status = match &offen { Ok(false) => t("ui.meldung.offen").to_string(), Ok(true) => crate::tf!("ui.meldung.winter_offen", crate::regeln::f("uefa", "meldung.nachmeldungen") as u8 - m.nachgemeldet), Err(e) => e.clone() };
    // the explanation box
    let info = Rect::new(r.x, r.y + 56.0, r.w, 64.0);
    rrect(info.x, info.y, info.w, info.h, 8.0, alpha(lk.c1, 0.10));
    draw_rectangle(info.x, info.y, 4.0, info.h, lk.c1);
    let mut erklaerung = crate::tf!("ui.meldung.erklaerung", max, alter_b);
    if let Some(n) = c.kaderregeln.then_some(c.world.ligaregeln.uefa.liste_fremde).flatten() { erklaerung += &format!(" {}", crate::tf!("ui.meldung.liga_fremde", n, a_fremd(c, &m))); }
    ui.paragraph(&erklaerung, info.x + 16.0, info.y + 22.0, 14.0, info.w - 300.0, Theme::text());
    ui.text_right(&status, info.x + info.w - 14.0, info.y + 38.0, 14.0, if offen.is_ok() { Theme::gut() } else { Theme::text2() });
    // the three groups
    let ueber = |c: &Career, p: usize| c.world.players[p].age > alter_b;
    let mut a_liste: Vec<usize> = m.liste_a.iter().copied().chain(m.extra.iter().copied().filter(|&p| ueber(c, p))).collect();
    let mut b_liste: Vec<usize> = c.squad().into_iter().filter(|&p| c.liste_b(p)).chain(m.extra.iter().copied().filter(|&p| !ueber(c, p))).collect();
    let mut nicht: Vec<usize> = c.squad().into_iter().filter(|&p| !c.liste_b(p) && !m.liste_a.contains(&p)).collect();
    for l in [&mut a_liste, &mut b_liste, &mut nicht] { l.sort_by_key(|&p| (c.world.players[p].no == 0, c.world.players[p].no)); }
    let gy = info.y + info.h + 12.0;
    let gw = (r.w - 24.0) / 3.0;
    let gh = r.y + r.h - gy;
    let plus = PLUS.with(|x| x.get());
    let kandidaten = if plus { c.meldung_kandidaten(ci) } else { vec![] };
    let gruppen: [(String, &Vec<usize>, Color, u8); 3] = [
        (crate::tf!("ui.meldung.gruppe_a", a_liste.len(), max), &a_liste, if a_liste.len() <= max { lk.c1 } else { Theme::problem() }, 0),
        (crate::tf!("ui.meldung.gruppe_b", alter_b), &b_liste, Theme::gut(), 1),
        (if plus { t("ui.meldung.gruppe_plus").to_string() } else { t("ui.meldung.gruppe_nicht").to_string() }, if plus { &kandidaten } else { &nicht }, if plus { Theme::akzent() } else { Theme::gedaempft() }, 2),
    ];
    let mut aktion: Option<(usize, bool)> = None;
    for (g, (titel, liste, farbe, art)) in gruppen.iter().enumerate() {
        let gr = Rect::new(r.x + g as f32 * (gw + 12.0), gy, gw, gh);
        ui.card(gr);
        rrect(gr.x, gr.y, gr.w, 40.0, 10.0, *farbe);
        draw_rectangle(gr.x, gr.y + 30.0, gr.w, 10.0, *farbe);
        ui.text_semi(&titel.to_uppercase(), gr.x + 14.0, gr.y + 26.0, 14.0, on(*farbe));
        if g == 2 && ui.button(Rect::new(gr.x + gr.w - 118.0, gr.y + 6.0, 108.0, 28.0), if plus { t("ui.meldung.zurueck") } else { t("ui.meldung.plus") }, false) { PLUS.with(|x| x.set(!plus)); }
        if liste.is_empty() { ui.paragraph(t(if *art == 2 && plus { "ui.meldung.keine_kandidaten" } else { "ui.meldung.leer" }), gr.x + 14.0, gr.y + 66.0, 13.0, gr.w - 28.0, Theme::text2()); }
        // list A players and extras can be taken off, the not registered and the candidates registered; list B is free
        let knopf = |p: usize| match art { 0 => Some("−"), 1 if m.extra.contains(&p) => Some("−"), 2 => Some("+"), _ => None }; // roh
        if let Some(p) = meldung_zeilen(ui, v, c, gr, liste, *farbe, &knopf, &|_| String::new()) { aktion = Some((p, m.extra.contains(&p) || (plus && *art == 2))); }
    }
    if let Some((p, ist_extra)) = aktion {
        let r = if ist_extra { c.extra_melden(ci, p) } else { c.melden(ci, p) };
        match r { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
    }
}
/// The rows of one registration card; the player whose button was pressed.
#[allow(clippy::too_many_arguments)]
fn meldung_zeilen(ui: &mut Ui, v: &mut View, c: &Career, gr: Rect, liste: &[usize], farbe: Color, knopf: &dyn Fn(usize) -> Option<&'static str>, zusatz: &dyn Fn(usize) -> String) -> Option<usize> {
    let mut gedrueckt = None;
    // a full list of 25 fits without scrolling: the rows get lower
    let zeile = ((gr.h - 52.0) / liste.len().max(1) as f32).clamp(22.0, 34.0);
    let d = (34.0 - zeile) / 2.0;
    let platz = ((gr.h - 52.0) / zeile) as usize;
    for (k, &p) in liste.iter().take(platz).enumerate() {
        let pl = &c.world.players[p];
        let rr = Rect::new(gr.x + 8.0, gr.y + 48.0 + k as f32 * zeile, gr.w - 16.0, zeile - 4.0);
        if k % 2 == 0 { rrect(rr.x, rr.y, rr.w, rr.h, 6.0, Theme::erhoehung()); }
        rrect(rr.x + 6.0, rr.y + 4.0 - d / 2.0, 30.0, 22.0 - d, 5.0, alpha(farbe, 0.85));
        ui.text_center(&nr_text(pl.no), rr.x + 21.0, rr.y + 20.0 - d, 14.0, on(farbe));
        ui.pos_tag(rr.x + 44.0, rr.y + 15.0 - d, pos_de(&pl.pos));
        let rechts = format!("{}{} · {:.0}", zusatz(p), crate::tf!("ui.meldung.alter", pl.age), c.gesamt(p).wert);
        ui.player_photo(rr.x + 96.0, rr.y + rr.h / 2.0, rr.h / 2.0 - 1.0, pl.id, &pl.name);
        let nm = ui.fit(&pl.name, 14.0, rr.w - 120.0 - 48.0 - ui.measure(&rechts, 12.0));
        ui.text(&nm, rr.x + 114.0, rr.y + 20.0 - d, 14.0, Theme::text());
        name_link(ui, v, p, &nm, rr.x + 114.0, rr.y + 20.0 - d, 14.0);
        ui.text_right(&rechts, rr.x + rr.w - 40.0, rr.y + 20.0 - d, 12.0, Theme::text2());
        if let Some(kn) = knopf(p) { if ui.button(Rect::new(rr.x + rr.w - 32.0, rr.y + 2.0 - d / 3.0, 28.0, 26.0 - d * 1.4), kn, false) { gedrueckt = Some(p); } }
    }
    if liste.len() > platz { ui.text(&crate::tf!("ui.meldung.weitere", liste.len() - platz), gr.x + 14.0, gr.y + gr.h - 10.0, 12.0, Theme::gedaempft()); }
    gedrueckt
}
/// The league's list on the registration page (kaderliste.rs): registered, free of a place, not registered.
fn liga_meldung(ui: &mut Ui, v: &mut View, c: &mut Career, k: &crate::ligaregeln::Kader, r: Rect) {
    use crate::inhalt::t;
    let g = c.liga_gruppen();
    let heim = g.iter().flatten().filter(|&&p| c.heimisch(c.own, p)).count();
    let fremd = g[0].iter().filter(|&&p| !c.heimisch(c.own, p)).count();
    let mut text: Vec<String> = vec![];
    if let Some(n) = k.liste { text.push(crate::tf!("ui.meldung.liga_regel", n, k.frei_bis)); }
    if let Some(n) = k.fremde_max { text.push(crate::tf!("ui.meldung.liga_fremde", n, fremd)); }
    if let Some(n) = k.eigen_min { text.push(crate::tf!("ui.meldung.liga_eigen", n, heim)); }
    if !k.sicher { text.push(t("ui.meldung.liga_geschaetzt").into()); }
    let offen = c.liga_meldung_offen(c.own);
    let info = Rect::new(r.x, r.y, r.w, 76.0);
    rrect(info.x, info.y, info.w, info.h, 8.0, alpha(Theme::akzent(), 0.10));
    draw_rectangle(info.x, info.y, 4.0, info.h, Theme::akzent());
    ui.paragraph(&text.join(" "), info.x + 16.0, info.y + 22.0, 14.0, info.w - 300.0, Theme::text());
    if k.liste.is_some() { ui.text_right(&match offen { Some(d) => { let s = crate::date::SEASON_DAYS; crate::tf!("ui.meldung.liga_offen", crate::date::short(c.world.season + d / s, d % s)) } None => t("ui.meldung.liga_zu").into() }, info.x + info.w - 14.0, info.y + 38.0, 14.0, if offen.is_some() { Theme::gut() } else { Theme::text2() }); }
    let n = if k.liste.is_some() { 3 } else { 1 };
    let gw = (r.w - 12.0 * (n - 1) as f32) / n as f32;
    let titel = [match k.liste { Some(m) => crate::tf!("ui.meldung.liga_gruppe", g[0].len(), m), None => t("zentrale.k.kader").into() }, crate::tf!("ui.meldung.liga_frei", k.frei_bis), t("ui.meldung.gruppe_nicht").into()];
    let farben = [Theme::akzent(), Theme::gut(), Theme::gedaempft()];
    let mut aktion = None;
    for i in 0..n {
        let gr = Rect::new(r.x + i as f32 * (gw + 12.0), r.y + 88.0, gw, r.h - 88.0);
        ui.card(gr);
        rrect(gr.x, gr.y, gr.w, 40.0, 10.0, farben[i]);
        draw_rectangle(gr.x, gr.y + 30.0, gr.w, 10.0, farben[i]);
        ui.text_semi(&titel[i].to_uppercase(), gr.x + 14.0, gr.y + 26.0, 14.0, on(farben[i]));
        if g[i].is_empty() { ui.paragraph(t("ui.meldung.leer"), gr.x + 14.0, gr.y + 66.0, 13.0, gr.w - 28.0, Theme::text2()); }
        let knopf = |_: usize| if k.liste.is_none() || i == 1 { None } else if i == 0 { Some("−") } else { Some("+") }; // roh
        let eigen = |p: usize| if c.heimisch(c.own, p) { format!("{} · ", t("ui.meldung.liga_e")) } else { String::new() };
        // a league without a list shows the whole squad: two columns
        let sp = if n == 1 { 2 } else { 1 };
        for (j, teil) in g[i].chunks(g[i].len().div_ceil(sp).max(1)).enumerate() {
            let gt = Rect::new(gr.x + j as f32 * gr.w / sp as f32, gr.y, gr.w / sp as f32, gr.h);
            if let Some(p) = meldung_zeilen(ui, v, c, gt, teil, farben[i], &knopf, &eigen) { aktion = Some(p); }
        }
    }
    if let Some(p) = aktion { match c.liga_melden(p) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) } }
}
/// Players of list A not trained in our country.
fn a_fremd(c: &Career, m: &crate::meldung::Meldung) -> usize {
    let b = crate::regeln::f("uefa", "meldung.liste_b_alter") as u8;
    m.liste_a.iter().chain(m.extra.iter().filter(|&&p| c.world.players[p].age > b)).filter(|&&p| !c.heimisch(c.own, p)).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The wage column sorts by the wage itself, highest first, the next click lowest first; the contract keeps its own column.
    #[test]
    fn liste_sortiert_nach_gehalt() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let mut sq = c.squad();
        // as text "950k" would stand above "1.2m" and "90k" above "120k"
        for (&p, w) in sq.iter().zip([950_000.0, 1_200_000.0, 90_000.0, 120_000.0, 12_500_000.0]) { c.world.players[p].wage = w; }
        let mut v = View::new();
        for auf in [false, true] {
            v.sortierung.insert(11, (11, auf));
            sortieren(&v, 11, &mut sq, |p, col| liste_schluessel(&v, &c, false, p, col));
            let w: Vec<f64> = sq.iter().map(|&p| c.world.players[p].wage).collect();
            assert!(w.windows(2).all(|x| if auf { x[0] <= x[1] } else { x[0] >= x[1] }), "{w:?}");
        }
        v.sortierung.insert(11, (12, false));
        sortieren(&v, 11, &mut sq, |p, col| liste_schluessel(&v, &c, false, p, col));
        assert!(sq.windows(2).all(|x| c.world.players[x[0]].contract_end <= c.world.players[x[1]].contract_end));
        assert_eq!(SPALTEN.len(), 13);
        assert!(SPALTEN.windows(2).all(|x| x[0] < x[1]));
    }
}
