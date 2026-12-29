//! Overview of the transfer market (Fabian 29.12.): our open talks, the rumour mill and the latest moves, for our league
//! or worldwide (there only big clubs and strong players). Rumours are real talks between AI clubs (kimarkt.rs).
use super::common::*;
use crate::game::*;
use crate::ui::*;
use crate::world::*;
use macroquad::prelude::*;

impl Career {
    /// Belongs a move between these clubs (-1: without a club) into the list of our league or of the world?
    fn tn_zeigen(&self, p: usize, von: i32, nach: i32, welt: bool) -> bool {
        let verein = |c: i32| usize::try_from(c).ok().and_then(|c| self.world.clubs.get(c));
        let beide = [verein(von), verein(nach)];
        if !welt { return beide.iter().flatten().any(|c| c.league == self.league()); }
        let gross = crate::regeln::f("medien", "relevanz.grosser_verein_ab");
        self.world.players[p].value >= crate::regeln::f("transfers", "ki_welt.relevanz.band_ab") as f64 || beide.iter().flatten().any(|c| c.level >= gross)
    }
    /// Talks between other clubs that are still running, the most valuable first.
    pub fn tn_geruechte(&self, welt: bool) -> Vec<Anbahnung> {
        let abs = self.abs();
        let mut l: Vec<Anbahnung> = self.anbahnung.iter().filter(|a| a.fertig > abs && self.tn_zeigen(a.p, a.von as i32, a.nach as i32, welt)).cloned().collect();
        l.sort_by(|a, b| self.world.players[b.p].value.total_cmp(&self.world.players[a.p].value));
        l
    }
    /// Moves of the last 30 days (returns from a loan left out), the newest or the most expensive first.
    pub fn tn_wechsel(&self, welt: bool, nach_summe: bool, leihen: bool) -> Vec<Wechsel> {
        let ab = self.abs().saturating_sub(30);
        let mut l: Vec<Wechsel> = self.world.wechsel.iter().rev().filter(|w| w.abs >= ab && w.art != 2 && (leihen || w.art != 1) && self.tn_zeigen(w.p, w.von, w.nach, welt)).cloned().collect();
        // the list is noted in order of time; equal fees keep it
        if nach_summe { l.sort_by(|a, b| b.fee.total_cmp(&a.fee)); } else { l.sort_by_key(|w| std::cmp::Reverse(w.abs)); }
        l.truncate(100); // roh
        l
    }
}

const ZEILE: f32 = 56.0;

/// A column: title, then one row per player (face, name, a line below, a sum at the right); returns the row clicked.
fn spalte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect, titel: &str, leer: &str, zeilen: &[(usize, String, String)]) -> Option<usize> {
    ui.card_titled(r, titel, Theme::akzent());
    if zeilen.is_empty() { ui.paragraph(leer, r.x + 14.0, r.y + 60.0, 15.0, r.w - 28.0, Theme::text2()); return None; }
    let innen = Rect::new(r.x, r.y + 44.0, r.w, r.h - 48.0);
    let s = bereich(ui, v, innen);
    let mut klick = None;
    for (k, (p, unten, rechts)) in zeilen.iter().enumerate() {
        let z = Rect::new(innen.x, innen.y + k as f32 * ZEILE - s, innen.w - 14.0, ZEILE);
        if z.y + z.h < innen.y || z.y > innen.y + innen.h { continue; }
        let pl = &c.world.players[*p];
        zeilen_grund(ui, z, &pl.pos, false);
        ui.player_photo(z.x + 28.0, z.y + 28.0, 19.0, pl.id, &pl.name);
        let breit = z.w - 62.0 - ui.measure(rechts, 15.0) - 20.0;
        ui.text_passend(&pl.name, z.x + 56.0, z.y + 24.0, 16.0, breit, 1, Theme::text());
        ui.text_passend(unten, z.x + 56.0, z.y + 44.0, 13.0, z.w - 68.0, 1, Theme::text2());
        ui.text_right(rechts, z.x + z.w - 8.0, z.y + 24.0, 15.0, Theme::text());
        if ui.hit(z) { klick = Some(k); }
    }
    bereich_ende(innen, s, innen.y + zeilen.len() as f32 * ZEILE - s);
    klick
}

thread_local! {
    /// Latest transfers: by fee instead of by date, without loans.
    static LETZTE: std::cell::Cell<(bool, bool)> = const { std::cell::Cell::new((false, false)) };
}

/// The latest transfers: face, name, date and fee, at the right from which club to which; returns the player clicked.
fn wechsel_spalte(ui: &mut Ui, v: &mut View, c: &Career, r: Rect, welt: bool) -> Option<usize> {
    use crate::inhalt::t;
    ui.card_titled(r, t("ui.tn.wechsel"), Theme::akzent());
    let (mut nach_summe, mut ohne_leihen) = LETZTE.with(|x| x.get());
    let halb = (r.w - 36.0) / 2.0;
    if let Some(i) = ui.segment(Rect::new(r.x + 14.0, r.y + 46.0, halb, 26.0), &[t("ui.tn.datum"), t("ui.tn.abloese")], nach_summe as usize) { nach_summe = i == 1; }
    if let Some(i) = ui.segment(Rect::new(r.x + 22.0 + halb, r.y + 46.0, halb, 26.0), &[t("ui.tn.mit_leihen"), t("ui.tn.ohne_leihen")], ohne_leihen as usize) { ohne_leihen = i == 1; }
    LETZTE.with(|x| x.set((nach_summe, ohne_leihen)));
    let l = c.tn_wechsel(welt, nach_summe, !ohne_leihen);
    if l.is_empty() { ui.paragraph(t("ui.tn.keine_wechsel"), r.x + 14.0, r.y + 96.0, 15.0, r.w - 28.0, Theme::text2()); return None; }
    let innen = Rect::new(r.x, r.y + 80.0, r.w, r.h - 84.0);
    let s = bereich(ui, v, innen);
    let mut klick = None;
    for (k, w) in l.iter().enumerate() {
        let z = Rect::new(innen.x, innen.y + k as f32 * ZEILE - s, innen.w - 14.0, ZEILE);
        if z.y + z.h < innen.y || z.y > innen.y + innen.h { continue; }
        let pl = &c.world.players[w.p];
        zeilen_grund(ui, z, &pl.pos, false);
        ui.player_photo(z.x + 28.0, z.y + 28.0, 19.0, pl.id, &pl.name);
        let breit = z.w - 56.0 - 124.0;
        ui.text_passend(&pl.name, z.x + 56.0, z.y + 24.0, 16.0, breit, 1, Theme::text());
        let summe = match w.art { 1 => t("ui.tn.leihe").to_string(), 3 => String::new(), _ if w.fee <= 0.0 => String::new(), _ => money(w.fee) };
        let tag = crate::date::long(w.abs / crate::date::SEASON_DAYS, w.abs % crate::date::SEASON_DAYS);
        ui.text_passend(&if summe.is_empty() { tag } else { format!("{summe} · {tag}") }, z.x + 56.0, z.y + 44.0, 13.0, breit, 1, Theme::text2());
        // from club → to club; without a club an empty ring
        let (mx, my) = (z.x + z.w - 62.0, z.y + ZEILE / 2.0);
        for (id, x) in [(w.von, mx - 36.0), (w.nach, mx + 36.0)] {
            let klub = usize::try_from(id).ok().and_then(|i| c.world.clubs.get(i));
            match klub { Some(k) => seite_wappen(ui, x, my, 17.0, k, Theme::flaeche()), None => crate::ui::draw_circle_lines(x, my, 12.0, 1.5, Theme::gedaempft()) }
            if ui.info(Rect::new(x - 17.0, my - 17.0, 34.0, 34.0)) { *ui.tooltip.borrow_mut() = Some(klub.map_or_else(|| t("gl.chip.vertragslos").to_string(), |k| k.name.clone())); }
        }
        let pfeil = if w.art == 1 { Theme::gedaempft() } else { Theme::akzent() };
        draw_line(mx - 11.0, my, mx + 10.0, my, 2.5, pfeil);
        draw_triangle(vec2(mx + 13.0, my), vec2(mx + 5.0, my - 6.0), vec2(mx + 5.0, my + 6.0), pfeil);
        if ui.hit(z) { klick = Some(w.p); }
    }
    bereich_ende(innen, s, innen.y + l.len() as f32 * ZEILE - s);
    klick
}

pub(super) fn transfer_uebersicht(ui: &mut Ui, v: &mut View, c: &mut Career) {
    use crate::inhalt::t;
    tabs(ui, v, &[t("ui.tn.liga"), t("ui.tn.welt")]);
    let welt = v.tab == 1;
    let y = seite_oben();
    let w = (cbreite() - 24.0) / 3.0;
    let r = |k: f32| Rect::new(x0() + 4.0 + k * (w + 12.0), y, w, hoehe() - y - 16.0);
    let verein = |x: i32| usize::try_from(x).ok().and_then(|x| c.world.clubs.get(x)).map(|x| x.name.clone()).unwrap_or_else(|| t("gl.chip.vertragslos").to_string());

    let offen: Vec<usize> = (0..c.negs.len()).filter(|&i| c.negs[i].stage < 2 && c.negs[i].state != NegState::Rejected).collect();
    let gespraeche: Vec<(usize, String, String)> = offen.iter().map(|&i| {
        let n = &c.negs[i];
        let stand = if n.am_zug() { t("ui.pages.du_bist_dran") } else if n.state == NegState::Accepted { t("gs.status.einig") } else { t("ui.pages.wartet_auf_antwort") };
        let worum = if n.renew { t("r.be.mock.system.art.vertrag") } else if n.stage == 0 { t("ui.pages.gespraech_mit_dem_verein") } else { t("tf.phase.spieler") };
        (n.pid, format!("{worum} · {stand}"), if n.fee > 0.0 && n.stage == 0 { money(n.fee) } else { String::new() })
    }).collect();
    let geruechte: Vec<(usize, String, String)> = c.tn_geruechte(welt).iter().map(|a| (a.p, format!("{} → {}", verein(a.von as i32), verein(a.nach as i32)), money(a.preis))).collect();
    let a = spalte(ui, v, c, r(0.0), t("ui.tn.gespraeche"), t("ui.tn.keine_gespraeche"), &gespraeche);
    let b = spalte(ui, v, c, r(1.0), t("ui.tn.geruechte"), t("ui.tn.keine_geruechte"), &geruechte);
    let d = wechsel_spalte(ui, v, c, r(2.0), welt);
    if let Some(k) = a { v.modal = Modal::Neg(offen[k]); }
    if let Some(p) = b.map(|k| geruechte[k].0).or(d) { v.sel_player = Some(p); v.go(Page::Spielerprofil); }
}

#[cfg(test)]
mod tests {
    use crate::game::*;
    use crate::world::Wechsel;
    #[test]
    fn geruechte_und_wechsel_nach_liga() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let liga = c.league();
        let fremd = (0..c.world.clubs.len()).find(|&i| c.world.clubs[i].league != liga && !c.world.clubs[i].squad.is_empty()).unwrap();
        let eigen = (0..c.world.clubs.len()).find(|&i| c.world.clubs[i].league == liga && i != c.own).unwrap();
        let p = c.world.clubs[fremd].squad[0];
        c.world.players[p].value = 1e5;
        c.world.clubs[fremd].level = 50.0;
        let fertig = c.abs() + 3;
        c.anbahnung = vec![Anbahnung { p, von: fremd, nach: eigen, preis: 1e6, grund: String::new(), fertig, stufe: 0, ab: 0 }];
        assert_eq!(c.tn_geruechte(false).len(), 1, "into our league");
        c.anbahnung[0].nach = fremd;
        assert_eq!(c.tn_geruechte(false).len(), 0);
        assert_eq!(c.tn_geruechte(true).len(), 0, "a small move nowhere");
        c.world.players[p].value = 1e8;
        assert_eq!(c.tn_geruechte(true).len(), 1, "a strong player");
    }
    #[test]
    fn letzte_wechsel_30_tage_sortiert() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let (abs, own) = (c.abs(), c.own as i32);
        let w = |p, tage: u32, fee, art| Wechsel { p, von: -1, nach: own, abs: abs - tage, fee, art, grund: 0 };
        c.world.wechsel = vec![w(0, 31, 9e6, 0), w(1, 20, 5e6, 0), w(2, 10, 1e6, 0), w(3, 5, 0.0, 1), w(4, 1, 0.0, 2)];
        let p = |l: Vec<Wechsel>| l.iter().map(|x| x.p).collect::<Vec<_>>();
        assert_eq!(p(c.tn_wechsel(false, false, true)), vec![3, 2, 1]);
        assert_eq!(p(c.tn_wechsel(false, true, true)), vec![1, 2, 3]);
        assert_eq!(p(c.tn_wechsel(false, false, false)), vec![2, 1]);
    }
}
