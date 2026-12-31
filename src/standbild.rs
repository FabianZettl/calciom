//! Stills of both teams' 3D figures: for the page with both line-ups (aufgebot.rs) and the TV cards (tv.rs). Once FL27
//! is in front nothing is loaded any more (figur::ruht), so they are made before: from the match page on, a few players
//! at a time, each figure let go as soon as his picture is taken. They stay in memory only and go with the match. Who is
//! not ready keeps his photo; the start of the match never waits.
use crate::game::Career;
use macroquad::prelude::*;
use std::collections::HashMap;

/// Pixels of a still and how much of him it shows (figur::gruppe: 1 = down to the hips).
const GR: (u32, u32) = (442, 384);
const LANG: f32 = 0.8;
/// How many load at the same time, and the seconds one may take before the next one's turn.
const ZUGLEICH: usize = 3;
const GEDULD: f64 = 8.0;

struct Auftrag { p: usize, klub: usize, hemd: u8, seit: Option<f64> }
#[derive(Default)]
struct Lager { spiel: Option<(u32, usize, usize)>, offen: Vec<Auftrag>, bilder: HashMap<usize, image::RgbaImage>, seite: HashMap<usize, Texture2D>, start: f64, ms: Vec<f64>, fertig: bool }
thread_local! { static LAGER: std::cell::RefCell<Lager> = Default::default(); }

/// Both elevens first, then the benches.
fn wer(c: &Career, h: usize, a: usize) -> Vec<(usize, usize)> {
    let elf = |k: usize| -> Vec<usize> { if k == c.own { c.current_xi() } else { c.gegner_elf_heute(k) }.iter().map(|x| x.1).collect() };
    let e = [h, a].map(elf);
    let b = [0, 1].map(|i| if [h, a][i] == c.own { c.bank_fuer(&e[i]) } else { c.gegner_bank([h, a][i], &e[i]) });
    [(h, &e[0]), (a, &e[1]), (h, &b[0]), (a, &b[1])].into_iter().flat_map(|(k, l)| l.iter().map(move |&p| (p, k))).filter(|x| x.0 < c.world.players.len()).collect()
}
/// One step a frame for the match of today; nothing while FL27 is in front.
pub fn takt(c: &Career, t: f32) {
    let Some(m) = c.today_match() else { return };
    let (f, sider) = (c.fixture(m), crate::fl27::sider());
    if !c.feature("figur_3d") || crate::figur::ruht() || !crate::figur::bereit(&sider) { return; } // roh
    let jetzt = crate::ui::jetzt();
    LAGER.with(|l| {
        let l = &mut *l.borrow_mut();
        if l.spiel != Some((c.abs(), f.h, f.a)) {
            let nr = c.trikot_nr(f.day);
            let hemd = [(f.h, nr.0), (f.a, nr.1)].map(|(k, n)| n.min((crate::trikots::von_team(c.world.clubs[k].id).len() as u8).saturating_sub(1)));
            let offen = wer(c, f.h, f.a).into_iter().filter(|&(p, k)| crate::pages::in_3d(c, p, k as i32)).map(|(p, k)| Auftrag { p, klub: k, hemd: hemd[(k == f.a) as usize], seit: None }).collect();
            *l = Lager { spiel: Some((c.abs(), f.h, f.a)), offen, start: jetzt, ..Default::default() };
        }
        if l.offen.is_empty() {
            if !l.fertig && !l.ms.is_empty() {
                l.fertig = true;
                l.ms.sort_by(f64::total_cmp);
                let mb = l.bilder.values().map(|b| b.as_raw().len()).sum::<usize>() as f64 / 1e6;
                let z = format!("TV: {} stills in {:.1} s, {:.0} ms a player (median), {:.0} ms the longest, {mb:.0} MB", l.bilder.len(), jetzt - l.start, l.ms[l.ms.len() / 2], l.ms[l.ms.len() - 1]); // roh
                if std::env::var_os("CALCIOM_BILDZEIT").is_some() { eprintln!("{z}"); }
                crate::fl27::log(&z);
            }
            return;
        }
        let n = l.offen.len().min(ZUGLEICH);
        let wer: Vec<_> = l.offen[..n].iter().map(|x| { let pl = &c.world.players[x.p]; (pl.id, c.world.clubs[x.klub].id, pl.pos == crate::id("GK")) }).collect();
        // in the shirt of this match: the picture counts only when he wore it already before it was drawn
        let passt: Vec<bool> = wer.iter().zip(&l.offen).map(|(w, x)| crate::figur::anziehen(w.0, w.1, x.hemd)).collect();
        let bilder = crate::figur::gruppe(&sider, &wer.iter().map(|&w| (w, 0.0)).collect::<Vec<_>>(), GR, LANG, t, 0.0);
        for i in (0..n).rev() {
            let seit = *l.offen[i].seit.get_or_insert(jetzt);
            let da = bilder[i].as_ref().filter(|_| passt[i]);
            if let Some(b) = da {
                let b = b.get_texture_data();
                // the target is stored bottom row first
                if let Some(b) = image::RgbaImage::from_raw(b.width as u32, b.height as u32, b.bytes) { l.bilder.insert(l.offen[i].p, image::imageops::flip_vertical(&b)); l.ms.push((jetzt - seit) * 1000.0); }
            } else if jetzt - seit > GEDULD { crate::fl27::log(&format!("TV: no still of player {}, his photo is shown", wer[i].0)); } else { continue; } // roh
            // the page may show him itself in this same frame
            crate::figur::nochmal(wer[i].0, wer[i].1);
            l.offen.remove(i);
        }
    });
}
/// Everybody's turn is over (or there is nobody to load).
pub fn fertig() -> bool { LAGER.with(|l| { let l = l.borrow(); l.spiel.is_some() && l.offen.is_empty() }) }
/// The still of a player as a texture for the card being drawn.
pub fn bild(p: usize) -> Option<Texture2D> { LAGER.with(|l| l.borrow().bilder.get(&p).map(|b| Texture2D::from_rgba8(b.width() as u16, b.height() as u16, b.as_raw()))) }
/// The same for a page, which shows it frame after frame.
pub fn textur(p: usize) -> Option<Texture2D> { LAGER.with(|l| { let l = &mut *l.borrow_mut(); let b = l.bilder.get(&p)?; Some(l.seite.entry(p).or_insert_with(|| { let t = Texture2D::from_rgba8(b.width() as u16, b.height() as u16, b.as_raw()); t.set_filter(FilterMode::Linear); t }).clone()) }) }
/// The match is over: the memory is free again.
pub fn leeren() { LAGER.with(|l| if l.borrow().spiel.is_some() { *l.borrow_mut() = Lager::default(); }) }
