//! Continental and world club competitions by daten/kontinental.toml: preliminary rounds, groups or a league phase per
//! region, knock-out rounds, clubs moving on into another competition. The places of each country are in
//! daten/ligaregeln.toml ([land.kontinental]). The rounds are saved with the cup (pokalregeln.rs Lauf::plan): a season
//! under way in an older save has none and ends in the old format (cups.rs), as do worlds with too few clubs.
use crate::cups::{Cup, KONTINENTAL};
use crate::ligaregeln::{rundenplan, tag_lesen, Ort};
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

/// One round in the file; see the head of daten/kontinental.toml.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Runde {
    pub phase: String,
    /// text key, with a number behind it where the text has one ("wb.runde.quali 2")
    pub name: String,
    pub art: String,
    pub tage: Vec<String>,
    pub region: bool,
    pub direkt: usize,
    pub je_region: BTreeMap<String, usize>,
    pub ziel: usize,
    pub paarung: String,
    pub tafel: Vec<String>,
    pub heim: String,
    pub ort: String,
    pub remis: String,
    pub gruppen: usize,
    pub spiele: usize,
    pub plaetze: usize,
    pub weiter: Vec<String>,
    pub beste: usize,
    pub verlierer: String,
}
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct Wettbewerb {
    kuerzel: String,
    titel: Vec<String>,
    /// only the winners of these competitions (Recopa, CAF Super Cup)
    teilnehmer: Vec<String>,
    mindestens: usize,
    regionen: BTreeMap<String, Vec<String>>,
    /// [first year, every n years], the year the season ends in
    jahre: Vec<i32>,
    /// places per confederation, at most `je_land` a country besides the winners (Club World Cup)
    quote: BTreeMap<String, usize>,
    je_land: usize,
    runde: Vec<Runde>,
}
fn daten() -> &'static [Wettbewerb] {
    #[derive(Deserialize)]
    struct Datei { wettbewerb: Vec<Wettbewerb> }
    static D: std::sync::OnceLock<Vec<Wettbewerb>> = std::sync::OnceLock::new();
    D.get_or_init(|| toml::from_str::<Datei>(include_str!("../daten/kontinental.toml")).unwrap_or_else(|e| panic!("daten/kontinental.toml: {e}")).wettbewerb) // roh
}
/// A club on its way through: how it came here (0 group winner or seeded, 1 runner-up, …) and its rank among those
/// (the lower the better), its group and region.
#[derive(Serialize, Deserialize, Default, Clone, Copy, Debug)]
pub struct Teil { pub club: usize, pub topf: u8, pub rang: i64, pub gruppe: u8, pub region: u8 }
/// The rounds of a running competition.
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Plan {
    pub kuerzel: String,
    pub runden: Vec<Runde>,
    /// names of the regions (text keys ui.region.<name>); empty: one field
    pub regionen: Vec<String>,
    /// clubs waiting for each round
    pub zugang: Vec<Vec<Teil>>,
    /// the round played or to come, and whether it is drawn
    pub runde: usize,
    pub laeuft: bool,
    /// the field of a drawn round: two neighbours a tie
    pub feld: Vec<Teil>,
    /// stage of every knock-out round drawn so far, and its name
    pub stufen: Vec<(u8, String)>,
}
/// The clubs of every competition of the coming season, by the round they enter.
pub(crate) type Felder = Vec<(usize, Vec<Vec<Teil>>)>;

fn text(name: &str) -> String {
    match name.split_once(' ') { Some((k, n)) => crate::tf!(k, n), None => crate::inhalt::t(name).to_string() }
}
/// A day of the season, a July day after matches late in the season as one of the season to come.
fn nach_juni(vorher: u32, tag: u32) -> u32 { if tag < crate::date::KARRIERE_START && vorher > 300 { tag + crate::date::SEASON_DAYS } else { tag } }
fn gruppenname(i: usize) -> String { crate::tf!("ui.cup.gruppe", ((b'A' + i as u8) as char).to_string()) }
impl Cup {
    pub fn plan(&self) -> Option<&Plan> { self.lauf.as_ref()?.plan.as_deref() }
    /// The name of a stage in this cup: the plan's own round name, else by the kind of cup (cups.rs stage_name).
    pub fn stufe_text(&self, st: u8) -> String {
        if self.kind == 4 { return crate::cups::stage_name(self.endrunden_stufe(st), 4); }
        if let Some(n) = self.runde_im_feld(st) { return n; }
        match self.plan() {
            Some(p) if st >= 10 => p.stufen.iter().find(|s| s.0 == st).map_or_else(|| crate::cups::stage_name(st, self.kind), |s| text(&s.1)),
            Some(p) if !p.runden.iter().any(|r| r.art == crate::id("liga")) => crate::tf!("ui.cups.gruppe_spieltag", st + 1),
            _ => crate::cups::stage_name(st, self.kind),
        }
    }
    /// A round before the group stage or league phase: a qualifier, no part of the final bracket.
    pub fn vor_gruppen(&self, st: u8) -> bool {
        let Some(p) = self.plan() else {
            // a national cup: a knock-out round played before its group stage
            let tag = |ok: &dyn Fn(u8) -> bool| self.fx.iter().filter(|x| ok(x.stage)).map(|x| x.f.day).min();
            return st >= 20 && self.hat_gruppen() && tag(&|s| s < 10).is_none_or(|g| tag(&|s| s == st).is_some_and(|d| d < g));
        };
        let Some(g) = p.runden.iter().position(|r| r.art != crate::id("ko")) else { return false };
        p.stufen.iter().any(|s| s.0 == st && p.runden[..g].iter().any(|r| r.name == s.1))
    }
    /// The round played or to come of a planned competition.
    pub fn runde_jetzt(&self) -> String { self.plan().and_then(|p| p.runden.get(p.runde)).map_or(String::new(), |r| text(&r.name)) }
    /// The name of a stage in a cup whose rules name the ties (Russia's two paths).
    pub fn runde_im_feld(&self, st: u8) -> Option<String> {
        let l = self.lauf.as_ref().filter(|l| l.plan.is_none() && l.runden.iter().any(|r| !r.feld.is_empty()))?;
        let k = l.paare.iter().position(|p| st >= 20 && p.0 == st)?;
        Some(text(&l.runden[k].name))
    }
    pub fn hat_gruppen(&self) -> bool { self.lauf.as_ref().is_some_and(|l| l.runden.iter().any(|r| r.gruppen > 0)) }
    /// Tables of a cup's group stage or league phase: title, clubs, places going on (straight, in between).
    pub fn gruppen_tabellen(&self) -> Vec<(String, Vec<usize>, usize, usize)> {
        let Some(l) = &self.lauf else { return vec![] };
        let Some(p) = self.plan() else {
            // national and league cups (daten/pokalregeln.toml), as pokalregeln.rs gruppen_weiter lets them through
            let Some(r) = l.runden.iter().find(|r| r.gruppen > 0) else { return vec![] };
            let (mut a, n) = (if r.weiter > 0 { r.weiter } else { 2 }, l.gruppen.len());
            let mut b = (r.beste || r.weiter == 0 && !(2 * n).is_power_of_two()) as usize;
            if r.direkt > 0 { (a, b) = (r.direkt, a.saturating_sub(r.direkt)); }
            return l.gruppen.iter().enumerate().map(|(i, g)| (if n == 1 { crate::inhalt::t("ui.pages.ligaphase").to_string() } else { gruppenname(i) }, g.clone(), a, b)).collect();
        };
        let Some(r) = p.runden.iter().find(|r| r.art != crate::id("ko")) else { return vec![] };
        let (a, b) = if r.art == crate::id("liga") { (r.plaetze, 0) } else {
            let gleich = r.weiter.iter().take_while(|w| Some(*w) == r.weiter.first()).count();
            (gleich, r.weiter.len() - gleich + (r.beste > 0) as usize)
        };
        l.gruppen.iter().enumerate().map(|(i, g)| {
            let name = if r.art == crate::id("liga") { p.regionen.get(i).map_or(crate::inhalt::t("ui.pages.ligaphase").to_string(), |n| crate::inhalt::t(&format!("ui.region.{n}")).to_string()) } else { gruppenname(i) };
            (name, g.clone(), a, b)
        }).collect()
    }
}

/// Cuts the clubs named for a round to `soll` and returns those left out: the title holders stay first, then the national
/// champions, then the strongest.
fn kuerzen(v: &mut Vec<Teil>, soll: usize, titel: &HashSet<usize>, meister: &HashSet<usize>) -> Vec<Teil> {
    v.sort_by_key(|t| (!titel.contains(&t.club), !meister.contains(&t.club), t.rang));
    v.split_off(soll.min(v.len()))
}
/// `spiele` rounds in which everybody meets somebody new of another country, home and away in turn as evenly as can be.
fn liga_losen(rng: &mut Rng, clubs: &[usize], spiele: usize, sperre: &dyn Fn(usize, usize) -> bool) -> Vec<(usize, usize, usize)> {
    let n = clubs.len();
    fn paaren(frei: &mut Vec<usize>, ok: &dyn Fn(usize, usize) -> bool, out: &mut Vec<(usize, usize)>, rng: &mut Rng) -> bool {
        // the one with the fewest opponents left first
        let Some(&a) = frei.iter().min_by_key(|&&a| frei.iter().filter(|&&b| b != a && ok(a, b)).count()) else { return true };
        let mut geg: Vec<usize> = frei.iter().copied().filter(|&b| b != a && ok(a, b)).collect();
        for i in (1..geg.len()).rev() { geg.swap(i, (rng.next() % (i as u64 + 1)) as usize); }
        for b in geg.into_iter().take(3) {
            let rest = frei.clone();
            frei.retain(|&x| x != a && x != b);
            out.push((a, b));
            if paaren(frei, ok, out, rng) { return true; }
            out.pop();
            *frei = rest;
        }
        false
    }
    let mut kanten: Vec<(usize, usize, usize)> = vec![];
    for versuch in 0..400 {
        kanten.clear();
        let mut war: HashSet<(usize, usize)> = HashSet::new();
        for rd in 0..spiele {
            let mut out = vec![];
            // shortcut: a field with one dominant country meets it too after 200 failed draws; real fields never need it
            let ok = |a: usize, b: usize| !war.contains(&(a.min(b), a.max(b))) && (versuch >= 200 || !sperre(clubs[a], clubs[b]));
            if !paaren(&mut (0..n).collect(), &ok, &mut out, rng) { break; }
            for (a, b) in out { war.insert((a.min(b), a.max(b))); kanten.push((rd, a, b)); }
        }
        if kanten.len() == spiele * n / 2 { break; }
    }
    // closed walks through all matches: every club comes in as often as it goes out, so half its matches are at home
    let mut offen = vec![true; kanten.len()];
    let mut plan = vec![];
    for start in 0..n {
        let mut hier = start;
        while let Some(i) = (0..kanten.len()).find(|&i| offen[i] && (kanten[i].1 == hier || kanten[i].2 == hier)) {
            offen[i] = false;
            let da = if kanten[i].1 == hier { kanten[i].2 } else { kanten[i].1 };
            plan.push((kanten[i].0, clubs[hier], clubs[da]));
            hier = da;
        }
    }
    plan
}

impl World {
    fn land_kuerzel(&self, c: usize) -> &str { self.regel_land(self.clubs[c].league).map_or("", |l| l.code.as_str()) }
    fn teil(&self, club: usize, w: &Wettbewerb) -> Teil {
        let land = self.land_kuerzel(club);
        Teil { club, topf: 0, rang: 1_000_000 - (self.clubs[club].level * 1000.0) as i64, gruppe: 255, region: w.regionen.values().position(|v| v.iter().any(|c| c == land)).unwrap_or(0) as u8 }
    }
    /// Who plays in the continental cups of the new season; call it before last season's cups are cleared.
    /// `alt`: competitions this world has too few clubs for, with their clubs for the old format.
    pub(crate) fn kontinental_felder(&self, pokalsieger: &HashMap<String, usize>) -> (Felder, Vec<(usize, Vec<usize>)>) {
        let (mut out, mut alt): (Felder, Vec<(usize, Vec<usize>)>) = (vec![], vec![]);
        let sieger: HashMap<&str, usize> = KONTINENTAL.iter().filter_map(|k| Some((k.2, self.cups.iter().find(|c| c.key == k.1)?.winner?))).collect();
        // last season's table of every top league (the first season: by strength); a country with two takes the stronger
        let staerke = |l: usize| self.leagues[l].teams.iter().map(|&t| self.clubs[t].level).sum::<f32>() / self.leagues[l].teams.len().max(1) as f32;
        let mut ligen: Vec<(usize, &crate::ligaregeln::Land)> = vec![];
        for l in (0..self.leagues.len()).filter(|&l| self.stufe_von(l) == 1 && !self.leagues[l].teams.is_empty()) {
            let Some(land) = self.regel_land(l) else { continue };
            match ligen.iter_mut().find(|x| x.1.code == land.code) { Some(x) => if staerke(l) > staerke(x.0) { x.0 = l; }, None => ligen.push((l, land)) }
        }
        let rang: Vec<Vec<usize>> = ligen.iter().map(|&(l, _)| {
            let a = self.archiv.iter().filter(|a| a.liga == l).max_by_key(|a| a.season);
            let mut v: Vec<usize> = a.map(|a| a.tabelle.iter().map(|r| r.club).collect()).unwrap_or_else(|| { let mut t = self.leagues[l].teams.clone(); t.sort_by(|a, b| self.clubs[*b].level.total_cmp(&self.clubs[*a].level)); t });
            v.retain(|&c| self.erste_von(c).is_none() && self.clubs[c].league == l);
            v
        }).collect();
        let mut taken: HashSet<usize> = HashSet::new();
        for (k, name) in KONTINENTAL.iter().enumerate() {
            let Some(w) = daten().iter().find(|w| w.kuerzel == name.2) else { continue };
            let jahr = crate::date::START_YEAR + self.season as i32 + 1;
            if let [ab, alle] = w.jahre[..] { if jahr < ab || (jahr - ab) % alle.max(1) != 0 { continue; } }
            let mut start: Vec<Vec<Teil>> = vec![vec![]; w.runde.len()];
            if !w.teilnehmer.is_empty() {
                let v: Vec<Teil> = w.teilnehmer.iter().filter_map(|x| sieger.get(x.as_str())).enumerate().map(|(i, &c)| Teil { rang: i as i64, ..self.teil(c, w) }).collect();
                if v.len() == w.teilnehmer.len() { start[0] = v; out.push((k, start)); }
                continue;
            }
            if !w.quote.is_empty() {
                let v = self.weltfeld(w, jahr, &ligen, &rang);
                if v.len() == w.quote.values().sum::<usize>() { start[0] = v; out.push((k, start)); }
                continue;
            }
            // last season's winners first, then the places of the countries in the file's order
            let haupt = w.runde.iter().position(|r| r.art != crate::id("ko")).unwrap_or(0);
            let phase = |p: &str| w.runde.iter().position(|r| r.phase == p).unwrap_or(haupt);
            let mut titel: HashSet<usize> = HashSet::new();
            for x in &w.titel {
                let Some((wer, p)) = x.split_once('>') else { continue };
                if let Some(&c) = sieger.get(wer) { if taken.insert(c) { titel.insert(c); start[phase(p)].push(self.teil(c, w)); } }
            }
            let mut mit_platz: HashSet<&str> = HashSet::new();
            let mut meister: HashSet<usize> = HashSet::new();
            for (i, &(l, land)) in ligen.iter().enumerate().filter(|x| x.1.1.verband == name.3) {
                let a = self.archiv.iter().filter(|a| a.liga == l).max_by_key(|a| a.season);
                let pokal = pokalsieger.get(&self.leagues[l].land).copied().filter(|c| self.erste_von(*c).is_none());
                for p in land.kontinental.iter().flat_map(|k| &k.plaetze).filter(|p| p.wettbewerb == name.2) {
                    mit_platz.insert(&land.code);
                    for o in &p.plaetze {
                        let wunsch = match o {
                            Ort::Platz(n) => rang[i].get(n.wrapping_sub(1)).copied(),
                            // winner or runner-up of the season's first or second tournament
                            Ort::Pokal(s) => match s.split_at(s.len().saturating_sub(1)) {
                                ("meister" | "zweiter", nr) => a.and_then(|a| a.turniere.get(nr.parse::<usize>().ok()?.checked_sub(1)?)).and_then(|t| if s.starts_with('m') { t.meister } else { t.zweiter }).filter(|&c| self.clubs[c].league == l), // roh
                                _ => pokal,
                            },
                        };
                        let c = wunsch.filter(|c| !taken.contains(c)).or_else(|| rang[i].iter().copied().find(|c| !taken.contains(c)));
                        let titelplatz = match o { Ort::Platz(n) => *n == 1, Ort::Pokal(s) => s.starts_with(crate::id("meister")) };
                        if let Some(c) = c.filter(|_| titelplatz && c == wunsch) { meister.insert(c); }
                        if let Some(c) = c { taken.insert(c); start[phase(&p.phase)].push(self.teil(c, w)); }
                    }
                }
            }
            // every round gets the number of clubs its format needs
            let mut rest: Vec<(bool, usize, i64, usize)> = ligen.iter().enumerate().filter(|x| x.1.1.verband == name.3).flat_map(|(i, x)| rang[i].iter().enumerate().map(move |(p, &c)| (x.1, p, c))).map(|(land, p, c)| (!mit_platz.contains(land.code.as_str()), p, -(self.clubs[c].level * 1000.0) as i64, c)).collect();
            rest.sort_unstable();
            let regionen = w.regionen.len().max(1);
            let mut voll = true;
            for (r, s) in w.runde.iter().zip(start.iter_mut()) {
                if r.direkt == 0 && r.je_region.is_empty() { continue; }
                let mut neu: Vec<Teil> = vec![];
                for g in 0..if r.region { regionen } else { 1 } {
                    let soll = w.regionen.keys().nth(g).and_then(|n| r.je_region.get(n)).copied().unwrap_or(r.direkt);
                    let dabei = |t: &Teil| !r.region || t.region as usize == g;
                    let mut v: Vec<Teil> = s.iter().copied().filter(dabei).collect();
                    for t in kuerzen(&mut v, soll, &titel, &meister) { taken.remove(&t.club); }
                    for x in &rest { if v.len() < soll && !taken.contains(&x.3) { let t = self.teil(x.3, w); if dabei(&t) && (!r.region || self.in_region(w, x.3)) { taken.insert(x.3); v.push(t); } } }
                    voll &= v.len() == soll;
                    neu.extend(v);
                }
                *s = neu;
            }
            let alle: Vec<usize> = start.iter().rev().flatten().map(|t| t.club).collect();
            if voll && alle.len() >= w.mindestens { out.push((k, start)); } else if k < 5 { alt.push((k, alle)); } // the five of the old format
        }
        (out, alt)
    }
    fn in_region(&self, w: &Wettbewerb, c: usize) -> bool { let land = self.land_kuerzel(c); w.regionen.values().flatten().any(|x| x == land) }
    /// The Club World Cup's clubs: the winners of the first competition of every confederation in the four years before,
    /// then its best clubs, at most `je_land` a country. shortcut: "best" is the UEFA club coefficient and elsewhere the
    /// strength today; the FIFA club ranking is not kept.
    fn weltfeld(&self, w: &Wettbewerb, jahr: i32, ligen: &[(usize, &crate::ligaregeln::Land)], rang: &[Vec<usize>]) -> Vec<Teil> {
        let mut out: Vec<Teil> = vec![];
        for (v, &n) in &w.quote {
            let mut da: Vec<usize> = vec![];
            let name = if v == crate::id("UEFA") { crate::cups::EURO[0].0 } else { KONTINENTAL.iter().find(|k| k.3 == v).map_or("", |k| k.0) };
            for t in self.titles.iter().rev().filter(|t| t.comp == name && (jahr - 4..jahr).contains(&(crate::date::START_YEAR + t.season as i32 + 1))) { if da.len() < n && !da.contains(&t.club) { da.push(t.club); } }
            let koeff = |c: usize| self.club_coef.iter().filter(|x| x.0 == c && x.1 + 4 >= self.season).map(|x| x.2).sum::<f32>();
            let mut kand: Vec<usize> = ligen.iter().zip(rang).filter(|x| x.0.1.verband == *v).flat_map(|x| x.1.iter().copied()).collect();
            kand.sort_by(|a, b| koeff(*b).total_cmp(&koeff(*a)).then(self.clubs[*b].level.total_cmp(&self.clubs[*a].level)));
            for c in kand { if da.len() < n && !da.contains(&c) && da.iter().filter(|&&d| self.land_kuerzel(d) == self.land_kuerzel(c)).count() < w.je_land.max(1) { da.push(c); } }
            out.extend(da.into_iter().map(|c| self.teil(c, w)));
        }
        out
    }
    /// The competitions of a new season are set up; their first rounds are drawn.
    pub(crate) fn kontinental_starten(&mut self, felder: Felder) {
        for (k, zugang) in felder {
            let Some(w) = daten().iter().find(|w| w.kuerzel == KONTINENTAL[k].2) else { continue };
            let teams = zugang.iter().flatten().map(|t| t.club).collect();
            let plan = Plan { kuerzel: w.kuerzel.clone(), runden: w.runde.clone(), regionen: w.regionen.keys().cloned().collect(), zugang, ..Default::default() };
            let lauf = crate::pokalregeln::Lauf { plan: Some(Box::new(plan)), ..Default::default() };
            self.cups.push(Cup { name: KONTINENTAL[k].0.into(), key: KONTINENTAL[k].1.into(), kind: 0, country: String::new(), teams, fx: vec![], stage: 20, alive: vec![], winner: None, days: vec![], lauf: Some(Box::new(lauf)) });
        }
        self.kontinental_weiter();
    }
    fn plan_mut(&mut self, ci: usize) -> &mut Plan { self.cups[ci].lauf.as_mut().unwrap().plan.as_mut().unwrap() }
    /// Finished rounds send their clubs on, rounds whose clubs are known are drawn.
    pub(crate) fn kontinental_weiter(&mut self) {
        loop {
            let mut neu = false;
            for ci in 0..self.cups.len() {
                let c = &self.cups[ci];
                let Some(p) = c.plan() else { continue };
                if c.winner.is_some() || p.runde >= p.runden.len() { continue; }
                if p.laeuft {
                    if c.fx.iter().any(|x| x.f.hg < 0) { continue; }
                    self.plan_aufloesen(ci);
                } else {
                    // clubs still to come from a round of another competition
                    let ziel = format!("{}:{}", p.kuerzel, p.runden[p.runde].phase);
                    if self.cups.iter().filter(|x| x.winner.is_none()).filter_map(|x| x.plan()).any(|q| q.runden.iter().skip(q.runde).any(|r| r.verlierer == ziel || r.weiter.contains(&ziel))) { continue; }
                    self.plan_ziehen(ci);
                }
                neu = true;
            }
            if !neu { break; }
        }
    }
    /// A club goes on to a round of this competition or, "competition:phase", of another one.
    fn plan_senden(&mut self, ci: usize, ziel: &str, t: Teil) {
        let (wo, phase) = match ziel.split_once(':') { Some((k, p)) => (self.cups.iter().position(|c| c.plan().is_some_and(|x| x.kuerzel == k)), p), None => (Some(ci), ziel) };
        let Some(zi) = wo else { return };
        let Some(k) = self.cups[zi].plan().unwrap().runden.iter().position(|r| r.phase == phase) else { return };
        self.plan_mut(zi).zugang[k].push(t);
        if !self.cups[zi].teams.contains(&t.club) { self.cups[zi].teams.push(t.club); }
    }
    /// Draws the round to come.
    fn plan_ziehen(&mut self, ci: usize) {
        let p = self.cups[ci].plan().unwrap();
        let (k, r) = (p.runde, p.runden[p.runde].clone());
        let (letzte, welt) = (k + 1 == p.runden.len(), !daten().iter().find(|w| w.kuerzel == p.kuerzel).is_none_or(|w| w.quote.is_empty()));
        let regionen = p.regionen.len().max(1);
        let mut feld = p.zugang[k].clone();
        let folge = if r.weiter.is_empty() { p.runden.get(k + 1).map(|r| r.phase.clone()) } else { r.weiter.first().cloned() }.unwrap_or_default();
        self.plan_mut(ci).laeuft = true;
        let frueh = self.cups[ci].fx.iter().map(|x| x.f.day + 3).max().unwrap_or(0).max(self.day % crate::date::SEASON_DAYS * self.cups[ci].fx.len().min(1) as u32 + 1);
        // a round of July after one of June: its days go on after 30 June (cups.rs ueber_wechsel)
        let tag = |j: usize| r.tage.get(j).or(r.tage.last()).and_then(|t| tag_lesen(t)).map_or(0, |t| nach_juni(frueh, t)).max(frueh + 3 * j as u32);
        let mut busy = self.busy_days();
        let teile: Vec<Vec<Teil>> = if r.region { (0..regionen).map(|g| feld.iter().copied().filter(|t| t.region as usize == g).collect()).collect() } else { vec![feld.clone()] };
        let neutral = r.ort == crate::id("neutral");
        let sperre = |w: &World, a: usize, b: usize| { let v = |c: usize| w.regel_land(w.clubs[c].league).map(|l| l.verband.clone()).unwrap_or_default(); if welt { v(a) == v(b) && v(a) != crate::id("UEFA") || w.land_kuerzel(a) == w.land_kuerzel(b) } else { w.land_kuerzel(a) == w.land_kuerzel(b) } };
        if r.art != crate::id("ko") {
            let mut gruppen: Vec<Vec<usize>> = vec![];
            let mut spiele: Vec<(usize, usize, usize)> = vec![];
            for mut v in teile {
                v.sort_by_key(|t| (t.topf, t.rang));
                let clubs: Vec<usize> = v.iter().map(|t| t.club).collect();
                if r.art == crate::id("liga") {
                    let mut rng = Rng(self.rng.next());
                    spiele.extend(liga_losen(&mut rng, &clubs, r.spiele, &|a, b| sperre(self, a, b)));
                    gruppen.push(clubs);
                    continue;
                }
                let n = if r.je_region.is_empty() { r.gruppen.max(1) } else { clubs.len() / 4 };
                // pots by rank, one of each into every group; the draw with the fewest clubs of one country together
                let mut best: (usize, Vec<Vec<usize>>) = (usize::MAX, vec![]);
                for _ in 0..200 {
                    let mut g: Vec<Vec<usize>> = vec![vec![]; n];
                    let mut streit = 0;
                    for topf in clubs.chunks(n) {
                        let mut t = topf.to_vec();
                        self.shuffle_pub(&mut t);
                        let mut frei: Vec<usize> = (0..n).collect();
                        for c in t {
                            let i = frei.iter().position(|&i| !g[i].iter().any(|&x| sperre(self, x, c))).unwrap_or_else(|| { streit += 1; 0 });
                            g[frei.remove(i)].push(c);
                        }
                    }
                    if streit < best.0 { best = (streit, g); }
                    if streit == 0 { break; }
                }
                for g in &best.1 { spiele.extend(rundenplan(g, r.spiele)); }
                gruppen.extend(best.1);
            }
            self.cups[ci].stage = 0;
            self.cups[ci].lauf.as_mut().unwrap().gruppen = gruppen;
            for (rd, h, a) in spiele { self.add_fx(ci, &mut busy, h, a, tag(rd), rd as u8, 0, neutral); }
            return;
        }
        let zwei = r.tage.len() > 1;
        if r.heim == crate::id("bilanz") { for t in feld.iter_mut() { (t.topf, t.rang) = (0, self.bilanz(ci, t.club)); } }
        let mut paare: Vec<(Teil, Teil)> = vec![];
        for mut v in if r.region { teile } else { vec![feld] } {
            if r.paarung != crate::id("baum") { v.sort_by_key(|t| (t.topf, t.rang)); }
            let ziel = if r.ziel > 0 { r.ziel } else { v.len().div_ceil(2) };
            v.truncate(2 * ziel);
            let frei: Vec<Teil> = v.drain(..v.len() - 2 * (v.len() - ziel.min(v.len()))).collect();
            for t in frei { if letzte { return self.cup_won(ci, t.club); } self.plan_senden(ci, &folge, t); }
            let h = v.len() / 2;
            match r.paarung.as_str() {
                "baum" => paare.extend(v.chunks(2).map(|p| (p[0], p[1]))),
                "tabelle" => paare.extend(crate::turniere::setzbaum(v.len()).chunks(2).filter(|p| p[0].max(p[1]) < v.len()).map(|p| (v[p[0]], v[p[1]]))),
                "toepfe" => {
                    let mut unten = v.split_off(h);
                    for _ in 0..100 { self.shuffle_pub(&mut unten); if v.iter().zip(&unten).all(|(a, b)| a.gruppe == 255 || a.gruppe != b.gruppe) { break; } }
                    let mut p: Vec<(Teil, Teil)> = v.into_iter().zip(unten).collect();
                    self.shuffle_pub(&mut p);
                    paare.extend(p);
                }
                // the best of either region in different halves, so they can only meet in the final
                "regionen" if h > 0 => { // roh
                    let (mut a, mut b): (Vec<Teil>, Vec<Teil>) = v.into_iter().partition(|t| t.region == 0);
                    if a.len() != b.len() { a.append(&mut b); b = a.split_off(h); }
                    self.shuffle_pub(&mut a[1..]);
                    let erster = b.remove(0);
                    self.shuffle_pub(&mut b);
                    b.insert((b.len() + 1) / 2, erster);
                    paare.extend(a.into_iter().zip(b));
                }
                "land" => {
                    let mut l: BTreeMap<String, Vec<Teil>> = BTreeMap::new();
                    for t in v { l.entry(self.land_kuerzel(t.club).to_string()).or_default().push(t); }
                    let mut rest = vec![];
                    for mut x in l.into_values() { self.shuffle_pub(&mut x); if x.len() % 2 == 1 { rest.extend(x.pop()); } paare.extend(x.chunks(2).map(|p| (p[0], p[1]))); }
                    paare.extend(rest.chunks(2).map(|p| (p[0], p[1])));
                }
                // "1A2B": winner of group A against the runner-up of B
                "gruppen" => for x in &r.tafel {
                    let b = x.as_bytes();
                    let f = |i: usize| v.iter().copied().find(|t| t.topf == b[i] - b'1' && t.gruppe == b[i + 1] - b'A');
                    if let (Some(a), Some(b)) = (f(0), f(2)) { paare.push((a, b)); }
                },
                _ => { self.shuffle_pub(&mut v); paare.extend(v.chunks(2).map(|p| (p[0], p[1]))); }
            }
        }
        // stages as in the other cups: 34 the final, 33 two-legged semi-finals, else counted on from 20
        let stage = if letzte { 34 } else if zwei && k + 2 == self.cups[ci].plan().unwrap().runden.len() { 33 } else { 20 + k as u8 };
        self.cups[ci].stage = stage;
        self.cups[ci].alive = vec![];
        let remis = match r.remis.as_str() { "elfmeter" => 3, "auswaerts" => 4, "auswaerts_elfmeter" => 5, _ => 0 }; // roh
        for (a, b) in &paare {
            let (a, b) = if (a.topf, a.rang) <= (b.topf, b.rang) { (a.club, b.club) } else { (b.club, a.club) };
            if zwei { self.add_fx(ci, &mut busy, b, a, tag(0), stage, 1, false); self.add_fx(ci, &mut busy, a, b, tag(1), stage, 2, false); } else { self.add_fx(ci, &mut busy, a, b, tag(0), stage, 0, neutral); }
            if let Some(x) = self.cups[ci].fx.last_mut() { x.remis = remis; }
        }
        let p = self.plan_mut(ci);
        p.stufen.push((stage, r.name));
        p.feld = paare.into_iter().flat_map(|(a, b)| [a, b]).collect();
    }
    /// Record of a club in the ties since the first knock-out round, as a rank (the lower the better).
    fn bilanz(&self, ci: usize, c: usize) -> i64 {
        let erste = self.cups[ci].fx.iter().map(|x| x.stage).min().unwrap_or(0);
        self.cups[ci].fx.iter().filter(|x| x.stage > erste && x.f.hg >= 0 && (x.f.h == c || x.f.a == c)).map(|x| {
            let (g, e) = if x.f.h == c { (x.f.hg as i64, x.f.ag as i64) } else { (x.f.ag as i64, x.f.hg as i64) };
            -(if g > e { 3 } else { (g == e) as i64 } * 1_000_000 + (g - e) * 1000 + g)
        }).sum()
    }
    /// The round is played: groups and ties send their clubs on, the last tie has the winner.
    fn plan_aufloesen(&mut self, ci: usize) {
        let p = self.cups[ci].plan().unwrap();
        let (k, r) = (p.runde, p.runden[p.runde].clone());
        let folge = r.weiter.first().cloned().or_else(|| p.runden.get(k + 1).map(|r| r.phase.clone())).unwrap_or_default();
        let (feld, zugang) = (p.feld.clone(), p.zugang[k].clone());
        if r.art != crate::id("ko") {
            let tab = self.cup_table(ci);
            let region = |c: usize| zugang.iter().find(|t| t.club == c).map_or(0, |t| t.region);
            let gruppen = self.cups[ci].lauf.as_ref().unwrap().gruppen.clone();
            let mut naechste: Vec<Teil> = vec![];
            let mut je: BTreeMap<u8, usize> = BTreeMap::new();
            for (gi, g) in gruppen.iter().enumerate() {
                for (i, x) in tab.iter().filter(|x| g.contains(&x.club)).enumerate() {
                    let liga = r.art == crate::id("liga");
                    let wert = -(x.pts as i64 * 1_000_000 + (x.gf - x.ga) as i64 * 1000 + x.gf as i64);
                    let t = Teil { club: x.club, topf: if liga { 0 } else { i as u8 }, rang: if liga { i as i64 } else { wert }, gruppe: if liga { 255 } else { gi as u8 }, region: region(x.club) };
                    let ziel = if liga { (i < r.plaetze).then_some(&folge) } else { r.weiter.get(i) };
                    if let Some(z) = ziel { if *z == folge { *je.entry(t.region).or_default() += 1; } self.plan_senden(ci, z, t); } else if !liga && i == r.weiter.len() { naechste.push(t); }
                }
            }
            naechste.sort_by_key(|t| t.rang);
            for t in naechste { let n = je.entry(t.region).or_default(); if *n < r.beste { *n += 1; self.plan_senden(ci, &folge, t); } }
        } else {
            let st = self.cups[ci].stage;
            for p in feld.chunks(2) {
                let w = self.winner_of(ci, st, p[0].club, p[1].club);
                let (s, v) = if p[0].club == w { (p[0], p[1]) } else { (p[1], p[0]) };
                if k + 1 == self.cups[ci].plan().unwrap().runden.len() { return self.cup_won(ci, w); }
                self.plan_senden(ci, &folge, s);
                if !r.verlierer.is_empty() { self.plan_senden(ci, &r.verlierer, v); }
            }
        }
        let p = self.plan_mut(ci);
        (p.runde, p.laeuft) = (k + 1, false);
        p.feld.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tag_spielen(w: &mut World, day: u32) {
        w.day = day;
        // only the cups matter: league results by the clubs' numbers
        for l in w.leagues.iter_mut() { for f in l.fixtures.iter_mut().filter(|f| f.day == day && f.hg < 0) { (f.hg, f.ag) = (((f.h + day as usize) % 3) as i8, ((f.a * 3 + day as usize) % 3) as i8); } }
        for ci in 0..w.cups.len() { for fi in 0..w.cups[ci].fx.len() {
            let x = w.cups[ci].fx[fi].clone();
            if x.f.day != day || x.f.hg >= 0 { continue; }
            let (hg, ag) = (w.rng.poisson(1.4) as u8, w.rng.poisson(1.1) as u8);
            w.finish_cup_match(ci, fi, &mut MatchResult { h: x.f.h, a: x.f.a, hg, ag, ..Default::default() });
        } }
        w.quali_tag(day);
        w.endrunden_pruefen();
        w.cup_progress();
    }
    fn cup<'a>(w: &'a World, k: &str) -> Option<&'a Cup> { w.cups.iter().find(|c| c.plan().is_some_and(|p| p.kuerzel == k)) }
    #[test]
    fn datei_stimmt() {
        let namen: HashSet<&str> = KONTINENTAL.iter().map(|k| k.2).collect();
        for w in daten() {
            assert!(namen.contains(w.kuerzel.as_str()), "{}", w.kuerzel);
            for r in &w.runde {
                assert!(["ko", "gruppen", "liga"].contains(&r.art.as_str()) && ["", "baum", "tabelle", "toepfe", "regionen", "land", "gruppen"].contains(&r.paarung.as_str()), "{} {}", w.kuerzel, r.phase); // roh
                assert!(["", "elfmeter", "auswaerts", "auswaerts_elfmeter"].contains(&r.remis.as_str()) && ["", "neutral"].contains(&r.ort.as_str()), "{} {}", w.kuerzel, r.phase); // roh
                assert!(!r.tage.is_empty() && r.tage.iter().all(|t| tag_lesen(t).is_some()) && !text(&r.name).contains("wb."), "{} {}", w.kuerzel, r.phase);
                for z in r.weiter.iter().chain(Some(&r.verlierer).filter(|v| !v.is_empty())) {
                    let (k, p) = z.split_once(':').unwrap_or((&w.kuerzel, z));
                    assert!(daten().iter().any(|x| x.kuerzel == k && x.runde.iter().any(|r| r.phase == p)), "{z}");
                }
            }
            let direkt: usize = w.runde.iter().map(|r| r.je_region.values().sum::<usize>().max(r.direkt * if r.region { w.regionen.len() } else { 1 })).sum();
            assert!(w.runde.iter().any(|r| r.direkt == 0 && r.ziel > 0) || direkt >= w.mindestens, "{}: {direkt} places, {} needed", w.kuerzel, w.mindestens);
            let mut zuletzt = 0;
            for t in w.runde.iter().flat_map(|r| &r.tage) { let t = nach_juni(zuletzt, tag_lesen(t).unwrap()); assert!(t > zuletzt || zuletzt == 0, "{}: rounds in order", w.kuerzel); zuletzt = t; }
        }
        // every place of a country leads to a round of its competition
        for land in &crate::ligaregeln::eingebaut().land { for p in land.kontinental.iter().flat_map(|k| &k.plaetze) { if let Some(w) = daten().iter().find(|w| w.kuerzel == p.wettbewerb) {
            assert!(w.runde.iter().any(|r| r.phase == p.phase), "{} {}: {}", land.code, p.wettbewerb, p.phase);
            assert!(w.regionen.is_empty() || w.regionen.values().any(|v| v.contains(&land.code)), "{} {}: no region", land.code, p.wettbewerb);
        } } }
    }
    /// Eight opponents each, all different and from other countries, four matches at home, one a day.
    #[test]
    fn ligaphase_der_asiatischen_elite() {
        let clubs: Vec<usize> = (100..116).collect();
        let land = |c: usize| [0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 3, 3, 4, 5][c - 100];
        for seed in 1..40 {
            let v = liga_losen(&mut Rng(seed * 7919), &clubs, 8, &|a, b| land(a) == land(b));
            assert_eq!(v.len(), 64);
            for &c in &clubs {
                let m: Vec<_> = v.iter().filter(|x| x.1 == c || x.2 == c).collect();
                assert_eq!((m.len(), m.iter().filter(|x| x.1 == c).count()), (8, 4));
                assert_eq!(m.iter().map(|x| x.0).collect::<HashSet<_>>().len(), 8);
                assert_eq!(m.iter().map(|x| x.1 + x.2 - c).collect::<HashSet<_>>().len(), 8);
                assert!(m.iter().all(|x| land(x.1) != land(x.2)));
            }
        }
    }
    /// Away goals: they count after 90 minutes, not after extra time; without extra time straight to penalties.
    #[test]
    fn auswaertstore() {
        let mut w = testwelt(4);
        w.cups.clear();
        let x = |h, a, hg, ag, leg, remis| crate::cups::CupFx { f: Fixture { day: leg as u32, h, a, hg, ag, zeit: 0 }, stage: 21, leg, neutral: false, pens: None, et: false, remis };
        for (remis, erstes, zweites, weiter, elfer) in [(4, (1, 0), (2, 1), Some(1), false), (4, (2, 1), (1, 0), Some(0), false), (5, (1, 1), (0, 0), Some(0), false), (5, (1, 0), (1, 0), None, true), (0, (2, 1), (1, 0), None, false)] {
            w.cups = vec![Cup { name: "x".into(), key: "x".into(), kind: 0, country: String::new(), teams: vec![0, 1], fx: vec![x(1, 0, erstes.0, erstes.1, 1, 0), x(0, 1, -1, -1, 2, remis)], stage: 21, alive: vec![], winner: None, days: vec![1], lauf: None }];
            let (hg, ag) = zweites;
            assert_eq!(w.ko_offen(0, 1, hg, ag), weiter.is_none(), "{remis} {erstes:?} {zweites:?}");
            let mut r = MatchResult { h: 0, a: 1, hg, ag, ..Default::default() };
            w.finish_cup_match(0, 1, &mut r);
            if let Some(s) = weiter { assert_eq!((w.winner_of(0, 21, 0, 1), r.et, r.pens), (s, false, None)); assert_eq!(w.winner_of(0, 21, 1, 0), s); } else { assert_eq!(r.et, !elfer); if elfer { assert!(r.pens.is_some()); } }
        }
    }
    /// Too many clubs: the weakest champion and the holder stay, the weakest of the others goes; a field that fits stays whole.
    #[test]
    fn schwacher_meister_bleibt() {
        let t = |club, rang| Teil { club, rang, ..Default::default() };
        let (titel, meister): (HashSet<usize>, HashSet<usize>) = ([5].into(), [1, 4].into());
        let feld = vec![t(1, 10), t(2, 20), t(3, 30), t(4, 90), t(5, 95)];
        for (soll, raus) in [(5, vec![]), (4, vec![3]), (3, vec![2, 3]), (2, vec![4, 2, 3])] {
            let mut v = feld.clone();
            assert_eq!(kuerzen(&mut v, soll, &titel, &meister).iter().map(|t| t.club).collect::<Vec<_>>(), raus);
            assert_eq!(v.len(), soll);
        }
    }
    /// The Megapack's first season: Turkmenistan's and the Philippines' champions are in the AFC Champions League Two.
    #[test]
    fn meister_bleiben_beim_kuerzen() {
        if std::env::var("CALCIOM_OHNE_ECHTE_DATEN").is_ok() { return; }
        let p = std::env::var("CALCIOM_WELT").map(std::path::PathBuf::from).unwrap_or_else(|_| crate::fl27::sider().join("livecpk/_FL26Megapack/common/etc/pesdb"));
        if !crate::fl27::echte_welt(&p) { return; }
        let w = World::from_pesdb(&p, 5).unwrap();
        let staerkster = |code: &str| { let l = (0..w.leagues.len()).find(|&l| w.stufe_von(l) == 1 && w.regel_land(l).is_some_and(|x| x.code == code)).unwrap(); *w.leagues[l].teams.iter().max_by(|a, b| w.clubs[**a].level.total_cmp(&w.clubs[**b].level)).unwrap() };
        let c = cup(&w, "afc_champions_league_two").unwrap();
        for land in ["TKM", "PHI"] { let m = staerkster(land); assert!(c.teams.contains(&m), "{land}: {} is missing", w.clubs[m].name); } // roh
        let c = cup(&w, "concacaf_champions_cup").unwrap();
        assert_eq!(c.teams.iter().filter(|&&t| w.land_kuerzel(t) == "CAN").count(), 3);
    }
    /// Two seasons of every competition in the big world: the clubs each round has, who meets whom, two legs, a winner.
    #[test]
    fn alle_kontinente_zwei_saisons() {
        let p = std::env::var("CALCIOM_WELT").map(std::path::PathBuf::from).unwrap_or_else(|_| crate::fl27::sider().join("livecpk/_FL26Megapack/common/etc/pesdb"));
        if !crate::fl27::echte_welt(&p) { return; }
        let mut w = World::from_pesdb(&p, 5).unwrap();
        for saison in 0..2 {
            let einzeln: HashSet<&str> = ["recopa", "caf_super_cup"].into(); // roh
            for k in KONTINENTAL { assert_eq!(cup(&w, k.2).is_some(), k.2 != "fifa_club_world_cup" && (saison > 0 || !einzeln.contains(k.2)), "season {saison}: {}", k.0); } // roh
            for day in 0..crate::date::SEASON_DAYS { tag_spielen(&mut w, day); }
            // ties (or group matches) per round in the order they are played
            let runden = |k: &str| -> Vec<usize> { let c = cup(&w, k).unwrap(); let p = c.plan().unwrap(); let mut v: Vec<usize> = p.stufen.iter().map(|s| c.fx.iter().filter(|x| x.stage == s.0 && x.leg <= 1).count()).collect(); if let Some(i) = p.runden.iter().position(|r| r.art != "ko") { v.insert(i, c.fx.iter().filter(|x| x.stage < 10).count()); } v }; // roh
            assert_eq!(runden("libertadores"), [3, 8, 4, 96, 8, 4, 2, 1]);
            assert_eq!(runden("sudamericana"), [16, 96, 8, 8, 4, 2, 1]);
            let lib = cup(&w, "libertadores").unwrap();
            assert_eq!(lib.plan().unwrap().stufen.iter().map(|s| lib.vor_gruppen(s.0)).collect::<Vec<_>>(), [true, true, true, false, false, false, false], "the bracket begins with the last 16");
            assert_eq!(runden("afc_champions_league_elite"), [4, 128, 8, 4, 2, 1]);
            assert_eq!(runden("afc_champions_league_two"), [96, 8, 4, 2, 1]);
            assert_eq!(runden("afc_challenge_league"), [30, 4, 2, 1]);
            for k in ["caf_champions_league", "caf_confederation_cup"] { let v = runden(k); assert_eq!(v[v.len() - 5..], [16, 48, 4, 2, 1], "{k}"); }
            assert_eq!(runden("concacaf_champions_cup"), [11, 8, 4, 2, 1]);
            assert_eq!(runden("ofc_champions_league"), [12, 2, 1]);
            for c in w.cups.iter().filter(|c| c.plan().is_some()) {
                let p = c.plan().unwrap();
                eprintln!("S{saison} {}: {} clubs, days {:?} to {:?}, winner {}", c.name, c.teams.len(), c.fx.iter().map(|x| x.f.day).min().unwrap(), c.fx.iter().map(|x| x.f.day).max().unwrap(), w.clubs[c.winner.expect(&c.name)].name); // roh
                assert!(c.fx.iter().all(|x| x.f.hg >= 0 && x.f.day < crate::date::SEASON_DAYS - 2), "{}", c.name);
                let mut tage = HashSet::new();
                for x in &c.fx { assert!(tage.insert((x.f.h, x.f.day)) && tage.insert((x.f.a, x.f.day)), "{}: twice on day {}", c.name, x.f.day); }
                for (name, clubs, ..) in c.gruppen_tabellen() {
                    let mut l: Vec<&str> = clubs.iter().map(|&c| w.land_kuerzel(c)).collect();
                    let n = l.len();
                    l.sort(); l.dedup();
                    if n == 4 && l.len() < 4 { eprintln!("  {} {name}: {l:?}", c.name); } // roh
                }
                if p.kuerzel.starts_with("afc") { assert!(c.fx.iter().filter(|x| x.stage != 34 && !(p.kuerzel.ends_with("elite") && x.stage > 22)).all(|x| { let r = |c: usize| daten().iter().find(|d| d.kuerzel == p.kuerzel).unwrap().regionen["west"].iter().any(|l| l == w.land_kuerzel(c)); r(x.f.h) == r(x.f.a) }), "{}: inside the region", c.name); } // roh
            }
            // third in a Libertadores group: on in the Sudamericana; no club in two competitions otherwise
            let (lib, sud) = (cup(&w, "libertadores").unwrap(), cup(&w, "sudamericana").unwrap());
            assert_eq!(sud.teams.iter().filter(|t| lib.teams.contains(t)).count(), 4 + 8);
            w.saison_archivieren();
            w.season += 1;
            w.day = 0; // as the game does before the cups are set up
            let (euro, sieger) = (w.euro_qualify(), (lib_sieger(&w), cup(&w, "sudamericana").unwrap().winner));
            for l in 0..w.leagues.len() { w.make_fixtures(l); }
            w.setup_cups(Some(euro));
            let r = cup(&w, "recopa").unwrap();
            assert_eq!((r.fx.len(), Some(r.fx[1].f.h), Some(r.fx[1].f.a)), (2, sieger.0, sieger.1), "the Libertadores winner is at home in the second leg");
            assert!(cup(&w, "libertadores").unwrap().teams.contains(&sieger.0.unwrap()));
        }
        // the Club World Cup in summer 2029
        w.saison_archivieren();
        (w.season, w.day) = (2, 0);
        w.setup_cups(None);
        let c = cup(&w, "fifa_club_world_cup").expect("2028/29 ends with it");
        assert_eq!((c.teams.len(), c.fx.len()), (32, 48));
        for (_, g, ..) in c.gruppen_tabellen() { let mut v: Vec<String> = g.iter().map(|&c| w.regel_land(w.clubs[c].league).unwrap().verband.clone()).filter(|v| v != "UEFA").collect(); let n = v.len(); v.sort(); v.dedup(); assert_eq!(v.len(), n, "one club of a confederation in a group"); } // roh
        for day in 0..crate::date::SEASON_DAYS { tag_spielen(&mut w, day); }
        // the quarter-finals are drawn, on 4 July: it goes on over the season's change
        let c = cup(&w, "fifa_club_world_cup").unwrap();
        assert_eq!((c.fx.len(), c.winner), (48 + 8 + 4, None));
        assert!(c.fx.iter().all(|x| x.neutral && x.f.day > 341));
        let sechzehn: Vec<(usize, usize, i8, i8)> = c.fx.iter().filter(|x| x.f.day < crate::date::SEASON_DAYS).map(|x| (x.f.h, x.f.a, x.f.hg, x.f.ag)).collect();
        let tabelle: Vec<(usize, i32)> = w.cup_table(w.cups.iter().position(|x| x.name == c.name).unwrap()).iter().map(|r| (r.club, r.pts)).collect();
        w.saison_archivieren();
        w.season += 1;
        w.day = 0;
        let euro = w.euro_qualify();
        for l in 0..w.leagues.len() { w.make_fixtures(l); }
        w.setup_cups(Some(euro));
        let ci = w.cups.iter().position(|c| c.plan().is_some_and(|p| p.kuerzel == "fifa_club_world_cup")).unwrap();
        let c = &w.cups[ci];
        assert_eq!((c.fx.len(), c.spiele().count()), (4, 60));
        assert!(c.fx.iter().all(|x| x.f.hg < 0 && crate::date::ymd(w.season, x.f.day).1 == 7), "the quarter-finals in July");
        assert_eq!(c.spiele().filter(|x| x.f.hg >= 0).map(|x| (x.f.h, x.f.a, x.f.hg, x.f.ag)).collect::<Vec<_>>(), sechzehn);
        assert_eq!(w.cup_table(ci).iter().map(|r| (r.club, r.pts)).collect::<Vec<_>>(), tabelle);
        for day in 0..crate::date::KARRIERE_START { tag_spielen(&mut w, day); }
        let c = &w.cups[ci];
        assert_eq!((c.spiele().count(), c.fx.last().map(|x| crate::date::ymd(w.season, x.f.day))), (63, Some((2029, 7, 13))));
        assert!(c.winner.is_some_and(|s| w.titles.iter().any(|t| t.comp == c.name && t.club == s && t.season == w.season)));
        w.saison_archivieren();
        w.season += 1;
        w.day = 0;
        let euro = w.euro_qualify();
        w.setup_cups(Some(euro));
        assert!(cup(&w, "fifa_club_world_cup").is_none(), "over with its winner");
    }
    fn lib_sieger(w: &World) -> Option<usize> { cup(w, "libertadores").unwrap().winner }
}
