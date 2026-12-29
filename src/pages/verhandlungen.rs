use super::*;

// ================================================================ Verhandlungen
pub(super) fn verhandlungen(ui: &mut Ui, v: &mut View, c: &mut Career) {
    tabs(ui, v, &[crate::inhalt::t("chat.laufend"), crate::inhalt::t("chat.abschluss.titel")]);
    let list: Vec<usize> = (0..c.negs.len()).filter(|&i| (c.negs[i].stage < 2) == (v.tab == 0)).collect();
    let area = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card(area);
    if list.is_empty() { ui.title(if v.tab == 0 { crate::inhalt::t("ui.pages.keine_laufenden_verhandlungen") } else { crate::inhalt::t("transfer.nichts_abgeschlossen") }, area.x + 20.0, area.y + 46.0, 24.0, Theme::text2()); ui.text(crate::inhalt::t("ui.pages.im_transfermarkt_einen_spieler_waehlen"), area.x + 20.0, area.y + 76.0, 17.0, Theme::gedaempft()); }
    let s = bereich(ui, v, area);
    for (k, &i) in list.iter().enumerate() {
        let n = &c.negs[i];
        let pl = &c.world.players[n.pid];
        // who it is about with his face, where the talks stand, the last words
        let r = Rect::new(area.x, area.y + k as f32 * 84.0 - s, area.w - 14.0, 84.0);
        zeilen_grund(ui, r, &pl.pos, false);
        ui.player_photo(r.x + 46.0, r.y + 42.0, 32.0, pl.id, &pl.name);
        ui.title(&ui.fit(&pl.name, 24.0, 330.0), r.x + 94.0, r.y + 38.0, 24.0, Theme::text());
        ui.pos_tag(r.x + 94.0, r.y + 56.0, pos_de(&pl.pos));
        let stage = if n.renew { crate::inhalt::t("r.be.mock.system.art.vertrag") } else if n.stage == 0 { crate::inhalt::t("ui.pages.gespraech_mit_dem_verein") } else if n.stage == 1 { crate::inhalt::t("tf.phase.spieler") } else { crate::inhalt::t("chat.abschluss.titel") };
        ui.text_passend(stage, r.x + 142.0, r.y + 62.0, 16.0, 290.0, 1, Theme::text2());
        let (st, col) = match n.state { NegState::Counter if n.liegt_bis > 0 => (crate::inhalt::t("ui.pages.wartet_auf_antwort"), Theme::achtung()), NegState::Waiting => (crate::inhalt::t("ui.pages.wartet_auf_antwort"), Theme::achtung()), NegState::Counter => (crate::inhalt::t("ui.pages.du_bist_dran"), Theme::akzent()), NegState::Accepted => (crate::inhalt::t("gs.status.einig"), Theme::gut()), NegState::Rejected => (crate::inhalt::t("ui.neg.gescheitert"), Theme::problem()) };
        ui.text_semi(st, r.x + 460.0, r.y + 36.0, 18.0, lesbar(col, Theme::grund(), 3.0));
        ui.text_passend(&n.text, r.x + 460.0, r.y + 58.0, 15.0, r.w - 690.0, 2, Theme::text2());
        // the sum on the table
        if n.fee > 0.0 && n.stage == 0 { let t = money(n.fee); ui.title(&t, r.x + r.w - 20.0 - ui.measure_title(&t, 26.0), r.y + 50.0, 26.0, Theme::text()); }
        if ui.hit(r) { v.modal = Modal::Neg(i); }
    }
    bereich_ende(area, s, area.y + list.len() as f32 * 84.0 - s);
}

/// A slider of the offer (Fabian 29.11.: sliders and choice fields instead of rows of pills).
#[derive(Clone, Copy, PartialEq)]
pub enum Regler { Abloese, Gehalt, Laufzeit, Tor, Einsatz, Meilenstein, Titel, Klassenerhalt, Steigerung, Weiterverkauf, Bonus }
/// A choice field of the offer (opens a list).
#[derive(Clone, Copy, PartialEq)]
enum Wahlfeld { Ausstieg, Rueckkauf, Raten, Ton, Auftreten, Argument, Tausch, Richtung, Handel, Termin, Danach }
#[derive(Clone, Copy, PartialEq)]
enum Zelle { R(Regler), W(Wahlfeld), Leer }
/// One row of the offer: a section head (title, colour), one cell over the full width, two cells, or buttons.
#[derive(Clone, Copy, PartialEq)]
enum Zeile { Kopf(&'static str, u8), Voll(Zelle), Paar(Zelle, Zelle), Knoepfe(u8) }
const ZEILE_H: f32 = 52.0;

fn kl_stufe(k: &str, i: u8) -> f64 { crate::mensch::arr("klauseln", k).get(i as usize).and_then(|v| v.as_f64()).unwrap_or(0.0) }
fn kl_n(k: &str) -> i32 { crate::mensch::arr("klauseln", k).len() as i32 }
/// The colour of a section: 0 offer (club colour), 1 bonuses (gold), 2 at the table (accent).
fn farbe(k: u8) -> Color { match k { 1 => Theme::gold(), 2 => Theme::akzent(), _ => Theme::gut() } }

/// The rows of negotiation n.
fn zeilen(n: &Neg, live: bool) -> Vec<Zeile> {
    use {Regler as R, Wahlfeld as W, Zelle as Z};
    let mut z = vec![];
    // a loan: the fee with the club, then the talk with the player about his playing time
    if n.leihe.is_some() {
        if n.stage == 1 { return vec![Zeile::Kopf("ui.leihe.neg.abschnitt", 0), Zeile::Knoepfe(2)]; }
        return vec![Zeile::Kopf("ui.leihe.neg.gebuehr", 0), Zeile::Voll(Z::R(R::Abloese)), Zeile::Kopf("ui.vh.abschnitt.tisch", 2), Zeile::Paar(Z::W(W::Ton), Z::W(W::Auftreten)), Zeile::Knoepfe(0)];
    }
    if n.gegentausch() && n.stage == 0 {
        return vec![Zeile::Kopf("tf.gt.abschnitt", 0), Zeile::Kopf("ui.vh.abschnitt.abloese", 0), Zeile::Voll(Z::R(R::Abloese)), Zeile::Paar(Z::W(W::Richtung), Z::Leer), Zeile::Kopf("ui.vh.abschnitt.tisch", 2), Zeile::Paar(Z::W(W::Ton), Z::W(W::Auftreten)), Zeile::Knoepfe(0)];
    }
    // a renewal has no fee, after the signature either
    if (n.stage == 1 || n.renew) && !n.verkauf {
        z.extend([Zeile::Kopf("ui.vh.abschnitt.vertrag", 0), Zeile::Voll(Z::R(R::Gehalt)), Zeile::Paar(Z::R(R::Laufzeit), Z::R(R::Steigerung)),
            Zeile::Kopf("ui.vh.abschnitt.boni", 1), Zeile::Paar(Z::R(R::Tor), Z::R(R::Einsatz)), Zeile::Paar(Z::R(R::Meilenstein), Z::R(R::Titel)), Zeile::Paar(Z::R(R::Klassenerhalt), Z::W(W::Ausstieg))]);
    } else {
        z.extend([Zeile::Kopf("ui.vh.abschnitt.abloese", 0), Zeile::Voll(Z::R(R::Abloese))]);
        if n.verkauf { z.push(Zeile::Paar(Z::R(R::Weiterverkauf), Z::W(W::Rueckkauf))); }
        if n.stage == 0 { z.push(Zeile::Paar(Z::W(W::Raten), Z::R(R::Bonus))); }
        if n.termin_waehlbar() { z.extend([Zeile::Paar(Z::W(W::Termin), Z::W(W::Danach)), Zeile::Paar(Z::W(W::Tausch), Z::Leer)]); }
    }
    z.extend([Zeile::Kopf("ui.vh.abschnitt.tisch", 2), Zeile::Paar(Z::W(W::Ton), Z::W(W::Auftreten))]);
    if n.stage == 1 && !n.verkauf { z.push(Zeile::Paar(Z::W(W::Argument), if live { Z::W(W::Handel) } else { Z::Leer })); }
    z.push(Zeile::Knoepfe(0));
    if n.stage == 1 && !n.verkauf { z.push(Zeile::Knoepfe(1)); }
    z
}

/// Position, last position and value text of a slider; the colour section it belongs to.
fn regler_lage(c: &Career, n: &Neg, r: Regler) -> (i32, i32, i32, String, u8) {
    let t = crate::inhalt::t;
    let lohn = |k: &str, i: u8, satz: &str| if i == 0 { t("ui.klausel.keine").to_string() } else { crate::tf!(satz, money(kl_stufe(k, i) * n.wage)) };
    match r {
        // a swap: from all of their bid paid to us up to all of our budget paid to them
        Regler::Abloese if n.gegentausch() => { let s = |x: f64| x / n.gebot * 50.0; (s(n.fee).round() as i32, -50, s(c.transfer_budget.max(0.0)).floor() as i32, crate::tauschangebot::ausgleich(n.fee), 0) }
        Regler::Abloese => { let (lo, hi) = if n.verkauf { (50, 100) } else if n.mit.is_some() { (0, 100) } else { (25, 100) }; (((n.fee / n.ask.max(1.0)) * 50.0).round() as i32, lo, hi, betrag_genau(n.fee, false), 0) }
        Regler::Gehalt => (((n.wage / n.need.max(1.0)) * 50.0).round() as i32, 25, 100, crate::tf!(if crate::world::geldanzeige().woche { "ui.lohn.je_woche" } else { "ui.vh.pro_jahr" }, betrag_genau(n.wage, true)), 0),
        Regler::Laufzeit => {
            let jahre = if n.years == 1 { t("ui.vh.jahr").to_string() } else { crate::tf!("ui.vh.jahre", n.years) };
            (n.years as i32, if n.renew || n.verkauf { 1 } else { c.leihe_jahre_min(n) as i32 }, 5, if n.renew { format!("+{jahre} ({})", date::START_YEAR as u32 + c.verlaengert_bis(n) + 1) } else { jahre }, 0) // roh
        }
        Regler::Steigerung => (n.kl.steigerung as i32, 0, kl_n("steigerung.stufen") - 1, if n.kl.steigerung == 0 { t("ui.klausel.keine").into() } else { crate::tf!("ui.klausel.je_saison", format!("{:.0}", kl_stufe("steigerung.stufen", n.kl.steigerung) * 100.0)) }, 0),
        Regler::Tor => (n.kl.tor as i32, 0, kl_n("praemie.tor_stufen") - 1, lohn("praemie.tor_stufen", n.kl.tor, "ui.klausel.je_tor"), 1),
        Regler::Einsatz => (n.kl.einsatz as i32, 0, kl_n("praemie.einsatz_stufen") - 1, lohn("praemie.einsatz_stufen", n.kl.einsatz, "ui.klausel.je_spiel"), 1),
        Regler::Meilenstein => {
            let v = if n.kl.meilenstein == 0 { t("ui.klausel.keine").to_string() } else { crate::tf!("ui.klausel.je_meilenstein", money(kl_stufe("praemie.meilenstein_stufen", n.kl.meilenstein) * n.wage), crate::klauseln::marken_text()) };
            (n.kl.meilenstein as i32, 0, kl_n("praemie.meilenstein_stufen") - 1, v, 1)
        }
        Regler::Titel => (n.kl.titel as i32, 0, kl_n("praemie.titel_stufen") - 1, lohn("praemie.titel_stufen", n.kl.titel, "ui.klausel.je_titel"), 1),
        Regler::Klassenerhalt => (n.kl.klassenerhalt as i32, 0, kl_n("praemie.klassenerhalt_stufen") - 1, lohn("praemie.klassenerhalt_stufen", n.kl.klassenerhalt, "ui.vh.einmalig"), 1),
        Regler::Weiterverkauf => (n.kl.weiterverkauf as i32, 0, kl_n("weiterverkauf.stufen") - 1, crate::tf!("ui.vh.prozent", kl_stufe("weiterverkauf.stufen", n.kl.weiterverkauf)), 0),
        Regler::Bonus => {
            let b = crate::regeln::wert("klauseln", "bonus.stufen").as_array().map(|a| a.len()).unwrap_or(1) as i32;
            let s = crate::regeln::wert("klauseln", "bonus.stufen").as_array().and_then(|a| a.get(n.kl.bonus as usize)).and_then(|x| x.as_f64()).unwrap_or(0.0);
            let v = if n.kl.bonus == 0 { t("ui.klausel.keine").to_string() } else { crate::tf!("ui.vh.bonus_wert", format!("{:.0}", s * 100.0), money(n.fee * s), crate::regeln::f("klauseln", "bonus.einsaetze")) };
            let _ = c;
            (n.kl.bonus as i32, 0, b - 1, v, 0)
        }
    }
}
fn regler_setzen(n: &mut Neg, r: Regler, v: i32) {
    let u = v.max(0) as u8;
    match r {
        Regler::Abloese if n.gegentausch() => n.fee = round_money(n.gebot * v as f64 / 50.0),
        Regler::Abloese if n.leihe.is_some() => n.fee = round_money(n.ask * v as f64 / 50.0),
        Regler::Abloese => n.fee = (n.ask.max(1.0) * v as f64 / 50.0 / 50000.0).round() * 50000.0,
        Regler::Gehalt => n.wage = crate::world::round_lohn(n.need.max(1.0) * v as f64 / 50.0),
        Regler::Laufzeit => n.years = v.clamp(1, 5) as u32,
        Regler::Steigerung => n.kl.steigerung = u, Regler::Tor => n.kl.tor = u, Regler::Einsatz => n.kl.einsatz = u,
        Regler::Meilenstein => n.kl.meilenstein = u, Regler::Titel => n.kl.titel = u, Regler::Klassenerhalt => n.kl.klassenerhalt = u,
        Regler::Weiterverkauf => n.kl.weiterverkauf = u, Regler::Bonus => n.kl.bonus = u,
    }
}
fn regler_name(r: Regler) -> &'static str {
    let t = crate::inhalt::t;
    match r {
        Regler::Abloese => t("ui.pages.dein_angebot"), Regler::Gehalt => t("af.gehalt"), Regler::Laufzeit => t("gs.folge.label.laufzeit"),
        Regler::Steigerung => t("ui.klausel.steigerung"), Regler::Tor => t("ui.klausel.tor"), Regler::Einsatz => t("ui.klausel.einsatz"),
        Regler::Meilenstein => t("ui.klausel.meilenstein"), Regler::Titel => t("ui.klausel.titelpraemie"), Regler::Klassenerhalt => t("ui.klausel.klassenerhalt"),
        Regler::Weiterverkauf => t("ui.klausel.weiterverkauf"), Regler::Bonus => t("ui.zahlweise.bonus"),
    }
}
/// The entries of a choice field and the chosen one.
fn wahl_lage(c: &Career, n: &Neg, w: Wahlfeld) -> (&'static str, Vec<String>, usize) {
    let t = crate::inhalt::t;
    let mw = c.world.players[n.pid].value;
    let vielfach = |k: &str| -> Vec<String> { (0..kl_n(k) as u8).map(|i| if i == 0 { t("ui.klausel.keine").to_string() } else { crate::tf!("ui.vh.vielfach", format!("{}", kl_stufe(k, i)).replace('.', ","), money(round_money(kl_stufe(k, i) * mw))) }).collect() };
    match w {
        Wahlfeld::Ausstieg => (t("ui.klausel.ausstieg"), vielfach("ausstieg.stufen"), n.kl.ausstieg as usize),
        Wahlfeld::Rueckkauf => (t("ui.klausel.rueckkauf"), vielfach("rueckkauf.stufen"), n.kl.rueckkauf as usize),
        Wahlfeld::Raten => (t("ui.zahlweise.raten"), vec![t("ui.zahlweise.sofort").into(), t("ui.zahlweise.zwei").into(), t("ui.zahlweise.drei").into()], n.kl.raten as usize),
        Wahlfeld::Ton => (t("ton.titel"), crate::verhandlung::toene_t().iter().map(|x| x.1.to_string()).collect(), n.ton as usize),
        Wahlfeld::Auftreten => (t("gb.trainer.auftreten_titel"), crate::verhandlung::handlungen_t().iter().map(|x| x.1.to_string()).collect(), n.handlung as usize),
        Wahlfeld::Argument => (t("ui.argument.titel"), (0..7).map(|k| t(&format!("ui.argument.{k}")).to_string()).collect(), n.argument as usize),
        Wahlfeld::Richtung => (t("tf.gt.richtung"), vec![t("tf.gt.r.wir").into(), t("tf.gt.r.sie").into()], (n.fee < 0.0) as usize),
        // our own trade: what we give him, the wage goes down by its worth (handel.rs)
        Wahlfeld::Handel => {
            use crate::handel as H;
            let name = |a: u8| t(match a { H::AUSSTIEG => "ui.klausel.ausstieg", H::TITEL => "ui.klausel.titelpraemie", H::TOR => "ui.klausel.tor", H::EINSATZ => "ui.klausel.einsatz", H::STEIGERUNG => "ui.klausel.steigerung", H::LAUFZEIT => "gs.folge.label.laufzeit", _ if n.live.spielzeit => "ui.handel.zuruecknehmen", _ => "ui.handel.spielzeit" }).to_string();
            let leer = if n.live.spielzeit { "ui.handel.feld_zugesagt" } else { "ui.handel.feld_leer" };
            (t("ui.handel.feld"), std::iter::once(t(leer).to_string()).chain(c.handel_auswahl(n).into_iter().map(name)).collect(), 0)
        }
        Wahlfeld::Termin => (t("ui.tt.wann"), c.wechsel_termine(n).into_iter().map(|x| if x == 0 { t("ui.tt.sofort").to_string() } else { date::long(x / date::SEASON_DAYS, x % date::SEASON_DAYS) }).collect(), c.termin_sel(n)),
        Wahlfeld::Danach => {
            let ab = c.geplant_ab(n);
            (t("ui.tt.danach"), c.leihe_termine(n).into_iter().map(|x| if x == 0 { t("ui.tt.zu_uns").to_string() } else { crate::tf!("ui.tt.leihe_bis", crate::wechseltermin::tag(x), format!("{:.0}", ((x - ab) as f32 / 30.4).max(1.0))) }).collect(), c.leihe_sel(n))
        }
        Wahlfeld::Tausch => {
            let l = tauschkandidaten(c, n);
            let items = std::iter::once(t("ui.klausel.keine").to_string()).chain(l.iter().map(|&q| { let p = &c.world.players[q]; format!("{} · {} · {}", p.name, crate::world::pos_de(&p.pos), money(p.value)) })).collect();
            (t("ui.tauschspieler.feld"), items, n.mit.and_then(|q| l.iter().position(|&x| x == q)).map_or(0, |k| k + 1))
        }
    }
}
/// Our players that can go to the selling club in exchange: the first team, most valuable first.
fn tauschkandidaten(c: &Career, n: &Neg) -> Vec<usize> {
    let mut l: Vec<usize> = c.world.clubs[c.own].squad.iter().copied().filter(|&q| q != n.pid && c.world.players[q].youth == 0 && c.fester_wechsel(q).is_none()).collect();
    l.sort_by(|a, b| c.world.players[*b].value.partial_cmp(&c.world.players[*a].value).unwrap());
    l
}
fn wahl_setzen(c: &Career, n: &mut Neg, w: Wahlfeld, k: usize) {
    if w == Wahlfeld::Tausch { n.mit = k.checked_sub(1).and_then(|k| tauschkandidaten(c, n).get(k).copied()); return; }
    if w == Wahlfeld::Termin || w == Wahlfeld::Danach {
        // a later move takes the loan after it along
        let j = if w == Wahlfeld::Danach { k } else { c.leihe_sel(n) };
        if w == Wahlfeld::Termin { n.kl.ab = c.wechsel_termine(n).get(k).copied().unwrap_or(0); }
        n.kl.leihe_bis = c.leihe_termine(n).get(j).copied().unwrap_or(0);
        n.years = n.years.max(c.leihe_jahre_min(n));
        return;
    }
    if w == Wahlfeld::Richtung {
        // the same sum the other way, within what each side can pay; from nothing a first step
        let x = if n.fee == 0.0 { round_money(n.gebot * 0.1) } else { n.fee.abs() };
        n.fee = if k == 1 { -x.min(n.gebot) } else { x.min(c.transfer_budget.max(0.0)) };
        return;
    }
    let k = k as u8;
    match w { Wahlfeld::Ausstieg => n.kl.ausstieg = k, Wahlfeld::Rueckkauf => n.kl.rueckkauf = k, Wahlfeld::Raten => n.kl.raten = k, Wahlfeld::Ton => n.ton = k, Wahlfeld::Auftreten => n.handlung = k, Wahlfeld::Argument => n.argument = k, Wahlfeld::Tausch | Wahlfeld::Richtung | Wahlfeld::Handel | Wahlfeld::Termin | Wahlfeld::Danach => {} }
}

/// A slider with its name, value and steps; returns the new position while it is dragged (aktiv only).
fn regler(ui: &mut Ui, r: Rect, name: &str, wert: &str, v: i32, lo: i32, hi: i32, col: Color, aktiv: bool) -> Option<i32> {
    ui.text(&ui.fit(name, 14.0, r.w * 0.45), r.x, r.y + 16.0, 14.0, Theme::text2());
    if !wert.is_empty() { ui.text_right(&ui.fit(wert, 15.0, (r.w - ui.measure(name, 14.0) - 14.0).max(r.w * 0.6)), r.x + r.w, r.y + 16.0, 15.0, if v > lo || lo > 0 { col } else { Theme::gedaempft() }); }
    let tr = Rect::new(r.x + 8.0, r.y + 26.0, r.w - 16.0, 18.0);
    let t = ((v - lo) as f32 / (hi - lo).max(1) as f32).clamp(0.0, 1.0);
    let my = tr.y + tr.h / 2.0;
    rrect(tr.x - 4.0, my - 4.0, tr.w + 8.0, 8.0, 4.0, Theme::ueberlagerung());
    rrect(tr.x - 4.0, my - 4.0, tr.w * t + 8.0, 8.0, 4.0, alpha(col, if aktiv { 0.9 } else { 0.45 }));
    if hi - lo <= 8 { for k in 0..=(hi - lo) { draw_circle(tr.x + tr.w * k as f32 / (hi - lo).max(1) as f32, my, 2.5, if k <= v - lo { Theme::text() } else { Theme::gedaempft() }); } }
    let kx = tr.x + tr.w * t;
    draw_circle(kx, my, 10.0, col);
    draw_circle(kx, my, 6.0, Theme::flaeche());
    if !aktiv { return None; }
    let grab = Rect::new(tr.x - 10.0, tr.y - 4.0, tr.w + 20.0, tr.h + 8.0);
    if ui.pad.an { return crate::controller::regler(ui, grab, v, lo, hi); }
    if ui.hover(grab) && is_mouse_button_down(MouseButton::Left) || (ui.clicked && grab.contains(ui.mouse)) {
        let nt = ((ui.mouse.x - tr.x) / tr.w).clamp(0.0, 1.0);
        let nv = lo + (nt * (hi - lo) as f32).round() as i32;
        if nv != v { return Some(nv); }
    }
    None
}

/// The lowest and highest amount a money slider allows; what the other side has named is always within.
fn betrag_grenzen(c: &Career, n: &Neg, r: Regler) -> (f64, f64) {
    if r == Regler::Abloese && n.gegentausch() { return (-n.gebot, c.transfer_budget.max(0.0)); }
    let (_, lo, hi, _, _) = regler_lage(c, n, r);
    let basis = if r == Regler::Gehalt { n.need } else { n.ask }.max(1.0);
    let (lo, hi) = (basis * lo as f64 / 50.0, basis * hi as f64 / 50.0);
    if n.counter > 0.0 { (lo.min(n.counter), hi.max(n.counter)) } else { (lo, hi) }
}
/// The typed amount of the open field onto the offer, to the euro and within the slider's limits. An error in words, also
/// when it was moved to a limit.
fn betrag_setzen(c: &mut Career, i: usize, r: Regler, text: &str) -> Result<(), String> {
    let gehalt = r == Regler::Gehalt;
    let x = crate::world::betrag_eingabe(text, gehalt, c.negs[i].counter.abs()).ok_or_else(|| crate::inhalt::t("ui.betrag.unlesbar").to_string())?;
    let (lo, hi) = betrag_grenzen(c, &c.negs[i], r);
    let n = &mut c.negs[i];
    if !gehalt && n.gegentausch() {
        // who pays is chosen beside it, the amount is typed without a sign
        let x = if n.fee < 0.0 { -x } else { x };
        n.fee = x.clamp(lo, hi);
        return if n.fee == x { Ok(()) } else { Err(crate::tf!("tf.gt.grenze", money(-lo), money(hi))) };
    }
    *if gehalt { &mut n.wage } else { &mut n.fee } = x.clamp(lo, hi);
    // a cent of rounding from another currency is no reason for a message
    if x < lo - 1.0 || x > hi + 1.0 { let s = |v: f64| if gehalt { crate::world::lohn(v) } else { money(v) }; return Err(crate::tf!("ui.betrag.grenze", s(lo), s(hi))); }
    Ok(())
}
pub fn betrag_vorschau(v: &mut View, gehalt: bool, t: String) { v.betrag = Some((if gehalt { Regler::Gehalt } else { Regler::Abloese }, t, Rect::new(0.0, 0.0, 0.0, 0.0))); }
/// Before the page: Enter or a click elsewhere takes over the amount being typed, Escape drops it.
fn betrag_vorher(ui: &mut Ui, v: &mut View, c: &mut Career, i: usize, editable: bool) {
    let Some((rg, mut s, r)) = v.betrag.take() else { return };
    if !editable || is_key_pressed(KeyCode::Escape) { return; }
    ui.tippen(&mut s, 18);
    if ui.key_enter || (ui.clicked && !r.contains(ui.mouse)) {
        if !s.trim().is_empty() { if let Err(e) = betrag_setzen(c, i, rg, &s) { v.toast(&e, false); } }
    } else { v.betrag = Some((rg, s, r)); }
}
/// The field with the amount at the right over its slider; a click opens it for typing.
fn betrag_feld(ui: &mut Ui, v: &mut View, r: Rect, rg: Regler, wert: &str, col: Color, aktiv: bool) {
    let f = Rect::new(r.x + r.w - 190.0, r.y - 3.0, 190.0, 25.0);
    let tippt = v.betrag.as_ref().filter(|b| b.0 == rg).map(|b| b.1.clone());
    if !aktiv { ui.text_right(&ui.fit(wert, 15.0, f.w), r.x + r.w, r.y + 16.0, 15.0, col); return; }
    let an = tippt.is_some() || ui.hover(f);
    rrect(f.x, f.y, f.w, f.h, 7.0, if an { Theme::akzent() } else { Theme::linie() });
    rrect(f.x + 1.5, f.y + 1.5, f.w - 3.0, f.h - 3.0, 6.0, Theme::flaeche());
    match tippt {
        Some(s) if s.is_empty() => ui.text_right(crate::inhalt::t("ui.betrag.beispiel"), f.x + f.w - 12.0, r.y + 15.0, 14.0, Theme::gedaempft()),
        Some(s) => ui.text_right(&format!("{s}{}", if (ui.time * 2.0) as i32 % 2 == 0 { "|" } else { "" }), f.x + f.w - 10.0, r.y + 15.0, 15.0, Theme::text()), // roh
        None => ui.text_right(&ui.fit(wert, 15.0, f.w - 20.0), f.x + f.w - 10.0, r.y + 15.0, 15.0, lesbar(col, Theme::flaeche(), 3.0)),
    }
    if ui.hit(f) && v.betrag.as_ref().map_or(true, |b| b.0 != rg) { v.betrag = Some((rg, String::new(), f)); }
}

pub fn neg_modal(ui: &mut Ui, v: &mut View, c: &mut Career, i: usize) {
    if i >= c.negs.len() { v.modal = Modal::None; return; }
    // the window has its own open choice field, apart from the page below
    std::mem::swap(&mut v.auswahl, &mut v.neg_auswahl);
    neg_fenster(ui, v, c, i);
    std::mem::swap(&mut v.auswahl, &mut v.neg_auswahl);
    if v.modal == Modal::None { v.neg_auswahl = None; v.betrag = None; }
}

fn neg_fenster(ui: &mut Ui, v: &mut View, c: &mut Career, i: usize) {
    let t = crate::inhalt::t;
    // the talk as a chat on the left (Fabian 23.11.), the offer on the right
    c.neg_weiter(i);
    c.neg_verlauf_pflegen(i);
    let tippte = v.betrag.is_some();
    betrag_vorher(ui, v, c, i, c.negs[i].state == NegState::Counter && c.negs[i].stage < 2);
    let ganz = Rect::new(breite() / 2.0 - 570.0, 60.0, 1140.0, 724.0);
    rrect(ganz.x, ganz.y, ganz.w, ganz.h, 6.0, Theme::flaeche());
    neg_chat(ui, v, c, i, Rect::new(ganz.x, ganz.y, 468.0, ganz.h));
    let r = Rect::new(ganz.x + 480.0, ganz.y, 660.0, ganz.h);
    let n = c.negs[i].clone();
    let pl = c.world.players[n.pid].clone();
    ui.title(&crate::tf!(if n.leihe.is_some() { "vhd.titel.loan" } else { "vhd.titel.buy" }, pl.name), r.x + 24.0, r.y + 44.0, 28.0, Theme::text());
    // the bid answered with a swap, and in the swap the way back to the choice
    let verkauf = if n.verkauf { Some(i) } else { n.mit.filter(|_| n.gegentausch()).and_then(|p| c.negs.iter().position(|x| x.verkauf && x.pid == p && x.stage < 2 && x.kaeufer as i32 == n.verein)) };
    if let Some(k) = verkauf.filter(|_| n.stage < 2) {
        if ui.button(Rect::new(r.x + r.w - 224.0, r.y + 54.0, 200.0, 30.0), t(if n.verkauf { "tf.gt.knopf" } else { "tf.gt.anderer_knopf" }), false) { v.modal = Modal::Tausch(k); return; }
    }
    let stage = if n.gegentausch() && n.stage == 0 { t("tf.gt.schritt") } else if n.verkauf { t("ui.pages.verkauf_abloese_mit_dem_kaeufer") } else if n.renew { t("r.be.mock.system.art.vertrag") } else if n.leihe.is_some() && n.stage < 2 { t(if n.stage == 0 { "ui.leihe.neg.schritt1" } else { "ui.leihe.neg.schritt2" }) } else if n.stage == 0 { t("ui.pages.schritt_1_von_2_abloese") } else if n.stage == 1 { t("ui.pages.schritt_2_von_2_vertrag") } else { t("chat.abschluss.titel") };
    // when he really comes is said before anything is signed
    let stage = c.termin_text(&n).map_or_else(|| stage.to_string(), |x| format!("{stage} · {x}")); // roh
    ui.text_passend(&stage, r.x + 24.0, r.y + 74.0, 18.0, r.w - 48.0, 1, lesbar(Theme::akzent(), Theme::flaeche(), 4.5));
    let art = n.ph.as_ref().map(|p| crate::verhandlung::charakter_wort(&p.charakter)).unwrap_or_else(|| crate::verhandlung::charakter_wort(""));
    let geduld = n.ph.as_ref().map(|p| p.geduld).unwrap_or(100.0);
    let gw = if geduld >= 60.0 { t("ui.pages.viel_geduld") } else if geduld >= 25.0 { t("ui.pages.wird_ungeduldig") } else { t("ui.pages.kaum_noch_geduld") };
    ui.text(&crate::tf!("ui.pages.gegenseite_runde_von", art, gw, n.ph.as_ref().map(|p| p.runde).unwrap_or(0), crate::verhandlung::MAX_RUNDEN), r.x + 24.0, r.y + 98.0, 16.0, Theme::text2());
    // patience as a small coloured bar next to the line
    ui.bar(r.x + r.w - 144.0, r.y + 90.0, 120.0, 8.0, geduld / 100.0, if geduld >= 60.0 { Theme::gut() } else if geduld >= 25.0 { Theme::achtung() } else { Theme::problem() });
    // two lines of theirs as a rule, more with a trade in it
    let bubble = Rect::new(r.x + 24.0, r.y + 112.0, r.w - 48.0, (ui.wrap(&n.text, 16.0, r.w - 76.0).len() as f32 * 21.0 + 20.0).max(66.0));
    rrect(bubble.x, bubble.y, bubble.w, bubble.h, 10.0, Theme::erhoehung());
    ui.paragraph(&n.text, bubble.x + 14.0, bubble.y + 26.0, 16.0, bubble.w - 28.0, Theme::text());
    let live = c.live_an();
    let editable = n.state == NegState::Counter && n.stage < 2 && !(live && n.liegt_bis > 0);
    let mut top = bubble.y + bubble.h + 10.0;
    // a trade of theirs on the table (handel.rs): take it, turn it down or change it
    if let Some(k) = n.live.paket.as_ref().filter(|_| live && editable && get_time() - v.neg_tipp >= NEG_TIPP_S) {
        let kb = Rect::new(r.x + 24.0, top - 2.0, r.w - 48.0, 66.0);
        rrect(kb.x, kb.y, kb.w, kb.h, 10.0, alpha(Theme::gold(), 0.16));
        rrect(kb.x, kb.y, 6.0, kb.h, 3.0, Theme::gold());
        let s = crate::tf!("ui.handel.karte", money(k.geld), c.handel_was(&n, k));
        ui.text_semi(&ui.fit(&s, 16.0, kb.w - 32.0), kb.x + 18.0, kb.y + 22.0, 16.0, Theme::text());
        if ui.info(Rect::new(kb.x, kb.y, kb.w, 30.0)) { *ui.tooltip.borrow_mut() = Some(s); }
        let frei = v.auswahl.is_none();
        let kn = |x: f32| Rect::new(kb.x + 18.0 + x, kb.y + 32.0, 186.0, 28.0);
        if ui.button(kn(0.0), t("ui.handel.ja"), true) && frei { c.handel_ja(i); v.neg_tipp = get_time(); }
        if ui.button(kn(196.0), t("ui.handel.nein"), false) && frei { c.handel_nein(i); v.neg_tipp = get_time(); }
        if ui.button(kn(392.0), t("ui.handel.gegen"), false) && frei { c.handel_gegen(i); }
        top += 72.0;
    }
    // the player's side: who sits at the table and, with people skills or a scout, what matters to him (berater.rs)
    if n.stage >= 1 && !n.verkauf {
        ui.text(&ui.fit(&c.berater_zeile(n.pid), 14.0, r.w - 48.0), r.x + 24.0, top + 8.0, 14.0, Theme::text2());
        if let Some(h) = c.prioritaet_hinweis(n.pid) { ui.text(&ui.fit(&h, 14.0, r.w - 48.0), r.x + 24.0, top + 26.0, 14.0, lesbar(Theme::akzent(), Theme::flaeche(), 4.5)); }
        top += 36.0;
    }
    // how he sees the time until he comes
    if let Some(h) = c.warte_text(&n).filter(|_| n.stage < 2) { ui.text(&ui.fit(h, 14.0, r.w - 48.0), r.x + 24.0, top + 8.0, 14.0, if c.warte_sicht(&n) == 1 { Theme::gut() } else { Theme::achtung() }); top += 18.0; }
    // our player does not want to go to the buyer: why, and the talk that can move him (haltung.rs)
    if n.verkauf && n.stage < 2 && c.verkauf_verweigert(n.pid, n.kaeufer).is_some() {
        let text = c.haltung_text(n.pid, n.kaeufer);
        let zb = Rect::new(r.x + 24.0, top, r.w - 48.0 - 212.0, 68.0);
        // his words and the reasons, two lines each at most; all of it under the mouse
        let mut y = top + 12.0;
        for (k, z) in text.lines().take(2).enumerate() { for l in ui.wrap(z, 14.0, zb.w).iter().take(2) { ui.text(l, zb.x, y, 14.0, if k == 0 { Theme::problem() } else { Theme::text2() }); y += 17.0; } }
        if ui.info(zb) { *ui.tooltip.borrow_mut() = Some(text); }
        if ui.button(Rect::new(r.x + r.w - 224.0, top + 4.0, 200.0, 32.0), t("gs.ui.nahelegen"), false) { let s = c.haltung_schieben(n.pid, n.kaeufer, 1); v.toast(&s, c.verkauf_verweigert(n.pid, n.kaeufer).is_none()); }
        top += 72.0;
    }
    // the offer as rows of sliders and choice fields; it scrolls when it does not fit (Fabian 29.11.)
    let rows = zeilen(&n, live);
    let area = Rect::new(r.x + 12.0, top, r.w - 24.0, r.y + r.h - 146.0 - top);
    let vis = ((area.h / ZEILE_H) as usize).max(1);
    let rad = ui.wheel;
    if v.auswahl.is_some() || v.betrag.is_some() { ui.wheel = 0.0; }
    let start = scroll_rows(ui, v, area, rows.len(), vis);
    ui.wheel = rad;
    let (x, w) = (area.x + 12.0, area.w - 36.0);
    let zellen_von = |k: usize, z: Zeile| -> Vec<(Rect, Zelle)> {
        let y = area.y + k as f32 * ZEILE_H;
        match z { Zeile::Voll(a) => vec![(Rect::new(x, y, w, ZEILE_H), a)], Zeile::Paar(a, b) => vec![(Rect::new(x, y, w / 2.0 - 12.0, ZEILE_H), a), (Rect::new(x + w / 2.0 + 12.0, y, w / 2.0 - 12.0, ZEILE_H), b)], _ => vec![] }
    };
    let sicht: Vec<(usize, Zeile)> = rows.iter().copied().skip(start).take(vis).enumerate().collect();
    let felder_bauen = |c: &Career, n: &Neg| -> (Vec<Auswahl>, Vec<Wahlfeld>) {
        let (mut f, mut wf) = (vec![], vec![]);
        for &(k, z) in &sicht { for (rr, ze) in zellen_von(k, z) { if let Zelle::W(wa) = ze {
            let (titel, items, sel) = wahl_lage(c, n, wa);
            let titel = if wa == Wahlfeld::Ausstieg && n.kl.ausstieg == 0 && c.will_ausstieg(n.pid) { format!("{titel} · {}", t("ui.klausel.will_kurz")) } else { titel.to_string() };
            let titel = if wa == Wahlfeld::Tausch && n.mit.is_some() { format!("{titel} · {}", crate::tf!("ui.tauschspieler.wert", money(round_money(c.tauschwert(n))))) } else { titel };
            let titel = if wa == (if n.kl.leihe_bis > 0 { Wahlfeld::Danach } else { Wahlfeld::Termin }) && c.termin_wert(n) > 0.0 { format!("{titel} · {}", crate::tf!("ui.tauschspieler.wert", money(round_money(c.termin_wert(n))))) } else { titel }; // roh
            let titel = if wa == Wahlfeld::Termin && c.world.players[n.pid].contract_end <= c.world.season { format!("{titel} · {}", t("ui.tt.vertrag_endet")) } else { titel }; // roh
            f.push(Auswahl { r: Rect::new(rr.x, rr.y + 6.0, rr.w, 40.0), titel, items, sel }); wf.push(wa);
        } } }
        (f, wf)
    };
    let (felder, wf) = felder_bauen(c, &c.negs[i]);
    let war_offen = v.auswahl.is_some(); // Esc closes the open list first, then the window
    if editable { if let Some((f, k)) = auswahl_vorher(ui, v, &felder) { if wf[f] == Wahlfeld::Handel { if let Some(&a) = k.checked_sub(1).and_then(|k| c.handel_auswahl(&c.negs[i]).get(k).copied()).as_ref() { c.handel_vorschlagen(i, a); } } else { let mut n = c.negs[i].clone(); wahl_setzen(c, &mut n, wf[f], k); c.negs[i] = n; } } }
    let offen = v.auswahl.is_some();
    let n = c.negs[i].clone();
    for &(k, z) in &sicht {
        let y = area.y + k as f32 * ZEILE_H;
        match z {
            Zeile::Kopf(key, fk) => {
                let col = farbe(fk);
                rrect(x, y + 14.0, 6.0, 26.0, 3.0, col);
                ui.text_semi(t(if key == "ui.vh.abschnitt.abloese" && n.gegentausch() { "tf.gt.ausgleich" } else { key }), x + 16.0, y + 34.0, 18.0, Theme::text());
                // the frame of the offer next to the head: what they want, what we have
                let info = match (key, n.stage) {
                    ("tf.gt.abschnitt", _) => n.mit.map_or_else(String::new, |q| crate::tf!("tf.gt.unser", c.world.players[q].name.clone(), pl.name.clone(), money(n.gebot))),
                    ("ui.vh.abschnitt.abloese", _) => {
                        let sp = if n.verkauf { 0.0 } else { c.preis_spanne(n.pid) as f64 };
                        let fo = n.ask.max(n.counter);
                        let ft = if sp <= 0.001 { money(fo) } else { crate::tf!("stufe.spanne", money(round_money(fo * (1.0 - sp))), money(round_money(fo * (1.0 + sp)))) };
                        crate::tf!("ui.pages.marktwert_preisvorstellung", c.wert_text(n.pid), ft)
                    }
                    ("ui.vh.abschnitt.vertrag", _) => crate::tf!("ui.pages.bisher_forderung_etwa", if n.renew { crate::world::lohn(pl.wage) } else { "–".into() }, crate::world::lohn(n.need.max(n.counter))),
                    _ => String::new(),
                };
                if !info.is_empty() { ui.text_right(&ui.fit(&info, 14.0, w - 220.0), x + w, y + 34.0, 14.0, Theme::text2()); }
            }
            Zeile::Voll(_) | Zeile::Paar(..) => {
                for (rr, ze) in zellen_von(k, z) {
                    if let Zelle::R(rg) = ze {
                        let (wv, lo, hi, txt, fk) = regler_lage(c, &n, rg);
                        let col = if rg == Regler::Gehalt || rg == Regler::Abloese { Theme::verein() } else { farbe(fk) };
                        let col = if crate::ui::kontrast(col, Theme::flaeche()) < 1.6 { Theme::akzent() } else { col };
                        let geld = rg == Regler::Gehalt || rg == Regler::Abloese;
                        if geld { betrag_feld(ui, v, rr, rg, &txt, col, editable && !offen); }
                        if let Some(nv) = regler(ui, rr, regler_name(rg), if geld { "" } else { &txt }, wv, lo, hi, col, editable && !offen) {
                            regler_setzen(&mut c.negs[i], rg, nv);
                            let (n, budget) = (&mut c.negs[i], c.transfer_budget.max(0.0));
                            if n.gegentausch() && rg == Regler::Abloese { n.fee = n.fee.min(budget); }
                        }
                    }
                }
            }
            Zeile::Knoepfe(0) if editable => {
                if ui.button(Rect::new(x, y + 10.0, 200.0, 32.0), if n.letzt { t("ui.pages.letztes_angebot_ja") } else { t("ui.pages.als_letztes_angebot") }, n.letzt) { c.negs[i].letzt = !n.letzt; }
                if n.zeit < crate::verhandlung::ZEIT_MAX && ui.button(Rect::new(x + 210.0, y + 10.0, 160.0, 32.0), t("ui.pages.zeit_erbitten"), false) { match c.neg_zeit(i) { Ok(()) => v.toast(t("vhd.art.zeit"), true), Err(e) => v.toast(&e, false) } }
                if n.gefordert() && ui.button(Rect::new(x + 380.0, y + 10.0, w - 380.0, 32.0), if n.stage == 0 { t("gs.ui.gegen_annehmen") } else { t("ui.pages.forderung_annehmen") }, false) { c.neg_annehmen(i); }
            }
            Zeile::Knoepfe(2) if editable => {
                if ui.button(Rect::new(x, y + 8.0, w / 2.0 - 8.0, 36.0), t("ui.leihe.neg.knopf_zeit"), true) { c.leihe_spieler(i, true); v.neg_tipp = get_time(); }
                if ui.button(Rect::new(x + w / 2.0 + 8.0, y + 8.0, w / 2.0 - 8.0, 36.0), t("ui.leihe.neg.knopf_offen"), false) { c.leihe_spieler(i, false); v.neg_tipp = get_time(); }
            }
            Zeile::Knoepfe(_) if editable => {
                if !n.gefragt && ui.button(Rect::new(x, y + 10.0, 260.0, 32.0), t("ui.argument.frage"), false) {
                    match c.neg_frage(i) { Ok(x) => { c.negs[i].verlauf.push((0, t("ui.chat.frage").to_string())); c.negs[i].verlauf.push((1, x)); v.neg_tipp = get_time(); } Err(e) => v.toast(&e, false) }
                }
                if !n.renew && ui.button(Rect::new(x + 270.0, y + 10.0, w - 270.0, 32.0), t(if n.tausch { "ui.argument.tausch_an" } else { "ui.argument.tausch" }), n.tausch) { c.negs[i].tausch = !n.tausch; }
            }
            _ => {}
        }
    }
    // the package at a glance: chance, what it costs a year, what the budget has free
    let n = c.negs[i].clone();
    let pk = Rect::new(r.x + 24.0, r.y + r.h - 138.0, r.w - 48.0, 62.0);
    let ch = n.ph.as_ref().filter(|_| editable && !(n.leihe.is_some() && n.stage == 1)).map(|_| c.neg_chance(&n));
    let (ch, grund) = (ch.map(|x| x.0.min(CHANCE_MAX)), ch.and_then(|x| x.1));
    let grund = grund.map(|g| if g == t("ui.vh.grund.laufzeit") { c.laufzeit_wunsch_text(&n) } else { g.to_string() });
    // the odds can be hidden (feature chancen): no figure, no word and no colour that gives them away
    let zeigen = c.feature(crate::id("chancen"));
    let regel = if editable { c.neg_regel(&n) } else { None };
    let ccol = match ch { Some(_) if !zeigen => Theme::text2(), Some(x) => [Theme::problem(), Theme::achtung(), Theme::gut()][crate::verhandlung::stufe(x) as usize], None => Theme::akzent() };
    rrect(pk.x, pk.y, pk.w, pk.h, 12.0, alpha(ccol, 0.14));
    rrect(pk.x, pk.y, 8.0, pk.h, 4.0, ccol);
    // no money, no offer: the button is locked and the whole field says why, up to three lines (Greek and French are long)
    let stopp = c.neg_kauf_grund(i, n.fee);
    if let (Some(g), None) = (&stopp, &regel) {
        // three full lines before smaller letters
        let (gr, l) = [16.0, 15.0, 14.0, 13.0].map(|gr| (gr, ui.wrap(g, gr, pk.w - 32.0))).into_iter().find(|x| x.1.len() <= 3).unwrap_or((12.0, ui.wrap(g, 12.0, pk.w - 32.0)));
        let y0 = pk.y + pk.h / 2.0 + gr * 0.35 - (l.len().min(3) - 1) as f32 * gr * 0.6;
        for (k, z) in l.iter().take(3).enumerate() { ui.text(z, pk.x + 20.0, y0 + k as f32 * gr * 1.2, gr, Theme::problem()); }
        if ui.info(pk) { *ui.tooltip.borrow_mut() = Some(g.clone()); }
    } else if let Some(g) = &regel {
        // a rule forbids it: the reason, whether the odds are shown or not
        ui.text_semi(&ui.fit(g, 17.0, pk.w - 32.0), pk.x + 20.0, pk.y + 24.0, 17.0, Theme::problem());
        if ui.info(pk) { *ui.tooltip.borrow_mut() = Some(g.clone()); }
    } else if ch.is_some() && !zeigen {
        ui.text_semi(t("ui.pages.aussicht_verborgen"), pk.x + 20.0, pk.y + 24.0, 17.0, ccol);
    } else if let Some(x) = ch {
        let wort = if x >= 0.85 { t("vhd.wort.sehr_gut") } else if x >= 0.6 { t("ui.wort.gut") } else if x >= 0.3 { t("ui.wort.offen") } else if x > 0.0 { t("ui.wort.gering") } else { t("ui.wort.keine") };
        let zeile = crate::tf!("ui.pages.aussicht_auf_zusage", wort, format!("{:.0}", x * 100.0));
        ui.text_semi(&ui.fit(&grund.map_or(zeile.clone(), |g| format!("{zeile} · {g}")), 17.0, pk.w - 32.0), pk.x + 20.0, pk.y + 24.0, 17.0, ccol);
    }
    let (zeile, ok) = if n.stage == 1 && !n.verkauf && n.leihe.is_none() {
        let pr = c.praemien_erwartung(n.pid, &n.kl, n.wage);
        let frei = c.gehalt_frei() + if n.renew { pl.wage } else { c.tausch_lohn(&n) };
        (format!("{} · {}", crate::tf!(crate::world::lohn_key("ui.vh.paket", "ui.lohn.paket"), crate::world::lohn(n.wage), crate::world::lohn(round_money(pr)), crate::world::lohn(round_money(n.wage + pr))), crate::tf!("ui.vh.etat_frei", crate::world::lohn(frei))), n.wage + pr <= frei)
    } else if n.gegentausch() && n.stage == 0 { (crate::tf!("tf.gt.zeile", crate::tauschangebot::ausgleich(n.fee), money(c.transfer_budget)), n.fee <= c.transfer_budget.max(0.0)) }
    else if n.verkauf { (crate::tf!("ui.vh.verkauf_zeile", money(n.fee)), true) } else { (crate::tf!("ui.vh.budget_frei", money(crate::klauseln::sofort(n.fee, &n.kl)), money(c.kauf_budget())), !c.kauf_zu_teuer(&n, n.fee)) };
    let (zeile, ok) = match &stopp { Some(g) => (g.clone(), false), None => (zeile, ok) };
    if stopp.is_none() || regel.is_some() {
        if ui.info(Rect::new(pk.x, pk.y + 32.0, pk.w, 24.0)) { *ui.tooltip.borrow_mut() = Some(zeile.clone()); }
        ui.text(&ui.fit(&zeile, 14.0, pk.w - 32.0), pk.x + 20.0, pk.y + 48.0, 14.0, if ok { Theme::text2() } else { Theme::problem() });
    }
    let by = r.y + r.h - 64.0;
    let tippt = get_time() - v.neg_tipp < NEG_TIPP_S;
    let senden = Rect::new(r.x + 24.0, by, if live { 214.0 } else { 280.0 }, 44.0);
    // the controller's frame waits here for the answer instead of moving on to "Pause talk"
    if editable && tippt { ui.fokus_orte.push(senden); }
    if editable && !tippt && !(n.leihe.is_some() && n.stage == 1) && if stopp.is_some() { knopf_zu(ui, senden, t("ui.pages.angebot_abschicken")) } else { ui.button_gold(senden, t("ui.pages.angebot_abschicken")) } { c.submit_neg(i); v.neg_tipp = get_time(); ui.play(crate::id("bestaetigt")); }
    if live && n.stage < 2 {
        if n.im_gespraech() && ui.button(Rect::new(r.x + 246.0, by, 122.0, 44.0), t("ui.live.pause"), false) { c.neg_pause(i); v.modal = Modal::None; }
        if ui.button(Rect::new(r.x + 376.0, by, 116.0, 44.0), t("ui.live.beenden"), false) { c.neg_beenden(i); }
    } else if n.stage < 2 && ui.button(Rect::new(r.x + 316.0, by, 150.0, 44.0), t("fenster.pk.unterbrechen"), false) { c.neg_beenden(i); }
    if ui.button(Rect::new(r.x + r.w - 160.0, by, 136.0, 44.0), t("aktion.schliessen"), false) || (is_key_pressed(KeyCode::Escape) && !war_offen && !tippte) { v.modal = Modal::None; }
    // the choice fields last: an open list lies over everything
    let (felder, _) = felder_bauen(c, &c.negs[i]);
    auswahl_zeichnen(ui, v, &felder);
}

/// A locked button: greyed out, never clicked.
pub(crate) fn knopf_zu(ui: &mut Ui, r: Rect, label: &str) -> bool {
    rrect(r.x, r.y, r.w, r.h, 8.0, Theme::erhoehung());
    let (z, g, _) = ui.einzeilig(label, 16.0, r.w - 16.0);
    ui.text_center(&z, r.x + r.w / 2.0, r.y + r.h / 2.0 + 6.0, g, Theme::text2());
    false
}
/// In place of a button that asks for `p` when he has a move agreed: switched off, with the club and the day in the mouse
/// text. False when he is free and the button may stand there.
pub(crate) fn knopf_vergeben(ui: &mut Ui, c: &Career, p: usize, r: Rect) -> bool {
    let Some(g) = c.schon_vergeben(p) else { return false };
    knopf_zu(ui, r, crate::inhalt::t("ui.auftrag.grund.vergeben"));
    if ui.info(r) { *ui.tooltip.borrow_mut() = Some(g); }
    true
}

/// Their players for a swap in answer to their bid (sale talks `i`): who he is by what we know, how the club sees it, and
/// why somebody can't be asked for.
pub fn tausch_modal(ui: &mut Ui, v: &mut View, c: &mut Career, i: usize) {
    let t = crate::inhalt::t;
    if c.negs.get(i).is_none_or(|n| !n.verkauf) { v.modal = Modal::None; return; }
    let (p, k, gebot, offen) = { let n = &c.negs[i]; (n.pid, n.kaeufer, Career::tausch_gebot(n), n.stage < 2) };
    let r = Rect::new(breite() / 2.0 - 570.0, 60.0, 1140.0, 724.0);
    rrect(r.x, r.y, r.w, r.h, 6.0, Theme::flaeche());
    ui.title(&ui.fit(&crate::tf!("tf.gt.titel", c.world.players[p].name.clone()), 28.0, r.w - 48.0), r.x + 24.0, r.y + 44.0, 28.0, Theme::text());
    ui.text_passend(&crate::tf!("tf.gt.frage", c.world.clubs[k].name.clone(), money(gebot)), r.x + 24.0, r.y + 74.0, 17.0, r.w - 48.0, 1, Theme::text2());
    let sperre = if offen { c.tausch_sperre(p, k) } else { Some(t("ui.transfer.die_verhandlung_ist_schon_vorbei").into()) };
    if let Some(g) = &sperre { ui.text_passend(g, r.x + 24.0, r.y + 98.0, 16.0, r.w - 48.0, 1, Theme::problem()); }
    let area = Rect::new(r.x + 12.0, r.y + 108.0, r.w - 24.0, r.h - 108.0 - 76.0);
    let mut l = c.tausch_auswahl(k);
    sortieren(v, 31, &mut l, |q, col| {
        let pl = &c.world.players[q];
        match col { 0 => Sk::S(pl.name.to_lowercase()), 1 => Sk::N(pl.age as f32), 2 => Sk::N(c.staerke_schluessel(q) as f32), 3 => Sk::N(c.wert_schluessel(q) as f32), _ => { let (a, b) = c.geld_range(q, pl.wage, crate::id("lohn")); Sk::N((a + b) as f32) } }
    });
    let x = area.x;
    sort_head(ui, v, 31, x, area.y + 20.0, &[(t("ui.wort.gross_name"), 98.0), (t("ui.wort.gross_alter"), 300.0), (t("ui.pages.staerke"), 366.0), (t("ui.kader.kopf.marktwert"), 460.0), (t("ui.kader.kopf.gehalt"), 610.0)]);
    ui.text_semi(t("tf.gt.kopf"), x + 750.0, area.y + 20.0, 14.0, Theme::gedaempft());
    let liste = Rect::new(area.x, area.y + 30.0, area.w, area.h - 30.0);
    const H: f32 = 48.0;
    let vis = (liste.h / H) as usize;
    let start = scroll_rows(ui, v, liste, l.len(), vis);
    let laeuft = c.tausch_laeuft(p, k);
    for (z, &q) in l.iter().skip(start).take(vis).enumerate() {
        let rr = Rect::new(liste.x, liste.y + z as f32 * H, liste.w - 14.0, H);
        let cy = rr.y + 30.0;
        spieler_zeile_kopf(ui, v, c, q, rr);
        ui.text(&format!("{}", c.world.players[q].age), x + 306.0, cy, 17.0, Theme::text());
        strength_cell(ui, c, q, x + 396.0, cy - 6.0);
        ui.text_passend(&c.wert_text(q), x + 460.0, cy, 16.0, 142.0, 1, Theme::text());
        ui.text_passend(&c.lohn_text(q), x + 610.0, cy, 16.0, 132.0, 1, Theme::text2());
        let hier = laeuft.filter(|&j| c.negs[j].pid == q);
        let grund = if hier.is_some() { None } else { c.tausch_wunsch_grund(p, q) };
        if let Some(g) = grund { ui.text_passend(&g, x + 750.0, cy - 10.0, 13.0, rr.w - 760.0, 2, Theme::gedaempft()); continue; }
        let td = c.tausch_tendenz(q, gebot);
        ui.text_passend(t(["tf.gt.tendenz.mehr", "tf.gt.tendenz.gleich", "tf.gt.tendenz.weniger"][td]), x + 750.0, cy, 15.0, 196.0, 1, lesbar([Theme::achtung(), Theme::text2(), Theme::gut()][td], Theme::flaeche(), 4.5));
        if sperre.is_none() && ui.button(Rect::new(rr.x + rr.w - 144.0, rr.y + 8.0, 140.0, 32.0), t(if hier.is_some() { "tf.gt.laeuft" } else { "tf.gt.wollen" }), hier.is_some()) {
            match hier.map_or_else(|| c.gegentausch(i, q), Ok) {
                Ok(j) => { v.modal = Modal::Neg(j); ui.play(crate::id("angebot")); }
                Err(e) => { v.toast(&e, false); ui.play(crate::id("fehler")); }
            }
            return;
        }
    }
    let by = r.y + r.h - 62.0;
    if offen && ui.button(Rect::new(r.x + 24.0, by, 260.0, 44.0), t("tf.gt.zurueck"), false) { v.modal = Modal::Neg(i); return; }
    if ui.button(Rect::new(r.x + r.w - 160.0, by, 136.0, 44.0), t("aktion.schliessen"), false) || is_key_pressed(KeyCode::Escape) { v.modal = Modal::None; }
}

/// The window never promises a yes: something can always come up before the signature (medical, wage budget, an unhappy day).
const CHANCE_MAX: f32 = 0.9;
/// How long the other side "types" before its answer shows (seconds).
const NEG_TIPP_S: f64 = 1.6;
/// The chat of a negotiation: our offers on the right in the club colour, the other side on the left with its face,
/// the newest at the bottom; while they "type", three dots instead of their answer.
fn neg_chat(ui: &mut Ui, v: &mut View, c: &Career, i: usize, r: Rect) {
    let n = &c.negs[i];
    draw_rectangle(r.x, r.y, r.w, r.h, Theme::grund());
    // the player on a stage, below it who answers us
    fenster_buehne(ui, c, n.pid, Rect::new(r.x, r.y, r.w, 124.0), &crate::tf!("ui.pages.jahre_verein", c.world.players[n.pid].age, if c.world.players[n.pid].team >= 0 { c.world.clubs[c.world.players[n.pid].team as usize].name.clone() } else { crate::inhalt::t("ui.wort.vereinslos").to_string() }));
    let pl = &c.world.players[n.pid];
    let gegen = if n.verkauf { c.world.clubs[n.kaeufer].name.clone() } else if n.stage == 0 && pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { c.berater_name(n.pid) };
    ui.text_passend(&gegen, r.x + 16.0, r.y + 150.0, 18.0, r.w - 32.0, 1, Theme::text());
    // an offer that waits for its day is not being answered now
    let tippt = get_time() - v.neg_tipp < NEG_TIPP_S && !(c.live_an() && n.liegt_bis > 0);
    let da = !c.live_an() || n.stage >= 2 || n.im_gespraech() && n.liegt_bis == 0;
    let status = if n.stage >= 2 && c.live_an() { "chat.abschluss.titel" } else if tippt { "ui.chat.tippt" } else if da { "ui.chat.online" } else if n.liegt_bis > 0 { "ui.live.status.bedenkt" } else { "ui.live.status.vorher" };
    ui.text(crate::inhalt::t(status), r.x + 16.0, r.y + 169.0, 13.0, if tippt { Theme::akzent() } else if da { Theme::gut() } else { Theme::text2() });
    draw_rectangle(r.x + 10.0, r.y + 180.0, r.w - 20.0, 1.0, Theme::linie());
    // lay out from the bottom: the newest above the input line
    let mut zeilen: Vec<(u8, String)> = n.verlauf.clone();
    if tippt { if let Some(pos) = zeilen.iter().rposition(|x| x.0 == 1) { if pos + 1 == zeilen.len() { zeilen.pop(); } } }
    let bw = r.w * 0.78;
    let blasen: Vec<(u8, Vec<String>)> = zeilen.iter().map(|(wer, txt)| (*wer, ui.wrap(txt, 15.0, bw - 24.0))).collect();
    let hoch = |z: &[String]| 16.0 + z.len() as f32 * 20.0;
    let gesamt = blasen.iter().map(|b| hoch(&b.1) + 10.0).sum::<f32>() + if tippt { 48.0 } else { 0.0 };
    // the whole talk scrolls (wheel, bar, controller); something new brings the newest line back into view
    let mut feld = Rect::new(r.x, r.y + 182.0, r.w, r.h - 192.0);
    // how they feel about us right now, and why (not about a loan once the club has agreed: only his word counts then)
    if c.live_an() && n.stage < 2 && !(n.leihe.is_some() && n.stage == 1) {
        let l = c.laune(n);
        let col = [Theme::problem(), Theme::achtung(), Theme::text2(), Theme::gut(), Theme::gut()][l];
        let zb = Rect::new(r.x + 10.0, r.y + 184.0, r.w - 20.0, 26.0);
        rrect(zb.x, zb.y, zb.w, zb.h, 8.0, alpha(col, 0.14));
        draw_circle(zb.x + 14.0, zb.y + 13.0, 5.0, col);
        let z = c.laune_zeile(n);
        ui.text(&ui.fit(&z, 14.0, zb.w - 36.0), zb.x + 26.0, zb.y + 18.0, 14.0, Theme::text());
        if ui.info(zb) { *ui.tooltip.borrow_mut() = Some(z); }
        (feld.y, feld.h) = (feld.y + 32.0, feld.h - 32.0);
    }
    let neu = (i, zeilen.len(), tippt);
    if v.neg_gelesen != neu { v.neg_gelesen = neu; v.scrolls.insert((feld.x as i32, feld.y as i32), f32::MAX); }
    let s = scroll_schritt(ui, v, feld, (gesamt / 10.0).ceil() as usize, (feld.h / 10.0) as usize, 6.0) as f32 * 10.0;
    crate::ui::clip_setzen(Some(feld));
    let mut y = feld.y + (feld.h - gesamt).max(0.0) - s;
    for (wer, z) in &blasen {
        let h = hoch(z);
        let x = if *wer == 0 { r.x + r.w - 14.0 - bw } else { r.x + 14.0 };
        let (bg, fg) = match wer { 0 => (Theme::verein(), Theme::verein_auf()), 1 => (Theme::erhoehung(), Theme::text()), _ => (alpha(Theme::gold(), 0.2), Theme::text()) };
        if y + h > feld.y && y < feld.y + feld.h {
            rrect(x, y, bw, h, 14.0, bg);
            for (k, l) in z.iter().enumerate() { ui.text(l, x + 12.0, y + 22.0 + k as f32 * 20.0, 15.0, fg); }
        }
        y += h + 10.0;
    }
    if tippt {
        let br = Rect::new(r.x + 14.0, y, 70.0, 34.0);
        rrect(br.x, br.y, br.w, br.h, 14.0, Theme::erhoehung());
        for k in 0..3 { let hop = ((get_time() * 6.0 - k as f64).sin().max(0.0) * 4.0) as f32; draw_circle(br.x + 20.0 + k as f32 * 15.0, br.y + 18.0 - hop, 4.0, Theme::text2()); }
    }
    crate::ui::clip_setzen(None);
}

// ================================================================ Verträge
pub(super) fn vertraege(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let mut sq = c.squad();
    sq.sort_by_key(|&p| c.world.players[p].contract_end);
    sortieren(v, 30, &mut sq, |p, col| {
        let pl = &c.world.players[p];
        match col {
            0 => Sk::S(pl.name.to_lowercase()), 1 => Sk::N(pl.age as f32), 2 => Sk::N(c.gesamt(p).wert), 3 => Sk::N(pl.wage as f32),
            4 => Sk::N(-(pl.contract_end as f32)), _ => Sk::S(personas_t()[pl.persona as usize].to_string()),
        }
    });
    let area = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card(area);
    sort_head(ui, v, 30, area.x, area.y + 24.0, &[(crate::inhalt::t("ui.wort.gross_name"), 90.0), (crate::inhalt::t("ui.wort.gross_alter"), 330.0), (crate::inhalt::t("ui.pages.staerke"), 400.0), (crate::inhalt::t("ui.wort.gross_gehalt"), 480.0), (crate::inhalt::t("ui.pages.vertrag_bis_2"), 640.0), (crate::inhalt::t("ui.wort.gross_berater"), 780.0)]);
    let vis = ((area.h - 36.0) / 42.0) as usize;
    let start = scroll_rows(ui, v, area, sq.len(), vis);
    for (k, &p) in sq.iter().skip(start).take(vis).enumerate() {
        let pl = c.world.players[p].clone();
        let r = Rect::new(area.x, area.y + 34.0 + k as f32 * 42.0, area.w - 14.0, 42.0);
        let cy = r.y + 27.0;
        spieler_zeile_kopf(ui, v, c, p, r);
        ui.text(&format!("{}", pl.age), r.x + 336.0, cy, 17.0, Theme::text());
        staerke_schmal(ui, c, p, r.x + 420.0, cy - 6.0, 36.0);
        ui.text(&crate::world::lohn(pl.wage), r.x + 480.0, cy, 17.0, Theme::text());
        ui.text(&format!("{}", date::START_YEAR as u32 + pl.contract_end + 1), r.x + 640.0, cy, 17.0, if pl.contract_end <= c.world.season { Theme::achtung() } else { Theme::text() });
        ui.text(personas_t()[pl.persona as usize], r.x + 780.0, cy, 16.0, Theme::text2());
        if ui.button(Rect::new(r.x + r.w - 300.0, r.y + 6.0, 140.0, 30.0), crate::inhalt::t("ui.pages.verlaengern"), false) {
            match c.open_neg(p) { Ok(i) => v.modal = Modal::Neg(i), Err(e) => v.toast(&e, false) }
        }
        if ui.button(Rect::new(r.x + r.w - 150.0, r.y + 6.0, 140.0, 30.0), if pl.listed { crate::inhalt::t("ui.pages.von_liste") } else { crate::inhalt::t("gl.chip.transferliste") }, pl.listed) { c.wieder_verkaeuflich(p); c.world.players[p].listed = !pl.listed; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// A typed amount counts to the euro: the club's demand is a deal, an own odd figure is signed as typed, the limits hold.
    #[test]
    fn getippter_betrag_gilt_genau() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        (c.transfer_budget, c.world.clubs[0].balance) = (1e9, 1e9); // the cash has to be there too (kaufsperre.rs)
        c.verhandlungstempo = 0;
        let other = (1..c.world.clubs.len()).find(|&k| c.world.clubs[k].squad.len() > 22).unwrap();
        let (mut gegen, mut krumm) = (0, 0);
        for p in c.world.clubs[other].squad.clone() {
            let Ok(i) = c.open_neg(p) else { continue };
            c.negs[i].fee = c.negs[i].ask * 0.9;
            c.submit_neg(i);
            if c.negs[i].stage != 0 || c.negs[i].state != NegState::Counter { continue; }
            let f = c.negs[i].counter;
            if f > 0.0 && gegen < 3 {
                betrag_setzen(&mut c, i, Regler::Abloese, &money(f)).unwrap();
                assert_eq!(c.negs[i].fee, f);
                c.submit_neg(i);
                assert_eq!((c.negs[i].stage, c.negs[i].fee), (1, f), "the demand met is a deal");
                // the wage in the second step, far over the demand and odd
                let lohn = (c.negs[i].need * 1.5).round() + 1.0;
                betrag_setzen(&mut c, i, Regler::Gehalt, &if crate::world::geldanzeige().woche { format!("{}", lohn / 52.0) } else { format!("{lohn}") }).unwrap();
                assert!((c.negs[i].wage - lohn).abs() < 1.0);
                gegen += 1;
            } else if krumm < 3 {
                let x = (c.negs[i].ask * 1.6).round() + 7.0;
                betrag_setzen(&mut c, i, Regler::Abloese, &format!("{x}")).unwrap();
                c.submit_neg(i);
                assert_eq!((c.negs[i].stage, c.negs[i].fee), (1, x), "signed as typed");
                krumm += 1;
            }
        }
        assert!(gegen > 0 && krumm > 0, "{gegen} {krumm}");
        // out of range: the nearest limit, with a word; nonsense changes nothing
        let dritter = (1..c.world.clubs.len()).find(|&k| k != other && c.world.clubs[k].squad.len() > 15).unwrap();
        let p = c.world.clubs[dritter].squad[0];
        let i = c.neg_anlegen(p);
        let ask = c.negs[i].ask;
        for s in ["900bn", "abc"] {
            assert!(betrag_setzen(&mut c, i, Regler::Abloese, s).is_err());
            assert!((c.negs[i].fee - ask * 2.0).abs() < 1.0, "{} {ask}", c.negs[i].fee);
        }
    }
    /// A signed renewal has no fee and no swap: "Transfer fee" stood over it.
    #[test]
    fn verlaengerung_ohne_abloese() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let i = c.neg_anlegen(c.squad()[3]);
        assert!(c.negs[i].renew);
        for stage in [1, 2] {
            c.negs[i].stage = stage;
            assert!(!zeilen(&c.negs[i], false).iter().any(|z| matches!(z, Zeile::Kopf(k, _) if *k == "ui.vh.abschnitt.abloese")), "stage {stage}");
        }
    }
}
