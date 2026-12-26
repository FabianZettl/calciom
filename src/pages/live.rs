use super::*;

pub(super) const INTRO_DAUER: f32 = 2.6;
/// The cut-scene before kick-off: stadium in the dark, both crests slide in, "VS", the competition, then "Anpfiff!".
pub(super) fn match_intro(ui: &mut Ui, c: &Career, mv: &MatchView, r: Rect, t: f32) {
    let aus = if t > INTRO_DAUER - 0.4 { (INTRO_DAUER - t) / 0.4 } else { 1.0 };
    draw_rectangle(r.x, r.y, r.w, r.h, alpha(hex(0x0b0f17), 0.94 * aus));
    let (h, a) = (mv.res.h, mv.res.a);
    let ein = |d: f32| { let x = ((t - d) / 0.5).clamp(0.0, 1.0); 1.0 - (1.0 - x).powi(3) };
    let (ch, ca) = paar_farben(c, h, a);
    let my = r.y + r.h * 0.42;
    let lx = r.x + r.w * 0.27 - (1.0 - ein(0.1)) * r.w * 0.4;
    let rx = r.x + r.w * 0.73 + (1.0 - ein(0.25)) * r.w * 0.4;
    draw_circle(lx, my, 86.0, alpha(ch, 0.35 * aus));
    draw_circle(rx, my, 86.0, alpha(ca, 0.35 * aus));
    ui.club_crest(lx, my, 64.0, c.world.clubs[h].id, ch, &c.world.clubs[h].short);
    ui.club_crest(rx, my, 64.0, c.world.clubs[a].id, ca, &c.world.clubs[a].short);
    let wcol = alpha(hex(0xffffff), aus);
    for (n, x) in [(&c.world.clubs[h].name, lx), (&c.world.clubs[a].name, rx)] { ui.text_center(n, x, my + 110.0, 24.0, alpha(hex(0xffffff), aus * ein(0.5))); }
    let vs = crate::id("VS");
    let g = 60.0 * ein(0.6);
    if g > 1.0 { ui.title(vs, r.x + r.w / 2.0 - ui.measure_title(vs, g) / 2.0, my + g * 0.35, g, wcol); }
    if t > 1.5 {
        let k = ((t - 1.5) / 0.3).clamp(0.0, 1.0);
        let anpfiff = crate::inhalt::t("gl.anpfiff");
        let gr = 30.0 + 20.0 * k;
        ui.title(anpfiff, r.x + r.w / 2.0 - ui.measure_title(anpfiff, gr) / 2.0, r.y + r.h * 0.82, gr, alpha(Theme::gold(), aus * k));
    }
}

/// The own eleven on the pitch at the shown minute: starting eleven, substitutions done, red cards gone.
pub(super) fn aktuelle_elf(mv: &MatchView, side: u8) -> Vec<usize> {
    let mut elf: Vec<usize> = (if side == 0 { &mv.res.xi_h } else { &mv.res.xi_a }).iter().map(|x| x.1).collect();
    for e in mv.res.events.iter().filter(|e| e.side == side && (e.min as f32) <= mv.minute) {
        match e.kind { 5 => { if let (Some(i), Some(on)) = (elf.iter().position(|&p| p == e.pid), e.pid2) { elf[i] = on; } } 3 => elf.retain(|&p| p != e.pid), _ => {} }
    }
    elf
}

/// Interventions: mentality, a shout, a substitution; each draws the rest of the match again from this minute (world.rs rest_neu).
/// A player's grade as it stands at `minute`: the events so far count at once, the rest of the final grade grows with the
/// clock, so at the final whistle it is the match grade.
pub fn live_note(res: &MatchResult, p: usize, minute: f32) -> f32 {
    let Some(&(_, ende)) = res.ratings.iter().find(|x| x.0 == p) else { return 6.25 };
    let wert = |e: &MatchEvent| -> f32 { match e.kind { 0 if e.pid == p => 0.9, 0 if e.pid2 == Some(p) => 0.5, 1 if e.pid == p => -1.2, 2 if e.pid == p => -0.2, 3 if e.pid == p => -1.4, _ => 0.0 } };
    let bisher: f32 = res.events.iter().filter(|e| e.min as f32 <= minute).map(wert).sum();
    let alle: f32 = res.events.iter().map(wert).sum();
    let anteil = (minute / 90.0).clamp(0.0, 1.0);
    (6.55 + bisher + (ende - 6.55 - alle) * anteil).clamp(3.0, 10.0)
}
/// Stamina in the match: fitness at kick-off minus what his minutes on the pitch so far have cost.
pub fn live_kraft(res: &MatchResult, side: u8, p: usize, minute: f32, fit: f32) -> f32 {
    let rein = res.events.iter().find(|e| e.side == side && e.kind == 5 && e.pid2 == Some(p) && e.min as f32 <= minute).map_or(0.0, |e| e.min as f32);
    (fit - crate::world::FATIGUE_PER_MATCH * 1.4 * (minute.min(90.0) - rein).max(0.0) / 90.0).clamp(0.0, 100.0)
}
/// What runs beside our match: our score, the other matches, our minute (simulated or in FL27).
/// MatchEvent kind of a final whistle elsewhere (Nebenher::meldungen); never stored in a result.
pub const ENDE: u8 = 250;
pub struct Nebenher<'a> { pub eigen: (usize, usize, i32, i32), pub andere: Vec<(usize, usize, &'a MatchResult)>, pub minute: f32 }
/// News from another ground: home, away, score after it, event, when it fell (minutes after midnight, half-time included).
pub type Meldung = (usize, usize, (i32, i32), MatchEvent, f32);
/// Minute `min` of a match kicked off at `zeit` as minutes after midnight. Half-time is 15 minutes; 0 = 15:30, see zeit_text.
fn uhr_von(zeit: u16, min: f32) -> f32 { (if zeit == 0 { 930.0 } else { zeit as f32 }) + if min <= 45.0 { min } else { min + 15.0 } }
/// The minute of a match kicked off at `zeit` when ours (kicked off at `eigen`, minutes after midnight) is in `minute`:
/// None = not yet, 90 = over. Half-time is 15 minutes.
pub fn andere_minute(eigen: u16, zeit: u16, minute: f32) -> Option<f32> {
    let t = uhr_von(eigen, minute) - uhr_von(zeit, 0.0);
    if t < 0.0 || (t == 0.0 && uhr_von(zeit, 0.0) > uhr_von(eigen, 0.0)) { None } else if t <= 45.0 { Some(t) } else { Some((t - 15.0).clamp(45.0, 90.0)) }
}
/// The goals of a match so far, per side; an own goal carries the side it counts for.
fn tore_bis(res: &MatchResult, m: f32) -> (i32, i32) {
    let t = |s: u8| res.events.iter().filter(|e| e.min as f32 <= m && e.kind <= 1 && e.side == s).count() as i32;
    // a league without details knows only the result: it shows with the final whistle
    if res.events.is_empty() && m >= 90.0 { (res.hg as i32, res.ag as i32) } else { (t(0), t(1)) }
}
impl<'a> Nebenher<'a> {
    pub fn aus_spiel(mv: &'a MatchView) -> Self {
        let (hg, ag) = tore_bis(&mv.res, mv.minute);
        Nebenher { eigen: (mv.res.h, mv.res.a, hg, ag), andere: mv.parallel.iter().map(|(h, a, r)| (*h, *a, r)).collect(), minute: mv.minute }
    }
    pub fn aus_fl27(c: &'a Career, h: usize, a: usize, stand: [u32; 2], minute: f32) -> Self {
        let andere = c.vorab.iter().filter(|x| x.0 == c.abs()).flat_map(|x| x.1.iter().map(|(_, r)| (r.h, r.a, r))).collect();
        Nebenher { eigen: (h, a, stand[0] as i32, stand[1] as i32), andere, minute }
    }
    /// Kick-off for the clock of the other grounds: European nights in CET (their times are shown in local time, an
    /// English 20:00 kicks off with the 21:00 elsewhere).
    pub(crate) fn zeit(c: &Career, h: usize, a: usize) -> u16 {
        let heute = |f: &&Fixture| f.day == c.world.day && f.h == h && f.a == a;
        if let Some(f) = c.world.leagues[c.league()].fixtures.iter().find(heute) { return f.zeit; }
        c.world.cups.iter().filter(|k| (1..=3).contains(&k.kind)).flat_map(|k| k.fx.iter()).find(|x| heute(&&x.f)).map_or(0, |x| if x.f.zeit == 0 || x.neutral { x.f.zeit } else { (x.f.zeit as i64 - 60 * c.world.zeitzone(h)).max(1) as u16 })
    }
    /// The table of our match's competition before the day's matches; empty for a knock-out match.
    pub fn rang_vorher(&self, c: &Career) -> Vec<Row> {
        let leer = Nebenher { eigen: (self.eigen.0, self.eigen.1, -1, -1), andere: self.andere.clone(), minute: f32::MIN };
        leer.rang(c).map_or(vec![], |x| x.1)
    }
    /// The live table our match counts for, with the European cup it belongs to (None: the league). No table at all for
    /// a knock-out match or another competition.
    pub fn rang(&self, c: &Career) -> Option<(Option<usize>, Vec<Row>)> {
        let heute = |f: &Fixture| f.day == c.world.day && f.h == self.eigen.0 && f.a == self.eigen.1;
        if c.world.leagues[c.league()].fixtures.iter().any(heute) { return Some((None, c.world.table_live(c.league(), &self.live(c)))); }
        let ci = c.world.cups.iter().position(|k| (1..=3).contains(&k.kind) && k.fx.iter().any(|x| x.stage < 10 && heute(&x.f)))?;
        Some((Some(ci), c.world.cup_table_live(ci, &self.live(c))))
    }
    fn minute_von(&self, c: &Career, h: usize, a: usize) -> Option<f32> { andere_minute(Self::zeit(c, self.eigen.0, self.eigen.1), Self::zeit(c, h, a), self.minute) }
    /// The scores of this moment for World::table_live; a match not kicked off yet counts as not played.
    pub fn live(&self, c: &Career) -> Vec<(usize, usize, i32, i32)> {
        self.andere.iter().map(|&(h, a, res)| match self.minute_von(c, h, a) { Some(m) => { let (x, y) = tore_bis(res, m); (h, a, x, y) } None => (h, a, -1, -1) }).chain(std::iter::once(self.eigen)).collect()
    }
    /// The time of day in our match's minute, on the clock of `Meldung`.
    pub fn uhr(&self, c: &Career) -> f32 { uhr_von(Self::zeit(c, self.eigen.0, self.eigen.1), self.minute) }
    /// The matches that kicked off before ours: home, away, score now, their minute (None: over).
    pub fn frueher_begonnen(&self, c: &Career) -> Vec<(usize, usize, (i32, i32), Option<u32>)> {
        let an = |h, a| uhr_von(Self::zeit(c, h, a), 0.0);
        let eigen = an(self.eigen.0, self.eigen.1);
        self.andere.iter().filter(|x| an(x.0, x.1) < eigen).filter_map(|&(h, a, res)| self.minute_von(c, h, a).map(|m| (h, a, tore_bis(res, m), (m < 90.0).then_some(m as u32)))).collect()
    }
    /// The goals on the other grounds so far, in the order they fell on the clock.
    pub fn tore(&self, c: &Career) -> Vec<Meldung> { self.meldungen(c).into_iter().filter(|x| x.3.kind <= 1).collect() }
    /// Goals, red cards and final whistles (kind ENDE, the final score) on the other grounds so far, in clock order.
    pub fn meldungen(&self, c: &Career) -> Vec<Meldung> {
        let mut v = vec![];
        for &(h, a, res) in &self.andere {
            let Some(m) = self.minute_von(c, h, a) else { continue };
            let zeit = Self::zeit(c, h, a);
            let mut st = (0, 0);
            let mut ev: Vec<&MatchEvent> = res.events.iter().filter(|e| (e.kind <= 1 || e.kind == 3) && e.min as f32 <= m).collect();
            ev.sort_by_key(|e| e.min);
            for e in ev {
                if e.kind <= 1 { if e.side == 0 { st.0 += 1; } else { st.1 += 1; } }
                v.push((h, a, st, e.clone(), uhr_von(zeit, e.min as f32)));
            }
            if m >= 90.0 { v.push((h, a, tore_bis(res, 90.0), MatchEvent { min: 90, side: 0, kind: ENDE, pid: 0, pid2: None }, uhr_von(zeit, 90.0))); }
        }
        // in the same minute the final whistle comes last
        v.sort_by(|a, b| a.4.total_cmp(&b.4).then((a.3.kind == ENDE).cmp(&(b.3.kind == ENDE))));
        v
    }
}
/// The live table of our league: the real table with today's matches at the score of this minute (Fabian 24.11.).
pub(crate) fn live_tabelle(ui: &mut Ui, c: &Career, n: &Nebenher, r: Rect) {
    let live = n.live(c);
    let rang = n.rang(c).map_or_else(|| c.world.table_live(c.league(), &live), |x| x.1);
    let zh = ((r.h - 10.0) / rang.len().max(1) as f32).clamp(14.0, 24.0);
    // a table too long for the place (36 clubs in Europe) shows the part around our club
    let platz = (r.h / zh) as usize;
    let von = rang.iter().position(|z| z.club == c.own).unwrap_or(0).saturating_sub(platz / 2).min(rang.len().saturating_sub(platz));
    for (i, z) in rang.iter().enumerate().skip(von) {
        let y = r.y + (i - von) as f32 * zh;
        if y + zh > r.y + r.h { break; }
        let t = z.club;
        let spielt = live.iter().any(|x| x.2 >= 0 && (x.0 == t || x.1 == t));
        if t == c.own { rrect(r.x, y, r.w, zh - 2.0, 4.0, alpha(Theme::akzent(), 0.15)); }
        ui.text(&format!("{}", i + 1), r.x + 6.0, y + zh * 0.72, 12.0, Theme::text2());
        ui.club_crest(r.x + 34.0, y + zh * 0.45, zh * 0.36, c.world.clubs[t].id, club_color(c, t).0, &c.world.clubs[t].short);
        ui.text(&ui.fit(&c.world.clubs[t].name, 12.0, r.w - 150.0), r.x + 52.0, y + zh * 0.72, 12.0, if spielt { Theme::text() } else { Theme::text2() });
        ui.text_right(&format!("{:+}", z.gf - z.ga), r.x + r.w - 44.0, y + zh * 0.72, 12.0, Theme::text2());
        ui.text_right(&format!("{}", z.pts), r.x + r.w - 6.0, y + zh * 0.72, 12.0, Theme::text());
    }
}
/// The other matches of our league today, at the score of this minute, with the last scorer; before kick-off its time.
pub(crate) fn parallel_liste(ui: &mut Ui, c: &Career, n: &Nebenher, r: Rect) {
    if n.andere.is_empty() { ui.paragraph(crate::inhalt::t("ui.live.keine_parallel"), r.x, r.y + 20.0, 14.0, r.w, Theme::text2()); return; }
    for (i, &(h, a, res)) in n.andere.iter().enumerate() {
        let y = r.y + i as f32 * 52.0;
        if y + 48.0 > r.y + r.h { break; }
        let m = n.minute_von(c, h, a);
        let letztes = m.and_then(|m| res.events.iter().filter(|e| e.kind <= 1 && e.min as f32 <= m).max_by_key(|e| e.min));
        let frisch = letztes.is_some_and(|e| m.unwrap_or(0.0) < 90.0 && m.unwrap_or(0.0) - e.min as f32 <= 3.0);
        rrect(r.x, y, r.w, 46.0, 8.0, if frisch { alpha(Theme::gut(), 0.18) } else { Theme::erhoehung() });
        ui.club_crest(r.x + 18.0, y + 16.0, 10.0, c.world.clubs[h].id, club_color(c, h).0, &c.world.clubs[h].short);
        ui.text(&ui.fit(&c.world.clubs[h].name, 13.0, r.w * 0.36), r.x + 34.0, y + 21.0, 13.0, Theme::text());
        let mitte = match m { Some(m) => { let (hg, ag) = tore_bis(res, m); format!("{hg}:{ag}") } None => crate::ligaregeln::zeit_text(Nebenher::zeit(c, h, a)) };
        ui.title(&mitte, r.x + r.w / 2.0 - ui.measure_title(&mitte, 22.0) / 2.0, y + 26.0, 22.0, if m.is_some() { Theme::text() } else { Theme::text2() });
        ui.text_right(&ui.fit(&c.world.clubs[a].name, 13.0, r.w * 0.36), r.x + r.w - 34.0, y + 21.0, 13.0, Theme::text());
        ui.club_crest(r.x + r.w - 18.0, y + 16.0, 10.0, c.world.clubs[a].id, club_color(c, a).0, &c.world.clubs[a].short);
        let mut unten = match m { None => String::new(), Some(m) if m >= 90.0 => crate::inhalt::t("ui.neben.beendet").to_string(), Some(m) => format!("{m:.0}'") };
        // the club the goal counts for after the scorer (an own goal: the other club), dr_Primus 17.12.
        if let Some(e) = letztes { unten = format!("{unten} · {}' {} ({})", e.min, c.world.players[e.pid].name, c.world.clubs[if e.side == 0 { h } else { a }].short); }
        ui.text_center(&ui.fit(&unten, 11.0, r.w - 20.0), r.x + r.w / 2.0, y + 41.0, 11.0, Theme::text2());
    }
}
/// Day, time of day looked at last, the goal shown (since, text, club) and since when the overview shows.
#[derive(Default)]
struct Melder { tag: Option<u32>, uhr: f32, seit: f64, text: String, club: usize, uebersicht: f64 }
impl Melder {
    /// True at the first look at a match (also when it starts again): what fell before stays quiet.
    fn neu(&mut self, tag: u32, uhr: f32) -> bool {
        let neu = self.tag != Some(tag) || uhr + 10.0 < self.uhr;
        if neu { *self = Melder { tag: Some(tag), uhr, ..Default::default() }; }
        neu
    }
}
thread_local! { static MELDUNG: std::cell::RefCell<Melder> = Default::default(); }
/// Preview: the latest goal of the other grounds shows at once.
pub fn tormeldung_vorschau(c: &Career) { MELDUNG.with(|m| *m.borrow_mut() = Melder { tag: Some(c.abs()), ..Default::default() }); }
/// A goal on another ground, shown for a few seconds at the lower right of `r` (feature "tormeldungen"). At the first look
/// the scores of the matches that began before ours, once; their goals from before stay quiet.
pub(crate) fn tormeldung(ui: &mut Ui, c: &Career, n: &Nebenher, r: Rect) {
    if !c.feature("tormeldungen") { return; } // roh
    let tore = n.tore(c);
    let jetzt = crate::ui::jetzt();
    let (text, club, liste) = MELDUNG.with(|m| {
        let m = &mut *m.borrow_mut();
        let uhr = n.uhr(c);
        if m.neu(c.abs(), uhr) { m.uebersicht = jetzt; }
        if let Some((h, a, st, e, _)) = tore.last().filter(|t| t.4 > m.uhr) {
                m.seit = jetzt;
                m.club = if e.side == 0 { *h } else { *a };
                m.text = crate::tf!("ui.neben.tor", c.world.clubs[*h].name, st.0, st.1, c.world.clubs[*a].name, e.min, format!("{} · {}", c.world.players[e.pid].name, c.world.clubs[m.club].short));
        }
        m.uhr = m.uhr.max(uhr);
        let liste = m.uebersicht > 0.0 && jetzt - m.uebersicht < crate::regeln::f("live_spiel", "tv_uebersicht_sekunden") as f64; // roh
        if m.seit > 0.0 && jetzt - m.seit < 5.0 { (m.text.clone(), m.club, liste) } else { (String::new(), 0, liste) }
    });
    if liste { uebersicht(ui, c, &crate::tv::uebersicht(c, n), r); }
    if text.is_empty() { return; }
    let w = 460.0_f32.min(r.w - 20.0);
    let k = Rect::new(r.x + r.w - w - 10.0, r.y + r.h - 62.0, w, 52.0);
    let col = club_color(c, club).0;
    ui.rahmen(k);
    rrect(k.x, k.y, k.w, k.h, 10.0, Theme::flaeche());
    rrect(k.x, k.y, 6.0, k.h, 3.0, col);
    ui.club_crest(k.x + 30.0, k.y + 26.0, 14.0, c.world.clubs[club].id, col, &c.world.clubs[club].short);
    ui.text_semi(crate::inhalt::t("ui.neben.titel"), k.x + 54.0, k.y + 20.0, 12.0, Theme::akzent());
    ui.text(&ui.fit(&text, 14.0, k.w - 64.0), k.x + 54.0, k.y + 40.0, 14.0, Theme::text());
}

/// The scores of the matches that began before ours, above the place of the goal note.
fn uebersicht(ui: &mut Ui, c: &Career, l: &[(usize, usize, (i32, i32), Option<u32>)], r: Rect) {
    if l.is_empty() { return; }
    let (w, h) = (460.0_f32.min(r.w - 20.0), 34.0 + 26.0 * l.len() as f32);
    let k = Rect::new(r.x + r.w - w - 10.0, r.y + r.h - 70.0 - h, w, h);
    ui.rahmen(k);
    rrect(k.x, k.y, k.w, k.h, 10.0, Theme::flaeche());
    ui.text_semi(crate::inhalt::t("ui.tv.anderswo"), k.x + 14.0, k.y + 20.0, 12.0, Theme::akzent());
    let (mitte, platz) = (k.x + (w - 50.0) / 2.0, (w - 50.0) / 2.0 - 66.0);
    for (i, (h, a, st, min)) in l.iter().enumerate() {
        let y = k.y + 46.0 + i as f32 * 26.0;
        for (x, t) in [(k.x + 22.0, *h), (k.x + w - 72.0, *a)] { ui.club_crest(x, y - 5.0, 9.0, c.world.clubs[t].id, club_color(c, t).0, &c.world.clubs[t].short); }
        ui.text(&ui.fit(&c.world.clubs[*h].name, 13.0, platz), k.x + 38.0, y, 13.0, Theme::text());
        ui.text_center(&format!("{}:{}", st.0, st.1), mitte, y, 15.0, Theme::text());
        ui.text_right(&ui.fit(&c.world.clubs[*a].name, 13.0, platz), k.x + w - 88.0, y, 13.0, Theme::text());
        ui.text_right(&min.map_or_else(|| crate::inhalt::t("ui.tv.endstand").to_string(), |m| format!("{m}'")), k.x + w - 12.0, y, 12.0, Theme::text2()); // roh
    }
}

/// The tactics during the match: a style or single sliders, at work at once, and what works at the moment.
pub(super) fn live_taktik(ui: &mut Ui, v: &mut View, c: &mut Career, mv: &mut MatchView, r: Rect) {
    use crate::taktik9::{IDEEN, REGLER};
    let t = |k: &str| crate::inhalt::t(k);
    let mut neu = false;
    let jetzt = c.plan_jetzt();
    for zeile in 0..2usize {
        let namen: Vec<&str> = (0..5).map(|i| t(&format!("ui.t9.idee.{}", IDEEN[zeile * 5 + i]))).collect();
        let sel = if jetzt.idee as usize / 5 == zeile && !jetzt.angepasst { jetzt.idee as usize % 5 } else { 99 };
        if let Some(i) = ui.segment(Rect::new(r.x, r.y + zeile as f32 * 30.0, r.w, 26.0), &namen, sel) { c.stil_waehlen(zeile * 5 + i); neu = true; }
    }
    let mut y = r.y + 66.0;
    for name in [REGLER[0], REGLER[1], REGLER[2], REGLER[5], REGLER[7], REGLER[8]] {
        let j = REGLER.iter().position(|x| *x == name).unwrap();
        let w = jetzt.regler[j];
        ui.text(t(&format!("ui.t9.r.{name}")), r.x, y + 16.0, 13.0, Theme::text2());
        if let Some(i) = ui.segment(Rect::new(r.x + r.w * 0.24, y, r.w * 0.44, 22.0), &["1", "2", "3", "4", "5"], w as usize - 1) { c.t9 = jetzt.clone(); c.t9.aktiv = true; c.t9.regler[j] = i as u8 + 1; c.t9.angepasst = true; c.taktik9_anwenden(); neu = true; }
        ui.text(&ui.fit(t(&format!("ui.t9.r.{name}.{w}")), 12.0, r.w * 0.29), r.x + r.w * 0.70, y + 16.0, 12.0, Theme::text());
        y += 26.0;
    }
    if neu {
        let m = mv.minute;
        if let Some(o) = mv.offen.as_mut() { o.geaendert = Some(m); }
        v.toast(&crate::tf!("ui.offen.umgestellt", m as u32), true);
        takt(c, mv, true);
    }
    ui.text_semi(t("ui.offen.wirkt"), r.x, y + 20.0, 13.0, Theme::gedaempft());
    y += 40.0;
    let Some(o) = &mv.offen else { return };
    if o.gruende.is_empty() { ui.paragraph(t("ui.offen.nichts"), r.x, y, 13.0, r.w, Theme::text2()); }
    for (g, gut) in &o.gruende {
        if y > r.y + r.h - 4.0 { break; }
        draw_circle(r.x + 5.0, y - 4.0, 4.0, if *gut { Theme::gut() } else { Theme::problem() });
        ui.text(&ui.fit(g, 13.0, r.w - 18.0), r.x + 16.0, y, 13.0, Theme::text());
        y += 19.0;
    }
}

pub(super) fn eingriffe(ui: &mut Ui, v: &mut View, c: &mut Career, mv: &mut MatchView, r: Rect) {
    let side = if mv.res.h == c.own { 0u8 } else if mv.res.a == c.own { 1 } else { return };
    let m = mv.minute.floor() as u8;
    let mut neu = false;
    ui.text_semi(crate::inhalt::t("ui.live.mentalitaet"), r.x, r.y + 14.0, 13.0, Theme::gedaempft());
    let opts = [crate::inhalt::t("ui.live.ment.0"), crate::inhalt::t("ui.live.ment.1"), crate::inhalt::t("ui.live.ment.2")];
    if let Some(i) = ui.segment(Rect::new(r.x, r.y + 20.0, r.w, 30.0), &opts, (mv.eingriff.mentalitaet + 1) as usize) {
        mv.eingriff.mentalitaet = i as i8 - 1;
        v.toast(&crate::tf!("ui.live.log.ment", m, opts[i]), true);
        neu = true;
    }
    ui.text_semi(crate::inhalt::t("ui.live.zurufe"), r.x, r.y + 70.0, 13.0, Theme::gedaempft());
    let frei = mv.minute - mv.eingriff.zuruf_min >= 10.0 || mv.eingriff.zuruf_min == 0.0;
    let bw = (r.w - 16.0) / 3.0;
    for (k, key) in [crate::id("antreiben"), crate::id("beruhigen"), crate::id("konzentration"), crate::id("fluegel"), crate::id("pressing"), crate::id("zeit")].iter().enumerate() {
        let br = Rect::new(r.x + (k % 3) as f32 * (bw + 8.0), r.y + 76.0 + (k / 3) as f32 * 36.0, bw, 30.0);
        if ui.button(br, &ui.fit(crate::inhalt::t(&format!("ui.live.zuruf.{key}")), 13.0, bw - 8.0), false) {
            if !frei { v.toast(crate::inhalt::t("ui.live.zuruf.warten"), false); continue; }
            mv.eingriff.zuruf_min = mv.minute.max(0.1);
            // a shout works for a while, then it is used up (offen.rs)
            if let Some(o) = mv.offen.as_mut() { o.zuruf = Some((k, mv.minute + crate::regeln::f("taktikwirkung", "offen.zuruf_dauer"))); }
            v.toast(&crate::tf!("ui.live.log.zuruf", m, crate::inhalt::t(&format!("ui.live.zuruf.{key}"))), true);
            neu = true;
        }
    }
    // substitution: a click on a player on the pitch, then on one from the bench
    let regel = c.wechsel_regel();
    let wechsel = mv.res.events.iter().filter(|e| e.side == side && e.kind == 5 && (e.min as f32) <= mv.minute).count();
    let fenster_frei = regel.fenster_frei(&mv.res.events, side, m.max(1));
    ui.text_semi(&crate::tf!("ui.live.wechsel", wechsel, regel.max), r.x, r.y + 162.0, 13.0, Theme::gedaempft());
    let elf = aktuelle_elf(mv, side);
    let gespielt: Vec<usize> = mv.res.events.iter().filter(|e| e.side == side && e.kind == 5).flat_map(|e| [Some(e.pid), e.pid2]).flatten().collect();
    let start: Vec<usize> = (if side == 0 { &mv.res.xi_h } else { &mv.res.xi_a }).iter().map(|x| x.1).collect();
    let bank: Vec<usize> = c.bank_fuer(&start).into_iter().filter(|p| !elf.contains(p) && !gespielt.contains(p) && c.world.verfuegbar(*p)).collect();
    let spw = (r.w - 8.0) / 2.0;
    let zh = ((r.h - 176.0) / 11.0).clamp(15.0, 26.0);
    let platz = ((r.h - 172.0) / zh).max(0.0) as usize;
    for (k, &p) in elf.iter().take(platz).enumerate() {
        let rr = Rect::new(r.x, r.y + 170.0 + k as f32 * zh, spw, zh - 2.0);
        let sel = mv.eingriff.raus == Some(p);
        if sel { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, alpha(Theme::problem(), 0.2)); } else if ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, Theme::ueberlagerung()); }
        let pl = &c.world.players[p];
        // live grade and stamina so a substitution can be judged (Fabian 23.11.)
        let (note, kraft) = (live_note(&mv.res, p, mv.minute), pl.fit - (pl.fit - live_kraft(&mv.res, side, p, mv.minute, pl.fit)) * crate::offen::verbrauch(&c.plan_jetzt()));
        let rechts = 64.0;
        ui.pos_tag(rr.x + 2.0, rr.y + zh * 0.5, pos_de(&pl.pos));
        ui.player_photo(rr.x + 52.0, rr.y + zh * 0.46, zh * 0.42, pl.id, &pl.name);
        ui.text(&ui.fit(&pl.name, 13.0, spw - rechts - 72.0), rr.x + 66.0, rr.y + zh * 0.7, 13.0, Theme::text());
        ui.text_right(&format!("{note:.1}"), rr.x + spw - 36.0, rr.y + zh * 0.7, 12.0, Theme::note(note));
        ui.text_right(&format!("{kraft:.0}%"), rr.x + spw - 4.0, rr.y + zh * 0.7, 11.0, if kraft < 60.0 { Theme::problem() } else if kraft < 75.0 { Theme::achtung() } else { Theme::text2() });
        if ui.hit(rr) { mv.eingriff.raus = if sel { None } else { Some(p) }; }
    }
    let mut bank_s = bank.clone();
    bank_s.sort_by(|a, b| { let (p, q) = (&c.world.players[*a], &c.world.players[*b]); crate::pesdb::pos_index(&p.pos).cmp(&crate::pesdb::pos_index(&q.pos)).then(q.ovr.partial_cmp(&p.ovr).unwrap()) });
    for (k, &p) in bank_s.iter().take(platz).enumerate() {
        let rr = Rect::new(r.x + spw + 8.0, r.y + 170.0 + k as f32 * zh, spw, zh - 2.0);
        let aktiv = mv.eingriff.raus.is_some() && wechsel < regel.max as usize && fenster_frei;
        if aktiv && ui.hover(rr) { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, alpha(Theme::gut(), 0.2)); }
        let pl = &c.world.players[p];
        ui.pos_tag(rr.x + 2.0, rr.y + zh * 0.5, pos_de(&pl.pos));
        ui.player_photo(rr.x + 52.0, rr.y + zh * 0.46, zh * 0.42, pl.id, &pl.name);
        ui.text(&ui.fit(&pl.name, 13.0, spw - 126.0), rr.x + 66.0, rr.y + zh * 0.7, 13.0, if aktiv { Theme::text() } else { Theme::text2() });
        ui.text_right(&format!("{:.0} · {:.0}%", crate::wertung::jetzt(pl), pl.fit), rr.x + spw - 4.0, rr.y + zh * 0.7, 11.0, Theme::text2());
        if !fenster_frei && mv.eingriff.raus.is_some() && wechsel < regel.max as usize && ui.hit(rr) { v.toast(crate::inhalt::t("ui.live.fenster_leer"), false); }
        if aktiv && ui.hit(rr) {
            let raus = mv.eingriff.raus.take().unwrap();
            // whoever changes himself leaves nothing to the co-trainer
            mv.res.events.retain(|e| !(e.side == side && e.kind == 5 && e.min > m));
            mv.res.events.push(MatchEvent { min: m.max(1), side, kind: 5, pid: raus, pid2: Some(p) });
            v.toast(&crate::tf!("ui.live.log.wechsel", m, pl.name.clone(), c.world.players[raus].name.clone()), true);
            ui.play(crate::id("klick"));
            neu = true;
        }
    }
    if neu { takt(c, mv, true); }
}

// ================================================================ Spieltag
/// The ticker's wording of an event: a variant fixed by minute and player, so a line keeps its words while it stays
/// on screen, and the same kind of event reads differently across a match (Fabian 23.11.: no repeats).
pub(super) fn ticker_key(basis: &str, e: &MatchEvent) -> String { let n = crate::inhalt::varianten(basis); crate::inhalt::variante_key(basis, (e.min as usize * 7 + e.pid * 13) % n) }
/// Both sides as they stand at the shown minute, for the scenes.
fn seiten(c: &Career, mv: &MatchView) -> [crate::szene::Seite; 2] {
    std::array::from_fn(|s| {
        let club = if s == 0 { mv.res.h } else { mv.res.a };
        let elf = crate::szene::elf_um(&mv.res, s as u8, mv.minute);
        crate::szene::Seite { elf, plan: c.szenen_plan(club, &elf, if club == c.own { mv.eingriff.mentalitaet } else { mv.offen.as_ref().map_or(0, |o| o.gegner_ment) }, mv.offen.as_ref().map(|o| &o.gegner)) }
    })
}
/// The clock of the simulated match with its scenes: before a goal or a chance the clock stops and the scene is
/// played, the score changes when it is over; in between the play goes on. At turbo speed only the goals are shown.
pub(super) fn uhr(c: &mut Career, mv: &mut MatchView, dt: f32) {
    uhr_lauf(c, mv, dt);
    // a new block of minutes: what comes is drawn from how things stand now (offen.rs)
    if mv.szene.as_ref().is_none_or(|z| z.ereignis.is_none()) { takt(c, mv, false); }
}
/// Draw the minutes to come from the state of play: at the start of a block, or at once after an intervention.
fn takt(c: &mut Career, mv: &mut MatchView, sofort: bool) {
    let Some(mut o) = mv.offen.take() else { return };
    let m = mv.minute;
    c.offen_takt(&mut mv.res, m, &mut o, &mut mv.eingriff.mentalitaet, sofort);
    mv.offen = Some(o);
}
/// The way to the final whistle without pictures.
pub(super) fn zum_abpfiff(c: &mut Career, mv: &mut MatchView) {
    if let Some(mut o) = mv.offen.take() { c.offen_zu_ende(&mut mv.res, mv.minute, &mut o, &mut mv.eingriff.mentalitaet); mv.offen = Some(o); }
    mv.minute = 91.0; mv.halbzeit = 2; mv.szene = None;
}
fn uhr_lauf(c: &Career, mv: &mut MatchView, dt: f32) {
    // CALCIOM_SZENE=<kind>|<seconds>: the first scene of that kind held at that moment (preview)
    if let Some((art, t)) = std::env::var("CALCIOM_SZENE").ok().and_then(|x| x.split_once('|').map(|(a, t)| (a.to_string(), t.parse::<f32>().unwrap_or(0.0)))) {
        if mv.szene.is_none() {
            let se = seiten(c, mv);
            let z = if art == crate::id("ruhe") { Some(crate::szene::ruhe(&se, 0, 1)) } else { mv.res.events.iter().filter(|e| crate::szene::ist_moment(e)).map(|e| crate::szene::moment(&mv.res, e, &se, 1)).find(|z| z.art == art) };
            mv.szene = z;
        }
        if let Some(z) = mv.szene.as_mut() { z.t = t; if let Some(e) = &z.ereignis { mv.minute = e.min as f32 - 0.01; } }
        return;
    }
    let takt = match mv.speed { v if v <= 0.0 => 0.0, v if v <= 1.0 => 1.0, v if v <= 2.0 => 1.5, v if v <= 4.0 => 2.2, _ => 3.0 };
    let saat = (c.abs() as u64) << 40 ^ (mv.res.h as u64) << 20 ^ mv.res.a as u64;
    if let Some(z) = mv.szene.as_mut() { z.t += dt * takt; }
    let laeuft = mv.szene.as_ref().is_some_and(|z| z.ereignis.is_some());
    if laeuft {
        let z = mv.szene.as_ref().unwrap();
        if !z.vorbei() { return; }
        let e = z.ereignis.clone().unwrap();
        if e.kind <= 1 { mv.eingriff.tor_szene = mv.szene.clone(); } // to see it again
        mv.gezeigt.push((e.min, e.side, e.kind, e.pid));
    }
    let neu = if laeuft { mv.minute } else { mv.minute + dt * 0.75 * mv.speed };
    // the next event to show; a second one in the same minute follows before the clock goes on
    let naechstes = if mv.speed <= 0.0 && !laeuft { None } else {
        let bis = if laeuft { mv.minute + 0.02 } else { neu };
        mv.res.events.iter().find(|e| crate::szene::ist_moment(e) && (mv.speed <= 4.0 || e.kind <= 1) && e.min as f32 > mv.minute && e.min as f32 <= bis && !mv.gezeigt.contains(&(e.min, e.side, e.kind, e.pid))).cloned()
    };
    if let Some(e) = naechstes {
        mv.minute = e.min as f32 - 0.01;
        let mut se = seiten(c, mv);
        // came on in this very minute: the eleven after the substitution
        if !se.iter().any(|s| s.elf.contains(&Some(e.pid))) { mv.minute = e.min as f32; se = seiten(c, mv); mv.minute -= 0.01; }
        let z = crate::szene::moment(&mv.res, &e, &se, saat);
        mv.szene = Some(z.nach(mv.szene.as_ref()));
        return;
    }
    mv.minute = if laeuft { mv.minute.ceil() } else { neu };
    if mv.szene.as_ref().is_none_or(|z| z.vorbei()) {
        let k = (mv.minute * 100.0) as u64;
        // who has the ball: by the match's possession
        let heim = crate::mensch::zufall(&["szene", &k.to_string(), &saat.to_string()]) * 100.0 < mv.res.possession as f32; // roh
        let z = crate::szene::ruhe(&seiten(c, mv), if heim { 0 } else { 1 }, saat ^ k);
        mv.szene = Some(z.nach(mv.szene.as_ref()));
    }
}
/// The pitch with the running scene: both elevens, the ball, passes and what is going on.
pub(super) fn spielfeld(ui: &mut Ui, c: &Career, mv: &MatchView, r: Rect) {
    use crate::szene::{B, L};
    ui.tafel(r);
    let f = ((r.w - 20.0) / (L + 5.0)).min((r.h - 46.0) / (B + 2.0));
    let (px, py) = (r.x + (r.w - L * f) / 2.0, r.y + 8.0 + f);
    let (x, y) = (|v: f32| px + v * f, |v: f32| py + v * f);
    rrect(px - 2.4 * f, py - f, (L + 4.8) * f, (B + 2.0) * f, 6.0, hex(0x1e5a35));
    for i in (0..10).step_by(2) { draw_rectangle(x(i as f32 * 10.5), y(0.0), 10.5 * f, B * f, hex(0x226440)); }
    let lc = Color::new(1.0, 1.0, 1.0, 0.45);
    let kasten = |a: f32, b: f32, w: f32, h: f32| draw_rectangle_lines(x(a), y(b), w * f, h * f, 2.0, lc);
    kasten(0.0, 0.0, L, B);
    for s in [0.0, 1.0] {
        kasten(s * (L - 16.5), 13.84, 16.5, 40.32);
        kasten(s * (L - 5.5), 24.84, 5.5, 18.32);
        kasten(if s == 0.0 { -2.0 } else { L }, 30.34, 2.0, 7.32);
    }
    draw_line(x(L / 2.0), y(0.0), x(L / 2.0), y(B), 1.5, lc);
    draw_circle_lines(x(L / 2.0), y(B / 2.0), 9.15 * f, 1.5, lc);
    let Some(z) = &mv.szene else { return };
    let farben: [Color; 2] = paar_farben(c, mv.res.h, mv.res.a).into();
    // the passes of the scene so far
    if z.ereignis.is_some() {
        for s in z.strecken.iter().filter(|s| !s.halten && s.von < z.t) {
            let (p, q) = (z.ball(s.von), z.ball(s.bis.min(z.t) - 0.001));
            draw_line(x(p.0), y(p.1), x(q.0), y(q.1), 1.8, if s.b.is_none() { alpha(Theme::gold(), 0.9) } else { Color::new(1.0, 1.0, 1.0, 0.45) });
        }
    }
    let (alle, am_ball) = (z.jetzt(), z.am_ball());
    for s in 0..2 {
        let club = if s == 0 { mv.res.h } else { mv.res.a };
        for i in 0..11 {
            let Some(p) = z.elf[s][i] else { continue };
            let o = alle[s][i];
            let (sx, sy, g) = (x(o.x), y(o.y), (1.25 * f).max(5.0));
            let col = if i == 0 { hex(if s == 0 { 0xe3c53d } else { 0x2b2f36 }) } else { farben[s] };
            draw_circle(sx, sy, g, col);
            draw_circle_lines(sx, sy, g, 1.6, if club == c.own { Theme::gold() } else { WHITE });
            if am_ball == Some((s, i)) {
                let n = &c.world.players[p].name;
                let n = n.split_whitespace().last().unwrap_or(n);
                let w = ui.measure(n, 13.0);
                rrect(sx - w / 2.0 - 5.0, sy - g - 19.0, w + 10.0, 17.0, 4.0, Color::new(0.0, 0.0, 0.0, 0.55));
                ui.text_center(n, sx, sy - g - 6.0, 13.0, WHITE);
            }
        }
    }
    let b = z.ball_jetzt();
    draw_circle(x(b.0), y(b.1), (0.6 + 0.35 * b.2) * f, WHITE);
    draw_circle_lines(x(b.0), y(b.1), (0.6 + 0.35 * b.2) * f, 1.2, BLACK);
    // what is shown, and how it ended
    let unten = r.y + r.h - 12.0;
    if let Some(e) = &z.ereignis {
        let club = if e.side == 0 { mv.res.h } else { mv.res.a };
        ui.text_semi(&format!("{}' {} · {}", e.min, c.world.clubs[club].short, crate::inhalt::t(&format!("ui.szene.{}", z.art))), r.x + 16.0, unten, 16.0, Theme::text());
        if z.t >= z.ende.0 {
            let t = crate::inhalt::t(match z.aus { Some(crate::statistik::TOR) => "tk.tor", Some(crate::statistik::GEHALTEN) => "ui.szene.gehalten", _ => "ui.szene.daneben" });
            let gr = 34.0;
            let w = ui.measure_title(t, gr);
            rrect(r.x + r.w / 2.0 - w / 2.0 - 18.0, y(2.0), w + 36.0, 50.0, 10.0, if z.aus == Some(crate::statistik::TOR) { farben[e.side as usize] } else { Color::new(0.0, 0.0, 0.0, 0.6) });
            let schrift = if z.aus == Some(crate::statistik::TOR) { on(farben[e.side as usize]) } else { WHITE };
            ui.title(t, r.x + r.w / 2.0 - w / 2.0, y(2.0) + 37.0, gr, schrift);
        }
    } else { ui.text(crate::inhalt::t("ui.szene.ruhe"), r.x + 16.0, unten, 15.0, Theme::text2()); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uhr_zeigt_jedes_tor_und_kommt_an() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let mut w = crate::world::testwelt(7);
        for k in 0..6usize {
            let res = w.play(0, 1 + k, 0, None, None);
            for (speed, alle) in [(1.0, true), (4.0, true), (12.0, false)] {
                let mut mv = MatchView { res: res.clone(), minute: 0.0, speed, phase: 1, ended_at: 0.0, manual: (0, 0), manual_open: false, halbzeit: 2, wirkung: vec![], nach_gesagt: false, angesprochen: vec![], vorlauf: 0, eingriff: Default::default(), vor_pause: 1.0, duell: vec![], parallel: vec![], szene: None, gezeigt: vec![], offen: Some(c.offen_start(&res)) };
                let (mut t, mut vor) = (0.0, 0.0);
                while mv.minute < 91.0 {
                    uhr(&mut c, &mut mv, 1.0 / 30.0);
                    // the score never changes while its scene is still running
                    if let Some(e) = mv.szene.as_ref().and_then(|z| z.ereignis.clone()) { assert!(mv.minute < e.min as f32); }
                    assert!(mv.minute >= vor - 0.02, "{} < {vor}", mv.minute);
                    vor = mv.minute;
                    t += 1.0 / 30.0;
                    assert!(t < 1200.0, "stuck at {}", mv.minute); // roh
                }
                let soll = mv.res.events.iter().filter(|e| crate::szene::ist_moment(e) && (alle || e.kind <= 1)).map(|e| (e.min, e.side, e.kind, e.pid)).collect::<std::collections::HashSet<_>>().len();
                assert_eq!(mv.gezeigt.len(), soll, "speed {speed}"); // roh
                eprintln!("Tempo {speed}: {t:.0} s, {soll} Szenen"); // roh
            }
        }
    }
}

#[cfg(test)]
mod neben_tests {
    use super::*;
    /// Kai 25.12.: two players praised before kick-off stood in the talk after the match, without their buttons.
    #[test]
    fn ansprache_nach_dem_spiel_beginnt_neu() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let res = crate::world::testwelt(7).play(0, 1, 0, None, None);
        let mut mv = MatchView { res: res.clone(), minute: 0.0, speed: 1.0, phase: 0, ended_at: 0.0, manual: (0, 0), manual_open: false, halbzeit: 0, wirkung: vec![], nach_gesagt: false, angesprochen: vec![], vorlauf: 2, eingriff: Default::default(), vor_pause: 1.0, duell: vec![], parallel: vec![], szene: None, gezeigt: vec![], offen: Some(c.offen_start(&res)) };
        // the last word before kick-off: praise for two with an average grade, "morale +2" each
        for p in c.squad().into_iter().take(2) { let w = c.spieler_ansprechen(p, true, 6.75); assert!(w.contains("+2"), "{w}"); mv.wirkung.push(w); mv.angesprochen.push(p); }
        mv.phase = 1;
        zum_abpfiff(&mut c, &mut mv);
        assert_eq!((mv.angesprochen.len(), mv.wirkung.len()), (2, 2), "still those from before the match");
        mv.neue_ansprache();
        assert!(mv.angesprochen.is_empty() && mv.wirkung.is_empty(), "everybody can be spoken to after the match");
    }
    #[test]
    fn andere_anstosszeiten() {
        let u = |h: u16, m: u16| h * 60 + m;
        // the same kick-off: the same minute, also at 0
        for m in [0.0, 30.0, 45.0, 46.0, 90.0] { assert_eq!(andere_minute(u(15, 30), u(15, 30), m), Some(m)); }
        // ours at 18:30: the 15:30 matches are over, the 20:30 one has not begun
        assert_eq!(andere_minute(u(18, 30), u(15, 30), 0.0), Some(90.0));
        assert_eq!(andere_minute(u(18, 30), u(20, 30), 90.0), None);
        // half an hour later: not begun at 30', first half at 40', we are at the break: theirs goes on
        assert_eq!(andere_minute(u(15, 30), u(16, 0), 30.0), None);
        assert_eq!(andere_minute(u(15, 30), u(16, 0), 40.0), Some(10.0));
        assert_eq!(andere_minute(u(15, 30), u(16, 0), 60.0), Some(45.0));
        assert_eq!(andere_minute(u(15, 30), u(16, 0), 90.0), Some(60.0));
        assert_eq!(andere_minute(0, u(15, 30), 10.0), Some(10.0), "no time set means 15:30");
    }
    #[test]
    fn live_stand_und_tore_der_anderen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let l = c.league();
        let own = c.own;
        let i = c.world.leagues[l].fixtures.iter().position(|f| f.h == own || f.a == own).unwrap();
        let eig = c.world.leagues[l].fixtures[i];
        c.world.day = eig.day;
        for f in c.world.leagues[l].fixtures.iter_mut() { f.zeit = 930; }
        let spiele: Vec<Fixture> = c.world.leagues[l].fixtures.iter().filter(|f| f.day == eig.day && f.h != own && f.a != own).copied().take(2).collect();
        for f in c.world.leagues[l].fixtures.iter_mut() { if f.day == eig.day && f.h == spiele[1].h && f.a == spiele[1].a { f.zeit = 1230; } }
        let e = |min, side, kind| MatchEvent { min, side, kind, pid: 0, pid2: None };
        let r = |f: &Fixture, ev: Vec<MatchEvent>| MatchResult { h: f.h, a: f.a, hg: 1, ag: 1, events: ev, ..Default::default() };
        // an own goal carries the side it counts for
        let (a, b) = (r(&spiele[0], vec![e(20, 0, 1), e(70, 1, 0)]), r(&spiele[1], vec![e(5, 0, 0)]));
        let n = Nebenher { eigen: (eig.h, eig.a, 0, 0), andere: vec![(a.h, a.a, &a), (b.h, b.a, &b)], minute: 60.0 };
        let live = n.live(&c);
        assert_eq!(live, vec![(a.h, a.a, 1, 0), (b.h, b.a, -1, -1), (eig.h, eig.a, 0, 0)]);
        let tore = n.tore(&c);
        assert_eq!((tore.len(), tore[0].2), (1, (1, 0)));
        let t = c.world.table_live(l, &live);
        let z = |k: usize| t.iter().find(|r| r.club == k).map(|r| (r.p, r.pts)).unwrap();
        assert_eq!((z(a.h), z(b.h), z(eig.h)), ((1, 3), (0, 0), (1, 1)));
    }
    /// Fabian 25.12.: matches over, running, at our time and later, seen from our kick-off at 18:30 to our full time.
    #[test]
    fn frueher_gleichzeitig_spaeter() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let (l, own) = (c.league(), c.own);
        let eig = *c.world.leagues[l].fixtures.iter().find(|f| f.h == own || f.a == own).unwrap();
        c.world.day = eig.day;
        // four others on our day, whatever the plan of the test league says
        let mut sp: Vec<Fixture> = vec![];
        for f in c.world.leagues[l].fixtures.iter_mut().filter(|f| f.h != own && f.a != own) { if sp.len() < 4 && sp.iter().all(|s| s.h != f.h) { f.day = eig.day; sp.push(*f); } }
        let zeiten = [930u16, 1080, 1110, 1230];
        for f in c.world.leagues[l].fixtures.iter_mut().filter(|f| f.day == eig.day) { f.zeit = sp.iter().position(|s| (s.h, s.a) == (f.h, f.a)).map_or(1110, |i| zeiten[i]); }
        let e = |min, side| MatchEvent { min, side, kind: 0, pid: 0, pid2: None };
        let res: Vec<MatchResult> = sp.iter().map(|f| MatchResult { h: f.h, a: f.a, hg: 2, ag: 1, events: vec![e(10, 0), e(40, 1), e(70, 0)], ..Default::default() }).collect();
        let n = |minute: f32| Nebenher { eigen: (eig.h, eig.a, 0, 0), andere: res.iter().map(|r| (r.h, r.a, r)).collect(), minute };
        // our kick-off: the first is over, the second in minute 30; ours and the later one are no scores yet
        assert_eq!(n(0.0).frueher_begonnen(&c), [(sp[0].h, sp[0].a, (2, 1), None), (sp[1].h, sp[1].a, (1, 0), Some(30))]);
        assert_eq!(crate::tv::uebersicht(&c, &n(0.0)).len(), 2);
        assert_eq!(n(0.0).live(&c)[3].2, -1);
        // from then on: minute by minute only what falls now, each once and in its own match's minute
        let mut m = Melder::default();
        assert!(m.neu(1, n(0.0).uhr(&c)));
        let mut kam = vec![];
        for minute in 0..=90 {
            let x = n(minute as f32);
            for t in x.meldungen(&c).iter().filter(|t| t.4 > m.uhr) { kam.push((minute, sp.iter().position(|s| s.h == t.0).unwrap(), t.3.min, t.3.kind)); }
            assert!(!m.neu(1, x.uhr(&c)));
            m.uhr = x.uhr(&c);
        }
        // the second plays its second half from our minute 30 on (their break), its 70th is our 46th after our own break
        assert_eq!(kam, [(10, 1, 40, 0), (10, 2, 10, 0), (40, 2, 40, 0), (46, 1, 70, 0), (60, 1, 90, ENDE), (70, 2, 70, 0), (90, 2, 90, ENDE)]);
        assert!(m.neu(1, n(0.0).uhr(&c)), "the match starts again");
        // no other matches: no overview
        assert!(Nebenher { eigen: (eig.h, eig.a, 0, 0), andere: vec![], minute: 0.0 }.frueher_begonnen(&c).is_empty());
    }
}
