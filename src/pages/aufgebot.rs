//! The second page on the way to a match (Fabian 31.12.): both reported line-ups in 3D facing each other in the look of the
//! competition, how both teams play in three points, and the talks to the team and to single players, whose effect shows on
//! the own eleven at once.
use super::*;
use crate::prematch::{EINORDNUNG, FOKUS, TOENE, ZIELE};
use crate::spielweg::{ANLASS, ANSATZ};

/// The least height of the page; a lower window scrolls it. Below the pitch the cards with style and talks.
const HOCH: f32 = 690.0;
const KARTEN_H: f32 = 230.0;

/// The rows of a formation from the players' roles: keeper, defence, holding, midfield, attacking midfield, attack. Wide
/// players join the attacking midfield when there is one. Each row from the left of the team's own view.
fn reihen(rollen: &[&str]) -> Vec<Vec<usize>> {
    let hat = |l: &[&str]| rollen.iter().any(|r| l.contains(r));
    let zehner = hat(&["AMF"]); // roh
    let mitte = hat(&["DMF", "CMF"]); // roh
    let reihe = |r: &str| match r {
        "GK" => 0, "CB" | "LB" | "RB" | "LWB" | "RWB" => 1, "DMF" => 2, "CMF" => 3, // roh
        "LMF" | "RMF" => if zehner && mitte { 4 } else { 3 }, "AMF" => 4, // roh
        "LWF" | "RWF" => if zehner && hat(&["CF"]) { 4 } else { 5 }, _ => 5, // roh
    };
    let seite = |r: &str| match r.as_bytes().first() { Some(b'L') => 0, Some(b'R') => 2, _ => 1 };
    let mut v: Vec<Vec<usize>> = (0..6).map(|k| { let mut z: Vec<usize> = (0..rollen.len()).filter(|&i| reihe(rollen[i]) == k).collect(); z.sort_by_key(|&i| seite(rollen[i])); z }).collect();
    v.retain(|z| !z.is_empty());
    v
}
/// "4-2-3-1" from those rows.
fn formation(r: &[Vec<usize>]) -> String { r.iter().skip(1).map(|z| z.len().to_string()).collect::<Vec<_>>().join("-") }

/// How a team plays in three sentences: the settings furthest from the middle, as football. `k`: our own tactic, or the plan
/// the opponent has for this match.
fn stil_punkte(k: &crate::taktik9::Taktik9) -> Vec<String> {
    let mut v: Vec<(f32, String)> = crate::taktik9::REGLER.iter().zip(k.regler).map(|(n, r)| ((r as f32 - 3.0).abs(), format!("ui.weg.stil.{n}.{}", if r > 3 { "hoch" } else { "tief" }))).filter(|x| x.0 > 0.0).collect(); // roh
    if k.schalter[0] { v.push((1.5, "ui.weg.stil.gegenpressing".into())); }
    if k.mentalitaet.abs_diff(4) >= 2 { v.push((1.4, format!("ui.weg.stil.mut.{}", if k.mentalitaet > 4 { "hoch" } else { "tief" }))); } // roh
    v.sort_by(|a, b| b.0.total_cmp(&a.0)); // stable: equal ones in the order of the sliders
    v.into_iter().map(|x| x.1).chain(["seite", "pressing", "tempo"].map(|n| format!("ui.weg.stil.{n}.mitte"))).take(3).map(|k| crate::inhalt::t(&k).to_string()).collect() // roh
}

pub(super) fn aufgebot_seite(ui: &mut Ui, v: &mut View, c: &mut Career, mv: &mut MatchView, body: Rect) {
    let t = crate::inhalt::t;
    let (h, a) = (mv.res.h, mv.res.a);
    let opp = if h == c.own { a } else { h };
    let r = Rect::new(body.x, body.y, body.w, body.h - 56.0);
    let hoch = r.h.max(HOCH);
    let s = bereich(ui, v, r);
    let oben = r.y - s;
    let elf = [h, a].map(|k| if k == c.own { c.current_xi() } else { c.gegner_elf_heute(k) });
    let feld = Rect::new(r.x, oben, r.w, hoch - KARTEN_H - 12.0);
    spielfeld(ui, v, c, [h, a], &elf, feld, r);

    // below: how they play, between them the talks
    let y = feld.y + feld.h + 12.0;
    let sw = (r.w * 0.27).clamp(230.0, 520.0);
    for (k, club) in [h, a].into_iter().enumerate() {
        let kr = Rect::new(if k == 0 { r.x } else { r.x + r.w - sw }, y, sw, KARTEN_H);
        let farbe = club_color(c, club).0;
        ui.card_titled(kr, &crate::tf!("ui.weg.stil", c.world.clubs[club].short), farbe);
        let plan = if club == c.own { c.t9.clone() } else { c.gegner_taktik(club).map_or_else(|| crate::taktik9::Taktik9::aus_idee(6), |x| x.0) };
        let idee = t(&format!("ui.t9.idee.{}", crate::taktik9::IDEEN[(plan.idee as usize).min(crate::taktik9::FREI)])); // roh
        ui.text_semi(&ui.fit(idee, 17.0, sw - 28.0), kr.x + 14.0, kr.y + 60.0, 17.0, Theme::text());
        let mut ty = kr.y + 88.0;
        for p in stil_punkte(&plan) {
            draw_circle(kr.x + 19.0, ty - 5.0, 4.0, lesbar(farbe, Theme::flaeche(), 2.5));
            ty += 20.0 * ui.text_passend(&p, kr.x + 32.0, ty, 15.0, sw - 46.0, 2, Theme::text2()) as f32 + 12.0;
        }
    }
    let mr = Rect::new(r.x + sw + 12.0, y, r.w - 2.0 * sw - 24.0, KARTEN_H);
    match v.weg_spieler.filter(|p| c.xi.contains(p)) { Some(p) => einzel_karte(ui, v, c, p, mr), None => ansprache_karte(ui, v, c, mr, opp) }
    bereich_ende(r, s, oben + hoch - 24.0);

    let fuss = body.y + body.h - 44.0;
    if ui.button(Rect::new(body.x, fuss, 160.0, 44.0), t("karrieren.zurueck"), false) { mv.vorlauf = 0; }
    let platz = body.w - 160.0 - 220.0 - 40.0;
    ui.text(&ui.fit(t("ui.weg.gesperrt"), 15.0, platz), body.x + 180.0, fuss + 27.0, 15.0, Theme::text2());
    if ui.button_gold(Rect::new(body.x + body.w - 220.0, fuss, 220.0, 44.0), t("ui.wort.gross_weiter")) || (v.modal == Modal::None && is_key_pressed(KeyCode::Space)) { v.weg_spieler = None; mv.vorlauf = 2; }
}

/// The pitch with both elevens, home at the left. `sicht`: the part of the page on screen.
fn spielfeld(ui: &mut Ui, v: &mut View, c: &Career, klubs: [usize; 2], elf: &[Vec<(String, usize, f32)>; 2], r: Rect, sicht: Rect) {
    let Some(wo) = c.today_match().map(|t| t.0) else { return };
    let lk = wo_look(c, wo);
    let kopf = 46.0;
    let halb = r.w / 2.0;
    ui.card(r);
    let farben = klubs.map(|k| club_color(c, k).0);
    for k in 0..2 { crate::ui::buehne_kante(Rect::new(r.x + k as f32 * halb, r.y + kopf, halb, r.h - kopf), farben[k], false); }
    // only the lines of the pitch, faint
    let p = Rect::new(r.x + 16.0, r.y + kopf + 14.0, r.w - 32.0, r.h - kopf - 28.0);
    let l = alpha(WHITE, 0.16);
    draw_rectangle_lines(p.x, p.y, p.w, p.h, 3.0, l);
    draw_rectangle(p.x + p.w / 2.0 - 1.0, p.y, 2.0, p.h, l);
    crate::ui::ring(p.x + p.w / 2.0, p.y + p.h / 2.0, p.h * 0.16, 2.0, 1.0, l);
    let (sw, sh) = (p.w * 0.09, p.h * 0.56);
    for x in [p.x, p.x + p.w - sw] { draw_rectangle_lines(x, p.y + (p.h - sh) / 2.0, sw, sh, 3.0, l); }
    // the head in the competition's colours: crest, name, formation, coach; the competition's logo between them
    let (g0, g1) = lk.seite.as_ref().map_or((lk.c1, lk.c2), |s| (s.verlauf[0], s.verlauf[1]));
    let n = 48;
    for i in 0..n { let x = i as f32 / n as f32; let m = |a: f32, b: f32| a + (b - a) * x; draw_rectangle(r.x + x * r.w, r.y, r.w / n as f32 + 1.0, kopf, Color::new(m(g0.r, g1.r), m(g0.g, g1.g), m(g0.b, g1.b), 1.0)); }
    draw_rectangle(r.x, r.y + kopf - 3.0, r.w, 3.0, lk.akzent);
    let logo = ui.wettbewerb_logo_auf(r.x + halb, r.y + kopf / 2.0 - 1.0, 17.0, c.comp_cid(wo), Some(lk.c1));
    let reihe = [0, 1].map(|k| reihen(&elf[k].iter().map(|x| x.0.as_str()).collect::<Vec<_>>()));
    for k in 0..2 {
        let (cl, auf) = (&c.world.clubs[klubs[k]], on(if k == 0 { g0 } else { g1 }));
        let wx = if k == 0 { r.x + 28.0 } else { r.x + r.w - 28.0 };
        ui.club_crest(wx, r.y + kopf / 2.0 - 1.0, 16.0, cl.id, hex(ui.wappen_farbe(cl.id).unwrap_or(cl.c1)), &cl.short);
        let form = formation(&reihe[k]);
        let (fb, platz) = (ui.measure_title(&form, 24.0), halb - 56.0 - if logo { 34.0 } else { 12.0 });
        let trainer = crate::tf!("ui.duell.trainer", crate::preise::trainer_name(c, klubs[k]));
        let name = ui.fit(&cl.name, 22.0, (platz - fb - 24.0) * 0.6);
        let nb = ui.measure_title(&name, 22.0);
        let tr = ui.fit(&trainer, 14.0, (platz - fb - nb - 40.0).max(0.0));
        let ty = r.y + kopf / 2.0 + 6.0;
        if k == 0 {
            ui.title(&name, wx + 26.0, ty, 22.0, auf); ui.text(&tr, wx + 26.0 + nb + 14.0, ty - 1.0, 14.0, alpha(auf, 0.85)); ui.title_right(&form, wx + 26.0 + platz - 10.0, ty + 1.0, 24.0, auf);
        } else {
            ui.title_right(&name, wx - 26.0, ty, 22.0, auf); ui.text_right(&tr, wx - 26.0 - nb - 14.0, ty - 1.0, 14.0, alpha(auf, 0.85)); ui.title(&form, wx - 26.0 - platz + 10.0, ty + 1.0, 24.0, auf);
        }
    }
    // the players; all plates after all figures, so nobody's head covers a name
    let werte = klubs.map(|k| k == c.own).iter().zip(elf).map(|(&eigen, e)| if eigen { c.gesamt_elf(e).iter().map(|g| g.wert).collect() } else { vec![] }).collect::<Vec<Vec<f32>>>();
    let g = c.gemeldet.clone().unwrap_or_default();
    for schilder in [false, true] { for k in 0..2 {
        let spalten = reihe[k].len().max(1) as f32;
        let sb = (halb - 40.0) / spalten;
        let eng = reihe[k].iter().map(|z| z.len()).max().unwrap_or(1).max(4) as f32;
        let zh = p.h / eng;
        // figures overlap the one behind them a little, their plates never
        let fh = ((zh - 34.0) * 1.08).min(sb * 1.05).max(40.0);
        for (i, z) in reihe[k].iter().enumerate() {
            let mx = if k == 0 { r.x + 20.0 + (i as f32 + 0.5) * sb } else { r.x + r.w - 20.0 - (i as f32 + 0.5) * sb };
            let abstand = (p.h / z.len() as f32).min(zh * 1.5);
            for (j, &e) in z.iter().enumerate() {
                // from the left of their own view: the home side plays to the right, the other to the left
                let j = if k == 0 { j } else { z.len() - 1 - j } as f32;
                let unten = p.y + p.h / 2.0 + (j - (z.len() as f32 - 1.0) / 2.0) * abstand + zh / 2.0 - 4.0;
                let q = elf[k][e].1;
                let pl = &c.world.players[q];
                let boden = unten - 34.0;
                if !schilder {
                    match crate::standbild::textur(q) {
                        Some(t) => { let b = fh * t.width() / t.height(); draw_texture_ex(&t, mx - b / 2.0, boden - fh, WHITE, DrawTextureParams { dest_size: Some(vec2(b, fh)), ..Default::default() }); }
                        None => { let d = (fh * 0.42).min(34.0); ui.player_photo(mx, boden - d - 2.0, d, pl.id, &pl.name); }
                    }
                    continue;
                }
                let eigen = klubs[k] == c.own;
                let bb = (sb - 8.0).min(176.0);
                let s = Rect::new(mx - bb / 2.0, boden, bb, 34.0);
                let kachel = Rect::new(s.x, boden - fh, bb, fh + 34.0);
                let klickbar = eigen && ui.hover(kachel) && sicht.contains(ui.mouse);
                rrect(s.x, s.y, s.w, s.h, 4.0, hex(0x0b1110));
                let nr = Rect::new(s.x, s.y, 28.0, s.h);
                let nf = trikot_farben(c, klubs[k] , pl.pos == crate::id("GK")).farbe;
                rrect(nr.x, nr.y, nr.w, nr.h, 4.0, nf);
                ui.title_center(&pl.no.to_string(), nr.x + nr.w / 2.0, s.y + 23.0, 17.0, on(nf));
                ui.text_semi(&crate::spielername::passend(ui, &pl.kurz().to_string(), pl, 14.0, bb - 36.0), s.x + 33.0, s.y + 15.0, 14.0, WHITE);
                if eigen {
                    // mood and strength now, and what the talks have changed since the report
                    let wert = werte[k].get(e).copied().unwrap_or(0.0);
                    ui.smiley(s.x + 40.0, s.y + 25.0, 5.5, pl.morale);
                    ui.title(&format!("{wert:.0}"), s.x + 51.0, s.y + 30.0, 14.0, WHITE);
                    let platz = g.elf.iter().position(|&x| x == q);
                    let d = platz.and_then(|k| g.vorher.get(k)).map_or(0.0, |x| wert.round() - x.1.round());
                    if d != 0.0 { ui.title(&format!("{d:+.0}"), s.x + 71.0, s.y + 30.0, 14.0, if d > 0.0 { hex(0x4cd07d) } else { hex(0xff6b6b) }); }
                    // something to talk about, or talked to already
                    let thema = platz.and_then(|k| g.anlass.get(k)).is_some_and(|&a| (a as usize) < ANLASS.len() - 1);
                    if g.einzel.iter().any(|x| x.p == q) { ui.text_right("✓", s.x + s.w - 6.0, s.y + 30.0, 13.0, hex(0x4cd07d)); } // roh
                    else if thema && c.einzel_frei() > 0 { draw_circle(s.x + s.w - 10.0, s.y + 25.0, 4.0, Theme::gold()); }
                    if v.weg_spieler == Some(q) || klickbar { crate::ui::rrect_rand(s.x - 2.0, s.y - 2.0, s.w + 4.0, s.h + 4.0, 6.0, 2.0, if v.weg_spieler == Some(q) { Theme::gold() } else { WHITE }); }
                    if ui.hit(kachel) { v.weg_spieler = if v.weg_spieler == Some(q) { None } else { Some(q) }; }
                } else {
                    ui.text(&ui.fit(&format!("{} · {}", pos_de(&elf[k][e].0), c.staerke_text(q)), 13.0, bb - 38.0), s.x + 33.0, s.y + 30.0, 13.0, alpha(WHITE, 0.8)); // roh
                    if ui.hit(kachel) { v.modal = Modal::Player(q); }
                }
            }
        }
    } }
}

fn wahl_text(art: &str, i: usize, alt: &[&str], neu_ab: usize) -> &'static str { crate::inhalt::t(&if i < neu_ab { format!("sp.{art}.{}", alt[i]) } else { format!("ui.weg.{art}.{}", alt[i]) }) } // roh

/// The team talk (prematch.rs): the match in one line, what the coach should know, topic, tone and focus; once per match.
fn ansprache_karte(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect, opp: usize) {
    let t = crate::inhalt::t;
    let Some(e) = c.spiel_erwartung() else { return };
    let abs = c.abs();
    if v.pm_wahl.0 != abs { v.pm_wahl = (abs, [e.ziel, 1, 1]); }
    ui.card_titled(r, t("pm.titel"), Theme::akzent());
    let (x, w) = (r.x + 14.0, r.w - 28.0);
    let drei = ["favorit", "favorit", "offen", "aussenseiter", "offen"][e.einordnung]; // roh
    let mut txt = crate::tf!(&format!("sp.vor.einordnung.{drei}"), c.world.clubs[opp].name.clone()); // roh
    if e.einordnung == 0 || e.einordnung == 4 { txt = format!("{} {txt}", t(&format!("pm.einordnung.{}", EINORDNUNG[e.einordnung]))); } // roh
    if let Some(satz) = c.rivalitaet_satz(opp) { txt = format!("{satz} {txt}"); }
    ui.text(&ui.fit(&txt, 14.0, w), x, r.y + 58.0, 14.0, Theme::text2());
    let schon = c.ansprache_vor.filter(|x| x.tag == abs).is_some();
    // a knock-out match has no "get a point"
    let ziele = c.ziele_heute();
    let reihen: [(&str, Vec<&str>); 3] = [("ui.weg.thema", ziele.iter().map(|&z| wahl_text("ziel", z, &ZIELE, 3)).collect()), ("pm.ton", (0..TOENE.len()).map(|z| wahl_text("ton.vor", z, &TOENE, 9)).collect()), ("pm.fokus", (0..FOKUS.len()).map(|z| wahl_text("fokus", z, &FOKUS, 2)).collect())]; // roh
    let mut y = r.y + 70.0;
    for (k, (titel, opts)) in reihen.iter().enumerate() {
        ui.text(&ui.fit(t(titel), 14.0, 66.0), x, y + 20.0, 14.0, Theme::text2());
        let an = if k == 0 { ziele.iter().position(|&z| z == v.pm_wahl.1[0]).unwrap_or(0) } else { v.pm_wahl.1[k].min(opts.len() - 1) };
        let sr = Rect::new(x + 72.0, y, w - 72.0, 28.0);
        if schon { ui.text(opts[an], sr.x, y + 20.0, 14.0, Theme::text()); } else if let Some(s) = ui.segment(sr, opts, an) { v.pm_wahl.1[k] = if k == 0 { ziele[s] } else { s }; }
        y += 33.0;
    }
    let frei = c.einzel_frei();
    let einzeln = crate::tf!("ui.weg.einzeln", frei);
    if schon {
        ui.text_semi(&ui.fit(t("pm.schon_gesprochen"), 15.0, w), x, y + 22.0, 15.0, Theme::gut());
        ui.text_passend(&einzeln, x, y + 44.0, 14.0, w, 2, Theme::text2());
        return;
    }
    let kb = 190.0_f32.min(w * 0.34);
    let mut hy = y + 15.0;
    for z in c.ansprache_hinweise().iter().take(2) { hy += 17.0 * ui.text_passend(z, x, hy, 13.0, w - kb - 16.0, 1, Theme::text2()) as f32; }
    ui.text(&ui.fit(&einzeln, 13.0, w - kb - 16.0), x, hy + 2.0, 13.0, Theme::gedaempft());
    if ui.button(Rect::new(r.x + r.w - 14.0 - kb, y + 10.0, kb, 40.0), t("pm.knopf"), true) {
        let w = v.pm_wahl.1;
        match c.teamgespraech_vor(w[0], w[1], w[2]) { Ok(m) => { v.toast(&m, true); c.save_hintergrund(false); } Err(x) => v.toast(&x, false) }
    }
}

/// A word with one player: what is up with him, the four approaches, then his answer and what it did.
fn einzel_karte(ui: &mut Ui, v: &mut View, c: &mut Career, p: usize, r: Rect) {
    let t = crate::inhalt::t;
    let pl = c.world.players[p].clone();
    let g = c.gemeldet.clone().unwrap_or_default();
    ui.card_titled(r, t("ui.weg.einzel_titel"), Theme::gold());
    if ui.button(Rect::new(r.x + r.w - 174.0, r.y + 8.0, 160.0, 28.0), t("ui.weg.zum_team"), false) { v.weg_spieler = None; return; }
    let (x, w) = (r.x + 14.0, r.w - 28.0);
    ui.portraet_oder_figur(Rect::new(x, r.y + 46.0, 62.0, 62.0), pl.id, &pl.name);
    let nm = ui.fit(&pl.name, 20.0, w - 84.0);
    ui.title(&nm, x + 76.0, r.y + 64.0, 20.0, Theme::text());
    name_link(ui, v, p, &nm, x + 76.0, r.y + 64.0, 20.0);
    let k = g.elf.iter().position(|&x| x == p);
    let anlass = ANLASS[k.and_then(|k| g.anlass.get(k)).map_or(ANLASS.len() - 1, |&a| a as usize).min(ANLASS.len() - 1)];
    ui.text_passend(t(&format!("ui.eg.anlass.{anlass}")), x + 76.0, r.y + 86.0, 14.0, w - 76.0, 2, Theme::text2()); // roh
    let y = r.y + 122.0;
    if let Some(e) = g.einzel.iter().find(|e| e.p == p) {
        ui.text_semi(t(&format!("ui.eg.ansatz.{}", ANSATZ[(e.ansatz as usize).min(3)])), x, y + 16.0, 14.0, Theme::akzent()); // roh
        let n = ui.text_passend(&crate::tf!("ui.duell.zitat", e.antwort.clone()), x, y + 40.0, 16.0, w, 2, Theme::text());
        let (m0, w0) = k.and_then(|k| g.vorher.get(k)).copied().unwrap_or((pl.morale, 0.0));
        let elf = c.current_xi();
        let jetzt = elf.iter().position(|x| x.1 == p).and_then(|i| c.gesamt_elf(&elf).get(i).map(|x| x.wert)).unwrap_or(w0);
        let f = if e.punkte >= 1.0 { Theme::gut() } else if e.punkte <= -1.0 { Theme::problem() } else { Theme::text2() };
        ui.text_semi(&ui.fit(&crate::tf!("ui.weg.wirkung", format!("{m0:.0}"), format!("{:.0}", pl.morale), format!("{w0:.0}"), format!("{jetzt:.0}")), 15.0, w), x, y + 50.0 + n as f32 * 22.0, 15.0, f);
        return;
    }
    if c.einzel_frei() == 0 { ui.text_passend(t("ui.weg.keine_zeit"), x, y + 20.0, 15.0, w, 2, Theme::text2()); return; }
    ui.text(&ui.fit(&crate::tf!("ui.weg.einzel_rest", c.einzel_frei()), 13.0, w), x, y + 8.0, 13.0, Theme::gedaempft());
    let b = (w - 10.0) / 2.0;
    for (i, z) in ANSATZ.iter().enumerate() {
        if ui.button(Rect::new(x + (i % 2) as f32 * (b + 10.0), y + 20.0 + (i / 2) as f32 * 46.0, b, 38.0), t(&format!("ui.eg.ansatz.{z}")), false) { // roh
            match c.einzelgespraech(p, i) { Ok(_) => { ui.play(crate::id("bestaetigt")); c.save_hintergrund(false); } Err(x) => v.toast(&x, false) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reihen_einer_formation() {
        let f = |r: &[&str]| formation(&reihen(r));
        assert_eq!(f(&["GK", "RB", "CB", "CB", "LB", "DMF", "CMF", "CMF", "RWF", "CF", "LWF"]), "4-1-2-3"); // roh
        assert_eq!(f(&["GK", "CB", "CB", "LB", "RB", "DMF", "DMF", "AMF", "LWF", "RWF", "CF"]), "4-2-3-1"); // roh
        assert_eq!(f(&["GK", "CB", "CB", "LB", "RB", "CMF", "CMF", "LMF", "RMF", "CF", "CF"]), "4-4-2"); // roh
        let r = reihen(&["RB", "CB", "LB", "GK"]); // roh
        assert_eq!(r, [vec![3], vec![2, 1, 0]], "keeper first, each row from the left");
    }
    /// Always three different points with a text, for every idea and for a plan in the middle.
    #[test]
    fn drei_punkte_zum_stil() {
        for i in 0..crate::taktik9::IDEEN.len() {
            let mut k = crate::taktik9::Taktik9::aus_idee(i);
            for mitte in [false, true] {
                if mitte { k.regler = [3; 9]; k.schalter = [false; 4]; k.mentalitaet = 4; }
                let p = stil_punkte(&k);
                assert!(p.len() == 3 && p[0] != p[1] && p[1] != p[2] && p[0] != p[2] && p.iter().all(|x| !x.starts_with("ui.")), "{i} {p:?}"); // roh
            }
        }
    }
    /// The eleven shown is the one FL27 gets, for both sides.
    #[test]
    fn gezeigte_elf_spielt() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        while c.today_match().is_none() { c.end_day().unwrap(); }
        c.auto_lineup(); c.elf_melden();
        let f = c.fixture(c.today_match().unwrap());
        let alle: std::collections::HashSet<u32> = c.world.players.iter().map(|p| p.id).collect();
        for k in [f.h, f.a] {
            let elf = if k == c.own { c.current_xi() } else { c.gegner_elf_heute(k) };
            let ids: Vec<u32> = elf.iter().map(|x| c.world.players[x.1].id).collect();
            assert_eq!(ids[..], c.fl27_order(k, &alle)[..11]);
        }
        assert_eq!(runde(&c).len(), c.world.leagues[c.league()].teams.len() / 2 - 1);
    }
}
