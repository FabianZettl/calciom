//! TV graphics over the running FL27: live table, goals on other grounds, match figures. CalcioM draws each picture and
//! writes it to a file, the ReShade add-on (addon/calciom-tv.cpp) shows it. No add-on in the game folder: nothing is written.
use crate::game::{Career, Wo};
use crate::pages::{anzahl, banner_mit, club_color, seite_wappen, spieltage, wo_look, Look, Nebenher, Page, View};
use crate::tvkarten::{self as tk, Bild, Breit, Q};
use crate::tvlook::TvLook;
use crate::ui::*;
use macroquad::prelude::*;
use pesm_coaching_zone::live::{EventKind as K, MatchView};

const ADDON: &str = "calciom-tv.addon64"; // roh
/// Pictures are drawn at twice their size and averaged down (smooth corners and text).
const S: f32 = 2.0;

/// Tor(home club): the latest news from another ground (goal, red card, final score); Uebersicht: the scores of the matches
/// that began before ours, once at the start; EigenesTor(seq): a goal of our match with its card; Einzel(i): one
/// figure of the match, the i-th of `tv_einzel`; Stand: the score at half-time; Mann: the player of the match so far; Naechste, Offene: our next matches, those of
/// the matchday still to come; Wechsel(seq), Karte(seq): a substitution, a card in our match; Serie: a story before the match.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Art { Tor(usize), Tabelle, Einzel(u8), Herausragend(usize), Zuschauer, Angriff, Serie, Momentum, Laufweg, EigenesTor(u32), Uebersicht,
    Stand, Mann, Naechste, Offene, Wechsel(u32), Karte(u32), Xg, Besitz, Beste, Paraden, Positionen, Stadion }
/// The statistics cards that take turns: with more of them due than a half may have, the match day decides which come.
const REIHUM: [Art; 13] = [Art::Zuschauer, Art::Angriff, Art::Serie, Art::Momentum, Art::Laufweg, Art::Naechste, Art::Offene, Art::Xg, Art::Besitz, Art::Beste, Art::Paraden, Art::Positionen, Art::Stadion];
impl Art {
    /// Pictures that wait for a break in the match (Fabian 3.12.: they cover part of the play).
    fn gross(self) -> bool { !matches!(self, Art::Tor(_) | Art::EigenesTor(_) | Art::Uebersicht | Art::Wechsel(_) | Art::Karte(_)) }
    /// Which of those waiting comes first; a goal of our match always wins.
    fn rang(self) -> u8 { match self { Art::EigenesTor(_) => 0, Art::Tor(_) | Art::Uebersicht | Art::Wechsel(_) | Art::Karte(_) => 1, Art::Stand => 3, Art::Mann => 4, Art::Tabelle | Art::Einzel(_) => 5, _ => 6 } }
    fn reihum(self) -> bool { REIHUM.contains(&self) }
    fn statistik(self) -> bool { self.reihum() || matches!(self, Art::Tabelle | Art::Herausragend(_)) }
    /// His place in today's turn.
    fn dran(self, tag: u32) -> u32 { let n = REIHUM.len() as u32; let i = REIHUM.iter().position(|a| *a == self).unwrap_or(0) as u32; (i * 5 + tag * 7 + tag / n) % n }
}
/// Parts of a match with a limit of their own: first half, half-time, second half, full time.
fn abschnitt(minute: u32) -> usize { match minute { 0..=44 => 0, 45 => 1, 46..=89 => 2, _ => 3 } }
/// How many statistics cards a part may have.
fn hoechstens(teil: usize) -> u32 { r(if teil % 2 == 0 { "tv_max_lauf" } else { "tv_max_pause" }) as u32 } // roh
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
    /// The full-time round was due by the minute; else the cards of the read-back result wait here (`abpfiff`; None: the final score).
    ende_da: bool, abpfiff: std::collections::VecDeque<(Option<crate::herausragend::Karte>, usize, Wo)>,
    /// Breaks: touches and passes so far and since when they stand still, the last event looked at, end of a dead-ball break.
    umfang: u32, ruhe_seit: f64, seq: Option<u32>, pause_bis: f64,
    /// The clubs in the order the live table showed them last in this match (its rows slide from there).
    tab: Vec<usize>,
    /// Statistics cards so far per part of the match (`abschnitt`), expected goals per minute followed, the half-time score
    /// was queued, single figures shown (half, `Wert`).
    zahl: [u32; 4], xg: Vec<(u32, [f32; 2])>, hz: bool, einzel: Vec<(usize, usize)> }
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
        let neu = |l: &[u32], ab: u32| l.iter().copied().find(|&m| m > ab && m <= minute);
        for (art, l) in faellig {
            let Some(m) = neu(l, self.minute).filter(|_| !self.wartet(*art)) else { continue };
            let teil = abschnitt(m);
            if art.reihum() {
                // the room left in this part, less what comes for certain; those still due in it take turns
                let kommt = |a: &Art, l: &[u32]| a == art || l.iter().any(|&x| x > self.minute && abschnitt(x) == teil && !self.wartet(*a));
                let sicher = faellig.iter().filter(|(a, l)| a.statistik() && !a.reihum() && kommt(a, l)).count() as u32;
                let vor_mir = faellig.iter().filter(|(a, l)| a.reihum() && a != art && kommt(a, l) && a.dran(spiel.0) < art.dran(spiel.0)).count() as u32;
                if self.zahl[teil] + sicher + vor_mir >= hoechstens(teil) { continue; }
            }
            if art.statistik() { self.zahl[teil] += 1; }
            self.warten.push_back((*art, jetzt));
        }
        self.minute = self.minute.max(minute);
        self.uhr = self.uhr.max(uhr);
        let (verfall, tor_verfall) = (r("tv_verfall") as f64, r("tv_tor_verfall") as f64);
        let bis = |k: &str| minute <= r(k) as u32;
        self.warten.retain(|(a, t)| match a {
            Art::Tor(_) | Art::Wechsel(_) | Art::Karte(_) => jetzt - t <= tor_verfall,
            Art::Stand => minute <= 50,
            Art::Naechste | Art::Offene => bis("tv_ausblick_bis") && jetzt - t <= verfall,
            a => !a.gross() || jetzt - t <= verfall,
        });
        if jetzt < self.frei { return None; }
        let ruhe = self.ruhe_seit;
        let ok = |a: &(Art, f64)| match a.0 { Art::EigenesTor(_) => lage.laeuft && ruhe - a.1 >= r("tv_ruhe_sekunden") as f64, Art::Uebersicht => lage.laeuft, x if x.gross() => lage.pause, _ => true };
        let i = (0..self.warten.len()).filter(|&i| ok(&self.warten[i])).min_by_key(|&i| self.warten[i].0.rang())?;
        self.warten.remove(i).map(|x| x.0)
    }
    /// Standout cards (herausragend.rs): at the minutes of the rule file the best `max`, in between a player newly above a
    /// threshold once, at most one every `abstand` minutes. `alle`: who is above now, best first. Call before `naechstes`.
    fn herausragend(&mut self, spiel: (u32, usize, usize), minute: u32, alle: &[usize], zeiten: &[u32], max: usize, abstand: Option<u32>, jetzt: f64) {
        if self.spiel != Some(spiel) { return; }
        let Some(vor) = self.h_min else { (self.h_min, self.drueber) = (Some(minute), alle.to_vec()); return };
        let zeigen = |s: &mut Self, p: usize| { if !s.wartet(Art::Herausragend(p)) { s.warten.push_back((Art::Herausragend(p), jetzt)); s.zahl[abschnitt(minute)] += 1; } s.gezeigt.push(p); };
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

/// CalcioM saw the final whistle and took the result over (spieltag.rs): the final score with its scorers, then the full-time
/// cards from that result, unless the minute already brought them. They come while FL27 still shows the match's end.
pub fn abpfiff(c: &Career, wo: Wo) {
    let Some(res) = &c.last_result else { return };
    if !c.feature("tv") { return; } // roh
    STAND.with(|s| {
        let s = &mut s.borrow_mut().0;
        if c.feature("tv_stand") { s.abpfiff.push_back((None, res.h, wo)); } // roh
        if s.ende_da || !c.feature("herausragend") { return; } // roh
        s.ende_da = true;
        s.abpfiff.extend(crate::herausragend::auswahl(&crate::herausragend::aus_ergebnis(res)).into_iter().take(crate::regeln::f("herausragend", "tv.je_runde") as usize).map(|k| { let klub = [res.h, res.a][k.seite as usize]; (Some(k), klub, wo) }));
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

/// A finished picture: its frames, seconds on screen, place as in the add-on (0 bottom centre, 1 left middle, 2 bottom right).
type Fertig = (Vec<image::RgbaImage>, f32, u32);
/// The match on the screen with everything the cards take their numbers from.
struct Partie<'a> { ui: &'a Ui, c: &'a Career, m: &'a MatchView, e: &'a crate::fl27::Extra, t: (Wo, usize), h: usize, a: usize, n: Nebenher<'a>,
    /// Matches run beside ours: league and European cups.
    liga: bool,
    /// The competition's name in the heads.
    name: String,
    /// The preview: what its made-up match lacks is made up too.
    probe: bool }
impl Partie<'_> {
    fn an(&self, f: &str) -> bool { self.c.feature(f) }
    fn tore(&self) -> Vec<crate::pages::Meldung> { if self.liga && self.an("tormeldungen") { wichtige_tore(self.c, &self.n) } else { vec![] } } // roh
    fn frueher(&self) -> Vec<(usize, usize, (i32, i32), Option<u32>)> {
        if !self.liga || !self.an("tormeldungen") { return vec![]; } // roh
        let v = uebersicht(self.c, &self.n);
        // the preview may have no earlier match: those of the same time
        if self.probe && v.is_empty() { return self.n.live(self.c).into_iter().filter(|x| x.2 >= 0 && x.0 != self.h).take(6).map(|x| (x.0, x.1, (x.2, x.3), Some(self.m.minute))).collect(); }
        v
    }
    fn zeilen(&self) -> Vec<crate::herausragend::Zeile> { crate::herausragend::aus_live(self.c, self.m, self.h, self.a) }
    fn karten(&self) -> Vec<crate::herausragend::Karte> { if self.an("herausragend") { crate::herausragend::alle(&self.zeilen()) } else { vec![] } } // roh
    fn kurve(&self) -> Vec<f32> { crate::fl27werte::momentum(&self.e.druck, &self.e.pausen) }
    fn laeufer(&self) -> Vec<(usize, usize, String)> { laeufer(self.c, self.m, self.e, self.h, self.a) }
    fn klub(&self, seite: usize) -> usize { [self.h, self.a][seite] }
    /// The CalcioM player on a place of FL27's line-up.
    fn wer(&self, seite: usize, slot: usize) -> Option<usize> {
        let idx = crate::livespiel::index(self.c, self.h, self.a);
        self.m.players.iter().find(|p| p.side == seite && p.slot == slot).and_then(|p| idx.get(&p.id).copied())
    }
    /// The best three so far by grade.
    fn beste(&self) -> Vec<(usize, usize, String)> {
        let mut v: Vec<_> = self.zeilen().into_iter().filter(|z| crate::statistik::get(&z.s, crate::statistik::MIN) as f32 >= r("tv_beste_ab").min(self.m.minute as f32)).filter_map(|z| Some((z.p, self.klub(z.seite as usize), z.note?))).collect();
        v.sort_by(|a, b| b.2.total_cmp(&a.2));
        v.into_iter().take(3).map(|(p, k, n)| (p, k, crate::fl27werte::dez1(n))).collect()
    }
    /// Keepers with saves enough, most first.
    fn paraden(&self) -> Vec<(usize, usize, String)> {
        let mut v: Vec<_> = self.zeilen().into_iter().map(|z| (z.p, self.klub(z.seite as usize), crate::statistik::get(&z.s, crate::statistik::PARADEN))).filter(|x| x.2 as f32 >= r("tv_paraden_ab")).collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.2));
        v.into_iter().take(2).map(|(p, k, n)| (p, k, anzahl("ui.tv.paraden_n", n))).collect()
    }
    /// Our next matches after today: the clubs, day and time.
    fn naechste(&self) -> Vec<(usize, usize, String, String)> {
        let d = self.c.world.day;
        self.c.own_fixtures().into_iter().filter(|x| x.1.day > d && x.1.hg < 0).take(3).map(|x| self.termin(&x.1)).collect()
    }
    fn termin(&self, f: &crate::world::Fixture) -> (usize, usize, String, String) {
        let tag = crate::date::short(self.c.world.season, f.day);
        (f.h, f.a, tag.get(..tag.len().saturating_sub(4)).unwrap_or(&tag).trim_end_matches('/').to_string(), crate::ligaregeln::zeit_text(f.zeit))
    }
    /// What the matchday of our league still has to come: later today or on another day.
    fn offene(&self) -> Vec<(usize, usize, String, String)> {
        let Wo::Liga(l) = self.t.0 else { return vec![] };
        let heute = self.c.world.day;
        let eigen = Nebenher::zeit(self.c, self.h, self.a);
        let spaeter = |f: &crate::world::Fixture| f.hg < 0 && (f.day > heute || f.day == heute && f.h != self.h && crate::pages::andere_minute(eigen, Nebenher::zeit(self.c, f.h, f.a), self.m.minute as f32).is_none());
        let tage = spieltage(&self.c.world.leagues[l].fixtures);
        let Some(tag) = tage.iter().find(|t| t.iter().any(|f| f.day == heute && f.h == self.h && f.a == self.a)) else { return vec![] };
        let mut v: Vec<_> = tag.iter().filter(|f| spaeter(f)).collect();
        // a match put off for weeks is not what this matchday waits for
        v.retain(|f| f.day <= heute + 4);
        v.into_iter().take(r("tv_offene_max") as usize).map(|f| self.termin(f)).collect()
    }
    /// The share of the last minutes, once so many were played.
    fn besitz10(&self) -> Option<[u32; 2]> { let n = r("tv_besitz_minuten") as u32; if self.m.minute < n { None } else { self.e.anteil(self.m.minute as usize - n as usize, self.m.minute as usize) } }
    /// Average place per player still on: side, number, depth and width 0..1. The grid was read during a first half only
    /// (docs/FL27_SPEICHER_ARTEN.md), so the card comes only then and only with both elevens complete.
    fn positionen(&self) -> Vec<(u8, u32, f32, f32)> {
        let v: Vec<_> = self.e.plaetze.iter().filter(|x| x.auf && x.raster.iter().any(|&n| n > 0)).filter_map(|x| {
            let nr = self.m.players.iter().find(|p| p.id == x.pid).and_then(|p| p.number).unwrap_or(0);
            Some((x.side, nr, crate::fl27::reihe(&x.raster)? / (crate::fl27::RASTER_REIHEN - 1) as f32, crate::fl27::spalte(&x.raster)? / (crate::fl27::RASTER_SPALTEN - 1) as f32))
        }).collect();
        if [0, 1].iter().all(|s| v.iter().filter(|x| x.0 == *s).count() >= 10) { v } else { vec![] }
    }
    /// The player of the match as it stands, by the rule of the match report (fl27werte::mann_des_spiels).
    fn mann(&self) -> Option<(usize, usize, f32)> {
        let z = self.zeilen();
        let idx = crate::livespiel::index(self.c, self.h, self.a);
        let xi = |s: usize| self.m.players.iter().filter(|p| p.side == s).filter_map(|p| idx.get(&p.id).map(|&q| (String::new(), q))).collect();
        let res = crate::world::MatchResult { h: self.h, a: self.a, hg: self.m.score[0] as u8, ag: self.m.score[1] as u8, xi_h: xi(0), xi_a: xi(1),
            minutes: z.iter().map(|x| (x.p, crate::statistik::get(&x.s, crate::statistik::MIN).min(120) as u8)).collect(), ratings: z.iter().filter_map(|x| Some((x.p, x.note?))).collect(),
            events: self.m.events.iter().filter(|e| e.kind == K::OwnGoal).filter_map(|e| Some(crate::world::MatchEvent { min: e.minute as u8, side: e.side as u8, kind: 1, pid: self.wer(e.side, e.slot)?, pid2: None })).collect(),
            stat: z.iter().map(|x| { let mut s = x.s.clone(); s[crate::statistik::VORLAGEN] = self.m.players.iter().find(|p| idx.get(&p.id) == Some(&x.p)).map_or(0, |p| p.assists); (x.p, s) }).collect(), ..Default::default() };
        let p = crate::fl27werte::mann_des_spiels(&res)?;
        Some((p, self.klub(res.seite(p) as usize), res.ratings.iter().find(|x| x.0 == p)?.1))
    }
    fn stand(&self) -> (usize, usize, [u32; 2]) { (self.h, self.a, self.m.score) }
    fn mann_karte(&self) -> Option<Breit> {
        let (p, klub, note) = self.mann()?;
        let idx = crate::livespiel::index(self.c, self.h, self.a);
        let x = self.m.players.iter().find(|x| idx.get(&x.id) == Some(&p))?;
        let t = crate::inhalt::t;
        let tat: Vec<String> = [(x.goals, "ui.duell.tore"), (x.assists, "ui.duell.vorlagen"), (x.saves, "ui.tv.paraden_n")].into_iter().filter(|z| z.0 > 0).map(|z| anzahl(z.1, z.0)).collect(); // roh
        let mut zahlen = vec![];
        if x.shots > 0 { zahlen.push(crate::tf!("ui.tv.schuesse", x.shots, x.on_target)); }
        if x.passes > 0 { zahlen.push(crate::tf!("ui.tv.paesse", x.passes_ok * 100 / x.passes)); }
        let zeilen = [tat.join("  ·  "), zahlen.join("  ·  ")].into_iter().filter(|z| !z.is_empty()).collect(); // roh
        Some(Breit { kopf: format!("{} · {}'", t("ui.werte.mann"), self.m.minute), p, klub, zeilen, wert: (crate::fl27werte::dez1(note), t("ui.award.note").into()), stand: self.stand(), fuss: self.name.clone() }) // roh
    }
    fn tor_karte(&self, seq: u32) -> Option<Breit> {
        let k = torkarte_daten(self.c, self.m, self.h, self.a, self.t.0, seq)?;
        let t = crate::inhalt::t;
        let zeilen = k.vorlage.map(|v| crate::tf!("ui.tv.vorlage", self.c.world.players[v].name)).into_iter().collect();
        let fuss = k.liste.map_or_else(|| self.name.clone(), |(tore, rang)| crate::tf!("ui.tv.torjaeger", tore, rang));
        Some(Breit { kopf: format!("{} · {}'", t(if k.eigentor { "ui.tv.eigentor" } else { "ui.tv.tor" }), k.minute), p: k.p, klub: k.klub, zeilen, // roh
            wert: k.saison.map_or(Default::default(), |n| (n.to_string(), t("ui.tv.saisontore").into())), stand: self.stand(), fuss })
    }
    /// One figure of the match for both sides (`WERTE`); None while it is not known.
    fn einzelwert(&self, k: usize, s: &Stand) -> Option<[f32; 2]> {
        let summe = |f: &dyn Fn(&pesm_coaching_zone::live::PlayerView) -> u32| [0, 1].map(|i| self.m.players.iter().filter(|p| p.side == i).map(f).sum::<u32>() as f32);
        Some(match k {
            0 => summe(&|p| p.shots),
            1 => summe(&|p| p.on_target),
            // corners come as events only, so they are whole only when the match was followed from the start
            2 => { if !self.probe && s.xg.first().is_none_or(|x| x.0 > 5) { return None; } [0, 1].map(|i| self.m.events.iter().filter(|e| e.kind == K::Corner && e.side == i).count() as f32) }
            3 => self.e.anteil(0, 120)?.map(|x| x as f32),
            4 => { let (p, ok) = (summe(&|p| p.passes), summe(&|p| p.passes_ok)); if p.iter().any(|x| *x < r("tv_einzel_paesse")) { return None; } [0, 1].map(|i| (ok[i] * 100.0 / p[i]).round()) }
            5 => summe(&|p| p.fouls),
            _ => self.m.xg,
        })
    }
    /// Who scored, per side of the club it counts for: "Kane 12', 64' (pen)".
    fn schuetzen(&self) -> [Vec<String>; 2] {
        let mut v: [Vec<(usize, bool, Vec<u32>)>; 2] = Default::default();
        for e in self.m.events.iter().filter(|e| matches!(e.kind, K::Goal | K::OwnGoal)) {
            let Some(p) = self.wer(e.side, e.slot) else { continue };
            let eigen = e.kind == K::OwnGoal;
            let l = &mut v[if eigen { 1 - e.side } else { e.side }];
            match l.iter_mut().find(|x| x.0 == p && x.1 == eigen) { Some(x) => x.2.push(e.minute), None => l.push((p, eigen, vec![e.minute])) }
        }
        v.map(|l| schuetzen_zeilen(self.c, l))
    }
    /// The cards with minutes in the rule file, as far as there is something to show now.
    fn faellig(&self, s: &Stand) -> Vec<(Art, Vec<u32>)> {
        let mut v: Vec<(Art, Vec<u32>)> = if self.an("tv_einzel") { minuten("tv_einzel").into_iter().enumerate().map(|(i, m)| (Art::Einzel(i as u8), vec![m])).collect() } else { vec![] }; // roh
        let mut wenn = |an: bool, art: Art, k: &str| if an { v.push((art, minuten(k))); };
        wenn(self.liga && self.n.rang(self.c).is_some(), Art::Tabelle, "tv_tabelle"); // roh
        wenn(self.an("zuschauer"), Art::Zuschauer, "tv_zuschauer"); // roh
        wenn(self.an("tv_angriff") && self.e.angriff.is_some(), Art::Angriff, "tv_angriff"); // roh
        wenn(geschichte(self.c, self.t.0, self.h, self.a).is_some(), Art::Serie, "tv_serie"); // roh
        wenn(self.an("tv_momentum") && self.kurve().len() > 1, Art::Momentum, "tv_momentum"); // roh
        wenn(self.an("tv_laufweg") && !self.laeufer().is_empty(), Art::Laufweg, "tv_laufweg"); // roh
        wenn(self.an("tv_mann") && self.mann().is_some(), Art::Mann, "tv_mann"); // roh
        let aus = self.an("tv_ausblick"); // roh
        wenn(aus && !self.naechste().is_empty(), Art::Naechste, "tv_naechste"); // roh
        wenn(aus && !self.offene().is_empty(), Art::Offene, "tv_offene"); // roh
        let verlauf = self.an("tv_verlauf"); // roh
        // the course is whole only when it was followed from the start
        wenn(verlauf && s.xg.first().is_some_and(|x| x.0 <= 5) && s.xg.len() > 5, Art::Xg, "tv_xg"); // roh
        wenn(verlauf && self.besitz10().is_some(), Art::Besitz, "tv_besitz"); // roh
        let beste = self.an("tv_beste"); // roh
        wenn(beste && self.beste().len() == 3, Art::Beste, "tv_beste"); // roh
        wenn(beste && !self.paraden().is_empty(), Art::Paraden, "tv_paraden"); // roh
        wenn(self.an("tv_positionen") && !self.positionen().is_empty(), Art::Positionen, "tv_positionen"); // roh
        wenn(self.an("tv_stadion"), Art::Stadion, "tv_stadion"); // roh
        v
    }
    /// Draws a card; None when there is nothing to show (any more). `s`: the table's order last shown, the xG course.
    fn malen(&self, art: Art, s: &mut Stand, lk: &Look, cid: Option<u16>) -> Option<Fertig> {
        let (ui, c, m, h, a) = (self.ui, self.c, self.m, self.h, self.a);
        let tl = TvLook::aus(lk)?;
        ui.bild_beginnen();
        let karte = |g: Vec2, oben: f32, f: &dyn Fn(&Bild)| {
            let b = Bild { ui, c, lk, tl: &tl, cid, w: g.x };
            let mut i = malen(lk.schrift, g.x, g.y, || f(&b));
            tk::runden(&mut i, Rect::new(0.0, oben, g.x, g.y - oben), tl.ecken);
            i
        };
        let q = vec2(Q, Q);
        let name = self.name.clone();
        let klein = |f: &dyn Fn(&Bild)| Some((vec![karte(q, 0.0, f)], r("tv_sekunden"), 2)); // roh
        let breit = |x: Option<Breit>, sek: &str| { let x = x?; let fig = crate::standbild::bild(x.p); Some((vec![karte(tk::BREIT, tk::UEBER, &|b| b.breit(&x, fig.as_ref()))], r(sek), 0)) };
        let liste = |kopf: &str, l: Vec<(usize, usize, String, String)>| (!l.is_empty()).then(|| (vec![karte(vec2(480.0, tk::KOPF + tk::LISTE * l.len() as f32), 0.0, &|b| b.spiele(kopf, &l))], r("tv_sekunden"), 2)); // roh
        let drei = |kopf: &str, l: Vec<(usize, usize, String)>| if l.is_empty() { None } else { klein(&|b| b.laufweg(kopf, &l, m.minute)) };
        let t = crate::inhalt::t;
        match art {
            Art::Tabelle => {
                let folge: Vec<usize> = self.n.rang(c).filter(|_| self.liga)?.1.iter().map(|z| z.club).collect();
                let mut vorher = if s.tab.is_empty() { self.n.rang_vorher(c).iter().map(|z| z.club).collect() } else { s.tab.clone() };
                // the preview has nothing moving: the own club comes up one place
                if self.probe { if let Some(i) = folge.iter().position(|&k| k == c.own).filter(|&i| i + 1 < folge.len()) { vorher = folge.clone(); vorher.swap(i, i + 1); } }
                let bilder = (0..TAB_BILDER).map(|i| { ui.bild_beginnen(); karte(tk::TABELLE, 0.0, &|b| b.tabelle(&self.n, &vorher, tab_schritt(i))) }).collect();
                s.tab = folge;
                Some((bilder, r("tv_tabelle_sekunden"), 1))
            }
            Art::Einzel(i) => {
                // the preview shows the i-th figure itself
                let halb = usize::from(m.minute > 45);
                let k = if self.probe { i as usize } else { einzel_wahl(&s.einzel, halb, c.abs() as usize + i as usize, |k| self.einzelwert(k, s).is_some_and(|x| (x[0] + x[1]) >= r(WERTE[k].2)))? };
                let x = self.einzelwert(k, s)?;
                s.einzel.push((halb, k));
                Some((vec![karte(tk::EINZEL, 0.0, &|b| b.einzel(t(WERTE[k].0), x, WERTE[k].1, h, a, m.minute))], r("tv_einzel_sekunden"), 2))
            }
            Art::Tor(k) => { let l = self.tore(); let x = l.iter().rfind(|t| t.0 == k)?; Some((vec![karte(q, 0.0, &|b| b.tor(x))], r("tv_tor_sekunden"), 2)) }
            Art::Uebersicht => { let l = self.frueher(); if l.is_empty() { return None; } Some((vec![karte(vec2(480.0, tk::KOPF + 34.0 * l.len() as f32), 0.0, &|b| b.uebersicht(&l))], r("tv_uebersicht_sekunden"), 2)) }
            Art::Herausragend(p) => { let l = self.karten(); let k = l.iter().find(|k| k.p == p)?; Some((vec![karte(q, 0.0, &|b| b.herausragend(self.klub(k.seite as usize), k))], crate::regeln::f("herausragend", "tv.sekunden"), 2)) }
            // the same numbers the match report gets and the club books (stadionbetrieb.rs)
            Art::Zuschauer => { let z = c.zuschauer_heute()?; let derby = c.world.derby(h, a).is_some(); klein(&|b| b.zuschauer(z, derby, m.minute, &name)) }
            Art::Angriff => { let x = self.e.angriff?; klein(&|b| b.angriff(x, h, a, m.minute)) }
            Art::Momentum => { let k = self.kurve(); if k.len() < 2 { return None; } klein(&|b| b.momentum(&k, &self.e.pausen, h, a, m.minute)) }
            Art::Laufweg => drei(t("ui.werte.laufweg"), self.laeufer()),
            Art::Serie => match geschichte(c, self.t.0, h, a).or_else(|| self.probe.then(|| Geschichte::Serie(crate::tf!("ui.saison.serie_ungeschlagen", 9))))? {
                Geschichte::Serie(x) => klein(&|b| b.serie(&x, m.minute, &name)),
                Geschichte::Rennen(l) => drei(t("ui.tv.rennen"), l),
                Geschichte::Titel(l) => klein(&|b| b.vereine(t("ui.tv.titelrennen"), "", &l)),
                Geschichte::Duell(x, y, st, z) => klein(&|b| b.duell(x, y, st, &z)),
            },
            Art::EigenesTor(seq) => breit(self.tor_karte(seq), "tv_torkarte_sekunden"), // roh
            Art::Mann => breit(self.mann_karte(), "tv_mann_sekunden"), // roh
            Art::Stand => Some((vec![standbild(&karte, (h, a), m.score, &name, t("ui.tv.halbzeit"), &self.schuetzen())], r("tv_stand_sekunden"), 0)),
            Art::Naechste => liste(t("ui.tv.naechste"), self.naechste()),
            Art::Offene => liste(t("ui.tv.offene"), self.offene()),
            Art::Wechsel(seq) => { let e = m.events.iter().find(|e| e.seq == seq)?; let (rein, raus) = (self.wer(e.side, e.slot)?, self.wer(e.side, e.other?)?); klein(&|b| b.wechsel(rein, raus, self.klub(e.side), e.minute)) }
            Art::Karte(seq) => {
                let e = m.events.iter().find(|e| e.seq == seq)?;
                let p = self.wer(e.side, e.slot)?;
                let kopf = format!("{} · {}'", t(match e.kind { K::Yellow => "ui.tv.gelb", K::SecondYellow => "ui.tv.gelbrot", _ => "ui.tv.rot" }), e.minute); // roh
                klein(&|b| b.verwarnt(&kopf, p, self.klub(e.side), e.kind != K::Yellow))
            }
            Art::Xg => {
                let mut l = s.xg.clone();
                // the preview was not followed: some steps up to its value
                if self.probe { l = (1..=m.minute).map(|i| (i, m.xg.map(|x| x * ((i / 9) as f32 / (m.minute / 9).max(1) as f32)))).collect(); }
                if l.is_empty() { return None; }
                klein(&|b| b.xg(&l, h, a, m.minute))
            }
            Art::Besitz => { let x = self.besitz10()?; klein(&|b| b.besitz(x, r("tv_besitz_minuten") as u32, h, a, m.minute)) }
            Art::Beste => drei(t("ui.tv.beste"), self.beste()),
            Art::Paraden => drei(t("live.st.paraden"), self.paraden()),
            Art::Positionen => { let l = self.positionen(); if l.is_empty() { return None; } Some((vec![karte(Bild::POSITIONEN, 0.0, &|b| b.positionen(&l, h, a, m.minute))], r("tv_sekunden"), 2)) }
            Art::Stadion => {
                let (hc, rd) = (&c.world.clubs[h], crate::realdaten::verein(&c.world.clubs[h].name));
                let name = rd.map(|x| x.stadion.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| crate::tf!("ui.vorlauf.stadion_von", hc.name));
                let kap = c.zuschauer_heute().map(|z| crate::tf!("ui.vorlauf.plaetze", crate::world::ganzzahl(z.1)));
                let ort = rd.map(|x| crate::realdaten::ort(x).to_string()).into_iter().chain(kap).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "); // roh
                klein(&|b| b.stadion(&name, &ort, [h, a].map(|k| (k, crate::preise::trainer_name(c, k)))))
            }
        }
    }
}
/// The single figures: name, how it is written (0 whole, 1 per cent, 2 two decimals), and the rule with the sum of both
/// sides from which it says something.
const WERTE: [(&str, u8, &str); 7] = [("live.st.schuesse", 0, "tv_ab_schuesse"), ("live.st.aufs_tor", 0, "tv_ab_aufs_tor"), ("ui.tv.ecken", 0, "tv_ab_ecken"), ("ui.bericht.ballbesitz", 1, "tv_ab_besitz"), // roh
    ("ui.stat.passquote", 1, "tv_ab_passquote"), ("live.st.fouls", 0, "tv_ab_fouls"), ("ui.tv.xg", 2, "tv_ab_xg")]; // roh
/// The figure for the next single card: in turn from `ab` on, none twice in a half (`war`), only what says something.
fn einzel_wahl(war: &[(usize, usize)], halb: usize, ab: usize, sagt: impl Fn(usize) -> bool) -> Option<usize> {
    let n = WERTE.len();
    // steps of three, so shots and shots on target do not follow each other
    (0..n).map(|i| (ab + i) * 3 % n).find(|&k| !war.contains(&(halb, k)) && sagt(k))
}
/// The score bar as a picture (half-time, full time).
fn standbild(karte: &dyn Fn(Vec2, f32, &dyn Fn(&Bild)) -> image::RgbaImage, (h, a): (usize, usize), st: [u32; 2], kopf: &str, wort: &str, tore: &[Vec<String>; 2]) -> image::RgbaImage {
    karte(vec2(tk::BREIT.x, Bild::standbar_hoehe(tore[0].len().max(tore[1].len()))), 0.0, &|b| b.standbar(kopf, wort, h, a, st, tore))
}
/// Scorers of one side as lines, at most four; an own goal says so.
fn schuetzen_zeilen(c: &Career, l: Vec<(usize, bool, Vec<u32>)>) -> Vec<String> {
    let zu_viel = l.len() > 4;
    let mut v: Vec<String> = l.into_iter().map(|(p, eigen, m)| {
        let m = m.iter().map(|m| format!("{m}'")).collect::<Vec<_>>().join(", ");
        format!("{} {m}{}", c.world.players[p].kurz(), if eigen { format!(" ({})", crate::inhalt::t("ui.tv.eigentor")) } else { String::new() }) // roh
    }).collect();
    // more than four scorers: two to a line
    if zu_viel { v = v.chunks(2).map(|x| x.join("  ·  ")).collect(); } // roh
    v
}
/// The final score from the result CalcioM took over.
fn endstand(ui: &Ui, c: &Career, lk: &Look, cid: Option<u16>, name: &str) -> Option<image::RgbaImage> {
    let (res, tl) = (c.last_result.as_ref()?, TvLook::aus(lk)?);
    let mut v: [Vec<(usize, bool, Vec<u32>)>; 2] = Default::default();
    // an own goal carries the side it counts for
    for e in res.events.iter().filter(|e| e.kind <= 1) {
        let (l, eigen) = (&mut v[e.side.min(1) as usize], e.kind == 1);
        match l.iter_mut().find(|x| x.0 == e.pid && x.1 == eigen) { Some(x) => x.2.push(e.min as u32), None => l.push((e.pid, eigen, vec![e.min as u32])) }
    }
    let tore = v.map(|l| schuetzen_zeilen(c, l));
    let karte = |g: Vec2, oben: f32, f: &dyn Fn(&Bild)| { let b = Bild { ui, c, lk, tl: &tl, cid, w: g.x }; let mut i = malen(lk.schrift, g.x, g.y, || f(&b)); tk::runden(&mut i, Rect::new(0.0, oben, g.x, g.y - oben), tl.ecken); i };
    Some(standbild(&karte, (res.h, res.a), [res.hg as u32, res.ag as u32], name, crate::inhalt::t("ui.tv.abpfiff"), &tore))
}

/// Once per frame, before anything else is drawn (a render target can't be cleared in the middle of a page).
/// CALCIOM_TV=<folder>: every card of the preview match (CALCIOM_LIVE=1) as a PNG into that folder, for checks (`galerie`).
pub fn takt(ui: &Ui, v: &View, c: &mut Career) {
    let probe = std::env::var_os("CALCIOM_TV").map(std::path::PathBuf::from);
    if !c.feature("tv") || v.fl27_ende.is_some() { return; } // roh
    if probe.is_none() && !addon_da() { return; }
    let ziel = crate::fl27::sider().join("content/calciom-tv/bild.bin"); // roh
    if probe.is_none() { STAND.with(|s| {
        let (s, nr) = &mut *s.borrow_mut();
        let jetzt = crate::ui::jetzt();
        if jetzt < s.frei { return; }
        let Some((k, klub, wo)) = s.abpfiff.pop_front() else { return };
        let (lk, cid) = (wo_look(c, wo), c.comp_cid(wo));
        ui.bild_beginnen();
        let name = match wo { Wo::Liga(l) => c.world.leagues[l].anzeige(), Wo::Pokal(k) => c.world.cups[k].name.clone() };
        let (bild, sek, platz) = match &k {
            None => (endstand(ui, c, &lk, cid, &name), r("tv_stand_sekunden"), 0),
            Some(k) => (TvLook::aus(&lk).map(|tl| { let b = Bild { ui, c, lk: &lk, tl: &tl, cid, w: Q }; let mut i = malen(lk.schrift, Q, Q, || b.herausragend(klub, k)); tk::runden(&mut i, Rect::new(0.0, 0.0, Q, Q), tl.ecken); i }), crate::regeln::f("herausragend", "tv.sekunden"), 2),
        };
        if let Some(b) = bild { ausgeben(s, nr, &ziel, &b, 1, sek, platz, jetzt); }
    }); }
    let Some(t) = c.today_match() else { crate::standbild::leeren(); return };
    if v.fl27.is_none() && probe.is_none() { return; }
    let Some(m) = &v.fl27_ansicht else { return };
    // the other matches are there before the first look: drawn only after it, their goals all counted as new
    if probe.is_some() || c.feature("parallel") && c.vorab.as_ref().is_none_or(|x| x.0 != c.abs()) { c.parallel_ziehen(); } // roh
    let c = &*c;
    let f = c.fixture(t);
    // matches run beside ours in the league and in the European cups
    let liga = match t.0 { Wo::Liga(_) => true, Wo::Pokal(k) => (1..=3).contains(&c.world.cups[k].kind) } && c.feature("parallel"); // roh
    let mut p = Partie { ui, c, m, e: &v.fl27_extra, t, h: f.h, a: f.a, n: Nebenher::aus_fl27(c, f.h, f.a, m.score, m.minute as f32), liga, name: c.comp_name(t), probe: probe.is_some() };
    if let Some(d) = probe { return galerie(&mut p, &d); }
    let ev: Vec<(u32, bool, bool)> = m.events.iter().map(|e| (e.seq, e.kind != K::Chance, matches!(e.kind, K::Goal | K::OwnGoal) && c.feature("tv_torkarte"))).collect(); // roh
    let umfang: u32 = m.players.iter().map(|p| p.touches + p.passes).sum();
    STAND.with(|s| {
        let (s, nr) = &mut *s.borrow_mut();
        let jetzt = crate::ui::jetzt();
        let spiel = (c.abs(), f.h, f.a);
        let uhr = p.n.uhr(c);
        let neu = s.neues_spiel(spiel, m.minute, uhr);
        if neu {
            if !p.frueher().is_empty() { s.warten.push_back((Art::Uebersicht, jetzt)); }
            s.hz = p.e.pause;
        }
        if let Some(vor) = s.seq.filter(|_| c.feature("tv_wechsel")) { // roh
            for e in m.events.iter().filter(|e| e.seq > vor) {
                match e.kind { K::Sub => s.warten.push_back((Art::Wechsel(e.seq), jetzt)), K::Yellow | K::SecondYellow | K::Red => s.warten.push_back((Art::Karte(e.seq), jetzt)), _ => {} }
            }
        }
        if p.e.pause && !std::mem::replace(&mut s.hz, p.e.pause) && c.feature("tv_stand") { s.warten.push_back((Art::Stand, jetzt)); } // roh
        if s.xg.last().is_none_or(|x| x.0 < m.minute) { s.xg.push((m.minute, m.xg)); } else if let Some(x) = s.xg.last_mut() { x.1 = m.xg; }
        let lage = s.beobachten(umfang, &ev, jetzt);
        // what is due can change only with the minute
        let faellig = if neu || m.minute > s.minute || s.h_min.is_none() {
            let hr = |k: &str| crate::regeln::f("herausragend", k); // roh
            let platz = s.zahl[abschnitt(m.minute)] < hoechstens(abschnitt(m.minute));
            let live = (crate::regeln::wert("herausragend", "tv.live").as_bool().unwrap_or(false) && platz).then(|| hr("tv.abstand") as u32); // roh
            s.herausragend(spiel, m.minute, &p.karten().iter().map(|k| k.p).collect::<Vec<_>>(), &minuten_aus("herausragend", "tv.minuten"), hr("tv.je_runde") as usize, live, jetzt); // roh
            p.faellig(s)
        } else { vec![] };
        let faellig: Vec<(Art, &[u32])> = faellig.iter().map(|(a, l)| (*a, &l[..])).collect();
        let tore: Vec<(usize, f32)> = p.tore().iter().map(|t| (t.0, t.4)).collect();
        let Some(art) = s.naechstes(spiel, m.minute, uhr, &tore, &faellig, lage, jetzt) else { return };
        let Some((bilder, sek, platz)) = p.malen(art, s, &wo_look(c, t.0), c.comp_cid(t.0)) else { return };
        // a short break (dead ball while the touches still move) gets the shorter time
        let sek = if art.gross() && lage.laeuft { sek.min(r("tv_pause_sekunden")) } else { sek };
        ausgeben(s, nr, &ziel, &stapeln(&bilder), bilder.len() as u32, sek, platz, jetzt);
    });
}
/// The stills for the page with both line-ups and for the big cards: from the match page on, as long as CalcioM is in
/// front. After figur::aufraeumen, before the page asks for its own figures.
pub fn standbilder(v: &View, c: &Career, t: f32) {
    let seite = v.page == Page::Spieltag && v.mv.as_ref().is_some_and(|m| m.phase == 0 && m.vorlauf <= 1);
    if seite || (v.page == Page::Spieltag || v.fl27.is_some()) && c.feature("tv") && ["tv_torkarte", "tv_mann"].iter().any(|f| c.feature(f)) && (std::env::var_os("CALCIOM_TV").is_some() || addon_da()) { crate::standbild::takt(c, t); } // roh
}
/// Is the add-on in the game folder? Asked every few seconds only.
fn addon_da() -> bool {
    thread_local! { static DA: std::cell::Cell<(f64, bool)> = const { std::cell::Cell::new((f64::MIN, false)) }; }
    let jetzt = crate::ui::jetzt();
    DA.with(|d| { if jetzt - d.get().0 > 3.0 { d.set((jetzt, crate::fl27::spielordner().join(ADDON).is_file())); } d.get().1 })
}
/// Every card of the preview match in the look of several competitions: league and cup keys from CALCIOM_TV_LOOKS (comma,
/// "cl" and the like by kind), else the match's own; CALCIOM_TV_ART: only the cards whose name contains it. Once.
fn galerie(p: &mut Partie, d: &std::path::Path) {
    let (ui, c) = (p.ui, p.c);
    // the world's crests and logos load in the first frames, the stills after them
    if ui.bilder.emblem.is_empty() || !crate::standbild::fertig() && ui.time < 90.0 || d.join("fertig").exists() { return; } // roh
    // photos load a few a frame: everything is drawn in three rounds, the last one counts
    thread_local! { static RUNDE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
    let runde = RUNDE.with(|r| { r.set(r.get() + 1); r.get() });
    let nur = std::env::var("CALCIOM_TV_ART").unwrap_or_default();
    let looks = std::env::var("CALCIOM_TV_LOOKS").unwrap_or_default();
    let mut wos: Vec<(String, Wo)> = looks.split(',').filter(|k| !k.is_empty()).filter_map(|k| {
        let wo = c.world.leagues.iter().position(|l| l.key == k).map(Wo::Liga).or_else(|| c.world.cups.iter().position(|x| x.key == k || x.country == k && x.kind == 0 || k == ["", "cl", "el", "uecl"].get(x.kind as usize).copied().unwrap_or("")).map(Wo::Pokal)); // roh
        if wo.is_none() { eprintln!("TV: {k}?"); } // roh
        Some((k.to_string(), wo?))
    }).collect();
    if wos.is_empty() { wos.push(("eigen".into(), p.t.0)); } // roh
    let mut arten: Vec<Art> = [Art::Tabelle, Art::Uebersicht, Art::Stand, Art::Mann].into_iter().chain(REIHUM).chain((0..WERTE.len()).map(|i| Art::Einzel(i as u8))).collect();
    arten.extend(p.tore().last().map(|t| Art::Tor(t.0)));
    arten.extend(p.karten().first().map(|k| Art::Herausragend(k.p)));
    for e in &p.m.events { match e.kind { K::Goal => arten.push(Art::EigenesTor(e.seq)), K::Sub => arten.push(Art::Wechsel(e.seq)), K::Yellow => arten.push(Art::Karte(e.seq)), _ => {} } }
    for (k, wo) in &wos {
        p.name = match *wo { Wo::Liga(l) => c.world.leagues[l].anzeige(), Wo::Pokal(k) => c.world.cups[k].name.clone() };
        for art in &arten {
            let name = format!("{art:?}").replace(['(', ')'], "").to_lowercase();
            if !name.contains(&nur) { continue; }
            let t = std::time::Instant::now();
            match p.malen(*art, &mut Stand::default(), &wo_look(c, *wo), c.comp_cid(*wo)) {
                Some((b, ..)) if runde >= 40 => { if let Some(b) = b.last() { let _ = b.save(d.join(format!("{k}-{name}.png"))); } if k == &wos[0].0 { eprintln!("TV: {name} {} ms", t.elapsed().as_millis()); } } // roh
                None if runde >= 40 && k == &wos[0].0 => eprintln!("TV: {name}: nothing to show"), // roh
                _ => {}
            }
        }
        // the first rounds only bring the photos in
        if runde < 40 { break; }
    }
    if runde >= 40 { let _ = std::fs::write(d.join("fertig"), ""); } // roh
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

/// The story before the match.
#[derive(Debug, PartialEq)]
enum Geschichte { Serie(String), Rennen(Vec<(usize, usize, String)>), Titel(Vec<(usize, String)>), Duell(usize, usize, [u32; 2], String) }
/// One of those there are today, in turn from match day to match day: the own run, the scorer race, the title race late in
/// the season, the last meeting. All from the career, nothing when there is nothing to tell.
fn geschichte(c: &Career, wo: Wo, h: usize, a: usize) -> Option<Geschichte> {
    let mut v = vec![];
    if c.feature("tv_serien") { v.extend(serie(c).map(Geschichte::Serie)); } // roh
    if c.feature("tv_geschichten") { // roh
        if let Wo::Liga(l) = wo {
            let mut t: Vec<(usize, usize, u16)> = c.world.leagues[l].teams.iter().flat_map(|&k| c.world.clubs[k].squad.iter().map(move |&p| (p, k))).filter_map(|(p, k)| c.world.players[p].profil.ligen.iter().find(|x| x.l as usize == l).map(|x| (p, k, x.goals))).collect();
            t.sort_by_key(|x| std::cmp::Reverse(x.2));
            t.truncate(3);
            if t.len() == 3 && t[2].2 as f32 >= r("tv_rennen_ab") { v.push(Geschichte::Rennen(t.iter().map(|&(p, k, n)| (p, k, anzahl("ui.duell.tore", n))).collect())); }
            let tab = c.world.table(l);
            let spiele = 2 * tab.len().saturating_sub(1);
            if tab.len() > 3 && tab[0].p as f32 >= r("tv_titel_ab") * spiele as f32 && (tab[0].p as usize) < spiele && (tab[0].pts - tab[1].pts) as f32 <= r("tv_titel_abstand") {
                v.push(Geschichte::Titel(tab.iter().take(3).map(|z| (z.club, crate::tf!("ui.tv.punkte", z.pts))).collect()));
            }
        }
        let g = if h == c.own { a } else { h };
        if let Some(z) = c.direktvergleich(g).spiele.first() {
            let (x, y, st) = if z.heim { (c.own, g, [z.tore, z.gegentore]) } else { (g, c.own, [z.gegentore, z.tore]) };
            v.push(Geschichte::Duell(x, y, st.map(u32::from), format!("{} · {}", z.wettbewerb, crate::date::short(z.season, z.abs % crate::date::SEASON_DAYS)))); // roh
        }
    }
    let n = v.len().max(1);
    // by the number of matches played, so two match days a week apart do not tell the same
    v.into_iter().nth(c.spiele.len() % n)
}

/// A goal of our match for its card: scorer, his club, minute, own goal, assist, his goals this season in all competitions,
/// and in a league his goals there and place in the scorer list (the season so far plus this match).
pub struct TorKarte { pub p: usize, pub klub: usize, pub minute: u32, pub eigentor: bool, pub vorlage: Option<usize>, pub saison: Option<u32>, pub liste: Option<(u32, usize)> }
fn torkarte_daten(c: &Career, m: &MatchView, h: usize, a: usize, wo: Wo, seq: u32) -> Option<TorKarte> {
    let e = m.events.iter().find(|e| e.seq == seq)?;
    let idx = crate::livespiel::index(c, h, a);
    let eigentor = e.kind == K::OwnGoal;
    let wer = |slot: usize| m.players.iter().find(|p| p.side == e.side && p.slot == slot).and_then(|p| idx.get(&p.id).copied());
    let p = wer(e.slot)?;
    let klub = [h, a][e.side];
    let heute = m.players.iter().find(|x| x.side == e.side && x.slot == e.slot).map_or(0, |x| x.goals);
    let liste = match wo {
        Wo::Liga(l) if !eigentor => {
            let vorher = |q: usize| c.world.players[q].profil.ligen.iter().find(|x| x.l as usize == l).map_or(0, |x| x.goals as u32);
            let tore = vorher(p) + heute;
            Some((tore, 1 + c.world.players.iter().enumerate().filter(|(q, _)| *q != p && vorher(*q) > tore).count()))
        }
        _ => None,
    };
    // a friendly counts for nothing
    let zaehlt = !eigentor && !matches!(wo, Wo::Pokal(k) if c.world.cups[k].kind == 6);
    Some(TorKarte { p, klub, minute: e.minute, eigentor, vorlage: e.other.filter(|_| !eigentor).and_then(wer), saison: zaehlt.then(|| c.world.players[p].saison_zahlen().1 as u32 + heute), liste })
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
fn malen(schrift: Option<&'static str>, w: f32, h: f32, f: impl Fn()) -> image::RgbaImage {
    let rt = render_target((w * S) as u32, (h * S) as u32);
    push_camera_state();
    set_camera(&Camera2D { render_target: Some(rt.clone()), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, w, h)) });
    bild_dichte(Some(S));
    // twice: glyphs new to the font atlas in the first pass can come out blank (the atlas grows mid-picture)
    crate::schriften::mit(schrift, || for _ in 0..2 { clear_background(Color::new(0.0, 0.0, 0.0, 0.0)); f(); });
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

/// Banner of a card in the match report.
const KOPF: f32 = 46.0;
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

#[cfg(test)]
mod tests {
    use super::*;
    /// The first `n` of the news in the tests: Tor(k) of match k, in this minute of the day.
    fn bis(n: usize) -> Vec<(usize, f32)> { [5.0, 25.0, 40.0, 61.0, 62.0, 63.0, 64.0].iter().copied().enumerate().take(n).collect() }
    const IMMER: Lage = Lage { pause: true, laeuft: true };
    #[test]
    fn reihenfolge_der_einblendungen() {
        let (t, z): (&[u32], &[u32]) = (&[20, 60], &[40, 75]);
        let f = [(Art::Tabelle, t), (Art::Mann, z)];
        let mut s = Stand::default();
        let a = (1, 2, 3);
        // joined in minute 30 with two goals elsewhere: nothing of what was before
        assert_eq!(s.naechstes(a, 30, 30.0, &bis(2), &f, IMMER, 0.0), None);
        // minute 40 and a goal at once: the goal first, then the figures, one at a time, each once
        assert_eq!(s.naechstes(a, 40, 40.0, &bis(3), &f, IMMER, 1.0), Some(Art::Tor(2)));
        s.frei = 7.0;
        assert_eq!(s.naechstes(a, 41, 41.0, &bis(3), &f, IMMER, 2.0), None);
        assert_eq!(s.naechstes(a, 41, 41.0, &bis(3), &f, IMMER, 8.0), Some(Art::Mann));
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
        let g = [(Art::Mann, &[80][..]), (Art::Zuschauer, &[80][..])];
        assert_eq!(s.naechstes(a, 1, 1.0, &bis(0), &g, IMMER, 0.0), None);
        assert_eq!(s.naechstes(a, 80, 80.0, &bis(0), &g, IMMER, 1.0), Some(Art::Mann));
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
    /// Not more statistics than the rule allows in a part of the match; what comes for certain keeps its room, the others
    /// take turns from match day to match day, so each is seen some day.
    #[test]
    fn hoechstens_ein_paar_statistiken() {
        let m = [(Art::Tabelle, &[40][..]), (Art::Angriff, &[12][..]), (Art::Laufweg, &[14][..]), (Art::Beste, &[16][..]), (Art::Besitz, &[18][..]), (Art::Momentum, &[20][..]), (Art::Stadion, &[22][..])];
        let mut gesehen: Vec<Art> = vec![];
        for tag in 1..40 {
            let (a, mut s, mut da) = ((tag, 2, 3), Stand::default(), vec![]);
            s.neues_spiel(a, 1, 1.0);
            for min in 1..45 { da.extend(s.naechstes(a, min, min as f32, &[], &m, IMMER, min as f64)); }
            assert!(da.len() as f32 <= r("tv_max_lauf") && da.contains(&Art::Tabelle), "day {tag}: {da:?}");
            gesehen.extend(da);
        }
        for (x, _) in &m { assert!(gesehen.contains(x), "{x:?} never came"); }
    }
    /// Single figures: none twice in a half, only those that say something, and another one first the next match day.
    #[test]
    fn einzelwerte_wechseln_sich_ab() {
        let mut war = vec![];
        for i in 0..WERTE.len() { let k = einzel_wahl(&war, 0, 4 + i, |_| true).unwrap(); assert!(!war.contains(&(0, k))); war.push((0, k)); }
        assert_eq!(einzel_wahl(&war, 0, 4, |_| true), None, "all shown in this half");
        assert!(einzel_wahl(&war, 1, 4, |_| true).is_some(), "the second half begins anew");
        assert_eq!(einzel_wahl(&[], 0, 4, |k| k == 5), Some(5));
        assert_eq!(einzel_wahl(&[], 0, 4, |_| false), None);
        assert_ne!(einzel_wahl(&[], 0, 4, |_| true), einzel_wahl(&[], 0, 5, |_| true));
        let m = minuten("tv_einzel");
        assert!([m.iter().filter(|x| **x < 45).count(), m.iter().filter(|x| **x > 45).count()].iter().all(|n| *n >= 2), "both halves");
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
