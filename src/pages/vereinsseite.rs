//! The tabs of a club's page (Page::Vereine, welt.rs draws the choice of the club and the hero): overview, squad, youth,
//! fixtures, team report, transfers, stadium, history. What the scouts do not know is shown as they show it.
use super::*;

pub(super) const REITER: [&str; 8] = ["ui.nt.reiter.ueberblick", "ui.menu.kader", "ui.menu.jugend", "ui.spielplan.seite", "ui.vs.report", "ui.menu.transfers", "ui.menu.stadion", "ui.menu.geschichte"];
pub(super) const KADER: usize = 1;
pub(super) const SPIELPLAN: usize = 3;

pub(super) fn inhalt(ui: &mut Ui, v: &mut View, c: &mut Career, k: usize, r: Rect, farbe: Color) {
    match v.tab {
        KADER => kader(ui, v, c, k, r, farbe),
        2 => jugend(ui, v, c, k, r, farbe),
        SPIELPLAN => spielplan(ui, v, c, k, r, farbe),
        4 => report(ui, v, c, k, r, farbe),
        5 => wechsel(ui, v, c, k, r, farbe),
        6 => stadion(ui, c, k, r, farbe),
        7 => historie(ui, v, c, k, r, farbe),
        _ => ueberblick(ui, v, c, k, r, farbe),
    }
}

/// A heading with a line in the club's colour at the width of `r`; the y below it.
pub(super) fn abschnitt(ui: &Ui, r: Rect, titel: &str, y: f32, farbe: Color) -> f32 {
    let f = farbe_lesbar(farbe);
    ui.text_semi(&ui.fit(&titel.to_uppercase(), 13.0, r.w), r.x, y + 12.0, 13.0, f);
    draw_rectangle(r.x, y + 18.0, r.w, 2.0, alpha(f, 0.5));
    y + 30.0
}
/// Two columns with their scrolling: the left one `anteil` of the width.
fn spalten(r: Rect, anteil: f32) -> (Rect, Rect) {
    let w = (r.w - 24.0) * anteil;
    (Rect::new(r.x, r.y, w, r.h), Rect::new(r.x + w + 24.0, r.y, r.w - w - 24.0, r.h))
}
/// Three columns of the same width.
fn drei(r: Rect) -> [Rect; 3] {
    let w = (r.w - 56.0) / 3.0;
    [0.0, 1.0, 2.0].map(|i| Rect::new(r.x + i * (w + 28.0), r.y, w, r.h))
}
/// The panel of a column: a little wider than its content, so the scroll bar stands beside it.
fn rahmen(r: Rect) -> Rect { Rect::new(r.x - 8.0, r.y, r.w + 20.0, r.h) }
/// A label on the left, its value on the right; the y of the next line.
fn zeile(ui: &Ui, r: Rect, y: f32, name: &str, wert: &str) -> f32 {
    let w = ui.fit(wert, 15.0, r.w * 0.66);
    ui.text(&ui.fit(name, 14.0, r.w - ui.measure(&w, 15.0) - 12.0), r.x, y + 14.0, 14.0, Theme::text2());
    ui.text_right(&w, r.x + r.w, y + 14.0, 15.0, Theme::text());
    y + 26.0
}
fn hinweis(ui: &Ui, r: Rect, y: f32, text: &str) -> f32 { ui.paragraph(text, r.x, y + 14.0, 14.0, r.w, Theme::gedaempft()) + 8.0 }

// ---------------------------------------------------------------- 1 overview
fn ueberblick(ui: &mut Ui, v: &mut View, c: &Career, k: usize, r: Rect, farbe: Color) {
    let t = crate::inhalt::t;
    let cl = &c.world.clubs[k];
    let [l, m, o] = drei(r);
    // left: the people, the rivals and, where the column has room for them, the key players
    let s = bereich(ui, v, rahmen(l));
    let mut y = trainer_block(ui, cl, l, l.y + 4.0 - s, farbe);
    // the people the leadership data name for this club; nobody is made up here
    let direktor = c.sportdirektor(k);
    let mut leute: Vec<(&str, String)> = ["president", "chairman", "owner", "ceo", "sporting_director"].into_iter() // roh
        .filter(|a| direktor.is_none() || *a != "sporting_director").filter_map(|a| crate::vereinsfuehrung::person(&cl.name, &[a]).map(|n| (a, n))).collect(); // roh
    // the sporting director in office in this career, last, so what is known about him stands right below; then who supports him
    leute.extend(direktor.map(|d| ("sporting_director", d.name.clone()))); // roh
    if !leute.is_empty() {
        y = abschnitt(ui, l, t("ui.vs.leute"), y + 6.0, farbe);
        let zeile = |ui: &mut Ui, y: f32, amt: &str, name: &str| {
            ui.personal_kopf(l.x + 16.0, y + 14.0, 14.0, &cl.name, name, crate::ui::Rolle::Stab);
            ui.text(&ui.fit(name, 14.0, l.w * 0.5), l.x + 40.0, y + 19.0, 14.0, Theme::text());
            ui.text_right(&ui.fit(t(&format!("ui.vs.amt.{amt}")), 13.0, l.w * 0.36), l.x + l.w, y + 19.0, 13.0, Theme::text2());
            y + 34.0
        };
        for (amt, name) in &leute { y = zeile(ui, y, amt, name); }
        if let Some(d) = direktor {
            y = ui.paragraph(&c.direktor_saetze(d).join(" "), l.x, y + 12.0, 13.0, l.w, Theme::text2());
            if d.herkunft != crate::sportdirektor::Herkunft::Erfunden { y = ui.paragraph(t("ui.sdir.hinweis"), l.x, y + 4.0, 12.0, l.w, Theme::gedaempft()); }
            if let Some((_, name)) = &d.hilft { y = zeile(ui, y, "sporting_support", name); } // roh
        }
    }
    y = rivalen_block(ui, v, c, k, l, y, farbe);
    let frei = l.y + l.h - (y + s) - 48.0;
    let schluessel = if frei >= 104.0 { c.leistungstraeger(k) } else { vec![] };
    if !schluessel.is_empty() {
        y = abschnitt(ui, l, t("ui.pages.leistungstraeger"), y + 8.0, farbe);
        super::vorbereitung::gefahr_karten(ui, v, c, &schluessel, Rect::new(l.x, y, l.w, frei.min(190.0)));
        y += frei.min(190.0);
    }
    bereich_ende(rahmen(l), s, y);
    // right: its facilities and where it lies among the clubs of its league; a click on a point opens that club
    ui.zentrum(o.x, o.y + 4.0, o.w, c.zentrum(k), k != c.own);
    let y = abschnitt(ui, o, t("ui.vs.lage"), o.y + 58.0, farbe);
    let (mut zoom, mut off) = (v.karte_zoom, v.karte_off);
    let klick = crate::geo::karte(ui, Rect::new(o.x, y, o.w, o.y + o.h - y), &c.world, &c.world.leagues[cl.league].teams, Some(k), &mut zoom, &mut off);
    (v.karte_zoom, v.karte_off) = (zoom, off);
    if let Some(x) = klick { v.verein_oeffnen(c, x, v.tab); }

    let s = bereich(ui, v, rahmen(m));
    let mut y = abschnitt(ui, m, t("ui.feier.d.saison"), m.y + 4.0 - s, farbe);
    let n = c.world.leagues[cl.league].teams.len();
    let tab = c.world.table(cl.league);
    match tab.iter().position(|x| x.club == k && x.p > 0) {
        Some(i) => {
            y = zeile(ui, m, y, t("ui.vs.platz"), &crate::tf!("ui.vs.platz_von", i + 1, n, tab[i].pts));
            let f = &tab[i].form[tab[i].form.len().saturating_sub(5)..];
            ui.text(t("live.ueb.form"), m.x, y + 16.0, 14.0, Theme::text2());
            form_squares(ui, m.x + m.w - f.len() as f32 * 26.0 + 4.0, y, f);
            y += 30.0;
        }
        None => y = zeile(ui, m, y, t("ui.vs.platz"), t("ui.vs.noch_kein_spiel")),
    }
    if cl.goal_pos > 0 {
        // the top places below the first tier lead up, not to Europe
        let wort = match crate::mensch::ziel_wort(cl.goal_pos, n) { w if w == t("mk.tv.familie.europa") && c.world.leagues[cl.league].stufe > 1 => t("wb.zone.aufstieg"), w => w };
        y = zeile(ui, m, y, t("ui.vs.ziel"), &crate::tf!("ui.vs.ziel_text", wort, cl.goal_pos));
    }
    ui.text(t("ui.vs.ruf"), m.x, y + 14.0, 14.0, Theme::text2());
    ui.sterne(m.x + m.w - 72.0, y + 10.0, (cl.rep / 10.0).round() / 2.0, 6.5);
    y += 26.0;
    if let Some(i) = finanzstufe(c, k) { y = zeile(ui, m, y, t("ui.vs.finanzen"), t(&format!("ui.vs.finanzen.{i}"))); }
    let fx = spiele_des_vereins(c, k);
    let (mut letzte, kommende): (Vec<_>, Vec<_>) = fx.iter().partition(|x| x.f.hg >= 0);
    letzte.reverse();
    // as many matches as the column has room for
    let n = ((m.y + m.h - (y + s) - 92.0) / 52.0).clamp(4.0, 8.0) as usize;
    for (titel, liste) in [("ui.cup.letzte", letzte), ("ui.cup.naechste", kommende)] {
        y = abschnitt(ui, m, t(titel), y + 8.0, farbe);
        if liste.is_empty() { y = hinweis(ui, m, y, t("ui.cup.keine")); }
        for x in liste.into_iter().take(n) {
            let zr = Rect::new(m.x - 4.0, y, m.w + 8.0, 25.0);
            if ui.hover(zr) { rrect(zr.x, zr.y, zr.w, zr.h, 4.0, Theme::erhoehung()); }
            let heim = x.f.h == k;
            let g = c.world.club(if heim { x.f.a } else { x.f.h });
            wo_streifen(c, x.wo, m.x, y + 3.0, 19.0);
            ui.text(&date::short(c.world.season, x.f.day), m.x + 12.0, y + 17.0, 12.0, Theme::text2());
            ui.club_crest(m.x + 96.0, y + 12.0, 8.0, g.id, hex(g.c1), &g.short);
            ui.text(&ui.fit(&g.name, 14.0, m.w - 190.0), m.x + 110.0, y + 17.0, 14.0, Theme::text());
            ui.text_center(t(if x.neutral { "ui.vk.neutral" } else if heim { "ui.vk.heim" } else { "ui.vk.auswaerts" }), m.x + m.w - 64.0, y + 17.0, 13.0, Theme::text2());
            let (g, gg) = if heim { (x.f.hg, x.f.ag) } else { (x.f.ag, x.f.hg) };
            let col = if x.f.hg < 0 { Theme::text2() } else if g > gg { Theme::gut() } else if g < gg { Theme::problem() } else { Theme::achtung() };
            ui.text_right(&if x.f.hg >= 0 { format!("{}–{}", x.f.hg, x.f.ag) } else { crate::ligaregeln::zeit_text(x.f.zeit) }, m.x + m.w, y + 17.0, 14.0, col); // roh
            if ui.hit(zr) { bericht_oeffnen(v, k, x); }
            y += 26.0;
        }
    }
    bereich_ende(rahmen(m), s, y);
}
/// A club's money in one of four levels against the middle of its league (vereinswelt.toml), 4 when it is in debt.
/// Never an amount. None without money of its own (second teams) or without figures.
fn finanzstufe(c: &Career, k: usize) -> Option<usize> {
    let w = &c.world;
    if w.erste_von(k).is_some() || w.revenue(k) <= 0.0 { return None; }
    if w.clubs[k].balance < 0.0 { return Some(4); }
    let mut e: Vec<f64> = w.leagues[w.clubs[k].league].teams.iter().filter(|&&x| w.erste_von(x).is_none()).map(|&x| w.revenue(x)).collect();
    e.sort_by(f64::total_cmp);
    let q = w.revenue(k) / e[e.len() / 2].max(1.0);
    Some(crate::mensch::arr("vereinswelt", "vereinsseite.finanzstufen").iter().filter(|g| q >= g.as_f64().unwrap_or(f64::MAX)).count()) // roh
}
/// The match report of a fixture: the window of the club's matches with it chosen.
fn bericht_oeffnen(v: &mut View, k: usize, x: &VereinsSpiel) { v.spiel_wahl = Some((x.f.day, x.f.h, x.f.a)); v.modal = Modal::Spielplan(k); }

// ---------------------------------------------------------------- 2 squad, 3 youth
/// The columns of a player's row: text key and distance of their right edge from the row's. A wide list has more of them.
fn spieler_spalten(w: f32, potenzial: bool) -> Vec<(&'static str, f32)> {
    let wert = if potenzial { "ui.kader.kopf.potenzial" } else { "ui.kader.kopf.marktwert" };
    if w < BREIT { return vec![("ui.kader.kopf.alter", 336.0), ("ui.kader.kopf.form", 288.0), ("ui.kader.kopf.vertrag", 212.0), (wert, 62.0)]; }
    let s = (w * 0.66 - 62.0) / 9.8;
    [("ui.kader.kopf.alter", 7.7), ("ui.kader.kopf.spiele", 6.7), ("ui.kader.kopf.tore", 5.8), ("ui.kader.kopf.vorlagen", 4.8), ("ui.pages.note", 3.6), ("ui.kader.kopf.form", 2.7), ("ui.kader.kopf.vertrag", 1.4), (wert, 0.0)]
        .map(|(key, n)| (key, 62.0 + n * s)).to_vec()
}
/// From this width on a list of players has the season's figures and the nationality too.
const BREIT: f32 = 900.0;
/// Head of the columns `spieler_zeile` fills.
fn spieler_kopf(ui: &Ui, r: Rect, y: f32, potenzial: bool) {
    ui.text_semi(crate::inhalt::t("ui.kader.kopf.name"), r.x + 94.0, y + 11.0, 11.0, Theme::gedaempft());
    if r.w >= BREIT { ui.text_semi(&crate::inhalt::t("ui.nation").to_uppercase(), r.x + r.w * 0.34, y + 11.0, 11.0, Theme::gedaempft()); }
    for (key, x) in spieler_spalten(r.w, potenzial) { ui.text_right(crate::inhalt::t(key), r.x + r.w - x, y + 11.0, 11.0, Theme::gedaempft()); }
}
/// One player, the `i`th of his list: photo, number, position, name with what keeps him out or whose he is, then the
/// columns of `spieler_spalten` and his strength as known; a click opens him.
fn spieler_zeile(ui: &mut Ui, v: &mut View, c: &Career, (i, p): (usize, usize), k: usize, r: Rect, y: f32, potenzial: bool) {
    let pl = &c.world.players[p];
    let rr = Rect::new(r.x - 4.0, y, r.w + 8.0, 24.0);
    if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, Theme::erhoehung()); } else if i % 2 == 0 { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, alpha(Theme::text(), 0.035)); }
    ui.player_photo(r.x + 10.0, y + 12.0, 10.0, pl.id, &pl.name);
    ui.text_semi(&nr_text(pl.no), r.x + 26.0, y + 17.0, 13.0, Theme::gedaempft());
    ui.pos_tag(r.x + 50.0, y + 12.0, pos_de(&pl.pos));
    let lage = status(c, p, k);
    let breit = r.w >= BREIT;
    let platz = if breit { r.w * 0.34 - 106.0 } else { r.w - 94.0 - 366.0 };
    let name = ui.fit(&pl.name, 14.0, if lage.is_some() { platz * 0.6 } else { platz });
    ui.text(&name, r.x + 94.0, y + 17.0, 14.0, Theme::text());
    if let Some((text, farbe)) = lage { let x = ui.measure(&name, 14.0) + 8.0; ui.text(&ui.fit(&text, 12.0, platz - x), r.x + 94.0 + x, y + 17.0, 12.0, farbe); }
    if breit { ui.text(&ui.fit(&crate::nationen::name_anzeige(&c.world, pl.nat), 13.0, r.w * 0.12), r.x + r.w * 0.34, y + 17.0, 13.0, Theme::text2()); }
    let (spiele, tore, vorlagen) = pl.saison_zahlen();
    let note = |n: Option<f32>, g: String| match n { Some(n) => (g, if n >= 7.0 { Theme::gut() } else if n < 6.0 { Theme::problem() } else { Theme::text2() }), None => ("–".to_string(), Theme::gedaempft()) };
    for (key, x) in spieler_spalten(r.w, potenzial) {
        let (text, farbe) = match key {
            "ui.kader.kopf.alter" => (pl.age.to_string(), Theme::text2()),
            "ui.kader.kopf.spiele" => (spiele.to_string(), Theme::text2()),
            "ui.kader.kopf.tore" => (tore.to_string(), Theme::text2()),
            "ui.kader.kopf.vorlagen" => (vorlagen.to_string(), Theme::text2()),
            "ui.pages.note" => note((pl.rn > 0).then(|| pl.avg_rating()), dez2(pl.avg_rating())),
            "ui.kader.kopf.form" => { let f = form5(pl); note(f, format!("{:.1}", f.unwrap_or(0.0))) }
            "ui.kader.kopf.vertrag" => (c.vertrag_text(p), Theme::text2()),
            "ui.kader.kopf.potenzial" => (crate::scouting::spanne_text(c.anzeige_pot_range(p)), Theme::text2()),
            _ => (c.wert_text(p), Theme::text2()),
        };
        ui.text_right(&text, r.x + r.w - x, y + 17.0, 13.0, farbe);
    }
    staerke_schmal(ui, c, p, r.x + r.w - 16.0, y + 12.0, 30.0);
    if ui.hit(rr) { v.modal = Modal::Player(p); }
}
/// Injured, suspended, with a move agreed, on loan here or out on loan.
fn status(c: &Career, p: usize, k: usize) -> Option<(String, Color)> {
    let pl = &c.world.players[p];
    let name = |x: usize| c.world.club(x).short.clone();
    if pl.inj > 0 { return Some((crate::tf!("ui.vs.verletzt", pl.inj), Theme::problem())); }
    if c.world.gesperrt(p) { return Some((crate::inhalt::t("ui.wort.gesperrt").to_string(), Theme::achtung())); }
    // signed for another club, or for this one, from a later window on
    if let Some(w) = c.fester_wechsel(p) { return Some((format!("→ {}, {}", name(w.nach), crate::wechseltermin::tag(w.ab)), Theme::akzent())); }
    let l = pl.leihe.as_ref()?;
    if l.von == k && pl.team != k as i32 { return (pl.team >= 0).then(|| (crate::tf!("ui.vs.leihe_bei", name(pl.team as usize), l.rueckkehr()), Theme::akzent())); }
    Some((crate::tf!("ui.vs.leihe_von", name(l.von), l.rueckkehr()), Theme::akzent()))
}
fn kader(ui: &mut Ui, v: &mut View, c: &Career, k: usize, r: Rect, farbe: Color) {
    let t = crate::inhalt::t;
    let mut sq = c.world.clubs[k].squad.clone();
    sq.retain(|&p| c.world.players[p].youth == 0);
    sq.sort_by_cached_key(|&p| std::cmp::Reverse(c.staerke_schluessel(p)));
    spieler_kopf(ui, r, r.y - 4.0, false);
    let r = Rect::new(r.x, r.y + 12.0, r.w, r.h - 12.0);
    let s = bereich(ui, v, rahmen(r));
    let mut y = r.y + 4.0 - s;
    if sq.is_empty() { y = hinweis(ui, r, y, t("ui.vs.kein_kader")); }
    let mut gruppen: Vec<(&str, Vec<usize>)> = [("aka.pos.tw", 0usize), ("achse.Abwehr", 1), ("gb2.vgl.mittel", 2), ("bericht.achse.angriff", 3)].into_iter()
        .map(|(key, g)| (key, sq.iter().copied().filter(|&p| part_of(&c.world.players[p].pos) == g).collect())).collect();
    gruppen.push(("ui.kader.reiter_verliehen", gemerkt(c, k).0.clone()));
    for (key, liste) in gruppen {
        if liste.is_empty() { continue; }
        y = abschnitt(ui, r, t(key), y, farbe) - 4.0;
        for p in liste.into_iter().enumerate() { spieler_zeile(ui, v, c, p, k, r, y, false); y += 25.0; }
        y += 6.0;
    }
    bereich_ende(rahmen(r), s, y);
}
type Gemerkt = std::rc::Rc<(Vec<usize>, Vec<(usize, u32, u32)>)>;
/// What takes a look at every player of the world: the club's players out on loan and its hall of fame. Worked out anew
/// every two seconds, not in every frame.
fn gemerkt(c: &Career, k: usize) -> Gemerkt {
    thread_local! { static M: std::cell::RefCell<Option<((usize, usize), f64, Gemerkt)>> = const { std::cell::RefCell::new(None) }; }
    let (key, jetzt) = ((k, c.world.players.len()), get_time());
    M.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(x) = m.as_ref().filter(|x| x.0 == key && jetzt - x.1 < 2.0) { return x.2.clone(); }
        let weg = (0..c.world.players.len()).filter(|&p| { let pl = &c.world.players[p]; pl.team >= 0 && pl.team != k as i32 && pl.leihe.as_ref().is_some_and(|l| l.von == k) }).collect();
        let g = std::rc::Rc::new((weg, super::verein::ruhm(c, k)));
        *m = Some((key, jetzt, g.clone()));
        g
    })
}
fn jugend(ui: &mut Ui, v: &mut View, c: &Career, k: usize, r: Rect, farbe: Color) {
    let t = crate::inhalt::t;
    // left: strength of the youth work and, below it, the second team (or the first team of a second one)
    let (l, r) = spalten(r, 0.34);
    let y = l.y + 4.0;
    let j = c.jugendstaerke(k);
    let titel = if k == c.own { t("ui.jugend.staerke").to_string() } else { crate::tf!("ui.zentrum.geschaetzt", t("ui.jugend.staerke")) };
    let y1 = abschnitt(ui, l, &titel, y, farbe);
    ui.sterne(l.x + l.w - 69.0, y + 7.0, j.wert / 2.0, 6.5);
    let y1 = jugend_teile(ui, &j, Rect::new(l.x, y1 + 8.0, l.w, 0.0));
    let (titel, andere) = match (c.world.zweite_von(k), c.world.erste_von(k)) { (_, Some(e)) => ("ui.vs.erste", Some(e)), (z, None) => ("ui.game.zweite_mannschaft", z) };
    let y2 = abschnitt(ui, l, t(titel), y1 + 6.0, farbe);
    match andere {
        Some(z) => {
            let zc = &c.world.clubs[z];
            let zr = Rect::new(l.x - 4.0, y2, l.w + 8.0, 44.0);
            if ui.hover(zr) { rrect(zr.x, zr.y, zr.w, zr.h, 4.0, Theme::erhoehung()); }
            ui.club_crest(l.x + 18.0, y2 + 22.0, 15.0, zc.id, hex(zc.c1), &zc.short);
            ui.text_semi(&ui.fit(&zc.name, 15.0, l.w - 50.0), l.x + 44.0, y2 + 18.0, 15.0, Theme::text());
            let liga = c.world.leagues[zc.league].anzeige();
            let zeile = match c.world.platz_gespielt(z) { Some(p) => format!("{liga} · {}", crate::tf!("ui.verein.chip_platz", p)), None => liga };
            ui.text(&ui.fit(&zeile, 13.0, l.w - 50.0), l.x + 44.0, y2 + 36.0, 13.0, Theme::text2());
            if ui.hit(zr) { v.verein_oeffnen(c, z, v.tab); }
        }
        None => { hinweis(ui, l, y2, t("ui.vs.keine_zweite")); }
    }
    let s = bereich(ui, v, rahmen(r));
    let mut y = r.y + 4.0 - s;
    // the young players of the first team
    let bis = crate::regeln::f("vereinswelt", "vereinsseite.jung_bis") as u8; // roh
    let mut jung: Vec<usize> = c.world.clubs[k].squad.iter().copied().filter(|&p| c.world.players[p].youth == 0 && c.world.players[p].age <= bis).collect();
    jung.sort_by_cached_key(|&p| std::cmp::Reverse(c.staerke_schluessel(p)));
    y = abschnitt(ui, r, &crate::tf!("ui.vs.jung", bis), y, farbe) - 4.0;
    if jung.is_empty() { y = hinweis(ui, r, y, t("ui.vs.keine_jungen")); } else { spieler_kopf(ui, r, y - 2.0, true); y += 14.0; }
    for p in jung.into_iter().enumerate() { spieler_zeile(ui, v, c, p, k, r, y, true); y += 25.0; }
    y += 8.0;
    // the U19 and U17: our own, and those of the clubs in our youth leagues
    let mut einer = false;
    for (i, u) in [(1usize, 19u8), (0, 17)] {
        let titel = crate::tf!("ui.vs.jugendkader", u);
        if k == c.own {
            let sq = c.youth_squad(u);
            if sq.is_empty() { continue; }
            einer = true;
            y = abschnitt(ui, r, &titel, y, farbe) - 4.0;
            spieler_kopf(ui, r, y - 2.0, true);
            y += 14.0;
            for p in sq.into_iter().enumerate() { spieler_zeile(ui, v, c, p, k, r, y, true); y += 25.0; }
        } else if let Some(x) = c.youth[i].rows.iter().find(|x| !x.own && x.verein == k && !x.kader.is_empty()) {
            einer = true;
            y = abschnitt(ui, r, &titel, y, farbe) - 4.0;
            // by line and name: an order by talent would say more than the line itself
            let mut sq: Vec<&crate::game::YSpieler> = x.kader.iter().collect();
            sq.sort_by_key(|s| (part_of(&s.pos), s.name.clone()));
            for s in sq { jugend_zeile(ui, s, r.x, y + 16.0, r.w); y += 25.0; }
        }
        y += 8.0;
    }
    if !einer { y = abschnitt(ui, r, t("ui.vs.jugendkader_titel"), y, farbe) - 4.0; y = hinweis(ui, r, y, t("ui.vs.kein_jugendkader")); }
    bereich_ende(rahmen(r), s, y);
}

// ---------------------------------------------------------------- 4 fixtures
fn spielplan(ui: &mut Ui, v: &mut View, c: &Career, k: usize, r: Rect, farbe: Color) {
    let fx = spiele_des_vereins(c, k);
    if fx.is_empty() {
        hinweis(ui, r, r.y, crate::inhalt::t(if c.world.leagues[c.world.clubs[k].league].ohne_spiele() { "ui.vs.nur_beobachtet" } else { "ui.vs.keine_spiele" }));
        return;
    }
    // left what is played, open at the last match; right what is to come
    let (alt, neu): (Vec<_>, Vec<_>) = fx.into_iter().partition(|x| x.f.hg >= 0);
    let (l, m) = spalten(r, 0.5);
    for (sp, titel, liste, wahl) in [(l, "ui.cup.letzte", &alt, alt.len().wrapping_sub(1)), (m, "ui.cup.naechste", &neu, usize::MAX)] {
        let y = abschnitt(ui, sp, crate::inhalt::t(titel), sp.y, farbe);
        if liste.is_empty() { hinweis(ui, sp, y, crate::inhalt::t("ui.cup.keine")); continue; }
        if let Some(i) = spielliste(ui, v, c, k, liste, wahl, Rect::new(sp.x - 4.0, y - 8.0, sp.w + 12.0, sp.y + sp.h - y + 8.0)) { bericht_oeffnen(v, k, &liste[i]); }
    }
}

// ---------------------------------------------------------------- 5 team report
fn report(ui: &mut Ui, v: &mut View, c: &mut Career, k: usize, r: Rect, farbe: Color) {
    let t = crate::inhalt::t;
    super::vorbereitung::formationen_laden(c);
    let c = &*c;
    let [l, m, o] = drei(r);
    let schluessel = c.leistungstraeger(k);
    let (name, elf) = super::vorbereitung::bekannte_elf(c, k);
    let y = abschnitt(ui, l, t(if k == c.own { "ui.vs.elf_eigen" } else { "ui.vs.elf" }), l.y, farbe);
    ui.text_right(&name, l.x + l.w, l.y + 12.0, 14.0, Theme::text());
    super::vorbereitung::elf_feld(ui, c, Rect::new(l.x, y, l.w, l.y + l.h - y), &elf, &schluessel);

    // the middle: the key players and how the team plays
    let s = bereich(ui, v, rahmen(m));
    let y = abschnitt(ui, m, t("ui.pages.leistungstraeger"), m.y - s, farbe);
    let karten = (m.h * 0.34).clamp(110.0, 200.0);
    super::vorbereitung::gefahr_karten(ui, v, c, &schluessel, Rect::new(m.x, y - 4.0, m.w, karten));
    let mut y = abschnitt(ui, m, t("ui.vs.spielweise"), y + karten + 8.0, farbe);
    let cl = &c.world.clubs[k];
    let stil = t(match cl.style { -1 => "ui.taktik.steht_tief_und_kontert", 1 => "ui.taktik.spielt_offensiv_nach_vorn", _ => "ui.taktik.spielt_ausgewogen" });
    y = ui.paragraph(&crate::tf!("ui.taktik.spielweise", cl.name, stil), m.x, y + 14.0, 14.0, m.w, Theme::text()) + 4.0;
    if let Some(text) = cl.trainer.as_ref().map(|x| if x.stil_text().is_empty() { x.tag_texte() } else { x.stil_text().to_string() }).filter(|x| !x.is_empty()) { y = ui.paragraph(&text, m.x, y + 10.0, 13.0, m.w, Theme::text2()) + 4.0; }
    // what the scouts do not know well enough is not told, here as little as in the opponent report
    let genug = c.gegner_wissen(k) >= crate::regeln::f("gegner", "plan.wissen_vage"); // roh
    if k != c.own {
        let stil = if genug { c.gegner_stil(k) } else { vec![] };
        if !stil.is_empty() { y = abschnitt(ui, m, t("ui.vs.gegen_uns"), y + 8.0, farbe); }
        for (a, b) in stil { y = zeile(ui, m, y, a, b); }
    }
    bereich_ende(rahmen(m), s, y);
    // right: the season in figures, then the comparison with us; what a league does not count is left out
    let m = o;
    let s = bereich(ui, v, rahmen(m));
    let mut y = abschnitt(ui, m, t("ui.gv.zahlen"), m.y - s, farbe);
    if c.world.platz_gespielt(k).is_none() { y = hinweis(ui, m, y, t("ui.vs.ohne_zahlen")); } else {
        let (z, u) = (c.verein_zahlen(k), c.verein_zahlen(c.own));
        let vergleich = k != c.own && c.world.platz_gespielt(c.own).is_some();
        let text = |i: usize, x: f32| if i == 5 { format!("{x:.0} %") } else { dez2(x) };
        if vergleich {
            for (x, w) in [(104.0, k), (18.0, c.own)] { let q = &c.world.clubs[w]; ui.club_crest(m.x + m.w - x, y + 6.0, 9.0, q.id, hex(q.c1), &q.short); }
            y += 20.0;
        }
        // the rows share the height
        let zh = ((m.h - 200.0) / 7.0).clamp(24.0, 34.0);
        for (i, key) in ["ui.gv.tore", "ui.gv.gegentore", "ui.gv.punkte", "ui.gv.xg", "ui.gv.schuesse", "ui.gv.passquote", "ui.gv.tacklings"].into_iter().enumerate() {
            if i > 2 && z[i] <= 0.0 { continue; }
            ui.text(&ui.fit(t(key), 14.0, m.w - 150.0), m.x, y + 14.0, 14.0, Theme::text2());
            ui.text_right(&text(i, z[i]), m.x + m.w - if vergleich { 86.0 } else { 0.0 }, y + 14.0, 15.0, Theme::text());
            if vergleich { ui.text_right(&if i > 2 && u[i] <= 0.0 { "–".to_string() } else { text(i, u[i]) }, m.x + m.w, y + 14.0, 14.0, Theme::text2()); }
            y += zh;
        }
        ui.text(t("ui.gv.je_spiel"), m.x, y + 14.0, 12.0, Theme::gedaempft());
        y += 22.0;
    }
    if k != c.own {
        y = abschnitt(ui, m, t("ui.vs.vergleich"), y + 8.0, farbe);
        if !genug { y = hinweis(ui, m, y, t("ui.vs.wissen_fehlt")); } else {
            let sw = crate::taktik::schwaechen(&c.world, k, c.own);
            if sw.is_empty() { y = hinweis(ui, m, y, t("ui.vs.ausgeglichen")); }
            for (schwach, key, f) in [(false, "ui.vs.stark", Theme::problem()), (true, "ui.vs.schwach", Theme::gut())] {
                let w: Vec<&str> = sw.iter().filter(|x| x.1 == schwach).map(|x| crate::taktik::bereich_wort(x.0)).collect();
                if w.is_empty() { continue; }
                let y0 = y;
                y = ui.paragraph(&crate::tf!(key, w.join(", ")), m.x + 12.0, y + 14.0, 14.0, m.w - 12.0, Theme::text()) + 4.0;
                draw_rectangle(m.x, y0 + 2.0, 3.0, y - y0 - 8.0, f);
            }
        }
    }
    bereich_ende(rahmen(m), s, y);
}

// ---------------------------------------------------------------- 6 transfers
// preview aid: CALCIOM_VEREIN_WECHSEL=1 takes the club with the most moves (main.rs)
thread_local! { static ZEITRAUM: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
/// A club's arrivals and departures of the latest window or of a season: who, from or to which club, when, the fee or
/// the kind of move (loan, back from a loan, free); a click opens the player.
fn wechsel(ui: &mut Ui, v: &mut View, c: &Career, k: usize, r: Rect, farbe: Color) {
    let t = crate::inhalt::t;
    let w = &c.world;
    let meine: Vec<&crate::world::Wechsel> = w.wechsel.iter().filter(|x| x.von == k as i32 || x.nach == k as i32).collect();
    // 0 the latest window, then this season and back to the oldest one on record
    let aelteste = meine.iter().map(|x| x.abs / date::SEASON_DAYS).min().unwrap_or(w.season).min(w.season);
    let letzte = (w.season - aelteste) as usize + 1;
    let i = ZEITRAUM.with(|x| x.get()).min(letzte);
    let fenster = w.letztes_fenster();
    let (ab, bis, text) = if i == 0 { (fenster, u32::MAX, crate::tf!("ui.verein.wechsel_seit", date::long(fenster / date::SEASON_DAYS, fenster % date::SEASON_DAYS))) }
        else { let s = w.season + 1 - i as u32; (abs_day(s, 0), abs_day(s + 1, 0), crate::tf!("ui.vs.saison", date::season_label(s))) };
    if let Some(d) = stufe(ui, Rect::new(r.x, r.y - 2.0, r.w.min(460.0), 28.0), &text, i < letzte, i > 0) { ZEITRAUM.with(|x| x.set((i as i32 - d) as usize)); v.scrolls.clear(); }
    let r = Rect::new(r.x, r.y + 34.0, r.w, r.h - 34.0);
    let (l, m) = spalten(r, 0.5);
    for (r, titel, zu) in [(l, t("ui.verein.zugaenge"), true), (m, t("ui.verein.abgaenge"), false)] {
        let s = bereich(ui, v, rahmen(r));
        let mut y = r.y + 4.0 - s;
        let mut liste: Vec<&crate::world::Wechsel> = meine.iter().copied().filter(|x| x.abs >= ab && x.abs < bis && (x.nach == k as i32) == zu).collect();
        liste.reverse();
        let summe: f64 = liste.iter().filter(|x| x.fee > 0.0).map(|x| x.fee).sum();
        abschnitt(ui, r, &crate::tf!("ui.verein.wechsel_kopf", titel, liste.len()), y, farbe);
        if summe > 0.0 { ui.text_right(&money(summe), r.x + r.w - 14.0, y + 12.0, 13.0, Theme::text2()); }
        y += 26.0;
        if liste.is_empty() { ui.text(t(if i == 0 { "ui.verein.keine_wechsel" } else { "ui.vs.keine_wechsel" }), r.x + 4.0, y + 14.0, 13.0, Theme::gedaempft()); y += 26.0; }
        for x in liste {
            let pl = &w.players[x.p];
            let rr = Rect::new(r.x - 4.0, y, r.w + 8.0, 26.0);
            if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, Theme::erhoehung()); }
            ui.player_photo(r.x + 10.0, y + 13.0, 10.0, pl.id, &pl.name);
            ui.pos_tag(r.x + 34.0, y + 13.0, pos_de(&pl.pos));
            ui.text(&ui.fit(&pl.name, 14.0, r.w * 0.42 - 86.0), r.x + 78.0, y + 18.0, 14.0, Theme::text());
            // the other club: crest and name, or "without a club"
            let anderer = if zu { x.von } else { x.nach };
            let ox = r.x + r.w * 0.42;
            if anderer >= 0 { let o = w.club(anderer as usize); ui.club_crest(ox + 8.0, y + 13.0, 8.0, o.id, hex(o.c1), &o.short); ui.text(&ui.fit(&o.name, 13.0, r.w * 0.58 - 22.0 - 180.0), ox + 22.0, y + 18.0, 13.0, Theme::text2()); }
            else { ui.text(t("ui.wort.vereinslos"), ox, y + 18.0, 13.0, Theme::text2()); }
            let was = match x.art { 1 => t("ui.verein.art_leihe").to_string(), 2 => t("ui.verein.art_leihende").to_string(), 3 if x.fee <= 0.0 => t("ui.verein.art_frei").to_string(), _ if x.fee > 0.0 => money(x.fee), _ if w.ist_tausch(x) => t("tf.gt.abschnitt").to_string(), _ => "–".to_string() }; // roh
            ui.text_right(&was, r.x + r.w - 14.0, y + 18.0, 13.0, if x.art == 0 && x.fee > 0.0 { Theme::text() } else { Theme::akzent() });
            ui.text_right(&date::short(x.abs / date::SEASON_DAYS, x.abs % date::SEASON_DAYS), r.x + r.w - 110.0, y + 18.0, 12.0, Theme::gedaempft());
            if x.grund > 0 && ui.info(rr) { *ui.tooltip.borrow_mut() = Some(t(&format!("ui.wg.{}.{}", x.grund, (x.p + x.abs as usize) % 2)).to_string()); }
            if ui.hit(rr) { v.modal = Modal::Player(x.p); }
            y += 27.0;
        }
        bereich_ende(rahmen(r), s, y);
    }
}

// ---------------------------------------------------------------- 7 stadium
/// CalcioM's own view of the ground; FL27's stadium is another matter and stays as it is.
fn stadion(ui: &mut Ui, c: &Career, k: usize, r: Rect, farbe: Color) {
    let t = crate::inhalt::t;
    let cl = &c.world.clubs[k];
    let (st, plan_echt, kap_echt) = c.stadion_von(k);
    let e = crate::stadion::eintrag(&cl.name);
    let feld = |n: &str| e.as_ref().and_then(|e| e[n].as_str()).filter(|x| !x.is_empty()).map(str::to_string);
    let rd = crate::realdaten::verein(&cl.name);
    let name = feld(crate::id("stadion")).or_else(|| rd.map(|x| x.stadion.clone()).filter(|x| !x.is_empty()));
    let mit_plan = c.feature("stadion"); // roh
    let (l, m) = spalten(r, 0.64);
    if mit_plan {
        let y = abschnitt(ui, l, name.as_deref().unwrap_or(t("verein.stadion")), l.y, farbe);
        super::stadionplan::plan(ui, &st, Rect::new(l.x, y, l.w, l.h - 80.0), (farbe, hex(cl.c2)), None, false);
        let quelle = if plan_echt { if e.is_some() && !st.korrigiert { "st.quelle.echt" } else { "ui.vs.plan_eigen" } } else { "st.quelle.standard" }; // roh
        ui.text_passend(t(quelle), l.x, l.y + l.h - 24.0, 13.0, l.w, 2, if plan_echt { Theme::gedaempft() } else { Theme::achtung() });
    }
    let x = if mit_plan { m } else { r };
    let mut y = x.y;
    let bild = Rect::new(x.x, x.y, x.w, (x.w * 0.5).min(x.h * 0.45));
    if ui.stadion_bild(bild, cl.id, &cl.name) { y += bild.h + 14.0; }
    y = abschnitt(ui, x, t("st.ueberblick"), y, farbe);
    if let Some(n) = &name { y = zeile(ui, x, y, t("ui.menu.stadion"), n); }
    if let Some(n) = feld(crate::id("stadt")).or_else(|| rd.map(|x| x.ort.clone()).filter(|x| !x.is_empty())) { y = zeile(ui, x, y, t("ui.vs.stadt"), crate::realdaten::ort_name(&n)); }
    // an estimate is a round number and says so
    let kap = crate::stadion::angezeigt(st.plaetze_summe(), kap_echt);
    y = zeile(ui, x, y, t("ui.vs.kapazitaet"), &if kap_echt { format!("{kap:.0}") } else { crate::tf!("ui.vs.etwa", format!("{kap:.0}")) });
    if mit_plan && plan_echt {
        for text in [crate::tf!("ui.vs.bau", format!("{:.0}", st.steh_anteil() * 100.0), format!("{:.0}", st.dach_anteil() * 100.0)), super::stadionplan::beschreibung(c, &st, crate::stadion::GANZ)] {
            y = ui.paragraph(&text, x.x, y + 14.0, 14.0, x.w, Theme::text2()) + 2.0;
        }
        for (i, s) in st.seiten.iter().enumerate().filter(|x| !x.1.name.is_empty()) { if y > x.y + x.h - 24.0 { break; } y = zeile(ui, x, y, &s.name, &super::stadionplan::beschreibung(c, &st, i as u8)); }
    }
}

// ---------------------------------------------------------------- 8 history
fn historie(ui: &mut Ui, v: &mut View, c: &Career, k: usize, r: Rect, farbe: Color) {
    let t = crate::inhalt::t;
    let w = &c.world;
    let cl = &w.clubs[k];
    let [l, m, o] = drei(r);
    // left: what is real, up to the start of the game, then our meetings
    let s = bereich(ui, v, rahmen(l));
    let mut y = l.y + 4.0 - s;
    match crate::realdaten::verein(&cl.name) {
        Some(rd) => {
            y = echte_geschichte(ui, cl, l, y, farbe) + 6.0;
            if rd.meister > 0 && !rd.titel.iter().any(|x| x.0 == "meister") { y = zeile(ui, l, y, &crate::tf!("ui.real.meister", rd.meister), ""); }
            y = super::verein::echte_titel(ui, rd, l, y + 14.0, f32::MAX);
        }
        None => { y = abschnitt(ui, l, t("ui.real.titel"), y, farbe); y = hinweis(ui, l, y, t("ui.vs.keine_geschichte")); }
    }
    if k != c.own && c.feature("gedaechtnis") { // roh
        y = abschnitt(ui, l, t("ui.gd.reiter_direkt"), y + 8.0, farbe);
        let d = c.direktvergleich(k);
        if d.spiele.is_empty() { y = hinweis(ui, l, y, t("ui.gd.noch_nie")); } else {
            y = ui.paragraph(&super::verein::bilanz_text(&d.bilanz), l.x, y + 14.0, 14.0, l.w, Theme::text());
            super::verein::bilanz_balken(l.x, y, l.w, 6.0, &d.bilanz);
            y += 16.0;
        }
    }
    bereich_ende(rahmen(l), s, y);
    // the middle: titles and tables of the career's years
    let s = bereich(ui, v, rahmen(m));
    let mut y = abschnitt(ui, m, t("ui.vs.titel_karriere"), m.y + 4.0 - s, farbe);
    let mut titel: Vec<&crate::cups::Title> = w.titles.iter().filter(|x| x.club == k && w.titel_art(&x.comp).is_some()).collect();
    titel.sort_by_key(|x| std::cmp::Reverse(x.season));
    if titel.is_empty() { y = hinweis(ui, m, y, t("ui.vs.keine_titel")); }
    for x in titel {
        draw_circle(m.x + 7.0, y + 9.0, 6.0, Theme::gold());
        y = zeile(ui, Rect::new(m.x + 20.0, m.y, m.w - 20.0, 0.0), y, &crate::world::liga_anzeige(&x.comp), &date::season_label(x.season));
    }
    y = abschnitt(ui, m, t("ui.vs.tabellen"), y + 8.0, farbe);
    let mut alte: Vec<(&crate::world::LigaArchiv, usize)> = w.archiv.iter().filter_map(|a| a.tabelle.iter().position(|x| x.club == k).map(|i| (a, i))).collect();
    alte.sort_by_key(|x| std::cmp::Reverse(x.0.season));
    if alte.is_empty() { y = hinweis(ui, m, y, t("ui.vs.keine_tabellen")); }
    for (a, i) in alte {
        let x = &a.tabelle[i];
        y = zeile(ui, m, y, &format!("{} · {}", date::season_label(a.season), w.leagues[a.liga].anzeige()), &crate::tf!("ui.vs.tabelle_zeile", i + 1, x.pts, x.gf, x.ga)); // roh
    }
    bereich_ende(rahmen(m), s, y);
    // right: records and the hall of fame
    let m = o;
    let s = bereich(ui, v, rahmen(m));
    let mut y = abschnitt(ui, m, t("ui.geschichte.rekorde"), m.y + 4.0 - s, farbe);
    let mut einer = false;
    for (key, zu) in [("ui.gd.zugang", true), ("ui.gd.abgang", false)] {
        let teuer = w.wechsel.iter().filter(|x| x.fee > 0.0 && (if zu { x.nach } else { x.von }) == k as i32).max_by(|a, b| a.fee.total_cmp(&b.fee));
        if let Some(x) = teuer { einer = true; y = zeile(ui, m, y, t(key), &format!("{} · {} · {}", w.players[x.p].name, money(x.fee), date::season_label(x.abs / date::SEASON_DAYS))); } // roh
    }
    if !einer { y = hinweis(ui, m, y, t("ui.vs.keine_rekorde")); }
    y = abschnitt(ui, m, t("ui.geschichte.hall_of_fame"), y + 8.0, farbe);
    let ruhm = gemerkt(c, k);
    if ruhm.1.is_empty() { y = hinweis(ui, m, y, t("ui.vs.kein_ruhm")); }
    for &(p, a, g) in ruhm.1.iter().take(10) {
        let pl = &w.players[p];
        let zr = Rect::new(m.x - 4.0, y, m.w + 8.0, 25.0);
        if ui.hover(zr) { rrect(zr.x, zr.y, zr.w, zr.h, 4.0, Theme::erhoehung()); }
        ui.player_photo(m.x + 10.0, y + 12.0, 10.0, pl.id, &pl.name);
        zeile(ui, Rect::new(m.x + 28.0, m.y, m.w - 28.0, 0.0), y + 3.0, &pl.name, &crate::tf!("ui.vs.spiele_tore", a, g));
        if ui.hit(zr) { v.modal = Modal::Player(p); }
        y += 26.0;
    }
    bereich_ende(rahmen(m), s, y);
}
