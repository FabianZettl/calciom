use super::*;

/// Vereinsgeschichte (Teil 3, Rekorde und Geschichte): the coach's career and honours, the club's trophy cabinet, records
/// from the own matches and a hall of fame from every player's career stations at this club.
pub(super) fn geschichte(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    let gedaechtnis = c.feature("gedaechtnis"); // roh
    if gedaechtnis {
        tabs(ui, v, &[t("ui.gd.reiter_geschichte"), t("ui.gd.reiter_direkt")]);
        if v.tab == 1 { direktvergleich_seite(ui, v, c); return; }
    }
    let (bw, bh) = ((cbreite() - 12.0) / 2.0, (hoehe() - seite_oben() - 28.0) / 2.0);
    let felder = [Rect::new(x0() + 4.0, seite_oben(), bw, bh), Rect::new(x0() + 16.0 + bw, seite_oben(), bw, bh), Rect::new(x0() + 4.0, seite_oben() + bh + 12.0, bw, bh), Rect::new(x0() + 16.0 + bw, seite_oben() + bh + 12.0, bw, bh)];
    // the coach's career
    let l = felder[0];
    ui.card_titled(l, t("ui.seiten.laufbahn_und_ehrungen"), Theme::gold());
    let h: Vec<(String, String)> = c.history.iter().rev().map(|x| (x.clone(), String::new())).collect();
    if h.is_empty() { ui.text(t("ui.seiten.die_erste_saison_laeuft_noch"), l.x + 14.0, l.y + 60.0, 16.0, Theme::text2()); }
    zeilen(ui, l, &h, 60.0);
    // trophy cabinet: one cup per title with competition and season
    let r = felder[1];
    ui.card_titled(r, t("ui.geschichte.vitrine"), Theme::akzent());
    // filter by kind, the same title once with its count and seasons, scrolling
    let filter = VITRINE.with(|x| x.get());
    let reiter = [t("ui.vitrine.alle"), t("ui.vitrine.liga"), t("ui.vitrine.pokal"), t("ui.vitrine.supercup"), t("ui.vitrine.kontinent")];
    if let Some(k) = ui.segment(Rect::new(r.x + r.w - 470.0, r.y + 8.0, 456.0, 24.0), &reiter, filter) { VITRINE.with(|x| x.set(k)); }
    let mut gruppen: Vec<(String, Vec<u32>)> = vec![];
    for x in c.world.titles.iter().filter(|x| x.club == c.own) {
        let Some(art) = c.world.titel_art(&x.comp) else { continue };
        if filter > 0 && art as usize != filter - 1 { continue; }
        match gruppen.iter_mut().find(|g| g.0 == x.comp) { Some(g) => g.1.push(x.season), None => gruppen.push((x.comp.clone(), vec![x.season])) }
    }
    gruppen.sort_by_key(|g| std::cmp::Reverse((g.1.len(), g.1.iter().max().copied())));
    let titel = gruppen;
    if titel.is_empty() && filter == 0 {
        let y0 = ui.paragraph(t("ui.seiten.noch_kein_titel_in_deiner"), r.x + 14.0, r.y + 60.0, 16.0, r.w - 28.0, Theme::text2());
        // the club's real honours before you (realdaten, up to summer 2026): kind, how many, the last one
        if let Some(rd) = crate::realdaten::verein(&c.club().name).filter(|rd| !rd.titel.is_empty()) {
            ui.text_semi(&t("ui.real.titel").to_uppercase(), r.x + 14.0, y0 + 18.0, 13.0, Theme::gedaempft());
            for (k, (art, jahre)) in rd.titel.iter().enumerate() {
                let y = y0 + 46.0 + k as f32 * 28.0;
                if y > r.y + r.h - 12.0 { break; }
                draw_circle(r.x + 24.0, y - 5.0, 7.0, Theme::gold());
                ui.text(t(&format!("ui.titelart.{art}")), r.x + 40.0, y, 15.0, Theme::text());
                let letzt = jahre.iter().max().map(|j| crate::tf!("ui.titelart.zuletzt", j)).unwrap_or_default();
                ui.text_right(&format!("{}× · {letzt}", jahre.len()), r.x + r.w - 14.0, y, 15.0, Theme::text2());
            }
        }
    }
    let je_reihe = ((r.w - 28.0) / 110.0).max(1.0) as usize;
    let flaeche = Rect::new(r.x, r.y + 40.0, r.w, r.h - 40.0);
    let reihen = (titel.len() + je_reihe - 1) / je_reihe;
    let sichtbar = ((flaeche.h - 20.0) / 96.0).max(1.0) as usize;
    let start = scroll_rows(ui, v, flaeche, reihen, sichtbar);
    for (k, (comp, saisons)) in titel.iter().enumerate().skip(start * je_reihe).take(sichtbar * je_reihe) {
        let k = k - start * je_reihe;
        let (cx, cy) = (r.x + 14.0 + 55.0 + (k % je_reihe) as f32 * 110.0, r.y + 84.0 + (k / je_reihe) as f32 * 96.0);
        // a simple cup: bowl, handles, stem and base in gold
        draw_circle(cx, cy, 16.0, Theme::gold());
        draw_rectangle(cx - 16.0, cy - 16.0, 32.0, 16.0, Theme::gold());
        draw_circle_lines(cx - 18.0, cy - 6.0, 6.0, 2.5, Theme::gold());
        draw_circle_lines(cx + 18.0, cy - 6.0, 6.0, 2.5, Theme::gold());
        draw_rectangle(cx - 3.0, cy + 14.0, 6.0, 10.0, Theme::gold());
        draw_rectangle(cx - 12.0, cy + 23.0, 24.0, 5.0, Theme::gold());
        if saisons.len() > 1 { ui.text_semi(&format!("{}×", saisons.len()), cx + 22.0, cy - 14.0, 14.0, Theme::text()); }
        ui.text_center(&ui.fit(comp, 12.0, 104.0), cx, cy + 44.0, 12.0, Theme::text());
        let jahre: Vec<String> = saisons.iter().rev().map(|s| date::season_label(*s)).collect();
        ui.text_center(&ui.fit(&jahre.join(", "), 11.0, 104.0), cx, cy + 58.0, 11.0, Theme::gedaempft());
    }
    // records from the own matches, per club of the coach (0.9: they used to mix every station)
    let r = felder[2];
    ui.card_titled(r, t("ui.geschichte.rekorde"), hex(0xa78bfa));
    let stationen = c.stationen();
    let i = if gedaechtnis { STATION.with(|x| x.get()).min(stationen.len() - 1) } else { 0 };
    if gedaechtnis && stationen.len() > 1 {
        if let Some(k) = stufe(ui, Rect::new(r.x + r.w - 330.0, r.y + 6.0, 320.0, 24.0), &stationen[i], i > 0, i + 1 < stationen.len()) { STATION.with(|x| x.set((i as i32 + k) as usize)); }
    }
    let rk = c.rekorde(&stationen[i]);
    let strich = || "–".to_string();
    let mut z = vec![
        (t("ui.geschichte.hoechster_sieg").to_string(), rk.sieg.map(|x| spielzeile(c, x)).unwrap_or_else(strich)),
        (t("ui.geschichte.hoechste_niederlage").to_string(), rk.pleite.map(|x| spielzeile(c, x)).unwrap_or_else(strich)),
        (t("ui.geschichte.torreichstes").to_string(), rk.torreich.map(|x| spielzeile(c, x)).unwrap_or_else(strich)),
        (t("ui.saison.laengste_ungeschlagen").to_string(), if rk.spiele == 0 { strich() } else { rk.ungeschlagen.to_string() }),
    ];
    if gedaechtnis {
        z.push((t("ui.saison.laengste_siege").to_string(), if rk.spiele == 0 { strich() } else { rk.siege.to_string() }));
        z.push((t("ui.gd.torschuetze").to_string(), rk.torschuetze.map(|(p, g)| crate::tf!("ui.gd.tore", c.world.players[p].name, g)).unwrap_or_else(strich)));
        let tr = c.transferrekorde.get(&stationen[i]).cloned().unwrap_or_default();
        for (k, x) in [("ui.gd.zugang", tr.zugang), ("ui.gd.abgang", tr.abgang)] {
            z.push((t(k).to_string(), x.map(|(n, fee, s)| format!("{n} · {} · {}", crate::world::money(fee), date::season_label(s))).unwrap_or_else(strich)));
        }
    }
    // matches played before the log (an imported Master League career) count here, but hold no result of their own
    let gespielt = if rk.davor > 0 { crate::tf!("ui.geschichte.spiele_davor", rk.spiele + rk.davor, rk.spiele) } else { rk.spiele.to_string() };
    z.push((t("ui.geschichte.spiele").to_string(), gespielt));
    let zh = ((r.h - 72.0) / z.len() as f32).clamp(20.0, 30.0);
    for (j, (a, b)) in z.iter().enumerate() {
        let y = r.y + 64.0 + j as f32 * zh;
        ui.text(a, r.x + 14.0, y, 15.0, Theme::text2());
        ui.text_right(&ui.fit(b, 15.0, r.w * 0.6), r.x + r.w - 14.0, y, 15.0, Theme::text());
        draw_rectangle(r.x + 14.0, y + 7.0, r.w - 28.0, 1.0, Theme::linie());
    }
    // hall of fame: matches and goals for this club over every career station (and the running season of its squad)
    let r = felder[3];
    ui.card_titled(r, t("ui.geschichte.hall_of_fame"), Theme::gut());
    let club = c.club().name.clone();
    let mut ruhm: Vec<(usize, u32, u32)> = c.world.players.iter().enumerate().filter_map(|(i, pl)| {
        let (mut a, mut g) = pl.profil.laufbahn.iter().filter(|x| x.1 == club).fold((0u32, 0u32), |s, x| (s.0 + x.2 as u32, s.1 + x.3 as u32));
        if pl.team == c.own as i32 { a += pl.apps as u32; g += pl.goals as u32; }
        (a > 0).then_some((i, a, g))
    }).collect();
    ruhm.sort_by_key(|x| (std::cmp::Reverse(x.1), std::cmp::Reverse(x.2)));
    player_row_head(ui, r.x, r.y + 58.0, &[(t("ui.geschichte.spieler"), 14.0), (t("ui.geschichte.spiele"), r.w * 0.66), (t("ui.saison.tore"), r.w * 0.84)]);
    let platz = ((r.h - 80.0) / 26.0).max(1.0) as usize;
    for (j, (p, a, g)) in ruhm.iter().take(platz).enumerate() {
        let y = r.y + 84.0 + j as f32 * 26.0;
        let pl = &c.world.players[*p];
        ui.player_photo(r.x + 26.0, y - 5.0, 10.0, pl.id, &pl.name);
        let n = if pl.team == c.own as i32 { pl.name.clone() } else { crate::tf!("ui.geschichte.ehemalig", pl.name) };
        let n = ui.fit(&n, 15.0, r.w * 0.55);
        ui.text(&n, r.x + 44.0, y, 15.0, Theme::text());
        name_link(ui, v, *p, &n, r.x + 44.0, y, 15.0);
        ui.text(&a.to_string(), r.x + r.w * 0.66, y, 15.0, Theme::text2());
        ui.text(&g.to_string(), r.x + r.w * 0.84, y, 15.0, Theme::text2());
    }
}

pub(super) fn klima_seite(ui: &mut Ui, _v: &mut View, c: &mut Career) {
    let (l, r) = links_rechts();
    ui.card_titled(l, crate::inhalt::t("ui.main.vereinsklima"), Theme::akzent());
    for (i, (n, w)) in [(crate::inhalt::t("ui.mensch.vorstandsvertrauen"), c.mensch.vorstand), (crate::inhalt::t("story.groesse.fanstimmung"), c.fans_eff()), (crate::inhalt::t("story.groesse.medienbild"), c.media), (crate::inhalt::t("charakter.teamgeist"), c.mensch.teamgeist)].iter().enumerate() {
        // one big figure each, its bar below: the four values are the page
        let yy = l.y + 92.0 + i as f32 * 96.0;
        let f = if *w >= 55.0 { Theme::gut() } else if *w >= 35.0 { Theme::achtung() } else { Theme::problem() };
        ui.text_semi(n, l.x + 14.0, yy, 20.0, Theme::text());
        ui.title_right(&format!("{:.0}", w), l.x + l.w - 14.0, yy + 4.0, 44.0, f);
        ui.bar(l.x + 14.0, yy + 18.0, l.w - 28.0, 12.0, w / 100.0, f);
    }
    ui.text(c.protest_wort(c.protest_stufe()), l.x + 14.0, l.y + 480.0, 18.0, Theme::text2());
    ui.card_titled(r, crate::inhalt::t("ui.seiten.die_letzten_gruende"), Theme::gold());
    // the same reason on several days in a row is one line with its sum and how often it came (no list of repeats)
    let mut z: Vec<(String, f32, u32)> = vec![];
    for g in c.mensch.gruende.iter().rev().filter(|g| ["Fans", "Medien", "Präsidium"].contains(&g.bezug.as_str())) { // roh
        let t = format!("{}: {}", g.was, g.grund);
        match z.iter_mut().find(|x| x.0 == t) { Some(x) => { x.1 += g.wert; x.2 += 1; } None => { if z.len() >= 18 { break; } z.push((t, g.wert, 1)); } }
    }
    let z: Vec<(String, String)> = z.into_iter().map(|(t, w, n)| (if n > 1 { format!("{t} (×{n})") } else { t }, format!("{w:+.0}"))).collect();
    zeilen_hoch(ui, r, &z, 64.0, 34.0);
}

thread_local! {
    static STATION: std::cell::Cell<usize> = Default::default();
    static VITRINE: std::cell::Cell<usize> = Default::default();
    static GEGNER: std::cell::Cell<Option<usize>> = Default::default();
}
/// A match as one line: score from the own side, opponent, season.
fn spielzeile(c: &Career, x: &crate::spielgefuehl::SpielZeile) -> String {
    use crate::inhalt::t;
    format!("{}:{} {} {} · {}", x.tore, x.gegentore, if x.heim { t("ui.geschichte.gegen") } else { t("ui.geschichte.bei") }, c.world.club(x.gegner).name, date::season_label(x.season))
}
/// The record as text: wins, draws, defeats and goals.
pub(super) fn bilanz_text(b: &[u32; 5]) -> String { crate::tf!("ui.gd.bilanz", b[0], b[1], b[2], b[3], b[4]) }
/// Wins, draws and defeats as one bar.
pub(super) fn bilanz_balken(x: f32, y: f32, w: f32, h: f32, b: &[u32; 5]) {
    let n = (b[0] + b[1] + b[2]).max(1) as f32;
    let mut bx = x;
    for (k, farbe) in [(b[0], Theme::gut()), (b[1], Theme::achtung()), (b[2], Theme::problem())] { let bw = w * k as f32 / n; draw_rectangle(bx, y, bw, h, farbe); bx += bw; }
}
/// The record against every opponent met with this club (0.9): the list, and the chosen one's matches.
fn direktvergleich_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    let (l, r) = links_rechts();
    let gegner = c.gegnerliste();
    ui.card_titled(l, t("ui.gd.gegner"), Theme::akzent());
    if gegner.is_empty() { ui.paragraph(t("ui.gd.keine"), l.x + 14.0, l.y + 64.0, 16.0, l.w - 28.0, Theme::text2()); return; }
    let wahl = GEGNER.with(|x| x.get()).filter(|g| gegner.contains(g)).unwrap_or(gegner[0]);
    let zh = 38.0;
    let sichtbar = ((l.h - 60.0) / zh).max(1.0) as usize;
    let start = scroll_rows(ui, v, l, gegner.len(), sichtbar);
    for (k, &g) in gegner.iter().skip(start).take(sichtbar).enumerate() {
        let zr = Rect::new(l.x + 8.0, l.y + 48.0 + k as f32 * zh, l.w - 20.0, zh - 4.0);
        if g == wahl { rrect(zr.x, zr.y, zr.w, zr.h, 6.0, alpha(Theme::akzent(), 0.16)); } else if ui.hover(zr) { rrect(zr.x, zr.y, zr.w, zr.h, 6.0, Theme::erhoehung()); }
        if ui.hit(zr) { GEGNER.with(|x| x.set(Some(g))); }
        let d = c.direktvergleich(g);
        let cl = c.world.club(g);
        ui.club_crest(zr.x + 18.0, zr.y + zr.h / 2.0, 11.0, cl.id, club_color(c, g).0, &cl.short);
        ui.text(&ui.fit(&cl.name, 15.0, zr.w * 0.38), zr.x + 38.0, zr.y + 22.0, 15.0, Theme::text());
        bilanz_balken(zr.x + zr.w * 0.48, zr.y + 14.0, zr.w * 0.18, 6.0, &d.bilanz);
        ui.text_right(&bilanz_text(&d.bilanz), zr.x + zr.w - 8.0, zr.y + 22.0, 14.0, Theme::text2());
    }
    let d = c.direktvergleich(wahl);
    let cl = c.world.club(wahl);
    ui.card_titled(r, &cl.name, club_color(c, wahl).0);
    ui.club_crest(r.x + 44.0, r.y + 80.0, 24.0, cl.id, club_color(c, wahl).0, &cl.short);
    ui.text_semi(&bilanz_text(&d.bilanz), r.x + 84.0, r.y + 78.0, 20.0, Theme::text());
    bilanz_balken(r.x + 84.0, r.y + 92.0, r.w - 100.0, 8.0, &d.bilanz);
    let mut y = r.y + 136.0;
    for (k, x) in [("ui.geschichte.hoechster_sieg", d.sieg), ("ui.geschichte.hoechste_niederlage", d.pleite)] {
        ui.text(t(k), r.x + 14.0, y, 15.0, Theme::text2());
        ui.text_right(&x.map(|x| spielzeile(c, x)).unwrap_or_else(|| "–".into()), r.x + r.w - 14.0, y, 15.0, Theme::text());
        y += 28.0;
    }
    ui.text_semi(t("ui.vk.fruehere"), r.x + 14.0, y + 14.0, 13.0, Theme::gedaempft());
    let lr = Rect::new(r.x, y + 22.0, r.w, r.y + r.h - y - 30.0);
    let sichtbar = (lr.h / 28.0).max(1.0) as usize;
    let start = scroll_rows(ui, v, lr, d.spiele.len(), sichtbar);
    for (k, x) in d.spiele.iter().skip(start).take(sichtbar).enumerate() {
        let y = lr.y + 20.0 + k as f32 * 28.0;
        let col = if x.tore > x.gegentore { Theme::gut() } else if x.tore == x.gegentore { Theme::achtung() } else { Theme::problem() };
        if let Some(wo) = wo_von_name(c, &x.wettbewerb) { wo_streifen(c, wo, r.x + 4.0, y - 16.0, 22.0); }
        rrect(r.x + 14.0, y - 15.0, 44.0, 20.0, 4.0, col);
        ui.text_center(&format!("{}:{}", x.tore, x.gegentore), r.x + 36.0, y, 13.0, crate::ui::on(col));
        ui.text(&date::short(x.abs / date::SEASON_DAYS, x.abs % date::SEASON_DAYS), r.x + 72.0, y, 14.0, Theme::text2());
        ui.text(t(if x.heim { "ui.vk.heim" } else { "ui.vk.auswaerts" }), r.x + 180.0, y, 14.0, Theme::text2());
        ui.text_right(&ui.fit(&x.wettbewerb, 14.0, r.w * 0.5), r.x + r.w - 18.0, y, 14.0, Theme::text());
    }
}
