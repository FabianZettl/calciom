//! The cards of the TV graphics (tv.rs decides which one comes when): one kit of head, rows, bars, wide card with a figure
//! and footer, in the look of the competition (tvlook.rs). Sizes are pixels of a 1920×1080 picture.
use crate::game::Career;
use crate::pages::{club_color, liga_zonen, seite_wappen, tabellen_zone, zone_farbe, Look, Nebenher};
use crate::tvlook::TvLook;
use crate::ui::{draw_circle, draw_circle_lines};
use crate::ui::*;
use macroquad::prelude::*;

/// Height of a card's head, side of the square cards at the bottom right, footer of the wide card.
pub const KOPF: f32 = 54.0;
pub const Q: f32 = 300.0;
const FUSS: f32 = 52.0;
/// The wide card and how far a figure sticks out above it.
pub const BREIT: Vec2 = vec2(960.0, 350.0);
pub const UEBER: f32 = 80.0;
/// A single figure.
pub const EINZEL: Vec2 = vec2(340.0, KOPF + 90.0);
/// Rows of the live table, its row height.
const ZEILEN: usize = 7;
const ZEILE: f32 = 46.0;
pub const TABELLE: Vec2 = vec2(450.0, KOPF + ZEILEN as f32 * ZEILE);
/// Row of the match lists.
pub const LISTE: f32 = 44.0;

/// A text too wide for `maxw` gets smaller (title or plain type).
pub fn klein(ui: &Ui, s: &str, mut g: f32, maxw: f32, titel: bool) -> f32 {
    // glyphs come in whole pixels, so the width does not shrink in step with the size: a few rounds
    for _ in 0..8 { let m = if titel { ui.measure_title(s, g) } else { ui.measure_semi(s, g) }; if m <= maxw { break; } g *= (maxw / m).min(0.98); }
    g
}
fn kurz(ui: &Ui, s: &str, g: f32, maxw: f32) -> String {
    let mut t: String = s.to_string();
    if ui.measure_title(&t, g) <= maxw { return t; }
    while !t.is_empty() && ui.measure_title(&format!("{t}…"), g) > maxw { t.pop(); }
    t + "…"
}

/// A player with a still of his figure (standbild.rs), if there is one.
pub type Figur<'a> = Option<&'a Texture2D>;
/// What a wide card shows beside the figure: lines under the name, the big value with its label, the footer.
pub struct Breit { pub kopf: String, pub p: usize, pub klub: usize, pub zeilen: Vec<String>, pub wert: (String, String), pub stand: (usize, usize, [u32; 2]), pub fuss: String }
/// Rounds the corners of the card `r` in a finished picture (premultiplied); what sticks out of it stays.
pub fn runden(b: &mut image::RgbaImage, r: Rect, ecke: f32) {
    if ecke <= 0.0 { return; }
    let n = ecke.ceil() as u32;
    for (sx, sy) in [(false, false), (true, false), (false, true), (true, true)] {
        for i in 0..n { for j in 0..n {
            // distance from the centre of the corner's circle to the middle of the pixel
            let d = vec2(ecke - i as f32 - 0.5, ecke - j as f32 - 0.5);
            let a = (ecke - d.length() + 0.5).clamp(0.0, 1.0);
            let (x, y) = (if sx { r.x + r.w - 1.0 - i as f32 } else { r.x + i as f32 }, if sy { r.y + r.h - 1.0 - j as f32 } else { r.y + j as f32 });
            if a < 1.0 { if let Some(p) = b.get_pixel_mut_checked(x as u32, y as u32) { for k in &mut p.0 { *k = (*k as f32 * a) as u8; } } }
        } }
    }
}

pub struct Bild<'a> { pub ui: &'a Ui, pub c: &'a Career, pub lk: &'a Look, pub tl: &'a TvLook, pub cid: Option<u16>, pub w: f32 }
impl Bild<'_> {
    fn auf(&self, bg: Color) -> Color { self.tl.auf(bg) }
    fn titel(&self, s: &str, x: f32, y: f32, g: f32, maxw: f32, f: Color) { self.ui.title(&self.kurz(s, g, maxw), x, y, g, f); }
    fn kurz(&self, s: &str, g: f32, maxw: f32) -> String { kurz(self.ui, s, g, maxw) }
    fn titel_rechts(&self, s: &str, x: f32, y: f32, g: f32, maxw: f32, f: Color) { let s = self.kurz(s, g, maxw); self.ui.title(&s, x - self.ui.measure_title(&s, g), y, g, f); }
    fn titel_mitte(&self, s: &str, x: f32, y: f32, g: f32, f: Color) { self.ui.title(s, x - self.ui.measure_title(s, g) / 2.0, y, g, f); }
    /// A name in the title face: smaller first (down to 0.7), then cut.
    fn name(&self, s: &str, x: f32, y: f32, g: f32, maxw: f32, f: Color) { let k = klein(self.ui, s, g, maxw, true).max(g * 0.6); self.titel(s, x, y, k, maxw + 0.5, f); }
    fn name_rechts(&self, s: &str, x: f32, y: f32, g: f32, maxw: f32, f: Color) { let k = klein(self.ui, s, g, maxw, true).max(g * 0.6); self.titel_rechts(s, x, y, k, maxw + 0.5, f); }
    fn semi_mitte(&self, s: &str, x: f32, y: f32, g: f32, maxw: f32, f: Color) { self.ui.text_center(s, x, y, klein(self.ui, s, g, maxw, false), f); }

    /// The head of every card: gradient or two slanted plates, the competition's logo, the name, at the right a minute or a word.
    fn kopf(&self, name: &str, rechts: &str) { self.kopf_in(Rect::new(0.0, 0.0, self.w, KOPF), name, rechts); }
    fn kopf_in(&self, r: Rect, name: &str, rechts: &str) {
        let (ui, tl) = (self.ui, self.tl);
        let [a, b] = tl.se.verlauf;
        let g = 23.0;
        let rb = if rechts.is_empty() { 0.0 } else { ui.measure_title(rechts, g) + 28.0 };
        let schraege = r.h * 0.5;
        let k = r.x + r.w - rb.max(if tl.se.schraeg { 30.0 } else { 14.0 });
        if tl.se.schraeg {
            draw_rectangle(r.x, r.y, r.w, r.h, b);
            draw_rectangle(r.x, r.y, k - schraege - r.x, r.h, a);
            draw_triangle(vec2(k - schraege, r.y), vec2(k, r.y), vec2(k - schraege, r.y + r.h), a);
        } else { gradient_h(r.x, r.y, r.w, r.h, a, b); }
        if tl.sterne { tl.sterne_in(Rect::new(r.x + r.w * 0.4, r.y, r.w * 0.6, r.h)); }
        if tl.linie_h > 0.0 { draw_rectangle(r.x, r.y + r.h - tl.linie_h, r.w, tl.linie_h, tl.linie); }
        let my = r.y + (r.h - tl.linie_h) / 2.0;
        let mut x = r.x + 16.0;
        if self.cid.is_some() && ui.wettbewerb_logo(x + 17.0, my, 14.0, self.cid) {
            draw_circle(x + 17.0, my, 19.0, WHITE);
            ui.wettbewerb_logo(x + 17.0, my, 14.0, self.cid);
            x += 46.0;
        }
        self.name(name, x, my + 8.0, g, k - if tl.se.schraeg { schraege * 0.6 } else { 0.0 } - x - 6.0, tl.kopf_text[0]);
        self.titel_rechts(rechts, r.x + r.w - 14.0, my + 8.0, g, rb, tl.kopf_text[1]);
    }
    /// The footer of a card: a light strip.
    fn fuss(&self, y: f32) -> Color { draw_rectangle(0.0, y, self.w, FUSS, self.tl.fuss); self.auf(self.tl.fuss) }
    /// Head and shoulders with number; without a photo the drawn figure (ui::player_photo).
    fn kopfbild(&self, x: f32, y: f32, r: f32, p: usize, klub: usize, bg: Color) {
        let pl = &self.c.world.players[p];
        self.ui.player_photo_nr(x, y, r, pl.id, &pl.name, pl.no, lesbar(club_color(self.c, klub).0, bg, 1.8));
    }
    /// A figure on `boden`, fading out there by itself; else the cut-out photo, else the drawn head.
    fn figur(&self, f: Figur, p: usize, klub: usize, mitte: f32, boden: f32, h: f32, bg: Color) {
        let pl = &self.c.world.players[p];
        if let Some(t) = f { let b = h * t.width() / t.height(); draw_texture_ex(t, mitte - b / 2.0, boden - h, WHITE, DrawTextureParams { dest_size: Some(vec2(b, h)), ..Default::default() }); return; }
        let k = h.min(200.0) * 0.8;
        if !self.ui.portraet(Rect::new(mitte - k / 2.0, boden - k, k, k), pl.id) { self.kopfbild(mitte, boden - k * 0.52, k * 0.46, p, klub, bg); }
    }

    /// A player's square card: head, photo with number, name, club and up to two lines (text, size).
    pub fn spieler(&self, kopf: &str, note: Option<f32>, p: usize, klub: usize, zeilen: &[(String, f32)]) {
        let (ui, w) = (self.ui, self.w);
        self.kopf(kopf, &note.map_or(String::new(), |n| crate::fl27werte::dez1(n)));
        let bg = self.grund();
        let f = self.auf(bg);
        let pl = &self.c.world.players[p];
        self.kopfbild(w / 2.0, KOPF + 54.0, 40.0, p, klub, bg);
        self.titel_mitte(&pl.name, w / 2.0, KOPF + 126.0, klein(ui, &pl.name, 24.0, w - 28.0, true), f);
        self.verein_mitte(klub, KOPF + 150.0, bg);
        for (i, (s, g)) in zeilen.iter().enumerate() { self.semi_mitte(s, w / 2.0, KOPF + 188.0 + i as f32 * 28.0, *g, w - 28.0, if i == 0 { f } else { self.tl.leise(bg) }); }
    }
    fn verein_mitte(&self, klub: usize, y: f32, bg: Color) {
        let (ui, w, kl) = (self.ui, self.w, &self.c.world.clubs[klub]);
        let g = klein(ui, &kl.name, 15.0, w - 56.0, false);
        let x = (w - ui.measure_semi(&kl.name, g) - 24.0) / 2.0;
        seite_wappen(ui, x + 9.0, y - 5.0, 10.0, kl, bg);
        ui.text_semi(&kl.name, x + 24.0, y, g, self.tl.leise(bg));
    }
    pub fn herausragend(&self, klub: usize, k: &crate::herausragend::Karte) {
        let (gross, label, zusatz) = crate::herausragend::texte(k);
        self.spieler(crate::inhalt::t(&format!("ui.hr.kat.{}", k.kat)), k.note, k.p, klub, &[(format!("{gross} {label}"), 19.0), (zusatz, 14.0)]); // roh
    }

    /// The wide card: the figure at the left sticks out above it, the name very large, the big value at the right, below the
    /// footer with the score.
    pub fn breit(&self, x: &Breit, fig: Figur) {
        let (ui, w, c) = (self.ui, self.w, self.c);
        let (oben, unten) = (UEBER, BREIT.y - FUSS);
        self.tl.grund(Rect::new(0.0, oben, w, unten - oben));
        self.kopf_in(Rect::new(0.0, oben, w, KOPF), "", "");
        let bg = self.tl.flaeche[1];
        let (f, l) = (self.auf(bg), self.tl.leise(bg));
        let tx = 330.0;
        self.name(&x.kopf, tx, oben + 34.0, 24.0, w - tx - 24.0, self.tl.kopf_text[0]);
        self.figur(fig, x.p, x.klub, 165.0, unten, unten - 6.0, bg);
        let wert_b = if x.wert.0.is_empty() { 0.0 } else { 190.0 };
        let platz = w - tx - wert_b - 30.0;
        let pl = &c.world.players[x.p];
        self.name(&pl.name, tx, oben + KOPF + 72.0, 78.0, platz, f);
        let kl = &c.world.clubs[x.klub];
        let y = oben + KOPF + 104.0;
        seite_wappen(ui, tx + 13.0, y - 7.0, 14.0, kl, bg);
        ui.text_semi(&kl.name, tx + 36.0, y, klein(ui, &kl.name, 21.0, platz - 36.0, false), f);
        for (i, s) in x.zeilen.iter().take(2).enumerate() { ui.text_semi(s, tx, y + 28.0 + 23.0 * i as f32, klein(ui, s, 18.0, platz, false), l); }
        if wert_b > 0.0 {
            let mx = w - 24.0 - wert_b / 2.0;
            self.titel_mitte(&x.wert.0, mx, oben + KOPF + 98.0, klein(ui, &x.wert.0, 94.0, wert_b, true), f);
            self.semi_mitte(&x.wert.1, mx, oben + KOPF + 130.0, 18.0, wert_b, l);
        }
        let ff = self.fuss(unten);
        let (h, a, st) = x.stand;
        let ty = unten + 34.0;
        let e = self.zeile_stand(18.0, ty, 22.0, h, a, st, 560.0, ff);
        self.ui.text_right(&ui.fit(&x.fuss, 17.0, w - e - 40.0), w - 18.0, ty - 1.0, 17.0, ff);
    }
    /// "crest HOME 2:1 AWAY crest" in one line; returns where it ends.
    #[allow(clippy::too_many_arguments)]
    fn zeile_stand(&self, x: f32, y: f32, g: f32, h: usize, a: usize, st: [u32; 2], maxw: f32, f: Color) -> f32 {
        let (ui, k) = (self.ui, |i: usize| &self.c.world.clubs[i]);
        let mitte = format!("{}:{}", st[0], st[1]); // roh
        let (hn, an) = (k(h).name.to_uppercase(), k(a).name.to_uppercase());
        let g = klein(ui, &format!("{hn}  {mitte}  {an}"), g, maxw - 70.0, true).max(15.0); // roh
        let halb = (maxw - 70.0 - ui.measure_title(&mitte, g + 3.0) - 24.0) / 2.0;
        let (hn, an) = (self.kurz(&hn, g, halb), self.kurz(&an, g, halb));
        let mut x = x + 13.0;
        seite_wappen(ui, x, y - g * 0.36, 13.0, k(h), self.tl.fuss);
        x += 20.0;
        for (s, g, dx) in [(&hn, g, 12.0), (&mitte, g + 3.0, 12.0), (&an, g, 20.0)] { ui.title(s, x, y, g, f); x += ui.measure_title(s, g) + dx; }
        seite_wappen(ui, x, y - g * 0.36, 13.0, k(a), self.tl.fuss);
        x + 13.0
    }

    /// Half-time and full time: both clubs large with the score between them, below who scored.
    pub fn standbar(&self, kopf: &str, wort: &str, h: usize, a: usize, st: [u32; 2], tore: &[Vec<String>; 2]) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(kopf, wort);
        let hoehe = 92.0;
        let bg = self.tl.se.zeilen[0];
        draw_rectangle(0.0, KOPF, w, hoehe, bg);
        let (f, my) = (self.auf(bg), KOPF + hoehe / 2.0);
        for (k, x) in [(h, 52.0), (a, w - 52.0)] { seite_wappen(ui, x, my, 32.0, &c.world.clubs[k], bg); }
        let platz = w / 2.0 - 100.0 - 80.0;
        self.name(&c.world.clubs[h].name.to_uppercase(), 100.0, my + 12.0, 34.0, platz, f);
        self.name_rechts(&c.world.clubs[a].name.to_uppercase(), w - 100.0, my + 12.0, 34.0, platz, f);
        self.stand(st[0] as i32, st[1] as i32, w / 2.0, my, 44.0, bg);
        let y = KOPF + hoehe;
        let n = tore[0].len().max(tore[1].len());
        if n == 0 { return; }
        draw_rectangle(0.0, y, w, n as f32 * 26.0 + 16.0, self.tl.fuss);
        let f = self.auf(self.tl.fuss);
        for (i, z) in tore[0].iter().enumerate() { ui.text_semi(&ui.fit(z, 17.0, w / 2.0 - 130.0), 100.0, y + 27.0 + 26.0 * i as f32, 17.0, f); }
        for (i, z) in tore[1].iter().enumerate() { ui.text_right(&ui.fit(z, 17.0, w / 2.0 - 130.0), w - 100.0, y + 27.0 + 26.0 * i as f32, 17.0, f); }
    }
    pub fn standbar_hoehe(n: usize) -> f32 { KOPF + 92.0 + if n > 0 { n as f32 * 26.0 + 16.0 } else { 0.0 } }

    /// Matches in rows: both clubs, between them day and time.
    pub fn spiele(&self, kopf: &str, l: &[(usize, usize, String, String)]) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(kopf, "");
        for (i, (h, a, oben, unten)) in l.iter().enumerate() {
            let (y, bg) = (KOPF + LISTE * i as f32, self.tl.se.zeilen[i % 2]);
            draw_rectangle(0.0, y, w, LISTE, bg);
            let (f, my) = (self.auf(bg), y + LISTE / 2.0);
            let platz = w / 2.0 - 46.0 - 40.0;
            seite_wappen(ui, 24.0, my, 14.0, &c.world.clubs[*h], bg);
            seite_wappen(ui, w - 24.0, my, 14.0, &c.world.clubs[*a], bg);
            self.name(&c.world.clubs[*h].name, 46.0, my + 6.0, 18.0, platz, f);
            self.name_rechts(&c.world.clubs[*a].name, w - 46.0, my + 6.0, 18.0, platz, f);
            self.semi_mitte(oben, w / 2.0, my - 2.0, 14.0, 74.0, f);
            self.semi_mitte(unten, w / 2.0, my + 15.0, 13.0, 74.0, self.tl.leise(bg));
        }
    }
    /// Three clubs with a value each (title race).
    pub fn vereine(&self, kopf: &str, rechts: &str, l: &[(usize, String)]) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(kopf, rechts);
        let rh = (Q - KOPF) / l.len().max(1) as f32;
        for (i, (k, wert)) in l.iter().enumerate() {
            let (y, bg) = (KOPF + i as f32 * rh, self.tl.se.zeile(i, *k == c.own));
            draw_rectangle(0.0, y, w, rh, bg);
            let (f, my) = (self.auf(bg), y + rh / 2.0);
            seite_wappen(ui, 38.0, my, 22.0, &c.world.clubs[*k], bg);
            self.titel(wert, 74.0, my - 2.0, 24.0, w - 84.0, f);
            ui.text_semi(&c.world.clubs[*k].name, 74.0, my + 20.0, klein(ui, &c.world.clubs[*k].name, 15.0, w - 84.0, false), self.tl.leise(bg));
        }
    }
    /// The last meeting of the two clubs: its score, when and where.
    pub fn duell(&self, h: usize, a: usize, st: [u32; 2], zeile: &str) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(crate::inhalt::t("ui.tv.duell"), "");
        let bg = self.grund();
        for (k, x) in [(h, 74.0), (a, w - 74.0)] {
            seite_wappen(ui, x, KOPF + 66.0, 34.0, &c.world.clubs[k], bg);
            self.semi_mitte(&c.world.clubs[k].name, x, KOPF + 124.0, 15.0, 126.0, self.auf(bg));
        }
        self.stand(st[0] as i32, st[1] as i32, w / 2.0, KOPF + 172.0, 36.0, bg);
        self.semi_mitte(zeile, w / 2.0, KOPF + 226.0, 14.0, w - 28.0, self.tl.leise(bg));
    }
    /// The ground and both coaches.
    pub fn stadion(&self, name: &str, ort: &str, trainer: [(usize, String); 2]) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(crate::inhalt::t("ui.tv.stadion"), "");
        let bg = self.grund();
        let f = self.auf(bg);
        self.titel_mitte(name, w / 2.0, KOPF + 48.0, klein(ui, name, 28.0, w - 28.0, true), f);
        self.semi_mitte(ort, w / 2.0, KOPF + 74.0, 15.0, w - 28.0, self.tl.leise(bg));
        draw_rectangle(14.0, KOPF + 92.0, w - 28.0, 1.0, alpha(f, 0.3));
        ui.text_center(crate::inhalt::t("ui.tv.trainer"), w / 2.0, KOPF + 116.0, 15.0, self.tl.leise(bg));
        for (i, (k, n)) in trainer.iter().enumerate() {
            let y = KOPF + 150.0 + 50.0 * i as f32;
            seite_wappen(ui, 38.0, y, 19.0, &c.world.clubs[*k], bg);
            self.name(n, 72.0, y + 8.0, 22.0, w - 84.0, f);
        }
    }
    /// A substitution: who comes on, who goes off.
    pub fn wechsel(&self, rein: usize, raus: usize, klub: usize, minute: u32) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(crate::inhalt::t("ui.tv.wechsel"), &format!("{minute}'")); // roh
        let rh = (Q - KOPF) / 2.0;
        for (i, (p, auf)) in [(rein, true), (raus, false)].into_iter().enumerate() {
            let (y, bg) = (KOPF + i as f32 * rh, self.tl.se.zeilen[i % 2]);
            draw_rectangle(0.0, y, w, rh, bg);
            let my = y + rh / 2.0;
            self.kopfbild(52.0, my, 34.0, p, klub, bg);
            let pl = &c.world.players[p];
            self.name(&pl.name, 104.0, my + 2.0, 24.0, w - 116.0, self.auf(bg));
            let (col, d) = (lesbar(if auf { Theme::gut() } else { Theme::problem() }, bg, 3.0), if auf { -1.0 } else { 1.0 });
            draw_triangle(vec2(104.0, my + 20.0 - 5.0 * d), vec2(118.0, my + 20.0 - 5.0 * d), vec2(111.0, my + 20.0 + 6.0 * d), col);
            ui.text_semi(crate::inhalt::t(if auf { "ui.tv.rein" } else { "ui.tv.raus" }), 126.0, my + 25.0, 15.0, self.tl.leise(bg)); // roh
        }
    }
    /// Expected goals over the match: two stepped lines with their value at the end.
    pub fn xg(&self, l: &[(u32, [f32; 2])], h: usize, a: usize, minute: u32) {
        let c = self.c;
        self.kopf(crate::inhalt::t("ui.tv.xg"), &format!("{minute}'")); // roh
        let bg = self.grund();
        let f = self.auf(bg);
        let farben = <[Color; 2]>::from(crate::pages::paar_farben(c, h, a)).map(|x| lesbar(x, bg, 2.2));
        let Some(&(bis, ende)) = l.last() else { return };
        for (i, k) in [h, a].into_iter().enumerate() {
            let x = 34.0 + i as f32 * self.w / 2.0;
            seite_wappen(self.ui, x, KOPF + 32.0, 17.0, &c.world.clubs[k], bg);
            self.titel(&crate::herausragend::dez(ende[i], 2), x + 28.0, KOPF + 42.0, 28.0, 90.0, f);
            draw_rectangle(x + 28.0, KOPF + 50.0, 60.0, 4.0, farben[i]);
        }
        let r = Rect::new(18.0, KOPF + 72.0, self.w - 36.0, Q - KOPF - 90.0);
        let hoch = ende[0].max(ende[1]).max(1.0);
        for k in 0..=2 { draw_rectangle(r.x, r.y + r.h * k as f32 / 2.0, r.w, 1.0, alpha(f, 0.25)); }
        let ort = |m: u32, x: f32| vec2(r.x + r.w * m as f32 / bis.max(1) as f32, r.y + r.h * (1.0 - x / hoch));
        for i in 0..2 {
            let mut vor = ort(0, 0.0);
            for &(m, x) in l {
                let p = ort(m, x[i]);
                draw_line(vor.x, vor.y, p.x, vor.y, 3.0, farben[i]);
                draw_line(p.x, vor.y, p.x, p.y, 3.0, farben[i]);
                vor = p;
            }
        }
    }
    /// Possession of the last minutes: two big shares and a bar.
    pub fn besitz(&self, x: [u32; 2], n: u32, h: usize, a: usize, minute: u32) {
        let (c, w) = (self.c, self.w);
        self.kopf(crate::inhalt::t("live.st.besitz"), &format!("{minute}'")); // roh
        let bg = self.grund();
        let f = self.auf(bg);
        let farben = <[Color; 2]>::from(crate::pages::paar_farben(c, h, a)).map(|x| lesbar(x, bg, 1.8));
        for (i, k) in [h, a].into_iter().enumerate() {
            let mx = w * (0.26 + 0.48 * i as f32);
            seite_wappen(self.ui, mx, KOPF + 54.0, 30.0, &c.world.clubs[k], bg);
            self.titel_mitte(&format!("{}%", x[i]), mx, KOPF + 136.0, 44.0, f); // roh
        }
        let b = w - 36.0;
        let t = b * x[0] as f32 / (x[0] + x[1]).max(1) as f32;
        draw_rectangle(18.0, KOPF + 158.0, t - 1.0, 12.0, farben[0]);
        draw_rectangle(18.0 + t + 1.0, KOPF + 158.0, b - t - 1.0, 12.0, farben[1]);
        self.semi_mitte(&crate::tf!("ui.tv.letzte_minuten", n), w / 2.0, KOPF + 206.0, 17.0, w - 28.0, self.tl.leise(bg));
    }
    /// Where the players stood on average: one upright pitch a team, attacking upwards. `l`: side, number, row (0 own goal
    /// line … 1), column (0 left … 1).
    pub fn positionen(&self, l: &[(u8, u32, f32, f32)], h: usize, a: usize, minute: u32) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(crate::inhalt::t("ui.tv.positionen"), &format!("{minute}'")); // roh
        let bg = self.tl.se.zeilen[0];
        draw_rectangle(0.0, KOPF, w, 400.0, bg);
        for (i, k) in [h, a].into_iter().enumerate() {
            let r = Rect::new(14.0 + i as f32 * w / 2.0, KOPF + 50.0, w / 2.0 - 28.0, 320.0);
            seite_wappen(ui, r.x + 14.0, KOPF + 26.0, 15.0, &c.world.clubs[k], bg);
            self.name(&c.world.clubs[k].name, r.x + 38.0, KOPF + 33.0, 18.0, r.w - 40.0, self.auf(bg));
            draw_rectangle(r.x, r.y, r.w, r.h, hex(0x1f5e34));
            let s = alpha(WHITE, 0.45);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, s);
            draw_rectangle(r.x, r.y + r.h / 2.0, r.w, 1.5, s);
            draw_circle_lines(r.x + r.w / 2.0, r.y + r.h / 2.0, 30.0, 1.5, s);
            for y in [r.y, r.y + r.h - 46.0] { draw_rectangle_lines(r.x + r.w * 0.24, y, r.w * 0.52, 46.0, 3.0, s); }
            let col = lesbar(club_color(c, k).0, hex(0x1f5e34), 1.8);
            for (_, nr, tief, breit) in l.iter().filter(|x| x.0 as usize == i) {
                let (x, y) = (r.x + 14.0 + (r.w - 28.0) * breit, r.y + r.h - 14.0 - (r.h - 28.0) * tief);
                draw_circle(x, y, 14.0, WHITE);
                draw_circle(x, y, 12.5, col);
                ui.text_center(&nr.to_string(), x, y + 5.0, 14.0, on(col));
            }
        }
    }
    pub const POSITIONEN: Vec2 = vec2(520.0, KOPF + 384.0);

    /// Rows of the live table around the own club: zone stripe, place, crest, name, matches, goal difference, points. Each row
    /// slides from its place in `vorher` to its new one (`e` 0 → 1); a club that went up or down shows an arrow and by how many.
    pub fn tabelle(&self, n: &Nebenher, vorher: &[usize], e: f32) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        let l = c.league();
        let Some((pokal, rang)) = n.rang(c) else { return };
        let (ab, rel, pout, auf, po, euro) = liga_zonen(c, l);
        self.tl.grund(Rect::new(0.0, 0.0, w, TABELLE.y));
        let ich = rang.iter().position(|z| z.club == c.own).unwrap_or(0);
        let von = ich.saturating_sub(ZEILEN / 2).min(rang.len().saturating_sub(ZEILEN));
        let e = e * e * (3.0 - 2.0 * e);
        let mut zeilen: Vec<(usize, usize, f32)> = (0..rang.len()).map(|i| {
            let j = vorher.iter().position(|&k| k == rang[i].club).unwrap_or(i);
            (i, j, j as f32 + (i as f32 - j as f32) * e - von as f32)
        }).filter(|x| x.2 > -1.0 && x.2 < ZEILEN as f32).collect();
        // the rows that move most are drawn last, over the others
        zeilen.sort_by_key(|x| x.0.abs_diff(x.1));
        for (i, j, pos) in zeilen {
            let z = &rang[i];
            let y = KOPF + pos * ZEILE;
            let eigen = z.club == c.own;
            let bg = self.tl.se.zeile(i, eigen);
            let f = self.auf(bg);
            draw_rectangle(0.0, y, w, ZEILE, bg);
            // Europe: the last 16 at once, the play-offs, out (as on the cup page)
            let zone = if pokal.is_some() { Some(if i < 8 { Theme::gut() } else if i < 24 { Theme::achtung() } else { Theme::problem() }) } else { tabellen_zone(i + 1, rang.len(), ab, &rel, &pout, auf, &po, &euro).map(zone_farbe) };
            if let Some(z) = zone { draw_rectangle(0.0, y + 1.0, 5.0, ZEILE - 2.0, z); }
            let (ty, my) = (y + ZEILE / 2.0 + 8.0, y + ZEILE / 2.0);
            // the old place until the row is half way
            self.titel_rechts(&(if e < 0.5 { j } else { i } + 1).to_string(), 42.0, ty, 22.0, 40.0, f);
            let k = &c.world.clubs[z.club];
            seite_wappen(ui, 68.0, my, 15.0, k, bg);
            let bewegt = i != j;
            self.name(&k.name.to_uppercase(), 94.0, ty, 21.0, w - 94.0 - if bewegt { 196.0 } else { 160.0 }, f);
            if bewegt {
                let (cx, d, col) = (w - 186.0, if i < j { -1.0 } else { 1.0 }, alpha(lesbar(if i < j { Theme::gut() } else { Theme::problem() }, bg, 3.0), e));
                draw_triangle(vec2(cx - 6.0, my - 4.0 * d), vec2(cx + 6.0, my - 4.0 * d), vec2(cx, my + 5.0 * d), col);
                ui.text_semi(&i.abs_diff(j).to_string(), cx + 9.0, my + 6.0, 16.0, alpha(f, e));
            }
            let leise = self.tl.leise(bg);
            ui.text_center(&z.p.to_string(), w - 142.0, ty - 1.0, 19.0, leise);
            ui.text_center(&format!("{:+}", z.gf - z.ga).replace('-', "−"), w - 92.0, ty - 1.0, 19.0, leise);
            self.titel_rechts(&z.pts.to_string(), w - 18.0, ty + 1.0, 25.0, 60.0, f);
        }
        // the head last: rows sliding in from above go under it
        self.kopf(pokal.map_or(&c.world.leagues[l].anzeige(), |k| &c.world.cups[k].name), &format!("{:.0}'", n.minute)); // roh
    }
    /// A score in two boxes, as in the lists of a competition page.
    pub fn stand(&self, h: i32, a: i32, x: f32, y: f32, g: f32, boden: Color) {
        let b = g * 1.3;
        let col = self.tl.marke(boden);
        for (t, k) in [(h, -1.0), (a, 1.0)] {
            let cx = x + k * (b / 2.0 + 1.5);
            draw_rectangle(cx - b / 2.0, y - b / 2.0, b, b, col);
            self.titel_mitte(&t.to_string(), cx, y + g * 0.36, g, self.auf(col));
        }
    }
    /// One figure of the match, small: both crests with their value, a bar between them. `art` as in tv.rs `WERTE`.
    pub fn einzel(&self, name: &str, x: [f32; 2], art: u8, h: usize, a: usize, minute: u32) {
        let (c, w) = (self.c, self.w);
        self.kopf(name, &format!("{minute}'")); // roh
        let bg = self.tl.se.zeilen[0];
        draw_rectangle(0.0, KOPF, w, EINZEL.y - KOPF, bg);
        let f = self.auf(bg);
        let z = |x: f32| match art { 1 => format!("{x:.0}%"), 2 => format!("{x:.2}"), _ => format!("{x:.0}") }; // roh
        let my = KOPF + 34.0;
        for (k, mx) in [(h, 34.0), (a, w - 34.0)] { seite_wappen(self.ui, mx, my, 20.0, &c.world.clubs[k], bg); }
        self.titel(&z(x[0]), 66.0, my + 12.0, 34.0, 100.0, f);
        self.titel_rechts(&z(x[1]), w - 66.0, my + 12.0, 34.0, 100.0, f);
        let farben = <[Color; 2]>::from(crate::pages::paar_farben(c, h, a)).map(|x| lesbar(x, bg, 1.8));
        let b = w - 28.0;
        let t = if x[0] + x[1] > 0.0 { b * x[0] / (x[0] + x[1]) } else { b / 2.0 };
        draw_rectangle(14.0, KOPF + 68.0, (t - 1.0).max(0.0), 8.0, farben[0]);
        draw_rectangle(14.0 + t + 1.0, KOPF + 68.0, (b - t - 1.0).max(0.0), 8.0, farben[1]);
    }
    /// The ground of a square card under its banner.
    pub fn grund(&self) -> Color { let bg = self.tl.se.zeilen[0]; draw_rectangle(0.0, KOPF, self.w, Q - KOPF, bg); if self.tl.sterne { self.tl.sterne_in(Rect::new(0.0, KOPF, self.w, Q - KOPF)); } bg }
    /// The crowd: the number big, below it sold out or how full, and a derby as such.
    pub fn zuschauer(&self, (z, kap, voll): (u32, u32, bool), derby: bool, minute: u32, name: &str) {
        let (ui, w, t) = (self.ui, self.w, crate::inhalt::t);
        self.kopf(name, &format!("{minute}'")); // roh
        let bg = self.grund(); let f = self.auf(bg);
        ui.text_center(t("ui.zuschauer.titel"), w / 2.0, KOPF + 58.0, 17.0, self.tl.leise(bg));
        let zahl = crate::world::ganzzahl(z);
        self.titel_mitte(&zahl, w / 2.0, KOPF + 118.0, klein(ui, &zahl, 44.0, w - 28.0, true), f);
        let zeile = if voll { t("ui.zuschauer.tv_ausverkauft").to_string() } else { crate::tf!("ui.zuschauer.voll", (z * 100 / kap.max(1)).to_string()) };
        ui.text_center(&zeile, w / 2.0, KOPF + 160.0, klein(ui, &zeile, 16.0, w - 28.0, false), f);
        if derby { ui.text_center(t("ui.zuschauer.derby"), w / 2.0, KOPF + 190.0, 16.0, f); }
    }
    /// News from another ground: both clubs one under the other with their goals, below the scorer, a red card or full time.
    pub fn tor(&self, t: &crate::pages::Meldung) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        let (heim, gast, st, e, _) = t;
        let ende = e.kind == crate::pages::ENDE;
        self.kopf(crate::inhalt::t("ui.tv.anderswo"), &if ende { crate::inhalt::t("ui.tv.endstand").to_string() } else { format!("{}'", e.min) }); // roh
        let bg = self.grund();
        let f = self.auf(bg);
        let col = self.tl.marke(bg);
        for (i, (k, tore)) in [(*heim, st.0), (*gast, st.1)].into_iter().enumerate() {
            let y = KOPF + 46.0 + i as f32 * 58.0;
            seite_wappen(ui, 30.0, y, 17.0, &c.world.clubs[k], bg);
            self.name(&c.world.clubs[k].name.to_uppercase(), 56.0, y + 8.0, 20.0, w - 56.0 - 62.0, f);
            draw_rectangle(w - 50.0, y - 18.0, 36.0, 36.0, col);
            self.titel_mitte(&tore.to_string(), w - 32.0, y + 10.0, 26.0, self.auf(col));
        }
        draw_rectangle(14.0, KOPF + 140.0, w - 28.0, 1.0, alpha(f, 0.3));
        let zeile = if ende { crate::inhalt::t("ui.tv.abpfiff").to_string() } else { c.world.players[e.pid].name.clone() };
        let g = klein(ui, &zeile, 18.0, w - 50.0, false);
        ui.text_center(&zeile, w / 2.0, KOPF + 184.0, g, f);
        // a red card: the card in front of the name
        if e.kind == 3 { draw_rectangle(w / 2.0 - ui.measure_semi(&zeile, g) / 2.0 - 16.0, KOPF + 170.0, 10.0, 14.0, hex(0xe5152f)); }
    }
    /// The scores of the matches that began before ours: one row each, over or with its minute.
    pub fn uebersicht(&self, l: &[(usize, usize, (i32, i32), Option<u32>)]) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(crate::inhalt::t("ui.tv.anderswo"), "");
        let mitte = (w - 56.0) / 2.0;
        for (i, (h, a, st, min)) in l.iter().enumerate() {
            let (y, bg) = (KOPF + 34.0 * i as f32, self.tl.se.zeile(i, false));
            let f = self.auf(bg);
            draw_rectangle(0.0, y, w, 34.0, bg);
            let (hn, an, platz) = (&c.world.clubs[*h], &c.world.clubs[*a], mitte - 72.0);
            seite_wappen(ui, 20.0, y + 17.0, 11.0, hn, bg);
            self.name(&hn.name, 38.0, y + 22.0, 15.0, platz, f);
            // the same boxes on both row colours
            self.stand(st.0, st.1, mitte, y + 17.0, 17.0, self.tl.se.zeilen[1]);
            self.name_rechts(&an.name, 2.0 * mitte - 38.0, y + 22.0, 15.0, platz, f);
            seite_wappen(ui, 2.0 * mitte - 20.0, y + 17.0, 11.0, an, bg);
            // "Full time" has 50 px: Barlow
            crate::schriften::mit(None, || self.titel_rechts(&min.map_or_else(|| crate::inhalt::t("ui.tv.endstand").to_string(), |m| format!("{m}'")), w - 10.0, y + 23.0, 16.0, 50.0, f)); // roh
        }
    }
    /// Where each team attacked: share of its actions in the last third down the left, through the centre, down the
    /// right (from its own direction of play).
    pub fn angriff(&self, x: [[u32; 3]; 2], h: usize, a: usize, minute: u32) {
        let (ui, c, w, t) = (self.ui, self.c, self.w, crate::inhalt::t);
        self.kopf(t("ui.tv.angriff"), &format!("{minute}'")); // roh
        let boden = self.tl.se.zeilen[1];
        draw_rectangle(0.0, KOPF, w, 28.0, boden);
        let (x0, cw) = (64.0, (w - 76.0) / 3.0);
        for (j, k) in ["ui.tv.links", "ui.tv.mitte", "ui.tv.rechts"].iter().enumerate() { ui.text_center(t(k), x0 + cw * (j as f32 + 0.5), KOPF + 19.0, 13.0, self.auf(boden)); } // roh
        let rh = (Q - KOPF - 28.0) / 2.0;
        for (i, (k, v)) in [h, a].iter().zip(x).enumerate() {
            let (y, bg) = (KOPF + 28.0 + i as f32 * rh, self.tl.se.zeile(i, false));
            let f = self.auf(bg);
            draw_rectangle(0.0, y, w, rh, bg);
            seite_wappen(ui, 32.0, y + rh / 2.0, 18.0, &c.world.clubs[*k], bg);
            let sum = v.iter().sum::<u32>().max(1);
            let col = lesbar(club_color(c, *k).0, bg, 1.8);
            for (j, n) in v.iter().enumerate() {
                let (cx, p) = (x0 + cw * (j as f32 + 0.5), n * 100 / sum);
                self.titel_mitte(&format!("{p}%"), cx, y + rh / 2.0 + 6.0, 22.0, f); // roh
                draw_rectangle(cx - (cw - 14.0) / 2.0, y + rh / 2.0 + 16.0, (cw - 14.0) * p as f32 / 100.0, 5.0, col);
            }
        }
    }
    /// Who had the upper hand when: both crests, the home side's pressure up, the away side's down.
    pub fn momentum(&self, kurve: &[f32], pausen: &[u32], h: usize, a: usize, minute: u32) {
        let (c, w) = (self.c, self.w);
        self.kopf(crate::inhalt::t("ui.werte.momentum"), &format!("{minute}'")); // roh
        let bg = self.grund();
        let farben = <[Color; 2]>::from(crate::pages::paar_farben(c, h, a)).map(|x| lesbar(x, bg, 1.8));
        let r = Rect::new(52.0, KOPF + 20.0, w - 66.0, Q - KOPF - 40.0);
        for (i, k) in [h, a].into_iter().enumerate() { seite_wappen(self.ui, 27.0, r.y + r.h * (0.25 + 0.5 * i as f32), 17.0, &c.world.clubs[k], bg); }
        crate::pages::momentum_balken(r, kurve, farben, alpha(self.auf(bg), 0.4), pausen);
    }
    /// Up to three players with a value each: who ran most, the best grades, saves, the scorer race.
    pub fn laufweg(&self, kopf: &str, l: &[(usize, usize, String)], minute: u32) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(kopf, &format!("{minute}'")); // roh
        let rh = (Q - KOPF) / l.len().max(2) as f32;
        for i in 0..l.len().max(2) { draw_rectangle(0.0, KOPF + i as f32 * rh, w, rh, self.tl.se.zeilen[i % 2]); }
        for (i, (p, klub, wert)) in l.iter().enumerate() {
            let (y, bg) = (KOPF + (i as f32 + if l.len() == 1 { 0.5 } else { 0.0 }) * rh, self.tl.se.zeilen[if l.len() == 1 { 0 } else { i % 2 }]);
            if l.len() == 1 { draw_rectangle(0.0, KOPF, w, Q - KOPF, bg); }
            let pl = &c.world.players[*p];
            self.kopfbild(42.0, y + rh / 2.0, 28.0, *p, *klub, bg);
            self.titel(wert, 84.0, y + rh / 2.0 - 1.0, 25.0, w - 94.0, self.auf(bg));
            ui.text_semi(&pl.name, 84.0, y + rh / 2.0 + 21.0, klein(ui, &pl.name, 15.0, w - 94.0, false), self.tl.leise(bg));
        }
    }
    /// A booked or dismissed player: the square card with the card itself beside his photo.
    pub fn verwarnt(&self, kopf: &str, p: usize, klub: usize, rot: bool) {
        self.spieler(kopf, None, p, klub, &[]);
        draw_rectangle(self.w / 2.0 + 58.0, KOPF + 28.0, 32.0, 46.0, if rot { hex(0xe5152f) } else { hex(0xffd400) });
    }
    /// The own club's run before this match: crest, name and the run.
    pub fn serie(&self, text: &str, minute: u32, name: &str) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(name, &format!("{minute}'")); // roh
        let bg = self.grund();
        let f = self.auf(bg);
        seite_wappen(ui, w / 2.0, KOPF + 62.0, 32.0, c.club(), bg);
        let n = c.club().name.to_uppercase();
        self.titel_mitte(&n, w / 2.0, KOPF + 130.0, klein(ui, &n, 18.0, w - 28.0, true), self.tl.leise(bg));
        self.titel_mitte(text, w / 2.0, KOPF + 176.0, klein(ui, text, 26.0, w - 28.0, true), f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nur_die_ecken_der_karte_werden_rund() {
        let mut b = image::RgbaImage::from_pixel(40, 40, image::Rgba([200; 4]));
        runden(&mut b, Rect::new(0.0, 10.0, 40.0, 30.0), 10.0);
        assert_eq!((b.get_pixel(0, 10).0[3], b.get_pixel(39, 39).0[3]), (0, 0));
        assert_eq!((b.get_pixel(0, 5).0[3], b.get_pixel(20, 10).0[3], b.get_pixel(0, 25).0[3]), (200, 200, 200), "above the card, edge and side stay");
    }
}
