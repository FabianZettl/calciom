//! Tactic styles and tactic fit (Fabian 29.11.): the style list with intensity, complexity, the staff's view and a
//! thumbs up when the squad carries it; mentality in seven steps; the formations with and without the ball; roles per
//! slot with and without the ball, with the player's stars, and the list of who fits a slot best.
use super::*;
use crate::taktik9::{self, FREI, IDEEN};

/// A drawn thumbs up (the fonts have no emoji): fist and raised thumb.
fn daumen(x: f32, y: f32, col: Color) {
    rrect(x, y + 6.0, 14.0, 12.0, 3.0, col);
    rrect(x + 1.0, y - 2.0, 5.0, 11.0, 2.5, col);
}

/// The name of a role: a game playing style ("stil:<n>", the game's own names) or one without the ball.
fn rollen_name(id: &str) -> String {
    match id.strip_prefix("stil:") { // roh
        Some(n) => tx_liste("spp.stil").get(n.parse::<usize>().unwrap_or(0)).copied().unwrap_or("?").to_string(),
        None => crate::inhalt::t(&format!("ui.eignung.ohne.{id}")).to_string(),
    }
}

fn stufe_wort(n: u8) -> &'static str { crate::inhalt::t(&format!("ui.stil.stufe.{}", n.clamp(1, 3))) }

/// Tab "Style": the list on the left, the chosen style, mentality and formations on the right.
pub(super) fn stil_seite(ui: &mut Ui, c: &mut Career) {
    let t = crate::inhalt::t;
    if !c.t9.aktiv { c.t9 = taktik9::Taktik9::aus_tactic(&c.tactic); c.taktik9_anwenden(); }
    let h = hoehe() - seite_oben() - 16.0;
    let l = Rect::new(x0() + 4.0, seite_oben(), cbreite() * 0.42, h);
    ui.card_titled(l, t("ui.stil.titel"), Theme::akzent());
    let zh = ((l.h - 70.0) / IDEEN.len() as f32).min(54.0);
    for (i, k) in IDEEN.iter().enumerate() {
        let r = Rect::new(l.x + 8.0, l.y + 60.0 + i as f32 * zh, l.w - 16.0, zh - 4.0);
        let gewaehlt = c.t9.idee as usize == i;
        rrect(r.x, r.y, r.w, r.h, 6.0, if gewaehlt { alpha(Theme::akzent(), 0.25) } else if ui.hover(r) { Theme::ueberlagerung() } else { Theme::erhoehung() });
        let name = t(&format!("ui.t9.idee.{k}"));
        let name = if gewaehlt && c.t9.angepasst { crate::tf!("ui.t9.angepasst", name) } else { name.to_string() };
        ui.text_semi(&ui.fit(&name, 15.0, r.w - 60.0), r.x + 10.0, r.y + 19.0, 15.0, Theme::text());
        // what the style stands for, in one or two short sentences (Fabian 29.11.: instead of the tags)
        ui.text_passend(t(&format!("ui.stil.{k}.text")), r.x + 10.0, r.y + 34.0, 11.5, r.w - 60.0, 2, Theme::gedaempft());
        if i != FREI && c.stil_luecken(i).map_or(false, |l| l.is_empty()) { daumen(r.x + r.w - 30.0, r.y + r.h / 2.0 - 10.0, Theme::gut()); }
        if ui.hit(r) && !gewaehlt { c.stil_waehlen(i); }
    }
    // right: the chosen style
    let rr = Rect::new(l.x + l.w + 12.0, seite_oben(), cbreite() - l.w - 12.0, h);
    let i = (c.t9.idee as usize).min(FREI);
    ui.card_titled(rr, t(&format!("ui.t9.idee.{}", IDEEN[i])), Theme::gold());
    let (x, w) = (rr.x + 16.0, rr.w - 32.0);
    let mut y = rr.y + 66.0;
    if i == FREI {
        y = ui.paragraph(t("ui.stil.frei_text"), x, y, 15.0, w, Theme::text2()) + 14.0;
    } else {
        // the staff's view: two strengths, two risks, in football words
        ui.text_semi(&crate::tf!("ui.stil.stab", c.co_name), x, y, 14.0, Theme::akzent());
        y += 22.0;
        for (vorz, farbe, art) in [("+", Theme::gut(), "plus"), ("−", Theme::problem(), "minus")] { // roh
            for n in 1..=2 {
                ui.text_semi(vorz, x, y + 2.0, 16.0, farbe);
                y = ui.paragraph(t(&format!("ui.stil.{}.{art}.{n}", IDEEN[i])), x + 18.0, y, 14.0, w - 18.0, Theme::text()) + 6.0;
            }
        }
        let luecken = c.stil_luecken(i);
        let fehlt: Vec<&str> = luecken.iter().flatten().map(|k| t(k)).collect();
        y += 8.0;
        if luecken.is_none() { y = ui.paragraph(t("ui.stil.passt_unbekannt"), x, y, 14.0, w, Theme::gedaempft()) + 16.0; }
        else if fehlt.is_empty() { daumen(x, y - 14.0, Theme::gut()); ui.text(t("ui.stil.passt"), x + 22.0, y, 14.0, Theme::gut()); y += 34.0; }
        else { y = ui.paragraph(&crate::tf!("ui.stil.passt_nicht", fehlt.join(", ")), x, y, 14.0, w, Theme::achtung()) + 16.0; }
    }
    // mentality: the style sets the default, changeable
    ui.text_semi(t("ui.live.mentalitaet"), x, y + 4.0, 14.0, Theme::text2());
    ui.text_right(t(&format!("ui.t9.ment.{}", c.t9.mentalitaet.clamp(1, 7))), x + w, y + 4.0, 14.0, Theme::akzent());
    if let Some(m) = ui.slider(Rect::new(x, y + 12.0, w, 14.0), c.t9.mentalitaet.clamp(1, 7) as i32, 1, 7) { c.t9.mentalitaet = m as u8; c.t9.angepasst = true; c.taktik9_anwenden(); }
    y += 44.0;
    // transitions (Fabian 29.11.): after losing the ball counter-press or regroup (the gegenpressing switch, into FL27
    // through the defensive style); after winning it as the sliders say, counter at once or hold shape (attack style)
    let hw = (w - 12.0) / 2.0;
    ui.text_semi(t("ui.umschalten.verlust"), x, y + 4.0, 13.0, Theme::text2());
    ui.text_semi(t("ui.umschalten.gewinn"), x + hw + 12.0, y + 4.0, 13.0, Theme::text2());
    if let Some(j) = ui.segment(Rect::new(x, y + 12.0, hw, 28.0), &[t("ui.umschalten.auto"), t("ui.t9.s.gegenpressing"), t("ui.umschalten.ordnen")], if c.t9.schalter[0] { 1 } else if c.t9.ordnen { 2 } else { 0 }) { c.t9.schalter[0] = j == 1; c.t9.ordnen = j == 2; c.t9.angepasst = true; c.taktik9_anwenden(); }
    if let Some(j) = ui.segment(Rect::new(x + hw + 12.0, y + 12.0, hw, 28.0), &[t("ui.umschalten.auto"), t("ui.umschalten.kontern"), t("ui.umschalten.ruhe")], c.t9.nach_gewinn.min(2) as usize) { c.t9.nach_gewinn = j as u8; c.t9.angepasst = true; c.taktik9_anwenden(); }
    y += 58.0;
    // formations with and without the ball: the style's three suggestions, below them the whole choice
    for (k, titel) in [t("ui.taktik.mit_ball"), t("ui.taktik.gegen_ball")].iter().enumerate() {
        let wert = if k == 0 { c.formation_ball } else { c.formation_gegen };
        ui.text_semi(titel, x, y + 4.0, 14.0, Theme::text2());
        let vor = taktik9::stil_formationen(i, if k == 0 { "ip" } else { "oop" }); // roh
        let mut neu: Option<Option<usize>> = None;
        if !vor.is_empty() {
            ui.text(t("ui.stil.vorschlag"), x + 150.0, y + 4.0, 12.0, Theme::gedaempft());
            let namen: Vec<&str> = vor.iter().map(|&f| FORMATIONS[f]).collect();
            let sel = wert.and_then(|f| vor.iter().position(|&v| v == f)).unwrap_or(usize::MAX);
            if let Some(j) = ui.segment(Rect::new(x, y + 12.0, w, 28.0), &namen, sel) { neu = Some(Some(vor[j])); }
            y += 34.0;
        }
        let mut alle: Vec<&str> = vec![t("ui.taktik.wie_grund")];
        alle.extend(FORMATIONS.iter().copied());
        if let Some(j) = ui.segment(Rect::new(x, y + 12.0, w, 26.0), &alle, wert.map_or(0, |f| f + 1)) { neu = Some(if j == 0 { None } else { Some(j - 1) }); }
        if let Some(f) = neu { if k == 0 { c.formation_ball = f; c.frei_ball.clear(); } else { c.formation_gegen = f; c.frei_gegen.clear(); } }
        y += 62.0;
    }
    // rest defence: who stays behind the ball when we attack (formation with the ball, attacking full-backs go)
    let hinten = c.absicherung_mit_ball();
    let soll = crate::regeln::f("spielideen", "wirkung.absicherung_soll") as usize;
    ui.text(&crate::tf!("ui.absicherung.zeile", hinten), x, y + 4.0, 14.0, if hinten >= soll { Theme::gut() } else if hinten + 1 >= soll { Theme::achtung() } else { Theme::problem() });
    y += 26.0;
    // familiarity: how well the team knows the plan and how fast it learns this one
    let fam = c.club().fam;
    let lernt = if i == FREI { t("ui.stil.stufe.2") } else { stufe_wort(taktik9::stil_zahl(i, "komplex")) };
    ui.text(&crate::tf!("ui.stil.vertraut", format!("{fam:.0}"), lernt), x, y + 4.0, 14.0, Theme::text());
    ui.bar(x, y + 12.0, w, 6.0, fam / 100.0, Theme::akzent());
    ui.paragraph(t("ui.stil.hinweis"), x, (y + 34.0).max(rr.y + rr.h - 60.0), 12.0, w, Theme::gedaempft());
}

/// Tab "Tactic fit": per slot the role with and without the ball and the player's stars; a slot picked on the left
/// lists the squad by how well each player fits it, a click puts him there.
pub(super) fn eignung_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    let h = hoehe() - seite_oben() - 16.0;
    let l = Rect::new(x0() + 4.0, seite_oben(), cbreite() * 0.6, h);
    ui.card_titled(l, t("ui.eignung.titel"), Theme::akzent());
    let xi = c.current_xi();
    let (sp_rolle_ip, sp_rolle_oop, sp_eig) = (l.x + 230.0, l.x + 230.0 + (l.w - 330.0) / 2.0, l.x + l.w - 90.0);
    for (k, kopf) in [(sp_rolle_ip, t("ui.eignung.mit_ball")), (sp_rolle_oop, t("ui.eignung.gegen_ball")), (sp_eig, t("ui.eignung.spalte"))] { ui.text_semi(kopf, k, l.y + 62.0, 13.0, Theme::gedaempft()); }
    let zh = ((l.h - 90.0) / 11.0).min(50.0);
    let rw = (l.w - 330.0) / 2.0 - 10.0;
    v.rollen_platz = v.rollen_platz.min(10);
    // the role fields (two per slot) and "Selection info"; the open list lies over the page and takes the click first
    let rr = Rect::new(l.x + l.w + 12.0, seite_oben(), cbreite() - l.w - 12.0, h);
    let mut felder: Vec<Auswahl> = vec![];
    let mut ids: Vec<Vec<String>> = vec![];
    for (k, (slot, p, _)) in xi.iter().enumerate().take(11) {
        for (spalte, ohne) in [(sp_rolle_ip, false), (sp_rolle_oop, true)] {
            let moeglich: Vec<String> = if ohne { taktik9::rollen_ohne_ball(slot).into_iter().map(str::to_string).collect() } else { taktik9::spielstile(slot).into_iter().map(|n| format!("stil:{n}")).collect() }; // roh
            let akt = c.rolle_platz(k, ohne).unwrap_or_default();
            let items = moeglich.iter().map(|r| format!("{} · {:.1}/5", rollen_name(r), taktik9::rollen_sterne(&c.world.players[*p], slot, r))).collect();
            felder.push(Auswahl { r: Rect::new(spalte, l.y + 76.0 + k as f32 * zh + 3.0, rw - 72.0, zh - 10.0), titel: String::new(), items, sel: moeglich.iter().position(|x| *x == akt).unwrap_or(usize::MAX) });
            ids.push(moeglich);
        }
    }
    felder.push(Auswahl { r: Rect::new(rr.x + 14.0, rr.y + 116.0, rr.w - 28.0, 40.0), titel: t("ui.eignung.info").into(), items: (0..5).map(|n| t(&format!("ui.eignung.info.{n}")).to_string()).collect(), sel: v.rollen_info });
    if let Some((f, i)) = auswahl_vorher(ui, v, &felder) {
        match ids.get(f).map(|x| x[i].clone()) {
            None => { v.rollen_info = i; v.scrolls.clear(); }
            Some(id) => match id.strip_prefix("stil:") { // roh
                // with the ball: the player's playing style, into Player.bin with the next write
                Some(n) => c.world.players[xi[f / 2].1].style = n.parse().unwrap_or(0),
                None => { c.std.rollen_ohne.retain(|x| x.0 != f / 2); c.std.rollen_ohne.push((f / 2, id)); }
            },
        }
    }
    for (k, (slot, p, _)) in xi.iter().enumerate().take(11) {
        let y = l.y + 76.0 + k as f32 * zh;
        let zeile = Rect::new(l.x + 8.0, y, l.w - 16.0, zh - 4.0);
        rrect(zeile.x, zeile.y, zeile.w, zeile.h, 6.0, if v.rollen_platz == k { alpha(Theme::akzent(), 0.22) } else { Theme::erhoehung() });
        let name = c.world.players[*p].name.clone();
        ui.pos_tag(l.x + 16.0, y + zh / 2.0 - 2.0, pos_de(slot));
        ui.text(&ui.fit(&name, 15.0, 150.0), l.x + 64.0, y + zh / 2.0 + 3.0, 15.0, Theme::text());
        let mut summe = 0.0;
        for (spalte, ohne) in [(sp_rolle_ip, false), (sp_rolle_oop, true)] {
            let akt = c.rolle_platz(k, ohne).unwrap_or_default();
            let st = taktik9::rollen_sterne(&c.world.players[*p], slot, &akt);
            summe += st;
            ui.sterne(spalte + rw - 64.0, y + zh / 2.0 - 2.0, st, 5.0);
        }
        // tactic fit: the mean of both roles' stars on this slot
        ui.sterne(sp_eig, y + zh / 2.0, summe / 2.0, 6.0);
        if ui.hit(Rect::new(zeile.x, zeile.y, sp_rolle_ip - zeile.x - 4.0, zeile.h)) { v.rollen_platz = k; }
    }
    // right: who fits the picked slot (the choice above switches the list)
    ui.card_titled(rr, t("ui.eignung.liste"), Theme::gold());
    let k = v.rollen_platz;
    let Some((slot, _, _)) = xi.get(k).cloned() else { auswahl_zeichnen(ui, v, &felder); return };
    let n = xi.len().min(11);
    let neu = if ui.button(Rect::new(rr.x + 14.0, rr.y + 50.0, 30.0, 30.0), "<", false) { Some((k + n - 1) % n) } else if ui.button(Rect::new(rr.x + rr.w - 44.0, rr.y + 50.0, 30.0, 30.0), ">", false) { Some((k + 1) % n) } else { None }; // roh
    let (ip, oop) = (c.rolle_platz(k, false).unwrap_or_default(), c.rolle_platz(k, true).unwrap_or_default());
    let kopf = format!("{} · {} / {}", pos_de(&slot), rollen_name(&ip), rollen_name(&oop));
    ui.text_center(&ui.fit(&kopf, 14.0, rr.w - 110.0), rr.x + rr.w / 2.0, rr.y + 70.0, 14.0, Theme::akzent());
    if let Some(j) = neu { v.rollen_platz = j; }
    // the player's own instruction in this slot (held position, gets forward, stays back, presses)
    let wer = c.world.players[xi[k].1].id;
    let anw = c.std.anweisungen.iter().find(|x| x.0 == wer).map(|x| x.1).unwrap_or(0);
    if let Some(i) = ui.segment(Rect::new(rr.x + 14.0, rr.y + 84.0, rr.w - 28.0, 26.0), &crate::taktik::anweisungen_t(), anw as usize) { c.std.anweisungen.retain(|x| x.0 != wer); c.std.anweisungen.push((wer, i as u8)); }
    let mut liste: Vec<(usize, f32)> = c.squad().into_iter().map(|p| { let pl = &c.world.players[p]; (p, (taktik9::rollen_sterne(pl, &slot, &ip) + taktik9::rollen_sterne(pl, &slot, &oop)) / 2.0) }).collect();
    // the dropdown decides the figure shown and the order
    let info = v.rollen_info;
    let wert = |c: &Career, p: usize, st: f32| { let pl = &c.world.players[p]; match info { 1 => pl.ovr, 2 => pl.fit, 3 => form5(pl).unwrap_or(0.0), 4 => pl.morale, _ => st } };
    liste.sort_by(|a, b| wert(c, b.0, b.1).partial_cmp(&wert(c, a.0, a.1)).unwrap().then(c.world.players[b.0].ovr.partial_cmp(&c.world.players[a.0].ovr).unwrap()));
    let im_platz = xi[k].1;
    let zh = 34.0;
    let platz = ((rr.h - 238.0) / zh) as usize;
    let start = scroll_schritt(ui, v, Rect::new(rr.x, rr.y + 164.0, rr.w, platz as f32 * zh), liste.len(), platz, zh);
    for (z, &(p, st)) in liste.iter().skip(start).take(platz).enumerate() {
        let y = rr.y + 164.0 + z as f32 * zh;
        let r = Rect::new(rr.x + 8.0, y, rr.w - 16.0, zh - 4.0);
        let pl = &c.world.players[p];
        rrect(r.x, r.y, r.w, r.h, 5.0, if p == im_platz { alpha(Theme::akzent(), 0.22) } else if ui.hover(r) { Theme::ueberlagerung() } else { Theme::erhoehung() });
        ui.text(pos_de(&pl.pos), r.x + 8.0, y + 20.0, 12.0, Theme::teil(&pl.pos));
        ui.text(&ui.fit(&pl.name, 14.0, r.w - 170.0), r.x + 48.0, y + 20.0, 14.0, if c.world.verfuegbar(p) { Theme::text() } else { Theme::problem() });
        super::kader::sperr_karte(ui, c, p, Rect::new(r.x + 34.0, y + 9.0, 9.0, 13.0));
        match info {
            0 => ui.sterne(r.x + r.w - 76.0, y + 15.0, st, 6.0),
            4 => ui.smiley(r.x + r.w - 20.0, y + 15.0, 8.0, pl.morale),
            3 => ui.text_right(&form5(pl).map(|f| format!("{f:.1}")).unwrap_or("–".into()), r.x + r.w - 10.0, y + 20.0, 14.0, Theme::text()),
            _ => ui.text_right(&format!("{:.0}{}", wert(c, p, st), if info == 2 { "%" } else { "" }), r.x + r.w - 10.0, y + 20.0, 14.0, Theme::text()), // roh
        }
        if ui.hit(r) && p != im_platz && c.world.verfuegbar(p) {
            let mut cur: Vec<usize> = xi.iter().map(|x| x.1).collect();
            if let Some(j) = cur.iter().position(|&x| x == p) { cur.swap(j, k); } else { cur[k] = p; }
            c.xi = cur;
            c.co_lineup = false;
        }
    }
    ui.paragraph(t("ui.eignung.hinweis"), rr.x + 14.0, rr.y + rr.h - 40.0, 12.0, rr.w - 28.0, Theme::gedaempft());
    auswahl_zeichnen(ui, v, &felder);
}
