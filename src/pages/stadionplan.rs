use super::*;
use crate::stadion::{Stadion, LEER, TRIBUENE, WALL};
use std::cell::RefCell;

/// The page's own state: the chosen part, the draft of the free correction, the rename field, the new arena's choice.
struct Zustand { wahl: Option<u8>, entwurf: Option<Stadion>, name: String, fokus: bool, vorlage: usize, groesse: usize }
thread_local! { static Z: RefCell<Zustand> = const { RefCell::new(Zustand { wahl: None, entwurf: None, name: String::new(), fokus: false, vorlage: 0, groesse: 1 }) }; }

const PL: f32 = 105.0;
const PW: f32 = 68.0;
const RANG_M: f32 = 11.0;

/// Depth of a side in metres (an open side still has room to click).
fn tiefe(s: &Stadion, i: usize) -> f32 {
    match s.seiten[i].art { TRIBUENE => s.seiten[i].raenge.clamp(1, 3) as f32 * RANG_M, WALL => 6.0, _ => 0.0 }
}
fn abstand(s: &Stadion) -> f32 { if s.laufbahn { 12.0 } else { 4.0 } }
/// The rectangle of a part in metres around the centre spot (x along the pitch, y across; side 0 on top).
fn teil_rect(s: &Stadion, teil: u8) -> Rect {
    let g = abstand(s);
    let d = |i: usize| tiefe(s, i).max(RANG_M);
    let (hx, hy) = (PL / 2.0 + g, PW / 2.0 + g);
    match teil {
        0 => Rect::new(-PL / 2.0, -hy - d(0), PL, d(0)),
        1 => Rect::new(hx, -PW / 2.0, d(1), PW),
        2 => Rect::new(-PL / 2.0, hy, PL, d(2)),
        3 => Rect::new(-hx - d(3), -PW / 2.0, d(3), PW),
        4..=7 => {
            let k = (teil - 4) as usize;
            let (rechts, unten) = [(true, false), (true, true), (false, true), (false, false)][k];
            let (ende, lang) = (if rechts { 1 } else { 3 }, if unten { 2 } else { 0 });
            let (w, h) = (d(ende), d(lang));
            Rect::new(if rechts { hx } else { -hx - w }, if unten { hy } else { -hy - h }, w, h)
        }
        _ => Rect::new(-PL / 2.0, -PW / 2.0, PL, PW),
    }
}

/// Draws the ground from above into `r`; returns the part clicked (`klick`), and which part the mouse is over.
fn plan(ui: &mut Ui, s: &Stadion, r: Rect, farben: (Color, Color), wahl: Option<u8>, klick: bool) -> Option<u8> {
    let rand = 3.0 * RANG_M + 14.0;
    let sc = (r.w / (PL + 2.0 * rand)).min(r.h / (PW + 2.0 * rand));
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let bild = |m: Rect| Rect::new(cx + m.x * sc, cy + m.y * sc, m.w * sc, m.h * sc);
    let (sitz, steh) = farben;
    let g = abstand(s);
    // greenery: trees round the outside
    if s.gruen {
        let (ax, ay) = (PL / 2.0 + g + 3.0 * RANG_M + 6.0, PW / 2.0 + g + 3.0 * RANG_M + 6.0);
        for k in 0..28 {
            let a = k as f32 / 28.0 * std::f32::consts::TAU;
            let (x, y) = (cx + a.cos() * ax * sc, cy + a.sin() * ay * sc);
            draw_circle(x, y, 4.5 * sc, hex(0x2f6b3a));
            draw_circle(x - 1.0, y - 1.0, 2.6 * sc, hex(0x3f8a4c));
        }
    }
    // running track
    if s.laufbahn {
        let t = bild(Rect::new(-PL / 2.0 - g + 1.0, -PW / 2.0 - g + 1.0, PL + 2.0 * g - 2.0, PW + 2.0 * g - 2.0));
        rrect(t.x, t.y, t.w, t.h, if s.rund { t.h / 2.0 } else { 6.0 * sc }, hex(0xb5543c));
    }
    // pitch with stripes and lines
    let p = bild(Rect::new(-PL / 2.0, -PW / 2.0, PL, PW));
    for k in 0..10 { draw_rectangle(p.x + k as f32 * p.w / 10.0, p.y, p.w / 10.0 + 0.5, p.h, if k % 2 == 0 { hex(0x2e7d32) } else { hex(0x338a38) }); }
    let weiss = alpha(WHITE, 0.85);
    draw_rectangle_lines(p.x, p.y, p.w, p.h, 1.5, weiss);
    draw_line(p.x + p.w / 2.0, p.y, p.x + p.w / 2.0, p.y + p.h, 1.5, weiss);
    draw_circle_lines(p.x + p.w / 2.0, p.y + p.h / 2.0, 9.15 * sc, 1.5, weiss);
    for links in [true, false] {
        let (bw, bh) = (16.5 * sc, 40.3 * sc);
        draw_rectangle_lines(if links { p.x } else { p.x + p.w - bw }, p.y + (p.h - bh) / 2.0, bw, bh, 1.5, weiss);
    }
    let maus = ui.mouse;
    let mut geklickt = None;
    // stands and corners
    let teil_farbe = |block: u8| match block { 1 => steh, _ => sitz };
    for teil in 0..8u8 {
        let m = teil_rect(s, teil);
        let b = bild(m);
        let im_bau = s.bau.iter().any(|x| x.teil == teil);
        if teil < 4 {
            let se = &s.seiten[teil as usize];
            let d = tiefe(s, teil as usize) * sc;
            // the stand fills from the pitch outwards
            let f = match teil { 0 => Rect::new(b.x, b.y + b.h - d, b.w, d), 1 => Rect::new(b.x, b.y, d, b.h), 2 => Rect::new(b.x, b.y, b.w, d), _ => Rect::new(b.x + b.w - d, b.y, d, b.h) };
            if se.art == LEER { draw_rectangle_lines(b.x + 2.0, b.y + 2.0, b.w - 4.0, b.h - 4.0, 1.0, alpha(Theme::text2(), 0.35)); }
            else {
                draw_rectangle(f.x, f.y, f.w, f.h, teil_farbe(se.block));
                // a mixed block: the half nearer the pitch is standing
                if se.block == 2 {
                    let h = match teil { 0 => Rect::new(f.x, f.y + f.h / 2.0, f.w, f.h / 2.0), 1 => Rect::new(f.x, f.y, f.w / 2.0, f.h), 2 => Rect::new(f.x, f.y, f.w, f.h / 2.0), _ => Rect::new(f.x + f.w / 2.0, f.y, f.w / 2.0, f.h) };
                    draw_rectangle(h.x, h.y, h.w, h.h, steh);
                }
                // tiers as lines, the terrace bank as steps
                let n = if se.art == TRIBUENE { se.raenge.clamp(1, 3) as usize } else { 3 };
                for k in 1..n {
                    let q = k as f32 / n as f32;
                    if teil % 2 == 0 { draw_line(f.x, f.y + f.h * q, f.x + f.w, f.y + f.h * q, 1.5, alpha(WHITE, 0.4)); } else { draw_line(f.x + f.w * q, f.y, f.x + f.w * q, f.y + f.h, 1.5, alpha(WHITE, 0.4)); }
                }
                // the roof as a shadow over the back of the stand, its front edge a light line, its shadow on the grass
                if se.dach {
                    let d = match teil { 0 => Rect::new(f.x, f.y, f.w, f.h * 0.65), 1 => Rect::new(f.x + f.w * 0.35, f.y, f.w * 0.65, f.h), 2 => Rect::new(f.x, f.y + f.h * 0.35, f.w, f.h * 0.65), _ => Rect::new(f.x, f.y, f.w * 0.65, f.h) };
                    draw_rectangle(d.x, d.y, d.w, d.h, alpha(BLACK, 0.3));
                    let (o, sch) = (4.0, alpha(BLACK, 0.22));
                    match teil {
                        0 => { draw_line(d.x, d.y + d.h, d.x + d.w, d.y + d.h, 1.5, alpha(WHITE, 0.6)); draw_rectangle(f.x + o, f.y + f.h, f.w - o, o, sch); }
                        2 => { draw_line(d.x, d.y, d.x + d.w, d.y, 1.5, alpha(WHITE, 0.6)); draw_rectangle(f.x + o, f.y - o, f.w - o, o, sch); }
                        1 => { draw_line(d.x, d.y, d.x, d.y + d.h, 1.5, alpha(WHITE, 0.6)); draw_rectangle(f.x - o, f.y + o, o, f.h - o, sch); }
                        _ => { draw_line(d.x + d.w, d.y, d.x + d.w, d.y + d.h, 1.5, alpha(WHITE, 0.6)); draw_rectangle(f.x + f.w, f.y + o, o, f.h - o, sch); }
                    }
                }
                let name = if se.name.is_empty() { crate::inhalt::t(&format!("st.seite.{teil}")).to_string() } else { se.name.clone() }; // roh
                let gr = (13.0 * sc / 4.0).clamp(11.0, 16.0);
                if teil % 2 == 0 || f.w > 36.0 { ui.text_center(&ui.fit(&name, gr, f.w - 6.0), f.x + f.w / 2.0, f.y + f.h / 2.0 + gr / 3.0, gr, crate::ui::on(teil_farbe(se.block))); }
            }
        } else if s.ecken[(teil - 4) as usize] {
            let k = (teil - 4) as usize;
            let (rechts, unten) = [(true, false), (true, true), (false, true), (false, false)][k];
            let (a, bb) = (&s.seiten[k], &s.seiten[(k + 1) % 4]);
            let gedeckt = a.dach && bb.dach;
            if s.rund {
                // a round bowl: the corner is an arc round the pitch's corner
                let (mx, my) = (cx + if rechts { PL / 2.0 } else { -PL / 2.0 } * sc, cy + if unten { PW / 2.0 } else { -PW / 2.0 } * sc);
                let (r0, r1) = (g * sc, (g + (tiefe(s, if rechts { 1 } else { 3 }) + tiefe(s, if unten { 2 } else { 0 })) / 2.0) * sc);
                let a0 = match k { 0 => -std::f32::consts::FRAC_PI_2, 1 => 0.0, 2 => std::f32::consts::FRAC_PI_2, _ => std::f32::consts::PI };
                let n = 12;
                for j in 0..n {
                    let (w0, w1) = (a0 + j as f32 / n as f32 * std::f32::consts::FRAC_PI_2, a0 + (j + 1) as f32 / n as f32 * std::f32::consts::FRAC_PI_2);
                    let pt = |rr: f32, w: f32| vec2(mx + rr * w.cos(), my + rr * w.sin());
                    for (fa, fb, fc) in [(pt(r0, w0), pt(r1, w0), pt(r1, w1)), (pt(r0, w0), pt(r1, w1), pt(r0, w1))] {
                        draw_triangle(fa, fb, fc, sitz);
                        if gedeckt { draw_triangle(fa, fb, fc, alpha(BLACK, 0.28)); }
                    }
                }
            } else {
                draw_rectangle(b.x, b.y, b.w, b.h, sitz);
                if gedeckt { draw_rectangle(b.x, b.y, b.w, b.h, alpha(BLACK, 0.28)); }
            }
        }
        if im_bau {
            draw_rectangle(b.x, b.y, b.w, b.h, alpha(Theme::achtung(), 0.35));
            let mut x = b.x;
            while x < b.x + b.w { draw_line(x, b.y + b.h, (x + b.h).min(b.x + b.w), b.y + b.h - (b.x + b.w - x).min(b.h), 1.0, alpha(BLACK, 0.4)); x += 10.0; }
        }
        let hov = b.contains(maus);
        if wahl == Some(teil) { draw_rectangle_lines(b.x - 1.0, b.y - 1.0, b.w + 2.0, b.h + 2.0, 3.0, Theme::gold()); } else if hov && klick { draw_rectangle_lines(b.x, b.y, b.w, b.h, 1.5, alpha(Theme::text(), 0.6)); }
        if klick && ui.hit(b) { geklickt = Some(teil); }
    }
    // floodlights at the four outer corners, the scoreboard behind the left end
    let (ax, ay) = (PL / 2.0 + g + 3.0 * RANG_M + 3.0, PW / 2.0 + g + 3.0 * RANG_M + 3.0);
    if s.flutlicht {
        for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let (x, y) = (cx + sx * ax * sc, cy + sy * ay * sc);
            draw_circle(x, y, 7.0, alpha(hex(0xfff3b0), 0.25));
            draw_rectangle(x - 3.0, y - 3.0, 6.0, 6.0, hex(0x9aa3ad));
        }
    }
    if s.anzeigetafel {
        let (x, y) = (cx - ax * sc - 2.0, cy - 9.0 * sc);
        draw_rectangle(x - 3.0, y, 5.0, 18.0 * sc, hex(0x111111));
        draw_rectangle(x - 1.5, y + 2.0, 2.0, 18.0 * sc - 4.0, hex(0xf5c400));
    }
    if klick && geklickt.is_none() && ui.hit(p) { geklickt = Some(crate::stadion::GANZ); }
    geklickt
}

/// A part in a few words: kind, tiers, block, roof, places.
fn beschreibung(c: &Career, s: &Stadion, teil: u8) -> String {
    let t = crate::inhalt::t;
    let plaetze = crate::tf!("st.plaetze", format!("{:.0}", s.plaetze(teil)));
    match teil {
        0..=3 => {
            let se = &s.seiten[teil as usize];
            match se.art {
                TRIBUENE => format!("{} · {} · {} · {} · {plaetze}", t("st.art.2"), t(&format!("st.raenge.{}", se.raenge.clamp(1, 3))), t(&format!("st.block.{}", se.block.min(2))), t(if se.dach { "st.dach.ja" } else { "st.dach.nein" })), // roh
                WALL => format!("{} · {plaetze}", t("st.art.1")),
                _ => t("st.art.0").to_string(),
            }
        }
        4..=7 => if s.ecken[(teil - 4) as usize] { format!("{} · {plaetze}", t(if s.rund { "st.ecke.rund" } else { "st.ecke.zu" })) } else { t("st.ecke.offen").to_string() },
        _ => {
            let mut v = vec![t(if s.rund { "st.form.rund" } else { "st.form.eckig" }).to_string()];
            if s.laufbahn { v.push(t("st.laufbahn").into()); }
            for (an, k) in [(s.flutlicht, "st.flutlicht"), (s.anzeigetafel, "st.tafel"), (s.gruen, "st.gruen")] { if an { v.push(t(k).into()); } } // roh
            let _ = c;
            v.join(" · ")
        }
    }
}

/// Verein › Stadium: the plan of the ground and its works; the facilities on the second tab.
pub(super) fn stadion_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let t = crate::inhalt::t;
    c.wirtschaft_an();
    if !c.stadion_aktiv() { v.tab = 3; finanzen(ui, v, c); return; }
    tabs(ui, v, &[t("st.reiter.plan"), t("st.reiter.anlagen")]);
    if v.tab != 0 { v.tab = 3; finanzen(ui, v, c); v.tab = 1; return; }
    let y = seite_oben();
    let farben = (Theme::verein(), Theme::verein_tief());
    let (mut wahl, entwurf) = Z.with(|z| (z.borrow().wahl, z.borrow().entwurf.clone()));
    let korrektur = entwurf.is_some();
    let s = entwurf.clone().unwrap_or_else(|| c.stadion.clone());
    // left: the plan, below it the new stadium
    let l = Rect::new(x0() + 4.0, y, cbreite() * 0.6 - 6.0, hoehe() - y - 16.0);
    let name = crate::stadion::eintrag(&c.club().name).and_then(|e| e["stadion"].as_str().map(str::to_string))
        .or_else(|| crate::realdaten::verein(&c.club().name).map(|rd| rd.stadion.clone()).filter(|n| !n.is_empty())).unwrap_or_else(|| t("verein.stadion").to_string());
    ui.card_titled(l, &crate::tf!("st.titel", name, format!("{:.0}", c.kapazitaet())), Theme::akzent());
    let nb_h = 120.0;
    let pr = Rect::new(l.x + 10.0, l.y + 44.0, l.w - 20.0, l.h - 60.0 - nb_h);
    if let Some(k) = plan(ui, &s, pr, farben, wahl, true) {
        wahl = Some(k);
        // the correction: a click changes the part right away
        if let Some(mut e) = entwurf.clone() {
            match k {
                0..=3 => { let se = &mut e.seiten[k as usize]; *se = match (se.art, se.raenge) { (LEER, _) => crate::stadion::Seite { art: WALL, name: se.name.clone(), ..Default::default() }, (WALL, _) => crate::stadion::Seite { art: TRIBUENE, raenge: 1, dach: true, name: se.name.clone(), ..Default::default() }, (_, r) if r < 3 => crate::stadion::Seite { raenge: r + 1, ..se.clone() }, _ => crate::stadion::Seite { name: se.name.clone(), ..Default::default() } }; }
                4..=7 => e.ecken[(k - 4) as usize] = !e.ecken[(k - 4) as usize],
                _ => {}
            }
            Z.with(|z| z.borrow_mut().entwurf = Some(e));
        }
        Z.with(|z| { let mut z = z.borrow_mut(); z.wahl = Some(k); z.fokus = false; z.name = if k < 4 { c.stadion.seiten[k as usize].name.clone() } else { String::new() }; });
    }
    let quelle = if korrektur { t("st.korrektur_modus") } else if c.stadion.echt { t("st.quelle.echt") } else { t("st.quelle.standard") };
    ui.text_passend(quelle, l.x + 14.0, pr.y + pr.h + 4.0, 13.0, l.w - 28.0, 1, if korrektur { Theme::achtung() } else { Theme::gedaempft() });
    neubau(ui, v, c, Rect::new(l.x + 14.0, l.y + l.h - nb_h - 6.0, l.w - 28.0, nb_h));
    // right: the chosen part and its works, the overview, the chronicle
    let r = Rect::new(x0() + cbreite() * 0.6 + 10.0, y, cbreite() * 0.4 - 6.0, hoehe() - y - 16.0);
    let teil = wahl;
    ui.card_titled(r, &teil.map_or_else(|| t("st.ueberblick").to_string(), |k| c.stadion_teilname(k)), Theme::gold());
    let mut yy = r.y + 62.0;
    let breite = r.w - 28.0;
    match teil {
        None => {
            let st = &c.stadion;
            let z = [crate::tf!("st.zahlen", format!("{:.0}", st.plaetze_summe()), format!("{:.0}", st.steh_anteil() * 100.0), format!("{:.0}", st.dach_anteil() * 100.0), st.stufe()),
                crate::tf!("st.wirkungen", format!("{:+.1}", c.stadion_atmo()), format!("{:.1}", c.stadion_heim() * 100.0)), t("st.wahl_hinweis").to_string()];
            for x in z { yy = ui.paragraph(&x, r.x + 14.0, yy, 15.0, breite, Theme::text2()) + 8.0; }
        }
        Some(k) => {
            yy = ui.paragraph(&beschreibung(c, &s, k), r.x + 14.0, yy, 15.0, breite, Theme::text2()) + 8.0;
            if korrektur {
                // the correction's own switches: roof and block of a side, round and track for the ground
                let mut e = s.clone();
                let mut neu = false;
                if k < 4 && e.seiten[k as usize].art == TRIBUENE {
                    let se = &mut e.seiten[k as usize];
                    if ui.button(Rect::new(r.x + 14.0, yy, 150.0, 30.0), t("st.dach"), se.dach) { se.dach = !se.dach; neu = true; }
                    if ui.button(Rect::new(r.x + 174.0, yy, 200.0, 30.0), t(&format!("st.block.{}", se.block.min(2))), false) { se.block = match se.block { 0 => 2, 2 => 1, _ => 0 }; neu = true; } // roh
                    yy += 40.0;
                }
                if k == crate::stadion::GANZ {
                    if ui.button(Rect::new(r.x + 14.0, yy, 150.0, 30.0), t("st.form.rund"), e.rund) { e.rund = !e.rund; neu = true; }
                    if ui.button(Rect::new(r.x + 174.0, yy, 170.0, 30.0), t("st.laufbahn"), e.laufbahn) { e.laufbahn = !e.laufbahn; neu = true; }
                    yy += 40.0;
                }
                if neu { Z.with(|z| z.borrow_mut().entwurf = Some(e)); }
            } else {
                if let Some(b) = c.stadion.bau.iter().find(|b| b.teil == k) {
                    ui.text(&crate::tf!("st.im_bau", c.stadion_werk(b.teil, b.art), b.fertig.saturating_sub(c.abs())), r.x + 14.0, yy + 14.0, 15.0, Theme::achtung());
                    yy += 34.0;
                }
                for art in c.stadion.moeglich(k) {
                    let (mehr, atmo, dach) = c.stadion_vorschau(k, art);
                    let mut titel = c.stadion_werk(k, art);
                    if art == crate::stadion::BLOCK { let nb = match c.stadion.seiten[k as usize].block { 0 => 2, 2 => 1, _ => 0 }; titel = format!("{titel} · {}", crate::tf!("st.block_ziel", t(&format!("st.block.{nb}")))); } // roh
                    ui.text_semi(&ui.fit(&titel, 16.0, breite - 110.0), r.x + 14.0, yy + 14.0, 16.0, Theme::text());
                    let mut d = crate::tf!("st.detail", money(c.stadion_kosten(k, art)), Career::stadion_dauer(art), format!("{mehr:+.0}"));
                    if atmo.abs() > 0.05 { d = format!("{d} · {}", crate::tf!("st.wirkung.atmo", format!("{atmo:+.1}"))); }
                    if dach.abs() > 0.5 { d = format!("{d} · {}", crate::tf!("st.wirkung.dach", format!("{dach:+.0}"))); }
                    ui.text_passend(&d, r.x + 14.0, yy + 34.0, 13.0, breite - 110.0, 2, Theme::text2());
                    if ui.button(Rect::new(r.x + r.w - 110.0, yy, 96.0, 30.0), t("st.bauen"), false) {
                        match c.stadion_bauen(k, art) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
                    }
                    yy += 62.0;
                }
                // renaming a stand is free
                if k < 4 && c.stadion.seiten[k as usize].art != LEER {
                    let (mut name, fokus) = Z.with(|z| (z.borrow().name.clone(), z.borrow().fokus));
                    let f = Rect::new(r.x + 14.0, yy + 4.0, breite - 140.0, 36.0);
                    if ui.hit(f) { Z.with(|z| z.borrow_mut().fokus = true); }
                    let enter = ui.input(f, &mut name, fokus, t("st.name_platzhalter"));
                    Z.with(|z| z.borrow_mut().name = name.clone());
                    if ui.button(Rect::new(r.x + r.w - 136.0, yy + 6.0, 122.0, 32.0), t("st.umbenennen"), false) || enter {
                        c.stadion_umbenennen(k as usize, &name);
                        Z.with(|z| z.borrow_mut().fokus = false);
                        v.toast(&crate::tf!("st.umbenannt_titel", c.club().name.clone(), name), true);
                    }
                    yy += 50.0;
                }
            }
        }
    }
    // the free correction, once
    if korrektur {
        if ui.button_gold(Rect::new(r.x + 14.0, yy + 6.0, 170.0, 34.0), t("st.speichern")) {
            if let Some(e) = Z.with(|z| z.borrow_mut().entwurf.take()) { c.stadion_korrigieren(e); v.toast(t("st.gespeichert"), true); }
        }
        if ui.button(Rect::new(r.x + 194.0, yy + 6.0, 140.0, 34.0), t("st.abbrechen"), false) { Z.with(|z| z.borrow_mut().entwurf = None); }
        yy += 50.0;
    } else if !c.stadion.korrigiert {
        if ui.button(Rect::new(r.x + 14.0, yy + 6.0, breite, 34.0), t("st.korrigieren"), false) { Z.with(|z| z.borrow_mut().entwurf = Some(c.stadion.clone())); }
        yy = ui.paragraph(t("st.korrigieren_info"), r.x + 14.0, yy + 58.0, 13.0, breite, Theme::gedaempft()) + 6.0;
    }
    // the chronicle: finished works, newest first
    if !c.stadion.chronik.is_empty() && yy < r.y + r.h - 60.0 {
        ui.text_semi(&t("st.chronik_titel").to_uppercase(), r.x + 14.0, yy + 20.0, 13.0, Theme::gedaempft());
        yy += 30.0;
        for (abs, satz) in c.stadion.chronik.iter().rev() {
            if yy > r.y + r.h - 24.0 { break; }
            let (s0, d0) = (abs / crate::date::SEASON_DAYS, abs % crate::date::SEASON_DAYS);
            ui.text_passend(&format!("{} · {}", crate::date::short(s0, d0), crate::saisonrueckblick::satz(satz)), r.x + 14.0, yy + 14.0, 14.0, breite, 1, Theme::text2());
            yy += 24.0;
        }
    }
}

/// The new stadium (neubau.rs): template and size with a small preview, the cost, the button; or how long it still takes.
fn neubau(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect) {
    let t = crate::inhalt::t;
    ui.text_semi(&t("nb.titel").to_uppercase(), r.x, r.y + 12.0, 13.0, Theme::gedaempft());
    if c.neubau_laeuft() { ui.text(&crate::tf!("nb.laeuft", c.neubau.fertig.saturating_sub(c.abs())), r.x, r.y + 44.0, 16.0, Theme::achtung()); return; }
    if c.neubau_faktor() > 1.0 { ui.text(t("nb.offen"), r.x, r.y + 44.0, 16.0, Theme::gut()); return; }
    let (vorlage, groesse) = Z.with(|z| (z.borrow().vorlage, z.borrow().groesse));
    let namen: Vec<&str> = crate::stadion::VORLAGEN.iter().map(|k| t(&format!("nb.vorlage.{k}"))).collect(); // roh
    let vw = r.w - 150.0;
    if let Some(k) = ui.segment(Rect::new(r.x, r.y + 22.0, vw, 30.0), &namen, vorlage) { Z.with(|z| z.borrow_mut().vorlage = k); }
    let gr: Vec<String> = crate::neubau::GROESSEN.iter().map(|g| crate::tf!("nb.groesse", format!("{:.0}", g * 100.0))).collect();
    let grr: Vec<&str> = gr.iter().map(|s| s.as_str()).collect();
    if let Some(k) = ui.segment(Rect::new(r.x, r.y + 60.0, vw * 0.5, 30.0), &grr, groesse) { Z.with(|z| z.borrow_mut().groesse = k); }
    let farben = (Theme::verein(), Theme::verein_tief());
    plan(ui, &Stadion::vorlage(vorlage as u8), Rect::new(r.x + r.w - 140.0, r.y + 8.0, 140.0, r.h - 10.0), farben, None, false);
    let mehr = c.kapazitaet() * crate::neubau::GROESSEN[groesse];
    ui.text(&crate::tf!("nb.vorschau", format!("{:.0}", c.kapazitaet() + mehr)), r.x + vw * 0.5 + 12.0, r.y + 81.0, 14.0, Theme::text2());
    if ui.button(Rect::new(r.x, r.y + 96.0, vw, 30.0), &crate::tf!("nb.knopf", money(c.neubau_kosten(groesse))), false) {
        match c.neubau_starten(vorlage as u8, groesse) { Ok(m) => v.toast(&m, true), Err(e) => v.toast(&e, false) }
    }
}
