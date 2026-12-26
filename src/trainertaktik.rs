//! Every coach's own tactic (mysteini 26.12.): the nine sliders, mentality, what he does after winning the ball, crosses
//! and the four switches, as a Taktik9 that belongs to the coach (a bank coach takes it along to a new club). The base
//! is the club's own game plan in the untouched FL27 world (Tactics.bin Plan A in the career's "original" copy), aligned
//! with the coach's last FIFA team tactic where the FIFA data knows him (assets/trainer_fifa.json, FIFA 20–23). The
//! admin page edits it (source 3), during the season too. Used by the background simulation (World::ki_plan, match
//! depth), by the opponent plan against the own club and so by what CalcioM writes into FL27 at kick-off.
use crate::taktik9::{Taktik9, REGLER, SCHALTER};
use crate::world::World;
use std::collections::HashMap;
use std::path::Path;

/// Where a profile comes from (text keys "tt.quelle.<n>"): 0 the playing idea alone, 1 FL27, 2 FL27 and FIFA, 3 admin.
pub const QUELLEN: [&str; 4] = ["idee", "fl27", "fl27_fifa", "admin"]; // roh
fn g(k: &str) -> f32 { crate::regeln::f("spielideen", &format!("trainertaktik.{k}")) } // roh
fn ri(n: &str) -> usize { REGLER.iter().position(|x| *x == n).unwrap() }
fn si(n: &str) -> usize { SCHALTER.iter().position(|x| *x == n).unwrap() }

/// A team's game plan in FL27: compactness, support range and defensive line (1–10) and the seven switches in the
/// encoding of game::Tactic (angriff, aufbau, breite, stellung, abwehr, kontrolle, pressing; fl27.rs schalter_schreiben).
#[derive(Clone, Copy, Debug)]
pub struct Fl27Plan { pub kompakt: u8, pub unterst: u8, pub linie: u8, pub schalter: [u8; 7] }

/// Every team's Plan A of a pesdb folder: team id → plan (empty when Tactics.bin cannot be read).
pub fn fl27_plaene(pesdb: &Path) -> HashMap<u32, Fl27Plan> {
    let mut m = HashMap::new();
    let Ok(roh) = std::fs::read(pesdb.join("Tactics.bin")) else { return m }; // roh
    let Ok((_, t)) = crate::fl27::unpack(&roh) else { return m };
    let le = |o: usize| u32::from_le_bytes([t[o], t[o + 1], t[o + 2], t[o + 3]]);
    for i in 0..t.len() / 12 {
        let o = i * 12;
        let (team, w) = (le(o + 4), le(o + 8));
        if w >> 24 & 1 != 0 { continue; } // Plan B
        let b = |n: u32| (w >> n & 1) as u8;
        m.entry(team).or_insert(Fl27Plan { kompakt: (w & 15) as u8 + 1, unterst: (w >> 4 & 15) as u8 + 1, linie: (w >> 8 & 15) as u8 + 1, schalter: [b(25), b(30), b(28), b(23), b(29), b(27), b(26)] });
    }
    m
}

/// The sliders a FL27 game plan stands for (the reverse of taktik9::uebersetzen), on top of the playing idea `k`.
pub fn aus_fl27(k: &mut Taktik9, p: &Fl27Plan) {
    let [angriff, aufbau, breite, stellung, abwehr, kontrolle, pressing] = p.schalter;
    // long build-up, else short for a possession side and mixed for a counter side
    let pass: u8 = if aufbau == 0 { 4 } else if angriff == 0 { 3 } else { 2 };
    // support close (high value) = patient; the attack style tips it (measured on the 3. Liga 26.12.: the support value
    // alone gave tempo 4 almost everywhere)
    let tempo = (6.0 - p.unterst as f32 / 2.0 + if angriff == 0 { 0.5 } else { -0.5 }).round().clamp(1.0, 5.0) as u8;
    let vorne = abwehr == 0;
    let aggressiv = pressing == 0;
    let mut kompakt = ((p.kompakt as f32) / 2.0).round().clamp(1.0, 5.0) as u8;
    if kontrolle == 1 { kompakt = kompakt.min(2); } else { kompakt = kompakt.max(3); }
    for (n, v) in [("tempo", tempo), ("passweg", pass), ("seite", if breite == 0 { 4 } else { 2 }), ("freiheit", if stellung == 1 { 4 } else { 2 }), ("pressing", match (vorne, aggressiv) { (true, true) => 4, (true, false) | (false, true) => 3, _ => 2 }), ("haerte", if aggressiv { 4 } else { 2 }), ("linie", ((p.linie as f32) / 2.0).round().clamp(1.0, 5.0) as u8), ("kompakt", kompakt)] { k.regler[ri(n)] = v; } // roh
    k.schalter[si("gegenpressing")] = vorne && aggressiv && p.linie >= 6; // roh
    k.schalter[si("abseitsfalle")] = p.linie >= 9; // roh
    // what the game's attack style says, where the sliders alone would read the other way
    let besitz = (tempo <= 2 && pass <= 3) || (tempo == 3 && pass <= 2);
    k.nach_gewinn = match (angriff == 1, besitz) { (true, false) => 2, (false, true) => 1, _ => 0 };
    if breite == 0 { k.flanken = k.flanken.max(4); }
}

/// One coach of the FIFA data: (fifa version, team, defensive style 0–4, depth, defensive width, build-up 0–3,
/// chance creation 0–3, attacking width, players in the box); -1 where FIFA has nothing.
#[derive(Clone, Debug)]
pub struct Fifa { pub fifa: i64, pub verein: String, pub abwehrstil: i64, pub tiefe: i64, pub breite_abwehr: i64, pub aufbau: i64, pub chancen: i64, pub breite_angriff: i64, pub strafraum: i64 }

struct FifaListe { exakt: HashMap<String, usize>, kurz: HashMap<(String, char), Vec<usize>>, liste: Vec<Fifa> }
fn fifa_liste() -> &'static FifaListe {
    static L: std::sync::OnceLock<FifaListe> = std::sync::OnceLock::new();
    L.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(include_str!("../assets/trainer_fifa.json")).unwrap_or_default(); // roh
        let mut l = FifaListe { exakt: HashMap::new(), kurz: HashMap::new(), liste: vec![] };
        for e in v["trainer"].as_array().into_iter().flatten() { // roh
            let s = |i: usize| e[i].as_str().unwrap_or("").to_string();
            let n = |i: usize| e[i].as_i64().unwrap_or(-1);
            let i = l.liste.len();
            l.liste.push(Fifa { fifa: n(3), verein: s(4), abwehrstil: n(5), tiefe: n(6), breite_abwehr: n(7), aufbau: n(8), chancen: n(9), breite_angriff: n(10), strafraum: n(11) });
            for name in [s(0), s(1)] { let k = crate::trainerbank::norm(&name); if !k.is_empty() { l.exakt.entry(k).or_insert(i); } }
            if let Some(k) = nachname_initial(&s(0)) { l.kurz.entry(k).or_default().push(i); }
        }
        l
    })
}
fn nachname_initial(name: &str) -> Option<(String, char)> {
    let n = crate::trainerbank::norm(name);
    let w: Vec<&str> = n.split_whitespace().collect();
    Some((w.last()?.to_string(), w.first()?.chars().next()?)).filter(|_| w.len() >= 2)
}
/// The FIFA entry of a coach by his name: the same name, else the same surname and first initial (only when unique).
pub fn fifa_von(name: &str) -> Option<&'static Fifa> {
    let l = fifa_liste();
    if let Some(&i) = l.exakt.get(&crate::trainerbank::norm(name)) { return l.liste.get(i); }
    match l.kurz.get(&nachname_initial(name)?) { Some(v) if v.len() == 1 => l.liste.get(v[0]), _ => None }
}

/// The sliders a FIFA team tactic stands for (None where FIFA has nothing), and gegenpressing for "press after loss".
fn fifa_regler(f: &Fifa) -> ([Option<f32>; 9], Option<u8>, Option<bool>) {
    let mut r = [None; 9];
    let skala = |x: i64| (x >= 1).then(|| 1.0 + (x.min(100) as f32 - 1.0) / 99.0 * 4.0);
    match f.abwehrstil { 0 => { r[ri("pressing")] = Some(1.5); } 1 => { r[ri("pressing")] = Some(3.0); } 2 => { r[ri("pressing")] = Some(3.5); r[ri("haerte")] = Some(3.5); } 3 => { r[ri("pressing")] = Some(4.0); } 4 => { r[ri("pressing")] = Some(5.0); r[ri("haerte")] = Some(4.0); } _ => {} } // roh
    r[ri(crate::id("linie"))] = skala(f.tiefe);
    r[ri(crate::id("kompakt"))] = skala(f.breite_abwehr).map(|x| 6.0 - x);
    r[ri(crate::id("seite"))] = skala(f.breite_angriff);
    match f.aufbau { 0 => { r[ri("tempo")] = Some(3.0); r[ri("passweg")] = Some(3.0); } 1 => { r[ri("tempo")] = Some(2.0); r[ri("passweg")] = Some(2.0); } 2 => { r[ri("tempo")] = Some(4.0); r[ri("passweg")] = Some(3.0); } 3 => { r[ri("tempo")] = Some(4.0); r[ri("passweg")] = Some(5.0); } _ => {} } // roh
    match f.chancen { 0 => { r[ri("risiko")] = Some(3.0); r[ri("freiheit")] = Some(3.0); } 1 => { r[ri("risiko")] = Some(2.0); r[ri("freiheit")] = Some(2.5); } 2 => { r[ri("risiko")] = Some(4.0); } 3 => { r[ri("risiko")] = Some(4.0); r[ri("freiheit")] = Some(4.0); } _ => {} } // roh
    let ment = (f.strafraum >= 1).then(|| f.strafraum.clamp(1, 7) as u8);
    let gp = (f.abwehrstil >= 0).then_some(f.abwehrstil == 3);
    (r, ment, gp)
}

impl World {
    /// The coach's own tactic at `club`: his profile, else the plain playing idea (trainer_stil).
    pub fn trainer_taktik(&self, club: usize) -> Taktik9 {
        self.trainer_taktik_von(club).map(|x| x.0).unwrap_or_else(|| Taktik9::aus_idee(self.trainer_stil(club)))
    }
    /// The stored profile and its source (QUELLEN), None when he has none yet.
    pub fn trainer_taktik_von(&self, club: usize) -> Option<(Taktik9, u8)> {
        let cl = &self.clubs[club];
        if let Some(t) = cl.trainer.as_ref() { return t.taktik.clone(); }
        cl.taktik_eigen.as_ref().filter(|x| x.0 == cl.manager).map(|x| (x.1.clone(), x.2))
    }
    /// A profile for the coach at `club` (admin page: source 3, kept for good).
    pub fn trainer_taktik_setzen(&mut self, club: usize, k: Taktik9, quelle: u8) {
        let cl = &mut self.clubs[club];
        match cl.trainer.as_mut() { Some(t) => t.taktik = Some((k, quelle)), None => cl.taktik_eigen = Some((cl.manager.clone(), k, quelle)) }
    }
    /// Both formations of the coach at `club` (admin page): a bank coach keeps them, an invented one at his club.
    pub fn trainer_formationen_setzen(&mut self, club: usize, h: Vec<(u8, u8, u8)>, z: Vec<(u8, u8, u8)>) {
        let cl = &mut self.clubs[club];
        match cl.trainer.as_mut() { Some(t) => { t.formation = h; t.ausweich = z; } None => cl.formationen = Some((cl.manager.clone(), h, z)) }
    }
    /// The profile from the data: playing idea, the club's FL27 game plan, the coach's FIFA tactic (spielideen.toml
    /// [trainertaktik] fifa_gewicht), source 0–2.
    pub fn trainer_taktik_aus_daten(&self, club: usize, fl27: Option<&Fl27Plan>) -> (Taktik9, u8) {
        let mut k = Taktik9::aus_idee(self.trainer_stil(club));
        let mut quelle = 0;
        if let Some(p) = fl27 { aus_fl27(&mut k, p); quelle = 1; }
        let cl = &self.clubs[club];
        let name = cl.trainer.as_ref().map_or(cl.manager.as_str(), |t| t.name.as_str());
        if let Some(f) = (!name.is_empty()).then(|| fifa_von(name)).flatten() {
            let (r, ment, gp) = fifa_regler(f);
            let w = if quelle == 0 { 1.0 } else { g("fifa_gewicht") };
            for i in 0..9 { if let Some(x) = r[i] { k.regler[i] = (k.regler[i] as f32 * (1.0 - w) + x * w).round().clamp(1.0, 5.0) as u8; } }
            if let Some(m) = ment { k.mentalitaet = (k.mentalitaet as f32 * (1.0 - w) + m as f32 * w).round().clamp(1.0, 7.0) as u8; }
            if let Some(b) = gp { if w >= 0.5 { k.schalter[si("gegenpressing")] = b; } } // roh
            quelle = 2;
        }
        (k, quelle)
    }
    /// Profiles for every coach that has none (on loading and after each day, so a new coach gets his at once); the
    /// FL27 plans come from `pesdb` (the career's untouched copy). Returns how many were made.
    pub fn trainertaktik_vergeben(&mut self, pesdb: Option<&Path>) -> usize {
        let offen: Vec<usize> = (0..self.clubs.len()).filter(|&c| !self.clubs[c].fremd && self.trainer_taktik_von(c).is_none()).collect();
        if offen.is_empty() { return 0; }
        let plaene = pesdb.map(fl27_plaene).unwrap_or_default();
        for &c in &offen {
            let id = self.clubs[self.erste_von(c).unwrap_or(c)].id;
            let (k, q) = self.trainer_taktik_aus_daten(c, plaene.get(&id));
            self.trainer_taktik_setzen(c, k, q);
        }
        offen.len()
    }
}

impl crate::game::Career {
    /// trainertaktik_vergeben with this career's FL27 world.
    pub fn trainertaktik_vergeben(&mut self) { let p = self.pesdb_original(); self.world.trainertaktik_vergeben(p.as_deref()); }
}
