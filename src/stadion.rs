//! The own club's ground as a model with its real layout (Fabian 16.12.: the FL27 stadium stays as it is; in CalcioM
//! every club's ground has its real shape and can be looked at, built on and corrected). Pitch, an optional running
//! track, four sides (nothing, a terrace bank, or a stand with one to three tiers of seats, standing or both, roof,
//! name), four corners (open or closed; arcs in a round bowl) and extras (floodlights, scoreboard, greenery).
//! The layout comes from the pack `stadien` (OpenStreetMap, © OpenStreetMap contributors, ODbL), else a default by the
//! club's size. Places per part are calibrated at the start to the real capacity (the pack), else to the old formula.
//! The economy keeps `stufen[0]` and `kapazitaet()`: both follow the model while the feature "stadion" is on.
//! Numbers in vereinswelt.toml [stadion].
use crate::game::*;
use crate::saisonrueckblick::Satz;
use crate::world::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

fn v(k: &str) -> f64 { crate::regeln::f("vereinswelt", &format!("stadion.{k}")) as f64 } // roh
fn dichte(block: u8) -> f64 { crate::mensch::arr("vereinswelt", "stadion.dichte").get(block as usize).and_then(|x| x.as_f64()).unwrap_or(1.0) } // roh

/// Kinds of a side: nothing, a low terrace bank (standing, no tiers), a stand.
pub const LEER: u8 = 0;
pub const WALL: u8 = 1;
pub const TRIBUENE: u8 = 2;
/// Building works: a tier more, a roof, seats ↔ standing, close a corner, a new stand, remove the track, extras.
pub const RANG: u8 = 0;
pub const DACH: u8 = 1;
pub const BLOCK: u8 = 2;
pub const ECKE: u8 = 3;
pub const NEU: u8 = 4;
pub const LAUFBAHN: u8 = 5;
pub const FLUTLICHT: u8 = 6;
pub const TAFEL: u8 = 7;
pub const GRUEN: u8 = 8;
pub const ARTEN: [&str; 9] = [crate::id("rang"), crate::id("dach"), crate::id("block"), crate::id("ecke"), crate::id("neu"), crate::id("laufbahn"), crate::id("flutlicht"), crate::id("tafel"), crate::id("gruen")];
/// Parts: 0…3 the sides (0 main stand on top, 1 right end, 2 opposite, 3 left end), 4…7 the corners (4 between side
/// 0 and 1, then clockwise), 8 the ground as a whole (track, extras).
pub const GANZ: u8 = 8;
pub const VORLAGEN: [&str; 4] = [crate::id("arena"), crate::id("kasten"), crate::id("laufbahn"), crate::id("schmuck")];

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Seite { pub art: u8, pub raenge: u8, /** 0 seats, 1 standing, 2 mixed */ pub block: u8, pub dach: bool, pub name: String }
/// A building work on a part: kind, abs day it is finished, its cost.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Umbau { pub teil: u8, pub art: u8, pub fertig: u32, pub kosten: f64 }

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Stadion {
    /// Built (old saves get it on loading, from the pack or the default).
    pub an: bool,
    pub rund: bool,
    pub laufbahn: bool,
    pub seiten: [Seite; 4],
    pub ecken: [bool; 4],
    pub flutlicht: bool,
    pub anzeigetafel: bool,
    pub gruen: bool,
    /// Places per unit (the calibration).
    pub je_einheit: f64,
    /// The layout came from the pack (the real ground).
    pub echt: bool,
    /// The one free correction ("this is what my stadium looks like") is used.
    pub korrigiert: bool,
    pub bau: Vec<Umbau>,
    /// Finished works: abs day and the sentence (key and values, so it follows the language).
    pub chronik: Vec<(u32, Satz)>,
}

impl Seite {
    fn tribuene(raenge: u8, block: u8, dach: bool) -> Seite { Seite { art: TRIBUENE, raenge, block, dach, name: String::new() } }
    fn laenge(i: usize) -> f64 { if i % 2 == 0 { 1.0 } else { v("laenge_ende") } }
    /// Tiers as the corners see them: a terrace bank counts as one.
    fn hoehe(&self) -> f64 { match self.art { TRIBUENE => self.raenge.clamp(1, 3) as f64, WALL => 1.0, _ => 0.0 } }
}

impl Stadion {
    /// Units of a part (0…7; the ground as a whole has none).
    pub fn einheiten(&self, teil: u8) -> f64 {
        let t = teil as usize;
        if t < 4 {
            let s = &self.seiten[t];
            return match s.art { TRIBUENE => Seite::laenge(t) * s.raenge.clamp(1, 3) as f64 * dichte(s.block), WALL => Seite::laenge(t) * dichte(1), _ => 0.0 };
        }
        if t < 8 && self.ecken[t - 4] {
            let (a, b) = (&self.seiten[t - 4], &self.seiten[(t - 3) % 4]);
            return v(if self.rund { "ecke_rund" } else { "ecke" }) * (a.hoehe() + b.hoehe()) / 2.0; // roh
        }
        0.0
    }
    pub fn einheiten_summe(&self) -> f64 { (0..8).map(|t| self.einheiten(t)).sum() }
    /// Places of a part now (a building site closes part of it).
    pub fn plaetze(&self, teil: u8) -> f64 {
        let zu = if self.bau.iter().any(|b| b.teil == teil) { 1.0 - v(crate::id("baustelle")) } else { 1.0 };
        self.einheiten(teil) * self.je_einheit * zu
    }
    pub fn plaetze_summe(&self) -> f64 { (0..8).map(|t| self.plaetze(t)).sum() }
    /// Share of standing places (mixed blocks count half).
    pub fn steh_anteil(&self) -> f64 {
        let steh: f64 = (0..4).map(|t| { let s = &self.seiten[t]; self.einheiten(t as u8) * match (s.art, s.block) { (WALL, _) | (TRIBUENE, 1) => 1.0, (TRIBUENE, 2) => 0.5, _ => 0.0 } }).sum();
        steh / self.einheiten_summe().max(1e-9)
    }
    /// Share of places under a roof (corners count with their neighbours' roofs).
    pub fn dach_anteil(&self) -> f64 {
        let gedeckt: f64 = (0..8u8).map(|t| {
            let d = if t < 4 { self.seiten[t as usize].dach } else { self.seiten[t as usize - 4].dach && self.seiten[(t as usize - 3) % 4].dach };
            if d { self.einheiten(t) } else { 0.0 }
        }).sum();
        gedeckt / self.einheiten_summe().max(1e-9)
    }
    /// How tight the ground is, 0…1: half from closed corners (a round bowl counts as closed), half from no track.
    pub fn eng(&self) -> f64 {
        let ecken = if self.rund { 4 } else { self.ecken.iter().filter(|&&e| e).count() };
        0.5 * ecken as f64 / 4.0 + if self.laufbahn { 0.0 } else { 0.5 }
    }
    /// The facility level the economy knows (1…5): tiers and roofs of the stands, terrace banks, closed corners.
    pub fn stufe(&self) -> u8 {
        let p: f64 = self.seiten.iter().map(|s| match s.art { TRIBUENE => s.raenge.clamp(1, 3) as f64 + if s.dach { 1.0 } else { 0.0 }, WALL => 1.0, _ => 0.0 }).sum::<f64>()
            + self.ecken.iter().filter(|&&e| e).count() as f64;
        (p / 4.0).round().clamp(1.0, 5.0) as u8
    }
    /// The works a part allows now (none while it is being built on).
    pub fn moeglich(&self, teil: u8) -> Vec<u8> {
        if self.bau.iter().any(|b| b.teil == teil) { return vec![]; }
        let t = teil as usize;
        if t < 4 {
            let s = &self.seiten[t];
            return match s.art { TRIBUENE => [(s.raenge < 3, RANG), (!s.dach, DACH), (true, BLOCK)].iter().filter(|x| x.0).map(|x| x.1).collect(), _ => vec![NEU] };
        }
        if t < 8 { return if !self.ecken[t - 4] && (self.seiten[t - 4].art != LEER || self.seiten[(t - 3) % 4].art != LEER) { vec![ECKE] } else { vec![] }; }
        [(self.laufbahn, LAUFBAHN), (!self.flutlicht, FLUTLICHT), (!self.anzeigetafel, TAFEL), (!self.gruen, GRUEN)].iter().filter(|x| x.0).map(|x| x.1).collect()
    }
    /// The model after a work (no checks: `moeglich` says what is allowed).
    pub fn anwenden(&mut self, teil: u8, art: u8) {
        let t = teil as usize;
        match art {
            RANG => self.seiten[t].raenge = (self.seiten[t].raenge + 1).min(3),
            DACH => self.seiten[t].dach = true,
            BLOCK => self.seiten[t].block = match self.seiten[t].block { 0 => 2, 2 => 1, _ => 0 },
            ECKE => self.ecken[t - 4] = true,
            NEU => { let n = std::mem::take(&mut self.seiten[t].name); self.seiten[t] = Seite { name: n, ..Seite::tribuene(1, 0, true) }; }
            LAUFBAHN => self.laufbahn = false,
            FLUTLICHT => self.flutlicht = true,
            TAFEL => self.anzeigetafel = true,
            _ => self.gruen = true,
        }
    }
    /// The default ground of a club without a known one, by facility level 1…5: from one small stand with a mixed end to
    /// a three-tier ground with closed corners. Its level is `stufe` again, its standing share about the old standard.
    pub fn standard(stufe: u8) -> Stadion {
        let t = Seite::tribuene;
        let (seiten, ecken) = match stufe.clamp(1, 5) {
            1 => ([t(1, 0, true), Seite::default(), t(1, 0, false), t(1, 2, false)], [false; 4]),
            2 => ([t(2, 0, true), t(1, 0, false), t(1, 0, true), t(1, 2, true)], [false; 4]),
            3 => ([t(2, 0, true), t(1, 0, true), t(2, 0, true), t(2, 2, true)], [false; 4]),
            4 => ([t(2, 0, true), t(2, 0, true), t(2, 0, true), t(2, 2, true)], [true, false, false, true]),
            _ => ([t(3, 0, true), t(2, 0, true), t(3, 0, true), t(2, 2, true)], [true; 4]),
        };
        Stadion { an: true, seiten, ecken, flutlicht: stufe >= 2, anzeigetafel: stufe >= 3, ..Default::default() }
    }
    /// The real ground from a pack entry (stadien.json); None when the pack has no sure match for it.
    pub fn aus_paket(e: &Value) -> Option<Stadion> {
        if e["treffer"].as_str() != Some(crate::id("sicher")) { return None; }
        let sv = e["seiten"].as_array().filter(|s| s.len() == 4)?;
        let mut seiten: [Seite; 4] = Default::default();
        let mut anteil = [0.0; 4];
        for (i, s) in sv.iter().enumerate() {
            anteil[i] = s["anteil"].as_f64().unwrap_or(0.0);
            if !s["da"].as_bool().unwrap_or(false) { continue; }
            let r = s["raenge"].as_u64().unwrap_or(1).clamp(1, 3) as u8;
            seiten[i] = Seite { name: s["name"].as_str().unwrap_or_default().to_string(), ..Seite::tribuene(r, 0, s["dach"].as_bool().unwrap_or(r >= 2)) };
        }
        if seiten.iter().all(|s| s.art == LEER) { return None; }
        let rund = e["form"].as_str() == Some(crate::id("rund"));
        let mut ecken = [false; 4];
        for (i, x) in e["ecken"].as_array().into_iter().flatten().take(4).enumerate() { ecken[i] = rund || x.as_bool().unwrap_or(false); }
        // the bigger long side is the main stand, on top
        if anteil[2] > anteil[0] { seiten.rotate_left(2); ecken.rotate_left(2); anteil.rotate_left(2); }
        // German grounds keep a standing end: the bigger end gets a mixed block (änderbar: the free correction)
        if matches!(e["liga"].as_str(), Some("Bundesliga" | "2. Bundesliga" | "Austrian Bundesliga")) { // roh
            let k = if anteil[3] > anteil[1] { 3 } else { 1 };
            if seiten[k].art == TRIBUENE { seiten[k].block = 2; }
        }
        Some(Stadion { an: true, rund, laufbahn: e["laufbahn"].as_bool().unwrap_or(false), seiten, ecken, flutlicht: true, anzeigetafel: true, echt: true, ..Default::default() })
    }
    /// A new ground (neubau.rs): 0 round arena, 1 English box, 2 bowl with a running track, 3 small jewel box.
    pub fn vorlage(art: u8) -> Stadion {
        let t = Seite::tribuene;
        let (rund, laufbahn, seiten, ecken) = match art {
            0 => (true, false, [t(3, 0, true), t(2, 2, true), t(3, 0, true), t(2, 0, true)], [true; 4]),
            1 => (false, false, [t(2, 0, true), t(2, 2, true), t(2, 0, true), t(2, 0, true)], [true; 4]),
            2 => (true, true, [t(2, 0, true), t(1, 2, false), t(2, 0, true), t(1, 0, false)], [true; 4]),
            _ => (false, false, [t(1, 0, true), t(1, 2, true), t(1, 0, true), t(1, 0, true)], [false; 4]),
        };
        Stadion { an: true, rund, laufbahn, seiten, ecken, flutlicht: true, anzeigetafel: true, ..Default::default() }
    }
    /// Still the default ground: nothing built, corrected or under construction.
    fn unberuehrt(&self) -> bool { self.an && !self.echt && !self.korrigiert && self.bau.is_empty() && self.chronik.is_empty() }
    /// Places per unit so the whole ground holds `kapazitaet`.
    pub fn eichen(&mut self, kapazitaet: f64) { self.je_einheit = kapazitaet / self.einheiten_summe().max(1e-9); }
}

type Paket = std::sync::Arc<std::collections::HashMap<String, Value>>;
/// The pack's grounds by normalised club name (the key and the local name), read again after a change of the packs.
fn paket() -> Paket {
    static P: std::sync::Mutex<Option<(u32, Paket)>> = std::sync::Mutex::new(None);
    let stand = crate::pakete::STAND.load(std::sync::atomic::Ordering::SeqCst);
    let mut p = P.lock().unwrap();
    if let Some((_, m)) = p.as_ref().filter(|x| x.0 == stand) { return m.clone(); }
    let v: Value = serde_json::from_str(&crate::pakete::oder("stadien.json", "{}")).unwrap_or(Value::Null); // roh
    let mut m = std::collections::HashMap::new();
    for (k, e) in v["vereine"].as_object().into_iter().flatten() {
        for n in [Some(k.as_str()), e["name_local"].as_str()].into_iter().flatten() { m.entry(crate::vereinsfuehrung::norm(n)).or_insert_with(|| e.clone()); }
    }
    let m = Paket::new(m);
    *p = Some((stand, m.clone()));
    m
}
/// The places as shown: an estimate is a round number.
pub fn angezeigt(kap: f64, echt: bool) -> f64 { if echt { kap } else { (kap / 500.0).round().max(1.0) * 500.0 } }
/// The pack's entry for a club, if any.
pub fn eintrag(club: &str) -> Option<Value> { paket().get(&crate::vereinsfuehrung::norm(club)).cloned() }

impl Career {
    /// The model counts (the feature is on and the ground is built).
    pub fn stadion_aktiv(&self) -> bool { self.stadion.an && self.feature(crate::id("stadion")) }
    /// Builds the ground: the real layout from the pack, else the default by the facility level. `start`: a new
    /// career, calibrated to the real capacity; an old save keeps the capacity it had, so its money stays as it was.
    pub fn stadion_an(&mut self, start: bool) {
        if !self.feature(crate::id("stadion")) { return; }
        if self.stadion.an {
            // the pack came after the career: the default ground becomes the real one
            if self.stadion.unberuehrt() { if let Some(e) = eintrag(&self.club().name) { self.stadion_echt_nachholen(&e); } }
            return;
        }
        let e = eintrag(&self.club().name);
        let e = e.as_ref();
        let mut s = e.and_then(Stadion::aus_paket).unwrap_or_else(|| Stadion::standard(self.wi.stufen[0].max(1)));
        let echt = e.and_then(|e| e["kapazitaet"].as_f64()).filter(|&k| k > 500.0);
        let kap = if start { echt.unwrap_or_else(|| self.kapazitaet().min(self.stadion_schaetzung(self.own))) } else { self.kapazitaet() };
        s.eichen(kap);
        self.stadion = s;
        self.wi.stufen[0] = self.stadion.stufe();
    }
    /// The default ground becomes the pack's real one; the capacity stays (so does the money), the level follows.
    fn stadion_echt_nachholen(&mut self, e: &Value) {
        if !self.stadion.unberuehrt() { return; }
        let Some(mut s) = Stadion::aus_paket(e) else { return };
        // the default has no stand names: a name there was given by the person and stays
        for (n, a) in s.seiten.iter_mut().zip(&self.stadion.seiten) { if !a.name.is_empty() { n.name = a.name.clone(); } }
        s.eichen(self.stadion.plaetze_summe());
        self.stadion = s;
        self.wi.stufen[0] = self.stadion.stufe();
    }
    /// A ground without real data: within the range of its league's tier (vereinswelt.toml stadion.ohne_daten),
    /// by the squad's rank in the league; most land near the bottom, like real grounds without map data.
    pub fn stadion_schaetzung(&self, club: usize) -> f64 {
        let l = &self.world.leagues[self.world.clubs[club].league];
        let b = crate::mensch::arr("vereinswelt", "stadion.ohne_daten"); // roh
        let r = &b[(l.stufe.max(1) as usize - 1).min(b.len() - 1)];
        let (lo, hi) = (r[0].as_f64().unwrap(), r[1].as_f64().unwrap());
        let own = crate::mensch::kaderstaerke(&self.world, club);
        let unter = l.teams.iter().filter(|&&c| crate::mensch::kaderstaerke(&self.world, c) < own).count();
        let rang = unter as f64 / (l.teams.len().max(2) - 1) as f64;
        // a village ground
        (lo + (hi - lo) * rang * rang) * self.world.klein(club).sqrt()
    }
    /// The ground of any club for its page: ours and those of former clubs as they stand, else the pack's layout and
    /// capacity, else an estimate by the league and the squad. Says of layout and capacity whether they are known.
    pub fn stadion_von(&self, club: usize) -> (Stadion, bool, bool) {
        let cl = &self.world.clubs[club];
        let gemerkt = if club == self.own { Some(&self.stadion).filter(|_| self.stadion_aktiv()) } else { self.stadien_alt.get(&cl.id) };
        if let Some(s) = gemerkt { return (s.clone(), s.echt || s.korrigiert || !s.chronik.is_empty(), true); }
        let e = eintrag(&cl.name);
        // without the model our ground has the places the economy counts with
        let kap = if club == self.own { Some(self.kapazitaet()) } else { e.as_ref().and_then(|e| e["kapazitaet"].as_f64()).filter(|&k| k > 500.0) };
        let plan = e.as_ref().and_then(Stadion::aus_paket);
        let echt = plan.is_some();
        let k = kap.unwrap_or_else(|| self.stadion_schaetzung(club));
        let mut s = plan.unwrap_or_else(|| Stadion::standard(1 + [8e3, 16e3, 28e3, 45e3].iter().filter(|&&g| k >= g).count() as u8));
        s.eichen(k);
        (s, echt, kap.is_some())
    }
    /// Places of the model while it counts.
    pub fn stadion_plaetze(&self) -> Option<f64> { self.stadion_aktiv().then(|| self.stadion.plaetze_summe()) }
    pub fn stadion_steh_anteil(&self) -> Option<f64> { self.stadion_aktiv().then(|| self.stadion.steh_anteil()) }
    /// Share of the weather's loss the roof keeps away (0 without the model).
    pub fn stadion_dach(&self) -> f64 { if self.stadion_aktiv() { self.stadion.dach_anteil() * v("dach_schutz") } else { 0.0 } }
    /// Atmosphere points from a tight ground.
    pub fn stadion_atmo(&self) -> f64 { if self.stadion_aktiv() { self.stadion.eng() * v("eng_atmosphaere") } else { 0.0 } }
    /// Extra home goals expected in a simulated home match.
    pub fn stadion_heim(&self) -> f32 { if self.stadion_aktiv() { (self.stadion.eng() * v("eng_heim")) as f32 } else { 0.0 } }
    /// The fans' mood target from greenery.
    pub fn stadion_stimmung(&self) -> f64 { if self.stadion_aktiv() && self.stadion.gruen { v("gruen_stimmung") } else { 0.0 } }

    /// Cost of a work: new places at the price per seat, a roof or a conversion per place of the stand, the rest fixed;
    /// all in the square root of the money scale, like the new arena.
    pub fn stadion_kosten(&self, teil: u8, art: u8) -> f64 {
        let s = &self.stadion;
        let mut n = s.clone();
        n.anwenden(teil, art);
        let je = s.je_einheit;
        let neu = ((n.einheiten(teil) - s.einheiten(teil)) * je).max(0.0);
        let platz = crate::regeln::f("vereinswelt", "anlagen.kosten_je_platz") as f64; // roh
        let k = match art {
            RANG | ECKE => neu * platz,
            NEU => n.einheiten(teil) * je * (platz + v("dach_je_platz")),
            DACH => s.einheiten(teil) * je * v("dach_je_platz"),
            BLOCK => s.einheiten(teil) * je * v("block_je_platz"),
            _ => v(ARTEN[art as usize]),
        };
        round_money(k * self.skala().sqrt() * self.world.klein(self.own).sqrt())
    }
    pub fn stadion_dauer(art: u8) -> u32 { v(&format!("dauer.{}", ARTEN[art as usize])) as u32 } // roh
    /// What a work changes: (places, atmosphere points, roofed share in points).
    pub fn stadion_vorschau(&self, teil: u8, art: u8) -> (f64, f64, f64) {
        let s = &self.stadion;
        let mut n = s.clone();
        n.bau.clear();
        n.anwenden(teil, art);
        let mut a = s.clone();
        a.bau.clear();
        (n.plaetze_summe() - a.plaetze_summe(), (n.eng() - a.eng()) * v("eng_atmosphaere"), (n.dach_anteil() - a.dach_anteil()) * 100.0)
    }
    /// Starts a work, paid like every facility from the infrastructure pot and within the debt limit.
    pub fn stadion_bauen(&mut self, teil: u8, art: u8) -> Result<String, String> {
        self.wirtschaft_an();
        if !self.stadion_aktiv() || !self.stadion.moeglich(teil).contains(&art) { return Err(crate::inhalt::t("ui.wirtschaft.hier_wird_schon_gebaut").into()); }
        let k = self.stadion_kosten(teil, art);
        if self.club().balance - k < -(crate::regeln::f("vereinswelt", "budget.schuldengrenze_anteil") as f64) * self.umsatz_prognose() { return Err(crate::inhalt::t("tv.drama.rueckmeldung.budget").into()); }
        if k > self.infra() + 1.0 { return Err(crate::tf!("ui.topf.infra_reicht_nicht", money(self.infra()), money(k))); }
        self.infra_topf = Some(self.infra() - k);
        self.book(crate::inhalt::t("vw.art.ausbau"), -k);
        let tage = Self::stadion_dauer(art);
        self.stadion.bau.push(Umbau { teil, art, fertig: self.abs() + tage, kosten: k });
        let was = self.stadion_werk(teil, art);
        self.grund(crate::inhalt::t("bereich.verein"), crate::inhalt::t("verein.stadion"), 0.0, &crate::tf!("st.begonnen", was.clone(), money(k)));
        Ok(crate::tf!("st.begonnen", was, money(k)))
    }
    /// A work in words: "a second tier on the Kop", "a roof over the North Stand".
    pub fn stadion_werk(&self, teil: u8, art: u8) -> String { crate::tf!(&format!("st.werk.{}", ARTEN[art as usize]), self.stadion_teilname(teil)) } // roh
    /// The name of a part: the stand's own name, else its place ("Main stand", "Left end", "Top right corner").
    pub fn stadion_teilname(&self, teil: u8) -> String {
        match teil {
            0..=3 => { let n = &self.stadion.seiten[teil as usize].name; if n.is_empty() { crate::inhalt::t(&format!("st.seite.{teil}")).to_string() } else { n.clone() } } // roh
            4..=7 => crate::inhalt::t(&format!("st.ecke.{}", teil - 4)).to_string(), // roh
            _ => crate::inhalt::t("st.ganz").to_string(),
        }
    }
    /// Daily: finished works change the ground, the level follows, the fans are pleased; each one goes into the chronicle.
    pub fn stadion_tag(&mut self) {
        let abs = self.abs();
        if !self.stadion.bau.iter().any(|b| abs >= b.fertig) { return; }
        let fertig: Vec<Umbau> = self.stadion.bau.iter().filter(|b| abs >= b.fertig).cloned().collect();
        self.stadion.bau.retain(|b| abs < b.fertig);
        for b in fertig {
            let was = self.stadion_werk(b.teil, b.art);
            self.stadion.anwenden(b.teil, b.art);
            self.stadion.chronik.push((abs, (format!("st.werk.{}", ARTEN[b.art as usize]), vec![self.stadion_teilname(b.teil)]))); // roh
            if self.stadion_aktiv() { self.wi.stufen[0] = self.stadion.stufe(); }
            // the club's history keeps every finished work (Vereinsgeschichte, season review, club page)
            self.history.push(crate::tf!("st.chronik", crate::date::season_label(self.world.season), was.clone()));
            let plaetze = format!("{:.0}", self.stadion.plaetze_summe());
            self.msg(3, crate::inhalt::t("ui.wirtschaft.bauabteilung"), &crate::tf!("st.fertig_titel", was.clone()), &crate::tf!("st.fertig_text", was.clone(), plaetze), Action::None);
            self.klima(crate::regeln::f("vereinswelt", "wirtschaft.ausbau_stimmung"), 0.0, 0.0, &crate::tf!("st.fertig_titel", was)); // roh
        }
    }
    /// The free correction, once: the layout as the person knows it; the capacity stays, only its split follows.
    pub fn stadion_korrigieren(&mut self, mut neu: Stadion) {
        let kap = self.stadion.plaetze_summe();
        neu.bau = std::mem::take(&mut self.stadion.bau);
        neu.chronik = std::mem::take(&mut self.stadion.chronik);
        neu.an = true;
        neu.korrigiert = true;
        neu.echt = self.stadion.echt;
        neu.eichen(kap);
        self.stadion = neu;
        if self.stadion_aktiv() { self.wi.stufen[0] = self.stadion.stufe(); }
    }
    /// Renames a stand (free) and tells the press.
    pub fn stadion_umbenennen(&mut self, seite: usize, name: &str) {
        let name = name.trim();
        if seite > 3 || name.is_empty() || self.stadion.seiten[seite].name == name { return; }
        let alt = self.stadion_teilname(seite as u8);
        self.stadion.seiten[seite].name = name.to_string();
        let cn = self.club().name.clone();
        self.news(&crate::tf!("st.umbenannt_titel", cn.clone(), name), &crate::tf!("st.umbenannt_text", alt, name, cn));
    }
    /// A stadium facility level finished the old way (a save from before the model): a tier on the lowest stand.
    pub fn stadion_stufe_ausbau(&mut self) {
        let Some(i) = (0..4).filter(|&i| self.stadion.seiten[i].art == TRIBUENE && self.stadion.seiten[i].raenge < 3).min_by_key(|&i| self.stadion.seiten[i].raenge) else { return };
        let k = self.stadion.plaetze_summe();
        self.stadion.anwenden(i as u8, RANG);
        if self.stadion.plaetze_summe() <= k { self.stadion.eichen(k); }
        self.wi.stufen[0] = self.stadion.stufe();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_passt_zur_stufe() {
        for s in 1..=5 {
            let st = Stadion::standard(s);
            assert_eq!(st.stufe(), s, "level {s}");
            let steh = st.steh_anteil();
            assert!(steh > 0.05 && steh < 0.25, "level {s}: standing {steh}");
        }
    }

    /// A club the local data repo's stadien pack does not know (tests also read ../mods): the default ground.
    fn ohne_paket() -> Career {
        let w = crate::world::testwelt(7);
        let i = (0..w.clubs.len()).find(|&i| eintrag(&w.clubs[i].name).is_none()).unwrap();
        Career::new(w, i, "Test") // roh
    }
    /// Any club's ground for its page: an estimate says so, the pack's real one and our own do not.
    #[test]
    fn stadion_anderer_vereine() {
        let mut c = ohne_paket();
        let fremd = (0..c.world.clubs.len()).find(|&i| i != c.own && eintrag(&c.world.clubs[i].name).is_none()).unwrap();
        let (s, plan, kap) = c.stadion_von(fremd);
        assert!(!plan && !kap && (s.plaetze_summe() - c.stadion_schaetzung(fremd)).abs() < 2.0);
        c.wirtschaft_an();
        assert_eq!(c.stadion_von(c.own).0, c.stadion);
        if let Some(i) = (0..c.world.clubs.len()).find(|&i| i != c.own && eintrag(&c.world.clubs[i].name).is_some_and(|e| e["kapazitaet"].as_f64().is_some_and(|k| k > 500.0))) {
            let (s, _, kap) = c.stadion_von(i);
            assert!(kap && (s.plaetze_summe() - eintrag(&c.world.clubs[i].name).unwrap()["kapazitaet"].as_f64().unwrap()).abs() < 2.0);
        }
    }
    /// A new career is calibrated to the real capacity, an old save keeps its capacity; the level follows the model.
    #[test]
    fn eichung_und_alter_spielstand() {
        let mut c = ohne_paket();
        c.wirtschaft_an();
        assert!(c.stadion.an && c.stadion_aktiv());
        assert!((c.kapazitaet() - c.stadion.plaetze_summe()).abs() < 1.0);
        assert_eq!(c.wi.stufen[0], c.stadion.stufe());
        // without real data: never above the top of its tier's range
        let hi = crate::mensch::arr("vereinswelt", "stadion.ohne_daten")[0][1].as_f64().unwrap(); // roh
        assert!(c.kapazitaet() <= hi + 1.0 && c.kapazitaet() <= c.stadion_schaetzung(c.own) + 1.0, "{}", c.kapazitaet());
        // the pack's ground with its real capacity
        let e: Value = serde_json::json!({"treffer": "sicher", "form": "eckig", "laufbahn": false, "kapazitaet": 25700, "liga": "Premier League", // roh
            "seiten": [{"da": true, "raenge": 2, "anteil": 0.3, "name": "Johnny Haynes Stand"}, {"da": true, "raenge": 1, "anteil": 0.2}, {"da": true, "raenge": 2, "anteil": 0.35, "name": "Riverside Stand"}, {"da": true, "raenge": 1, "anteil": 0.15}], // roh
            "ecken": [false, false, false, true]});
        let mut s = Stadion::aus_paket(&e).unwrap();
        assert_eq!(s.seiten[0].name, "Riverside Stand", "the bigger long side is the main stand"); // roh
        s.eichen(25_700.0);
        assert!((s.plaetze_summe() - 25_700.0).abs() < 1.0);
        assert!(Stadion::aus_paket(&serde_json::json!({"treffer": "unsicher", "seiten": e["seiten"]})).is_none(), "unsure matches are not used"); // roh
        // an old save: the model comes with the capacity it had (serde default, built on loading)
        let mut alt = ohne_paket();
        alt.wirtschaft_an();
        let mut j = serde_json::to_value(&alt).unwrap();
        j.as_object_mut().unwrap().remove("stadion"); // roh
        let mut alt: Career = serde_json::from_value(j).unwrap();
        assert!(!alt.stadion.an);
        let k0 = alt.kapazitaet();
        alt.wirtschaft_an();
        assert!(alt.stadion.an && (alt.kapazitaet() - k0).abs() < 1.0, "{} vs {k0}", alt.kapazitaet());
        // switched off: the old formula, the model waits
        alt.set_feature("stadion", false); // roh
        assert!(alt.stadion_plaetze().is_none());
    }

    /// The pack came after the career: the untouched default ground becomes the real one, a changed one stays.
    #[test]
    fn echtes_stadion_nachgeholt() {
        let e: Value = serde_json::json!({"treffer": "sicher", "form": "rund", "kapazitaet": 75024, "ecken": [true, true, true, true], // roh
            "seiten": [{"da": true, "raenge": 3, "dach": true}, {"da": true, "raenge": 3, "dach": true}, {"da": true, "raenge": 3, "dach": true}, {"da": true, "raenge": 3, "dach": true}]}); // roh
        let mut c = ohne_paket();
        c.wirtschaft_an();
        c.stadion_umbenennen(1, "Test End"); // roh
        let (alt, k0) = (c.stadion.clone(), c.kapazitaet());
        assert!(alt.an && !alt.echt);
        let umbau = Umbau { teil: 0, art: DACH, fertig: 1, kosten: 0.0 };
        for s in [
            Stadion { korrigiert: true, ..alt.clone() },
            Stadion { chronik: vec![(1, ("st.werk.rang".into(), vec![]))], ..alt.clone() }, // roh
            Stadion { bau: vec![umbau], ..alt.clone() },
        ] {
            c.stadion = s.clone();
            c.stadion_echt_nachholen(&e);
            assert_eq!(c.stadion, s, "a changed ground stays");
        }
        c.stadion = alt.clone();
        c.stadion_echt_nachholen(&serde_json::json!({"treffer": "unsicher", "seiten": e["seiten"]})); // roh
        assert_eq!(c.stadion, alt, "an unsure match changes nothing");
        c.stadion_echt_nachholen(&e);
        assert!(c.stadion.echt && c.stadion.rund && c.stadion.seiten[1].name == "Test End"); // roh
        assert!((c.kapazitaet() - k0).abs() < 1.0, "{} vs {k0}", c.kapazitaet());
        assert_eq!(c.wi.stufen[0], 5);
    }

    /// A tier more: paid from the infrastructure pot, fewer places while building, more when finished, in the chronicle.
    #[test]
    fn ausbau() {
        let mut c = ohne_paket();
        c.wirtschaft_an();
        c.world.clubs[c.own].balance = 1e10;
        c.infra_topf = Some(1e10);
        let i = (0..4).find(|&i| c.stadion.seiten[i].art == TRIBUENE && c.stadion.seiten[i].raenge < 3).unwrap() as u8;
        let k0 = c.kapazitaet();
        let (mehr, _, _) = c.stadion_vorschau(i, RANG);
        assert!(mehr > 0.0);
        let kosten = c.stadion_kosten(i, RANG);
        let geld = c.club().balance;
        c.stadion_bauen(i, RANG).unwrap();
        assert!((geld - c.club().balance - kosten).abs() < 1.0);
        assert!(c.kapazitaet() < k0, "the building site closes places");
        assert!(c.stadion_bauen(i, RANG).is_err(), "one work at a time per part");
        for _ in 0..Career::stadion_dauer(RANG) + 1 { c.world.day = (c.world.day + 1) % crate::date::SEASON_DAYS; if c.world.day == 0 { c.world.season += 1; } c.stadion_tag(); }
        assert!(c.stadion.bau.is_empty() && (c.kapazitaet() - k0 - mehr).abs() < 1.0, "{} {k0} {mehr}", c.kapazitaet());
        assert_eq!(c.stadion.chronik.len(), 1);
        assert_eq!(c.wi.stufen[0], c.stadion.stufe());
        // the free correction keeps the capacity
        let k1 = c.kapazitaet();
        let mut n = c.stadion.clone();
        n.laufbahn = true;
        n.seiten[1] = Seite::default();
        c.stadion_korrigieren(n);
        assert!((c.kapazitaet() - k1).abs() < 1.0 && c.stadion.korrigiert && c.stadion.laufbahn);
        assert!(c.stadion_atmo() < v("eng_atmosphaere") * 0.6, "a track keeps the crowd away");
    }
}
