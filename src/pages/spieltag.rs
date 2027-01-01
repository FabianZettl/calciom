use super::*;

/// Win, draw and loss chance of the home side as the simulation sees them, and both elevens' strengths behind it.
fn chancen(c: &Career, h: usize, a: usize) -> ((f32, f32, f32), f32, f32) {
    let opp = if h == c.own { a } else { h };
    let oxi = c.gegner_elf_heute(opp);
    let ostr = oxi.iter().map(|x| x.2).sum::<f32>() / oxi.len().max(1) as f32 - c.world.duo_elf(opp, &oxi);
    let stil = |k: usize| if k == c.own { c.tactic.style() } else { c.world.clubs[k].style };
    let (wir, die) = (crate::spieltiefe::elf(&c.current_xi()), crate::spieltiefe::elf(&oxi));
    let (sh, sa, elf) = if h == c.own { (c.team_strength(), ostr, [&wir, &die]) } else { (ostr, c.team_strength(), [&die, &wir]) };
    let (lh, la) = World::rates(sh, sa, stil(h), stil(a));
    let ti = c.world.tiefe_faktor([h, a], elf, false);
    (World::win_probs(lh * ti[0], la * ti[1]), sh, sa)
}
/// The three abilities that count most on his position (wertung.toml, without a type's own weights).
fn kernwerte(pos: &str) -> [usize; 3] {
    let typ = crate::wertung::typen_liste().iter().position(|t| t.neutral).unwrap_or(0) as u8;
    let g = crate::wertung::gewichte_cm(pos, typ);
    let mut v: Vec<usize> = (0..25).collect();
    v.sort_by(|a, b| g[*b].total_cmp(&g[*a]));
    [v[0], v[1], v[2]]
}
/// The key players of an eleven, the best as shown (overall and goals) first: what we do not know of them stays hidden.
/// In front the player to watch (`im_blick`).
fn schluesselspieler(c: &Career, club: usize) -> Vec<usize> {
    let elf = if club == c.own { c.current_xi() } else { c.gegner_elf_heute(club) };
    let mut v: Vec<(f32, usize)> = elf.iter().map(|x| (c.staerke_schluessel(x.1) as f32 / 2.0 + c.world.players[x.1].goals as f32 * 0.6, x.1)).collect();
    v.sort_by(|x, y| y.0.total_cmp(&x.0));
    im_blick(v.into_iter().take(3).map(|x| x.1).collect(), |p| c.staerke_schluessel(p) as f32 / 2.0, |p| c.world.players[p].pos == "GK", |p| in_3d(c, p, club as i32)) // roh
}
/// The best stays in front unless he is a keeper or has no 3D face and another of them, no more than 3 weaker, is an outfield
/// player: one with a 3D face rather than one without, who replaces a keeper only.
fn im_blick(mut v: Vec<usize>, staerke: impl Fn(usize) -> f32, tw: impl Fn(usize) -> bool, d3: impl Fn(usize) -> bool) -> Vec<usize> {
    if v.is_empty() { return v; }
    let erster = v[0];
    if !tw(erster) && d3(erster) { return v; }
    let nah = |i: &usize| !tw(v[*i]) && staerke(v[*i]) >= staerke(erster) - 3.0;
    let wahl = (1..v.len()).filter(&nah).find(|&i| d3(v[i])).or_else(|| (1..v.len()).find(|i| tw(erster) && nah(i)));
    if let Some(i) = wahl { v[..=i].rotate_right(1); }
    v
}
/// His season in short: goals and assists, a keeper's clean sheets and goals conceded in the league, but only when he played
/// every match of it (they are his club's), else nothing.
fn saison_kurz(c: &Career, p: usize, club: usize) -> String {
    let pl = &c.world.players[p];
    let (spiele, tore, vorlagen) = pl.saison_zahlen();
    if pl.pos != "GK" { return tore_vorlagen(tore, vorlagen); } // roh
    let l = c.world.clubs[club].league;
    let Some(z) = c.world.table(l).into_iter().find(|x| x.club == club).filter(|x| x.p > 0 && x.p == spiele as u32) else { return String::new() };
    let null = c.world.leagues[l].fixtures.iter().filter(|f| f.hg >= 0 && ((f.h == club && f.ag == 0) || (f.a == club && f.hg == 0))).count();
    format!("{} · {}", anzahl("ui.duell.zu_null", null), anzahl("ui.duell.gegentore", z.ga)) // roh
}
/// The least height of the pre-match page; a lower window scrolls it.
const VORLAUF_H: f32 = 684.0;

/// How far a figure whose picture is `gr` wide and starts at `x` moves so that he stays within `von` to `bis` with his hands and
/// elbows (`weit`, figur::weit); too wide for it he stands in the middle.
fn schub(weit: (f32, f32), x: f32, gr: f32, von: f32, bis: f32) -> f32 {
    let (links, rechts) = (von - x - weit.0 * gr, bis - x - weit.1 * gr);
    if links > rechts { (links + rechts) / 2.0 } else { 0.0f32.clamp(links, rechts) }
}
/// The picture (figur_bis) of a player at the kick-off in `b`.
pub(super) fn anpfiff_mass(b: f32, platz: f32) -> (Vec2, f32) { figur_bis((platz / 0.62).min(b / 0.7 * 936.0 / 860.0), platz) }
/// The first page on the way to a match (Fabian 31.12.): per side the player to watch in 3D and two more key players,
/// between them the chances, our record, two voices, the press conference and the matchday's other matches. Going on
/// reports the line-up; then come both line-ups with the talks (aufgebot.rs) and the kick-off.
fn vorlauf_seite(ui: &mut Ui, v: &mut View, c: &mut Career, mv: &mut MatchView, body: Rect) {
    let t = crate::inhalt::t;
    let (h, a) = (mv.res.h, mv.res.a);
    let opp = if h == c.own { a } else { h };
    let r = Rect::new(body.x, body.y, body.w, body.h - 56.0);
    let ganz = r.h >= VORLAUF_H;
    let hoch = r.h.max(VORLAUF_H);
    let s = bereich(ui, v, r);
    let oben = r.y - s;
    let keys = [h, a].map(|x| schluesselspieler(c, x));
    let ((ph, px, pa), sh, sa) = chancen(c, h, a);
    if mv.duell.is_empty() { if let (Some(&p), Some(&q)) = (keys[0].first(), keys[1].first()) { mv.duell = c.duell_stimmen(h, a, sh, sa, p, q); } }

    // the two sides
    let sw = r.w * 0.25;
    let tab = c.world.table(c.league());
    let buehne_r = |k: usize| Rect::new(if k == 0 { r.x } else { r.x + r.w - sw } + 10.0, oben + 94.0, sw - 20.0, hoch - 94.0 - 220.0);
    // his picture: above the strip with his name, his arms within the stage; from head to chest, further down in a high one
    let fuss = 62.0;
    let mass = neben_mass(buehne_r(0).w, buehne_r(0).h - fuss - 6.0);
    let wer: Vec<(usize, i32, f32)> = keys.iter().zip([h, a]).filter_map(|(k, club)| Some((*k.first()?, club as i32, -14.0))).collect();
    let bilder = if wer.len() == 2 { figuren_einzeln(ui, c, &wer, mass) } else { vec![None, None] };
    for (k, club) in [h, a].into_iter().enumerate() {
        let kr = Rect::new(if k == 0 { r.x } else { r.x + r.w - sw }, oben, sw, hoch);
        let farbe = club_color(c, club).0;
        ui.card_titled(kr, &c.world.clubs[club].name.clone(), farbe);
        let form = tab.iter().find(|x| x.club == club).map(|x| x.form.clone()).unwrap_or_default();
        let fb = form.len() as f32 * 26.0;
        form_squares(ui, kr.x + kr.w - 14.0 - fb, kr.y + 46.0, &form);
        ui.text(&ui.fit(&crate::tf!("ui.duell.trainer", crate::preise::trainer_name(c, club)), 15.0, kr.w - 38.0 - fb), kr.x + 14.0, kr.y + 60.0, 15.0, Theme::text());
        let elf = if club == c.own { c.elf_anzeige() } else { crate::wertung::elf(&c.world, &c.gegner_elf_heute(club)) };
        ui.text(&crate::tf!("ui.vorlauf.staerke_platz", format!("{elf:.0}"), c.world.platz_gespielt(club).map_or_else(|| "–".into(), |p| p.to_string())), kr.x + 14.0, kr.y + 82.0, 14.0, Theme::text2());
        let Some((&p, rest)) = keys[k].split_first() else { continue };
        let b = buehne_r(k);
        beobachtet(ui, v, c, p, club, b, r, fuss, bilder[k].as_ref(), mass.0);
        // the three abilities his position asks for
        let pl = c.world.players[p].clone();
        let mut y = b.y + b.h + 24.0;
        if pl.attrs.len() == 25 {
            let kennt = bekannte_werte(c, p);
            for i in kernwerte(&pl.pos) {
                let (text, wert) = einzelwert(c, p, &kennt, i);
                ui.text(&ui.fit(crate::pesdb::attr_de_t()[i], 15.0, kr.w * 0.46), kr.x + 14.0, y, 15.0, Theme::text());
                if wert.is_nan() { ui.text_right(&text, kr.x + kr.w - 14.0, y, 15.0, Theme::gedaempft()); } else {
                    let bx = kr.x + kr.w * 0.5;
                    ui.bar(bx, y - 9.0, kr.w * 0.5 - 60.0, 8.0, wert / 99.0, if crate::ui::wert_stufe(wert) == 0 { Theme::text2() } else { Theme::wert(wert) });
                    ui.wert_rechts(wert, kr.x + kr.w - 14.0, y, 15.0);
                }
                y += 26.0;
            }
        }
        // the other two key players as before
        let y = b.y + b.h + 112.0;
        ui.text_semi(t("ui.duell.schluessel"), kr.x + 14.0, y, 13.0, Theme::gedaempft());
        for (i, &p) in rest.iter().enumerate() {
            let y = y + 30.0 + i as f32 * 44.0;
            let pl = &c.world.players[p];
            ui.player_photo(kr.x + 32.0, y, 17.0, pl.id, &pl.name);
            let nm = ui.fit(&pl.name, 15.0, kr.w - 130.0);
            ui.text(&nm, kr.x + 58.0, y - 2.0, 15.0, Theme::text());
            ui.pos_tag(kr.x + 58.0, y + 12.0, pos_de(&pl.pos));
            ui.text(&saison_kurz(c, p, club), kr.x + 102.0, y + 16.0, 12.0, Theme::text2());
            staerke_schmal(ui, c, p, kr.x + kr.w - 30.0, y, 32.0);
            name_link(ui, v, p, &nm, kr.x + 58.0, y - 2.0, 15.0);
        }
    }

    let m = Rect::new(r.x + sw + 12.0, oben, r.w - 2.0 * sw - 24.0, hoch);
    let presse = c.press.is_some();
    // the questions want width: the duel shares the upper row with the other matches while they are open
    let breit = m.w > 620.0;
    let (dw, oh) = (if presse && breit { m.w * 0.56 - 6.0 } else { m.w }, 292.0);

    // the duel: chances, record, a voice from television and the other coach
    let d = Rect::new(m.x, m.y, dw, oh);
    ui.card_titled(d, t("ui.vorlauf.duell"), Theme::akzent());
    let (hn, an) = (c.world.clubs[h].short.clone(), c.world.clubs[a].short.clone());
    let bw = d.w - 28.0;
    let mut x = d.x + 14.0;
    for (i, (wert, text, farbe)) in [(ph, crate::tf!("ui.duell.sieg", hn), Theme::gut()), (px, t("ui.duell.remis").to_string(), Theme::achtung()), (pa, crate::tf!("ui.duell.sieg", an), Theme::problem())].into_iter().enumerate() {
        // our win is green, the opponent's red, whoever plays at home
        let farbe = if h == c.own || i == 1 { farbe } else if i == 0 { Theme::problem() } else { Theme::gut() };
        let sp = d.x + 14.0 + bw * (i as f32 + 0.5) / 3.0;
        ui.title_center(&format!("{:.0} %", wert * 100.0), sp, d.y + 72.0, 30.0, Theme::text());
        ui.text_center(&ui.fit(&text, 14.0, bw / 3.0 - 10.0), sp, d.y + 92.0, 14.0, Theme::text2());
        draw_rectangle(x, d.y + 102.0, bw * wert - if i < 2 { 3.0 } else { 0.0 }, 12.0, farbe);
        x += bw * wert;
    }
    let b = c.spiele.iter().filter(|x| x.gegner == opp).fold((0, 0, 0), |s, x| if x.tore > x.gegentore { (s.0 + 1, s.1, s.2) } else if x.tore == x.gegentore { (s.0, s.1 + 1, s.2) } else { (s.0, s.1, s.2 + 1) });
    let bilanz = crate::tf!("ui.vorlauf.bilanz", b.0, b.1, b.2);
    ui.text_center(&ui.fit(&bilanz, 14.0, bw), d.x + d.w / 2.0, d.y + 137.0, 14.0, Theme::text2());
    let trainer = crate::preise::trainer_name(c, opp);
    let wer = [t("ui.duell.tv").to_string(), crate::tf!("ui.duell.trainer", trainer.clone())];
    for (i, (wer, text)) in wer.iter().zip(&mv.duell).enumerate() {
        let y = d.y + 154.0 + i as f32 * 68.0;
        let (cx, cy) = (d.x + 36.0, y + 28.0);
        let foto = i == 1 && ui.trainer_id(&trainer).is_some_and(|id| ui.trainer_foto(crate::ui::FotoArt::Kreis(cx, cy, 22.0), id));
        if !foto { ui.avatar(cx, cy, 22.0, &if i == 0 { crate::id("reporter").to_string() } else { format!("coach {trainer}") }); } // roh
        ui.text_semi(&ui.fit(wer, 13.0, d.w - 86.0), d.x + 70.0, y + 14.0, 13.0, if i == 0 { Theme::akzent() } else { lesbar(club_color(c, opp).0, Theme::flaeche(), 4.5) });
        ui.text_passend(&crate::tf!("ui.duell.zitat", text.clone()), d.x + 70.0, y + 34.0, 14.0, d.w - 86.0, 2, Theme::text());
    }

    // below: the press conference, answered here or not at all, and what else is played on this matchday
    let unten = Rect::new(m.x, m.y + oh + 12.0, m.w, hoch - oh - 12.0);
    if presse && breit {
        andere_spiele(ui, v, c, Rect::new(d.x + d.w + 12.0, m.y, m.w - d.w - 12.0, oh));
        press_card(ui, v, c, unten);
    } else if presse {
        press_card(ui, v, c, Rect { h: (unten.h - 12.0) * 0.62, ..unten });
        andere_spiele(ui, v, c, Rect { y: unten.y + (unten.h - 12.0) * 0.62 + 12.0, h: (unten.h - 12.0) * 0.38, ..unten });
    } else {
        // what the last answer brought stays readable
        let kh = if c.me.wirkung_tag == c.abs() && !c.me.letzte_wirkung.is_empty() { 190.0 } else { 0.0 };
        if kh > 0.0 { press_card(ui, v, c, Rect { h: kh, ..unten }); }
        let o = if kh > 0.0 { kh + 12.0 } else { 0.0 };
        andere_spiele(ui, v, c, Rect { y: unten.y + o, h: unten.h - o, ..unten });
    }
    bereich_ende(r, s, oben + hoch - 8.0);

    // on: the line-up is reported and stands for this match
    let fuss = body.y + body.h - 44.0;
    if c.elf_gemeldet() {
        if ui.button_gold(Rect::new(body.x + body.w - 220.0, fuss, 220.0, 44.0), t("ui.wort.gross_weiter")) { mv.vorlauf = 1; }
        ui.text(&ui.fit(t("ui.weg.gesperrt"), 15.0, body.w - 240.0), body.x, fuss + 27.0, 15.0, Theme::text2());
        return;
    }
    if ui.button(Rect::new(body.x, fuss, 200.0, 44.0), t("ui.weg.zur_aufstellung"), false) { v.go(Page::Aufstellung); return; }
    let platz = body.w - 200.0 - 220.0 - 40.0;
    let aus = c.elf_ausfaelle();
    ui.text_semi(&ui.fit(t("ui.weg.melden"), 16.0, platz), body.x + 220.0, fuss + 17.0, 16.0, Theme::text());
    if aus.is_empty() { ui.text(&ui.fit(t("ui.weg.melden_hinweis"), 14.0, platz), body.x + 220.0, fuss + 37.0, 14.0, Theme::achtung()); } else {
        let name = |p: usize| c.world.players[p].kurz().to_string();
        let z: Vec<String> = aus.iter().map(|(p, grund, neu)| match neu { Some(n) => crate::tf!("ui.weg.ersatz", name(*p), grund, name(*n)), None => crate::tf!("ui.weg.fehlt", name(*p), grund) }).collect();
        // the warning stays in sight, beside the heading
        let tb = ui.measure_semi(t("ui.weg.melden"), 16.0) + 14.0;
        ui.text(&ui.fit(t("ui.weg.melden_hinweis"), 14.0, platz - tb), body.x + 220.0 + tb, fuss + 17.0, 14.0, Theme::achtung());
        ui.text(&ui.fit(&z.join("  "), 14.0, platz), body.x + 220.0, fuss + 37.0, 14.0, Theme::problem());
        if ui.info(Rect::new(body.x + 220.0, fuss, platz, 44.0)) { *ui.tooltip.borrow_mut() = Some(z.join("\n")); } // roh
    }
    // no key goes on from here: it cannot be taken back
    if ui.button_gold(Rect::new(body.x + body.w - 220.0, fuss, 220.0, 44.0), t("ui.wort.gross_weiter")) {
        c.elf_melden();
        c.save_hintergrund(false);
        ui.play(crate::id("bestaetigt"));
        v.weg_spieler = None;
        mv.vorlauf = 1;
    }
}
/// The other matches of the round of today's own one, by kick-off.
pub(super) fn runde(c: &Career) -> Vec<Fixture> {
    let Some(t) = c.today_match() else { return vec![] };
    let f = c.fixture(t);
    let meins = |x: &Fixture| (x.h, x.a, x.day) == (f.h, f.a, f.day);
    let mut v = match t.0 {
        Wo::Liga(l) => spieltage(&c.world.leagues[l].fixtures).into_iter().find(|g| g.iter().any(meins)).unwrap_or_default(),
        Wo::Pokal(k) => { let x = &c.world.cups[k].fx[t.1]; c.world.cups[k].fx.iter().filter(|y| y.stage == x.stage && y.leg == x.leg && y.f.day.abs_diff(f.day) <= 4).map(|y| y.f).collect() }
    };
    v.retain(|x| !meins(x));
    v.sort_by_key(|x| (x.day, x.zeit, x.h));
    v
}
/// Both clubs of a match in that list. A cup round has amateur clubs too, which are not in world.clubs.
fn runde_klubs<'a>(c: &'a Career, f: &Fixture) -> [&'a crate::world::Club; 2] { [f.h, f.a].map(|k| c.world.club(k)) }
/// The other matches of this matchday: kick-off, or the result of those already played.
fn andere_spiele(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    ui.card_titled(r, crate::inhalt::t("ui.weg.andere"), Theme::akzent());
    let alle = runde(c);
    let ra = Rect::new(r.x, r.y + 42.0, r.w, r.h - 50.0);
    if alle.is_empty() { ui.text(&ui.fit(crate::inhalt::t("ui.weg.keine_anderen"), 15.0, r.w - 28.0), r.x + 14.0, ra.y + 22.0, 15.0, Theme::text2()); return; }
    let sp = if r.w > 640.0 { 2 } else { 1 };
    let zh = (ra.h / alle.len().div_ceil(sp) as f32).clamp(28.0, 40.0);
    let s = bereich(ui, v, ra);
    let b = (r.w - 28.0) / sp as f32;
    for (i, f) in alle.iter().enumerate() {
        let (x, y) = (r.x + 14.0 + (i % sp) as f32 * b, ra.y + (i / sp) as f32 * zh - s);
        let my = y + zh / 2.0;
        let mitte = x + b / 2.0 + 24.0;
        let gespielt = f.hg >= 0;
        let zeit = crate::ligaregeln::zeit_text(f.zeit).to_string();
        let links = if f.day == c.world.day { if gespielt { crate::inhalt::t("ui.wort.heute").to_string() } else { String::new() } } else { date::short(c.world.season, f.day) };
        ui.text(&ui.fit(&links, 12.0, 58.0), x, my + 5.0, 12.0, Theme::gedaempft());
        let stand = if gespielt { format!("{}:{}", f.hg, f.ag) } else { zeit };
        ui.title_center(&stand, mitte, my + 6.0, 17.0, if gespielt { Theme::text() } else { Theme::text2() });
        let nb = [b / 2.0 - 96.0, b / 2.0 - 86.0];
        for (heim, cl) in [true, false].into_iter().zip(runde_klubs(c, f)) {
            let wx = mitte + if heim { -42.0 } else { 42.0 };
            ui.club_crest(wx, my, 10.0, cl.id, hex(ui.wappen_farbe(cl.id).unwrap_or(cl.c1)), &cl.short);
            let platz = nb[!heim as usize];
            let n = if ui.measure(&cl.name, 14.0) <= platz { cl.name.clone() } else { ui.fit(if ui.measure(&cl.short, 14.0) < platz { &cl.short } else { &cl.name }, 14.0, platz) };
            if heim { ui.text_right(&n, wx - 16.0, my + 5.0, 14.0, Theme::text()); } else { ui.text(&n, wx + 16.0, my + 5.0, 14.0, Theme::text()); }
        }
    }
    bereich_ende(ra, s, ra.y + alle.len().div_ceil(sp) as f32 * zh - s);
}

/// The player to watch on his stage `b`, in 3D or with his photo: overall and position at the left, name and season on the
/// strip `fuss` high at the bottom. `sicht`: the part of the page on screen.
#[allow(clippy::too_many_arguments)]
fn beobachtet(ui: &mut Ui, v: &mut View, c: &Career, p: usize, club: usize, b: Rect, sicht: Rect, fuss: f32, bild: Option<&Texture2D>, gr: Vec2) {
    let t = crate::inhalt::t;
    let (cl, pl) = (&c.world.clubs[club], &c.world.players[p]);
    crate::ui::buehne_kante(b, club_color(c, club).0, false);
    let unten = b.y + b.h - fuss;
    // the crest is larger than a narrow stage
    if let Some(zu) = b.intersect(sicht) { crate::ui::clip_setzen(Some(zu)); }
    // behind him it ends where he begins to fade
    let bis = if bild.is_some() { crate::figur::wappen_verlauf(Rect::new(b.x, unten - gr.y, gr.x, gr.y)) } else { (b.y + b.h, b.y + b.h) };
    ui.club_crest_verlauf(b.x + b.w * 0.6, b.y + (b.h - fuss) / 2.0, (b.h - fuss) * 0.42, cl.id, hex(ui.wappen_farbe(cl.id).unwrap_or(cl.c1)), &cl.short, 0.25, bis);
    crate::ui::clip_setzen(Some(sicht));
    match bild {
        Some(f) => {
            let platz = Rect::new(b.x, b.y, b.w, unten - b.y);
            if let Some(zu) = platz.intersect(sicht) {
                figur_im(f, Rect::new(b.x + b.w - 4.0 - gr.x * FIGUR_14.1, unten - gr.y, gr.x, gr.y), zu, 1.0);
                crate::ui::clip_setzen(Some(sicht));
            }
        }
        None => { let g = (unten - b.y - 10.0).min(b.w * 0.7).min(240.0); ui.portraet_oder_figur(Rect::new(b.x + b.w * 0.6 - g / 2.0, unten - g, g, g), pl.id, &pl.name); }
    }
    draw_rectangle(b.x, unten, b.w, fuss, alpha(BLACK, 0.45));
    ui.rahmen(b);
    ui.text_semi(t("ui.duell.im_blick"), b.x + 14.0, b.y + 24.0, 14.0, WHITE);
    let staerke = c.staerke_text(p);
    let g = if staerke.chars().count() > 3 { 34.0 } else { 54.0 };
    ui.title(&staerke, b.x + 14.0, b.y + 78.0, g, WHITE);
    gesamt_tipp(ui, c, p, Rect::new(b.x + 14.0, b.y + 34.0, ui.measure_title(&staerke, g), 48.0));
    ui.text(t("ui.duell.gesamt"), b.x + 14.0, b.y + 96.0, 13.0, alpha(WHITE, 0.85));
    let pt = pos_de(&pl.pos);
    rrect(b.x + 14.0, b.y + 106.0, ui.measure_semi(pt, 14.0) + 12.0, 21.0, 4.0, lesbar(Theme::teil(&pl.pos), WHITE, 3.0));
    ui.text_semi(pt, b.x + 20.0, b.y + 121.0, 14.0, WHITE);
    let nm = ui.fit(&pl.name, 24.0, b.w - 28.0);
    ui.title(&nm, b.x + 14.0, unten + 27.0, 24.0, WHITE);
    let spiele = pl.saison_zahlen().0;
    let note = if pl.rn > 0 { format!("{:.1}", pl.avg_rating()) } else { "–".into() };
    let saison = if spiele > 0 { [anzahl("ui.duell.spiele", spiele), saison_kurz(c, p, club), crate::tf!("ui.duell.note", note)].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ") } else { t("ui.feier.d.keine_zahlen").to_string() }; // roh
    ui.text(&ui.fit(&saison, 14.0, b.w - 28.0), b.x + 14.0, unten + 49.0, 14.0, alpha(WHITE, 0.9));
    name_link(ui, v, p, &nm, b.x + 14.0, unten + 27.0, 24.0);
}

/// The scoreboard: both clubs' halves (over the home stadium when there is a picture), crests, names, scorers, in the
/// circle the score with the clock running round it; competition, date, expected goals and a derby's ribbon.
fn anzeigetafel(ui: &mut Ui, c: &Career, mv: &MatchView, sb: Rect) {
    let (h, a) = (mv.res.h, mv.res.a);
    let k = sb.h / 206.0;
    let (cx, cy) = (sb.x + sb.w / 2.0, sb.y + sb.h / 2.0);
    paarung(ui, c, sb, h, a, true, [None; 2], 1.0);
    let bis = |e: &&MatchEvent| mv.phase > 0 && e.min as f32 <= mv.minute;
    let tore = |side: u8| mv.res.events.iter().filter(bis).filter(|e| e.kind <= 1 && e.side == side).collect::<Vec<_>>();
    // the circle
    draw_poly(cx, cy, 72, 86.0 * k, 0.0, if Theme::dark() { hex(0x0b1110) } else { hex(0x11151c) });
    crate::ui::ring(cx, cy, 90.0 * k, 9.0 * k, 1.0, alpha(WHITE, 0.3));
    if mv.phase > 0 { crate::ui::ring(cx, cy, 90.0 * k, 9.0 * k, (mv.minute / 90.0).clamp(0.005, 1.0), WHITE); }
    let (gross, klein) = match mv.phase {
        0 => (c.today_match().map(|t| crate::ligaregeln::zeit_text(c.fixture(t).zeit).to_string()).unwrap_or_default(), crate::inhalt::t("vorbereitung.checkliste").to_string()),
        p => (if p == 1 { format!("{}:{}", tore(0).len(), tore(1).len()) } else { format!("{}:{}", mv.res.hg, mv.res.ag) },
            if p == 1 { format!("{}'", mv.minute.min(90.0) as u32) } else { crate::inhalt::t("ui.pages.abpfiff").to_string() }),
    };
    let passt = |b: f32, g: f32, platz: f32| (g * platz / b.max(1.0)).min(g);
    let g = passt(ui.measure_kursiv(&gross, 74.0 * k), 74.0 * k, 142.0 * k);
    ui.kursiv(&gross, cx - ui.measure_kursiv(&gross, g) / 2.0, cy + 16.0 * k, g, WHITE);
    let g = passt(ui.measure_title(&klein, 24.0 * k), 24.0 * k, 116.0 * k);
    ui.title_center(&klein, cx, cy + 46.0 * k, g, WHITE);
    // names, scorers, competition and date (home), expected goals and shots so far (away; statistik.rs)
    let spiel = if mv.phase == 2 { c.spiel_von(&mv.res) } else { c.today_match() };
    let wo = spiel.map(|t| t.0);
    let kopf = spiel.map_or_else(String::new, |t| format!("{} · {}", c.comp_name(t), date::long(c.world.season, c.fixture(t).day))); // roh
    let xg = |side: u8| mv.res.schuesse.iter().filter(|x| x.side == side && (x.min as f32) <= mv.minute).fold((0.0f32, 0u32), |a, x| (a.0 + x.xg as f32 / 1000.0, a.1 + 1));
    let (h0, a0) = (xg(0), xg(1));
    let rechts = if mv.phase >= 1 && !mv.res.schuesse.is_empty() { crate::tf!("ui.stat.live_xg", format!("{:.2}", h0.0), format!("{:.2}", a0.0), h0.1, a0.1) } else { String::new() };
    let rand = 52.0 + 150.0 * k;
    let platz = sb.w / 2.0 - rand - 120.0 * k;
    for (heim, club, zeile) in [(true, h, kopf), (false, a, rechts)] {
        let x = |b: f32| if heim { sb.x + rand } else { sb.x + sb.w - rand - b };
        let name = &c.world.clubs[club].name;
        let g = passt(ui.measure_kursiv(name, 48.0 * k), 48.0 * k, platz);
        ui.kursiv(name, x(ui.measure_kursiv(name, g)), cy - 14.0 * k, g, WHITE);
        let mut schuetzen: Vec<(usize, String)> = vec![];
        for e in tore(if heim { 0 } else { 1 }) {
            let og = if e.kind == 1 { format!(" ({})", crate::inhalt::t("tk.eigentor").to_lowercase()) } else { String::new() }; // roh
            match schuetzen.iter_mut().find(|s| s.0 == e.pid) { Some(s) => s.1 += &format!(", {}'{og}", e.min), None => schuetzen.push((e.pid, format!("{} {}'{og}", c.world.players[e.pid].kurz(), e.min))) }
        }
        let t = ui.fit(&schuetzen.into_iter().map(|s| s.1).collect::<Vec<_>>().join(" · "), 16.0, platz);
        ui.text_semi(&t, x(ui.measure_semi(&t, 16.0)), cy + 20.0 * k, 16.0, WHITE);
        let z = ui.fit(&zeile, 15.0, platz - 26.0);
        let b = ui.measure(&z, 15.0);
        let logo = wo.is_some_and(|wo| heim && ui.wettbewerb_logo_auf(sb.x + rand + 10.0, cy + 49.0 * k, 10.0, c.comp_cid(wo), Some(wo_look(c, wo).c1)));
        ui.text(&z, x(b) + if logo { 26.0 } else { 0.0 }, cy + 54.0 * k, 15.0, alpha(WHITE, 0.9));
    }
    // derby: a ribbon with the duel's name (real rivals first) and the own record against this opponent
    if let Some(derby) = c.world.derby(h, a) {
        let geg = if h == c.own { a } else { h };
        let b = c.spiele.iter().filter(|x| x.gegner == geg).fold((0, 0, 0), |s, x| if x.tore > x.gegentore { (s.0 + 1, s.1, s.2) } else if x.tore == x.gegentore { (s.0, s.1 + 1, s.2) } else { (s.0, s.1, s.2 + 1) });
        let txt = format!("{} · {}", crate::tf!("ui.derby.band", derby), crate::tf!("ui.derby.bilanz", b.0, b.1, b.2));
        let tw = ui.measure_semi(&txt, 15.0) + 36.0;
        rrect(cx - tw / 2.0, sb.y + sb.h - 14.0, tw, 28.0, 14.0, WHITE);
        ui.text_center(&txt, cx, sb.y + sb.h + 5.0, 15.0, hex(0x10151a));
    }
}
/// The figures of the running match: shots, shots on target, expected goals, and who had the chances when (from the
/// match's real shots); goals as dots.
fn zwischenstand(ui: &mut Ui, c: &Career, mv: &MatchView, r: Rect) {
    let bis: Vec<&crate::statistik::Schuss> = mv.res.schuesse.iter().filter(|x| x.min as f32 <= mv.minute).collect();
    let (h, a) = paar_farben(c, mv.res.h, mv.res.a);
    let farben = [h, a].map(|x| lesbar(x, Theme::flaeche(), 2.5));
    let summe = |f: &dyn Fn(&crate::statistik::Schuss) -> f32| { // + 0.0: an empty sum is -0
        let s = |side: u8| bis.iter().filter(|x| x.side == side).map(|x| f(x)).sum::<f32>() + 0.0; [s(0), s(1)] };
    let ganz = |x: f32| format!("{x:.0}");
    let zeilen = [("ui.stat.schuesse", summe(&|_| 1.0), false), ("ui.stat.aufs_tor", summe(&|x| matches!(x.aus, crate::statistik::GEHALTEN | crate::statistik::TOR) as u8 as f32), false), ("ui.stat.xg", summe(&|x| x.xg as f32 / 1000.0), true)];
    let w = (r.w - 32.0) / 3.0;
    for (i, (key, [x, y], komma)) in zeilen.into_iter().enumerate() {
        let z = Rect::new(r.x + i as f32 * (w + 16.0), r.y, w, 40.0);
        let t = |v: f32| if komma { format!("{v:.1}") } else { ganz(v) };
        ui.title(&t(x), z.x, z.y + 20.0, 22.0, Theme::text());
        ui.title_right(&t(y), z.x + w, z.y + 20.0, 22.0, Theme::text());
        ui.text_center(&ui.fit(crate::inhalt::t(key), 13.0, w - 72.0), z.x + w / 2.0, z.y + 18.0, 13.0, Theme::text2());
        let anteil = if x + y > 0.0 { (x / (x + y)).clamp(0.04, 0.96) } else { 0.5 };
        rrect(z.x, z.y + 28.0, w * anteil - 2.0, 6.0, 2.0, farben[0]);
        rrect(z.x + w * anteil + 2.0, z.y + 28.0, w * (1.0 - anteil) - 2.0, 6.0, 2.0, farben[1]);
    }
    let k = Rect::new(r.x, r.y + 86.0, r.w, (r.h - 94.0).min(130.0));
    if k.h < 30.0 { return; }
    ui.title(crate::inhalt::t("ui.live.druck"), k.x, k.y - 16.0, 18.0, Theme::text());
    ui.text_right(crate::inhalt::t("ui.live.druck_hinweis"), k.x + k.w - 1.0, k.y - 17.0, 13.0, Theme::text2());
    let werte = druck(&bis, mv.minute.min(90.0) as usize);
    crate::pages::momentum_balken(k, &werte, farben, Theme::linie(), &[45]);
    for e in mv.res.events.iter().filter(|e| e.kind <= 1 && e.min as f32 <= mv.minute) {
        let (x, y) = (k.x + (e.min as f32 - 0.5).min(90.0) / 90.0 * k.w, if e.side == 0 { k.y + 6.0 } else { k.y + k.h - 6.0 });
        draw_poly(x, y, 72, 6.5, 0.0, Theme::grund()); draw_poly(x, y, 72, 5.0, 0.0, Theme::text());
    }
}
/// Per minute whose chances weigh more (-1 away … 1 home): each shot counts for the minutes around it, less the farther.
fn druck(schuesse: &[&crate::statistik::Schuss], minuten: usize) -> Vec<f32> {
    (0..minuten).map(|m| schuesse.iter().map(|s| {
        let d = (s.min as f32 - 1.0 - m as f32).abs();
        (0.35 + s.xg as f32 / 1000.0) * (1.0 - d / 6.0).max(0.0) * if s.side == 0 { 1.0 } else { -1.0 }
    }).sum::<f32>().clamp(-1.0, 1.0)).collect()
}
/// A goal: the scoring club's stage over the whole page with the scorer's face, his shirt small beside it, assist and
/// score. It goes by itself (sooner at turbo speed), with a click or a key. True while it shows.
fn tor_seite(ui: &mut Ui, c: &Career, mv: &mut MatchView) -> bool {
    let tore = mv.res.events.iter().filter(|e| e.kind <= 1 && (e.min as f32) <= mv.minute).count();
    let jetzt = get_time() as f32;
    if tore > mv.eingriff.tor_gesehen { mv.eingriff.tor_gesehen = tore; mv.eingriff.tor_t = jetzt; }
    // CALCIOM_TOR=1: the latest goal held (preview)
    let halten = std::env::var_os("CALCIOM_TOR").is_some();
    let seit = if halten { 1.0 } else { jetzt - mv.eingriff.tor_t };
    if !halten && (mv.eingriff.tor_t <= 0.0 || seit > if mv.speed > 4.0 { 1.6 } else { 5.0 }) { return false; }
    let Some(e) = mv.res.events.iter().filter(|e| e.kind <= 1 && (e.min as f32) <= mv.minute).max_by_key(|e| e.min).cloned() else { return false };
    let (h, a) = (mv.res.h, mv.res.a);
    let team = if e.side == 0 { h } else { a };
    let r = Rect::new(leiste_breite(), KOPF_H, breite() - leiste_breite(), hoehe() - KOPF_H);
    let k = (r.h / 936.0).min(r.w / 1496.0);
    let ein = 1.0 - (1.0 - (seit / 0.35).clamp(0.0, 1.0)).powi(3);
    buehne(r, club_color(c, team).0);
    crate::ui::clip_setzen(Some(r));
    crate::ui::ring(r.x + r.w - 300.0 * k, r.y + r.h * 0.5, 400.0 * k, 3.0, 1.0, alpha(WHITE, 0.2));
    crate::ui::clip_setzen(None);
    let x = r.x + 90.0 * k;
    let my = r.y + r.h / 2.0;
    ui.title(&format!("{}'", e.min), x, my - 286.0 * k, 60.0 * k, WHITE);
    let wort = crate::inhalt::t(if e.kind == 1 { "tk.eigentor" } else { "tk.tor" });
    let g = (330.0 * k * 760.0 * k / ui.measure_kursiv(wort, 330.0 * k).max(1.0)).min(330.0 * k);
    ui.kursiv_riesig(wort, x - (1.0 - ein) * 260.0, my + 70.0 * k, g, alpha(WHITE, ein));
    // the scorer (an own goal: a player of the other side)
    let pl = &c.world.players[e.pid];
    let sein = if e.kind == 1 { h + a - team } else { team };
    let hemd = trikot_farben(c, sein, pl.pos == crate::id("GK"));
    let fy = my + 226.0 * k;
    // he stands on the lower edge of the scene
    let foto = ui.portraet(Rect::new(x, fy - 112.0 * k, 320.0 * k, r.y + r.h - fy + 112.0 * k), pl.id);
    let tr = if foto { Rect::new(x + 340.0 * k, fy - 52.0 * k, 106.0 * k, 110.0 * k) } else { Rect::new(x, fy - 110.0 * k, 210.0 * k, 220.0 * k) };
    crate::ui::trikot_buehne(ui, tr, &hemd, pl.no, pl.kurz());
    let tx = tr.x + tr.w + 40.0 * k;
    let platz = r.x + r.w - 440.0 * k - tx;
    let g = (62.0 * k * platz / ui.measure_title(&pl.name, 62.0 * k).max(1.0)).min(62.0 * k);
    ui.title(&pl.name, tx, fy + 6.0 * k, g, WHITE);
    let mut unter = e.pid2.map(|p| crate::tf!("ui.tor.vorlage", c.world.players[p].name)).unwrap_or_default();
    if e.kind == 0 {
        let n = pl.goals as usize + mv.res.events.iter().filter(|x| x.kind == 0 && x.pid == e.pid && x.min <= e.min).count();
        if !unter.is_empty() { unter += " · "; }
        unter += &crate::tf!("ui.tor.saison", n);
    }
    ui.text(&ui.fit(&unter, 22.0 * k.max(0.8), platz), tx, fy + 42.0 * k, 22.0 * k.max(0.8), alpha(WHITE, 0.92));
    // the score
    let stand = |s: u8| mv.res.events.iter().filter(|x| x.kind <= 1 && x.side == s && x.min <= e.min).count();
    let t = format!("{}:{}", stand(0), stand(1));
    let (sx, sy) = (r.x + r.w - 280.0 * k, my - 10.0 * k);
    ui.kursiv(&t, sx - ui.measure_kursiv(&t, 118.0 * k) / 2.0, sy + 42.0 * k, 118.0 * k, WHITE);
    for (club, d) in [(h, -1.0), (a, 1.0)] { let cl = &c.world.clubs[club]; buehnen_wappen(ui, sx + d * 150.0 * k, sy, 46.0 * k, cl, club_color(c, if e.kind == 1 { sein } else { team }).0); }
    // back to the match, or the scene once more
    let mut weg = is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space);
    let (b1, b2) = (crate::inhalt::t("ui.tor.weiter"), crate::inhalt::t("ui.tor.nochmal"));
    let (w1, w2) = (ui.measure_semi(b1, 17.0) + 40.0, if mv.eingriff.tor_szene.is_some() { ui.measure_semi(b2, 17.0) + 40.0 } else { -10.0 });
    let by = r.y + r.h - 170.0 * k;
    let bx = r.x + r.w - 90.0 * k - w1 - w2 - 10.0;
    if mv.eingriff.tor_szene.is_some() && ui.button_buehne(Rect::new(bx + w1 + 10.0, by, w2, 44.0), b2, false) {
        if let Some(mut z) = mv.eingriff.tor_szene.take() { z.t = 0.0; mv.szene = Some(z); }
        weg = true;
    }
    if ui.button_buehne(Rect::new(bx, by, w1, 44.0), b1, true) || ui.hit(r) { weg = true; }
    if weg { mv.eingriff.tor_t = 0.0; }
    true
}

/// "Undo the match" while Undo leads to right before it; true: clicked and done.
fn undo_knopf(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect) -> bool {
    if !c.undo_vor_spiel() || !ui.button(r, crate::inhalt::t("undo.spiel"), false) { return false; }
    v.rueckgaengig(c);
    v.toast(crate::inhalt::t("undo.ok"), true);
    true
}

/// To today's match: first the line-up, from there to the page before the match. Straight there once it is reported or
/// when the assistant picks the team.
pub fn zum_spiel(v: &mut View, c: &Career) { v.go(if v.page == Page::Aufstellung || c.co_lineup || c.elf_gemeldet() { Page::Spieltag } else { Page::Aufstellung }); }

pub(super) fn spieltag(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // a match left before its end (day went on elsewhere): its page and reader must not stand in for the next match
    // (an open report only makes room for a new match)
    if v.mv.as_ref().is_some_and(|m| m.phase == 0 || m.phase == 2 && c.today_match().is_some()) && v.mv_tag != c.abs() && !v.fl27_vorschau {
        v.spiel_verwerfen();
    }
    if v.fl27.is_none() && !v.fl27_vorschau { v.fl27_ansicht = None; v.fl27_extra = Default::default(); v.fl27_seq = None; v.fl27_einblendung = None; }
    // the report wears the look of its own match, also on another day
    let wo = match &v.mv { Some(m) if m.phase == 2 => c.spiel_von(&m.res).map(|t| t.0), _ => spieltag_wo(c) };
    if let Some(wo) = wo { seite_an(&mut wo_look(c, wo)); }
    if v.mv.is_none() {
        let Some(fi) = c.today_match() else {
            ui.title(crate::inhalt::t("ui.pages.heute_ist_kein_spiel"), x0() + 10.0, seite_oben() + 40.0, 30.0, Theme::text());
            if let Some(f) = c.next_match() { ui.text(&crate::tf!("ui.pages.naechstes_spiel_gegen", date::long(c.world.season, f.day), c.world.clubs[if f.h == c.own { f.a } else { f.h }].name), x0() + 10.0, seite_oben() + 76.0, 19.0, Theme::text2()); }
            if undo_knopf(ui, v, c, Rect::new(x0() + cbreite() - 236.0, seite_oben() + 14.0, 240.0, 32.0)) { return; }
            if let Some(r) = c.last_result.clone() { match_report(ui, v, c, &r, Rect::new(x0() + 4.0, seite_oben() + 110.0, cbreite(), hoehe() - seite_oben() - 126.0)); }
            return;
        };
        let f = c.fixture(fi);
        // preview of the FL27 kick-off part with the direct start (screenshots, Fabian 26.11.)
        if std::env::var("CALCIOM_ANPFIFF").is_ok() { (c.fl27_erlaubt, c.fl27_bestaetigt, c.direktstart) = (true, true, true); }
        v.mv_tag = c.abs();
        v.weg_spieler = None;
        // the assistant's line-up is the one of today, and what the page shows is what gets reported
        if c.co_lineup && !c.elf_gemeldet() { c.auto_lineup(); }
        let vorschau = std::env::var("CALCIOM_VORLAUF").ok().and_then(|x| x.parse::<u8>().ok());
        if vorschau.is_some_and(|x| x > 0) { c.elf_melden(); }
        v.mv = Some(MatchView { res: MatchResult { h: f.h, a: f.a, ..Default::default() }, minute: 0.0, speed: 1.0, phase: 0, ended_at: 0.0, manual: None, halbzeit: 0, wirkung: vec![], nach_gesagt: false, angesprochen: vec![], vorlauf: vorschau.unwrap_or(c.elf_gemeldet() as u8), eingriff: Default::default(), vor_pause: 1.0, duell: vec![], parallel: vec![], szene: None, gezeigt: vec![], offen: None });
    }
    let mut mv = v.mv.take().unwrap();
    let (h, a) = (mv.res.h, mv.res.a);
    // nothing behind the first page without a reported line-up
    if mv.phase == 0 && mv.vorlauf > 0 && v.fl27.is_none() && c.today_match().is_some() && !c.elf_gemeldet() { mv.vorlauf = 0; }
    // a goal takes the whole page for a moment; the clock waits
    if mv.phase == 1 && tor_seite(ui, c, &mut mv) { v.mv = Some(mv); return; }
    let sb = Rect::new(leiste_breite(), KOPF_H, breite() - leiste_breite(), if mv.phase == 1 { (hoehe() * 0.2).clamp(150.0, 206.0) } else if mv.phase == 0 && mv.vorlauf <= 1 && v.fl27.is_none() { 116.0 } else { 150.0 });
    anzeigetafel(ui, c, &mv, sb);
    let body = Rect::new(x0() + 4.0, sb.y + sb.h + 16.0, cbreite(), hoehe() - sb.y - sb.h - 32.0);
    match mv.phase {
        0 if mv.vorlauf == 0 && v.fl27.is_none() => {
            vorlauf_seite(ui, v, c, &mut mv, body);
            v.mv = Some(mv);
            return;
        }
        0 if mv.vorlauf == 1 && v.fl27.is_none() => {
            aufgebot_seite(ui, v, c, &mut mv, body);
            v.mv = Some(mv);
            return;
        }
        0 => {
            // the live view of a match in FL27 lies over this page; the cards below it take no clicks meanwhile
            let live_an = v.fl27_ansicht.is_some() && v.fl27_ko.is_none() && v.fl27_abgebrochen.is_none();
            let klick = ui.clicked;
            if live_an { ui.clicked = false; }
            // the other grounds run beside our match in FL27: drawn now, booked with our result or at the day's end
            if live_an && c.feature("parallel") { c.parallel_ziehen(); } // roh
            // it also covers the page banner: its own scoreboard says what the banner would
            let live_flaeche = Rect::new(x0() + 4.0, KOPF_H + 8.0, cbreite(), hoehe() - KOPF_H - 24.0);
            // the stage: a player of each side in the kit chosen for him, the menu between them
            let mb = (body.w * 0.38).clamp(560.0, 700.0);
            let r2 = Rect::new(body.x + (body.w - mb) / 2.0, body.y, mb, body.h);
            anpfiff_buehne(ui, v, c, h, a, body, r2);
            // a question about the last match in FL27 lies over the menu: nothing under it takes its clicks
            let frage = v.fl27_abgebrochen.is_some() || v.fl27_ko.is_some();
            if v.fl27.is_none() && !frage && ui.button(Rect::new(body.x + 14.0, body.y + 14.0, 120.0, 32.0), crate::inhalt::t("karrieren.zurueck"), false) { mv.vorlauf = 1; v.mv = Some(mv); return; }
            ui.card_titled(r2, crate::inhalt::t("gl.anpfiff"), Theme::gold());
            let elf = crate::tf!("ui.pages.deine_startelf", format!("{:.0}", c.elf_anzeige()), FORMATIONS[c.formation], [crate::inhalt::t("ui.wort.defensiv"), crate::inhalt::t("ui.wort.ausgewogen"), crate::inhalt::t("ui.wort.offensiv")][c.tactic.haltung as usize]);
            ui.text(&ui.fit(&elf, 15.0, r2.w - 28.0), r2.x + 14.0, r2.y + 58.0, 15.0, Theme::text2());
            // the smaller way: simulation
            if ui.button(Rect::new(r2.x + 14.0, r2.y + 70.0, r2.w - 28.0, 32.0), crate::inhalt::t("dm.knopf.simulieren"), false) {
                c.undo_merken();
                c.press = None;
                mv.res = c.prepare_match_offen();
                mv.offen = Some(c.offen_start(&mv.res));
                mv.parallel = c.parallel_spielen();
                mv.phase = 1;
                mv.eingriff.intro = get_time() as f32;
                ui.play(crate::id("anpfiff"));
            }
            // FL27: start via Lutris, then the memory reader brings the result back (Modul-Paket FL27-Anbindung §5)
            let mut y = r2.y + 116.0;
            if frage {
            } else if !c.fl27_erlaubt {
                ui.paragraph(crate::inhalt::t("ui.pages.der_spielstart_aus_pes_m"), r2.x + 14.0, y, 15.0, r2.w - 28.0, Theme::text2());
                if ui.button(Rect::new(r2.x + 14.0, y + 50.0, 240.0, 34.0), crate::inhalt::t("ui.pages.spielstart_erlauben"), false) { c.fl27_erlaubt = true; }
                y += 100.0;
                stadionblick(ui, v, c, Rect::new(r2.x + 14.0, y + 6.0, r2.w - 28.0, r2.y + r2.h - 84.0 - y - 6.0));
            } else if !c.fl27_bestaetigt {
                ui.paragraph(crate::inhalt::t("ui.pages.die_karriere_wird_in_den"), r2.x + 14.0, y, 15.0, r2.w - 28.0, Theme::text2());
                if ui.button(Rect::new(r2.x + 14.0, y + 70.0, 300.0, 34.0), crate::inhalt::t("ui.pages.verstanden_nicht_mehr_fragen"), false) { c.fl27_bestaetigt = true; }
                y += 120.0;
                stadionblick(ui, v, c, Rect::new(r2.x + 14.0, y + 6.0, r2.w - 28.0, r2.y + r2.h - 84.0 - y - 6.0));
            } else if v.fl27.is_none() {
                // the running FL27 lacks a club's new league or first tactics: start anyway or restart FL27 (Fabian 26.11.)
                let trotzdem = v.fl27_neustart_frage && ui.button(Rect::new(r2.x + 14.0, y + 66.0, 300.0, 34.0), crate::inhalt::t("ui.live.trotzdem_starten"), false);
                if v.fl27_neustart_frage { ui.paragraph(crate::inhalt::t("ui.live.trotzdem_hinweis"), r2.x + 330.0, y + 66.0, 14.0, r2.w - 344.0, Theme::achtung()); }
                if ui.button_gold(Rect::new(r2.x + 14.0, y, r2.w - 28.0, 58.0), crate::inhalt::t("ui.pages.match_in_fl27_starten")) || trotzdem {
                    c.fl27_trotzdem = trotzdem;
                    c.fl27_neustart = false;
                    let mut st = Fl27Start { c: &mut *c, assets: fl27_assets(), log: vec![] };
                    let r = crate::fl27::match_starten(&mut st);
                    v.fl27_log = st.log;
                    c.fl27_trotzdem = false;
                    v.fl27_neustart_frage = r.is_err() && c.fl27_neustart;
                    match r {
                        Ok(()) => { if let Some(w) = c.stadion_warnung() { v.fl27_log.push(w.clone()); v.toast(&w, false); } let tf = c.fl27_team_fn(); v.fl27 = Some(crate::fl27::beobachten(tf, c.fl27_offen, c.feature("live_mitlesen"), c.match_ids())); v.fl27_live = None; v.fl27_status = crate::inhalt::t("ui.pages.warte_auf_fl27").into(); v.fl27_t0 = get_time() as f32; ui.play(crate::id("bestaetigt")); }
                        Err(e) => { v.fl27_log.push(e.clone()); v.toast(&e, false); ui.play(crate::id("fehler")); }
                    }
                }
                y += if v.fl27_neustart_frage { 118.0 } else { 70.0 };
                // match length, weather, time of day and difficulty as dropdowns (Fabian 26.11.), only the direct start sets them
                let felder = if c.direktstart {
                    let mut f = anpfiff_felder(c, r2);
                    let fw = (r2.w - 38.0) / 2.0;
                    for (k, f) in f.iter_mut().enumerate() { f.r = Rect::new(r2.x + 14.0 + (k % 2) as f32 * (fw + 10.0), y + (k / 2) as f32 * 50.0, fw, 42.0); }
                    y += 108.0;
                    if let Some((f, i)) = auswahl_vorher(ui, v, &f) { anpfiff_setzen(c, f, i); }
                    f
                } else { vec![] };
                for l in v.fl27_log.iter().rev().take(3) { let t = ui.fit(l, 14.0, r2.w - 28.0); ui.text(&t, r2.x + 14.0, y + 14.0, 14.0, Theme::text2()); y += 18.0; }
                stadionblick(ui, v, c, Rect::new(r2.x + 14.0, y + 6.0, r2.w - 28.0, r2.y + r2.h - 84.0 - y - 6.0));
                auswahl_zeichnen(ui, v, &felder);
            } else {
                // the direct start: no instructions but the two presses in the main menu, only what FL27 is doing (Fabian 26.11.)
                if !c.direktstart { for l in c.fl27_ansage() { y = ui.paragraph(&format!("• {l}"), r2.x + 14.0, y + 14.0, 15.0, r2.w - 28.0, Theme::text()) - 8.0; } }
                // a fresh start waits in FL27's main menu (a waiting FL27 stands at the side selection already)
                else if !c.fl27_offen { y = ui.paragraph(crate::inhalt::t("ui.fl27.hauptmenue"), r2.x + 14.0, y + 14.0, 15.0, r2.w - 28.0, Theme::text()) - 8.0; }
                // §5.9: FL27 must be running within 240 s
                if v.fl27_status == crate::inhalt::t("fl.nicht") && get_time() as f32 - v.fl27_t0 > 240.0 { v.fl27_status = crate::inhalt::t("ui.pages.fl27_ist_nach_240_s").into(); } // roh
                let live = v.fl27_live.map(|(h, a)| crate::tf!("ui.pages.stand", h, a)).unwrap_or_default();
                let st = v.fl27_status.as_str();
                let status = if !c.direktstart { st } else if st == crate::inhalt::t("fl.nicht") || st == crate::inhalt::t("ui.pages.warte_auf_fl27") { crate::inhalt::t("ui.fl27.startet") } else if st == crate::inhalt::t("fl.wartet") { crate::inhalt::t("ui.fl27.anstoss") } else { st }.to_string(); // roh
                let status = format!("{status}{live}");
                // a missing right comes with the command to run: whole, below the buttons
                if ui.measure_semi(&status, 15.0) > r2.w - 368.0 { ui.paragraph(&status, r2.x + 14.0, y + 92.0, 15.0, r2.w - 28.0, Theme::akzent()); }
                else { ui.text_semi(&status, r2.x + 14.0, y + 26.0, 15.0, Theme::akzent()); }
                if ui.button(Rect::new(r2.x + r2.w - 170.0, y + 8.0, 156.0, 28.0), crate::inhalt::t("ui.pages.mitlesen_beenden"), false) { v.fl27 = None; }
                // the final whistle is not always seen (Fabian 24.11.): book the score and figures as they stand
                // not read live (Mac/CrossOver): after the final whistle the result is fetched once by this button
                let holen = v.fl27.as_ref().is_some_and(|b| !b.live);
                if (v.fl27_live.is_some() || holen) && ui.button_gold(Rect::new(r2.x + 14.0, y + 40.0, 220.0, 32.0), crate::inhalt::t(if holen { "ui.pages.ergebnis_holen" } else { "ui.pages.ergebnis_bestaetigen" })) {
                    if let Some(b) = &v.fl27 { b.jetzt_abschliessen(); }
                    v.fl27_live = None;
                    v.toast(crate::inhalt::t("ui.pages.ergebnis_wird_gebucht"), true);
                }
                if v.fl27_laeuft && v.fl27_ende.is_none() && !v.fl27_ende_wunsch && ui.button(Rect::new(r2.x + r2.w - 340.0, y + 8.0, 160.0, 28.0), crate::inhalt::t("ui.main.fl27_beenden"), false) { fl27_beenden_klick(v); }
                if v.fl27_ende_wunsch {
                    let q = Rect::new(r2.x + 10.0, y + 44.0, r2.w - 20.0, 92.0);
                    rrect(q.x, q.y, q.w, q.h, 10.0, Theme::ueberlagerung());
                    ui.paragraph(crate::inhalt::t("ui.pages.die_partie_laeuft_noch_trotzdem"), q.x + 14.0, q.y + 22.0, 15.0, q.w - 28.0, Theme::text());
                    if ui.button(Rect::new(q.x + 14.0, q.y + 50.0, 200.0, 32.0), crate::inhalt::t("ui.pages.trotzdem_beenden"), false) { v.fl27 = None; }
                    if ui.button(Rect::new(q.x + 224.0, q.y + 50.0, 140.0, 32.0), crate::inhalt::t("fenster.pk.unterbrechen"), false) { v.fl27_ende_wunsch = false; }
                }
            }
            if v.fl27.is_none() && v.fl27_laeuft && v.fl27_ende.is_none() && c.fl27_bestaetigt && ui.button(Rect::new(r2.x + r2.w - 174.0, r2.y + 8.0, 160.0, 28.0), crate::inhalt::t("ui.main.fl27_beenden"), false) { fl27_beenden_klick(v); }
            // reader messages
            let (mut fertig, mut ende, mut wechsel, mut modul, mut liest) = (None, false, None, None, None);
            if v.fl27.is_none() { v.fl27_steuerung = None; v.fl27_suche = None; }
            if let Some(r) = v.fl27_suche.as_ref().and_then(|s| s.antwort()) { match r { Ok(t) => v.toast(&t, true), Err(e) => v.toast(&e, false) } }
            if let Some(b) = &v.fl27 {
                while let Ok(m) = b.rx.try_recv() {
                    match m {
                        crate::fl27::Meldung::Status(t) => v.fl27_status = t,
                        crate::fl27::Meldung::Live(h, a) => v.fl27_live = Some((h, a)),
                        crate::fl27::Meldung::Ansicht(m, e) => { if let Some(x) = crate::livetaktik::nach_ansicht(c, h, a, &m, &e, &mut v.fl27_steuerung) { liest = Some((m.minute, x)); } crate::verletzungssuche::nach_ansicht(c, h, a, &m, &mut v.fl27_suche); v.fl27_ansicht = Some(*m); v.fl27_extra = *e; }
                        crate::fl27::Meldung::Fertig(d) => { fertig = Some(d); v.fl27_abgebrochen = None; v.fl27_live = None; ende = true; }
                        crate::fl27::Meldung::Abgebrochen(d, _) => { v.fl27_abgebrochen = Some(d); v.fl27_live = None; ui.play(crate::id("angebot")); ende = true; }
                        crate::fl27::Meldung::Modul(h, a) => modul = Some((h as u8, a as u8)),
                        crate::fl27::Meldung::Wechsel(r) => wechsel = Some(r),
                    }
                }
            }
            // the score of the module inside FL27: into the entry by hand, the person books it
            if let Some(m) = modul { mv.manual = Some(m); v.toast(&crate::tf!("ui.fl27.endstand_modul", m.0, m.1), true); }
            let verweigert = crate::fl27::verweigert_melden();
            // the opponent's coach answers our game: shown at once, and it stays in the status line of the live view
            if let Some((min, x)) = liest { let t = crate::tf!(&format!("ui.gegner_liest.{}", x.key()), min, c.world.clubs[if h == c.own { a } else { h }].name); v.toast(&t, true); v.fl27_status = t; } // roh
            if let Some(r) = wechsel { match r { Ok(()) => v.toast(crate::inhalt::t("ui.lw.angemeldet"), true), Err(e) => v.toast(&e, false) } }
            else if verweigert { v.toast(crate::inhalt::t("ui.fl27.zugriff_windows"), false); }
            if ende { if let Some(e) = c.vorgaben_nach_spiel() { v.toast(&e, false); } }
            // FL27 closed mid-match (Discord 26.11.): the last figures only count when the person says so
            if let Some(d) = &v.fl27_abgebrochen {
                let q = Rect::new(r2.x + 10.0, r2.y + 196.0, r2.w - 20.0, 210.0);
                rrect(q.x, q.y, q.w, q.h, 14.0, Theme::ueberlagerung());
                ui.title(crate::inhalt::t("ui.fl27.abgebrochen_titel"), q.x + 14.0, q.y + 30.0, 22.0, Theme::text());
                ui.paragraph(&crate::tf!("ui.fl27.abgebrochen_text", c.world.clubs[h].name, d.hg, d.ag, c.world.clubs[a].name), q.x + 14.0, q.y + 50.0, 15.0, q.w - 28.0, Theme::text2());
                let bw = (q.w - 38.0) / 2.0;
                if ui.button(Rect::new(q.x + 14.0, q.y + q.h - 50.0, bw, 38.0), crate::inhalt::t("ui.fl27.abgebrochen_werten"), false) { fertig = v.fl27_abgebrochen.take(); }
                else if ui.button(Rect::new(q.x + 24.0 + bw, q.y + q.h - 50.0, bw, 38.0), crate::inhalt::t("ui.fl27.abgebrochen_verwerfen"), true) { v.fl27_abgebrochen = None; v.fl27_ansicht = None; v.fl27_status = crate::inhalt::t("ui.fl27.abgebrochen_verworfen").into(); }
            }
            if let Some(d) = fertig { if c.fl27_ko_offen(c.today_match(), &d) { v.fl27_ko = Some(KoOffen::Doc(d)); v.fl27 = None; ui.play(crate::id("angebot")); } else { v.fl27_ko_apply = Some((KoOffen::Doc(d), None)); } }
            // a level knock-out match from FL27: who won after extra time or on penalties? (no answer = CalcioM decides)
            if v.fl27_ko.is_some() {
                let q = Rect::new(r2.x + 10.0, r2.y + 196.0, r2.w - 20.0, 250.0);
                rrect(q.x, q.y, q.w, q.h, 14.0, Theme::ueberlagerung());
                let (titel, text, opts) = ko_frage(c, c.today_match(), &c.world.clubs[h].name, &c.world.clubs[a].name);
                ui.title(&ui.fit(titel, 22.0, q.w - 28.0), q.x + 14.0, q.y + 30.0, 22.0, Theme::text());
                ui.text(&ui.fit(text, 15.0, q.w - 28.0), q.x + 14.0, q.y + 54.0, 15.0, Theme::text2());
                let letzte = opts.len() - 1;
                for (k, (label, val)) in opts.iter().enumerate() {
                    let bw = (q.w - 38.0) / 2.0;
                    let r = Rect::new(q.x + 14.0 + (k % 2) as f32 * (bw + 10.0), q.y + 72.0 + (k / 2) as f32 * 46.0, if k == letzte { q.w - 28.0 } else { bw }, 38.0);
                    let label = ui.fit(label, 16.0, r.w - 16.0);
                    if ui.button(r, &label, k < letzte) { let p = v.fl27_ko.take().unwrap(); v.fl27_ko_apply = Some((p, *val)); }
                }
            }
            if let Some((p, vorgabe)) = v.fl27_ko_apply.take() {
                let aus_fl27 = matches!(p, KoOffen::Doc(_));
                let wo = c.today_match().map(|t| t.0);
                let (parallel, r) = c.eigenes_buchen(p, vorgabe);
                if !parallel.is_empty() { mv.parallel = parallel; }
                match r {
                    Ok(t) => {
                        v.toast(&t, true);
                        if let Some(e) = c.vorgaben_nach_spiel() { v.toast(&e, false); }
                        if let Some(r) = &c.last_result { v.fl27_uebernommen = Some(format!("{} {}:{} {}", c.world.clubs[r.h].name, r.hg, r.ag, c.world.clubs[r.a].name)); }
                        // optional: end FL27 30 s after the final whistle, the protocol is saved by now
                        if aus_fl27 && c.fl27_auto_ende && !c.direktstart { v.fl27_auto_t = Some(get_time() as f32 + 30.0); }
                        if let (true, Some(wo)) = (aus_fl27, wo) { crate::tv::abpfiff(c, wo); }
                        mv.res = c.last_result.clone().unwrap_or_default();
                        mv.abpfiff();
                        mv.minute = 90.0;
                        v.fl27 = None;
                        ui.play(crate::id("tagesabschluss"));
                        v.mv = Some(mv);
                        return;
                    }
                    Err(e) => v.fl27_status = e,
                }
            }
            ui.text_semi(crate::inhalt::t("ui.pages.ohne_mitlesen_ergebnis_von_hand"), r2.x + 14.0, r2.y + r2.h - 64.0, 15.0, Theme::text2());
            let yy = r2.y + r2.h - 52.0;
            for (k, side) in [(0usize, h), (1usize, a)] {
                let x = r2.x + 14.0 + k as f32 * 168.0;
                ui.text(&c.world.clubs[side].short, x, yy + 24.0, 18.0, Theme::text());
                // no score until the person sets one: an untouched 0:0 was booked by a click on the button beside it
                let wert = |m: (u8, u8)| if k == 0 { m.0 } else { m.1 };
                let val = mv.manual.map_or(0, wert);
                let minus = ui.button(Rect::new(x + 50.0, yy, 36.0, 36.0), "−", false);
                let plus = ui.button(Rect::new(x + 124.0, yy, 36.0, 36.0), "+", false);
                if minus || plus {
                    let m = mv.manual.get_or_insert_default();
                    *(if k == 0 { &mut m.0 } else { &mut m.1 }) = if plus { (val + 1).min(9) } else { val.saturating_sub(1) };
                }
                ui.title(&mv.manual.map_or("–".to_string(), |m| wert(m).to_string()), x + 98.0, yy + 30.0, 30.0, Theme::text());
            }
            if v.fl27_ko.is_none() && ui.button(Rect::new(r2.x + r2.w - 212.0, yy, 198.0, 36.0), crate::inhalt::t("ui.pages.ergebnis_uebernehmen"), false) {
                if let Some(m) = mv.manual {
                    let res = c.hand_ergebnis(m);
                    let ko = matches!(c.today_match(), Some((Wo::Pokal(ci), i)) if c.world.ko_offen(ci, i, res.hg, res.ag));
                    if ko { v.fl27_ko = Some(KoOffen::Hand(res)); } else { v.fl27_ko_apply = Some((KoOffen::Hand(res), None)); }
                } else { v.toast(crate::inhalt::t("ui.pages.ergebnis_erst_eintragen"), false); }
            }
            if live_an { ui.clicked = klick; crate::livespiel::zeichnen(ui, v, c, h, a, live_flaeche); halbzeit_fl27(ui, v, c, h, a, live_flaeche); }
        }
        1 => {
            let before = mv.minute;
            // the clock stands at the break until the half-time talk is given (Fabian 22.11.: on the ticker, not in the inbox)
            // CALCIOM_INTRO=<seconds> holds the cut-scene at that moment (preview)
            let t_intro = std::env::var("CALCIOM_INTRO").ok().and_then(|x| x.parse::<f32>().ok()).unwrap_or(get_time() as f32 - mv.eingriff.intro);
            let im_intro = (mv.eingriff.intro > 0.0 || std::env::var("CALCIOM_INTRO").is_ok()) && t_intro < INTRO_DAUER;
            // Fabian 23.11.: slower – at normal speed one half takes about a minute (0.75 match minutes per second)
            if mv.halbzeit != 1 && !im_intro { uhr(c, &mut mv, get_frame_time()); }
            if mv.halbzeit == 0 && before < 45.0 && mv.minute >= 45.0 { mv.minute = 45.0; mv.halbzeit = 1; }
            for e in mv.res.events.iter().filter(|e| (e.min as f32) > before && (e.min as f32) <= mv.minute) { match e.kind { 0 | 1 => ui.play(crate::id("tor")), 2 | 3 => ui.play(crate::id("karte")), 4 => ui.play(crate::id("verletzung")), _ => {} } }
            // the pitch with the scenes of the match (Fabian 30.11., szene.rs)
            // left the pitch with the figures so far below it, beside them the ticker
            let fw = body.w * 0.385;
            let rh = ((fw - 20.0) * 70.0 / 110.0 + 46.0).min(body.h - 130.0);
            spielfeld(ui, c, &mv, Rect::new(body.x, body.y, fw, rh));
            zwischenstand(ui, c, &mv, Rect::new(body.x, body.y + rh + 14.0, fw, body.h - rh - 14.0));
            let r = Rect::new(body.x + fw + 12.0, body.y, body.w * 0.62 - fw - 12.0, body.h);
            ui.card_titled(r, crate::inhalt::t("ui.wort.live_ticker"), Theme::problem());
            let shown: Vec<&MatchEvent> = mv.res.events.iter().filter(|e| (e.min as f32) <= mv.minute).collect();
            let mut y = r.y + 56.0;
            // what the half-time talk brought, on top
            if let Some((m, t)) = mv.offen.as_ref().and_then(|o| o.meldungen.last()) { ui.text(&ui.fit(&format!("{m}' {t}"), 15.0, r.w - 32.0), r.x + 16.0, y, 15.0, Theme::achtung()); y += 24.0; }
            for w in &mv.wirkung { let hh = ui.text_passend(w, r.x + 16.0, y, 15.0, r.w - 32.0, 2, Theme::akzent()) as f32; y += 20.0 * hh.max(1.0) + 6.0; }
            let farben = paar_farben(c, h, a);
            for e in shown.iter().rev() {
                if y > r.y + r.h - 40.0 { break; }
                // goals and red cards as big cards, like the mobile app (Fabian 23.11.)
                if matches!(e.kind, 0 | 1 | 3) {
                    let team = if e.side == 0 { h } else { a };
                    let tc = if e.side == 0 { farben.0 } else { farben.1 };
                    let kr = Rect::new(r.x + 12.0, y - 18.0, r.w - 24.0, 78.0);
                    rrect(kr.x, kr.y, kr.w, kr.h, 12.0, if e.kind == 3 { alpha(Theme::problem(), 0.16) } else { alpha(tc, 0.18) });
                    draw_rectangle(kr.x, kr.y + 8.0, 5.0, kr.h - 16.0, if e.kind == 3 { Theme::problem() } else { tc });
                    ui.title(&format!("{}'", e.min), kr.x + 18.0, kr.y + 48.0, 30.0, Theme::text());
                    let pn = c.world.players[e.pid].name.clone();
                    ui.player_photo(kr.x + 108.0, kr.y + 39.0, 26.0, c.world.players[e.pid].id, &pn);
                    let kopf = match e.kind { 0 => crate::inhalt::t("tk.tor"), 1 => crate::inhalt::t("tk.eigentor"), _ => crate::inhalt::t("tk.rot") };
                    ui.title(kopf, kr.x + 146.0, kr.y + 30.0, 24.0, if e.kind == 3 { Theme::problem() } else { Theme::text() });
                    let unter = match e.kind { 0 => format!("{pn}{}", e.pid2.map(|p| crate::tf!("ui.pages.vorlage", c.world.players[p].name)).unwrap_or_default()), _ => pn.clone() };
                    ui.text(&ui.fit(&unter, 16.0, kr.w - 204.0), kr.x + 146.0, kr.y + 56.0, 16.0, Theme::text2());
                    ui.club_crest(kr.x + kr.w - 34.0, kr.y + 39.0, 18.0, c.world.clubs[team].id, tc, &c.world.clubs[team].short);
                    y += 90.0;
                    continue;
                }
                let team = if e.side == 0 { h } else { a };
                let pn = c.world.players[e.pid].name.clone();
                let (txt, col) = match e.kind {
                    0 => (crate::tf!(&ticker_key("ui.pages.tor_fuer", e), c.world.clubs[team].name, pn, e.pid2.map(|p| crate::tf!("ui.pages.vorlage", c.world.players[p].name)).unwrap_or_default()), Theme::gut()),
                    1 => (crate::tf!("ui.pages.eigentor_von", pn), Theme::problem()),
                    2 => (crate::tf!(&ticker_key("ui.pages.gelbe_karte_fuer", e), pn), Theme::achtung()),
                    3 => (crate::tf!(&ticker_key("ui.pages.rote_karte_muss_runter", e), pn), Theme::problem()),
                    4 => (crate::tf!(&ticker_key("ui.pages.verletzt_sich", e), pn), Theme::problem()),
                    5 => (crate::tf!(&ticker_key("ui.pages.wechsel_bei_fuer", e), c.world.clubs[team].short, e.pid2.map(|p| c.world.players[p].name.clone()).unwrap_or_default(), pn), Theme::text2()),
                    _ => (crate::tf!(&ticker_key("ui.pages.chance_fuer_scheitert", e), c.world.clubs[team].short, pn), Theme::text2()),
                };
                // every line in the colour of its club (from the crest), so the ticker reads at a glance
                let tc = if e.side == 0 { farben.0 } else { farben.1 };
                                draw_rectangle(r.x + 8.0, y - 20.0, 4.0, 28.0, tc);
                ui.text_semi(&format!("{}'", e.min), r.x + 16.0, y, 18.0, lesbar(tc, Theme::flaeche(), 4.5));
                ui.player_photo(r.x + 72.0, y - 6.0, 11.0, c.world.players[e.pid].id, &pn);
                let n = ui.text_passend(&txt, r.x + 90.0, y, 15.0, r.w - 104.0, 2, col).max(1) as f32;
                y += 30.0 + 18.0 * (n - 1.0);
            }
            let r2 = Rect::new(body.x + body.w * 0.62 + 12.0, body.y, body.w * 0.38 - 12.0, body.h);
            ui.card_titled(r2, crate::inhalt::t("bericht.achse.tempo"), Theme::akzent());
            // pause (Fabian 23.11.): the clock stands, grades and interventions stay usable; P toggles it too
            let sp = [0.0, 1.0, 2.0, 4.0, 12.0];
            if is_key_pressed(KeyCode::P) && mv.minute < 90.0 { if mv.speed == 0.0 { mv.speed = mv.vor_pause.max(1.0); } else { mv.vor_pause = mv.speed; mv.speed = 0.0; } }
            let sel = sp.iter().position(|s| *s == mv.speed).unwrap_or(1);
            if let Some(s) = ui.segment(Rect::new(r2.x + 14.0, r2.y + 44.0, r2.w - 28.0, 34.0), &[crate::inhalt::t("ui.live.pause"), crate::inhalt::t("programm.intensitaet.normal"), crate::inhalt::t("ui.pages.schnell"), crate::inhalt::t("ui.pages.sehr_schnell"), crate::inhalt::t("ui.live.turbo")], sel) { if sp[s] == 0.0 { mv.vor_pause = mv.speed; } mv.speed = sp[s]; }
            if mv.speed == 0.0 && mv.minute < 90.0 { let t = crate::inhalt::t("ui.live.pausiert"); ui.text_center(&ui.fit(t, 14.0, body.w * 0.385 - 20.0), body.x + body.w * 0.1925, body.y + 26.0, 14.0, WHITE); }
            if mv.halbzeit == 1 {
                let (gf, ga) = c.halbzeit_tore(&mv.res);
                if let Some(wahl) = halbzeit_karte(ui, Rect::new(body.x + 16.0, body.y + 20.0, body.w * 0.385 - 32.0, 300.0), gf, ga, c.halbzeit_rat(&c.pause_aus(&mv.res, if mv.res.h == c.own { 0 } else { 1 })).as_deref()) {
                    if let Some(k) = wahl {
                        let t = c.halbzeit_antwort(Career::halbzeit_stand(gf, ga), &k);
                        mv.wirkung.push(t);
                        // the talk acts on the second half: a talk that landed pushes the own side, one that missed slows it
                        let w = (c.hz_wirkung / 2.0 * 0.06).clamp(-0.12, 0.12);
                        if let Some(o) = mv.offen.as_mut() { o.halbzeit = w; }
                    }
                    mv.halbzeit = 2;
                }
            }
            if ui.button(Rect::new(r2.x + 14.0, r2.y + 90.0, r2.w - 28.0, 40.0), crate::inhalt::t("ui.pages.zum_abpfiff_springen"), false) { zum_abpfiff(c, &mut mv); }
            ui.bar(r2.x + 14.0, r2.y + 140.0, r2.w - 28.0, 6.0, mv.minute / 90.0, Theme::akzent());
            // three menus on the right (Fabian 24.11.): board and interventions, the live table, the other matches
            let reiter = [crate::inhalt::t("ui.live.reiter.eingriff"), crate::inhalt::t("ui.live.reiter.tabelle"), crate::inhalt::t("ui.live.reiter.parallel"), crate::inhalt::t("ui.live.reiter.taktik")];
            if let Some(i) = ui.segment(Rect::new(r2.x + 14.0, r2.y + 154.0, r2.w - 28.0, 30.0), &reiter, mv.eingriff.reiter as usize) { mv.eingriff.reiter = i as u8; }
            let unten = Rect::new(r2.x + 14.0, r2.y + 194.0, r2.w - 28.0, r2.h - 206.0);
            match mv.eingriff.reiter {
                1 => live_tabelle(ui, c, &Nebenher::aus_spiel(&mv), unten),
                2 => parallel_liste(ui, c, &Nebenher::aus_spiel(&mv), unten),
                _ => {
                    // the interventions; during a scene they wait, the chance is already under way
                    if mv.minute < 90.0 {
                        let szene = mv.szene.as_ref().is_some_and(|z| z.ereignis.is_some());
                        let klick = ui.clicked;
                        if szene { ui.clicked = false; ui.text(crate::inhalt::t("ui.szene.warten"), unten.x, unten.y + 10.0, 13.0, Theme::achtung()); }
                        let er = Rect::new(unten.x, unten.y + 20.0, unten.w, unten.h - 20.0);
                        if mv.eingriff.reiter == 3 { live_taktik(ui, v, c, &mut mv, er); } else { eingriffe(ui, v, c, &mut mv, er); }
                        ui.clicked = klick;
                    }
                }
            }
            // the walk-out: both crests come in from the sides, the competition between them, then kick-off
            if !im_intro { tormeldung(ui, c, &Nebenher::aus_spiel(&mv), Rect::new(body.x, body.y, body.w * 0.62, body.h)); }
            if im_intro { match_intro(ui, c, &mv, body, t_intro); }
            if mv.minute >= 91.0 {
                mv.abpfiff();
                if let Some(o) = mv.offen.take() { c.offen_ende(&o, &mut mv.res); }
                let res = mv.res.clone();
                c.apply_own_match(res);
                if let Some(r) = c.last_result.clone() { mv.res = r; } // with extra time and penalties of a cup match
                ui.play(crate::id("abpfiff"));
                let (eig, geg) = if mv.res.h == c.own { (mv.res.hg, mv.res.ag) } else { (mv.res.ag, mv.res.hg) };
                if eig > geg { ui.play(crate::id("sieg")); } else if eig < geg { ui.play(crate::id("niederlage")); }
            }
        }
        _ => {
            // after the match (Fabian 24.11.): the report with the talks, and the matchday in the look of the duel
            let schritte = [crate::inhalt::t("ui.nach.bericht"), crate::inhalt::t("ui.nach.spieltag")];
            for (k, s) in schritte.iter().enumerate() {
                let x = body.x + k as f32 * 170.0;
                let an = k == mv.eingriff.nach_reiter as usize;
                rrect(x, body.y, 160.0, 28.0, 14.0, if an { Theme::akzent() } else { Theme::erhoehung() });
                ui.text_center(s, x + 80.0, body.y + 19.0, 14.0, if an { Theme::auf_akzent() } else { Theme::text2() });
                if ui.hit(Rect::new(x, body.y, 160.0, 28.0)) { mv.eingriff.nach_reiter = k as u8; }
            }
            // beside the tabs: also there while the questions after the match are open
            if undo_knopf(ui, v, c, Rect::new(body.x + body.w - 240.0, body.y - 2.0, 240.0, 32.0)) { return; }
            let body = Rect::new(body.x, body.y + 40.0, body.w, body.h - 40.0);
            if mv.eingriff.nach_reiter == 1 {
                if mv.eingriff.nach_stimmen.is_empty() { mv.eingriff.nach_stimmen = c.nach_stimmen(&mv.res); }
                nach_spieltag(ui, v, c, &mv, body);
                v.mv = Some(mv);
                return;
            }
            match_report(ui, v, c, &mv.res, Rect::new(body.x, body.y, body.w * 0.66, body.h));
            // guide §3.4: a short win banner with confetti in the club colour
            let won = if mv.res.h == c.own { mv.res.hg > mv.res.ag } else { mv.res.ag > mv.res.hg };
            let age = get_time() as f32 - mv.ended_at;
            if won && age < 1.6 {
                let a = (1.6 - age).min(1.0);
                for k in 0..80 {
                    let fx = ((k * 7919) % 1000) as f32 / 1000.0;
                    let fy = ((k * 104729) % 1000) as f32 / 1000.0;
                    let x = x0() + fx * cbreite() + (age * 3.0 + k as f32).sin() * 12.0;
                    let y = 200.0 + (fy * 120.0 + age * 380.0) % 700.0;
                    let col = if k % 3 == 0 { hex(0xffffff) } else if k % 3 == 1 { Theme::verein() } else { Theme::gold() };
                    draw_rectangle(x, y, 7.0, 4.0, alpha(col, a));
                }
                let r = Rect::new(x0() + cbreite() / 2.0 - 220.0, 330.0, 440.0, 90.0);
                rrect(r.x, r.y, r.w, r.h, 18.0, alpha(Theme::verein(), a));
                let t = crate::inhalt::t("ui.nach.jubel");
                ui.title_center(t, r.x + r.w / 2.0, r.y + 66.0, 64.0, alpha(Theme::verein_auf(), a));
            }
            let r2 = Rect::new(body.x + body.w * 0.66 + 12.0, body.y, body.w * 0.34 - 12.0, body.h);
            if c.press.is_some() { press_card(ui, v, c, r2); } else {
                ui.card_titled(r2, crate::inhalt::t("ux.abschnitt.nach"), Theme::akzent());
                // in a low window there is no room for his card below: the player of the match stands beside the report
                let flach = r2.h < MANN_AB;
                let neben = if flach { mann_neben(ui, c, &mv.res, Rect::new(r2.x + r2.w - 126.0, r2.y + 44.0, 116.0, 112.0)) } else { false };
                let mut y = ui.paragraph(&mv.res.reason, r2.x + 14.0, r2.y + 60.0, 15.0, r2.w - if neben { 146.0 } else { 28.0 }, Theme::text()) + 8.0;
                if neben { y = y.max(r2.y + 150.0); }
                // the talk after the match: the tone, and what it brought (Fabian 23.11.)
                let (gf, ga) = if mv.res.h == c.own { (mv.res.hg, mv.res.ag) } else { (mv.res.ag, mv.res.hg) };
                ui.text_semi(crate::inhalt::t("ans.nach_titel"), r2.x + 14.0, y + 14.0, 15.0, Theme::akzent());
                y += 24.0;
                if !mv.nach_gesagt {
                    let toene = [("lob", "sp.ton.nach.lob"), ("warm", "sp.ton.nach.warm"), ("sachlich", "sp.ton.nach.sachlich"), ("bestimmt", "sp.ton.nach.bestimmt"), ("hart", "sp.ton.nach.hart")]; // roh
                    let namen: Vec<&str> = toene.iter().map(|x| crate::inhalt::t(x.1)).collect();
                    if let Some(k) = ui.segment(Rect::new(r2.x + 14.0, y, r2.w - 28.0, 30.0), &namen, 99) {
                        let t = c.halbzeit_antwort(Career::halbzeit_stand(gf as u8, ga as u8), toene[k].0);
                        mv.wirkung.push(t);
                        mv.nach_gesagt = true;
                    }
                    y += 40.0;
                }
                for w in mv.wirkung.iter().rev().take(2) { let n = ui.text_passend(w, r2.x + 14.0, y + 14.0, 14.0, r2.w - 28.0, 2, Theme::text2()) as f32; y += 18.0 * n.max(1.0) + 6.0; }
                // single players: the best and the weakest of ours, praise or criticism
                let eigen: Vec<(usize, f32)> = { let mut v: Vec<(usize, f32)> = mv.res.ratings.iter().copied().filter(|r| c.world.players[r.0].team == c.own as i32).collect(); v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap()); let n = v.len(); if n > 4 { v.drain(2..n - 2); } v };
                ui.text_semi(crate::inhalt::t("ans.einzeln_titel"), r2.x + 14.0, y + 14.0, 15.0, Theme::akzent());
                y += 24.0;
                for (p, note) in eigen {
                    if y > r2.y + r2.h - 130.0 { break; }
                    let pl = &c.world.players[p];
                    ui.player_photo(r2.x + 26.0, y + 14.0, 11.0, pl.id, &pl.name);
                    let nm = ui.fit(&pl.name, 14.0, r2.w - 230.0);
                    ui.text(&nm, r2.x + 44.0, y + 19.0, 14.0, Theme::text());
                    name_link(ui, v, p, &nm, r2.x + 44.0, y + 19.0, 14.0);
                    ui.note_pill(r2.x + r2.w - 186.0, y + 13.0, note);
                    if !mv.angesprochen.contains(&p) {
                        if ui.button(Rect::new(r2.x + r2.w - 160.0, y + 2.0, 70.0, 24.0), crate::inhalt::t("ans.lob"), false) { let t = c.spieler_ansprechen(p, true, note); mv.wirkung.push(t); mv.angesprochen.push(p); }
                        if ui.button(Rect::new(r2.x + r2.w - 84.0, y + 2.0, 70.0, 24.0), crate::inhalt::t("ans.kritik"), false) { let t = c.spieler_ansprechen(p, false, note); mv.wirkung.push(t); mv.angesprochen.push(p); }
                    }
                    y += 30.0;
                }
                if !flach && y + 12.0 + crate::tv::MANN <= r2.y + r2.h - 76.0 { mann_figur(ui, c, &mv.res, Rect::new(r2.x + 14.0, y + 12.0, r2.w - 28.0, crate::tv::MANN)); }
                if ui.button_gold(Rect::new(r2.x + 14.0, r2.y + r2.h - 64.0, r2.w - 28.0, 48.0), crate::inhalt::t("ui.wort.gross_weiter")) { v.go(Page::Zentrale); return; }
            }
        }
    }
    v.mv = Some(mv);
}

/// From this height of the report's column on the card of the player of the match has its room below the talks.
const MANN_AB: f32 = 700.0;
/// His picture (figur_bis) in a place `b` wide and `platz` high without a card.
pub(super) fn neben_mass(b: f32, platz: f32) -> (Vec2, f32) { figur_bis((platz / 0.6).min(b * 0.84 / (FIGUR_14.1 - FIGUR_14.0) * 936.0 / 860.0), platz) }
/// The player of the match in 3D without a card, his name below him, in `r`. False: he is not there (yet).
fn mann_neben(ui: &Ui, c: &Career, res: &MatchResult, r: Rect) -> bool {
    if !c.feature("mann_des_spiels") || !c.feiern.is_empty() { return false; } // roh
    let Some(p) = crate::fl27werte::mann_des_spiels(res) else { return false };
    let Some(k) = crate::herausragend::von(&crate::herausragend::aus_ergebnis(res), p) else { return false };
    let mass = neben_mass(r.w, r.h - 18.0);
    let Some(f) = figuren(ui, c, &[(p, [res.h, res.a][k.seite as usize] as i32, -14.0)], mass) else { return false };
    figur_im(&f[0], Rect::new(r.x + r.w / 2.0 - mass.0.x * (FIGUR_14.0 + FIGUR_14.1) / 2.0, r.y, mass.0.x, mass.0.y), r, 1.0);
    let name = ui.fit(c.world.players[p].kurz(), 13.0, r.w);
    ui.text_center(&name, r.x + r.w / 2.0, r.y + r.h - 4.0, 13.0, Theme::text2());
    if ui.info(r) { *ui.tooltip.borrow_mut() = Some(format!("{}: {}", crate::inhalt::t("ui.werte.mann"), c.world.players[p].name)); } // roh
    true
}
/// Places won or lost today per row of the table, in the table's own order (equal clubs would swap every frame
/// otherwise); 0 for a club without a match before today: that table only has an order.
fn bewegung(w: &World, l: usize, tab: &[Row]) -> Vec<i32> {
    let vor = w.tabelle_vor(l, w.day);
    tab.iter().enumerate().map(|(i, r)| vor.iter().position(|x| x.club == r.club && x.p > 0).map_or(0, |v| v as i32 - i as i32)).collect()
}

/// The player of the match in 3D on a card like those of the standout players, in the free room `r` beside the report.
/// Nothing while he is not there (yet): the report names him anyway.
fn mann_figur(ui: &Ui, c: &Career, res: &MatchResult, r: Rect) {
    if !c.feature("mann_des_spiels") || !c.feiern.is_empty() { return; } // roh
    let Some(k) = crate::fl27werte::mann_des_spiels(res).and_then(|p| crate::herausragend::von(&crate::herausragend::aus_ergebnis(res), p)) else { return };
    let klub = [res.h, res.a][k.seite as usize];
    let wo = c.spiel_von(res).map_or(crate::game::Wo::Liga(c.league()), |t| t.0);
    let lk = wo_look(c, wo);
    if lk.seite.is_none() { return; }
    let mass = figur_bis(342.0, r.h - 11.0);
    let gr = mass.0;
    let Some(f) = figuren(ui, c, &[(k.p, klub as i32, -14.0)], mass) else { return };
    crate::tv::karte(ui, c, &lk, c.comp_cid(wo), r.x, r.y, r.w, klub, &k, true);
    // his head a little over the banner
    figur_im(&f[0], Rect::new(r.x + 8.0 - gr.x * FIGUR_14.0, r.y + 11.0, gr.x, gr.y), r, 1.0);
}

/// The matchday after our match (Fabian 24.11.): the table with its movement, the day's results, the players of the
/// match and of the matchday, and the voices on our result.
fn nach_spieltag(ui: &mut Ui, v: &mut View, c: &Career, mv: &MatchView, r: Rect) {
    let t = crate::inhalt::t;
    let l = c.league();
    let tag = c.world.day;
    let sw = r.w * 0.34;
    // the table
    let tr = Rect::new(r.x, r.y, sw, r.h);
    // our league's font, also after a cup match
    let schrift = wo_look(c, Wo::Liga(l)).schrift;
    crate::schriften::mit(schrift, || ui.card_titled(tr, &c.world.leagues[l].anzeige(), Theme::akzent()));
    let tab = c.world.table(l);
    let bewegung = bewegung(&c.world, l, &tab);
    let zh = ((tr.h - 60.0) / tab.len().max(1) as f32).clamp(14.0, 26.0);
    for (i, row) in tab.iter().enumerate() {
        let y = tr.y + 50.0 + i as f32 * zh;
        if y + zh > tr.y + tr.h { break; }
        if row.club == c.own { rrect(tr.x + 6.0, y, tr.w - 12.0, zh - 2.0, 4.0, alpha(Theme::akzent(), 0.15)); }
        ui.text(&format!("{}", i + 1), tr.x + 12.0, y + zh * 0.72, 12.0, Theme::text2());
        let d = bewegung[i];
        // moved up, down or stayed: a drawn arrow (the fonts have no arrow glyphs)
        let (ax, ay) = (tr.x + 36.0, y + zh * 0.45);
        if d > 0 { draw_triangle(vec2(ax - 5.0, ay + 3.0), vec2(ax + 5.0, ay + 3.0), vec2(ax, ay - 4.0), Theme::gut()); }
        else if d < 0 { draw_triangle(vec2(ax - 5.0, ay - 3.0), vec2(ax + 5.0, ay - 3.0), vec2(ax, ay + 4.0), Theme::problem()); }
        else { draw_circle(ax, ay, 2.0, Theme::gedaempft()); }
        ui.club_crest(tr.x + 56.0, y + zh * 0.45, zh * 0.36, c.world.clubs[row.club].id, club_color(c, row.club).0, &c.world.clubs[row.club].short);
        crate::schriften::mit(schrift, || ui.verein(&c.world.clubs[row.club].name, tr.x + 74.0, y + zh * 0.72, 12.0, tr.w - 150.0, Theme::text(), false, 0.0));
        ui.text_right(&format!("{:+}", row.gf - row.ga), tr.x + tr.w - 44.0, y + zh * 0.72, 12.0, Theme::text2());
        ui.text_right(&format!("{}", row.pts), tr.x + tr.w - 12.0, y + zh * 0.72, 12.0, Theme::text());
    }
    // the day's results
    let mr = Rect::new(r.x + sw + 12.0, r.y, r.w - 2.0 * sw - 24.0, r.h);
    ui.card_titled(mr, t("ui.nach.ergebnisse"), Theme::verein());
    let mut spiele: Vec<(usize, usize, &MatchResult)> = vec![(mv.res.h, mv.res.a, &mv.res)];
    spiele.extend(mv.parallel.iter().map(|(h, a, res)| (*h, *a, res)));
    for (i, (h, a, res)) in spiele.iter().enumerate() {
        let y = mr.y + 52.0 + i as f32 * 40.0;
        if y + 36.0 > mr.y + mr.h * 0.55 { break; }
        let unser = i == 0;
        rrect(mr.x + 8.0, y, mr.w - 16.0, 36.0, 8.0, if unser { alpha(Theme::akzent(), 0.14) } else { Theme::erhoehung() });
        ui.club_crest(mr.x + 26.0, y + 18.0, 11.0, c.world.clubs[*h].id, club_color(c, *h).0, &c.world.clubs[*h].short);
        ui.verein(&c.world.clubs[*h].name, mr.x + 44.0, y + 23.0, 13.0, mr.w * 0.34, Theme::text(), false, 0.0);
        ui.title(&format!("{}:{}", res.hg, res.ag), mr.x + mr.w / 2.0 - 18.0, y + 27.0, 22.0, Theme::text());
        ui.verein(&c.world.clubs[*a].name, mr.x + mr.w - 44.0, y + 23.0, 13.0, mr.w * 0.34, Theme::text(), false, 1.0);
        ui.club_crest(mr.x + mr.w - 26.0, y + 18.0, 11.0, c.world.clubs[*a].id, club_color(c, *a).0, &c.world.clubs[*a].short);
    }
    // the voices on our result
    let mut y = mr.y + mr.h * 0.58;
    ui.text_semi(t("ui.nach.stimmen"), mr.x + 14.0, y, 13.0, Theme::gedaempft());
    y += 20.0;
    for (k, s) in mv.eingriff.nach_stimmen.iter().enumerate() {
        if y > mr.y + mr.h - 40.0 { break; }
        ui.text_semi([t("ui.duell.tv"), t("ui.duell.presse_label"), t("ui.nach.fans")][k.min(2)], mr.x + 14.0, y, 12.0, Theme::akzent());
        let n = ui.text_passend(&crate::tf!("ui.duell.zitat", s.clone()), mr.x + 14.0, y + 18.0, 14.0, mr.w - 28.0, 3, Theme::text());
        y += 26.0 + 19.0 * n as f32;
    }
    // players of the match and of the matchday
    let pr = Rect::new(r.x + r.w - sw, r.y, sw, r.h);
    ui.card_titled(pr, t("ui.nach.spieler"), Theme::gold());
    let mut alle: Vec<(usize, f32)> = spiele.iter().flat_map(|x| x.2.ratings.iter().copied()).collect();
    alle.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let des_spiels = mv.res.ratings.iter().copied().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    let mut y = pr.y + 52.0;
    if let Some((p, n)) = des_spiels {
        ui.text_semi(t("ui.nach.des_spiels"), pr.x + 14.0, y + 12.0, 13.0, Theme::gedaempft());
        let pl = &c.world.players[p];
        ui.player_photo(pr.x + 44.0, y + 52.0, 28.0, pl.id, &pl.name);
        let nm = ui.fit_title(&pl.name, 22.0, pr.w - 150.0);
        ui.title(&nm, pr.x + 84.0, y + 50.0, 22.0, Theme::text());
        name_link(ui, v, p, &nm, pr.x + 84.0, y + 50.0, 22.0);
        if pl.team >= 0 { ui.text(&c.world.clubs[pl.team as usize].name.clone(), pr.x + 84.0, y + 72.0, 13.0, Theme::text2()); }
        ui.note_pill(pr.x + pr.w - 50.0, y + 44.0, n);
        y += 104.0;
    }
    ui.text_semi(t("ui.nach.des_spieltags"), pr.x + 14.0, y + 12.0, 13.0, Theme::gedaempft());
    y += 24.0;
    for (p, n) in alle.iter().take(8) {
        if y > pr.y + pr.h - 40.0 { break; }
        let pl = &c.world.players[*p];
        ui.player_photo(pr.x + 28.0, y + 12.0, 12.0, pl.id, &pl.name);
        ui.pos_tag(pr.x + 46.0, y + 12.0, pos_de(&pl.pos));
        let nm = ui.fit(&pl.name, 13.0, pr.w - 170.0);
        ui.text(&nm, pr.x + 90.0, y + 17.0, 13.0, Theme::text());
        name_link(ui, v, *p, &nm, pr.x + 90.0, y + 17.0, 13.0);
        if pl.team >= 0 { ui.club_crest(pr.x + pr.w - 74.0, y + 12.0, 9.0, c.world.clubs[pl.team as usize].id, club_color(c, pl.team as usize).0, &c.world.clubs[pl.team as usize].short); }
        ui.note_pill(pr.x + pr.w - 40.0, y + 6.0, *n);
        y += 30.0;
    }
    if ui.button_gold(Rect::new(pr.x + 14.0, pr.y + pr.h - 58.0, pr.w - 28.0, 44.0), t("ui.wort.gross_weiter")) { v.go(Page::Zentrale); }
}

fn match_report(ui: &mut Ui, v: &mut View, c: &Career, res: &MatchResult, r: Rect) {
    ui.card_titled(r, crate::inhalt::t("bericht.titel"), Theme::akzent());
    let mut y = r.y + 54.0;
    // both sides in the colours of the stage above
    let farben = <[Color; 2]>::from(paar_farben(c, res.h, res.a)).map(|x| lesbar(x, Theme::flaeche(), 2.5));
    if res.et { ui.text_center(&crate::tf!("ui.pages.nach_verlaengerung", res.pens.map(|p| crate::tf!("ui.pages.komma_ie", crate::cups::pens_score(p))).unwrap_or_default()), r.x + r.w / 2.0, r.y + 22.0, 15.0, Theme::gold_text()); }
    else if let Some(p) = res.pens { ui.text_center(&crate::tf!("ui.pages.im_elfmeterschiessen_ergebnis", crate::cups::pens_score(p)), r.x + r.w / 2.0, r.y + 22.0, 15.0, Theme::gold_text()); }
    // expected goals from the players' shots (statistik.rs), when the match has statistics
    if !res.stat.is_empty() {
        let (xh, xa) = (res.summe(0, crate::statistik::XG) as f32 / 1000.0, res.summe(1, crate::statistik::XG) as f32 / 1000.0);
        ui.text_center(crate::inhalt::t("ui.stat.xg"), r.x + r.w / 2.0, y, 15.0, Theme::text2());
        ui.text(&format!("{xh:.2}"), r.x + 16.0, y, 17.0, Theme::text());
        ui.text_right(&format!("{xa:.2}"), r.x + r.w - 16.0, y, 17.0, Theme::text());
        let bw = r.w / 2.0 - 90.0;
        let tot = (xh + xa).max(0.01);
        rrect(r.x + r.w / 2.0 - 70.0 - bw * xh / tot, y + 6.0, bw * xh / tot, 6.0, 3.0, farben[0]);
        rrect(r.x + r.w / 2.0 + 70.0, y + 6.0, bw * xa / tot, 6.0, 3.0, farben[1]);
        y += 22.0;
        // the xG over the match in 18 sections of five minutes, both sides cumulated, goals as dots
        let (gx, gw, gh) = (r.x + 16.0, r.w - 32.0, 46.0);
        let kum = |side: u8| -> Vec<f32> { let mut a = 0.0; (0..=18).map(|k| { if k > 0 { a += res.schuesse.iter().filter(|x| x.side == side && ((x.min as usize).saturating_sub(1) / 5).min(17) == k - 1).map(|x| x.xg as f32 / 1000.0).sum::<f32>(); } a }).collect() };
        let (kh, ka) = (kum(0), kum(1));
        let top = kh.last().copied().unwrap_or(0.0).max(ka.last().copied().unwrap_or(0.0)).max(1.0);
        draw_line(gx, y + gh, gx + gw, y + gh, 1.0, alpha(Theme::text(), 0.15));
        draw_line(gx + gw / 2.0, y, gx + gw / 2.0, y + gh, 1.0, alpha(Theme::text(), 0.1));
        for (v, col) in [(&kh, farben[0]), (&ka, farben[1])] {
            for k in 0..18 { draw_line(gx + gw * k as f32 / 18.0, y + gh - gh * v[k] / top, gx + gw * (k + 1) as f32 / 18.0, y + gh - gh * v[k + 1] / top, 2.0, col); }
        }
        for x in res.schuesse.iter().filter(|x| x.aus == crate::statistik::TOR) {
            let v = if x.side == 0 { &kh } else { &ka };
            let k = ((x.min as usize).saturating_sub(1) / 5).min(17) + 1;
            draw_circle(gx + gw * k as f32 / 18.0, y + gh - gh * v[k] / top, 4.0, farben[(x.side != 0) as usize]);
        }
        y += gh + 18.0;
    }
    // did the tactic work? (Konzept Taktik 5.3)
    for (z, ok) in c.taktik_bilanz(res) {
        ui.text(if ok { "+" } else { "–" }, r.x + 16.0, y + 4.0, 16.0, if ok { Theme::gut() } else { Theme::problem() });
        ui.text(&ui.fit(&z, 14.0, r.w - 50.0), r.x + 32.0, y + 4.0, 14.0, Theme::text2());
        y += 20.0;
    }
    if !res.stat.is_empty() { y += 14.0; }
    for (label, hv, av) in [(crate::inhalt::t("beob.stat.schuesse"), res.shots.0 as f32, res.shots.1 as f32), (crate::inhalt::t("ui.pages.aufs_tor"), res.on_target.0 as f32, res.on_target.1 as f32), (crate::inhalt::t("ui.pages.ballbesitz"), res.possession as f32, 100.0 - res.possession as f32)] {
        ui.text_center(label, r.x + r.w / 2.0, y, 15.0, Theme::text2());
        ui.text(&format!("{hv:.0}"), r.x + 16.0, y, 17.0, Theme::text());
        ui.text_right(&format!("{av:.0}"), r.x + r.w - 16.0, y, 17.0, Theme::text());
        let tot = (hv + av).max(1.0);
        let bw = r.w / 2.0 - 90.0;
        rrect(r.x + r.w / 2.0 - 70.0 - bw * hv / tot, y + 6.0, bw * hv / tot, 6.0, 3.0, farben[0]);
        rrect(r.x + r.w / 2.0 + 70.0, y + 6.0, bw * av / tot, 6.0, 3.0, farben[1]);
        y += 34.0;
    }
    let goals: Vec<String> = res.events.iter().filter(|e| e.kind <= 1).map(|e| format!("{}' {}{}", e.min, c.world.players[e.pid].name, if e.kind == 1 { crate::inhalt::t("ui.pages.et") } else if res.standard_tore.iter().any(|x| (x.0, x.1, x.2) == (e.min, e.side, e.pid) && crate::standards::ist_elfmeter(x.3 as usize - 1)) { crate::inhalt::t("ui.std.elfmeter") } else { "" })).collect();
    ui.text(&crate::tf!("ui.pages.tore", if goals.is_empty() { crate::inhalt::t("ui.wort.keine").into() } else { goals.join(", ") }), r.x + 16.0, y + 6.0, 15.0, Theme::text2());
    y += 30.0;
    // the shoot-out in its order, a line a side: green scored, red missed
    for s in 0..2u8 {
        let e: Vec<_> = res.elfer.iter().filter(|x| x.0 == s).collect();
        if e.is_empty() { continue; }
        let mut x = r.x + 16.0;
        ui.text_semi(&c.world.clubs[if s == 0 { res.h } else { res.a }].short, x, y + 2.0, 14.0, Theme::akzent());
        x += 52.0;
        let platz = ((r.x + r.w - 12.0 - x) / e.len() as f32).min(130.0);
        for (_, p, drin) in e {
            draw_circle(x + 5.0, y - 3.0, 4.5, if *drin { Theme::gut() } else { Theme::problem() });
            let n = &c.world.players[*p];
            ui.text(&crate::spielername::passend(ui, n.kurz(), n, 13.0, platz - 18.0), x + 14.0, y + 2.0, 13.0, Theme::text());
            x += platz;
        }
        y += 20.0;
        if s == 1 { y += 8.0; }
    }
    // the standout players as cards in the competition's look, the same as on the TV picture (herausragend.rs)
    let karten = if c.feature("herausragend") { crate::herausragend::auswahl(&crate::herausragend::aus_ergebnis(res)) } else { vec![] }; // roh
    if !karten.is_empty() {
        let wo = c.spiel_von(res).map_or(crate::game::Wo::Liga(c.league()), |t| t.0);
        let (lk, kw) = (wo_look(c, wo), (r.w - 32.0 - 20.0) / 3.0);
        for (i, k) in karten.iter().enumerate() { crate::tv::karte(ui, c, &lk, c.comp_cid(wo), r.x + 16.0 + i as f32 * (kw + 10.0), y, kw, [res.h, res.a][k.seite as usize], k, false); }
        y += crate::tv::KARTE + 12.0;
    }
    if mann_zeile(ui, v, c, res, r.x + 16.0, y - 8.0, r.w - 32.0) { y += 34.0; }
    ui.text_semi(crate::inhalt::t("bericht.noten"), r.x + 16.0, y + 8.0, 16.0, Theme::text());
    let col_w = r.w / 2.0 - 20.0;
    for (k, side) in [res.h, res.a].iter().enumerate() {
        let mut rs: Vec<(usize, f32)> = res.ratings.iter().copied().filter(|(p, _)| { let t = c.world.players[*p].team; t == *side as i32 || res.minutes.iter().any(|m| m.0 == *p) && (if k == 0 { res.xi_h.iter().any(|x| x.1 == *p) } else { res.xi_a.iter().any(|x| x.1 == *p) }) }).collect();
        rs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        rs.dedup_by_key(|x| x.0);
        let x = r.x + 16.0 + k as f32 * (col_w + 10.0);
        ui.text_semi(&c.world.clubs[*side].short, x, y + 34.0, 15.0, Theme::akzent());
        for (j, (p, rt)) in rs.iter().take(14).enumerate() {
            let yy = y + 58.0 + j as f32 * 25.0;
            if yy > r.y + r.h - 10.0 { break; }
            ui.player_photo(x + 9.0, yy - 5.0, 9.0, c.world.players[*p].id, &c.world.players[*p].name);
            let nm = ui.fit(&c.world.players[*p].name, 15.0, col_w - 92.0);
            ui.text(&nm, x + 22.0, yy, 15.0, Theme::text());
            name_link(ui, v, *p, &nm, x + 22.0, yy, 15.0);
            ui.note_pill(x + col_w - 30.0, yy - 5.0, *rt);
        }
    }
}

/// The half-time talk as a card over the ticker or the live view: the score at the break and the tones (keys 1–5).
/// Returns Some(Some(tone)) for a talk, Some(None) for none, None while waiting.
fn halbzeit_karte(ui: &mut Ui, r: Rect, gf: u8, ga: u8, rat: Option<&str>) -> Option<Option<String>> {
    let opts = Career::halbzeit_optionen();
    let hoehe = rat.map_or(0.0, |_| 64.0);
    let r = Rect::new(r.x, r.y, r.w, 92.0 + opts.len() as f32 * 44.0 + 50.0 + hoehe);
    ui.fokus_oben();
    rrect(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, 12.0, Theme::akzent());
    rrect(r.x, r.y, r.w, r.h, 11.0, Theme::flaeche());
    // it lies over other cards: their edges no longer cut its text to "…"
    ui.rahmen.borrow_mut().retain(|x| !x.overlaps(&r));
    ui.rahmen(r);
    ui.title(&crate::tf!("ui.rest3.halbzeit_beim", gf, ga), r.x + 18.0, r.y + 36.0, 26.0, Theme::text());
    // the assistant's advice for the second half (kidenkt.rs): the person decides
    if let Some(t) = rat { ui.text_passend(t, r.x + 18.0, r.y + 60.0, 15.0, r.w - 36.0, 3, Theme::text()); }
    ui.text(crate::inhalt::t("ui.halbzeit.frage"), r.x + 18.0, r.y + 62.0 + hoehe, 16.0, Theme::text2());
    let tasten = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5];
    for (i, (k, w)) in opts.iter().enumerate() {
        let b = Rect::new(r.x + 18.0, r.y + 80.0 + hoehe + i as f32 * 44.0, r.w - 36.0, 38.0);
        if ui.button(b, &format!("{}  {w}", i + 1), false) || is_key_pressed(tasten[i.min(4)]) { return Some(Some(k.clone())); }
    }
    if ui.button(Rect::new(r.x + 18.0, r.y + r.h - 46.0, r.w - 36.0, 34.0), crate::inhalt::t("ui.halbzeit.ohne"), false) { return Some(None); }
    None
}

/// The half-time talk in the FL27 live view: from the break on (Extra::pause) until minute 60, once per match.
fn halbzeit_fl27(ui: &mut Ui, v: &mut View, c: &mut Career, h: usize, a: usize, r: Rect) {
    let Some(m) = v.fl27_ansicht.clone() else { return };
    let key = (c.world.day, h, a);
    if v.halbzeit_fl27 == Some(key) || !v.fl27_extra.pause || m.period > 3 { return; }
    let (gf, ga) = if h == c.own { (m.score[0], m.score[1]) } else { (m.score[1], m.score[0]) };
    let k = Rect::new(r.x + r.w / 2.0 - 320.0, r.y + 140.0, 640.0, 300.0);
    let s = if h == c.own { 0 } else { 1 };
    let kraft: Vec<f32> = v.fl27_extra.plaetze.iter().filter(|p| p.side as usize == s && p.auf && p.pos != 0).filter_map(|p| p.kraft.map(f32::from)).collect();
    let muede = Career::muede_fl27((!kraft.is_empty()).then(|| kraft.iter().sum::<f32>() / kraft.len() as f32));
    let rat = c.halbzeit_rat(&c.pause_lage(c.own, gf as i32 - ga as i32, crate::kidenkt::anteil(m.xg[s], m.xg[1 - s]), muede));
    if let Some(wahl) = halbzeit_karte(ui, k, gf as u8, ga as u8, rat.as_deref()) {
        if let Some(t) = wahl {
            // the numbers for FL27 first: the answer changes morale and trust
            let idx = crate::livespiel::index(c, h, a);
            let elf = |s: usize| m.players.iter().filter(|p| p.side == s && p.on_pitch && !p.sent_off).filter_map(|p| idx.get(&p.id).copied()).collect::<Vec<_>>();
            let w = c.ansprache_fl27(&t, (gf as u8, ga as u8), if h == c.own { a } else { h }, &elf(s), &elf(1 - s));
            let jetzt = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let live = if v.fl27.is_some() { c.ansprache_schreiben(&crate::fl27::sider(), jetzt, &w) } else { Ok(None) };
            let txt = c.halbzeit_antwort(Career::halbzeit_stand(gf as u8, ga as u8), &t);
            match live { Ok(Some(x)) => v.toast(&format!("{txt} {x}"), true), Ok(None) => v.toast(&txt, true), Err(e) => v.toast(&e, false) } // roh
        }
        v.halbzeit_fl27 = Some(key);
    }
}

/// The kit `schritt` further than `nr`; one without a picture (it would be a plain shirt) is passed over while another has one.
fn weiter(liste: &[crate::trikots::Trikot], nr: u8, schritt: u8) -> u8 {
    let n = liste.len() as u8;
    (1..n).map(|i| ((nr as u16 + i as u16 * schritt as u16) % n as u16) as u8).find(|&i| liste[i as usize].textur.is_some()).unwrap_or(if liste[nr as usize].textur.is_some() { nr } else { (nr + schritt) % n })
}
/// The stage of the kick-off page: both clubs' colours and crests, before them a player of each in 3D (else his photo) in the
/// kit chosen for the match, below him the choice of the kit, which only the direct start hands to FL27. `menue`: the menu
/// between them.
fn anpfiff_buehne(ui: &mut Ui, v: &View, c: &mut Career, h: usize, a: usize, r: Rect, menue: Rect) {
    let sp = menue.x - r.x;
    if sp < 150.0 { return; }
    let klubs = [h, a];
    let listen = klubs.map(|k| crate::trikots::von_team(c.world.clubs[k].id));
    let tag = c.today_match().map_or(c.world.day, |t| c.fixture(t).day);
    let wahl = c.trikot_nr(tag);
    let mut nr = [wahl.0, wahl.1];
    for (n, l) in nr.iter_mut().zip(&listen) { *n = (*n).min((l.len() as u8).saturating_sub(1)); }
    // the best with a 3D face, not the player to watch when there is another
    let wer = klubs.map(|k| {
        let elf = if k == c.own { c.current_xi() } else { c.gegner_elf_heute(k) };
        let (alle, star) = (vorzeigbar(c, &elf), schluesselspieler(c, k).first().copied());
        let frei = |p: &usize| Some(*p) != star;
        alle.iter().copied().find(|p| frei(p) && in_3d(c, *p, k as i32)).or_else(|| alle.iter().copied().find(|&p| in_3d(c, p, k as i32))).or_else(|| alle.iter().copied().find(|p| frei(p))).or(alle.first().copied())
    });
    let fuss = 118.0;
    let unten = r.y + r.h - fuss;
    // turned to each other: across they take 0.17 to 0.73 and 0.14 to 0.75 of the picture (figur_bis), a hand or elbow some
    // more towards the menu: the free room is there, and what it is not enough for he moves aside (schub)
    let mass = anpfiff_mass(sp, r.h - fuss - 60.0);
    let gr = mass.0;
    // not under the live view of a match in FL27, which covers them
    let paar: Vec<(usize, i32, f32)> = (0..2).filter_map(|k| Some((wer[k]?, klubs[k] as i32, [28.0, -70.0][k]))).collect();
    let bilder = if v.fl27_ansicht.is_none() && paar.len() == 2 { figuren_einzeln(ui, c, &paar, mass) } else { vec![None, None] };
    for k in 0..2 {
        let cl = c.world.clubs[klubs[k]].clone();
        let b = Rect::new(if k == 0 { r.x } else { r.x + r.w / 2.0 }, r.y, r.w / 2.0, r.h);
        let mitte = if k == 0 { r.x + sp / 2.0 } else { r.x + r.w - sp / 2.0 };
        crate::ui::buehne_kante(b, club_color(c, klubs[k]).0, false);
        let bis = if bilder[k].is_some() { crate::figur::wappen_verlauf(Rect::new(b.x, unten - gr.y, gr.x, gr.y)) } else { (b.y + b.h, b.y + b.h) };
        ui.club_crest_verlauf(mitte, r.y + (r.h - fuss) * 0.45, (sp * 0.42).min((r.h - fuss) * 0.4), cl.id, hex(ui.wappen_farbe(cl.id).unwrap_or(cl.c1)), &cl.short, 0.35, bis);
        let spalte = Rect::new(if k == 0 { r.x } else { menue.x + menue.w }, r.y, sp, unten - r.y);
        if let Some(p) = wer[k] {
            let pl = &c.world.players[p];
            let passt = bilder[k].is_some() && crate::figur::anziehen(pl.id, cl.id, nr[k]);
            match &bilder[k] {
                Some(f) if passt => {
                    let x = mitte - gr.x * [0.49, 0.405][k];
                    let weg = crate::figur::weit(pl.id, cl.id).map_or(0.0, |w| schub(w, x, gr.x, spalte.x + 6.0, spalte.x + sp - 6.0));
                    figur_im(f, Rect::new(x + weg, unten - gr.y, gr.x, gr.y), spalte, 1.0);
                }
                _ => { let g = (sp - 30.0).min(240.0); ui.portraet_oder_figur(Rect::new(mitte - g / 2.0, unten - g, g, g), pl.id, &pl.name); }
            }
        }
        draw_rectangle(spalte.x, unten, sp, fuss - if Theme::oled() { 3.0 } else { 0.0 }, alpha(BLACK, 0.45));
        if let Some(p) = wer[k] { ui.title_center(&ui.fit(c.world.players[p].kurz(), 22.0, sp - 20.0), mitte, unten + 26.0, 22.0, WHITE); }
        let liste = &listen[k];
        if !crate::fl27::TRIKOTWAHL || !c.direktstart || !c.fl27_bestaetigt || liste.is_empty() { continue; }
        ui.trikot(Rect::new(mitte - 34.0, unten + 34.0, 68.0, 76.0), &liste[nr[k] as usize]);
        ui.text_center(&format!("{}/{}", nr[k] + 1, liste.len()), mitte + 62.0, unten + 104.0, 13.0, WHITE);
        if liste.len() > 1 && v.fl27.is_none() {
            let n = liste.len() as u8;
            let alt = nr[k];
            if ui.button(Rect::new(mitte - 84.0, unten + 52.0, 36.0, 36.0), "<", false) { nr[k] = weiter(liste, nr[k], n - 1); } // roh
            if ui.button(Rect::new(mitte + 48.0, unten + 52.0, 36.0, 36.0), ">", false) { nr[k] = weiter(liste, nr[k], 1); } // roh
            if alt != nr[k] { c.trikotwahl = Some((tag, nr[0], nr[1])); }
        }
    }
}

/// The view into the ground in the free room `r` of the kick-off menu: its picture and name, how full it gets, whose fans
/// come along, the mood, kick-off and weather.
fn stadionblick(ui: &mut Ui, v: &View, c: &Career, r: Rect) {
    let t = crate::inhalt::t;
    let Some(m) = c.today_match() else { return };
    if r.h < 120.0 || v.fl27_ansicht.is_some() { return; }
    let f = c.fixture(m);
    let hc = &c.world.clubs[f.h];
    let (heim, neutral) = (f.h == c.own, matches!(m.0, Wo::Pokal(k) if c.world.cups[k].fx[m.1].neutral));
    let rd = crate::realdaten::verein(&hc.name);
    let zeilen = 5.0;
    let bh = (r.h - zeilen * 25.0 - 34.0).clamp(56.0, r.w * 0.5);
    let b = Rect::new(r.x, r.y, r.w, bh);
    crate::ui::buehne(b, club_color(c, f.h).0);
    if !neutral { ui.stadion_bild(b, hc.id, &hc.name); }
    // opaque: the pictures carry a caption there
    draw_rectangle(b.x, b.y + b.h - 50.0, b.w, 50.0, BLACK);
    let name = if neutral { t("ui.weg.neutral").to_string() } else { rd.map(|x| x.stadion.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| crate::tf!("ui.vorlauf.stadion_von", hc.name.clone())) };
    ui.title(&ui.fit(&name, 22.0, b.w - 24.0), b.x + 12.0, b.y + b.h - 25.0, 22.0, WHITE);
    let ort = if neutral { String::new() } else { rd.map(|x| crate::realdaten::ort(x).to_string()).unwrap_or_default() };
    let wann = format!("{} · {}", date::long(c.world.season, f.day), crate::ligaregeln::zeit_text(f.zeit)); // roh
    ui.text(&ui.fit(&[ort, wann].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "), 14.0, b.w - 24.0), b.x + 12.0, b.y + b.h - 8.0, 14.0, alpha(WHITE, 0.9)); // roh
    let mut y = b.y + b.h + 24.0;
    let zahl = |n: u32| crate::world::ganzzahl(n);
    let mut zeile = |ui: &Ui, titel: &str, wert: &str, farbe: Color| {
        let wert = ui.fit(wert, 15.0, r.w * 0.62);
        ui.text_right(&wert, r.x + r.w, y, 15.0, farbe);
        ui.text(&ui.fit(titel, 15.0, r.w - ui.measure(&wert, 15.0) - 14.0), r.x, y, 15.0, Theme::text2());
        y += 25.0;
    };
    if let Some(x) = c.besuch_heute() {
        let voll = x.zuschauer as f32 / x.plaetze.max(1) as f32;
        zeile(ui, t("ui.weg.zuschauer"), &crate::tf!("ui.weg.von_plaetzen", zahl(x.zuschauer), zahl(x.plaetze)), Theme::text());
        zeile(ui, t("ui.weg.auslastung"), &if x.voll { crate::tf!("ui.weg.ausverkauft", format!("{:.0}", voll * 100.0)) } else { format!("{:.0} %", voll * 100.0) }, if x.voll { Theme::gold() } else { Theme::text() });
        if let Some(g) = x.gaeste { zeile(ui, t(if heim { "ui.weg.gaeste" } else { "ui.weg.eigene_fans" }), &zahl(g), Theme::text()); }
        let derby = c.world.derby(f.h, f.a).is_some();
        let stufe = if derby && voll > 0.8 || voll >= 0.97 { "kessel" } else if voll >= 0.8 { "laut" } else if voll >= 0.55 { "gut" } else { "ruhig" }; // roh
        zeile(ui, t("ui.weg.stimmung"), t(&format!("ui.weg.stimmung.{stufe}")), if derby { Theme::gold() } else { Theme::text() });
    } else { zeile(ui, t("ui.weg.zuschauer"), t("ui.weg.testspiel"), Theme::text2()); }
    if let Some(w) = c.wetter_zeile(&f) { ui.text_passend(w, r.x, y, 14.0, r.w, 2, Theme::text2()); }
}

const STUFEN: [u8; 7] = [0, 5, 8, 10, 15, 20, 30];
/// The kick-off choices in one row of `r` (Fabian 26.11., 3.12.: each optional, its first entry leaves it as now and
/// FL27's match menu can still change it): match length, weather, time of day, difficulty. Shared with the sandbox.
pub(super) fn anpfiff_felder(c: &Career, r: Rect) -> Vec<Auswahl> {
    let t = crate::inhalt::t;
    let fw = (r.w - 24.0) / 4.0;
    let feld = |k: usize| Rect::new(r.x + k as f32 * (fw + 8.0), r.y, fw, r.h);
    let mut v = vec![
        Auswahl { r: feld(0), titel: t("ui.fl27.spielminuten").into(), items: minuten_namen(), sel: STUFEN.iter().position(|&m| m == c.spielminuten).unwrap_or(0) },
        Auswahl { r: feld(1), titel: t("ui.fl27.wetter").into(), items: ["ui.fl27.wetter_real", "ui.fl27.sonnig", "ui.fl27.bewoelkt", "ui.fl27.regen", "ui.fl27.schnee", "ui.fl27.sk_spiel"].iter().map(|k| t(k).to_string()).collect(), sel: c.wetter_wahl as usize },
        Auswahl { r: feld(2), titel: t("ui.fl27.tageszeit").into(), items: ["ui.fl27.tageszeit_anstoss", "ui.fl27.tag", "ui.fl27.nacht", "ui.fl27.sk_spiel"].iter().map(|k| t(k).to_string()).collect(), sel: c.tageszeit_wahl as usize },
        Auswahl { r: feld(3), titel: t("ui.fl27.schwierigkeit").into(), items: stufen_namen(), sel: c.schwierigkeit as usize },
    ];
    // fixed at the career start: only the chosen entry, marked as fixed
    for (f, an) in [(0, c.spielminuten > 0), (3, c.schwierigkeit > 0)] {
        if c.anpfiff_fest && an { let a = &mut v[f]; a.items = vec![crate::tf!("ui.fl27.fest", a.items[a.sel])]; a.sel = 0; }
    }
    v
}
/// The match length entries (first: as set in FL27).
pub fn minuten_namen() -> Vec<String> {
    STUFEN.iter().map(|&m| if m == 0 { crate::inhalt::t("ui.fl27.spielminuten_spiel").to_string() } else { crate::tf!("ui.fl27.min", m) }).collect()
}
/// The difficulty entries (first: as set in FL27).
pub fn stufen_namen() -> Vec<String> {
    std::iter::once("ui.fl27.sk_spiel".to_string()).chain((0..7).map(|i| format!("ui.fl27.sk{i}"))).map(|k| crate::inhalt::t(&k).to_string()).collect()
}
/// Minutes of match length entry `i`.
pub fn minuten_stufe(i: usize) -> u8 { STUFEN.get(i).copied().unwrap_or(0) }
/// Entry `i` of field `f` of anpfiff_felder chosen.
pub(super) fn anpfiff_setzen(c: &mut Career, f: usize, i: usize) {
    if c.anpfiff_fest && (f == 0 && c.spielminuten > 0 || f == 3 && c.schwierigkeit > 0) { return; }
    match f { 0 => c.spielminuten = STUFEN[i], 1 => c.wetter_wahl = i as u8, 2 => c.tageszeit_wahl = i as u8, _ => c.schwierigkeit = i as u8 }
}
#[cfg(test)]
mod vorlauf_t {
    use super::*;
    #[test]
    fn trikot_ohne_bild_wird_uebersprungen() {
        let k = |bild: bool| crate::trikots::Trikot { name: String::new(), farben: [0; 4], textur: bild.then(|| crate::fl27::Quelle::Datei("x".into())) };
        let l = [k(true), k(true), k(false)];
        assert_eq!((weiter(&l, 1, 1), weiter(&l, 0, 2)), (0, 1));
        assert_eq!(weiter(&[k(true), k(false)], 0, 1), 0);
        assert_eq!(weiter(&[k(false), k(false)], 0, 1), 1);
    }
    /// Discord 31.12. (Carabao Cup, 2.5.0): "To the match" crashed when another tie of the round had an amateur club, as
    /// cups have them where the world lacks a country's lower leagues.
    #[test]
    fn andere_spiele_mit_amateurvereinen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let w = &c.world;
        let echt = |x: &crate::cups::CupFx| !w.ist_amateur(x.f.h) && !w.ist_amateur(x.f.a);
        // our tie is against a club of the world, another of the same round and day has an amateur club
        let (k, i) = w.cups.iter().enumerate().filter(|(_, k)| k.kind == 0).find_map(|(k, cup)| cup.fx.iter().position(|x| x.f.hg < 0 && echt(x) && cup.fx.iter().any(|y| !echt(y) && (y.stage, y.leg, y.f.day) == (x.stage, x.leg, x.f.day))).map(|i| (k, i))).expect("a cup round with amateur clubs");
        let f = c.world.cups[k].fx[i].f;
        c.own = f.h;
        c.world.day = f.day;
        for l in &mut c.world.leagues { l.fixtures.retain(|x| x.day != f.day); }
        assert!(matches!(c.today_match(), Some((Wo::Pokal(x), y)) if (x, y) == (k, i)));
        let alle = runde(&c);
        assert!(alle.iter().any(|x| c.world.ist_amateur(x.h) || c.world.ist_amateur(x.a)));
        for x in &alle { assert!(runde_klubs(&c, x).iter().all(|k| !k.name.is_empty())); }
    }
    /// A keeper is the player to watch only when he is clearly the best; an outfield player with a 3D face goes before one without.
    #[test]
    fn im_blick_feldspieler_in_3d() {
        let f = |st: [f32; 3], tw: usize, d3: [bool; 3]| im_blick(vec![0, 1, 2], |p| st[p], |p| p == tw, |p| d3[p]);
        assert_eq!(f([80.0, 79.0, 78.0], 9, [true; 3]), [0, 1, 2]);
        assert_eq!(f([80.0, 79.0, 78.0], 0, [true; 3]), [1, 0, 2]);
        assert_eq!(f([80.0, 79.0, 78.0], 0, [true, false, true]), [2, 0, 1]);
        assert_eq!(f([80.0, 79.0, 78.0], 0, [false; 3]), [1, 0, 2]);
        assert_eq!(f([85.0, 79.0, 78.0], 0, [true; 3]), [0, 1, 2], "clearly the best");
        assert_eq!(f([80.0, 79.0, 78.0], 9, [false, false, true]), [2, 0, 1]);
        assert_eq!(f([80.0, 79.0, 78.0], 9, [false; 3]), [0, 1, 2]);
        assert_eq!(f([80.0, 79.0, 70.0], 1, [false, true, true]), [0, 1, 2], "no keeper instead of him");
    }
    /// At the kick-off he only moves when a hand or elbow would be cut off, and just far enough.
    #[test]
    fn haende_bleiben_am_anpfiff_im_bild() {
        assert_eq!(schub((0.2, 0.8), 0.0, 100.0, 10.0, 90.0), 0.0);
        assert!((schub((0.2, 0.95), 0.0, 100.0, 10.0, 90.0) + 5.0).abs() < 0.001, "a hand at the right");
        assert!((schub((0.05, 0.7), 0.0, 100.0, 10.0, 90.0) - 5.0).abs() < 0.001, "an elbow at the left");
        assert!(schub((0.0, 1.0), 0.0, 100.0, 10.0, 90.0).abs() < 0.001, "too wide: in the middle");
    }
    /// The values shown fit the position, a keeper's are his own; the chances add up, and what our scouts do not know is not shown.
    #[test]
    fn werte_und_chancen_vor_dem_spiel() {
        for pos in crate::pesdb::POS { assert_eq!(kernwerte(pos).iter().all(|&i| i >= 20), *pos == *"GK", "{pos}"); } // roh
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        while c.today_match().is_none() { c.end_day().unwrap(); }
        let f = c.fixture(c.today_match().unwrap());
        let ((x, y, z), ..) = chancen(&c, f.h, f.a);
        assert!((x + y + z - 1.0).abs() < 0.001 && x > 0.0 && y > 0.0 && z > 0.0);
        let opp = if f.h == c.own { f.a } else { f.h };
        let vor = schluesselspieler(&c, opp);
        assert_eq!(vor.len(), 3);
        // two voices, each time
        for _ in 0..8 { let v = c.duell_stimmen(f.h, f.a, 80.0, 80.0, vor[0], vor[1]); assert!(v.len() == 2 && v.iter().all(|t| !t.is_empty() && !t.contains('%')), "{v:?}"); }
    }
}
#[cfg(test)]
mod druck_t {
    /// No arrows before anybody has played; on the second matchday the club that jumps to the top has one, always the same.
    #[test]
    fn pfeile_flackern_nicht() {
        let mut w = crate::world::testwelt(7);
        w.day = 0;
        let nichts = super::bewegung(&w, 0, &w.table(0));
        assert!(!nichts.is_empty() && nichts.iter().all(|&d| d == 0), "{nichts:?}");
        for f in w.leagues[0].fixtures.iter_mut() { f.hg = -1; f.ag = -1; }
        let tage: Vec<u32> = { let mut t: Vec<u32> = w.leagues[0].fixtures.iter().map(|f| f.day).collect(); t.sort_unstable(); t.dedup(); t };
        for f in w.leagues[0].fixtures.iter_mut().filter(|f| f.day <= tage[1]) { f.hg = 1; f.ag = 1; }
        w.day = tage[1];
        let tab = w.table(0);
        let erste = super::bewegung(&w, 0, &tab);
        for _ in 0..20 { assert_eq!(super::bewegung(&w, 0, &tab), erste); }
    }
    /// The chart leans to the side with the chance around that minute and stays flat where nothing happened.
    #[test]
    fn druck_zeigt_die_seite_mit_der_chance() {
        let s = |min: u8, side: u8, xg: u16| crate::statistik::Schuss { min, side, pid: 0, xg, aus: 0, art: 0, vor: None };
        let (a, b) = (s(10, 0, 300), s(60, 1, 900));
        let v = super::druck(&[&a, &b], 70);
        assert_eq!(v.len(), 70);
        assert!(v[9] > 0.5 && v[59] < -0.9 && v[30] == 0.0);
    }
}
