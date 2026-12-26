//! Values of the game for players a live start creates (Fabian 21.12.), without Python and without the converter's
//! formulas: learned from the loaded world itself. The players that are in the world's database AND in a source (the
//! FMInside list of the pack spielerwerte-fminside, the SoFIFA export) teach a linear model per attribute of the game
//! (all ratings of the source in, the database's value out); the model's output is then put onto the database's own
//! scale by a rank mapping (the method of the FCFL Stats Converter's "realistic values": a player's rank among the
//! players in both sources gives the database value of the same rank). FMInside first, then SoFIFA, else none
//! (the caller estimates and marks it).
use crate::world::World;
use std::collections::{HashMap, HashSet};

/// The pack's file.
pub const FM_DATEI: &str = "werte/fminside.csv"; // roh
/// Columns of the FMInside list that are no ratings.
const FM_META: [&str; 13] = ["UID", "Name", "Full name", "Nationality", "Club", "Positions", "Ability (0-99)", "Potential (0-99)", "Age", "Date of birth", "Height", "Footedness", "Weak foot"]; // roh
/// Fewer players in both: no model (the source is not used).
const MIN_PAARE: usize = 200;
/// A group of positions gets its own rank mapping for an attribute when the shared one misses its mean by more.
const GRUPPE_TOL: f32 = 2.0;

/// A player of a source: names, nation (English), club, age, height, main line, ability/potential (0-99), ratings.
#[derive(Clone, Default, Debug)]
pub struct Quellspieler { /** the source's own number, 0 none */ pub uid: u32, pub name: String, pub voll: String, pub nat: String, pub verein: String, pub alter: Option<u8>, pub groesse: Option<u16>, pub tw: Option<bool>, pub linien: Vec<f32>, pub ovr: f32, pub pot: f32, pub werte: Vec<f32> }

/// The FMInside list: one row per player, the ratings 1-20 in the order of `spalten` (0 = not given).
pub fn fm_lesen(text: &str) -> (Vec<String>, Vec<Quellspieler>) {
    let mut zeilen = text.lines();
    let Some(kopf) = zeilen.next().map(|k| crate::sofifa::felder(k.trim_start_matches('\u{feff}'))) else { return (vec![], vec![]) };
    let sp = |n: &str| kopf.iter().position(|k| k == n);
    let spalten: Vec<String> = kopf.iter().filter(|k| !FM_META.contains(&k.as_str())).cloned().collect();
    let wi: Vec<usize> = spalten.iter().filter_map(|n| sp(n)).collect();
    let [uid, n, v, nat, cl, pos, ca, pa, alter, gr] = ["UID", "Name", "Full name", "Nationality", "Club", "Positions", "Ability (0-99)", "Potential (0-99)", "Age", "Height"].map(sp); // roh
    let zahl = |s: &str| s.split(|c: char| !c.is_ascii_digit()).find(|x| !x.is_empty()).and_then(|x| x.parse::<u16>().ok());
    let liste = zeilen.map(|l| {
        let f = crate::sofifa::felder(l);
        let g = |i: Option<usize>| i.and_then(|i| f.get(i)).map(|x| x.trim()).unwrap_or("");
        let p = g(pos);
        Quellspieler {
            uid: g(uid).parse().unwrap_or(0), name: g(n).into(), voll: g(v).into(), nat: g(nat).into(), verein: g(cl).into(),
            alter: zahl(g(alter)).map(|x| x as u8), groesse: zahl(g(gr)).filter(|h| (100..=250).contains(h)),
            tw: (!p.is_empty()).then(|| p.starts_with(crate::id("GK"))),
            linien: p.split(|c: char| !c.is_ascii_uppercase()).filter_map(fm_linie).collect(),
            ovr: zahl(g(ca)).unwrap_or(0) as f32, pot: zahl(g(pa)).unwrap_or(0) as f32,
            werte: wi.iter().map(|&i| f.get(i).and_then(|x| x.trim().parse::<f32>().ok()).unwrap_or(0.0)).collect(),
        }
    }).filter(|q| !q.name.is_empty()).collect();
    (spalten, liste)
}
/// The line of an FM position, back to front (0 keeper … 3 striker).
fn fm_linie(t: &str) -> Option<f32> { Some(match t { "GK" => 0.0, "DC" | "DL" | "DR" => 1.0, "WBL" | "WBR" | "DM" => 1.5, "MC" | "ML" | "MR" => 2.0, "AMC" => 2.5, "AML" | "AMR" => 2.7, "ST" => 3.0, _ => return None }) } // roh
/// The line of a position of the game (index of pesdb::POS).
const LINIE: [f32; 13] = [0.0, 1.0, 1.0, 1.0, 1.5, 2.0, 2.0, 2.0, 2.5, 2.7, 2.7, 3.0, 3.0];

/// The SoFIFA export's rows as source players (ratings in the order of sofifa::WERTE).
pub fn ea_spieler(rows: &[crate::sofifa::Zeile]) -> Vec<Quellspieler> {
    rows.iter().map(|r| Quellspieler {
        name: r.name.clone(), voll: r.voll.clone(), nat: crate::nationen::englisch(&r.nat), verein: crate::sofifa::stammverein(r).unwrap_or(&r.verein).to_string(),
        alter: (r.alter > 0).then_some(r.alter), tw: Some(r.werte.get(29).is_some_and(|&x| x >= 40.0)), ovr: r.ovr, pot: r.pot, werte: r.werte.clone(), ..Default::default()
    }).collect()
}

/// Club words that say nothing about the club.
const FUELL: [&str; 22] = ["fc", "cf", "afc", "sc", "ac", "as", "club", "fk", "sk", "sv", "vfb", "vfl", "cd", "ud", "sd", "rc", "us", "de", "the", "calcio", "football", "real"]; // roh
pub(crate) fn vereinswoerter(s: &str) -> HashSet<String> { crate::trainerbank::norm(s).split_whitespace().filter(|w| w.len() > 1 && !FUELL.contains(w)).map(String::from).collect() }

/// A source with its players found by name.
pub struct Quelle { pub name: &'static str, spieler: Vec<Quellspieler>, nach_name: HashMap<String, Vec<usize>>, modell: Option<Modell> }
impl Quelle {
    pub fn neu(name: &'static str, spieler: Vec<Quellspieler>) -> Quelle {
        let mut nach_name: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, q) in spieler.iter().enumerate() {
            for n in [crate::trainerbank::norm(&q.name), crate::trainerbank::norm(&q.voll)].into_iter().collect::<HashSet<_>>() { if !n.is_empty() { nach_name.entry(n).or_default().push(i); } }
        }
        Quelle { name, spieler, nach_name, modell: None }
    }
    /// The source's player for a name: club (a shared word) +2, age 0/1/2/more years apart +2/+1/-1/-3, height
    /// within 2/5/more cm +2/0/-2, nation +2 / another -2; the best with 2 points (`finden_ab`: `min`) and a point ahead of the next.
    pub fn finden(&self, name: &str, verein: &str, alter: Option<u8>, groesse: Option<u16>, nat: &str, pos: Option<usize>) -> Option<usize> { self.finden_ab(2, name, verein, alter, groesse, nat, pos) }
    fn finden_ab(&self, min: i32, name: &str, verein: &str, alter: Option<u8>, groesse: Option<u16>, nat: &str, pos: Option<usize>) -> Option<usize> {
        let kv = vereinswoerter(verein);
        let nn = crate::trainerbank::norm(nat);
        let mut sc: Vec<(i32, usize)> = self.nach_name.get(&crate::trainerbank::norm(name))?.iter().filter(|&&i| pos.is_none_or(|p| passt(&self.spieler[i], p))).map(|&i| {
            let q = &self.spieler[i];
            let mut v = if !kv.is_empty() && !kv.is_disjoint(&vereinswoerter(&q.verein)) { 2 } else { 0 };
            if let (Some(a), Some(b)) = (alter, q.alter) { v += match a.abs_diff(b) { 0 => 2, 1 => 1, 2 => -1, _ => -3 }; }
            if let (Some(a), Some(b)) = (groesse, q.groesse) { v += match a.abs_diff(b) { 0..=2 => 2, 3..=5 => 0, _ => -2 }; }
            if !nn.is_empty() && !q.nat.is_empty() { v += if crate::trainerbank::norm(&q.nat) == nn { 2 } else { -2 }; }
            (v, i)
        }).collect();
        sc.sort_by_key(|x| -x.0);
        match sc[..] { [] => None, [(a, i)] | [(a, i), ..] if a >= min && sc.get(1).is_none_or(|b| a - b.0 >= 1) => Some(i), _ => None }
    }
}
/// The source's player can be a player of this position of the game: a keeper is a keeper, else within a line.
fn passt(q: &Quellspieler, pos: usize) -> bool {
    match q.tw { Some(true) => return pos == 0, Some(false) if pos == 0 => return false, _ => {} }
    q.linien.is_empty() || q.linien.iter().any(|l| (l - LINIE[pos.min(12)]).abs() <= 1.0)
}

/// Linear models per attribute (field players and keepers apart) and the rank mapping onto the database.
struct Modell { feld: Option<Linear>, tw: Option<Linear>, rang: Rang, /* field players' keeper values: the database's median */ feld_tw: Vec<f32> }
struct Linear { mittel: Vec<f32>, gewichte: Vec<Vec<f32>> }
impl Linear {
    /// Ridge regression of every attribute (25) on the source's ratings (missing ones: the mean).
    fn lernen(x: &[&[f32]], y: &[&[f32]]) -> Option<Linear> {
        let (n, m) = (x.len(), x.first()?.len());
        if n < MIN_PAARE { return None; }
        let mut mittel = vec![0.0f64; m];
        let mut zahl = vec![0usize; m];
        for r in x { for (j, &v) in r.iter().enumerate() { if v > 0.0 { mittel[j] += v as f64; zahl[j] += 1; } } }
        for j in 0..m { mittel[j] /= zahl[j].max(1) as f64; }
        let zeile = |r: &[f32]| -> Vec<f64> { let mut v: Vec<f64> = r.iter().enumerate().map(|(j, &x)| if x > 0.0 { x as f64 - mittel[j] } else { 0.0 }).collect(); v.push(1.0); v };
        let k = m + 1;
        let mut a = vec![vec![0.0f64; k]; k];
        let mut b = vec![vec![0.0f64; k]; 25];
        for (r, t) in x.iter().zip(y) {
            let z = zeile(r);
            for i in 0..k { for j in 0..k { a[i][j] += z[i] * z[j]; } }
            for (att, bb) in b.iter_mut().enumerate() { for i in 0..k { bb[i] += z[i] * t[att] as f64; } }
        }
        for i in 0..m { a[i][i] += n as f64 * 0.01; } // a little ridge: ratings that move together share the weight
        let gewichte = b.into_iter().map(|bb| loesen(a.clone(), bb).into_iter().map(|w| w as f32).collect()).collect();
        Some(Linear { mittel: mittel.into_iter().map(|x| x as f32).collect(), gewichte })
    }
    fn schaetzen(&self, r: &[f32]) -> Vec<f32> {
        self.gewichte.iter().map(|w| r.iter().enumerate().map(|(j, &x)| if x > 0.0 { (x - self.mittel[j]) * w[j] } else { 0.0 }).sum::<f32>() + w[w.len() - 1]).collect()
    }
}
/// Gauss elimination with pivoting: a·x = b.
fn loesen(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs())).unwrap_or(c);
        a.swap(c, p);
        b.swap(c, p);
        if a[c][c].abs() < 1e-12 { continue; }
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            if f == 0.0 { continue; }
            for k in c..n { a[r][k] -= f * a[c][k]; }
            b[r] -= f * b[c];
        }
    }
    let mut x = vec![0.0; n];
    for c in (0..n).rev() {
        if a[c][c].abs() < 1e-12 { continue; }
        x[c] = (b[c] - (c + 1..n).map(|k| a[c][k] * x[k]).sum::<f64>()) / a[c][c];
    }
    x
}

// ---------------------------------------------------------------- the rank mapping (the converter's "realistic values")
/// Group of positions for the mapping.
fn gruppe(pos: usize) -> &'static str { ["GK", "CB", "FB", "FB", "DM", "CM", "AM", "AM", "AM", "W", "W", "ST", "ST"][pos.min(12)] } // roh
/// Body values: one scale for all field players.
const KOERPER: [usize; 5] = [10, 11, 13, 14, 16];
/// One attribute: the sorted source values of the players in both and the sorted database values.
#[derive(Default)]
struct Stufe { k: Vec<f32>, y: Vec<f32> }
impl Stufe {
    fn neu(mut k: Vec<f32>, mut y: Vec<f32>) -> Stufe { k.sort_by(f32::total_cmp); y.sort_by(f32::total_cmp); Stufe { k, y } }
    /// The database value of the rank this source value has.
    fn wert(&self, x: f32) -> f32 {
        if self.y.is_empty() { return x; }
        let j = self.k.partition_point(|&v| v < x);
        self.y[((j * (self.y.len() - 1)) as f32 / self.k.len() as f32).round() as usize]
    }
}
#[derive(Default)]
struct Rang { gruppen: HashMap<&'static str, HashMap<usize, Stufe>> }
impl Rang {
    /// samples: (position, the model's values, the database's values).
    fn lernen(proben: &[(usize, Vec<f32>, &[f32])]) -> Rang {
        let mut nach: HashMap<&'static str, Vec<&(usize, Vec<f32>, &[f32])>> = HashMap::new();
        for p in proben { nach.entry(if p.0 == 0 { "GK" } else { "F" }).or_default().push(p); nach.entry(gruppe(p.0)).or_default().push(p); } // roh
        let stufe = |l: &[&(usize, Vec<f32>, &[f32])], a: usize| Stufe::neu(l.iter().map(|p| p.1[a]).collect(), l.iter().map(|p| p.2[a]).collect());
        let mut r = Rang::default();
        for (g, n) in [("F", 20), ("GK", 25)] { // roh
            if let Some(l) = nach.get(g).filter(|l| l.len() >= MIN_PAARE) { r.gruppen.insert(g, (0..n).map(|a| (a, stufe(l, a))).collect()); }
        }
        let Some(f) = r.gruppen.get("F") else { return r }; // roh
        let mut eigene: HashMap<&'static str, HashMap<usize, Stufe>> = HashMap::new();
        for (g, l) in &nach {
            if matches!(*g, "F" | "GK") || l.len() < MIN_PAARE { continue; } // roh
            for a in (0..20).filter(|a| !KOERPER.contains(a)) {
                let weg = l.iter().map(|p| f[&a].wert(p.1[a]) - p.2[a]).sum::<f32>() / l.len() as f32;
                if weg.abs() > GRUPPE_TOL { eigene.entry(g).or_default().insert(a, stufe(l, a)); }
            }
        }
        r.gruppen.extend(eigene);
        r
    }
    fn anwenden(&self, pos: usize, x: &[f32]) -> Vec<Option<f32>> {
        let basis = self.gruppen.get(if pos == 0 { "GK" } else { "F" }); // roh
        let eigen = (pos != 0).then(|| self.gruppen.get(gruppe(pos))).flatten();
        x.iter().enumerate().map(|(a, &v)| eigen.and_then(|g| g.get(&a)).or(basis.and_then(|g| g.get(&a))).map(|s| s.wert(v).clamp(40.0, 99.0))).collect()
    }
}

impl Quelle {
    /// Learns from the world's players this source has: the models and the rank mapping. False: too few in both.
    pub fn lernen(&mut self, w: &World) -> bool {
        let nat = |p: &crate::world::Player| crate::nationen::englisch(&crate::nationen::name(w, p.nat));
        let paare: Vec<(usize, usize)> = w.players.iter().enumerate().filter(|(_, p)| p.attrs.len() == 25 && p.team >= 0).filter_map(|(i, p)| {
            let pos = crate::pesdb::pos_index(&p.pos) as usize;
            Some((i, self.finden(&p.name, &w.clubs[p.team as usize].name, Some(p.age), None, &nat(p), Some(pos))?))
        }).collect();
        let tw = |i: usize| w.players[i].pos == crate::pesdb::POS[0];
        let teil = |k: bool| -> (Vec<&[f32]>, Vec<&[f32]>) { paare.iter().filter(|x| tw(x.0) == k).map(|&(p, q)| (self.spieler[q].werte.as_slice(), w.players[p].attrs.as_slice())).unzip() };
        let ((fx, fy), (tx, ty)) = (teil(false), teil(true));
        let (feld, twm) = (Linear::lernen(&fx, &fy), Linear::lernen(&tx, &ty));
        if feld.is_none() { return false; }
        let proben: Vec<(usize, Vec<f32>, &[f32])> = paare.iter().filter_map(|&(p, q)| {
            let m = if tw(p) { twm.as_ref()? } else { feld.as_ref()? };
            Some((crate::pesdb::pos_index(&w.players[p].pos) as usize, m.schaetzen(&self.spieler[q].werte), w.players[p].attrs.as_slice()))
        }).collect();
        let median = |a: usize| { let mut v: Vec<f32> = proben.iter().filter(|p| p.0 != 0).map(|p| p.2[a]).collect(); v.sort_by(f32::total_cmp); v.get(v.len() / 2).copied().unwrap_or(40.0) };
        self.modell = Some(Modell { rang: Rang::lernen(&proben), feld, tw: twm, feld_tw: (20..25).map(median).collect() });
        true
    }
    /// The source's own number of a player, only where it is certain (a wrong photo is worse than none, fotoordner.rs):
    /// 5 of the 8 points, and at another club only with a full name that nobody else in the source has.
    pub fn uid(&self, name: &str, verein: &str, alter: u8, groesse: Option<u16>, nat: &str, pos: usize) -> Option<u32> {
        let q = &self.spieler[self.finden_ab(5, name, verein, Some(alter), groesse, nat, Some(pos))?];
        let n = crate::trainerbank::norm(name);
        let sicher = !vereinswoerter(verein).is_disjoint(&vereinswoerter(&q.verein)) || (n.contains(' ') && self.nach_name[&n].len() == 1);
        (sicher && q.uid > 0).then_some(q.uid)
    }
    /// The game's values (25) of a source player for a position of the game, and his ability and potential.
    /// The source's age of its player `i`, where it has one.
    pub fn alter(&self, i: usize) -> Option<u8> { self.spieler[i].alter }
    pub fn werte(&self, i: usize, pos: usize) -> Option<(Vec<f32>, f32, f32)> {
        let m = self.modell.as_ref()?;
        let q = &self.spieler[i];
        let lin = if pos == 0 { m.tw.as_ref()? } else { m.feld.as_ref()? };
        let x = lin.schaetzen(&q.werte);
        let r = m.rang.anwenden(pos, &x);
        let a: Vec<f32> = (0..25).map(|k| if pos != 0 && k >= 20 { m.feld_tw[k - 20] } else { r[k].unwrap_or(x[k]).clamp(40.0, 99.0).round() }).collect();
        Some((a, q.ovr, q.pot))
    }
}

/// The sources a live start uses, learned from the world: FMInside (pack) first, then SoFIFA.
pub fn quellen(w: &World) -> Vec<Quelle> {
    let mut v = vec![];
    if let Some(t) = crate::pakete::echt(FM_DATEI) { v.push(Quelle::neu("FMInside", fm_lesen(&t).1)); } // roh
    if let Some((_, rows)) = crate::sofifa::laden_aus(&crate::sofifa::ordner()) { v.push(Quelle::neu("SoFIFA", ea_spieler(&rows))); } // roh
    v.retain_mut(|q| q.lernen(w));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The rank mapping gives the database value of the same rank; a linear model learns a plain relation.
    #[test]
    fn rang_und_modell() {
        let s = Stufe::neu(vec![1.0, 2.0, 3.0, 4.0], vec![50.0, 60.0, 70.0, 80.0]);
        assert_eq!((s.wert(1.0), s.wert(4.0), s.wert(9.0)), (50.0, 70.0, 80.0));
        let x: Vec<Vec<f32>> = (0..300).map(|i| vec![(i % 20 + 1) as f32, (i % 7 + 1) as f32]).collect();
        let y: Vec<Vec<f32>> = x.iter().map(|r| vec![40.0 + 2.0 * r[0] + r[1]; 25]).collect();
        let l = Linear::lernen(&x.iter().map(|r| r.as_slice()).collect::<Vec<_>>(), &y.iter().map(|r| r.as_slice()).collect::<Vec<_>>()).unwrap();
        assert!((l.schaetzen(&[10.0, 3.0])[0] - 63.0).abs() < 0.5, "{:?}", l.schaetzen(&[10.0, 3.0])[0]);
        let csv = "UID;Name;Full name;Nationality;Club;Positions;Ability (0-99);Age;Height;Pace;Finishing\n1;Max Muster;Max Muster;Germany;FC Testdorf;ST;70;24;180;15;17\n"; // roh
        let (sp, l) = fm_lesen(csv);
        assert_eq!((sp.len(), l[0].werte.clone(), l[0].tw, l[0].linien.clone()), (2, vec![15.0, 17.0], Some(false), vec![3.0]));
        let q = Quelle::neu("FMInside", l); // roh
        assert_eq!(q.finden("Max Muster", "Testdorf", Some(24), None, "Germany", Some(12)), Some(0)); // roh
        assert_eq!(q.finden("Max Muster", "", Some(24), None, "Germany", Some(0)), None, "no keeper"); // roh
    }
    /// Probe on a real world (CALCIOM_WELT, packs from CALCIOM_MODS): how well the learned values fit the database's
    /// own players, and the values for the players of CALCIOM_PROBEN (JSON as the converter took them) as JSON.
    #[test]
    #[ignore]
    fn werte_pruefen() {
        let w = World::from_pesdb(std::path::Path::new(&std::env::var("CALCIOM_WELT").unwrap()), 7).unwrap(); // roh
        let t0 = std::time::Instant::now();
        let qs = quellen(&w);
        println!("gelernt in {} ms: {:?}", t0.elapsed().as_millis(), qs.iter().map(|q| q.name).collect::<Vec<_>>()); // roh
        // the fit on the world's own players that a source has
        for q in &qs {
            let (mut n, mut fehler) = (0, 0.0f32);
            for p in w.players.iter().filter(|p| p.attrs.len() == 25 && p.team >= 0) {
                let pos = crate::pesdb::pos_index(&p.pos) as usize;
                let nat = crate::nationen::englisch(&crate::nationen::name(&w, p.nat));
                let Some(i) = q.finden(&p.name, &w.clubs[p.team as usize].name, Some(p.age), None, &nat, Some(pos)) else { continue };
                let Some((a, _, _)) = q.werte(i, pos) else { continue };
                let k = if pos == 0 { 25 } else { 20 };
                fehler += (0..k).map(|j| (a[j] - p.attrs[j]).abs()).sum::<f32>() / k as f32;
                n += 1;
            }
            println!("{}: {n} Spieler in beiden, mittlere Abweichung zur Datenbank {:.2}", q.name, fehler / n.max(1) as f32); // roh
        }
        let Ok(f) = std::env::var("CALCIOM_PROBEN") else { return }; // roh
        let proben: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
        let aus: Vec<serde_json::Value> = proben.iter().map(|p| {
            let pos = p["pos"].as_u64().unwrap_or(5) as usize; // roh
            qs.iter().find_map(|q| {
                let i = q.finden(p["name"].as_str()?, p["club"].as_str().unwrap_or(""), p["age"].as_u64().map(|x| x as u8), None, p["nation"].as_str().unwrap_or(""), Some(pos))?; // roh
                let (a, o, pt) = q.werte(i, pos)?;
                Some(serde_json::json!({"quelle": q.name, "attrs": a, "ovr": o, "pot": pt})) // roh
            }).unwrap_or(serde_json::Value::Null)
        }).collect();
        println!("PROBEN {}", serde_json::to_string(&aus).unwrap()); // roh
    }
}
