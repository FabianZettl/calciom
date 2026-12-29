use super::*;

// ================================================================ Presse
pub(super) fn presse(ui: &mut Ui, v: &mut View, c: &mut Career) {
    tabs(ui, v, &[crate::inhalt::t("zentrale.k.schlagzeilen"), crate::inhalt::t("vorbereitung.pk")]);
    if v.tab == 1 || c.press.is_some() && v.tab == 0 && false { }
    if v.tab == 1 {
        press_card(ui, v, c, Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0));
        return;
    }
    if c.press.is_some() {
        let r = Rect::new(x0() + 4.0, seite_oben(), cbreite(), 60.0);
        rrect(r.x, r.y, r.w, r.h, 8.0, alpha(Theme::achtung(), 0.12));
        ui.title(crate::inhalt::t(if c.me.sendung_aktiv.is_some() { "ui.sendung.wartet" } else { "ui.pages.die_presse_wartet_auf_dich" }), r.x + 16.0, r.y + 38.0, 24.0, Theme::achtung());
        if ui.button(Rect::new(r.x + r.w - 200.0, r.y + 12.0, 184.0, 36.0), crate::inhalt::t(if c.me.sendung_aktiv.is_some() { "ui.sendung.knopf" } else { "ui.pages.zur_konferenz" }), true) { v.tab = 1; ui.play(crate::id("pressefrage")); }
    }
    let y0 = if c.press.is_some() { seite_oben() + 72.0 } else { seite_oben() };
    webblog(ui, v, c, y0);
}

/// One outlet of the blog: (name, layout type, background, text, accent). `id` is "layout|name" (media pool) or an
/// old id of medien.toml [[webblog]]; each name gets its own house colour within the layout's palette.
fn medium_stil(id: &str) -> (String, String, Color, Color, Color) {
    if let Some((layout, name)) = id.split_once('|') {
        let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
        let wahl = |v: &[u32]| hex(v[h as usize % v.len()]);
        let (g, f, a) = match layout {
            "datenportal" => (wahl(&[0x1a3151, 0x0b3d2e, 0x2b2d42, 0x14213d]), hex(0xffffff), wahl(&[0x5cc1e8, 0x3ddc97, 0xffb703])),
            "boulevard" => (wahl(&[0xe30613, 0xc1121f, 0xd00000]), hex(0xffffff), hex(0xffe600)),
            "tabloid_en" => (wahl(&[0xe4021b, 0x1d3557, 0xb5179e]), hex(0xffffff), hex(0x111111)),
            "tv" => (hex(0x111318), hex(0xffffff), wahl(&[0xe63946, 0x00b4d8, 0xffb703, 0x7bd389])),
            "podcast" => (wahl(&[0x5b2a86, 0x264653, 0x6a040f, 0x3a0ca3]), hex(0xffffff), hex(0xffd166)),
            "lokal" => (hex(0xf4efe3), hex(0x2b2118), wahl(&[0x8a5a2b, 0x2f5d50, 0x7a2e2e])),
            "verein" => (Theme::verein(), Theme::verein_auf(), Theme::gold()),
            "analyse" => (hex(0xfaf7f0), hex(0x121212), wahl(&[0xe8622c, 0x2a9d8f, 0x6d597a])),
            "serioes" | "serioes_en" => (wahl(&[0x052962, 0x1b263b, 0x283618, 0x3d405b]), hex(0xffffff), wahl(&[0xffe500, 0xe9c46a, 0xa8dadc])),
            _ => (hex(0xffffff), hex(0x111111), wahl(&[0xd0021b, 0x0077b6, 0x2a9d8f])),
        };
        let layout = if layout == "serioes" { "serioes_en" } else { layout };
        return (name.to_string(), layout.to_string(), g, f, a);
    }
    let m = crate::regeln::wert("medien", "webblog").as_array().and_then(|a| a.iter().find(|m| m["id"] == id)).cloned().unwrap_or_default();
    let f = |i: usize| hex(m["farben"].get(i).and_then(|x| x.as_u64()).unwrap_or(0x888888) as u32);
    (m["name"].as_str().unwrap_or(id).to_string(), m["typ"].as_str().unwrap_or(crate::id("fachmagazin")).to_string(), f(0), f(1), f(2))
}

/// One article card in the style of its outlet: data portal, sports magazine, tabloid, long read, English papers.
fn artikel_karte(ui: &mut Ui, r: Rect, n: &News, medium: &str, gross: bool) {
    let (name, typ, grund, schrift, akzent) = medium_stil(medium);
    let kopf = if gross { 34.0 } else { 24.0 };
    let hs = if gross { 30.0 } else { 19.0 };
    let datum = date::short(n.season, n.day);
    let (bg, fg, sub) = match typ.as_str() { "boulevard" | "tv" | "podcast" | "verein" => (grund, schrift, alpha(schrift, 0.8)), "datenportal" => (hex(0xf3f5f8), hex(0x1a1f2b), hex(0x55607a)), "analyse" | "lokal" => (grund, schrift, alpha(schrift, 0.7)), _ => (hex(0xffffff), hex(0x141414), hex(0x555555)) };
    rrect(r.x, r.y, r.w, r.h, 8.0, bg);
    if ui.hover(r) { rrect_line(r.x, r.y, r.w, r.h, 8.0, akzent); }
    let mut y = r.y;
    match typ.as_str() {
        // a data portal: a navy bar with the wordmark, the facts first
        "datenportal" => { rrect(r.x, r.y, r.w, kopf, 8.0, grund); draw_rectangle(r.x, r.y + kopf - 8.0, r.w, 8.0, grund); ui.text_semi(&name, r.x + 12.0, r.y + kopf * 0.68, kopf * 0.55, schrift); draw_rectangle(r.x, r.y + kopf, r.w, 3.0, akzent); y += kopf + 8.0; }
        // the tabloid: the wordmark in a box, the headline shouts in capitals
        "boulevard" => { let w = ui.measure_title(&name, kopf * 0.8) + 16.0; draw_rectangle(r.x + 12.0, r.y + 10.0, w, kopf, schrift); ui.title(&name, r.x + 20.0, r.y + 10.0 + kopf * 0.82, kopf * 0.8, grund); y += kopf + 16.0; }
        // the English tabloid: a red masthead
        "tabloid_en" => { rrect(r.x, r.y, r.w, kopf, 8.0, grund); draw_rectangle(r.x, r.y + kopf - 8.0, r.w, 8.0, grund); ui.title(&name, r.x + 12.0, r.y + kopf * 0.8, kopf * 0.75, schrift); y += kopf + 8.0; }
        // the serious English paper: navy head, yellow line
        "serioes_en" => { rrect(r.x, r.y, r.w, kopf, 8.0, grund); draw_rectangle(r.x, r.y + kopf - 8.0, r.w, 8.0, grund); ui.text_semi(&name, r.x + 12.0, r.y + kopf * 0.7, kopf * 0.6, schrift); draw_rectangle(r.x, r.y + kopf, r.w, 3.0, akzent); y += kopf + 8.0; }
        // TV: dark, a red live dot before the channel
        "tv" => { let puls = 0.6 + 0.4 * (get_time() as f32 * 3.0).sin().abs(); draw_circle(r.x + 20.0, r.y + 20.0, 6.0, alpha(akzent, puls)); ui.text_semi(&name, r.x + 34.0, r.y + 26.0, 16.0, schrift); ui.text_semi(crate::inhalt::t("ui.blog.tv"), r.x + r.w - 14.0 - ui.measure_semi(crate::inhalt::t("ui.blog.tv"), 12.0), r.y + 25.0, 12.0, akzent); y += 40.0; }
        // podcast and fan blog: a round "mic" badge
        "podcast" => { draw_circle(r.x + 24.0, r.y + 24.0, 12.0, akzent); draw_rectangle(r.x + 21.0, r.y + 16.0, 6.0, 11.0, grund); draw_rectangle(r.x + 23.0, r.y + 27.0, 2.0, 5.0, grund); ui.text_semi(&name, r.x + 44.0, r.y + 30.0, 16.0, schrift); y += 44.0; }
        // the local paper: old-fashioned masthead with a rule
        "lokal" => { ui.title(&name, r.x + 14.0, r.y + 30.0, 20.0, akzent); ui.text(crate::inhalt::t("ui.blog.lokales"), r.x + r.w - 14.0 - ui.measure(crate::inhalt::t("ui.blog.lokales"), 12.0), r.y + 26.0, 12.0, akzent); draw_rectangle(r.x + 14.0, r.y + 36.0, r.w - 28.0, 2.0, akzent); y += 44.0; }
        // the club's own channel: club colours
        "verein" => { ui.title(&name, r.x + 14.0, r.y + 30.0, 20.0, akzent); y += 40.0; }
        // the long read: quiet, a small orange "Analyse"
        "analyse" => { ui.text_semi(&name, r.x + 14.0, r.y + 24.0, 16.0, schrift); ui.text_semi(crate::inhalt::t("ui.blog.analyse"), r.x + r.w - 14.0 - ui.measure_semi(crate::inhalt::t("ui.blog.analyse"), 12.0), r.y + 22.0, 12.0, akzent); draw_rectangle(r.x + 14.0, r.y + 32.0, r.w - 28.0, 1.0, hex(0xcccccc)); y += 40.0; }
        // the sports magazine: a red line on top, the wordmark in red
        _ => { draw_rectangle(r.x + 6.0, r.y, r.w - 12.0, 4.0, akzent); ui.title(&name, r.x + 14.0, r.y + 30.0, 22.0, akzent); y += 38.0; }
    }
    let kopfzeile = if typ == "boulevard" || typ == "tabloid_en" { n.head.to_uppercase() } else { n.head.clone() };
    let hfarbe = if typ == "tabloid_en" { hex(0x111111) } else { fg };
    if typ == "tabloid_en" { draw_rectangle(r.x, y - 4.0, r.w, r.h - (y - 4.0 - r.y), hex(0xffffff)); }
    let max_z = if gross { 3 } else { 2 };
    // a story about a coach shows his photo beside the text (game files; without one the card stays as it was)
    let fr = if gross { 40.0 } else { 28.0 };
    let foto = ui.trainer_im_text(&n.head).is_some_and(|id| ui.trainer_foto(crate::ui::FotoArt::Kreis(r.x + r.w - 14.0 - fr, y + fr + 4.0, fr), id));
    let bw = if foto { r.w - 40.0 - 2.0 * fr } else { r.w - 28.0 };
    for l in ui.wrap(&kopfzeile, hs, bw).into_iter().take(max_z) {
        if typ == "boulevard" { draw_rectangle(r.x + 12.0, y + hs + 2.0, ui.measure_title(&l, hs) + 6.0, 3.0, akzent); }
        if typ == "boulevard" || typ == "tabloid_en" || typ == "fachmagazin" { ui.title(&l, r.x + 14.0, y + hs, hs, hfarbe); } else { ui.text_semi(&l, r.x + 14.0, y + hs, hs, hfarbe); }
        y += hs + 6.0;
    }
    let tz = if gross { 4 } else { 2 };
    let tfarbe = if typ == "tabloid_en" { hex(0x333333) } else { sub };
    for l in ui.wrap(&n.text, 14.0, bw).into_iter().take(tz) { ui.text(&l, r.x + 14.0, y + 16.0, 14.0, tfarbe); y += 19.0; }
    ui.text(&datum, r.x + 14.0, r.y + r.h - 10.0, 12.0, tfarbe);
    // the outlet's real logo, when a free one exists (netzbilder.rs), bottom right
    ui.medium_logo(Rect::new(r.x + r.w - 74.0, r.y + r.h - 30.0, 64.0, 24.0), &name, crate::medien::pool_land(&name));
}

/// The media page as a web blog (Fabian 23.11.): filters, a lead story, the cards of the outlets, and a sidebar with
/// the most read, the rumour mill and the next press conference. Only what concerns us (nachricht_relevant).
fn webblog(ui: &mut Ui, v: &mut View, c: &mut Career, y0: f32) {
    // an older article without its outlet gets one once and keeps it (Fabian 06.12.: chosen anew each frame, the
    // shuffle bag gave a different outlet every time and the cards blinked)
    for i in 0..c.feed.len() { if c.feed[i].medium.is_empty() { let (h, t) = (c.feed[i].head.clone(), c.feed[i].text.clone()); c.feed[i].medium = c.medium_fuer(&h, &t); } }
    let alle = c.feed.clone();
    let mut liste: Vec<(News, String)> = vec![];
    for n in alle { if c.artikel_relevant(&n) { let m = n.medium.clone(); liste.push((n, m)); } }
    let filter = [crate::id("alle"), crate::id("transfer"), crate::id("eigen"), crate::id("liga")];
    let fl: Vec<&str> = filter.iter().map(|f| crate::inhalt::t(&format!("ui.blog.filter.{f}"))).collect();
    if let Some(k) = ui.segment(Rect::new(x0() + 4.0, y0, 520.0, 32.0), &fl, v.blog_filter as usize) { v.blog_filter = k as u8; v.scrolls.clear(); }
    let own = c.club().name.clone();
    let liga: Vec<String> = c.world.leagues[c.league()].teams.iter().map(|&t| c.world.clubs[t].name.clone()).collect();
    liste.retain(|(n, m)| match v.blog_filter { 1 => n.transfer || matches!(m.as_str(), "transfermarkt" | "bild" | "sun") || m.starts_with("datenportal|") || m.starts_with("boulevard|") || m.starts_with("tabloid_en|") || n.head.contains("Gerücht"), 2 => n.betrifft(c.own, &own) || n.text.contains(&own), 3 => liga.iter().any(|l| n.head.contains(l.as_str())), _ => true });
    let y = y0 + 44.0;
    let hw = cbreite() * 0.66;
    let sw = cbreite() - hw - 14.0;
    if liste.is_empty() { ui.text(crate::inhalt::t("md.ui.leer.schlagzeilen"), x0() + 10.0, y + 30.0, 18.0, Theme::text2()); }
    // the lead story, then two columns of cards
    let mut yy = y;
    let area = Rect::new(x0() + 4.0, y, hw, hoehe() - y - 16.0);
    let zeilen = ((area.h - 250.0) / 186.0).max(1.0) as usize;
    let start = scroll_rows(ui, v, area, liste.len().saturating_sub(1).div_ceil(2), zeilen) * 2;
    if let Some((n, m)) = liste.first() { if start == 0 { artikel_karte(ui, Rect::new(x0() + 4.0, yy, hw, 236.0), n, m, true); yy += 250.0; } }
    let kw = (hw - 12.0) / 2.0;
    for (k, (n, m)) in liste.iter().skip(1 + start).take(zeilen * 2).enumerate() {
        artikel_karte(ui, Rect::new(x0() + 4.0 + (k % 2) as f32 * (kw + 12.0), yy + (k / 2) as f32 * 186.0, kw, 174.0), n, m, false);
    }
    // sidebar
    let sx = x0() + 4.0 + hw + 14.0;
    let r1 = Rect::new(sx, y, sw, 230.0);
    ui.card_titled(r1, crate::inhalt::t("ui.blog.meistgelesen"), Theme::akzent());
    let mut top: Vec<&(News, String)> = liste.iter().collect();
    top.sort_by_key(|(n, _)| std::cmp::Reverse((n.betrifft(c.own, &own) as u8, n.day)));
    for (k, (n, m)) in top.iter().take(5).enumerate() {
        let ty = r1.y + 62.0 + k as f32 * 33.0;
        ui.title(&format!("{}", k + 1), r1.x + 14.0, ty + 4.0, 22.0, Theme::akzent());
        ui.text(&ui.fit(&n.head, 14.0, r1.w - 60.0), r1.x + 40.0, ty - 2.0, 14.0, Theme::text());
        ui.text(&medium_stil(m).0, r1.x + 40.0, ty + 14.0, 11.0, Theme::gedaempft());
    }
    let r2 = Rect::new(sx, r1.y + r1.h + 12.0, sw, 220.0);
    ui.card_titled(r2, crate::inhalt::t("ui.blog.geruechte"), Theme::gold());
    let gw = |n: &News| ["Gerücht", "baggert", "Spur", "verhandelt", "macht Ernst"].iter().any(|w| n.head.contains(w)); // roh
    let ger: Vec<&(News, String)> = liste.iter().filter(|(n, _)| gw(n)).take(5).collect();
    if ger.is_empty() { ui.text(crate::inhalt::t("ui.blog.keine_geruechte"), r2.x + 14.0, r2.y + 62.0, 14.0, Theme::text2()); }
    for (k, (n, _)) in ger.iter().enumerate() {
        let ty = r2.y + 62.0 + k as f32 * 30.0;
        let heiss = (n.head.len() + n.day as usize) % 5;
        for f in 0..5 { draw_circle(r2.x + 18.0 + f as f32 * 9.0, ty - 5.0, 3.5, if f <= heiss { Theme::problem() } else { Theme::ueberlagerung() }); }
        ui.text(&ui.fit(&n.head, 13.0, r2.w - 80.0), r2.x + 66.0, ty, 13.0, Theme::text());
    }
    let r3 = Rect::new(sx, r2.y + r2.h + 12.0, sw, (hoehe() - r2.y - r2.h - 40.0).max(80.0));
    ui.card_titled(r3, crate::inhalt::t("ui.blog.pk"), Theme::akzent());
    let pk = if c.press.is_some() { crate::inhalt::t("ui.pages.die_presse_wartet_auf_dich").to_string() } else { c.next_match().map(|f| crate::tf!("ui.blog.pk_vor", date::short(c.world.season, f.day.saturating_sub(1)))).unwrap_or_default() };
    ui.paragraph(&pk, r3.x + 14.0, r3.y + 62.0, 14.0, r3.w - 28.0, Theme::text());
}

/// Where everything on the press card goes. Narrow (beside the match report): the needles in one row under the head
/// instead of beside it. When it gets tight the press seats go first, then the answers scroll; the button always has
/// its own line at the bottom.
struct PresseMasse {
    /// Right edge of name, outlet and stance.
    kopf_bis: f32,
    zeiger: [Rect; 4],
    /// Centre height of the press seats.
    sitze: Option<f32>,
    frage: Rect,
    /// Top of the reaction to the last answer.
    reaktion: f32,
    /// The answers' area, and each answer in it when nothing is scrolled.
    feld: Rect,
    karten: Vec<Rect>,
    knopf: Rect,
}
/// `frage`, `reaktion` and `antworten` are the lines of the texts, `sitze`: there are press seats (no interview).
fn presse_masse(r: Rect, sitze: bool, frage: usize, reaktion: usize, antworten: &[usize]) -> PresseMasse {
    let schmal = r.w < 700.0;
    let spalten = if r.w > 900.0 { 2 } else { 1 };
    let kw = (r.w - 32.0 - (spalten as f32 - 1.0) * 10.0) / spalten as f32;
    let knopf = Rect::new(r.x + 16.0, r.y + r.h - 44.0, 220.0_f32.min(r.w - 32.0), 34.0);
    let zeiger = std::array::from_fn(|i| if schmal { let b = (r.w - 32.0) / 4.0; Rect::new(r.x + 16.0 + i as f32 * b, r.y + 152.0, b - 10.0, 28.0) } else { Rect::new(r.x + r.w * 0.58, r.y + 56.0 + i as f32 * 20.0, r.w * 0.42 - 16.0, 19.0) });
    let kopf_bis = if schmal { r.x + r.w - 16.0 } else { zeiger[0].x - 16.0 };
    let unter_kopf = r.y + if schmal { 188.0 } else { 154.0 };
    let bauen = |sitze: bool| {
        let fy = unter_kopf + if sitze { 52.0 } else { 8.0 };
        let fr = Rect::new(r.x + 16.0, fy, r.w - 32.0, 22.0 + frage as f32 * 25.0);
        let ry = fr.y + fr.h + 12.0;
        let oben = ry + if reaktion > 0 { 18.0 * reaktion as f32 + 12.0 } else { 0.0 };
        let mut karten = vec![];
        let mut y = oben;
        for zeile in antworten.chunks(spalten) {
            let h = 34.0 + zeile.iter().copied().max().unwrap_or(1) as f32 * 19.5;
            for k in 0..zeile.len() { karten.push(Rect::new(r.x + 16.0 + k as f32 * (kw + 10.0), y, kw, h)); }
            y += h + 8.0;
        }
        (fr, ry, oben, karten, y)
    };
    let mut sitze = sitze;
    let mut m = bauen(sitze);
    if sitze && m.4 > knopf.y { sitze = false; m = bauen(false); }
    let (frage, reaktion, oben, karten, unten) = m;
    // with room to spare the button follows the answers
    let knopf = Rect { y: knopf.y.min(unten + 4.0), ..knopf };
    PresseMasse { kopf_bis, zeiger, sitze: sitze.then_some(unter_kopf + 22.0), frage, reaktion, feld: Rect::new(r.x + 16.0, oben, r.w - 32.0, (knopf.y - 4.0 - oben).max(0.0)), karten, knopf }
}

pub fn press_card(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect) {
    use crate::inhalt::t;
    // an interview uses the same card: the show asks instead of the press room
    let gast = c.press.as_ref().and(c.me.sendung_aktiv.as_ref()).map(|x| x.0.clone());
    let st = c.me.sendung_stand.clone();
    let medium = crate::medien::MEDIEN[st.art as usize % crate::medien::MEDIEN.len()];
    ui.card_titled(r, t(if gast.is_some() { "ui.sendung.karte" } else { "vorbereitung.pk" }), Theme::akzent());
    // what the last answer brought (Fabian 29.11.: after the click, never on the card), on the day it was given
    let reaktion = if c.me.wirkung_tag == c.abs() && !c.me.letzte_wirkung.is_empty() { Some(c.me.letzte_wirkung.clone()) } else { None };
    let Some(pq) = c.press.clone() else {
        ui.text(t("ui.pages.gerade_steht_keine_pressekonferenz_an"), r.x + 16.0, r.y + 60.0, 17.0, Theme::text2());
        if let Some(w) = &reaktion { ui.text_semi(t("ui.presse.reaktion.titel"), r.x + 16.0, r.y + 100.0, 15.0, Theme::akzent()); ui.text_passend(w, r.x + 16.0, r.y + 124.0, 15.0, r.w - 32.0, 4, Theme::text()); }
        return;
    };
    // the journalist as a person: drawn face, name, outlet, style and attitude (medien.rs, medienpool.json)
    let j = pq.journalist as usize;
    let (jn, stil, haltung) = c.me.journalisten.get(j).cloned().unwrap_or_else(|| (t("ui.medien.pressestelle").to_string(), 0, 0.0));
    let blatt = c.blatt(j);
    let stil_t = t(&format!("md.ui.journalist.stil.{}", crate::medien::STILE[(stil as usize).min(3)]));
    let halt_t = t(if haltung > 15.0 { "md.ui.journalist.haltung.gut" } else if haltung < -15.0 { "md.ui.journalist.haltung.schlecht" } else { "md.ui.journalist.haltung.neutral" });
    // the beats (Fabian 24.11.): what this journalist mostly covers
    let faecher: Vec<&str> = c.faecher(j).iter().map(|f| t(&format!("md.ui.journalist.fach.{f}"))).collect();
    let land = crate::medien::land_kuerzel(&c.world.leagues[c.league()].land);
    let reihe: Vec<(String, u8, f32)> = if gast.is_some() { vec![] } else { c.me.journalisten.iter().take(7).cloned().collect() };
    let zeilen = ui.wrap(&pq.q, 19.0, r.w - 64.0);
    let spalten = if r.w > 900.0 { 2 } else { 1 };
    // room for the scroll bar on the right of every answer
    let aw = (r.w - 32.0 - (spalten as f32 - 1.0) * 10.0) / spalten as f32 - 34.0;
    let antworten: Vec<Vec<String>> = pq.answers.iter().map(|a| ui.wrap(&a.0, 15.0, aw)).collect();
    let rz = reaktion.as_ref().map_or(0, |w| ui.wrap(w, 14.0, r.w - 56.0).len().clamp(1, 3));
    let m = presse_masse(r, !reihe.is_empty(), zeilen.len(), rz, &antworten.iter().map(|z| z.len()).collect::<Vec<_>>());
    let (fx, fy, fr) = (r.x + 64.0, r.y + 100.0, 44.0);
    let jn = gast.clone().unwrap_or(jn);
    ui.presse_kopf(fx, fy, fr, &jn, crate::medien::pool_land(&jn));
    let kx = r.x + 124.0;
    let name = ui.fit(&jn, 20.0, m.kopf_bis - kx - 84.0);
    ui.text_semi(&name, kx, r.y + 84.0, 20.0, Theme::text());
    // the outlet's logo next to the name when a free one exists
    let lx = (kx + 10.0 + ui.measure_semi(&name, 20.0)).min(m.kopf_bis - 70.0);
    if let Some(name) = &gast { ui.medium_logo(Rect::new(lx, r.y + 64.0, 70.0, 26.0), name, land); }
    if !blatt.is_empty() { ui.medium_logo(Rect::new(lx, r.y + 64.0, 70.0, 26.0), &blatt, land); }
    if gast.is_some() {
        ui.text(&ui.fit(t(&format!("ui.sendung.art.{medium}")), 15.0, m.kopf_bis - kx), kx, r.y + 106.0, 15.0, Theme::text2());
        ui.text(&crate::tf!("ui.sendung.stand", st.gestellt + 1, st.gestellt as usize + 1 + pq.rest.len()), kx, r.y + 128.0, 14.0, Theme::akzent());
    } else {
        ui.text(&ui.fit(&format!("{} · {} · {}", if blatt.is_empty() { "–".to_string() } else { blatt.clone() }, stil_t, faecher.join(", ")), 15.0, m.kopf_bis - kx), kx, r.y + 106.0, 15.0, Theme::text2());
        ui.text(halt_t, kx, r.y + 128.0, 14.0, if haltung > 15.0 { Theme::gut() } else if haltung < -15.0 { Theme::problem() } else { Theme::gedaempft() });
    }
    // the needles: what the answer moves (media, board, fans, dressing room), current values
    let zeiger = [(t("ui.presse.medien"), c.media), (t("ui.presse.vorstand"), c.mensch.vorstand), (t("ui.presse.fans"), c.fans), (t("ui.presse.kabine"), c.mensch.teamgeist)];
    for ((n, w), z) in zeiger.iter().zip(m.zeiger) {
        let (anteil, farbe, wert) = ((*w / 100.0).clamp(0.0, 1.0), Theme::skala(40.0 + *w * 0.59), format!("{w:.0}"));
        let y = z.y + 14.0;
        // side by side: the bar under its name, below each other: between name and value
        let nw = if r.w < 700.0 { z.w - 28.0 } else { 104.0 };
        ui.text_passend(n, z.x, y, 13.0, nw, 1, Theme::text2());
        if r.w < 700.0 { ui.bar(z.x, z.y + 20.0, z.w, 6.0, anteil, farbe); } else { ui.bar(z.x + 110.0, y - 9.0, z.w - 154.0, 8.0, anteil, farbe); }
        ui.text_right(&wert, z.x + z.w, y, 13.0, Theme::text());
    }
    // the question as a speech bubble from the journalist, its tail behind the seats
    rrect(m.frage.x, m.frage.y, m.frage.w, m.frage.h, 12.0, Theme::erhoehung());
    if m.sitze.is_none() && r.w >= 700.0 { draw_triangle(vec2(fx - 8.0, fy + fr - 2.0), vec2(fx + 14.0, fy + fr - 2.0), vec2(fx + 2.0, m.frage.y + 1.0), Theme::erhoehung()); }
    // the press seats (Medien-Konzept 6.8): the journalists in a row, the one asking raised and ringed
    if let Some(mitte) = m.sitze { for (k, (n, _, hal)) in reihe.iter().enumerate() {
        let fragt = k == j;
        let (sx, sy) = (r.x + 40.0 + k as f32 * 52.0, mitte - if fragt { 3.0 * (ui.time * 4.0).sin().abs() } else { 0.0 });
        if fragt { draw_triangle(vec2(sx - 8.0, sy + 16.0), vec2(sx + 8.0, sy + 16.0), vec2(sx, m.frage.y + 1.0), Theme::erhoehung()); draw_circle(sx, sy, 20.0, alpha(Theme::akzent(), 0.35)); }
        ui.presse_kopf(sx, sy, if fragt { 18.0 } else { 15.0 }, n, crate::medien::pool_land(n));
        draw_circle(sx + 12.0, sy + 12.0, 4.0, if *hal > 15.0 { Theme::gut() } else if *hal < -15.0 { Theme::problem() } else { Theme::gedaempft() });
    } }
    for (i, z) in zeilen.iter().enumerate() { ui.text(z, r.x + 32.0, m.frage.y + 28.0 + i as f32 * 25.0, 19.0, Theme::text()); }
    // answers as tone cards: tone and the answer; what it brought shows above them after the click
    if let Some(w) = &reaktion {
        ui.text_passend(w, r.x + 28.0, m.reaktion + 14.0, 14.0, r.w - 56.0, rz, Theme::text2());
        draw_rectangle(r.x + 16.0, m.reaktion, 3.0, 18.0 * rz as f32, Theme::akzent());
    }
    // too many for the room: they scroll row by row, none is ever drawn cut off
    let reihen: Vec<&[Rect]> = m.karten.chunks(spalten).collect();
    let ende = reihen.last().map_or(0.0, |z| z[0].y + z[0].h);
    let sichtbar = reihen.iter().filter(|z| z[0].y >= ende - m.feld.h - 0.5).count().max(1);
    let start = scroll_schritt(ui, v, m.feld, reihen.len(), sichtbar, 1.0);
    let hoch = reihen.get(start).map_or(0.0, |z| z[0].y - m.feld.y);
    let mut picked = None;
    for (i, (zeilen, k)) in antworten.iter().zip(&m.karten).enumerate() {
        let kr = Rect { y: k.y - hoch, w: k.w - if reihen.len() > sichtbar && (i + 1) % spalten == 0 { 14.0 } else { 0.0 }, ..*k };
        let key = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5][i.min(4)];
        if is_key_pressed(key) { picked = Some(i); }
        if i / spalten < start || (i / spalten > start && kr.y + kr.h > m.feld.y + m.feld.h + 0.5) { continue; }
        let hover = ui.hover(kr);
        rrect(kr.x, kr.y, kr.w, kr.h, 10.0, if hover { alpha(Theme::akzent(), 0.18) } else { Theme::erhoehung() });
        let ton_n = t(&format!("md.ui.ton.{}", crate::medien::TOENE[(pq.answers[i].1 % 10) as usize % crate::medien::TOENE.len()]));
        ui.text_semi(&format!("{}  {}", i + 1, ton_n), kr.x + 12.0, kr.y + 19.0, 14.0, Theme::akzent());
        for (n, l) in zeilen.iter().enumerate() { ui.text(l, kr.x + 12.0, kr.y + 39.0 + n as f32 * 19.5, 15.0, Theme::text()); }
        if ui.hit(kr) { picked = Some(i); }
    }
    if ui.button(m.knopf, t(if gast.is_none() { "ui.pages.nicht_hingehen" } else if st.gestellt == 0 { "ui.sendung.nicht_hingehen" } else { "ui.sendung.abbrechen" }), false) { c.answer_press(None); return; }
    if let Some(i) = picked {
        c.answer_press(Some(i));
        v.scrolls.remove(&(m.feld.x as i32, m.feld.y as i32)); // the next question starts at its first answer
        ui.play(crate::id("bestaetigt"));
    }
}

/// Wrapped lines, at most `max` of them, the last one ending in an ellipsis when the text goes on.
fn zeilen_bis(ui: &Ui, text: &str, size: f32, w: f32, max: usize) -> Vec<String> {
    let mut z = ui.wrap(text, size, w);
    if z.len() > max { z.truncate(max); if let Some(l) = z.last_mut() { *l = ui.fit(&format!("{l} …"), size, w); } }
    z
}
/// The newspaper (Fabian 24.11.: more like a real paper): masthead with date line, the newest story as the lead over
/// the full width, the others in three columns with their outlet as a kicker; the wheel turns the pages.
pub(super) fn zeitung(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let area = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card(area);
    // paper tone over the card
    rrect(area.x + 6.0, area.y + 6.0, area.w - 12.0, area.h - 12.0, 8.0, alpha(hex(0xd9c9a3), 0.10));
    let (x, w) = (area.x + 28.0, area.w - 56.0);
    let ink = Theme::text();
    // the masthead: name, double rule, date line
    let kopf = crate::inhalt::t("ui.zeitung.kopf");
    let kw = ui.measure_title(kopf, 46.0);
    ui.title(kopf, x + (w - kw) / 2.0, area.y + 62.0, 46.0, ink);
    let datum = date::long(c.world.season, c.world.day);
    let ausgabe = crate::tf!("ui.zeitung.ausgabe", crate::date::seit_start(c.abs()) / 7 + 1);
    ui.text(&datum, x, area.y + 88.0, 13.0, Theme::text2());
    ui.text_center(crate::inhalt::t("ui.zeitung.motto"), x + w / 2.0, area.y + 88.0, 13.0, Theme::text2());
    ui.text_right(&ausgabe, x + w, area.y + 88.0, 13.0, Theme::text2());
    draw_rectangle(x, area.y + 96.0, w, 2.0, ink);
    draw_rectangle(x, area.y + 100.0, w, 1.0, ink);
    if c.feed.is_empty() { ui.text(crate::inhalt::t("ui.zeitung.leer"), x, area.y + 140.0, 16.0, Theme::text2()); return; }
    // one page: the lead and six more; the wheel goes a page further
    let seite_n = 7usize;
    let seiten = c.feed.len().div_ceil(seite_n);
    let seite = scroll_rows(ui, v, area, seiten, 1).min(seiten - 1);
    let teil: Vec<&crate::game::News> = c.feed.iter().skip(seite * seite_n).take(seite_n).collect();
    let mut y = area.y + 130.0;
    if let Some(n) = teil.first() {
        ui.text_semi(&format!("{} · {}", n.paper.to_uppercase(), date::short(n.season, n.day)), x, y, 12.0, Theme::akzent());
        let kz = zeilen_bis(ui, &n.head, 34.0, w, 2);
        for (k, l) in kz.iter().enumerate() { ui.title(l, x, y + 38.0 + k as f32 * 38.0, 34.0, ink); }
        y += 38.0 * kz.len() as f32 + 22.0;
        // the lead text in two columns
        let sw = (w - 30.0) / 2.0;
        let zl = zeilen_bis(ui, &n.text, 16.0, sw, 10);
        let halb = zl.len().div_ceil(2);
        for (k, l) in zl.iter().enumerate() { let (sx, sy) = if k < halb { (x, y + k as f32 * 21.0) } else { (x + sw + 30.0, y + (k - halb) as f32 * 21.0) }; ui.text(l, sx, sy, 16.0, Theme::text2()); }
        if halb > 0 { draw_rectangle(x + sw + 14.0, y - 14.0, 1.0, halb as f32 * 21.0, alpha(ink, 0.25)); }
        y += halb.max(1) as f32 * 21.0 + 14.0;
        draw_rectangle(x, y, w, 1.0, ink);
        y += 30.0;
    }
    // the other stories: three columns, two rows
    let cw = (w - 2.0 * 28.0) / 3.0;
    let zeile_h = ((area.y + area.h - 40.0 - y) / 2.0).max(80.0);
    for (k, n) in teil.iter().skip(1).enumerate() {
        let (sp, rz) = (k % 3, k / 3);
        let (sx, sy) = (x + sp as f32 * (cw + 28.0), y + rz as f32 * zeile_h);
        if sp > 0 { draw_rectangle(sx - 14.0, sy - 14.0, 1.0, zeile_h - 22.0, alpha(ink, 0.25)); }
        ui.text_semi(&format!("{} · {}", n.paper.to_uppercase(), date::short(n.season, n.day)), sx, sy, 11.0, Theme::akzent());
        let kz = zeilen_bis(ui, &n.head, 20.0, cw, 2);
        for (i, l) in kz.iter().enumerate() { ui.text_semi(l, sx, sy + 26.0 + i as f32 * 24.0, 20.0, ink); }
        let ty = sy + 26.0 + kz.len() as f32 * 24.0 + 4.0;
        let platz = (((sy + zeile_h - 30.0) - ty) / 19.0).max(1.0) as usize;
        for (i, l) in zeilen_bis(ui, &n.text, 14.0, cw, platz).iter().enumerate() { ui.text(l, sx, ty + i as f32 * 19.0, 14.0, Theme::text2()); }
    }
    ui.text_right(&crate::tf!("ui.zeitung.seite", seite + 1, seiten), x + w, area.y + area.h - 18.0, 13.0, Theme::gedaempft());
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frei(a: Rect, b: Rect) -> bool { a.x + a.w <= b.x + 0.1 || b.x + b.w <= a.x + 0.1 || a.y + a.h <= b.y + 0.1 || b.y + b.h <= a.y + 0.1 }
    /// Fabian 23.12.: beside the match report the outlet lay over the needles and the button over the fifth answer.
    /// In no width, height and length of the texts does one part of the card lie on another or stick out of it.
    #[test]
    fn pressekarte_ohne_ueberlappung() {
        for w in [400.0, 453.0, 560.0, 699.0, 700.0, 901.0, 1370.0, 2000.0] { for h in [560.0, 650.0, 760.0, 900.0] { for sitze in [true, false] { for frage in 1..=4 { for reaktion in 0..=3 { for n in 3..=5 { for z in 1..=3 {
            let r = Rect::new(20.0, 60.0, w, h);
            let m = presse_masse(r, sitze, frage, reaktion, &vec![z; n]);
            let lage = format!("{w}x{h} seats {sitze} question {frage} reaction {reaktion} answers {n}x{z}");
            let kopf = Rect::new(r.x + 20.0, r.y + 56.0, m.kopf_bis - r.x - 20.0, 90.0);
            let mut teile = vec![kopf, m.frage, m.feld, m.knopf];
            teile.extend(m.zeiger);
            if let Some(y) = m.sitze { teile.push(Rect::new(r.x + 16.0, y - 22.0, 360.0, 42.0)); }
            if reaktion > 0 { teile.push(Rect::new(r.x + 16.0, m.reaktion, r.w - 32.0, 18.0 * reaktion as f32)); }
            for (i, a) in teile.iter().enumerate() {
                assert!(a.x >= r.x && a.x + a.w <= r.x + r.w && a.y >= r.y && a.y + a.h <= r.y + r.h, "{lage}: {a:?} sticks out");
                for b in &teile[i + 1..] { assert!(frei(*a, *b), "{lage}: {a:?} on {b:?}"); }
            }
            assert_eq!(m.karten.len(), n);
            for (i, a) in m.karten.iter().enumerate() {
                assert!(a.h >= 34.0 + z as f32 * 19.5 && a.h <= m.feld.h + 0.5, "{lage}: an answer fits whole");
                for b in &m.karten[i + 1..] { assert!(frei(*a, *b), "{lage}"); }
            }
        } } } } } } }
    }
}
