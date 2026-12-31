//! Scouting 2.0: the overview "who do we need", the player search by kind of player, and the dossier of one player. What they
//! say about a player comes from spieler_dna.rs and with it only from what the scouts know.
use super::*;
use crate::spieler_dna::{Aehnlich, Bedarf, Dna, Fund, Passt};
use crate::suchprofil::{Suchprofil, POSITIONEN};

const JE_SEITE: usize = 300;
/// What a page worked out, kept until the day, the career or the language changes.
#[derive(Clone, PartialEq, Default)]
struct Stand { save: String, abs: u32, post: usize, auftraege: usize, analyst: usize, sprache: String }
fn stand(c: &Career) -> Stand {
    Stand { save: c.save_name.clone(), abs: c.abs(), post: c.inbox.len(), auftraege: c.auftraege.iter().map(|x| 1 + x.vorschlaege.len()).sum(), analyst: c.analyst_liste.len(), sprache: format!("{:?}", crate::inhalt::sprache()) } // roh
}
#[derive(Default)]
struct Woche { stand: Stand, bedarf: Vec<Bedarf>, funde: Vec<(Fund, String, String)> }
#[derive(Default)]
struct Treffer { stand: Stand, k: Suchprofil, liste: Vec<(usize, Option<Passt>)>, vorbilder: Vec<(usize, String)>, titel: String }
#[derive(Default)]
struct Akte { stand: Stand, wer: (usize, u32), trainer: Option<u8>, plus: Vec<String>, minus: Vec<String>, wie: Vec<(Aehnlich, String)> }
thread_local! {
    static WOCHE: std::cell::RefCell<Woche> = Default::default();
    static TREFFER: std::cell::RefCell<Treffer> = Default::default();
    static AKTE: std::cell::RefCell<Akte> = Default::default();
}
fn passt_farbe(p: Passt) -> (&'static str, Color) {
    let t = crate::inhalt::t;
    match p { Passt::Gut => (t("dna.passt.gut"), Theme::gut()), Passt::Unklar => (t("dna.passt.unklar"), Theme::achtung()), Passt::Anders => (t("dna.passt.anders"), Theme::text2()) }
}
/// His type in one line, never surer than we are.
fn typ_zeile(d: &Dna) -> String {
    match d.haupt {
        None => crate::inhalt::t("dna.unbekannt").into(),
        Some(h) if d.sicher == 0 => crate::tf!("dna.eher", typ_name(h)),
        Some(h) => format!("{} · {}", typ_name(h), crate::inhalt::t(&format!("dna.sicher.{}", d.sicher))), // roh
    }
}
fn verein(c: &Career, p: usize) -> String { let t = c.world.players[p].team; if t >= 0 { c.world.clubs[t as usize].name.clone() } else { crate::inhalt::t("ui.wort.vereinslos").into() } }
/// Name, or a search in words: its type, model player, positions and where.
pub(super) fn such_titel(c: &Career, k: &Suchprofil) -> String {
    let mut v: Vec<String> = vec![];
    if !k.name.is_empty() { v.push(k.name.clone()); }
    if let Some(i) = crate::wertung::typen_liste().iter().position(|x| x.id == k.typ) { v.push(typ_name(i as u8).into()); }
    if let Some(q) = c.vorbild(k) { v.push(crate::tf!("ui.auftrag.satz.wie", c.world.players[q].kurz())); }
    if !k.pos.is_empty() { v.push(k.pos.iter().map(|x| pos_de(x)).collect::<Vec<_>>().join("/")); }
    if let Some(l) = k.liga.and_then(|l| c.world.leagues.get(l)) { v.push(l.anzeige()); } else if !k.land.is_empty() { v.push(crate::nationen::anzeige(&k.land)); }
    v.join(" · ") // roh
}
/// Opens the player search for a position group (scoutbericht.rs gruppe).
pub(super) fn suche_oeffnen(v: &mut View, gr: &str) {
    v.go(Page::Scouting);
    v.tab = 1;
    v.sp_edit = Suchprofil { pos: POSITIONEN.iter().filter(|p| crate::scoutbericht::gruppe(p) == gr).map(|p| p.to_string()).collect(), ..Default::default() };
}
/// Opens the dossier of `p` at `tab`; Back returns to the list with its tab.
pub(super) fn dossier_oeffnen(v: &mut View, p: usize, tab: usize) {
    v.merken();
    (v.page, v.dossier, v.tab) = (Page::Scouting, Some(p), tab);
    v.scroll = 0.0; v.scrolls.clear();
    v.changed_at = get_time() as f32;
}
/// What "watch him" does now: whether someone is on him, and whether it would be a second opinion.
pub(super) fn beobachtet(c: &Career, p: usize) -> (bool, bool) {
    (c.auftraege.iter().any(|x| !x.fertig && x.spieler == Some(p)), c.know_of(p) >= crate::regeln::f("scouting", "wissen.bericht_ab") / 100.0)
}
/// Sends the first free scout to watch him, or for a second opinion once a report exists.
pub(super) fn beobachten(v: &mut View, c: &mut Career, p: usize) {
    let belegt: Vec<String> = c.auftraege.iter().filter(|x| !x.fertig).map(|x| x.scout.clone()).collect();
    let Some(scout) = c.scouts.iter().find(|s| !belegt.contains(&s.name)).map(|s| s.name.clone()) else { v.toast(crate::inhalt::t("ui.pages.alle_scouts_haben_schon_einen"), false); return };
    let art = if beobachtet(c, p).1 { crate::auftraege::ZWEITE } else { crate::auftraege::BEOBACHTEN };
    match c.auftrag_anlegen(crate::auftraege::Auftrag { art, scout, spieler: Some(p), ..Default::default() }, 21) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
}

// ================================================================ overview
pub(super) fn uebersicht(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    let st = stand(c);
    if WOCHE.with(|w| w.borrow().stand != st) {
        let funde = c.funde_woche().into_iter().take(40).map(|f| { let (p, m) = c.gruende(f.p); (f, p.into_iter().next().unwrap_or_default(), m.into_iter().next().unwrap_or_default()) }).collect();
        let neu = Woche { stand: st, bedarf: c.kader_bedarf(), funde };
        WOCHE.with(|w| *w.borrow_mut() = neu);
    }
    let (bedarf, funde) = WOCHE.with(|w| { let w = w.borrow(); (w.bedarf.clone(), w.funde.clone()) });
    // the three positions that need someone most
    let n = bedarf.len().clamp(1, 3) as f32;
    let (ox, oy, kw) = (x0() + 4.0, seite_oben(), (cbreite() - 12.0 * (n - 1.0)) / n);
    if bedarf.is_empty() {
        let r = Rect::new(ox, oy, cbreite(), 132.0);
        ui.card_titled(r, t("dna.bedarf.titel"), Theme::gut());
        ui.paragraph(t("dna.bedarf.keiner"), r.x + 16.0, r.y + 66.0, 16.0, r.w - 32.0, Theme::text2());
    }
    let mut suche = None;
    for (i, b) in bedarf.iter().take(3).enumerate() {
        let r = Rect::new(ox + i as f32 * (kw + 12.0), oy, kw, 132.0);
        let farbe = if b.stufe == 2 { Theme::problem() } else { Theme::achtung() };
        ui.card(r);
        draw_rectangle(r.x, r.y + 10.0, 4.0, r.h - 20.0, farbe);
        let dringend = t(&format!("dna.bedarf.stufe.{}", b.stufe));
        ui.text_right(dringend, r.x + r.w - 14.0, r.y + 28.0, 14.0, lesbar(farbe, Theme::flaeche(), 4.0));
        ui.title(&ui.fit(&crate::medien::gross(t(&format!("ui.stat.gruppe_lang.{}", b.gruppe))), 20.0, r.w - 44.0 - ui.measure(dringend, 14.0)), r.x + 18.0, r.y + 30.0, 20.0, Theme::text());
        ui.text_passend(t(&format!("bedarf.grund.{}", b.grund)), r.x + 18.0, r.y + 54.0, 14.0, r.w - 32.0, 2, Theme::text2());
        if ui.button(Rect::new(r.x + 18.0, r.y + r.h - 42.0, r.w - 36.0, 30.0), t("dna.bedarf.zeigen"), false) { suche = Some(b.gruppe); }
    }
    if let Some(gr) = suche { v.merken(); suche_oeffnen(v, gr); return; }

    // who came up this week
    let y0 = oy + 144.0;
    let l = Rect::new(ox, y0, cbreite() * 0.64, hoehe() - y0 - 16.0);
    ui.card_titled(l, &crate::tf!("dna.funde.titel", funde.len()), Theme::akzent());
    let area = innen(l);
    if funde.is_empty() { ui.paragraph(t("dna.funde.leer"), l.x + 16.0, l.y + 66.0, 15.0, l.w - 32.0, Theme::text2()); }
    let zh = 88.0;
    let vis = ((area.h / zh) as usize).max(1);
    let start = scroll_rows(ui, v, area, funde.len(), vis);
    let mut klick = None;
    for (k, (f, plus, minus)) in funde.iter().skip(start).take(vis).enumerate() {
        let (pl, d) = (&c.world.players[f.p], c.dna(f.p));
        let r = Rect::new(area.x, area.y + k as f32 * zh, area.w - 14.0, zh);
        zeilen_grund(ui, r, &pl.pos, false);
        ui.player_photo(r.x + 42.0, r.y + zh / 2.0, 27.0, pl.id, &pl.name);
        let (x, bw) = (r.x + 82.0, r.w * 0.42 - 90.0);
        ui.text_semi(&ui.fit(&pl.name, 17.0, bw), x, r.y + 26.0, 17.0, Theme::text());
        ui.text(&ui.fit(&format!("{} · {} · {}", pl.age, pos_de(&pl.pos), verein(c, f.p)), 13.0, bw), x, r.y + 45.0, 13.0, Theme::text2());
        ui.text_passend(&typ_zeile(&d), x, r.y + 65.0, 14.0, bw, 1, if d.sicher == 0 { Theme::text2() } else { lesbar(Theme::akzent(), Theme::flaeche(), 4.5) });
        let (x, bw) = (r.x + r.w * 0.42, r.w * 0.58 - 12.0);
        grund_zeile(ui, plus, true, x, r.y + 25.0, bw, 1);
        grund_zeile(ui, minus, false, x, r.y + 46.0, bw, 1);
        ui.text(&ui.fit(&f.woher, 12.0, bw), x, r.y + 68.0, 12.0, Theme::gedaempft());
        if ui.hit(r) { klick = Some(f.p); }
    }
    if let Some(p) = klick { dossier_oeffnen(v, p, 0); return; }

    // who is working on what, and who is free
    let r = Rect::new(l.x + l.w + 12.0, y0, cbreite() - l.w - 12.0, l.h);
    ui.card_titled(r, &crate::tf!("ui.auftrag.liste", c.auftraege_laufend(), c.auftraege_max()), Theme::verein());
    if ui.button_gold(Rect::new(r.x + 14.0, r.y + r.h - 50.0, r.w - 28.0, 38.0), t("ui.auftrag.neu_titel")) { v.tab = 2; bereich_waehlen(0); v.scrolls.clear(); return; }
    let ra = Rect::new(r.x, r.y + 36.0, r.w, r.h - 92.0);
    let s = bereich(ui, v, ra);
    let (abs, mut y) = (c.abs(), ra.y + 22.0 - s);
    let (x, w) = (r.x + 16.0, r.w - 36.0);
    for a in c.auftraege.iter().filter(|a| !a.fertig) {
        ui.text_semi(&ui.fit(&auftrag_titel(c, a), 15.0, w), x, y, 15.0, Theme::text());
        ui.text(&ui.fit(&crate::tf!("ui.auftrag.noch_tage", a.ende.saturating_sub(abs), a.scout.clone()), 13.0, w), x, y + 18.0, 13.0, Theme::text2());
        ui.bar(x, y + 26.0, w, 4.0, abs.saturating_sub(a.start) as f32 / (a.ende - a.start).max(1) as f32, Theme::akzent());
        y += 54.0;
    }
    // assignments given on the scouts' own cards
    for s in c.scouts.iter() {
        let tage = s.p.as_ref().map_or(0, |p| p.auftrag_bis.saturating_sub(abs));
        if (tage == 0 && s.watch.is_none()) || c.auftraege.iter().any(|a| !a.fertig && a.scout == s.name) { continue; }
        let was = s.watch.map(|p| c.world.players[p].name.clone()).or(s.league.map(|l| c.world.leagues[l].anzeige())).unwrap_or_else(|| t("ui.auftrag.welt").into());
        ui.text_semi(&ui.fit(&was, 15.0, w), x, y, 15.0, Theme::text());
        ui.text(&ui.fit(&if tage > 0 { crate::tf!("ui.auftrag.noch_tage", tage, s.name.clone()) } else { s.name.clone() }, 13.0, w), x, y + 18.0, 13.0, Theme::text2());
        y += 44.0;
    }
    let frei: Vec<String> = (0..c.scouts.len()).filter(|&s| !c.scout_beauftragt(s) && c.analyst() != Some(s)).map(|s| c.scouts[s].name.clone()).collect();
    ui.text_semi(&crate::tf!("dna.freie_scouts", frei.len()), x, y + 6.0, 14.0, Theme::text2());
    y += 34.0;
    for n in &frei {
        ui.figur(x + 14.0, y, 14.0, n, crate::ui::Rolle::Scout);
        ui.text(&ui.fit(n, 15.0, w - 40.0), x + 38.0, y + 5.0, 15.0, Theme::text());
        y += 36.0;
    }
    bereich_ende(ra, s, y);
}
/// A reason with its sign, green for and red against; returns the lines it took.
fn grund_zeile(ui: &Ui, s: &str, dafuer: bool, x: f32, y: f32, w: f32, zeilen: usize) -> usize {
    if s.is_empty() { return 0; }
    let f = lesbar(if dafuer { Theme::gut() } else { Theme::problem() }, Theme::flaeche(), 4.0);
    ui.text_semi(if dafuer { "+" } else { "−" }, x, y, 16.0, f); // roh
    ui.text_passend(s, x + 18.0, y, 14.0, w - 18.0, zeilen, Theme::text())
}

// ================================================================ search
pub(super) fn spielersuche(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    let st = stand(c);
    // the name does not change who fits
    let k = Suchprofil { name: String::new(), ..v.sp_edit.clone() };
    if TREFFER.with(|x| { let x = x.borrow(); x.stand != st || x.k != k }) {
        let mut liste = c.dna_suche(&k, usize::MAX);
        let n = |p: Passt| liste.iter().filter(|x| x.1 == Some(p)).count();
        let titel = if k.typ.is_empty() && k.wie == 0 { crate::tf!("dna.suche.treffer", liste.len()) } else { crate::tf!("dna.suche.treffer_typ", n(Passt::Gut), n(Passt::Unklar)) };
        liste.truncate(JE_SEITE);
        let alt = TREFFER.with(|x| { let x = x.borrow(); (x.stand == st).then(|| x.vorbilder.clone()) });
        let vorbilder = alt.unwrap_or_else(|| {
            let ab = crate::regeln::f("spieler_dna", "aehnlich.wissen") / 100.0;
            let mut v: Vec<(usize, String)> = (0..c.world.players.len()).filter(|&p| { let x = &c.world.players[p]; x.team != -2 && x.youth == 0 && c.know_of(p) >= ab }).map(|p| (p, format!("{} ({})", c.world.players[p].name, pos_de(&c.world.players[p].pos)))).collect(); // roh
            v.sort_by_cached_key(|x| crate::world::falten(&x.1));
            v
        });
        TREFFER.with(|x| *x.borrow_mut() = Treffer { stand: st, k, liste, vorbilder, titel });
    }
    let (liste, mut vorbilder, titel) = TREFFER.with(|x| { let x = x.borrow(); (x.liste.clone(), x.vorbilder.clone(), x.titel.clone()) });
    let vorbild = c.vorbild(&v.sp_edit);
    // one we know less by now stays chosen
    if let Some(q) = vorbild.filter(|q| vorbilder.iter().all(|x| x.0 != *q)) { vorbilder.insert(0, (q, c.world.players[q].name.clone())); }

    let l = Rect::new(x0() + 4.0, seite_oben(), (cbreite() * 0.28).max(330.0), hoehe() - seite_oben() - 16.0);
    let (x, w) = (l.x + 14.0, l.w - 28.0);
    // the choice lists: kind of player, country, league, model player
    let k = &v.sp_edit;
    let typen: Vec<u8> = (0..crate::wertung::typen_liste().len() as u8).filter(|&i| k.pos.is_empty() || k.pos.iter().any(|p| crate::wertung::auf_position(i, p)) || crate::wertung::typen_liste()[i as usize].id == k.typ).collect();
    let gruppen = ligen_gruppen(c, |l| c.world.leagues[l].teams.len() >= 8);
    let laender: Vec<String> = { let mut s: Vec<String> = gruppen.iter().flat_map(|g| g.1.iter()).map(|&l| crate::preise::liga_land(&c.world, l)).collect(); s.sort_by_cached_key(|x| crate::world::falten(&crate::nationen::anzeige(x))); s.dedup(); s };
    let ligen: Vec<usize> = gruppen.iter().flat_map(|g| g.1.iter().copied()).filter(|&l| k.land.is_empty() || crate::preise::liga_land(&c.world, l) == k.land).collect();
    let egal = || std::iter::once(t("dna.egal").to_string());
    let feld = |i: usize, titel: &str, items: Vec<String>, sel: Option<usize>| Auswahl { r: Rect::new(x, l.y + 128.0 + i as f32 * 48.0, w, 42.0), titel: titel.into(), items, sel: sel.map_or(0, |s| s + 1) };
    let felder = [
        feld(0, t("dna.suche.typ"), egal().chain(typen.iter().map(|&i| typ_name(i).to_string())).collect(), typen.iter().position(|&i| crate::wertung::typen_liste()[i as usize].id == k.typ)),
        feld(1, t("dna.suche.wie"), egal().chain(vorbilder.iter().map(|x| x.1.clone())).collect(), vorbilder.iter().position(|x| Some(x.0) == vorbild)),
        feld(2, t("ui.auftrag.weite.1"), egal().chain(laender.iter().map(|x| crate::nationen::anzeige(x))).collect(), laender.iter().position(|x| *x == k.land)),
        feld(3, t("ui.auftrag.weite.0"), egal().chain(ligen.iter().map(|&l| c.world.leagues[l].anzeige())).collect(), ligen.iter().position(|&l| Some(l) == k.liga)),
    ];
    if let Some((f, i)) = auswahl_vorher(ui, v, &felder) {
        let (k, i) = (&mut v.sp_edit, i.checked_sub(1));
        match f {
            0 => k.typ = i.map(|i| crate::wertung::typen_liste()[typen[i] as usize].id.clone()).unwrap_or_default(),
            1 => k.wie = i.map_or(0, |i| c.world.players[vorbilder[i].0].id),
            2 => (k.land, k.liga) = (i.map(|i| laender[i].clone()).unwrap_or_default(), None),
            _ => k.liga = i.map(|i| ligen[i]),
        }
        return;
    }
    ui.card_titled(l, t("dna.suche.titel"), Theme::akzent());
    let bw = (w - 6.0 * 6.0) / 7.0;
    for (i, ps) in POSITIONEN.iter().enumerate() {
        let r = Rect::new(x + (i % 7) as f32 * (bw + 6.0), l.y + 48.0 + (i / 7) as f32 * 36.0, bw, 30.0);
        let an = v.sp_edit.pos.iter().any(|x| x == ps);
        rrect(r.x, r.y, r.w, r.h, 6.0, if an { Theme::teil(ps) } else { alpha(Theme::teil(ps), 0.12) });
        ui.text_center(&ui.fit(pos_de(ps), 13.0, bw), r.x + bw / 2.0, r.y + 20.0, 13.0, if an { WHITE } else { lesbar(Theme::teil(ps), Theme::flaeche(), 4.0) });
        if ui.hit(r) { if an { v.sp_edit.pos.retain(|x| x != ps); } else { v.sp_edit.pos.push(ps.to_string()); } }
    }
    // age and fee
    let mut y = l.y + 128.0 + 4.0 * 48.0 + 6.0;
    let k = &mut v.sp_edit;
    let zahl = |x: u32, s: String| if x == 0 { t("sup.egal").to_string() } else { s };
    let zeilen = [
        (t("sup.alter_min"), k.alter_min as i32, 14, 40, zahl(k.alter_min as u32, k.alter_min.to_string())),
        (t("sup.alter_max"), k.alter_max as i32, 14, 40, zahl(k.alter_max as u32, k.alter_max.to_string())),
        (t("dna.suche.abloese"), k.abloese_max as i32, 0, 200, zahl(k.abloese_max, money(k.abloese_max as f64 * 1e6))),
    ];
    for (i, (n, wert, min, max, txt)) in zeilen.iter().enumerate() {
        ui.text(&ui.fit(n, 14.0, w - 12.0 - ui.measure_semi(txt, 14.0)), x, y + 14.0, 14.0, Theme::text2());
        ui.text_semi(txt, x + w - ui.measure_semi(txt, 14.0), y + 14.0, 14.0, Theme::text());
        // the left end is "any": nobody is younger than 15
        if let Some(z) = ui.slider(Rect::new(x, y + 18.0, w, 20.0), (*wert).max(*min), *min, *max) {
            let z = if z == *min { 0 } else { z };
            match i { 0 => k.alter_min = z as u8, 1 => k.alter_max = z as u8, _ => k.abloese_max = z as u32 }
        }
        y += 44.0;
    }
    // what is set on the page with every filter counts here too
    let hier = Suchprofil { pos: k.pos.clone(), typ: k.typ.clone(), wie: k.wie, land: k.land.clone(), liga: k.liga, alter_min: k.alter_min, alter_max: k.alter_max, abloese_max: k.abloese_max, ..Default::default() }.aktiv();
    let mehr = k.aktiv() - hier;
    let hb = (w - 8.0) / 2.0;
    y += 4.0;
    if ui.button(Rect::new(x, y, hb, 30.0), &if mehr > 0 { crate::tf!("dna.suche.mehr_n", mehr) } else { t("dna.suche.mehr").to_string() }, false) { v.go(Page::Merkliste); v.tab = 1; return; }
    if ui.button(Rect::new(x + hb + 8.0, y, hb, 30.0), t("dna.suche.leeren"), false) { v.sp_edit = Default::default(); }
    y += 38.0;
    if ui.button(Rect::new(x, y, w, 34.0), t("dna.suche.scout"), true) {
        let k = v.sp_edit.clone();
        if k.aktiv() == 0 { v.toast(t("dna.suche.erst_waehlen"), false); } else { match c.suche_beauftragen(&k, 28) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) } }
    }
    y += 44.0;
    let nr = Rect::new(x, y, w - 128.0, 32.0);
    if ui.hit(nr) { v.market_focus = true; } else if ui.clicked { v.market_focus = false; }
    let fokus = v.market_focus;
    ui.input_max(nr, &mut v.sp_edit.name, fokus, &ui.fit(t("sup.name_platz"), 20.0, nr.w - 40.0), 30);
    if ui.button(Rect::new(x + w - 120.0, y, 120.0, 32.0), t("dna.suche.speichern"), false) {
        match c.profil_speichern(v.sp_edit.clone()) { Ok(n) => { v.toast(&crate::tf!("sup.ok.gespeichert", n), true); v.sp_edit.name = n; } Err(e) => v.toast(&e, false) }
    }
    y += 42.0;
    // the saved searches, in the room that is left
    let ra = Rect::new(l.x, y, l.w, l.y + l.h - y - 6.0);
    if ra.h > 34.0 && !c.suchprofile.is_empty() {
        let s = bereich(ui, v, ra);
        let mut y = ra.y - s;
        for p in &c.suchprofile {
            let r = Rect::new(x, y, w - 8.0, 28.0);
            if ui.button(r, &ui.fit(&p.name, 14.0, r.w - 16.0), *p == v.sp_edit) { v.sp_edit = p.clone(); }
            y += 34.0;
        }
        bereich_ende(ra, s, y);
    }

    // who fits
    let r = Rect::new(l.x + l.w + 12.0, l.y, cbreite() - l.w - 12.0, l.h);
    ui.card_titled(r, &titel, Theme::verein());
    let sp = [0.0, r.w * 0.33, r.w * 0.56, r.w * 0.645, r.w * 0.79, r.w * 0.93];
    let kopf = [t("ui.wort.gross_name"), t("dna.suche.typ"), t("dna.spalte.staerke"), t("dna.suche.abloese_kurz"), t("dna.spalte.passt"), t("dna.spalte.gesehen")];
    for (i, k) in kopf.iter().enumerate() { let bis = sp.get(i + 1).copied().unwrap_or(r.w); ui.text(&ui.fit(&k.to_uppercase(), 11.0, bis - sp[i] - 10.0), r.x + sp[i] + 14.0, r.y + 54.0, 11.0, Theme::gedaempft()); }
    let area = Rect::new(r.x, r.y + 62.0, r.w, r.h - 68.0);
    if liste.is_empty() { ui.paragraph(c.profil_leer(&v.sp_edit), r.x + 16.0, r.y + 90.0, 15.0, r.w - 32.0, Theme::text2()); }
    let vis = ((area.h / 54.0) as usize).max(1);
    let start = scroll_rows(ui, v, area, liste.len(), vis);
    let mut klick = None;
    for (i, &(p, passt)) in liste.iter().skip(start).take(vis).enumerate() {
        let (pl, d) = (&c.world.players[p], c.dna(p));
        let z = Rect::new(area.x, area.y + i as f32 * 54.0, area.w - 14.0, 54.0);
        zeilen_grund(ui, z, &pl.pos, false);
        ui.player_photo(z.x + 34.0, z.y + 27.0, 20.0, pl.id, &pl.name);
        let nw = sp[1] - 72.0;
        ui.text_semi(&ui.fit(&pl.name, 16.0, nw), z.x + 64.0, z.y + 23.0, 16.0, Theme::text());
        ui.text(&ui.fit(&format!("{} · {} · {} · {}", pos_de(&pl.pos), pl.age, crate::nationen::name_anzeige(&c.world, pl.nat), verein(c, p)), 12.0, nw), z.x + 64.0, z.y + 41.0, 12.0, Theme::text2());
        if let Some(n) = d.neben { ui.text(&ui.fit(&crate::tf!("dna.nebentyp", typ_name(n)), 12.0, sp[2] - sp[1] - 24.0), z.x + sp[1] + 14.0, z.y + 41.0, 12.0, Theme::text2()); }
        ui.text_passend(&typ_zeile(&d), z.x + sp[1] + 14.0, z.y + if d.neben.is_some() { 23.0 } else { 32.0 }, 14.0, sp[2] - sp[1] - 24.0, 1, if d.sicher == 0 { Theme::text2() } else { Theme::text() });
        strength_cell(ui, c, p, z.x + (sp[2] + sp[3]) / 2.0, z.y + 27.0);
        ui.text_passend(&c.abloese_text(p), z.x + sp[3] + 14.0, z.y + 32.0, 14.0, sp[4] - sp[3] - 20.0, 1, Theme::text());
        if let Some(x) = passt { let (n, f) = passt_farbe(x); ui.text_passend(n, z.x + sp[4] + 14.0, z.y + 32.0, 14.0, sp[5] - sp[4] - 20.0, 1, lesbar(f, Theme::flaeche(), 4.0)); }
        ui.text(&c.gesehene_spiele(p).to_string(), z.x + sp[5] + 20.0, z.y + 32.0, 14.0, Theme::text2());
        if ui.hit(z) { klick = Some(p); }
    }
    auswahl_zeichnen(ui, v, &felder);
    if let Some(p) = klick { dossier_oeffnen(v, p, 0); }
}

// ================================================================ dossier
pub(super) fn dossier(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize) {
    let t = crate::inhalt::t;
    tabs(ui, v, &[t("dna.reiter.spielweise"), t("dna.reiter.leistung"), t("dna.reiter.berichte")]);
    let zurueck = Rect::new(x0() + cbreite() - 136.0, seite_oben() - 44.0, 140.0, 32.0);
    if ui.button(zurueck, t("ui.meldung.zurueck"), false) { if !v.blaettern(false) { v.dossier = None; v.tab = 0; } return; }
    let st = stand(c);
    let wer = (p, c.know_of(p).to_bits());
    if AKTE.with(|a| { let a = a.borrow(); a.stand != st || a.wer != wer }) {
        let (plus, minus) = if c.gehoert_uns(p) { (vec![], vec![]) } else { c.gruende(p) };
        let wie = c.erinnert_an(p).iter().map(|x| (x.clone(), c.aehnlich_text(p, x))).collect();
        let neu = Akte { stand: st, wer, trainer: c.dna_trainer(p), plus, minus, wie };
        AKTE.with(|a| *a.borrow_mut() = neu);
    }
    let pl = c.world.players[p].clone();
    let unser = c.gehoert_uns(p);
    // the head: who, how good, how dear, how often seen
    let r = Rect::new(x0() + 4.0, seite_oben(), cbreite(), 128.0);
    ui.card(r);
    draw_rectangle(r.x, r.y, 4.0, r.h, Theme::teil(&pl.pos));
    ui.player_photo(r.x + 70.0, r.y + 64.0, 48.0, pl.id, &pl.name);
    let (x, bw) = (r.x + 136.0, r.w * 0.34);
    ui.title(&ui.fit(&pl.name, 26.0, bw), x, r.y + 40.0, 26.0, Theme::text());
    ui.text(&ui.fit(&format!("{} · {} · {}", pos_de(&pl.pos), pl.age, crate::nationen::name_anzeige(&c.world, pl.nat)), 15.0, bw), x, r.y + 64.0, 15.0, Theme::text2());
    ui.text(&ui.fit(&verein(c, p), 15.0, bw), x, r.y + 86.0, 15.0, Theme::text2());
    let n = c.gesehene_spiele(p);
    let mut kx = x + bw + 16.0;
    let kw = ((r.x + r.w - 14.0 - kx) / 3.0).max(90.0);
    for (titel, wert) in [(t("dna.spalte.staerke"), c.staerke_text(p)), (t("dna.suche.abloese_kurz"), if unser { "–".into() } else { c.abloese_text(p) }), (t("dna.spalte.gesehen"), n.to_string())] {
        ui.text(&ui.fit(titel, 13.0, kw - 8.0), kx, r.y + 24.0, 13.0, Theme::gedaempft());
        ui.text_passend(&wert, kx, r.y + 50.0, 20.0, kw - 8.0, 1, Theme::text());
        kx += kw;
    }
    let (laeuft, zweite) = beobachtet(c, p);
    let gemerkt = c.merkliste.contains(&p);
    let mut knoepfe = vec![(0, t("ui.vgl.vergleichen")), (3, t("dna.knopf.profil"))];
    if !unser { knoepfe.insert(1, (1, t(if gemerkt { "dna.knopf.gemerkt" } else { "dna.knopf.merken" }))); knoepfe.insert(2, (2, t(if laeuft { "ui.auftrag.laeuft" } else if zweite { "ui.auftrag.art.zweite" } else { "dna.knopf.weiter" }))); }
    let (kx, kb) = (x + bw + 16.0, (r.x + r.w - 14.0 - x - bw - 16.0 + 8.0) / knoepfe.len() as f32);
    for (i, (was, n)) in knoepfe.into_iter().enumerate() {
        let an = (was == 1 && gemerkt) || (was == 2 && laeuft);
        if !ui.button(Rect::new(kx + i as f32 * kb, r.y + 78.0, kb - 8.0, 34.0), n, an) { continue; }
        match was {
            0 => { v.vergleich = [Some(p), None, None]; v.go(Page::Vergleich); return; }
            1 if gemerkt => { c.merkliste.retain(|&x| x != p); c.notizen.remove(&p); }
            1 => { c.merkliste.push(p); v.toast(t("ui.post.auf_merkliste"), true); }
            2 => if !laeuft { beobachten(v, c, p) },
            _ => { v.sel_player = Some(p); v.go(Page::Spielerprofil); return; }
        }
    }
    let r = Rect::new(r.x, r.y + r.h + 12.0, r.w, hoehe() - r.y - r.h - 28.0);
    match v.tab { 0 => spielweise(ui, v, c, p, r), 1 => leistung(ui, c, p, r), _ => berichte(ui, v, c, p, r) }
}
/// What kind of player he is: type, the three layers, his traits, the reasons and who he reminds of.
fn spielweise(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize, r: Rect) {
    let t = crate::inhalt::t;
    let d = c.dna(p);
    let (trainer, plus, minus, wie) = AKTE.with(|a| { let a = a.borrow(); (a.trainer, a.plus.clone(), a.minus.clone(), a.wie.clone()) });
    let l = Rect::new(r.x, r.y, r.w * 0.6, r.h);
    ui.card(l);
    let s = bereich(ui, v, l);
    let (x, w) = (l.x + 18.0, l.w - 44.0);
    let mut y = l.y + 36.0 - s;
    let kopf = d.haupt.map_or(t("dna.unbekannt").to_string(), |h| if d.sicher == 0 { crate::tf!("dna.eher_gross", typ_name(h)) } else { typ_name(h).to_string() });
    if let Some(h) = d.haupt { rollen_icon(typ_symbol(h), x + 14.0, y - 9.0, Theme::akzent()); }
    let ix = if d.haupt.is_some() { x + 38.0 } else { x };
    ui.title(&ui.fit(&kopf, 28.0, w - 38.0), ix, y, 28.0, Theme::text());
    y += 26.0;
    if d.haupt.is_some() {
        let mut z = t(&format!("dna.sicher.{}", d.sicher)).to_string();
        if let Some(n) = d.neben { z = format!("{} · {z}", crate::tf!("dna.nebentyp", typ_name(n))); } // roh
        ui.text_passend(&z, x, y, 15.0, w, 1, lesbar(Theme::akzent(), Theme::flaeche(), 4.5));
        y += 26.0;
    }
    y = ui.paragraph(&d.haupt.map_or(t("dna.unbekannt_text").to_string(), |h| typ_text(h).to_string()), x, y, 15.0, w, Theme::text2()) + 10.0;
    // the three layers side by side
    let kw = (w - 20.0) / 3.0;
    let platz = d.platz.map(|x| (typ_name(x), crate::tf!("dna.platz.text", d.minuten)));
    let karten = [
        (t("dna.ebene.natur"), d.natur.map(|x| (typ_name(x), t("dna.natur.text").to_string())), t("dna.unbekannt")),
        (t("dna.ebene.trainer"), trainer.map(|x| (typ_name(x), t("dna.trainer.text").to_string())), t(if c.world.players[p].team < 0 { "dna.trainer.keiner" } else { "dna.unbekannt" })),
        (t("dna.ebene.platz"), platz, t("dna.platz.leer")),
    ];
    for (i, (titel, inhalt, leer)) in karten.into_iter().enumerate() {
        let k = Rect::new(x + i as f32 * (kw + 10.0), y, kw, 116.0);
        rrect(k.x, k.y, k.w, k.h, 8.0, Theme::erhoehung());
        ui.text(&ui.fit(&titel.to_uppercase(), 11.0, k.w - 20.0), k.x + 10.0, k.y + 20.0, 11.0, Theme::gedaempft());
        match inhalt {
            Some((n, text)) => { let z = ui.text_passend(n, k.x + 10.0, k.y + 42.0, 16.0, k.w - 20.0, 2, Theme::text()); ui.text_passend(&text, k.x + 10.0, k.y + 46.0 + z as f32 * 20.0, 12.0, k.w - 20.0, 2, Theme::text2()); }
            None => { ui.text_passend(leer, k.x + 10.0, k.y + 44.0, 13.0, k.w - 20.0, 3, Theme::text2()); }
        }
    }
    y += 148.0;
    // traits against the players of his position
    let gr = t(&format!("ui.stat.gruppe_lang.{}", crate::scoutbericht::gruppe(&c.world.players[p].pos)));
    ui.text_semi(&ui.fit(&crate::tf!("dna.merkmale.titel", gr), 16.0, w), x, y, 16.0, Theme::text());
    y = ui.paragraph(t(if d.merkmale.is_empty() { "dna.merkmale.leer" } else { "dna.merkmale.hinweis" }), x, y + 20.0, 13.0, w, Theme::gedaempft()) + 12.0;
    let (nw, ww) = (w * 0.24, w * 0.24);
    for m in &d.merkmale {
        ui.text(&ui.fit(t(&format!("dna.merkmal.{}", m.id)), 14.0, nw - 8.0), x, y + 5.0, 14.0, Theme::text());
        let (bx, bb) = (x + nw, w - nw - ww - 12.0);
        rrect(bx, y - 5.0, bb, 10.0, 5.0, Theme::erhoehung());
        // a point when we know exactly, else as wide as our doubt
        let (von, bis) = (m.pz.0 / 100.0 * bb, m.pz.1 / 100.0 * bb);
        let b = (bis - von).max(10.0);
        rrect(bx + von.min(bb - b), y - 5.0, b, 10.0, 5.0, if m.wort.is_some() { Theme::akzent() } else { alpha(Theme::akzent(), 0.45) });
        draw_rectangle(bx + bb / 2.0, y - 8.0, 1.0, 16.0, Theme::linie());
        ui.text_passend(&m.wort.map_or("?".to_string(), |s| t(&format!("dna.stufe.{s}")).to_string()), bx + bb + 12.0, y + 5.0, 14.0, ww, 1, Theme::text2());
        y += 28.0;
    }
    bereich_ende(l, s, y);

    // sign him?
    let q = Rect::new(l.x + l.w + 12.0, r.y, r.w - l.w - 12.0, r.h);
    ui.card(q);
    let s = bereich(ui, v, q);
    let (x, w) = (q.x + 18.0, q.w - 44.0);
    let mut y = q.y + 32.0 - s;
    if !c.gehoert_uns(p) {
        ui.title(&ui.fit(t("dna.gruende.titel"), 20.0, w), x, y, 20.0, Theme::text());
        y += 28.0;
        for (titel, liste, dafuer) in [(t("dna.gruende.dafuer"), &plus, true), (t("dna.gruende.dagegen"), &minus, false)] {
            ui.text_semi(titel, x, y, 14.0, Theme::text2());
            y += 24.0;
            for g in liste { y += grund_zeile(ui, g, dafuer, x, y, w, 3).max(1) as f32 * 19.0 + 6.0; }
            if liste.is_empty() { ui.text(t("dna.gruende.nichts"), x, y, 14.0, Theme::gedaempft()); y += 25.0; }
            y += 8.0;
        }
        y += 12.0;
    }
    ui.title(&ui.fit(t("dna.wie.titel"), 20.0, w), x, y, 20.0, Theme::text());
    y = ui.paragraph(t(if wie.is_empty() { "dna.wie.leer" } else { "dna.wie.hinweis" }), x, y + 22.0, 13.0, w, Theme::gedaempft()) + 14.0;
    let mut klick = None;
    for (a, text) in &wie {
        let o = &c.world.players[a.p];
        let oben = y;
        ui.player_photo(x + 22.0, y + 14.0, 22.0, o.id, &o.name);
        ui.text_semi(&ui.fit(&o.name, 15.0, w - 56.0), x + 54.0, y + 4.0, 15.0, Theme::text());
        ui.text(&ui.fit(&format!("{} · {}", pos_de(&o.pos), verein(c, a.p)), 12.0, w - 56.0), x + 54.0, y + 21.0, 12.0, Theme::text2());
        y = ui.paragraph(text, x + 54.0, y + 40.0, 13.0, w - 56.0, Theme::text()).max(oben + 46.0) + 12.0;
        if ui.hit(Rect::new(x, oben - 12.0, w, 40.0)) { klick = Some(a.p); }
    }
    bereich_ende(q, s, y);
    if let Some(p) = klick { dossier_oeffnen(v, p, 0); }
}
/// What he did: this season as everyone can read it, and season by season what was counted in matches really played.
fn leistung(ui: &mut Ui, c: &Career, p: usize, r: Rect) {
    use crate::statistik as s;
    let t = crate::inhalt::t;
    let pl = c.world.players[p].clone();
    let kw = (r.w - 36.0) / 4.0;
    let note = if pl.rn > 0 { format!("{:.1}", pl.avg_rating()) } else { "–".into() };
    for (i, (n, wert)) in [(t("dna.leistung.spiele"), pl.apps.to_string()), (t("ui.stat.tore"), pl.goals.to_string()), (t("ui.stat.vorlagen"), pl.assists.to_string()), (t("dna.leistung.note"), note)].into_iter().enumerate() {
        kpi(ui, Rect::new(r.x + i as f32 * (kw + 12.0), r.y, kw, 96.0), n, &wert, t("dna.leistung.saison"), Theme::linie());
    }
    let q = Rect::new(r.x, r.y + 108.0, r.w, r.h - 108.0);
    ui.card_titled(q, t("dna.leistung.titel"), Theme::akzent());
    let sieht = c.gehoert_uns(p) || markt_erweitert(c, p);
    let mut saisons: Vec<(u32, s::Stat)> = vec![];
    for a in pl.profil.archiv.iter().rev() { match saisons.iter_mut().find(|x| x.0 == a.season) { Some(x) => s::add(&mut x.1, &a.st), None => { let mut st = vec![]; s::add(&mut st, &a.st); saisons.push((a.season, st)); } } }
    saisons.sort_by_key(|x| std::cmp::Reverse(x.0));
    if !sieht || saisons.is_empty() { ui.paragraph(t(if sieht { "dna.platz.leer" } else { "dna.leistung.gesperrt" }), q.x + 16.0, q.y + 66.0, 15.0, q.w - 32.0, Theme::text2()); return; }
    let spalten: [(&str, usize); 10] = [("ui.stat.tore", s::TORE), ("ui.stat.vorlagen", s::VORLAGEN), ("ui.stat.schuesse", s::SCHUESSE), ("ui.stat.schluesselpaesse", s::SCHLUESSEL), ("ui.stat.paesse", s::PAESSE), ("ui.stat.prog_paesse", s::PROG_PAESSE),
        ("ui.stat.dribblings", s::DRIBB), ("ui.stat.flanken", s::FLANKEN), ("ui.stat.tacklings", s::TACKL), ("ui.stat.abgefangen", s::ABGEF)];
    let sb = (q.w - 36.0 - 150.0) / 10.0;
    ui.text(t("dna.leistung.je90"), q.x + 18.0, q.y + 60.0, 13.0, Theme::gedaempft());
    for (i, x) in spalten.iter().enumerate() { let kx = q.x + 168.0 + i as f32 * sb; ui.text_passend(t(x.0), kx, q.y + 86.0, 12.0, sb - 8.0, 2, Theme::text2()); }
    for (z, (jahr, st)) in saisons.iter().take(((q.h - 130.0) / 40.0).max(1.0) as usize).enumerate() {
        let y = q.y + 134.0 + z as f32 * 40.0;
        draw_rectangle(q.x + 14.0, y - 22.0, q.w - 28.0, 1.0, Theme::linie());
        ui.text_semi(&crate::date::season_label(*jahr), q.x + 18.0, y - 2.0, 15.0, Theme::text());
        ui.text(&crate::tf!("ui.stat.rad_minuten", s::get(st, s::MIN)), q.x + 18.0, y + 13.0, 11.0, Theme::gedaempft());
        for (i, x) in spalten.iter().enumerate() { ui.text(&s::pro90(st, x.1).map_or("–".into(), dez2), q.x + 168.0 + i as f32 * sb, y + 4.0, 15.0, Theme::text()); }
    }
}
/// What the scouts wrote about him, newest first, under what they would do today.
fn berichte(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize, r: Rect) {
    let t = crate::inhalt::t;
    ui.card(r);
    let s = bereich(ui, v, r);
    let (x, w) = (r.x + 20.0, r.w - 50.0);
    let mut y = r.y + 34.0 - s;
    let kennt = !c.gehoert_uns(p) && beobachtet(c, p).1;
    if kennt {
        let u = c.scout_urteil(p).urteil;
        let (wort, text) = (t(&format!("ui.sb.urteil.{u}")), c.urteil_text(p));
        ui.title(wort, x, y, 22.0, lesbar(urteil_farbe(u), Theme::flaeche(), 4.0));
        y = ui.paragraph(text.strip_prefix(wort).unwrap_or(&text).trim_start(), x, y + 26.0, 15.0, w, Theme::text()) + 22.0;
    }
    let mut keine = true;
    for m in c.inbox.iter_mut().filter(|m| m.cat == 6 && matches!(m.action, Action::Report { pid } if pid == p)) {
        (keine, m.read) = (false, true);
        draw_rectangle(x, y - 20.0, w, 1.0, Theme::linie());
        let wann = crate::date::long(m.season, m.day);
        ui.text_right(&wann, x + w, y + 4.0, 13.0, Theme::gedaempft());
        ui.text_semi(&ui.fit(&m.title, 17.0, w - ui.measure(&wann, 13.0) - 16.0), x, y + 4.0, 17.0, Theme::text());
        ui.text(&ui.fit(&match m.herkunft_text() { Some(h) => crate::tf!("dna.woher", m.from, h), None => m.from.clone() }, 13.0, w), x, y + 24.0, 13.0, Theme::text2());
        y = ui.paragraph(&m.body, x, y + 48.0, 15.0, w, Theme::text()) + 30.0;
    }
    if keine && !kennt { ui.paragraph(t("dna.berichte.leer"), x, y, 15.0, w, Theme::text2()); y += 30.0; }
    bereich_ende(r, s, y);
}
