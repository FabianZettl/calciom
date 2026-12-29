//! TV graphics over the running FL27: live table, goals on other grounds, match figures. CalcioM draws each picture and
//! writes it to a file, the ReShade add-on (addon/calciom-tv.cpp) shows it. No add-on in the game folder: nothing is written.
use crate::game::{Career, Wo};
use crate::livespiel::team_zahlen;
use crate::pages::{banner_mit, club_color, liga_zonen, seite_wappen, tabellen_zone, wo_look, zone_farbe, Look, Nebenher, Seite, View};
use crate::ui::*;
use macroquad::prelude::*;
use crate::ui::draw_circle;

const ADDON: &str = "calciom-tv.addon64"; // roh
/// Pictures are drawn at twice their size and averaged down (smooth corners and text).
const S: f32 = 2.0;

/// Tor(home club): the latest news from another ground (goal, red card, final score); Uebersicht: the scores of the matches
/// that began before ours, once at the start; EigenesTor(seq): a goal of our match with its card.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Art { Tor(usize), Tabelle, Zahlen, Herausragend(usize), Zuschauer, Angriff, Serie, Momentum, Laufweg, EigenesTor(u32), Uebersicht }
impl Art {
    /// Big pictures cover part of the play (Fabian 3.12.): they wait for a break in the match.
    fn gross(self) -> bool { !matches!(self, Art::Tor(_) | Art::EigenesTor(_) | Art::Uebersicht) }
}
/// The state of play as the reader sees it: a break (dead ball, goal, half-time, full time) and whether the ball runs.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Lage { pub pause: bool, pub laeuft: bool }
/// What was shown in this match: the match, its last minute, the time of day looked at last (news elsewhere from before
/// it is old and never shown), waiting pictures with the
/// time they became due, free from.
#[derive(Default)]
pub struct Stand { spiel: Option<(u32, usize, usize)>, minute: u32, uhr: f32, warten: std::collections::VecDeque<(Art, f64)>, frei: f64,
    /// Standout cards: last minute looked at, who was above a threshold then, cards shown, no live card before this minute.
    h_min: Option<u32>, drueber: Vec<usize>, gezeigt: Vec<usize>, live_ab: u32,
    /// The full-time round was due by the minute; else the cards of the read-back result wait here (`abpfiff`).
    ende_da: bool, abpfiff: std::collections::VecDeque<(crate::herausragend::Karte, usize, Wo)>,
    /// Breaks: touches and passes so far and since when they stand still, the last event looked at, end of a dead-ball break.
    umfang: u32, ruhe_seit: f64, seq: Option<u32>, pause_bis: f64,
    /// The clubs in the order the live table showed them last in this match (its rows slide from there).
    tab: Vec<usize> }
impl Stand {
    /// True at the first look at this match, also when it was broken off and starts again.
    fn neues_spiel(&mut self, spiel: (u32, usize, usize), minute: u32, uhr: f32) -> bool {
        let neu = self.spiel != Some(spiel) || minute + 10 < self.minute;
        if neu { *self = Stand { spiel: Some(spiel), minute, uhr, ..Default::default() }; }
        neu
    }
    fn wartet(&self, a: Art) -> bool { self.warten.iter().any(|x| x.0 == a) }
    /// Reads the match's flow: touches standing still for a few seconds (clock stopped, replay, half-time, full time) or a
    /// new dead-ball event (corner, free kick, offside, shot wide = goal kick, card, sub, goal) make a break. A new goal of
    /// our match queues its card. `ev`: (seq, makes a break, is a goal). Events before the first look stay quiet.
    fn beobachten(&mut self, umfang: u32, ev: &[(u32, bool, bool)], jetzt: f64) -> Lage {
        if umfang != self.umfang { (self.umfang, self.ruhe_seit) = (umfang, jetzt); }
        if let Some(vor) = self.seq {
            for &(seq, pause, tor) in ev.iter().filter(|e| e.0 > vor) {
                if pause { self.pause_bis = jetzt + r("tv_pause_fenster") as f64; }
                if tor && !self.wartet(Art::EigenesTor(seq)) { self.warten.push_back((Art::EigenesTor(seq), jetzt)); }
            }
        }
        self.seq = ev.iter().map(|e| e.0).chain(self.seq).max().or(Some(0));
        let ruhig = jetzt - self.ruhe_seit >= r("tv_ruhe_sekunden") as f64;
        Lage { pause: ruhig || jetzt < self.pause_bis, laeuft: !ruhig }
    }
    /// The picture due now, if any. Whatever happened before the first look at this match stays quiet. `faellig`: each
    /// big picture with its minutes. Big pictures only in a break and dropped when they waited too long; a goal card of
    /// our match only once the ball runs again after the replay; news from elsewhere at once, one per match (its latest),
    /// dropped when it waited too long. `tore`: home club and time of day of all news so far, `uhr`: the time of day now.
    #[allow(clippy::too_many_arguments)]
    fn naechstes(&mut self, spiel: (u32, usize, usize), minute: u32, uhr: f32, tore: &[(usize, f32)], faellig: &[(Art, &[u32])], lage: Lage, jetzt: f64) -> Option<Art> {
        self.neues_spiel(spiel, minute, uhr);
        // news elsewhere first, in their order; of the rest one of each is enough
        for &(k, _) in tore.iter().filter(|t| t.1 > self.uhr) {
            self.warten.retain(|a| a.0 != Art::Tor(k));
            let vorn = self.warten.iter().take_while(|a| matches!(a.0, Art::Tor(_) | Art::Uebersicht)).count();
            self.warten.insert(vorn, (Art::Tor(k), jetzt));
        }
        for (art, l) in faellig { if l.iter().any(|&m| m > self.minute && m <= minute) && !self.wartet(*art) { self.warten.push_back((*art, jetzt)); } }
        self.minute = self.minute.max(minute);
        self.uhr = self.uhr.max(uhr);
        let (verfall, tor_verfall) = (r("tv_verfall") as f64, r("tv_tor_verfall") as f64);
        self.warten.retain(|(a, t)| match a { Art::Tor(_) => jetzt - t <= tor_verfall, a => !a.gross() || jetzt - t <= verfall });
        if jetzt < self.frei { return None; }
        let ruhe = self.ruhe_seit;
        let ok = |a: &(Art, f64)| match a.0 { Art::EigenesTor(_) => lage.laeuft && ruhe - a.1 >= r("tv_ruhe_sekunden") as f64, Art::Uebersicht => lage.laeuft, x if x.gross() => lage.pause, _ => true };
        let i = self.warten.iter().position(ok)?;
        self.warten.remove(i).map(|x| x.0)
    }
    /// Standout cards (herausragend.rs): at the minutes of the rule file the best `max`, in between a player newly above a
    /// threshold once, at most one every `abstand` minutes. `alle`: who is above now, best first. Call before `naechstes`.
    fn herausragend(&mut self, spiel: (u32, usize, usize), minute: u32, alle: &[usize], zeiten: &[u32], max: usize, abstand: Option<u32>, jetzt: f64) {
        if self.spiel != Some(spiel) { return; }
        let Some(vor) = self.h_min else { (self.h_min, self.drueber) = (Some(minute), alle.to_vec()); return };
        let zeigen = |s: &mut Self, p: usize| { if !s.wartet(Art::Herausragend(p)) { s.warten.push_back((Art::Herausragend(p), jetzt)); } s.gezeigt.push(p); };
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

/// Writes a picture (`bilder` frames stacked) for the add-on; the next one waits until this one is gone.
fn ausgeben(s: &mut Stand, nr: &mut u32, ziel: &std::path::Path, bild: &image::RgbaImage, bilder: u32, sek: f32, platz: u32, jetzt: f64) {
    *nr += 1;
    // written whole and renamed, so the game never reads half a picture
    match crate::fl27::atomic_write(ziel, &datei(bild, *nr, (sek * 1000.0) as u32, platz, bilder, TAB_MS)) {
        Ok(()) => s.frei = jetzt + (sek + r("tv_abstand")) as f64,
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
        let bild = malen(Q, Q, || karte_quadrat(ui, c, &lk, c.comp_cid(wo), klub, &k));
        ausgeben(s, nr, &crate::fl27::sider().join("content/calciom-tv/bild.bin"), &bild, 1, crate::regeln::f("herausragend", "tv.sekunden"), 2, jetzt); // roh
    }); }
    if v.fl27.is_none() && probe.is_none() { return; }
    let (Some(m), Some(t)) = (&v.fl27_ansicht, c.today_match()) else { return };
    // the other matches are there before the first look: drawn only after it, their goals all counted as new
    if probe.is_some() || c.feature("parallel") && c.vorab.as_ref().is_none_or(|x| x.0 != c.abs()) { c.parallel_ziehen(); } // roh
    let c = &*c;
    let f = c.fixture(t);
    // matches run beside ours in the league and in the European cups
    let liga = match t.0 { Wo::Liga(_) => true, Wo::Pokal(k) => (1..=3).contains(&c.world.cups[k].kind) } && c.feature("parallel"); // roh
    let n = Nebenher::aus_fl27(c, f.h, f.a, m.score, m.minute as f32);
    let melden = liga && c.feature("tormeldungen"); // roh
    let tore = if melden { wichtige_tore(c, &n) } else { vec![] };
    let mut frueher = if melden { uebersicht(c, &n) } else { vec![] };
    // the preview may have no earlier match: those of the same time
    if probe.is_some() && frueher.is_empty() { frueher = n.live(c).into_iter().filter(|x| x.2 >= 0 && x.0 != f.h).take(6).map(|x| (x.0, x.1, (x.2, x.3), Some(m.minute))).collect(); }
    let karten = if c.feature("herausragend") { crate::herausragend::alle(&crate::herausragend::aus_live(c, m, f.h, f.a)) } else { vec![] }; // roh
    let angriff = v.fl27_extra.angriff.filter(|_| c.feature("tv_angriff")); // roh
    let serie = if c.feature("tv_serien") { serie(c) } else { None }; // roh
    // the preview has no matches behind it: a made-up run
    let serie = if probe.is_some() { serie.or_else(|| Some(crate::tf!("ui.saison.serie_ungeschlagen", 9))) } else { serie };
    let besitz = v.fl27_extra.anteil(0, 120);
    let kurve = if c.feature("tv_momentum") { crate::fl27werte::momentum(&v.fl27_extra.druck) } else { vec![] }; // roh
    let laeufer = if c.feature("tv_laufweg") { laeufer(c, m, &v.fl27_extra, f.h, f.a) } else { vec![] }; // roh
    use pesm_coaching_zone::live::EventKind as K;
    let ev: Vec<(u32, bool, bool)> = m.events.iter().map(|e| (e.seq, e.kind != K::Chance, matches!(e.kind, K::Goal | K::OwnGoal) && c.feature("tv_torkarte"))).collect(); // roh
    let umfang: u32 = m.players.iter().map(|p| p.touches + p.passes).sum();
    STAND.with(|s| {
        let (s, nr) = &mut *s.borrow_mut();
        let jetzt = crate::ui::jetzt();
        let mut lage = Lage { pause: true, laeuft: true };
        let art = match &probe {
            // the world's logos and crests load in the first frame
            Some(p) if ui.bilder.emblem.is_empty() || p.exists() => None,
            Some(_) => match std::env::var("CALCIOM_TV_ART").as_deref() { Ok("tabelle") => Some(Art::Tabelle), Ok("tor") => tore.last().map(|t| Art::Tor(t.0)), Ok("uebersicht") => Some(Art::Uebersicht), // roh
                Ok("rot") => tore.iter().rfind(|t| t.3.kind == 3).map(|t| Art::Tor(t.0)), Ok("ende") => tore.iter().rfind(|t| t.3.kind == crate::pages::ENDE).map(|t| Art::Tor(t.0)), // roh
                Ok("herausragend") => karten.first().map(|k| Art::Herausragend(k.p)), Ok("zuschauer") => Some(Art::Zuschauer), // roh
                Ok("momentum") => Some(Art::Momentum), Ok("laufweg") => Some(Art::Laufweg), // roh
                Ok("angriff") => Some(Art::Angriff), Ok("serie") => Some(Art::Serie), Ok("torkarte") => m.events.iter().rev().find(|e| e.kind == K::Goal).map(|e| Art::EigenesTor(e.seq)), _ => Some(Art::Zahlen) }, // roh
            None => {
                let spiel = (c.abs(), f.h, f.a);
                let uhr = n.uhr(c);
                if s.neues_spiel(spiel, m.minute, uhr) && !frueher.is_empty() { s.warten.push_back((Art::Uebersicht, jetzt)); }
                lage = s.beobachten(umfang, &ev, jetzt);
                let hr = |k: &str| crate::regeln::f("herausragend", k); // roh
                let live = crate::regeln::wert("herausragend", "tv.live").as_bool().unwrap_or(false).then(|| hr("tv.abstand") as u32); // roh
                s.herausragend(spiel, m.minute, &karten.iter().map(|k| k.p).collect::<Vec<_>>(), &minuten_aus("herausragend", "tv.minuten"), hr("max_karten") as usize, live, jetzt); // roh
                let leer: Vec<u32> = vec![];
                let wenn = |an: bool, k: &str| if an { minuten(k) } else { leer.clone() };
                let (ta, za, zu, an, se) = (minuten("tv_tabelle"), minuten("tv_zahlen"), wenn(c.feature("zuschauer"), "tv_zuschauer"), wenn(angriff.is_some(), "tv_angriff"), wenn(serie.is_some(), "tv_serie")); // roh
                let (mo, la) = (wenn(kurve.len() > 1, "tv_momentum"), wenn(!laeufer.is_empty(), "tv_laufweg")); // roh
                s.naechstes(spiel, m.minute, uhr, &tore.iter().map(|t| (t.0, t.4)).collect::<Vec<_>>(), &[(Art::Tabelle, &ta), (Art::Zahlen, &za), (Art::Zuschauer, &zu), (Art::Angriff, &an), (Art::Serie, &se), (Art::Momentum, &mo), (Art::Laufweg, &la)], lage, jetzt)
            }
        };
        let Some(art) = art else { return };
        if art == Art::Tabelle && (!liga || n.rang(c).is_none()) { return; }
        if art == Art::Uebersicht && frueher.is_empty() { return; }
        let karte_von = |p: usize| karten.iter().find(|k| k.p == p);
        if let Art::Herausragend(p) = art { if karte_von(p).is_none() { return; } }
        if art == Art::Angriff && angriff.is_none() || art == Art::Serie && serie.is_none() || art == Art::Momentum && kurve.len() < 2 || art == Art::Laufweg && laeufer.is_empty() { return; }
        let tor = match art { Art::EigenesTor(q) => match torkarte_daten(c, m, f.h, f.a, t.0, q) { Some(x) => Some(x), None => return }, _ => None };
        // the same numbers the match report gets and the club books (stadionbetrieb.rs)
        let zus = if art == Art::Zuschauer { match c.zuschauer_heute() { Some(z) => Some(z), None => return } } else { None };
        let ziel = probe.clone().unwrap_or_else(|| crate::fl27::sider().join("content/calciom-tv/bild.bin")); // roh
        if std::env::var_os("CALCIOM_TV").is_none() && !crate::fl27::spielordner().join(ADDON).is_file() { return; }
        let reihen = team_zahlen(m, besitz, None).len() as f32;
        // place as in the add-on: 0 bottom centre, 1 left middle, 2 bottom right
        // Fabian 7.12.: everything but the table small at the bottom right, news and figures as squares
        let (w, h, platz, sek) = match art { Art::Tabelle => (640.0, 292.0, 1, r("tv_tabelle_sekunden")), Art::Zahlen => (380.0, KOPF + 52.0 + 30.0 * reihen, 2, r("tv_sekunden")), Art::Tor(_) => (Q, Q, 2, r("tv_tor_sekunden")), // roh
            Art::Herausragend(_) => (Q, Q, 2, crate::regeln::f("herausragend", "tv.sekunden")), Art::Zuschauer | Art::Serie | Art::Angriff | Art::Momentum | Art::Laufweg => (Q, Q, 2, r("tv_sekunden")), // roh
            Art::Uebersicht => (480.0, KOPF + 34.0 * frueher.len() as f32, 2, r("tv_uebersicht_sekunden")), // roh
            Art::EigenesTor(_) => (Q, Q, 2, r("tv_torkarte_sekunden")) }; // roh
        // a short break (dead ball while the touches still move) gets the shorter time
        let sek = if art.gross() && lage.laeuft { sek.min(r("tv_pause_sekunden")) } else { sek };
        let lk = wo_look(c, t.0);
        // every look has page colours, given or derived (wettbewerb_look)
        let Some(se) = lk.seite.clone() else { return };
        let b = Bild { ui, c, lk: &lk, se: &se, cid: c.comp_cid(t.0), w };
        ui.bild_beginnen();
        if art == Art::Tabelle {
            let jetzt_folge: Vec<usize> = n.rang(c).map(|x| x.1.iter().map(|z| z.club).collect()).unwrap_or_default();
            let mut vorher = if s.tab.is_empty() { n.rang_vorher(c).iter().map(|z| z.club).collect() } else { s.tab.clone() };
            // the preview has nothing moving: the own club comes up one place
            if probe.is_some() { if let Some(i) = jetzt_folge.iter().position(|&k| k == c.own).filter(|&i| i + 1 < jetzt_folge.len()) { vorher = jetzt_folge.clone(); vorher.swap(i, i + 1); } }
            let bilder: Vec<_> = (0..TAB_BILDER).map(|i| { ui.bild_beginnen(); malen(w, h, || b.tabelle(&n, &vorher, tab_schritt(i))) }).collect();
            s.tab = jetzt_folge;
            return ausgeben(s, nr, &ziel, &stapeln(&bilder), TAB_BILDER, sek, platz, jetzt);
        }
        let bild = malen(w, h, || match art {
            Art::Tabelle => {}
            Art::Zahlen => b.zahlen(m, besitz, f.h, f.a, &c.comp_name(t)),
            Art::Tor(k) => if let Some(t) = tore.iter().rfind(|t| t.0 == k) { b.tor(t) },
            Art::Uebersicht => b.uebersicht(&frueher),
            Art::Herausragend(p) => if let Some(k) = karte_von(p) { karte_quadrat(ui, c, &lk, b.cid, [f.h, f.a][k.seite as usize], k) },
            Art::Zuschauer => if let Some(z) = zus { b.zuschauer(z, c.world.derby(f.h, f.a).is_some(), m.minute, &c.comp_name(t)) },
            Art::Angriff => if let Some(x) = angriff { b.angriff(x, f.h, f.a, m.minute, &c.comp_name(t)) },
            Art::Momentum => b.momentum(&kurve, f.h, f.a, m.minute),
            Art::Laufweg => b.laufweg(&laeufer, m.minute),
            Art::Serie => if let Some(x) = &serie { b.serie(x, m.minute, &c.comp_name(t)) },
            Art::EigenesTor(_) => if let Some(x) = &tor { torkarte(ui, c, &lk, b.cid, x) },
        });
        ausgeben(s, nr, &ziel, &bild, 1, sek, platz, jetzt);
    });
}

/// The three who ran most: player, club, text. Before FL27's unit is clear the share of the outfield average per minute.
fn laeufer(c: &Career, m: &pesm_coaching_zone::live::MatchView, e: &crate::fl27::Extra, h: usize, a: usize) -> Vec<(usize, usize, String)> {
    let idx = crate::livespiel::index(c, h, a);
    let km = e.km_mass(m.minute);
    let mut v: Vec<(usize, usize, f32)> = e.plaetze.iter().filter(|x| x.pos != 0 && (km.is_some() || x.minuten(m.minute) >= 15))
        .filter_map(|x| Some((*idx.get(&x.pid)?, [h, a][x.side as usize], if km.is_some() { e.km(x, m.minute)? } else { x.weg?[0] / x.minuten(m.minute).max(1) as f32 }))).collect();
    if v.len() < 10 { return vec![]; }
    let schnitt = v.iter().map(|x| x.2).sum::<f32>() / v.len() as f32;
    v.sort_by(|a, b| b.2.total_cmp(&a.2));
    v.into_iter().take(3).map(|(p, k, x)| (p, k, if km.is_some() { format!("{} km", crate::fl27werte::dez1(x)) } else { format!("{:.0} %", 100.0 * x / schnitt) })).collect()
}

/// The own club's run before this match (competitive matches, all seasons): wins in a row, unbeaten or without a win,
/// from the lengths in the rule file. None when there is no run worth a picture.
pub fn serie(c: &Career) -> Option<String> {
    let l: Vec<&crate::spielgefuehl::SpielZeile> = c.spiele.iter().filter(|x| !x.freundschaft).collect();
    let lauf = |f: &dyn Fn(&&crate::spielgefuehl::SpielZeile) -> bool| l.iter().rev().take_while(|x| f(x)).count();
    let (s, u, o) = (lauf(&|x| x.tore > x.gegentore), lauf(&|x| x.tore >= x.gegentore), lauf(&|x| x.tore <= x.gegentore));
    if s as f32 >= r("serie_siege") { Some(crate::tf!("ui.saison.serie_siege", s)) }
    else if u as f32 >= r("serie_ungeschlagen") { Some(crate::tf!("ui.saison.serie_ungeschlagen", u)) }
    else if o as f32 >= r("serie_ohne_sieg") { Some(crate::tf!("ui.saison.serie_ohne_sieg", o)) }
    else { None }
}

/// A goal of our match for its card: scorer, his club, minute, own goal, assist, and in a league his goals and place in
/// the scorer list (the season so far plus this match).
pub struct TorKarte { pub p: usize, pub klub: usize, pub minute: u32, pub eigentor: bool, pub vorlage: Option<usize>, pub liste: Option<(u32, usize)> }
fn torkarte_daten(c: &Career, m: &pesm_coaching_zone::live::MatchView, h: usize, a: usize, wo: Wo, seq: u32) -> Option<TorKarte> {
    let e = m.events.iter().find(|e| e.seq == seq)?;
    let idx = crate::livespiel::index(c, h, a);
    let eigentor = e.kind == pesm_coaching_zone::live::EventKind::OwnGoal;
    let wer = |slot: usize| m.players.iter().find(|p| p.side == e.side && p.slot == slot).and_then(|p| idx.get(&p.id).copied());
    let p = wer(e.slot)?;
    let klub = [h, a][e.side];
    let liste = match wo {
        Wo::Liga(l) if !eigentor => {
            let vorher = |q: usize| c.world.players[q].profil.ligen.iter().find(|x| x.l as usize == l).map_or(0, |x| x.goals as u32);
            let heute = m.players.iter().find(|x| x.side == e.side && x.slot == e.slot).map_or(0, |x| x.goals);
            let tore = vorher(p) + heute;
            Some((tore, 1 + c.world.players.iter().enumerate().filter(|(q, _)| *q != p && vorher(*q) > tore).count()))
        }
        _ => None,
    };
    Some(TorKarte { p, klub, minute: e.minute, eigentor, vorlage: e.other.filter(|_| !eigentor).and_then(wer), liste })
}
/// The goal card in the competition's look: banner "Goal" with the minute, photo with number, scorer, club, assist and
/// the scorer list.
fn torkarte(ui: &Ui, c: &Career, lk: &Look, cid: Option<u16>, k: &TorKarte) {
    let t = crate::inhalt::t;
    let kopf = format!("{} · {}'", t(if k.eigentor { "ui.tv.eigentor" } else { "ui.tv.tor" }), k.minute); // roh
    let mut z = vec![];
    if let Some(v) = k.vorlage { z.push((crate::tf!("ui.tv.vorlage", c.world.players[v].name), 15.0, 1.0)); }
    if let Some((tore, rang)) = k.liste { z.push((crate::tf!("ui.tv.torjaeger", tore, rang), 13.0, 0.85)); }
    spieler_quadrat(ui, c, lk, cid, &kopf, None, k.p, k.klub, &z);
}
/// A standout card as a square for the TV picture (the match report keeps the wide `karte`).
fn karte_quadrat(ui: &Ui, c: &Career, lk: &Look, cid: Option<u16>, klub: usize, k: &crate::herausragend::Karte) {
    let (gross, label, zusatz) = crate::herausragend::texte(k);
    spieler_quadrat(ui, c, lk, cid, crate::inhalt::t(&format!("ui.hr.kat.{}", k.kat)), k.note, k.p, klub, &[(format!("{gross} {label}"), 18.0, 1.0), (zusatz, 13.0, 0.8)]); // roh
}
/// Side of the square cards at the bottom right.
const Q: f32 = 280.0;
/// A text too wide for `maxw` gets smaller (title or plain type).
fn klein(ui: &Ui, s: &str, g: f32, maxw: f32, titel: bool) -> f32 { let m = if titel { ui.measure_title(s, g) } else { ui.measure_semi(s, g) }; if m > maxw { g * maxw / m } else { g } }
/// A player's square card: banner, photo with number, name, club and up to two lines (text, size, opacity).
fn spieler_quadrat(ui: &Ui, c: &Career, lk: &Look, cid: Option<u16>, kopf: &str, note: Option<f32>, p: usize, klub: usize, zeilen: &[(String, f32, f32)]) {
    let Some(se) = &lk.seite else { return };
    let w = Q;
    let schild = if note.is_some() { 0.68 } else { 0.86 };
    banner_mit(ui, Rect::new(0.0, 0.0, w, KOPF), lk, cid, kopf, schild, schild - 0.06);
    if let Some(n) = note { ui.note_pill(w - 28.0, KOPF / 2.0, n); }
    let bg = se.zeilen[0];
    let f = on(bg);
    draw_rectangle(0.0, KOPF, w, Q - KOPF, bg);
    let pl = &c.world.players[p];
    ui.player_photo_nr(w / 2.0, KOPF + 50.0, 38.0, pl.id, &pl.name, pl.no, lesbar(club_color(c, klub).0, bg, 1.8));
    let g = klein(ui, &pl.name, 22.0, w - 28.0, true);
    ui.title(&pl.name, (w - ui.measure_title(&pl.name, g)) / 2.0, KOPF + 120.0, g, f);
    let kl = &c.world.clubs[klub];
    let gk = klein(ui, &kl.name, 14.0, w - 52.0, false);
    let x = (w - ui.measure_semi(&kl.name, gk) - 24.0) / 2.0;
    seite_wappen(ui, x + 9.0, KOPF + 139.0, 9.0, kl, bg);
    ui.text_semi(&kl.name, x + 24.0, KOPF + 144.0, gk, alpha(f, 0.8));
    for (i, (s, g, a)) in zeilen.iter().enumerate() {
        ui.text_center(s, w / 2.0, KOPF + 178.0 + i as f32 * 26.0, klein(ui, s, *g, w - 28.0, false), alpha(f, *a));
    }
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
    c.world.derby(heim, gast).is_some()
        || [heim, gast].iter().any(|&k| gross.contains(&k) || c.world.derby(k, c.own).is_some() || (gespielt && nachbar(k)))
        || (gespielt && oben(heim) && oben(gast))
}
/// The table before the day and the biggest clubs of the competition, for `wichtig`.
fn vor_dem_tag(c: &Career, n: &Nebenher) -> (Vec<crate::world::Row>, Vec<usize>) {
    let vorher = n.rang_vorher(c);
    let mut gross: Vec<usize> = if vorher.is_empty() { n.andere.iter().flat_map(|x| [x.0, x.1]).collect() } else { vorher.iter().map(|z| z.club).collect() };
    gross.sort_by(|a, b| c.world.clubs[*b].rep.total_cmp(&c.world.clubs[*a].rep));
    gross.truncate(r("tv_gross") as usize);
    (vorher, gross)
}
/// The news elsewhere worth a picture: goals, red cards, final scores.
fn wichtige_tore(c: &Career, n: &Nebenher) -> Vec<crate::pages::Meldung> {
    let (vorher, gross) = vor_dem_tag(c, n);
    n.meldungen(c).into_iter().filter(|t| wichtig(c, t.0, t.1, &vorher, &gross)).collect()
}
/// The matches that began before ours, for the overview at the start: those that matter to us first, at most `tv_uebersicht_max`.
pub(crate) fn uebersicht(c: &Career, n: &Nebenher) -> Vec<(usize, usize, (i32, i32), Option<u32>)> {
    let (vorher, gross) = vor_dem_tag(c, n);
    let mut v = n.frueher_begonnen(c);
    v.sort_by_key(|x| !wichtig(c, x.0, x.1, &vorher, &gross));
    v.truncate(r("tv_uebersicht_max") as usize);
    v
}

/// The file the add-on reads (struct Head there): magic, number, width, height, milliseconds, place, then RGBA. Several
/// frames (stacked, each `b.height() / bilder` high) make a CTV2 with frame count and milliseconds per frame; one frame
/// stays CTV1, which older add-ons read too.
fn datei(b: &image::RgbaImage, nr: u32, ms: u32, platz: u32, bilder: u32, bild_ms: u32) -> Vec<u8> {
    let mut o = if bilder > 1 { b"CTV2".to_vec() } else { b"CTV1".to_vec() };
    for x in [nr, b.width(), b.height() / bilder, ms, platz] { o.extend(x.to_le_bytes()); }
    if bilder > 1 { for x in [bilder, bild_ms] { o.extend(x.to_le_bytes()); } }
    o.extend(b.as_raw());
    o
}
/// Frames of the table animation and their length: the first few hold the old order, then the rows slide.
const TAB_BILDER: u32 = 14;
const TAB_MS: u32 = 80;
fn tab_schritt(i: u32) -> f32 { ((i as f32 - 4.0) / (TAB_BILDER - 5) as f32).clamp(0.0, 1.0) }
/// Frames one under the other, as the add-on reads them.
fn stapeln(b: &[image::RgbaImage]) -> image::RgbaImage {
    let (w, h) = b[0].dimensions();
    image::RgbaImage::from_fn(w, h * b.len() as u32, |x, y| *b[(y / h) as usize].get_pixel(x, y % h))
}

/// Draws into a picture of w×h points; text is rasterised for the S times finer target.
fn malen(w: f32, h: f32, f: impl Fn()) -> image::RgbaImage {
    let rt = render_target((w * S) as u32, (h * S) as u32);
    push_camera_state();
    set_camera(&Camera2D { render_target: Some(rt.clone()), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, w, h)) });
    bild_dichte(Some(S));
    // twice: glyphs new to the font atlas in the first pass can come out blank (the atlas grows mid-picture)
    for _ in 0..2 { clear_background(Color::new(0.0, 0.0, 0.0, 0.0)); f(); }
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
/// The same for the player of the match with his figure.
pub const MANN: f32 = 218.0;
/// A standout player's card in the competition's look (herausragend.rs): photo with number in the club colour, name,
/// club, grade, the big value with its label and one line more. The TV picture and the match report draw the same.
/// `mann`: the player of the match, MANN high and without the photo, his figure is drawn into it by the page.
pub fn karte(ui: &Ui, c: &Career, lk: &Look, cid: Option<u16>, x: f32, y: f32, w: f32, klub: usize, k: &crate::herausragend::Karte, mann: bool) {
    let Some(se) = &lk.seite else { return };
    let titel = if mann { crate::inhalt::t("ui.werte.mann") } else { crate::inhalt::t(&format!("ui.hr.kat.{}", k.kat)) };
    banner_mit(ui, Rect::new(x, y, w, KOPF), lk, cid, titel, 0.86, 0.8);
    let (bg, yy) = (se.zeilen[0], y + KOPF);
    let f = on(bg);
    draw_rectangle(x, yy, w, if mann { MANN } else { KARTE } - KOPF, bg);
    let pl = &c.world.players[k.p];
    let pr = (w * 0.13).clamp(28.0, 44.0);
    // nothing is cut off: a text too wide gets smaller (title or plain type)
    let klein = |t: &str, g: f32, maxw: f32, titel: bool| { let m = if titel { ui.measure_title(t, g) } else { ui.measure(t, g) }; if m > maxw { g * maxw / m } else { g } };
    if !mann { ui.player_photo_nr(x + 14.0 + pr, yy + (KARTE - KOPF) / 2.0, pr, pl.id, &pl.name, pl.no, lesbar(club_color(c, klub).0, bg, 1.8)); }
    let tx = if mann { x + 248.0 } else { x + 2.0 * pr + 30.0 };
    let yy = if mann { yy + (MANN - KARTE) / 2.0 } else { yy };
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
        // a square card leaves the minute only a corner
        let (schild, g) = if self.w < 300.0 { (0.76, 18.0) } else { (0.68, 24.0) };
        banner_mit(self.ui, Rect::new(0.0, 0.0, self.w, KOPF), self.lk, self.cid, name, schild, schild - 0.02);
        let f = on(self.se.verlauf[1]);
        self.titel_rechts(rechts, self.w - 12.0, 30.0, g, (self.w * (1.0 - schild) - 30.0).clamp(36.0, 150.0), f);
    }
    /// Seven rows of the live table around the own club: the columns, zones and marks of the table page. Each row slides
    /// from its place in `vorher` to its new one (`e` 0 → 1); a club that went up or down gets a small arrow.
    fn tabelle(&self, n: &Nebenher, vorher: &[usize], e: f32) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        let l = c.league();
        let Some((pokal, rang)) = n.rang(c) else { return };
        let (ab, rel, pout, auf, po, euro) = liga_zonen(c, l);
        draw_rectangle(0.0, 0.0, w, 400.0, self.se.farben[1]);
        let ich = rang.iter().position(|z| z.club == c.own).unwrap_or(0);
        let von = ich.saturating_sub(3).min(rang.len().saturating_sub(7));
        let e = e * e * (3.0 - 2.0 * e);
        let mut zeilen: Vec<(usize, usize, f32)> = (0..rang.len()).map(|i| {
            let j = vorher.iter().position(|&k| k == rang[i].club).unwrap_or(i);
            (i, j, j as f32 + (i as f32 - j as f32) * e - von as f32)
        }).filter(|x| x.2 > -1.0 && x.2 < 7.0).collect();
        // the rows that move most are drawn last, over the others
        zeilen.sort_by_key(|x| x.0.abs_diff(x.1));
        for (i, j, pos) in zeilen {
            let z = &rang[i];
            let (y, rh) = (KOPF + pos * 35.0, 35.0);
            let bg = self.se.zeile(i, z.club == c.own);
            let f = on(bg);
            draw_rectangle(0.0, y, w, rh, bg);
            // Europe: the last 16 at once, the play-offs, out (as on the cup page)
            let zone = if pokal.is_some() { Some(if i < 8 { Theme::gut() } else if i < 24 { Theme::achtung() } else { Theme::problem() }) } else { tabellen_zone(i + 1, rang.len(), ab, &rel, &pout, auf, &po, &euro).map(zone_farbe) };
            if let Some(z) = zone { draw_rectangle(0.0, y + 1.0, 6.0, rh - 2.0, z); }
            let ty = y + rh * 0.7;
            // the old place until the row is half way
            self.titel_rechts(&(if e < 0.5 { j } else { i } + 1).to_string(), 38.0, ty, 20.0, 40.0, f);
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
            self.titel_rechts(&z.pts.to_string(), w - 20.0, ty, 23.0, 60.0, f);
            // up or down: a small arrow at the right edge, fading in with the move
            if i != j {
                let (cx, cy, d) = (w - 9.0, y + rh / 2.0, if i < j { -1.0 } else { 1.0 });
                draw_triangle(vec2(cx - 5.0, cy - 3.0 * d), vec2(cx + 5.0, cy - 3.0 * d), vec2(cx, cy + 4.0 * d), alpha(if i < j { Theme::gut() } else { Theme::problem() }, e));
            }
        }
        // the banner last: rows sliding in from above go under it
        self.kopf(pokal.map_or(&c.world.leagues[l].anzeige(), |k| &c.world.cups[k].name), &format!("{:.0}'", n.minute)); // roh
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
    /// The figures of both teams, as in CalcioM's live view, as a narrow panel: crests and score, then one row a figure.
    fn zahlen(&self, m: &pesm_coaching_zone::live::MatchView, besitz: Option<[u32; 2]>, h: usize, a: usize, name: &str) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        draw_rectangle(0.0, 0.0, w, 400.0, self.se.farben[1]);
        self.kopf(name, &format!("{}'", m.minute)); // roh
        let boden = self.se.zeilen[1];
        draw_rectangle(0.0, KOPF, w, 52.0, boden);
        let my = KOPF + 26.0;
        for (k, x) in [(h, 30.0), (a, w - 30.0)] { seite_wappen(ui, x, my, 17.0, &c.world.clubs[k], boden); }
        self.stand(m.score[0] as i32, m.score[1] as i32, w / 2.0, my, 24.0, boden);
        for (i, (l, x, dez)) in team_zahlen(m, besitz, None).iter().enumerate() {
            let y = KOPF + 52.0 + i as f32 * 30.0;
            let bg = self.se.zeile(i, false);
            let f = on(bg);
            draw_rectangle(0.0, y, w, 30.0, bg);
            let z = |x: f32| if *dez { format!("{x:.2}") } else { format!("{x:.0}") };
            self.titel(&z(x[0]), 14.0, y + 22.0, 18.0, 60.0, f);
            self.titel_rechts(&z(x[1]), w - 14.0, y + 22.0, 18.0, 60.0, f);
            ui.text_center(l, w / 2.0, y + 14.0, klein(ui, l, 13.0, w - 140.0, false), f);
            let (bx, bw) = (66.0, w - 132.0);
            let anteil = if x[0] + x[1] > 0.0 { x[0] / (x[0] + x[1]) } else { 0.5 };
            // club colours moved until they stand out from the row
            let [hc, ac] = <[Color; 2]>::from(crate::pages::paar_farben(c, h, a)).map(|x| lesbar(x, bg, 1.8));
            draw_rectangle(bx, y + 20.0, bw * anteil - 1.0, 4.0, hc);
            draw_rectangle(bx + bw * anteil + 1.0, y + 20.0, bw * (1.0 - anteil) - 1.0, 4.0, ac);
        }
    }
    /// The ground of a square card under its banner.
    fn grund(&self) -> Color { let bg = self.se.zeilen[0]; draw_rectangle(0.0, KOPF, self.w, Q - KOPF, bg); bg }
    /// The crowd: the number big, below it sold out or how full, and a derby as such.
    fn zuschauer(&self, (z, kap, voll): (u32, u32, bool), derby: bool, minute: u32, name: &str) {
        let (ui, w, t) = (self.ui, self.w, crate::inhalt::t);
        self.kopf(name, &format!("{minute}'")); // roh
        let f = on(self.grund());
        ui.text_center(t("ui.zuschauer.titel"), w / 2.0, KOPF + 58.0, 17.0, alpha(f, 0.8));
        let zahl = crate::world::ganzzahl(z);
        self.titel_mitte(&zahl, w / 2.0, KOPF + 118.0, klein(ui, &zahl, 44.0, w - 28.0, true), f);
        let zeile = if voll { t("ui.zuschauer.tv_ausverkauft").to_string() } else { crate::tf!("ui.zuschauer.voll", (z * 100 / kap.max(1)).to_string()) };
        ui.text_center(&zeile, w / 2.0, KOPF + 160.0, klein(ui, &zeile, 16.0, w - 28.0, false), f);
        if derby { ui.text_center(t("ui.zuschauer.derby"), w / 2.0, KOPF + 190.0, 16.0, f); }
    }
    /// News from another ground: both clubs one under the other with their goals, below the scorer, a red card or full time.
    fn tor(&self, t: &crate::pages::Meldung) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        let (heim, gast, st, e, _) = t;
        let ende = e.kind == crate::pages::ENDE;
        self.kopf(crate::inhalt::t("ui.tv.anderswo"), &if ende { crate::inhalt::t("ui.tv.endstand").to_string() } else { format!("{}'", e.min) }); // roh
        let bg = self.grund();
        let f = on(bg);
        let col = if kontrast(self.se.eigen, bg) > 1.3 { self.se.eigen } else { f };
        for (i, (k, tore)) in [(*heim, st.0), (*gast, st.1)].into_iter().enumerate() {
            let y = KOPF + 46.0 + i as f32 * 58.0;
            seite_wappen(ui, 30.0, y, 17.0, &c.world.clubs[k], bg);
            self.titel(&c.world.clubs[k].name.to_uppercase(), 56.0, y + 8.0, 20.0, w - 56.0 - 62.0, f);
            draw_rectangle(w - 50.0, y - 18.0, 36.0, 36.0, col);
            self.titel_mitte(&tore.to_string(), w - 32.0, y + 10.0, 26.0, on(col));
        }
        draw_rectangle(14.0, KOPF + 140.0, w - 28.0, 1.0, alpha(f, 0.3));
        let zeile = if ende { crate::inhalt::t("ui.tv.abpfiff").to_string() } else { c.world.players[e.pid].name.clone() };
        let g = klein(ui, &zeile, 18.0, w - 50.0, false);
        ui.text_center(&zeile, w / 2.0, KOPF + 184.0, g, f);
        // a red card: the card in front of the name
        if e.kind == 3 { draw_rectangle(w / 2.0 - ui.measure_semi(&zeile, g) / 2.0 - 16.0, KOPF + 170.0, 10.0, 14.0, hex(0xe5152f)); }
    }
    /// The scores of the matches that began before ours: one row each, over or with its minute.
    fn uebersicht(&self, l: &[(usize, usize, (i32, i32), Option<u32>)]) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(crate::inhalt::t("ui.tv.anderswo"), "");
        let mitte = (w - 56.0) / 2.0;
        for (i, (h, a, st, min)) in l.iter().enumerate() {
            let (y, bg) = (KOPF + 34.0 * i as f32, self.se.zeile(i, false));
            let f = on(bg);
            draw_rectangle(0.0, y, w, 34.0, bg);
            let (hn, an, platz) = (&c.world.clubs[*h], &c.world.clubs[*a], mitte - 72.0);
            seite_wappen(ui, 20.0, y + 17.0, 11.0, hn, bg);
            ui.text_semi(&hn.name, 38.0, y + 22.0, klein(ui, &hn.name, 15.0, platz, false), f);
            // the same boxes on both row colours
            self.stand(st.0, st.1, mitte, y + 17.0, 17.0, self.se.zeilen[1]);
            let g = klein(ui, &an.name, 15.0, platz, false);
            ui.text_semi(&an.name, 2.0 * mitte - 38.0 - ui.measure_semi(&an.name, g), y + 22.0, g, f);
            seite_wappen(ui, 2.0 * mitte - 20.0, y + 17.0, 11.0, an, bg);
            self.titel_rechts(&min.map_or_else(|| crate::inhalt::t("ui.tv.endstand").to_string(), |m| format!("{m}'")), w - 10.0, y + 23.0, 16.0, 50.0, f); // roh
        }
    }
    /// Where each team attacked: share of its actions in the last third down the left, through the centre, down the
    /// right (from its own direction of play).
    fn angriff(&self, x: [[u32; 3]; 2], h: usize, a: usize, minute: u32, _name: &str) {
        let (ui, c, w, t) = (self.ui, self.c, self.w, crate::inhalt::t);
        self.kopf(t("ui.tv.angriff"), &format!("{minute}'")); // roh
        let boden = self.se.zeilen[1];
        draw_rectangle(0.0, KOPF, w, 28.0, boden);
        let (x0, cw) = (64.0, (w - 76.0) / 3.0);
        for (j, k) in ["ui.tv.links", "ui.tv.mitte", "ui.tv.rechts"].iter().enumerate() { ui.text_center(t(k), x0 + cw * (j as f32 + 0.5), KOPF + 19.0, 13.0, on(boden)); } // roh
        let rh = (Q - KOPF - 28.0) / 2.0;
        for (i, (k, v)) in [h, a].iter().zip(x).enumerate() {
            let (y, bg) = (KOPF + 28.0 + i as f32 * rh, self.se.zeile(i, false));
            let f = on(bg);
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
    fn momentum(&self, kurve: &[f32], h: usize, a: usize, minute: u32) {
        let (c, w) = (self.c, self.w);
        self.kopf(crate::inhalt::t("ui.werte.momentum"), &format!("{minute}'")); // roh
        let bg = self.grund();
        let farben = <[Color; 2]>::from(crate::pages::paar_farben(c, h, a)).map(|x| lesbar(x, bg, 1.8));
        let r = Rect::new(52.0, KOPF + 20.0, w - 66.0, Q - KOPF - 40.0);
        for (i, k) in [h, a].into_iter().enumerate() { seite_wappen(self.ui, 27.0, r.y + r.h * (0.25 + 0.5 * i as f32), 17.0, &c.world.clubs[k], bg); }
        crate::pages::momentum_balken(r, kurve, farben, alpha(on(bg), 0.4), 90);
    }
    /// Who ran most: the first three with photo, name and kilometres (or per cent of the average while the unit is unclear).
    fn laufweg(&self, l: &[(usize, usize, String)], minute: u32) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(crate::inhalt::t("ui.werte.laufweg"), &format!("{minute}'")); // roh
        let rh = (Q - KOPF) / 3.0;
        for (i, (p, klub, wert)) in l.iter().enumerate() {
            let (y, bg) = (KOPF + i as f32 * rh, self.se.zeile(i, false));
            let f = on(bg);
            draw_rectangle(0.0, y, w, rh, bg);
            let pl = &c.world.players[*p];
            ui.player_photo_nr(36.0, y + rh / 2.0, 24.0, pl.id, &pl.name, pl.no, lesbar(club_color(c, *klub).0, bg, 1.8));
            self.titel(wert, 72.0, y + rh / 2.0 - 2.0, 24.0, w - 84.0, f);
            ui.text_semi(&pl.name, 72.0, y + rh / 2.0 + 19.0, klein(ui, &pl.name, 14.0, w - 84.0, false), alpha(f, 0.85));
        }
    }
    /// The own club's run before this match: crest, name and the run.
    fn serie(&self, text: &str, minute: u32, name: &str) {
        let (ui, c, w) = (self.ui, self.c, self.w);
        self.kopf(name, &format!("{minute}'")); // roh
        let bg = self.grund();
        let f = on(bg);
        seite_wappen(ui, w / 2.0, KOPF + 62.0, 32.0, c.club(), bg);
        let n = c.club().name.to_uppercase();
        self.titel_mitte(&n, w / 2.0, KOPF + 130.0, klein(ui, &n, 18.0, w - 28.0, true), alpha(f, 0.8));
        self.titel_mitte(text, w / 2.0, KOPF + 176.0, klein(ui, text, 26.0, w - 28.0, true), f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The first `n` of the news in the tests: Tor(k) of match k, in this minute of the day.
    fn bis(n: usize) -> Vec<(usize, f32)> { [5.0, 25.0, 40.0, 61.0, 62.0, 63.0, 64.0].iter().copied().enumerate().take(n).collect() }
    const IMMER: Lage = Lage { pause: true, laeuft: true };
    #[test]
    fn reihenfolge_der_einblendungen() {
        let (t, z): (&[u32], &[u32]) = (&[20, 60], &[40, 75]);
        let f = [(Art::Tabelle, t), (Art::Zahlen, z)];
        let mut s = Stand::default();
        let a = (1, 2, 3);
        // joined in minute 30 with two goals elsewhere: nothing of what was before
        assert_eq!(s.naechstes(a, 30, 30.0, &bis(2), &f, IMMER, 0.0), None);
        // minute 40 and a goal at once: the goal first, then the figures, one at a time, each once
        assert_eq!(s.naechstes(a, 40, 40.0, &bis(3), &f, IMMER, 1.0), Some(Art::Tor(2)));
        s.frei = 7.0;
        assert_eq!(s.naechstes(a, 41, 41.0, &bis(3), &f, IMMER, 2.0), None);
        assert_eq!(s.naechstes(a, 41, 41.0, &bis(3), &f, IMMER, 8.0), Some(Art::Zahlen));
        assert_eq!(s.naechstes(a, 42, 42.0, &bis(3), &f, IMMER, 9.0), None);
        // two goals in one beat keep their order; the minute jumped over 60
        assert_eq!(s.naechstes(a, 62, 62.0, &bis(5), &f, IMMER, 10.0), Some(Art::Tor(3)));
        assert_eq!(s.naechstes(a, 62, 62.0, &bis(5), &f, IMMER, 11.0), Some(Art::Tor(4)));
        assert_eq!(s.naechstes(a, 62, 62.0, &bis(5), &f, IMMER, 12.0), Some(Art::Tabelle));
        // goals that come while others wait keep the order they fell in
        s.frei = 99.0;
        assert_eq!(s.naechstes(a, 63, 63.0, &bis(6), &f, IMMER, 13.0), None);
        assert_eq!(s.naechstes(a, 64, 64.0, &bis(7), &f, IMMER, 14.0), None);
        s.frei = 0.0;
        assert_eq!(s.naechstes(a, 64, 64.0, &bis(7), &f, IMMER, 15.0), Some(Art::Tor(5)));
        assert_eq!(s.naechstes(a, 64, 64.0, &bis(7), &f, IMMER, 16.0), Some(Art::Tor(6)));
        // another match starts from nothing
        assert_eq!(s.naechstes((2, 2, 3), 0, 0.0, &bis(0), &f, IMMER, 13.0), None);
        assert_eq!(s.naechstes((2, 2, 3), 20, 20.0, &bis(0), &f, IMMER, 14.0), Some(Art::Tabelle));
        // the crowd once, at its minute, after the figures due at the same time
        let mut s = Stand::default();
        let g = [(Art::Zahlen, &[80][..]), (Art::Zuschauer, &[80][..])];
        assert_eq!(s.naechstes(a, 1, 1.0, &bis(0), &g, IMMER, 0.0), None);
        assert_eq!(s.naechstes(a, 80, 80.0, &bis(0), &g, IMMER, 1.0), Some(Art::Zahlen));
        assert_eq!(s.naechstes(a, 81, 81.0, &bis(0), &g, IMMER, 2.0), Some(Art::Zuschauer));
        assert_eq!(s.naechstes(a, 85, 85.0, &bis(0), &g, IMMER, 3.0), None);
    }
    /// Fabian 25.12.: only live news from elsewhere. Whatever fell before the last look never comes, however late it turns
    /// up in the list; several goals of one match are one card, and news that waited too long is dropped.
    #[test]
    fn nur_live_von_anderen_plaetzen() {
        let (a, f) = ((1, 2, 3), [(Art::Tabelle, &[46][..])]);
        let mut s = Stand::default();
        assert!(s.neues_spiel(a, 1, 1111.0));
        assert_eq!(s.naechstes(a, 1, 1111.0, &[], &f, IMMER, 0.0), None);
        // the results of the afternoon turn up only now (drawn late, switched on late): quiet
        let alt = [(7, 940.0), (7, 1000.0), (8, 1035.0), (8, 1111.0)];
        assert_eq!(s.naechstes(a, 2, 1112.0, &alt, &f, IMMER, 1.0), None);
        // three goals in one beat, two of them in one match: two cards, not three
        let neu = [(7, 940.0), (7, 1113.0), (8, 1114.0), (7, 1115.0)];
        s.frei = 5.0;
        assert_eq!(s.naechstes(a, 5, 1115.0, &neu, &f, IMMER, 2.0), None);
        assert_eq!(s.naechstes(a, 5, 1115.0, &neu, &f, IMMER, 6.0), Some(Art::Tor(8)));
        // the other one waits behind a long picture until it is old: dropped
        s.frei = 40.0;
        assert_eq!(s.naechstes(a, 6, 1116.0, &neu, &f, IMMER, 7.0), None);
        assert_eq!(s.naechstes(a, 9, 1119.0, &neu, &f, IMMER, 2.0 + r("tv_tor_verfall") as f64 + 10.0), None);
        // a pause of the game, then the same again: nothing twice
        assert_eq!(s.naechstes(a, 9, 1119.0, &neu, &f, IMMER, 500.0), None);
        // our match starts again from the first minute: a new first look
        assert!(!s.neues_spiel(a, 9, 1119.0));
        s.minute = 30;
        assert!(s.neues_spiel(a, 1, 1111.0));
        assert_eq!(s.naechstes(a, 3, 1113.0, &neu[..2], &f, IMMER, 600.0), Some(Art::Tor(7)));
    }
    /// The overview waits for the ball, comes before the news and only once.
    #[test]
    fn uebersicht_einmal_zum_anpfiff() {
        let (a, mut s) = ((1, 2, 3), Stand::default());
        assert!(s.neues_spiel(a, 1, 1111.0));
        s.warten.push_back((Art::Uebersicht, 0.0));
        assert_eq!(s.naechstes(a, 1, 1111.0, &[], &[], Lage { pause: true, laeuft: false }, 100.0), None, "teams walk in");
        assert_eq!(s.naechstes(a, 2, 1112.0, &[(7, 1112.0)], &[], IMMER, 101.0), Some(Art::Uebersicht));
        assert_eq!(s.naechstes(a, 2, 1112.0, &[(7, 1112.0)], &[], IMMER, 110.0), Some(Art::Tor(7)));
        assert!(!s.neues_spiel(a, 2, 1112.0));
        assert_eq!(s.naechstes(a, 3, 1113.0, &[(7, 1112.0)], &[], IMMER, 120.0), None);
    }
    /// Fabian 3.12.: big pictures never over running play; they wait for a break and drop when too old, news from
    /// elsewhere comes at once, the goal card of our match once the ball runs again after the replay.
    #[test]
    fn grosse_bilder_nur_in_pausen() {
        let (a, f) = ((1, 2, 3), [(Art::Tabelle, &[20][..]), (Art::Angriff, &[30][..])]);
        let mut s = Stand::default();
        s.neues_spiel(a, 10, 10.0);
        let ev = |v: &[(u32, bool, bool)]| v.to_vec();
        // first look: the events so far stay quiet, play runs
        let l = s.beobachten(100, &ev(&[(1, true, true)]), 0.0);
        assert_eq!(l, Lage { pause: false, laeuft: true });
        assert_eq!(s.naechstes(a, 10, 10.0, &bis(0), &f, l, 0.0), None);
        // minute 20 in open play: the table waits, a goal elsewhere does not
        let l = s.beobachten(110, &ev(&[(1, true, true)]), 2.0);
        assert_eq!(s.naechstes(a, 20, 20.0, &[(0, 20.0)], &f, l, 2.0), Some(Art::Tor(0)));
        assert_eq!(s.naechstes(a, 21, 21.0, &[(0, 20.0)], &f, l, 3.0), None);
        // a corner: a break for a few seconds, the table now
        let l = s.beobachten(120, &ev(&[(1, true, true), (2, true, false)]), 4.0);
        assert!(l.pause && l.laeuft);
        assert_eq!(s.naechstes(a, 22, 22.0, &[(0, 20.0)], &f, l, 4.0), Some(Art::Tabelle));
        // minute 30 due, no break for longer than the rule allows: dropped
        let mut t = 20.0;
        let mut u = 130;
        let mut l = s.beobachten(u, &ev(&[(2, true, false)]), t);
        assert_eq!(s.naechstes(a, 30, 30.0, &[(0, 20.0)], &f, l, t), None);
        while t < 20.0 + r("tv_verfall") as f64 + 5.0 { t += 2.0; u += 5; l = s.beobachten(u, &ev(&[(2, true, false)]), t); assert_eq!(s.naechstes(a, 31, 31.0, &[(0, 20.0)], &f, l, t), None); }
        let l = s.beobachten(u, &ev(&[(2, true, false)]), t + 10.0);
        assert!(l.pause && !l.laeuft, "touches standing still: a break");
        assert_eq!(s.naechstes(a, 32, 32.0, &[(0, 20.0)], &f, l, t + 10.0), None, "the old picture was dropped");
        // our goal: its card not during the celebration and replay, but once play restarts
        let t = t + 20.0;
        let l = s.beobachten(u + 1, &ev(&[(2, true, false), (3, true, true)]), t);
        assert_eq!(s.naechstes(a, 33, 33.0, &[(0, 20.0)], &f, l, t), None);
        let l = s.beobachten(u + 1, &[], t + 30.0);
        assert_eq!(s.naechstes(a, 34, 34.0, &[(0, 20.0)], &f, l, t + 30.0), None, "replay: the clock stands");
        let l = s.beobachten(u + 9, &[], t + 32.0);
        assert_eq!(s.naechstes(a, 34, 34.0, &[(0, 20.0)], &f, l, t + 32.0), Some(Art::EigenesTor(3)));
    }
    #[test]
    fn herausragend_zur_halbzeit_und_live() {
        let (mut s, a, z) = (Stand::default(), (1, 2, 3), [45, 90]);
        let mut schritt = |s: &mut Stand, min: u32, alle: &[usize]| { s.herausragend(a, min, alle, &z, 3, Some(10), 1.0); s.frei = 0.0; s.naechstes(a, min, min as f32, &bis(0), &[], IMMER, 1.0) };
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
    /// Other grounds: red cards and the final score come with the goals, in clock order.
    #[test]
    fn rote_karten_und_endstand_anderswo() {
        use crate::world::{MatchEvent, MatchResult};
        let c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let k = c.world.leagues[c.league()].teams.clone();
        let e = |min: u8, side: u8, kind: u8| MatchEvent { min, side, kind, pid: 0, pid2: None };
        let res = MatchResult { h: k[0], a: k[1], hg: 2, ag: 0, events: vec![e(10, 0, 0), e(30, 1, 3), e(30, 1, 2), e(80, 0, 0)], ..Default::default() };
        let arten = |minute: f32| Nebenher { eigen: (k[2], k[3], 0, 0), andere: vec![(k[0], k[1], &res)], minute }.meldungen(&c).iter().map(|x| (x.3.kind, x.2)).collect::<Vec<_>>();
        assert_eq!(arten(50.0), [(0, (1, 0)), (3, (1, 0))]);
        assert_eq!(arten(90.0), [(0, (1, 0)), (3, (1, 0)), (0, (2, 0)), (crate::pages::ENDE, (2, 0))]);
    }
    /// The own club's run before the match, from the rule file's lengths.
    #[test]
    fn serie_aus_den_letzten_spielen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let sp = |t: u8, g: u8| crate::spielgefuehl::SpielZeile { abs: 0, season: 0, wettbewerb: String::new(), gegner: 0, heim: true, tore: t, gegentore: g, derby: false, verein: String::new(), freundschaft: false };
        c.spiele = vec![sp(0, 1), sp(2, 0), sp(1, 0), sp(3, 1)];
        assert_eq!(serie(&c), Some(crate::tf!("ui.saison.serie_siege", 3)));
        c.spiele.push(sp(1, 1));
        assert_eq!(serie(&c), None, "four unbeaten is not yet a run");
        c.spiele.push(crate::spielgefuehl::SpielZeile { freundschaft: true, ..sp(0, 5) });
        c.spiele.push(sp(2, 2));
        assert_eq!(serie(&c), Some(crate::tf!("ui.saison.serie_ungeschlagen", 5)), "friendlies do not count");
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
        let b = datei(&image::RgbaImage::new(3, 2), 7, 9000, 1, 1, 80);
        assert_eq!((&b[..4], b.len()), (&b"CTV1"[..], 24 + 3 * 2 * 4));
        assert_eq!(b[4..24].chunks(4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).collect::<Vec<_>>(), [7, 3, 2, 9000, 1]);
        // three frames of 3×2, one under the other: CTV2 with the frame height, count and length
        let b = datei(&stapeln(&[image::RgbaImage::new(3, 2), image::RgbaImage::new(3, 2), image::RgbaImage::from_pixel(3, 2, image::Rgba([1, 2, 3, 4]))]), 8, 3000, 1, 3, 80);
        assert_eq!((&b[..4], b.len()), (&b"CTV2"[..], 32 + 3 * 6 * 4));
        assert_eq!(b[4..32].chunks(4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).collect::<Vec<_>>(), [8, 3, 2, 3000, 1, 3, 80]);
        assert_eq!(&b[32 + 3 * 4 * 4..32 + 3 * 4 * 4 + 4], [1, 2, 3, 4], "the last frame comes last");
        assert_eq!((tab_schritt(0), tab_schritt(4), tab_schritt(TAB_BILDER - 1)), (0.0, 0.0, 1.0));
    }
}
