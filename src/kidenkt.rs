//! The coaches think (Fabian 26.12.2026): what the table still asks of a club and whether a draw is enough, which plan a
//! coach picks at half-time, and whom he rests before Europe or in an early cup round. Used by the AI clubs in every match
//! with line-ups, by the opponent's plan against us (gegnerplan.rs, livetaktik.rs for FL27), and as advice for our own
//! side, which is never changed by it. Features ki_saisonziel, ki_halbzeit, ki_rotation; numbers in ki_denkt.toml.
use crate::game::{Career, Wo};
use crate::gegnerplan::Art;
use crate::world::{MatchResult, Row, World};
use std::sync::Arc;

fn z(k: &str) -> f32 { crate::regeln::f("ki_denkt", k) }
fn reihe<const N: usize>(k: &str) -> [f32; N] { let v = crate::regeln::wert("ki_denkt", k); std::array::from_fn(|i| v[i].as_f64().unwrap_or(0.0) as f32) }
type Elf = Vec<(String, usize, f32)>;

// ------------------------------------------------------------ the table

/// How a goal stands before a match.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stand { /// Reached whatever happens.
    Sicher, /// A draw is enough for good.
    Remis, /// A win settles it, a draw leaves it open.
    Sieg, Offen, /// Without a win it is gone.
    Muss, Weg }
/// What a club plays for: the goal (text key kd.ziel.<ziel>; "" nothing left), how it stands, its last match of the table.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lage { pub ziel: &'static str, pub stand: Stand, pub letzter: bool }

/// A league as its coaches see it in the morning: table, matches to come, goals as places counted from the top.
#[derive(Clone, Default)]
pub struct Tafel { pub tab: Vec<Row>, offen: Vec<(usize, usize)>, gruppen: Vec<Vec<usize>>, ziele: Vec<(&'static str, usize)>, /// Places are settled later (a split): nobody is through or out yet.
    vorlaeufig: bool }

/// One goal for `club` in the match `spiel`: is he among the first `platz` of `feld`? Points alone, level counts against
/// him when it must be safe and for him when it must be lost, so neither is ever claimed too early. With one match left
/// for everybody the pairings count too: of two rivals who meet only one can win.
fn stand(feld: &[(usize, i32)], offen: &[(usize, usize)], spiel: (usize, usize), club: usize, platz: usize) -> Stand {
    let gegner = if spiel.0 == club { spiel.1 } else { spiel.0 };
    let rest: Vec<(usize, usize)> = { let mut weg = false; offen.iter().copied().filter(|x| if !weg && *x == spiel { weg = true; false } else { true }).collect() };
    let noch = |c: usize| rest.iter().filter(|x| x.0 == c || x.1 == c).count() as i32;
    let ich = feld.iter().find(|x| x.0 == club).map_or(0, |x| x.1);
    let einzeln = feld.iter().all(|x| noch(x.0) <= 1) && noch(club) == 0;
    // how many can (or must) end in front when `club` finishes on `ziel` points; `p`: his opponent's points tonight
    let davor = |p: i32, ziel: i32, sicher: bool| -> usize {
        let vor = |c: usize, dazu: i32| feld.iter().find(|x| x.0 == c && c != club).is_some_and(|x| { let q = x.1 + if c == gegner { p } else { 0 } + dazu; if sicher { q >= ziel } else { q > ziel } });
        if !einzeln { return feld.iter().filter(|x| vor(x.0, if sicher { 3 * noch(x.0) } else { 0 })).count(); }
        let paare = rest.iter().map(|&(h, a)| {
            let n = [(3, 0), (1, 1), (0, 3)].map(|(x, y)| vor(h, x) as usize + vor(a, y) as usize);
            if sicher { n.into_iter().max() } else { n.into_iter().min() }.unwrap_or(0)
        }).sum::<usize>();
        paare + feld.iter().filter(|x| noch(x.0) == 0 && vor(x.0, 0)).count()
    };
    let durch = |x: i32, p: i32| davor(p, ich + x, true) < platz;
    let raus = |x: i32, p: i32| davor(p, ich + x + 3 * noch(club), false) >= platz;
    if raus(3, 0) { Stand::Weg } else if durch(0, 3) { Stand::Sicher } else if durch(1, 1) { Stand::Remis } else if raus(1, 1) { Stand::Muss } else if durch(3, 0) { Stand::Sieg } else { Stand::Offen }
}

impl Tafel {
    fn lage(&self, spiel: (usize, usize), club: usize) -> Option<Lage> {
        if self.ziele.is_empty() || !self.offen.contains(&spiel) { return None; }
        let ich = self.tab.iter().find(|r| r.club == club)?;
        let noch = self.offen.iter().filter(|x| x.0 == club || x.1 == club).count();
        if (ich.p as f32) < z("tabelle.spaet") * (ich.p as f32 + noch as f32) { return None; }
        // after a split only the clubs of the own group can still be passed
        let g = self.gruppen.iter().position(|g| g.contains(&club));
        let ab = g.map_or(0, |g| self.gruppen[..g].iter().map(|x| x.len()).sum::<usize>());
        let feld: Vec<(usize, i32)> = self.tab.iter().filter(|r| g.is_none_or(|g| self.gruppen[g].contains(&r.club))).map(|r| (r.club, r.pts)).collect();
        let platz = feld.iter().position(|x| x.0 == club)?;
        let nah = z("tabelle.abstand_fest") + z("tabelle.abstand_je_spiel") * noch as f32;
        let (mut best, mut offen): (Option<(i32, Lage)>, bool) = (None, false);
        for &(ziel, k) in &self.ziele {
            let Some(k) = k.checked_sub(ab).filter(|k| (1..feld.len()).contains(k)) else { continue };
            let stand = stand(&feld, &self.offen, spiel, club, k);
            if matches!(stand, Stand::Sicher | Stand::Weg) { continue; }
            offen = true;
            // the race he is closest to: against the first behind the line, or the last in front of it
            let abstand = (feld[platz].1 - feld[if platz < k { k } else { k - 1 }].1).abs();
            if abstand as f32 <= nah && best.is_none_or(|b| abstand < b.0) { best = Some((abstand, Lage { ziel, stand, letzter: noch == 1 && !self.vorlaeufig })); }
        }
        best.map(|b| b.1).or_else(|| (!offen && !self.vorlaeufig).then_some(Lage { ziel: "", stand: Stand::Sicher, letzter: noch == 1 }))
    }
}

impl World {
    /// The goals of a league as places from the top, the best first.
    /// shortcut: none in leagues with several tournaments a season (Apertura, Clausura); needs their own tables and finals.
    fn liga_ziele(&self, l: usize) -> (Vec<(&'static str, usize)>, bool) {
        let (lg, n) = (&self.leagues[l], self.leagues[l].teams.len());
        let mut v: Vec<(&'static str, usize)> = vec![];
        if !lg.turniere.is_empty() || lg.ohne_spiele() { return (v, false); }
        if let Some(s) = self.split_fuer(l).filter(|_| lg.gruppen.is_empty()) {
            if let Some(g) = s.gruppen.first() { v.push((crate::id("gruppe"), g.plaetze[1])); }
            if let Some(g) = s.gruppen.last().filter(|_| s.gruppen.len() > 2) { v.push((crate::id("untere"), g.plaetze[0] - 1)); }
            return (v, true);
        }
        let (ab, rel, pout, auf, po, euro) = crate::pages::tabellen::liga_zonen_w(self, l);
        if let Some(k) = self.endrunde(l) { v.push((crate::id("endrunde"), k)); } else if auf > 0 { v.push((crate::id("aufstieg"), auf)); } else { v.push((crate::id("titel"), 1)); }
        if let Some(&k) = po.iter().max() { v.push((crate::id("playoff"), k)); }
        for (name, cl) in [(crate::id("cl"), true), (crate::id("europa"), false)] { if let Some(k) = euro.iter().filter(|x| (x.1 == 0) == cl).map(|x| x.0).max() { v.push((name, k)); } }
        // the bottom of the table does not go down by itself where three seasons' averages decide
        if self.regel_liga(l).is_none_or(|g| g.abstieg.is_empty()) {
            let rest = rel.iter().chain(&pout).copied().min();
            if let Some(k) = rest.map(|k| k - 1).or((ab > 0).then_some(n.saturating_sub(ab))) { v.push((crate::id("klasse"), k)); }
            if rest.is_some() && ab > 0 { v.push((crate::id("relegation"), n.saturating_sub(ab))); }
        }
        let mut da = std::collections::HashSet::new();
        v.retain(|x| da.insert(x.1));
        (v, false)
    }
    /// A league as it stands now. The goals only once the season is far enough.
    pub fn liga_tafel(&self, l: usize) -> Tafel {
        let (lg, tab) = (&self.leagues[l], self.table(l));
        let offen: Vec<(usize, usize)> = lg.fixtures.iter().filter(|f| f.hg < 0).map(|f| (f.h, f.a)).collect();
        let weit = tab.iter().map(|r| r.p).max().unwrap_or(0) as f32 * lg.teams.len() as f32 / 2.0;
        let (ziele, vorlaeufig) = if offen.is_empty() || weit < z("tabelle.spaet") * (weit + offen.len() as f32) * 0.9 { (vec![], false) } else { self.liga_ziele(l) };
        Tafel { tab, offen, gruppen: lg.gruppen.clone(), ziele, vorlaeufig }
    }
    /// A cup match for `club`: the league phase in Europe as a table, a second leg by the first, a tie the home side wins
    /// with a draw. None: nothing but a win counts, or a round without such a sum.
    pub fn pokal_lage(&self, ci: usize, fi: usize, club: usize) -> Option<Lage> {
        let c = &self.cups[ci];
        let x = &c.fx[fi];
        if x.stage < 10 {
            // shortcut: the 36-club league phase only (8 straight through, 24 stay in); other group stages have rules of their own
            if !(1..=3).contains(&c.kind) || c.teams.len() < 25 { return None; }
            let offen = c.fx.iter().filter(|y| y.stage < 10 && y.f.hg < 0).map(|y| (y.f.h, y.f.a)).collect();
            return Tafel { tab: self.cup_table(ci), offen, gruppen: vec![], ziele: vec![(crate::id("achtel"), 8), (crate::id("top24"), 24)], vorlaeufig: false }.lage((x.f.h, x.f.a), club);
        }
        let d = self.hinspiel(ci, fi, club);
        // level so far: with these rules the home side needs no win
        let d = if d.unwrap_or(0) == 0 && matches!(x.remis, 1 | 2) && x.leg != 1 { if x.f.h == club { 1 } else { -1 } } else { d? };
        (d != 0).then_some(Lage { ziel: crate::id("runde"), stand: if d > 0 { Stand::Remis } else { Stand::Muss }, letzter: true })
    }
    /// The goals `club` is ahead from the first leg, before the second.
    fn hinspiel(&self, ci: usize, fi: usize, club: usize) -> Option<i32> {
        let x = &self.cups[ci].fx[fi];
        if x.leg != 2 { return None; }
        let y = self.cups[ci].fx.iter().find(|y| y.stage == x.stage && y.leg == 1 && y.f.h == x.f.a && y.f.a == x.f.h && y.f.hg >= 0)?;
        let d = (y.f.hg - y.f.ag) as i32;
        Some(if y.f.h == club { d } else { -d })
    }
    /// Does this coach settle for the draw that is enough?
    fn begnuegt(&self, club: usize, day: u32) -> bool {
        crate::mensch::zufall(&["kd", "remis", &self.clubs[club].id.to_string(), &self.season.to_string(), &day.to_string()]) < z(&format!("tabelle.begnuegt.{}", self.ki_typ(club))) // roh
    }

    // -------------------------------------------------------- today, for all the matches of the AI clubs
    fn tafel_heute(&mut self, l: usize) -> Arc<Tafel> {
        let tag = (self.season, self.day);
        if self.denk.tag != Some(tag) {
            let bis = self.day + z("rotation.europa_tage") as u32;
            let mut europa = std::collections::HashMap::new();
            for (t, d) in self.europa_termine().filter(|x| x.1 > self.day && x.1 <= bis) { let e = europa.entry(t).or_insert(d); *e = d.min(*e); }
            self.denk = Heute { tag: Some(tag), tafeln: Default::default(), europa };
        }
        if let Some(t) = self.denk.tafeln.get(&l) { return t.clone(); }
        let t = Arc::new(self.liga_tafel(l));
        self.denk.tafeln.insert(l, t.clone());
        t
    }
    /// The match `h` against `a` among the cup's ties to come.
    fn pokalspiel(&self, ci: usize, h: usize, a: usize) -> Option<usize> { (0..self.cups[ci].fx.len()).filter(|&i| { let f = &self.cups[ci].fx[i].f; (f.h, f.a) == (h, a) && f.hg < 0 }).min_by_key(|&i| self.cups[ci].fx[i].f.day) }
    /// Both AI clubs' state of mind on their goals: a good or bad run, and what the table asks (feature ki_saisonziel).
    pub(crate) fn denk_faktor(&mut self, h: usize, a: usize, cup: Option<usize>) -> [f32; 2] {
        let mut f = [1.0f32; 2];
        if self.ki_ziel_aus { return f; }
        let fi = cup.and_then(|ci| self.pokalspiel(ci, h, a));
        for (s, c) in [h, a].into_iter().enumerate() {
            let t = self.tafel_heute(self.clubs[c].league);
            let form = t.tab.iter().find(|r| r.club == c).map_or(0, |r| r.form.iter().map(|x| match x { 'S' => 1, 'N' => -1, _ => 0 }).sum::<i32>());
            let x = z("tabelle.form") * form as f32 / 5.0;
            f[s] *= 1.0 + x; f[1 - s] *= 1.0 - x;
            let lage = match (cup, fi) { (Some(ci), Some(fi)) => self.pokal_lage(ci, fi, c), (None, _) => t.lage((h, a), c), _ => None };
            let Some(k) = lage.and_then(|l| wirkung(&l, self.begnuegt(c, self.day))) else { continue };
            let w: [f32; 2] = reihe(&format!("tabelle.{k}"));
            f[s] *= w[0]; f[1 - s] *= w[1];
        }
        f
    }

    // -------------------------------------------------------- the team sheet
    /// Every club's international matches to come, with their days.
    fn europa_termine(&self) -> impl Iterator<Item = (usize, u32)> + '_ {
        self.cups.iter().filter(|c| c.international()).flat_map(|c| c.fx.iter()).filter(|x| x.f.hg < 0).flat_map(|x| [(x.f.h, x.f.day), (x.f.a, x.f.day)])
    }
    /// The best clubs of a league by their level.
    fn grosser_verein(&self, c: usize) -> bool {
        let t = &self.leagues[self.clubs[c].league].teams;
        t.iter().filter(|&&x| self.clubs[x].level > self.clubs[c].level).count() < ((t.len() as f32 * z("rotation.spitze")) as usize).max(4)
    }
    /// How many `club` changes against `gegner` on `day`, and why; None: the best eleven. `europa`: the day of his next
    /// match in Europe when it is near, `lage`: what the league match means to him.
    fn rotation(&self, club: usize, gegner: usize, cup: Option<usize>, day: u32, europa: Option<u32>, lage: Option<Lage>) -> Option<Rotation> {
        let stur = crate::regeln::wert_oder("ki_trainer", &format!("typ.{}.rotiert", self.ki_typ(club))).and_then(|v| v.as_bool()) != Some(true); // roh
        let stur = if stur { z("rotation.stur") } else { 0.0 };
        let derby = crate::realdaten::derby(&self.clubs[club].name, &self.club(gegner).name).is_some();
        if let Some(ci) = cup {
            let c = &self.cups[ci];
            if c.kind != 0 || c.international() || c.ist_supercup() { return None; }
            let st = c.fx[self.pokalspiel(ci, club, gegner).or_else(|| self.pokalspiel(ci, gegner, club))?].stage;
            if st >= 10 && !c.kommen_noch(st) && c.fx.iter().filter(|x| x.stage == st && x.leg != 2).count() <= z("rotation.pokal_paarungen") as usize { return None; }
            let [von, bis] = reihe("rotation.pokal");
            let n = z("rotation.pokal_gleich") + 0.5 * (self.clubs[club].level - self.club(gegner).level) - stur;
            let n = if derby { von } else { n.round().clamp(von, bis) };
            return Some(Rotation { zahl: n as usize, anlass: "pokal", tage: 0, torwart: n >= z("rotation.torwart_ab"), verlust: z("rotation.pokal_verlust") }); // roh
        }
        let tage = europa? - day;
        if derby || self.grosser_verein(club) && self.grosser_verein(gegner) { return None; }
        // nobody rests his best men when the season hangs on this one
        if lage.is_some_and(|l| !l.ziel.is_empty() && (l.letzter || matches!(l.stand, Stand::Muss))) { return None; }
        let [von, bis] = reihe("rotation.europa");
        let w = crate::mensch::zufall(&["kd", "rotation", &self.clubs[club].id.to_string(), &self.season.to_string(), &day.to_string()]); // roh
        let n = (von + (w * (bis - von + 1.0)).floor() - stur).clamp(von, bis);
        Some(Rotation { zahl: n as usize, anlass: "europa", tage, torwart: false, verlust: z("rotation.europa_verlust") }) // roh
    }
    /// Who of the eleven `xi` sits out: the tired first, and only where somebody on the bench fits the place and is not
    /// much weaker. Injured, banned and unregistered men are in neither list.
    pub(crate) fn schonen(&self, xi: &Elf, bank: &[usize], r: &Rotation) -> Vec<usize> {
        if xi.len() < 11 || xi.len() + bank.len() < z("rotation.kader_min") as usize { return vec![]; }
        let (mut raus, mut rein): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
        let tor = |s: &str| s == crate::id("GK");
        if r.torwart && bank.iter().any(|&p| tor(&self.players[p].pos)) { raus.extend(xi.iter().find(|x| tor(&x.0)).map(|x| x.1)); }
        while raus.len() < r.zahl {
            let best = xi.iter().filter(|x| !tor(&x.0) && !raus.contains(&x.1)).filter_map(|(slot, p, w)| {
                let (q, v) = bank.iter().copied().filter(|&q| !rein.contains(&q) && !tor(&self.players[q].pos) && crate::world::platz_stufe(&self.players[q], slot) <= 1.max(crate::world::platz_stufe(&self.players[*p], slot))).map(|q| (q, w - self.eff(q, slot))).min_by(|a, b| a.1.total_cmp(&b.1))?;
                (v <= r.verlust).then_some((z("rotation.muede") * (100.0 - self.players[*p].fit) - v.max(0.0), *p, q))
            }).max_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, p, q)) = best else { break };
            raus.push(p); rein.push(q);
        }
        raus
    }
    /// The eleven and the bench of a coach who rests `r.zahl` men.
    fn elf_rotiert(&self, c: usize, slots: [&'static str; 11], r: &Rotation) -> (Elf, Vec<usize>) {
        let (xi, bank) = self.lineup_slots(c, slots, &[]);
        let raus = self.schonen(&xi, &bank, r);
        if raus.is_empty() { return (xi, bank); }
        // resting weighs less than a wrong position (platz_stufe): without a fitting man he plays after all
        let bonus = |p: usize| Some(if raus.contains(&p) { -100.0 } else if xi.iter().any(|x| x.1 == p) { z("rotation.stamm") } else { 0.0 });
        self.lineup_slots_mit(c, slots, &[], &bonus)
    }
    /// The eleven of an AI club in World::play (feature ki_rotation).
    pub(crate) fn ki_elf(&mut self, c: usize, gegner: usize, heim: bool, cup: Option<usize>) -> (Elf, Vec<usize>) {
        let slots = crate::world::formation_slots(0);
        if self.ki_rotation_aus || self.eingespielt.seit.is_some_and(|s| s.0 == c) { return self.lineup_slots(c, slots, &[]); }
        let t = self.tafel_heute(self.clubs[c].league);
        let lage = if cup.is_none() { t.lage(if heim { (c, gegner) } else { (gegner, c) }, c) } else { None };
        match self.rotation(c, gegner, cup, self.day, self.denk.europa.get(&c).copied(), lage) { Some(r) => self.elf_rotiert(c, slots, &r), None => self.lineup_slots(c, slots, &[]) }
    }
}
/// What the coaches of today's matches know; worked out once a day, never saved.
#[derive(Clone, Default)]
pub struct Heute { tag: Option<(u32, u32)>, tafeln: std::collections::HashMap<usize, Arc<Tafel>>, europa: std::collections::HashMap<usize, u32> }
/// A coach's plan for his team sheet: how many he rests, why, days until Europe, the second goalkeeper, how much weaker a stand-in may be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation { pub zahl: usize, pub anlass: &'static str, pub tage: u32, pub torwart: bool, verlust: f32 }

/// The row of ki_denkt.toml [tabelle] a situation takes; None: nothing out of the ordinary.
fn wirkung(l: &Lage, begnuegt: bool) -> Option<&'static str> {
    Some(match l.stand { _ if l.ziel.is_empty() => "nichts_mehr", Stand::Remis => if begnuegt { "remis_reicht" } else { return None }, Stand::Muss => "sieg_muss", Stand::Sieg | Stand::Offen => "sieg_hilft", _ => return None }) // roh
}

// ------------------------------------------------------------ half-time

/// The break as a coach sees it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pause { /// His goals minus theirs, the first leg included, and his squad strength minus theirs.
    pub diff: i32, pub abstand: f32, /// None: neutral ground.
    pub heim: Option<bool>, /// −1 all the chances were theirs … 1 all were his.
    pub druck: f32, /// How tired his men are, 0 to 1.
    pub muede: f32, pub lage: Option<Lage> }

/// The plan for the second half (None: carry on) and the reason that spoke most for it (text key kd.grund.<…>, "" none).
/// `typ`: the coach's type, `wer`: what makes two coaches in the same situation differ; both empty for our assistant.
pub fn halbzeit_plan(p: &Pause, typ: &str, wer: &str) -> (Option<Art>, &'static str) {
    let voll = |x: f32| x.clamp(0.0, 1.0);
    let st = p.abstand / z("halbzeit.staerke_voll");
    let ziel = p.lage.filter(|l| !l.ziel.is_empty()).map(|l| l.stand);
    let debakel = p.diff <= -3 && p.abstand < 0.0;
    let gruende: [(&'static str, f32); 11] = [
        ("rueckstand", if debakel { 0.0 } else { (-p.diff).clamp(0, 2) as f32 }), ("debakel", debakel as u8 as f32), ("fuehrung", p.diff.clamp(0, 2) as f32), // roh
        ("staerker", voll(st)), ("schwaecher", voll(-st)), // roh
        ("heim", (p.heim == Some(true) && p.diff <= 0) as u8 as f32), ("auswaerts", (p.heim == Some(false) && p.diff >= 0) as u8 as f32), // roh
        ("druck", voll(p.druck)), ("gedrueckt", voll(-p.druck)), // roh
        ("muede", voll(p.muede)), // roh
        match ziel { Some(Stand::Muss) if p.diff <= 0 => ("tabelle_sieg", 1.0), Some(Stand::Remis) if p.diff >= 0 => ("tabelle_remis", 1.0), _ => ("tabelle_remis", 0.0) }, // roh
    ];
    let zeilen = gruende.map(|(k, x)| (k, reihe::<4>(&format!("halbzeit.{k}")).map(|v| v * x)));
    let mut punkte: [f32; 4] = reihe("halbzeit.grund");
    if !typ.is_empty() { let t: [f32; 4] = reihe(&format!("halbzeit.typ.{typ}")); for i in 0..4 { punkte[i] += t[i] + (crate::mensch::zufall(&["kd", "pause", wer, &i.to_string()]) - 0.5) * z("halbzeit.streuung"); } } // roh
    for (_, r) in &zeilen { for i in 0..4 { punkte[i] += r[i]; } }
    let i = (0..4).max_by(|&a, &b| punkte[a].total_cmp(&punkte[b])).unwrap_or(3);
    let grund = zeilen.iter().filter(|x| x.1[i] >= 0.15).max_by(|a, b| a.1[i].total_cmp(&b.1[i])).map_or("", |x| x.0);
    ([Some(Art::Pressen), Some(Art::Dicht), Some(Art::Umbau), None][i], grund)
}
pub fn anteil(ich: f32, die: f32) -> f32 { if ich + die <= 0.0 { 0.0 } else { (ich - die) / (ich + die) } }

impl Career {
    /// Today's or the next own match for `club`: its competition, index and what it means to him.
    fn lage_in(&self, club: usize) -> Option<(Wo, usize, Option<Lage>)> {
        let (wo, i) = self.next_termin()?;
        let f = self.fixture((wo, i));
        if f.h != club && f.a != club { return None; }
        Some((wo, i, match wo { Wo::Liga(l) => self.world.liga_tafel(l).lage((f.h, f.a), club), Wo::Pokal(ci) => self.world.pokal_lage(ci, i, club) }))
    }
    /// 0 to 1: how much the fear of going down already pulls at `club` before the goals of the table count: from half of the season
    /// on more with every match, for those below the line or at most three points above it.
    pub(crate) fn abstiegssog(&self, club: usize) -> f32 {
        let Some((Wo::Liga(l), _)) = self.next_termin() else { return 0.0 };
        let (lg, tab) = (&self.world.leagues[l], self.world.table(l));
        let Some(i) = tab.iter().position(|r| r.club == club) else { return 0.0 };
        let Some(k) = self.world.liga_ziele(l).0.into_iter().find(|x| x.0 == "klasse").map(|x| x.1).filter(|&k| k < tab.len()) else { return 0.0 }; // roh
        let noch = lg.fixtures.iter().filter(|f| f.hg < 0 && (f.h == club || f.a == club)).count();
        let (weit, ab, bis) = (tab[i].p as f32 / (tab[i].p as f32 + noch as f32).max(1.0), z("tabelle.sog_ab"), z("tabelle.spaet"));
        if weit >= bis || i < k && tab[i].pts - tab[k].pts > 3 { return 0.0; }
        ((weit - ab) / (bis - ab)).max(0.0)
    }
    /// What the league or Europe asks of `club` in the next match (feature ki_saisonziel), and the wishes for his plan: the
    /// row of [tabelle] and whether he settles for the draw that is enough.
    pub(crate) fn tabelle_fuer(&self, club: usize) -> Option<(Lage, Option<[f32; 4]>, bool)> {
        let (_, i, lage) = self.lage_in(club)?;
        let _ = i;
        let lage = lage.filter(|l| l.ziel != "runde")?; // roh
        let b = self.world.begnuegt(club, self.fixture(self.next_termin()?).day);
        Some((lage, wirkung(&lage, b).map(|k| reihe(&format!("tabelle.plan.{k}"))), b))
    }
    /// The break of the running match for `club`: his side of the score, chances (xG or shots), tiredness.
    pub(crate) fn pause_lage(&self, club: usize, diff: i32, druck: f32, muede: f32) -> Pause {
        let Some((wo, i, lage)) = self.lage_in(club) else { return Pause { diff, druck, muede, ..Default::default() } };
        let f = self.fixture((wo, i));
        let gegner = if f.h == club { f.a } else { f.h };
        let (vor, neutral) = match wo { Wo::Pokal(ci) => (self.world.hinspiel(ci, i, club).unwrap_or(0), self.world.cups[ci].fx[i].neutral), _ => (0, false) };
        Pause { diff: diff + vor, abstand: crate::mensch::kaderstaerke(&self.world, club) - crate::mensch::kaderstaerke(&self.world, gegner), heim: (!neutral).then_some(f.h == club), druck, muede, lage: lage.filter(|l| l.ziel != "runde") } // roh
    }
    /// The same from a simulated match: what happened up to the break.
    pub(crate) fn pause_aus(&self, res: &MatchResult, side: u8) -> Pause {
        let tore = |s: u8| res.events.iter().filter(|e| e.side == s && e.kind <= 1 && e.min <= 45).count() as i32;
        let xg = |s: u8| res.schuesse.iter().filter(|x| x.side == s && x.min <= 45).map(|x| x.xg as f32).sum::<f32>();
        let elf: Vec<usize> = crate::szene::elf_um(res, side, 45.0).into_iter().flatten().collect();
        let kraft = elf.iter().map(|&p| crate::pages::live_kraft(res, side, p, 45.0, self.world.players[p].fit)).sum::<f32>() / elf.len().max(1) as f32;
        self.pause_lage(if side == 0 { res.h } else { res.a }, tore(side) - tore(1 - side), anteil(xg(side), xg(1 - side)), (z("halbzeit.muede_unter") - kraft) / z("halbzeit.muede_voll"))
    }
    pub(crate) fn muede_fl27(kraft: Option<f32>) -> f32 { kraft.map_or(0.0, |k| (z("halbzeit.muede_unter_fl27") - k) / z("halbzeit.muede_voll")) }
    /// The opponent's plan at the break.
    pub(crate) fn gegner_pause(&self, club: usize, p: &Pause) -> (Option<Art>, &'static str) {
        halbzeit_plan(p, crate::ki::TYPEN[self.ki_typ(club)], &format!("{}|{}", self.world.clubs[club].id, self.abs()))
    }
    /// The assistant's advice for our second half; the person decides.
    pub fn halbzeit_rat(&self, p: &Pause) -> Option<String> {
        if !self.feature("ki_halbzeit") { return None; } // roh
        let (art, grund) = halbzeit_plan(p, "", "");
        let rat = crate::inhalt::t(&self.vk(&format!("kd.rat.{}", art.map_or("weiter", |a| a.key())), "rat")).to_string(); // roh
        Some(format!("{}: {}", self.co_name, if grund.is_empty() { rat } else { format!("{} {rat}", crate::inhalt::t(&self.vk(&format!("kd.grund.{grund}"), "rat"))) })) // roh
    }

    /// Whom the opponent rests against us, by the calendar (feature ki_rotation).
    pub(crate) fn gegner_rotation(&self, club: usize) -> Option<Rotation> {
        if !self.feature("ki_rotation") || club == self.own { return None; } // roh
        self.rotation_von(club)
    }
    fn rotation_von(&self, club: usize) -> Option<Rotation> {
        let (wo, i, lage) = self.lage_in(club)?;
        let f = self.fixture((wo, i));
        let bis = f.day + z("rotation.europa_tage") as u32;
        let europa = self.world.europa_termine().filter(|x| x.0 == club && x.1 > f.day && x.1 <= bis).map(|x| x.1).min();
        self.world.rotation(club, if f.h == club { f.a } else { f.h }, match wo { Wo::Pokal(ci) => Some(ci), _ => None }, f.day, europa, lage)
    }
    /// The opponent's eleven and bench on the places of his formation, as the preview, the simulation and FL27 have them.
    pub(crate) fn gegner_aufstellung(&self, club: usize) -> (Elf, Vec<usize>) {
        let slots = self.gegner_lage(club).0;
        match self.gegner_rotation(club) { Some(r) => self.world.elf_rotiert(club, slots, &r), None => self.world.lineup_slots(club, slots, &[]) }
    }
    /// The same for the places that show or weigh his eleven; without the feature his best one, as before.
    pub(crate) fn gegner_elf_heute(&self, club: usize) -> Elf { if self.feature("ki_rotation") { self.gegner_elf(club) } else { self.world.lineup(club, 0, &[]).0 } } // roh
    /// Our simulated match gets that very eleven.
    pub(crate) fn gegner_elf_setzen(&mut self, club: usize) {
        if !self.feature("ki_rotation") { return; } // roh
        let xi = self.gegner_elf(club);
        if xi.len() == 11 { self.world.gegner_elf = Some((club, self.gegner_lage(club).0, xi.iter().map(|x| x.1).collect())); }
    }
    /// Lines for the opponent report: what the result means for us, how many he may rest, and who of ours could do with a
    /// rest before Europe.
    pub(crate) fn denk_zeilen(&self, gegner: usize) -> Vec<String> {
        let mut v = vec![];
        if let Some((l, ..)) = self.feature("ki_saisonziel").then(|| self.tabelle_fuer(self.own)).flatten() { // roh
            let k = match l.stand { _ if l.ziel.is_empty() => "nichts", Stand::Remis => "remis", Stand::Muss => "muss", Stand::Sieg => "sieg", _ => "offen" }; // roh
            v.push(crate::tf!(&self.vk(&format!("kd.wir.{k}"), l.ziel), if l.ziel.is_empty() { "" } else { crate::inhalt::t(&format!("kd.ziel.{}", l.ziel)) })); // roh
        }
        if let Some(r) = self.gegner_rotation(gegner) { v.push(crate::tf!(&self.vk(&format!("kd.rot.{}", r.anlass), "rot"), self.world.clubs[gegner].name.clone(), r.zahl, r.tage)); } // roh
        if let Some(r) = self.feature("ki_rotation").then(|| self.rotation_von(self.own)).flatten() { // roh
            let xi = self.current_xi();
            let bank = self.bank_fuer(&xi.iter().map(|x| x.1).collect::<Vec<_>>());
            let wer: Vec<String> = self.world.schonen(&xi, &bank, &r).into_iter().filter(|&p| r.anlass == "pokal" || self.world.players[p].fit < z("rotation.eigene_unter")).map(|p| self.world.players[p].name.clone()).collect(); // roh
            if !wer.is_empty() { v.push(crate::tf!(&self.vk(&format!("kd.wir.{}", r.anlass), "rot"), wer.join(", "), r.tage)); } // roh
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const V: [&str; 3] = ["ki_saisonziel", "ki_halbzeit", "ki_rotation"];

    /// The state of a goal against every outcome of the matches left, played through one by one.
    #[test]
    fn stand_gegen_alle_ausgaenge() {
        let mut gesehen = std::collections::HashSet::new();
        for fall in 0..400usize {
            let w = |i: usize, n: usize| ((crate::mensch::zufall(&["t", &fall.to_string(), &i.to_string()]) * n as f32) as usize).min(n - 1);
            let feld: Vec<(usize, i32)> = (0..6).map(|c| (c, 10 + w(c, 7) as i32)).collect();
            let offen = [(0, 1), (2, 3), (4, 5)];
            for platz in 1..6 {
                // over all outcomes of the others: is he surely in, or surely out, with this result of his own?
                let probe = |x: i32, p: i32| {
                    let (mut drin, mut raus) = (true, true);
                    for a in 0..9 {
                        let mut pkt: Vec<i32> = feld.iter().map(|x| x.1).collect();
                        pkt[0] += x; pkt[1] += p;
                        for (k, (h, g)) in [(a % 3, (2, 3)), (a / 3, (4, 5))] { let (u, v) = [(3, 0), (1, 1), (0, 3)][k]; pkt[h] += u; pkt[g] += v; }
                        drin &= (1..6).filter(|&c| pkt[c] >= pkt[0]).count() < platz;
                        raus &= (1..6).filter(|&c| pkt[c] > pkt[0]).count() >= platz;
                    }
                    (drin, raus)
                };
                let (sieg, remis, nied) = (probe(3, 0), probe(1, 1), probe(0, 3));
                let soll = if sieg.1 { Stand::Weg } else if nied.0 { Stand::Sicher } else if remis.0 { Stand::Remis } else if remis.1 { Stand::Muss } else if sieg.0 { Stand::Sieg } else { Stand::Offen };
                assert_eq!(stand(&feld, &offen, (0, 1), 0, platz), soll, "{feld:?} platz {platz}");
                gesehen.insert(format!("{soll:?}"));
            }
        }
        assert_eq!(gesehen.len(), 6, "every state occurs: {gesehen:?}");
        // two rounds left: a point is not enough while a rival can still make six
        assert_eq!(stand(&[(0, 50), (1, 40), (2, 45), (3, 20)], &[(0, 1), (2, 3), (0, 3), (2, 1)], (0, 1), 0, 1), Stand::Sieg);
        assert_eq!(stand(&[(0, 53), (1, 40), (2, 48), (3, 20)], &[(0, 1), (2, 3), (0, 3), (2, 1)], (0, 1), 0, 1), Stand::Sieg);
        assert_eq!(stand(&[(0, 54), (1, 40), (2, 48), (3, 20)], &[(0, 1), (2, 3), (0, 3), (2, 1)], (0, 1), 0, 1), Stand::Remis);
    }

    /// A whole season's last day: the goals of a real league, one per club, and nobody is told a sum that is not right.
    #[test]
    fn ziele_am_letzten_spieltag() {
        let mut w = crate::world::testwelt(3);
        let l = w.leagues.iter().position(|l| l.fixtures.len() == 380 && l.turniere.is_empty()).unwrap();
        let letzter = w.leagues[l].fixtures.iter().map(|f| f.day).max().unwrap();
        assert!(w.liga_tafel(l).lage((w.leagues[l].fixtures[0].h, w.leagues[l].fixtures[0].a), w.leagues[l].fixtures[0].h).is_none(), "no goals in August");
        let n = w.leagues[l].fixtures.len();
        for i in 0..n { let f = &mut w.leagues[l].fixtures[i]; if f.day < letzter { let x = (i * 7 + f.h * 3) % 5; f.hg = (x % 3) as _; f.ag = (x / 2) as _; } }
        let t = w.liga_tafel(l);
        assert_eq!(t.offen.len(), 10);
        let mut arten = std::collections::HashSet::new();
        for &(h, a) in &t.offen { for c in [h, a] {
            let x = t.lage((h, a), c).expect("every club knows on the last day");
            assert!(x.letzter);
            arten.insert(x.ziel);
        } }
        assert!(arten.len() >= 2, "{arten:?}");
    }

    #[test]
    fn abstiegssog_waechst_ab_der_saisonhaelfte() {
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test"); // roh
        c.world.cups.clear(); // the next match is one of the league
        let l = c.world.clubs[c.own].league;
        let teams = c.world.leagues[l].teams.clone();
        let ort = |k: usize| teams.iter().position(|&t| t == k).unwrap();
        // everybody has played `r` matches, the club further up the list won: (the last, one of the upper half)
        let mut nach = |r: usize| {
            let mut da = vec![0; c.world.clubs.len()];
            for f in &mut c.world.leagues[l].fixtures {
                let zu = da[f.h] < r && da[f.a] < r;
                if zu { da[f.h] += 1; da[f.a] += 1; }
                (f.hg, f.ag) = if !zu { (-1, -1) } else if ort(f.h) < ort(f.a) { (1, 0) } else { (0, 1) };
            }
            let tab = c.world.table(l);
            (c.abstiegssog(tab.last().unwrap().club), c.abstiegssog(tab[teams.len() / 3].club))
        };
        let runden = 2 * (teams.len() - 1);
        assert_eq!(nach(runden * 4 / 10), (0.0, 0.0), "too early");
        let (frueh, spaet) = (nach(runden * 55 / 100), nach(runden * 65 / 100));
        assert!(0.0 < frueh.0 && frueh.0 < spaet.0 && spaet.0 < 1.0, "{frueh:?} {spaet:?}");
        assert_eq!((frueh.1, spaet.1), (0.0, 0.0), "the upper half is not afraid");
        assert_eq!(nach(runden * 8 / 10).0, 0.0, "from here on the goals of the table count");
    }

    #[test]
    fn halbzeit_jeder_anders() {
        let p = |diff, abstand, heim, druck, muede| Pause { diff, abstand, heim: Some(heim), druck, muede, lage: None };
        // a big club behind at home against a small one holding a point away
        assert_eq!(halbzeit_plan(&p(-1, 6.0, true, 0.0, 0.0), "", "").0, Some(Art::Pressen));
        assert_eq!(halbzeit_plan(&p(0, -6.0, false, -0.4, 0.0), "", "").0, Some(Art::Dicht));
        // the chances were his: no reason to change; heavy legs do not press; three down and weaker: limit the damage
        assert_eq!(halbzeit_plan(&p(0, 0.0, true, 0.6, 0.0), "", "").0, None);
        assert_ne!(halbzeit_plan(&p(-1, 3.0, true, 0.0, 1.0), "", "").0, Some(Art::Pressen));
        assert_eq!(halbzeit_plan(&p(-3, -4.0, false, -0.5, 0.0), "", "").0, Some(Art::Dicht));
        let tab = |stand| Some(Lage { ziel: "klasse", stand, letzter: true });
        assert_eq!(halbzeit_plan(&Pause { lage: tab(Stand::Muss), ..p(0, 0.0, false, 0.0, 0.0) }, "", ""), (Some(Art::Pressen), "tabelle_sieg"));
        assert_eq!(halbzeit_plan(&Pause { lage: tab(Stand::Remis), ..p(0, 0.0, false, 0.0, 0.0) }, "", ""), (Some(Art::Dicht), "tabelle_remis"));
        // the same situation, different coaches: more than one answer, each always the same
        let lage = p(-1, 0.0, false, 0.1, 0.2);
        let mut plaene = std::collections::HashMap::new();
        for typ in crate::ki::TYPEN { for i in 0..20 { let x = halbzeit_plan(&lage, typ, &i.to_string()); assert_eq!(x, halbzeit_plan(&lage, typ, &i.to_string())); *plaene.entry(format!("{:?}", x.0)).or_insert(0) += 1; } }
        assert!(plaene.len() >= 2 && plaene.values().all(|&n| n < 90), "{plaene:?}");
        // every score leads to every plan somewhere, and none takes over
        let mut alle = std::collections::HashMap::new();
        for d in -2..=2 { for ab in [-6.0, -2.0, 2.0, 6.0] { for h in [true, false] { for dr in [-0.5, 0.0, 0.5] { for (i, typ) in crate::ki::TYPEN.iter().enumerate() { *alle.entry(format!("{:?}", halbzeit_plan(&p(d, ab, h, dr, 0.2), typ, &i.to_string()).0)).or_insert(0) += 1; } } } } }
        assert!(alle.len() == 4 && alle.values().all(|&n| n > 30 && n < 350), "{alle:?}");
    }

    /// The team sheet before Europe and in the cup: the right number, nobody unavailable, the places fit, not much weaker.
    #[test]
    fn rotation_haelt_die_regeln() {
        let mut w = crate::world::testwelt(5);
        let ci = w.cups.iter().position(|c| c.kind == 0 && !c.international() && !c.ist_supercup() && c.fx.iter().any(|x| x.f.hg < 0 && x.f.h < crate::pokalregeln::AMA && w.leagues[w.clubs[x.f.h].league].detail < 2)).expect("a national cup");
        let (h, a, tag) = { let x = w.cups[ci].fx.iter().find(|x| x.f.hg < 0 && x.f.h < crate::pokalregeln::AMA && w.leagues[w.clubs[x.f.h].league].detail < 2).unwrap(); (x.f.h, x.f.a, x.f.day) };
        let l = w.clubs[h].league;
        let teams = w.leagues[l].teams.clone();
        let slots = crate::world::formation_slots(0);
        let (mut n_liga, mut n_pokal, mut tor, mut verlust) = (vec![], vec![], 0, 0.0f32);
        for &c in &teams {
            let gegner = *teams.iter().find(|&&x| x != c && !(w.grosser_verein(c) && w.grosser_verein(x)) && crate::realdaten::derby(&w.clubs[c].name, &w.clubs[x].name).is_none()).unwrap();
            let r = w.rotation(c, gegner, None, 60, Some(63), None).expect("Europe three days later");
            assert!((2..=4).contains(&r.zahl) && !r.torwart, "{r:?}");
            assert_eq!(w.rotation(c, gegner, None, 60, None, None), None, "no match in Europe: the best eleven");
            assert_eq!(w.rotation(c, gegner, None, 60, Some(63), Some(Lage { ziel: "titel", stand: Stand::Muss, letzter: false })), None);
            let pokal = Rotation { zahl: 7, anlass: "pokal", tage: 0, torwart: true, verlust: z("rotation.pokal_verlust") };
            // one man out: he must not come back through the rotation
            let raus = w.lineup_slots(c, slots, &[]).1[0];
            w.players[raus].inj = 9;
            let (beste, bank) = w.lineup_slots(c, slots, &[]);
            for (r, zahlen) in [(r, &mut n_liga), (pokal, &mut n_pokal)] {
                let (xi, b2) = w.elf_rotiert(c, slots, &r);
                assert_eq!(xi.len(), 11);
                assert_eq!(xi.iter().map(|x| x.1).collect::<std::collections::HashSet<_>>().len(), 11);
                assert!(xi.iter().all(|x| x.1 != raus && !b2.contains(&x.1)) && !b2.contains(&raus));
                let neu: Vec<_> = xi.iter().filter(|x| !beste.iter().any(|y| y.1 == x.1)).collect();
                assert!(neu.len() <= r.zahl, "{} > {}", neu.len(), r.zahl);
                assert!(neu.iter().all(|x| bank.contains(&x.1) || w.clubs[c].squad.contains(&x.1)));
                for (slot, p, _) in &xi { let alt = beste.iter().find(|x| x.0 == *slot).map_or(0, |x| crate::world::platz_stufe(&w.players[x.1], slot)); assert!(crate::world::platz_stufe(&w.players[*p], slot) <= 1.max(alt).max(2), "{slot}"); }
                let t = |e: &Elf| e.iter().find(|x| x.0 == "GK").unwrap().1;
                if r.torwart { tor += (t(&xi) != t(&beste)) as i32; } else { assert_eq!(t(&xi), t(&beste)); }
                let s = |e: &Elf| e.iter().map(|x| x.2).sum::<f32>() / 11.0;
                verlust = verlust.max(s(&beste) - s(&xi));
                zahlen.push(neu.len());
            }
            w.players[raus].inj = 0;
        }
        let mittel = |v: &[usize]| v.iter().sum::<usize>() as f32 / v.len() as f32;
        eprintln!("changes: league {:.1}, cup {:.1}, goalkeeper {tor}/{}, most strength given away {verlust:.1}", mittel(&n_liga), mittel(&n_pokal), teams.len());
        assert!(mittel(&n_liga) >= 1.8 && mittel(&n_pokal) >= 4.0 && tor as usize * 10 >= teams.len() * 8);
        let r = w.rotation(h, a, Some(ci), tag, None, None).expect("an early round");
        assert!((2..=7).contains(&r.zahl), "{r:?}");
        if let Some(eu) = w.cups.iter().position(|c| (1..=3).contains(&c.kind)) { assert_eq!(w.rotation(h, a, Some(eu), tag, None, None), None, "Europe: the best eleven"); }
    }

    /// Our match: preview, simulation and FL27 have the same eleven, ours is never touched, and off is the old line-up.
    #[test]
    fn eine_elf_fuer_alle_wege() {
        let mut c = { let w = crate::world::testwelt(11); let own = w.clubs.iter().position(|c| c.name.contains("Arsenal")).unwrap(); Career::new(w, own, "Test") };
        for x in V { assert!(c.feature(x), "{x} is on by default"); }
        let eu = c.world.cups.iter().position(|x| (1..=3).contains(&x.kind) && !x.fx.is_empty()).expect("a cup in Europe");
        for _ in 0..40 {
            if c.today_match().is_some() {
                let t = c.next_termin().unwrap();
                let f = c.fixture(t).clone();
                let g = if f.h == c.own { f.a } else { f.h };
                // he has a match in Europe three days later
                let mut x = c.world.cups[eu].fx[0].clone();
                (x.f.h, x.f.a, x.f.day, x.f.hg) = (g, c.world.cups[eu].teams.iter().copied().find(|&t| t != g).unwrap(), f.day + 3, -1);
                c.world.cups[eu].fx.push(x);
                let vorschau = c.gegner_elf(g);
                let alt = c.world.lineup_slots(g, c.gegner_lage(g).0, &[]).0;
                let sortiert = |e: &Elf| { let mut v: Vec<usize> = e.iter().map(|x| x.1).collect(); v.sort(); v };
                let geschont = c.gegner_rotation(g).is_some() && sortiert(&vorschau) != sortiert(&alt);
                if geschont {
                    c.set_feature("ki_rotation", false);
                    assert_eq!(c.gegner_elf(g), alt, "off: the old line-up");
                    c.set_feature("ki_rotation", true);
                }
                let ich = c.current_xi();
                let bericht = c.denk_zeilen(g);
                let res = c.prepare_match(None);
                c.world.cups[eu].fx.pop();
                let (er, wir) = if res.h == g { (&res.xi_h, &res.xi_a) } else { (&res.xi_a, &res.xi_h) };
                let nur = |e: &[(String, usize)]| { let mut v: Vec<usize> = e.iter().map(|x| x.1).collect(); v.sort(); v };
                assert_eq!(nur(er), sortiert(&vorschau), "the eleven on the pitch is the previewed one");
                assert_eq!(nur(wir), sortiert(&ich), "our eleven is ours");
                if geschont { assert!(bericht.iter().any(|z| z.contains(&c.world.clubs[g].name)), "{bericht:?}"); eprintln!("{bericht:?}"); return; }
                c.apply_own_match(res);
            }
            let _ = c.end_day();
        }
        panic!("no opponent rested anybody");
    }

    /// Changes against the best eleven over a season, by kind of match: CALCIOM_KARRIEREN=$(mktemp -d) cargo test --release
    /// rotation_messen -- --ignored --nocapture
    #[test]
    #[ignore]
    fn rotation_messen() {
        let w = crate::world::testwelt(2);
        let own = w.clubs.iter().position(|c| c.name.contains("Arsenal")).unwrap();
        let mut karriere = Career::new(w, own, "Test");
        karriere.mensch.vertrag_bis = u32::MAX;
        let mut n: std::collections::BTreeMap<&str, Vec<usize>> = Default::default();
        let mut ziele: std::collections::BTreeMap<String, usize> = Default::default();
        while karriere.world.day < 361 {
            let w = &mut karriere.world;
            let mut heute: Vec<(usize, usize, Option<usize>)> = w.leagues.iter().filter(|l| l.detail < 2).flat_map(|l| l.fixtures.iter()).filter(|f| f.day == w.day && f.hg < 0).map(|f| (f.h, f.a, None)).collect();
            for (ci, c) in w.cups.iter().enumerate() { heute.extend(c.fx.iter().filter(|x| x.f.day == w.day && x.f.hg < 0 && [x.f.h, x.f.a].iter().all(|&t| t < crate::pokalregeln::AMA && w.leagues[w.clubs[t].league].detail < 2)).map(|x| (x.f.h, x.f.a, Some(ci)))); }
            for (h, a, cup) in heute { for (c, g) in [(h, a), (a, h)] {
                let beste = w.lineup(c, 0, &[]).0;
                let neu = w.ki_elf(c, g, c == h, cup).0.iter().filter(|x| !beste.iter().any(|y| y.1 == x.1)).count();
                let nah = w.denk.europa.contains_key(&c);
                n.entry(match cup { None if nah => "league, Europe near", None => "league", Some(ci) => match w.cups[ci].kind { 0 if w.cups[ci].international() => "Europe", 0 if w.rotation(c, g, cup, w.day, None, None).is_some() => "cup, early", 0 => "cup, late", 1..=3 => "Europe", _ => "other" } }).or_default().push(neu);
                if cup.is_none() { if let Some(l) = w.tafel_heute(w.clubs[c].league).lage((h, a), c) { *ziele.entry(format!("{} {:?}{}", l.ziel, l.stand, if l.letzter { " last" } else { "" })).or_default() += 1; } }
            } }
            if karriere.today_match().is_some() { let r = karriere.prepare_match(None); karriere.apply_own_match(r); }
            // nobody answers here: what would stop the days is swept aside
            for i in 0..karriere.inbox.len() { if i < karriere.inbox.len() && !karriere.inbox[i].done && matches!(karriere.inbox[i].action, crate::game::Action::Wahl { .. } | crate::game::Action::TransferOffer { .. }) { karriere.answer(i, false, 0); } }
            karriere.ultimatum = None; karriere.fired = false; karriere.press = None;
            karriere.end_day().unwrap();
        }
        for (k, v) in n { let mut z = [0; 12]; for &x in &v { z[x] += 1; } println!("{k}: {} teams, {:.2} changes on average, spread {z:?}", v.len(), v.iter().sum::<usize>() as f32 / v.len() as f32); }
        println!("{ziele:#?}");
    }
}
