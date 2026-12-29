use super::*;

/// Start ending FL27 in its own thread (SIGTERM waits up to 10 s; the interface keeps running).
pub fn fl27_beenden_starten(v: &mut View) {
    if v.fl27_ende.is_some() { return; }
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || { let _ = tx.send(crate::fl27::fl27_beenden()); });
    v.fl27_ende = Some(rx);
    v.fl27_ende_wunsch = false;
    v.toast(crate::inhalt::t("ui.pages.fl27_wird_beendet"), true);
}
/// "FL27 beenden": with the reader running the result is saved first (match day page), else at once.
pub fn fl27_beenden_klick(v: &mut View) {
    if v.fl27.is_some() { v.fl27_ende_wunsch = true; if v.page != Page::Spieltag { v.go(Page::Spieltag); } } else { fl27_beenden_starten(v); }
}
/// Every frame: is FL27 running, live writing of the pesdb, the ending's answer, the automatic end.
pub fn fl27_und_db(v: &mut View, c: &mut Career) {
    super::sandbox::lesen(v, c);
    // the start in the background (Windows): a hint, or FL27 did not come and the start button is back
    if let Some(m) = crate::fl27::start_meldung() {
        v.toast(m.as_ref().unwrap_or_else(|e| e), m.is_ok());
        match m {
            Ok(s) if v.fl27.as_ref().is_some_and(|b| b.live) => v.fl27_status = s,
            Ok(s) if v.sandbox_leser.as_ref().is_some_and(|b| b.live) => v.sandbox_status = s,
            Ok(_) => {}
            Err(e) => {
                v.fl27 = None;
                if v.sandbox_leser.take().is_some() { v.sandbox_live = None; c.sandbox_aktiv = None; }
                v.fl27_log.push(e);
            }
        }
    }
    let t = get_time() as f32;
    if t - v.fl27_pruef_t > 2.0 {
        v.fl27_pruef_t = t;
        v.fl27_laeuft = crate::fl27::laeuft_gemerkt();
        if v.fl27_laeuft { v.fl27_gesehen = true; }
        // FL27 is gone after a match (ended, closed or crashed), or CalcioM starts and old presets are still there: undo them.
        // Between writing the presets and FL27 appearing nothing happens (it hasn't been seen yet).
        else if (v.fl27_gesehen || !v.fl27_erster_blick) && v.fl27_ende.is_none() && v.fl27.is_none() && v.sandbox_leser.is_none() {
            v.fl27_gesehen = false;
            if let Some(s) = c.vorgaben_aufraeumen() { v.toast(&s, true); }
        }
        v.fl27_erster_blick = true;
    }
    // nothing is written into the game folder while FL27 is being ended
    if v.fl27_ende.is_none() {
        let jetzt = std::time::Instant::now();
        if t - v.db_blick_t > 1.0 {
            v.db_blick_t = t;
            c.db_beobachten(jetzt);
            if let Err(e) = c.spielplan_nachziehen(&crate::fl27::sider(), &mut v.ovr_abdruck) { crate::fl27::log(&e); }
        }
        // a write is due after RUHE of calm. Not while the person is still setting up the team (line-up, opponent,
        // squad): every pause there gave a freeze of its own (community 02.12.: "manual changes work, but laggy").
        // When it is due, it runs in the background (App::tag_starten) with the ring, never on the window's thread.
        let am_aufstellen = matches!(v.page, Page::Aufstellung | Page::Vorbereitung | Page::Kader);
        if !am_aufstellen && c.db_faellig(jetzt) { v.db_hintergrund = true; }
    }
    if v.fl27_ende_wunsch && v.fl27.is_none() { fl27_beenden_starten(v); }
    if let Some(Ok(r)) = v.fl27_ende.as_ref().map(|rx| rx.try_recv()) {
        v.fl27_ende = None;
        v.fl27_pruef_t = -10.0;
        match r {
            Ok(s) => { let e = v.fl27_uebernommen.take().map(|x| crate::tf!("ui.pages.uebernommen", x)).unwrap_or_else(|| crate::inhalt::t("ui.pages.kein_ergebnis_uebernommen_bitte_von").into()); v.toast(&format!("{s}{e}"), true); }
            Err(e) => v.toast(&e, false),
        }
    }
    if let Some(a) = v.fl27_auto_t { if t >= a && v.fl27.is_none() { v.fl27_auto_t = None; if v.fl27_laeuft { fl27_beenden_starten(v); } } }
}
