//! Settings › Features in bundles and presets (Fabian 22.12.: features that belong together share one switch, elementary
//! ones have none). The features of `game::FEATURES` stay the keys in the save; this module only says which switch turns
//! which of them, so a save from before keeps every single state (a mixed switch shows "Mixed" until it is clicked).
//! To change the assignment or a preset, edit the two tables below; the tests check that every feature has one place.

use crate::game::{Career, OPT_IN};

/// One switch: its parts (features, or a part of the load model "bl_…") and its state in each of the PRESETS
/// (None: presets leave it alone).
pub struct Schalter { pub id: &'static str, pub teile: &'static [&'static str], pub preset: Option<[bool; 4]> }

/// The presets and their negotiation pace (0 instant, 1 brisk, 2 realistic). The last one is the state of a new career.
pub const PRESETS: [(&str, u8); 4] = [("minimal", 0), ("klassisch", 0), ("realistisch", 2), ("immersiv", 1)]; // roh
pub const STANDARD: usize = 3;
/// The place after the PRESETS: the person's own one (`Eigenes`), offered once it is saved.
pub const EIGENES: usize = PRESETS.len();
/// The last part of its text key "ui.preset.…".
pub fn preset_name(i: usize) -> &'static str { PRESETS.get(i).map_or(crate::id("meins"), |p| p.0) }

/// "My preset": every part of every switch, the technical ones too, and the negotiation pace. One for all careers, in a
/// file beside the other settings. A part the file does not know (a newer feature) takes its default, an unknown one is ignored.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Debug)]
pub struct Eigenes { #[serde(default)] teile: std::collections::BTreeMap<String, bool>, #[serde(default = "tempo_neu")] tempo: u8 } // roh
fn tempo_neu() -> u8 { crate::game::TEMPO_NEU }
impl Eigenes {
    pub fn datei() -> std::path::PathBuf { crate::game::save_dir().join("../features_preset.json") } // roh
    pub fn laden(p: &std::path::Path) -> Option<Eigenes> {
        let mut e: Eigenes = serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()?;
        if e.tempo > 2 { e.tempo = tempo_neu(); }
        Some(e)
    }
    pub fn speichern(&self, p: &std::path::Path) -> Result<(), String> { std::fs::write(p, serde_json::to_string_pretty(self).map_err(|e| e.to_string())?).map_err(|e| e.to_string()) }
    fn an(&self, teil: &str) -> bool { self.teile.get(teil).copied().unwrap_or(!OPT_IN.contains(&teil)) }
}

const fn s(id: &'static str, teile: &'static [&'static str], preset: Option<[bool; 4]>) -> Schalter { Schalter { id, teile, preset } }
const fn p(minimal: u8, klassisch: u8, realistisch: u8, immersiv: u8) -> Option<[bool; 4]> { Some([minimal == 1, klassisch == 1, realistisch == 1, immersiv == 1]) }

/// The switches in collapsible groups with one master switch each.
pub static FEATURE_GRUPPEN: [(&str, &[Schalter]); 8] = [
    ("spiel", &[ // roh
        s("gegner", &["gegnertaktik", "gegner_typ", "gegner_lage", "gegner_scout", "gegner_lernt", "gegner_plan_b"], p(1, 1, 1, 1)), // roh
        s("gegner_mutig", &["gegner_mutig"], p(0, 1, 1, 1)), // roh
        s("gegner_spieler", &["gegner_spieler"], p(0, 0, 1, 1)), // roh
        s("ansprache_fl27", &["ansprache_fl27"], p(0, 0, 1, 1)), // roh
        s("gegner_liest", &["gegner_liest"], p(0, 0, 1, 1)), // roh
        s("ki_saisonziel", &["ki_saisonziel"], p(0, 0, 1, 1)), // roh
        s("ki_halbzeit", &["ki_halbzeit"], p(0, 0, 1, 1)), // roh
        s("ki_rotation", &["ki_rotation"], p(0, 0, 1, 1)), // roh
        s("plaetze", &["parallel", "tormeldungen"], p(1, 1, 1, 1)), // roh
        s("co_impulse", &["laufarbeit", "spielvorbereitung", "rekordjagd"], p(0, 1, 1, 1)), // roh
        s("touren", &["touren"], p(0, 1, 1, 1)), // roh
        s("ausdauer_real", &["ausdauer_real"], p(0, 0, 1, 1)), // roh
        s("wetter_sim", &["wetter_sim"], p(0, 0, 1, 1)), // roh
        s("spieltiefe", &["spieltiefe"], p(0, 0, 1, 1)), // roh
        s("verletzungen", &["behandlung", "bl_rueckfall", "bl_reise", "bl_dichte"], p(0, 0, 1, 1)), // roh
    ]),
    ("kader", &[ // roh
        s("gespraeche", &["gespraeche"], p(0, 1, 1, 1)), // roh
        s("jugend", &["nachwuchs", "leihen"], p(0, 1, 1, 1)), // roh
        s("skilltree", &["skilltree"], p(0, 1, 0, 1)), // roh
        s("eingewoehnung", &["eingewoehnung"], p(0, 0, 1, 1)), // roh
        s("eingespielt", &["eingespielt"], p(0, 0, 1, 1)), // roh
        s("exverein", &["exverein"], p(0, 0, 1, 1)), // roh
        s("stab_lebt", &["stab_lebt"], p(0, 1, 1, 1)), // roh
        s("charaktere", &["charaktere"], p(0, 0, 1, 1)), // roh
        s("spieler_details", &["spieler_details"], None), // roh
    ]),
    ("transfers", &[ // roh
        s("beraterwunsch", &["berater", "wechselwunsch"], p(0, 0, 1, 1)), // roh
        s("chancen", &["chancen", "interesse"], p(1, 1, 0, 1)), // roh
        s("finanzregeln", &["ffp", "gehaltsgrenzen"], p(0, 0, 1, 1)), // roh
        s("arbeitserlaubnis", &["arbeitserlaubnis"], p(0, 0, 1, 0)), // roh
        s("vereinsprofile", &["vereinsprofile"], p(0, 0, 1, 1)), // roh
        s("sportdirektoren", &["sportdirektoren"], p(0, 0, 1, 1)), // roh
        s("sponsoren", &["sponsoren"], p(0, 1, 1, 1)), // roh
        s("live_verhandlung", &["live_verhandlung"], None), // roh
    ]),
    ("verein", &[ // roh
        s("erwartungen", &["vorstandsziele", "fanerwartung", "sd_einwand"], p(0, 1, 1, 1)), // roh
        s("entlassung", &["entlassung"], p(0, 0, 1, 1)), // roh
        s("trainerleben", &["privat", "manager"], p(0, 0, 0, 1)), // roh
        s("stadion", &["stadion"], None), // roh
    ]),
    ("momente", &[ // roh
        s("medien", &["medien"], p(0, 0, 0, 1)), // roh
        s("momente", &["feiern", "neuzugang_details", "saisonrueckblick"], p(0, 1, 1, 1)), // roh
        s("atmosphaere", &["atmosphaere"], None), // roh
    ]),
    ("hymnen", &[ // roh
        s("hymnen_europa", &["hymnen_europa"], p(0, 1, 1, 1)), // roh
        s("hymnen_pokale", &["hymnen_pokale"], p(0, 1, 1, 1)), // roh
    ]),
    ("tv", &[ // roh
        s("tvbild", &["tv", "tv_torkarte", "tv_angriff", "tv_momentum", "tv_laufweg", "tv_serien"], None), // roh
        s("tv_einzel", &["tv_einzel"], None), // roh
        s("tv_mann", &["tv_mann"], None), // roh
        s("tv_stand", &["tv_stand"], None), // roh
        s("tv_ausblick", &["tv_ausblick"], None), // roh
        s("tv_verlauf", &["tv_verlauf"], None), // roh
        s("tv_beste", &["tv_beste"], None), // roh
        s("tv_geschichten", &["tv_geschichten"], None), // roh
        s("tv_stadion", &["tv_stadion"], None), // roh
        s("tv_positionen", &["tv_positionen"], None), // roh
        // FL27 shows its own notes for these
        s("tv_wechsel", &["tv_wechsel"], None), // roh
    ]),
    ("technik", &[ // roh
        s("live_mitlesen", &["live_mitlesen"], None), // roh
        s("ingame_bilder", &["ingame_bilder"], None), // roh
        s("spielervergleich", &["spielervergleich"], None), // roh
        s("spinne_fl27", &["spinne_fl27"], None), // roh
        // reads the game's own models: left out of a later store version (itch.io, Steam)
        s("figur_3d", &["figur_3d"], None), // roh
        s("ki_foto_live", &["ki_foto_live"], None), // roh
        s("echte_ergebnisse", &["echte_ergebnisse"], None), // roh
        s("sandbox", &["sandbox"], None), // roh
        s("live_wechsel", &["live_wechsel"], None), // roh
        s("spieltitel", &["spieltitel"], None), // roh
        s("gegner_fl27", &["gegner_fl27"], None), // roh
        s("verletzung_suche", &["verletzung_suche"], None), // roh
    ]),
];
/// Features without a switch: always on in a new career. A save that had one off keeps it off, with a line to switch it on.
pub const ELEMENTAR: [&str; 11] = ["fl27_werte", "momentum", "mann_des_spiels", "zuschauer", "herausragend", "gedaechtnis", "gleichstand", "schiri", "tv_platz", "kaufoption", "rivalitaet"]; // roh

pub fn alle() -> impl Iterator<Item = &'static Schalter> { FEATURE_GRUPPEN.iter().flat_map(|g| g.1.iter()) }

impl Schalter {
    /// Off in a new career; the group's "On" leaves it alone (a test, or display only), it is switched on only on its own.
    pub fn opt_in(&self) -> bool { self.teile.iter().all(|t| OPT_IN.contains(t)) }
    /// The key of its name; the description is the same key with ".info".
    pub fn key(&self) -> String { if let [t] = self.teile { teil_key(t) } else { format!("ui.schalter.{}", self.id) } }
    /// Does the search text hit its name, its description or one of its parts?
    pub fn passt(&self, suche: &str) -> bool {
        let q = suche.trim().to_lowercase();
        let t = |k: String| crate::inhalt::t(&k).to_lowercase().contains(&q);
        q.is_empty() || t(self.key()) || t(format!("{}.info", self.key())) || self.teile.iter().any(|x| t(teil_key(x)))
    }
}
/// The name key of a single part.
pub fn teil_key(teil: &str) -> String { match teil.strip_prefix("bl_") { Some(b) => format!("ui.bl.e.{b}"), None => format!("ui.features.{teil}") } } // roh
fn belastung(teil: &str) -> Option<u8> {
    match teil { "bl_rueckfall" => Some(crate::belastung::RUECKFALL), "bl_reise" => Some(crate::belastung::REISE), "bl_dichte" => Some(crate::belastung::DICHTE), _ => None } // roh
}

/// CalcioM's ratings are the standard (Fabian 26.12.): the player comparison is on in a new career, and without a choice in Settings › Display the CalcioM formula is shown (wertung::fuer).
const VERGLEICH: &str = "spielervergleich"; // roh

/// What a preset replaced, for Undo.
pub struct Vorher { teile: Vec<(&'static str, bool)>, tempo: u8 }

impl Career {
    pub fn teil_an(&self, teil: &str) -> bool { match belastung(teil) { Some(b) => self.world.belastung_an(b), None => self.feature(teil) } }
    fn teil_setzen(&mut self, teil: &str, an: bool) {
        match belastung(teil) { Some(b) => if an { self.world.belastung_aus &= !b } else { self.world.belastung_aus |= b }, None => self.set_feature(teil, an) }
    }
    /// 0 on, 1 mixed, 2 off.
    pub fn schalter_stand(&self, s: &Schalter) -> usize {
        match s.teile.iter().filter(|t| self.teil_an(t)).count() { 0 => 2, n if n == s.teile.len() => 0, _ => 1 }
    }
    pub fn schalter_setzen(&mut self, s: &Schalter, an: bool) { for t in s.teile { self.teil_setzen(t, an); } }
    /// The switches of a group that are fully on, and the group's state: 0 on, 1 mixed, 2 off. Every switch the open group
    /// shows counts.
    pub fn gruppe_stand(&self, gruppe: &[Schalter]) -> (usize, usize) {
        let n = |k: usize| gruppe.iter().filter(|s| self.schalter_stand(s) == k).count();
        (n(0), if n(0) == gruppe.len() { 0 } else if n(2) == gruppe.len() { 2 } else { 1 })
    }
    /// The group's master switch: off is off for all of them, on leaves the opt-in switches as they are.
    pub fn gruppe_setzen(&mut self, gruppe: &[Schalter], an: bool) { for s in gruppe.iter().filter(|s| !an || !s.opt_in()) { self.schalter_setzen(s, an); } }
    pub fn eigenes_preset(&self) -> Eigenes { Eigenes { teile: alle().flat_map(|s| s.teile).map(|t| (t.to_string(), self.teil_an(t))).collect(), tempo: self.verhandlungstempo } }
    pub fn eigenes_aktiv(&self, e: &Eigenes) -> bool { self.verhandlungstempo == e.tempo && alle().flat_map(|s| s.teile).all(|t| self.teil_an(t) == e.an(t)) }
    pub fn eigenes_anwenden(&mut self, e: &Eigenes) -> Vorher {
        let vorher = Vorher { teile: alle().flat_map(|s| s.teile).map(|&t| (t, self.teil_an(t))).collect(), tempo: self.verhandlungstempo };
        for t in alle().flat_map(|s| s.teile) { self.teil_setzen(t, e.an(t)); }
        self.verhandlungstempo = e.tempo;
        vorher
    }
    /// The preset the career matches exactly; None: own settings.
    pub fn preset_aktiv(&self) -> Option<usize> {
        (0..PRESETS.len()).find(|&i| self.verhandlungstempo == PRESETS[i].1 && alle().all(|s| s.preset.is_none_or(|p| self.schalter_stand(s) == if p[i] { 0 } else { 2 })))
    }
    pub fn preset_anwenden(&mut self, i: usize) -> Vorher {
        let vorher = Vorher { teile: alle().filter(|s| s.preset.is_some()).flat_map(|s| s.teile).map(|&t| (t, self.teil_an(t))).collect(), tempo: self.verhandlungstempo };
        for s in alle() { if let Some(p) = s.preset { self.schalter_setzen(s, p[i]); } }
        self.verhandlungstempo = PRESETS[i].1;
        vorher
    }
    pub fn preset_zurueck(&mut self, v: &Vorher) {
        for (t, an) in &v.teile { self.teil_setzen(t, *an); }
        self.verhandlungstempo = v.tempo;
    }
    /// The preset chosen for a new career. The letters and goals of the first day were written with everything on:
    /// without board goals the letter and the cup goals go again.
    /// EIGENES without a readable file starts like the standard.
    pub fn preset_start(&mut self, i: usize, eigenes: Option<&Eigenes>) {
        match eigenes {
            Some(e) if i == EIGENES => { self.eigenes_anwenden(e); }
            _ if i < PRESETS.len() && i != STANDARD => { self.preset_anwenden(i); }
            _ => return,
        }
        if self.feature("vorstandsziele") { return; } // roh
        self.inbox.retain(|m| !ist_zielbrief(m));
        self.nebenziele.clear();
        self.nebenziele_setzen();
    }
    /// Daily: the board's letter about the goals is settled once the goals are switched off (its answer would come too
    /// late). Not at the click itself, so that Undo on the same day finds it open.
    pub fn schalter_tag(&mut self) {
        if self.feature("vorstandsziele") { return; } // roh
        for m in self.inbox.iter_mut().filter(|m| !m.done && ist_zielbrief(m)) { m.done = true; }
    }
    /// Every career from before gets the player comparison once, so it shows CalcioM's ratings (Fabian 29.12.); switched
    /// off afterwards it stays off.
    pub fn werte_schalter_nachtragen(&mut self) {
        self.aus.retain(|a| a.trim_start_matches('+') != "fl27_ovr"); // roh: no switch any more since 28.12., always on
        if self.werte_standard >= 2 { return; }
        self.werte_standard = 2;
        self.set_feature(VERGLEICH, true);
    }
    /// Elementary features this save still has switched off from before.
    pub fn elementar_aus(&self) -> Vec<&'static str> { ELEMENTAR.iter().copied().filter(|f| !self.feature(f)).collect() }
}
fn ist_zielbrief(m: &crate::game::Msg) -> bool { matches!(&m.action, crate::game::Action::Wahl { art, .. } if art.starts_with("vziel:")) } // roh

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::FEATURES;
    fn karriere() -> Career { let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); c.verhandlungstempo = crate::game::TEMPO_NEU; c } // tests start with instant talks
    fn schalter(id: &str) -> &'static Schalter { alle().find(|s| s.id == id).unwrap() }

    #[test]
    fn jede_funktion_genau_einmal() {
        let teile: Vec<&str> = alle().flat_map(|s| s.teile.iter().copied()).chain(ELEMENTAR).collect();
        for f in FEATURES.into_iter().chain(["bl_rueckfall", "bl_reise", "bl_dichte"]) { assert_eq!(teile.iter().filter(|t| **t == f).count(), 1, "{f}"); }
        assert_eq!(teile.len(), FEATURES.len() + 3, "no unknown part");
        for s in alle() {
            assert_eq!(alle().filter(|x| x.id == s.id).count(), 1, "{}", s.id);
            assert!(s.opt_in() || s.teile.iter().all(|t| !OPT_IN.contains(t)), "{}: a new career would show a mixed switch", s.id);
        }
        assert_eq!(alle().count(), 64);
    }
    /// A new career is exactly "Immersive", with today's defaults: nothing changes without a click.
    #[test]
    fn standard_ist_immersiv() {
        let mut c = karriere();
        assert!(c.aus.is_empty() && c.world.belastung_aus == 0 && c.elementar_aus().is_empty());
        assert_eq!(c.preset_aktiv(), Some(STANDARD));
        c.preset_anwenden(STANDARD);
        assert!(c.aus.is_empty() && c.world.belastung_aus == 0 && c.verhandlungstempo == crate::game::TEMPO_NEU);
        for i in 0..PRESETS.len() { for j in 0..i { assert!(PRESETS[i].1 != PRESETS[j].1 || alle().any(|s| s.preset.is_some_and(|p| p[i] != p[j])), "{} = {}", PRESETS[i].0, PRESETS[j].0); } }
    }
    #[test]
    fn preset_anwenden_und_zurueck() {
        let mut c = karriere();
        // a mixed start: one part of a bundle off, a part of the load model off, a switch outside the presets off
        c.set_feature("gegner_lernt", false);
        c.set_feature("tv_serien", false);
        c.set_feature("live_wechsel", true);
        c.world.belastung_aus = crate::belastung::REISE;
        let mut alt = c.aus.clone();
        assert_eq!(c.preset_aktiv(), None);
        for i in 0..PRESETS.len() {
            let v = c.preset_anwenden(i);
            assert_eq!(c.preset_aktiv(), Some(i), "{}", PRESETS[i].0);
            assert!(!c.feature("tv_serien") && c.feature("live_wechsel"), "presets leave the technical switches alone");
            c.preset_zurueck(&v);
            let mut neu = c.aus.clone();
            (alt.sort(), neu.sort());
            assert_eq!((neu, c.world.belastung_aus, c.verhandlungstempo), (alt.clone(), crate::belastung::REISE, crate::game::TEMPO_NEU));
        }
        c.preset_anwenden(1);
        c.schalter_setzen(schalter("medien"), true);
        assert_eq!(c.preset_aktiv(), None, "one switch off the preset: own settings");
    }
    /// A save from before with single and elementary features off comes back exactly so.
    #[test]
    fn alte_karriere_bleibt() {
        let mut c = karriere();
        for f in ["gegner_typ", "schiri", "gleichstand", "ffp", "gehaltsgrenzen"] { c.set_feature(f, false); }
        c.set_feature("spieltitel", true);
        c.world.belastung_aus = crate::belastung::DICHTE;
        let alt = (c.aus.clone(), c.world.belastung_aus, c.verhandlungstempo);
        let c: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!((c.aus.clone(), c.world.belastung_aus, c.verhandlungstempo), alt);
        assert_eq!([c.schalter_stand(schalter("gegner")), c.schalter_stand(schalter("finanzregeln")), c.schalter_stand(schalter("verletzungen")), c.schalter_stand(schalter("plaetze"))], [1, 2, 1, 0]);
        assert_eq!(c.elementar_aus(), ["gleichstand", "schiri"]);
        assert!(!c.feature("schiri") && c.feature("spieltitel"));
    }
    /// Switching off in the middle of things leaves nothing behind: ultimatum, tour, wish to leave, goal letter, exhaustion.
    #[test]
    fn abschalten_laesst_nichts_haengen() {
        let mut c = karriere();
        assert!(c.inbox.iter().any(|m| !m.done && ist_zielbrief(m)));
        let p = c.squad()[3];
        c.wunsch_melden(p, 0, 0, false);
        c.ultimatum = Some(c.abs() + 5);
        c.manager_an();
        c.mgr.stress = 100.0;
        c.privat.stress = 100.0;
        let muede = (c.mgr_wert(0), c.stress_faktor());
        c.preset_anwenden(0);
        assert!(c.mgr_wert(0) > muede.0 && c.stress_faktor() == 1.0 && muede.1 < 1.0, "no exhaustion without the coach's life");
        assert!(c.inbox.iter().any(|m| !m.done && ist_zielbrief(m)), "Undo on the same day finds the letter open");
        for _ in 0..21 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.end_day().unwrap(); }
        assert!(!c.inbox.iter().any(|m| !m.done && ist_zielbrief(m)));
        assert!(c.ultimatum.is_none() && !c.fired);
        assert!(c.wm.wuensche.is_empty() && !c.world.players[p].ps.wunsch);
    }
    #[test]
    fn start_mit_preset() {
        let mut c = karriere();
        let (briefe, ziele) = (c.inbox.len(), c.nebenziele.iter().filter(|z| !z.key.contains(':')).map(|z| z.key.clone()).collect::<Vec<_>>());
        c.preset_start(STANDARD, None);
        assert_eq!(c.inbox.len(), briefe);
        c.preset_start(EIGENES, None);
        assert_eq!((c.preset_aktiv(), c.inbox.len()), (Some(STANDARD), briefe), "no saved preset: the standard");
        c.preset_start(0, None);
        assert_eq!((c.preset_aktiv(), c.inbox.len()), (Some(0), briefe - 1));
        assert_eq!(c.nebenziele.iter().map(|z| z.key.clone()).collect::<Vec<_>>(), ziele, "the cup goals are gone, the drawn ones the same");
    }
    /// Counter and state of every group are those of the rows the open group shows; the group's "On" starts no test.
    #[test]
    fn gruppen_zaehlen_alle_schalter() {
        let mut c = karriere();
        let stand = |c: &Career| FEATURE_GRUPPEN.iter().map(|g| { let (n, s) = c.gruppe_stand(g.1); (n, g.1.len(), s) }).collect::<Vec<_>>();
        assert_eq!(stand(&c), [(15, 15, 0), (9, 9, 0), (7, 8, 1), (4, 4, 0), (3, 3, 0), (2, 2, 0), (10, 11, 1), (5, 12, 1)], "a new career");
        for (_, g) in &FEATURE_GRUPPEN {
            let opt = g.iter().filter(|s| s.opt_in()).count();
            c.gruppe_setzen(g, false);
            assert_eq!(c.gruppe_stand(g), (0, 2));
            c.gruppe_setzen(g, true);
            assert_eq!(c.gruppe_stand(g), (g.len() - opt, if opt == 0 { 0 } else { 1 }));
            for s in g.iter() { c.schalter_setzen(s, true); }
            assert_eq!(c.gruppe_stand(g), (g.len(), 0));
            c.gruppe_setzen(g, true);
            assert_eq!(c.gruppe_stand(g), (g.len(), 0), "On keeps a test that is on");
        }
        c.set_feature("tv_serien", false);
        assert_eq!(c.gruppe_stand(FEATURE_GRUPPEN[6].1), (10, 1), "a mixed switch is not on");
    }
    /// My preset: saved, loaded, applied to another career and at a career's start; new features take their default.
    #[test]
    fn eigenes_preset_speichern_laden_start() {
        let datei = std::env::temp_dir().join(format!("calciom-preset-{}.json", std::process::id()));
        let mut c = karriere();
        for f in ["spielervergleich", "sandbox"] { c.set_feature(f, true); }
        for f in ["tv_serien", "vorstandsziele", "medien"] { c.set_feature(f, false); }
        c.world.belastung_aus = crate::belastung::REISE;
        c.verhandlungstempo = 2;
        c.eigenes_preset().speichern(&datei).unwrap();
        let e = Eigenes::laden(&datei).unwrap();
        assert!(e == c.eigenes_preset() && c.eigenes_aktiv(&e));
        // a career start with it: the same switches, and no letter about goals that are off
        let mut neu = karriere();
        let briefe = neu.inbox.len();
        neu.preset_start(EIGENES, Some(&e));
        assert!(neu.eigenes_aktiv(&e) && neu.feature("sandbox") && !neu.feature("tv_serien") && !neu.world.belastung_an(crate::belastung::REISE));
        assert_eq!((neu.verhandlungstempo, neu.inbox.len()), (2, briefe - 1));
        // Undo brings back the technical switches too
        let mut c = karriere();
        let v = c.eigenes_anwenden(&e);
        c.preset_zurueck(&v);
        assert!(c.aus.is_empty() && c.world.belastung_aus == 0 && c.preset_aktiv() == Some(STANDARD));
        // a file from another version: unknown parts ignored, missing ones and a bad pace at their default
        std::fs::write(&datei, r#"{"teile":{"medien":false,"gibt_es_nicht":true},"tempo":9}"#).unwrap();
        c.eigenes_anwenden(&Eigenes::laden(&datei).unwrap());
        assert_eq!((c.aus.clone(), c.world.belastung_aus, c.verhandlungstempo), (vec!["medien".to_string()], 0, crate::game::TEMPO_NEU));
        std::fs::write(&datei, "{").unwrap();
        assert!(Eigenes::laden(&datei).is_none());
        std::fs::remove_file(&datei).unwrap();
    }
    /// CalcioM's ratings: on in a new career; a save from before keeps its display (missing, off and on), once with a message.
    #[test]
    fn calciom_werte_fuer_jede_karriere() {
        use crate::wertung::{fuer, Skala};
        let stand = |c: &Career| (c.feature("spielervergleich"), fuer(None, Some(c)));
        let mut neu = karriere();
        assert_eq!((stand(&neu), fuer(None, None)), ((true, Skala::CalcioM), Skala::CalcioM));
        for x in [Skala::Fl27, Skala::Untere] { assert_eq!(fuer(Some(x), Some(&neu)), x, "a choice stays"); }
        neu.set_feature("spielervergleich", false);
        assert_eq!(stand(&neu), (false, Skala::Fl27));

        let ordner = std::env::temp_dir().join(format!("calciom-werte-{}", std::process::id()));
        std::fs::create_dir_all(&ordner).unwrap();
        let datei = ordner.join("alt.json");
        // a save of 2.2.0 (no field) and one of 2.3.0 (field 1)
        for (feld, aus) in [(None, None), (None, Some(vec!["+fl27_ovr"])), (Some(1), Some(vec!["medien"]))] {
            let mut v = serde_json::to_value(karriere()).unwrap();
            match feld { Some(f) => v["werte_standard"] = serde_json::json!(f), None => { v.as_object_mut().unwrap().remove("werte_standard").unwrap(); } }
            match &aus { Some(a) => v["aus"] = serde_json::json!(a), None => { v.as_object_mut().unwrap().remove("aus").unwrap(); } }
            std::fs::write(&datei, serde_json::to_vec(&v).unwrap()).unwrap();
            let mut c = crate::game::load(&datei).unwrap();
            assert_eq!(stand(&c), (true, Skala::CalcioM), "{aus:?}");
            assert!(!c.aus.iter().any(|x| x.contains("fl27_ovr")), "the switch of before leaves nothing behind");
            // switched off after that it stays off
            c.set_feature("spielervergleich", false);
            std::fs::write(&datei, serde_json::to_vec(&c).unwrap()).unwrap();
            assert_eq!(stand(&crate::game::load(&datei).unwrap()), (false, Skala::Fl27));
        }
        std::fs::remove_dir_all(&ordner).unwrap();
    }
    /// Every language has every text of the page, and the same placeholders as English.
    #[test]
    fn texte_in_allen_sprachen() {
        let datei = |l: &str| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/assets/texte/ui.{l}.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap() };
        let en = datei("en");
        let mut keys: Vec<String> = en.as_object().unwrap().keys().filter(|k| k.starts_with("ui.schalter.") || k.starts_with("ui.preset.") || k.starts_with("ui.einst.gesamtwert")).cloned().collect();
        for s in alle() { keys.extend([s.key(), format!("{}.info", s.key())]); keys.extend(s.teile.iter().map(|t| teil_key(t))); }
        keys.extend(ELEMENTAR.iter().map(|f| teil_key(f)));
        keys.extend(FEATURE_GRUPPEN.iter().map(|g| format!("ui.schalter.gruppe.{}", g.0)));
        for (n, _) in PRESETS { keys.extend([format!("ui.preset.{n}"), format!("ui.preset.{n}.info")]); }
        for l in ["en", "de", "es", "fr", "it", "pt", "el"] {
            let d = datei(l);
            for k in &keys {
                let x = d[k].as_str().unwrap_or("");
                assert!(!x.is_empty(), "{l}: {k}");
                assert_eq!(x.matches("%1").count(), en[k].as_str().unwrap().matches("%1").count(), "{l}: {k}");
            }
        }
    }
    #[test]
    fn suche() {
        assert!(schalter("tvbild").passt("  RESHADE") && !schalter("medien").passt("reshade"));
        assert!(schalter("medien").passt(""));
    }
}
