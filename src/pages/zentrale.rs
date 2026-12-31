use super::*;

/// The head of a block without a card: title and a line; the text starts 46 below its top.
fn blockkopf(ui: &Ui, r: Rect, titel: &str) {
    ui.rahmen(Rect::new(r.x, r.y, r.w + 12.0, r.h));
    let g = (21.0 * r.w / ui.measure_title(titel, 21.0).max(1.0)).clamp(14.0, 21.0);
    ui.title(titel, r.x, r.y + 20.0, g, Theme::text());
    draw_rectangle(r.x, r.y + 32.0, r.w, 1.0, Theme::linie());
}
/// Saisonreise (Maßnahme 2): the stages of the season on a band, today's marker, the season goal as a bar.
fn saisonreise(ui: &mut Ui, c: &Career, r: Rect) {
    let (etappen, letzt, (ziel, platz, teams)) = c.saisonreise();
    // season goal: full when the place is reached, else how far up the table there is still to go
    let anteil = if platz <= ziel { 1.0 } else { (teams.saturating_sub(platz)) as f32 / (teams.saturating_sub(ziel)).max(1) as f32 };
    let col = if anteil >= 1.0 { Theme::gut() } else if anteil >= 0.6 { Theme::achtung() } else { Theme::problem() };
    let zt = crate::tf!("ui.reise.ziel", ziel, platz);
    let zw = ui.measure_semi(&zt, 15.0).max(120.0);
    let zx = r.x + r.w - zw;
    ui.text_semi(&zt, zx, r.y + 30.0, 15.0, Theme::text());
    rrect(zx, r.y + 40.0, zw, 6.0, 3.0, Theme::ueberlagerung());
    rrect(zx, r.y + 40.0, zw * anteil.clamp(0.02, 1.0), 6.0, 3.0, col);
    let (bx, bw, by) = (r.x, r.w - zw - 40.0, r.y + 33.0);
    let pos = |d: u32| bx + bw * (d.min(letzt) as f32 / letzt as f32);
    rrect(bx, by - 3.0, bw, 6.0, 3.0, Theme::ueberlagerung());
    rrect(bx, by - 3.0, pos(c.world.day) - bx, 6.0, 3.0, Theme::haupt());
    for (k, (key, tag)) in etappen.iter().enumerate() {
        let x = pos(*tag);
        let erreicht = c.world.day >= *tag;
        draw_rectangle(x - 1.0, by - 7.0, 2.0, 14.0, if erreicht { Theme::haupt() } else { Theme::text2() });
        // labels alternate above and below the band so neighbours never overlap
        let ly = if k % 2 == 0 { by + 23.0 } else { by - 13.0 };
        let l = crate::inhalt::t(key);
        let lw = ui.measure(l, 13.0);
        ui.text(l, (x - lw / 2.0).clamp(r.x, (r.x + bw - lw).max(r.x)), ly, 13.0, if erreicht { Theme::text() } else { Theme::text2() });
    }
    let hx = pos(c.world.day);
    draw_circle(hx, by, 9.0, Theme::haupt());
    draw_circle(hx, by, 5.0, on(Theme::haupt()));
}
/// Geführte erste Woche (Maßnahme 9): five steps with ticks, the count, and a button to hide it.
fn erste_woche_karte(ui: &mut Ui, c: &mut Career, r: Rect) {
    let n = c.erste_woche.iter().filter(|x| **x).count();
    blockkopf(ui, r, &crate::tf!("profil.kurz_text", crate::inhalt::t("ui.woche.titel"), crate::tf!("ui.woche.stand", n)));
    let zh = ((r.h - 82.0) / 5.0).clamp(16.0, 26.0);
    for (i, key) in crate::spielgefuehl::SCHRITTE.iter().enumerate() {
        let y = r.y + 54.0 + i as f32 * zh;
        let fertig = c.erste_woche[i];
        if fertig { draw_circle(r.x + 6.0, y - 5.0, 4.5, Theme::gut()); } else { draw_circle_lines(r.x + 6.0, y - 5.0, 4.5, 1.2, Theme::gedaempft()); }
        ui.text(&ui.fit(crate::inhalt::t(key), 14.0, r.w - 24.0), r.x + 20.0, y, 14.0, if fertig { Theme::gedaempft() } else { Theme::text() });
    }
    if ui.button(Rect::new(r.x + r.w - 110.0, r.y + r.h - 28.0, 110.0, 26.0), crate::inhalt::t("ui.woche.aus"), false) { c.erste_woche_aus = true; }
}

/// The start page of the office (Fabian 01.12.: hub and overview in one): the next match on a stage in both clubs'
/// colours, below it what has to be done and the club, table, form, scorers and fixtures, at the bottom the season.
pub(super) fn zentrale(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let hb = (hoehe() * 0.33).clamp(236.0, 330.0);
    naechstes_spiel(ui, v, c, Rect::new(leiste_breite(), KOPF_H, breite() - leiste_breite(), hb));
    let (x, y, b) = (x0() + 4.0, KOPF_H + hb + 18.0, cbreite());
    let uy = hoehe() - 76.0;
    let h = uy - y - 10.0;
    let luft = 32.0;
    let bb = b - 3.0 * luft;
    let sp = [bb * 0.30, bb * 0.248, bb * 0.216, bb * 0.236];
    let xs = [x, x + sp[0] + luft, x + sp[0] + sp[1] + 2.0 * luft, x + sp[0] + sp[1] + sp[2] + 3.0 * luft];
    let h2 = if c.erste_woche_offen() { 178.0f32.min(h * 0.46) } else { 138.0 };
    ansteht(ui, v, c, Rect::new(xs[0], y, sp[0], h - h2 - 12.0));
    let r2 = Rect::new(xs[0], y + h - h2, sp[0], h2);
    if c.erste_woche_offen() { erste_woche_karte(ui, c, r2); } else { verein_karte(ui, v, c, r2); }
    crate::schriften::mit(wo_look(c, Wo::Liga(c.league())).schrift, || tabelle_karte(ui, v, c, Rect::new(xs[1], y, sp[1], h)));
    form_karte(ui, v, c, Rect::new(xs[2], y, sp[2], h));
    let ht = (h - 14.0) * 0.5;
    torjaeger_karte(ui, v, c, Rect::new(xs[3], y, sp[3], ht));
    termine_karte(ui, v, c, Rect::new(xs[3], y + ht + 14.0, sp[3], ht));
    draw_rectangle(x, uy, b, 1.0, Theme::linie());
    let lw = managerfoto(ui, v, c, Rect::new(x, uy + 10.0, 54.0, 54.0));
    saisonreise(ui, c, Rect::new(x + lw + 26.0, uy + 4.0, b - lw - 26.0, 66.0));
}

/// Who of a club's eleven may stand on the stage of the next match, the best (as shown) first: only those who can play,
/// a goalkeeper after everybody else.
pub(super) fn vorzeigbar(c: &Career, elf: &[(String, usize, f32)]) -> Vec<usize> {
    let mut v: Vec<usize> = elf.iter().map(|x| x.1).filter(|&p| c.world.verfuegbar(p)).collect();
    v.sort_by_key(|&p| (c.world.players[p].pos == crate::id("GK"), std::cmp::Reverse(c.staerke_schluessel(p))));
    v
}
/// The first of each side with a 3D face, None for a side that has nobody.
fn duell(c: &Career, seiten: &[Vec<usize>; 2], hat: impl Fn(u32) -> bool) -> [Option<usize>; 2] {
    seiten.each_ref().map(|s| s.iter().copied().find(|&p| hat(c.world.players[p].id)))
}
/// What `seiten` were worked out for: the world, season, day, both clubs with their squads, our line-up and its slots.
type Stand = ([usize; 6], [Vec<usize>; 3], [&'static str; 11]);
#[derive(Default)]
struct Szene { stand: Option<Stand>, seiten: [Vec<usize>; 2], wer: [Option<usize>; 2], ab: f32, seit: Option<f32>, zuletzt: f32 }
/// How large a player stands on his half `halb` wide of the stage of the next match (1: usual), so his club's name and form
/// keep their room between him and the circle, and his picture there. A narrow window shows him smaller, never without him.
pub(super) fn szene_mass(halb: f32, k: f32) -> (f32, (Vec2, f32)) {
    let s = ((halb - 176.0 * k - 170.0) / (374.0 * k)).clamp(0.5, 1.0);
    (s, figur_bis(518.0 * k * s, (330.0 + 13.0 * s) * k))
}
/// Both clubs' players in 3D for the stage of `h` against `a`, and how far the change to them is (0 to 1; it starts anew
/// when they were away). A side without a 3D face has none. None: the view with both crests (switch off, nobody in 3D, still
/// being read).
fn szene(ui: &Ui, c: &Career, h: usize, a: usize, mass: (Vec2, f32)) -> Option<([Option<Texture2D>; 2], f32)> {
    thread_local! { static SZENE: std::cell::RefCell<Szene> = std::cell::RefCell::new(Szene::default()); }
    if !c.feature("figur_3d") { return None; } // roh
    SZENE.with_borrow_mut(|s| {
        let w = &c.world;
        let stand = ([w.clubs.as_ptr() as usize, w.season as usize, w.day as usize, c.own, h, a], [w.clubs[h].squad.clone(), w.clubs[a].squad.clone(), c.xi.clone()], c.eigene_slots());
        if s.stand.as_ref() != Some(&stand) {
            s.seiten = [h, a].map(|x| vorzeigbar(c, &if x == c.own { c.current_xi() } else { c.gegner_elf_heute(x) }));
            s.stand = Some(stand);
        }
        let sider = crate::fl27::sider();
        let wer = duell(c, &s.seiten, |id| crate::figur::hat(&sider, id));
        if s.wer != wer || ui.time - s.zuletzt > 0.3 { (s.wer, s.ab, s.seit) = (wer, ui.time, None); }
        s.zuletzt = ui.time;
        let da: Vec<(usize, (usize, i32, f32))> = (0..2).filter_map(|k| Some((k, (wer[k]?, [h, a][k] as i32, [28.0, -70.0][k])))).collect();
        let mut bilder = [None, None];
        for (&(k, _), b) in da.iter().zip(figuren_einzeln(ui, c, &da.iter().map(|x| x.1).collect::<Vec<_>>(), mass)) { bilder[k] = b; }
        let n = bilder.iter().flatten().count();
        // both appear together; one that cannot be loaded does not hold up the other for long
        if n == 0 || n < da.len() && s.seit.is_none() && ui.time - s.ab < 4.0 { return None; }
        let seit = *s.seit.get_or_insert(ui.time);
        Some((bilder, ((ui.time - seit) / 0.5).clamp(0.0, 1.0)))
    })
}

/// The next match: crests, form, competition and kick-off, the way to the line-up or the match.
fn naechstes_spiel(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect) {
    let Some((wo, f)) = c.own_fixtures().into_iter().find(|x| x.1.hg < 0 && x.1.day >= c.world.day) else {
        buehne(r, club_color(c, c.own).0);
        let cl = &c.world.clubs[c.own];
        buehnen_wappen(ui, r.x + r.w / 2.0, r.y + r.h * 0.38, r.h * 0.24, cl, club_color(c, c.own).0);
        ui.text_center(&ui.fit(crate::inhalt::t("ui.pages.die_saison_ist_gespielt_die"), 20.0, r.w - 80.0), r.x + r.w / 2.0, r.y + r.h * 0.8, 20.0, WHITE);
        return;
    };
    let k = r.h / 330.0;
    // a player of each side in front of his crest, where names and form keep their room between them and the circle: the
    // view without them fades out first, then this one in
    let (gross, mass) = szene_mass(r.w / 2.0, k);
    let szene = szene(ui, c, f.h, f.a, mass);
    let blende = szene.as_ref().map_or(1.0, |s| (2.0 * s.1 - 1.0).abs());
    let szene = szene.filter(|s| s.1 >= 0.5).map(|s| s.0);
    let in_3d = [0, 1].map(|s| szene.as_ref().is_some_and(|b| b[s].is_some()).then_some(gross));
    paarung(ui, c, r, f.h, f.a, false, in_3d, blende);
    if let Some(b) = &szene {
        let (gr, g) = (mass.0, k * gross);
        for (b, x) in b.iter().zip([r.x - 24.0 * g, r.x + r.w + 118.0 * g - gr.x]) { if let Some(b) = b { figur_im(b, Rect::new(x, r.y - 13.0 * g, gr.x, gr.y), r, blende); } }
    }
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let tab = c.world.table(c.league());
    // both names and the kick-off in the font of the match's competition
    let schrift = wo_look(c, wo).schrift;
    crate::schriften::mit(schrift, || for (heim, club) in [(true, f.h), (false, f.a)] {
        // name, place and form between the crest and the circle
        let cl = &c.world.clubs[club];
        let rand = in_3d[!heim as usize].map_or(40.0 + 200.0 * k, |g| 374.0 * k * g);
        let platz = r.w / 2.0 - 176.0 * k - rand;
        let g = (52.0 * k * platz / ui.measure_kursiv(&cl.name, 52.0 * k).max(1.0)).min(52.0 * k);
        // a long name in two lines instead of tiny
        let zeilen: Vec<String> = match cl.name.split_once(' ') { Some((a, b)) if g < 34.0 * k => vec![a.into(), b.into()], _ => vec![cl.name.clone()] };
        let g = zeilen.iter().map(|z| 52.0 * k * platz / ui.measure_kursiv(z, 52.0 * k).max(1.0)).fold(52.0 * k, f32::min).min(if zeilen.len() > 1 { 40.0 * k } else { 99.0 });
        let setzen = |b: f32| if heim { r.x + rand } else { r.x + r.w - rand - b };
        for (i, z) in zeilen.iter().enumerate() { ui.kursiv(z, setzen(ui.measure_kursiv(z, g)), cy + 4.0 * k - (zeilen.len() - 1 - i) as f32 * g * 0.95, g, alpha(WHITE, blende)); }
        if let Some(i) = tab.iter().position(|x| x.club == club && x.p > 0) {
            let t = format!("{} · {} {}", crate::tf!("ui.verein.chip_platz", i + 1), tab[i].pts, crate::inhalt::t("ui.post.punkte")); // roh
            ui.text(&t, setzen(ui.measure(&t, 16.0)), cy + 32.0 * k, 16.0, alpha(WHITE, 0.9 * blende));
            form_squares_blass(ui, setzen(tab[i].form.len() as f32 * 26.0 - 4.0), cy + 46.0 * k, &tab[i].form, blende);
        }
    });
    // competition logo and "Bundesliga, Spieltag 2" in the circle (Fabian 26.11.)
    let comp = match wo {
        Wo::Liga(_) => format!("{} {}", c.comp_name((wo, 0)), crate::tf!("wettbewerbe.spieltag", c.own_fixtures().iter().filter(|x| x.0 == wo && x.1.day <= f.day).count())),
        Wo::Pokal(k) => c.world.cups[k].fx.iter().position(|x| x.f.day == f.day && x.f.h == f.h && x.f.a == f.a).map(|i| c.comp_name((wo, i))).unwrap_or_else(|| c.world.cups[k].name.clone()),
    };
    ui.wettbewerb_logo_auf(cx, cy - 108.0 * k, 22.0 * k, c.comp_cid(wo), Some(wo_look(c, wo).c1));
    let mitte = |ui: &Ui, t: &str, y: f32, g: f32, platz: f32| { let g = (g * platz * k / ui.measure(t, g).max(1.0)).clamp(11.0, g); ui.text_center(&ui.fit(t, g, platz * k), cx, y, g, WHITE); };
    mitte(ui, &comp, cy - 62.0 * k, 16.0, 260.0);
    let zeit = crate::ligaregeln::zeit_text(f.zeit).to_string();
    crate::schriften::mit(schrift, || {
        let g = (88.0 * k * 250.0 * k / ui.measure_kursiv(&zeit, 88.0 * k).max(1.0)).min(88.0 * k);
        ui.kursiv(&zeit, cx - ui.measure_kursiv(&zeit, g) / 2.0, cy + 14.0 * k, g, WHITE);
    });
    let when = if f.day == c.world.day { crate::inhalt::t("ui.wort.heute").to_string() } else { crate::tf!("zentrale.in_tagen.viele", f.day.saturating_sub(c.world.day)) };
    mitte(ui, &format!("{} · {when}", date::long(c.world.season, f.day)), cy + 40.0 * k, 16.0, 280.0); // roh
    let heute = c.today_match().is_some();
    let label = crate::inhalt::t(if heute { "pm.zum_spiel" } else { "ui.pages.elf_vorbereiten" });
    let bw = (ui.measure_semi(label, 17.0) + 40.0).min(250.0 * k);
    if ui.button_buehne(Rect::new(cx - bw / 2.0, cy + 58.0 * k, bw, 42.0 * k), label, true) { if heute { zum_spiel(v, c); } else { v.go(Page::Aufstellung); } }
}

/// What waits: first the one thing to do now with its reason, then the open matters, last the assistant's view.
fn ansteht(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect) {
    blockkopf(ui, r, crate::inhalt::t("ui.pages.aufgaben_des_tages"));
    let w = c.was_jetzt();
    let farbe = if w.vorrang { Theme::problem() } else { Theme::akzent() };
    let ra = Rect::new(r.x, r.y + 34.0, r.w + 12.0, r.h - 34.0);
    let s = bereich(ui, v, ra);
    let mut y = r.y + 40.0 - s;
    let kw = if w.knopf.is_empty() { 0.0 } else { (ui.measure_semi(&w.knopf, 16.0) + 28.0).clamp(80.0, r.w * 0.42) };
    draw_rectangle(r.x, y + 4.0, 4.0, 46.0, farbe);
    let frist = if w.frist.is_empty() { String::new() } else { format!(" · {}", w.frist) }; // roh
    let tw = r.w - kw - 30.0;
    ui.text_semi(&ui.fit(&format!("{}{frist}", w.titel), 17.0, tw), r.x + 16.0, y + 18.0, 17.0, Theme::text());
    let ende = ui.paragraph(&w.grund, r.x + 16.0, y + 37.0, 14.0, tw, Theme::text2());
    if !w.knopf.is_empty() && ui.button(Rect::new(r.x + r.w - kw, y + 9.0, kw, 36.0), &w.knopf, w.vorrang) {
        if let Some(p) = w.ziel { v.go(p); }
        if let Some(i) = w.msg { v.sel_msg = c.inbox.get(i).map(|m| m.id); }
    }
    y = (y + 58.0).max(ende - 4.0);
    let mut tasks: Vec<(String, Page, Color)> = vec![];
    if c.fired { tasks.push((crate::inhalt::t("ui.pages.du_bist_ohne_verein_angebote").into(), Page::Posteingang, Theme::problem())); }
    if c.today_match().is_some() { tasks.push((crate::inhalt::t("ui.pages.heute_ist_spieltag").into(), Page::Spieltag, Theme::wahl())); }
    if c.press.is_some() { tasks.push((crate::inhalt::t(if c.me.sendung_aktiv.is_some() { "ui.sendung.wartet" } else { "vorbereitung.pk_offen" }).into(), Page::Presse, hex(0x38bdf8))); }
    let dec = c.open_decisions();
    if dec > 0 { tasks.push((crate::tf!("ui.pages.entscheidungen_im_posteingang", dec), Page::Posteingang, Theme::achtung())); }
    let negs = c.negs.iter().filter(|n| n.am_zug()).count();
    if negs > 0 { tasks.push((crate::tf!("ui.pages.verhandlungen_warten_auf_dein_angebot", negs), Page::Verhandlungen, hex(0xfb923c))); }
    let sad = c.squad().iter().filter(|&&p| c.world.players[p].morale < 40.0).count();
    if sad > 0 { tasks.push((crate::tf!("ui.pages.spieler_sind_unzufrieden", sad), Page::Kabine, hex(0xa78bfa))); }
    let inj = c.squad().iter().filter(|&&p| c.world.players[p].inj > 0).count();
    if inj > 0 { tasks.push((crate::tf!("ui.pages.spieler_fallen_verletzt_aus", inj), Page::Medizin, hex(0xf472b6))); }
    // the first row already says it
    tasks.retain(|x| Some(x.1) != w.ziel);
    for (t, pg, col) in &tasks {
        let rr = Rect::new(r.x, y, r.w, 36.0);
        draw_rectangle(rr.x, rr.y, rr.w, 1.0, Theme::linie());
        if ui.hover(rr) { rrect(rr.x, rr.y + 2.0, rr.w, rr.h - 3.0, 4.0, Theme::erhoehung()); }
        draw_rectangle(rr.x, rr.y + 7.0, 4.0, rr.h - 13.0, Theme::marke(*col));
        ui.text_semi(&ui.fit(t, 16.0, rr.w - 44.0), rr.x + 16.0, rr.y + 24.0, 16.0, Theme::text());
        ui.text_right("›", rr.x + rr.w - 4.0, rr.y + 25.0, 20.0, Theme::text2());
        if ui.hit(rr) { v.go(*pg); }
        y += 36.0;
    }
    let co = format!("{}: {}", c.co_name, c.co_opinion()); // roh
    draw_rectangle(r.x, y, r.w, 1.0, Theme::linie());
    y = ui.paragraph(&co, r.x + 16.0, y + 22.0, 14.0, r.w - 24.0, Theme::text2());
    bereich_ende(ra, s, y);
}

/// One player row of a card: photo, position, name, value. `i`: the row in a competition's colours.
fn spieler_zeile(ui: &mut Ui, v: &mut View, c: &Career, r: Rect, p: usize, wert: &str, farbe: Option<Color>, i: Option<usize>) {
    let pl = &c.world.players[p];
    let t1 = Theme::text();
    if ui.hover(r) { rrect(r.x, r.y, r.w, r.h, 4.0, alpha(t1, 0.10)); }
    let y = r.y + r.h * 0.5 + 5.0;
    ui.player_photo(r.x + 13.0, y - 5.0, (r.h * 0.42).min(14.0), pl.id, &pl.name);
    ui.text_semi(pos_de(&pl.pos), r.x + 36.0, y, 13.0, lesbar(Theme::teil(&pl.pos), Theme::grund(), 4.5));
    let nah = if i.is_some() && pl.team == c.own as i32 { Theme::akzent() } else { t1 };
    ui.text(&ui.fit(&pl.name, 16.0, r.w - 132.0), r.x + 76.0, y, 16.0, nah);
    ui.title_right(wert, r.x + r.w, y + 1.0, 19.0, farbe.unwrap_or(t1));
    if ui.hit(r) { v.modal = Modal::Player(p); }
}

/// Our players' form: the best and the weakest of the last matches.
fn form_karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    let t = crate::inhalt::t;
    blockkopf(ui, r, t("ui.zd.form"));
    let mut sq: Vec<(usize, f32)> = c.squad().into_iter().filter_map(|p| { let l: Vec<f32> = c.world.players[p].last.iter().rev().take(3).copied().collect(); (!l.is_empty()).then(|| (p, l.iter().sum::<f32>() / l.len() as f32)) }).collect();
    sq.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    if sq.is_empty() { ui.text(t("ui.zd.noch_keine_noten"), r.x, r.y + 60.0, 14.0, Theme::text2()); return; }
    let je = (((r.h - 90.0) / 30.0) as usize / 2).clamp(1, 5);
    let zh = ((r.h - 90.0) / (je * 2) as f32).min(42.0);
    let mut y = r.y + 34.0;
    let reihe = |ui: &mut Ui, v: &mut View, y: &mut f32, titel: &str, liste: &[(usize, f32)], col: Color| {
        ui.text(titel, r.x, *y + 18.0, 14.0, Theme::text2());
        *y += 26.0;
        for &(p, f) in liste { draw_rectangle(r.x, *y, r.w, 1.0, Theme::linie()); spieler_zeile(ui, v, c, Rect::new(r.x, *y, r.w, zh), p, &format!("{f:.1}"), Some(col), None); *y += zh; }
    };
    reihe(ui, v, &mut y, t("ui.zd.beste_form"), &sq[..je.min(sq.len())], Theme::gut());
    let schwach: Vec<_> = sq.iter().rev().take(je.min(sq.len().saturating_sub(je))).copied().collect();
    reihe(ui, v, &mut y, t("ui.zd.schwaechste_form"), &schwach, Theme::problem());
}

/// The club in figures: board, goal, fans, money, the season so far. A row leads to its page.
fn verein_karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    let t = crate::inhalt::t;
    blockkopf(ui, r, t("ui.menu.verein"));
    let ampel = |x: f32| if x >= 60.0 { Theme::gut() } else if x >= 40.0 { Theme::achtung() } else { Theme::problem() };
    let sq = c.squad();
    let n = sq.len().max(1) as f32;
    let mor = sq.iter().map(|&p| c.world.players[p].morale).sum::<f32>() / n;
    let fit = sq.iter().map(|&p| c.world.players[p].fit).sum::<f32>() / n;
    let tab = c.world.table(c.league());
    let own = tab.iter().find(|x| x.club == c.own);
    let sp = own.map_or(0, |x| x.p).max(1) as f32;
    let zeilen: Vec<(&str, String, Color, Page)> = vec![
        (t("ui.menu.vorstand"), format!("{:.0}", c.confidence()), ampel(c.confidence()), Page::Praesidium),
        (t("ui.ueb.moral"), format!("{mor:.0}"), ampel(mor), Page::Kabine),
        (t("ui.ueb.fitness"), format!("{fit:.0} %"), ampel(fit - 10.0), Page::Medizin), // roh
        (t("ui.zd.punkte_spiel"), format!("{:.2}", own.map_or(0, |x| x.pts) as f32 / sp), Theme::text(), Page::Analyse),
        (t("ui.zd.tore_spiel"), format!("{:.1}", own.map_or(0, |x| x.gf) as f32 / sp), Theme::text(), Page::Analyse),
        (t("ui.zd.gegentore_spiel"), format!("{:.1}", own.map_or(0, |x| x.ga) as f32 / sp), Theme::text(), Page::Analyse),
    ];
    let (zb, zh) = (r.w / 3.0, (r.h - 36.0) / 2.0);
    for (i, (n, w, col, p)) in zeilen.into_iter().enumerate() {
        let rr = Rect::new(r.x + (i % 3) as f32 * zb, r.y + 36.0 + (i / 3) as f32 * zh, zb - 6.0, zh);
        if ui.hover(rr) { rrect(rr.x - 6.0, rr.y, rr.w + 6.0, rr.h, 4.0, Theme::erhoehung()); }
        let g = (14.0 * rr.w / ui.measure(n, 14.0).max(1.0)).clamp(11.0, 14.0);
        ui.text(&ui.fit(n, g, rr.w), rr.x, rr.y + 17.0, g, Theme::text2());
        ui.title(&w, rr.x, rr.y + 41.0, 23.0, lesbar(col, Theme::grund(), 3.0));
        if ui.hit(rr) { v.go(p); }
    }
}

/// The league table around us; a click opens the whole one.
fn tabelle_karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    let l = c.league();
    blockkopf(ui, r, &c.world.leagues[l].anzeige());
    let tab = c.world.table(l);
    let pos = tab.iter().position(|x| x.club == c.own).unwrap_or(0);
    let n = (((r.h - 34.0) / 34.0) as usize).clamp(1, tab.len().max(1));
    let zh = ((r.h - 34.0) / n as f32).min(46.0);
    let ab = pos.saturating_sub(n / 2).min(tab.len().saturating_sub(n));
    for (k, row) in tab.iter().enumerate().skip(ab).take(n) {
        let rr = Rect::new(r.x, r.y + 33.0 + (k - ab) as f32 * zh, r.w, zh);
        let eigen = row.club == c.own;
        if eigen { draw_rectangle(rr.x, rr.y, rr.w, rr.h, Theme::haupt()); } else { draw_rectangle(rr.x, rr.y + rr.h - 1.0, rr.w, 1.0, Theme::linie()); }
        let (t1, t2) = if eigen { (on(Theme::haupt()), on(Theme::haupt())) } else { (Theme::text(), Theme::text2()) };
        let y = rr.y + zh / 2.0 + 6.0;
        let cl = &c.world.clubs[row.club];
        ui.text_right(&format!("{}", k + 1), r.x + 24.0, y, 15.0, t2);
        if eigen { seite_wappen(ui, r.x + 50.0, y - 6.0, 11.0, cl, Theme::haupt()); } else { ui.club_crest(r.x + 50.0, y - 6.0, 12.0, cl.id, hex(cl.c1), &cl.short); }
        ui.verein(&cl.name, r.x + 72.0, y, 16.0, r.w - 190.0, t1, false, 0.0);
        ui.text_right(&format!("{}", row.p), r.x + r.w - 90.0, y, 15.0, t2);
        ui.text_right(&format!("{:+}", row.gf - row.ga), r.x + r.w - 46.0, y, 15.0, t2);
        ui.title_right(&format!("{}", row.pts), r.x + r.w - 8.0, y + 1.0, 19.0, t1);
    }
    if ui.hit(r) { v.table_league = Some(l); v.go(Page::Tabellen); }
}

/// The league's top scorers (league goals only); the head opens the rankings.
fn torjaeger_karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    let l = c.league();
    blockkopf(ui, r, crate::inhalt::t("ui.zd.liga_tore"));
    let mut tore: Vec<(usize, u16)> = c.world.players.iter().enumerate().filter_map(|(p, pl)| pl.profil.ligen.iter().find(|x| x.l as usize == l && x.goals > 0).map(|x| (p, x.goals))).collect();
    tore.sort_by_key(|x| std::cmp::Reverse(x.1));
    if tore.is_empty() { ui.text(crate::inhalt::t("statistik.keine_tore"), r.x, r.y + 60.0, 14.0, Theme::text2()); }
    for (i, &(p, g)) in tore.iter().take(((r.h - 36.0) / 26.0) as usize).enumerate() { spieler_zeile(ui, v, c, Rect::new(r.x, r.y + 36.0 + i as f32 * 26.0, r.w, 26.0), p, &g.to_string(), None, Some(i)); }
    if ui.hit(Rect::new(r.x, r.y, r.w, 36.0)) { v.table_league = Some(l); v.go(Page::Ranglisten); }
}

/// The last results and the next matches, each row in its competition's colours; a click opens the fixtures.
fn termine_karte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect) {
    let t = crate::inhalt::t;
    blockkopf(ui, r, t("ui.zd.spiele"));
    let n = (((r.h - 36.0) / 28.0) as usize).max(1);
    let fx = c.own_fixtures();
    let naechste = fx.iter().position(|x| x.1.hg < 0).unwrap_or(fx.len());
    let ab = naechste.saturating_sub((n / 2).max(1)).min(fx.len().saturating_sub(n));
    if fx.is_empty() { ui.text(t("ui.ueb.noch_keine_spiele"), r.x, r.y + 60.0, 14.0, Theme::text2()); }
    for (i, (wo, f)) in fx.iter().skip(ab).take(n).enumerate() {
        let rr = Rect::new(r.x, r.y + 36.0 + i as f32 * 28.0, r.w, 28.0);
        let (t1, t2) = (Theme::text(), Theme::text2());
        wo_streifen(c, *wo, rr.x, rr.y + 3.0, rr.h - 6.0);
        let heim = f.h == c.own;
        let cl = &c.world.clubs[if heim { f.a } else { f.h }];
        let y = rr.y + 19.0;
        ui.text(&date::short(c.world.season, f.day), rr.x + 14.0, y, 13.0, t2);
        ui.club_crest(rr.x + 88.0, y - 5.0, 10.0, cl.id, hex(cl.c1), &cl.short);
        ui.text(&ui.fit(&cl.name, 16.0, rr.w - 190.0), rr.x + 106.0, y, 16.0, t1);
        if f.hg >= 0 {
            let (g, gg) = if heim { (f.hg, f.ag) } else { (f.ag, f.hg) };
            let col = if g > gg { Theme::gut() } else if g < gg { Theme::problem() } else { Theme::achtung() };
            ui.text_right(&format!("{g}:{gg}"), rr.x + rr.w, y, 16.0, col);
        } else { ui.text_right(t(if heim { "ui.vk.heim" } else { "ui.vk.auswaerts" }), rr.x + rr.w, y, 14.0, t2); }
    }
    if ui.hit(r) { v.go(Page::Spiele); }
}

static FOTO_DIALOG: std::sync::Mutex<Option<std::sync::mpsc::Receiver<Option<std::path::PathBuf>>>> = std::sync::Mutex::new(None);
thread_local! { static FOTO: std::cell::RefCell<Option<(std::time::SystemTime, Texture2D)>> = const { std::cell::RefCell::new(None) }; }
/// The coach's photo and name; a click on the photo picks a picture. Returns the width used.
fn managerfoto(ui: &mut Ui, v: &mut View, c: &mut Career, bild: Rect) -> f32 {
    let datei = c.karriere_dir().join("manager.png");
    let fertig = FOTO_DIALOG.lock().unwrap().as_ref().and_then(|rx| rx.try_recv().ok());
    if let Some(g) = fertig {
        *FOTO_DIALOG.lock().unwrap() = None;
        if let Some(p) = g {
            match std::fs::read(&p).ok().filter(|b| Image::from_file_with_format(b, Some(ImageFormat::Png)).is_ok()) {
                Some(b) => { let _ = std::fs::create_dir_all(c.karriere_dir()); let _ = std::fs::write(&datei, b); FOTO.with(|f| *f.borrow_mut() = None); }
                None => v.toast(crate::inhalt::t("ui.manager.nur_png"), false),
            }
        }
    }
    let zeit = std::fs::metadata(&datei).and_then(|m| m.modified()).ok();
    let tex = zeit.and_then(|z| FOTO.with(|f| {
        let mut f = f.borrow_mut();
        if f.as_ref().map_or(true, |x| x.0 != z) { *f = std::fs::read(&datei).ok().and_then(|b| Image::from_file_with_format(&b, Some(ImageFormat::Png)).ok()).map(|i| { let t = Texture2D::from_image(&i); t.set_filter(FilterMode::Linear); (z, t) }); }
        f.as_ref().map(|x| x.1.clone())
    }));
    match tex {
        Some(t) => {
            // centre crop to the box's shape
            let (tw, th) = (t.width(), t.height());
            let ziel = bild.w / bild.h;
            let (sw, sh) = if tw / th > ziel { (th * ziel, th) } else { (tw, tw / ziel) };
            draw_texture_ex(&t, bild.x, bild.y, WHITE, DrawTextureParams { dest_size: Some(vec2(bild.w, bild.h)), source: Some(Rect::new((tw - sw) / 2.0, (th - sh) / 2.0, sw, sh)), ..Default::default() });
        }
        None => {
            let (x, y) = (bild.x + bild.w / 2.0, bild.y + bild.h / 2.0);
            rrect(bild.x, bild.y, bild.w, bild.h, 6.0, Theme::erhoehung());
            draw_circle(x, y - 7.0, 7.0, Theme::text2());
            rrect(x - 13.0, y + 4.0, 26.0, 14.0, 7.0, Theme::text2());
        }
    }
    if ui.hover(bild) { crate::ui::rrect_rand(bild.x, bild.y, bild.w, bild.h, 6.0, 1.5, Theme::akzent()); *ui.tooltip.borrow_mut() = Some(crate::inhalt::t("ui.manager.foto_waehlen").into()); }
    let titel = crate::inhalt::t("ui.reise.titel");
    let name = ui.fit(&c.coach, 17.0, 200.0);
    let tx = bild.x + bild.w + 14.0;
    ui.text_semi(&name, tx, bild.y + 23.0, 17.0, Theme::text());
    ui.text(titel, tx, bild.y + 43.0, 14.0, Theme::text2());
    if ui.hit(bild) && FOTO_DIALOG.lock().unwrap().is_none() { *FOTO_DIALOG.lock().unwrap() = Some(crate::fl27::bild_dialog()); }
    tx - bild.x + ui.measure_semi(&name, 17.0).max(ui.measure(titel, 14.0))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duell_der_besten_mit_gesicht() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let elf = c.current_xi();
        let v = vorzeigbar(&c, &elf);
        let tw = |c: &Career, p: usize| c.world.players[p].pos == crate::id("GK");
        // the best outfield player first, the goalkeeper last
        assert!(!tw(&c, v[0]) && tw(&c, *v.last().unwrap()));
        assert!(v.iter().filter(|&&p| !tw(&c, p)).all(|&p| c.staerke_schluessel(p) <= c.staerke_schluessel(v[0])));
        // an injured one is out
        c.world.players[v[0]].inj = 20;
        let ohne = vorzeigbar(&c, &elf);
        assert_eq!(ohne, v[1..]);
        let gegner = vorzeigbar(&c, &c.world.lineup(1, 0, &[]).0);
        let seiten = [ohne.clone(), gegner.clone()];
        let id = |p: usize| c.world.players[p].id;
        assert_eq!(duell(&c, &seiten, |_| true), [Some(ohne[0]), Some(gegner[0])]);
        // only the goalkeeper has a 3D face: he stands there; nobody on one side: today's view
        let t = *ohne.last().unwrap();
        assert_eq!(duell(&c, &seiten, |x| x == id(t) || x == id(gegner[0])), [Some(t), Some(gegner[0])]);
        assert_eq!(duell(&c, &seiten, |x| x == id(gegner[0])), [None, Some(gegner[0])]);
        assert_eq!(duell(&c, &seiten, |_| false), [None, None]);
    }
}
