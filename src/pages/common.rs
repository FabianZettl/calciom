use super::*;

/// Width of the menu bar: narrow with icon over name (the normal look), or folded out with club name and song.
pub fn leiste_breite() -> f32 { if SEITENLEISTE_ZU.load(std::sync::atomic::Ordering::Relaxed) { 104.0 } else { 214.0 } }
pub static SEITENLEISTE_ZU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// Height of the head line (title, tabs, search, date, Continue).
pub const KOPF_H: f32 = 64.0;
/// Left edge of the content (cards start at x0() + 4).
pub fn x0() -> f32 { leiste_breite() + 20.0 + SPALTE.with(|s| s.get()) }
thread_local! { static SPALTE: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) }; }
/// Moves the content of the page being drawn to the right by `b` (the 3D figure of the player profile stands there); draw_page takes it back.
pub(super) fn spalte_setzen(b: f32) { SPALTE.with(|s| s.set(b)); }
/// Content width right of the side bar (follows breite()).
pub fn cbreite() -> f32 { crate::ui::breite() - x0() - 28.0 }
thread_local! { static OBEN: std::cell::Cell<f32> = const { std::cell::Cell::new(124.0) }; }
thread_local! { static SCHALTER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// Where a page's content starts: below the head line, the switch between the pages of a tab and its row of inner tabs.
pub fn seite_oben() -> f32 { OBEN.with(|o| o.get()) }
pub(super) fn oben_setzen(p: Page, c: &Career) {
    use Page::*;
    let ohne = matches!(p, Zentrale | Aufstellung | Spielerprofil | Vergleich | Vorbereitung | Jugendnetz | Ziele | Zusagen | Klima | Fans | Marken | Trainerteam | Personalmarkt | Vereinswelt | Nationalteams | NtWettbewerbe | U21Teams | U21Wettbewerbe | Zeitung | Manager | TrainerBaum | Bilanz | Tagebuch | Handbuch | Regeln | Profi | Portal);
    SCHALTER.with(|s| s.set(!umschalter(p, c).is_empty()));
    OBEN.with(|o| o.set(KOPF_H + 16.0 + if ohne { 0.0 } else { 44.0 } + if umschalter(p, c).is_empty() { 0.0 } else { 44.0 }));
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Posteingang, Kalender, Kits, Kader, Aufstellung, Kabine, Training, Medizin, Praesidium, Finanzen, Trainer, Saisonrueckblick,
    Transfermarkt, TransferNews, Verhandlungen, Scouting, Akademie, Tabellen, Presse, Spieltag, Optionen,
    Awards, TheBest, LigaPreise, Privat, Uefa, Kadermeldung, Spielplan, Vereinsstatistik, TrainerBaum, Ziele, Zusagen, Manager, Stadion, Personalmarkt, Zustaendig, Geschichte, Tagebuch, Klima, Marken, Kaderplanung, Vergleich, Vorbereitung, Analyse, Zeitung, Fans, Ranglisten, Vereine, Vereinswelt, Portal, Handbuch, Regeln, Profi, Spielerprofil, Zentrale, Kooperationen, ZweiteMannschaft, Jugendnetz, Merkliste, Trainerteam, Nationalteams, NtWettbewerbe, U21Teams, U21Wettbewerbe, Spiele, Bilanz, Galerie,
}

/// The side menu (Fabian 01.12.: ten fixed entries): entry → tabs in the page head → the pages of a tab (a switch on the
/// right of the head). Every page keeps its id; an entry opens the page last used there.
pub type Haupt = (&'static str, &'static [(Page, &'static str)]);
pub const MENU: [(&str, &[Haupt]); 10] = [
    ("ui.menu.buero", &[("ui.menu.zentrale", &[(Page::Zentrale, "bereich.zentrale")]),
        ("zentrale.k.posteingang", &[(Page::Posteingang, "zentrale.k.posteingang")]),
        ("ui.zusagen.seite", &[(Page::Zusagen, "ui.zusagen.seite")]),
        ("gl.kopf.ergebnisse.alle", &[(Page::Kalender, "gl.kopf.ergebnisse.alle"), (Page::Spiele, "ui.pages.spielplan_eigen")])]),
    ("ui.menu.kader", &[("ui.menu.spieler", &[(Page::Kader, "zentrale.k.kader")]),
        ("vg.pg.dim.kabine", &[(Page::Kabine, "vg.pg.dim.kabine")]),
        // KIT (dcMario83): the club's kits in 3D and the PES Kit Studio editor (kitstudio.rs)
        ("kit.menu", &[(Page::Kits, "kit.menu")]),
        ("ui.menu.planung", &[(Page::Kaderplanung, "aktion.kaderplanung"), (Page::Kadermeldung, "ui.meldung.seite"), (Page::Vergleich, "menu.spielervergleich.titel")])]),
    ("ui.menu.taktik", &[("aktion.aufstellung", &[(Page::Aufstellung, "aktion.aufstellung")]),
        ("ui.menu.gegner", &[(Page::Vorbereitung, "ui.pages.spielvorbereitung")]),
        ("menu.analyse.titel", &[(Page::Analyse, "menu.analyse.titel")])]),
    ("ui.menu.training", &[("status.training", &[(Page::Training, "status.training")]),
        ("kachel.medizin", &[(Page::Medizin, "kachel.medizin")])]),
    ("ui.menu.transfers", &[("ui.tn.seite", &[(Page::TransferNews, "ui.tn.seite")]),
        ("ux.abschnitt.markt", &[(Page::Transfermarkt, "ux.abschnitt.markt")]),
        ("ux.abschnitt.verhandlungen", &[(Page::Verhandlungen, "ux.abschnitt.verhandlungen")]),
        ("profil.teil.8", &[(Page::Scouting, "profil.teil.8")]),
        ("aka.pille.merkliste", &[(Page::Merkliste, "aka.pille.merkliste")])]),
    ("ui.menu.jugend", &[("aka.gruppe.akademie", &[(Page::Akademie, "aka.gruppe.akademie")]),
        ("ui.main.jugendnetz", &[(Page::Jugendnetz, "ui.main.jugendnetz")]),
        ("ui.menu.partner", &[(Page::Kooperationen, "ui.farm.kooperationen"), (Page::ZweiteMannschaft, "ui.game.zweite_mannschaft")])]),
    ("ui.menu.verein", &[("ui.menu.vorstand", &[(Page::Praesidium, "klima.praesidium"), (Page::Ziele, "aktion.ziele"), (Page::Klima, "ui.main.vereinsklima"), (Page::Fans, "menu.fans_und_stimmung.titel")]),
        ("bereich.finanzen", &[(Page::Finanzen, "bereich.finanzen"), (Page::Marken, "ui.main.marken_und_sponsoren")]),
        ("ui.menu.stadion", &[(Page::Stadion, "menu.stadion_und_anlagen.titel")]),
        ("md.ui.chip.personal", &[(Page::Trainerteam, "ui.main.trainerteam"), (Page::Personalmarkt, "ui.main.personalmarkt"), (Page::Zustaendig, "ui.zst.seite")]),
        ("ui.menu.geschichte", &[(Page::Geschichte, "menu.vereinsgeschichte.titel"), (Page::Saisonrueckblick, "ui.rb.seite"), (Page::Galerie, "ui.galerie.seite")])]),
    ("ui.menu.wettbewerbe", &[("ui.menu.tabelle", &[(Page::Tabellen, "ui.pages.tabellen")]),
        ("ui.spielplan.seite", &[(Page::Spielplan, "ui.spielplan.seite")]),
        ("ux.abschnitt.rankings", &[(Page::Ranglisten, "ux.abschnitt.rankings"), (Page::Vereinsstatistik, "ui.vstat.seite")]),
        ("ui.menu.preise", &[(Page::Awards, "ui.preis.ballon_seite"), (Page::TheBest, "ui.preis.best_seite"), (Page::LigaPreise, "ui.preis.liga_seite")]),
        ("ui.uefa.seite", &[(Page::Uefa, "ui.uefa.seite")])]),
    ("ui.menu.welt", &[("ui.menu.vereine", &[(Page::Vereine, "suche.ueberschrift"), (Page::Vereinswelt, "ui.main.vereinswelt")]),
        ("ui.nt.seite", &[(Page::Nationalteams, "ui.nt.reiter.teams"), (Page::NtWettbewerbe, "zentrale.wettbewerbe"), (Page::U21Teams, "ui.menu.u21"), (Page::U21Wettbewerbe, "ui.menu.u21_wettbewerbe")]),
        ("zentrale.k.medien", &[(Page::Presse, "feed.art.journalist"), (Page::Zeitung, "md.pool.typ.zeitung")])]),
    ("ui.menu.trainer", &[("ui.menu.profil", &[(Page::Trainer, "aktion.trainerprofil"), (Page::Manager, "gm.mg.hero")]),
        ("ui.mst.seite", &[(Page::TrainerBaum, "ui.mst.seite")]),
        ("ui.privat.seite", &[(Page::Privat, "ui.privat.seite")]),
        ("ui.bilanz.seite", &[(Page::Bilanz, "ui.bilanz.seite"), (Page::Tagebuch, "gm.tb.hero")])]),
];
/// Settings (bottom left, no menu entry) with their tabs.
pub const EINSTELLUNGEN: (&str, &[Haupt]) = ("bereich.system", &[("menu.optionen.titel", &[(Page::Optionen, "menu.optionen.titel")]), ("ui.main.handbuch", &[(Page::Handbuch, "ui.main.handbuch")]), ("ui.menu.erweitert", &[(Page::Regeln, "menu.regeln_und_anpassung.titel"), (Page::Profi, "menu.profi_details.titel"), (Page::Portal, "md.pool.typ.portal")])]);
/// The menu entry (MENU.len() for the settings) and the tab a page belongs to.
pub fn haupt_von(p: Page) -> Option<(usize, Haupt)> {
    MENU.iter().chain([&EINSTELLUNGEN]).enumerate().find_map(|(g, (_, hs))| hs.iter().find(|h| h.1.iter().any(|x| x.0 == p)).map(|h| (g, *h)))
}
/// The page a tab opens: the one last used there.
pub fn reiter_ziel(v: &View, h: Haupt, c: &Career) -> Option<Page> {
    let rs = reiter(h, c);
    v.reiter_merk.get(h.0).copied().filter(|p| rs.iter().any(|x| x.0 == *p)).or(rs.first().map(|x| x.0))
}
/// The page a menu entry opens: the tab last used there.
pub fn menue_ziel(v: &View, g: usize, c: &Career) -> Option<Page> {
    let (name, hs) = MENU[g];
    // a click on Transfers always shows the overview first (Fabian 29.12.)
    if hs[0].1[0].0 == Page::TransferNews { return Some(Page::TransferNews); }
    v.reiter_merk.get(name).copied().filter(|p| hs.iter().any(|h| reiter(*h, c).iter().any(|x| x.0 == *p))).or_else(|| hs.iter().find_map(|h| reiter_ziel(v, *h, c)))
}
/// The open matters of a menu entry (its red counter).
pub fn menue_zaehler(g: usize, c: &Career) -> usize {
    match g { 0 => c.unread(), 1 => c.squad().iter().filter(|&&p| c.world.players[p].unhappy_days > 0).count(), 4 => zaehler(Page::Verhandlungen, c), _ => 0 }
}
/// Pages of the own club, hidden while the coach has no club: the career is only parked at a club then (Dabifu 28.11.:
/// a start without a club looked like a start at Real Sociedad B, the smallest club of the world).
pub fn nur_mit_verein(p: Page) -> bool {
    matches!(p, Page::Zentrale | Page::Spiele | Page::Spieltag | Page::Kabine | Page::Praesidium | Page::Ziele | Page::Zusagen | Page::Klima | Page::Geschichte | Page::Finanzen | Page::Stadion | Page::Marken | Page::Fans)
        || haupt_von(p).is_some_and(|(g, _)| (1..=5).contains(&g))
}
/// The tabs shown for a main page (the second team only when the club has one, no club pages without a club).
pub fn reiter(h: Haupt, c: &Career) -> Vec<(Page, &'static str)> { h.1.iter().copied().filter(|x| !(c.fired && nur_mit_verein(x.0))).filter(|x| x.0 != Page::ZweiteMannschaft || c.zweite_mannschaft().is_some()).filter(|x| x.0 != Page::Saisonrueckblick || c.feature("saisonrueckblick")).filter(|x| x.0 != Page::Galerie || c.feature("ingame_bilder")).map(|(p, k)| (p, crate::inhalt::t(k))).collect() }
/// The switch between the pages of the open tab; empty when the tab has only one.
pub fn umschalter(p: Page, c: &Career) -> Vec<(Page, &'static str)> { haupt_von(p).map(|(_, h)| reiter(h, c)).filter(|r| r.len() > 1).unwrap_or_default() }
/// The inner tabs that stand in the head line itself: line-up and player profile (they share one row with the title).
pub fn kopf_reiter(p: Page, c: &Career) -> Vec<&'static str> {
    match p {
        Page::Aufstellung => ["aktion.aufstellung", "ui.stil.reiter", "ui.anw.reiter", "ui.pages.standards_und_vorlagen"].iter().map(|k| crate::inhalt::t(k)).collect(),
        // the in-game pictures given to him: the last tab, only with the feature
        Page::Spielerprofil => { let mut r = spielerprofil::tx_liste("spp.reiter"); if !c.feature("ingame_bilder") { r.truncate(7); } r } // roh
        _ => vec![],
    }
}
/// Counters at a menu item and its tab: unread mail, open negotiations.
pub fn zaehler(p: Page, c: &Career) -> usize {
    match p { Page::Posteingang => c.unread(), Page::Verhandlungen => c.negs.iter().filter(|n| n.am_zug()).count(), _ => 0 }
}

#[derive(Debug, Clone, Copy, PartialEq)]
/// Player opens the full-page profile at once (Fabian 23.11.: no quick view in between); Aktionen is the old card with
/// the actions the page has no room for (shirt number, loan, retraining, release, buy option). Anfrage asks another club
/// for a player: permanent transfer or loan (true = loan chosen).
pub enum Modal { None, Player(usize), Aktionen(usize), Anfrage(usize, bool), Neg(usize), Suche, Spielplan(usize), Foto(usize), Bewerbung(usize), Details(usize), Entlassen(usize),
    /// The choice of a player for a swap, out of the sale talks with that number (tauschangebot.rs).
    Tausch(usize),
    /// The question before every scouting assignment is cancelled.
    ScoutsPause }

#[derive(Clone)]
pub struct MatchView {
    pub res: MatchResult,
    pub minute: f32,
    pub speed: f32,
    pub phase: u8, // 0 pre, 1 live, 2 post
    pub ended_at: f32,
    /// The score entered by hand; None until the person has touched it.
    pub manual: Option<(u8, u8)>,
    /// Half-time talk on the ticker: 0 not yet, 1 waiting at the break, 2 done.
    pub halbzeit: u8,
    /// What the talks brought (before and during the match on the ticker, then those after it), the post-match talk given,
    /// players addressed; both lists start anew at the final whistle (`abpfiff`).
    pub wirkung: Vec<String>,
    pub nach_gesagt: bool,
    pub angesprochen: Vec<usize>,
    /// The way into a match: 0 the page before it (its end reports the line-up), 1 both line-ups and the talks, 2 kick-off.
    pub vorlauf: u8,
    /// Interventions in the running match (Fabian 23.11.): mentality −1/0/1, the minute of the last shout, the own player chosen to come off.
    pub eingriff: Eingriff,
    /// The speed before a pause, to go on with it.
    pub vor_pause: f32,
    /// The voices before the match (TV pundit, the other coach), written once per match.
    pub duell: Vec<String>,
    /// The other matches of our league on this day, played at kick-off so they can run alongside (Fabian 24.11.).
    pub parallel: Vec<(usize, usize, MatchResult)>,
    /// The scene on the pitch and the events shown as scenes so far (szene.rs).
    pub szene: Option<crate::szene::Szene>,
    pub gezeigt: Vec<(u8, u8, u8, usize)>,
    /// The open match (offen.rs): what its next minutes are drawn from.
    pub offen: Option<crate::offen::Offen>,
}
impl MatchView {
    /// The final whistle: a new talk begins. Whoever was spoken to before kick-off can be spoken to again, and what the
    /// talks before and during the match brought is not shown as a result of this one (Kai 25.12.).
    pub fn abpfiff(&mut self) {
        self.phase = 2;
        self.ended_at = get_time() as f32;
        self.neue_ansprache();
    }
    pub(super) fn neue_ansprache(&mut self) { self.angesprochen.clear(); self.wirkung.clear(); }
}
#[derive(Clone, Default)]
pub struct Eingriff { pub mentalitaet: i8, pub zuruf_min: f32, pub raus: Option<usize>, pub intro: f32, pub tor_gesehen: usize, pub tor_t: f32, pub tor_szene: Option<crate::szene::Szene>, pub reiter: u8, pub nach_reiter: u8, pub nach_stimmen: Vec<String> }

/// A place to come back to: the page with its inner tab, the club and league open on the clubs page, and the dossier open in scouting.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ort { pub page: Page, pub tab: usize, pub club: Option<usize>, pub liga: Option<usize>, pub dossier: Option<usize> }

pub struct View {
    /// Scouting: the player whose dossier is open (spielersuche.rs).
    pub dossier: Option<usize>,
    /// World map: zoom and offset (geo.rs).
    pub karte_zoom: f32,
    pub karte_off: (f32, f32),
    /// The jingle of the reward moment on screen was played.
    pub feier_ton: bool,
    /// When the current full-screen moment appeared (for its grow-in).
    pub feier_start: f32,
    /// The detailed signing announcement shows its other reactions instead of the first three.
    pub feier_mehr: bool,
    pub page: Page,
    pub back: Vec<Ort>,
    pub fwd: Vec<Ort>,
    pub modal: Modal,
    pub tab: usize,
    pub scroll: f32,
    /// Scroll position of each list on the open page (by its place), and the list whose bar is being dragged.
    pub scrolls: std::collections::HashMap<(i32, i32), f32>,
    pub ziehen: Option<(i32, i32)>,
    /// Tactics board: the slot being dragged and where the drag started.
    pub tafel_zug: Option<(usize, Vec2)>,
    /// Einstellungen › Spielstand: back to the start screen (main.rs acts on it), the new name being typed, a copy running.
    pub zum_start: bool,
    /// Loan request in the player card: duration index (6/12/18/24 months) and buy terms (none, option, obligation).
    pub leih_wahl: (usize, usize),
    /// The plan of an application being written (bewerbung.rs).
    pub plan: crate::bewerbung::Plan,
    /// Finanzen › Budget: from pot, to pot, share index.
    pub topf_wahl: (usize, usize, usize),
    /// Player comparison: up to three players and the search text of the column being chosen.
    pub vergleich: [Option<usize>; 3],
    pub vergleich_suche: (usize, String),
    /// Start time of the draw ceremony being shown.
    pub auslosung_t0: f32,
    /// The one-time direct start question (Fabian 26.11.): 1 asking, 2 set up (guide), 3 could not be set up.
    pub ds_frage: u8,
    /// Why setting up the direct start failed (shown on its error page), when there was an error message.
    pub ds_grund: Option<String>,
    /// Academy: the rival academy whose squad is shown.
    pub jugend_verein: Option<usize>,
    pub name_neu: Option<String>,
    /// Tactics board: a bench player being dragged and where the drag started (Fabian 23.11.: drag and drop).
    pub bank_zug: Option<(usize, Vec2)>,
    /// Tactics board: a bench or reserve player picked by a click; the pitch shows his strength on each spot (mysteini 02.12.).
    pub bank_wahl: Option<usize>,
    /// The player under the mouse on the tactics board and since when (his popup waits a moment).
    pub popup_seit: (Option<usize>, f64),
    /// Nationalteams › Länder: the chosen nation and the list scroll.
    pub nt_wahl: Option<u16>,
    /// Coefficients › UEFA countries: the chosen country (none: the own one).
    pub uefa_land: Option<String>,
    pub nt_scroll: usize,
    /// Nationalteams › Länder: confederation filter (0 all) and sort (0 strength, 1 name).
    pub nt_verband: usize,
    pub nt_sort: usize,
    /// National team competitions: groups, knock-out rounds or matches.
    pub nt_ansicht: usize,
    /// The stage of the competition: 0 the finals (or the league phase), then its qualifying stages.
    pub nt_stufe: usize,
    pub nt_u21: usize,
    /// the chosen competition on Nationalteams › Wettbewerbe (A and U21 each)
    pub nt_wb: [usize; 2],
    /// The open choice field (country / competition) and its list scroll.
    pub auswahl: Option<usize>,
    pub auswahl_scroll: usize,
    /// An amount being typed beside its slider in the negotiation window: which one, the text, its field.
    pub betrag: Option<(verhandlungen::Regler, String, Rect)>,
    /// The open choice field of the negotiation window (its own, apart from the page below).
    pub neg_auswahl: Option<usize>,
    /// Vereine page: the league whose clubs are listed (None = own).
    pub vereine_liga: Option<usize>,
    /// Consequences of the answers of the open message, played out once: ((message, inbox size, day), per answer).
    pub post_folgen: Option<((usize, usize, u32), Vec<Vec<(String, f32)>>)>,
    /// The open inbox message by its number (Msg::id), not its place: new messages go on top.
    pub sel_msg: Option<u64>,
    pub msg_filter: usize,
    /// Vorbereitung: trips (0) or training camps (1), and the camp length chosen.
    pub lager_reiter: u8,
    pub lager_tage: u32,
    /// The match (day, home, away) whose half-time talk in the FL27 live view is done.
    pub halbzeit_fl27: Option<(u32, usize, usize)>,
    pub sel_player: Option<usize>,
    pub market_pos: usize,
    pub market_age: i32,
    pub market_price: i32,
    /// Exact position (0 any, 1..=13 PES position + 1) and how well he must play it (0 can play, 1 plays it well).
    pub market_genau: usize,
    pub market_gut: usize,
    /// Interest in joining us: 0 any, 1 likely, 2 maybe, 3 no hope (only scouted players have one).
    pub market_interesse: usize,
    /// Nationality filter of the transfer market (several at once) and the countries to choose from (filled once).
    pub market_nat: Vec<u16>,
    pub market_laender: Vec<(u16, String)>,
    /// Player comparison by CalcioM (feature spielervergleich): choice (crate::wertung::wahlen index), type (0 his best, else
    /// its place in wertung::typen_liste + 1) and the minimum (0 any), shared by squad, scouting, market and profile.
    pub vg: (usize, usize, u8),
    /// Free search (Konzept Scouting 5.1): a statistic to filter and sort by (0 none, else MARKT_ZAHLEN index + 1).
    pub market_stat: usize,
    pub market_scope: usize,
    pub market_text: String,
    pub market_focus: bool,
    /// "More filters" of the transfer market (suchprofil.rs): the values, whether the card is open, and whether the typing goes
    /// into the profile's name.
    pub market_profil: crate::suchprofil::Suchprofil,
    pub market_mehr: bool,
    pub market_name: bool,
    /// The shortlist's player whose note is open (transfermarkt.rs merkliste).
    pub notiz: Option<usize>,
    /// Search profile being edited on the market's profile tab, and its cached hits (suchprofil.rs).
    pub sp_edit: crate::suchprofil::Suchprofil,
    pub sp_treffer: (crate::suchprofil::Suchprofil, u32, Vec<usize>),
    /// The team talk choices before today's match (abs day, goal, tone, focus; prematch.rs).
    pub pm_wahl: (u32, [usize; 3]),
    /// Both line-ups before the match: the own player the coach is talking to (aufgebot.rs).
    pub weg_spieler: Option<usize>,
    /// New loan: share of the frame in percent and the term in years (kredit.rs).
    pub kr: (i32, u32),
    /// What is typed while a choice list is open (search in country and competition).
    pub auswahl_suche: String,
    /// Search overlay (Punkt 6): the text, its hits (0 player, 1 club, 2 page + index), the text they were made for.
    pub suche_text: String,
    /// Preparation page: chosen free day for a friendly, the score being entered for one played in FL27.
    pub vorb_tag: usize,
    pub vorb_tore: (u8, u8),
    pub suche_treffer: Vec<(u8, usize)>,
    pub suche_fuer: String,
    pub market_cache: Vec<usize>,
    /// Sorted lists: per list, the column clicked and whether the order is flipped.
    pub sortierung: std::collections::HashMap<u8, (usize, bool)>,
    /// When the last offer went out (the other side "types" for a moment).
    pub neg_tipp: f64,
    /// The chat drawn last (talk, lines, typing): when it changes, it scrolls to the newest line.
    pub neg_gelesen: (usize, usize, bool),
    /// Media blog: 0 all, 1 transfers, 2 own club, 3 own league.
    pub blog_filter: u8,
    /// Training plan: the session (day, slot) being filled.
    pub tp_zelle: Option<(usize, usize)>,
    pub market_key: String,
    pub table_league: Option<usize>,
    pub cal_month: i32,
    pub pick: Option<usize>,
    pub toast: Option<(String, f32, bool)>,
    pub mv: Option<MatchView>,
    pub sel_neg: Option<usize>,
    pub changed_at: f32,
    pub hud_seen: Vec<String>,
    pub league_scroll: usize,
    pub sel_club: Option<usize>,
    /// The match chosen on a club's match page: (day, home, away).
    pub spiel_wahl: Option<(u32, usize, usize)>,
    /// Play on up to this season day (Kalender, t2-ecom 26.11.); stops at own matches and press conferences.
    pub vorspulen_bis: Option<u32>,
    /// The slow page (and tab) the loading hint was already shown for; its content comes in the next frame.
    pub vorab: Option<(u16, usize)>,
    /// Right-click menu (Punkt 6): the player and where the menu opens.
    pub kontext: Option<(usize, Vec2)>,
    /// The right-click menu of a club (Fabian 24.11.): the club and where it opened.
    pub verein_kontext: Option<(usize, Vec2)>,
    /// Which formation the tactics pitch shows: 0 combined (kick-off), 1 with the ball, 2 against the ball, 3 both.
    pub taktik_ansicht: u8,
    /// Index into THEMEN.
    pub thema: usize,
    pub fl27: Option<crate::fl27::Beobachter>,
    pub fl27_status: String,
    pub fl27_live: Option<(u32, u32)>,
    pub fl27_log: Vec<String>,
    pub fl27_t0: f32,
    /// A knock-out match from FL27 that ended level, waiting for the person's answer.
    pub fl27_ko: Option<KoOffen>,
    pub fl27_ko_apply: Option<(KoOffen, Option<(bool, bool)>)>,
    /// Farm-team search form: own country only, tiers below from/to, yearly amount at most, loan places.
    pub koop_form: (bool, u8, u8, f64, u8),
    /// FL27 running (checked every 2 s), the ending in its own thread, the wish to end (waits for the result), the
    /// question while a match runs, the automatic end time, the result taken over from FL27; last live-write look.
    pub fl27_laeuft: bool,
    /// Live view of the match in FL27 (Punkt 4, from the Coaching Zone), its tab (0 key events, 1 all, 2 player table),
    /// the last event seen (None = joined, old events stay quiet), the card of a new goal or card, preview data only.
    pub fl27_ansicht: Option<pesm_coaching_zone::live::MatchView>,
    /// Possession, FL27 grades and attack sides read beside the view (empty parts: not readable).
    pub fl27_extra: crate::fl27::Extra,
    pub fl27_reiter: usize,
    pub fl27_seq: Option<u32>,
    /// The opponent's half-time change for FL27 (gegnerplan.rs): the day it was checked and the hint ("" nothing to do).
    pub gegner_pause: Option<(u32, String)>,
    /// Live control of the match in FL27 (livetaktik.rs): a dry run unless the feature is on.
    pub fl27_steuerung: Option<crate::livetaktik::Steuerung>,
    pub fl27_suche: Option<crate::verletzungssuche::Suche>,
    /// The question who got hurt is open (live view, feature verletzung_suche).
    pub fl27_suche_wahl: bool,
    pub fl27_einblendung: Option<(pesm_coaching_zone::live::EventKind, &'static str, String, usize, f64)>,
    pub fl27_vorschau: bool,
    pub fl27_pruef_t: f32,
    /// FL27 was seen running since the presets were written; the first look of this session has happened.
    pub fl27_gesehen: bool,
    pub fl27_erster_blick: bool,
    pub fl27_ende: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    pub fl27_ende_wunsch: bool,
    /// FL27 was closed during the match: its last figures wait for "count" or "discard".
    pub fl27_abgebrochen: Option<Box<crate::fl27::SpielDoc>>,
    /// The last match start failed on the restart hint: offer "start anyway".
    pub fl27_neustart_frage: bool,
    /// The day (Career::abs) the match page in `mv` was opened for.
    pub mv_tag: u32,
    pub fl27_auto_t: Option<f32>,
    pub fl27_uebernommen: Option<String>,
    pub db_blick_t: f32,
    /// What FL27's game plan was last written from (Career::spielplan_nachziehen).
    pub ovr_abdruck: u64,
    /// A database write is due (fl27_und_db): it runs in the background at the end of the frame (App::tag_starten),
    /// the page dimmed with the ring, instead of freezing the window (line-up changes, community 02.12.).
    pub db_hintergrund: bool,
    /// The tab last open on each main page (menu label → page).
    pub reiter_merk: std::collections::HashMap<&'static str, Page>,
    /// Einstellungen › Features: which groups are open (bit i = schalter::FEATURE_GRUPPEN[i]), this session only.
    pub features_offen: u8,
    /// The search over the switches, and what the last preset replaced (Undo, this session only).
    pub schalter_suche: String,
    /// The country search of the youth network.
    pub netz_suche: String,
    pub preset_vorher: Option<crate::schalter::Vorher>,
    /// "My preset" as saved in the general settings (schalter.rs).
    pub eigenes_preset: Option<crate::schalter::Eigenes>,
    /// Sandbox: the reader of a picked foreign match in FL27, its status line and live score, a level knock-out
    /// match waiting for the answer, and the day the day step stopped for the picks once.
    pub sandbox_leser: Option<crate::fl27::Beobachter>,
    pub sandbox_status: String,
    pub sandbox_live: Option<(u32, u32)>,
    pub sandbox_ko: Option<Box<crate::fl27::SpielDoc>>,
    pub sandbox_halt: Option<u32>,
    /// Sandbox: the match of today picked to play (competition, day, home, away), its kick-off choices shown before
    /// FL27 starts (Fabian 3.12.).
    pub sandbox_wahl: Option<(Wo, u32, usize, usize)>,
}
/// The question after a level cup match from FL27 or entered by hand: title, line below, answers (home team won, on
/// penalties; None: CalcioM decides). Without extra time nobody won in it; a group match is only about the bonus point.
pub fn ko_frage(c: &Career, t: Option<(Wo, usize)>, hn: &str, an: &str) -> (&'static str, &'static str, Vec<(String, Option<(bool, bool)>)>) {
    let (gruppe, vl) = match t { Some((Wo::Pokal(ci), i)) => (c.world.bonus_elfmeter(ci, c.world.cups[ci].fx[i].stage), c.world.mit_verlaengerung(ci, i)), _ => (false, true) };
    let mut v = vec![];
    for (n, heim) in [(hn, true), (an, false)] {
        if vl { v.push((crate::tf!("ui.pages.in_der_verlaengerung", n), Some((heim, false)))); }
        v.push((crate::tf!("ui.pages.im_elfmeterschiessen", n), Some((heim, true))));
    }
    v.push((crate::inhalt::t("ui.pages.weiss_ich_nicht_pes_m").to_string(), None));
    if gruppe { (crate::inhalt::t("ui.pages.gruppe_remis_bonus"), crate::inhalt::t("ui.pages.gruppe_remis_bonus_text"), v) }
    else { (crate::inhalt::t("ui.pages.unentschieden_wer_ist_weitergekommen"), crate::inhalt::t("ui.pages.sag_pes_m_wie_es"), v) }
}
pub enum KoOffen { Doc(Box<crate::fl27::SpielDoc>), Hand(MatchResult) }
pub(super) fn klang_file() -> std::path::PathBuf { save_dir().join(crate::id("../klang.txt")) }
/// The stored volume (klang.txt: aus, leise, normal); default leise (SPIELGEFUEHL.md: „Standard leise“).
pub fn klang_lesen() -> f32 { klang_wert(std::fs::read_to_string(klang_file()).unwrap_or_default().trim()) }
pub(super) fn klang_wert(s: &str) -> f32 { match s { "aus" => 0.0, "normal" => 0.6, _ => 0.3 } }
/// Einstellungen › Anzeige: an own accent colour (hex) instead of the crest's, beside thema.txt.
pub fn akzent_file() -> std::path::PathBuf { save_dir().join("../akzent.txt") } // roh
static AKZENT: std::sync::Mutex<Option<Option<u32>>> = std::sync::Mutex::new(None);
pub fn eigener_akzent() -> Option<u32> {
    *AKZENT.lock().unwrap().get_or_insert_with(|| std::fs::read_to_string(akzent_file()).ok().and_then(|s| u32::from_str_radix(s.trim().trim_start_matches('#'), 16).ok()))
}
pub(super) fn akzent_setzen(f: Option<u32>) {
    let _ = std::fs::create_dir_all(save_dir());
    match f { Some(x) => { let _ = std::fs::write(akzent_file(), format!("{x:06x}")); } None => { let _ = std::fs::remove_file(akzent_file()); } }
    *AKZENT.lock().unwrap() = Some(f);
}
/// The themes as they stand in thema.txt: light, dark, black.
pub(super) const THEMEN: [&str; 3] = ["sonntag", "flutlicht", "oled"]; // roh
/// The theme named in thema.txt; anything unknown or empty is the light one.
pub(super) fn thema_aus(s: &str) -> usize { THEMEN.iter().position(|t| *t == s.trim()).unwrap_or(0) }
pub(super) fn theme_file() -> std::path::PathBuf { save_dir().join(crate::id("../thema.txt")) }
/// Einstellungen → Sprache: "de" or "en", beside thema.txt (read at start in main.rs).
pub fn skala_file() -> std::path::PathBuf { save_dir().join("../skala.txt") } // roh
pub fn textgroesse_file() -> std::path::PathBuf { save_dir().join("../textgroesse.txt") } // roh
pub fn controller_file() -> std::path::PathBuf { save_dir().join("../controller.txt") } // roh
/// Settings › Display › Font: "sofia" or "barlow".
pub fn grundschrift_file() -> std::path::PathBuf { save_dir().join("../grundschrift.txt") } // roh
/// Settings › Display › Font per competition: "0" switches it off.
pub fn schrift_file() -> std::path::PathBuf { save_dir().join("../schrift.txt") } // roh
pub fn fotozoom_file() -> std::path::PathBuf { save_dir().join("../fotozoom.txt") } // roh
/// Answer to the first-start question about the direct start ("ja"/"nein"); missing means not asked yet.
pub fn direktstart_file() -> std::path::PathBuf { save_dir().join(crate::id("../direktstart.txt")) }
pub fn sprache_file() -> std::path::PathBuf { save_dir().join(crate::id("../sprache.txt")) }
/// Einstellungen › Anzeige: currency, wages per week, rates (world::Geldanzeige), read at start in main.rs.
pub fn geld_file() -> std::path::PathBuf { save_dir().join("../geld.txt") } // roh
impl View {
    /// The match page and its reader let go of their match.
    pub fn spiel_verwerfen(&mut self) { self.mv = None; self.fl27 = None; self.fl27_live = None; self.fl27_ko = None; self.fl27_abgebrochen = None; self.fl27_neustart_frage = false; }
    /// Undo from the window: the page starts anew, and FL27 is not ended for a result that no longer counts.
    pub fn rueckgaengig(&mut self, c: &mut Career) -> bool {
        if !c.rueckgaengig() { return false; }
        self.spiel_verwerfen();
        self.fl27_auto_t = None;
        self.fl27_uebernommen = None;
        true
    }
    pub fn new() -> View {
        View { dossier: None, plan: Default::default(), fl27_steuerung: None, fl27_suche: None, fl27_suche_wahl: false, uefa_land: None, betrag: None, karte_zoom: 1.0, karte_off: (0.0, 0.0), feier_ton: false, feier_start: 0.0, feier_mehr: false, page: Page::Zentrale, back: vec![], fwd: vec![], modal: Modal::None, tab: 0, scroll: 0.0, scrolls: Default::default(), ziehen: None, tafel_zug: None, leih_wahl: (1, 0), topf_wahl: (0, 1, 1), vergleich: [None; 3], vergleich_suche: (usize::MAX, String::new()), auslosung_t0: 0.0, ds_frage: 0, ds_grund: None, jugend_verein: None, zum_start: false, name_neu: None, bank_zug: None, bank_wahl: None, popup_seit: (None, 0.0), nt_wahl: None, nt_scroll: 0, nt_verband: 0, nt_sort: 0, nt_ansicht: 0, nt_stufe: 0, nt_u21: 0, nt_wb: [0, 0], auswahl: None, auswahl_scroll: 0, vereine_liga: None, post_folgen: None, sel_msg: None, msg_filter: 0, lager_reiter: 0, lager_tage: 7, halbzeit_fl27: None, sel_player: None,
            market_pos: 0, market_age: 40, market_price: 0, market_genau: 0, market_gut: 0, market_interesse: 0, market_nat: vec![], market_laender: vec![], vg: (0, 0, 0), market_stat: 0, market_scope: 0, market_text: String::new(), market_focus: false, market_profil: Default::default(), market_mehr: false, market_name: false, notiz: None, sp_edit: Default::default(), sp_treffer: (Default::default(), u32::MAX, vec![]), weg_spieler: None, pm_wahl: (u32::MAX, [0; 3]), kr: (50, 2), auswahl_suche: String::new(), suche_text: String::new(), vorb_tag: 0, vorb_tore: (0, 0), suche_treffer: vec![], suche_fuer: String::new(), market_cache: vec![], market_key: String::new(), sortierung: Default::default(), neg_tipp: 0.0, neg_gelesen: (usize::MAX, 0, false), neg_auswahl: None, blog_filter: 0, tp_zelle: None,
            table_league: None, cal_month: -1, pick: None, toast: None, mv: None, sel_neg: None, changed_at: 0.0, hud_seen: vec![], league_scroll: 0, sel_club: None, spiel_wahl: None, vorspulen_bis: None, vorab: None, kontext: None, verein_kontext: None, taktik_ansicht: 0,
            mv_tag: 0, fl27: None, fl27_status: String::new(), fl27_live: None, fl27_log: vec![], fl27_t0: 0.0, fl27_ko: None, fl27_ko_apply: None, koop_form: (true, 1, 2, 0.0, 3), fl27_laeuft: false, fl27_ansicht: None, fl27_extra: Default::default(), fl27_reiter: 0, fl27_seq: None, gegner_pause: None, fl27_einblendung: None, fl27_vorschau: false, fl27_pruef_t: -10.0, fl27_gesehen: false, fl27_erster_blick: false, fl27_ende: None, fl27_ende_wunsch: false, fl27_abgebrochen: None, fl27_neustart_frage: false, fl27_auto_t: None, fl27_uebernommen: None, ovr_abdruck: 0, db_blick_t: 0.0, db_hintergrund: false, reiter_merk: Default::default(), features_offen: 0, schalter_suche: String::new(), netz_suche: String::new(), preset_vorher: None, eigenes_preset: crate::schalter::Eigenes::laden(&crate::schalter::Eigenes::datei()), sandbox_leser: None, sandbox_status: String::new(), sandbox_live: None, sandbox_ko: None, sandbox_halt: None, sandbox_wahl: None,
            thema: thema_aus(&std::env::var("CALCIOM_THEME").or_else(|_| std::fs::read_to_string(theme_file())).unwrap_or_default()) }
    }
    /// Back to the page before, or forward again; false when there is none.
    pub fn blaettern(&mut self, vor: bool) -> bool {
        let ok = self.ort_tauschen(vor);
        if ok { self.changed_at = get_time() as f32; }
        ok
    }
    fn ort_tauschen(&mut self, vor: bool) -> bool {
        let Some(p) = (if vor { self.fwd.pop() } else { self.back.pop() }) else { return false };
        let hier = self.ort();
        if vor { self.back.push(hier) } else { self.fwd.push(hier) }
        (self.page, self.tab, self.sel_club, self.vereine_liga, self.dossier) = (p.page, p.tab, p.club, p.liga, p.dossier);
        self.scroll = 0.0; self.scrolls.clear();
        true
    }
    pub fn go(&mut self, p: Page) {
        if p != self.page { self.merken(); }
        self.page = p;
        self.tab = 0;
        self.dossier = None;
        self.scroll = 0.0; self.scrolls.clear();
        self.changed_at = get_time() as f32;
    }
    fn ort(&self) -> Ort { Ort { page: self.page, tab: self.tab, club: self.sel_club, liga: self.vereine_liga, dossier: self.dossier } }
    pub(super) fn merken(&mut self) { self.back.push(self.ort()); self.fwd.clear(); }
    /// Opens club `k` on the clubs page at `tab`, with its league chosen in the fields above; Back returns to the place before,
    /// also from one club to another. Amateur clubs of a cup have no page.
    pub fn verein_oeffnen(&mut self, c: &Career, k: usize, tab: usize) {
        if self.verein_setzen(c, k, tab) { self.changed_at = get_time() as f32; }
    }
    fn verein_setzen(&mut self, c: &Career, k: usize, tab: usize) -> bool {
        let Some(cl) = c.world.clubs.get(k) else { return false };
        if self.page == Page::Vereine && self.sel_club.unwrap_or(c.own) == k && self.tab == tab { return false; }
        self.merken();
        if self.vereine_liga.unwrap_or(c.league()) != cl.league { self.karte_off = (0.0, 0.0); self.karte_zoom = 1.0; }
        (self.page, self.tab, self.sel_club, self.vereine_liga) = (Page::Vereine, tab, Some(k), Some(cl.league));
        self.spiel_wahl = None;
        self.scroll = 0.0; self.scrolls.clear();
        true
    }
    pub fn toast(&mut self, s: &str, ok: bool) { self.toast = Some((s.to_string(), get_time() as f32, ok)); }
}

/// The rows shown of a list of `total` rows with room for `visible`, scrolled to `scroll`: every row is reachable.
pub fn fenster(total: usize, visible: usize, scroll: usize) -> std::ops::Range<usize> {
    let start = scroll.min(total.saturating_sub(visible));
    start..(start + visible).min(total)
}
/// A list that may not fit: mouse wheel, a visible scroll bar at the right edge that can be dragged, and its own
/// position per list (by where it sits on the page) while the page stays open. Returns the first row to draw.
pub(super) fn scroll_rows(ui: &Ui, v: &mut View, area: Rect, total: usize, visible: usize) -> usize { scroll_schritt(ui, v, area, total, visible, 3.0) }
/// The same with its own step per wheel notch (blocks of different height move one at a time).
pub(super) fn scroll_schritt(ui: &Ui, v: &mut View, area: Rect, total: usize, visible: usize, schritt: f32) -> usize {
    let key = (area.x as i32, area.y as i32);
    let max = total.saturating_sub(visible) as f32;
    let mut s = *v.scrolls.get(&key).unwrap_or(&v.scroll);
    let vorher = s.clamp(0.0, max).round() as usize;
    let rad = crate::controller::rollt(ui, area);
    if rad != 0.0 { s -= rad.signum() * schritt; }
    if max > 0.0 {
        let track = Rect::new(area.x + area.w - 9.0, area.y + 4.0, 6.0, area.h - 8.0);
        let th = (track.h * visible as f32 / total as f32).max(28.0);
        let greif = Rect::new(track.x - 8.0, track.y, track.w + 12.0, track.h);
        if is_mouse_button_down(MouseButton::Left) && (v.ziehen == Some(key) || (v.ziehen.is_none() && greif.contains(ui.mouse))) {
            v.ziehen = Some(key);
            s = (ui.mouse.y - track.y - th / 2.0) / (track.h - th).max(1.0) * max;
        }
        let ty = track.y + (track.h - th) * (s / max).clamp(0.0, 1.0);
        rrect(track.x, track.y, track.w, track.h, 3.0, alpha(Theme::text(), 0.07));
        rrect(track.x, ty, track.w, th, 3.0, alpha(Theme::text(), if v.ziehen == Some(key) { 0.55 } else { 0.32 }));
    }
    if !is_mouse_button_down(MouseButton::Left) { v.ziehen = None; }
    s = s.clamp(0.0, max).round();
    v.scrolls.insert(key, s);
    crate::controller::liste(ui, area, vorher, s as usize, total, visible);
    fenster(total, visible, s as usize).start
}

thread_local! { static INHALT_H: std::cell::RefCell<std::collections::HashMap<(i32, i32), f32>> = Default::default(); }
/// A panel whose content may be taller than it (Fabian 29.11.: every list scrolls when it does not fit, everywhere):
/// a scroll bar when needed, drawing clipped to `r`. Returns how far to move the content up; end with `bereich_ende`
/// and the lower edge of what was drawn.
pub(super) fn bereich(ui: &Ui, v: &mut View, r: Rect) -> f32 {
    let key = (r.x as i32, r.y as i32);
    let h = INHALT_H.with(|m| m.borrow().get(&key).copied()).unwrap_or(r.h);
    let s = scroll_schritt(ui, v, r, (h / 10.0).ceil() as usize, (r.h / 10.0) as usize, 6.0) as f32 * 10.0;
    crate::ui::clip_setzen(Some(r));
    s
}
/// The inside of a card_titled card, below its title band.
pub(super) fn innen(r: Rect) -> Rect { Rect::new(r.x, r.y + 36.0, r.w, r.h - 40.0) }
/// The end of a `bereich`: `unten` is the lower edge of the content as drawn (moved up by `s`).
pub(super) fn bereich_ende(r: Rect, s: f32, unten: f32) {
    INHALT_H.with(|m| m.borrow_mut().insert((r.x as i32, r.y as i32), unten + s - r.y + 8.0));
    crate::ui::clip_setzen(None);
}

pub(super) fn tabs(ui: &mut Ui, v: &mut View, items: &[&str]) {
    let mut x = x0() + 4.0;
    let pad = ui.pad.naechster_reiter(crate::controller::LT, crate::controller::RT, v.tab, items.len());
    for (i, t) in items.iter().enumerate() {
        let w = ui.measure_semi(t, 17.0) + 24.0;
        let r = Rect::new(x, seite_oben() - 44.0, w, 32.0);
        let h = ui.hover(r);
        if i == v.tab { rrect(r.x, r.y, r.w, r.h, 6.0, Theme::text()); } else { rrect(r.x, r.y, r.w, r.h, 6.0, if h { Theme::ueberlagerung() } else { Theme::knopf() }); }
        ui.text_semi(t, x + 12.0, r.y + 22.0, 17.0, if i == v.tab { Theme::grund() } else { Theme::text() });
        if (ui.hit(r) || pad == Some(i)) && v.tab != i { v.tab = i; v.scroll = 0.0; v.scrolls.clear(); v.changed_at = get_time() as f32; ui.play(crate::id("klick")); }
        x += w + 8.0;
    }
}

/// A stepper "‹ text ›": -1 or 1 when an arrow that leads somewhere is clicked.
pub(super) fn stufe(ui: &mut Ui, r: Rect, text: &str, zurueck: bool, vor: bool) -> Option<i32> {
    let mut out = None;
    for (an, x, zeichen, d) in [(zurueck, r.x, "‹", -1), (vor, r.x + r.w - 30.0, "›", 1)] {
        if an { if ui.button(Rect::new(x, r.y, 30.0, r.h), zeichen, false) { out = Some(d); } }
    }
    let g = (r.h * 0.58).min(16.0);
    ui.text_center(&ui.fit(text, g, r.w - 72.0), r.x + r.w / 2.0, r.y + r.h / 2.0 + g * 0.35, g, Theme::text());
    out
}

pub(super) fn kpi(ui: &Ui, r: Rect, label: &str, value: &str, sub: &str, edge: Color) {
    ui.card(r);
    // a fact on the ground: a line at its left, coloured when it carries a judgement
    if crate::ui::flach() { let an = [Theme::gut(), Theme::achtung(), Theme::problem()].contains(&edge); draw_rectangle(r.x, r.y + 10.0, if an { 3.0 } else { 1.0 }, r.h - 16.0, if an { edge } else { Theme::linie() }); }
    else { draw_rectangle(r.x + 12.0, r.y, r.w - 24.0, 3.0, Theme::marke(edge)); }
    ui.text_semi(label, r.x + 16.0, r.y + 28.0, 15.0, Theme::text2());
    if r.h < 90.0 { ui.title(value, r.x + 16.0, r.y + 58.0, 28.0, Theme::text()); return; } // compact: no sub line
    ui.title(value, r.x + 16.0, r.y + 62.0, 30.0, Theme::text());
    ui.text(sub, r.x + 16.0, r.y + 84.0, 15.0, Theme::gedaempft());
}

/// Expected development of the overall per season (entwicklung.rs ent_erwartung) as an arrow with the number.
pub(super) fn entwicklung_pfeil(ui: &Ui, x: f32, y: f32, d: f32) { entwicklung_pfeil_mit(ui, x, y, d, true) }
pub(super) fn entwicklung_pfeil_mit(ui: &Ui, x: f32, y: f32, d: f32, mit_zahl: bool) {
    let g = crate::mensch::arr("entwicklung_pesm", "anzeige.pfeil");
    let stufe = g.iter().filter(|x| d >= x.as_f64().unwrap_or(0.0) as f32).count();
    let col = [Theme::problem(), Theme::achtung(), Theme::gedaempft(), Theme::gut(), Theme::gut()][stufe.min(4)];
    let winkel = [90.0f32, 45.0, 0.0, -45.0, -90.0][stufe.min(4)].to_radians();
    let (dx, dy) = (winkel.cos(), winkel.sin());
    let (sx, sy, ex, ey) = (x - dx * 8.0, y - dy * 8.0, x + dx * 8.0, y + dy * 8.0);
    draw_line(sx, sy, ex, ey, 3.0, col);
    let (nx, ny) = (-dy, dx);
    draw_triangle(vec2(ex + dx * 5.0, ey + dy * 5.0), vec2(ex + nx * 5.0, ey + ny * 5.0), vec2(ex - nx * 5.0, ey - ny * 5.0), col);
    if !mit_zahl { return; }
    let zahl = format!("{d:+.1}");
    let zahl = if crate::inhalt::sprache() == crate::inhalt::Sprache::De { zahl.replace('.', ",") } else { zahl };
    ui.text(&crate::tf!("ui.ent.je_saison", zahl), x + 16.0, y + 5.0, 13.0, Theme::text2());
}

/// The icon beside an overall that today raises or lowers (`z` points, `Gesamt::tag`): one chevron up to ±2, two from ±3. What it
/// is made of stands on the number (`gesamt_tipp`).
pub(super) fn zuschlag_text(x: f32, y: f32, z: i32) {
    if z == 0 { return; }
    let (c, hoch) = if z > 0 { (Theme::gut(), true) } else { (Theme::problem(), false) };
    let (mx, my) = (x + 7.0, y - 6.0);
    draw_circle(mx, my, 9.0, alpha(c, 0.18));
    let n = if z.abs() >= 3 { 2 } else { 1 };
    for i in 0..n {
        let dy = if n == 2 { if i == 0 { -2.5 } else { 2.5 } } else { 0.0 } * if hoch { 1.0 } else { -1.0 };
        let (sp, fu) = if hoch { (my + dy - 3.5, my + dy + 1.5) } else { (my + dy + 3.5, my + dy - 1.5) };
        draw_line(mx - 4.5, fu, mx, sp, 2.0, c);
        draw_line(mx, sp, mx + 4.5, fu, 2.0, c);
    }
}
pub(crate) fn form_arrow(ui: &Ui, x: f32, y: f32, f: f32) {
    // the form arrow of the game, 0…4 (entwicklung.toml pfeil_grenzen): up from 3, down to 1
    let pf = crate::mensch::pfeil(f);
    let f = if pf >= 3 { 1.0 } else if pf <= 1 { -1.0 } else { 0.0 };
    let (c, s) = if f > 0.8 { (Theme::gut(), "▲") } else if f < -0.8 { (Theme::problem(), "▼") } else { (Theme::achtung(), "►") };
    let _ = s;
    if f > 0.8 { draw_triangle(vec2(x, y + 5.0), vec2(x + 12.0, y + 5.0), vec2(x + 6.0, y - 5.0), c); }
    else if f < -0.8 { draw_triangle(vec2(x, y - 5.0), vec2(x + 12.0, y - 5.0), vec2(x + 6.0, y + 5.0), c); }
    else { draw_triangle(vec2(x, y - 6.0), vec2(x, y + 6.0), vec2(x + 11.0, y), c); }
    let _ = ui;
}

/// A player's name as a link: the text the caller drew at (x, baseline y) in this size is underlined under the mouse,
/// a click opens the profile like the scorer lists do (Back returns). Called before a row's own click so the name wins.
pub fn name_link(ui: &mut Ui, v: &mut View, p: usize, s: &str, x: f32, y: f32, size: f32) {
    let (w, h) = (ui.measure(s, size), size * crate::ui::text_groesse());
    let r = Rect::new(x, y - h, w, h * 1.3);
    if ui.hover(r) { draw_line(x, y + 2.0, x + w, y + 2.0, 1.0, Theme::akzent()); }
    if ui.hit(r) { v.modal = Modal::Player(p); }
}
/// A club's colours: the coloured one of its home shirt (a crest's red frame or gold ring made Ipswich red and Leverkusen
/// yellow), for a white, grey or black shirt the crest's.
pub fn club_color(c: &Career, club: usize) -> (Color, Color) {
    let cl = c.world.club(club);
    let hemd = crate::trikots::von_team(cl.id).first().map(|k| k.farben);
    // (white and black clubs whose crest has no real colour either stay white and black: ui::buehnen_farbe)
    let farbe = hemd.and_then(|h| h[..2].iter().copied().find(|&f| farbig(f))).or_else(|| crate::ui::wappen_farben_von(cl.id).first().copied()).map(hex).or(hemd.map(|h| weiss(h[0])));
    (farbe.unwrap_or(hex(cl.c1)), hex(cl.c2))
}

fn weiss(f: u32) -> Color { hex(crate::trikots::weiss(f)) }
/// The two colours of player `p`: his club's, a neutral grey without a club (never ours).
pub fn spieler_farben(c: &Career, p: usize) -> (Color, Color) {
    let t = c.world.players[p].team;
    if t >= 0 { club_color(c, t as usize) } else { (hex(0x5b626b), hex(0x8d939b)) }
}
/// The shirt player `p` wears and its number: grey without a number (0) when he has no club.
pub(super) fn trikot_von(c: &Career, p: usize) -> (crate::ui::Hemd, u8) {
    let pl = &c.world.players[p];
    if pl.team >= 0 { return (trikot_farben(c, pl.team as usize, pl.pos == crate::id("GK")), pl.no); }
    let f = spieler_farben(c, p).1;
    (crate::ui::Hemd { farbe: f, aermel: f, muster: None }, 0)
}
/// A shirt number in a list; none is a dash.
pub(super) fn nr_text(no: u8) -> String { if no > 0 { no.to_string() } else { "–".into() } }
/// A club's shirt: the game's first kit with its pattern, else the club's colour; the keeper wears one far from it.
pub(super) fn trikot_farben(c: &Career, club: usize, torwart: bool) -> crate::ui::Hemd {
    let id = c.world.club(club).id;
    let (a, b) = crate::trikots::von_team(id).first().map(|k| (weiss(k.farben[0]), weiss(k.farben[1]))).unwrap_or_else(|| { let f = club_color(c, club).0; (f, f) });
    if !torwart {
        let stoff = crate::trikots::stoff_von(id);
        return crate::ui::Hemd { farbe: a, aermel: stoff.as_ref().map_or(b, |s| weiss(s.1)), muster: stoff.and_then(|s| s.0) };
    }
    let weit = |x: &Color| (x.r - a.r).abs() + (x.g - a.g).abs() + (x.b - a.b).abs();
    let t = [hex(0xe8c22f), hex(0x35b8d6)].into_iter().find(|x| weit(x) > 0.6).unwrap_or(hex(0x35b8d6));
    crate::ui::Hemd { farbe: t, aermel: t, muster: None }
}
/// A crest on a stage in `farbe`: on a light disc where it has nearly the stage's colour.
pub fn buehnen_wappen(ui: &Ui, x: f32, y: f32, r: f32, cl: &Club, farbe: Color) { seite_wappen(ui, x, y, r, cl, wappen_grund(farbe)) }
fn wappen_grund(farbe: Color) -> Color { if Theme::oled() { BLACK } else { crate::ui::buehnen_farbe(farbe) } }
/// Two clubs' colours for one stage. When they look alike the opponent shows another of his own colours: those of his home
/// shirt and crest first, then its white or black, his other kits last (a pink or turquoise one is hardly his colour).
pub fn paar_farben(c: &Career, h: usize, a: usize) -> (Color, Color) {
    let (x, y) = (club_color(c, h).0, club_color(c, a).0);
    let ausweich = |k: usize| -> Vec<Color> {
        let id = c.world.club(k).id;
        let kits = crate::trikots::von_team(id);
        let mut heim: Vec<u32> = kits.first().map_or(vec![], |t| t.farben[..2].to_vec());
        if let Some((m, a)) = crate::trikots::stoff_von(id) { heim.extend(m.iter().flat_map(|m| m.baender.iter().map(|b| b.2)).chain([a])); }
        heim.extend(crate::ui::wappen_farben_von(id));
        heim.extend(kits.first().map_or(vec![], |t| t.farben[2..].to_vec()));
        let andere = || kits.iter().skip(1).flat_map(|t| [t.farben[0], t.farben[1]]);
        let bunt = |f: &u32| farbig(*f);
        heim.iter().copied().filter(bunt).chain(heim.iter().copied().filter(|f| !bunt(f))).chain(andere().filter(bunt)).chain(andere().filter(|f| !bunt(f))).map(|f| kraeftig(weiss(f))).collect()
    };
    if a == c.own { (andere_farbe(y, x, || ausweich(h)), y) } else { (x, andere_farbe(x, y, || ausweich(a))) }
}
/// A navy or bottle green that is nearly black, light enough to be seen as blue or green on a stage.
fn kraeftig(c: Color) -> Color {
    let (mx, mn) = (c.r.max(c.g).max(c.b), c.r.min(c.g).min(c.b));
    if !crate::ui::hat_ton(c) || mx + mn >= 0.5 { return c; }
    crate::ui::with_light(c, 0.3, (0.65 * (mx + mn) / (mx - mn)).max(1.0))
}
/// The opponent's colour `y` beside `x`, or the first of `ausweich` that is clearly another one, at last slate.
fn andere_farbe(x: Color, y: Color, ausweich: impl Fn() -> Vec<Color>) -> Color {
    let nah = |a: Color, b: Color| (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs() < 0.5;
    // light colours keep their own edge on the stage, the others are darkened for white text and must differ after that too
    // white and black stand on the same dark stage
    let ohne_ton = |c: Color| !crate::ui::hat_ton(c) && (zu_hell(c) || crate::ui::schwarz(c));
    let gleich = |y: Color| nah(x, y) || ohne_ton(x) && ohne_ton(y) || !zu_hell(x) && !zu_hell(y) && nah(buehnen_farbe(x), buehnen_farbe(y));
    if !gleich(y) { return y; }
    ausweich().into_iter().find(|&f| !gleich(f)).unwrap_or(hex(0x46566a))
}
#[cfg(test)]
mod farb_t {
    use super::*;
    /// Every competition can be chosen, the continental ones outside Europe too (23.12.: Libertadores was in no list).
    #[test]
    fn jeder_wettbewerb_waehlbar() {
        let mut c = Career::new(crate::world::testwelt(2), 0, "Test"); // roh
        let mut lib = c.world.cups[0].clone();
        (lib.name, lib.key, lib.country, lib.kind) = ("CONMEBOL Libertadores".into(), "x".into(), String::new(), 0);
        c.world.cups.push(lib);
        let alle: Vec<usize> = wettbewerb_gruppen(&c).into_iter().flat_map(|g| g.1).collect();
        for i in (0..c.world.leagues.len()).chain((0..c.world.cups.len()).map(|i| 1000 + i)) { assert_eq!(alle.iter().filter(|&&x| x == i).count(), 1, "{i}"); }
    }
    /// The continental cups stand under their continent right after the own country, not in a group at the end of the
    /// country list (gianito9, Discord: only the European cups were found).
    #[test]
    fn kontinentalpokale_unter_ihrem_kontinent() {
        let mut c = Career::new(crate::world::testwelt(2), 0, "Test"); // roh
        c.world.cups.retain(|x| !x.country.is_empty() || x.kind > 0);
        let muster = c.world.cups[0].clone();
        let mut neu = |name: &str, key: &str, n: usize| { let mut x = muster.clone(); (x.name, x.key, x.country, x.kind) = (name.into(), key.into(), String::new(), 0); x.teams.truncate(n); c.world.cups.push(x); };
        for k in crate::cups::KONTINENTAL { neu(k.0, k.1, if k.1.ends_with("_CUP") { 2 } else { 32 }); } // roh
        neu("UEFA Super Cup", "", 2);
        let g = wettbewerb_gruppen(&c);
        let t = crate::inhalt::t;
        assert_eq!(g[2..8].iter().map(|x| (x.0.as_str(), x.1.len())).collect::<Vec<_>>(), [(t("ui.kontinent.AS"), 3), (t("ui.kontinent.AF"), 3), (t("ui.kontinent.NA"), 1), (t("ui.kontinent.SA"), 3), (t("ui.kontinent.OZ"), 1), (t("ui.menu.welt"), 1)]);
        assert!(g[0].1.iter().any(|&i| c.world.cups[i - 1000].name == "UEFA Super Cup") && g[1].1.contains(&c.league()));
        // the test world's leagues have no country and stand under "Others", but no continental cup does
        assert!(g.iter().filter(|x| x.0 == t("ui.wettbewerbe.weitere")).flat_map(|x| &x.1).all(|&i| i < 1000 || !c.world.cups[i - 1000].country.is_empty()));
        // opening the continent shows its first competition
        assert_eq!(wettbewerb_name(&c, wahl_umsetzen(&g, c.league(), 0, 4)), "CONCACAF Champions Cup");
    }
    /// The big world with every league but the own one on "watch only": the cups of all continents still run and can be chosen.
    #[test]
    fn kontinentalpokale_auch_mit_beobachteten_ligen() {
        let p = std::env::var("CALCIOM_WELT").map(std::path::PathBuf::from).unwrap_or_else(|_| crate::fl27::sider().join("livecpk/_FL26Megapack/common/etc/pesdb"));
        if !crate::fl27::echte_welt(&p) { return; }
        let mut w = crate::world::World::from_pesdb(&p, 5).unwrap();
        w.beobachten_setzen(&(1..w.leagues.len()).collect::<Vec<_>>());
        let own = w.leagues[0].teams[0];
        let c = Career::new(w, own, "Test"); // roh
        let g = wettbewerb_gruppen(&c);
        for (k, n) in [("AS", 3), ("AF", 2), ("NA", 1), ("SA", 2), ("OZ", 1)] {
            let name = crate::inhalt::t(&format!("ui.kontinent.{k}"));
            assert_eq!(g.iter().find(|x| x.0 == name).map_or(0, |x| x.1.len()), n, "{name}");
        }
    }
    /// The opponent keeps his colour unless it looks like ours; then one of his other kits, slate only without any.
    #[test]
    fn gegner_behaelt_seine_farbe() {
        let f = |x: u32, y: u32, aus: &[u32]| { let z = andere_farbe(hex(x), hex(y), || aus.iter().map(|&a| hex(a)).collect()); [z.r, z.g, z.b].map(|v| (v * 255.0).round() as u32).iter().fold(0, |s, v| s << 8 | v) };
        let slate = 0x46566a;
        assert_eq!(f(0xe80b2c, 0x004e99, &[]), 0x004e99, "red, blue");
        assert_eq!(f(0xf9e83b, 0xcb292e, &[]), 0xcb292e, "yellow, red");
        assert_eq!(f(0xf8c302, 0x169535, &[]), 0x169535, "gold, green: both dark on the stage, still different");
        assert_eq!(f(0xe80b2c, 0xba1b06, &[0xba1b06, 0x1b6c48]), 0x1b6c48, "red, red: the away kit");
        assert_eq!(f(0xe80b2c, 0xc60e1d, &[]), slate);
        assert_eq!(f(0x2a4aab, 0x004e99, &[0xed441f]), 0xed441f, "blue, blue");
        assert_eq!(f(0xf7f7f7, 0x151518, &[0xed2f7c]), 0xed2f7c, "white, black: one dark stage");
        assert_eq!(f(0xe80b2c, 0xf7f7f7, &[]), 0xf7f7f7, "red, white");
        let k = kraeftig(hex(0x212947));
        assert!(k.b > 0.4 && k.r < 0.2 && kraeftig(hex(0xe80b2c)) == hex(0xe80b2c), "navy shows as blue: {k:?}");
        assert!(farbig(0xacd3f4) && farbig(0x002062) && farbig(0x303574) && !farbig(0xd7d7d7) && !farbig(0x1c1c1c) && !farbig(0x1b191a));
        assert!(weiss(0xb8b8b8) == hex(0xf7f7f7) && weiss(0xacd3f4) == hex(0xacd3f4) && weiss(0x3c3c3c) == hex(0x3c3c3c));
    }
}
/// Without a club, and after the career: grey, no number, never our colours; the wage and the contract he once had are gone.
#[cfg(test)]
#[test]
fn vereinslos_neutral() {
    let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
    let p = c.squad()[3];
    let jahr = (crate::date::START_YEAR as u32 + c.world.players[p].contract_end + 1).to_string();
    c.world.players[p].no = 9;
    let (hemd, nr) = trikot_von(&c, p);
    assert!(nr == 9 && hemd.farbe == trikot_farben(&c, c.own, c.world.players[p].pos == "GK").farbe && spieler_farben(&c, p) == club_color(&c, c.own));
    assert!(c.vertrag_text(p) == jahr && c.lohn_text(p) != "–");
    for (team, text) in [(-1, crate::inhalt::t("ui.vgl.vereinslos")), (-2, "–")] {
        c.world.players[p].team = team;
        let (hemd, nr) = trikot_von(&c, p);
        let grau = |f: Color| f.r.max(f.g).max(f.b) - f.r.min(f.g).min(f.b) < 0.1;
        assert!(nr == 0 && grau(hemd.farbe) && hemd.farbe == hemd.aermel && hemd.muster.is_none() && grau(spieler_farben(&c, p).0));
        assert_eq!((c.vertrag_text(p).as_str(), c.lohn_text(p).as_str()), (text, "–"));
    }
    assert_eq!((nr_text(0).as_str(), nr_text(7).as_str()), ("–", "7"));
}
/// The stage of a match: each half in its club's colour with the crest at the outer edge, the centre circle on the seam.
/// `stadion`: the home ground shows through, when there is a picture of it. `szene`, per side: the crest stands large and pale behind
/// a player in 3D of this size (zentrale.rs, `szene_mass`). `blende`: how strong the crests are while one view changes to the other (else 1).
pub(super) fn paarung(ui: &Ui, c: &Career, r: Rect, h: usize, a: usize, stadion: bool, szene: [Option<f32>; 2], blende: f32) {
    let k = r.h / 330.0;
    let (fh, fa) = paar_farben(c, h, a);
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    buehne(Rect::new(r.x, r.y, r.w / 2.0, r.h), fh);
    buehne(Rect::new(cx, r.y, r.w / 2.0, r.h), fa);
    if stadion && ui.stadion_bild(r, c.world.clubs[h].id, &c.world.clubs[h].name) {
        for (x, f) in [(r.x, fh), (cx, fa)] { draw_rectangle(x, r.y, r.w / 2.0, r.h, alpha(if Theme::oled() { BLACK } else { crate::ui::buehnen_farbe(f) }, 0.8)); }
    }
    draw_rectangle(cx - 1.0, r.y, 2.0, cy - 152.0 * k - r.y, alpha(WHITE, 0.3));
    draw_rectangle(cx - 1.0, cy + 152.0 * k, 2.0, r.y + r.h - cy - 152.0 * k, alpha(WHITE, 0.3));
    crate::ui::ring(cx, cy, 152.0 * k, 2.5, 1.0, alpha(WHITE, 0.25));
    for (x, club, f) in [(r.x + 30.0 + 90.0 * k, h, fh), (r.x + r.w - 30.0 - 90.0 * k, a, fa)] {
        let cl = &c.world.clubs[club];
        if let Some(s) = szene[(club != h) as usize] {
            let hoch = super::zentrale::szene_mass(r.w / 2.0, k).1.0.y;
            ui.club_crest_verlauf(if club == h { r.x + 237.5 * k * s } else { r.x + r.w - 233.5 * k * s }, r.y + 165.5 * k, 152.5 * k, cl.id, hex(ui.wappen_farbe(cl.id).unwrap_or(cl.c1)), &cl.short, 0.4 * blende, crate::figur::wappen_verlauf(Rect::new(r.x, r.y - 13.0 * k * s, 0.0, hoch)));
        } else { seite_wappen_blass(ui, x, cy, 80.0 * k, cl, wappen_grund(f), blende); }
    }
}
/// First names and short name ("Bukayo", "Saka"; spielername.rs); without a first name before it the short name stands alone.
pub(super) fn namen_teilen(p: &Player) -> (String, String) { let k = p.kurz(); (p.name.trim().strip_suffix(k).unwrap_or("").trim_end().to_string(), k.to_string()) }
/// A player on a stage: cut out on the lower edge of `kasten` with his shirt small beside it (`links`: on its left),
/// without a photo the shirt alone in the face's place. Returns where the shirt ends.
pub(super) fn gesicht_mit_trikot(ui: &Ui, c: &Career, p: usize, kasten: Rect, links: bool) -> f32 {
    let pl = &c.world.players[p];
    let (hemd, nr) = trikot_von(c, p);
    let (k, g) = (kasten, kasten.h * 0.42);
    let tr = if ui.portraet(k, pl.id) { Rect::new(if links { k.x - g - 4.0 } else { k.x + k.w + 4.0 }, k.y + k.h - g - 14.0, g, g) } else { let g = k.w.min(k.h) - 20.0; Rect::new(k.x + (k.w - g) / 2.0, k.y + k.h - g - 12.0, g, g) };
    crate::ui::trikot_buehne(ui, tr, &hemd, nr, pl.kurz());
    if links { tr.x } else { tr.x + tr.w }
}
/// Players in 3D (figur.rs), each with the club whose shirt he wears and how far he is turned, in pictures `gr` (figur_bis):
/// all of them or None, then the page shows its photos. None without the switch, a club or a 3D face in the game, and while
/// one is still being read.
pub(super) fn figuren(ui: &Ui, c: &Career, wer: &[(usize, i32, f32)], gr: (Vec2, f32)) -> Option<Vec<Texture2D>> {
    if !wer.iter().all(|&(p, club, _)| in_3d(c, p, club)) { return None; }
    figuren_einzeln(ui, c, wer, gr).into_iter().collect()
}
/// Has he a 3D face in the person's game, a club to dress him, and is the switch on?
pub(crate) fn in_3d(c: &Career, p: usize, club: i32) -> bool { club >= 0 && c.feature("figur_3d") && crate::figur::hat(&crate::fl27::sider(), c.world.players[p].id) } // roh
/// A count with its word (`key`, for one `key`_eins); French has none in the singular too.
pub(crate) fn anzahl(key: &str, n: impl std::fmt::Display) -> String {
    let n = n.to_string();
    if n == "0" && crate::inhalt::sprache() == crate::inhalt::Sprache::Fr { crate::tf!(&format!("{key}_eins"), n) } else { crate::tf!(key, n) } // roh
}
pub(super) fn tore_vorlagen(tore: u16, vorlagen: u16) -> String { format!("{} · {}", anzahl("ui.duell.tore", tore), anzahl("ui.duell.vorlagen", vorlagen)) } // roh
/// The same, each on his own: None only for who is not there.
pub(super) fn figuren_einzeln(ui: &Ui, c: &Career, wer: &[(usize, i32, f32)], (gr, lang): (Vec2, f32)) -> Vec<Option<Texture2D>> {
    let mit: Vec<bool> = wer.iter().map(|&(p, club, _)| in_3d(c, p, club)).collect();
    let wer: Vec<_> = wer.iter().zip(&mit).filter(|x| *x.1).map(|(&(p, club, dreh), _)| { let pl = &c.world.players[p]; ((pl.id, c.world.clubs[club as usize].id, pl.pos == crate::id("GK")), dreh) }).collect();
    let px = |x: f32| (x * crate::ui::px_je_einheit()).round().max(1.0) as u32;
    let schatten = if Theme::dark() || Theme::oled() { 0.0 } else { 0.24 };
    let mut da = if wer.is_empty() { vec![] } else { crate::figur::gruppe(&crate::fl27::sider(), &wer, (px(gr.x), px(gr.y)), lang, ui.time, schatten) }.into_iter();
    mit.into_iter().map(|m| if m { da.next().flatten() } else { None }).collect()
}
pub(super) fn figur_zeichnen(bild: &Texture2D, r: Rect, a: f32) { draw_texture_ex(bild, r.x, r.y, alpha(WHITE, a), DrawTextureParams { dest_size: Some(r.size()), flip_y: true, ..Default::default() }); }
/// A figure that shows only within `b`.
pub(super) fn figur_im(bild: &Texture2D, r: Rect, b: Rect, a: f32) {
    crate::ui::clip_setzen(Some(b));
    figur_zeichnen(bild, r, a);
    crate::ui::clip_setzen(None);
}
/// The picture of a figure, for `figuren`: its size and its length. `h`: how high he would be from head to hips, which sets
/// the size of his head; `platz`: the height there is for him. The more of it, the more of his body shows, to the thighs at
/// most, and he always fades out at the lower edge (Fabian 29.12.). His head starts at 0.055 of `h`.
pub(super) fn figur_lang(b: f32, h: f32, platz: f32) -> (Vec2, f32) { let (h, platz) = (h.max(1.0), platz.max(1.0)); let l = (platz / h).min(crate::figur::LANG); (vec2(b, h * l), l) }
/// The same with room for the arms. Across he takes, measured and with some air: turned by 28 degrees 0.17 to 0.73, by -70
/// 0.14 to 0.75, by -14 FIGUR_14.
pub(super) fn figur_bis(h: f32, platz: f32) -> (Vec2, f32) { figur_lang(h * 860.0 / 936.0, h, platz) }
pub(super) const FIGUR_14: (f32, f32) = (0.05, 0.79);
/// Left edge of the chosen player's column, which runs down the whole page at the right.
pub(super) fn blick_x() -> f32 { breite() - 330.0 }
/// The head of that column `dr`: strength, position and age above the face, the shirt small beside it, the name below, on
/// a stage in `farbe`. Returns the stage.
pub(super) fn spieler_buehne(ui: &Ui, c: &Career, p: usize, dr: Rect, farbe: Color, staerke: &str) -> Rect {
    let pl = &c.world.players[p];
    let k = Rect::new(dr.x, dr.y, dr.w, (dr.h * 0.3).clamp(208.0, 286.0));
    let e = k.h / 286.0;
    let boden = crate::ui::buehne(k, farbe);
    ui.rahmen(k);
    // the name on a darker strip, whose upper edge carries the photo
    let fuss = k.y + k.h - 54.0 * e;
    crate::ui::clip_setzen(Some(k));
    crate::ui::ring(k.x + k.w / 2.0 + 14.0, k.y + 134.0 * e, 118.0 * e, 2.0, 1.0, alpha(WHITE, 0.2));
    crate::ui::clip_setzen(None);
    gesicht_mit_trikot(ui, c, p, Rect::new(k.x + 38.0, k.y + 50.0 * e, 180.0, fuss - k.y - 50.0 * e), false);
    draw_rectangle(k.x, fuss, k.w, boden - fuss, alpha(BLACK, 0.3));
    ui.title(staerke, k.x + 14.0, k.y + 52.0 * e, 58.0 * e * if staerke.chars().count() > 3 { 0.72 } else { 1.0 }, WHITE);
    // position, number, age; country; playing style
    let rechts = k.x + k.w - 14.0;
    let pt = pos_de(&pl.pos);
    let no = if pl.no > 0 && pl.team >= 0 { format!(" · #{}", pl.no) } else { String::new() }; // roh
    let kopf = format!("{}{no}", crate::tf!("ui.wort.alter_kurz", pl.age)); // roh
    ui.text_right(&kopf, rechts, k.y + 24.0, 14.0, WHITE);
    let pb = ui.measure_semi(pt, 13.0) + 12.0;
    let px = rechts - ui.measure(&kopf, 14.0) - 8.0 - pb;
    rrect(px, k.y + 10.0, pb, 19.0, 4.0, lesbar(Theme::teil(&pl.pos), WHITE, 3.0));
    ui.text_semi(pt, px + 6.0, k.y + 24.0, 13.0, WHITE);
    let land = crate::nationen::name_anzeige(&c.world, pl.nat);
    ui.text_right(&ui.fit(&land, 14.0, 130.0), rechts, k.y + 43.0, 14.0, alpha(WHITE, 0.88));
    // the whole name on one line, as large as it fits
    let g = (34.0 * e * (k.w - 32.0) / ui.measure_kursiv(&pl.name, 34.0 * e).max(1.0)).min(34.0 * e);
    ui.kursiv(&pl.name, k.x + (k.w - ui.measure_kursiv(&pl.name, g)) / 2.0, k.y + k.h - 22.0 * e, g, WHITE);
    k
}
/// The head of a window about one player: a strip in his club's colour with his face at the left, the name and a line below.
pub(super) fn fenster_buehne(ui: &Ui, c: &Career, p: usize, r: Rect, zeile: &str) {
    let pl = &c.world.players[p];
    let boden = crate::ui::buehne(r, spieler_farben(c, p).0);
    let x = gesicht_mit_trikot(ui, c, p, Rect::new(r.x + 14.0, r.y + 8.0, r.h, boden - r.y - 8.0), false) + 18.0;
    let w = r.x + r.w - 16.0 - x;
    let s = (32.0 * w / ui.measure_kursiv(&pl.name, 32.0).max(1.0)).min(32.0);
    ui.kursiv(&pl.name, x, r.y + r.h / 2.0 + 2.0, s, WHITE);
    let pt = pos_de(&pl.pos);
    let pb = ui.measure_semi(pt, 13.0) + 12.0;
    rrect(x, r.y + r.h / 2.0 + 13.0, pb, 19.0, 4.0, lesbar(Theme::teil(&pl.pos), WHITE, 3.0));
    ui.text_semi(pt, x + 6.0, r.y + r.h / 2.0 + 27.0, 13.0, WHITE);
    ui.text_passend(zeile, x + pb + 8.0, r.y + r.h / 2.0 + 28.0, 15.0, w - pb - 8.0, 1, alpha(WHITE, 0.88));
}
/// The ground of a list row on a page: hover, the hairline below and the colour of the position at its left; `an` marks
/// the chosen row.
pub(super) fn zeilen_grund(ui: &mut Ui, r: Rect, pos: &str, an: bool) {
    if an { draw_rectangle(r.x, r.y, r.w, r.h, alpha(Theme::akzent(), 0.14)); } else if ui.hover(r) { draw_rectangle(r.x, r.y, r.w, r.h, Theme::ueberlagerung()); }
    draw_rectangle(r.x, r.y + r.h - 1.0, r.w, 1.0, Theme::linie());
    if !pos.is_empty() { draw_rectangle(r.x, r.y, 4.0, r.h, Theme::teil(pos)); }
}
/// Such a row with the player's face, position and name (a link to his profile); the page writes the rest from x 300 on.
pub(super) fn spieler_zeile_kopf(ui: &mut Ui, v: &mut View, c: &Career, p: usize, r: Rect) {
    let pl = &c.world.players[p];
    zeilen_grund(ui, r, &pl.pos, false);
    let my = r.y + r.h / 2.0;
    ui.player_photo(r.x + 28.0, my, (r.h * 0.41).min(17.0), pl.id, &pl.name);
    ui.pos_tag(r.x + 52.0, my, pos_de(&pl.pos));
    ui.text_passend(&pl.name, r.x + 98.0, my + 6.0, 17.0, 190.0, 1, Theme::text());
    name_link(ui, v, p, &ui.fit(&pl.name, 17.0, 190.0), r.x + 98.0, my + 6.0, 17.0);
}
/// The second colour of a comparison: blue, gold when the club's own is blue.
pub(super) fn gegenfarbe() -> Color {
    let (b, a) = (lesbar(hex(0x4aa8ee), Theme::flaeche(), 4.0), Theme::akzent());
    if (a.b - b.b).abs() + (a.r - b.r).abs() + (a.g - b.g).abs() < 0.75 { lesbar(Theme::gold(), Theme::flaeche(), 4.0) } else { b }
}

pub(super) fn player_row_head(ui: &Ui, x: f32, y: f32, cols: &[(&str, f32)]) {
    for (t, cx) in cols { ui.text_semi(t, x + cx, y, 14.0, Theme::gedaempft()); }
}

/// A sort key: numbers sort high to low, text A to Z, on the first click.
#[derive(PartialEq, PartialOrd)]
pub(super) enum Sk { N(f32), S(String) }

/// Header of a sortable list: a click on a column sorts by it, the next click flips the order.
pub(super) fn sort_head(ui: &mut Ui, v: &mut View, liste: u8, x: f32, y: f32, cols: &[(&str, f32)]) {
    let akt = v.sortierung.get(&liste).copied();
    for (i, (t, cx)) in cols.iter().enumerate() {
        if t.is_empty() { continue; }
        let an = akt.map(|a| a.0) == Some(i);
        // a long title gets smaller instead of running into the next column (with room for the arrow when it sorts)
        let platz = cols.get(i + 1).map_or(f32::MAX, |n| n.1 - cx - if an { 18.0 } else { 4.0 });
        let g = (14.0 * platz / ui.measure_semi(t, 14.0)).clamp(9.0, 14.0);
        let w = ui.measure_semi(t, g);
        let r = Rect::new(x + cx - 4.0, y - 16.0, (w + 22.0).min(platz + if an { 18.0 } else { 4.0 }), 22.0);
        if ui.hover(r) { rrect(r.x, r.y, r.w, r.h, 4.0, Theme::ueberlagerung()); }
        ui.text_semi(t, x + cx, y, g, if an { Theme::akzent() } else { Theme::gedaempft() });
        if an {
            let (ax, ay, auf) = (x + cx + w + 9.0, y - 5.0, akt.map_or(false, |a| a.1));
            if auf { draw_triangle(vec2(ax - 5.0, ay + 3.0), vec2(ax + 5.0, ay + 3.0), vec2(ax, ay - 4.0), Theme::akzent()); }
            else { draw_triangle(vec2(ax - 5.0, ay - 3.0), vec2(ax + 5.0, ay - 3.0), vec2(ax, ay + 4.0), Theme::akzent()); }
        }
        if ui.hit(r) {
            match akt { Some((c, f)) if c == i => { if f { v.sortierung.remove(&liste); } else { v.sortierung.insert(liste, (i, true)); } }
                _ => { v.sortierung.insert(liste, (i, false)); } }
            v.scrolls.clear();
        }
    }
}

/// Sorts a list of players by the column chosen in its header (no choice: the list keeps its order).
pub(super) fn sortieren(v: &View, liste: u8, sq: &mut Vec<usize>, key: impl Fn(usize, usize) -> Sk) {
    let Some(&(col, flip)) = v.sortierung.get(&liste) else { return };
    let mut k: Vec<(Sk, usize)> = sq.iter().map(|&p| (key(p, col), p)).collect();
    k.sort_by(|a, b| {
        let o = a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal);
        let o = if matches!(a.0, Sk::N(_)) { o.reverse() } else { o };
        if flip { o.reverse() } else { o }
    });
    *sq = k.into_iter().map(|x| x.1).collect();
}

/// The one cell for a player's overall: a pill once known, else the scouts' range; the mouse says what it is made of or why it is a range.
pub(super) fn strength_cell(ui: &Ui, c: &Career, p: usize, cx: f32, cy: f32) { staerke_schmal(ui, c, p, cx, cy, 38.0) }
/// The same for a pill `w` wide in a narrow column: a range keeps the pill's right edge and grows to the left.
pub fn staerke_schmal(ui: &Ui, c: &Career, p: usize, cx: f32, cy: f32, w: f32) { staerke_zelle(ui, c.anzeige_range(p), cx, cy, w, || c.gesamt_hinweis(p)) }
/// The cell for `wert`, an overall or its range (Career::anzeige_range or platz_zeigen), and what the mouse says about it.
pub fn staerke_zelle(ui: &Ui, wert: (f32, f32), cx: f32, cy: f32, w: f32, tipp: impl FnOnce() -> String) {
    let t = crate::scouting::spanne_text(wert);
    let mitte = (wert.0 + wert.1) / 2.0;
    if wert.0.round() == wert.1.round() {
        ui.pill(cx, cy, mitte, w);
        if ui.info(Rect::new(cx - w / 2.0, cy - 11.0, w, 22.0)) { *ui.tooltip.borrow_mut() = Some(tipp()); }
        return;
    }
    let schmal = w < 38.0;
    let (g, b) = if schmal { (15.0, 44.0) } else { (20.0, 60.0) };
    let b = if crate::ui::flach() { ui.measure_title(&t, g) } else { b };
    // the flat pill is only its number, about 22 wide
    let rechts = if crate::ui::flach() { 11.0 } else { w / 2.0 };
    let x = if schmal { cx + rechts - b } else { cx - b / 2.0 };
    let col = Theme::wert_spanne(wert);
    if crate::ui::flach() {
        ui.title(&t, x, cy + g * 0.375, g, lesbar(col, Theme::grund(), 3.0));
    } else {
        rrect(x, cy - 11.0, b, 22.0, 11.0, alpha(col, 0.25));
        rrect_line(x, cy - 11.0, b, 22.0, 11.0, col);
        ui.text_center(&t, x + b / 2.0, cy + 6.0, if schmal { 13.0 } else { 15.0 }, Theme::text());
    }
    if ui.info(Rect::new(x, cy - 11.0, b, 22.0)) { *ui.tooltip.borrow_mut() = Some(tipp()); }
}
/// Over an overall drawn at `r`: what it is made of, or why it is a range.
pub fn gesamt_tipp(ui: &Ui, c: &Career, p: usize, r: Rect) { if ui.info(r) { *ui.tooltip.borrow_mut() = Some(c.gesamt_hinweis(p)); } }

// ================================================================ Übersicht
pub(super) fn form_squares(ui: &Ui, x: f32, y: f32, form: &[char]) { form_squares_blass(ui, x, y, form, 1.0); }
pub(super) fn form_squares_blass(ui: &Ui, x: f32, y: f32, form: &[char], a: f32) {
    for (j, ch) in form.iter().enumerate() {
        let col = match ch { 'S' => Theme::gut(), 'N' => Theme::problem(), _ => Theme::gedaempft() };
        rrect(x + j as f32 * 26.0, y, 22.0, 22.0, 5.0, alpha(col, col.a * a));
        // the letters are kept German in the save (S/U/N); the screen shows them in the interface language
        let zeichen = crate::inhalt::t(&format!("ui.form.{ch}"));
        ui.text_center(if zeichen.is_empty() { "?" } else { zeichen }, x + j as f32 * 26.0 + 11.0, y + 16.0, 14.0, alpha(WHITE, a)); // roh
    }
}

/// A speech-bubble card with an avatar (guide §3.5).
pub(super) fn bubble(ui: &mut Ui, r: Rect, who: &str, role: &str, text: &str) {
    ui.card(r);
    ui.avatar(r.x + 36.0, r.y + 36.0, 22.0, who);
    ui.text_semi(who, r.x + 68.0, r.y + 32.0, 18.0, Theme::text());
    ui.text(role, r.x + 68.0, r.y + 50.0, 14.0, Theme::text2());
    let b = Rect::new(r.x + 16.0, r.y + 66.0, r.w - 32.0, r.h - 80.0);
    rrect(b.x, b.y, b.w, b.h, 14.0, if Theme::dark() { Theme::erhoehung() } else { Theme::verein_weich() });
    draw_triangle(vec2(b.x + 20.0, b.y), vec2(b.x + 34.0, b.y), vec2(b.x + 24.0, b.y - 10.0), if Theme::dark() { Theme::erhoehung() } else { Theme::verein_weich() });
    let mut y = b.y + 24.0;
    for l in ui.wrap(text, 16.0, b.w - 28.0) { if y > b.y + b.h - 6.0 { break; } ui.text(&l, b.x + 14.0, y, 16.0, Theme::text()); y += 21.0; }
}

/// Übersicht = Spieltag-Board (guide §2, §7): next match big, short table, today's tasks, co-trainer hint.
/// The local hour (0–23), asked once every ten minutes (the clock of the PC, for the greeting).
pub(super) fn ortsstunde() -> Option<u32> {
    static S: std::sync::Mutex<Option<(f64, Option<u32>)>> = std::sync::Mutex::new(None);
    let jetzt = get_time();
    let mut g = S.lock().unwrap();
    if let Some((t, h)) = *g { if jetzt - t < 600.0 { return h; } }
    let u = crate::fl27::uhrzeit();
    let h = u.split(':').next().and_then(|x| x.trim().parse::<u32>().ok()).map(|h| if u.to_uppercase().contains("PM") && h < 12 { h + 12 } else if u.to_uppercase().contains("AM") && h == 12 { 0 } else { h }); // roh
    *g = Some((jetzt, h));
    h
}
// ================================================================ Kader (Porträt-Raster) and Kabine
pub(super) fn mood_words(m: f32) -> &'static str {
    if m >= 70.0 { crate::inhalt::t("ui.pages.bester_laune") } else if m >= 55.0 { crate::inhalt::t("ui.wort.zufrieden") } else if m >= 40.0 { crate::inhalt::t("ui.wort.durchwachsen") } else { crate::inhalt::t("ui.wort.unzufrieden") }
}

// ================================================================ Aufstellung
/// The mean grade of a player's last five matches, if he played any.
pub fn form5_pub(pl: &crate::world::Player) -> Option<f32> { form5(pl) }
pub(super) fn form5(pl: &crate::world::Player) -> Option<f32> {
    let l: Vec<f32> = pl.last.iter().rev().take(5).copied().collect();
    (!l.is_empty()).then(|| l.iter().sum::<f32>() / l.len() as f32)
}

/// The colour of a scout's verdict (Konzept 4.3): sign now … do not sign.
pub fn urteil_farbe(u: usize) -> Color { [hex(0x1E9E5A), Theme::gut(), hex(0x8BC34A), Theme::achtung(), Theme::akzent(), Theme::problem()][u.min(5)] }

// ---------------------------------------------------------------- choice of country and competition (Fabian 22.11.)
/// The competitions grouped by country: Europe first, then the own country, the cups of the other continents and of the
/// world, then the other countries by name; in a country its leagues by tier, then its cups (index 1000 + cup).
pub fn wettbewerb_gruppen(c: &Career) -> Vec<(String, Vec<usize>)> {
    let land_von = |i: usize| -> String { if i >= 1000 { let cu = &c.world.cups[i - 1000]; if !cu.country.is_empty() { cu.country.clone() } else { c.world.leagues.iter().find(|l| l.key == cu.key).map(|l| l.land.clone()).unwrap_or_default() } } else { c.world.leagues[i].land.clone() } };
    let own_country = c.world.leagues[c.liga_vorgabe()].land.clone();
    let mut laender: Vec<String> = c.world.leagues.iter().map(|l| l.land.clone()).collect();
    laender.push(String::new()); // cups of no country and no continent
    laender.sort(); laender.dedup();
    laender.sort_by_cached_key(|x| (x != &own_country, x.is_empty(), crate::world::falten(&crate::nationen::anzeige(x))));
    // the text key of the continent a cup belongs to; a supercup of no country is UEFA's
    let kontinent = |x: &crate::cups::Cup| match crate::cups::KONTINENTAL.iter().find(|k| k.1 == x.key).map(|k| k.3) {
        Some("AFC") => "ui.kontinent.AS", Some("CAF") => "ui.kontinent.AF", Some("CONCACAF") => "ui.kontinent.NA", // roh
        Some("CONMEBOL") => "ui.kontinent.SA", Some("OFC") => "ui.kontinent.OZ", Some(_) => "ui.menu.welt", // roh
        None if (1..=3).contains(&x.kind) || x.country.is_empty() && x.key.is_empty() && x.ist_supercup() => "ui.wettbewerbe.europa",
        None => "",
    };
    let von = |k: &str| (crate::inhalt::t(k).to_string(), c.world.cups.iter().enumerate().filter(|(_, x)| kontinent(x) == k).map(|(i, _)| 1000 + i).collect::<Vec<_>>());
    let mut out = vec![von("ui.wettbewerbe.europa")];
    for (n, land) in laender.iter().enumerate() {
        if n == 1 { out.extend(["ui.kontinent.AS", "ui.kontinent.AF", "ui.kontinent.NA", "ui.kontinent.SA", "ui.kontinent.OZ", "ui.menu.welt"].map(von)); }
        let mut v: Vec<usize> = (0..c.world.leagues.len()).filter(|&l| &c.world.leagues[l].land == land).collect();
        v.sort_by_key(|&l| (c.world.leagues[l].stufe, l));
        v.extend(c.world.cups.iter().enumerate().filter(|(i, x)| kontinent(x).is_empty() && &land_von(1000 + i) == land).map(|(i, _)| 1000 + i));
        out.push((if land.is_empty() { crate::inhalt::t("ui.wettbewerbe.weitere").to_string() } else { crate::nationen::anzeige(land) }, v));
    }
    out.retain(|g| !g.1.is_empty());
    out
}
/// Leagues only (no cups), grouped by country like the competition pages, those `ok` allows.
pub fn ligen_gruppen(c: &Career, ok: impl Fn(usize) -> bool) -> Vec<(String, Vec<usize>)> {
    wettbewerb_gruppen(c).into_iter().map(|(n, v)| (n, v.into_iter().filter(|&i| i < 1000 && ok(i)).collect::<Vec<_>>())).filter(|g| !g.1.is_empty()).collect()
}
fn wettbewerb_name(c: &Career, i: usize) -> String { if i >= 1000 { c.world.cups.get(i - 1000).map(|x| x.name.clone()).unwrap_or_default() } else { c.world.leagues[i].anzeige() } }
/// The two fields (country, competition) in `r` for the chosen competition `l`.
pub fn wettbewerb_felder(c: &Career, gruppen: &[(String, Vec<usize>)], l: usize, r: Rect) -> Vec<Auswahl> {
    // nothing chosen (a scout working worldwide): both fields stay empty
    let gw = gruppen.iter().position(|x| x.1.contains(&l));
    let g = gw.unwrap_or(0);
    let w = (r.w - 10.0) / 2.0;
    vec![
        Auswahl { r: Rect::new(r.x, r.y, w * 0.85, r.h), titel: crate::inhalt::t("ui.wettbewerbe.land").into(), items: gruppen.iter().map(|x| x.0.clone()).collect(), sel: gw.unwrap_or(usize::MAX) },
        Auswahl { r: Rect::new(r.x + w * 0.85 + 10.0, r.y, w * 1.15, r.h), titel: crate::inhalt::t("ui.wettbewerbe.wettbewerb").into(), items: gruppen[g].1.iter().map(|&i| wettbewerb_name(c, i)).collect(), sel: gruppen[g].1.iter().position(|&x| x == l).unwrap_or(0) },
    ]
}
/// The clubs of a competition (index 1000 + cup) that have a page.
pub fn wettbewerb_vereine(c: &Career, i: usize) -> Vec<usize> {
    let teams = if i >= 1000 { c.world.cups.get(i - 1000).map(|x| &x.teams) } else { c.world.leagues.get(i).map(|x| &x.teams) };
    teams.map(|x| x.iter().copied().filter(|&t| t < c.world.clubs.len()).collect()).unwrap_or_default()
}
/// The competition after a choice: a new country opens its first competition, a competition is taken as it is.
pub fn wahl_umsetzen(gruppen: &[(String, Vec<usize>)], l: usize, feld: usize, i: usize) -> usize {
    if feld == 0 { gruppen.get(i).and_then(|g| g.1.first().copied()).unwrap_or(l) } else {
        let g = gruppen.iter().position(|x| x.1.contains(&l)).unwrap_or(0);
        gruppen[g].1.get(i).copied().unwrap_or(l)
    }
}
/// A choice field with a list that opens below it.
pub struct Auswahl { pub r: Rect, pub titel: String, pub items: Vec<String>, pub sel: usize }
/// The open list: a search row on top, then up to 14 entries; wide enough that names are not cut (Fabian 23.11.).
fn auswahl_liste(a: &Auswahl) -> Rect {
    let h = (a.items.len().min(14) as f32) * 28.0 + 8.0 + 32.0;
    // a field near the lower edge opens upwards
    let y = if a.r.y + a.r.h + 4.0 + h > hoehe() && a.r.y - 4.0 - h >= 0.0 { a.r.y - 4.0 - h } else { a.r.y + a.r.h + 4.0 };
    Rect::new(a.r.x.min(crate::ui::breite() - a.r.w.max(340.0) - 8.0), y, a.r.w.max(340.0), h)
}
/// The entries matching the search (all without one), upper case and accents aside.
pub fn treffer(items: &[String], q: &str) -> Vec<usize> { let q = crate::world::falten(q.trim()); (0..items.len()).filter(|&i| crate::world::falten(&items[i]).contains(&q)).collect() }
#[test]
fn treffer_ohne_akzente() {
    let l = ["Österreich", "Côte d'Ivoire", "Ελλάδα", "Romania", "Oman"].map(String::from);
    assert_eq!((treffer(&l, "oster"), treffer(&l, "COTE"), treffer(&l, "ελλαδα"), treffer(&l, "ΕΛΛΆΔΑ")), (vec![0], vec![1], vec![2], vec![2]));
    assert_eq!((treffer(&l, " oman"), treffer(&l, "xyz"), treffer(&l, "").len()), (vec![3, 4], vec![], 5));
}
/// Before anything else on the page (the list lies over the page and takes the click first): a chosen entry, the open
/// field toggled, a click outside closes.
pub fn auswahl_vorher(ui: &mut Ui, v: &mut View, felder: &[Auswahl]) -> Option<(usize, usize)> {
    if let Some(f) = v.auswahl {
        if let Some(a) = felder.get(f) {
            let lr = auswahl_liste(a);
            ui.fokus_nur(lr);
            if is_key_pressed(KeyCode::Escape) { v.auswahl = None; v.auswahl_suche.clear(); ui.fokus_zurueck(a.r); return None; }
            // typing filters the list
            if ui.tippen(&mut v.auswahl_suche, 40) { v.auswahl_scroll = 0; }
            ui.tippt_leise();
            let treffer = treffer(&a.items, &v.auswahl_suche);
            let n = treffer.len();
            if is_key_pressed(KeyCode::Enter) && n > 0 { v.auswahl = None; let i = treffer[0]; v.auswahl_suche.clear(); ui.fokus_zurueck(a.r); return Some((f, i)); }
            let (vor, rad) = (v.auswahl_scroll, crate::controller::rollt(ui, lr));
            if rad != 0.0 { v.auswahl_scroll = (v.auswahl_scroll as i32 - rad.signum() as i32).clamp(0, n.saturating_sub(14) as i32) as usize; }
            // its rows are 28 high under the search row
            crate::controller::liste(ui, lr, vor, v.auswahl_scroll, n, ((lr.h / 28.0) as usize).min(14));
            for (k, &i) in treffer.iter().skip(v.auswahl_scroll).take(14).enumerate() {
                if ui.hit(Rect::new(lr.x + 4.0, lr.y + 36.0 + k as f32 * 28.0, lr.w - 8.0, 26.0)) { v.auswahl = None; v.auswahl_suche.clear(); ui.fokus_zurueck(a.r); return Some((f, i)); }
            }
            ui.fokus_liste_voll();
            if ui.clicked && lr.contains(ui.mouse) { ui.clicked = false; }
            // a click on another field of the row opens that one at once
            if ui.clicked && !a.r.contains(ui.mouse) { v.auswahl = None; ui.clicked = felder.iter().any(|x| x.r.contains(ui.mouse)); }
        }
    }
    for (k, a) in felder.iter().enumerate() {
        if ui.hit(a.r) { v.auswahl = if v.auswahl == Some(k) { None } else { Some(k) }; v.auswahl_scroll = felder[k].sel.saturating_sub(5); v.auswahl_suche.clear(); }
    }
    None
}
/// At the end of the page: the fields and the open list on top.
pub fn auswahl_zeichnen(ui: &mut Ui, v: &View, felder: &[Auswahl]) { auswahl_zeichnen_mit(ui, v, felder, &|_, _, _, _, _| (0.0, 0.0)) }
/// Draws what an entry has besides its name: field, entry, its row, whether the row is in the open list. Returns the room
/// it took on the left and on the right.
pub type Zusatz<'a> = &'a dyn Fn(&mut Ui, usize, usize, Rect, bool) -> (f32, f32);
pub fn auswahl_zeichnen_mit(ui: &mut Ui, v: &View, felder: &[Auswahl], zusatz: Zusatz) {
    for (k, a) in felder.iter().enumerate() {
        rrect(a.r.x, a.r.y, a.r.w, a.r.h, 8.0, Theme::flaeche());
        rrect_line(a.r.x, a.r.y, a.r.w, a.r.h, 8.0, if v.auswahl == Some(k) { Theme::akzent() } else { Theme::linie() });
        ui.text(&a.titel.to_uppercase(), a.r.x + 10.0, a.r.y + 12.0, 10.0, Theme::gedaempft());
        let w = a.items.get(a.sel).cloned().unwrap_or_default();
        let (dx, _) = if w.is_empty() { (0.0, 0.0) } else { zusatz(ui, k, a.sel, Rect::new(a.r.x + 2.0, a.r.y + a.r.h - 26.0, a.r.w - 28.0, 26.0), false) };
        ui.text_semi(&ui.fit(&w, 14.0, a.r.w - 34.0 - dx), a.r.x + 10.0 + dx, a.r.y + a.r.h - if a.titel.is_empty() { a.r.h / 2.0 - 5.0 } else { 8.0 }, 14.0, Theme::text());
        // a small arrow (the font has no triangle glyph)
        let (ax, ay) = (a.r.x + a.r.w - 16.0, a.r.y + a.r.h / 2.0);
        if v.auswahl == Some(k) { draw_triangle(vec2(ax - 5.0, ay + 3.0), vec2(ax + 5.0, ay + 3.0), vec2(ax, ay - 3.0), Theme::text2()); } else { draw_triangle(vec2(ax - 5.0, ay - 3.0), vec2(ax + 5.0, ay - 3.0), vec2(ax, ay + 3.0), Theme::text2()); }
    }
    liste_zeichnen(ui, v, felder, zusatz);
}
/// Only the open list of the fields (for fields the page draws in its own way, e.g. the role line of a line-up card).
pub(super) fn liste_zeichnen(ui: &mut Ui, v: &View, felder: &[Auswahl], zusatz: Zusatz) {
    if let Some((f, a)) = v.auswahl.and_then(|f| Some((f, felder.get(f)?))) {
        let lr = auswahl_liste(a);
        ui.rahmen(lr); // its texts belong to the list, not to the card under it
        rrect(lr.x - 2.0, lr.y - 2.0, lr.w + 4.0, lr.h + 4.0, 10.0, Theme::schatten());
        rrect(lr.x, lr.y, lr.w, lr.h, 8.0, Theme::flaeche());
        rrect_line(lr.x, lr.y, lr.w, lr.h, 8.0, Theme::linie());
        // the search row
        let sr = Rect::new(lr.x + 6.0, lr.y + 6.0, lr.w - 12.0, 24.0);
        rrect(sr.x, sr.y, sr.w, sr.h, 6.0, Theme::erhoehung());
        if v.auswahl_suche.is_empty() { ui.text(crate::inhalt::t("ui.wettbewerbe.suchen"), sr.x + 8.0, sr.y + 17.0, 14.0, Theme::gedaempft()); } else { ui.text(&format!("{}|", v.auswahl_suche), sr.x + 8.0, sr.y + 17.0, 14.0, Theme::text()); }
        let treffer = treffer(&a.items, &v.auswahl_suche);
        for (k, &i) in treffer.iter().skip(v.auswahl_scroll).take(14).enumerate() {
            let rr = Rect::new(lr.x + 4.0, lr.y + 36.0 + k as f32 * 28.0, lr.w - 8.0, 26.0);
            if i == a.sel { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, alpha(Theme::akzent(), 0.16)); } else if rr.contains(ui.mouse) { rrect(rr.x, rr.y, rr.w, rr.h, 4.0, Theme::erhoehung()); }
            let (dx, rechts) = zusatz(ui, f, i, rr, true);
            let (z, g, _) = ui.einzeilig(&a.items[i], 14.0, rr.w - 16.0 - dx - rechts);
            ui.text(&z, rr.x + 8.0 + dx, rr.y + 18.0, g, if i == a.sel { Theme::akzent() } else { Theme::text() });
        }
    }
}

/// The player a message is from or about (talks, contracts, injuries, offers), for its photo.
pub(super) fn msg_spieler(c: &Career, m: &Msg) -> Option<usize> {
    let p = match &m.action {
        Action::TransferOffer { pid, .. } | Action::Complaint { pid } | Action::Expiring { pid } | Action::Report { pid } | Action::Graduate { pid } => Some(*pid),
        Action::Wahl { .. } if amt_spricht(m) => None,
        Action::Wahl { bezug, .. } => bezug.first().copied(),
        _ => c.squad().into_iter().find(|&p| { let n = &c.world.players[p].name; !n.is_empty() && (m.title.contains(n.as_str()) || &m.from == n) }),
    };
    p.filter(|&p| p < c.world.players.len())
}
/// The look of a competition (Fabian 22.11.: like the real leagues): colours and pattern from wettbewerbslook.toml by key,
/// by kind for Europe (1 CL, 2 EL, 3 Conference), else the country's flag colours.
pub struct Look { pub c1: Color, pub c2: Color, pub akzent: Color, pub akzent_lesbar: Color, pub text: Color, pub text2: Color, pub muster: String, pub seite: Option<Seite>, /** Font file (schriften.rs). */ pub schrift: Option<&'static str>, /** The entry's own values for the TV graphics (tvlook.rs), Null without. */ pub tv: &'static serde_json::Value }
/// The whole page in a competition's colours (wettbewerbslook.toml grund, flaeche, verlauf, tabelle); None: banner only.
#[derive(Clone)]
pub struct Seite { pub farben: [Color; 2], pub verlauf: [Color; 2], pub zeilen: [Color; 2], pub eigen: Color, pub schraeg: bool, pub kugeln: bool }
impl Seite {
    /// A row's ground: the own club's highlight, else the two row colours in turn.
    pub fn zeile(&self, i: usize, eigen: bool) -> Color { if eigen { self.eigen } else { self.zeilen[i % 2] } }
}
/// The look of the competition a fixture belongs to (league, cup or European competition).
pub fn wo_look(c: &Career, wo: Wo) -> Look {
    match wo {
        Wo::Liga(l) => { let lg = &c.world.leagues[l]; wettbewerb_look(c, &lg.key, 9, &lg.land) }
        Wo::Pokal(k) => {
            let cu = &c.world.cups[k];
            let land = if cu.country.is_empty() { c.world.leagues.iter().find(|x| x.key == cu.key).map(|x| x.land.clone()).unwrap_or_default() } else { cu.country.clone() };
            wettbewerb_look(c, pokal_farbschluessel(cu), cu.kind, &land)
        }
    }
}
/// The entry of a cup in wettbewerbslook.toml [pokal] beside its country's: by role, not by name (packs and languages
/// name the cups differently).
fn pokal_farbschluessel(cu: &crate::cups::Cup) -> &str {
    match &cu.lauf {
        Some(l) if l.ligapokal && cu.country == "England" => "england_ligapokal", // roh
        Some(l) if l.trophy && cu.country == "England" => "england_trophy", // roh
        // the UEFA Super Cup has neither key nor country (sperren.rs)
        _ if cu.kind == 0 && cu.key.is_empty() && cu.country.is_empty() => "uefa_supercup", // roh
        _ => &cu.key,
    }
}
/// The colour of the chosen competition for the page's head band on the tables and rankings (Fabian 23.11.).
pub fn liga_farbe(v: &View, c: &Career) -> u32 {
    let l = v.table_league.unwrap_or(c.liga_vorgabe());
    let lk = wo_look(c, if l >= 1000 && l - 1000 < c.world.cups.len() { Wo::Pokal(l - 1000) } else { Wo::Liga(l.min(c.world.leagues.len() - 1)) });
    let k = |x: f32| ((x * 255.0).round() as u32).min(255);
    (k(lk.c1.r) << 16) | (k(lk.c1.g) << 8) | k(lk.c1.b)
}
pub fn wettbewerb_look(c: &Career, key: &str, kind: u8, land: &str) -> Look {
    let farbe = |v: &serde_json::Value| u32::from_str_radix(v.as_str().unwrap_or("").trim_start_matches('#'), 16).ok();
    let aus = |w: &serde_json::Value| -> Option<(u32, u32, u32, String)> { Some((farbe(&w["farbe1"])?, farbe(&w["farbe2"])?, farbe(&w["akzent"])?, w["muster"].as_str().unwrap_or("keins").to_string())) };
    let art = match kind { 1 => Some(crate::id("cl")), 2 => Some(crate::id("el")), 3 => Some(crate::id("uecl")), _ => None };
    // a cup's own entry, else its country's
    let pokal_w = (kind == 0).then(|| crate::regeln::wert_oder("wettbewerbslook", "pokal").and_then(|l| l.get(key).or_else(|| l.get(land)))).flatten();
    let pokal = pokal_w.and_then(aus);
    let eintrag = pokal.or_else(|| art.and_then(|a| crate::regeln::wert_oder("wettbewerbslook", &format!("art.{a}")).and_then(aus)))
        .or_else(|| crate::regeln::wert_oder("wettbewerbslook", "liga").and_then(|l| l.get(key)).and_then(aus))
        .or_else(|| crate::regeln::wert_oder("wettbewerbslook", "land").and_then(|l| l.get(land)).and_then(|v| { let a = v.as_array()?; let (x, y) = (farbe(&a[0])?, farbe(&a[1])?); Some((x, y, y, crate::id("keins").to_string())) }));
    let (c1, c2, ak, muster) = eintrag.unwrap_or((0x1e293b, 0x334155, 0x94a3b8, crate::id("keins").to_string()));
    let (c1, c2, ak) = (hex(c1), hex(c2), hex(ak));
    // the page's own colours: each field of the entry, else derived from the competition's colours
    let w = if kind == 0 { pokal_w } else if let Some(a) = art { crate::regeln::wert_oder("wettbewerbslook", &format!("art.{a}")) } else { None }
        .or_else(|| crate::regeln::wert_oder("wettbewerbslook", "liga").and_then(|l| l.get(key))).unwrap_or(&serde_json::Value::Null);
    let mix = |a: Color, b: u32, t: f32| { let b = hex(b); Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, 1.0) };
    let f1 = |k: &str, sonst: Color| farbe(&w[k]).map_or(sonst, hex);
    let f2 = |k: &str, sonst: [Color; 2]| match (farbe(&w[k][0]), farbe(&w[k][1])) { (Some(a), Some(b)) => [hex(a), hex(b)], _ => sonst };
    let zeilen = f2("zeilen", [mix(c1, 0x1c1c22, 0.80), mix(c1, 0x34343c, 0.72)]); // roh
    // the own row: the first of the competition's colours that stands out from the rows and is not plain white
    let eigen = [c2, ak, c1].into_iter().find(|e| crate::ui::kontrast(*e, zeilen[1]) > 1.5 && crate::ui::kontrast(*e, WHITE) > 1.3).unwrap_or(mix(zeilen[1], 0xffffff, 0.25));
    let seite = Some(Seite { farben: [f1("grund", mix(c1, 0x000000, 0.88)), f1("flaeche", mix(c1, 0x08080c, 0.80))], verlauf: f2("verlauf", [c1, c2]), zeilen, eigen: f1("eigen", eigen), schraeg: w["form"].as_str() == Some("schraeg"), kugeln: w["tabelle"].as_str() != Some("bilanz") }); // roh
    let text = crate::ui::on(c1);
    // a cup without a font of its own takes the one of its country's first league
    let erste = || c.world.leagues.iter().filter(|l| kind == 0 && !land.is_empty() && l.land == land).min_by_key(|l| if l.stufe == 0 { 99 } else { l.stufe });
    let schrift = w["schrift"].as_str().or_else(|| crate::regeln::wert_oder("wettbewerbslook", "liga")?.get(&erste()?.key)?["schrift"].as_str()).filter(|s| !s.is_empty() && *s != "Barlow"); // roh
    Look { c1, c2, akzent: ak, akzent_lesbar: crate::ui::lesbar(ak, Theme::flaeche(), 3.0), text, text2: alpha(text, 0.8), muster, seite, schrift, tv: &w["tv"] } // roh
}
/// The colours of the "per competition" theme (Fabian 24.11.): (head band, accent). A dark neutral first colour (the
/// Europa League's black) gives way to a colourful accent; a pale accent (the Bundesliga's white) to the first colour.
pub fn thema_farben(lk: &Look) -> (u32, u32) {
    // colourful: clearly saturated and not near-black (the Premier League's deep purple counts, the Europa League's black not)
    let bunt = |c: Color| { let (mx, mn) = (c.r.max(c.g).max(c.b), c.r.min(c.g).min(c.b)); mx > 0.12 && (mx - mn) / mx > 0.35 };
    let u = |c: Color| { let k = |x: f32| ((x * 255.0).round() as u32).min(255); (k(c.r) << 16) | (k(c.g) << 8) | k(c.b) };
    let kopf = if bunt(lk.c1) || !bunt(lk.akzent) { lk.c1 } else { lk.akzent };
    // one colour for head and accent: the competition's own (Fabian 24.11.: Premier League purple, not its neon green)
    (u(kopf), u(kopf))
}
/// A five-pointed star (the Champions League pattern).
pub(crate) fn stern(x: f32, y: f32, r: f32, col: Color) {
    let p = |k: usize, rr: f32| { let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0; vec2(x + rr * a.cos(), y + rr * a.sin()) };
    for k in 0..10 { draw_triangle(vec2(x, y), p(k, if k % 2 == 0 { r } else { r * 0.42 }), p(k + 1, if (k + 1) % 2 == 0 { r } else { r * 0.42 }), col); }
}
/// A competition's colours for what is drawn next; give the returned ones to `seite_setzen` after a single card.
pub fn look_an(lk: &Look) -> Option<crate::ui::Stil> {
    let Some(s) = &lk.seite else { return crate::ui::seite_stil() };
    crate::ui::seite_setzen(Some(crate::ui::Stil { farben: s.farben, verlauf: s.verlauf, zeilen: s.zeilen, eigen: s.eigen, akzent: lk.akzent, schraeg: s.schraeg, schrift: lk.schrift }))
}
/// The competition of today's own match, played or not (Fabian 01.12.: the office may wear its look on a match day).
pub fn spieltag_wo(c: &Career) -> Option<Wo> {
    if c.fired { return None; }
    c.today_match().map(|t| t.0).or_else(|| c.own_fixtures().into_iter().find(|x| x.1.day == c.world.day).map(|x| x.0))
}
/// The competition of a stored name ("Champions League · …"), if the world still has it.
pub fn wo_von_name(c: &Career, name: &str) -> Option<Wo> {
    let n = name.split(" · ").next().unwrap_or(name); // roh
    c.world.leagues.iter().position(|l| l.name == n).map(Wo::Liga).or_else(|| c.world.cups.iter().position(|k| k.name == n).map(Wo::Pokal))
}
/// A stripe in a competition's colours at the left of a row.
pub fn wo_streifen(c: &Career, wo: Wo, x: f32, y: f32, h: f32) {
    let lk = wo_look(c, wo);
    let v = lk.seite.map_or([lk.c1, lk.c2], |s| s.verlauf);
    let f = if crate::ui::kontrast(v[0], Theme::flaeche()) >= 1.4 { v } else { [v[1], v[0]] };
    draw_rectangle(x, y, 4.0, h, f[0]);
    draw_rectangle(x + 4.0, y, 2.0, h, f[1]);
}
/// Puts the page into the competition's colours until the page is drawn (reset in draw_page).
pub fn seite_an(lk: &mut Look) {
    let Some(s) = &lk.seite else { return };
    lk.akzent_lesbar = crate::ui::lesbar(lk.akzent, s.farben[1], 4.5);
    look_an(lk);
    // the switch between the pages of the tab is drawn before the page and stays free
    let oben = KOPF_H + if SCHALTER.with(|s| s.get()) { 50.0 } else { 0.0 };
    draw_rectangle(leiste_breite(), oben, breite() - leiste_breite(), hoehe() - oben, Theme::grund());
}
/// A crest on a competition page: a light disc behind it when its main colour would vanish on the dark card.
pub fn seite_wappen(ui: &Ui, x: f32, y: f32, r: f32, cl: &Club, grund: Color) { seite_wappen_blass(ui, x, y, r, cl, grund, 1.0); }
fn seite_wappen_blass(ui: &Ui, x: f32, y: f32, r: f32, cl: &Club, grund: Color, a: f32) {
    let col = hex(ui.wappen_farbe(cl.id).unwrap_or(cl.c1));
    // a crest without a colour is black or white: a middle grey shows both
    if ui.wappen_farbe(cl.id).is_none() { draw_poly(x, y, 72, r * 1.12, 0.0, alpha(hex(0x83838f), a)); } else if crate::ui::kontrast(col, grund) < 2.0 { draw_poly(x, y, 72, r * 1.12, 0.0, alpha(crate::ui::on(grund), 0.92 * a)); }
    ui.club_crest_blass(x, y, r, cl.id, col, &cl.short, a);
}
/// The matchdays of a league: a match belongs to the round that is the later of its two clubs' next ones.
pub fn spieltage(fx: &[Fixture]) -> Vec<Vec<Fixture>> {
    let mut fx = fx.to_vec();
    fx.sort_by_key(|f| (f.day, f.zeit));
    let mut n: std::collections::HashMap<usize, usize> = Default::default();
    let mut out: Vec<Vec<Fixture>> = vec![];
    for f in fx {
        let k = n.get(&f.h).copied().unwrap_or(0).max(n.get(&f.a).copied().unwrap_or(0));
        n.insert(f.h, k + 1); n.insert(f.a, k + 1);
        if out.len() <= k { out.resize(k + 1, vec![]); }
        out[k].push(f);
    }
    out
}
/// The banner over a competition page: gradient in its colours, its pattern, the logo on a light disc and the name.
/// Returns the x where text after the name may start.
pub fn wettbewerb_banner(ui: &mut Ui, r: Rect, lk: &Look, cid: Option<u16>, name: &str) -> f32 { banner_mit(ui, r, lk, cid, name, 0.30, 0.5) }
/// The same for a narrow picture: share of the width for the slanted plate and for the name.
pub fn banner_mit(ui: &Ui, r: Rect, lk: &Look, cid: Option<u16>, name: &str, schild: f32, anteil: f32) -> f32 {
    if let Some(s) = lk.seite.as_ref().filter(|s| s.schraeg) {
        // TV look: a light name plate with a slanted edge, the rest in the league's colour
        let k = r.x + r.w * schild;
        draw_rectangle(r.x, r.y, r.w, r.h, s.verlauf[1]);
        draw_rectangle(r.x, r.y, k - r.x, r.h, s.verlauf[0]);
        draw_triangle(vec2(k, r.y), vec2(k + r.h * 0.6, r.y), vec2(k, r.y + r.h), s.verlauf[0]);
        let mut tx = r.x + 16.0;
        if cid.is_some() && ui.wettbewerb_logo(r.x + 30.0, r.y + r.h / 2.0, 17.0, cid) { tx = r.x + 58.0; }
        // a long name gets smaller (down to 20) before it is cut
        let (nm, g) = (name.to_uppercase(), 26.0);
        let g = (g * (k - tx - 10.0) / ui.measure_title(&nm, g).max(1.0)).clamp(20.0, g);
        let nm = ui.fit_title(&nm, g, k - tx - 10.0);
        ui.title(&nm, tx, r.y + r.h / 2.0 + 8.0 + g / 13.0, g, crate::ui::on(s.verlauf[0]));
        return k + r.h * 0.6;
    }
    if let Some(s) = &lk.seite { gradient_h(r.x, r.y, r.w, r.h, s.verlauf[0], s.verlauf[1]); } else {
        rrect(r.x, r.y, r.w, r.h, 10.0, lk.c1);
        gradient_h(r.x + r.w * 0.35, r.y, r.w * 0.65 - 10.0, r.h, alpha(lk.c2, 0.0), alpha(lk.c2, 0.9));
    }
    match lk.muster.as_str() {
        "sterne" => { for k in 0..14 { let fx = ((k * 7919) % 100) as f32 / 100.0; let fy = ((k * 104729) % 100) as f32 / 100.0; stern(r.x + r.w * (0.45 + 0.53 * fx), r.y + 6.0 + (r.h - 12.0) * fy, 3.0 + (k % 3) as f32 * 1.6, alpha(lk.akzent, 0.55)); } }
        "streifen" => { for k in 0..8 { let x0 = r.x + r.w * 0.55 + k as f32 * 26.0; if x0 + 34.0 > r.x + r.w { break; } draw_triangle(vec2(x0, r.y + r.h), vec2(x0 + 12.0, r.y + r.h), vec2(x0 + 34.0, r.y), alpha(lk.akzent, 0.18)); draw_triangle(vec2(x0, r.y + r.h), vec2(x0 + 34.0, r.y), vec2(x0 + 22.0, r.y), alpha(lk.akzent, 0.18)); } }
        _ => {}
    }
    draw_rectangle(r.x + 10.0, r.y + r.h - 3.0, r.w - 20.0, 3.0, lk.akzent);
    let mut tx = r.x + 16.0;
    // the disc only with a logo on it: without one it would lie under the name
    if cid.is_some() && ui.wettbewerb_logo(r.x + 30.0, r.y + r.h / 2.0, 15.0, cid) {
        draw_circle(r.x + 30.0, r.y + r.h / 2.0, 19.0, alpha(WHITE, 0.92));
        if ui.wettbewerb_logo(r.x + 30.0, r.y + r.h / 2.0, 15.0, cid) { tx = r.x + 58.0; }
    }
    let nm = ui.fit_title(name, 26.0, r.w * anteil);
    ui.title(&nm, tx, r.y + r.h / 2.0 + 10.0, 26.0, lk.text);
    tx + ui.measure_title(&nm, 26.0)
}

/// How long a page (and tab) took to draw last time, in seconds (Fabian 26.11.: a page that freezes for a moment shows
/// "Loading …" first). Key: page and tab.
pub static SEITENZEIT: std::sync::Mutex<Vec<((u16, usize), f32)>> = std::sync::Mutex::new(Vec::new());
/// From this many seconds on a page or a day step counts as slow and gets the loading hint first.
pub const LANGSAM_S: f32 = 0.3;
pub fn seitenzeit(k: (u16, usize)) -> f32 { SEITENZEIT.lock().map(|v| v.iter().find(|x| x.0 == k).map_or(0.0, |x| x.1)).unwrap_or(0.0) }
pub fn seitenzeit_merken(k: (u16, usize), s: f32) { if let Ok(mut v) = SEITENZEIT.lock() { v.retain(|x| x.0 != k); v.push((k, s)); } }
/// Day-step durations in ms for the diagnosis page (Paket 6).
pub static TAGESZEIT: std::sync::Mutex<Vec<f32>> = std::sync::Mutex::new(Vec::new());

pub(super) fn zeilen(ui: &mut Ui, r: Rect, items: &[(String, String)], start: f32) { zeilen_hoch(ui, r, items, start, 28.0) }
/// The same with the row height given: pages with room take higher rows.
pub(super) fn zeilen_hoch(ui: &mut Ui, r: Rect, items: &[(String, String)], start: f32, zh: f32) {
    let g = if zh > 30.0 { 18.0 } else { 16.0 };
    for (k, (a, b)) in items.iter().enumerate() {
        let yy = r.y + start + k as f32 * zh;
        if yy > r.y + r.h - 12.0 { break; }
        ui.text(&ui.fit(a, g, r.w - 40.0 - ui.measure(b, g).max(r.w * 0.05)), r.x + 14.0, yy, g, Theme::text());
        ui.text_right(b, r.x + r.w - 14.0, yy, g, Theme::text2());
        if crate::ui::flach() { draw_rectangle(r.x + 14.0, yy + zh * 0.34, r.w - 28.0, 1.0, Theme::linie()); }
    }
}
pub(super) fn links_rechts() -> (Rect, Rect) { (Rect::new(x0() + 4.0, seite_oben(), cbreite() * 0.5 - 6.0, hoehe() - seite_oben() - 16.0), Rect::new(x0() + cbreite() * 0.5 + 10.0, seite_oben(), cbreite() * 0.5 - 6.0, hoehe() - seite_oben() - 16.0)) }

pub fn stufe_wort(o: f32) -> String { (if o >= 82.0 { crate::inhalt::t("stufe.staerke.5") } else if o >= 77.0 { crate::inhalt::t("stufe.staerke.4") } else if o >= 72.0 { crate::inhalt::t("stufe.staerke.3") } else if o >= 66.0 { crate::inhalt::t("stufe.staerke.2") } else { crate::inhalt::t("ui.seiten.ausbaufaehig") }).to_string() }

/// Liga in Zahlen (Teil 3): scorers, assists, grades and, per club, clean sheets and fair play (yellow cards of the squad),
/// each card led by its leader in one sentence.
/// A number with two decimals as the language writes it (German with a comma).
pub(super) fn dez2(x: f32) -> String { let z = format!("{x:.2}"); if crate::inhalt::sprache() == crate::inhalt::Sprache::De { z.replace('.', ",") } else { z } }

/// The club colour, readable as text and lines on the current background.
pub(super) fn farbe_lesbar(f: Color) -> Color { crate::ui::lesbar(f, Theme::flaeche(), 3.0) }
#[cfg(test)]
mod zurueck_tests {
    use super::*;
    /// Fabian 26.12.: from club A to club B and back again: club, tab and league come back, forward too.
    #[test]
    fn zurueck_merkt_verein_und_reiter() {
        let c = Career::new(crate::world::testwelt(3), 2, "Test"); // roh
        let mut v = View::new();
        let (a, b) = (5, c.world.clubs.iter().position(|x| x.league != c.world.clubs[5].league).unwrap());
        assert!(v.verein_setzen(&c, a, 0));
        v.tab = 6;
        assert!(v.verein_setzen(&c, b, 0) && !v.verein_setzen(&c, b, 0));
        assert!(!v.verein_setzen(&c, crate::pokalregeln::AMA, 0), "an amateur club has no page");
        assert!(v.ort_tauschen(false));
        assert_eq!((v.page, v.tab, v.sel_club, v.vereine_liga), (Page::Vereine, 6, Some(a), Some(c.world.clubs[a].league)));
        assert!(v.ort_tauschen(true));
        assert_eq!((v.tab, v.sel_club), (0, Some(b)));
        assert!(v.ort_tauschen(false) && v.ort_tauschen(false) && !v.ort_tauschen(false));
        assert_eq!(v.page, Page::Zentrale);
    }
}
