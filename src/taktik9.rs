//! The CalcioM tactic (Konzept taktiksystem.md Teil 1–2, Fabian 24.11.: "FM27 level, translated into the FL values and
//! written into Tactics"): a playing idea, nine sliders with football words (1–5), four switches. A pure translation
//! turns them into the game's values (attack style, build-up, attacking area, positioning, support, defensive style,
//! containment area, pressing, defensive line, compactness), each with its reason.
use serde::{Deserialize, Serialize};

pub const REGLER: [&str; 9] = ["tempo", "passweg", "seite", "risiko", "freiheit", "pressing", "haerte", "linie", "kompakt"]; // roh
pub const SCHALTER: [&str; 4] = ["gegenpressing", "absichern", "abseitsfalle", "zeitspiel"]; // roh
/// The game's advanced instructions (as the save lists them): attack 1–10, defence 11–16.
pub const ANWEISUNGEN_ANGRIFF: [(u8, &str); 10] = [(1, "seitenlinie"), (2, "falsche_neun"), (3, "falsche_av"), (4, "offensive_av"), (5, "fluegelrotation"), (6, "tikitaka"), (7, "flankenziele"), (8, "defensiv"), (9, "falscher_fluegel"), (10, "anker")]; // roh
pub const ANWEISUNGEN_ABWEHR: [(u8, &str); 6] = [(11, "strafraum"), (12, "tiefe_linie"), (13, "gegenpressing"), (14, "enge_deckung"), (15, "konterziel"), (16, "fluegelverteidiger")]; // roh
/// The key of an instruction id ("" for none).
pub fn anweisung_key(id: u8) -> &'static str { ANWEISUNGEN_ANGRIFF.iter().chain(ANWEISUNGEN_ABWEHR.iter()).find(|x| x.0 == id).map(|x| x.1).unwrap_or("") }
/// The tactic styles (Fabian 29.11.: about ten plus a clean slate); the last one is the clean slate to build oneself.
pub const IDEEN: [&str; 11] = ["gegenpressing", "ballbesitz", "konter", "mauern", "fluegel", "direkt", "kontrolliert", "tikitaka", "mittelfeldpressing", "vertikal", "frei"]; // roh
pub const FREI: usize = 10;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Taktik9 { pub idee: u8, pub regler: [u8; 9], pub schalter: [bool; 4], pub angepasst: bool, #[serde(default)] pub aktiv: bool,
    /// Mentality in seven steps, 1 very defensive .. 4 balanced .. 7 very attacking (the style sets the default).
    #[serde(default = "mitte")] pub mentalitaet: u8,
    /// After winning the ball (Fabian 29.11.): 0 as the sliders say, 1 counter at once, 2 hold shape and keep it.
    #[serde(default)] pub nach_gewinn: u8,
    /// After losing the ball: regroup, even with a high pressing slider (the counter-press is the first switch).
    #[serde(default)] pub ordnen: bool,
    /// Final third: 1 cut-backs from the byline .. 5 early crosses into the box (simulation only).
    #[serde(default = "mitte3")] pub flanken: u8 }
fn mitte3() -> u8 { 3 }
fn mitte() -> u8 { 4 }
// not yet taken over from the tactic: the page derives the sliders from it once (saves from before 24.11. too)
impl Default for Taktik9 { fn default() -> Self { Taktik9 { aktiv: false, ..Self::aus_idee(6) } } }
impl Taktik9 {
    /// The starting values of a playing idea (spielideen.toml).
    pub fn aus_idee(i: usize) -> Taktik9 {
        let k = IDEEN[i.min(IDEEN.len() - 1)];
        let r = crate::regeln::wert("spielideen", &format!("ideen.{k}.regler"));
        let s = crate::regeln::wert("spielideen", &format!("ideen.{k}.schalter"));
        let mut regler = [3u8; 9];
        for (j, x) in r.as_array().into_iter().flatten().enumerate().take(9) { regler[j] = x.as_u64().unwrap_or(3).clamp(1, 5) as u8; }
        let mut schalter = [false; 4];
        for (j, x) in s.as_array().into_iter().flatten().enumerate().take(4) { schalter[j] = x.as_bool().unwrap_or(false); }
        Taktik9 { idee: i as u8, regler, schalter, angepasst: false, aktiv: true, mentalitaet: stil_zahl(i, crate::id("mentalitaet")).clamp(1, 7), nach_gewinn: 0, ordnen: false, flanken: match stil_zahl(i, crate::id("flanken")) { 0 => 3, n => n.min(5) } }
    }
    /// The sliders that give an existing tactic of the game's switches (saves from before the CalcioM tactic), so the
    /// first look at the page changes nothing on the pitch.
    pub fn aus_tactic(t: &crate::game::Tactic) -> Taktik9 {
        let mut k = Self::aus_idee(6);
        let halb = |x: i32| ((x + 1) / 2).clamp(1, 5) as u8;
        k.regler = [if t.angriff == 1 { 2 } else { 4 }, if t.aufbau == 0 { 4 } else { 2 }, if t.breite == 0 { 4 } else { 2 }, 3, if t.stellung == 1 { 4 } else { 3 }, if t.abwehr == 0 { 4 } else { 2 }, if t.pressing == 0 { 4 } else { 2 }, halb(t.linie), halb(t.kompakt)];
        k.mentalitaet = [2, 4, 6][t.haltung.min(2) as usize];
        k.angepasst = true;
        k
    }
    pub fn r(&self, name: &str) -> u8 { REGLER.iter().position(|x| *x == name).map(|i| self.regler[i]).unwrap_or(3) }
    pub fn s(&self, name: &str) -> bool { SCHALTER.iter().position(|x| *x == name).map(|i| self.schalter[i]).unwrap_or(false) }
}

/// One game value with what it is set to and why (text keys with their placeholders already filled).
#[derive(Clone, Debug)]
pub struct Fl27Wert { pub name: &'static str, pub wert: String, pub grund: String, pub geschrieben: bool }

/// The translation (Konzept 2.2): sliders and switches → the game's tactic switches and sliders. `zielspieler`: a target
/// man is in the eleven (long balls make sense from passweg 3). Writes the switch values into `t` and returns the table.
pub fn uebersetzen(k: &Taktik9, t: &mut crate::game::Tactic, zielspieler: bool) -> Vec<Fl27Wert> {
    let tx = |key: &str| crate::inhalt::t(key).to_string();
    let (tempo, pass, seite, frei, press, haerte, linie, kompakt) = (k.r("tempo"), k.r("passweg"), k.r("seite"), k.r("freiheit"), k.r("pressing"), k.r("haerte"), k.r("linie"), k.r("kompakt")); // roh
    let mut v = vec![];
    // after winning the ball: counter at once or hold shape when chosen, else as the tempo and passing sliders say
    let besitz = match k.nach_gewinn { 1 => false, 2 => true, _ => (tempo <= 2 && pass <= 3) || (tempo == 3 && pass <= 2) };
    t.angriff = if besitz { 1 } else { 0 };
    v.push(Fl27Wert { name: "angriff", wert: tx(if besitz { "ui.t9.w.ballbesitz" } else { "ui.t9.w.konter" }), grund: tx(if besitz { "ui.t9.g.ruhig_kurz" } else { "ui.t9.g.schnell" }), geschrieben: true }); // roh
    let lang = pass >= 4 || (zielspieler && pass >= 3);
    t.aufbau = if lang { 0 } else { 1 };
    v.push(Fl27Wert { name: "aufbau", wert: tx(if lang { "ui.t9.w.lang" } else { "ui.t9.w.kurz" }), grund: tx(if lang && pass < 4 { "ui.t9.g.zielspieler" } else if lang { "ui.t9.g.passweg_lang" } else { "ui.t9.g.passweg_kurz" }), geschrieben: true }); // roh
    let aussen = seite >= 4;
    t.breite = if aussen { 0 } else { 1 };
    v.push(Fl27Wert { name: "bereich", wert: tx(if aussen { "ui.t9.w.fluegel" } else { "ui.t9.w.mitte" }), grund: tx(if aussen { "ui.t9.g.ueber_aussen" } else { "ui.t9.g.durch_mitte" }), geschrieben: true }); // roh
    let flexibel = frei >= 4;
    t.stellung = flexible_wert(flexibel);
    v.push(Fl27Wert { name: "stellung", wert: tx(if flexibel { "ui.t9.w.flexibel" } else { "ui.t9.w.halten" }), grund: tx(if flexibel { "ui.t9.g.freie_rollen" } else { "ui.t9.g.ordnung" }), geschrieben: true }); // roh
    let unterst = (2 * (6 - tempo as i32) - (pass as i32 - 3)).clamp(1, 10);
    v.push(Fl27Wert { name: "unterstuetzung", wert: format!("{unterst}/10"), grund: tx(if unterst >= 6 { "ui.t9.g.nah_dran" } else { "ui.t9.g.weit_weg" }), geschrieben: true }); // roh
    let vorne = k.s("gegenpressing") || press >= 4 && !k.ordnen; // roh
    t.abwehr = if vorne { 0 } else { 1 };
    v.push(Fl27Wert { name: "abwehr", wert: tx(if vorne { "ui.t9.w.vorne" } else { "ui.t9.w.tief" }), grund: tx(if k.s("gegenpressing") { "ui.t9.g.gegenpressing" } else if vorne { "ui.t9.g.hoch_pressen" } else { "ui.t9.g.erwarten" }), geschrieben: true }); // roh
    let mitte = kompakt >= 3;
    t.kontrolle = if mitte { 0 } else { 1 };
    v.push(Fl27Wert { name: "kontrolle", wert: tx(if mitte { "ui.t9.w.mitte" } else { "ui.t9.w.fluegel" }), grund: tx(if mitte { "ui.t9.g.eng" } else { "ui.t9.g.breit" }), geschrieben: true }); // roh
    let aggressiv = haerte >= 4 || press == 5;
    t.pressing = if aggressiv { 0 } else { 1 };
    v.push(Fl27Wert { name: "pressing", wert: tx(if aggressiv { "ui.t9.w.aggressiv" } else { "ui.t9.w.zurueck" }), grund: tx(if aggressiv { "ui.t9.g.hart_rein" } else { "ui.t9.g.stellen" }), geschrieben: true }); // roh
    t.linie = (2 * linie as i32 + if k.s("abseitsfalle") { 1 } else { 0 }).clamp(1, 10); // roh
    v.push(Fl27Wert { name: "linie", wert: format!("{}/10", t.linie), grund: tx(if k.s("abseitsfalle") { "ui.t9.g.abseitsfalle" } else if linie >= 4 { "ui.t9.g.linie_hoch" } else { "ui.t9.g.linie_tief" }), geschrieben: true }); // roh
    t.kompakt = (2 * kompakt as i32).clamp(1, 10);
    v.push(Fl27Wert { name: "kompakt", wert: format!("{}/10", t.kompakt), grund: tx(if kompakt >= 4 { "ui.t9.g.eng" } else { "ui.t9.g.breit" }), geschrieben: true }); // roh
    // the three-step stance of the rest of CalcioM follows the mentality; FL27 has no field for it (set live in the game)
    t.haltung = match k.mentalitaet { 0..=2 => 0, 3..=5 => 1, _ => 2 };
    v.push(Fl27Wert { name: "flanken", wert: tx(&format!("ui.t9.flanken.{}", k.flanken.clamp(1, 5))), grund: tx("ui.t9.g.flanken"), geschrieben: false }); // roh
    v.push(Fl27Wert { name: "mentalitaet", wert: tx(&format!("ui.t9.ment.{}", k.mentalitaet.clamp(1, 7))), grund: tx("ui.t9.g.mentalitaet"), geschrieben: false }); // roh
    v
}
fn flexible_wert(f: bool) -> u8 { if f { 1 } else { 0 } }
/// The support value (1–10) the translation gives, for writing into Tactics.bin.
pub fn unterstuetzung(k: &Taktik9) -> u8 { (2 * (6 - k.r("tempo") as i32) - (k.r("passweg") as i32 - 3)).clamp(1, 10) as u8 } // roh

/// A number of a style in spielideen.toml (intensitaet, komplex 1–3, mentalitaet 1–7); 0 when the style has none.
pub fn stil_zahl(i: usize, feld: &str) -> u8 { crate::regeln::wert_oder("spielideen", &format!("ideen.{}.{feld}", IDEEN[i.min(FREI)])).and_then(|v| v.as_u64()).unwrap_or(0) as u8 }
// ---------------------------------------------------------------- the coaches' base playing principles (mysteini 07.12.)

/// A bank coach's style: his profile (idea and pressing), else his tags; None when the bank knows neither.
pub fn stil_aus_profil(t: &crate::trainerbank::Trainer) -> Option<usize> {
    let s = match (t.idee.as_str(), t.pressing.as_str()) {
        ("ballbesitz", "hoch") => 7, ("ballbesitz", _) => 1, // roh
        ("konter", "tief") => 3, ("konter", _) => 2, // roh
        ("pragmatisch", "hoch") => 8, ("pragmatisch", "tief") => 5, ("pragmatisch", _) => 6, // roh
        (_, "hoch") => 0, (_, "tief") => 3, // roh
        _ => {
            let hat = |x: &str| t.tags.iter().any(|g| g == x);
            if hat("Gegenpressing") { 0 } else if hat("Positionsspiel") { 7 } else if hat("Ballbesitz") { 1 } // roh
            else if hat("Konter") || hat("Umschalten") { 2 } else if hat("Defensivorientiert") { 3 } else if hat("Direkt") { 5 } // roh
            else if hat("Vertikal") || hat("Offensiv") { 9 } else if hat("Pressing") || hat("Intensiv") || hat("Kompakt") { 8 } // roh
            else if hat("Pragmatisch") { 6 } else { return None } // roh
        }
    };
    Some(s)
}
/// A league's middle for the principle: squad strength and the key figures technique, wide pace and aerial strength up
/// front (medians of its clubs; NaN where unknown).
pub fn liga_mitte(w: &crate::world::World, l: usize) -> [f32; 4] {
    let mut spalten: [Vec<f32>; 4] = Default::default();
    for &c in &w.leagues[l].teams {
        let m = crate::taktik::merkmale(w, c);
        let f = |n: &str| m.iter().find(|x| x.0 == n).and_then(|x| x.1); // roh
        spalten[0].push(crate::mensch::kaderstaerke(w, c));
        for (i, n) in ["technik_zentrum", "tempo_aussen", "luft_angriff"].iter().enumerate() { if let Some(v) = f(n) { spalten[i + 1].push(v); } } // roh
    }
    spalten.map(|mut v| { v.sort_by(|a, b| a.total_cmp(b)); if v.is_empty() { f32::NAN } else { v[v.len() / 2] } })
}
/// The principle of a coach the bank does not know, as other football games give every coach a profile: what his
/// squad is good at against the league's middle (`mitte` from liga_mitte), the club's attacking or defensive bent, and
/// a little of his own taste (fixed per coach and club), so a league has every kind of side.
pub fn prinzip_aus_kader(w: &crate::world::World, c: usize, mitte: &[f32; 4]) -> usize {
    let cl = &w.clubs[c];
    let m = crate::taktik::merkmale(w, c);
    let f = |n: &str, i: usize| m.iter().find(|x| x.0 == n).and_then(|x| x.1).map(|v| v - mitte[i]).filter(|v| v.is_finite()).unwrap_or(0.0); // roh
    let (s, t, p, l) = ((crate::mensch::kaderstaerke(w, c) - mitte[0]).clamp(-8.0, 8.0), f("technik_zentrum", 1), f("tempo_aussen", 2), f("luft_angriff", 3)); // roh
    let b = cl.style as f32;
    // per style in IDEEN order: how well the squad and the club's bent suit it
    let passung = [
        0.5 * s + 0.3 * p + 0.6 * b,          // gegenpressing
        0.6 * t + 0.3 * s + 0.4 * b,          // ballbesitz
        0.6 * p - 0.4 * s - 0.6 * b,          // konter
        -0.6 * s - 1.5 - 0.8 * b,             // mauern
        0.6 * p + 0.3 * l - 0.2 * t,          // fluegel
        0.6 * l - 0.4 * t,                    // direkt
        0.8,                                  // kontrolliert
        0.8 * t + 0.4 * s - 1.5 + 0.3 * b,    // tikitaka
        0.4 - 0.2 * b.abs(),                  // mittelfeldpressing
        0.4 * p + 0.2 * t + 0.5 * b,          // vertikal
    ];
    let geschmack = |i: usize| {
        let mut h: u64 = 1469598103934665603;
        for x in format!("{}|{}|{i}", cl.manager, cl.id).bytes() { h = (h ^ x as u64).wrapping_mul(1099511628211); }
        (h % 1000) as f32 / 1000.0 * 3.0 - 1.5
    };
    (0..passung.len()).max_by(|&a, &b| (passung[a] + geschmack(a)).total_cmp(&(passung[b] + geschmack(b)))).unwrap_or(6)
}
impl crate::world::World {
    /// Every club's coach gets his base principle once (mysteini 07.12.): bank coaches from their profile, the others
    /// from their squad; a new coach (another manager name) gets his own. Cheap when nothing changed.
    pub fn prinzipien_vergeben(&mut self) {
        let offen: Vec<usize> = (0..self.clubs.len()).filter(|&c| !matches!(&self.clubs[c].prinzip, Some((m, _)) if *m == self.clubs[c].manager)).collect();
        if offen.is_empty() { return; }
        let mut mitte: std::collections::HashMap<usize, [f32; 4]> = Default::default();
        let mut neu = vec![];
        for c in offen {
            let s = match self.clubs[c].trainer.as_ref().and_then(stil_aus_profil) {
                Some(s) => s,
                None => { let l = self.clubs[c].league; let m = *mitte.entry(l).or_insert_with(|| liga_mitte(self, l)); prinzip_aus_kader(self, c, &m) }
            };
            neu.push((c, s));
        }
        for (c, s) in neu { self.clubs[c].prinzip = Some((self.clubs[c].manager.clone(), s as u8)); }
    }
}
impl crate::world::World {
    /// An AI coach's plan for a match of the background simulation (mysteini 07.12.): his base principle, left only when
    /// it makes sense, the same rules as gegner_taktik without the look at our weak spots: clearly weaker deeper, more
    /// compact, on the counter with longer balls; clearly stronger one step more attacking. `d`: how much stronger the
    /// opponent is (World::lage_abstand).
    pub fn ki_plan(&self, c: usize, d: f32) -> Taktik9 {
        let g = |n: &str| crate::regeln::f("spielideen", &format!("gegnerplan.{n}")); // roh
        let cl = &self.clubs[c];
        let s = cl.prinzip.as_ref().filter(|x| x.0 == cl.manager).map(|x| x.1 as usize)
            .or_else(|| cl.trainer.as_ref().and_then(stil_aus_profil))
            .unwrap_or(match cl.style { 1 => 9, -1 => 2, _ => 6 });
        let _ = s;
        // the coach's own tactic (trainertaktik.rs; the plain idea while he has none), adapted to the gap
        let mut k = self.trainer_taktik(c);
        let basis = k.regler;
        let i = |n: &str| REGLER.iter().position(|x| *x == n).unwrap();
        let mut delta = [0i32; 9];
        let mut m = k.mentalitaet as i32;
        if d > g("schwaecher_ab") {
            let deutlich = d > g("deutlich_ab");
            m -= if deutlich { 2 } else { 1 };
            delta[i("linie")] -= 1; delta[i("kompakt")] += 1; delta[i("passweg")] += 1; // roh
            k.nach_gewinn = 1;
            if deutlich { delta[i("pressing")] -= 1; delta[i("linie")] -= 1; } // roh
        } else if d < -g("staerker_ab") { m += 1; }
        let h = g(crate::id("hoechstens")) as i32;
        for j in 0..9 { k.regler[j] = (basis[j] as i32 + delta[j].clamp(-h, h)).clamp(1, 5) as u8; }
        k.mentalitaet = m.clamp(1, 7) as u8;
        k
    }
}
/// The three formations a style suggests with the ball ("ip") or without it ("oop"), as FORMATIONS indices.
pub fn stil_formationen(i: usize, feld: &str) -> Vec<usize> {
    crate::regeln::wert_oder("spielideen", &format!("ideen.{}.{feld}", IDEEN[i.min(FREI)])).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_u64().map(|f| f as usize)).filter(|&f| f < crate::world::FORMATIONS.len()).collect()).unwrap_or_default()
}
/// How fast the team takes in the plan (second step of the concept): simple styles settle quickly, complex ones slowly.
pub fn vertrautheit_faktor(k: &Taktik9) -> f32 {
    let n = stil_zahl(k.idee as usize, crate::id("komplex"));
    if n == 0 { 1.0 } else { crate::regeln::wert("spielideen", "vertrautheit.je_komplexitaet").as_array().and_then(|a| a.get(n as usize - 1)).and_then(|x| x.as_f64()).unwrap_or(1.0) as f32 }
}
/// Rest defence (Fabian 29.11.): how many outfield players stay behind the ball when we attack, from the formation
/// with the ball (spots in the own half's back part); a full-back with an attacking playing style (Offensive
/// Full-back, Full-back Finisher) goes forward and does not count.
pub fn absicherung(spots: &[(f32, f32)], slots: &[&str], stile: &[u8]) -> usize {
    (1..spots.len().min(slots.len())).filter(|&i| spots[i].1 < 0.45 && !(matches!(slots[i], "LB" | "RB") && stile.get(i).map_or(false, |s| [11, 21].contains(s)))).count() // roh
}
/// The game's playing styles allowed on a slot (spielstile.toml, Player.bin style ids).
pub fn spielstile(slot: &str) -> Vec<u8> { crate::regeln::wert("spielstile", slot).as_array().map(|a| a.iter().filter_map(|x| x.as_u64().map(|v| v as u8)).collect()).unwrap_or_default() }
/// The roles of a slot without the ball (spielideen.toml [ohne_ball], by line: keeper, defence, midfield, attack).
pub fn rollen_ohne_ball(slot: &str) -> Vec<&'static str> {
    let teil = crate::world::part_of(slot) as u64;
    crate::regeln::wert("spielideen", "ohne_ball").as_object().map(|m| m.iter().filter(|(_, r)| r["teil"].as_u64() == Some(teil)).map(|(k, _)| k.as_str()).collect()).unwrap_or_default()
}
/// The ability weights of a role: a game playing style "stil:<n>" (spielideen.toml [spielstil]), a role of rollen.json,
/// or one without the ball (spielideen.toml [ohne_ball]).
fn rollen_gewichte(id: &str) -> Option<&'static serde_json::Map<String, serde_json::Value>> {
    if let Some(n) = id.strip_prefix("stil:") { return crate::regeln::wert_oder("spielideen", &format!("spielstil.{n}.gewichte")).and_then(|v| v.as_object()); } // roh
    crate::mensch::arr("rollen", "rollen").iter().find(|r| r["id"].as_str() == Some(id)).and_then(|r| r["gewichte"].as_object())
        .or_else(|| crate::regeln::wert_oder("spielideen", &format!("ohne_ball.{id}.gewichte")).and_then(|v| v.as_object()))
}
/// Stars (0.5–5 in halves) of a player in a role on a slot: the weighted mean of the role's abilities (50 → none,
/// 90 → five), a star less on a position he only knows, two on a strange one.
pub fn rollen_sterne(p: &crate::world::Player, slot: &str, rolle: &str) -> f32 {
    let Some(g) = rollen_gewichte(rolle) else { return 0.0 };
    if (p.pos == "GK") != (slot == "GK") { return 0.5; } // roh
    // without the 25 abilities (a world without Player.bin values) the rating stands in for the role's mean
    let (mut s, mut n) = (0.0, 0.0);
    if p.attrs.len() == 25 { for (name, w) in g { if let Some(i) = crate::entwicklung::NAMEN.iter().position(|x| x == name) { let w = w.as_f64().unwrap_or(0.0) as f32; s += p.attrs[i] * w; n += w; } } }
    if n == 0.0 { (s, n) = (p.ovr, 1.0); }
    let lage = if p.pos == slot { 0.0 } else if p.pp.len() == 13 && p.pp[crate::pesdb::pos_index(slot) as usize] == 2 { 0.0 } else if p.pp.len() == 13 && p.pp[crate::pesdb::pos_index(slot) as usize] == 1 || crate::world::part_of(&p.pos) == crate::world::part_of(slot) { 1.0 } else { 2.0 };
    ((((s / n - 50.0) / 8.0) - lage) * 2.0).round().clamp(1.0, 10.0) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ideen_und_uebersetzung() {
        let mut t = crate::game::Tactic::default();
        // possession: short, patient → possession, short build-up, support close
        let b = Taktik9::aus_idee(1);
        let v = uebersetzen(&b, &mut t, false);
        assert_eq!((t.angriff, t.aufbau), (1, 1));
        assert!(unterstuetzung(&b) >= 8, "{}", unterstuetzung(&b));
        assert_eq!(v.len(), 12);
        assert!(v.iter().all(|x| !x.grund.is_empty() && !x.wert.is_empty()));
        // park the bus: deep, compact, counter
        let m = Taktik9::aus_idee(3);
        uebersetzen(&m, &mut t, false);
        assert_eq!((t.angriff, t.abwehr), (0, 1));
        assert!(t.linie <= 3 && t.kompakt >= 9);
        // gegenpressing switch: defending high even with a medium slider
        let mut g = Taktik9::aus_idee(6);
        g.schalter[0] = true;
        uebersetzen(&g, &mut t, false);
        assert_eq!(t.abwehr, 0);
        // a target man makes a medium passing slider long
        uebersetzen(&Taktik9::aus_idee(6), &mut t, true);
        assert_eq!(t.aufbau, 0);
    }
    #[test]
    fn stile_mentalitaet_und_sterne() {
        // every style but the clean slate has its tags, a default mentality and three formations each way
        for i in 0..FREI {
            assert!((1..=3).contains(&stil_zahl(i, "intensitaet")) && (1..=3).contains(&stil_zahl(i, "komplex")), "{}", IDEEN[i]);
            assert_eq!((stil_formationen(i, "ip").len(), stil_formationen(i, "oop").len()), (3, 3), "{}", IDEEN[i]);
        }
        let f = Taktik9::aus_idee(FREI);
        assert!(f.regler.iter().all(|&r| r == 3) && f.mentalitaet == 4);
        // seven steps → the three-step stance; the mentality row is marked as not written
        let mut t = crate::game::Tactic::default();
        let mut k = Taktik9::aus_idee(3);
        assert_eq!(k.mentalitaet, 1);
        let v = uebersetzen(&k, &mut t, false);
        assert_eq!(t.haltung, 0);
        assert!(!v.last().unwrap().geschrieben);
        k.mentalitaet = 7;
        uebersetzen(&k, &mut t, false);
        assert_eq!(t.haltung, 2);
        // simple plans settle faster than complex ones
        assert!(vertrautheit_faktor(&Taktik9::aus_idee(2)) > vertrautheit_faktor(&Taktik9::aus_idee(1)));
        // roles without the ball for every line, and stars between 0.5 and 5 that drop off the position
        for s in ["GK", "CB", "CMF", "CF"] { assert!(rollen_ohne_ball(s).len() >= 2, "{s}"); } // roh
        let w = crate::world::testwelt(1);
        let mut p = w.players[0].clone();
        p.pos = "CB".into(); p.pp.clear(); // roh
        p.attrs = vec![60.0; 25];
        for i in [14, 17, 18, 19] { p.attrs[i] = 85.0; } // a stopper: body, defence, tackling, aggression
        let p = &p;
        let auf = rollen_sterne(p, "CB", "stopper"); // roh
        assert!((0.5..=5.0).contains(&auf), "{auf}");
        assert!(rollen_sterne(p, "CF", "advanced_forward") <= auf); // roh
        assert!(rollen_sterne(p, "CB", "kette_halten") > 0.0); // roh
        assert_eq!(rollen_sterne(p, "GK", "goalkeeper"), 0.5); // roh
        // the game's playing styles as roles with the ball: the Destroyer suits this stopper better than a Build Up
        assert!(rollen_sterne(p, "CB", "stil:9") > rollen_sterne(p, "CB", "stil:15")); // roh
        assert!(spielstile("CB").contains(&9)); // roh
    }
    #[test]
    fn gegner_passt_sich_an() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        // the clearly weakest club of the world against us: deeper and more careful than his coach's own plan
        let schwach = (0..c.world.clubs.len()).filter(|&k| k != c.own).min_by(|a, b| crate::mensch::kaderstaerke(&c.world, *a).partial_cmp(&crate::mensch::kaderstaerke(&c.world, *b)).unwrap()).unwrap();
        let basis = Taktik9::aus_idee(c.trainer_stil(schwach));
        let (k, t) = c.gegner_taktik(schwach).unwrap();
        if crate::mensch::kaderstaerke(&c.world, c.own) - crate::mensch::kaderstaerke(&c.world, schwach) > 6.0 {
            assert!(k.mentalitaet < basis.mentalitaet && k.r("linie") <= basis.r("linie")); // roh
        }
        assert!((1..=10).contains(&t.linie));
        // switched off: no plan at all, the world's own tactic stays
        c.aus.push("gegnertaktik".into()); // roh
        assert!(c.gegner_taktik(schwach).is_none());
        // regroup holds even with a high pressing slider; the counter-press switch wins over the slider
        let mut t = crate::game::Tactic::default();
        let mut k = Taktik9::aus_idee(8);
        uebersetzen(&k, &mut t, false); assert_eq!(t.abwehr, 0);
        k.ordnen = true;
        uebersetzen(&k, &mut t, false); assert_eq!(t.abwehr, 1);
        // no abilities, no verdict on the squad; with them there is one
        for p in c.world.players.iter_mut() { p.attrs.clear(); }
        assert!(c.stil_luecken(0).is_none());
        for p in c.world.players.iter_mut() { p.attrs = vec![50.0; 25]; }
        assert!(!c.stil_luecken(0).unwrap().is_empty());
        for p in c.world.players.iter_mut() { p.attrs = vec![90.0; 25]; }
        assert!(c.stil_luecken(0).unwrap().is_empty());
    }
    #[test]
    fn umschalten_flanken_absicherung() {
        let mut t = crate::game::Tactic::default();
        // hold shape after winning the ball makes even a fast direct style a possession side, counter the other way
        let mut k = Taktik9::aus_idee(5);
        k.nach_gewinn = 2; uebersetzen(&k, &mut t, false); assert_eq!(t.angriff, 1);
        let mut k = Taktik9::aus_idee(1);
        k.nach_gewinn = 1; uebersetzen(&k, &mut t, false); assert_eq!(t.angriff, 0);
        // 4-3-3: two centre-backs, two full-backs and the holding midfielder stay; attacking full-backs do not
        let (sp, sl) = (crate::world::formation_spots(0), crate::world::formation_slots(0));
        assert_eq!(absicherung(&sp, &sl, &[]), 5);
        let mut st = vec![0u8; 11]; st[1] = 11; st[4] = 21;
        assert_eq!(absicherung(&sp, &sl, &st), 3);
    }
}

/// Is a target man in the eleven (a striker strong in the air)?
pub fn zielspieler(w: &crate::world::World, elf: &[usize]) -> bool {
    elf.iter().any(|&p| { let pl = &w.players[p]; pl.pos == "CF" && pl.attrs.get(7).copied().unwrap_or(0.0) >= 80.0 }) // roh
}
/// What a style needs from the squad (spielideen.toml `braucht`).
pub fn braucht(i: usize) -> Option<&'static serde_json::Map<String, serde_json::Value>> { crate::regeln::wert_oder("spielideen", &format!("ideen.{}.braucht", IDEEN[i.min(FREI)])).and_then(|v| v.as_object()) }

impl crate::game::Career {
    /// Is a target man up front (a striker strong in the air)? Then a medium passing slider plays long.
    pub fn zielspieler_in_elf(&self) -> bool { zielspieler(&self.world, &self.xi) }
    /// What the squad lacks for a style (spielideen.toml [ideen.<k>.braucht] against the squad's key figures and the
    /// stamina of the eleven), as text keys; empty: the style suits the squad (thumbs up).
    /// None when the abilities it would be judged by are unknown (a world without Player.bin values).
    pub fn stil_luecken(&self, i: usize) -> Option<Vec<String>> { self.world.stil_luecken_bei(self.own, &self.xi, i) }
}
impl crate::world::World {
    /// The same for any club and the eleven it would play.
    pub fn stil_luecken_bei(&self, club: usize, elf: &[usize], i: usize) -> Option<Vec<String>> {
        if elf.iter().any(|&p| self.players[p].attrs.len() != 25) { return None; }
        let Some(b) = braucht(i) else { return Some(vec![]) };
        let m = crate::taktik::merkmale(self, club);
        // measured against the eleven's own level, so the thumb means something in every league
        let niveau = elf.iter().map(|&p| self.players[p].ovr).sum::<f32>() / elf.len().max(1) as f32;
        let ausdauer: Vec<f32> = elf.iter().filter_map(|&p| self.players[p].attrs.get(16).copied()).collect(); // stamina
        b.iter().filter(|(k, s)| {
            let ist = if k.as_str() == "ausdauer" { (!ausdauer.is_empty()).then(|| ausdauer.iter().sum::<f32>() / ausdauer.len() as f32) } else { m.iter().find(|x| x.0 == k.as_str()).and_then(|x| x.1) }; // roh
            ist.map_or(false, |v| v < (niveau + s.as_f64().unwrap_or(0.0) as f32).min(crate::regeln::f("spielideen", "passung.stark_ab")))
        }).map(|(k, _)| format!("ui.stil.braucht.{k}")).collect::<Vec<_>>().into() // roh
    }
    /// The base playing principle of a club's coach (Fabian 29.11., mysteini 07.12.): from his bank profile (idea and
    /// pressing, else his tags), else the one chosen for him from his squad (prinzipien_vergeben), else from the squad now.
    pub fn trainer_stil(&self, club: usize) -> usize {
        // an idea set by hand on the admin page (trainertaktik.rs, mysteini 26.12.)
        if let Some((k, 3)) = self.trainer_taktik_von(club) { return (k.idee as usize).min(IDEEN.len() - 1); }
        let cl = &self.clubs[club];
        if let Some(s) = cl.trainer.as_ref().and_then(stil_aus_profil) { return s; }
        match &cl.prinzip { Some((m, s)) if *m == cl.manager => *s as usize, _ => prinzip_aus_kader(self, club, &liga_mitte(self, cl.league)) }
    }
}
impl crate::game::Career {
    /// The role of slot k with the ball ("stil:<n>", the player's playing style, the slot's first when his is not
    /// allowed there) or without it (the stored one while it fits the slot, else the one he plays best).
    pub fn rolle_platz(&self, k: usize, ohne: bool) -> Option<String> {
        let xi = self.current_xi();
        let (slot, p, _) = xi.get(k)?;
        let pl = &self.world.players[*p];
        // with the ball the role is the player's playing style in the game (one per player, into Player.bin)
        if !ohne { let st = spielstile(slot); return Some(format!("stil:{}", if st.contains(&pl.style) || st.is_empty() { pl.style } else { st[0] })); } // roh
        let moeglich = rollen_ohne_ball(slot);
        if let Some(r) = self.std.rollen_ohne.iter().find(|x| x.0 == k).map(|x| x.1.clone()).filter(|r| moeglich.contains(&r.as_str())) { return Some(r); }
        moeglich.into_iter().max_by(|a, b| rollen_sterne(pl, slot, a).partial_cmp(&rollen_sterne(pl, slot, b)).unwrap()).map(str::to_string)
    }
    /// The style a club's coach plays (World::trainer_stil).
    pub fn trainer_stil(&self, club: usize) -> usize { self.world.trainer_stil(club) }
    /// The opponent's plan for a match against us: his coach's style, and (feature "gegnertaktik") adapted to the gap
    /// in strength and to how we play: a clearly weaker side sits deeper and more careful, a stronger one pushes on;
    /// against our high press they go long, against our possession they press or stay compact, against our wing play
    /// they defend wide; his coach's type, the situation and what he knows of us on top (gegnerplan.rs). Used by the
    /// simulation and written into FL27 at kick-off.
    /// None with the feature off: the opponent keeps the world's own tactic, nothing of his is written or simulated.
    pub fn gegner_taktik(&self, club: usize) -> Option<(Taktik9, crate::game::Tactic)> { self.gegner_plan(club).map(|p| (p.k, p.t)) }
    /// The rest defence of our plan with the ball (taktik9::absicherung on the in-possession formation).
    pub fn absicherung_mit_ball(&self) -> usize {
        let stile: Vec<u8> = self.current_xi().iter().map(|x| self.world.players[x.1].style).collect();
        absicherung(&self.satz_spots(1), &self.satz_slots(1), &stile)
    }
    /// Choose a style: its sliders, switches and mentality, translated at once into the game's values.
    pub fn stil_waehlen(&mut self, i: usize) { self.t9 = Taktik9::aus_idee(i); self.taktik9_anwenden(); }
    /// Translate the CalcioM tactic into the game's values (Tactic), keeping the stance in step.
    pub fn taktik9_anwenden(&mut self) {
        let z = self.zielspieler_in_elf();
        let k = self.t9.clone();
        uebersetzen(&k, &mut self.tactic, z);
    }
}
