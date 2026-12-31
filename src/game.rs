// The career around the world simulation: day steps, training, transfers and negotiations, scouting,
// academy, board, press, inbox, finances and the manager's own career. Numbers: see MECHANICS.md.
use crate::date;
use crate::fl27;
use crate::world::*;
use serde::{Deserialize, Serialize};

pub fn units_t() -> [&'static str; 6] { [crate::inhalt::t("en.einheit.frei"), crate::inhalt::t("en.einheit.regeneration"), crate::inhalt::t("en.einheit.leicht"), crate::inhalt::t("en.einheit.normal"), crate::inhalt::t("en.einheit.taktik"), crate::inhalt::t("en.einheit.intensiv")] }
/// per training day: (fitness change, injury factor, development factor, familiarity)
/// from training.json: free_day, focus Regeneration, intensity leicht/normal/hart, focus Taktik (weekly cost spread over 6 days)
pub fn unit_effect(u: u8) -> (f32, f32, f32, f32) {
    match u {
        0 => (0.5, 0.0, 0.99, -0.07),
        1 => (1.8 + 2.0 / 6.0, 0.4, 0.97, 0.5 / 6.0),
        2 => (1.0 - 1.0 / 6.0, 0.5, 0.94, 0.7 / 6.0),
        3 => (-4.0 / 6.0, 1.0, 1.0, 1.0 / 6.0),
        4 => (0.2 - 3.5 / 6.0, 0.8, 1.0, 5.0 / 6.0),
        _ => (-1.2 - 12.0 / 6.0, 2.5, 1.07, 1.1 / 6.0),
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub enum Action {
    None,
    TransferOffer { pid: usize, club: usize, fee: f64 },
    Complaint { pid: usize },
    JobOffer { club: usize, wage: f64 },
    Graduate { pid: usize },
    Expiring { pid: usize },
    Report { pid: usize },
    /// A choice with options (key, words): conversations, conflicts, discipline (mensch::wahl).
    Wahl { art: String, bezug: Vec<usize>, optionen: Vec<(String, String)> },
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Msg {
    /// The clubs a message is about (a transfer: from, to), for the context column and the links.
    #[serde(default)]
    pub vereine: Vec<usize>,
    /// Stable number of the message (the phone names messages by it, never by their place in the list).
    #[serde(default)]
    pub id: u64,
    pub day: u32,
    pub season: u32,
    pub cat: u8,
    pub from: String,
    pub title: String,
    pub body: String,
    pub read: bool,
    pub action: Action,
    pub done: bool,
    /// Case rating (Paket 3m): 0 Info, 1 Soll, 2 Muss; level 0 background … 3 flash; deadline (abs day); thread key.
    #[serde(default)]
    pub pflicht: u8,
    #[serde(default)]
    pub stufe: u8,
    #[serde(default)]
    pub frist: u32,
    #[serde(default)]
    pub faden: String,
    /// Kind of the message for its layout (postkarten.rs Art::id) and the players it is about.
    #[serde(default)]
    pub art: String,
    #[serde(default)]
    pub spieler: Vec<usize>,
    /// A picture card for the message (postkarten.rs): „entwicklung“ (players with their change in `werte`), „ehrung“.
    #[serde(default)]
    pub karte: String,
    #[serde(default)]
    pub werte: Vec<f32>,
    /// Collected from several players (sammeln.rs).
    #[serde(default)]
    pub sammel: Option<crate::sammeln::Sammel>,
    /// The day (abs) of the match a milestone comes from; the message itself comes the morning after.
    #[serde(default)]
    pub spieltag: Option<u32>,
    /// Where a scout's message comes from (auftraege.rs AUS_AUFTRAG …), 0 unknown.
    #[serde(default)]
    pub herkunft: u8,
}
impl Msg {
    /// Its origin in words, None for older saves and all other messages.
    pub fn herkunft_text(&self) -> Option<&'static str> { (self.herkunft > 0).then(|| crate::inhalt::t(&format!("ui.scout.herkunft.{}", self.herkunft))) }
    /// The family of a choice ("leihe" of "leihe:12:…"), None for other actions.
    pub fn action_art(&self) -> Option<&str> { if let Action::Wahl { art, .. } = &self.action { art.split(':').next() } else { None } }
}
pub fn cats_t() -> [&'static str; 7] { [crate::inhalt::t("menu.posteingang.reiter.6"), crate::inhalt::t("menu.posteingang.reiter.7"), crate::inhalt::t("bereich.transfers"), crate::inhalt::t("bereich.finanzen"), crate::inhalt::t("zentrale.k.medien"), crate::inhalt::t("klima.praesidium"), crate::inhalt::t("profil.teil.8")] }

/// Plan B: from `minute` on, when the score is `wenn` (0 behind, 1 not ahead, 2 ahead), play with `mentalitaet` (−1/0/1).
#[derive(Serialize, Deserialize, Clone)]
pub struct PlanB { pub an: bool, pub minute: u8, pub wenn: u8, pub mentalitaet: i8 }
impl Default for PlanB { fn default() -> Self { PlanB { an: false, minute: 70, wenn: 0, mentalitaet: 1 } } }

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Anbahnung { pub p: usize, pub von: usize, pub nach: usize, pub preis: f64, pub grund: String, pub fertig: u32, #[serde(default)] pub stufe: u8,
    /// The day of the move when it is agreed for a later window (kivorab.rs); 0: as soon as the talks are done.
    #[serde(default)] pub ab: u32 }

#[derive(Serialize, Deserialize, Clone)]
pub struct News {
    pub day: u32,
    pub season: u32,
    pub paper: String,
    /// The outlet of the web blog (medien.toml [[webblog]] id); empty in old saves (then by the paper).
    #[serde(default)]
    pub medium: String,
    pub head: String,
    pub text: String,
    /// Collected from several players (sammeln.rs).
    #[serde(default)]
    pub sammel: Option<crate::sammeln::Sammel>,
    /// The club it is about when the headline does not name it.
    #[serde(default)]
    pub verein: Option<usize>,
    /// A move between clubs (Discord 04.12.: the Transfers filter of the media page went by German words only and
    /// stayed empty in English); old saves fall back to the words.
    #[serde(default)]
    pub transfer: bool,
}
impl News {
    /// Whether the article is about this club, by its number or its name in the headline.
    pub fn betrifft(&self, verein: usize, name: &str) -> bool { self.verein == Some(verein) || self.head.contains(name) }
}
pub const PAPERS: [&str; 5] = ["Tribünenblatt", "Abendkurier", "Flutlicht-Zeitung", "Morgenecho", "Sportbote am Sonntag"]; // roh

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub enum NegState { Waiting, Counter, Accepted, Rejected }

fn verein_unbekannt() -> i32 { i32::MIN }
impl Neg {
    /// Our move: an open talk with an answer on the table and no offer of ours waiting for theirs (liegt_bis).
    pub fn am_zug(&self) -> bool { self.state == NegState::Counter && self.stage < 2 && self.liegt_bis == 0 }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Neg {
    pub pid: usize,
    pub renew: bool,
    pub stage: u8, // 0 club, 1 player, 2 done
    pub round: u8,
    pub ask: f64,
    pub fee: f64,
    pub counter: f64,
    pub wage: f64,
    pub need: f64,
    pub years: u32,
    pub state: NegState,
    pub reply_day: u32,
    pub ends: u32,
    pub text: String,
    /// The round model of the current phase (club, then player; verhandlung.rs).
    #[serde(default)]
    pub ph: Option<crate::verhandlung::Phase>,
    #[serde(default)]
    pub ton: u8,
    #[serde(default)]
    pub handlung: u8,
    /// The next offer is the last one (take it or leave it).
    #[serde(default)]
    pub letzt: bool,
    /// The offer lies on the table until this abs day (negotiation pace, Fabian 23.11.); 0 = nothing pending.
    #[serde(default)]
    pub liegt_bis: u32,
    /// Deadline day runs by the hour: the answer comes once `Career::dl_stunde` reaches this (0 = with the next hour).
    #[serde(default)]
    pub liegt_stunde: u8,
    /// The player's club when the talks began: if he moves elsewhere meanwhile, the talks end (Fabian 24.11.).
    #[serde(default = "verein_unbekannt")]
    pub verein: i32,
    /// Talks about a pre-contract: no fee, the move happens at the season's change (termine.rs).
    #[serde(default)]
    pub vorvertrag: bool,
    /// The argument brought with the next offer (berater.rs ARGUMENTE, 0 none) and those used already.
    #[serde(default)]
    pub argument: u8,
    #[serde(default)]
    pub argumente: Vec<u8>,
    /// The question „what matters most to him?“ was asked in this talk (Konzept 2.6: costs patience, brings a hint).
    #[serde(default)]
    pub gefragt: bool,
    /// More fee for the agent, a smaller wage for the player (Konzept 2.7); refused by a family adviser.
    #[serde(default)]
    pub tausch: bool,
    /// One of our players offered to the selling club as part of the fee (player exchange, Reddit 15.12.).
    #[serde(default)]
    pub mit: Option<usize>,
    /// In `geplant`: the player in exchange is still ours and moves with the deal. Saves from before 23.12. lack it: there
    /// he left at the signing.
    #[serde(default)]
    pub mit_offen: bool,
    /// A swap in answer to a bid for our player `mit` (tauschangebot.rs): that bid, 0 in all other talks. `fee` is then the
    /// money on top, negative when they pay.
    #[serde(default)]
    pub gebot: f64,
    /// Open drama: 0 none, 1 medical, 2 last-minute demand, 3 rival; until abs day haken_bis.
    #[serde(default)]
    pub haken: u8,
    #[serde(default)]
    pub haken_bis: u32,
    #[serde(default)]
    pub abschlag: f64,
    #[serde(default)]
    pub med: bool,
    #[serde(default)]
    pub gate: bool,
    /// A sale of an own player to `kaeufer` (values are negated in the round model: runden.py adapter).
    #[serde(default)]
    pub verkauf: bool,
    #[serde(default)]
    pub kaeufer: usize,
    /// The clauses offered (klauseln.rs): release, bonuses, raise for the player; sell-on and buy-back in a sale.
    #[serde(default)]
    pub kl: crate::klauseln::Wahl,
    /// Key of the last proposal: sending the same again gives the same answer and changes nothing.
    #[serde(default)]
    pub gesendet: String,
    /// Times the person asked for more time (at most 2, 2 days each).
    #[serde(default)]
    pub zeit: u8,
    /// Talks about a loan (Fabian 1.12.): first the fee with the club, then the player himself. (months, 0 no clause 1 option
    /// 2 obligation to buy, price of the clause).
    #[serde(default)]
    pub leihe: Option<(u32, u8, f64)>,
    /// A loan of ours that waits for the window (`verkauf` with `leihe`): the share of his wage they pay; 0 the terms of our farm team.
    #[serde(default)]
    pub leih_anteil: f32,
    /// The talk as a chat (Fabian 23.11.): (0 we, 1 the other side, 2 a note), oldest first.
    #[serde(default)]
    pub verlauf: Vec<(u8, String)>,
    /// The talk at the same table (amtisch.rs).
    #[serde(default)]
    pub live: crate::amtisch::Live,
}
impl Neg {
    /// Our money on the table: the fee (a sale: negative, less is better for the buyer) or the wage.
    pub fn geboten(&self) -> f64 { if self.verkauf { -self.fee } else if self.stage == 0 { self.fee } else { self.wage } }
}

/// What rules a player's yes out, whatever we pay.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Huerde { Laufzeit, Veto, Ausstieg }
#[derive(Serialize, Deserialize, Clone)]
pub struct Scout {
    pub name: String,
    pub q: u8,
    pub league: Option<usize>,
    pub pos: u8,
    pub watch: Option<usize>,
    pub seen: u32,
    /// The scout as a person (Paket 3g); filled on first use for scouts of older saves.
    #[serde(default)]
    pub p: Option<crate::scouting::Person>,
    /// Paused (`scout_pausieren`): he looks at nobody and reports nothing until his next assignment.
    #[serde(default)]
    pub pause: bool,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct YRow { pub name: String, pub own: bool, pub str_: f32, pub p: u32, pub w: u32, pub d: u32, pub l: u32, pub gf: i32, pub ga: i32, pub pts: i32,
    /// The rival academy's real players (FC-26 wish, 23.11.): scoutable and signable; and the club they belong to.
    #[serde(default)] pub kader: Vec<YSpieler>, #[serde(default)] pub verein: usize }
/// A player of a rival academy (not part of the world until he is signed).
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct YSpieler { pub name: String, pub pos: String, pub age: u8, pub ovr: f32, pub pot: f32, pub tore: u16, pub spiele: u16 }
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct YouthLeague { pub name: String, pub rows: Vec<YRow>, pub round: u32, pub last: String }

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Tactic {
    pub angriff: u8,
    pub aufbau: u8,
    pub breite: u8,
    pub abwehr: u8,
    pub pressing: u8,
    pub linie: i32,
    pub kompakt: i32,
    pub haltung: u8,
    /// The game's remaining style switches (gegner.toml [schalter]): positioning 0 hold the formation, 1 flexible;
    /// control area 0 centre, 1 wide.
    #[serde(default)]
    pub stellung: u8,
    #[serde(default)]
    pub kontrolle: u8,
}
impl Tactic {
    pub fn style(&self) -> i8 { self.haltung as i8 - 1 }
    pub fn idea(&self) -> usize {
        if self.linie <= 3 && self.abwehr == 1 { 3 } else if self.pressing == 0 && self.abwehr == 0 { 1 } else if self.angriff == 0 { 2 } else { 0 }
    }
}
/// Home possession in percent from FL27's figures (Fehlerliste Nr. 23: it was always 50). The memory block has no
/// possession, so the share of ball touches stands in, passes when no touch was counted, 50 only without either.
/// shortcut: touches, not the game's possession clock; upgrade once that value is found in memory.
pub fn besitz_anteil(touch: [u32; 2], pass: [u32; 2]) -> u8 {
    let [h, a] = if touch[0] + touch[1] > 0 { touch } else { pass };
    if h + a == 0 { 50 } else { ((h * 100 + (h + a) / 2) / (h + a)) as u8 }
}
/// Day or night in FL27 by the fixture's kick-off (Fabian 28.11.: a Champions League evening match was played in the
/// morning): night when the match ends after sunset, roughly Central Europe by month (0 = no time: 15:30).
pub fn tageszeit(monat: u32, zeit: u16) -> &'static str {
    const SONNE: [u16; 12] = [16 * 60 + 50, 17 * 60 + 40, 18 * 60 + 30, 20 * 60 + 15, 21 * 60, 21 * 60 + 30, 21 * 60 + 15, 20 * 60 + 30, 19 * 60 + 30, 18 * 60 + 30, 16 * 60 + 50, 16 * 60 + 20];
    let z = if zeit == 0 { 15 * 60 + 30 } else { zeit };
    if z + 110 > SONNE[(monat.clamp(1, 12) - 1) as usize] { crate::id("nacht") } else { crate::id("tag") }
}
pub fn ideas_t() -> [&'static str; 4] { [crate::inhalt::t("tm.stil.ballbesitz.name"), crate::inhalt::t("ui.game.pressingspiel"), crate::inhalt::t("gb.training.konter"), crate::inhalt::t("ui.game.abwehrspiel")] }
/// psyche.json idea_pos
pub fn idea_fit(pos: &str, idea: usize) -> f32 {
    let v: [f32; 4] = match pos {
        "GK" => [0.0, 0.0, 0.0, 0.0], "CB" => [0.3, 0.0, 0.3, 1.0], "LB" | "RB" => [0.0, 0.7, 0.5, 0.3], "DMF" => [0.5, 0.6, 0.0, 0.8],
        "CMF" => [1.0, 0.7, -0.2, 0.0], "AMF" => [1.0, 0.2, -0.3, -0.8], "LMF" | "RMF" => [0.3, 0.7, 0.6, 0.0], "LWF" | "RWF" => [0.2, 0.6, 1.0, -0.7],
        "SS" => [0.4, 0.5, 0.7, -0.8], _ => [0.0, 0.4, 0.8, -0.5],
    };
    v[idea]
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PressQ {
    pub q: String,
    pub answers: Vec<(String, u8)>,
    pub post: bool,
    /// Topic of the question (medien.toml [toene]), the asking journalist, the player it is about (Paket 3l).
    #[serde(default)]
    pub thema: String,
    #[serde(default)]
    pub journalist: u8,
    #[serde(default)]
    pub bezug: Option<usize>,
    /// The questions still to come, and the summed effects so far (media, board, fans, morale).
    #[serde(default)]
    pub rest: Vec<PressQ>,
    #[serde(default)]
    pub summe: [f32; 4],
}
/// medien.toml tones: (media image, board, fans, morale)
pub fn tone_effect(t: u8) -> (f32, f32, f32, f32) {
    match t { 0 => (2., 1., 0., 0.), 1 => (0., 0., 2., 1.), 2 => (-2., 0., -1., 0.), 3 => (1., 0., 1., 3.), 4 => (1., 1., 0., -3.), 5 => (1., 1., 0., 0.), _ => (1., -1., 2., 0.) }
}

/// The switchable features (Einstellungen › Features; schalter.rs bundles them into switches): id and text key; off means no messages, popups or effects.
fn tempo_standard() -> u8 { 1 }
/// Negotiation pace of a new career (`Career::verhandlungstempo`).
pub const TEMPO_NEU: u8 = 1;
pub const FEATURES: [&str; 97] = ["gegner_spieler", "ansprache_fl27", "gegner_liest", "exverein", "ki_saisonziel", "ki_halbzeit", "ki_rotation", "spieler_details", "echte_ergebnisse", "live_mitlesen", "live_wechsel", "sandbox", "privat", "sponsoren", "medien", "feiern", "skilltree", "gespraeche", "manager", "gegnertaktik", "gedaechtnis", "parallel", "tormeldungen", "gleichstand", "berater", "kaufoption", "wechselwunsch", "touren", "nachwuchs", "leihen", "ffp", "gehaltsgrenzen", "tv_platz", "vorstandsziele", "fanerwartung", "entlassung", "tv", "herausragend", "zuschauer", "tv_angriff", "tv_torkarte", "tv_serien", "spieltitel", "spielervergleich", "chancen", "saisonrueckblick", "fl27_werte", "momentum", "tv_momentum", "tv_laufweg", "mann_des_spiels", "laufarbeit", "eingewoehnung", "rivalitaet", "spielvorbereitung", "rekordjagd", "behandlung", "schiri", "sd_einwand", "atmosphaere", "gegner_typ", "gegner_lage", "gegner_scout", "gegner_lernt", "gegner_plan_b", "gegner_mutig", "gegner_fl27", "interesse", "neuzugang_details", "ausdauer_real", "ingame_bilder", "stadion", "spinne_fl27", "ki_foto_live", "hymnen_europa", "hymnen_pokale", "eingespielt", "stab_lebt", "arbeitserlaubnis", "wetter_sim", "live_verhandlung", "spieltiefe", "verletzung_suche", "vereinsprofile", "sportdirektoren", "charaktere", "figur_3d", "tv_mann", "tv_ausblick", "tv_stand", "tv_wechsel", "tv_verlauf", "tv_beste", "tv_geschichten", "tv_stadion", "tv_positionen", "tv_einzel"]; // roh
/// Features that start switched off (Fabian 3.12.: sandbox; 04.12.: spieltitel, a test;
/// 15.12.: live_wechsel, an experiment;
/// spinne_fl27, the FL27-style ability hexagon, display only; ki_foto_live, AI photos for real players without a free one;
/// arbeitserlaubnis, because it takes players off the market of a running career;
/// verletzung_suche, a recording for research);
/// `aus` holds "+id" once one is switched on.
pub const OPT_IN: [&str; 9] = ["echte_ergebnisse", "sandbox", "spieltitel", "live_wechsel", "spinne_fl27", "ki_foto_live", "arbeitserlaubnis", "verletzung_suche", "tv_wechsel"]; // roh
/// Which place of a chosen formation each kick-off player takes in the sets with and against the ball: the least total
/// run (sideways counted double), keeper stays. Before, place i simply went to player i, so with 4-3-3 and 4-4-2 against
/// the ball the right winger crossed to left midfield and the holding midfielder to the right (Discord 15.12.).
pub fn satz_folge(basis: &[(f32, f32); 11], ziel: &[(f32, f32); 11]) -> [usize; 11] {
    let kosten = |i: usize, j: usize| { let (dx, dy) = (2.0 * (basis[i].0 - ziel[j].0), basis[i].1 - ziel[j].1); (dx * dx + dy * dy).sqrt() };
    // dp[m]: least cost for players 1..=|m| on the places in m (bit j = place j+1), and the place the last one took
    let mut dp = vec![(f32::INFINITY, 0usize); 1 << 10];
    dp[0].0 = 0.0;
    for m in 0..(1usize << 10) {
        let i = m.count_ones() as usize + 1;
        if i > 10 || dp[m].0.is_infinite() { continue; }
        for j in (0..10).filter(|j| m >> j & 1 == 0) {
            let c = dp[m].0 + kosten(i, j + 1);
            if c < dp[m | 1 << j].0 { dp[m | 1 << j] = (c, j); }
        }
    }
    let (mut out, mut m) = ([0usize; 11], (1usize << 10) - 1);
    for i in (1..=10).rev() { let j = dp[m].1; out[i] = j + 1; m &= !(1 << j); }
    out
}
impl Career {
    pub fn feature(&self, f: &str) -> bool {
        if OPT_IN.contains(&f) { return self.aus.iter().any(|a| a.strip_prefix('+') == Some(f)); }
        !self.aus.iter().any(|a| a == f)
    }
    pub fn set_feature(&mut self, f: &str, an: bool) {
        let opt = OPT_IN.contains(&f);
        let key = if opt { format!("+{f}") } else { f.to_string() };
        self.aus.retain(|a| *a != key);
        if an == opt { self.aus.push(key); }
        if f == "arbeitserlaubnis" { self.erlaubnis_ab = self.abs(); self.erlaubnis_setzen(); } // roh
        if f == "charaktere" { self.charaktere_abgleichen(); } // roh
        if f == "sportdirektoren" && !self.praesidium.is_empty() { self.praesidium_an(); } // roh: the board's name for the office
        if f == "gleichstand" { self.world.gleichstand_einfach = !an; } // roh
        if f == "eingespielt" { self.world.eingespielt.aus = !an; } // roh
        if f == "spieltiefe" { self.world.spieltiefe_aus = !an; } // roh
        if f == "ki_saisonziel" { self.world.ki_ziel_aus = !an; } // roh
        if f == "ki_rotation" { self.world.ki_rotation_aus = !an; } // roh
    }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Career {
    pub world: World,
    pub own: usize,
    pub coach: String,
    pub save_name: String,
    pub formation: usize,
    /// Freely moved spots of the own eleven on the tactics board (Fabian 22.11.), empty = the formation's spots.
    #[serde(default)]
    pub frei: Vec<(f32, f32)>,
    pub xi: Vec<usize>,
    /// The bench as the coach set it (players by index, mbomb5810 29.11.): empty = the best available players.
    #[serde(default)]
    pub bank: Vec<usize>,
    pub tactic: Tactic,
    /// Transfer fees still to be paid or received in instalments, and conditional add-ons (klauseln.rs).
    #[serde(default)]
    pub raten: Vec<crate::klauseln::Rate>,
    #[serde(default)]
    pub boni: Vec<crate::klauseln::Bonus>,
    /// The CalcioM tactic behind it: playing idea, nine sliders, four switches (taktik9.rs); translated into `tactic`.
    #[serde(default)]
    pub t9: crate::taktik9::Taktik9,
    /// The formation with the ball and against it (Fabian 24.11., three formations: kick-off, in
    /// possession, out of possession); None = the base formation. Index into FORMATIONS.
    #[serde(default)]
    pub formation_ball: Option<usize>,
    #[serde(default)]
    pub formation_gegen: Option<usize>,
    /// Players placed freely in the formation with and against the ball (Discord 24.11.: they could not be moved).
    #[serde(default)]
    pub frei_ball: Vec<(f32, f32)>,
    #[serde(default)]
    pub frei_gegen: Vec<(f32, f32)>,
    /// The advanced instructions: two in attack and two in defence (ids as in the game's list, 0 none; taktik9.rs).
    #[serde(default)]
    pub anweisungen: [u8; 4],
    pub plan: [u8; 7],
    pub co_lineup: bool,
    /// The training week: seven days, three sessions each (trainingsplan.rs).
    #[serde(default)]
    pub wochenplan: crate::trainingsplan::Woche,
    /// This week: gains of the own players in the trained abilities, and injuries in training (for the training report).
    #[serde(skip)]
    pub tr_gewinn: Vec<(usize, f32)>,
    #[serde(default)]
    pub tr_verletzt: u32,
    /// How the last half-time talk landed (for the second half of a simulated match).
    #[serde(skip)]
    pub hz_wirkung: f32,
    /// Deadline day: the hours already played (0–12); reset at the end of the day.
    #[serde(default)]
    pub dl_stunde: u8,
    /// Rivalries from the own history (rivalitaet.rs).
    #[serde(default)]
    pub rivalen: Vec<crate::rivalitaet::Rivale>,
    /// The club's record scorer at the last look, and the chasers already told how close they are (rekordjagd.rs).
    #[serde(default)]
    pub rekordhalter: Option<u32>,
    #[serde(default)]
    pub rekord_gemeldet: Vec<(u32, u32)>,
    /// Players (ids) the sporting director spoke against when we opened talks (sdeinwand.rs).
    #[serde(default)]
    pub sd_einwaende: Vec<u32>,
    /// Deals between AI clubs in progress (kimarkt.rs): they take a few days, with rumours.
    #[serde(default)]
    pub anbahnung: Vec<Anbahnung>,
    /// The club names whose news concern us (nachricht_relevant), per season, club and cup count.
    #[serde(skip)]
    pub rel_cache: ((u32, usize, usize), Vec<String>),
    /// The board's three people, the club they belong to, and this season's side goals (praesidium.rs).
    #[serde(default)]
    pub praesidium: Vec<crate::praesidium::Person>,
    #[serde(default)]
    pub praesidium_verein: u32,
    #[serde(default)]
    pub nebenziele: Vec<crate::praesidium::Nebenziel>,
    /// The last message number given out (Msg.id).
    #[serde(default)]
    pub msg_id: u64,
    /// Plan B for simulated matches (Taktik-Konzept 1.7).
    #[serde(default)]
    pub plan_b: PlanB,
    /// The last meeting with each club, from his view, for his coach to learn from (gegnerplan.rs).
    #[serde(default)]
    pub duelle: Vec<crate::gegnerplan::Duell>,
    /// The season (+1) of the last scouting tournament (jugend.rs).
    #[serde(default)]
    pub sichtung_saison: u32,
    /// The youth teams have their goalkeepers (jugend.rs); false in saves from before 25.12.
    #[serde(default)]
    pub jugend_tor: bool,
    /// The day the club began to have amateur trainees (abwerbung.rs); 0 = it has none, or a save from before.
    #[serde(default)]
    pub trainees_ab: u32,
    pub co_training: bool,
    pub co_press: bool,
    /// Jobs handed over for good with their limits (zustaendig.rs).
    #[serde(default)]
    pub zst: crate::zustaendig::Zustaendig,
    /// Work permits in England (arbeitserlaubnis.rs): what the check needs of the world (None = off), and since when they are on.
    #[serde(skip)]
    pub erlaubnis: Option<crate::arbeitserlaubnis::Stand>,
    #[serde(default)]
    pub erlaubnis_ab: u32,
    #[serde(default)]
    pub belastungsplan: crate::belastungsplan::Belastungsplan,
    pub co_name: String,
    pub inbox: Vec<Msg>,
    pub feed: Vec<News>,
    /// Players on the watch list (Beobachten on the profile page).
    #[serde(default)]
    pub merkliste: Vec<usize>,
    /// The notes and reminders on it by player (merkliste.rs).
    #[serde(default)]
    pub notizen: std::collections::BTreeMap<usize, crate::merkliste::Notiz>,
    /// Konzept Scouting 1.1: per player id the abs day of the last scout look and whether he was ever known exactly.
    #[serde(default)]
    pub wissen_info: std::collections::HashMap<u32, (u32, bool)>,
    /// Matches our scouts have watched of a player, by his id: season · 1000 + his matches at the last look, and how many.
    #[serde(default)]
    pub gesehen_spiele: std::collections::HashMap<u32, (u32, u16)>,
    /// Scouting assignments (auftraege.rs) and the last id given.
    #[serde(default)]
    pub auftraege: Vec<crate::auftraege::Auftrag>,
    #[serde(default)]
    pub auftrag_id: u32,
    /// The analyst's latest "Auffällige Zahlen" (Konzept Scouting 5.2).
    #[serde(default)]
    pub analyst_liste: Vec<usize>,
    /// Talents on trial (Konzept Akademie 3.2): player, abs day it ends.
    #[serde(default)]
    pub probetrainings: Vec<(usize, u32)>,
    /// The co-trainer's line-up criteria as bits: 0 strength, 1 morale, 2 fitness, 3 form of the last 5, 4 rotation,
    /// 5 few appearances, 6 young players (Fabian 23.11.: chosen by the person, one or several). Default strength.
    #[serde(default = "kriterien_start")]
    pub aufstellung_kriterien: u8,
    /// The last discipline incident of the squad: abs day and kind (one club-wide quiet time, no kind twice in a row).
    #[serde(default)]
    pub vorfall_zuletzt: (u32, String),
    /// Autosave (Fabian 23.11.): 0 weekly on Mondays, 1 every day, 2 once a month; manual saving always works.
    #[serde(default)]
    pub autosave: u8,
    /// Features switched off in Einstellungen › Features (Fabian 25.11.): ids from FEATURES; empty = all on, so old saves keep everything.
    #[serde(default)]
    pub aus: Vec<String>,
    /// CalcioM's ratings as the standard (schalter.rs): 0 a save from before, 1 such a save with its display kept, 2 started with them.
    #[serde(default)]
    pub werte_standard: u8,
    /// Shirt name and boots the person chose, by player id (spielerdetails.rs).
    #[serde(default)]
    pub spieler_details: std::collections::BTreeMap<u32, crate::spielerdetails::Details>,
    /// The dearest signing and sale per own club (gedaechtnis.rs), by the club's name.
    /// The other league matches of a match day, drawn before our match in FL27 and not booked yet: (abs day, fixture
    /// index, result). Whatever happens to our match, the day's end books exactly these.
    #[serde(default)]
    pub vorab: Option<(u32, Vec<(usize, MatchResult)>)>,
    /// The European cup those matches belong to; None: our league.
    #[serde(default)]
    pub vorab_pokal: Option<usize>,
    /// Sandbox (Fabian 3.12.): foreign matches picked to be played in FL27: competition, home, away, abs day.
    #[serde(default)]
    pub sandbox: Vec<(Wo, usize, usize, u32)>,
    /// The picked match running in FL27 now; the FL27 start and read-back take it instead of the own match.
    #[serde(skip)]
    pub sandbox_aktiv: Option<(Wo, usize)>,
    #[serde(default)]
    pub transferrekorde: std::collections::HashMap<String, crate::gedaechtnis::Transferrekord>,
    /// School of own players up to 18 by id: 0 good, 1 wobbling, 2 broken off, 3 finished (Konzept Akademie 4.3).
    #[serde(default)]
    pub schule: std::collections::HashMap<u32, u8>,
    /// Weekly morale of the own players by player id (the last 12 weeks, for the talk layout).
    #[serde(default)]
    pub moral_verlauf: std::collections::HashMap<u32, Vec<f32>>,
    /// Farm-team search and the open applications (farm.rs).
    #[serde(default)]
    pub koop_suche: Option<crate::farm::KoopSuche>,
    #[serde(default)]
    pub koop_angebote: Vec<crate::farm::KoopAngebot>,
    /// Players a partner offered us first (Vorkaufsrecht) and the abs day our option ends (0: we passed).
    #[serde(default)]
    pub vorkauf: Vec<(usize, u32)>,
    /// World transfers posted to the inbox today: (abs day, count) (kimarkt.rs welt_bezug, at most je_tag a day).
    #[serde(default)]
    pub welt_post: (u32, u8),
    /// Saved search profiles (suchprofil.rs).
    #[serde(default)]
    pub suchprofile: Vec<crate::suchprofil::Suchprofil>,
    /// Agreed moves at the season's change (termine.rs).
    #[serde(default)]
    pub vorvertraege: Vec<crate::termine::Vorvertrag>,
    /// Sounding out other clubs' players (sondierung.rs).
    #[serde(default)]
    pub sondierungen: Vec<crate::sondierung::Sondierung>,
    /// The team talk before today's match (prematch.rs).
    #[serde(default)]
    pub ansprache_vor: Option<crate::prematch::Vorgabe>,
    /// The line-up reported for today's match (spielweg.rs), and the last team talks: topic, tone, focus.
    #[serde(default)]
    pub gemeldet: Option<crate::spielweg::Gemeldet>,
    #[serde(default)]
    pub ansprachen: Vec<[u8; 3]>,
    /// The other clubs' moves of today (kimarkt.rs, the deadline-day ticker).
    #[serde(default)]
    pub welt_tag: Vec<(usize, usize, usize, f64)>,
    /// Today's quiet moves of the summary leagues (transferki.rs), for tests and the world ticker.
    #[serde(skip)]
    pub strom_log: Vec<(usize, usize, usize, f64)>,
    /// world events and league stories (weltgeschehen.rs)
    #[serde(default)] pub wg: crate::weltgeschehen::WeltStand,
    /// the season (+1) whose fixture list was announced
    #[serde(default)] pub spielplan_gemeldet: u32,
    /// Contract promises with a condition (vertragsanfrage.rs).
    #[serde(default)]
    pub bedingungen: Vec<crate::vertragsanfrage::Bedingung>,
    /// Stories, reputation and memory of the own club (geschichten.rs).
    #[serde(default)]
    pub geschichten: crate::geschichten::Geschichten,
    /// Bank loans (kredit.rs).
    #[serde(default)]
    pub kredite: Vec<crate::kredit::Kredit>,
    /// The state before the last day step or own match, for Undo (never saved, never nested).
    #[serde(skip)]
    pub undo: Option<Box<Career>>,
    /// Transfers agreed outside a window, carried out when the next one opens.
    #[serde(default)]
    pub geplant: Vec<Neg>,
    /// Talks planned in the calendar (Fabian 25.11.): (abs day, player, 0 talk / 1 contract talk); they reach the inbox on the day.
    #[serde(default)]
    pub gespraech_termine: Vec<(u32, usize, u8)>,
    /// The coach as created at the start, and the leagues offers may come from (empty: all; trainerprofil.rs).
    #[serde(default)]
    pub trainerprofil: crate::trainerprofil::Trainerprofil,
    /// Players promoted from the academy who still wait for their AI pass photo (kifoto.rs), by player id.
    #[serde(default)]
    pub ki_fotos: Vec<u32>,
    #[serde(default)]
    pub angebot_ligen: Vec<usize>,
    /// Own players marked "not for sale" (player ids, mysteini 26.12.): no club makes an offer for them (verkauf_gesperrt
    /// and the generators that skip it: loan request on deadline day, release clause, pre-contract, poaching).
    #[serde(default)]
    pub unverkaeuflich: Vec<u32>,
    /// The crisis meeting of this season and its plan (krise.rs).
    #[serde(default)]
    pub krise: crate::krise::Krise,
    /// A new stadium being built or open (neubau.rs).
    #[serde(default)]
    pub neubau: crate::neubau::Neubau,
    /// The own ground as a model with its real layout (stadion.rs).
    #[serde(default)]
    pub stadion: crate::stadion::Stadion,
    /// The grounds of former clubs as they were left: club id → ground (zentrum.rs).
    #[serde(default)]
    pub stadien_alt: std::collections::BTreeMap<u32, crate::stadion::Stadion>,
    /// The experts' predicted place of this season (prognose.rs).
    #[serde(default)]
    pub experten_platz: Option<(u32, usize)>,
    pub negs: Vec<Neg>,
    pub scouts: Vec<Scout>,
    pub ticket: u8,
    pub merch: u8,
    pub fans: f32,
    pub media: f32,
    pub warned: bool,
    pub ultimatum: Option<u32>,
    /// The ultimatum's points target: the results count when it was set (the next matches are counted from there).
    #[serde(default)]
    pub ultimatum_ab: Option<usize>,
    /// Until this abs day bigger clubs take a closer look after a success (Fabian 23.11.).
    #[serde(default)]
    pub lockruf_bis: u32,
    /// "I'm staying": before this abs day no other club asks for the coach (0 = no commitment).
    #[serde(default)]
    pub bleibt_bis: u32,
    /// Requests to the board this career: (abs day, kind 0 transfer / 1 wages / 2 facilities, share granted 0, 0.5, 1).
    #[serde(default)]
    pub bitten: Vec<(u32, u8, f32)>,
    /// Wage room the board granted on top of the usual share.
    #[serde(default)]
    pub gehalt_plus: f64,
    /// Quiet start at a new club (Fabian 23.11.): until this abs day no incidents, talks or board meetings.
    #[serde(default)]
    pub ruhe_bis: u32,
    /// Negotiation pace (Einstellungen): 0 instant, 1 brisk (2 days), 2 realistic (2–4 days).
    #[serde(default)]
    pub verhandlungstempo: u8,
    /// The infrastructure pot (None in older saves: started from the revenue share on first use).
    #[serde(default)]
    pub infra_topf: Option<f64>,
    /// Staff and scouts with a contract from before the money's change-over: (name, contract end, € a year too much), vereinsgeld.rs.
    #[serde(default)]
    pub stab_alt: Vec<(String, u32, f64)>,
    /// The award gala of the autumn (Fabian 23.11.): (category key, player, club) chosen at the season's end.
    #[serde(default)]
    pub gala: Vec<(String, usize, usize)>,
    /// Awards given (preise.rs) and the nominee lists of the coming award nights, with the season they are for.
    #[serde(default)]
    pub preise: Vec<crate::preise::Preis>,
    #[serde(default)]
    pub preis_kand: Vec<(String, Vec<(usize, f32)>)>,
    #[serde(default)]
    pub preis_kand_saison: u32,
    /// Title bonuses: the season after the last one settled with its league title (klauseln_saison); 0 a save from before.
    #[serde(default)]
    pub titelpraemie_bis: u32,
    /// Theme "per competition" (Fabian 24.11.): on a matchday the UI takes the competition's colours.
    #[serde(default)]
    pub thema_wettbewerb: bool,
    /// Private life (privat.rs).
    #[serde(default)]
    pub privat: crate::privat::Privat,
    /// Squad registrations for the European competitions (meldung.rs).
    #[serde(default)]
    pub meldungen: Vec<crate::meldung::Meldung>,
    /// Write CalcioM's fitness into start_stamina.txt for BlankState222's start_stamina module (setting, off by default).
    #[serde(default)]
    pub start_stamina: bool,
    /// Direct start into the match (Fabian 26.11.: switchable in Einstellungen › Football Life 2027); off = FL27 opens on
    /// the main menu as before. Off by default while the direct start is new.
    #[serde(default)]
    pub direktstart: bool,
    /// Quick start: no longer read, it is part of the direct start (Fabian 26.11.: "one function"); kept for old saves.
    #[serde(default)]
    pub schnellstart: bool,
    /// Salt of this save's daily rolls (Fabian 26.11.: every new save had the same talks on the same days). Empty in
    /// tests and in saves from before, which keep their old sequence.
    #[serde(default)]
    pub salz: String,
    /// One match start despite the restart hint (Fabian 26.11.).
    #[serde(skip)]
    pub fl27_trotzdem: bool,
    /// The last match start stopped at the restart hint.
    #[serde(skip)]
    pub fl27_neustart: bool,
    /// Real match length in FL27 for the direct start (Fabian 26.11.: set before the match); 0 = as set in the game.
    #[serde(default)]
    pub spielminuten: u8,
    /// Kit numbers (home, away) the person picked for the match on that day (Fabian 26.11.); another day: 0 and 1.
    #[serde(default)]
    pub trikotwahl: Option<(u32, u8, u8)>,
    /// Weather for FL27 (Fabian 26.11.): 0 = realistic (fl27_wetter), else 1 + index in fl27::WETTER.
    #[serde(default)]
    pub wetter_wahl: u8,
    /// Time of day for FL27 (Fabian 3.12.): 0 = by the kick-off time (tageszeit), else 1 + index in fl27::TAGESZEIT.
    #[serde(default)]
    pub tageszeit_wahl: u8,
    /// CPU difficulty in FL27: 0 = as set in the game, else 1 + FL27's level (0 beginner … 6 legend).
    #[serde(default)]
    pub schwierigkeit: u8,
    /// Match length and difficulty fixed at the career start (yourdog 18.12.): the ones set then can't be changed later.
    #[serde(default)]
    pub anpfiff_fest: bool,
    /// How much drama (drama.rs): 0 Realistisch, 1 Mehr, 2 Absolutes Drama.
    #[serde(default)]
    pub drama: u8,
    /// Speed of the development (Fabian 30.11., entwicklung_pesm.toml [tempo]): 0 slow, 1 realistic, 2 fast, 3 rapid.
    #[serde(default = "tempo_standard")]
    pub tempo: u8,
    /// Contract deadlines set by players (wechselwunsch.rs): player id, deadline (abs day), contract end when asked.
    #[serde(default)]
    pub vfristen: Vec<(u32, u32, u32)>,
    /// Wishes to leave, advisers' calls, release clauses just paid (wechselmarkt.rs).
    #[serde(default)]
    pub wm: crate::wechselmarkt::Wechselmarkt,
    /// "Do not remind me, I only simulate": no question about the direct start when this career is loaded.
    #[serde(default)]
    pub ds_nicht_erinnern: bool,
    /// Switches (FC-26 wish): no pre-contracts and no release clauses by AI clubs for our players.
    #[serde(default)]
    pub ohne_ki_vorvertraege: bool,
    #[serde(default)]
    pub ohne_ki_klauseln: bool,
    /// Moves between two AI clubs (luismás 22.12., kaderschutz.rs ki_sperre): 0 normal, 1 starters stay, 2 none.
    #[serde(default)]
    pub ki_transfers: u8,
    /// Fan boycott of the home end until this abs day (zufall_ereignis.rs).
    #[serde(default)]
    pub boykott_bis: u32,
    /// Market-value era in percent (0 = 100, the game's scale; 220 "modern").
    #[serde(default)]
    pub marktwert_aera: u32,
    /// Bought data packages (Statistik 8.1): (league, season) – extended numbers of that league for the season.
    #[serde(default)]
    pub datenpakete: Vec<(usize, u32)>,
    /// Knock-out draws to show as a ceremony (cup index, stage) and the ones already shown (Fabian 23.11.).
    #[serde(default)]
    pub auslosungen: Vec<(usize, u8)>,
    #[serde(default)]
    pub auslosung_gesehen: Vec<(String, u32, u8)>,
    pub fired: bool,
    pub mgr_rep: f32,
    pub mgr_wage: f64,
    pub mgr_money: f64,
    pub mgr_since: u32,
    /// The calendar its days are in: 0 a season from 1 August (saves from before 28.12.2026), 1 from 1 July (saisonjuli.rs).
    #[serde(default)]
    pub kalender: u8,
    pub book: Vec<(String, f64)>,
    pub balance_hist: Vec<f64>,
    pub youth: [YouthLeague; 2],
    pub history: Vec<String>,
    pub transfer_budget: f64,
    /// Live start (livestart.rs): real results of matches still to come, (home, away club number, goals), taken over
    /// with "Other matches follow reality".
    #[serde(default)]
    pub echt: Vec<(u32, u32, u8, u8)>,
    /// Challenge mode (challenge.rs): the scenario this career plays and how it stands.
    #[serde(default)]
    pub szenario: Option<crate::challenge::Szenario>,
    pub last_result: Option<MatchResult>,
    pub press: Option<PressQ>,
    pub hard_streak: u8,
    pub results: Vec<String>,
    #[serde(default)]
    pub fl27_erlaubt: bool,
    #[serde(default)]
    pub fl27_bestaetigt: bool,
    #[serde(default)]
    pub fl27_spiele: Vec<String>,
    #[serde(default)]
    pub fl27_cpk: String,
    /// Live writing of the pesdb (live.rs): switch (on by default), last write, auto end of FL27 after the final whistle.
    #[serde(default = "an")]
    pub db_live: bool,
    /// Einstellungen: the theme accent comes from the own crest (true, default) or is the standard blue.
    #[serde(default = "an")]
    pub akzent_wappen: bool,
    /// Einstellungen: squad rules for foreigners (kaderregeln.toml) apply (default on).
    #[serde(default = "an")]
    pub kaderregeln: bool,
    /// Own players off the league list (kaderliste.rs).
    #[serde(default)]
    pub liga_nicht: std::collections::BTreeSet<usize>,
    /// Milestones reached (id, abs day), own titles already celebrated, reward moments waiting to be shown.
    #[serde(default)]
    pub meilensteine: Vec<(String, u32)>,
    /// Licence level at the start and the titles of the club that are not ours (meilensteine.rs `ms_start`).
    #[serde(default)]
    pub ms_start: Option<(u8, i32)>,
    /// Player milestones reached at the club (player id in the database, milestone id, abs day); `None` until the first
    /// check has marked what was reached before the career (Fabian 24.11.).
    #[serde(default)]
    pub spieler_ms: Option<Vec<(u32, String, u32)>>,
    #[serde(default)]
    pub titel_gefeiert: usize,
    #[serde(skip)]
    pub feiern: Vec<crate::meilensteine::Feier>,
    /// Pictures of the own matches taken in FL27 and the full-screen moments once shown (ingamebilder.rs, gallery).
    #[serde(default)]
    pub ingame_bilder: Vec<crate::ingamebilder::Bild>,
    #[serde(default)]
    pub momente: Vec<crate::ingamebilder::Moment>,
    /// AI market (kimarkt.rs): status and reason of the players of the detailed AI clubs, reviewed weekly.
    #[serde(default)]
    pub marktstatus: Vec<crate::kimarkt::MarktStatus>,
    /// Who left a transfer or loan list in the last weeks, and why (transferliste.rs).
    #[serde(default)]
    pub liste_ab: Vec<crate::transferliste::Abgang>,
    /// Our relation with the advisers by name (−3 … +3, berater.rs).
    #[serde(default)]
    pub berater_bez: Vec<(String, f32)>,
    #[serde(default)]
    pub db_zuletzt: String,
    #[serde(default)]
    pub fl27_auto_ende: bool,
    /// The presets CalcioM wrote for the last match start (file in SiderAddons/flw, SHA-256); undone after the match.
    #[serde(default)]
    pub vorgaben_gesetzt: Vec<(String, String)>,
    /// After the match also switch the career database off in sider.ini (until the next match start).
    #[serde(default)]
    pub db_nach_spiel_aus: bool,
    /// The last talk's effect for the card „So hat es gewirkt“ (not saved).
    #[serde(skip)]
    pub wirkung: Option<crate::mensch::Wirkung>,
    /// Answers in pool conversations (player id, abs day): after three in seven days the mood effects stop (pool.rs).
    #[serde(default)]
    pub pool_antworten: Vec<(u32, u32)>,
    /// Days a pool theme of the "noise" level started (drosselung.toml: at most one a week).
    #[serde(default)]
    pub pool_rauschen: Vec<u32>,
    /// When each pool theme last started by itself (theme, abs day): the same theme waits its lock time squad-wide.
    #[serde(default)]
    pub pool_zuletzt: Vec<(String, u32)>,
    /// Openings shown last per theme and player ("theme|player id" → ids), for the repeat protection.
    #[serde(default)]
    pub pool_gezeigt: Vec<(String, Vec<String>)>,
    /// Chains in progress (chain id, player id, step waiting for its talk) and scheduled follow-up talks (theme, player id, abs day).
    #[serde(default)]
    pub pool_ketten: Vec<(String, u32, usize)>,
    #[serde(default)]
    pub pool_folgen: Vec<(String, u32, u32)>,
    /// Guided first week (spielgefuehl.rs): steps done (squad, talk, line-up, scout, match day), switched off, from which day.
    #[serde(default)]
    pub erste_woche: [bool; 5],
    #[serde(default)]
    pub erste_woche_aus: bool,
    #[serde(default)]
    pub erste_woche_ab: u32,
    /// Weekly history of the club (spielgefuehl.rs, Teil 3).
    #[serde(default)]
    pub verlauf: Vec<crate::spielgefuehl::VerlaufPunkt>,
    /// Own matches, own players' season per competition, own players' grades this season (Teil 3).
    #[serde(default)]
    pub spiele: Vec<crate::spielgefuehl::SpielZeile>,
    #[serde(default)]
    pub spieler_saison: Vec<crate::spielgefuehl::SpielerWb>,
    #[serde(default)]
    pub noten_verlauf: std::collections::HashMap<u32, Vec<f32>>,
    /// A Master League import still has to file each goal in its competition, once.
    /// The import leaves this false after doing that itself. Older imported saves have no field (false)
    /// and are recognized because their own league is still results-only.
    #[serde(default)]
    pub ml_tore_ausstehend: bool,
    /// This season's values measured in FL27 (fl27werte.rs): per own player (player id), and per match [we, they].
    #[serde(default)]
    pub fl27_saison: std::collections::HashMap<u32, crate::fl27werte::SaisonWerte>,
    #[serde(default)]
    pub fl27_team: Vec<crate::fl27werte::TeamZeile>,
    /// Awards over the year (ehrungen.rs), picks for the team of the week this season (player id, count), the last team.
    #[serde(default)]
    pub ehrungen: Vec<crate::ehrungen::Ehrung>,
    #[serde(default)]
    pub elf_der_woche: Vec<(u32, u32)>,
    #[serde(default)]
    pub letzte_elf: Vec<u32>,
    /// Season reviews and teams of the season (saisonrueckblick.rs).
    #[serde(default)]
    pub rueckblick: crate::saisonrueckblick::Rueckblicke,
    /// Bookmarked pages (their names in the code, Punkt 6).
    #[serde(default)]
    pub lesezeichen: Vec<String>,
    /// The other clubs' players got their release clauses (klauseln.rs, once per career, also for older saves).
    #[serde(default)]
    pub klauseln_gesaet: bool,
    /// Preparation (vorbereitung.rs): friendlies and trips, team events held (id, abs day), the events' team spirit points.
    #[serde(default)]
    pub termine: Vec<crate::vorbereitung::Termin>,
    /// Invitations to friendly tournaments and tours (touren.rs).
    #[serde(default)]
    pub touren: Vec<crate::touren::Tour>,
    #[serde(default)]
    pub teamevents: Vec<(String, u32)>,
    #[serde(default)]
    pub event_punkte: Vec<(u32, f32)>,
    #[serde(skip)]
    pub db_abdruck: u64,
    #[serde(skip)]
    pub db_unruhe: Option<std::time::Instant>,
    #[serde(skip)]
    pub db_schreibvorgaenge: usize,
    /// Steps of the last database write with their times (for calciom.log when it was slow).
    #[serde(skip)]
    pub db_zeiten: String,
    #[serde(skip)]
    pub db_hinweis: bool,
    #[serde(skip)]
    pub fl27_letzte: (usize, usize, usize),
    /// What the last database write changed for the running game (livepatch.rs): attributes per player id, teams whose
    /// squad, order, numbers or formation changed, and teams that need a restart (league, first Tactics.bin records).
    #[serde(skip)]
    pub live_aenderung: (Vec<(u32, Vec<(usize, u8)>)>, Vec<u32>, Vec<u32>),
    /// The last "Match starten" went to an FL27 that was open already (LivePatch): the instructions say F7 first.
    #[serde(skip)]
    pub fl27_offen: bool,
    /// A live start's ESPN leagues whose match reports still come in the background (livestart::nachladen_tick), and
    /// the start's last real day.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub live_nachladen: Vec<String>,
    #[serde(default)]
    pub live_stand: u32,
    /// The FL world folder the career was started from (absolute); empty = the default world.
    #[serde(default)]
    pub fl27_welt: String,
    /// The people side: board confidence, team spirit, promises, relations, reasons (Paket 3).
    #[serde(default)]
    pub mensch: crate::mensch::Mensch,
    /// Finances of the own club: facilities, sponsors (Paket 3j).
    #[serde(default)]
    pub wi: crate::wirtschaft::Wirtschaft,
    /// Fans and media: journalists, public promises, rumours, fan actions (Paket 3k/3l).
    #[serde(default)]
    pub me: crate::medien::Medien,
    /// The staff: trainers, assistants, doctor, physio, youth leader (Paket 3o).
    #[serde(default)]
    pub stab: Vec<crate::personal::Stab>,
    /// The last time a bigger club asked for someone of the staff (abs, stableben.rs).
    #[serde(default)]
    pub stab_abwerbung_zuletzt: u32,
    /// Set pieces, captain and saved tactics (Paket 4).
    #[serde(default)]
    pub std: crate::taktik::Standards,
    /// The manager as a person, youth network, applications (rest of Paket 3).
    #[serde(default)]
    pub mgr: crate::rest3::Manager,
    /// The manager's Skill Tree (Coaching Points, skilltree.rs).
    #[serde(default)]
    pub mst: crate::skilltree::Baum,
}

/// Where an own match takes place: a league (index) or a cup/European competition (index into World::cups).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Wo { Liga(usize), Pokal(usize) }

fn an() -> bool { true }
pub fn abs_day(season: u32, day: u32) -> u32 { season * date::SEASON_DAYS + day }

/// Bring PlayerAssignment.bin in line with the world: every player of the database at his club (a move between first
/// and second team, a loan or a transfer is an ordinary transfer entry). Returns the number of changes.
/// `spielklubs`: the clubs of the coming match; their injured and suspended players leave the FL27 squad (Fabian 23.11.:
/// not available means not selectable) and come back with their shirt number at the next write once they are fit.
pub fn asg_abgleichen(w: &World, a: &mut Vec<fl27::Asg>, known: &std::collections::HashSet<u32>, spielklubs: &[usize]) -> Result<usize, String> {
    let clubs: std::collections::HashSet<u32> = w.clubs.iter().map(|c| c.id).collect();
    let mut club_of: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
    for x in a.iter() { if clubs.contains(&x.team) { club_of.entry(x.pid).or_insert(x.team); } }
    let mut n = 0;
    for (i, p) in w.players.iter().enumerate() {
        if !known.contains(&p.id) { continue; }
        // only first-team players belong to a club squad in FL27; youth players have their record but no club
        let fehlt = p.team >= 0 && spielklubs.contains(&(p.team as usize)) && !w.verfuegbar(i);
        let want = if p.team >= 0 && p.youth == 0 && !fehlt && !w.clubs[p.team as usize].fremd { w.clubs[p.team as usize].id } else { 0 };
        let have = club_of.get(&p.id).copied().unwrap_or(0);
        if want != have { fl27::transfer(a, p.id, have, want, p.no as u32)?; n += 1; }
    }
    // a shirt number changed in CalcioM (Fabian 24.11.: in the profile during a window); twice, so two players can swap.
    // Looked up in tables built once (a GigaPack world has ~130,000 players and ~150,000 entries: the scans of the whole
    // list per player took seconds); same result as searching the list: the first entry of (player, club), and how many
    // entries of a club carry a number, kept up to date as numbers change.
    let mut erster: std::collections::HashMap<(u32, u32), usize> = std::collections::HashMap::with_capacity(a.len());
    let mut belegt: std::collections::HashMap<(u32, u32), u32> = std::collections::HashMap::with_capacity(a.len());
    for (i, x) in a.iter().enumerate() { erster.entry((x.pid, x.team)).or_insert(i); *belegt.entry((x.team, x.nummer())).or_default() += 1; }
    for _ in 0..2 {
        for p in w.players.iter().filter(|p| p.no > 0 && p.team >= 0 && known.contains(&p.id)) {
            let t = w.clubs[p.team as usize].id;
            let Some(&i) = erster.get(&(p.id, t)) else { continue };
            let neu = p.no as u32;
            if a[i].nummer() == neu || belegt.get(&(t, neu)).is_some_and(|&z| z > 0) { continue; }
            if let Some(z) = belegt.get_mut(&(t, a[i].nummer())) { *z -= 1; }
            a[i].k = (a[i].k & !0x7f) | (neu - 1);
            *belegt.entry((t, a[i].nummer())).or_default() += 1;
            n += 1;
        }
    }
    Ok(n)
}

/// Captain of a side CalcioM does not coach, chosen from its starting eleven `elf` by the players' values (Discord
/// 07.12.: the opponent's keeper always wore the armband, FL27 gives it to the first place when no captain starts;
/// Fabian 07.12.: CalcioM picks him from the values, not the world's flag). Captaincy ability, at the club from the
/// start, experience (age 20 to 32), standing in the team (rating against the best starter) and Fighting Spirit; a
/// keeper starts far behind, so he only gets it when no outfield player stands close.
pub fn gegner_kapitaen(w: &World, elf: &[u32]) -> Option<u32> {
    let bit = |n: &str| crate::pesdb::SKILLS.iter().position(|s| s.0 == n).map(|i| 1u64 << i).unwrap_or(0);
    let (binde, kampf) = (bit("Captaincy"), bit("Fighting Spirit")); // roh
    let spieler: Vec<(u32, &crate::world::Player)> = elf.iter().filter_map(|&id| w.players.iter().find(|p| p.id == id).map(|p| (id, p))).collect();
    let beste = spieler.iter().map(|(_, p)| p.ovr).fold(0.0f32, f32::max);
    let wert = |p: &crate::world::Player| -> f32 {
        let ja = |b: u64| if b != 0 && p.skills & b != 0 { 1.0 } else { 0.0 };
        30.0 * ja(binde) + 5.0 * ja(kampf) + if p.joined == 0 { 10.0 } else { 0.0 }
            + (p.age as f32 - 20.0).clamp(0.0, 12.0) * 20.0 / 12.0 + (20.0 - (beste - p.ovr)).clamp(0.0, 20.0)
            - if p.pos == "GK" { 25.0 } else { 0.0 } // roh
    };
    spieler.iter().max_by(|a, b| wert(a.1).total_cmp(&wert(b.1)).then(b.0.cmp(&a.0))).map(|x| x.0)
}

impl Career {
    pub fn new(mut world: World, own: usize, coach: &str) -> Career {
        // real potentials, wages, values, contracts and loans, once per career (tests keep the world's own values)
        let sofifa = if cfg!(test) || !world.players.iter().any(|p| p.db) { None } else { crate::sofifa::laden_aus(&crate::sofifa::ordner()).map(|(q, r)| world.sofifa_uebernehmen(&q, &r)) };
        world.wert_drift_messen(); // the level prices are measured against
        let name = world.clubs[own].name.clone();
        let save_name = karriere_name(&name.chars().filter(|c| c.is_alphanumeric()).take(16).collect::<String>());
        let rev = world.revenue(own);
        let big: Vec<usize> = world.leagues.iter().enumerate().filter(|(_, l)| ["ENGLAND_D1_LEAGUE", "SPAIN_D1_LEAGUE", "GERMANY_D1_LEAGUE", "ITALY_D1_LEAGUE", "FRANCE_D1_LEAGUE", "PORTUGAL_D1_LEAGUE"].contains(&l.key.as_str())).map(|(i, _)| i).collect();
        let own_league = world.clubs[own].league;
        for p in world.players.iter_mut() {
            if p.team < 0 { continue; }
            if p.team == own as i32 { p.know = 1.0; continue; }
            let lg = world.clubs[p.team as usize].league;
            // markt.base_know 0.35 for famous players and top leagues, staff base_know 0.25; own league better known (estimated 0.55)
            p.know = if lg == own_league { 0.55 } else if p.ovr >= 80.0 || big.contains(&lg) { 0.35 } else { 0.1 };
        }
        let mut c = Career {
            spieler_details: Default::default(), own, coach: coach.to_string(), save_name, formation: 0, frei: vec![], xi: vec![], bank: vec![],
            tactic: Tactic { angriff: 0, aufbau: 0, breite: 0, abwehr: 0, pressing: 0, linie: 5, kompakt: 5, haltung: 1, stellung: 0, kontrolle: 0 },
            t9: Default::default(), formation_ball: None, formation_gegen: None, frei_ball: vec![], frei_gegen: vec![], anweisungen: [0; 4], raten: vec![], boni: vec![],
            plan: [3, 3, 2, 3, 4, 0, 0], co_lineup: false, co_training: false, co_press: false, zst: Default::default(), belastungsplan: Default::default(), erlaubnis: None, erlaubnis_ab: 0, wissen_info: Default::default(), gesehen_spiele: Default::default(), auftraege: vec![], auftrag_id: 0, analyst_liste: vec![], probetrainings: vec![], aufstellung_kriterien: 1, vorfall_zuletzt: Default::default(), autosave: 0, aus: vec![], werte_standard: 2, transferrekorde: Default::default(), vorab: None, vorab_pokal: None, sandbox: vec![], sandbox_aktiv: None, schule: Default::default(), sichtung_saison: 0, jugend_tor: false, trainees_ab: 0, plan_b: Default::default(), duelle: vec![], msg_id: 0, praesidium: vec![], praesidium_verein: 0, nebenziele: vec![], rel_cache: Default::default(), anbahnung: vec![], dl_stunde: 0, rivalen: vec![], rekordhalter: None, rekord_gemeldet: vec![], sd_einwaende: vec![], hz_wirkung: 0.0, wochenplan: Default::default(), tr_gewinn: vec![], tr_verletzt: 0,
            co_name: [crate::inhalt::t("ui.game.thomas_brueck"), crate::inhalt::t("ui.game.mehmet_ayd_n"), crate::inhalt::t("ui.game.rafael_ortega"), crate::inhalt::t("ui.game.sven_lindqvist"), crate::inhalt::t("ui.game.marco_ferri")][own % 5].to_string(),
            rueckblick: Default::default(), inbox: vec![], feed: vec![], merkliste: vec![], notizen: Default::default(), moral_verlauf: Default::default(), db_live: true, akzent_wappen: true, kaderregeln: true, liga_nicht: Default::default(), meilensteine: vec![], ms_start: None, spieler_ms: None, titel_gefeiert: 0, feiern: vec![], ingame_bilder: vec![], momente: vec![], marktstatus: vec![], liste_ab: vec![], berater_bez: vec![], db_zuletzt: String::new(), fl27_auto_ende: false, vorgaben_gesetzt: vec![], db_nach_spiel_aus: false, wirkung: None, pool_antworten: vec![], pool_rauschen: vec![], pool_zuletzt: vec![], pool_gezeigt: vec![], pool_ketten: vec![], pool_folgen: vec![], erste_woche: [false; 5], erste_woche_aus: false, erste_woche_ab: crate::date::KARRIERE_START, verlauf: vec![], spiele: vec![], spieler_saison: vec![], noten_verlauf: Default::default(), ml_tore_ausstehend: false, fl27_saison: Default::default(), fl27_team: vec![], ehrungen: vec![], elf_der_woche: vec![], letzte_elf: vec![], lesezeichen: vec![], klauseln_gesaet: false, termine: vec![], touren: vec![], teamevents: vec![], event_punkte: vec![], db_abdruck: 0, db_unruhe: None, db_schreibvorgaenge: 0, db_zeiten: String::new(), db_hinweis: false, fl27_letzte: (0, 0, 0), live_aenderung: Default::default(), fl27_offen: false, live_nachladen: vec![], live_stand: 0, koop_suche: None, koop_angebote: vec![], vorkauf: vec![], welt_post: (0, 0), suchprofile: vec![], vorvertraege: vec![], sondierungen: vec![], ansprache_vor: None, gemeldet: None, ansprachen: vec![], welt_tag: vec![], strom_log: vec![], wg: Default::default(), spielplan_gemeldet: 0, bedingungen: vec![], geschichten: Default::default(), kredite: vec![], undo: None, geplant: vec![], trainerprofil: Default::default(), ki_fotos: vec![], angebot_ligen: vec![], unverkaeuflich: vec![], krise: Default::default(), neubau: Default::default(), stadion: Default::default(), stadien_alt: Default::default(), experten_platz: None, negs: vec![], scouts: vec![
                Scout { name: crate::inhalt::t("ui.game.erik_haldorsen").into(), q: 6, league: Some(own_league), pos: 0, watch: None, seen: 0, p: None, pause: false },
                Scout { name: crate::inhalt::t("ui.game.bruno_valente").into(), q: 4, league: None, pos: 0, watch: None, seen: 0, p: None, pause: false },
            ],
            ticket: 1, merch: 1, fans: 60.0, media: 50.0, warned: false, ultimatum: None, ultimatum_ab: None, lockruf_bis: 0, bleibt_bis: 0, bitten: vec![], gehalt_plus: 0.0, ruhe_bis: 0, verhandlungstempo: if cfg!(test) { 0 } else { TEMPO_NEU }, infra_topf: None, stab_alt: vec![], gala: vec![], preise: vec![], preis_kand: vec![], preis_kand_saison: 0, titelpraemie_bis: 0, thema_wettbewerb: false, privat: Default::default(), meldungen: vec![], start_stamina: false, direktstart: false, schnellstart: false, salz: if cfg!(test) { String::new() } else { format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())) }, fl27_trotzdem: false, fl27_neustart: false, spielminuten: 0, trikotwahl: None, wetter_wahl: 0, tageszeit_wahl: 0, schwierigkeit: 0, anpfiff_fest: false, drama: 0, tempo: tempo_standard(), vfristen: vec![], wm: Default::default(), ds_nicht_erinnern: false, ohne_ki_vorvertraege: false, ohne_ki_klauseln: false, ki_transfers: 0, boykott_bis: 0, marktwert_aera: 0, datenpakete: vec![], auslosungen: vec![], auslosung_gesehen: vec![], fired: false,
            mgr_rep: (world.clubs[own].rep * 0.6 + 10.0).min(80.0), mgr_wage: (rev * 0.004).max(120000.0), mgr_money: 0.0, mgr_since: abs_day(world.season, world.day), kalender: crate::saisonjuli::STAND,
            book: vec![], balance_hist: vec![world.clubs[own].balance], youth: Default::default(), history: vec![],
            transfer_budget: 0.0, echt: vec![], szenario: None, last_result: None, press: None, hard_streak: 0, results: vec![], fl27_erlaubt: false, fl27_bestaetigt: false, fl27_spiele: vec![], fl27_cpk: String::new(), fl27_welt: String::new(), mensch: Default::default(), wi: Default::default(), me: Default::default(), stab: vec![], stab_abwerbung_zuletzt: crate::date::KARRIERE_START, std: Default::default(), mgr: Default::default(), mst: Default::default(), gespraech_termine: vec![],
            world,
        };
        crate::world::WERT_AERA.store(100, std::sync::atomic::Ordering::Relaxed); // a new career starts with the game's values
        c.world.leagues[own_league].detail = 0;
        c.world.trainer_ausstatten(Some(own));
        c.world.vereinsprofile_setzen();
        c.world.clubs[own].manager = coach.to_string();
        c.world.sportdirektoren_setzen();
        c.world.kader_zum_start(); // the national squads stand from the start (Fabian 26.11.)
        c.mensch.vertrag_bis = c.abs() + (crate::regeln::f("laufbahn", "vertrag.laufzeit_start_monate") * 30.4) as u32;
        c.mensch.charakter_modell = 1;
        c.psyche_an();
        c.wirtschaft_an();
        c.stab_an();
        c.academy_intake(30, true);
        c.make_youth_leagues();
        c.auto_lineup();
        let cl = c.world.clubs[own].clone();
        let goal = crate::tf!("ui.game.das_praesidium_erwartet_mindestens_platz", cl.goal_kind, cl.goal_pos);
        let tb = money(c.transfer_budget);
        c.msg(5, "Präsidium", &crate::tf!("station.neu.vorstellung.betreff", cl.name), &crate::tf!("ui.game.willkommen_der_verein_freut_sich", coach, goal, tb), Action::None); // roh
        let op = c.co_opinion();
        let co = c.co_name.clone();
        c.msg(1, &co, crate::inhalt::t("ui.game.erste_gedanken_zum_kader"), &op, Action::None);
        if let Some(b) = sofifa { let t = crate::tf!("ui.sofifa.text", b.gefunden, b.spieler, b.leihen, b.quelle); c.msg(5, &co, crate::inhalt::t("ui.sofifa.betreff"), &t, Action::None); }
        c.ligaregeln_laden();
        c.world.eigenes_land_spielen(own);
        c.wirtschaft_an();
        c.start_erwartung();
        c.nebenziele_setzen();
        c.umfeld_saisonstart();
        c.experten_tipp();
        // Konzept Scouting 1.1: the start knowledge is the base knowledge (stars known, small leagues unknown)
        for p in 0..c.world.players.len() { if c.world.players[p].team >= 0 && c.world.players[p].team != c.own as i32 { c.world.players[p].know = c.grundwissen(p); } }
        c
    }

    pub fn abs(&self) -> u32 { abs_day(self.world.season, self.world.day) }
    /// Remember the whole state before a day step or an own match (Undo).
    pub fn undo_merken(&mut self) { self.undo = None; self.undo = Some(Box::new(self.clone())); }
    /// Back to the remembered state, exactly; the save is written again so the file agrees.
    pub fn rueckgaengig(&mut self) -> bool {
        let Some(k) = self.undo.take() else { return false };
        // what the FL27 database holds is not undone with it: the difference is noticed and written again (live.rs)
        let db = (self.db_abdruck, self.db_unruhe);
        *self = *k;
        (self.db_abdruck, self.db_unruhe) = db;
        self.save_gemeldet();
        true
    }
    /// Undo leads to right before our match of today (not to another day, nor to a decision made after the match).
    pub fn undo_vor_spiel(&self) -> bool { self.undo.as_ref().is_some_and(|k| k.abs() == self.abs() && k.today_match().is_some()) }
    /// The score entered by hand as a match; Undo leads back to before it.
    pub fn hand_ergebnis(&mut self, stand: (u8, u8)) -> MatchResult { self.undo_merken(); self.prepare_match(Some(stand)) }
    /// Books our match from FL27 or from the entry by hand (`hand_ergebnis`); Undo leads back to before it. Also returns
    /// the other matches as they were shown, booked before ours like at a simulated match.
    pub fn eigenes_buchen(&mut self, p: crate::pages::KoOffen, vorgabe: Option<(bool, bool)>) -> (Vec<(usize, usize, MatchResult)>, Result<String, String>) {
        use crate::pages::KoOffen;
        if matches!(p, KoOffen::Doc(_)) { self.undo_merken(); }
        self.press = None;
        let parallel = if self.vorab.as_ref().is_some_and(|x| x.0 == self.abs()) { self.parallel_spielen() } else { vec![] };
        let r = match p {
            KoOffen::Doc(d) => self.apply_fl27(&d, vorgabe),
            KoOffen::Hand(res) => { self.world.ko_vorgabe = vorgabe; self.apply_own_match(res); self.world.ko_vorgabe = None; Ok(crate::inhalt::t("ui.pages.ergebnis_uebernommen").to_string()) }
        };
        (parallel, r)
    }
    pub fn club(&self) -> &Club { &self.world.clubs[self.own] }
    pub fn league(&self) -> usize { self.world.clubs[self.own].league }

    /// A message from the transfer department about the talks with player `p` (Fabian 24.11.: every move in a
    /// negotiation reaches the inbox, with a button to the talks).
    pub fn neg_msg(&mut self, p: usize, title: &str, body: &str) {
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), title, body, Action::None);
        self.inbox[0].art = crate::id("angebot").into(); // postkarten::Art::Angebot
        self.inbox[0].spieler = vec![p];
    }
    pub fn msg(&mut self, cat: u8, from: &str, title: &str, body: &str, action: Action) {
        self.msg_id += 1;
        let mut m = Msg { vereine: vec![], id: self.msg_id, day: self.world.day, season: self.world.season, cat, from: from.into(), title: title.into(), body: body.into(), read: false, action, done: false, pflicht: 0, stufe: 0, frist: 0, faden: String::new(), art: String::new(), spieler: vec![], karte: String::new(), werte: vec![], sammel: None, spieltag: None, herkunft: 0 };
        self.einstufen(&mut m);
        // no repeats (Fabian 22.11.): the same message again replaces the older one; an unanswered half-time or
        // mind-games question is replaced by the next match's, the same rumour or advice by the newer one
        let abs = self.abs();
        // contract talks are one family per club ("jobverh:club")
        let familie = |a: &Action| match a { Action::Wahl { art, .. } if art.starts_with("jobverh") => Some(art.clone()), Action::Wahl { art, .. } => art.split(':').next().map(|x| x.to_string()), _ => None };
        let neu_fam = familie(&m.action);
        self.inbox.retain(|o| {
            let alter = abs.saturating_sub(o.season * crate::date::SEASON_DAYS + o.day);
            let gleich = o.title == m.title && o.body == m.body && alter <= 30;
            let ersetzt = neu_fam.is_some() && familie(&o.action) == neu_fam && neu_fam.as_deref().is_some_and(|f| matches!(f, "halbzeit" | "mind") || f.starts_with("jobverh"));
            let gleiches_thema = alter <= 30 && familie(&o.action) == neu_fam && matches!(neu_fam.as_deref(), Some("geruecht" | "rat")) && (o.title == m.title || o.body == m.body);
            !(gleich || ersetzt || gleiches_thema)
        });
        self.inbox.insert(0, m);
        self.posteingang_deckeln();
    }
    /// Inbox cap: over 300 the oldest read messages without an open decision go first; unread messages and open
    /// decisions stay. 600 is the emergency brake.
    fn posteingang_deckeln(&mut self) {
        let mut zuviel = self.inbox.len().saturating_sub(300);
        let mut i = self.inbox.len();
        while zuviel > 0 && i > 0 {
            i -= 1;
            let m = &self.inbox[i];
            if m.read && (m.done || matches!(m.action, Action::None)) { self.inbox.remove(i); zuviel -= 1; }
        }
        self.inbox.truncate(600);
    }
    /// Whether a headline concerns the career (Medien-Konzept 2.2, Fabian 23.11.: the ticker only from competitions that
    /// interest us, the top five leagues always): the own club, its league and the country's next tiers, the top-five first
    /// divisions, the cups and European competitions the own club plays in. Everything else is "fern" and makes no news.
    pub fn nachricht_relevant(&mut self, head: &str) -> bool {
        let key = (self.world.season, self.own, self.world.cups.len());
        if self.rel_cache.0 != key || self.rel_cache.1.is_empty() {
            let own = &self.world.clubs[self.own];
            let lo = &self.world.leagues[own.league];
            let top5 = [crate::id("England"), crate::id("Spanien"), crate::id("Italien"), crate::id("Deutschland"), crate::id("Frankreich")];
            let ligen: Vec<usize> = (0..self.world.leagues.len()).filter(|&l| {
                let lg = &self.world.leagues[l];
                l == own.league || (lg.land == lo.land && lg.stufe <= lo.stufe.saturating_add(1)) || (lg.stufe == 1 && top5.contains(&lg.land.as_str()))
            }).collect();
            let mut vereine: Vec<usize> = ligen.iter().flat_map(|&l| self.world.leagues[l].teams.iter().copied()).collect();
            // big clubs anywhere (Fabian 23.11.: Bayern doesn't care about Al Shabab); cups only bring their clubs of the own country
            let gross = crate::regeln::f("medien", "relevanz.grosser_verein_ab");
            vereine.extend((0..self.world.clubs.len()).filter(|&c| self.world.clubs[c].level >= gross));
            for cup in self.world.cups.iter().filter(|c| c.teams.contains(&self.own)) { vereine.extend(cup.teams.iter().copied().filter(|&t| !self.world.ist_amateur(t) && crate::cups::country(&self.world.leagues[self.world.clubs[t].league]) == crate::cups::country(lo))); }
            vereine.push(self.own);
            let mut namen: Vec<String> = vereine.into_iter().map(|c| self.world.clubs[c].name.clone()).collect();
            namen.sort(); namen.dedup();
            self.rel_cache = (key, namen);
        }
        self.rel_cache.1.iter().any(|n| head.contains(n.as_str()))
    }
    /// Which outlet writes a headline (Fabian 23.11.: all outlets of the media pool, each in its style, and the local paper):
    /// the country of the club named, the kind of story (rumour, transfer, own club, league) and a variant that does not
    /// repeat. Returned as "layout|name" (pages.rs artikel_karte).
    pub fn medium_fuer(&mut self, head: &str, text: &str) -> String { self.medium_fuer_mit(head, text, false) }
    /// As `medium_fuer`; `ist_transfer` marks a move whatever words the headline uses (any language).
    pub fn medium_fuer_mit(&mut self, head: &str, text: &str, ist_transfer: bool) -> String {
        let w = |k: &str| crate::regeln::wert("medien", &format!("webblog_regeln.{k}")).as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>()).unwrap_or_default();
        let alles = format!("{head} {text}");
        let transfer = ist_transfer || w("transfer_woerter").iter().any(|x| alles.contains(x));
        let geruecht = w("geruecht_woerter").iter().any(|x| alles.contains(x));
        let gross = alles.split_whitespace().zip(alles.split_whitespace().skip(1)).any(|(z, e)| e.starts_with(crate::id("Mio")) && z.replace(',', ".").trim_start_matches('(').parse::<f32>().map_or(false, |x| x >= crate::regeln::f("medien", "webblog_regeln.boulevard_ab_mio")));
        // the country of the first club the headline names, else the own one
        let own = self.club().name.clone();
        let eigen = head.contains(&own);
        let land = self.world.clubs.iter().enumerate().filter(|(_, c)| c.name.len() > 3 && head.contains(c.name.as_str())).map(|(k, _)| self.world.leagues[self.world.clubs[k].league].land.clone()).next().unwrap_or_else(|| self.world.leagues[self.league()].land.clone());
        let kurz = crate::medien::land_kuerzel(&land);
        let art = if geruecht || (transfer && gross) { "geruecht" } else if transfer { "transfer" } else if eigen { "eigen" } else { "liga" }; // roh
        let passt: &[&str] = match art { "geruecht" => &["boulevard", "tabloid_en", "datenportal", "tv"], "transfer" => &["datenportal", "serioes", "fachmagazin", "datenportal"], "eigen" => &["lokal", "fachmagazin", "tv", "boulevard", "podcast"], _ => &["fachmagazin", "serioes", "analyse", "tv", "podcast", "lokal"] }; // roh
        let mut kand: Vec<String> = crate::medien::medienpool_voll().iter().filter(|m| m.1 == kurz && passt.contains(&m.2.as_str())).map(|m| format!("{}|{}", m.2, m.0)).collect();
        // the own club also has its local paper and its fan blog
        if eigen { let k = crate::medien::kern_name(&own); kand.push(format!("lokal|{}", crate::tf!("ui.blog.lokal_name", k))); kand.push(format!("podcast|{}", crate::tf!("ui.blog.fanblog_name", k))); }
        if kand.is_empty() { kand = crate::medien::medienpool_voll().iter().filter(|m| m.1 == "INT" && m.2 != "reporter").map(|m| format!("{}|{}", m.2, m.0)).collect(); } // roh
        if kand.is_empty() { return "fachmagazin|kicker".into(); } // roh
        let i = self.variante(&format!("medium:{art}:{kurz}"), kand.len(), head);
        kand[i].clone()
    }
    pub fn news(&mut self, head: &str, text: &str) {
        if self.nachricht_relevant(head) { self.news_eintragen(None, head, text, false); }
    }
    /// A move between clubs: printed like `news`, marked as a transfer for the media page's filter.
    pub fn news_transfer(&mut self, head: &str, text: &str) {
        if self.nachricht_relevant(head) { self.news_eintragen(None, head, text, true); }
    }
    /// A headline that does not name its club (a player or the coach): whether it concerns us goes by the club itself.
    /// Returns whether it was printed.
    pub fn news_verein(&mut self, verein: usize, head: &str, text: &str) -> bool {
        let ja = self.verein_relevant(verein);
        if ja { self.news_eintragen(Some(verein), head, text, false); }
        ja
    }
    /// The own club's headline.
    pub fn news_eigen(&mut self, head: &str, text: &str) { self.news_verein(self.own, head, text); }
    /// The same filter as `nachricht_relevant`, for a club: it never lets in more clubs than the names do.
    pub fn verein_relevant(&mut self, verein: usize) -> bool {
        if verein == self.own { return true; }
        self.nachricht_relevant(""); // fills the cache
        self.world.clubs.get(verein).is_some_and(|c| self.rel_cache.1.contains(&c.name))
    }
    /// Whether a printed article still concerns us.
    pub fn artikel_relevant(&mut self, n: &News) -> bool { n.verein.is_some_and(|k| self.verein_relevant(k)) || self.nachricht_relevant(&n.head) }
    fn news_eintragen(&mut self, verein: Option<usize>, head: &str, text: &str, transfer: bool) {
        // the outlet is chosen by the club too
        let medium = match verein { Some(k) => { let mit = format!("{head} {}", self.world.clubs[k].name); self.medium_fuer_mit(&mit, text, transfer) } None => self.medium_fuer_mit(head, text, transfer) };
        let paper = medium.split_once('|').map(|x| x.1.to_string()).unwrap_or_else(|| PAPERS[0].to_string());
        self.feed.insert(0, News { day: self.world.day, season: self.world.season, paper, medium, head: head.into(), text: text.into(), sammel: None, verein, transfer });
        if self.feed.len() > 200 { self.feed.truncate(200); }
    }
    pub fn unread(&self) -> usize { self.briefe().filter(|(_, m)| !m.read).count() }
    pub fn open_decisions(&self) -> usize { self.briefe().filter(|(_, m)| !m.done && m.action != Action::None && !matches!(m.action, Action::Report { .. })).count() }

    pub fn squad(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self.world.clubs[self.own].squad.iter().copied().filter(|&p| self.world.players[p].youth == 0).collect();
        v.sort_by(|a, b| {
            let (pa, pb) = (&self.world.players[*a], &self.world.players[*b]);
            (part_of(&pa.pos), -(pa.ovr as i32)).cmp(&(part_of(&pb.pos), -(pb.ovr as i32)))
        });
        v
    }
    pub fn youth_squad(&self, age_group: u8) -> Vec<usize> {
        let mut v: Vec<usize> = self.world.clubs[self.own].squad.iter().copied().filter(|&p| self.world.players[p].youth == age_group).collect();
        v.sort_by(|a, b| self.world.players[*b].ovr.partial_cmp(&self.world.players[*a].ovr).unwrap());
        v
    }
    pub fn in_window(&self) -> Option<(u32, u32)> {
        WINDOWS.iter().copied().enumerate().find(|(i, (a, b))| self.world.day >= *a && self.world.day <= *b && !(*i == 0 && self.world.sommerfenster_aus == Some(self.world.season))).map(|x| x.1)
    }
    /// A deadline of `tage` days, never past the end of the open window (Fabian 24.11.: on deadline day nobody says
    /// "I'll get back to you in four days"); 0 = today.
    pub fn frist(&self, tage: u32) -> u32 { self.in_window().map_or(tage, |(_, b)| tage.min(b - self.world.day)) }
    /// "in 3 days" or "by tonight" for a deadline of `tage` days.
    pub fn frist_text(&self, tage: u32) -> String { if tage == 0 { crate::inhalt::t("ui.frist.heute").into() } else { crate::tf!("ui.frist.tage", tage) } }

    // ------------------------------------------------------------ fixtures
    /// All own matches of the season (league, cups, Europe), by day.
    pub fn own_fixtures(&self) -> Vec<(Wo, Fixture)> {
        let l = self.league();
        let mine = |f: &Fixture| f.h == self.own || f.a == self.own;
        let mut v: Vec<(Wo, Fixture)> = self.world.leagues[l].fixtures.iter().filter(|f| mine(f)).map(|f| (Wo::Liga(l), *f)).collect();
        // a cup match against an amateur club is simulated with the cup (pokalregeln.rs), never an own match day
        let echt = |f: &Fixture| !self.world.ist_amateur(f.h) && !self.world.ist_amateur(f.a);
        for (ci, c) in self.world.cups.iter().enumerate() { v.extend(c.fx.iter().filter(|x| mine(&x.f) && echt(&x.f)).map(|x| (Wo::Pokal(ci), x.f))); }
        v.sort_by_key(|x| x.1.day);
        v
    }
    /// The own cup ties against an amateur club, by cup: FL27 has no such side, so the cup day simulates them. For the
    /// calendar and the inbox only, never an own match day (own_fixtures, today_match, next_termin leave them out).
    pub fn simulierte_spiele(&self) -> Vec<(usize, &crate::cups::CupFx)> {
        let w = &self.world;
        w.cups.iter().enumerate().flat_map(|(ci, c)| c.fx.iter().map(move |x| (ci, x)))
            .filter(|(_, x)| x.f.h == self.own && w.ist_amateur(x.f.a) || x.f.a == self.own && w.ist_amateur(x.f.h)).collect()
    }
    /// The result of such a tie, why it was not played, and who goes through.
    fn simuliertes_spiel_melden(&mut self, ci: usize, f: Fixture) {
        let cup = &self.world.cups[ci];
        let Some(x) = cup.fx.iter().find(|x| (x.f.day, x.f.h, x.f.a) == (f.day, f.h, f.a) && x.f.hg >= 0) else { return };
        let gegner = if f.h == self.own { f.a } else { f.h };
        let name = |k: usize| self.world.club(k).name.clone();
        let mut titel = crate::tf!("ui.post.ergebnis_text", name(f.h), x.f.hg, x.f.ag, name(f.a));
        if let Some((ph, pa)) = x.pens { titel = format!("{titel} ({})", crate::tf!("ui.vk.elfmeter", ph, pa)); }
        let mut text = crate::tf!("ui.simspiel.text", name(gegner));
        // a first leg or a group match decides nothing yet; the final has its own title message
        if x.stage >= 20 && x.stage != 34 && x.leg != 1 {
            let weiter = self.world.winner_of(ci, x.stage, f.h, f.a) == self.own;
            text = format!("{text} {}", crate::inhalt::t(if weiter { "ui.simspiel.weiter" } else { "ui.simspiel.aus" }));
        }
        let von = cup.name.clone();
        self.msg(0, &von, &titel, &text, Action::None);
    }
    /// The own competitive matches after the first `ab` results (`results`), oldest first: day (abs) and S, U or N.
    /// Friendlies never count; `nur_liga`: only the league. `results` has no competition, so the fixtures say it.
    pub fn spiele_seit(&self, ab: usize, nur_liga: bool) -> Vec<(u32, char)> {
        let mut v = self.own_fixtures();
        v.retain(|x| x.1.hg >= 0);
        v.drain(..v.len().saturating_sub(self.results.len().saturating_sub(ab)));
        v.into_iter().filter(|x| match x.0 { Wo::Liga(_) => true, Wo::Pokal(k) => !nur_liga && self.world.cups[k].kind != 6 })
            .map(|(_, f)| { let (g, k) = if f.h == self.own { (f.hg, f.ag) } else { (f.ag, f.hg) }; (abs_day(self.world.season, f.day), if g > k { 'S' } else if g < k { 'N' } else { 'U' }) })
            // a new coach does not answer for what the club played before him
            .filter(|x| x.0 >= self.mgr_since).collect()
    }
    /// S, U or N of the own competitive matches this season, oldest first: what runs, pressure and claims go by.
    pub fn ergebnisse(&self) -> Vec<char> { self.spiele_seit(0, false).into_iter().map(|x| x.1).collect() }
    /// How many of the last competitive matches in a row fit.
    pub fn serie(&self, passt: impl Fn(char) -> bool) -> usize { self.ergebnisse().into_iter().rev().take_while(|&x| passt(x)).count() }
    pub fn today_match(&self) -> Option<(Wo, usize)> {
        let d = self.world.day;
        let here = |f: &Fixture| f.day == d && f.hg < 0 && (f.h == self.own || f.a == self.own) && !self.world.ist_amateur(f.h) && !self.world.ist_amateur(f.a);
        let l = self.league();
        if let Some(i) = self.world.leagues[l].fixtures.iter().position(here) { return Some((Wo::Liga(l), i)); }
        self.world.cups.iter().enumerate().find_map(|(ci, c)| c.fx.iter().position(|x| here(&x.f)).map(|i| (Wo::Pokal(ci), i)))
    }
    /// Which own fixture this played result belongs to: the report stays open while the days go on.
    pub fn spiel_von(&self, res: &MatchResult) -> Option<(Wo, usize)> {
        let l = self.league();
        let passt = |f: &Fixture| (f.h, f.a) == (res.h, res.a) && f.hg == res.hg as i8 && f.ag == res.ag as i8 && f.day <= self.world.day;
        let liga = self.world.leagues[l].fixtures.iter().enumerate().map(|(i, f)| ((Wo::Liga(l), i), f));
        let pokal = self.world.cups.iter().enumerate().flat_map(|(k, c)| c.fx.iter().enumerate().map(move |(i, x)| ((Wo::Pokal(k), i), &x.f)));
        liga.chain(pokal).filter(|x| passt(x.1)).max_by_key(|x| x.1.day).map(|x| x.0)
    }
    pub fn fixture(&self, t: (Wo, usize)) -> Fixture {
        match t.0 { Wo::Liga(l) => self.world.leagues[l].fixtures[t.1], Wo::Pokal(c) => self.world.cups[c].fx[t.1].f }
    }
    /// Name of a competition, with the round for cups ("England-Pokal, Viertelfinale").
    /// Competition id of a match (for its logo).
    pub fn comp_cid(&self, w: Wo) -> Option<u16> {
        let key = match w { Wo::Liga(l) => &self.world.leagues[l].key, Wo::Pokal(c) => &self.world.cups[c].key };
        self.world.cids.get(key).copied()
    }
    pub fn comp_name(&self, t: (Wo, usize)) -> String {
        match t.0 {
            Wo::Liga(l) => self.world.leagues[l].anzeige(),
            Wo::Pokal(c) => { let cup = &self.world.cups[c]; format!("{}, {}", cup.name, cup.stufe_text(cup.fx[t.1].stage)) }
        }
    }
    /// Competition of the next own match (today or later) for the FL27 presets.
    pub(crate) fn next_termin(&self) -> Option<(Wo, usize)> {
        if let Some(t) = self.sandbox_aktiv.or_else(|| self.today_match()) { return Some(t); }
        let mut best: Option<((Wo, usize), u32)> = None;
        let l = self.league();
        let mine = |f: &Fixture| f.hg < 0 && f.day >= self.world.day && (f.h == self.own || f.a == self.own) && !self.world.ist_amateur(f.h) && !self.world.ist_amateur(f.a);
        for (i, f) in self.world.leagues[l].fixtures.iter().enumerate() { if mine(f) && best.map(|b| f.day < b.1).unwrap_or(true) { best = Some(((Wo::Liga(l), i), f.day)); } }
        for (ci, c) in self.world.cups.iter().enumerate() { for (i, x) in c.fx.iter().enumerate() { if mine(&x.f) && best.map(|b| x.f.day < b.1).unwrap_or(true) { best = Some(((Wo::Pokal(ci), i), x.f.day)); } } }
        best.map(|b| b.0)
    }
    /// The next own match from today on; one left unplayed in the past is no next match (loading sets it anew).
    pub fn next_match(&self) -> Option<Fixture> {
        self.own_fixtures().into_iter().map(|x| x.1).find(|f| f.hg < 0 && f.day >= self.world.day)
    }

    // ------------------------------------------------------------ lineup
    pub fn auto_lineup(&mut self) {
        let k = self.aufstellung_kriterien;
        let alt = self.xi.clone();
        let sq = self.squad();
        let schnitt = sq.iter().map(|&p| self.world.players[p].apps as f32).sum::<f32>() / sq.len().max(1) as f32;
        let w = &self.world;
        // Fabian 23.11.: the criteria the person picked, one or several (bit 0 strength … bit 6 young players)
        let bonus = |p: usize| -> Option<f32> {
            let wort = self.co_zuschlag(p)?;
            let pl = &w.players[p];
            let an = |b: u8| k & (1 << b) != 0;
            let mut b = wort;
            if !an(0) { b -= 0.6 * (pl.ovr - 60.0); }
            if an(1) { b += (pl.morale - 60.0) / 5.0; }
            if an(2) { b += (pl.fit - 85.0) / 3.0; }
            if an(3) && !pl.last.is_empty() { let l: Vec<f32> = pl.last.iter().rev().take(5).copied().collect(); b += (l.iter().sum::<f32>() / l.len() as f32 - 6.75) * 6.0; }
            if an(4) { b += if alt.contains(&p) { -4.0 } else { 2.0 }; }
            if an(5) { b += ((schnitt - pl.apps as f32) * 0.8).clamp(-5.0, 8.0); }
            if an(6) { b += (23.0 - pl.age as f32).max(0.0) * 1.5; }
            Some(b)
        };
        let (xi, _) = self.world.lineup_slots_mit(self.own, self.eigene_slots(), &[], &bonus);
        self.xi = xi.iter().map(|x| x.1).collect();
        // one keeper on the bench is enough here too: an earlier swap by hand kept the whole bench, a second one included
        let (w, mut tw) = (&self.world, false);
        self.bank.retain(|&p| w.players[p].pos != "GK" || !std::mem::replace(&mut tw, true)); // roh
    }
    /// The matchday bench next to the eleven `xi`: the coach's own picks first (when still free and fit), then a
    /// keeper if none, then the best by rating, up to the bench size of the rules. A second keeper only comes when
    /// nobody else is left (Kai 26.12.).
    pub fn bank_fuer(&self, xi: &[usize]) -> Vec<usize> {
        self.bank_waehlen(self.squad().into_iter().filter(|p| !xi.contains(p) && self.world.verfuegbar(*p) && !self.liga_gesperrt(*p)).collect(), &self.bank)
    }
    /// The other side's formation against us as FL27 gets it, (code, depth, width) × 11: his coach's choice, else the
    /// world's own; None without a game world.
    pub(crate) fn gegner_plaetze(&self, club: usize) -> Option<Vec<(u8, u8, u8)>> {
        // a club whose coach has no formation plays the world's own, which FL27 keeps (read once per world and club)
        thread_local! { static WELT_FORMATION: std::cell::RefCell<((std::path::PathBuf, u32), Option<Vec<(u8, u8, u8)>>)> = Default::default(); }
        self.world.formation_wahl(club, self.own, self.abs()).filter(|f| f.len() == 11).or_else(|| WELT_FORMATION.with(|m| {
            if self.fl27_welt.is_empty() { return None; }
            let k = (self.welt(), self.world.clubs[club].id);
            let mut m = m.borrow_mut();
            if m.0 != k { m.1 = fl27::formation_satz(&k.0.join("common/etc/pesdb"), k.1, 0); m.0 = k; } // roh
            m.1.clone()
        }))
    }
    /// The roles and board spots of that formation; without one the simulation's 4-3-3.
    pub(crate) fn gegner_lage(&self, club: usize) -> ([&'static str; 11], [(f32, f32); 11]) {
        let (mut slots, mut lagen) = (crate::world::formation_slots(0), crate::world::formation_spots(0));
        for (i, x) in self.gegner_plaetze(club).into_iter().flatten().enumerate() { slots[i] = crate::pesdb::POS[(x.0 as usize).min(12)]; lagen[i] = (x.2 as f32 / 104.0, x.1 as f32 / 47.0); }
        (slots, lagen)
    }
    /// His eleven in FL27, picked for that formation. The simulation's eleven is a 4-3-3: put on the places of a back
    /// three it had a winger as third centre-back and a real one on the bench (Discord 25.12.).
    pub(crate) fn gegner_elf(&self, club: usize) -> Vec<(String, usize, f32)> { self.gegner_aufstellung(club).0 }
    /// The other side's bench next to its eleven `xi`, by the same rules and size. Off its league list he may still sit
    /// there in a cup, as in the simulation.
    pub(crate) fn gegner_bank(&self, club: usize, xi: &[usize]) -> Vec<usize> {
        let (w, pokal) = (&self.world, matches!(self.next_termin(), Some((Wo::Pokal(_), _))));
        self.bank_waehlen(w.clubs[club].squad.iter().copied().filter(|p| !xi.contains(p) && w.players[*p].youth == 0 && w.verfuegbar(*p) && w.spielberechtigt(*p, club) && (pokal || w.nicht_gemeldet.get(p) != Some(&club))).collect(), &[])
    }
    fn bank_waehlen(&self, mut frei: Vec<usize>, wahl: &[usize]) -> Vec<usize> {
        let n = self.wechsel_regel().bank as usize;
        frei.sort_by(|a, b| self.world.players[*b].ovr.partial_cmp(&self.world.players[*a].ovr).unwrap());
        let mut bank: Vec<usize> = wahl.iter().copied().filter(|p| frei.contains(p)).take(n).collect();
        if !bank.iter().any(|&p| self.world.players[p].pos == "GK") { if let Some(&k) = frei.iter().find(|&&p| self.world.players[p].pos == "GK") { if bank.len() == n { bank.pop(); } bank.push(k); } } // roh
        frei.sort_by_key(|&p| self.world.players[p].pos == "GK"); // roh
        for &p in &frei { if bank.len() >= n { break; } if !bank.contains(&p) { bank.push(p); } }
        bank
    }
    /// The substitution rules of the own match: today's, else the next one (ligaregeln.toml).
    pub fn wechsel_regel(&self) -> crate::ligaregeln::WechselRegel {
        match self.next_termin() {
            Some(t) => self.world.wechsel_regel(if let Wo::Pokal(ci) = t.0 { Some(ci) } else { None }, self.fixture(t).h),
            None => self.world.wechsel_regel(None, self.own),
        }
    }
    pub fn current_xi(&self) -> Vec<(String, usize, f32)> {
        // whoever is not registered for the next match gives his place up like an injured player, whichever way he got it
        let zu = self.liga_gesperrte();
        let wahl: Vec<usize> = self.xi.iter().map(|&p| if zu.contains(&p) { usize::MAX } else { p }).collect();
        self.world.lineup_slots_mit(self.own, self.eigene_slots(), &wahl, &|p| (!zu.contains(&p)).then_some(0.0)).0
    }
    /// The own spots on the tactics board: freely moved ones, else the formation's.
    pub fn eigene_spots(&self) -> [(f32, f32); 11] {
        if self.frei.len() == 11 { let mut a = [(0.0, 0.0); 11]; for i in 0..11 { a[i] = self.frei[i]; } a } else { crate::world::formation_spots(self.formation) }
    }
    /// Spots and slot roles of set `k` (0 kick-off, 1 with the ball, 2 against it): free placement first, then the
    /// chosen formation, else the kick-off one.
    pub fn satz_frei(&mut self, k: u8) -> &mut Vec<(f32, f32)> { match k { 1 => &mut self.frei_ball, 2 => &mut self.frei_gegen, _ => &mut self.frei } }
    pub fn satz_spots(&self, k: u8) -> [(f32, f32); 11] {
        let (frei, f) = match k { 1 => (&self.frei_ball, self.formation_ball), 2 => (&self.frei_gegen, self.formation_gegen), _ => return self.eigene_spots() };
        if frei.len() == 11 { let mut a = [(0.0, 0.0); 11]; a.copy_from_slice(frei); a } else { f.map(|f| { let z = crate::world::formation_spots(f); satz_folge(&self.eigene_spots(), &z).map(|j| z[j]) }).unwrap_or_else(|| self.eigene_spots()) }
    }
    pub fn satz_slots(&self, k: u8) -> [&'static str; 11] {
        let (frei, f) = match k { 1 => (&self.frei_ball, self.formation_ball), 2 => (&self.frei_gegen, self.formation_gegen), _ => return self.eigene_slots() };
        if frei.len() == 11 { crate::world::rollen_aus_lagen(frei) } else { f.map(|f| { let s = crate::world::formation_slots(f); satz_folge(&self.eigene_spots(), &crate::world::formation_spots(f)).map(|j| s[j]) }).unwrap_or_else(|| self.eigene_slots()) }
    }
    /// The own slot roles: from the spots when players were moved freely, else the formation's.
    pub fn eigene_slots(&self) -> [&'static str; 11] {
        if self.frei.len() == 11 { crate::world::rollen_aus_lagen(&self.frei) } else { crate::world::formation_slots(self.formation) }
    }
    pub fn team_strength(&self) -> f32 {
        let xi = self.current_xi();
        xi.iter().map(|x| x.2).sum::<f32>() / xi.len().max(1) as f32 + self.world.fam_bonus(self.own) - self.duos_schnitt(&xi)
    }
    /// The own eleven's mean as SHOWN: the mean of the numbers on the cards.
    pub fn elf_anzeige(&self) -> f32 { let g = self.gesamt_elf(&self.current_xi()); g.iter().map(|x| x.wert).sum::<f32>() / g.len().max(1) as f32 }
    /// Co-trainer advice in football language: where his best XI differs from the user's.
    pub fn co_opinion(&self) -> String {
        let (best, _) = self.world.lineup_slots_mit(self.own, self.eigene_slots(), &[], &|p| self.co_zuschlag(p));
        let mine = self.current_xi();
        let mut tips = vec![];
        // he compares the numbers shown on the slot
        let kraft = |p: usize, slot: &str| crate::wertung::karte(&self.world, p, slot);
        for (i, (slot, p, _)) in mine.iter().enumerate() {
            if let Some((_, b, _)) = best.get(i) {
                let fremd = crate::world::platz_stufe(&self.world.players[*p], slot) >= 2 && self.world.players[*b].pos == *slot;
                if b != p && (kraft(*b, slot) > kraft(*p, slot) + 2.0 || fremd) && !mine.iter().any(|m| m.1 == *b) && !self.co_wort(*p, true) && !self.co_wort(*b, false) {
                    let (pp, bp) = (&self.world.players[*p], &self.world.players[*b]);
                    let why = if pp.fit + 15.0 < bp.fit { crate::tf!("ui.game.ist_frischer_gegen", bp.name, format!("{:.0}", bp.fit), format!("{:.0}", pp.fit)) } else if pos_penalty(pp, slot) > 0.0 && bp.pos == *slot { crate::tf!("ui.game.ist_gelernter", bp.name, pos_de(slot)) } else { crate::tf!("ui.game.ist_im_moment_staerker", bp.name) };
                    tips.push(crate::tf!("ui.game.auf_wuerde_ich_statt_bringen", pos_de(slot), bp.name, pp.name, why));
                }
            }
        }
        let inj: Vec<String> = self.squad().iter().filter(|&&p| self.world.players[p].inj > 0).map(|&p| crate::tf!("ui.game.tage", self.world.players[p].name, self.world.players[p].inj)).collect();
        let mut s = if tips.is_empty() { crate::inhalt::t("ui.game.die_aufstellung_passt_so_ich").to_string() } else { tips.into_iter().take(3).collect::<Vec<_>>().join(" ") };
        if !inj.is_empty() { s += &crate::tf!("ui.game.verletzt_fehlen", inj.join(", ")); }
        let fam = self.world.clubs[self.own].fam;
        s += &crate::tf!("ui.game.die_mannschaft_ist", if fam >= 75.0 { crate::inhalt::t("ui.game.sehr_gut_eingespielt") } else if fam >= 55.0 { crate::inhalt::t("ui.game.gut_eingespielt") } else if fam >= 35.0 { crate::inhalt::t("ui.game.noch_nicht_eingespielt") } else { crate::inhalt::t("ui.game.ein_loser_haufen") });
        s
    }

    // ------------------------------------------------------------ own match
    /// Kick-off of the match on the ticker: Plan B waits for its minute (offen.rs).
    pub fn prepare_match_offen(&mut self) -> MatchResult {
        let an = std::mem::replace(&mut self.plan_b.an, false);
        let r = self.prepare_match(None);
        self.plan_b.an = an;
        r
    }
    pub fn prepare_match(&mut self, forced: Option<(u8, u8)>) -> MatchResult {
        if self.co_lineup { self.auto_lineup(); }
        self.elf_halten();
        let t = self.today_match().expect("no match today"); // roh
        // in Europe only the registered may play (Fabian 24.11., meldung.rs)
        self.meldung_pruefen(t.0);
        let f = self.fixture(t);
        if let (Wo::Pokal(ci), i) = t { self.world.neutral = self.world.cups[ci].fx[i].neutral; self.world.pokal_spiel = Some(ci); }
        // the eleven, then the bench: only the bench comes on (Kai 20.12.: reserves and unregistered came on)
        let ids: Vec<usize> = self.current_xi().iter().map(|x| x.1).collect();
        let mut elf = self.xi.clone();
        elf.resize(11, usize::MAX); // an empty place stays empty, the bench starts at 11
        elf.extend(self.bank_fuer(&ids));
        let own = Some((self.own, self.formation, elf, self.tactic.style()));
        // the settings act on both sides' expected goals (taktikwirkung.rs), the counter rules go into the report
        let gegner = if f.h == self.own { f.a } else { f.h };
        let (mut fe, fg, saetze) = self.taktik_wirkung(gegner);
        // a tight own ground (stadion.rs): a little more at home, only in CalcioM's own simulation
        if f.h == self.own && forced.is_none() && !self.world.neutral { fe *= 1.0 + self.stadion_heim(); }
        self.world.taktik_faktor = Some((self.own, fe, fg));
        self.gegner_elf_setzen(gegner);
        self.world.schiri_an = self.feature("schiri"); // roh
        self.ausdauer_setzen();
        self.wetter_setzen();
        self.eingespielt_vor_spiel();
        self.world.exverein = self.exverein_elf(f.h, f.a);
        self.standards_setzen();
        let mut res = self.world.play(f.h, f.a, 0, own, forced);
        // ours and the opponent's Plan B (gegnerplan.rs); their redraws rebuild the reason, so the sentences come after
        let plaene = if forced.is_none() { self.plaene_im_spiel(&mut res) } else { vec![] };
        let tiefe = if forced.is_none() { self.tiefe_satz(&res) } else { None };
        for s in saetze.iter().chain(plaene.iter()).chain(tiefe.iter()) { res.reason = format!("{} {s}", res.reason); }
        res
    }
    pub fn apply_own_match(&mut self, mut res: MatchResult) {
        self.ms_start_merken();
        self.standards_setzen();
        self.erste_woche_schritt(4);
        let fehlt = self.fehlende();
        // Konzept Scouting 1.1: whoever played against us stays in mind, +6 a match up to 60
        for &(p, _) in &res.minutes {
            if self.gehoert_uns(p) { continue; }
            let k = &mut self.world.players[p].know;
            if *k < 0.60 { *k = (*k + 0.06).min(0.60); }
        }
        let Some(t) = self.today_match() else { return };
        let comp = self.comp_name(t);
        // the crowd and the matchday money while the match still counts as today's (the result closes the fixture)
        let zuschauer = self.zuschauer_heute();
        let freundschaft = matches!(t.0, Wo::Pokal(ci) if self.world.cups[ci].kind == 6);
        if res.h == self.own && !freundschaft { self.heimspiel_buchen(); }
        let mut finale = None;
        // the yellow counts right after the match: the next round may let the UEFA ones expire
        let key = self.world.sperr_key(t.0);
        let gelbe = |w: &World, res: &MatchResult| -> std::collections::HashMap<usize, u8> { res.events.iter().filter_map(|e| Some((e.pid, w.players.get(e.pid)?.profil.gelbe.iter().find(|g| g.0 == key)?.1))).collect() };
        let gelb;
        match t.0 {
            Wo::Liga(l) => { self.world.apply_result(l, t.1, &res); gelb = gelbe(&self.world, &res); }
            Wo::Pokal(ci) => {
                let vorher = self.world.cups[ci].winner;
                self.world.finish_cup_match(ci, t.1, &mut res); gelb = gelbe(&self.world, &res); self.world.cup_progress(); self.pokal_praemie(ci);
                if vorher.is_none() && self.world.cups[ci].kind != 6 { finale = self.world.cups[ci].winner.map(|w| w == self.own); }
                if vorher.is_none() && self.world.cups[ci].winner == Some(self.own) && self.world.cups[ci].kind != 6 { self.siegerehrung(ci, &res); }
            }
        }
        if res.et { res.reason = crate::tf!("ui.game.nach_verlaengerung", res.reason, res.pens.map(|p| crate::tf!("ui.game.und_elfmeterschiessen", crate::cups::pens_score(p))).unwrap_or_default()); }
        else if let Some(p) = res.pens { res.reason = crate::tf!("ui.game.im_elfmeterschiessen", res.reason, crate::cups::pens_score(p)); }
        if !matches!(t.0, Wo::Liga(_)) { res.reason = crate::tf!("diagnose.schalter", comp, res.reason); }
        let home = res.h == self.own;
        // a friendly played in FL27 (kind 6) earns no match-day money or win bonus: friendlies are set to "Play in
        // FL27" by default since 0.5.2 and would otherwise fill the cash like league matches (economy test 26.11.)
        let (gf, ga) = if home { (res.hg, res.ag) } else { (res.ag, res.hg) };
        let opp = if home { res.a } else { res.h };
        let opp_name = self.world.clubs[opp].name.clone();
        let own_name = self.club().name.clone();
        let derby = self.world.derby(self.own, opp);
        if !freundschaft { self.duell_merken(opp, gf, ga); }
        let wb = match t.0 { Wo::Liga(l) => self.world.leagues[l].name.clone(), Wo::Pokal(c) => self.world.cups[c].name.clone() };
        self.statistik_buchen(&res, &wb, derby.is_some(), freundschaft);
        // Skill Points (skilltree.rs): friendlies (kind 6) count nothing, cups a little more, Europe more
        let faktor_wb = match t.0 { Wo::Liga(_) => 1.0, Wo::Pokal(ci) => match self.world.cups[ci].kind { 6 => 0.0, 1..=3 => crate::regeln::f("skilltree", "punkte.faktor_europa"), _ => crate::regeln::f("skilltree", "punkte.faktor_pokal") } };
        if faktor_wb > 0.0 { self.st_nach_spiel(&res, faktor_wb); }
        // Coaching Points for a win against a clearly stronger side, at most two a season (skilltree.toml [manager])
        if gf > ga && crate::mensch::kaderstaerke(&self.world, opp) - crate::mensch::kaderstaerke(&self.world, self.own) >= crate::regeln::f("skilltree", "manager.staerker_ab") {
            let s = self.world.season;
            let siege = self.meilensteine.iter().filter(|m| m.0.starts_with(&format!("cp_sieg:{s}:"))).count();
            if siege < crate::regeln::f("skilltree", "manager.sieg_staerker_max") as usize {
                self.meilensteine.push((format!("cp_sieg:{s}:{}", self.abs()), self.abs())); // roh
                self.cp_geben(crate::regeln::f("skilltree", "manager.sieg_staerker") as u8, &crate::tf!("ui.mst.grund.sieg", opp_name.clone()));
            }
        }
        // through on penalties is a win for the talk's goal
        let (ph, pa) = res.pens.unwrap_or_default();
        self.teamgespraech_auswertung(gf + (if home { ph > pa } else { pa > ph }) as u8, ga + (if home { pa > ph } else { ph > pa }) as u8);
        self.praemien_nach_spiel(&res, freundschaft);
        // the league's win bonus is income of the club (vereinswelt/service.py einnahmen „praemien“)
        if gf > ga && !freundschaft { let pr = (crate::regeln::f("vereinswelt", "einnahmen.praemie_sieg") as f64 + crate::regeln::f("vereinswelt", "einnahmen.praemie_sieg_je_ruf") as f64 * self.kraft()) * self.skala(); self.book(crate::inhalt::t("ui.game.siegpraemien"), pr); }
        let score = format!("{}:{}", res.hg, res.ag);
        let line = format!("{} – {} {}", self.world.clubs[res.h].name, self.world.clubs[res.a].name, score);
        self.results.push(format!("{} {}", if gf > ga { crate::id("S") } else if gf < ga { crate::id("N") } else { crate::id("U") }, line));
        if matches!(t.0, Wo::Liga(_)) { self.ziel_auffrischen(); }
        // the match just played counts for the plan and the ultimatum (they looked one match too late)
        if !freundschaft {
            self.krise_pruefen();
            self.ultimatum_spiele_pruefen();
            let heiss = derby.is_some() || self.rivale_verein(opp).is_some();
            self.umfeld_nach_spiel(opp, home, gf, ga, heiss, matches!(t.0, Wo::Liga(_)));
            self.rivalitaet_nach_spiel(&res, opp, gf, ga, finale);
        }
        if !freundschaft { self.elf_merken(&res, fehlt); }
        self.eingespielt_merken(&res, freundschaft);
        self.nach_spiel(&res);
        if !freundschaft { self.klima_nach_spiel(); }
        if !freundschaft { self.rekordjagd(); }
        self.story_takt();
        self.manager_nach_spiel();
        // the half-time talk happens on the ticker or in the FL27 live view (Fabian 22.11.), not in the inbox
        let best = res.ratings.iter().filter(|r| self.world.players[r.0].team == self.own as i32).max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).map(|r| (self.world.players[r.0].name.clone(), r.1));
        let mut body = format!("{} {}", line, res.reason);
        if let Some((n, r)) = &best { body += &crate::tf!("ui.game.bester_spieler_bei_uns_note", n, format!("{:.1}", r)); }
        // a few sentences on who played how (Fabian 23.11.): the weakest of ours and the decisive goal
        if let Some((n, r)) = res.ratings.iter().filter(|r| self.world.players[r.0].team == self.own as i32).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).map(|r| (self.world.players[r.0].name.clone(), r.1)) {
            if r <= 5.75 { body = format!("{body} {}", crate::tf!("sb2.schwach", n, format!("{r:.1}").replace('.', ","))); }
        }
        if gf != ga {
            let sieger_seite = if (gf > ga) == home { 0u8 } else { 1u8 };
            // the winners' goal one more than the losers have; an own goal carries the side it counts for
            if let Some(e) = res.events.iter().filter(|e| e.kind <= 1 && e.side == sieger_seite).nth(gf.min(ga) as usize) {
                let n = self.world.players[e.pid].name.clone() + if e.kind == 1 { crate::inhalt::t("ui.feier.eigentor") } else { "" };
                body = format!("{body} {}", crate::tf!("sb2.entscheidend", n, e.min));
            }
        }
        // our men sent off or at a yellow that bans: the report says how long and in which competition they are out
        let gelb_n = |p: usize| gelb.get(&p).copied().unwrap_or(0);
        let mut gesperrt: Vec<(usize, bool)> = res.events.iter().filter(|e| self.world.players.get(e.pid).is_some_and(|pl| pl.team == self.own as i32 && (e.kind == 3 || e.kind == 2 && self.world.gelb_spiele(e.pid, &key, gelb_n(e.pid), self.world.day) > 0))).map(|e| (e.pid, e.kind == 3)).collect();
        gesperrt.sort();
        gesperrt.dedup_by_key(|x| x.0);
        for &(p, rot) in &gesperrt {
            let (pl, was) = (&self.world.players[p], self.world.sperren_text(p));
            body = format!("{body} {}", if rot { crate::tf!("ui.sperre.satz", pl.name, was) } else { crate::tf!("ui.sperre.satz_gelb", pl.name, was, gelb_n(p)) });
        }
        let gesperrt: Vec<usize> = gesperrt.into_iter().map(|x| x.0).collect();
        if let Some((z, kap, voll)) = zuschauer.filter(|_| self.feature("zuschauer")) { // roh
            body += &crate::tf!("ui.zuschauer.bericht", crate::world::ganzzahl(z), if voll { crate::inhalt::t("ui.zuschauer.ausverkauft").to_string() } else { crate::tf!("ui.zuschauer.voll", (z * 100 / kap.max(1)).to_string()) });
        }
        if let Some(p) = crate::fl27werte::mann_des_spiels(&res).filter(|_| self.feature("mann_des_spiels")) { // roh
            body += &crate::tf!("ui.game.text", crate::tf!("ui.werte.mann_satz", self.world.players[p].name));
        }
        if self.feature("fl27_werte") { if let Some(s) = crate::fl27werte::satz(&self.world, &res, self.own) { body += &crate::tf!("ui.game.text", s); } } // roh
        if let Some(s) = self.exverein_tor(&res) { body += &crate::tf!("ui.game.text", s); }
        let an = self.analyse(&res);
        if !an.is_empty() { body += &crate::tf!("ui.game.text", an); }
        self.msg(0, crate::inhalt::t("bericht.titel"), &format!("{} {}", if gf > ga { crate::inhalt::t("ui.game.sieg") } else if gf < ga { crate::inhalt::t("ui.game.niederlage") } else { crate::inhalt::t("ui.game.remis") }, line), &body, Action::None);
        self.meldung_art(crate::pages::Art::Spiel, vec![]);
        self.laufarbeit(&res);
        // the paper's headline from a bag of context-rich variants (Fabian 23.11.: every report one of a kind): score,
        // opponent, the player of the match, the table position; the old three per result stay in the bag too
        let art = if gf > ga { "sieg" } else if gf < ga { "niederlage" } else { "remis" }; // roh
        let held = best.as_ref().map(|b| b.0.clone()).unwrap_or_else(|| own_name.clone());
        let platz = self.world.rank_of(self.own).to_string();
        let r = self.world.rng.next() as usize;
        // a friendly has its own headlines (no table, no points); a cup match leaves out the ones about the table
        // position or points, in every language (community report 21.12.)
        let pokal = matches!(t.0, Wo::Pokal(_)) && !freundschaft;
        let alt: Vec<String> = if gf > ga {
            vec![crate::tf!("ui.game.siegt_gegen", own_name, score, opp_name), crate::tf!("ui.game.drei_punkte_fuer", own_name), crate::tf!("ui.game.laesst_keine_chance", own_name, opp_name)]
        } else if gf < ga {
            vec![crate::tf!("ui.game.rueckschlag_fuer", own_name), crate::tf!("ui.game.entfuehrt_die_punkte", opp_name), crate::tf!("ui.game.fragen_nach_dem", own_name, score)]
        } else {
            vec![crate::tf!("ui.game.punkteteilung_zwischen_und", own_name, opp_name), crate::tf!("ui.game.tritt_auf_der_stelle", own_name), crate::inhalt::t("ui.game.ein_punkt_der_niemandem_weh").to_string()]
        };
        let head = if freundschaft {
            let basis = format!("ui.zt.testspiel.{art}");
            let i = self.variante(&format!("zt_testspiel_{art}"), crate::inhalt::varianten(&basis), &opp_name);
            crate::tf!(&crate::inhalt::variante_key(&basis, i), own_name.clone(), opp_name.clone(), score.clone(), held)
        } else {
            let basis = format!("ui.zt.spiel.{art}");
            let n = crate::inhalt::varianten(&basis);
            // the bag: the variants of the paper, then one slot (index n) for one of the old three per result
            let mut tasche: Vec<usize> = (0..=n).collect();
            let mut alt: Vec<String> = alt.into_iter().enumerate().filter(|(k, _)| !pokal || !ALT_PUNKTE.contains(&(art, *k))).map(|x| x.1).collect();
            if pokal { tasche.retain(|&i| i == n || !TABELLE_ODER_PUNKTE.contains(&crate::inhalt::variante_key(&basis, i).as_str())); }
            let j = self.variante(&format!("zt_{}_{art}", if pokal { "pokal" } else { "spiel" }), tasche.len(), &opp_name); // roh
            let i = tasche[j % tasche.len()];
            if i == n { alt.swap_remove(r % alt.len()) } else { crate::tf!(&crate::inhalt::variante_key(&basis, i), own_name.clone(), opp_name.clone(), score.clone(), held, platz) }
        };
        let mut text = res.reason.clone();
        if let Some(d) = derby { text = crate::tf!("diagnose.schalter", d, text); }
        if let Some((n, rr)) = best { if rr >= 8.0 { text += &crate::tf!("ui.game.herausragend", n); } }
        // the report in a paper's voice (Redaktions-Feed, redaktion.rs): lead, scorers, close and the coach's word around it
        let (blatt, text) = self.redaktion_spiel(&res, &wb, &text);
        let vorher = self.feed.len();
        self.news(&head, &text);
        if self.feed.len() > vorher || self.feed.first().is_some_and(|n| n.head == head) { self.feed[0].paper = blatt; self.feed[0].medium.clear(); }
        for (p, d) in &res.injuries {
            if self.world.players[*p].team == self.own as i32 {
                let pl = &self.world.players[*p];
                let n = pl.name.clone();
                let kopf = crate::tf!("ui.game.hat_sich_verletzt_er_faellt", pl.name, pl.inj_name, d);
                let t = format!("{}\n\n{}", kopf, if res.rueckfall.contains(p) { let k = self.vkey("ui.bl.rueckfall", &n); crate::tf!(&k, n.clone()) } else { self.verletzung_gruende(*p, true, *d) });
                self.msg(1, crate::inhalt::t("med.vg.absender"), &crate::tf!("ui.game.verletzung", n), &t, Action::None); self.meldung_art(crate::pages::Art::Verletzung, vec![*p]);
                self.behandlung_anbieten(*p);
                if !self.schwerer_ausfall(*p) { self.msg_sammeln(crate::id("verletzung"), Some(*p), &n); }
                self.redaktion_verletzung(*p, *d);
            }
        }
        // a red card or the fifth yellow of ours: the ban full screen (Fabian 29.11.)
        for p in gesperrt { self.feier_ausfall(p, true); }
        self.last_result = Some(res);
        self.presse_neu(true);
        self.spielaufgaben_verfallen();
    }

    pub fn book(&mut self, what: &str, v: f64) {
        self.world.clubs[self.own].balance += v;
        if let Some(b) = self.book.iter_mut().find(|b| b.0 == what) { b.1 += v; } else { self.book.push((what.to_string(), v)); }
    }

    // ------------------------------------------------------------ finances (vereinswelt.toml + FL split)
    fn month(&mut self) {
        let vorher: Vec<(String, f64)> = self.book.clone();
        let wages = self.world.wage_bill(self.own);
        let netto = self.wirtschaft_monat();
        self.kredite_monat();
        self.ffp_monat();
        let entl = self.leih_entlastung();
        // the second team runs through our books as its own post: its wages, its income and running costs
        let (zw_gehalt, zw_netto) = self.world.zweite_haushalt(self.own).unwrap_or((0.0, 0.0));
        self.book(crate::inhalt::t("vertraege.summe"), -(wages - zw_gehalt - entl) / 12.0);
        if zw_gehalt > 0.0 || zw_netto != 0.0 { self.book(crate::inhalt::t("ui.game.zweite_mannschaft"), (zw_netto - zw_gehalt) / 12.0); }
        self.mgr_money += self.mgr_wage / 12.0;
        self.privat_monat();
        let b = self.club().balance;
        self.balance_hist.push(b);
        if self.balance_hist.len() > 24 { self.balance_hist.remove(0); }
        for i in 0..self.world.clubs.len() {
            if i == self.own || self.world.zweite_von(self.own) == Some(i) { continue; }
            let w = self.world.wage_bill(i);
            // a second team's income and costs go to its parent club (its wages are in the parent's bill already)
            let kasse = self.world.erste_von(i).unwrap_or(i);
            let cl = &self.world.clubs[i];
            let d = (cl.tv + cl.gate + cl.comm - cl.opex - w + self.world.zuschuss(i)) / 12.0;
            self.world.clubs[kasse].balance += d;
        }
        self.fans_monat();
        self.stab_monat();
        self.netz_monat();
        // vereinswelt.toml [budget]: a share of the monthly surplus goes into the transfer budget, by board confidence
        let ueberschuss = netto - (wages - entl) / 12.0;
        let zuschuss = self.zuschuss_monat(ueberschuss);
        if zuschuss > 0.0 { self.book(crate::inhalt::t("ui.bitte.zuschuss"), zuschuss); }
        if ueberschuss > 0.0 && !self.world.amateur(self.own) { self.transfer_budget += ueberschuss * self.budget_anteil() as f64; }
        self.mgr_rep = self.trainerruf();
        if b < 0.0 {
            self.msg(3, crate::inhalt::t("ui.game.finanzabteilung"), crate::inhalt::t("ui.game.das_konto_ist_im_minus"), &crate::tf!("ui.game.der_kontostand_liegt_bei_das", money(b)), Action::None);
            self.klima(0.0, 0.0, -2.0, crate::inhalt::t("ui.game.das_konto_ist_im_minus"));
        }
        // the month's income and costs: the change of every booking line since last month (the book restarts each season)
        let (mut ein, mut aus) = (0.0, 0.0);
        for (n, x) in &self.book { let d = x - vorher.iter().find(|y| y.0 == *n).map(|y| y.1).unwrap_or(0.0); if d >= 0.0 { ein += d; } else { aus -= d; } }
        if !self.fired { self.wv_monat(ein, aus); }
        if !self.fired && self.mensch.vertrag_bis > 0 && self.abs() >= self.mensch.vertrag_bis { self.trainervertrag_ende(); }
    }

    // ------------------------------------------------------------ the day step
    pub fn end_day(&mut self) -> Result<(), String> {
        if self.fired { return Err(crate::inhalt::t("ui.game.du_bist_ohne_verein_nimm").into()); }
        if self.today_match().is_some() { return Err(crate::inhalt::t("ui.game.heute_ist_spieltag_erst_das").into()); }
        self.gespraeche_vorbei();
        // sandbox picks not played today are simulated below like every other match
        // a conference left half answered by the assistant before the fix 06.12.
        if self.co_press { self.presse_assistent(); }
        // the questions right after a match say "today": left open, they are over with the day
        if self.press.as_ref().is_some_and(|q| q.post) { self.press = None; }
        self.world.schiri_an = self.feature("schiri"); // roh
        if self.world.day % 7 == 0 || self.erlaubnis.is_none() && self.feature("arbeitserlaubnis") { self.erlaubnis_setzen(); } // roh
        self.ausdauer_setzen();
        self.wetter_setzen();
        self.eingespielt_stand();
        let heute = self.abs();
        self.vorvertraege_faellig();
        self.sandbox.retain(|x| x.3 > heute);
        self.sandbox_aktiv = None;
        // the coaches' formations from the world, once (only with a real world; returns at once when all have them)
        if !self.fl27_welt.is_empty() && self.world.trainer_an { let p = self.welt().join("common/etc/pesdb"); self.world.trainer_formationen(&p); }
        // yesterday's moves into the transfer log (the window view of every club)
        self.world.wechsel_pruefen();
        // the choice of a player type is ours alone: whoever left plays what he fills best
        for p in self.world.players.iter_mut().filter(|p| !p.profil.typ.is_empty() && p.team != self.own as i32) { p.profil.typ.clear(); }
        self.transferrekord_merken();
        self.bewerbungen_tag();
        self.auftraege_tag();
        self.probetraining_tag();
        self.raten_tag();
        let day = self.world.day;
        for l in 0..self.world.leagues.len() {
            let level = self.world.leagues[l].detail;
            for fi in 0..self.world.leagues[l].fixtures.len() {
                let f = self.world.leagues[l].fixtures[fi];
                if f.day != day || f.hg >= 0 { continue; }
                // a real result (live start, "Other matches follow reality") comes in as the score only: no invented scorers
                let res = match (self.vorab_ergebnis(l, fi), crate::livestart::echtes_ergebnis(self, f.h, f.a)) {
                    (Some(r), _) => r,
                    (None, Some((hg, ag))) => MatchResult { h: f.h, a: f.a, hg, ag, echt: true, ..Default::default() },
                    (None, None) => self.world.play(f.h, f.a, level, None, None),
                };
                self.world.apply_result(l, fi, &res);
            }
        }
        self.szenario_pruefen();
        let vorab = self.vorab.take().filter(|x| x.0 == self.abs());
        let vorab_pokal = self.vorab_pokal.take().zip(vorab.map(|x| x.1));
        for l in self.world.split_pruefen() {
            if l != self.league() && self.world.leagues[l].detail > 1 { continue; }
            let ln = self.world.leagues[l].anzeige();
            let t = self.world.split_fuer(l).map(|s| s.gruppen.iter().map(|g| crate::tf!("ui.game.plaetze", g.name, g.plaetze[0], g.plaetze[1])).collect::<Vec<_>>().join(", ")).unwrap_or_default();
            if l == self.league() { self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), &crate::tf!("ui.game.wird_geteilt", ln), &crate::tf!("ui.game.die_grundrunde_ist_vorbei_weiter", t), Action::None); }
            self.news(&crate::tf!("ui.game.wird_geteilt", ln), &t);
        }
        for l in self.world.endrunden_pruefen() {
            if l != self.league() { continue; }
            let ln = self.world.turnier_jetzt(l).filter(|_| self.world.leagues[l].turniere.len() > 1).map_or(self.world.leagues[l].anzeige(), |t| format!("{} – {}", self.world.leagues[l].anzeige(), self.world.leagues[l].turniere[t].regel.name));
            let runde = self.world.cups.iter().rev().find(|c| c.kind == 4 && c.key == self.world.leagues[l].key);
            let (k, dabei) = runde.map_or((0, false), |c| (c.teams.len(), c.teams.contains(&self.own)));
            let t = if dabei { crate::tf!("ui.game.die_hauptrunde_ist_vorbei_wir", k, ln) } else { crate::tf!("ui.game.die_hauptrunde_ist_vorbei_die", k, ln) };
            self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), crate::inhalt::t("ui.game.endrunde_beginnt"), &t, Action::None);
        }
        let meister_vorher: Vec<Option<usize>> = self.world.leagues.iter().map(|l| l.meister).collect();
        let turniere = |w: &World| -> Vec<(usize, usize, usize)> { w.leagues.iter().enumerate().filter(|l| l.1.turniere.len() > 1).flat_map(|(l, lg)| lg.turniere.iter().enumerate().filter_map(move |(t, x)| Some((l, t, x.meister?)))).collect() };
        let turniere_vorher = turniere(&self.world);
        let titles = self.world.titles.len();
        let simuliert = self.simulierte_spiele().into_iter().find(|(_, x)| x.f.day == day && x.f.hg < 0).map(|(ci, x)| (ci, x.f));
        self.world.cup_day_mit(day, self.own, vorab_pokal);
        if let Some((ci, f)) = simuliert { self.simuliertes_spiel_melden(ci, f); }
        self.boni_tag();
        // play-offs, playouts, relegation: real matches once the leagues are played (ligaregeln.rs)
        let eigene = |w: &World| w.cups.iter().filter(|c| c.kind == 5).flat_map(|c| c.fx.iter().map(move |x| (c, x))).filter(|(_, x)| x.f.h == self.own || x.f.a == self.own).count();
        let vorher = eigene(&self.world);
        self.world.entscheidungen_planen();
        if eigene(&self.world) > vorher {
            let own = self.own;
            if let Some((cn, x)) = self.world.cups.iter().filter(|c| c.kind == 5).flat_map(|c| c.fx.iter().map(move |x| (c.name.clone(), x.clone()))).filter(|(_, x)| (x.f.h == own || x.f.a == own) && x.f.hg < 0).min_by_key(|(_, x)| x.f.day) {
                let g = if x.f.h == own { x.f.a } else { x.f.h };
                let t = crate::tf!("ui.game.entscheidungen_text", cn, self.world.clubs[g].name, date::long(self.world.season, x.f.day));
                self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), crate::inhalt::t("ui.game.entscheidungen_beginnen"), &t, Action::None);
            }
        }
        // Apertura, Clausura, a sprint season: each has its own champion
        for (l, t, m) in turniere(&self.world).into_iter().filter(|x| !turniere_vorher.contains(x)) {
            let lg = &self.world.leagues[l];
            let (mn, ln, nah) = (self.world.clubs[m].name.clone(), format!("{} – {}", lg.anzeige(), lg.turniere[t].regel.name), lg.detail <= 1);
            if l == self.league() {
                let text = if m == self.own { crate::tf!("ui.game.gewinnt_die_endrunde_und_ist", mn, ln) } else { crate::tf!("ui.game.die_endrunde_ist_gespielt_ist", mn, ln) };
                self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), if m == self.own { crate::inhalt::t("ui.game.meister") } else { crate::inhalt::t("ui.game.endrunde_entschieden") }, &text, Action::None);
            }
            if l == self.league() || nah { self.news(&crate::tf!("ui.game.ist_meister_in", mn, ln), crate::inhalt::t("ui.game.sieger_der_endrunde")); }
        }
        let l = self.league();
        if let Some(m) = self.world.meister_sicher(l) { self.world.leagues[l].meister = Some(m); }
        for l in 0..self.world.leagues.len() {
            if self.world.leagues[l].turniere.len() > 1 { continue; }
            let Some(m) = self.world.leagues[l].meister.filter(|_| meister_vorher[l].is_none()) else { continue };
            let (mn, ln) = (self.world.clubs[m].name.clone(), self.world.leagues[l].anzeige());
            if l == self.league() {
                let endrunde = self.world.cups.iter().any(|c| c.kind == 4 && c.key == self.world.leagues[l].key);
                let t = if !endrunde { crate::tf!("ui.game.ist_meister_in", mn, ln) } else if m == self.own { crate::tf!("ui.game.gewinnt_die_endrunde_und_ist", mn, ln) } else { crate::tf!("ui.game.die_endrunde_ist_gespielt_ist", mn, ln) };
                let kopf = if m == self.own { crate::inhalt::t("ui.game.meister").to_string() } else if endrunde { crate::inhalt::t("ui.game.endrunde_entschieden").to_string() } else { t.clone() };
                self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), &kopf, &t, Action::None);
            }
            if l == self.league() || self.world.leagues[l].detail <= 1 { self.news(&crate::tf!("ui.game.ist_meister_in", mn, ln), crate::inhalt::t("ui.game.sieger_der_endrunde")); }
        }
        // international break: the nations nominate and play (nationalteams.rs); the own club feels it
        let fenster = self.world.laenderspielfenster(day);
        if !fenster.is_empty() {
            self.laenderspiel_folgen(&fenster);
            // our U21 call-ups in one message
            let u21: Vec<String> = self.squad().into_iter().filter(|p| self.world.nationalteams.iter().any(|t| t.u21.contains(p))).map(|p| format!("{} ({})", self.world.players[p].name, crate::nationen::name_anzeige(&self.world, self.world.players[p].nat))).collect();
            if !u21.is_empty() { self.msg(1, crate::inhalt::t("ui.nt.u21_absender"), &crate::tf!("ui.nt.u21_titel", u21.len()), &crate::tf!("ui.nt.u21_text", u21.join(", ")), Action::None); }
        }
        let reise = self.world.reise_rueckkehr(day);
        self.reise_folgen(&reise);
        for (name, jahr, gruppen) in self.world.turnier_auslosungen_tag() { self.turnier_auslosung_melden(&name, jahr, &gruppen); }
        let m = self.world.nat_turniere_tag();
        self.nat_folgen(m);
        let own = self.own;
        let mine: f64 = self.world.cup_money.iter().filter(|x| x.0 == own).map(|x| x.1).sum();
        if mine > 0.0 { self.world.clubs[own].balance -= mine; self.book(crate::inhalt::t("ui.game.praemien_europapokal"), mine); }
        if let Some(z) = self.world.zweite_von(own) {
            let unten: f64 = self.world.cup_money.iter().filter(|x| x.0 == z).map(|x| x.1).sum();
            if unten > 0.0 { self.world.clubs[own].balance -= unten; self.book(crate::inhalt::t("ui.game.zweite_mannschaft"), unten); }
        }
        self.world.cup_money.clear();
        for t in self.world.titles[titles..].to_vec() {
            let comp = crate::world::liga_anzeige(&t.comp);
            if t.club == own {
                let cn = self.club().name.clone();
                self.msg(0, "Präsidium", &crate::tf!("tb.ui.titel_n", comp), &crate::tf!("ui.game.gewinnt_den_wettbewerb_die_stadt", cn, comp), Action::None); // roh
                self.news(&crate::tf!("ui.game.holt_den_titel", cn, comp), crate::inhalt::t("ui.game.ein_abend_fuer_die_vereinsgeschichte"));
                self.mensch.titel += 1;
                self.klima(5.0, 3.0, 4.0, &crate::tf!("ui.game.titel_gewonnen", comp));
            } else if self.world.cups.iter().any(|c| c.name == t.comp && (1..=3).contains(&c.kind)) {
                let n = self.world.clubs[t.club].name.clone();
                self.news(&crate::tf!("ui.game.gewinnt_die", n, comp), crate::inhalt::t("ui.game.ein_triumph_auf_der_grossen"));
            }
        }
        self.saison_elfen_tag();
        self.training_day();
        self.ki_training_tag();
        self.world.ki_trainingsverletzungen(self.own);
        self.world.recover_all();
        self.psyche_tag();
        self.ent_tag();
        self.medizin_tag();
        self.beine_tag();
        self.sondierung_tag();
        self.geplante_wechsel();
        self.bedingungen_pruefen();
        self.geschichten_woche();
        self.neubau_tag();
        self.stadion_tag();
        if date::weekday(day) == 0 { self.week(); }
        if date::weekday(day) == 6 && day >= LEAGUE_START && day <= LEAGUE_END { self.youth_round(); }
        self.negotiations(None);
        self.drama_tag();
        self.medien_tag();
        self.stab_tag();
        self.zusagen_erinnern();
        self.merkliste_erinnern();
        self.posteingang_tag();
        self.koop_tag();
        self.story_tag();
        self.belastung_tag();
        self.umschulung_tag();
        self.privat_tag();
        self.anwerbung_tag();
        self.abwerben_tag();
        self.abwerbung_tag();
        self.talente_melden();
        self.streik_tag();
        // detailed clubs trade daily with reasons (kimarkt.rs), the rest weekly in the simple market
        // on deadline day the market ran hour by hour already (kimarkt.rs deadline_stunde)
        if self.dl_stunde == 0 { self.ki_markt_tag(); }
        self.negs_pruefen();
        self.redaktion_tag();
        self.vertragsfristen_tag();
        self.dl_stunde = 0;
        if let Some((a, _)) = self.in_window() { if (day - a) % 7 == 3 { self.market_round(); self.zweite_markt_woche(); } }
        else if day % 7 == 3 { self.angebote_woche(); }
        self.partner_leihanfragen_tag();
        if day % 3 == 1 { self.leihangebote_tag(); }
        if day > 0 && day % 30 == 0 { self.month(); self.leih_bericht(); self.sportdirektor_monat(); self.zufall_ereignisse_monat(); self.wg_monat(); if day >= 121 { self.board_check(); self.trainer_anderer_ligen(); } }
        self.leihen_tag();
        self.gala_tag();
        self.preise_tag();
        self.auslosungen_pruefen();
        if day == 270 { self.expiring_news(); }
        self.wg_ligatag();
        self.spielplan_melden();
        if let Some(dl) = self.ultimatum { if self.abs() >= dl { self.ultimatum_end(); } }
        if let Some(f) = self.next_match() { if f.day == day + 1 { self.gegnerbericht_senden(); self.mind_games_frage(); self.presse_neu(false); } }
        self.world.day += 1;
        if self.world.day >= date::SEASON_DAYS { self.season_end(); }
        self.sendung_tag(); // on the new day, so the conference before a match and the interview don't replace each other
        self.meilensteine_pruefen();
        self.meldung_erinnern();
        self.kaderlisten_tag();
        // planned talks of today reach the inbox
        let heute = self.abs();
        for (_, p, art) in self.gespraech_termine.iter().copied().filter(|x| x.0 == heute).collect::<Vec<_>>() {
            if self.world.players[p].team != self.own as i32 { continue; }
            let n = self.world.players[p].name.clone();
            let action = if art == 1 { Action::Expiring { pid: p } } else { Action::Report { pid: p } };
            self.msg(1, &n, &crate::tf!(if art == 1 { "ui.kal.vertrag_titel" } else { "ui.kal.gespraech_titel" }, n.clone()), &crate::tf!(if art == 1 { "ui.kal.vertrag_text" } else { "ui.kal.gespraech_text" }, n), action);
        }
        self.gespraech_termine.retain(|x| x.0 > heute);
        self.zustaendig_tag();
        self.belastungsplan_tag();
        // after the day's draws: a friendly on a day with a competitive match gives way (vorbereitung.rs)
        self.pflichtspiel_geht_vor();
        // the card „So hat es gewirkt“ is for the person's own talks; what happened during the day (co-trainer) doesn't pop up
        self.wirkung = None;
        Ok(())
    }

    pub(crate) fn training_day(&mut self) {
        if self.co_training { self.co_wochenplan(); } else { self.plan_uebernehmen(); }
        let wd = date::weekday(self.world.day);
        let u = self.plan[wd];
        let (fit, inj, _, fam) = unit_effect(u);
        let sq = self.world.clubs[self.own].squad.clone();
        let med = (2.0 - self.mgr_faktor(5)) * self.medizin_faktor() * (1.0 - crate::regeln::f("entwicklung", "stab.medizin_hebel") * (self.medizinqualitaet() - 50.0) / 50.0);
        self.gf_training(u as usize);
        let deckel: Vec<Option<f32>> = sq.iter().map(|&p| self.kondition_max(p)).collect();
        let unter = crate::regeln::f("vorbereitung", "grundfitness.verletzung_unter");
        let risiko = self.world.trainingsrisiko(inj);
        let mut hurt = vec![];
        for (k, p) in sq.into_iter().enumerate() {
            let r = self.world.rng.f();
            let pl = &mut self.world.players[p];
            if pl.inj > 0 { continue; }
            let extra = match pl.program { 1 => -2.0 / 6.0, 2 => -4.0 / 6.0, _ => 0.0 };
            let older = if pl.age >= 31 { 1.15 } else { 1.0 };
            pl.fit = (pl.fit + if fit < 0.0 { fit * older } else { fit } + extra).clamp(20.0, 100.0);
            // base fitness caps the condition and raises the injury risk below 70 (Konzept 3.3)
            if let Some(m) = deckel[k] { pl.fit = pl.fit.min(m); }
            let gf_faktor = if pl.gf > 0.0 && pl.gf < unter { 1.0 + (unter - pl.gf) / 100.0 } else { 1.0 };
            // the week's rate (verletzungen.toml), scaled by the unit and the program
            let pinj = risiko * match pl.program { 1 => 1.1, 2 => 1.3, _ => 1.0 } * med * gf_faktor;
            if r < pinj { hurt.push(p); }
        }
        self.tr_verletzt += hurt.iter().filter(|&&p| self.world.players[p].youth == 0).count() as u32;
        for p in hurt {
            let days = self.world.verletzung_tage("training"); // roh
            let pl = &mut self.world.players[p];
            pl.inj = days;
            pl.inj_name = injury_names(days)[0].to_string();
            let eintrag = (self.world.season, self.world.day, pl.inj_name.clone(), days);
            pl.profil.verletzungen.push(eintrag);
            let n = pl.name.clone();
            let t = format!("{}\n\n{}", crate::tf!("ui.game.hat_sich_im_training_verletzt", pl.name, pl.inj_name, days), self.verletzung_gruende(p, false, days));
            if self.world.players[p].youth != 0 { continue; } // the academy looks after its own: no message, no choice of treatment
            self.msg(1, crate::inhalt::t("med.vg.absender"), &crate::tf!("ui.game.trainingsverletzung", n), &t, Action::None); self.meldung_art(crate::pages::Art::Verletzung, vec![p]);
            self.behandlung_anbieten(p);
            if !self.schwerer_ausfall(p) { self.msg_sammeln(crate::id("trainingsverletzung"), Some(p), &n); }
        }
        // simple plans settle quickly, complex ones need longer (taktik9::vertrautheit_faktor)
        let fam = if fam > 0.0 { fam * crate::taktik9::vertrautheit_faktor(&self.t9) } else { fam };
        let c = &mut self.world.clubs[self.own];
        c.fam = (c.fam + fam).clamp(0.0, 100.0);
    }

    fn week(&mut self) {
        let hard = self.plan.iter().filter(|&&u| u == 5).count() >= 2;
        self.hard_streak = if hard { self.hard_streak.saturating_add(1) } else { 0 };
        // once per hard spell, and not about weeks the assistant planned himself (Kai 27.12.: every week, with automatic training)
        if self.hard_streak == 3 && !self.co_training {
            let co = self.co_name.clone();
            self.msg(1, &co, crate::inhalt::t("med.vg.titel.belastung"), crate::inhalt::t("ui.game.drei_harte_wochen_am_stueck"), Action::None);
        }
        // the other clubs keep the season step; the own squad and academy develop per ability after the academy week (entwicklung.rs)
        self.nachwuchs_woche();
        self.eingewoehnung_woche();
        self.formationen_verblassen(None);
        self.world.develop_week(self.own, self.tempo);
        self.jobangebote_woche();
        self.vorvertraege_woche();
        self.vertragsfristen_woche();
        self.akademie_woche();
        self.entwicklung_woche();
        self.st_woche();
        self.st_vorschlaege();
        if self.co_bericht_woche() { self.trainingsbericht(); }
        self.manager_woche();
        self.ki_woche();
        self.post_woche();
        self.spielerrat_woche();
        self.cotrainer_woche();
        for c in 0..self.world.clubs.len() {
            if c != self.own { let f = &mut self.world.clubs[c].fam; *f = (*f + 1.5).min(85.0); }
        }
        self.world.refresh_levels();
        let monat = |tag: u32| crate::date::ymd(self.world.season, tag).1;
        let neuer_monat = self.world.day < 7 || monat(self.world.day) != monat(self.world.day - 7);
        self.world.marktwerte_woche(self.abs(), neuer_monat);
        self.scouting_week();
        self.zustaendig_woche();
    }

    // ------------------------------------------------------------ youth (akademie.json)
    fn academy_intake(&mut self, n: usize, start: bool) {
        let n = if self.jugend_ligen().1 { n } else { n.min(crate::regeln::f("jugendakademie", "amateure.start") as usize) };
        // back at a former club: the youngsters left there count
        let n = n.saturating_sub(self.youth_squad(17).len() + self.youth_squad(19).len());
        self.jugend_tor = true;
        // same numbers as the Talenttag (jugendakademie.toml [jahrgang]): most average, few talents, now and then a jewel
        let js = self.jugendstaerke(self.own).wert;
        let (gw, pt, jp, juwel) = (crate::jugend::reihe("jahrgang.gw"), crate::jugend::reihe("jahrgang.pot"), crate::jugend::reihe("jahrgang.juwel_pot"), crate::jugend::reihe("jahrgang.juwel"));
        let ab = self.jugend_abzug(self.own, 15.5, gw[0] + gw[1] * js);
        let pos = [crate::id("GK"), crate::id("CB"), crate::id("CB"), crate::id("LB"), crate::id("RB"), crate::id("DMF"), crate::id("CMF"), crate::id("CMF"), crate::id("AMF"), crate::id("LMF"), crate::id("RMF"), crate::id("LWF"), crate::id("RWF"), crate::id("CF"), crate::id("CF")];
        for i in 0..n {
            let sk = format!("start:{}:{}:{i}", self.club().id, self.world.season);
            let nat = self.jugend_nat(self.own, &sk);
            let name = self.name_aus(&self.namen_von(nat), &sk);
            let r = &mut self.world.rng;
            let age = if start { r.int(15, 18) as u8 } else { 15 };
            let talent = 1.0;
            // the older ones of the start group are about 3 a year ahead (Fabian 24.11.: they all were alike)
            let ovr = (gw[0] + gw[1] * js + (age as f32 - 15.5) * 3.0 + r.gauss(gw[2])).clamp(gw[3], gw[4] + 6.0) + ab;
            let pot = if r.f() < juwel[0] + juwel[1] * js { (jp[0] + r.gauss(jp[1])).min(jp[2]) + ab / 2.0 } else { (pt[0] + pt[1] * js + r.gauss(pt[2])).clamp(pt[3], pt[4]) + ab }.max(ovr + 3.0);
            let zug = r.int(0, 14) as usize;
            let persona = (r.next() % 5) as u8;
            // the first ones of an age group are its goalkeepers, then every position by chance
            let ps = if self.tor_fehlt(if age <= 16 { 17 } else { 19 }) > 0 { pos[0] } else { pos[(i + zug) % pos.len()] }.to_string();
            let id = self.world.new_id();
            let (attrs, pp) = self.world.werte_erzeugen(id, &ps, ovr);
            let profil = crate::world::Profil { koerper: crate::world::koerper_erzeugen(id, &ps), ..Default::default() };
            let p = Player { nat,
                id, name, pos: ps, age, ovr, pot, talent,
                no: 0, team: self.own as i32, youth: if age <= 16 { 17 } else { 19 }, form: 0.0, fit: 100.0, gf: 0.0, morale: 60.0, inj: 0, inj_name: String::new(), susp: 0,
                wage: 0.0, contract_end: self.world.season + 2, value: 0.0, apps: 0, goals: 0, assists: 0, rsum: 0.0, rn: 0, yellow: 0, last: vec![], know: 1.0,
                listed: false, persona, unhappy_days: 0, benched: 0, promise: 0, program: 0, joined: 0, talk_day: 0, ps: Default::default(), leihe: None, ent: Default::default(), st: Default::default(),
                attrs, pp, style: 0, skills: 0, db: false, profil,
            };
            let idx = self.world.players.len();
            self.world.players.push(p);
            self.world.clubs[self.own].squad.push(idx);
        }
    }
    /// The youth leagues of a new season. Promotion, relegation or a save from before the tiers can change which teams play
    /// one: a message says so, every youngster stays.
    pub(crate) fn jugendligen_neu(&mut self) {
        let vorher = (self.youth[0].rows.len() > 1, self.youth[1].rows.len() > 1);
        self.make_youth_leagues();
        let jetzt = self.jugend_ligen();
        if jetzt == vorher { return; }
        let k = match jetzt { (true, _) => "ui.jugend.ligen.beide", (_, true) => "ui.jugend.ligen.u19", _ => "ui.jugend.ligen.keine" };
        self.msg(1, crate::inhalt::t("meldung.absender.jugendleiter"), crate::inhalt::t("ui.jugend.ligen.titel"), crate::inhalt::t(k), Action::None);
    }
    fn make_youth_leagues(&mut self) {
        let l = self.league();
        let mut others: Vec<usize> = self.world.leagues[l].teams.iter().copied().filter(|&t| t != self.own).collect();
        others.truncate(11);
        let own_name = self.club().name.clone();
        let (u17, u19) = self.jugend_ligen();
        for (k, (tag, ratio)) in [(crate::id("U17"), 0.68f32), (crate::id("U19"), 0.72f32)].iter().enumerate() {
            if ![u17, u19][k] { self.youth[k] = YouthLeague { name: format!("{tag}-Liga"), ..Default::default() }; continue; }
            let mut rows = vec![YRow { name: crate::tf!("ui.farm.text", own_name, tag), own: true, ..Default::default() }];
            for &o in &others {
                let s = self.world.clubs[o].level * ratio + self.world.rng.gauss(2.0);
                // a real squad of the academy: names of its country, ages of the team, strength around the team's
                let namen = self.namen_von(self.world.land_nat(self.world.clubs[o].league));
                let pos = ["GK", "GK", "CB", "CB", "CB", "LB", "RB", "DMF", "CMF", "CMF", "AMF", "LMF", "RMF", "LWF", "RWF", "CF", "CF", "CMF"]; // roh
                let kader: Vec<YSpieler> = pos.iter().enumerate().map(|(i, p)| {
                    let name = self.name_aus(&namen, &format!("jugend:{}:{}:{k}:{i}", self.world.clubs[o].id, self.world.season)); // roh
                    let r = &mut self.world.rng;
                    let age = if k == 0 { r.int(15, 17) as u8 } else { r.int(17, 19) as u8 };
                    let ovr = (s + r.gauss(4.0)).clamp(35.0, 72.0);
                    YSpieler { name, pos: p.to_string(), age, ovr, pot: (ovr + 6.0 + r.gauss(6.0).abs() * 1.5).min(92.0), tore: 0, spiele: 0 }
                }).collect();
                rows.push(YRow { name: format!("{} {}", self.world.clubs[o].name, tag), own: false, str_: s, kader, verein: o, ..Default::default() });
            }
            self.youth[k] = YouthLeague { name: format!("{tag}-Liga"), rows, round: 0, last: String::new() };
        }
    }
    /// Sign a player of a rival academy (FC-26 wish): a small fee to his club, he joins the own academy as a real player.
    pub fn jugend_verpflichten(&mut self, k: usize, row: usize, i: usize) -> Result<String, String> {
        let Some(s) = self.youth.get(k).and_then(|y| y.rows.get(row)).and_then(|r| r.kader.get(i)).cloned() else { return Err(String::new()) };
        let club = self.youth[k].rows[row].verein;
        let fee = crate::world::round_money(crate::regeln::f("akademie", "fremd.abloese_je_pot") as f64 * s.pot as f64 * self.skala());
        if let Some(g) = self.kauf_grund(None, fee, 0.0, 0.0) { return Err(g); }
        self.transfer_budget -= fee;
        self.book(crate::inhalt::t("ui.game.abloesen_kauf"), -fee);
        if club < self.world.clubs.len() { self.world.clubs[club].balance += fee; }
        let id = self.world.new_id();
        let (attrs, pp) = self.world.werte_erzeugen(id, &s.pos, s.ovr);
        let nat = self.world.land_nat(self.world.clubs[club.min(self.world.clubs.len() - 1)].league);
        let talent = ((s.pot - s.ovr) / 15.0).clamp(0.3, 2.0);
        let p = Player { nat, id, name: s.name.clone(), pos: s.pos.clone(), age: s.age, ovr: s.ovr, pot: s.pot, talent, no: 0, team: self.own as i32, youth: if s.age <= 16 { 17 } else { 19 }, form: 0.0, fit: 100.0, gf: 0.0, morale: 65.0, inj: 0, inj_name: String::new(), susp: 0,
            wage: 0.0, contract_end: self.world.season + 2, value: 0.0, apps: 0, goals: 0, assists: 0, rsum: 0.0, rn: 0, yellow: 0, last: vec![], know: 1.0,
            listed: false, persona: (id % 5) as u8, unhappy_days: 0, benched: 0, promise: 0, program: 0, joined: self.abs(), talk_day: 0, ps: Default::default(), leihe: None, ent: Default::default(), st: Default::default(),
            profil: crate::world::Profil { koerper: crate::world::koerper_erzeugen(id, &s.pos), ..Default::default() }, attrs, pp, style: 0, skills: 0, db: false };
        let idx = self.world.players.len();
        self.world.players.push(p);
        self.world.clubs[self.own].squad.push(idx);
        self.youth[k].rows[row].kader.remove(i);
        Ok(crate::tf!("ui.jugend.fremd.verpflichtet", s.name, money(fee)))
    }
    pub fn youth_strength(&self, k: usize) -> f32 {
        let g = if k == 0 { 17 } else { 19 };
        let mut o: Vec<f32> = self.youth_squad(g).iter().map(|&p| self.world.players[p].ovr).collect();
        o.sort_by(|a, b| b.partial_cmp(a).unwrap());
        if o.is_empty() { return 35.0; }
        o.iter().take(11).sum::<f32>() / 11.0 + 0.7 // missing players count as 0; akademie level_bonus 0.7
    }
    /// One round of the U17 and U19 leagues (Sundays): akademie.json lambda 1.3, slope 0.06, home 0.2.
    pub(crate) fn youth_round(&mut self) {
        for k in 0..2 {
            let own_str = self.youth_strength(k);
            let n = self.youth[k].rows.len();
            if n < 2 { continue; }
            let round = self.youth[k].round as usize;
            let mut idx: Vec<usize> = (0..n).collect();
            let fixed = idx.remove(0);
            idx.rotate_left(round % (n - 1));
            idx.insert(0, fixed);
            for i in 0..n / 2 {
                let (h, a) = (idx[i], idx[n - 1 - i]);
                let sh = if self.youth[k].rows[h].own { own_str } else { self.youth[k].rows[h].str_ };
                let sa = if self.youth[k].rows[a].own { own_str } else { self.youth[k].rows[a].str_ };
                let lh = 1.3 * (0.06 * (sh - sa) + 0.2).exp();
                let la = 1.3 * (0.06 * (sa - sh)).exp();
                let hg = self.world.rng.poisson(lh).min(9) as i32;
                let ag = self.world.rng.poisson(la).min(9) as i32;
                for (x, gf, ga) in [(h, hg, ag), (a, ag, hg)] {
                    let r = &mut self.youth[k].rows[x];
                    r.p += 1; r.gf += gf; r.ga += ga;
                    if gf > ga { r.w += 1; r.pts += 3; } else if gf == ga { r.d += 1; r.pts += 1; } else { r.l += 1; }
                }
                // the rival academies' scorers (every match)
                for (x, tore) in [(h, hg), (a, ag)] {
                    if self.youth[k].rows[x].own || self.youth[k].rows[x].kader.is_empty() { continue; }
                    let w: Vec<f32> = self.youth[k].rows[x].kader.iter().map(|s| match part_of(&s.pos) { 0 => 0.0, 1 => 0.5, 2 => 1.5, _ => 3.5 }).collect();
                    for _ in 0..tore { let i = self.world.rng.weighted(&w); self.youth[k].rows[x].kader[i].tore += 1; }
                    for s in self.youth[k].rows[x].kader.iter_mut().take(14) { s.spiele += 1; }
                }
                if self.youth[k].rows[h].own || self.youth[k].rows[a].own {
                    let goals = if self.youth[k].rows[h].own { hg } else { ag };
                    let sq = self.youth_squad(if k == 0 { 17 } else { 19 });
                    let mut scorers = vec![];
                    for _ in 0..goals {
                        if sq.is_empty() { break; }
                        let w: Vec<f32> = sq.iter().map(|&p| match part_of(&self.world.players[p].pos) { 0 => 0.0, 1 => 0.5, 2 => 1.5, _ => 3.5 }).collect();
                        let p = sq[self.world.rng.weighted(&w)];
                        self.world.players[p].ps.jugend_tore += 1;
                        scorers.push(self.world.players[p].name.clone());
                    }
                    for &p in sq.iter().take(14) { self.world.players[p].ps.jugend_spiele += 1; }
                    let (hn, an) = (self.youth[k].rows[h].name.clone(), self.youth[k].rows[a].name.clone());
                    self.youth[k].last = crate::tf!("ui.game.text_2", hn, an, hg, ag, if scorers.is_empty() { String::new() } else { crate::tf!("ui.game.tore", scorers.join(", ")) });
                }
            }
            self.youth[k].round += 1;
            self.youth[k].rows.sort_by(|a, b| (b.pts, b.gf - b.ga, b.gf).cmp(&(a.pts, a.gf - a.ga, a.gf)));
        }
    }
    pub fn promote(&mut self, p: usize) {
        let lv = self.world.lohnniveau(self.own);
        let season = self.world.season;
        let pl = &mut self.world.players[p];
        pl.youth = 0;
        pl.profil.profivertrag = false;
        // an academy talent has no playing style yet: he gets the one of his position he fills best (Fabian 04.12.),
        // it reaches the game with the next database write like any other style
        if pl.style == 0 { pl.style = crate::wertung::bester(pl, crate::wertung::erlaubt(&pl.pos)); }
        pl.contract_end = season + 2;
        pl.wage = fair_wage(pl, lv);
        let n = pl.name.clone();
        self.eingespielt_hochgezogen(p);
        let pl = &self.world.players[p];
        if !self.ki_fotos.contains(&pl.id) { self.ki_fotos.push(pl.id); }
        self.psyche_an();
        self.moral_wirkung(p, 8.0, 0, crate::inhalt::t("ui.game.zu_den_profis_hochgezogen"));
        if self.vision() == crate::id("traditionell") { self.klima(0.0, 0.0, 2.0, crate::inhalt::t("ui.game.ein_eigengewaechs_rueckt_zu_den")); }
        self.news_sammeln("n_aufgerueckt", self.own, Some(p), &n, &[], &crate::tf!("ui.game.rueckt_zu_den_profis_auf", n), crate::inhalt::t("ui.game.ein_eigengewaechs_bekommt_seine_chance"));
    }
    /// Back to the U19 (t2-ecom, Discord 26.11.): a first-team player young enough plays in the academy again; he leaves
    /// the line-up and is disappointed. Err with the reason when it is not possible.
    pub fn zur_u19(&mut self, p: usize) -> Result<String, String> {
        let pl = &self.world.players[p];
        if pl.team != self.own as i32 || pl.youth != 0 { return Err(crate::inhalt::t("ui.u19.nicht_eigen").into()); }
        if pl.age > 19 { return Err(crate::inhalt::t("ui.u19.zu_alt").into()); }
        let n = pl.name.clone();
        let pl = &mut self.world.players[p];
        pl.youth = 19;
        pl.profil.profivertrag = true;
        pl.listed = false;
        self.xi.retain(|&x| x != p);
        self.moral_wirkung(p, -4.0, 0, crate::inhalt::t(if self.amateurjugend() { "ui.jugend.amateure.u19_grund" } else { "ui.u19.grund" }));
        Ok(crate::tf!(if self.amateurjugend() { "ui.jugend.amateure.u19_ok" } else { "ui.u19.ok" }, n))
    }
    pub fn release(&mut self, p: usize) {
        let c = self.world.players[p].team;
        if c >= 0 { self.world.clubs[c as usize].squad.retain(|&x| x != p); }
        let pl = &mut self.world.players[p];
        pl.team = -1;
        pl.youth = 0;
        pl.profil.profivertrag = false;
        pl.listed = false;
        self.xi.retain(|&x| x != p);
    }

    // ------------------------------------------------------------ scouting (stab.json scouting, fuzz)
    /// The one check "this player is ours", for every page: first team, academy and U23 (all in our club), and our
    /// players loaned to other clubs. Agreed signings join at once in this build, so they are in the club already.
    pub fn gehoert_uns(&self, p: usize) -> bool {
        let pl = &self.world.players[p];
        pl.team == self.own as i32 || pl.leihe.as_ref().is_some_and(|l| l.von == self.own) || (pl.team >= 0 && self.world.zweite_von(self.own) == Some(pl.team as usize))
    }
    pub fn know_of(&self, p: usize) -> f32 {
        if self.gehoert_uns(p) { 1.0 } else { self.world.players[p].know }
    }
    pub fn report_text(&self, p: usize) -> String {
        let pl = &self.world.players[p];
        let (a, b) = self.ovr_range(p);
        let club = if pl.team >= 0 { self.world.clubs[pl.team as usize].name.clone() } else { crate::inhalt::t("ui.wort.vereinslos").into() };
        let mb = self.moneyball(p);
        let mbt = if mb >= 4.0 { crate::inhalt::t("ui.game.fuer_das_was_er_kann") } else if mb <= -4.0 { crate::inhalt::t("ui.game.sein_preis_ist_eher_hoch") } else { crate::inhalt::t("ui.game.preis_und_leistung_passen_zusammen") };
        let st = crate::scouting::sterne_text(crate::scouting::sterne((a + b) / 2.0));
        let ch = self.charaktertyp(p).map(|t| crate::tf!("ui.game.typ", crate::mensch::typ_name(t))).unwrap_or_default();
        crate::tf!("ui.game.jahre_einschaetzung_staerke_potenzial_0", pl.name, pos_de(&pl.pos), pl.age, club, st, self.staerke_text(p), crate::scouting::spanne_text(self.anzeige_pot_range(p)), ch, mbt, ideas_t()[self.tactic.idea()], fit_text(self.system_fit(p)), self.wert_text(p))
    }
    /// Moneyball: strength points more than his price suggests (26-year-old value curve; estimated rule).
    pub fn moneyball(&self, p: usize) -> f32 {
        let pl = &self.world.players[p];
        // from the value as we know it: the exact one could be worked out from the result
        let (a, b) = self.geld_range(p, pl.value, crate::id("wert"));
        let (lo, hi) = self.ovr_range(p);
        crate::vereinsprofil::guenstig((a + b) / 2.0, (lo + hi) / 2.0)
    }
    pub fn system_fit(&self, p: usize) -> f32 { idea_fit(&self.world.players[p].pos, self.tactic.idea()) }

    // ------------------------------------------------------------ transfers and negotiations (verhandlung.py, transfers.json markt.price)
    pub fn player_rep(&self, p: usize) -> f32 { ((self.world.players[p].ovr - 58.0) * 3.0).clamp(0.0, 100.0) }
    pub fn can_open(&self, p: usize) -> Result<(), String> {
        self.can_open_klausel(p)?;
        if let Some(g) = self.unverkaeuflich_grund(p) { let pl = &self.world.players[p]; return Err(crate::tf!(&format!("ui.unverk.{g}"), pl.name.clone(), self.world.clubs[pl.team as usize].name.clone())); } // roh
        Ok(())
    }
    /// The same without the club's no: a release clause needs no yes.
    pub fn can_open_klausel(&self, p: usize) -> Result<(), String> {
        let pl = &self.world.players[p];
        if self.negs.iter().any(|n| n.pid == p && n.stage < 2) { return Err(crate::inhalt::t("ui.game.es_laeuft_schon_eine_verhandlung").into()); }
        if pl.team == self.own as i32 {
            // his own club holds the contract, and only our share of his wage is in the wage budget
            if pl.leihe.is_some() { return Err(crate::inhalt::t("ui.abf.leihe").into()); }
            if let Some(g) = self.schon_vergeben(p) { return Err(g); }
            // contract talks with our own players are always possible (Fabian 24.11.: no 18-month limit)
            return Ok(());
        }
        if pl.team == -2 { return Err(crate::inhalt::t("ui.game.er_hat_seine_karriere_beendet").into()); }
        if let Some(g) = self.schon_vergeben(p) { return Err(g); }
        if let Some(g) = self.szenario_sperre(true).or_else(|| self.szenario_land(p)) { return Err(g); }
        if let (Some(bis), true) = (self.ffp_sperre(), pl.team >= 0) { return Err(crate::tf!("ui.ffp.sperre", bis - self.abs())); }
        if let Some(g) = self.kaderregel_verstoss(self.own, p) { return Err(g); }
        if self.winkt_ab(p) { return Err(crate::tf!("ui.game.winkt_ab_dein_verein_ist", pl.name)); }
        Ok(())
    }
    /// Character of a club at the table: fixed per club (transfers.py club_style: 20 % hart, 20 % locker).
    pub fn club_charakter(&self, c: usize) -> &'static str {
        let r = (crate::mensch::zufall(&["2026", crate::id("style"), &self.world.clubs[c].id.to_string()]) * 10.0) as u32;
        if r < 2 { crate::id("hardliner") } else if r >= 8 { crate::id("pragmatiker") } else { crate::id("fair") }
    }
    /// Character of a player's side at the table (vdialog.py CHAR_SPIELER by persona).
    pub fn spieler_charakter(&self, p: usize) -> &'static str { [crate::id("fair"), crate::id("hardliner"), crate::id("pragmatiker"), crate::id("fair"), crate::id("pragmatiker")][self.world.players[p].persona as usize % 5] }
    /// The player's wage demand: own players by werte.py:122 (§8), others by verhandlung.py:168 (§9 step 4).
    pub fn forderung(&mut self, p: usize) -> f64 {
        self.psyche_an();
        self.forderung_jetzt(p)
    }
    /// The demand as it stands, without waking the psyche first (psyche_an only touches our own squad).
    fn forderung_jetzt(&self, p: usize) -> f64 {
        let pl = &self.world.players[p];
        let gier = if pl.persona == 1 { 70.0 } else { 40.0 };
        let own = pl.team == self.own as i32;
        let rolle = if own { pl.ps.rolle } else { 4 };
        let jetzt = self.world.lohn_basis(p, self.own);
        let wunsch = crate::verhandlung::wunschgehalt(pl, jetzt, self.world.lohnniveau(self.own), rolle);
        let v = if own {
            crate::verhandlung::forderung(wunsch, crate::mensch::cw(pl, crate::mensch::EGO), pl.morale, crate::mensch::cw(pl, crate::mensch::LOYAL), pl.ps.bez, self.vertrauen(p), gier)
        } else {
            let anziehung = (0.5 + (self.club().rep - self.player_rep(p)) / 100.0).clamp(0.0, 1.0);
            wunsch * (1.0 + gier / 100.0 * 0.15 - (anziehung - 0.5) * 0.2) as f64
        } * self.berater_forderung(p) * (1.0 + self.world.players[p].ps.anfrage_plus as f64);
        // character can push the demand down, but not far under what he earns today
        let pl = &self.world.players[p];
        let v = v.max(jetzt * crate::verhandlung::aufschlag(pl.age) * 0.9);
        if v >= 1e6 { (v / 100000.0).round() * 100000.0 } else { round_lohn(v) }
    }
    /// He waves us off: our club is far too small for him.
    pub fn winkt_ab(&self, p: usize) -> bool { self.player_rep(p) - self.club().rep > 45.0 }
    /// Is the interest in joining shown at all (Settings › Features)?
    pub fn interesse_an(&self) -> bool { self.feature(crate::id("chancen")) && self.feature(crate::id("interesse")) }
    /// Interest in joining us (Discord 15.12.): 0 no hope, 1 maybe, 2 likely. Only with a scout report on him (Fabian
    /// 15.12.: the interest has to be scouted) and with the odds shown. The player side of the talks and the
    /// round model's chance for his market wage with us (no terms yet), cut by the window's colour bands.
    pub fn interesse(&self, p: usize) -> Option<u8> {
        let pl = &self.world.players[p];
        if !self.interesse_an() || pl.team == -2 || self.gehoert_uns(p) { return None; }
        if self.know_of(p) < crate::regeln::f("scouting", "wissen.bericht_ab") / 100.0 { return None; }
        if self.winkt_ab(p) || self.mensch.neg_sperre.iter().any(|x| x.0 == p && self.abs() < x.1) { return Some(0); }
        let angebot = crate::verhandlung::wunschgehalt(pl, self.world.lohn_basis(p, self.own), self.world.lohnniveau(self.own), 4);
        Some(crate::verhandlung::stufe(self.spieler_phase(p, self.forderung_jetzt(p)).chance(angebot, false, 0, 0, 1, 0.0)))
    }
    /// A club that would want the player too: bigger than ours and not his, for players good enough for it.
    pub fn rivale(&self, p: usize) -> Option<usize> {
        let pl = &self.world.players[p];
        let r = |k: &str| crate::regeln::f("transfers", &format!("rivale.{k}"));
        if crate::mensch::zufall(&["rivale", &pl.id.to_string(), &(crate::date::seit_start(self.abs()) / 30).to_string()]) >= r("chance") * ((pl.ovr - 70.0) / 15.0).clamp(0.0, 1.0) { return None; } // roh
        let eigen = self.club().rep;
        let mut k: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != self.own && c as i32 != pl.team && self.world.clubs[c].rep > eigen && self.world.clubs[c].level <= pl.ovr + 3.0 && self.world.clubs[c].level >= pl.ovr - 6.0).collect();
        k.sort_by(|a, b| self.world.clubs[*b].rep.partial_cmp(&self.world.clubs[*a].rep).unwrap());
        k.into_iter().next()
    }
    pub fn open_neg(&mut self, p: usize) -> Result<usize, String> {
        // outside the window a player with an expiring contract can still be signed for the summer
        if self.in_window().is_none() && self.vorvertrag_moeglich(p) { return self.vorvertrag_oeffnen(p); }
        if let Some(g) = self.neg_grund(p) { return Err(g); }
        Ok(self.neg_anlegen(p))
    }
    /// Why open_neg would refuse the talks, for the window before them; None when they can begin.
    pub fn neg_grund(&mut self, p: usize) -> Option<String> {
        // a pre-contract is judged like the talks with a free agent (vorvertrag_oeffnen)
        if self.in_window().is_none() && self.vorvertrag_moeglich(p) {
            let team = std::mem::replace(&mut self.world.players[p].team, -1);
            let g = self.neg_grund(p);
            self.world.players[p].team = team;
            return g;
        }
        if let Err(g) = self.can_open(p) { return Some(g); }
        // another club's new signing or loan player is not for sale before the next window (Fabian 24.11.)
        if self.world.players[p].team >= 0 && self.world.players[p].team != self.own as i32 { if let Some(g) = self.verkauf_gesperrt(p) { return Some(g); } }
        self.mensch.neg_sperre.iter().find(|x| x.0 == p && self.abs() < x.1).map(|x| crate::tf!("ui.game.nach_dem_scheitern_will_die", x.1 - self.abs()))
    }
    /// The new talks themselves, after all checks.
    pub(crate) fn neg_anlegen(&mut self, p: usize) -> usize {
        let pl = &self.world.players[p];
        let renew = pl.team == self.own as i32;
        let free = pl.team < 0;
        let ask = if renew || free { 0.0 } else { self.ask_price(p) };
        let years = self.wunsch_jahre(p, renew);
        let text = if renew { crate::tf!("ui.game.gespraeche_ueber_einen_neuen_vertrag", pl.name) } else if free { crate::tf!("ui.game.ist_vereinslos_wir_verhandeln_direkt", pl.name) } else { crate::tf!("ui.game.der_verein_erwartet_ein_ernsthaftes", pl.name) };
        let ends = self.abs() + crate::verhandlung::FRIST_TAGE;
        let need = self.forderung(p);
        // a rival who wants him too (Fabian 23.11.): a bigger club is named and the selling club asks more
        let (ask, text) = match (renew || free).then_some(()).map_or_else(|| self.rivale(p), |_| None) {
            Some(r) => { let rn = self.world.clubs[r].name.clone(); (round_money(ask * (1.0 + crate::regeln::f("transfers", "rivale.aufschlag") as f64)), format!("{text} {}", crate::tf!("ui.tempo.rivale", rn))) }
            None => (ask, text),
        };
        let ph = if renew || free { self.spieler_phase(p, need) } else { self.vereins_phase(p, ask) };
        if !renew && !free { self.sd_einwand_pruefen(p, ask, need); }
        self.negs.push(Neg { pid: p, renew, stage: if renew || free { 1 } else { 0 }, round: 0, ask, fee: (ask * 0.8 / 50000.0).round() * 50000.0, counter: 0.0, wage: round_lohn(need * 0.9), need, years, state: NegState::Counter, reply_day: 0, ends, text, ph: Some(ph), ton: 0, handlung: 0, letzt: false, argument: 0, argumente: vec![], gefragt: false, tausch: false, mit: None, mit_offen: false, gebot: 0.0, haken: 0, haken_bis: 0, abschlag: 0.0, med: false, gate: false, verkauf: false, kaeufer: 0, gesendet: String::new(), kl: Default::default(), zeit: 0, vorvertrag: false, liegt_bis: 0, liegt_stunde: 0, leihe: None, verlauf: vec![], live: Default::default(), leih_anteil: 0.0, verein: i32::MIN });
        if let Some(n) = self.negs.last_mut() { n.verein = self.world.players[p].team; }
        self.live_beginn(self.negs.len() - 1);
        self.negs.len() - 1
    }
    pub(crate) fn vereins_phase(&self, p: usize, ask: f64) -> crate::verhandlung::Phase {
        let c = self.world.players[p].team.max(0) as usize;
        let rel = self.mensch.vereine.iter().find(|x| x.0 == c).map(|x| x.1).unwrap_or(0.0);
        let lage = if self.world.clubs[c].balance < 0.0 { -0.7 } else if !self.world.players[p].listed && self.world.players[p].ovr >= self.world.clubs[c].level + 2.0 { 1.0 } else { 0.0 };
        crate::verhandlung::Phase::neu(ask, self.club_charakter(c), rel, lage)
    }
    fn spieler_phase(&self, p: usize, need: f64) -> crate::verhandlung::Phase {
        let rel = ((self.world.players[p].morale - 50.0 + self.sond_stimmung(p)) / 25.0).round().clamp(-2.0, 2.0);
        crate::verhandlung::Phase::neu(need, self.spieler_charakter(p), rel, 0.0)
    }
    /// Send the offer of the current phase; the answer comes at once (runden.py senden), a day of thinking at most.
    /// Sends the offer: our line goes into the chat, the answer comes back as the other side's line.
    pub fn submit_neg(&mut self, i: usize) {
        if self.verkauf_haelt_nicht(i) || self.regel_haelt_nicht(i) { return; }
        let zeile = self.neg_unsere_zeile(i);
        // the answer takes days (Fabian 23.11.): the offer lies on the table, the day it is due the round is played
        if self.negs[i].liegt_bis > 0 { return; }
        if self.negs[i].stage < 2 && self.kauf_stopp(i, self.negs[i].fee) { return; }
        if self.negs[i].round == 0 && !self.negs[i].renew && !self.negs[i].verkauf { self.presse_nachfrage(self.negs[i].pid); }
        if self.verhandlungstempo > 0 && self.negs[i].stage < 2 && !self.ist_live(&self.negs[i]) {
            let now = self.abs();
            let stunde = self.antwort_stunde(self.negs[i].pid, 11);
            let tage = if stunde.is_some() { 0 } else { self.frist(match self.verhandlungstempo { 1 => 2, _ => 2 + (crate::mensch::zufall(&["tempo", &self.negs[i].pid.to_string(), &now.to_string()]) * 3.0) as u32 }) }; // roh
            // the window closes today and no hour is left: they answer at once
            if tage == 0 && stunde.map_or(true, |h| h <= self.dl_stunde) { self.negs[i].verlauf.push((0, zeile)); self.submit_neg_runde(i); return; }
            let n = &mut self.negs[i];
            n.liegt_bis = now + tage;
            n.liegt_stunde = stunde.unwrap_or(0);
            n.ends = n.ends.max(n.liegt_bis + 7);
            n.verlauf.push((0, zeile));
            n.text = match stunde { Some(h) => crate::tf!("ui.tempo.liegt_uhr", 9 + h as u32), None => crate::tf!("ui.tempo.liegt", crate::date::short(self.world.season, self.world.day + tage)) };
            return;
        }
        let vorher = (self.negs[i].gesendet.clone(), self.negs[i].state.clone());
        self.submit_neg_runde(i);
        if i < self.negs.len() && (self.negs[i].gesendet != vorher.0 || self.negs[i].state != vorher.1) {
            self.negs[i].verlauf.push((0, zeile));
            self.neg_verlauf_pflegen(i);
        }
    }
    /// Our offer in words: the fee, or wage, years, clauses and argument; the tone and the step at the table.
    pub fn neg_unsere_zeile(&self, i: usize) -> String {
        let n = &self.negs[i];
        let t = crate::inhalt::t;
        let mut z = if let Some(q) = n.mit.filter(|_| n.stage == 0 && n.gegentausch()) { crate::tf!("tf.gt.chat", self.world.players[q].name, self.world.players[n.pid].name, crate::tauschangebot::ausgleich(n.fee)) } else if n.stage == 0 && n.mit.is_some_and(|q| q < self.world.players.len()) { crate::tf!("ui.tauschspieler.chat", money(n.fee), self.world.players[n.mit.unwrap()].name) } else if n.stage == 0 { crate::tf!("ui.chat.wir_abloese", money(n.fee)) } else { crate::tf!("ui.chat.wir_gehalt", money(n.wage), n.years) };
        if n.stage == 1 && !n.verkauf {
            let mut kl = vec![];
            if n.kl.ausstieg > 0 { kl.push(t("ui.chat.k.ausstieg")); }
            if n.kl.steigerung > 0 { kl.push(t("ui.chat.k.steigerung")); }
            if n.kl.tor > 0 || n.kl.einsatz > 0 || n.kl.titel > 0 { kl.push(t("ui.chat.k.praemien")); }
            if n.live.spielzeit { kl.push(t("ui.zusage.art.spielzeit")); }
            if !kl.is_empty() { z = format!("{z} {}", crate::tf!("ui.chat.dazu", kl.join(", "))); }
            if let Some(s) = self.handel_zeile(n) { z = format!("{z} {s}"); }
            if n.argument > 0 { z = format!("{z} {}", t(&format!("ui.chat.arg.{}", n.argument))); }
        }
        if n.letzt { z = format!("{z} {}", t("ui.chat.letztes")); }
        z
    }
    /// What our player offered in exchange is worth to the selling club: his market value, more when he would be one of
    /// their better players in his part of the pitch, less when he would not; clubs prefer cash (transfers.toml [tausch]).
    pub fn tauschwert(&self, n: &Neg) -> f64 {
        let Some(q) = n.mit.filter(|_| n.stage == 0 && !n.verkauf && n.leihe.is_none()) else { return 0.0 };
        let c = self.world.players[n.pid].team;
        if c < 0 || q >= self.world.players.len() || self.world.players[q].team != self.own as i32 { return 0.0; }
        // they came for him: he is worth to them what they bid
        if n.gegentausch() { return n.gebot; }
        let pl = &self.world.players[q];
        let teil = crate::world::part_of(&pl.pos);
        let gleiche: Vec<f32> = self.world.clubs[c as usize].squad.iter().filter(|&&x| x != n.pid && crate::world::part_of(&self.world.players[x].pos) == teil).map(|&x| self.world.players[x].ovr).collect();
        let schnitt = if gleiche.is_empty() { pl.ovr - 10.0 } else { gleiche.iter().sum::<f32>() / gleiche.len() as f32 };
        let k = |s: &str| crate::regeln::f("transfers", &format!("tausch.{s}")) as f64;
        pl.value * k(crate::id("anteil")) * (1.0 + (pl.ovr - schnitt) as f64 * k("je_punkt")).clamp(k("bedarf_min"), k("bedarf_max"))
    }
    /// The signing is done: our player in the exchange joins the selling club, with a word in the inbox.
    pub(crate) fn tausch_vollziehen(&mut self, p: usize, q: usize) {
        let c = self.world.players[p].team;
        if c < 0 || c == self.own as i32 || self.world.players[q].team != self.own as i32 { return; }
        self.abgeben(q, c as usize, 0.0, Some(p));
        let (nq, np, cn) = (self.world.players[q].name.clone(), self.world.players[p].name.clone(), self.world.clubs[c as usize].name.clone());
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.tauschspieler.titel", nq, cn), &crate::tf!("ui.tauschspieler.text", nq, cn, np), Action::None);
    }
    /// Why a deal with a player in exchange can't be carried out any more: ours has left, or theirs has changed clubs.
    pub(crate) fn tausch_hindernis(&self, n: &Neg) -> Option<String> {
        let (q, p) = (&self.world.players[n.mit?], &self.world.players[n.pid]);
        if n.verein != i32::MIN && p.team != n.verein { return Some(crate::tf!("tf.tausch_klub", p.name.clone(), q.name.clone())); }
        (q.team != self.own as i32).then(|| crate::tf!("tf.tausch_weg", q.name.clone(), p.name.clone()))
    }
    pub(crate) fn geplant_absagen(&mut self, p: usize, text: &str) {
        let name = self.world.players[p].name.clone();
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.game.verhandlung_mit_gescheitert", name), text, Action::None);
    }
    /// The other side's newest words into the chat (also answers that come later, on a day or from drama).
    pub fn neg_verlauf_pflegen(&mut self, i: usize) {
        let n = &self.negs[i];
        if n.text.is_empty() { return; }
        let mut neu = n.text.clone();
        if n.gegentausch() && n.stage == 0 {
            let f = crate::tauschangebot::ausgleich(n.counter);
            if n.state == NegState::Counter && n.gefordert() && !neu.contains(&f) { neu = format!("{neu} {}", crate::tf!("tf.gt.gefordert", f)); }
        } else if n.state == NegState::Counter && n.counter > 0.0 && n.round > 0 && n.live.paket.is_none() && !neu.contains(&money(n.counter)) {
            neu = format!("{neu} {}", crate::tf!(if n.stage == 0 { "ui.chat.gegen_abloese" } else { "ui.chat.gegen_gehalt" }, money(n.counter)));
        }
        if n.verlauf.iter().rev().find(|x| x.0 == 1).map_or(true, |x| x.1 != neu) { self.negs[i].verlauf.push((1, neu)); }
    }
    /// Contract length the player wants, in the units of the slider. A renewal comes on top of the running contract
    /// (`verlaengert_bis`), so what is left of it counts towards his wish; one more year is always fine with him.
    pub fn wunsch_jahre(&self, p: usize, renew: bool) -> u32 {
        let pl = &self.world.players[p];
        let w = crate::verhandlung::wunschlaufzeit(pl.age);
        if renew { w.saturating_sub(pl.contract_end.saturating_sub(self.world.season)).max(1) } else { w }
    }
    /// What the window says when the length is the reason for a no: the length he wants instead.
    pub fn laufzeit_wunsch_text(&self, n: &Neg) -> String { crate::tf!(if n.renew { "ui.vh.grund.laufzeit_plus" } else { "ui.vh.grund.laufzeit_neu" }, self.wunsch_jahre(n.pid, n.renew)) }
    /// The years the offer really brings: a renewal ends five seasons ahead at the latest.
    pub(crate) fn neg_jahre(&self, n: &Neg) -> u32 { if n.renew { self.verlaengert_bis(n) - self.world.players[n.pid].contract_end.max(self.world.season) } else { n.years } }
    /// The player in part exchange must be allowed at the selling club (squad rules, league list): who, and why not.
    fn tausch_verboten(&self, n: &Neg) -> Option<(usize, String)> {
        let q = n.mit.filter(|_| n.stage == 0 && !n.verkauf && !n.gegentausch())?;
        let c = self.world.players[n.pid].team;
        let grund = if c < 0 || self.world.players[q].team != self.own as i32 { Some(String::new()) } else { self.kein_platz(c as usize, q) };
        grund.map(|g| (q, g))
    }
    /// What makes the player's side say no before the money is weighed; the answer and the shown chance both ask here.
    pub(crate) fn neg_huerde(&self, n: &Neg, wert: f64, ph: &crate::verhandlung::Phase) -> Option<Huerde> {
        if n.stage != 1 { return None; }
        let pl = &self.world.players[n.pid];
        let tol = if crate::mensch::cw(pl, crate::mensch::LOYAL) > 60.0 { 2 } else { 1 };
        if self.neg_jahre(n).abs_diff(self.wunsch_jahre(n.pid, n.renew)) > tol { return Some(Huerde::Laufzeit); }
        if n.renew && crate::verhandlung::bewertung(wert / n.need.max(1.0), pl.morale) == crate::id("veto") { return Some(Huerde::Veto); }
        if !n.verkauf && n.kl.ausstieg == 0 && self.will_ausstieg(n.pid) && crate::berater::prioritaeten(pl)[4] >= 20.0 && wert >= ph.ziel_akt(ph.runde) * 0.97 { return Some(Huerde::Ausstieg); }
        None
    }
    /// Wage swapped for agent fee: (worth added to the offer, patience it costs because the family adviser refuses it).
    fn honorar_tausch(&self, n: &Neg) -> (f64, f32) {
        if n.stage != 1 || !n.tausch || n.verkauf { return (0.0, 0.0); }
        if crate::berater::TYPEN[crate::berater::typ(&self.world.players[n.pid])] == "familie" { (0.0, 5.0) } else { (n.need * crate::regeln::f("berater", "tausch.wert") as f64, 0.0) }
    }
    fn neg_bonus(&self, n: &Neg) -> f32 {
        if n.stage == 0 { return self.scout_bonus(n.pid); }
        let rest = if n.renew { self.world.players[n.pid].contract_end.saturating_sub(self.world.season) } else { 0 };
        self.familie_bonus(n.pid) + self.berater_bonus(n.pid, rest + self.neg_jahre(n))
    }
    /// Their demand `g` of the round model as the money we would have to put on the table with these clauses. The worth of a
    /// raise or a bonus grows with the wage itself, so it is solved for, not taken at what we offer now.
    fn forderung_geld(&self, n: &Neg, g: f64) -> f64 { self.geld_fuer(n, g, |m| self.klausel_kv(m)) }
    /// Our figure is what the other side asked for, or what it would ask for now once rounded: that is a yes, never a
    /// counter-offer with our own number (kai_josecar 28.12.: small wages with a yearly raise).
    fn forderung_getroffen(&self, n: &Neg) -> bool {
        let Some(ph) = n.ph.as_ref().filter(|_| n.stage < 2) else { return false };
        if n.state == NegState::Counter && (n.live.paket.as_ref().is_some_and(|k| k.erfuellt(n)) || ph.gegen.is_some_and(|g| self.forderung_geld(n, g) == if n.verkauf { n.fee } else { n.geboten() })) { return true; }
        let jetzt = self.forderung_geld(n, ph.ziel_akt(ph.runde + 1));
        !n.letzt && if n.verkauf { jetzt >= n.fee } else { jetzt <= n.geboten() }
    }
    /// Chance that the offer as it stands is accepted, by the rules of `submit_neg_runde`, and what rules it out.
    /// An argument is left out on purpose: whether it works is for the answer to show.
    pub fn neg_chance(&self, n: &Neg) -> (f32, Option<&'static str>) {
        let Some(mut ph) = n.ph.clone() else { return (0.0, None) };
        let t = crate::inhalt::t;
        if self.tausch_verboten(n).is_some() { return (0.0, Some(t("ui.vh.grund.tausch"))); }
        if n.verkauf && self.verkauf_verweigert(n.pid, n.kaeufer).is_some() { return (0.0, Some(t("gs.angebot.ohne_zustimmung"))); }
        if self.kauf_zu_teuer(n, n.fee) { return (0.0, Some(t("ui.pages.sprengt_das_transferbudget"))); }
        if self.neg_regel(n).is_some() { return (0.0, None); } // the window names the rule itself
        let kv = self.klausel_kv(n);
        let wert = n.geboten() + kv;
        if let Some(h) = self.neg_huerde(n, wert, &ph) {
            return (0.0, Some(t(match h { Huerde::Laufzeit => "ui.vh.grund.laufzeit", Huerde::Veto => "ui.vh.grund.veto", Huerde::Ausstieg => "ui.vh.grund.ausstieg" })));
        }
        if self.forderung_getroffen(n) { return (1.0, None); }
        let (plus, kosten) = self.honorar_tausch(n);
        ph.geduld = (ph.geduld - kosten).max(0.0);
        let x = ph.chance(wert + plus, n.letzt, n.ton as usize, n.handlung as usize, 1, self.neg_bonus(n));
        (x * (1.0 - ph.druck_risiko(n.handlung as usize)), None)
    }
    fn submit_neg_runde(&mut self, i: usize) {
        use crate::verhandlung::Reaktion as R;
        let now = self.abs();
        let n = self.negs[i].clone();
        let p = n.pid;
        let name = self.world.players[p].name.clone();
        let Some(mut ph) = n.ph.clone() else { return };
        if self.kauf_haelt_nicht(i, n.fee) || self.kauf_stopp(i, n.fee) { return; }
        if let Some((q, g)) = self.tausch_verboten(&n) {
            let nn = &mut self.negs[i];
            nn.mit = None;
            nn.gesendet = "0|".into(); // they have answered: the talk is on
            nn.text = format!("{} {g}", crate::tf!("ui.tauschspieler.nein", self.world.players[q].name)).trim().to_string();
            return;
        }
        // the clauses' worth counts like wage for the player, like fee for a buyer (klauseln.rs); answers come back without it
        let kv = self.klausel_kv(&n);
        let geboten = n.geboten(); // what is signed on a yes: our figure to the euro, without the clauses' worth
        let wert = geboten + kv;
        let schluessel = format!("{}|{}|{}|{}|{}|{}|{:?}|{}", n.stage, wert, n.ton, n.handlung, n.letzt, n.years, n.kl, n.argument) + if n.live.spielzeit { "|z" } else { "" }; // roh
        if schluessel == n.gesendet && n.state == NegState::Counter { return; } // the same proposal twice: same answer, nothing changes
        self.negs[i].gesendet = schluessel;
        // hard conditions of the player's side (§9 step 4): contract length; morale veto on renewals (§8)
        let huerde = self.neg_huerde(&n, wert, &ph);
        if n.stage == 1 {
            if huerde == Some(Huerde::Laufzeit) {
                let wunsch = self.wunsch_jahre(p, n.renew);
                ph.runde += 1;
                ph.geduld = (ph.geduld - crate::verhandlung::charakter(&ph.charakter).3).max(0.0);
                let nn = &mut self.negs[i];
                nn.ph = Some(ph);
                nn.round += 1;
                nn.text = if n.renew { crate::tf!("ui.game.will_andere_verlaengerung", wunsch, name) } else { crate::tf!("ui.game.will_eine_andere_laufzeit_etwa", name, wunsch) };
                self.live_antwort(i, crate::id("laufzeit"));
                return;
            }
            if n.renew {
                let k = |s: &str| crate::regeln::f("gespraeche", &format!("vertrag.{s}"));
                match crate::verhandlung::bewertung(wert / n.need.max(1.0), self.world.players[p].morale) {
                    "veto" => {
                        // werte.py: below morale 25 he blocks every round under 115 % of his demand
                        ph.runde += 1;
                        ph.geduld = (ph.geduld - crate::verhandlung::charakter(&ph.charakter).3).max(0.0);
                        self.moral_wirkung(p, k("ablehnung_stimmung"), 0, crate::inhalt::t("ui.game.vertragsangebot_abgelehnt_er_ist_zu"));
                        let nn = &mut self.negs[i];
                        nn.ph = Some(ph);
                        nn.round += 1;
                        nn.text = crate::tf!("ui.game.ist_so_unzufrieden_dass_er", name);
                        self.live_antwort(i, "veto"); // roh
                        return;
                    }
                    "beleidigt" => {
                        self.moral_wirkung(p, k("beleidigt_stimmung"), 0, crate::inhalt::t("ui.game.ein_vertragsangebot_das_er_als"));
                        self.beziehung(p, k("beleidigt_beziehung"), crate::inhalt::t("ui.game.ein_vertragsangebot_das_er_als"));
                    }
                    _ => {}
                }
            }
        }
        // Konzept 2.6/2.7: a partial yes when only the release clause is missing for a player who insists on it;
        // swapping wage for agent fee makes the offer worth more to the side, the family adviser refuses it
        if huerde == Some(Huerde::Ausstieg) {
            let nn = &mut self.negs[i];
            nn.round += 1;
            nn.ph = Some(ph);
            nn.text = crate::tf!("ui.argument.teilannahme", name);
            self.live_antwort(i, "ausstieg"); // roh
            return;
        }
        let (plus, kosten) = self.honorar_tausch(&n);
        let wert = wert + plus;
        if kosten > 0.0 {
            ph.geduld = (ph.geduld - kosten).max(0.0);
            self.negs[i].tausch = false;
            self.negs[i].text = crate::inhalt::t("ui.argument.tausch_nein").into();
        }
        let mut bonus = self.neg_bonus(&n);
        // an argument of the coach (Konzept 2.6): fits his priorities or costs patience
        let (mut arg_text, mut arg_bonus) = (String::new(), 0.0);
        if n.stage == 1 && n.argument > 0 {
            let (b, kosten, t) = self.argument_wirkung(p, n.argument, &n.argumente);
            bonus += b;
            arg_bonus = b;
            ph.geduld = (ph.geduld - kosten).max(0.0);
            arg_text = t;
            let nn = &mut self.negs[i];
            nn.argumente.push(n.argument);
            nn.argument = 0;
        }
        // what the other side has asked for, or would ask for now: agreed, whatever the rounding of the round model says
        if self.forderung_getroffen(&n) { self.negs[i].ph = Some(ph); self.neg_einig(i, geboten); return; }
        let key = format!("{}|{}|{}", self.world.players[p].id, n.stage, ph.runde);
        let w = |k: u32| crate::mensch::zufall(&["2026", crate::id("verhandlung"), &key, &k.to_string()]);
        // the first answer had its time to think; at the same table nobody sleeps on it
        let zeit = ph.zeit;
        if self.live_an() { ph.zeit = 2; }
        let (r, fo) = ph.senden(wert, n.letzt, n.ton as usize, n.handlung as usize, bonus, &w);
        ph.zeit = zeit;
        if n.stage == 0 && fo.beziehung != 0.0 { let c = if n.verkauf { n.kaeufer } else { self.world.players[p].team.max(0) as usize }; self.vereinsbeziehung(c, fo.beziehung); }
        if n.stage == 1 && n.renew {
            if fo.stimmung != 0.0 { self.moral_wirkung(p, fo.stimmung, 0, crate::inhalt::t("ui.game.verlauf_der_vertragsverhandlung")); }
            if fo.beziehung != 0.0 { self.beziehung(p, fo.beziehung * 5.0, crate::inhalt::t("ui.game.verlauf_der_vertragsverhandlung")); }
        }
        if fo.abkuehl > 0 { self.mensch.neg_sperre.retain(|x| x.0 != p); self.mensch.neg_sperre.push((p, now + fo.abkuehl)); }
        let bedenk = self.antwort_stunde(p, 12).filter(|&h| h > self.dl_stunde);
        let geld = match r { R::Gegen(g) | R::LetztesWort(g) => self.forderung_geld(&n, g), _ => 0.0 };
        let nn = &mut self.negs[i];
        nn.round += 1;
        nn.letzt = false;
        nn.ph = Some(ph);
        nn.ends = nn.ends.max(now + 7);
        let wer = if nn.stage == 0 { crate::inhalt::t("ui.game.der_verein") } else { crate::inhalt::t("ui.game.die_spielerseite") };
        let ist_gegen = matches!(r, R::Gegen(_)) && n.stage == 1 && !n.verkauf;
        let fall = match &r { R::Gegen(_) => "gegen", R::LetztesWort(_) => "letztes", R::Ablehnen("nicht_ernst") => "unernst", R::Ablehnen("druck_geplatzt") => "druck", R::Ablehnen(_) => "zuwenig", _ => "" }; // roh
        match r {
            R::Annehmen(_) => { self.neg_einig(i, geboten); }
            R::Gegen(_) if n.verkauf => { nn.counter = geld; nn.state = NegState::Counter; nn.text = crate::tf!("ui.game.der_kaeufer_bietet_jetzt", money(nn.counter)); }
            R::LetztesWort(_) if n.verkauf => { nn.counter = geld; nn.state = NegState::Counter; nn.text = crate::tf!("ui.game.letztes_wort_des_kaeufers", money(nn.counter)); }
            R::Gegen(_) => { nn.counter = geld; nn.state = NegState::Counter; nn.text = if n.gegentausch() && n.stage == 0 { crate::tf!("tf.gt.gegen", crate::tauschangebot::ausgleich(nn.counter)) } else { crate::tf!("ui.game.macht_einen_gegenvorschlag", wer, money(nn.counter)) }; }
            R::LetztesWort(_) => { nn.counter = geld; nn.state = NegState::Counter; nn.text = if n.gegentausch() && n.stage == 0 { crate::tf!("tf.gt.letztes", crate::tauschangebot::ausgleich(nn.counter)) } else { crate::tf!("ui.game.letztes_wort_annehmen_oder_lassen", money(nn.counter)) }; }
            R::Ablehnen(g) => { nn.state = NegState::Counter; nn.text = match g { "nicht_ernst" => crate::tf!("ui.game.nimmt_das_angebot_nicht_ernst", wer), "druck_geplatzt" => crate::inhalt::t("ui.game.der_druck_ist_nach_hinten").into(), _ => crate::tf!("ui.game.lehnt_ab_zu_wenig", wer) }; }
            R::Bedenkzeit => {
                nn.state = NegState::Waiting;
                nn.liegt_stunde = bedenk.unwrap_or(0);
                (nn.reply_day, nn.text) = match bedenk { Some(h) => (now, crate::tf!("ui.tempo.bedenkzeit_uhr", wer, 9 + h as u32)), None => (now + 1, crate::tf!("ui.game.will_eine_nacht_darueber_schlafen", wer)) };
            }
            R::Abbruch(g) => {
                if nn.stage == 1 { self.berater_merken(p, -1.0); }
                let nn = &mut self.negs[i];
                nn.stage = 2;
                nn.state = NegState::Rejected;
                nn.text = match g { "geduld_leer" => crate::tf!("ui.game.hat_genug_und_beendet_die", wer), "nicht_ernst" => crate::tf!("ui.game.fuehlt_sich_nicht_ernst_genommen", wer), "druck_geplatzt" => crate::inhalt::t("ui.game.der_druck_ist_nach_hinten_2").into(), _ => crate::inhalt::t("ui.game.das_letzte_angebot_wurde_abgelehnt").into() };
                let t = nn.text.clone();
                self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.game.verhandlung_mit_gescheitert", name), &t, Action::None);
            }
        }
        if !fall.is_empty() { self.live_stimmung(i, &n, wert, fall, arg_bonus); self.live_antwort(i, fall); }
        if !arg_text.is_empty() { let nn = &mut self.negs[i]; nn.text = format!("{arg_text} {}", nn.text); }
        // Fabian 22.11.: the agent may bluff now and then with a made-up offer of a bigger club (konzept 2, question 1);
        // a coach with a good feel for people (Menschenführung ≥ 60) senses it
        if ist_gegen {
            let key = format!("{}|{}", self.world.players[p].id, now);
            // the sly agent bluffs twice as often, the family and players without agent never (berater.rs)
            let bluff = match crate::berater::TYPEN[crate::berater::typ(&self.world.players[p])] { "schlitzohr" => 0.24, "familie" | "keiner" => 0.0, _ => 0.12 };
            if crate::mensch::zufall(&["2026", crate::id("bluff"), &key]) < bluff {
                let own_rep = self.world.clubs[self.own].rep;
                let gross: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.clubs[c].rep > own_rep + 5.0).collect();
                if !gross.is_empty() {
                    let c = gross[(crate::mensch::zufall(&["2026", crate::id("bluffverein"), &key]) * gross.len() as f32) as usize % gross.len()];
                    let mut t = crate::tf!("ui.verhandlung.bluff", self.world.clubs[c].name);
                    if self.mgr_wert(0) >= 60.0 { t = format!("{t} {}", crate::inhalt::t("ui.verhandlung.bluff_erkannt")); }
                    self.negs[i].text = format!("{} {t}", self.negs[i].text);
                }
            }
        }
    }
        /// The person accepts the counter-offer (runden.py annehmen).
    pub fn neg_annehmen(&mut self, i: usize) {
        let Some(g) = self.negs[i].ph.as_ref().and_then(|ph| ph.gegen) else { return };
        // the round model counts clauses and a player in exchange in; the money part is the rest
        let geld = self.forderung_geld(&self.negs[i], g);
        self.neg_einig(i, if self.negs[i].verkauf { -geld } else { geld });
    }
    /// Ask the counterpart for more time: at most twice, 2 days each (runden.py zeit_max / zeit_tage).
    pub fn neg_zeit(&mut self, i: usize) -> Result<(), String> {
        let tage = crate::verhandlung::ZEIT_TAGE;
        let text = crate::tf!("ui.game.die_gegenseite_gibt_dir_tage", tage);
        let n = &mut self.negs[i];
        if n.zeit >= crate::verhandlung::ZEIT_MAX { return Err(crate::inhalt::t("ui.game.mehr_zeit_gibt_es_nicht").into()); }
        n.zeit += 1;
        n.ends += tage;
        n.text = text;
        Ok(())
    }
    /// Negotiate a club's offer for an own player instead of a plain yes or no (sale in the round model).
    pub fn verkauf_verhandeln(&mut self, p: usize, kaeufer: usize, angebot: f64) -> usize {
        let n = self.verkauf_neg(p, kaeufer, angebot);
        self.negs.push(n);
        self.live_beginn(self.negs.len() - 1);
        self.negs.len() - 1
    }
    pub(crate) fn verkauf_neg(&self, p: usize, kaeufer: usize, angebot: f64) -> Neg {
        let ch = self.club_charakter(kaeufer);
        let rel = self.mensch.vereine.iter().find(|x| x.0 == kaeufer).map(|x| x.1).unwrap_or(0.0);
        // the buyer's side: target = his offer, pain limit above it (runden.py: richtung −1, negated values)
        let mut ph = crate::verhandlung::Phase::neu(-angebot, ch, rel, 0.0);
        ph.schmerz = -angebot * (1.0 + (crate::verhandlung::charakter(ch).0 * (1.0 + 0.1 * rel)).max(0.01) as f64);
        ph.skala = angebot.max(1.0);
        ph.gegen = Some(-angebot);
        let ends = self.abs() + crate::verhandlung::FRIST_TAGE;
        let text = crate::tf!("ui.game.bietet_fuer_wir_koennen_mehr", self.world.clubs[kaeufer].name, money(angebot), self.world.players[p].name);
        Neg { pid: p, renew: false, stage: 0, round: 0, ask: angebot, fee: round_money(angebot * 1.15), counter: angebot, wage: 0.0, need: 0.0, years: 0, state: NegState::Counter, reply_day: 0, ends, text, ph: Some(ph), ton: 0, handlung: 0, letzt: false, argument: 0, argumente: vec![], gefragt: false, tausch: false, mit: None, mit_offen: false, gebot: 0.0, haken: 0, haken_bis: 0, abschlag: 0.0, med: true, gate: true, verkauf: true, kaeufer, gesendet: String::new(), kl: Default::default(), zeit: 0, vorvertrag: false, liegt_bis: 0, liegt_stunde: 0, leihe: None, leih_anteil: 0.0, verlauf: vec![], live: Default::default(), verein: i32::MIN }
    }
    /// Why the talks about a move can't go on once the window is shut; None: they aim at the next one.
    fn verkauf_zu_grund(&self, i: usize) -> Option<String> {
        self.vertrag_zu_kurz(self.negs[i].pid, self.naechstes_fenster())
    }
    /// The window has closed on the talks about a move: they are over, he stays.
    fn verkauf_fenster_zu(&mut self, i: usize, text: String) {
        let p = self.negs[i].pid;
        let name = self.world.players[p].name.clone();
        let n = &mut self.negs[i];
        n.stage = 2;
        n.state = NegState::Rejected;
        n.liegt_bis = 0;
        n.text = text.clone();
        self.neg_verlauf_pflegen(i);
        self.neg_msg(p, &crate::tf!("ui.game.verhandlung_mit_gescheitert", name), &text);
    }
    /// Our player does not want to go to the club we talk to: his no in the talks. No offer goes out and no round is played.
    fn verkauf_haelt_nicht(&mut self, i: usize) -> bool {
        let n = &self.negs[i];
        if !n.verkauf || n.stage >= 2 { return false; }
        let Some(nein) = self.verkauf_verweigert(n.pid, n.kaeufer) else { return false };
        let n = &mut self.negs[i];
        (n.state, n.text) = (NegState::Counter, nein);
        true
    }
    pub fn neg_einig(&mut self, i: usize, v: f64) {
        // he may have signed elsewhere since the last day: then there is nothing to agree (Fabian 24.11.)
        if self.negs_pruefen() && self.negs[i].stage >= 2 { return; }
        let p = self.negs[i].pid;
        let name = self.world.players[p].name.clone();
        if self.kauf_haelt_nicht(i, if self.negs[i].stage == 0 { v } else { self.negs[i].fee }) { return; }
        if self.negs[i].verkauf {
            let da = self.world.players[p].team == self.own as i32;
            if let Some(g) = self.verkauf_zu_grund(i).filter(|_| da && self.in_window().is_none()) { self.verkauf_fenster_zu(i, g); return; }
            // he changed his mind while the answer was on its way: what they agreed to stays on the table
            if self.verkauf_haelt_nicht(i) {
                let kv = self.klausel_kv(&self.negs[i]);
                let n = &mut self.negs[i];
                n.counter = v.abs();
                if let Some(ph) = n.ph.as_mut() { ph.gegen = Some(kv - v.abs()); }
                return;
            }
            // our own figure stays as it was named, every other one is a round sum
            let fee = if v.abs() == self.negs[i].fee { v.abs() } else { round_money(v.abs()) };
            if self.regel_bricht(i, fee) { return; }
            let n = &mut self.negs[i];
            n.fee = fee;
            n.stage = 2;
            n.state = NegState::Accepted;
            n.text = crate::tf!("ui.game.einigung_wechselt_fuer", name, money(fee));
            n.live.paket = None;
            let neg = n.clone();
            if !da { return; }
            if self.in_window().is_none() { let t = self.vormerken(neg); self.negs[i].text = t; } else { self.verkauf_vollziehen(&neg); }
            return;
        }
        if self.regel_bricht(i, v) { return; }
        // the money may be gone since the offer went out, or their price is more than we offered
        if self.kauf_stopp(i, if self.negs[i].stage == 0 { v } else { self.negs[i].fee }) { return; }
        if self.negs[i].stage == 0 && self.negs[i].leihe.is_some() { self.leihe_verein_einig(i, v); return; }
        if self.negs[i].stage == 0 {
            let need = self.forderung(p);
            let ph = self.spieler_phase(p, need);
            let n = &mut self.negs[i];
            // with a player in exchange worth more than the asking price the club pays nothing back
            let v = if n.gegentausch() { v } else { v.max(0.0) };
            n.fee = v;
            n.stage = 1;
            n.state = NegState::Counter;
            n.need = need;
            n.wage = round_lohn(need * 0.9);
            n.counter = 0.0;
            n.ph = Some(ph);
            n.text = crate::tf!("ui.game.der_verein_nimmt_abloese_an", money(v), name);
            self.live_beginn(i);
            let tausch = self.negs[i].mit.filter(|_| self.negs[i].gegentausch()).map(|q| self.world.players[q].name.clone());
            if let Some(q) = &tausch { self.negs[i].text = crate::tf!("tf.gt.einig", q.clone(), name, crate::tauschangebot::ausgleich(v)); }
            if let Some(ft) = self.familie_typ(p) { let z = crate::tf!(&format!("ui.familie.{ft}"), name); let nn = &mut self.negs[i]; nn.text = format!("{} {z}", nn.text); }
            let n = &self.negs[i];
            let t = n.text.clone();
            self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &tausch.map_or_else(|| crate::tf!("ui.game.abloese_fuer_vereinbart", name), |q| crate::tf!("tf.gt.einig_titel", q, name)), &t, Action::None);
        } else {
            if let Some(text) = self.tausch_hindernis(&self.negs[i]) {
                let n = &mut self.negs[i];
                n.stage = 2;
                n.state = NegState::Rejected;
                n.text = text.clone();
                self.geplant_absagen(p, &text);
                return;
            }
            self.negs[i].wage = v;
            let alt = if self.negs[i].renew { self.world.players[p].wage } else { self.tausch_lohn(&self.negs[i]) };
            if let Err(e) = self.rahmen_pruefen(v, alt) {
                let n = &mut self.negs[i];
                n.state = NegState::Counter;
                n.text = crate::tf!("ui.game.einig_mit_dem_spieler_aber", e);
                return;
            }
            if !self.vor_unterschrift(i) { return; }
            let n = &mut self.negs[i];
            n.wage = v;
            n.stage = 2;
            n.state = NegState::Accepted;
            n.text = crate::inhalt::t("ui.game.einigung_der_vertrag_ist_unterschrieben").into();
            n.live.paket = None;
            let neg = n.clone();
            // a new player's clauses begin when he is ours (complete, termine.rs)
            if neg.renew { self.klauseln_unterschrift(&neg); }
            // the adviser: friendlier after a deal, and his fee on a signing (Konzept 2.7)
            self.berater_merken(p, 1.0);
            if !neg.renew { let h = self.berater_honorar(p, neg.fee) * if neg.tausch { crate::regeln::f("berater", "tausch.honorar") as f64 } else { 1.0 }; if h > 0.0 { self.book(crate::inhalt::t("ui.berater.buchung"), -h); } }
            if neg.renew {
                let k = |s: &str| crate::regeln::f("gespraeche", &format!("vertrag.{s}"));
                self.moral_wirkung(p, k("einigung_stimmung"), 0, crate::inhalt::t("ui.game.neuer_vertrag_unterschrieben"));
                self.beziehung(p, k("einigung_beziehung"), crate::inhalt::t("ui.game.neuer_vertrag_unterschrieben"));
            }
            if !neg.renew { self.sd_einwand_unterschrift(p); }
            self.complete(neg);
        }
    }
    pub fn vereinsbeziehung(&mut self, c: usize, d: f32) {
        if let Some(x) = self.mensch.vereine.iter_mut().find(|x| x.0 == c) { x.1 = (x.1 + d).clamp(-3.0, 3.0); } else { self.mensch.vereine.push((c, d.clamp(-3.0, 3.0))); }
        let n = self.world.clubs[c].name.clone();
        self.grund(&n, crate::inhalt::t("ui.game.beziehung_zum_verein"), d, crate::inhalt::t("ui.game.verlauf_einer_verhandlung"));
    }
    /// A scout who knows the player well leads the talks: up to +12 % chance (scouting §10).
    pub fn scout_bonus(&self, p: usize) -> f32 { ((self.know_of(p) - 0.6).max(0.0) / 0.4 * 0.12).min(0.12) + (self.mgr_faktor(6) - 1.0) * 0.25 }
    /// The answers that are due: at the end of a day (`stunde` None, whatever is left of deadline day too) or after an
    /// hour of deadline day.
    pub(crate) fn negotiations(&mut self, stunde: Option<u8>) {
        let now = self.abs() + 1;
        // offers whose answer is due today: the round is played now and the answer arrives as a message
        for i in 0..self.negs.len() {
            let n = &mut self.negs[i];
            if n.liegt_bis == 0 || n.stage >= 2 || stunde.map_or(now < n.liegt_bis, |h| h < n.liegt_stunde) { continue; }
            (n.liegt_bis, n.liegt_stunde) = (0, 0);
            self.submit_neg_runde(i);
            if i < self.negs.len() {
                self.neg_verlauf_pflegen(i);
                let (name, t) = (self.world.players[self.negs[i].pid].name.clone(), self.negs[i].text.clone());
                let p = self.negs[i].pid;
                self.neg_msg(p, &crate::tf!("ui.tempo.antwort", name), &t);
            }
        }
        for i in 0..self.negs.len() {
            if self.negs[i].stage >= 2 { continue; }
            if stunde.is_none() && self.negs[i].state == NegState::Counter && now > self.negs[i].ends {
                let n = &mut self.negs[i];
                n.stage = 2;
                n.state = NegState::Rejected;
                n.text = crate::inhalt::t("ui.game.die_frist_ist_abgelaufen_ohne").into();
                let (p, t) = (n.pid, n.text.clone());
                self.live_sperre(i);
                let name = self.world.players[p].name.clone();
                self.neg_msg(p, &crate::tf!("ui.game.antwort_im_fall", name), &t);
                continue;
            }
            if self.negs[i].state != NegState::Waiting || self.negs[i].reply_day > now || stunde.is_some_and(|h| h < self.negs[i].liegt_stunde) { continue; }
            let am_tag = std::mem::take(&mut self.negs[i].liegt_stunde) > 0;
            let p = self.negs[i].pid;
            if self.negs[i].stage == 0 && (self.world.players[p].team < 0 || self.world.players[p].team == self.own as i32) { self.negs[i].stage = 1; self.negs[i].state = NegState::Counter; continue; }
            let key = format!("{}|{}|bedenk", self.world.players[p].id, now);
            let w = crate::mensch::zufall(&["2026", crate::id("verhandlung"), &key]);
            let Some(mut ph) = self.negs[i].ph.clone() else { self.negs[i].state = NegState::Counter; continue };
            let r = ph.nach_bedenkzeit(w);
            self.negs[i].ph = Some(ph);
            let name = self.world.players[p].name.clone();
            match r {
                crate::verhandlung::Reaktion::Annehmen(_) => { self.neg_einig(i, self.negs[i].geboten()); }
                crate::verhandlung::Reaktion::Gegen(g) => {
                    let geld = self.forderung_geld(&self.negs[i], g);
                    let n = &mut self.negs[i];
                    n.counter = geld;
                    n.state = NegState::Counter;
                    n.text = if n.gegentausch() && n.stage == 0 { crate::tf!("tf.gt.gegen", crate::tauschangebot::ausgleich(n.counter)) } else if am_tag { crate::tf!("ui.game.macht_einen_gegenvorschlag", crate::inhalt::t(if n.stage == 0 { "ui.game.der_verein" } else { "ui.game.die_spielerseite" }), money(n.counter)) } else { crate::tf!("ui.game.nach_einer_nacht_bedenkzeit_gegenvorschl", money(n.counter)) };
                    let t = n.text.clone();
                    self.neg_msg(p, &crate::tf!("ui.game.antwort_im_fall", name), &t);
                }
                _ => {}
            }
        }
        // the window's last day is over (or it was closed already, older saves): no sale after it, or only one for the next (ausserhalb.rs)
        if stunde.is_none() && self.in_window().is_none_or(|(_, b)| self.world.day >= b) {
            for i in 0..self.negs.len() {
                let n = &self.negs[i];
                if n.stage >= 2 { continue; }
                if n.verkauf && self.world.players[n.pid].team == self.own as i32 { if let Some(g) = self.verkauf_zu_grund(i) { self.verkauf_fenster_zu(i, g); } }
                else if n.gegentausch() {
                    let ab = self.naechstes_fenster();
                    let g = [Some(n.pid), n.mit].into_iter().flatten().find_map(|p| self.vertrag_zu_kurz(p, ab));
                    if let Some(g) = g { self.tausch_aus(i, &g); }
                } else if !n.verkauf && !n.renew && !n.vorvertrag && self.world.players[n.pid].team >= 0 {
                    // his contract ends the day before the summer window opens: nobody is left to buy or borrow him from
                    if let Some(g) = self.verkauf_zu_grund(i) { self.verkauf_fenster_zu(i, g); }
                }
            }
        }
        self.negs.retain(|n| n.stage < 2 || now < n.ends + 21);
    }
    /// Every day: agreed transfers that can't happen any more are called off, those whose day has come in an open window
    /// are carried out.
    pub fn geplante_wechsel(&mut self) {
        let mut spaeter = vec![];
        for mut n in std::mem::take(&mut self.geplant) {
            if !n.mit_offen { n.mit = None; }
            self.aus_der_zweiten(&n);
            if let Some(text) = self.geplant_hindernis(&n) { self.geplant_absagen(n.pid, &text); continue; }
            if self.in_window().is_none() || n.kl.ab > self.abs() { spaeter.push(n); continue; }
            self.leihe_vorbei(n.pid);
            if n.verkauf { self.vorgemerkt_ausfuehren(&n); continue; }
            let t = self.world.players[n.pid].team;
            if t < 0 || t == self.own as i32 { continue; }
            if let Some(text) = self.geplant_kauf_grund(&n).or_else(|| self.geplant_regel(&n)) { self.geplant_absagen(n.pid, &text); continue; }
            if let Some((monate, kauf, preis)) = n.leihe { self.leihe_vollziehen(n.pid, monate, kauf, preis, n.fee, n.live.spielzeit); continue; }
            self.complete(n);
        }
        self.geplant.extend(spaeter);
    }
    /// Last season of a renewed contract: the years come on top of the running one (Lurchi 22.12.: one more year for a
    /// contract that ends this summer changed nothing), at most five seasons ahead, never shorter than before.
    pub fn verlaengert_bis(&self, n: &Neg) -> u32 {
        let (ende, season) = (self.world.players[n.pid].contract_end, self.world.season);
        (ende.max(season) + n.years).min(season + 5).max(ende)
    }
    fn complete(&mut self, n: Neg) {
        let p = n.pid;
        let season = self.world.season;
        if n.vorvertrag { self.vorvertrag_abschliessen(&n); return; }
        // our word on playing time counts from the day he is ours (a move agreed for the next window comes back here then)
        let spielzeit = n.live.spielzeit;
        if n.renew {
            if spielzeit { self.versprechen_geben(p, crate::id("spielzeit")); }
            let ende = self.verlaengert_bis(&n);
            let heute = self.abs();
            let pl = &mut self.world.players[p];
            pl.ps.anfrage_plus = 0.0;
            pl.ps.verlaengert = heute;
            pl.wage = n.wage;
            pl.contract_end = ende;
            let nm = pl.name.clone();
            let until = date::START_YEAR as u32 + ende + 1;
            self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.game.verlaengert", nm), &crate::tf!("ui.game.unterschreibt_bis_gehalt_im_jahr", nm, until, money(n.wage)), Action::None);
            self.msg_sammeln(crate::id("verlaengert"), Some(p), &nm);
            let cn = self.club().name.clone();
            self.news_sammeln("n_verlaengert", self.own, Some(p), &nm, &[cn.clone()], &crate::tf!("ui.game.verlaengert_bei", nm, cn), crate::inhalt::t("ui.game.der_verein_bindet_einen_wichtigen"));
            // the signature as a moment on screen (Fabian 23.11.: an overlay for contract talks too)
            let own = self.own;
            let stimmen = self.feier_stimmen(p, true);
            self.feier_sammeln("f_vertrag", crate::meilensteine::Feier { art: "vertrag".into(), titel: crate::tf!("ui.feier.vertrag_titel", nm.clone()), text: crate::tf!("ui.feier.vertrag_text", nm, until, money(n.wage)), spieler: Some(p), club: Some(own), stimmen, ..Default::default() }); // roh
            return;
        }
        let from = self.world.players[p].team;
        // agreed outside the window or for a later one: the move happens on that day (Fabian 23.11., 26.12.)
        if from >= 0 && self.geplant_ab(&n) > self.abs() {
            let nm = self.world.players[p].name.clone();
            let text = self.geplant_text(&n);
            self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("tf.geplant_titel", nm), &text, Action::None);
            let kl = crate::klauseln::Wahl { wert: self.world.players[p].value, ..n.kl }; // his clauses count from today's value
            let mit = n.mit;
            self.geplant.push(Neg { mit_offen: mit.is_some(), kl, ..n });
            if let Some(q) = mit { self.andere_beenden(q); }
            return;
        }
        let day = self.abs();
        let n = Neg { years: n.years.max(self.leihe_jahre_min(&n)), ..n };
        // bought, but he plays on for his club for a while
        let bleibt = from >= 0 && n.kl.leihe_bis > day;
        if let Some(q) = n.mit { self.tausch_vollziehen(p, q); if n.gegentausch() { self.tausch_verkauf_beenden(q, p); } }
        if from >= 0 {
            if !bleibt { self.world.clubs[from as usize].squad.retain(|&x| x != p); }
            let jetzt = self.zahlweise_buchen(n.fee, n.kl, false, p, from as usize);
            // the later instalments reach the club when they fall due (raten_tag)
            self.world.clubs[from as usize].balance += jetzt;
            // money on top for us in a swap counts like a sale's (sell): half of it goes to the transfer budget
            self.book(crate::inhalt::t(if jetzt < 0.0 { "ui.game.abloesen_verkauf" } else { "ui.game.abloesen_kauf" }), -jetzt);
            self.transfer_budget -= if jetzt < 0.0 { jetzt * 0.5 } else { jetzt };
            self.fans_transfer(n.fee, true);
        }
        if bleibt { self.rueckleihe_beginnt(&n, from as usize); return; }
        let pl = &mut self.world.players[p];
        pl.team = self.own as i32;
        pl.youth = 0;
        pl.wage = n.wage;
        pl.contract_end = crate::wechseltermin::vertragsende(day, n.years);
        pl.know = 1.0;
        pl.listed = false;
        pl.joined = day;
        pl.morale = 70.0;
        self.world.clubs[self.own].squad.push(p);
        self.klauseln_unterschrift(&n);
        let ausgleich = n.fee;
        // what we paid for him: money we got on top is no fee
        let n = Neg { fee: n.fee.max(0.0), ..n };
        self.world.abloese.insert(p, n.fee);
        self.ffp_kauf(p, n.fee, n.years);
        let nm = self.world.players[p].name.clone();
        let from_name = if from >= 0 { self.world.clubs[from as usize].name.clone() } else { crate::inhalt::t("ui.wort.vereinslos").into() };
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.game.unterschrift", nm), &match n.mit {
            Some(q) => crate::tf!("tf.gt.perfekt", nm, from_name, self.world.players[q].name.clone(), crate::tauschangebot::ausgleich(ausgleich), n.years),
            None => crate::tf!("ui.game.kommt_von_fuer_abloese_und", nm, from_name, money(n.fee), n.years),
        }, Action::None);
        self.feier_neuzugang(p, (from >= 0).then_some(from as usize), n.fee, n.mit);
        self.neuzugang_echo(p, n.fee);
        // a star signing sells shirts: the shop makes more in the next three months (the mirror of wv_verkauf)
        let anteil = n.fee / self.umsatz_prognose().max(1.0);
        if anteil >= 0.04 {
            let plus = self.merch_posten().0 * (anteil * 1.5).clamp(0.05, 0.25) * 2.0 / 3.0;
            let monat = crate::date::seit_start(self.abs()) / 30;
            for k in 1..=3 { self.wi.wv_plan.push((monat + k, plus)); }
            self.msg(3, crate::inhalt::t("vw.figur.finanz"), &crate::tf!("tr.trikots_titel", nm.clone()), &crate::tf!("tr.trikots", nm.clone(), money(plus * 3.0)), Action::None);
        }
        let own_name = self.club().name.clone();
        self.news_transfer(&crate::tf!("ui.game.wechselt_zu", nm, own_name), &match n.mit {
            Some(q) => crate::tf!("ui.game.der_transfer_ist_perfekt_tausch", crate::tauschangebot::preis(n.fee, &self.world.players[q].name), n.years),
            None => crate::tf!("ui.game.der_transfer_ist_perfekt_abloese", money(n.fee), n.years),
        });
        self.world.clubs[self.own].fam = (self.world.clubs[self.own].fam - 2.5).max(0.0); // training.json fam.xi_change
        self.nachspiel(p);
        if spielzeit { self.versprechen_geben(p, crate::id("spielzeit")); }
        self.world.refresh_levels();
    }
    /// The echo of a signing (Fabian 23.11.: it must feel great to have signed someone): how fans and papers take it,
    /// what he changes in the squad (rank at his position, first eleven before and after, who loses time).
    fn neuzugang_echo(&mut self, p: usize, fee: f64) {
        let lvl = self.club().level;
        let pl = &self.world.players[p];
        let gross = pl.ovr >= lvl + 4.0 || fee >= self.world.revenue(self.own) * 0.15;
        let stufe = if gross { 0 } else if pl.ovr >= lvl - 1.0 { 1 } else { 2 };
        let nm = pl.name.clone();
        let b = self.scout_urteil(p);
        let name = |q: usize| self.world.players[q].name.clone();
        let mut z = vec![crate::tf!(&format!("ui.echo.fans.{stufe}"), nm.clone()), crate::tf!(&format!("ui.echo.presse.{stufe}"), nm.clone(), self.club().name.clone())];
        z.push(crate::tf!("ui.echo.kader", b.platz + 1, b.rang.iter().take(2).map(|x| name(x.0)).collect::<Vec<_>>().join(", "), format!("{:.1}", b.startelf.0), format!("{:.1}", b.startelf.1)));
        if !b.verlierer.is_empty() { z.push(crate::tf!("ui.echo.verlierer", b.verlierer.iter().map(|&q| name(q)).collect::<Vec<_>>().join(", "))); }
        if gross { self.klima(crate::regeln::f("transfers", "echo.fans_gross"), 0.0, 0.0, &crate::tf!("ui.echo.titel", nm.clone())); }
        self.msg(4, crate::inhalt::t("zentrale.k.medien"), &crate::tf!("ui.echo.titel", nm), &z.join(crate::id("\n")), Action::None);
        self.meldung_art(crate::pages::Art::Presse, vec![p]);
    }
    pub fn sell(&mut self, p: usize, to: usize, fee: f64) { self.abgeben(p, to, fee, None); }
    /// `fuer`: he goes in exchange for that player, so the news names him and no fee of 0.
    fn abgeben(&mut self, p: usize, to: usize, fee: f64, fuer: Option<usize>) {
        self.world.abloese.insert(p, fee);
        self.weiterverkauf_abrechnen(p, self.own, fee);
        self.world.clubs[self.own].squad.retain(|&x| x != p);
        self.world.clubs[to].squad.push(p);
        self.world.clubs[to].balance -= fee;
        self.book(crate::inhalt::t("ui.game.abloesen_verkauf"), fee);
        self.transfer_budget += fee * 0.5;
        self.fans_transfer(fee, false);
        let nm = self.world.players[p].name.clone();
        self.wv_verkauf(fee, &nm);
        let lv = self.world.lohnniveau(to);
        let season = self.world.season;
        let abs = self.abs();
        let pl = &mut self.world.players[p];
        pl.team = to as i32;
        pl.joined = abs; // a fresh signing can't be sold on in the same window
        pl.listed = false;
        pl.contract_end = season + contract_years(pl.age) - 1;
        pl.wage = fair_wage(pl, lv);
        pl.know = 0.8;
        let nm = pl.name.clone();
        let (tn, cn) = (self.world.clubs[to].name.clone(), self.club().name.clone());
        self.news_transfer(&crate::tf!("zt.eil.verkauf.titel", nm, cn), &match fuer {
            Some(q) => crate::tf!("ui.tauschspieler.text", nm, tn, self.world.players[q].name.clone()),
            None => crate::tf!("ui.game.wechselt_fuer_zu", nm, money(fee), tn),
        });
        self.xi.retain(|&x| x != p);
        self.world.refresh_levels();
    }

    /// One market round in an open window (transfers.json market step 7; offers chance, fee 0.9-1.3 of the value).
    fn market_round(&mut self) {
        self.angebote_woche();
        let n = self.world.clubs.len();
        let mut moves = 0;
        for _ in 0..80 {
            if moves >= 25 { break; }
            let buyer = self.world.rng.int(0, n as i32 - 1) as usize;
            let seller = self.world.rng.int(0, n as i32 - 1) as usize;
            if buyer == self.own || seller == self.own || seller == buyer || self.world.leagues[self.world.clubs[buyer].league].detail <= 1 || self.world.beobachtet(buyer) || self.world.erste_von(buyer).is_some() || self.world.erste_von(seller).is_some() || self.world.clubs[buyer].squad.len() >= 34 || self.world.clubs[seller].squad.len() <= 20 { continue; }
            let blevel = self.world.clubs[buyer].level;
            let budget = self.ki_budget(buyer);
            let cand = self.world.clubs[seller].squad.iter().copied().filter(|&p| {
                let pl = &self.world.players[p];
                pl.youth == 0 && pl.ovr >= blevel - 3.0 && pl.ovr <= blevel + 5.0 && pl.age <= 32 && pl.value * 1.2 < budget && self.verkauf_gesperrt(p).is_none() && self.ki_kauf_verstoss(p, seller, buyer, pl.value * 1.25).is_none()
            }).max_by(|a, b| self.world.players[*a].ovr.partial_cmp(&self.world.players[*b].ovr).unwrap());
            let Some(p) = cand else { continue };
            // a partner gives its parent club the first option (farm.rs): to us as a question, to an AI parent directly
            let mut buyer = buyer;
            if let Some(h) = self.world.koops.iter().find(|k| k.partner == seller).map(|k| k.haupt) {
                let abs = self.abs();
                match self.vorkauf.iter().find(|x| x.0 == p).map(|x| x.1) {
                    _ if h != self.own => {}
                    None if self.world.players[p].ovr >= self.club().level - 6.0 => {
                        let (n, sn) = (self.world.players[p].name.clone(), self.world.clubs[seller].name.clone());
                        let opts = vec![(crate::id("kaufen").to_string(), crate::inhalt::t("ui.game.wir_verhandeln").to_string()), (crate::id("verzichten").to_string(), crate::inhalt::t("lb.antwort.kein_interesse").to_string())];
                        self.msg(2, &sn, &crate::tf!("ui.game.vorkaufsrecht", n), &crate::tf!("ui.game.will_verkaufen_und_fragt_uns", sn, n, money(self.world.players[p].value)), Action::Wahl { art: format!("vorkauf:{p}"), bezug: vec![], optionen: opts });
                        self.vorkauf.push((p, abs + 7));
                        continue;
                    }
                    Some(bis) if abs <= bis => continue,
                    _ => {}
                }
                if h != self.own && h != buyer && self.world.clubs[h].squad.len() < 34 && self.world.clubs[h].balance > self.world.players[p].value { buyer = h; }
            }
            let fee = (self.world.players[p].value * self.world.rng.range(1.0, 1.25) as f64 / 50000.0).round() * 50000.0;
            if self.ki_kauf_verstoss(p, seller, buyer, fee).is_some() { continue; }
            self.weiterverkauf_abrechnen(p, seller, fee);
            self.world.abloese.insert(p, fee);
            self.world.clubs[seller].squad.retain(|&x| x != p);
            self.world.clubs[seller].balance += fee;
            self.world.clubs[buyer].squad.push(p);
            self.world.clubs[buyer].balance -= fee;
            let lv = self.world.lohnniveau(buyer);
            let season = self.world.season;
            let abs = self.abs();
            let pl = &mut self.world.players[p];
            pl.team = buyer as i32;
            pl.joined = abs;
            pl.listed = false;
            pl.contract_end = season + contract_years(pl.age) - 1;
            pl.wage = fair_wage(pl, lv);
            let big = fee >= 8e6 || pl.ovr >= 78.0;
            moves += 1;
            if big {
                let (nm, bn, sn) = (self.world.players[p].name.clone(), self.world.clubs[buyer].name.clone(), self.world.clubs[seller].name.clone());
                self.news_transfer(&crate::tf!("ui.game.wechselt_zu", nm, bn), &crate::tf!("ui.game.gibt_fuer_ab", sn, nm, money(fee)));
            }
        }
        self.world.refresh_levels();
    }

    /// Our player turns a sale to `club` down: the sentence that says so, None when he would go.
    pub fn verkauf_verweigert(&self, pid: usize, club: usize) -> Option<String> {
        (self.world.players[pid].team == self.own as i32 && !self.haltung(pid, club).zustimmung)
            .then(|| crate::tf!("ui.verkauf.will_nicht", self.world.players[pid].name, self.world.clubs[club].name))
    }
    /// Where the message with number `id` stands now (new messages go on top), `sonst` when it is gone.
    pub fn msg_platz(&self, id: u64, sonst: usize) -> usize { self.inbox.iter().position(|m| m.id == id).unwrap_or(sonst) }
    pub fn answer(&mut self, mi: usize, yes: bool, option: u8) {
        let a = self.inbox[mi].action.clone();
        self.inbox[mi].done = true;
        self.inbox[mi].read = true;
        // what the answer sets off can put new messages on top: the answer text goes to this message by its number
        let id = self.inbox[mi].id;
        let platz = |c: &Career| c.msg_platz(id, mi);
        match a {
            Action::TransferOffer { pid, club, fee } => {
                // option 1 / 2: suggest the move or ask him to stay; the offer stays open (haltung.rs)
                if yes && option > 0 && self.world.players[pid].team == self.own as i32 {
                    let r = self.haltung_schieben(pid, club, if option == 1 { 1 } else { -1 });
                    let h = self.haltung_text(pid, club);
                    let mi = platz(self);
                    let m = &mut self.inbox[mi];
                    m.done = false;
                    m.body = format!("{}\n\n{r}\n{h}", m.body.split(crate::id("\n\n")).next().unwrap_or(""));
                    return;
                }
                // he is not sold against his will, and the offer says so in one clear line
                if let Some(nein) = self.verkauf_verweigert(pid, club).filter(|_| yes) {
                    self.inbox[mi].done = false;
                    self.inbox[mi].body = format!("{}\n\n{nein}\n{}", self.inbox[mi].body.split(crate::id("\n\n")).next().unwrap_or(""), self.haltung_text(pid, club));
                    return;
                }
                if yes && self.world.players[pid].team == self.own as i32 {
                    let t = if let Some(g) = self.verkauf_zu_spaet(pid) { g }
                        else if self.in_window().is_none() { self.vormerken(Neg { fee, ..self.verkauf_neg(pid, club, fee) }) }
                        else { self.sell(pid, club, fee); return; };
                    let mi = platz(self);
                    self.inbox[mi].body += &format!("\n\n{t}");
                }
                else if self.world.players[pid].team == self.own as i32 {
                    self.freigabe_verweigert(pid);
                    if self.world.players[pid].ps.wunsch { self.streik_pruefen(pid); }
                    if self.world.players[pid].listed { self.moral_wirkung(pid, -4.0, 0, crate::inhalt::t("ui.game.ein_angebot_fuer_ihn_wurde")); }
                }
            }
            Action::Complaint { pid } => {
                // saves from before Paket 3: the old three answers become the conversation options of „spielzeit“
                let key = [crate::id("zusage"), crate::id("leistung"), crate::id("abwimmeln")][option.min(2) as usize];
                self.wahl("gespraech:spielzeit", &[pid], key);
            }
            Action::Wahl { art, bezug, optionen } => {
                let key = optionen.get(option as usize).map(|o| o.0.clone()).unwrap_or_default();
                let r = self.wahl(&art, &bezug, &key);
                // a message that was replaced on the way (the next round of contract talks) has its successor on top
                let mi = self.msg_platz(id, 0);
                if mi < self.inbox.len() { self.inbox[mi].body = crate::tf!("ui.game.antwort", self.inbox[mi].body, optionen.get(option as usize).map(|o| o.1.as_str()).unwrap_or(""), r); }
            }
            Action::JobOffer { club, wage } => {
                if yes && option == 1 { self.job_verhandeln(club, wage); } else if yes { self.switch_club(club, wage); }
                else if !self.fired {
                    // he had applied there himself: turning it down is no show of loyalty
                    let beworben = self.bewerbung_hat_angebot(club);
                    if beworben { self.bewerbung_zurueckziehen(club); }
                    // staying is noticed: the board's trust and the coach's name grow a little
                    let l = |k: &str| crate::regeln::f("laufbahn", &format!("interesse.{k}"));
                    if !beworben {
                        self.klima(0.0, 0.0, l("bleiben_vorstand"), crate::inhalt::t("ui.lockruf.grund"));
                        self.mgr_rep = (self.mgr_rep + l("bleiben_ruf")).min(100.0);
                    }
                    let mi = platz(self);
                    if !beworben { self.inbox[mi].body += crate::inhalt::t("ui.lockruf.bleibt"); }
                    // option 1 / 2: he commits himself until the end of this / the next season
                    if option > 0 {
                        self.bleiben_zusagen(option.min(2) as u32);
                        let t = crate::tf!("ui.bleiben.zugesagt", self.bleibt_datum());
                        self.inbox[mi].body += &t;
                    }
                }
            }
            Action::Graduate { pid } => { if yes { self.promote(pid); } else if let Err(e) = self.entlassen(pid, false) { let mi = platz(self); self.inbox[mi].body += &format!("\n\n{e}"); } }
            Action::Expiring { pid } => {
                // a real choice (vertragsanfrage.rs): talk now, promise with a condition, not now, or no
                match (yes, option) {
                    (true, 1) => { let r = self.bedingung_stellen(pid); let mi = platz(self); self.inbox[mi].body = format!("{}\n\n{r}", self.inbox[mi].body); }
                    (true, 2) => { let r = self.anfrage_spaeter(pid); let mi = platz(self); self.inbox[mi].body = format!("{}\n\n{r}", self.inbox[mi].body); }
                    (true, _) => { let _ = self.open_neg(pid); }
                    _ => self.anlass(pid, crate::id("vertrag_verwehrt"), 1.0),
                }
            }
            _ => {}
        }
    }

    fn expiring_news(&mut self) {
        let season = self.world.season;
        let level = self.club().level;
        for p in self.squad() {
            let pl = &self.world.players[p];
            if pl.contract_end <= season && pl.ovr >= level - 3.0 && self.fester_wechsel(p).is_none() {
                let nm = pl.name.clone();
                self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("meldung.typ.vertrag_laeuft_aus", nm), crate::inhalt::t("ui.game.sein_vertrag_endet_mit_dieser"), Action::Expiring { pid: p });
            }
        }
    }

    // ------------------------------------------------------------ board (transfers.py _pressure, lagen.toml)
    pub fn confidence(&self) -> f32 {
        self.mensch.vorstand
    }
    pub fn confidence_label(&self) -> &'static str {
        let v = self.confidence();
        if v >= 80.0 { crate::inhalt::t("ui.game.volles_vertrauen") } else if v >= 65.0 { crate::inhalt::t("ui.wort.zufrieden") } else if v >= 50.0 { crate::inhalt::t("ui.wort.abwartend") } else if v >= 35.0 { crate::inhalt::t("ui.wort.skeptisch") } else if v >= 25.0 { crate::inhalt::t("ui.wort.unzufrieden") } else { crate::inhalt::t("ui.game.kurz_vor_der_trennung") }
    }
    pub(crate) fn board_check(&mut self) {
        let l = self.league();
        let table = self.world.table(l);
        if table.iter().map(|r| r.p).min().unwrap_or(0) < 8 { return; }
        for (i, r) in table.iter().enumerate() {
            let gap = (i + 1) as i32 - self.world.clubs[r.club].goal_pos as i32;
            let cl = &mut self.world.clubs[r.club];
            if gap > 0 { cl.pressure = (cl.pressure + (2.0 * gap as f32).min(10.0)).min(100.0); } else { cl.pressure = (cl.pressure - 6.0).max(0.0); }
        }
        for r in table.iter() {
            let c = r.club;
            if c == self.own || self.world.clubs[c].pressure < self.world.clubs[c].patience { continue; }
            let old = crate::preise::trainer_name(self, c);
            let cn = self.world.clubs[c].name.clone();
            let k = self.vkey("uf.ki_entlassung", &cn);
            let text = crate::tf!(&k, self.world.rank_of(c), self.world.clubs[c].goal_pos, cn.clone(), old.clone());
            self.news(&crate::tf!("tb.ereignis.entlassen", cn.clone(), old.clone()), &text);
            self.world.clubs[c].pressure = 0.0;
            let heute = self.abs();
            self.world.trainer_entlassen(c, heute);
            self.world.clubs[c].manager = "Interimstrainer".into(); // roh
            self.ki_entlassung(c);
            if self.angebot_erlaubt(c) && self.world.clubs[c].rep <= self.mgr_rep + 10.0 && self.world.clubs[c].rep / 100.0 <= self.lizenz_grenze() && self.world.rng.chance(0.4) && self.anfragen_moeglich() && self.anfrage_passt(c, self.ueber_erwartung()) {
                let wage = (self.world.revenue(c) * 0.004).max(120000.0);
                if self.job_durch_filter(c, wage) { self.msg(5, &cn, &crate::tf!("ui.game.fragt_an", cn), &crate::tf!("ui.game.sucht_einen_neuen_trainer_und", cn, money(wage)), Action::JobOffer { club: c, wage }); }
            }
        }
        // own club: story rules vertrauen_sinkt (≤ 38) / vertrauen_steigt (≥ 62) of the board (§12)
        let v = self.mensch.vorstand;
        if v <= 38.0 && !self.warned {
            self.warned = true;
            let (rank, goal, kind) = (self.world.rank_of(self.own), self.club().goal_pos, self.club().goal_kind.clone());
            let (vt, vb) = (self.variante("brief_titel", crate::inhalt::varianten("ui.game.das_vertrauen_sinkt"), "v"), self.variante("brief_text", crate::inhalt::varianten("ui.game.platz_in_der_tabelle_das"), "v")); // roh
            self.msg(5, "Präsidium", crate::inhalt::t(&crate::inhalt::variante_key("ui.game.das_vertrauen_sinkt", vt)), &crate::tf!(&crate::inhalt::variante_key("ui.game.platz_in_der_tabelle_das", vb), rank, kind, goal), Action::None); // roh
            let cn = self.club().name.clone();
            self.news(&crate::tf!("md.anlass.spieler_streik.betreff.1", cn), crate::inhalt::t("ui.game.im_praesidium_waechst_die_ungeduld"));
        }
        if v >= 50.0 { self.warned = false; }
    }
    /// The points target of the ultimatum after each own match: reached saves the job, missed ends it.
    fn ultimatum_spiele_pruefen(&mut self) {
        let Some(ab) = self.ultimatum_ab.filter(|_| self.ultimatum.is_some()) else { return };
        let (n, ziel) = (crate::regeln::f("vereinswelt", "praesidium.ultimatum_spiele") as usize, crate::regeln::f("vereinswelt", "praesidium.ultimatum_punkte") as i32);
        let seit = self.spiele_seit(ab, false);
        if seit.len() < n { return; }
        let punkte = punkte(&seit[..n]);
        self.ultimatum = None;
        self.ultimatum_ab = None;
        if !self.feature("entlassung") || !self.szenario_entlassung() { return; } // roh
        let cn = self.club().name.clone();
        if punkte >= ziel {
            let plus = (crate::regeln::f("vereinswelt", "praesidium.ultimatum_erfuellt_ab") - self.mensch.vorstand).max(0.0);
            self.klima(0.0, 0.0, plus, crate::inhalt::t("ui.game.ultimatum_erfuellt"));
            self.msg(5, "Präsidium", crate::inhalt::t("ui.game.ultimatum_erfuellt"), &crate::tf!("ui.ultimatum.geschafft", punkte, n), Action::None); // roh
            self.news(&crate::tf!("ui.ultimatum.news_gerettet", cn), "");
        } else {
            self.msg(5, crate::inhalt::t("meldung.absender.praesident"), crate::inhalt::t("md.anlass.praesidium_entlassung.betreff"), &crate::tf!("ui.ultimatum.verfehlt", punkte, n, ziel), Action::None);
            self.fire(crate::inhalt::t("ui.game.das_ultimatum_ist_abgelaufen_die"));
        }
    }
    fn ultimatum_end(&mut self) {
        self.ultimatum_ab = None;
        self.ultimatum = None;
        if !self.feature("entlassung") { return; } // roh
        if self.confidence() < crate::regeln::f("vereinswelt", "praesidium.ultimatum_erfuellt_ab") {
            self.msg(5, crate::inhalt::t("meldung.absender.praesident"), crate::inhalt::t("md.anlass.praesidium_entlassung.betreff"), crate::inhalt::t("ui.game.die_frist_ist_abgelaufen_das"), Action::None);
            self.fire(crate::inhalt::t("ui.game.das_ultimatum_ist_abgelaufen_die"));
        } else {
            self.msg(5, "Präsidium", crate::inhalt::t("ui.game.ultimatum_erfuellt"), crate::inhalt::t("ui.game.die_mannschaft_hat_reagiert_das"), Action::None); // roh
        }
    }
    pub fn fire(&mut self, why: &str) {
        if !self.feature("entlassung") { return; } // roh
        let zahlen = self.entlassung_begruendung();
        self.fired = true;
        self.bleibt_bis = 0;
        let cn = self.club().name.clone();
        let sev = self.mgr_wage / 2.0; // manager.severance_months 6
        self.mgr_money += sev;
        self.mgr_rep = (self.mgr_rep - 8.0).max(5.0);
        self.history.push(crate::tf!("ui.game.entlassen", date::long(self.world.season, self.world.day), cn));
        let v = self.variante("entlassen_text", crate::inhalt::varianten("ui.game.trennt_sich_von_dir_abfindung"), "e"); // roh
        self.msg(5, "Präsidium", crate::inhalt::t("ui.game.du_bist_entlassen"), &format!("{} {zahlen}", crate::tf!(&crate::inhalt::variante_key("ui.game.trennt_sich_von_dir_abfindung", v), why, cn.clone(), money(sev))), Action::None); // roh
        let coach = self.coach.clone();
        self.news(&crate::tf!("ui.game.entlaesst", cn, coach), why);
        self.entlassung_echo();
        self.world.clubs[self.own].manager = "Interimstrainer".into(); // roh
        let grenze = self.lizenz_grenze();
        let mut c: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.angebot_erlaubt(c) && self.world.clubs[c].rep <= self.mgr_rep + 5.0 && self.world.clubs[c].rep >= self.mgr_rep - 30.0 && self.world.clubs[c].rep / 100.0 <= grenze).collect();
        for _ in 0..3 {
            if c.is_empty() { break; }
            let i = self.world.rng.int(0, c.len() as i32 - 1) as usize;
            let club = c.swap_remove(i);
            let wage = (self.world.revenue(club) * 0.004).max(120000.0);
            let n = self.world.clubs[club].name.clone();
            self.msg(5, &n, &crate::tf!("transfer.angebot_von", n), &crate::tf!("ui.game.bietet_dir_den_trainerposten_an", n, money(wage)), Action::JobOffer { club, wage });
        }
        self.bewerbungen_ohne_verein();
    }
    /// The coach's contract runs out (laufbahn.toml [vertrag]): with enough confidence the board extends it.
    fn trainervertrag_ende(&mut self) {
        if self.mensch.vorstand >= 45.0 || !self.feature("entlassung") { // roh
            self.mensch.vertrag_bis = self.abs() + (2.0 * crate::date::SEASON_DAYS as f32) as u32;
            self.mgr_wage = self.trainergehalt(self.own);
            let t = crate::tf!("ui.game.das_praesidium_verlaengert_deinen_vertra", money(self.mgr_wage));
            self.msg(5, "Präsidium", crate::inhalt::t("ui.game.vertrag_verlaengert"), &t, Action::None); // roh
        } else {
            self.mgr_wage = 0.0; // no severance: the contract simply ended
            self.fire(crate::inhalt::t("ui.game.dein_vertrag_laeuft_aus_das"));
        }
    }
    pub fn switch_club(&mut self, club: usize, wage: f64) {
        let old = self.own;
        let war_entlassen = self.fired;
        self.ms_start_merken();
        let titel = self.meilenstein_stand("titel") as i32; // roh
        // the old club's mail stays with the old club (Fabian 23.11.)
        self.inbox.clear();
        self.mgr.bewerbungen.clear();
        self.mgr.verhandlungen.clear();
        let oldn = self.club().name.clone();
        if !self.fired { self.history.push(crate::tf!("ui.game.wechsel_nach", date::season_label(self.world.season), oldn, self.world.clubs[club].name)); }
        self.world.clubs[old].manager = "Interimstrainer".into(); // roh
        let ol = self.world.clubs[old].league;
        self.world.leagues[ol].detail = if self.world.leagues[ol].key.contains("D1_LEAGUE") { 1 } else { 2 };
        // the academy stays one and comes up year by year (jugend.rs absolventen_jahr); only who was sent down with a
        // professional contract is a first-team player again
        for p in self.world.clubs[old].squad.clone() {
            let pl = &mut self.world.players[p];
            if std::mem::take(&mut pl.profil.profivertrag) { pl.youth = 0; }
        }
        let heute = self.abs();
        self.world.trainer_entlassen(club, heute); // the new club's coach makes room
        self.own = club;
        self.ms_vereinswechsel(titel);
        self.fired = false;
        self.bleibt_bis = 0;
        self.warned = false;
        self.ultimatum = None;
        self.ultimatum_ab = None;
        // what was open at the old club closes without penalty: press, crisis plan, story steps, rumours of old players
        self.press = None;
        self.me.sendung_aktiv = None;
        self.krise = Default::default();
        self.pool_folgen.clear();
        self.mensch.story_folgen.clear();
        self.mensch.anliegen.clear();
        self.ruhe_bis = self.abs() + crate::regeln::f("laufbahn", "wechsel.ruhe_tage") as u32;
        self.mgr_wage = wage;
        self.mgr_since = self.abs();
        self.world.clubs[club].manager = self.coach.clone();
        self.world.clubs[club].pressure = 0.0;
        let l = self.league();
        self.world.leagues[l].detail = 0;
        self.world.eigenes_land_spielen(club);
        for p in self.world.clubs[club].squad.clone() { self.world.players[p].know = 1.0; }
        self.geplant_beim_alten(old);
        self.negs.clear();
        self.xi.clear();
        self.formation = 0;
        self.frei.clear();
        self.infra_topf = None;
        self.gehalt_plus = 0.0;
        self.anlagen_verlassen(old);
        self.wirtschaft_an();
        self.book.clear();
        let (fa, me, vo) = (self.fans, self.media, self.mensch.vorstand);
        self.klima(50.0 - fa, 50.0 - me, 50.0 - vo, crate::inhalt::t("ui.game.neuer_verein_alles_beginnt_von"));
        self.start_erwartung();
        self.nebenziele.clear();
        self.nebenziele_setzen();
        self.mensch.vertrag_bis = self.abs() + (crate::regeln::f("laufbahn", "vertrag.laufzeit_start_monate") * 30.4) as u32;
        self.mensch.konflikte.clear();
        self.mensch.versprechen.clear();
        self.mensch.saisonziel_gebucht = false;
        self.mensch.ziel_angenommen = false;
        self.umfeld_saisonstart();
        self.academy_intake(30, true);
        self.make_youth_leagues();
        self.auto_lineup();
        let (cn, coach) = (self.club().name.clone(), self.coach.clone());
        self.news(&crate::tf!("ui.game.uebernimmt", coach, cn), crate::inhalt::t("ui.game.der_neue_trainer_soll_frischen"));
        let t = crate::tf!("ui.game.unser_ziel_mindestens_platz", self.club().goal_kind, self.club().goal_pos);
        self.msg(5, "Präsidium", &crate::tf!("station.neu.vorstellung.betreff", cn), &t, Action::None); // roh
        self.wechsel_geschichte(old, war_entlassen);
    }

    // ------------------------------------------------------------ press (medien.toml)
    // ------------------------------------------------------------ season end
    fn season_end(&mut self) { self.saisonwechsel(0); }
    /// The season's change; the new one stands on day `tag` then (1 July, later only for a career from before the July
    /// calendar, saisonjuli.rs).
    pub(crate) fn saisonwechsel(&mut self, tag: u32) {
        self.beobachtet_saisonende();
        self.world.saison_archivieren();
        self.world.vstat_vor = std::mem::take(&mut self.world.vstat);
        // a title or the goal clearly beaten: bigger clubs take a look (Fabian 23.11.)
        {
            let (rang, ziel) = (self.world.rank_of(self.own) as i32, self.club().goal_pos as i32);
            if !self.fired && (rang == 1 || rang + crate::regeln::f("laufbahn", "interesse.lockruf_ziel_plaetze") as i32 <= ziel) { self.lockruf_bis = self.abs() + crate::regeln::f("laufbahn", "interesse.lockruf_tage") as u32; }
        }
        // a season ended with no confidence left costs the job (Fabian 23.11.)
        // (only while the board already stands against the coach: a running ultimatum)
        if !self.fired && self.ultimatum.is_some() && self.mensch.vorstand < crate::regeln::f("vereinswelt", "praesidium.saisonende_entlassung_unter") { self.fire(crate::inhalt::t("ui.ultimatum.saisonende")); }
        let mut rueckblick = self.rueckblick_anfang();
        // the season's awards before the season's figures start again
        self.ehrungen_saisonende();
        let nebenziele = self.nebenziele_abrechnen();
        self.klauseln_saison();
        let l = self.league();
        let table = self.world.table(l);
        let rank = table.iter().position(|r| r.club == self.own).map(|i| i + 1).unwrap_or(0);
        self.rivalitaet_saisonende(&table);
        let goal = self.club().goal_pos;
        let erwartet = crate::mensch::abstieg_erwartet(&self.world, self.own);
        let cn = self.club().name.clone();
        let season = self.world.season;
        self.history.push(crate::tf!("ui.game.platz_ziel", date::season_label(season), cn, rank, goal));
        for li in 0..self.world.leagues.len() {
            if li != l && self.world.leagues[li].detail > 1 { continue; }
            if let (Some(r), Some(m)) = (self.world.table(li).first().cloned(), self.world.meister(li)) {
                let (n, ln) = (self.world.clubs[m].name.clone(), self.world.leagues[li].anzeige());
                let t = if m == r.club { crate::tf!("ui.game.punkte_aus_spielen", r.pts, r.p) } else { crate::inhalt::t("ui.game.sieger_der_endrunde_der_besten").into() };
                self.news(&crate::tf!("ui.game.ist_meister_in", n, ln), &t);
            }
        }
        let gap = rank as i32 - goal as i32;
        // Coaching Points: the season goal (beaten clearly: more) and this season's titles (Konzept 5.1)
        {
            let m = |k: &str| crate::regeln::f("skilltree", &format!("manager.{k}")) as u8;
            if gap <= -(m("ziel_uebertroffen_plaetze") as i32) { self.cp_geben(m("ziel_uebertroffen"), crate::inhalt::t("ui.mst.grund.ziel_plus")); } else if gap <= 0 { self.cp_geben(m(crate::id("ziel")), crate::inhalt::t("ui.mst.grund.ziel")); }
            for t in self.eigene_saisontitel() { self.cp_geben(m(crate::id("titel")), &crate::world::liga_anzeige(&t)); }
        }
        self.mgr_rep = self.trainerruf();
        // the board reacts through the climate drivers (saison_ziel_erreicht / _verfehlt, klima.json); no firing here (§12)
        if !self.fired && self.feature("vorstandsziele") { // roh
            self.saisonbilanz(rank, goal, &nebenziele);
        } else if !self.fired {
            if gap > 0 {
                self.msg(5, "Präsidium", crate::inhalt::t("ui.game.saisonbilanz"), &crate::tf!("ui.game.platz_das_ziel_war_platz", rank, goal), Action::None); // roh
            } else {
                self.msg(5, "Präsidium", crate::inhalt::t("ui.game.saisonbilanz"), &crate::tf!("ui.game.platz_ziel_erreicht_das_praesidium", rank), Action::None); // roh
            }
        }
        self.ent_saisonrueckblick();
        for z in self.ehrungen_saison() { self.history.push(format!("{} {z}", date::season_label(self.world.season))); }
        self.leihen_ende();
        let sponsor_transfer = self.sponsoren_saisonende(rank, goal);
        self.zusagen_saisonende(gap <= 0);
        let euro = self.world.euro_qualify();
        self.uefa_rang_melden();
        let ruf_vorher = self.club().rep;
        self.world.season_honours();
        self.tv_zuschlag_saison(rank);
        self.tv_platz_ki();
        self.ffp_saison();
        self.experten_bilanz(rank);
        self.fans_saisonende(rank);
        self.geschichten_saisonende();
        let saldo: f64 = self.book.iter().map(|b| b.1).sum();
        if !self.fired { self.versammlung_einladen(rank, goal, saldo); }
        let stufe_alt = self.world.leagues[self.league()].stufe;
        let stufen: Vec<u8> = self.world.clubs.iter().map(|c| self.world.leagues[c.league].stufe).collect();
        self.promotion();
        self.wg_ausverkauf(&stufen);
        self.koop_saison();
        let stufe_neu = self.world.leagues[self.league()].stufe;
        if stufe_neu != stufe_alt { self.auf_abstieg_geld(stufe_alt, stufe_neu); }
        if stufe_neu < stufe_alt { self.cp_geben(crate::regeln::f("skilltree", "manager.titel") as u8, crate::inhalt::t("ui.mst.grund.aufstieg")); }
        self.geschichten_stufe(stufe_alt, stufe_neu);
        self.saisonende_urteil(rank, goal, table.len(), stufe_neu > stufe_alt, erwartet);
        self.vorvertraege_vollziehen();
        let own = self.own as i32;
        for i in 0..self.world.players.len() {
            let pl = &self.world.players[i];
            // former players grow older too (their profile stays, ruhestand.rs)
            if pl.team == -2 { self.world.players[i].age = self.world.players[i].age.saturating_add(1).min(99); continue; }
            let age = pl.age + 1;
            if pl.youth == 0 && self.world.rng.chance(crate::ruhestand::ende_chance(pl, age, self.world.season)) {
                let (n, t, ovr) = (pl.name.clone(), pl.team, pl.ovr);
                self.karriere_beenden(i);
                let danach = crate::inhalt::t(&format!("ru.news.{}", self.world.players[i].profil.danach));
                if t == own || (t >= 0 && ovr >= 78.0) { let args: Vec<String> = if t == own { vec![self.club().name.clone()] } else { vec![] }; self.news_sammeln("n_karriereende", t as usize, Some(i), &n, &args, &crate::tf!("ui.game.beendet_seine_karriere", n), &format!("{} {danach}", crate::tf!("ui.game.mit_jahren_ist_schluss", age)).trim().to_string()); }
                continue;
            }
            let stationen = self.saison_stationen(i);
            let cm = crate::wertung::wert(&self.world, i);
            let p = &mut self.world.players[i];
            p.profil.laufbahn.extend(stationen);
            p.profil.staerke_merken(self.world.season, p.ovr, cm);
            // dynamic potential (Fabian 25.11., like FC's): a young player's season on the pitch moves his ceiling a
            // little, every club; never below what he is (entwicklung_pesm.toml [potenzial])
            {
                let d = |k: &str| crate::regeln::f("entwicklung_pesm", &format!("potenzial.{k}"));
                if (p.age as f32) <= d("bis_alter") && p.rn as f32 >= d("min_noten") {
                    let schnitt = p.rsum / p.rn as f32;
                    let plus = if schnitt >= d("top_ab") { d(crate::id("top")) } else if schnitt >= d("gut_ab") { d(crate::id("gut")) } else if schnitt <= d("schwach_bis") { d(crate::id("schwach")) } else { 0.0 };
                    // a player already above the ceiling keeps pot = ovr (clamp panics when min > max)
                    if plus != 0.0 { p.pot = (p.pot + plus).clamp(p.ovr, d(crate::id("decke")).max(p.ovr)); }
                }
            }
            p.age = age;
            p.apps = 0; p.goals = 0; p.assists = 0; p.rsum = 0.0; p.rn = 0; p.yellow = 0; p.susp = 0; p.ps.jugend_spiele = 0; p.ps.jugend_tore = 0; p.profil.sperren.retain(|s| s.0 != crate::id("test")); p.profil.gelbe.clear(); p.profil.ligen.clear(); p.profil.vorsaison = std::mem::take(&mut p.profil.saison);
            if p.team >= 0 && p.youth == 0 && p.contract_end < season + 1 {
                let t = p.team as usize;
                let geht = p.team == own || if self.feature("vereinsprofile") { crate::mensch::zufall(&["vertragsende", &self.world.players[i].id.to_string(), &season.to_string()]) < self.vertrag_geht(i, t) } else { self.world.rng.chance(0.3) }; // roh
                if geht {
                    self.world.clubs[t].squad.retain(|&x| x != i);
                    self.world.players[i].team = -1;
                    self.xi.retain(|&x| x != i);
                    if t == self.own { let n = self.world.players[i].name.clone(); self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("tv.drama.vertrag.verloren.betreff", n), crate::inhalt::t("ui.game.sein_vertrag_ist_ausgelaufen"), Action::None); self.msg_sammeln("vertrag_verloren", Some(i), &n); }
                } else {
                    let p = &mut self.world.players[i];
                    p.contract_end = season + contract_years(p.age);
                    self.ki_verlaengerung_klausel(i);
                }
            }
        }
        // U17 → U19 by birth year, the closing round at 19, the AI clubs' graduates (jugend.rs, Akademie-Konzept)
        self.jugend_saisonwechsel();
        self.u23_an_zweite();
        self.akademie_jahrgang();
        // every AI club: missing positions first (no club without keepers), then up to the squad size (kaderschutz.rs)
        self.kader_auffuellen();
        self.statistik_saisonende(); // after the career stations, which need the matches for us
        self.world.season += 1;
        self.world.day = tag;
        self.spielweise_umstellen();
        self.world.refresh_levels();
        self.world.wert_drift_messen(); // before the values: they are priced against it
        self.world.update_values();
        if self.world.geld < crate::vereinsgeld::STAND { self.geld_umstellen(); } else { self.world.geld_saison(self.own); }
        self.geld_abgleichen(false);
        self.world.set_goals();
        self.world.eigenes_land_spielen(self.own); // moved into a watched league: that one is active now
        for li in 0..self.world.leagues.len() { self.world.leagues[li].deduct.clear(); self.world.make_fixtures(li); }
        self.ffp_abzug_setzen();
        self.world.setup_cups(Some(euro));
        let europa: Vec<String> = self.world.cups.iter().filter(|c| (1..=3).contains(&c.kind) && c.teams.contains(&self.own)).map(|c| c.name.clone()).collect();
        for n in europa { self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), &crate::tf!("ui.game.wir_spielen_in_der", n), crate::inhalt::t("ui.game.die_auslosung_der_ligaphase_steht"), Action::None); }
        if let Some((ci, st)) = self.world.quali_einstieg(self.own) {
            let (n, runde) = (self.world.cups[ci].name.clone(), self.world.cups[ci].stufe_text(st));
            self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), &crate::tf!("ui.game.quali_einstieg", n, runde), crate::inhalt::t("ui.game.quali_einstieg_text"), Action::None);
        }
        self.jugendligen_neu();
        self.rueckblick_vorstand(&mut rueckblick, ruf_vorher);
        self.book.clear();
        self.warned = false;
        self.results.clear();
        // both count matches of the season that is over
        self.ultimatum = None;
        self.ultimatum_ab = None;
        self.krise.plan = None;
        self.mensch.saisonziel_gebucht = false;
        self.mensch.ziel_angenommen = false;
        self.nebenziele_setzen();
        self.experten_tipp();
        self.transfer_budget = self.neues_saisonbudget();
        self.transfer_budget += sponsor_transfer;
        // the infrastructure pot gets its share of the season; what was not spent stays
        self.infra_topf = Some(self.infra() + self.umsatz_prognose() * crate::regeln::f("vereinswelt", "toepfe.infra_anteil") as f64);
        self.umfeld_saisonstart();
        // with the board's goals on, the letter about them says it all
        if !self.fired && !self.feature("vorstandsziele") { // roh
            let c = self.club();
            let t = crate::tf!("ui.game.neue_saison_unser_ziel_ist", date::season_label(self.world.season), c.goal_kind, c.goal_pos, money(self.transfer_budget));
            self.msg(5, "Präsidium", crate::inhalt::t("ui.game.die_neue_saison"), &t, Action::None); // roh
        }
        self.urlaub_rueckkehr();
        self.touren_saison();
        self.leistungstest();
        self.rueckblick_fertig(rueckblick);
    }
    /// One new young player of position `pos` for club `c` (the season refill when no free agent fits, kaderschutz.rs).
    pub fn regen_pos(&mut self, c: usize, pos: &'static str) { self.regen_mit(c, 1, Some(pos)); }
    #[allow(dead_code)]
    fn regen(&mut self, c: usize, n: usize) { self.regen_mit(c, n, None); }
    fn regen_mit(&mut self, c: usize, n: usize, fest: Option<&'static str>) {
        let lv = self.world.clubs[c].level;
        // the lower limit fits a small club (it was 40 for everybody, more than some first teams)
        let unten = (lv - 14.0).clamp(crate::jugend::k("verein.unten"), 40.0);
        for _ in 0..n {
            let r = &mut self.world.rng;
            let pos = fest.unwrap_or([crate::id("GK"), crate::id("CB"), crate::id("LB"), crate::id("RB"), crate::id("DMF"), crate::id("CMF"), crate::id("AMF"), crate::id("LWF"), crate::id("RWF"), crate::id("CF")][r.int(0, 9) as usize]);
            let age = r.int(17, 21) as u8;
            let ovr = (lv - 8.0 + r.gauss(3.0)).clamp(unten, 80.0);
            let talent = (r.gauss(0.35) + 1.0).clamp(0.15, 2.3);
            let sk = format!("nachfolger:{}:{}:{}", self.world.clubs[c].id, self.world.season, self.world.players.len()); // roh
            let nat = self.jugend_nat(c, &sk);
            let name = self.name_aus(&self.namen_von(nat), &sk);
            let p = self.nachwuchs_anlegen(c, name, pos, age, ovr, (ovr + 8.0 * talent).min(92.0), nat, 0);
            let pl = &mut self.world.players[p];
            (pl.talent, pl.know) = (talent, 0.1);
        }
    }
    /// Season end: promotion and relegation by the league rules, then second teams out of their first team's league.
    fn promotion(&mut self) {
        let n = self.world.leagues.len();
        let tables: Vec<Vec<Row>> = (0..n).map(|l| self.world.table(l)).collect(); // final tables before anybody moves
        self.world.geld_erfolg(&tables);
        self.aufstieg_abstieg(&tables);
        // a second team may not play in the league of its first team: one tier down, the next club of the table goes up
        let reihen: Vec<Vec<usize>> = tables.iter().map(|t| t.iter().map(|r| r.club).collect()).collect();
        for (z, von, nach, k, geschaetzt) in self.world.zweite_trennen(&reihen) {
            let (zn, en, kn) = (self.world.clubs[z].name.clone(), self.world.clubs[self.world.erste_von(z).unwrap()].name.clone(), self.world.clubs[k].name.clone());
            let t = crate::tf!("ui.game.wird_in_eingeteilt_eine_zweite", zn, self.world.leagues[nach].anzeige(), if geschaetzt { crate::inhalt::t("ui.game.staffel_geschaetzt") } else { "" }, en, self.world.leagues[von].anzeige(), kn);
            if self.world.erste_von(z) == Some(self.own) || k == self.own { self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), &crate::tf!("ui.game.spielt_eine_stufe_tiefer", zn), &t, Action::None); }
            if k == self.own || z == self.own {
                let (neu, alt) = (self.world.clubs[self.own].league, if k == self.own { nach } else { von });
                self.world.leagues[neu].detail = 0;
                self.world.leagues[alt].detail = if self.world.leagues[alt].key.contains("D1_LEAGUE") { 1 } else { 2 };
            }
            self.news(&crate::tf!("ui.game.spielt_eine_stufe_tiefer", zn), &t);
        }
    }
    /// Promotion and relegation by daten/ligaregeln.toml (ligaregeln.rs saisonwechsel), then money and messages.
    fn aufstieg_abstieg(&mut self, tables: &[Vec<Row>]) {
        for w in self.world.saisonwechsel(tables) {
            let (d, u, upper, lower) = (w.ab, w.auf, w.oben, w.ziel);
            // money follows the league (vereinsgeld.rs), wages are cut after a big drop
            let (lu, ll) = (self.world.leagues[upper].level, self.world.leagues[lower].level);
            let ratio = ((ll - lu) / 8.0).exp() as f64;
            self.world.geld_ligawechsel(d, upper, lower);
            self.world.geld_ligawechsel(u, lower, upper);
            if ratio < 0.75 { let z = if self.world.geld > 0 { crate::regeln::f("vereinsgeld", "wandel.abstieg_gehalt") as f64 } else { 0.85 }; for p in self.world.clubs[d].squad.clone() { self.world.players[p].wage *= z; } }
            let wie = match w.grund { "Relegation" => crate::inhalt::t("ui.game.ueber_die_relegation"), "Play-off" => crate::inhalt::t("ui.game.ueber_die_play_offs"), "Playout" => crate::inhalt::t("ui.game.nach_dem_playout"), _ => "" }; // roh
            if w.grund == "Relegation" || lower == self.league() || upper == self.league() { // roh
                let (dn, un) = (self.world.clubs[d].name.clone(), self.world.clubs[u].name.clone());
                if w.grund == "Relegation" { self.news(&crate::tf!("ui.game.gewinnt_die_relegation", un), &crate::tf!("ui.game.spielt_naechste_saison_in_muss", un, self.world.leagues[upper].anzeige(), dn)); } // roh
            }
            if d == self.own || u == self.own {
                let cn = self.club().name.clone();
                let t = if d == self.own { crate::tf!("ui.game.abstieg_spielt_naechste_saison_in", wie, cn, self.world.leagues[lower].anzeige(), if w.geschaetzt { crate::inhalt::t("ui.game.staffel_geschaetzt") } else { "" }) } else { crate::tf!("ui.game.aufstieg_spielt_naechste_saison_in", wie, cn, self.world.leagues[upper].anzeige()) };
                self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), if d == self.own { crate::inhalt::t("vw.praemie.wb.abstieg") } else { crate::inhalt::t("vw.praemie.wb.aufstieg") }, &t, Action::None);
                self.news(&t, "");
                let (nl, ol) = if d == self.own { (lower, upper) } else { (upper, w.unten) };
                self.world.leagues[nl].detail = 0;
                self.world.leagues[ol].detail = if self.world.leagues[ol].key.contains("D1_LEAGUE") { 1 } else { 2 };
            }
        }
    }

    // ------------------------------------------------------------ FL27 (Modul-Paket FL27-Anbindung)
    /// The career folder: original backup, pesdb copy, backups and match files.
    pub fn karriere_dir(&self) -> std::path::PathBuf { save_dir().join(&self.save_name) }
    /// The career's own CPK (name fixed once, Übergabe Daten §8.1) and quelle.json {spiel, welt, cpk} in the career folder.
    pub fn fl27_cpk(&mut self) -> String {
        if self.fl27_cpk.is_empty() {
            let name = self.club().name.clone();
            self.fl27_cpk = fl27::cpk_name(&name, &fl27::sider().join(crate::id("livecpk")), &cpk_vergeben());
            let q = serde_json::json!({"spiel": fl27::spielordner(), "welt": format!("SiderAddons/livecpk/{}", fl27::welt_name(&self.welt())), "cpk": self.fl27_cpk});
            let _ = fl27::atomic_write(&self.karriere_dir().join("quelle.json"), serde_json::to_string_pretty(&q).unwrap().as_bytes());
        }
        self.fl27_cpk.clone()
    }
    /// CPKs of the other CalcioM careers (their quelle.json); only these may be commented out in sider.ini.
    pub fn fl27_andere(&self) -> Vec<String> {
        std::fs::read_dir(save_dir()).map(|d| d.flatten().filter_map(|e| {
            let q: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(e.path().join("quelle.json")).ok()?).ok()?;
            q["cpk"].as_str().map(|x| x.to_string())
        }).filter(|n| *n != self.fl27_cpk).collect()).unwrap_or_default()
    }
    pub fn welt(&self) -> std::path::PathBuf {
        if self.fl27_welt.is_empty() { return fl27::welt_ordner(&fl27::sider()); }
        let p: std::path::PathBuf = self.fl27_welt.clone().into();
        if p.is_dir() { return p; }
        // the game folder moved (Fabian 29.11.: sp-football-life-2026 became -2027, no photos and crests any more):
        // the world folder of the same name in today's livecpk
        p.file_name().map(|n| fl27::sider().join(crate::id("livecpk")).join(n)).filter(|q| q.is_dir()).unwrap_or(p)
    }
    pub fn match_clubs(&self) -> Option<(usize, usize)> {
        let f = self.sandbox_aktiv.or_else(|| self.today_match()).map(|t| self.fixture(t)).or_else(|| self.next_match())?;
        Some((f.h, f.a))
    }
    /// The same as FL27's team ids.
    pub fn match_ids(&self) -> Option<(u32, u32)> { self.match_clubs().map(|(h, a)| (self.world.clubs[h].id, self.world.clubs[a].id)) }
    /// Lineup in the order of the formation places (place 0 = keeper), then the bench; only players of the FL database.
    /// The squads as FL27 loaded them at its start (written by the match start), for the restart check.
    pub fn start_asg_datei(&self) -> Option<std::path::PathBuf> {
        if self.fl27_cpk.is_empty() { return None; }
        crate::livepatch::live_dir(&fl27::sider().join(crate::id("livecpk")).join(&self.fl27_cpk).join("common/etc/pesdb")).map(|d| d.join("start_asg.bin")) // roh
    }
    /// The substitutions FL27 gets: in 90 minutes, one more in extra time.
    /// shortcut: 5 at most in 90 minutes, nobody has seen FL27 take 6 (Community Shield); raise it after a test in the game.
    fn fl27_wechsel(&self) -> (u8, u8) { let w = self.wechsel_regel(); (w.max.min(5), w.verlaengerung) }
    /// The limit in a match played in FL27: read from the game, else what it was given.
    pub(crate) fn fl27_wechselgrenze(&self, subs: &pesm_coaching_zone::live::SubsInfo, side: usize) -> usize {
        if subs.from_memory && subs.limit[side] > 0 { subs.limit[side] as usize } else { self.fl27_wechsel().0 as usize }
    }
    /// The bench FL27 gets next to the eleven `xi`: it shows 12 at most and leaves out the rest (lucalan 28.12.: no striker
    /// left). Who goes first: the ones filled up before the coach's own picks, then rather not the last man of a part of
    /// the team, then the weakest; the last keeper never.
    fn fl27_bank(&self, club: usize, xi: &[usize]) -> Vec<usize> {
        let (mut bank, wahl) = if club == self.own { (self.bank_fuer(xi), &self.bank[..]) } else { (self.gegner_bank(club, xi), &[][..]) };
        let teil = |p: usize| crate::world::part_of(&self.world.players[p].pos);
        while bank.len() > 12 {
            let letzter = |p: usize| bank.iter().filter(|&&q| teil(q) == teil(p)).count() == 1;
            let rang = |p: usize| (wahl.contains(&p), letzter(p));
            let Some(weg) = bank.iter().copied().filter(|&p| teil(p) != 0 || !letzter(p)).min_by(|&a, &b| rang(a).cmp(&rang(b)).then(self.world.players[a].ovr.total_cmp(&self.world.players[b].ovr))) else { break };
            bank.retain(|&p| p != weg);
        }
        bank
    }
    /// Bench and reserve as the line-up page and FL27 list them: keeper, defence, midfield, attack, each by the overall shown.
    pub(crate) fn bank_ordnen(&self, v: &mut [usize]) {
        self.nach_staerke(v);
        v.sort_by_key(|&p| crate::world::part_of(&self.world.players[p].pos));
    }
    /// The matchday squad FL27 gets: eleven and the bench of the rules, 12 on it at most.
    fn fl27_kader(&self) -> u8 { 11 + self.wechsel_regel().bank.min(12) }
    pub(crate) fn fl27_order(&self, club: usize, known: &std::collections::HashSet<u32>) -> Vec<u32> {
        let xi = if club == self.own { self.current_xi() } else { self.gegner_elf(club) };
        let mut bench = self.fl27_bank(club, &xi.iter().map(|x| x.1).collect::<Vec<_>>());
        if club == self.own {
            // the bench in the order the line-up page shows it (keeper, defence, midfield, attack, each by strength), then
            // the reserve the same way: FL27 shows up to 12 substitutes and took the rest in its old order (Discord 04.12.)
            self.bank_ordnen(&mut bench);
            let mut reserve: Vec<usize> = self.squad().into_iter().filter(|p| !xi.iter().any(|x| x.1 == *p) && !bench.contains(p)).collect();
            self.bank_ordnen(&mut reserve);
            bench.extend(reserve);
        }
        xi.iter().map(|x| x.1).chain(bench).filter(|&p| self.world.verfuegbar(p)).map(|p| self.world.players[p].id).filter(|id| known.contains(id)).collect()
    }
    /// Step 5 (Paket 1): abilities, age, new players (own records in Player.bin, also youth and regens), transfers,
    /// shirt numbers and the lineups of both clubs into the career's pesdb copy. The original world is never touched.
    pub fn fl27_vorbereiten(&mut self) -> Result<String, String> {
        let (n, _) = self.fl27_schreiben()?;
        let (changed, new_recs, wechsel) = self.fl27_letzte;
        let _ = n;
        Ok(crate::tf!("ui.game.spieler_aktualisiert_neue_spieler_angele", changed, new_recs, wechsel))
    }
    /// The write itself (match start and live writing, live.rs): returns the number of changed players and the files
    /// that were written (only changed ones). Line-ups of the next match's clubs when one is planned.
    pub fn fl27_schreiben(&mut self) -> Result<(usize, Vec<&'static str>), String> {
        // the steps' times for calciom.log (db_schreiben): a slow write names its slow step
        let t0 = std::time::Instant::now();
        let mut schritte: Vec<(&str, f64)> = vec![];
        let mut mess = |name: &'static str| schritte.push((name, t0.elapsed().as_secs_f64() * 1000.0));
        let k = self.karriere_dir();
        let welt = self.welt();
        fl27::karriere_pesdb_anlegen(&k, &welt)?;
        let pesdb = fl27::karriere_pesdb(&k);
        let mut pb = crate::pesdb::PlayerBin::load(&pesdb.join("Player.bin"))?;
        let (mut new_recs, mut changed) = (0, 0);
        let mut live_attr: Vec<(u32, Vec<(usize, u8)>)> = vec![];
        // templates per position for new players: preferably players without a league club (less visible in FL27), up to 200 each
        let free: std::collections::HashSet<u32> = self.world.players.iter().filter(|p| p.team == -1).map(|p| p.id).collect();
        let mut tmpl: std::collections::HashMap<u8, Vec<usize>> = std::collections::HashMap::new();
        for pass in [true, false] {
            for i in 0..pb.n() {
                let v = tmpl.entry(pb.position(i)).or_default();
                if v.len() < 200 && free.contains(&pb.id(i)) == pass && !v.contains(&i) { v.push(i); }
            }
        }
        // before anything asks for the opponent's eleven: it depends on his coach's formation
        self.world.trainer_formationen(&welt.join("common/etc/pesdb")); // roh
        mess(crate::id("laden"));
        let fremd: Vec<bool> = self.world.clubs.iter().map(|c| c.fremd).collect();
        // short names per club, so two generated players of one squad get an initial on the shirt
        let nachname = |p: &Player| p.kurz().to_lowercase();
        let mut nachnamen: std::collections::HashMap<(i32, String), u32> = std::collections::HashMap::new();
        for p in self.world.players.iter().filter(|p| p.team >= 0) { *nachnamen.entry((p.team, nachname(p))).or_default() += 1; }
        // Europe (Fabian 29.11.: FL27 did not start with an unregistered player in the eleven): the assistant takes the
        // unregistered out of the eleven and the bench first and says so, as for a simulated match
        if let Some((wo, _)) = self.today_match() { self.meldung_pruefen(wo); }
        self.elf_halten();
        self.eingespielt_stand();
        let abzug: std::collections::HashMap<u32, (String, f32)> = self.fl27_abzuege().into_iter().map(|(slot, p, ab)| (self.world.players[p].id, (slot, ab))).collect();
        for p in self.world.players.iter_mut() {
            if p.team == -2 || p.attrs.len() != 25 || p.team >= 0 && fremd[p.team as usize] { continue; }
            let i = match pb.index.get(&p.id) {
                Some(&i) => i,
                None => {
                    let pos = crate::pesdb::pos_index(&p.pos);
                    let pp = if p.pp.len() == 13 { p.pp.clone() } else { let mut v = vec![0; 13]; v[pos as usize] = 2; v };
                    let i = pb.new_player(tmpl.get(&pos).map(|v| v.as_slice()).unwrap_or(&[]), p.id, &p.name, pos, &pp, &p.attrs, p.age, p.style, p.skills);
                    if p.nat > 0 { pb.set_nat(i, p.nat); } // the new player's country (academy: the club's country)
                    new_recs += 1;
                    i
                }
            };
            let before = pb.data[i * crate::pesdb::REC..(i + 1) * crate::pesdb::REC].to_vec();
            let attrs_vor = pb.attrs(i);
            // the form bonus goes into the game for every player (both teams), always from the true strength, never added up
            // and today's elevens less for neighbours who do not know each other yet (eingespielt.rs), more or less against
            // the old club (exverein.rs)
            pb.set_attrs(i, &match abzug.get(&p.id) { Some((slot, ab)) => crate::eingespielt::attrs_fuer_fl27(p, slot, *ab), None => crate::world::attrs_mit_zuschlag(p) });
            pb.set_age(i, p.age);
            // a retrained player plays his new position in the game too (Fabian 25.11.: Xhaka DMF in CalcioM, CMF in FL27)
            let pos = crate::pesdb::pos_index(&p.pos);
            if pb.position(i) != pos { pb.set_position(i, pos); }
            if p.pp.len() == 13 && pb.positions(i)[..] != p.pp[..] { pb.set_positions(i, &p.pp); }
            // a re-rolled academy player keeps his record: name and country follow
            if p.youth > 0 && pb.name(i) != p.name { pb.set_name(i, &p.name); }
            if p.youth > 0 && p.nat > 0 && pb.nat(i) != p.nat { pb.set_nat(i, p.nat); }
            pb.trikot_kuerzen(i, p.nat, nachnamen.get(&(p.team, nachname(p))).is_some_and(|&n| n > 1));
            // the playing style always goes in: it is the player's role chosen in the tactics (Fabian 23.11.)
            // the body CalcioM shows goes into the game (generated players, also the ones redrawn by `koerper_nachtragen`)
            if p.profil.koerper[0] > 0 && pb.koerper(i) != p.profil.koerper { pb.set_koerper(i, p.profil.koerper); }
            if p.ent.an { pb.set_style_skills(i, p.style, p.skills); } else if pb.style(i) != p.style { pb.set_style(i, p.style); }
            if pb.data[i * crate::pesdb::REC..(i + 1) * crate::pesdb::REC] != before[..] { changed += 1; }
            let attrs_nach = pb.attrs(i);
            let diff: Vec<(usize, u8)> = (0..25).filter(|&k| attrs_vor[k] != attrs_nach[k]).map(|k| (k, attrs_nach[k])).collect();
            if !diff.is_empty() && new_recs == 0 { live_attr.push((p.id, diff)); }
            p.db = true;
        }
        // the person's own shirt names win over the short ones above; a failure never stops the match
        if let Err(e) = self.trikotnamen_anwenden(&mut pb, &k) { fl27::log(&e); }
        mess(crate::id("spieler"));
        let known: std::collections::HashSet<u32> = pb.index.keys().copied().collect();
        let (head, mut a) = fl27::asg_laden(&pesdb)?;
        let a0 = a.clone();
        let spiel = self.match_clubs();
        let mut raus = self.nicht_gemeldet_heute();
        // on match day only the eleven and the bench stay in our FL27 squad (Kai 20.12.: FL27 fills its own, longer bench
        // from the rest and lets any of them be picked); the reserves come back at the next write like the unregistered
        if self.today_match().is_some() {
            let xi: Vec<usize> = self.current_xi().iter().map(|x| x.1).collect();
            let bank = self.fl27_bank(self.own, &xi);
            let reserve: Vec<usize> = self.squad().into_iter().filter(|p| !xi.contains(p) && !bank.contains(p) && !raus.contains(p)).collect();
            raus.extend(reserve);
        }
        let raus_ids: Vec<u32> = raus.iter().map(|&p| self.world.players[p].id).collect();
        let mut plan_neu = false;
        let mut tactics_neu: Vec<u32> = vec![];
        let mut gegner_neu: Vec<u32> = vec![];
        let n = asg_abgleichen(&self.world, &mut a, &known, &spiel.map(|(h, aw)| vec![h, aw]).unwrap_or_default())?;
        // players back from the reserve get the set-piece and captain flags of the world again (transfer drops them)
        fl27::schuetzen_zurueck(&mut a, &a0, &k.join("original").join(fl27::welt_name(&welt)).join("common/etc/pesdb")); // roh
        // not registered for today's European match: out of the FL27 squad too (Fabian 25.11.); back at the next write
        let own_id = self.world.clubs[self.own].id;
        for p in raus { let id = self.world.players[p].id; if a.iter().any(|x| x.pid == id && x.team == own_id) { fl27::transfer(&mut a, id, own_id, 0, 0)?; } }
        // the other side the same (edwinsyah 23.12.: 9 substitutes for us, 12 for them): FL27 fills its bench up from the squad
        if let (Some((h, aw)), Some(_)) = (spiel, self.sandbox_aktiv.or_else(|| self.today_match())) {
            for c in [h, aw].into_iter().filter(|&c| c != self.own) {
                let (id, order) = (self.world.clubs[c].id, self.fl27_order(c, &known));
                if order.len() < 11 { continue; } // too few fit players: FL27 needs the rest
                for &p in &self.world.clubs[c].squad { let pid = self.world.players[p].id; if !order.contains(&pid) { fl27::transfer(&mut a, pid, id, 0, 0)?; } }
            }
        }
        if let Some((h, aw)) = spiel {
            for c in [h, aw] {
                let mut order = self.fl27_order(c, &known);
                if c == self.own { order.retain(|x| !raus_ids.contains(x)); }
                let id = self.world.clubs[c].id;
                // a club without a Tactics.bin record (GigaPack: 38 clubs) gets Plan A and B first, so formation and plan can go in
                if matches!(fl27::tactics_anlegen(&pesdb, id), Ok(true)) { tactics_neu.push(id); }
                // the opponent's plan for this match (taktik9.rs gegner_taktik): his switches and sliders into FL27 too
                if c != self.own {
                    let neu = match self.gegner_taktik(c) {
                        Some((k9, t)) => {
                            let r = fl27::regler_schreiben(&pesdb, id, Some(t.kompakt.clamp(1, 10) as u8), Some(crate::taktik9::unterstuetzung(&k9)), Some(t.linie.clamp(1, 10) as u8));
                            let s = fl27::schalter_schreiben(&pesdb, id, [t.angriff, t.aufbau, t.breite, t.stellung, t.abwehr, t.kontrolle, t.pressing]);
                            // his Plan B (behind: open up) into the second set (feature gegner_fl27), else the world's own back
                            let original = self.karriere_dir().join("original").join(fl27::welt_name(&welt)).join("common/etc/pesdb"); // roh
                            let b = if self.feature("gegner_fl27") { // roh
                                let kb = crate::gegnerplan::plan_nach(&k9, crate::gegnerplan::Art::Aufmachen);
                                let tb = self.gegner_fl27(&kb);
                                let r2 = fl27::regler_schreiben_satz(&pesdb, id, 1, Some(tb.kompakt.clamp(1, 10) as u8), Some(crate::taktik9::unterstuetzung(&kb)), Some(tb.linie.clamp(1, 10) as u8));
                                let s2 = fl27::schalter_schreiben_satz(&pesdb, id, 1, [tb.angriff, tb.aufbau, tb.breite, tb.stellung, tb.abwehr, tb.kontrolle, tb.pressing]);
                                matches!(r2, Ok(true)) || matches!(s2, Ok(true))
                            } else { matches!(fl27::plan_zurueck_satz(&pesdb, &original, id, 1), Ok(true)) };
                            matches!(r, Ok(true)) || matches!(s, Ok(true)) || b
                        }
                        // switched off: an earlier plan of ours goes back to the world's own
                        None => matches!(fl27::plan_zurueck(&pesdb, &self.karriere_dir().join("original").join(fl27::welt_name(&welt)).join("common/etc/pesdb"), id), Ok(true)), // roh
                    };
                    if neu { gegner_neu.push(id); }
                }
                if c == self.own {
                    // our formation as in CalcioM: code and spot of each slot, the eleven in the same order (Fabian 22.11.)
                    let (slots, spots) = (self.eigene_slots(), self.eigene_spots());
                    let mut plaetze: Vec<(u8, u8, u8, u32)> = slots.iter().zip(spots.iter()).enumerate().map(|(i, (s, &(x, y)))| { let p = fl27::platz_aus_lage(crate::pesdb::pos_index(s), x, y); (p.0, p.1, p.2, order.get(i).copied().unwrap_or(0)) }).collect();
                    // the places in the order of the world's data (game test 22.11.: otherwise RB/CB and RM/CM swap)
                    fl27::formation_ordnen(&mut plaetze);
                    // with and against the ball: the same players on the places of the other formation, in the order the
                    // kick-off places got (Fabian 24.11.)
                    let anders = |k: u8| -> Vec<(u8, u8, u8)> {
                        if k == 1 && self.formation_ball.is_none() && self.frei_ball.len() != 11 || k == 2 && self.formation_gegen.is_none() && self.frei_gegen.len() != 11 { return plaetze.iter().map(|p| (p.0, p.1, p.2)).collect(); }
                        let (sl, sp) = (self.satz_slots(k), self.satz_spots(k));
                        let roh: Vec<(u8, u8, u8, u32)> = sl.iter().zip(sp.iter()).enumerate().map(|(i, (s, &(x, y)))| { let p = fl27::platz_aus_lage(crate::pesdb::pos_index(s), x, y); (p.0, p.1, p.2, order.get(i).copied().unwrap_or(0)) }).collect();
                        plaetze.iter().map(|b| roh.iter().find(|r| r.3 == b.3).map(|r| (r.0, r.1, r.2)).unwrap_or((b.0, b.1, b.2))).collect()
                    };
                    let (mit, gegen) = (anders(1), anders(2));
                    // our sliders from the CalcioM tactics: compactness and defensive line (support range stays the world's)
                    let r = fl27::regler_schreiben(&pesdb, id, Some(self.tactic.kompakt.clamp(1, 10) as u8), Some(crate::taktik9::unterstuetzung(&self.t9)), Some(self.tactic.linie.clamp(1, 10) as u8));
                    // and the seven team switches of the game plan (Fabian 29.11.: every tactic option into the game)
                    let t = &self.tactic;
                    let s = fl27::schalter_schreiben(&pesdb, id, [t.angriff, t.aufbau, t.breite, t.stellung, t.abwehr, t.kontrolle, t.pressing]);
                    plan_neu |= matches!(r, Ok(true)) || matches!(s, Ok(true));
                    let grund: Vec<(u8, u8, u8)> = plaetze.iter().map(|p| (p.0, p.1, p.2)).collect();
                    if fl27::formation_schreiben_saetze(&pesdb, id, [&grund, &mit, &gegen]).is_ok() && order.len() >= 11 {
                        let elf: Vec<u32> = plaetze.iter().map(|p| p.3).collect();
                        order.splice(..11, elf);
                    }
                } else {
                    // the formation his eleven was picked for into the file: the coach's favourite or fallback (Fabian
                    // 22.11.). The world's own is there already with its sets for with and against the ball, unless an
                    // earlier coach's is still in its place
                    let mut codes = fl27::formation_codes(&pesdb, id).unwrap_or_default();
                    if let Some(f) = self.gegner_plaetze(c).filter(|f| self.world.formation_wahl(c, self.own, self.abs()).is_some() || !f.iter().map(|x| x.0).eq(codes.iter().copied())) {
                        let mut p: Vec<(u8, u8, u8, ())> = f.into_iter().map(|x| (x.0, x.1, x.2, ())).collect();
                        fl27::formation_ordnen(&mut p);
                        let plaetze: Vec<(u8, u8, u8)> = p.iter().map(|x| (x.0, x.1, x.2)).collect();
                        if fl27::formation_schreiben(&pesdb, id, &plaetze).is_ok() { codes = plaetze.iter().map(|x| x.0).collect(); }
                    }
                    if codes.len() == 11 && order.len() >= 11 {
                        // each on the place he was picked for; someone from the bench (an empty place) by his position
                        let platz: std::collections::HashMap<u32, u8> = self.gegner_elf(c).iter().map(|x| (self.world.players[x.1].id, crate::pesdb::pos_index(&x.0))).collect();
                        let elf: Vec<(u8, u32)> = order[..11].iter().map(|&pid| (platz.get(&pid).copied().or_else(|| self.world.players.iter().find(|p| p.id == pid).map(|p| crate::pesdb::pos_index(&p.pos))).unwrap_or(5), pid)).collect();
                        order.splice(..11, fl27::nach_formation(&codes, &elf));
                    }
                }
                fl27::set_lineup(&mut a, id, &order)?;
                // our set-piece takers as in CalcioM (Discord 24.11.: they did not reach the game plan)
                if c == self.own { let t = |art: u8| self.schuetze(art).map(|p| self.world.players[p].id); fl27::schuetzen_setzen(&mut a, id, [t(1), t(2), t(0), t(3)]); }
                // the other side's captain among its starters (Discord 07.12.: the opponent's keeper always wore the armband)
                else { let k = gegner_kapitaen(&self.world, &order[..order.len().min(11)]); fl27::schuetzen_setzen(&mut a, id, [None, None, None, k]); }
            }
        }
        mess(crate::id("aufstellung"));
        let bytes = pb.bytes();
        // only changed files are written
        let player_neu = std::fs::read(pesdb.join("Player.bin")).ok().as_deref() != Some(&bytes[..]);
        let asg_neu = a != a0;
        let mut dateien = vec![];
        if player_neu { dateien.push("Player.bin"); }
        if asg_neu { dateien.push("PlayerAssignment.bin"); }
        mess(crate::id("packen"));
        if !dateien.is_empty() { fl27::pesdb_schreiben(&k, player_neu.then_some(&bytes[..]), head, asg_neu.then_some(&a[..]))?; }
        // promoted and relegated clubs into their new league (FL27 seems to take scoreboard and TV graphics from there, not proven in the game yet);
        // a failure leaves the old file and never stops the match
        let ligen: Vec<(String, Option<u16>, Vec<u32>)> = self.world.leagues.iter().map(|l| (l.name.clone(), self.world.cids.get(&l.key).copied(), l.teams.iter().map(|&t| self.world.clubs[t].id).collect())).collect();
        let mut liga_neu = fl27::ligen_schreiben(&pesdb, &ligen).unwrap_or_else(|e| { fl27::log(&e); vec![] });
        if !liga_neu.is_empty() { dateien.push("CompetitionEntry.bin"); }
        // as with the squads: against what the running FL27 loaded, else this write's changes
        if let Some(st) = self.start_asg_datei().and_then(|p| std::fs::read(p.with_file_name("start_ligen.bin")).ok()) { // roh
            liga_neu = fl27::pesdb_datei(&pesdb, "CompetitionEntry.bin").map(|d| fl27::liga_wechsler(&st, &d)).unwrap_or_default();
        }
        mess(crate::id("schreiben"));
        self.fl27_letzte = (changed, new_recs, n);
        // for the running game: teams whose entries changed go in live, transfers and new players too (Fabian 26.12.: no
        // restart for them)
        let mut teams: Vec<u32> = a.iter().chain(a0.iter()).map(|x| x.team).collect();
        teams.sort();
        teams.dedup();
        // also a team whose squad differs from what the running FL27 loaded (the snapshot taken at its start)
        let start: Option<Vec<fl27::Asg>> = self.start_asg_datei().and_then(|p| std::fs::read(p).ok()).map(|d| fl27::asg_parse(&d));
        let (mut live_teams, mut neustart) = (vec![], vec![]);
        // the entries per club, grouped once in list order (filtering the whole list per club took about a second with
        // the ~5,000 clubs of a GigaPack world)
        fn gruppen(v: &[fl27::Asg]) -> std::collections::HashMap<u32, Vec<&fl27::Asg>> { let mut g: std::collections::HashMap<u32, Vec<&fl27::Asg>> = std::collections::HashMap::new(); for x in v { g.entry(x.team).or_default().push(x); } g }
        let (g_alt, g_neu, g_start) = (gruppen(&a0), gruppen(&a), start.as_deref().map(gruppen));
        let leer: Vec<&fl27::Asg> = vec![];
        let set = |g: &std::collections::HashMap<u32, Vec<&fl27::Asg>>, t: u32| { let mut s: Vec<u32> = g.get(&t).unwrap_or(&leer).iter().map(|x| x.pid).collect(); s.sort(); s };
        for t in teams {
            if g_start.as_ref().is_some_and(|st| set(st, t) != set(&g_neu, t)) { live_teams.push(t); continue; }
            let alt: &Vec<&fl27::Asg> = g_alt.get(&t).unwrap_or(&leer);
            let neu: &Vec<&fl27::Asg> = g_neu.get(&t).unwrap_or(&leer);
            if alt.len() == neu.len() && alt.iter().zip(neu.iter()).all(|(x, y)| x.k == y.k && x.pid == y.pid) { continue; }
            live_teams.push(t);
        }
        // a changed game plan alone goes into the running game too (LivePatch 1.2, Fabian 29.11.)
        if plan_neu && !live_teams.contains(&own_id) { live_teams.push(own_id); }
        // the opponent's adapted plan (gegner_taktik) the same way, so a running FL27 gets it before kick-off
        for id in gegner_neu { if !live_teams.contains(&id) { live_teams.push(id); } }
        // new Tactics.bin records reach FL27 only at its next start
        for id in tactics_neu { live_teams.retain(|&x| x != id); if !neustart.contains(&id) { neustart.push(id); } }
        // the league too; the club's other changes still go in live
        for id in liga_neu { if !neustart.contains(&id) { neustart.push(id); } }
        self.live_aenderung = (live_attr, live_teams, neustart);
        self.gesichter_schreiben(); // faces of new players (gesichter.rs), read by FL27 at its next start
        mess(crate::id("gesichter"));
        let mut vor = 0.0;
        self.db_zeiten = schritte.iter().map(|&(n, t)| { let d = t - vor; vor = t; format!("{n} {d:.0}") }).collect::<Vec<_>>().join(", ");
        Ok((changed + new_recs + n, dateien))
    }
    /// Weather and time of day for the presets: midweek games at night, the weather by month (wetter.rs).
    pub fn fl27_wetter(&self, h: usize, day: u32, zeit: u16) -> (&'static str, &'static str) {
        let (_, m, _) = date::ymd(self.world.season, day);
        (self.world.wetter_fl27(day, h), tageszeit(m, zeit))
    }
    /// The time of day for FL27 and whether Day or Night was picked by hand; `anstoss`: the one by the kick-off time.
    fn tageszeit_vorgabe(&self, anstoss: &'static str) -> (&'static str, bool) {
        (fl27::TAGESZEIT.get((self.tageszeit_wahl as usize).wrapping_sub(1)).copied().unwrap_or(anstoss), matches!(self.tageszeit_wahl, 1 | 2))
    }
    /// The match rules (two legs): a single knock-out match goes to extra time and penalties in FL27; so does a
    /// second leg (community 02.12.): the LivePatch gives the game the first leg's score, it plays extra time only
    /// when the aggregate is level. First legs and league matches end after 90 minutes.
    pub(crate) fn spielregeln_text(&self) -> String {
        match self.next_termin() {
            Some((Wo::Pokal(ci), i)) => {
                let (vl, em) = self.fl27_entscheidung(ci, i);
                let hin = self.hinspiel(ci, i).filter(|_| em).map(|(h1, a1)| format!("hinspiel={h1}:{a1}\r\n")).unwrap_or_default(); // roh
                format!("verlaengerung={}\r\nelfmeter={}\r\n{hin}", vl as u8, em as u8) // roh
            }
            _ => "verlaengerung=0\r\nelfmeter=0\r\n".to_string(), // roh
        }
    }
    /// Step 7: competition (tournament id), home stadium, weather into S/flw (§4).
    pub fn fl27_vorgaben(&self) -> Result<String, String> {
        let s = fl27::sider();
        let pesdb = fl27::karriere_pesdb(&self.karriere_dir());
        // the competition of the match (league, domestic cup or Europe) gives the FL27 tournament look (Paket 2)
        let (tid, comp) = self.fl27_turnier(&s, &pesdb)?;
        // spieltitel (Fabian 04.12., test, default off): the competition's own Competition.bin id as "spiel=" for the LivePatch
        let comp = comp.filter(|_| self.feature("spieltitel")); // roh
        let (h, _) = self.match_clubs().ok_or(crate::inhalt::t("ui.game.kein_spiel_geplant"))?;
        let mt = std::fs::read_to_string(s.join("content/stadiums/map_teams.txt")).unwrap_or_default();
        let stadion = fl27::heimstadion(mt.trim_start_matches('\u{feff}'), self.world.clubs[h].id);
        let zeit = self.next_termin().map(|t| self.fixture(t).zeit).unwrap_or(0);
        let (w, t) = self.fl27_wetter(h, self.world.day, zeit);
        let w = fl27::WETTER.get((self.wetter_wahl as usize).wrapping_sub(1)).copied().unwrap_or(w);
        let (t, fest) = self.tageszeit_vorgabe(t);
        let regeln = Some(self.spielregeln_text());
        // no stadium file any more (Fabian 29.11.): the stadium module takes the home team's home stadium by itself, so
        // no file can stay behind and send later friendlies to the career's ground
        let (ws, wv) = self.fl27_wechsel();
        let regeln = regeln.map(|r: String| format!("{r}wechsel={ws}\r\nwechsel_vl={wv}\r\n")); // roh
        fl27::vorgaben_schreiben_mit(&s, tid, comp, Some(w), Some(t), fest, None, regeln)?;
        if self.start_stamina { let _ = self.start_stamina_schreiben(); }
        // display only: a failure never stops the match
        if let Err(e) = self.ovr_schreiben(&s) { fl27::log(&e); }
        Ok(crate::tf!("ui.game.wettbewerb_stadion_wetter", tid.map(|t| t.to_string()).unwrap_or(crate::inhalt::t("ui.wort.frei").into()), stadion.unwrap_or(crate::inhalt::t("ui.wort.frei").into()), w, t))
    }
    /// The direct-start line for the next match (fl27::direktmatch_zeile): FL27 team ids, extra time and penalties only
    /// for a single knock-out match (two legs CalcioM settles itself, as in flw/spielregeln.txt), final or semi-final.
    /// The kit numbers for a match on `day`: the person's choice for that day, else home kit 0, away kit 1.
    pub fn trikot_nr(&self, day: u32) -> (u8, u8) { self.trikotwahl.filter(|t| t.0 == day).map_or((0, 1), |t| (t.1, t.2)) }
    pub fn direktmatch_text(&self) -> Option<String> {
        let sk = if self.schwierigkeit > 0 { format!(" sk={}", self.schwierigkeit - 1) } else { String::new() }; // roh
        let (ws, wv) = self.fl27_wechsel();
        self.direktmatch_ohne_sk().map(|z| format!("{z} ws={ws} wv={wv} bk={}{sk}", self.fl27_kader())) // roh
    }
    /// The first leg of a second leg `i` in cup `ci`, played already: (goals of its home team, of its away team).
    /// Its home team is today's away team. None for every other match (also a second leg whose first leg is open).
    pub fn hinspiel(&self, ci: usize, i: usize) -> Option<(u8, u8)> {
        let c = &self.world.cups[ci];
        let x = c.fx.get(i)?;
        if x.leg != 2 || c.kind == 6 { return None; }
        c.fx.iter().find(|y| y.stage == x.stage && y.leg == 1 && y.f.h == x.f.a && y.f.a == x.f.h && y.f.hg >= 0 && y.f.ag >= 0).map(|y| (y.f.hg as u8, y.f.ag as u8))
    }
    /// Extra time in FL27 for a level knock-out match: not in friendlies and not in a round that goes straight to
    /// penalties (daten/pokalregeln.toml), as in the simulation (cups.rs finish_cup_match).
    fn vl_erlaubt(&self, ci: usize, i: usize) -> bool {
        self.world.mit_verlaengerung(ci, i)
    }
    /// Extra time and penalties in FL27 for cup match `i`, the same for flw/spielregeln.txt and the direct start: a single
    /// knock-out match and a second leg get them, a level group match with a bonus point only the shoot-out (Scottish League
    /// Cup), other group matches and first legs neither. The better placed club going through: 90 minutes like a league match.
    fn fl27_entscheidung(&self, ci: usize, i: usize) -> (bool, bool) {
        let (c, x) = (&self.world.cups[ci], &self.world.cups[ci].fx[i]);
        let einzel = (x.stage >= 20 || self.world.bonus_elfmeter(ci, x.stage)) && (x.stage != 33 || c.kind == 0) && x.leg == 0;
        let em = x.remis != 1 && (einzel || self.hinspiel(ci, i).is_some());
        (em && self.vl_erlaubt(ci, i), em)
    }
    fn direktmatch_ohne_sk(&self) -> Option<String> {
        let t = self.next_termin()?;
        let f = self.fixture(t);
        let kits = self.trikot_nr(f.day);
        let (mut vl, mut em, mut runde) = (false, false, None);
        if let Wo::Pokal(ci) = t.0 {
            let (c, x) = (&self.world.cups[ci], &self.world.cups[ci].fx[t.1]);
            if c.kind == 6 { return Some(fl27::direktmatch_zeile(self.world.clubs[f.h].id, self.world.clubs[f.a].id, kits, self.spielminuten, false, x.stage >= 20, None, self.direktstart)); }
            (vl, em) = self.fl27_entscheidung(ci, t.1);
            let (halb, fin) = if c.kind == 4 { let st = c.endrunden_stufe(x.stage); (matches!(st, 22 | 32), matches!(st, 23 | 33 | 34)) } else { (x.stage == 33, x.stage == 34) };
            runde = if fin { Some(53) } else if halb { Some(52) } else { None };
            // a second leg (community 02.12.): the first leg's score into the game's own two-leg rule (lh = today's
            // home team, la = today's away team), extra time and penalties only on a level aggregate
            if let Some((h1, a1)) = self.hinspiel(ci, t.1).filter(|_| em) {
                let z = fl27::direktmatch_zeile(self.world.clubs[f.h].id, self.world.clubs[f.a].id, kits, self.spielminuten, vl, em, runde, self.direktstart);
                return Some(format!("{z} lh={a1} la={h1}")); // roh
            }
        }
        Some(fl27::direktmatch_zeile(self.world.clubs[f.h].id, self.world.clubs[f.a].id, kits, self.spielminuten, vl, em, runde, self.direktstart))
    }
    /// The FL27 tournament id of the next match, picked from what the content maps know (Fabian 24.11.: entrance and
    /// scoreboard should find a fitting entry): the competition itself, then the same kind (Conference → Europa →
    /// Champions League, a super cup → the country's cup), then the country's league; Competition.bin byte 3 is the country.
    /// Also the Competition.bin id of the competition itself (the first key), when Competition.bin has it.
    /// None for friendlies and tours: no wettbewerb.txt, FL27 shows its own friendly look (evoweb 27.12.: Asia tour as FA Cup).
    fn fl27_turnier(&self, s: &std::path::Path, pesdb: &std::path::Path) -> Result<(Option<u16>, Option<u16>), String> {
        if matches!(self.next_termin(), Some((Wo::Pokal(ci), _)) if self.world.cups[ci].kind == 6) { return Ok((None, None)); }
        let comps = fl27::competitions(&fl27::pesdb_datei(pesdb, "Competition.bin")?);
        let land = fl27::regionen(&fl27::pesdb_datei(pesdb, "Competition.bin")?);
        let ids = fl27::pesdb_datei(pesdb, "CompetitionRegulation.bin").map(|d| fl27::turnier_ids(&d)).unwrap_or_default();
        let l = match self.next_termin() { Some((Wo::Liga(l), _)) => l, _ => self.league() };
        let liga = self.world.leagues[l].key.clone();
        let r = comps.iter().find(|c| c.1 == liga).and_then(|c| land.get(&c.0)).copied();
        // the country's competitions whose name has `teil` (D1 first), without the super cups unless asked for
        let im_land = |teil: &str| -> Vec<String> {
            let mut v: Vec<String> = comps.iter().filter(|c| r.is_some() && land.get(&c.0) == r.as_ref() && c.1.contains(teil) && (teil.contains(crate::id("SUPER")) || !c.1.contains(crate::id("SUPER")))).map(|c| c.1.clone()).collect();
            v.sort_by_key(|n| !n.contains("_D1_"));
            v
        };
        let uefa = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<String>>();
        let mut keys = vec![];
        match self.next_termin() {
            Some((Wo::Pokal(ci), i)) => {
                let c = &self.world.cups[ci];
                keys.push(c.key.clone());
                if c.key.ends_with("_D1_CUP") { keys.push(c.key.replace("_D1_CUP", "_CUP")); }
                match (c.kind, c.fx[i].stage == 34, c.country.is_empty()) {
                    (4 | 5, ..) => { keys.push(liga.clone()); keys.extend(im_land(crate::id("LEAGUE"))); }
                    (_, true, true) => keys.extend(uefa(&["UEFA_SUPER_CUP", "UEFA_CHAMPIONS_LEAGUE"])), // roh
                    (1, ..) => keys.extend(uefa(&["UEFA_CHAMPIONS_LEAGUE"])), // roh
                    (2, ..) => keys.extend(uefa(&["UEFA_EUROPE_LEAGUE", "UEFA_CHAMPIONS_LEAGUE"])), // roh
                    (3, ..) => keys.extend(uefa(&["FL_UECL", "UEFA_EUROPE_LEAGUE", "UEFA_CHAMPIONS_LEAGUE"])), // roh
                    (_, true, false) => { keys.extend(im_land("SUPER_CUP")); keys.extend(im_land("_CUP")); keys.extend(im_land(crate::id("LEAGUE"))); }
                    _ => { keys.extend(im_land("_CUP")); keys.extend(im_land(crate::id("LEAGUE"))); }
                }
            }
            _ => {
                // a league without a look of its own takes the nearest one above it, not the first division's (Kuka205
                // 22.12.: League Two came with the Premier League's badges)
                let stufe = |k: &str| self.world.leagues.iter().find(|x| x.key == k).map_or(u8::MAX, |x| x.stufe);
                let eigen = stufe(&liga);
                let mut v = im_land(crate::id("LEAGUE"));
                v.sort_by_key(|k| { let s = stufe(k); (s > eigen, s.abs_diff(eigen)) });
                keys.push(liga);
                keys.extend(v);
            }
        }
        let mut kand: Vec<u16> = keys.iter().filter(|k| !k.is_empty()).filter_map(|k| comps.iter().find(|c| &c.1 == k).and_then(|c| ids.get(&c.0)).copied()).collect();
        let mut gesehen = std::collections::HashSet::new();
        kand.retain(|t| gesehen.insert(*t));
        // the maps: scoreboard entries of this world (another world's folder there uses the same ids for other leagues) and
        // the walk-out branches of Entrance.lua
        let welt = fl27::welt_name(&self.welt());
        let fremd: Vec<String> = std::fs::read_dir(s.join(crate::id("livecpk"))).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| *n != welt && !crate::fl27::eigener_cpk(n) && s.join(crate::id("livecpk")).join(n).join("common/etc/pesdb").is_dir()).collect()).unwrap_or_default();
        let karten = [fl27::karten_tids(&std::fs::read_to_string(s.join("content/scoreboards/map_competitions.txt")).unwrap_or_default(), &fremd),
            fl27::entrance_tids(&String::from_utf8_lossy(&std::fs::read(s.join("modules/Entrance.lua")).unwrap_or_default()))];
        let comp = keys.first().and_then(|k| comps.iter().find(|c| &c.1 == k)).map(|c| c.0);
        Ok((fl27::turnier_waehlen(&kand, &karten), comp))
    }
    /// start_stamina.txt for BlankState222's module (its documented format): `teams = <home id>, <away id>`, then one
    /// line `<player id> = <1-100>` per player of both squads with CalcioM's fitness (100 is left out).
    pub fn start_stamina_schreiben(&self) -> Result<(), String> {
        let t = self.start_stamina_text()?;
        fl27::atomic_write(&fl27::sider().join("modules").join("start_stamina.txt"), t.as_bytes()) // roh
    }
    pub fn start_stamina_text(&self) -> Result<String, String> {
        let (h, a) = self.match_clubs().ok_or(crate::inhalt::t("ui.game.kein_spiel_geplant"))?;
        let mut t = format!("teams = {}, {}\r\n", self.world.clubs[h].id, self.world.clubs[a].id);
        for c in [h, a] {
            for &p in &self.world.clubs[c].squad {
                let pl = &self.world.players[p];
                let f = pl.fit.round().clamp(1.0, 100.0) as u32;
                if f < 100 { t += &format!("{} = {f}\r\n", pl.id); }
            }
        }
        Ok(t)
    }
    /// After a match (FL27 ended, closed by itself or crashed before): the presets CalcioM wrote are removed, so later
    /// matches in FL27 choose look, stadium and weather by themselves again. On request the career database goes off too.
    pub fn vorgaben_aufraeumen(&mut self) -> Option<String> {
        if self.vorgaben_gesetzt.is_empty() { return None; }
        let s = fl27::sider();
        let mut text = match fl27::vorgaben_zuruecksetzen(&s, &self.vorgaben_gesetzt) {
            Ok(g) if g.is_empty() => crate::inhalt::t("ui.fl27.vorgaben_zurueck").to_string(),
            Ok(g) => crate::tf!("ui.fl27.vorgaben_geaendert", g.join(", ")),
            Err(e) => return Some(crate::tf!("ui.fl27.vorgaben_fehler", e)),
        };
        self.vorgaben_gesetzt.clear();
        // FL27 is closed after the match (ended, broken off or crashed), or CalcioM starts again: sider.ini goes back to
        // the state without CalcioM, so FL27 started by hand opens normally (Fabian 26.11.). Never while FL27 runs: the
        // quick start keeps its setup between matches, and the next start from CalcioM sets it up again.
        let (k, cpk) = (self.karriere_dir(), self.fl27_cpk());
        text = match fl27::sider_ini_anwenden(&k, &s, |t| Ok(fl27::sider_ini_ohne_calciom(t, &cpk))) { Ok(true) => crate::tf!("ui.fl27.und_db_aus", text), Ok(false) => text, Err(e) => crate::tf!("ui.fl27.db_aus_fehler", text, e) };
        self.save_gemeldet();
        Some(text)
    }
    /// Right after a match (result taken over, or FL27 reported the end): FL27 often stays open, so the presets go at once
    /// and a friendly played next in FL27 picks its own stadium, weather and competition again (Fehlerliste Nr. 22: the
    /// career's home stadium in every later match). The list stays, so sider.ini still goes back when FL27 closes.
    pub fn vorgaben_nach_spiel(&self) -> Option<String> {
        if self.vorgaben_gesetzt.is_empty() { return None; }
        fl27::vorgaben_zuruecksetzen(&fl27::sider(), &self.vorgaben_gesetzt).err().map(|e| crate::tf!("ui.fl27.vorgaben_fehler", e))
    }
    /// Why FL27 would not get the home stadium (Fabian 26.11.: "how do we check it?"): no line for the home team in
    /// map_teams.txt, its folder missing, or a stadiums.lua without the CalcioM addition. None: all set.
    pub fn stadion_warnung(&self) -> Option<String> {
        let (h, _) = self.match_clubs()?;
        let s = fl27::sider();
        let mt = std::fs::read_to_string(s.join("content/stadiums/map_teams.txt")).unwrap_or_default();
        let club = &self.world.clubs[h];
        let Some(st) = fl27::heimstadion(mt.trim_start_matches('\u{feff}'), club.id) else { return Some(crate::tf!("ui.game.stadion_fehlt", club.name, club.id)) };
        if !s.join("content/stadiums").join(st.replace('\\', "/")).is_dir() { return Some(crate::tf!("ui.game.stadionordner_fehlt", st)); }
        let lua = std::fs::read_to_string(s.join("modules/common/stadiums.lua")).unwrap_or_default(); // roh
        (!lua.contains("pesm_stadion(ctx)")).then(|| crate::inhalt::t("ui.game.stadion_lua_fehlt").to_string()) // roh
    }
    /// What the person does in FL27 (§5.10).
    pub fn fl27_ansage(&self) -> Vec<String> {
        let Some((h, a)) = self.match_clubs() else { return vec![] };
        let s = fl27::sider();
        let mt = std::fs::read_to_string(s.join("content/stadiums/map_teams.txt")).unwrap_or_default();
        let st = fl27::heimstadion(mt.trim_start_matches('\u{feff}'), self.world.clubs[h].id).unwrap_or_else(|| crate::inhalt::t("ui.game.freie_wahl").into());
        let mut v = if self.fl27_offen { vec![crate::inhalt::t("ui.live.livepatch_bereit").to_string()] } else { vec![] };
        v.extend([
            crate::tf!("flw.start.anleitung.controller", if h == self.own { crate::inhalt::t("zentrale.k.heim") } else { crate::inhalt::t("zentrale.k.auswaerts") }),
            crate::tf!("flw.start.anleitung.teams", self.world.clubs[h].name, self.world.clubs[a].name),
            crate::tf!("flw.start.anleitung.stadion", st),
            crate::inhalt::t("flw.start.anleitung.anstoss").into(),
        ]);
        // the tactics note (Konzept Taktik 5.1): what to set in FL27's own tactics menu, before the kick-off line
        let anstoss = v.pop();
        v.push(crate::inhalt::t("ui.tz.titel").to_string());
        v.extend(self.taktikzettel().into_iter().map(|z| format!("  {z}")));
        v.extend(anstoss);
        v
    }
    /// team_fn for the reader: majority of the side's player ids in the career's PlayerAssignment.bin (§1.4.7).
    pub fn fl27_team_fn(&self) -> Box<dyn Fn(&[u32]) -> u32 + Send> {
        let a = fl27::asg_laden(&fl27::karriere_pesdb(&self.karriere_dir())).map(|x| x.1).unwrap_or_default();
        let clubs: std::collections::HashSet<u32> = self.world.clubs.iter().map(|c| c.id).collect();
        Box::new(move |pids| fl27::team_majority(&a, pids, &clubs))
    }
    /// Takes over a match the reader saw: score, events, minutes, statistics, own Sofascore-style grades. Never twice.
    /// A knock-out match from FL27 that ended level: the person is asked who won after extra time or on penalties.
    /// `t`: today's match, or the sandbox match.
    pub fn fl27_ko_offen(&self, t: Option<(Wo, usize)>, d: &fl27::SpielDoc) -> bool {
        t.is_some_and(|t| self.fl27_elfer(t, &mut d.clone()).is_none()) && matches!(t, Some((Wo::Pokal(ci), i)) if self.world.ko_offen(ci, i, d.hg as u8, d.ag as u8))
    }
    /// Match `t` went to FL27 without extra time: a shoot-out FL27 played leaves the score (fl27::elfer_abziehen).
    pub(crate) fn fl27_elfer(&self, t: (Wo, usize), d: &mut fl27::SpielDoc) -> Option<(u8, u8)> {
        let (Wo::Pokal(ci), i) = t else { return None };
        if self.vl_erlaubt(ci, i) { return None; }
        fl27::elfer_abziehen(d)
    }
    /// `vorgabe`: the person's answer for a level knock-out match (home team won, on penalties); None = CalcioM decides.
    pub fn apply_fl27(&mut self, d: &fl27::SpielDoc, vorgabe: Option<(bool, bool)>) -> Result<String, String> {
        let t = self.today_match().ok_or(crate::inhalt::t("ui.game.heute_ist_kein_eigenes_spiel"))?;
        let f = self.fixture(t);
        let mut d = d.clone();
        let elfer = self.fl27_elfer(t, &mut d);
        let mut res = self.fl27_ergebnis(&d, f)?;
        // FL27 reports no injuries: drawn as in a simulated match, by the minutes played (Discord 18.12.)
        // and by the stamina FL27 showed at the end, compared within the team (verletzungen.rs)
        let faktoren = self.world.fl27_faktoren(&res, &d.extra);
        for ((p, m), f) in res.minutes.clone().into_iter().zip(faktoren) { self.world.verletzung_im_spiel(&mut res, p, m as f32 / 90.0 * f); }
        // the shoot-out FL27 played decides, with its score
        let vorgabe = elfer.map(|p| { res.pens = Some(p); (p.0 > p.1, true) }).or(vorgabe);
        self.world.ko_vorgabe = vorgabe;
        self.apply_own_match(res);
        self.world.ko_vorgabe = None;
        Ok(crate::tf!("ui.game.ergebnis_aus_fl27_uebernommen", d.hg, d.ag))
    }
    /// The match the reader saw as a result of fixture `f` (also a sandbox match): checks the teams, keeps the match file.
    pub fn fl27_ergebnis(&mut self, d: &fl27::SpielDoc, f: Fixture) -> Result<MatchResult, String> {
        if self.fl27_spiele.contains(&d.spiel_id) { return Err(crate::inhalt::t("ui.game.dieses_spiel_wurde_schon_uebernommen").into()); }
        let (hid, aid) = (self.world.clubs[f.h].id, self.world.clubs[f.a].id);
        if (d.home, d.away) != (hid, aid) {
            return Err(crate::tf!("ui.game.die_erkannte_partie_teams_ist", d.home, d.away));
        }
        let idx: std::collections::HashMap<u32, usize> = [f.h, f.a].iter().flat_map(|&c| self.world.clubs[c].squad.iter().map(|&p| (self.world.players[p].id, p))).collect();
        let mut res = MatchResult { h: f.h, a: f.a, hg: d.hg as u8, ag: d.ag as u8, ..Default::default() };
        let sub_min: std::collections::HashMap<u32, u8> = d.ev.iter().filter(|e| matches!(e.art, fl27::EvArt::Wechsel { .. })).map(|e| (e.pid, e.min)).collect();
        let off_min: std::collections::HashMap<u32, u8> = d.ev.iter().filter_map(|e| if let fl27::EvArt::Wechsel { raus: Some(r) } = e.art { Some((r, e.min)) } else { None }).collect();
        for e in &d.ev {
            let Some(&p) = idx.get(&e.pid) else { continue };
            let ev = match &e.art {
                fl27::EvArt::Tor { vorlage, eigentor } => MatchEvent { min: e.min, side: e.seite, kind: if *eigentor { 1 } else { 0 }, pid: p, pid2: vorlage.and_then(|v| idx.get(&v).copied()) },
                fl27::EvArt::Karte { rot } => MatchEvent { min: e.min, side: e.seite, kind: if *rot { 3 } else { 2 }, pid: p, pid2: None },
                fl27::EvArt::Wechsel { raus } => match raus.and_then(|r| idx.get(&r).copied()) { Some(off) => MatchEvent { min: e.min, side: e.seite, kind: 5, pid: off, pid2: Some(p) }, None => continue },
            };
            res.events.push(ev);
        }
        res.events.sort_by_key(|e| e.min);
        for (side, v) in d.st.s.iter().enumerate() {
            let (gf, ga) = if side == 0 { (d.hg, d.ag) } else { (d.ag, d.hg) };
            for x in v.iter().filter(|x| x.im_spiel()) {
                let Some(&p) = idx.get(&x.pid) else { continue };
                let mins = if x.platz < fl27::STARTELF { off_min.get(&x.pid).copied().unwrap_or(90) } else { 90u8.saturating_sub(*sub_min.get(&x.pid).unwrap_or(&60)) };
                res.minutes.push((p, mins));
                if x.platz < fl27::STARTELF {
                    let pos = self.world.players[p].pos.clone();
                    if side == 0 { res.xi_h.push((pos, p)); } else { res.xi_a.push((pos, p)); }
                }
                // FL27's own grade when it could be read, else CalcioM's from the figures
                let note = d.noten.iter().find(|n| n.0 == x.pid).map(|n| (n.1 * 10.0).round() / 10.0).unwrap_or_else(|| fl27_note(x, gf, ga, &self.world.players[p].pos));
                res.ratings.push((p, note));
            }
        }
        let werte = crate::fl27werte::aus(d, &idx);
        // measured statistics (konzepte/spielerstatistiken.md Teil 4): the confirmed kinds of the memory block, xG per shot
        // estimated without looking at the outcome (on target ×1,25, wide ×0,85, penalty 0,76), then scaled to the match xG
        for (side, v) in d.st.s.iter().enumerate() {
            let gegner_tore = if side == 0 { d.ag } else { d.hg } as u32;
            let tw = v.iter().filter(|x| x.im_spiel() && idx.get(&x.pid).map_or(false, |&p| self.world.players[p].pos == "GK")).max_by_key(|x| x.sum(fl27::BALLTOUCH)).map(|x| x.pid);
            let mut seite: Vec<(usize, crate::statistik::Stat, f32)> = vec![];
            for x in v.iter().filter(|x| x.im_spiel()) {
                let Some(&p) = idx.get(&x.pid) else { continue };
                use crate::statistik as st;
                let mut s = vec![0u32; st::N];
                s[st::MIN] = res.minutes.iter().find(|m| m.0 == p).map_or(0, |m| m.1 as u32);
                s[st::SPIELE] = 1;
                s[st::TORE] = x.sum(fl27::GOAL); s[st::VORLAGEN] = x.sum(fl27::ASSIST);
                s[st::SCHUESSE] = x.sum(fl27::SHOOT); s[st::AUFS_TOR] = x.sum(fl27::SHOOT_INFRAME);
                s[st::PAESSE] = x.sum(fl27::PASS); s[st::PAESSE_OK] = x.sum(fl27::PASS_OK); s[st::FLANKEN] = x.sum(fl27::CENTERING);
                s[st::TACKL] = x.sum(fl27::TACKLE_OK); s[st::TACKL_OK] = x.sum(fl27::TACKLE_OK); s[st::ABGEF] = x.sum(fl27::CUTPASS);
                s[st::FOULS] = x.sum(fl27::FOUL).saturating_sub(x.sum(fl27::OFFSIDE)); s[st::GELB] = x.sum(fl27::CARD_Y); s[st::ROT] = x.sum(fl27::CARD_R);
                s[st::PARADEN] = x.sum(fl27::GKSAVE); s[st::EIGENTORE] = x.sum(fl27::OWNGOAL);
                if tw == Some(x.pid) { s[st::GEGENTORE] = gegner_tore; }
                s[st::DRIBB] = x.sum(fl27::DRIBBLE); s[st::DRIBB_OK] = x.sum(fl27::DRIBBLE_OK).min(s[st::DRIBB]); s[st::BALLVERL] = x.sum(fl27::VERLOREN);
                // tenths, only the shares between the players count (fl27_ergaenzen)
                s[st::PROG_PAESSE] = werte.spieler.iter().find(|w| w.p == p).map_or(0, |w| (w.prog * 10.0).round() as u32);
                let elf = x.sum(fl27::SHOOT_PK) as f32;
                let (auf, alle) = (s[st::AUFS_TOR] as f32 - elf, s[st::SCHUESSE] as f32 - elf);
                let xg = 0.10 * (1.25 * auf.max(0.0) + 0.85 * (alle - auf).max(0.0)) + 0.76 * elf;
                seite.push((p, s, xg));
            }
            let summe: f32 = seite.iter().map(|x| x.2).sum();
            let faktor = if summe > 0.0 { d.xg[side] as f32 / summe } else { 1.0 };
            for (p, mut s, xg) in seite { s[crate::statistik::XG] = (xg * faktor * 1000.0) as u32; res.stat.push((p, s)); }
        }
        let sh = d.team(fl27::SHOOT);
        let ot = d.team(fl27::SHOOT_INFRAME);
        res.shots = (sh[0].min(255) as u8, sh[1].min(255) as u8);
        res.on_target = (ot[0].min(255) as u8, ot[1].min(255) as u8);
        res.possession = besitz_anteil(d.team(fl27::BALLTOUCH), d.team(fl27::PASS));
        // the numbers FL27 doesn't count, and the counted ones at a 90-minute level (Fabian often plays 8 minutes)
        let mut r = crate::world::Rng(self.world.rng.next());
        crate::statistik::fl27_ergaenzen(&self.world, &mut res, &mut r);
        res.reason = crate::tf!("ui.game.selbst_gespielt_in_fl27_schuesse", sh[0], sh[1], format!("{:.2}", d.xg[0]), format!("{:.2}", d.xg[1]), d.team(fl27::PASS)[0], d.team(fl27::PASS)[1]);
        let dir = self.karriere_dir().join(crate::id("spiele"));
        // the match file holds the raw values per player and what was worked out from them (the grids once)
        let mut datei = d.json();
        let mut kurz = werte.clone();
        for s in kurz.spieler.iter_mut() { s.raster.clear(); }
        datei["auswertung"] = serde_json::to_value(&kurz).unwrap_or_default();
        let _ = fl27::atomic_write(&dir.join(format!("{}.json", d.spiel_id)), serde_json::to_string_pretty(&datei).unwrap().as_bytes());
        res.fl27 = Some(Box::new(werte));
        self.fl27_spiele.push(d.spiel_id.clone());
        Ok(res)
    }

    /// Once a season (Fabian 26.11.: "your fixture list has been published"): our league fixtures as a message, the
    /// opening match in the news.
    pub fn spielplan_melden(&mut self) {
        if self.spielplan_gemeldet == self.world.season + 1 { return; }
        let l = self.league();
        let own = self.own;
        // a matchday spreads over several days: numbered by rounds, not by days
        let tage = crate::pages::spieltage(&self.world.leagues[l].fixtures);
        let eigene: Vec<(usize, u32, bool, usize)> = self.world.leagues[l].fixtures.iter().filter(|f| f.h == own || f.a == own).map(|f| (tage.iter().position(|t| t.iter().any(|x| (x.day, x.h, x.a) == (f.day, f.h, f.a))).unwrap_or(0) + 1, f.day, f.h == own, if f.h == own { f.a } else { f.h })).collect();
        if eigene.is_empty() { return; }
        self.spielplan_gemeldet = self.world.season + 1;
        let mut eigene = eigene;
        eigene.sort();
        // started in mid-season (live start, challenge, import): the coming weeks instead of matches long played
        if eigene[0].1 <= self.world.day {
            if let Some((titel, text)) = self.spielplan_monat(self.world.day) {
                let co = self.co_name.clone();
                self.msg(0, &co, &titel, &text, Action::None);
                if let Some(m) = self.inbox.first_mut() { m.karte = crate::id("spielplan").into(); m.vereine = vec![own]; }
            }
            return;
        }
        let s = self.world.season;
        let zeilen: Vec<String> = eigene.iter().map(|&(n, d, heim, g)| crate::tf!(if heim { "ui.spielplan.zeile_heim" } else { "ui.spielplan.zeile_auswaerts" }, n, date::short(s, d), self.world.clubs[g].name.clone())).collect();
        let (ln, erster) = (self.world.leagues[l].anzeige(), self.world.clubs[eigene[0].3].name.clone());
        let cn = self.club().name.clone();
        self.msg(0, &ln, &crate::tf!("ui.spielplan.titel", ln.clone()), &format!("{}\n\n{}", crate::tf!("ui.spielplan.text", erster.clone()), zeilen.join(crate::id("\n"))), Action::None);
        self.news(&crate::tf!("ui.spielplan.news", cn, erster), &crate::tf!("ui.spielplan.news_text", ln));
    }
    /// Subject and text of "the next month" after day `nach`; None without a match to come. The inbox draws the matches
    /// themselves (postkarten.rs); the list in the text is for the phone and later seasons.
    fn spielplan_monat(&self, nach: u32) -> Option<(String, String)> {
        let v = crate::pages::kommende_spiele(self, self.own, nach);
        let gegner = |x: &crate::pages::VereinsSpiel| self.world.club(if x.f.h == self.own { x.f.a } else { x.f.h }).name.clone();
        let erster = gegner(v.first()?);
        let zeilen: Vec<String> = v.iter().map(|x| {
            let art = if x.neutral { "ui.spielplan.monat_neutral" } else if x.f.h == self.own { "ui.spielplan.monat_heim" } else { "ui.spielplan.monat_auswaerts" };
            crate::tf!(art, date::long(self.world.season, x.f.day), gegner(x), x.wettbewerb.clone())
        }).collect();
        Some((crate::inhalt::t("ui.spielplan.monat_titel").into(), format!("{}\n\n{}", crate::tf!("ui.spielplan.monat_text", erster), zeilen.join(crate::id("\n")))))
    }
    /// Saves from before 23.12.: a fixture list sent in mid-season listed only matches long played; it becomes the next
    /// month from its day on. Found by its own opening sentence, in any language.
    fn spielplan_monat_nachtragen(&mut self) {
        if self.fired { return; }
        let own = self.own;
        let Some(f) = self.world.leagues[self.league()].fixtures.iter().filter(|f| f.h == own || f.a == own).min_by_key(|f| f.day).copied() else { return };
        let name = self.world.clubs[if f.h == own { f.a } else { f.h }].name.clone();
        let anfang = crate::inhalt::SPRACHEN.map(|s| crate::inhalt::tf_in(s, "ui.spielplan.text", &[name.clone()]));
        let Some(i) = self.inbox.iter().position(|m| m.season == self.world.season && m.day >= f.day && m.karte.is_empty() && anfang.iter().any(|a| m.body.starts_with(a.as_str()))) else { return };
        let Some((titel, text)) = self.spielplan_monat(self.inbox[i].day) else { return };
        let co = self.co_name.clone();
        let m = &mut self.inbox[i];
        (m.from, m.title, m.body, m.karte, m.vereine) = (co, titel, text, crate::id("spielplan").into(), vec![own]);
    }
    /// A big tournament has been drawn: the groups in the news and as a message, our players' nations marked.
    pub fn turnier_auslosung_melden(&mut self, name: &str, jahr: i32, gruppen: &[Vec<u16>]) {
        let own = self.own as i32;
        let name = crate::natturnier::wb_name(crate::natturnier::kz_von(name), name);
        let meine: Vec<(String, u16)> = self.world.players.iter().filter(|p| p.team == own && p.nat > 0).map(|p| (p.name.clone(), p.nat)).collect();
        let mut zeilen = vec![];
        let mut eigene = vec![];
        for (i, g) in gruppen.iter().enumerate() {
            let buchstabe = ((b'A' + i as u8) as char).to_string();
            zeilen.push(crate::tf!("ui.nt.losung.gruppe", buchstabe.clone(), g.iter().map(|&n| crate::nationen::name_anzeige(&self.world, n)).collect::<Vec<_>>().join(", ")));
            for (pn, nat) in meine.iter().filter(|m| g.contains(&m.1)) { eigene.push(crate::tf!("ui.nt.losung.unser", pn.clone(), crate::nationen::name_anzeige(&self.world, *nat), buchstabe.clone())); }
        }
        let mut text = zeilen.join(crate::id("\n"));
        if !eigene.is_empty() { text = format!("{}\n\n{}", eigene.join(crate::id("\n")), text); }
        self.news(&crate::tf!("ui.nt.losung.titel", name.to_string(), jahr), &crate::tf!("ui.nt.losung.news_text", name.to_string(), gruppen.len()));
        self.msg(0, &name, &crate::tf!("ui.nt.losung.titel", name.to_string(), jahr), &text, Action::None);
    }
    /// A new knock-out round of a cup we are still in: shown once as a draw ceremony (Fabian 23.11.).
    pub fn auslosungen_pruefen(&mut self) {
        let season = self.world.season;
        for ci in 0..self.world.cups.len() {
            let cup = &self.world.cups[ci];
            let st = cup.stage;
            // the European league phase (stages 0–9) is drawn at once: shown once as "our opponents by pot" (Fabian 26.11.)
            let liga = (1..=3).contains(&cup.kind) && st < 10;
            let quali = (1..=3).contains(&cup.kind) && (crate::cups::Q_STUFE..20).contains(&st);
            if (st < 20 && !liga && !quali) || cup.winner.is_some() || !cup.fx.iter().any(|f| (if liga { f.stage < 10 } else { f.stage == st }) && (f.f.h == self.own || f.f.a == self.own)) { continue; }
            // already being played (a live start or a challenge in mid-season): no new draw (Fabian 23.12.)
            if cup.fx.iter().any(|f| (if liga { f.stage < 10 } else { f.stage == st }) && f.f.hg >= 0) { continue; }
            let st = if liga { 0 } else { st };
            let key = (cup.name.clone(), season, st);
            if self.auslosung_gesehen.contains(&key) { continue; }
            self.auslosung_gesehen.push(key);
            self.auslosungen.push((ci, st));
        }
    }
    /// Is today an autosave day for the chosen rhythm?
    pub fn autosave_heute(&self) -> bool {
        match self.autosave { 1 => true, 2 => crate::date::ymd(self.world.season, self.world.day).2 == 1, _ => crate::date::weekday(self.world.day) == 0 }
    }
    /// Renames the save (Einstellungen › Spielstand): the save file, its card, the career folder and the backups move
    /// along. The save under the old name goes only once the new one is written, so a full disk never costs the career.
    pub fn umbenennen(&mut self, neu: &str) -> Result<(), String> {
        let neu: String = neu.chars().filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_').take(40).collect();
        if neu.is_empty() || neu == self.save_name { return Err(crate::inhalt::t("ui.spielstand.name_ungueltig").into()); }
        // backups or a career in the bin under that name count too: they would end up as this career's own
        if !name_frei(&neu) { return Err(crate::inhalt::t("ui.spielstand.name_vergeben").into()); }
        self.save()?;
        let d = save_dir();
        let alt = std::mem::replace(&mut self.save_name, neu.clone());
        let neu_da = self.save().and_then(|_| if d.join(&alt).is_dir() { std::fs::rename(d.join(&alt), d.join(&neu)).map_err(|e| e.to_string()) } else { Ok(()) });
        if let Err(e) = neu_da {
            for x in [crate::id("tmp"), crate::id("info"), crate::id("json")] { let _ = std::fs::remove_file(d.join(format!("{neu}.{x}"))); }
            self.save_name = alt;
            return Err(e);
        }
        // Undo after a rename stays with the new name, it would bring the old save back otherwise
        if let Some(u) = self.undo.as_mut() { u.save_name = neu.clone(); }
        sicherungen_umbenennen(&alt, &neu);
        for x in [crate::id("info"), crate::id("json")] { let _ = std::fs::remove_file(d.join(format!("{alt}.{x}"))); }
        crate::fl27::log(&format!("Spielstand umbenannt: {alt} -> {neu}"));
        Ok(())
    }
    /// A second copy of the save under a free name; the career folder (original backup, database) is copied in the
    /// background. The copy gets its own CPK on its first FL27 start, so the two careers never share one.
    pub fn kopie(&self) -> Result<(String, std::sync::mpsc::Receiver<Result<usize, String>>), String> {
        self.save()?;
        let d = save_dir();
        let name = (2..100).map(|n| format!("{}_{n}", self.save_name)).find(|n| !d.join(format!("{n}.json")).exists() && !d.join(n).exists()).ok_or(crate::inhalt::t("ui.mlimport.kein_name"))?; // roh
        let mut k = self.clone();
        k.undo = None;
        k.save_name = name.clone();
        k.fl27_cpk.clear();
        k.save()?;
        let (von, nach) = (d.join(&self.save_name), d.join(&name));
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || { let _ = tx.send(if von.is_dir() { crate::fl27::ordner_kopieren(&von, &nach) } else { Ok(0) }); });
        Ok((name, rx))
    }
/// The small card of the career list (Fabian 21.12.): club, date and coach; with a club also its crest, place and
    /// league, the next match (opponent, competition, day), the last five league results and the mode (live, or a
    /// challenge with its goal). Read for the list instead of the save, which is far too big.
    pub fn info_karte(&self) -> serde_json::Value {
        let mut v = serde_json::json!({"verein": if self.fired { crate::inhalt::t("tp.ohne_titel") } else { self.club().name.as_str() }, "datum": crate::date::long(self.world.season, self.world.day), "trainer": self.coach});
        if self.fired { return v; }
        let (cl, l) = (self.club(), self.league());
        let tab = self.world.table(l);
        let zeile = tab.iter().position(|r| r.club == self.own);
        v[crate::id("id")] = cl.id.into();
        v[crate::id("c1")] = cl.c1.into();
        v[crate::id("kurz")] = cl.short.clone().into();
        v[crate::id("liga")] = self.world.leagues[l].name.clone().into();
        if let Some(i) = zeile {
            v[crate::id("platz")] = (i + 1).into();
            v[crate::id("form")] = tab[i].form.iter().rev().take(5).rev().collect::<String>().into();
        }
        let naechst = self.own_fixtures().into_iter().filter(|x| x.1.hg < 0 && x.1.day >= self.world.day).min_by_key(|x| x.1.day);
        if let Some((wo, f)) = naechst {
            let g = &self.world.clubs[if f.h == self.own { f.a } else { f.h }];
            let wb = match wo { Wo::Liga(l) => self.world.leagues[l].name.clone(), Wo::Pokal(ci) => self.world.cups[ci].name.clone() };
            v[crate::id("naechster")] = serde_json::json!({"id": g.id, "name": g.name, "c1": g.c1, "kurz": g.short, "wettbewerb": wb, "heim": f.h == self.own, "datum": crate::date::short(self.world.season, f.day), "tage": f.day - self.world.day}); // roh
        }
        if let Some(sz) = &self.szenario { v[crate::id("modus")] = crate::id("challenge").into(); v[crate::id("ziel")] = self.szenario_ziel_text(sz).into(); }
        else if !self.echt.is_empty() { v[crate::id("modus")] = crate::id("live").into(); }
        v
    }
    pub fn save_path(&self) -> std::path::PathBuf { save_dir().join(format!("{}.json", self.save_name)) }
    pub fn save(&self) -> Result<(), String> {
        // never two writes of a save at once (a background save may still run)
        let _w = SCHREIBEN.lock().unwrap_or_else(|e| e.into_inner());
        let dir = save_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let tmp = dir.join(format!("{}.tmp", self.save_name));
        std::fs::write(&tmp, serde_json::to_vec(self).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, self.save_path()).map_err(|e| e.to_string())?;
        // a small card for the list of careers: club, date, coach (the save itself is too big to read for a list)
        let _ = std::fs::write(dir.join(format!("{}.info", self.save_name)), self.info_karte().to_string());
        Ok(())
    }
    /// Saves; a failure is shown by the main window (SPEICHERFEHLER) like that of a background save. True when it worked.
    pub fn save_gemeldet(&self) -> bool {
        let Err(e) = self.save() else { return true };
        *SPEICHERFEHLER.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
        false
    }
    /// The save written in the background (Fabian 26.11.: on Windows the window froze for seconds and was marked "not
    /// responding"): the career is turned into text here, the slow part (backup copy, writing ~70 MB) runs in a thread.
    /// SPEICHERT counts running saves for the "Saving …" badge.
    /// The career is copied here (~50 ms on a GigaPack world) and turned into text in the thread as well: serializing
    /// ~360 MB took ~0.7 s in the interface.
    pub fn save_hintergrund(&self, mit_sicherung: bool) {
        let t0 = std::time::Instant::now();
        let mut kopie = self.clone();
        kopie.undo = None;
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if ms > 300.0 { crate::fl27::log(&format!("Speichern: Kopie der Karriere {ms:.0} ms")); } // roh
        let (name, pfad) = (self.save_name.clone(), self.save_path());
        let info = self.info_karte().to_string();
        SPEICHERT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::thread::spawn(move || {
            let _w = SCHREIBEN.lock().unwrap_or_else(|e| e.into_inner());
            let daten = match serde_json::to_vec(&kopie) { Ok(d) => d, Err(e) => { *SPEICHERFEHLER.lock().unwrap_or_else(|e| e.into_inner()) = Some(e.to_string()); SPEICHERT.fetch_sub(1, std::sync::atomic::Ordering::Relaxed); return; } };
            drop(kopie);
            let dir = save_dir();
            let _ = std::fs::create_dir_all(&dir);
            if mit_sicherung { let _ = sicherung_anlegen(&pfad); }
            let tmp = dir.join(format!("{name}.tmp"));
            match std::fs::write(&tmp, &daten).and_then(|_| std::fs::rename(&tmp, &pfad)) {
                Ok(()) => { let _ = std::fs::write(dir.join(format!("{name}.info")), info); }
                Err(e) => { let _ = std::fs::remove_file(&tmp); *SPEICHERFEHLER.lock().unwrap_or_else(|e| e.into_inner()) = Some(format!("{}: {e}", pfad.display())); }
            }
            SPEICHERT.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        });
    }
    /// Weekly save with a backup: the save before is kept as the newest of `sicherungen` copies in karrieren/sicherungen/.
    pub fn save_mit_sicherung(&self) -> Result<(), String> {
        { let _w = SCHREIBEN.lock().unwrap_or_else(|e| e.into_inner()); sicherung_anlegen(&self.save_path())?; }
        self.save()
    }
}

/// Saves running in the background (Career::save_hintergrund), for the "Saving …" badge.
pub static SPEICHERT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// The last failed save nobody waited for, shown once by the main window (QA-3: it used to vanish silently).
pub static SPEICHERFEHLER: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
pub(crate) static SCHREIBEN: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// Tests that point HOME at a temporary folder run one after the other.
#[cfg(test)]
pub use crate::fl27::HOME_LOCK;

pub fn save_dir() -> std::path::PathBuf {
    // the start test sets this to a throw-away folder (main.rs), so it never writes into the person's careers
    crate::fl27::karrieren_ordner()
}
pub fn list_saves() -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(save_dir()).map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().map(|x| x == "json").unwrap_or(false)).collect()).unwrap_or_default();
    v.sort_by_key(|p| std::cmp::Reverse(std::fs::metadata(p).and_then(|m| m.modified()).ok()));
    v
}
/// The list card of a save (club, date, coach) or None for saves from before the card.
pub fn save_info(p: &std::path::Path) -> Option<serde_json::Value> { std::fs::read_to_string(p.with_extension("info")).ok().and_then(|t| serde_json::from_str(&t).ok()) }
/// Moves the numbered backups of a save up by one and keeps the save as it lies on disk as number 1. The caller holds SCHREIBEN.
pub(crate) fn sicherung_anlegen(pfad: &std::path::Path) -> Result<(), String> {
    let n = crate::regeln::f("spielgefuehl", "karrieren.sicherungen") as usize;
    if !pfad.exists() || n == 0 { return Ok(()); }
    let ordner = save_dir().join(crate::id("sicherungen"));
    std::fs::create_dir_all(&ordner).map_err(|e| e.to_string())?;
    let name = pfad.file_stem().unwrap_or_default().to_string_lossy();
    let platz = |i: usize| ordner.join(format!("{name}-{i}.json"));
    for i in (1..n).rev() { let _ = std::fs::rename(platz(i), platz(i + 1)); }
    std::fs::copy(pfad, platz(1)).map_err(|e| e.to_string())?;
    // the time this state was saved; fs::copy keeps it on Windows only
    if let Ok(t) = std::fs::metadata(pfad).and_then(|m| m.modified()) { let _ = std::fs::File::options().write(true).open(platz(1)).and_then(|f| f.set_modified(t)); }
    Ok(())
}
/// When a file was last written, in the computer's own time zone: "2026-12-21 20:14:05"; None when the system cannot tell.
pub fn dateizeit(p: &std::path::Path) -> Option<String> {
    zeittext(std::fs::metadata(p).and_then(|m| m.modified()).ok()?)
}
/// A time in the computer's own time zone, as `dateizeit` writes it.
pub fn zeittext(t: std::time::SystemTime) -> Option<String> {
    let t = t.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as libc::time_t;
    // SAFETY: tm is plain data, both pointers are valid for the call
    let mut o: libc::tm = unsafe { std::mem::zeroed() };
    #[cfg(windows)]
    let ok = unsafe { libc::localtime_s(&mut o, &t) } == 0;
    #[cfg(not(windows))]
    let ok = !unsafe { libc::localtime_r(&t, &mut o) }.is_null();
    ok.then(|| format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", o.tm_year + 1900, o.tm_mon + 1, o.tm_mday, o.tm_hour, o.tm_min, o.tm_sec))
}
/// The backups of a save, newest first.
pub fn sicherungen(p: &std::path::Path) -> Vec<std::path::PathBuf> {
    let name = p.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
    let ordner = save_dir().join(crate::id("sicherungen"));
    (1..=9).map(|i| ordner.join(format!("{name}-{i}.json"))).filter(|x| x.exists()).collect()
}
/// Moves the backups of a renamed save along: the numbered ones (<name>-1.json) and the copies kept before a correction
/// (<name>.<ending>). One that cannot be moved stays under its old name and is logged.
fn sicherungen_umbenennen(alt: &str, neu: &str) {
    let gehoert = |rest: &str| rest.starts_with('.') || rest.strip_prefix('-').and_then(|r| r.strip_suffix(".json")).is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit());
    for e in std::fs::read_dir(save_dir().join(crate::id("sicherungen"))).into_iter().flatten().flatten() {
        let datei = e.file_name().to_string_lossy().to_string();
        let Some(rest) = datei.strip_prefix(alt).filter(|r| gehoert(r)) else { continue };
        if let Err(f) = std::fs::rename(e.path(), e.path().with_file_name(format!("{neu}{rest}"))) { crate::fl27::log(&format!("Sicherung {datei} nicht umbenannt: {f}")); }
    }
}
/// Whether no career ever used this save name: no save, folder or backup, and none in the bin (a career put back by
/// hand must find its place free, and a new one must not take over the backups of an old one).
pub fn name_frei(n: &str) -> bool {
    let d = save_dir();
    let save = d.join(format!("{n}.json"));
    let im_korb = || std::fs::read_dir(d.join(crate::id("papierkorb"))).is_ok_and(|k| k.flatten().any(|e| e.file_name().to_string_lossy().rsplit_once('-').is_some_and(|(a, _)| a == n)));
    !save.exists() && !d.join(n).exists() && sicherungen(&save).is_empty() && !im_korb()
}
/// The name itself while it is free, else the next number of the same scheme (…01, …02, …; Fabian 23.12.: a second
/// career with the same club replaced the first one).
pub fn freier_name(name: &str) -> Option<String> {
    if name_frei(name) { return Some(name.into()); }
    let stamm = if name.len() > 2 && name.bytes().rev().take(2).all(|b| b.is_ascii_digit()) { &name[..name.len() - 2] } else { name };
    (1..1000).map(|n| format!("{stamm}{n:02}")).find(|n| name_frei(n))
}
/// The save name of a new career: CalcioM, the club or coach, the next free number.
pub fn karriere_name(wer: &str) -> String { let n = format!("CalcioM{wer}01"); freier_name(&n).unwrap_or(n) }
/// The CPK names of all careers, those in the bin too (their quelle.json): the folder in livecpk only comes with the
/// first match in FL27, so a free folder name alone gave two careers the same one.
fn cpk_vergeben() -> Vec<String> {
    let ordner = |d: std::path::PathBuf| std::fs::read_dir(d).map(|r| r.flatten().map(|e| e.path()).collect::<Vec<_>>()).unwrap_or_default();
    ordner(save_dir()).into_iter().chain(ordner(save_dir().join(crate::id("papierkorb"))).into_iter().flat_map(ordner))
        .filter_map(|d| serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(d.join("quelle.json")).ok()?).ok()?["cpk"].as_str().map(String::from)).collect()
}
/// What tells two careers of one club apart in the list: the number of a name CalcioM gave ("#02"), else the name.
pub fn kurzname(n: &str) -> String {
    let nr = &n[n.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_').len()..];
    if crate::fl27::eigener_cpk(n) && !nr.is_empty() { format!("#{nr}") } else { n.to_string() }
}
/// Deleting a career moves it into karrieren/papierkorb/ (save, card and career folder), so a slip can be undone by hand.
pub fn karriere_wegwerfen(p: &std::path::Path) -> Result<(), String> {
    let dir = save_dir();
    let korb = dir.join(crate::id("papierkorb"));
    std::fs::create_dir_all(&korb).map_err(|e| e.to_string())?;
    let name = p.file_stem().map(|x| x.to_string_lossy().to_string()).ok_or_else(|| crate::inhalt::t("ui.karrieren.unbekannt").to_string())?;
    let stempel = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let ziel = korb.join(format!("{name}-{stempel}"));
    std::fs::create_dir_all(&ziel).map_err(|e| e.to_string())?;
    std::fs::rename(p, ziel.join(format!("{name}.json"))).map_err(|e| e.to_string())?;
    let _ = std::fs::rename(p.with_extension("info"), ziel.join(format!("{name}.info")));
    let ordner = dir.join(&name);
    if ordner.is_dir() { let _ = std::fs::rename(&ordner, ziel.join(&name)); }
    Ok(())
}
/// Keeps the save as it lies on disk as sicherungen/<name>.<ende> before a correction; a copy already there stays.
/// Unlike the numbered backups it does not rotate away. Written under another name first, so a full disk leaves no half copy.
pub(crate) fn einmal_sichern(pfad: &std::path::Path, ende: &str) -> Result<std::path::PathBuf, String> {
    let dir = pfad.parent().unwrap_or(std::path::Path::new("."));
    let ordner = if dir.ends_with(crate::id("sicherungen")) { dir.to_path_buf() } else { dir.join(crate::id("sicherungen")) };
    let ziel = ordner.join(pfad.with_extension(ende).file_name().unwrap_or_default());
    if ziel.exists() { return Ok(ziel); }
    let tmp = ziel.with_extension("tmp"); // roh
    std::fs::create_dir_all(&ordner).and_then(|_| std::fs::copy(pfad, &tmp)).and_then(|_| std::fs::rename(&tmp, &ziel)).map_err(|e| { let _ = std::fs::remove_file(&tmp); e.to_string() })?;
    Ok(ziel)
}
fn kriterien_start() -> u8 { 1 }
pub fn load(path: &std::path::Path) -> Result<Career, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut c: Career = serde_json::from_slice(&b).map_err(|e| e.to_string())?;
    // saves from before the season began on 1 July (28.12.): only with a copy of the save, and before anything reads a day
    let mut juli = None;
    if c.kalender < crate::saisonjuli::STAND {
        let s = einmal_sichern(path, "vor-saison-juli.json")?; // roh
        juli = crate::saisonjuli::umrechnen(&mut c);
        crate::fl27::log(&format!("Saison ab 1. Juli umgerechnet, Spielstand davor: {}", s.display())); // roh
    }
    // saves from before the league pyramid of the pesdb (tier, cup, league above, places up and down): read it once
    if !c.fl27_welt.is_empty() && c.world.leagues.iter().any(|l| l.stufe == 0) {
        if let Ok(d) = crate::pesdb::read_world(&c.welt().join("common/etc/pesdb")) {
            for l in c.world.leagues.iter_mut() {
                let Some(m) = d.leagues.iter().find(|m| m.key == l.key) else { continue };
                if l.land.is_empty() { l.land = m.land.clone(); }
                (l.stufe, l.ueber, l.auf, l.ab, l.pokal, l.land_nr) = (m.stufe, m.ueber.clone(), m.auf, m.ab, m.pokal.clone(), m.land_nr);
            }
        }
    }
    // saves from before the supercups of the world's data (23.12.): from next season on
    if !c.fl27_welt.is_empty() && c.world.leagues.iter().all(|l| l.supercup.is_none()) {
        let s = crate::pesdb::supercups(&c.welt().join("common/etc/pesdb"));
        for l in c.world.leagues.iter_mut() { l.supercup = s.get(&l.key).cloned(); }
    }
    c.world.ueber_ergaenzen(); // saves from before the country field
    crate::world::WERT_AERA.store(if c.marktwert_aera == 0 { 100 } else { c.marktwert_aera }, std::sync::atomic::Ordering::Relaxed);
    // saves from before the market values of 25.12., once and only with a copy of the save (else the next loading tries again)
    if c.world.werte < crate::world::WERT_STAND {
        match einmal_sichern(path, "vor-marktwerten.json") { // roh
            Ok(_) => { let own = c.own; c.world.werte_umstellen(own); }
            Err(e) => crate::fl27::log(&format!("Marktwerte nicht umgestellt, keine Sicherung: {e}")), // roh
        }
    }
    c.world.sperren_nachtragen(); // saves from before bans per competition
    // saves from before the player types (26.12.)
    let typen = crate::wertung::typen_liste().len();
    if !c.world.cm_typen { c.world.players.iter_mut().for_each(crate::wertung::umstellen); c.world.cm_typen = true; }
    else if c.world.cm_typ_zahl < typen { let vorher = c.world.cm_typ_zahl.max(29); c.world.players.iter_mut().for_each(|p| crate::wertung::neue_typen(p, vorher)); } // 29: the list of 2.3.0
    c.world.cm_typ_zahl = typen;
    for (id, typ) in std::mem::take(&mut c.std.spielertyp) { if let Some(p) = c.pid(id) { c.world.players[p].profil.typ = typ; } } // the choice was kept apart for a while (28.12.)
    if !c.world.anstoss_neu { c.world.anstoss_nachtragen(); } // saves from before the spread kick-offs (02.12.)
    if !c.world.farm_an { c.world.farm_einrichten(); } // saves from before second teams and farm teams
    if !c.world.trainer_an { let own = c.own; c.world.trainer_ausstatten(Some(own)); } // saves from before the coach bank
    c.world.trainernamen_vergeben(); // saves with the 20 fixed coach names (mysteini 02.12.): each club its own name
    // saves from before the nationality: read it once from the world's Player.bin (only reading)
    if !c.fl27_welt.is_empty() && c.world.players.iter().all(|p| p.nat == 0) {
        if let Ok(pb) = crate::pesdb::PlayerBin::load(&c.welt().join("common/etc/pesdb/Player.bin")) {
            for p in c.world.players.iter_mut() { p.nat = pb.index.get(&p.id).map(|&i| pb.nat(i)).unwrap_or(0); }
        }
    }
    // saves from before the generated bodies: read once which players the world's Player.bin knows (only reading)
    if !c.world.koerper_neu && !c.fl27_welt.is_empty() {
        if let Ok(pb) = crate::pesdb::PlayerBin::load(&c.welt().join("common/etc/pesdb/Player.bin")) {
            let n = c.world.koerper_nachtragen(|id| pb.index.contains_key(&id));
            crate::fl27::log(&format!("Körper neu: {n} erzeugte Spieler")); // roh
        }
    }
    c.world.laender_benennen(); // saves from before the country names ("Land der …")
    crate::handy::ansicht::nummern(&mut c); // saves from before message numbers: the inbox finds its messages by them
    let n = c.world.torwartwerte_nachtragen(); // saves from before 23.12., once
    if n > 0 {
        let s = einmal_sichern(path, "vor-torwartwerte.json").map_or_else(|e| format!("keine Sicherung: {e}"), |p| p.display().to_string()); // roh
        crate::fl27::log(&format!("Torwartwerte bei Feldspielern: {n} Stärken berichtigt, Spielstand davor: {s}")); // roh
    }
    c.world.pokale_benennen(); // saves from before the real cup names, or saved in another language
    c.world.halbfinale_mit_verlaengerung(); // saves from before 28.12.: League Cup semi-finals straight to penalties
    c.world.ligen_nachtragen(); // saves from before per-league figures
    let start = if c.live_stand > 0 && c.history.is_empty() { c.live_stand + 1 } else { 0 };
    c.world.bericht_tore_nachtragen(start); // saves from before 26.12.: results-only leagues without scorers
    // goals from the Master League file, once: a new import already filed them, an older one still has its
    // league on results only. A career that never came from that import is not touched.
    let l = c.league();
    let alt_import = !c.fired && l < c.world.leagues.len() && c.world.leagues[l].detail != 0;
    if !c.fired && (c.ml_tore_ausstehend || alt_import) {
        if let Some(st) = crate::mlimport::spielstand_des_vereins(c.world.clubs[c.own].id) {
            let ids = c.world.players.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
            crate::mlimport::tore_zuordnen(&mut c, &st, &ids);
        }
        c.ml_tore_ausstehend = false;
        if l < c.world.leagues.len() { c.world.leagues[l].detail = 0; }
    }
    // saves from before the youth spread (Fabian 24.11.): nearly equal academy ratings drawn once more, the save kept
    if c.jugend_neu_wuerfeln() { let _ = std::fs::copy(path, path.with_extension(crate::id("vor-jugend.json"))); }
    c.angebotsfristen_nachziehen();
    c.presse_nachtragen(); // an open show or conference from before 23.12.
    c.ligaregeln_laden();
    let own = c.own;
    c.world.eigenes_land_spielen(own); // saves from before 23.12.: watched leagues of the own country had no matches
    for l in c.world.spielplan_ungerade_nachtragen() { crate::fl27::log(&format!("Spielplan neu (ungerade Liga): {}", c.world.leagues[l].name)); }
    for l in c.world.schluss_nachtragen() { crate::fl27::log(&format!("Letzter Spieltag gemeinsam: {}", c.world.leagues[l].name)); } // roh
    let n = c.world.ruhetage_schaffen(c.world.day + 2, None); // saves from before 26.12.: matches of a club on days in a row
    if n > 0 { crate::fl27::log(&format!("Ruhetage: {n} Spiele verlegt")); } // roh
    c.ki_klauseln_saeen();
    c.echte_namen_einsetzen(); // saves from before the real club staff (24.11.)
    c.world.vereinsprofile_setzen(); // saves from before the club profiles (29.12.)
    c.world.sportdirektoren_setzen(); // saves from before the sporting directors (29.12.), or from before their pack was there
    c.praesidium_an(); // saves from before the board (made at a season start otherwise)
    c.world.kader_zum_start(); // saves from before the first international break: the national squads stand
    c.world.kader_nachtragen(); // saves from before 25.12.: national squads without the best players
    c.world.fifa_nachtragen(crate::regeln::wert_oder("nationalwettbewerbe", crate::id("fifa_punkte"))); // saves from before the pack's FIFA points
    if c.krise.umfeld.verein == 0 && !c.fired { c.umfeld_saisonstart(); } // saves from before the board's goals and the fans' expectation
    crate::statistik::nachtragen(&mut c.world); // imported saves: detailed numbers of the old matches from the totals
    c.jugend_tor_nachtragen(); // saves from before 25.12.: youth teams without goalkeepers
    c.world.jugendtore_trennen(); // saves from before the separate youth numbers (Discord 17.12.)
    // live starts from before 23.12.: the coach counted as in office since the season's first day
    if c.mgr_since == 0 && c.live_stand > 0 && c.history.is_empty() { c.mgr_since = (c.live_stand + 1).min(date::SEASON_DAYS - 1); }
    c.antritt_nachtragen(); // takeovers in mid-season from before 31.12.: the place he found
    crate::livestart::doppelte_ausfaelle_bereinigen(&mut c); // live starts from before 23.12.: injured players entered twice
    c.verh_uebernehmen(); // saves from before several contract talks at once (29.12.)
    c.bewerbung_uebernehmen(); // saves from before the application with a plan (23.12.)
    c.boni_nachtragen(); // saves from before the daily count of transfer add-ons (23.12.)
    c.falsche_meilensteine_zuruecknehmen(); // saves from before 23.12.: matches and goals at the old club counted as ours
    c.meilensteinpraemien_nachtragen(); // saves from before the paid marks of the milestone bonus were kept (23.12.)
    c.spielaufgaben_verfallen(); // saves with tasks of a match that is long played (22.12.)
    c.spielplan_monat_nachtragen();
    // imports from before 28.12.: league matches the save had left unplayed before its day; the league never came to its end
    let heute = c.world.day;
    let n: usize = (0..c.world.leagues.len()).map(|l| c.world.vergangene_nachsetzen(l, heute, heute + 2)).sum();
    if n > 0 { crate::fl27::log(&format!("Liegengebliebene Ligaspiele neu angesetzt: {n}")); } // roh
    // careers from before 23.12.: FL27's placeholder legends and coaches off the market
    let n = c.platzhalter_ausblenden();
    if n > 0 { crate::fl27::log(&format!("Platzhalter vom Markt: {n}")); } // roh
    c.erlaubnis_setzen();
    // the characters as whole types, once and only with a copy of the save (else the next loading tries again)
    if c.charaktere_veraltet() {
        match einmal_sichern(path, "vor-charakteren.json") { // roh
            Ok(_) => c.charaktere_abgleichen(),
            Err(e) => crate::fl27::log(&format!("Charaktere nicht umgestellt, keine Sicherung: {e}")), // roh
        }
    }
    c.werte_schalter_nachtragen(); // saves from before CalcioM's ratings were the standard (26.12.)
    c.geldbrief_reparieren(); // saves from before 26.12.: the letter about the new club money without its amount
    if let Some(tag) = juli { crate::saisonjuli::juli_nachholen(&mut c, tag); }
    Ok(c)
}

/// Own grade from the FL27 statistics (Sofascore style): the match.py base (6.3, ±0.25 for the result, +0.9 per goal,
/// −1.2 own goal, −1.4 red, +0.5 clean sheet at the back) plus estimated statistic parts: assist +0.5, on target +0.1
/// (max 0.3), pass accuracy over 10 passes, won tackles +0.15 and intercepted passes +0.1 (max 0.45 / 0.3), saves +0.25 (max 1.0), fouls −0.1.
pub fn fl27_note(x: &fl27::Spieler, gf: u32, ga: u32, pos: &str) -> f32 {
    let mut b = 6.55 + if gf > ga { 0.25 } else if gf < ga { -0.25 } else { 0.0 };
    b += 0.7 * x.sum(fl27::GOAL) as f32 + 0.5 * x.sum(fl27::ASSIST) as f32 - 1.2 * x.sum(fl27::OWNGOAL) as f32 - 1.4 * x.sum(fl27::CARD_R) as f32;
    if matches!(pos, "GK" | "CB" | "LB" | "RB") && ga == 0 { b += 0.5; }
    b += (0.1 * x.sum(fl27::SHOOT_INFRAME) as f32).min(0.3);
    let (p, ok) = (x.sum(fl27::PASS) as f32, x.sum(fl27::PASS_OK) as f32);
    if p >= 10.0 { b += (ok / p - 0.75) * 1.7; }
    b += (0.15 * x.sum(fl27::TACKLE_OK) as f32 + 0.1 * x.sum(fl27::CUTPASS) as f32).min(0.8) + (0.2 * x.sum(fl27::GKSAVE) as f32).min(0.7);
    b -= 0.1 * x.sum(fl27::FOUL) as f32;
    (b.clamp(3.0, 10.0) * 10.0).round() / 10.0
}

/// The real steps of "Match starten" (§5) on a career.
pub struct Fl27Start<'a> { pub c: &'a mut Career, pub assets: std::path::PathBuf, pub log: Vec<String> }
impl fl27::Ablauf for Fl27Start<'_> {
    fn hindernis(&self) -> Option<String> {
        let (h, a) = self.c.match_clubs()?;
        [h, a].into_iter().find(|&k| self.c.world.clubs.get(k).is_some_and(|c| c.fremd)).map(|k| crate::tf!("ui.nachtragen.nicht_in_fl27", self.c.world.clubs[k].name))
    }
    fn erlaubt(&self) -> bool { self.c.fl27_erlaubt }
    fn bestaetigt(&self) -> bool { self.c.fl27_bestaetigt }
    fn speichern(&mut self) -> Result<(), String> { self.c.save().map(|_| self.log.push(crate::inhalt::t("fl.s.gesichert").into())) }
    fn spiel_laeuft(&self) -> bool { fl27::fl27_pid().is_some() }
    fn sicherung(&mut self) -> Result<(), String> {
        fl27::original_sichern(&self.c.karriere_dir(), &fl27::sider(), &self.c.welt())?;
        self.log.push(crate::inhalt::t("fl.s.original").into());
        Ok(())
    }
    fn vorbereiten(&mut self) -> Result<(), String> {
        // a file the world never had comes from the game's CPKs, also in careers from before 30.11.
        let neu = fl27::pesdb_ergaenzen(&self.c.karriere_dir(), &fl27::spielordner())?;
        if !neu.is_empty() { self.log.push(crate::tf!("fl.s.cpk", neu.join(", "))); } // roh
        // written live: only what is still open (usually nothing), the data are current already
        if self.c.db_live { self.c.db_unruhe = None; self.c.db_schreiben()?; self.log.push(crate::inhalt::t("fl.s.aktuell").into()); return Ok(()); }
        let t = self.c.fl27_vorbereiten()?; self.log.push(t); Ok(())
    }
    fn laden(&mut self) -> Result<(), String> {
        let cpk = self.c.fl27_cpk();
        crate::kifoto::ins_spiel(&self.c.karriere_dir(), &cpk);
        if self.c.db_live && fl27::sider().join("livecpk").join(&cpk).join("common/etc/pesdb/PlayerAssignment.bin").exists() {
            let neu = fl27::karriere_abgleichen(&self.c.karriere_dir(), &fl27::sider(), &cpk)?;
            if !neu.is_empty() { self.log.push(crate::tf!("fl.s.abgeglichen", neu.join(", "))); } // roh
            return Ok(());
        }
        fl27::karriere_laden(&self.c.karriere_dir(), &fl27::sider(), &self.c.welt(), &cpk)?;
        self.log.push(crate::inhalt::t("fl.s.geladen").into());
        Ok(())
    }
    fn konfiguration(&mut self) -> Result<(), String> {
        let s = fl27::sider();
        if self.c.direktstart { self.direktstart_bauen()?; } else { fl27::direktstart_einrichten(&s)?; fl27::fl26match_wiederherstellen(&s)?; }
        // LivePatch module: later database changes reach the running game with F7 (no restart)
        if crate::livepatch::modul_einrichten(&s, &self.assets)? {
            if fl27::sider_ini_anwenden(&self.c.karriere_dir(), &s, |t| Ok(crate::livepatch::ini_mit_modul(t)))? { self.log.push(crate::inhalt::t("fl.s.livepatch_ini").into()); }
        }
        let k = self.c.karriere_dir();
        let (cpk, mut andere) = (self.c.fl27_cpk(), self.c.fl27_andere());
        let wn = fl27::welt_name(&self.c.welt());
        // other worlds with a database of their own (e.g. _FL26Megapack) would put their database over the career's:
        // their lines are switched off too (Fabian 22.11.: Chelsea career on MyWorld, Megapack active above it)
        if let Ok(d) = std::fs::read_dir(s.join(crate::id("livecpk"))) {
            for e in d.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                // only a whole database (Player.bin): add-ons with a few pesdb files (boots, derbies, a cup, stadiums) stay
                // on (t2-ecom 26.11.: all stadiums wrong after CalcioM switched such packs off)
                if n != cpk && n != wn && n != fl27::DIRECT_ROOT && e.path().join("common/etc/pesdb/Player.bin").is_file() && !andere.contains(&n) { andere.push(n); } // roh
            }
        }
        let vorher = std::fs::read_to_string(k.join("original/sider.ini")).unwrap_or_default(); // roh
        if fl27::sider_ini_anwenden(&k, &s, |t| fl27::sider_ini_einrichten(t, &cpk, &wn, &andere, true).map(|t| fl27::zusaetze_wieder_an(&t, &vorher, &s)))? { self.log.push(crate::tf!("fl.s.ini", cpk)); }
        self.log.extend(fl27::module_pruefen(&s, &self.assets, &k, true));
        // the ratings in FL27's game plan: the module in; a failure never stops the match
        match crate::ovrspielplan::einrichten(&k, &s, &self.assets) {
            Ok(true) => self.log.push(crate::inhalt::t("fl.s.ovr").into()), // roh
            Ok(false) => {}
            Err(e) => fl27::log(&e),
        }
        // after sider.ini: its order decides which boot list counts; a failure never stops the match
        match self.c.schuhe_schreiben(&s, &fl27::spielordner()) {
            Ok(true) => self.log.push(crate::inhalt::t("fl.s.schuhe").into()), // roh
            Ok(false) => {}
            Err(e) => fl27::log(&e),
        }
        fl27::eigene_module_aktuell(&s, &self.assets, self.c.direktstart)
    }
    fn vorgaben(&mut self) -> Result<(), String> {
        let t = self.c.fl27_vorgaben()?;
        self.c.vorgaben_gesetzt = fl27::vorgaben_merken(&fl27::sider());
        self.log.push(t);
        Ok(())
    }
    fn typen(&mut self) { if let Err(e) = self.c.spielertypen_schreiben(&fl27::sider()) { fl27::log(&e); } }
    fn start(&mut self) -> Result<(), String> {
        self.c.fl27_offen = false;
        // the game starts straight into this match (the module uses the line once, then the main menu comes back)
        if fl27::sider().join("modules/calciom_direktmatch.lua").is_file() {
            match self.c.direktmatch_text().filter(|_| self.c.direktstart) {
                Some(z) => { fl27::direktmatch_schreiben(&fl27::sider(), &z)?; self.log.push(crate::tf!("fl.s.direktstart", z)); } // roh
                // switched off: no line, so the module leaves the game on its main menu
                None => fl27::direktmatch_schreiben(&fl27::sider(), "# aus: Hauptmenue")?, // roh
            }
        }
        fl27::halbzeitplan_schreiben(&fl27::sider(), self.c.halbzeitplan_an())?;
        self.fluid();
        // what the game loads now is the base of the restart check while it runs
        if let (Some(p), Ok(d)) = (self.c.start_asg_datei(), fl27::pesdb_datei(&self.live_pesdb(), "PlayerAssignment.bin")) { let _ = std::fs::create_dir_all(p.parent().unwrap()); let _ = fl27::atomic_write(&p, &d); } // roh
        if let (Some(p), Ok(d)) = (self.c.start_asg_datei(), fl27::pesdb_datei(&self.live_pesdb(), "CompetitionEntry.bin")) { let _ = fl27::atomic_write(&p.with_file_name("start_ligen.bin"), &d); } // roh
        let t = fl27::spiel_starten()?;
        crate::bericht::fl27_gestartet();
        crate::livepatch::neustart_loeschen(&self.live_pesdb()); // the game loads the files as they are
        self.log.push(t);
        Ok(())
    }
    fn live_bereit(&mut self) -> Result<(), String> {
        let ini = std::fs::read_to_string(fl27::sider().join("sider.ini")).unwrap_or_default();
        fl27::eigene_module_aktuell(&fl27::sider(), &self.assets, self.c.direktstart).map_err(|e| format!("{e} {}", crate::inhalt::t("ui.fl27.modul_neustart")))?;
        if !crate::livepatch::ini_passt(&ini, &self.c.fl27_cpk()) { return Err(crate::inhalt::t("ui.live.neustart_karriere").into()); }
        let teams: Vec<u32> = self.c.match_clubs().map(|(h, a)| vec![self.c.world.clubs[h].id, self.c.world.clubs[a].id]).unwrap_or_default();
        if !self.c.fl27_trotzdem && crate::livepatch::neustart_noetig(&self.live_pesdb(), &teams) { self.c.fl27_neustart = true; return Err(crate::inhalt::t("ui.live.neustart_noetig").into()); }
        Ok(())
    }
    fn live_patch(&mut self) -> Result<(), String> {
        let (h, a) = self.c.match_clubs().ok_or(crate::inhalt::t("ui.game.kein_spiel_geplant"))?;
        let db = self.live_pesdb();
        for c in [h, a] {
            if !crate::livepatch::add_team(&db, self.c.world.clubs[c].id)? { self.log.push(crate::tf!("fl.s.nicht_patchbar", self.c.world.clubs[c].name)); } // roh
        }
        if !std::mem::take(&mut self.c.fl27_trotzdem) && crate::livepatch::neustart_noetig(&db, &[self.c.world.clubs[h].id, self.c.world.clubs[a].id]) { self.c.fl27_neustart = true; return Err(crate::inhalt::t("ui.live.neustart_noetig").into()); }
        self.fluid();
        self.c.fl27_offen = true;
        // quick start: the module waits at the side selection and reads the next match and the patches from there
        if self.c.direktstart && fl27::sider().join("modules/calciom_direktmatch.lua").is_file() {
            if let Some(z) = self.c.direktmatch_text() { fl27::direktmatch_schreiben(&fl27::sider(), &z)?; self.log.push(crate::tf!("fl.s.schnellstart", z)); } // roh
            fl27::fenster_nach_vorne();
            return Ok(());
        }
        self.log.push(crate::inhalt::t("ui.live.livepatch_bereit").into());
        Ok(())
    }
}
impl Fl27Start<'_> {
    /// The whole direct start way (Fabian 26.11., also from the first-start question): stage 1, the flow files built
    /// from the game's own archive, the module and its sider.ini line. False when the game's files are not there.
    pub fn direktstart_bauen(&mut self) -> Result<bool, String> {
        let s = fl27::sider();
        fl27::direktstart_einrichten(&s)?;
        // stage 2: straight into the match (side selection for the controllers, then the match day screen)
        if !fl27::direktmatch_einrichten(&s, &self.assets)? { return Ok(false); }
        if fl27::fl26match_statistik_aus(&s)? { self.log.push(crate::inhalt::t("fl.s.statistik").into()); } // roh
        if fl27::sider_ini_anwenden(&self.c.karriere_dir(), &s, |t| Ok(crate::livepatch::ini_mit_lua(t, "calciom_direktmatch.lua")))? { self.log.push(crate::inhalt::t("fl.s.direkt_ini").into()); } // roh
        Ok(true)
    }
    /// "Fluid Formation" of the own team for the LivePatch module; a failure never stops the match.
    fn fluid(&mut self) {
        let db = self.live_pesdb();
        let Some((h, a)) = self.c.match_clubs() else { return };
        if ![h, a].contains(&self.c.own) { return; }
        if let Err(e) = crate::livepatch::fluid_schreiben(&db, self.c.world.clubs[self.c.own].id) { fl27::log(&e); }
    }
    /// The career's database in the game folder (what the running game loaded and the patches are made from).
    fn live_pesdb(&mut self) -> std::path::PathBuf { fl27::sider().join(crate::id("livecpk")).join(self.c.fl27_cpk()).join("common/etc/pesdb") }
}
/// Where the FL27 templates (module copies, Direktstart files) are.
pub fn fl27_assets() -> std::path::PathBuf {
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
    [std::path::PathBuf::from("assets/fl27"), exe.join("../../assets/fl27"), exe.join("assets/fl27")].into_iter().find(|p| p.exists()).unwrap_or_else(|| "assets/fl27".into())
}

pub fn fit_text(f: f32) -> &'static str {
    crate::inhalt::t(if f >= 0.8 { "ui.fit.sehr_gut" } else if f >= 0.45 { "ui.fit.gut" } else if f >= 0.0 { "ui.fit.bedingt" } else { "ui.fit.kaum" })
}

// verein.json rivalries (excerpt)
pub(crate) const DERBIES: [(&str, &str, &str); 13] = [
    ("Bayern München", "Borussia Dortmund", "Klassiker"), ("Borussia Dortmund", "FC Schalke 04", "Revierderby"), ("Real Madrid CF", "FC Barcelona", "Clásico"),
    ("Real Madrid CF", "Atlético Madrid", "Madrider Derby"), ("AC Milan", "Inter Milan", "Mailänder Derby"), ("AS Roma", "SS Lazio", "Römisches Derby"),
    ("Arsenal FC", "Tottenham Hotspur", "Nordlondon-Derby"), ("Liverpool FC", "Everton FC", "Merseyside-Derby"), ("Manchester City", "Manchester United", "Manchester-Derby"),
    ("Celtic FC", "Rangers FC", "Old Firm"), ("Newcastle United", "Sunderland AFC", "Tyne-Wear-Derby"), ("Galatasaray SK", "Fenerbahçe SK", "Interkontinental-Derby"),
    ("Boca Juniors", "River Plate", "Superclásico"),
];
/// Headlines of the paper about the table position or points: not after a cup match (in some languages the plain
/// draw already speaks of points).
const TABELLE_ODER_PUNKTE: &[&str] = &["ui.zt.spiel.sieg.2", "ui.zt.spiel.niederlage.1", "ui.zt.spiel.niederlage.2", "ui.zt.spiel.remis.0", "ui.zt.spiel.remis.1", "ui.zt.spiel.remis.2", "ui.zt.spiel.remis.4"];
/// The same for the old three per result: "Three points for", "steal the points", "Points shared", "A point that hurts nobody".
const ALT_PUNKTE: &[(&str, usize)] = &[("sieg", 1), ("niederlage", 1), ("remis", 0), ("remis", 2)]; // roh

fn is_derby(a: &str, b: &str) -> Option<&'static str> {
    // the rivals of the real data first (realdaten.py rivalries, as sim/verein.py adds them), then the built-in pairs
    if let Some(l) = crate::realdaten::derby(a, b) { return Some(l); }
    DERBIES.iter().find(|(x, y, _)| (a.contains(x) && b.contains(y)) || (a.contains(y) && b.contains(x))).map(|d| crate::inhalt::anzeige(d.2))
}
impl World {
    /// The name of the derby between two clubs, only within one country (Uruguay has a River Plate too).
    pub fn derby(&self, a: usize, b: usize) -> Option<&'static str> {
        let (x, y) = (&self.clubs[a], &self.clubs[b]);
        if self.leagues[x.league].land != self.leagues[y.league].land { return None; }
        is_derby(&x.name, &y.name)
    }
}
impl Career {
    /// No club offers or asks for a player across a derby, unless he is on the transfer list (Discord 27.12.: Boca was
    /// offered River's players). Our own bid and a release clause stay possible.
    pub fn rivale_tabu(&self, p: usize, a: usize, b: usize) -> bool { !self.world.players[p].listed && self.world.derby(a, b).is_some() }
}

#[cfg(test)]
mod t {
    /// "Three tough weeks in a row" comes once per hard spell, and never about weeks the assistant planned (Kai 27.12.).
    #[test]
    fn harte_wochen_einmal_gemeldet() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let titel = crate::inhalt::t("med.vg.titel.belastung");
        let wochen = |c: &mut Career, plan: [u8; 7], n: usize| -> usize { (0..n).map(|_| { c.inbox.clear(); c.plan = plan; c.week(); c.world.day += 7; c.inbox.iter().filter(|m| m.title == titel).count() }).sum() };
        let (hart, leicht) = ([5, 5, 2, 3, 4, 0, 0], [3, 3, 2, 3, 4, 0, 0]);
        assert_eq!(wochen(&mut c, hart, 6), 1, "once in six hard weeks");
        assert_eq!(wochen(&mut c, leicht, 1) + wochen(&mut c, hart, 3), 1, "a new hard spell");
        wochen(&mut c, leicht, 1);
        c.co_training = true;
        assert_eq!(wochen(&mut c, hart, 6), 0, "the assistant plans");
    }
    /// The selling club gets a fee in instalments once: today's part at the signing, the others when they fall due.
    /// Instalments of a save from before (that club has the whole fee already) go on without taking anything back.
    #[test]
    fn raten_zahlen_den_verein_einmal() {
        let mut c = Career::new(crate::world::testwelt(6), 1, "Test");
        let von = (0..c.world.clubs.len()).find(|&k| k != c.own && c.world.clubs[k].league == c.world.clubs[c.own].league).unwrap();
        let p = c.world.clubs[von].squad[3];
        c.transfer_budget = 1e9;
        let i = c.open_neg(p).unwrap_or_else(|e| panic!("{e}"));
        (c.negs[i].fee, c.negs[i].kl.raten) = (9_000_000.0, 2);
        let (wir, die) = (c.club().balance, c.world.clubs[von].balance);
        let n = c.negs[i].clone();
        c.complete(n);
        let heute = crate::klauseln::sofort(9_000_000.0, &crate::klauseln::Wahl { raten: 2, ..Default::default() });
        assert_eq!(c.world.players[p].team, c.own as i32);
        assert_eq!((c.club().balance - wir, c.world.clubs[von].balance - die), (-heute, heute), "at the signing");
        let offen: f64 = c.raten.iter().map(|r| -r.betrag).sum();
        let stand = c.world.clubs[von].balance;
        c.world.season += 2; c.world.day = 0;
        c.raten_tag();
        assert!(c.raten.is_empty());
        assert_eq!((c.world.clubs[von].balance - stand, heute + offen), (offen, 9_000_000.0), "the rest when due");
    }
    #[test]
    fn info_karte_fuer_die_liste() {
        let w = crate::world::testwelt(3);
        let c = Career::new(w, 0, "Max Muster".into());
        let v = c.info_karte();
        assert_eq!(v["verein"], c.club().name.as_str());
        assert_eq!(v["id"], c.club().id);
        assert!(v["platz"].as_u64().is_some_and(|p| p >= 1));
        assert!(v["naechster"]["name"].as_str().is_some_and(|n| !n.is_empty()), "the first match is known");
        assert!(v.get("modus").is_none(), "a normal career has no mode mark");
    }

    /// Community report 21.12.: after a friendly or a cup match the paper wrote "Position 5: … climb" or "Three points
    /// for …". A friendly now has headlines of its own, a cup match none about the table or points.
    #[test]
    fn schlagzeile_testspiel_und_pokal() {
        let mut c = Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        let mut n = 0;
        for d in c.freie_tage(40, 1) { if n >= 4 { break; } for g in c.testspiel_gegner() { if c.testspiel_anfragen(g, d).is_ok() { n += 1; break; } } }
        assert!(n > 0, "no friendly booked");
        // the words of the table and points headlines in German and English (the tests share one interface language)
        let verboten = ["Platz", "Position", "Punkt", "point", "Point"]; // roh
        let (mut testspiele, mut pokal) = (0, 0);
        for _ in 0..330 {
            if let Some(t) = c.today_match() {
                let art = match t.0 { Wo::Pokal(ci) if c.world.cups[ci].kind == 6 => 1, Wo::Pokal(_) => 2, Wo::Liga(_) => 0 };
                let vorher: Vec<String> = c.feed.iter().map(|x| x.head.clone()).collect();
                let r = c.prepare_match(None);
                c.apply_own_match(r);
                if art > 0 {
                    // every headline of this match day that is new
                    for head in c.feed.iter().map(|x| &x.head).filter(|h| !vorher.contains(h)) {
                        assert!(!verboten.iter().any(|w| head.contains(w)), "{} headline: {head}", if art == 1 { "friendly" } else { "cup" });
                    }
                    if art == 1 { testspiele += 1; } else { pokal += 1; }
                }
            }
            c.ultimatum = None;
            if c.end_day().is_err() { break; }
        }
        assert!(testspiele > 0 && pokal > 0, "friendlies {testspiele}, cup matches {pokal}");
    }
    use super::*;
    /// Discord 15.12.: the interest in joining is the negotiation window's odds for the player at his market wage with us,
    /// cut by the window's colour bands; nothing without a scout report or with either switch off.
    #[test]
    fn interesse_aus_den_verhandlungschancen() {
        let mut c = Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        let fremd: Vec<usize> = (0..c.world.players.len()).filter(|&p| c.world.players[p].team >= 0 && !c.gehoert_uns(p)).collect();
        let p = fremd[0];
        c.world.players[p].know = 0.0;
        assert_eq!(c.interesse(p), None, "not scouted: nothing to show");
        let lohn = c.world.lohnniveau(c.own);
        let mut stufen = [0; 3];
        for &q in &fremd {
            c.world.players[q].know = 1.0;
            let i = c.interesse(q).expect("scouted");
            if !c.winkt_ab(q) {
                let x = c.spieler_phase(q, c.forderung_jetzt(q)).chance(crate::verhandlung::wunschgehalt(&c.world.players[q], c.world.players[q].wage, lohn, 4), false, 0, 0, 1, 0.0);
                assert_eq!(i, crate::verhandlung::stufe(x), "{q}");
            } else { assert_eq!(i, 0, "a club far too small for him: no hope"); }
            stufen[i as usize] += 1;
        }
        eprintln!("stufen {stufen:?}");
        assert!(stufen.iter().all(|&n| n > 0), "all three levels occur: {stufen:?}");
        c.set_feature("interesse", false); // roh
        assert_eq!(c.interesse(fremd[1]), None, "switch off");
        c.set_feature("interesse", true); // roh
        c.set_feature("chancen", false); // roh
        assert_eq!(c.interesse(fremd[1]), None, "odds hidden: interest hidden too");
        assert_eq!((crate::verhandlung::stufe(0.6), crate::verhandlung::stufe(0.59), crate::verhandlung::stufe(0.3), crate::verhandlung::stufe(0.29)), (2, 1, 1, 0));
    }
    /// Discord 07.12. (Magic): the opponent's keeper always wore the armband. Fabian 07.12.: CalcioM chooses the captain
    /// of the other side from the players' values; the keeper only when nobody else starts.
    #[test]
    fn gegner_kapitaen_ist_kein_torwart() {
        let mut w = crate::world::testwelt(4);
        let sq: Vec<usize> = w.clubs[1].squad.iter().copied().filter(|&p| w.players[p].youth == 0).collect();
        let gk = *sq.iter().find(|&&p| w.players[p].pos == "GK").unwrap(); // roh
        let feld: Vec<usize> = sq.iter().copied().filter(|&p| w.players[p].pos != "GK").take(10).collect(); // roh
        for &p in feld.iter().chain([gk].iter()) { let x = &mut w.players[p]; x.skills = 0; x.joined = 5; x.age = 24; x.ovr = 75.0; }
        { let k = &mut w.players[gk]; k.age = 34; k.joined = 0; k.ovr = 85.0; }
        let elf: Vec<u32> = std::iter::once(gk).chain(feld.iter().copied()).map(|p| w.players[p].id).collect();
        // an old, strong keeper from the start: still an outfield player when one stands close
        w.players[feld[3]].age = 31;
        w.players[feld[3]].ovr = 82.0;
        assert_eq!(gegner_kapitaen(&w, &elf), Some(w.players[feld[3]].id), "experienced, strong outfield starter");
        let cap = crate::pesdb::SKILLS.iter().position(|s| s.0 == "Captaincy").unwrap(); // roh
        w.players[feld[7]].skills = 1 << cap;
        w.players[feld[7]].age = 28;
        assert_eq!(gegner_kapitaen(&w, &elf), Some(w.players[feld[7]].id), "Captaincy counts most");
        // written into PlayerAssignment.bin: exactly one captain, not the keeper on place 0
        let team = w.clubs[1].id;
        let mut a: Vec<fl27::Asg> = elf.iter().enumerate().map(|(i, &pid)| fl27::Asg { nr: i as u32 + 1, pid, team, k: (i as u32) << 10 | if i == 0 { 1 << 21 } else { 0 } }).collect();
        fl27::schuetzen_setzen(&mut a, team, [None, None, None, gegner_kapitaen(&w, &elf)]);
        assert_eq!(a.iter().filter(|x| x.k & (1 << 21) != 0).map(|x| x.pid).collect::<Vec<_>>(), vec![w.players[feld[7]].id]);
        // only the keeper starts: he gets it
        assert_eq!(gegner_kapitaen(&w, &elf[..1]), Some(elf[0]));
    }
    /// A young player whose rating already passed the potential ceiling (95) at season end: season_end panicked
    /// (clamp min 95.5 > max 95, Lamine Yamal in a real world); now pot stays at his rating.
    #[test]
    fn saisonende_spieler_ueber_der_potenzialdecke() {
        let mut c = Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        let i = c.world.players.iter().position(|p| p.team >= 0 && p.age <= 20 && p.youth == 0).unwrap();
        { let p = &mut c.world.players[i]; p.ovr = 95.5; p.pot = 95.5; p.rn = 30; p.rsum = 30.0 * 8.5; }
        c.season_end();
        let p = &c.world.players[i];
        assert!(p.pot >= p.ovr.min(95.5) - 0.01 || p.team < 0, "pot {} ovr {}", p.pot, p.ovr);
    }
    /// Fabian 29.11.: a career saved before the game folder was renamed still finds its world folder by name.
    #[test]
    fn welt_nach_umzug_des_spielordners() {
        let mut c = Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        let heute = fl27::welt_ordner(&fl27::sider());
        if !heute.is_dir() { return; }
        c.fl27_welt = std::path::Path::new("/gibt/es/nicht/livecpk").join(heute.file_name().unwrap()).display().to_string(); // roh
        assert_eq!(c.welt(), heute);
        c.fl27_welt = "/gibt/es/nicht/livecpk/KeineWelt".into(); // roh
        assert_eq!(c.welt(), std::path::PathBuf::from("/gibt/es/nicht/livecpk/KeineWelt"), "no such world: the stored path stays"); // roh
    }
    /// mbomb5810 29.11.: the bench can be set by hand; picks first, never an injured one, a keeper always, full size.
    #[test]
    fn bank_von_hand() {
        let mut c = Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        c.auto_lineup();
        let xi = c.xi.clone();
        let n = c.wechsel_regel().bank as usize;
        let frei: Vec<usize> = c.squad().into_iter().filter(|p| !xi.contains(p) && c.world.verfuegbar(*p)).collect();
        let schwaechster = *frei.iter().min_by(|a, b| c.world.players[**a].ovr.partial_cmp(&c.world.players[**b].ovr).unwrap()).unwrap();
        assert!(!c.bank_fuer(&xi).contains(&schwaechster) || frei.len() <= n, "by default the best sit on the bench");
        c.bank = vec![schwaechster];
        let b = c.bank_fuer(&xi);
        assert_eq!(b[0], schwaechster, "the coach's pick first");
        assert_eq!(b.len(), n.min(frei.len()));
        assert!(b.iter().any(|&p| c.world.players[p].pos == "GK") == frei.iter().any(|&p| c.world.players[p].pos == "GK")); // roh
        c.world.players[schwaechster].inj = 10;
        assert!(!c.bank_fuer(&xi).contains(&schwaechster), "an injured pick drops out");
    }
    /// Kai 26.12.: two keepers on the bench. Filled up automatically there is one, for us and the other side; a second one
    /// picked by hand stays until the line-up is made automatically.
    #[test]
    fn ein_torwart_auf_der_bank() {
        let mut c = Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        let g = c.next_match().map(|f| if f.h == c.own { f.a } else { f.h }).unwrap();
        // four strong keepers in both squads, so the rating alone would take them all
        for k in [c.own, g] {
            let feld: Vec<usize> = c.world.clubs[k].squad.iter().copied().filter(|&p| c.world.players[p].pos != "GK" && c.world.players[p].youth == 0).collect(); // roh
            for &p in &feld[feld.len() - 3..] { c.world.players[p].pos = "GK".into(); } // roh
            for p in c.world.clubs[k].squad.clone() { if c.world.players[p].pos == "GK" { c.world.players[p].ovr = 95.0; } } // roh
        }
        c.auto_lineup();
        let xi = c.xi.clone();
        let tw = |c: &Career, b: &[usize]| b.iter().filter(|&&p| c.world.players[p].pos == "GK").count(); // roh
        let b = c.bank_fuer(&xi);
        assert_eq!((b.len(), tw(&c, &b)), (c.wechsel_regel().bank as usize, 1));
        let gx: Vec<usize> = c.world.lineup(g, 0, &[]).0.iter().map(|x| x.1).collect();
        assert_eq!(tw(&c, &c.gegner_bank(g, &gx)), 1);
        let zwei: Vec<usize> = c.squad().into_iter().filter(|p| !xi.contains(p) && c.world.players[*p].pos == "GK").take(2).collect(); // roh
        c.bank = zwei.clone();
        assert_eq!(c.bank_fuer(&xi)[..2], zwei[..], "his own choice");
        c.auto_lineup();
        assert_eq!(tw(&c, &c.bank_fuer(&c.xi)), 1);
        // too few field players: the bench is not left short
        for p in c.squad() { if !c.xi.contains(&p) && c.world.players[p].pos != "GK" { c.world.players[p].inj = 10; } } // roh
        assert!(tw(&c, &c.bank_fuer(&c.xi)) > 1);
    }
    /// Fabian 28.12.: the bench is the same everywhere, for each competition: rules, line-up page, simulation and FL27 (12 at
    /// most there, and five substitutions). The UEFA Super Cup follows [uefa], not the league of the club at home.
    #[test]
    fn bank_je_wettbewerb_ueberall_gleich() {
        let mut w = crate::world::testwelt(4);
        let liga = |w: &World, k: &str| w.leagues.iter().position(|l| l.key == k).unwrap();
        let (pl, sa) = (liga(&w, "ENGLAND_D1_LEAGUE"), liga(&w, "ITALY_D1_LEAGUE")); // roh
        let land = w.leagues[pl].land.clone();
        let (e, i) = (w.leagues[pl].teams[..5].to_vec(), w.leagues[sa].teams[..2].to_vec());
        for &k in e[..2].iter().chain(&i) {
            let frei: Vec<usize> = (0..w.players.len()).filter(|&p| w.players[p].team == -1 && w.players[p].attrs.len() == 25).take(40).collect();
            for p in frei { if w.clubs[k].squad.len() < 32 { w.players[p].team = k as i32; w.clubs[k].squad.push(p); } }
            for p in w.clubs[k].squad.clone() { let x = &mut w.players[p]; (x.inj, x.susp, x.youth) = (0, 0, 0); }
        }
        // (name, key, country, clubs, bench, substitutions)
        for (name, key, land, teams, bank, max) in [("Community Shield", "ENGLAND_SUPER_CUP", land.as_str(), e[..2].to_vec(), 9u8, 6u8), ("UEFA Super Cup", "", "", i.clone(), 12, 5), ("cup", "ENGLAND_D1_CUP", land.as_str(), e.clone(), 9, 5)] { // roh
            let (h, a) = (teams[0], teams[1]);
            let mut f = w.leagues[pl].fixtures[0];
            (f.h, f.a, f.hg, f.ag) = (h, a, -1, -1);
            let mut cup = crate::cups::Cup { name: name.into(), key: key.into(), kind: 0, country: land.into(), teams, fx: vec![crate::cups::CupFx { f, stage: 34, leg: 0, neutral: true, pens: None, et: false, remis: 0 }], stage: 34, alive: vec![], winner: None, days: vec![], lauf: None };
            let mut sim = w.clone(); // its injuries stay there
            sim.cups = vec![cup.clone()];
            let mut hoechst = 0;
            for _ in 0..30 {
                sim.pokal_spiel = Some(0);
                let r = sim.play(h, a, 0, None, None);
                for s in 0..2u8 { hoechst = hoechst.max(r.events.iter().filter(|e| e.side == s && e.kind == 5).count()); }
            }
            assert_eq!(hoechst, max as usize, "{name}: simulation");
            let mut c = Career::new(w.clone(), h, "Test"); // roh
            cup.fx[0].f.day = c.world.day;
            c.world.cups = vec![cup];
            let l = c.league();
            for f in &mut c.world.leagues[l].fixtures { if f.day == c.world.day { f.day += 1; } }
            assert!(matches!(c.today_match(), Some((Wo::Pokal(0), 0))), "{name}");
            let r = c.wechsel_regel();
            assert_eq!((r.bank, r.max), (bank, max), "{name}: rules");
            c.auto_lineup();
            let xi: Vec<usize> = c.current_xi().iter().map(|x| x.1).collect();
            assert_eq!(c.bank_fuer(&xi).len(), bank as usize, "{name}: line-up page");
            for k in [h, a] {
                let xi: Vec<usize> = if k == h { xi.clone() } else { c.gegner_elf(k).iter().map(|x| x.1).collect() };
                assert_eq!(c.fl27_bank(k, &xi).len(), bank.min(12) as usize, "{name}: FL27, {}", c.world.clubs[k].name);
            }
            let z = c.direktmatch_text().unwrap();
            assert!(z.contains(&format!(" ws=5 wv=1 bk={}", 11 + bank)), "{name}: {z}"); // roh
            // the live view of the FL27 match: the same five when the game's own limit cannot be read
            for (from_memory, limit, soll) in [(false, [6, 6], 5), (true, [0, 0], 5), (true, [4, 3], 3)] {
                let subs = pesm_coaching_zone::live::SubsInfo { available: from_memory, limit, from_memory };
                assert_eq!(c.fl27_wechselgrenze(&subs, 1), soll, "{name}: live view");
            }
        }
    }
    /// lucalan 28.12.: with 15 on the bench FL27 showed the first 12, sorted by part, so the three weakest strikers were
    /// missing. FL27 gets 12, the coach's picks before the rest and nobody's last man of a part; CalcioM keeps 15.
    #[test]
    fn fl27_bekommt_zwoelf_ersatzspieler() {
        let mut w = crate::world::testwelt(4);
        let l = w.leagues.iter().position(|l| l.key == "ITALY_D1_LEAGUE").unwrap(); // roh
        let own = w.leagues[l].teams[0];
        let bank_regel = |w: &mut World, n: u8| {
            let (land, stufe) = (w.regel_land(l).unwrap().name.clone(), w.regel_liga(l).unwrap().stufe);
            let mut d = (*w.ligaregeln).clone();
            d.land.iter_mut().find(|x| x.name == land).unwrap().liga.iter_mut().find(|g| g.stufe == stufe).unwrap().wechsel.bank = Some(n);
            w.ligaregeln = std::sync::Arc::new(d);
        };
        // our next match is the league's first one, today
        let i = w.leagues[l].fixtures.iter().position(|f| f.h == own).unwrap();
        w.leagues[l].fixtures[i].day = w.day;
        let g = w.leagues[l].fixtures[i].a;
        let mut c = Career::new(w, own, "Test"); // roh
        assert_eq!(c.wechsel_regel().bank, 15, "Serie A");
        // both squads: 11 for the eleven, then 2 keepers, 6 defenders, 5 midfielders and 3 strikers, the strikers the weakest
        for k in [own, g] {
            let fremd: Vec<usize> = (0..c.world.players.len()).filter(|&p| c.world.players[p].team == -1 && c.world.players[p].attrs.len() == 25).take(40).collect();
            for p in fremd { if c.world.clubs[k].squad.len() < 27 { c.world.players[p].team = k as i32; c.world.clubs[k].squad.push(p); } }
            let kader = c.world.clubs[k].squad.clone();
            assert!(kader.len() >= 27, "{}", kader.len());
            let elf = ["GK", "CB", "CB", "LB", "RB", "DMF", "CMF", "AMF", "LWF", "RWF", "CF"]; // roh
            let rest = ["GK", "GK", "CB", "CB", "CB", "LB", "RB", "CB", "CMF", "CMF", "DMF", "AMF", "CMF", "CF", "CF", "CF"]; // roh
            for (n, &p) in kader.iter().enumerate() {
                let x = &mut c.world.players[p];
                (x.inj, x.susp, x.youth) = (0, 0, 0);
                x.pos = elf.iter().chain(&rest).nth(n).unwrap_or(&"CB").to_string(); // roh
                x.ovr = if n < 11 { 85.0 } else if n < 27 { 80.0 - n as f32 } else { 30.0 };
            }
        }
        let kader = c.world.clubs[own].squad.clone();
        c.xi = kader[..11].to_vec();
        let known: std::collections::HashSet<u32> = c.world.players.iter().map(|p| p.id).collect();
        let xi: Vec<usize> = c.current_xi().iter().map(|x| x.1).collect();
        let frei: Vec<usize> = kader.iter().copied().filter(|p| !xi.contains(p)).collect();
        let teil = |c: &Career, p: usize| crate::world::part_of(&c.world.players[p].pos);
        let in_fl27 = |c: &Career, k: usize| -> Vec<usize> { c.fl27_order(k, &known).into_iter().skip(11).take(12).map(|id| c.world.players.iter().position(|p| p.id == id).unwrap()).collect() };
        let hat = |c: &Career, b: &[usize], t: usize| b.iter().filter(|&&p| teil(c, p) == t).count();
        // the strikers are his own picks: all of them are there
        let stuermer: Vec<usize> = frei.iter().copied().filter(|&p| teil(&c, p) == 3).take(3).collect();
        assert_eq!(stuermer.len(), 3);
        c.bank = stuermer.clone();
        let b = in_fl27(&c, own);
        assert!(stuermer.iter().all(|p| b.contains(p)), "his strikers are on FL27's bench");
        assert_eq!((b.len(), hat(&c, &b, 0)), (12, 1), "and a keeper");
        assert_eq!(c.bank_fuer(&xi).len(), 15, "CalcioM's own bench keeps the size of the rules");
        // everybody picked by hand: somebody of every part stays, the best keeper among them
        c.bank = c.bank_fuer(&xi);
        let b = in_fl27(&c, own);
        assert!((0..4).all(|t| hat(&c, &b, t) > 0), "every part of the team");
        // the order within a part is that of the line-up page, by the overall shown, not by Player.ovr
        let zwei: Vec<usize> = b.iter().copied().filter(|&p| teil(&c, p) == 1).take(2).collect();
        let vorher = [zwei[0], zwei[1]].map(|p| c.world.players[p].attrs.clone());
        let (hoch, tief) = if c.world.players[zwei[0]].ovr < c.world.players[zwei[1]].ovr { (zwei[0], zwei[1]) } else { (zwei[1], zwei[0]) };
        c.world.players[hoch].attrs = vec![90.0; 25];
        c.world.players[tief].attrs = vec![45.0; 25];
        assert!(crate::wertung::anzeige(&c.world.players[hoch]) > crate::wertung::anzeige(&c.world.players[tief]) && c.world.players[hoch].ovr < c.world.players[tief].ovr);
        let b = in_fl27(&c, own);
        let platz = |p: usize| b.iter().position(|&x| x == p).unwrap();
        assert!(platz(hoch) < platz(tief), "FL27 lists them as the line-up page does");
        let mut seite = c.bank_fuer(&xi);
        c.bank_ordnen(&mut seite);
        seite.retain(|p| b.contains(p));
        assert_eq!(seite, b);
        for (p, a) in zwei.iter().zip(vorher) { c.world.players[*p].attrs = a; }
        // nobody picked, and the other side: the same, and no more than 12 at all for the other side
        c.bank.clear();
        for k in [own, g] {
            let b = in_fl27(&c, k);
            assert!(b.len() == 12 && (0..4).all(|t| hat(&c, &b, t) > 0), "{}", c.world.clubs[k].name);
        }
        assert_eq!(c.fl27_order(g, &known).len(), 23);
        // a simulated match still has 15 to choose from
        c.co_lineup = false;
        assert_eq!(c.prepare_match(None).h, own);
        assert_eq!(c.bank_fuer(&xi).len(), 15);
        // where nine are allowed, FL27 gets exactly these nine
        bank_regel(&mut c.world, 9);
        let mut neun = c.bank_fuer(&xi);
        let mut b = in_fl27(&c, own)[..9].to_vec();
        (neun.sort(), b.sort());
        assert_eq!((neun.len(), neun), (9, b));
        assert_eq!(c.fl27_order(g, &known).len(), 20);
    }
    /// A full inbox drops old read messages first; unread ones and open decisions stay.
    #[test]
    fn posteingang_behaelt_ungelesene_und_offene() {
        let mut c = Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        c.inbox.clear();
        c.msg(0, "a", "offen", "x", Action::Complaint { pid: 0 }); // roh
        c.inbox[0].read = true;
        c.msg(0, "a", "ungelesen", "x", Action::None); // roh
        for i in 0..400 { c.msg(0, "a", &format!("t{i}"), "x", Action::None); c.inbox[0].read = true; } // roh
        assert_eq!(c.inbox.len(), 300);
        assert!(c.inbox.iter().any(|m| m.title == "offen") && c.inbox.iter().any(|m| m.title == "ungelesen")); // roh
        assert_eq!(c.inbox[0].title, "t399"); // roh
    }
    #[test]
    fn tageszeit_nach_anstoss() {
        assert_eq!(tageszeit(10, 21 * 60), "nacht", "Champions League 21:00");
        assert_eq!(tageszeit(6, 15 * 60 + 30), "tag");
        assert_eq!(tageszeit(12, 15 * 60 + 30), "nacht", "ends after the early winter sunset");
        assert_eq!(tageszeit(8, 0), "tag", "no time: 15:30");
    }
    /// The choice (0 by the kick-off, 1 day, 2 night, 3 as in the game) up to wetter.txt; tools/livepatch_pruefen.lua
    /// goes on from the same file to what FL27 gets.
    #[test]
    fn tageszeit_wahl_bis_zur_datei() {
        let mut c = Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        let dir = std::env::temp_dir().join(format!("calciom-tageszeit-{}", std::process::id()));
        for (wahl, soll) in [(0, "tageszeit=tag\r\n"), (1, "tageszeit=tag\r\nfest=1\r\n"), (2, "tageszeit=nacht\r\nfest=1\r\n"), (3, "tageszeit=spiel\r\n")] {
            c.tageszeit_wahl = wahl;
            let (t, fest) = c.tageszeit_vorgabe("tag");
            fl27::vorgaben_schreiben_mit(&dir, None, None, Some("sunny"), Some(t), fest, None, None).unwrap();
            assert_eq!(std::fs::read_to_string(dir.join("flw/wetter.txt")).unwrap(), format!("wetter=sunny\r\n{soll}"), "choice {wahl}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn ballbesitz_aus_ballkontakten() {
        assert_eq!(besitz_anteil([600, 400], [1, 1]), 60);
        assert_eq!(besitz_anteil([0, 0], [300, 100]), 75, "passes when no touches were counted");
        assert_eq!(besitz_anteil([0, 0], [0, 0]), 50);
    }
    #[test]
    fn einigung_ausserhalb_des_fensters() {
        let w = World::load(include_str!("../assets/world.json"), 3);
        let mut c = Career::new(w, 0, "Test");
        c.world.day = 91;
        assert!(c.in_window().is_none());
        let andere = (0..c.world.clubs.len()).find(|&x| x != c.own && c.world.clubs[x].squad.len() > 15).unwrap();
        let p = c.world.clubs[andere].squad[5];
        assert!(c.can_open(p).is_ok() || c.can_open(p).unwrap_err() != crate::inhalt::t("ui.farm.das_transferfenster_ist_geschlossen"), "talks outside the window");
        let mut n = c.negs.first().cloned().unwrap_or_else(|| { let i = c.open_neg(p).unwrap(); c.negs[i].clone() });
        n.pid = p; n.renew = false; n.vorvertrag = false; n.fee = 1e6; n.wage = 1e6; n.years = 3;
        c.complete(n);
        assert_eq!(c.world.players[p].team, andere as i32, "agreed, not yet moved");
        c.world.day = WINDOWS[1].0;
        c.geplante_wechsel();
        assert_eq!(c.world.players[p].team, c.own as i32, "moved when the window opens");
    }
    /// A swap with club `k` for a fee of 1m, signed on day `tag`: (career, their player, ours, their club).
    fn tausch_unterschrieben(tag: u32) -> (Career, usize, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.day = tag;
        c.transfer_budget = 1e9;
        c.world.clubs[0].balance = 1e9;
        let k = (1..c.world.clubs.len()).find(|&k| c.world.clubs[k].squad.len() > 22).unwrap();
        let (p, q) = (c.world.clubs[k].squad[5], c.squad()[5]);
        let i = c.neg_anlegen(p);
        c.negs[i].mit = Some(q);
        c.neg_einig(i, 1e6);
        assert_eq!((c.negs[i].stage, c.world.players[q].team), (1, 0), "the club's yes moves nobody");
        (c.negs[i].med, c.negs[i].gate) = (true, true);
        c.neg_einig(i, 1000.0);
        assert!(c.negs[i].stage == 2 && c.negs[i].state == NegState::Accepted, "{}", c.negs[i].text);
        (c, p, q, k)
    }
    /// User report 23.12.: a swap agreed outside the window took our player at once.
    #[test]
    fn tausch_wartet_auf_das_fenster() {
        let (mut c, p, q, k) = tausch_unterschrieben(91);
        assert_eq!((c.world.players[p].team, c.world.players[q].team), (k as i32, 0), "both stay until it opens");
        assert!(c.squad().contains(&q) && c.geplant.len() == 1 && c.transfer_budget == 1e9);
        let name = c.world.players[q].name.clone();
        assert!(c.inbox.iter().any(|m| m.body.contains(&crate::tf!("tf.geplant_tausch", name, c.world.clubs[k].name.clone()))), "the message names him");
        c.geplante_wechsel();
        assert_eq!(c.geplant.len(), 1, "still closed");
        c.world.day = WINDOWS[1].0;
        for _ in 0..2 {
            c.geplante_wechsel();
            assert_eq!((c.world.players[p].team, c.world.players[q].team), (0, k as i32));
            assert_eq!(c.transfer_budget, 1e9 - 1e6, "the fee is paid once");
        }
        assert!(c.world.clubs[k].squad.contains(&q) && !c.world.clubs[k].squad.contains(&p) && c.squad().contains(&p) && !c.squad().contains(&q));
    }
    #[test]
    fn tausch_im_fenster_sofort() {
        let (c, p, q, k) = tausch_unterschrieben(WINDOWS[1].0);
        assert_eq!((c.world.players[p].team, c.world.players[q].team), (0, k as i32));
        assert!(c.geplant.is_empty() && c.transfer_budget == 1e9 - 1e6);
    }
    /// A swap was told as a fee of 0 in the messages and as a free transfer in the season review.
    #[test]
    fn tausch_ist_keine_abloese_von_null() {
        for (tag, geld) in [(91, 0.0), (WINDOWS[1].0, 0.0), (WINDOWS[1].0, 1e6)] {
            let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
            c.world.day = tag;
            c.world.wechsel_pruefen();
            let k = (1..c.world.clubs.len()).find(|&k| c.world.clubs[k].squad.len() > 22).unwrap();
            let (p, q) = (c.world.clubs[k].squad[5], c.squad()[5]);
            let i = c.neg_anlegen(p);
            let mut n = c.negs.remove(i);
            (n.mit, n.fee, n.years) = (Some(q), geld, 3);
            (c.inbox, c.feed) = Default::default();
            c.complete(n);
            let (null, namen) = (money(0.0), [c.world.players[p].name.clone(), c.world.players[q].name.clone()]);
            for x in c.inbox.iter().map(|m| &m.body).chain(c.feed.iter().map(|x| &x.text)) { assert!(x.match_indices(&null).all(|(i, _)| x[..i].ends_with(|c: char| c.is_ascii_digit()) || x[i + null.len()..].starts_with(|c: char| c.is_ascii_digit() || ".,".contains(c))), "{x}"); }
            if tag == 91 { assert!(c.inbox.iter().any(|m| m.body.contains(&namen[0]) && m.body.contains(&namen[1]))); continue; }
            assert!(namen.iter().all(|n| c.feed.iter().any(|x| x.text.contains(n))), "the news names both");
            c.world.wechsel_pruefen();
            let w = |x: usize| c.world.wechsel.iter().find(|w| w.p == x).unwrap();
            assert!(c.world.ist_tausch(w(q)) && c.world.ist_tausch(w(p)) == (geld == 0.0));
            let zeilen: Vec<(usize, String)> = c.rb_kader().karten.iter().flat_map(|k| k.zeilen.iter()).filter_map(|z| z.p.map(|x| (x, crate::saisonrueckblick::satz(&z.wert)))).collect();
            assert!(zeilen.contains(&(q, crate::inhalt::t("tf.gt.abschnitt").to_string())), "{zeilen:?}");
            assert!(zeilen.contains(&(p, if geld > 0.0 { money(geld) } else { crate::inhalt::t("tf.gt.abschnitt").to_string() })), "{zeilen:?}");
        }
    }
    /// Our player left before the swap was carried out: it is off and costs nothing, planned or signed in the window.
    #[test]
    fn tausch_abgesagt_ohne_tauschspieler() {
        let (mut c, p, q, k) = tausch_unterschrieben(91);
        let fremd = (1..c.world.clubs.len()).find(|&x| x != k).unwrap();
        c.sell(q, fremd, 0.0);
        c.world.day = WINDOWS[1].0;
        let geld = (c.club().balance, c.transfer_budget, c.world.clubs[k].balance);
        c.geplante_wechsel();
        assert_eq!((c.world.players[p].team, c.world.players[q].team), (k as i32, fremd as i32));
        assert!(c.geplant.is_empty() && geld == (c.club().balance, c.transfer_budget, c.world.clubs[k].balance));
        // the same player in a second deal, in the open window
        let i = c.neg_anlegen(p);
        c.negs[i].mit = Some(q);
        (c.negs[i].stage, c.negs[i].med, c.negs[i].gate) = (1, true, true);
        c.neg_einig(i, 1000.0);
        assert!(c.negs[i].stage == 2 && c.negs[i].state == NegState::Rejected);
        assert_eq!(c.world.players[p].team, k as i32);
        assert!(geld == (c.club().balance, c.transfer_budget, c.world.clubs[k].balance));
    }
    #[test]
    fn tausch_abgesagt_nach_klubwechsel() {
        let (mut c, p, q, k) = tausch_unterschrieben(91);
        let neu = (1..c.world.clubs.len()).find(|&x| x != k).unwrap();
        c.world.clubs[k].squad.retain(|&x| x != p);
        c.world.clubs[neu].squad.push(p);
        c.world.players[p].team = neu as i32;
        c.world.day = WINDOWS[1].0;
        let geld = (c.club().balance, c.transfer_budget, c.world.clubs[neu].balance);
        c.geplante_wechsel();
        assert_eq!((c.world.players[p].team, c.world.players[q].team), (neu as i32, 0), "nobody moves");
        assert!(c.geplant.is_empty() && geld == (c.club().balance, c.transfer_budget, c.world.clubs[neu].balance));
    }
    /// The same for a plain purchase; an entry that does not name the old club goes through as before.
    #[test]
    fn geplanter_kauf_abgesagt_nach_klubwechsel() {
        for bekannt in [true, false] {
            let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
            c.world.day = 91;
            c.transfer_budget = 1e9;
            let p = c.world.clubs[1].squad[5];
            let i = c.neg_anlegen(p);
            let mut n = c.negs.remove(i);
            (n.fee, n.wage, n.years) = (1e6, 1000.0, 3);
            c.complete(n);
            if !bekannt {
                let mut alt = serde_json::to_value(&c.geplant[0]).unwrap();
                assert!(alt.as_object_mut().unwrap().remove("verein").is_some()); // roh
                c.geplant = vec![serde_json::from_value(alt).unwrap()];
            }
            c.world.clubs[1].squad.retain(|&x| x != p);
            c.world.clubs[2].squad.push(p);
            c.world.players[p].team = 2;
            c.world.day = WINDOWS[1].0;
            let geld = (c.club().balance, c.world.clubs[2].balance);
            c.geplante_wechsel();
            assert!(c.geplant.is_empty());
            if bekannt {
                assert_eq!(c.world.players[p].team, 2);
                assert!(geld == (c.club().balance, c.world.clubs[2].balance) && c.transfer_budget == 1e9);
                let text = crate::tf!("tf.geplant_klub", c.world.players[p].name.clone());
                assert!(c.inbox.iter().any(|m| m.body == text));
            } else {
                assert_eq!((c.world.players[p].team, c.transfer_budget), (0, 1e9 - 1e6));
            }
        }
    }
    /// Talks about a sale of ours to club 1, on day `tag`: (career, player, talks).
    fn verkaufsgespraech(tag: u32) -> (Career, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.day = tag;
        let p = c.squad()[5];
        c.world.players[p].ps.schub = 200.0; // he would go
        let i = c.verkauf_verhandeln(p, 1, 5e6);
        (c, p, i)
    }
    /// His no counts in the talks too: nothing goes out and nothing is signed; talked round, the same terms are a sale.
    #[test]
    fn verkauf_im_gespraech_nicht_gegen_seinen_willen() {
        for tempo in [0, 1] {
            let (mut c, p, i) = verkaufsgespraech(WINDOWS[0].1 - 10);
            c.verhandlungstempo = tempo;
            let wert = c.haltung(p, 1).wert as f32 - 200.0;
            let ab = crate::regeln::f("gespraeche", "haltung.zustimmung_ab"); // roh
            c.world.players[p].ps.schub = 0.0;
            // one step short of a yes
            c.world.players[p].ps.wb += (ab - 5.0 - wert) / crate::regeln::f("gespraeche", "haltung.wechselbereitschaft"); // roh
            let nein = c.verkauf_verweigert(p, 1).expect("he does not want to go");
            let geld = (c.club().balance, c.transfer_budget, c.world.clubs[1].balance);
            c.submit_neg(i);
            assert!(c.negs[i].text == nein && c.negs[i].round == 0 && c.negs[i].liegt_bis == 0, "nothing goes out");
            c.neg_annehmen(i);
            assert!(c.negs[i].stage == 0 && c.negs[i].text == nein && c.world.players[p].team == 0);
            assert_eq!(c.neg_chance(&c.negs[i]).0, 0.0);
            // the buyer says yes to our figure, he no: the figure stays on the table
            c.negs[i].fee = 5.7e6;
            c.neg_einig(i, -5.7e6);
            assert!(c.negs[i].stage == 0 && c.negs[i].counter == 5.7e6 && geld == (c.club().balance, c.transfer_budget, c.world.clubs[1].balance));
            c.haltung_schieben(p, 1, 1);
            assert_eq!(c.verkauf_verweigert(p, 1), None, "one talk is enough here");
            c.neg_annehmen(i);
            assert!(c.negs[i].state == NegState::Accepted && c.negs[i].fee == 5.7e6 && c.world.players[p].team == 1, "{}", c.negs[i].text);
        }
    }
    /// Talks about a sale go on after the window; a yes then sells him for the next one (ausserhalb.rs).
    #[test]
    fn verkauf_nach_dem_fenster_erst_im_naechsten() {
        let ende = WINDOWS[0].1;
        for (tag, zusage) in [(ende, false), (ende + 1, false), (ende + 1, true)] {
            let (mut c, p, i) = verkaufsgespraech(tag);
            let geld = (c.club().balance, c.transfer_budget, c.world.clubs[1].balance);
            if zusage { c.neg_annehmen(i); } else { c.negotiations(None); }
            assert!(if zusage { c.negs[i].state == NegState::Accepted && c.geplant.len() == 1 } else { c.negs[i].stage == 0 && c.geplant.is_empty() }, "day {tag}");
            assert!(c.world.players[p].team == 0 && c.squad().contains(&p));
            assert!(geld == (c.club().balance, c.transfer_budget, c.world.clubs[1].balance));
            if zusage { assert_eq!(c.inbox.iter().filter(|m| m.body == c.negs[i].text).count(), 1, "one message"); }
        }
        let (mut c, _, i) = verkaufsgespraech(ende - 1);
        c.negotiations(None);
        assert!(c.negs[i].stage == 0, "the day before they go on");
    }
    #[test]
    fn verkauf_am_letzten_fenstertag() {
        // our yes, and an answer of theirs that comes with the end of the day
        for abends in [false, true] {
            let (mut c, p, i) = verkaufsgespraech(WINDOWS[0].1);
            if abends { (c.negs[i].fee, c.negs[i].liegt_bis) = (4e6, c.abs()); c.negotiations(None); } else { c.neg_annehmen(i); }
            assert!(c.negs[i].stage == 2 && c.negs[i].state == NegState::Accepted, "{}", c.negs[i].text);
            assert_eq!(c.world.players[p].team, 1);
        }
    }
    /// A save from before 23.12.: our player left at the signing. The purchase goes through, and he does not leave again
    /// when he is back with us by then.
    #[test]
    fn alter_tausch_laeuft_durch() {
        for zurueck in [false, true] {
            let (mut c, p, q, k) = tausch_unterschrieben(91);
            c.tausch_vollziehen(p, q);
            let mut alt = serde_json::to_value(&c.geplant[0]).unwrap();
            assert!(alt.as_object_mut().unwrap().remove("mit_offen").is_some()); // roh
            c.geplant = vec![serde_json::from_value(alt).unwrap()];
            if zurueck {
                c.world.clubs[k].squad.retain(|&x| x != q);
                c.world.clubs[0].squad.push(q);
                c.world.players[q].team = 0;
            }
            c.world.day = WINDOWS[1].0;
            c.geplante_wechsel();
            assert_eq!((c.world.players[p].team, c.world.players[q].team), (0, if zurueck { 0 } else { k as i32 }));
            assert_eq!(c.transfer_budget, 1e9 - 1e6);
        }
    }
    /// Lurchi 22.12.: one more year for a contract that ends this summer still ended this summer.
    #[test]
    fn verlaengerung_kommt_obendrauf() {
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        c.world.season = 2;
        let p = c.squad()[3];
        for (bisher, jahre, neu) in [(2, 1, 3), (2, 2, 4), (4, 1, 5), (5, 5, 7), (8, 1, 8)] {
            c.world.players[p].contract_end = bisher;
            let i = c.neg_anlegen(p);
            let mut n = c.negs.remove(i);
            assert!(n.renew);
            n.years = jahre; n.wage = 1e6;
            c.complete(n);
            assert_eq!(c.world.players[p].contract_end, neu, "{bisher} + {jahre}");
        }
    }
    /// The match report stays open for days: competition and date come from its match, not from today's.
    #[test]
    fn spielbericht_behaelt_sein_spiel() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        for _ in 0..2 {
            while c.today_match().is_none() { c.ultimatum = None; c.end_day().unwrap(); }
            let (heute, tag) = (c.today_match().unwrap(), c.world.day);
            let r = c.prepare_match(None);
            c.apply_own_match(r);
            let r = c.last_result.clone().unwrap();
            assert_eq!(c.spiel_von(&r), Some(heute));
            while c.world.day < tag + 4 && c.today_match().is_none_or(|x| x == heute) { c.ultimatum = None; c.end_day().unwrap(); }
            assert!(c.world.day > tag);
            assert_eq!(c.spiel_von(&r), Some(heute), "days later");
            assert_eq!(c.fixture(heute).day, tag);
        }
    }
    /// The last answer was a no to the length.
    fn nein_zur_laufzeit(c: &Career, i: usize) -> bool { c.negs[i].live.saetze.last().is_some_and(|k| k.starts_with("ui.live.laufzeit") && c.negs[i].text.contains(&c.world.players[c.negs[i].pid].name)) }
    /// Kai 23.12.: five years showed "certain (100 %)" for a boy of 15 who then asked for three, and again after his answer.
    #[test]
    fn laufzeit_zaehlt_in_der_chance() {
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        c.verhandlungstempo = 0;
        c.world.season = 2;
        c.psyche_an();
        let p = c.squad()[3];
        let pl = &mut c.world.players[p];
        pl.age = 15; pl.morale = 60.0; pl.contract_end = 2; pl.wage = 30000.0;
        pl.ps.ch[crate::mensch::LOYAL] = 50.0;
        let i = c.neg_anlegen(p);
        assert_eq!(c.negs[i].years, 3, "the talks open with his wish");
        let grund = crate::inhalt::t("ui.vh.grund.laufzeit");
        let n = &mut c.negs[i];
        n.wage = n.need * 1.5; n.kl.ausstieg = 1; n.years = 5;
        assert_eq!(c.neg_chance(&c.negs[i]), (0.0, Some(grund)));
        c.submit_neg(i);
        assert!(nein_zur_laufzeit(&c, i) && c.negs[i].text.contains('3'), "{}", c.negs[i].text);
        assert_eq!(c.neg_chance(&c.negs[i]), (0.0, Some(grund)), "the same after his answer");
        c.negs[i].years = 3;
        assert_eq!(c.neg_chance(&c.negs[i]), (1.0, None));
        c.submit_neg(i);
        assert_eq!(c.negs[i].stage, 2);
        assert_eq!(c.negs[i].wage, c.negs[i].need * 1.5);
        // two years left: they count towards his three, one more is his wish and five are too many
        c.negs.clear();
        c.world.players[p].contract_end = 4;
        let i = c.neg_anlegen(p);
        let n = &mut c.negs[i];
        n.wage = n.need * 1.5; n.kl.ausstieg = 1;
        assert_eq!((n.years, c.neg_chance(&c.negs[i]).1), (1, None));
        // Kai 27.12.: three on top would tie the boy for five seasons; the window names what he wants
        c.negs[i].years = 3;
        assert_eq!((c.neg_chance(&c.negs[i]).1, c.laufzeit_wunsch_text(&c.negs[i])), (Some(grund), crate::inhalt::t("ui.vh.grund.laufzeit_plus_eins").to_string()));
        c.negs[i].years = 5;
        assert_eq!(c.neg_chance(&c.negs[i]).1, Some(grund));
        // tied for the longest possible time already: the length is no reason to refuse
        c.world.players[p].contract_end = 7;
        assert_eq!(c.neg_chance(&c.negs[i]).1, None);
    }
    /// Kai 23.12.: with a yearly raise in the offer more years looked better and better, then he wanted fewer. The length
    /// with the best chance is never refused for its length, in a renewal and in a first contract, young or old.
    #[test]
    fn beste_laufzeit_wird_nicht_abgelehnt() {
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        c.verhandlungstempo = 0;
        (c.gehalt_plus, c.world.clubs[0].balance) = (1e9, 1e9); // the length decides, not the wage limit
        c.world.season = 2;
        c.psyche_an();
        let eigen = c.squad()[3];
        let frei = (0..c.world.players.len()).find(|&p| c.world.players[p].team > 0 && !c.gehoert_uns(p)).unwrap();
        let alt = c.world.players[frei].team as usize;
        c.world.clubs[alt].squad.retain(|&x| x != frei);
        let grund = Some(crate::inhalt::t("ui.vh.grund.laufzeit"));
        let mut abgelehnt = [0; 2];
        for (art, p) in [(0, eigen), (1, frei)] {
            for alter in [15, 20, 26, 30, 35] {
                for rest in 0..if art == 0 { 6 } else { 1 } {
                    let mut stand = vec![];
                    for jahre in 1..=5u32 {
                        for senden in [false, true] {
                            c.negs.clear();
                            c.world.clubs[c.own].squad.retain(|&x| x != frei);
                            let pl = &mut c.world.players[p];
                            pl.age = alter; pl.morale = 60.0; pl.contract_end = 2 + rest;
                            if art == 1 { pl.team = -1; }
                            let i = c.neg_anlegen(p);
                            assert_eq!((c.negs[i].stage, c.negs[i].renew), (1, art == 0));
                            assert!(c.neg_chance(&c.negs[i]).1 != grund, "the talks open with a length he takes");
                            let n = &mut c.negs[i];
                            n.wage = n.need; n.kl.ausstieg = 1; n.kl.steigerung = 2; n.years = jahre;
                            if !senden { stand.push(c.neg_chance(&c.negs[i])); continue; }
                            let w = c.wunsch_jahre(p, art == 0);
                            c.submit_neg(i);
                            assert_eq!(nein_zur_laufzeit(&c, i), stand[jahre as usize - 1].1 == grund, "{art} {alter} {rest} {jahre}: {}", c.negs[i].text);
                            if nein_zur_laufzeit(&c, i) {
                                abgelehnt[art] += 1;
                                // what he asks for is a length he takes
                                c.negs[i].years = w;
                                assert!(c.neg_chance(&c.negs[i]).1 != grund);
                            }
                        }
                    }
                    let best = stand.iter().map(|x| x.0).fold(0.0, f32::max);
                    assert!(best > 0.0 && stand.iter().all(|x| x.1 != grund || x.0 == 0.0), "{art} {alter} {rest}: {stand:?}");
                }
            }
        }
        assert!(abgelehnt.iter().all(|&n| n > 0), "{abgelehnt:?}");
    }
    /// kai_josecar 28.12.: with a yearly raise in a small contract the adviser asked for the very wage we had offered.
    /// A counter-offer always asks for more than is on the table, and ours for the same terms is a yes.
    #[test]
    fn gegenangebot_ist_mehr_als_unser_gebot() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.verhandlungstempo = 0;
        let (mut gegen, mut ja) = (0, 0);
        for p in c.squad().into_iter().take(12) {
            for lohn in [600.0, 1200.0, 2500.0] {
                for steigerung in [0, 2] {
                    for k in 0..12 {
                        c.negs.clear();
                        c.mensch.neg_sperre.clear();
                        let pl = &mut c.world.players[p];
                        (pl.wage, pl.morale, pl.contract_end, pl.age) = (lohn, 60.0, 2, 26);
                        let i = c.neg_anlegen(p);
                        let n = &mut c.negs[i];
                        n.ph = Some(crate::verhandlung::Phase::neu(lohn * 1.2, "fair", 0.0, 0.0)); // roh
                        (n.wage, n.years, n.kl.steigerung) = (crate::world::round_lohn(lohn * (0.6 + 0.06 * k as f64)), 3, steigerung);
                        c.submit_neg(i);
                        let n = &c.negs[i];
                        if n.stage == 2 { ja += (n.state == NegState::Accepted) as u32; continue; }
                        if n.haken != 0 { continue; }
                        if n.state != NegState::Counter || n.counter == 0.0 { continue; }
                        gegen += 1;
                        assert!(n.counter > n.wage, "{lohn} {steigerung}: {} asked, {} offered: {}", n.counter, n.wage, n.text);
                    }
                }
            }
        }
        assert!(gegen > 50 && ja > 50, "{gegen} {ja}");
    }
    /// The shown chance is the one the answer is decided by: 0 % never, 100 % always, and on average in between.
    #[test]
    fn chance_und_antwort_passen_zusammen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.verhandlungstempo = 0;
        (c.transfer_budget, c.world.clubs[0].balance) = (1e12, 1e12);
        let eigene = c.squad();
        let fremde: Vec<usize> = (0..c.world.players.len()).filter(|&p| c.world.players[p].team > 0 && !c.gehoert_uns(p)).step_by(7).take(300).collect();
        let rahmen = crate::inhalt::t("ui.game.einig_mit_dem_spieler_aber").split("%1").next().unwrap();
        let (mut summe, mut ja, mut offen, mut sicher, mut nie) = (0.0, 0, 0, 0, 0);
        let mut k = 0usize;
        for runde in 0..12usize {
            for &p in eigene.iter().chain(&fremde) {
                k += 1;
                c.negs.clear();
                let i = c.neg_anlegen(p);
                let n = &mut c.negs[i];
                let x = 0.86 + (k * 7 % 20) as f64 * 0.01;
                n.fee = n.ask * x; n.wage = n.need * x;
                if n.renew { n.years = 1 + (k % 5) as u32; }
                n.kl.ausstieg = (k % 2) as u8; n.ton = (k % 3) as u8; n.handlung = (k / 3 % 4) as u8; n.letzt = k % 11 == 0;
                // another round each time, so other dice
                n.ph.as_mut().unwrap().runde = (runde % 6) as u8;
                let (renew, text0) = (n.renew, n.text.clone());
                let (w, grund) = c.neg_chance(&c.negs[i]);
                c.submit_neg(i);
                let n = &c.negs[i];
                assert_ne!(n.text, text0, "an answer came");
                let zusage = if renew { n.state == NegState::Accepted || n.text.starts_with(rahmen) } else { n.stage == 1 };
                if w <= 0.0 { assert!(!zusage, "{} {grund:?}: {}", c.world.players[p].name, n.text); nie += 1; }
                else if w >= 1.0 { assert!(zusage, "{}: {}", c.world.players[p].name, n.text); sicher += 1; }
                else { summe += w; ja += zusage as u32; offen += 1; }
            }
        }
        assert!(offen > 300 && sicher > 100 && nie > 100, "{offen} {sicher} {nie}");
        let (soll, ist) = (summe / offen as f32, ja as f32 / offen as f32);
        eprintln!("soll {soll} ist {ist}, offen {offen} sicher {sicher} nie {nie}");
        assert!((soll - ist).abs() < 0.05, "shown {soll}, answered {ist}");
    }
    /// Kuka205 22.12.: League Two (no tournament id of its own) takes the Championship's look, not the Premier League's.
    #[test]
    fn untere_liga_nimmt_die_naechste_darueber() {
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        let (d1, d2) = ("ENGLAND_D1_LEAGUE", "ENGLAND_D2_LEAGUE"); // roh
        let l = c.league();
        let oben: Vec<usize> = (0..c.world.leagues.len()).filter(|&x| x != l).take(2).collect();
        for x in c.world.leagues.iter_mut() { x.key = format!("X{}", x.name); }
        for (i, k, s) in [(oben[0], d1, 1), (oben[1], d2, 2), (l, "FL_366_LEAGUE", 4)] { c.world.leagues[i].key = k.into(); c.world.leagues[i].stufe = s; } // roh
        c.world.cups.clear();
        let dir = std::env::temp_dir().join(format!("calciom-look-{}", std::process::id())); // roh
        std::fs::create_dir_all(dir.join("content/scoreboards")).unwrap(); // roh
        let mut comp = vec![];
        for (id, k) in [(9u16, d1), (66, d2), (266, "FL_366_LEAGUE")] { // roh
            let mut r = vec![0u8; 36];
            r[3] = 16; r[5] = id as u8; r[7] = (id >> 8) as u8;
            r[8..8 + k.len()].copy_from_slice(k.as_bytes());
            comp.extend(r);
        }
        let mut reg = vec![0u8; 2352 * 2];
        for (i, (id, tid)) in [(9u8, 17u16), (66, 79)].into_iter().enumerate() { reg[2352 * i + 8] = id; reg[2352 * i + 2..2352 * i + 4].copy_from_slice(&tid.to_le_bytes()); }
        std::fs::write(dir.join("Competition.bin"), comp).unwrap(); // roh
        std::fs::write(dir.join("CompetitionRegulation.bin"), reg).unwrap(); // roh
        std::fs::write(dir.join("content/scoreboards/map_competitions.txt"), "17, ENG1\r\n79, ENG2\r\n").unwrap(); // roh
        assert_eq!(c.fl27_turnier(&dir, &dir).unwrap(), (Some(79), Some(266)));
        // evoweb 27.12.: an Asia tour came with the FA Cup's look. Friendlies and tours have none, and the old file goes
        let mut comp = std::fs::read(dir.join("Competition.bin")).unwrap(); // roh
        let mut r = vec![0u8; 36];
        (r[3], r[5]) = (16, 39);
        r[8..19].copy_from_slice(b"ENGLAND_CUP"); // roh
        comp.extend(r);
        std::fs::write(dir.join("Competition.bin"), comp).unwrap(); // roh
        let mut reg = std::fs::read(dir.join("CompetitionRegulation.bin")).unwrap(); // roh
        let mut r = vec![0u8; 2352];
        (r[8], r[2]) = (39, 50);
        reg.extend(r);
        std::fs::write(dir.join("CompetitionRegulation.bin"), reg).unwrap(); // roh
        std::fs::write(dir.join("content/scoreboards/map_competitions.txt"), "17, ENG1\r\n50, FACUP\r\n79, ENG2\r\n").unwrap(); // roh
        let (h, day) = (c.own, c.world.day);
        let a = (0..c.world.clubs.len()).find(|&x| x != h && c.world.clubs[x].league == l).unwrap();
        for (kind, key, soll) in [(0u8, "ENGLAND_CUP", Some(50u16)), (6, "tour:asia", None), (6, "", None), (6, "tour:audi_cup", None)] { // roh
            c.world.cups = vec![crate::cups::Cup { name: "X".into(), key: key.into(), kind, country: "England".into(), teams: vec![h, a], stage: 0, alive: vec![], winner: None, days: vec![], lauf: None, fx: vec![crate::cups::CupFx { f: Fixture { day, h, a, hg: -1, ag: -1, zeit: 900 }, stage: 20, leg: 0, neutral: false, pens: None, et: false, remis: 0 }] }]; // roh
            assert_eq!(c.fl27_turnier(&dir, &dir).unwrap().0, soll, "{kind} {key}");
            fl27::vorgaben_schreiben(&dir, Some(17), None, None, None).unwrap();
            fl27::vorgaben_schreiben(&dir, c.fl27_turnier(&dir, &dir).unwrap().0, None, None, None).unwrap();
            assert_eq!(dir.join("flw/wettbewerb.txt").exists(), soll.is_some(), "{kind} {key}"); // roh
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn saisonwechsel_schreibt_staerke() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        // the built-in world has no abilities: give the squad some, so the weekly development runs
        for p in c.squad() { let pl = &mut c.world.players[p]; pl.attrs = vec![pl.ovr.clamp(45.0, 90.0).round(); 25]; pl.ovr = crate::pesdb::ovr(&pl.attrs, crate::pesdb::pos_index(&pl.pos)).clamp(30.0, 99.0); }
        for _ in 0..22 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.ultimatum = None; c.end_day().unwrap(); }
        let fremd = (0..c.world.players.len()).find(|&p| c.world.players[p].team > 0 && c.world.players[p].team != c.own as i32 && c.world.players[p].youth == 0).unwrap();
        let ovr = c.world.players[fremd].ovr;
        c.inbox.clear();
        c.world.day = date::SEASON_DAYS - 1;
        c.season_end();
        let st = &c.world.players[fremd].profil.staerke;
        assert!(st.len() == 1 && st[0].0 == 0 && (st[0].1 as f32 - ovr).abs() <= 1.0, "Stärke am Saisonende auch für fremde Spieler: {st:?} bei {ovr}");
        assert!(c.squad().iter().all(|&p| c.world.players[p].profil.staerke.len() == 1), "jeder eigene Spieler");
        assert_eq!(c.inbox.iter().filter(|m| m.title == crate::inhalt::t("ui.wv.rb.titel")).count(), 1, "Saisonrückblick der Entwicklung");
        let rb = c.inbox.iter().find(|m| m.title == crate::inhalt::t("ui.wv.rb.titel")).unwrap();
        assert!(rb.body.lines().last().is_some_and(|z| z.starts_with(crate::inhalt::t("ui.wv.rb.zahlen").split(':').next().unwrap())), "Sprünge und dauerhafte +1 am Ende: {}", rb.body);
        let mut pr = crate::world::Profil::default();
        for s in 0..30 { pr.staerke_merken(s, 70.0 + s as f32 * 0.4, 71.0); }
        assert_eq!(pr.staerke.len(), 25);
        assert_eq!(pr.staerke[0], (5, 72, 71));
    }
    #[test]
    fn two_seasons() {
        let w = World::load(include_str!("../assets/world.json"), 3);
        let own = w.clubs.iter().position(|c| c.name.contains("Sunderland")).unwrap_or(5);
        let mut c = Career::new(w, own, "Test");
        let mut matches = 0;
        let mut cup_games = 0;
        // goals only at the first club: after a sacking the test coach may land at a club far above its league
        let (mut goals, mut erste) = (0u32, 0);
        for _ in 0..(2 * date::SEASON_DAYS + 5) {
            if c.today_match().is_some() {
                if matches!(c.today_match(), Some((Wo::Pokal(_), _))) { cup_games += 1; }
                let r = c.prepare_match(None);
                if c.own == own { goals += (r.hg + r.ag) as u32; erste += 1; }
                c.apply_own_match(r);
                matches += 1;
                c.answer_press(Some(1));
            }
            // a few user actions on the way: buy a free agent, answer decisions
            if c.world.day == 36 && c.world.season == 0 {
                if let Some(p) = (0..c.world.players.len()).find(|&p| c.world.players[p].team >= 0 && c.world.players[p].team != c.own as i32 && c.world.players[p].ovr < 70.0 && c.verkauf_gesperrt(p).is_none()) {
                    let i = c.open_neg(p).unwrap();
                    c.negs[i].fee = c.negs[i].ask;
                    c.submit_neg(i);
                }
            }
            assert!(!c.own_fixtures().iter().any(|x| x.1.hg < 0 && x.1.day < c.world.day), "day {}: an own match left behind", c.world.day);
            if let Some(i) = c.negs.iter().position(|n| n.state == NegState::Counter && n.stage == 1) { c.negs[i].wage = c.negs[i].need * 1.1; c.submit_neg(i); }
            for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done && matches!(c.inbox[i].action, Action::Complaint { .. } | Action::Graduate { .. }) { c.answer(i, true, 0); } }
            if c.fired { let j = c.inbox.iter().position(|m| matches!(m.action, Action::JobOffer { .. }) && !m.done); if let Some(j) = j { c.answer(j, true, 0); } }
            // a new club may play on the day the job starts
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            // cup ties against amateur clubs are simulated with the cup (pokalregeln.rs), not played as own matches
            cup_games += c.world.cups.iter().flat_map(|k| k.fx.iter()).filter(|x| x.f.day == c.world.day && (x.f.h == c.own || x.f.a == c.own) && (c.world.ist_amateur(x.f.h) || c.world.ist_amateur(x.f.a))).count();
            c.end_day().unwrap_or_else(|e| panic!("{e}"));
        }
        assert_eq!(c.world.season, 2);
        assert!(cup_games >= 1, "das eigene Team hat kein Pokalspiel gespielt");
        let mut ids: Vec<u32> = c.world.players.iter().map(|p| p.id).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n, "doppelte Spieler-Kennungen");
        // the test coach decides carelessly and gets sacked now and then: gaps between jobs cost matches
        assert!(matches >= 50, "{matches} {:?}", c.history);
        let per = goals as f32 / erste as f32;
        assert!(per > 1.5 && per < 4.5, "{per}");
        // all leagues finished a full season: every team played 2(n-1) matches in season 2? fresh fixtures exist
        for l in &c.world.leagues { assert!(!l.fixtures.is_empty()); }
        let json = serde_json::to_string(&c).unwrap();
        let back: Career = serde_json::from_str(&json).unwrap();
        assert_eq!(back.world.day, c.world.day);
        eprintln!("matches {matches}, goals/match {per:.2}, own league {}, rank {}, history {:?}", c.world.leagues[c.league()].name, c.world.rank_of(c.own), c.history);
    }
}

#[cfg(test)]
mod calib {
    use super::*;
    #[test]
    fn season_calibration() {
        let w = World::load(include_str!("../assets/world.json"), 11);
        let mut c = Career::new(w, 0, "Test");
        for _ in 0..303 {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            // the statistics need the leagues, not the job: a sacking (a run of bad luck in the demo world) ends the loop
            if c.end_day().is_err() { break; }
        }
        for detail in 0..3u8 {
            let (mut n, mut g, mut hw, mut d) = (0f32, 0f32, 0f32, 0f32);
            for l in c.world.leagues.iter().filter(|l| l.detail == detail) {
                for f in l.fixtures.iter().filter(|f| f.hg >= 0) { n += 1.0; g += (f.hg + f.ag) as f32; if f.hg > f.ag { hw += 1.0 } else if f.hg == f.ag { d += 1.0 } }
            }
            eprintln!("detail {detail}: {n} games, goals {:.2}, home {:.2}, draw {:.2}", g / n, hw / n, d / n);
        }
        let l = c.league();
        let t = c.world.table(l);
        eprintln!("champion {} {} pts", c.world.clubs[t[0].club].name, t[0].pts);
    }
}

#[cfg(test)]
mod fl27_karriere {
    use super::*;
    /// Career side of the FL27 link on a temporary career folder (reads the real world database only).
    #[test]
    fn vorbereiten_und_uebernehmen() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let src = fl27::welt_ordner(&fl27::sider()).join("common/etc/pesdb");
        if !fl27::echte_welt(&src) { return; }
        let tmp = std::env::temp_dir().join(format!("calciom-fl27-{}", std::process::id()));
        std::env::set_var("HOME", &tmp);
        let w = World::load(include_str!("../assets/world.json"), 5);
        let own = w.clubs.iter().position(|c| c.id == 396).unwrap();
        let mut c = Career::new(w, own, "Test");
        let pesdb = c.karriere_dir().join("original").join(fl27::WELT_ROOT).join("common/etc/pesdb");
        std::fs::create_dir_all(&pesdb).unwrap();
        for e in std::fs::read_dir(&src).unwrap() { let e = e.unwrap(); std::fs::copy(e.path(), pesdb.join(e.file_name())).unwrap(); }
        // a transfer in the career: a Bournemouth player moves to Sunderland
        let bou = c.world.clubs.iter().position(|x| x.id == 4071).unwrap();
        let p = c.world.clubs[bou].squad[0];
        c.world.clubs[bou].squad.retain(|&x| x != p);
        c.world.clubs[own].squad.push(p);
        c.world.players[p].team = own as i32;
        while c.today_match().is_none() { c.end_day().unwrap(); }
        c.co_lineup = false;
        c.bank = vec![p];
        let t = c.fl27_vorbereiten().unwrap();
        assert!(t.contains("Wechsel"), "{t}"); // the AI clubs also trade in the window up to match day
        let (_, a) = fl27::asg_laden(&fl27::karriere_pesdb(&c.karriere_dir())).unwrap();
        let mine: Vec<&fl27::Asg> = a.iter().filter(|x| x.team == 396).collect();
        let keeper = mine.iter().find(|x| x.platz() == 0).unwrap();
        assert_eq!(keeper.pid, c.world.players[c.current_xi()[0].1].id);
        assert!(mine.iter().any(|x| x.pid == c.world.players[p].id));
        // Kai 20.12.: only the eleven and the bench in FL27's squad, no reserve to pick there
        let xi: Vec<usize> = c.current_xi().iter().map(|x| x.1).collect();
        let dabei: Vec<u32> = xi.iter().copied().chain(c.bank_fuer(&xi)).map(|q| c.world.players[q].id).collect();
        assert!(mine.iter().all(|x| dabei.contains(&x.pid)), "{} in FL27, {} on the sheet", mine.len(), dabei.len());
        // the reader saw the match: build its state from both starting elevens
        let l = c.league();
        let f = c.fixture(c.today_match().unwrap());
        let known: std::collections::HashSet<u32> = crate::pesdb::PlayerBin::load(&fl27::karriere_pesdb(&c.karriere_dir()).join("Player.bin")).unwrap().index.keys().copied().collect();
        let side = |club: usize, k: u32| -> Vec<fl27::Spieler> {
            c.fl27_order(club, &known).into_iter().take(11).enumerate().map(|(i, pid)| {
                let mut w = vec![(fl27::PASS, [3, 3, 3, 3, 3, 3, 0, 0, 0]), (fl27::PASS_OK, [2, 2, 2, 2, 2, 2, 0, 0, 0])];
                if i == 10 { w.push((fl27::GOAL, [0, k, 0, 0, 0, 0, 0, 0, 0])); }
                fl27::Spieler { platz: i as u8, pid, w }
            }).collect()
        };
        let st = fl27::Stand { s: [side(f.h, 2), side(f.a, 1)] };
        let _ = &known;
        let d = fl27::doc(&st, "test-1".into(), c.world.clubs[f.h].id, c.world.clubs[f.a].id, &Default::default(), None);
        let before = c.world.table(l).iter().find(|r| r.club == own).unwrap().p;
        c.apply_fl27(&d, None).unwrap();
        let r = c.last_result.clone().unwrap();
        assert_eq!((r.hg, r.ag), (2, 1));
        assert_eq!(r.ratings.len(), 22);
        assert_eq!(c.world.table(l).iter().find(|r| r.club == own).unwrap().p, before + 1);
        assert!(c.apply_fl27(&d, None).is_err());
        assert!(c.karriere_dir().join("spiele/test-1.json").exists());
        let _ = std::fs::remove_dir_all(&tmp);
    }
    /// Promotion and relegation reach the career's CompetitionEntry.bin (Discord edwinsyah 22.12.): three season changes
    /// on the real worlds, no club ends in two leagues, and the leagues left out are printed.
    #[test]
    fn ligen_nach_saisonwechsel() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let vorher = std::env::var("CALCIOM_KARRIEREN").ok(); // put back: later tests look for their packs there
        for name in ["_FL26MyWorld", "_FL26-27-Def"] {
            let src = fl27::sider().join("livecpk").join(name).join("common/etc/pesdb");
            if !fl27::echte_welt(&src) { return; }
            let tmp = std::env::temp_dir().join(format!("calciom-ligen{name}-{}", std::process::id()));
            std::env::set_var("CALCIOM_KARRIEREN", tmp.join("karrieren"));
            let w = World::from_pesdb(&src, 7).unwrap();
            let own = w.clubs.iter().position(|c| c.id == 1909).unwrap(); // Swansea
            let mut c = Career::new(w, own, "Test");
            c.fl27_welt = src.ancestors().nth(3).unwrap().display().to_string();
            let orig = c.karriere_dir().join("original").join(name).join("common/etc/pesdb");
            std::fs::create_dir_all(&orig).unwrap();
            for e in std::fs::read_dir(&src).unwrap() { let e = e.unwrap(); std::fs::copy(e.path(), orig.join(e.file_name())).unwrap(); }
            let pesdb = fl27::karriere_pesdb(&c.karriere_dir());
            let (_, d) = c.fl27_schreiben().unwrap();
            assert!(!d.contains(&"CompetitionEntry.bin"), "nothing to change at the career's start");
            let vor = fl27::pesdb_datei(&pesdb, "CompetitionEntry.bin").unwrap();
            for saison in 0..3 {
                // Swansea on top of the Championship: every other table as it stands
                let mut t: Vec<Vec<Row>> = (0..c.world.leagues.len()).map(|l| c.world.table(l)).collect();
                for x in t.iter_mut() { let k = x.len().max(1); x.rotate_left(saison * 5 % k); }
                let l = c.league();
                if saison == 0 { let i = t[l].iter().position(|r| r.club == own).unwrap(); let r = t[l].remove(i); t[l].insert(0, r); }
                c.world.saisonwechsel(&t);
                let (_, d) = c.fl27_schreiben().unwrap();
                assert!(d.contains(&"CompetitionEntry.bin"));
                let nach = fl27::pesdb_datei(&pesdb, "CompetitionEntry.bin").unwrap();
                assert!(vor.len() == nach.len() && vor.chunks_exact(12).zip(nach.chunks_exact(12)).all(|(a, b)| a[4..] == b[4..]));
                let mut liga: std::collections::HashMap<u32, Vec<&str>> = Default::default();
                let id = |r: &[u8]| r[8] as u16 | (r[11] as u16) << 8;
                for lg in &c.world.leagues {
                    let saetze: Vec<u32> = nach.chunks_exact(12).filter(|r| Some(&id(r)) == c.world.cids.get(&lg.key)).map(|r| u32::from_le_bytes(r[..4].try_into().unwrap())).collect();
                    for &t in &saetze { liga.entry(t).or_default().push(&lg.name); }
                    let falsch = lg.teams.iter().filter(|&&t| !saetze.contains(&c.world.clubs[t].id)).count();
                    if falsch > 0 || saetze.len() != lg.teams.len() { eprintln!("{name} Saison {saison} {}: {} Klubs, {} Sätze, {falsch} nicht eingetragen", lg.name, lg.teams.len(), saetze.len()); }
                }
                assert!(liga.values().all(|v| v.len() == 1), "{:?}", liga.iter().find(|x| x.1.len() > 1));
                let cups = |b: &[u8]| -> Vec<Vec<u8>> { b.chunks_exact(12).filter(|r| !c.world.leagues.iter().any(|l| c.world.cids.get(&l.key) == Some(&id(r)))).map(|r| r.to_vec()).collect() };
                assert_eq!(cups(&vor), cups(&nach), "cups and Europe untouched");
                let pl: Vec<u16> = nach.chunks_exact(12).filter(|r| u32::from_le_bytes(r[..4].try_into().unwrap()) == 1909).map(|r| id(r)).filter(|i| c.world.leagues.iter().any(|l| c.world.cids.get(&l.key) == Some(i))).collect();
                assert_eq!(pl, vec![c.world.cids[&c.world.leagues[c.league()].key]], "Swansea's record names the league it plays in");
                if saison == 0 { assert_eq!(pl, [9], "Swansea in the Premier League"); }
                let (_, d) = c.fl27_schreiben().unwrap();
                assert!(!d.contains(&"CompetitionEntry.bin"), "a second write changes nothing");
            }
            let _ = std::fs::remove_dir_all(&tmp);
        }
        match vorher { Some(v) => std::env::set_var("CALCIOM_KARRIEREN", v), None => std::env::remove_var("CALCIOM_KARRIEREN") }
    }
    /// edwinsyah 23.12.: 9 substitutes for us, 12 for the other side. On match day both squads in FL27 are the eleven and
    /// the competition's bench: home and away, league, national cup, Europe and a sandbox match; the next write brings
    /// everybody back with number and set-piece flags.
    #[test]
    fn gegner_bank_wie_erlaubt() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let src = fl27::welt_ordner(&fl27::sider()).join("common/etc/pesdb");
        if !fl27::echte_welt(&src) { return; }
        let vorher = std::env::var("CALCIOM_KARRIEREN").ok();
        let tmp = std::env::temp_dir().join(format!("calciom-gegnerbank-{}", std::process::id()));
        std::env::set_var("CALCIOM_KARRIEREN", tmp.join("karrieren"));
        let w = World::from_pesdb(&src, 7).unwrap();
        let liga = |k: &str| w.leagues.iter().position(|l| l.key == k).unwrap();
        let (pl, sa) = (liga("ENGLAND_D1_LEAGUE"), liga("ITALY_D1_LEAGUE"));
        let own = w.leagues[pl].teams.iter().copied().find(|&t| w.clubs[t].id != 396).unwrap();
        let mut c = Career::new(w, own, "Test");
        let orig = c.karriere_dir().join("original").join(fl27::WELT_ROOT).join("common/etc/pesdb");
        std::fs::create_dir_all(&orig).unwrap();
        for e in std::fs::read_dir(&src).unwrap() { let e = e.unwrap(); std::fs::copy(e.path(), orig.join(e.file_name())).unwrap(); }
        assert!(c.today_match().is_none());
        let pesdb = fl27::karriere_pesdb(&c.karriere_dir());
        let kader = |c: &Career, k: usize| -> Vec<(u32, u32, u32)> {
            let mut v: Vec<_> = fl27::asg_laden(&pesdb).unwrap().1.iter().filter(|x| x.team == c.world.clubs[k].id).map(|x| (x.pid, x.nummer(), x.k >> 16 & 0x1f)).collect();
            v.sort();
            v
        };
        c.fl27_schreiben().unwrap();
        let tag = c.world.day;
        let (hf, af) = { let f = &c.world.leagues[pl].fixtures; (f.iter().position(|f| f.h == own).unwrap(), f.iter().position(|f| f.a == own).unwrap()) };
        let sf = c.world.leagues[sa].fixtures.iter().position(|f| f.hg < 0).unwrap();
        let geg = c.world.leagues[pl].fixtures[hf].a;
        let cup = |c: &Career, kind: u8| c.world.cups.iter().position(|x| x.kind == kind && (kind != 0 || x.key.contains("ENGLAND"))).unwrap();
        let (pokal, cl) = (cup(&c, 0), cup(&c, 1));
        for (name, wo, i, bank) in [("PL home", Wo::Liga(pl), hf, 9), ("PL away", Wo::Liga(pl), af, 9), ("cup", Wo::Pokal(pokal), 0, 9), ("Europe", Wo::Pokal(cl), 0, 12), ("sandbox Serie A", Wo::Liga(sa), sf, 15), ("PL with 15", Wo::Liga(pl), hf, 15)] {
            if name == "PL with 15" {
                let (land, stufe) = (c.world.regel_land(pl).unwrap().name.clone(), c.world.regel_liga(pl).unwrap().stufe);
                let mut d = (*c.world.ligaregeln).clone();
                d.land.iter_mut().find(|x| x.name == land).unwrap().liga.iter_mut().find(|g| g.stufe == stufe).unwrap().wechsel.bank = Some(bank);
                c.world.ligaregeln = std::sync::Arc::new(d);
            }
            let mut f = c.world.leagues[pl].fixtures[hf];
            f.day = tag;
            let (i, alt) = match wo {
                Wo::Pokal(ci) => { c.world.cups[ci].fx.push(crate::cups::CupFx { f, stage: 20, leg: 0, neutral: false, pens: None, et: false, remis: 0 }); (c.world.cups[ci].fx.len() - 1, 0) }
                Wo::Liga(l) if l == pl => (i, std::mem::replace(&mut c.world.leagues[l].fixtures[i].day, tag)),
                _ => { c.sandbox_aktiv = Some((wo, i)); (i, 0) }
            };
            let f = c.fixture((wo, i));
            let gegner: Vec<usize> = [f.h, f.a].into_iter().filter(|&k| k != own).collect();
            let vor: Vec<_> = gegner.iter().map(|&k| kader(&c, k)).collect();
            // the opponent's best reserve is injured, the next one off the league list
            let xi: Vec<usize> = c.gegner_elf(gegner[0]).iter().map(|x| x.1).collect();
            let bester = c.gegner_bank(gegner[0], &xi).into_iter().filter(|&p| c.world.players[p].pos != "GK").take(2).collect::<Vec<_>>();
            c.world.players[bester[0]].inj = 10;
            let gemeldet = c.world.nicht_gemeldet.insert(bester[1], gegner[0]);
            assert_eq!(c.wechsel_regel().bank, bank, "{name}");
            let bank = bank.min(12); // FL27 shows no more
            c.fl27_schreiben().unwrap();
            for k in [f.h, f.a] {
                let ist = kader(&c, k);
                let frei = c.world.clubs[k].squad.iter().filter(|&&p| c.world.players[p].youth == 0 && c.world.verfuegbar(p)).count();
                eprintln!("{name}: {} {} of {frei} fit in FL27", c.world.clubs[k].name, ist.len()); // roh
                assert!(ist.len() <= 11 + bank as usize && (ist.len() == 11 + bank as usize || ist.len() + 1 >= frei), "{name}: {} has {} of {frei}", c.world.clubs[k].name, ist.len());
                let tw = c.world.clubs[k].squad.iter().filter(|&&p| c.world.players[p].pos == "GK" && ist.iter().any(|x| x.0 == c.world.players[p].id)).count();
                assert!(tw >= 2, "{name}: a substitute keeper");
            }
            let da = |p: usize| kader(&c, gegner[0]).iter().any(|x| x.0 == c.world.players[p].id);
            assert!(!da(bester[0]), "{name}: injured");
            assert_eq!(da(bester[1]), matches!(wo, Wo::Pokal(_)), "{name}: off the league list, free in the cup");
            // the day after: everybody is back
            c.world.players[bester[0]].inj = 0;
            if gemeldet.is_none() { c.world.nicht_gemeldet.remove(&bester[1]); }
            match wo { Wo::Pokal(ci) => { c.world.cups[ci].fx.pop(); } Wo::Liga(l) if l == pl => c.world.leagues[l].fixtures[i].day = alt, _ => c.sandbox_aktiv = None }
            c.fl27_schreiben().unwrap();
            for (k, v) in gegner.iter().zip(vor) { assert_eq!(kader(&c, *k), v, "{name}: {} unchanged", c.world.clubs[*k].name); }
        }
        // a set-piece taker who sat out as a reserve is the taker again
        let (_, mut a) = fl27::asg_laden(&pesdb).unwrap();
        let gid = c.world.clubs[geg].id;
        let t = *a.iter().find(|x| x.team == gid && x.k >> 16 & 0x1f != 0).unwrap();
        fl27::transfer(&mut a, t.pid, gid, 0, 0).unwrap();
        let ohne = a.clone();
        fl27::transfer(&mut a, t.pid, 0, gid, t.nummer()).unwrap();
        fl27::schuetzen_zurueck(&mut a, &ohne, &orig);
        assert_eq!(a.last().map(|x| (x.pid, x.k >> 16 & 0x1f)), Some((t.pid, t.k >> 16 & 0x1f)));
        let _ = std::fs::remove_dir_all(&tmp);
        match vorher { Some(v) => std::env::set_var("CALCIOM_KARRIEREN", v), None => std::env::remove_var("CALCIOM_KARRIEREN") }
    }
    /// Discord 25.12.: Leeds in a 5-3-2 had Cherki as third centre-back (45) and Rodon (78) on the bench. The eleven read
    /// back from FL27's files, a cup match and the league, with a back five and a back three: real centre-backs at the back.
    #[test]
    fn gegner_dreierkette_mit_innenverteidigern() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let src = fl27::welt_ordner(&fl27::sider()).join("common/etc/pesdb");
        if !fl27::echte_welt(&src) { return; }
        let vorher = std::env::var("CALCIOM_KARRIEREN").ok();
        let tmp = std::env::temp_dir().join(format!("calciom-dreierkette-{}", std::process::id()));
        std::env::set_var("CALCIOM_KARRIEREN", tmp.join("karrieren"));
        let w = World::from_pesdb(&src, 7).unwrap();
        let pl = w.leagues.iter().position(|l| l.key == "ENGLAND_D1_LEAGUE").unwrap();
        let leeds = w.leagues[pl].teams.iter().copied().find(|&t| w.clubs[t].id == 104).unwrap();
        let own = w.leagues[pl].teams.iter().copied().find(|&t| t != leeds && w.clubs[t].id != 396).unwrap();
        let mut c = Career::new(w, own, "Test");
        let orig = c.karriere_dir().join("original").join(fl27::WELT_ROOT).join("common/etc/pesdb");
        std::fs::create_dir_all(&orig).unwrap();
        for e in std::fs::read_dir(&src).unwrap() { let e = e.unwrap(); std::fs::copy(e.path(), orig.join(e.file_name())).unwrap(); }
        let pesdb = fl27::karriere_pesdb(&c.karriere_dir());
        // the best attacking midfielder of another club, stronger than anyone at Leeds, and four fit centre-backs there
        let iv: Vec<usize> = { let mut v: Vec<usize> = c.world.clubs[leeds].squad.iter().copied().filter(|&p| c.world.players[p].pos != "GK").collect(); v.sort_by(|a, b| (c.world.players[*b].pos == "CB").cmp(&(c.world.players[*a].pos == "CB")).then(c.world.players[*b].ovr.total_cmp(&c.world.players[*a].ovr))); v.truncate(4); v };
        for &p in &iv { let x = &mut c.world.players[p]; (x.pos, x.ovr, x.inj) = ("CB".into(), 78.0, 0); x.pp = vec![0; 13]; x.pp[1] = 2; }
        let zehner = (0..c.world.players.len()).filter(|&p| { let x = &c.world.players[p]; x.pos == "AMF" && x.team >= 0 && ![own, leeds].contains(&(x.team as usize)) }).max_by(|a, b| c.world.players[*a].ovr.total_cmp(&c.world.players[*b].ovr)).unwrap();
        let von = c.world.players[zehner].team as usize;
        c.world.clubs[von].squad.retain(|&x| x != zehner);
        c.world.clubs[leeds].squad.push(zehner);
        { let x = &mut c.world.players[zehner]; (x.team, x.inj) = (leeds as i32, 0); }
        let fuenf = vec![(0u8, 3u8, 52u8), (3, 12, 89), (1, 9, 70), (1, 9, 52), (1, 9, 34), (2, 12, 15), (4, 18, 52), (5, 24, 72), (8, 28, 32), (12, 43, 64), (12, 43, 40)];
        let drei = vec![(0u8, 3u8, 52u8), (1, 9, 70), (1, 9, 52), (1, 9, 34), (7, 25, 88), (6, 25, 16), (4, 20, 64), (4, 20, 40), (8, 30, 72), (8, 30, 32), (12, 43, 52)];
        let (cup, tag) = (c.world.cups.iter().position(|x| x.kind == 0 && x.key.contains("ENGLAND")).unwrap(), c.world.day);
        let hin = c.world.leagues[pl].fixtures.iter().position(|f| f.h == own && f.a == leeds).unwrap();
        for (name, f, pokal) in [("5-3-2, cup", &fuenf, true), ("3-4-2-1, league", &drei, false)] {
            let t = c.world.clubs[leeds].trainer.get_or_insert_with(Default::default);
            (t.formation, t.ausweich) = (f.clone(), vec![]);
            let mut fx = c.world.leagues[pl].fixtures[hin];
            fx.day = tag;
            let alt = c.world.leagues[pl].fixtures[hin].day;
            if pokal { c.world.cups[cup].fx.push(crate::cups::CupFx { f: fx, stage: 20, leg: 0, neutral: false, pens: None, et: false, remis: 0 }); } else { c.world.leagues[pl].fixtures[hin].day = tag; }
            assert!(c.today_match().is_some());
            c.fl27_schreiben().unwrap();
            let codes = fl27::formation_codes(&pesdb, 104).unwrap();
            let asg = fl27::asg_laden(&pesdb).unwrap().1;
            let auf = |i: usize| { let id = asg.iter().find(|x| x.team == 104 && x.platz() as usize == i).unwrap().pid; c.world.players.iter().find(|p| p.id == id).unwrap() };
            let elf: Vec<(u8, &Player)> = codes.iter().enumerate().map(|(i, &k)| (k, auf(i))).collect();
            let zeile: Vec<String> = elf.iter().map(|(k, p)| format!("{}={} {} {:.0}", crate::pesdb::POS[*k as usize], p.name, p.pos, p.ovr)).collect();
            eprintln!("{name}: {zeile:?}"); // roh
            assert_eq!(codes.iter().filter(|&&k| k == 1).count(), 3, "{name}");
            assert!(elf.iter().filter(|x| x.0 == 1).all(|x| x.1.pos == "CB"), "{name}: {zeile:?}");
            assert!(elf.iter().any(|x| x.1.id == c.world.players[zehner].id && x.0 == 8), "{name}: the ten on his own place: {zeile:?}");
            if pokal { c.world.cups[cup].fx.pop(); } else { c.world.leagues[pl].fixtures[hin].day = alt; }
        }
        // the coach is gone (an interim one has no formation): the world's own replaces the back three he left in the file
        c.world.clubs[leeds].trainer = None;
        c.fl27_welt = orig.ancestors().nth(3).unwrap().display().to_string();
        c.world.leagues[pl].fixtures[hin].day = tag;
        let eigene: Vec<u8> = fl27::formation_satz(&orig, 104, 0).unwrap().iter().map(|x| x.0).collect();
        assert_ne!(fl27::formation_codes(&pesdb, 104).unwrap(), eigene);
        c.fl27_schreiben().unwrap();
        let mut ist = fl27::formation_codes(&pesdb, 104).unwrap();
        let mut soll = eigene;
        (ist.sort(), soll.sort());
        assert_eq!(ist, soll);
        let _ = std::fs::remove_dir_all(&tmp);
        match vorher { Some(v) => std::env::set_var("CALCIOM_KARRIEREN", v), None => std::env::remove_var("CALCIOM_KARRIEREN") }
    }
    /// „Match in FL27 starten“ writes the form bonus right before the start for both teams (step `vorbereiten`, live or not,
    /// goes through `fl27_schreiben`): after it the career's Player.bin holds, for a home and an away player, the true
    /// abilities moved by the bonus of their form arrow — +3 and −3 here — and the career keeps the true values.
    #[test]
    fn zuschlag_direkt_vor_dem_start_fuer_beide() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let src = fl27::welt_ordner(&fl27::sider()).join("common/etc/pesdb");
        if !fl27::echte_welt(&src) { return; }
        let tmp = std::env::temp_dir().join(format!("calciom-zuschlag-{}", std::process::id()));
        std::env::set_var("HOME", &tmp);
        let w = World::from_pesdb(&src, 7).unwrap();
        let own = w.leagues[0].teams[0];
        let mut c = Career::new(w, own, "Test");
        // the points off for a new signing in the eleven have a test of their own (abzug_in_fl27_und_wieder_weg)
        c.set_feature("eingespielt", false); // roh
        let pesdb = c.karriere_dir().join("original").join(fl27::WELT_ROOT).join("common/etc/pesdb");
        std::fs::create_dir_all(&pesdb).unwrap();
        for e in std::fs::read_dir(&src).unwrap() { let e = e.unwrap(); std::fs::copy(e.path(), pesdb.join(e.file_name())).unwrap(); }
        while c.today_match().is_none() { c.end_day().unwrap(); }
        let f = c.fixture(c.today_match().unwrap());
        let erster = |club: usize| c.world.clubs[club].squad.iter().copied().find(|&p| c.world.players[p].attrs.len() == 25).unwrap();
        let (ph, pa) = (erster(f.h), erster(f.a));
        c.world.players[ph].form = 5.0;
        c.world.players[pa].form = -5.0;
        let echt: Vec<Vec<f32>> = [ph, pa].iter().map(|&p| c.world.players[p].attrs.clone()).collect();
        c.fl27_vorbereiten().unwrap();
        let pb = crate::pesdb::PlayerBin::load(&fl27::karriere_pesdb(&c.karriere_dir()).join("Player.bin")).unwrap();
        for (k, (p, z)) in [(ph, 3.0f32), (pa, -3.0f32)].into_iter().enumerate() {
            let pl = &c.world.players[p];
            assert_eq!(crate::world::form_zuschlag(pl), z);
            let geschrieben: Vec<f32> = pb.attrs(pb.index[&pl.id]).iter().map(|&x| x as f32).collect();
            let soll: Vec<f32> = crate::world::attrs_mit_zuschlag(pl).iter().map(|x| x.round().clamp(40.0, 99.0)).collect();
            assert_eq!(geschrieben, soll, "Spieler {} (Mannschaft {}) mit Zuschlag {z}", pl.name, if k == 0 { "Heim" } else { "Gast" });
            let pos = crate::pesdb::pos_index(&pl.pos);
            let d = crate::pesdb::ovr(&geschrieben, pos) - crate::pesdb::ovr(&echt[k], pos);
            assert!((d - z).abs() < 1.0, "Gesamtwert im Spiel = Stärke {z:+}: {d:.2}");
            assert_eq!(pl.attrs, echt[k], "die Karriere behält die echten Werte");
        }
        // what CalcioM shows is FL27's calculation on the record as written: every player of both clubs, all positions
        // (user report 22.12.: a card said 77, FL27 73)
        let mut n = 0;
        for &p in c.world.clubs[f.h].squad.iter().chain(&c.world.clubs[f.a].squad) {
            let pl = &c.world.players[p];
            let (Some(&i), 25) = (pb.index.get(&pl.id), pl.attrs.len()) else { continue };
            let a: Vec<f32> = pb.attrs(i).iter().map(|&x| x as f32).collect();
            for (k, pos) in crate::pesdb::POS.iter().enumerate() {
                let spiel = crate::pesdb::fl27_gesamt(&a, pb.koerper(i)[4] - 1, pb.position(i), &pb.positions(i), k as u8) as f32;
                assert_eq!(crate::wertung::im_spiel(pl, pos), Some(spiel), "{} auf {pos}", pl.name);
                n += 1;
            }
        }
        assert!(n >= 13 * 36, "{n}");
        eprintln!("Anzeige = geschriebene Werte: {n} Paare aus Spieler und Position"); // roh
        eprintln!("Zuschlag vor dem Start geprüft: {} und {}", c.world.players[ph].name, c.world.players[pa].name);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}

#[cfg(test)]
mod paket1 {
    /// Inbox load over 60 days on the real world: counts per title (run with --ignored --nocapture).
    #[test]
    #[ignore]
    fn posteingang_last() {
        let d = crate::fl27::sider().join("livecpk/_FL26-27-Def/common/etc/pesdb");
        if !crate::fl27::echte_welt(&d) { return; }
        let w = World::from_pesdb(&d, 7).unwrap();
        let own = w.clubs.iter().position(|c| c.id == 396).unwrap();
        let mut c = Career::new(w, own, "Test");
        c.drama = std::env::var("CALCIOM_DRAMA").ok().and_then(|x| x.parse().ok()).unwrap_or(0); // roh
        for _ in 0..60 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.ultimatum = None; c.end_day().unwrap(); }
        let mut z: std::collections::HashMap<String, usize> = Default::default();
        for m in &c.inbox { *z.entry(format!("{} | {}", m.title.split(':').next().unwrap_or(""), m.body.chars().take(50).collect::<String>())).or_default() += 1; }
        let mut v: Vec<_> = z.into_iter().collect(); v.sort_by(|a, b| b.1.cmp(&a.1));
        eprintln!("{} Nachrichten in 60 Tagen", c.inbox.len());
        for (k, n) in v.iter().take(5) { eprintln!("{n:4}  {k}"); }
        let mut fam: std::collections::HashMap<String, usize> = Default::default();
        for m in &c.inbox { let k = match &m.action { Action::Wahl { art, .. } => art.split(':').next().unwrap_or("").to_string(), Action::None => format!("info:{}", m.from), _ => "aktion".into() }; *fam.entry(k).or_default() += 1; }
        let mut f: Vec<_> = fam.into_iter().collect(); f.sort_by(|a, b| b.1.cmp(&a.1));
        for (k, n) in f.iter().take(25) { eprintln!("F{n:4}  {k}"); }
        let mut tag: std::collections::HashMap<u32, usize> = Default::default();
        for m in &c.inbox { *tag.entry(m.day).or_default() += 1; }
        let mut t: Vec<_> = tag.into_iter().collect(); t.sort_by(|a, b| b.1.cmp(&a.1));
        eprintln!("Tage mit den meisten: {:?}", &t[..6.min(t.len())]);
        if std::env::var("CALCIOM_LISTE").is_ok() { for m in &c.inbox { eprintln!("L {} | {} || {}", match &m.action { Action::Wahl { art, .. } => art.split(':').take(2).collect::<Vec<_>>().join(":"), _ => String::new() }, m.from, m.title); } } // roh
    }

    use super::*;
    fn tree_sha(d: &std::path::Path) -> Vec<(String, String)> {
        let mut out = vec![];
        let mut stack = vec![d.to_path_buf()];
        while let Some(x) = stack.pop() {
            for e in std::fs::read_dir(&x).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() { stack.push(p); } else { out.push((p.strip_prefix(d).unwrap().display().to_string(), fl27::sha_file(&p).unwrap())); }
            }
        }
        out.sort();
        out
    }
    /// A career on a world read straight from its pesdb (temporary copy of the world): a whole season with the database
    /// written every few match days; new youth players get their own records; the original world stays byte-equal.
    #[test]
    fn season_on_own_database() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let src = fl27::welt_ordner(&fl27::sider());
        if !fl27::echte_welt(&src.join("common/etc/pesdb/Player.bin")) { return; }
        let tmp = std::env::temp_dir().join(format!("calciom-paket1-{}", std::process::id()));
        let welt = tmp.join("SiderAddons/livecpk/_FL26MyWorld");
        for d in ["common/etc/pesdb", "common/character0"] {
            let mut stack = vec![src.join(d)];
            while let Some(x) = stack.pop() {
                for e in std::fs::read_dir(&x).unwrap().flatten() {
                    let p = e.path();
                    let to = welt.join(p.strip_prefix(&src).unwrap());
                    if p.is_dir() { stack.push(p); } else { std::fs::create_dir_all(to.parent().unwrap()).unwrap(); std::fs::copy(&p, &to).unwrap(); }
                }
            }
        }
        std::fs::write(tmp.join("SiderAddons/sider.ini"), "[sider]\r\n\tcpk.root = \".\\livecpk\\_FL26MyWorld\"\r\n").unwrap();
        let vorher = tree_sha(&welt);
        std::env::set_var("HOME", tmp.join("home"));
        let w = World::from_pesdb(&welt.join("common/etc/pesdb"), 3).unwrap();
        assert!(w.players.iter().filter(|p| p.team >= 0).all(|p| p.attrs.len() == 25 && p.pp.len() == 13));
        let own = w.clubs.iter().position(|c| c.id == 396).unwrap();
        let mut c = Career::new(w, own, "Test");
        c.fl27_welt = welt.display().to_string();
        fl27::original_sichern(&c.karriere_dir(), &tmp.join("SiderAddons"), &welt).unwrap();
        let start_ovr: Vec<(u32, f32)> = c.squad().iter().map(|&p| (c.world.players[p].id, c.world.players[p].ovr)).collect();
        let (mut written, mut gespielt) = (0, 0);
        let mut entlassen = None;
        for d in 0..date::SEASON_DAYS {
            if c.today_match().is_some() {
                // by own matches, not by the calendar: a sacked coach may end up in a small league with few match days
                if gespielt % 8 == 0 { c.fl27_vorbereiten().unwrap(); written += 1; }
                gespielt += 1;
                let r = c.prepare_match(None);
                c.apply_own_match(r);
            }
            // the board runs normally (§11/§12); a dismissed coach takes the next offer like a person would
            if c.fired {
                entlassen = Some(c.abs());
                if let Some(j) = c.inbox.iter().position(|m| matches!(m.action, Action::JobOffer { .. }) && !m.done) { c.answer(j, true, 0); }
                if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            }
            if c.fired { c.world.day += 1; continue; }
            if let Err(e) = c.end_day() {
                let gr: Vec<String> = c.mensch.gruende.iter().filter(|g| g.bezug == "Präsidium").map(|g| format!("{} {:+.0} {}", g.abs, g.wert, g.grund)).collect();
                panic!("{e} Tag {d}, Platz {}, Ziel {} ({}), Vertrauen {:.0}\n{}", c.world.rank_of(own), c.club().goal_pos, c.club().goal_kind, c.mensch.vorstand, gr.join("\n"));
            }
        }
        assert!(written >= 3);
        // abilities moved and the rating followed the model
        let moved = start_ovr.iter().filter(|(id, o)| c.world.players.iter().find(|p| p.id == *id).map(|p| (p.ovr - o).abs() > 0.5).unwrap_or(false)).count();
        assert!(moved > 5, "{moved}");
        for p in c.world.players.iter().filter(|p| p.attrs.len() == 25).take(200) {
            assert!((crate::pesdb::ovr(&p.attrs, crate::pesdb::pos_index(&p.pos)) - p.ovr).abs() < 0.6, "{}", p.name);
        }
        // the season's new players (academy intake) have unique ids and records
        while c.today_match().is_none() && c.next_match().is_some() { c.end_day().unwrap(); }
        c.fl27_vorbereiten().unwrap();
        let pb = crate::pesdb::PlayerBin::load(&fl27::karriere_pesdb(&c.karriere_dir()).join("Player.bin")).unwrap();
        eprintln!("Saison auf der eigenen Datenbank: entlassen an Tag {:?}, Verein am Ende {}, Präsidium {:.0}", entlassen, c.club().name, c.mensch.vorstand);
        let own = c.own;
        let youth: Vec<&Player> = c.world.players.iter().filter(|p| p.team == own as i32 && p.youth > 0).collect();
        assert!(!youth.is_empty() && youth.iter().all(|p| pb.index.contains_key(&p.id)));
        let y = youth[0];
        let i = pb.index[&y.id];
        assert_eq!((pb.name(i), pb.age(i)), (y.name.clone(), y.age));
        let looks: std::collections::HashSet<Vec<u8>> = youth.iter().map(|p| { let k = pb.index[&p.id]; pb.data[k * crate::pesdb::REC + 12..k * crate::pesdb::REC + 68].to_vec() }).collect();
        assert!(looks.len() * 2 > youth.len(), "neue Spieler sehen gleich aus: {} Vorlagen für {} Spieler", looks.len(), youth.len());
        let mut ids: Vec<u32> = (0..pb.n()).map(|i| pb.id(i)).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n, "doppelte Kennungen in Player.bin");
        // the original world and its backup are unchanged
        assert_eq!(tree_sha(&welt), vorher);
        fl27::original_pruefen(&c.karriere_dir()).unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
    }
}

/// The points of matches from `spiele_seit`.
pub fn punkte(spiele: &[(u32, char)]) -> i32 { spiele.iter().map(|x| match x.1 { 'S' => 3, 'U' => 1, _ => 0 }).sum() }

/// Books an own match of today with its fixture, as `apply_own_match` leaves it: 'L' league, 'P' cup, 'T' friendly.
#[cfg(test)]
pub(crate) fn gewertet(c: &mut Career, art: char, g: i8, k: i8) {
    let (own, tag, l) = (c.own, c.world.day, c.league());
    let gegner = c.world.leagues[l].teams.iter().copied().find(|&t| t != own).unwrap();
    if art == 'L' {
        let f = c.world.leagues[l].fixtures.iter_mut().filter(|f| f.hg < 0 && (f.h == own || f.a == own)).min_by_key(|f| f.day).unwrap();
        f.day = tag;
        (f.hg, f.ag) = if f.h == own { (g, k) } else { (k, g) };
    } else {
        let kind = if art == 'T' { 6 } else { 0 };
        let f = Fixture { day: tag, h: own, a: gegner, hg: g, ag: k, zeit: 0 };
        c.world.cups.push(crate::cups::Cup { name: "Test".into(), key: String::new(), kind, country: String::new(), teams: vec![own, gegner], fx: vec![crate::cups::CupFx { f, stage: 0, leg: 0, neutral: false, pens: None, et: false, remis: 0 }], stage: 0, alive: vec![], winner: None, days: vec![], lauf: None });
    }
    c.results.push(if g > k { "S x" } else if g < k { "N x" } else { "U x" }.into());
    c.world.day += 1;
}

#[cfg(test)]
mod ultimatum {
    use super::*;
    /// Friendlies are no competitive matches: three won ones do not save the job, three lost ones do not cost it, cup
    /// and league both count, only what came after it was set, and the deadline still ends it when too few are played.
    #[test]
    fn testspiele_zaehlen_nicht() {
        let w = World::load(include_str!("../assets/world.json"), 5);
        for (test, gefeuert) in [((3, 0), true), ((0, 3), false)] {
            let mut c = Career::new(w.clone(), 1, "Test");
            for _ in 0..3 { gewertet(&mut c, 'L', test.0, test.1); }
            c.ultimatum = Some(c.abs() + 60);
            c.ultimatum_ab = Some(c.results.len());
            for _ in 0..3 { gewertet(&mut c, 'T', test.0, test.1); }
            for art in ['L', 'P'] {
                gewertet(&mut c, art, test.1, test.0);
                c.ultimatum_spiele_pruefen();
                assert!(c.ultimatum.is_some() && !c.fired, "{test:?}: three competitive matches decide");
            }
            gewertet(&mut c, 'L', test.1, test.0);
            c.ultimatum_spiele_pruefen();
            assert!(c.ultimatum.is_none() && c.fired == gefeuert, "{test:?}");
        }
        let mut c = Career::new(w, 1, "Test");
        let d = 5.0 - c.mensch.vorstand; c.klima(0.0, 0.0, d, "Test");
        c.ultimatum = Some(c.abs() + 3);
        c.ultimatum_ab = Some(0);
        for _ in 0..3 { gewertet(&mut c, 'T', 3, 0); }
        c.ultimatum_spiele_pruefen();
        assert!(c.ultimatum.is_some());
        for _ in 0..4 { c.press = None; if !c.fired { let _ = c.end_day(); } }
        assert!(c.ultimatum.is_none(), "the deadline ends it");
    }
    /// A friendly on the match day moves no fans, media or board: neither a run of defeats nor the place in the table.
    #[test]
    fn testspiel_bewegt_das_klima_nicht() {
        let mut c = Career::new(World::load(include_str!("../assets/world.json"), 5), 1, "Test");
        for _ in 0..4 { gewertet(&mut c, 'L', 0, 2); }
        while c.today_match().is_some() { c.world.day += 1; }
        gewertet(&mut c, 'T', 0, 1);
        let f = &mut c.world.cups.last_mut().unwrap().fx[0].f;
        (f.day, f.hg, f.ag) = (c.world.day, -1, -1);
        c.results.pop();
        c.mensch.gruende.clear();
        let r = c.prepare_match(Some((0, 3)));
        c.apply_own_match(r);
        // the one-off praise for the first prepared match day is no result
        let klima: Vec<_> = c.mensch.gruende.iter().filter(|g| ["Fans", "Medien", "Präsidium"].contains(&g.bezug.as_str()) && !g.grund.starts_with("Gut eingearbeitet")).map(|g| (&g.bezug, &g.grund, g.wert)).collect();
        assert!(klima.is_empty(), "{klima:?}");
        // the letter of a sacking speaks of competitive matches: no point from four, not from five
        assert!(c.entlassung_begruendung().contains("letzten 4 Spielen"), "{}", c.entlassung_begruendung());
    }
    /// Fabian 23.11.: the ultimatum has a points target; 4 from 3 saves the job, less ends it.
    #[test]
    fn punkteziel() {
        let w = World::load(include_str!("../assets/world.json"), 5);
        for (ergebnisse, gefeuert) in [(["S", "U", "N"], false), (["U", "U", "N"], true)] {
            let mut c = Career::new(w.clone(), 1, "Test");
            c.ultimatum = Some(c.abs() + 60);
            c.ultimatum_ab = Some(c.results.len());
            for e in ergebnisse { let (g, k) = match e { "S" => (1, 0), "U" => (1, 1), _ => (0, 1) }; gewertet(&mut c, 'L', g, k); c.ultimatum_spiele_pruefen(); }
            assert_eq!(c.fired, gefeuert, "{ergebnisse:?}");
            assert!(c.ultimatum.is_none());
        }
    }
}

#[cfg(test)]
mod testspiele {
    use super::*;
    /// Everything that goes by runs and results: three defeats stay three defeats, whatever the friendlies bring.
    #[test]
    fn serien_und_druck_nur_aus_pflichtspielen() {
        let werte = |c: &mut Career| {
            let p = c.squad()[0];
            let (l, d) = (c.ent_lage(p), c.spieldaten(p));
            let serien: Vec<f64> = ["siege_in_folge", "niederlagen_in_folge", "spiele_ohne_sieg"].iter().map(|w| c.story_wert(w, None).as_f64().unwrap()).collect();
            let presse: Vec<String> = c.platzhalter_werte("standard", None).into_iter().filter(|x| ["{serie}", "{sieglos}", "{remisserie}"].contains(&x.0)).map(|x| x.1).collect();
            // the reaction to a team talk goes by the run too
            c.ansprache_vor = None;
            (serien, presse, (l.serie_siege, l.serie_niederlagen, d.serie_s, d.serie_n), (c.protest_wert(), c.co_beziehung(), c.form_punkte()))
        };
        for (g, k) in [(0, 2), (2, 0)] {
            let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
            c.psyche_an();
            let leer = werte(&mut c);
            for _ in 0..5 { gewertet(&mut c, 'T', g, k); }
            assert_eq!(werte(&mut c), leer, "before the season");
            for _ in 0..3 { gewertet(&mut c, 'L', g, k); }
            let vor = werte(&mut c);
            assert_ne!(vor, leer);
            assert_eq!(vor.0[if g > k { 0 } else { 1 }], 3.0);
            for _ in 0..3 { gewertet(&mut c, 'T', k, g); }
            assert_eq!(werte(&mut c), vor, "a friendly ends no run");
            gewertet(&mut c, 'P', k, g);
            assert_ne!(werte(&mut c), vor, "a cup match does");
        }
    }
}

#[cfg(test)]
mod bitten {
    use super::*;
    /// Fabian 23.11.: a trusting board gives in full, then less; a wary one says no and the trust drops.
    #[test]
    fn ganz_halb_nein() {
        let w = World::load(include_str!("../assets/world.json"), 5);
        let mut c = Career::new(w, 1, "Test");
        let d = 95.0 - c.mensch.vorstand; c.klima(0.0, 0.0, d, "Test");
        let tb = c.transfer_budget;
        c.vorstand_bitte(0).unwrap();
        assert!(c.transfer_budget > tb && c.bitten[0].2 == 1.0);
        assert!(c.vorstand_bitte(0).is_err(), "not twice in a row");
        let g = c.gehalt_frei();
        c.vorstand_bitte(1).unwrap();
        assert!(c.gehalt_frei() > g);
        let d = 20.0 - c.mensch.vorstand; c.klima(0.0, 0.0, d, "Test");
        c.vorstand_bitte(2).unwrap();
        assert_eq!(c.bitten.last().unwrap().2, 0.0);
        assert!(c.mensch.vorstand < 20.0);
    }
}

#[cfg(test)]
mod wechsel {
    use super::*;
    /// Fabian 23.11.: a change of club closes the old club's open things and starts quietly.
    #[test]
    fn sauber_und_ruhig() {
        let w = World::load(include_str!("../assets/world.json"), 5);
        let mut c = Career::new(w, 1, "Test");
        c.ultimatum = Some(c.abs() + 10);
        c.ultimatum_ab = Some(0);
        c.stadion.korrigiert = true;
        c.switch_club(2, 500_000.0);
        assert!(c.stadion.an && !c.stadion.korrigiert, "the new club has its own ground");
        assert!(c.ultimatum.is_none() && c.ultimatum_ab.is_none() && c.press.is_none());
        assert!(c.ruhe_bis > c.abs());
        let n = c.inbox.len();
        c.psyche_an();
        for p in c.squad() { if let Some(x) = c.world.players[p].ps.ch.get_mut(crate::mensch::PROF) { *x = 0.0; } }
        for _ in 0..15 { c.world.day += 1; c.disziplin_tag(); }
        assert!(c.inbox.len() == n, "no incidents in the quiet start");
    }
}

#[cfg(test)]
mod tempo {
    use super::*;
    /// Fabian 23.11.: with a pace the offer lies on the table and the answer comes days later as a message.
    #[test]
    fn antwort_kommt_spaeter() {
        let w = World::load(include_str!("../assets/world.json"), 5);
        let mut c = Career::new(w, 1, "Test");
        c.verhandlungstempo = 1;
        c.world.day = 10; // in the summer window
        let other = (2..c.world.clubs.len()).find(|&k| c.world.clubs[k].squad.len() > 22).unwrap();
        let p = *c.world.clubs[other].squad.iter().min_by(|a, b| c.world.players[**a].ovr.partial_cmp(&c.world.players[**b].ovr).unwrap()).unwrap();
        let i = c.open_neg(p).unwrap();
        let runde = c.negs[i].round;
        c.submit_neg(i);
        assert!(c.negs[i].liegt_bis > 0 && c.negs[i].round == runde, "nothing answered yet");
        assert!(!c.negs[i].am_zug(), "our offer waits: not our move in the overview");
        let post = c.inbox.len();
        c.world.day += 2;
        c.negotiations(None);
        assert_eq!(c.negs[i].liegt_bis, 0);
        assert!(c.negs[i].round > runde || c.negs[i].stage == 2 || c.negs[i].state != NegState::Counter, "the round was played");
        assert!(c.inbox.len() > post, "the answer comes as a message");
    }
}

#[cfg(test)]
mod toepfe {
    use super::*;
    /// Fabian 23.11.: three pots; small moves are free, the wage pot never drops below the wages, facilities come
    /// from the infrastructure pot.
    #[test]
    fn schieben_und_grenzen() {
        let w = World::load(include_str!("../assets/world.json"), 5);
        let mut c = Career::new(w, 1, "Test");
        c.wirtschaft_an();
        let (tb, gf) = (c.transfer_budget, c.gehalt_frei());
        let x = crate::world::round_money(c.topf_frei(0) * 0.05);
        c.budget_schieben(0, 1, x).unwrap();
        assert!((c.transfer_budget - (tb - x)).abs() < 1.0 && (c.gehalt_frei() - (gf + x)).abs() < 1.0);
        assert!(c.budget_schieben(1, 0, c.gehalt_frei() + 1e6).is_err(), "not below current wages");
        // the signing check uses the same limit as the display (jondebeton 19.12.)
        c.budget_schieben(1, 0, x).unwrap();
        c.aus.push("gehaltsgrenzen".into()); // only the club's own frame, no league cap
        let zu_viel = c.gehalt_frei() + x / 2.0;
        assert!(c.gehalt_frei() > 1.0 && c.rahmen_pruefen(c.gehalt_frei() - 1.0, 0.0).is_ok());
        assert_eq!(c.rahmen_pruefen(zu_viel, 0.0).unwrap_err(), crate::tf!("ui.wirtschaft.das_gehalt_sprengt_den_rahmen", crate::world::money(c.gehalt_grenze())));
        c.budget_schieben(0, 1, x).unwrap();
        c.rahmen_pruefen(zu_viel, 0.0).unwrap();
        assert!(c.rahmen_pruefen(c.gehalt_frei() + 1.0, 0.0).is_err());
        let i = c.infra();
        c.infra_topf = Some(0.0);
        assert!(c.ausbauen(1).is_err(), "no money in the infrastructure pot");
        c.infra_topf = Some(i.max(1e9));
        c.ausbauen(1).unwrap();
        assert!(c.infra() < i.max(1e9));
        assert!(c.gehalt_plus > 0.0);
        c.switch_club(2, 0.0);
        assert_eq!(c.gehalt_plus, 0.0, "the old club's money stays there");
    }
}

#[cfg(test)]
mod gala {
    use super::*;
    /// The gala shows its categories on its day (late October) and only once.
    #[test]
    fn gala_am_tag() {
        let w = World::load(include_str!("../assets/world.json"), 5);
        let mut c = Career::new(w, 1, "Test");
        let p = c.squad()[0];
        c.gala = vec![("ballon".into(), p, c.own), ("mueller".into(), p, c.own)];
        c.world.day = 118;
        c.gala_tag();
        assert_eq!(c.gala.len(), 2, "not before its day");
        c.world.day = 119;
        let f = c.feiern.len();
        c.gala_tag();
        assert!(c.gala.is_empty() && c.feiern.len() == f + 2);
    }
}

#[cfg(test)]
mod start_stamina {
    use super::*;
    /// The file for BlankState222's module: the two team ids first, then player id = fitness (below 100 only).
    #[test]
    fn format() {
        let w = World::load(include_str!("../assets/world.json"), 5);
        let mut c = Career::new(w, 1, "Test");
        let p = c.squad()[0];
        c.world.players[p].fit = 73.4;
        let t = c.start_stamina_text().unwrap();
        let mut z = t.lines();
        assert!(z.next().unwrap().starts_with("teams = "));
        assert!(t.contains(&format!("{} = 73", c.world.players[p].id)));
        assert!(z.all(|l| l.split(" = ").nth(1).and_then(|x| x.parse::<u32>().ok()).map_or(false, |f| (1..100).contains(&f))));
    }
}

#[cfg(test)]
mod jugendliga {
    use super::*;
    /// FC-26 wish: rival academies have real players who score, and one can be signed into the own academy.
    #[test]
    fn echte_gegner_und_verpflichtung() {
        let w = World::load(include_str!("../assets/world.json"), 5);
        let mut c = Career::new(w, 1, "Test");
        assert!(c.youth[1].rows.iter().filter(|r| !r.own).all(|r| r.kader.len() == 18));
        for _ in 0..8 { c.youth_round(); }
        assert!(c.youth[1].rows.iter().flat_map(|r| r.kader.iter()).any(|s| s.tore > 0), "rival players score");
        c.transfer_budget = 1e9;
        let row = c.youth[1].rows.iter().position(|r| !r.own).unwrap();
        let n = c.world.players.len();
        c.jugend_verpflichten(1, row, 0).unwrap();
        assert_eq!(c.world.players.len(), n + 1);
        assert!(c.world.players[n].youth > 0 && c.world.players[n].team == c.own as i32);
        assert_eq!(c.youth[1].rows[row].kader.len(), 17);
    }
}

#[cfg(test)]
mod datenpakete {
    use super::*;
    /// Statistik 8.1: a bought data package adds the league to the extended numbers for the season, once.
    #[test]
    fn kaufen_und_gilt() {
        let w = World::load(include_str!("../assets/world.json"), 5);
        let mut c = Career::new(w, 1, "Test");
        let l = (0..c.world.leagues.len()).find(|&l| c.world.leagues[l].detail == 2 && !c.analyst_ligen().contains(&l)).unwrap_or(0);
        c.transfer_budget = 1e9;
        c.datenpaket_kaufen(l).unwrap();
        assert!(c.analyst_ligen().contains(&l));
        assert!(c.datenpaket_kaufen(l).is_err());
    }
}

#[cfg(test)]
mod spielstand {
    use super::*;
    /// Fabian 23.11.: rename a save (file and career folder move along) and make a second copy with its own CPK.
    #[test]
    fn umbenennen_und_kopie() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let w = World::load(include_str!("../assets/world.json"), 5);
        let mut c = Career::new(w, 1, "Test");
        c.save_name = format!("PESMTest{}", std::process::id());
        c.fl27_cpk = "PESMTest01".into();
        std::fs::create_dir_all(c.karriere_dir().join("pesdb")).unwrap();
        std::fs::write(c.karriere_dir().join("pesdb/Team.bin"), b"x").unwrap();
        c.save().unwrap();
        let neu = format!("Umbenannt{}", std::process::id());
        c.umbenennen(&neu).unwrap();
        assert_eq!(c.save_name, neu);
        assert!(c.save_path().exists() && c.karriere_dir().join("pesdb/Team.bin").exists());
        assert!(c.umbenennen(&neu).is_err(), "same name");
        let (k, rx) = c.kopie().unwrap();
        rx.recv().unwrap().unwrap();
        let kopie = load(&save_dir().join(format!("{k}.json"))).unwrap();
        assert!(kopie.fl27_cpk.is_empty(), "the copy gets its own CPK");
        assert!(kopie.karriere_dir().join("pesdb/Team.bin").exists());
        for n in [neu, k] { let _ = std::fs::remove_dir_all(save_dir().join(&n)); let _ = std::fs::remove_file(save_dir().join(format!("{n}.json"))); let _ = std::fs::remove_file(save_dir().join(format!("{n}.info"))); }
    }
    /// Code audit 25.12.: the backups come along with a rename, those of a career with a similar name stay; a save that
    /// cannot be written leaves the career as it was; Undo after the rename keeps the new name.
    #[test]
    fn umbenennen_verliert_nichts() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = std::env::temp_dir().join(format!("calciom-umbenennen-{}", std::process::id()));
        let vorher = std::env::var_os("CALCIOM_KARRIEREN");
        std::env::set_var("CALCIOM_KARRIEREN", &tmp);
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        c.save_name = "Alt".into();
        c.save().unwrap();
        for _ in 0..2 { c.save_mit_sicherung().unwrap(); }
        std::fs::create_dir_all(c.karriere_dir()).unwrap();
        let s = tmp.join("sicherungen");
        for n in ["Alt.vor-torwartwerte.json", "Alt-2-1.json", "Alt2-1.json", "Belegt-1.json"] { std::fs::write(s.join(n), b"x").unwrap(); }
        // a folder sits where the new save should be written, as if the disk were full
        std::fs::create_dir_all(tmp.join("Voll.tmp/x")).unwrap();
        assert!(c.umbenennen("Voll").is_err());
        assert_eq!(c.save_name, "Alt");
        assert!(load(&c.save_path()).is_ok() && c.karriere_dir().is_dir(), "the career is still there");
        assert_eq!((sicherungen(&c.save_path()).len(), tmp.join("Voll.json").exists()), (2, false));
        assert!(c.umbenennen("Belegt").is_err(), "backups of another career lie under that name");
        c.undo_merken();
        c.umbenennen("Neu").unwrap();
        assert_eq!(load(&c.save_path()).unwrap().save_name, "Neu");
        assert_eq!(sicherungen(&c.save_path()).len(), 2, "the backups came along");
        assert!(s.join("Neu.vor-torwartwerte.json").exists() && c.karriere_dir().is_dir());
        assert!(s.join("Alt-2-1.json").exists() && s.join("Alt2-1.json").exists(), "backups of other careers stay");
        assert!(c.rueckgaengig());
        assert_eq!(list_saves(), vec![tmp.join("Neu.json")], "Undo does not bring the old name back");
        // a failed save is reported instead of vanishing
        SPEICHERFEHLER.lock().unwrap().take();
        assert!(c.save_gemeldet() && SPEICHERFEHLER.lock().unwrap().is_none());
        c.save_name = "Voll".into();
        assert!(!c.save_gemeldet() && SPEICHERFEHLER.lock().unwrap().take().is_some());
        match vorher { Some(v) => std::env::set_var("CALCIOM_KARRIEREN", v), None => std::env::remove_var("CALCIOM_KARRIEREN") }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}

impl Career {
    /// The other matches of our league on this day, played now at our kick-off so the live screen can show them
    /// minute by minute (Fabian 24.11.); the day's end then skips them. Empty when today is not a league day for us.
    pub fn parallel_spielen(&mut self) -> Vec<(usize, usize, MatchResult)> {
        let l = self.league();
        let mut v = vec![];
        let gezogen = self.parallel_ziehen();
        // a European evening is booked at the day's end only (cup_day): extra time, prizes and the next draw come there
        if self.vorab_pokal.is_some() { return gezogen.into_iter().map(|(_, r)| (r.h, r.a, r)).collect(); }
        for (fi, res) in gezogen {
            if self.world.leagues[l].fixtures[fi].hg >= 0 { continue; }
            self.world.apply_result(l, fi, &res);
            v.push((res.h, res.a, res));
        }
        self.vorab = None;
        v
    }
    /// The same matches drawn but not booked (our match runs in FL27, which can be broken off): the first call of the
    /// day draws them, later calls, a simulated match and the day's end all take these.
    pub fn parallel_ziehen(&mut self) -> Vec<(usize, MatchResult)> {
        let (day, l, own, abs) = (self.world.day, self.league(), self.own, self.abs());
        // an evening of yesterday's cup is over
        if self.vorab.as_ref().is_none_or(|x| x.0 != abs) { self.vorab_pokal = None; }
        if self.vorab_pokal.is_some() { return self.vorab.as_ref().map(|x| x.1.clone()).unwrap_or_default(); }
        if let Some((Wo::Pokal(ci), _)) = self.today_match() {
            if !(1..=3).contains(&self.world.cups[ci].kind) { return vec![]; }
            let mut v = vec![];
            for fi in 0..self.world.cups[ci].fx.len() {
                let x = &self.world.cups[ci].fx[fi];
                let (f, neutral) = (x.f, x.neutral);
                if f.day != day || f.hg >= 0 || f.h == own || f.a == own || self.world.ist_amateur(f.h) || self.world.ist_amateur(f.a) || self.sandbox_gewaehlt(Wo::Pokal(ci), &f) { continue; }
                self.world.neutral = neutral;
                self.world.pokal_spiel = Some(ci);
                // level 1: as cup_day plays them
                v.push((fi, self.world.play(f.h, f.a, 1, None, None)));
            }
            self.vorab = Some((abs, v.clone()));
            self.vorab_pokal = Some(ci);
            return v;
        }
        if !self.world.leagues[l].fixtures.iter().any(|f| f.day == day && f.hg < 0 && (f.h == own || f.a == own)) { return vec![]; }
        if let Some((t, v)) = &self.vorab { if *t == abs { return v.clone(); } }
        let level = self.world.leagues[l].detail;
        let mut v = vec![];
        for fi in 0..self.world.leagues[l].fixtures.len() {
            let f = self.world.leagues[l].fixtures[fi];
            if f.day != day || f.hg >= 0 || f.h == own || f.a == own || self.sandbox_gewaehlt(Wo::Liga(l), &f) { continue; }
            v.push((fi, self.world.play(f.h, f.a, level, None, None)));
        }
        self.vorab = Some((abs, v.clone()));
        v
    }
    /// The result drawn before for this match of today, if there is one.
    fn vorab_ergebnis(&self, l: usize, fi: usize) -> Option<MatchResult> {
        let (t, v) = self.vorab.as_ref()?;
        let f = &self.world.leagues[l].fixtures[fi];
        (*t == self.abs() && self.vorab_pokal.is_none() && l == self.league()).then(|| v.iter().find(|x| x.0 == fi && x.1.h == f.h && x.1.a == f.a).map(|x| x.1.clone())).flatten()
    }
}

#[cfg(test)]
mod vorab_tests {
    use super::*;
    fn am_spieltag() -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        for _ in 0..80 { if matches!(c.today_match(), Some((Wo::Liga(_), _))) { break; } if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); c.press = None; } c.ultimatum = None; c.end_day().unwrap(); }
        assert!(matches!(c.today_match(), Some((Wo::Liga(_), _))));
        c
    }
    fn stand(c: &Career) -> Vec<(usize, i8, i8)> { let l = c.league(); c.world.leagues[l].fixtures.iter().enumerate().filter(|(_, f)| f.day == c.world.day && f.h != c.own && f.a != c.own).map(|(i, f)| (i, f.hg, f.ag)).collect() }
    /// Drawn once for FL27: nothing is booked, a second start and a reload give the same, and the day's end books each
    /// result once, also when our match was broken off and simulated.
    #[test]
    fn fl27_abbruch_bucht_nicht_doppelt() {
        let mut c = am_spieltag();
        let v = c.parallel_ziehen();
        assert!(!v.is_empty() && stand(&c).iter().all(|x| x.1 < 0), "nothing booked yet");
        let soll: Vec<(usize, i8, i8)> = v.iter().map(|(i, r)| (*i, r.hg as i8, r.ag as i8)).collect();
        let mut c: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(c.parallel_ziehen().iter().map(|(i, r)| (*i, r.hg as i8, r.ag as i8)).collect::<Vec<_>>(), soll, "the same after a reload");
        // broken off in FL27 and simulated instead
        let mut sim = c.clone();
        let l = sim.league();
        let p0: u32 = sim.world.table(l).iter().map(|r| r.p).sum();
        assert_eq!(sim.parallel_spielen().len(), soll.len());
        assert_eq!(stand(&sim), soll);
        assert!(sim.parallel_spielen().is_empty(), "never twice");
        assert_eq!(sim.world.table(l).iter().map(|r| r.p).sum::<u32>(), p0 + 2 * soll.len() as u32);
        // played in FL27: our match is booked, the day's end books the rest as shown
        let tag = c.world.day;
        let r = c.prepare_match(Some((1, 0)));
        c.apply_own_match(r);
        c.press = None;
        c.ultimatum = None;
        c.end_day().unwrap();
        let l = c.league();
        for (i, hg, ag) in soll { let f = &c.world.leagues[l].fixtures[i]; assert_eq!((f.day, f.hg, f.ag), (tag, hg, ag)); }
        assert!(c.vorab.is_none());
    }
    /// A European evening: drawn once, shown in the live table, the same after a reload, booked only at the day's end
    /// and exactly as shown.
    #[test]
    fn europapokal_laeuft_nebenher() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        // we take the place of a club of the first league phase
        let ci = c.world.cups.iter().position(|k| (1..=3).contains(&k.kind) && k.fx.iter().any(|x| x.stage < 10)).expect("a European cup");
        let x = c.world.cups[ci].fx.iter().filter(|x| x.stage < 10 && x.f.hg < 0).min_by_key(|x| x.f.day).unwrap().f;
        c.own = x.h;
        c.world.day = x.day;
        assert!(matches!(c.today_match(), Some((Wo::Pokal(k), _)) if k == ci), "our European match is today");
        let v = c.parallel_ziehen();
        assert!(v.len() >= 2);
        let offen = |c: &Career| v.iter().all(|(i, _)| c.world.cups[ci].fx[*i].f.hg < 0);
        let mut c: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(c.parallel_ziehen().len(), v.len());
        assert_eq!(c.parallel_spielen().len(), v.len());
        assert!(offen(&c), "shown, not booked");
        let n = crate::pages::Nebenher { eigen: (x.h, x.a, 1, 0), andere: v.iter().map(|(_, r)| (r.h, r.a, r)).collect(), minute: 90.0 };
        let (pokal, rang) = n.rang(&c).expect("a league phase table");
        assert_eq!(pokal, Some(ci));
        assert_eq!(rang.iter().find(|r| r.club == x.h).unwrap().pts, 3);
        // staggered kick-offs (18:45 / 21:00 CET): at our 90th minute the matches from our time or earlier count, later ones not yet
        let mez = |h: usize, a: usize| crate::pages::Nebenher::zeit(&c, h, a);
        assert!(v.iter().all(|(_, r)| rang.iter().find(|z| z.club == r.h).unwrap().p == (mez(r.h, r.a) <= mez(x.h, x.a)) as u32));
        assert!(v.iter().any(|(_, r)| mez(r.h, r.a) == mez(x.h, x.a)), "others at our time");
        // our own match booked first, then the rest exactly as shown
        let r = c.prepare_match(Some((1, 0)));
        c.apply_own_match(r);
        assert!(offen(&c));
        assert_eq!(c.parallel_ziehen().len(), v.len(), "still the same after our match");
        c.press = None;
        c.ultimatum = None;
        c.end_day().unwrap();
        for (i, r) in &v { let f = &c.world.cups[ci].fx[*i].f; assert_eq!((f.h, f.a, f.hg, f.ag), (r.h, r.a, r.hg as i8, r.ag as i8)); }
        assert!(c.vorab.is_none() && c.vorab_pokal.is_none());
    }
}

#[cfg(test)]
mod direktmatch {
    use super::*;
    /// Direktstart stage 2 (Fabian 26.11.): module and flow files land in the Sider folder, sider.ini gets the line
    /// once, and the line names the teams with the rules of the match (final, semi-final, single knock-out).
    #[test]
    fn einrichten_und_zeile() {
        let s = std::env::temp_dir().join(format!("calciom-direktmatch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&s);
        // built from the game's own Data/dt16_all.cpk: without the game nothing happens
        let spiel = fl27::spielordner();
        // the link needs Unix; on Windows the test runs without the game (a symlink there needs admin rights)
        let da = cfg!(unix) && spiel.join("Data/dt16_all.cpk").is_file();
        std::fs::create_dir_all(s.join("SiderAddons")).unwrap();
        #[cfg(unix)]
        if da { std::os::unix::fs::symlink(spiel.join("Data"), s.join("Data")).unwrap(); }
        let sa = s.join("SiderAddons");
        // stage 1: the folder the module writes its start switch into must exist (Lua cannot create it)
        fl27::direktstart_einrichten(&sa).unwrap();
        assert!(sa.join("livecpk").join(fl27::DIRECT_ROOT).join("common/script/flow/Edit/Load").is_dir());
        assert_eq!(fl27::direktmatch_einrichten(&sa, std::path::Path::new("assets/fl27")).unwrap(), da);
        if da {
            let t = std::fs::read_to_string(sa.join("content/calciom-direktmatch/flow/Match/MatchIdle.json")).unwrap();
            let v: serde_json::Value = serde_json::from_str(&t).unwrap();
            assert_eq!(v["events"]["02_match_result"]["to"], "Match/MatchPreResult");
            assert!(sa.join("modules/calciom_direktmatch.lua").is_file() && sa.join("content/calciom-direktmatch/flow/Exhibition/ExhibiSideSetting.json").is_file());
            let m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(sa.join("content/calciom-direktmatch/flow/Schnell/MatchEnd.json")).unwrap()).unwrap();
            assert_eq!(m["events"]["04_postExhibition"]["to"], "Exhibition/ExhibiFlowInit");
        }
        // GigaPack's statistics call goes off with a backup and comes back as it was
        let m = s.join("SiderAddons/modules");
        std::fs::create_dir_all(&m).unwrap();
        let orig = "  report(\"x\")\r\n  ffi.cast(\"t\", f(h, \"fl26_match_statsfile\"))(d)\r\nend\r\n";
        std::fs::write(m.join("fl26match.lua"), orig).unwrap();
        assert!(fl27::fl26match_statistik_aus(&sa).unwrap() && !fl27::fl26match_statistik_aus(&sa).unwrap());
        assert_eq!(std::fs::read_to_string(m.join("fl26match.lua")).unwrap(), orig.replace("  ffi.cast", "  -- ffi.cast"));
        fl27::fl26match_wiederherstellen(&sa).unwrap();
        assert_eq!(std::fs::read_to_string(m.join("fl26match.lua")).unwrap(), orig);
        assert!(!m.join("fl26match.lua.pesm-original").exists());
        // only the target changes; a missing event is refused
        let t = "{\"events\": {\"a\": {\"to\": \"X/Y\", \"go\": \"forward\"}, \"proceed\": {\"to\": \"X/Z\"}}}";
        assert_eq!(fl27::flow_umleiten(t, "proceed", "Q/R").unwrap(), t.replace("X/Z", "Q/R"));
        assert!(fl27::flow_umleiten(t, "fehlt", "Q/R").is_none());
        let ini = crate::livepatch::ini_mit_lua("[sider]\r\n\tlua.module = \"a.lua\"\r\n", "calciom_direktmatch.lua");
        assert!(ini.contains("\tlua.module = \"calciom_direktmatch.lua\"\r\n") && crate::livepatch::ini_mit_lua(&ini, "calciom_direktmatch.lua") == ini);
        assert_eq!(fl27::direktmatch_zeile(101, 103, (0, 1), 10, true, true, Some(53), false), "101 103 0 1 10 menue vl=1 em=1 finale=1 ast=1 edit=0");
        assert_eq!(fl27::direktmatch_zeile(1, 2, (2, 0), 0, false, false, None, true), "1 2 2 0 0 menue vl=0 em=0 ast=1 edit=0 schnell=1");
        assert_eq!(fl27::direktmatch_zeile(5, 6, (0, 1), 0, false, false, Some(52), false), "5 6 0 1 0 menue vl=0 em=0 mi=52 ast=1 edit=0");
        fl27::direktmatch_schreiben(&s, "1 2 0 1 0 menue").unwrap();
        assert_eq!(std::fs::read_to_string(s.join("flw/direktmatch.txt")).unwrap(), "1 2 0 1 0 menue\r\n");
        let _ = std::fs::remove_dir_all(&s);
        // a cup final of the career: final mark, extra time and penalties
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test");
        let own = c.own;
        let ci = c.world.cups.iter().position(|x| x.kind == 0).unwrap();
        c.world.cups[ci].fx.push(crate::cups::CupFx { f: Fixture { day: c.world.day, h: own, a: 3, hg: -1, ag: -1, zeit: 0 }, stage: 34, leg: 0, neutral: true, pens: None, et: false, remis: 0 });
        let z = c.direktmatch_text().unwrap();
        assert!(z.starts_with(&format!("{} {} ", c.world.clubs[own].id, c.world.clubs[3].id)) && z.contains("vl=1 em=1 finale=1"), "{z}");
        // a second leg (community 02.12.): the first leg 2:1 for today's away team goes into the game's two-leg rule,
        // extra time and penalties on, only a level aggregate uses them
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test");
        let own = c.own;
        let ci = c.world.cups.iter().position(|x| x.kind == 0).unwrap();
        let tag = c.world.day;
        c.world.cups[ci].fx.push(crate::cups::CupFx { f: Fixture { day: tag.saturating_sub(7), h: 3, a: own, hg: 2, ag: 1, zeit: 0 }, stage: 31, leg: 1, neutral: false, pens: None, et: false, remis: 0 });
        c.world.cups[ci].fx.push(crate::cups::CupFx { f: Fixture { day: tag, h: own, a: 3, hg: -1, ag: -1, zeit: 0 }, stage: 31, leg: 2, neutral: false, pens: None, et: false, remis: 0 });
        let i = c.world.cups[ci].fx.len() - 1;
        assert_eq!(c.hinspiel(ci, i), Some((2, 1)));
        assert_eq!(c.hinspiel(ci, i - 1), None, "a first leg has no first leg");
        let z = c.direktmatch_text().unwrap();
        assert!(z.contains("em=1") && z.contains(" lh=1 la=2"), "{z}");
        // the first leg not played yet: an ordinary 90 minutes
        c.world.cups[ci].fx[i - 1].f.hg = -1;
        assert_eq!(c.hinspiel(ci, i), None);
        assert!(!c.direktmatch_text().unwrap().contains(" lh="));
    }
}

/// Checks on copies of a real player's data (fl27.rs cannot hold them: the memory helper compiles it without game).
#[cfg(test)]
mod echte_daten {
    use crate::fl27::*;
    use std::path::{Path, PathBuf};
    /// A real PES M career loads in CalcioM unchanged: CALCIOM_SPIELSTAND=<copy of PESM….json> cargo test alter_spielstand -- --ignored
    #[test]
    #[ignore]
    fn alter_spielstand_laedt() {
        let p = PathBuf::from(std::env::var("CALCIOM_SPIELSTAND").expect("CALCIOM_SPIELSTAND"));
        let c = crate::game::load(&p).unwrap();
        assert!(eigener_cpk(&c.save_name) && !c.world.clubs.is_empty(), "{}", c.save_name);
        eprintln!("{} {} Tag {}", c.save_name, c.club().name, c.world.day);
        if std::env::var_os("CALCIOM_SPIELSTAND_SICHERN").is_some() { c.save().unwrap(); } // the loaded state into CALCIOM_KARRIEREN
        // some days on, on a throwaway copy that writes nothing into a game folder
        let mut k = c.clone();
        k.db_live = false;
        for _ in 0..std::env::var("CALCIOM_SPIELSTAND_TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(0) { if k.today_match().is_some() { let r = k.prepare_match(None); k.apply_own_match(r); } k.press = None; k.ultimatum = None; k.end_day().unwrap(); }
        if std::env::var_os("CALCIOM_SPIELSTAND_POST").is_some() {
            for t in k.world.titles.iter().filter(|t| t.season + 1 >= k.world.season) { eprintln!("titel {} {} {}", t.season, t.comp, k.world.clubs[t.club].name); }
            for e in k.preise.iter().rev().take(40) { eprintln!("preis {e:?}"); }
            for m in k.inbox.iter().rev() { eprintln!("post {}/{} {} | {}", m.season, m.day, m.title, m.body.replace('\n', " ").chars().take(160).collect::<String>()); }
        }
        eprintln!("bis Tag {} Saison {}, Platz {}, Kasse {}", k.world.day, k.world.season, k.world.rank_of(k.own), k.club().balance);
    }
    /// Fabian 1.12.: the form bonus over seasons on a copy of a test career (never Sunderland): share above +5, mean, and the
    /// permanent steps by age. CALCIOM_SPIELSTAND=<copy> CALCIOM_SPIELSTAND_TAGE=<days> cargo test zuschlag_verteilung -- --ignored --nocapture
    #[test]
    #[ignore]
    fn zuschlag_verteilung_messen() {
        let p = PathBuf::from(std::env::var("CALCIOM_SPIELSTAND").expect("CALCIOM_SPIELSTAND"));
        let mut k = crate::game::load(&p).unwrap();
        k.db_live = false;
        let tage: u32 = std::env::var("CALCIOM_SPIELSTAND_TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(365);
        let gruppe = |a: u8| if a <= 23 { 0 } else if a <= 29 { 1 } else if a <= 32 { 2 } else { 3 };
        let (mut hist, mut n, mut summe, mut hoch, mut runter) = ([0u32; 21], 0u32, 0.0f32, [0u32; 4], [0u32; 4]);
        let mut gezaehlt = std::collections::HashSet::new();
        for t in 0..tage {
            if k.today_match().is_some() { let r = k.prepare_match(None); k.apply_own_match(r); }
            k.press = None; k.ultimatum = None;
            if k.fired { if let Some(j) = k.inbox.iter().position(|m| matches!(m.action, crate::game::Action::JobOffer { .. }) && !m.done) { k.answer(j, true, 0); } }
            if k.end_day().is_err() { continue; }
            for pl in k.world.players.iter().filter(|p| p.team >= 0 && p.attrs.len() == 25) {
                for g in &pl.ps.dyn_gruende {
                    if (g.1 == "dauer_hoch" || g.1 == "dauer_runter") && gezaehlt.insert((pl.id, g.0)) { // roh
                        if g.1 == "dauer_hoch" { hoch[gruppe(pl.age)] += 1; } else { runter[gruppe(pl.age)] += 1; } // roh
                    }
                }
                if t % 7 == 0 {
                    let z = crate::world::form_zuschlag(pl);
                    hist[(z as i32 + 10).clamp(0, 20) as usize] += 1;
                    n += 1;
                    summe += z;
                }
            }
        }
        eprintln!("Saison {} Tag {}: {n} Stichproben, Schnitt {:+.2}", k.world.season, k.world.day, summe / n.max(1) as f32);
        for (i, c) in hist.iter().enumerate().filter(|x| *x.1 > 0) { eprintln!("{:+3}: {c:7} ({:.3} %)", i as i32 - 10, 100.0 * *c as f32 / n as f32); }
        eprintln!("dauerhaft +1 je Alter (bis 23, 24-29, 30-32, ab 33): {hoch:?}, -1: {runter:?}");
        let mut eigene: Vec<_> = k.club().squad.iter().map(|&p| &k.world.players[p]).filter(|p| p.attrs.len() == 25).map(|p| (p.name.clone(), p.age, p.ovr, crate::world::form_zuschlag(p))).collect();
        eigene.sort_by(|a, b| b.3.total_cmp(&a.3));
        for e in eigene.iter().take(6) { eprintln!("  {} ({}) {:.1} {:+}", e.0, e.1, e.2, e.3); }
        assert_eq!(hist[16..].iter().sum::<u32>(), 0, "nobody above +5");
    }
    /// The same on a copy of a real SiderAddons folder of PES M (sider.ini, modules, livecpk, content):
    /// CALCIOM_SIDER_KOPIE=<copy> cargo test echte_sider_kopie -- --ignored
    #[test]
    #[ignore]
    fn echte_sider_kopie() {
        let s = PathBuf::from(std::env::var("CALCIOM_SIDER_KOPIE").expect("CALCIOM_SIDER_KOPIE"));
        let vorher = std::fs::read_to_string(s.join("sider.ini")).unwrap();
        alte_namen_weg(&s).unwrap();
        direktstart_einrichten(&s).unwrap();
        assert!(direktmatch_einrichten(&s, Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fl27"))).unwrap());
        sider_ini_anwenden(&s, &s, |t| Ok(crate::livepatch::ini_mit_lua(t, "calciom_direktmatch.lua"))).unwrap();
        // the career's own sider.ini step (konfiguration): the old career keeps its folder, the new direct start comes first
        let cpk = std::env::var("CALCIOM_SIDER_KARRIERE").unwrap_or_else(|_| concat!("PE", "SMLiverpoolFC01").into());
        sider_ini_anwenden(&s, &s, |t| sider_ini_einrichten(t, &cpk, WELT_ROOT, &[], true)).unwrap();
        let ini = std::fs::read_to_string(s.join("sider.ini")).unwrap();
        let roots: Vec<&str> = ini.lines().map(|l| l.trim()).filter(|l| l.starts_with("cpk.root")).collect();
        assert!(roots[0].contains(DIRECT_ROOT) && roots[1].contains(&format!("\\{cpk}\"")), "{roots:?}");
        assert_eq!(ini.lines().filter(|l| l.trim_start().starts_with("lua.module = \"calciom_direktmatch.lua\"")).count(), 1);
        let aktiv = |z: &str| ini.lines().any(|l| { let t = l.trim_start(); !t.starts_with(';') && !t.starts_with('#') && t.contains(z) });
        assert!(!aktiv(concat!("PE", "SM_DirectMatch")) && !aktiv(concat!("\"pesm", "_direktmatch.lua")), "{ini}");
        assert!(s.join("livecpk").join(DIRECT_ROOT).join("common/script/flow/PreStartup.json").is_file());
        assert!(!s.join("modules").join(concat!("pesm", "_direktmatch.lua")).exists());
        assert!(ini.lines().count() >= vorher.lines().count() + 1, "only switched off, no line lost");
        eprintln!("{}", ini.lines().filter(|l| l.contains("cpk.root") || l.contains("_direktmatch")).take(12).collect::<Vec<_>>().join("\n"));
    }
}

/// t2-ecom's wishes (Discord 26.11.): a young first-team player back to the U19, the summer window switched off.
#[cfg(test)]
mod t2_wuensche {
    use super::*;
    #[test]
    fn u19_und_sommerfenster() {
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        let sq = c.squad();
        let (jung, alt) = (sq[0], sq[1]);
        c.world.players[jung].age = 18;
        c.world.players[alt].age = 25;
        c.xi = sq.iter().take(11).copied().collect();
        assert!(c.zur_u19(alt).is_err(), "too old");
        assert!(c.zur_u19(jung).is_ok() && c.world.players[jung].youth == 19 && !c.xi.contains(&jung) && !c.squad().contains(&jung));
        assert!(c.zur_u19(jung).is_err(), "already in the U19");
        c.world.day = 5;
        assert!(c.in_window().is_some());
        c.world.sommerfenster_aus = Some(c.world.season);
        assert!(c.in_window().is_none() && crate::transferki::fenster(&c.world, 0, 5).is_none(), "summer window shut for everyone");
        c.world.day = 191;
        assert!(c.in_window().is_some(), "the winter window stays");
        c.world.season += 1; c.world.day = 5;
        assert!(c.in_window().is_some(), "only this season");
    }
}

/// Fabian 26.11.: saving runs in the background and ends with the same file a normal save writes.
#[cfg(test)]
mod speichern_im_hintergrund {
    use super::*;
    /// A save from before 23.12. (Kai): put right on the first load, its old state kept once; saved, played on and loaded
    /// again nothing is corrected any more and the kept copy stays as it was.
    #[test]
    fn torwartwerte_einmal_mit_sicherung() {
        let _g = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = std::env::temp_dir().join(format!("calciom-torwartwerte-{}", std::process::id()));
        let vorher = std::env::var_os("CALCIOM_KARRIEREN");
        std::env::set_var("CALCIOM_KARRIEREN", &tmp);
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        c.save_name = "Torwartwerte".into(); // roh
        let p = c.world.players.iter().position(|p| p.pos == "RB" && p.team > 0).unwrap();
        {
            let pl = &mut c.world.players[p];
            pl.attrs = vec![70.0; 25];
            pl.attrs[20..].fill(49.0);
            pl.ovr = crate::pesdb::ovr(&pl.attrs, 3) - crate::pesdb::torwart_abzug(&pl.attrs, 3);
            pl.pot = pl.ovr + 4.0;
        }
        c.world.torwartwerte_neu = false;
        c.save().unwrap();
        let (pfad, kopie) = (c.save_path(), tmp.join("sicherungen/Torwartwerte.vor-torwartwerte.json"));
        let alt = std::fs::read(&pfad).unwrap();
        let mut a = load(&pfad).unwrap();
        let (x, y) = (&c.world.players[p], &a.world.players[p]);
        assert!(y.ovr > x.ovr + 11.0 && y.pot > x.pot + 11.0, "{} {}", x.ovr, y.ovr);
        assert_eq!(std::fs::read(&pfad).unwrap(), alt, "loading alone writes nothing into the save");
        assert_eq!(std::fs::read(&kopie).unwrap(), alt);
        // even a strength that looks like the old formula again is left alone now
        a.world.players[p].ovr = x.ovr;
        a.save().unwrap();
        let b = load(&pfad).unwrap();
        assert!(b.world.torwartwerte_neu);
        assert_eq!(b.world.players[p].ovr, x.ovr, "once per save");
        // an older state put back is corrected again, the first copy stays
        c.world.day += 1;
        c.save().unwrap();
        assert!(load(&pfad).unwrap().world.players[p].ovr > x.ovr + 11.0);
        assert_eq!(std::fs::read(&kopie).unwrap(), alt, "never overwritten");
        assert_eq!(list_saves(), vec![pfad.clone()], "the copy is no career of its own");
        match vorher { Some(v) => std::env::set_var("CALCIOM_KARRIEREN", v), None => std::env::remove_var("CALCIOM_KARRIEREN") }
        let _ = std::fs::remove_dir_all(&tmp);
    }
    #[test]
    fn schreibt_wie_save() {
        let _g = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // never into the person's careers
        let tmp = std::env::temp_dir().join(format!("calciom-hintergrund-{}", std::process::id()));
        let vorher = std::env::var_os("CALCIOM_KARRIEREN");
        std::env::set_var("CALCIOM_KARRIEREN", &tmp);
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        c.save_name = format!("Hintergrund{}", std::process::id());
        c.save_hintergrund(true);
        for _ in 0..200 { if SPEICHERT.load(std::sync::atomic::Ordering::Relaxed) == 0 { break; } std::thread::sleep(std::time::Duration::from_millis(50)); }
        let _w = SCHREIBEN.lock().unwrap_or_else(|e| e.into_inner()); // the thread is done writing
        let geladen = load(&c.save_path());
        // a save that cannot be written is reported (QA-3): a folder sits where the file should go
        drop(_w);
        SPEICHERFEHLER.lock().unwrap().take();
        c.save_name = "Blockiert".into();
        std::fs::create_dir_all(c.save_path().join("x")).unwrap();
        c.save_hintergrund(false);
        for _ in 0..200 { if SPEICHERT.load(std::sync::atomic::Ordering::Relaxed) == 0 { break; } std::thread::sleep(std::time::Duration::from_millis(50)); }
        let fehler = SPEICHERFEHLER.lock().unwrap().take();
        c.save_name = format!("Hintergrund{}", std::process::id());
        match vorher { Some(v) => std::env::set_var("CALCIOM_KARRIEREN", v), None => std::env::remove_var("CALCIOM_KARRIEREN") }
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(fehler.is_some_and(|f| f.contains("Blockiert")), "a failed background save is reported");
        let geladen = geladen.expect("the background save reads back");
        assert_eq!((geladen.save_name.clone(), geladen.world.day), (c.save_name.clone(), c.world.day));
    }
}

#[cfg(test)]
pub mod amateurpokal {
    use super::*;
    /// A career whose club has a cup tie against an amateur club ahead, on the day before it: (career, cup, fixture).
    pub fn karriere() -> (Career, usize, Fixture) {
        let w = crate::world::testwelt(5);
        let (ci, f) = w.cups.iter().enumerate().find_map(|(ci, k)| k.fx.iter().find(|x| x.stage >= 20 && x.leg == 0 && x.f.hg < 0 && w.ist_amateur(x.f.h) != w.ist_amateur(x.f.a)).map(|x| (ci, x.f))).expect("a tie against an amateur club");
        let own = if w.ist_amateur(f.h) { f.a } else { f.h };
        let mut c = Career::new(w, own, "Test");
        c.world.day = f.day - 1;
        (c, ci, f)
    }
    fn eintrag(c: &Career, f: &Fixture) -> Option<Fixture> { c.simulierte_spiele().into_iter().map(|x| x.1.f).find(|x| (x.day, x.h, x.a) == (f.day, f.h, f.a)) }
    /// Copa del Rey, Castellón against Ibiza (user report, 12/2026): the own tie was simulated without a word. It is in the
    /// calendar's list before and after, brings one message with the result, and never counts as a match to play.
    #[test]
    fn simuliertes_pokalspiel_steht_im_kalender() {
        let (c, _, f) = karriere();
        // a running save has it too
        let mut c: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert!(eintrag(&c, &f).is_some_and(|x| x.hg < 0), "in the calendar before the match");
        let gleich = |x: &Fixture| (x.day, x.h, x.a) == (f.day, f.h, f.a);
        assert!(!c.own_fixtures().iter().any(|x| gleich(&x.1)) && !c.next_match().is_some_and(|x| gleich(&x)));
        assert!(!c.next_termin().is_some_and(|t| gleich(&c.fixture(t))), "not the next match for FL27");
        c.world.day = f.day;
        assert!(c.today_match().is_none(), "no match day");
        let ab = c.msg_id;
        c.end_day().unwrap();
        let x = eintrag(&c, &f).unwrap();
        assert!(x.hg >= 0 && !c.own_fixtures().iter().any(|x| gleich(&x.1)), "the result, still no own match");
        let titel = crate::tf!("ui.post.ergebnis_text", c.world.club(f.h).name, x.hg, x.ag, c.world.club(f.a).name);
        assert_eq!(c.inbox.iter().filter(|m| m.id > ab && m.title.starts_with(&titel) && m.action == Action::None).count(), 1, "one message with the result");
    }
    /// Who goes through: on penalties, over two legs only after the second, nothing after a first leg.
    #[test]
    fn meldung_nennt_das_weiterkommen() {
        let (mut c, ci, f) = karriere();
        let i = c.world.cups[ci].fx.iter().position(|x| (x.f.day, x.f.h, x.f.a) == (f.day, f.h, f.a)).unwrap();
        let heim = f.h == c.own;
        let [weiter, aus] = ["ui.simspiel.weiter", "ui.simspiel.aus"].map(crate::inhalt::t);
        for sieg in [true, false] {
            let x = &mut c.world.cups[ci].fx[i];
            (x.f.hg, x.f.ag, x.pens) = (1, 1, Some(if sieg == heim { (4, 3) } else { (3, 4) }));
            let (ph, pa) = x.pens.unwrap();
            c.simuliertes_spiel_melden(ci, f);
            let m = &c.inbox[0];
            assert!(m.body.ends_with(if sieg { weiter } else { aus }) && m.title.contains(crate::tf!("ui.vk.elfmeter", ph, pa).as_str()), "{} / {}", m.title, m.body);
        }
        // the same club at home in the first leg, away in the second: 1:0 and 0:3
        let x = &mut c.world.cups[ci].fx[i];
        (x.f.hg, x.f.ag, x.pens, x.stage, x.leg) = (1, 0, None, 33, 1);
        let mut rueck = x.clone();
        (rueck.f.h, rueck.f.a, rueck.f.hg, rueck.f.ag, rueck.f.day, rueck.leg) = (f.a, f.h, 3, 0, f.day + 7, 2);
        c.world.cups[ci].fx.push(rueck.clone());
        c.simuliertes_spiel_melden(ci, f);
        assert!(!c.inbox[0].body.contains(weiter) && !c.inbox[0].body.contains(aus), "{}", c.inbox[0].body);
        c.simuliertes_spiel_melden(ci, rueck.f);
        assert!(c.inbox[0].body.ends_with(if heim { aus } else { weiter }), "{}", c.inbox[0].body);
    }
    /// "The next month" after a start in mid-season crashed on such a tie, its club has no real index.
    #[test]
    fn naechster_monat_mit_amateurverein() {
        let (c, _, f) = karriere();
        let (_, text) = c.spielplan_monat(c.world.day).expect("matches to come");
        let g = &c.world.club(if f.h == c.own { f.a } else { f.h }).name;
        assert!(text.lines().any(|z| z.contains(g.as_str()) && z.contains(crate::inhalt::t("ui.kal.simuliert"))), "{text}");
    }
    /// A save from before 23.12. with its old fixture list and such a tie ahead: the list becomes the next month while
    /// loading, and the career opens.
    #[test]
    fn alter_spielplan_mit_amateurverein_laedt() {
        let (mut c, ci, f) = karriere();
        let l = c.league();
        let start = c.world.leagues[l].fixtures.iter().filter(|x| x.h == c.own || x.a == c.own).map(|x| x.day).min().unwrap();
        // the list as it was sent then, dated after the opener, the tie three days later
        c.inbox.clear();
        c.world.day = 0;
        c.spielplan_melden();
        assert!(c.inbox.len() == 1 && c.inbox[0].karte.is_empty(), "the whole list, opener on day {start}");
        (c.inbox[0].day, c.world.day) = (start + 7, start + 8);
        c.world.cups[ci].fx.iter_mut().find(|x| (x.f.day, x.f.h, x.f.a) == (f.day, f.h, f.a)).unwrap().f.day = start + 10;
        let g = c.world.club(if f.h == c.own { f.a } else { f.h }).name.clone();
        let datei = std::env::temp_dir().join(format!("calciom-spielplan-amateur-{}.json", std::process::id()));
        std::fs::write(&datei, serde_json::to_vec(&c).unwrap()).unwrap();
        let geladen = load(&datei);
        let _ = std::fs::remove_file(&datei);
        let c = geladen.unwrap();
        let m = c.inbox.iter().find(|m| m.karte == "spielplan").expect("the old list became the next month");
        assert!(m.body.lines().any(|z| z.contains(g.as_str()) && z.contains(crate::inhalt::t("ui.kal.simuliert"))), "{}", m.body);
    }
}
#[cfg(test)]
mod vergangene_spiele {
    use super::*;
    /// "Away vs SOC · in 4294967288 days": an own league match without a result eight days back counted as the next one,
    /// f.day - today as u32. It is no next match, and loading the save gives it a day to come, for every club.
    #[test]
    fn liegengebliebenes_ligaspiel() {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        let l = c.league();
        let mein = |f: &Fixture| f.h == 0 || f.a == 0;
        let mut tage: Vec<u32> = c.world.leagues[l].fixtures.iter().filter(|f| mein(f)).map(|f| f.day).collect();
        tage.sort_unstable();
        // everything played but the own second match
        let heute = tage[5] + 1;
        let i = c.world.leagues[l].fixtures.iter().position(|f| mein(f) && f.day == tage[1]).unwrap();
        for lg in &mut c.world.leagues { for f in lg.fixtures.iter_mut().filter(|f| f.day < heute) { (f.hg, f.ag) = (1, 0); } }
        for x in c.world.cups.iter_mut().flat_map(|k| k.fx.iter_mut()).filter(|x| x.f.day < heute) { (x.f.hg, x.f.ag) = (1, 0); }
        let f = &mut c.world.leagues[l].fixtures[i];
        (f.hg, f.ag) = (-1, -1);
        let (h, a) = (f.h, f.a);
        c.world.day = heute;
        assert!(c.next_match().is_some_and(|f| f.day >= heute), "the next match is one to come");
        assert!(c.next_termin().is_some_and(|t| c.fixture(t).day >= heute), "so is the one FL27 gets");
        let zahl = c.world.leagues[l].fixtures.len();
        let datei = std::env::temp_dir().join(format!("calciom-liegengeblieben-{}.json", std::process::id()));
        std::fs::write(&datei, serde_json::to_vec(&c).unwrap()).unwrap();
        let geladen = load(&datei);
        let _ = std::fs::remove_file(&datei);
        let c = geladen.unwrap();
        let fx = &c.world.leagues[l].fixtures;
        assert_eq!(fx.len(), zahl);
        let f = fx.iter().find(|f| (f.h, f.a) == (h, a)).unwrap();
        assert!(f.hg < 0 && f.day > heute, "set anew: day {} on day {heute}", f.day);
        assert!(c.world.leagues.iter().all(|x| x.ohne_spiele() || !x.fixtures.iter().any(|f| f.hg < 0 && f.day < heute)), "nothing left behind");
        for t in [h, a] { assert_eq!(c.world.leagues[l].fixtures.iter().filter(|x| x.day == f.day && (x.h == t || x.a == t)).count(), 1, "one match that day"); }
    }
    /// Where two saved states differ: path, before, after.
    fn vergleich(pfad: String, a: &serde_json::Value, b: &serde_json::Value, aus: &mut Vec<String>) {
        use serde_json::Value::{Array, Object};
        match (a, b) {
            _ if a == b => {}
            (Object(x), Object(y)) => for k in x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))) {
                vergleich(format!("{pfad}/{k}"), x.get(k).unwrap_or(&serde_json::Value::Null), y.get(k).unwrap_or(&serde_json::Value::Null), aus);
            },
            (Array(x), Array(y)) if x.len() == y.len() => for (i, (p, q)) in x.iter().zip(y).enumerate() { vergleich(format!("{pfad}/{i}"), p, q, aus); },
            _ => { let kurz = |v: &serde_json::Value| v.to_string().chars().take(120).collect::<String>(); aus.push(format!("{pfad}: {} -> {}", kurz(a), kurz(b))) }
        }
    }
    /// The whole career compared; the players one by one, a big save as one tree would not fit into the memory twice.
    fn unterschiede(a: &mut Career, b: &mut Career) -> Vec<String> {
        let (pa, pb) = (std::mem::take(&mut a.world.players), std::mem::take(&mut b.world.players));
        let wert = |c: &Career| serde_json::to_value(c).unwrap();
        let mut aus = vec![];
        vergleich(String::new(), &wert(a), &wert(b), &mut aus);
        if pa.len() != pb.len() { aus.push(format!("/world/players: {} -> {}", pa.len(), pb.len())); }
        for (i, (p, q)) in pa.iter().zip(&pb).enumerate() { vergleich(format!("/world/players/{i}"), &serde_json::to_value(p).unwrap(), &serde_json::to_value(q).unwrap(), &mut aus); }
        (a.world.players, b.world.players) = (pa, pb);
        aus
    }
    /// The repair as load runs it.
    fn reparieren(c: &mut Career) -> usize {
        let heute = c.world.day;
        (0..c.world.leagues.len()).map(|l| c.world.vergangene_nachsetzen(l, heute, heute + 2)).sum()
    }
    /// In mid-season on a match day of the own league: everything before today played, today's matches still open.
    fn mitten_drin() -> Career {
        let mut c = Career::new(crate::world::testwelt(5), 0, "Test");
        let l = c.league();
        let mut tage: Vec<u32> = c.world.leagues[l].fixtures.iter().filter(|f| f.h == c.own || f.a == c.own).map(|f| f.day).collect();
        tage.sort_unstable();
        let heute = tage[5];
        for f in c.world.leagues.iter_mut().flat_map(|l| l.fixtures.iter_mut()).filter(|f| f.day < heute) { (f.hg, f.ag) = (1, 0); }
        for x in c.world.cups.iter_mut().flat_map(|k| k.fx.iter_mut()).filter(|x| x.f.day < heute) { (x.f.hg, x.f.ag) = (1, 0); }
        c.world.day = heute;
        c
    }
    /// Takes the result from a played match of league `l`; its number.
    fn liegen_lassen(c: &mut Career, l: usize) -> usize {
        let i = c.world.leagues[l].fixtures.iter().position(|f| f.hg >= 0 && f.day < c.world.day).expect("a played match");
        (c.world.leagues[l].fixtures[i].hg, c.world.leagues[l].fixtures[i].ag) = (-1, -1);
        i
    }
    /// Nothing left behind: not a byte of the career changes, today's open match included.
    #[test]
    fn gesunder_stand_unveraendert() {
        let mut c = mitten_drin();
        assert!(c.world.leagues[c.league()].fixtures.iter().any(|f| f.day == c.world.day && f.hg < 0), "a match of today is open");
        let mut vorher = c.clone();
        assert_eq!(reparieren(&mut c), 0);
        assert_eq!(unterschiede(&mut vorher, &mut c), Vec::<String>::new());
    }
    /// Only day and kick-off of the matches left behind change: no result, no other match, no cup tie (not even one left
    /// behind), no message, no random number. A second repair finds nothing.
    #[test]
    fn nur_die_termine_der_liegengebliebenen() {
        let mut c = mitten_drin();
        let own = c.league();
        let ligen: Vec<usize> = (0..c.world.leagues.len()).filter(|&l| l == own || c.world.leagues[l].fixtures.iter().any(|f| f.day < c.world.day)).take(3).collect();
        let weg: Vec<(usize, usize)> = ligen.iter().map(|&l| (l, liegen_lassen(&mut c, l))).collect();
        let ci = c.world.cups.iter().position(|k| !k.fx.is_empty()).unwrap();
        let pokal = c.world.cups[ci].fx[0].clone();
        c.world.cups[ci].fx.push(crate::cups::CupFx { f: Fixture { day: c.world.day - 1, hg: -1, ag: -1, ..pokal.f }, ..pokal });
        let mut vorher = c.clone();
        assert_eq!(reparieren(&mut c), weg.len());
        let erlaubt: Vec<String> = weg.iter().flat_map(|(l, i)| ["day", "zeit"].map(|k| format!("/world/leagues/{l}/fixtures/{i}/{k}: "))).collect();
        let anders = unterschiede(&mut vorher, &mut c);
        assert!(anders.iter().all(|z| erlaubt.iter().any(|e| z.starts_with(e.as_str()))), "{anders:?}");
        // a day of rest for both clubs, cup ties counted
        for &(l, i) in &weg {
            let f = c.world.leagues[l].fixtures[i];
            assert!(f.hg < 0 && f.day >= c.world.day + 2);
            let nah = c.world.leagues.iter().flat_map(|x| x.fixtures.iter()).chain(c.world.cups.iter().flat_map(|k| k.fx.iter().map(|x| &x.f)))
                .filter(|x| x.day.abs_diff(f.day) <= 1 && [x.h, x.a].iter().any(|t| [f.h, f.a].contains(t))).count();
            assert_eq!(nah, 1, "only the match itself around day {}", f.day);
        }
        let mut einmal = c.clone();
        assert_eq!(reparieren(&mut c), 0);
        assert_eq!(unterschiede(&mut einmal, &mut c), Vec::<String>::new());
    }
    /// Loaded, saved and loaded again: the same calendar, messages and random numbers as after the first loading.
    #[test]
    fn zweimal_geladen_gleich() {
        let mut c = mitten_drin();
        let l = c.league();
        liegen_lassen(&mut c, l);
        let datei = std::env::temp_dir().join(format!("calciom-zweimal-{}.json", std::process::id()));
        let laden = |c: &Career| { std::fs::write(&datei, serde_json::to_vec(c).unwrap()).unwrap(); load(&datei).unwrap() };
        let mut eins = laden(&c);
        let mut zwei = laden(&eins);
        let _ = std::fs::remove_file(&datei);
        assert!(!eins.world.leagues[l].fixtures.iter().any(|f| f.hg < 0 && f.day < eins.world.day), "repaired by the first");
        let anders: Vec<String> = unterschiede(&mut eins, &mut zwei).into_iter().filter(|z| ["/world/leagues/", "/world/cups/", "/world/rng", "/world/day", "/inbox", "/results"].iter().any(|p| z.starts_with(p))).collect();
        assert_eq!(anders, Vec::<String>::new());
    }
    /// Apertura and Clausura are told apart by the day: a match goes to a free day of its own half or stays.
    #[test]
    fn halbserie_bleibt_halbserie() {
        for vorbei in [false, true] {
            let mut c = mitten_drin();
            let (l, heute) = (c.league(), c.world.day);
            let i = liegen_lassen(&mut c, l);
            let alt = c.world.leagues[l].fixtures[i].day;
            let bis = if vorbei { heute - 1 } else { heute + 60 };
            c.world.leagues[l].turniere = vec![crate::turniere::Turnier { von: 0, bis, ..Default::default() }, crate::turniere::Turnier { von: bis + 1, bis: 361, ..Default::default() }];
            assert_eq!(reparieren(&mut c), !vorbei as usize);
            let d = c.world.leagues[l].fixtures[i].day;
            assert!(if vorbei { d == alt } else { d > heute && d <= bis }, "day {alt} -> {d}, half until {bis}");
            assert!(c.next_match().is_some_and(|f| f.day >= heute));
        }
    }
    /// tools/liegengeblieben_pruefen.sh: a copy of a real career, loaded and saved twice; then the same with one league
    /// match left behind on purpose. Prints every difference, writes only into the copy's folder.
    #[test]
    #[ignore]
    fn pruefweg_kopie() {
        let ordner = std::path::PathBuf::from(std::env::var("CALCIOM_KARRIEREN").expect("CALCIOM_KARRIEREN")).canonicalize().unwrap();
        let datei = std::path::PathBuf::from(std::env::var("CALCIOM_KOPIE").expect("CALCIOM_KOPIE")).canonicalize().unwrap();
        assert!(datei.starts_with(&ordner) && !ordner.to_string_lossy().contains(".local/share"), "only a copy in a folder of its own"); // roh
        let zeigen = |was: &str, v: &[String]| { eprintln!("\n== {was}: {}", v.len()); for z in v.iter().take(60) { eprintln!("   {z}"); } };
        let schreiben = |c: &Career, n: &str| { let p = ordner.join(n); std::fs::write(&p, serde_json::to_vec(c).unwrap()).unwrap(); p };
        let offen = |c: &Career| c.world.leagues.iter().filter(|l| !l.ohne_spiele()).flat_map(|l| l.fixtures.iter()).filter(|f| f.hg < 0 && f.day < c.world.day).count();

        let mut roh: Career = serde_json::from_slice(&std::fs::read(&datei).unwrap()).unwrap();
        assert!(!roh.club().name.contains("Sunderland"));
        eprintln!("{} day {}, league matches left behind: {}", roh.club().name, roh.world.day, offen(&roh));
        let gesund = offen(&roh) == 0;
        let mut eins = load(&datei).unwrap();
        zeigen("file -> first loading (all of load's additions)", &unterschiede(&mut roh, &mut eins));
        drop(roh);
        let mut zwei = load(&schreiben(&eins, "eins.json")).unwrap();
        let nochmal = unterschiede(&mut eins, &mut zwei);
        zeigen("first -> second loading", &nochmal);
        drop(eins);
        let mut vorher = zwei.clone();
        assert_eq!(reparieren(&mut zwei), 0);
        assert_eq!(unterschiede(&mut vorher, &mut zwei), Vec::<String>::new(), "the repair leaves a healthy career alone");
        drop(vorher);

        // the second copy: a played match of the own league without its result
        let l = zwei.league();
        let i = liegen_lassen(&mut zwei, l);
        let f = zwei.world.leagues[l].fixtures[i];
        eprintln!("\nleft behind: {} - {}, day {}", zwei.world.club(f.h).name, zwei.world.club(f.a).name, f.day);
        let mut heil = load(&schreiben(&zwei, "liegen.json")).unwrap();
        let anders = unterschiede(&mut zwei, &mut heil);
        zeigen("left behind -> loaded", &anders);
        drop(zwei);
        let mut wieder = load(&schreiben(&heil, "heil.json")).unwrap();
        let zuletzt = unterschiede(&mut heil, &mut wieder);
        zeigen("repaired -> loaded again", &zuletzt);

        // what a second loading changes on its own (nochmal) is not the repair's
        let eigen = format!("/world/leagues/{l}/fixtures/{i}/");
        let spiele = |v: &[String]| v.iter().filter(|z| (z.starts_with("/world/leagues/") && z.contains("/fixtures/") || z.starts_with("/world/cups/") || z.starts_with("/world/rng") || z.starts_with("/inbox") || z.starts_with("/results")) && !z.starts_with(&eigen)).cloned().collect::<Vec<_>>();
        assert!(anders.iter().any(|z| z.starts_with(&format!("{eigen}day: "))) && offen(&heil) == 0, "repaired");
        assert_eq!(spiele(&anders), Vec::<String>::new(), "only the match left behind moved");
        assert_eq!(zuletzt.iter().filter(|z| z.starts_with(&eigen)).count(), 0, "and stays there");
        assert_eq!(spiele(&zuletzt), Vec::<String>::new());
        if gesund { assert_eq!(spiele(&nochmal), Vec::<String>::new()); }
        eprintln!("\nOK");
    }
    /// A match of today and played ones keep their day; only the one left behind moves.
    #[test]
    fn nur_vergangene_ohne_ergebnis() {
        let mut w = crate::world::testwelt(5);
        let mut tage: Vec<u32> = w.leagues[0].fixtures.iter().map(|f| f.day).collect();
        tage.sort_unstable();
        tage.dedup();
        w.day = tage[3];
        for f in w.leagues[0].fixtures.iter_mut().filter(|f| f.day < tage[3]) { (f.hg, f.ag) = (0, 0); }
        assert_eq!(w.vergangene_nachsetzen(0, tage[3], tage[3] + 1), 0, "a normal season has none");
        let i = w.leagues[0].fixtures.iter().position(|f| f.day == tage[0]).unwrap();
        (w.leagues[0].fixtures[i].hg, w.leagues[0].fixtures[i].ag) = (-1, -1);
        let vorher: Vec<u32> = w.leagues[0].fixtures.iter().map(|f| f.day).collect();
        assert_eq!(w.vergangene_nachsetzen(0, tage[3], tage[3] + 1), 1);
        for (k, f) in w.leagues[0].fixtures.iter().enumerate() { if k == i { assert!(f.day > tage[3]) } else { assert_eq!(f.day, vorher[k]) } }
    }
}
