//! Ehrungen übers Jahr (Punkt 6): port of pesm/fl/sim/ehrungen.py in a lean form. Team and player of the week (own
//! league, balanced by position, at most three per club; own players +1.5 morale, „Dauergast“ at 3, 5, 8, 12 picks),
//! player and coach of the month, season awards (player, top scorer, young player, fair play, coach) and the Ballon d'Or.
//! Numbers from the original's config/ehrungen.json, texts from its config/texte/ehrungen.json (both copied unchanged;
//! texts as keys in ui.de.json and ui.en.json).
use crate::game::*;
use crate::mensch::zufall;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

fn datei(name: &str) -> &'static Value {
    static K: OnceLock<Value> = OnceLock::new();
    static T: OnceLock<Value> = OnceLock::new();
    let lesen = |rel: &str| crate::inhalt::lesen(&crate::inhalt::ordner().join(rel)).unwrap_or(Value::Null);
    if name == "konfig" { K.get_or_init(|| lesen("pesm/fl/sim/config/ehrungen.json")) } else { T.get_or_init(|| lesen("pesm/fl/sim/config/texte/ehrungen.json")) }
}
fn k(pfad: &str) -> &'static Value { pfad.split('.').fold(datei(crate::id("konfig")), |v, p| &v[p]) }
fn kf(pfad: &str) -> f32 { k(pfad).as_f64().unwrap_or(0.0) as f32 }
/// The estimated grade by overall, the club's points per game and goals per game (ligapreise.toml [schaetznote]).
fn schaetznote(ovr: f32, ppg: f32, tore: f32) -> f32 {
    let g = |k: &str| crate::regeln::f("ligapreise", &format!("schaetznote.{k}"));
    g(crate::id("grund")) + (ovr - 72.0) * g("je_ovr") + (ppg - 1.4) * g("je_punkt") + tore * g("je_tor")
}
/// A player's season for the awards: (games, goals, grade). Real figures where his league is played in detail; else
/// (Fabian 24.11.: the awards are worldwide) estimated like the statistics do for such leagues: games and goals from his
/// role and strength, the grade from his strength, his club's points per game and a fixed personal spread.
pub fn award_zahlen(w: &crate::world::World, p: usize, ppg: &[f32]) -> Option<(u16, u16, f32)> {
    let pl = &w.players[p];
    if pl.team < 0 { return None; }
    let l = w.clubs[pl.team as usize].league;
    // his league is played in detail (or he has none): the real figures
    if l >= w.leagues.len() || pl.in_liga(l).rn > 0 { return (pl.rn > 0).then(|| (pl.apps, pl.goals, pl.avg_rating())); }
    // else the league part estimated, the real cup and European games added
    let s = crate::statistik::hochrechnen(w, p);
    let la = crate::statistik::get(&s, crate::statistik::SPIELE) as u16;
    let apps = la + pl.apps;
    if apps == 0 { return None; }
    let streu = crate::mensch::zufall(&["award_note", &pl.id.to_string(), &w.season.to_string()]) - 0.5;
    let lt = crate::statistik::get(&s, crate::statistik::TORE) as f32 / la.max(1) as f32;
    let ln = (schaetznote(pl.ovr, ppg.get(pl.team as usize).copied().unwrap_or(1.4), lt) + streu * 0.4).clamp(5.5, 8.5);
    let note = (ln * la as f32 + pl.rsum) / (la as f32 + pl.rn as f32).max(1.0);
    Some((apps, crate::statistik::get(&s, crate::statistik::TORE) as u16 + pl.goals, note))
}
/// The gala's categories, in the order they are shown.
pub const KATEGORIEN: [&str; 4] = ["ballon", "kopa", "yashin", "mueller"]; // roh
/// The gala's day of the season (late October, like the real Ballon d'Or).
fn kf_gala() -> u32 { crate::regeln::f("pokalnamen", "gala_tag") as u32 } // roh
/// A sentence from the original's parts (texts in ui.de.json / ui.en.json as ehrung.teile.<key>.<part>.<variant>):
/// one variant of each part by seed, joined, placeholders filled.
fn teile(key: &str, samen: &str, var: &[(&str, String)]) -> String {
    let mut s: Vec<&str> = vec![];
    for i in 0.. {
        let l: Vec<&str> = (0..).map(|j| crate::inhalt::t(&format!("ehrung.teile.{key}.{i}.{j}"))).take_while(|x| !x.is_empty()).collect();
        if l.is_empty() { break; }
        let j = (zufall(&[crate::id("ehrung"), key, samen, &i.to_string()]) * l.len() as f32) as usize % l.len();
        s.push(l[j]);
    }
    fuellen(&s.join(" "), var)
}
fn fuellen(s: &str, var: &[(&str, String)]) -> String { var.iter().fold(s.to_string(), |a, (k, v)| a.replace(&format!("{{{k}}}"), v)) }
fn titel(key: &str, var: &[(&str, String)]) -> String { fuellen(crate::inhalt::t(&format!("ehrung.t.{key}")), var) }

/// One award: season, kind (week, month, season, ballon …), the player (id) or the club, the text.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Ehrung { pub season: u32, pub art: String, pub pid: Option<u32>, pub club: Option<usize>, pub titel: String }

impl Career {
    fn ehrung(&mut self, art: &str, pid: Option<usize>, club: Option<usize>, titel_: String, grund: String, moral: f32) {
        let season = self.world.season;
        self.ehrungen.push(Ehrung { season, art: art.to_string(), pid: pid.map(|p| self.world.players[p].id), club, titel: titel_.clone() });
        let eigen = pid.map_or(false, |p| self.world.players[p].team == self.own as i32) || club == Some(self.own);
        if eigen {
            if let Some(p) = pid { if moral > 0.0 { self.moral_wirkung(p, moral, 0, &titel_); } }
            self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), &titel_, &grund, Action::None);
            // the winner as a picture card with his average grade
            if let Some(p) = pid { let pl = &self.world.players[p]; let n = if pl.rn > 0 { pl.rsum / pl.rn as f32 } else { 0.0 }; self.meldung_karte(crate::pages::Art::Meilenstein, crate::id("ehrung"), vec![(p, n)]); }
        } else { self.news(&titel_, &grund); }
    }
    /// Monday: team and player of the week from the grades of the own league's matches of the last seven days.
    pub fn ehrungen_woche(&mut self) {
        if crate::date::weekday(self.world.day) != 1 { return; }
        let l = self.league();
        let noten = std::mem::take(&mut self.world.noten_woche);
        // best grade per player in the own league
        let mut beste: Vec<(usize, f32, u8)> = vec![];
        for (p, r, g) in noten {
            let t = self.world.players[p].team;
            if t < 0 || self.world.clubs[t as usize].league != l { continue; }
            match beste.iter_mut().find(|x| x.0 == p) { Some(x) => if r > x.1 { x.1 = r; x.2 = g; }, None => beste.push((p, r, g)) }
        }
        if beste.len() < 11 { return; }
        beste.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        // 4-3-3 balanced by position, at most club_cap per club
        let cap = kf("week.club_cap") as usize;
        // the best grade picks first, whatever his line: going line by line, three team-mates further back used up the cap and
        // an 8.5 striker stayed out for a 6.4 (Kai 27.12.)
        let mut frei = [1usize, 4, 3, 3];
        let mut elf: Vec<usize> = vec![];
        for x in &beste {
            let pl = &self.world.players[x.0];
            let teil = crate::world::part_of(&pl.pos);
            if frei[teil] == 0 || elf.iter().filter(|&&q| self.world.players[q].team == pl.team).count() >= cap { continue; }
            frei[teil] -= 1;
            elf.push(x.0);
        }
        elf.sort_by_key(|&p| crate::world::part_of(&self.world.players[p].pos)); // the card shows them from the keeper up
        let meine: Vec<String> = elf.iter().filter(|&&p| self.world.players[p].team == self.own as i32).map(|&p| self.world.players[p].name.clone()).collect();
        for &p in &elf {
            let id = self.world.players[p].id;
            let n = { let e = self.elf_der_woche.iter_mut().find(|x| x.0 == id); match e { Some(x) => { x.1 += 1; x.1 } None => { self.elf_der_woche.push((id, 1)); 1 } } };
            if self.world.players[p].team == self.own as i32 {
                self.moral_wirkung(p, kf("week.morale"), 0, crate::inhalt::t("ui.ehrung.elf_der_woche"));
                if k("week.dg_steps").as_array().map_or(false, |a| a.iter().any(|x| x.as_u64() == Some(n as u64))) {
                    let name = self.world.players[p].name.clone();
                    self.news_eigen(&titel("dg_news", &[(crate::id("name"), name.clone())]), &crate::tf!("ui.ehrung.dauergast", name, n));
                }
            }
        }
        let lg = self.world.leagues[l].anzeige();
        let wer = beste[0].0;
        let (wn, wc) = (self.world.players[wer].name.clone(), self.world.players[wer].team.max(0) as usize);
        let cn = self.world.clubs[wc].name.clone();
        self.letzte_elf = elf.iter().map(|&p| self.world.players[p].id).collect();
        let noten: Vec<f32> = elf.iter().map(|&p| beste.iter().find(|x| x.0 == p).map_or(0.0, |x| x.1)).collect();
        // every week as a real eleven on a pitch (Fabian 23.11.): photos, grades, clubs; own players named in the text
        let wk = self.vkey("ehrung.t.week_reason", "");
        let text = if meine.is_empty() { fuellen(crate::inhalt::t(&wk), &[(crate::id("f"), "4-3-3".into())]) } else { format!("{} {}", titel("week_news", &[(crate::id("lg"), lg.clone()), (crate::id("n"), meine.len().to_string()), (crate::id("names"), meine.join(", "))]), titel("week_reason", &[(crate::id("f"), "4-3-3".into())])) };
        self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), &crate::tf!("ui.ehrung.elf_titel", lg), &text, Action::None);
        if let Some(m) = self.inbox.first_mut() { m.karte = crate::id("elf").into(); m.spieler = elf.clone(); m.werte = noten; }
        self.ehrungen.push(Ehrung { season: self.world.season, art: "woche".into(), pid: Some(self.world.players[wer].id), club: Some(wc), titel: crate::tf!("ui.ehrung.spieler_der_woche", wn, cn) });
    }
    /// First day of a month: player and coach of the month in the own league (from the month's grades and table).
    pub fn ehrungen_monat(&mut self) {
        let (_, m, d) = crate::date::ymd(self.world.season, self.world.day);
        if d != 1 { return; }
        let l = self.league();
        let noten = std::mem::take(&mut self.world.noten_monat);
        let vormonat = crate::date::month_name(if m == 1 { 12 } else { m - 1 }).to_string();
        let lg = self.world.leagues[l].anzeige();
        let mut je: Vec<(usize, f32, u16, u16)> = vec![];
        for (p, r, g) in noten {
            let t = self.world.players[p].team;
            if t < 0 || self.world.clubs[t as usize].league != l { continue; }
            match je.iter_mut().find(|x| x.0 == p) { Some(x) => { x.1 += r; x.2 += 1; x.3 += g as u16; } None => je.push((p, r, 1, g as u16)) }
        }
        let gw = kf("goal_weight");
        let best = je.iter().filter(|x| x.2 as f32 >= kf("min_apps_month")).max_by(|a, b| (a.1 / a.2 as f32 + gw * a.3 as f32).partial_cmp(&(b.1 / b.2 as f32 + gw * b.3 as f32)).unwrap()).copied();
        if let Some((p, _, _, g)) = best {
            let (n, c) = (self.world.players[p].name.clone(), self.world.players[p].team.max(0) as usize);
            let cn = self.world.clubs[c].name.clone();
            let tt = titel("player_month", &[(crate::id("lg"), lg.clone()), (crate::id("m"), vormonat.clone()), (crate::id("name"), n), (crate::id("club"), cn)]);
            let grund = teile("m_spieler", &format!("{}|{m}", self.world.season), &[(crate::id("m"), vormonat.clone()), (crate::id("g"), if g > 0 { crate::tf!("ui.ehrung.dazu_treffer", g) } else { String::new() })]);
            self.ehrung(crate::id("monat"), Some(p), Some(c), tt, grund, kf("effects.morale_award"));
        }
        // coach of the month: most points per match over the month (at least two matches)
        let (von, bis) = (self.world.day.saturating_sub(31), self.world.day);
        let mut pkt: Vec<(usize, u32, u32)> = vec![];
        for f in self.world.leagues[l].fixtures.iter().filter(|f| f.hg >= 0 && f.day >= von && f.day < bis) {
            for (c, a, b) in [(f.h, f.hg, f.ag), (f.a, f.ag, f.hg)] {
                let p = if a > b { 3 } else if a == b { 1 } else { 0 };
                match pkt.iter_mut().find(|x| x.0 == c) { Some(x) => { x.1 += p; x.2 += 1; } None => pkt.push((c, p, 1)) }
            }
        }
        if let Some(&(c, p, n)) = pkt.iter().filter(|x| x.2 >= 2).max_by(|a, b| (a.1 as f32 / a.2 as f32).partial_cmp(&(b.1 as f32 / b.2 as f32)).unwrap()) {
            let mg = crate::preise::trainer_name(self, c);
            let cn = self.world.clubs[c].name.clone();
            let tt = titel("coach_month", &[(crate::id("lg"), lg), (crate::id("m"), vormonat.clone()), (crate::id("name"), mg), (crate::id("club"), cn.clone())]);
            let grund = teile("m_trainer", &format!("{}|{m}|t", self.world.season), &[(crate::id("m"), vormonat), (crate::id("club"), cn), (crate::id("pts"), p.to_string()), (crate::id("n"), n.to_string())]);
            self.ehrung("trainer_monat", None, Some(c), tt, grund, 0.0);
        }
    }
    /// End of a season, besides the player of the season and the top scorer (ki.rs ehrungen_saison): young player and
    /// fair play of the own league, and the Ballon d'Or.
    pub fn ehrungen_saisonende(&mut self) {
        let l = self.league();
        let lg = self.world.leagues[l].anzeige();
        let spieler: Vec<usize> = self.world.leagues[l].teams.iter().flat_map(|&t| self.world.clubs[t].squad.clone()).collect();
        let min = kf("min_apps_season") as u16;
        let s = self.world.season.to_string();
        let wertung = |c: &Career, p: usize| { let pl = &c.world.players[p]; pl.avg_rating() + kf("goal_weight") * pl.goals as f32 / pl.apps.max(1) as f32 };
        if let Some(p) = spieler.iter().copied().filter(|&p| self.world.players[p].age <= 21 && self.world.players[p].rn >= min).max_by(|a, b| wertung(self, *a).partial_cmp(&wertung(self, *b)).unwrap()) {
            let pl = self.world.players[p].clone();
            let cn = self.world.clubs[pl.team.max(0) as usize].name.clone();
            let tt = titel("young_season", &[(crate::id("lg"), lg.clone()), (crate::id("name"), pl.name.clone()), (crate::id("club"), cn)]);
            let grund = teile("s_jug", &s, &[(crate::id("age"), pl.age.to_string()), (crate::id("n"), pl.apps.to_string())]);
            self.ehrung(crate::id("talent"), Some(p), Some(pl.team.max(0) as usize), tt, grund, kf("effects.morale_award"));
        }
        if let Some(&c) = self.world.leagues[l].teams.iter().min_by_key(|&&t| self.world.clubs[t].squad.iter().map(|&p| self.world.players[p].yellow as u32).sum::<u32>()) {
            let cn = self.world.clubs[c].name.clone();
            self.ehrung(crate::id("fair"), None, Some(c), titel("fair_club", &[(crate::id("club"), cn)]), titel("fair_club_why", &[]), 0.0);
        }
        // Ballon d'Or and the gala (Fabian 23.11.: several categories on a real date): chosen now, shown on its day
        let ballon = self.award_rennen(crate::id("ballon"), 1.0);
        if let Some(&(p, _)) = ballon.first() {
            let pl = self.world.players[p].clone();
            let cn = self.world.clubs[pl.team as usize].name.clone();
            let drei: Vec<String> = ballon.iter().take(3).map(|x| self.world.players[x.0].name.clone()).collect();
            self.ehrung(crate::id("ballon"), Some(p), Some(pl.team as usize), crate::tf!("ui.ehrung.ballon_titel", pl.name, cn), crate::tf!("ui.ehrung.ballon_text", drei.join(", ")), kf("effects.morale_award"));
        }
        // the nominees of the Ballon d'Or night and The Best, and the league awards (preise.rs)
        self.gala.clear();
        self.preise_saisonende();
        self.elf_der_woche.clear();
    }
    /// The race for an award (Ballon d'Or, Kopa, Yashin, Müller), best first: the same numbers the gala uses at the
    /// season's end. `anteil` scales the minimum games (the preview mid-season asks for its share of them).
    pub fn award_rennen(&self, kat: &str, anteil: f32) -> Vec<(usize, f32)> {
        let min = (kf("ballon.min_apps") * anteil).round() as u16;
        let mut titel_pkt = vec![0.0f32; self.world.clubs.len()];
        for (club, art, teil) in self.world.saison_titel() { titel_pkt[club] += teil * if art == 0 { kf("ballon.title.league") } else { kf("ballon.title.cup") }; }
        let ppg = self.punkte_je_spiel();
        // the jury looks at the level he shines at (Kuka205 22.12.: a League Two striker was in the race)
        let staerke: Vec<f32> = (0..self.world.leagues.len()).map(|l| crate::statistik::liga_staerke(&self.world, l)).collect();
        let beste = staerke.iter().copied().fold(0.0, f32::max);
        let (abzug, je_ovr) = (crate::regeln::f("ligapreise", "liga_abzug"), crate::regeln::f("ligapreise", "ovr_gewicht"));
        let mut v: Vec<(usize, f32)> = (0..self.world.players.len()).filter_map(|p| {
            let pl = &self.world.players[p];
            if pl.team < 0 || pl.youth != 0 { return None; }
            // cheap filters first: the estimate for leagues without single figures costs more
            let passt = match kat { "ballon" => pl.ovr >= 78.0, "kopa" => pl.age <= 21 && pl.ovr >= 65.0, "yashin" => pl.pos == "GK" && pl.ovr >= 72.0, "mueller" => !matches!(pl.pos.as_str(), "GK" | "CB"), "best_alle" => pl.ovr >= 74.0, _ => false }; // roh
            if !passt { return None; }
            let (apps, goals, note) = award_zahlen(&self.world, p, &ppg)?;
            if apps < min.max(1) { return None; }
            let tore = kf("goal_weight") * goals as f32 / apps.max(1) as f32;
            let note = note - staerke.get(self.world.clubs[pl.team as usize].league).map_or(0.0, |s| ((beste - s) / 10.0).powi(2) * abzug);
            Some((p, match kat {
                "ballon" | "best_alle" => note + tore + 0.1 * titel_pkt[pl.team as usize] + 0.8 + (pl.ovr - 80.0) * je_ovr, // roh; around 80 as before, so it stays comparable with preise.rs start_rennen
                "kopa" => note + tore + pl.ovr / 100.0, // roh
                "yashin" => note + pl.ovr / 100.0, // roh
                _ => goals as f32 + note / 100.0, // Müller: goals only, as on the page
            }))
        }).collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        v
    }
    /// Points per game of every club in its league (for the estimate of players without single figures).
    pub fn punkte_je_spiel(&self) -> Vec<f32> {
        let mut v = vec![1.4f32; self.world.clubs.len()];
        for l in 0..self.world.leagues.len() { for r in self.world.table(l) { if r.p > 0 { v[r.club] = r.pts as f32 / r.p as f32; } } }
        v
    }
    /// The gala's day (late October): every category as a celebration card and in the papers.
    pub fn gala_tag(&mut self) {
        if self.gala.is_empty() || self.world.day != kf_gala() { return; }
        for (kat, p, club) in std::mem::take(&mut self.gala) {
            if p >= self.world.players.len() { continue; }
            let n = self.world.players[p].name.clone();
            let cn = self.world.clubs[club.min(self.world.clubs.len() - 1)].name.clone();
            let titel = crate::inhalt::t(&format!("ui.gala.{kat}")).to_string();
            let text = crate::tf!("ui.gala.text", n.clone(), cn.clone(), titel.clone());
            self.news_verein(club, &crate::tf!("ui.gala.news", titel.clone(), n), &text);
            // a card for everyone, a bigger moment when it is one of ours
            if club == self.own || kat == "ballon" { self.feiern.push(crate::meilensteine::Feier { art: "gala".into(), titel, text, spieler: Some(p), club: Some(club), stimmen: vec![], ..Default::default() }); } // roh
        }
    }
    /// The honours of a player (for the profile): count per kind, newest first.
    pub fn ehrungen_von(&self, p: usize) -> Vec<&Ehrung> {
        let id = self.world.players[p].id;
        self.ehrungen.iter().rev().filter(|e| e.pid == Some(id) && e.art != "woche").collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Fabian 24.11.: the awards preview ranks the same way the gala picks; mid-season fewer games are enough.
    #[test]
    fn award_rennen_wie_gala() {
        let mut c = Career::new(crate::world::testwelt(6), 2, "Test");
        let p = c.squad().into_iter().find(|&q| !matches!(c.world.players[q].pos.as_str(), "GK" | "CB")).unwrap(); // roh
        let pl = &mut c.world.players[p];
        pl.rn = 10; pl.rsum = 75.0; pl.apps = 10; pl.goals = 30;
        let m = c.award_rennen("mueller", 0.5); // roh
        assert_eq!(m.first().map(|x| x.0), Some(p), "the top scorer leads the Müller race");
        assert!(c.award_rennen("mueller", 1.0).iter().all(|x| c.world.players[x.0].rn >= 10), "the full season asks for all games"); // roh
        assert!(c.award_rennen("yashin", 0.5).iter().all(|x| c.world.players[x.0].pos == "GK")); // roh
        assert!(c.award_rennen("kopa", 0.5).iter().all(|x| c.world.players[x.0].age <= 21)); // roh
    }
    /// Measures [schaetznote]: a season of the own league with real grades, fitted by least squares on overall, points per
    /// game and goals per game of everyone with 15 games. Per seed: the four values, the spread left, today's mean error.
    #[test]
    #[ignore]
    fn schaetznote_messen() {
        for samen in [5, 6, 7] {
            let mut c = Career::new(crate::world::testwelt(samen), 2, "Test");
            while c.world.season == 0 && c.world.day < crate::world::LEAGUE_END {
                if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
                c.ultimatum = None;
                c.end_day().unwrap();
            }
            let (l, ppg) = (c.league(), c.punkte_je_spiel());
            let werte: Vec<([f64; 4], f64)> = c.world.leagues[l].teams.iter().flat_map(|&t| c.world.clubs[t].squad.iter().map(move |&p| (t, p))).filter_map(|(t, p)| {
                let pl = &c.world.players[p];
                let s = pl.in_liga(l);
                (s.rn >= 15).then(|| ([1.0, pl.ovr as f64 - 72.0, ppg[t] as f64 - 1.4, s.goals as f64 / s.apps.max(1) as f64], s.note() as f64))
            }).collect();
            // the normal equations, solved by elimination
            let mut a = [[0.0f64; 5]; 4];
            for (x, y) in &werte { for i in 0..4 { for j in 0..4 { a[i][j] += x[i] * x[j]; } a[i][4] += x[i] * y; } }
            for i in 0..4 { let d = a[i][i]; for j in 0..5 { a[i][j] /= d; } for k in 0..4 { if k != i { let q = a[k][i]; for j in 0..5 { a[k][j] -= q * a[i][j]; } } } }
            let b = [a[0][4], a[1][4], a[2][4], a[3][4]];
            let n = werte.len() as f64;
            let rest = (werte.iter().map(|(x, y)| (y - (0..4).map(|i| b[i] * x[i]).sum::<f64>()).powi(2)).sum::<f64>() / n).sqrt();
            let heute = werte.iter().map(|(x, y)| y - schaetznote(x[1] as f32 + 72.0, x[2] as f32 + 1.4, x[3] as f32) as f64).sum::<f64>() / n;
            eprintln!("{samen}: n {n} grund {:.3} je_ovr {:.4} je_punkt {:.3} je_tor {:.3} | spread {rest:.3} | real minus estimate today {heute:.3}", b[0], b[1], b[2], b[3]);
        }
    }
    /// Kuka205 22.12.: the same season counts less in a weaker league.
    #[test]
    fn schwache_liga_zaehlt_weniger() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let l = c.league();
        let m = (0..c.world.leagues.len()).find(|&x| x != l && !c.world.leagues[x].teams.is_empty()).unwrap();
        for (liga, level) in [(l, 85.0), (m, 65.0)] { for t in c.world.leagues[liga].teams.clone() { c.world.clubs[t].level = level; } }
        let mut wer = vec![];
        for liga in [l, m] {
            let t = c.world.leagues[liga].teams[0];
            let p = c.world.clubs[t].squad.iter().copied().find(|&q| c.world.players[q].youth == 0 && c.world.players[q].pos != "GK").unwrap(); // roh
            let pl = &mut c.world.players[p];
            pl.ovr = 85.0; pl.rn = 30; pl.rsum = 225.0; pl.apps = 30; pl.goals = 18;
            pl.profil.ligen.clear();
            wer.push(p);
        }
        let r = c.award_rennen("ballon", 1.0); // roh
        let punkte = |p: usize| r.iter().find(|x| x.0 == p).map(|x| x.1);
        let (stark, schwach) = (punkte(wer[0]).unwrap(), punkte(wer[1]).unwrap());
        assert!(stark - schwach > 0.5, "{stark} {schwach}");
        // the best players are honoured: ten points of overall outweigh a slightly better grade (Fabian 22.12.)
        c.world.players[wer[0]].ovr = 95.0;
        c.world.players[wer[0]].rsum = 219.0;
        let r = c.award_rennen("ballon", 1.0); // roh
        assert!(r.iter().find(|x| x.0 == wer[0]).unwrap().1 > stark + 0.2);
    }
    /// Kai 27.12.: three team-mates further back must not cost the best striker of the round his place.
    #[test]
    fn elf_nimmt_die_besten_noten_zuerst() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        while crate::date::weekday(c.world.day) != 1 { c.world.day += 1; }
        let l = c.league();
        let von = |c: &Career, club: usize, teil: usize| -> Vec<usize> { c.world.clubs[club].squad.iter().copied().filter(|&p| crate::world::part_of(&c.world.players[p].pos) == teil).collect() };
        let teams = c.world.leagues[l].teams.clone();
        // everybody else gets a 6.5, three defenders of our club a 7.5 and its striker an 8.5
        c.world.noten_woche = teams.iter().flat_map(|&t| (0..4).flat_map(move |k| (0..4).map(move |i| (t, k, i)))).filter_map(|(t, k, i)| von(&c, t, k).get(i).map(|&p| (p, 6.5, 0))).collect();
        let (abwehr, sturm) = (von(&c, c.own, 1), von(&c, c.own, 3)[0]);
        for &p in &abwehr[..3] { c.world.noten_woche.push((p, 7.5, 0)); }
        c.world.noten_woche.push((sturm, 8.5, 2));
        c.ehrungen_woche();
        assert!(c.letzte_elf.contains(&c.world.players[sturm].id), "the best grade is in");
        let elf: Vec<usize> = c.letzte_elf.iter().map(|id| c.world.players.iter().position(|p| p.id == *id).unwrap()).collect();
        assert_eq!(elf.iter().map(|&p| crate::world::part_of(&c.world.players[p].pos)).collect::<Vec<_>>(), [0, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3]);
        assert_eq!(elf.iter().filter(|&&p| c.world.players[p].team == c.own as i32).count(), 3, "still at most three of a club");
    }
    #[test]
    fn woche_monat_saison() {
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.name.contains("Arsenal")).unwrap_or(0); // roh
        let mut c = Career::new(w, own, "Test"); // roh
        for _ in 0..70 {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.ultimatum = None;
            c.end_day().unwrap();
        }
        assert!(c.letzte_elf.len() == 11, "a team of the week: {:?}", c.letzte_elf.len());
        assert!(c.ehrungen.iter().any(|e| e.art == "woche"), "player of the week");
        assert!(c.ehrungen.iter().any(|e| e.art == "monat") && c.ehrungen.iter().any(|e| e.art == "trainer_monat"), "awards of the month");
        let t = c.ehrungen.iter().find(|e| e.art == "monat").unwrap();
        assert!(!t.titel.contains('{'), "{}", t.titel);
        // the Ballon d'Or needs 15 graded matches: play on to late in the season first
        for _ in 0..130 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.ultimatum = None; c.end_day().unwrap(); }
        c.ehrungen_saisonende();
        assert!(c.ehrungen.iter().any(|e| e.art == "ballon"), "Ballon d'Or");
        assert!(c.ehrungen.iter().any(|e| e.art == "fair"));
    }
}
