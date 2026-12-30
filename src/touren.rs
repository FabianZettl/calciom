//! Invitations to friendly tournaments and tours (Fabian 01.12.: International Champions Cup, Asia tour, USA tour …):
//! a fixed plan of several friendlies in the summer preparation or the winter break, accepted or declined in the
//! inbox. Who is asked depends on club size, country and, for real tournaments, on having really taken part
//! (assets/regeln/touren.toml). Own matches are friendlies of vorbereitung.rs (FL27 or simulated). Off with the
//! feature "touren".
use crate::game::*;
use crate::mensch::{arr, zufall};
use crate::vorbereitung::Termin;
use crate::world::money;
use serde::{Deserialize, Serialize};

fn t(k: &str) -> &'static str { crate::inhalt::t(k) }
fn r(k: &str) -> f32 { crate::regeln::f("touren", &format!("regeln.{k}")) }

/// A result of the tournament: home, away, goals, who goes through (`sieger`).
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Erg { pub h: usize, pub a: usize, pub hg: u8, pub ag: u8, pub sieger: usize }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Tour {
    pub id: String,
    pub season: u32,
    pub verein: usize,
    /// 0 invited, 1 accepted (saves from before the season began in July: dates set at the season's change), 2 in the calendar, 3 over, 4 declined or cancelled.
    pub stand: u8,
    /// Days of the own matches; the journey out is the day before the first.
    pub tage: Vec<u32>,
    pub teams: Vec<usize>,
    pub antritt: f64,
    pub praemie: f64,
    pub kosten: f64,
    pub ergebnisse: Vec<Erg>,
}

fn defs() -> &'static Vec<serde_json::Value> { arr("touren", "tour") }
pub fn def(id: &str) -> Option<&'static serde_json::Value> { defs().iter().find(|x| x["id"] == id) }
pub fn name(id: &str) -> &'static str { def(id).and_then(|x| x["name"].as_str()).unwrap_or("") }
fn z(d: &serde_json::Value, k: &str) -> f64 { d[k].as_f64().unwrap_or(0.0) }
fn ids(d: &serde_json::Value) -> Vec<u32> { d["pool"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64()).map(|x| x as u32).collect()).unwrap_or_default() }
fn laender(d: &serde_json::Value, k: &str) -> Vec<String> { d[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() }
/// Round robin by place in `teams` (0 is the own club); the own match first in every round.
fn runde(n: usize, k: usize) -> &'static [(usize, usize)] {
    match (n, k) { (2, 0) => &[(0, 1)], (3, 0) => &[(0, 1)], (3, 1) => &[(0, 2), (1, 2)], (4, 0) => &[(0, 1), (2, 3)], (4, 1) => &[(0, 2), (1, 3)], (4, 2) => &[(0, 3), (1, 2)], _ => &[] }
}

impl Tour {
    fn format(&self) -> &'static str { def(&self.id).and_then(|d| d["format"].as_str()).unwrap_or(crate::id("tour")) }
    /// Points table of a tournament in table form.
    pub fn tabelle(&self) -> Vec<(usize, i32, i32, i32)> {
        let mut v: Vec<(usize, i32, i32, i32)> = self.teams.iter().map(|&c| (c, 0, 0, 0)).collect();
        for e in &self.ergebnisse {
            for (c, gf, ga) in [(e.h, e.hg as i32, e.ag as i32), (e.a, e.ag as i32, e.hg as i32)] {
                if let Some(x) = v.iter_mut().find(|x| x.0 == c) { x.1 += if gf > ga { 3 } else if gf == ga { 1 } else { 0 }; x.2 += gf - ga; x.3 += gf; }
            }
        }
        v.sort_by_key(|x| std::cmp::Reverse((x.1, x.2, x.3)));
        v
    }
}

impl Career {
    /// The country by the rules file (its German name in every interface language).
    fn tour_land(&self, c: usize) -> String { let l = self.world.clubs[c].league; self.world.regel_land(l).map_or_else(|| self.world.leagues[l].land.clone(), |x| x.name.clone()) }
    fn tour_uefa(&self, c: usize) -> bool { self.world.regel_land(self.world.clubs[c].league).is_some_and(|x| x.verband == "UEFA") }
    /// Would this tournament ask us at all?
    fn tour_passt(&self, d: &serde_json::Value) -> bool {
        let pool = ids(d);
        if !pool.is_empty() { return pool.contains(&self.club().id); }
        let (p, fuer) = (self.prestige(), laender(d, crate::id("fuer")));
        p >= z(d, crate::id("prestige_ab")) && d["prestige_bis"].as_f64().is_none_or(|x| p < x) && self.tour_uefa(self.own) && (fuer.is_empty() || fuer.contains(&self.tour_land(self.own)))
    }
    /// The other teams: real tournaments from those who really took part (the host first), tours the strongest clubs of
    /// the countries visited, the rest clubs of about our strength.
    fn tour_gegner(&self, d: &serde_json::Value, salz: &str) -> Vec<usize> {
        let (pool, ld, own) = (ids(d), laender(d, crate::id("laender")), self.own);
        let lv = self.club().level;
        let los = |c: usize| zufall(&[crate::id("tourgegner"), salz, &self.world.clubs[c].id.to_string()]);
        let mut v: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != own && self.world.erste_von(c).is_none() && self.world.clubs[c].squad.len() >= 14).filter(|&c| {
            if !pool.is_empty() { return pool.contains(&self.world.clubs[c].id); }
            if !ld.is_empty() && !ld.contains(&self.tour_land(c)) { return false; }
            d["format"] == "tour" || (self.tour_uefa(c) && (self.world.clubs[c].level - lv).abs() <= r(crate::id("staerke")))
        }).collect();
        if pool.is_empty() && d["format"] == "tour" { v.sort_by(|a, b| self.world.clubs[*b].level.total_cmp(&self.world.clubs[*a].level)); v.truncate(12); }
        let wirt = z(d, crate::id("gastgeber")) as u32;
        v.sort_by(|a, b| (self.world.clubs[*b].id == wirt).cmp(&(self.world.clubs[*a].id == wirt)).then(los(*a).total_cmp(&los(*b))));
        v.truncate((z(d, crate::id("teams")) as usize).clamp(2, 4) - 1);
        v
    }
    /// The first days on which the plan fits between the own dates; None when it doesn't.
    fn tour_tage(&self, d: &serde_json::Value) -> Option<Vec<u32>> {
        let (n, ab) = (z(d, crate::id("spiele")) as u32, z(d, crate::id("abstand")) as u32);
        (z(d, crate::id("von")) as u32..=z(d, crate::id("bis")) as u32).find(|&x| self.tag_frei(x - 1, (n - 1) * ab + 2)).map(|x| (0..n).map(|k| x + k * ab).collect())
    }
    /// Daily, after the friendlies: invitations, the journey, the results of the day, the end.
    pub fn touren_tag(&mut self) {
        let (d, abs, season) = (self.world.day, self.abs(), self.world.season);
        // unanswered invitations lapse
        let mut verfallen = vec![];
        for m in self.inbox.iter_mut() {
            if let (false, Action::Wahl { art, .. }) = (m.done, &m.action) { if let Some(x) = art.strip_prefix(crate::id("tour:")) { if m.frist > 0 && m.frist <= abs { verfallen.push(x.to_string()); m.done = true; m.read = true; } } }
        }
        for x in verfallen { if let Some(i) = self.tour_index(&x).filter(|&i| self.touren[i].stand == 0) { self.touren[i].stand = 4; } }
        if self.feature("touren") && !self.fired { // roh
            let schon = |c: &Career, s: u32, f: &str| c.touren.iter().any(|x| x.season == s && x.verein == c.own && def(&x.id).is_some_and(|d| d["fenster"] == f));
            // a new career begins after that day: the invitations come on its second day
            let sommer = d == r(crate::id("sommer_tag")) as u32 || season == 0 && d == crate::date::KARRIERE_START + 1;
            if sommer && !schon(self, season, crate::id("sommer")) { self.tour_einladungen(crate::id("sommer")); }
            if d == r(crate::id("winter_tag")) as u32 { self.tour_einladungen(crate::id("winter")); }
        }
        for i in 0..self.touren.len() {
            if self.touren[i].stand != 2 || self.touren[i].season != season || self.touren[i].verein != self.own { continue; }
            if self.touren[i].tage[0] == d + 1 { self.tour_abreise(i); }
            if let Some(k) = self.touren[i].tage.iter().position(|&x| x == d) { self.tour_spieltag(i, k); }
        }
        self.tour_warnungen();
    }
    pub(crate) fn tour_index(&self, sub: &str) -> Option<usize> {
        let (id, s) = sub.split_once(':')?;
        let s: u32 = s.parse().ok()?;
        self.touren.iter().position(|x| x.id == id && x.season == s && x.verein == self.own)
    }
    fn tour_einladungen(&mut self, fenster: &str) {
        let season = self.world.season;
        let mut kand: Vec<&'static serde_json::Value> = defs().iter().filter(|d| d["fenster"] == fenster && self.tour_passt(d)
            && zufall(&[crate::id("tour"), d["id"].as_str().unwrap_or(""), &self.club().id.to_string(), &season.to_string()]) < z(d, crate::id("chance")) as f32).collect();
        kand.sort_by(|a, b| z(b, crate::id("antritt")).total_cmp(&z(a, crate::id("antritt"))));
        let mut n = 0;
        for d in kand {
            if n >= r(crate::id("hoechstens")) as usize { break; }
            let id = d["id"].as_str().unwrap_or("").to_string();
            let Some(tage) = self.tour_tage(d) else { continue };
            let mut teams = vec![self.own];
            teams.extend(self.tour_gegner(d, &format!("{id}:{season}")));
            if teams.len() != (z(d, crate::id("teams")) as usize).clamp(2, 4) || self.tour_index(&format!("{id}:{season}")).is_some() { continue; }
            // a small club has size 0, and whole thousands were too coarse for it: everything read 0 (Kai 27.12.)
            let (p, sk) = (self.prestige().max(r(crate::id("groesse_mindestens")) as f64), self.skala());
            let rund = |x: f64| if x > 0.0 { crate::world::round_money(x).max(100.0) } else { 0.0 };
            let tour = Tour { id: id.clone(), season, verein: self.own, stand: 0, antritt: rund(z(d, crate::id("antritt")) * p * sk), praemie: rund(z(d, crate::id("praemie")) * p * sk), kosten: rund(z(d, crate::id("kosten")) * p * sk), tage, teams, ergebnisse: vec![] };
            let frist = (r(crate::id("zusagetage")) as u32).min(tour.tage[0] - 1 - self.world.day);
            let gegner: Vec<String> = tour.teams[1..].iter().map(|&c| self.world.clubs[c].name.clone()).collect();
            let (von, bis) = (crate::date::long(season, tour.tage[0]), crate::date::long(season, *tour.tage.last().unwrap()));
            let mut body = crate::tf!("ui.tour.einladung_text", name(&id), t(&format!("ui.tour.region.{id}")), t(&format!("ui.tour.format.{}", tour.format())), gegner.join(", "), tour.tage.len(), von, bis);
            body = format!("{body}\n\n{}", crate::tf!("ui.tour.einladung_geld", money(tour.antritt), money(tour.kosten), money(tour.praemie), frist)); // roh
            let opts = vec![(crate::id("zusagen").to_string(), t("ui.vorb.anfrage_zusagen").to_string()), (crate::id("absagen").to_string(), t("ui.vorb.anfrage_absagen").to_string())];
            self.msg(1, name(&id), &crate::tf!("ui.tour.einladung_titel", name(&id)), &body, Action::Wahl { art: format!("tour:{id}:{season}"), bezug: vec![], optionen: opts });
            self.inbox[0].frist = self.abs() + frist.max(1);
            self.touren.push(tour);
            n += 1;
        }
    }
    /// The answer to an invitation.
    pub fn tour_antwort(&mut self, sub: &str, key: &str) -> String {
        let a = self.tour_antwort_roh(sub, key);
        self.tour_warnungen();
        a
    }
    fn tour_antwort_roh(&mut self, sub: &str, key: &str) -> String {
        let Some(i) = self.tour_index(sub).filter(|&i| self.touren[i].stand == 0) else { return t("ui.vorb.unbekannt").into() };
        let tour = self.touren[i].clone();
        let n = name(&tour.id);
        let gross = tour.antritt >= r(crate::id("gross")) as f64 * self.skala();
        if key != crate::id("zusagen") {
            self.touren[i].stand = 4;
            if gross { self.klima(0.0, 0.0, r(crate::id("absage_vorstand")), &crate::tf!("ui.tour.grund_absage", n)); return crate::tf!("ui.tour.abgesagt_gross", n); }
            return crate::tf!("ui.tour.abgesagt", n);
        }
        let (a, b) = (tour.tage[0] - 1, *tour.tage.last().unwrap());
        let belegt = if tour.season == self.world.season { !self.tag_frei(a, b - a + 1) } else { self.touren.iter().any(|x| x.stand == 1 && x.season == tour.season && x.verein == self.own && x.tage[0] - 1 <= b && a <= *x.tage.last().unwrap()) };
        if belegt {
            let weg: Vec<String> = self.tour_im_weg(a, b).into_iter().map(|(d, w)| format!("{w} ({})", crate::date::long(tour.season, d))).collect(); // roh
            self.touren[i].stand = 4;
            return crate::tf!("ui.tour.belegt", n, if weg.is_empty() { crate::date::long(tour.season, a) } else { weg.join(", ") });
        }
        self.touren[i].stand = 1;
        if gross { self.klima(0.0, 0.0, r(crate::id("zusage_vorstand")), &crate::tf!("ui.tour.grund_zusage", n)); }
        if tour.season == self.world.season { self.tour_eintragen(i); }
        crate::tf!("ui.tour.zugesagt", n, crate::date::long(tour.season, tour.tage[0]))
    }
    /// What keeps the days a to b from being free (the same days as `tag_frei`): day and name of every match, trip or camp.
    pub(crate) fn tour_im_weg(&self, a: u32, b: u32) -> Vec<(u32, String)> {
        let mut v: Vec<(u32, String)> = self.own_fixtures().iter().filter(|(_, f)| self.tag_stoert(f.day, a, b)).map(|(_, f)| (f.day, self.world.clubs[if f.h == self.own { f.a } else { f.h }].name.clone())).collect();
        for m in self.termine.iter().filter(|m| m.ergebnis.is_none() && m.tag <= b && a < m.tag + m.tage.max(1)) {
            let x = (m.tag, self.termin_name(m));
            if !v.contains(&x) { v.push(x); }
        }
        v.sort();
        v
    }
    /// The open tour invitation a match on day d would rule out.
    pub fn tour_offen_am(&self, d: u32) -> Option<&Tour> {
        self.touren.iter().find(|x| x.stand == 0 && x.season == self.world.season && x.verein == self.own && self.tag_stoert(d, x.tage[0] - 1, *x.tage.last().unwrap()))
    }
    pub fn tour_warnung(&self, x: &Tour) -> String { crate::tf!("ui.tour.testspiel_warnung", name(&x.id), crate::date::long(x.season, x.tage[0]), crate::date::long(x.season, *x.tage.last().unwrap())) }
    /// An open invitation names what is in its way, an open friendly request names the invitation it would rule out.
    pub fn tour_warnungen(&mut self) {
        let offen: Vec<Tour> = self.touren.iter().filter(|x| x.season == self.world.season && x.verein == self.own && matches!(x.stand, 0 | 4)).cloned().collect();
        for x in offen {
            let (a, b, art) = (x.tage[0] - 1, *x.tage.last().unwrap(), format!("tour:{}:{}", x.id, x.season)); // roh
            let zeilen: Vec<String> = if x.stand == 0 { self.tour_im_weg(a, b).into_iter().map(|(d, w)| format!("\n\n{}", crate::tf!("ui.tour.im_weg", w, crate::date::long(x.season, d)))).collect() } else { vec![] }; // roh
            let warnung = format!("\n\n{}", self.tour_warnung(&x)); // roh
            for i in 0..self.inbox.len() {
                let Action::Wahl { art: ma, .. } = &self.inbox[i].action else { continue };
                if self.inbox[i].done { continue; }
                let tag = ma.strip_prefix(crate::id("testanfrage:")).and_then(|s| s.split(':').nth(1)?.parse::<u32>().ok());
                let (selbst, trifft) = (*ma == art, tag.is_some_and(|d| self.tag_stoert(d, a, b)));
                let m = &mut self.inbox[i];
                if selbst { for z in &zeilen { if !m.body.contains(z.as_str()) { m.body += z; m.read = false; } } }
                if trifft && x.stand == 4 { m.body = m.body.replace(&warnung, ""); }
                if trifft && x.stand == 0 && !m.body.contains(&warnung) { m.body += &warnung; }
            }
        }
    }
    /// The plan into the calendar: the whole span is taken, every own match is a friendly with its tournament.
    fn tour_eintragen(&mut self, i: usize) {
        let x = self.touren[i].clone();
        self.touren[i].stand = 2;
        self.termine.push(Termin { tag: x.tage[0] - 1, art: 3, turnier: x.id.clone(), tage: x.tage.last().unwrap() + 2 - x.tage[0], ..Default::default() });
        let n = if x.format() == "ko" { 1 } else { x.tage.len() };
        for k in 0..n { self.tour_spiel(i, k, x.teams[k + 1], if x.format() == "ko" { 20 } else { k as u8 }); }
    }
    fn tour_spiel(&mut self, i: usize, k: usize, gegner: usize, stufe: u8) {
        let (tag, id) = (self.touren[i].tage[k], self.touren[i].id.clone());
        self.termine.push(Termin { tag, art: 0, gegner, turnier: id, selbst: true, stufe, ..Default::default() });
        self.testspiel_als_spieltag(self.termine.len() - 1);
    }
    /// The new season's fixtures are there: last season's dates go, accepted summer tours get their days or are called off.
    pub fn touren_saison(&mut self) {
        self.termine.clear();
        let season = self.world.season;
        self.touren.retain(|x| x.season >= season);
        for i in 0..self.touren.len() {
            if self.touren[i].stand != 1 { continue; }
            let n = name(&self.touren[i].id);
            let tage = def(&self.touren[i].id).and_then(|d| self.tour_tage(d)).filter(|_| self.touren[i].verein == self.own && self.feature("touren")); // roh
            match tage {
                Some(tg) => { self.touren[i].tage = tg; self.tour_eintragen(i); }
                None => { self.touren[i].stand = 4; if self.touren[i].verein == self.own { self.msg(1, n, &crate::tf!("ui.tour.ausfall_titel", n), &crate::tf!("ui.tour.ausfall_text", n), Action::None); } }
            }
        }
    }
    /// The day before the first match: the journey costs condition, the money comes, the team grows closer.
    fn tour_abreise(&mut self, i: usize) {
        let x = self.touren[i].clone();
        let Some(d) = def(&x.id) else { return };
        self.tour_reise(z(d, crate::id("reise")) as f32);
        self.event_summand_dazu(crate::regeln::f("vorbereitung", "reise.teamgeist"));
        self.book(t("ui.vorb.antritt"), x.antritt);
        self.book(t("ui.vorb.buchung"), -x.kosten);
        self.klima(z(d, crate::id("fans")) as f32, 0.0, 0.0, &crate::tf!("ui.tour.grund_fans", name(&x.id)));
    }
    fn tour_reise(&mut self, v: f32) { for p in self.squad() { let pl = &mut self.world.players[p]; pl.fit = (pl.fit - v).max(30.0).min(pl.fit); } }
    /// A match day of a tournament: our result, the other match, the next pairing or the end.
    fn tour_spieltag(&mut self, i: usize, k: usize) {
        let (x, d) = (self.touren[i].clone(), self.world.day);
        let Some((g, (a, b))) = self.termine.iter().find(|m| m.art == 0 && m.turnier == x.id && m.tag == d).and_then(|m| m.ergebnis.map(|e| (m.gegner, e))) else { return };
        let ko = x.format() == "ko";
        // the shoot-out as it was played, a simulated one by lot
        let gewonnen = if a != b { a > b } else {
            let key = format!("tour:{}", x.id); // roh
            let pens = self.world.cups.iter().filter(|c| c.kind == 6 && c.key == key).flat_map(|c| c.fx.iter()).find(|f| f.f.day == d).and_then(|f| f.pens);
            pens.map_or_else(|| zufall(&[crate::id("elfmeter"), &x.id, &self.abs().to_string()]) < 0.5, |p| p.0 > p.1)
        };
        self.touren[i].ergebnisse.push(Erg { h: self.own, a: g, hg: a, ag: b, sieger: if gewonnen { self.own } else { g } });
        let paare: Vec<(usize, usize)> = if ko {
            if k == 0 { vec![(x.teams[2], x.teams[3])] } else {
                let halb = &x.ergebnisse;
                let rest: Vec<usize> = x.teams.iter().copied().filter(|&c| c != self.own && c != g).collect();
                // the match we are not in is between the other two: third place or the final
                if halb.len() < 2 { vec![] } else { vec![(rest[0], rest[1])] }
            }
        } else if x.format() == "liga" { runde(x.teams.len(), k)[1..].iter().map(|&(p, q)| (x.teams[p], x.teams[q])).collect() } else { vec![] };
        for (h, w) in paare {
            let e = self.world.play(h, w, 1, None, None);
            let s = if e.hg != e.ag { if e.hg > e.ag { h } else { w } } else if zufall(&[crate::id("elfmeter"), &h.to_string(), &self.abs().to_string()]) < 0.5 { h } else { w };
            self.touren[i].ergebnisse.push(Erg { h, a: w, hg: e.hg, ag: e.ag, sieger: s });
        }
        if k + 1 < x.tage.len() {
            if ko {
                let e = self.touren[i].ergebnisse[1].clone();
                let verlierer = if e.sieger == e.h { e.a } else { e.h };
                let (geg, st) = if gewonnen { (e.sieger, 34) } else { (verlierer, 21) };
                self.tour_spiel(i, k + 1, geg, st);
            }
            return;
        }
        self.tour_ende(i);
    }
    fn tour_ende(&mut self, i: usize) {
        self.touren[i].stand = 3;
        let x = self.touren[i].clone();
        for m in self.termine.iter_mut().filter(|m| m.art == 3 && m.turnier == x.id) { m.ergebnis = Some((1, x.tage.len() as u8)); m.text = t("ui.tour.vorbei").into(); }
        let Some(d) = def(&x.id) else { return };
        self.tour_reise(z(d, crate::id("reise")) as f32 / 2.0);
        let fin = x.ergebnisse.iter().rposition(|e| e.h == self.own || e.a == self.own).map(|k| &x.ergebnisse[k]);
        let sieg = match x.format() {
            "liga" => x.tabelle()[0].0 == self.own,
            "ko" => x.ergebnisse.first().is_some_and(|e| e.sieger == self.own) && fin.is_some_and(|e| e.sieger == self.own),
            _ => false,
        };
        let n = name(&x.id);
        let kurz = |c: usize| self.world.clubs[c].name.clone();
        let mut zeilen: Vec<String> = x.ergebnisse.iter().map(|e| { let p = if e.hg == e.ag && x.format() == "ko" { crate::tf!("ui.tour.elfmeter", kurz(e.sieger)) } else { String::new() }; format!("{} – {} {}:{}{p}", kurz(e.h), kurz(e.a), e.hg, e.ag) }).collect(); // roh
        if x.format() == "liga" && x.teams.len() > 2 {
            zeilen.push(String::new());
            zeilen.extend(x.tabelle().iter().enumerate().map(|(p, r)| crate::tf!("ui.tour.tabellenzeile", p + 1, kurz(r.0), r.1, format!("{:+}", r.2))));
        }
        let (siege, spiele) = x.ergebnisse.iter().filter(|e| e.h == self.own || e.a == self.own).fold((0, 0), |s, e| (s.0 + (e.hg != e.ag && (e.hg > e.ag) == (e.h == self.own)) as u32, s.1 + 1));
        let titel = if sieg { crate::tf!("ui.tour.sieg_titel", n) } else { crate::tf!("ui.tour.ende_titel", n) };
        if sieg {
            if x.praemie > 0.0 { self.book(t("ui.vorb.antritt"), x.praemie); }
            self.klima(r(crate::id("sieg_fans")), r(crate::id("sieg_medien")), 0.0, &titel);
            self.event_summand_dazu(r(crate::id("sieg_teamgeist")));
            let eigen = self.club().name.clone();
            self.news_eigen(&crate::tf!("ui.tour.schlagzeile", eigen, n), &titel);
        }
        let netto = x.antritt - x.kosten + if sieg { x.praemie } else { 0.0 };
        let body = format!("{}\n\n{}", crate::tf!("ui.tour.ende_text", spiele, siege, money(netto)), zeilen.join("\n")); // roh
        self.msg(1, n, &titel, &body, Action::None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere(id: u32) -> Career {
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.id == id).unwrap();
        Career::new(w, own, "Test")
    }
    /// An invitation made by hand, so that the test doesn't hang on the yearly chance.
    fn einladen(c: &mut Career, id: &str) -> String {
        let d = def(id).unwrap();
        c.touren.clear();
        let tage = c.tour_tage(d).expect("a plan fits");
        let mut teams = vec![c.own];
        teams.extend(c.tour_gegner(d, "x"));
        assert_eq!(teams.len(), z(d, "teams") as usize, "{id}");
        c.touren.push(Tour { id: id.into(), season: c.world.season, verein: c.own, tage, teams, antritt: 4e6, praemie: 1e6, kosten: 1e6, ..Default::default() });
        format!("{id}:{}", c.world.season)
    }
    fn spielen(c: &mut Career, tore: Option<(u8, u8)>, simulieren: bool) {
        let ende = *c.touren[0].tage.last().unwrap();
        for d in c.touren[0].tage[0] - 1..=ende {
            c.world.day = d;
            if simulieren { for i in 0..c.termine.len() { if c.termine[i].art == 0 && c.termine[i].ergebnis.is_none() { c.termine[i].selbst = false; c.testspiel_als_spieltag(i); } } }
            if c.today_match().is_some() { let r = c.prepare_match(tore); c.apply_own_match(r); }
            c.vorbereitung_tag();
        }
    }
    #[test]
    fn jeder_verein_der_datei_ist_in_der_welt() {
        let w = crate::world::testwelt(7);
        for d in defs() {
            for p in ids(d) { assert!(w.clubs.iter().any(|c| c.id == p), "{}: {p}", d["id"]); }
            for l in laender(d, "fuer").into_iter().chain(laender(d, "laender")) { assert!(l == "VAE" || w.ligaregeln.land.iter().any(|x| x.name == l), "{}: {l}", d["id"]); }
            let k = d["id"].as_str().unwrap();
            for x in [format!("ui.tour.region.{k}"), format!("ui.tour.format.{}", d["format"].as_str().unwrap())] { assert_ne!(t(&x), x, "text"); }
        }
    }
    #[test]
    fn pflichtspiel_am_tourtag_geht_vor() {
        let mut c = karriere(127);
        let sub = einladen(&mut c, "icc");
        c.tour_antwort(&sub, "zusagen");
        // a competitive match set later on the second tour day (like a cup round drawn after the booking)
        let tag = c.touren[0].tage[1];
        let l = c.league();
        let own = c.own;
        let fi = c.world.leagues[l].fixtures.iter().position(|f| f.hg < 0 && (f.h == own || f.a == own)).unwrap();
        c.world.leagues[l].fixtures[fi].day = tag;
        c.world.day = c.touren[0].tage[0];
        let n = c.inbox.len();
        c.pflichtspiel_geht_vor();
        assert!(c.termine.iter().any(|x| x.art == 0 && x.tag == tag && !x.selbst), "the tour match is simulated");
        assert!(!c.world.cups.iter().filter(|x| x.kind == 6).flat_map(|x| x.fx.iter()).any(|x| x.f.day == tag), "no second own match that day");
        assert_eq!(c.inbox.len(), n + 1);
        spielen(&mut c, Some((1, 0)), false);
        assert_eq!(c.touren[0].stand, 3, "the tour still ends");
    }
    /// Discord 29.12.: an accepted friendly silently cancelled the US tour.
    #[test]
    fn testspiel_und_tour_nennen_den_konflikt() {
        let mut c = karriere(127);
        let sub = einladen(&mut c, "icc");
        let (tag, bis) = (c.touren[0].tage[1], *c.touren[0].tage.last().unwrap());
        let g = c.testspiel_gegner()[0];
        c.inbox.clear();
        for art in [format!("tour:{sub}"), format!("testanfrage:{g}:{tag}"), format!("testanfrage:{g}:{}", bis + 10)] { c.msg(1, "x", &art.clone(), "x", Action::Wahl { art, bezug: vec![], optionen: vec![] }); }
        let text = |c: &Career, art: &str| c.inbox.iter().find(|m| matches!(&m.action, Action::Wahl { art: a, .. } if a.starts_with(art))).unwrap().body.clone();
        c.tour_warnungen();
        c.tour_warnungen();
        // all three came today: one message, tour and friendly of the same days name each other
        let (gn, tn) = (c.world.clubs[g].name.clone(), name(&c.touren[0].id));
        let l = c.angebote(0);
        assert_eq!((c.briefe().count(), l.len()), (1, 3));
        assert!(l.iter().find(|a| a.club.is_none()).unwrap().konflikte.iter().any(|k| k.contains(&gn)) && l.iter().any(|a| a.club.is_some() && a.konflikte.iter().any(|k| k.contains(tn))));
        let warnung = c.tour_warnung(&c.touren[0]);
        assert_eq!(text(&c, &format!("testanfrage:{g}:{tag}")).matches(&warnung).count(), 1, "the request warns once");
        assert_eq!(text(&c, &format!("testanfrage:{g}:{}", bis + 10)), "x", "a day far away doesn't");
        assert_eq!(text(&c, "tour:"), "x", "nothing in the way yet");
        // accepted: the invitation names match and day at once, the answer too, the friendly stays
        c.testanfrage_antwort(&format!("{g}:{tag}"), "zusagen");
        let (n, am) = (c.world.clubs[g].name.clone(), crate::date::long(c.world.season, tag));
        assert!(text(&c, "tour:").contains(&crate::tf!("ui.tour.im_weg", n, am)));
        let a = c.tour_antwort(&sub, "zusagen");
        assert!(a.contains(&n) && a.contains(&am), "{a}");
        assert_eq!((c.touren[0].stand, c.termine.len()), (4, 1));
        assert!(!text(&c, &format!("testanfrage:{g}:{tag}")).contains(&warnung), "the invitation is gone, so is the warning");
    }
    #[test]
    fn icc_als_spieltage_mit_tabelle_geld_und_reise() {
        let mut c = karriere(127);
        let sub = einladen(&mut c, "icc");
        let (k0, v0) = (c.club().balance, c.mensch.vorstand);
        c.tour_antwort(&sub, "zusagen");
        assert!(c.mensch.vorstand >= v0 && c.termine.iter().filter(|x| x.art == 0).count() == 3 && c.termine.iter().any(|x| x.art == 3));
        assert!(!c.tag_frei(c.touren[0].tage[0] + 1, 1), "the days between are taken");
        c.world.day = c.touren[0].tage[0];
        assert!(c.comp_name(c.today_match().unwrap()).contains("International Champions Cup"));
        let f0: f32 = c.squad().iter().map(|&p| c.world.players[p].fit).sum();
        let tab: Vec<i32> = c.world.table(c.league()).iter().map(|r| r.pts).collect();
        spielen(&mut c, Some((3, 0)), false);
        assert_eq!((c.touren[0].stand, c.touren[0].ergebnisse.len()), (3, 6));
        assert_eq!(c.touren[0].tabelle()[0], (c.own, 9, c.touren[0].tabelle()[0].2, c.touren[0].tabelle()[0].3));
        assert!((c.club().balance - k0 - 4e6).abs() < 1.0, "fee − costs + prize: {}", c.club().balance - k0);
        assert!(c.squad().iter().map(|&p| c.world.players[p].fit).sum::<f32>() < f0);
        assert_eq!(tab, c.world.table(c.league()).iter().map(|r| r.pts).collect::<Vec<_>>());
    }
    #[test]
    fn ko_turnier_gespielt_und_simuliert() {
        for (tore, sim) in [(Some((0, 0)), false), (Some((2, 0)), false), (Some((0, 2)), false), (None, true)] {
            let mut c = karriere(127);
            let sub = einladen(&mut c, "audi_cup");
            c.tour_antwort(&sub, "zusagen");
            spielen(&mut c, tore, sim);
            let x = &c.touren[0];
            assert_eq!((x.stand, x.ergebnisse.len()), (3, 4), "{tore:?}");
            let e = &x.ergebnisse;
            let finale = e[0].sieger == c.own;
            assert_eq!(e[2].a, if finale { e[1].sieger } else if e[1].sieger == e[1].h { e[1].a } else { e[1].h });
        }
    }
    /// Discord 18.12.: a shoot-out played in FL27 (no extra time, so sections 7/8) is no match goal, it decides the tie.
    #[test]
    fn elfmeterschiessen_aus_fl27_zaehlt_nicht_als_tore() {
        use crate::fl27::{Spieler, Stand, GOAL};
        let mut c = karriere(127);
        let sub = einladen(&mut c, "audi_cup");
        c.tour_antwort(&sub, "zusagen");
        c.world.day = c.touren[0].tage[0] - 1;
        c.vorbereitung_tag();
        c.world.day = c.touren[0].tage[0];
        let (h, a) = c.match_clubs().unwrap();
        let (ph, pa) = (c.world.clubs[h].squad[9], c.world.clubs[a].squad[9]);
        let id = |p: usize| c.world.players[p].id;
        let tore_vor = c.world.players[ph].goals;
        // 1:1 after 90 minutes, then 4:3 in the shoot-out
        let mut gh = [0u32; 9]; gh[2] = 1; gh[7] = 4;
        let mut ga = [0u32; 9]; ga[4] = 1; ga[7] = 3;
        let st = Stand { s: [vec![Spieler { platz: 9, pid: id(ph), w: vec![(GOAL, gh)] }], vec![Spieler { platz: 9, pid: id(pa), w: vec![(GOAL, ga)] }]] };
        let d = crate::fl27::doc(&st, "t".into(), c.world.clubs[h].id, c.world.clubs[a].id, &Default::default(), None);
        assert_eq!((d.hg, d.ag), (5, 4), "the reader alone counts the shoot-out");
        assert!(!c.fl27_ko_offen(c.today_match(), &d), "the shoot-out decides, no question");
        c.apply_fl27(&d, None).unwrap();
        let r = c.last_result.clone().unwrap();
        assert_eq!((r.hg, r.ag, r.pens, r.et), (1, 1, Some((4, 3)), false));
        assert_eq!(r.events.iter().filter(|e| e.kind == 0).count(), 2);
        assert_eq!(c.world.players[ph].goals, tore_vor, "a friendly adds no season goals");
        c.vorbereitung_tag();
        let e = &c.touren[0].ergebnisse[0];
        assert_eq!((e.hg, e.ag, e.sieger), (1, 1, h));
    }
    #[test]
    fn einladungen_absage_abschalten_saisonwechsel() {
        // big club on 1 July: invited for August, the new fixtures are there
        let mut c = karriere(127);
        c.world.day = r("sommer_tag") as u32;
        let mut n = 0;
        for s in 0..8 { c.world.season = s; c.tour_einladungen("sommer"); n += c.touren.iter().filter(|x| x.season == s).count(); }
        assert!((4..=16).contains(&n), "{n} invitations in 8 summers");
        assert!(c.inbox.iter().any(|m| m.action_art() == Some("tour")));
        let mut c = karriere(127);
        c.touren.push(Tour { id: "icc".into(), season: c.world.season, verein: c.own, stand: 1, tage: vec![35, 38, 41], teams: { let mut v = vec![c.own]; v.extend(c.tour_gegner(def("icc").unwrap(), "x")); v }, ..Default::default() });
        c.touren_saison();
        assert_eq!((c.touren[0].stand, c.termine.iter().filter(|x| x.art == 0).count()), (2, 3));
        // declining a big one annoys the board
        let sub = { let mut c2 = karriere(127); let s = einladen(&mut c2, "icc"); let v = c2.mensch.vorstand; c2.tour_antwort(&s, "absagen"); assert!(c2.mensch.vorstand < v || 4e6 < 3e6 * c2.skala()); s };
        assert!(c.tour_antwort(&sub, "zusagen") == t("ui.vorb.unbekannt"), "not twice");
        // small club: only small tournaments; switched off: none
        let mut k = karriere(396);
        k.aus.push("touren".into());
        for d in [32, r("winter_tag") as u32, r("sommer_tag") as u32] { k.world.day = d; k.touren_tag(); }
        assert!(k.touren.is_empty());
        for id in ["icc", "usa", "asien"] { assert!(!k.tour_passt(def(id).unwrap()), "{id}"); }
        // Kai 27.12.: invited, a club of the lower leagues read 0 for the fee and the journey
        k.aus.clear();
        k.wi.massstab = 0.05;
        for p in k.squad() { k.world.players[p].ovr = 45.0; k.world.players[p].value = 10_000.0; }
        assert_eq!(k.prestige(), 0.0);
        k.world.day = r("sommer_tag") as u32;
        for s in 0..8 { k.world.season = s; k.tour_einladungen("sommer"); }
        assert!(!k.touren.is_empty());
        for x in &k.touren { assert!(x.antritt > x.kosten && x.kosten >= 100.0 && (x.praemie > 0.0) == (z(def(&x.id).unwrap(), "praemie") > 0.0), "{}: {} {} {}", x.id, x.antritt, x.kosten, x.praemie); }
        assert!(k.tour_passt(def("nordsee").unwrap()));
    }
}
