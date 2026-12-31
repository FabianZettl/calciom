//! The club's surroundings (Fabian 01.12.: more career realism). Three features on top of praesidium.rs, krise.rs and
//! medien.rs: "vorstandsziele" (the season goal stands for the whole season and is talked over, goals for cup and Europe,
//! a review at half-time of the season), "fanerwartung" (the fans have their own expectation, every match counts against
//! what was to be expected) and "entlassung" (relegation and missed goals cost the job, with the reasons and the
//! supporters' reaction; off = the own coach is never sacked). Numbers in praesidium.toml [umfeld].
use crate::game::*;
use crate::inhalt::t;
use crate::regeln::f;
use serde::{Deserialize, Serialize};

fn u(k: &str) -> f32 { f("praesidium", &format!("umfeld.{k}")) }

/// State at the current club (lives in Krise, so a change of club starts it anew).
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Umfeld {
    /// Season and club id the goal was fixed for.
    pub saison: u32, pub verein: u32,
    /// 0 as proposed, 1 ambitious, 2 careful.
    pub anspruch: u8,
    pub beantwortet: bool,
    /// The place the fans expect this season, last season's place, missed seasons in a row, half-time review done.
    pub fan_platz: usize, pub letzter: usize, pub verfehlt: u8, pub halbzeit: bool,
    /// The season a career began in mid-season (live start, challenge): the goal is talked over on the first day anyway.
    pub antritt: Option<u32>,
    /// A start in mid-season: 0 the claim kept and on course, 1 kept though behind (`rueckstand` points), 2 lowered
    /// (out of reach), 3 raised (far above the claim).
    pub lage: u8, pub rueckstand: u16,
    /// The place the club was taken over at in mid-season (0 = from the season's start, or too early for a table).
    pub start_platz: usize,
}

/// The goal of a start in mid-season: the claim while a place is still within a point per match left; else the next
/// place that is (not below the last safe one); far below the place in the table, a step above it. Returns the place
/// and how it stands to the claim (see Umfeld::lage). `punkte`: the table's points in order.
fn antritt_ziel(anspruch: usize, rang: usize, punkte: &[i32], eigene: i32, rest: f32, sicher: usize, schritt: usize) -> (usize, u8) {
    let je_spiel = crate::regeln::f("klima", "saisonziel.rueckstand_je_spiel");
    let erreichbar = |z: usize| punkte.get(z - 1).is_none_or(|p| (p - eigene) as f32 <= rest * je_spiel);
    let mut z = anspruch.max(1);
    while z < sicher && z < rang && !erreichbar(z) { z += 1; }
    if z > rang + schritt { z = rang + schritt; }
    let z = z.min(sicher.max(1));
    (z, if z > anspruch { 2 } else if z < anspruch { 3 } else if rang > z { 1 } else { 0 })
}

impl Career {
    /// The goal a club can still reach this season: its own, moved with the table as at a start in mid-season.
    pub fn vereinsziel(&self, c: usize) -> usize {
        let (w, l) = (&self.world, self.world.clubs[c].league);
        let (tab, ziel) = (w.table(l), w.clubs[c].goal_pos);
        let Some(rang) = tab.iter().position(|r| r.club == c).filter(|&i| tab[i].p as f32 >= crate::regeln::f("klima", "saisonziel.tabelle_ab_spielen")) else { return ziel };
        let rest = w.leagues[l].fixtures.iter().filter(|f| f.hg < 0 && (f.h == c || f.a == c)).count() as f32;
        let punkte: Vec<i32> = tab.iter().map(|r| r.pts).collect();
        antritt_ziel(ziel, rang + 1, &punkte, tab[rang].pts, rest, crate::mensch::letzter_sicherer(w, l), (tab.len() / 10).max(1)).0
    }
    fn gespielt(&self) -> usize { self.world.table(self.league()).iter().find(|r| r.club == self.own).map_or(0, |r| r.p as usize) }
    /// The season goal was fixed for this season at this club: it no longer follows the table.
    pub fn ziel_fest(&self) -> bool { self.feature("vorstandsziele") && self.krise.umfeld.verein == self.club().id && self.krise.umfeld.saison == self.world.season } // roh

    // ------------------------------------------------------------ the board's goals
    /// Season start and first day at a club: the goal is set, the board writes what it expects and what is open to talk.
    pub fn umfeld_saisonstart(&mut self) {
        self.krise.umfeld.saison = 0;
        self.ziel_auffrischen();
        // a start in mid-season (Fabian 21.12.): the club's claim stays while it can still be reached (a point behind
        // per match left at most: Bayern fourth in December still want the title); out of reach, the next place that
        // is; a small club far above its claim aims a step above its place, no more
        self.krise.umfeld.lage = 0;
        if self.antritt() && self.gespielt() as f32 >= crate::regeln::f("klima", "saisonziel.tabelle_ab_spielen") {
            let (l, own) = (self.league(), self.own);
            let tab = self.world.table(l);
            let rang = self.world.rank_of(own);
            let eigene = tab.iter().find(|r| r.club == own).map_or(0, |r| r.pts);
            let rest = self.world.leagues[l].fixtures.iter().filter(|f| f.hg < 0 && (f.h == own || f.a == own)).count() as f32;
            let punkte: Vec<i32> = tab.iter().map(|r| r.pts).collect();
            let (anspruch, sicher) = (crate::mensch::anspruch(&self.world, own), crate::mensch::letzter_sicherer(&self.world, l));
            let (z, lage) = antritt_ziel(anspruch, rang, &punkte, eigene, rest, sicher, self.zielschritt());
            self.krise.umfeld.lage = lage;
            self.krise.umfeld.rueckstand = punkte.get(z - 1).map_or(0, |p| (p - eigene).max(0)) as u16;
            let n = self.world.leagues[l].teams.len();
            let c = &mut self.world.clubs[own];
            c.goal_pos = z;
            c.goal_kind = crate::mensch::ziel_wort(z, n).to_string();
        }
        let start_platz = if self.gespielt() as f32 >= crate::regeln::f("klima", "saisonziel.tabelle_ab_spielen") { self.world.rank_of(self.own) } else { 0 };
        self.ziel_aus_abstiegszone(start_platz);
        let (lage, rueckstand) = (self.krise.umfeld.lage, self.krise.umfeld.rueckstand);
        let alt = self.krise.umfeld.clone();
        let (season, verein) = (self.world.season, self.club().id);
        self.krise.umfeld = Umfeld { saison: season, verein, letzter: alt.letzter, verfehlt: alt.verfehlt, antritt: alt.antritt, lage, rueckstand, start_platz, ..Default::default() };
        self.krise.umfeld.fan_platz = self.fan_wunsch();
        if self.fired { return; }
        if self.feature("vorstandsziele") { self.ziele_brief(); } // roh
        if self.feature("fanerwartung") { // roh
            let (w, z) = (self.fan_platz(), self.club().goal_pos);
            let lage = if w + 2 <= z { "hoch" } else if w >= z + 3 { "ruhig" } else { "gleich" }; // roh
            let k = self.vkey(&format!("uf.fanbrief.{lage}"), "");
            let cn = self.club().name.clone();
            self.msg(5, t("ui.storys.fanvertreter"), t("uf.fanbrief.titel"), &crate::tf!(&k, w, z, cn), Action::None);
        }
    }
    /// A club taken over on a relegation place (Discord 30.12.): the goal lies halfway between its claim and safety.
    fn ziel_aus_abstiegszone(&mut self, start: usize) {
        let l = self.league();
        let (z, sicher) = (self.club().goal_pos, crate::mensch::letzter_sicherer(&self.world, l));
        if start <= sicher || z >= sicher { return; }
        let (neu, n) = ((z + sicher).div_ceil(2), self.world.leagues[l].teams.len());
        let c = &mut self.world.clubs[self.own];
        c.goal_pos = neu;
        c.goal_kind = crate::mensch::ziel_wort(neu, n).to_string();
        self.krise.umfeld.lage = 2;
    }
    /// Clearly better than at the takeover in mid-season (as many places as make a goal missed).
    fn verbessert_auf(&self, rang: usize) -> bool { let s = self.krise.umfeld.start_platz; s > 0 && rang > 0 && rang + u("verfehlt_ab") as usize <= s }
    /// The same now, and out of the relegation places: the board neither threatens nor holds the goal against him.
    pub fn seit_antritt_verbessert(&self) -> bool {
        let rang = self.world.rank_of(self.own);
        self.verbessert_auf(rang) && rang <= crate::mensch::letzter_sicherer(&self.world, self.league())
    }
    /// Saves from before 31.12.: the place at a takeover in mid-season from the results before that day.
    pub fn antritt_nachtragen(&mut self) {
        let (season, u_) = (self.world.season, &self.krise.umfeld);
        if self.fired || u_.start_platz > 0 || u_.saison != season || u_.verein != self.club().id || self.mgr_since / crate::date::SEASON_DAYS != season { return; }
        let tab = self.world.tabelle_vor(self.league(), self.mgr_since % crate::date::SEASON_DAYS);
        let Some(i) = tab.iter().position(|r| r.club == self.own && r.p as f32 >= crate::regeln::f("klima", "saisonziel.tabelle_ab_spielen")) else { return };
        self.krise.umfeld.start_platz = i + 1;
        // a goal he negotiated himself (more ambitious, or with a new contract) stays
        if self.antritt() && self.krise.umfeld.anspruch != 1 { self.ziel_aus_abstiegszone(i + 1); }
        if self.seit_antritt_verbessert() { (self.ultimatum, self.ultimatum_ab) = (None, None); }
    }
    fn antritt(&self) -> bool { self.krise.umfeld.antritt == Some(self.world.season) }
    /// A career started on a day in mid-season (live start, challenge; Fabian 21.12.): the season-start letters dated
    /// before that day go, and the board talks the goal over on the first day, from the table as it stands.
    pub fn stichtag_start(&mut self) {
        let heute = self.abs();
        self.inbox.retain(|m| m.season * crate::date::SEASON_DAYS + m.day >= heute);
        self.krise.umfeld.antritt = Some(self.world.season);
        self.umfeld_saisonstart();
    }
    fn ziele_brief(&mut self) {
        let (z, art, budget) = (self.club().goal_pos, self.club().goal_kind.clone(), crate::world::money(self.transfer_budget));
        let k = self.vkey("uf.ziele.text", "");
        let mut text = crate::tf!(&k, z, art, budget);
        // a start in mid-season: how the goal stands to the club's claim and the table
        if self.antritt() && self.gespielt() as f32 >= crate::regeln::f("klima", "saisonziel.tabelle_ab_spielen") {
            let (lage, r, cn) = (self.krise.umfeld.lage, self.krise.umfeld.rueckstand, self.club().name.clone());
            text = format!("{text}\n\n{}", crate::tf!(&format!("uf.ziele.lage.{lage}"), cn, r)); // roh
        }
        let season = self.world.season;
        for key in self.nebenziele.iter().filter(|x| x.season == season).map(|x| x.key.clone()).collect::<Vec<_>>() {
            text += &format!("\n• {}: {}", self.nebenziel_name(&key), self.nebenziel_stand(&key).1);
        }
        let d = self.zielschritt();
        // a board that already plays in Europe or a job taken in mid-season leaves nothing to talk over
        let sicher = crate::mensch::letzter_sicherer(&self.world, self.league());
        let action = if self.gespielt() > u("gespraech_bis_spiel") as usize && !self.antritt() { Action::None } else {
            let mut o = vec![(crate::id("so").to_string(), crate::tf!("uf.ziele.opt.so", z))];
            if z > 1 { o.push((crate::id("mehr").to_string(), crate::tf!("uf.ziele.opt.mehr", z.saturating_sub(d).max(1), format!("{:.0}", u("budget_anteil") * 100.0)))); }
            if z < sicher { o.push((crate::id("weniger").to_string(), crate::tf!("uf.ziele.opt.weniger", (z + d).min(sicher), format!("{:.0}", u("budget_anteil") * 100.0)))); }
            Action::Wahl { art: format!("vziel:{season}:{}", self.club().id), bezug: vec![], optionen: o }
        };
        self.msg(5, t("meldung.absender.praesident"), &crate::tf!("uf.ziele.titel", crate::date::season_label(season)), &text, action);
    }
    /// A team on course for the agreed goal (a tenth of the league below it at most) gives no reason for an ultimatum,
    /// however bad the mood.
    pub fn ziel_in_reichweite(&self) -> bool { self.seit_antritt_verbessert() || self.ziel_fest() && self.gespielt() >= 5 && self.world.rank_of(self.own) <= self.club().goal_pos + self.zielschritt() }
    fn zielschritt(&self) -> usize { (self.world.leagues[self.league()].teams.len() / 10).max(1) }
    /// The answer to the goals: as proposed, more (money and a bonus for it) or less (costs trust).
    pub fn ziele_antwort(&mut self, sub: &str, key: &str) -> String {
        if sub != format!("{}:{}", self.world.season, self.club().id) || !self.ziel_fest() || self.krise.umfeld.beantwortet || (self.gespielt() > u("gespraech_bis_spiel") as usize && !self.antritt()) { return t("uf.ziele.zu_spaet").into(); }
        self.krise.umfeld.beantwortet = true;
        self.mensch.ziel_angenommen = true;
        let (z, n, d) = (self.club().goal_pos, crate::mensch::letzter_sicherer(&self.world, self.league()), self.zielschritt());
        let geld = crate::world::round_money(self.transfer_budget.max(0.0) * u("budget_anteil") as f64);
        let (neu, anspruch, b, fans, vorstand) = match key {
            "mehr" => (z.saturating_sub(d).max(1), 1, geld, u("mehr_fans"), u("mehr_vorstand")),
            "weniger" => ((z + d).min(n), 2, -geld, u("weniger_fans"), u("weniger_vorstand")),
            _ => { self.grund("Präsidium", t("zentrale.k.ziel"), 0.0, t("ui.seiten.ziel_angenommen")); return crate::tf!("uf.ziele.a_so", z); } // roh
        };
        self.krise.umfeld.anspruch = anspruch;
        self.transfer_budget += b;
        let c = &mut self.world.clubs[self.own];
        c.goal_pos = neu;
        self.ziel_auffrischen();
        self.klima(fans, 0.0, vorstand, t(if anspruch == 1 { "uf.ziele.grund_mehr" } else { "uf.ziele.grund_weniger" }));
        crate::tf!(if anspruch == 1 { "uf.ziele.a_mehr" } else { "uf.ziele.a_weniger" }, neu, crate::world::money(geld))
    }
    /// The own cup the goals speak of: 0 the national cup, else Europe.
    fn zielpokal(&self, europa: bool) -> Option<&crate::cups::Cup> {
        self.world.cups.iter().find(|c| c.teams.contains(&self.own) && if europa { (1..=3).contains(&c.kind) } else { c.kind == 0 && !c.country.is_empty() && c.teams.len() > 4 && !c.lauf.as_ref().is_some_and(|l| l.ligapokal || l.trophy) })
    }
    /// The round the squad's rank among the entrants makes a fair goal (16, 8, 4 clubs left); None: nothing to ask for.
    fn pokalziel(&self, europa: bool) -> Option<usize> {
        let c = self.zielpokal(europa)?;
        let rang = 1 + c.teams.iter().filter(|&&x| !self.world.ist_amateur(x) && self.world.clubs[x].level > self.club().level).count();
        [4, 8, 16].into_iter().find(|&n| rang * 2 <= n)
    }
    /// The goals for the cups, as side goals "pokal:8" (the last eight) and "europa:16".
    pub fn pokalziele(&self) -> Vec<String> {
        if !self.feature("vorstandsziele") || self.gespielt() > u("gespraech_bis_spiel") as usize { return vec![]; } // roh
        [(false, "pokal"), (true, "europa")].iter().filter_map(|(e, k)| Some(format!("{k}:{}", self.pokalziel(*e)?))).collect() // roh
    }
    /// How many clubs were left in the last round the own club played (1 = won it, 0 = not played yet).
    pub fn pokalrunde(&self, europa: bool) -> usize {
        let Some(c) = self.zielpokal(europa) else { return 0 };
        if c.winner == Some(self.own) { return 1; }
        if !c.fx.iter().any(|x| x.f.hg >= 0 && (x.f.h == self.own || x.f.a == self.own)) { return 0; }
        let Some(st) = c.fx.iter().filter(|x| x.f.h == self.own || x.f.a == self.own).map(|x| x.stage).max() else { return 0 };
        // clubs seeded into a later round play there, so they count from its stage on
        let mut teams: Vec<usize> = c.fx.iter().filter(|x| x.stage >= st).flat_map(|x| [x.f.h, x.f.a]).collect();
        teams.sort_unstable();
        teams.dedup();
        // the league phase and the play-offs of Europe come before the last sixteen
        if europa && st < 31 { teams.len().max(17) } else { teams.len() }
    }
    /// Half the league season is played: the board's review against the goal, and what the fans say.
    fn halbzeitbilanz(&mut self) {
        self.krise.umfeld.halbzeit = true;
        let (rang, n) = (self.world.rank_of(self.own), self.world.leagues[self.league()].teams.len());
        if self.feature("vorstandsziele") { // roh
            let z = self.club().goal_pos;
            let lage = if rang < z { "ueber" } else if rang == z || rang <= z + (n / 10).max(1) { "plan" } else { "unter" }; // roh
            let k = self.vkey(&format!("uf.halbzeit.{lage}"), "");
            let season = self.world.season;
            let mut text = crate::tf!(&k, rang, z);
            for key in self.nebenziele.iter().filter(|x| x.season == season).map(|x| x.key.clone()).collect::<Vec<_>>() { text += &format!("\n• {}: {}", self.nebenziel_name(&key), self.nebenziel_stand(&key).1); }
            self.msg(5, t("meldung.absender.praesident"), t("uf.halbzeit.titel"), &text, Action::None);
            let v = match lage { "ueber" => u("halbzeit"), "unter" => -u("halbzeit"), _ => 0.0 }; // roh
            if v != 0.0 { self.klima(0.0, 0.0, v, &crate::tf!("uf.halbzeit.grund", rang, z)); }
        }
        if self.feature("fanerwartung") { // roh
            let w = self.fan_platz();
            let lage = if rang + 2 <= w { "ueber" } else if rang >= w + 3 { "unter" } else { "plan" }; // roh
            let k = self.vkey(&format!("uf.fanhalbzeit.{lage}"), "");
            let cn = self.club().name.clone();
            self.msg(5, t("ui.storys.fanvertreter"), t("uf.fanhalbzeit.titel"), &crate::tf!(&k, rang, w, cn), Action::None);
            let d = match lage { "ueber" => u("halbzeit"), "unter" => -u("halbzeit"), _ => 0.0 }; // roh
            if d != 0.0 { self.klima(d, 0.0, 0.0, &crate::tf!("uf.fan.grund_platz", rang, w)); }
        }
    }
    /// The board's letter at the season's end: place, goal and each side goal with its outcome.
    pub fn saisonbilanz(&mut self, rang: usize, ziel: usize, nebenziele: &[(bool, String)]) {
        let lage = if rang < ziel { "ueber" } else if rang == ziel { "plan" } else { "unter" }; // roh
        let k = self.vkey(&format!("uf.bilanz.{lage}"), "");
        let mut text = crate::tf!(&k, rang, ziel);
        for (ok, z) in nebenziele { text += &format!("\n{} {z}", if *ok { "✓" } else { "✗" }); }
        self.msg(5, "Präsidium", t("ui.game.saisonbilanz"), &text, Action::None); // roh
        let a = self.krise.umfeld.anspruch;
        if a == 1 { let v = u("anspruch_ende"); self.klima(0.0, 0.0, if rang <= ziel { v } else { -v }, t(if rang <= ziel { "uf.bilanz.grund_wort" } else { "uf.bilanz.grund_mund_voll" })); }
    }

    // ------------------------------------------------------------ the fans' expectation
    /// What the fans hope for: the club's name and the squad in equal parts; last season's place pulls it along.
    fn fan_wunsch(&self) -> usize {
        let teams = &self.world.leagues[self.league()].teams;
        let rang = |v: &dyn Fn(usize) -> f32| 1 + teams.iter().filter(|&&x| v(x) > v(self.own)).count();
        let mut w = (rang(&|c| self.world.clubs[c].rep) + rang(&|c| self.world.clubs[c].level)) as f32 / 2.0;
        if self.krise.umfeld.letzter > 0 { let g = u("fan_gewicht_vorsaison"); w = w * (1.0 - g) + self.krise.umfeld.letzter as f32 * g; }
        (w.round() as usize).clamp(1, teams.len().max(1))
    }
    /// The place the fans expect (worked out now for a save from before); after a takeover in mid-season no more than the board.
    pub fn fan_platz(&self) -> usize {
        let w = if self.krise.umfeld.fan_platz > 0 { self.krise.umfeld.fan_platz } else { self.fan_wunsch() };
        if self.krise.umfeld.start_platz > 0 { w.max(self.club().goal_pos) } else { w }
    }
    /// Chance of points the fans see before a match, 0…1: the squads and the home ground.
    fn fan_erwartet(&self, opp: usize, heim: bool) -> f32 {
        let d = crate::mensch::kaderstaerke(&self.world, self.own) - crate::mensch::kaderstaerke(&self.world, opp);
        (0.5 + u("je_staerke") * d + if heim { 1.0 } else { -1.0 } * u(crate::id("heim"))).clamp(0.1, 0.9)
    }
    /// After each own competitive match (its result is in `results`).
    pub fn umfeld_nach_spiel(&mut self, opp: usize, heim: bool, gf: u8, ga: u8, derby: bool, liga: bool) {
        if self.fired { return; }
        if self.feature("fanerwartung") { // roh
            let d = (if gf > ga { 1.0 } else if gf == ga { 0.5 } else { 0.0 }) - self.fan_erwartet(opp, heim);
            let w = d * u("je_spiel") * if derby { u(crate::id("derby")) } else { 1.0 };
            if w.abs() >= u(crate::id("ab")) {
                let art = if derby && gf != ga { if gf > ga { "derbysieg" } else { "derbypleite" } } else if d > 0.0 && gf > ga { if d >= 0.6 { "coup" } else { "sieg" } } else if d > 0.0 { "achtbar" } else if gf < ga && d <= -0.6 { "blamage" } else if gf < ga { "niederlage" } else { "zu_wenig" }; // roh
                let k = self.vkey(&format!("uf.fan.{art}"), "");
                let on = self.world.clubs[opp].name.clone();
                self.klima(w, 0.0, 0.0, &crate::tf!(&k, on, gf, ga));
            }
        }
        let n = self.world.leagues[self.league()].teams.len();
        // double round robin: after n−1 matches everybody was met once
        if liga && !self.krise.umfeld.halbzeit && self.krise.umfeld.saison == self.world.season && n > 2 && self.gespielt() >= n - 1 { self.halbzeitbilanz(); }
    }
    /// The season's end for the fans: the place against their hope.
    pub fn fans_saisonende(&mut self, rang: usize) {
        if rang == 0 { return; }
        if self.feature("fanerwartung") && !self.fired { // roh
            let w = self.fan_platz();
            let d = ((w as f32 - rang as f32) * u("ende_je_platz")).clamp(-u("ende_max"), u("ende_max"));
            let lage = if d >= u("ende_je_platz") * 2.0 { "ueber" } else if d <= -u("ende_je_platz") * 3.0 { "unter" } else { "plan" }; // roh
            let cn = self.club().name.clone();
            let k = self.vkey(&format!("uf.fanende.{lage}"), "");
            self.news_eigen(&crate::tf!("uf.fanende.titel", cn.clone()), &crate::tf!(&k, rang, w, cn));
            if d != 0.0 { self.klima(d, 0.0, 0.0, &crate::tf!("uf.fan.grund_platz", rang, w)); }
        }
        self.krise.umfeld.letzter = rang;
    }
    /// The terraces' weight in the boardroom: a loved coach gets a longer rope, a disliked one a shorter (points on the
    /// ultimatum line; negative = more patience).
    pub fn fan_rueckhalt(&self) -> f32 {
        if !self.feature("fanerwartung") { return 0.0; } // roh
        let e = self.fans_eff();
        if e >= u("beliebt_ab") { -u(crate::id("rueckhalt")) } else if e < u("unbeliebt_unter") { u(crate::id("rueckhalt")) } else { 0.0 }
    }

    // ------------------------------------------------------------ dismissal
    /// Season end, after promotion and relegation: the board judges the year. Relegation against the goal, the goal missed
    /// by far or for the second year in a row cost the job when the trust is low too.
    pub fn saisonende_urteil(&mut self, rang: usize, ziel: usize, n: usize, abgestiegen: bool, erwartet: bool) {
        let weit = if !abgestiegen && self.verbessert_auf(rang) { 0 } else { rang as i32 - ziel as i32 };
        let u_ = &mut self.krise.umfeld;
        u_.verfehlt = if weit >= u("verfehlt_ab") as i32 { u_.verfehlt.saturating_add(1) } else { 0 };
        let jahre = u_.verfehlt;
        if abgestiegen { u_.letzter = 0; }
        if self.fired || rang == 0 || !self.feature("entlassung") || self.abs() < self.mgr_since + u("urteil_ab_tagen") as u32 { return; } // roh
        let linie = self.ultimatum_schwelle();
        let v = self.mensch.vorstand;
        // a club that was expected to go down does not sack its coach for going down
        let abstieg = abgestiegen && !erwartet;
        let grund = if abstieg && v < linie + u("luft_abstieg") { "abstieg" } // roh
            else if jahre >= 2 && v < linie + u("luft_zweimal") { "zweimal" } // roh
            else if weit as f32 >= n as f32 * u("weit_anteil") && v < linie + u("luft_weit") { "weit" } // roh
            else {
                if abstieg { let k = self.vkey("uf.urteil.bleibt", ""); self.msg(5, "Präsidium", t("uf.urteil.bleibt_titel"), &crate::tf!(&k, rang, ziel), Action::None); } // roh
                return;
            };
        let k = self.vkey(&format!("uf.urteil.{grund}"), "");
        let why = crate::tf!(&k, rang, ziel);
        // the meeting of the members no longer waits for his speech
        self.inbox.retain(|m| !matches!(&m.action, Action::Wahl { art, .. } if art.starts_with("mv:")) || m.done);
        self.fire(&why);
    }
    /// The figures behind a sacking, for the letter: place, goal, the last five matches, the terraces.
    pub fn entlassung_begruendung(&self) -> String {
        let alle = self.spiele_seit(0, false);
        let l5 = &alle[alle.len().saturating_sub(5)..];
        let pkt = punkte(l5);
        let e = self.fans_eff();
        crate::tf!("uf.entlassung.zahlen", self.world.rank_of(self.own), self.club().goal_pos, pkt, l5.len(), t(if e >= u("beliebt_ab") { "uf.entlassung.fans_gut" } else if e < u("unbeliebt_unter") { "uf.entlassung.fans_schlecht" } else { "uf.entlassung.fans_geteilt" }))
    }
    /// How the supporters and the dressing room take it.
    pub fn entlassung_echo(&mut self) {
        let e = self.fans_eff();
        let lage = if e >= u("beliebt_ab") { "beliebt" } else if e < u("unbeliebt_unter") { "unbeliebt" } else { "geteilt" }; // roh
        let (cn, coach) = (self.club().name.clone(), self.coach.clone());
        let k = self.vkey(&format!("uf.echo.{lage}"), "");
        self.news_eigen(&crate::tf!(&format!("uf.echo.titel.{lage}"), cn.clone(), coach.clone()), &crate::tf!(&k, cn, coach));
        if let Some(p) = self.kapitaen() {
            let gut = self.world.players[p].morale >= 50.0;
            let k = self.vkey(if gut { "uf.echo.kapitaen_gut" } else { "uf.echo.kapitaen_kuehl" }, "");
            let n = self.world.players[p].name.clone();
            self.msg(1, &n, t("uf.echo.kapitaen_titel"), &crate::tf!(&k, n.clone()), Action::None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") }
    fn brief(c: &Career) -> usize { c.inbox.iter().position(|m| matches!(&m.action, Action::Wahl { art, .. } if art.starts_with("vziel:"))).expect("goals letter") }
    /// A start in mid-season: the goal fits the place in the table, whatever the squad's rank says.
    #[test]
    fn ziel_im_laufe_der_saison_nach_tabelle() {
        let mut c = karriere();
        let l = c.league();
        crate::mlimport::nachspielen(&mut c, 171, &[l]);
        let rang = c.world.rank_of(c.own);
        assert!(c.gespielt() >= 6);
        c.stichtag_start();
        let z = c.club().goal_pos;
        assert!(z <= rang + c.zielschritt() && z <= crate::mensch::letzter_sicherer(&c.world, l), "goal {z} for place {rang}");
        assert!(c.inbox.iter().any(|m| m.body.contains(&c.club().name)), "the letter says how the goal stands");
        // the claim against the table (Fabian 21.12.), 18 clubs, 19 matches left
        let tab = [40, 38, 36, 34, 30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 6, 4];
        assert_eq!(antritt_ziel(1, 4, &tab, 34, 19.0, 15, 1), (1, 1), "a big club fourth, 6 behind: still the title");
        assert_eq!(antritt_ziel(1, 12, &tab, 18, 19.0, 15, 1), (3, 2), "twelfth and 22 behind: the places that can still be reached");
        assert_eq!(antritt_ziel(14, 3, &tab, 36, 19.0, 15, 1), (4, 3), "a promoted club third: a step above, not the title");
        assert_eq!(antritt_ziel(2, 1, &tab, 40, 19.0, 15, 1), (2, 0), "ahead of the claim by a little: the claim");
    }
    /// Discord 30.12.: taken over as the last, now clearly better: no threat, and nobody expects the squad's place.
    #[test]
    fn uebernahme_als_letzter() {
        let mut c = karriere();
        assert_eq!(c.krise.umfeld.start_platz, 0, "a start before the season: as before");
        assert_eq!(c.fan_platz(), c.krise.umfeld.fan_platz);
        let l = c.league();
        crate::mlimport::nachspielen(&mut c, 171, &[l]);
        c.own = c.world.table(l).last().unwrap().club;
        for p in c.club().squad.clone() { c.world.players[p].ovr = 99.0; } // a claim far above the place
        c.world.day += 1;
        c.mgr_since = c.abs();
        c.stichtag_start();
        let (n, sicher) = (c.world.leagues[l].teams.len(), crate::mensch::letzter_sicherer(&c.world, l));
        let z = c.club().goal_pos;
        assert_eq!(c.krise.umfeld.start_platz, n);
        assert!(z > crate::mensch::anspruch(&c.world, c.own) && z < sicher && c.fan_platz() >= z, "goal {z}, fans {}", c.fan_platz());
        // a save from before knows neither the place nor the eased goal
        let mut alt = c.clone();
        alt.krise.umfeld.start_platz = 0;
        alt.world.clubs[alt.own].goal_pos = 1;
        alt.antritt_nachtragen();
        assert_eq!((alt.krise.umfeld.start_platz, alt.club().goal_pos), (n, (1 + sicher).div_ceil(2)));
        // now just safe, behind the goal, long enough in office
        let tab = c.world.table(l);
        c.world.leagues[l].deduct.push((c.own, tab[n - 1].pts - tab[sicher - 1].pts - 1));
        c.world.day += 100;
        c.ultimatum = None;
        assert!(c.seit_antritt_verbessert() && c.world.rank_of(c.own) > c.club().goal_pos);
        c.klima(0.0, 0.0, -100.0, "Test");
        c.krise_pruefen();
        assert!(c.ultimatum.is_none() && !c.krise.gehalten && !c.fired, "no threat");
        c.krise.umfeld.start_platz = 0;
        c.klima(0.0, 0.0, -1.0, "Test");
        assert!(c.ultimatum.is_some(), "without the takeover the threat comes as before");
    }
    #[test]
    fn ziel_steht_und_wird_besprochen() {
        let mut c = karriere();
        let (z, tb) = (c.club().goal_pos, c.transfer_budget);
        assert!(c.ziel_fest());
        let l = c.league();
        c.world.clubs[c.own].goal_pos = z + 1;
        c.ziel_auffrischen();
        assert_eq!(c.club().goal_pos, z + 1, "a fixed goal does not follow the table");
        c.world.clubs[c.own].goal_pos = z.max(3);
        let i = brief(&c);
        let Action::Wahl { art, .. } = c.inbox[i].action.clone() else { unreachable!() };
        let sub = art.split_once(':').unwrap().1.to_string();
        c.ziele_antwort(&sub, "mehr");
        assert!(c.club().goal_pos < z.max(3) && c.transfer_budget > tb && c.krise.umfeld.anspruch == 1);
        let tb = c.transfer_budget;
        c.ziele_antwort(&sub, "mehr");
        assert_eq!(c.transfer_budget, tb, "only once");
        // off: the goal follows squad and table as before
        c.aus.push("vorstandsziele".into());
        c.ziel_auffrischen();
        assert!(!c.ziel_fest() && c.club().goal_pos <= c.world.leagues[l].teams.len());
    }
    #[test]
    fn pokalziel_und_runde() {
        let mut c = karriere();
        let Some(ci) = c.world.cups.iter().position(|x| x.kind == 0 && !x.country.is_empty() && x.teams.contains(&c.own) && x.teams.len() > 4) else { return };
        c.world.clubs[c.own].level = 99.0;
        assert_eq!(c.pokalziel(false), Some(4));
        let (own, t) = (c.own, c.world.cups[ci].teams.iter().copied().find(|&x| x != c.own).unwrap());
        let mut fx = vec![];
        let anderer = c.world.cups[ci].teams.iter().copied().filter(|&x| x != own && x != t).take(2).collect::<Vec<_>>();
        for (h, a) in [(own, t), (anderer[0], anderer[1])] { fx.push(crate::cups::CupFx { f: crate::world::Fixture { day: 200, h, a, hg: 1, ag: 0, zeit: 0 }, stage: 24, leg: 0, neutral: false, pens: None, et: false, remis: 0 }); }
        c.world.cups[ci].fx = fx;
        c.world.cups[ci].winner = None;
        assert_eq!(c.pokalrunde(false), 4, "two ties = the last four");
        assert!(c.nebenziel_stand("pokal:4").0 && c.nebenziel_stand("pokal:8").0);
        c.world.cups[ci].winner = Some(own);
        assert_eq!(c.pokalrunde(false), 1);
    }
    #[test]
    fn fans_nach_erwartung() {
        let mut c = karriere();
        let teams = c.world.leagues[c.league()].teams.clone();
        let schwach = *teams.iter().filter(|&&x| x != c.own).min_by(|a, b| c.world.clubs[**a].level.partial_cmp(&c.world.clubs[**b].level).unwrap()).unwrap();
        let wirkung = |c: &Career, gf, ga, derby| { let mut k = c.clone(); k.krise.umfeld.halbzeit = true; let f0 = k.fans; k.umfeld_nach_spiel(schwach, true, gf, ga, derby, true); k.fans - f0 };
        let (sieg, pleite) = (wirkung(&c, 1, 0, false), wirkung(&c, 0, 1, false));
        assert!(sieg >= 0.0 && pleite < 0.0 && pleite.abs() > sieg, "losing to the weakest hurts more than beating it helps: {sieg} {pleite}");
        assert!(wirkung(&c, 0, 1, true) < pleite, "a derby counts more");
        c.aus.push("fanerwartung".into());
        assert_eq!(wirkung(&c, 0, 1, true), 0.0);
        assert_eq!(c.fan_rueckhalt(), 0.0);
    }
    #[test]
    fn urteil_und_schalter() {
        let mut c = karriere();
        c.mgr_since = 31;
        let n = c.world.leagues[c.league()].teams.len();
        c.world.day = 351;
        c.mensch.vorstand = 20.0;
        let mut aus = c.clone();
        aus.aus.push("entlassung".into());
        aus.saisonende_urteil(n, 3, n, true, false);
        aus.klima(0.0, 0.0, -20.0, "Test");
        assert!(!aus.fired && aus.ultimatum.is_none(), "switched off nobody is sacked");
        let mut erwartet = c.clone();
        erwartet.mensch.vorstand = 60.0;
        erwartet.saisonende_urteil(n, n, n, true, true);
        assert!(!erwartet.fired, "relegation as expected");
        c.saisonende_urteil(n, 3, n, true, false);
        assert!(c.fired && c.inbox.iter().any(|m| m.body.contains(&c.club().name)));
    }
    /// Balance: sackings and the mood over a season, the eleven set before each match, features on and off, clubs of different strength.
    #[test]
    #[ignore]
    fn messen_entlassungen() {
        for aus in [std::env::var("CALCIOM_AUS").is_ok()] {
            let (mut raus, mut ult, mut fans, mut n) = (0, 0, 0.0, 0.0);
            for seed in 21..29u64 {
                let mut c = Career::new(crate::world::testwelt(seed), (seed as usize * 37) % 200, "Test");
                if aus { c.aus.extend(["vorstandsziele".to_string(), "fanerwartung".to_string()]); }
                let mut vor = false;
                let mut zeile = String::new();
                for _ in crate::date::KARRIERE_START..crate::date::SEASON_DAYS - 2 {
                    if c.today_match().is_some() { c.auto_lineup(); let r = c.prepare_match(None); c.apply_own_match(r); c.press = None; }
                    if c.ultimatum.is_some() && !vor { ult += 1; }
                    vor = c.ultimatum.is_some();
                    if c.fired { raus += 1; zeile = c.history.last().cloned().unwrap_or_default(); break; }
                    if c.world.day == 331 { fans += c.fans; n += 1.0; }
                    if c.end_day().is_err() { break; }
                }
                eprintln!("aus={aus} {seed} {} fired={} Ziel {} Platz {} Vertrauen {:.0} Fans {:.0} {zeile}", c.club().name, c.fired, c.club().goal_pos, c.world.rank_of(c.own), c.mensch.vorstand, c.fans);
            }
            eprintln!("aus={aus}: entlassen {raus}/8, Ultimaten {ult}, Fans {:.0}", fans / f32::max(n, 1.0));
        }
    }
}
