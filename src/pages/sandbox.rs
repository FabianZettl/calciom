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

/// A click from `knopf`: pick or unpick, or start today's match in FL27 (Fl27Start with the match as sandbox_aktiv).
pub(super) fn klick(v: &mut View, c: &mut Career, wo: Wo, f: Fixture) {
    if f.day != c.world.day { c.sandbox_umschalten(wo, &f); return; }
    let Some(i) = c.sandbox_index(wo, f.day, f.h, f.a) else { return };
    if !c.sandbox_gewaehlt(wo, &f) { c.sandbox_umschalten(wo, &f); }
    c.sandbox_aktiv = Some((wo, i));
    let mut st = crate::game::Fl27Start { c: &mut *c, assets: crate::game::fl27_assets(), log: vec![] };
    match crate::fl27::match_starten(&mut st) {
        Ok(()) => {
            if let Some(w) = c.stadion_warnung() { v.toast(&w, false); }
            v.sandbox_leser = Some(crate::fl27::beobachten(c.fl27_team_fn(), c.fl27_offen, c.feature("live_mitlesen")));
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
                crate::fl27::Meldung::Ansicht(_) => {}
                crate::fl27::Meldung::Fertig(d) => fertig = Some(d),
                crate::fl27::Meldung::Abgebrochen(_) => { v.sandbox_leser = None; c.sandbox_aktiv = None; v.toast(crate::inhalt::t("ui.sandbox.abgebrochen"), false); return; }
            }
        }
    }
    let Some(d) = fertig else { return };
    v.sandbox_leser = None;
    v.sandbox_live = None;
    if let Some(e) = c.vorgaben_nach_spiel() { v.toast(&e, false); }
    let ko = matches!(c.sandbox_aktiv, Some((Wo::Pokal(ci), i)) if c.world.ko_offen(ci, i, d.hg as u8, d.ag as u8));
    if ko { v.sandbox_ko = Some(d); } else { uebernehmen(v, c, &d, None); }
}
fn uebernehmen(v: &mut View, c: &mut Career, d: &crate::fl27::SpielDoc, vorgabe: Option<(bool, bool)>) {
    match c.sandbox_uebernehmen(d, vorgabe) { Ok(t) => v.toast(&t, true), Err(e) => { c.sandbox_aktiv = None; v.toast(&e, false); } }
}

/// The bar at the foot of the fixtures page while a sandbox match runs: teams, status, live score, confirm or stop;
/// a level knock-out match asks who went through, as with our own.
pub(super) fn leiste(ui: &mut Ui, v: &mut View, c: &mut Career) {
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
        let opts = [(crate::tf!("ui.pages.in_der_verlaengerung", hn), Some((true, false))), (crate::tf!("ui.pages.im_elfmeterschiessen", hn), Some((true, true))),
            (crate::tf!("ui.pages.in_der_verlaengerung", an), Some((false, false))), (crate::tf!("ui.pages.im_elfmeterschiessen", an), Some((false, true))), (crate::inhalt::t("ui.pages.weiss_ich_nicht_pes_m").to_string(), None)];
        let bw = (bar.w - 28.0 - 4.0 * 8.0) / 5.0;
        for (k, (label, val)) in opts.iter().enumerate() {
            let r = Rect::new(bar.x + 14.0 + k as f32 * (bw + 8.0), bar.y + 60.0, bw, 38.0);
            let label = ui.fit(label, 14.0, r.w - 12.0);
            if ui.button(r, &label, k < 4) { uebernehmen(v, c, &d, *val); return; }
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
