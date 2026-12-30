//! Sandbox on the fixtures page (Fabian 3.12.): a button per open foreign match, the start in FL27 the same way as
//! our own match, and a bar with the reader's status; the result is booked in src/sandbox.rs.
use super::*;

/// The button in a fixture row: a later match is picked or unpicked, a match of today starts in FL27.
/// Returns true when clicked.
pub(super) fn knopf(ui: &mut Ui, v: &View, c: &Career, wo: Wo, f: &Fixture, r: Rect) -> bool {
    if !c.sandbox_moeglich(f) { return false; }
    let gewaehlt = c.sandbox_gewaehlt(wo, f);
    if f.day == c.world.day {
        if v.sandbox_leser.is_some() || v.fl27.is_some() { return false; }
        return if gewaehlt { ui.button_gold(r, crate::inhalt::t("ui.sandbox.jetzt")) } else { ui.button(r, crate::inhalt::t("ui.sandbox.jetzt"), false) };
    }
    ui.button(r, crate::inhalt::t(if gewaehlt { "ui.sandbox.gewaehlt" } else { "ui.sandbox.waehlen" }), gewaehlt)
}

/// A click from `knopf`: pick or unpick a later match; today's match opens the kick-off bar (`leiste`) first.
pub(super) fn klick(v: &mut View, c: &mut Career, wo: Wo, f: Fixture) {
    if f.day != c.world.day { c.sandbox_umschalten(wo, &f); return; }
    if !c.sandbox_gewaehlt(wo, &f) { c.sandbox_umschalten(wo, &f); }
    v.sandbox_wahl = Some((wo, f.day, f.h, f.a));
}
/// Starts the chosen match in FL27 (Fl27Start with the match as sandbox_aktiv), the same way as our own.
fn starten(v: &mut View, c: &mut Career) {
    let Some(t) = wahl(v, c) else { return };
    v.sandbox_wahl = None;
    c.sandbox_aktiv = Some(t);
    let mut st = crate::game::Fl27Start { c: &mut *c, assets: crate::game::fl27_assets(), log: vec![] };
    match crate::fl27::match_starten(&mut st) {
        Ok(()) => {
            if let Some(w) = c.stadion_warnung() { v.toast(&w, false); } else { v.toast(crate::inhalt::t("ui.sandbox.zuschauen"), true); }
            // no entry by hand here, so without live reading the module's score would lead nowhere
            let live = c.feature("live_mitlesen"); // roh
            v.sandbox_leser = Some(crate::fl27::beobachten(c.fl27_team_fn(), c.fl27_offen, live, c.match_ids().filter(|_| live)));
            v.sandbox_live = None;
            v.sandbox_status = crate::inhalt::t("ui.pages.warte_auf_fl27").into();
        }
        Err(e) => { c.sandbox_aktiv = None; v.toast(&e, false); }
    }
}

/// Every frame (fl27_und_db): the reader's messages; the end of the match books it, a break-off leaves it to the
/// simulation.
pub fn lesen(v: &mut View, c: &mut Career) {
    let mut fertig = None;
    if let Some(b) = &v.sandbox_leser {
        while let Ok(m) = b.rx.try_recv() {
            match m {
                crate::fl27::Meldung::Status(t) => v.sandbox_status = t,
                crate::fl27::Meldung::Live(h, a) => v.sandbox_live = Some((h, a)),
                crate::fl27::Meldung::Ansicht(..) | crate::fl27::Meldung::Wechsel(_) | crate::fl27::Meldung::Modul(..) => {}
                crate::fl27::Meldung::Fertig(d) => fertig = Some(d),
                crate::fl27::Meldung::Abgebrochen(d, true) => fertig = Some(d),
                crate::fl27::Meldung::Abgebrochen(..) => { v.sandbox_leser = None; c.sandbox_aktiv = None; v.toast(crate::inhalt::t("ui.sandbox.abgebrochen"), false); return; }
            }
        }
    }
    let Some(d) = fertig else { return };
    v.sandbox_leser = None;
    v.sandbox_live = None;
    if let Some(e) = c.vorgaben_nach_spiel() { v.toast(&e, false); }
    let ko = c.fl27_ko_offen(c.sandbox_aktiv, &d);
    if ko { v.sandbox_ko = Some(d); } else { uebernehmen(v, c, &d, None); }
}
fn uebernehmen(v: &mut View, c: &mut Career, d: &crate::fl27::SpielDoc, vorgabe: Option<(bool, bool)>) {
    match c.sandbox_uebernehmen(d, vorgabe) { Ok(t) => v.toast(&t, true), Err(e) => { c.sandbox_aktiv = None; v.toast(&e, false); } }
}

/// The picked match while it is still open today (the day may have gone on, or another career be loaded).
fn wahl(v: &View, c: &Career) -> Option<(Wo, usize)> {
    let (wo, tag, h, a) = v.sandbox_wahl?;
    if tag != c.world.day || c.sandbox_aktiv.is_some() { return None; }
    c.sandbox_index(wo, tag, h, a).map(|i| (wo, i))
}
/// Where the kick-off bar's choices sit (None while no match waits for its kick-off).
fn wahl_flaeche(v: &View, c: &Career) -> Option<Rect> {
    wahl(v, c).map(|_| Rect::new(x0() + 22.0, hoehe() - 66.0, cbreite() - 436.0, 40.0))
}
/// The kick-off choices of the bar, for the page's auswahl_vorher (one list of fields per page).
pub(super) fn felder(v: &View, c: &Career) -> Vec<Auswahl> { wahl_flaeche(v, c).map(|r| super::spieltag::anpfiff_felder(c, r)).unwrap_or_default() }
pub(super) fn feld_gewaehlt(c: &mut Career, f: usize, i: usize) { super::spieltag::anpfiff_setzen(c, f, i); }

/// The bar at the foot of the fixtures page: before the kick-off the match with its optional choices (Fabian 3.12.),
/// while it runs teams, status, live score, confirm or stop; a level knock-out match asks who went through.
pub(super) fn leiste(ui: &mut Ui, v: &mut View, c: &mut Career) {
    if let Some(t) = wahl(v, c) {
        let f = c.fixture(t);
        let bar = Rect::new(x0() + 8.0, hoehe() - 110.0 - 8.0, cbreite() - 8.0, 110.0);
        rrect(bar.x, bar.y, bar.w, bar.h, 10.0, Theme::ueberlagerung());
        let kopf = format!("{} · {} – {}", crate::inhalt::t("ui.features.sandbox"), c.world.clubs[f.h].name, c.world.clubs[f.a].name);
        ui.text_semi(&ui.fit(&kopf, 15.0, bar.w - 28.0), bar.x + 14.0, bar.y + 31.0, 15.0, Theme::text());
        if ui.button_gold(Rect::new(bar.x + bar.w - 370.0, bar.y + 52.0, 210.0, 40.0), crate::inhalt::t("ui.pages.match_in_fl27_starten")) { starten(v, c); return; }
        if ui.button(Rect::new(bar.x + bar.w - 150.0, bar.y + 52.0, 136.0, 40.0), crate::inhalt::t("ui.pakete.abbrechen"), false) { v.sandbox_wahl = None; }
        return;
    }
    let Some(t) = c.sandbox_aktiv else { return };
    let f = c.fixture(t);
    let (hn, an) = (c.world.clubs[f.h].name.clone(), c.world.clubs[f.a].name.clone());
    let hoch = if v.sandbox_ko.is_some() { 150.0 } else { 52.0 };
    let bar = Rect::new(x0() + 8.0, hoehe() - hoch - 8.0, cbreite() - 8.0, hoch);
    rrect(bar.x, bar.y, bar.w, bar.h, 10.0, Theme::ueberlagerung());
    let live = v.sandbox_live.map(|(h, a)| crate::tf!("ui.pages.stand", h, a)).unwrap_or_default();
    let kopf = format!("{} · {hn} – {an} · {}{live}", crate::inhalt::t("ui.features.sandbox"), v.sandbox_status);
    ui.text_semi(&ui.fit(&kopf, 15.0, bar.w - 420.0), bar.x + 14.0, bar.y + 31.0, 15.0, Theme::text());
    if let Some(d) = v.sandbox_ko.take() {
        let (titel, _, opts) = ko_frage(c, Some(t), &hn, &an);
        ui.text(&ui.fit(titel, 14.0, bar.w - 28.0), bar.x + 14.0, bar.y + 52.0, 14.0, Theme::text2());
        let bw = (bar.w - 28.0 - (opts.len() - 1) as f32 * 8.0) / opts.len() as f32;
        for (k, (label, val)) in opts.iter().enumerate() {
            let r = Rect::new(bar.x + 14.0 + k as f32 * (bw + 8.0), bar.y + 60.0, bw, 38.0);
            let label = ui.fit(label, 14.0, r.w - 12.0);
            if ui.button(r, &label, k + 1 < opts.len()) { uebernehmen(v, c, &d, *val); return; }
        }
        v.sandbox_ko = Some(d);
        return;
    }
    let holen = v.sandbox_leser.as_ref().is_some_and(|b| !b.live);
    if (v.sandbox_live.is_some() || holen) && ui.button_gold(Rect::new(bar.x + bar.w - 400.0, bar.y + 10.0, 220.0, 32.0), crate::inhalt::t(if holen { "ui.pages.ergebnis_holen" } else { "ui.pages.ergebnis_bestaetigen" })) {
        if let Some(b) = &v.sandbox_leser { b.jetzt_abschliessen(); }
    }
    if ui.button(Rect::new(bar.x + bar.w - 170.0, bar.y + 10.0, 156.0, 32.0), crate::inhalt::t("ui.pages.mitlesen_beenden"), false) {
        v.sandbox_leser = None;
        v.sandbox_live = None;
        c.sandbox_aktiv = None;
    }
}
