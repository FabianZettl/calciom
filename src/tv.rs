//! TV graphics over the running FL27: live table, goals on other grounds, match figures. CalcioM draws each picture and
//! writes it to a file, the ReShade add-on (addon/calciom-tv.cpp) shows it. No add-on in the game folder: nothing is written.
use crate::game::{Career, Wo};
use crate::livespiel::team_zahlen;
use crate::pages::{banner_mit, club_color, liga_zonen, seite_wappen, tabellen_zone, wo_look, zone_farbe, Look, Nebenher, Seite, View};
use crate::ui::*;
use macroquad::prelude::*;

const ADDON: &str = "calciom-tv.addon64"; // roh
/// Pictures are drawn at twice their size and averaged down (smooth corners and text).
const S: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Art { Tor(usize), Tabelle, Zahlen, Herausragend(usize), Zuschauer }
/// What was shown in this match: the match, its last minute, goals elsewhere already announced, waiting pictures, free from.
#[derive(Default)]
pub struct Stand { spiel: Option<(u32, usize, usize)>, minute: u32, tore: usize, warten: std::collections::VecDeque<Art>, frei: f64,
    /// Standout cards: last minute looked at, who was above a threshold then, cards shown, no live card before this minute.
    h_min: Option<u32>, drueber: Vec<usize>, gezeigt: Vec<usize>, live_ab: u32,
    /// The full-time round was due by the minute; else the cards of the read-back result wait here (`abpfiff`).
    ende_da: bool, abpfiff: std::collections::VecDeque<(crate::herausragend::Karte, usize, Wo)> }
impl Stand {
    /// The picture due now, if any. Whatever happened before the first look at this match stays quiet.
    fn naechstes(&mut self, spiel: (u32, usize, usize), minute: u32, tore: usize, tabelle: &[u32], zahlen: &[u32], zuschauer: &[u32], jetzt: f64) -> Option<Art> {
        if self.spiel != Some(spiel) { *self = Stand { spiel: Some(spiel), minute, tore, ..Default::default() }; }
        // goals first, in their order; of the rest one of each is enough
        let vorn = self.warten.iter().take_while(|a| matches!(a, Art::Tor(_))).count();
        for (i, k) in (self.tore..tore).enumerate() { self.warten.insert(vorn + i, Art::Tor(k)); }
        let neu = |l: &[u32]| l.iter().any(|&m| m > self.minute && m <= minute);
        let (t, z, zu) = (neu(tabelle), neu(zahlen), neu(zuschauer));
        for (an, art) in [(t, Art::Tabelle), (z, Art::Zahlen), (zu, Art::Zuschauer)] { if an && !self.warten.contains(&art) { self.warten.push_back(art); } }
        self.minute = self.minute.max(minute);
        self.tore = tore;
        if jetzt < self.frei { return None; }
        self.warten.pop_front()
    }
    /// Standout cards (herausragend.rs): at the minutes of the rule file the best `max`, in between a player newly above a
    /// threshold once, at most one every `abstand` minutes. `alle`: who is above now, best first. Call before `naechstes`.
    fn herausragend(&mut self, spiel: (u32, usize, usize), minute: u32, alle: &[usize], zeiten: &[u32], max: usize, abstand: Option<u32>) {
        if self.spiel != Some(spiel) { return; }
        let Some(vor) = self.h_min else { (self.h_min, self.drueber) = (Some(minute), alle.to_vec()); return };
        let zeigen = |s: &mut Self, p: usize| { if !s.warten.contains(&Art::Herausragend(p)) { s.warten.push_back(Art::Herausragend(p)); } s.gezeigt.push(p); };
        if zeiten.iter().any(|&m| m > vor && m <= minute) {
            for &p in alle.iter().take(max) { zeigen(self, p); }
            self.ende_da |= zeiten.iter().max().is_some_and(|&m| m <= minute);
        }
        else if let Some(ab) = abstand.filter(|_| minute >= self.live_ab) {
            if let Some(&p) = alle.iter().find(|p| !self.drueber.contains(p) && !self.gezeigt.contains(p)) { zeigen(self, p); self.live_ab = minute + ab; }
        }
        (self.h_min, self.drueber) = (Some(vor.max(minute)), alle.to_vec());
    }
}
thread_local! { static STAND: std::cell::RefCell<(Stand, u32)> = Default::default(); }

fn r(k: &str) -> f32 { crate::regeln::f("live_spiel", k) }
fn minuten(k: &str) -> Vec<u32> { minuten_aus("live_spiel", k) }
fn minuten_aus(d: &str, k: &str) -> Vec<u32> { crate::regeln::wert(d, k).as_array().map(|a| a.iter().filter_map(|x| x.as_u64()).map(|x| x as u32).collect()).unwrap_or_default() }

/// Is a ReShade that loads add-ons in the game folder? Only those builds export the registration.
fn reshade_da(spiel: &std::path::Path) -> bool {
    let suche = b"ReShadeRegisterAddon"; // roh
    ["dxgi.dll", "d3d11.dll"].iter().any(|n| std::fs::read(spiel.join(n)).is_ok_and(|b| b.windows(suche.len()).any(|w| w == suche))) // roh
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Einrichtung { Fehlt, Alt, Da }
/// What lies in the game folder: no add-on, another version than CalcioM's, or the same; and whether ReShade is there.
pub fn lage(spiel: &std::path::Path, assets: &std::path::Path) -> (Einrichtung, bool) {
    let e = match std::fs::read(spiel.join(ADDON)) { Err(_) => Einrichtung::Fehlt, Ok(b) if std::fs::read(assets.join("tv").join(ADDON)).is_ok_and(|v| v == b) => Einrichtung::Da, Ok(_) => Einrichtung::Alt }; // roh
    (e, reshade_da(spiel))
}
/// Copies the add-on into the game folder (an older one of ours is replaced).
pub fn einrichten(spiel: &std::path::Path, assets: &std::path::Path) -> Result<(), String> {
    let b = std::fs::read(assets.join("tv").join(ADDON)).map_err(|e| format!("{ADDON}: {e}"))?; // roh
    if !spiel.is_dir() { return Err(spiel.display().to_string()); }
    crate::fl27::atomic_write(&spiel.join(ADDON), &b)
}
/// Takes the add-on and the last picture out again; ReShade and everything else stays.
pub fn entfernen(spiel: &std::path::Path) -> Result<(), String> {
    let (a, o) = (spiel.join(ADDON), spiel.join("SiderAddons/content/calciom-tv")); // roh
    crate::fl27::wache(&a);
    std::fs::remove_file(&a).map_err(|e| format!("{}: {e}", a.display()))?;
    let _ = std::fs::remove_file(o.join("bild.bin")); // roh
    let _ = std::fs::remove_dir(&o); // only when empty
    Ok(())
}
thread_local! { static LAGE: std::cell::Cell<Option<(f64, Einrichtung, bool)>> = const { std::cell::Cell::new(None) }; }
/// Settings › Features: set up, update or take out the add-on. Returns the height used.
pub fn einstellung(ui: &mut Ui, v: &mut View, x: f32, y: f32, w: f32) -> f32 {
    let t = crate::inhalt::t;
    let (spiel, assets) = (crate::fl27::spielordner(), crate::game::fl27_assets());
    let jetzt = crate::ui::jetzt();
    // the folder is read every few seconds, not every frame
    let (e, reshade) = match LAGE.with(|l| l.get()) { Some((s, e, r)) if jetzt - s < 5.0 => (e, r), _ => { let (e, r) = lage(&spiel, &assets); LAGE.with(|l| l.set(Some((jetzt, e, r)))); (e, r) } };
    ui.text_semi(t("ui.tv.titel"), x, y + 14.0, 16.0, Theme::text());
    ui.paragraph(t("ui.tv.info"), x, y + 34.0, 12.0, w, Theme::text2());
    let k = Rect::new(x, y + 70.0, 240.0, 34.0);
    let mut tat = None;
    if v.fl27_laeuft { ui.text(t("ui.tv.fl27_laeuft"), k.x, k.y + 22.0, 14.0, Theme::achtung()); }
    else if e == Einrichtung::Da {
        ui.text(t("ui.tv.da"), k.x, k.y + 22.0, 14.0, Theme::gut());
        if ui.button(Rect::new(k.x + 420.0, k.y, 140.0, 34.0), t("ui.kifoto.entfernen"), false) { tat = Some((entfernen(&spiel), "ui.tv.entfernt")); } // roh
    } else if ui.button(k, t(if e == Einrichtung::Alt { "ui.tv.aktualisieren" } else { "ui.tv.einrichten" }), false) { tat = Some((einrichten(&spiel, &assets), "ui.tv.eingerichtet")); } // roh
    if !reshade { ui.paragraph(t("ui.tv.kein_reshade"), x, k.y + 52.0, 13.0, w, Theme::achtung()); }
    if let Some((r, s)) = tat {
        LAGE.with(|l| l.set(None));
        match r { Ok(()) => v.toast(t(s), true), Err(e) => v.toast(&crate::tf!("ui.tv.fehler", e), false) }
    }
    if reshade { 112.0 } else { 160.0 }
}

/// CalcioM saw the final whistle and took the result over (spieltag.rs): the full-time cards from that result, unless the
/// minute already brought them. They come while FL27 still shows the match's end.
pub fn abpfiff(c: &Career, wo: Wo) {
    let Some(res) = &c.last_result else { return };
    if !c.feature("tv") || !c.feature("herausragend") { return; } // roh
    STAND.with(|s| {
        let s = &mut s.borrow_mut().0;
        if s.ende_da { return; }
        s.ende_da = true;
        s.abpfiff = crate::herausragend::auswahl(&crate::herausragend::aus_ergebnis(res)).into_iter().map(|k| { let klub = [res.h, res.a][k.seite as usize]; (k, klub, wo) }).collect();
    });
}

/// Writes a picture for the add-on; the next one waits until this one is gone.
fn ausgeben(s: &mut Stand, nr: &mut u32, ziel: &std::path::Path, bild: &image::RgbaImage, sek: f32, platz: u32, jetzt: f64) {
    *nr += 1;
    // written whole and renamed, so the game never reads half a picture
    match crate::fl27::atomic_write(ziel, &datei(bild, *nr, (sek * 1000.0) as u32, platz)) {
        Ok(()) => s.frei = jetzt + sek as f64 + 1.0,
        // one line in the log, next try with the next picture
        Err(e) => { s.frei = jetzt + 10.0; crate::fl27::log(&format!("TV: {e}")); } // roh
    }
}

/// Once per frame, before anything else is drawn (a render target can't be cleared in the middle of a page).
/// CALCIOM_TV=<file> with CALCIOM_TV_ART=<tabelle|zahlen|tor|herausragend|zuschauer>: the preview match's picture into that file, for checks.
pub fn takt(ui: &Ui, v: &View, c: &mut Career) {
    let probe = std::env::var_os("CALCIOM_TV").map(std::path::PathBuf::from);
    if !c.feature("tv") || v.fl27_ende.is_some() { return; } // roh
    if probe.is_none() && crate::fl27::spielordner().join(ADDON).is_file() { STAND.with(|s| {
        let (s, nr) = &mut *s.borrow_mut();
        let jetzt = crate::ui::jetzt();
        if jetzt < s.frei { return; }
        let Some((k, klub, wo)) = s.abpfiff.pop_front() else { return };
        let lk = wo_look(c, wo);
        if lk.seite.is_none() { return; }
        ui.bild_beginnen();
        let bild = malen(560.0, KARTE, || karte(ui, c, &lk, c.comp_cid(wo), 0.0, 0.0, 560.0, klub, &k));
        ausgeben(s, nr, &crate::fl27::sider().join("content/calciom-tv/bild.bin"), &bild, crate::regeln::f("herausragend", "tv.sekunden"), 2, jetzt); // roh
    }); }
    if v.fl27.is_none() && probe.is_none() { return; }
    let (Some(m), Some(t)) = (&v.fl27_ansicht, c.today_match()) else { return };
    if probe.is_some() { c.parallel_ziehen(); }
    let c = &*c;
    let f = c.fixture(t);
    // matches run beside ours in the league and in the European cups
    let liga = match t.0 { Wo::Liga(_) => true, Wo::Pokal(k) => (1..=3).contains(&c.world.cups[k].kind) } && c.feature("parallel"); // roh
    let n = Nebenher::aus_fl27(c, f.h, f.a, m.score, m.minute as f32);
    let tore = if liga && c.feature("tormeldungen") { wichtige_tore(c, &n) } else { vec![] }; // roh
    let karten = if c.feature("herausragend") { crate::herausragend::alle(&crate::herausragend::aus_live(c, m, f.h, f.a)) } else { vec![] }; // roh
    STAND.with(|s| {
        let (s, nr) = &mut *s.borrow_mut();
        let jetzt = crate::ui::jetzt();
        let art = match &probe {
            // the world's logos and crests load in the first frame
            Some(p) if ui.bilder.emblem.is_empty() || p.exists() => None,
            Some(_) => match std::env::var("CALCIOM_TV_ART").as_deref() { Ok("tabelle") => Some(Art::Tabelle), Ok("tor") => tore.len().checked_sub(1).map(Art::Tor), // roh
                Ok("herausragend") => karten.first().map(|k| Art::Herausragend(k.p)), Ok("zuschauer") => Some(Art::Zuschauer), _ => Some(Art::Zahlen) }, // roh
            None => {
                let hr = |k: &str| crate::regeln::f("herausragend", k); // roh
                let live = crate::regeln::wert("herausragend", "tv.live").as_bool().unwrap_or(false).then(|| hr("tv.abstand") as u32); // roh
                s.herausragend((c.abs(), f.h, f.a), m.minute, &karten.iter().map(|k| k.p).collect::<Vec<_>>(), &minuten_aus("herausragend", "tv.minuten"), hr("max_karten") as usize, live); // roh
                let zu = if c.feature("zuschauer") { minuten("tv_zuschauer") } else { vec![] }; // roh
                s.naechstes((c.abs(), f.h, f.a), m.minute, tore.len(), &minuten("tv_tabelle"), &minuten("tv_zahlen"), &zu, jetzt) // roh
            }
        };
        let Some(art) = art else { return };
        if art == Art::Tabelle && (!liga || n.rang(c).is_none()) { return; }
        let karte_von = |p: usize| karten.iter().find(|k| k.p == p);
        if let Art::Herausragend(p) = art { if karte_von(p).is_none() { return; } }
        // the same numbers the match report gets and the club books (stadionbetrieb.rs)
        let zus = if art == Art::Zuschauer { match c.zuschauer_heute() { Some(z) => Some(z), None => return } } else { None };
        let ziel = probe.unwrap_or_else(|| crate::fl27::sider().join("content/calciom-tv/bild.bin")); // roh
        if std::env::var_os("CALCIOM_TV").is_none() && !crate::fl27::spielordner().join(ADDON).is_file() { return; }
        // place as in the add-on: 0 bottom centre, 1 left middle, 2 bottom right
        let (w, h, platz, sek) = match art { Art::Tabelle => (640.0, 292.0, 1, r("tv_sekunden")), Art::Zahlen => (760.0, 334.0, 0, r("tv_sekunden")), Art::Tor(_) => (600.0, 100.0, 2, r("tv_tor_sekunden")), // roh
            Art::Herausragend(_) => (560.0, KARTE, 2, crate::regeln::f("herausragend", "tv.sekunden")), Art::Zuschauer => (520.0, KOPF + 84.0, 0, r("tv_sekunden")) }; // roh
        let lk = wo_look(c, t.0);
        // every look has page colours, given or derived (wettbewerb_look)
        let Some(se) = lk.seite.clone() else { return };
        let b = Bild { ui, c, lk: &lk, se: &se, cid: c.comp_cid(t.0), w };
        ui.bild_beginnen();
        let bild = malen(w, h, || match art {
            Art::Tabelle => b.tabelle(&n),
            Art::Zahlen => b.zahlen(m, f.h, f.a, &c.comp_name(t)),
            Art::Tor(k) => if let Some(t) = tore.get(k) { b.tor(t) },
            Art::Herausragend(p) => if let Some(k) = karte_von(p) { karte(ui, c, &lk, b.cid, 0.0, 0.0, w, [f.h, f.a][k.seite as usize], k) },
            Art::Zuschauer => if let Some(z) = zus { b.zuschauer(z, crate::game::is_derby(&c.world.clubs[f.h].name, &c.world.clubs[f.a].name).is_some(), m.minute, &c.comp_name(t)) },
        });
        ausgeben(s, nr, &ziel, &bild, sek, platz, jetzt);
    });
}

/// Which of the others matter to us (Fabian 01.12.: goals from every ground were too many): a derby, a neighbour in the
/// table, a big club of the competition, or a top match. Judged by the table before the day, so it never changes mid-match.
fn wichtig(c: &Career, heim: usize, gast: usize, vorher: &[crate::world::Row], gross: &[usize]) -> bool {
    let platz = |k: usize| vorher.iter().position(|z| z.club == k);
    let (von, bis) = (r("tv_nachbar") as usize, r("tv_top") as usize);
    // the table says little before the third matchday
    let gespielt = vorher.iter().find(|z| z.club == c.own).map_or(0, |z| z.p) >= r("tv_tabelle_ab") as u32;
    let nachbar = |k: usize| matches!((platz(k), platz(c.own)), (Some(a), Some(b)) if a.abs_diff(b) <= von);
    let oben = |k: usize| platz(k).is_some_and(|p| p < bis);
    crate::game::is_derby(&c.world.clubs[heim].name, &c.world.clubs[gast].name).is_some()
        || [heim, gast].iter().any(|&k| gross.contains(&k) || crate::game::is_derby(&c.world.clubs[k].name, &c.club().name).is_some() || (gespielt && nachbar(k)))
        || (gespielt && oben(heim) && oben(gast))
}
/// The goals elsewhere worth a picture.
fn wichtige_tore(c: &Career, n: &Nebenher) -> Vec<(usize, usize, (i32, i32), crate::world::MatchEvent)> {
    let vorher = n.rang_vorher(c);
    let mut gross: Vec<usize> = if vorher.is_empty() { n.andere.iter().flat_map(|x| [x.0, x.1]).collect() } else { vorher.iter().map(|z| z.club).collect() };
    gross.sort_by(|a, b| c.world.clubs[*b].rep.total_cmp(&c.world.clubs[*a].rep));
    gross.truncate(r("tv_gross") as usize);
    n.tore(c).into_iter().filter(|t| wichtig(c, t.0, t.1, &vorher, &gross)).collect()
}

/// The file the add-on reads (struct Head there): magic, number, width, height, milliseconds, place, then RGBA.
fn datei(b: &image::RgbaImage, nr: u32, ms: u32, platz: u32) -> Vec<u8> {
    let mut o = b"CTV1".to_vec();
    for x in [nr, b.width(), b.height(), ms, platz] { o.extend(x.to_le_bytes()); }
    o.extend(b.as_raw());
    o
}

/// Draws into a picture of w×h points; text is rasterised for the S times finer target.
fn malen(w: f32, h: f32, f: impl FnOnce()) -> image::RgbaImage {
    let rt = render_target((w * S) as u32, (h * S) as u32);
    push_camera_state();
    set_camera(&Camera2D { render_target: Some(rt.clone()), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, w, h)) });
    bild_dichte(Some(S));
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    f();
    bild_dichte(None);
    pop_camera_state();
    let d = rt.texture.get_texture_data();
    let (bw, bh, s) = (w as u32, h as u32, S as u32);
    // the target is stored bottom row first; average of S×S pixels; the result is premultiplied (what the add-on blends), the target itself holds blended colour over nothing
    image::RgbaImage::from_fn(bw, bh, |x, y| {
        let mut sum = [0u32; 4];
        for i in 0..s * s {
            let p = ((bh * s - 1 - y * s - i / s) * bw * s + x * s + i % s) as usize * 4;
            for k in 0..4 { sum[k] += d.bytes[p + k] as u32; }
        }
        let p = sum.map(|x| (x / (s * s)) as u8);
        image::Rgba([p[0], p[1], p[2], p[3]])
    })
}

fn kurz(ui: &Ui, s: &str, g: f32, maxw: f32) -> String {
    let mut t: String = s.to_string();
    if ui.measure_title(&t, g) <= maxw { return t; }
    while !t.is_empty() && ui.measure_title(&format!("{t}…"), g) > maxw { t.pop(); }
    t + "…"
}

/// Height of a standout card (banner and body).
pub const KARTE: f32 = 170.0;
/// A standout player's card in the competition's look (herausragend.rs): photo with number in the club colour, name,
/// club, grade, the big value with its label and one line more. The TV picture and the match report draw the same.
pub fn karte(ui: &Ui, c: &Career, lk: &Look, cid: Option<u16>, x: f32, y: f32, w: f32, klub: usize, k: &crate::herausragend::Karte) {
    let Some(se) = &lk.seite else { return };
    banner_mit(ui, Rect::new(x, y, w, KOPF), lk, cid, crate::inhalt::t(&format!("ui.hr.kat.{}", k.kat)), 0.86, 0.8);
    let (bg, yy) = (se.zeilen[0], y + KOPF);
    let f = on(bg);
    draw_rectangle(x, yy, w, KARTE - KOPF, bg);
    let pl = &c.world.players[k.p];
    let pr = (w * 0.13).clamp(28.0, 44.0);
    // nothing is cut off: a text too wide gets smaller (title or plain type)
    let klein = |t: &str, g: f32, maxw: f32, titel: bool| { let m = if titel { ui.measure_title(t, g) } else { ui.measure(t, g) }; if m > maxw { g * maxw / m } else { g } };
    ui.player_photo_nr(x + 14.0 + pr, yy + (KARTE - KOPF) / 2.0, pr, pl.id, &pl.name, pl.no, lesbar(club_color(c, klub).0, bg, 1.8));
    let tx = x + 2.0 * pr + 30.0;
    let platz = x + w - 14.0 - tx;
    ui.title(&pl.name, tx, yy + 34.0, klein(&pl.name, 24.0, platz, true), f);
    let kl = &c.world.clubs[klub];
    seite_wappen(ui, tx + 9.0, yy + 52.0, 9.0, kl, bg);
    ui.text(&kl.name, tx + 24.0, yy + 57.0, klein(&kl.name, 14.0, platz - 24.0, false), alpha(f, 0.8));
    let (gross, label, zusatz) = crate::herausragend::texte(k);
    ui.title(&gross, tx, yy + 98.0, 34.0, f);
    let gw = ui.measure_title(&gross, 34.0) + 8.0;
    ui.text(&label, tx + gw, yy + 97.0, klein(&label, 15.0, platz - gw, false), f);
    ui.text(&zusatz, tx, yy + 116.0, klein(&zusatz, 13.0, platz, false), alpha(f, 0.8));
    // the grade on the banner's right end, so the value line has the card's whole width
    if let Some(n) = k.note { ui.note_pill(x + w - 35.0, y + KOPF / 2.0, n); }
}

/// One picture in the competition's own look (wettbewerbslook.toml): the banner, rows, marks and type of CalcioM's tables.
struct Bild<'a> { ui: &'a Ui, c: &'a Career, lk: &'a Look, se: &'a Seite, cid: Option<u16>, w: f32 }
const KOPF: f32 = 46.0;
impl Bild<'_> {
    fn titel(&self, s: &str, x: f32, y: f32, g: f32, maxw: f32, f: Color) { self.ui.title(&self.kurz(s, g, maxw), x, y, g, f); }
    fn kurz(&self, s: &str, g: f32, maxw: f32) -> String { kurz(self.ui, s, g, maxw) }
    fn titel_rechts(&self, s: &str, x: f32, y: f32, g: f32, maxw: f32, f: Color) { let s = self.kurz(s, g, maxw); self.ui.title(&s, x - self.ui.measure_title(&s, g), y, g, f); }
    fn titel_mitte(&self, s: &str, x: f32, y: f32, g: f32, f: Color) { self.ui.title(s, x - self.ui.measure_title(s, g) / 2.0, y, g, f); }
    fn kopf(&self, name: &str, rechts: &str) {
        banner_mit(self.ui, Rect::new(0.0, 0.0, self.w, KOPF), self.lk, self.cid, name, 0.68, 0.66);
        let f = on(self.se.verlauf[1]);
        self.titel_rechts(rechts, self.w - 16.0, 33.0, 24.0, 150.0, f);
    }
    /// Seven rows of the live table around the own club: the columns, zones and marks of the table page.
    fn tabelle(&self, n: &Nebenher) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        let l = c.league();
        let Some((pokal, rang)) = n.rang(c) else { return };
        let (ab, rel, pout, auf, po, euro) = liga_zonen(c, l);
        draw_rectangle(0.0, 0.0, w, 400.0, self.se.farben[1]);
        self.kopf(pokal.map_or(&c.world.leagues[l].name, |k| &c.world.cups[k].name), &format!("{:.0}'", n.minute)); // roh
        let ich = rang.iter().position(|z| z.club == c.own).unwrap_or(0);
        let von = ich.saturating_sub(3).min(rang.len().saturating_sub(7));
        for (i, z) in rang.iter().enumerate().skip(von).take(7) {
            let (y, rh) = (KOPF + (i - von) as f32 * 35.0, 35.0);
            let bg = self.se.zeile(i, z.club == c.own);
            let f = on(bg);
            draw_rectangle(0.0, y, w, rh, bg);
            // Europe: the last 16 at once, the play-offs, out (as on the cup page)
            let zone = if pokal.is_some() { Some(if i < 8 { Theme::gut() } else if i < 24 { Theme::achtung() } else { Theme::problem() }) } else { tabellen_zone(i + 1, rang.len(), ab, rel, &pout, auf, &po, &euro).map(zone_farbe) };
            if let Some(z) = zone { draw_rectangle(0.0, y + 1.0, 6.0, rh - 2.0, z); }
            let ty = y + rh * 0.7;
            self.titel_rechts(&(i + 1).to_string(), 38.0, ty, 20.0, 40.0, f);
            let k = &c.world.clubs[z.club];
            seite_wappen(ui, 60.0, y + rh / 2.0, 13.0, k, bg);
            self.titel(&k.name.to_uppercase(), 84.0, ty, 20.0, w - 84.0 - 300.0, f);
            ui.text_center(&z.p.to_string(), w - 276.0, ty, 18.0, f);
            if self.se.kugeln {
                for (j, ch) in z.form.iter().skip(z.form.len().saturating_sub(5)).enumerate() {
                    let (col, t) = match ch { 'S' => (hex(0x2e8b4f), "ui.wort.buchstabe_s"), 'N' => (hex(0xe5152f), "ui.wort.buchstabe_n"), _ => (hex(0x8d8799), "ui.wort.buchstabe_u") }; // roh
                    let x = w - 236.0 + j as f32 * 23.0;
                    draw_circle(x, y + rh / 2.0, 10.0, col);
                    ui.text_center(crate::inhalt::t(t), x, y + rh / 2.0 + 4.5, 13.0, on(col));
                }
            } else { ui.text_center(&format!("{}-{}-{}", z.w, z.d, z.l), w - 190.0, ty, 18.0, f); } // roh
            ui.text_center(&format!("{:+}", z.gf - z.ga).replace('-', "−"), w - 88.0, ty, 18.0, f);
            self.titel_rechts(&z.pts.to_string(), w - 18.0, ty, 23.0, 60.0, f);
        }
    }
    /// A score in two boxes, as in the lists of a competition page.
    fn stand(&self, h: i32, a: i32, x: f32, y: f32, g: f32, boden: Color) {
        let b = g * 1.3;
        let col = if kontrast(self.se.eigen, boden) > 1.3 { self.se.eigen } else { on(boden) };
        for (t, k) in [(h, -1.0), (a, 1.0)] {
            let cx = x + k * (b / 2.0 + 1.5);
            draw_rectangle(cx - b / 2.0, y - b / 2.0, b, b, col);
            self.titel_mitte(&t.to_string(), cx, y + g * 0.36, g, on(col));
        }
    }
    /// The figures of both teams, as in CalcioM's live view.
    fn zahlen(&self, m: &pesm_coaching_zone::live::MatchView, h: usize, a: usize, name: &str) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        draw_rectangle(0.0, 0.0, w, 400.0, self.se.farben[1]);
        self.kopf(name, &format!("{}'", m.minute)); // roh
        let boden = self.se.zeilen[1];
        let f = on(boden);
        draw_rectangle(0.0, KOPF, w, 60.0, boden);
        let my = KOPF + 30.0;
        for (k, x) in [(h, 34.0), (a, w - 34.0)] { seite_wappen(ui, x, my, 21.0, &c.world.clubs[k], boden); }
        let platz = w / 2.0 - 64.0 - 62.0;
        self.titel(&c.world.clubs[h].name.to_uppercase(), 64.0, my + 9.0, 24.0, platz, f);
        self.titel_rechts(&c.world.clubs[a].name.to_uppercase(), w - 64.0, my + 9.0, 24.0, platz, f);
        self.stand(m.score[0] as i32, m.score[1] as i32, w / 2.0, my, 30.0, boden);
        for (i, (l, x, dez)) in team_zahlen(m).iter().enumerate() {
            let y = KOPF + 60.0 + i as f32 * 38.0;
            let bg = self.se.zeile(i, false);
            let f = on(bg);
            draw_rectangle(0.0, y, w, 38.0, bg);
            let z = |x: f32| if *dez { format!("{x:.2}") } else { format!("{x:.0}") };
            self.titel(&z(x[0]), 20.0, y + 27.0, 23.0, 80.0, f);
            self.titel_rechts(&z(x[1]), w - 20.0, y + 27.0, 23.0, 80.0, f);
            ui.text_center(l, w / 2.0, y + 19.0, 16.0, f);
            let (bx, bw) = (100.0, w - 200.0);
            let anteil = if x[0] + x[1] > 0.0 { x[0] / (x[0] + x[1]) } else { 0.5 };
            // club colours moved until they stand out from the row
            let [hc, ac] = [h, a].map(|k| lesbar(club_color(c, k).0, bg, 1.8));
            draw_rectangle(bx, y + 25.0, bw * anteil - 1.0, 6.0, hc);
            draw_rectangle(bx + bw * anteil + 1.0, y + 25.0, bw * (1.0 - anteil) - 1.0, 6.0, ac);
        }
    }
    /// The crowd: the number big, below it sold out or how full, and a derby as such.
    fn zuschauer(&self, (z, kap, voll): (u32, u32, bool), derby: bool, minute: u32, name: &str) {
        let (ui, w, t) = (self.ui, self.w, crate::inhalt::t);
        self.kopf(name, &format!("{minute}'")); // roh
        let bg = self.se.zeilen[0];
        let f = on(bg);
        draw_rectangle(0.0, KOPF, w, 84.0, bg);
        let label = t("ui.zuschauer.titel");
        ui.text(label, 20.0, KOPF + 40.0, 18.0, alpha(f, 0.8));
        self.titel(&crate::world::ganzzahl(z), 20.0 + ui.measure(label, 18.0) + 12.0, KOPF + 42.0, 34.0, w - 200.0, f);
        let zeile = if voll { t("ui.zuschauer.tv_ausverkauft").to_string() } else { crate::tf!("ui.zuschauer.voll", (z * 100 / kap.max(1)).to_string()) };
        let zeile = if derby { format!("{} · {zeile}", t("ui.zuschauer.derby")) } else { zeile }; // roh
        ui.text(&zeile, 20.0, KOPF + 70.0, 15.0, f);
    }
    fn tor(&self, t: &(usize, usize, (i32, i32), crate::world::MatchEvent)) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        let (heim, gast, st, e) = t;
        self.kopf(crate::inhalt::t("ui.neben.titel"), &format!("{}'", e.min)); // roh
        let bg = self.se.zeilen[0];
        let f = on(bg);
        draw_rectangle(0.0, KOPF, w, 54.0, bg);
        let y = KOPF + 18.0;
        for (k, x) in [(*heim, 22.0), (*gast, w - 22.0)] { seite_wappen(ui, x, y, 13.0, &c.world.clubs[k], bg); }
        let platz = w / 2.0 - 42.0 - 40.0;
        self.titel(&c.world.clubs[*heim].name.to_uppercase(), 42.0, y + 7.0, 20.0, platz, f);
        self.titel_rechts(&c.world.clubs[*gast].name.to_uppercase(), w - 42.0, y + 7.0, 20.0, platz, f);
        self.stand(st.0, st.1, w / 2.0, y + 1.0, 20.0, bg);
        ui.text_center(&c.world.players[e.pid].name, w / 2.0, KOPF + 48.0, 15.0, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reihenfolge_der_einblendungen() {
        let (t, z) = ([20, 60], [40, 75]);
        let mut s = Stand::default();
        let a = (1, 2, 3);
        // joined in minute 30 with two goals elsewhere: nothing of what was before
        assert_eq!(s.naechstes(a, 30, 2, &t, &z, &[], 0.0), None);
        // minute 40 and a goal at once: the goal first, then the figures, one at a time, each once
        assert_eq!(s.naechstes(a, 40, 3, &t, &z, &[], 1.0), Some(Art::Tor(2)));
        s.frei = 7.0;
        assert_eq!(s.naechstes(a, 41, 3, &t, &z, &[], 2.0), None);
        assert_eq!(s.naechstes(a, 41, 3, &t, &z, &[], 8.0), Some(Art::Zahlen));
        assert_eq!(s.naechstes(a, 42, 3, &t, &z, &[], 9.0), None);
        // two goals in one beat keep their order; the minute jumped over 60
        assert_eq!(s.naechstes(a, 62, 5, &t, &z, &[], 10.0), Some(Art::Tor(3)));
        assert_eq!(s.naechstes(a, 62, 5, &t, &z, &[], 11.0), Some(Art::Tor(4)));
        assert_eq!(s.naechstes(a, 62, 5, &t, &z, &[], 12.0), Some(Art::Tabelle));
        // goals that come while others wait keep the order they fell in
        s.frei = 99.0;
        assert_eq!(s.naechstes(a, 63, 6, &t, &z, &[], 13.0), None);
        assert_eq!(s.naechstes(a, 63, 7, &t, &z, &[], 14.0), None);
        s.frei = 0.0;
        assert_eq!(s.naechstes(a, 63, 7, &t, &z, &[], 15.0), Some(Art::Tor(5)));
        assert_eq!(s.naechstes(a, 63, 7, &t, &z, &[], 16.0), Some(Art::Tor(6)));
        // another match starts from nothing
        assert_eq!(s.naechstes((2, 2, 3), 0, 0, &t, &z, &[], 13.0), None);
        assert_eq!(s.naechstes((2, 2, 3), 20, 0, &t, &z, &[], 14.0), Some(Art::Tabelle));
        // the crowd once, at its minute, after the figures due at the same time
        let mut s = Stand::default();
        assert_eq!(s.naechstes(a, 1, 0, &[], &[80], &[80], 0.0), None);
        assert_eq!(s.naechstes(a, 80, 0, &[], &[80], &[80], 1.0), Some(Art::Zahlen));
        assert_eq!(s.naechstes(a, 81, 0, &[], &[80], &[80], 2.0), Some(Art::Zuschauer));
        assert_eq!(s.naechstes(a, 85, 0, &[], &[80], &[80], 3.0), None);
    }
    #[test]
    fn herausragend_zur_halbzeit_und_live() {
        let (mut s, a, z) = (Stand::default(), (1, 2, 3), [45, 90]);
        let mut schritt = |s: &mut Stand, min: u32, alle: &[usize]| { s.herausragend(a, min, alle, &z, 3, Some(10)); s.frei = 0.0; s.naechstes(a, min, 0, &[], &[], &[], 1.0) };
        assert_eq!(schritt(&mut s, 10, &[5]), None, "a new match starts quiet");
        assert_eq!(schritt(&mut s, 12, &[5]), None, "who was above at the first look stays quiet");
        assert_eq!(schritt(&mut s, 20, &[5, 6]), Some(Art::Herausragend(6)), "newly above: his card");
        assert_eq!(schritt(&mut s, 25, &[5, 6, 7]), None, "not within ten minutes");
        let ht: Vec<_> = (0..4).map(|i| schritt(&mut s, 46 + i, &[7, 5, 6, 8])).collect();
        assert_eq!(ht, [Some(Art::Herausragend(7)), Some(Art::Herausragend(5)), Some(Art::Herausragend(6)), None], "half-time: the best three");
        assert_eq!(schritt(&mut s, 70, &[7, 5, 6, 8]), None, "only a jump counts live");
        assert_eq!(schritt(&mut s, 75, &[9, 7, 5, 6, 8]), Some(Art::Herausragend(9)));
        assert!(!s.ende_da, "half-time is not the full-time round");
        schritt(&mut s, 91, &[9]);
        assert!(s.ende_da, "the minute brought the full-time round, the read-back result adds none");
    }
    #[test]
    fn nur_wichtige_tore() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let l = c.league();
        let tab: Vec<crate::world::Row> = c.world.leagues[l].teams.iter().map(|&k| crate::world::Row { club: k, p: 5, ..Default::default() }).collect();
        let k: Vec<usize> = tab.iter().map(|z| z.club).collect();
        for (i, &x) in k.iter().enumerate() { c.world.clubs[x].name = format!("Verein {i}"); } // roh
        c.own = k[9];
        assert!(wichtig(&c, k[11], k[15], &tab, &[]), "two places away");
        assert!(!wichtig(&c, k[14], k[15], &tab, &[]), "far from us");
        assert!(wichtig(&c, k[14], k[15], &tab, &[k[15]]), "a big club");
        assert!(wichtig(&c, k[0], k[1], &tab, &[]), "top match");
        assert!(!wichtig(&c, k[0], k[14], &tab, &[]), "a leader alone is not a top match");
        (c.world.clubs[k[14]].name, c.world.clubs[k[15]].name) = ("AC Milan".into(), "Inter Milan".into()); // roh
        assert!(wichtig(&c, k[14], k[15], &tab, &[]), "derby");
        let frueh: Vec<crate::world::Row> = tab.iter().map(|z| crate::world::Row { club: z.club, p: 1, ..Default::default() }).collect();
        assert!(!wichtig(&c, k[11], k[12], &frueh, &[]), "no neighbours on the first matchdays");
    }
    #[test]
    fn einrichten_und_entfernen() {
        let d = std::env::temp_dir().join(format!("calciom-tv-{}", std::process::id())); // roh
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fl27"); // roh
        let _ = std::fs::remove_dir_all(&d);
        assert!(einrichten(&d, &assets).is_err(), "no game folder");
        std::fs::create_dir_all(d.join("SiderAddons/content/calciom-tv")).unwrap(); // roh
        std::fs::write(d.join("dxgi.dll"), "DXVK").unwrap(); // roh
        assert_eq!(lage(&d, &assets), (Einrichtung::Fehlt, false), "another dxgi.dll is no ReShade");
        std::fs::write(d.join("dxgi.dll"), "xxReShadeRegisterAddonxx").unwrap(); // roh
        std::fs::write(d.join(ADDON), "alt").unwrap(); // roh
        assert_eq!(lage(&d, &assets), (Einrichtung::Alt, true));
        einrichten(&d, &assets).unwrap();
        assert_eq!(lage(&d, &assets).0, Einrichtung::Da);
        std::fs::write(d.join("SiderAddons/content/calciom-tv/bild.bin"), "x").unwrap(); // roh
        entfernen(&d).unwrap();
        assert_eq!(lage(&d, &assets), (Einrichtung::Fehlt, true));
        assert!(!d.join("SiderAddons/content/calciom-tv").exists() && d.join("SiderAddons/content").is_dir() && d.join("dxgi.dll").exists()); // roh
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn datei_wie_das_zusatzprogramm_sie_liest() {
        let b = datei(&image::RgbaImage::new(3, 2), 7, 9000, 1);
        assert_eq!((&b[..4], b.len()), (&b"CTV1"[..], 24 + 3 * 2 * 4));
        assert_eq!(b[4..24].chunks(4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).collect::<Vec<_>>(), [7, 3, 2, 9000, 1]);
    }
}
