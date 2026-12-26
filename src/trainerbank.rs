//! The coach bank of the original (pesm/core/trainer/bank.py, service.py; data config/scouting/trainerbank.json and
//! trainer_zuordnung.json): real coaches for the clubs of the world, matched by tolerant club names; coaches without a
//! club form the pool. A fired AI coach goes to the pool (after a lock of `sperre_tage`), a vacant post is filled from
//! the pool (fame near the club's size, the same country preferred), otherwise an invented coach comes.
use crate::world::World;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Lowest similarity of two normalized club names (bank.py SCHWELLE).
const SCHWELLE: f32 = 0.84;
/// Days a fired coach waits before he is in the pool again (trainer.toml karussell.sperre_tage).
pub const SPERRE_TAGE: u32 = 28;

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Trainer {
    pub name: String,
    pub nat: String,
    /// Country and league of the post in the bank (where he worked last).
    pub land: String,
    pub stil: String,
    pub persona: String,
    pub tags: Vec<String>,
    /// Playing idea and pressing from the bank profile ("ballbesitz", "konter", "pragmatisch"; "hoch", "tief"); "" unknown.
    pub idee: String,
    pub pressing: String,
    /// Fame 1–5.
    pub fame: u8,
    /// In office since ("MM/YYYY" from the bank, or "S<season>" for a hire in the career).
    pub seit: String,
    /// From the bank (true) or invented (false).
    pub echt: bool,
    /// Pool only: free from this absolute day on.
    #[serde(default)]
    pub frei_ab: u32,
    /// His favourite formation and the one he switches to now and then, (code, depth, width) × 11 (Fabian 22.11.); he
    /// takes them along to a new club.
    #[serde(default)]
    pub formation: Vec<(u8, u8, u8)>,
    #[serde(default)]
    pub ausweich: Vec<(u8, u8, u8)>,
    /// A former player of the world who became a coach after his career (ruhestand.rs): his player id, 0 otherwise.
    #[serde(default)]
    pub spieler: u32,
    /// His own tactic and its source (trainertaktik.rs, mysteini 26.12.): he takes it along to a new club.
    #[serde(default)]
    pub taktik: Option<(crate::taktik9::Taktik9, u8)>,
}

impl Trainer {
    /// The AI style it brings (-1 defensive, 0 balanced, 1 attacking): pressing high or attacking tags → 1,
    /// counter or defensive tags or deep pressing → -1.
    pub fn stil_wert(&self) -> i8 {
        let tag = |t: &str| self.tags.iter().any(|x| x == t);
        if self.pressing == "hoch" || tag(crate::id("offensiv")) || tag(crate::id("gegenpressing")) { 1 }
        else if self.idee == "konter" || self.pressing == "tief" || tag(crate::id("defensivorientiert")) || tag(crate::id("kompakt")) { -1 }
        else { 0 }
    }
}

struct Bank { trainer: Vec<(String, Trainer, bool)>, manuell: HashMap<String, Option<String>> }

fn bank() -> &'static Bank {
    static B: OnceLock<Bank> = OnceLock::new();
    B.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(&crate::pakete::oder("trainerbank.json", include_str!("../assets/inhalt/pesm/core/config/scouting/trainerbank.json"))).expect("trainerbank.json");
        let s = |x: &serde_json::Value| x.as_str().unwrap_or("").to_string();
        let trainer = v["trainer"].as_array().map(|a| a.iter().map(|e| {
            let t = Trainer {
                name: s(&e["name"]), nat: s(&e["nat"]), land: s(&e["land"]), stil: s(&e["style"]), persona: s(&e["persona"]),
                tags: e["tags_id"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(),
                idee: s(&e["profil"]["idee"]), pressing: s(&e["profil"]["pressing"]), fame: e["fame"].as_u64().unwrap_or(1).clamp(1, 5) as u8,
                seit: s(&e["since"]), echt: true, frei_ab: 0, formation: vec![], ausweich: vec![], spieler: 0, taktik: None,
            };
            (s(&e["club"]), t, e["status"].as_str() == Some(crate::id("gesucht")))
        }).collect()).unwrap_or_default();
        let z: serde_json::Value = serde_json::from_str(&crate::pakete::oder("trainer_zuordnung.json", include_str!("../assets/inhalt/pesm/core/config/scouting/trainer_zuordnung.json"))).expect("trainer_zuordnung.json");
        let manuell = z["zuordnung"].as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().map(String::from))).collect()).unwrap_or_default();
        Bank { trainer, manuell }
    })
}

const ZUSATZ: &[&str] = &[crate::id("fc"), crate::id("sc"), crate::id("sv"), crate::id("ssv"), crate::id("vfl"), crate::id("vfb"), crate::id("dsc"), crate::id("tsg"), crate::id("fk"), crate::id("cf"), crate::id("cd"), crate::id("ud"), crate::id("rc"), crate::id("rcd"), crate::id("ac"), crate::id("as"), crate::id("afc"), crate::id("sk"), crate::id("ssc"), crate::id("us"), crate::id("fsv"), crate::id("kfc"), crate::id("krc"), crate::id("ca"), crate::id("sd"), crate::id("ad"), crate::id("fsc"), crate::id("bk"), crate::id("if"), crate::id("ik"), crate::id("ks"), crate::id("cs"), crate::id("sl"), crate::id("gd"), crate::id("cp"), crate::id("og"), crate::id("rsc"), crate::id("sco"), crate::id("ogc"), crate::id("uc"), crate::id("vv"), crate::id("fv"), crate::id("nec"), crate::id("gnk"), crate::id("de"), crate::id("la"), crate::id("el"), crate::id("kv"), crate::id("ksv"), crate::id("kaa"), crate::id("jk"), crate::id("bc"), crate::id("futbol"), crate::id("calcio"), crate::id("royale"), crate::id("sad"), crate::id("cfc"), crate::id("balompie"), crate::id("le"), "1", "04", "05", "09", "46", "48", "1848", "1860", "1899", "1900", "1903", "1907"];
const RESERVE: [&str; 8] = [crate::id("b"), crate::id("ii"), crate::id("u23"), crate::id("u21"), crate::id("u19"), crate::id("jong"), "2", crate::id("reserves")];

fn falten(c: char) -> &'static str {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a", 'ç' | 'ć' | 'č' => "c", 'ď' | 'đ' => "d", 'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => crate::id("e"),
        'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => "i", 'ł' | 'ľ' | 'ĺ' => "l", 'ñ' | 'ń' | 'ň' => "n", 'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => crate::id("o"),
        'ř' | 'ŕ' => "r", 'ś' | 'š' | 'ş' | 'ș' => "s", 'ß' => "ss", 'ť' | 'ţ' | 'ț' => "t", 'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' | 'ų' => "u", 'ý' | 'ÿ' => "y", 'ź' | 'ż' | 'ž' => crate::id("z"),
        _ => "",
    }
}

/// Lower case without accents, everything else kept ("Niko Kovač" → "niko kovac"; names in headlines and the game).
pub fn ohne_akzente(s: &str) -> String { s.to_lowercase().chars().map(|c| { let f = falten(c); if f.is_empty() { c.to_string() } else { f.to_string() } }).collect() }

/// bank.py norm(): without accents, lower case, club additions (FC, SC …) and years dropped, a few spellings unified.
pub fn norm(name: &str) -> String {
    let mut s = String::new();
    for c in name.to_lowercase().chars() {
        let f = falten(c);
        if !f.is_empty() { s.push_str(f); } else if c.is_ascii_alphanumeric() || c == ' ' { s.push(c); } else if c == '&' || c == '-' || !c.is_ascii() || c.is_ascii_punctuation() { s.push(' '); }
    }
    let ersatz = |t: &str| -> String { match t { "muenchen" | "munchen" => "munchen", "internazionale" => "inter", "milan" => "mailand", "roma" => "rom", "athens" => "athen", "wolves" => "wolverhampton", _ => t }.to_string() };
    let jahr = |t: &str| t.len() == 4 && t.chars().all(|c| c.is_ascii_digit()) && (t.starts_with("18") || t.starts_with("19") || (t.starts_with("20") && t.as_bytes()[2] <= b'2'));
    let teile: Vec<String> = s.split_whitespace().filter(|t| !ZUSATZ.contains(t) && !jahr(t)).map(ersatz).collect();
    let n = teile.join(" ");
    if n.is_empty() { s.split_whitespace().collect::<Vec<_>>().join(" ") } else { n }
}

/// Ratcliff/Obershelp similarity like Python's difflib.SequenceMatcher.ratio() (no junk heuristic; names are short).
pub fn ratio(a: &str, b: &str) -> f32 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.is_empty() && b.is_empty() { return 1.0; }
    fn treffer(a: &[char], b: &[char]) -> usize {
        let (mut bi, mut bj, mut bk) = (0, 0, 0);
        let mut vor = vec![0usize; b.len() + 1];
        for i in 0..a.len() {
            let mut neu = vec![0usize; b.len() + 1];
            for j in 0..b.len() {
                if a[i] == b[j] { neu[j + 1] = vor[j] + 1; if neu[j + 1] > bk { bk = neu[j + 1]; bi = i + 1 - bk; bj = j + 1 - bk; } }
            }
            vor = neu;
        }
        if bk == 0 { return 0; }
        bk + treffer(&a[..bi], &b[..bj]) + treffer(&a[bi + bk..], &b[bj + bk..])
    }
    2.0 * treffer(&a, &b) as f32 / (a.len() + b.len()) as f32
}

/// bank.py aehnlich(): 1.0 for equal normalized names, 0 when only one side is a reserve team, 0.88/0.9 when the
/// shorter name is part of the longer one (at most two words more), otherwise the sequence ratio.
pub fn aehnlich(a: &str, b: &str) -> f32 {
    let (na, nb) = (norm(a), norm(b));
    aehnlich_norm(&na, &nb)
}
fn aehnlich_norm(na: &str, nb: &str) -> f32 {
    if na.is_empty() || nb.is_empty() { return 0.0; }
    if na == nb { return 1.0; }
    let (ta, tb): (HashSet<&str>, HashSet<&str>) = (na.split(' ').collect(), nb.split(' ').collect());
    if ta.symmetric_difference(&tb).any(|t| RESERVE.contains(t)) { return 0.0; }
    let (klein, gross) = if ta.len() <= tb.len() { (&ta, &tb) } else { (&tb, &ta) };
    let mut teil = 0.0;
    if klein.is_subset(gross) && gross.len() <= klein.len() + 2 && klein.iter().map(|t| t.len()).sum::<usize>() >= 4 { teil = if klein.len() >= 2 { 0.9 } else { 0.88 }; }
    // a cheap bound first: the ratio can not exceed 2·min/(a+b)
    let (la, lb) = (na.chars().count(), nb.chars().count());
    if teil == 0.0 && 2.0 * la.min(lb) as f32 / ((la + lb) as f32) < SCHWELLE { return 0.0; }
    ratio(na, nb).max(teil)
}

/// bank.py zuordnen(): {club index: bank index}; every entry and every club at most once, the best pairs first.
/// Manual corrections (trainer_zuordnung.json) come first: a name forces the pair, null blocks the entry.
pub fn zuordnen(namen: &[(usize, String)]) -> HashMap<usize, usize> {
    let b = bank();
    let mut aus = HashMap::new();
    let mut belegt = HashSet::new();
    let nach_name: HashMap<&str, usize> = namen.iter().map(|(c, n)| (n.as_str(), *c)).collect();
    for (i, (club, _, _)) in b.trainer.iter().enumerate() {
        if let Some(ziel) = b.manuell.get(club) {
            belegt.insert(i);
            if let Some(c) = ziel.as_deref().and_then(|z| nach_name.get(z)) { aus.insert(*c, i); }
        }
    }
    let bank_norm: Vec<String> = b.trainer.iter().map(|(club, _, _)| norm(club)).collect();
    let mut paare = vec![];
    for (c, name) in namen {
        if aus.contains_key(c) { continue; }
        let n = norm(name);
        for (i, bn) in bank_norm.iter().enumerate() {
            if belegt.contains(&i) { continue; }
            let s = aehnlich_norm(&n, bn);
            if s >= SCHWELLE { paare.push((s, *c, i)); }
        }
    }
    paare.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap().then(x.1.cmp(&y.1)).then(x.2.cmp(&y.2)));
    for (_, c, i) in paare {
        if aus.contains_key(&c) || belegt.contains(&i) { continue; }
        aus.insert(c, i);
        belegt.insert(i);
    }
    aus
}

impl World {
    /// The real coaches of FL27's database for every club without a bank coach (mysteini 26.12.: the invented names
    /// go): {team id: name}, `frei` the real coaches without a club. A coach already in office elsewhere stays out (the
    /// stronger club keeps him), vacant posts ("Interimstrainer") stay vacant, `ausser` (the own club) keeps its coach.
    /// The new coach keeps the club's principle and formations; a tactic set by hand (admin) goes along, any other is
    /// computed anew (with his FIFA data). Returns the number of renamed coaches.
    pub fn echte_trainer_setzen(&mut self, namen: &HashMap<u32, String>, frei: Vec<String>, ausser: Option<usize>) -> usize {
        let mut im_amt: HashSet<String> = self.clubs.iter().map(|c| ohne_akzente(&c.manager)).collect();
        let mut order: Vec<usize> = (0..self.clubs.len()).collect();
        order.sort_by(|a, b| self.clubs[*b].level.partial_cmp(&self.clubs[*a].level).unwrap_or(std::cmp::Ordering::Equal));
        let mut n = 0;
        for c in order {
            let cl = &self.clubs[c];
            if Some(c) == ausser || cl.trainer.is_some() || cl.fremd || cl.manager == "Interimstrainer" { continue; } // roh
            let Some(neu) = namen.get(&cl.id) else { continue };
            let k = ohne_akzente(neu);
            if k == ohne_akzente(&cl.manager) || im_amt.contains(&k) { continue; }
            im_amt.insert(k);
            let cl = &mut self.clubs[c];
            let alt = std::mem::replace(&mut cl.manager, neu.clone());
            if let Some(p) = cl.prinzip.as_mut().filter(|p| p.0 == alt) { p.0 = neu.clone(); }
            if let Some(f) = cl.formationen.as_mut().filter(|f| f.0 == alt) { f.0 = neu.clone(); }
            match cl.taktik_eigen.as_mut() { Some(t) if t.0 == alt && t.2 == 3 => t.0 = neu.clone(), _ => cl.taktik_eigen = None }
            n += 1;
        }
        self.trainer_frei = frei.into_iter().filter(|x| !im_amt.contains(&ohne_akzente(x))).collect();
        self.echte_trainer = true;
        self.pool_abgleichen();
        n
    }
    /// A coach of the bank pool who is in office at a club by FL27's database takes his bank profile there (the pool
    /// must not offer a coach who has a club).
    pub fn pool_abgleichen(&mut self) {
        let mut i = 0;
        while i < self.trainer_pool.len() {
            let k = ohne_akzente(&self.trainer_pool[i].name);
            match (0..self.clubs.len()).find(|&c| self.clubs[c].trainer.is_none() && ohne_akzente(&self.clubs[c].manager) == k) {
                Some(c) => {
                    let t = self.trainer_pool.remove(i);
                    let cl = &mut self.clubs[c];
                    let alt = std::mem::replace(&mut cl.manager, t.name.clone());
                    if let Some(p) = cl.prinzip.as_mut().filter(|p| p.0 == alt) { p.0 = t.name.clone(); }
                    cl.style = t.stil_wert();
                    cl.taktik_eigen = None;
                    cl.trainer = Some(t);
                }
                None => i += 1,
            }
        }
    }

    /// Once per world (service.py erstausstattung): coaches from the bank for the clubs found, the rest of the bank
    /// (not "Trainer gesucht") into the pool. Clubs without a match keep their coach. `ausser` keeps the own club out.
    pub fn trainer_ausstatten(&mut self, ausser: Option<usize>) {
        if self.trainer_an { return; }
        self.trainer_an = true;
        let namen: Vec<(usize, String)> = self.clubs.iter().enumerate().filter(|(c, _)| Some(*c) != ausser).map(|(c, cl)| (c, cl.name.clone())).collect();
        let zu = zuordnen(&namen);
        let b = bank();
        let vergeben: HashSet<usize> = zu.values().copied().collect();
        for (&c, &i) in &zu {
            let (_, t, gesucht) = &b.trainer[i];
            if *gesucht { continue; }
            let cl = &mut self.clubs[c];
            cl.manager = t.name.clone();
            cl.style = t.stil_wert();
            cl.trainer = Some(t.clone());
        }
        self.trainer_pool = b.trainer.iter().enumerate().filter(|(i, (_, _, g))| !vergeben.contains(i) && !*g).map(|(_, (_, t, _))| t.clone()).collect();
        if self.echte_trainer { self.pool_abgleichen(); }
    }

    /// Saves made while the bank was still empty (coach bank on, but not one real coach at a club or in the pool) get
    /// the bank's coaches once when it has some now (mysteini 07.12.); coaches already in the pool (former players) stay.
    pub fn trainer_nachtragen(&mut self, ausser: Option<usize>) {
        if !self.trainer_an || bank().trainer.is_empty() { return; }
        if self.clubs.iter().filter_map(|c| c.trainer.as_ref()).chain(self.trainer_pool.iter()).any(|t| t.echt) { return; }
        let alt = std::mem::take(&mut self.trainer_pool);
        self.trainer_an = false;
        self.trainer_ausstatten(ausser);
        self.trainer_pool.extend(alt);
    }

    /// A fired AI coach leaves his club; a bank coach goes to the pool and is free again after SPERRE_TAGE.
    pub fn trainer_entlassen(&mut self, c: usize, heute: u32) {
        if let Some(mut t) = self.clubs[c].trainer.take() {
            t.frei_ab = heute + SPERRE_TAGE;
            self.trainer_pool.push(t);
        }
    }

    /// service.py _kandidat(): the free pool coach whose fame is nearest to the club's size (1 + 4·reputation), the same
    /// country as the club's league preferred, a foreign one only now and then. None when nobody fits.
    pub fn trainer_kandidat(&self, c: usize, heute: u32, zufall: impl Fn(&str) -> f32) -> Option<usize> {
        let cl = &self.clubs[c];
        let ziel = 1.0 + (4.0 * cl.rep / 100.0).round();
        let land = self.leagues[cl.league].land.to_lowercase();
        let mut best: Option<(f32, usize)> = None;
        for (i, p) in self.trainer_pool.iter().enumerate() {
            if p.frei_ab > heute { continue; }
            let ab = (p.fame as f32 - ziel).abs();
            if ab > 1.0 { continue; }
            let gleich = !land.is_empty() && p.land.to_lowercase() == land;
            if !land.is_empty() && !gleich && zufall(&format!("fremd|{c}|{heute}|{}", p.name)) >= 0.15 { continue; }
            let s = -ab + if gleich { 1.5 } else { 0.0 } + 0.3 * zufall(&format!("kand|{c}|{heute}|{}", p.name));
            if best.map_or(true, |(b, _)| s > b) { best = Some((s, i)); }
        }
        best.map(|x| x.1)
    }

    /// A pool coach takes over club `c` (service.py _verpflichten); returns his name.
    pub fn trainer_verpflichten(&mut self, c: usize, i: usize, saison: u32) -> String {
        let mut t = self.trainer_pool.remove(i);
        t.frei_ab = 0;
        t.seit = format!("S{saison}");
        let cl = &mut self.clubs[c];
        cl.manager = t.name.clone();
        cl.style = t.stil_wert();
        cl.trainer = Some(t);
        cl.manager.clone()
    }
}

impl World {
    /// Every coach gets his two formations once: a coach at a club those of the club's records in the world (they are the
    /// club's real formations), a coach in the pool a formation of his playing idea from the world's formations; when both
    /// records are the same, the fallback is the formation of another club whose coach has the same idea.
    pub fn trainer_formationen(&mut self, pesdb: &std::path::Path) {
        let bank_offen = self.clubs.iter().filter_map(|c| c.trainer.as_ref()).chain(self.trainer_pool.iter()).any(|t| t.formation.is_empty());
        // coaches without a bank profile: their two formations belong to the manager in office (a new one brings his own)
        let erf_offen = |w: &World, c: usize| w.clubs[c].trainer.is_none() && !w.clubs[c].fremd && !matches!(&w.clubs[c].formationen, Some((m, _, _)) if *m == w.clubs[c].manager);
        if !bank_offen && !(0..self.clubs.len()).any(|c| erf_offen(self, c)) { return; }
        let alle = crate::fl27::alle_formationen(pesdb);
        if alle.is_empty() { return; }
        // the playing idea of a coach: from his bank profile, else from his base principle (taktik9.rs IDEEN)
        let idee_von = |c: usize, w: &World| match w.clubs[c].trainer.as_ref() {
            Some(t) => t.idee.clone(),
            None => match w.clubs[c].prinzip.as_ref().map(|x| x.1) { Some(0 | 1 | 7) => crate::id("ballbesitz").to_string(), Some(2 | 3 | 5 | 9) => crate::id("konter").to_string(), Some(_) => crate::id("pragmatisch").to_string(), None => String::new() },
        };
        // formations by playing idea: (idea, formation) of every club with a coach
        let mut nach_idee: Vec<(String, Vec<(u8, u8, u8)>)> = vec![];
        for c in 0..self.clubs.len() { if let Some(f) = alle.get(&self.clubs[c].id).and_then(|v| v.first()) { nach_idee.push((idee_von(c, self), f.clone())); } }
        let wahl = |idee: &str, nicht: &[(u8, u8, u8)], samen: &str| -> Vec<(u8, u8, u8)> {
            let name_nicht = crate::fl27::formation_name(nicht);
            let k: Vec<&Vec<(u8, u8, u8)>> = nach_idee.iter().filter(|x| x.0 == idee && crate::fl27::formation_name(&x.1) != name_nicht).map(|x| &x.1).collect();
            let k = if k.is_empty() { nach_idee.iter().filter(|x| crate::fl27::formation_name(&x.1) != name_nicht).map(|x| &x.1).collect() } else { k };
            if k.is_empty() { return nicht.to_vec(); }
            k[(crate::mensch::zufall(&[crate::id("formation"), samen]) * k.len() as f32) as usize % k.len()].clone()
        };
        let zwei = |v: &[Vec<(u8, u8, u8)>], idee: &str, name: &str| -> (Vec<(u8, u8, u8)>, Vec<(u8, u8, u8)>) {
            // a club without a record in the world: a formation of his idea, so nobody stays without one
            let fav = v.first().cloned().unwrap_or_else(|| wahl(idee, &[], &format!("{name}|1")));
            let aus = v.get(1).filter(|f| crate::fl27::formation_name(f) != crate::fl27::formation_name(&fav)).cloned().unwrap_or_else(|| wahl(idee, &fav, name));
            (fav, aus)
        };
        for c in 0..self.clubs.len() {
            let id = self.clubs[c].id;
            let v = alle.get(&id).cloned().unwrap_or_default();
            if let Some(t) = self.clubs[c].trainer.as_ref() {
                if !t.formation.is_empty() { continue; }
                let (fav, aus) = zwei(&v, &t.idee.clone(), &t.name.clone());
                let t = self.clubs[c].trainer.as_mut().unwrap();
                t.formation = fav;
                t.ausweich = aus;
            } else if erf_offen(self, c) {
                let (m, idee) = (self.clubs[c].manager.clone(), idee_von(c, self));
                let (fav, aus) = zwei(&v, &idee, &m);
                self.clubs[c].formationen = Some((m, fav, aus));
            }
        }
        for i in 0..self.trainer_pool.len() {
            if !self.trainer_pool[i].formation.is_empty() { continue; }
            let (name, idee) = (self.trainer_pool[i].name.clone(), self.trainer_pool[i].idee.clone());
            let fav = wahl(&idee, &[], &format!("{name}|1"));
            let aus = wahl(&idee, &fav, &format!("{name}|2"));
            self.trainer_pool[i].formation = fav;
            self.trainer_pool[i].ausweich = aus;
        }
    }
    /// The two formations of a club's coach (main, second), each 11 places: from his bank profile or, for an invented
    /// coach, the ones given to the manager in office. None before they are known (no world database yet).
    pub fn trainer_zwei_formationen(&self, c: usize) -> Option<(&[(u8, u8, u8)], &[(u8, u8, u8)])> {
        let cl = &self.clubs[c];
        let (h, z) = match (&cl.trainer, &cl.formationen) {
            (Some(t), _) => (&t.formation, &t.ausweich),
            (None, Some((m, h, z))) if *m == cl.manager => (h, z),
            _ => return None,
        };
        if h.len() != 11 { return None; }
        Some((h.as_slice(), if z.len() == 11 { z.as_slice() } else { h.as_slice() }))
    }
    /// How much stronger `gegner` is than club `c` (squad strength, plus the table in the same league from
    /// gegnerplan.tabelle_ab matches on): the save as it is today (mysteini 07.12.).
    pub fn lage_abstand(&self, c: usize, gegner: usize) -> f32 {
        let g = |n: &str| crate::regeln::f("spielideen", &format!("gegnerplan.{n}")); // roh
        let mut d = crate::mensch::kaderstaerke(self, gegner) - crate::mensch::kaderstaerke(self, c);
        let liga = self.clubs[c].league;
        if liga == self.clubs[gegner].league && self.leagues.get(liga).is_some_and(|l| l.detail <= 1) {
            let tab = self.table(liga);
            let platz = |x: usize| tab.iter().position(|r| r.club == x);
            if let (Some(er), Some(wir)) = (platz(gegner), platz(c)) {
                if tab[wir].p as f32 >= g("tabelle_ab") && tab.len() > 1 { d += (wir as f32 - er as f32) / (tab.len() - 1) as f32 * g("tabelle_punkte"); }
            }
        }
        d
    }
    /// The AI coach's line-up from his two formations (mysteini 07.12.): for each the best eleven of today's squad
    /// (fitness, form, morale, injuries and bans as in `lineup`), then the main formation preferred, the more defensive
    /// one against a clearly stronger opponent, the more attacking one against a clearly weaker. Returns the places in the
    /// game's order, the eleven on them and the bench. None without the coach's formations.
    pub fn ki_aufstellung(&self, c: usize, gegner: usize) -> Option<(Vec<(u8, u8, u8)>, Vec<(String, usize, f32)>, Vec<usize>)> {
        self.trainer_zwei_formationen(c)?;
        self.ki_aufstellung_d(c, self.lage_abstand(c, gegner))
    }
    /// ki_aufstellung with the gap (lage_abstand) already known.
    pub fn ki_aufstellung_d(&self, c: usize, d: f32) -> Option<(Vec<(u8, u8, u8)>, Vec<(String, usize, f32)>, Vec<usize>)> {
        let (h, z) = self.trainer_zwei_formationen(c)?;
        let a = |n: &str| crate::regeln::f("spielideen", &format!("aufstellung.{n}")); // roh
        let abwehr = |f: &[(u8, u8, u8)]| f.iter().filter(|x| (1..=3).contains(&x.0)).count() as f32 + f.iter().filter(|x| x.0 != 0).map(|x| 47.0 - x.1 as f32).sum::<f32>() / 400.0;
        let lage = a("lage_ab");
        let mut best: Option<(f32, Vec<(u8, u8, u8)>, Vec<(String, usize, f32)>, Vec<usize>)> = None;
        for (i, f) in [h, z].into_iter().enumerate() {
            if i == 1 && crate::fl27::formation_name(f) == crate::fl27::formation_name(h) { continue; }
            let mut p: Vec<(u8, u8, u8, ())> = f.iter().map(|x| (x.0, x.1, x.2, ())).collect();
            crate::fl27::formation_ordnen(&mut p);
            let plaetze: Vec<(u8, u8, u8)> = p.iter().map(|x| (x.0, x.1, x.2)).collect();
            let slots: [&'static str; 11] = std::array::from_fn(|k| crate::pesdb::POS[(plaetze[k].0 as usize).min(crate::pesdb::POS.len() - 1)]);
            let (xi, bank) = self.lineup_slots(c, slots, &[]);
            if xi.len() < 11 { continue; }
            let mut wert = xi.iter().map(|x| x.2).sum::<f32>() / 11.0;
            if i == 0 { wert += a("haupt_bonus"); }
            let anders = if i == 0 { z } else { h };
            let defensiver = abwehr(f) > abwehr(anders);
            if d > lage && defensiver || d < -lage && !defensiver && abwehr(f) < abwehr(anders) { wert += a("lage_bonus"); }
            wert += a(crate::id("zufall")) * (crate::mensch::zufall(&[crate::id("aufstellung"), &self.clubs[c].id.to_string(), &self.season.to_string(), &self.day.to_string(), &i.to_string()]) - 0.5);
            if best.as_ref().map_or(true, |b| wert > b.0) { best = Some((wert, plaetze, xi, bank)); }
        }
        best.map(|b| (b.1, b.2, b.3))
    }
    /// The eleven and bench of an AI club for a match against `gegner`: from its coach's formations, else as before.
    pub fn ki_lineup(&self, c: usize, gegner: usize) -> (Vec<(String, usize, f32)>, Vec<usize>) {
        match self.ki_aufstellung(c, gegner) { Some((_, xi, bank)) => (xi, bank), None => self.lineup(c, 0, &[]) }
    }
    /// ki_lineup with the gap already known (the match simulation computes it once).
    pub fn ki_lineup_d(&self, c: usize, d: f32) -> (Vec<(String, usize, f32)>, Vec<usize>) {
        match self.ki_aufstellung_d(c, d) { Some((_, xi, bank)) => (xi, bank), None => self.lineup(c, 0, &[]) }
    }
    /// The formation a club's coach chooses for a match against `gegner` (mysteini 07.12.): the one of his two whose best
    /// eleven today comes out on top (ki_aufstellung), bank and invented coaches alike. None without formations.
    pub fn formation_wahl(&self, c: usize, gegner: usize, _tag: u32) -> Option<Vec<(u8, u8, u8)>> { self.ki_aufstellung(c, gegner).map(|x| x.0) }
}

/// calciom --ki-probe <save.json>: what the AI coaches of the own league do (formations, line-up choice, plans) and
/// how the plans move the expected goals of AI matches; reads only, writes nothing (mysteini 07.12.).
pub fn ki_probe(pfad: &str) -> Result<String, String> {
    let mut c = crate::game::load(std::path::Path::new(pfad))?;
    if !c.fl27_welt.is_empty() { let p = c.welt().join("common/etc/pesdb"); c.world.trainer_formationen(&p); }
    let fifa = (0..c.world.clubs.len()).filter(|&k| c.world.trainer_taktik_von(k).is_some_and(|x| x.1 == 2)).count();
    let fl = (0..c.world.clubs.len()).filter(|&k| c.world.trainer_taktik_von(k).is_some_and(|x| x.1 >= 1)).count();
    let w = &c.world;
    let mut out = vec![format!("Trainerprofile: {fl} mit FL27-Spielplan, davon {fifa} mit FIFA-Abgleich (Original-DB: {})", c.pesdb_original().map_or("keine".into(), |p| p.display().to_string()))]; // roh
    let echt = w.clubs.iter().filter(|x| x.trainer.as_ref().is_some_and(|t| t.echt)).count();
    let mit = (0..w.clubs.len()).filter(|&x| w.trainer_zwei_formationen(x).is_some()).count();
    out.push(format!("Vereine {} · echte Trainer {echt} · mit zwei Formationen {mit} · Pool {}", w.clubs.len(), w.trainer_pool.len()));
    out.push(format!("Echte FL27-Trainer übernommen: {} · freie echte Trainer {}", w.echte_trainer, w.trainer_frei.len()));
    let l = w.clubs[c.own].league;
    let fname = |f: &[(u8, u8, u8)]| crate::fl27::formation_name(f);
    for &k in &w.leagues[l].teams {
        if k == c.own { continue; }
        let cl = &w.clubs[k];
        let prinzip = cl.prinzip.as_ref().map(|x| crate::taktik9::IDEEN[x.1 as usize].to_string()).unwrap_or_default();
        let (h, z) = w.trainer_zwei_formationen(k).map(|(h, z)| (fname(h), fname(z))).unwrap_or_default();
        let d = w.lage_abstand(k, c.own);
        let gew = w.ki_aufstellung(k, c.own).map(|x| fname(&x.0)).unwrap_or_else(|| "–".into());
        let plan = w.ki_plan(k, d);
        out.push(format!("{:26} {:24} {:18} {:>8} / {:8} gegen uns: {:8} (Abstand {:+.1}, Ment. {}, Passweg {}, Linie {})", cl.name, cl.manager, prinzip, h, z, gew, d, plan.mentalitaet, plan.r("passweg"), plan.r("linie"))); // roh
        if let Some((t, q)) = w.trainer_taktik_von(k) { out.push(format!("    Profil {:9} Regler {:?} Ment. {} nach Gewinn {} Flanken {} Schalter {:?}{}", crate::trainertaktik::QUELLEN[q as usize], t.regler, t.mentalitaet, t.nach_gewinn, t.flanken, t.schalter, crate::trainertaktik::fifa_von(cl.trainer.as_ref().map_or(&cl.manager, |x| &x.name)).map_or(String::new(), |f| format!(" · FIFA {} {}", f.fifa, f.verein)))); } // roh
    }
    // AI against AI in the own league: how far the plans move the expected goals
    let t: Vec<usize> = w.leagues[l].teams.iter().copied().filter(|&x| x != c.own).collect();
    let (mut n, mut summe, mut max, mut zweit) = (0, 0.0f32, 0.0f32, 0);
    for &a in &t { for &b in &t { if a == b { continue; }
        let d = w.lage_abstand(a, b);
        // the coaches' plans in the match depth (spieltiefe.rs), adapted to the gap, against the same elevens without them
        let (xa, xb) = (w.ki_lineup_d(a, d).0, w.ki_lineup_d(b, -d).0);
        let (ea, eb) = (crate::spieltiefe::elf(&xa), crate::spieltiefe::elf(&xb));
        let (mit, ohne) = (w.tiefe_faktor_d([a, b], [&ea, &eb], true, d), w.tiefe_faktor_d([a, b], [&ea, &eb], false, d));
        let (fh, fa) = (mit[0] / ohne[0], mit[1] / ohne[1]);
        n += 2; summe += (fh - 1.0).abs() + (fa - 1.0).abs(); max = max.max((fh - 1.0).abs()).max((fa - 1.0).abs());
        if let (Some(x), Some((hf, _))) = (w.ki_aufstellung(a, b), w.trainer_zwei_formationen(a)) { if fname(&x.0) != fname(hf) { zweit += 1; } }
    } }
    out.push(format!("KI gegen KI ({} Paarungen): Trainerpläne verschieben die Tor-Erwartung im Schnitt ±{:.1} %, höchstens ±{:.1} %; Zweitformation in {zweit} von {} Spielen", n / 2, summe / n.max(1) as f32 * 100.0, max * 100.0, n / 2));
    Ok(out.join("\n")) // roh
}

#[cfg(test)]
mod tests {
    #[test]
    fn namen_ohne_akzente() { assert_eq!(ohne_akzente("Niko Kovač · Adi Hütter"), "niko kovac · adi hutter"); }
    #[test]
    fn trainer_haben_zwei_formationen_und_nehmen_sie_mit() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        if crate::pakete::datei("trainerbank.json").is_none() { eprintln!("ÜBERSPRUNGEN: Paket echte-trainer fehlt"); return; }
        let d = crate::fl27::sider().join("livecpk/_FL26-27-Def/common/etc/pesdb");
        if !crate::fl27::echte_welt(&d) { return; }
        let mut w = crate::world::World::from_pesdb(&d, 7).unwrap();
        w.trainer_ausstatten(None);
        w.trainer_formationen(&d);
        let mit: Vec<usize> = (0..w.clubs.len()).filter(|&c| w.clubs[c].trainer.as_ref().map_or(false, |t| t.formation.len() == 11)).collect();
        assert!(mit.len() > 100, "{} Vereine mit Trainerformation", mit.len());
        let c = mit[0];
        let t = w.clubs[c].trainer.clone().unwrap();
        assert_eq!(t.ausweich.len(), 11);
        assert!(crate::fl27::formation_name(&t.formation).split('-').map(|x| x.parse::<usize>().unwrap()).sum::<usize>() == 10, "{}", crate::fl27::formation_name(&t.formation));
        // he chooses between the two, over many matches both come up
        let namen: std::collections::HashSet<String> = (0..200).filter_map(|tag| w.formation_wahl(c, mit[1], tag)).map(|f| crate::fl27::formation_name(&f)).collect();
        assert!(!namen.is_empty() && namen.len() <= 2);
        // fired and hired elsewhere: the formations go along
        w.trainer_entlassen(c, 0);
        let i = w.trainer_pool.iter().position(|x| x.name == t.name).unwrap();
        let ziel = mit[2];
        w.trainer_verpflichten(ziel, i, 0);
        assert_eq!(w.clubs[ziel].trainer.as_ref().unwrap().formation, t.formation);
    }

    use super::*;

    #[test]
    fn namen_wie_im_original() {
        assert_eq!(norm("FC Bayern München"), "bayern munchen");
        assert_eq!(norm("Borussia Dortmund 09"), "borussia dortmund");
        assert!((ratio("abcd", "bcde") - 0.75).abs() < 1e-6, "difflib: 2·3/8");
        assert!(aehnlich("Genoa", "Genoa Calcio") >= SCHWELLE);
        assert_eq!(aehnlich("Real Sociedad", "Real Sociedad B"), 0.0);
        assert!((aehnlich("Ajax", "Ajax Cape Town") - 0.88).abs() < 1e-6, "wie im Original: Teilname zählt 0,88");
        assert!(aehnlich("Sunderland AFC", "Sunderland") >= SCHWELLE);
    }

    #[test]
    fn zuordnung_mit_handkorrektur() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        if crate::pakete::datei("trainerbank.json").is_none() { eprintln!("ÜBERSPRUNGEN: Paket echte-trainer fehlt"); return; }
        let namen = vec![(0, "Lille OSC".to_string()), (1, "Athletic Club".to_string()), (2, "RSC Anderlecht".to_string()), (3, "Phantasia United".to_string())];
        let zu = zuordnen(&namen);
        let b = bank();
        assert_eq!(b.trainer[zu[&0]].0, "LOSC Lille");
        assert_eq!(b.trainer[zu[&1]].0, "Athletic Bilbao");
        assert_eq!(b.trainer[zu[&2]].1.name, "Vítor Bruno");
        assert!(!zu.contains_key(&3));
    }

    #[test]
    fn echte_welt_bekommt_echte_trainer() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        if crate::pakete::datei("trainerbank.json").is_none() { eprintln!("ÜBERSPRUNGEN: Paket echte-trainer fehlt"); return; }
        let d = crate::fl27::sider().join("livecpk/_FL26-27-Def/common/etc/pesdb");
        if !crate::fl27::echte_welt(&d) { return; }
        let mut w = World::from_pesdb(&d, 7).unwrap();
        let own = w.clubs.iter().position(|c| c.id == 396).unwrap();
        w.trainer_ausstatten(Some(own));
        let mit = w.clubs.iter().filter(|c| c.trainer.is_some()).count();
        assert!(mit >= 150, "nur {mit} Vereine mit echtem Trainer");
        assert!(w.clubs[own].trainer.is_none(), "der eigene Verein bekommt keinen Bank-Trainer");
        assert!(!w.trainer_pool.is_empty());
        let namen: HashSet<&str> = w.clubs.iter().filter_map(|c| c.trainer.as_ref().map(|t| t.name.as_str())).collect();
        assert_eq!(namen.len(), mit, "jeder Bank-Trainer höchstens einmal");
        // fired and re-hired: the pool gets him back only after the lock
        let c = w.clubs.iter().position(|c| c.trainer.is_some()).unwrap();
        let name = w.clubs[c].manager.clone();
        w.trainer_entlassen(c, 100);
        assert!(w.trainer_pool.iter().any(|t| t.name == name && t.frei_ab == 100 + SPERRE_TAGE));
        let i = w.trainer_pool.iter().position(|t| t.name == name).unwrap();
        assert_ne!(w.trainer_kandidat(c, 100, |_| 0.0), Some(i), "gesperrt");
    }
}

impl crate::game::Career {
    /// The untouched FL27 world of this career (its "original" copy), else the world in use; None without a game world.
    pub fn pesdb_original(&self) -> Option<std::path::PathBuf> {
        if self.fl27_welt.is_empty() { return None; }
        let welt = self.welt();
        let o = self.karriere_dir().join("original").join(crate::fl27::welt_name(&welt)).join("common/etc/pesdb"); // roh
        if o.join("Team.bin").is_file() { return Some(o); } // roh
        let p = welt.join("common/etc/pesdb"); // roh
        p.join("Team.bin").is_file().then_some(p) // roh
    }
    /// Saves from before the real coaches (mysteini 26.12.): once, the coaches of the career's untouched FL27 world.
    pub fn echte_trainer(&mut self) {
        if self.world.echte_trainer { return; }
        let Some(p) = self.pesdb_original() else { return };
        match crate::pesdb::trainer_der_teams(&p) {
            Ok((namen, frei)) => { let own = self.own; let n = self.world.echte_trainer_setzen(&namen, frei, Some(own)); crate::fl27::log(&format!("Echte Trainer: {n} Namen aus {}", p.display())); } // roh
            Err(e) => crate::fl27::log(&format!("Echte Trainer nicht gelesen: {e}")), // roh
        }
    }
}
