//! Several tournaments in one league season (daten/ligaregeln.toml [[land.liga.turnier]]): Apertura and Clausura, the MLS
//! autumn and sprint seasons, conferences and divisions. Each tournament has its own match days, its own table (all
//! clubs or per group) and a title round (cup kind 4) by a bracket: fixed, or seeded anew every round. The league table
//! itself (World::table) stays the one over the whole season: annual table, Supporters' Shield.
//! A season under way in an older save has no tournaments (League::turniere empty) and ends in the old format.
use crate::ligaregeln::{runden_je_durchgang, rundenplan, tag_lesen, PoRunde};
use crate::world::*;
use serde::{Deserialize, Serialize};

/// No club: a bye in a bracket, or the free slot of an odd group.
const FREI: usize = usize::MAX;

/// One tournament in the file.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TurnierRegel {
    pub name: String,
    /// start years of the seasons it is played in, [first, last]; empty: every season
    pub saison: Vec<i32>,
    /// first match day and last day of the title round, "MM-DD"; `pause`: the break [from, to]
    pub von: String,
    pub ende: String,
    pub pause: Vec<String>,
    /// rounds, or whole round robins (`durchgaenge`) for whatever number of clubs the world has
    pub spieltage: usize,
    pub durchgaenge: usize,
    /// "" the league's round robin, going on from the tournament before; "gruppe" inside each group; "quer" only against
    /// the other group; "gruppe_quer" both; "divisionen" home and away in the group, once against everybody else
    pub plan: String,
    /// the groups (name of an [[land.liga.einteilung]]) its table is cut into
    pub einteilung: String,
    /// clubs in the title round: of the whole table, of each group ("je_gruppe"), or all group winners and the best
    /// others ("gruppensieger")
    pub plaetze: usize,
    pub quali: String,
    /// best against worst again in every round; else the bracket is fixed
    pub neu_setzen: bool,
    /// a title round won by another club than the first of the table is followed by a grand final between the two
    pub gesamtfinale: bool,
    pub runden: Vec<PoRunde>,
}
/// Clubs of a league in fixed groups (conferences, divisions); clubs not named fill up the smallest group.
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Einteilung { pub name: String, pub gruppen: Vec<EinteilungGruppe> }
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct EinteilungGruppe { pub name: String, pub vereine: Vec<String> }

/// A tournament of the running season (saved with the league, its rule too: a new version changes nothing under way).
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Turnier {
    pub regel: TurnierRegel,
    pub gruppen: Vec<(String, Vec<usize>)>,
    /// its league matches are those of the days `von` to `bis`
    pub von: u32,
    pub bis: u32,
    pub tage: Vec<u32>,
    pub ko_tage: Vec<u32>,
    /// name of its title round (Cup::name), empty before it starts
    pub cup: String,
    /// the bracket of the round now: two neighbours each meet
    pub baum: Vec<usize>,
    pub meister: Option<usize>,
    pub zweiter: Option<usize>,
}
/// How a season ended: name of the tournament, winner, runner-up (kept in the archive).
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct TurnierEnde { pub name: String, pub meister: Option<usize>, pub zweiter: Option<usize> }

/// Seed positions (0 = best) of a fixed bracket for `n` clubs, byes (FREI) for the best: 1-16, 8-9, 4-13, 5-12, 2-15, …
pub fn setzbaum(n: usize) -> Vec<usize> {
    let mut v = vec![0usize];
    while v.len() < n { let m = v.len() * 2; v = v.iter().flat_map(|&s| [s, m - 1 - s]).collect(); }
    v.into_iter().map(|s| if s < n { s } else { FREI }).collect()
}
/// Is `name` the club `v` of the rule file: its words in a row, without accents ("CA Tigre" is "Tigre").
pub(crate) fn heisst(name: &str, v: &str) -> bool {
    let worte = |s: &str| format!(" {} ", falten(s).split_whitespace().map(|w| w.chars().filter(|c| c.is_alphanumeric()).collect::<String>()).collect::<Vec<_>>().join(" "));
    worte(name).contains(&worte(v))
}
/// Rounds of group `a` against group `b`: everybody of one meets everybody of the other in as many rounds as the bigger has clubs.
fn quer(a: &[usize], b: &[usize], runden: usize) -> Vec<(usize, usize, usize)> {
    let n = a.len().max(b.len());
    let club = |v: &[usize], i: usize| v.get(i).copied().unwrap_or(FREI);
    (0..runden).flat_map(|k| (0..n).map(move |i| (k, i))).map(|(k, i)| { let (x, y) = (club(a, i), club(b, (i + k) % n)); if (k + k / n) % 2 == 0 { (k, x, y) } else { (k, y, x) } })
        .filter(|p| p.1 != FREI && p.2 != FREI).collect()
}
/// Divisions of one size: twice against the own division, once against everybody else. The divisions meet in turn;
/// with an odd number one is free on every match day and plays inside itself, the rest of those matches ends the season.
fn divisionen(g: &[Vec<usize>], jahr: usize) -> Option<Vec<(usize, usize, usize)>> {
    let s = g.first()?.len();
    if s < 2 || s % 2 == 1 || g.iter().any(|x| x.len() != s) { return None; }
    let reihe = rundenplan(&(0..g.len()).collect::<Vec<_>>(), runden_je_durchgang(g.len()));
    let bloecke = runden_je_durchgang(g.len());
    let mut out = vec![];
    for k in 0..s {
        for d in 0..bloecke {
            let rd = k * bloecke + d;
            let mut dabei = vec![false; g.len()];
            for &(_, x, y) in reihe.iter().filter(|p| p.0 == d) {
                (dabei[x], dabei[y]) = (true, true);
                for i in 0..s { let (a, b) = (g[x][i], g[y][(i + k) % s]); out.push(if (rd + jahr) % 2 == 0 { (rd, a, b) } else { (rd, b, a) }); }
            }
            for (x, _) in dabei.iter().enumerate().filter(|p| !*p.1) { out.extend(rundenplan(&g[x], s - 1).into_iter().filter(|p| p.0 == k).map(|(_, a, b)| (rd, a, b))); }
        }
    }
    // an even number of divisions never has a free one: both round robins come at the end
    let ab = s * bloecke;
    let rest = if g.len() % 2 == 1 { s - 1..2 * (s - 1) } else { 0..2 * (s - 1) };
    for x in g { out.extend(rundenplan(x, rest.end).into_iter().filter(|p| rest.contains(&p.0)).map(|(r, a, b)| (ab + r - rest.start, a, b))); }
    Some(out)
}

impl World {
    /// The tournaments of the coming season by the file.
    fn turnier_regeln(&self, l: usize) -> Vec<TurnierRegel> {
        let jahr = crate::date::START_YEAR + self.season as i32;
        self.regel_liga(l).map(|g| g.turnier.iter().filter(|t| t.saison.first().is_none_or(|&a| jahr >= a) && t.saison.get(1).is_none_or(|&b| jahr <= b)).cloned().collect()).unwrap_or_default()
    }
    /// The clubs of a league in the groups of an [[land.liga.einteilung]].
    fn einteilen(&self, l: usize, name: &str) -> Vec<(String, Vec<usize>)> {
        let Some(e) = self.regel_liga(l).and_then(|g| g.einteilung.iter().find(|e| e.name == name)) else { return vec![] };
        let mut out: Vec<(String, Vec<usize>)> = e.gruppen.iter().map(|g| (g.name.clone(), vec![])).collect();
        let mut rest = vec![];
        for &c in &self.leagues[l].teams {
            match e.gruppen.iter().position(|g| g.vereine.iter().any(|v| heisst(&self.clubs[c].name, v))) { Some(i) => out[i].1.push(c), None => rest.push(c) }
        }
        for c in rest { if let Some(g) = out.iter_mut().min_by_key(|g| g.1.len()) { g.1.push(c); } }
        out.retain(|g| !g.1.is_empty());
        out
    }
    /// The season's tournaments and their fixtures; false: the league has none (one table, ligaregeln.rs).
    pub(crate) fn turniere_ansetzen(&mut self, l: usize) -> bool {
        self.leagues[l].turniere.clear();
        let regeln = self.turnier_regeln(l);
        if regeln.is_empty() || self.leagues[l].teams.len() < 4 { return false; }
        let mut ts = self.leagues[l].teams.clone();
        self.shuffle_pub(&mut ts);
        // fixed derby partners first ("Independiente" is the shorter name, not Independiente Rivadavia): the circle method pairs the first with the last, the second with the last but one …
        let derbys = self.regel_liga(l).map(|g| g.derbys.clone()).unwrap_or_default();
        let mut paare: Vec<(usize, usize)> = vec![];
        for d in &derbys { let f = |x: &str| ts.iter().copied().filter(|&c| heisst(&self.clubs[c].name, x)).min_by_key(|&c| self.clubs[c].name.len()); if let (Some(a), Some(b)) = (f(&d[0]), f(&d[1])) { paare.push((a, b)); } }
        if !derbys.is_empty() {
            let rest: Vec<usize> = ts.iter().copied().filter(|c| !paare.iter().any(|p| p.0 == *c || p.1 == *c)).collect();
            paare.extend(rest.chunks(2).filter(|p| p.len() == 2).map(|p| (p[0], p[1])));
            self.shuffle_pub(&mut paare);
            let mitte = if rest.len() % 2 == 1 { rest.last().copied() } else { None };
            ts = paare.iter().map(|p| p.0).chain(mitte).chain(paare.iter().rev().map(|p| p.1)).collect();
        }
        let n = ts.len();
        let runden = |r: &TurnierRegel| if r.durchgaenge > 0 { r.durchgaenge * runden_je_durchgang(n) } else { r.spieltage };
        let gesamt: usize = regeln.iter().filter(|r| r.plan.is_empty()).map(runden).sum();
        let grund = rundenplan(&ts, gesamt);
        let (mut turniere, mut fixtures): (Vec<Turnier>, Vec<Fixture>) = (vec![], vec![]);
        let mut ab = 0;
        for r in regeln {
            let gruppen = self.einteilen(l, &r.einteilung);
            let mut g: Vec<Vec<usize>> = gruppen.iter().map(|x| x.1.clone()).collect();
            for x in g.iter_mut() { self.shuffle_pub(x); }
            let k = runden(&r);
            let innen = |g: &[Vec<usize>], d: usize| -> Vec<(usize, usize, usize)> { g.iter().flat_map(|x| rundenplan(x, d * runden_je_durchgang(x.len()))).collect() };
            let plan: Vec<(usize, usize, usize)> = match (r.plan.as_str(), g.len()) {
                ("gruppe", 1..) => innen(&g, r.durchgaenge.max(1)),
                ("quer", 2) => quer(&g[0], &g[1], r.spieltage),
                ("gruppe_quer", 2) => {
                    let mut v = innen(&g, 2);
                    let m = v.iter().map(|p| p.0 + 1).max().unwrap_or(0);
                    // groups of two sizes cannot all play the same number (USL 13 and 12 clubs: 29 to 31 for 30)
                    let q = r.spieltage.saturating_sub(g[0].len() + g[1].len() - 2);
                    v.extend(quer(&g[0], &g[1], q).into_iter().map(|(d, h, a)| (m + d, h, a)));
                    // the rounds against the other group lie evenly between the others
                    let mut folge: Vec<(usize, usize)> = (0..m).map(|i| (2 * i * q.max(1), i)).chain((0..q).map(|i| ((2 * i + 1) * m, m + i))).collect();
                    folge.sort();
                    let platz: std::collections::HashMap<usize, usize> = folge.iter().enumerate().map(|(i, x)| (x.1, i)).collect();
                    v.into_iter().map(|(d, h, a)| (platz[&d], h, a)).collect()
                }
                ("divisionen", _) => divisionen(&g, self.season as usize).unwrap_or_else(|| rundenplan(&ts, r.spieltage)),
                // more rounds than one round robin (Colombia: 19 and a derby day): each tournament a whole one, home and
                // away swapped in the second, the derby day in its middle
                _ if k > runden_je_durchgang(n) && r.durchgaenge == 0 => {
                    let e = runden_je_durchgang(n);
                    let start = (turniere.len() % 2) * e;
                    rundenplan(&ts, start + k).into_iter().filter(|p| p.0 >= start).map(|(d, h, a)| (d - start, h, a)).map(|(d, h, a)| (if d >= e { e / 2 + d - e } else if d >= e / 2 { d + k - e } else { d }, h, a)).collect()
                }
                _ => {
                    let teil: Vec<_> = grund.iter().filter(|p| (ab..ab + k).contains(&p.0)).map(|p| (p.0 - ab, p.1, p.2)).collect();
                    ab += k;
                    // the derby round (the plan's first and last) into the middle of its half
                    let schub = if paare.is_empty() { 0 } else if turniere.is_empty() { k / 2 } else { k.div_ceil(2) };
                    teil.into_iter().map(|(d, h, a)| ((d + schub) % k, h, a)).collect()
                }
            };
            let anzahl = plan.iter().map(|p| p.0 + 1).max().unwrap_or(0);
            let ko = r.runden.iter().map(PoRunde::tage).sum::<usize>() + 2 * r.gesamtfinale as usize;
            let mut tage = self.turnier_tage(&r, anzahl + ko);
            let ko_tage = tage.split_off(anzahl.min(tage.len()));
            fixtures.extend(plan.into_iter().filter_map(|(d, h, a)| Some(Fixture { day: *tage.get(d)?, h, a, hg: -1, ag: -1, zeit: 0 })));
            let von = turniere.last().map_or(0, |t: &Turnier| t.bis + 1);
            turniere.push(Turnier { regel: r, gruppen, von, bis: crate::date::SEASON_DAYS, tage, ko_tage, ..Default::default() });
        }
        // the border between two tournaments: halfway, so a match put off by a day or two stays in its own
        for i in 1..turniere.len() {
            let (a, b) = (turniere[i - 1].tage.last().copied().unwrap_or(0), turniere[i].tage.first().copied().unwrap_or(0));
            turniere[i - 1].bis = (a + b) / 2;
            turniere[i].von = (a + b) / 2 + 1;
        }
        self.leagues[l].fixtures = fixtures;
        self.leagues[l].turniere = turniere;
        true
    }
    /// `n` match days between the first and the last day of the tournament, weekends first.
    fn turnier_tage(&self, r: &TurnierRegel, n: usize) -> Vec<u32> {
        let tag = |s: &str| tag_lesen(s);
        let von = tag(&r.von).unwrap_or(LEAGUE_START);
        let bis = tag(&r.ende).filter(|&b| b > von).unwrap_or(LEAGUE_END);
        let pause = r.pause.first().and_then(|a| tag(a)).zip(r.pause.get(1).and_then(|b| tag(b)));
        let v = World::match_days_in(n, von, bis, pause, &self.pausen());
        // match_days_in leaves the window when it is too full: then every few days inside it
        if v.len() == n && v.first().is_some_and(|&d| d >= von) && v.last().is_some_and(|&d| d <= bis) && v.windows(2).all(|w| w[0] < w[1]) { return v; }
        let pausen: Vec<(u32, u32)> = self.pausen().iter().copied().chain(pause).collect();
        let frei: Vec<u32> = (von..=bis).filter(|d| !pausen.iter().any(|(a, b)| d >= a && d <= b)).collect();
        (0..n).filter_map(|i| frei.get(i * frei.len().saturating_sub(1) / n.saturating_sub(1).max(1)).copied()).collect()
    }
    /// The table of one tournament, of one of its groups; divisions count only the matches among themselves.
    pub fn turnier_tabelle(&self, l: usize, t: usize, gruppe: Option<usize>) -> Vec<Row> {
        let Some(tu) = self.leagues[l].turniere.get(t) else { return self.table(l) };
        let g = gruppe.and_then(|g| tu.gruppen.get(g)).map(|g| &g.1);
        let innen = g.filter(|_| tu.regel.quali == crate::id("gruppensieger"));
        let mut v = self.tabelle_teil(l, &|f: &Fixture| (tu.von..=tu.bis).contains(&f.day) && innen.is_none_or(|g| g.contains(&f.h) && g.contains(&f.a)));
        if let Some(g) = g { v.retain(|r| g.contains(&r.club)); }
        v
    }
    /// The tables a league page offers: every tournament (and each of its groups), then the whole season. Empty: one only.
    pub fn tabellen_ansichten(&self, l: usize) -> Vec<(String, Option<usize>, Option<usize>)> {
        let ts = &self.leagues[l].turniere;
        let mut out = vec![];
        for (t, tu) in ts.iter().enumerate() {
            let n = &tu.regel.name;
            for (g, x) in tu.gruppen.iter().enumerate() { out.push((if ts.len() > 1 { format!("{n} · {}", x.0) } else { x.0.clone() }, Some(t), Some(g))); }
            if tu.gruppen.is_empty() || tu.regel.quali == crate::id("gruppensieger") { if ts.len() > 1 { out.push((n.clone(), Some(t), None)); } }
        }
        if !out.is_empty() { out.push((crate::inhalt::t("ui.tabelle.ganze_saison").into(), None, None)); }
        out
    }
    /// The clubs of a tournament's table on a place for the title round (a division: its winner).
    pub fn turnier_plaetze(&self, l: usize, t: usize, gruppe: Option<usize>) -> Vec<usize> {
        let r = &self.leagues[l].turniere[t].regel;
        if r.runden.is_empty() { return vec![]; }
        if let (Some(g), true) = (gruppe, r.quali == crate::id("gruppensieger")) { return self.turnier_tabelle(l, t, Some(g)).iter().take(1).map(|r| r.club).collect(); }
        self.endrunde_feld(l, t).0
    }
    /// The clubs on a relegation place where that is not simply the bottom of the table.
    pub fn absteiger_zone(&self, l: usize, n: usize) -> Option<Vec<usize>> {
        (n > 0 && self.regel_liga(l).is_some_and(|g| !g.abstieg.is_empty())).then(|| self.absteiger(l, &self.table(l), n))
    }
    /// The tournament running now, else the last one.
    pub fn turnier_jetzt(&self, l: usize) -> Option<usize> { let t = &self.leagues[l].turniere; t.iter().position(|t| t.meister.is_none()).or(t.len().checked_sub(1)) }
    /// Did the club win the league's title or one of its tournaments this season?
    pub fn ist_meister(&self, l: usize, c: usize) -> bool { self.leagues[l].turniere.iter().any(|t| t.meister == Some(c)) || self.meister(l) == Some(c) }
    /// Clubs of the title round in seed order.
    pub fn endrunde_feld(&self, l: usize, t: usize) -> (Vec<usize>, Vec<usize>) {
        let tu = &self.leagues[l].turniere[t];
        let k = tu.regel.plaetze;
        let tab: Vec<usize> = self.turnier_tabelle(l, t, None).iter().map(|r| r.club).collect();
        let gruppe = |g: usize| -> Vec<usize> { self.turnier_tabelle(l, t, Some(g)).iter().map(|r| r.club).collect() };
        let auf = |v: &[usize]| -> Vec<usize> { setzbaum(v.len()).into_iter().map(|i| v.get(i).copied().unwrap_or(FREI)).collect() };
        if tu.regel.quali == crate::id("je_gruppe") && tu.gruppen.len() > 1 {
            // each group its own half of the bracket; the halves have to be equally deep
            let v: Vec<Vec<usize>> = (0..tu.gruppen.len()).map(|g| gruppe(g).into_iter().take(k).collect()).collect();
            let mut teams: Vec<usize> = v.iter().flatten().copied().collect();
            teams.sort_by_key(|c| tab.iter().position(|x| x == c));
            let tief = v.iter().map(|x| x.len().next_power_of_two()).max().unwrap_or(1);
            return (teams, v.iter().flat_map(|x| { let mut b = auf(x); b.resize(tief, FREI); b }).collect());
        }
        if let (true, [_, _]) = (tu.regel.quali == crate::id("ueber_kreuz"), &tu.gruppen[..]) {
            // two groups, three clubs each (Panama): 1st A - (2nd B - 3rd A), 1st B - (2nd A - 3rd B)
            let (a, b) = (gruppe(0), gruppe(1));
            let c = |v: &[usize], i: usize| v.get(i).copied().unwrap_or(FREI);
            let baum = vec![c(&a, 0), FREI, c(&b, 1), c(&a, 2), c(&b, 0), FREI, c(&a, 1), c(&b, 2)];
            // winners, then runners-up: that decides who is at home
            let teams = (0..3).flat_map(|i| [c(&a, i), c(&b, i)]).filter(|&x| x != FREI).collect();
            return (teams, baum);
        }
        let mut teams: Vec<usize> = if tu.regel.quali == crate::id("gruppensieger") { (0..tu.gruppen.len()).filter_map(|g| gruppe(g).first().copied()).take(k).collect() } else { vec![] };
        for &c in &tab { if teams.len() < k && !teams.contains(&c) { teams.push(c); } }
        teams.sort_by_key(|c| tab.iter().position(|x| x == c));
        let baum = auf(&teams);
        (teams, baum)
    }
    /// Every match of a tournament is played: its title round starts. Returns true when it did.
    pub(crate) fn turniere_pruefen(&mut self, l: usize) -> bool {
        let Some(t) = self.leagues[l].turniere.iter().position(|t| t.meister.is_none()) else { return false };
        let tu = &self.leagues[l].turniere[t];
        if !tu.cup.is_empty() { return false; }
        let mut fx = self.leagues[l].fixtures.iter().filter(|f| (tu.von..=tu.bis).contains(&f.day)).peekable();
        if fx.peek().is_none() || fx.any(|f| f.hg < 0) { return false; }
        if tu.regel.runden.is_empty() {
            let v = self.turnier_tabelle(l, t, None);
            if let Some(m) = v.first() { let z = v.get(1).map(|r| r.club); self.turnier_entschieden(l, t, m.club, z); }
            return false;
        }
        let (teams, baum) = self.endrunde_feld(l, t);
        let lg = &self.leagues[l];
        let name = crate::tf!("ui.ligaregeln.endrunde", if lg.turniere.len() > 1 { format!("{} – {}", lg.anzeige(), tu.regel.name) } else { lg.anzeige() });
        // an older schedule or matches put off: the title round starts two days from now at the earliest
        let mut days = tu.ko_tage.clone();
        let mut frueh = self.day + 2;
        for d in days.iter_mut() { *d = (*d).max(frueh); frueh = *d + 3; }
        let key = lg.key.clone();
        let tu = &mut self.leagues[l].turniere[t];
        (tu.cup, tu.baum) = (name.clone(), baum);
        self.cups.push(crate::cups::Cup { name, key, kind: 4, country: String::new(), teams, fx: vec![], stage: 0, alive: vec![], winner: None, days, lauf: None });
        let ci = self.cups.len() - 1;
        if self.leagues[l].turniere[t].regel.runden[0].spiel == crate::id("gruppen") { self.turnier_gruppen(ci, l, t); } else { self.turnier_runde(ci, l, t); }
        true
    }
    /// The league and tournament a title round belongs to; None: one of the old format.
    pub(crate) fn turnier_von(&self, ci: usize) -> Option<(usize, usize)> {
        let c = &self.cups[ci];
        let l = self.leagues.iter().position(|x| x.key == c.key)?;
        Some((l, self.leagues[l].turniere.iter().position(|t| !t.cup.is_empty() && t.cup == c.name)?))
    }
    /// Two groups instead of quarter- and semi-finals (Colombia's cuadrangulares): the two best clubs head one each, the
    /// others are drawn; home and away, the group winners play the final. Turnier::baum holds one group after the other.
    fn turnier_gruppen(&mut self, ci: usize, l: usize, t: usize) {
        let teams = self.cups[ci].teams.clone();
        let mut rest = teams[2.min(teams.len())..].to_vec();
        self.shuffle_pub(&mut rest);
        let h = rest.len() / 2;
        let g: Vec<Vec<usize>> = [&rest[..h], &rest[h..]].iter().enumerate().map(|(i, r)| teams.get(i).copied().into_iter().chain(r.iter().copied()).collect()).collect();
        let days = self.cups[ci].days.clone();
        let mut busy = self.busy_days();
        for x in &g { for (rd, a, b) in rundenplan(x, 2 * runden_je_durchgang(x.len())) { self.add_fx(ci, &mut busy, a, b, days.get(rd).or(days.last()).copied().unwrap_or(self.day + 2), rd.min(9) as u8, 0, false); } }
        self.cups[ci].stage = 0;
        self.leagues[l].turniere[t].baum = g.concat();
    }
    /// The ties of the round in Turnier::baum; a round of byes only is skipped.
    fn turnier_runde(&mut self, ci: usize, l: usize, t: usize) {
        let r = self.leagues[l].turniere[t].regel.clone();
        let mut baum = self.leagues[l].turniere[t].baum.clone();
        while baum.len() > 1 && baum.chunks(2).all(|p| p.contains(&FREI)) { baum = baum.chunks(2).map(|p| p[0].min(p[1])).collect(); }
        self.leagues[l].turniere[t].baum = baum.clone();
        let tiefe = baum.len().trailing_zeros() as usize;
        let i = r.runden.len().saturating_sub(tiefe);
        let art = r.runden.get(i).cloned().unwrap_or_default();
        let gross = tiefe == 1 && r.gesamtfinale && self.cups[ci].fx.iter().any(|x| x.stage == 33);
        let tag = r.runden[..if gross { r.runden.len() } else { i }].iter().map(PoRunde::tage).sum::<usize>();
        let zwei = art.tage() == 2;
        // stages as in the old title rounds: 20/30 last 16, 21/31 quarter-finals, 22/32 semi-finals, 34/33 the final;
        // a round before the last 16 (wild cards) shifts them all by one (Cup::endrunden_stufe)
        let vor = (setzbaum(self.cups[ci].teams.len()).len() > 16) as u8;
        let stage = match (tiefe, zwei) { _ if gross => 34, (1, false) => 34, (1, true) => 33, (_, z) => (if z { 34 } else { 24 }) + vor - tiefe as u8 };
        let c = &mut self.cups[ci];
        c.stage = stage;
        c.alive = baum.chunks(2).filter(|p| p.contains(&FREI)).map(|p| p[0].min(p[1])).filter(|&x| x != FREI).collect();
        let (seed, days) = (c.teams.clone(), c.days.clone());
        let heute = self.day + 2;
        let d = |k: usize| days.get(tag + k).or(days.last()).copied().unwrap_or(heute).max(heute);
        let mut busy = self.busy_days();
        for p in baum.chunks(2).filter(|p| !p.contains(&FREI)) {
            let platz = |c: usize| seed.iter().position(|x| *x == c);
            let (a, b) = if platz(p[0]) <= platz(p[1]) { (p[0], p[1]) } else { (p[1], p[0]) };
            if zwei { self.add_fx(ci, &mut busy, b, a, d(0), stage, 1, false); self.add_fx(ci, &mut busy, a, b, d(1), stage, 2, false); }
            else { self.add_fx(ci, &mut busy, a, b, d(0), stage, 0, art.spiel == crate::id("neutral")); }
            if let Some(x) = self.cups[ci].fx.last_mut() { x.remis = art.remis_code(); }
        }
    }
    /// A round is played: the winners in the bracket's order (or seeded anew) into the next, or the title is decided.
    pub(crate) fn turnier_weiter(&mut self, ci: usize, l: usize, t: usize) {
        let st = self.cups[ci].stage;
        let baum = std::mem::take(&mut self.leagues[l].turniere[t].baum);
        let gruppen = st < 10;
        let seed = self.cups[ci].teams.clone();
        let mut neu: Vec<usize> = if gruppen {
            // level on points, the head of the group goes through; then goal difference and goals
            let tab = self.cup_table(ci);
            baum.chunks(baum.len().div_ceil(2)).filter_map(|g| tab.iter().filter(|r| g.contains(&r.club)).max_by_key(|r| (r.pts, r.club == g[0], r.gf - r.ga, r.gf)).map(|r| r.club)).collect()
        } else { baum.chunks(2).map(|p| if p.contains(&FREI) { p[0].min(p[1]) } else { self.winner_of(ci, st, p[0], p[1]) }).collect() };
        if let [w] = neu[..] {
            // the first of the table did not win: the grand final (stage 34, two legs)
            if self.leagues[l].turniere[t].regel.gesamtfinale && st != 34 && seed[0] != w {
                self.leagues[l].turniere[t].baum = vec![seed[0], w];
                self.turnier_runde(ci, l, t);
                return;
            }
            let zweiter = baum.iter().copied().find(|&c| c != w && c != FREI);
            self.cups[ci].winner = Some(w);
            self.cups[ci].alive = vec![w];
            self.turnier_entschieden(l, t, w, zweiter);
            return;
        }
        if self.leagues[l].turniere[t].regel.neu_setzen {
            neu.sort_by_key(|c| seed.iter().position(|x| x == c).unwrap_or(FREI));
            neu = setzbaum(neu.len()).into_iter().map(|i| neu[i]).collect();
        }
        self.leagues[l].turniere[t].baum = neu;
        self.turnier_runde(ci, l, t);
    }
    /// A tournament has its winner: a title of its own when the season has several; the last one names the champion,
    /// unless the annual table does (Argentina).
    fn turnier_entschieden(&mut self, l: usize, t: usize, m: usize, zweiter: Option<usize>) {
        let lg = &mut self.leagues[l];
        (lg.turniere[t].meister, lg.turniere[t].zweiter) = (Some(m), zweiter);
        let (mehrere, name) = (lg.turniere.len() > 1, format!("{} – {}", lg.name, lg.turniere[t].regel.name));
        let letzter = lg.turniere.iter().all(|t| t.meister.is_some());
        if mehrere { self.titles.push(crate::cups::Title { season: self.season, comp: name, club: m }); }
        if letzter && !self.jahresmeister(l) { self.leagues[l].meister = Some(m); }
        // Argentina, Mexico: each tournament counts its own yellows
        if self.regel_liga(l).and_then(|r| r.gelb.as_ref()).is_some_and(|g| g.turnier_loescht) { let t = self.leagues[l].teams.clone(); self.gelbe_loeschen(crate::id("liga"), Some(&t)); }
    }
    /// Is the annual table a title of its own (Campeón de Liga)?
    pub(crate) fn jahresmeister(&self, l: usize) -> bool { self.regel_liga(l).is_some_and(|g| g.jahresmeister) }
    /// Points per match over this season and the two before (`abstieg` "schnitt_2": the one before) in the same league
    /// (promedio); a career starts with its own.
    pub fn punkteschnitt(&self, l: usize, r: &Row) -> f32 {
        let jahre = if self.regel_liga(l).is_some_and(|g| g.abstieg == crate::id("schnitt_2")) { 2 } else { 3 };
        let (mut pts, mut p) = (r.pts, r.p);
        for a in self.archiv.iter().filter(|a| a.liga == l && a.season < self.season && a.season + jahre > self.season) { if let Some(x) = a.tabelle.iter().find(|x| x.club == r.club) { pts += x.pts; p += x.p; } }
        pts as f32 / p.max(1) as f32
    }
    /// The clubs going down, the first to go first: the bottom of the table, or by `abstieg` in the file the lowest
    /// averages ("schnitt": all; "schnitt_tabelle": one of them, the others by the annual table).
    pub fn absteiger(&self, l: usize, tabelle: &[Row], n: usize) -> Vec<usize> {
        let art = self.regel_liga(l).map(|g| g.abstieg.as_str()).unwrap_or("");
        let mut schnitt: Vec<(f32, usize)> = tabelle.iter().rev().map(|r| (self.punkteschnitt(l, r), r.club)).collect();
        schnitt.sort_by(|a, b| a.0.total_cmp(&b.0)); // stable: level averages, the lower place goes
        let mut out: Vec<usize> = schnitt.iter().map(|x| x.1).take(if art == crate::id("schnitt") || art == crate::id("schnitt_2") { n } else if art == crate::id("schnitt_tabelle") { n.min(1) } else { 0 }).collect();
        for r in tabelle.iter().rev() { if out.len() < n && !out.contains(&r.club) { out.push(r.club); } }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The biggest league of the test world as the first league of a country, with `n` clubs.
    fn liga_in(land: &str, n: usize) -> (World, usize) {
        let mut w = testwelt(11);
        let l = 0;
        let mut alle: Vec<usize> = w.leagues.iter().flat_map(|x| x.teams.clone()).collect();
        alle.truncate(n);
        for x in w.leagues.iter_mut() { x.teams.retain(|t| !alle.contains(t)); }
        for &t in &alle { w.clubs[t].league = l; }
        let nr = w.ligaregeln.land.iter().find(|x| x.code == land).unwrap().pes_land;
        let lg = &mut w.leagues[l];
        (lg.teams, lg.land_nr, lg.land, lg.stufe, lg.ueber, lg.key) = (alle, nr, format!("Land {land}"), 1, None, "FL_TEST_LEAGUE".into());
        (w, l)
    }
    fn tag_spielen(w: &mut World, l: usize, d: u32) {
        w.day = d;
        for f in w.leagues[l].fixtures.iter_mut().filter(|f| f.day == d) { (f.hg, f.ag) = (((f.h * 7 + f.a) % 4) as i8, ((f.a * 5 + f.h) % 3) as i8); }
        w.endrunden_pruefen();
        for ci in 0..w.cups.len() { for fi in 0..w.cups[ci].fx.len() { let x = &w.cups[ci].fx[fi]; if x.f.day == d && x.f.hg < 0 { let mut r = MatchResult { h: x.f.h, a: x.f.a, hg: ((x.f.h + d as usize) % 3) as u8, ag: ((x.f.a + d as usize) % 3) as u8, ..Default::default() }; w.finish_cup_match(ci, fi, &mut r); } } }
        w.cup_progress();
    }
    /// Plays the league's season day by day with made-up results; returns its title rounds.
    fn spielen(w: &mut World, l: usize) -> Vec<crate::cups::Cup> {
        for d in 0..crate::date::SEASON_DAYS { tag_spielen(w, l, d); }
        w.cups.iter().filter(|c| c.kind == 4 && c.key == w.leagues[l].key).cloned().collect()
    }
    fn je_verein(w: &World, l: usize, t: usize) -> Vec<usize> {
        let tu = &w.leagues[l].turniere[t];
        w.leagues[l].teams.iter().map(|&c| w.leagues[l].fixtures.iter().filter(|f| (tu.von..=tu.bis).contains(&f.day) && (f.h == c || f.a == c)).count()).collect()
    }
    /// Nobody plays twice on a day, and home and away matches stay close to even.
    fn plan_pruefen(w: &World, l: usize) {
        let mut tage = std::collections::HashSet::new();
        for f in &w.leagues[l].fixtures { assert!(tage.insert((f.h, f.day)) && tage.insert((f.a, f.day)), "one match a day"); }
        for &c in &w.leagues[l].teams {
            let (h, a) = w.leagues[l].fixtures.iter().fold((0i32, 0i32), |x, f| (x.0 + (f.h == c) as i32, x.1 + (f.a == c) as i32));
            assert!((h - a).abs() <= 4, "home {h}, away {a}");
        }
    }
    #[test]
    fn setzbaum_wie_im_reglement() {
        assert_eq!(setzbaum(8), vec![0, 7, 3, 4, 1, 6, 2, 5]);
        assert_eq!(setzbaum(6), vec![0, FREI, 3, 4, 1, FREI, 2, 5], "1st and 2nd wait in the semi-finals");
        assert_eq!(setzbaum(16)[..4], [0, 15, 7, 8]);
    }
    /// Liga MX: 17 match days twice, home and away swapped, two Liguillas of eight and two champions.
    #[test]
    fn mexiko_apertura_und_clausura() {
        let (mut w, l) = liga_in("MEX", 18);
        w.make_fixtures(l);
        assert_eq!(w.leagues[l].fixtures.len(), 2 * 17 * 9);
        assert!((0..2).all(|t| je_verein(&w, l, t).iter().all(|&n| n == 17)));
        plan_pruefen(&w, l);
        let paare: std::collections::HashSet<(usize, usize)> = w.leagues[l].fixtures.iter().map(|f| (f.h, f.a)).collect();
        assert_eq!(paare.len(), 2 * 17 * 9, "each pair once at either club");
        let c = spielen(&mut w, l);
        assert_eq!(c.iter().map(|c| c.fx.len()).collect::<Vec<_>>(), vec![14, 14]);
        let t = &w.leagues[l].turniere;
        assert!(c[0].fx.iter().map(|x| x.f.day).max().unwrap() < t[1].tage[0], "the Apertura ends before the Clausura starts");
        assert_eq!((t[0].meister, t[1].meister), (c[0].winner, c[1].winner));
        assert_eq!(w.leagues[l].meister, c[1].winner);
        assert_eq!(w.titles.iter().filter(|x| x.comp.starts_with(&w.leagues[l].name)).count(), 2);
        // for the awards each is half a league title, before and after the season's end
        let teile = |w: &World| w.saison_titel().iter().filter(|x| x.1 == 0 && w.leagues[l].teams.contains(&x.0)).map(|x| x.2).collect::<Vec<_>>();
        assert_eq!(teile(&w), [0.5, 0.5]);
        w.season_honours();
        assert_eq!(teile(&w), [0.5, 0.5]);
        assert_eq!(w.titles.iter().filter(|x| x.comp.starts_with(&w.leagues[l].name)).count(), 2, "no third title at the season's end");
        assert_eq!(w.titel_art(&format!("{} – Apertura", w.leagues[l].name)), Some(0));
        // seeded anew: the best club left always meets the worst left
        let halb: Vec<usize> = c[0].fx.iter().filter(|x| x.stage == 32 && x.leg == 2).flat_map(|x| [x.f.h, x.f.a]).collect();
        let mut nach: Vec<usize> = halb.clone();
        nach.sort_by_key(|k| c[0].teams.iter().position(|x| x == k));
        assert!(halb == vec![nach[0], nach[3], nach[1], nach[2]], "{halb:?} {nach:?}");
    }
    /// A watched league of the own country starts playing in a running season (beobachten.rs): both halves still get a champion.
    #[test]
    fn beobachtete_liga_steigt_mitten_in_der_saison_ein() {
        let (mut w, l) = liga_in("MEX", 18);
        w.leagues[l].beobachten = true;
        w.make_fixtures(l);
        assert!(w.leagues[l].fixtures.is_empty() && w.leagues[l].turniere.is_empty());
        w.day = 231;
        let own = w.leagues[l].teams[0];
        w.eigenes_land_spielen(own);
        assert!(w.leagues[l].fixtures.iter().all(|f| (f.hg >= 0) == (f.day < 231)));
        for d in 231..crate::date::SEASON_DAYS { tag_spielen(&mut w, l, d); }
        assert!(w.leagues[l].turniere.len() == 2 && w.leagues[l].turniere.iter().all(|t| t.meister.is_some()));
    }
    /// Argentina: 15 and 15 match days with the derby twice, the best 16 after each, annual champion, two ways down.
    #[test]
    fn argentinien_zwei_haelften_ohne_zonen() {
        let (mut w, l) = liga_in("ARG", 30);
        let (boca, river) = (w.leagues[l].teams[3], w.leagues[l].teams[20]);
        w.clubs[boca].name = "Boca Juniors".into();
        w.clubs[river].name = "River Plate".into();
        w.make_fixtures(l);
        assert!((0..2).all(|t| je_verein(&w, l, t).iter().all(|&n| n == 15)));
        plan_pruefen(&w, l);
        let derby: Vec<(usize, usize)> = w.leagues[l].fixtures.iter().filter(|f| [f.h, f.a].contains(&boca) && [f.h, f.a].contains(&river)).map(|f| (f.h, f.a)).collect();
        assert!(derby.len() == 2 && derby[0] == (derby[1].1, derby[1].0), "the derby in each half: {derby:?}");
        let c = spielen(&mut w, l);
        assert_eq!(c.iter().map(|c| (c.teams.len(), c.fx.len())).collect::<Vec<_>>(), vec![(16, 15); 2]);
        assert!(c[0].fx.iter().all(|x| x.neutral == (x.stage == 34 || x.stage == 22)), "semi-finals and final on neutral ground");
        let tab = w.table(l);
        assert_eq!(w.meister(l), Some(tab[0].club), "Campeón de Liga: the annual table");
        assert_eq!(w.saison_titel().iter().filter(|x| x.1 == 0 && w.leagues[l].teams.contains(&x.0)).map(|x| x.2).sum::<f32>(), 2.0, "for the awards: two halves and the annual table");
        // the average over three seasons sends one down, the annual table the other
        let gut = tab[29].club;
        let arm = tab[10].club;
        w.archiv.push(LigaArchiv { season: 0, liga: l, tabelle: tab.iter().map(|r| Row { club: r.club, p: 30, pts: if r.club == arm { 5 } else { 40 }, ..Default::default() }).collect(), ..Default::default() });
        w.season = 1;
        assert_eq!(w.absteiger(l, &tab, 2), vec![arm, gut]);
    }
    /// MLS: the rest of 2026 across the conferences, the sprint inside them, from 2027/28 five divisions.
    #[test]
    fn mls_sprint_und_divisionen() {
        let (mut w, l) = liga_in("USA", 30);
        w.make_fixtures(l);
        assert_eq!(w.leagues[l].turniere.len(), 2);
        assert!(je_verein(&w, l, 0).iter().all(|&n| n == 15) && je_verein(&w, l, 1).iter().all(|&n| n == 14));
        plan_pruefen(&w, l);
        let c = spielen(&mut w, l);
        assert_eq!(c.iter().map(|c| (c.teams.len(), c.fx.len())).collect::<Vec<_>>(), vec![(18, 17), (16, 15)]);
        let g = w.leagues[l].turniere[1].gruppen.clone();
        assert_eq!(g.iter().map(|x| x.1.len()).collect::<Vec<_>>(), vec![15, 15]);
        let f = c[1].fx.iter().find(|x| x.stage == 34).unwrap();
        assert!(g[0].1.contains(&f.f.h) != g[0].1.contains(&f.f.a), "East against West for the MLS Cup");
        w.season = 1;
        w.cups.clear();
        w.make_fixtures(l);
        assert_eq!(w.leagues[l].turniere.len(), 1);
        assert!(je_verein(&w, l, 0).iter().all(|&n| n == 34));
        plan_pruefen(&w, l);
        let t = w.leagues[l].turniere[0].clone();
        for x in &t.gruppen { for &a in &x.1 { let n = w.leagues[l].fixtures.iter().filter(|f| (f.h == a && x.1.contains(&f.a)) || (f.a == a && x.1.contains(&f.h))).count(); assert_eq!((x.1.len(), n), (6, 10)); } }
        let c = spielen(&mut w, l);
        assert_eq!((c[0].teams.len(), c[0].fx.len()), (16, 16 + 8 + 2 + 1));
        assert!(t.gruppen.iter().enumerate().all(|(g, _)| c[0].teams.contains(&w.turnier_tabelle(l, 0, Some(g))[0].club)), "every division winner is in");
        assert_eq!(w.leagues[l].meister, c[0].winner);
    }
    /// USL Championship: 30 matches, the best eight of each conference, East against West in the final.
    #[test]
    fn usl_mit_conferences() {
        let (mut w, l) = liga_in("USA", 25);
        w.leagues[l].stufe = 2;
        w.make_fixtures(l);
        assert_eq!(w.leagues[l].turniere.len(), 1);
        assert_eq!(w.leagues[l].turniere[0].gruppen.iter().map(|g| g.1.len()).collect::<Vec<_>>(), vec![13, 12]);
        let n = je_verein(&w, l, 0);
        assert!(n.iter().all(|&n| (29..=31).contains(&n)), "{n:?}");
        plan_pruefen(&w, l);
        let c = spielen(&mut w, l);
        assert_eq!((c.len(), c[0].teams.len(), c[0].fx.len()), (1, 16, 15));
        assert!(c[0].fx.iter().all(|x| !x.neutral), "at the higher seed, the final too");
    }
    /// Every country with several tournaments plays its season to the end with a champion each, whatever the club count.
    #[test]
    fn alle_turniere_laufen_durch() {
        let laender: Vec<(String, usize)> = crate::ligaregeln::eingebaut().land.iter().flat_map(|x| x.liga.iter().filter(|g| g.stufe == 1 && !g.turnier.is_empty()).map(|g| (x.code.clone(), g.vereine.unwrap_or(12)))).collect();
        assert!(laender.len() >= 9);
        for (code, n) in laender {
            for n in [n, n - 2, n - 1] {
                let (mut w, l) = liga_in(&code, n);
                w.make_fixtures(l);
                plan_pruefen(&w, l);
                let c = spielen(&mut w, l);
                let t = &w.leagues[l].turniere;
                assert!(t.len() == 2 && t.iter().all(|t| t.meister.is_some() && t.zweiter.is_some() && t.zweiter != t.meister), "{code} {n}");
                assert!(c[0].fx.iter().map(|x| x.f.day).max().unwrap() < t[1].tage[0], "{code} {n}: the first title round ends in time");
                assert!(c[1].fx.iter().all(|x| x.f.day < crate::date::SEASON_DAYS - 2), "{code} {n}");
                if code == "CRC" { for c in &c { assert_eq!(c.fx.iter().any(|x| x.stage == 34), c.fx.iter().filter(|x| x.stage == 33).all(|_| { let f = c.fx.iter().find(|x| x.stage == 33 && x.leg == 2).unwrap(); w_sieger(&w, c, f) != c.teams[0] }), "grand final only when the leader did not win"); } }
                if code == "COL" { assert!(c.iter().all(|c| c.fx.iter().filter(|x| x.stage < 10).count() == 24 && c.fx.iter().filter(|x| x.stage == 33).count() == 2)); }
            }
        }
    }
    /// Measuring run on a real world: names in the rule file without a club, the season plans, and every season's winners.
    /// `CALCIOM_WELT=<pesdb> CALCIOM_TAGE=<days> cargo test --release wettbewerbe_messen -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn wettbewerbe_messen() {
        let env = |k: &str| std::env::var(k).ok();
        let w = World::from_pesdb(std::path::Path::new(&env("CALCIOM_WELT").expect("CALCIOM_WELT")), 3).unwrap();
        let own = w.clubs.iter().position(|c| c.name.contains(&env("CALCIOM_VEREIN").unwrap_or("Arsenal".into()))).unwrap();
        let mut c = crate::game::Career::new(w, own, "Test"); // roh
        c.mensch.vertrag_bis = u32::MAX;
        for l in 0..c.world.leagues.len() {
            let w = &c.world;
            let Some(g) = w.regel_liga(l).filter(|g| !g.turnier.is_empty()) else { continue };
            let namen: Vec<&str> = w.leagues[l].teams.iter().map(|&t| w.clubs[t].name.as_str()).collect();
            let passt = |v: &str| namen.iter().any(|n| heisst(n, v));
            let ohne: Vec<&String> = g.einteilung.iter().flat_map(|e| e.gruppen.iter().flat_map(|x| &x.vereine)).chain(g.derbys.iter().flatten()).filter(|v| !passt(v)).collect();
            let t = &w.leagues[l].turniere;
            eprintln!("PLAN {} {} ({}): {:?}{}", w.leagues[l].land, w.leagues[l].name, namen.len(), (0..t.len()).map(|i| (t[i].regel.name.as_str(), t[i].tage.len(), t[i].tage.first().copied(), t[i].tage.last().copied(), t[i].ko_tage.last().copied())).collect::<Vec<_>>(), if ohne.is_empty() { String::new() } else { format!(" NOT FOUND {ohne:?} IN {namen:?}") }); // roh
            plan_pruefen(w, l);
        }
        let (t0, mut lang) = (std::time::Instant::now(), vec![]);
        for _ in 0..env("CALCIOM_TAGE").and_then(|x| x.parse().ok()).unwrap_or(0usize) {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            for i in 0..c.inbox.len() { if i < c.inbox.len() && !c.inbox[i].done && matches!(c.inbox[i].action, crate::game::Action::Wahl { .. } | crate::game::Action::TransferOffer { .. }) { c.answer(i, false, 0); } }
            (c.ultimatum, c.fired, c.press) = (None, false, None);
            if c.world.day == crate::date::SEASON_DAYS - 1 {
                let n = |x: Option<usize>| x.map_or("NOBODY".to_string(), |x| c.world.clubs.get(x).map_or("amateurs".into(), |c| c.name.clone())); // roh
                for lg in c.world.leagues.iter().filter(|l| !l.turniere.is_empty()) { eprintln!("S{} {} {}: {} champion {}", c.world.season, lg.land, lg.name, lg.turniere.iter().map(|t| format!("{} {} v {}", t.regel.name, n(t.meister), n(t.zweiter))).collect::<Vec<_>>().join("; "), n(lg.meister)); } // roh
                for x in c.world.cups.iter().filter(|x| x.kind == 0 && x.country.is_empty()) { let mut st: Vec<(u8, usize)> = vec![]; for f in &x.fx { match st.iter_mut().find(|s| s.0 == f.stage) { Some(s) => s.1 += 1, None => st.push((f.stage, 1)) } } eprintln!("S{} {}: {} clubs, rounds {st:?}, days {:?}, {} open, winner {}", c.world.season, x.name, x.teams.len(), (x.fx.iter().map(|f| f.f.day).min(), x.fx.iter().map(|f| f.f.day).max()), x.fx.iter().filter(|f| f.f.hg < 0).count(), n(x.winner)); } // roh
            }
            let (d, t) = (c.world.day, std::time::Instant::now());
            c.end_day().unwrap();
            lang.push((t.elapsed().as_millis(), d));
        }
        let ganz = t0.elapsed();
        lang.sort();
        eprintln!("{} days in {ganz:?}, median {:?} ms, slowest {:?}", lang.len(), lang.get(lang.len() / 2), lang.iter().rev().take(8).collect::<Vec<_>>()); // roh
    }
    fn w_sieger(w: &World, c: &crate::cups::Cup, f: &crate::cups::CupFx) -> usize { let ci = w.cups.iter().position(|x| x.name == c.name).unwrap(); w.winner_of(ci, 33, f.f.h, f.f.a) }
}
