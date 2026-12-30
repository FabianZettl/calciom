// ---------------------------------------------------------------- Posteingang: eigenes Layout je Art (Python: VorgangSteckbrief,
// VorgangWochenbericht, VorgangVertragsblatt, VorgangSzene, VorgangSitzung, Meldungskarte, Scoutkarte, Ergebnischip, Wertring,
// Minidiagramm). Jede Art baut eine Liste von Bausteinen aus echten Spielstanddaten; ein Zeichner stellt sie dar.

/// The kind of a message: colour, symbol, layout.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Art { Scout, Woche, Spiel, Angebot, Gespraech, Vorstand, Verletzung, Presse, Talent, Meilenstein, Allgemein, Gegner }
pub const ARTEN: [Art; 12] = [Art::Scout, Art::Woche, Art::Spiel, Art::Angebot, Art::Gespraech, Art::Vorstand, Art::Verletzung, Art::Presse, Art::Talent, Art::Meilenstein, Art::Allgemein, Art::Gegner];

impl Art {
    /// The id stored in Msg::art.
    pub fn id(self) -> &'static str {
        match self { Art::Scout => crate::id("scout"), Art::Woche => crate::id("woche"), Art::Spiel => crate::id("spiel"), Art::Angebot => crate::id("angebot"), Art::Gespraech => crate::id("gespraech"),
            Art::Vorstand => crate::id("vorstand"), Art::Verletzung => crate::id("verletzung"), Art::Presse => crate::id("presse"), Art::Talent => crate::id("talent"), Art::Meilenstein => crate::id("meilenstein"), Art::Allgemein => crate::id("allgemein"), Art::Gegner => crate::id("gegner") }
    }
    pub fn name(self) -> &'static str { crate::inhalt::t(&format!("ui.post.art.{}", self.id())) }
    /// The colour of the area (Bereichsfarbe).
    pub fn farbe(self) -> Color {
        hex(match self { Art::Scout => 0x3BA3DA, Art::Woche => 0x6C5CE7, Art::Spiel => 0x27AE60, Art::Angebot => 0xE0A526, Art::Gespraech => 0xE67E22, Art::Vorstand => 0x8E44AD,
            Art::Verletzung => 0xE04A4A, Art::Presse => 0x5D7A99, Art::Talent => 0x16A99A, Art::Meilenstein => 0xC9A227, Art::Allgemein => 0x7F8C8D, Art::Gegner => 0xC0392B })
    }
    /// The inbox filter tab of this kind (1 = must decide is separate): 2 match, 3 squad, 4 market, 5 club, 6 media.
    pub fn gruppe(self) -> usize {
        match self { Art::Spiel | Art::Woche | Art::Meilenstein | Art::Gegner => 2, Art::Gespraech | Art::Verletzung | Art::Talent => 3, Art::Scout | Art::Angebot => 4, Art::Vorstand | Art::Allgemein => 5, Art::Presse => 6 }
    }
}

/// The kind of a message: the stored one, else from its action and area.
pub fn art_von(m: &Msg) -> Art {
    if let Some(a) = ARTEN.iter().copied().find(|a| a.id() == m.art) { return a; }
    match &m.action {
        Action::Report { .. } => Art::Scout,
        Action::TransferOffer { .. } | Action::JobOffer { .. } | Action::Expiring { .. } => Art::Angebot,
        Action::Complaint { .. } | Action::Wahl { .. } => Art::Gespraech,
        Action::Graduate { .. } => Art::Talent,
        Action::None => match m.cat { 5 => Art::Vorstand, 4 => Art::Presse, _ => Art::Allgemein },
    }
}

/// A simple drawn symbol of the kind (no font glyphs needed).
fn art_symbol(art: Art, cx: f32, cy: f32, r: f32, col: Color) {
    let l = 2.0;
    match art {
        Art::Scout => { draw_circle_lines(cx - r * 0.45, cy, r * 0.42, l, col); draw_circle_lines(cx + r * 0.45, cy, r * 0.42, l, col); }
        Art::Woche => { draw_rectangle_lines(cx - r * 0.8, cy - r * 0.7, r * 1.6, r * 1.5, l, col); draw_line(cx - r * 0.8, cy - r * 0.25, cx + r * 0.8, cy - r * 0.25, l, col); }
        Art::Spiel => { draw_circle_lines(cx, cy, r * 0.8, l, col); draw_poly(cx, cy, 5, r * 0.32, 0.0, col); }
        Art::Angebot | Art::Presse => { draw_rectangle_lines(cx - r * 0.6, cy - r * 0.8, r * 1.2, r * 1.6, l, col); for k in 0..3 { let y = cy - r * 0.35 + k as f32 * r * 0.35; draw_line(cx - r * 0.35, y, cx + r * 0.35, y, l, col); } }
        Art::Gespraech => { draw_rectangle_lines(cx - r * 0.85, cy - r * 0.6, r * 1.7, r * 1.0, l, col); draw_triangle(vec2(cx - r * 0.4, cy + r * 0.4), vec2(cx - r * 0.1, cy + r * 0.4), vec2(cx - r * 0.55, cy + r * 0.85), col); }
        Art::Vorstand => { draw_triangle(vec2(cx - r * 0.9, cy - r * 0.35), vec2(cx + r * 0.9, cy - r * 0.35), vec2(cx, cy - r * 0.9), col); for k in 0..3 { draw_rectangle(cx - r * 0.65 + k as f32 * r * 0.55, cy - r * 0.25, r * 0.22, r * 0.85, col); } }
        Art::Verletzung => { draw_rectangle(cx - r * 0.2, cy - r * 0.7, r * 0.4, r * 1.4, col); draw_rectangle(cx - r * 0.7, cy - r * 0.2, r * 1.4, r * 0.4, col); }
        Art::Talent | Art::Meilenstein => {
            let pt = |k: usize| { let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0; let rr = if k % 2 == 0 { r * 0.85 } else { r * 0.38 }; vec2(cx + a.cos() * rr, cy + a.sin() * rr) };
            for k in 0..10 { draw_triangle(vec2(cx, cy), pt(k), pt((k + 1) % 10), col); }
        }
        Art::Gegner => { draw_circle_lines(cx, cy, r * 0.75, l, col); draw_line(cx - r, cy, cx + r, cy, l, col); draw_line(cx, cy - r, cx, cy + r, l, col); }
        Art::Allgemein => { draw_rectangle_lines(cx - r * 0.8, cy - r * 0.55, r * 1.6, r * 1.1, l, col); draw_line(cx - r * 0.8, cy - r * 0.55, cx, cy + r * 0.1, l, col); draw_line(cx + r * 0.8, cy - r * 0.55, cx, cy + r * 0.1, l, col); }
    }
}

/// One building block of a message layout.
#[derive(Clone, Debug)]
pub enum B {
    Foto { pid: usize, r: f32 },
    Wappen { club: usize },
    Gesicht { name: String },
    Zahl { titel: String, wert: String },
    Balken { titel: String, anteil: f32, text: String, farbe: u8 },
    Sterne { titel: String, von: f32, bis: f32 },
    Ring { titel: String, anteil: f32, text: String },
    Diagramm { titel: String, werte: Vec<f32> },
    Radar { namen: Vec<String>, werte: Vec<f32> },
    Chips { gut: Vec<String>, schlecht: Vec<String> },
    Zitat { pid: Option<usize>, name: String, text: String },
    Anzeige { h: usize, a: usize, hg: i8, ag: i8 },
    Ergebnisse(Vec<(usize, usize, i8, i8)>),
    Tabelle(Vec<(usize, usize, i32, i32)>),
    Transfer { pid: usize, nach: usize, wert: f64 },
    Pillen(Vec<(usize, f32)>),
    Zeitung { name: String, schlagzeile: String, text: String },
    Siegel { titel: String },
    Phasen(Vec<(String, bool)>),
    Titel(String),
    Text(String),
    /// Player tiles: photo, name, a big number (change or grade), its colour by sign, a line under it.
    Kacheln(Vec<(usize, String, Color, String)>),
    /// The scout's verdict as a banner: level 0–5 (Sofort holen … Nicht holen), the sentence, the certainty.
    Urteil { stufe: usize, satz: String, sicher: String },
    /// The own players of his position with the candidate among them: (player, range of the role strength, is the candidate, note).
    Rang(Vec<(usize, (f32, f32), bool, String)>),
    /// A team of the week or season on a pitch: (player, grade, club) in the order keeper, four defenders, three midfielders, three forwards.
    Elf(Vec<(usize, f32, Option<usize>)>),
    Reihe(Vec<B>),
    /// A key player of the opponent (Fabian 24.12.): face, season, rating, form, value and spider as far as we know him.
    /// `hinweis`: why he misses the match (`fehlt`), else his best known strength; `spinne`: all his values are known.
    Schluessel { pid: usize, hinweis: String, fehlt: bool, staerke: String, wert: String, spinne: bool,
        /// The role his coach gives him, once our scouts know him.
        rolle: Option<u8> },
    /// The opponent's probable eleven as shirts on a pitch (`gold`: the key players), beside it how they play: sentences,
    /// the plan's sliders by name, their form in the league and who is missing.
    Aufstellung { club: usize, name: String, elf: Vec<(String, usize, (f32, f32))>, gold: Vec<usize>, saetze: Vec<String>, stil: Vec<(&'static str, &'static str)>, form: Vec<char>, fehlen: String },
    /// A club's last matches in all competitions, newest first: result, venue, opponent, competition.
    Letzte { club: usize, spiele: Vec<(Wo, usize)> },
    /// A banner in the club's colours for the player a message is about (Fabian 24.11.): photo, name, position,
    /// rating, morale and fitness as they are today.
    Spielerband { pid: usize },
    /// A match to come (the next month): day, kick-off (0 = not known), opponent, venue, competition with its round, the
    /// score once played; `dran` = the next one.
    Kommend { tag: u32, zeit: u16, gegner: usize, heim: bool, neutral: bool, wo: Wo, wettbewerb: String, stand: Option<(i8, i8)>, dran: bool },
}
impl B {
    /// Shows a picture (photo, crest, face).
    fn bild(&self) -> bool {
        match self { B::Foto { .. } | B::Wappen { .. } | B::Gesicht { .. } | B::Anzeige { .. } | B::Ergebnisse(_) | B::Transfer { .. } | B::Siegel { .. } | B::Zitat { .. } | B::Kommend { .. } | B::Spielerband { .. } | B::Schluessel { .. } | B::Aufstellung { .. } | B::Letzte { .. } => true,
            B::Reihe(v) => v.iter().any(|x| x.bild()), _ => false }
    }
    /// Shows a number or a graphic.
    fn zahl(&self) -> bool {
        match self { B::Zahl { .. } | B::Balken { .. } | B::Sterne { .. } | B::Ring { .. } | B::Diagramm { .. } | B::Radar { .. } | B::Anzeige { .. } | B::Ergebnisse(_) | B::Tabelle(_)
            | B::Pillen(_) | B::Kacheln(_) | B::Elf(_) | B::Transfer { .. } | B::Phasen(_) | B::Schluessel { .. } | B::Aufstellung { .. } | B::Letzte { .. } => true, B::Reihe(v) => v.iter().any(|x| x.zahl()), _ => false }
    }
}
pub fn hat_bild(bs: &[B]) -> bool { bs.iter().any(|b| b.bild()) }
pub fn hat_zahl(bs: &[B]) -> bool { bs.iter().any(|b| b.zahl()) }

fn verein_von(c: &Career, p: usize) -> Option<usize> { let t = c.world.players[p].team; (t >= 0).then_some(t as usize) }

/// A pool theme about the whole team (`team = true`): an office speaks. Its `bezug` is only the first player of the squad,
/// who has nothing to do with it.
fn amt_spricht(m: &Msg) -> bool {
    matches!(&m.action, Action::Wahl { art, .. } if art.strip_prefix(crate::id("pool:")).and_then(|r| r.split(':').next()).and_then(|t| crate::pool::themen().get(t)).is_some_and(|t| t["team"].as_bool() == Some(true)))
}
/// Does player `p` speak in this message himself? Otherwise its sender does (assistant, doctor, club …), about him.
fn spricht_selbst(c: &Career, m: &Msg, p: usize) -> bool { m.from == c.world.players[p].name }
/// Where `name` stands in `text` as whole words.
fn wortstellen(text: &str, name: &str) -> Vec<usize> {
    let wort = |c: char| c.is_alphanumeric() || c == '-';
    text.match_indices(name).map(|x| x.0).filter(|&i| !text[..i].chars().next_back().is_some_and(wort) && !text[i + name.len()..].chars().next().is_some_and(wort)).collect()
}
/// The players a text names, in its order: ours with the youth and those of the clubs it names. The second list are names
/// in it that must not become a link: two of these players share it, or it belongs to somebody else. A player without a
/// club has none to be named with ("X and Y part ways", Kai 27.12.): his name counts when nobody else bears it.
pub(crate) fn namen_im_text(w: &crate::world::World, own: usize, text: &str) -> (Vec<usize>, Vec<String>) {
    let mut erlaubt: std::collections::HashSet<usize> = w.clubs[own].squad.iter().copied().collect();
    let mut belegt: Vec<(usize, usize)> = vec![];
    for k in w.clubs.iter().filter(|k| k.name.len() > 3 && text.contains(k.name.as_str())) {
        erlaubt.extend(k.squad.iter().copied());
        belegt.extend(text.match_indices(k.name.as_str()).map(|x| (x.0, x.0 + k.name.len())));
    }
    // all players of the world: "Silva" in "Bernardo Silva" is not our Silva
    let mut da: std::collections::HashMap<&str, Vec<usize>> = Default::default();
    for (i, p) in w.players.iter().enumerate() { if p.name.len() > 3 && text.contains(p.name.as_str()) { da.entry(&p.name).or_default().push(i); } }
    let mut namen: Vec<(&str, Vec<usize>)> = da.into_iter().collect();
    namen.sort_by_key(|x| (std::cmp::Reverse(x.0.len()), x.0));
    let (mut treffer, mut sperre) = (vec![], vec![]);
    for (name, wer) in namen {
        let frei: Vec<usize> = wortstellen(text, name).into_iter().filter(|&i| !belegt.iter().any(|b| i < b.1 && b.0 < i + name.len())).collect();
        let Some(&erste) = frei.first() else { continue };
        belegt.extend(frei.iter().map(|&i| (i, i + name.len())));
        let frei_weg = matches!(wer[..], [p] if w.players[p].team == -1);
        let wer: Vec<usize> = wer.into_iter().filter(|p| frei_weg || erlaubt.contains(p)).collect();
        if let [p] = wer[..] { treffer.push((erste, p)); } else { sperre.push(name.to_string()); }
    }
    treffer.sort();
    (treffer.into_iter().map(|x| x.1).collect(), sperre)
}
/// `namen_im_text`, kept per text for the day: the inbox asks every frame.
fn namen_von(c: &Career, text: &str) -> std::rc::Rc<(Vec<usize>, Vec<String>)> {
    use std::hash::{Hash, Hasher};
    thread_local! { static NAMEN: std::cell::RefCell<std::collections::HashMap<u64, std::rc::Rc<(Vec<usize>, Vec<String>)>>> = Default::default(); }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (text, &c.salz, c.abs(), c.own, c.world.players.len(), &c.world.clubs[c.own].squad).hash(&mut h);
    let k = h.finish();
    NAMEN.with(|n| {
        let mut n = n.borrow_mut();
        if n.len() > 200 { n.clear(); }
        let namen = n.entry(k).or_insert_with(|| std::rc::Rc::new(namen_im_text(&c.world, c.own, text)));
        std::rc::Rc::clone(namen)
    })
}

/// The weekly state of the shortlist (auftraege.rs merkliste_woche), also from an older save in another language.
fn ist_merkliste(m: &Msg) -> bool { matches!(m.action, Action::Report { .. }) && crate::inhalt::SPRACHEN.iter().any(|&s| crate::inhalt::t_in(s, "ui.merk.titel") == m.title) }
/// The players a message is about (stored ones, its action, the player it names).
pub fn beteiligte(c: &Career, m: &Msg) -> Vec<usize> {
    let mut v = m.spieler.clone();
    // older ones stored only the first of the shortlist, reported or not: the lines name the right ones
    if v.is_empty() && ist_merkliste(m) {
        v = c.merkliste.iter().copied().filter(|&p| c.world.players.get(p).is_some_and(|pl| m.body.lines().any(|l| l.strip_prefix(pl.name.as_str()).is_some_and(|r| r.starts_with(": "))))).collect();
        if !v.is_empty() { return v; }
    }
    match &m.action {
        Action::TransferOffer { pid, .. } | Action::Complaint { pid } | Action::Expiring { pid } | Action::Report { pid } | Action::Graduate { pid } => v.push(*pid),
        // the office speaks about the player its text names (the youngster), only one of ours
        Action::Wahl { .. } if amt_spricht(m) => v.extend(namen_von(c, &m.body).0.iter().copied().filter(|&p| c.gehoert_uns(p))),
        Action::Wahl { bezug, .. } => v.extend(bezug.iter().copied()),
        _ => {}
    }
    if v.is_empty() { if let Some(p) = msg_spieler(c, m) { v.push(p); } }
    v.retain(|&p| p < c.world.players.len());
    v.dedup();
    v
}
/// The clubs a message is about.
pub fn vereine_von(c: &Career, m: &Msg) -> Vec<usize> {
    let mut v = m.vereine.clone();
    match &m.action { Action::TransferOffer { club, .. } | Action::JobOffer { club, .. } => v.push(*club), _ => {} }
    for p in beteiligte(c, m) { if let Some(k) = verein_von(c, p) { v.push(k); } }
    v.dedup();
    v.retain(|&k| k < c.world.clubs.len());
    v
}

/// The player whose picture stands for the message: the only one it is about, or the one who writes. None for a message
/// about several players: a crest stands for them (`bild_verein`).
fn bild_spieler(c: &Career, m: &Msg) -> Option<usize> {
    let wer = beteiligte(c, m);
    let &p = wer.first()?;
    // a report on the squad may have a tile for one player only and name others in its text
    let mehrere = wer.iter().any(|&q| q != p) || (m.karte == crate::id("entwicklung") && namen_von(c, &m.body).0.len() > 1);
    (!mehrere || spricht_selbst(c, m, p)).then_some(p)
}
/// The club whose crest stands for the message: the one it is about, our own when its players are at different clubs.
fn bild_verein(c: &Career, m: &Msg) -> Option<usize> {
    let vs = vereine_von(c, m);
    let &k = vs.first()?;
    Some(if beteiligte(c, m).is_empty() || vs.iter().all(|&x| x == k) { k } else { c.own })
}

/// Players and clubs a layout shows (photos, transfers, quotes; crests, score boards, results), for the context column.
fn b_bezug(bs: &[B], sp: &mut Vec<usize>, ve: &mut Vec<usize>) {
    for b in bs {
        match b {
            B::Foto { pid, .. } | B::Zitat { pid: Some(pid), .. } | B::Schluessel { pid, .. } => sp.push(*pid),
            B::Transfer { pid, nach, .. } => { sp.push(*pid); ve.push(*nach); }
            B::Wappen { club } => ve.push(*club),
            B::Kommend { gegner, .. } => ve.push(*gegner),
            B::Anzeige { h, a, .. } => { ve.push(*h); ve.push(*a); }
            B::Reihe(v) => b_bezug(v, sp, ve),
            _ => {}
        }
    }
}
/// A long list as blocks of a few lines: a text block shows ten lines at most, the blocks scroll.
fn text_bloecke(s: &str) -> Vec<B> {
    if s.lines().count() <= 10 { return vec![B::Text(s.into())]; }
    s.split(crate::id("\n\n")).flat_map(|a| a.lines().collect::<Vec<_>>().chunks(5).map(|z| B::Text(z.join(crate::id("\n")))).collect::<Vec<_>>()).collect()
}
/// The building blocks of a message, from the game state.
/// Who speaks for a sender: the person of an office (the president for „Präsidium“ …), else the sender itself.
pub fn sprecher(c: &Career, from: &str) -> String { crate::pool::absender_echt(c, from).map(|x| x.0).unwrap_or_else(|| from.to_string()) }
/// The blocks of a message: every message about one of our players (or a player at all) opens with his banner, so the
/// card is never bare text (Fabian 24.11.).
pub fn bausteine(c: &Career, m: &Msg) -> Vec<B> {
    let mut v = bausteine_roh(c, m);
    let hat = |b: &B| matches!(b, B::Transfer { .. } | B::Spielerband { .. } | B::Kacheln(_) | B::Elf(_) | B::Rang(_));
    if !v.iter().any(hat) {
        if let Some(p) = beteiligte(c, m).first().copied().filter(|&p| p < c.world.players.len() && c.world.players[p].team >= 0) {
            // the head shows his face large, his card has the figures: no small photo
            v.retain(|b| !matches!(b, B::Foto { pid, .. } if *pid == p));
            // the opponent report opens with the club, the banner stands with the key players
            let i = v.iter().position(|b| matches!(b, B::Reihe(r) if r.iter().any(|x| matches!(x, B::Schluessel { .. })))).map_or(0, |i| i + 1);
            v.insert(i, B::Spielerband { pid: p });
        }
    }
    antwort_abteilen(c, m, &mut v);
    // the shortlist names several players: its text first, then the report on one of them
    if ist_merkliste(m) { if let Some(i) = v.iter().position(|b| matches!(b, B::Zitat { .. })) { let z = v.remove(i); v.insert(0, z); } }
    // a loan offer for a youngster: how well he would train there
    if let (true, Some(&k), Some(&p)) = (m.action_art() == Some(crate::id("leihe")), m.vereine.first(), beteiligte(c, m).first()) {
        if k < c.world.clubs.len() && c.world.players[p].age as f32 <= crate::regeln::f("transfers", "leihe.weg_jung_bis") {
            let n = crate::zentrum::stufe(c.zentrum(k).0) as f32;
            v.push(B::Sterne { titel: crate::tf!("ui.zentrum.geschaetzt", crate::inhalt::t("ui.wirtschaft.trainingszentrum")), von: n, bis: n });
        }
    }
    v
}
/// An answered message in its parts: what was written, the own answer, what came of it. The body is one text
/// (`ui.game.antwort`), so the answers the message keeps are searched in it, in every language: the save may be older
/// than the language chosen now. None: not answered, or no answer found.
pub fn antwort_trennen(m: &Msg) -> Option<(String, String, String)> {
    let Action::Wahl { optionen, .. } = &m.action else { return None };
    crate::inhalt::SPRACHEN.iter().flat_map(|&s| optionen.iter().map(move |o| (s, &o.1))).filter(|x| !x.1.is_empty()).find_map(|(s, o)| {
        let marke = crate::inhalt::tf_in(s, "ui.game.antwort", &[String::new(), o.clone(), String::new()]);
        let (vor, nach) = m.body.rsplit_once(marke.trim())?;
        Some((vor.trim().to_string(), o.clone(), nach.trim().to_string()))
    })
}
/// Shows the own answer and what came of it apart from the message, and the scene of a talk ("X slams the door …") above
/// the bubble of the player who speaks.
fn antwort_abteilen(c: &Career, m: &Msg, v: &mut Vec<B>) {
    let teile = antwort_trennen(m);
    let Some(i) = v.iter().position(|b| matches!(b, B::Text(x) | B::Zitat { text: x, .. } | B::Zeitung { text: x, .. } if *x == m.body)) else { return };
    let mut text = m.body.clone();
    if let Some((vor, eigene, folge)) = teile {
        text = vor;
        if !folge.is_empty() { v.insert(i + 1, B::Text(folge)); }
        v.insert(i + 1, B::Zitat { pid: None, name: c.coach.clone(), text: eigene });
    } else if m.done { return; }
    let szene = if m.action_art() == Some(crate::id("gespraech")) && matches!(v[i], B::Zitat { pid: Some(_), .. }) { text.split_once(crate::id("\n\n")).map(|(a, b)| (a.to_string(), b.to_string())) } else { None };
    if let Some((_, rede)) = &szene { text = rede.clone(); }
    if let B::Text(x) | B::Zitat { text: x, .. } | B::Zeitung { text: x, .. } = &mut v[i] { *x = text; }
    if let Some((erzaehlt, _)) = szene { v.insert(i, B::Text(erzaehlt)); }
}
/// `c` readable on `bg` with at least 4.5:1: its own hue where that works, else white or black (one of them always does).
fn lesbar_auf(c: Color, bg: Color) -> Color {
    [crate::ui::lesbar(c, bg, 4.5), WHITE, BLACK].into_iter().find(|x| crate::ui::kontrast(*x, bg) >= 4.5).unwrap_or(WHITE)
}
fn bausteine_roh(c: &Career, m: &Msg) -> Vec<B> {
    let t = |k: &str| crate::inhalt::t(&format!("ui.post.{k}")).to_string();
    let wer = beteiligte(c, m);
    let erst = wer.first().copied();
    // picture cards (Fabian 23.11.: no bare lists): players as tiles with their number
    // a transfer between two clubs: the move as a card, the player's figures and his last grades, then the text
    if m.vereine.len() == 2 && m.karte.is_empty() {
        if let Some(&p) = m.spieler.first().filter(|&&p| p < c.world.players.len()) {
            let pl = &c.world.players[p];
            let mut v = vec![B::Transfer { pid: p, nach: m.vereine[1], wert: m.werte.first().copied().unwrap_or(0.0) as f64 }];
            v.push(B::Reihe(vec![B::Zahl { titel: t("staerke"), wert: c.staerke_text(p) }, B::Zahl { titel: t("alter"), wert: pl.age.to_string() },
                B::Zahl { titel: t("position"), wert: pos_de(&pl.pos).to_string() }, B::Zahl { titel: t("marktwert"), wert: c.wert_text(p) }]));
            if pl.last.len() >= 2 { v.push(B::Diagramm { titel: t("letzte_noten"), werte: pl.last.iter().map(|n| n * 10.0).collect() }); }
            v.push(B::Text(m.body.clone()));
            return v;
        }
    }
    // the next month (game.rs spielplan_monat): a row per match, from the fixtures as they are now
    if m.karte == "spielplan" && m.season == c.world.season {
        let k = m.vereine.first().copied().filter(|&k| k < c.world.clubs.len()).unwrap_or(c.own);
        let spiele = crate::pages::kommende_spiele(c, k, m.day);
        // a cup tie against an amateur club is simulated: never "the next match"
        let dran = spiele.iter().position(|x| x.f.hg < 0 && !c.world.ist_amateur(x.f.h) && !c.world.ist_amateur(x.f.a));
        let mut v = vec![B::Text(m.body.split(crate::id("\n\n")).next().unwrap_or("").into())];
        v.extend(spiele.into_iter().enumerate().map(|(i, x)| B::Kommend { tag: x.f.day, zeit: x.f.zeit, gegner: if x.f.h == k { x.f.a } else { x.f.h }, heim: x.f.h == k, neutral: x.neutral, wo: x.wo, wettbewerb: x.wettbewerb,
            stand: (x.f.hg >= 0).then_some((x.f.hg, x.f.ag)), dran: Some(i) == dran }));
        return v;
    }
    if m.karte == "elf" && m.spieler.len() == 11 {
        let elf = m.spieler.iter().copied().zip(m.werte.iter().copied().chain(std::iter::repeat(0.0))).filter(|x| x.0 < c.world.players.len()).map(|(p, n)| (p, n, verein_von(c, p))).collect();
        return vec![B::Elf(elf), B::Text(m.body.clone())];
    }
    // several players in one message (sammeln.rs): a tile each, the days out or the rating, then everyone's text
    if m.sammel.as_ref().is_some_and(|s| s.mehrere()) {
        let aus = art_von(m) == Art::Verletzung;
        let kacheln: Vec<(usize, String, Color, String)> = wer.iter().take(9).map(|&p| {
            let pl = &c.world.players[p];
            if aus && pl.inj > 0 { (p, pl.inj.to_string(), Theme::problem(), crate::tf!("ui.post.tage", pl.inj)) } else { (p, c.staerke_text(p), Theme::akzent(), pos_de(&pl.pos).to_string()) }
        }).collect();
        let mut v = if kacheln.is_empty() { vec![B::Gesicht { name: sprecher(c, &m.from) }] } else { vec![B::Kacheln(kacheln)] };
        v.push(B::Text(m.body.clone()));
        return v;
    }
    if !m.karte.is_empty() && !m.spieler.is_empty() {
        let kacheln: Vec<(usize, String, Color, String)> = m.spieler.iter().zip(m.werte.iter().chain(std::iter::repeat(&0.0))).filter(|(p, _)| **p < c.world.players.len()).take(9).enumerate().map(|(i, (&p, &w))| {
            let pl = &c.world.players[p];
            let potenzial = |r: (f32, f32)| (p, crate::scouting::spanne_text(r), Theme::akzent(), format!("{} · {}", t("potenzial"), pos_de(&pl.pos)));
            match m.karte.as_str() {
                "talente" => potenzial((w, m.werte.get(m.spieler.len() + i).copied().unwrap_or(w))),
                "ehrung" => (p, format!("{w:.1}"), Theme::gold(), crate::tf!("ui.post.karte_ehrung", pos_de(&pl.pos), pl.goals)),
                // a message from before the range: no change is that big, it was his exact potential (or a loanee's rating)
                _ if w >= 25.0 => potenzial(c.anzeige_pot_range(p)),
                _ => (p, format!("{:+.0}", w).replace('-', "−"), if w >= 0.0 { Theme::gut() } else { Theme::problem() }, crate::tf!("ui.post.karte_staerke", c.staerke_text(p), pos_de(&pl.pos))),
            }
        }).collect();
        let mut v = vec![];
        if m.karte == "ehrung" { v.push(B::Siegel { titel: m.title.clone() }); }
        v.push(B::Kacheln(kacheln));
        v.push(B::Text(m.body.clone()));
        return v;
    }
    match art_von(m) {
        Art::Scout => {
            let Some(p) = erst else { return vec![B::Text(m.body.clone())] };
            let pl = &c.world.players[p];
            let bekannt = bekannte_werte(c, p);
            let mut wa: Vec<(usize, f32)> = (0..pl.attrs.len().min(25)).filter(|&i| bekannt[i]).map(|i| (i, pl.attrs[i])).collect();
            wa.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            let name = |i: usize| crate::pesdb::attr_de_t()[i].to_string();
            let gut: Vec<String> = wa.iter().take(3).map(|x| name(x.0)).collect();
            let schlecht: Vec<String> = wa.iter().rev().take(3).filter(|x| x.1 < 70.0).map(|x| name(x.0)).collect();
            let preis = c.ask_price(p);
            let ps = c.preis_spanne(p) as f64;
            let beste = c.squad().into_iter().filter(|&q| part_of(&c.world.players[q].pos) == part_of(&pl.pos)).map(|q| c.world.players[q].ovr).fold(1.0f32, f32::max);
            let ((la, lb), (pa, pb)) = (c.ovr_range(p), c.pot_range(p));
            let passung = (la + lb) / 2.0 / beste;
            let pk = if passung >= 1.0 { "ui.post.passung_stamm" } else if passung >= 0.93 { "ui.post.passung_rotation" } else { "ui.post.passung_breite" };
            let mut v = vec![B::Reihe(vec![verein_von(c, p).map(|k| B::Wappen { club: k }).unwrap_or(B::Text(crate::inhalt::t("ui.wort.vereinslos").into())), B::Ring { titel: t("wissen"), anteil: c.know_of(p), text: format!("{:.0} %", c.know_of(p) * 100.0) }]),
                B::Reihe(vec![B::Zahl { titel: t("alter"), wert: pl.age.to_string() }, B::Zahl { titel: t("position"), wert: pos_de(&pl.pos).into() }, if pl.team >= 0 { B::Zahl { titel: t("vertrag"), wert: crate::date::season_label(pl.contract_end) } } else { B::Zahl { titel: crate::inhalt::t("ui.vh.abschnitt.vertrag").into(), wert: c.vertrag_text(p) } }]),
                B::Reihe(vec![B::Zahl { titel: t("marktwert"), wert: c.wert_text(p) }, B::Zahl { titel: t("gehalt"), wert: c.lohn_text(p) }, B::Balken { titel: t("passung"), anteil: passung.min(1.2) / 1.2, text: crate::inhalt::t(pk).into(), farbe: if passung >= 0.93 { 1 } else { 3 } }]),
                B::Reihe(vec![B::Zahl { titel: t("staerke"), wert: c.staerke_text(p) }, B::Zahl { titel: t("potenzial"), wert: crate::scouting::spanne_text(c.anzeige_pot_range(p)) }]),
                B::Reihe(vec![B::Sterne { titel: t("staerke"), von: profil_sterne(la), bis: profil_sterne(lb) }, B::Sterne { titel: t("potenzial"), von: profil_sterne(pa), bis: profil_sterne(pb) }]),
            ];
            // the verdict and the squad effect of the scouting concept (scoutbericht.rs), right under the head
            let b = c.scout_urteil(p);
            let sicher = if c.gehoert_uns(p) { 0 } else { let s = c.spanne(p); if s <= 2.0 { 0 } else if s <= 4.0 { 1 } else { 2 } };
            let satz = if let Some(k) = b.ko { format!("{} {}", crate::inhalt::t(&format!("ui.sb.satz.{}", b.urteil)), crate::inhalt::t(k)) } else { crate::inhalt::t(&format!("ui.sb.satz.{}", b.urteil)).to_string() };
            v.insert(1, B::Urteil { stufe: b.urteil, satz, sicher: crate::inhalt::t(&format!("ui.sb.sicher.{sicher}")).to_string() });
            v.push(B::Titel(t("bei_uns")));
            let mut rang: Vec<(usize, (f32, f32), bool, String)> = b.rang.iter().take(4).map(|&(q, _)| (q, c.anzeige_range(q), false, String::new())).collect();
            rang.insert(b.platz.min(rang.len()), (p, c.anzeige_range(p), true, String::new()));
            for (k, x) in rang.iter_mut().enumerate() {
                x.3 = if x.2 { crate::inhalt::t(match k { 0 => "ui.sb.rolle.stamm", 1 => "ui.sb.rolle.rotation", _ => "ui.sb.rolle.ersatz" }).to_string() }
                    else if b.verlierer.contains(&x.0) { crate::inhalt::t("ui.post.verliert_platz").to_string() }
                    else if k > b.platz && k <= 2 { crate::inhalt::t("ui.post.rutscht_ab").to_string() } else { String::new() };
            }
            v.push(B::Rang(rang));
            v.push(B::Reihe(vec![B::Zahl { titel: t("startelf"), wert: { let (vor, nach) = c.startelf_zeigen(&b); format!("{vor:.1} → {nach:.1}") } },
                B::Zahl { titel: t("preis"), wert: crate::tf!("ui.post.von_bis", money(preis * (1.0 - ps)), money(preis * (1.0 + ps))) }]));
            let teile = [crate::id("kader"), crate::id("system"), "preis_leistung", crate::id("zukunft"), crate::id("risiko")];
            v.push(B::Reihe(teile.iter().take(3).enumerate().map(|(k, n)| B::Balken { titel: t(&format!("teil_{n}")), anteil: b.teil[k] / 100.0, text: format!("{:.0}", b.teil[k]), farbe: if b.teil[k] >= 60.0 { 1 } else if b.teil[k] >= 40.0 { 2 } else { 3 } }).collect()));
            v.push(B::Reihe(teile.iter().enumerate().skip(3).map(|(k, n)| B::Balken { titel: t(&format!("teil_{n}")), anteil: b.teil[k] / 100.0, text: format!("{:.0}", b.teil[k]), farbe: if (k == 4) == (b.teil[k] >= 50.0) { 3 } else { 1 } }).collect()));
            // strengths and weaknesses only from what counts for his position, against our league's regulars
            let wort = |m: &crate::scoutbericht::Merkmal, art: &str| format!("{}{}", if m.wohl { crate::inhalt::t("ui.sb.wohl") } else { "" }, crate::inhalt::t(&format!("ui.sb.{art}.{}", crate::entwicklung::NAMEN[m.i])));
            let gut2: Vec<String> = b.staerken.iter().map(|m| wort(m, crate::id("plus"))).collect();
            let schlecht2: Vec<String> = b.schwaechen.iter().map(|m| wort(m, crate::id("minus"))).collect();
            let _ = (&gut, &schlecht);
            if !gut2.is_empty() || !schlecht2.is_empty() { v.push(B::Titel(t("staerken_schwaechen_rolle"))); v.push(B::Chips { gut: gut2, schlecht: schlecht2 }); }
            // the season in numbers (Konzept Spielerstatistiken 8.2): six numbers for his group, per 90 and converted to our
            // league, with the percentile in his league; below 40 knowledge only the basics
            {
                use crate::statistik as sx;
                let (st, hoch) = sx::saison_von(&c.world, p);
                let liga = verein_von(c, p).map(|k| c.world.clubs[k].league).unwrap_or(usize::MAX);
                if sx::get(&st, sx::MIN) >= 90 {
                    v.push(B::Titel(if hoch { t("zahlen_saison_hoch") } else { t("zahlen_saison") }));
                    if c.know_of(p) >= crate::regeln::f("scouting", "wissen.bericht_ab") / 100.0 {
                        let gr = crate::scoutbericht::gruppe(&pl.pos);
                        let vergleich = sx::liga_vergleich(&c.world, liga, gr);
                        let art = |k: &str, q: bool| -> u8 { if q { 4 } else if gr == "tw" { 3 } else { match k { "prog_paesse" | "prog_laeufe" | "dribblings" | "flanken" | "paesse" => 1, "tacklings" | "abgefangen" | "klaerungen" => 2, _ => 0 } } };
                        let zahlen: Vec<B> = sx::kernzahlen(gr).into_iter().filter_map(|(k, f, q)| {
                            let w = f(&st)?;
                            let um = if liga < c.world.leagues.len() { sx::umrechnen(&c.world, w, liga, c.league(), art(k, q)) } else { w };
                            let pz = sx::perzentil(&vergleich, f, w, false).map(|x| format!(" · {x:.0}.")).unwrap_or_default();
                            Some(B::Zahl { titel: crate::inhalt::t(&format!("ui.stat.{k}")).to_string(), wert: if q { format!("{um:.0} %{pz}") } else { format!("{um:.2}{pz}") } })
                        }).collect();
                        let mut it = zahlen.into_iter();
                        loop { let r: Vec<B> = it.by_ref().take(3).collect(); if r.is_empty() { break; } v.push(B::Reihe(r)); }
                        // the scout puts numbers and values together (Konzept 8.2): luck, bad luck, the numbers confirm him
                        let (tore, xg) = (sx::get(&st, sx::TORE) as f32, sx::get(&st, sx::XG) as f32 / 1000.0);
                        let fin = if pl.attrs.len() == 25 { pl.attrs[6] } else { pl.ovr };
                        let anlass = if tore - xg >= 3.0 && fin < 80.0 { crate::id("glueck") } else if xg - tore >= 2.5 { crate::id("pech") } else { crate::id("passt") };
                        let n = (crate::mensch::zufall(&["scoutsatz", &pl.id.to_string(), anlass]) * 5.0) as usize % 5; // roh
                        v.push(B::Text(crate::tf!(&format!("ui.post.zahlsatz.{anlass}.{n}"), format!("{tore:.0}"), format!("{xg:.1}"))));
                    } else {
                        v.push(B::Reihe(vec![B::Zahl { titel: crate::inhalt::t("ui.stat.tore").into(), wert: sx::get(&st, sx::TORE).to_string() }, B::Zahl { titel: crate::inhalt::t("ui.stat.vorlagen").into(), wert: sx::get(&st, sx::VORLAGEN).to_string() }, B::Zahl { titel: t("minuten"), wert: sx::get(&st, sx::MIN).to_string() }]));
                    }
                }
                // costs and who else is after him (Konzept 4.1 Block 8, 4.6), and how often this scout was right
                let gehalt = crate::verhandlung::wunschgehalt(pl, c.world.lohn_basis(p, c.own), c.world.lohnniveau(c.own), 2);
                let machbar = c.machbar(p, false).map(|k| crate::inhalt::t(k).to_string()).unwrap_or_else(|| t("machbar"));
                v.push(B::Reihe(vec![B::Zahl { titel: t("wunschgehalt"), wert: crate::world::lohn(gehalt) }, B::Zahl { titel: t("machbarkeit"), wert: machbar }]));
                let konkurrenz = if c.anbahnung.iter().any(|a| a.p == p) { t("konkurrenz.angebot") } else if c.grundwissen(p) >= 0.40 { t("konkurrenz.bekannt") } else { t("konkurrenz.niemand") };
                v.push(B::Text(konkurrenz));
                if let Some(pe) = c.scouts.iter().find(|s| s.name == m.from).and_then(|s| s.p.as_ref()) {
                    if pe.treffer + pe.fehler > 0 { v.push(B::Text(crate::tf!("ui.post.trefferquote", m.from.clone(), pe.treffer, pe.treffer + pe.fehler))); }
                }
            }
            // the spider as in his profile: only once we know every value
            if bekannt.iter().all(|x| *x) {
                let (namen, werte) = achsen(pl.pos == crate::id("GK")).iter().map(|(id, idx, _)| (achsen_name(id).to_string(), idx.iter().map(|&i| pl.attrs[i]).sum::<f32>() / idx.len().max(1) as f32)).unzip();
                v.push(B::Radar { namen, werte });
            } else if pl.attrs.len() == 25 { v.push(B::Text(format!("{} {}", tx("spp.scout_fehlt"), tx("spp.sicht_ab")))); }
            v.push(B::Text(crate::tf!("ui.post.bericht_stand", crate::date::long(m.season, m.day))));
            v.push(B::Zitat { pid: None, name: sprecher(c, &m.from), text: m.body.clone() });
            v
        }
        Art::Woche => woche_bausteine(c, m),
        Art::Spiel => {
            let l = c.league();
            let f = c.world.leagues[l].fixtures.iter().find(|f| f.day == m.day && f.hg >= 0 && (f.h == c.own || f.a == c.own)).copied();
            let res = c.last_result.as_ref().filter(|r| f.map_or(true, |f| r.h == f.h && r.a == f.a));
            let mut v = vec![];
            if let Some(r) = res {
                v.push(B::Anzeige { h: r.h, a: r.a, hg: r.hg as i8, ag: r.ag as i8 });
                let tore: Vec<String> = r.events.iter().filter(|e| e.kind <= 1).map(|e| crate::tf!("ui.post.tor_minute", e.min, c.world.players[e.pid].name) + if e.kind == 1 { crate::inhalt::t("ui.pages.et") } else { "" }).collect();
                if !tore.is_empty() { v.push(B::Text(tore.join(" · "))); }
                let eigen = if r.h == c.own { &r.xi_h } else { &r.xi_a };
                let mut noten: Vec<(usize, f32)> = r.ratings.iter().filter(|x| eigen.iter().any(|e| e.1 == x.0)).copied().collect();
                noten.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                let ballbesitz = if r.h == c.own { r.possession } else { 100 - r.possession } as f32;
                let (s1, s2) = if r.h == c.own { r.shots } else { (r.shots.1, r.shots.0) };
                let (x1, x2) = if r.h == c.own { (r.lh, r.la) } else { (r.la, r.lh) };
                if let Some(&(bp, note)) = noten.first() { v.push(B::Reihe(vec![B::Foto { pid: bp, r: 30.0 }, B::Zahl { titel: t("bester_spieler"), wert: crate::tf!("ui.post.name_note", c.world.players[bp].name, format!("{note:.1}")) }])); }
                v.push(B::Reihe(vec![B::Balken { titel: t("ballbesitz"), anteil: ballbesitz / 100.0, text: format!("{ballbesitz:.0} %"), farbe: 0 },
                    B::Balken { titel: t("schuesse"), anteil: s1 as f32 / (s1 + s2).max(1) as f32, text: format!("{s1} : {s2}"), farbe: 0 },
                    B::Balken { titel: t("xg"), anteil: x1 / (x1 + x2).max(0.01), text: format!("{x1:.1} : {x2:.1}"), farbe: 0 }]));
                if !noten.is_empty() { v.push(B::Pillen(noten)); }
            } else if let Some(f) = f {
                v.push(B::Anzeige { h: f.h, a: f.a, hg: f.hg, ag: f.ag });
            }
            v.push(B::Text(m.body.clone()));
            v
        }
        Art::Angebot => {
            let mut v = vec![];
            match &m.action {
                Action::TransferOffer { pid, club, fee } => {
                    let pl = &c.world.players[*pid];
                    v.push(B::Reihe(vec![B::Foto { pid: *pid, r: 36.0 }, B::Titel(pl.name.clone()), B::Wappen { club: *club }]));
                    v.push(B::Reihe(vec![B::Zahl { titel: t("abloese"), wert: money(*fee) }, B::Zahl { titel: t("raten"), wert: t("raten_keine") }, B::Zahl { titel: t("gehalt"), wert: crate::world::lohn(pl.wage) }, B::Zahl { titel: t("vertrag"), wert: crate::date::season_label(pl.contract_end) }]));
                    v.push(B::Balken { titel: t("gegen_marktwert"), anteil: (*fee / pl.value.max(1.0) / 2.0) as f32, text: format!("{:.0} %", fee / pl.value.max(1.0) * 100.0), farbe: if *fee >= pl.value { 1 } else { 2 } });
                    v.push(B::Zahl { titel: t("klauseln"), wert: t("klauseln_keine") });
                }
                Action::Expiring { pid } => {
                    let pl = &c.world.players[*pid];
                    let wunsch = crate::verhandlung::wunschgehalt(pl, c.world.lohn_basis(*pid, c.own), c.world.lohnniveau(c.own), pl.ps.rolle);
                    v.push(B::Reihe(vec![B::Foto { pid: *pid, r: 36.0 }, B::Titel(pl.name.clone())]));
                    v.push(B::Reihe(vec![B::Zahl { titel: t("gehalt"), wert: crate::world::lohn(pl.wage) }, B::Zahl { titel: t("wunsch"), wert: crate::world::lohn(wunsch) }, B::Zahl { titel: t("laufzeit"), wert: crate::tf!("ui.post.jahre", crate::verhandlung::wunschlaufzeit(pl.age)) }]));
                    v.push(B::Balken { titel: t("wunsch_gegen_gehalt"), anteil: (pl.wage / wunsch.max(1.0)).min(1.0) as f32, text: format!("{:.0} %", pl.wage / wunsch.max(1.0) * 100.0), farbe: 3 });
                }
                Action::JobOffer { club, wage } => {
                    let k = &c.world.clubs[*club];
                    v.push(B::Reihe(vec![B::Wappen { club: *club }, B::Titel(k.name.clone())]));
                    v.push(B::Reihe(vec![B::Zahl { titel: t("gehalt"), wert: crate::world::lohn(*wage) }, B::Zahl { titel: t("liga"), wert: c.world.leagues[k.league].anzeige() }, B::Zahl { titel: t("platz"), wert: c.world.rank_of(*club).to_string() }]));
                }
                // a sponsor request (Fabian 24.11.): the brand as a word mark, the deal in figures, its place in the pyramid
                Action::Wahl { art, .. } if art.starts_with("wv:sponsor|") => {
                    let name = art.trim_start_matches("wv:sponsor|");
                    if let Some(o) = c.wi.angebote.iter().find(|o| o.name == name).or_else(|| c.wi.vertraege.iter().find(|o| o.name == name)) {
                        v.push(B::Zeitung { name: name.to_string(), schlagzeile: crate::wirtschaft::sponsor_de_t()[o.art as usize].to_string(), text: crate::wirtschaft::marke(name).map(|m| m.beschreibung.clone()).unwrap_or_default() });
                        let jahre = o.bis + 1 - c.world.season.min(o.bis);
                        v.push(B::Reihe(vec![B::Zahl { titel: t("pro_jahr"), wert: money(o.jahr) }, B::Zahl { titel: t("laufzeit"), wert: crate::tf!("ui.post.jahre", jahre) }, B::Zahl { titel: t("bonus"), wert: money(o.bonus) }, B::Zahl { titel: t("gesamt"), wert: money(o.jahr * jahre as f64) }]));
                        let belegt = c.wi.vertraege.iter().filter(|s| s.art == o.art && s.bis > c.world.season).count();
                        let plaetze = crate::wirtschaft::plaetze(o.art);
                        v.push(B::Balken { titel: t("pyramide"), anteil: belegt as f32 / plaetze.max(1) as f32, text: crate::tf!("ui.post.belegt", belegt, plaetze), farbe: 3 });
                    }
                }
                // an investor: who, how much, which share
                Action::Wahl { art, .. } if art.starts_with("wv:investor|") => {
                    let teile: Vec<&str> = art.trim_start_matches(crate::id("wv:")).split('|').collect();
                    if let (Some(summe), Some(anteil), Some(name)) = (teile.get(2).and_then(|x| x.parse::<f64>().ok()), teile.get(3), teile.get(5)) {
                        v.push(B::Zeitung { name: name.to_string(), schlagzeile: crate::inhalt::t("ui.sponsor.investor").to_string(), text: String::new() });
                        v.push(B::Reihe(vec![B::Zahl { titel: t("kapital"), wert: money(summe) }, B::Zahl { titel: t("anteil"), wert: format!("{anteil} %") }, B::Zahl { titel: t("umsatz"), wert: money(c.umsatz_prognose()) }]));
                    }
                }
                _ => { if let Some(p) = erst { v.push(B::Foto { pid: p, r: 36.0 }); v.push(B::Zahl { titel: t("marktwert"), wert: c.wert_text(p) }); } }
            }
            if let Some(n) = erst.and_then(|p| c.negs.iter().find(|n| n.pid == p && n.stage < 2)) {
                v.push(B::Reihe(vec![B::Zahl { titel: t("runde"), wert: (n.round + 1).to_string() }, B::Balken { titel: t("geduld"), anteil: 1.0 - n.round as f32 / 6.0, text: crate::tf!("ui.post.runde_von", n.round + 1, 6), farbe: 3 }]));
            }
            v.push(B::Text(m.body.clone()));
            v
        }
        Art::Gespraech => {
            if amt_spricht(m) { return vec![B::Zitat { pid: None, name: sprecher(c, &m.from), text: m.body.clone() }]; }
            // the bigger partner's offer (farm.rs) is about players, but its club speaks
            let Some(p) = erst.filter(|_| !matches!(m.action_art(), Some("leihgabe" | "abwerbung"))) else { return vec![B::Gesicht { name: sprecher(c, &m.from) }, B::Text(m.body.clone())] };
            let pl = &c.world.players[p];
            let mut werte = c.moral_verlauf.get(&pl.id).cloned().unwrap_or_default();
            werte.push(pl.morale);
            // his card above shows the morale; without a club he has none
            let mut reihe = if pl.team < 0 { vec![B::Zahl { titel: t("stimmung"), wert: format!("{:.0}", pl.morale) }] } else { vec![] };
            reihe.extend([B::Diagramm { titel: t("moral_verlauf"), werte }, B::Zahl { titel: t("einsaetze"), wert: pl.apps.to_string() }, B::Zahl { titel: t("bank"), wert: pl.benched.to_string() }, B::Zahl { titel: t("rolle"), wert: crate::mensch::rolle_name(pl.ps.rolle).into() }]);
            vec![B::Reihe(reihe),
                B::Zitat { pid: spricht_selbst(c, m, p).then_some(p), name: sprecher(c, &m.from), text: m.body.clone() }]
        }
        Art::Vorstand => {
            let rang = c.world.rank_of(c.own);
            vec![B::Reihe(vec![B::Ring { titel: t("vertrauen"), anteil: c.mensch.vorstand / 100.0, text: format!("{:.0}", c.mensch.vorstand) },
                    B::Zahl { titel: t("ziel_platz"), wert: crate::tf!("ui.post.ziel_gegen_platz", c.club().goal_pos, rang) }, B::Zahl { titel: t("budget"), wert: money(c.transfer_budget) }, B::Zahl { titel: t("kasse"), wert: money(c.club().balance) }]),
                B::Zitat { pid: None, name: sprecher(c, &m.from), text: m.body.clone() }]
        }
        Art::Verletzung => {
            let Some(p) = erst else { return vec![B::Gesicht { name: sprecher(c, &m.from) }, B::Text(m.body.clone())] };
            let pl = &c.world.players[p];
            let tage = pl.inj as f32;
            let phasen = vec![(t("phase_behandlung"), tage > 21.0), (t("phase_aufbau"), tage > 7.0 && tage <= 21.0), (t("phase_mannschaft"), tage <= 7.0)];
            vec![B::Reihe(vec![B::Zahl { titel: t("koerperstelle"), wert: if pl.inj_name.is_empty() { t("unbekannt") } else { pl.inj_name.clone() } }, B::Zahl { titel: t("rueckkehr"), wert: crate::date::short(c.world.season, c.world.day + pl.inj as u32) }]),
                B::Balken { titel: t("ausfall"), anteil: (tage / 90.0).min(1.0), text: crate::tf!("ui.post.tage", pl.inj), farbe: 2 },
                B::Phasen(phasen),
                B::Zitat { pid: None, name: sprecher(c, &m.from), text: m.body.clone() }]
        }
        Art::Presse => vec![B::Zeitung { name: sprecher(c, &m.from), schlagzeile: m.title.clone(), text: m.body.clone() },
            B::Reihe(vec![B::Gesicht { name: sprecher(c, &m.from) }, B::Balken { titel: t("fans"), anteil: c.fans / 100.0, text: format!("{:.0}", c.fans), farbe: 1 }, B::Balken { titel: t("vorstand"), anteil: c.mensch.vorstand / 100.0, text: format!("{:.0}", c.mensch.vorstand), farbe: 0 }])],
        Art::Talent => {
            let Some(p) = erst else { return vec![B::Text(m.body.clone())] };
            let pl = &c.world.players[p];
            let kader: Vec<f32> = c.squad().into_iter().filter(|&q| part_of(&c.world.players[q].pos) == part_of(&pl.pos) && q != p).map(|q| c.gesamt(q).wert).collect();
            let wert = c.staerke_schluessel(p) as f32 / 2.0;
            let schnitt = if kader.is_empty() { wert } else { kader.iter().sum::<f32>() / kader.len() as f32 };
            vec![B::Reihe(vec![B::Zahl { titel: t("alter"), wert: pl.age.to_string() }, B::Zahl { titel: t("position"), wert: pos_de(&pl.pos).into() }, B::Sterne { titel: t("potenzial"), von: profil_sterne(pl.pot - 4.0), bis: profil_sterne(pl.pot + 4.0) }]),
                B::Balken { titel: t("gegen_kader"), anteil: (wert / schnitt.max(1.0)).min(1.0), text: crate::tf!("ui.post.staerke_gegen_schnitt", format!("{wert:.0}"), format!("{schnitt:.0}")), farbe: 0 },
                B::Text(m.body.clone())]
        }
        Art::Gegner => {
            let Some(g) = berichts_verein(c, m) else { return vec![B::Text(m.body.clone())] };
            let cl = &c.world.clubs[g];
            let l = cl.league;
            let tab = c.world.table(l);
            let zeile = tab.iter().position(|r| r.club == g);
            let zahl = |titel: &str, wert: String| B::Zahl { titel: crate::inhalt::t(titel).to_string(), wert };
            let st = crate::mensch::kaderstaerke(&c.world, g) - crate::mensch::kaderstaerke(&c.world, c.own);
            let spiel = berichts_spiel(c, m, g);
            // the club in numbers, today's
            let mut eins = vec![B::Wappen { club: g }, zahl("ui.post.platz", zeile.filter(|&i| tab[i].p > 0).map_or_else(|| "–".into(), |i| (i + 1).to_string()))];
            if let Some(r) = zeile.map(|i| &tab[i]) { eins.push(zahl("ui.post.punkte", r.pts.to_string())); eins.push(zahl("ui.saison.tore", format!("{}:{}", r.gf, r.ga))); } // roh
            if let Some(f) = &spiel {
                // their record at home when they are at home against us, else away
                let heim = f.h == g;
                let mut b = [0; 3];
                for x in c.world.leagues[l].fixtures.iter().filter(|x| x.hg >= 0 && if heim { x.h == g } else { x.a == g }) { b[match (x.hg.cmp(&x.ag), heim) { (std::cmp::Ordering::Equal, _) => 1, (std::cmp::Ordering::Greater, true) | (std::cmp::Ordering::Less, false) => 0, _ => 2 }] += 1; }
                let buchst = ['S', 'U', 'N'].map(|k| crate::inhalt::t(&format!("ui.form.{k}"))).join("-"); // roh
                eins.push(B::Zahl { titel: format!("{} ({buchst})", crate::inhalt::t(if heim { "ui.saison.heim" } else { "ui.saison.auswaerts" })), wert: format!("{}-{}-{}", b[0], b[1], b[2]) }); // roh
            }
            eins.push(zahl("ui.post.staerke_gegen_uns", format!("{st:+.1}").replace('-', "−")));
            let mut zwei = vec![];
            if !cl.manager.is_empty() { zwei.push(zahl("ui.verein.trainer", crate::inhalt::anzeige(&cl.manager).to_string())); }
            if let Some(p) = cl.squad.iter().map(|&p| &c.world.players[p]).filter(|p| p.goals > 0).max_by_key(|p| p.goals) { zwei.push(zahl("ui.post.torjaeger", format!("{} ({})", p.name, p.goals))); } // roh
            if let Some(x) = c.direktvergleich(g).spiele.first() { zwei.push(zahl("ui.gd.reiter_direkt", crate::tf!("ui.gd.zuletzt", x.tore, x.gegentore, crate::date::season_label(x.season)))); }
            let mut v = vec![B::Reihe(eins)];
            if !zwei.is_empty() { v.push(B::Reihe(zwei)); }
            // how they play; the eleven and the plan only for a match still to come, afterwards its result
            let stil = match cl.style { -1 => "ui.taktik.steht_tief_und_kontert", 1 => "ui.taktik.spielt_offensiv_nach_vorn", _ => "ui.taktik.spielt_ausgewogen" };
            let mut saetze = vec![crate::tf!("ui.taktik.spielweise", cl.name, crate::inhalt::t(stil))];
            saetze.extend(c.fl27_gegnerzeile(g));
            let kommt = spiel.is_some_and(|f| f.hg < 0);
            match spiel {
                Some(f) if f.hg < 0 => {
                    let nur_text = B::Text(saetze.join(crate::id("\n")));
                    saetze.extend(c.gegner_erwartung(g));
                    v.push(aufstellung_block(c, m, g, saetze).unwrap_or(nur_text));
                }
                f => {
                    if let Some(f) = f { v.push(B::Anzeige { h: f.h, a: f.a, hg: f.hg, ag: f.ag }); }
                    v.push(B::Text(saetze.join(crate::id("\n"))));
                }
            }
            let karten: Vec<B> = wer.iter().take(3).map(|&p| schluessel_karte(c, p)).collect();
            let karten = if karten.is_empty() { vec![] } else { vec![B::Titel(t("schluesselspieler")), B::Reihe(karten)] };
            // a played match has no eleven: the results fill the room under the score
            let ab = if kommt { v.len() } else { usize::MAX };
            let mut spiele: Vec<(Wo, usize)> = (0..c.world.leagues[l].fixtures.len()).map(|i| (Wo::Liga(l), i)).collect();
            for (k, cup) in c.world.cups.iter().enumerate() { spiele.extend((0..cup.fx.len()).map(|i| (Wo::Pokal(k), i))); }
            spiele.retain(|&x| { let f = c.fixture(x); f.hg >= 0 && (f.h == g || f.a == g) });
            spiele.sort_by_key(|&x| std::cmp::Reverse(c.fixture(x).day));
            spiele.truncate(5);
            if !spiele.is_empty() { v.push(B::Titel(t("form_letzte"))); v.push(B::Letzte { club: g, spiele }); }
            let sw = crate::taktik::schwaechen(&c.world, g, c.own);
            let gut: Vec<String> = sw.iter().filter(|x| x.1).map(|x| crate::taktik::bereich_wort(x.0).to_string()).collect();
            let schlecht: Vec<String> = sw.iter().filter(|x| !x.1).map(|x| crate::taktik::bereich_wort(x.0).to_string()).collect();
            if !gut.is_empty() || !schlecht.is_empty() { v.push(B::Titel(t("staerken_schwaechen"))); v.push(B::Chips { gut, schlecht }); }
            let ab = ab.min(v.len());
            v.splice(ab..ab, karten);
            // the assistant's plan, his training tip and the referee: the end of the text
            let teile: Vec<&str> = m.body.split(" · ").collect(); // roh
            let ab = teile.iter().position(|z| crate::inhalt::SPRACHEN.iter().any(|&s| z.starts_with(crate::inhalt::tf_in(s, "ui.taktik.plan", &[String::new()]).trim()))).unwrap_or(teile.len() - 1);
            v.push(B::Zitat { pid: None, name: sprecher(c, &m.from), text: teile[ab..].join(" · ") }); // roh
            v
        }
        Art::Meilenstein => vec![B::Siegel { titel: m.title.clone() }, B::Reihe(vec![B::Wappen { club: c.own }, B::Zahl { titel: t("datum"), wert: m.spieltag.map_or_else(|| crate::date::long(m.season, m.day), |a| crate::date::long(a / crate::date::SEASON_DAYS, a % crate::date::SEASON_DAYS)) }, B::Zahl { titel: t("platz"), wert: c.world.rank_of(c.own).to_string() }]), B::Text(m.body.clone())],
        Art::Allgemein => {
            let mut v = vec![B::Reihe(vec![B::Gesicht { name: sprecher(c, &m.from) }, B::Zahl { titel: t("datum"), wert: crate::date::long(m.season, m.day) }, B::Wappen { club: c.own }])];
            if let Some(p) = erst { v.push(B::Foto { pid: p, r: 30.0 }); }
            v.extend(text_bloecke(&m.body));
            v
        }
    }
}

/// The club an opponent report is about: stored in the message; older ones name it in the title, in the language of then.
/// A key player may have moved since, so his club comes last.
fn berichts_verein(c: &Career, m: &Msg) -> Option<usize> {
    if let Some(&k) = m.vereine.first().filter(|&&k| k < c.world.clubs.len()) { return Some(k); }
    let von_spieler = m.spieler.first().filter(|&&p| p < c.world.players.len()).and_then(|&p| verein_von(c, p));
    let marke = "\u{1}"; // roh
    let aus_titel = crate::inhalt::SPRACHEN.iter().find_map(|&s| {
        let vorlage = crate::inhalt::tf_in(s, "ui.pages.gegnerbericht", &[marke.to_string()]);
        let (vor, nach) = vorlage.split_once(marke)?;
        let name = m.title.strip_prefix(vor)?.strip_suffix(nach)?;
        // two clubs of one name: the one the key player is at
        von_spieler.filter(|&k| c.world.clubs[k].name == name).or_else(|| c.world.clubs.iter().position(|k| k.name == name))
    });
    aus_titel.or(von_spieler).or_else(|| c.next_match().map(|f| if f.h == c.own { f.a } else { f.h }))
}
/// The match an opponent report was written for (it comes the day before), as it stands today; None for past seasons.
fn berichts_spiel(c: &Career, m: &Msg, g: usize) -> Option<Fixture> {
    if m.season != c.world.season { return None; }
    c.own_fixtures().into_iter().map(|x| x.1).find(|f| (f.h == g || f.a == g) && f.day >= m.day && f.day <= m.day + 14)
}
/// The opponent's eleven and plan for the match to come.
fn aufstellung_block(c: &Career, m: &Msg, g: usize, saetze: Vec<String>) -> Option<B> {
    let (name, elf) = gegner_elf(c, g);
    if elf.is_empty() { return None; }
    // who is out and would be good enough for this eleven
    let ovr = |p: usize| c.world.players[p].ovr;
    let ab = elf.iter().map(|x| ovr(x.1)).fold(f32::MAX, f32::min);
    let mut weg: Vec<usize> = c.world.clubs[g].squad.iter().copied().filter(|&p| c.world.players[p].youth == 0 && !c.world.verfuegbar(p) && ovr(p) >= ab && !elf.iter().any(|x| x.1 == p)).collect();
    weg.sort_by(|&a, &b| ovr(b).total_cmp(&ovr(a)));
    let grund = |p: usize| if c.world.players[p].inj > 0 { "ui.merk.verletzt" } else { "ui.wort.gesperrt" };
    let fehlen = weg.iter().take(3).map(|&p| format!("{} ({})", c.world.players[p].name, crate::inhalt::t(grund(p)))).collect::<Vec<_>>().join(", ");
    let form = c.world.table(c.world.clubs[g].league).into_iter().find(|r| r.club == g).map(|r| r.form).unwrap_or_default();
    Some(B::Aufstellung { club: g, name, elf, gold: m.spieler.clone(), saetze, stil: c.gegner_stil(g), form, fehlen })
}

/// The card of a key player: public numbers always, everything else only as far as our scouts know him (scouting.rs).
fn schluessel_karte(c: &Career, p: usize) -> B {
    let pl = &c.world.players[p];
    let fehlt = if pl.inj > 0 { Some(crate::tf!("ui.pages.verletzt_tage", pl.inj_name, pl.inj)) } else { c.world.gesperrt(p).then(|| crate::tf!("ui.post.gesperrt", c.world.sperren_text(p))) };
    let staerke_satz = || {
        let gr = crate::scoutbericht::gruppe(&pl.pos);
        let (plus, _) = c.staerken_schwaechen(p, gr, &c.massstab(gr));
        plus.first().map(|m| format!("{}{}", if m.wohl { crate::inhalt::t("ui.sb.wohl") } else { "" }, crate::inhalt::t(&format!("ui.sb.plus.{}", crate::entwicklung::NAMEN[m.i])))).unwrap_or_default()
    };
    // how he moves in his role says more than his best ability
    let rolle = crate::pages::bekannte_rolle(c, p);
    B::Schluessel { pid: p, rolle, fehlt: fehlt.is_some(), hinweis: fehlt.unwrap_or_else(|| rolle.map_or_else(staerke_satz, |t| crate::pages::typ_text(t).into())), staerke: c.staerke_text(p), wert: c.wert_text(p), spinne: bekannte_werte(c, p).iter().all(|&x| x) }
}

/// The week in the world: results of the own league, the table around the own place with arrows, the top scorer,
/// the transfers of the week, the surprise, European results, injuries at the rivals.
fn woche_bausteine(c: &Career, m: &Msg) -> Vec<B> {
    let t = |k: &str| crate::inhalt::t(&format!("ui.post.{k}")).to_string();
    let (bis, von) = (m.day, m.day.saturating_sub(7));
    let l = c.league();
    let lg = &c.world.leagues[l];
    let woche = |d: u32| d > von && d <= bis;
    let rang = c.world.rank_of(c.own);
    let pkt = c.world.table(l).iter().find(|r| r.club == c.own).map_or(0, |r| r.pts);
    let mut v = vec![B::Reihe(vec![B::Wappen { club: c.own }, B::Zahl { titel: t("platz"), wert: rang.to_string() }, B::Zahl { titel: crate::inhalt::t("ui.post.punkte").into(), wert: pkt.to_string() }, B::Zahl { titel: t("liga"), wert: lg.anzeige() }]), B::Titel(t("ergebnisse"))];
    let erg: Vec<(usize, usize, i8, i8)> = lg.fixtures.iter().filter(|f| woche(f.day) && f.hg >= 0).map(|f| (f.h, f.a, f.hg, f.ag)).collect();
    if erg.is_empty() { v.push(B::Text(t("keine_spiele"))); } else { v.push(B::Ergebnisse(erg)); }
    // table around the own place, the arrow from the table of a week ago
    let tab = c.world.table(l);
    let jetzt: Vec<usize> = tab.iter().map(|r| r.club).collect();
    let vorher = if lg.fixtures.iter().any(|f| f.day <= von && f.hg >= 0) { tabelle_bis(c, l, von) } else { jetzt.clone() };
    if let Some(i) = jetzt.iter().position(|&k| k == c.own) {
        let a = i.saturating_sub(2);
        let zeilen: Vec<(usize, usize, i32, i32)> = (a..(a + 5).min(jetzt.len())).map(|j| { let alt = vorher.iter().position(|&k| k == jetzt[j]).unwrap_or(j) as i32; (j + 1, jetzt[j], tab[j].pts, alt - j as i32) }).collect();
        v.push(B::Tabelle(zeilen));
    }
    let mut torj: Vec<usize> = lg.teams.iter().flat_map(|&k| c.world.clubs[k].squad.iter().copied()).filter(|&p| c.world.players[p].goals > 0).collect();
    torj.sort_by_key(|&p| std::cmp::Reverse(c.world.players[p].goals));
    let mut reihe = vec![];
    if let Some(&p) = torj.first() { reihe.push(B::Foto { pid: p, r: 28.0 }); reihe.push(B::Zahl { titel: t("torjaeger"), wert: crate::tf!("ui.post.name_tore", c.world.players[p].name, c.world.players[p].goals) }); }
    // the surprise: the weakest winner of the week by club strength, in the detailed leagues
    let mut ueber: Option<(f32, usize, usize, i8, i8)> = None;
    for g in c.world.leagues.iter().filter(|g| g.detail <= 1) {
        for f in g.fixtures.iter().filter(|f| woche(f.day) && f.hg >= 0 && f.hg != f.ag) {
            let (s, n) = if f.hg > f.ag { (f.h, f.a) } else { (f.a, f.h) };
            let d = c.world.clubs[n].level - c.world.clubs[s].level;
            if d > ueber.map_or(4.0, |u| u.0) { ueber = Some((d, f.h, f.a, f.hg, f.ag)); }
        }
    }
    if let Some((_, h, a, hg, ag)) = ueber { reihe.push(B::Zahl { titel: t("ueberraschung"), wert: crate::tf!("ui.post.ergebnis_text", c.world.clubs[h].short, hg, ag, c.world.clubs[a].short) }); }
    if !reihe.is_empty() { v.push(B::Reihe(reihe)); }
    let neue: Vec<B> = c.world.players.iter().enumerate().filter(|(_, p)| p.team >= 0 && p.youth == 0 && p.joined > von && p.joined <= bis && p.joined > 0 && p.ovr >= 70.0)
        .take(3).map(|(i, p)| B::Transfer { pid: i, nach: p.team as usize, wert: p.value }).collect();
    if !neue.is_empty() { v.push(B::Titel(t("transfers"))); v.push(B::Reihe(neue)); }
    let euro: Vec<(usize, usize, i8, i8)> = c.world.cups.iter().filter(|k| (1..=3).contains(&k.kind)).flat_map(|k| k.fx.iter()).filter(|x| woche(x.f.day) && x.f.hg >= 0).take(6).map(|x| (x.f.h, x.f.a, x.f.hg, x.f.ag)).collect();
    if !euro.is_empty() { v.push(B::Titel(t("europapokal"))); v.push(B::Ergebnisse(euro)); }
    if let Some(i) = jetzt.iter().position(|&k| k == c.own) {
        let rivalen: Vec<usize> = jetzt.iter().enumerate().filter(|(j, &k)| k != c.own && (*j as i32 - i as i32).abs() <= 3).map(|(_, &k)| k).collect();
        let mut verl: Vec<usize> = rivalen.iter().flat_map(|&k| c.world.clubs[k].squad.iter().copied()).filter(|&p| c.world.players[p].inj > 0).collect();
        verl.sort_by(|a, b| c.world.players[*b].ovr.partial_cmp(&c.world.players[*a].ovr).unwrap());
        let chips: Vec<String> = verl.iter().take(4).map(|&p| { let pl = &c.world.players[p]; crate::tf!("ui.post.verletzt_bei", pl.name, c.world.clubs[pl.team as usize].short, pl.inj) }).collect();
        if !chips.is_empty() { v.push(B::Titel(t("verletzte_rivalen"))); v.push(B::Chips { gut: vec![], schlecht: chips }); }
    }
    v
}
/// The table order of a league counting only the matches played up to a day.
fn tabelle_bis(c: &Career, l: usize, tag: u32) -> Vec<usize> {
    let lg = &c.world.leagues[l];
    let mut pkt: Vec<(usize, i32, i32)> = lg.teams.iter().map(|&k| (k, 0, 0)).collect();
    for f in lg.fixtures.iter().filter(|f| f.day <= tag && f.hg >= 0) {
        let (hp, ap) = if f.hg > f.ag { (3, 0) } else if f.hg < f.ag { (0, 3) } else { (1, 1) };
        if let Some(x) = pkt.iter_mut().find(|x| x.0 == f.h) { x.1 += hp; x.2 += f.hg as i32 - f.ag as i32; }
        if let Some(x) = pkt.iter_mut().find(|x| x.0 == f.a) { x.1 += ap; x.2 += f.ag as i32 - f.hg as i32; }
    }
    pkt.sort_by(|a, b| (b.1, b.2).cmp(&(a.1, a.2)));
    pkt.into_iter().map(|x| x.0).collect()
}

/// Height a block needs at width `w`.
fn b_hoehe(ui: &Ui, b: &B, w: f32) -> f32 {
    match b {
        B::Foto { r, .. } => 2.0 * r + 8.0,
        B::Wappen { .. } | B::Gesicht { .. } => 64.0,
        B::Zahl { .. } => 54.0,
        B::Balken { .. } | B::Sterne { .. } => 50.0,
        B::Ring { .. } => 96.0,
        B::Diagramm { .. } => 80.0,
        B::Radar { .. } => 170.0,
        B::Chips { gut, schlecht } => 34.0 * ((gut.len() + schlecht.len()).max(1) as f32 / 3.0).ceil(),
        B::Zitat { text, .. } => (umbruch(ui, text, w - 84.0, usize::MAX).0.len() as f32 * 21.0 + 30.0).max(64.0),
        B::Anzeige { .. } => 86.0,
        B::Ergebnisse(v) => 36.0 * ((v.len() as f32) / 2.0).ceil(),
        B::Tabelle(v) => 26.0 * v.len() as f32 + 6.0,
        B::Transfer { .. } => 64.0,
        B::Spielerband { .. } => 76.0,
        B::Schluessel { .. } => 368.0,
        B::Aufstellung { .. } => 420.0,
        B::Letzte { spiele, .. } => 32.0 * spiele.len() as f32,
        B::Kommend { dran, .. } => if *dran { 78.0 } else { 54.0 },
        B::Pillen(v) => 30.0 * ((v.len() as f32) / 4.0).ceil(),
        B::Zeitung { text, .. } => umbruch(ui, text, w - 40.0, ZEITUNG_ZEILEN).0.len() as f32 * 21.0 + 84.0,
        B::Siegel { .. } => 110.0,
        B::Phasen(_) => 40.0,
        B::Titel(_) => 30.0,
        B::Kacheln(v) => 124.0 * ((v.len() as f32) / 3.0).ceil(),
        B::Elf(_) => 300.0,
        B::Urteil { .. } => 86.0,
        B::Rang(v) => 28.0 + v.len() as f32 * 36.0,
        B::Text(s) => umbruch(ui, s, w, TEXT_ZEILEN).0.len() as f32 * 21.0 + 6.0,
        B::Reihe(v) => v.iter().map(|x| b_hoehe(ui, x, w / v.len().max(1) as f32 - 10.0)).fold(0.0, f32::max),
    }
}
fn farbe_von(f: u8) -> Color { match f { 1 => Theme::gut(), 2 => Theme::problem(), 3 => Theme::achtung(), _ => Theme::akzent() } }
/// Draws the blocks top down into `r`; when they do not all fit, the area scrolls block by block (wheel or bar).
/// Something a name in a message text leads to (Fabian 23.11.: clubs and players clickable).
#[derive(Clone, Copy, PartialEq)]
pub enum Ziel { Spieler(usize), Verein(usize), Spiel(usize, usize) }
thread_local! {
    /// The names of the message being drawn with their targets (None: a name that is no link), the longest first, and the
    /// one clicked in this frame.
    static LINKS: std::cell::RefCell<Vec<(String, Option<Ziel>)>> = const { std::cell::RefCell::new(Vec::new()) };
    static KLICK: std::cell::Cell<Option<Ziel>> = const { std::cell::Cell::new(None) };
    /// The player of a line-up under the mouse in this frame: his popup is drawn over the whole message.
    static UNTER: std::cell::RefCell<Option<Unter>> = const { std::cell::RefCell::new(None) };
}
/// The most lines of a newspaper card and of a text block; a longer text ends with „…“ and shows whole under the mouse.
const ZEITUNG_ZEILEN: usize = 14;
const TEXT_ZEILEN: usize = 10;
/// One line of a message text: `punkt` starts a list item, `ein` is its hanging indent, `fett` (its heading) stands before `rest`.
#[derive(Debug, PartialEq)]
struct Zeile { punkt: bool, ein: f32, fett: String, rest: String }
/// Where the heading of a list item ends: behind the first ": ", unless a quote or a whole sentence stands before it.
fn fett_bis(s: &str) -> usize {
    let Some(i) = s.find(": ") else { return 0 };
    let vor = &s[..i];
    // "St. Pauli" and "1. FC Köln" are no end of a sentence
    let satz = vor.match_indices(['.', '!', '?', '…']).any(|(k, z)| vor[k + z.len()..].starts_with(char::is_whitespace) && (z != "." || vor[..k].chars().rev().take_while(|c| c.is_alphanumeric()).count() > 3));
    if satz || vor.contains(['"', '“', '”', '„', '«', '»']) { 0 } else { i + 1 }
}
/// Wraps a message text: "• " starts a list item (older messages have their items in one line), a name of `namen` stays
/// whole. `mess` measures a text, bold or not.
fn umbrechen(s: &str, w: f32, namen: &[String], mess: &dyn Fn(&str, bool) -> f32) -> Vec<Zeile> {
    const FEST: char = '\u{a0}';
    let mut s = if s.starts_with("• ") { s.replace(" • ", crate::id("\n• ")) } else { s.to_string() };
    for n in namen.iter().filter(|n| n.contains(' ')) { s = s.replace(n.as_str(), &n.replace(' ', crate::id("\u{a0}"))); }
    let klar = |t: &str| t.replace(FEST, " ");
    let luecke = mess("| |", false) - mess("||", false);
    let breite = |a: &str, b: &str| (if a.is_empty() { 0.0 } else { mess(&klar(a), true) }) + (if a.is_empty() || b.is_empty() { 0.0 } else { luecke }) + (if b.is_empty() { 0.0 } else { mess(&klar(b), false) });
    let mut out = vec![];
    for absatz in s.split('\n') {
        let (mut punkt, text) = absatz.strip_prefix("• ").map_or((false, absatz), |t| (true, t));
        let ein = if punkt { mess("•", false) + luecke } else { 0.0 };
        let (kopf, rumpf) = text.split_at(if punkt { fett_bis(text) } else { 0 });
        let teile = |t: &'_ str| t.split(|c: char| c.is_whitespace() && c != FEST).filter(|x| !x.is_empty()).map(String::from).collect::<Vec<_>>();
        let (mut fett, mut rest) = (String::new(), String::new());
        for (wort, f) in teile(kopf).into_iter().map(|x| (x, true)).chain(teile(rumpf).into_iter().map(|x| (x, false))) {
            let (mut a, mut b) = (fett.clone(), rest.clone());
            let z = if f { &mut a } else { &mut b };
            if !z.is_empty() { z.push(' '); }
            z.push_str(&wort);
            if breite(&a, &b) > w - ein && !(fett.is_empty() && rest.is_empty()) {
                out.push(Zeile { punkt, ein, fett: klar(&fett), rest: klar(&rest) });
                punkt = false;
                (fett, rest) = if f { (wort, String::new()) } else { (String::new(), wort) };
            } else { (fett, rest) = (a, b); }
        }
        if !(fett.is_empty() && rest.is_empty()) { out.push(Zeile { punkt, ein, fett: klar(&fett), rest: klar(&rest) }); }
    }
    out
}
/// The lines of a message text at 16, at most `max`; true when the end was cut (the last line then ends with „…“).
fn umbruch(ui: &Ui, s: &str, w: f32, max: usize) -> (Vec<Zeile>, bool) {
    let namen: Vec<String> = LINKS.with(|l| l.borrow().iter().map(|x| x.0.clone()).collect());
    let mut z = umbrechen(s, w, &namen, &|t, fett| if fett { ui.measure_semi(t, 16.0) } else { ui.measure(t, 16.0) });
    let zu_lang = z.len() > max;
    z.truncate(max);
    if zu_lang { if let Some(l) = z.last_mut() { let kurz = l.rest.rsplit_once(' ').map_or("", |x| x.0).to_string(); l.rest = format!("{kurz}…"); } }
    (z, zu_lang)
}
/// Draws a message text from the baseline `y` on: list items, headings, names as links in the colour `link`.
fn zeilen_zeichnen(ui: &Ui, s: &str, x: f32, y: f32, w: f32, max: usize, farbe: Color, link: Color) {
    let (zs, zu_lang) = umbruch(ui, s, w, max);
    for (k, z) in zs.iter().enumerate() {
        let (mut x, y) = (x, y + k as f32 * 21.0);
        if z.punkt { ui.text("•", x, y, 16.0, farbe); }
        x += z.ein;
        if !z.fett.is_empty() {
            ui.text_semi(&z.fett, x, y, 16.0, farbe);
            links_zeichnen(ui, &z.fett, x, y, true, link);
            x += ui.measure_semi(&z.fett, 16.0) + ui.measure("| |", 16.0) - ui.measure("||", 16.0);
        }
        if !z.rest.is_empty() { ui.text(&z.rest, x, y, 16.0, farbe); links_zeichnen(ui, &z.rest, x, y, false, link); }
    }
    if zu_lang && ui.info(Rect::new(x, y - 16.0, w, zs.len() as f32 * 21.0)) { *ui.tooltip.borrow_mut() = Some(s.to_string()); }
}
/// Underlines the known names in one drawn line and notes a click on one.
fn links_zeichnen(ui: &Ui, zeile: &str, x: f32, y: f32, fett: bool, farbe: Color) {
    let mess = |t: &str, g: f32| if fett { ui.measure_semi(t, g) } else { ui.measure(t, g) };
    // the size the line was really drawn in (a line wider than its card gets smaller)
    let g = ui.im_rahmen(zeile, x, y, 16.0, &mess).1;
    LINKS.with(|l| {
        let mut belegt: Vec<(usize, usize)> = vec![];
        for (name, ziel) in l.borrow().iter() {
            // a club may carry an ending ("Bayern Münchens"), a player's name is a whole word
            let stellen: Vec<usize> = if matches!(ziel, Some(Ziel::Verein(_))) { zeile.match_indices(name.as_str()).map(|x| x.0).collect() } else { wortstellen(zeile, name) };
            for start in stellen {
                if belegt.iter().any(|b| start < b.1 && b.0 < start + name.len()) { continue; }
                belegt.push((start, start + name.len()));
                let Some(ziel) = ziel else { continue };
                // a closing space has no width of its own: measured with a mark behind it
                let x0 = x + mess(&format!("{}|", &zeile[..start]), g) - mess("|", g);
                let w = mess(name, g);
                let feld = Rect::new(x0, y - 15.0, w, 20.0);
                let col = if feld.contains(ui.mouse) { farbe } else { alpha(farbe, 0.75) };
                if fett { ui.text_semi(name, x0, y, g, col); } else { ui.text(name, x0, y, g, col); }
                draw_rectangle(x0, y + 3.0, w, 1.5, col);
                ui.pad.link(feld);
                if ui.clicked && feld.contains(ui.mouse) { KLICK.with(|k| k.set(Some(*ziel))); }
            }
        }
    });
}
/// A player's name in a message block as a link: underlined under the mouse, a click opens his profile.
fn name_klick(ui: &Ui, p: usize, s: &str, x: f32, y: f32, size: f32) {
    let w = ui.measure(s, size);
    let feld = Rect::new(x, y - size, w, size * 1.3);
    if feld.contains(ui.mouse) { draw_line(x, y + 2.0, x + w, y + 2.0, 1.0, Theme::akzent()); }
    ui.pad.link(feld);
    if ui.clicked && feld.contains(ui.mouse) { KLICK.with(|k| k.set(Some(Ziel::Spieler(p)))); }
}
/// Draws the blocks and returns where they end: the bottom of the area when they scroll, else right under the last one,
/// so the buttons can follow the text (Discord wish 21.12.: no long way down to the buttons).
/// How many blocks from `start` on fit into `hoehe` (`hs`: heights with their gap of 8). A heading never stands alone at
/// the lower edge: it waits for what it announces.
fn b_passen(bs: &[B], hs: &[f32], start: usize, hoehe: f32) -> usize {
    let mut y = 0.0;
    let mut n = hs.iter().skip(start).take_while(|h| { y += **h; y - 8.0 <= hoehe }).count();
    if n > 1 && start + n < bs.len() && matches!(bs[start + n - 1], B::Titel(_)) { n -= 1; }
    n
}
fn b_bereich(ui: &Ui, v: &mut View, c: &Career, r: Rect, bs: &[B]) -> f32 {
    let w = r.w - 18.0;
    // a block higher than the area (large UI scale) gets the area: else it would never show
    let hs: Vec<f32> = bs.iter().map(|b| (b_hoehe(ui, b, w) + 8.0).min(r.h)).collect();
    // how many blocks fit at the end: the furthest the area can scroll
    let (mut rest, mut ab) = (0.0, bs.len());
    while ab > 0 && rest + hs[ab - 1] <= r.h { rest += hs[ab - 1]; ab -= 1; }
    let start = scroll_schritt(ui, v, r, bs.len(), bs.len() - ab, 1.0);
    let mut y = r.y;
    for (b, h) in bs.iter().zip(&hs).skip(start).take(b_passen(bs, &hs, start, r.h)) {
        b_eins(ui, c, Rect::new(r.x, y, w, h - 8.0), b);
        y += h;
    }
    if ab > 0 { r.y + r.h } else { y - 8.0 }
}

/// The page a message leads to, for a direct button (Discord wish 21.12.): the squad registration reminders, an injury
/// to the medical department, the board to the boardroom. Older registration messages are found by their title.
fn ziel_seite(m: &Msg, art: Art) -> Option<(Page, &'static str)> {
    let titel = ["ui.meldung.erinnerung_titel", "ui.meldung.winter_titel", "ui.meldung.liga_raus_titel"];
    let meldung = m.karte == "kadermeldung" || titel.iter().any(|k| { let vor = crate::inhalt::t(k).split("%1").next().unwrap_or(""); vor.chars().count() > 3 && m.title.starts_with(vor) });
    if meldung { return Some((Page::Kadermeldung, "ui.post.zur_meldung")); }
    if m.karte == "spielplan" { return Some((Page::Kalender, "liga.zum_kalender")); }
    if m.karte == "jugendnetz" { return Some((Page::Jugendnetz, "ui.post.zum_jugendnetz")); }
    // straight to where the matter is settled (Kai 26.12./27.12.): sponsor terms, the fixture list, the table
    if let Action::Wahl { art, .. } = &m.action {
        if art.starts_with("wv:sponsor|") { return Some((Page::Marken, "ui.post.zu_sponsoren")); }
        if art.starts_with(crate::id("testanfrage:")) || m.karte == crate::angebote::KARTE { return Some((Page::Kalender, "liga.zum_kalender")); }
    }
    match art { Art::Woche => Some((Page::Tabellen, "ui.post.zur_tabelle")), Art::Verletzung => Some((Page::Medizin, "ui.post.zur_medizin")), Art::Vorstand => Some((Page::Praesidium, "ui.post.zum_praesidium")), _ => None }
}
/// The opponent of `club` in a match: his number and the club, in a national cup maybe an amateur one (World::club).
fn gegner_in<'a>(c: &'a Career, f: &Fixture, club: usize) -> (usize, &'a crate::world::Club) {
    let g = if f.h == club { f.a } else { f.h };
    (g, c.world.club(g))
}
/// A click on a match: the club whose list of matches opens (an amateur club has none) and the match marked in it, the
/// latest played meeting of the two in this order.
fn spiel_ziel(c: &Career, h: usize, a: usize) -> (usize, Option<(u32, usize, usize)>) {
    let k = if c.world.ist_amateur(h) { a } else { h };
    (k, crate::pages::spiele_des_vereins(c, k).iter().rev().find(|x| x.f.h == h && x.f.a == a && x.f.hg >= 0).map(|x| (x.f.day, h, a)))
}
fn b_eins(ui: &Ui, c: &Career, r: Rect, b: &B) {
    if !matches!(b, B::Reihe(_)) { ui.rahmen(r); }
    let wappen = |k: usize, cx: f32, cy: f32, rr: f32| { let ((c1, _), cl) = (club_color(c, k), c.world.club(k)); ui.club_crest(cx, cy, rr, cl.id, c1, &cl.short); };
    match b {
        B::Foto { pid, r: rr } => { let pl = &c.world.players[*pid]; ui.player_photo(r.x + rr + 4.0, r.y + rr + 4.0, *rr, pl.id, &pl.name); }
        B::Wappen { club } => wappen(*club, r.x + 32.0, r.y + 32.0, 28.0),
        B::Gesicht { name } => ui.personal_kopf(r.x + 32.0, r.y + 32.0, 28.0, &c.club().name, name, crate::ui::Rolle::aus_name(name)),
        B::Zahl { titel, wert } => { ui.text(&ui.fit(titel, 13.0, r.w - 6.0), r.x, r.y + 16.0, 13.0, Theme::gedaempft()); ui.text_semi(&ui.fit(wert, 19.0, r.w - 6.0), r.x, r.y + 42.0, 19.0, Theme::text()); }
        B::Balken { titel, anteil, text, farbe } => {
            let wert = ui.fit(text, 13.0, r.w * 0.7);
            ui.text(&ui.fit(titel, 13.0, r.w - ui.measure(&wert, 13.0) - 18.0), r.x, r.y + 16.0, 13.0, Theme::gedaempft());
            ui.text_right(&wert, r.x + r.w - 6.0, r.y + 16.0, 13.0, Theme::text());
            ui.bar(r.x, r.y + 26.0, r.w - 6.0, 10.0, anteil.clamp(0.0, 1.0), farbe_von(*farbe));
        }
        B::Sterne { titel, von, bis } => {
            ui.text(&ui.fit(titel, 13.0, r.w * 0.55), r.x, r.y + 16.0, 13.0, Theme::gedaempft());
            if von < bis { ui.text_right(&crate::tf!("ui.post.sterne_spanne", format!("{von:.1}"), format!("{bis:.1}")), r.x + r.w - 6.0, r.y + 16.0, 13.0, Theme::text2()); }
            ui.sterne(r.x, r.y + 34.0, *bis, 8.0);
        }
        B::Ring { titel, anteil, text } => {
            ui.text(&ui.fit(titel, 13.0, r.w - 6.0), r.x, r.y + 16.0, 13.0, Theme::gedaempft());
            let (cx, cy, rr) = (r.x + 36.0, r.y + 58.0, 30.0);
            for i in 0..48 { let a = -std::f32::consts::FRAC_PI_2 + i as f32 / 48.0 * std::f32::consts::TAU; draw_circle(cx + a.cos() * rr, cy + a.sin() * rr, 3.2, if (i as f32 / 48.0) < *anteil { Theme::akzent() } else { Theme::ueberlagerung() }); }
            ui.text_center(text, cx, cy + 6.0, 16.0, Theme::text());
        }
        B::Diagramm { titel, werte } => {
            ui.text(titel, r.x, r.y + 14.0, 13.0, Theme::gedaempft());
            let (x0, y0, w, h) = (r.x, r.y + 22.0, r.w - 10.0, r.h - 26.0);
            rrect(x0, y0, w, h, 4.0, Theme::erhoehung());
            if werte.len() >= 2 {
                let pt = |i: usize| vec2(x0 + 6.0 + i as f32 / (werte.len() - 1) as f32 * (w - 12.0), y0 + h - 4.0 - werte[i].clamp(0.0, 100.0) / 100.0 * (h - 8.0));
                for i in 1..werte.len() { let (a, b2) = (pt(i - 1), pt(i)); draw_line(a.x, a.y, b2.x, b2.y, 2.0, Theme::akzent()); }
                let e = pt(werte.len() - 1); draw_circle(e.x, e.y, 3.5, Theme::akzent());
            } else if let Some(w0) = werte.first() { ui.text_center(&format!("{w0:.0}"), x0 + w / 2.0, y0 + h / 2.0 + 6.0, 18.0, Theme::text()); }
        }
        B::Radar { namen, werte } => {
            let (cx, cy, rr) = (r.x + r.w / 2.0, r.y + r.h / 2.0 + 4.0, (r.h / 2.0 - 22.0).min(r.w / 2.0 - 70.0));
            let n = werte.len().max(3);
            let wert = |i: usize| werte.get(i % werte.len().max(1)).copied().unwrap_or(0.0);
            let pt = |i: usize, f: f32| { let a = -std::f32::consts::FRAC_PI_2 + i as f32 / n as f32 * std::f32::consts::TAU; vec2(cx + a.cos() * rr * f, cy + a.sin() * rr * f) };
            for k in 1..=2 { for i in 0..n { let (a, b2) = (pt(i, k as f32 / 2.0), pt((i + 1) % n, k as f32 / 2.0)); draw_line(a.x, a.y, b2.x, b2.y, 1.0, Theme::kontur()); } }
            for i in 0..n { let (a, b2) = (pt(i, (wert(i) / 99.0).clamp(0.05, 1.0)), pt((i + 1) % n, (wert(i + 1) / 99.0).clamp(0.05, 1.0))); draw_triangle(vec2(cx, cy), a, b2, alpha(Theme::akzent(), 0.35)); draw_line(a.x, a.y, b2.x, b2.y, 2.0, Theme::akzent()); }
            for (i, nm) in namen.iter().enumerate().take(n) { let p = pt(i, 1.2); ui.text_center(&ui.fit(nm, 12.0, 90.0), p.x, p.y + 4.0, 12.0, Theme::text2()); }
        }
        B::Chips { gut, schlecht } => {
            let mut x = r.x; let mut y = r.y;
            for (s, col) in gut.iter().map(|s| (s, Theme::gut())).chain(schlecht.iter().map(|s| (s, Theme::problem()))) {
                let s = ui.fit(s, 14.0, r.w - 30.0);
                let w = ui.measure(&s, 14.0) + 22.0;
                if x + w > r.x + r.w { x = r.x; y += 34.0; }
                rrect(x, y + 4.0, w, 26.0, 13.0, alpha(col, 0.18)); ui.text(&s, x + 11.0, y + 22.0, 14.0, col);
                x += w + 8.0;
            }
        }
        B::Zitat { pid, name, text } => {
            rrect(r.x, r.y, r.w - 6.0, r.h, 10.0, Theme::erhoehung());
            match pid { Some(p) => ui.player_photo(r.x + 32.0, r.y + 32.0, 22.0, c.world.players[*p].id, name), None => ui.personal_kopf(r.x + 32.0, r.y + 32.0, 22.0, &c.club().name, name, crate::ui::Rolle::aus_name(name)) }
            ui.text_semi(&ui.fit(crate::inhalt::anzeige(name), 14.0, r.w - 90.0), r.x + 64.0, r.y + 20.0, 14.0, Theme::akzent());
            zeilen_zeichnen(ui, text, r.x + 64.0, r.y + 42.0, r.w - 84.0, usize::MAX, Theme::text(), Theme::akzent());
        }
        B::Anzeige { h, a, hg, ag } => {
            // the scoreboard in the colours of the competition the match belongs to
            let wo = c.own_fixtures().into_iter().rev().find(|x| (x.1.h, x.1.a, x.1.hg, x.1.ag) == (*h, *a, *hg, *ag)).map(|x| x.0);
            let vorher = wo.map_or(crate::ui::seite_stil(), |w| look_an(&wo_look(c, w)));
            rrect(r.x, r.y, r.w - 6.0, r.h, 12.0, if wo.is_some() { Theme::flaeche() } else { Theme::erhoehung() });
            if let (Some(_), Some(f)) = (wo, crate::ui::seite_stil()) { gradient_h(r.x + 12.0, r.y, r.w - 30.0, 4.0, f.verlauf[0], f.verlauf[1]); }
            wappen(*h, r.x + 46.0, r.y + 40.0, 28.0); wappen(*a, r.x + r.w - 52.0, r.y + 40.0, 28.0);
            let s = format!("{hg} : {ag}");
            ui.title(&s, r.x + r.w / 2.0 - ui.measure_title(&s, 44.0) / 2.0, r.y + 56.0, 44.0, Theme::text());
            ui.text_center(&ui.fit(&c.world.clubs[*h].name, 14.0, r.w / 3.0), r.x + 52.0 + r.w * 0.08, r.y + r.h - 6.0, 14.0, Theme::text2());
            ui.text_center(&ui.fit(&c.world.clubs[*a].name, 14.0, r.w / 3.0), r.x + r.w - 58.0 - r.w * 0.08, r.y + r.h - 6.0, 14.0, Theme::text2());
            let _ = crate::ui::seite_setzen(vorher);
        }
        B::Ergebnisse(v) => {
            let w = r.w / 2.0 - 8.0;
            for (k, (h, a, hg, ag)) in v.iter().enumerate() {
                let (x, y) = (r.x + (k % 2) as f32 * (w + 8.0), r.y + (k / 2) as f32 * 36.0);
                // a click opens the match: scorers, line-ups, grades (Fabian 06.12.)
                let feld = Rect::new(x, y, w, 32.0);
                rrect(x, y, w, 32.0, 16.0, if feld.contains(ui.mouse) { Theme::ueberlagerung() } else { Theme::erhoehung() });
                ui.pad.link(feld);
                if ui.clicked && feld.contains(ui.mouse) { KLICK.with(|k| k.set(Some(Ziel::Spiel(*h, *a)))); }
                wappen(*h, x + 16.0, y + 16.0, 11.0); wappen(*a, x + w - 16.0, y + 16.0, 11.0);
                let s = crate::tf!("ui.post.ergebnis_text", c.world.clubs[*h].short, hg, ag, c.world.clubs[*a].short);
                ui.text_center(&ui.fit(&s, 14.0, w - 60.0), x + w / 2.0, y + 21.0, 14.0, if *h == c.own || *a == c.own { Theme::akzent() } else { Theme::text() });
            }
        }
        B::Tabelle(v) => {
            let vorher = look_an(&wo_look(c, Wo::Liga(c.league())));
            for (k, (platz, club, pkt, pfeil)) in v.iter().enumerate() {
                let y = r.y + k as f32 * 26.0;
                let (t1, t2) = ui.zeile(Rect::new(r.x, y, r.w - 6.0, 26.0), k, *club == c.own);
                ui.text(&platz.to_string(), r.x + 6.0, y + 17.0, 14.0, t2);
                wappen(*club, r.x + 40.0, y + 12.0, 9.0);
                ui.text(&ui.fit(&c.world.clubs[*club].name, 14.0, r.w - 150.0), r.x + 56.0, y + 17.0, 14.0, t1);
                ui.text_right(&pkt.to_string(), r.x + r.w - 40.0, y + 17.0, 14.0, t1);
                let (px, py) = (r.x + r.w - 22.0, y + 12.0);
                if *pfeil > 0 { draw_triangle(vec2(px - 5.0, py + 4.0), vec2(px + 5.0, py + 4.0), vec2(px, py - 5.0), Theme::gut()); }
                else if *pfeil < 0 { draw_triangle(vec2(px - 5.0, py - 4.0), vec2(px + 5.0, py - 4.0), vec2(px, py + 5.0), Theme::problem()); }
                else { draw_rectangle(px - 5.0, py - 1.0, 10.0, 2.0, t2); }
            }
            let _ = crate::ui::seite_setzen(vorher);
        }
        B::Spielerband { pid } => {
            let pl = &c.world.players[*pid];
            let club = if pl.team >= 0 { pl.team as usize } else { c.own };
            let farbe = crate::pages::club_color(c, club).0;
            rrect(r.x, r.y, r.w - 8.0, r.h - 6.0, 10.0, farbe);
            let tf = lesbar_auf(crate::ui::on(farbe), farbe);
            let nm = ui.fit(&pl.name, 17.0, r.w * 0.36);
            ui.text_semi(&nm, r.x + 16.0, r.y + 30.0, 17.0, tf);
            name_klick(ui, *pid, &nm, r.x + 16.0, r.y + 30.0, 17.0);
            ui.text_semi(pos_de(&pl.pos), r.x + 16.0, r.y + 53.0, 15.0, lesbar_auf(Theme::teil(&pl.pos), farbe));
            ui.text(&ui.fit(&crate::tf!("ui.wort.jahre_alt", pl.age), 13.0, 120.0), r.x + 58.0, r.y + 54.0, 13.0, tf);
            // the overall, or the scouts' range, on the card's own colour
            let st = c.anzeige_range(*pid);
            let (st_t, st_g) = (crate::scouting::spanne_text(st), if st.0.round() == st.1.round() { 24.0 } else { 20.0 });
            let (st_x, st_b) = (r.x + r.w * 0.5, ui.measure_title(&st_t, st_g));
            ui.title_center(&st_t, st_x, r.y + 35.0 + st_g * 0.375, st_g, lesbar_auf(Theme::wert_spanne(st), farbe));
            crate::pages::gesamt_tipp(ui, c, *pid, Rect::new(st_x - st_b / 2.0, r.y + 24.0, st_b, 22.0));
            for (k, (titel, wert)) in [(crate::inhalt::t("ui.post.stimmung"), pl.morale), (crate::inhalt::t("ui.post.fitness"), pl.fit)].iter().enumerate() {
                let bx = r.x + r.w * 0.58 + k as f32 * (r.w * 0.2);
                let bw = r.w * 0.17;
                ui.text(titel, bx, r.y + 26.0, 12.0, tf);
                rrect(bx, r.y + 34.0, bw, 10.0, 5.0, alpha(hex(0x000000), 0.25));
                rrect(bx, r.y + 34.0, bw * (wert / 100.0).clamp(0.0, 1.0), 10.0, 5.0, if *wert >= 60.0 { Theme::gut() } else if *wert >= 40.0 { Theme::achtung() } else { Theme::problem() });
                ui.text(&format!("{wert:.0}"), bx, r.y + 60.0, 13.0, tf);
            }
        }
        B::Schluessel { pid, hinweis, fehlt, staerke, wert, spinne: bekannt, rolle } => {
            let pl = &c.world.players[*pid];
            rrect(r.x, r.y, r.w, r.h, 10.0, Theme::erhoehung());
            let (l, w) = (r.x + 12.0, r.w - 24.0);
            ui.player_photo(l + 28.0, r.y + 40.0, 28.0, pl.id, &pl.name);
            let nx = l + 66.0;
            let (zeilen, g, _) = ui.zweizeilig(&pl.name, 17.0, r.x + r.w - 10.0 - nx);
            for (i, z) in zeilen.iter().enumerate() {
                let y = r.y + if zeilen.len() == 1 { 36.0 } else { 26.0 + i as f32 * 16.0 };
                ui.text_semi(z, nx, y, g, Theme::text());
                name_klick(ui, *pid, z, nx, y, g);
            }
            if let Some(t) = rolle { crate::pages::rolle_mit_position(ui, *t, &pl.pos, nx, r.y + 60.0, r.x + r.w - 8.0 - nx, false); } else {
                let pos = pos_de(&pl.pos);
                ui.text_semi(pos, nx, r.y + 60.0, 14.0, lesbar(Theme::teil(&pl.pos), Theme::erhoehung(), 4.5));
                ui.text(&crate::tf!("ui.wort.jahre_alt", pl.age), nx + ui.measure_semi(pos, 14.0) + 10.0, r.y + 60.0, 13.0, Theme::text2());
            }
            // out for the match, else what to look out for
            if !hinweis.is_empty() {
                if *fehlt { rrect(l - 4.0, r.y + 74.0, w + 8.0, 36.0, 6.0, Theme::problem()); }
                let z = ui.wrap(hinweis, 13.0, w * 0.93);
                let (z, g) = if z.len() <= 2 { (z, 13.0) } else { let (z, g, _) = ui.zweizeilig(hinweis, 13.0, w); (z, g) };
                for (i, s) in z.iter().enumerate() {
                    ui.text_semi(s, l, r.y + 92.0 + g * 0.35 + (i as f32 - (z.len() - 1) as f32 / 2.0) * g * 1.15, g, if *fehlt { on(Theme::problem()) } else { Theme::text() });
                }
            }
            let feld = |x: f32, y: f32, b: f32, titel: &str, wert: &str, farbe: Color| {
                let (t, g, _) = ui.einzeilig(titel, 12.0, b - 4.0);
                ui.text(&t, x, y, g, Theme::text2());
                ui.title(wert, x, y + 22.0, (20.0 * (b - 6.0) / ui.measure_title(wert, 20.0).max(1.0)).min(20.0), farbe);
            };
            let note = |x: Option<f32>| (x.map_or("–".to_string(), |x| format!("{x:.1}")), x.map_or(Theme::text2(), |x| lesbar(Theme::note(x), Theme::erhoehung(), 4.5)));
            let (schnitt, form) = (note((pl.rn > 0).then(|| pl.avg_rating())), note(form5(pl)));
            for (i, (k, wert, f)) in [("spp.k.spiele", pl.apps.to_string(), Theme::text()), ("spp.k.tore", pl.goals.to_string(), Theme::text()), ("spp.k.vorlagen", pl.assists.to_string(), Theme::text()), ("spp.k.note", schnitt.0, schnitt.1)].into_iter().enumerate() {
                feld(l + i as f32 * w / 4.0, r.y + 130.0, w / 4.0, tx(k), &wert, f);
            }
            let st = c.anzeige_range(*pid);
            feld(l, r.y + 173.0, w * 0.29, crate::inhalt::t("ui.post.staerke"), staerke, Theme::wert_spanne(st));
            crate::pages::gesamt_tipp(ui, c, *pid, Rect::new(l, r.y + 161.0, w * 0.29, 36.0));
            feld(l + w * 0.29, r.y + 173.0, w * 0.21, crate::inhalt::t("live.ueb.form"), &form.0, form.1);
            feld(l + w * 0.5, r.y + 173.0, w * 0.5, crate::inhalt::t("ui.post.marktwert"), wert, Theme::text());
            if r.h < 360.0 { return; } // no room for the spider
            let (mx, my) = (r.x + r.w / 2.0, r.y + 288.0);
            if *bekannt {
                // as large as the names left and right of it allow
                let nb = achsen(pl.pos == crate::id("GK")).iter().map(|a| ui.measure(achsen_name(a.0), 12.0)).fold(0.0, f32::max);
                spinne(ui, pl, mx, my, ((r.w / 2.0 - 14.0 - nb) / 0.87).clamp(26.0, 46.0), true);
            } else if pl.attrs.len() != 25 { ui.paragraph(tx("spp.ohne_werte"), l, my - 30.0, 13.0, w, Theme::text2()); }
            else {
                ui.text_semi(crate::inhalt::t("ui.post.nicht_gescoutet"), l, my - 48.0, 14.0, Theme::text2());
                ui.paragraph(&c.schaetz_hinweis(*pid).unwrap_or_default(), l, my - 26.0, 13.0, w, Theme::text2());
            }
        }
        B::Aufstellung { club, name, elf, gold, saetze, stil, form, fehlen } => {
            let feld = Rect::new(r.x, r.y, r.w * 0.6, r.h);
            rrect(feld.x, feld.y, feld.w, feld.h, 10.0, hex(0x1e5a35));
            for i in 0..3 { draw_rectangle(feld.x, feld.y + (i as f32 * 2.0 + 0.5) * feld.h / 6.0, feld.w, feld.h / 6.0, hex(0x226440)); }
            let lc = alpha(WHITE, 0.3);
            draw_rectangle_lines(feld.x + 6.0, feld.y + 6.0, feld.w - 12.0, feld.h - 12.0, 1.5, lc);
            draw_line(feld.x + 6.0, feld.y + feld.h / 2.0, feld.x + feld.w - 6.0, feld.y + feld.h / 2.0, 1.5, lc);
            draw_circle_lines(feld.x + feld.w / 2.0, feld.y + feld.h / 2.0, 42.0, 1.5, lc);
            ui.text_semi(&ui.fit(crate::inhalt::t("ui.post.elf"), 13.0, feld.w * 0.36), feld.x + 14.0, feld.y + 24.0, 13.0, WHITE);
            ui.title_right(name, feld.x + feld.w - 14.0, feld.y + 26.0, 18.0, WHITE);
            let hemden = [trikot_farben(c, *club, false), trikot_farben(c, *club, true)];
            // the board's spread; from the front back, nobody stands on the name of the one before him
            let mut orte: Vec<(&String, usize, f32, f32)> = elf.iter().map(|(slot, p, (lx, ly))| (slot, *p, (feld.x + stufen(&TAFEL_X, *lx) * feld.w).clamp(feld.x + 42.0, feld.x + feld.w - 42.0), feld.y + 26.0 + (1.0 - stufen(&TAFEL_Y, *ly)) * (feld.h - 82.0))).collect();
            orte.sort_by(|a, b| a.3.total_cmp(&b.3));
            for i in 1..orte.len() { for j in 0..i { if (orte[i].2 - orte[j].2).abs() < 66.0 { orte[i].3 = orte[i].3.max(orte[j].3 + ((feld.h - 82.0) / 4.0).min(72.0)); } } }
            for (slot, p, x, y) in orte {
                let p = &p;
                let pl = &c.world.players[*p];
                let hemd = Rect::new(x - 18.0, y - 18.0, 36.0, 38.0);
                crate::ui::trikot_buehne(ui, hemd, &hemden[(slot == crate::id("GK")) as usize], pl.no, "");
                let kurz = crate::spielername::in_elf(pl, elf.iter().map(|x| &c.world.players[x.1]));
                let n = crate::spielername::passend(ui, &kurz, pl, 13.0, 84.0);
                let nw = ui.measure_semi(&n, 13.0);
                rrect(x - nw / 2.0 - 5.0, y + 20.0, nw + 10.0, 17.0, 5.0, alpha(hex(0x0b0f17), 0.7));
                ui.text_semi(&n, x - nw / 2.0, y + 33.0, 13.0, if gold.contains(p) { hex(0xffd35a) } else { WHITE });
                let wert = c.platz_zeigen(*p, slot).0;
                ui.text_center(&format!("{} {}", pos_de(slot), crate::scouting::spanne_text(wert)), x, y + 49.0, 12.0, alpha(WHITE, 0.92)); // roh
                let ganz = Rect::new(x - 32.0, y - 18.0, 64.0, 70.0);
                ui.pad.link(ganz);
                if ganz.contains(ui.mouse) {
                    UNTER.with(|u| *u.borrow_mut() = Some(Unter { p: *p, slot: slot.clone(), anker: ganz, gegen: None, bank: false, duo: None }));
                    if ui.clicked { KLICK.with(|k| k.set(Some(Ziel::Spieler(*p)))); }
                }
            }
            // beside the pitch: how they play
            let (x, w) = (feld.x + feld.w + 16.0, r.w - feld.w - 20.0);
            let unten = r.y + r.h - if fehlen.is_empty() { 0.0 } else { 62.0 };
            let hoch = 19.0 * stil.len() as f32 + if form.is_empty() { 0.0 } else { 32.0 };
            let zeilen: Vec<String> = saetze.iter().flat_map(|s| ui.wrap(s, 14.0, w)).collect();
            let passen = (((unten - hoch - r.y - 10.0) / 18.0) as usize).max(2);
            let mut y = r.y + 14.0;
            for (i, z) in zeilen.iter().take(passen).enumerate() {
                if i + 1 == passen && zeilen.len() > passen { ui.text(&ui.fit(&format!("{z} {}", zeilen[i + 1]), 14.0, w), x, y, 14.0, Theme::text()); } // roh
                else { ui.text(z, x, y, 14.0, Theme::text()); }
                y += 18.0;
            }
            if zeilen.len() > passen && ui.info(Rect::new(x, r.y, w, y - r.y)) { *ui.tooltip.borrow_mut() = Some(saetze.join(crate::id("\n"))); }
            y += 6.0;
            for (k, wert) in stil {
                let (n, g, _) = ui.einzeilig(k, 13.0, w * 0.48);
                ui.text(&n, x, y, g, Theme::text2());
                let (n, g, _) = ui.einzeilig(wert, 13.0, w * 0.5);
                ui.text_semi(&n, x + w * 0.5, y, g, Theme::text());
                y += 19.0;
            }
            if !form.is_empty() {
                ui.text(crate::inhalt::t("live.ueb.form"), x, y + 10.0, 13.0, Theme::text2());
                form_squares(ui, x + w * 0.5, y - 6.0, form);
                y += 32.0;
            }
            if !fehlen.is_empty() { ui.text_passend(&crate::tf!("ui.post.fehlen", fehlen), x, y + 10.0, 14.0, w, 3, lesbar(Theme::problem(), Theme::flaeche(), 4.5)); }
        }
        B::Letzte { club, spiele } => {
            for (k, &sp) in spiele.iter().enumerate() {
                let f = c.fixture(sp);
                let z = Rect::new(r.x, r.y + k as f32 * 32.0, r.w - 6.0, 28.0);
                // a click opens the match: scorers, line-ups, grades
                rrect(z.x, z.y, z.w, z.h, 6.0, if z.contains(ui.mouse) { Theme::ueberlagerung() } else { Theme::erhoehung() });
                ui.pad.link(z);
                if ui.clicked && z.contains(ui.mouse) { KLICK.with(|k| k.set(Some(Ziel::Spiel(f.h, f.a)))); }
                let heim = f.h == *club;
                let (g, e) = if heim { (f.hg, f.ag) } else { (f.ag, f.hg) };
                let (gegner, gc) = gegner_in(c, &f, *club);
                crate::pages::wo_streifen(c, sp.0, z.x + 4.0, z.y + 4.0, 20.0);
                form_squares(ui, z.x + 16.0, z.y + 3.0, &[match g.cmp(&e) { std::cmp::Ordering::Greater => 'S', std::cmp::Ordering::Equal => 'U', _ => 'N' }]);
                ui.title(&format!("{g}:{e}"), z.x + 50.0, z.y + 21.0, 18.0, Theme::text()); // roh
                ui.text(crate::inhalt::t(if heim { "ui.saison.heim" } else { "ui.saison.auswaerts" }), z.x + 92.0, z.y + 19.0, 13.0, Theme::text2());
                wappen(gegner, z.x + 166.0, z.y + 14.0, 10.0);
                ui.text(&ui.fit(&gc.name, 14.0, z.w * 0.6 - 186.0), z.x + 184.0, z.y + 19.0, 14.0, if gegner == c.own { Theme::akzent() } else { Theme::text() });
                let wo = ui.fit(&c.comp_name(sp), 13.0, z.w * 0.4 - 12.0);
                ui.text_right(&wo, z.x + z.w - 10.0, z.y + 19.0, 13.0, Theme::text2());
            }
        }
        B::Kommend { tag, zeit, gegner, heim, neutral, wo, wettbewerb, stand, dran } => {
            let k = Rect::new(r.x, r.y, r.w - 6.0, r.h);
            // a click anywhere on the row opens the opponent
            rrect(k.x, k.y, k.w, k.h, 8.0, if k.contains(ui.mouse) { Theme::ueberlagerung() } else if *dran { alpha(Theme::akzent(), 0.16) } else { Theme::erhoehung() });
            if *dran { rrect_line(k.x, k.y, k.w, k.h, 8.0, Theme::akzent()); }
            crate::pages::wo_streifen(c, *wo, k.x + 6.0, k.y + 8.0, k.h - 16.0);
            ui.pad.link(k);
            if ui.clicked && k.contains(ui.mouse) { KLICK.with(|x| x.set(Some(Ziel::Verein(*gegner)))); }
            let mut y = k.y;
            if *dran { ui.text_semi(crate::inhalt::t("zentrale.spiel_naechstes"), k.x + 22.0, y + 20.0, 13.0, crate::ui::lesbar(Theme::akzent(), Theme::flaeche(), 4.5)); y += 24.0; }
            // the day over the kick-off; the day alone in the middle while the time is not known
            let datum = date::long(c.world.season, *tag);
            if *zeit > 0 { ui.text_semi(&datum, k.x + 22.0, y + 22.0, 15.0, Theme::text()); ui.text(&crate::ligaregeln::zeit_text(*zeit), k.x + 22.0, y + 42.0, 14.0, Theme::text2()); }
            else { ui.text_semi(&datum, k.x + 22.0, y + 32.0, 15.0, Theme::text()); }
            let gr = if *dran { 19.0 } else { 17.0 };
            crate::pages::seite_wappen(ui, k.x + 182.0, k.y + k.h / 2.0, gr, c.world.club(*gegner), Theme::flaeche());
            let (ort, voll) = if *neutral { (crate::inhalt::t("ui.spielplan.neutral"), false) } else if *heim { (crate::inhalt::t("zentrale.k.heim"), true) } else { (crate::inhalt::t("zentrale.k.auswaerts"), false) };
            // home filled, away and neutral as an outline; a played match shows its score beside it
            let pw = 92.0;
            let px = k.x + k.w - pw - 12.0;
            let py = k.y + k.h / 2.0 - 13.0;
            if voll { rrect(px, py, pw, 26.0, 13.0, Theme::akzent()); } else { rrect_line(px, py, pw, 26.0, 13.0, Theme::text2()); }
            let (o, og, _) = ui.einzeilig(ort, 14.0, pw - 14.0);
            ui.text_center(&o, px + pw / 2.0, py + 18.0, og, if voll { on(Theme::akzent()) } else { Theme::text() });
            let mut ende = px - 12.0;
            if let Some((h, a)) = stand { let s = format!("{h} : {a}"); ui.text_right(&s, ende, k.y + k.h / 2.0 + 6.0, 17.0, Theme::text()); ende -= ui.measure(&s, 17.0) + 12.0; }
            let (tx, tw) = (k.x + 212.0, ende - k.x - 212.0);
            ui.text_passend(&c.world.club(*gegner).name, tx, y + 22.0, if *dran { 18.0 } else { 16.0 }, tw, 1, Theme::text());
            ui.text_passend(wettbewerb, tx, y + 42.0, 13.0, tw, 1, Theme::text2());
        }
        B::Transfer { pid, nach, wert } => {
            let pl = &c.world.players[*pid];
            rrect(r.x, r.y, r.w - 8.0, r.h - 4.0, 10.0, Theme::erhoehung());
            ui.player_photo(r.x + 28.0, r.y + 30.0, 20.0, pl.id, &pl.name);
            let nm = ui.fit(&pl.name, 14.0, r.w - 100.0);
            ui.text_semi(&nm, r.x + 54.0, r.y + 24.0, 14.0, Theme::text());
            name_klick(ui, *pid, &nm, r.x + 54.0, r.y + 24.0, 14.0);
            ui.text(&ui.fit(&crate::tf!("ui.post.nach_wert", c.world.clubs[*nach].short, money(*wert)), 13.0, r.w - 100.0), r.x + 54.0, r.y + 44.0, 13.0, Theme::text2());
            wappen(*nach, r.x + r.w - 30.0, r.y + 30.0, 13.0);
        }
        B::Urteil { stufe, satz, sicher } => {
            let farbe = [hex(0x1E9E5A), Theme::gut(), hex(0x8BC34A), Theme::achtung(), Theme::akzent(), Theme::problem()][(*stufe).min(5)];
            rrect(r.x, r.y, r.w - 6.0, r.h, 10.0, alpha(farbe, 0.16));
            draw_rectangle(r.x, r.y + 8.0, 6.0, r.h - 16.0, farbe);
            if *stufe == 0 { draw_poly(r.x + 28.0, r.y + 30.0, 5, 11.0, -90.0, Theme::gold()); }
            ui.title(crate::inhalt::t(&format!("ui.sb.urteil.{stufe}")), r.x + if *stufe == 0 { 46.0 } else { 18.0 }, r.y + 36.0, 26.0, farbe);
            ui.text_passend(satz, r.x + 18.0, r.y + 58.0, 15.0, r.w - 40.0, 1, Theme::text());
            ui.text(sicher, r.x + 18.0, r.y + 78.0, 13.0, Theme::text2());
        }
        B::Rang(v) => {
            let kopf = crate::inhalt::t("ui.post.staerke");
            ui.text(kopf, r.x + r.w * 0.62 + 17.0 - ui.measure(kopf, 12.0), r.y + 14.0, 12.0, Theme::text2());
            for (k, (q, s, kandidat, hinweis)) in v.iter().enumerate() {
                let pl = &c.world.players[*q];
                let y = r.y + 22.0 + k as f32 * 36.0;
                if *kandidat { rrect(r.x, y, r.w - 6.0, 32.0, 6.0, alpha(Theme::akzent(), 0.16)); }
                ui.title(&format!("{}", k + 1), r.x + 10.0, y + 24.0, 20.0, Theme::text2());
                ui.player_photo(r.x + 50.0, y + 16.0, 13.0, pl.id, &pl.name);
                let nm = ui.fit(&pl.name, 15.0, r.w * 0.4);
                ui.text_semi(&nm, r.x + 70.0, y + 21.0, 15.0, if *kandidat { Theme::akzent() } else { Theme::text() });
                name_klick(ui, *q, &nm, r.x + 70.0, y + 21.0, 15.0);
                ui.text(&crate::tf!("ui.wort.alter_kurz", pl.age), r.x + r.w * 0.5, y + 21.0, 14.0, Theme::text2());
                crate::pages::staerke_zelle(ui, *s, r.x + r.w * 0.62, y + 15.0, 34.0, || c.gesamt_hinweis(*q));
                ui.text(&ui.fit(hinweis, 13.0, r.w * 0.3), r.x + r.w * 0.68, y + 21.0, 13.0, if *kandidat { Theme::akzent() } else { Theme::achtung() });
            }
        }
        B::Elf(elf) => {
            // the pitch, then the four lines from the keeper up; each with photo, grade, name and crest
            rrect(r.x, r.y, r.w, r.h, 10.0, hex(0x2E7D32));
            for k in 0..6 { if k % 2 == 0 { draw_rectangle(r.x, r.y + k as f32 * r.h / 6.0, r.w, r.h / 6.0, alpha(hex(0xffffff), 0.05)); } }
            let lc = alpha(hex(0xffffff), 0.55);
            draw_rectangle_lines(r.x + 6.0, r.y + 6.0, r.w - 12.0, r.h - 12.0, 1.5, lc);
            draw_line(r.x + 6.0, r.y + r.h / 2.0, r.x + r.w - 6.0, r.y + r.h / 2.0, 1.5, lc);
            draw_circle_lines(r.x + r.w / 2.0, r.y + r.h / 2.0, 40.0, 1.5, lc);
            draw_rectangle_lines(r.x + r.w * 0.3, r.y + r.h - 50.0, r.w * 0.4, 44.0, 1.5, lc);
            let reihen: [(usize, usize, f32); 4] = [(0, 1, 0.86), (1, 4, 0.63), (5, 3, 0.39), (8, 3, 0.15)];
            for (ab, n, fy) in reihen {
                for j in 0..n {
                    let Some(&(p, note, verein)) = elf.get(ab + j) else { continue };
                    let pl = &c.world.players[p];
                    let (cx, cy) = (r.x + r.w * (j as f32 + 1.0) / (n as f32 + 1.0), r.y + r.h * fy);
                    ui.player_photo(cx, cy - 10.0, 17.0, pl.id, &pl.name);
                    if note > 0.0 { ui.note_pill(cx + 30.0, cy - 18.0, note); }
                    let kurz = crate::spielername::in_elf(pl, elf.iter().map(|x| &c.world.players[x.0]));
                    let nach = crate::spielername::passend(ui, &kurz, pl, 14.0, r.w / (n as f32 + 1.0) - 16.0);
                    let nw = ui.measure_semi(&nach, 14.0);
                    rrect(cx - nw / 2.0 - 6.0, cy + 9.0, nw + 12.0, 20.0, 6.0, alpha(hex(0x0b0f17), if verein == Some(c.own) { 0.9 } else { 0.65 }));
                    ui.text_semi(&nach, cx - nw / 2.0, cy + 24.0, 14.0, if verein == Some(c.own) { Theme::gold() } else { hex(0xffffff) });
                    if let Some(k) = verein.filter(|&k| k < c.world.clubs.len()) { let (c1, _) = club_color(c, k); ui.club_crest(cx - 22.0, cy - 24.0, 8.0, c.world.clubs[k].id, c1, &c.world.clubs[k].short); }
                }
            }
        }
        B::Kacheln(v) => {
            let kw = (r.w - 16.0) / 3.0;
            for (k, (p, gross, farbe, unter)) in v.iter().enumerate() {
                let (x, y) = (r.x + (k % 3) as f32 * (kw + 8.0), r.y + (k / 3) as f32 * 124.0);
                rrect(x, y, kw, 116.0, 12.0, Theme::erhoehung());
                draw_rectangle(x, y + 10.0, 4.0, 96.0, *farbe);
                let pl = &c.world.players[*p];
                ui.player_photo(x + 40.0, y + 44.0, 28.0, pl.id, &pl.name);
                let g = (34.0 * (kw - 90.0) / ui.measure_title(gross, 34.0).max(1.0)).min(34.0);
                ui.title(gross, x + kw - 14.0 - ui.measure_title(gross, g), y + 52.0, g, *farbe);
                let nm = ui.fit(&pl.name, 15.0, kw - 20.0);
                ui.text_semi(&nm, x + 14.0, y + 92.0, 15.0, Theme::text());
                name_klick(ui, *p, &nm, x + 14.0, y + 92.0, 15.0);
                ui.text(&ui.fit(unter, 13.0, kw - 20.0), x + 14.0, y + 109.0, 13.0, Theme::text2());
            }
        }
        B::Pillen(v) => {
            let sw = r.w / 4.0;
            for (k, (p, note)) in v.iter().enumerate() {
                let (x, y) = (r.x + (k % 4) as f32 * sw, r.y + (k / 4) as f32 * 30.0);
                let pl = &c.world.players[*p];
                ui.text(&crate::spielername::passend(ui, pl.kurz(), pl, 13.0, sw - 52.0), x, y + 19.0, 13.0, Theme::text());
                let col = if *note >= 7.5 { Theme::gut() } else if *note >= 6.5 { Theme::akzent() } else if *note >= 5.5 { Theme::achtung() } else { Theme::problem() };
                rrect(x + sw - 46.0, y + 4.0, 38.0, 22.0, 11.0, col); ui.text_center(&format!("{note:.1}"), x + sw - 27.0, y + 20.0, 13.0, hex(0xffffff));
            }
        }
        B::Zeitung { name, schlagzeile, text } => {
            rrect(r.x, r.y, r.w - 6.0, r.h, 6.0, hex(0xF4EFE3));
            ui.text_semi(&ui.fit(&crate::inhalt::anzeige(name).to_uppercase(), 13.0, r.w - 30.0), r.x + 14.0, r.y + 20.0, 13.0, hex(0x6b5d43));
            draw_rectangle(r.x + 14.0, r.y + 26.0, r.w - 34.0, 1.5, hex(0x6b5d43));
            ui.title(&ui.fit(schlagzeile, 24.0, r.w - 30.0), r.x + 14.0, r.y + 56.0, 24.0, hex(0x1b1b1b));
            // the links in a dark blue: the theme's accent is too pale on the paper
            zeilen_zeichnen(ui, text, r.x + 14.0, r.y + 80.0, r.w - 40.0, ZEITUNG_ZEILEN, hex(0x333333), hex(0x1a4f8f));
        }
        B::Siegel { titel } => {
            let (cx, cy) = (r.x + 56.0, r.y + 52.0);
            let puls = 1.0 + 0.05 * (get_time() as f32 * 3.0).sin();
            draw_triangle(vec2(cx - 22.0, cy + 30.0), vec2(cx - 6.0, cy + 30.0), vec2(cx - 28.0, cy + 54.0), Theme::problem());
            draw_triangle(vec2(cx + 22.0, cy + 30.0), vec2(cx + 6.0, cy + 30.0), vec2(cx + 28.0, cy + 54.0), Theme::problem());
            draw_circle(cx, cy, 40.0 * puls, Theme::gold()); draw_circle_lines(cx, cy, 33.0 * puls, 2.0, hex(0xffffff));
            art_symbol(Art::Meilenstein, cx, cy, 22.0, hex(0xffffff));
            ui.title(&ui.fit(titel, 20.0, r.w - 130.0), r.x + 112.0, r.y + 60.0, 20.0, Theme::text());
        }
        B::Phasen(v) => {
            let w = (r.w - 16.0) / v.len().max(1) as f32;
            for (k, (s, jetzt)) in v.iter().enumerate() {
                let x = r.x + k as f32 * (w + 8.0);
                rrect(x, r.y + 4.0, w, 30.0, 15.0, if *jetzt { Theme::akzent() } else { Theme::erhoehung() });
                ui.text_center(&ui.fit(s, 13.0, w - 10.0), x + w / 2.0, r.y + 24.0, 13.0, if *jetzt { hex(0xffffff) } else { Theme::text2() });
            }
        }
        B::Titel(s) => ui.title(&ui.fit(s, 20.0, r.w - 6.0), r.x, r.y + 22.0, 20.0, Theme::text()),
        B::Text(s) => zeilen_zeichnen(ui, s, r.x, r.y + 16.0, r.w, TEXT_ZEILEN, Theme::text(), Theme::akzent()),
        B::Reihe(v) => {
            let w = r.w / v.len().max(1) as f32;
            for (k, x) in v.iter().enumerate() { b_eins(ui, c, Rect::new(r.x + k as f32 * w, r.y, w - 10.0, r.h), x); }
        }
    }
}

/// The answers of a message: (label, option, yes, tone 0 friendly / 1 factual / 2 hard from the option's id).
pub fn antworten(c: &Career, m: &Msg) -> Vec<(String, u8, bool, u8)> {
    let ton = |k: &str| -> u8 {
        let k = k.to_lowercase();
        if [crate::id("lob"), crate::id("warm"), crate::id("ruhig"), crate::id("verstaend"), crate::id("einsaetze"), crate::id("geduld"), crate::id("annehm"), crate::id("foerder"), crate::id("vertrau")].iter().any(|x| k.contains(x)) { 0 }
        else if [crate::id("hart"), crate::id("kritik"), crate::id("druck"), crate::id("straf"), crate::id("verkauf"), crate::id("suchen"), crate::id("ablehn"), crate::id("abmahn")].iter().any(|x| k.contains(x)) { 2 } else { 1 }
    };
    // the offers of a day are answered one by one (angebote_zeichnen)
    if m.done || m.karte == crate::angebote::KARTE { return vec![]; }
    match &m.action {
        Action::Wahl { optionen, .. } => optionen.iter().take(6).enumerate().map(|(k, o)| (o.1.clone(), k as u8, true, ton(&o.0))).collect(),
        Action::Complaint { .. } => [crate::inhalt::t("ui.pages.1_du_bekommst_deine_einsaetze"), crate::inhalt::t("ui.pages.2_zeig_es_im_training"), crate::inhalt::t("ui.pages.3_dann_suchen_wir_dir")]
            .iter().enumerate().map(|(k, s)| (s.to_string(), k as u8, true, [0u8, 1, 2][k])).collect(),
        Action::TransferOffer { .. } => vec![(crate::inhalt::t("kue.menu.verkauf").into(), 0, true, 2), (crate::inhalt::t("gs.ui.nahelegen").into(), 1, true, 1), (crate::inhalt::t("gs.ui.zum_bleiben").into(), 2, true, 0), (crate::inhalt::t("ui.post.ablehnen").into(), 0, false, 0)],
        Action::JobOffer { .. } => vec![(crate::inhalt::t("aktion.angebot_annehmen").into(), 0, true, 1), (crate::inhalt::t("lb.aktion.gespraech").into(), 1, true, 1), (crate::inhalt::t("ui.post.ablehnen").into(), 0, false, 0)]
            .into_iter().chain([(crate::inhalt::t("ui.bleiben.saison").into(), 1, false, 0), (crate::inhalt::t("ui.bleiben.naechste").into(), 2, false, 0)].into_iter().filter(|_| !c.fired)).collect(),
        Action::Graduate { .. } => vec![(crate::inhalt::t("ui.pages.zu_den_profis").into(), 0, true, 0), (crate::inhalt::t("ui.pages.verein_verlassen").into(), 0, false, 2)],
        Action::Expiring { .. } => vec![(crate::inhalt::t("gs.anfrage.opt.verhandeln").into(), 0, true, 0), (crate::inhalt::t("gs.anfrage.opt.bedingung").into(), 1, true, 1), (crate::inhalt::t("gs.anfrage.opt.spaeter").into(), 2, true, 1), (crate::inhalt::t("ui.pages.gehen_lassen").into(), 0, false, 2)],
        _ => vec![],
    }
}
/// What an answer did: played out on a copy of the career and compared (morale of the players concerned, relationship,
/// board, fans, media, team spirit, cash, a new promise). (target id, change); "kasse" carries the amount.
pub fn folgen(c: &Career, i: usize, option: u8, ja: bool) -> Vec<(String, f32)> {
    let mut k = c.clone();
    // a theme about the whole team moves the squad's morale
    let wer = if amt_spricht(&c.inbox[i]) { c.squad() } else { beteiligte(c, &c.inbox[i]) };
    // morale counts the talk effects still to come (ps.gespr), the relationship counts at once
    let schnitt = |x: &Career, f: &dyn Fn(&Player) -> f32| if wer.is_empty() { 0.0 } else { wer.iter().map(|&p| f(&x.world.players[p])).sum::<f32>() / wer.len() as f32 };
    let moral = |p: &Player| p.morale + p.ps.gespr.iter().map(|g| g.1).sum::<f32>();
    let bez = |p: &Player| p.ps.bez;
    let vorher = (schnitt(c, &moral), c.mensch.vorstand, c.fans, c.media, c.mensch.teamgeist, c.club().balance, schnitt(c, &bez), c.mensch.versprechen.len());
    k.answer(i, ja, option);
    let nachher = (schnitt(&k, &moral), k.mensch.vorstand, k.fans, k.media, k.mensch.teamgeist, k.club().balance, schnitt(&k, &bez), k.mensch.versprechen.len());
    let mut v = vec![];
    if nachher.7 > vorher.7 { v.push((crate::id("versprechen").to_string(), 1.0)); }
    for (ziel, d) in [(crate::id("moral"), nachher.0 - vorher.0), (crate::id("beziehung"), nachher.6 - vorher.6), (crate::id("vorstand"), nachher.1 - vorher.1), (crate::id("fans"), nachher.2 - vorher.2), (crate::id("medien"), nachher.3 - vorher.3), (crate::id("teamgeist"), nachher.4 - vorher.4)] {
        if d.abs() >= 0.5 { v.push((ziel.to_string(), d)); }
    }
    let geld = nachher.5 - vorher.5;
    if geld.abs() >= 1000.0 { v.push((crate::id("kasse").to_string(), geld as f32)); }
    v
}
/// What the answer brought, told after the click (Fabian 29.11.: the card shows only the tone, the effect comes after):
/// one sentence for each of the two biggest changes, from shuffle bags so it reads differently each time, then the
/// changes in short ("Morale +, Board −").
pub fn ergebnis_text(c: &mut Career, i: usize, f: &[(String, f32)]) -> String {
    let m = &c.inbox[i];
    let team = amt_spricht(m);
    let wer = if team { vec![] } else { beteiligte(c, m) };
    let von = crate::pool::absender_echt(c, &m.from).map(|x| x.0).unwrap_or_else(|| crate::inhalt::anzeige(&m.from).to_string());
    let name = match wer.as_slice() { [p] => c.world.players[*p].name.clone(), _ => von.clone() };
    let salz = format!("{}|{}", m.title, c.abs());
    // nothing changed: whoever wrote takes note, not the player he wrote about
    if f.is_empty() { let wer = if matches!(m.action, Action::Wahl { .. }) { von } else { name }; return crate::tf!(&c.vkey("ui.post.ergebnis.keine", &salz), wer); }
    let mut gross: Vec<&(String, f32)> = f.iter().collect();
    // a promise first, then by size (cash counted in millions so it does not drown the rest)
    gross.sort_by(|a, b| { let w = |x: &(String, f32)| if x.0 == "versprechen" { 99.0 } else if x.0 == "kasse" { (x.1 / 1e6).abs() } else { x.1.abs() }; w(b).partial_cmp(&w(a)).unwrap() }); // roh
    let saetze: Vec<String> = gross.iter().take(2).map(|(z, d)| { let z = if team && z == "moral" { crate::id("teamgeist") } else { z.as_str() }; let basis = format!("ui.post.ergebnis.{z}.{}", if *d > 0.0 { crate::id("auf") } else { crate::id("ab") }); crate::tf!(&c.vkey(&basis, &salz), name.clone()) }).collect();
    let kurz: Vec<String> = f.iter().map(|(z, d)| match z.as_str() {
        "versprechen" => crate::inhalt::t("ui.post.folge.versprechen").to_string(),
        "kasse" => crate::tf!("ui.post.folge.kasse", format!("{}{}", if *d > 0.0 { "+" } else { "−" }, money(d.abs() as f64))),
        _ => crate::tf!("ui.post.folge.eine", crate::inhalt::t(&format!("ui.post.folge.{z}")), if *d > 0.0 { "+" } else { "−" }),
    }).collect();
    crate::tf!("ui.post.ergebnis.satz", saetze.join(" "), kurz.join(", "))
}

/// The answer to message `i`, with what it brings written under it.
fn beantworten(v: &mut View, c: &mut Career, i: usize, opt: u8, ja: bool) {
    let f = folgen(c, i, opt, ja);
    let e = ergebnis_text(c, i, &f);
    let nein = match c.inbox[i].action { Action::TransferOffer { pid, club, .. } if ja && opt == 0 => c.verkauf_zu_spaet(pid).or_else(|| c.verkauf_verweigert(pid, club)), _ => None };
    let id = c.inbox[i].id;
    c.answer(i, ja, opt);
    // by its number: the answer may have put new messages on top
    if let Some(m) = c.inbox.iter_mut().find(|m| m.id == id) { m.body = format!("{}\n\n{e}", m.body); }
    v.post_folgen = None;
    match nein { Some(n) => v.toast(&n, false), None => v.toast(crate::inhalt::t("vg.ausgang.kurz.abgeschlossen"), true) }
}
/// The offers of a day (angebote.rs): a row each with its date, deadline, what stands in its way and its own answers.
/// Returns where the rows end, None after an answer.
fn angebote_zeichnen(ui: &mut Ui, v: &mut View, c: &mut Career, r: Rect, i: usize, angebote: &[crate::angebote::Angebot]) -> Option<f32> {
    let w = r.w - 18.0;
    let offen = angebote.iter().any(|a| a.antwort.is_none());
    let r = if offen {
        if ui.button(Rect::new(r.x + w - 220.0, r.y, 220.0, 28.0), crate::inhalt::t("pk.delegieren"), false) { c.angebote_delegieren(i); v.toast(crate::inhalt::t("ui.vorgang.vom_co_trainer_beantwortet"), true); return None; }
        Rect::new(r.x, r.y + 36.0, r.w, r.h - 36.0)
    } else { r };
    let kb = (w * 0.16).clamp(80.0, 130.0);
    let tw = w - 76.0 - 2.0 * kb - 24.0;
    let zeilen: Vec<Vec<(String, Color)>> = angebote.iter().map(|a| {
        let termin = if a.frist.is_empty() { a.termin.clone() } else { format!("{} · {}", a.termin, a.frist) }; // roh
        let texte = [(&termin, Theme::text()), (&a.info, Theme::text2())].into_iter().chain(a.konflikte.iter().map(|k| (k, Theme::problem()))).chain(a.antwort.iter().map(|x| (x, Theme::gut())));
        texte.filter(|x| !x.0.is_empty()).flat_map(|(s, f)| ui.wrap(s, 14.0, tw).into_iter().map(move |z| (z, f))).collect()
    }).collect();
    let hs: Vec<f32> = zeilen.iter().map(|z| (z.len() as f32 * 18.0 + 46.0).max(64.0).min(r.h - 8.0) + 8.0).collect();
    // as in b_bereich: how far it can scroll, then the rows that fit whole
    let (mut rest, mut ab) = (0.0, hs.len());
    while ab > 0 && rest + hs[ab - 1] <= r.h { rest += hs[ab - 1]; ab -= 1; }
    let start = scroll_schritt(ui, v, r, hs.len(), hs.len() - ab, 1.0);
    let mut y = r.y;
    for ((a, z), h) in angebote.iter().zip(&zeilen).zip(&hs).skip(start) {
        if y + h - 8.0 > r.y + r.h { break; }
        let k = Rect::new(r.x, y, w, h - 8.0);
        y += h;
        rrect(k.x, k.y, k.w, k.h, 8.0, Theme::flaeche());
        if let Some(g) = a.club { let (c1, _) = club_color(c, g); ui.club_crest(k.x + 36.0, k.y + 34.0, 22.0, c.world.clubs[g].id, c1, &c.world.clubs[g].short); }
        else { draw_poly(k.x + 36.0, k.y + 34.0, 40, 22.0, 0.0, Art::Meilenstein.farbe()); art_symbol(Art::Meilenstein, k.x + 36.0, k.y + 34.0, 14.0, WHITE); }
        ui.text_semi(&ui.fit(&a.name, 18.0, tw), k.x + 76.0, k.y + 26.0, 18.0, Theme::text());
        for (n, (s, f)) in z.iter().enumerate() { ui.text(s, k.x + 76.0, k.y + 47.0 + n as f32 * 18.0, 14.0, *f); }
        let Some(m) = c.inbox.iter().position(|m| m.id == a.id).filter(|_| a.antwort.is_none()) else { continue };
        for (n, (txt, opt, ja, _)) in antworten(c, &c.inbox[m]).into_iter().enumerate() {
            if ui.button(Rect::new(k.x + k.w - (2 - n.min(1)) as f32 * (kb + 8.0), k.y + 14.0, kb, 36.0), &txt, false) { beantworten(v, c, m, opt, ja); return None; }
        }
    }
    Some(if ab > 0 { r.y + r.h } else { y - 8.0 })
}
/// The whole message: band, urgency, blocks, answers as cards, context on the right.
fn meldung_zeichnen(ui: &mut Ui, v: &mut View, c: &mut Career, rd: Rect, i: usize) {
    let m = c.brief(i).into_owned();
    let art = art_von(&m);
    let angebote = c.angebote(i);
    // the stage in the club's colour: the player concerned with his shirt, else who writes or the club it is about; the
    // subject large, sender, kind and time stamp below
    let wer = beteiligte(c, &m);
    let band = Rect::new(rd.x, rd.y, rd.w, (rd.h * 0.24).clamp(150.0, 206.0));
    let e = band.h / 206.0;
    let boden = crate::ui::buehne(band, Theme::verein());
    ui.rahmen(band);
    // a sender that is an office (board, press, agents, fans) shows its person: name, face and role
    let person = crate::pool::absender_echt(c, &m.from);
    let gesicht = person.as_ref().map(|x| x.0.clone()).unwrap_or_else(|| m.from.clone());
    let my = band.y + band.h / 2.0;
    let absender = |ui: &mut Ui, x: f32, y: f32, r: f32| match msg_spieler(c, &m).filter(|&p| art == Art::Gespraech && spricht_selbst(c, &m, p)) {
        Some(p) => ui.player_photo(x, y, r, c.world.players[p].id, &m.from),
        None => ui.personal_kopf(x, y, r, &c.club().name, &gesicht, crate::ui::Rolle::aus_name(&gesicht)),
    };
    let bx = band.x + 24.0;
    let kasten = Rect::new(bx, band.y + 10.0 * e, 190.0 * e, boden - band.y - 10.0 * e);
    let mut tx = if let Some(p) = bild_spieler(c, &m) {
        gesicht_mit_trikot(ui, c, p, kasten, false) + 22.0
    } else if ui.trainer_im_text(&m.title).is_some_and(|id| ui.trainer_foto(crate::ui::FotoArt::Frei(kasten), id)) {
        bx + 190.0 * e + 22.0
    } else {
        let r = 56.0 * e;
        draw_poly(bx + r, my, 72, r + 4.0, 0.0, alpha(WHITE, 0.92));
        if let Some(k) = bild_verein(c, &m) { ui.club_crest(bx + r, my, r * 0.74, c.world.clubs[k].id, club_color(c, k).0, &c.world.clubs[k].short); }
        else { absender(ui, bx + r, my, r); }
        bx + r * 2.0 + 26.0
    };
    // urgency at the right: Must, Should or Info; the days left as a number in a ring that runs out over a week
    let (fw, fc) = match m.pflicht { 2 => (crate::inhalt::t("ui.post.muss"), Theme::problem()), 1 => (crate::inhalt::t("ui.post.soll"), Theme::achtung()), _ => (crate::inhalt::t("ui.post.info"), hex(0x5d6676)) };
    let tage = (m.frist > 0 && !m.done && m.pflicht > 0).then(|| (m.frist as i64 - c.abs() as i64).max(0));
    let (kx, kr) = (band.x + band.w - 96.0, 54.0 * e);
    let fahne = match tage { Some(0) => crate::tf!("profil.kurz_text", fw, crate::inhalt::t("ui.post.frist_heute")), Some(d) => crate::tf!("profil.kurz_text", fw, crate::tf!("ui.post.frist_noch", d)), None => fw.to_string() };
    let fb = (ui.measure_semi(&fahne, 14.0) + 22.0).min(180.0);
    let fy = if let Some(d) = tage {
        crate::ui::ring(kx, my - 14.0 * e, kr, 8.0, 1.0, alpha(WHITE, 0.25));
        if d > 0 { crate::ui::ring(kx, my - 14.0 * e, kr, 8.0, (d as f32 / 7.0).min(1.0), WHITE); }
        ui.title_center(&d.to_string(), kx, my + 5.0 * e, 54.0 * e, WHITE);
        my + kr + 6.0
    } else { my - 13.0 };
    let fr = Rect::new((kx - fb / 2.0).min(band.x + band.w - fb - 12.0), fy, fb, 26.0);
    rrect(fr.x, fr.y, fr.w, fr.h, 13.0, fc);
    ui.text_semi(&ui.fit(&fahne, 14.0, fr.w - 16.0), fr.x + 11.0, fr.y + 18.0, 14.0, on(fc));
    let platz = band.x + band.w - 200.0 - tx;
    // the subject on one line when it stays large enough, else on two
    let g1 = 40.0 * e * (platz / ui.measure_kursiv(&m.title, 40.0 * e).max(1.0)).min(1.0);
    let (g, zeilen) = if g1 >= 28.0 * e { (g1, vec![m.title.clone()]) } else {
        let g = 30.0 * e;
        let mut z = vec![String::new()];
        for w in m.title.split_whitespace() { let n = format!("{} {w}", z[z.len() - 1]).trim().to_string(); if ui.measure_kursiv(&n, g) > platz && !z[z.len() - 1].is_empty() { z.push(w.into()); } else { *z.last_mut().unwrap() = n; } }
        // shortcut: at most three lines, the rest of a longer subject is cut; its text says it all
        z.truncate(3);
        (g, z)
    };
    let hoch = zeilen.len() as f32 * g * 1.05;
    let mut y = my - (hoch + 48.0) / 2.0 + g * 0.8;
    for z in &zeilen { ui.kursiv(z, tx, y, g, WHITE); y += g * 1.05; }
    y += 34.0 - g * 0.8;
    // the kind with its symbol, the sender's face, name and role
    draw_poly(tx + 13.0, y - 2.0, 40, 14.0, 0.0, WHITE);
    draw_poly(tx + 13.0, y - 2.0, 40, 12.5, 0.0, art.farbe());
    art_symbol(art, tx + 13.0, y - 2.0, 8.0, WHITE);
    absender(ui, tx + 48.0, y - 2.0, 14.0);
    tx += 70.0;
    let kopf = person.as_ref().map(|x| x.0.clone()).unwrap_or_else(|| crate::inhalt::anzeige(&m.from).to_string());
    ui.text_semi(&ui.fit(&kopf, 16.0, platz - 70.0), tx, y - 5.0, 16.0, WHITE);
    let unter = crate::tf!("profil.kurz_text", art.name(), date::long(m.season, m.day));
    let unter = match &person { Some((_, rolle)) if !rolle.is_empty() => crate::tf!("profil.kurz_text", rolle, unter), _ => unter };
    let unter = match m.herkunft_text() { Some(h) => crate::tf!("profil.kurz_text", h, unter), None => unter };
    ui.text(&ui.fit(&unter, 14.0, platz - 70.0), tx, y + 13.0, 14.0, alpha(WHITE, 0.88));
    let mut y = band.y + band.h + 22.0;
    let kontext_w = 200.0;
    let haupt = Rect::new(rd.x + 24.0, y, rd.w - kontext_w - 60.0, rd.h - (y - rd.y) - 14.0);
    y += 6.0;
    // answers as cards at the bottom, their consequences played out once per message
    let antw = antworten(c, &m);
    // long answers (content pool) get three lines: the cards grow from 70 to 88 units
    let kw0 = (haupt.w - 16.0) / 3.0;
    let lang = antw.iter().any(|a| ui.wrap(&a.0, 14.0, kw0 - 40.0).len() > 2);
    let (kh, zeilen) = if lang { (88.0, 3) } else { (70.0, 2) };
    let karten_h = if antw.is_empty() { 0.0 } else { 26.0 + ((antw.len() as f32) / 3.0).ceil() * (kh + 8.0) };
    let ziel = ziel_seite(&m, art);
    let zum_gespraech = art == Art::Angebot && m.spieler.len() == 1 && c.negs.iter().any(|n| n.pid == m.spieler[0]);
    let hat_knopf = matches!(m.action, Action::Report { .. }) || (matches!(m.action, Action::TransferOffer { .. }) && !m.done) || zum_gespraech
        || m.karte == "kit_sponsor" || m.karte == "rueckblick" || art == Art::Gegner || ziel.is_some();
    let knopf_h = if hat_knopf { 50.0 } else { 0.0 };
    let bloecke = if angebote.is_empty() { bausteine(c, &m) } else { vec![] };
    let (mut wer, mut vs) = (wer, vereine_von(c, &m));
    vs.extend(angebote.iter().filter_map(|a| a.club));
    b_bezug(&bloecke, &mut wer, &mut vs);
    if vs.is_empty() { vs.push(c.own); }
    for l in [&mut wer, &mut vs] { let mut seen = std::collections::HashSet::new(); l.retain(|x| seen.insert(*x)); }
    // names in the text become links: the players and clubs of the message, the players and any club the text names
    let mut links: Vec<(String, Option<Ziel>)> = vec![];
    for &p in &wer {
        let n = &c.world.players[p].name;
        // two of the message's players with one name: no link
        if let Some(x) = links.iter_mut().find(|x| &x.0 == n) { x.1 = None; } else { links.push((n.clone(), Some(Ziel::Spieler(p)))); }
    }
    let text: String = bloecke.iter().filter_map(|b| match b { B::Text(text) | B::Zitat { text, .. } | B::Zeitung { text, .. } => Some(text.as_str()), _ => None }).collect::<Vec<_>>().join(crate::id("\n"));
    let namen = namen_von(c, &text);
    for &p in &namen.0 {
        let n = &c.world.players[p].name;
        if !links.iter().any(|x| &x.0 == n) { links.push((n.clone(), Some(Ziel::Spieler(p)))); wer.push(p); }
    }
    for n in &namen.1 { if !links.iter().any(|x| &x.0 == n) { links.push((n.clone(), None)); } }
    for k in 0..c.world.clubs.len() { let n = &c.world.clubs[k].name; if n.len() > 3 && text.contains(n.as_str()) && !links.iter().any(|x| &x.0 == n) { links.push((n.clone(), Some(Ziel::Verein(k)))); if !vs.contains(&k) { vs.push(k); } } }
    links.sort_by_key(|x| std::cmp::Reverse(x.0.len()));
    LINKS.with(|l| *l.borrow_mut() = links);
    KLICK.with(|k| k.set(None));
    UNTER.with(|u| u.borrow_mut().take());
    let feld = Rect::new(haupt.x, y, haupt.w, haupt.y + haupt.h - y - karten_h - knopf_h - 8.0);
    let ende = if angebote.is_empty() { b_bereich(ui, v, c, feld, &bloecke) } else {
        let Some(e) = angebote_zeichnen(ui, v, c, feld, i, &angebote) else { return };
        e
    };
    LINKS.with(|l| l.borrow_mut().clear());
    match KLICK.with(|k| k.take()) {
        Some(Ziel::Spieler(p)) => { v.modal = Modal::Player(p); ui.clicked = false; }
        Some(Ziel::Verein(k)) => { v.verein_oeffnen(c, k, 0); ui.clicked = false; return; }
        Some(Ziel::Spiel(h, a)) => {
            let (k, wahl) = spiel_ziel(c, h, a);
            v.spiel_wahl = wahl;
            v.modal = Modal::Spielplan(k); ui.clicked = false;
        }
        None => {}
    }
    // answers and buttons follow the text; only a text that scrolls pushes them to the bottom
    let ky = (ende + 16.0).min(haupt.y + haupt.h - karten_h - knopf_h);
    if m.done { ui.text(crate::inhalt::t("md.ui.ok.erledigt"), haupt.x, (ky + karten_h + knopf_h + 18.0).min(haupt.y + haupt.h - 6.0), 16.0, Theme::gut()); }
    if !antw.is_empty() {
        ui.title(crate::inhalt::t("ui.post.deine_antwort"), haupt.x, ky + 16.0, 20.0, Theme::text());
        let kw = (haupt.w - 16.0) / 3.0;
        let mut geklickt = None;
        for (k, (txt, opt, ja, ton)) in antw.iter().enumerate() {
            let r = Rect::new(haupt.x + (k % 3) as f32 * (kw + 8.0), ky + 26.0 + (k / 3) as f32 * (kh + 8.0), kw, kh);
            rrect(r.x, r.y, r.w, r.h, 8.0, if ui.hover(r) { Theme::ueberlagerung() } else { Theme::flaeche() });
            if ui.hover(r) { rrect_line(r.x, r.y, r.w, r.h, 8.0, Theme::akzent()); }
            let tc = [Theme::gut(), Theme::akzent(), Theme::problem()][*ton as usize % 3];
            match ton { 0 => draw_circle(r.x + 16.0, r.y + 18.0, 7.0, tc), 2 => draw_triangle(vec2(r.x + 9.0, r.y + 25.0), vec2(r.x + 23.0, r.y + 25.0), vec2(r.x + 16.0, r.y + 11.0), tc), _ => draw_rectangle(r.x + 10.0, r.y + 12.0, 12.0, 12.0, tc) }
            // long answers of the content pool: smaller, two lines, the rest with „…“; the whole answer on hovering the card
            let zl = ui.wrap(txt, 14.0, r.w - 40.0);
            for (z, l) in zl.iter().take(zeilen).enumerate() {
                let l = if z + 1 == zeilen && zl.len() > zeilen { ui.fit(&format!("{l} {}", zl[z + 1]), 14.0, r.w - 40.0) } else { l.clone() };
                ui.text_semi(&l, r.x + 32.0, r.y + 22.0 + z as f32 * 17.0, 14.0, Theme::text());
            }
            if zl.len() > zeilen && ui.info(r) { *ui.tooltip.borrow_mut() = Some(txt.clone()); }
            // only the tone of the answer; what it brings shows after the click (Fabian 29.11.)
            ui.text(crate::inhalt::t(&format!("ui.post.ton.{}", ton % 3)), r.x + 10.0, r.y + r.h - 10.0, 13.0, Theme::text2());
            if ui.hit(r) || (v.modal == Modal::None && !v.market_focus && is_key_pressed([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6][k])) { geklickt = Some((*opt, *ja)); }
        }
        if let Some((opt, ja)) = geklickt {
            // letting a youngster go asks first, like every release
            let geht = match &c.inbox[i].action {
                Action::Graduate { pid } if !ja => Some(*pid),
                Action::Wahl { art, bezug, optionen } if art == crate::id("abschluss") && optionen.get(opt as usize).is_some_and(|o| o.0 == crate::id("frei")) => bezug.first().copied(),
                _ => None,
            };
            if let Some(p) = geht { v.modal = Modal::Entlassen(p); return; }
            beantworten(v, c, i, opt, ja);
            return;
        }
        // delegate: the assistant answers it (Fabian 23.11.)
        if !m.done && ui.button(Rect::new(haupt.x + haupt.w - 220.0, ky - 6.0, 220.0, 28.0), crate::inhalt::t("pk.delegieren"), false) { c.delegieren(i); v.post_folgen = None; v.toast(crate::inhalt::t("ui.vorgang.vom_co_trainer_beantwortet"), true); return; }
        let n = c.offene_gespraeche();
        if n > 1 && !m.done && matches!(&m.action, Action::Wahl { art, .. } if art.starts_with("gespraech")) && ui.button(Rect::new(haupt.x + haupt.w - 480.0, ky - 6.0, 250.0, 28.0), &crate::tf!("pk.delegieren_alle", n), false) { c.alle_gespraeche_delegieren(); v.post_folgen = None; v.toast(crate::inhalt::t("ui.vorgang.vom_co_trainer_beantwortet"), true); return; }
    }
    // the buttons of a message on the right, right under the text and the answers: where the reading stops
    let by = ky + karten_h + 6.0;
    let rechts = haupt.x + haupt.w;
    match m.action {
        Action::Report { pid } => {
            let pid = if ist_merkliste(&m) { wer.first().copied().unwrap_or(pid) } else { pid };
            let fremd = c.world.players[pid].team != c.own as i32;
            let gw = (haupt.w - 330.0).min(184.0);
            let x = rechts - 318.0 - if fremd { gw + 8.0 } else { 0.0 };
            if ui.button(Rect::new(x, by, 160.0, 38.0), crate::inhalt::t("kue.menu.profil"), false) { v.modal = Modal::Player(pid); }
            let gemerkt = c.merkliste.contains(&pid);
            if ui.button(Rect::new(x + 168.0, by, 150.0, 38.0), crate::inhalt::t("ui.post.beobachten"), gemerkt) && !gemerkt { c.merkliste.push(pid); v.toast(crate::inhalt::t("ui.post.auf_merkliste"), true); }
            let knopf = Rect::new(x + 326.0, by, gw, 38.0);
            if fremd && !crate::pages::knopf_vergeben(ui, c, pid, knopf) && ui.button_gold(knopf, crate::inhalt::t("ui.post.angebot")) { crate::pages::anfrage_oeffnen(v, c, pid, false); }
        }
        Action::TransferOffer { pid, club, fee } if !m.done => {
            if ui.button(Rect::new(rechts - 220.0, by, 220.0, 38.0), crate::inhalt::t("aktion.vertragsgespraech"), false) { c.inbox[i].done = true; let k = c.verkauf_verhandeln(pid, club, fee); v.modal = Modal::Neg(k); }
            if ui.button(Rect::new(rechts - 448.0, by, 220.0, 38.0), crate::inhalt::t("tf.gt.knopf"), false) {
                // when he can't or won't go there, the message stays open: here he can still be talked round
                if let Some(g) = c.tausch_sperre(pid, club) { v.toast(&g, false); } else { c.inbox[i].done = true; let k = c.verkauf_verhandeln(pid, club, fee); v.modal = Modal::Tausch(k); }
            }
        }
        // a move in our talks (Fabian 24.11.): straight to the negotiation
        _ if zum_gespraech => {
            if ui.button_gold(Rect::new(rechts - 220.0, by, 220.0, 38.0), crate::inhalt::t("ui.post.zum_gespraech")) { if let Some(k) = c.negs.iter().rposition(|n| n.pid == m.spieler[0]) { v.modal = Modal::Neg(k); } }
        }
        // a new name on the shirt: straight to the Kit Studio
        _ if m.karte == "kit_sponsor" => {
            if ui.button(Rect::new(rechts - 240.0, by, 240.0, 38.0), crate::inhalt::t("ui.sponsor.kit.knopf"), false) { v.go(Page::Kits); }
        }
        _ if m.karte == "rueckblick" => {
            if ui.button_gold(Rect::new(rechts - 240.0, by, 240.0, 38.0), crate::inhalt::t("ui.rb.oeffnen")) { v.go(Page::Saisonrueckblick); }
        }
        _ if art == Art::Gegner => {
            if ui.button(Rect::new(rechts - 240.0, by, 240.0, 38.0), crate::inhalt::t("ui.post.zur_vorbereitung"), false) { v.go(Page::Vorbereitung); }
        }
        _ => if let Some((seite, knopf)) = ziel {
            if ui.button(Rect::new(rechts - 240.0, by, 240.0, 38.0), crate::inhalt::t(knopf), false) { v.go(seite); }
        }
    }
    // context on the right: the players concerned with photo and strength, the crests of the clubs
    let kx = rd.x + rd.w - kontext_w - 16.0;
    let kr = Rect::new(kx, band.y + band.h + 14.0, kontext_w, rd.h - band.h - 28.0);
    draw_rectangle(kr.x - 6.0, kr.y, 1.0, kr.h, Theme::linie());
    ui.text_semi(crate::inhalt::t("ui.post.beteiligt"), kr.x + 12.0, kr.y + 22.0, 13.0, Theme::gedaempft());
    let mut ky2 = kr.y + 40.0;
    for &p in wer.iter().take(5) {
        let pl = &c.world.players[p];
        let r = Rect::new(kr.x + 6.0, ky2, kr.w - 12.0, 40.0);
        if ui.hover(r) { rrect(r.x, r.y, r.w, r.h, 6.0, Theme::erhoehung()); }
        ui.player_photo(r.x + 20.0, r.y + 20.0, 15.0, pl.id, &pl.name);
        ui.text(&ui.fit(&pl.name, 14.0, r.w - 98.0), r.x + 42.0, r.y + 25.0, 14.0, Theme::text());
        crate::pages::staerke_schmal(ui, c, p, r.x + r.w - 20.0, r.y + 20.0, 30.0);
        if ui.hit(r) { v.modal = Modal::Player(p); }
        ky2 += 44.0;
    }
    if wer.is_empty() { ui.text(crate::inhalt::t("ui.post.niemand"), kr.x + 12.0, ky2 + 8.0, 13.0, Theme::text2()); ky2 += 24.0; }
    // the clubs with crest and name, a click opens the club
    for &club in vs.iter().take(4) {
        let r = Rect::new(kr.x + 6.0, ky2, kr.w - 12.0, 40.0);
        if ui.hover(r) { rrect(r.x, r.y, r.w, r.h, 6.0, Theme::erhoehung()); }
        let (c1, _) = club_color(c, club);
        ui.club_crest(r.x + 20.0, r.y + 20.0, 15.0, c.world.club(club).id, c1, &c.world.club(club).short);
        ui.text(&ui.fit(&c.world.club(club).name, 14.0, r.w - 50.0), r.x + 42.0, r.y + 25.0, 14.0, Theme::text());
        if ui.hit(r) { v.verein_oeffnen(c, club, 0); return; }
        ky2 += 44.0;
    }
    // the player under the mouse on a line-up, over everything else
    if let Some(u) = UNTER.with(|u| u.borrow_mut().take()).filter(|_| v.modal == Modal::None && ui.details_offen()) { spieler_popup(ui, c, &u, None, &[], &[]); }
}

/// One row of the inbox list: kind colour and symbol, photo or crest, subject (bold with a dot when unread), a preview
/// line and the deadline.
fn meldung_zeile(ui: &mut Ui, c: &Career, r: Rect, m: &Msg, sel: bool) {
    let art = art_von(m);
    if sel || ui.hover(r) { rrect(r.x, r.y, r.w, r.h, 6.0, if sel { alpha(Theme::akzent(), 0.14) } else { Theme::erhoehung() }); }
    draw_rectangle(r.x + 8.0, r.y + r.h + 1.0, r.w - 16.0, 1.0, Theme::linie());
    let bild_x = r.x + 34.0;
    if let Some(p) = bild_spieler(c, m) { ui.player_photo(bild_x, r.y + r.h / 2.0, 22.0, c.world.players[p].id, &c.world.players[p].name); }
    else if ui.trainer_im_text(&m.title).is_some_and(|id| ui.trainer_foto(crate::ui::FotoArt::Kreis(bild_x, r.y + r.h / 2.0, 22.0), id)) {}
    else if let Some(k) = bild_verein(c, m) { let (c1, _) = club_color(c, k); ui.club_crest(bild_x, r.y + r.h / 2.0, 20.0, c.world.clubs[k].id, c1, &c.world.clubs[k].short); }
    else { let wer = sprecher(c, &m.from); ui.personal_kopf(bild_x, r.y + r.h / 2.0, 20.0, &c.club().name, &wer, crate::ui::Rolle::aus_name(&wer)); }
    // the kind as a small sign at the picture
    draw_poly(bild_x - 17.0, r.y + r.h / 2.0 + 14.0, 40, 11.0, 0.0, art.farbe());
    art_symbol(art, bild_x - 17.0, r.y + r.h / 2.0 + 14.0, 6.5, WHITE);
    let tx = r.x + 70.0;
    let frist = if m.frist > 0 && !m.done && m.pflicht > 0 { let d = m.frist as i64 - c.abs() as i64; Some(if d <= 0 { crate::inhalt::t("ui.post.frist_heute").to_string() } else { crate::tf!("ui.post.frist_kurz", d) }) } else { None };
    let rechts = frist.as_ref().map_or(0.0, |f| ui.measure(f, 13.0) + 14.0);
    if !m.read { draw_circle(r.x + r.w - 10.0 - rechts, r.y + 19.0, 4.5, art.farbe()); }
    let t = ui.fit(&m.title, 17.0, r.w - (tx - r.x) - 22.0 - rechts);
    if m.read { ui.text(&t, tx, r.y + 25.0, 17.0, Theme::text2()); } else { ui.text_semi(&t, tx, r.y + 25.0, 17.0, Theme::text()); }
    let vorschau = m.body.lines().next().unwrap_or("").to_string();
    ui.text(&ui.fit(&vorschau, 14.0, r.w - (tx - r.x) - 12.0), tx, r.y + 46.0, 14.0, Theme::gedaempft());
    if let Some(f) = frist { ui.text_right(&f, r.x + r.w - 8.0, r.y + 25.0, 13.0, if m.pflicht == 2 { Theme::problem() } else { Theme::achtung() }); }
}

impl Career {
    /// Marks the newest message with its kind and the players it is about.
    /// The newest message gets a picture card: tiles of players with a number each (development, awards).
    pub fn meldung_karte(&mut self, art: Art, karte: &str, spieler: Vec<(usize, f32)>) {
        if let Some(m) = self.inbox.first_mut() { m.art = art.id().into(); m.karte = karte.into(); m.spieler = spieler.iter().map(|x| x.0).collect(); m.werte = spieler.iter().map(|x| x.1).collect(); }
    }
    pub fn meldung_art(&mut self, art: Art, spieler: Vec<usize>) {
        if art == Art::Verletzung { for &p in &spieler { if self.world.players[p].team == self.own as i32 { self.feier_ausfall(p, false); } } }
        if let Some(m) = self.inbox.first_mut() { m.art = art.id().into(); m.spieler = spieler; }
    }
    /// Once a week: the morale of the own players for the morale curve, and the week in the world as a message.
    pub fn post_woche(&mut self) {
        for p in self.squad() {
            let (id, mo) = (self.world.players[p].id, self.world.players[p].morale);
            let v = self.moral_verlauf.entry(id).or_default();
            v.push(mo);
            if v.len() > 12 { v.remove(0); }
        }
        let l = self.league();
        let (bis, von) = (self.world.day, self.world.day.saturating_sub(7));
        let n = self.world.leagues[l].fixtures.iter().filter(|f| f.day > von && f.day <= bis && f.hg >= 0).count();
        if n == 0 { return; }
        let rang = self.world.rank_of(self.own);
        let vk = self.vkey("ui.post.woche_text", "");
        self.msg(0, crate::inhalt::t("ui.post.redaktion"), crate::inhalt::t("ui.post.woche_titel"), &crate::tf!(&vk, n, rang), Action::None);
        self.meldung_art(Art::Woche, vec![]);
    }
    /// One example message of every kind, from the real game state (previews and the test).
    pub fn beispiel_meldungen(&mut self) {
        let sq = self.squad();
        let own = self.own;
        let fremd: Vec<usize> = (0..self.world.players.len()).filter(|&p| self.world.players[p].team >= 0 && self.world.players[p].team != own as i32 && self.world.players[p].youth == 0).collect();
        let star = *fremd.iter().max_by(|a, b| self.world.players[**a].ovr.partial_cmp(&self.world.players[**b].ovr).unwrap()).unwrap();
        let k = self.world.players[star].team as usize;
        let t = |s: &str| crate::inhalt::t(&format!("ui.post.beispiel.{s}"));
        let co = self.co_name.clone();
        self.msg(0, &co, t("allgemein_titel"), t("allgemein_text"), Action::None); self.meldung_art(Art::Allgemein, vec![]);
        self.msg(0, crate::inhalt::t("ui.post.redaktion"), t("meilenstein_titel"), t("meilenstein_text"), Action::None); self.meldung_art(Art::Meilenstein, vec![]);
        let y = self.world.clubs[own].squad.iter().copied().find(|&p| self.world.players[p].youth > 0).unwrap_or(sq[sq.len() - 2]);
        let yn = self.world.players[y].name.clone();
        self.msg(1, crate::inhalt::t("meldung.absender.jugendleiter"), &crate::tf!("ui.post.beispiel.talent_titel", yn), t("talent_text"), Action::Graduate { pid: y });
        self.msg(4, crate::inhalt::t("ui.post.zeitung"), t("presse_titel"), t("presse_text"), Action::None); self.meldung_art(Art::Presse, vec![]);
        let v = sq[sq.len() / 2];
        self.world.players[v].inj = 24;
        self.world.players[v].inj_name = crate::world::injury_names(24)[0].to_string();
        let vn = self.world.players[v].name.clone();
        self.msg(1, crate::inhalt::t("med.vg.absender"), &crate::tf!("ui.game.verletzung", vn), t("verletzung_text"), Action::None); self.meldung_art(Art::Verletzung, vec![v]);
        self.msg(5, crate::inhalt::t("ui.anzeige.Präsidium"), t("vorstand_titel"), t("vorstand_text"), Action::None); self.meldung_art(Art::Vorstand, vec![]);
        let g = sq[sq.len() - 1];
        let gn = self.world.players[g].name.clone();
        self.msg(1, &gn, &crate::tf!("ui.post.beispiel.gespraech_titel", gn), t("gespraech_text"), Action::Complaint { pid: g });
        let a = sq[1];
        let (kn, an) = (self.world.clubs[k].name.clone(), self.world.players[a].name.clone());
        let fee = self.world.players[a].value * 1.1;
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.post.beispiel.angebot_titel", kn, an), t("angebot_text"), Action::TransferOffer { pid: a, club: k, fee });
        // a played match for the match report
        let gegner = self.world.leagues[self.league()].teams.iter().copied().find(|&x| x != own).unwrap();
        let res = self.world.play(own, gegner, 0, None, None);
        let (hg, ag) = (res.hg, res.ag);
        self.last_result = Some(res);
        let (os, gs) = (self.world.clubs[own].short.clone(), self.world.clubs[gegner].short.clone());
        self.msg(0, crate::inhalt::t("bericht.titel"), &crate::tf!("ui.post.beispiel.spiel_titel", os, hg, ag, gs), t("spiel_text"), Action::None); self.meldung_art(Art::Spiel, vec![]);
        self.msg(0, crate::inhalt::t("ui.post.redaktion"), crate::inhalt::t("ui.post.woche_titel"), t("woche_text"), Action::None); self.meldung_art(Art::Woche, vec![]);
        self.gegnerbericht_senden();
        let sn = self.world.players[star].name.clone();
        self.msg(6, crate::inhalt::t("ui.post.scout_name"), &crate::tf!("ui.post.beispiel.scout_titel", sn), t("scout_text"), Action::Report { pid: star });
        let heute = self.abs();
        for m in self.inbox.iter_mut().take(12) { if !matches!(m.action, Action::None) { m.pflicht = m.pflicht.max(1); m.frist = heute + 3; } }
    }
    /// The messages that need a situation (previews): a free agent's report, the shortlist's week, the assistant's ideas for
    /// a long injury and a talk with its answer.
    pub fn beispiel_gespraeche(&mut self) {
        let gegner = self.world.leagues[self.league()].teams.iter().copied().find(|&x| x != self.own).unwrap();
        let v: Vec<usize> = self.world.clubs[gegner].squad.iter().copied().take(3).collect();
        self.release(v[0]);
        self.world.players[v[0]].name = crate::id("Max Muster").into();
        for &p in &v { self.world.players[p].know = 0.3; }
        for &p in &v[1..] { self.world.players[p].contract_end = self.world.season; }
        self.bericht_von(0, v[0], "", crate::auftraege::EIGENER_TIPP);
        self.merkliste = v;
        self.merkliste_woche();
        let sq = self.squad();
        let v = self.xi[9];
        self.results = vec!["S".into(); 5]; // roh
        for &q in &sq { self.world.players[q].ps.an = q == v; }
        self.world.players[v].inj = 62;
        self.mensch.co_sperre.clear();
        self.cotrainer_woche();
        let bank: Vec<usize> = sq.into_iter().filter(|p| !self.xi.contains(p)).collect();
        let p = bank[0];
        self.anliegen(p, crate::id("form"), true);
        self.answer(0, true, 0);
        self.anliegen(bank[1], crate::id("zukunft"), true);
    }
}

#[cfg(test)]
mod post_t {
    use super::*;
    /// Every kind has an example, and every layout shows a picture and a number or a graphic; answers are cards with
    /// a visible consequence.
    #[test]
    fn jede_art_hat_bild_und_zahl() {
        let w = crate::world::testwelt(5);
        let own = w.clubs.iter().position(|c| c.name.contains("Bayern")).unwrap_or(0);
        let mut c = Career::new(w, own, "Test");
        c.inbox.clear();
        c.beispiel_meldungen();
        for a in ARTEN {
            let m = c.inbox.iter().find(|m| art_von(m) == a).unwrap_or_else(|| panic!("kein Beispiel für {a:?}"));
            let bs = bausteine(&c, m);
            assert!(hat_bild(&bs), "{a:?} ohne Bild");
            assert!(hat_zahl(&bs), "{a:?} ohne Zahl oder Grafik");
        }
        let i = c.inbox.iter().position(|m| matches!(m.action, Action::Complaint { .. })).unwrap();
        let antw = antworten(&c, &c.inbox[i]);
        assert!((3..=6).contains(&antw.len()));
        assert!(antw.iter().any(|a| !folgen(&c, i, a.1, a.2).is_empty()), "mindestens eine Antwort hat eine sichtbare Folge");
    }
    /// Kai 27.12.: an own goal in the match message looked like a goal of the other side.
    #[test]
    fn eigentor_ist_markiert() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        c.inbox.clear();
        c.beispiel_meldungen();
        let m = c.inbox.iter().find(|m| art_von(m) == Art::Spiel).unwrap().clone();
        let mut r = c.last_result.clone().unwrap_or_default();
        if let Some(f) = c.world.leagues[c.league()].fixtures.iter().find(|f| f.day == m.day && f.hg >= 0 && (f.h == c.own || f.a == c.own)) { (r.h, r.a) = (f.h, f.a); }
        let p = c.squad();
        let e = |min: u8, kind: u8, pid: usize| crate::world::MatchEvent { min, side: 0, kind, pid, pid2: None };
        r.events = vec![e(10, 0, p[0]), e(20, 1, p[1])];
        c.last_result = Some(r);
        let text: String = bausteine(&c, &m).iter().filter_map(|b| if let B::Text(t) = b { Some(t.clone()) } else { None }).collect();
        let (n, og) = (|i: usize| c.world.players[p[i]].name.clone(), crate::inhalt::t("ui.pages.et"));
        assert!(text.contains(&format!("{}{og}", n(1))) && !text.contains(&format!("{}{og}", n(0))), "{text}");
    }
    /// The talent day showed each youngster's exact potential as a change ("+60"): now the range of the text, without a
    /// sign, also in a message from an older save. A real change keeps its sign.
    #[test]
    fn talenttag_zeigt_die_spanne() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let neu = c.talenttag();
        let titel = crate::inhalt::t("ui.jugend.talenttag.titel");
        let m = c.inbox.iter().find(|m| m.title == titel).unwrap().clone();
        let kacheln = |c: &Career, m: &Msg| bausteine(c, m).into_iter().find_map(|b| if let B::Kacheln(k) = b { Some(k) } else { None }).unwrap();
        let alt = Msg { karte: "entwicklung".into(), werte: m.spieler.iter().map(|&p| c.world.players[p].pot).collect(), ..m.clone() };
        for (m, k) in [(&m, kacheln(&c, &m)), (&alt, kacheln(&c, &alt))] {
            assert_eq!(k.len(), neu.len().min(6));
            for (p, zahl, _, unter) in k {
                let (a, b) = c.anzeige_pot_range(p);
                assert_eq!(zahl, crate::scouting::spanne_text((a, b)));
                assert!(m.body.contains(&format!("({a:.0}–{b:.0})")) && unter.starts_with(crate::inhalt::t("ui.post.potenzial")), "{zahl} {unter}");
            }
        }
        // the message keeps the range it was sent with
        let vorher: Vec<String> = kacheln(&c, &m).into_iter().map(|k| k.1).collect();
        for &p in &neu { c.world.players[p].pot += 5.0; }
        assert_eq!(kacheln(&c, &m).into_iter().map(|k| k.1).collect::<Vec<_>>(), vorher);
        let sq = c.squad();
        c.msg(1, "a", "b", "c", Action::None);
        c.meldung_karte(Art::Talent, crate::id("entwicklung"), vec![(sq[0], 3.0), (sq[1], -2.0)]);
        assert_eq!(kacheln(&c, &c.inbox[0]).into_iter().map(|k| k.1).collect::<Vec<_>>(), ["+3", "−2"]);
    }
    /// The simple loan report showed the rating as a change ("+63").
    #[test]
    fn leihbericht_zeigt_die_veraenderung() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.set_feature("leihen", false);
        let p = c.squad()[20];
        c.world.an_partner(p, 0, 2, false);
        let ovr = c.world.players[p].ovr;
        c.world.players[p].leihe.as_mut().unwrap().start = ovr - 2.0;
        c.leih_bericht();
        let m = c.inbox.iter().find(|m| m.title == crate::inhalt::t("ui.leihe.bericht_titel")).unwrap();
        assert!(m.werte.len() == 1 && m.werte[0] > 0.0 && m.werte[0] < 10.0, "{:?}", m.werte);
    }
    /// The weekly development showed the shirt of its first player: several players get the club's crest, one his picture,
    /// also when the message comes from a save, and all of them stay under Involved (the links).
    #[test]
    fn mehrere_spieler_zeigen_das_wappen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let sq = c.squad();
        let mut woche = |v: &[usize], text: &str| {
            c.msg(1, crate::inhalt::t("en3.absender"), crate::inhalt::t("ui.ent.woche.titel"), text, Action::None);
            c.meldung_karte(Art::Talent, crate::id("entwicklung"), v.iter().map(|&p| (p, 1.0)).collect());
            serde_json::from_str::<Msg>(&serde_json::to_string(&c.inbox[0]).unwrap()).unwrap()
        };
        let (viele, einer) = (woche(&sq[..3], "x"), woche(&sq[..1], "y"));
        assert_eq!((bild_spieler(&c, &viele), bild_verein(&c, &viele)), (None, Some(c.own)));
        assert_eq!(beteiligte(&c, &viele), sq[..3].to_vec());
        assert_eq!(bild_spieler(&c, &einer), Some(sq[0]));
        // the opponent report names his key players: his crest
        c.gegnerbericht_senden();
        let m = c.inbox.iter().find(|m| art_von(m) == Art::Gegner).expect("a report").clone();
        assert_eq!((bild_spieler(&c, &m), bild_verein(&c, &m)), (None, m.vereine.first().copied()));
        // players of several clubs (team of the week): our own
        let fremd = c.world.clubs[m.vereine[0]].squad[0];
        let elf = Msg { spieler: vec![fremd, sq[0]], vereine: vec![], karte: String::new(), ..m };
        assert_eq!((bild_spieler(&c, &elf), bild_verein(&c, &elf)), (None, Some(c.own)));
    }
    /// The heading of a list item: up to the first ": ", never a quote, a time or a second sentence.
    #[test]
    fn fett_bis_zum_doppelpunkt() {
        let kopf = |s: &str| s[..fett_bis(s)].to_string();
        for (s, k) in [("Rumour: Ajax want him", "Rumour:"), ("Autour du championnat : Lens gagne", "Autour du championnat :"), ("3 days ago the coach said: \"Go on\".", "3 days ago the coach said:"),
            ("1. FC Köln: Sieg im Derby", "1. FC Köln:"), ("St. Pauli: Aus im Pokal", "St. Pauli:"), ("Position 6 for Dunaszekcső SE", ""), ("Kick-off at 18:30 tomorrow", ""),
            ("“Well: we try”, the coach said", ""), ("3 days ago it was still \"Go on\". Since then: 1 win", ""), ("Vor 3 Tagen „Los“. Seitdem: 1 Sieg", ""), ("He leaves Ajax. New club: Lens", "")] { assert_eq!(kopf(s), k, "{s}"); }
    }
    /// A list has one item a line with a hanging indent, an older message in one line too; names stay whole.
    #[test]
    fn liste_mit_einzug() {
        let mess = |t: &str, _: bool| t.chars().count() as f32;
        let neu = umbrechen("• Rumour: Ajax want Pál Kerkez\n• Position 6 for Lens", 24.0, &["Pál Kerkez".into()], &mess);
        let z = |punkt, fett: &str, rest: &str| Zeile { punkt, ein: 2.0, fett: fett.into(), rest: rest.into() };
        assert_eq!(neu, vec![z(true, "Rumour:", "Ajax want"), z(false, "", "Pál Kerkez"), z(true, "", "Position 6 for Lens")]);
        assert_eq!(umbrechen("• Rumour: Ajax want Pál Kerkez • Position 6 for Lens", 24.0, &["Pál Kerkez".into()], &mess), neu);
        // plain text: as before, no heading
        assert_eq!(umbrechen("One thing: rest", 40.0, &[], &mess), vec![Zeile { punkt: false, ein: 0.0, fett: String::new(), rest: "One thing: rest".into() }]);
    }
    /// Names in a text: ours with the youth and those of a named club, whole words only, none when two share the name.
    #[test]
    fn namen_im_text_eindeutig() {
        let mut w = crate::world::testwelt(5);
        let (own, k) = (0, 1);
        let (a, b, f) = (w.clubs[own].squad[0], w.clubs[own].squad[1], w.clubs[k].squad[0]);
        w.players[a].youth = 1;
        for (p, n) in [(a, "Pál Kerkézy"), (b, "Zilvax"), (f, "Umberto Quoxley")] { w.players[p].name = n.into(); }
        let club = w.clubs[k].name.clone();
        let suche = |w: &crate::world::World, t: &str| namen_im_text(w, own, t);
        assert_eq!(suche(&w, "Zilvax and Pál Kerkézy's day").0, vec![b, a]);
        assert!(suche(&w, "Zilvaxson, Zilvax-Meyer").0.is_empty(), "whole words only");
        assert!(suche(&w, "Umberto Quoxley shines").0.is_empty(), "another club's player only with his club");
        assert_eq!(suche(&w, &format!("Umberto Quoxley of {club} shines")).0, vec![f]);
        w.players[f].team = -1;
        assert_eq!(suche(&w, "Umberto Quoxley leaves").0, vec![f], "released: no club names him any more");
        w.players[f].team = k as i32;
        w.players[f].name = "Ernesto Zilvax".into();
        assert!(suche(&w, "Ernesto Zilvax shines").0.is_empty(), "somebody else's longer name");
        w.players[b].name = "Pál Kerkézy".into();
        assert_eq!(suche(&w, "Pál Kerkézy shines"), (vec![], vec!["Pál Kerkézy".to_string()]), "two with one name: no link");
    }
    /// A theme about the whole team: the office speaks, the first player of the squad is not shown, the youngster it names is.
    #[test]
    fn amt_spricht_nicht_der_erste_spieler() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        c.inbox.clear();
        let anker = c.squad()[0];
        let y = *c.world.clubs[0].squad.iter().find(|&&p| p != anker).unwrap();
        c.world.players[y].youth = 1;
        c.world.players[y].name = "Pál Kerkézy".into();
        let melde = |c: &mut Career, tid: &str, text: &str| { c.msg(1, "Youth coach", tid, text, Action::Wahl { art: format!("pool:{tid}:x"), bezug: vec![anker], optionen: vec![] }); c.inbox[0].clone() };
        let m = melde(&mut c, "jugend_talent_hochziehen", "Pál Kerkézy is not being stretched with us.");
        assert_eq!((beteiligte(&c, &m), msg_spieler(&c, &m)), (vec![y], None));
        let bs = bausteine(&c, &m);
        assert!(bs.iter().any(|b| matches!(b, B::Spielerband { pid } if *pid == y)) && bs.iter().any(|b| matches!(b, B::Zitat { pid: None, .. })), "{bs:?}");
        assert!(!bs.iter().any(|b| matches!(b, B::Diagramm { .. } | B::Reihe(_))), "no morale curve of a player: {bs:?}");
        let m = melde(&mut c, "co_rotation", "The legs are heavy.");
        assert!(beteiligte(&c, &m).is_empty());
        // a theme of one player still belongs to him
        let einzel = crate::pool::themen().iter().find(|t| t.1["team"].as_bool() != Some(true)).unwrap().0.clone();
        let m = melde(&mut c, &einzel, "Coach?");
        assert_eq!(beteiligte(&c, &m), vec![anker]);
    }
    /// The assistant writes about an injured player: the assistant speaks, the player keeps his card. A player who writes
    /// himself still speaks.
    #[test]
    fn wer_schreibt_der_spricht() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        c.inbox.clear();
        let (p, co) = (c.squad()[3], c.co_name.clone());
        let n = c.world.players[p].name.clone();
        let blase = |c: &Career| bausteine(c, &c.inbox[0]).into_iter().find_map(|b| match b { B::Zitat { pid, name, .. } => Some((pid, name)), _ => None }).unwrap();
        for art in ["rat:verletzt:0", "umschulen:CB", "disziplin:x", "lager:weh", "mentor", "behandlung:", "pool:torflaute:x"] {
            c.msg(1, &co, "Advice", &format!("The doctors say 62 days for {n}."), Action::Wahl { art: art.into(), bezug: vec![p], optionen: vec![] });
            assert_eq!(blase(&c), (None, co.clone()), "{art}");
            assert_eq!(beteiligte(&c, &c.inbox[0]), vec![p], "{art}: he stays under Involved");
            assert!(ergebnis_text(&mut c, 0, &[]).contains(&co), "{art}: the assistant takes note");
        }
        c.msg(1, &n, "Talk", "Coach, I want to play.", Action::Wahl { art: "gespraech:spielzeit".into(), bezug: vec![p], optionen: vec![] });
        assert_eq!(blase(&c), (Some(p), n));
    }
    /// The message, the own answer and what came of it stand apart, for old messages in any language too; the scene of a
    /// talk stands above the bubble.
    #[test]
    fn antwort_steht_getrennt() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Max Muster");
        c.inbox.clear();
        let p = c.squad()[3];
        let n = c.world.players[p].name.clone();
        let co = c.co_name.clone();
        let opt = vec![("verstaendnis".to_string(), "Fine.".to_string()), ("b".to_string(), "He said “no”, „nein“ and « non »: (100 %)".to_string())];
        let melde = |c: &mut Career, von: &str, body: &str| { c.msg(1, von, "Talk", body, Action::Wahl { art: "gespraech:spielzeit".into(), bezug: vec![p], optionen: opt.clone() }); c.inbox[0].clone() };
        let texte = |c: &Career, m: &Msg| -> Vec<(Option<String>, String)> { bausteine(c, m).into_iter().filter_map(|b| match b { B::Zitat { name, text, .. } => Some((Some(name), text)), B::Text(text) => Some((None, text)), _ => None }).collect() };
        let (szene, rede) = ("He slams the door.", "I want to play.");
        let offen = melde(&mut c, &n, &format!("{szene}\n\n{rede}"));
        assert_eq!(texte(&c, &offen), vec![(None, szene.into()), (Some(n.clone()), rede.into())]);
        for s in crate::inhalt::SPRACHEN {
            for o in &opt {
                let mut m = offen.clone();
                m.done = true;
                m.body = format!("{}\n\nHe nods. (Morale +)", crate::inhalt::tf_in(s, "ui.game.antwort", &[offen.body.clone(), o.1.clone(), "He leaves.".into()]));
                assert_eq!(texte(&c, &m), vec![(None, szene.into()), (Some(n.clone()), rede.into()), (Some("Max Muster".into()), o.1.clone()), (None, "He leaves.\n\nHe nods. (Morale +)".into())], "{s:?}");
            }
        }
        // no answer found: one text as before
        let mut m = offen.clone();
        m.done = true;
        m.body = format!("{szene}\n\n{rede} Reply: “Something else.” He leaves.");
        assert_eq!(texte(&c, &m), vec![(Some(n), m.body.clone())]);
        // the way the game writes it, with the assistant as the sender
        melde(&mut c, &co, rede);
        c.answer(0, true, 0);
        let m = c.inbox.iter().find(|m| m.from == co && m.title == "Talk").unwrap().clone();
        let v = texte(&c, &m);
        assert_eq!(v[..2], [(Some(co), rede.to_string()), (Some("Max Muster".to_string()), "Fine.".to_string())]);
        assert!(v.len() == 3 && !v[2].1.is_empty(), "{v:?}");
    }
    /// The shortlist's week shows a player it reports, names all of them and starts with its text; old ones too.
    #[test]
    fn merkliste_zeigt_gemeldete() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        c.inbox.clear();
        let v: Vec<usize> = [1, 2, 3].iter().map(|&k| c.world.clubs[k].squad[0]).collect();
        let frei = v[0];
        c.world.players[frei].team = -1;
        for &p in &v { c.world.players[p].listed = false; c.world.players[p].inj = 0; }
        for &p in &v[1..] { c.world.players[p].contract_end = c.world.season; }
        c.merkliste = v.clone();
        c.merkliste_woche();
        let neu = c.inbox[0].clone();
        assert!(matches!(neu.action, Action::Report { pid } if pid == v[1]) && neu.spieler == v[1..]);
        let mut alt = neu.clone();
        alt.spieler.clear();
        alt.action = Action::Report { pid: frei };
        for s in crate::inhalt::SPRACHEN {
            alt.title = crate::inhalt::t_in(s, "ui.merk.titel").into();
            let wer: std::collections::HashSet<usize> = beteiligte(&c, &alt).into_iter().collect();
            assert_eq!(wer, v[1..].iter().copied().collect());
        }
        for m in [&neu, &alt] { assert!(beteiligte(&c, m)[0] == v[1] && matches!(&bausteine(&c, m)[0], B::Zitat { text, .. } if *text == m.body)); }
        // nobody to report: no message
        for &p in &v { c.world.players[p].team = -1; }
        c.inbox.clear();
        c.merkliste_woche();
        assert!(c.inbox.is_empty());
        // the scout's report on a player without a club: no old contract, no old wage, his wish stays
        c.msg(6, "Scout", "Report", "Text", Action::Report { pid: frei });
        let text = format!("{:?}", bausteine(&c, &c.inbox[0]));
        let tx = |k: &str| crate::inhalt::t(k);
        assert!(text.contains(tx("ui.vgl.vereinslos")) && text.contains(tx("ui.post.wunschgehalt")) && !text.contains(tx("ui.post.vertrag")), "{text}");
    }
    #[test]
    fn ueberschrift_nie_allein() {
        let bs = [B::Text("a".into()), B::Titel("b".into()), B::Text("c".into())];
        let hs = [48.0, 28.0, 108.0];
        assert_eq!([30.0, 40.0, 70.0, 175.0, 176.0].map(|h| b_passen(&bs, &hs, 0, h)), [0, 1, 1, 1, 3]);
        assert_eq!((b_passen(&bs, &hs, 1, 60.0), b_passen(&bs, &hs, 2, 100.0), b_passen(&bs[..2], &hs[..2], 0, 70.0)), (1, 1, 2));
    }
    /// The head shows him large: no second photo and no second morale in the blocks.
    #[test]
    fn spieler_nur_einmal_gezeigt() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        c.inbox.clear();
        c.beispiel_meldungen();
        for a in [Art::Gespraech, Art::Verletzung, Art::Talent, Art::Scout] {
            let m = c.inbox.iter().find(|m| art_von(m) == a).unwrap();
            let bs = bausteine(&c, m);
            let flach: Vec<&B> = bs.iter().flat_map(|b| if let B::Reihe(v) = b { v.as_slice() } else { std::slice::from_ref(b) }).collect();
            assert!(!flach.iter().any(|b| matches!(b, B::Foto { .. })), "{a:?}: {bs:?}");
            assert!(!flach.iter().any(|b| matches!(b, B::Zahl { titel, .. } if *titel == crate::inhalt::t("ui.post.stimmung"))), "{a:?}: {bs:?}");
        }
    }
    /// Everything on his card reads on white, yellow, dark and the middle tones.
    #[test]
    fn spielerkarte_ist_lesbar() {
        for f in [0xffffff, 0xf7f7f7, 0xffd400, 0x101418, 0x0a2342, 0xd4152f, 0xf07818, 0x808080] {
            let bg = hex(f);
            let farben = ["GK", "CB", "CMF", "CF"].map(Theme::teil).into_iter().chain([40.0, 60.0, 70.0, 76.0, 90.0].map(Theme::wert)).chain([crate::ui::on(bg)]);
            for x in farben { assert!(crate::ui::kontrast(lesbar_auf(x, bg), bg) >= 4.5, "{f:06x}: {x:?}"); }
        }
    }
    /// The scout's report shows of another club's player only what we know: ranges, no spider, nothing from unknown values.
    #[test]
    fn scoutbericht_nur_was_wir_wissen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        if c.scouts.is_empty() { c.scout_einstellen(0).unwrap(); }
        let p = c.world.clubs[1].squad.iter().copied().find(|&p| c.world.players[p].pos == "CMF").unwrap(); // roh
        c.world.players[p].attrs = (0..25).map(|i| 45.0 + ((i * 13) % 31) as f32).collect();
        c.world.players[p].know = 0.64;
        c.bericht_von(0, p, "", crate::auftraege::EIGENER_TIPP);
        let m = c.inbox.iter().find(|m| matches!(m.action, Action::Report { pid } if pid == p)).unwrap().clone();
        let zahl = |bs: &[B], k: &str| bs.iter().flat_map(|b| if let B::Reihe(v) = b { v.as_slice() } else { std::slice::from_ref(b) }).find_map(|b| if let B::Zahl { titel, wert } = b { (*titel == crate::inhalt::t(&format!("ui.post.{k}"))).then(|| wert.clone()) } else { None }).unwrap();
        let bs = bausteine(&c, &m);
        let b = c.scout_urteil(p);
        let echt = c.rollen_staerke(p, b.gruppe);
        assert!(b.spanne.0 < b.spanne.1 && b.spanne.0 <= echt && echt <= b.spanne.1, "{:?} {echt}", b.spanne);
        assert_eq!(b.staerke, (b.spanne.0 + b.spanne.1) / 2.0, "rank and scores from what is shown");
        assert!(c.urteil_text(p).contains(&c.staerke_text(p)), "the text names no other strength");
        assert_eq!(zahl(&bs, "staerke"), c.staerke_text(p), "today's range as in the profile");
        assert!(bs.iter().any(|x| matches!(x, B::Rang(v) if v.iter().all(|z| z.1 == c.anzeige_range(z.0)) && v.iter().any(|z| z.0 == p))));
        let kennt = bekannte_werte(&c, p);
        assert!(kennt.iter().any(|x| !*x) && b.staerken.iter().chain(&b.schwaechen).all(|x| kennt[x.i]), "only known values");
        assert!(!bs.iter().any(|x| matches!(x, B::Radar { .. })), "no spider before every value is known");
        let texte: Vec<&String> = bs.iter().filter_map(|x| if let B::Text(s) = x { Some(s) } else { None }).collect();
        assert!(texte.iter().any(|s| s.contains(tx("spp.scout_fehlt"))) && texte.iter().any(|s| s.contains(&crate::date::long(m.season, m.day))));
        c.world.players[p].know = 0.8;
        assert!(bausteine(&c, &m).iter().any(|x| matches!(x, B::Radar { .. })));
        assert_eq!(c.scout_urteil(p).staerke.round(), echt.round());
        // ours: exact without any scouting
        let q = c.squad()[0];
        c.world.players[q].know = 0.0;
        let b = c.scout_urteil(q);
        assert_eq!(b.spanne, (b.staerke, b.staerke));
        assert_eq!(b.staerke, c.rollen_staerke(q, b.gruppe));
        assert_eq!(crate::scouting::sterne_text(0.0), format!("0 {}", crate::inhalt::t("ui.scouting.sterne")));
    }
    /// The key players of the opponent report: public numbers always, the rest as far as our scouts know them; out of the
    /// match is said; an old report survives a player who left his club or stopped.
    #[test]
    fn schluesselspieler_nur_was_wir_wissen() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        c.inbox.clear();
        c.beispiel_meldungen();
        let m = c.inbox.iter().find(|m| art_von(m) == Art::Gegner).unwrap().clone();
        assert_eq!(m.spieler.len(), 3);
        let karten = |c: &Career| -> Vec<B> { bausteine(c, &m).into_iter().filter_map(|b| if let B::Reihe(v) = b { Some(v) } else { None }).flatten().filter(|b| matches!(b, B::Schluessel { .. })).collect() };
        for &p in &m.spieler { let pl = &mut c.world.players[p]; pl.attrs = (0..25).map(|i| 60.0 + ((i * 13) % 31) as f32).collect(); pl.know = 0.3; }
        let k = karten(&c);
        assert_eq!(k.len(), 3);
        for (b, &p) in k.iter().zip(&m.spieler) {
            let B::Schluessel { pid, staerke, wert, spinne, fehlt, rolle, .. } = b else { unreachable!() };
            assert_eq!((*pid, staerke, wert, *spinne, *fehlt, *rolle), (p, &c.staerke_text(p), &c.wert_text(p), false, false, None));
            assert!(staerke.contains('–') && wert.contains('–'), "ranges only: {staerke} {wert}");
        }
        let (a, b, d) = (m.spieler[0], m.spieler[1], m.spieler[2]);
        for p in [a, b, d] { c.world.players[p].know = 1.0; }
        (c.world.players[a].inj, c.world.players[a].inj_name) = (12, "Knie".into());
        c.world.players[b].susp = 1;
        let k = karten(&c);
        for (i, soll) in [(0, true), (1, true), (2, false)] {
            let B::Schluessel { hinweis, fehlt, staerke, spinne, rolle, .. } = &k[i] else { unreachable!() };
            assert_eq!(*rolle, c.rolle_beim_verein(m.spieler[i]));
            assert!(*spinne && !staerke.contains('–') && *fehlt == soll, "{:?}", k[i]);
            if i == 0 { assert!(hinweis.contains("Knie") && hinweis.contains("12"), "{hinweis}"); }
            if i == 1 { assert!(hinweis.contains(&c.world.sperren_text(b)), "{hinweis}"); }
        }
        c.world.players[a].team = -1;
        c.world.players[b].team = -2;
        assert_eq!(karten(&c).len(), 3);
    }
    /// The next month with a simulated cup tie first: the row is there, "next match" is the first one to play.
    #[test]
    fn monat_simuliertes_pokalspiel_nie_naechstes() {
        let (mut c, _, _) = crate::game::amateurpokal::karriere();
        c.msg(0, "Test", "Test", "Test", Action::None);
        let mut m = c.inbox[0].clone();
        (m.karte, m.vereine) = ("spielplan".into(), vec![c.own]);
        let v: Vec<(usize, bool)> = bausteine(&c, &m).into_iter().filter_map(|b| if let B::Kommend { gegner, dran, .. } = b { Some((gegner, dran)) } else { None }).collect();
        assert!(v.iter().any(|x| c.world.ist_amateur(x.0)), "{v:?}");
        assert!(v.iter().all(|x| !(x.1 && c.world.ist_amateur(x.0))) && v.iter().filter(|x| x.1).count() == 1, "{v:?}");
    }
    /// The opponent report the day before a match: the eleven the game picks, for the right club even after its key player
    /// moved on, only until the match is played, and no crash for a club without players.
    #[test]
    fn gegnerbericht_elf_verein_und_nach_dem_spiel() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        let f = c.next_match().unwrap();
        c.world.day = f.day - 1;
        c.gegnerbericht_senden();
        let g = if f.h == c.own { f.a } else { f.h };
        let mut m = c.inbox[0].clone();
        assert_eq!((art_von(&m), &m.vereine), (Art::Gegner, &vec![g]));
        let elf = |c: &Career, m: &Msg| bausteine(c, m).into_iter().find_map(|b| if let B::Aufstellung { club, elf, .. } = b { Some((club, elf)) } else { None });
        let (club, e) = elf(&c, &m).expect("an eleven");
        assert_eq!((club, e.iter().map(|x| x.1).collect::<Vec<_>>()), (g, c.world.lineup(g, 0, &[]).0.iter().map(|x| x.1).collect()));
        assert_eq!(e.len(), 11);
        assert!(e.iter().all(|x| c.world.verfuegbar(x.1)));
        assert_eq!(e.iter().map(|x| x.2).collect::<Vec<_>>(), crate::world::formation_spots(0).to_vec());
        // an older message without the club: the title names it, also after the key player left
        m.vereine.clear();
        let neu = (0..c.world.clubs.len()).find(|&k| k != g && k != c.own).unwrap();
        c.world.players[m.spieler[0]].team = neu as i32;
        assert_eq!(berichts_verein(&c, &m), Some(g));
        for s in crate::inhalt::SPRACHEN { m.title = crate::inhalt::tf_in(s, "ui.pages.gegnerbericht", &[c.world.clubs[g].name.clone()]); assert_eq!(berichts_verein(&c, &m), Some(g), "{}", m.title); }
        // a thin squad keeps every player on a spot of his slot
        let squad = c.world.clubs[g].squad.clone();
        c.world.clubs[g].squad.truncate(7);
        for (slot, _, l) in gegner_elf(&c, g).1 { assert!((0..11).any(|i| crate::world::formation_slots(0)[i] == slot && crate::world::formation_spots(0)[i] == l)); }
        c.world.clubs[g].squad.clear();
        assert!(elf(&c, &m).is_none());
        c.world.clubs[g].squad = squad;
        // played: the result, no eleven any more
        let l = c.league();
        for x in c.world.leagues[l].fixtures.iter_mut().filter(|x| x.day == f.day && x.h == f.h && x.a == f.a) { (x.hg, x.ag) = (2, 1); }
        c.world.day = f.day + 1;
        assert!(elf(&c, &m).is_none());
        assert!(bausteine(&c, &m).iter().any(|b| matches!(b, B::Anzeige { hg: 2, ag: 1, .. })));
        assert!(bausteine(&c, &m).iter().any(|b| matches!(b, B::Letzte { spiele, .. } if !spiele.is_empty())));
    }
    /// Crash report 2.2.0 "after friendly" (12/2026): the next opponent's last matches held a cup tie against an amateur
    /// club, whose number World::clubs does not have. The report shows it, a click opens the opponent's own list of
    /// matches, the same in a save written before.
    #[test]
    fn gegnerbericht_nach_pokalspiel_gegen_amateure() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        let f = c.next_match().unwrap();
        let g = if f.h == c.own { f.a } else { f.h };
        c.world.day = f.day - 1;
        c.gegnerbericht_senden();
        let ci = c.world.cups.iter().position(|k| k.kind == 0 && !k.fx.is_empty() && k.teams.iter().any(|&t| c.world.ist_amateur(t))).expect("a national cup with amateur clubs");
        let ama = c.world.cups[ci].teams.iter().copied().find(|&t| c.world.ist_amateur(t)).unwrap();
        let tag = c.world.day.saturating_sub(1);
        // at the amateur club and at home: both sides of the row
        for (h, a) in [(ama, g), (g, ama)] {
            let mut x = c.world.cups[ci].fx[0].clone();
            x.f = Fixture { day: tag, h, a, hg: 1, ag: 2, zeit: 0 };
            c.world.cups[ci].fx.push(x);
        }
        let geladen: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        for c in [&c, &geladen] {
            let m = c.inbox.iter().find(|m| art_von(m) == Art::Gegner).unwrap();
            assert_eq!(m.vereine, vec![g], "the message itself holds no amateur club");
            let spiele = bausteine(c, m).into_iter().find_map(|b| if let B::Letzte { club, spiele } = b { assert_eq!(club, g); Some(spiele) } else { None }).expect("the last matches");
            let ties: Vec<Fixture> = spiele.into_iter().map(|x| c.fixture(x)).filter(|f| gegner_in(c, f, g).0 == ama).collect();
            assert_eq!(ties.len(), 2);
            for f in ties {
                assert_eq!(gegner_in(c, &f, g).1.name, c.world.club(ama).name);
                let _ = club_color(c, ama);
                assert_eq!(spiel_ziel(c, f.h, f.a), (g, Some((tag, f.h, f.a))));
            }
        }
    }
    /// The effect is told after the click and reads differently each time (Fabian 29.11.).
    #[test]
    fn wirkung_nach_dem_klick_mit_varianz() {
        let w = crate::world::testwelt(5);
        let own = w.clubs.iter().position(|c| c.name.contains("Bayern")).unwrap_or(0);
        let mut c = Career::new(w, own, "Test");
        c.inbox.clear();
        c.beispiel_meldungen();
        let i = c.inbox.iter().position(|m| matches!(m.action, Action::Complaint { .. })).unwrap();
        let a = antworten(&c, &c.inbox[i]).into_iter().find(|a| !folgen(&c, i, a.1, a.2).is_empty()).unwrap();
        let f = folgen(&c, i, a.1, a.2);
        let texte: Vec<String> = (0..3).map(|_| ergebnis_text(&mut c, i, &f)).collect();
        assert!(texte.iter().all(|t| !t.is_empty() && !t.contains("ui.post")), "{texte:?}");
        assert!(texte[0] != texte[1] && texte[1] != texte[2], "no variety: {texte:?}");
    }
}
