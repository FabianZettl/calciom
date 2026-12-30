//! Controller (Fabian 22.12.2026): the whole interface by gamepad. The selection frame of the arrow keys (ui.rs) does the
//! moving; this file reads the pads (gilrs), turns them into one frame's input (dead zone, repeat, lock while CalcioM is
//! not in front) and keeps what the frame needs from one picture to the next. Nothing here runs without a pad.
use crate::ui::{breite, draw_circle, hoehe, rrect, rrect_line, Theme, Ui};
use macroquad::prelude::{draw_line, draw_triangle, draw_triangle_lines, vec2, KeyCode, MouseButton, Rect, Vec2, WHITE};
use std::cell::{Cell, RefCell};

pub const A: u16 = 1;
pub const B: u16 = 2;
pub const X: u16 = 4;
pub const Y: u16 = 8;
pub const LB: u16 = 16;
pub const RB: u16 = 32;
pub const LT: u16 = 64;
pub const RT: u16 = 128;
pub const MENUE: u16 = 256;
pub const ANSICHT: u16 = 512;
pub const L3: u16 = 1024;

/// What one pad holds down right now; y points down as on the screen.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Roh { pub kreuz: Vec2, pub links: Vec2, pub rechts: Vec2, pub tasten: u16 }
impl Roh {
    fn ruhig(&self) -> bool { self.tasten == 0 && self.kreuz == Vec2::ZERO && self.links.length() < TOT_AUS && self.rechts.length() < TOT_AUS }
}
/// One frame's input: a step of the frame (and the how manieth of a held direction), new presses, notches to scroll.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Eingabe { pub weg: Option<Vec2>, pub wdh: u32, pub neu: u16, pub gehalten: u16, pub rollen: f32, pub links: Vec2 }
impl Eingabe { pub fn etwas(&self) -> bool { self.weg.is_some() || self.neu != 0 || self.rollen != 0.0 } }

/// The stick counts as a direction from TOT_AN on, until it is back below TOT_AUS.
const TOT_AN: f32 = 0.55;
const TOT_AUS: f32 = 0.35;
const ERSTE_WDH: f32 = 0.38;
const WDH: f32 = 0.09;
const WDH_SCHNELL: f32 = 0.045;

/// Turns held buttons and sticks into steps.
#[derive(Default)]
pub struct Takt { alt: u16, richtung: Vec2, naechst: f32, wdh: u32, rollen: f32, frei: Vec<usize>, ruhe: f32 }
/// Seconds in front before a pad may count as let go: the system may report a held button only a moment after the window got the focus.
const RUHE: f32 = 0.15;
impl Takt {
    /// `vorn`: the pads count now (pads_zaehlen). A pad counts only once it was let go of completely since then
    /// (and since it was plugged in), so a button held while switching over does nothing here.
    pub fn schritt(&mut self, pads: &[(usize, Roh)], dt: f32, vorn: bool) -> Eingabe {
        if !vorn { *self = Takt { ruhe: RUHE, ..Takt::default() }; return Eingabe::default(); }
        self.frei.retain(|i| pads.iter().any(|p| p.0 == *i));
        let mut r = Roh::default();
        let mehr = |a: Vec2, b: Vec2| if b.length() > a.length() { b } else { a };
        for (i, p) in pads {
            if self.frei.contains(i) { r = Roh { kreuz: mehr(r.kreuz, p.kreuz), links: mehr(r.links, p.links), rechts: mehr(r.rechts, p.rechts), tasten: r.tasten | p.tasten }; }
            else if self.ruhe <= 0.0 && p.ruhig() { self.frei.push(*i); }
        }
        self.ruhe -= dt;
        let mut e = Eingabe { neu: r.tasten & !self.alt, gehalten: r.tasten, links: r.links, ..Default::default() };
        self.alt = r.tasten;
        // one direction at a time: the pad's cross before the stick, the stronger axis of the two
        let grenze = if self.richtung == Vec2::ZERO { TOT_AN } else { TOT_AUS };
        let v = if r.kreuz != Vec2::ZERO { r.kreuz } else if r.links.length() >= grenze { r.links } else { Vec2::ZERO };
        let d = if v == Vec2::ZERO { v } else if v.x.abs() > v.y.abs() { vec2(v.x.signum(), 0.0) } else { vec2(0.0, v.y.signum()) };
        if d != self.richtung { self.richtung = d; self.wdh = 0; self.naechst = 0.0; }
        if d != Vec2::ZERO {
            self.naechst -= dt;
            if self.naechst <= 0.0 {
                e.weg = Some(d); e.wdh = self.wdh;
                self.naechst = if self.wdh == 0 { ERSTE_WDH } else if self.wdh < 14 { WDH } else { WDH_SCHNELL };
                self.wdh += 1;
            }
        }
        // the right stick: the further, the faster (2 to 20 notches a second); the first notch at once
        let y = r.rechts.y;
        if y.abs() < 0.25 { self.rollen = 0.0; } else {
            if self.rollen == 0.0 { self.rollen = -y.signum(); }
            self.rollen -= y.signum() * (2.0 + 18.0 * ((y.abs() - 0.25) / 0.75).min(1.0).powi(2)) * dt;
            if self.rollen.abs() >= 1.0 { e.rollen = self.rollen.signum(); self.rollen -= e.rollen; if self.rollen == 0.0 { self.rollen = -y.signum() * 0.001; } }
        }
        e
    }
}

// ------------------------------------------------------------ the pads
/// Settings › Display › Controller: 0 automatic signs, 1 Xbox, 2 PlayStation, 3 off (controller.txt).
static WAHL: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
pub fn wahl() -> u8 { WAHL.load(std::sync::atomic::Ordering::Relaxed) }
pub fn wahl_setzen(w: u8) { WAHL.store(w.min(3), std::sync::atomic::Ordering::Relaxed); }
static SONY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn playstation() -> bool { match wahl() { 1 => false, 2 => true, _ => SONY.load(std::sync::atomic::Ordering::Relaxed) } }

thread_local! {
    /// Never dropped: at the end of the process Windows has already stopped gilrs' thread, and its Drop waits for that thread
    /// ("threads should not terminate unexpectedly", jondebeton and ewankirky 24.12.).
    static PADS: RefCell<Option<Option<std::mem::ManuallyDrop<gilrs::Gilrs>>>> = const { RefCell::new(None) };
    static VORN: RefCell<Option<(usize, Vorn)>> = const { RefCell::new(None) };
    static TASTEN: RefCell<Vec<KeyCode>> = const { RefCell::new(vec![]) };
    static MAUS: Cell<Maus> = const { Cell::new(Maus { rechts: false, neu: false, unten: false, los: false, weg: Vec2::ZERO }) };
}
/// Every pad with a known layout (others would send their axes to the wrong place); plugging in and out works any time.
fn lesen() -> Vec<(usize, Roh)> {
    let pads = lesen_gilrs();
    // gilrs asks Windows.Gaming.Input, which under CrossOver and Wine shows no pad (Kai 25.12., Xbox pad on a Mac)
    #[cfg(windows)]
    if pads.is_empty() { return xinput::lesen(); }
    pads
}
fn lesen_gilrs() -> Vec<(usize, Roh)> {
    use gilrs::{Axis, Button};
    PADS.with(|p| {
        let mut p = p.borrow_mut();
        let g = p.get_or_insert_with(|| gilrs::GilrsBuilder::new().build().map_err(|e| crate::fl27::log(&format!("Controller: {e}"))).ok().map(std::mem::ManuallyDrop::new)); // roh
        let Some(g) = g.as_mut() else { return vec![] };
        while let Some(e) = g.next_event() {
            let pad = g.gamepad(e.id);
            let name = pad.name().to_lowercase();
            SONY.store(pad.vendor_id() == Some(0x054c) || ["dualsense", "dualshock", "playstation"].iter().any(|n| name.contains(n)), std::sync::atomic::Ordering::Relaxed); // roh
        }
        g.gamepads().filter(|(_, p)| p.mapping_source() != gilrs::MappingSource::None).map(|(id, p)| {
            let an = |b: Button| p.is_pressed(b);
            let achse = |b: Button, a: Axis| an(b) || p.value(a) > 0.5 || p.button_data(b).is_some_and(|d| d.value() > 0.5);
            let tasten = [(A, an(Button::South)), (B, an(Button::East)), (X, an(Button::West)), (Y, an(Button::North)), (LB, an(Button::LeftTrigger)), (RB, an(Button::RightTrigger)),
                (LT, achse(Button::LeftTrigger2, Axis::LeftZ)), (RT, achse(Button::RightTrigger2, Axis::RightZ)), (MENUE, an(Button::Start)), (ANSICHT, an(Button::Select)), (L3, an(Button::LeftThumb))]
                .into_iter().filter(|t| t.1).fold(0, |s, t| s | t.0);
            let paar = |m: Button, n: Button| an(n) as i32 as f32 - an(m) as i32 as f32;
            (usize::from(id), Roh {
                kreuz: vec2(paar(Button::DPadLeft, Button::DPadRight), paar(Button::DPadUp, Button::DPadDown)),
                links: vec2(p.value(Axis::LeftStickX), -p.value(Axis::LeftStickY)), rechts: vec2(p.value(Axis::RightStickX), -p.value(Axis::RightStickY)), tasten })
        }).collect()
    })
}

/// Xbox pads through XInput, loaded at run time: the fallback when gilrs has nothing.
#[cfg(windows)]
mod xinput {
    use super::*;
    #[repr(C)]
    #[derive(Default)]
    struct Stand { paket: u32, tasten: u16, lt: u8, rt: u8, lx: i16, ly: i16, rx: i16, ry: i16 }
    type Holen = unsafe extern "system" fn(u32, *mut Stand) -> u32; // roh
    #[link(name = "kernel32")]
    extern "system" { // roh
        fn LoadLibraryA(name: *const u8) -> usize;
        fn GetProcAddress(lib: usize, name: *const u8) -> usize;
    }
    fn holen() -> Option<Holen> {
        static F: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let f = *F.get_or_init(|| ["xinput1_4.dll\0", "xinput1_3.dll\0", "xinput9_1_0.dll\0"].iter()
            // SAFETY: both names end in a zero; a missing library gives 0
            .map(|d| unsafe { LoadLibraryA(d.as_ptr()) }).find(|&l| l != 0).map_or(0, |l| unsafe { GetProcAddress(l, b"XInputGetState\0".as_ptr()) }));
        // SAFETY: XInputGetState has this signature in every version of the library
        (f != 0).then(|| unsafe { std::mem::transmute::<usize, Holen>(f) })
    }
    pub(super) fn lesen() -> Vec<(usize, Roh)> {
        let Some(f) = holen() else { return vec![] };
        (0..4).filter_map(|i| {
            let mut s = Stand::default();
            // SAFETY: the struct is XINPUT_STATE
            (unsafe { f(i, &mut s) } == 0).then(|| {
                let an = |m: u16| s.tasten & m != 0;
                let tasten = [(A, an(0x1000)), (B, an(0x2000)), (X, an(0x4000)), (Y, an(0x8000)), (LB, an(0x0100)), (RB, an(0x0200)),
                    (LT, s.lt > 127), (RT, s.rt > 127), (MENUE, an(0x0010)), (ANSICHT, an(0x0020)), (L3, an(0x0040))]
                    .into_iter().filter(|t| t.1).fold(0, |s, t| s | t.0);
                let paar = |m: u16, n: u16| an(n) as i32 as f32 - an(m) as i32 as f32;
                let a = |v: i16| v as f32 / 32767.0;
                (i as usize, Roh { kreuz: vec2(paar(0x0004, 0x0008), paar(0x0001, 0x0002)), links: vec2(a(s.lx), -a(s.ly)), rechts: vec2(a(s.rx), -a(s.ry)), tasten })
            })
        }).collect()
    }
}

/// Is the window in front? macroquad tells no page, its event queue does (X11, Wayland, macOS: every change of focus, not only
/// minimizing); Windows is asked directly. None: no change of focus seen yet.
#[derive(Default)]
struct Vorn { vorn: Option<bool> }
impl macroquad::miniquad::EventHandler for Vorn {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn window_minimized_event(&mut self) { self.vorn = Some(false); }
    fn window_restored_event(&mut self) { self.vorn = Some(true); }
}
pub fn im_vordergrund() -> Option<bool> {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" { fn GetForegroundWindow() -> *mut std::ffi::c_void; fn GetWindowThreadProcessId(w: *mut std::ffi::c_void, p: *mut u32) -> u32; } // roh
        let mut p = 0u32;
        // SAFETY: both only read; a null window leaves p at 0
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut p); }
        if p != std::process::id() { return Some(false); }
    }
    VORN.with(|v| {
        use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
        let mut v = v.borrow_mut();
        let (id, h) = v.get_or_insert_with(|| (register_input_subscriber(), Vorn::default()));
        repeat_all_miniquad_input(h, *id);
        if cfg!(windows) { h.vorn.or(Some(true)) } else { h.vorn }
    })
}
/// Only the window in front decides, also while FL27 runs. As long as nobody knows which one it is, a running FL27 blocks the pads.
fn pads_zaehlen(vorn: Option<bool>, fl27: bool) -> bool { vorn.unwrap_or(!fl27) }

// ------------------------------------------------------------ keys and mouse buttons the pad presses for the pages
/// The keys the pad stands in for (B = Escape, Menu = Space, the on-screen keyboard's Enter): the first page that asks gets it.
pub fn taste_nehmen(k: KeyCode) -> bool { !crate::ui::gesperrt() && TASTEN.with(|t| { let mut t = t.borrow_mut(); match t.iter().position(|x| *x == k) { Some(i) => { t.remove(i); true } None => false } }) }
pub fn taste_druecken(k: KeyCode) { TASTEN.with(|t| t.borrow_mut().push(k)); }
/// A new frame: what nobody took is gone.
pub fn neu() { TASTEN.with(|t| t.borrow_mut().clear()); MAUS.with(|m| m.set(Maus::default())); }
/// What the pad does to the mouse this frame: X is the right button; the free pointer holds the left one with A.
#[derive(Clone, Copy, Default)]
pub struct Maus { pub rechts: bool, pub neu: bool, pub unten: bool, pub los: bool, pub weg: Vec2 }
pub fn maus() -> Maus { MAUS.with(|m| m.get()) }
pub fn knopf_neu(b: MouseButton) -> bool { let m = maus(); match b { MouseButton::Left => m.neu, MouseButton::Right => m.rechts, _ => false } }

// ------------------------------------------------------------ what the frame keeps
/// A scrolled list drawn in this frame: its place, first row before and after this frame's scrolling, rows in all and in view.
#[derive(Clone, Copy, Debug)]
pub struct Liste { pub r: Rect, pub vorher: usize, pub start: usize, pub gesamt: usize, pub sichtbar: usize }
impl Liste {
    fn kann(&self, unten: bool) -> bool { if unten { self.start + self.sichtbar < self.gesamt } else { self.start > 0 } }
    /// How far the content moved up with the last scrolling.
    fn versatz(&self) -> f32 { (self.start as f32 - self.vorher as f32) * self.r.h / self.sichtbar.max(1) as f32 }
}
#[derive(Default)]
pub struct Pad {
    takt: Takt,
    /// The pad was used last: frame always visible, hover windows only with Y, the bar with the buttons at the bottom.
    pub an: bool,
    pub e: Eingabe,
    /// Buttons nobody has used in this frame.
    offen: Cell<u16>,
    /// Y: the hover windows are open.
    pub details: bool,
    /// The free pointer (left stick pressed): for dragging and places that only the mouse knows.
    pub zeiger: bool,
    listen: RefCell<Vec<Liste>>,
    /// The list this frame's scrolling is for; None: every one under the mouse (none was there in the last picture).
    ziel: Option<Rect>,
    /// The frame waits at a list's edge until it has scrolled, then goes on in this direction (zero: only follows).
    folgt: Option<(Rect, Vec2)>,
    /// Where the frame first shows on a page that was opened without the pad.
    anfang: Option<Vec2>,
    /// Places with a hover info in this frame, and whether the place under the frame showed one of its own.
    infos: RefCell<Vec<Rect>>,
    pub eigen: Cell<bool>,
    /// Which of the infos Y shows (the nearest first), their number, and how many frames Y has been on.
    info: Option<usize>,
    info_n: usize,
    info_r: Option<Rect>,
    details_t: u32,
    /// Frames the page has been without any place.
    leer: u8,
    regler: RefCell<Vec<Rect>>,
    regler_weg: Option<(Rect, i32)>,
    /// Only places inside count (an open choice list or a window drawn over its page).
    nur: Cell<Option<Rect>>,
    /// With an open list: only the first so many places count, what the page puts under the list does not.
    bis: Cell<Option<usize>>,
    /// Where the frame stood on each page, and the page now.
    seiten: std::collections::HashMap<String, Vec2>,
    seite: String,
    /// Where it stood before the jump to the menu bar.
    vor_leiste: Option<Vec2>,
    /// In a window the shoulder buttons belong to it.
    pub fenster: bool,
    pub tastatur: Option<Tastatur>,
    tippte: bool,
    tippt_leise: Cell<bool>,
    tastatur_auf: Cell<bool>,
    hat_reiter: Cell<u16>,
    /// Clickable places of drawing code that only has `&Ui` (links in a message).
    links: RefCell<Vec<Rect>>,
    /// How many inner tabs the page has (for the round of all pages).
    pub reiter_n: Cell<usize>,
    probe: usize,
    /// The pointer held its button in the last frame.
    halten: Cell<bool>,
}
impl Pad {
    pub fn link(&self, r: Rect) { if crate::ui::im_clip(r.center()) { self.links.borrow_mut().push(r); } }
    pub fn tastatur_oeffnen(&self) { self.tastatur_auf.set(true); }
    pub fn listen_leeren(&self) { self.links.borrow_mut().clear(); self.infos.borrow_mut().clear(); self.listen.borrow_mut().clear(); self.regler.borrow_mut().clear(); self.nur.set(None); self.bis.set(None); self.hat_reiter.set(0); }
    /// Takes a button's press: true once, for the first who asks.
    pub fn druck(&self, t: u16) -> bool { let o = self.offen.get(); self.offen.set(o & !t); o & t != 0 }
    pub fn sperren(&self) -> u16 { self.offen.replace(0) }
    pub fn freigeben(&self, t: u16) { self.offen.set(t); }
    /// −1 or 1 for the two shoulder buttons `l` and `r`; the bar shows that they lead somewhere.
    pub fn reiter(&self, l: u16, r: u16) -> i32 { self.hat_reiter.set(self.hat_reiter.get() | l | r); if self.druck(l) { -1 } else if self.druck(r) { 1 } else { 0 } }
    /// For `n` tabs with `sel` open: the one a shoulder button leads to.
    pub fn naechster_reiter(&self, l: u16, r: u16, sel: usize, n: usize) -> Option<usize> {
        if l == LT { self.reiter_n.set(n); }
        if n < 2 || self.hat_reiter.get() & l != 0 { return None; } // the first row of tabs on the page has them
        let d = self.reiter(l, r);
        (d != 0).then(|| (sel.min(n - 1) as i32 + d).rem_euclid(n as i32) as usize)
    }
}

/// Whom the mouse wheel is for, from the lists of the last picture: only the innermost one under the mouse that can scroll.
/// While an open choice list or question lies over the page (`nur`, `listen` holds only what is in it) nothing behind it scrolls.
fn rad_fuer(listen: &[Liste], nur: Option<Rect>, maus: Vec2, rad: f32) -> (f32, Option<Rect>) {
    if rad == 0.0 { return (0.0, None); }
    // without rows (a map, a photo) it zooms: always possible
    let z = listen.iter().filter(|l| l.r.contains(maus) && (l.sichtbar == 0 || l.gesamt > l.sichtbar)).min_by(|a, b| (a.r.w * a.r.h).total_cmp(&(b.r.w * b.r.h))).map(|l| l.r);
    (if z.is_none() && nur.is_some() { 0.0 } else { rad }, z)
}
/// The notches to scroll the list at `r` with, wheel or right stick.
pub fn rollt(ui: &Ui, r: Rect) -> f32 {
    if ui.wheel == 0.0 { return 0.0; }
    match ui.pad.ziel { Some(z) => if z == r { ui.wheel } else { 0.0 }, None => if r.contains(ui.mouse) { ui.wheel } else { 0.0 } }
}
/// Tells the pad about a scrolled list, after its scrolling.
pub fn liste(ui: &Ui, r: Rect, vorher: usize, start: usize, gesamt: usize, sichtbar: usize) { if !crate::ui::gesperrt() { ui.pad.listen.borrow_mut().push(Liste { r, vorher, start, gesamt, sichtbar }); } }
/// A slider at `r`: with the pad it is one place, left and right change its value.
pub fn regler(ui: &mut Ui, r: Rect, v: i32, min: i32, max: i32) -> Option<i32> {
    ui.fokus_orte.push(r);
    ui.pad.regler.borrow_mut().push(r);
    let (_, d) = ui.pad.regler_weg.filter(|w| w.0 == r)?;
    // held for long: a fortieth of the range at a time
    let n = if d.abs() > 1 { ((max - min) / 40).max(1) } else { 1 };
    Some((v + d.signum() * n).clamp(min, max)).filter(|n| *n != v)
}

// ------------------------------------------------------------ the selection frame
impl Ui {
    /// Hover windows (tooltips, the player popup): with the pad only while Y has them open.
    /// Is the mouse on `r`, a place with a hover info? With the pad Y goes through these places, no pointer needed.
    pub fn info(&self, r: Rect) -> bool {
        if self.pad.an && crate::ui::im_clip(r.center()) { self.pad.infos.borrow_mut().push(r); }
        r.contains(self.mouse)
    }
    pub fn details_offen(&self) -> bool { !self.pad.an || self.pad.details || self.pad.zeiger }
    /// Until the end of the frame the selection frame stays inside `r`: a list or window drawn over its page.
    pub fn fokus_nur(&self, r: Rect) { self.pad.nur.set(Some(r)); }
    /// All rows of the open list are in: places the page adds from here on lie under it.
    pub fn fokus_liste_voll(&self) { self.pad.bis.set(Some(self.fokus_orte.len())); }
    /// The list closed: the frame goes back to the field it belongs to.
    pub fn fokus_zurueck(&mut self, feld: Rect) {
        self.pad.nur.set(None);
        self.pad.folgt = None;
        // the choice leaves the page before the fields are drawn as places
        self.fokus_orte.push(feld);
        self.fokus_pos = feld.center();
        if self.fokus.is_some() { self.fokus = Some(feld); }
    }
    /// A text field in a choice list: no keyboard on the screen by itself, X opens it.
    pub fn tippt_leise(&self) { self.pad.tippt_leise.set(true); }
    /// The page (and tab, or window) on screen: the frame returns to where it stood there; a new one starts at `start`.
    pub fn fokus_seite(&mut self, seite: String, start: Vec2) {
        if self.pad.seite == seite { return; }
        let alt = std::mem::replace(&mut self.pad.seite, seite);
        self.pad.seiten.insert(alt, self.fokus_pos);
        let ort = self.pad.seiten.get(&self.pad.seite).filter(|_| self.pad.seite != crate::id("entlassen")).copied().unwrap_or(start);
        if !self.pad.an { self.pad.anfang = Some(ort); return; }
        self.fokus_pos = ort;
        self.fokus = None;
        self.pad.folgt = None;
        self.pad.details = false;
    }
    /// Places on top of everything drawn so far (a window over its page): the frame stays among what follows.
    pub fn fokus_oben(&mut self) { self.fokus_orte.clear(); self.pad.listen_leeren(); }
    /// The places the frame may go to, from what was drawn in the last picture.
    pub fn fokus_plaetze(&self, mut orte: Vec<Rect>) -> Vec<Rect> {
        match self.pad.bis.get() { Some(n) => { orte.truncate(n); self.pad.links.borrow_mut().clear(); } None => orte.append(&mut self.pad.links.borrow_mut()) }
        match self.pad.nur.get() { Some(n) => orte.into_iter().filter(|o| n.contains(o.center())).collect(), None => orte }
    }
    /// The pad's part of `begin`: reads it, moves the frame, clicks, scrolls. `orte`: the places of the last picture.
    pub fn pad_schritt(&mut self, orte: &[Rect], maus_benutzt: bool, tippt: bool) {
        self.pad.ziel = None; self.pad.regler_weg = None; self.pad.fenster = false;
        self.pad.hat_reiter.set(0);
        let mut listen = std::mem::take(&mut *self.pad.listen.borrow_mut());
        let regler = std::mem::take(&mut *self.pad.regler.borrow_mut());
        let mut infos = std::mem::take(&mut *self.pad.infos.borrow_mut());
        let nur = self.pad.nur.get();
        if let Some(n) = nur { infos.retain(|r| n.contains(r.center())); listen.retain(|l| n.contains(l.r.center())); }
        (self.wheel, self.pad.ziel) = rad_fuer(&listen, nur, self.mouse, self.wheel);
        let eigen = self.pad.eigen.replace(false);
        self.pad.info_r = None;
        self.pad.nur.set(None);
        self.pad.bis.set(None);
        let leise = self.pad.tippt_leise.replace(false);
        let auf = self.pad.tastatur_auf.replace(false);
        let e = self.pad_lesen(!orte.is_empty() || tippt);
        self.pad.e = e;
        self.pad.offen.set(e.neu);
        if maus_benutzt && !e.etwas() { self.pad.an = false; self.pad.zeiger = false; self.pad.details = false; self.pad.tastatur = None; }
        let geweckt = e.etwas() && !self.pad.an;
        if e.etwas() { self.pad.an = true; }
        if !self.pad.an { self.pad.tippte = tippt; return; }
        // the on-screen keyboard: opens with the text field, takes everything while it is there
        let neu_im_feld = tippt && !self.pad.tippte && !leise;
        self.pad.tippte = tippt;
        if !tippt { self.pad.tastatur = None; } else if self.pad.tastatur.is_none() && (neu_im_feld || auf || self.pad.druck(X)) {
            self.pad.tastatur = Some(Tastatur::default());
            if let Some(f) = self.fokus { self.mouse = f.center(); }
            return;
        }
        if let Some(mut t) = self.pad.tastatur.take() {
            self.pad.offen.set(0);
            if let Some(f) = self.fokus { self.mouse = f.center(); }
            if t.schritt(&e, self) { self.pad.tastatur = Some(t); }
            return;
        }
        if self.pad.druck(L3) { self.pad.zeiger = !self.pad.zeiger; if self.pad.zeiger { self.fokus_pos = self.fokus.map_or(self.fokus_pos, |f| f.center()); self.fokus = None; } }
        if self.pad.druck(MENUE) { taste_druecken(KeyCode::Space); }
        let y = self.pad.druck(Y);
        (self.pad.details, self.pad.info) = y_schritt(y, self.pad.details, self.pad.info, self.pad.info_n);
        self.pad.details_t = if self.pad.details { self.pad.details_t + 1 } else { 0 };
        if self.pad.druck(B) { if self.pad.details { self.pad.details = false; } else { taste_druecken(KeyCode::Escape); } }
        let rechts = self.pad.druck(X);
        if self.pad.zeiger {
            // squared: slow near the middle for fine work
            let l = if e.links.length() < 0.15 { Vec2::ZERO } else { e.links * e.links.length() };
            let k = e.weg.filter(|_| e.links.length() < 0.15).unwrap_or(Vec2::ZERO) * 4.0;
            let vorher = self.fokus_pos;
            self.fokus_pos = (vorher + l * 900.0 * macroquad::time::get_frame_time().min(0.05) + k).clamp(Vec2::ZERO, vec2(breite() - 1.0, hoehe() - 1.0));
            self.mouse = self.fokus_pos;
            let (neu, unten) = (self.pad.druck(A), e.gehalten & A != 0);
            let los = !unten && self.pad.halten.get();
            self.pad.halten.set(unten);
            if neu { self.clicked = true; }
            MAUS.with(|m| m.set(Maus { rechts, neu, unten, los, weg: self.fokus_pos - vorher }));
            if e.rollen != 0.0 { (self.wheel, self.pad.ziel) = rad_fuer(&listen, nur, self.mouse, e.rollen); }
            return;
        }
        MAUS.with(|m| m.set(Maus { rechts, ..Default::default() }));
        // the start picture, a loading page: A only goes on (a text field's Enter, never Space, which plays a day)
        if orte.is_empty() { if self.pad.druck(A) { self.key_enter = true; } return; }
        // a list has scrolled: the frame went along with its row, then takes the step it waited for
        let mut schritt = e.weg;
        if let Some((r, d)) = self.pad.folgt.take() {
            if let (Some(f), Some(l)) = (self.fokus, listen.iter().find(|l| l.r == r)) {
                let f = Rect::new(f.x, f.y - l.versatz(), f.w, f.h);
                self.fokus = Some(f);
                if d != Vec2::ZERO && l.versatz() != 0.0 {
                    let innen: Vec<Rect> = orte.iter().copied().filter(|o| r.contains(o.center())).collect();
                    if let Some(n) = naechster(&innen, f, d) { self.fokus = Some(n); }
                }
                self.fokus_pos = self.fokus.unwrap_or(f).center();
            }
        }
        if let Some(o) = self.pad.anfang.take().filter(|_| geweckt && self.fokus.is_none()) { self.fokus_pos = o; }
        // a page that draws nothing for a moment (a message being opened): the frame waits for it instead of leaving
        if auf_seite(self.fokus.map_or(self.fokus_pos, |f| f.center())) && !orte.iter().any(|o| auf_seite(o.center())) && self.pad.leer < 20 { self.pad.leer += 1; return; }
        self.pad.leer = 0;
        // never lost: the same place, else the smallest one there, else the nearest
        self.fokus = platz_finden(orte, self.fokus, self.fokus_pos);
        let Some(mut f) = self.fokus else { return };
        // the first touch only shows the frame
        if geweckt { schritt = None; }
        if self.pad.druck(ANSICHT) {
            let sw = crate::pages::leiste_breite();
            let nach = if f.center().x < sw { self.pad.vor_leiste.take().unwrap_or(vec2(sw + 40.0, crate::pages::KOPF_H + 60.0)) } else { self.pad.vor_leiste = Some(f.center()); vec2(sw / 2.0, 120.0) };
            if let Some(n) = platz_finden(orte, None, nach) { f = n; }
        }
        let liste_um = |f: Rect| listen.iter().filter(|l| l.r.contains(f.center())).min_by(|a, b| (a.r.w * a.r.h).total_cmp(&(b.r.w * b.r.h))).copied();
        if let Some(d) = schritt {
            if d.x != 0.0 && regler.contains(&f) { self.pad.regler_weg = Some((f, d.x as i32 * if e.wdh > 12 { 2 } else { 1 })); }
            else {
                let n = naechster(orte, f, d);
                let l = liste_um(f);
                match l.filter(|l| d.y != 0.0 && l.kann(d.y > 0.0) && !n.is_some_and(|n| l.r.contains(n.center()))) {
                    Some(l) => { self.wheel = -d.y; self.pad.ziel = Some(l.r); self.pad.folgt = Some((l.r, d)); }
                    None => if let Some(n) = n {
                        f = n;
                        // only half in view: the list brings it in
                        if let Some(l) = liste_um(n).filter(|l| n.h < l.r.h) {
                            let unten = n.y + n.h > l.r.y + l.r.h + 4.0;
                            if (unten || n.y < l.r.y - 4.0) && l.kann(unten) { self.wheel = if unten { -1.0 } else { 1.0 }; self.pad.ziel = Some(l.r); self.pad.folgt = Some((l.r, Vec2::ZERO)); }
                        }
                    }
                }
            }
        }
        if e.rollen != 0.0 {
            // the list under the frame, else the biggest that scrolls
            if let Some(l) = liste_um(f).or_else(|| listen.iter().filter(|l| l.gesamt > l.sichtbar).max_by(|a, b| (a.r.w * a.r.h).total_cmp(&(b.r.w * b.r.h))).copied()) { self.wheel = e.rollen; self.pad.ziel = Some(l.r); }
        }
        self.fokus = Some(f);
        self.fokus_pos = f.center();
        self.mouse = klickpunkt(orte, f);
        let klick = !geweckt && self.pad.druck(A);
        // nothing to show where the frame stands: the nearest info, Y goes on to the next one, a step or A ends it
        if self.pad.info.is_some() && (schritt.is_some() || klick) { (self.pad.details, self.pad.info) = (false, None); }
        if self.pad.details_t == 3 && !eigen && self.pad.details { if infos.is_empty() { self.pad.details = false; } else { self.pad.info = Some(0); } }
        info_folge(&mut infos, f.center());
        self.pad.info_n = infos.len();
        if let Some(r) = self.pad.info.and_then(|n| infos.get(n)) { self.mouse = r.center(); self.pad.info_r = Some(*r); }
        if klick { self.clicked = true; self.tasten_klick = true; }
    }
    /// The pads of this frame, or the preview aid CALCIOM_PAD=<A B X Y l r o u < > [ ] m v s w p h .>, one sign per frame (h: A still held).
    fn pad_lesen(&mut self, da: bool) -> Eingabe {
        static PROBE: std::sync::OnceLock<Option<Vec<char>>> = std::sync::OnceLock::new();
        if let Some(p) = PROBE.get_or_init(|| std::env::var("CALCIOM_PAD").ok().map(|s| s.chars().collect())) {
            if !da { return Eingabe::default(); }
            self.pad.probe += 1;
            return p.get(self.pad.probe - 1).map_or(Eingabe::default(), |c| zeichen_eingabe(*c));
        }
        if wahl() == 3 || cfg!(test) { return Eingabe::default(); }
        let vorn = pads_zaehlen(im_vordergrund(), crate::fl27::laeuft_gemerkt());
        self.pad.takt.schritt(&lesen(), macroquad::time::get_frame_time(), vorn)
    }
}
pub fn zeichen_eingabe(c: char) -> Eingabe {
    let t = |neu: u16| Eingabe { neu, gehalten: neu, ..Default::default() };
    let w = |x: f32, y: f32| Eingabe { weg: Some(vec2(x, y)), ..Default::default() };
    match c { 'o' => w(0.0, -1.0), 'u' => w(0.0, 1.0), 'l' => w(-1.0, 0.0), 'r' => w(1.0, 0.0), 'A' => t(A), 'B' => t(B), 'X' => t(X), 'Y' => t(Y), '<' => t(LB), '>' => t(RB), '[' => t(LT), ']' => t(RT), 'm' => t(MENUE), 'v' => t(ANSICHT), 'p' => t(L3),
        's' => Eingabe { rollen: -1.0, ..Default::default() }, 'w' => Eingabe { rollen: 1.0, ..Default::default() }, 'h' => Eingabe { gehalten: A, ..Default::default() }, _ => Eingabe::default() }
}
/// Y: opens, goes on to the next info while it shows infos, closes after the last one or where the frame has its own.
fn y_schritt(y: bool, offen: bool, info: Option<usize>, n: usize) -> (bool, Option<usize>) {
    match (y, offen, info) {
        (false, true, _) => (true, info),
        (false, false, _) => (false, None),
        (true, false, _) => (true, None),
        (true, true, Some(i)) if i + 1 < n => (true, Some(i + 1)),
        _ => (false, None),
    }
}
/// Each info once, the nearest to the frame first.
fn info_folge(infos: &mut Vec<Rect>, von: Vec2) {
    infos.sort_by(|a, b| (a.center() - von).length().total_cmp(&(b.center() - von).length()));
    infos.dedup();
}
/// On the page, not in the menu bar or the head.
fn auf_seite(p: Vec2) -> bool { p.x > crate::pages::leiste_breite() && p.y > crate::pages::KOPF_H }
/// The place the frame stands on: `f` itself, else the smallest place at its middle, else the nearest to `pos`.
pub fn platz_finden(orte: &[Rect], f: Option<Rect>, pos: Vec2) -> Option<Rect> {
    let da = orte.iter().filter(|o| !crate::ui::fokus_blatt(o));
    if let Some(f) = f {
        if da.clone().any(|o| *o == f) { return Some(f); }
        let nah = |o: &&Rect| (o.w - f.w).abs() + (o.h - f.h).abs();
        if let Some(o) = da.clone().filter(|o| o.contains(f.center())).min_by(|a, b| nah(a).total_cmp(&nah(b))) { return Some(*o); }
    }
    // a page's start is on the page, not in the bars around it
    let nur = f.is_none() && auf_seite(pos) && da.clone().any(|o| auf_seite(o.center()));
    let da = da.filter(|o| !nur || auf_seite(o.center()));
    let weit = |o: &Rect| (vec2(pos.x.clamp(o.x, o.x + o.w), pos.y.clamp(o.y, o.y + o.h)) - pos).length() + (o.center() - pos).length() * 0.01;
    da.min_by(|a, b| weit(a).total_cmp(&weit(b))).copied()
}
/// Where to click so that the click is for `f`: its middle, or beside a button that lies there (the first drawn takes it).
pub fn klickpunkt(orte: &[Rect], f: Rect) -> Vec2 {
    let frei = |p: Vec2| orte.iter().find(|o| o.contains(p)).is_none_or(|o| *o == f);
    let m = f.center();
    if frei(m) { return m; }
    [0.25, 0.1, 0.75, 0.4, 0.6, 0.03, 0.9, 0.97].iter().flat_map(|x| [0.5, 0.2, 0.8].map(|y| vec2(f.x + f.w * x, f.y + f.h * y))).find(|p| frei(*p)).unwrap_or(m)
}
/// All places that steps from `von` lead to.
fn erreicht(orte: &[Rect], von: Rect, schritt: impl Fn(Rect, Vec2) -> Option<Rect>) -> Vec<Rect> {
    let mut weg: Vec<Rect> = orte.iter().find(|o| **o == von).copied().into_iter().collect();
    let mut i = 0;
    while i < weg.len() {
        for d in WEGE { if let Some(n) = schritt(weg[i], d) { if !weg.contains(&n) { weg.push(n); } } }
        i += 1;
    }
    weg
}
const WEGE: [Vec2; 4] = [vec2(0.0, 1.0), vec2(0.0, -1.0), vec2(1.0, 0.0), vec2(-1.0, 0.0)];
/// The next place in direction `d`. What no way from here leads to hangs on the reached place nearest to it, so nothing
/// clickable stays out of reach.
pub fn naechster(orte: &[Rect], f: Rect, d: Vec2) -> Option<Rect> {
    // up and down stay in the menu bar or on the page; left, right and the View button change between them
    let sw = crate::pages::leiste_breite();
    let (leiste, seite): (Vec<Rect>, Vec<Rect>) = orte.iter().partition(|o| o.center().x < sw);
    let gerade = |f: Rect, d: Vec2| crate::ui::fokus_naechster(if d.x != 0.0 { orte } else if f.center().x < sw { &leiste } else { &seite }, f, d);
    // counted from the first place, so the extra steps are the same wherever the frame stands
    let Some(erster) = orte.iter().find(|o| !crate::ui::fokus_blatt(o)) else { return None };
    let mut weg = erreicht(orte, *erster, gerade);
    let mut rest: Vec<Rect> = orte.iter().filter(|u| !crate::ui::fokus_blatt(u) && !weg.contains(u)).copied().collect();
    let nach = |e: &Rect, u: &Rect| { let z = u.center() - e.center(); if z.x.abs() > z.y.abs() { vec2(z.x.signum(), 0.0) } else { vec2(0.0, z.y.signum()) } };
    // the nearest pair first; each place takes one more per direction
    let mut belegt: Vec<(Rect, Vec2)> = vec![];
    while !rest.is_empty() {
        let paare = weg.iter().flat_map(|e| rest.iter().map(move |u| (*e, *u))).filter(|(e, u)| !belegt.contains(&(*e, nach(e, u))));
        let Some((e, u)) = paare.min_by(|a, b| (a.0.center() - a.1.center()).length().total_cmp(&(b.0.center() - b.1.center()).length())) else { break };
        let n = nach(&e, &u);
        // put in between: e, then u, then what came after e
        if e == f && n == d { return Some(u); }
        if u == f && n == d { return gerade(e, d).or_else(|| gerade(f, d)); }
        if u == f && n == -d { return Some(e); }
        belegt.extend([(e, n), (u, n), (u, -n)]);
        rest.retain(|r| *r != u);
        weg.push(u);
    }
    gerade(f, d)
}
/// The places that some other place has no way to (the round of all pages, the tests).
pub fn unerreichbar(orte: &[Rect]) -> Vec<Rect> {
    let da: Vec<Rect> = orte.iter().filter(|o| !crate::ui::fokus_blatt(o)).copied().collect();
    let ziele: Vec<[Option<Rect>; 4]> = da.iter().map(|f| WEGE.map(|d| naechster(&da, *f, d))).collect();
    let tafel = |f: Rect, d: Vec2| ziele[da.iter().position(|o| *o == f)?][WEGE.iter().position(|w| *w == d)?];
    let mut fehlt: Vec<Rect> = vec![];
    for f in &da { let weg = erreicht(&da, *f, tafel); for o in &da { if !weg.contains(o) && !fehlt.contains(o) { fehlt.push(*o); } } }
    fehlt
}

// ------------------------------------------------------------ the on-screen keyboard
/// Letters, digits and signs for a text field; A types, X deletes, Y is the space, Menu or OK finishes, B closes.
#[derive(Default)]
pub struct Tastatur { x: usize, y: usize, gross: bool, blatt: usize }
/// The rows of a sheet; the last row holds the keys with words (shift, next sheet, delete, OK).
fn reihen(blatt: usize) -> [&'static str; 4] {
    match blatt {
        1 => ["1234567890", "äöüßåæøœñç", "áéíóúàèìòù", "âêîôûãõëï"], // roh
        2 => ["1234567890", "ςερτυθιοπ", "ασδφγηξκλ", "ζχψωβνμ"], // roh
        _ => ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm.,-"], // roh
    }
}
const BEFEHLE: usize = 4;
impl Tastatur {
    fn zeichen(&self) -> Option<char> {
        let c = reihen(self.blatt).get(self.y)?.chars().nth(self.x)?;
        Some(if self.gross && c != 'ß' { c.to_uppercase().next().unwrap_or(c) } else { c })
    }
    fn breite_von(&self, y: usize) -> usize { reihen(self.blatt).get(y).map_or(BEFEHLE, |r| r.chars().count()) }
    /// One frame of input; false when it closes.
    fn schritt(&mut self, e: &Eingabe, ui: &mut Ui) -> bool {
        if let Some(d) = e.weg {
            let alt = self.breite_von(self.y);
            if d.y != 0.0 { self.y = (self.y as i32 + d.y as i32).rem_euclid(5) as usize; }
            let n = self.breite_von(self.y);
            // from the letters to the wide keys below them and back: the same place on the screen
            if d.y != 0.0 && (alt == BEFEHLE) != (n == BEFEHLE) { self.x = (self.x * n + n / 2) / alt; }
            self.x = if d.x != 0.0 { (self.x as i32 + d.x as i32).rem_euclid(n as i32) as usize } else { self.x.min(n - 1) };
        }
        let an = |t: u16| e.neu & t != 0;
        if an(X) { ui.key_back = true; }
        if an(Y) { ui.typed.push(' '); }
        let mut fertig = an(MENUE);
        if an(A) {
            match self.zeichen() {
                Some(c) => { ui.typed.push(c); self.gross = false; }
                None => match self.x { 0 => self.gross = !self.gross, 1 => self.blatt = (self.blatt + 1) % 3, 2 => ui.key_back = true, _ => fertig = true },
            }
        }
        if fertig { ui.key_enter = true; taste_druecken(KeyCode::Enter); }
        !fertig && !an(B)
    }
    fn zeichnen(&self, ui: &Ui) {
        let (w, zh) = (760.0, 46.0);
        // away from the field that is being typed into
        let y0 = if ui.mouse.y > hoehe() * 0.5 { 76.0 } else { hoehe() - 5.0 * zh - 40.0 };
        let x0 = (breite() - w) / 2.0;
        rrect(x0 - 4.0, y0 - 2.0, w + 8.0, 5.0 * zh + 30.0, 14.0, Theme::schatten());
        rrect(x0, y0, w, 5.0 * zh + 22.0, 12.0, Theme::flaeche());
        rrect_line(x0, y0, w, 5.0 * zh + 22.0, 12.0, Theme::linie());
        for y in 0..5 {
            let n = self.breite_von(y);
            let zw = (w - 20.0) / n as f32;
            for x in 0..n {
                let r = Rect::new(x0 + 10.0 + x as f32 * zw + 3.0, y0 + 10.0 + y as f32 * zh + 3.0, zw - 6.0, zh - 6.0);
                let hier = (x, y) == (self.x, self.y);
                rrect(r.x, r.y, r.w, r.h, 7.0, if hier { Theme::text() } else if y == 4 && x == 0 && self.gross { Theme::akzent() } else { Theme::knopf() });
                let hier_t = Tastatur { x, y, ..*self };
                let t = match hier_t.zeichen() { Some(c) => c.to_string(), None => crate::inhalt::t(["ui.pad.umschalt", "ui.pad.mehr_zeichen", "ui.pad.loeschen", "ui.pad.fertig"][x]).to_string() };
                ui.text_center(&ui.fit(&t, 19.0, r.w - 8.0), r.x + r.w / 2.0, r.y + r.h / 2.0 + 7.0, 19.0, if hier { Theme::grund() } else { Theme::text() });
            }
        }
    }
}

// ------------------------------------------------------------ frame, pointer and the bar with the buttons
/// Height of the bar at the foot; the pages above get that much less room (ui::hoehe_setzen), so it covers nothing.
pub const LEISTE_H: f32 = 34.0;
impl Pad {
    pub fn leiste_h(&self) -> f32 { if self.an { LEISTE_H } else { 0.0 } }
}
/// Everything of the pad drawn over the page: pointer, keyboard, bar.
pub fn zeichnen(ui: &Ui) {
    if !ui.pad.an { return; }
    if ui.pad.zeiger {
        let m = ui.fokus_pos;
        let (a, b, c) = (m, m + vec2(0.0, 24.0), m + vec2(17.0, 17.0));
        draw_triangle(a, b, c, WHITE);
        draw_triangle_lines(a, b, c, 2.0, macroquad::prelude::BLACK);
    }
    if let Some(t) = &ui.pad.tastatur { t.zeichnen(ui); }
    let t = crate::inhalt::t;
    let reiter = ui.pad.hat_reiter.get();
    if let Some(r) = ui.pad.info_r { crate::ui::rrect_rand(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, 6.0, 2.0, Theme::akzent()); }
    let details = ui.pad.info.map_or(t("ui.pad.details").to_string(), |i| format!("{} {}/{}", t("ui.pad.details"), i + 1, ui.pad.info_n)); // roh
    let hinweise: Vec<(Vec<u16>, &str)> = if ui.pad.tastatur.is_some() {
        vec![(vec![A], t("ui.pad.tippen")), (vec![X], t("ui.pad.loeschen")), (vec![Y], t("ui.pad.leer")), (vec![MENUE], t("ui.pad.fertig")), (vec![B], t("aktion.schliessen"))]
    } else {
        let auf_regler = ui.fokus.is_some_and(|f| ui.pad.regler.borrow().contains(&f));
        let mut h: Vec<(Vec<u16>, &str)> = vec![(if auf_regler { vec![KREUZ_LR] } else { vec![A] }, t(if auf_regler { "ui.pad.wert" } else { "ui.pad.waehlen" })), (vec![B], t(if ui.pad.details { "aktion.schliessen" } else { "karrieren.zurueck" })), (vec![Y], &details), (vec![X], t("ui.pad.mehr"))];
        if reiter & LB != 0 { h.push((vec![LB, RB], t("ui.pad.reiter"))); }
        if reiter & LT != 0 { h.push((vec![LT, RT], t("ui.pad.unterreiter"))); }
        if ui.pad.listen.borrow().iter().any(|l| l.gesamt > l.sichtbar) { h.push((vec![R_STICK], t("ui.pad.rollen"))); }
        h.push((vec![L3], t("ui.pad.zeiger")));
        h.push((vec![ANSICHT], t("ui.pad.leiste")));
        h.push((vec![MENUE], t("ui.pad.weiter")));
        h
    };
    let (vx, y) = (crate::ui::versatz(), hoehe());
    macroquad::prelude::draw_rectangle(-vx, y, breite() + 2.0 * vx, LEISTE_H, Theme::leiste());
    macroquad::prelude::draw_rectangle(-vx, y, breite() + 2.0 * vx, 1.0, Theme::linie());
    // long languages: smaller letters, never cut
    let breit = |g: f32| hinweise.iter().map(|(z, s)| z.iter().map(|z| zeichen_breite(*z) + 4.0).sum::<f32>() + 4.0 + ui.measure(s, g) + 22.0).sum::<f32>();
    let g = [15.0, 14.0, 13.0, 12.0, 11.0].into_iter().find(|&g| breit(g) <= breite() - 24.0).unwrap_or(10.0);
    let mut x = 16.0;
    for (z, s) in &hinweise {
        for z in z { taste_zeichnen(ui, *z, x, y + LEISTE_H / 2.0); x += zeichen_breite(*z) + 4.0; }
        x += 4.0;
        ui.text(s, x, y + LEISTE_H / 2.0 + 5.0, g, Theme::text2());
        x += ui.measure(s, g) + 22.0;
    }
}
const KREUZ_LR: u16 = 0x4000;
const R_STICK: u16 = 0x8000;
fn zeichen_breite(z: u16) -> f32 { if z & (LB | RB | LT | RT) != 0 { 30.0 } else { 22.0 } }
/// A button's sign, drawn here: letters in a circle, or the four shapes; shoulder buttons as a key with their name.
fn taste_zeichnen(ui: &Ui, z: u16, x: f32, y: f32) {
    use crate::ui::hex;
    let (ps, w) = (playstation(), zeichen_breite(z));
    let (mx, c) = (x + w / 2.0, Theme::text());
    let schrift = |s: &str, g: f32, c| ui.text_center(s, mx, y + g * 0.36, g, c);
    match z {
        A | B | X | Y => {
            draw_circle(mx, y, 11.0, hex(0x20242b));
            let i = [A, B, X, Y].iter().position(|t| *t == z).unwrap_or(0);
            if !ps { schrift(["A", "B", "X", "Y"][i], 15.0, hex([0x7bd66a, 0xff7a6e, 0x6fb2ff, 0xffd257][i])); return; } // roh
            let f = hex([0x8fb8ff, 0xff8d8d, 0xe9a3dc, 0x7fe0c0][i]);
            match z {
                A => { draw_line(mx - 4.5, y - 4.5, mx + 4.5, y + 4.5, 2.0, f); draw_line(mx - 4.5, y + 4.5, mx + 4.5, y - 4.5, 2.0, f); }
                B => crate::ui::draw_circle_lines(mx, y, 5.0, 2.0, f),
                X => macroquad::prelude::draw_rectangle_lines(mx - 5.0, y - 5.0, 10.0, 10.0, 3.5, f),
                _ => { let p = [vec2(mx, y - 6.0), vec2(mx + 5.5, y + 4.0), vec2(mx - 5.5, y + 4.0)]; for k in 0..3 { let (a, b) = (p[k], p[(k + 1) % 3]); draw_line(a.x, a.y, b.x, b.y, 2.0, f); } }
            }
        }
        LB | RB | LT | RT => {
            rrect_line(x, y - 10.0, w, 20.0, 5.0, Theme::text2());
            let i = [LB, RB, LT, RT].iter().position(|t| *t == z).unwrap_or(0);
            schrift(if ps { ["L1", "R1", "L2", "R2"] } else { ["LB", "RB", "LT", "RT"] }[i], 13.0, c); // roh
        }
        MENUE => for k in -1..=1 { draw_line(mx - 7.0, y + k as f32 * 5.0, mx + 7.0, y + k as f32 * 5.0, 2.0, c); },
        ANSICHT => { rrect_line(mx - 8.0, y - 7.0, 11.0, 9.0, 1.5, c); rrect_line(mx - 3.0, y - 2.0, 11.0, 9.0, 1.5, c); }
        KREUZ_LR => for s in [-1.0, 1.0] { draw_triangle(vec2(mx + s * 9.0, y), vec2(mx + s * 3.0, y - 5.0), vec2(mx + s * 3.0, y + 5.0), c); },
        _ => { crate::ui::draw_circle_lines(mx, y, 10.0, 1.8, Theme::text2()); schrift(if z == L3 { "L" } else { "R" }, 13.0, c); } // roh
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn pad(tasten: u16, l: Vec2) -> Vec<(usize, Roh)> { vec![(0, Roh { tasten, links: l, ..Default::default() })] }
    fn bereit() -> Takt { let mut t = Takt::default(); t.schritt(&pad(0, Vec2::ZERO), 0.016, true); t }

    #[test]
    fn tasten_zaehlen_einmal() {
        let mut t = bereit();
        assert_eq!(t.schritt(&pad(A, Vec2::ZERO), 0.016, true).neu, A);
        assert_eq!(t.schritt(&pad(A | RB, Vec2::ZERO), 0.016, true).neu, RB);
        assert_eq!(t.schritt(&pad(0, Vec2::ZERO), 0.016, true).neu, 0);
        assert_eq!(t.schritt(&pad(A, Vec2::ZERO), 0.016, true).neu, A);
    }
    #[test]
    fn totzone_und_staerkere_achse() {
        let mut t = bereit();
        assert_eq!(t.schritt(&pad(0, vec2(0.4, 0.2)), 0.016, true).weg, None, "inside the dead zone");
        assert_eq!(t.schritt(&pad(0, vec2(0.9, 0.5)), 0.016, true).weg, Some(vec2(1.0, 0.0)));
        // still held at 0.4: the direction stays, no second step yet; below the lower limit it ends
        assert_eq!(t.schritt(&pad(0, vec2(0.4, 0.0)), 0.016, true).weg, None);
        t.schritt(&pad(0, vec2(0.1, 0.0)), 0.016, true);
        assert_eq!(t.schritt(&pad(0, vec2(0.0, -0.8)), 0.016, true).weg, Some(vec2(0.0, -1.0)));
    }
    #[test]
    fn halten_wiederholt() {
        let mut t = bereit();
        let n = (0..60).filter(|_| t.schritt(&pad(0, vec2(0.0, 1.0)), 1.0 / 60.0, true).weg.is_some()).count();
        assert!((6..=10).contains(&n), "one second held: {n} steps");
        let mut t = bereit();
        assert_eq!((0..20).filter(|_| t.schritt(&pad(0, vec2(0.0, 1.0)), 1.0 / 60.0, true).weg.is_some()).count(), 1, "a short push is one step");
    }
    #[test]
    fn rechter_stick_rollt_nach_ausschlag() {
        let zahl = |y: f32| { let mut t = bereit(); (0..60).map(|_| t.schritt(&[(0, Roh { rechts: vec2(0.0, y), ..Default::default() })], 1.0 / 60.0, true).rollen).sum::<f32>() };
        assert_eq!(zahl(0.1), 0.0);
        assert!(zahl(1.0) <= -18.0 && zahl(0.5) < 0.0 && zahl(0.5) > zahl(1.0), "down is a negative wheel: {} {}", zahl(0.5), zahl(1.0));
        assert!(zahl(-1.0) >= 18.0);
    }
    /// Nested and overlapping lists: the wheel is for one of them, and for none behind an open choice list.
    #[test]
    fn rad_ist_nur_fuer_eine_liste() {
        let l = |x: f32, y: f32, w: f32, h: f32, gesamt: usize| Liste { r: Rect::new(x, y, w, h), vorher: 0, start: 0, gesamt, sichtbar: 10 };
        let (seite, innen, kurz) = (l(0.0, 0.0, 800.0, 600.0, 50), l(100.0, 100.0, 300.0, 200.0, 30), l(500.0, 100.0, 200.0, 200.0, 5));
        let alle = [seite, innen, kurz];
        assert_eq!(rad_fuer(&alle, None, vec2(150.0, 150.0), -1.0), (-1.0, Some(innen.r)));
        assert_eq!(rad_fuer(&alle, None, vec2(50.0, 50.0), -1.0), (-1.0, Some(seite.r)));
        assert_eq!(rad_fuer(&alle, None, vec2(550.0, 150.0), 1.0), (1.0, Some(seite.r)), "a list that fits leaves the wheel to the page");
        assert_eq!(rad_fuer(&alle, None, vec2(150.0, 150.0), 0.0), (0.0, None));
        // a map has no rows
        let karte = Liste { gesamt: 0, sichtbar: 0, ..innen };
        assert_eq!(rad_fuer(&[seite, karte], None, vec2(150.0, 150.0), 1.0).1, Some(karte.r));
        // an open choice list: beside it, or when it is short, nothing scrolls
        assert_eq!(rad_fuer(&[innen], Some(innen.r), vec2(150.0, 150.0), -1.0), (-1.0, Some(innen.r)));
        assert_eq!(rad_fuer(&[innen], Some(innen.r), vec2(50.0, 50.0), -1.0), (0.0, None));
        assert_eq!(rad_fuer(&[kurz], Some(kurz.r), vec2(550.0, 150.0), -1.0), (0.0, None));
    }
    #[test]
    fn nur_das_fenster_vorn_zaehlt() {
        use macroquad::miniquad::EventHandler;
        let mut v = Vorn::default();
        assert!(pads_zaehlen(v.vorn, false) && !pads_zaehlen(v.vorn, true), "focus unknown: FL27 blocks");
        v.window_minimized_event();
        assert!(!pads_zaehlen(v.vorn, true) && !pads_zaehlen(v.vorn, false), "in the background");
        v.window_restored_event();
        assert!(pads_zaehlen(v.vorn, true), "back in CalcioM while FL27 runs");
    }
    /// The held button shows up only some frames after coming back: no click either.
    #[test]
    fn verspaetet_gemeldete_taste_klickt_nicht() {
        let mut t = bereit();
        t.schritt(&pad(0, Vec2::ZERO), 0.016, false);
        for _ in 0..3 { t.schritt(&pad(0, Vec2::ZERO), 0.016, true); }
        for _ in 0..30 { assert_eq!(t.schritt(&pad(A, Vec2::ZERO), 0.016, true), Eingabe::default()); }
        t.schritt(&pad(0, Vec2::ZERO), 0.016, true);
        assert_eq!(t.schritt(&pad(A, Vec2::ZERO), 0.016, true).neu, A);
    }
    /// Not in front: nothing gets through, and a button held while coming back counts only after letting go.
    #[test]
    fn sperre_im_hintergrund() {
        let mut t = bereit();
        assert_eq!(t.schritt(&pad(A, vec2(1.0, 0.0)), 0.016, false), Eingabe::default());
        assert_eq!(t.schritt(&pad(A, vec2(1.0, 0.0)), 0.2, true), Eingabe::default());
        assert_eq!(t.schritt(&pad(A, Vec2::ZERO), 0.016, true), Eingabe::default());
        t.schritt(&pad(0, Vec2::ZERO), 0.016, true);
        assert_eq!(t.schritt(&pad(A, Vec2::ZERO), 0.016, true).neu, A);
    }
    /// A second pad plugged in with a stuck axis stays out; the first goes on. Unplugged and back: it has to rest first.
    #[test]
    fn mehrere_pads() {
        let mut t = bereit();
        let zwei = |a: u16| vec![(0, Roh { tasten: a, ..Default::default() }), (1, Roh { links: vec2(-1.0, 0.0), ..Default::default() })];
        assert_eq!(t.schritt(&zwei(0), 0.016, true).weg, None);
        assert_eq!(t.schritt(&zwei(B), 0.016, true).neu, B);
        t.schritt(&[], 0.016, true);
        assert_eq!(t.schritt(&pad(A, Vec2::ZERO), 0.016, true).neu, 0);
    }
    #[test]
    fn rahmen_geht_nie_verloren() {
        let o = [Rect::new(0.0, 0.0, 100.0, 40.0), Rect::new(0.0, 50.0, 100.0, 40.0), Rect::new(500.0, 0.0, 60.0, 40.0), Rect::new(70.0, 55.0, 20.0, 20.0)];
        assert_eq!(platz_finden(&o, Some(o[1]), Vec2::ZERO), Some(o[1]), "the same place");
        assert_eq!(platz_finden(&o, Some(Rect::new(2.0, 52.0, 100.0, 40.0)), Vec2::ZERO), Some(o[1]), "moved a little");
        assert_eq!(platz_finden(&o, Some(Rect::new(900.0, 900.0, 10.0, 10.0)), vec2(905.0, 905.0)), Some(o[2]), "gone: the nearest");
        assert_eq!(platz_finden(&[], None, Vec2::ZERO), None);
        // the click for the row goes beside the button in it
        let mit = [o[3], o[1]];
        assert!(!o[3].contains(klickpunkt(&mit, o[1])) && o[1].contains(klickpunkt(&mit, o[1])));
        let mitte = [Rect::new(40.0, 60.0, 20.0, 20.0), o[1]];
        assert!(!mitte[0].contains(klickpunkt(&mitte, o[1])));
    }
    #[test]
    fn y_geht_durch_die_infos() {
        assert_eq!(y_schritt(true, false, None, 0), (true, None), "opens");
        assert_eq!(y_schritt(true, true, None, 5), (false, None), "the frame's own popup: Y closes it");
        assert_eq!(y_schritt(true, true, Some(0), 2), (true, Some(1)));
        assert_eq!(y_schritt(true, true, Some(1), 2), (false, None), "after the last one");
        let (nah, fern) = (Rect::new(10.0, 0.0, 10.0, 10.0), Rect::new(90.0, 0.0, 10.0, 10.0));
        let mut i = vec![fern, nah, fern];
        info_folge(&mut i, Vec2::ZERO);
        assert_eq!(i, [nah, fern]);
    }
    #[test]
    fn runter_bleibt_auf_der_seite() {
        let sw = crate::pages::leiste_breite();
        // a tab at the page's edge, the menu bar's next item close by, the list farther down
        let o = [Rect::new(sw + 10.0, 80.0, 60.0, 30.0), Rect::new(0.0, 115.0, sw, 60.0), Rect::new(sw + 10.0, 300.0, 400.0, 40.0)];
        assert_eq!(naechster(&o, o[0], vec2(0.0, 1.0)), Some(o[2]));
        assert!(unerreichbar(&o).is_empty());
    }
    #[test]
    fn unerreichbares_wird_gemeldet() {
        let o = [Rect::new(0.0, 0.0, 40.0, 40.0), Rect::new(60.0, 0.0, 40.0, 40.0), Rect::new(0.0, 60.0, 40.0, 40.0)];
        assert!(unerreichbar(&o).is_empty());
        // a small button inside a wide row, another right over it: plain steps miss it, naechster does not
        let o = [Rect::new(0.0, 0.0, 300.0, 40.0), Rect::new(140.0, 10.0, 20.0, 20.0), Rect::new(0.0, 50.0, 300.0, 40.0)];
        assert!(erreicht(&o, o[0], |f, d| crate::ui::fokus_naechster(&o, f, d)).len() < 3);
        assert!(unerreichbar(&o).is_empty());
    }
    #[test]
    fn tastatur_wege() {
        let t = Tastatur { x: 9, y: 3, gross: true, blatt: 0 };
        assert_eq!(Tastatur { x: 1, y: 1, ..t }.zeichen(), Some('W'));
        for b in 0..3 { for r in reihen(b) { assert!(r.chars().count() <= 10); } }
    }
    #[test]
    fn eine_taste_nur_einmal() {
        TASTEN.with(|t| t.borrow_mut().clear());
        taste_druecken(KeyCode::Escape);
        assert!(taste_nehmen(KeyCode::Escape) && !taste_nehmen(KeyCode::Escape));
        let p = Pad::default();
        p.freigeben(LB);
        assert_eq!(p.naechster_reiter(LB, RB, 0, 4), Some(3));
        assert_eq!(p.naechster_reiter(LB, RB, 0, 4), None);
    }
}
