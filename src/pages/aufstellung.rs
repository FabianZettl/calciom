use super::*;

/// Strength of a player on a spot as a small badge (mysteini 02.12.: pick a player, see who fits where): the colour of
/// the value, framed green when it beats the strength on that spot now, red when it falls short.
fn wert_marke(ui: &Ui, cx: f32, cy: f32, wert: f32, jetzt: f32) {
    let r = Rect::new(cx - 18.0, cy - 10.0, 36.0, 20.0);
    // the colour says the difference to the strength on that spot now (mysteini 02.12.): yellow the same, orange 1-4
    // weaker, red 5 or more weaker, light green 1-4 stronger, dark green 5 or more stronger; white figures
    let d = wert.round() - jetzt.round();
    let farbe = if d <= -5.0 { hex(0xc62828) } else if d < 0.0 { hex(0xe0761c) } else if d == 0.0 { hex(0xc9a000) } else if d < 5.0 { hex(0x43a047) } else { hex(0x1b5e20) };
    rrect(r.x, r.y, r.w, r.h, 4.0, farbe);
    ui.text_center(&format!("{wert:.0}"), cx, cy + 5.0, 14.0, hex(0xffffff));
}

pub(super) fn aufstellung(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // the line-up first, it is opened most (Fabian 01.12.); then style, instructions and FL27, set pieces (roles sit on the cards);
    // the opponent has his own tab in the head
    tabs(ui, v, &[crate::inhalt::t("aktion.aufstellung"), crate::inhalt::t("ui.stil.reiter"), crate::inhalt::t("ui.anw.reiter"), crate::inhalt::t("ui.pages.standards_und_vorlagen")]);
    if v.tab != 0 { v.auswahl = None; }
    match v.tab { 1 => { stil_seite(ui, c); return; } 2 => { fl27_taktik_seite(ui, c); return; } 3 => { standards_seite(ui, v, c); return; } _ => {} }
    // left: Meine Taktik
    let lt = Rect::new(x0() + 4.0, seite_oben(), 280.0, hoehe() - seite_oben() - 16.0);
    ui.card(lt);
    ui.title(crate::inhalt::t("tk.kompakt.meine"), lt.x + 14.0, lt.y + 30.0, 22.0, Theme::text());
    ui.text(crate::inhalt::t("ui.pages.gilt_fuer_alle_phasen"), lt.x + 14.0, lt.y + 50.0, 14.0, Theme::text2());
    let mut y = lt.y + 66.0;
    ui.text_semi(crate::inhalt::t("ui.wort.gross_formation"), lt.x + 14.0, y + 10.0, 14.0, Theme::text2());
    if let Some(f) = ui.segment(Rect::new(lt.x + 10.0, y + 18.0, lt.w - 20.0, 30.0), &FORMATIONS, c.formation) {
        c.formation = f;
        c.frei.clear();
        c.auto_lineup();
        c.world.clubs[c.own].fam = (c.world.clubs[c.own].fam - 2.5).max(0.0);
    }
    y += 58.0;
    // the style (chosen on the Style tab) and its fine-tuning: nine sliders in football words, four switches; every change
    // is translated at once into the game's values (tab "Instructions & FL27")
    let mut neu = false;
    if !c.t9.aktiv { c.t9 = crate::taktik9::Taktik9::aus_tactic(&c.tactic); neu = true; }
    ui.text_semi(crate::inhalt::t("ui.stil.feinschliff"), lt.x + 14.0, y + 10.0, 14.0, Theme::text2());
    let idee = crate::inhalt::t(&format!("ui.t9.idee.{}", crate::taktik9::IDEEN[(c.t9.idee as usize).min(crate::taktik9::FREI)]));
    let idee = if c.t9.angepasst { crate::tf!("ui.t9.angepasst", idee) } else { idee.to_string() };
    if ui.button(Rect::new(lt.x + 10.0, y + 18.0, lt.w - 20.0, 28.0), &ui.fit(&idee, 14.0, lt.w - 40.0), false) { v.tab = 1; }
    y += 54.0;
    // the sliders by phase of play (Fabian 29.11.): build-up and progression, final third, pressing, block
    for (k, name) in crate::taktik9::REGLER.iter().enumerate() {
        if let Some(ph) = [(0, "aufbau"), (3, "drittel"), (5, "pressing"), (7, "block")].iter().find(|x| x.0 == k).map(|x| x.1) { // roh
            ui.text_semi(crate::inhalt::t(&format!("ui.phase.{ph}")), lt.x + 14.0, y + 12.0, 11.0, Theme::gedaempft());
            y += 14.0;
        }
        let val = c.t9.regler[k];
        ui.text(crate::inhalt::t(&format!("ui.t9.r.{name}")), lt.x + 14.0, y + 12.0, 13.0, Theme::text());
        ui.text_right(&ui.fit(crate::inhalt::t(&format!("ui.t9.r.{name}.{val}")), 12.0, lt.w * 0.5), lt.x + lt.w - 14.0, y + 12.0, 12.0, Theme::akzent());
        if let Some(nv) = ui.slider(Rect::new(lt.x + 14.0, y + 18.0, lt.w - 28.0, 12.0), val as i32, 1, 5) { c.t9.regler[k] = nv as u8; c.t9.angepasst = true; neu = true; }
        y += 26.0;
        // the final third also chooses crosses or cut-backs (simulation only)
        if *name == "freiheit" { // roh
            let fl = c.t9.flanken.clamp(1, 5);
            ui.text(crate::inhalt::t("ui.t9.r.flanken"), lt.x + 14.0, y + 12.0, 13.0, Theme::text());
            ui.text_right(&ui.fit(crate::inhalt::t(&format!("ui.t9.flanken.{fl}")), 12.0, lt.w * 0.5), lt.x + lt.w - 14.0, y + 12.0, 12.0, Theme::akzent());
            if let Some(nv) = ui.slider(Rect::new(lt.x + 14.0, y + 18.0, lt.w - 28.0, 12.0), fl as i32, 1, 5) { c.t9.flanken = nv as u8; c.t9.angepasst = true; }
            y += 26.0;
        }
    }
    let sw = (lt.w - 34.0) / 2.0;
    for (k, name) in crate::taktik9::SCHALTER.iter().enumerate() {
        let br = Rect::new(lt.x + 14.0 + (k % 2) as f32 * (sw + 6.0), y + 4.0 + (k / 2) as f32 * 32.0, sw, 28.0);
        if ui.button(br, &ui.fit(crate::inhalt::t(&format!("ui.t9.s.{name}")), 12.0, sw - 8.0), c.t9.schalter[k]) { c.t9.schalter[k] = !c.t9.schalter[k]; if k == 0 && c.t9.schalter[0] { c.t9.ordnen = false; } c.t9.angepasst = true; neu = true; }
    }
    y += 74.0;
    if neu { c.taktik9_anwenden(); }
    let fam = c.club().fam;
    // how well the team knows the system (the playing idea itself is chosen above)
    ui.text(&crate::tf!("ui.pages.eingespielt", format!("{:.0}", fam)), lt.x + 14.0, y + 16.0, 14.0, Theme::text());
    ui.bar(lt.x + 14.0, y + 24.0, lt.w - 28.0, 6.0, fam / 100.0, Theme::akzent());
    // middle: pitch
    let mid_x = lt.x + lt.w + 14.0;
    let mw = 560.0;
    let xi = c.current_xi();
    let st = c.team_strength();
    ui.title(crate::inhalt::t("aufstellung.startelf"), mid_x, seite_oben() + 22.0, 22.0, Theme::text());
    ui.text_semi(&crate::tf!("ui.pages.staerke_2", format!("{:.0}", st)), mid_x + 90.0, seite_oben() + 22.0, 18.0, Theme::gut());
    let mut co = c.co_lineup;
    if ui.button(Rect::new(mid_x + mw - 210.0, seite_oben() + 2.0, 210.0, 30.0), if co { crate::inhalt::t("ui.pages.co_trainer_stellt_auf") } else { crate::inhalt::t("ui.pages.co_trainer_stellt_auf_2") }, co) { co = !co; c.co_lineup = co; if co { c.auto_lineup(); } }
    let pitch = Rect::new(mid_x, seite_oben() + 40.0, mw, hoehe() - seite_oben() - 126.0);
    // the co-trainer's criteria, freely combined (Fabian 23.11.): a click toggles one, the line-up follows at once
    {
        let cw = (mw - 6.0 * 6.0) / 7.0;
        let y = pitch.y + pitch.h + 52.0;
        for b in 0..7u8 {
            let an = c.aufstellung_kriterien & (1 << b) != 0;
            if ui.button(Rect::new(mid_x + b as f32 * (cw + 6.0), y, cw, 28.0), &ui.fit(crate::inhalt::t(&format!("ui.kriterium.{b}")), 13.0, cw - 8.0), an) {
                let neu = c.aufstellung_kriterien ^ (1 << b);
                c.aufstellung_kriterien = if neu == 0 { 1 } else { neu };
                c.auto_lineup();
            }
        }
    }
    rrect(pitch.x, pitch.y, pitch.w, pitch.h, 8.0, hex(0x1E5A35));
    ui.rahmen(pitch);
    for i in 0..8 { if i % 2 == 0 { draw_rectangle(pitch.x + 6.0, pitch.y + 6.0 + i as f32 * (pitch.h - 12.0) / 8.0, pitch.w - 12.0, (pitch.h - 12.0) / 8.0, hex(0x226440)); } }
    let lc = Color::new(1.0, 1.0, 1.0, 0.35);
    draw_rectangle_lines(pitch.x + 6.0, pitch.y + 6.0, pitch.w - 12.0, pitch.h - 12.0, 2.0, lc);
    draw_line(pitch.x + 6.0, pitch.y + pitch.h / 2.0, pitch.x + pitch.w - 6.0, pitch.y + pitch.h / 2.0, 2.0, lc);
    draw_circle_lines(pitch.x + pitch.w / 2.0, pitch.y + pitch.h / 2.0, 60.0, 2.0, lc);
    draw_rectangle_lines(pitch.x + pitch.w / 2.0 - 120.0, pitch.y + 6.0, 240.0, 80.0, 2.0, lc);
    draw_rectangle_lines(pitch.x + pitch.w / 2.0 - 120.0, pitch.y + pitch.h - 86.0, 240.0, 80.0, 2.0, lc);
    // which formation the pitch shows: kick-off (editable), with the ball, against the ball (read only)
    // team shape in four views (Fabian 29.11.): combined (kick-off, editable), with the ball, against the ball, and both:
    // the cards stand where they are with the ball, a line runs to their spot without it
    let beide = v.taktik_ansicht >= 3;
    let ansicht = if beide { 1 } else { v.taktik_ansicht };
    let spots = c.satz_spots(ansicht);
    let alt_slots = (ansicht > 0).then(|| c.satz_slots(ansicht));
    if let Some(i) = ui.segment(Rect::new(pitch.x + 10.0, pitch.y + 8.0, 440.0, 26.0), &[crate::inhalt::t("ui.taktik.kombiniert"), crate::inhalt::t("ui.taktik.mit_ball"), crate::inhalt::t("ui.taktik.gegen_ball"), crate::inhalt::t("ui.taktik.beide")], v.taktik_ansicht.min(3) as usize) { v.taktik_ansicht = i as u8; }
    if beide {
        let lage = |(sx, sy): (f32, f32)| vec2(pitch.x + 40.0 + sx * (pitch.w - 80.0), pitch.y + pitch.h - 50.0 - sy * (pitch.h - 100.0));
        for (a, b) in spots.iter().zip(c.satz_spots(2).iter()) {
            let (a, b) = (lage(*a), lage(*b));
            draw_line(a.x, a.y, b.x, b.y, 2.0, alpha(Theme::problem(), 0.7));
            draw_circle(b.x, b.y, 8.0, alpha(Theme::problem(), 0.9));
            draw_circle_lines(b.x, b.y, 8.0, 2.0, hex(0xffffff));
        }
    }
    let mut swap: Option<(usize, usize)> = None;
    // free placement (Fabian 22.11.): hold a card and drag it; a short click still picks and swaps
    let zug_ziel = |m: Vec2| (((m.x - pitch.x - 40.0) / (pitch.w - 80.0)).clamp(0.02, 0.98), ((pitch.y + pitch.h - 50.0 - m.y) / (pitch.h - 100.0)).clamp(0.12, 0.95));
    let gezogen = v.tafel_zug.filter(|(_, s)| ui.mouse.distance(*s) > 8.0);
    // drag and drop (Fabian 23.11.): a card dropped on another card swaps the two, on a bench row it swaps with that
    // player, anywhere else on the pitch it moves the spot
    let karten: Vec<Rect> = spots.iter().map(|&(sx, sy)| { let (cx, cy) = (pitch.x + 40.0 + sx * (pitch.w - 80.0), pitch.y + pitch.h - 50.0 - sy * (pitch.h - 100.0)); Rect::new(cx - 46.0, cy - 40.0, 92.0, 96.0) }).collect();
    let bank_rect = { let rx = mid_x + mw + 14.0; Rect::new(rx, seite_oben(), breite() - 18.0 - rx, hoehe() - seite_oben() - 16.0) };
    let mut auf_bank: Option<usize> = None;
    let mut bank_rein: Option<(usize, usize)> = None;   // a picked bench player and the pitch spot clicked for him
    // a click without moving opens the profile, as on the bench (mbomb5810 29.11.: the same everywhere)
    let klick = v.tafel_zug.filter(|(_, s)| is_mouse_button_released(MouseButton::Left) && ui.mouse.distance(*s) <= 8.0).map(|z| z.0);
    if let Some((i, _)) = gezogen {
        if is_mouse_button_released(MouseButton::Left) {
            if let Some(j) = karten.iter().position(|k| k.contains(ui.mouse)).filter(|&j| j != i) { swap = Some((i, j)); }
            else if bank_rect.contains(ui.mouse) { auf_bank = Some(i); }
            else if i > 0 {
                let mut f: Vec<(f32, f32)> = spots.to_vec();
                f[i] = zug_ziel(ui.mouse);
                *c.satz_frei(ansicht) = f;
                c.co_lineup = false;
            }
            v.tafel_zug = None;
            v.pick = None;
        }
    } else if is_mouse_button_released(MouseButton::Left) { v.tafel_zug = None; }
    // the role of each player on his card (Fabian 04.12., moved here from the tab "Roles & fit"): with the ball his
    // FL27 playing style, from the styles the game allows on his slot (into Player.bin with the next write); in the view
    // against the ball his role without it. The role line of the card opens the list, which takes the click first.
    let gegen = ansicht == 2;
    let rolle_von = |c: &Career, slot: &str, p: usize| -> (u8, Vec<u8>) {
        let pl = &c.world.players[p];
        let st = crate::taktik9::spielstile(slot);
        let s = if st.contains(&pl.style) || st.is_empty() { pl.style } else { st.iter().copied().max_by(|a, b| crate::wertung::stilwert(pl, *a).total_cmp(&crate::wertung::stilwert(pl, *b))).unwrap_or(0) };
        (s, st)
    };
    // the card's number, also the swap markers': with the CalcioM overall his role value on the slot plus today's change;
    // with FL27 (default) the overall FL27 itself shows for him there (user feedback 18.12.: three different numbers)
    let karte = |c: &Career, slot: &str, p: usize| -> f32 {
        let pl = &c.world.players[p];
        if crate::wertung::an() && pl.attrs.len() == 25 { (crate::wertung::rollenwert_platz(pl, slot, rolle_von(c, slot, p).0) + crate::wertung::heute(&c.world, p, slot)).clamp(1.0, 99.0) }
        else { crate::wertung::fl27(pl, slot).unwrap_or_else(|| c.world.eff(p, slot)) }
    };
    let rolle_rect = |i: usize| { let (sx, sy) = spots[i]; let (cx, cy) = (pitch.x + 40.0 + sx * (pitch.w - 80.0), pitch.y + pitch.h - 50.0 - sy * (pitch.h - 100.0)); Rect::new(cx - 44.0, cy + 23.0, 88.0, 18.0) };
    // per card: the field, the role ids ("stil:<n>" or a role without the ball) and the current one
    let mut felder: Vec<Auswahl> = vec![];
    let mut rollen_ids: Vec<(Vec<String>, String)> = vec![];
    for (i, (slot, p, _)) in xi.iter().enumerate() {
        let pl = &c.world.players[*p];
        let (ids, akt, items): (Vec<String>, String, Vec<String>) = if gegen {
            let ids: Vec<String> = crate::taktik9::rollen_ohne_ball(slot).into_iter().map(str::to_string).collect();
            let items = ids.iter().map(|r| format!("{:.1}/5  {}", crate::taktik9::rollen_sterne(pl, slot, r), rollen_name(r))).collect(); // roh
            (ids, c.rolle_platz(i, true).unwrap_or_default(), items)
        } else {
            let (s, st) = rolle_von(c, slot, *p);
            let h = crate::wertung::heute(&c.world, *p, slot);
            let items = st.iter().map(|&n| crate::tf!("ui.svg.rolle_eintrag", format!("{:.0}", (crate::wertung::rollenwert_platz(pl, slot, n) + h).clamp(1.0, 99.0)), stil_name(n))).collect();
            (st.iter().map(|n| format!("stil:{n}")).collect(), format!("stil:{s}"), items) // roh
        };
        felder.push(Auswahl { r: rolle_rect(i), titel: String::new(), items, sel: ids.iter().position(|x| *x == akt).unwrap_or(usize::MAX) });
        rollen_ids.push((ids, akt));
    }
    let liste_offen = v.auswahl.is_some();
    if let Some((f, i)) = auswahl_vorher(ui, v, &felder) {
        let id = rollen_ids[f].0[i].clone();
        match id.strip_prefix("stil:") { // roh
            Some(n) => c.world.players[xi[f].1].style = n.parse().unwrap_or(0),
            None => { c.std.rollen_ohne.retain(|x| x.0 != f); c.std.rollen_ohne.push((f, id)); }
        }
    }
    // the player whose overall is under the mouse (pitch card, bench or reserve row) for his spider card, like the role
    // line opens how his value comes about; not while a button is held (picking, dragging) or a role list is open
    let mut unter_maus: Option<(usize, Rect)> = None;
    let maus_frei = !is_mouse_button_down(MouseButton::Left) && !liste_offen;
    for (i, (slot, p, e)) in xi.iter().enumerate() {
        let (sx, sy) = spots[i];
        let mut cx = pitch.x + 40.0 + sx * (pitch.w - 80.0);
        let mut cy = pitch.y + pitch.h - 50.0 - sy * (pitch.h - 100.0);
        if gezogen.map_or(false, |g| g.0 == i) && i > 0 { cx = ui.mouse.x; cy = ui.mouse.y; }
        if is_mouse_button_pressed(MouseButton::Left) && !liste_offen && !rolle_rect(i).contains(ui.mouse) && Rect::new(cx - 46.0, cy - 40.0, 92.0, 96.0).contains(ui.mouse) { v.tafel_zug = Some((i, ui.mouse)); }
        let r = Rect::new(cx - 46.0, cy - 40.0, 92.0, 96.0);
        let pl = &c.world.players[*p];
        let sel = v.pick == Some(i);
        rrect(r.x, r.y, r.w, r.h, 6.0, if sel { alpha(Theme::akzent(), 0.35) } else { Color::new(0.07, 0.08, 0.09, 0.92) });
        if ui.hover(r) { rrect_line(r.x, r.y, r.w, r.h, 6.0, Theme::akzent()); }
        rrect(r.x + 4.0, r.y + 4.0, 22.0, 18.0, 3.0, Theme::akzent());
        ui.text_center(&format!("{}", pl.no), r.x + 15.0, r.y + 18.0, 14.0, hex(0x10141c));
        // with the CalcioM overall the same number as in the role list, live with the role; with FL27 FL27's own number
        let (stil, _) = rolle_von(c, slot, *p);
        let basis = crate::wertung::rollenwert_platz(pl, slot, stil);
        let heute = crate::wertung::heute(&c.world, *p, slot);
        let wert = karte(c, slot, *p);
        let ovr = Rect::new(r.x + r.w - 30.0, r.y + 4.0, 26.0, 18.0);
        if maus_frei && gezogen.is_none() && pl.attrs.len() == 25 && ovr.contains(ui.mouse) {
            // lit like the role line under the mouse: the accent, faint, behind it
            rrect(ovr.x - 3.0, ovr.y - 3.0, ovr.w + 6.0, ovr.h + 6.0, 4.0, alpha(Theme::akzent(), 0.25));
            unter_maus = Some((*p, r));
        }
        rrect(ovr.x, ovr.y, ovr.w, ovr.h, 3.0, Theme::stufe(wert));
        ui.text_center(&format!("{:.0}", wert), r.x + r.w - 17.0, r.y + 18.0, 14.0, hex(0x10141c));
        ui.player_photo(cx, r.y + 32.0, 14.0, pl.id, &pl.name);
        draw_circle_lines(cx, r.y + 32.0, 14.0, 2.0, Theme::akzent());
        let last = pl.name.split_whitespace().last().unwrap_or(&pl.name).to_string();
        let nm = ui.fit(&last, 15.0, 86.0);
        ui.text_center(&nm, cx, r.y + 60.0, 15.0, hex(0xffffff));
        let slot = alt_slots.map(|s| s[i]).unwrap_or(slot);
        let tag = pos_de(slot);
        // the role line: position, the role's icon and name (shortened; the mouse shows it whole and how the value comes
        // about), a warning dot when his own style is not one of this slot; a click opens the list
        let rl = Rect::new(r.x + 2.0, r.y + 63.0, r.w - 4.0, 18.0);
        let offen = v.auswahl == Some(i);
        if offen || (!gezogen.is_some() && rl.contains(ui.mouse)) { rrect(rl.x, rl.y, rl.w, rl.h, 4.0, alpha(Theme::akzent(), if offen { 0.45 } else { 0.25 })); }
        ui.text(tag, r.x + 6.0, r.y + 76.0, 12.0, if pos_penalty(&pl.pos, slot) > 0.0 { Theme::achtung() } else { Theme::teil(slot) });
        let mut tx = r.x + 6.0 + ui.measure(tag, 12.0) + 4.0;
        let name = if gegen { rollen_name(&rollen_ids[i].1) } else {
            rollen_icon(stil, tx + 7.0, r.y + 72.0, Theme::teil(slot));
            if pl.style != stil { draw_circle(tx + 13.0, r.y + 66.0, 2.5, Theme::achtung()); }
            tx += 17.0;
            stil_name(stil).to_string()
        };
        ui.text(&ui.fit(&name, 11.0, r.x + r.w - 6.0 - tx), tx, r.y + 76.0, 11.0, hex(0xe6e9ee));
        if !liste_offen && gezogen.is_none() && rl.contains(ui.mouse) { if gegen { *ui.tooltip.borrow_mut() = Some(name); } else if !crate::wertung::an() {
            // FL27: where the card's number comes from, and apart from it the simulation's strength today
            let b = if pl.attrs.len() == 25 { (crate::pesdb::ovr(&pl.attrs, crate::pesdb::pos_index(&xi[i].0)) - crate::wertung::fl27_abzug(pl, &xi[i].0)).round() } else { wert };
            let mut z = vec![crate::tf!("ui.svg.fl27_wert", format!("{wert:.0}"), format!("{b:.0}"), format!("{:+.0}", wert - b))];
            if crate::world::form_zuschlag(pl) != 0.0 { z.push(crate::world::zuschlag_erklaerung(pl)); }
            z.push(crate::tf!("ui.svg.matchstaerke", format!("{:.0}", e), format!("{:.0}", pl.fit), format!("{:.0}", pl.morale)));
            *ui.tooltip.borrow_mut() = Some(z.join("\n"));
        } else {
            rechnung(ui, pl, stil);
            if let Some(r) = ui.rechnung.borrow_mut().as_mut() {
                r.wert = (basis + heute).clamp(1.0, 99.0);
                let z = crate::tf!("ui.svg.heute", format!("{basis:.0}"), format!("{heute:+.0}"));
                r.hinweis = Some(match r.hinweis.take() { Some(x) => format!("{z} · {x}"), None => z }); // roh
            }
        } }
        // fitness, morale and form of the last five (Fabian 23.11.)
        ui.text(&format!("{:.0}%", pl.fit), r.x + 6.0, r.y + 89.0, 11.0, if pl.fit > 75.0 { Theme::gut() } else if pl.fit > 60.0 { Theme::achtung() } else { Theme::problem() });
        ui.smiley(cx, r.y + 85.0, 6.0, pl.morale);
        if let Some(f) = form5(pl) { ui.text_right(&format!("{f:.1}"), r.x + r.w - 6.0, r.y + 89.0, 11.0, Theme::note(f)); }
        draw_rectangle(r.x + 8.0, r.y + r.h - 4.0, (r.w - 16.0) * pl.fit / 100.0, 2.0, if pl.fit > 75.0 { Theme::gut() } else { Theme::achtung() });
        // a click picks (again: unpick), the right button opens the profile (mysteini 02.12.)
        // a click on a second player swaps the two (mysteini 02.12.): two pitch players, or the picked bench player comes on here
        if klick == Some(i) && r.contains(ui.mouse) {
            match (v.pick, v.bank_wahl) {
                (Some(a), _) if a == i => v.pick = None,
                (Some(a), _) => { swap = Some((a, i)); v.pick = None; }
                (None, Some(q)) => { bank_rein = Some((q, i)); v.bank_wahl = None; }
                _ => v.pick = Some(i),
            }
        }
        if is_mouse_button_pressed(MouseButton::Right) && r.contains(ui.mouse) { v.modal = Modal::Player(*p); }
        // a picked bench/reserve player: his strength on this spot; a picked pitch player: this one's strength on his spot
        if let Some(q) = v.bank_wahl { wert_marke(ui, cx, r.y - 8.0, karte(c, slot, q), wert); }
        if let Some(k) = v.pick.filter(|&k| k != i && k < xi.len()) {
            let ks = alt_slots.map(|s| s[k]).unwrap_or(xi[k].0.as_str());
            wert_marke(ui, cx, r.y - 8.0, karte(c, ks, *p), karte(c, &xi[k].0, xi[k].1));
        }
    }
    if c.frei.len() == 11 && ui.button(Rect::new(pitch.x + pitch.w - 200.0, pitch.y + 10.0, 190.0, 28.0), crate::inhalt::t("ui.taktik.frei_zurueck"), false) { c.frei.clear(); c.auto_lineup(); }
    ui.text(&crate::tf!("ui.pages.abwehrlinie_kompaktheit_pressing", c.tactic.linie, c.tactic.kompakt, if c.tactic.breite == 0 { crate::inhalt::t("ui.wort.breit") } else { crate::inhalt::t("ui.wort.eng") }, if c.tactic.pressing == 0 { crate::inhalt::t("ui.wort.hart") } else { crate::inhalt::t("ui.wort.ruhig") }), mid_x + 8.0, pitch.y + pitch.h + 22.0, 15.0, Theme::text2());
    ui.text(&ui.fit(crate::inhalt::t("ui.taktik.frei_hinweis"), 13.0, mw - 16.0), mid_x + 8.0, pitch.y + pitch.h + 42.0, 13.0, Theme::gedaempft());
    let mut cur: Vec<usize> = xi.iter().map(|x| x.1).collect();
    if let Some((a, b)) = swap { cur.swap(a, b); c.xi = cur.clone(); c.co_lineup = false; }
    // a bench player dropped on a card (or picked, then the card clicked) comes in for that player
    let bank_gezogen = v.bank_zug.filter(|(_, s)| ui.mouse.distance(*s) > 8.0);
    if is_mouse_button_released(MouseButton::Left) {
        let rein = bank_gezogen.and_then(|(p, _)| karten.iter().position(|k| k.contains(ui.mouse)).map(|j| (p, j))).or(bank_rein);
        if let Some((p, j)) = rein {
            {
                if j < cur.len() && c.world.verfuegbar(p) {
                    // the one coming off takes the bench place of the one coming on
                    let mut bank = c.bank_fuer(&cur);
                    if let Some(b) = bank.iter_mut().find(|b| **b == p) { *b = cur[j]; c.bank = bank; }
                    cur[j] = p; c.xi = cur.clone(); c.co_lineup = false;
                }
            }
        }
    }
    // right: bench and co-trainer
    let rx = mid_x + mw + 14.0;
    let rw = breite() - 18.0 - rx;
    let rr = Rect::new(rx, seite_oben(), rw, hoehe() - seite_oben() - 16.0);
    ui.card(rr);
    ui.title(crate::inhalt::t("ui.pages.bank_und_reserve"), rr.x + 12.0, rr.y + 28.0, 20.0, Theme::text());
    // bench and reserve apart, each by keeper, defence, midfield and attack, as cards like on the pitch (Fabian 24.11.):
    // the bench is the best available keeper and the best others up to the matchday bench size, the reserve the rest
    // the bench is the coach's (dragged there) or else the best available; the reserve the rest
    let others: Vec<usize> = c.squad().into_iter().filter(|p| !cur.contains(p)).collect();
    let bank = c.bank_fuer(&cur);
    let bank_vorher = bank.clone();
    let reserve: Vec<usize> = others.iter().copied().filter(|p| !bank.contains(p)).collect();
    let ordnen = |v: &mut Vec<usize>| v.sort_by(|a, b| { let (p, q) = (&c.world.players[*a], &c.world.players[*b]); crate::world::part_of(&p.pos).cmp(&crate::world::part_of(&q.pos)).then(q.ovr.partial_cmp(&p.ovr).unwrap()) });
    let (mut bank, mut reserve) = (bank, reserve);
    ordnen(&mut bank); ordnen(&mut reserve);
    // bench and reserve as one-line rows (mysteini 02.12.): big cards meant scrolling down while dragging to reach the
    // reserve; rows keep the whole squad in view. Sorted by part of the pitch; the position tag carries its colour.
    enum Zeile { Titel(String), Spieler(usize) }
    let mut zeilen: Vec<Zeile> = vec![];
    for (titel, liste) in [(crate::tf!("ui.taktik.bank", bank.len()), &bank), (crate::tf!("ui.taktik.reserve", reserve.len()), &reserve)] {
        zeilen.push(Zeile::Titel(titel));
        for &p in liste.iter() { zeilen.push(Zeile::Spieler(p)); }
    }
    let liste = Rect::new(rr.x, rr.y + 44.0, rr.w, rr.h - 230.0 - 50.0);
    // rows grow into free room (a short squad left half the card empty), 24 to 30 high
    let zh = ((liste.h - 56.0) / (zeilen.len() - 2).max(1) as f32 - 2.0).clamp(24.0, 30.0);
    // the widest position tag sets where photo and name start (DMF / AMF at 130 % text ran into the photo)
    let tag_w = zeilen.iter().filter_map(|z| if let Zeile::Spieler(p) = z { Some(ui.measure(pos_de(&c.world.players[*p].pos), 12.0)) } else { None }).fold(16.0f32, f32::max);
    let hoehe_von = |z: &Zeile| match z { Zeile::Titel(_) => 28.0, Zeile::Spieler(_) => zh + 2.0 };
    let gesamt: f32 = zeilen.iter().map(hoehe_von).sum();
    // while dragging (a pitch card or a bench row), the list scrolls by itself at its top and bottom edge
    if (bank_gezogen.is_some() || gezogen.is_some()) && ui.mouse.x >= liste.x && ui.mouse.x <= liste.x + liste.w {
        let key = (liste.x as i32, liste.y as i32);
        let s = v.scrolls.get(&key).copied().unwrap_or(0.0);
        let rand = 32.0;
        let tempo = if (get_time() * 30.0) as i64 % 2 == 0 { 1.0 } else { 0.0 };
        if ui.mouse.y >= liste.y - 6.0 && ui.mouse.y < liste.y + rand { v.scrolls.insert(key, (s - tempo).max(0.0)); }
        else if ui.mouse.y > liste.y + liste.h - rand && ui.mouse.y <= liste.y + liste.h + 6.0 { v.scrolls.insert(key, s + tempo); }
    }
    let start = scroll_schritt(ui, v, liste, (gesamt / 10.0).ceil() as usize, (liste.h / 10.0) as usize, 6.0) as f32 * 10.0;
    let mut yy = liste.y - start;
    let mut auf_zeile = false;
    // a picked pitch player: every bench/reserve row shows its strength on his spot (mysteini 02.12.)
    let wahl_spot: Option<(&str, f32)> = v.pick.filter(|&k| k < xi.len()).map(|k| (alt_slots.map(|s| s[k]).unwrap_or(xi[k].0.as_str()), karte(c, &xi[k].0, xi[k].1)));
    for z in &zeilen {
        let h = hoehe_von(z);
        let sichtbar = yy >= liste.y - 2.0 && yy + h <= liste.y + liste.h + 2.0;
        match z {
            Zeile::Titel(t) if sichtbar => { ui.text_semi(t, rr.x + 12.0, yy + 20.0, 15.0, Theme::akzent()); }
            Zeile::Spieler(p) if sichtbar => {
                let p = *p;
                let pl = &c.world.players[p];
                let r = Rect::new(rr.x + 12.0, yy, rr.w - 36.0, zh);
                let gewaehlt = v.bank_wahl == Some(p);
                rrect(r.x, r.y, r.w, r.h, 4.0, if gewaehlt { alpha(Theme::akzent(), 0.35) } else { Color::new(0.07, 0.08, 0.09, 0.92) });
                if ui.hover(r) || bank_gezogen.is_some_and(|(q, _)| q != p) && r.contains(ui.mouse) { rrect_line(r.x, r.y, r.w, r.h, 4.0, Theme::akzent()); }
                let my = r.y + r.h / 2.0;
                draw_rectangle(r.x, r.y + 3.0, 3.0, r.h - 6.0, Theme::teil(&pl.pos));
                ui.text(pos_de(&pl.pos), r.x + 8.0, my + 5.0, 12.0, Theme::teil(&pl.pos));
                let foto_x = r.x + 12.0 + tag_w + zh * 0.38;
                ui.player_photo(foto_x, my, zh * 0.38, pl.id, &pl.name);
                let name_x = foto_x + zh * 0.38 + 5.0;
                // fixed columns from the right (ban, morale, fitness, form or the value on the picked spot, strength);
                // the name takes the rest, the surname alone when the full name does not fit (Fabian 15.12.: only "…")
                let rechts = 128.0;
                let platz = r.x + r.w - rechts - 4.0 - name_x;
                let nm = if ui.measure(&pl.name, 14.0) <= platz { pl.name.clone() } else { ui.fit(pl.name.split_whitespace().last().unwrap_or(&pl.name), 14.0, platz) };
                super::kader::sperr_karte(ui, c, p, Rect::new(r.x + r.w - rechts, my - 7.0, 10.0, 14.0));
                ui.text(&nm, name_x, my + 5.0, 14.0, if c.world.verfuegbar(p) { hex(0xffffff) } else { Theme::problem() });
                ui.smiley(r.x + r.w - 110.0, my, 5.0, pl.morale);
                ui.text_right(&format!("{:.0}%", pl.fit), r.x + r.w - 76.0, my + 4.0, 11.0, if pl.fit > 75.0 { Theme::gut() } else if pl.fit > 60.0 { Theme::achtung() } else { Theme::problem() });
                if let Some((spot, jetzt)) = wahl_spot { wert_marke(ui, r.x + r.w - 55.0, my, karte(c, spot, p), jetzt); }
                else if let Some(f) = form5(pl) { ui.text_right(&format!("{f:.1}"), r.x + r.w - 40.0, my + 4.0, 11.0, Theme::note(f)); }
                else { ui.text_right("–", r.x + r.w - 40.0, my + 4.0, 11.0, Theme::gedaempft()); } // roh
                let ovr = Rect::new(r.x + r.w - 32.0, r.y + 3.0, 28.0, r.h - 6.0);
                if maus_frei && bank_gezogen.is_none() && pl.attrs.len() == 25 && ovr.contains(ui.mouse) {
                    rrect(ovr.x - 3.0, ovr.y - 3.0, ovr.w + 6.0, ovr.h + 6.0, 4.0, alpha(Theme::akzent(), 0.25));
                    unter_maus = Some((p, r));
                }
                rrect(ovr.x, ovr.y, ovr.w, ovr.h, 3.0, Theme::stufe(crate::wertung::anzeige(pl)));
                ui.text_center(&format!("{:.0}", crate::wertung::anzeige(pl)), r.x + r.w - 18.0, my + 5.0, 13.0, hex(0x10141c));
                if let Some(i) = auf_bank.filter(|_| r.contains(ui.mouse)) {
                    if i < cur.len() && c.world.verfuegbar(p) {
                        let mut nb = bank_vorher.clone();
                        if let Some(b) = nb.iter_mut().find(|b| **b == p) { *b = cur[i]; c.bank = nb; }
                        cur[i] = p; c.xi = cur.clone(); c.co_lineup = false;
                    }
                }
                // a bench player dropped on a reserve row (or the other way round) swaps the two (mbomb5810 29.11.)
                if let Some((q, _)) = bank_gezogen.filter(|(q, _)| *q != p && is_mouse_button_released(MouseButton::Left) && r.contains(ui.mouse)) {
                    let (raus, rein) = if bank_vorher.contains(&q) { (q, p) } else { (p, q) };
                    if bank_vorher.contains(&raus) && !bank_vorher.contains(&rein) && c.world.verfuegbar(rein) {
                        c.bank = bank_vorher.iter().map(|&b| if b == raus { rein } else { b }).collect();
                    }
                }
                if ui.hit(r) { v.bank_zug = Some((p, ui.mouse)); }
                // a click without moving picks this player (again: unpick), the right button opens the profile (mysteini 02.12.)
                if r.contains(ui.mouse) { auf_zeile = true; }
                if is_mouse_button_released(MouseButton::Left) && bank_gezogen.is_none() && v.bank_zug.map_or(false, |b| b.0 == p) && r.contains(ui.mouse) {
                    let verfuegbar = c.world.verfuegbar(p);
                    if gewaehlt { v.bank_wahl = None; }
                    else if let Some(a) = v.pick {
                        // a picked pitch player and a click on this row: this one comes on for him
                        if a < cur.len() && verfuegbar {
                            let mut nb = bank_vorher.clone();
                            if let Some(b) = nb.iter_mut().find(|b| **b == p) { *b = cur[a]; c.bank = nb; }
                            cur[a] = p; c.xi = cur.clone(); c.co_lineup = false;
                        }
                        v.pick = None;
                    } else if let Some(q) = v.bank_wahl {
                        // bench and reserve swap places; two of the same list: the pick moves on
                        let (raus, rein) = if bank_vorher.contains(&q) { (q, p) } else { (p, q) };
                        if bank_vorher.contains(&raus) && !bank_vorher.contains(&rein) && c.world.verfuegbar(rein) {
                            c.bank = bank_vorher.iter().map(|&b| if b == raus { rein } else { b }).collect();
                            v.bank_wahl = None;
                        } else { v.bank_wahl = Some(p); }
                    } else { v.bank_wahl = Some(p); }
                }
                if is_mouse_button_pressed(MouseButton::Right) && r.contains(ui.mouse) { v.modal = Modal::Player(p); }
            }
            _ => {}
        }
        yy += h;
    }
    // a click on empty ground (no card, no row, no drag) drops the pick (mysteini 02.12.)
    if is_mouse_button_released(MouseButton::Left) && gezogen.is_none() && bank_gezogen.is_none() && !auf_zeile && !karten.iter().any(|k| k.contains(ui.mouse)) {
        v.pick = None; v.bank_wahl = None;
    }
    // after a drop (a swap or a move) the pick is gone: the badges would show the old line-up
    if is_mouse_button_released(MouseButton::Left) && (bank_gezogen.is_some() || gezogen.is_some()) { v.pick = None; v.bank_wahl = None; }
    // a picked bench player who has gone onto the pitch is no longer on the list
    if v.bank_wahl.is_some_and(|q| c.xi.contains(&q)) { v.bank_wahl = None; }
    if is_mouse_button_released(MouseButton::Left) { v.bank_zug = None; }
    // a pitch card dragged off the pitch (onto the bench list) is drawn on top as a name tag, not behind the list
    if let Some((i, _)) = gezogen.filter(|g| g.0 < xi.len() && !pitch.contains(ui.mouse)) {
        let pl = &c.world.players[xi[i].1];
        let g = Rect::new(ui.mouse.x - 70.0, ui.mouse.y - 16.0, 140.0, 32.0);
        rrect(g.x, g.y, g.w, g.h, 6.0, alpha(Theme::akzent(), 0.9));
        ui.player_photo(g.x + 16.0, g.y + 16.0, 11.0, pl.id, &pl.name);
        let nm = ui.fit(pl.name.split_whitespace().last().unwrap_or(&pl.name), 14.0, g.w - 40.0);
        ui.text(&nm, g.x + 32.0, g.y + 21.0, 14.0, Theme::auf_akzent());
    }
    // the dragged bench player follows the mouse
    if let Some((p, _)) = bank_gezogen {
        let pl = &c.world.players[p];
        let g = Rect::new(ui.mouse.x - 70.0, ui.mouse.y - 16.0, 140.0, 32.0);
        rrect(g.x, g.y, g.w, g.h, 6.0, alpha(Theme::akzent(), 0.9));
        ui.player_photo(g.x + 16.0, g.y + 16.0, 11.0, pl.id, &pl.name);
        let nm = ui.fit(pl.name.split_whitespace().last().unwrap_or(&pl.name), 14.0, g.w - 40.0);
        ui.text(&nm, g.x + 32.0, g.y + 21.0, 14.0, Theme::auf_akzent());
    }
    let cy = rr.y + rr.h - 230.0;
    draw_rectangle(rr.x + 10.0, cy, rr.w - 20.0, 1.0, Theme::kontur());
    if let Some(k) = v.pick.filter(|&k| k < xi.len()) {
        // a picked card: who fits this slot (moved here from the tab "Roles & fit"), by the stars of both its roles;
        // a click puts him there
        let slot = xi[k].0.clone();
        let (ip, oop) = (c.rolle_platz(k, false).unwrap_or_default(), c.rolle_platz(k, true).unwrap_or_default());
        ui.text_semi(&ui.fit(&format!("{} · {} / {}", crate::inhalt::t("ui.eignung.liste"), rollen_name(&ip), rollen_name(&oop)), 14.0, rr.w - 24.0), rr.x + 12.0, cy + 24.0, 14.0, Theme::akzent());
        let mut wer: Vec<(usize, f32)> = c.squad().into_iter().map(|p| { let pl = &c.world.players[p]; (p, (crate::taktik9::rollen_sterne(pl, &slot, &ip) + crate::taktik9::rollen_sterne(pl, &slot, &oop)) / 2.0) }).collect();
        wer.sort_by(|a, b| b.1.total_cmp(&a.1).then(c.world.players[b.0].ovr.total_cmp(&c.world.players[a.0].ovr)));
        let im_platz = xi[k].1;
        // his own instruction in this slot (held position, gets forward, stays back, presses)
        let id = c.world.players[im_platz].id;
        let anw = c.std.anweisungen.iter().find(|x| x.0 == id).map(|x| x.1).unwrap_or(0);
        if let Some(i) = ui.segment(Rect::new(rr.x + 10.0, cy + 34.0, rr.w - 20.0, 24.0), &crate::taktik::anweisungen_t(), anw as usize) { c.std.anweisungen.retain(|x| x.0 != id); c.std.anweisungen.push((id, i as u8)); }
        let zh = 24.0;
        let platz = ((230.0 - 66.0 - 8.0) / zh) as usize;
        let lr = Rect::new(rr.x, cy + 66.0, rr.w, platz as f32 * zh);
        let start = scroll_schritt(ui, v, lr, wer.len(), platz, zh);
        for (z, &(p, st)) in wer.iter().skip(start).take(platz).enumerate() {
            let r = Rect::new(rr.x + 8.0, lr.y + z as f32 * zh, rr.w - 16.0, zh - 2.0);
            let pl = &c.world.players[p];
            rrect(r.x, r.y, r.w, r.h, 5.0, if p == im_platz { alpha(Theme::akzent(), 0.22) } else if ui.hover(r) { Theme::ueberlagerung() } else { Theme::erhoehung() });
            ui.text(pos_de(&pl.pos), r.x + 8.0, r.y + 15.0, 12.0, Theme::teil(&pl.pos));
            ui.text(&ui.fit(&pl.name, 13.0, r.w - 130.0), r.x + 44.0, r.y + 15.0, 13.0, if c.world.verfuegbar(p) { Theme::text() } else { Theme::problem() });
            ui.sterne(r.x + r.w - 72.0, r.y + 10.0, st, 6.0);
            if ui.hit(r) && p != im_platz && c.world.verfuegbar(p) {
                let mut neu: Vec<usize> = xi.iter().map(|x| x.1).collect();
                if let Some(j) = neu.iter().position(|&x| x == p) { neu.swap(j, k); } else { neu[k] = p; }
                c.xi = neu;
                c.co_lineup = false;
                v.pick = None;
            }
        }
    } else {
        ui.text_semi(&crate::tf!("ui.pages.co_trainer_rat", c.co_name), rr.x + 12.0, cy + 24.0, 14.0, Theme::akzent());
        let op = c.co_opinion();
        let mut ty = cy + 46.0;
        for l in ui.wrap(&op, 15.0, rr.w - 24.0).into_iter().take(8) { ui.text(&l, rr.x + 12.0, ty, 15.0, Theme::text()); ty += 19.0; }
        if ui.button(Rect::new(rr.x + 12.0, rr.y + rr.h - 44.0, rr.w - 24.0, 34.0), crate::inhalt::t("ui.pages.vorschlag_uebernehmen"), false) { c.auto_lineup(); v.toast(crate::inhalt::t("ui.pages.aufstellung_vom_co_trainer_uebernommen"), true); }
    }
    // the picked player (a pitch card or a bench row) is compared with the one under the mouse
    let gewaehlt = v.pick.filter(|&k| k < xi.len()).map(|k| xi[k].1).or(v.bank_wahl);
    spinne_karte(ui, v, c, unter_maus, gewaehlt);
    auswahl_liste_zeichnen(ui, v, &felder);
}

/// The spider of the player whose overall is under the mouse on the tactics board, so the line-up can be chosen without
/// opening each profile: a card beside the pitch card or row (right of it when there is room, else left), with photo,
/// position and overall. With another player picked, his shape lies under it in gold for comparison.
fn spinne_karte(ui: &mut Ui, v: &View, c: &Career, unter: Option<(usize, Rect)>, gewaehlt: Option<usize>) {
    let Some((p, anker)) = unter.filter(|_| v.modal == Modal::None) else { return };
    let pl = &c.world.players[p];
    let gegen = gewaehlt.filter(|&q| q != p).map(|q| &c.world.players[q]).filter(|g| g.attrs.len() == 25 && (g.pos == crate::id("GK")) == (pl.pos == crate::id("GK")));
    let rad = 80.0;
    let kopf = if gegen.is_some() { 76.0 } else { 54.0 };
    let (w, h) = (300.0, kopf + 2.0 * rad + 64.0);
    let x = if anker.x + anker.w + 10.0 + w <= breite() - 4.0 { anker.x + anker.w + 10.0 } else { (anker.x - 10.0 - w).max(4.0) };
    let y = (anker.y + anker.h / 2.0 - h / 2.0).clamp(4.0, hoehe() - h - 4.0);
    // its own frame: texts fit to this card's edge, not to the pitch or the bench card it lies over (which cut them to "…")
    ui.rahmen(Rect::new(x, y, w, h));
    rrect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 10.0, Theme::schatten());
    rrect(x, y, w, h, 8.0, Theme::flaeche());
    rrect_line(x, y, w, h, 8.0, Theme::akzent());
    ui.player_photo(x + 26.0, y + 27.0, 16.0, pl.id, &pl.name);
    ui.text_semi(&ui.fit(&pl.name, 16.0, w - 110.0), x + 50.0, y + 25.0, 16.0, Theme::text());
    ui.text(pos_de(&pl.pos), x + 50.0, y + 43.0, 12.0, Theme::teil(&pl.pos));
    ui.pill(x + w - 30.0, y + 27.0, crate::wertung::anzeige(pl), 38.0);
    // compared: who is which colour
    if let Some(g) = gegen {
        let ly = y + 62.0;
        let halb = (w - 24.0) / 2.0;
        for (k, (wer, farbe)) in [(pl, Theme::akzent()), (g, Theme::gold())].into_iter().enumerate() {
            let lx = x + 12.0 + k as f32 * halb;
            draw_circle(lx + 5.0, ly - 4.0, 5.0, farbe);
            let nm = format!("{} {:.0}", wer.name.split_whitespace().last().unwrap_or(&wer.name), crate::wertung::anzeige(wer)); // roh
            ui.text(&ui.fit(&nm, 13.0, halb - 20.0), lx + 14.0, ly + 1.0, 13.0, Theme::text2());
        }
    }
    spinne_vergleich(ui, pl, gegen, x + w / 2.0, y + kopf + rad + 32.0, rad, true);
}

fn standards_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let r = Rect::new(x0() + 4.0, seite_oben(), cbreite() * 0.5 - 6.0, hoehe() - seite_oben() - 16.0);
    ui.card_titled(r, crate::inhalt::t("ui.pages.standards_und_kapitaen"), Theme::akzent());
    for (k, n) in [crate::inhalt::t("gb.schluessel.standard_elfmeter"), crate::inhalt::t("gb.schluessel.standard_freistoss_lang"), crate::inhalt::t("beob.stat.ecken"), crate::inhalt::t("hierarchie.rolle.kapitaen")].iter().enumerate() {
        let yy = r.y + 70.0 + k as f32 * 56.0;
        ui.text_semi(n, r.x + 14.0, yy, 18.0, Theme::text());
        let wer = c.schuetze(k as u8).map(|p| c.world.players[p].name.clone()).unwrap_or("–".into());
        ui.text(&wer, r.x + 150.0, yy, 18.0, Theme::text2());
        if ui.button(Rect::new(r.x + r.w - 140.0, yy - 20.0, 126.0, 30.0), crate::inhalt::t("ui.pages.wechseln"), false) { c.schuetze_waehlen(k as u8); }
        if k == 3 && c.std.kapitaen.is_some() && ui.button(Rect::new(r.x + r.w - 276.0, yy - 20.0, 126.0, 30.0), crate::inhalt::t("ui.pages.binde_auto"), false) { c.std.kapitaen = None; c.hierarchie(); }
    }
    // the vice: fixed by the coach or, without a choice, whoever stands highest in the dressing room and plays
    let yy = r.y + 70.0 + 4.0 * 56.0;
    ui.text_semi(crate::inhalt::t("hierarchie.rolle.vizekapitaen"), r.x + 14.0, yy, 18.0, Theme::text());
    let wer = c.std.vize.and_then(|id| c.pid(id)).map(|p| c.world.players[p].name.clone()).unwrap_or("–".into());
    ui.text(&wer, r.x + 150.0, yy, 18.0, Theme::text2());
    if ui.button(Rect::new(r.x + r.w - 140.0, yy - 20.0, 126.0, 30.0), crate::inhalt::t("ui.pages.wechseln"), false) { c.vize_waehlen(); c.hierarchie(); }
    if c.std.vize.is_some() && ui.button(Rect::new(r.x + r.w - 276.0, yy - 20.0, 126.0, 30.0), crate::inhalt::t("ui.pages.binde_auto"), false) { c.std.vize = None; c.hierarchie(); }
    ui.paragraph(crate::inhalt::t("ui.pages.ohne_eigene_wahl_uebernimmt_der"), r.x + 14.0, r.y + 370.0, 15.0, r.w - 28.0, Theme::gedaempft());
    let r2 = Rect::new(x0() + cbreite() * 0.5 + 10.0, seite_oben(), cbreite() * 0.5 - 6.0, hoehe() - seite_oben() - 16.0);
    ui.card_titled(r2, crate::inhalt::t("ui.wort.taktik_vorlagen"), Theme::gold());
    // Plan B (Taktik-Konzept 1.7): from a minute on, when the score says so, the mentality changes by itself
    let (r, py) = (r2, r2.y + 112.0 + c.std.vorlagen.len() as f32 * 46.0);
    {
        ui.text_semi(crate::inhalt::t("ui.planb.titel"), r.x + 14.0, py, 18.0, Theme::akzent());
        let an = c.plan_b.an;
        if ui.button(Rect::new(r.x + r.w - 140.0, py - 20.0, 126.0, 30.0), crate::inhalt::t(if an { "ui.planb.an" } else { "ui.planb.aus" }), an) { c.plan_b.an = !an; }
        if let Some(s) = ui.segment(Rect::new(r.x + 14.0, py + 14.0, r.w - 28.0, 28.0), &[crate::inhalt::t("ui.planb.wenn.0"), crate::inhalt::t("ui.planb.wenn.1"), crate::inhalt::t("ui.planb.wenn.2")], c.plan_b.wenn as usize) { c.plan_b.wenn = s as u8; }
        if let Some(s) = ui.segment(Rect::new(r.x + 14.0, py + 50.0, r.w - 28.0, 28.0), &[crate::inhalt::t("ui.live.ment.0"), crate::inhalt::t("ui.live.ment.1"), crate::inhalt::t("ui.live.ment.2")], (c.plan_b.mentalitaet + 1) as usize) { c.plan_b.mentalitaet = s as i8 - 1; }
        ui.text(&crate::tf!("ui.planb.ab", c.plan_b.minute), r.x + 14.0, py + 104.0, 15.0, Theme::text());
        if let Some(m) = ui.slider(Rect::new(r.x + 140.0, py + 92.0, r.w - 170.0, 16.0), c.plan_b.minute as i32, 46, 85) { c.plan_b.minute = m as u8; }
    }
    if ui.button(Rect::new(r2.x + 14.0, r2.y + 50.0, 260.0, 32.0), crate::inhalt::t("ui.pages.aktuelle_taktik_ablegen"), false) { match c.vorlage_speichern() { Ok(()) => v.toast(crate::inhalt::t("ui.pages.abgelegt"), true), Err(e) => v.toast(&e, false) } }
    let mut del = None;
    for (i, (n, _, _)) in c.std.vorlagen.clone().iter().enumerate() {
        let yy = r2.y + 110.0 + i as f32 * 46.0;
        ui.text(n, r2.x + 14.0, yy, 17.0, Theme::text());
        if ui.button(Rect::new(r2.x + r2.w - 250.0, yy - 20.0, 110.0, 30.0), crate::inhalt::t("ui.pages.laden"), false) { c.vorlage_laden(i); v.toast(crate::inhalt::t("ui.pages.taktik_geladen"), true); }
        if ui.button(Rect::new(r2.x + r2.w - 130.0, yy - 20.0, 116.0, 30.0), crate::inhalt::t("md.ui.mail.loeschen"), false) { del = Some(i); }
    }
    if let Some(i) = del { c.std.vorlagen.remove(i); }
    let yy = (r2.y + 360.0).max(r2.y + 112.0 + c.std.vorlagen.len() as f32 * 46.0 + 130.0);
    ui.text_semi(crate::inhalt::t("ui.pages.urteil_des_co_trainers"), r2.x + 14.0, yy, 16.0, Theme::akzent());
    for (k, l) in c.taktikurteil().iter().enumerate().take(4) { ui.paragraph(l, r2.x + 14.0, yy + 26.0 + k as f32 * 44.0, 15.0, r2.w - 28.0, Theme::text2()); }
}
/// "How FL27 plays it" (Konzept 2.3): every game value with its setting, the reason, and whether CalcioM writes it into
/// the game's database (Tactics.bin) or only the simulation knows it.
fn fl27_taktik_seite(ui: &mut Ui, c: &mut Career) {
    let t = crate::inhalt::t;
    let r = Rect::new(x0() + 4.0, seite_oben(), cbreite(), hoehe() - seite_oben() - 16.0);
    ui.card_titled(r, t("ui.t9.reiter"), Theme::akzent());
    ui.paragraph(t("ui.t9.erklaerung"), r.x + 14.0, r.y + 60.0, 14.0, r.w - 28.0, Theme::text2());
    let mut tac = c.tactic.clone();
    let zeilen = crate::taktik9::uebersetzen(&c.t9, &mut tac, c.zielspieler_in_elf());
    let (x1, x2, x3) = (r.x + 14.0, r.x + r.w * 0.24, r.x + r.w * 0.42);
    let mut y = r.y + 110.0;
    for (k, kopf) in [t("ui.t9.k.wert"), t("ui.t9.k.einstellung"), t("ui.t9.k.grund")].iter().enumerate() { ui.text_semi(kopf, [x1, x2, x3][k], y, 13.0, Theme::gedaempft()); }
    ui.text_semi(t("ui.t9.k.stand"), r.x + r.w - 220.0, y, 13.0, Theme::gedaempft());
    y += 14.0;
    for z in &zeilen {
        y += 34.0;
        if y > r.y + r.h - 160.0 { break; }
        rrect(r.x + 8.0, y - 22.0, r.w - 16.0, 30.0, 6.0, Theme::erhoehung());
        ui.text(t(&format!("ui.t9.n.{}", z.name)), x1, y - 2.0, 15.0, Theme::text());
        ui.text_semi(&z.wert, x2, y - 2.0, 15.0, Theme::akzent());
        ui.text(&ui.fit(&z.grund, 14.0, r.w * 0.4), x3, y - 2.0, 14.0, Theme::text2());
        // written into the game, or only in CalcioM's simulation until the research finds the field
        let (col, txt) = if z.geschrieben { (Theme::gut(), t("ui.t9.stand.geschrieben")) } else { (Theme::achtung(), t("ui.t9.stand.simulation")) };
        draw_circle(r.x + r.w - 214.0, y - 7.0, 6.0, col);
        ui.text(txt, r.x + r.w - 200.0, y - 2.0, 13.0, Theme::text2());
    }
    // what only CalcioM knows
    let nur: Vec<&str> = crate::taktik9::SCHALTER.iter().enumerate().filter(|(k, _)| c.t9.schalter[*k] && *k >= 2).map(|(_, n)| crate::inhalt::t(&format!("ui.t9.s.{n}"))).collect();
    if !nur.is_empty() { ui.text(&crate::tf!("ui.t9.nur_simulation", nur.join(", ")), r.x + 14.0, r.y + r.h - 24.0, 13.0, Theme::text2()); }
    // the advanced instructions, two in attack and two in defence (the game's list); they act in
    // CalcioM's simulation, the place in FL27's database is still unknown
    let ay = r.y + r.h - 150.0;
    ui.text_semi(t("ui.t9.anweisungen"), r.x + 14.0, ay, 14.0, Theme::akzent());
    let bw = (r.w - 28.0 - 3.0 * 12.0) / 4.0;
    for k in 0..4 {
        let liste: Vec<(u8, &str)> = if k < 2 { crate::taktik9::ANWEISUNGEN_ANGRIFF.to_vec() } else { crate::taktik9::ANWEISUNGEN_ABWEHR.to_vec() };
        let x = r.x + 14.0 + k as f32 * (bw + 12.0);
        ui.text(&crate::tf!(if k < 2 { "ui.t9.anw_angriff" } else { "ui.t9.anw_abwehr" }, k % 2 + 1), x, ay + 26.0, 12.0, Theme::gedaempft());
        let id = c.anweisungen[k];
        let pos = liste.iter().position(|x| x.0 == id).map_or(0, |i| i + 1);
        let name = if pos == 0 { t("ui.t9.anw_keine").to_string() } else { t(&format!("ui.t9.anw.{}", liste[pos - 1].1)).to_string() };
        let n = liste.len() + 1;
        let neu = if ui.button(Rect::new(x, ay + 36.0, 28.0, 30.0), "<", false) { Some((pos + n - 1) % n) } else if ui.button(Rect::new(x + bw - 28.0, ay + 36.0, 28.0, 30.0), ">", false) { Some((pos + 1) % n) } else { None }; // roh
        ui.text_center(&ui.fit(&name, 13.0, bw - 66.0), x + bw / 2.0, ay + 56.0, 13.0, if pos > 0 { Theme::akzent() } else { Theme::text2() });
        if let Some(i) = neu {
            let wahl = if i == 0 { 0 } else { liste[i - 1].0 };
            // the same instruction twice makes no sense: the other slot is cleared
            if wahl != 0 { for j in 0..4 { if j != k && c.anweisungen[j] == wahl { c.anweisungen[j] = 0; } } }
            c.anweisungen[k] = wahl;
        }
    }
    ui.text(t("ui.t9.anw_hinweis"), r.x + 14.0, ay + 92.0, 12.0, Theme::gedaempft());
}
