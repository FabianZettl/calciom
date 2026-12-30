use super::*;
use crate::suchprofil::{Suchprofil, ATTRIBUTE, POSITIONEN};

// ================================================================ Transfermarkt
/// The parts of the profile editor, shared by the search profiles (two columns) and "More filters" of the transfer market
/// (four). The abilities in `sp` columns: per row the ones it offers (what no other row uses) and its choice list; the row
/// after the last one adds an ability.
fn profil_felder(k: &Suchprofil, l: f32, ya: f32, w: f32, platz: usize, sp: usize) -> (Vec<Vec<u8>>, Vec<Auswahl>) {
    let name = |a: u8| crate::inhalt::t(&format!("faehigkeit.{}", crate::entwicklung::NAMEN[ATTRIBUTE[a as usize % ATTRIBUTE.len()]])).to_string(); // roh
    let reihen = k.attr.len().min(platz);
    let frei = |n: Option<usize>| -> Vec<u8> { (0..ATTRIBUTE.len() as u8).filter(|a| !k.attr.iter().enumerate().any(|(j, x)| x.0 == *a && Some(j) != n)).collect() };
    let wahl: Vec<Vec<u8>> = (0..reihen).map(|n| frei(Some(n))).chain((reihen < platz).then(|| frei(None))).collect();
    let felder = wahl.iter().enumerate().map(|(n, a)| {
        let (neu, (x, y, _)) = (n == reihen, werte_zelle(n, l, ya, w, sp));
        Auswahl { r: Rect::new(x, y, 200.0, 30.0), titel: String::new(), items: neu.then(|| crate::inhalt::t("ui.sup.dazu").to_string()).into_iter().chain(a.iter().map(|&x| name(x))).collect(), sel: if neu { 0 } else { a.iter().position(|&x| x == k.attr[n].0).unwrap_or(0) } }
    }).collect();
    (wahl, felder)
}
fn werte_zelle(n: usize, l: f32, ya: f32, w: f32, sp: usize) -> (f32, f32, f32) {
    let cw = (w - 24.0 * (sp - 1) as f32) / sp as f32;
    (l + (n % sp) as f32 * (cw + 24.0), ya + (n / sp) as f32 * 34.0, cw)
}
fn profil_gewaehlt(k: &mut Suchprofil, wahl: &[Vec<u8>], n: usize, i: usize) {
    if n < k.attr.len() { k.attr[n].0 = wahl[n][i]; } else if i > 0 { k.attr.push((wahl[n][i - 1], 70)); }
}
/// Positions, the number criteria as sliders in `sp` columns (0 = any; the last four are the numbers of this season) and the foot.
fn profil_regler(ui: &mut Ui, k: &mut Suchprofil, l: f32, y: f32, w: f32, sp: usize) {
    let t = crate::inhalt::t;
    let bw = (w - 12.0 * 6.0) / 13.0;
    for (i, ps) in POSITIONEN.iter().enumerate() {
        let br = Rect::new(l + i as f32 * (bw + 6.0), y, bw, 28.0);
        let an = k.pos.iter().any(|x| x == ps);
        rrect(br.x, br.y, br.w, br.h, 6.0, if an { Theme::teil(ps) } else { alpha(Theme::teil(ps), 0.12) });
        ui.text_center(pos_de(ps), br.x + br.w / 2.0, br.y + 19.0, 13.0, if an { hex(0xffffff) } else { Theme::teil(ps) });
        if ui.hit(br) { if an { k.pos.retain(|x| x != ps); } else { k.pos.push(ps.to_string()); } }
    }
    let y = y + 38.0;
    let egal = t("sup.egal");
    let zahl = |x: u32, s: String| if x == 0 { egal.to_string() } else { s };
    let einfach = |x: u8| zahl(x as u32, x.to_string());
    let zeilen: [(&str, i32, i32, String); 11] = [
        (t("sup.alter_min"), k.alter_min as i32, 40, einfach(k.alter_min)),
        (t("sup.alter_max"), k.alter_max as i32, 40, einfach(k.alter_max)),
        (t("sup.staerke_min"), k.staerke_min as i32, 95, einfach(k.staerke_min)),
        (t("sup.potenzial_min"), k.pot_min as i32, 99, einfach(k.pot_min)),
        (t("sup.wert_max"), k.wert_max as i32, 200, zahl(k.wert_max, money(k.wert_max as f64 * 1e6))),
        (t("sup.gehalt_max"), k.gehalt_max as i32, 30, zahl(k.gehalt_max, crate::world::lohn(k.gehalt_max as f64 * 1e6))),
        (t("sup.vertrag"), k.vertrag_monate as i32, 36, zahl(k.vertrag_monate as u32, crate::tf!("sup.monate", k.vertrag_monate))),
        (t("ui.sup.einsaetze"), k.einsaetze as i32, 50, einfach(k.einsaetze)),
        (t("ui.sup.tore"), k.tore as i32, 40, einfach(k.tore)),
        (t("ui.sup.vorlagen"), k.vorlagen as i32, 30, einfach(k.vorlagen)),
        // the rating runs from 5.5 to 9.0
        (t("ui.sup.note"), (k.note as i32 - 54).max(0), 36, zahl(k.note as u32, format!("{:.1}", k.note as f32 / 10.0))),
    ];
    let cw = (w - 24.0 * (sp - 1) as f32) / sp as f32;
    let zelle = |i: usize| { let j = if i > 6 { i + 1 } else { i }; (l + (j % sp) as f32 * (cw + 24.0), y + (j / sp) as f32 * 40.0 + if i > 6 { 22.0 } else { 0.0 }) };
    ui.text_semi(t("ui.sup.saison"), l, y + (8 / sp) as f32 * 40.0 + 14.0, 14.0, Theme::text2());
    for (i, (n, wert, max, txt)) in zeilen.iter().enumerate() {
        let (x, y) = zelle(i);
        let tw = ui.measure(txt, 14.0);
        ui.text(&ui.fit(n, 14.0, cw - tw - 10.0), x, y + 14.0, 14.0, Theme::text2());
        ui.text_right(txt, x + cw, y + 14.0, 14.0, Theme::text());
        if let Some(z) = ui.slider(Rect::new(x + 8.0, y + 19.0, cw - 16.0, 14.0), *wert, 0, *max) {
            let b = z as u8;
            match i { 0 => k.alter_min = b, 1 => k.alter_max = b, 2 => k.staerke_min = b, 3 => k.pot_min = b, 4 => k.wert_max = z as u32, 5 => k.gehalt_max = z as u32, 6 => k.vertrag_monate = b, 7 => k.einsaetze = b, 8 => k.tore = b, 9 => k.vorlagen = b, _ => k.note = if b == 0 { 0 } else { b + 54 } }
        }
    }
    let (fx, fy) = (l + (7 % sp) as f32 * (cw + 24.0), y + (7 / sp) as f32 * 40.0);
    ui.text(&ui.fit(t("sup.fuss"), 14.0, cw * 0.38), fx, fy + 25.0, 14.0, Theme::text2());
    if let Some(s) = ui.segment(Rect::new(fx + cw * 0.4, fy + 6.0, cw * 0.6, 28.0), &[egal, t("sup.fuss.rechts"), t("sup.fuss.links")], k.fuss as usize) { k.fuss = s as u8; }
}
/// The minimums of single abilities, all required; one we have not scouted does not pass.
fn profil_werte(ui: &mut Ui, k: &mut Suchprofil, l: f32, ya: f32, w: f32, wahl: &[Vec<u8>], sp: usize) {
    let t = crate::inhalt::t;
    ui.text_semi(t("sup.werte"), l, ya - 10.0, 14.0, Theme::text2());
    let nb = ui.measure(t("sup.werte"), 14.0) + 20.0;
    ui.text_right(&ui.fit(t("ui.sup.nur_bekannt"), 12.0, w - nb), l + w, ya - 10.0, 12.0, Theme::gedaempft());
    let mut raus = None;
    for (i, a) in k.attr.iter_mut().take(wahl.len()).enumerate() {
        let (x, y, cw) = werte_zelle(i, l, ya, w, sp);
        if let Some(z) = ui.slider(Rect::new(x + 218.0, y + 8.0, cw - 300.0, 14.0), a.1 as i32, 40, 99) { a.1 = z as u8; }
        ui.text_right(&a.1.to_string(), x + cw - 34.0, y + 20.0, 15.0, Theme::text());
        let xr = Rect::new(x + cw - 24.0, y + 3.0, 24.0, 24.0);
        ui.text_center("×", xr.x + 12.0, xr.y + 17.0, 16.0, Theme::gedaempft()); // roh
        if ui.hit(xr) { raus = Some(i); }
    }
    if let Some(i) = raus { k.attr.remove(i); }
}
/// Search profiles (suchprofil.rs): editor on the left, saved profiles and presets, the hits on the right; a scout can take the profile along.
fn suchprofile_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    let lw = cbreite() * 0.42;
    let r = Rect::new(x0() + 4.0, seite_oben(), lw, hoehe() - seite_oben() - 16.0);
    let (l, w) = (r.x + 14.0, r.w - 28.0);
    // the abilities stand below everything of fixed height; a choice list open there takes the click first
    let ya = r.y + 442.0;
    let (wahl, felder) = profil_felder(&v.sp_edit, l, ya, w, (((r.y + r.h - 50.0 - ya) / 34.0) as usize).max(3), 1);
    if let Some((k, i)) = auswahl_vorher(ui, v, &felder) { profil_gewaehlt(&mut v.sp_edit, &wahl, k, i); return; }
    ui.card_titled(r, t("sup.neu"), Theme::akzent());
    let nr = Rect::new(l, r.y + 46.0, w, 34.0);
    if ui.hit(nr) { v.market_focus = true; } else if ui.clicked { v.market_focus = false; }
    let fokus = v.market_focus;
    let k = &mut v.sp_edit;
    ui.input_max(nr, &mut k.name, fokus, t("sup.name_platz"), 30);
    profil_regler(ui, k, l, r.y + 90.0, w, 2);
    profil_werte(ui, k, l, ya, w, &wahl, 1);
    let y = r.y + r.h - 44.0;
    let kk = k.clone();
    if ui.button(Rect::new(l, y, 200.0, 32.0), t("sup.speichern"), true) {
        match c.profil_speichern(kk.clone()) { Ok(n) => { v.toast(&crate::tf!("sup.ok.gespeichert", n), true); v.sp_edit.name = n; } Err(e) => v.toast(&e, false) }
    }
    if ui.button(Rect::new(l + 210.0, y, 200.0, 32.0), t("sup.beauftragen"), false) {
        let mut p = kk.clone();
        if p.name.is_empty() { p.name = crate::tf!("sup.name_vorgabe", c.suchprofile.len() + 1); }
        match c.profil_beauftragen(&p, 42) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
    }
    // saved profiles and presets as chips; the card grows with their rows
    let alle: Vec<(bool, crate::suchprofil::Suchprofil)> = c.suchprofile.iter().cloned().map(|p| (true, p)).chain(c.profil_vorlagen().into_iter().map(|p| (false, p))).collect();
    let (cx, cb) = (x0() + lw + 30.0, cbreite() - lw - 40.0);
    let (mut x, mut z) = (0.0, 0);
    let orte: Vec<(f32, usize, f32)> = alle.iter().map(|(eigen, p)| {
        let w = ui.measure(&p.name, 14.0) + 28.0 + if *eigen { 22.0 } else { 0.0 };
        if x > 0.0 && x + w > cb { x = 0.0; z += 1; }
        x += w + 8.0;
        (x - w - 8.0, z, w)
    }).collect();
    let r2 = Rect::new(x0() + lw + 16.0, seite_oben(), cbreite() - lw - 12.0, 64.0 + (z + 1) as f32 * 38.0);
    ui.card_titled(r2, t("sup.meine"), Theme::gold());
    let mut weg = None;
    for (i, ((eigen, p), (x, z, w))) in alle.iter().zip(orte).enumerate() {
        let br = Rect::new(cx + x, r2.y + 54.0 + z as f32 * 38.0, w, 30.0);
        let an = v.sp_edit == *p;
        rrect(br.x, br.y, br.w, br.h, 15.0, if an { Theme::akzent() } else if *eigen { Theme::ueberlagerung() } else { Theme::erhoehung() });
        ui.text(&p.name, br.x + 14.0, br.y + 20.0, 14.0, if an { Theme::auf_akzent() } else { Theme::text() });
        if *eigen {
            let xr = Rect::new(br.x + br.w - 26.0, br.y + 4.0, 22.0, 22.0);
            ui.text_center("×", xr.x + 11.0, xr.y + 16.0, 15.0, if an { Theme::auf_akzent() } else { Theme::gedaempft() }); // roh
            if ui.hit(xr) { weg = Some(i); continue; }
        }
        if ui.hit(br) { v.sp_edit = p.clone(); }
    }
    if let Some(i) = weg { let n = c.suchprofile[i].name.clone(); c.suchprofile.remove(i); v.toast(&crate::tf!("sup.ok.geloescht", n), true); }
    suchtreffer(ui, v, c, r2);
    auswahl_zeichnen(ui, v, &felder);
}
/// Who fits, below the saved profiles `r2`; with a limit on the season's numbers they stand under his club.
fn suchtreffer(ui: &mut Ui, v: &mut View, c: &mut Career, r2: Rect) {
    let t = crate::inhalt::t;
    // hits, cached per profile and day
    let r3 = Rect::new(r2.x, r2.y + r2.h + 10.0, r2.w, hoehe() - r2.y - r2.h - 26.0);
    ui.card_titled(r3, t("sup.treffer"), Theme::akzent());
    if v.sp_treffer.0 != v.sp_edit || v.sp_treffer.1 != c.abs() { v.sp_treffer = (v.sp_edit.clone(), c.abs(), c.profil_treffer(&v.sp_edit, 200)); }
    let liste = v.sp_treffer.2.clone();
    if liste.is_empty() { ui.paragraph(c.profil_leer(&v.sp_edit), r3.x + 14.0, r3.y + 60.0, 15.0, r3.w - 28.0, Theme::text2()); return; }
    let area = Rect::new(r3.x, r3.y + 44.0, r3.w, r3.h - 48.0);
    let vis = (area.h / 42.0) as usize;
    let start = scroll_rows(ui, v, area, liste.len(), vis);
    for (k, &p) in liste.iter().skip(start).take(vis).enumerate() {
        let pl = &c.world.players[p];
        let rr = Rect::new(area.x, area.y - 7.0 + k as f32 * 42.0, area.w - 14.0, 42.0);
        zeilen_grund(ui, rr, &pl.pos, false);
        let cy = rr.y + 27.0;
        ui.player_photo(rr.x + 28.0, rr.y + 21.0, 17.0, pl.id, &pl.name);
        ui.text_passend(&pl.name, rr.x + 52.0, cy, 17.0, 170.0, 1, Theme::text());
        let club = if let Some(x) = c.verein_kuenftig(p) { x } else if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.wort.vereinslos").into() };
        let cw = rr.w - 310.0 - 230.0 - 10.0;
        let zahlen = v.sp_edit.mit_zahlen();
        if cw > 40.0 { ui.text(&ui.fit(&club, 14.0, cw), rr.x + 230.0, if zahlen { cy - 8.0 } else { cy }, 14.0, Theme::text2()); }
        if cw > 40.0 && zahlen { ui.text(&ui.fit(&crate::tf!("ui.sup.zahlen", pl.apps, pl.goals, pl.assists, format!("{:.1}", pl.avg_rating())), 13.0, cw), rr.x + 230.0, cy + 9.0, 13.0, Theme::text()); }
        ui.text(&pl.age.to_string(), rr.x + rr.w - 310.0, cy, 15.0, Theme::text());
        ui.pos_tag(rr.x + rr.w - 278.0, cy - 5.0, pos_de(&pl.pos));
        strength_cell(ui, c, p, rr.x + rr.w - 196.0, cy - 6.0);
        ui.text_right(&c.wert_text(p), rr.x + rr.w - 8.0, cy, 15.0, Theme::text());
        if ui.hit(rr) { v.sel_player = Some(p); v.go(Page::Spielerprofil); return; }
    }
}

/// The numbers the free search can sort by (per 90 or a quote).
const MARKT_ZAHLEN: [(&str, fn(&crate::statistik::Stat) -> Option<f32>); 8] = [
    (crate::id("einfluss"), crate::statistik::einfluss90),
    (crate::id("xg"), |s| crate::statistik::pro90(s, crate::statistik::XG)), (crate::id("xa"), |s| crate::statistik::pro90(s, crate::statistik::XA)),
    (crate::id("schluesselpaesse"), |s| crate::statistik::pro90(s, crate::statistik::SCHLUESSEL)), ("prog_paesse", |s| crate::statistik::pro90(s, crate::statistik::PROG_PAESSE)),
    (crate::id("dribblings"), |s| crate::statistik::pro90(s, crate::statistik::DRIBB)), (crate::id("tacklings"), |s| crate::statistik::pro90(s, crate::statistik::TACKL)),
    (crate::id("abgefangen"), |s| crate::statistik::pro90(s, crate::statistik::ABGEF)),
];
/// Whose extended numbers we see (Konzept Spielerstatistiken 8.1): own league, detailed leagues, players known from 40.
pub fn markt_erweitert(c: &Career, p: usize) -> bool {
    let pl = &c.world.players[p];
    if pl.team < 0 { return false; }
    let l = c.world.clubs[pl.team as usize].league;
    l == c.league() || c.know_of(p) >= 0.40 || c.analyst_ligen().contains(&l)
}

/// How well a player plays a PES position: 2 natural (his main position counts), 1 learned, 0 not.
fn pos_stufe(p: &crate::world::Player, k: usize) -> u8 {
    if crate::pesdb::pos_index(&p.pos) as usize == k { return 2; }
    p.pp.get(k).copied().unwrap_or(0)
}
/// Transfers › Agreed moves: who comes, who leaves and who is ours and still plays elsewhere, with the day (wechseltermin.rs).
fn vereinbarte_wechsel(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    let area = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card_titled(area, t("ui.tt.reiter"), Theme::akzent());
    let liste = c.vereinbarte();
    if liste.is_empty() { ui.paragraph(t("ui.tt.leer"), area.x + 14.0, area.y + 60.0, 16.0, area.w - 28.0, Theme::text2()); return; }
    let innen = Rect::new(area.x, area.y + 44.0, area.w, area.h - 48.0);
    let vis = (innen.h / 48.0) as usize;
    let start = scroll_rows(ui, v, innen, liste.len(), vis);
    for (k, x) in liste.iter().skip(start).take(vis).enumerate() {
        let pl = &c.world.players[x.p];
        let r = Rect::new(innen.x, innen.y + k as f32 * 48.0, innen.w - 14.0, 48.0);
        zeilen_grund(ui, r, &pl.pos, false);
        let cy = r.y + 30.0;
        ui.player_photo(r.x + 30.0, r.y + 24.0, 19.0, pl.id, &pl.name);
        ui.text_passend(&pl.name, r.x + 58.0, cy, 17.0, 200.0, 1, Theme::text());
        ui.pos_tag(r.x + 270.0, cy - 5.0, pos_de(&pl.pos));
        let cl = &c.world.clubs[x.verein];
        ui.club_crest(r.x + 344.0, r.y + 24.0, 14.0, cl.id, club_color(c, x.verein).0, &cl.short);
        let wort = crate::tf!(match (x.art, x.leihe) { (0, true) => "ui.tt.leihe_kommt", (1, true) => "ui.tt.leihe_geht", (a, _) => ["ui.tt.von", "ui.tt.zu", "ui.tt.leihe_von"][a as usize] }, cl.name.clone());
        let wort = if x.leihe_bis > 0 { format!("{wort}, {}", crate::tf!("ui.tt.dann_leihe", crate::wechseltermin::tag(x.leihe_bis))) } else { wort };
        ui.text_passend(&wort, r.x + 368.0, cy, 16.0, r.w - 368.0 - 190.0, 1, Theme::text2());
        ui.text_right(&date::long(x.ab / date::SEASON_DAYS, x.ab % date::SEASON_DAYS), r.x + r.w - 12.0, cy, 16.0, if x.art == 1 { Theme::achtung() } else { Theme::gut() });
        if ui.hit(r) { v.sel_player = Some(x.p); v.go(Page::Spielerprofil); return; }
    }
}
pub(super) fn transfermarkt(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // order (Fabian 24.11.): search, transfer list, loan list, free agents, search profiles
    tabs(ui, v, &[crate::inhalt::t("menu.transfermarkt.reiter.0"), crate::inhalt::t("gl.chip.transferliste"), crate::inhalt::t("ui.leihe.leihliste"), crate::inhalt::t("gl.chip.vertragslos"), crate::inhalt::t("ui.pages.karriereende"), crate::inhalt::t("ui.tt.reiter")]);
    if v.tab == 5 { vereinbarte_wechsel(ui, v, c); return; }
    // the chosen player's column runs down the page at the right, everything else shares the width beside it
    let cb = blick_x() - x0() - 20.0;
    let w4 = (cb - 36.0) / 4.0;
    let y = seite_oben();
    kpi(ui, Rect::new(x0() + 4.0, y, w4, 72.0), crate::inhalt::t("ui.wort.gross_transferbudget"), &money(c.transfer_budget), crate::inhalt::t("gl.bk.transfer.unter"), Theme::gold());
    kpi(ui, Rect::new(x0() + 16.0 + w4, y, w4, 72.0), crate::inhalt::t("ui.wort.gross_kader"), &format!("{} / 40", c.squad().len()), crate::inhalt::t("gl.bk.kader.unter"), Theme::akzent());
    kpi(ui, Rect::new(x0() + 28.0 + 2.0 * w4, y, w4, 72.0), crate::inhalt::t("ui.wort.gross_gehaltssumme"), &crate::world::lohn(c.gehaelter()), if crate::world::geldanzeige().woche { "" } else { crate::inhalt::t("gl.bk.gehaelter.unter") }, Theme::gut());
    kpi(ui, Rect::new(x0() + 40.0 + 3.0 * w4, y, w4, 72.0), crate::inhalt::t("ui.wort.gross_kontostand"), &money(c.club().balance), crate::inhalt::t("bereich.verein"), Theme::gold());
    let y = y + 82.0;
    let wtxt = match c.in_window() { Some((_, b)) => crate::tf!("tv.fenster.frist", b - c.world.day, date::short(c.world.season, b)), None => { let next = WINDOWS.iter().find(|(a, _)| *a > c.world.day).map(|(a, _)| date::short(c.world.season, *a)).unwrap_or_else(|| crate::inhalt::t("ui.pages.sommer").into()); crate::tf!("ui.pages.transferfenster_geschlossen_es_oeffnet_a", next) } };
    // the search and the state of the window in one row, the filters below over the whole width
    let si = Rect::new(x0() + 4.0, y, 290.0, 36.0);
    // the filters of the search profiles (suchprofil.rs) behind one button; former players have neither numbers nor values
    let mit_profil = v.tab != 4;
    let mehr = mit_profil && v.market_mehr;
    let aktiv = v.market_profil.aktiv();
    let mut fx = x0() + 304.0;
    if mit_profil {
        let txt = if aktiv > 0 { crate::tf!("ui.tm.mehr_anzahl", aktiv) } else { crate::inhalt::t("ui.tm.mehr").to_string() };
        let mb = Rect::new(fx, y, ui.measure(&txt, 15.0) + 44.0, 36.0);
        if ui.button(mb, &txt, mehr || aktiv > 0) { v.market_mehr = !mehr; }
        fx += mb.w + 8.0;
        if aktiv > 0 {
            let txt = crate::inhalt::t("ui.tm.zuruecksetzen");
            let zb = Rect::new(fx, y, ui.measure(txt, 15.0) + 32.0, 36.0);
            if ui.button(zb, txt, false) { v.market_profil = Default::default(); v.scroll = 0.0; v.scrolls.clear(); }
            fx += zb.w + 8.0;
        }
    }
    let platz = x0() + cb - fx - 10.0 - if (1..=2).contains(&v.tab) { 250.0 } else { 0.0 };
    if platz > 60.0 { ui.text_passend(&wtxt, fx + 6.0, y + 24.0, 17.0, platz, 1, Theme::text()); }
    if ui.hit(si) { v.market_focus = true; } else if ui.clicked { v.market_focus = false; }
    if ui.clicked { v.market_name = false; }
    let focus = v.market_focus && !v.market_name;
    ui.input(si, &mut v.market_text, focus, crate::inhalt::t("sup.suche.platz"));
    // the filters as dropdowns in one row and one checkbox (Fabian 24.11.: "dropdowns and checkboxes instead of so many
    // bubbles"); the list gets the room of the two rows of buttons there were before
    const ALTER: [i32; 7] = [40, 19, 21, 23, 25, 29, 32];
    const WERT: [i32; 8] = [0, 1, 5, 10, 25, 50, 100, 200];
    let alle = crate::inhalt::t("ui.wort.alle");
    if v.market_laender.is_empty() {
        let mut n: Vec<u16> = c.world.players.iter().map(|p| p.nat).filter(|&x| x > 0).collect();
        n.sort_unstable(); n.dedup();
        v.market_laender = n.into_iter().map(|x| (x, crate::nationen::name_anzeige(&c.world, x))).filter(|x| !x.1.is_empty()).collect();
        v.market_laender.sort_by_cached_key(|x| crate::world::falten(&x.1));
    }
    // interest in joining us (user wish 22.12.): there where the list shows it, not for former players
    let mit_interesse = v.tab != 4 && c.interesse_an();
    let interesse = if mit_interesse { v.market_interesse } else { 0 };
    let y = y + 44.0;
    let fx = x0() + 4.0;
    let cbw = 160.0;
    let dw = ((x0() + cb - cbw - 10.0 - fx) / if mit_interesse { 8.0 } else { 7.0 } - 8.0).max(80.0);
    let feld = |k: usize| Rect::new(fx + k as f32 * (dw + 8.0), y, dw, 36.0);
    let teile = [crate::inhalt::t("suche.gruppe.alle"), crate::inhalt::t("ui.wort.gross_tw"), crate::inhalt::t("ui.wort.gross_abw"), crate::inhalt::t("ui.wort.gross_mit"), crate::inhalt::t("ui.wort.gross_ang")];
    let felder = vec![
        Auswahl { r: feld(0), titel: crate::inhalt::t("ui.tm.teil").into(), items: teile.iter().map(|x| x.to_string()).collect(), sel: v.market_pos },
        Auswahl { r: feld(1), titel: crate::inhalt::t("ui.tm.position").into(), items: std::iter::once(alle.to_string()).chain(crate::pesdb::POS.iter().map(|p| crate::world::pos_de(p).to_string())).collect(), sel: v.market_genau },
        Auswahl { r: feld(2), titel: crate::inhalt::t("ui.tm.liga").into(), items: vec![crate::inhalt::t("ui.pages.alle_ligen").into(), crate::inhalt::t("ui.pages.eigene_liga").into()], sel: v.market_scope },
        Auswahl { r: feld(3), titel: crate::inhalt::t("ui.wort.gross_alter").into(), items: ALTER.iter().map(|&a| if a == 40 { alle.to_string() } else { format!("≤ {a}") }).collect(), sel: ALTER.iter().position(|&a| a == v.market_age).unwrap_or(0) },
        Auswahl { r: feld(4), titel: crate::inhalt::t("ui.pages.wert_mio").into(), items: WERT.iter().map(|&w| if w == 0 { alle.to_string() } else { format!("≤ {}", money(w as f64 * 1e6)) }).collect(), sel: WERT.iter().position(|&w| w == v.market_price).unwrap_or(0) },
        Auswahl { r: feld(6), titel: crate::inhalt::t("ui.tm.zahl").into(), items: std::iter::once(crate::inhalt::t("ui.markt.zahl_keine").to_string()).chain(MARKT_ZAHLEN.iter().map(|z| crate::inhalt::t(&format!("ui.stat.{}", z.0)).to_string())).collect(), sel: v.market_stat },
        // several countries at once: picking one switches it on or off, the first entry clears them (Reddit 15.12.)
        Auswahl { r: feld(5), titel: crate::inhalt::t("ui.tm.land").into(), items: std::iter::once(if v.market_nat.is_empty() { alle.to_string() } else { v.market_laender.iter().filter(|x| v.market_nat.contains(&x.0)).map(|x| x.1.as_str()).collect::<Vec<_>>().join(", ") })
            .chain(v.market_laender.iter().map(|x| if v.market_nat.contains(&x.0) { format!("✓ {}", x.1) } else { x.1.clone() })).collect(), sel: 0 },
    ];
    let mut felder = felder;
    if mit_interesse {
        let stufe = |i: u8| crate::inhalt::t(&format!("ui.markt.interesse.{i}")).to_string(); // roh
        felder.push(Auswahl { r: feld(7), titel: crate::inhalt::t("ui.tm.interesse").into(), items: vec![alle.to_string(), stufe(2), stufe(1), stufe(0)], sel: interesse });
    }
    let eigene = felder.len();
    // player comparison by CalcioM (feature): a second row of choices; the strength column shows the chosen value
    let vg = vg_an(c);
    if vg { felder.extend(vg_felder(v, x0() + 4.0, y + 46.0)); }
    // "More filters": a card between the row of choices and the list, its choice lists after the others
    let pan = felder.len();
    let pr = Rect::new(x0() + 4.0, y + if vg { 92.0 } else { 46.0 }, cb, 0.0);
    let (pl, pw) = (pr.x + 14.0, pr.w - 28.0);
    let pa = pr.y + 14.0 + 38.0 + 142.0 + 30.0;
    let profile: Vec<Suchprofil> = if mehr { c.suchprofile.iter().cloned().chain(c.profil_vorlagen()).collect() } else { vec![] };
    let (wahl, werte) = if mehr { profil_felder(&v.market_profil, pl, pa, pw, 6, 2) } else { Default::default() };
    let pb = pa + werte.len().div_ceil(2) as f32 * 34.0 + 10.0;
    let pr = Rect::new(pr.x, pr.y, pr.w, if mehr { pb + 48.0 - pr.y } else { 0.0 });
    if mehr {
        let sel = profile.iter().position(|p| *p == v.market_profil).map_or(0, |i| i + 1);
        felder.push(Auswahl { r: Rect::new(pl, pb, 220.0, 36.0), titel: crate::inhalt::t("ui.tm.profil").into(), items: std::iter::once(crate::inhalt::t("ui.tm.profil_keins").to_string()).chain(profile.iter().map(|p| p.name.clone())).collect(), sel });
        felder.extend(werte);
    }
    if let Some((f, i)) = auswahl_vorher(ui, v, &felder) {
        match f {
            // a profile brings its own position, age and value: the choices above for the same step back
            _ if f == pan && mehr => { v.market_profil = if i > 0 { profile[i - 1].clone() } else { Default::default() }; if i > 0 { (v.market_pos, v.market_genau, v.market_age, v.market_price) = (0, 0, 40, 0); } }
            _ if f > pan && mehr => profil_gewaehlt(&mut v.market_profil, &wahl, f - pan - 1, i),
            0 => v.market_pos = i, 1 => v.market_genau = i, 2 => v.market_scope = i, 3 => v.market_age = ALTER[i], 4 => v.market_price = WERT[i], 5 => v.market_stat = i, 6 if i == 0 => v.market_nat.clear(),
            6 => { let n = v.market_laender[i - 1].0; if let Some(k) = v.market_nat.iter().position(|&x| x == n) { v.market_nat.remove(k); } else { v.market_nat.push(n); } v.auswahl = Some(6); }
            7 if mit_interesse => v.market_interesse = i,
            _ => vg_setzen(v, f - eigene, i, 20, 4) }
        v.scroll = 0.0; v.scrolls.clear();
    }
    if vg { vg_minimum(ui, v, c, x0() + 4.0, y + 46.0, x0() + cb); }
    let vg_aktiv = vg_aktiv(v, c);
    // checkbox: only players who play the chosen position well (natural)
    let kb = Rect::new(x0() + cb - cbw, y, cbw, 36.0);
    let an = v.market_gut == 1;
    rrect(kb.x + 6.0, kb.y + 9.0, 18.0, 18.0, 4.0, if an { Theme::akzent() } else { Theme::flaeche() });
    rrect_line(kb.x + 6.0, kb.y + 9.0, 18.0, 18.0, 4.0, if an { Theme::akzent() } else { Theme::linie() });
    if an { draw_line(kb.x + 10.0, kb.y + 18.0, kb.x + 14.0, kb.y + 22.0, 2.0, hex(0xffffff)); draw_line(kb.x + 14.0, kb.y + 22.0, kb.x + 21.0, kb.y + 13.0, 2.0, hex(0xffffff)); }
    ui.text(&ui.fit(crate::inhalt::t("ui.pages.kann_gut_spielen"), 13.0, cbw - 34.0), kb.x + 30.0, kb.y + 23.0, 13.0, Theme::text());
    if ui.hit(kb) { v.market_gut = 1 - v.market_gut.min(1); v.scroll = 0.0; v.scrolls.clear(); }
    if mehr {
        ui.card(pr);
        let alt = v.market_profil.clone();
        profil_regler(ui, &mut v.market_profil, pl, pr.y + 14.0, pw, 4);
        profil_werte(ui, &mut v.market_profil, pl, pa, pw, &wahl, 2);
        if v.market_profil != alt { v.scroll = 0.0; v.scrolls.clear(); }
        let nr = Rect::new(pl + 230.0, pb, 220.0, 36.0);
        if ui.hit(nr) { (v.market_focus, v.market_name) = (true, true); }
        let fokus = v.market_focus && v.market_name;
        ui.input_max(nr, &mut v.market_profil.name, fokus, &ui.fit(crate::inhalt::t("sup.name_platz"), 20.0, nr.w - 40.0), 30);
        let sb = Rect::new(nr.x + nr.w + 8.0, pb, 200.0, 36.0);
        if ui.button(sb, crate::inhalt::t("sup.speichern"), false) {
            // the choices above that a profile knows go with it
            let genau = v.market_genau.checked_sub(1).map(|k| crate::pesdb::POS[k]);
            let pos: Vec<&str> = POSITIONEN.iter().copied().filter(|p| (v.market_pos == 0 || part_of(p) + 1 == v.market_pos) && genau.is_none_or(|g| g == *p)).collect();
            let p = v.market_profil.clone().mit(&pos, if v.market_age < 40 { v.market_age as u8 } else { 0 }, v.market_price as u32);
            match c.profil_speichern(p) { Ok(n) => { v.toast(&crate::tf!("sup.ok.gespeichert", n), true); v.market_profil.name = n; } Err(e) => v.toast(&e, false) }
        }
        let rest = pl + pw - sb.x - sb.w - 12.0;
        if rest > 120.0 { ui.text_passend(crate::inhalt::t("ui.tm.profil_ohne"), sb.x + sb.w + 12.0, pb + 15.0, 12.0, rest, 2, Theme::gedaempft()); }
    }
    let profil = if mit_profil { Suchprofil { name: String::new(), ..v.market_profil.clone() } } else { Default::default() };
    let gefiltert = profil.aktiv() > 0;
    let key = format!("{profil:?}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{:?}|{interesse}", v.tab, v.market_pos, v.market_scope, v.market_age, v.market_price, v.market_text.to_lowercase(), c.abs(), c.world.players.len(), v.market_stat, v.market_genau, v.market_gut, v.market_nat);
    // while a slider is dragged the list waits for its end: 50,000 players at every step would stutter
    let zieht = mehr && is_mouse_button_down(MouseButton::Left) && !v.market_key.is_empty();
    if key != v.market_key && !zieht {
        v.market_key = key;
        let q = v.market_text.to_lowercase();
        // typing a country finds its players too
        let land_q: Vec<u16> = if q.chars().count() < 3 { vec![] } else { v.market_laender.iter().filter(|x| x.1.to_lowercase().contains(&q)).map(|x| x.0).collect() };
        let ol = c.league();
        let mut status: std::collections::HashMap<usize, crate::kimarkt::Status> = Default::default();
        if v.tab == 2 { for s in &c.marktstatus { status.entry(s.p).or_insert(s.status); } }
        let passt = |i: usize| {
            let p = &c.world.players[i];
            // ours on loan elsewhere or in our second team stay out: they belong to us
            if c.gehoert_uns(i) || p.youth > 0 || p.ausgeblendet() { return false; }
            // the last tab: former players (Fabian 3.12.), the others only players with a club or free agents
            if (v.tab == 4) != (p.team == -2) { return false; }
            if v.tab == 1 && !p.listed { return false; }
            if v.tab == 2 && (p.leihe.is_some() || status.get(&i).map_or(true, |s| *s != crate::kimarkt::Status::Leihliste)) { return false; }
            if v.tab == 3 && p.team != -1 { return false; }
            if v.tab < 3 && p.team < 0 { return false; }
            let part = part_of(&p.pos);
            if v.market_pos > 0 && part + 1 != v.market_pos { return false; }
            if v.market_scope == 1 && (p.team < 0 || c.world.clubs[p.team as usize].league != ol) { return false; }
            if p.age as i32 > v.market_age || (v.market_price > 0 && c.geld_schluessel(i, p.value, crate::id("wert")) > v.market_price as f64 * 1e6) { return false; }
            if v.market_genau > 0 { let k = v.market_genau - 1; if pos_stufe(p, k) < 1 + v.market_gut as u8 { return false; } }
            if !v.market_nat.is_empty() && !v.market_nat.contains(&p.nat) { return false; }
            if !q.is_empty() && !p.name.to_lowercase().contains(&q) && !(p.team >= 0 && c.world.clubs[p.team as usize].name.to_lowercase().contains(&q)) && !land_q.contains(&p.nat) { return false; }
            !gefiltert || c.profil_passt(i, &profil, true)
        };
        // 50,000 estimates: shared among the cores, or every click would be felt
        let n = c.world.players.len();
        let nach_zahl = v.market_stat > 0;
        let cc = &*c;
        let mut mit: Vec<(usize, f32)> = std::thread::scope(|s| {
            let teile: Vec<_> = (0..4).map(|k| { let passt = &passt; s.spawn(move || (n * k / 4..n * (k + 1) / 4).filter(|&i| passt(i)).map(|i| (i, if nach_zahl { 0.0 } else { let x = cc.anzeige_range(i); x.0 + x.1 })).collect::<Vec<_>>()) }).collect();
            teile.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        mit.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut list: Vec<usize> = mit.into_iter().map(|x| x.0).collect();
        nach_interesse(c, &mut list, interesse);
        if nach_zahl {
            let f = MARKT_ZAHLEN[v.market_stat - 1].1;
            let mut mit: Vec<(usize, f32)> = list.into_iter().filter(|&p| markt_erweitert(c, p)).filter_map(|p| { let (st, _) = crate::statistik::saison_von(&c.world, p); (crate::statistik::get(&st, crate::statistik::MIN) >= 900).then_some(())?; f(&st).map(|x| (p, x)) }).collect();
            mit.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            list = mit.into_iter().map(|x| x.0).collect();
        }
        list.truncate(2000);
        v.market_cache = list;
    }
    let mut list = v.market_cache.clone();
    vg_filtern(v, c, &mut list);
    sortieren(v, 20, &mut list, |p, col| {
        let pl = &c.world.players[p];
        match col {
            0 => Sk::S(pl.name.to_lowercase()),
            1 => Sk::S(if pl.team >= 0 { c.world.clubs[pl.team as usize].name.to_lowercase() } else { String::new() }),
            2 => Sk::N(pl.age as f32),
            // with the comparison on, the position column sorts by role (keeper to striker, unknown last)
            3 if vg => Sk::N(-(vg_typ(v, c, p).unwrap_or(99) as f32)),
            3 => Sk::N(-(crate::pesdb::pos_index(&pl.pos) as f32)),
            4 if vg_aktiv => vg_sort(v, c, p),
            4 => { let (a, b) = c.anzeige_range(p); Sk::N(a + b) }
            // the range he is shown with, never the true value
            5 => Sk::N(c.geld_schluessel(p, pl.value, crate::id("wert")) as f32), _ => Sk::N(c.moneyball(p) as f32),
        }
    });
    let y = y + if vg { 92.0 } else { 46.0 } + if mehr { pr.h + 8.0 } else { 0.0 };
    let area = Rect::new(x0() + 4.0, y, cb, hoehe() - y - 10.0);
    ui.card(area);
    let staerke_kopf = vg_kopf(ui, v, c, crate::inhalt::t("ui.pages.staerke"), 90.0);
    sort_head(ui, v, 20, area.x, area.y + 22.0, &[(crate::inhalt::t("ui.wort.gross_name"), 16.0), (crate::inhalt::t("ui.wort.gross_verein"), 250.0), (crate::inhalt::t("ui.wort.gross_alter"), 470.0), (crate::inhalt::t("ui.wort.gross_pos"), 530.0), (staerke_kopf.as_str(), 590.0), (crate::inhalt::t("ui.wort.gross_marktwert"), 680.0), (crate::inhalt::t("ui.wort.gross_preis_leist"), 800.0)]);
    draw_rectangle(area.x, area.y + 31.0, area.w - 14.0, 1.0, Theme::linie());
    let vis = ((area.h - 34.0) / 42.0) as usize;
    let start = scroll_rows(ui, v, area, list.len(), vis);
    // what changed on this list within the last week (transferliste.rs)
    let art = if v.tab == 2 { crate::kimarkt::Status::Leihliste } else { crate::kimarkt::Status::Transferliste };
    let neu_da: std::collections::HashSet<usize> = c.marktstatus.iter().filter(|m| m.status == art && c.neu_auf_liste(m)).map(|m| m.p).collect();
    if (1..=2).contains(&v.tab) { ui.text_right(&crate::tf!("ui.km.liste.woche", neu_da.len(), c.liste_weg(art).len()), x0() + cb, seite_oben() + 82.0 + 24.0, 15.0, Theme::text2()); }
    let anzahl = crate::tf!("zentrale.k.spieler.viele", list.len());
    ui.text_right(&if interesse > 0 { format!("{anzahl} · {}", crate::inhalt::t("ui.tm.interesse.nur_gescoutet")) } else { anzahl }, x0() + cb, seite_oben() - 20.0, 16.0, Theme::text2());
    if interesse > 0 && list.is_empty() { ui.paragraph(crate::inhalt::t("ui.tm.interesse.leer"), area.x + 16.0, area.y + 60.0, 16.0, area.w - 32.0, Theme::text2()); }
    else if gefiltert && list.is_empty() { ui.paragraph(c.profil_leer(&profil), area.x + 16.0, area.y + 60.0, 16.0, area.w - 32.0, Theme::text2()); }
    for (k, &p) in list.iter().skip(start).take(vis).enumerate() {
        let pl = &c.world.players[p];
        let r = Rect::new(area.x, area.y + 32.0 + k as f32 * 42.0, area.w - 14.0, 42.0);
        zeilen_grund(ui, r, &pl.pos, v.sel_player == Some(p));
        let cy = r.y + 27.0;
        ui.player_photo(r.x + 28.0, r.y + 21.0, 17.0, pl.id, &pl.name);
        ui.text_passend(&pl.name, r.x + 52.0, cy, 17.0, 186.0, 1, Theme::text());
        let club = if let Some(x) = c.verein_kuenftig(p) { x } else if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else if pl.team == -2 { format!("{} · {}", c.ruhestand_kurz(p), c.letzter_verein(p)) } else { crate::inhalt::t("ui.wort.vereinslos").into() };
        // with a limit on the season's numbers they stand under his club
        let zahlen = profil.mit_zahlen();
        ui.text_passend(&club, r.x + 248.0, if zahlen { cy - 8.0 } else { cy }, 16.0, 210.0, 1, Theme::text2());
        if zahlen { ui.text_passend(&crate::tf!("ui.sup.zahlen", pl.apps, pl.goals, pl.assists, format!("{:.1}", pl.avg_rating())), r.x + 248.0, cy + 9.0, 13.0, 218.0, 1, Theme::text()); }
        ui.text(&format!("{}", pl.age), r.x + 476.0, cy, 16.0, Theme::text());
        ui.pos_tag(r.x + 526.0, cy - 5.0, pos_de(&pl.pos));
        if vg { vg_typ_zeichen(ui, v, c, p, r.x + 526.0 + pos_breite(ui, pos_de(&pl.pos)) + 10.0, cy - 5.0); }
        if vg_aktiv { vg_zelle(ui, v, c, p, r.x + 612.0, cy - 6.0, 44.0); } else { strength_cell(ui, c, p, r.x + 612.0, cy - 6.0); }
        ui.text_passend(&c.wert_text(p), r.x + 680.0, cy, 16.0, 132.0, 1, Theme::text());
        if v.market_stat > 0 {
            let (st, hoch) = crate::statistik::saison_von(&c.world, p);
            if let Some(x) = MARKT_ZAHLEN[v.market_stat - 1].1(&st) { ui.text(&format!("{x:.2}{}", if hoch { " ~" } else { "" }), r.x + 820.0, cy, 16.0, Theme::akzent()); }
        } else {
            let mb = c.moneyball(p);
            ui.text(&format!("{:+.0}", mb), r.x + 820.0, cy, 16.0, if mb >= 3.0 { Theme::gut() } else if mb <= -3.0 { Theme::problem() } else { Theme::text2() });
        }
        // labels (Konzept 5.1): over budget, would not come, on the shortlist, report there; a scouted interest in joining first
        let schild = if pl.team == -2 { None } else if let Some(i) = c.interesse(p) { Some((interesse_text(i), [Theme::problem(), Theme::achtung(), Theme::gut()][i as usize])) }
            else if c.merkliste.contains(&p) { Some((crate::inhalt::t("ui.markt.schild.merkliste").to_string(), Theme::akzent())) }
            else if let Some(k) = c.machbar(p, false) { Some((crate::inhalt::t(k).to_string(), Theme::problem())) }
            else if c.know_of(p) >= crate::regeln::f("scouting", "wissen.bericht_ab") / 100.0 { Some((crate::inhalt::t("ui.markt.schild.bericht").to_string(), Theme::gut())) } else { None };
        let schild = if (1..=2).contains(&v.tab) && neu_da.contains(&p) && schild.as_ref().is_none_or(|s| s.1 != Theme::akzent()) { Some((crate::inhalt::t("ui.km.liste.neu").to_string(), Theme::gut())) } else { schild };
        if let Some((txt, col)) = schild { ui.text_right(&ui.fit(&txt, 13.0, r.w - 880.0), r.x + r.w - 10.0, cy, 13.0, lesbar(col, Theme::grund(), 3.0)); }
        if ui.hit(r) { v.sel_player = Some(p); }
    }
    // detail panel
    let dr = Rect::new(blick_x(), KOPF_H, breite() - blick_x(), hoehe() - KOPF_H);
    draw_rectangle(dr.x, dr.y, dr.w, dr.h, Theme::flaeche());
    draw_rectangle(dr.x, dr.y, 1.0, dr.h, Theme::linie());
    ui.rahmen(dr);
    let Some(p) = v.sel_player.filter(|&p| p < c.world.players.len()) else {
        let mut y = ui.paragraph(crate::inhalt::t("ui.pages.waehle_einen_spieler_aus_der"), dr.x + 14.0, dr.y + 30.0, 16.0, dr.w - 28.0, Theme::text2());
        let weg = if (1..=2).contains(&v.tab) { c.liste_weg(art) } else { vec![] };
        if !weg.is_empty() { y += 16.0; ui.text_semi(crate::inhalt::t("ui.km.liste.weg"), dr.x + 14.0, y, 16.0, Theme::akzent()); y += 26.0; }
        // the known names first
        let mut weg: Vec<(usize, String)> = weg.into_iter().map(|a| (a.p, c.grund_text(a.p, "ui.km.ab", &a.grund, a.verein))).collect(); // roh
        weg.sort_by_cached_key(|a| std::cmp::Reverse(c.geld_schluessel(a.0, c.world.players[a.0].value, crate::id("wert")) as i64));
        for (_, text) in weg {
            let h = ui.wrap(&text, 14.0, dr.w - 28.0).len() as f32 * 14.0 * 1.3 + 8.0;
            if y + h > dr.y + dr.h { break; }
            ui.paragraph(&text, dr.x + 14.0, y, 14.0, dr.w - 28.0, Theme::text2());
            y += h;
        }
        auswahl_zeichnen(ui, v, &felder);
        return;
    };
    let pl = c.world.players[p].clone();
    let former = pl.team == -2;
    let (lo, hi) = c.anzeige_range(p);
    let staerke = if former { String::new() } else { c.staerke_text(p) };
    let k = spieler_buehne(ui, c, p, dr, spieler_farben(c, p).0, &staerke);
    if !former { gesamt_tipp(ui, c, p, Rect::new(k.x, k.y, 130.0, 70.0)); }
    if ui.hit(k) { v.modal = Modal::Player(p); }
    let club = if let Some(x) = c.verein_kuenftig(p) { x } else if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else if former { c.ruhestand_kurz(p) } else { crate::inhalt::t("ui.wort.vereinslos").into() };
    let cy = k.y + k.h + 28.0;
    let mut cx = dr.x + 14.0;
    if pl.team >= 0 { let cl = &c.world.clubs[pl.team as usize]; ui.club_crest(cx + 13.0, cy - 6.0, 13.0, cl.id, hex(cl.c1), &cl.short); cx += 34.0; }
    ui.text_passend(&club, cx, cy, 17.0, dr.x + dr.w - 14.0 - cx, 1, Theme::text());
    // a former player (Fabian 3.12.): last club, what he does today, and a comeback while it is possible
    if pl.team == -2 {
        let y = ui.paragraph(&c.ruhestand_zeile(p), dr.x + 14.0, cy + 30.0, 15.0, dr.w - 28.0, Theme::text());
        match c.comeback_grund(p) {
            None => {
                let (handgeld, gehalt) = c.comeback_preis(p);
                let preis = if c.feature(crate::id("chancen")) { crate::tf!(crate::world::lohn_key("ru.cb.preis", "ui.lohn.comeback"), money(handgeld), crate::world::lohn(gehalt), format!("{:.0}", c.comeback_chance(p) * 100.0)) } else { crate::tf!(crate::world::lohn_key("ru.cb.preis_ohne", "ui.lohn.comeback_ohne"), money(handgeld), crate::world::lohn(gehalt)) };
                let y = ui.paragraph(&preis, dr.x + 14.0, y + 10.0, 14.0, dr.w - 28.0, Theme::text2());
                if ui.button_gold(Rect::new(dr.x + 10.0, y + 10.0, dr.w - 20.0, 42.0), crate::inhalt::t("ru.cb.anfragen")) {
                    match c.comeback(p) { Ok(m) => { v.toast(&m, true); ui.play(crate::id("angebot")); } Err(e) => { v.toast(&e, false); ui.play(crate::id("fehler")); } }
                }
            }
            Some(g) => { ui.paragraph(&g, dr.x + 14.0, y + 10.0, 14.0, dr.w - 28.0, Theme::text2()); }
        }
        if ui.button(Rect::new(dr.x + 10.0, dr.y + dr.h - 44.0, dr.w - 20.0, 32.0), crate::inhalt::t("aktion.profil"), false) { v.modal = Modal::Player(p); }
        auswahl_zeichnen(ui, v, &felder);
        return;
    }
    let (pa, pb) = c.anzeige_pot_range(p);
    // potential, knowledge, value, wage, contract and price as tiles
    let kw = (dr.w - 32.0) / 2.0;
    for (i, (titel, wert)) in [("ui.kader.kopf.potenzial", crate::scouting::spanne_text((pa, pb))), ("ui.post.wissen", format!("{:.0} %", c.know_of(p) * 100.0)), ("ui.kader.kopf.marktwert", c.wert_text(p)), ("ui.kader.kopf.gehalt", c.lohn_text(p)),
        ("ui.kader.kopf.vertrag", c.vertrag_text(p)), ("ui.post.abloese", if pl.team >= 0 { money(c.ask_price(p)) } else { crate::inhalt::t("iq.wechsel.frei").into() })].into_iter().enumerate() {
        let r = Rect::new(dr.x + 12.0 + (i % 2) as f32 * (kw + 8.0), cy + 14.0 + (i / 2) as f32 * 48.0, kw, 44.0);
        rrect(r.x, r.y, r.w, r.h, 8.0, Theme::erhoehung());
        ui.text(&ui.fit(crate::inhalt::t(titel), 11.0, kw - 16.0), r.x + 10.0, r.y + 15.0, 11.0, Theme::gedaempft());
        let g = (19.0 * (kw - 20.0) / ui.measure_title(&wert, 19.0).max(1.0)).min(19.0);
        ui.title(&wert, r.x + 10.0, r.y + 36.0, g, if i == 0 { lesbar(Theme::gold(), Theme::erhoehung(), 3.0) } else { Theme::text() });
        if i == 1 { ui.bar(r.x + 62.0, r.y + 26.0, kw - 74.0, 6.0, c.know_of(p), Theme::akzent()); }
    }
    // where the text starts below the tiles, from the top of the column
    let ab = cy + 14.0 + 3.0 * 48.0 + 8.0 - dr.y;
    // Dafür / Dagegen
    let best_own = c.squad().iter().filter(|&&q| part_of(&c.world.players[q].pos) == part_of(&pl.pos)).map(|&q| c.gesamt(q).wert).fold(0.0f32, f32::max);
    // why his club lets him go (kimarkt.rs: transfer or loan list and its reason)
    let liste = c.status_von(p).filter(|s| matches!(s.status, crate::kimarkt::Status::Transferliste | crate::kimarkt::Status::Leihliste)).map(|s| {
        let g = if s.grund.is_empty() { String::new() } else { c.grund_text(p, "ui.km.grund", &s.grund, pl.team.max(0) as usize) }; // roh
        format!("{} {g} ", crate::inhalt::t(if s.status == crate::kimarkt::Status::Leihliste { "tf.liste.leihe" } else { "tf.liste.verkauf" }))
    }).or_else(|| c.liste_ab.iter().find(|a| a.p == p && a.tag + 14 > c.abs()).map(|a| format!("{} ", c.grund_text(p, "ui.km.ab", &a.grund, a.verein)))).unwrap_or_default(); // roh
    // the scout's verdict (scoutbericht.rs) once he knows enough
    let urteil = if c.know_of(p) >= crate::regeln::f("scouting", "wissen.bericht_ab") / 100.0 { format!("{} ", crate::inhalt::t(&format!("ui.sb.urteil.{}", c.scout_urteil(p).urteil))) } else { String::new() };
    // the interest in joining, once scouted: for him or against him
    let lust = c.interesse(p);
    let urteil = urteil + &lust.filter(|&i| i > 0).map(|i| format!("{}. ", interesse_text(i))).unwrap_or_default();
    let pro = urteil + &liste + &if let Some(x) = verstaerkung((lo, hi), best_own) { x } else if pl.age <= 21 && pb > best_own { crate::inhalt::t("ui.pages.junges_talent_mit_luft_nach").to_string() } else { crate::tf!("ui.pages.passt_ins", ideas_t()[c.tactic.idea()], fit_text(c.system_fit(p))) };
    let mut con: Vec<String> = c.schon_vergeben(p).map(|g| g + ".").into_iter().collect();
    if let Some(g) = c.kauf_grund(None, c.ask_price(p), 0.0, 0.0) { con.push(g); }
    if c.player_rep(p) - c.club().rep > 25.0 { con.push(crate::inhalt::t("ui.pages.haelt_deinen_verein_fuer_zu").into()); }
    if pl.age >= 31 { con.push(crate::inhalt::t("ui.pages.schon_ueber_30_baut_bald").into()); }
    if lust == Some(0) { con.push(interesse_text(0)); }
    if c.know_of(p) < 0.5 { con.push(crate::inhalt::t("ui.pages.noch_wenig_bekannt_scout_schicken").into()); }
    let con = if con.is_empty() { crate::inhalt::t("tf.verf.keine_bedenken").to_string() } else { con.join(" ") };
    // both boxes are as high as their text and the buttons follow below (Fabian 01.12.); smaller letters before a card
    // that is too short shows one line each
    let box_h = |t: &str, g: f32| 38.0 + (ui.wrap(t, g, dr.w - 40.0).len().max(1) as f32 - 1.0) * g * 1.3 + 12.0;
    let passend = [15.0, 14.0, 13.0, 12.0].into_iter().map(|g| (g, box_h(&pro, g), box_h(&con, g))).find(|b| ab + b.1 + 6.0 + b.2 + 10.0 <= dr.h - 92.0);
    let unten = passend.map_or(dr.h - 92.0, |b| ab + b.1 + 6.0 + b.2 + 10.0);
    if let Some((g, h1, h2)) = passend {
        for (y, h, titel, text, col) in [(ab, h1, "ui.pages.dafuer", &pro, Theme::gut()), (ab + 6.0 + h1, h2, "ui.wort.gross_dagegen", &con, Theme::problem())] {
            let r = Rect::new(dr.x + 10.0, dr.y + y, dr.w - 20.0, h);
            draw_rectangle(r.x, r.y + 4.0, 3.0, r.h - 8.0, col);
            ui.text_semi(crate::inhalt::t(titel), r.x + 10.0, r.y + 18.0, 13.0, col);
            ui.paragraph(text, r.x + 10.0, r.y + 38.0, g, r.w - 20.0, Theme::text());
        }
    } else {
        // one line each, the whole text when the mouse is over it (text_passend)
        ui.text_passend(&crate::tf!("ui.pages.dafuer_zeile", &pro), dr.x + 14.0, dr.y + (unten - 28.0).max(ab + 6.0), 13.0, dr.w - 28.0, 1, Theme::gut());
        ui.text_passend(&crate::tf!("ui.pages.dagegen_zeile", &con), dr.x + 14.0, dr.y + (unten - 10.0).max(ab + 24.0), 13.0, dr.w - 28.0, 1, Theme::problem());
    }
    // from 1 January a player with an expiring contract can be signed for the summer, without a fee (termine.rs)
    let vv = c.vorvertrag_moeglich(p);
    // a player on his club's loan list: the same window, with the loan chosen (Fabian 24.11. and 14.12.)
    let leihbar = c.status_von(p).is_some_and(|s| s.status == crate::kimarkt::Status::Leihliste) && c.world.players[p].leihe.is_none();
    let knopf = Rect::new(dr.x + 10.0, dr.y + unten, dr.w - 20.0, 42.0);
    if knopf_vergeben(ui, c, p, knopf) {} else if ui.button_gold(knopf, crate::inhalt::t(if leihbar { "ui.leihe.anfragen" } else if vv { "vv.knopf" } else { "ui.wort.gross_verhandeln" })) {
        if vv && !leihbar {
            match c.vorvertrag_oeffnen(p) { Ok(i) => { v.modal = Modal::Neg(i); ui.play(crate::id("angebot")); } Err(e) => { v.toast(&e, false); ui.play(crate::id("fehler")); } }
        } else { anfrage_oeffnen(v, c, p, leihbar); }
    }
    // a watch assignment with a free scout (auftraege.rs)
    let watched = c.auftraege.iter().any(|x| !x.fertig && x.spieler == Some(p));
    if ui.button(Rect::new(dr.x + 10.0, dr.y + unten + 48.0, (dr.w - 28.0) / 2.0, 32.0), if watched { crate::inhalt::t("ui.scout.laeuft") } else { crate::inhalt::t("ui.scout.schicken") }, false) && !watched {
        let belegt: Vec<String> = c.auftraege.iter().filter(|x| !x.fertig).map(|x| x.scout.clone()).collect();
        match c.scouts.iter().find(|s| !belegt.contains(&s.name)).map(|s| s.name.clone()) {
            Some(scout) => { let x = crate::auftraege::Auftrag { art: crate::auftraege::BEOBACHTEN, scout, spieler: Some(p), ..Default::default() }; match c.auftrag_anlegen(x, 21) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) } }
            None => v.toast(crate::inhalt::t("ui.pages.alle_scouts_haben_schon_einen"), false),
        }
    }
    if ui.button(Rect::new(dr.x + 18.0 + (dr.w - 28.0) / 2.0, dr.y + unten + 48.0, (dr.w - 28.0) / 2.0, 32.0), crate::inhalt::t("aktion.profil"), false) { v.modal = Modal::Player(p); }
    // his radar in the room that is left, when we know all his values (the same rule as in the profile)
    let (oben, h) = (dr.y + unten + 92.0, dr.h - unten - 104.0);
    if h > 190.0 && bekannte_werte(c, p).iter().all(|&x| x) { spinne(ui, &pl, dr.x + dr.w / 2.0, oben + h / 2.0 - 8.0, ((h - 88.0) / 2.0).min(96.0), true); }
    auswahl_zeichnen(ui, v, &felder);
}

/// "Interest in joining: Likely" and the like (Game::interesse).
/// Only the players with that interest in joining us (0 all, 1 likely, 2 maybe, 3 no hope), as the list labels them; whoever is
/// not scouted has none and drops out.
fn nach_interesse(c: &Career, list: &mut Vec<usize>, wahl: usize) {
    if wahl > 0 { list.retain(|&p| c.interesse(p) == Some(3 - wahl as u8)); }
}
fn interesse_text(i: u8) -> String { crate::tf!("ui.markt.interesse", crate::inhalt::t(&format!("ui.markt.interesse.{i}"))) } // roh

/// Transfers › Merkliste: the players put on the watch list with "Beobachten" (profile).
pub(super) fn merkliste(ui: &mut Ui, v: &mut View, c: &mut Career) {
    tabs(ui, v, &[crate::inhalt::t("aka.pille.merkliste"), crate::inhalt::t("sup.meine")]);
    if v.tab == 1 { suchprofile_seite(ui, v, c); return; }
    let area = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card_titled(area, &crate::tf!("ui.pages.merkliste_spieler", c.merkliste.len()), Theme::akzent());
    if c.merkliste.is_empty() { ui.paragraph(crate::inhalt::t("ui.pages.noch_niemand_auf_der_merkliste"), area.x + 14.0, area.y + 60.0, 16.0, area.w - 28.0, Theme::text2()); return; }
    let t = crate::inhalt::t;
    let mut weg = None;
    let la = innen(area);
    let s = bereich(ui, v, la);
    let mut y = area.y + 37.0 - s;
    for &p in &c.merkliste.clone() {
        let r = Rect::new(area.x, y, area.w - 14.0, 42.0);
        spieler_zeile_kopf(ui, v, c, p, r);
        let pl = &c.world.players[p];
        let club = if let Some(x) = c.verein_kuenftig(p) { x } else if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { t("ui.wort.vereinslos").into() };
        let n = c.notizen.get(&p).cloned().unwrap_or_default();
        let zeile = [n.text.trim().to_string(), c.notiz_wann(&n)].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "); // roh
        ui.text(&crate::tf!("as.ent.talent", pl.age, ui.fit(&club, 15.0, 240.0)), r.x + 320.0, r.y + if zeile.is_empty() { 27.0 } else { 18.0 }, 16.0, Theme::text2());
        if !zeile.is_empty() { ui.text(&ui.fit(&zeile, 13.0, 380.0), r.x + 320.0, r.y + 36.0, 13.0, if n.erinnert() { Theme::akzent() } else { Theme::text() }); }
        strength_cell(ui, c, p, r.x + 730.0, r.y + 21.0);
        ui.text(&c.wert_text(p), r.x + 800.0, r.y + 27.0, 16.0, Theme::text2());
        let offen = v.notiz == Some(p);
        if ui.button(Rect::new(r.x + r.w - 320.0, r.y + 6.0, 90.0, 28.0), t("ui.notiz.knopf"), offen) { v.notiz = if offen { None } else { Some(p) }; v.market_focus = !offen; }
        if ui.button(Rect::new(r.x + r.w - 220.0, r.y + 6.0, 100.0, 28.0), t("aktion.profil"), false) { v.modal = Modal::Player(p); }
        if ui.button(Rect::new(r.x + r.w - 110.0, r.y + 6.0, 100.0, 28.0), t("karrieren.entfernen.ja"), false) { weg = Some(p); }
        y += 42.0;
        if v.notiz == Some(p) { notiz_zeile(ui, v, c, p, Rect::new(r.x + 52.0, y, r.w - 62.0, 96.0)); y += 96.0; }
    }
    bereich_ende(la, s, y);
    if let Some(p) = weg { c.merkliste.retain(|&x| x != p); c.notizen.remove(&p); }
}
/// The open note under his row: the text and when to be reminded.
fn notiz_zeile(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize, r: Rect) {
    let t = crate::inhalt::t;
    let (abs, fenster) = (c.abs(), c.naechstes_fenster());
    let tag = |a: u32| crate::date::short(a / crate::date::SEASON_DAYS, a % crate::date::SEASON_DAYS);
    let n = c.notizen.entry(p).or_default();
    let feld = Rect::new(r.x, r.y + 8.0, r.w.min(760.0), 34.0);
    if ui.hit(feld) { v.market_focus = true; } else if ui.clicked { v.market_focus = false; }
    if ui.input_max(feld, &mut n.text, v.market_focus, t("ui.notiz.platz"), 90) { v.notiz = None; v.market_focus = false; }
    let y = r.y + 52.0;
    let mut x = r.x;
    ui.text(t("ui.notiz.erinnern"), x, y + 21.0, 15.0, Theme::text2());
    x += ui.measure(t("ui.notiz.erinnern"), 15.0) + 14.0;
    let mut knopf = |ui: &mut Ui, s: &str, an: bool| { let w = ui.measure(s, 16.0) + 30.0; let k = ui.button(Rect::new(x, y, w, 32.0), s, an); x += w + 8.0; k };
    if knopf(ui, t("ui.notiz.vertrag"), n.vertrag) { n.vertrag = !n.vertrag; }
    if knopf(ui, &crate::tf!("ui.notiz.am_fenster", tag(if n.fenster > 0 { n.fenster } else { fenster })), n.fenster > 0) { n.fenster = if n.fenster > 0 { 0 } else { fenster }; }
    if knopf(ui, &if n.datum > 0 { tag(n.datum) } else { t("ui.notiz.datum").to_string() }, n.datum > 0) { n.datum = if n.datum > 0 { 0 } else { abs + 30 }; }
    if n.datum > 0 {
        for (s, d) in [("−30", -30), ("−7", -7), ("−1", -1), ("+1", 1), ("+7", 7), ("+30", 30)] { if knopf(ui, s, false) { n.datum = (n.datum as i32 + d).max(abs as i32 + 1) as u32; } } // roh
    }
}
/// What a player known as `lo`–`hi` does for a position whose best own player has `best`: surely stronger, perhaps, or None.
fn verstaerkung((lo, hi): (f32, f32), best: f32) -> Option<String> {
    let (w, b) = (crate::scouting::spanne_text((lo, hi)), format!("{best:.0}"));
    if lo > best { Some(crate::tf!("ui.pages.verstaerkt_die_position_wertung_gegen", w, b)) }
    else if (lo + hi) / 2.0 > best { Some(crate::tf!("ui.pages.koennte_position_verstaerken", w, b)) }
    else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// 29.12.: "rating 55 vs 36" for a player only known as 41–69.
    #[test]
    fn verstaerkung_nennt_nur_die_spanne() {
        let e = |k: &str, w: &str, b: &str| Some(crate::inhalt::t(k).replace("%1", w).replace("%2", b));
        let (ja, vielleicht) = ("ui.pages.verstaerkt_die_position_wertung_gegen", "ui.pages.koennte_position_verstaerken");
        assert_eq!(verstaerkung((55.0, 55.0), 36.0), e(ja, "55", "36"), "fully known: one number");
        assert_eq!(verstaerkung((41.0, 69.0), 36.0), e(ja, "41–69", "36"));
        assert_eq!(verstaerkung((41.0, 69.0), 50.0), e(vielleicht, "41–69", "50"), "he may be worse than your best");
        assert_eq!(verstaerkung((41.0, 69.0), 60.0), None);
        assert_eq!(verstaerkung((55.0, 55.0), 55.0), None);
    }
    /// The interest filter shows what the label says, only scouted players, and nothing changes without it or with the switch off.
    #[test]
    fn filter_nach_interesse() {
        let mut c = Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        let fremd: Vec<usize> = (0..c.world.players.len()).filter(|&p| c.world.players[p].team >= 0 && !c.gehoert_uns(p)).collect();
        for (k, &p) in fremd.iter().enumerate() { c.world.players[p].know = if k % 3 == 0 { 0.0 } else { 1.0 }; }
        let filter = |c: &Career, w: usize| { let mut l = fremd.clone(); nach_interesse(c, &mut l, w); l };
        assert_eq!(filter(&c, 0), fremd);
        let t0 = std::time::Instant::now();
        let teile: Vec<Vec<usize>> = (1..4).map(|w| filter(&c, w)).collect();
        eprintln!("three filters over {} players: {:?}, hits {:?}", fremd.len(), t0.elapsed(), teile.iter().map(|t| t.len()).collect::<Vec<_>>());
        for (t, stufe) in teile.iter().zip([2, 1, 0]) { assert!(!t.is_empty() && t.iter().all(|&p| c.interesse(p) == Some(stufe))); }
        // together exactly the scouted ones
        assert_eq!(teile.iter().map(|t| t.len()).sum::<usize>(), fremd.iter().filter(|&&p| c.interesse(p).is_some()).count());
        assert!(teile.iter().flatten().all(|&p| c.world.players[p].know > 0.0));
        c.set_feature("interesse", false); // roh
        assert!(!c.interesse_an() && filter(&c, 1).is_empty());
    }
}
