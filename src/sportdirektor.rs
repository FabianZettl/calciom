//! Sporting directors (29.12.2026): every club has one person in office, kept in the save. A data pack names real people
//! with an invented game profile, the boards list names more, everyone else is invented. The person colours how an AI club
//! buys and sells (vereinsprofil.rs), the club's own profile keeps three quarters of the weight; the budget and all checks
//! of kaderschutz.rs stay as they are. Our own one only advises. Feature "sportdirektoren", numbers in sportdirektor.toml.
use crate::game::Career;
use crate::mensch::zufall;
use crate::vereinsfuehrung::norm;
use crate::vereinsprofil::guenstig;
use crate::world::{Player, World};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

fn f(x: &str) -> f32 { crate::regeln::f("sportdirektor", x) } // roh

/// The twelve values of a profile in the order they are kept, 0…100.
const WERTE: [&str; 12] = ["talent_eye", "data_focus", "youth_focus", "experience_focus", "market_knowledge", "network", "negotiation", "risk_appetite", "squad_planning", "assertiveness", "loyalty", "ambition"]; // roh
const JUGEND: usize = 2;
const ERFAHRUNG: usize = 3;
const VERHANDLUNG: usize = 6;
const RISIKO: usize = 7;
const TREUE: usize = 10;

/// Where the person comes from: the pack with a game profile, the boards list (a name only), or invented.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Herkunft { Paket, Liste, Erfunden }

/// How the person works: invented game values, also under a real name.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Direktorprofil {
    pub alter: [u8; 2],
    /// Three-letter country codes.
    pub maerkte: Vec<String>,
    pub will: Vec<String>,
    pub will_nicht: Vec<String>,
    pub verkauf: String,
    /// Career goal, kept for the later market of directors.
    pub ziel: String,
    pub werte: [u8; 12],
}

/// The sporting director of a club, or one without a club.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Direktor {
    /// The person's number in the pack.
    #[serde(default)] pub id: Option<String>,
    pub name: String,
    pub herkunft: Herkunft,
    pub profil: Direktorprofil,
    /// Year the person took office, where it is known.
    #[serde(default)] pub seit: Option<i32>,
    /// A second person at the same club (number in the pack, else empty; name): shown, without effect.
    #[serde(default)] pub hilft: Option<(String, String)>,
}

// ---------------------------------------------------------------- the pack
/// One person of the pack; `amt`: the club that employs him.
struct Akte { person: Direktor, auch: Vec<String>, amt: Option<Amt>, frei: bool }
/// The club as the pack writes it, its other spellings, its country (German name, "" unknown) and the office's rank.
struct Amt { verein: Vec<String>, land: String, rang: usize }

fn land_name(code: &str) -> Option<&'static str> { crate::regeln::wert("nationaltrainer", crate::id("codes"))[code].as_str() }
fn texte(v: &Value) -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(String::from).collect() }

/// The people of the pack from its two files; an entry without number, name or profile is left out.
fn akten(personen: &str, stellen: &str) -> Vec<Akte> {
    let lesen = |s: &str| serde_json::from_str::<Value>(s).unwrap_or_default();
    let (p, s) = (lesen(personen), lesen(stellen));
    let je: HashMap<&str, &Value> = s["employers"].as_array().into_iter().flatten().filter_map(|x| Some((x["director_id"].as_str()?, x))).collect();
    let raenge = texte(crate::regeln::wert("sportdirektor", "amt.rang")); // roh
    p["directors"].as_array().into_iter().flatten().filter_map(|d| {
        let (id, name, sp) = (d["director_id"].as_str()?, d["name"].as_str()?, &d["simulation_profile"]);
        let jahr = |i: usize| sp["preferred_age"][i].as_u64().map(|x| x.clamp(15, 45) as u8);
        let (a, b) = (jahr(0)?, jahr(1)?);
        // 1…20 in the file, 0…100 here; a missing one counts as average
        let werte = WERTE.map(|k| sp["values_1_to_20"][k].as_f64().map_or(50, |v| ((v.clamp(1.0, 20.0) - 1.0) / 19.0 * 100.0).round() as u8));
        let text = |k: &str| sp[k].as_str().unwrap_or_default().to_string();
        let profil = Direktorprofil { alter: [a.min(b), a.max(b)], maerkte: texte(&sp["preferred_markets"]), will: texte(&sp["wanted_types"]), will_nicht: texte(&sp["unwanted_types"]), verkauf: text("sales_strategy"), ziel: text("career_goal"), werte };
        let st = je.get(id).copied().unwrap_or(&Value::Null);
        let amt = (st["status"] == "employed").then(|| st["current_club"].as_str()).flatten().map(|v| Amt {
            verein: std::iter::once(v.to_string()).chain(texte(&st["club_also"])).collect(),
            land: st["club_country"].as_str().and_then(land_name).unwrap_or_default().into(),
            // "rank" of the person where the office does not tell who leads (0 first), else the office's own
            rang: st["rank"].as_u64().map(|x| x as usize).unwrap_or_else(|| raenge.iter().position(|r| Some(r.as_str()) == st["role"].as_str()).unwrap_or(raenge.len())),
        });
        let person = Direktor { id: Some(id.into()), name: name.into(), herkunft: Herkunft::Paket, profil, seit: st["since"].as_i64().map(|x| x as i32), hilft: None };
        Some(Akte { person, auch: texte(&d["also"]), frei: amt.is_some() || st["status"] == "free", amt })
    }).collect()
}

impl World {
    /// Gives every club without a sporting director one, and puts real people in the place of invented ones once their pack
    /// is there. Someone of the pack stays in office. Second teams have none of their own.
    pub fn sportdirektoren_setzen(&mut self) {
        let datei = |n: &str| crate::pakete::echt(n).unwrap_or_default();
        self.direktoren_aus(&datei("sporting_directors.json"), &datei("sporting_director_employers.json"), crate::vereinsfuehrung::sportdirektoren, crate::vereinsfuehrung::namen("sporting_director")); // roh
    }
    /// The two files of the pack and the boards list. "exclude" in the second file names wrong entries of that list (club and
    /// name): they count no more, and whoever holds office because of one leaves it.
    fn direktoren_aus(&mut self, personen: &str, stellen: &str, liste: impl Fn(&str) -> Vec<String>, alle: Vec<String>) {
        let s: Value = serde_json::from_str(stellen).unwrap_or_default();
        let falsch: HashSet<(String, String)> = s["exclude"].as_array().into_iter().flatten().filter_map(|x| Some((norm(x["club"].as_str()?), norm(x["name"].as_str()?)))).collect();
        let ist_falsch = |club: &str, name: &str| falsch.contains(&(norm(club), norm(name)));
        for c in self.clubs.iter_mut() {
            if c.sportdirektor.as_ref().is_some_and(|d| d.herkunft == Herkunft::Liste && ist_falsch(&c.name, &d.name)) { c.sportdirektor = None; }
        }
        self.direktoren_mit(&akten(personen, stellen), |club| liste(club).into_iter().filter(|n| !ist_falsch(club, n)).collect(), alle);
    }
    /// `liste`: the people the boards list names for a club; `alle`: every name it has for the office.
    fn direktoren_mit(&mut self, akten: &[Akte], liste: impl Fn(&str) -> Vec<String>, alle: Vec<String>) {
        let clubs: Vec<usize> = (0..self.clubs.len()).filter(|&c| self.erste_von(c).is_none()).collect();
        let im_amt = |w: &World, c: usize| w.clubs[c].sportdirektor.as_ref().map(|d| d.herkunft);
        // the pack: by the club's name within its country, only where exactly one club fits
        let mut namen: HashMap<String, Vec<usize>> = HashMap::new();
        for &c in &clubs { namen.entry(norm(&self.clubs[c].name)).or_default().push(c); }
        let vergeben = |w: &World| -> HashSet<String> { clubs.iter().filter_map(|&c| w.clubs[c].sportdirektor.as_ref()).flat_map(|d| d.id.iter().chain(d.hilft.iter().map(|h| &h.0)).cloned()).collect() };
        let da = vergeben(self);
        let mut je: HashMap<usize, Vec<&Akte>> = HashMap::new();
        for a in akten.iter().filter(|a| !a.person.id.as_ref().is_some_and(|i| da.contains(i))) {
            let Some(amt) = &a.amt else { continue };
            let mut c: Vec<usize> = amt.verein.iter().filter_map(|n| namen.get(&norm(n))).flatten().copied()
                .filter(|&c| amt.land.is_empty() || { let l = crate::transferki::land_roh(self, self.clubs[c].league); crate::nationen::schluessel(&l) == amt.land }).collect();
            c.sort();
            c.dedup();
            if let [c] = c[..] { je.entry(c).or_default().push(a); }
        }
        for (c, mut v) in je {
            if im_amt(self, c) == Some(Herkunft::Paket) { continue; }
            v.sort_by_key(|a| (a.amt.as_ref().map(|x| x.rang), a.person.seit.unwrap_or(i32::MAX))); // stable: then the file's order
            let hilft = v.get(1).and_then(|a| Some((a.person.id.clone()?, a.person.name.clone())));
            self.clubs[c].sportdirektor = Some(Direktor { hilft, ..v[0].person.clone() });
        }
        // the boards list: never someone the pack knows, wherever he is there
        let bekannt: HashSet<String> = akten.iter().flat_map(|a| std::iter::once(&a.person.name).chain(&a.auch)).map(|n| norm(n)).collect();
        for &c in &clubs {
            if self.clubs[c].sportdirektor.as_ref().is_some_and(|d| d.herkunft == Herkunft::Liste && bekannt.contains(&norm(&d.name))) { self.clubs[c].sportdirektor = None; }
            if !matches!(im_amt(self, c), None | Some(Herkunft::Erfunden)) { continue; }
            let mut namen = liste(&self.clubs[c].name).into_iter().filter(|n| !bekannt.contains(&norm(n)));
            let Some(name) = namen.next() else { continue };
            let hilft = namen.next().map(|n| (String::new(), n));
            self.clubs[c].sportdirektor = Some(Direktor { id: None, name, herkunft: Herkunft::Liste, profil: self.direktorprofil(c), seit: None, hilft });
        }
        // everyone else invented, never with the name of a player, a coach or a real director
        let offen: Vec<usize> = clubs.iter().copied().filter(|&c| self.clubs[c].sportdirektor.is_none()).collect();
        if !offen.is_empty() {
            let pools = self.namenspools();
            let mut belegt: HashSet<String> = self.players.iter().map(|p| p.name.clone()).chain(self.clubs.iter().map(|c| c.manager.clone())).chain(self.trainer_pool.iter().map(|t| t.name.clone())).collect();
            belegt.extend(self.clubs.iter().filter_map(|c| c.sportdirektor.as_ref()).map(|d| d.name.clone()));
            belegt.extend(akten.iter().flat_map(|a| std::iter::once(&a.person.name).chain(&a.auch)).cloned().chain(alle));
            let jahr = crate::date::START_YEAR as i32 + self.season as i32;
            for c in offen {
                let name = self.trainername_aus(&pools, c, "sportdirektor", &belegt); // roh
                belegt.insert(name.clone());
                self.clubs[c].sportdirektor = Some(Direktor { id: None, name, herkunft: Herkunft::Erfunden, profil: self.direktorprofil(c), seit: Some(jahr), hilft: None });
            }
        }
        // who has no club here waits for the later market
        if !akten.is_empty() {
            let da = vergeben(self);
            self.direktoren_frei = akten.iter().filter(|a| a.frei && !a.person.id.as_ref().is_some_and(|i| da.contains(i))).map(|a| a.person.clone()).collect();
        }
    }
    /// A profile that fits the club: from its main profile, spread by its number, so the same club always gets the same.
    fn direktorprofil(&self, c: usize) -> Direktorprofil {
        let cl = &self.clubs[c];
        let haupt = cl.profil.as_ref().map_or("", |p| &p.haupt);
        let p = crate::vereinsprofil::profil(haupt);
        let wuerfel = |k: &str| zufall(&["sportdirektor", &cl.id.to_string(), k]) * 2.0 - 1.0; // roh
        let mitte = (p.alter[0] + p.alter[1]) / 2.0;
        let werte = WERTE.map(|k| {
            let basis = match k {
                "youth_focus" => 100.0 - (mitte - 18.0) * 7.0,
                "experience_focus" => (mitte - 18.0) * 7.0,
                "risk_appetite" => p.risiko * 100.0,
                "loyalty" => 50.0 + (1.0 - p.verkauf) * 60.0,
                _ => 50.0,
            };
            (basis + wuerfel(k) * f("erfunden.streuung")).clamp(0.0, 100.0).round() as u8
        });
        let schub = wuerfel("alter") * f("erfunden.alter_streuung"); // roh
        let verkauf = crate::regeln::wert("sportdirektor", "erfunden.verkauf")[haupt].as_str().unwrap_or("case_by_case").into(); // roh
        Direktorprofil { alter: p.alter.map(|a| (a + schub).round() as u8), maerkte: vec![], will: vec![], will_nicht: vec![], verkauf, ziel: "any".into(), werte } // roh
    }
}

// ---------------------------------------------------------------- the effect on the AI market
/// One keyword of the profile as conditions on what CalcioM knows (sportdirektor.toml [wort]).
#[derive(Deserialize, Default, Debug)]
#[serde(default, deny_unknown_fields)]
struct Wort {
    luft_ab: Option<f32>, alter_ab: Option<u8>, alter_bis: Option<u8>, staerke_ab: Option<f32>, niveau_ab: Option<f32>, wert_ab: Option<f64>, wert_bis: Option<f64>,
    guenstig_ab: Option<f32>, lohn_ab: Option<f64>, vertrag: bool, heim: bool, positionen_ab: Option<usize>, verletzt_ab: Option<usize>, typen: Vec<String>, charakter: Vec<String>,
}
fn woerter() -> &'static HashMap<String, Wort> {
    static W: OnceLock<HashMap<String, Wort>> = OnceLock::new();
    W.get_or_init(|| crate::regeln::wert("sportdirektor", "wort").as_object().into_iter().flatten() // roh
        .filter_map(|(k, v)| match serde_json::from_value(v.clone()) { Ok(w) => Some((k.clone(), w)), Err(e) => { crate::fl27::log(&format!("sportdirektor {k}: {e}")); None } }).collect()) // roh
}
/// The numbers of [wirkung] asked for at every candidate.
struct Zahlen { anteil: f32, jahr: f32, alter_min: f32, fokus: f32, potenzial: f32, markt: f32, typ: f32, hoechstens: f32, treue: f32, preis: f32 }
fn zahlen() -> &'static Zahlen {
    static Z: OnceLock<Zahlen> = OnceLock::new();
    Z.get_or_init(|| Zahlen { anteil: f("wirkung.anteil"), jahr: f("wirkung.jahr"), alter_min: f("wirkung.alter_min"), fokus: f("wirkung.fokus_jahre"), potenzial: f("wirkung.potenzial"), markt: f("wirkung.bonus_markt"),
        typ: f("wirkung.bonus_typ"), hoechstens: f("wirkung.bonus_hoechstens"), treue: f("wirkung.treue"), preis: f("wirkung.preis") })
}
/// The club's value with the director's share in it.
pub fn mischen(verein: f32, direktor: f32) -> f32 { let a = zahlen().anteil; (1.0 - a) * verein + a * direktor }

/// What a director looks for, worked out once per club and look and then asked for every candidate.
pub struct Wirkung {
    alter: [f32; 2],
    potenzial: f32,
    pub risiko: f32,
    /// Preferred markets: country (German, as the leagues have it) and nationality number.
    maerkte: Vec<(&'static str, Option<u16>)>,
    will: Vec<&'static Wort>,
    will_nicht: Vec<&'static Wort>,
    heim: u16,
    niveau: f32,
    lohn: f64,
}
impl Wirkung {
    pub fn neu(w: &World, c: usize) -> Option<Wirkung> {
        let (cl, z) = (&w.clubs[c], zahlen());
        let p = &cl.sportdirektor.as_ref()?.profil;
        let v = |i: usize| p.werte[i] as f32 / 100.0;
        let schub = (v(ERFAHRUNG) - v(JUGEND)) * z.fokus;
        let suchen = |l: &[String]| l.iter().filter_map(|k| woerter().get(k)).collect::<Vec<_>>();
        Some(Wirkung {
            alter: p.alter.map(|a| a as f32 + schub), potenzial: v(JUGEND) * z.potenzial, risiko: v(RISIKO),
            maerkte: p.maerkte.iter().filter_map(|m| land_name(m)).map(|l| (l, crate::nationen::nummer(l))).collect(),
            will: suchen(&p.will), will_nicht: suchen(&p.will_nicht), heim: crate::transferki::liga_nat(w, cl.league), niveau: cl.level,
            lohn: cl.squad.iter().map(|&q| w.players[q].wage).sum::<f64>() / cl.squad.len().max(1) as f64,
        })
    }
    /// How much the player is what the director looks for, 0…1.
    pub fn passt(&self, pl: &Player) -> f32 {
        let (a, z) = (pl.age as f32, zahlen());
        let alter = (1.0 - z.jahr * (self.alter[0] - a).max(a - self.alter[1]).max(0.0)).max(z.alter_min);
        (alter + self.potenzial * ((pl.pot - pl.ovr) / 10.0).clamp(0.0, 1.0)) / (1.0 + self.potenzial)
    }
    pub fn hat_maerkte(&self) -> bool { !self.maerkte.is_empty() }
    /// Extra points for a preferred market and for wanted and unwanted kinds of player. Never a limit.
    pub fn bonus(&self, pl: &Player, season: u32, land: &str, typ: Option<&str>, charakter: Option<&str>) -> f32 {
        let z = zahlen();
        let markt = self.hat_maerkte() && { let l = crate::nationen::schluessel(land); self.maerkte.iter().any(|m| m.0 == l || pl.nat > 0 && m.1 == Some(pl.nat)) };
        let anteil = |v: &[&Wort]| v.iter().filter(|w| self.trifft(w, pl, season, typ, charakter)).count() as f32 / v.len().max(1) as f32;
        (z.markt * markt as u8 as f32 + z.typ * (anteil(&self.will) - anteil(&self.will_nicht))).clamp(-z.hoechstens, z.hoechstens)
    }
    fn trifft(&self, w: &Wort, pl: &Player, season: u32, typ: Option<&str>, charakter: Option<&str>) -> bool {
        let in_liste = |l: &[String], x: Option<&str>| l.is_empty() || x.is_some_and(|x| l.iter().any(|y| y == x));
        w.alter_ab.is_none_or(|x| pl.age >= x) && w.alter_bis.is_none_or(|x| pl.age <= x)
            && w.luft_ab.is_none_or(|x| pl.pot - pl.ovr >= x) && w.staerke_ab.is_none_or(|x| pl.ovr >= x) && w.niveau_ab.is_none_or(|x| pl.ovr - self.niveau >= x)
            && w.wert_ab.is_none_or(|x| pl.value >= x) && w.wert_bis.is_none_or(|x| pl.value <= x) && w.guenstig_ab.is_none_or(|x| guenstig(pl.value, pl.ovr) >= x)
            && w.lohn_ab.is_none_or(|x| self.lohn > 0.0 && pl.wage >= x * self.lohn)
            && (!w.vertrag || pl.contract_end <= season) && (!w.heim || pl.nat > 0 && pl.nat == self.heim)
            && w.positionen_ab.is_none_or(|x| pl.pp.iter().filter(|&&s| s > 0).count() >= x)
            && w.verletzt_ab.is_none_or(|x| pl.profil.verletzungen.iter().filter(|v| v.3 >= 14).count() >= x)
            && in_liste(&w.typen, typ) && in_liste(&w.charakter, charakter)
    }
}

impl Career {
    /// The sporting director of a club; None with the feature off, then everything is as it was without them.
    pub fn sportdirektor(&self, c: usize) -> Option<&Direktor> { if self.feature("sportdirektoren") { self.world.clubs.get(c)?.sportdirektor.as_ref() } else { None } } // roh
    /// How easily the director lets a regular go, 1 as everyone else: his way of selling and his loyalty.
    pub fn direktor_lust(&self, c: usize) -> Option<f32> {
        let p = &self.sportdirektor(c)?.profil;
        let weise = crate::regeln::wert("sportdirektor", "verkauf")[&p.verkauf].as_f64().unwrap_or(1.0) as f32; // roh
        Some(weise - (p.werte[TREUE] as f32 / 50.0 - 1.0) * zahlen().treue)
    }
    /// What the two directors' skill in talks makes of a price: 0.94 to 1.06. Our own one only advises, so he counts as
    /// average, and so does a club without one.
    pub fn verhandlungsfaktor(&self, von: usize, nach: usize) -> f64 {
        let v = |c: usize| if c == self.own { 50.0 } else { self.sportdirektor(c).map_or(50.0, |d| d.profil.werte[VERHANDLUNG] as f64) };
        1.0 + zahlen().preis as f64 * (v(von) - v(nach)) / 100.0
    }
    /// One to three short sentences about how the person works, for the club's page.
    pub fn direktor_saetze(&self, d: &Direktor) -> Vec<String> {
        let mut v = vec![crate::tf!("ui.sdir.alter", d.profil.alter[0], d.profil.alter[1])];
        let laender: Vec<String> = d.profil.maerkte.iter().filter_map(|m| land_name(m)).take(3).map(crate::nationen::anzeige).collect();
        if !laender.is_empty() { v.push(crate::tf!("ui.sdir.maerkte", laender.join(", "))); }
        // a way of selling a newer pack may bring stays unsaid
        if crate::regeln::wert("sportdirektor", "verkauf")[&d.profil.verkauf].is_number() { v.push(crate::inhalt::t(&format!("ui.sdir.verkauf.{}", d.profil.verkauf)).into()); } // roh
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::testwelt;
    use serde_json::json;

    /// A pack of invented people: (number, name, status, club, office, year, alias); every value 10 unless named.
    fn paket(leute: &[(&str, &str, &str, &str, &str, i32, &str)]) -> Vec<Akte> {
        let p: Vec<Value> = leute.iter().map(|l| json!({"director_id": l.0, "name": l.1, "also": [l.6], "simulation_profile": {"preferred_age": [19, 23], "preferred_markets": ["GER", "XXX"], "wanted_types": ["high_potential", "newword"],
            "unwanted_types": ["declining"], "sales_strategy": "sell_at_peak", "career_goal": "top", "values_1_to_20": {"talent_eye": 1, "youth_focus": 20, "negotiation": 25}}})).collect();
        let s: Vec<Value> = leute.iter().map(|l| json!({"director_id": l.0, "status": l.2, "current_club": l.3, "role": l.4, "since": l.5})).collect();
        akten(&json!({"directors": p}).to_string(), &json!({"employers": s}).to_string())
    }
    /// First teams whose name no other club shares.
    fn vereine(w: &World) -> Vec<usize> {
        (0..w.clubs.len()).filter(|&c| w.erste_von(c).is_none() && !norm(&w.clubs[c].name).is_empty() && w.clubs.iter().filter(|x| norm(&x.name) == norm(&w.clubs[c].name)).count() == 1).collect()
    }
    fn leer(w: &mut World) { w.vereinsprofile_setzen(); w.clubs.iter_mut().for_each(|c| c.sportdirektor = None); w.direktoren_frei.clear(); }
    fn person(w: &World, c: usize) -> (&str, Herkunft) { let d = w.clubs[c].sportdirektor.as_ref().unwrap(); (&d.name, d.herkunft) }
    /// A career in which every club's director is the same kind of person.
    fn karriere(aendern: impl Fn(&mut Direktorprofil)) -> Career {
        let mut c = Career::new(testwelt(5), 3, "Test");
        for d in c.world.clubs.iter_mut().filter_map(|x| x.sportdirektor.as_mut()) { aendern(&mut d.profil); }
        c
    }

    #[test]
    fn paket_lesen() {
        let a = paket(&[("t1", "Anna Probe", "employed", "Musterstadt", "sport_board", 2020, ""), ("t2", "Bert Probe", "free", "", "none", 0, ""), ("t3", "Cora Probe", "not_available", "Musterstadt", "president", 2020, "")]);
        assert_eq!(a.iter().map(|x| (x.amt.is_some(), x.frei)).collect::<Vec<_>>(), [(true, true), (false, true), (false, false)]);
        let p = &a[0].person.profil;
        assert_eq!((p.werte[0], p.werte[JUGEND], p.werte[VERHANDLUNG], p.werte[TREUE]), (0, 100, 100, 50), "1 to 20 becomes 0 to 100, too high is cut, a missing one is average");
        let stelle = |x: Value| akten(r#"{"directors": [{"director_id": "t1", "name": "Anna Probe", "simulation_profile": {"preferred_age": [19, 23]}}]}"#, &json!({"employers": [x]}).to_string())[0].amt.as_ref().unwrap().rang;
        let technik = stelle(json!({"director_id": "t1", "status": "employed", "current_club": "X", "role": "technical_director"}));
        assert_eq!((technik, stelle(json!({"director_id": "t1", "status": "employed", "current_club": "X", "role": "technical_director", "rank": 0}))), (3, 0), "a rank of the person's own beats the office");
        assert!(akten("", "").is_empty() && akten(r#"{"directors": [{"name": "X"}, 3]}"#, "[]").is_empty(), "broken files give nobody");
    }
    /// Two people at one club: the higher office leads. The boards list gives way to the pack, also by an alias; whoever
    /// finds no single club is free; everyone else is invented and nobody has the name of someone else.
    #[test]
    fn zuordnung() {
        let mut w = testwelt(5);
        leer(&mut w);
        let v = vereine(&w);
        let n = |i: usize| w.clubs[v[i]].name.clone();
        let (a, b, c) = (n(0), n(1), n(2));
        let akten = paket(&[("t1", "Anna Probe", "employed", &a, "sporting_director", 2015, ""), ("t2", "Bert Probe", "employed", &a, "sport_board", 2024, ""), ("t3", "Cora Probe", "employed", &b, "sporting_director", 2020, "C. Probe"),
            ("t4", "Dora Probe", "employed", "Gibtesnicht", "sporting_director", 2020, ""), ("t5", "Emil Probe", "free", "", "none", 0, ""), ("t6", "Fina Probe", "not_available", "", "none", 0, "")]);
        // the old list still has one of them at another club, and a stranger to the pack at a fourth
        let liste = |club: &str| if club == c { vec!["C. Probe".to_string()] } else if club == n(3) { vec!["Gerd Liste".to_string()] } else { vec![] };
        let mut x = w.clone();
        x.direktoren_mit(&akten, liste, vec!["Gerd Liste".into()]);
        let d = x.clubs[v[0]].sportdirektor.as_ref().unwrap();
        assert_eq!((d.name.as_str(), d.hilft.as_ref().map(|h| h.1.as_str())), ("Bert Probe", Some("Anna Probe")));
        assert_eq!(person(&x, v[1]), ("Cora Probe", Herkunft::Paket));
        assert_eq!(person(&x, v[2]).1, Herkunft::Erfunden, "the pack has her elsewhere");
        assert_eq!(person(&x, v[3]), ("Gerd Liste", Herkunft::Liste));
        assert_eq!(x.direktoren_frei.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["Dora Probe", "Emil Probe"]);
        let mut namen: Vec<&str> = (0..x.clubs.len()).filter(|&c| x.erste_von(c).is_none()).map(|c| person(&x, c).0).collect();
        let zahl = namen.len();
        namen.sort();
        namen.dedup();
        assert_eq!(namen.len(), zahl, "nobody twice");
        assert!(x.players.iter().all(|p| namen.binary_search(&p.name.as_str()).is_err()), "no player's name");
        // two clubs of one name: nobody can say which is meant
        w.clubs[v[4]].name = a.clone();
        w.direktoren_mit(&akten, |_| vec![], vec![]);
        assert!(w.direktoren_frei.iter().any(|d| d.name == "Anna Probe") && w.direktoren_frei.iter().any(|d| d.name == "Bert Probe"));
    }
    /// The pack strikes a wrong entry of the boards list: only at that club, the next one there leads, and who already holds
    /// the office because of it leaves it. Two people of the list: the first leads, the second is only shown.
    #[test]
    fn ausschluss_der_alten_liste() {
        let mut w = testwelt(5);
        leer(&mut w);
        let v = vereine(&w);
        let n: Vec<String> = v.iter().take(3).map(|&c| w.clubs[c].name.clone()).collect();
        let liste = |club: &str| -> Vec<String> { if club == n[0] { vec!["Falk Probe".into(), "Gerd Liste".into()] } else if club == n[1] { vec!["Falk Probe".into()] } else if club == n[2] { vec!["Hans Liste".into()] } else { vec![] } };
        w.direktoren_aus("", "", liste, vec![]);
        let d = w.clubs[v[0]].sportdirektor.as_ref().unwrap();
        assert_eq!((d.name.as_str(), d.hilft.as_ref().map(|h| h.1.as_str())), ("Falk Probe", Some("Gerd Liste")));
        let stellen = json!({"employers": [], "exclude": [{"club": n[0], "name": "falk probe"}, {"club": n[2], "name": "Hans Liste"}, {"club": n[1]}, 3]}).to_string();
        w.direktoren_aus("", &stellen, liste, vec![]);
        assert_eq!((person(&w, v[0]), w.clubs[v[0]].sportdirektor.as_ref().unwrap().hilft.is_none()), (("Gerd Liste", Herkunft::Liste), true));
        assert_eq!(person(&w, v[1]), ("Falk Probe", Herkunft::Liste), "struck at one club only");
        assert_eq!(person(&w, v[2]).1, Herkunft::Erfunden);
    }
    /// Without the pack everyone is invented, always the same; the pack switched on later takes over, and its people stay
    /// even when it says something else afterwards.
    #[test]
    fn erfunden_dann_echt_dann_fest() {
        let mut w = testwelt(5);
        leer(&mut w);
        let (mut x, v) = (w.clone(), vereine(&w));
        w.direktoren_mit(&[], |_| vec![], vec![]);
        x.direktoren_mit(&[], |_| vec![], vec![]);
        assert!(w.clubs.iter().zip(&x.clubs).all(|(a, b)| a.sportdirektor == b.sportdirektor), "the same world, the same people");
        assert!(v.iter().all(|&c| person(&w, c).1 == Herkunft::Erfunden) && w.direktoren_frei.is_empty());
        let (a, b) = (w.clubs[v[0]].name.clone(), w.clubs[v[1]].name.clone());
        let vorher = w.clubs[v[1]].sportdirektor.clone();
        w.direktoren_mit(&paket(&[("t1", "Anna Probe", "employed", &a, "sporting_director", 2020, "")]), |_| vec![], vec![]);
        assert_eq!((person(&w, v[0]), &w.clubs[v[1]].sportdirektor), (("Anna Probe", Herkunft::Paket), &vorher));
        w.direktoren_mit(&paket(&[("t1", "Anna Probe", "employed", &b, "sporting_director", 2020, "")]), |_| vec![], vec![]);
        assert_eq!((person(&w, v[0]), &w.clubs[v[1]].sportdirektor), (("Anna Probe", Herkunft::Paket), &vorher), "in office until there is a market");
    }
    /// A save from before gets its directors at the first load, one from today keeps them; the board and the inbox name him.
    #[test]
    fn alter_spielstand() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move HOME and the data folder
        let datei = std::env::temp_dir().join(format!("calciom_sportdirektor_{}.json", std::process::id()));
        let c = Career::new(testwelt(5), 3, "Test");
        std::fs::write(&datei, serde_json::to_vec(&c).unwrap()).unwrap();
        let geladen = crate::game::load(&datei).unwrap();
        let alle = |c: &Career| c.world.clubs.iter().map(|x| x.sportdirektor.clone()).collect::<Vec<_>>();
        assert!(alle(&geladen) == alle(&c), "kept in the save");
        let mut alt: Value = serde_json::from_slice(&std::fs::read(&datei).unwrap()).unwrap();
        for x in alt["world"]["clubs"].as_array_mut().unwrap() { x.as_object_mut().unwrap().remove("sportdirektor").unwrap(); }
        alt["world"].as_object_mut().unwrap().remove("direktoren_frei").unwrap();
        std::fs::write(&datei, alt.to_string()).unwrap();
        let mut d = crate::game::load(&datei).unwrap();
        let _ = std::fs::remove_file(&datei);
        assert!((0..d.world.clubs.len()).all(|k| d.world.clubs[k].sportdirektor.is_some() == d.world.erste_von(k).is_none()));
        let name = d.sportdirektor(d.own).unwrap().name.clone();
        assert_eq!(d.praesidium.iter().find(|p| p.rolle == 1).unwrap().name, name);
        for von in ["Transferabteilung", "Sporting director", "Technical director"] { assert_eq!(crate::pool::absender_echt(&d, von).unwrap().0, name, "{von}"); }
        d.set_feature("sportdirektoren", false);
        assert!(d.sportdirektor(d.own).is_none());
    }

    /// Fit of the first players of the world for some clubs, as the AI market counts it.
    fn punkte(c: &Career) -> Vec<Option<f32>> {
        let v = vereine(&c.world);
        v.iter().filter(|&&k| k != c.own).take(6).flat_map(|&k| (0..c.world.players.len()).step_by(37).map(move |p| (k, p))).map(|(k, p)| c.passung(k, crate::kimarkt::gruppe(&c.world.players[p].pos), p, c.world.players[p].value, 1e9)).collect()
    }
    /// Switched off the market counts exactly as without directors, on it differs.
    #[test]
    fn schalter_aus_wie_vorher() {
        let mut c = karriere(|p| p.werte[RISIKO] = 100);
        let mit = punkte(&c);
        assert!(mit.iter().filter(|x| x.is_some()).count() > 20);
        c.set_feature("sportdirektoren", false);
        let (aus, lust) = (punkte(&c), c.verkauf_lust(0));
        assert_eq!(c.verhandlungsfaktor(0, 1), 1.0);
        c.set_feature("sportdirektoren", true);
        c.world.clubs.iter_mut().for_each(|x| x.sportdirektor = None);
        assert_eq!((punkte(&c), c.verkauf_lust(0)), (aus.clone(), lust));
        assert_ne!(mit, aus);
    }
    /// The same two players, two directors: the one who trusts youth likes the talent more, the other the experienced man;
    /// the club keeps at least three quarters of the weight.
    #[test]
    fn zwei_direktoren_zwei_urteile() {
        let jugend = karriere(|p| { p.alter = [17, 21]; p.werte[JUGEND] = 100; p.werte[ERFAHRUNG] = 0; p.will = vec!["high_potential".into()]; p.will_nicht = vec!["declining".into()]; });
        let alt = karriere(|p| { p.alter = [28, 33]; p.werte[JUGEND] = 0; p.werte[ERFAHRUNG] = 100; p.will = vec!["proven".into()]; p.will_nicht = vec!["high_potential".into()]; });
        let k = 0;
        let (mut talent, mut routinier) = (jugend.world.players[0].clone(), jugend.world.players[0].clone());
        (talent.age, talent.pot) = (18, talent.ovr + 12.0);
        (routinier.age, routinier.pot) = (31, routinier.ovr);
        let urteil = |c: &Career, pl: &Player| { let x = c.vereinsprofil(k); (x.passt(pl, 0), x.bonus(pl, 0, String::new, false)) };
        let (jt, jr, at, ar) = (urteil(&jugend, &talent), urteil(&jugend, &routinier), urteil(&alt, &talent), urteil(&alt, &routinier));
        assert!(jt.0 > at.0 && jt.1 > at.1, "talent {jt:?} {at:?}");
        assert!(ar.0 > jr.0 && ar.1 > jr.1, "experienced {ar:?} {jr:?}");
        let anteil = zahlen().anteil + 1e-4;
        assert!(anteil <= 0.2502 && (jt.0 - at.0).abs() <= anteil && (ar.0 - jr.0).abs() <= anteil && (jt.1 - at.1).abs() <= 2.0 * zahlen().hoechstens);
    }
    /// A preferred market counts by the league's country or the player's own; an unknown code is ignored.
    #[test]
    fn markt_ist_nur_bonus() {
        let c = karriere(|p| { p.maerkte = vec!["GER".into(), "XXX".into()]; p.will.clear(); p.will_nicht.clear(); });
        let w = Wirkung::neu(&c.world, 0).unwrap();
        let mut pl = c.world.players[0].clone();
        let de = crate::nationen::nummer("Deutschland").unwrap();
        pl.nat = 0;
        assert_eq!((w.bonus(&pl, 0, "Deutschland", None, None), w.bonus(&pl, 0, "Spanien", None, None)), (zahlen().markt, 0.0));
        pl.nat = de;
        assert_eq!(w.bonus(&pl, 0, "Spanien", None, None), zahlen().markt);
    }
    /// The best and the worst negotiator move a price by six percent at most; ours counts as average.
    #[test]
    fn preisgrenze() {
        let mut c = karriere(|p| p.werte[VERHANDLUNG] = 0);
        let v: Vec<usize> = vereine(&c.world).into_iter().filter(|&k| k != c.own).collect();
        assert_eq!(c.verhandlungsfaktor(v[0], v[1]), 1.0);
        c.world.clubs[v[0]].sportdirektor.as_mut().unwrap().profil.werte[VERHANDLUNG] = 100;
        assert!((c.verhandlungsfaktor(v[0], v[1]) - 1.06).abs() < 1e-6 && (c.verhandlungsfaktor(v[1], v[0]) - 0.94).abs() < 1e-6);
        assert!((c.verhandlungsfaktor(v[0], c.own) - 1.03).abs() < 1e-6);
        c.world.clubs[c.own].sportdirektor.as_mut().unwrap().profil.werte[VERHANDLUNG] = 100;
        assert!((c.verhandlungsfaktor(v[0], c.own) - 1.03).abs() < 1e-6, "ours only advises");
    }
    /// Directors who want everything change neither a club's budget nor a refusal of the squad checks.
    #[test]
    fn pruefungen_gelten_weiter() {
        let mut c = karriere(|p| { p.alter = [15, 45]; p.werte = [100; 12]; p.verkauf = "sell_at_peak".into(); });
        let v = vereine(&c.world);
        let pruefen = |c: &Career| {
            let mut aus = vec![];
            for &n in v.iter().filter(|&&n| n != c.own).take(8) {
                aus.push((format!("{:?}", c.ki_budget(n)), None, None));
                for p in (0..c.world.players.len()).step_by(29) {
                    let von = c.world.players[p].team;
                    if von >= 0 && von as usize != n { aus.push((String::new(), c.plausi_verstoss(p, Some(von as usize), n), c.abgabe_verstoss(p, von as usize, c.world.players[p].value, false))); }
                }
            }
            aus
        };
        let mit = pruefen(&c);
        assert!(mit.iter().any(|x| x.1.is_some()) && mit.iter().any(|x| x.2.is_some()), "there are refusals to compare");
        c.set_feature("sportdirektoren", false);
        assert!(pruefen(&c) == mit);
    }
    /// Every keyword of the rules can be read, every way of selling has its sentence, and the page's sentences are filled.
    #[test]
    fn regeln_und_saetze() {
        let roh = crate::regeln::wert("sportdirektor", "wort").as_object().unwrap();
        assert_eq!(woerter().len(), roh.len());
        assert!(woerter().values().all(|w| w.typen.iter().all(|t| crate::wertung::typen_liste().iter().any(|x| x.id == *t))));
        for k in crate::regeln::wert("sportdirektor", "verkauf").as_object().unwrap().keys() {
            let c = karriere(|p| { p.verkauf = k.clone(); p.maerkte = vec!["FRA".into(), "BRA".into()]; });
            let s = c.direktor_saetze(c.sportdirektor(0).unwrap());
            assert!(s.len() == 3 && s.iter().all(|x| !x.is_empty() && !x.contains('%') && !x.starts_with("ui.")), "{s:?}");
        }
    }
}
