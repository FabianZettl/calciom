//! Paket 3j: finances, sponsors, stadium and facilities of the own club (Mechanik-Übergabe §13, vereinswelt.toml).
//! Other clubs keep the world's money (sim/geld.py: tv, gate, comm per club).
use crate::game::*;
use crate::mensch::{arr, zufall};
use crate::regeln::f;
use crate::world::*;
use serde::{Deserialize, Serialize};

pub const ANLAGEN: [&str; 5] = [crate::id("stadion"), crate::id("fanshop"), crate::id("training"), crate::id("jugend"), crate::id("medizin")];
pub fn anlagen_de_t() -> [&'static str; 5] { [crate::inhalt::t("verein.stadion"), crate::inhalt::t("vw.merch.fanshop"), crate::inhalt::t("ui.wirtschaft.trainingszentrum"), crate::inhalt::t("ui.wirtschaft.jugendzentrum"), crate::inhalt::t("ui.wirtschaft.medizinische_abteilung")] }
/// The sponsor pyramid (Fabian 24.11.): main (shirt) sponsor, kit supplier, stadium name, two secondary sponsors and four
/// small partners on the boards; the places per kind in vereinswelt.toml [sponsor.plaetze].
pub const SPONSOR_ARTEN: [&str; 5] = [crate::id("trikot"), crate::id("ausruester"), crate::id("stadion"), crate::id("neben"), crate::id("bande")];
pub fn sponsor_de_t() -> [&'static str; 5] { [crate::inhalt::t("mk.rolle.trikot"), crate::inhalt::t("mk.rolle.ausruester"), crate::inhalt::t("ui.wirtschaft.stadionname"), crate::inhalt::t("ui.sponsor.neben"), crate::inhalt::t("ui.sponsor.bande")] }
/// Places of a sponsor kind in the pyramid.
pub fn plaetze(art: u8) -> usize { crate::regeln::wert_oder("vereinswelt", &format!("sponsor.plaetze.{}", SPONSOR_ARTEN[art as usize])).and_then(|x| x.as_u64()).unwrap_or(1) as usize } // roh
/// A brand of the shared sponsor database (assets/regeln/sponsoren.toml; a mod pack replaces `sponsor` or adds `zusatz`).
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Marke { pub name: String, pub land: String, pub ligen: Vec<u8>, pub groesse: String, pub branche: String, pub arten: Vec<String>, pub budget: f64, pub beschreibung: String, pub logo: String }
pub const GROESSEN: [&str; 5] = [crate::id("lokal"), crate::id("regional"), crate::id("national"), crate::id("international"), crate::id("global")];
impl Marke { pub fn stufe(&self) -> usize { GROESSEN.iter().position(|g| *g == self.groesse).unwrap_or(0) } }
/// All brands, read once (the rules never change while running).
pub fn sponsor_db() -> &'static [Marke] {
    static DB: std::sync::OnceLock<Vec<Marke>> = std::sync::OnceLock::new();
    DB.get_or_init(|| [crate::id("sponsor"), crate::id("zusatz")].iter().flat_map(|k| marken_aus(crate::regeln::wert_oder("sponsoren", k))).collect())
}
/// The brands of one `[[sponsor]]` list (a broken entry is skipped, not the whole list).
pub fn marken_aus(v: Option<&serde_json::Value>) -> Vec<Marke> { v.and_then(|x| x.as_array()).into_iter().flatten().filter_map(|x| serde_json::from_value::<Marke>(x.clone()).ok()).filter(|m| !m.name.is_empty()).collect() }
/// The brand of a sponsor name (description, logo), if the database has it.
pub fn marke(name: &str) -> Option<&'static Marke> { sponsor_db().iter().find(|m| m.name == name) }
/// Brands that fit a club for a kind of place: the kind, the country (or any), the league level (or any) and the size
/// (the club's size down to `spanne` sizes below; `locker`: any size up to one above the club, the fallback). The club's own country comes first; brands
/// for any country join when they are big (international, global) or the country has too few.
pub fn passende_marken<'a>(db: &'a [Marke], art: u8, land: &str, stufe: u8, groesse: usize, locker: bool, belegt: &dyn Fn(&str) -> bool) -> Vec<&'a Marke> {
    let k = SPONSOR_ARTEN[art as usize];
    let spanne = crate::mensch::arr("vereinswelt", "sponsor.spanne").get(art as usize).and_then(|x| x.as_u64()).unwrap_or(1) as usize; // roh
    let passt = |m: &&Marke| m.arten.iter().any(|a| a == k) && (m.ligen.is_empty() || stufe == 0 || m.ligen.contains(&stufe)) && (if locker { m.stufe() <= groesse + 1 } else { m.stufe() <= groesse && m.stufe() + spanne >= groesse }) && !belegt(&m.name);
    let heim: Vec<&Marke> = db.iter().filter(|m| !m.land.is_empty() && m.land == land).filter(passt).collect();
    let welt = db.iter().filter(|m| m.land.is_empty() && (m.stufe() >= 3 || heim.len() < 3)).filter(passt);
    heim.iter().copied().chain(welt).collect()
}
/// The bonus conditions of a contract (`Sponsor::bedingung`: kind, place): 0 the board's season goal (old contracts),
/// 1 league place X or better, 2 cup quarter-final, 3 qualified for Europe, 4 avoid relegation, 5 the league title.
pub const BEDINGUNGEN: [&str; 6] = [crate::id("ziel"), crate::id("platz"), crate::id("pokal"), crate::id("europa"), crate::id("klassenerhalt"), crate::id("titel")];
/// The condition in words.
pub fn bedingung_text(b: (u8, u8)) -> String { crate::tf!(&format!("ui.sponsor.bed.{}", BEDINGUNGEN[(b.0 as usize).min(5)]), b.1) } // roh
/// Is the condition met? (rank 0 = not in the table: only the old season goal counts it as met, as before)
pub fn bedingung_erfuellt(b: (u8, u8), rank: usize, goal: usize, teams: usize, ab: usize, pokal_vf: bool, europa: bool, meister: bool) -> bool {
    match b.0 {
        0 => rank <= goal,
        1 => rank > 0 && rank <= b.1 as usize,
        2 => pokal_vf,
        3 => europa,
        4 => rank > 0 && rank + ab <= teams,
        _ => meister,
    }
}
/// Where a contract's bonus goes (`Sponsor::ziel`): the club account, or also into the transfer, wage or infrastructure pot.
pub fn ziel_t(z: u8) -> &'static str { crate::inhalt::t(&format!("ui.sponsor.ziel.{}", z.min(3))) } // roh

#[derive(Serialize, Deserialize, Clone)]
pub struct Sponsor { pub art: u8, pub name: String, pub jahr: f64, pub bis: u32, pub bonus: f64, pub frist: u32, #[serde(default)] pub versucht: bool,
    /// The own proposal on the sliders (percent on the yearly sum, years, bonus in percent of the sum; years 0 = untouched) and the rounds lost.
    #[serde(default)] pub wunsch: (i32, u32, i32), #[serde(default)] pub runde: u8,
    /// The bonus condition (kind, place; BEDINGUNGEN) and where the bonus goes (0 account, 1 transfers, 2 wages, 3 infrastructure).
    #[serde(default)] pub bedingung: (u8, u8), #[serde(default)] pub ziel: u8 }

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Wirtschaft {
    pub an: bool,
    /// Facility levels 1…5 (stadium, fan shop, training, youth, medical).
    pub stufen: [u8; 5],
    /// Start levels of training and youth above what the club's size gives: their upkeep is part of its normal budget.
    pub stufen_frei: u8,
    /// Building work: (facility, target level, abs day it is finished).
    pub bau: Vec<(usize, u8, u32)>,
    pub vertraege: Vec<Sponsor>,
    pub angebote: Vec<Sponsor>,
    pub angebot_monat: u32,
    /// Economic power, refreshed every month with the scale moved against it (`kraft_auffrischen`; the rank over all clubs is costly to compute every frame).
    pub kraft: f64,
    /// Scale of all money values (budget_start.py massstab): the formulas of vereinswelt.toml are made for a small
    /// club; the scale brings the revenue to wages / quota. Changes at most 25 % per season.
    pub massstab: f64,
    /// Operating income booked so far this season (snapshot) and the last three months (for the monthly calibration).
    pub ein_stand: f64,
    pub ein_monate: Vec<f64>,
    /// Levels of the stadium settings (stadionbetrieb.rs POSTEN; u8::MAX or missing = standard, the seat price is `ticket`).
    pub einst: Vec<u8>,
    /// The last home matches: (abs day, spectators, filling, net result).
    pub heimspiele: Vec<(u32, u32, f32, f64)>,
    /// Economy cases already opened (wirtschaftsvorgaenge.rs keys), planned bookings (month = abs/30, amount), last month's result.
    pub wv: Vec<String>,
    pub wv_plan: Vec<(u32, f64)>,
    pub wv_vormonat: Option<f64>,
    /// The investor above the pyramid (Fabian 24.11.) and the abs day of the last request.
    pub investor: Option<Investor>,
    pub investor_frage: u32,
    /// Financial fair play (ffp.rs).
    pub ffp: crate::ffp::Ffp,
}
/// An investor or owner: name, kind (0 state fund, 1 US private equity, 2 Asian group, 3 local entrepreneur), the money
/// he brings, his share in percent, since when.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Investor { pub name: String, pub typ: u8, pub summe: f64, pub anteil: u8, pub seit: u32 }

/// Booking lines that are no regular income (`betriebseinnahmen`).
const KEIN_BETRIEB: [&str; 12] = ["ui.game.abloesen_verkauf", "ui.rest3.abloesen_jugend", "ui.transfer.leihgebuehren", "ui.klausel.buchung_weiterverkauf", "ui.klausel.buchung_rueckkauf", "ui.game.praemien_europapokal", "vw.art.praemie_wettbewerb", "ui.ffp.tv_platz", "kr.auszahlung", "ui.bitte.zuschuss", "ui.vorb.antritt", "ui.lager.antritt"]; // roh
fn v(k: &str) -> f64 { f("vereinswelt", k) as f64 }
fn b(k: &str) -> f64 { f("budget_start", k) as f64 }
fn norm(x: f64, a: f64, z: f64) -> f64 { ((x - a) / (z - a)).clamp(0.0, 1.0) }

impl Career {
    /// Economic power = rank of squad strength among all clubs (0…1) to the power 3 (vereinswelt.toml ruf_potenz).
    pub fn kraft(&self) -> f64 { if self.wi.an { self.wi.kraft } else { self.kraft_neu() } }
    fn kraft_neu(&self) -> f64 {
        let own = crate::mensch::kaderstaerke(&self.world, self.own);
        let n = self.world.clubs.len().max(2);
        let unter = (0..n).filter(|&c| crate::mensch::kaderstaerke(&self.world, c) < own).count();
        ((unter as f64 / (n - 1) as f64).clamp(0.0, 1.0)).powf(v("verein.ruf_potenz"))
    }
    /// Money scale (1.0 = the plain values of vereinswelt.toml).
    pub fn skala(&self) -> f64 { if self.wi.massstab > 0.0 { self.wi.massstab } else { 1.0 } }
    /// Club size 0…1 (budget_start.py prestige): mean of the best 16 (62…84) 0.45, squad value (2 M…1 bn, log) 0.35, best player (65…92) 0.2.
    pub fn prestige(&self) -> f64 {
        let mut o: Vec<f64> = self.world.clubs[self.own].squad.iter().filter(|&&p| self.world.players[p].youth == 0).map(|&p| self.world.players[p].ovr as f64).collect();
        if o.is_empty() { return 0.0; }
        o.sort_by(|a, c| c.partial_cmp(a).unwrap());
        let n = o.len().min(16);
        let mw: f64 = self.world.clubs[self.own].squad.iter().map(|&p| self.world.players[p].value).sum();
        let st = norm(o[..n].iter().sum::<f64>() / n as f64, b("prestige.staerke.0"), b("prestige.staerke.1"));
        let sp = norm(o[0], b("prestige.spitze.0"), b("prestige.spitze.1"));
        let m = norm(mw.max(1.0).log10(), b("prestige.marktwert.0").log10(), b("prestige.marktwert.1").log10());
        b("prestige.gewicht.staerke") * st + b("prestige.gewicht.marktwert") * m + b("prestige.gewicht.spitze") * sp
    }
    /// Yearly revenue of an average club of this power at scale f (budget_start.py umsatz_formel): match days at
    /// fan mood 50 and normal prices, 1.7 home games a month, merchandising, TV without place bonus, sponsors.
    fn umsatz_formel(&self, f: f64) -> f64 {
        let k = self.kraft();
        let stufe = 1.0 + (k * 3.0).floor().min(2.0);
        let kap = self.stadion_plaetze().unwrap_or_else(|| (v("verein.kapazitaet_basis") + v("verein.kapazitaet_je_ruf") * k) * (1.0 + v("anlagen.kapazitaet_je_stufe") * (stufe - 1.0)));
        // like Vereinswelt._kalibrieren: the club's real mood and its real number of league home games
        let aus = (v("einnahmen.auslastung_basis") + v("einnahmen.auslastung_je_fan") * self.fans_eff() as f64 / 100.0).clamp(0.25, 1.0);
        let preis = (v("einnahmen.ticketpreis") + v("einnahmen.ticketpreis_je_ruf") * k) * f.sqrt();
        let heim = (self.world.leagues[self.league()].teams.len().max(2) - 1) as f64;
        let spieltag = kap * aus * preis * heim;
        let merch = self.fanbasis() * v("einnahmen.merch_je_fan_monat") * f * (1.0 + v("einnahmen.merch_je_fanshopstufe") * (stufe - 1.0)) * (0.7 + 0.6 * self.fans_eff() as f64 / 100.0) * 12.0;
        let tv = (v("einnahmen.tv_basis") + v("einnahmen.tv_je_ruf") * k) * f;
        let sp: f64 = SPONSOR_ARTEN.iter().enumerate().map(|(i, a)| v(&format!("sponsor.{a}")) * (1.0 + v("sponsor.je_ruf") * k) * f * plaetze(i as u8) as f64).sum();
        spieltag + merch + tv + sp
    }
    /// The scale that brings the formula revenue to wages / quota (quota 0.62 → 0.57 by prestige, corridor 0.55…0.62).
    pub fn massstab_ziel(&self) -> f64 {
        let gehalt = self.gehaelter();
        let q = self.quote_ziel();
        let ziel = (gehalt / q).clamp(gehalt / b("quote.korridor.1"), (gehalt / b("quote.korridor.0")).max(gehalt / q));
        let (mut lo, mut hi) = (b("budget.faktor_grenzen.0"), b("budget.faktor_grenzen.1"));
        for _ in 0..40 { let m = (lo * hi).sqrt(); if self.umsatz_formel(m) < ziel { lo = m; } else { hi = m; } }
        (lo * hi).sqrt()
    }
    /// Takes in the squad's economic power of today and moves the scale against it: the projected income stays, only its
    /// sources shift. What the club earns follows its wages alone, step by step (`massstab_monat`).
    fn kraft_auffrischen(&mut self) {
        let laufend = |c: &Career| (c.umsatz_prognose() - c.sponsoren_jahr()).max(1.0); // the contracts keep their sums
        let (vorher, s) = (laufend(self), self.skala());
        self.wi.kraft = self.kraft_neu();
        for _ in 0..12 { self.wi.massstab = (self.skala() * vorher / laufend(self)).clamp(b("budget.faktor_grenzen.0"), b("budget.faktor_grenzen.1")); }
        // the months kept at scale 1 are worth the same money at the new scale
        let f = s / self.skala();
        for x in &mut self.wi.ein_monate { *x *= f; }
    }
    /// The regular income. One-off and prize money must not count: the scale would take it back from TV, sponsors and tickets.
    /// The TV money's extra at the season's end is booked after the last snapshot and never gets here; its name is that of
    /// the monthly TV money in some languages, so it must not stand in this list.
    fn betriebseinnahmen(&self) -> f64 {
        let ohne = KEIN_BETRIEB.map(crate::inhalt::t);
        self.book.iter().filter(|(n, v)| *v > 0.0 && !ohne.contains(&n.as_str())).map(|x| x.1).sum()
    }
    /// Wages ÷ income the scale aims at (0.62 → 0.57 by prestige), below the league's own limit where there is one.
    fn quote_ziel(&self) -> f64 {
        let q = b("quote.mitte.0") + (b("quote.mitte.1") - b("quote.mitte.0")) * self.prestige();
        if self.gehaltsquote() < v("budget.gehaltsquote") { q.min(self.gehaltsquote() * 0.92) } else { q }
    }
    /// Monthly, like Vereinswelt._kalibrieren on the real bookings: the income of the last three months, as a year,
    /// against wages / quota; the scale moves at most 10 % a month (own decision, so the first season is right too).
    pub fn massstab_monat(&mut self) {
        let jetzt = self.betriebseinnahmen();
        let monat = if jetzt >= self.wi.ein_stand { jetzt - self.wi.ein_stand } else { jetzt };
        self.wi.ein_stand = jetzt;
        if monat <= 0.0 { return; }
        // a rolling year of months, each kept at scale 1 (income ÷ the scale it was earned with): lumpy months (sponsor
        // money, season tickets) and older months at another scale no longer make the calibration swing
        self.wi.ein_monate.push(monat / self.skala());
        if self.wi.ein_monate.len() > 12 { self.wi.ein_monate.remove(0); }
        if self.wi.ein_monate.len() < 2 { return; }
        let jahr_basis = self.wi.ein_monate.iter().sum::<f64>() / self.wi.ein_monate.len() as f64 * 12.0;
        let gehalt = self.gehaelter();
        let q = self.quote_ziel();
        if gehalt <= 0.0 || jahr_basis <= 0.0 { return; }
        let ziel = gehalt / q / jahr_basis;
        let s = self.skala();
        // the first half year may step ±25 %: the start value from the formula can be far off and must not carry a whole season
        let schritt = if self.wi.ein_monate.len() < 6 { 0.25 } else { 0.1 };
        self.wi.massstab = ziel.clamp(s * (1.0 - schritt), s * (1.0 + schritt)).clamp(b("budget.faktor_grenzen.0"), b("budget.faktor_grenzen.1"));
    }
    /// Season change: the scale follows its target by at most 25 % (budget.jahr_schritt).
    /// Season change: the book starts anew, so does the income snapshot.
    pub fn massstab_saison(&mut self) { self.wi.ein_stand = 0.0; self.kraft_auffrischen(); }
    pub fn wirtschaft_an(&mut self) {
        // an old save gets its ground on loading, with the capacity it had (stadion.rs)
        if self.wi.an { self.stadion_an(false); return; }
        let k = self.kraft_neu();
        self.wi.kraft = k;
        let s = (1.0 + (k * 3.0).round()).clamp(1.0, 3.0) as u8;
        self.wi.stufen = [s; 5];
        // training and youth start at the club's own standard (zentrum.rs), a former club keeps what was built there
        let (t, j) = self.world.zentrum_schaetzung(self.own);
        (self.wi.stufen[2], self.wi.stufen[3]) = (crate::zentrum::stufe(t), crate::zentrum::stufe(j));
        self.wi.stufen_frei = (self.wi.stufen[2] + self.wi.stufen[3]).saturating_sub(2 * s);
        if let Some(a) = self.world.anlagen.get(&self.club().id) { self.wi.stufen = *a; }
        // a new career: the real ground with its real capacity, before the money scale that counts its tickets
        self.wi.an = true;
        self.stadion_an(true);
        self.wi.massstab = self.massstab_ziel();
        self.wi.an = false;
        // own decision: the club starts with running contracts of the three kinds (middle offer, 2 years)
        // the pyramid starts full except the last two board places (offers for them come in the first months)
        for art in 0..SPONSOR_ARTEN.len() as u8 { for i in 0..plaetze(art).saturating_sub(if art == 4 { 2 } else { 0 }) { let mut o = self.sponsor_angebot(art, i, 9999); o.bis = self.world.season + 1; self.wi.vertraege.push(o); } }
        self.wi.an = true;
    }
    fn sponsor_angebot(&self, art: u8, i: usize, monat: u32) -> Sponsor {
        let z = |x: &str| zufall(&[crate::id("vw"), crate::id("sponsor"), &monat.to_string(), &art.to_string(), &i.to_string(), x]) as f64;
        let basis = v(&format!("sponsor.{}", SPONSOR_ARTEN[art as usize])) * (1.0 + v("sponsor.je_ruf") * self.kraft()) * self.skala();
        let lz = arr("vereinswelt", "sponsor.laufzeiten");
        let jahre = lz[(z(crate::id("l")) * lz.len() as f64) as usize % lz.len()].as_u64().unwrap() as u32;
        let jahr = round_money(basis * (0.85 + 0.3 * z(crate::id("h"))));
        // a brand of the database that fits the club and is not yet with it (running contracts and open offers);
        // nothing fits the size: any smaller one; nothing at all: a regional partner without a name
        let lg = &self.world.leagues[self.league()];
        let land = crate::nationen::schluessel(&lg.land);
        let belegt = |n: &str| self.wi.vertraege.iter().chain(self.wi.angebote.iter()).any(|s| s.name == n);
        let db = sponsor_db();
        let mut liste = passende_marken(db, art, land, lg.stufe, self.vereinsgroesse(), false, &belegt);
        if liste.is_empty() { liste = passende_marken(db, art, land, lg.stufe, self.vereinsgroesse(), true, &belegt); }
        let marke = (!liste.is_empty()).then(|| liste[(z(crate::id("n")) * liste.len() as f64) as usize % liste.len()]);
        let name = marke.map_or_else(|| crate::inhalt::t("ui.sponsor.regional").to_string(), |m| m.name.clone());
        // the brand pays at most its budget
        let jahr = marke.filter(|m| m.budget > 0.0).map_or(jahr, |m| jahr.min(round_money(m.budget)));
        let bedingung = self.sponsor_bedingung(z(crate::id("b")));
        let anteil = v(&format!("sponsor.bedingung.{}", if bedingung.0 == 1 && (bedingung.1 as usize) < self.club().goal_pos { crate::id("platz_schwer") } else { BEDINGUNGEN[bedingung.0 as usize] })); // roh
        Sponsor { art, name, jahr, bis: self.world.season + jahre - 1, bonus: round_money(jahr * anteil), frist: self.abs() + v("sponsor.frist_tage") as u32, versucht: false, wunsch: (0, 0, 0), runde: 0, bedingung, ziel: 0 }
    }
    /// The club's size for the sponsor database (0 local … 4 global) from its economic power.
    pub fn vereinsgroesse(&self) -> usize { let k = self.kraft(); arr("vereinswelt", "sponsor.groesse_ab").iter().filter(|g| g.as_f64().is_some_and(|g| k >= g)).count().clamp(1, 5) - 1 }
    /// A bonus condition that fits the club (roll `z` 0…1): the board's place or two better, the cup, Europe for the
    /// upper half, avoiding relegation for the small, the title only for the strong.
    fn sponsor_bedingung(&self, z: f64) -> (u8, u8) {
        let lg = &self.world.leagues[self.league()];
        let (ziel, n, ab) = (self.club().goal_pos.max(1), lg.teams.len(), lg.ab as usize);
        let mut b: Vec<(u8, u8)> = vec![(0, 0), (1, ziel.min(255) as u8)];
        if ziel > 2 { b.push((1, (ziel - 2) as u8)); }
        if lg.pokal.is_some() || self.world.cups.iter().any(|c| c.kind == 0 && !c.ist_supercup() && c.teams.contains(&self.own)) { b.push((2, 0)); }
        if ziel <= v("sponsor.europa_bis_ziel") as usize && lg.stufe <= 1 { b.push((3, 0)); }
        if ziel + ab + v("sponsor.klassenerhalt_abstand") as usize > n { b.push((4, 0)); }
        if ziel == 1 || self.vereinsgroesse() >= 4 { b.push((5, 0)); }
        b[(z * b.len() as f64) as usize % b.len()]
    }
    /// The ground's places: the model's while it counts (stadion.rs), else by power, facility level and a new arena.
    pub fn kapazitaet(&self) -> f64 { if let Some(k) = self.stadion_plaetze() { return k; } (v("verein.kapazitaet_basis") + v("verein.kapazitaet_je_ruf") * self.kraft()) * (1.0 + v("anlagen.kapazitaet_je_stufe") * (self.wi.stufen[0].max(1) as f64 - 1.0)) * self.neubau_faktor() }
    pub fn fanbasis(&self) -> f64 { v("verein.fanbasis") + v("verein.fanbasis_je_ruf") * self.kraft() }
    pub fn ticket_price(&self) -> f64 { (v("einnahmen.ticketpreis") + v("einnahmen.ticketpreis_je_ruf") * self.kraft()) * self.skala().sqrt() * arr("vereinswelt", "einnahmen.preisstufen")[self.ticket as usize].as_f64().unwrap() }
    pub fn capacity(&self) -> f64 { self.kapazitaet() }
    /// Share of seats sold in a league match (vereinswelt.toml einnahmen).
    pub fn attendance(&self) -> f64 { self.spiel_neutral().auslastung }
    pub fn merch_month(&self) -> f64 { self.fanbasis() * v("einnahmen.merch_je_fan_monat") * self.skala() * (1.0 + v("einnahmen.merch_je_fanshopstufe") * (self.wi.stufen[1].max(1) as f64 - 1.0)) * (0.7 + 0.6 * self.fans_eff() as f64 / 100.0) }
    fn tv_grund_monat(&self) -> f64 { (v("einnahmen.tv_basis") + v("einnahmen.tv_je_ruf") * self.kraft()) * self.skala() / 12.0 }
    pub fn tv_monat(&self) -> f64 {
        if self.feature("tv_platz") { return self.tv_grund_monat() * (1.0 + self.tv_platz_anteil()); } // roh
        let table = self.world.table(self.league());
        let lage = table.iter().position(|r| r.club == self.own).map(|i| 1.0 - i as f64 / (table.len().max(2) - 1) as f64).unwrap_or(0.5);
        (v("einnahmen.tv_basis") + v("einnahmen.tv_je_ruf") * self.kraft()) * self.skala() / 12.0 * (1.0 + v("einnahmen.tv_platzbonus") * lage)
    }
    pub fn betrieb_monat(&self) -> f64 {
        let k = self.kraft();
        // upkeep only for the levels above 1 (werte.py unterhalt_monat)
        let stufen = (self.wi.stufen.iter().map(|&s| (s as f64 - 1.0).max(0.0)).sum::<f64>() - self.wi.stufen_frei as f64).max(0.0);
        (v("ausgaben.betrieb_monat") + v("ausgaben.betrieb_monat_je_ruf") * k + (v("ausgaben.unterhalt_je_stufe_monat") + v("ausgaben.unterhalt_je_ruf") * k) * stufen) * self.skala()
    }
    pub fn sponsoren_jahr(&self) -> f64 { self.wi.vertraege.iter().map(|s| s.jahr).sum() }
    /// Projected yearly income (for the wage limit and the debt limit).
    pub fn umsatz_prognose(&self) -> f64 {
        let heim = (self.world.leagues[self.league()].teams.len().max(2) - 1) as f64;
        self.tv_monat() * 12.0 + self.merch_posten().0 * 12.0 + self.sponsoren_jahr() + heim * self.spiel_neutral().ein.iter().sum::<f64>()
    }
    /// Can the club take on a new yearly wage? Wages at most `gehalt_grenze` (62 % of the projected income plus the moved money); debts beyond 15 % block (vereinswelt.toml [budget]).
    pub fn rahmen_pruefen(&self, neues_gehalt: f64, altes: f64) -> Result<(), String> {
        let u = self.umsatz_prognose();
        if self.club().balance < -v("budget.schuldengrenze_anteil") * u { return Err(crate::inhalt::t("ui.wirtschaft.die_schulden_sind_zu_hoch").into()); }
        let summe = self.gehaelter() - altes + neues_gehalt;
        let grenze = self.gehalt_grenze();
        if summe > grenze { return Err(crate::tf!("ui.wirtschaft.das_gehalt_sprengt_den_rahmen", money(grenze))); }
        if !self.deckel_haelt(self.own, neues_gehalt, altes) { return Err(crate::tf!("ui.ffp.deckel", money(self.gehaltsdeckel(self.own).map_or(0.0, |x| x.0)))); }
        if let Some(g) = self.kaderkosten_gesperrt(neues_gehalt - altes) { return Err(crate::tf!("ui.ffp.kader_sperre", crate::ffp::prozent(g))); }
        Ok(())
    }
    /// Monthly bookings of the own club (§13) and sponsor offers, building work.
    pub fn wirtschaft_monat(&mut self) -> f64 {
        self.wirtschaft_an();
        self.kraft_auffrischen();
        self.massstab_monat();
        let tv = self.tv_monat();
        let sp = self.sponsoren_jahr() / 12.0;
        let (m, mk) = self.merch_posten();
        let vb = self.vip_betrieb();
        let b = self.betrieb_monat();
        // the share by place is booked on its own: it is success money and stays out of the money scale
        let platz = if self.feature("tv_platz") { tv - self.tv_grund_monat() } else { 0.0 }; // roh
        self.book(crate::inhalt::t("vw.mix.medien"), tv - platz);
        if platz != 0.0 { self.book(crate::inhalt::t("ui.ffp.tv_platz"), platz); }
        self.book(crate::inhalt::t("menu.marken.reiter.0"), sp);
        self.book(crate::inhalt::t("ui.pages.merchandising"), m);
        // the club shop's three best-selling shirts of the month, and a share of the shop's income for transfers
        // (ideas of other FL tools, 23.11.): fame of the player, his goals, a new signing sells extra
        {
            let abs = self.abs();
            let mut sq: Vec<(usize, f32)> = self.squad().into_iter().filter(|&p| self.world.players[p].youth == 0).map(|p| {
                let pl = &self.world.players[p];
                (p, pl.ovr + pl.goals as f32 * 1.5 + if abs < pl.joined + 60 { 6.0 } else { 0.0 } + crate::mensch::zufall(&["trikot", &pl.id.to_string(), &(abs / 30).to_string()]) * 4.0) // roh
            }).collect();
            sq.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            let top: Vec<String> = sq.iter().take(3).map(|x| { let pl = &self.world.players[x.0]; format!("{} #{}", pl.name, pl.no) }).collect();
            let anteil = crate::regeln::f("vereinswelt", "merch.transfer_anteil") as f64;
            let plus = crate::world::round_money(m * anteil);
            if plus > 0.0 { self.transfer_budget += plus; }
            if !top.is_empty() { let vk = self.vkey("ui.shop.text", ""); self.msg(0, crate::inhalt::t("ui.shop.absender"), crate::inhalt::t("ui.shop.titel"), &crate::tf!(&vk, top.join(", "), crate::world::money(m), crate::world::money(plus)), crate::game::Action::None); }
        }
        let beitrag = self.beitraege_monat();
        self.book(crate::inhalt::t("mv.beitraege"), beitrag);
        if mk > 0.0 { self.book(crate::inhalt::t("vw.art.merchandising_kosten"), -mk); }
        if vb > 0.0 { self.book(crate::inhalt::t("vw.art.vip_betrieb"), -vb); }
        self.book(crate::inhalt::t("ui.wirtschaft.betrieb_und_anlagen"), -b);
        // sponsor offers: 2 per kind and month, fixed per month (Random("vw|sponsor|<Monat>")), 45 days to decide
        let monat = self.abs() / 30;
        let abs = self.abs();
        self.wi.angebote.retain(|o| abs < o.frist);
        if self.wi.angebot_monat != monat {
            self.wi.angebot_monat = monat;
            // free places of the pyramid get offers, a place whose contract ends this season from January on; several
            // times a season, never while offers for that kind are still open
            let mut neu: Vec<usize> = vec![];
            for art in 0..SPONSOR_ARTEN.len() as u8 {
                let season = self.world.season;
                let laufend = self.wi.vertraege.iter().filter(|s| s.art == art && (s.bis > season || s.bis == season && self.world.day < 153)).count();
                if laufend >= plaetze(art) || self.wi.angebote.iter().any(|o| o.art == art) { continue; }
                if zufall(&[crate::id("sponsor"), crate::id("anfrage"), &monat.to_string(), &art.to_string()]) as f64 > v("sponsor.anfrage_chance") { continue; }
                for i in 0..f("vereinswelt", "sponsor.angebote_je_art") as usize { let o = self.sponsor_angebot(art, i, monat); neu.push(self.wi.angebote.len()); self.wi.angebote.push(o); }
            }
            for i in neu { self.sponsor_anfrage_melden(i); }
        }
        // building work finished
        let fertig: Vec<(usize, u8, u32)> = self.wi.bau.iter().copied().filter(|b| abs >= b.2).collect();
        self.wi.bau.retain(|b| abs < b.2);
        for (a, z, _) in fertig {
            // a stadium level from before the model: a tier on the lowest stand, the level follows the model
            if a == 0 && self.stadion_aktiv() { self.stadion_stufe_ausbau(); } else { self.wi.stufen[a] = z; }
            self.msg(3, crate::inhalt::t("ui.wirtschaft.bauabteilung"), &crate::tf!("ui.wirtschaft.fertig", anlagen_de_t()[a]), &crate::tf!("ui.wirtschaft.ist_auf_stufe_ausgebaut", anlagen_de_t()[a], z), Action::None);
            if a == 0 { self.klima(f("vereinswelt", "wirtschaft.ausbau_stimmung"), 0.0, 0.0, crate::inhalt::t("ui.wirtschaft.der_stadionausbau_ist_fertig")); }
        }
        tv + sp + m + beitrag - mk - vb - b
    }
    /// Season end: each contract's bonus is paid when its condition is met (into the account, and the chosen pot);
    /// one message lists what was met and missed; contracts that ran out end. Returns the bonus for the transfer pot
    /// (the season start sets that pot anew, so the caller adds it afterwards).
    pub fn sponsoren_saisonende(&mut self, rank: usize, goal: usize) -> f64 {
        let season = self.world.season;
        let l = self.league();
        let (teams, ab) = (self.world.leagues[l].teams.len(), self.world.leagues[l].ab as usize);
        let braucht = |k: u8| self.wi.vertraege.iter().any(|s| s.bedingung.0 == k && s.bonus > 0.0);
        let own = self.own;
        let pokal_vf = braucht(2) && self.world.cups.iter().filter(|c| c.kind == 0 && c.teams.contains(&own)).any(|c| c.viertelfinale_erreicht(own));
        let europa = braucht(3) && self.world.euro_qualify().enthaelt(own);
        let meister = braucht(5) && self.world.ist_meister(l, own);
        let (mut summe, mut transfer, mut zeilen) = (0.0, 0.0, vec![]);
        for s in self.wi.vertraege.clone() {
            if s.bonus <= 0.0 { continue; }
            if bedingung_erfuellt(s.bedingung, rank, goal, teams, ab, pokal_vf, europa, meister) {
                summe += s.bonus;
                match s.ziel { 1 => transfer += s.bonus, 2 => self.gehalt_plus += s.bonus, 3 => self.infra_topf = Some(self.infra() + s.bonus), _ => {} }
                zeilen.push(crate::tf!("ui.sponsor.bilanz.ja", s.name, bedingung_text(s.bedingung), money(s.bonus), ziel_t(s.ziel)));
            } else { zeilen.push(crate::tf!("ui.sponsor.bilanz.nein", s.name, bedingung_text(s.bedingung), money(s.bonus))); }
        }
        if summe > 0.0 { self.book(crate::inhalt::t("ui.wirtschaft.sponsoren_bonus"), summe); }
        if !zeilen.is_empty() { self.msg(3, crate::inhalt::t("ui.wirtschaft.marketing"), crate::inhalt::t("ui.sponsor.bilanz.titel"), &zeilen.join(crate::id("\n")), Action::None); }
        let aus: Vec<String> = self.wi.vertraege.iter().filter(|s| s.bis <= season).map(|s| format!("{} ({})", s.name, sponsor_de_t()[s.art as usize])).collect();
        self.wi.vertraege.retain(|s| s.bis > season);
        if !aus.is_empty() { self.msg(3, crate::inhalt::t("ui.wirtschaft.marketing"), crate::inhalt::t("ui.wirtschaft.sponsorenvertraege_laufen_aus"), &crate::tf!("ui.wirtschaft.ausgelaufen_neue_angebote_kommen_in", aus.join(", ")), Action::None); }
        transfer
    }
    pub fn sponsor_annehmen(&mut self, i: usize) -> Result<(), String> {
        let Some(o) = self.wi.angebote.get(i).cloned() else { return Err(crate::inhalt::t("ui.wirtschaft.das_angebot_gibt_es_nicht").into()) };
        if self.wi.vertraege.iter().filter(|s| s.art == o.art && s.bis > self.world.season).count() >= plaetze(o.art) { return Err(crate::inhalt::t("ui.wirtschaft.fuer_diese_art_laeuft_schon").into()); }
        // the contract that ends this season gives way to the new partner
        let season = self.world.season;
        if let Some(k) = self.wi.vertraege.iter().position(|s| s.art == o.art && s.bis == season) { if self.wi.vertraege.iter().filter(|s| s.art == o.art).count() >= plaetze(o.art) { self.wi.vertraege.remove(k); } }
        let voll = self.wi.vertraege.iter().filter(|s| s.art == o.art && s.bis > season).count() + 1 >= plaetze(o.art);
        if voll { self.wi.angebote.retain(|x| x.art != o.art); } else { self.wi.angebote.retain(|x| x.name != o.name); }
        self.grund(crate::inhalt::t("ui.wirtschaft.marketing"), crate::inhalt::t("vg.rolle.sponsor"), 0.0, &crate::tf!("ui.wirtschaft.im_jahr_bis", o.name, money(o.jahr), crate::date::season_label(o.bis)));
        // a new name on the shirt (main sponsor, sleeves): the Kit Studio can put it on the kit
        if o.art == 0 || o.art == 3 {
            self.msg(3, crate::inhalt::t("ui.wirtschaft.marketing"), &crate::tf!("ui.sponsor.kit.titel", o.name.clone()), &crate::tf!("ui.sponsor.kit.text", o.name.clone(), sponsor_de_t()[o.art as usize]), Action::None);
            if let Some(m) = self.inbox.first_mut() { m.karte = crate::id("kit_sponsor").into(); }
        }
        self.wi.vertraege.push(o);
        Ok(())
    }
    /// Cost of the next level of a facility: base · level² (stadium +10 % per level built on).
    pub fn ausbau_kosten(&self, a: usize) -> f64 {
        let z = self.wi.stufen[a] as f64 + 1.0;
        let basis = v(&format!("anlagen.kosten.{}", ANLAGEN[a]));
        basis * self.skala() * z * z * if a == 0 { 1.0 + v("anlagen.kosten_stufe_anstieg") * (z - 1.0) } else { 1.0 }
    }
    pub fn ausbauen(&mut self, a: usize) -> Result<(), String> {
        self.wirtschaft_an();
        if self.wi.stufen[a] as f32 >= f("vereinswelt", "anlagen.stufen_max") { return Err(crate::inhalt::t("ui.wirtschaft.die_hoechste_stufe_ist_erreicht").into()); }
        if self.wi.bau.iter().any(|b| b.0 == a) { return Err(crate::inhalt::t("ui.wirtschaft.hier_wird_schon_gebaut").into()); }
        if a == 0 && self.stadion_aktiv() { return Err(crate::inhalt::t("st.im_plan").into()); }
        let k = self.ausbau_kosten(a);
        if self.club().balance - k < -v("budget.schuldengrenze_anteil") * self.umsatz_prognose() { return Err(crate::inhalt::t("tv.drama.rueckmeldung.budget").into()); }
        // paid from the infrastructure pot (Fabian 23.11.)
        if k > self.infra() + 1.0 { return Err(crate::tf!("ui.topf.infra_reicht_nicht", crate::world::money(self.infra()), crate::world::money(k))); }
        self.infra_topf = Some(self.infra() - k);
        let dauer = (v(&format!("anlagen.dauer.{}", ANLAGEN[a])) * 30.4) as u32;
        let z = self.wi.stufen[a] + 1;
        self.book(crate::inhalt::t("vw.art.ausbau"), -k);
        self.wi.bau.push((a, z, self.abs() + dauer));
        self.grund(crate::inhalt::t("bereich.verein"), anlagen_de_t()[a], z as f32, &crate::tf!("ui.wirtschaft.ausbau_auf_stufe_begonnen_kosten", z, money(k)));
        Ok(())
    }
    /// Development factor of the training centre (+5 % per level above 1).
    pub fn training_faktor(&self) -> f32 { 1.0 + f("vereinswelt", "anlagen.training_je_stufe") * (self.wi.stufen[2].max(1) as f32 - 1.0) }
    /// Injury factor of the medical department (−4 % per level above 1).
    pub fn medizin_faktor(&self) -> f32 { 1.0 - f("vereinswelt", "anlagen.medizin_je_stufe") * (self.wi.stufen[4].max(1) as f32 - 1.0) }
    /// Extra strength and potential of youth intakes (+4 per level above 1).
    pub fn jugend_bonus(&self) -> f32 { f("vereinswelt", "anlagen.jugend_je_stufe") * (self.wi.stufen[3].max(1) as f32 - 1.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Three seasons for a big club, an average club and the weakest club of the same league (stand-in for a promoted one),
    // one test each so they run side by side.
    #[test]
    fn kasse_drei_saisons_gross() { kasse_drei_saisons(0) }
    #[test]
    fn kasse_drei_saisons_mitte() { kasse_drei_saisons(1) }
    #[test]
    fn kasse_drei_saisons_schwach() { kasse_drei_saisons(2) }
    fn kasse_drei_saisons(welcher: usize) {
        let w0 = crate::world::testwelt(7);
        let l = w0.clubs[0].league;
        let mut t = w0.leagues[l].teams.clone();
        t.sort_by(|a, b| crate::mensch::kaderstaerke(&w0, *b).partial_cmp(&crate::mensch::kaderstaerke(&w0, *a)).unwrap());
        for (art, own) in [("Großverein", t[0]), ("Durchschnitt", t[t.len() / 2]), ("Schwächster", t[t.len() - 1])].into_iter().skip(welcher).take(1) {
            let mut c = Career::new(w0.clone(), own, "Test");
            c.mensch.vertrag_bis = u32::MAX; // this test is about money, not about the coach's contract
            c.aus.push("entlassung".into()); // nor about the season goal: nobody picks a line-up here (Fabian 01.12.)
            c.wi.investor_frage = u32::MAX / 2; // and about the running money: no investor comes in
            let k0 = c.club().balance;
            let mut vorher = k0;
            let mut posten: Vec<(String, f64)> = vec![];
            let mut umsatz = 0.0;
            // European prize money (Fabian 30.11.): the frame below knows none of it, so the gain counts without it
            let mut europa = 0.0;
            for _ in 0..3 * crate::date::SEASON_DAYS {
                if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
                for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done && matches!(c.inbox[i].action, Action::Wahl { .. } | Action::TransferOffer { .. }) { c.answer(i, false, 0); } }
                c.ultimatum = None;
                assert!(!c.fired, "{art}: entlassen");
                // like a person: expiring contracts are renewed, so the wage bill stays what it is
                let season = c.world.season;
                for p in c.world.clubs[c.own].squad.clone() { let pl = &mut c.world.players[p]; if pl.youth == 0 { pl.contract_end = pl.contract_end.max(season + 2); } }
                if c.world.day == crate::date::SEASON_DAYS - 1 {
                    let jetzt = c.club().balance;
                    let europa_jahr: f64 = c.book.iter().filter(|b| b.0 == crate::inhalt::t("ui.game.praemien_europapokal")).map(|b| b.1).sum();
                    europa += europa_jahr;
                    // promotion bonus or relegation parachute (praemien.rs) come on top of a normal season
                    assert!((jetzt - vorher - europa_jahr).abs() <= 0.45 * c.umsatz_prognose().max(1.0) * 1.5 + 0.12 * c.praemie_referenz(), "{art} ({}): one season {} → {}; {}", c.club().name, money(vorher), money(jetzt), c.book.iter().map(|(n, v)| format!("{n} {}", money(*v))).collect::<Vec<_>>().join(", "));
                    vorher = jetzt;
                    for (n, v) in &c.book { if let Some(x) = posten.iter_mut().find(|x| x.0 == *n) { x.1 += v; } else { posten.push((n.clone(), *v)); } } umsatz += c.umsatz_prognose(); }
                c.end_day().unwrap();
            }
            let k1 = c.club().balance;
            eprintln!("{art} ({}): Kasse {} → {}, davon Europapokal {}, Umsatz/Jahr {}, Posten 3 Jahre: {}", c.club().name, money(k0), money(k1), money(europa), money(umsatz / 3.0),
                posten.iter().map(|(n, v)| format!("{n} {}", money(*v))).collect::<Vec<_>>().join(", "));
            // a reasonable frame: in three seasons neither more than one year's income won nor lost
            let jahr = umsatz / 3.0;
            // plus what promotion bonus and relegation parachute (praemien.rs) may bring on top
            // 1.1 years (Fabian 21.12.: a mid-table club made 4 % more than one year after the Premier League calendar moved)
            assert!((k1 - k0 - europa).abs() <= 1.1 * jahr + 0.16 * c.praemie_referenz(), "{art}: {} → {} bei {} Umsatz", money(k0), money(k1), money(jahr));
        }
    }
    /// 23.12.: a small club that signs a much better squad in August. The month's end takes in its new economic power;
    /// the projected income, and with it the wage budget, must not jump by it over night.
    #[test]
    fn gehaltstopf_springt_nicht_am_monatsende() {
        let w = crate::world::testwelt(7);
        let l = w.leagues.iter().position(|x| x.name == "Island 1").unwrap(); // roh
        let own = *w.leagues[l].teams.iter().min_by(|a, b| crate::mensch::kaderstaerke(&w, **a).total_cmp(&crate::mensch::kaderstaerke(&w, **b))).unwrap();
        let mut c = Career::new(w, own, "Test");
        // eighteen signings at the strength of a club in the middle of the world
        let mut st: Vec<f32> = (0..c.world.clubs.len()).map(|k| crate::mensch::kaderstaerke(&c.world, k)).collect();
        st.sort_by(f32::total_cmp);
        let ziel = st[st.len() * 45 / 100];
        let k: Vec<usize> = (0..c.world.players.len()).filter(|&p| { let q = &c.world.players[p]; q.team >= 0 && q.team != own as i32 && q.youth == 0 && (q.ovr - ziel).abs() < 1.0 }).take(18).collect();
        for p in k {
            let von = c.world.players[p].team as usize;
            c.world.clubs[von].squad.retain(|&x| x != p);
            (c.world.players[p].team, c.world.players[p].wage) = (own as i32, 10_000.0);
            c.world.clubs[own].squad.push(p);
        }
        let stand = |c: &Career| (c.kraft(), c.skala(), c.umsatz_prognose(), c.gehalt_frei());
        let vorher = stand(&c);
        c.world.day = 29;
        c.wirtschaft_monat();
        let nachher = stand(&c);
        eprintln!("power, scale, income, free wages: {vorher:?} → {nachher:?}; {:?}", c.einnahmen_mix()); // roh
        assert!(nachher.0 > vorher.0 + 0.03, "the squad counts: {vorher:?} → {nachher:?}");
        assert!((nachher.2 / vorher.2 - 1.0).abs() < 0.01, "income {vorher:?} → {nachher:?}");
    }
    /// The monthly TV money, sponsors, shop and members count as regular income in every language (lines are found by their text).
    #[test]
    fn regelmaessige_einnahmen_in_jeder_sprache() {
        use crate::inhalt::t_in;
        for s in crate::inhalt::SPRACHEN {
            for k in ["vw.mix.medien", "menu.marken.reiter.0", "ui.pages.merchandising", "mv.beitraege"] { // roh
                assert!(KEIN_BETRIEB.iter().all(|x| t_in(s, x) != t_in(s, k)), "{k} in {}: {}", s.code(), t_in(s, k));
            }
        }
    }
    /// 23.12.: a player out on loan frees only the share of his wage the other club pays, at once and at the month's end.
    #[test]
    fn verleih_befreit_nur_den_uebernommenen_anteil() {
        let mut c0 = Career::new(crate::world::testwelt(7), 0, "Test");
        c0.gehalt_plus = 1e9; // far from the floor of 0
        c0.world.day = 28;
        let monat = c0.umsatz_prognose() / 12.0;
        c0.wi.ein_monate = vec![monat / c0.skala(); 2];
        c0.book = vec![("x".into(), monat)]; // roh
        let p = c0.squad().into_iter().max_by(|a, b| c0.world.players[*a].wage.total_cmp(&c0.world.players[*b].wage)).unwrap();
        let (lohn, vorher) = (c0.world.players[p].wage, c0.gehalt_frei());
        let ende: Vec<f64> = [1.0f32, 0.5, 0.0].into_iter().map(|anteil| {
            let mut c = c0.clone();
            c.leihe_an(p, 1, 50_000.0, anteil, false).unwrap();
            assert!((c.gehalt_frei() - vorher - lohn * anteil as f64).abs() < 1.0, "{anteil}: {vorher} → {}, wage {lohn}", c.gehalt_frei());
            assert!((c.gehalt_topf() - c.gehaelter() - c.gehalt_frei()).abs() < 1.0);
            assert!(c.rahmen_pruefen(c.gehalt_frei() + 1.0, 0.0).is_err(), "the signature counts the same");
            c.world.day = 29;
            c.wirtschaft_monat();
            c.umsatz_prognose()
        }).collect();
        assert!(ende[0] < ende[1] && ende[1] < ende[2], "the income follows the wages really paid: {ende:?}");
    }
    #[test]
    fn geld_wie_vorlage() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.set_feature("stadion", false); // the old formula; the stadium model is tested in stadion.rs // roh
        c.wirtschaft_an();
        let k = c.kraft();
        assert!((0.0..=1.0).contains(&k));
        assert!((c.kapazitaet() - (8000.0 + 55000.0 * k) * (1.0 + 0.12 * (c.wi.stufen[0] as f64 - 1.0))).abs() < 1.0);
        assert_eq!(c.wi.vertraege.len(), (0..5u8).map(|a| plaetze(a)).sum::<usize>() - 2, "the pyramid with two free board places");
        let s = c.wi.stufen[2];
        assert!((c.ausbau_kosten(2) - 800000.0 * c.skala() * ((s + 1) as f64).powi(2)).abs() < 1.0, "cost base·level², in the club's money scale");
        let vorher = c.club().balance;
        c.infra_topf = Some(1e12); // the pot is tested in game.rs toepfe
        c.ausbauen(2).ok();
        assert!(c.club().balance < vorher);
        for _ in 0..200 { c.world.day += 1; if c.world.day % 30 == 0 { c.wirtschaft_monat(); } }
        assert_eq!(c.wi.stufen[2], s + 1, "finished after five months");
        // the same month gives the same offers
        assert_eq!(c.sponsor_angebot(0, 0, 3).jahr, c.sponsor_angebot(0, 0, 3).jahr);
    }
    /// The sponsor database: brands by country and size, any-country brands as fallback, no real brands built in.
    #[test]
    fn sponsor_db_nach_land_und_groesse() {
        // the built-in file itself (an installed pack may lay its own list over sponsor_db())
        let eingebaut = serde_json::to_value(toml::from_str::<toml::Value>(include_str!("../assets/regeln/sponsoren.toml")).unwrap()).unwrap();
        let db = &marken_aus(eingebaut.get("sponsor"))[..];
        assert!(db.len() > 100);
        for land in ["England", "Deutschland", "Spanien", "Italien", "Frankreich", "Niederlande", "Portugal", "Schottland", "Türkei", "Belgien"] {
            for g in 0..3 { assert!(passende_marken(db, 4, land, 1, g, false, &|_| false).iter().any(|m| m.land == land), "{land} {g}: no local board brand"); }
        }
        let frei = |_: &str| false;
        // a small German club: German local brands; no global one
        let klein = passende_marken(db, 0, "Deutschland", 3, 0, false, &frei);
        assert!(!klein.is_empty() && klein.iter().all(|m| m.stufe() <= 1 && (m.land == "Deutschland" || m.land.is_empty())));
        // a global club: global brands on the shirt
        assert!(passende_marken(db, 0, "Spanien", 1, 4, false, &frei).iter().any(|m| m.groesse == "global"));
        // a country without own brands: the any-country ones
        let fremd = passende_marken(db, 0, "Island", 1, 1, false, &frei);
        assert!(!fremd.is_empty() && fremd.iter().all(|m| m.land.is_empty()));
        // taken names are not offered again
        let alle: Vec<String> = passende_marken(db, 4, "England", 1, 0, false, &frei).iter().map(|m| m.name.clone()).collect();
        assert!(passende_marken(db, 4, "England", 1, 0, false, &|n| alle.iter().any(|x| x == n)).iter().all(|m| !alle.contains(&m.name)));
        for echt in ["Emirates", "Telekom", "Nike", "adidas", "PUMA", "Allianz", "Heineken", "REWE"] { assert!(!db.iter().any(|m| m.name == echt), "{echt}"); }
    }
    /// The offered sum never passes the brand's budget.
    #[test]
    fn sponsor_budget_deckel() {
        let w = crate::world::testwelt(7);
        let l = w.clubs[0].league;
        let mut t = w.leagues[l].teams.clone();
        t.sort_by(|a, b| crate::mensch::kaderstaerke(&w, *b).partial_cmp(&crate::mensch::kaderstaerke(&w, *a)).unwrap());
        let mut c = Career::new(w, t[0], "Test");
        c.wirtschaft_an();
        c.wi.massstab = 50.0; // money far above any brand's budget
        for art in 0..5u8 { for i in 0..4 {
            let o = c.sponsor_angebot(art, i, 77);
            if let Some(m) = marke(&o.name) { assert!(o.jahr <= m.budget + 1.0, "{} {} > {}", o.name, o.jahr, m.budget); }
            assert!(o.bonus > 0.0 && (o.bedingung.0 as usize) < BEDINGUNGEN.len());
        } }
    }
    /// Each condition on its own; a harder one carries a bigger bonus.
    #[test]
    fn sponsor_bedingungen() {
        let e = |b: (u8, u8), rank: usize| bedingung_erfuellt(b, rank, 6, 18, 3, false, false, false);
        assert!(e((0, 0), 6) && !e((0, 0), 7), "the board's goal, as before");
        assert!(e((1, 4), 4) && !e((1, 4), 5) && !e((1, 4), 0));
        assert!(e((4, 0), 15) && !e((4, 0), 16), "18 clubs, 3 go down");
        assert!(!e((2, 0), 1) && bedingung_erfuellt((2, 0), 9, 6, 18, 3, true, false, false));
        assert!(!e((3, 0), 1) && bedingung_erfuellt((3, 0), 9, 6, 18, 3, false, true, false));
        assert!(!e((5, 0), 1) && bedingung_erfuellt((5, 0), 2, 6, 18, 3, false, false, true));
        let a = |k: &str| v(&format!("sponsor.bedingung.{k}"));
        assert!(a("titel") >= 1.0 && a("platz_schwer") > a("platz") && a("platz") >= a("ziel") && a("europa") > a("platz"));
    }
    /// Season end: every contract on its own, the bonus into the chosen pot, one message with met and missed.
    #[test]
    fn sponsoren_saisonende_je_vertrag() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.wirtschaft_an();
        c.wi.vertraege.clear();
        let s = |name: &str, bedingung: (u8, u8), ziel: u8, bis: u32| Sponsor { art: 3, name: name.into(), jahr: 1e6, bis, bonus: 100_000.0, frist: 0, versucht: false, wunsch: (0, 0, 0), runde: 0, bedingung, ziel };
        let season = c.world.season;
        c.wi.vertraege = vec![s("A", (1, 5), 2, season + 1), s("B", (1, 2), 0, season), s("C", (0, 0), 3, season + 1)];
        let (geld, gehalt, infra) = (c.club().balance, c.gehalt_plus, c.infra());
        let transfer = c.sponsoren_saisonende(4, 6);
        assert_eq!(transfer, 0.0);
        assert!((c.club().balance - geld - 200_000.0).abs() < 1.0, "A and C met, B missed");
        assert!((c.gehalt_plus - gehalt - 100_000.0).abs() < 1.0 && (c.infra() - infra - 100_000.0).abs() < 1.0);
        let m = c.inbox.iter().find(|m| m.title == crate::inhalt::t("ui.sponsor.bilanz.titel")).expect("message");
        assert_eq!(m.body.lines().count(), 3);
        assert!(c.wi.vertraege.iter().all(|x| x.name != "B"), "B ran out");
        c.wi.vertraege[0].ziel = 1;
        assert_eq!(c.sponsoren_saisonende(5, 6), 100_000.0);
    }
    /// 23.12.: supercups are kept as national cups; one played or won pays no cup bonus, no cup prize and is no cup win.
    #[test]
    fn supercup_ist_kein_pokal() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.wirtschaft_an();
        let (own, season) = (c.own, c.world.season);
        let ci = c.world.cups.iter().position(|x| x.kind == 0 && x.teams.contains(&own) && !x.ist_supercup()).unwrap();
        let gegner: Vec<usize> = c.world.cups[ci].teams.iter().copied().filter(|&t| t != own).take(3).collect();
        let bonus = Sponsor { art: 3, name: "A".into(), jahr: 1e6, bis: season + 9, bonus: 100_000.0, frist: 0, versucht: false, wunsch: (0, 0, 0), runde: 0, bedingung: (2, 0), ziel: 1 };
        c.wi.vertraege = vec![bonus];
        let finale = |g: usize| crate::cups::CupFx { f: crate::world::Fixture { day: 9, h: own, a: g, hg: 1, ag: 0, zeit: 0 }, stage: 34, leg: 0, neutral: true, pens: None, et: false, remis: 0 };
        for n in [1, 3] {
            let mut sc = c.world.cups[ci].clone();
            (sc.name, sc.teams, sc.fx, sc.winner, sc.lauf) = ("Supercup".into(), std::iter::once(own).chain(gegner[..n].iter().copied()).collect(), vec![finale(gegner[0])], Some(own), None);
            c.world.cups.push(sc);
            c.world.titles.push(crate::cups::Title { season, comp: "Supercup".into(), club: own });
            assert_eq!(c.sponsoren_saisonende(4, 6), 0.0, "supercup of {} clubs", n + 1);
            let k = c.club().balance;
            c.pokal_praemie(c.world.cups.len() - 1);
            assert_eq!(c.club().balance, k);
            c.geschichten_saisonende();
            assert!(!c.geschichten.hist.last().unwrap().3);
            c.world.cups.pop();
        }
        // the national cup itself still counts
        (c.world.cups[ci].fx, c.world.cups[ci].winner) = (vec![finale(gegner[0])], Some(own));
        let comp = c.world.cups[ci].name.clone();
        c.world.titles.push(crate::cups::Title { season, comp, club: own });
        let k = c.club().balance;
        c.pokal_praemie(ci);
        assert!(c.club().balance > k);
        assert_eq!(c.sponsoren_saisonende(4, 6), 100_000.0);
        c.geschichten_saisonende();
        assert!(c.geschichten.hist.last().unwrap().3);
    }
    /// Saves from before the conditions: the contract keeps the board's goal and pays into the account.
    #[test]
    fn alter_sponsor_laedt() {
        let s: Sponsor = serde_json::from_str(r#"{"art":0,"name":"X","jahr":1000000.0,"bis":3,"bonus":150000.0,"frist":10}"#).unwrap();
        assert_eq!((s.bedingung, s.ziel), ((0, 0), 0));
    }
    /// The real-sponsor pack of the mods repo (CALCIOM_MODS, else ../mods) reads in this format, every entry; skipped
    /// without the repo.
    #[test]
    fn echte_sponsoren_paket_laedt() {
        let wurzel = std::env::var("CALCIOM_MODS").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../mods").into());
        let ordner = format!("{wurzel}/pakete/echte-sponsoren");
        let Ok(text) = std::fs::read_to_string(format!("{ordner}/regeln/sponsoren.toml")) else { eprintln!("no pack in {ordner}: skipped"); return };
        let manifest: toml::Value = toml::from_str(&std::fs::read_to_string(format!("{ordner}/calciom-paket.toml")).unwrap()).unwrap();
        assert_eq!(manifest["paket"]["id"].as_str(), Some("echte-sponsoren"));
        let v = serde_json::to_value(toml::from_str::<toml::Value>(&text).unwrap()).unwrap();
        let m = marken_aus(v.get("sponsor"));
        assert!(m.len() >= 150 && m.len() == v["sponsor"].as_array().unwrap().len(), "every entry reads");
        assert!(m.iter().all(|x| GROESSEN.contains(&x.groesse.as_str()) && x.budget > 0.0 && !x.arten.is_empty() && x.arten.iter().all(|a| SPONSOR_ARTEN.contains(&a.as_str()))));
        for land in ["England", "Deutschland", "Spanien", "Italien", "Frankreich", "Niederlande", "Portugal", "Schottland", "Türkei", "Belgien"] {
            assert!(passende_marken(&m, 0, land, 1, 3, false, &|_| false).iter().any(|x| x.land == land), "{land}: no shirt sponsor");
        }
    }
}
