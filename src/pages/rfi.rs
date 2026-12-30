use super::*;
use crate::rfi::{self, Art, Auftrag, Eingebaut, Fund, Lage, Modul, Wert};

/// The parts opened under "Advanced" (<module>/<part>).
static OFFEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(vec![]);
/// The slider being dragged (<module>/<part>/<value>) and where it stands: written when the mouse lets go.
static ZIEHT: std::sync::Mutex<Option<(String, i32)>> = std::sync::Mutex::new(None);
const ZEILE: f32 = 50.0;

fn t(k: &str) -> &'static str { crate::inhalt::t(k) }
/// A text of the description file in the person's language. ui.en.json holds the English it was translated from: once the
/// module says something else, its own English is shown.
fn uebersetzt(key: &str, original: &str) -> String {
    if crate::inhalt::t_in(crate::inhalt::Sprache::En, key) == original { t(key).to_string() } else { original.to_string() }
}
/// A value's name or explanation.
fn wort(m: &Modul, w: &Wert, text: bool) -> String {
    let key = format!("ui.rfi.wert.{}/{}/{}", m.id, w.teil, w.key); // roh
    if text { uebersetzt(&format!("{key}.text"), &w.text) } else { uebersetzt(&key, &w.name) }
}
/// A part is called like its main switch, one without it like its only value.
fn teil_name(m: &Modul, teil: &str) -> String { m.werte.iter().filter(|w| w.teil == teil).max_by_key(|w| w.key == "enabled").map_or(String::new(), |w| wort(m, w, false)) } // roh
/// A value as the page shows it: On/Off, a choice's name, the number.
fn anzeige(w: &Wert, v: &str) -> String {
    match &w.art {
        Art::Schalter => t(if v == "0" { "ui.features.aus" } else { "ui.features.an" }).to_string(),
        Art::Auswahl(a) => {
            let name = a.iter().find(|x| x.0 == v).map_or(v, |x| &x.1);
            uebersetzt(&format!("ui.rfi.wahl.{}", name.to_lowercase()), name) // roh
        }
        _ => v.to_string(),
    }
}
/// Settings › Gameplay: our modules for FL27 (rfi.rs) with their few main values, everything else under "Advanced".
pub(super) fn gameplay(ui: &mut Ui, v: &mut View, r: Rect) {
    ui.card_titled(r, t("ui.einst.reiter.rfi"), Theme::akzent());
    if !rfi::zustand(|z| z.begonnen) { rfi::starten(Auftrag::Laden); }
    let (arbeitet, lage, angebot, fehler, meldung) = rfi::zustand(|z| (z.arbeitet, z.lage.clone(), z.angebot.clone(), z.fehler.clone(), z.meldung.take()));
    if let Some((m, gut)) = meldung { v.toast(&m, gut); }
    let ra = innen(r);
    let s = bereich(ui, v, ra);
    let (x, b) = (r.x + 16.0, r.w - 32.0);
    let oben = ra.y - s;
    if ui.button(Rect::new(x + b - 200.0, oben + 10.0, 200.0, 32.0), t("ui.rfi.pruefen"), false) { rfi::starten(Auftrag::Laden); }
    if lage.as_ref().is_some_and(|l| l.zurueck) && ui.button(Rect::new(x + b - 200.0, oben + 48.0, 200.0, 32.0), t("ui.rfi.knopf.zurueck"), false) { rfi::starten(Auftrag::Zurueck); }
    let mut y = ui.paragraph(t("ui.rfi.einleitung"), x, oben + 28.0, 13.0, b - 230.0, Theme::text2()).max(oben + 92.0);
    if arbeitet { ui.text(t(if angebot.is_some() { "ui.rfi.arbeitet" } else { "ui.rfi.laedt" }), x, y + 12.0, 14.0, Theme::akzent()); y += 26.0; }
    if let Some(e) = &fehler { y = ui.paragraph(e, x, y + 12.0, 13.0, b, Theme::achtung()) + 4.0; }
    if v.fl27_laeuft { y = ui.paragraph(t("ui.rfi.fehler.offen"), x, y + 12.0, 13.0, b, Theme::achtung()) + 4.0; }
    if let Some(l) = lage.as_deref() {
        if !l.ordner { y = ui.paragraph(t("ui.rfi.kein_ordner"), x, y + 12.0, 14.0, b, Theme::achtung()); }
        else {
            y = hinweise(ui, l, x, y, b);
            let neueste: &[Modul] = angebot.as_deref().map_or(&[], |a| &a.module);
            for e in &l.da { y = modul(ui, v, &e.modul, Some(e), neueste.iter().find(|n| n.id == e.modul.id), l, x, y, b); }
            for n in neueste.iter().filter(|n| !l.da.iter().any(|e| e.modul.id == n.id)) { y = modul(ui, v, n, None, Some(n), l, x, y, b); }
        }
    }
    bereich_ende(ra, s, y);
}
/// What does not go together in sider.ini, and the defaults an update changed.
fn hinweise(ui: &mut Ui, l: &Lage, x: f32, y: f32, b: f32) -> f32 {
    let mut y = y;
    if !l.funde.is_empty() {
        ui.text_semi(t("ui.rfi.fund.titel"), x, y + 20.0, 17.0, Theme::text());
        y += 32.0;
        for f in &l.funde {
            let satz = match f {
                Fund::Alt(n) => crate::tf!("ui.rfi.fund.alt", n),
                Fund::Doppelt(n) => crate::tf!("ui.rfi.fund.doppelt", n),
                Fund::Speicher(n, m) => crate::tf!("ui.rfi.fund.speicher", n, m),
                Fund::Dateien(n, m, k) => crate::tf!("ui.rfi.fund.dateien", n, m, k),
            };
            y = ui.paragraph(&satz, x, y + 12.0, 13.0, b, Theme::achtung());
        }
        let alte: Vec<String> = l.funde.iter().filter_map(|f| match f { Fund::Alt(n) => Some(n.clone()), _ => None }).collect();
        if !alte.is_empty() {
            if ui.button(Rect::new(x, y + 2.0, 280.0, 34.0), t("ui.rfi.fund.knopf"), false) { rfi::starten(Auftrag::AlteAus(alte)); }
            y += 42.0;
        }
        y += 8.0;
    }
    if !l.neue_vorgaben.is_empty() {
        ui.text_semi(t("ui.rfi.vorgaben.titel"), x, y + 20.0, 17.0, Theme::text());
        y = ui.paragraph(t("ui.rfi.vorgaben.text"), x, y + 42.0, 13.0, b, Theme::text2());
        for n in &l.neue_vorgaben {
            let Some((m, w)) = l.da.iter().find(|e| e.modul.id == n.id).and_then(|e| Some((&e.modul, e.modul.werte.iter().find(|w| w.teil == n.teil && w.key == n.key)?))) else { continue };
            ui.text_passend(&format!("{} › {}:  {} → {}", teil_name(m, &n.teil), wort(m, w, false), anzeige(w, &n.alt), anzeige(w, &n.neu)), x + 12.0, y + 10.0, 14.0, b - 12.0, 1, Theme::text()); // roh
            y += 22.0;
        }
        if ui.button(Rect::new(x, y + 4.0, 280.0, 34.0), t("ui.rfi.vorgaben.ja"), true) { rfi::starten(Auftrag::Vorgaben(true)); }
        if ui.button(Rect::new(x + 292.0, y + 4.0, 280.0, 34.0), t("ui.rfi.vorgaben.nein"), false) { rfi::starten(Auftrag::Vorgaben(false)); }
        y += 54.0;
    }
    y
}
/// One module: its state and buttons, and when it is installed its values. Returns the y below it.
#[allow(clippy::too_many_arguments)]
fn modul(ui: &mut Ui, v: &mut View, m: &Modul, da: Option<&Eingebaut>, neu: Option<&Modul>, l: &Lage, x: f32, y: f32, b: f32) -> f32 {
    let k = Rect::new(x, y, b, 74.0);
    rrect(k.x, k.y, k.w, k.h, 8.0, Theme::erhoehung());
    let titel = format!("{} {}", m.name, m.version);
    ui.text_semi(&titel, x + 16.0, y + 27.0, 18.0, Theme::text());
    let update = neu.filter(|n| da.is_some_and(|e| crate::update::neuer(&n.version, &e.modul.version)));
    let (stand, farbe) = match da {
        None => (t("ui.rfi.stand.fehlt").to_string(), Theme::text2()),
        Some(e) if e.gesperrt() => (t("ui.rfi.stand.gesperrt").to_string(), Theme::problem()),
        Some(e) if !e.aktiv => (t("ui.rfi.stand.aus").to_string(), Theme::achtung()),
        Some(_) => update.map_or((t("ui.pakete.installiert").to_string(), Theme::gut()), |n| (crate::tf!("ui.rfi.stand.update", n.version), Theme::achtung())),
    };
    let sx = x + 30.0 + ui.measure_semi(&titel, 18.0);
    ui.text_passend(&stand, sx, y + 27.0, 14.0, (x + b - 340.0 - sx).max(60.0), 1, farbe);
    ui.text_passend(&uebersetzt(&format!("ui.rfi.wert.{}", m.id), &m.text), x + 16.0, y + 48.0, 13.0, b - 356.0, 2, Theme::text2());
    // the offer is needed for all but removing
    // never an older version over a newer one put there by hand
    let aelter = neu.is_none_or(|n| crate::update::neuer(&m.version, &n.version));
    let knopf = match da { _ if aelter => None, None => Some("ui.rfi.knopf.ein"), Some(_) if update.is_some() => Some("ui.pakete.aktualisieren"), Some(e) if e.zu_richten(&l.funde) => Some("ui.pakete.reparieren"), _ => None };
    if let Some(n) = knopf { if ui.button(Rect::new(x + b - 316.0, y + 19.0, 150.0, 36.0), t(n), true) { rfi::starten(Auftrag::Einbauen(m.id.clone())); } }
    let mut y = y + 82.0;
    let Some(e) = da else { return y };
    if ui.button(Rect::new(x + b - 156.0, k.y + 19.0, 140.0, 36.0), t("ui.pakete.entfernen"), false) { rfi::starten(Auftrag::Entfernen(m.id.clone())); }
    for (i, w) in m.werte.iter().enumerate().filter(|(_, w)| m.vorn(w)) {
        // the level says whose it is; the main switch carries the part's name already
        let name = if w.key == "level" { format!("{}: {}", teil_name(m, &w.teil), wort(m, w, false)) } else { wort(m, w, false) }; // roh
        wert_zeile(ui, v, e, i, &name, x + 24.0, y, b - 24.0);
        y += ZEILE;
    }
    let mut teile: Vec<&str> = vec![];
    for w in m.werte.iter().filter(|w| !m.vorn(w)) { if !teile.contains(&w.teil.as_str()) { teile.push(&w.teil); } }
    for teil in teile {
        let id = format!("{}/{teil}", m.id); // roh
        let offen = OFFEN.lock().unwrap().contains(&id);
        let kopf = Rect::new(x + 24.0, y, b - 24.0, 40.0);
        let ab = rfi::abweichungen(e, teil);
        if !ab.is_empty() && ui.button(Rect::new(kopf.x + kopf.w - 224.0, y + 4.0, 216.0, 32.0), t("ui.rfi.standard"), false) { if let Err(f) = rfi::setzen(m, &ab) { v.toast(&f, false); } }
        rrect(kopf.x, kopf.y, kopf.w - 232.0, kopf.h, 8.0, if ui.hover(kopf) { Theme::erhoehung() } else { Theme::knopf() });
        let (ax, ay) = (kopf.x + 18.0, kopf.y + 20.0);
        if offen { draw_triangle(vec2(ax - 6.0, ay - 3.0), vec2(ax + 6.0, ay - 3.0), vec2(ax, ay + 4.0), Theme::text2()); }
        else { draw_triangle(vec2(ax - 3.0, ay - 6.0), vec2(ax - 3.0, ay + 6.0), vec2(ax + 4.0, ay), Theme::text2()); }
        ui.text_semi(&format!("{}: {}", t("ui.rfi.erweitert"), teil_name(m, teil)), kopf.x + 36.0, y + 26.0, 16.0, Theme::text());
        if ui.hit(Rect::new(kopf.x, kopf.y, kopf.w - 232.0, kopf.h)) { let mut o = OFFEN.lock().unwrap(); if offen { o.retain(|x| *x != id); } else { o.push(id); } }
        y += 48.0;
        if !offen { continue; }
        for (i, w) in m.werte.iter().enumerate().filter(|(_, w)| w.teil == teil && !m.vorn(w) && w.art != Art::Taste) {
            wert_zeile(ui, v, e, i, &wort(m, w, false), x + 48.0, y, b - 48.0);
            y += ZEILE;
        }
        // the buttons are only shown: their menu comes later
        let tasten: Vec<(usize, &Wert)> = m.werte.iter().enumerate().filter(|(_, w)| w.teil == teil && w.art == Art::Taste).collect();
        if !tasten.is_empty() {
            y = ui.paragraph(&crate::tf!("ui.rfi.tasten", m.ini().unwrap_or("")), x + 48.0, y + 14.0, 13.0, b - 48.0, Theme::text2()) + 6.0;
            for (i, w) in tasten {
                ui.text_semi(e.stand(i), x + 48.0, y + 10.0, 14.0, Theme::text());
                ui.text_passend(&wort(m, w, false), x + 190.0, y + 10.0, 14.0, b - 190.0, 1, Theme::text2());
                y += 24.0;
            }
            y += 8.0;
        }
    }
    y + 14.0
}
/// One value: its control on the left, name and explanation beside it.
#[allow(clippy::too_many_arguments)]
fn wert_zeile(ui: &mut Ui, v: &mut View, e: &Eingebaut, i: usize, name: &str, x: f32, y: f32, b: f32) {
    let (m, w) = (&e.modul, &e.modul.werte[i]);
    let feld = Rect::new(x, y, 290.0, 34.0);
    let jetzt = e.stand(i);
    let mut neu: Option<Option<String>> = None;
    if w.wahlfrei && e.werte[i].is_none() {
        // the level decides until the person wants an own value, which starts at the default
        if let Some(1) = ui.segment(feld, &[t("ui.rfi.stufe"), t("ui.rfi.eigener")], 0) { neu = Some(Some(w.vorgabe.clone())); }
    } else {
        match &w.art {
            Art::Schalter => { if let Some(k) = ui.segment(feld, &[t("ui.features.an"), t("ui.features.aus")], if jetzt.parse::<f64>() == Ok(0.0) { 1 } else { 0 }) { neu = Some(Some(if k == 0 { "1" } else { "0" }.to_string())); } } // roh
            Art::Auswahl(a) => {
                let namen: Vec<String> = a.iter().map(|x| anzeige(w, &x.0)).collect();
                let namen: Vec<&str> = namen.iter().map(|n| n.as_str()).collect();
                // a value the module does not know marks no cell
                if let Some(k) = ui.segment(feld, &namen, a.iter().position(|x| x.0 == jetzt).unwrap_or(a.len())) { neu = Some(Some(a[k].0.clone())); }
            }
            Art::Regler { min, max, schritt } => {
                let id = format!("{}/{}/{}", m.id, w.teil, w.key); // roh
                let stellen = if *schritt >= 1.0 { 0 } else if *schritt >= 0.1 { 1 } else { 2 };
                let n = ((max - min) / schritt).round() as i32;
                let steht = jetzt.parse::<f64>().map_or(0, |z| ((z - min) / schritt).round() as i32).clamp(0, n);
                let mut zieht = ZIEHT.lock().unwrap();
                let an = zieht.as_ref().filter(|z| z.0 == id).map(|z| z.1);
                let text = |k: i32| format!("{:.stellen$}", min + k as f64 * schritt);
                let (bahn, rest) = if w.wahlfrei { (120.0, 104.0) } else { (224.0, 0.0) };
                if let Some(k) = ui.slider(Rect::new(x + 8.0, y + 4.0, bahn, 26.0), an.unwrap_or(steht), 0, n) { if an.is_some() || zieht.is_none() { *zieht = Some((id.clone(), k)); } }
                // the file's own number until it is moved, also one between two steps
                ui.text_semi(&an.map_or_else(|| jetzt.to_string(), text), x + bahn + 20.0, y + 23.0, 15.0, Theme::text());
                if rest > 0.0 && ui.button(Rect::new(feld.x + feld.w - rest, y + 1.0, rest, 32.0), t("ui.rfi.stufe"), false) { neu = Some(None); }
                if !is_mouse_button_down(MouseButton::Left) { if let Some((_, k)) = zieht.take_if(|z| z.0 == id) { if k != steht { neu = Some(Some(text(k))); } } }
            }
            Art::Taste => {}
        }
    }
    if let Some(n) = neu { if let Err(f) = rfi::setzen(m, &[(w, n)]) { v.toast(&f, false); } }
    let (tx, tb) = (x + 306.0, b - 306.0);
    ui.text_semi(&ui.fit(name, 16.0, tb), tx, y + 14.0, 16.0, Theme::text());
    let (text, farbe) = if e.werte[i].as_ref().is_some_and(|d| rfi::fremder_wert(w, d)) { (crate::tf!("ui.rfi.fremd", jetzt), Theme::achtung()) }
        else if w.bestaetigt { (wort(m, w, true), Theme::text2()) } else { (format!("{} ({})", wort(m, w, true), t("ui.rfi.unbestaetigt")), Theme::text2()) };
    ui.text_passend(&text, tx, y + 32.0, 12.0, tb, 1, farbe);
}

#[cfg(test)]
mod tests {
    /// A module text that changed since it was translated, or has no translation, shows the module's own English.
    #[test]
    fn geaenderter_text_bleibt_englisch() {
        let key = "ui.rfi.wert.calciom-movement-control/Dribbling/pace";
        let en = crate::inhalt::t_in(crate::inhalt::Sprache::En, key);
        assert_eq!(en, "Real pace");
        assert_eq!(super::uebersetzt(key, en), crate::inhalt::t(key));
        assert_eq!(super::uebersetzt(key, "Real pace 2"), "Real pace 2");
        assert_eq!(super::uebersetzt("ui.rfi.wert.new", "New one"), "New one");
    }
}
