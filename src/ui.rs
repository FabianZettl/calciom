// Immediate-mode UI kit with the original's dark theme tokens (pesm/ui/theme/Theme.qml).
use macroquad::prelude::*;

pub fn hex(h: u32) -> Color {
    Color::from_rgba((h >> 16) as u8, (h >> 8) as u8, h as u8, 255)
}
pub fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

// Design tokens from the "Gestaltungsleitfaden" (§4): three themes ("Sonntag" light, default; "Flutlicht" dark; "OLED" black)
// and club colours that tint the game. Set once per frame with Theme::set.
thread_local! {
    /// 0 "Sonntag", 1 "Flutlicht", 2 "OLED" (the order of pages::THEMEN).
    static THEMA: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CLUB: std::cell::Cell<u32> = const { std::cell::Cell::new(0xd4152f) };
    static AREA: std::cell::Cell<u32> = const { std::cell::Cell::new(0x38bdf8) };
    /// Accent of the theme: from the own crest (Ui::wappen_farbe) or CalcioM's lawn green.
    static AKZENT: std::cell::Cell<u32> = const { std::cell::Cell::new(MARKE_GRUEN) };
}
// CalcioM colours (Fabian's brand sheet 26.11.2026): lawn green, its light-theme shade, deep green, paper, gold.
pub const MARKE_GRUEN: u32 = 0x34c47c;
pub const MARKE_GRUEN_HELL: u32 = 0x146b43;
pub const MARKE_TIEFGRUEN: u32 = 0x0e3b2a;
pub const MARKE_GOLD: u32 = 0xd9a441;
fn pick(dark: u32, light: u32, oled: u32) -> Color { hex(if Theme::oled() { oled } else if Theme::dark() { dark } else { light }) }
/// The colours of a competition while its page or card is drawn: ground, card; card head from left to right; rows in turn; own row; accent.
#[derive(Clone, Copy, PartialEq)]
pub struct Stil { pub farben: [Color; 2], pub verlauf: [Color; 2], pub zeilen: [Color; 2], pub eigen: Color, pub akzent: Color, pub schraeg: bool, /** Font file (schriften.rs). */ pub schrift: Option<&'static str> }
thread_local! { static SEITE: std::cell::Cell<Option<Stil>> = const { std::cell::Cell::new(None) }; }
/// A competition page's own ground and card colour (Fabian 30.11.), always dark; None: the app's theme again.
/// Returns the colours used before, to go back to them after a single card.
pub fn seite_setzen(f: Option<Stil>) -> Option<Stil> { SEITE.with(|s| s.replace(f)) }
pub fn seite_stil() -> Option<Stil> { SEITE.with(|s| s.get()) }
thread_local! { static FLACH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// While a page is drawn its blocks lie on the ground without a box; windows, start screen and competition pages keep theirs.
pub fn flach_setzen(an: bool) { FLACH.with(|f| f.set(an)); }
pub fn flach() -> bool { FLACH.with(|f| f.get()) && seite_stil().is_none() }
/// The page's colour `i` (0 ground, 1 card), lightened by `hell` (0..1); without one the app's own.
fn seite(i: usize, hell: f32, sonst: Color) -> Color {
    SEITE.with(|s| s.get()).map_or(sonst, |f| { let f = f.farben; let m = |x: f32| x + (1.0 - x) * hell; Color::new(m(f[i].r), m(f[i].g), m(f[i].b), 1.0) })
}
fn lum(c: Color) -> f32 {
    let f = |x: f32| if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) };
    0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
}
/// The colour with the higher contrast on `bg`: white or near black (guide: verein_auf, at least 4.5:1).
/// Characters the Barlow fonts do not have (Fabian 25.11.: a box instead of „→“) drawn as ones they have; emoji and
/// anything else the font lacks left out. A line break stays (multi-line texts split at it before drawing).
pub fn zeichen(s: &str) -> std::borrow::Cow<'_, str> {
    let fehlt = |c: char| !(c == '\n' || (' '..='~').contains(&c) || glyphen().contains(&(c as u32)));
    if s.chars().any(|c| TONOS.iter().any(|t| t.0 == c)) && ohne_tonos(s) != s { return std::borrow::Cow::Owned(zeichen(&ohne_tonos(s)).into_owned()); }
    if !s.chars().any(fehlt) { return std::borrow::Cow::Borrowed(s); }
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c { '→' => o.push('»'), '←' | '⌫' => o.push('«'), '✓' => o.push('√'), '▲' => o.push('+'), '▼' => o.push('−'), '↔' => o.push_str("‹›"), '►' | '▶' => o.push('›'), '◀' => o.push('‹'), '●' | '▮' => o.push('•'), '✗' => o.push('×'), '♪' | '★' => o.push('*'), _ if fehlt(c) => {}, _ => o.push(c) } // roh
    }
    std::borrow::Cow::Owned(o.trim_end().to_string())
}
const TONOS: [(char, char); 7] = [('Ά', 'Α'), ('Έ', 'Ε'), ('Ή', 'Η'), ('Ί', 'Ι'), ('Ό', 'Ο'), ('Ύ', 'Υ'), ('Ώ', 'Ω')]; // roh
/// Greek words in capitals carry no accent (ΜΕΤΑΓΡΑΦΕΣ); a capital that only starts a word keeps it (Ήχος).
fn ohne_tonos(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let gross = |i: Option<usize>| i.and_then(|i| c.get(i)).is_some_and(|x| x.is_uppercase());
    (0..c.len()).map(|i| TONOS.iter().find(|t| t.0 == c[i] && (gross(i.checked_sub(1)) || gross(Some(i + 1)))).map_or(c[i], |t| t.1)).collect()
}
/// The value in a player type and how it comes about: the type's icon, name and what it means, the value, a note, and per ability its name, his value, its weight (share 0–1) and today's change in it.
pub struct Rechnung { pub symbol: u8, pub kopf: String, pub text: &'static str, pub wert: f32, pub hinweis: Option<String>, pub zeilen: Vec<(String, f32, f32, f32)> }
/// The characters the text fonts have (the cmap of the body font, format 4; the three Barlow fonts share it), read once.
pub fn glyphen() -> &'static std::collections::HashSet<u32> {
    static G: std::sync::OnceLock<std::collections::HashSet<u32>> = std::sync::OnceLock::new();
    G.get_or_init(|| cmap4(include_bytes!("../assets/fonts/BarlowSemiCondensed-Medium.ttf")))
}
/// The code points a TrueType font maps to a glyph (Windows Unicode BMP subtable, format 4).
fn cmap4(f: &[u8]) -> std::collections::HashSet<u32> {
    let w = |o: usize| f.get(o..o + 2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]])) as usize;
    let d = |o: usize| f.get(o..o + 4).map_or(0, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])) as usize;
    let mut s = std::collections::HashSet::new();
    let Some(c) = (0..w(4)).map(|i| 12 + 16 * i).find(|&o| f.get(o..o + 4) == Some(b"cmap")).map(|o| d(o + 8)) else { return s }; // roh
    for k in 0..w(c + 2) {
        let e = c + 4 + 8 * k;
        let t = c + d(e + 4);
        if (w(e), w(e + 2), w(t)) != (3, 1, 4) { continue; }
        let seg = w(t + 6);
        let (enden, anfaenge) = (t + 14, t + 16 + seg);
        let (deltas, bereiche) = (anfaenge + seg, anfaenge + 2 * seg);
        for i in 0..seg / 2 {
            let (von, bis, delta, ro) = (w(anfaenge + 2 * i), w(enden + 2 * i), w(deltas + 2 * i) as u16, w(bereiche + 2 * i));
            for ch in von..=bis.min(0xFFFE) {
                let g = if ro == 0 { (ch as u16).wrapping_add(delta) } else { match w(bereiche + 2 * i + ro + 2 * (ch - von)) as u16 { 0 => 0, x => x.wrapping_add(delta) } };
                if g != 0 { s.insert(ch as u32); }
            }
        }
    }
    s
}
pub fn on(bg: Color) -> Color { if (1.05 / (lum(bg) + 0.05)) >= ((lum(bg) + 0.05) / 0.0625) { hex(0xffffff) } else { hex(0x1b1f27) } }
/// Side buttons of the mouse: which way to page (both at once: neither).
fn seitentaste_aus(zurueck: bool, vor: bool, gesperrt: bool) -> Option<bool> { (!gesperrt && zurueck != vor).then_some(vor) }
/// Contrast ratio of two colours (WCAG).
pub fn kontrast(a: Color, b: Color) -> f32 { let (x, y) = (lum(a), lum(b)); (x.max(y) + 0.05) / (x.min(y) + 0.05) }
/// The colour with its lightness moved (darker on light backgrounds, lighter on dark ones) until it reaches `min`
/// contrast against `bg`; the hue stays.
pub fn lesbar(c: Color, bg: Color, min: f32) -> Color {
    if kontrast(c, bg) >= min { return c; }
    let hell = lum(bg) > 0.4;
    let l0 = { let (mx, mn) = (c.r.max(c.g).max(c.b), c.r.min(c.g).min(c.b)); (mx + mn) / 2.0 };
    for k in 1..=20 {
        let l = if hell { l0 * (1.0 - k as f32 / 20.0) } else { l0 + (1.0 - l0) * k as f32 / 20.0 };
        let x = with_light(c, l.clamp(0.0, 1.0), 1.0);
        if kontrast(x, bg) >= min { return x; }
    }
    if hell { hex(0x1b1f27) } else { hex(0xffffff) }
}
/// The main colour of a crest picture (RGBA): the most weighty hue among clearly coloured, opaque pixels (white,
/// black, grey and transparent left out), as the mean of that hue's pixels. None when the crest has no real colour
/// (core/vereinsfarben_ableitung.py: vorherrschende kräftige Farbe).
/// The crest colours found so far, by club id (filled when a crest is first drawn; pages::club_color reads them): every
/// colour with a real share of the crest, the main one first.
pub static WAPPEN_FARBEN: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<u32, Vec<u32>>>> = std::sync::LazyLock::new(Default::default);
/// The crest colours of club id `id` once its crest has been drawn.
pub fn wappen_farben_von(id: u32) -> Vec<u32> { WAPPEN_FARBEN.lock().ok().and_then(|m| m.get(&id).cloned()).unwrap_or_default() }
/// The colours that fill at least a fifth of a crest's opaque pixels, the largest first. A few red letters on a black and
/// white crest (Fulham) are none.
fn wappen_toene(rgba: &[u8]) -> Vec<u32> {
    let mut ton = [(0u32, [0u32; 3]); 12];
    let mut deckend = 0u32;
    for px in rgba.chunks_exact(4).filter(|p| p[3] >= 128) {
        deckend += 1;
        let f = u32::from_be_bytes([0, px[0], px[1], px[2]]);
        if !farbig(f) { continue; }
        let (r, g, b) = (px[0] as f32, px[1] as f32, px[2] as f32);
        let (mx, d) = (r.max(g).max(b), r.max(g).max(b) - r.min(g).min(b));
        let h = if mx == r { ((g - b) / d).rem_euclid(6.0) } else if mx == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
        // twelve hues, red in the middle of its own
        let t = &mut ton[(h * 2.0).round() as usize % 12];
        t.0 += 1;
        for k in 0..3 { t.1[k] += px[k] as u32; }
    }
    let mut v: Vec<_> = ton.into_iter().filter(|t| t.0 > 0 && t.0 * 5 >= deckend).collect();
    v.sort_by_key(|t| std::cmp::Reverse(t.0));
    v.into_iter().map(|(n, s)| u32::from_be_bytes([0, (s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8])).collect()
}
pub fn hauptfarbe(rgba: &[u8]) -> Option<u32> {
    let mut eimer = [(0f32, 0f32, 0f32, 0f32); 24];
    let mut gesamt = 0f32;
    for px in rgba.chunks_exact(4) {
        if px[3] < 128 { continue; }
        let (r, g, b) = (px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0);
        let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
        let l = (mx + mn) / 2.0;
        let d = mx - mn;
        if d < 0.15 || l < 0.1 || l > 0.93 { continue; }
        let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-3);
        if s < 0.3 { continue; }
        let h = if mx == r { ((g - b) / d).rem_euclid(6.0) } else if mx == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 } / 6.0;
        let i = ((h * 24.0) as usize).min(23);
        let w = s * d;
        eimer[i].0 += r * w; eimer[i].1 += g * w; eimer[i].2 += b * w; eimer[i].3 += w;
        gesamt += w;
    }
    // neighbouring hue buckets count together, so a gradient does not split one colour
    let (i, _) = (0..24).map(|i| (i, eimer[i].3 + 0.5 * (eimer[(i + 23) % 24].3 + eimer[(i + 1) % 24].3))).max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())?;
    let e = eimer[i];
    if e.3 <= 0.0 || e.3 < gesamt * 0.15 || gesamt < (rgba.len() / 4) as f32 * 0.01 { return None; }
    let k = |x: f32| ((x / e.3).clamp(0.0, 1.0) * 255.0).round() as u32;
    Some((k(e.0) << 16) | (k(e.1) << 8) | k(e.2))
}
/// A real colour (red, navy, sky blue …), not white, grey or black.
pub fn farbig(f: u32) -> bool {
    let c = hex(f);
    let (mx, mn) = (c.r.max(c.g).max(c.b), c.r.min(c.g).min(c.b));
    mx - mn >= 0.12 && (mx - mn) / (1.0 - (mx + mn - 1.0).abs()).max(1e-3) >= 0.35
}
/// Same hue with another lightness. shortcut: HSL instead of OKLCH, close enough for flat colours.
pub fn with_light(c: Color, l: f32, sat: f32) -> Color {
    let (r, g, b) = (c.r, c.g, c.b);
    let mx = r.max(g).max(b); let mn = r.min(g).min(b);
    let d = mx - mn;
    let h = if d == 0.0 { 0.0 } else if mx == r { ((g - b) / d).rem_euclid(6.0) } else if mx == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 } / 6.0;
    let s0 = if d == 0.0 { 0.0 } else { d / (1.0 - (mx + mn - 1.0).abs()) };
    let s = s0 * sat;
    let q = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = q * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match (h * 6.0) as i32 { 0 => (q, x, 0.0), 1 => (x, q, 0.0), 2 => (0.0, q, x), 3 => (0.0, x, q), 4 => (x, 0.0, q), _ => (q, 0.0, x) };
    let m = l - q / 2.0;
    Color::new(r1 + m, g1 + m, b1 + m, 1.0)
}

/// Who a drawn figure shows (Ui::figur).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rolle { Vorstand, Berater, Presse, Scout, Stab, Spieler, Person }
impl Rolle {
    /// The role from a sender or name: board, agent, press, scout or coaching staff by key words (German and English).
    pub fn aus_name(name: &str) -> Rolle {
        let n = name.to_lowercase();
        let hat = |w: &[&str]| w.iter().any(|x| n.contains(x));
        if hat(&[crate::id("präsid"), crate::id("vorstand"), crate::id("aufsichtsrat"), crate::id("board"), crate::id("chairman"), crate::id("president"), crate::id("geschäftsführ"), crate::id("sportdirektor"), crate::id("direktor")]) { Rolle::Vorstand }
        else if hat(&[crate::id("berater"), crate::id("agent"), crate::id("agentur"), crate::id("management")]) { Rolle::Berater }
        else if hat(&[crate::id("redaktion"), crate::id("zeitung"), crate::id("presse"), crate::id("journal"), crate::id("reporter"), crate::id("kicker"), crate::id("magazin"), crate::id("press"), crate::id("news"), crate::id("times"), crate::id("gazette"), crate::id("sportbild")]) { Rolle::Presse }
        else if hat(&[crate::id("scout")]) { Rolle::Scout }
        else if hat(&[crate::id("trainer"), crate::id("co-"), crate::id("coach"), crate::id("physio"), crate::id("arzt"), crate::id("doktor"), crate::id("staff"), crate::id("betreuer")]) { Rolle::Stab }
        else { Rolle::Person }
    }
}

/// 0 normal, 1 from 70, 2 from 80, 3 from 90, by the number on screen (69.6 stands there as 70); unknown (NaN) is normal.
pub fn wert_stufe(v: f32) -> usize { let v = v.round(); if v >= 90.0 { 3 } else if v >= 80.0 { 2 } else if v >= 70.0 { 1 } else { 0 } }

pub struct Theme;
impl Theme {
    pub fn set(thema: usize, club: u32, area: u32) { THEMA.with(|t| t.set(thema)); CLUB.with(|c| c.set(club)); AREA.with(|a| a.set(area)); }
    /// Another theme for a part of the page (a dark box on the light theme); returns the one before, to set it back.
    pub fn thema_tauschen(t: usize) -> usize { THEMA.with(|x| x.replace(t)) }
    pub fn oled() -> bool { THEMA.with(|t| t.get()) == 2 }
    pub fn dark() -> bool { THEMA.with(|t| t.get()) != 0 || SEITE.with(|s| s.get().is_some()) }
    pub fn grund() -> Color { seite(0, 0.0, pick(0x0d1310, 0xe9eef5, 0x000000)) }
    /// The menu bar and the head line.
    pub fn leiste() -> Color { pick(0x090d0b, 0xffffff, 0x000000) }
    pub fn grund_tief() -> Color { seite(0, 0.0, pick(0x090d0b, 0xdfe6ef, 0x000000)) }
    pub fn flaeche() -> Color { seite(1, 0.0, pick(0x141c18, 0xffffff, 0x0c0c0c)) }
    pub fn erhoehung() -> Color { seite(1, 0.06, pick(0x1a231e, 0xf0f3f8, 0x161616)) }
    /// Buttons, choice trays and the empty part of bars.
    pub fn knopf() -> Color { seite(1, 0.1, pick(0x1f2a24, 0xdae2ec, 0x1c1c1c)) }
    pub fn ueberlagerung() -> Color { seite(1, 0.14, pick(0x2c3a32, 0xcdd7e3, 0x2b2b2b)) }
    pub fn linie() -> Color { seite(1, 0.12, pick(0x2c3a32, 0xcbd5e1, 0x2b2b2b)) }
    pub fn text() -> Color { pick(0xeef3ef, 0x0d1310, 0xededed) }
    pub fn text2() -> Color { pick(0xa6b2c0, 0x525b6a, 0xa8a8a8) }
    pub fn gedaempft() -> Color { pick(0x909ba9, 0x5a6371, 0x969696) }
    /// The accent, made readable on the current background: at least 3:1 against it (buttons, bars, markings).
    pub fn akzent() -> Color {
        if let Some(s) = seite_stil() { return lesbar(s.akzent, s.farben[1], 4.0); }
        let a = AKZENT.with(|a| a.get());
        lesbar(hex(if a == MARKE_GRUEN && !Theme::dark() { MARKE_GRUEN_HELL } else { a }), if Theme::oled() { Theme::flaeche() } else { Theme::grund() }, if Theme::oled() { 4.5 } else { 3.0 })
    }
    /// The accent as a filled button: the club's own colour (a yellow stays yellow, with dark text on it).
    pub fn haupt() -> Color {
        if seite_stil().is_some() { return Theme::akzent(); }
        let a = AKZENT.with(|a| a.get());
        lesbar(hex(if a == MARKE_GRUEN && !Theme::dark() { MARKE_GRUEN_HELL } else { a }), Theme::flaeche(), if Theme::dark() { 2.0 } else { 1.25 })
    }
    pub fn haupt_hell() -> Color { let (a, g) = (Theme::haupt(), Theme::flaeche()); Color::new(a.r * 0.85 + g.r * 0.15, a.g * 0.85 + g.g * 0.15, a.b * 0.85 + g.b * 0.15, 1.0) }
    /// Frame and ground of a chosen tab or pill: the club's, on a competition page its accent.
    pub fn wahl() -> Color { if seite_stil().is_some() { Theme::akzent() } else if Theme::oled() { lesbar(Theme::verein(), Theme::flaeche(), 3.0) } else { Theme::verein() } }
    pub fn wahl_grund() -> Color { if seite_stil().is_some() { let (a, f) = (Theme::akzent(), Theme::flaeche()); Color::new(a.r * 0.25 + f.r * 0.75, a.g * 0.25 + f.g * 0.75, a.b * 0.25 + f.b * 0.75, 1.0) } else if Theme::dark() { Theme::verein_tief() } else { Theme::verein_weich() } }
    /// The accent under the mouse, a little towards the ground.
    pub fn akzent_hell() -> Color { let (a, g) = (Theme::akzent(), Theme::flaeche()); Color::new(a.r * 0.85 + g.r * 0.15, a.g * 0.85 + g.g * 0.15, a.b * 0.85 + g.b * 0.15, 1.0) }
    /// The colour mark of a card (Fabian 01.12.: one look): only good, warning, problem and a club's colour mean
    /// something; every decorative colour becomes the accent.
    pub fn marke(edge: Color) -> Color {
        let deko = [Theme::gold(), Theme::bereich(), hex(0xa78bfa), hex(0xfb923c), hex(0xdb2777), hex(0x0d9488), hex(0x94a3b8), hex(0x38bdf8)];
        if deko.contains(&edge) { Theme::akzent() } else { edge }
    }
    /// Text on the accent: white or near black, whichever reads better (at least 4.5:1).
    pub fn auf_akzent() -> Color { on(Theme::akzent()) }
    pub fn set_akzent(c: u32) { AKZENT.with(|a| a.set(c)); }
    pub fn gut() -> Color { pick(0x3ecf8e, 0x0b7a4b, 0x3ecf8e) }
    pub fn achtung() -> Color { pick(0xf5b942, 0x855600, 0xf5b942) }
    pub fn problem() -> Color { pick(0xff7489, 0xb3243c, 0xff7489) }
    pub fn gold() -> Color { hex(MARKE_GOLD) }
    /// Gold for text: dark enough to read on the light theme.
    pub fn gold_text() -> Color { pick(MARKE_GOLD, 0x855600, MARKE_GOLD) }
    pub fn kontur() -> Color { Theme::linie() }
    pub fn schatten() -> Color { Color::new(0.0, 0.0, 0.0, if Theme::dark() { 0.35 } else { 0.07 }) }
    /// The club's colour; on a dark ground a navy or black one a little lighter (on white a white one darker), else its
    /// marks and buttons vanish.
    pub fn verein() -> Color { let f = hex(CLUB.with(|c| c.get())); lesbar(f, Theme::leiste(), if Theme::dark() { 2.0 } else { 1.25 }) }
    pub fn verein_auf() -> Color { on(Theme::verein()) }
    pub fn verein_tief() -> Color { with_light(Theme::verein(), 0.2, 0.9) }
    pub fn verein_weich() -> Color { with_light(Theme::verein(), 0.94, 0.5) }
    /// Area colour of the current page (guide §4 Bereichsfarben), for card heads.
    pub fn bereich() -> Color { hex(AREA.with(|a| a.get())) }
    /// A mood on the scale 40-99 (press conference), not a player's value (`wert`): schwach <55, mittel 55-64, gut 65-74, sehr gut 75-84, Elite 85+.
    pub fn skala(v: f32) -> Color {
        if v >= 85.0 { hex(0x2EE6C5) } else if v >= 75.0 { hex(0x4CC76A) } else if v >= 65.0 { hex(0xC9D94A) } else if v >= 55.0 { hex(0xF0A040) } else { hex(0xA6A8B3) }
    }
    /// A player's value up to 99 as shown (Fabian 26.12.2026): normal below 70, blue from 70, green from 80, gold from 90.
    pub fn wert(v: f32) -> Color { Theme::wert_farben()[wert_stufe(v)] }
    /// The four of them: far enough apart for a red-green weakness too, and none is the red of a warning.
    fn wert_farben() -> [Color; 4] { [Theme::text(), pick(0x6cb4ff, 0x1a5fd0, 0x6cb4ff), Theme::gut(), pick(0xffd34d, 0x8f4a00, 0xffd34d)] }
    /// The same for a range: a colour only when both of its ends have it, so it tells no more than the range does.
    pub fn wert_spanne(w: (f32, f32)) -> Color { if wert_stufe(w.0) == wert_stufe(w.1) { Theme::wert(w.0) } else { Theme::text() } }
    /// Colour of a position's part of the team; takes the code ("CB") or the label shown on screen ("IV").
    pub fn teil(pos: &str) -> Color {
        let code = crate::pesdb::POS.into_iter().find(|p| crate::world::pos_de(p) == pos).unwrap_or(pos);
        match crate::world::part_of(code) {
            0 => hex(0xa78bfa),
            1 => hex(0x3b82f6),
            2 => hex(0x14b8a6),
            _ => hex(0xf43f5e),
        }
    }
    /// Match grades (guide §7 Spielbericht): green from 7.0, yellow 6.0-6.9, red below.
    pub fn note(r: f32) -> Color {
        if r >= 7.0 { Theme::gut() } else if r >= 6.0 { Theme::achtung() } else { Theme::problem() }
    }
}

pub struct Ui {
    /// Headings: Barlow Condensed Bold.
    pub head: Font,
    /// Names on a stage: Barlow Condensed ExtraBold Italic.
    pub kursiv: Font,
    pub body: Font,
    pub semi: Font,
    /// The fonts besides Barlow by file name (Ui::schriftdatei).
    pub schriften: std::cell::RefCell<std::collections::HashMap<&'static str, Option<std::rc::Rc<(Font, crate::schriften::Schrift)>>>>,
    pub mouse: Vec2,
    pub clicked: bool,
    pub released_consumed: bool,
    pub wheel: f32,
    pub time: f32,
    pub typed: Vec<char>,
    pub key_back: bool,
    pub key_enter: bool,
    pub sfx: Vec<(String, Option<macroquad::audio::Sound>)>,
    pub sound_queue: Vec<&'static str>,
    pub hover_any: bool,
    /// Everything clickable drawn in this frame; the arrow keys move the frame (`fokus`) from one to the next.
    pub fokus_orte: Vec<Rect>,
    pub fokus: Option<Rect>,
    /// Where the frame was last, where the real mouse was last, a text field took keys last frame, Enter clicked in this frame.
    pub fokus_pos: Vec2,
    pub maus_roh: Vec2,
    pub tasten_probe: usize,
    pub tippt: std::cell::Cell<bool>,
    pub tasten_klick: bool,
    /// The controller (controller.rs).
    pub pad: crate::controller::Pad,
    /// Full text of a cut text under the mouse (text_passend, buttons); drawn last in the frame.
    pub tooltip: std::cell::RefCell<Option<String>>,
    /// This frame's cut texts and what they said in full: hovering a cut text shows it whole.
    pub gekuerzt: std::cell::RefCell<std::collections::HashMap<String, String>>,
    /// How the value in a player type comes about, under the mouse (pages::rechnung_zeichnen): drawn last in the frame, as a block.
    pub rechnung: std::cell::RefCell<Option<Rechnung>>,
    /// The frames of the cards and tiles drawn in this frame: every text is checked against the innermost one it starts in.
    pub rahmen: std::cell::RefCell<Vec<Rect>>,
    /// Where player photos were drawn this frame (player id, centre, radius): a right click takes the nearest (Punkt 6).
    pub foto_orte: std::cell::RefCell<Vec<(u32, Vec2, f32)>>,
    /// Crests drawn this frame (club id, centre, radius): a right click on a club row finds its club.
    pub wappen_orte: std::cell::RefCell<Vec<(u32, Vec2, f32)>>,
    /// scripted click for --self-test
    pub inject_click: Option<Vec2>,
    /// Volume of the sounds 0…1 (Einstellungen → Klang: aus, leise, normal; default leise).
    pub lautstaerke: f32,
    pub crests: std::cell::RefCell<std::collections::HashMap<u32, Option<Texture2D>>>,
    /// Main colour of a club crest (accent from the own crest), worked out once per club.
    pub wappen_farben: std::cell::RefCell<std::collections::HashMap<u32, Option<u32>>>,
    /// Crest and logo files of the current world (fl27::bilder_index) and the world folder it was built for.
    pub bilder: crate::fl27::Bilder,
    pub bilder_fuer: (Option<std::path::PathBuf>, Option<std::path::PathBuf>),
    pub logos: std::cell::RefCell<std::collections::HashMap<u16, Option<(Texture2D, bool)>>>,
    /// Player photos with what they show (see foto_inhalt).
    pub fotos: std::cell::RefCell<std::collections::HashMap<u32, Option<Foto>>>,
    /// Photos of the person's own folder (fotoordner.rs).
    pub ordner_fotos: crate::fotoordner::Fotos,
    /// Coach photos by coach id, and which coach a text names (by text), both kept per world.
    pub trainer_fotos: std::cell::RefCell<std::collections::HashMap<u32, Option<Foto>>>,
    pub trainer_treffer: std::cell::RefCell<std::collections::HashMap<String, Option<u32>>>,
    pub stadien: std::cell::RefCell<std::collections::HashMap<u32, Option<Texture2D>>>,
    /// Kit textures of the kitserver (trikots.rs), over the shirt colour, by file.
    pub trikots: std::cell::RefCell<std::collections::HashMap<std::path::PathBuf, Option<Texture2D>>>,
    /// Photos loaded per frame at most (long lists load their visible rows over a few frames, without stutter).
    pub foto_budget: std::cell::Cell<u8>,
    /// Pictures from free web sources (netzbilder.rs) with their credit line, and where credits go this frame.
    pub netz: std::cell::RefCell<std::collections::HashMap<(crate::netzbilder::Art, String), Option<(Texture2D, String)>>>,
    pub nachweise: std::cell::RefCell<Vec<(Rect, String)>>,
}

/// Window-size check (tools/fenstertest.py, CALCIOM_PRUEF=<report.json>): texts drawn beyond the window, texts cut to „…“,
/// every text and clickable place (a page before and after a redesign), and how far right and down anything was drawn (a
/// big empty band shows as a gap).
#[derive(Default)]
pub struct Pruefung { pub ueberlauf: std::collections::BTreeSet<String>, pub gekuerzt: std::collections::BTreeSet<String>, pub kartenrand: std::collections::BTreeSet<String>, pub texte: std::collections::BTreeSet<String>, pub klicks: std::collections::BTreeSet<(i32, i32, i32, i32)>, pub rechts: f32, pub unten: f32 }
pub static PRUEFUNG: std::sync::Mutex<Option<Pruefung>> = std::sync::Mutex::new(None);
static PRUEFUNG_AN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn pruefung_an() -> bool { PRUEFUNG_AN.load(std::sync::atomic::Ordering::Relaxed) }
pub fn pruefung_starten() { *PRUEFUNG.lock().unwrap() = Some(Pruefung::default()); PRUEFUNG_AN.store(true, std::sync::atomic::Ordering::Relaxed); }
fn pruefung_text(s: &str, x: f32, y: f32, w: f32) {
    if s.trim().is_empty() { return; }
    if let Some(p) = PRUEFUNG.lock().unwrap().as_mut() {
        if x + w > breite() + 2.0 || x < -2.0 || y > hoehe() + 2.0 { p.ueberlauf.insert(format!("{s} @ {x:.0},{y:.0} (bis {:.0})", x + w)); }
        p.texte.insert(s.to_string());
        p.rechts = p.rechts.max(x + w);
        p.unten = p.unten.max(y);
    }
}
/// The report as JSON: overflow, cut texts, the right and bottom edge reached, the layout size.
pub fn pruefung_bericht() -> String {
    let g = PRUEFUNG.lock().unwrap();
    let Some(p) = g.as_ref() else { return "{}".into() };
    serde_json::json!({ "ueberlauf": p.ueberlauf, "gekuerzt": p.gekuerzt, "kartenrand": p.kartenrand, "texte": p.texte, "klicks": p.klicks.len(), "rechts": p.rechts, "unten": p.unten, "breite": breite(), "hoehe": hoehe() }).to_string()
}
/// Reference width of the layout; very wide windows (21:9) get more width instead of side bars (breite()).
pub const W_BASIS: f32 = 1400.0;
static BREITE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x44AF_0000); // 1400.0
/// Width of the layout in its units: 1400, or more when the window is wider than the height allows (2560×1080 → about 1800).
pub fn breite() -> f32 { f32::from_bits(BREITE.load(std::sync::atomic::Ordering::Relaxed)) }
static HOEHE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x4461_0000); // 900.0
/// Height of the layout: the width (1400) is the reference, the height follows the window, at least 760.
/// Seconds since start (for cards that stay a while).
pub fn jetzt() -> f64 { static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new(); T0.get_or_init(std::time::Instant::now).elapsed().as_secs_f64() }
/// Ease-out with a small overshoot (0 → 1, briefly past 1): cards that land with a little spring.
pub fn federn(t: f32) -> f32 { let t = t.clamp(0.0, 1.0) - 1.0; 1.0 + 2.7 * t * t * t + 1.7 * t * t }
/// Ease-out cubic (0 → 1): fast start, soft stop.
pub fn sanft(t: f32) -> f32 { 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3) }
// The stepper button the mouse holds: its place, since when, the steps it has repeated.
thread_local! { static HALTEN: std::cell::Cell<Option<(Rect, f64, i32)>> = const { std::cell::Cell::new(None) }; }
// The slider the mouse took hold of: a press that began elsewhere (on a list over it that closed) does not move it.
thread_local! { static GRIFF: std::cell::Cell<Option<Rect>> = const { std::cell::Cell::new(None) }; }
/// Repeated steps after `t` seconds of holding: none for 0.4 s, then 8 a second, rising to 28 a second within 2 s.
/// Counted from the time held, so the frame rate does not matter.
fn schritte_gehalten(t: f64) -> i32 {
    let u = t - 0.4;
    if u < 0.0 { return 0; }
    let hoch = u.min(2.0);
    1 + (8.0 * hoch + 5.0 * hoch * hoch + 28.0 * (u - hoch)) as i32
}
#[test]
fn gehalten_laeuft_nach_zeit() {
    assert_eq!((schritte_gehalten(0.0), schritte_gehalten(0.39), schritte_gehalten(0.41)), (0, 0, 1));
    let je_s = |a: f64| schritte_gehalten(a + 1.0) - schritte_gehalten(a);
    assert!(je_s(0.4) < je_s(1.4) && je_s(1.4) < je_s(2.4) && (je_s(2.4) - je_s(9.0)).abs() <= 1);
    // 30 and 144 frames a second add up to the same steps
    let summe = |fps: i32| (1..=3 * fps).fold((0, 0), |(s, war), f| { let n = schritte_gehalten(f as f64 / fps as f64); (s + n - war, n) }).0;
    assert_eq!(summe(30), summe(144));
}
static FUSS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn fuss() -> f32 { f32::from_bits(FUSS.load(std::sync::atomic::Ordering::Relaxed)) }
pub fn hoehe() -> f32 { f32::from_bits(HOEHE.load(std::sync::atomic::Ordering::Relaxed)) }
/// The UI scale chosen in the settings (0.75 … 1.5, Fabian 23.11.: on 3440×1440 everything looked like a touch screen).
static SKALA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3F80_0000); // 1.0
pub fn ui_skala() -> f32 { f32::from_bits(SKALA.load(std::sync::atomic::Ordering::Relaxed)) }
pub fn ui_skala_setzen(s: f32) { SKALA.store(s.clamp(0.75, 1.5).to_bits(), std::sync::atomic::Ordering::Relaxed); }
/// The text size of the settings (jibibi 03.12.: text too small, on a Steam Deck the interface size stops at the
/// window width): only the letters grow, the layout stays; too long texts are cut with … (and shown whole on hover).
static TEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3F80_0000); // 1.0
pub fn text_groesse() -> f32 { f32::from_bits(TEXT.load(std::sync::atomic::Ordering::Relaxed)) }
pub fn text_groesse_setzen(s: f32) { TEXT.store(s.clamp(1.0, 1.3).to_bits(), std::sync::atomic::Ordering::Relaxed); }
/// How far player and coach photos are zoomed in (Joacoo 21.12.: minifaces looked small in their frames): 1.0 shows
/// the whole picture as before, more cuts away the empty space and the shoulders. Settings › Display, fotozoom.txt.
pub const FOTOZOOM_NORMAL: f32 = 1.2;
static FOTOZOOM: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3F99_999A); // 1.2
pub fn foto_zoom() -> f32 { f32::from_bits(FOTOZOOM.load(std::sync::atomic::Ordering::Relaxed)) }
pub fn foto_zoom_setzen(z: f32) { FOTOZOOM.store(z.clamp(1.0, 1.6).to_bits(), std::sync::atomic::Ordering::Relaxed); }
/// Widest the layout gets; a wider window keeps the content in the middle (no stretching over 21:9).
pub const W_MAX: f32 = 1920.0;
/// Once per frame, from the window size in pixels: a pixel size of one unit from the window height and the chosen
/// scale (1000 units high at 100 %), never narrower than 1400 or lower than 760 units, at most W_MAX wide and centred.
/// `fuss`: room below the layout for the bar with the controller's buttons.
pub fn hoehe_setzen(sw: f32, sh: f32, fuss: f32) {
    if sw > 0.0 && sh > 0.0 {
        let mut ppu = sh / 1000.0 * ui_skala();
        ppu = ppu.min(sw / W_BASIS).min(sh / (760.0 + fuss));
        let h = sh / ppu - fuss;
        FUSS.store(fuss.to_bits(), std::sync::atomic::Ordering::Relaxed);
        HOEHE.store(h.to_bits(), std::sync::atomic::Ordering::Relaxed);
        BREITE.store((sw / ppu).clamp(W_BASIS, W_MAX).to_bits(), std::sync::atomic::Ordering::Relaxed);
    }
}

impl Ui {
    /// What is drawn from here on lies behind a window: no click, wheel, key, controller button or hover reaches it, until
    /// `eingabe_freigeben` gives the input back. Can be nested.
    pub fn eingabe_sperren(&mut self) -> Eingabe {
        use std::mem::take;
        Eingabe { maus: std::mem::replace(&mut self.mouse, vec2(-1e4, -1e4)), clicked: take(&mut self.clicked), wheel: take(&mut self.wheel), typed: take(&mut self.typed), key_back: take(&mut self.key_back), key_enter: take(&mut self.key_enter), tasten_klick: take(&mut self.tasten_klick), vorher: sperre_setzen(true) }
    }
    pub fn eingabe_freigeben(&mut self, e: Eingabe) {
        (self.mouse, self.clicked, self.wheel, self.typed, self.key_back, self.key_enter, self.tasten_klick) = (e.maus, e.clicked, e.wheel, e.typed, e.key_back, e.key_enter, e.tasten_klick);
        sperre_setzen(e.vorher);
    }
    pub fn begin(&mut self) {
        sperre_setzen(false);
        crate::controller::neu();
        self.foto_budget.set(6);
        self.ordner_fotos.abholen();
        clip_setzen(None);
        let _ = seite_setzen(None);
        self.rahmen.borrow_mut().clear();
        self.foto_orte.borrow_mut().clear();
        self.wappen_orte.borrow_mut().clear();
        self.nachweise.borrow_mut().clear();
        self.mouse = Vec2::from(mouse_position()) * view_scale() - vec2(versatz(), 0.0);
        // preview aid for screenshots: CALCIOM_MAUS=<x>,<y> holds the mouse there (to show a tooltip)
        if let Some(m) = std::env::var("CALCIOM_MAUS").ok().and_then(|t| t.split_once(',').and_then(|(x, y)| Some(vec2(x.trim().parse().ok()?, y.trim().parse().ok()?)))) { self.mouse = m; }
        self.clicked = is_mouse_button_pressed(MouseButton::Left);
        if let Some(p) = self.inject_click.take() {
            self.mouse = p;
            self.clicked = true;
        }
        self.wheel = mouse_wheel().1;
        let tippt = self.tippt.get();
        let (orte, benutzt) = self.fokus_tasten();
        self.time = get_time() as f32;
        self.typed.clear();
        while let Some(c) = get_char_pressed() {
            if !c.is_control() { self.typed.push(c); }
        }
        self.key_back = is_key_pressed(KeyCode::Backspace);
        self.key_enter = is_key_pressed(KeyCode::Enter);
        self.pad_schritt(&orte, benutzt, tippt);
        // held by the mouse, or by A on the controller
        if !is_mouse_button_down(MouseButton::Left) && self.pad.e.gehalten & crate::controller::A == 0 { HALTEN.with(|h| h.set(None)); }
        if !is_mouse_button_down(MouseButton::Left) { GRIFF.with(|g| g.set(None)); }
        // preview aid for screenshots: CALCIOM_FOLGE=<x>,<y>;<text>;… clicks there or types the text, one step
        // every 3 frames once the window has its size; real keys are left out
        if let Ok(f) = std::env::var("CALCIOM_FOLGE") {
            thread_local! { static N: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
            let n = N.with(|n| n.replace(n.get() + 1));
            self.typed.clear();
            if let Some(x) = f.split(';').nth((n / 3).wrapping_sub(20)).filter(|_| n % 3 == 0) {
                match x.split_once(',').and_then(|(x, y)| Some(vec2(x.trim().parse().ok()?, y.trim().parse().ok()?))) { Some(p) => { self.mouse = p; self.clicked = true; } None => self.typed.extend(x.chars()) }
            }
        }
        self.hover_any = false;
        *self.tooltip.borrow_mut() = None;
        self.gekuerzt.borrow_mut().clear();
        *self.rechnung.borrow_mut() = None;
    }

    /// The selection frame: arrow keys move it to the next clickable place in that direction, Enter clicks there, Esc or the
    /// mouse takes it away. While it is on, the mouse counts as standing in it, so hover windows open as with the mouse.
    /// Returns the last picture's places and whether mouse or arrow keys were used, for the controller (controller.rs).
    /// shortcut: with the keys a list scrolls by Page Up / Page Down, only the controller scrolls past its edge.
    fn fokus_tasten(&mut self) -> (Vec<Rect>, bool) {
        let orte = std::mem::take(&mut self.fokus_orte);
        let orte = self.fokus_plaetze(orte);
        let roh = Vec2::from(mouse_position());
        self.tasten_klick = false;
        let mut benutzt = self.clicked || roh != self.maus_roh;
        if benutzt { self.fokus = None; if self.clicked { self.fokus_pos = self.mouse; } }
        self.maus_roh = roh;
        if self.tippt.replace(false) { return (orte, benutzt); }
        // preview aid for screenshots: CALCIOM_TASTEN=<o u l r e …> presses up, down, left, right, Enter, one per frame
        let probe = if orte.is_empty() { None } else { self.tasten_probe += 1; std::env::var("CALCIOM_TASTEN").ok().and_then(|s| s.chars().nth(self.tasten_probe - 1)) }; // roh
        let mut wege: Vec<Vec2> = [(KeyCode::Up, vec2(0.0, -1.0)), (KeyCode::Down, vec2(0.0, 1.0)), (KeyCode::Left, vec2(-1.0, 0.0)), (KeyCode::Right, vec2(1.0, 0.0))].into_iter().filter(|x| is_key_pressed(x.0)).map(|x| x.1).collect();
        wege.extend(match probe { Some('o') => Some(vec2(0.0, -1.0)), Some('u') => Some(vec2(0.0, 1.0)), Some('l') => Some(vec2(-1.0, 0.0)), Some('r') => Some(vec2(1.0, 0.0)), _ => None });
        benutzt |= !wege.is_empty();
        for d in wege {
            let von = self.fokus.unwrap_or(Rect::new(self.fokus_pos.x, self.fokus_pos.y, 1.0, 1.0));
            if let Some(n) = fokus_naechster(&orte, von, d) { self.fokus = Some(n); self.fokus_pos = n.center(); }
        }
        if is_key_pressed(KeyCode::Escape) { self.fokus = None; }
        // the place went away (another page): start again from there
        if self.fokus.is_some_and(|f| !orte.is_empty() && !orte.iter().any(|o| o.contains(f.center()))) { self.fokus = None; }
        if let Some(f) = self.fokus {
            self.mouse = f.center();
            if is_key_pressed(KeyCode::Enter) || probe == Some('e') { self.clicked = true; self.tasten_klick = true; }
            if is_key_pressed(KeyCode::PageDown) { self.wheel = -1.0; } else if is_key_pressed(KeyCode::PageUp) { self.wheel = 1.0; }
        }
        (orte, benutzt)
    }
    /// The selection frame, last in the frame: white (dark on the light theme) with the club's colour round it.
    pub fn fokus_zeichnen(&self) {
        crate::controller::zeichnen(self);
        let Some(f) = self.fokus.filter(|_| self.pad.tastatur.is_none()) else { return };
        rrect_rand(f.x - 6.0, f.y - 6.0, f.w + 12.0, f.h + 12.0, 10.0, 3.0, Theme::verein());
        rrect_rand(f.x - 3.0, f.y - 3.0, f.w + 6.0, f.h + 6.0, 8.0, 3.0, Theme::text());
    }

    pub fn play(&mut self, name: &'static str) {
        self.sound_queue.push(name);
    }

    pub fn flush_sounds(&mut self) {
        for name in self.sound_queue.drain(..) {
            if let Some((_, Some(s))) = self.sfx.iter().find(|(n, _)| n == name) {
                if self.lautstaerke > 0.0 { macroquad::audio::play_sound(s, macroquad::audio::PlaySoundParams { looped: false, volume: self.lautstaerke }); }
            }
        }
    }

    /// The mouse's side button pressed this frame: Some(false) back, Some(true) forward; none while typing or with an open list.
    pub fn seitentaste(&self, liste_offen: bool) -> Option<bool> {
        seitentaste_aus(is_mouse_button_pressed(MouseButton::Back), is_mouse_button_pressed(MouseButton::Forward), self.tippt.get() || liste_offen)
    }
    pub fn hover(&mut self, r: Rect) -> bool {
        let h = r.contains(self.mouse) && im_clip(self.mouse);
        if h { self.hover_any = true; }
        h
    }
    pub fn hit(&mut self, r: Rect) -> bool {
        if im_clip(r.center()) { self.fokus_orte.push(r); }
        if pruefung_an() { if let Some(p) = PRUEFUNG.lock().unwrap().as_mut() { p.klicks.insert((r.x as i32, r.y as i32, r.w as i32, r.h as i32)); } }
        if self.clicked && r.contains(self.mouse) && im_clip(self.mouse) {
            self.clicked = false;
            true
        } else {
            false
        }
    }

    // drawn as given: fixed texts come translated from crate::inhalt::t / tf!, names never go through a translation
    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        self.voll_zeigen(s, x, y, size, |t, g| self.mess_body(t, g));
        let s = &*zeichen(s);
        let (s, g) = self.im_rahmen(s, x, y, size * text_groesse(), &|t, g| self.mess_body(t, g));
        self.setzen(&s, x, y, g, c, crate::schriften::TEXT);
    }
    pub fn text_semi(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        self.voll_zeigen(s, x, y, size, |t, g| self.mess_semi(t, g));
        let s = &*zeichen(s);
        let (s, g) = self.im_rahmen(s, x, y, size * text_groesse(), &|t, g| self.mess_semi(t, g));
        self.setzen(&s, x, y, g, c, crate::schriften::HALB);
    }
    pub fn title(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        self.voll_zeigen(s, x, y, size, |t, g| self.mess_head(t, g));
        let s = &*zeichen(s);
        let (s, g) = self.im_rahmen(s, x, y, size * text_groesse(), &|t, g| self.mess_head(t, g));
        self.setzen(&s, x, y, g, c, crate::schriften::KOPF);
    }
    /// A font file read when first needed; None: it could not be read (one line in the log).
    fn schriftdatei(&self, name: &'static str) -> Option<std::rc::Rc<(Font, crate::schriften::Schrift)>> {
        self.schriften.borrow_mut().entry(name).or_insert_with(|| {
            let f = crate::schriften::lesen(name, &crate::schriften::ordner()).and_then(|s| Ok((load_ttf_font_from_bytes(&s.bytes).map_err(|e| e.to_string())?, s)));
            f.map_err(|e| crate::fl27::log(&format!("Schrift {name}: {e}, stattdessen Barlow"))).ok().map(std::rc::Rc::new) // roh
        }).clone()
    }
    /// The font for this text in this cut (schriften.rs): the first that has every character of it; None: Barlow.
    fn schrift_fuer(&self, s: &str, schnitt: usize) -> Option<(&'static str, std::rc::Rc<(Font, crate::schriften::Schrift)>)> {
        crate::schriften::wahl(schnitt).into_iter().flatten().find_map(|n| self.schriftdatei(n).filter(|f| f.1.hat(s)).map(|f| (n, f)))
    }
    /// Whether this text is drawn in the competition's font.
    pub fn eigene_schrift(&self, s: &str) -> bool { crate::schriften::jetzt().and_then(|n| self.schriftdatei(n)).is_some_and(|f| f.1.hat(&zeichen(s))) }
    fn barlow(&self, schnitt: usize) -> &Font { [&self.head, &self.kursiv, &self.body, &self.semi][schnitt] }
    /// Draws a text; `mess` chooses its font the same way.
    fn setzen(&self, s: &str, x: f32, y: f32, size: f32, c: Color, schnitt: usize) {
        let f = self.schrift_fuer(s, schnitt);
        let (font, g) = f.as_ref().map_or((self.barlow(schnitt), size), |(_, f)| (&f.0, size * f.1.groesse));
        let (fs, sc) = scharf(g); let (x, y) = pixelgenau(x, y);
        draw_text_ex(s, x, y, TextParams { font: Some(font), font_size: fs, font_scale: sc, color: c, ..Default::default() });
    }
    fn mess(&self, s: &str, size: f32, schnitt: usize) -> f32 {
        let s = &*zeichen(s);
        let Some((_, f)) = self.schrift_fuer(s, schnitt) else { let (fs, sc) = scharf(size); return measure_text(s, Some(self.barlow(schnitt)), fs, sc).width };
        let (fs, sc) = scharf(size * f.1.groesse);
        // drawing moves letter pairs by whole pixels of the window, whatever the scale
        let dpi = screen_dpi_scale();
        measure_text(s, Some(&f.0), fs, sc).width + f.1.kerning(s, (fs as f32 * dpi).ceil()) / dpi
    }
    /// `fit` for a text drawn with `title` on a competition's page.
    pub fn fit_title(&self, s: &str, size: f32, maxw: f32) -> String { self.fit_mit(s, maxw, |t| if self.eigene_schrift(t) { self.measure_title(t, size) } else { self.measure(t, size) }) }
    /// A club's name in a list, cut to `maxw`: in the competition's font, else as always (`semi`: the stronger Barlow).
    /// `anker`: `x` is its left edge (0.0), its middle (0.5) or its right edge (1.0).
    pub fn verein(&self, s: &str, x: f32, y: f32, size: f32, maxw: f32, c: Color, semi: bool, anker: f32) {
        let t = self.fit_title(s, size, maxw);
        if self.eigene_schrift(&t) { self.title(&t, x - self.measure_title(&t, size) * anker, y, size, c); }
        else if semi { self.text_semi(&t, x - self.measure_semi(&t, size) * anker, y, size, c); }
        else { self.text(&t, x - self.measure(&t, size) * anker, y, size, c); }
    }
    /// A name on a stage (Barlow Condensed ExtraBold Italic).
    pub fn kursiv(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        let s = &*zeichen(s);
        let (s, g) = self.im_rahmen(s, x, y, size * text_groesse(), &|t, g| self.mess_kursiv(t, g));
        self.setzen(&s, x, y, g, c, crate::schriften::KURSIV);
    }
    /// Giant stage words: macroquad flattens letters for 40 px, so their curves show corners when drawn this large.
    pub fn kursiv_riesig(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        static SCHRIFT: std::sync::OnceLock<fontdue::Font> = std::sync::OnceLock::new();
        thread_local! { static ZEICHEN: std::cell::RefCell<std::collections::HashMap<(Option<&'static str>, char, u32), (fontdue::Metrics, Option<Texture2D>)>> = Default::default(); }
        let f = SCHRIFT.get_or_init(|| fontdue::Font::from_bytes(&include_bytes!("../assets/fonts/BarlowCondensed-ExtraBoldItalic.ttf")[..], fontdue::FontSettings { scale: 400.0, ..Default::default() }).unwrap());
        let s = &*zeichen(s);
        let eigene = self.schrift_fuer(s, crate::schriften::KURSIV);
        let (f, name, faktor) = eigene.as_ref().map_or((f, None, 1.0), |(n, e)| (e.1.gross(), Some(*n), e.1.groesse));
        let (fs, sc) = scharf(size * text_groesse() * faktor);
        let (mut x, y) = pixelgenau(x, y);
        ZEICHEN.with_borrow_mut(|z| for ch in s.chars() {
            let (m, bild) = z.entry((name, ch, fs as u32)).or_insert_with(|| {
                let (m, deckung) = f.rasterize(ch, fs as f32);
                let px: Vec<u8> = deckung.iter().flat_map(|&a| [255, 255, 255, a]).collect();
                (m, (m.width > 0).then(|| Texture2D::from_rgba8(m.width as u16, m.height as u16, &px)))
            });
            if let Some(b) = bild { draw_texture_ex(b, x + m.xmin as f32 * sc, y - (m.height as f32 + m.ymin as f32) * sc, c, DrawTextureParams { dest_size: Some(vec2(m.width as f32 * sc, m.height as f32 * sc)), ..Default::default() }); }
            x += m.advance_width * sc;
        });
    }
    pub fn measure_kursiv(&self, s: &str, size: f32) -> f32 { self.mess_kursiv(s, size * text_groesse()) }
    fn mess_kursiv(&self, s: &str, size: f32) -> f32 { self.mess(s, size, crate::schriften::KURSIV) }
    pub fn title_center(&self, s: &str, cx: f32, y: f32, size: f32, c: Color) { self.title(s, cx - self.measure_title(s, size) / 2.0, y, size, c); }
    pub fn title_right(&self, s: &str, right: f32, y: f32, size: f32, c: Color) { self.title(s, right - self.measure_title(s, size), y, size, c); }
    pub fn measure_title(&self, s: &str, size: f32) -> f32 { self.mess_head(s, size * text_groesse()) }
    fn mess_head(&self, s: &str, size: f32) -> f32 { self.mess(s, size, crate::schriften::KOPF) }
    pub fn measure(&self, s: &str, size: f32) -> f32 { self.mess_body(s, size * text_groesse()) }
    fn mess_body(&self, s: &str, size: f32) -> f32 { self.mess(s, size, crate::schriften::TEXT) }
    pub fn measure_semi(&self, s: &str, size: f32) -> f32 { self.mess_semi(s, size * text_groesse()) }
    fn mess_semi(&self, s: &str, size: f32) -> f32 { self.mess(s, size, crate::schriften::HALB) }
    pub fn text_right(&self, s: &str, right: f32, y: f32, size: f32, c: Color) {
        let w = self.measure(s, size);
        self.text(s, right - w, y, size, c);
    }
    pub fn text_center(&self, s: &str, cx: f32, y: f32, size: f32, c: Color) {
        let w = self.measure_semi(s, size);
        self.text_semi(s, cx - w / 2.0, y, size, c);
    }
    /// Text in a width: over up to `zeilen` lines, only then cut with „…“; hovering a cut text shows it whole. The size stays
    /// as asked (Fabian 29.12.: lists and tabs keep one size, rather cut). Returns the number of lines drawn.
    pub fn text_passend(&self, s: &str, x: f32, y: f32, size: f32, maxw: f32, zeilen: usize, c: Color) -> usize {
        let (t, g, ganz) = self.einzeilig(s, size, maxw);
        if ganz || zeilen <= 1 {
            self.text(&t, x, y, g, c);
            if !ganz && self.info(Rect::new(x, y - g, maxw, g + 4.0)) { *self.tooltip.borrow_mut() = Some(s.to_string()); }
            return 1;
        }
        let lines = self.wrap(s, g, maxw);
        let n = lines.len().min(zeilen);
        let mut gekuerzt = lines.len() > n;
        for (k, l) in lines.iter().take(n).enumerate() {
            let zu_lang = self.measure(l, g) > maxw || (k == n - 1 && lines.len() > n);
            gekuerzt |= zu_lang;
            let l = if zu_lang { self.fit(&format!("{l} …"), g, maxw) } else { l.clone() };
            self.text(&l, x, y + k as f32 * g * 1.2, g, c);
        }
        if gekuerzt && self.info(Rect::new(x, y - g, maxw, n as f32 * g * 1.2 + 4.0)) { *self.tooltip.borrow_mut() = Some(s.to_string()); }
        n
    }
    /// One line in a width: the text (cut with „…“ if need be), its size (always the one asked) and whether it is whole.
    pub fn einzeilig(&self, s: &str, size: f32, maxw: f32) -> (String, f32, bool) {
        if self.measure_semi(s, size) <= maxw { (s.to_string(), size, true) } else { (self.fit(s, size, maxw), size, false) }
    }
    /// One line as `einzeilig`; what does not fit stands in two smaller lines and is cut only when those are too short too.
    pub fn zweizeilig(&self, s: &str, size: f32, maxw: f32) -> (Vec<String>, f32, bool) {
        // a button may shrink a little before it takes two lines
        let mut g = size;
        while g > size * 0.8 && self.measure_semi(s, g) > maxw { g -= 1.0; }
        if self.measure_semi(s, g) <= maxw { return (vec![s.to_string()], g, true); }
        let t = self.fit(s, g, maxw);
        for g in [13.0, 12.0, 11.0, 10.0] {
            let z = self.wrap(s, g, maxw);
            if z.len() <= 2 && z.iter().all(|l| self.measure_semi(l, g) <= maxw) { return (z, g, true); }
        }
        (vec![t], g, false)
    }
    /// Cut a string to fit a width (adds an ellipsis).
    pub fn fit(&self, s: &str, size: f32, maxw: f32) -> String { self.fit_mit(s, maxw, |t| self.measure(t, size)) }
    fn fit_mit(&self, s: &str, maxw: f32, breite: impl Fn(&str) -> f32) -> String {
        if breite(s) <= maxw { return s.to_string(); }
        // the longest beginning that fits, by halving (a long text measured letter by letter cost the inbox 40 ms a frame)
        let enden: Vec<usize> = s.char_indices().map(|x| x.0).skip(1).collect();
        let n = enden.partition_point(|&e| breite(&format!("{}…", &s[..e])) <= maxw);
        let out = s[..if n == 0 { 0 } else { enden[n - 1] }].to_string();
        if pruefung_an() { if let Some(p) = PRUEFUNG.lock().unwrap().as_mut() { p.gekuerzt.insert(s.to_string()); } }
        let out = out + "…";
        self.gekuerzt.borrow_mut().insert(out.clone(), s.to_string());
        out
    }
    /// The full text as a tooltip when the mouse is on a text that `fit` cut.
    fn voll_zeigen(&self, s: &str, x: f32, y: f32, size: f32, breite: impl Fn(&str, f32) -> f32) {
        if self.pad.an && self.gekuerzt.borrow().contains_key(s) { self.info(Rect::new(x, y - size, breite(s, size * text_groesse()), size + 4.0)); }
        if !s.ends_with('…') || self.mouse.y < y - size || self.mouse.y > y + 4.0 || self.mouse.x < x || !im_clip(self.mouse) { return; }
        if self.mouse.x > x + breite(s, size * text_groesse()) { return; }
        if let Some(voll) = self.gekuerzt.borrow().get(s) { *self.tooltip.borrow_mut() = Some(voll.clone()); }
    }
    /// Word-wrap into lines.
    pub fn wrap(&self, s: &str, size: f32, maxw: f32) -> Vec<String> {
        // a line break in the text starts a new line
        if s.contains('\n') { return s.split('\n').flat_map(|z| self.wrap(z, size, maxw)).collect(); }
        let mut lines = vec![];
        let mut cur = String::new();
        for word in s.split_whitespace() {
            let t = if cur.is_empty() { word.to_string() } else { crate::tf!("ui.farm.text", cur, word) };
            if self.measure(&t, size) > maxw && !cur.is_empty() {
                lines.push(cur);
                cur = word.to_string();
            } else {
                cur = t;
            }
        }
        if !cur.is_empty() { lines.push(cur); }
        lines
    }
    pub fn paragraph(&self, s: &str, x: f32, y: f32, size: f32, maxw: f32, c: Color) -> f32 {
        let mut yy = y;
        for l in self.wrap(s, size, maxw) {
            self.text(&l, x, yy, size, c);
            yy += size * 1.3;
        }
        yy
    }

    /// Karte (guide §6): round corners, 1 px line, soft shadow.
    /// A tile drawn without `card` (blocks of a message, chips): its texts are kept inside it like a card's.
    pub fn rahmen(&self, r: Rect) { self.rahmen.borrow_mut().push(r); }
    /// Before drawing a picture between two frames: the last frame's frames and clip no longer hold its texts.
    pub fn bild_beginnen(&self) { self.rahmen.borrow_mut().clear(); clip_setzen(None); }
    /// text_passend for every text (Nachbesserung 22.11.): a text that would run over the right edge of its card or tile
    /// is cut with „…“ at the size asked (Fabian 29.12.); hovering it shows it whole. Returns the text and size to draw.
    pub fn im_rahmen(&self, s: &str, x: f32, y: f32, size: f32, mess: &dyn Fn(&str, f32) -> f32) -> (String, f32) {
        let r = self.rahmen.borrow().iter().copied().filter(|r| r.contains(vec2(x + 1.0, y - size * 0.4))).min_by(|a, b| (a.w * a.h).partial_cmp(&(b.w * b.h)).unwrap());
        let w = mess(s, size);
        if pruefung_an() { pruefung_text(s, x, y, w); }
        let Some(r) = r else { return (s.to_string(), size) };
        let rand = r.x + r.w - 6.0;
        if x + w <= rand { return (s.to_string(), size); }
        let maxw = (rand - x).max(10.0);
        let g = size;
        if pruefung_an() { if let Some(p) = PRUEFUNG.lock().unwrap().as_mut() { p.kartenrand.insert(format!("{s} (Karte bis {:.0}, Text bis {:.0})", r.x + r.w, x + w)); } }
        let mut out: String = s.to_string();
        while !out.is_empty() && mess(&(out.clone() + "…"), g) > maxw { out.pop(); }
        if self.info(Rect::new(x, y - g, maxw, g + 4.0)) { *self.tooltip.borrow_mut() = Some(s.to_string()); }
        (out + "…", g)
    }
    pub fn card(&self, r: Rect) {
        if flach() { self.rahmen(r); } else { self.tafel(r); }
    }
    /// A filled card also on a page: what lies over it (a popup) or stands out as a panel.
    pub fn tafel(&self, r: Rect) {
        self.rahmen(r);
        rrect(r.x, r.y, r.w, r.h, 8.0, Theme::flaeche());
    }
    /// Karte mit farbigem Kopf (guide §3.2): the head carries the area colour of the page.
    /// Verlaufskurve (Teil 3): the values as a line with the last point marked, faint guide lines and the range on the left.
    /// `oben_klein`: smaller is better and stands at the top (the table place, 1 at the top).
    pub fn kurve(&self, r: Rect, werte: &[f32], farbe: Color, oben_klein: bool, fmt: &dyn Fn(f32) -> String) {
        if !flach() { rrect(r.x, r.y, r.w, r.h, 6.0, Theme::erhoehung()); }
        if werte.len() < 2 { return; }
        let (mut lo, mut hi) = werte.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
        if hi - lo < 1e-3 { lo -= 1.0; hi += 1.0; }
        let (oben, unten) = if oben_klein { (lo, hi) } else { (hi, lo) };
        // the label column is as wide as the longer of the two range labels
        let lw = self.measure(&fmt(oben), 11.0).max(self.measure(&fmt(unten), 11.0));
        let (x0, w) = (r.x + lw + 14.0, r.w - lw - 24.0);
        let (y0, h) = (r.y + 8.0, r.h - 16.0);
        for k in 0..3 { let y = y0 + h * k as f32 / 2.0; draw_line(x0, y, x0 + w, y, 1.0, alpha(Theme::linie(), 0.6)); }
        let y = |v: f32| { let t = (v - lo) / (hi - lo); if oben_klein { y0 + h * t } else { y0 + h * (1.0 - t) } };
        self.text_right(&fmt(oben), x0 - 6.0, y0 + 5.0, 11.0, Theme::gedaempft());
        self.text_right(&fmt(unten), x0 - 6.0, y0 + h + 3.0, 11.0, Theme::gedaempft());
        let pt = |i: usize| vec2(x0 + w * i as f32 / (werte.len() - 1) as f32, y(werte[i]));
        for i in 1..werte.len() { let (a, b) = (pt(i - 1), pt(i)); draw_line(a.x, a.y, b.x, b.y, 2.5, farbe); }
        let e = pt(werte.len() - 1);
        draw_circle(e.x, e.y, 4.5, farbe);
        draw_circle(e.x, e.y, 2.0, Theme::flaeche());
    }
    pub fn card_titled(&self, r: Rect, title: &str, edge: Color) {
        self.card(r);
        // on a competition's page the head carries its colour, everywhere else a mark beside the title is enough
        if let Some(f) = seite_stil() {
            rrect(r.x, r.y, r.w, 35.0, 8.0, f.verlauf[0]);
            if f.schraeg {
                // TV look: the title on a slanted plate, the rest in the second colour
                let k = r.x + r.w * 0.8;
                draw_rectangle(r.x + 12.0, r.y, r.w - 24.0, 35.0, f.verlauf[1]);
                draw_rectangle(r.x + 12.0, r.y, k - r.x - 12.0, 35.0, f.verlauf[0]);
                draw_triangle(vec2(k, r.y), vec2(k + 18.0, r.y), vec2(k, r.y + 35.0), f.verlauf[0]);
            } else { gradient_h(r.x + 12.0, r.y, r.w - 24.0, 35.0, f.verlauf[0], f.verlauf[1]); }
            rrect(r.x + r.w - 24.0, r.y, 24.0, 35.0, 8.0, f.verlauf[1]);
            draw_rectangle(r.x, r.y + 20.0, 12.0, 15.0, f.verlauf[0]);
            draw_rectangle(r.x + r.w - 12.0, r.y + 20.0, 12.0, 15.0, f.verlauf[1]);
            let (t, w) = (title.to_string(), r.w * if f.schraeg { 0.8 } else { 1.0 } - 24.0);
            let g = (19.0 * w / self.measure_title(&t, 19.0).max(1.0)).clamp(12.0, 19.0);
            self.title(&t, r.x + 14.0, r.y + 26.0, g, on(f.verlauf[0]));
            return;
        }
        // only good, warning and problem still carry a mark
        let marke = [Theme::gut(), Theme::achtung(), Theme::problem()].contains(&edge);
        if marke { rrect(r.x + 14.0, r.y + 11.0, 4.0, 17.0, 2.0, edge); }
        self.title(title, r.x + if marke { 25.0 } else { 14.0 }, r.y + 27.0, 21.0, Theme::text());
        draw_rectangle(r.x + 14.0, r.y + 35.0, r.w - 28.0, 1.0, Theme::linie());
    }

    /// The ground of row `i` in a list: in a competition's colours its rows in turn and the own row, elsewhere only the
    /// own row tinted. Returns the colours for text and secondary text on it.
    pub fn zeile(&self, r: Rect, i: usize, eigen: bool) -> (Color, Color) {
        match seite_stil() {
            Some(s) => { let g = if eigen { s.eigen } else { s.zeilen[i % 2] }; draw_rectangle(r.x, r.y, r.w, r.h, g); (on(g), alpha(on(g), 0.75)) }
            None => {
                if eigen { rrect(r.x, r.y, r.w, r.h, 5.0, alpha(Theme::akzent(), 0.16)); } else if r.contains(self.mouse) { rrect(r.x, r.y, r.w, r.h, 5.0, Theme::ueberlagerung()); }
                draw_rectangle(r.x, r.y + r.h, r.w, 1.0, Theme::linie());
                (Theme::text(), Theme::text2())
            }
        }
    }
    /// Hauptknopf (primary) or Zweitknopf (outline) – guide §6.
    pub fn button(&mut self, r: Rect, label: &str, primary: bool) -> bool {
        let h = self.hover(r);
        let pressed = h && is_mouse_button_down(MouseButton::Left);
        let off = if pressed { 1.0 } else { 0.0 };
        let voll = label;
        // a long label takes two lines where the button is high enough
        let gross = (r.h * 0.5).clamp(13.0, 18.0);
        let (zeilen, size, ganz) = if r.h >= 30.0 { self.zweizeilig(voll, gross, r.w - 14.0) } else { let (t, g, ganz) = self.einzeilig(voll, gross, r.w - 14.0); (vec![t], g, ganz) };
        if !ganz && h { *self.tooltip.borrow_mut() = Some(voll.to_string()); }
        let y0 = r.y + r.h / 2.0 + size * 0.35 + off - (zeilen.len() - 1) as f32 * size * 0.54;
        let schreiben = |c: Color| for (i, l) in zeilen.iter().enumerate() { self.text_center(l, r.x + r.w / 2.0, y0 + i as f32 * size * 1.08, size, c); };
        if primary {
            rrect(r.x, r.y + off, r.w, r.h, 6.0, if h { Theme::haupt_hell() } else { Theme::haupt() });
            schreiben(on(Theme::haupt()));
        } else {
            rrect(r.x, r.y + off, r.w, r.h, 6.0, if h { Theme::ueberlagerung() } else { Theme::knopf() });
            // the light theme's ground is nearly the button's grey
            if !Theme::dark() && !Theme::oled() { rrect_line(r.x, r.y + off, r.w, r.h, 6.0, alpha(Theme::text(), 0.16)); }
            schreiben(Theme::text());
        }
        if self.hit(r) { self.play(crate::id("klick")); true } else { false }
    }
    /// A stepper button: how many steps this frame. One on the click, more while the mouse or A holds it (`schritte_gehalten`).
    pub fn button_halten(&mut self, r: Rect, label: &str) -> i32 {
        if self.button(r, label, false) { HALTEN.with(|h| h.set(Some((r, jetzt(), 0)))); return 1; }
        let Some((_, seit, war)) = HALTEN.with(|h| h.get()).filter(|h| h.0 == r) else { return 0 };
        if !self.hover(r) { HALTEN.with(|h| h.set(None)); return 0; }
        let n = schritte_gehalten(jetzt() - seit);
        HALTEN.with(|h| h.set(Some((r, seit, n))));
        n - war
    }
    /// Big main action in the heading font.
    pub fn button_gold(&mut self, r: Rect, label: &str) -> bool { crate::schriften::mit(None, || self.knopf_gold(r, label)) }
    fn knopf_gold(&mut self, r: Rect, label: &str) -> bool {
        let h = self.hover(r);
        rrect(r.x, r.y, r.w, r.h, 6.0, if h { Theme::haupt_hell() } else { Theme::haupt() });
        let size = (r.h * 0.48).clamp(14.0, 24.0);
        let t = label.to_string();
        let size = size * ((r.w - 20.0) / self.measure_title(&t, size).max(1.0)).min(1.0); // a long translation shrinks instead of running over the edge
        let w = self.measure_title(&t, size);
        self.title(&t, r.x + r.w / 2.0 - w / 2.0, r.y + r.h / 2.0 + size * 0.35, size, on(Theme::haupt()));
        if self.hit(r) { self.play(crate::id("klick")); true } else { false }
    }
    /// A button on a stage: white (`hell`, the main one) or dark see-through.
    pub fn button_buehne(&mut self, r: Rect, label: &str, hell: bool) -> bool {
        let h = self.hover(r);
        rrect(r.x, r.y, r.w, r.h, 6.0, if hell { alpha(WHITE, if h { 0.88 } else { 1.0 }) } else { buehnen_knopf() });
        if h && !hell { rrect_line(r.x, r.y, r.w, r.h, 6.0, alpha(WHITE, 0.6)); }
        let (t, g, _) = self.einzeilig(label, r.h * 0.4, r.w - 12.0);
        self.text_semi(&t, r.x + (r.w - self.measure_semi(&t, g)) / 2.0, r.y + r.h / 2.0 + g * 0.35, g, if hell { hex(0x10151a) } else { WHITE });
        if self.hit(r) { self.play(crate::id("klick")); return true; }
        false
    }
    /// The same switched off.
    pub fn button_buehne_zu(&self, r: Rect, label: &str) {
        rrect(r.x, r.y, r.w, r.h, 6.0, alpha(buehnen_knopf(), 0.5));
        let (t, g, _) = self.einzeilig(label, r.h * 0.4, r.w - 12.0);
        self.text_semi(&t, r.x + (r.w - self.measure_semi(&t, g)) / 2.0, r.y + r.h / 2.0 + g * 0.35, g, alpha(WHITE, 0.6));
    }
    /// A choice: a tray with equal cells, the chosen one light (dark on the light theme).
    pub fn segment(&mut self, r: Rect, items: &[&str], sel: usize) -> Option<usize> { self.segment_in(r, items, sel, Theme::text()) }
    /// The same with the chosen tab in `wahl` (a cup's accent).
    pub fn segment_in(&mut self, r: Rect, items: &[&str], sel: usize, wahl: Color) -> Option<usize> {
        let w = (r.w - 6.0) / items.len().max(1) as f32;
        let mut out = None;
        rrect(r.x, r.y, r.w, r.h, 7.0, Theme::knopf());
        if !Theme::dark() && !Theme::oled() { rrect_line(r.x, r.y, r.w, r.h, 7.0, alpha(Theme::text(), 0.16)); }
        for (i, it) in items.iter().enumerate() {
            let cell = Rect::new(r.x + 3.0 + i as f32 * w, r.y + 3.0, w, r.h - 6.0);
            let h = self.hover(cell);
            if i == sel { rrect(cell.x, cell.y, cell.w, cell.h, 5.0, wahl); } else if h { rrect(cell.x, cell.y, cell.w, cell.h, 5.0, Theme::ueberlagerung()); }
            let (label, size, ganz) = self.einzeilig(it, (r.h * 0.5).clamp(12.0, 17.0), w - 8.0);
            if !ganz && h { *self.tooltip.borrow_mut() = Some(it.to_string()); }
            self.text_center(&label, cell.x + w / 2.0, r.y + r.h / 2.0 + size * 0.35, size, if i != sel { Theme::text() } else if wahl == Theme::text() { Theme::grund() } else { on(wahl) });
            if self.hit(cell) && i != sel { self.play(crate::id("klick")); out = Some(i); }
        }
        let (l, r) = if self.pad.fenster { (crate::controller::LB, crate::controller::RB) } else { (crate::controller::LT, crate::controller::RT) };
        if let Some(i) = self.pad.naechster_reiter(l, r, sel, items.len()) { self.play(crate::id("klick")); out = Some(i); }
        out
    }
    /// Slider 0..=max integer; returns new value if dragged.
    pub fn slider(&mut self, r: Rect, v: i32, min: i32, max: i32) -> Option<i32> {
        let t = (v - min) as f32 / (max - min) as f32;
        rrect(r.x, r.y + r.h / 2.0 - 2.0, r.w, 4.0, 2.0, Theme::ueberlagerung());
        rrect(r.x, r.y + r.h / 2.0 - 2.0, r.w * t, 4.0, 2.0, Theme::akzent());
        draw_circle(r.x + r.w * t, r.y + r.h / 2.0, 8.0, Theme::text());
        let grab = Rect::new(r.x - 8.0, r.y - 4.0, r.w + 16.0, r.h + 8.0);
        if self.pad.an { return crate::controller::regler(self, grab, v, min, max); }
        // each step is a place for the selection frame: arrows walk along, Enter sets it
        if max - min <= 6 { for i in min..=max { self.fokus_orte.push(Rect::new(r.x + r.w * (i - min) as f32 / (max - min) as f32 - 8.0, r.y - 2.0, 16.0, r.h + 4.0)); } }
        let neu = self.clicked && grab.contains(self.mouse);
        if neu { GRIFF.with(|g| g.set(Some(grab))); }
        if neu || self.hover(grab) && GRIFF.with(|g| g.get()) == Some(grab) {
            let nt = ((self.mouse.x - r.x) / r.w).clamp(0.0, 1.0);
            let nv = min + (nt * (max - min) as f32).round() as i32;
            if nv != v { return Some(nv); }
        }
        None
    }
    /// Value pill (Notenpille / Wertzelle).
    pub fn pill(&self, cx: f32, cy: f32, v: f32, w: f32) {
        let c = Theme::wert(v);
        if flach() {
            let s = format!("{:.0}", v.round());
            self.title(&s, cx - self.measure_title(&s, 24.0) / 2.0, cy + 9.0, 24.0, lesbar(c, Theme::grund(), 3.0));
            return;
        }
        let c = if wert_stufe(v) == 0 { hex(0xa6a8b3) } else { c };
        rrect(cx - w / 2.0, cy - 11.0, w, 22.0, 11.0, c);
        let s = format!("{}", v.round() as i32);
        self.text_center(&s, cx, cy + 6.0, 17.0, on(c));
    }
    /// A player's value in its colour, ending at `rechts`; from 90 in the heavier font.
    pub fn wert_rechts(&self, v: f32, rechts: f32, y: f32, size: f32) {
        let s = format!("{v:.0}");
        if wert_stufe(v) == 3 { self.text_semi(&s, rechts - self.measure_semi(&s, size), y, size, Theme::wert(v)); } else { self.text_right(&s, rechts, y, size, Theme::wert(v)); }
    }
    pub fn note_pill(&self, cx: f32, cy: f32, r: f32) {
        let c = Theme::note(r);
        rrect(cx - 21.0, cy - 11.0, 42.0, 22.0, 5.0, c);
        self.text_center(&format!("{:.1}", r), cx, cy + 6.0, 17.0, on(c));
    }
    pub fn pos_tag(&self, x: f32, y: f32, pos: &str) {
        let c = Theme::teil(pos);
        self.text_semi(pos, x + 2.0, y + 5.5, 15.0, lesbar(c, Theme::flaeche(), 4.5));
    }
    pub fn bar(&self, x: f32, y: f32, w: f32, h: f32, t: f32, c: Color) {
        rrect(x, y, w, h, h / 2.0, Theme::ueberlagerung());
        if t > 0.0 { rrect(x, y, w * t.clamp(0.0, 1.0), h, h / 2.0, c); }
    }
    /// Small banner inside a page (club tones).
    pub fn banner(&self, r: Rect, title: &str, sub: &str, _club: Color) {
        gradient_h(r.x, r.y, r.w, r.h, Theme::verein_tief(), alpha(Theme::verein_tief(), 0.6));
        self.rahmen(r);
        draw_rectangle(r.x, r.y + r.h - 4.0, r.w, 4.0, Theme::verein());
        self.title(title, r.x + 20.0, r.y + 36.0, 30.0, hex(0xffffff));
        self.text(sub, r.x + 20.0, r.y + r.h - 14.0, 18.0, hex(0xd8dde6));
    }
    /// Stimmungs-Smiley: mouth up / straight / down, coloured good / middle / bad.
    pub fn smiley(&self, cx: f32, cy: f32, r: f32, mood: f32) {
        let c = if mood >= 60.0 { Theme::gut() } else if mood >= 40.0 { Theme::achtung() } else { Theme::problem() };
        let d = (r * 0.16).max(1.4);
        draw_circle_lines(cx, cy, r - d / 2.0, d, c);
        draw_circle(cx - r * 0.33, cy - r * 0.2, r * 0.13, c);
        draw_circle(cx + r * 0.33, cy - r * 0.2, r * 0.13, c);
        let bend = if mood >= 60.0 { 1.0 } else if mood >= 40.0 { 0.0 } else { -1.0 };
        let pts: Vec<Vec2> = (0..=6).map(|i| { let t = i as f32 / 6.0 - 0.5; vec2(cx + t * r * 0.9, cy + r * 0.33 + bend * (0.12 - t * t) * r * 0.9) }).collect();
        for w in pts.windows(2) { draw_line(w[0].x, w[0].y, w[1].x, w[1].y, d, c); }
    }
    /// Avatar: initials on a colour circle (guide §3.5).
    /// A drawn figure for someone without a photo (board, agent, journalist, scout, staff); the role is guessed
    /// from the name or sender (e.g. "Präsidium", "Sportredaktion"), look and colours are fixed by the name.
    pub fn avatar(&self, cx: f32, cy: f32, r: f32, name: &str) { self.figur(cx, cy, r, name, Rolle::aus_name(name)); }
    /// A drawn figure inside a circle: head with skin tone and hair, clothes by role (suit and tie for the board,
    /// suit and sunglasses for agents, glasses and notebook colours for the press, a cap for scouts, a kit for players).
    pub fn figur(&self, cx: f32, cy: f32, r: f32, name: &str, rolle: Rolle) { self.figur_mit(cx, cy, r, name, rolle, None) }
    /// The figure with a player's look from FL27 (skin, hair colour, bald, beard) instead of the one guessed from the name.
    pub fn figur_mit(&self, cx: f32, cy: f32, r: f32, name: &str, rolle: Rolle, look: Option<crate::gesichter::Aussehen>) {
        let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
        let wahl = |n: u32, k: u32| ((h >> k) % n) as usize;
        let grund = hex([0x3ecf8e, 0xf5b942, 0x38bdf8, 0x2dd4bf, 0xf472b6, 0xfb923c, 0xa78bfa, 0x94a3b8][wahl(8, 0)]);
        draw_circle(cx, cy, r, with_light(grund, if Theme::dark() { 0.32 } else { 0.86 }, 0.6));
        let haut = hex([0xf2d3b8, 0xe0b48c, 0xc68e62, 0x9c6a43, 0x6b4428][wahl(5, 3)]);
        let haar = hex([0x2b1d14, 0x5a3a22, 0x8a5a2b, 0xc9a86b, 0x9a9a9a, 0x1b1b1b][wahl(6, 6)]);
        let (haut, haar) = look.map_or((haut, haar), |l| (haut_farbe(l.haut), haar_farbe(l.haar)));
        let kleid = match rolle {
            Rolle::Vorstand | Rolle::Berater => hex([0x1f2937, 0x23314d, 0x3b3b3b][wahl(3, 9)]),
            Rolle::Spieler => Theme::verein(),
            _ => hex([0x2563eb, 0x0f766e, 0x7c3aed, 0xb45309, 0x475569][wahl(5, 9)]),
        };
        // shoulders: a trapeze that stays inside the circle
        let (sy, by) = (cy + r * 0.38, cy + r * 0.8);
        let (sw, bw) = (r * 0.42, r * 0.6);
        draw_triangle(vec2(cx - sw, sy), vec2(cx + sw, sy), vec2(cx + bw, by), kleid);
        draw_triangle(vec2(cx - sw, sy), vec2(cx - bw, by), vec2(cx + bw, by), kleid);
        draw_circle(cx - sw + r * 0.04, sy + r * 0.04, r * 0.08, kleid);
        draw_circle(cx + sw - r * 0.04, sy + r * 0.04, r * 0.08, kleid);
        match rolle {
            Rolle::Vorstand | Rolle::Berater => {
                draw_triangle(vec2(cx - r * 0.13, sy), vec2(cx + r * 0.13, sy), vec2(cx, sy + r * 0.3), WHITE);
                if rolle == Rolle::Vorstand { draw_triangle(vec2(cx - r * 0.04, sy + r * 0.04), vec2(cx + r * 0.04, sy + r * 0.04), vec2(cx, sy + r * 0.3), hex(0xb91c1c)); }
            }
            Rolle::Spieler => { draw_triangle(vec2(cx - r * 0.12, sy), vec2(cx + r * 0.12, sy), vec2(cx, sy + r * 0.14), on(kleid)); }
            _ => { draw_rectangle(cx - r * 0.1, sy, r * 0.2, r * 0.06, alpha(WHITE, 0.6)); }
        }
        // neck, head, hair
        draw_rectangle(cx - r * 0.09, cy + r * 0.18, r * 0.18, r * 0.22, haut);
        let (kx, ky, kr) = (cx, cy - r * 0.12, r * 0.35);
        draw_circle(kx, ky, kr, haut);
        let glatze = look.map_or(wahl(7, 12) == 0, |l| l.glatze());
        if !glatze {
            draw_rectangle(kx - kr, ky - kr * 0.55, kr * 2.0, kr * 0.35, haar);
            draw_circle(kx, ky - kr * 0.35, kr * 0.92, haar);
            draw_circle(kx, ky + kr * 0.12, kr * 0.86, haut);
            if wahl(3, 15) == 0 { draw_rectangle(kx - kr * 1.02, ky - kr * 0.3, kr * 0.26, kr * 1.1, haar); draw_rectangle(kx + kr * 0.76, ky - kr * 0.3, kr * 0.26, kr * 1.1, haar); }
        }
        // a beard: a soft band of the hair colour round the chin
        if look.is_some_and(|l| l.bart) { draw_circle(kx, ky + kr * 0.42, kr * 0.62, alpha(haar, 0.6)); draw_circle(kx, ky + kr * 0.22, kr * 0.62, haut); }
        // eyes and a calm mouth
        let auge = hex(0x1f1f1f);
        match rolle {
            Rolle::Berater => { draw_rectangle(kx - kr * 0.72, ky - kr * 0.05, kr * 0.62, kr * 0.28, auge); draw_rectangle(kx + kr * 0.1, ky - kr * 0.05, kr * 0.62, kr * 0.28, auge); draw_line(kx - kr * 0.1, ky + kr * 0.05, kx + kr * 0.1, ky + kr * 0.05, kr * 0.08, auge); }
            Rolle::Presse => {
                draw_circle(kx - kr * 0.38, ky + kr * 0.08, kr * 0.08, auge); draw_circle(kx + kr * 0.38, ky + kr * 0.08, kr * 0.08, auge);
                draw_circle_lines(kx - kr * 0.38, ky + kr * 0.08, kr * 0.26, kr * 0.07, auge); draw_circle_lines(kx + kr * 0.38, ky + kr * 0.08, kr * 0.26, kr * 0.07, auge);
            }
            _ => { draw_circle(kx - kr * 0.35, ky + kr * 0.08, kr * 0.08, auge); draw_circle(kx + kr * 0.35, ky + kr * 0.08, kr * 0.08, auge); }
        }
        draw_line(kx - kr * 0.25, ky + kr * 0.5, kx + kr * 0.25, ky + kr * 0.5, kr * 0.07, alpha(auge, 0.7));
        if rolle == Rolle::Scout {
            let kappe = hex(0x334155);
            draw_rectangle(kx - kr * 0.95, ky - kr * 0.75, kr * 1.9, kr * 0.42, kappe);
            draw_circle(kx, ky - kr * 0.72, kr * 0.9, kappe);
            draw_rectangle(kx - kr * 0.1, ky - kr * 0.38, kr * 1.35, kr * 0.16, kappe);
        }
    }
    /// Zustand leer: a small drawing, one sentence.
    pub fn empty(&self, r: Rect, text: &str) {
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h * 0.38);
        draw_circle(cx, cy, 34.0, alpha(Theme::bereich(), 0.18));
        draw_circle(cx, cy, 22.0, Theme::flaeche());
        draw_circle_lines(cx, cy, 22.0, 2.0, Theme::bereich());
        draw_poly(cx, cy, 5, 8.0, -90.0, Theme::bereich());
        for k in 0..5 { let a = (k as f32 * 72.0 - 90.0).to_radians(); draw_line(cx + a.cos() * 8.0, cy + a.sin() * 8.0, cx + a.cos() * 22.0, cy + a.sin() * 22.0, 1.8, Theme::bereich()); }
        let mut y = cy + 64.0;
        for l in self.wrap(text, 19.0, r.w - 60.0) { self.text_center(&l, cx, y, 19.0, Theme::text2()); y += 25.0; }
    }
    /// Fallback crest: initials on the club colour.
    pub fn crest(&self, cx: f32, cy: f32, r: f32, c1: Color, c2: Color, short: &str) {
        // a see-through crest (club_crest_blass) is so all over
        draw_circle(cx, cy, r + 2.0, alpha(Theme::linie(), Theme::linie().a * c1.a));
        draw_circle(cx, cy, r, c1);
        draw_circle_lines(cx, cy, r * 0.8, 2.0, alpha(c2, 0.6 * c2.a));
        let size = r * 0.6;
        crate::schriften::mit(None, || self.title_center(short, cx, cy + size * 0.35, size, c2));
    }
    /// Club crest from the FL-World pictures; initials only when no picture exists (guide §2).
    pub fn club_crest(&self, cx: f32, cy: f32, r: f32, id: u32, c1: Color, short: &str) { self.club_crest_blass(cx, cy, r, id, c1, short, 1.0); }
    /// The same see-through: `a` from 0 to 1.
    pub fn club_crest_blass(&self, cx: f32, cy: f32, r: f32, id: u32, c1: Color, short: &str, a: f32) { self.club_crest_verlauf(cx, cy, r, id, c1, short, a, (f32::MAX, f32::MAX)); }
    /// The same, fading out from one height to the other (figur::wappen_verlauf): it stands behind a figure that fades there.
    pub fn club_crest_verlauf(&self, cx: f32, cy: f32, r: f32, id: u32, c1: Color, short: &str, a: f32, (von, bis): (f32, f32)) {
        self.wappen_orte.borrow_mut().push((id, vec2(cx, cy), r));
        // a club's colour is its crest's (Fabian 24.11.: Bayern was green, the database gives no club colours)
        if !WAPPEN_FARBEN.lock().map_or(true, |m| m.contains_key(&id)) { let f = self.wappen_bild(id).map(|b| wappen_toene(&b)).unwrap_or_default(); if let Ok(mut m) = WAPPEN_FARBEN.lock() { m.insert(id, f); } }
        let tex = self.crests.borrow_mut().entry(id).or_insert_with(|| load_crest(self.bilder.verein.get(&id).and_then(|q| q.lesen()), id)).clone();
        if let Some(t) = tex.as_ref().filter(|_| bis < cy + r) {
            let hoehen = [(cy - r, a), (von.max(cy - r), a), (bis.max(cy - r), 0.0)];
            let vertices = hoehen.iter().flat_map(|&(y, a)| [0.0, 1.0].map(|u| macroquad::models::Vertex::new(cx + r * (2.0 * u - 1.0), y, 0.0, u, (y - cy + r) / (2.0 * r), alpha(WHITE, a)))).collect();
            draw_mesh(&macroquad::models::Mesh { vertices, indices: vec![0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4], texture: Some(t.clone()) });
        } else if let Some(t) = tex {
            draw_texture_ex(&t, cx - r, cy - r, alpha(WHITE, a), DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
        } else {
            self.crest(cx, cy, r, alpha(c1, a), alpha(on(c1), a), short);
        }
    }
    /// The main colour of a club's crest (world folder first, then assets/wappen and wappen_eigen), or None without a coloured crest.
    pub fn wappen_farbe(&self, id: u32) -> Option<u32> {
        *self.wappen_farben.borrow_mut().entry(id).or_insert_with(|| hauptfarbe(&self.wappen_bild(id)?))
    }
    /// The pixels (RGBA) of a club's crest.
    fn wappen_bild(&self, id: u32) -> Option<Vec<u8>> {
        let bytes = self.bilder.verein.get(&id).and_then(|q| q.lesen()).or_else(|| wappen_pfade(id).iter().find_map(|p| std::fs::read(p).ok()))?;
        Some(Image::from_file_with_format(&bytes, None).ok()?.bytes)
    }
    /// Switches to the crests and logos of world folder `welt` (built once per world; nothing is written) and the photos
    /// kept in the open career's folder `karriere` (kifoto.rs, spielerfotos.rs).
    pub fn bilder_fuer_welt(&mut self, welt: Option<std::path::PathBuf>, karriere: Option<std::path::PathBuf>) {
        if self.bilder_fuer.0 == welt && self.bilder_fuer.1 == karriere { return; }
        let sider = welt.as_ref().and_then(|w| w.parent()).and_then(|p| p.parent()).map(|p| p.to_path_buf());
        self.bilder = match (&welt, sider) { (Some(w), Some(s)) => crate::fl27::bilder_index(w, &s), _ => Default::default() };
        if let Some(k) = &karriere { for (id, d) in crate::kifoto::fotos(k) { self.bilder.spieler.insert(id, crate::fl27::Quelle::Datei(d)); } }
        self.bilder_fuer = (welt, karriere);
        for n in &mut self.bilder.trainer_namen { n.0 = crate::trainerbank::ohne_akzente(&n.0); }
        self.crests.borrow_mut().clear();
        self.wappen_farben.borrow_mut().clear();
        self.logos.borrow_mut().clear();
        self.fotos.borrow_mut().clear();
        self.trainer_fotos.borrow_mut().clear();
        self.trainer_treffer.borrow_mut().clear();
        self.stadien.borrow_mut().clear();
    }
    /// A player's photo texture: loaded once and kept (world folders, game archives, then the picture cache of the
    /// Python version, read only); None while the frame's loading budget is used up or when there is no photo.
    /// A new photo file of a player (kifoto.rs): shown from now on.
    pub fn foto_neu(&mut self, id: u32, datei: std::path::PathBuf) { self.bilder.spieler.insert(id, crate::fl27::Quelle::Datei(datei)); self.fotos.borrow_mut().remove(&id); }
    /// Reads the picture lists again at the next frame ("Reset photo": the photo from the game or a pack comes back).
    pub fn bilder_neu(&mut self) { self.bilder_fuer = Default::default(); }
    fn foto_tex(&self, id: u32) -> Option<Foto> {
        // the person's own upload, then the person's photo folder, then everything else
        if !self.bilder.spieler.get(&id).is_some_and(crate::eigenfoto::ist_eigenes) { if let Some(t) = self.ordner_fotos.foto(id) { return t; } }
        if let Some(t) = self.fotos.borrow().get(&id) { return t.clone(); }
        if self.foto_budget.get() == 0 { return None; }
        self.foto_budget.set(self.foto_budget.get() - 1);
        let cache = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(format!(".cache/fl-world/bilder/spieler/{id}.png"));
        let t = self.bilder.spieler.get(&id).and_then(|q| q.lesen()).or_else(|| std::fs::read(&cache).ok()).and_then(|b| foto_aus(&b));
        self.fotos.borrow_mut().insert(id, t.clone());
        t
    }
    /// The one building block for player photos everywhere: the photo in a circle, else the initials placeholder (no message).
/// Konzept Animationen Stufe A: a little footballer in his club's kit with his shirt number, built from simple
    /// shapes (skin, hair and build fixed by his id), breathing gently. `fuss`: where his feet stand; `h`: his height.
    pub fn kicker(&self, cx: f32, fuss: f32, h: f32, id: u32, trikot: Color, hose: Color, nr: u8, gross: f32) {
        let z = |k: u32| ((id.wrapping_mul(2654435761).wrapping_add(k.wrapping_mul(40503))) >> 8) % 1000;
        let u = h / 10.0;
        let haut = hex([0xf2d3b8, 0xe0b48c, 0xc68e62, 0x9c6a43, 0x6b4428][(z(1) % 5) as usize]);
        let haar = hex([0x2b1d14, 0x5a3a22, 0x8a5a2b, 0xc9a86b, 0x1b1b1b][(z(2) % 5) as usize]);
        let breit = 1.0 + (gross - 0.5) * 0.25;
        let atem = (get_time() as f32 * 2.2 + (id % 7) as f32).sin() * 0.12 * u;
        let schuh = hex(0x111111);
        // legs with socks in the shirt colour, shoes
        for s in [-1.0f32, 1.0] {
            let x = cx + s * 0.55 * u * breit;
            draw_rectangle(x - 0.3 * u, fuss - 2.6 * u, 0.6 * u, 1.3 * u, haut);
            draw_rectangle(x - 0.32 * u, fuss - 1.4 * u, 0.64 * u, 1.2 * u, trikot);
            draw_ellipse(x + s * 0.1 * u, fuss - 0.15 * u, 0.5 * u, 0.22 * u, 0.0, schuh);
        }
        // shorts, shirt with sleeves and arms
        let top = fuss - 7.4 * u + atem;
        draw_rectangle(cx - 1.25 * u * breit, fuss - 3.7 * u, 2.5 * u * breit, 1.3 * u, hose);
        draw_rectangle(cx - 1.3 * u * breit, top + 1.6 * u, 2.6 * u * breit, 2.6 * u, trikot);
        for s in [-1.0f32, 1.0] {
            let x = cx + s * 1.45 * u * breit;
            draw_rectangle(x - 0.35 * u, top + 1.7 * u, 0.7 * u, 0.9 * u, trikot);
            draw_rectangle(x - 0.25 * u, top + 2.6 * u, 0.5 * u, 1.3 * u, haut);
        }
        if nr > 0 { self.text_center(&nr.to_string(), cx, top + 3.4 * u, 1.5 * u, on(trikot)); }
        // head and hair
        draw_rectangle(cx - 0.3 * u, top + 1.2 * u, 0.6 * u, 0.5 * u, haut);
        draw_circle(cx, top + 0.6 * u, 1.0 * u, haut);
        match z(3) % 4 {
            0 => draw_circle(cx, top + 0.2 * u, 0.95 * u, haar),
            1 => draw_rectangle(cx - 1.0 * u, top - 0.4 * u, 2.0 * u, 0.7 * u, haar),
            2 => { draw_circle(cx - 0.5 * u, top - 0.1 * u, 0.6 * u, haar); draw_circle(cx + 0.5 * u, top - 0.1 * u, 0.6 * u, haar); }
            _ => {}
        }
        draw_circle(cx, top + 0.85 * u, 0.75 * u, haut);
        draw_circle(cx - 0.32 * u, top + 0.7 * u, 0.1 * u, hex(0x1b1b1b));
        draw_circle(cx + 0.32 * u, top + 0.7 * u, 0.1 * u, hex(0x1b1b1b));
    }
    pub fn player_photo(&self, cx: f32, cy: f32, r: f32, id: u32, name: &str) {
        self.foto_orte.borrow_mut().push((id, vec2(cx, cy), r));
        let Some(f) = self.foto_tex(id) else { self.figur_mit(cx, cy, r, name, Rolle::Spieler, crate::gesichter::aussehen_von(id)); return };
        foto_zeichnen(&f, FotoArt::Kreis(cx, cy, r));
    }
    /// The coach with a photo of this name (any case, accents ignored), from the game's coach list.
    pub fn trainer_id(&self, name: &str) -> Option<u32> { let n = crate::trainerbank::ohne_akzente(name.trim()); self.bilder.trainer_namen.iter().find(|x| x.0 == n).map(|x| x.1) }
    /// The coach with a photo whom a text names (the longest name wins); worked out once per text.
    pub fn trainer_im_text(&self, text: &str) -> Option<u32> {
        if self.bilder.trainer_namen.is_empty() { return None; }
        *self.trainer_treffer.borrow_mut().entry(text.to_string()).or_insert_with(|| {
            let t = crate::trainerbank::ohne_akzente(text);
            self.bilder.trainer_namen.iter().filter(|x| t.contains(x.0.as_str())).max_by_key(|x| x.0.len()).map(|x| x.1)
        })
    }
    /// A coach's photo (game files, read at run time and kept); false draws nothing (no photo, or not
    /// loaded yet in this frame), so the caller keeps its old look.
    pub fn trainer_foto(&self, art: FotoArt, id: u32) -> bool {
        let gemerkt = self.trainer_fotos.borrow().get(&id).cloned();
        let t = match gemerkt {
            Some(t) => t,
            None => {
                if self.foto_budget.get() == 0 { return false; }
                self.foto_budget.set(self.foto_budget.get() - 1);
                let t = self.bilder.trainer.get(&id).and_then(|q| q.lesen()).and_then(|b| foto_aus(&b));
                self.trainer_fotos.borrow_mut().insert(id, t.clone());
                t
            }
        };
        let Some(f) = t else { return false };
        foto_zeichnen(&f, art);
        true
    }
    /// The player a right click points at: of the photos drawn in this frame, the nearest one in the mouse's row
    /// (at most the photo's height above or below, 320 units beside it). Its id.
    /// The club of the row under the mouse: the nearest crest at the same height.
    pub fn wappen_unter_maus(&self) -> Option<u32> {
        let m = self.mouse;
        // the controller's frame: the picture in it, however wide the row is
        if let Some(f) = self.fokus.filter(|_| self.pad.an) { if let Some(x) = self.wappen_orte.borrow().iter().find(|x| f.contains(x.1)) { return Some(x.0); } }
        self.wappen_orte.borrow().iter().filter(|(_, c, r)| (m.y - c.y).abs() <= r + 10.0 && (m.x - c.x).abs() <= 420.0)
            .min_by(|a, b| (a.1 - m).length().partial_cmp(&(b.1 - m).length()).unwrap()).map(|x| x.0)
    }
    pub fn foto_unter_maus(&self) -> Option<u32> {
        let m = self.mouse;
        // the controller's frame: the picture in it, however wide the row is
        if let Some(f) = self.fokus.filter(|_| self.pad.an) { if let Some(x) = self.foto_orte.borrow().iter().find(|x| f.contains(x.1)) { return Some(x.0); } }
        self.foto_orte.borrow().iter().filter(|(_, c, r)| (m.y - c.y).abs() <= r + 14.0 && (m.x - c.x).abs() <= 320.0)
            .min_by(|a, b| (a.1 - m).length().partial_cmp(&(b.1 - m).length()).unwrap()).map(|x| x.0)
    }
    /// A photo with the shirt number as a small badge at its lower left.
    pub fn player_photo_nr(&self, cx: f32, cy: f32, r: f32, id: u32, name: &str, no: u8, ring: Color) {
        self.player_photo(cx, cy, r, id, name);
        draw_circle_lines(cx, cy, r, 2.0, ring);
        if no == 0 { return; }
        let (bx, by, br) = (cx - r * 0.72, cy + r * 0.72, (r * 0.36).max(8.0));
        draw_circle(bx, by, br, ring);
        self.text_center(&no.to_string(), bx, by + br * 0.45, br * 1.15, on(ring));
    }
    /// The face large on a stage: cut out, on the lower edge of `kasten`. Photos are 128 pixels small, so at most about 200
    /// units high. False draws nothing (no photo): the caller shows the shirt alone.
    pub fn portraet(&self, kasten: Rect, id: u32) -> bool {
        let Some(f) = self.foto_tex(id) else { return false };
        self.foto_orte.borrow_mut().push((id, kasten.center(), kasten.w.min(kasten.h) / 2.0));
        foto_zeichnen(&f, FotoArt::Frei(kasten));
        true
    }
    /// The same where no shirt can stand in: without a photo the drawn figure in a white rim.
    pub fn portraet_oder_figur(&self, kasten: Rect, id: u32, name: &str) {
        if self.portraet(kasten, id) { return; }
        let r = kasten.w.min(kasten.h) / 2.0 - 10.0;
        let (cx, cy) = (kasten.x + kasten.w / 2.0, kasten.y + kasten.h - r - 12.0);
        draw_poly(cx, cy, 72, r + 4.0, 0.0, alpha(WHITE, 0.9));
        self.player_photo(cx, cy, r, id, name);
    }
    /// The logo of a competition (emb_<id>_l.png of the world), when the world has one; false draws nothing.
    pub fn wettbewerb_logo(&self, cx: f32, cy: f32, r: f32, cid: Option<u16>) -> bool { self.wettbewerb_logo_auf(cx, cy, r, cid, None) }
    /// The logo; a light logo (white on transparent) on a light page gets a soft disc behind it, in the competition's
    /// colour when one is given (Fabian 24.11.: white logos vanished on white).
    pub fn wettbewerb_logo_auf(&self, cx: f32, cy: f32, r: f32, cid: Option<u16>, farbe: Option<Color>) -> bool {
        let Some(id) = cid else { return false };
        let tex = self.logos.borrow_mut().entry(id).or_insert_with(|| self.bilder.emblem.get(&id).and_then(|q| q.lesen()).and_then(|b| {
            let i = Image::from_file_with_format(&b, None).ok()?;
            // light: the opaque pixels are bright on average
            let (mut sum, mut n) = (0.0f32, 0u32);
            for px in i.bytes.chunks_exact(4).step_by(7) { if px[3] > 128 { sum += (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32) / 255.0; n += 1; } }
            let t = Texture2D::from_image(&i);
            t.set_filter(FilterMode::Linear);
            Some((t, n > 0 && sum / n as f32 > 0.78))
        })).clone();
        let Some((t, hell)) = tex else { return false };
        // a competition page puts the logo on a light disc, so a light logo needs its own there too
        if hell && (!Theme::dark() || SEITE.with(|s| s.get().is_some())) { draw_circle(cx, cy, r * 1.35, farbe.unwrap_or(hex(0x5b6472))); }
        let k = (2.0 * r / t.width().max(t.height())).min(4.0);
        draw_texture_ex(&t, cx - t.width() * k / 2.0, cy - t.height() * k / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(t.width() * k, t.height() * k)), ..Default::default() });
        true
    }
    /// A kit's shirt as a small 2D picture in `r` (Fabian 26.11.): sleeves and front cut from the kitserver texture,
    /// flat colours when there is none. The cut-outs follow the game's kit layout (front bottom centre, sleeves top left).
    pub fn trikot(&self, r: Rect, k: &crate::trikots::Trikot) {
        let tex = k.textur.as_ref().and_then(|p| self.trikots.borrow_mut().entry(std::path::PathBuf::from(format!("{} {p:?}", crate::trikots::STAND.load(std::sync::atomic::Ordering::Relaxed)))).or_insert_with(|| {
            let (w, h, mut px) = crate::trikots::ftex_rgba(&p.lesen()?, 512)?;
            // the alpha of a kit file is no mask: many leave it at 0 everywhere under a complete picture
            for q in px.chunks_exact_mut(4) { q[3] = 255; }
            let t = Texture2D::from_rgba8(w as u16, h as u16, &px);
            t.set_filter(FilterMode::Linear);
            Some(t)
        }).clone());
        // the shirt only (Fabian 26.11.: no shorts in the preview)
        let (bw, bh) = (r.w * 0.56, r.h * 0.86);
        let (bx, by) = (r.x + (r.w - bw) / 2.0, r.y + r.h * 0.06);
        let (sw, sh) = (r.w * 0.34, r.h * 0.28);
        let teil = |q: [f32; 4], x: f32, y: f32, w: f32, h: f32, rot: f32, flip: bool, farbe: u32| match &tex {
            Some(t) => draw_texture_ex(t, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(Rect::new(q[0] * t.width(), q[1] * t.height(), (q[2] - q[0]) * t.width(), (q[3] - q[1]) * t.height())), rotation: rot, flip_x: flip, ..Default::default() }),
            None => draw_rectangle_ex(x + w / 2.0, y + h / 2.0, w, h, DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: rot, color: hex(farbe) }),
        };
        let aermel = [0.04, 0.08, 0.29, 0.23];
        teil(aermel, bx - sw * 0.78, by + sh * 0.3, sw, sh, -0.6, false, k.farben[1]);
        teil(aermel, bx + bw - sw * 0.22, by + sh * 0.3, sw, sh, 0.6, true, k.farben[1]);
        teil([0.335, 0.505, 0.665, 0.955], bx, by, bw, bh, 0.0, false, k.farben[0]);
        // collar
        let cx = bx + bw / 2.0;
        draw_triangle(vec2(cx - bw * 0.16, by), vec2(cx + bw * 0.16, by), vec2(cx, by + bh * 0.1), { let c = hex(k.farben[0]); Color::new(c.r * 0.55, c.g * 0.55, c.b * 0.55, 1.0) });
    }
    /// The home stadium picture of a team (fl27::stadien_index), cropped to fill `r`; false when there is none.
    /// Without one in the game, the home ground's photo from Wikimedia Commons (netzbilder.rs) with its credit line.
    pub fn stadion_bild(&self, r: Rect, team: u32, verein: &str) -> bool {
        let tex = self.stadien.borrow_mut().entry(team).or_insert_with(|| self.bilder.stadion.get(&team).and_then(|q| q.lesen()).and_then(|b| png_tex(&b))).clone();
        // shortcut: the club is searched by name only (no country), a namesake abroad could win; add the country if that shows up
        let (t, nachweis) = match tex { Some(t) => (t, String::new()), None => match self.netz_bild(crate::netzbilder::Art::Stadion, verein, "") { Some(x) => x, None => return false } };
        let k = (r.w / t.width()).max(r.h / t.height());
        let src = Rect::new((t.width() - r.w / k) / 2.0, (t.height() - r.h / k) / 2.0, r.w / k, r.h / k);
        draw_texture_ex(&t, r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), source: Some(src), ..Default::default() });
        if !nachweis.is_empty() { self.nachweise.borrow_mut().push((r, nachweis)); }
        true
    }
    /// A picture from a free web source as a texture with its credit; None while it loads or when there is none.
    pub fn netz_bild(&self, art: crate::netzbilder::Art, name: &str, land: &str) -> Option<(Texture2D, String)> {
        self.bild_gemerkt((art, name.to_string()), || crate::netzbilder::holen(art, name, land))
    }
    /// A picture with its credit, decoded once and kept (at most foto_budget new ones per frame).
    fn bild_gemerkt(&self, k: (crate::netzbilder::Art, String), holen: impl FnOnce() -> crate::netzbilder::Stand) -> Option<(Texture2D, String)> {
        if let Some(t) = self.netz.borrow().get(&k) { return t.clone(); }
        if self.foto_budget.get() == 0 { return None; }
        let t = match holen() {
            crate::netzbilder::Stand::Laeuft => return None,
            crate::netzbilder::Stand::Fehlt => None,
            crate::netzbilder::Stand::Da(b) => { self.foto_budget.set(self.foto_budget.get() - 1); std::fs::read(&b.datei).ok().and_then(|x| png_tex(&x)).map(|t| (t, b.nachweis)) }
        };
        self.netz.borrow_mut().insert(k, t.clone());
        t
    }
    /// Someone of a club's board or staff: the photo of the pack echte-personalfotos in a circle (its credit under the
    /// mouse, as for journalists), else the drawn figure.
    pub fn personal_kopf(&self, cx: f32, cy: f32, r: f32, club: &str, name: &str, rolle: Rolle) {
        // the club belongs to the key: a namesake elsewhere has no photo
        let foto = self.bild_gemerkt((crate::netzbilder::Art::Person, format!("{club}\n{name}")), || crate::vereinsfuehrung::foto(club, name).map_or(crate::netzbilder::Stand::Fehlt, crate::netzbilder::Stand::Da)); // roh
        let Some((t, nachweis)) = foto else { self.figur(cx, cy, r, name, rolle); return };
        foto_zeichnen(&(t, GANZ), FotoArt::Kreis(cx, cy, r));
        if self.info(Rect::new(cx - r, cy - r, 2.0 * r, 2.0 * r)) { *self.tooltip.borrow_mut() = Some(nachweis); }
    }
    /// A journalist: the free photo (head part) in a circle when there is one, else the drawn press figure.
    /// `land` is the country of a real reporter of the media pool; "" (invented journalist) never searches the web.
    pub fn presse_kopf(&self, cx: f32, cy: f32, r: f32, name: &str, land: &str) {
        let Some((t, nachweis)) = (!land.is_empty()).then(|| self.netz_bild(crate::netzbilder::Art::Person, name, land)).flatten() else { self.figur(cx, cy, r, name, Rolle::Presse); return };
        draw_circle(cx, cy, r, Theme::erhoehung());
        let s = r * 1.414;
        let seite = t.width().min(t.height());
        // portraits: the face sits in the upper part
        let src = Rect::new((t.width() - seite) / 2.0, ((t.height() - seite) * 0.15).max(0.0), seite, seite);
        draw_texture_ex(&t, cx - s / 2.0, cy - s / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(s, s)), source: Some(src), ..Default::default() });
        draw_circle_lines(cx, cy, r, 1.5, Theme::linie());
        if !nachweis.is_empty() && self.info(Rect::new(cx - r, cy - r, 2.0 * r, 2.0 * r)) { *self.tooltip.borrow_mut() = Some(nachweis); }
    }
    /// An outlet's logo (public domain/CC0 from Commons) on a light chip inside `r`; false when there is none.
    pub fn medium_logo(&self, r: Rect, name: &str, land: &str) -> bool {
        let Some((t, _)) = self.netz_bild(crate::netzbilder::Art::Medium, name, land) else { return false };
        rrect(r.x, r.y, r.w, r.h, 6.0, WHITE);
        let k = ((r.w - 8.0) / t.width()).min((r.h - 8.0) / t.height());
        let (w, h) = (t.width() * k, t.height() * k);
        draw_texture_ex(&t, r.x + (r.w - w) / 2.0, r.y + (r.h - h) / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        true
    }
    /// The credit lines of this frame's web pictures, small in their bottom right corner (CC BY / BY-SA need them).
    pub fn nachweise_zeichnen(&self) {
        for (r, n) in self.nachweise.borrow().iter() {
            let n = self.fit(n, 11.0, r.w - 16.0);
            let w = self.measure(&n, 11.0) + 10.0;
            rrect(r.x + r.w - w - 4.0, r.y + r.h - 19.0, w, 16.0, 4.0, alpha(BLACK, 0.55));
            self.text(&n, r.x + r.w - w + 1.0, r.y + r.h - 7.0, 11.0, alpha(WHITE, 0.9));
        }
    }
    /// Five drawn stars from x (centre height y), `n` of them filled (halves allowed); the fonts have no star glyph.
    pub fn sterne(&self, x: f32, y: f32, n: f32, r: f32) {
        for i in 0..5 {
            let cx = x + r + i as f32 * r * 2.3;
            let f = (n - i as f32).clamp(0.0, 1.0);
            let col = if f >= 1.0 { Theme::gold() } else if f >= 0.5 { alpha(Theme::gold(), 0.55) } else { alpha(Theme::text(), 0.15) };
            let pt = |k: usize| { let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0; let rr = if k % 2 == 0 { r } else { r * 0.45 }; vec2(cx + a.cos() * rr, y + a.sin() * rr) };
            for k in 0..10 { draw_triangle(vec2(cx, y), pt(k), pt((k + 1) % 10), col); }
        }
    }
    /// Training centre and youth of a club (zentrum.rs, 1…10 each) as two rows with stars, 44 high; `geschaetzt` says so in the label.
    pub fn zentrum(&self, x: f32, y: f32, w: f32, werte: (f32, f32), geschaetzt: bool) {
        for (i, (k, v)) in [("ui.wirtschaft.trainingszentrum", werte.0), ("ui.wirtschaft.jugendzentrum", werte.1)].into_iter().enumerate() {
            let yy = y + i as f32 * 22.0;
            let name = if geschaetzt { crate::tf!("ui.zentrum.geschaetzt", crate::inhalt::t(k)) } else { crate::inhalt::t(k).to_string() };
            self.text(&self.fit(&name, 13.0, w - 84.0), x, yy + 13.0, 13.0, Theme::text2());
            self.sterne(x + w - 72.0, yy + 9.0, crate::zentrum::stufe(v) as f32, 6.0);
        }
    }
    /// Text input field; edits `s` while focused. Returns true on Enter.
    /// This frame's typing into `s`: letters, Backspace and Ctrl+V (paste), at most `max` characters. Every text field
    /// goes through here (23.11.: the country/club search read the keys itself after they were already taken).
    pub fn tippen(&self, s: &mut String, max: usize) -> bool {
        if gesperrt() { return false; }
        self.tippt.set(true);
        let vorher = s.clone();
        let strg = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl) || is_key_down(KeyCode::LeftSuper);
        if strg && is_key_pressed(KeyCode::V) {
            let neu = macroquad::miniquad::window::clipboard_get().unwrap_or_default();
            for c in neu.trim().trim_matches('"').chars().filter(|c| !c.is_control()) { if s.chars().count() < max { s.push(c); } }
        } else {
            for c in self.typed.iter() { if s.chars().count() < max && !(strg && c.eq_ignore_ascii_case(&'v')) { s.push(*c); } }
        }
        if self.key_back { s.pop(); }
        *s != vorher
    }
    pub fn input(&mut self, r: Rect, s: &mut String, focused: bool, placeholder: &str) -> bool { self.input_max(r, s, focused, placeholder, 40) }
    /// A text field of at most `max` characters; Ctrl+V pastes (beta 23.11.: folder paths could not be pasted).
    pub fn input_max(&mut self, r: Rect, s: &mut String, focused: bool, placeholder: &str, max: usize) -> bool {
        rrect(r.x, r.y, r.w, r.h, r.h / 2.0, if focused { Theme::akzent() } else { Theme::linie() });
        rrect(r.x + 1.5, r.y + 1.5, r.w - 3.0, r.h - 3.0, r.h / 2.0 - 1.5, Theme::flaeche());
        if focused { self.tippen(s, max); if self.tasten_klick && r.contains(self.mouse) { self.pad.tastatur_oeffnen(); } }
        let size = 20.0;
        if s.is_empty() {
            self.text(placeholder, r.x + 18.0, r.y + r.h / 2.0 + 7.0, size, Theme::gedaempft());
        } else {
            // long text: show the end that fits (the part being typed)
            let mut shown: &str = s;
            while self.measure(shown, size) > r.w - 36.0 { let mut it = shown.chars(); it.next(); shown = it.as_str(); }
            self.text(shown, r.x + 18.0, r.y + r.h / 2.0 + 7.0, size, Theme::text());
        }
        if focused && (self.time * 2.0) as i32 % 2 == 0 {
            let w = self.measure(s, size).min(r.w - 36.0);
            draw_rectangle(r.x + 19.0 + w, r.y + 10.0, 2.0, r.h - 20.0, Theme::akzent());
        }
        focused && self.key_enter
    }
}

/// Virtual units per window pixel: the width 1400 fills the window; only below the minimum height (very wide windows)
/// the layout keeps 760 and extra width stays on the right.
/// Physical pixels per layout unit (the camera scales units to the window; with high DPI the framebuffer is bigger).
thread_local! { static BILD: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) }; }
/// Text is rasterised for a picture with `px` pixels per unit (None: for the window again).
pub fn bild_dichte(px: Option<f32>) { BILD.with(|b| b.set(px)); }
pub fn px_je_einheit() -> f32 { BILD.with(|b| b.get()).unwrap_or_else(|| screen_dpi_scale() / view_scale()) }
/// Text rasterised at its size on screen and scaled back to units, instead of rasterised at the unit size and
/// stretched by the camera (user feedback 25.11.: blurry UI, at 1080p every glyph was scaled by 1.08 and filtered).
pub fn scharf(g: f32) -> (u16, f32) {
    let soll = (g as u16).max(1) as f32;
    let fs = (soll * px_je_einheit()).round().max(1.0);
    (fs as u16, soll / fs)
}
/// The text's origin on a whole physical pixel, so glyphs are not smeared across two pixels.
pub fn pixelgenau(x: f32, y: f32) -> (f32, f32) {
    let p = px_je_einheit();
    if p <= 0.0 || !p.is_finite() { return (x, y); }
    let v = versatz();
    (((x + v) * p).round() / p - v, (y * p).round() / p)
}
thread_local! { static CLIP: std::cell::Cell<Option<Rect>> = const { std::cell::Cell::new(None) }; }
/// Draw only inside `r` (None: everywhere again): a scrolled panel (pages::bereich) hides what lies outside, and
/// clicks and hovers outside it do not reach its hidden rows.
pub fn clip_setzen(r: Option<Rect>) {
    CLIP.with(|c| c.set(r));
    let (k, d) = (view_scale(), screen_dpi_scale());
    let px = r.map(|r| (((r.x + versatz()) / k * d).floor() as i32, (r.y / k * d).floor() as i32, (r.w / k * d).ceil() as i32, (r.h / k * d).ceil() as i32));
    unsafe { get_internal_gl().quad_gl.scissor(px); }
}
pub fn im_clip(m: Vec2) -> bool { CLIP.with(|c| c.get().map_or(true, |r| r.contains(m))) }
pub fn view_scale() -> f32 { (breite() / screen_width()).max((hoehe() + fuss()) / screen_height()) }
/// Left offset of the layout (0 since the width follows the window; kept for the camera and the mouse).
pub fn versatz() -> f32 { ((screen_width() * view_scale() - breite()) / 2.0).max(0.0) }
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    // non-overlapping pieces, so translucent colours stay even
    draw_rectangle(x + r, y, w - 2.0 * r, h, c);
    if r <= 0.5 { return; }
    draw_rectangle(x, y + r, r, h - 2.0 * r, c);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, c);
    let corners = [(x + r, y + r, 180.0f32), (x + w - r, y + r, 270.0), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0)];
    for (cx, cy, a0) in corners {
        let n = 6;
        for i in 0..n {
            let a = (a0 + 90.0 * i as f32 / n as f32).to_radians();
            let b = (a0 + 90.0 * (i + 1) as f32 / n as f32).to_radians();
            draw_triangle(vec2(cx, cy), vec2(cx + a.cos() * r, cy + a.sin() * r), vec2(cx + b.cos() * r, cy + b.sin() * r), c);
        }
    }
}
/// What a photo shows, worked out once when it is read: the box of its visible pixels as parts of width and height, and
/// whether it is a cut-out (`frei`: nothing beside the head), not a picture with a background.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inhalt { pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub frei: bool }
pub type Foto = (Texture2D, Inhalt);
/// A picture with a background, shown from its top.
pub const GANZ: Inhalt = Inhalt { x: 0.0, y: 0.0, w: 1.0, h: 1.0, frei: false };
/// How a photo is drawn: small and in rows in a circle (centre, radius); large and alone as a cut-out standing on the
/// lower edge of its box (Fabian 25.12.).
#[derive(Clone, Copy)]
pub enum FotoArt { Kreis(f32, f32, f32), Frei(Rect) }
/// The one drawing of every photo. In the circle the zoomed part of it (Joacoo 21.12.: the face looked small). Freed, all
/// that is visible in it, whole at the usual zoom; more zoom makes it larger where the box has room and cuts it at the
/// lower edge. A picture with a background gets rounded corners instead.
pub fn foto_zeichnen((t, i): &Foto, art: FotoArt) {
    let (tw, th) = (t.width(), t.height());
    match art {
        FotoArt::Kreis(cx, cy, r) => { draw_circle(cx, cy, r, Theme::knopf()); foto_form(t, foto_ausschnitt(t, i.y), Rect::new(cx - r, cy - r, r * 2.0, r * 2.0), r); }
        FotoArt::Frei(k) if i.frei => {
            let (bw, bh) = (i.w * tw, i.h * th);
            // measured by the whole picture, so that heads beside each other are alike, however broad the shoulders are
            let s = ((k.w / tw).min(k.h / bh) * foto_zoom() / FOTOZOOM_NORMAL).min(k.w / bw);
            let h = (bh * s).min(k.h);
            foto_form(t, Rect::new(i.x * tw, i.y * th, bw, h / s), Rect::new(k.x + (k.w - bw * s) / 2.0, k.y + k.h - h, bw * s, h), 0.0);
        }
        FotoArt::Frei(k) => { let g = k.w.min(k.h) - 16.0; foto_form(t, foto_ausschnitt(t, i.y), Rect::new(k.x + (k.w - g) / 2.0, k.y + k.h - g - 10.0, g, g), g * 0.09); }
    }
}
/// The part `q` of a texture in `r` with corners of the radius `eck` (half the width: a circle).
fn foto_form(t: &Texture2D, q: Rect, r: Rect, eck: f32) {
    let (tw, th) = (t.width(), t.height());
    let punkt = |x: f32, y: f32| macroquad::models::Vertex { position: vec3(x, y, 0.0), uv: vec2((q.x + (x - r.x) / r.w * q.w) / tw, (q.y + (y - r.y) / r.h * q.h) / th), color: [255, 255, 255, 255], normal: Vec4::ZERO };
    let mut v = vec![punkt(r.x + r.w / 2.0, r.y + r.h / 2.0)];
    let (l, o, re, u) = (r.x + eck, r.y + eck, r.x + r.w - eck, r.y + r.h - eck);
    for (k, (x, y)) in [(re, u), (l, u), (l, o), (re, o)].into_iter().enumerate() {
        for i in 0..=12 { let a = (k as f32 + i as f32 / 12.0) * std::f32::consts::FRAC_PI_2; v.push(punkt(x + a.cos() * eck, y + a.sin() * eck)); }
    }
    let n = v.len() as u16 - 1;
    let indices: Vec<u16> = (1..=n).flat_map(|i| [0, i, i % n + 1]).collect();
    draw_mesh(&macroquad::models::Mesh { vertices: v, indices, texture: Some(t.clone()) });
}
/// The part of a photo that is shown: a square of the picture's width divided by the zoom, in the middle, starting
/// a little above the top of its content (so the hair stays in and the empty space above a miniface goes); at zoom
/// 1.0 the whole picture as before. Works for any miniface pack: the top comes from the picture itself.
fn foto_ausschnitt(t: &Texture2D, oben: f32) -> Rect {
    let (w, h) = (t.width(), t.height());
    let s = w.min(h) / foto_zoom();
    let y = (oben * h - s * 0.06).clamp(0.0, (h - s).max(0.0));
    Rect::new((w - s) / 2.0, y, s, s)
}
/// A photo texture and what it shows.
pub fn foto_aus(b: &[u8]) -> Option<Foto> {
    let i = Image::from_file_with_format(b, None).ok()?;
    let inhalt = foto_inhalt(i.width as usize, i.height as usize, &i.bytes);
    let t = Texture2D::from_image(&i);
    t.set_filter(FilterMode::Linear);
    Some((t, inhalt))
}
pub fn foto_inhalt(w: usize, h: usize, rgba: &[u8]) -> Inhalt {
    let da = |x: usize, y: usize| rgba.get((y * w + x) * 4 + 3).is_some_and(|a| *a > 40);
    let (mut l, mut o, mut r, mut u) = (w, h, 0, 0);
    for y in 0..h { for x in 0..w { if da(x, y) { l = l.min(x); r = r.max(x + 1); o = o.min(y); u = y + 1; } } }
    if u == 0 { return GANZ; }
    // beside a head, in the upper half of what is visible, the outer eighths are mostly empty; a round picture is not
    let (rand, halb) = ((w / 8).max(1), ((u - o) / 2).max(1));
    let leer = |s: usize| (o..o + halb).map(|y| (s..s + rand).filter(|&x| !da(x, y)).count()).sum::<usize>() as f32 >= 0.6 * (rand * halb) as f32;
    let teil = |a: usize, g: usize| a as f32 / g as f32;
    Inhalt { x: teil(l, w), y: teil(o, h), w: teil(r - l, w), h: teil(u - o, h), frei: leer(0) && leer(w - rand) }
}
#[cfg(test)]
mod foto_tests {
    use super::foto_inhalt;
    /// The visible box of a miniface, and what counts as a cut-out: not an opaque, a round or an empty picture.
    #[test]
    fn inhalt_aus_alpha() {
        let bild = |da: &dyn Fn(i32, i32) -> bool| { let mut px = vec![0u8; 32 * 32 * 4]; for y in 0..32 { for x in 0..32 { if da(x, y) { px[((y * 32 + x) * 4 + 3) as usize] = 255; } } } foto_inhalt(32, 32, &px) };
        // a head with shoulders over the whole width, four empty rows above it
        let kopf = bild(&|x, y| y >= 24 || (y >= 4 && (10..22).contains(&x)));
        assert_eq!((kopf.x, kopf.y, kopf.w, kopf.h, kopf.frei), (0.0, 0.125, 1.0, 0.875, true));
        assert!(!bild(&|_, _| true).frei);
        assert!(!bild(&|x, y| (x - 16).pow(2) + (y - 16).pow(2) < 256).frei, "a round picture");
        assert_eq!(bild(&|_, _| false), super::GANZ);
    }
}
/// A picture from a world folder; a broken file gives None (then the next source) instead of a crash.
fn png_tex(b: &[u8]) -> Option<Texture2D> { let i = Image::from_file_with_format(b, None).ok()?; let t = Texture2D::from_image(&i); t.set_filter(FilterMode::Linear); Some(t) }
/// The crest files shipped with the game: the original crests (assets/wappen, not in the public version), then our own
/// drawn ones (assets/wappen_eigen, 800 clubs), each next to the working folder or the program.
fn wappen_pfade(id: u32) -> Vec<std::path::PathBuf> {
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
    [crate::id("wappen"), "wappen_eigen"].iter().flat_map(|d| [std::path::PathBuf::from(format!("assets/{d}/{id}.png")), exe.join(format!("../../assets/{d}/{id}.png")), exe.join(format!("assets/{d}/{id}.png"))]).collect()
}
fn load_crest(welt: Option<Vec<u8>>, id: u32) -> Option<Texture2D> {
    // the world's own crest first (fl27::bilder_index), then assets/wappen and wappen_eigen, then the drawn crest (caller)
    if let Some(t) = welt.and_then(|b| png_tex(&b)) { return Some(t); }
    let home = std::env::var("HOME").unwrap_or_default();
    let mut cands = wappen_pfade(id);
    cands.push(std::path::PathBuf::from(format!("{home}/.cache/fl-world/bilder/verein/{id}.png")));
    let bytes = cands.iter().find_map(|p| std::fs::read(p).ok())?;
    let t = Texture2D::from_file_with_format(&bytes, None);
    t.set_filter(FilterMode::Linear);
    Some(t)
}
/// Horizontal gradient (left colour to right colour).
pub fn gradient_h(x: f32, y: f32, w: f32, h: f32, a: Color, b: Color) {
    let n = 24;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let c = Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t);
        draw_rectangle(x + w * i as f32 / n as f32, y, w / n as f32 + 0.5, h, c);
    }
}
/// The same from top (a) to bottom (b).
pub fn gradient_v(x: f32, y: f32, w: f32, h: f32, a: Color, b: Color) {
    let n = 24;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let c = Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t);
        draw_rectangle(x, y + h * i as f32 / n as f32, w, h / n as f32 + 0.5, c);
    }
}
pub fn rrect_line(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) { rrect_rand(x, y, w, h, r, 1.0, c); }
/// The outline of a rounded box, `d` thick, inside the box.
pub fn rrect_rand(x: f32, y: f32, w: f32, h: f32, r: f32, d: f32, c: Color) {
    let r = r.min(w / 2.0).min(h / 2.0).max(d);
    draw_rectangle(x + r, y, w - 2.0 * r, d, c);
    draw_rectangle(x + r, y + h - d, w - 2.0 * r, d, c);
    draw_rectangle(x, y + r, d, h - 2.0 * r, c);
    draw_rectangle(x + w - d, y + r, d, h - 2.0 * r, c);
    for (cx, cy, a0) in [(x + r, y + r, 180.0f32), (x + w - r, y + r, 270.0), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0)] {
        for i in 0..8 {
            let (a, b) = ((a0 + 90.0 * i as f32 / 8.0).to_radians(), (a0 + 90.0 * (i + 1) as f32 / 8.0).to_radians());
            let p = |w: f32, r: f32| vec2(cx + w.cos() * r, cy + w.sin() * r);
            draw_triangle(p(a, r), p(b, r), p(a, r - d), c);
            draw_triangle(p(b, r), p(b, r - d), p(a, r - d), c);
        }
    }
}
/// A round line of thickness `d` inside radius `r`, the first `teil` (0–1) of it, clockwise from the top.
pub fn ring(cx: f32, cy: f32, r: f32, d: f32, teil: f32, c: Color) {
    let n = (72.0 * teil).ceil().max(1.0) as usize;
    let p = |i: usize, r: f32| { let w = (i as f32 / n as f32 * teil - 0.25) * std::f32::consts::TAU; vec2(cx + w.cos() * r, cy + w.sin() * r) };
    for i in 0..n { draw_triangle(p(i, r), p(i + 1, r), p(i, r - d), c); draw_triangle(p(i + 1, r), p(i + 1, r - d), p(i, r - d), c); }
}
/// A sheet over the whole page (a click anywhere on it): no place for the frame.
pub fn fokus_blatt(o: &Rect) -> bool { o.w >= 900.0 && o.h >= 90.0 }
/// Keys and mouse buttons, pressed for real or by the controller (controller.rs). Like draw_circle they take the place of
/// macroquad's in every page.
/// Nothing for what lies behind a window (`Ui::eingabe_sperren`).
pub fn is_key_pressed(k: KeyCode) -> bool { !gesperrt() && (macroquad::input::is_key_pressed(k) || crate::controller::taste_nehmen(k)) }
pub fn is_mouse_button_pressed(b: MouseButton) -> bool { !gesperrt() && (macroquad::input::is_mouse_button_pressed(b) || crate::controller::knopf_neu(b)) }
pub fn is_mouse_button_down(b: MouseButton) -> bool { !gesperrt() && (macroquad::input::is_mouse_button_down(b) || b == MouseButton::Left && crate::controller::maus().unten) }
pub fn is_mouse_button_released(b: MouseButton) -> bool { !gesperrt() && (macroquad::input::is_mouse_button_released(b) || b == MouseButton::Left && crate::controller::maus().los) }
thread_local! { static SPERRE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// Is what is drawn now behind a window?
pub fn gesperrt() -> bool { SPERRE.with(|s| s.get()) }
fn sperre_setzen(an: bool) -> bool { SPERRE.with(|s| s.replace(an)) }
/// The frame's input, kept for the window while the page behind it is drawn.
pub struct Eingabe { maus: Vec2, clicked: bool, wheel: f32, typed: Vec<char>, key_back: bool, key_enter: bool, tasten_klick: bool, vorher: bool }
/// The clickable place next in direction `d` (a unit vector) from `von`: the nearest one, places in line first.
pub fn fokus_naechster(orte: &[Rect], von: Rect, d: Vec2) -> Option<Rect> {
    let v = von.center();
    // the gap between two spans (0 when they overlap)
    let luecke = |a0: f32, a1: f32, b0: f32, b1: f32| (b0 - a1).max(a0 - b1).max(0.0);
    orte.iter().filter(|o| !fokus_blatt(o) && !o.contains(v)).filter_map(|o| {
        let vor = (o.center() - v).dot(d);
        if vor <= 2.0 { return None; }
        let (l, q) = if d.x != 0.0 { (luecke(von.x, von.x + von.w, o.x, o.x + o.w), luecke(von.y, von.y + von.h, o.y, o.y + o.h)) } else { (luecke(von.y, von.y + von.h, o.y, o.y + o.h), luecke(von.x, von.x + von.w, o.x, o.x + o.w)) };
        // to the side, the same row wins over the row above or below, even across a wide gap
        let zeile = if d.x != 0.0 && q > 0.0 { 300.0 } else { 0.0 };
        Some((l + 0.05 * vor + 3.0 * q + zeile, *o))
    }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
}
/// Circles with as many corners as their size needs: macroquad's own have 20, which shows from about 30 units on.
/// They take the place of macroquad's in every page.
pub fn draw_circle(x: f32, y: f32, r: f32, c: Color) { draw_poly(x, y, ecken(r), r, 0.0, c); }
pub fn draw_circle_lines(x: f32, y: f32, r: f32, d: f32, c: Color) { draw_poly_lines(x, y, ecken(r), r, 0.0, d, c); }
fn ecken(r: f32) -> u8 { (20.0 + r).min(120.0) as u8 }
/// Yellow, white and other light colours: darkened they turn olive or grey, so their stage is black with a coloured edge.
pub fn zu_hell(c: Color) -> bool { kontrast(c, WHITE) < 2.0 }
/// Black and dark grey: like white a colour of its own, with the same dark stage and a light edge.
pub fn schwarz(c: Color) -> bool { !hat_ton(c) && kontrast(c, BLACK) < 2.0 }
/// farbig() for a drawing colour.
pub fn hat_ton(c: Color) -> bool { let k = |x: f32| (x * 255.0).round() as u8; farbig(u32::from_be_bytes([0, k(c.r), k(c.g), k(c.b)])) }
/// A club's colour as a stage: dark enough for white text.
pub fn buehnen_farbe(c: Color) -> Color { if zu_hell(c) || schwarz(c) { hex(0x26272b) } else { lesbar(c, WHITE, 4.5) } }
/// A stage in the club colour `farbe`: a glow from the top right running to dark (dark theme), flat (light), black with a
/// coloured edge (OLED). White text reads on all three. Returns the upper side of its
/// lower edge, where a cut-out photo stands.
pub fn buehne(r: Rect, farbe: Color) -> f32 { buehne_kante(r, farbe, true) }
/// `mit`: a light or black club's bright edge. Without it where two clubs' stages stand side by side: only one would have it.
pub fn buehne_kante(r: Rect, farbe: Color, mit: bool) -> f32 {
    let f = buehnen_farbe(farbe);
    // the edge of a light colour, white for black
    let kante = |h: f32| if mit && (zu_hell(farbe) || schwarz(farbe)) { draw_rectangle(r.x, r.y + r.h - h, r.w, h, if schwarz(farbe) { hex(0xe4e4e4) } else { farbe }); r.y + r.h - h } else { r.y + r.h };
    if Theme::oled() { draw_rectangle(r.x, r.y, r.w, r.h, BLACK); draw_rectangle(r.x, r.y + r.h - 3.0, r.w, 3.0, lesbar(farbe, BLACK, 2.0)); return r.y + r.h - 3.0; }
    if !Theme::dark() { draw_rectangle(r.x, r.y, r.w, r.h, f); return kante(5.0); }
    let ton = |k: f32| Color::new(f.r * k, f.g * k, f.b * k, 1.0);
    let (a, b, c) = (ton(1.0), ton(0.67), ton(0.26));
    verlauf(r, |x, y| {
        let t = (((x - 0.72) / 1.2).powi(2) + ((y + 0.2) / 1.5).powi(2)).sqrt().min(1.0);
        if t < 0.38 { misch(a, b, t / 0.38) } else { misch(b, c, (t - 0.38) / 0.62) }
    });
    kante(5.0)
}
fn misch(a: Color, b: Color, t: f32) -> Color { Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t) }
/// A gradient over `r`: `ton` gives the colour at a place in it (0 … 1 across and down), worked out on a grid.
fn verlauf(r: Rect, ton: impl Fn(f32, f32) -> Color) {
    let (nx, ny) = (32u16, 20u16);
    let mut ecken = vec![];
    for j in 0..=ny { for i in 0..=nx {
        let (x, y) = (i as f32 / nx as f32, j as f32 / ny as f32);
        ecken.push(macroquad::models::Vertex { position: vec3(r.x + x * r.w, r.y + y * r.h, 0.0), uv: Vec2::ZERO, color: ton(x, y).into(), normal: Vec4::ZERO });
    } }
    let z = nx + 1;
    let indices = (0..ny).flat_map(|j| (0..nx).flat_map(move |i| { let p = j * z + i; [p, p + 1, p + z, p + 1, p + z + 1, p + z] })).collect();
    draw_mesh(&macroquad::models::Mesh { vertices: ecken, indices, texture: None });
}
/// The stage of a player who stands in 3D at its left end (figur.rs), his column `spalte` wide and reaching down to
/// `unten`: he belongs to the page, not to a box. Light theme: page ground behind him, the colour begins with a slanted edge; dark: it fades in
/// from him and glows round him; OLED: black with the coloured edge beside him.
pub fn buehne_figur(r: Rect, spalte: f32, unten: f32, farbe: Color) {
    let f = buehnen_farbe(farbe);
    let (oben, fuss) = (r.x + spalte - 12.0, r.x + spalte - 76.0); // where the slanted edge starts and ends
    let kante = |h: f32, c: Color| draw_rectangle(fuss, r.y + r.h - h, r.x + r.w - fuss, h, c);
    // light and black clubs: as on the other stage
    let rand = (zu_hell(farbe) || schwarz(farbe)).then(|| if schwarz(farbe) { hex(0xe4e4e4) } else { farbe });
    if Theme::oled() { draw_rectangle(r.x, r.y, r.w, r.h, BLACK); kante(3.0, lesbar(farbe, BLACK, 2.0)); return; }
    let schein = Rect::new(r.x, r.y, 900.0, unten - r.y);
    // the distance from the middle of the glow, behind his head: 1 at its end
    let weite = |x: f32, y: f32, mx: f32, b: f32| (((x * schein.w - mx) / b).powi(2) + ((y * schein.h - 330.0) / 560.0).powi(2)).sqrt().min(1.0);
    if !Theme::dark() {
        verlauf(schein, |x, y| alpha(WHITE, 1.0 - weite(x, y, 270.0, 420.0)));
        draw_triangle(vec2(oben, r.y), vec2(oben, r.y + r.h), vec2(fuss, r.y + r.h), f);
        draw_rectangle(oben, r.y, r.x + r.w - oben, r.h, f);
    } else {
        let ton = |k: f32, a: f32| Color::new(f.r * k, f.g * k, f.b * k, a);
        verlauf(schein, |x, y| { let t = weite(x, y, 260.0, 430.0); if t < 0.45 { misch(ton(0.78, 0.93), ton(0.5, 0.6), t / 0.45) } else { misch(ton(0.5, 0.6), ton(0.5, 0.0), (t - 0.45) / 0.55) } });
        verlauf(r, |x, _| { let x = x * r.w; if x < 560.0 { misch(ton(0.78, 0.0), ton(0.78, 0.73), ((x - 200.0) / 360.0).max(0.0)) } else { misch(ton(0.78, 0.73), ton(1.0, 1.0), ((x - 560.0) / 340.0).min(1.0)) } });
    }
    if let Some(c) = rand { kante(5.0, c); }
}
/// Button ground on a stage.
pub fn buehnen_knopf() -> Color { if Theme::oled() { hex(0x1c1c1c) } else if Theme::dark() { Color::new(0.0, 0.0, 0.0, 0.42) } else { Color::new(0.1, 0.0, 0.05, 0.5) } }
/// What a club wears: shirt and sleeve colour, and the pattern of a striped, halved or hooped shirt.
#[derive(Clone)]
pub struct Hemd { pub farbe: Color, pub aermel: Color, pub muster: Option<std::sync::Arc<crate::trikots::Muster>> }
/// A shirt with its number (0: none) in `r` (drawn in a 200 × 210 box): body, sleeves, collar; with `name` above the number.
pub fn trikot_nr(ui: &Ui, r: Rect, hemd: &Hemd, nr: u8, name: &str) { crate::schriften::mit(None, || trikot_zeichnen(ui, r, hemd, nr, name)) }
fn trikot_zeichnen(ui: &Ui, r: Rect, hemd: &Hemd, nr: u8, name: &str) {
    let (x0, y0, k) = trikot_form(r, hemd.farbe, hemd.aermel);
    let (ny, ng) = if name.is_empty() { (140.0, 96.0) } else { (146.0, 92.0) };
    let zahl = nr.to_string();
    let mut auf = on(hemd.farbe);
    let mut auf_nr = auf;
    let mut rand = None;
    if let Some(m) = &hemd.muster {
        trikot_muster(x0, y0, k, m, hemd.aermel);
        // the number stands on a plain patch as on the real shirt, unless one wide band carries it already
        let am_besten = |c: &Color| kontrast(*c, WHITE).max(kontrast(*c, hex(0x101010)));
        let breit = m.baender.iter().find(|b| !m.quer && m.schraeg == 0.0 && b.0 <= 0.27 && b.1 >= 0.73);
        let grund = if let Some(b) = breit { hex(b.2) } else if m.schraeg != 0.0 { hex(m.baender[0].2) } else { m.baender.iter().map(|b| hex(b.2)).max_by(|a, b| am_besten(a).total_cmp(&am_besten(b))).unwrap_or(hemd.farbe) };
        if breit.is_none() && nr > 0 {
            let b = ui.measure_title(&zahl, ng * k) + 14.0 * k;
            rrect(x0 + 100.0 * k - b / 2.0, y0 + (ny - 0.76 * ng) * k, b, 0.84 * ng * k, 7.0 * k, grund);
        }
        auf_nr = on(grund);
        // white or black, whichever reads better on the worse of the two colours; an edge where neither does (black and white)
        let lesen = |c: Color| m.baender.iter().map(|b| kontrast(c, hex(b.2))).fold(f32::MAX, f32::min);
        let (w, s) = (WHITE, hex(0x101010));
        auf = if lesen(w) >= lesen(s) { w } else { s };
        if lesen(auf) < 4.5 { rand = Some(if auf == w { s } else { w }); }
    }
    if nr > 0 { ui.title_center(&zahl, x0 + 100.0 * k, y0 + ny * k, ng * k, auf_nr); }
    let schrift = |s: &str, y: f32, g: f32| {
        if let Some(f) = rand { let d = (g * 0.05).max(1.0); for (dx, dy) in [(-d, 0.0), (d, 0.0), (0.0, -d), (0.0, d), (-d, -d), (d, d), (-d, d), (d, -d)] { ui.title_center(s, x0 + 100.0 * k + dx, y + dy, g, f); } }
        ui.title_center(s, x0 + 100.0 * k, y, g, auf);
    };
    if !name.is_empty() {
        let n = name.to_uppercase();
        let g = (22.0 * k * (92.0 * k / ui.measure_title(&n, 22.0 * k).max(1.0)).min(1.0)).max(6.0);
        schrift(&n, y0 + 60.0 * k, g);
    }
}
/// The shirt on a club stage, with a white edge: its own colour is often the stage's.
pub fn trikot_buehne(ui: &Ui, r: Rect, hemd: &Hemd, nr: u8, name: &str) {
    trikot_form(Rect::new(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0), alpha(WHITE, 0.9), alpha(WHITE, 0.9));
    trikot_nr(ui, r, hemd, nr, name);
}
/// The bands of a pattern over the body of `trikot_form`, following its outline.
fn trikot_muster(x0: f32, y0: f32, k: f32, m: &crate::trikots::Muster, kragen: Color) {
    let p = |x: f32, y: f32| vec2(x0 + x * k, y0 + y * k);
    let bogen = |t: f32, tief: f32| tief * 4.0 * t * (1.0 - t);
    // the upper edge: shoulder, collar, shoulder
    let oben = |x: f32| if x < 62.0 { 28.0 - 14.0 * (x - 42.0) / 20.0 } else if x > 138.0 { 14.0 + 14.0 * (x - 138.0) / 20.0 } else { 14.0 + bogen((x - 62.0) / 76.0, 9.0) };
    // u: 0 left, 1 right; v: 0 the upper edge, 1 the hem
    let punkt = |u: f32, v: f32| { let (xo, xu) = (42.0 + 116.0 * u, 46.0 + 108.0 * u); let (yo, yu) = (oben(xo), 204.0 + bogen(u, 6.0)); p(xo + (xu - xo) * v, yo + (yu - yo) * v) };
    let spalte = |a: f32, b: f32, von: f32, bis: f32, c: Color| {
        let (lo, ro, lu, ru) = (punkt(a, von), punkt(b, von), punkt(a, bis), punkt(b, bis));
        draw_triangle(lo, ro, lu, c);
        draw_triangle(ro, ru, lu, c);
    };
    for &(a, b, f) in &m.baender {
        const N: usize = 24;
        // a sash: row by row, each a little further to the side, cut off at the shirt's edge
        if m.schraeg != 0.0 {
            for i in 0..N {
                let (v, w) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
                let u = |x: f32, v: f32| (x + m.schraeg * (v - 0.5)).clamp(0.0, 1.0);
                let (lo, ro, lu, ru) = (punkt(u(a, v), v), punkt(u(b, v), v), punkt(u(a, w), w), punkt(u(b, w), w));
                draw_triangle(lo, ro, lu, hex(f));
                draw_triangle(ro, ru, lu, hex(f));
            }
            continue;
        }
        if m.quer { for i in 0..N { spalte(i as f32 / N as f32, (i + 1) as f32 / N as f32, a, b, hex(f)); } continue; }
        let mut u = a;
        while u < b - 1e-4 { let n = (u + 1.0 / N as f32).min(b); spalte(u, n, 0.0, 1.0, hex(f)); u = n; }
    }
    for i in 0..8 { let q = |i: usize| { let x = 62.0 + 76.0 * i as f32 / 8.0; p(x, oben(x)) }; let (a, b) = (q(i), q(i + 1)); draw_line(a.x, a.y, b.x, b.y, 6.0 * k, kragen); }
}
/// The shirt alone; returns its left upper corner and scale.
pub fn trikot_form(r: Rect, farbe: Color, aermel: Color) -> (f32, f32, f32) {
    let k = (r.w / 200.0).min(r.h / 210.0);
    let (x0, y0) = (r.x + (r.w - 200.0 * k) / 2.0, r.y + (r.h - 210.0 * k) / 2.0);
    let p = |x: f32, y: f32| vec2(x0 + x * k, y0 + y * k);
    let faecher = |m: Vec2, e: &[Vec2], c: Color| for i in 0..e.len() { draw_triangle(m, e[i], e[(i + 1) % e.len()], c); };
    let bogen = |a: (f32, f32), b: (f32, f32), tief: f32| (0..=8).map(move |i| { let t = i as f32 / 8.0; (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + tief * 4.0 * t * (1.0 - t)) });
    for s in [false, true] {
        let m = |x: f32, y: f32| p(if s { 200.0 - x } else { x }, y);
        faecher(m(38.0, 58.0), &[m(64.0, 13.0), m(18.0, 34.0), m(2.0, 84.0), m(34.0, 96.0), m(47.0, 70.0)], aermel);
    }
    let kragen: Vec<Vec2> = bogen((62.0, 14.0), (138.0, 14.0), 9.0).map(|(x, y)| p(x, y)).collect();
    let mut leib = kragen.clone();
    leib.extend([p(158.0, 28.0), p(154.0, 204.0)]);
    leib.extend(bogen((154.0, 204.0), (46.0, 204.0), 6.0).map(|(x, y)| p(x, y)));
    leib.push(p(42.0, 28.0));
    faecher(p(100.0, 110.0), &leib, farbe);
    for w in kragen.windows(2) { draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 6.0 * k, aermel); }
    (x0, y0, k)
}

#[cfg(test)]
mod farb_tests {
    /// Fabian 25.11.: no character the fonts lack reaches the screen.
    #[test]
    fn zeichen_ersetzt() {
        assert_eq!(super::zeichen("45 → 48"), "45 » 48");
        assert_eq!(super::zeichen("Feuer 🔥"), "Feuer");
        assert!(matches!(super::zeichen("normal – €"), std::borrow::Cow::Borrowed(_)));
        assert_eq!(super::zeichen("● Saison ◀ ▶"), "• Saison ‹ ›");
        assert_eq!(super::zeichen("ΈΞΙ ΜΕΤΑΓΡΑΦΈΣ → Ήχος Ό,τι"), "ΕΞΙ ΜΕΤΑΓΡΑΦΕΣ » Ήχος Ό,τι"); // roh
    }
    /// Fabian 04.12.: boxes in the tactics menu. Every character of every text of every language is one the font has, one
    /// `zeichen` replaces, a line break, or an emoji (left out on purpose): a new one fails here before it is a box.
    #[test]
    fn alle_texte_mit_glyphen() {
        let g = super::glyphen();
        assert!(g.contains(&('ä' as u32)) && g.contains(&('€' as u32)) && g.contains(&('·' as u32)) && !g.contains(&('→' as u32)), "cmap gelesen");
        let ersetzt = "→←⌫✓▲▼↔►▶◀●▮✗♪★⏳"; // roh
        let mut dateien = vec![];
        let mut ordner = vec![std::path::PathBuf::from("assets/texte"), std::path::PathBuf::from("assets/inhalt")]; // roh
        while let Some(o) = ordner.pop() {
            for e in std::fs::read_dir(&o).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() { ordner.push(p); } else if p.extension().is_some_and(|x| x == "json") { dateien.push(p); } // roh
            }
        }
        assert!(dateien.len() > 10);
        let mut schlecht = vec![];
        for p in dateien {
            let t = std::fs::read_to_string(&p).unwrap();
            for c in t.chars() {
                if c as u32 >= 0x1F000 || c < ' ' || g.contains(&(c as u32)) || ersetzt.contains(c) { continue; }
                schlecht.push(format!("{} U+{:04X} {c}", p.display(), c as u32)); // roh
            }
        }
        schlecht.dedup();
        assert!(schlecht.is_empty(), "Zeichen ohne Glyphe: {schlecht:?}");
    }
    use super::*;

    /// Fabian 01.12.: every German label was drawn in the attack's red, only the codes had their colour.
    #[test]
    fn positionsfarbe_auch_fuer_anzeige() {
        for p in crate::pesdb::POS { assert_eq!(Theme::teil(p), Theme::teil(crate::world::pos_de(p)), "{p}"); }
        // every language: a label is never another position's code or label (the colour lookup would mix them up)
        for l in crate::inhalt::SPRACHEN { for (i, p) in crate::pesdb::POS.iter().enumerate() {
            let k = crate::world::pos_in(p, l);
            assert!(k != "?" && k.chars().count() <= 3, "{p} {k}");
            assert!(crate::pesdb::POS.iter().enumerate().all(|(j, q)| i == j || (crate::world::pos_in(q, l) != k && *q != k)), "{p} {k}");
        } }
        assert_eq!(crate::world::pos_in("DMF", crate::inhalt::Sprache::Fr), "MDF"); // roh
        assert_eq!(crate::world::pos_in("LB", crate::inhalt::Sprache::Fr), "ARG"); // roh
        assert_ne!(Theme::teil("IV"), Theme::teil("ST")); // roh
        assert_ne!(Theme::teil("TW"), Theme::teil("OM")); // roh
    }

    fn bild(px: &[(u8, u8, u8, u8)], n: usize) -> Vec<u8> { px.iter().flat_map(|&(r, g, b, a)| std::iter::repeat([r, g, b, a]).take(n)).flatten().collect() }

    #[test]
    fn hauptfarbe_aus_dem_wappen() {
        // red crest with white and black parts and a transparent border: red wins
        let rot = bild(&[(220, 20, 40, 255), (255, 255, 255, 255), (0, 0, 0, 255), (0, 90, 200, 0)], 100);
        let f = hauptfarbe(&rot).unwrap();
        assert!(f >> 16 > 180 && (f >> 8) & 0xff < 60, "{f:06x}");
        // yellow with a little black (Dortmund-like)
        let gelb = bild(&[(253, 225, 0, 255), (0, 0, 0, 255)], 100);
        let g = hauptfarbe(&gelb).unwrap();
        assert!(g >> 16 > 200 && (g >> 8) & 0xff > 180 && g & 0xff < 60, "{g:06x}");
        // only grey, white and black: no colour, the caller falls back
        assert!(hauptfarbe(&bild(&[(128, 128, 128, 255), (255, 255, 255, 255), (10, 10, 10, 255)], 100)).is_none());
    }

    /// Kai 23.12.: the mouse's side buttons page like the arrows; nothing while typing or with an open list.
    #[test]
    fn seitentasten_der_maus() {
        assert_eq!(seitentaste_aus(true, false, false), Some(false));
        assert_eq!(seitentaste_aus(false, true, false), Some(true));
        for x in [(false, false, false), (true, true, false), (true, false, true), (false, true, true)] { assert_eq!(seitentaste_aus(x.0, x.1, x.2), None); }
    }
    /// Escape for an open window went to the page behind it, because whoever asks first takes it.
    #[test]
    fn hinter_einem_fenster_kommt_nichts_an() {
        crate::controller::taste_druecken(KeyCode::Escape);
        let vorher = sperre_setzen(true);
        assert!(!is_key_pressed(KeyCode::Escape) && !crate::controller::taste_nehmen(KeyCode::Escape));
        for b in [MouseButton::Left, MouseButton::Right] { assert!(!is_mouse_button_pressed(b) && !is_mouse_button_down(b) && !is_mouse_button_released(b)); }
        sperre_setzen(vorher);
        assert!(crate::controller::taste_nehmen(KeyCode::Escape), "the window still gets it");
    }
    /// Fabian 26.12.: normal, 70-79, 80-89, 90 and more; a range or an unknown value gives nothing away.
    #[test]
    fn farben_der_spielerwerte() {
        for (v, s) in [(40.0, 0), (69.0, 0), (69.4, 0), (69.6, 1), (70.0, 1), (79.0, 1), (80.0, 2), (89.0, 2), (90.0, 3), (99.0, 3), (f32::NAN, 0)] { assert_eq!(wert_stufe(v), s, "{v}"); }
        for thema in 0..3 {
            Theme::set(thema, 0xd4152f, 0x38bdf8);
            let f = Theme::wert_farben();
            for (i, x) in f.iter().enumerate() {
                for g in [Theme::grund(), Theme::flaeche(), Theme::erhoehung()] { assert!(kontrast(*x, g) >= 4.5, "{thema} {i}: {}", kontrast(*x, g)); }
                assert!(*x != Theme::problem() && f[..i].iter().all(|y| y != x), "{thema} {i}");
            }
            assert_eq!((Theme::wert_spanne((81.0, 88.0)), Theme::wert_spanne((78.0, 82.0)), Theme::wert_spanne((85.0, 85.0))), (f[2], f[0], f[2]));
        }
        Theme::set(0, 0xd4152f, 0x38bdf8);
    }
    #[test]
    fn akzent_bleibt_lesbar() {
        let hell = hex(0xf6f3ee);
        let dunkel = hex(0x0f1218);
        for f in [0xfde100u32, 0x000080, 0xd4152f, 0x38bdf8, 0x00ff00] {
            assert!(kontrast(lesbar(hex(f), hell, 3.0), hell) >= 3.0, "{f:06x} hell");
            assert!(kontrast(lesbar(hex(f), dunkel, 3.0), dunkel) >= 3.0, "{f:06x} dunkel");
            let a = lesbar(hex(f), hell, 3.0);
            assert!(kontrast(on(a), a) >= 4.5 || kontrast(on(a), a) >= 3.0, "Schrift auf dem Akzent");
        }
    }
}

/// Skin step 1 (fair) … 6 (very dark) of an appearance record as a drawing colour (the pass photo's tones).
pub fn haut_farbe(stufe: u8) -> Color { let f = crate::passfoto::haut_stufe(stufe); Color::from_rgba(f[0], f[1], f[2], 255) }
/// The game's 6-bit hair RGB as a drawing colour (the pass photo's tones).
pub fn haar_farbe(rgb: [u8; 3]) -> Color { let f = crate::passfoto::haar_rgb(rgb[0], rgb[1], rgb[2]); Color::from_rgba(f[0], f[1], f[2], 255) }
#[cfg(test)]
mod fokus_tests {
    use macroquad::prelude::*;
    /// The arrow keys go to the neighbour in that direction, a place in line before a nearer one off to the side.
    #[test]
    fn naechster_in_richtung() {
        let o = [Rect::new(0.0, 0.0, 40.0, 20.0), Rect::new(60.0, 0.0, 40.0, 20.0), Rect::new(0.0, 40.0, 40.0, 20.0), Rect::new(50.0, 24.0, 10.0, 10.0)];
        let f = |i: usize, x: f32, y: f32| super::fokus_naechster(&o, o[i], vec2(x, y));
        assert_eq!(f(0, 1.0, 0.0), Some(o[1]));
        assert_eq!(f(0, 0.0, 1.0), Some(o[2]));
        assert_eq!(f(2, 0.0, -1.0), Some(o[0]));
        assert_eq!(f(0, -1.0, 0.0), None);
        // rows as wide as the page count, a sheet over the whole page does not
        let z = [Rect::new(0.0, 0.0, 1100.0, 42.0), Rect::new(0.0, 42.0, 1100.0, 42.0), Rect::new(0.0, 84.0, 1400.0, 900.0)];
        assert_eq!(super::fokus_naechster(&z, z[0], vec2(0.0, 1.0)), Some(z[1]));
        assert_eq!(super::fokus_naechster(&z, z[1], vec2(0.0, 1.0)), None);
        // the club page: right from the switch goes to the field far away in its row, not to the tab just below
        let k = [Rect::new(160.0, 50.0, 80.0, 28.0), Rect::new(420.0, 48.0, 200.0, 32.0), Rect::new(170.0, 84.0, 70.0, 28.0), Rect::new(250.0, 84.0, 70.0, 28.0)];
        assert_eq!(super::fokus_naechster(&k, k[0], vec2(1.0, 0.0)), Some(k[1]));
    }
}
