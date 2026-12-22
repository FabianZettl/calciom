//! In-game pictures (feature "ingame_bilder"): at a goal, a card, the kick-off and the final whistle of the own match in
//! FL27, CalcioM asks the TV add-on (addon/calciom-tv.cpp) for a picture of the game, keeps it as a JPG in the career
//! folder and indexes it in the save. Shown in the match report, behind the full-screen moments and in the gallery.
//! Numbers in assets/regeln/ingame_bilder.toml.
use crate::game::Career;
use macroquad::prelude::*;
use crate::ui::is_key_pressed;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// A kept picture: file (relative to the career folder), day, season, the match (home, away), minute, kind
/// (tor, karte, anpfiff, abpfiff), player and his club, size on disk; kept by hand (never deleted, outside the disk
/// limit) and the player it was given to (his profile shows it; a player id, so it stays with him after a transfer).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Bild { pub datei: String, pub abs: u32, pub season: u32, pub h: usize, pub a: usize, pub minute: u32, pub art: String, pub spieler: Option<usize>, pub club: Option<usize>, pub groesse: u64,
    #[serde(default)] pub behalten: bool, #[serde(default)] pub zu: Option<usize> }

/// A full-screen moment as it was shown, with its day and the picture behind it (kept for the gallery).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Moment { pub abs: u32, pub season: u32, pub feier: crate::meilensteine::Feier, pub bild: Option<String> }

fn r(k: &str) -> f32 { crate::regeln::f("ingame_bilder", k) }
fn sekunden(k: &str) -> Vec<f64> { crate::regeln::wert("ingame_bilder", k).as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default() }

/// A picture still to take: when, what, and for which match.
/// `neu`: a second try after a black picture.
#[derive(Clone, Debug, PartialEq)]
struct Auftrag { faellig: f64, art: &'static str, minute: u32, spieler: Option<usize>, club: Option<usize>, abs: u32, season: u32, h: usize, a: usize, neu: bool }

/// What became of an answer of the add-on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Antwort { Gut(u64), Schwarz, Kaputt }

/// The match looked at and its last event, pictures planned, requests waiting for an answer (number, picture, since),
/// answers being turned into JPGs, the last request number, no request before `frei`, the last look at the folder;
/// touches so far and since when they stand still, and whether this still phase already has its full-time picture.
#[derive(Default)]
struct Stand {
    spiel: Option<(u32, usize, usize)>, seq: Option<u32>, minute: u32,
    plan: Vec<Auftrag>, offen: Vec<(u32, Auftrag, f64)>, arbeit: Vec<(std::sync::mpsc::Receiver<Antwort>, Bild, Auftrag)>,
    nr: u32, frei: f64, blick: f64,
    umfang: u32, ruhe_seit: f64, ruhe_bild: bool,
}
thread_local! { static STAND: std::cell::RefCell<Stand> = Default::default(); }

/// After minute 90, the touches standing still long enough and this stop without its picture yet.
fn abpfiff_faellig(minute: u32, still: f64, schon: bool) -> bool { minute >= 90 && !schon && still >= r("abpfiff_ruhe") as f64 }

/// One picture per delay, counted from the moment's time.
fn planen(plan: &mut Vec<Auftrag>, a: Auftrag, verz: &[f64]) { for d in verz { plan.push(Auftrag { faellig: a.faellig + d, ..a.clone() }); } }

/// The events after the last one looked at that get a picture: (seq, kind). The first look keeps what was before quiet.
fn neue(vor: Option<u32>, ev: &[(u32, Option<&'static str>)]) -> Vec<(u32, &'static str)> {
    let Some(vor) = vor else { return vec![] };
    ev.iter().filter(|e| e.0 > vor).filter_map(|e| Some((e.0, e.1?))).collect()
}

/// The add-on's answer: "CSH1", number, width, height (u32 little endian), then RGBA rows, top first.
fn lesen(b: &[u8]) -> Option<(u32, image::RgbaImage)> {
    if b.len() < 16 || &b[..4] != b"CSH1" { return None; } // roh
    let u = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let (nr, w, h) = (u(4), u(8), u(12));
    if w == 0 || h == 0 || w > 8192 || h > 8192 { return None; }
    let px = b.get(16..16 + w as usize * h as usize * 4)?.to_vec();
    Some((nr, image::RgbaImage::from_raw(w, h, px)?))
}

/// Nearly all black (a fade between two scenes): the brightest of every 16th pixel at most `grenze` in 99 of 100.
fn schwarz(b: &image::RgbImage, grenze: u8) -> bool {
    let px: Vec<u8> = b.pixels().step_by(16).map(|p| p.0.into_iter().max().unwrap_or(0)).collect();
    px.iter().filter(|&&x| x > grenze).count() * 100 <= px.len()
}
/// The picture without black bars at its edges (the game in 16:9 on a wider or taller screen): a column or row counts as
/// bar when 98 of 100 of its pixels are near black. At most a third goes from each side, thin bars stay.
fn ohne_balken(b: image::RgbImage, grenze: u8) -> image::RgbImage {
    let (w, h) = b.dimensions();
    let dunkel = |n: usize, f: &dyn Fn(u32) -> u8| (0..n as u32).filter(|&i| f(i) <= grenze).count() * 100 >= n * 98;
    let spalte = |x: u32| dunkel(h as usize, &|y| b.get_pixel(x, y).0.into_iter().max().unwrap_or(0));
    let zeile = |y: u32| dunkel(w as usize, &|x| b.get_pixel(x, y).0.into_iter().max().unwrap_or(0));
    let l = (0..w / 3).take_while(|&x| spalte(x)).count() as u32;
    let r = (0..w / 3).take_while(|&x| spalte(w - 1 - x)).count() as u32;
    let o = (0..h / 3).take_while(|&y| zeile(y)).count() as u32;
    let u = (0..h / 3).take_while(|&y| zeile(h - 1 - y)).count() as u32;
    // fewer than 1 in 100 is no bar (a dark edge of the picture)
    let (l, r) = if l + r < w / 100 { (0, 0) } else { (l, r) };
    let (o, u) = if o + u < h / 100 { (0, 0) } else { (o, u) };
    if l + r + o + u == 0 { return b; }
    image::imageops::crop_imm(&b, l, o, w - l - r, h - o - u).to_image()
}

/// At most `breite` wide, without alpha (the game leaves anything there) and black bars, as JPG.
fn jpg(b: image::RgbaImage, breite: u32, q: u8) -> Option<Vec<u8>> {
    let rgb = ohne_balken(image::DynamicImage::ImageRgba8(b).to_rgb8(), r("schwarz_grenze") as u8);
    let rgb = if rgb.width() > breite { let h = (rgb.height() as u64 * breite as u64 / rgb.width() as u64).max(1) as u32; image::imageops::resize(&rgb, breite, h, image::imageops::FilterType::Triangle) } else { rgb };
    let mut out = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, q).encode(&rgb, rgb.width(), rgb.height(), image::ColorType::Rgb8).ok()?;
    Some(out)
}

/// The add-on's file into a JPG at `ziel`: its size; a black picture is not kept.
fn umwandeln(von: &Path, ziel: &Path, breite: u32, q: u8, grenze: u8) -> Antwort {
    let Some((_, b)) = std::fs::read(von).ok().and_then(|x| lesen(&x)) else { return Antwort::Kaputt };
    if schwarz(&image::DynamicImage::ImageRgba8(b.clone()).to_rgb8(), grenze) { return Antwort::Schwarz; }
    let Some(j) = jpg(b, breite, q) else { return Antwort::Kaputt };
    match ziel.parent().map(std::fs::create_dir_all).and_then(Result::ok).and_then(|_| std::fs::write(ziel, &j).ok()) { Some(()) => Antwort::Gut(j.len() as u64), None => Antwort::Kaputt }
}

/// Which pictures go when the career's pictures use more than `max` bytes: whole matches (one a day), the oldest
/// ordinary ones first, those with a full-screen moment (`highlight`) last. Kept pictures neither count nor go.
fn zu_viel(bilder: &[Bild], highlight: &dyn Fn(u32) -> bool, max: u64) -> Vec<usize> {
    let mut summe: u64 = bilder.iter().filter(|b| !b.behalten).map(|b| b.groesse).sum();
    let mut spiele: Vec<(bool, u32)> = bilder.iter().map(|b| (highlight(b.abs), b.abs)).collect();
    spiele.sort();
    spiele.dedup();
    let mut weg = vec![];
    for (_, abs) in spiele {
        if summe <= max { break; }
        for (i, b) in bilder.iter().enumerate().filter(|(_, b)| b.abs == abs && !b.behalten) { weg.push(i); summe -= b.groesse; }
    }
    weg
}

/// The kept picture that fits a full-screen moment: for a player his latest goal; for a title, a cup or a milestone of
/// the club the full time (else a goal) of the last match in the week before. None before a match and for an absence.
pub fn passend<'a>(bilder: &'a [Bild], art: &str, spieler: Option<usize>, heute: u32) -> Option<&'a Bild> {
    if matches!(art, "derby" | "finale" | "verletzung" | "sperre") { return None; } // roh
    if let Some(p) = spieler {
        let b = bilder.iter().rev().find(|b| b.spieler == Some(p) && b.art == "tor"); // roh
        // a new signing has no match of ours behind him
        if b.is_some() || matches!(art, "neuzugang" | "vertrag") { return b; } // roh
    }
    let letzt = bilder.iter().rev().find(|b| b.abs <= heute && b.abs + 7 >= heute)?.abs;
    let tag = || bilder.iter().rev().filter(move |b| b.abs == letzt);
    tag().find(|b| b.art == "abpfiff").or_else(|| tag().find(|b| b.art == "tor")).or_else(|| tag().next()) // roh
}

/// The pictures of a kind of the last match between these two, one per moment (the first taken).
pub fn vom_spiel<'a>(bilder: &'a [Bild], h: usize, a: usize, art: &str) -> Vec<&'a Bild> {
    let Some(abs) = bilder.iter().filter(|b| b.h == h && b.a == a).map(|b| b.abs).max() else { return vec![] };
    let mut v: Vec<&Bild> = vec![];
    for b in bilder.iter().filter(|b| b.abs == abs && b.h == h && b.a == a && b.art == art) {
        if !v.iter().any(|x| x.minute == b.minute && x.spieler == b.spieler) { v.push(b); }
    }
    v
}

impl Career {
    /// A full-screen moment was closed: kept for the gallery with the picture it showed (absences are not kept).
    pub fn moment_merken(&mut self, f: crate::meilensteine::Feier) {
        if matches!(f.art.as_str(), "verletzung" | "sperre") { return; } // roh
        let bild = passend(&self.ingame_bilder, &f.art, f.spieler, self.abs()).map(|b| b.datei.clone());
        self.momente.push(Moment { abs: self.abs(), season: self.world.season, feier: f, bild });
    }
    /// A new picture into the index; over the disk limit the oldest ordinary matches lose theirs. A full-time picture
    /// replaces the match's earlier one (a long stop after minute 90 that was not the end yet).
    fn bild_dazu(&mut self, b: Bild) {
        if b.art == "abpfiff" { // roh
            let alt: Vec<String> = self.ingame_bilder.iter().filter(|x| x.art == b.art && x.abs == b.abs && x.h == b.h).map(|x| x.datei.clone()).collect();
            self.ingame_bilder.retain(|x| !alt.contains(&x.datei));
            for d in alt { let _ = std::fs::remove_file(self.karriere_dir().join(d)); }
        }
        self.ingame_bilder.push(b);
        let tage: Vec<u32> = self.momente.iter().map(|m| m.abs).collect();
        let mut weg = zu_viel(&self.ingame_bilder, &|abs| tage.contains(&abs), (r("max_mb") as f64 * 1e6) as u64);
        weg.sort_unstable();
        for i in weg.into_iter().rev() { let b = self.ingame_bilder.remove(i); let _ = std::fs::remove_file(self.karriere_dir().join(&b.datei)); }
    }
}

/// Every frame: new goals and cards of the running match planned, due requests written for the add-on, its answers
/// turned into JPGs beside the window's thread and kept.
pub fn takt(v: &crate::pages::View, c: &mut Career) {
    if !c.feature("ingame_bilder") { return; } // roh
    let jetzt = crate::ui::jetzt();
    let mut fertig = vec![];
    STAND.with(|s| {
        let s = &mut *s.borrow_mut();
        let mut nochmal = vec![];
        s.arbeit.retain(|(rx, b, a)| match rx.try_recv() {
            Ok(Antwort::Gut(g)) => { fertig.push(Bild { groesse: g, ..b.clone() }); false }
            // a fade: once more a moment later
            Ok(Antwort::Schwarz) => { if !a.neu { nochmal.push(Auftrag { faellig: jetzt + r("schwarz_neu") as f64, neu: true, ..a.clone() }); } false }
            Ok(Antwort::Kaputt) => false,
            Err(e) => e == std::sync::mpsc::TryRecvError::Empty,
        });
        s.plan.extend(nochmal);
        if s.plan.is_empty() && s.offen.is_empty() && v.fl27.is_none() { return; }
        let ordner = crate::fl27::sider().join("content/calciom-tv"); // roh
        if v.fl27.is_some() { if let (Some(m), Some(t)) = (&v.fl27_ansicht, c.today_match()) { s.beobachten(c, m, t, jetzt, &ordner); } }
        // the add-on reads one request at a time
        if jetzt >= s.frei { if let Some(i) = s.plan.iter().position(|a| a.faellig <= jetzt) {
            let a = s.plan.remove(i);
            // numbers go on from the clock, so an answer left from another run is never taken for a new one
            if s.nr == 0 { s.nr = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs()) % 1_000_000_000) as u32 * 4; }
            s.nr += 1;
            s.frei = jetzt + r(crate::id("abstand")) as f64;
            if crate::fl27::spielordner().join("calciom-tv.addon64").is_file() && crate::fl27::atomic_write(&ordner.join("shot.req"), s.nr.to_string().as_bytes()).is_ok() { s.offen.push((s.nr, a, jetzt)); } // roh
        } }
        // answers, a few times a second
        if jetzt - s.blick < 0.25 { return; }
        s.blick = jetzt;
        let warten = r(crate::id("warten")) as f64;
        let (breite, q, grenze) = (r(crate::id("breite")) as u32, r(crate::id("qualitaet")) as u8, r("schwarz_grenze") as u8); // roh
        let mut i = 0;
        while i < s.offen.len() {
            let (nr, a, seit) = s.offen[i].clone();
            let von = ordner.join(format!("shot-{nr}.bin")); // roh
            if von.is_file() {
                s.offen.remove(i);
                let datei = format!("bilder/{}/{}/{:03}-{}-{nr}.jpg", a.season, a.abs, a.minute, a.art); // roh
                let ziel = c.karriere_dir().join(&datei);
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || { let g = umwandeln(&von, &ziel, breite, q, grenze); let _ = std::fs::remove_file(&von); let _ = tx.send(g); });
                s.arbeit.push((rx, Bild { datei, abs: a.abs, season: a.season, h: a.h, a: a.a, minute: a.minute, art: a.art.into(), spieler: a.spieler, club: a.club, groesse: 0, ..Default::default() }, a));
            } else if jetzt - seit > warten { s.offen.remove(i); } else { i += 1; }
        }
    });
    for b in fertig { c.bild_dazu(b); }
}

impl Stand {
    /// The running match: kick-off on the first look from minute 0, then every new goal and card.
    fn beobachten(&mut self, c: &Career, m: &pesm_coaching_zone::live::MatchView, t: (crate::game::Wo, usize), jetzt: f64, ordner: &Path) {
        use pesm_coaching_zone::live::EventKind as K;
        let f = c.fixture(t);
        let spiel = (c.abs(), f.h, f.a);
        let basis = Auftrag { faellig: jetzt, art: "anpfiff", minute: m.minute, spieler: None, club: None, abs: c.abs(), season: c.world.season, h: f.h, a: f.a, neu: false }; // roh
        if self.spiel != Some(spiel) {
            (self.spiel, self.seq, self.umfang, self.ruhe_seit, self.ruhe_bild) = (Some(spiel), None, 0, jetzt, false);
            // answers of an earlier match are old
            if let Ok(d) = std::fs::read_dir(ordner) { for e in d.flatten() { if e.file_name().to_string_lossy().starts_with("shot-") { let _ = std::fs::remove_file(e.path()); } } } // roh
            if m.minute == 0 { planen(&mut self.plan, basis.clone(), &sekunden("anpfiff")); } // roh
        }
        self.minute = m.minute;
        // the final whistle: after minute 90 the touches stand still; each such stop gets one picture, the last one stays
        let umfang: u32 = m.players.iter().map(|p| p.touches + p.passes).sum();
        if umfang != self.umfang { (self.umfang, self.ruhe_seit, self.ruhe_bild) = (umfang, jetzt, false); }
        if abpfiff_faellig(m.minute, jetzt - self.ruhe_seit, self.ruhe_bild) {
            self.ruhe_bild = true;
            planen(&mut self.plan, Auftrag { art: "abpfiff", ..basis.clone() }, &sekunden("abpfiff")); // roh
        }
        let ev: Vec<(u32, Option<&'static str>)> = m.events.iter().map(|e| (e.seq, match e.kind { K::Goal | K::OwnGoal => Some("tor"), K::Yellow | K::SecondYellow | K::Red => Some("karte"), _ => None })).collect(); // roh
        let neu = neue(self.seq, &ev);
        if !neu.is_empty() {
            let idx = crate::livespiel::index(c, f.h, f.a);
            for (seq, art) in neu {
                let Some(e) = m.events.iter().find(|e| e.seq == seq) else { continue };
                let spieler = m.players.iter().find(|p| p.side == e.side && p.slot == e.slot).and_then(|p| idx.get(&p.id).copied());
                planen(&mut self.plan, Auftrag { art, minute: e.minute, spieler, club: Some([f.h, f.a][e.side.min(1)]), ..basis.clone() }, &sekunden(art));
            }
        }
        self.seq = ev.iter().map(|e| e.0).chain(self.seq).max().or(Some(0));
    }
}

thread_local! {
    static TEX: std::cell::RefCell<std::collections::HashMap<(String, bool), Option<Texture2D>>> = Default::default();
    static GELADEN: std::cell::Cell<f64> = const { std::cell::Cell::new(-1.0) };
    static GROSS: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}
/// The texture of a kept picture (`klein`: a thumbnail). One file is read per frame, so a page full of pictures fills
/// in without a freeze; None while it waits or when the file is gone.
pub fn textur(c: &Career, datei: &str, klein: bool) -> Option<Texture2D> {
    let key = (datei.to_string(), klein);
    if let Some(t) = TEX.with(|m| m.borrow().get(&key).cloned()) { return t; }
    let jetzt = crate::ui::jetzt();
    if jetzt - GELADEN.with(|g| g.get()) < 0.015 { return None; }
    GELADEN.with(|g| g.set(jetzt));
    let t = std::fs::read(c.karriere_dir().join(datei)).ok().and_then(|b| image::load_from_memory(&b).ok()).map(|i| {
        let i = if klein { i.thumbnail(480, 270) } else { i }.to_rgba8();
        let t = Texture2D::from_rgba8(i.width() as u16, i.height() as u16, i.as_raw());
        t.set_filter(FilterMode::Linear);
        t
    });
    // shortcut: the whole cache goes when it gets big (about 100 MB of thumbnails); an LRU if galleries get much bigger
    TEX.with(|m| { let mut m = m.borrow_mut(); if m.len() > 240 { m.clear(); } m.insert(key, t.clone()); });
    t
}
/// A picture filling `r`, cut to its shape from the middle.
pub fn zeichnen(t: &Texture2D, r: Rect, farbe: Color) {
    let k = (r.w / t.width()).max(r.h / t.height());
    let (sw, sh) = (r.w / k, r.h / k);
    draw_texture_ex(t, r.x, r.y, farbe, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), source: Some(Rect::new((t.width() - sw) / 2.0, (t.height() - sh) / 2.0, sw, sh)), ..Default::default() });
}
/// A picture full size over the page until a click or Escape.
pub fn gross_oeffnen(datei: &str) { GROSS.with(|g| *g.borrow_mut() = Some(datei.to_string())); }
pub fn gross_offen() -> bool { GROSS.with(|g| g.borrow().is_some()) }
// the player list of the full view is open
thread_local! { static WAHL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// Draws the open picture over the page (pages::draw_page); `klick`: the page's click, taken before the page was drawn.
/// Below it: keep, save a copy, give it to a player of the squad (that keeps it too). Any other click closes it.
pub fn gross(ui: &mut crate::ui::Ui, v: &mut crate::pages::View, c: &mut Career, klick: bool) {
    use crate::inhalt::t;
    let Some(datei) = GROSS.with(|g| g.borrow().clone()) else { return };
    // the page's cards under it no longer shorten its texts
    ui.bild_beginnen();
    let (w, h) = (crate::ui::breite(), crate::ui::hoehe());
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.88));
    if let Some(tx) = textur(c, &datei, false) {
        let k = ((w - 80.0) / tx.width()).min((h - 140.0) / tx.height());
        let (bw, bh) = (tx.width() * k, tx.height() * k);
        draw_texture_ex(&tx, (w - bw) / 2.0, (h - 100.0 - bh) / 2.0 + 20.0, WHITE, DrawTextureParams { dest_size: Some(vec2(bw, bh)), ..Default::default() });
    }
    ui.clicked = klick;
    ui.fokus_oben();
    let mut genutzt = false;
    // a moment's picture without an entry (deleted since) has no buttons
    if let Some(i) = c.ingame_bilder.iter().position(|b| b.datei == datei) {
        let b = c.ingame_bilder[i].clone();
        let (y, kw) = (h - 64.0, 220.0);
        let x = w / 2.0 - 1.5 * kw - 12.0;
        if ui.button(Rect::new(x, y, kw, 40.0), t(if b.behalten { "ui.galerie.behalten_an" } else { "ui.galerie.behalten" }), b.behalten) { c.ingame_bilder[i].behalten = !b.behalten; genutzt = true; }
        if ui.button(Rect::new(x + kw + 12.0, y, kw, 40.0), t("ui.galerie.kopie"), false) {
            match kopie(c, &datei) { Ok(z) => v.toast(&crate::tf!("ui.galerie.kopiert", z), true), Err(e) => v.toast(&e, false) }
            genutzt = true;
        }
        let wer = b.zu.map_or_else(|| t("ui.galerie.zuordnen").to_string(), |p| c.world.players[p].name.clone());
        if ui.button(Rect::new(x + 2.0 * (kw + 12.0), y, kw, 40.0), &ui.fit(&wer, 18.0, kw - 20.0), b.zu.is_some()) { WAHL.with(|x| x.set(!x.get())); genutzt = true; }
        if WAHL.with(|x| x.get()) {
            // the squad in columns above the buttons; the event's player marked when he is ours
            let mut wer: Vec<Option<usize>> = vec![None];
            wer.extend(c.squad().into_iter().map(Some));
            let vor = b.zu.or(b.spieler.filter(|&p| c.gehoert_uns(p)));
            let zeilen = ((y - 120.0) / 30.0).floor().max(1.0) as usize;
            let spalten = wer.len().div_ceil(zeilen);
            let pw = 220.0 * spalten as f32;
            let feld = Rect::new(w / 2.0 - pw / 2.0 - 10.0, y - 20.0 - zeilen.min(wer.len()) as f32 * 30.0 - 20.0, pw + 20.0, zeilen.min(wer.len()) as f32 * 30.0 + 20.0);
            crate::ui::rrect(feld.x, feld.y, feld.w, feld.h, 12.0, crate::ui::Theme::ueberlagerung());
            genutzt |= ui.hover(feld);
            for (k, p) in wer.iter().enumerate() {
                let r = Rect::new(feld.x + 10.0 + (k / zeilen) as f32 * 220.0, feld.y + 10.0 + (k % zeilen) as f32 * 30.0, 214.0, 28.0);
                if *p == vor || ui.hover(r) { crate::ui::rrect(r.x, r.y, r.w, r.h, 8.0, crate::ui::Theme::erhoehung()); }
                let name = p.map_or_else(|| t("ui.galerie.niemand").to_string(), |p| c.world.players[p].name.clone());
                ui.text(&name, r.x + 8.0, r.y + 20.0, 15.0, crate::ui::Theme::text());
                if ui.hit(r) {
                    let x = &mut c.ingame_bilder[i];
                    x.zu = *p;
                    if p.is_some() { x.behalten = true; }
                    WAHL.with(|x| x.set(false));
                }
            }
        }
    }
    if (klick && !genutzt) || is_key_pressed(KeyCode::Escape) { GROSS.with(|g| *g.borrow_mut() = None); WAHL.with(|x| x.set(false)); }
    ui.clicked = false;
}
/// A copy of a kept picture in the person's pictures folder (Pictures/CalcioM): where it went.
fn kopie(c: &Career, datei: &str) -> Result<String, String> {
    let heim = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map_err(|e| e.to_string())?; // roh
    let ordner = Path::new(&heim).join("Pictures").join("CalcioM"); // roh
    std::fs::create_dir_all(&ordner).map_err(|e| e.to_string())?;
    let ziel = ordner.join(format!("{}-{}", c.world.clubs[c.own].short, datei.replace(['/', '\\'], "-"))); // roh
    std::fs::copy(c.karriere_dir().join(datei), &ziel).map_err(|e| e.to_string())?;
    Ok(ziel.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bild(abs: u32, art: &str, spieler: Option<usize>, groesse: u64) -> Bild { Bild { datei: format!("{abs}-{art}"), abs, art: art.into(), spieler, groesse, h: 1, a: 2, ..Default::default() } }

    #[test]
    fn zeiten_aus_den_regeln() {
        let mut plan = vec![];
        let a = Auftrag { faellig: 100.0, art: "tor", minute: 23, spieler: Some(7), club: Some(1), abs: 5, season: 2026, h: 1, a: 2, neu: false }; // roh
        planen(&mut plan, a.clone(), &sekunden("tor")); // roh
        assert_eq!(plan.iter().map(|x| x.faellig).collect::<Vec<_>>(), vec![102.0, 105.0, 109.0]);
        assert!(plan.iter().all(|x| x.minute == 23 && x.spieler == Some(7)));
        plan.clear();
        planen(&mut plan, a, &sekunden("karte")); // roh
        assert_eq!(plan.len(), 1);
        assert!(!sekunden("anpfiff").is_empty() && !sekunden("abpfiff").is_empty()); // roh
    }

    #[test]
    fn balken_weg_und_schwarz_erkannt() {
        // a 16:9 picture on a 21:9 screen: black columns left and right
        let mut b = image::RgbImage::from_pixel(344, 144, image::Rgb([3, 3, 3]));
        for x in 44..300 { for y in 0..144 { b.put_pixel(x, y, image::Rgb([40, 140, 60])); } }
        // a dark player at the edge of the picture is not a bar
        for y in 0..20 { b.put_pixel(44, y, image::Rgb([0, 0, 0])); }
        assert!(!schwarz(&b, 16));
        let o = ohne_balken(b, 16);
        assert_eq!(o.dimensions(), (256, 144));
        // no bars: nothing cut; a dark edge thinner than 1 in 100 stays
        let mut g = image::RgbImage::from_pixel(400, 100, image::Rgb([90, 90, 90]));
        for y in 0..100 { g.put_pixel(0, y, image::Rgb([0, 0, 0])); }
        assert_eq!(ohne_balken(g.clone(), 16).dimensions(), (400, 100));
        assert!(!schwarz(&g, 16));
        // a fade: black with a few bright specks
        let mut s = image::RgbImage::from_pixel(320, 180, image::Rgb([2, 2, 4]));
        s.put_pixel(5, 5, image::Rgb([255, 255, 255]));
        assert!(schwarz(&s, 16));
        // an all-black picture keeps its size (nothing to cut to)
        assert_eq!(ohne_balken(s, 16).dimensions().0, 320 - 2 * 106);
    }

    #[test]
    fn behalten_und_zugeordnet() {
        let mut b = vec![bild(10, "tor", None, 40), bild(20, "tor", None, 40), bild(30, "tor", None, 40)]; // roh
        b[0].behalten = true;
        // the kept 40 bytes do not count: 80 of 80 fit
        assert!(zu_viel(&b, &|_| false, 80).is_empty());
        assert_eq!(zu_viel(&b, &|_| false, 0), vec![1, 2], "kept never goes");
        // given to a player: survives save and load (an old save without the fields loads too)
        b[1].zu = Some(42);
        let j = serde_json::to_string(&b).unwrap();
        let z: Vec<Bild> = serde_json::from_str(&j).unwrap();
        assert_eq!(z, b);
        let alt: Bild = serde_json::from_str(r#"{"datei":"x","abs":1,"season":1,"h":0,"a":1,"minute":3,"art":"tor","spieler":null,"club":null,"groesse":5}"#).unwrap(); // roh
        assert!(!alt.behalten && alt.zu.is_none());
    }

    #[test]
    fn abpfiff_nach_der_90() {
        let ruhe = r("abpfiff_ruhe") as f64; // roh
        assert!(!abpfiff_faellig(85, ruhe + 5.0, false), "before minute 90 a stop is a dead ball");
        assert!(!abpfiff_faellig(91, ruhe - 1.0, false));
        assert!(abpfiff_faellig(91, ruhe, false));
        assert!(!abpfiff_faellig(91, ruhe + 5.0, true), "one picture per stop");
    }

    #[test]
    fn erster_blick_bleibt_still() {
        let ev = [(1, Some("tor")), (2, None), (3, Some("karte"))]; // roh
        assert!(neue(None, &ev).is_empty(), "what happened before the first look gets no picture");
        assert_eq!(neue(Some(1), &ev), vec![(3, "karte")]); // roh
        assert!(neue(Some(3), &ev).is_empty());
    }

    #[test]
    fn datei_des_zusatzprogramms() {
        let mut b = b"CSH1".to_vec(); // roh
        for x in [42u32, 2, 1] { b.extend(x.to_le_bytes()); }
        b.extend([255, 0, 0, 7, 0, 0, 255, 9]);
        let (nr, img) = lesen(&b).unwrap();
        assert_eq!((nr, img.width(), img.height()), (42, 2, 1));
        assert_eq!(img.get_pixel(1, 0).0, [0, 0, 255, 9]);
        assert!(lesen(&b[..b.len() - 1]).is_none(), "short file");
        let mut falsch = b.clone(); falsch[3] = b'2';
        assert!(lesen(&falsch).is_none(), "other magic");
        // the JPG: smaller to the width, readable again
        let gross = image::RgbaImage::from_pixel(2000, 1000, image::Rgba([10, 200, 30, 0]));
        let j = jpg(gross, 1280, 85).unwrap();
        let back = image::load_from_memory(&j).unwrap();
        assert_eq!((back.width(), back.height()), (1280, 640));
    }

    #[test]
    fn platz_alte_gewoehnliche_spiele_zuerst() {
        let b = vec![bild(10, "tor", None, 40), bild(10, "abpfiff", None, 40), bild(20, "tor", None, 40), bild(30, "tor", None, 40), bild(40, "tor", None, 40)]; // roh
        assert!(zu_viel(&b, &|_| false, 1000).is_empty());
        // 200 bytes, 120 allowed: day 10 (oldest) goes whole
        assert_eq!(zu_viel(&b, &|_| false, 120), vec![0, 1]);
        // day 10 had a final: day 20 and 30 go first
        assert_eq!(zu_viel(&b, &|d| d == 10, 100), vec![2, 3, 4]);
        assert_eq!(zu_viel(&b, &|d| d == 10, 30), vec![2, 3, 4, 0, 1]);
    }

    #[test]
    fn hintergrund_der_feier() {
        let b = vec![bild(10, "tor", Some(5), 1), bild(10, "abpfiff", None, 1), bild(20, "tor", Some(6), 1), bild(20, "tor", Some(6), 1), bild(20, "abpfiff", None, 1)]; // roh
        assert_eq!(passend(&b, "siegerehrung", None, 21).map(|x| x.datei.as_str()), Some("20-abpfiff")); // roh
        assert_eq!(passend(&b, "meilenstein", Some(5), 21).map(|x| x.abs), Some(10), "his goal"); // roh
        assert!(passend(&b, "titel", None, 40).is_none(), "no match in the week before"); // roh
        assert!(passend(&b, "neuzugang", Some(9), 21).is_none()); // roh
        assert!(passend(&b, "finale", None, 20).is_none()); // roh
        assert_eq!(vom_spiel(&b, 1, 2, "tor").len(), 1, "one per goal, last match"); // roh
    }

    #[test]
    fn momente_werden_gemerkt() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let f = crate::meilensteine::Feier { art: "titel".into(), titel: "Cup".into(), ..Default::default() }; // roh
        c.moment_merken(f);
        c.moment_merken(crate::meilensteine::Feier { art: "verletzung".into(), ..Default::default() }); // roh
        assert_eq!(c.momente.len(), 1);
        let s = serde_json::to_string(&c.momente).unwrap();
        let back: Vec<Moment> = serde_json::from_str(&s).unwrap();
        assert_eq!(back[0].feier.titel, "Cup"); // roh
    }
}
