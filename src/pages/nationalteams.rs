use super::*;

/// Nationalteams › Teams (Fabian 26.11.: own menu group, built like the club page): the nations on the left, the chosen
/// one on the right with its stadium, coach and squad.
pub(super) fn nationalteams_seite(ui: &mut Ui, v: &mut View, c: &mut Career) { nation_seite(ui, v, c, false) }
/// U21 › Teams: the same for the U21 squads.
pub(super) fn u21_seite(ui: &mut Ui, v: &mut View, c: &mut Career) { nation_seite(ui, v, c, true) }

/// The U21 coach of a nation: an invented name from the nation's own players (first name of one, surname of another),
/// fixed per nation.
fn u21_trainer(c: &Career, n: u16) -> String {
    let namen: Vec<&str> = c.world.players.iter().filter(|p| p.nat == n).map(|p| p.name.as_str()).filter(|x| x.contains(' ')).collect();
    if namen.len() < 2 { return String::new(); }
    let a = namen[(n as usize * 7) % namen.len()].split_whitespace().next().unwrap_or("");
    let b = namen[(n as usize * 13 + 5) % namen.len()].split_whitespace().last().unwrap_or("");
    format!("{a} {b}")
}

/// The competitions of the A teams (or the U21): from nationalwettbewerbe.toml, the tournaments and the Nations League.
fn wettbewerbe(u21: bool) -> Vec<serde_json::Value> {
    crate::regeln::wert("nationalwettbewerbe", crate::id("wettbewerb")).as_array().cloned().unwrap_or_default().into_iter().filter(|w| {
        let kz = w["kuerzel"].as_str().unwrap_or("");
        let jung = kz.starts_with(crate::id("u2")) || kz == "olympia";
        let fmt = w["format"].as_str().unwrap_or("");
        jung == u21 && (fmt == "gruppen_ko" || kz.ends_with("nations_league"))
    }).collect()
}

/// The place of a competition in the list of the page.
pub fn nt_nummer(kz: &str) -> usize { wettbewerbe(false).iter().position(|w| w["kuerzel"].as_str() == Some(kz)).unwrap_or(0) }
fn wb_titel(w: &serde_json::Value) -> String { crate::natturnier::wb_name(w["kuerzel"].as_str().unwrap_or(""), w["name"].as_str().unwrap_or("")) }

/// A tournament being played (or the last one): the group tables, the bracket or the matches with their scorers.
fn turnier_karte(ui: &mut Ui, v: &mut View, c: &Career, l: Rect, tu: &crate::natturnier::NatTurnier) {
    let t = crate::inhalt::t;
    let titel = if tu.stufe.is_empty() { crate::natturnier::wb_name(&tu.kz, &tu.name) } else { crate::natquali::stufe_name(&tu.stufe) };
    ui.card_titled(l, &crate::tf!("ui.nt.wb_naechste", titel, tu.jahr), Theme::akzent());
    // only the views this stage has
    let da: Vec<usize> = (0..3).filter(|i| match i { 0 => !tu.gruppen.is_empty(), 1 => tu.spiele.iter().any(|x| x.runde > 0), _ => true }).collect();
    let namen: Vec<&str> = da.iter().map(|&i| [t("ui.nt.ansicht.gruppen"), t("ui.nt.ansicht.ko"), t("ui.nt.ansicht.spiele")][i]).collect();
    let jetzt = da.iter().position(|i| *i == v.nt_ansicht).unwrap_or(0);
    let bw = 127.0 * da.len() as f32;
    let neu = ui.segment(Rect::new(l.x + l.w - bw - 16.0, l.y + 3.0, bw, 29.0), &namen, jetzt);
    if neu.is_some() { v.nt_scroll = 0; }
    v.nt_ansicht = da[neu.unwrap_or(jetzt)];
    let eigene: Vec<u16> = c.squad().into_iter().map(|p| c.world.players[p].nat).collect();
    let land = |n: u16| crate::natquali::nat_name(&c.world, n);
    let marke = |n: u16, r: Rect| if eigene.contains(&n) { rrect(r.x, r.y, r.w, r.h, 5.0, alpha(Theme::akzent(), 0.16)); };
    let tag = |x: &crate::natturnier::NatSpiel| crate::date::short(x.tag / crate::date::SEASON_DAYS, x.tag % crate::date::SEASON_DAYS);
    let stand = |x: &crate::natturnier::NatSpiel| if x.hg < 0 { "–".to_string() } else { format!("{}:{}", x.hg, x.ag) }; // roh
    let o = l.y + 56.0;
    match v.nt_ansicht {
        0 => {
            let durch: Vec<u16> = if tu.stufe.is_empty() { vec![] } else { c.world.stufe_weiter(tu) };
            let dritte: Vec<u16> = c.world.nat_dritte(tu).into_iter().take(tu.dritte()).map(|x| x.1.nat).collect();
            let sp = if tu.gruppen.len() > 9 { 4 } else { 3.min(tu.gruppen.len()).max(1) };
            let zeilen = tu.gruppen.len().div_ceil(sp);
            let (gw, gh) = ((l.w - 32.0) / sp as f32, (l.h - 66.0) / zeilen as f32);
            let zh = ((gh - 40.0) / tu.gruppen.iter().map(|g| g.len()).max().unwrap_or(4) as f32).clamp(16.0, 34.0);
            for g in 0..tu.gruppen.len() {
                let (x, y) = (l.x + 16.0 + (g % sp) as f32 * gw, o + 14.0 + (g / sp) as f32 * gh);
                let w = gw - 16.0;
                ui.text_semi(&crate::tf!("ui.nt.gruppe_kurz", ((b'A' + g as u8) as char).to_string()), x, y, 13.0, Theme::akzent());
                ui.text_right(&format!("{}   +/−   {}", t("ui.nt.tab.sp"), t("ui.nt.tab.pkt")), x + w, y, 11.0, Theme::gedaempft());
                for (i, z) in c.world.nat_gruppe(tu, g).iter().enumerate() {
                    let yy = y + 12.0 + zh / 2.0 + i as f32 * zh;
                    marke(z.nat, Rect::new(x - 4.0, yy - 4.5 - zh / 2.0 + 0.5, w + 8.0, zh - 1.0));
                    let weiter = i < tu.weiter() || i == 2 && dritte.contains(&z.nat) || durch.contains(&z.nat);
                    ui.text(&format!("{}.", i + 1), x, yy, 13.0, if weiter { Theme::gut() } else { Theme::gedaempft() });
                    ui.text(&ui.fit(&land(z.nat), 13.0, w - 104.0), x + 20.0, yy, 13.0, Theme::text());
                    ui.text_right(&format!("{}", z.sp), x + w - 62.0, yy, 13.0, Theme::text2());
                    ui.text_right(&format!("{:+}", z.t - z.g), x + w - 28.0, yy, 13.0, Theme::text2());
                    ui.text_right(&format!("{}", z.pkt), x + w, yy, 13.0, Theme::text());
                }
            }
        }
        1 => {
            // a column per round, each tie level with the two it comes from
            let runden = tu.spiele.iter().map(|x| x.runde).max().unwrap_or(0) as usize;
            let platz3 = |x: &crate::natturnier::NatSpiel| x.von.0.starts_with('L');
            let mut enden: Vec<u16> = tu.spiele.iter().filter(|x| x.runde as usize == runden && !platz3(x)).map(|x| x.nr).collect();
            enden.dedup();
            let mut spalten: Vec<Vec<u16>> = vec![enden];
            loop {
                let vor: Vec<u16> = spalten.last().unwrap().iter().filter_map(|nr| tu.spiele.iter().find(|x| x.runde > 0 && x.nr == *nr)).flat_map(|x| [&x.von.0, &x.von.1]).filter_map(|s| s.strip_prefix('W')?.parse().ok()).collect();
                if vor.is_empty() { break; }
                spalten.push(vor);
            }
            spalten.reverse();
            let (cw, h) = ((l.w - 32.0) / spalten.len().max(1) as f32, l.h - 90.0);
            let kasten = |ui: &Ui, nr: u16, r: Rect| {
                // over two legs: both results, seen from the home side of the second
                let beine: Vec<&crate::natturnier::NatSpiel> = tu.spiele.iter().filter(|y| y.runde > 0 && y.nr == nr).collect();
                let Some(x) = beine.last() else { return };
                rrect(r.x, r.y, r.w, r.h, 6.0, Theme::erhoehung());
                let sieg = tu.entschieden(x.nr).map(|e| e.0);
                for (i, (n, von, elf)) in [(x.h, &x.von.0, x.elf.map(|e| e.0)), (x.a, &x.von.1, x.elf.map(|e| e.1))].into_iter().enumerate() {
                    let tore: Vec<String> = beine.iter().filter(|y| y.hg >= 0).map(|y| if y.h == n { y.hg } else { y.ag }.to_string()).collect();
                    let tore = tore.join("  ");
                    let y = r.y + r.h * (0.25 + 0.5 * i as f32) + 4.5;
                    if n > 0 { marke(n, Rect::new(r.x, r.y + r.h * 0.5 * i as f32, r.w, r.h * 0.5)); }
                    let offen = match von.strip_prefix('W').or(von.strip_prefix('L')) { Some(_) => "–".into(), None => von.chars().take(1).chain("·".chars()).chain(von.chars().skip(1)).collect::<String>() }; // roh
                    ui.text(&ui.fit(&if n > 0 { land(n) } else { offen }, 12.0, r.w - 46.0), r.x + 8.0, y, 12.0, if n == 0 || sieg.is_some_and(|s| s != n) { Theme::gedaempft() } else { Theme::text() });
                    if !tore.is_empty() { ui.text_right(&match elf { Some(e) => format!("{tore} ({e})"), None => tore }, r.x + r.w - 8.0, y, 12.0, Theme::text()); }
                }
            };
            for (s, nr) in spalten.iter().enumerate() {
                let x = l.x + 16.0 + s as f32 * cw;
                let mehrere = spalten.last().is_some_and(|l| l.len() > 1);
                let titel = match nr.len() { _ if tu.stufe == "cnl_vf" => "ui.nt.runde.viertel", _ if mehrere && spalten.len() == 1 => "ui.nt.runde.playoff", _ if mehrere && s + 1 == spalten.len() => "ui.nt.runde.finale", _ if mehrere && s + 2 == spalten.len() => "ui.nt.runde.halb", 1 => "ui.nt.runde.finale", 2 => "ui.nt.runde.halb", 4 => "ui.nt.runde.viertel", 8 => "ui.nt.runde.achtel", _ => "ui.nt.runde.sechzehntel" };
                ui.text_semi(&ui.fit(t(titel), 12.0, cw - 12.0), x, o + 12.0, 12.0, Theme::akzent());
                let sh = h / nr.len() as f32;
                for (i, k) in nr.iter().enumerate() {
                    let bh = (sh - 6.0).min(46.0);
                    kasten(ui, *k, Rect::new(x, o + 22.0 + (i as f32 + 0.5) * sh - bh / 2.0, cw - 12.0, bh));
                }
                if nr.len() == 1 && runden > 1 {
                    if let Some(d) = tu.spiele.iter().find(|x| x.runde > 0 && platz3(x)) {
                        ui.text_semi(&ui.fit(t("ui.nt.runde.dritter"), 12.0, cw - 12.0), x, o + 22.0 + h * 0.72, 12.0, Theme::akzent());
                        kasten(ui, d.nr, Rect::new(x, o + 30.0 + h * 0.72, cw - 12.0, 46.0));
                    }
                }
            }
        }
        _ => {
            let mut sp: Vec<&crate::natturnier::NatSpiel> = tu.spiele.iter().filter(|x| x.h > 0 && x.a > 0).collect();
            // the next ones first, then the results, newest first
            sp.sort_by_key(|x| if x.hg < 0 { (0, x.tag) } else { (1, u32::MAX - x.tag) });
            let b = Rect::new(l.x, o - 6.0, l.w, l.h - 60.0);
            let platz = (b.h / 26.0).max(1.0) as usize;
            let (vor, rad) = (v.nt_scroll, crate::controller::rollt(ui, b));
            if rad != 0.0 { v.nt_scroll = (v.nt_scroll as i32 - rad.signum() as i32 * 3).clamp(0, sp.len().saturating_sub(platz) as i32) as usize; }
            crate::controller::liste(ui, b, vor, v.nt_scroll, sp.len(), platz);
            for (i, x) in sp.into_iter().skip(v.nt_scroll).take(platz).enumerate() {
                let y = o + 14.0 + i as f32 * 26.0;
                for (n, xx) in [(x.h, l.x + 92.0), (x.a, l.x + 92.0 + l.w * 0.28 + 50.0)] { marke(n, Rect::new(xx - 4.0, y - 16.0, l.w * 0.26, 22.0)); }
                ui.text(&tag(x), l.x + 16.0, y, 12.0, Theme::gedaempft());
                ui.text_right(&ui.fit(&land(x.h), 14.0, l.w * 0.26), l.x + 84.0 + l.w * 0.26, y, 14.0, Theme::text());
                let zusatz = match x.elf { Some((a, b)) => crate::tf!("ui.nt.elf", a, b), None if x.vl => t("ui.nt.vl").to_string(), None => String::new() };
                ui.text_semi(&stand(x), l.x + 96.0 + l.w * 0.26, y, 14.0, Theme::text());
                ui.text(&ui.fit(&land(x.a), 14.0, l.w * 0.26), l.x + 92.0 + l.w * 0.28 + 50.0, y, 14.0, Theme::text());
                let tore: Vec<String> = x.tore.iter().map(|&(p, m)| format!("{} {m}'", c.world.players[p].kurz())).collect(); // roh
                let xs = l.x + 100.0 + l.w * 0.54 + 50.0;
                ui.text(&ui.fit(&if zusatz.is_empty() { tore.join(", ") } else { format!("{zusatz} {}", tore.join(", ")) }, 12.0, l.x + l.w - xs - 12.0), xs, y, 12.0, Theme::text2());
            }
        }
    }
}

/// Nationalteams › Wettbewerbe (and the same for the U21): a dropdown with the tournaments; the next edition with its
/// groups once drawn (or the teams it would take today), and the winners so far. The Nations League shows its groups.
pub(super) fn nt_wettbewerbe(ui: &mut Ui, v: &mut View, c: &mut Career, u21: bool) {
    let t = crate::inhalt::t;
    let liste = wettbewerbe(u21);
    if liste.is_empty() { return; }
    let k = u21 as usize;
    let wahl = v.nt_wb[k].min(liste.len() - 1);
    let kz = liste[wahl]["kuerzel"].as_str().unwrap_or("");
    let mut lk = wettbewerb_look(c, &format!("NT_{kz}"), 9, "");
    seite_an(&mut lk);
    let _ = wettbewerb_banner(ui, Rect::new(x0() + 4.0, seite_oben(), cbreite(), 46.0), &lk, None, &wb_titel(&liste[wahl]));
    // the stages of its qualifiers, as far as they are drawn; two editions side by side are told apart by their year
    let stufen: Vec<crate::natturnier::NatTurnier> = if u21 { vec![] } else { c.world.nat_quali.iter().filter(|q| q.kz == kz).cloned().collect() };
    // the CONCACAF Nations League is nothing but its stages
    let nur_stufen = kz == "concacaf_nations_league" && !stufen.is_empty();
    if nur_stufen { v.nt_stufe = v.nt_stufe.max(1); }
    let mut felder = vec![Auswahl { r: Rect::new(x0() + cbreite() - 430.0, seite_oben() + 5.0, 420.0, 36.0), titel: t("zentrale.wettbewerbe").into(), items: liste.iter().map(wb_titel).collect(), sel: wahl }];
    if !stufen.is_empty() {
        let erste = (!nur_stufen).then(|| t(if kz == "nations_league" { "ui.nt.stufe_liga" } else { "ui.nt.stufe_endrunde" }).to_string());
        let items = erste.into_iter().chain(stufen.iter().map(|q| format!("{} {}", crate::natquali::stufe_name(&q.stufe), q.jahr))).collect();
        felder.push(Auswahl { r: Rect::new(x0() + cbreite() - 780.0, seite_oben() + 5.0, 340.0, 36.0), titel: t("ui.nt.stufe_wahl").into(), items, sel: (v.nt_stufe - nur_stufen as usize).min(stufen.len()) });
    }
    match auswahl_vorher(ui, v, &felder) { Some((0, i)) => { v.nt_wb[k] = i; v.nt_stufe = 0; } Some((_, i)) => { v.nt_stufe = i + nur_stufen as usize; v.nt_scroll = 0; } None => {} }
    let w = liste[v.nt_wb[k].min(liste.len() - 1)].clone();
    let name = w["name"].as_str().unwrap_or("").to_string();
    let anzeige = wb_titel(&w);
    let kz = w["kuerzel"].as_str().unwrap_or("");
    let top = seite_oben() + 54.0;
    if let Some(q) = v.nt_stufe.checked_sub(1).and_then(|i| stufen.get(i)).filter(|q| q.kz == kz) {
        turnier_karte(ui, v, c, Rect::new(x0() + 4.0, top, cbreite(), hoehe() - top - 16.0), q);
        auswahl_zeichnen(ui, v, &felder);
        return;
    }
    if kz == "nations_league" { nl_seite(ui, v, c, top); auswahl_zeichnen(ui, v, &felder); return; }
    if kz == "concacaf_nations_league" { ui.card_titled(Rect::new(x0() + 4.0, top, cbreite(), hoehe() - top - 16.0), &anzeige, Theme::akzent()); ui.text(t("ui.nl.noch_nicht"), x0() + 20.0, top + 64.0, 15.0, Theme::text2()); auswahl_zeichnen(ui, v, &felder); return; }
    let h = hoehe() - top - 16.0;
    let lw = cbreite() * 0.62;
    let (l, r) = (Rect::new(x0() + 4.0, top, lw, h), Rect::new(x0() + lw + 16.0, top, cbreite() - lw - 12.0, h));
    // the next edition
    let (jahr, _, _) = crate::date::ymd(c.world.season, c.world.day);
    let (erst, rh) = (w["erstes_jahr"].as_i64().unwrap_or(0) as i32, w["rhythmus"].as_i64().unwrap_or(4).max(1) as i32);
    let mut j = erst.max(jahr);
    while (j - erst) % rh != 0 { j += 1; }
    if let Some(r) = crate::natturnier::endrunden().iter().find(|r| r.kz == kz) {
        let heute = crate::game::abs_day(c.world.season, c.world.day);
        j = (jahr - 1..jahr + 8).find(|&y| r.beginn(y).is_some_and(|b| b + r.dauer() >= heute) && !c.world.turniere.iter().any(|x| x.jahr == y && x.name == name)).unwrap_or(j);
    }
    // being played, or over and the next one not drawn yet: the real tables, bracket and results
    let lauf = if u21 { None } else { c.world.nat_turniere.iter().find(|x| x.kz == kz && (!x.fertig || !c.world.turnier_lose.iter().any(|y| y.0 == name))).cloned() };
    if let Some(tu) = &lauf { turnier_karte(ui, v, c, l, tu); }
    let vb = w["verband"].as_str().unwrap_or("FIFA").to_string(); // roh
    let teams = w["teams"].as_u64().unwrap_or(16) as usize;
    if lauf.is_none() {
        ui.card_titled(l, &crate::tf!("ui.nt.wb_naechste", anzeige.clone(), j), Theme::akzent());
        ui.text(&crate::tf!("ui.nt.wb_fakten", vb.clone(), teams, rh), l.x + 16.0, l.y + 62.0, 14.0, Theme::text2());
    }
    let eigene: Vec<u16> = c.squad().into_iter().map(|p| c.world.players[p].nat).collect();
    let gruppen: Option<Vec<Vec<u16>>> = c.world.turnier_lose.iter().find(|x| x.0 == name && x.1 == j).map(|x| x.2.clone());
    let nat_zeile = |ui: &Ui, n: u16, x: f32, y: f32, w: f32| {
        if eigene.contains(&n) { rrect(x - 4.0, y - 16.0, w, 22.0, 5.0, alpha(Theme::akzent(), 0.16)); }
        ui.text(&ui.fit(&crate::nationen::name_anzeige(&c.world, n), 14.0, w - 10.0), x, y, 14.0, Theme::text());
    };
    match gruppen {
        _ if lauf.is_some() => {}
        Some(g) => {
            // the drawn groups, four columns
            let sp = 4usize;
            let gw = (l.w - 32.0) / sp as f32;
            for (i, gr) in g.iter().enumerate() {
                let (gx, gy) = (l.x + 16.0 + (i % sp) as f32 * gw, l.y + 96.0 + (i / sp) as f32 * 118.0);
                if gy > l.y + l.h - 100.0 { break; }
                ui.text_semi(&crate::tf!("ui.nt.gruppe_kurz", ((b'A' + i as u8) as char).to_string()), gx, gy, 13.0, Theme::akzent());
                for (z, &n) in gr.iter().enumerate() { nat_zeile(ui, n, gx, gy + 22.0 + z as f32 * 22.0, gw - 8.0); }
            }
        }
        None => {
            // not drawn yet: who would be there today, by ranking (A) or by the U21 squads' strength
            ui.paragraph(t("ui.nt.wb_noch_nicht"), l.x + 16.0, l.y + 92.0, 14.0, l.w - 32.0, Theme::text2());
            let mut nats: Vec<(u16, f32)> = c.world.nationalteams.iter().map(|x| x.nat).filter(|&n| (vb == "FIFA" || crate::nationalteams::verband(n) == vb) && !crate::nationen::name(&c.world, n).is_empty()).map(|n| (n, if u21 { u21_staerke(c, n) } else { c.world.fifa_punkte(n) })).collect();
            // finals with a match plan: exactly who would be in
            if let Some(f) = (!u21).then(|| c.world.turnier_teilnehmer(&w, j)).flatten() { nats = f.into_iter().map(|n| (n, c.world.fifa_punkte(n))).collect(); }
            nats.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            nats.truncate(teams);
            let sp = 3usize;
            let zeilen = nats.len().div_ceil(sp).max(1);
            let cw = (l.w - 32.0) / sp as f32;
            for (i, (n, _)) in nats.iter().enumerate() {
                let (x, y) = (l.x + 16.0 + (i / zeilen) as f32 * cw, l.y + 140.0 + (i % zeilen) as f32 * 22.0);
                if y > l.y + l.h - 10.0 { continue; }
                ui.text(&format!("{}.", i + 1), x, y, 12.0, Theme::gedaempft());
                nat_zeile(ui, *n, x + 30.0, y, cw - 36.0);
            }
        }
    }
    if u21 { ui.paragraph(t("ui.nt.u21_noch_nicht_gespielt"), l.x + 16.0, l.y + l.h - 30.0, 13.0, l.w - 32.0, Theme::gedaempft()); }
    // the winners so far
    ui.card_titled(r, t("ui.nt.geschichte"), Theme::gold());
    let mut y = r.y + 62.0;
    let sieger: Vec<_> = c.world.turniere.iter().rev().filter(|x| x.name == name).collect();
    if sieger.is_empty() { ui.text(t("ui.cup.keine"), r.x + 16.0, y, 14.0, Theme::gedaempft()); }
    for x in sieger {
        if y > r.y + r.h - 12.0 { break; }
        ui.text_semi(&format!("{}", x.jahr), r.x + 16.0, y, 14.0, Theme::akzent());
        ui.text(&ui.fit(&crate::nationen::name_anzeige(&c.world, x.sieger), 14.0, r.w * 0.45), r.x + 70.0, y, 14.0, Theme::text());
        if x.zweiter > 0 { ui.text(&ui.fit(&crate::tf!("ui.nt.wb_finale_gegen", crate::nationen::name_anzeige(&c.world, x.zweiter)), 12.0, r.w * 0.4), r.x + r.w * 0.58, y, 12.0, Theme::text2()); }
        y += 24.0;
    }
    auswahl_zeichnen(ui, v, &felder);
}
/// The strength of a nation's U21 squad: the mean of its best eleven.
fn u21_staerke(c: &Career, n: u16) -> f32 {
    let Some(t) = c.world.nationalteams.iter().find(|x| x.nat == n) else { return 0.0 };
    let mut o: Vec<f32> = t.u21.iter().map(|&p| c.world.players[p].ovr).collect();
    o.sort_by(|a, b| b.partial_cmp(a).unwrap());
    o.iter().take(11).sum::<f32>() / 11.0f32.min(o.len().max(1) as f32)
}

/// All nations with enough players by their points; equal points go by the nation's number, else they would swap places every frame.
fn weltrangliste(w: &crate::world::World) -> Vec<u16> {
    let mut zahl: std::collections::HashMap<u16, usize> = Default::default();
    for p in &w.players { if p.nat > 0 && p.team != -2 { *zahl.entry(p.nat).or_default() += 1; } }
    let mut nats: Vec<(f32, u16)> = zahl.into_iter().filter(|&(n, k)| k >= 16 || w.nationalteams.iter().any(|x| x.nat == n)).map(|x| x.0).filter(|&n| !crate::nationen::name(w, n).is_empty()).map(|n| (w.fifa_punkte(n), n)).collect();
    nats.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    nats.into_iter().map(|x| x.1).collect()
}
/// Nationalteams › Länder, built like the club page (Fabian 23.11.): the ranking on the left, on the right the nation's
/// hero with facts, the coach and his philosophy, titles and the squad by lines.
fn nation_seite(ui: &mut Ui, v: &mut View, c: &mut Career, u21: bool) {
    let t = crate::inhalt::t;
    let h = hoehe() - seite_oben() - 16.0;
    let lw = (cbreite() * 0.30).max(280.0);
    let l = Rect::new(x0() + 4.0, seite_oben(), lw, h);
    let r = Rect::new(x0() + lw + 16.0, seite_oben(), cbreite() - lw - 12.0, h);
    // every nation with enough players, also before the first international break (then ranked by strength)
    let mut nats = weltrangliste(&c.world);
    // the world rank before filtering, then grouped by confederation and sorted by strength or name (Fabian 23.11.)
    let weltrang: std::collections::HashMap<u16, usize> = nats.iter().enumerate().map(|(i, &n)| (n, i + 1)).collect();
    const VERBAENDE: [&str; 6] = ["UEFA", "CONMEBOL", "CONCACAF", "CAF", "AFC", "OFC"]; // roh
    ui.card_titled(l, t("ui.nt.rangliste"), Theme::gold());
    let alle = t("ui.wort.alle");
    let vt: Vec<&str> = std::iter::once(alle).chain(VERBAENDE.iter().copied()).collect();
    if let Some(i) = ui.segment(Rect::new(l.x + 8.0, l.y + 44.0, l.w - 16.0, 28.0), &vt, v.nt_verband) { v.nt_verband = i; v.nt_scroll = 0; }
    if let Some(i) = ui.segment(Rect::new(l.x + 8.0, l.y + 78.0, l.w - 16.0, 28.0), &[t("ui.nt.sort_staerke"), t("ui.nt.sort_name")], v.nt_sort) { v.nt_sort = i; }
    if v.nt_verband > 0 { nats.retain(|&n| crate::nationalteams::verband(n) == VERBAENDE[v.nt_verband - 1]); }
    if v.nt_sort == 1 { nats.sort_by_cached_key(|&n| crate::world::falten(&crate::nationen::name_anzeige(&c.world, n))); }
    let l = Rect::new(l.x, l.y + 68.0, l.w, l.h - 68.0);
    if nats.is_empty() { ui.paragraph(t("ui.nt.noch_keine"), l.x + 14.0, l.y + 60.0, 14.0, l.w - 28.0, Theme::text2()); return; }
    if nats.is_empty() { return; }
    let wahl = v.nt_wahl.filter(|n| nats.contains(n)).unwrap_or_else(|| { let e = c.world.land_nat(c.liga_vorgabe()); if nats.contains(&e) { e } else { nats[0] } });
    let platz = ((l.h - 60.0) / 26.0).max(1.0) as usize;
    let (vor, rad) = (v.nt_scroll, crate::controller::rollt(ui, l));
    if rad != 0.0 { v.nt_scroll = (v.nt_scroll as i32 - rad.signum() as i32 * 3).clamp(0, nats.len().saturating_sub(platz) as i32) as usize; }
    crate::controller::liste(ui, l, vor, v.nt_scroll, nats.len(), platz);
    for (i, &n) in nats.iter().enumerate().skip(v.nt_scroll).take(platz) {
        let rr = Rect::new(l.x + 6.0, l.y + 48.0 + (i - v.nt_scroll) as f32 * 26.0, l.w - 12.0, 24.0);
        if n == wahl { rrect(rr.x, rr.y, rr.w, rr.h, 6.0, alpha(Theme::akzent(), 0.16)); } else if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 6.0, Theme::erhoehung()); }
        ui.text(&format!("{}.", weltrang[&n]), rr.x + 6.0, rr.y + 17.0, 13.0, Theme::gedaempft());
        ui.text(&ui.fit(&crate::nationen::name_anzeige(&c.world, n), 14.0, rr.w * 0.6), rr.x + 44.0, rr.y + 17.0, 14.0, Theme::text());
        ui.text_right(&format!("{:.0}", c.world.fifa_punkte(n)), rr.x + rr.w - 8.0, rr.y + 17.0, 13.0, Theme::text2());
        if ui.hit(rr) { v.nt_wahl = Some(n); }
    }
    // the hero in a colour of the nation's own (no flag data yet: fixed from its number)
    ui.card(r);
    let farbe = macroquad::color::hsl_to_rgb((wahl as f32 * 0.137).fract(), 0.55, 0.32);
    let hero = Rect::new(r.x, r.y, r.w, 170.0);
    // the home ground of the national team, like the club page (Wikidata: the team's home venue)
    let bild = ui.stadion_bild(hero, 0xFFFF_0000 | wahl as u32, &format!("{} national football team", crate::nationen::englisch(&crate::nationen::name(&c.world, wahl)))); // roh
    gradient_h(hero.x, hero.y, hero.w, hero.h, alpha(farbe, if bild { 0.96 } else { 1.0 }), alpha(farbe, if bild { 0.25 } else { 0.7 }));
    let weiss = hex(0xffffff);
    let name = crate::nationen::name_anzeige(&c.world, wahl);
    let rang = weltrang[&wahl];
    let titel_name = if u21 { crate::tf!("ui.nt.u21_name", name.clone()) } else { name.clone() };
    ui.title(&ui.fit(&titel_name, 36.0, hero.w - 40.0), hero.x + 24.0, hero.y + 62.0, 36.0, weiss);
    let team = c.world.nationalteams.iter().find(|x| x.nat == wahl).cloned().unwrap_or_default();
    ui.text(&crate::tf!("ui.nt.held_zeile", crate::nationalteams::verband(wahl), rang, format!("{:.0}", c.world.fifa_punkte(wahl)), stufe_wort(c.world.nat_staerke(wahl))), hero.x + 24.0, hero.y + 92.0, 17.0, alpha(weiss, 0.9));
    let titel = c.world.turniere.iter().filter(|x| x.sieger == wahl).count();
    let chips = [crate::tf!("ui.nt.chip_bilanz", team.spiele, team.siege, team.remis, team.spiele.saturating_sub(team.siege + team.remis)), crate::tf!("ui.nt.chip_titel", titel), crate::tf!("ui.nt.chip_kader", if u21 { team.u21.len() } else { team.kader.len() })];
    let mut cx = hero.x + 24.0;
    for ch in chips { let w = ui.measure(&ch, 14.0) + 20.0; rrect(cx, hero.y + 114.0, w, 26.0, 13.0, alpha(BLACK, 0.35)); ui.text(&ch, cx + 10.0, hero.y + 132.0, 14.0, weiss); cx += w + 8.0; }
    let sp = r.w * 0.42;
    let links = Rect::new(r.x + 16.0, hero.y + hero.h + 14.0, sp - 24.0, r.h - hero.h - 24.0);
    let rechts = Rect::new(r.x + sp + 8.0, hero.y + hero.h + 14.0, r.w - sp - 22.0, r.h - hero.h - 24.0);
    // the coach and what he looks for (Teil 2.2)
    let tr = crate::nationalteams::trainer(&c.world, wahl);
    let mut y = links.y;
    ui.text_semi(&t(if u21 { "ui.nt.u21_trainer" } else { "ui.verein.trainer" }).to_uppercase(), links.x, y + 12.0, 13.0, Theme::akzent());
    let tn = if u21 { u21_trainer(c, wahl) } else { tr.name.clone() };
    ui.text_semi(if tn.is_empty() { t("ui.nt.trainer_unbekannt") } else { &tn }, links.x, y + 36.0, 16.0, Theme::text());
    y += 50.0;
    if u21 { y = ui.paragraph(t("ui.nt.u21_philosophie"), links.x, y + 12.0, 13.0, links.w, Theme::text2()); }
    for (k, w) in if u21 { vec![] } else { vec![("treue", tr.treue), ("form", tr.form), ("spielzeit", tr.spielzeit), ("jugend", tr.jugend), ("liga", tr.liga), ("disziplin", tr.disziplin)] } { // roh
        ui.text(t(&format!("ui.nt.phil.{k}")), links.x, y + 12.0, 13.0, Theme::text2());
        ui.bar(links.x + links.w * 0.45, y + 4.0, links.w * 0.55, 8.0, w, Theme::akzent());
        y += 22.0;
    }
    y += 12.0;
    ui.text_semi(&t("ui.nt.geschichte").to_uppercase(), links.x, y + 12.0, 13.0, Theme::akzent());
    y += 30.0;
    let erfolge: Vec<_> = c.world.turniere.iter().rev().filter(|x| x.sieger == wahl || x.zweiter == wahl).collect();
    if erfolge.is_empty() { ui.text(t("ui.cup.keine"), links.x, y + 6.0, 14.0, Theme::gedaempft()); }
    for x in erfolge { if y > links.y + links.h - 20.0 { break; } ui.text(&ui.fit(&crate::tf!(if x.sieger == wahl { "ui.nt.erfolg_sieg" } else { "ui.nt.erfolg_finale" }, x.jahr, crate::natturnier::wb_name(crate::natturnier::kz_von(&x.name), &x.name)), 14.0, links.w), links.x, y + 6.0, 14.0, Theme::text()); y += 20.0; }
    // the squad by lines, own players marked; a click opens the profile
    ui.text_semi(&t("ui.nt.aktueller_kader").to_uppercase(), rechts.x, rechts.y + 12.0, 13.0, Theme::akzent());
    let mut kader = if u21 { team.u21.clone() } else { team.kader.clone() };
    kader.sort_by_cached_key(|&p| (part_of(&c.world.players[p].pos), -c.staerke_schluessel(p)));
    if kader.is_empty() { ui.paragraph(t("ui.nt.kein_kader"), rechts.x, rechts.y + 40.0, 14.0, rechts.w, Theme::text2()); }
    // column heads, and a gap with the line's name between keepers, defence, midfield and attack
    if !kader.is_empty() {
        ui.text(t("ui.wort.gross_name"), rechts.x + 80.0, rechts.y + 40.0, 12.0, Theme::gedaempft());
        ui.text(t("ui.wort.gross_verein"), rechts.x + rechts.w * 0.52, rechts.y + 40.0, 12.0, Theme::gedaempft());
        ui.text_right(t("ui.nt.spiele_kurz"), rechts.x + rechts.w - 52.0, rechts.y + 40.0, 12.0, Theme::gedaempft());
    }
    let ra = Rect::new(rechts.x - 6.0, rechts.y + 46.0, rechts.w + 12.0, rechts.h - 46.0);
    let sr = bereich(ui, v, ra);
    let mut yy = rechts.y + 48.0 - sr;
    let mut klick = None;
    let mut teil_vor = usize::MAX;
    for p in kader {
        let pl = &c.world.players[p];
        let teil = part_of(&pl.pos) as usize;
        if teil != teil_vor { if teil_vor != usize::MAX { yy += 6.0; } draw_rectangle(rechts.x, yy, rechts.w, 1.0, Theme::kontur()); yy += 4.0; teil_vor = teil; }
        let rr = Rect::new(rechts.x, yy, rechts.w, 24.0);
        if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, Theme::erhoehung()); }
        ui.pos_tag(rr.x + 4.0, rr.y + 12.0, pos_de(&pl.pos));
        let eigen = pl.team == c.own as i32;
        ui.player_photo(rr.x + 62.0, rr.y + 12.0, 10.5, pl.id, &pl.name);
        ui.text(&ui.fit(&pl.name, 14.0, rr.w * 0.52 - 88.0), rr.x + 80.0, rr.y + 17.0, 14.0, if eigen { Theme::gold_text() } else { Theme::text() });
        let club = if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { String::new() };
        ui.text(&ui.fit(&club, 13.0, rr.w * 0.3), rr.x + rr.w * 0.52, rr.y + 17.0, 13.0, Theme::text2());
        ui.text_right(&format!("{}", pl.profil.laenderspiele), rr.x + rr.w - 52.0, rr.y + 17.0, 13.0, Theme::text2());
        staerke_schmal(ui, c, p, rr.x + rr.w - 18.0, rr.y + 12.0, 30.0);
        if ui.hit(rr) { klick = Some(p); }
        yy += 26.0;
    }
    bereich_ende(ra, sr, yy);
    if let Some(p) = klick { v.modal = Modal::Player(p); }
}

/// The Nations League (Fabian 24.11.): every group of the chosen league with its table and the results by matchday;
/// nations with our players marked, their squad of the last window as faces.
fn nl_seite(ui: &mut Ui, v: &mut View, c: &mut Career, top: f32) {
    use crate::inhalt::t;
    let r = Rect::new(x0() + 4.0, top, cbreite(), hoehe() - top - 16.0);
    if c.world.nl.is_empty() { ui.card_titled(r, t("ui.nl.seite"), Theme::akzent()); ui.text(t("ui.nl.noch_nicht"), r.x + 16.0, r.y + 64.0, 15.0, Theme::text2()); return; }
    let ligen = ["A", "B", "C", "D"];
    let n_ligen = c.world.nl.iter().map(|g| g.liga as usize + 1).max().unwrap_or(1);
    let refs: Vec<String> = (0..n_ligen).map(|k| crate::tf!("ui.nl.liga", ligen[k])).collect();
    let rr: Vec<&str> = refs.iter().map(|x| x.as_str()).collect();
    let wahl = v.nt_verband.min(n_ligen - 1);
    if let Some(k) = ui.segment(Rect::new(r.x, r.y, 120.0 * n_ligen as f32, 34.0), &rr, wahl) { v.nt_verband = k; }
    let eigene: Vec<u16> = c.squad().into_iter().map(|p| c.world.players[p].nat).collect();
    let gruppen: Vec<crate::nationalteams::NlGruppe> = c.world.nl.iter().filter(|g| g.liga as usize == wahl).cloned().collect();
    let sp = 2usize;
    let gw = (r.w - 12.0) / sp as f32;
    let gh = ((r.h - 50.0) / gruppen.len().div_ceil(sp).max(1) as f32 - 12.0).max(150.0);
    for (k, g) in gruppen.iter().enumerate() {
        let gr = Rect::new(r.x + (k % sp) as f32 * (gw + 12.0), r.y + 46.0 + (k / sp) as f32 * (gh + 12.0), gw, gh);
        if gr.y > r.y + r.h { break; }
        ui.card_titled(gr, &crate::tf!("ui.nl.gruppe", ligen[wahl], k + 1), Theme::akzent());
        let tab = c.world.nl_tabelle(g);
        for (i, row) in tab.iter().enumerate() {
            let y = gr.y + 64.0 + i as f32 * 24.0;
            if eigene.contains(&row.0) { rrect(gr.x + 8.0, y - 17.0, gr.w * 0.55, 22.0, 5.0, alpha(Theme::akzent(), 0.16)); }
            ui.text(&format!("{}. {}", i + 1, crate::nationen::name_anzeige(&c.world, row.0)), gr.x + 16.0, y, 14.0, Theme::text());
            ui.text_right(&format!("{}  {}:{}  {}", row.1, row.5, row.6, row.7), gr.x + gr.w * 0.55, y, 14.0, Theme::text2());
        }
        // the results, newest matchday first
        let mut gespielt: Vec<&crate::nationalteams::NlSpiel> = g.spiele.iter().filter(|x| x.hg >= 0).collect();
        gespielt.sort_by_key(|x| std::cmp::Reverse(x.runde));
        for (i, x) in gespielt.iter().take(((gh - 70.0) / 20.0) as usize).enumerate() {
            let y = gr.y + 64.0 + i as f32 * 20.0;
            let kurz = |n: u16| crate::nationen::name_anzeige(&c.world, n).chars().take(12).collect::<String>();
            ui.text(&ui.fit(&format!("{}. {} {}:{} {}", x.runde + 1, kurz(x.h), x.hg, x.ag, kurz(x.a)), 12.0, gr.w * 0.42), gr.x + gr.w * 0.57, y, 12.0, Theme::text2());
        }
    }
}

#[cfg(test)]
mod tests {
    /// Nations with the same points keep their order from frame to frame.
    #[test]
    fn gleiche_punkte_flackern_nicht() {
        let mut w = crate::world::testwelt(7);
        // the built-in world knows only a few nations: sixteen, each with players enough
        for (i, p) in w.players.iter_mut().enumerate() { p.nat = 200 + (i % 16) as u16; }
        let nats = super::weltrangliste(&w);
        assert!(nats.len() > 5, "{nats:?}");
        for &n in &nats { w.nat_punkte.insert(n, 1500.0); }
        let mut soll = nats;
        soll.sort_unstable();
        for _ in 0..20 { assert_eq!(super::weltrangliste(&w), soll); }
    }
}
