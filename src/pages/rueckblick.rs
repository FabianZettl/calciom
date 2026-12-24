use super::*;
use crate::saisonrueckblick::{satz, Kapitel, Karte};

/// Club › History › Season review: the season as a documentary in chapters (saisonrueckblick.rs), with back and next;
/// older seasons through the stepper on the right.
pub(super) fn rueckblick_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    thread_local! { static ZURUECK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
    let ganz = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    let n = c.rueckblick.saisons.len();
    if n == 0 { ui.card(ganz); ui.empty(ganz, t("ui.rb.leer")); return; }
    let zurueck = ZURUECK.with(|z| z.get()).min(n - 1);
    let r = c.rueckblick.saisons[n - 1 - zurueck].clone();
    let label = date::season_label(r.season);
    if n > 1 {
        if let Some(d) = stufe(ui, Rect::new(ganz.x + ganz.w - 200.0, ganz.y - 42.0, 200.0, 30.0), &label, zurueck + 1 < n, zurueck > 0) {
            ZURUECK.with(|z| z.set((zurueck as i32 - d) as usize));
            v.tab = 0;
            return;
        }
    }
    let namen: Vec<&str> = r.kapitel.iter().map(|k| t(&format!("ui.rb.k.{}", k.id))).collect();
    tabs(ui, v, &namen);
    let Some(k) = r.kapitel.get(v.tab) else { v.tab = 0; return };
    // the head: crest, chapter, the story
    let hr = Rect::new(ganz.x, ganz.y, ganz.w, 138.0);
    crate::ui::buehne(hr, Theme::verein());
    let auf = WHITE;
    let cl = &c.world.clubs[r.club];
    buehnen_wappen(ui, hr.x + 70.0, hr.y + hr.h / 2.0, 46.0, cl, Theme::verein());
    ui.text_semi(&crate::tf!("ui.rb.kapitel", v.tab + 1, r.kapitel.len(), label), hr.x + 140.0, hr.y + 28.0, 14.0, alpha(auf, 0.8));
    ui.title(namen[v.tab], hr.x + 140.0, hr.y + 66.0, 38.0, auf);
    ui.paragraph(&k.saetze.iter().map(satz).collect::<Vec<_>>().join(" "), hr.x + 140.0, hr.y + 94.0, 17.0, hr.w - 164.0, auf);
    let mut y = hr.y + hr.h + 12.0;
    if !k.zahlen.is_empty() {
        let w = (ganz.w - 12.0 * (k.zahlen.len() - 1) as f32) / k.zahlen.len() as f32;
        for (i, (name, wert)) in k.zahlen.iter().enumerate() { kpi(ui, Rect::new(ganz.x + i as f32 * (w + 12.0), y, w, 76.0), t(name), &satz(wert), "", Theme::akzent()); }
        y += 88.0;
    }
    let fuss = ganz.y + ganz.h - 40.0;
    let rest = Rect::new(ganz.x, y, ganz.w, fuss - y - 10.0);
    if k.id == crate::id("elf") { elf_kapitel(ui, v, c, rest, r.season, k); } else { karten(ui, v, c, rest, &k.karten); }
    if v.tab > 0 && ui.button(Rect::new(ganz.x, fuss, 160.0, 38.0), t("ui.rb.zurueck"), false) { v.tab -= 1; v.scrolls.clear(); return; }
    let letztes = v.tab + 1 == r.kapitel.len();
    if ui.button_gold(Rect::new(ganz.x + ganz.w - 260.0, fuss, 260.0, 38.0), t(if letztes { "ui.rb.ende" } else { "ui.rb.weiter" })) {
        if letztes { v.go(Page::Zentrale); } else { v.tab += 1; v.scrolls.clear(); }
    }
}
const ZEILE: f32 = 34.0;
/// The lists of a chapter, three beside each other; scrolls when they do not fit.
fn karten(ui: &mut Ui, v: &mut View, c: &Career, r: Rect, ks: &[Karte]) {
    let s = bereich(ui, v, r);
    let spalten = ks.len().clamp(1, 3);
    let hoch = |reihe: &[Karte]| 58.0 + ZEILE * reihe.iter().map(|k| k.zeilen.len()).max().unwrap_or(0) as f32;
    // room for the scroll bar only when there is one
    let leiste = if ks.chunks(spalten).map(|x| hoch(x) + 12.0).sum::<f32>() - 12.0 > r.h { 14.0 } else { 0.0 };
    let w = (r.w - leiste - 12.0 * (spalten - 1) as f32) / spalten as f32;
    let mut y = r.y - s;
    for reihe in ks.chunks(spalten) {
        let h = hoch(reihe);
        for (i, k) in reihe.iter().enumerate() { karte(ui, v, c, Rect::new(r.x + i as f32 * (w + 12.0), y, w, h), r, k); }
        y += h + 12.0;
    }
    bereich_ende(r, s, y - 12.0);
}
fn karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect, sicht: Rect, k: &Karte) {
    ui.card_titled(r, crate::inhalt::t(&k.titel), Theme::akzent());
    for (j, z) in k.zeilen.iter().enumerate() {
        let y = r.y + 66.0 + j as f32 * ZEILE;
        let mut x = r.x + 14.0;
        if let Some(pl) = z.p.and_then(|p| c.world.players.get(p)) { ui.player_photo(x + 12.0, y - 5.0, 12.0, pl.id, &pl.name); x += 34.0; }
        else if let Some((i, cl)) = z.club.and_then(|i| c.world.clubs.get(i).map(|cl| (i, cl))) { ui.club_crest(x + 12.0, y - 5.0, 11.0, cl.id, club_color(c, i).0, &cl.short); x += 34.0; }
        let wert = ui.fit(&satz(&z.wert), 15.0, r.w * 0.5);
        let eigen = z.club == Some(c.own);
        ui.text_right(&wert, r.x + r.w - 14.0, y, 15.0, if eigen { Theme::gold_text() } else { Theme::text() });
        ui.text(&ui.fit(&satz(&z.text), 15.0, r.x + r.w - 26.0 - ui.measure(&wert, 15.0) - x), x, y, 15.0, Theme::text2());
        draw_rectangle(r.x + 14.0, y + 11.0, r.w - 28.0, 1.0, Theme::linie());
        if let Some(p) = z.p { if sicht.contains(ui.mouse) && ui.hit(Rect::new(r.x + 6.0, y - 22.0, r.w - 12.0, ZEILE)) { v.modal = Modal::Player(p); } }
    }
}
/// The teams of the season: the competitions on the left (ours first), the chosen eleven on the pitch, its list.
fn elf_kapitel(ui: &mut Ui, v: &mut View, c: &Career, r: Rect, season: u32, k: &Kapitel) {
    thread_local! { static WAHL: std::cell::Cell<(u32, usize)> = const { std::cell::Cell::new((0, 0)) }; }
    let liga = |l: usize| c.world.leagues.get(l);
    let mut elfen: Vec<&crate::saisonrueckblick::SaisonElf> = c.rueckblick.elfen.iter().filter(|e| e.season == season && !e.spieler.is_empty()).collect();
    // ours in it, then the cups, then the leagues by level
    elfen.sort_by(|a, b| {
        let rang = |e: &crate::saisonrueckblick::SaisonElf| (!e.dabei, !e.spieler.iter().any(|x| x.1 == c.own), !e.wo.0);
        let st = |e: &crate::saisonrueckblick::SaisonElf| if e.wo.0 { 0.0 } else { liga(e.wo.1).map_or(0.0, |l| l.level) };
        rang(a).cmp(&rang(b)).then(st(b).total_cmp(&st(a))).then(a.wettbewerb.cmp(&b.wettbewerb))
    });
    if elfen.is_empty() { karten(ui, v, c, r, &k.karten); return; }
    let wahl = WAHL.with(|w| w.get());
    let wahl = if wahl.0 == season { wahl.1.min(elfen.len() - 1) } else { 0 };
    let lw = r.w * 0.24;
    let lr = Rect::new(r.x, r.y, lw, r.h);
    ui.card_titled(lr, crate::inhalt::t("zentrale.wettbewerbe"), Theme::akzent());
    let platz = ((lr.h - 52.0) / ZEILE).max(1.0) as usize;
    let start = scroll_rows(ui, v, innen(lr), elfen.len(), platz);
    for (j, (i, e)) in elfen.iter().enumerate().skip(start).take(platz).enumerate() {
        let z = Rect::new(lr.x + 8.0, lr.y + 46.0 + j as f32 * ZEILE, lr.w - 24.0, ZEILE - 4.0);
        if i == wahl { rrect(z.x, z.y, z.w, z.h, 6.0, alpha(Theme::akzent(), 0.16)); } else if ui.hover(z) { rrect(z.x, z.y, z.w, z.h, 6.0, Theme::erhoehung()); }
        ui.text(&ui.fit(&crate::world::liga_anzeige(&e.wettbewerb), 15.0, z.w - 16.0), z.x + 8.0, z.y + 20.0, 15.0, if e.spieler.iter().any(|x| x.1 == c.own) { Theme::gold_text() } else { Theme::text() });
        if ui.hit(z) { WAHL.with(|w| w.set((season, i))); }
    }
    let e = elfen[wahl];
    let pr = Rect::new(r.x + lw + 12.0, r.y, r.w * 0.44, r.h);
    let elf = e.spieler.iter().filter(|x| x.0 < c.world.players.len()).map(|x| (x.0, x.2, Some(x.1))).collect();
    b_eins(ui, c, pr, &B::Elf(elf));
    let tr = Rect::new(pr.x + pr.w + 12.0, r.y, r.x + r.w - pr.x - pr.w - 12.0, r.h);
    ui.card_titled(tr, &ui.fit(&crate::world::liga_anzeige(&e.wettbewerb), 18.0, tr.w - 30.0), Theme::gold());
    let zh = ((tr.h - 50.0) / 11.0).min(ZEILE);
    for (j, &(p, club, note, spiele)) in e.spieler.iter().enumerate() {
        let (Some(pl), Some(cl)) = (c.world.players.get(p), c.world.clubs.get(club)) else { continue };
        let y = tr.y + 46.0 + (j as f32 + 0.65) * zh;
        ui.club_crest(tr.x + 24.0, y - 5.0, 9.0, cl.id, club_color(c, club).0, &cl.short);
        ui.player_photo(tr.x + 50.0, y - 5.0, (zh * 0.42).min(13.0), pl.id, &pl.name);
        ui.text(&ui.fit(&pl.name, 14.0, tr.w - 212.0), tr.x + 74.0, y, 14.0, if club == c.own { Theme::gold_text() } else { Theme::text() });
        ui.text_right(&crate::tf!("ui.rb.spiele", spiele), tr.x + tr.w - 60.0, y, 13.0, Theme::text2());
        ui.text_right(&dez2(note), tr.x + tr.w - 14.0, y, 14.0, Theme::text());
        if ui.hit(Rect::new(tr.x + 6.0, y - zh * 0.65, tr.w - 12.0, zh)) { v.modal = Modal::Player(p); }
    }
}
