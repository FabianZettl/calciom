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

/// May he go into the eleven or onto the bench? If not, a note says why (injured, suspended, not registered …).
fn darf_spielen(v: &mut View, c: &Career, p: usize) -> bool {
    let pl = &c.world.players[p];
    let grund = c.fehlgrund(pl.id);
    if let Some(g) = grund { v.toast(&format!("{}: {g}", pl.name), false); } // roh
    grund.is_none()
}

pub(super) fn aufstellung(ui: &mut Ui, v: &mut View, c: &mut Career) {
    // the line-up first, it is opened most (Fabian 01.12.); then style, instructions and FL27, set pieces (roles sit on the cards);
    // the opponent has his own tab; all of them stand in the head line (kopf_reiter)
    if v.tab != 0 { v.auswahl = None; }
    match v.tab { 1 => { stil_seite(ui, c); return; } 2 => { fl27_taktik_seite(ui, c); return; } 3 => { standards_seite(ui, v, c); return; } _ => {} }
    // left: my tactics, straight on the page
    let lt = Rect::new(x0() + 4.0, seite_oben(), 262.0, hoehe() - seite_oben() - 16.0);
    ui.rahmen(Rect::new(lt.x, lt.y, lt.w + 14.0, lt.h));
    // the gaps grow and shrink with the window: fixed heights 252, the rest shared out
    let k = ((lt.h - 252.0) / 634.0).clamp(0.68, 1.12);
    let mut y = lt.y;
    if let Some(f) = ui.segment(Rect::new(lt.x, y, lt.w, 36.0), &FORMATIONS, c.formation) {
        c.formation_wechseln(f, 2.5);
        c.frei.clear();
        c.auto_lineup();
    }
    y += 36.0 + 24.0 * k;
    ui.text(&ui.fit(&format!("{} · {}", crate::inhalt::t("tk.kompakt.meine"), crate::inhalt::t("ui.pages.gilt_fuer_alle_phasen")), 14.0, lt.w), lt.x, y, 14.0, Theme::text2()); // roh
    y += 10.0;
    // the style (chosen on the Style tab) and its fine-tuning: nine sliders in football words, four switches; every change
    // is translated at once into the game's values (tab "Instructions & FL27")
    let mut neu = false;
    if !c.t9.aktiv { c.t9 = crate::taktik9::Taktik9::aus_tactic(&c.tactic); neu = true; }
    let idee = crate::inhalt::t(&format!("ui.t9.idee.{}", crate::taktik9::IDEEN[(c.t9.idee as usize).min(crate::taktik9::FREI)]));
    let idee = if c.t9.angepasst { crate::tf!("ui.t9.angepasst", idee) } else { idee.to_string() };
    let sr = Rect::new(lt.x, y, lt.w, 44.0);
    rrect(sr.x, sr.y, sr.w, sr.h, 6.0, if ui.hover(sr) { Theme::ueberlagerung() } else { Theme::flaeche() });
    let (idee_t, g, _) = ui.einzeilig(&idee, 19.0, sr.w - 48.0);
    ui.text_semi(&idee_t, sr.x + 14.0, sr.y + 22.0 + g * 0.35, g, Theme::text());
    let (px, py) = (sr.x + sr.w - 24.0, sr.y + 19.0);
    draw_line(px - 6.0, py, px, py + 6.0, 1.8, Theme::text()); draw_line(px, py + 6.0, px + 6.0, py, 1.8, Theme::text());
    if ui.hit(sr) { v.tab = 1; }
    y += 44.0;
    // the sliders by phase of play (Fabian 29.11.): build-up and progression, final third, pressing, block
    let regler = |ui: &mut Ui, y: &mut f32, name: &str, wort: &str, wert: i32| {
        ui.text(name, lt.x, *y + 14.0, 15.0, Theme::text());
        ui.text_right(&ui.fit(wort, 15.0, lt.w * 0.55), lt.x + lt.w, *y + 14.0, 15.0, Theme::text());
        let nv = ui.slider(Rect::new(lt.x, *y + 14.0 + 7.0 * k, lt.w, 12.0), wert, 1, 5);
        *y += 37.0 * k;
        nv
    };
    for (i, name) in crate::taktik9::REGLER.iter().enumerate() {
        if let Some(ph) = [(0, "aufbau"), (3, "drittel"), (5, "pressing"), (7, "block")].iter().find(|x| x.0 == i).map(|x| x.1) { // roh
            y += 24.0 * k;
            ui.text(crate::inhalt::t(&format!("ui.phase.{ph}")), lt.x, y + 12.0, 14.0, Theme::text2());
            y += 21.0 * k;
        }
        let val = c.t9.regler[i];
        if let Some(nv) = regler(ui, &mut y, crate::inhalt::t(&format!("ui.t9.r.{name}")), crate::inhalt::t(&format!("ui.t9.r.{name}.{val}")), val as i32) { c.t9.regler[i] = nv as u8; c.t9.angepasst = true; neu = true; }
        // the final third also chooses crosses or cut-backs (simulation only)
        if *name == "freiheit" { // roh
            let fl = c.t9.flanken.clamp(1, 5);
            if let Some(nv) = regler(ui, &mut y, crate::inhalt::t("ui.t9.r.flanken"), crate::inhalt::t(&format!("ui.t9.flanken.{fl}")), fl as i32) { c.t9.flanken = nv as u8; c.t9.angepasst = true; }
        }
    }
    // switches and cohesion stand at the bottom
    let y = lt.y + lt.h - 118.0;
    let sw = (lt.w - 6.0) / 2.0;
    for (k, name) in crate::taktik9::SCHALTER.iter().enumerate() {
        let br = Rect::new(lt.x + (k % 2) as f32 * (sw + 6.0), y + (k / 2) as f32 * 38.0, sw, 32.0);
        if ui.button(br, crate::inhalt::t(&format!("ui.t9.s.{name}")), c.t9.schalter[k]) { c.t9.schalter[k] = !c.t9.schalter[k]; if k == 0 && c.t9.schalter[0] { c.t9.ordnen = false; } c.t9.angepasst = true; neu = true; }
    }
    if neu { c.taktik9_anwenden(); }
    let fam = c.club().fam;
    // how well the team knows the system (the playing idea itself is chosen above)
    let wie = if c.world.eingespielt.aus { crate::tf!("ui.pages.eingespielt", format!("{fam:.0}")) } else { crate::tf!("ui.duo.formation", FORMATIONS[c.formation], format!("{fam:.0}")) };
    ui.text(&ui.fit(&wie, 15.0, lt.w), lt.x, y + 100.0, 15.0, Theme::text());
    ui.bar(lt.x, y + 110.0, lt.w, 7.0, fam / 100.0, Theme::akzent());
    // middle: pitch
    let mid_x = lt.x + lt.w + 22.0;
    let rechts_w = 330.0;
    let mw = breite() - 24.0 - rechts_w - 22.0 - mid_x;
    let xi = c.current_xi();
    // with FL27's overall the mean of the numbers on the cards
    let st = c.elf_anzeige();
    let oben = seite_oben();
    // which formation the pitch shows (see below), the average and the assistant's switch in one line
    let seg = Rect::new(mid_x, oben, (mw * 0.46).min(370.0), 40.0);
    if let Some(i) = ui.segment(seg, &[crate::inhalt::t("ui.taktik.kombiniert"), crate::inhalt::t("ui.taktik.mit_ball"), crate::inhalt::t("ui.taktik.gegen_ball"), crate::inhalt::t("ui.taktik.beide")], v.taktik_ansicht.min(3) as usize) { v.taktik_ansicht = i as u8; }
    let mut co = c.co_lineup;
    let kb = (mw * 0.27).min(200.0);
    if ui.button(Rect::new(mid_x + mw - kb, oben, kb, 40.0), if co { crate::inhalt::t("ui.pages.co_trainer_stellt_auf") } else { crate::inhalt::t("ui.pages.co_trainer_stellt_auf_2") }, co) { co = !co; c.co_lineup = co; if co { c.auto_lineup(); } }
    let zahl = format!("{st:.0}");
    let zx = mid_x + mw - kb - 14.0;
    ui.title_right(&zahl, zx, oben + 29.0, 26.0, Theme::text());
    let wort = crate::tf!("ui.pages.staerke_2", "").trim().to_string();
    let wx = zx - ui.measure_title(&zahl, 26.0) - 7.0;
    ui.text_right(&ui.fit(&wort, 15.0, wx - seg.x - seg.w - 8.0), wx, oben + 28.0, 15.0, Theme::text2());
    // below the pitch: the criteria with what the sliders come to in the game's values, and how the board is used, all whole
    let fuss_w = (mw * 0.62).max(mw.min(500.0));
    let werte = crate::tf!("ui.pages.abwehrlinie_kompaktheit_pressing", c.tactic.linie, c.tactic.kompakt, if c.tactic.breite == 0 { crate::inhalt::t("ui.wort.breit") } else { crate::inhalt::t("ui.wort.eng") }, if c.tactic.pressing == 0 { crate::inhalt::t("ui.wort.hart") } else { crate::inhalt::t("ui.wort.ruhig") });
    let mut werte_z = ui.wrap(&werte, 14.0, mw - fuss_w - 14.0);
    // reported: it stands, whoever changes it here gets it back (spielweg.rs)
    let fest = c.elf_gemeldet();
    let mut hinweis = crate::inhalt::t(if c.elf_luecke() { "ui.weg.luecke" } else if fest { "ui.weg.gesperrt" } else { "ui.taktik.frei_hinweis" }).to_string();
    // no room beside the criteria (small window): in front of the hint
    if werte_z.len() > 2 { werte_z.clear(); hinweis = format!("{werte}\n{hinweis}"); } // roh
    let hinweis_z = ui.wrap(&hinweis, 13.0, mw);
    let pitch = Rect::new(mid_x, oben + 52.0, mw, hoehe() - oben - 52.0 - 66.0 - hinweis_z.len() as f32 * 16.0);
    // the co-trainer's criteria, freely combined (Fabian 23.11.): a click toggles one, the line-up follows at once
    let fuss = Rect::new(mid_x, pitch.y + pitch.h + 10.0, fuss_w, 40.0);
    {
        rrect(fuss.x, fuss.y, fuss.w, fuss.h, 7.0, Theme::knopf());
        let cw = (fuss.w - 6.0) / 7.0;
        for b in 0..7u8 {
            let an = c.aufstellung_kriterien & (1 << b) != 0;
            let z = Rect::new(fuss.x + 3.0 + b as f32 * cw, fuss.y + 3.0, cw, fuss.h - 6.0);
            let h = ui.hover(z);
            if an { rrect(z.x, z.y, z.w, z.h, 5.0, Theme::text()); } else if h { rrect(z.x, z.y, z.w, z.h, 5.0, Theme::ueberlagerung()); }
            let name = crate::inhalt::t(&format!("ui.kriterium.{b}"));
            let (t, g, ganz) = ui.einzeilig(name, 15.0, cw - 6.0);
            if h && !ganz { *ui.tooltip.borrow_mut() = Some(name.to_string()); }
            ui.text_center(&t, z.x + cw / 2.0, z.y + z.h / 2.0 + g * 0.35, g, if an { Theme::grund() } else { Theme::text() });
            if ui.hit(z) {
                let neu = c.aufstellung_kriterien ^ (1 << b);
                c.aufstellung_kriterien = if neu == 0 { 1 } else { neu };
                c.auto_lineup();
            }
        }
    }
    let (rasen, streifen) = if Theme::dark() { (hex(0x144229), hex(0x174c2f)) } else { (hex(0x1c6b40), hex(0x207748)) };
    rrect(pitch.x, pitch.y, pitch.w, pitch.h, 8.0, rasen);
    ui.rahmen(pitch);
    for i in 0..8 { if i % 2 == 1 { draw_rectangle(pitch.x, pitch.y + i as f32 * pitch.h / 8.0, pitch.w, pitch.h / 8.0 - if i == 7 { 8.0 } else { 0.0 }, streifen); } }
    let lc = Color::new(1.0, 1.0, 1.0, 0.35);
    let innen = Rect::new(pitch.x + 12.0, pitch.y + 12.0, pitch.w - 24.0, pitch.h - 24.0);
    let (mx, my) = (pitch.x + pitch.w / 2.0, pitch.y + pitch.h / 2.0);
    let (sw, sh) = (innen.w * 0.45, innen.h * 0.135);
    draw_rectangle_lines(innen.x, innen.y, innen.w, innen.h, 3.0, lc);
    draw_line(innen.x, my, innen.x + innen.w, my, 1.5, lc);
    crate::ui::ring(mx, my, innen.h * 0.107, 1.5, 1.0, lc);
    draw_rectangle_lines(mx - sw / 2.0, innen.y, sw, sh, 3.0, lc);
    draw_rectangle_lines(mx - sw / 2.0, innen.y + innen.h - sh, sw, sh, 3.0, lc);
    // which formation the pitch shows: kick-off (editable), with the ball, against the ball (read only)
    // team shape in four views (Fabian 29.11.): combined (kick-off, editable), with the ball, against the ball, and both:
    // the cards stand where they are with the ball, a line runs to their spot without it
    let beide = v.taktik_ansicht >= 3;
    let ansicht = if beide { 1 } else { v.taktik_ansicht };
    let spots = c.satz_spots(ansicht);
    let alt_slots = (ansicht > 0).then(|| c.satz_slots(ansicht));
    // a card: the shirt with its number, below it the box with everything about him
    let kw = (pitch.w / 5.0 - 4.0).clamp(92.0, 158.0);
    let fs = if kw >= 136.0 { 1.0 } else { 0.8 };
    let kasten = if fs < 1.0 { 62.0 } else { 72.0 };
    let kh = (pitch.h * 0.1975).clamp(kasten + 34.0, kasten + 86.0);
    // the middle of the card of a spot
    let lage = |(sx, sy): (f32, f32)| vec2((pitch.x + stufen(&TAFEL_X, sx) * pitch.w).clamp(pitch.x + kw / 2.0 + 4.0, pitch.x + pitch.w - kw / 2.0 - 4.0), pitch.y + 10.0 + (1.0 - stufen(&TAFEL_Y, sy)) * (pitch.h - 20.0 - kh) + kh / 2.0);
    let karte_um = |m: Vec2| Rect::new(m.x - kw / 2.0, m.y - kh / 2.0, kw, kh);
    if beide {
        for (a, b) in spots.iter().zip(c.satz_spots(2).iter()) {
            let (a, b) = (lage(*a), lage(*b));
            draw_line(a.x, a.y, b.x, b.y, 2.0, alpha(Theme::problem(), 0.7));
            draw_circle(b.x, b.y, 8.0, alpha(Theme::problem(), 0.9));
            draw_circle_lines(b.x, b.y, 8.0, 2.0, hex(0xffffff));
        }
    }
    // neighbours who do not know each other yet (eingespielt.rs), under the cards; not in the view with both shapes,
    // which has red lines of its own
    let (duos, abzug) = c.duos(&xi);
    let mut duo_maus = None;
    if !beide {
        for d in duos.iter().filter(|d| d.linie) {
            let (a, b) = (lage(spots[d.i]), lage(spots[d.j]));
            duo_linie(a, b, d.rot());
            let t = ((ui.mouse - a).dot(b - a) / (b - a).length_squared().max(1.0)).clamp(0.0, 1.0);
            if ui.mouse.distance(a + (b - a) * t) < 9.0 { duo_maus = Some(*d); }
        }
        // what the colours mean, in the free corner beside the keeper
        let (lx, lw) = (innen.x + 10.0, mx - kw / 2.0 - innen.x - 22.0);
        let arten: Vec<bool> = [true, false].into_iter().filter(|&r| duos.iter().any(|d| d.linie && d.rot() == r)).collect();
        for (k, &rot) in arten.iter().enumerate() {
            let ly = innen.y + innen.h - 14.0 - (arten.len() - 1 - k) as f32 * 20.0;
            duo_linie(vec2(lx, ly), vec2(lx + 26.0, ly), rot);
            let (t, g, _) = ui.einzeilig(crate::inhalt::t(if rot { "ui.duo.rot" } else { "ui.duo.orange" }), 14.0, lw - 34.0);
            ui.text_semi(&t, lx + 34.0, ly + g * 0.35, g, WHITE);
        }
    }
    let mut swap: Option<(usize, usize)> = None;
    // free placement (Fabian 22.11.): hold a card and drag it; a short click still picks and swaps
    let zug_ziel = |m: Vec2| (umkehren(&TAFEL_X, (m.x - pitch.x) / pitch.w).clamp(0.02, 0.98), umkehren(&TAFEL_Y, 1.0 - (m.y - kh / 2.0 - pitch.y - 10.0) / (pitch.h - 20.0 - kh)).clamp(0.12, 0.95));
    let gezogen = v.tafel_zug.filter(|(_, s)| ui.mouse.distance(*s) > 8.0);
    // drag and drop (Fabian 23.11.): a card dropped on another card swaps the two, on a bench row it swaps with that
    // player, anywhere else on the pitch it moves the spot
    let karten: Vec<Rect> = spots.iter().map(|&o| karte_um(lage(o))).collect();
    let bank_rect = { let rx = mid_x + mw + 22.0; Rect::new(rx, seite_oben(), rechts_w, hoehe() - seite_oben() - 16.0) };
    let mut auf_bank: Option<usize> = None;
    let mut bank_rein: Option<(usize, usize)> = None;   // a picked bench player and the pitch spot clicked for him
    // a click without moving opens the profile, as on the bench (mbomb5810 29.11.: the same everywhere)
    let klick = v.tafel_zug.filter(|(_, s)| is_mouse_button_released(MouseButton::Left) && ui.mouse.distance(*s) <= 8.0).map(|z| z.0)
        .or_else(|| if ui.tasten_klick { karten.iter().position(|k| k.contains(ui.mouse)) } else { None });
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
    // the role of each player on his card (Fabian 04.12., moved here from the tab "Roles & fit"): with the ball the player
    // type he plays as; in the view against the ball his role without
    // it. FL27's playing style follows the role (into Player.bin with the next write). The role line of the card opens the list, which takes the click first.
    let gegen = ansicht == 2;
    let rolle_von = |c: &Career, slot: &str, p: usize| -> (u8, Vec<u8>) {
        let pl = &c.world.players[p];
        let st = crate::taktik9::spielstile(slot);
        (crate::wertung::stil_auf(pl, slot), st)
    };
    // his overall on a slot, without neighbours; `auf`: of player `q` put on spot `i` (a swap when he plays), beside his neighbours there
    let karte = |c: &Career, slot: &str, p: usize| -> f32 { crate::wertung::karte(&c.world, p, slot) };
    let duo_paare = crate::eingespielt::paare(&(c.eigene_slots(), c.eigene_spots()));
    let auf = |c: &Career, i: usize, slot: &str, q: usize| -> f32 {
        let mut elf: Vec<Option<usize>> = xi.iter().map(|x| Some(x.1)).collect();
        if let Some(j) = elf.iter().position(|x| *x == Some(q)) { elf.swap(i, j); } else { elf[i] = Some(q); }
        crate::gesamtwert::auf(&c.world, q, slot, None, if elf.len() == 11 { c.world.duo_abzug(&duo_paare, &elf, i) } else { 0.0 }).wert
    };
    // "Not used to Saliba yet: −3", the points his overall names too
    let duo_grund = |c: &Career, i: usize, g: &crate::gesamtwert::Gesamt| -> Option<String> {
        let ab = -g.posten(crate::gesamtwert::Posten::Nachbarn);
        let n: Vec<String> = duos.iter().filter(|d| d.i == i || d.j == i).map(|d| c.world.players[xi[if d.i == i { d.j } else { d.i }].1].kurz().to_string()).collect();
        (!n.is_empty() && ab > 0).then(|| crate::tf!("ui.duo.grund", n.join(", "), punkte(ab as f32)))
    };
    // the line under the name: the position (a click opens the list of positions, not for the keeper), then the role
    let zeile_rect = |i: usize| { let k = karten[i]; Rect::new(k.x + 3.0, k.y + kh - kasten + 26.0 * fs + 1.0, kw - 6.0, 21.0 * fs) };
    let platz_w = |i: usize| if i == 0 { 0.0 } else { 36.0 * fs };
    let platz_rect = |i: usize| { let z = zeile_rect(i); Rect::new(z.x, z.y, platz_w(i), z.h) };
    let rolle_rect = |i: usize| { let z = zeile_rect(i); Rect::new(z.x + platz_w(i), z.y, z.w - platz_w(i), z.h) };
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
            let in_rolle = |t: Option<u8>| crate::gesamtwert::auf(&c.world, *p, slot, t, abzug[i]).wert;
            // the roles with the number the card gets, new neighbours included; without abilities FL27's playing styles
            if pl.attrs.len() == 25 {
                rollen_wahl(c, *p, slot, pl, &|t| in_rolle(Some(t)))
            } else {
                let (s, st) = rolle_von(c, slot, *p);
                let items: Vec<String> = st.iter().map(|&n| crate::tf!("ui.svg.rolle_eintrag", format!("{:.0}", in_rolle(None)), stil_name(n))).collect();
                let ids: Vec<String> = st.iter().map(|n| format!("stil:{n}")).collect(); // roh
                (ids, format!("stil:{s}"), items) // roh
            }
        };
        felder.push(Auswahl { r: rolle_rect(i), titel: String::new(), items, sel: ids.iter().position(|x| *x == akt).unwrap_or(usize::MAX) });
        rollen_ids.push((ids, akt));
    }
    // behind the roles one field per outfield player with the positions he can move to in the shown formation
    let plaetze = c.satz_slots(ansicht);
    for i in 1..xi.len().min(11) {
        let frei = |p: &str| p == plaetze[i] || p != "GK" && !(["LB", "RB", "LMF", "RMF", "LWF", "RWF"].contains(&p) && plaetze.contains(&p)); // roh
        let ids: Vec<String> = crate::pesdb::POS.iter().filter(|p| frei(p)).map(|p| p.to_string()).collect();
        felder.push(Auswahl { r: platz_rect(i), titel: String::new(), items: ids.iter().map(|p| pos_de(p).to_string()).collect(), sel: ids.iter().position(|p| p == plaetze[i]).unwrap_or(usize::MAX) });
        rollen_ids.push((ids, plaetze[i].to_string()));
    }
    let liste_offen = v.auswahl.is_some();
    if let Some((f, i)) = auswahl_vorher(ui, v, &felder) {
        let id = rollen_ids[f].0[i].clone();
        if f >= xi.len() {
            let k = f - xi.len() + 1;
            if let Some(o) = crate::world::lage_fuer(&spots, k, &id).filter(|_| id != plaetze[k]) {
                let mut neu = spots.to_vec();
                neu[k] = o;
                *c.satz_frei(ansicht) = neu;
                // the eleven stays as it is, only his place changes
                c.xi = xi.iter().map(|x| x.1).collect();
                c.co_lineup = false;
            }
        }
        else if let Some(t) = id.strip_prefix("typ:") { // roh
            c.rolle_waehlen(xi[f].1, &xi[f].0, t.parse().ok());
        }
        else { match id.strip_prefix("stil:") { // roh
            Some(n) => c.world.players[xi[f].1].style = n.parse().unwrap_or(0),
            None => { c.std.rollen_ohne.retain(|x| x.0 != f); c.std.rollen_ohne.push((f, id)); }
        } }
    }
    // the overalls of the eleven, after a click on a role
    let werte = c.gesamt_elf(&xi);
    // the best substitute for each spot (bench and reserve): his popup compares with him, and a yellow value says that
    // somebody outside would be stronger there
    let zu = c.liga_gesperrte();
    let draussen: Vec<usize> = c.squad().into_iter().filter(|p| !xi.iter().any(|x| x.1 == *p) && c.world.verfuegbar(*p) && !zu.contains(p)).collect();
    let ersatz: Vec<Option<(usize, f32)>> = xi.iter().enumerate().map(|(i, x)| draussen.iter().filter(|&&q| (c.world.players[q].pos == crate::id("GK")) == (i == 0)).map(|&q| (q, auf(c, i, &x.0, q))).max_by(|a, b| a.1.total_cmp(&b.1))).collect();
    let (hemd, tw_hemd) = (trikot_farben(c, c.own, false), trikot_farben(c, c.own, true));
    // the player under the mouse (pitch card, bench or reserve row) for his popup; not while a button is held (picking,
    // dragging) or a role list is open
    let mut unter_maus: Option<Unter> = None;
    let maus_frei = !is_mouse_button_down(MouseButton::Left) && !liste_offen;
    // upper cards first, so a box lies over the shirt behind it; the dragged one on top
    let mut ordnung: Vec<usize> = (0..xi.len()).collect();
    ordnung.sort_by(|a, b| karten[*a].y.total_cmp(&karten[*b].y));
    if let Some((g, _)) = gezogen { ordnung.retain(|&i| i != g); ordnung.push(g); }
    for i in ordnung {
        let (slot, p, _) = &xi[i];
        let r = if gezogen.map_or(false, |g| g.0 == i) && i > 0 { karte_um(ui.mouse) } else { karten[i] };
        let cx = r.x + kw / 2.0;
        if gezogen.is_none() { ui.fokus_orte.push(r); }
        if is_mouse_button_pressed(MouseButton::Left) && !liste_offen && !zeile_rect(i).contains(ui.mouse) && r.contains(ui.mouse) { v.tafel_zug = Some((i, ui.mouse)); }
        let pl = &c.world.players[*p];
        let sel = v.pick == Some(i);
        let k = Rect::new(r.x, r.y + kh - kasten, kw, kasten);
        let hr = Rect::new(r.x, r.y, kw, kh - kasten + 2.0);
        let h = if i == 0 { &tw_hemd } else { &hemd };
        // a shirt as green as the pitch gets a light edge
        if crate::ui::kontrast(h.farbe, rasen) < 1.35 { crate::ui::trikot_form(Rect::new(hr.x, hr.y - 2.0, hr.w, hr.h + 4.0), alpha(WHITE, 0.55), alpha(WHITE, 0.55)); }
        crate::ui::trikot_nr(ui, hr, h, pl.no, "");
        // the box is dark on every theme: the dark theme's colours on it
        let thema = Theme::thema_tauschen(if Theme::oled() { 2 } else { 1 });
        let schwarz = hex(0x0a0f0d);
        rrect(k.x, k.y, k.w, k.h, 6.0, schwarz);
        if sel || ui.hover(r) {
            crate::ui::rrect_rand(k.x - 4.0, k.y - 4.0, k.w + 8.0, k.h + 8.0, 9.0, 3.0, Theme::verein());
            crate::ui::rrect_rand(k.x - 1.5, k.y - 1.5, k.w + 3.0, k.h + 3.0, 7.0, 2.5, if sel { Theme::gold() } else { WHITE });
        }
        let (stil, _) = rolle_von(c, slot, *p);
        let typ = c.typ_platz(*p, slot);
        let wert = werte[i].wert;
        let rl = rolle_rect(i);
        if maus_frei && gezogen.is_none() && r.contains(ui.mouse) && !zeile_rect(i).contains(ui.mouse) {
            unter_maus = Some(Unter { p: *p, slot: slot.clone(), anker: r, gegen: ersatz[i], bank: false, duo: duo_grund(c, i, &werte[i]) });
        }
        let schwach = ersatz[i].is_some_and(|x| x.1.round() > wert.round());
        ui.title_right(&format!("{wert:.0}"), k.x + kw - 6.0, k.y + 23.0 * fs, 23.0 * fs, if schwach { Theme::achtung() } else { WHITE });
        let kurz = crate::spielername::in_elf(pl, xi.iter().map(|x| &c.world.players[x.1]));
        let nm = crate::spielername::passend(ui, &kurz, pl, 17.0 * fs, kw - 16.0 - ui.measure_title("88", 23.0 * fs)); // roh
        ui.text_semi(&nm, k.x + 6.0, k.y + 21.0 * fs, 17.0 * fs, WHITE);
        let slot = alt_slots.map(|s| s[i]).unwrap_or(slot);
        let tag = pos_de(slot);
        // the role line: position, the type's or style's icon and name (shortened; the mouse shows it whole and how the value comes
        // about), a warning dot when his own style is not one of this slot; a click opens the list
        let offen = v.auswahl == Some(i);
        if offen || (!gezogen.is_some() && rl.contains(ui.mouse)) { rrect(rl.x, rl.y, rl.w, rl.h, 4.0, alpha(WHITE, if offen { 0.3 } else { 0.16 })); }
        let (pr, ry) = (platz_rect(i), rl.y + rl.h / 2.0);
        let platz_offen = i > 0 && v.auswahl == Some(xi.len() + i - 1);
        if platz_offen || (gezogen.is_none() && pr.contains(ui.mouse)) { rrect(pr.x, pr.y, pr.w, pr.h, 4.0, alpha(WHITE, if platz_offen { 0.3 } else { 0.16 })); }
        if !liste_offen && gezogen.is_none() && i > 0 && ui.info(pr) { *ui.tooltip.borrow_mut() = Some(crate::inhalt::t("ui.taktik.platz_waehlen").to_string()); }
        let tf = lesbar(Theme::teil(slot), schwarz, 5.5);
        ui.text_semi(tag, k.x + 6.0, ry + 5.0 * fs, 13.0 * fs, if pos_penalty(pl, slot) > 0.0 { Theme::achtung() } else { tf });
        let mut tx = k.x + 6.0 + ui.measure_semi(tag, 13.0 * fs) + 5.0;
        let name = if gegen { rollen_name(&rollen_ids[i].1) } else {
            let (symbol, name) = rolle_auf(c, *p, &xi[i].0);
            rollen_icon(symbol, tx + 7.0, ry, tf);
            if pl.style != stil { draw_circle(tx + 14.0, ry - 6.0, 2.5, Theme::achtung()); }
            tx += 19.0;
            name.to_string()
        };
        let (rn, rg, ganz) = ui.einzeilig(&name, 13.0 * fs, k.x + kw - 5.0 - tx);
        // a name too long for the line in two small ones
        let zwei = if ganz { vec![] } else { ui.wrap(&name, 10.0 * fs, k.x + kw - 5.0 - tx) };
        if zwei.len() == 2 { for (z, y) in zwei.iter().zip([-1.0, 9.0]) { ui.text(z, tx, ry + y * fs, 10.0 * fs, hex(0xe6e9ee)); } } else { ui.text(&rn, tx, ry + 5.0 * fs, rg, hex(0xe6e9ee)); }
        if !liste_offen && gezogen.is_none() && ui.info(rl) { if gegen { *ui.tooltip.borrow_mut() = Some(name); } else if let Some(typ) = typ {
            rechnung(ui, c, *p, &xi[i].0, typ, wert);
            if let Some(r) = ui.rechnung.borrow_mut().as_mut() {
                let z: Vec<String> = r.hinweis.take().into_iter().chain(duo_grund(c, i, &werte[i])).chain([crate::tf!("ui.svg.stil_klick", stil_name(stil))]).collect();
                r.hinweis = Some(z.join("\n")); // roh
            }
        } else {
            let mut z = vec![name, werte[i].text()];
            z.extend(crate::wertung::spiel_hinweis(pl, &xi[i].0, abzug[i]));
            if let Some(g) = duo_grund(c, i, &werte[i]) { z.push(format!("{g} ({})", crate::inhalt::t("ui.duo.auch_fl27"))); } // roh
            z.push(crate::tf!("ui.svg.stil_klick", stil_name(stil)));
            *ui.tooltip.borrow_mut() = Some(z.join("\n"));
        } }
        // morale, fitness and form of the last five (Fabian 23.11.)
        let uy = k.y + kasten - 14.0 * fs;
        ui.smiley(k.x + 13.0, uy, 7.0 * fs, pl.morale);
        let ff = fitness_farbe(pl.fit);
        let fx = k.x + kw - 6.0 - if form5(pl).is_some() { 27.0 * fs } else { 0.0 };
        if let Some(f) = form5(pl) { ui.text_right(&format!("{f:.1}"), k.x + kw - 6.0, uy + 5.0 * fs, 13.0 * fs, Theme::note(f)); }
        ui.text_right(&format!("{:.0}%", pl.fit), fx, uy + 5.0 * fs, 13.0 * fs, if pl.fit > 75.0 { hex(0xe6e9ee) } else { ff });
        let bx = k.x + 26.0;
        ui.bar(bx, uy - 2.0, fx - 34.0 * fs - bx, 4.0, pl.fit / 100.0, ff);
        Theme::thema_tauschen(thema);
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
        if let Some(q) = v.bank_wahl { wert_marke(ui, cx + kw / 2.0 - 20.0, k.y - 14.0, auf(c, i, slot, q), wert); }
        if let Some(w) = v.pick.filter(|&w| w != i && w < xi.len()) {
            let ws = alt_slots.map(|s| s[w]).unwrap_or(xi[w].0.as_str());
            wert_marke(ui, cx + kw / 2.0 - 20.0, k.y - 14.0, auf(c, w, ws, *p), werte[w].wert);
        }
    }
    if c.frei.len() == 11 && ui.button(Rect::new(pitch.x + pitch.w - 200.0, pitch.y + 10.0, 190.0, 28.0), crate::inhalt::t("ui.taktik.frei_zurueck"), false) { c.frei.clear(); c.auto_lineup(); }
    for (i, l) in werte_z.iter().enumerate() { ui.text(l, fuss.x + fuss.w + 14.0, fuss.y + 25.0 + (i as f32 - (werte_z.len() - 1) as f32 / 2.0) * 18.0, 14.0, Theme::text2()); }
    for (i, l) in hinweis_z.iter().enumerate() { ui.text(l, mid_x, fuss.y + fuss.h + 17.0 + i as f32 * 16.0, 13.0, if fest { Theme::achtung() } else { Theme::gedaempft() }); }
    let mut cur: Vec<usize> = xi.iter().map(|x| x.1).collect();
    if let Some((a, b)) = swap { cur.swap(a, b); c.xi = cur.clone(); c.co_lineup = false; }
    // a bench player dropped on a card (or picked, then the card clicked) comes in for that player
    let bank_gezogen = v.bank_zug.filter(|(_, s)| ui.mouse.distance(*s) > 8.0);
    if is_mouse_button_released(MouseButton::Left) || bank_rein.is_some() {
        let rein = bank_gezogen.and_then(|(p, _)| karten.iter().position(|k| k.contains(ui.mouse)).map(|j| (p, j))).or(bank_rein);
        if let Some((p, j)) = rein {
            {
                if j < cur.len() && darf_spielen(v, c, p) {
                    // the one coming off takes the bench place of the one coming on
                    let mut bank = c.bank_fuer(&cur);
                    if let Some(b) = bank.iter_mut().find(|b| **b == p) { *b = cur[j]; c.bank = bank; }
                    cur[j] = p; c.xi = cur.clone(); c.co_lineup = false;
                }
            }
        }
    }
    // right: bench and co-trainer
    let rr = bank_rect;
    let rw = rr.w;
    ui.rahmen(Rect::new(rr.x - 4.0, rr.y - 4.0, rr.w + 18.0, rr.h + 4.0));
    // bench and reserve apart, each by keeper, defence, midfield and attack, as cards like on the pitch (Fabian 24.11.):
    // the bench is the best available keeper and the best others up to the matchday bench size, the reserve the rest
    // the bench is the coach's (dragged there) or else the best available; the reserve the rest
    let others: Vec<usize> = c.squad().into_iter().filter(|p| !cur.contains(p)).collect();
    let bank = c.bank_fuer(&cur);
    let bank_vorher = bank.clone();
    let reserve: Vec<usize> = others.iter().copied().filter(|p| !bank.contains(p)).collect();
    let (mut bank, mut reserve) = (bank, reserve);
    c.bank_ordnen(&mut bank); c.bank_ordnen(&mut reserve);
    // bench and reserve as one-line rows (mysteini 02.12.): big cards meant scrolling down while dragging to reach the
    // reserve; rows keep the whole squad in view. Sorted by part of the pitch; the position tag carries its colour.
    enum Zeile { Titel(String), Spieler(usize) }
    let mut zeilen: Vec<Zeile> = vec![];
    for (titel, liste) in [(crate::tf!("ui.taktik.bank", bank.len()), &bank), (crate::tf!("ui.taktik.reserve", reserve.len()), &reserve)] {
        zeilen.push(Zeile::Titel(titel));
        for &p in liste.iter() { zeilen.push(Zeile::Spieler(p)); }
    }
    // below: who fits the picked spot, else the assistant's advice, as high as its text
    let rat = c.co_opinion();
    let rat_z: Vec<String> = ui.wrap(&rat, 15.0, rw - 28.0).into_iter().take(8).collect();
    let unten = if v.pick.is_some_and(|k| k < xi.len()) { 244.0 } else { (rat_z.len() as f32 * 19.0 + 98.0).min(244.0) };
    let liste = Rect::new(rr.x, rr.y - 4.0, rw + 15.0, rr.h - unten - 8.0);
    // rows grow into free room (a short squad left half the list empty), 24 to 33 high
    let zh = ((liste.h - 76.0) / (zeilen.len() - 2).max(1) as f32).clamp(24.0, 33.0);
    // the widest position tag sets where photo and name start (DMF / AMF at 130 % text ran into the photo)
    let tag_w = zeilen.iter().filter_map(|z| if let Zeile::Spieler(p) = z { Some(ui.measure_semi(pos_de(&c.world.players[*p].pos), 14.0)) } else { None }).fold(16.0f32, f32::max);
    let hoehe_von = |z: &Zeile| match z { Zeile::Titel(_) => 38.0, Zeile::Spieler(_) => zh };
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
    let wahl_spot: Option<(usize, &str, f32)> = v.pick.filter(|&k| k < xi.len()).map(|k| (k, alt_slots.map(|s| s[k]).unwrap_or(xi[k].0.as_str()), werte[k].wert));
    for z in &zeilen {
        let h = hoehe_von(z);
        let sichtbar = yy >= liste.y - 2.0 && yy + h <= liste.y + liste.h + 2.0;
        match z {
            Zeile::Titel(t) if sichtbar => { ui.title(t, rr.x, yy + 26.0, 21.0, Theme::text()); draw_rectangle(rr.x, yy + 36.0, rw, 1.0, Theme::linie()); }
            Zeile::Spieler(p) if sichtbar => {
                let p = *p;
                let pl = &c.world.players[p];
                let r = Rect::new(rr.x, yy, rw, zh);
                let gewaehlt = v.bank_wahl == Some(p);
                let hell = ui.hover(r) || bank_gezogen.is_some_and(|(q, _)| q != p) && r.contains(ui.mouse);
                if gewaehlt { rrect(r.x - 4.0, r.y + 1.0, r.w + 8.0, r.h - 2.0, 5.0, alpha(Theme::akzent(), 0.3)); } else if hell { rrect(r.x - 4.0, r.y + 1.0, r.w + 8.0, r.h - 2.0, 5.0, Theme::ueberlagerung()); }
                draw_rectangle(r.x, r.y + r.h - 1.0, r.w, 1.0, Theme::linie());
                let my = r.y + r.h / 2.0;
                ui.text_semi(pos_de(&pl.pos), r.x, my + 5.0, 14.0, lesbar(Theme::teil(&pl.pos), Theme::grund(), 4.5));
                let fr = (zh * 0.42).min(13.0);
                let foto_x = r.x + tag_w + 10.0 + fr;
                ui.player_photo(foto_x, my, fr, pl.id, &pl.name);
                let name_x = foto_x + fr + 8.0;
                // fixed columns from the right (ban, morale, fitness, form or the value on the picked spot, strength);
                // the name takes the rest, the surname alone when the full name does not fit (Fabian 15.12.: only "…")
                let gesperrt = !c.world.verfuegbar(p) || zu.contains(&p);
                let rechts = if gesperrt { 146.0 } else { 130.0 };
                let platz = r.x + r.w - rechts - 4.0 - name_x;
                let nm = if ui.measure(&pl.name, 15.0) <= platz { pl.name.clone() } else { crate::spielername::passend(ui, pl.kurz(), pl, 15.0, platz) };
                super::kader::sperr_karte(ui, c, p, Rect::new(r.x + r.w - 144.0, my - 7.0, 10.0, 14.0));
                ui.text(&nm, name_x, my + 5.0, 15.0, if gesperrt { Theme::problem() } else { Theme::text() });
                ui.smiley(r.x + r.w - 120.0, my, 7.0, pl.morale);
                ui.text_right(&format!("{:.0}%", pl.fit), r.x + r.w - 68.0, my + 5.0, 14.0, if pl.fit > 75.0 { Theme::text2() } else { fitness_farbe(pl.fit) });
                if let Some((k, spot, jetzt)) = wahl_spot { wert_marke(ui, r.x + r.w - 46.0, my, auf(c, k, spot, p), jetzt); }
                else if let Some(f) = form5(pl) { ui.text_right(&format!("{f:.1}"), r.x + r.w - 35.0, my + 5.0, 14.0, Theme::note(f)); }
                else { ui.text_right("–", r.x + r.w - 40.0, my + 5.0, 14.0, Theme::gedaempft()); } // roh
                if maus_frei && bank_gezogen.is_none() && gezogen.is_none() && r.contains(ui.mouse) {
                    // compared with the starter on the spot he fits best
                    let gegen = xi.iter().enumerate().map(|(i, x)| (x.1, karte(c, &x.0, p), werte[i].wert)).max_by(|a, b| a.1.total_cmp(&b.1).then(b.2.total_cmp(&a.2))).map(|x| (x.0, x.2));
                    unter_maus = Some(Unter { p, slot: pl.pos.clone(), anker: r, gegen, bank: true, duo: None });
                }
                // what he plays like today, as on his card (user feedback 22.12.: the bench said 84, the card 79)
                let wert = karte(c, &pl.pos, p);
                ui.title_right(&format!("{wert:.0}"), r.x + r.w, my + 7.0, 20.0, Theme::wert(wert));
                if let Some(i) = auf_bank.filter(|_| r.contains(ui.mouse)) {
                    if i < cur.len() && darf_spielen(v, c, p) {
                        let mut nb = bank_vorher.clone();
                        if let Some(b) = nb.iter_mut().find(|b| **b == p) { *b = cur[i]; c.bank = nb; }
                        cur[i] = p; c.xi = cur.clone(); c.co_lineup = false;
                    }
                }
                // a bench player dropped on a reserve row (or the other way round) swaps the two (mbomb5810 29.11.)
                if let Some((q, _)) = bank_gezogen.filter(|(q, _)| *q != p && is_mouse_button_released(MouseButton::Left) && r.contains(ui.mouse)) {
                    let (raus, rein) = if bank_vorher.contains(&q) { (q, p) } else { (p, q) };
                    if bank_vorher.contains(&raus) && !bank_vorher.contains(&rein) && darf_spielen(v, c, rein) {
                        c.bank = bank_vorher.iter().map(|&b| if b == raus { rein } else { b }).collect();
                    }
                }
                if ui.hit(r) { v.bank_zug = Some((p, ui.mouse)); }
                // a click without moving picks this player (again: unpick), the right button opens the profile (mysteini 02.12.)
                if r.contains(ui.mouse) { auf_zeile = true; }
                if (is_mouse_button_released(MouseButton::Left) || ui.tasten_klick) && bank_gezogen.is_none() && v.bank_zug.map_or(false, |b| b.0 == p) && r.contains(ui.mouse) {
                    if gewaehlt { v.bank_wahl = None; }
                    else if let Some(a) = v.pick {
                        // a picked pitch player and a click on this row: this one comes on for him
                        if a < cur.len() && darf_spielen(v, c, p) {
                            let mut nb = bank_vorher.clone();
                            if let Some(b) = nb.iter_mut().find(|b| **b == p) { *b = cur[a]; c.bank = nb; }
                            cur[a] = p; c.xi = cur.clone(); c.co_lineup = false;
                        }
                        v.pick = None;
                    } else if let Some(q) = v.bank_wahl {
                        // bench and reserve swap places; two of the same list: the pick moves on
                        let (raus, rein) = if bank_vorher.contains(&q) { (q, p) } else { (p, q) };
                        if bank_vorher.contains(&raus) && !bank_vorher.contains(&rein) && darf_spielen(v, c, rein) {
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
    // Escape (B on the controller) puts the picked one back
    if (v.pick.is_some() || v.bank_wahl.is_some()) && is_key_pressed(KeyCode::Escape) { v.pick = None; v.bank_wahl = None; }
    // a picked bench player who has gone onto the pitch is no longer on the list
    if v.bank_wahl.is_some_and(|q| c.xi.contains(&q)) { v.bank_wahl = None; }
    if is_mouse_button_released(MouseButton::Left) || ui.tasten_klick { v.bank_zug = None; }
    // a pitch card dragged off the pitch (onto the bench list) is drawn on top as a name tag, not behind the list
    if let Some((i, _)) = gezogen.filter(|g| g.0 < xi.len() && !pitch.contains(ui.mouse)) {
        let pl = &c.world.players[xi[i].1];
        let g = Rect::new(ui.mouse.x - 70.0, ui.mouse.y - 16.0, 140.0, 32.0);
        rrect(g.x, g.y, g.w, g.h, 6.0, alpha(Theme::akzent(), 0.9));
        ui.player_photo(g.x + 16.0, g.y + 16.0, 11.0, pl.id, &pl.name);
        let nm = crate::spielername::passend(ui, pl.kurz(), pl, 14.0, g.w - 40.0);
        ui.text(&nm, g.x + 32.0, g.y + 21.0, 14.0, Theme::auf_akzent());
    }
    // the dragged bench player follows the mouse
    if let Some((p, _)) = bank_gezogen {
        let pl = &c.world.players[p];
        let g = Rect::new(ui.mouse.x - 70.0, ui.mouse.y - 16.0, 140.0, 32.0);
        rrect(g.x, g.y, g.w, g.h, 6.0, alpha(Theme::akzent(), 0.9));
        ui.player_photo(g.x + 16.0, g.y + 16.0, 11.0, pl.id, &pl.name);
        let nm = crate::spielername::passend(ui, pl.kurz(), pl, 14.0, g.w - 40.0);
        ui.text(&nm, g.x + 32.0, g.y + 21.0, 14.0, Theme::auf_akzent());
    }
    let cy = rr.y + rr.h - unten;
    let kr = Rect::new(rr.x, cy, rw, unten);
    ui.card(kr);
    if let Some(k) = v.pick.filter(|&k| k < xi.len()) {
        // a picked card: who fits this slot (moved here from the tab "Roles & fit"), by the stars of both its roles;
        // a click puts him there
        let slot = xi[k].0.clone();
        let (ip, oop) = (c.rolle_platz(k, false).unwrap_or_default(), c.rolle_platz(k, true).unwrap_or_default());
        ui.text_semi(&ui.fit(&format!("{} · {} / {}", crate::inhalt::t("ui.eignung.liste"), rolle_auf(c, xi[k].1, &slot).1, rollen_name(&oop)), 15.0, rr.w - 28.0), rr.x + 14.0, cy + 26.0, 15.0, Theme::text());
        let mut wer: Vec<(usize, f32)> = c.squad().into_iter().map(|p| { let pl = &c.world.players[p]; (p, (crate::taktik9::rollen_sterne(pl, &slot, &ip) + crate::taktik9::rollen_sterne(pl, &slot, &oop)) / 2.0) }).collect();
        wer.sort_by(|a, b| b.1.total_cmp(&a.1).then(c.world.players[b.0].ovr.total_cmp(&c.world.players[a.0].ovr)));
        let im_platz = xi[k].1;
        // his own instruction in this slot (held position, gets forward, stays back, presses)
        let id = c.world.players[im_platz].id;
        let anw = c.std.anweisungen.iter().find(|x| x.0 == id).map(|x| x.1).unwrap_or(0);
        if let Some(i) = ui.segment(Rect::new(rr.x + 10.0, cy + 34.0, rr.w - 20.0, 24.0), &crate::taktik::anweisungen_t(), anw as usize) { c.std.anweisungen.retain(|x| x.0 != id); c.std.anweisungen.push((id, i as u8)); }
        let zh = 24.0;
        let platz = ((unten - 66.0 - 8.0) / zh) as usize;
        let lr = Rect::new(rr.x, cy + 66.0, rr.w, platz as f32 * zh);
        let start = scroll_schritt(ui, v, lr, wer.len(), platz, zh);
        for (z, &(p, st)) in wer.iter().skip(start).take(platz).enumerate() {
            let r = Rect::new(rr.x + 8.0, lr.y + z as f32 * zh, rr.w - 16.0, zh - 2.0);
            let pl = &c.world.players[p];
            rrect(r.x, r.y, r.w, r.h, 5.0, if p == im_platz { alpha(Theme::akzent(), 0.22) } else if ui.hover(r) { Theme::ueberlagerung() } else { Theme::erhoehung() });
            ui.text(pos_de(&pl.pos), r.x + 8.0, r.y + 15.0, 12.0, Theme::teil(&pl.pos));
            ui.text(&ui.fit(&pl.name, 13.0, r.w - 130.0), r.x + 44.0, r.y + 15.0, 13.0, if c.world.verfuegbar(p) && !zu.contains(&p) { Theme::text() } else { Theme::problem() });
            ui.sterne(r.x + r.w - 72.0, r.y + 10.0, st, 6.0);
            if ui.hit(r) && p != im_platz && darf_spielen(v, c, p) {
                let mut neu: Vec<usize> = xi.iter().map(|x| x.1).collect();
                if let Some(j) = neu.iter().position(|&x| x == p) { neu.swap(j, k); } else { neu[k] = p; }
                c.xi = neu;
                c.co_lineup = false;
                v.pick = None;
            }
        }
    } else {
        ui.text_semi(&ui.fit(&crate::tf!("ui.pages.co_trainer_rat", c.co_name), 15.0, rw - 28.0), rr.x + 14.0, cy + 27.0, 15.0, Theme::text());
        for (i, l) in rat_z.iter().enumerate() { ui.text(l, rr.x + 14.0, cy + 49.0 + i as f32 * 19.0, 15.0, Theme::text2()); }
        if ui.button(Rect::new(rr.x + 14.0, rr.y + rr.h - 48.0, rw - 28.0, 36.0), crate::inhalt::t("ui.pages.vorschlag_uebernehmen"), false) { c.auto_lineup(); v.toast(crate::inhalt::t("ui.pages.aufstellung_vom_co_trainer_uebernommen"), true); }
    }
    // a line under the mouse: who, how often together, what it costs, how long still
    if let Some(d) = duo_maus.filter(|_| maus_frei && gezogen.is_none() && bank_gezogen.is_none() && v.modal == Modal::None && !karten.iter().any(|k| k.contains(ui.mouse))) {
        let n = |k: usize| c.world.players[xi[k].1].name.clone();
        let zusammen = if d.spiele < 0.05 { crate::inhalt::t("ui.duo.nie").to_string() } else { crate::tf!("ui.duo.spiele", zahl_kurz(d.spiele)) };
        *ui.tooltip.borrow_mut() = Some([crate::tf!("ui.duo.wer", n(d.i), n(d.j)), zusammen, crate::tf!("ui.duo.abzug", punkte(d.malus)), crate::tf!("ui.duo.noch", format!("{:.0}", d.fehlt())), crate::inhalt::t("ui.duo.auch_fl27").to_string()].join("\n")); // roh
    }
    // the picked player (a pitch card or a bench row) is compared with the one under the mouse
    let gewaehlt = v.pick.filter(|&k| k < xi.len()).map(|k| xi[k].1).or(v.bank_wahl);
    // the popup waits a moment, so moving across the board on the way to another player is not disturbed; none for the
    // picked player himself, so whom to swap him with stays in view
    let wer = unter_maus.as_ref().map(|u| u.p);
    if wer.is_some() { ui.pad.eigen.set(true); }
    if v.popup_seit.0 != wer { v.popup_seit = (wer, crate::ui::jetzt()); }
    if let Some(mut u) = unter_maus.filter(|u| gewaehlt != Some(u.p) && v.modal == Modal::None && ui.details_offen() && crate::ui::jetzt() - v.popup_seit.1 > 0.18) {
        if let Some(q) = gewaehlt.filter(|&q| q != u.p) { u.gegen = Some((q, xi.iter().position(|x| x.1 == q).map_or_else(|| karte(c, &c.world.players[q].pos, q), |i| werte[i].wert))); }
        let platz = |q: usize| crate::inhalt::t(if xi.iter().any(|x| x.1 == q) { "ui.auf.startelf" } else if bank.contains(&q) { "ui.auf.bank" } else { "ui.auf.reserve" });
        let pl = &c.world.players[u.p];
        // on his spot: with the ball the player types with his value in each (those that describe him lit), without it the roles by stars
        let rollen: Vec<(u8, String, String, bool)> = if gegen && !u.bank {
            let i = xi.iter().position(|x| x.1 == u.p).unwrap_or(0);
            rollen_ids[i].0.iter().map(|r| (0, rollen_name(r), format!("{:.1}/5", crate::taktik9::rollen_sterne(pl, &u.slot, r)), *r == rollen_ids[i].1)).collect() // roh
        } else {
            let seine = crate::wertung::typen(pl, &u.slot);
            let zahl = |t: u8| format!("{:.0}", c.gesamt_auf(u.p, &u.slot, Some(t)).wert);
            crate::wertung::typen_passung(pl, &u.slot).into_iter().map(|(t, _)| (typ_symbol(t), typ_name(t).to_string(), zahl(t), seine.contains(&t))).collect()
        };
        let mut plaetze: Vec<(&str, f32)> = (0..13).filter(|&k| crate::pesdb::POS[k] == pl.pos || pl.pp.get(k).copied().unwrap_or(0) > 0).map(|k| (crate::pesdb::POS[k], c.gesamt_auf(u.p, crate::pesdb::POS[k], None).wert)).collect();
        plaetze.sort_by(|a, b| b.1.total_cmp(&a.1));
        plaetze.truncate(6);
        spieler_popup(ui, c, &u, u.gegen.map(|g| platz(g.0)), &rollen, &plaetze);
    }
    rollen_liste_zeichnen(ui, v, &felder, &|f, i| rollen_ids[f].0[i].as_str());
}

/// The player under the mouse on the tactics board, on `slot`; `duo`: why and how much new neighbours take off his overall there, `anker` his card or row, `gegen` whom his spider is
/// compared with (and that one's value).
#[derive(Clone)]
pub(super) struct Unter { pub p: usize, pub slot: String, pub anker: Rect, pub gegen: Option<(usize, f32)>, pub bank: bool, pub duo: Option<String> }

/// The popup beside a player of the board (never over him): face, value, fitness, morale, form, goals, his spider against
/// the best substitute (or the picked player), his player types with their values and his strength per position. It takes no clicks.
/// Another club's player shows only what our scouts know, his value and goals instead of fitness and morale.
pub(super) fn spieler_popup(ui: &Ui, c: &Career, u: &Unter, gegen_wo: Option<&str>, rollen: &[(u8, String, String, bool)], plaetze: &[(&str, f32)]) {
    let pl = &c.world.players[u.p];
    let fremd = !c.gehoert_uns(u.p);
    let spinne_da = pl.attrs.len() == 25;
    let gegen = u.gegen.map(|g| (&c.world.players[g.0], g.1)).filter(|g| g.0.attrs.len() == 25 && (g.0.pos == crate::id("GK")) == (pl.pos == crate::id("GK")));
    let zeilen = rollen.len().div_ceil(2) as f32;
    let (w, kopf, mitte) = (452.0, if u.duo.is_some() { 180.0 } else { 156.0 }, 274.0);
    let h = kopf + mitte + if spinne_da && !rollen.is_empty() { 34.0 + zeilen * 33.0 + 46.0 } else { 0.0 };
    let a = u.anker;
    let x = if a.x + a.w + 14.0 + w <= breite() - 4.0 { a.x + a.w + 14.0 } else { (a.x - 14.0 - w).max(4.0) };
    // below the head line, which is drawn after the page
    let y = (a.y + a.h / 2.0 - h / 2.0).clamp(KOPF_H + 6.0, (hoehe() - h - 6.0).max(KOPF_H + 6.0));
    // its own frame: texts fit to this card's edge, not to the pitch or the list it lies over (which cut them to "…")
    ui.rahmen(Rect::new(x, y, w, h));
    rrect(x - 4.0, y - 2.0, w + 8.0, h + 10.0, 14.0, Theme::schatten());
    rrect(x, y, w, h, 10.0, Theme::flaeche());
    rrect_line(x, y, w, h, 10.0, Theme::linie());
    let (l, r) = (x + 18.0, x + w - 18.0);
    // face (or, without a photo, the shirt), name, value
    let hemd = trikot_von(c, u.p).0;
    if !ui.portraet(Rect::new(l - 6.0, y + 10.0, 146.0, 146.0), pl.id) {
        crate::ui::trikot_form(Rect::new(l - 2.0, y + 12.0, 136.0, 134.0), Theme::linie(), Theme::linie());
        crate::ui::trikot_nr(ui, Rect::new(l, y + 14.0, 132.0, 130.0), &hemd, pl.no, "");
    }
    let (vor, nach) = namen_teilen(pl);
    let (spanne, teile) = c.platz_zeigen(u.p, &u.slot);
    let zahl = crate::scouting::spanne_text(spanne);
    let zg = if zahl.chars().count() > 3 { 34.0 } else { 66.0 };
    let zb = ui.measure_title(&zahl, zg);
    let platz = r - zb - 10.0 - (l + 148.0);
    ui.text_semi(&ui.fit(&vor, 18.0, platz), l + 148.0, y + 48.0, 18.0, Theme::text());
    let ng = (40.0 * platz / ui.measure_kursiv(&nach, 40.0).max(1.0)).min(40.0);
    ui.kursiv(&nach, l + 148.0, y + 88.0, ng, Theme::text());
    let fuss = if pl.profil.koerper[0] > 0 { format!(", {}", tx(if pl.profil.koerper[2] == 1 { "spp.fuss.links" } else { "spp.fuss.rechts" })) } else { String::new() }; // roh
    ui.text(&ui.fit(&format!("{}, {}{fuss}", pos_de(&u.slot), pl.age), 15.0, platz + zb), l + 148.0, y + 114.0, 15.0, Theme::text2()); // roh
    ui.title_right(&zahl, r, y + 88.0, zg, Theme::wert_spanne(spanne));
    // what it is made of; why it is a range stands below
    if c.sicht(u.p) >= 4 {
        let teile = std::iter::once(teile).chain(crate::wertung::spiel_hinweis(pl, &u.slot, 0.0).filter(|_| !fremd)).collect::<Vec<_>>().join(crate::id(" · "));
        for (i, z) in ui.wrap(&teile, 13.0, r - l - 148.0).iter().take(2).enumerate() { ui.text_right(z, r, y + 133.0 + i as f32 * 16.0, 13.0, Theme::text2()); }
    }
    if let Some(d) = &u.duo { let (t, g, _) = ui.einzeilig(d, 14.0, w - 36.0); ui.text(&t, l, y + 170.0, g, Theme::text2()); }
    // the photo stands on this line, the new neighbours below it
    draw_rectangle(l, y + 156.0, w - 36.0, 1.0, Theme::linie());
    if u.duo.is_some() { draw_rectangle(l, y + kopf, w - 36.0, 1.0, Theme::linie()); }
    // facts
    let mut fy = y + kopf + 30.0;
    let form = form5(pl);
    let form_zeile = (crate::inhalt::t("live.ueb.form"), form.map_or("–".into(), |f| format!("{f:.1}")), form.map_or(Theme::text2(), Theme::note)); // roh
    let tore = (crate::inhalt::t("ui.saison.tore"), crate::tf!("ui.auf.tore", pl.goals, pl.apps), Theme::text());
    for (i, (t, wert, f)) in if fremd { [(crate::inhalt::t("ui.post.marktwert"), c.wert_text(u.p), Theme::text()), form_zeile, tore, (tx("spp.k.vorlagen"), pl.assists.to_string(), Theme::text())] } else { [
        (crate::inhalt::t("ui.post.fitness"), format!("{:.0} %", pl.fit), if pl.fit > 75.0 { Theme::text() } else { fitness_farbe(pl.fit) }), // roh
        (crate::inhalt::t("ui.wv.k.moral"), format!("{:.0}", pl.morale), Theme::text()),
        form_zeile, tore,
    ] }.into_iter().enumerate() {
        ui.text(&ui.fit(t, 14.0, 100.0), l, fy, 14.0, Theme::text2());
        ui.title(&wert, l, fy + 24.0, (22.0 * 150.0 / ui.measure_title(&wert, 22.0).max(1.0)).min(22.0), f);
        if i == 1 && !fremd { ui.smiley(l + ui.measure_title(&wert, 22.0) + 16.0, fy + 16.0, 9.0, pl.morale); }
        fy += 52.0;
    }
    if !spinne_da { ui.paragraph(tx("spp.ohne_werte"), x + 180.0, y + kopf + 60.0, 15.0, w - 200.0, Theme::text2()); return; }
    if fremd && !bekannte_werte(c, u.p).iter().all(|&b| b) {
        ui.text_semi(crate::inhalt::t("ui.post.nicht_gescoutet"), x + 190.0, y + kopf + 70.0, 15.0, Theme::text2());
        ui.paragraph(&c.schaetz_hinweis(u.p).unwrap_or_default(), x + 190.0, y + kopf + 94.0, 14.0, w - 208.0, Theme::text2());
        return;
    }
    let mx = x + 276.0;
    // our own players with today's form, as in the profile; others as they are
    let heute = |q: usize| { let mut x = c.world.players[q].clone(); if c.gehoert_uns(q) { x.attrs = crate::world::attrs_mit_zuschlag(&x); } x };
    let gegen_heute = gegen.and(u.gegen).map(|g| heute(g.0));
    spinne_vergleich(ui, &heute(u.p), gegen_heute.as_ref(), mx, y + kopf + 122.0, 74.0, true);
    // who is which line
    let ly = y + kopf + mitte - 14.0;
    let a_t = format!("{} {zahl}", pl.kurz()); // roh
    let b_t = gegen.map(|g| format!("{} {:.0}, {}", g.0.kurz(), g.1, gegen_wo.unwrap_or(""))).unwrap_or_default(); // roh
    let (aw, bw) = (ui.measure_semi(&a_t, 14.0) + 18.0, ui.measure_semi(&b_t, 14.0) + 18.0);
    let mut lx = (mx - (aw + bw + 16.0) / 2.0).max(l).min(r - aw - bw - 16.0);
    draw_rectangle(lx, ly - 6.0, 12.0, 3.0, Theme::akzent());
    ui.text_semi(&a_t, lx + 16.0, ly, 14.0, Theme::akzent());
    if gegen.is_some() {
        lx += aw + 16.0;
        for i in 0..2 { draw_rectangle(lx + i as f32 * 7.0, ly - 6.0, 5.0, 3.0, gegenfarbe()); }
        ui.text_semi(&b_t, lx + 16.0, ly, 14.0, gegenfarbe());
    }
    if rollen.is_empty() { return; }
    // types or roles on his spot, his own lit
    let mut ry = y + kopf + mitte;
    draw_rectangle(l, ry, w - 36.0, 1.0, Theme::linie());
    ui.text(crate::inhalt::t(if rollen[0].0 > 0 { "ui.svg.typ" } else { "ui.svg.rolle_feld" }), l, ry + 22.0, 14.0, Theme::text2());
    if !rollen[0].2.is_empty() { ui.text_right(crate::inhalt::t("ui.auf.wert_rolle"), r, ry + 22.0, 14.0, Theme::text2()); }
    ry += 32.0;
    let sp = (w - 36.0 - 10.0) / 2.0;
    let tf = lesbar(Theme::teil(&u.slot), Theme::flaeche(), 4.5);
    for (i, (stil, name, wert, akt)) in rollen.iter().enumerate() {
        let z = Rect::new(l + (i % 2) as f32 * (sp + 10.0), ry + (i / 2) as f32 * 33.0, sp, 30.0);
        if *akt { rrect(z.x, z.y, z.w, z.h, 5.0, Theme::knopf()); }
        let nx = if *stil > 0 { rollen_icon(*stil, z.x + 18.0, z.y + 15.0, tf); z.x + 34.0 } else { z.x + 10.0 };
        let vw = ui.measure_title(wert, 19.0);
        ui.title_right(wert, z.x + z.w - 9.0, z.y + 22.0, 19.0, Theme::text());
        // one size for every row, a long name is cut and shows whole on hover (Fabian 29.12.)
        ui.text_passend(name, nx, z.y + 20.0, 15.0, z.x + z.w - 14.0 - vw - nx, 1, Theme::text());
    }
    // strength per position he can play
    let py = ry + zeilen * 33.0 + 4.0;
    draw_rectangle(l, py, w - 36.0, 1.0, Theme::linie());
    let pw = (w - 36.0) / plaetze.len().max(4) as f32;
    for (i, (pos, wert)) in plaetze.iter().enumerate() {
        let px = l + i as f32 * pw;
        ui.text_semi(pos_de(pos), px, py + 28.0, 13.0, lesbar(Theme::teil(pos), Theme::flaeche(), 4.5));
        ui.title(&format!("{wert:.0}"), px + ui.measure_semi(pos_de(pos), 13.0) + 6.0, py + 30.0, 19.0, Theme::text());
    }
}

/// "2", "2.5"
fn zahl_kurz(x: f32) -> String { let t = format!("{x:.1}"); t.strip_suffix(".0").map(str::to_string).unwrap_or(t) } // roh
fn punkte(x: f32) -> String { format!("−{}", zahl_kurz(x)) } // roh
/// The line between two neighbours: red and whole, or orange and dashed (told apart without the colour too).
fn duo_linie(a: Vec2, b: Vec2, rot: bool) {
    let farbe = if rot { hex(0xff3b30) } else { hex(0xffa726) };
    let (l, r) = (a.distance(b), (b - a).normalize_or_zero());
    let (strich, luecke) = if rot { (l, 0.0) } else { (12.0, 7.0) };
    let mut s = 0.0;
    while s < l {
        let (p, q) = (a + r * s, a + r * (s + strich).min(l));
        draw_line(p.x, p.y, q.x, q.y, 8.0, alpha(BLACK, 0.45));
        draw_line(p.x, p.y, q.x, q.y, 5.0, farbe);
        s += strich + luecke;
    }
}

/// Fitness as a colour: fine, tired, worn out.
fn fitness_farbe(f: f32) -> Color { if f > 75.0 { Theme::gut() } else if f > 60.0 { Theme::achtung() } else { Theme::problem() } }

/// The board spreads the spots (0..1) so that no card covers another: in the middle more room between neighbours, and the
/// keeper clear of the centre-backs. Pairs (spot, place on the board).
pub(super) const TAFEL_X: [(f32, f32); 6] = [(0.0, 0.05), (0.15, 0.1), (0.32, 0.3), (0.38, 0.305), (0.5, 0.5), (1.0, 0.95)];
pub(super) const TAFEL_Y: [(f32, f32); 7] = [(0.04, 0.0), (0.18, 0.25), (0.3, 0.4), (0.42, 0.5), (0.64, 0.75), (0.86, 1.0), (1.0, 1.01)];
pub(super) fn stufen(t: &[(f32, f32)], w: f32) -> f32 {
    // left half given, the right half mirrored
    if t.len() == 6 && w > 0.5 { return 1.0 - stufen(t, 1.0 - w); }
    let i = t.windows(2).position(|p| w < p[1].0).unwrap_or(t.len() - 2);
    let (a, b) = (t[i], t[i + 1]);
    a.1 + (b.1 - a.1) * ((w - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}
fn umkehren(t: &[(f32, f32)], w: f32) -> f32 {
    if t.len() == 6 && w > 0.5 { return 1.0 - umkehren(t, 1.0 - w); }
    let i = t.windows(2).position(|p| w < p[1].1).unwrap_or(t.len() - 2);
    let (a, b) = (t[i], t[i + 1]);
    a.0 + (b.0 - a.0) * ((w - a.1) / (b.1 - a.1)).clamp(0.0, 1.0)
}
#[cfg(test)]
mod tafel_t {
    /// A card dropped where it stands keeps its spot, and no two cards of a formation cover each other's box.
    #[test]
    fn tafel_hin_und_zurueck() {
        use super::*;
        for f in 0..FORMATIONS.len() {
            let s = crate::world::formation_spots(f);
            let o: Vec<(f32, f32)> = s.iter().map(|x| (stufen(&TAFEL_X, x.0) * 812.0, (1.0 - stufen(&TAFEL_Y, x.1)) * 622.0)).collect();
            for (a, b) in s.iter().zip(&o) {
                assert!((umkehren(&TAFEL_X, b.0 / 812.0) - a.0).abs() < 0.01 && (umkehren(&TAFEL_Y, 1.0 - b.1 / 622.0) - a.1).abs() < 0.01, "{f}: {a:?}");
            }
            for i in 0..11 { for j in 0..i { let x = |k: usize| o[k].0.clamp(83.0, 729.0); assert!((x(i) - x(j)).abs() >= 158.0 || (o[i].1 - o[j].1).abs() >= 72.0, "{f}: {i} {j} {:?} {:?}", o[i], o[j]); } }
        }
    }
}

fn standards_seite(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let r = Rect::new(x0() + 4.0, seite_oben(), cbreite() * 0.5 - 6.0, hoehe() - seite_oben() - 16.0);
    ui.card_titled(r, crate::inhalt::t("ui.pages.standards_und_kapitaen"), Theme::akzent());
    for (k, n) in [crate::inhalt::t("gb.schluessel.standard_elfmeter"), crate::inhalt::t("gb.schluessel.standard_freistoss_lang"), crate::inhalt::t("beob.stat.ecken"), crate::inhalt::t("hierarchie.rolle.kapitaen")].iter().enumerate() {
        let yy = r.y + 88.0 + k as f32 * 76.0;
        schuetze_zeile(ui, v, c, Rect::new(r.x, yy - 44.0, r.w, 76.0), n, c.schuetze(k as u8), k == 3 && c.std.kapitaen.is_some());
        if ui.button(Rect::new(r.x + r.w - 140.0, yy - 20.0, 126.0, 30.0), crate::inhalt::t("ui.pages.wechseln"), false) { c.schuetze_waehlen(k as u8); }
        if k == 3 && c.std.kapitaen.is_some() && ui.button(Rect::new(r.x + r.w - 276.0, yy - 20.0, 126.0, 30.0), crate::inhalt::t("ui.pages.binde_auto"), false) { c.std.kapitaen = None; c.hierarchie(); }
    }
    // the vice: fixed by the coach or, without a choice, whoever stands highest in the dressing room and plays
    let yy = r.y + 88.0 + 4.0 * 76.0;
    schuetze_zeile(ui, v, c, Rect::new(r.x, yy - 44.0, r.w, 76.0), crate::inhalt::t("hierarchie.rolle.vizekapitaen"), c.std.vize.and_then(|id| c.pid(id)), c.std.vize.is_some());
    if ui.button(Rect::new(r.x + r.w - 140.0, yy - 20.0, 126.0, 30.0), crate::inhalt::t("ui.pages.wechseln"), false) { c.vize_waehlen(); c.hierarchie(); }
    if c.std.vize.is_some() && ui.button(Rect::new(r.x + r.w - 276.0, yy - 20.0, 126.0, 30.0), crate::inhalt::t("ui.pages.binde_auto"), false) { c.std.vize = None; c.hierarchie(); }
    ui.paragraph(crate::inhalt::t("ui.pages.ohne_eigene_wahl_uebernimmt_der"), r.x + 14.0, r.y + 454.0, 15.0, r.w - 28.0, Theme::gedaempft());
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
        let mit = c.std.vorlagen_elf.get(i).is_some_and(Option::is_some);
        let n = if mit { format!("{n} · {}", crate::inhalt::t("ui.vorl.mit_elf")) } else { n.clone() }; // roh
        ui.text_passend(&n, r2.x + 14.0, yy, 17.0, r2.w - 276.0, 1, Theme::text());
        if ui.button(Rect::new(r2.x + r2.w - 250.0, yy - 20.0, 110.0, 30.0), crate::inhalt::t("ui.pages.laden"), false) { let text = c.vorlage_laden(i); v.toast(&text, true); }
        if ui.button(Rect::new(r2.x + r2.w - 130.0, yy - 20.0, 116.0, 30.0), crate::inhalt::t("md.ui.mail.loeschen"), false) { del = Some(i); }
    }
    if let Some(i) = del { c.vorlage_loeschen(i); }
    let yy = (r2.y + 360.0).max(r2.y + 112.0 + c.std.vorlagen.len() as f32 * 46.0 + 130.0);
    ui.text_semi(crate::inhalt::t("ui.pages.urteil_des_co_trainers"), r2.x + 14.0, yy, 16.0, Theme::akzent());
    for (k, l) in c.taktikurteil().iter().enumerate().take(4) { ui.paragraph(l, r2.x + 14.0, yy + 26.0 + k as f32 * 44.0, 15.0, r2.w - 28.0, Theme::text2()); }
}
/// One taker: his face, what he does and who he is; `zwei`: two buttons at the right.
fn schuetze_zeile(ui: &mut Ui, v: &mut View, c: &Career, r: Rect, was: &str, p: Option<usize>, zwei: bool) {
    let pl = p.map(|p| &c.world.players[p]);
    zeilen_grund(ui, r, pl.map_or("", |x| x.pos.as_str()), false);
    let (x, w) = (r.x + 78.0, r.w - 78.0 - if zwei { 290.0 } else { 156.0 });
    if let Some(pl) = pl { ui.player_photo(r.x + 42.0, r.y + r.h / 2.0, 27.0, pl.id, &pl.name); }
    ui.text_passend(was, x, r.y + 28.0, 15.0, w, 1, Theme::text2());
    let nm = ui.fit(pl.map_or("–", |x| x.name.as_str()), 21.0, w);
    ui.text_semi(&nm, x, r.y + 54.0, 21.0, Theme::text());
    if let Some(p) = p { name_link(ui, v, p, &nm, x, r.y + 54.0, 21.0); }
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
    let zh = ((r.h - 284.0) / zeilen.len().max(1) as f32).clamp(30.0, 42.0);
    for (k, kopf) in [t("ui.t9.k.wert"), t("ui.t9.k.einstellung"), t("ui.t9.k.grund")].iter().enumerate() { ui.text_semi(kopf, [x1, x2, x3][k], y, 13.0, Theme::gedaempft()); }
    ui.text_semi(t("ui.t9.k.stand"), r.x + r.w - 220.0, y, 13.0, Theme::gedaempft());
    y += 14.0;
    for z in &zeilen {
        y += zh;
        if y > r.y + r.h - 160.0 { break; }
        zeilen_grund(ui, Rect::new(r.x, y - 7.0 - zh / 2.0, r.w, zh), "", false);
        ui.text(t(&format!("ui.t9.n.{}", z.name)), x1, y - 2.0, 15.0, Theme::text());
        ui.text_semi(&z.wert, x2, y - 2.0, 15.0, Theme::akzent());
        ui.text_passend(&z.grund, x3, y - 2.0, 15.0, r.w * 0.4 - 16.0, 1, Theme::text2());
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
