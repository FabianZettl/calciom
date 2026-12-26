//! Nationalteams (konzepte/nationalteams.md, 23.11.2026), the core: every nation with enough players has an A-team and a
//! coach with a philosophy (assets/regeln/nationaltrainer.toml, real coaches, else neutral values). On the first day of
//! each international break the coach nominates (Teil 3.2: strength, form, playing time, loyalty, youth, league, each
//! weighted by his philosophy), the nations play two matches, caps and goals count, travel costs fitness, and the own
//! club feels it: first call-ups, dropped regulars, injuries.
use crate::world::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Nationalteam {
    pub nat: u16,
    /// The current squad (player indices) and the earlier ones, newest last (at most 6).
    pub kader: Vec<usize>,
    pub frueher: Vec<Vec<usize>>,
    pub spiele: u16,
    pub siege: u16,
    pub remis: u16,
    /// The U21 squad of the last international break (package rest, 23.11.): the best young ones not in the A-team.
    #[serde(default)]
    pub u21: Vec<usize>,
}

/// A coach's philosophy (0–1 each, Teil 2.2) and his name.
#[derive(Clone, Debug)]
pub struct Philosophie { pub name: String, pub treue: f32, pub form: f32, pub spielzeit: f32, pub jugend: f32, pub liga: f32, pub disziplin: f32 }

/// The A-team coach of a nation from nationaltrainer.toml (matched by the country name in nationen.json), else neutral.
pub fn trainer(w: &World, nat: u16) -> Philosophie {
    let name = crate::nationen::name(w, nat);
    let t = crate::regeln::wert("nationaltrainer", crate::id("trainer"));
    let codes = crate::regeln::wert("nationaltrainer", crate::id("codes"));
    let code = codes.as_object().and_then(|m| m.iter().find(|(_, v)| v.as_str() == Some(name.as_str())).map(|(k, _)| k.clone()));
    let e = code.and_then(|c| t.as_array()?.iter().find(|x| x["code"].as_str() == Some(c.as_str()) && x["team"].as_str() == Some(crate::id("A"))).cloned());
    let r = |k: &str| e.as_ref().and_then(|x| x[k].as_f64()).unwrap_or(50.0) as f32 / 100.0;
    Philosophie {
        name: e.as_ref().and_then(|x| x["name"].as_str().map(str::to_string)).unwrap_or_default(),
        treue: r(crate::id("treue")), form: r("form_blick"), spielzeit: r("spielzeit_pflicht"), jugend: r(crate::id("jugendmut")), liga: r("liga_anspruch"), disziplin: r(crate::id("disziplin")),
    }
}

fn k(s: &str) -> f32 { crate::regeln::f("nationaltrainer", &format!("pes_m.{s}")) }

/// The confederation of a nationality. shortcut: by the PES number ranges (Europe 190–310 is confirmed, the others are
/// estimated from the known numbers), with the nations that play elsewhere than their number says (Israel, Kosovo,
/// Australia, Guyana …, checked against the nationalities of the FL worlds).
pub fn verband(n: u16) -> &'static str {
    match n { 40..=43 | 162 | 240 | 298 => crate::id("AFC"), 189 | 190..=310 | 311 => "UEFA", 144..=153 => "CONMEBOL", 100..=143 | 159 => "CONCACAF", 44..=99 | 312 => "CAF", 154..=188 | 313.. => "OFC", _ => crate::id("AFC") }
}
/// A Nations League group: its league (0 A … 3 D), the nations and the matches (goals −1 until played).
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct NlGruppe { pub liga: u8, pub nats: Vec<u16>, pub spiele: Vec<NlSpiel> }
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct NlSpiel { pub runde: u8, pub h: u16, pub a: u16, pub hg: i16, pub ag: i16 }
/// A finished tournament for the history: name, year, winner, runner-up.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Turnier { pub name: String, pub jahr: i32, pub sieger: u16, pub zweiter: u16 }

impl World {
    /// FIFA-style points of a nation (Elo, Teil 4.4): from the team's strength when it has none yet.
    pub fn fifa_punkte(&self, n: u16) -> f32 {
        if let Some(&p) = self.nat_punkte.get(&n) { return p; }
        1000.0 + (self.nat_staerke(n) - 65.0) * 25.0
    }
    /// A nation's strength: mean overall of the best eleven of its squad (or its pool).
    pub fn nat_staerke(&self, n: u16) -> f32 {
        let mut v: Vec<f32> = match self.nationalteams.iter().find(|t| t.nat == n) { Some(t) if !t.kader.is_empty() => t.kader.iter().map(|&p| self.players[p].ovr).collect(), _ => self.players.iter().filter(|p| p.nat == n && p.team >= 0).map(|p| p.ovr).collect() };
        v.sort_by(|a, b| b.partial_cmp(a).unwrap());
        v.truncate(11);
        if v.is_empty() { 50.0 } else { v.iter().sum::<f32>() / v.len() as f32 }
    }
    /// The draw of the coming big tournaments, six months before their start (Fabian 26.11.: "draws for the World Cup
    /// and the Euros too"): the qualified teams by ranking into groups of four by pots. Returns (name, year, groups).
    pub fn turnier_auslosungen_tag(&mut self) -> Vec<(String, i32, Vec<Vec<u16>>)> {
        let (jahr, _, tag) = crate::date::ymd(self.season, self.day);
        if tag != k("turnier_starttag") as u32 { return vec![]; }
        let heute = crate::game::abs_day(self.season, self.day);
        let mut out = vec![];
        for r in crate::natturnier::endrunden() { for y in [jahr, jahr + 1] {
            if !r.beginn(y).is_some_and(|b| b > heute && b - heute <= 185) { continue; }
            if self.turnier_lose.iter().any(|x| x.0 == r.name && x.1 == y) || self.nat_turniere.iter().any(|t| t.kz == r.kz && t.jahr == y) || self.quali_laeuft(&r.kz, y) { continue; }
            let Some(gruppen) = self.turnier_losen(&r.kz, y) else { continue };
            self.turnier_lose.push((r.name.clone(), y, gruppen.clone()));
            out.push((r.name.clone(), y, gruppen));
        } }
        out
    }
    /// The groups of a tournament: the field by ranking in pots, the hosts at the head of the first groups, and as few nations
    /// of one confederation in a group as the field allows (World Cup: one, two from Europe).
    pub fn turnier_losen(&mut self, kz: &str, jahr: i32) -> Option<Vec<Vec<u16>>> {
        let w = crate::regeln::wert("nationalwettbewerbe", crate::id("wettbewerb")).as_array()?.iter().find(|w| w["kuerzel"].as_str() == Some(kz))?;
        let r = crate::natturnier::endrunden().iter().find(|r| r.kz == kz)?;
        // drawn in reality already (Asian Cup 2027), when this world has all of them
        if let Some(f) = r.fest(jahr) {
            let g: Vec<Vec<u16>> = f.iter().map(|g| self.nats_von(g.iter().map(|c| c.as_str()))).collect();
            if g.iter().zip(f).all(|(a, b)| a.len() == b.len()) { return Some(g); }
        }
        let teiln = self.turnier_teilnehmer(w, jahr)?;
        let gast: Vec<u16> = self.gastgeber(kz, jahr).into_iter().filter(|n| teiln.contains(n)).collect();
        let g = if teiln.len() as u64 == w["teams"].as_u64().unwrap_or(0) { r.gruppen } else { (teiln.len() / 4).max(1) };
        Some(self.gruppen_losen(&teiln, &gast, g))
    }
    /// Nations banned from the competitions up to a year (Russia).
    pub fn nat_ausgeschlossen(&self, jahr: i32) -> Vec<u16> {
        let g = crate::regeln::wert("nationalwettbewerbe", crate::id("ausgeschlossen"));
        if jahr as i64 > g["bis"].as_i64().unwrap_or(0) { return vec![]; }
        self.nats_von(g["codes"].as_array().into_iter().flatten().filter_map(|c| c.as_str()))
    }
    /// Nationalities of these country codes, those with a team here.
    pub fn nats_von<'a>(&self, codes: impl Iterator<Item = &'a str>) -> Vec<u16> {
        let c = crate::regeln::wert("nationaltrainer", crate::id("codes"));
        let namen: Vec<&str> = codes.filter_map(|x| c[x].as_str()).collect();
        if namen.is_empty() { return vec![]; }
        let mut v: Vec<(usize, u16)> = self.nationalteams.iter().filter_map(|t| Some((namen.iter().position(|n| *n == crate::nationen::name(self, t.nat))?, t.nat))).collect();
        v.sort();
        v.into_iter().map(|x| x.1).collect()
    }
    /// Nationalities of the hosts of an edition.
    pub fn gastgeber(&self, kz: &str, jahr: i32) -> Vec<u16> { self.nats_feld(kz, crate::id("gastgeber"), jahr) }
    fn nats_feld(&self, kz: &str, feld: &str, jahr: i32) -> Vec<u16> {
        let w = crate::regeln::wert("nationalwettbewerbe", crate::id("wettbewerb")).as_array().and_then(|a| a.iter().find(|w| w["kuerzel"].as_str() == Some(kz)));
        w.map_or(vec![], |w| self.nats_von(w[feld][jahr.to_string()].as_array().into_iter().flatten().filter_map(|c| c.as_str())))
    }
    pub fn gruppen_losen(&mut self, teiln: &[u16], gast: &[u16], g: usize) -> Vec<Vec<u16>> {
        let kopf: Vec<u16> = gast.iter().copied().take(g).collect();
        let feld: Vec<u16> = kopf.iter().copied().chain(teiln.iter().copied().filter(|n| !kopf.contains(n))).collect();
        let zahl = |v: &str| feld.iter().filter(|&&n| verband(n) == v).count().div_ceil(g);
        let hoechstens: std::collections::HashMap<&str, usize> = feld.iter().map(|&n| (verband(n), zahl(verband(n)))).collect();
        let mut beste: Option<(usize, Vec<Vec<u16>>)> = None;
        // drawn again until no group has too many of a confederation (at most 300 times, then the best draw)
        for _ in 0..300 {
            let mut gruppen: Vec<Vec<u16>> = vec![vec![]; g];
            for (i, topf) in feld.chunks(g).enumerate() {
                let fest = if i == 0 { kopf.len() } else { 0 };
                let mut t = topf[fest..].to_vec();
                self.shuffle_pub(&mut t);
                let mut t: Vec<u16> = topf[..fest].iter().copied().chain(t).collect();
                for gr in gruppen.iter_mut().take(t.len()) {
                    let frei = t.iter().position(|&n| gr.iter().filter(|&&m| verband(m) == verband(n)).count() < hoechstens[verband(n)]).unwrap_or(0);
                    gr.push(t.remove(frei));
                }
            }
            let zuviel = gruppen.iter().map(|gr| hoechstens.iter().map(|(v, &k)| gr.iter().filter(|&&n| verband(n) == *v).count().saturating_sub(k)).sum::<usize>()).sum::<usize>();
            if beste.as_ref().map_or(true, |b| zuviel < b.0) { beste = Some((zuviel, gruppen)); }
            if zuviel == 0 { break; }
        }
        beste.map(|b| b.1).unwrap_or_default()
    }
    /// The best of the ranking; with `startplaetze` (World Cup) so many of each confederation, the hosts first.
    pub fn turnier_teilnehmer(&self, w: &serde_json::Value, jahr: i32) -> Option<Vec<u16>> {
        let vb = w["verband"].as_str().unwrap_or(crate::id("FIFA"));
        let mut teiln: Vec<u16> = self.nationalteams.iter().map(|t| t.nat).filter(|&n| vb == "FIFA" || w["startplaetze"].is_object() || verband(n) == vb).collect();
        // over another tournament (Copa América: the six guests by their finish in the Gold Cup of the year before)
        let ueber: Vec<u16> = w["ueber"].as_str().and_then(|k| self.nat_turniere.iter().find(|t| t.kz == k && t.fertig && t.jahr >= jahr - 2)).map(|t| self.nat_endstand(t)).unwrap_or_default();
        let rang = |n: u16| ueber.iter().position(|x| *x == n).unwrap_or(usize::MAX);
        teiln.sort_by(|a, b| rang(*a).cmp(&rang(*b)).then(self.fifa_punkte(*b).total_cmp(&self.fifa_punkte(*a))));
        // invited from another confederation, and in for sure
        let kz = w["kuerzel"].as_str().unwrap_or("");
        let gaeste = self.nats_feld(kz, crate::id("gaeste"), jahr);
        let gesperrt = self.nat_ausgeschlossen(jahr);
        teiln.retain(|n| !gaeste.contains(n) && !gesperrt.contains(n));
        teiln.splice(0..0, gaeste);
        let soll = w["teams"].as_u64().unwrap_or(16) as usize;
        let soll = soll.min(teiln.len() / 4 * 4);
        if let Some(plaetze) = w["startplaetze"].as_object() {
            let zahl = |v: &serde_json::Value| v.as_u64().unwrap_or(0) as usize;
            let gast = self.gastgeber(kz, jahr);
            let (mut drin, mut playoff) = (vec![], vec![]);
            for (vb, k) in plaetze {
                if let Some(q) = self.quali_feld(kz, vb, jahr) {
                    drin.extend(gast.iter().copied().filter(|n| verband(*n) == vb && !q.contains(n)));
                    drin.extend(q);
                    continue;
                }
                let mut v: Vec<u16> = teiln.iter().copied().filter(|&n| verband(n) == vb).collect();
                v.sort_by_key(|n| ueber.is_empty() && !gast.contains(n)); // a host of the Copa América has to qualify too
                let po = v.split_off(zahl(k).min(v.len()));
                drin.extend(v);
                playoff.extend(po.into_iter().take(zahl(&w["playoff_plaetze"][vb])));
            }
            if let Some(q) = self.quali_feld(kz, crate::id("FIFA"), jahr) { drin.extend(q); playoff.clear(); }
            // the play-off places, then (a world with too few nations of a confederation) anyone, by the ranking
            for (aus, bis) in [(&playoff, drin.len() + plaetze.get("interkontinental").map_or(0, zahl)), (&teiln, soll)] { // roh
                for &n in teiln.iter().filter(|n| aus.contains(n)) { if drin.len() < bis.min(soll) && !drin.contains(&n) { drin.push(n); } }
            }
            teiln.retain(|n| drin.contains(n));
        } else {
            let gast = self.gastgeber(kz, jahr);
            // guests and hosts, then those of the qualifiers (none played: the ranking)
            let fest = self.nats_feld(kz, crate::id("gaeste"), jahr).len();
            let quali = self.quali_feld(kz, vb, jahr).unwrap_or_default();
            teiln[fest..].sort_by_key(|n| (!gast.contains(n), quali.iter().position(|x| x == n).unwrap_or(usize::MAX)));
        }
        teiln.truncate(soll);
        teiln.sort_by(|a, b| self.fifa_punkte(*b).total_cmp(&self.fifa_punkte(*a)));
        (teiln.len() >= 4).then_some(teiln)
    }
    /// The players of each nationality that could be called up: club players, not youth, not injured beyond the break.
    fn pools(&self) -> std::collections::HashMap<u16, Vec<usize>> {
        let mut m: std::collections::HashMap<u16, Vec<usize>> = Default::default();
        for (p, pl) in self.players.iter().enumerate() {
            if pl.nat == 0 || pl.team < 0 || pl.youth != 0 || pl.inj as f32 > k("verletzt_bis") { continue; }
            m.entry(pl.nat).or_default().push(p);
        }
        m
    }
    /// Teil 3.2: the nomination value 0–100 of a player for his nation's coach. `grenze`: the strength of the last one in the
    /// squad if strength alone decided. Points, not ranks: in a pool of 3,000 the first 200 would all count as the best.
    fn nominierungswert(&self, p: usize, grenze: f32, ph: &Philosophie, team: Option<&Nationalteam>) -> f32 {
        let pl = &self.players[p];
        let staerke = 50.0 + 8.0 * (pl.ovr - grenze);
        // no grades (a league without match reports) counts like average ones, not like good form
        let form = if pl.last.is_empty() { 10.0 } else { ((pl.last.iter().sum::<f32>() / pl.last.len() as f32 - 6.25) / 2.0 * 100.0).clamp(0.0, 100.0) };
        let spiele = self.leagues.get(self.clubs[pl.team as usize].league).map_or(0, |l| l.fixtures.iter().filter(|f| f.hg >= 0 && (f.h == pl.team as usize || f.a == pl.team as usize)).count());
        let spielzeit = if spiele < 3 { 50.0 } else { (pl.apps as f32 / spiele as f32 * 100.0).min(100.0) };
        let treue = team.map_or(0.0, |t| {
            let zuletzt = if t.kader.contains(&p) { 40.0 } else { 0.0 };
            let kern = if t.frueher.iter().rev().take(6).filter(|k| k.contains(&p)).count() >= 4 { 40.0 } else { 0.0 };
            zuletzt + kern
        }) + (pl.profil.laenderspiele as f32 / 3.0).min(20.0);
        let jugend = if pl.age <= 23 && pl.pot - pl.ovr >= 6.0 { ((pl.pot - 70.0) * 4.0).clamp(0.0, 100.0) } else { 0.0 };
        let liga = { let l = self.clubs[pl.team as usize].league; self.leagues.get(l).map_or(30.0, |lg| (100.0 - 25.0 * (lg.stufe.max(1) - 1) as f32).max(20.0)) };
        let g = [0.40, 0.05 + 0.20 * ph.form, 0.03 + 0.17 * ph.spielzeit, 0.05 + 0.25 * ph.treue, 0.12 * ph.jugend, 0.10 * ph.liga];
        let n = g[0] * staerke + g[1] * form + g[2] * spielzeit + g[3] * treue.min(100.0) + g[4] * jugend + g[5] * liga;
        let zufall = (crate::mensch::zufall(&[crate::id("nominierung"), &pl.id.to_string(), &self.season.to_string(), &self.day.to_string()]) - 0.5) * 6.0;
        (n / g.iter().sum::<f32>() + zufall).clamp(0.0, 100.0)
    }
    /// Teil 3.3: the squad of a nation: 3 keepers, then per part the highest values (defence 8, midfield 7, attack 5; more of
    /// each in the larger squads of a tournament).
    fn kader_waehlen(&self, pool: &[usize], ph: &Philosophie, team: Option<&Nationalteam>, groesse: usize) -> Vec<usize> {
        let mehr = groesse.saturating_sub(23);
        let mut kader = vec![];
        for (teil, n) in [(0usize, 3usize), (1, 8 + mehr.div_ceil(3)), (2, 7 + (mehr + 1) / 3), (3, 5 + mehr / 3)] {
            let mut wahl: Vec<usize> = pool.iter().copied().filter(|&p| part_of(&self.players[p].pos) == teil).collect();
            wahl.sort_by(|a, b| self.players[*b].ovr.total_cmp(&self.players[*a].ovr));
            let Some(grenze) = wahl.get(n - 1).or(wahl.last()).map(|&p| self.players[p].ovr) else { continue };
            let mut wert: Vec<(usize, f32)> = wahl.into_iter().map(|p| (p, self.nominierungswert(p, grenze, ph, team))).collect();
            wert.sort_by(|a, b| b.1.total_cmp(&a.1));
            kader.extend(wert.iter().take(n).map(|x| x.0));
        }
        kader
    }
    /// Away with a national team on `day` of this season: in an international break (senior or U21) its last day, at a
    /// tournament the last day there or of the holiday after it.
    pub fn abgestellt_am(&self, p: usize, day: u32) -> Option<u32> {
        let abs = crate::game::abs_day(self.season, day);
        if let Some(&(von, bis, _)) = self.nat_weg.get(&p) { if (von..=bis).contains(&abs) { return Some(day + bis - abs); } }
        let &(_, bis) = self.pausen().iter().find(|(a, b)| (*a..=*b).contains(&day))?;
        self.nationalteams.iter().any(|t| t.kader.contains(&p) || t.u21.contains(&p)).then_some(bis)
    }
    pub fn abgestellt_bis(&self, p: usize) -> Option<u32> { self.abgestellt_am(p, self.day) }
    /// The first day of an international break: every nation with enough players nominates; its matches follow in the
    /// break (natquali.rs). Returns what happened to the players: (player, first call-up, called up, dropped).
    pub fn laenderspielfenster(&mut self, day: u32) -> Vec<(usize, bool, bool, bool)> {
        self.nat_quali_anlegen();
        self.nat_juni();
        let Some(fenster) = self.pausen().iter().position(|(a, _)| *a == day) else { return vec![] };
        let mut out = vec![];
        let nats = self.nominieren(&mut out, true, None);
        // the Nations League every second autumn; the others belong to the qualifiers
        if fenster == 0 && self.season % 2 == 0 && (self.nl_saison != self.season + 1 || self.nl.is_empty()) { self.nl_auslosen(&nats); }
        out
    }
    /// Career start (Fabian 26.11.: "the squads stand from the beginning"): every coach nominates his A and U21 squad
    /// at once, and the Nations League is drawn; no matches, no caps.
    pub fn kader_zum_start(&mut self) {
        if !self.nationalteams.is_empty() { return; }
        self.nat_kader_neu = true;
        let nats = self.nominieren(&mut vec![], false, None);
        // the FIFA points of a data pack (by country name); without one they come from the squads' strength
        if let Some(punkte) = crate::regeln::wert_oder("nationalwettbewerbe", crate::id("fifa_punkte")).filter(|_| self.season == 0) {
            for &n in &nats { if let Some(p) = punkte.get(crate::nationen::name(self, n)).and_then(|x| x.as_f64()) { self.nat_punkte.entry(n).or_insert(p as f32); } }
            self.fifa_echt = true;
        }
        if self.nl.is_empty() { self.nl_auslosen(&nats); }
    }
    /// Every squad picked afresh, without loyalty to the old one: after a live start, whose games and grades the career start
    /// did not know yet, and once for saves from before 25.12. (`nat_kader_neu`), whose squads left the best at home.
    pub fn kader_neu(&mut self) {
        self.nat_kader_neu = true;
        let alt: Vec<Vec<usize>> = self.nationalteams.iter_mut().map(|t| std::mem::take(&mut t.kader)).collect();
        for t in &mut self.nationalteams { t.frueher.clear(); }
        self.nominieren(&mut vec![], false, None);
        for t in &mut self.nationalteams { t.frueher.clear(); }
        // a nation with too few players by now keeps its squad
        for (t, k) in self.nationalteams.iter_mut().zip(alt) { if t.kader.is_empty() { t.kader = k; } }
    }
    /// The one correction of an older save, not while players are away: then a later load does it.
    pub fn kader_nachtragen(&mut self) {
        if self.nat_kader_neu || !self.nat_weg.is_empty() || self.pausen().iter().any(|(a, b)| (*a..=*b).contains(&self.day)) { return; }
        self.kader_neu();
    }
    /// A save from before the pack's FIFA points (or the pack came later): every nation takes the pack's points and keeps
    /// what it won or lost in the career (its points against what its squad's strength alone would give).
    pub fn fifa_nachtragen(&mut self, punkte: Option<&serde_json::Value>) {
        let Some(punkte) = punkte.filter(|_| !self.fifa_echt && !self.nationalteams.is_empty()) else { return };
        let echt: Vec<(u16, f32, f32)> = self.nationalteams.iter().filter_map(|t| {
            let p = punkte.get(crate::nationen::name(self, t.nat))?.as_f64()? as f32;
            Some((t.nat, p, self.fifa_punkte(t.nat) - (1000.0 + (self.nat_staerke(t.nat) - 65.0) * 25.0)))
        }).collect();
        self.fifa_echt = !echt.is_empty();
        // careers begun with the pack before this flag: their points are the pack's already
        let nah = |x: &(u16, f32, f32)| (self.fifa_punkte(x.0) - x.1).abs();
        if echt.iter().map(nah).sum::<f32>() <= echt.iter().map(|x| x.2.abs()).sum::<f32>() { return; }
        for (n, p, gewonnen) in echt { self.nat_punkte.insert(n, p + gewonnen); }
    }
    /// Every nation with enough players nominates (A squad by its coach's philosophy, U21 by strength and potential).
    /// Returns the nations; `out` gets who was called up or dropped.
    /// `nur`: only these nations, with squads of this size (a tournament); the U21 stay as they are.
    pub(crate) fn nominieren(&mut self, out: &mut Vec<(usize, bool, bool, bool)>, ermuedung: bool, nur: Option<(&[u16], usize)>) -> Vec<u16> {
        let pools = self.pools();
        let mut nats: Vec<u16> = pools.iter().filter(|(_, v)| v.len() >= k("pool_mindestens") as usize).filter(|(n, _)| nur.map_or(true, |x| x.0.contains(n))).map(|(n, _)| *n).collect();
        nats.sort();
        for &n in &nats {
            let ph = trainer(self, n);
            let alt = self.nationalteams.iter().find(|t| t.nat == n).cloned();
            let kader = self.kader_waehlen(&pools[&n], &ph, alt.as_ref(), nur.map_or(23, |x| x.1));
            let vorher: Vec<usize> = alt.as_ref().map(|t| t.kader.clone()).unwrap_or_default();
            for &p in &kader { out.push((p, self.players[p].profil.laenderspiele == 0, true, false)); }
            for &p in vorher.iter().filter(|p| !kader.contains(p)) { out.push((p, false, false, true)); }
            // the U21: age up to 21, not in the A squad, by strength and potential
            let mut jung: Vec<usize> = pools[&n].iter().copied().filter(|&p| self.players[p].age <= k("u21_alter") as u8 && !kader.contains(&p)).collect();
            jung.sort_by(|a, b| (self.players[*b].ovr + self.players[*b].pot * 0.5).partial_cmp(&(self.players[*a].ovr + self.players[*a].pot * 0.5)).unwrap());
            jung.truncate(k("u21_kader") as usize);
            if ermuedung { for &p in &jung { let pl = &mut self.players[p]; pl.fit = (pl.fit - k("fitness_je_spiel")).max(20.0); } }
            match self.nationalteams.iter_mut().find(|t| t.nat == n) {
                Some(t) => { let alt = std::mem::replace(&mut t.kader, kader); t.frueher.push(alt); if t.frueher.len() > 6 { t.frueher.remove(0); } if nur.is_none() { t.u21 = jung; } }
                None => self.nationalteams.push(Nationalteam { nat: n, kader, u21: jung, ..Default::default() }),
            }
        }
        nats
    }
    /// The Nations League draw (Fabian 24.11.): the first one takes the groups of a data pack, or the UEFA nations by
    /// ranking in leagues A, B, C of 16 and D for the rest; later ones start from the leagues after promotion and
    /// relegation. Groups of four (three at the end) drawn from pots, six matchdays in the three autumn windows.
    fn nl_auslosen(&mut self, nats: &[u16]) {
        let raus = self.nat_ausgeschlossen(crate::date::START_YEAR + self.season as i32);
        let nats: Vec<u16> = nats.iter().copied().filter(|n| !raus.contains(n)).collect();
        let gruppen = if self.season == 0 { self.nl_paket(&nats) } else { None };
        let gruppen = gruppen.unwrap_or_else(|| self.nl_gruppen(&nats));
        self.nl.clear();
        for (liga, g) in gruppen.into_iter().filter(|x| x.1.len() >= 2) {
            let paare: Vec<Vec<(usize, usize)>> = if g.len() > 4 { crate::natquali::spielrunden(g.len(), false) }
                else if g.len() == 4 { [[(0, 1), (2, 3)], [(0, 2), (1, 3)], [(3, 0), (1, 2)], [(1, 0), (3, 2)], [(2, 0), (3, 1)], [(0, 3), (2, 1)]].iter().map(|r| r.to_vec()).collect() } else { crate::natquali::spielrunden(g.len(), true) };
            let spiele = paare.iter().take(6).enumerate().flat_map(|(r, ps)| ps.iter().map(move |&(h, a)| (r, h, a))).map(|(r, h, a)| NlSpiel { runde: r as u8, h: g[h], a: g[a], hg: -1, ag: -1 }).collect();
            self.nl.push(NlGruppe { liga, nats: g, spiele });
        }
        self.nl_saison = self.season + 1;
    }
    /// The real groups of a data pack (nationalwettbewerbe.toml [nl_gruppen]: saison and the groups of A, B, C, D by
    /// country name), for the season they were drawn for; nations without a team in this world are left out. Test builds
    /// read none, so the local data repo does not change their worlds.
    fn nl_paket(&self, nats: &[u16]) -> Option<Vec<(u8, Vec<u16>)>> { if cfg!(test) { return None; } self.nl_paket_aus(crate::regeln::wert_oder("nationalwettbewerbe", "nl_gruppen")?, nats) }
    fn nl_paket_aus(&self, t: &serde_json::Value, nats: &[u16]) -> Option<Vec<(u8, Vec<u16>)>> {
        if t["saison"].as_i64() != Some(crate::date::START_YEAR as i64 + self.season as i64) { return None; }
        let nr: std::collections::HashMap<String, u16> = nats.iter().map(|&n| (crate::nationen::name(self, n), n)).collect();
        let mut out = vec![];
        for (li, liga) in [crate::id("A"), crate::id("B"), crate::id("C"), crate::id("D")].iter().enumerate() {
            for g in t[*liga].as_array()? {
                out.push((li as u8, g.as_array()?.iter().filter_map(|x| nr.get(x.as_str()?).copied()).collect::<Vec<u16>>()));
            }
        }
        // no group to play (another world, other names): the own draw
        out.iter().any(|g| g.1.len() >= 2).then_some(out)
    }
    /// The groups of a draw: (league, nations). 2026/27 leagues A, B, C of 16 by ranking and D for the rest, in groups of four;
    /// from 2028/29 three leagues of 18 in three groups of six, by the final ranking of the last edition (natquali.rs), a new
    /// nation at the end.
    fn nl_gruppen(&mut self, nats: &[u16]) -> Vec<(u8, Vec<u16>)> {
        let mut uefa: Vec<u16> = nats.iter().copied().filter(|&n| verband(n) == "UEFA").collect();
        uefa.sort_by(|a, b| self.fifa_punkte(*b).total_cmp(&self.fifa_punkte(*a)));
        let neu = self.season >= 2;
        let mut ligen: Vec<Vec<u16>> = if !neu { uefa.chunks(16).map(|x| x.to_vec()).collect() } else { self.nl_naechste().unwrap_or_else(|| uefa.chunks(18).map(|x| x.to_vec()).collect()) };
        for l in &mut ligen { l.retain(|n| uefa.contains(n)); }
        let fehlt: Vec<u16> = uefa.iter().copied().filter(|n| !ligen.iter().any(|l| l.contains(n))).collect();
        if let Some(l) = ligen.last_mut() { l.extend(fehlt); }
        let mut out = vec![];
        for (li, liga) in ligen.into_iter().enumerate().filter(|x| x.1.len() >= 2) {
            let g = if neu { 3.min(liga.len() / 2) } else { liga.len().div_ceil(4) };
            out.extend(self.gruppen_losen(&liga, &[], g).into_iter().map(|g| (li.min(3) as u8, g)));
        }
        out
    }
    /// A Nations League group's table: (nation, played, won, drawn, lost, goals for, against, points), best first.
    pub fn nl_tabelle(&self, g: &NlGruppe) -> Vec<(u16, u8, u8, u8, u8, i16, i16, u8)> {
        let sp: Vec<crate::natturnier::NatSpiel> = g.spiele.iter().map(|x| crate::natturnier::NatSpiel { h: x.h, a: x.a, hg: x.hg, ag: x.ag, ..Default::default() }).collect();
        crate::natturnier::nat_tabelle(&g.nats, &sp.iter().collect::<Vec<_>>(), true, &|n| self.fifa_punkte(n)).into_iter().map(|z| (z.nat, z.sp, z.s, z.u, z.n, z.t, z.g, z.pkt)).collect()
    }
    /// A player's standing with his national coach (Teil 3.4): 0 set (core), 1 in the squad, 2 on the list, 3 outside.
    pub fn nat_status(&self, p: usize) -> Option<u8> {
        let pl = &self.players[p];
        let t = self.nationalteams.iter().find(|t| t.nat == pl.nat)?;
        if t.frueher.iter().rev().take(6).filter(|k| k.contains(&p)).count() >= 4 && t.kader.contains(&p) { return Some(0); }
        if t.kader.contains(&p) || t.frueher.last().map_or(false, |k| k.contains(&p)) { return Some(1); }
        let schwaechster = t.kader.iter().filter(|&&q| part_of(&self.players[q].pos) == part_of(&pl.pos)).map(|&q| self.players[q].ovr).fold(f32::MAX, f32::min);
        Some(if pl.ovr >= schwaechster - k("zettel_abstand") { 2 } else { 3 })
    }
}

impl crate::game::Career {
    /// What the break means for the own club: one message with the called-up, first call-ups (+morale), dropped players
    /// (−morale, a reason to talk), injuries and goals; the opponents' and world's moves stay in the news.
    pub fn laenderspiel_folgen(&mut self, f: &[(usize, bool, bool, bool)]) {
        let own = self.own as i32;
        let mut zeilen = vec![];
        let meine: Vec<(usize, bool, bool, bool)> = f.iter().copied().filter(|x| self.world.players[x.0].team == own).collect();
        for (p, erst, dabei, raus) in meine {
            let n = self.world.players[p].name.clone();
            let land = crate::nationen::name_anzeige(&self.world, self.world.players[p].nat);
            if dabei {
                let z = crate::tf!(if erst { "ui.nt.zeile.erst" } else { "ui.nt.zeile.dabei" }, n.clone(), land.clone(), self.world.players[p].profil.laenderspiele);
                zeilen.push(z);
                let m = &mut self.world.players[p].morale;
                *m = (*m + if erst { 5.0 } else { 2.0 }).min(95.0);
                if erst { self.news_sammeln("n_nominiert", self.own, Some(p), &n, &[], &crate::tf!("ui.nt.erst_titel", n.clone(), land.clone()), &crate::tf!("ui.nt.erst_text", n, land)); }
            } else if raus {
                zeilen.push(crate::tf!("ui.nt.zeile.raus", n, land));
                let m = &mut self.world.players[p].morale;
                *m = (*m - 4.0).max(5.0);
            }
        }
        if zeilen.is_empty() { return; }
        self.msg(1, crate::inhalt::t("ui.nt.absender"), crate::inhalt::t("ui.nt.titel"), &zeilen.join(crate::id("\n")), crate::game::Action::None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// An old save gets the pack's FIFA points once and keeps what it won; one that has them already stays as it is.
    #[test]
    fn fifa_punkte_nachtragen() {
        let mut w = crate::world::testwelt(4);
        for (i, p) in w.players.iter_mut().enumerate() { p.nat = [210, 208, 204, 200][i % 4]; }
        w.kader_zum_start();
        w.fifa_echt = false;
        w.nat_punkte.clear();
        w.nat_punkte.insert(210, w.fifa_punkte(210) + 12.0);
        let namen: Vec<String> = [210, 208].iter().map(|&n| crate::nationen::name(&w, n)).collect();
        assert!(namen[0] != namen[1], "{namen:?}");
        let paket = serde_json::json!({ namen[0].clone(): 1995.0, namen[1].clone(): 1700.0 });
        w.fifa_nachtragen(None);
        assert!(!w.fifa_echt);
        w.fifa_nachtragen(Some(&paket));
        assert!((w.fifa_punkte(210) - 2007.0).abs() < 0.1 && (w.fifa_punkte(208) - 1700.0).abs() < 0.1);
        for echt in [true, false] { // already done, and a save with the points but without the flag
            w.fifa_echt = echt;
            w.fifa_nachtragen(Some(&paket));
            assert!((w.fifa_punkte(210) - 2007.0).abs() < 0.1);
        }
    }
    /// Fabian 24.11.: the Nations League: leagues of 16, groups of four, six matchdays, a table.
    /// Fabian 26.11.: the national squads stand from the career start, without a match or a cap.
    #[test]
    fn kader_ab_karrierestart() {
        let mut w = crate::world::testwelt(4);
        for (i, p) in w.players.iter_mut().enumerate() { p.nat = 1 + (i % 48) as u16 * 5; }
        let c = crate::game::Career::new(w, 3, "Test");
        assert!(!c.world.nationalteams.is_empty() && c.world.nationalteams.iter().all(|t| !t.kader.is_empty()), "squads from the start");
        assert!(c.world.players.iter().all(|p| p.profil.laenderspiele == 0), "no caps yet");
    }
    /// Fabian 25.12.: Germany without Musiala, Wirtz and Kimmich. In a nation with thousands of players the best are called up,
    /// not the young ones; an older save gets its squads once, but not during a break.
    #[test]
    fn die_besten_im_grossen_pool() {
        let mut w = crate::world::testwelt(4);
        for p in w.players.iter_mut() { p.nat = 210; p.inj = 0; if p.age <= 23 { p.pot = p.pot.max(p.ovr + 12.0); } }
        w.kader_zum_start();
        let pruefen = |w: &World, wann: &str| {
            let k = &w.nationalteams[0].kader;
            assert_eq!(k.len(), 23);
            for (teil, n) in [(0, 3), (1, 8), (2, 7), (3, 5)] {
                let mut v: Vec<usize> = (0..w.players.len()).filter(|&p| w.players[p].team >= 0 && w.players[p].youth == 0 && part_of(&w.players[p].pos) == teil).collect();
                v.sort_by(|a, b| w.players[*b].ovr.total_cmp(&w.players[*a].ovr));
                let letzter = w.players[v[n - 1]].ovr;
                for &p in &v { if w.players[p].ovr >= letzter + 5.0 { assert!(k.contains(&p), "{wann}: {} ({}) stays at home", w.players[p].name, w.players[p].ovr); } }
                for &p in k.iter().filter(|&&p| part_of(&w.players[p].pos) == teil) { assert!(w.players[p].ovr >= letzter - 5.0, "{wann}: {} ({}) called up, {letzter} would do", w.players[p].name, w.players[p].ovr); }
            }
        };
        pruefen(&w, "start"); // roh
        // the weakest 23 in an older save
        let mut schwach: Vec<usize> = (0..w.players.len()).filter(|&p| w.players[p].team >= 0 && w.players[p].youth == 0).collect();
        schwach.sort_by(|a, b| w.players[*a].ovr.total_cmp(&w.players[*b].ovr));
        schwach.truncate(23);
        w.nationalteams[0].kader = schwach.clone();
        w.nat_kader_neu = false;
        w.day = w.pausen()[1].0;
        w.kader_nachtragen();
        assert_eq!(w.nationalteams[0].kader, schwach, "not during a break");
        w.day = w.pausen()[1].1 + 1;
        w.kader_nachtragen();
        pruefen(&w, "older save"); // roh
        assert!(w.nationalteams[0].frueher.is_empty());
        w.nationalteams[0].kader = schwach.clone();
        w.kader_nachtragen();
        assert_eq!(w.nationalteams[0].kader, schwach, "only once");
    }
    /// World Cup 2030: places by confederation (UEFA 16, CAF 9, AFC 8, CONMEBOL and CONCACAF 6, OFC 1, two from the
    /// play-offs) and all six hosts, however weak they are.
    #[test]
    fn wm_plaetze_je_kontinent() {
        let mut w = crate::world::testwelt(4);
        let nats: Vec<u16> = (1..=340).filter(|&n| verband(n) != "FIFA" && !crate::nationen::name(&w, n).is_empty()).collect();
        w.nationalteams = nats.iter().map(|&nat| Nationalteam { nat, ..Default::default() }).collect();
        let gast: Vec<u16> = ["Spanien", "Portugal", "Marokko", "Argentinien", "Uruguay", "Paraguay"].iter().map(|g| *nats.iter().find(|&&n| crate::nationen::name(&w, n) == *g).unwrap_or_else(|| panic!("{g}"))).collect(); // roh
        // Europe strongest, then the others by number; the hosts at the very end of the ranking
        w.nat_punkte = nats.iter().map(|&n| (n, if gast.contains(&n) { 500.0 } else { 1000.0 - n as f32 + if verband(n) == "UEFA" { 900.0 } else { 0.0 } })).collect();
        let wm = crate::regeln::wert("nationalwettbewerbe", crate::id("wettbewerb")).as_array().unwrap().iter().find(|x| x["kuerzel"] == "wm").unwrap();
        let t = w.turnier_teilnehmer(wm, 2030).unwrap();
        let zahl = |vb: &str| t.iter().filter(|&&n| verband(n) == vb).count();
        assert_eq!(t.len(), 48);
        assert!(gast.iter().all(|g| t.contains(g)), "all six hosts");
        // the two play-off places go to the best ranked of the next in line: Europe's 17th and one more
        for vb in ["UEFA", "CAF", "AFC", "CONMEBOL", "CONCACAF", "OFC"] { println!("{vb}: {} of {}", zahl(vb), nats.iter().filter(|&&n| verband(n) == vb).count()); } // roh
        assert_eq!(zahl("UEFA"), 17);
        for (vb, k) in [("CAF", 9), ("AFC", 8), ("CONMEBOL", 6), ("CONCACAF", 6), ("OFC", 1)] { assert!((k..=k + 1).contains(&zahl(vb)), "{vb}: {}", zahl(vb)); }
        // no hosts named: the ranking alone decides within a confederation
        assert!(!w.turnier_teilnehmer(wm, 2038).unwrap().contains(&gast[0]));
    }
    #[test]
    fn nations_league_auslosung() {
        let mut w = crate::world::testwelt(4);
        let nats: Vec<u16> = (190..226).collect();
        w.nl_auslosen(&nats);
        assert_eq!(w.nl.iter().filter(|g| g.liga == 0).count(), 4, "league A: four groups");
        assert!(w.nl.iter().all(|g| g.spiele.iter().map(|x| x.runde).max() == Some(5)), "six matchdays");
        let g = w.nl[0].clone();
        assert!(g.nats.iter().all(|n| g.spiele.iter().filter(|x| x.h == *n || x.a == *n).count() == 6), "everyone plays six");
        let mut g2 = g.clone();
        for sp in g2.spiele.iter_mut() { (sp.hg, sp.ag) = (1, 0); }
        let t = w.nl_tabelle(&g2);
        assert_eq!(t.iter().map(|x| x.7 as u32).sum::<u32>(), 12 * 3);
    }
    /// Promotion and relegation: 2026/27 into the three leagues of 18, 2028/29 inside them. The better one wins every match, so
    /// the play-offs change nothing but the league of the side that wins from below.
    #[test]
    fn nations_league_auf_und_abstieg() {
        let mut w = crate::world::testwelt(4);
        let nats: Vec<u16> = (1..400).filter(|n| verband(*n) == "UEFA").take(54).collect();
        assert_eq!(nats.len(), 54);
        w.nl_auslosen(&nats);
        assert_eq!(w.nl_naechste(), None, "not played: no new leagues");
        for saison in [0, 2] {
            w.season = saison;
            if saison == 2 { w.nl_auslosen(&nats); assert_eq!(w.nl.iter().map(|g| (g.liga, g.nats.len())).collect::<Vec<_>>(), (0..9).map(|i| (i / 3, 6)).collect::<Vec<_>>()); }
            for g in w.nl.iter_mut() { let nats = g.nats.clone(); for x in g.spiele.iter_mut() { let platz = |n| nats.iter().position(|m| *m == n).unwrap(); (x.hg, x.ag) = if platz(x.h) < platz(x.a) { (2, 0) } else { (0, 2) }; } }
            let alt = w.nl.clone();
            w.day = 150;
            w.nat_quali_anlegen();
            for id in ["nl_ko", "nl_auf"] {
                let t = w.nat_quali.iter_mut().find(|t| t.stufe == id && t.jahr == 2027 + saison as i32).unwrap();
                let duelle: std::collections::HashSet<u16> = t.spiele.iter().filter(|x| x.runde == 1).map(|x| x.nr).collect();
                assert_eq!(duelle.len(), if id == "nl_ko" { 4 } else if saison == 0 { 8 } else { 12 });
                // the higher side at home in the second leg wins it
                for x in t.spiele.iter_mut().filter(|x| x.runde == 1) { (x.hg, x.ag) = if x.bein == 2 { (1, 0) } else { (0, 0) }; }
            }
            let neu = w.nl_naechste().unwrap();
            assert_eq!(neu.iter().map(|l| l.len()).collect::<Vec<_>>(), [18, 18, 18], "season {saison}");
            let liga = |n: u16| neu.iter().position(|l| l.contains(&n)).unwrap() as u8;
            for g in &alt { for (i, n) in g.nats.iter().enumerate() {
                match (g.liga, i) { (0, 0..=1) => assert_eq!(liga(*n), 0), (l, 0) => assert_eq!(liga(*n), l.min(3) - 1), (3, _) => assert_eq!(liga(*n), 2), (l, 5) => assert_eq!(liga(*n), (l + 1).min(2)), _ => {} }
            } }
        }
    }
    /// The groups of a data pack by country name; another season's groups and unknown nations do not count.
    #[test]
    fn nations_league_gruppen_aus_paket() {
        let w = crate::world::testwelt(4);
        let t = serde_json::json!({ "saison": crate::date::START_YEAR, "A": [["Deutschland", "Frankreich", "Italien"]], "B": [["Israel", "Gibt es nicht"]], "C": [], "D": [] });
        let g = w.nl_paket_aus(&t, &[210, 208, 189, 215]).unwrap();
        assert_eq!(g, vec![(0, vec![210, 208, 215]), (1, vec![189])]);
        assert!(w.nl_paket_aus(&serde_json::json!({ "saison": 1990, "A": [["Deutschland", "Frankreich"]], "B": [], "C": [], "D": [] }), &[210, 208]).is_none());
    }
    #[test]
    fn verbaende_ausnahmen() {
        for (n, v) in [(189, "UEFA"), (311, "UEFA"), (210, "UEFA"), (162, "AFC"), (166, "OFC"), (41, "AFC"), (240, "AFC"), (144, "CONMEBOL"), (159, "CONCACAF"), (110, "CONCACAF"), (76, "CAF"), (13, "AFC")] { assert_eq!(verband(n), v, "{n}"); }
    }
    #[test]
    fn nominierung_und_laenderspiele() {
        let mut w = crate::world::testwelt(7);
        // the demo world has no nationalities: give the clubs' players two nations
        for (i, p) in w.players.iter_mut().enumerate() { p.nat = if i % 2 == 0 { 210 } else { 208 }; }
        w.verletzungen = 0;
        let tag = INTL_BREAKS[0].0;
        w.day = tag;
        let r = w.laenderspielfenster(tag);
        assert!(w.nationalteams.len() >= 2);
        for d in tag..=INTL_BREAKS[0].1 { w.day = d; w.nat_turniere_tag(); }
        for t in &w.nationalteams {
            assert_eq!(t.kader.iter().filter(|&&p| w.players[p].pos == "GK").count(), 3, "three keepers");
            assert!(t.kader.len() <= 23 && t.kader.iter().all(|&p| w.players[p].nat == t.nat));
            assert_eq!(t.spiele, 2);
            // the U21: young, not in the A squad, of the nation
            assert!(t.u21.iter().all(|&p| w.players[p].age <= 21 && !t.kader.contains(&p) && w.players[p].nat == t.nat));
        }
        assert!(w.nationalteams.iter().any(|t| !t.u21.is_empty()), "U21 squads are picked");
        assert!(r.iter().any(|x| x.1), "first call-ups are reported");
        assert!(w.players.iter().any(|p| p.profil.laenderspiele > 0));
        // the strongest of a nation is called up
        let besten = w.players.iter().enumerate().filter(|(_, p)| p.nat == 210 && p.team >= 0 && p.youth == 0 && p.inj == 0 && p.pos != "GK").max_by(|a, b| a.1.ovr.partial_cmp(&b.1.ovr).unwrap()).unwrap().0;
        let t = w.nationalteams.iter().find(|t| t.nat == 210).unwrap();
        let top = t.kader.iter().map(|&p| w.players[p].ovr).fold(0.0, f32::max);
        assert!(top >= w.players[besten].ovr - 3.0, "the strongest, or one nearly as strong (the coach has his moods), is called up: {top}");
    }
    /// Which nations a world can field, and what a day and a season cost: `CALCIOM_WELT=<pesdb folder> CALCIOM_TAGE=<n>
    /// cargo test --release nationen_messen -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn nationen_messen() {
        let env = |k: &str| std::env::var(k).ok();
        let w = crate::world::World::from_pesdb(std::path::Path::new(&env("CALCIOM_WELT").expect("CALCIOM_WELT")), 3).unwrap();
        let own = w.clubs.iter().position(|c| c.name.contains(&env("CALCIOM_VEREIN").unwrap_or("Arsenal".into()))).unwrap();
        let mut c = crate::game::Career::new(w, own, "Test"); // roh
        c.mensch.vertrag_bis = u32::MAX;
        for v in ["UEFA", "CONMEBOL", "CONCACAF", "CAF", "AFC", "OFC"] { // roh
            let n: Vec<String> = c.world.nationalteams.iter().filter(|t| verband(t.nat) == v).map(|t| format!("{} {}", t.nat, crate::nationen::name(&c.world, t.nat))).collect();
            eprintln!("{v} {}: {}", n.len(), n.join(", ")); // roh
        }
        let (t0, mut lang, mut gesehen) = (std::time::Instant::now(), vec![], std::collections::HashSet::new());
        for _ in 0..env("CALCIOM_TAGE").and_then(|x| x.parse().ok()).unwrap_or(0usize) {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done && matches!(c.inbox[i].action, crate::game::Action::Wahl { .. } | crate::game::Action::TransferOffer { .. }) { c.answer(i, false, 0); } }
            (c.ultimatum, c.fired, c.press) = (None, false, None);
            let (d, t) = (c.world.day, std::time::Instant::now());
            c.end_day().unwrap();
            lang.push((t.elapsed().as_millis(), d));
            // every stage and every finals once, as it ends: groups, matches and who is through
            for q in c.world.nat_quali.iter().chain(&c.world.nat_turniere).filter(|q| q.fertig) {
                if !gesehen.insert((q.kz.clone(), q.stufe.clone(), q.jahr)) { continue; }
                let namen = |v: &[u16]| v.iter().map(|n| crate::natquali::nat_name(&c.world, *n)).collect::<Vec<_>>().join(", ");
                eprintln!("{} {} {} {}: season {} day {}, groups {:?}, {} matches, through: {}", q.kz, q.stufe, q.jahr, if q.stufe.is_empty() { "FINALS" } else { "" }, c.world.season, c.world.day, q.gruppen.iter().map(|g| g.len()).collect::<Vec<_>>(), q.spiele.len(), if q.stufe.is_empty() { namen(&q.gruppen.concat()) } else { namen(&c.world.stufe_weiter(q)) }); // roh
            }
        }
        let ganz = t0.elapsed();
        lang.sort();
        eprintln!("{} days in {ganz:?}, median {:?} ms, slowest {:?}", lang.len(), lang.get(lang.len() / 2), lang.iter().rev().take(12).collect::<Vec<_>>()); // roh
        eprintln!("{:?}", c.world.turniere); // roh
    }
}
