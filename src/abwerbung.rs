//! Amateur trainees have no contract (Kai 23.12.): after a time of patience a bigger club can ask for one of them. We match
//! it with a contract, take him into the first team or let him go; who was with us long enough brings a compensation.
//! Only the own club has single youngsters, so other clubs neither lose nor match any.
use crate::game::*;
use crate::inhalt::t;
use crate::jugend::{k, reihe};
use crate::mensch::zufall;
use crate::world::{money, round_money};

impl Career {
    /// A trainee without a contract: a youngster of a club without youth leagues, no wage agreed.
    pub fn ohne_vertrag(&self, p: usize) -> bool {
        let pl = &self.world.players[p];
        self.amateurjugend() && pl.team == self.own as i32 && pl.youth > 0 && pl.wage <= 0.0
    }
    /// From this day on others may ask for him: 3 to 6 months, longer for a loyal one. The time never starts before the club
    /// had trainees (`trainees_ab`), so nobody of an older save is asked for at once.
    pub fn geduld_bis(&self, p: usize) -> u32 {
        let pl = &self.world.players[p];
        let g = reihe("abwerbung.geduld");
        let treu = if crate::mensch::cw(pl, crate::mensch::LOYAL) >= k("abwerbung.treu_ab") { k("abwerbung.treu_plus") } else { 0.0 };
        pl.joined.max(self.trainees_ab) + (g[0] + (g[1] - g[0]) * zufall(&["geduld", &pl.id.to_string()]) + treu) as u32 // roh
    }
    /// The line below his name on the academy page.
    pub fn trainee_text(&self, p: usize) -> Option<String> {
        if !self.amateurjugend() || !self.feature("nachwuchs") { return None; } // roh
        if !self.ohne_vertrag(p) { return Some(crate::tf!("ui.jugend.abwerbung.mit_vertrag", crate::date::season_label(self.world.players[p].contract_end))); }
        let b = self.geduld_bis(p);
        Some(if b > self.abs() { crate::tf!("ui.jugend.abwerbung.ab", crate::date::short(b / crate::date::SEASON_DAYS, b % crate::date::SEASON_DAYS)) } else { t("ui.jugend.abwerbung.offen").to_string() })
    }
    /// What a club of this tier owes us for him: per year with us, from half a year on, at most what it has.
    fn entschaedigung(&self, p: usize, h: usize) -> f64 {
        let tage = self.abs().saturating_sub(self.world.players[p].joined);
        let st = self.world.stufe_von(self.world.clubs[h].league) as usize;
        let je_jahr = reihe("abwerbung.entschaedigung");
        if st == 0 || st > je_jahr.len() || tage < k("abwerbung.entschaedigung_ab_tage") as u32 { return 0.0; }
        round_money((je_jahr[st - 1] * tage as f32 / 365.0) as f64).min(self.world.clubs[h].balance.max(0.0))
    }
    /// Daily: now and then a bigger club of the country asks for a trainee it could use.
    pub fn abwerbung_tag(&mut self) {
        let abs = self.abs();
        if !self.amateurjugend() { self.trainees_ab = 0; return; }
        if self.trainees_ab == 0 { self.trainees_ab = abs.max(1); }
        let art = crate::id("abwerbung:");
        let zuletzt = self.inbox.iter().filter(|m| matches!(&m.action, Action::Wahl { art: a, .. } if a.starts_with(art))).map(|m| abs_day(m.season, m.day)).max();
        if !self.feature("nachwuchs") || zuletzt.is_some_and(|z| abs < z + k("abwerbung.ruhe_tage") as u32) { return; } // roh
        let (land, st, lv) = { let l = &self.world.leagues[self.league()]; (l.land.clone(), self.world.stufe_von(self.league()), self.club().level) };
        for p in self.world.clubs[self.own].squad.clone() {
            let (id, tag) = (self.world.players[p].id.to_string(), abs.to_string());
            if !self.ohne_vertrag(p) || abs < self.geduld_bis(p) || self.ist_unverkaeuflich(p) || zufall(&[crate::id("abwerbung"), &id, &tag]) >= k("abwerbung.je_tag") { continue; }
            let pl = &self.world.players[p];
            // bigger, in a higher league, and he could become one of its squad
            let zu: Vec<usize> = (0..self.world.clubs.len()).filter(|&h| {
                let (c, s) = (&self.world.clubs[h], self.world.stufe_von(self.world.clubs[h].league));
                h != self.own && s > 0 && s < st && self.world.leagues[c.league].land == land && self.world.erste_von(h).is_none() && self.world.profis(h) < k("absolventen.kader_hoechstens") as usize
                    && c.level >= lv + k("abwerbung.groesser_um") && pl.pot >= c.level - k("abwerbung.pot_abstand") && pl.ovr >= c.level - k("abwerbung.abstand")
            }).collect();
            if zu.is_empty() { continue; }
            let h = zu[(zufall(&["abwerbung_wer", &id, &tag]) * zu.len() as f32) as usize % zu.len()]; // roh
            let (n, hn, geld) = (pl.name.clone(), self.world.clubs[h].name.clone(), self.entschaedigung(p, h));
            let tage = k("abwerbung.frist_tage") as u32;
            let key = self.vkey("ui.jugend.abwerbung.text", &n);
            let body = format!("{}\n\n{}\n{}", crate::tf!(&key, n, hn, self.world.leagues[self.world.clubs[h].league].anzeige()),
                if geld > 0.0 { crate::tf!("ui.jugend.abwerbung.geld", hn, money(geld)) } else { t("ui.jugend.abwerbung.kein_geld").to_string() }, crate::tf!("ui.jugend.abwerbung.frist", tage));
            let opts = vec![(crate::id("mitziehen").to_string(), crate::tf!("ui.jugend.abwerbung.mitziehen", money(k("abwerbung.gehalt") as f64), k("jahrgang.jahre"))),
                (crate::id("profi").to_string(), t("ui.pages.zu_den_profis").to_string()), (crate::id("lassen").to_string(), t("ui.jugend.abwerbung.lassen").to_string())];
            self.msg(1, t("meldung.absender.jugendleiter"), &crate::tf!("ui.jugend.abwerbung.titel", hn, n), &body, Action::Wahl { art: format!("{art}{h}:{geld:.0}"), bezug: vec![p], optionen: opts });
            if let Some(m) = self.inbox.first_mut() { m.frist = abs + tage; }
            return;
        }
    }
    /// Our answer (`sub` = club:compensation as announced); none within the deadline means he goes (vorgang.rs picks "lassen").
    pub fn abwerbung_antwort(&mut self, sub: &str, p: usize, key: &str) -> String {
        let (h, zugesagt) = sub.split_once(':').unwrap_or((sub, "")); // without a sum: requests from before 2.2.1
        let h = h.parse().unwrap_or(usize::MAX);
        let n = self.world.players[p].name.clone();
        if !self.ohne_vertrag(p) || h >= self.world.clubs.len() { return crate::tf!("ui.jugend.abwerbung.erledigt", n); }
        let season = self.world.season;
        match key {
            "mitziehen" => {
                let lv = self.world.lohnniveau(self.own);
                let pl = &mut self.world.players[p];
                pl.wage = (k("abwerbung.gehalt") as f64).min(crate::world::fair_wage(pl, lv));
                pl.contract_end = season + k("jahrgang.jahre") as u32;
                self.moral_wirkung(p, 4.0, 0, t("ui.jugend.abwerbung.grund"));
                crate::tf!("ui.jugend.abwerbung.bleibt", n, crate::date::season_label(self.world.players[p].contract_end))
            }
            "profi" => { self.promote(p); t("ui.akademie.er_gehoert_jetzt_zum_profikader").into() }
            _ => {
                let geld = zugesagt.parse().unwrap_or_else(|_| self.entschaedigung(p, h));
                self.release(p);
                let (abs, lv) = (self.abs(), self.world.lohnniveau(h));
                let pl = &mut self.world.players[p];
                pl.team = h as i32; pl.joined = abs; pl.contract_end = season + 3; pl.ps.gast = false; pl.ps.mentor = None;
                pl.wage = crate::world::fair_wage(pl, lv);
                self.world.clubs[h].squad.push(p);
                let hn = self.world.clubs[h].name.clone();
                if geld <= 0.0 { return crate::tf!("ui.jugend.abwerbung.weg", n, hn); }
                self.world.clubs[h].balance -= geld;
                self.book(t("ui.rest3.abloesen_jugend"), geld);
                crate::tf!("ui.jugend.abwerbung.weg_geld", n, hn, money(geld))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A small club (level about 40, tier 6) below a few bigger ones of its country.
    fn klein() -> Career {
        let mut w = crate::world::testwelt(7);
        let l = w.clubs[0].league;
        let minus = w.clubs[0].level - 40.0;
        for (i, p) in w.players.iter_mut().enumerate() { let m = if p.team == 0 { minus } else { minus - 6.0 }; p.ovr = (p.ovr - m).max(25.0); p.pot = p.ovr + 5.0; p.nat = 1 + (i % 2) as u16; }
        for (i, x) in w.leagues.iter_mut().enumerate() { x.land = "Ungarn".into(); x.stufe = if i == l { 6 } else { 3 }; }
        w.refresh_levels();
        Career::new(w, 0, "Test")
    }
    fn jung(c: &Career) -> Vec<usize> { c.world.clubs[0].squad.iter().copied().filter(|&p| c.world.players[p].youth > 0).collect() }
    fn anfragen(c: &Career) -> Vec<(u32, String, usize)> { c.inbox.iter().filter_map(|m| match &m.action { Action::Wahl { art, bezug, .. } if art.starts_with("abwerbung:") => Some((abs_day(m.season, m.day), art.clone(), bezug[0])), _ => None }).collect() }
    #[test]
    fn geduld_anfrage_antworten() {
        let mut c = klein();
        assert!(c.amateurjugend());
        c.world.day = 231; // an older save: the time starts with the first day, not with the season
        c.abwerbung_tag();
        assert!(jung(&c).iter().all(|&p| c.ohne_vertrag(p) && c.geduld_bis(p) >= 321 && c.geduld_bis(p) <= 231 + 180 + 60));
        for d in 232..321 { c.world.day = d; c.abwerbung_tag(); }
        assert!(anfragen(&c).is_empty(), "patience");
        for p in jung(&c) { let pl = &mut c.world.players[p]; pl.ovr = 38.0; pl.pot = 60.0; }
        for h in 1..c.world.clubs.len() { c.world.clubs[h].balance = 1e6; while c.world.clubs[h].squad.len() > 24 { let p = c.world.clubs[h].squad.pop().unwrap(); c.world.players[p].team = -2; } }
        for d in 0..700 { c.world.season = 1 + d / crate::date::SEASON_DAYS; c.world.day = d % crate::date::SEASON_DAYS; c.abwerbung_tag(); }
        let mut a = anfragen(&c);
        a.sort();
        assert!(a.len() >= 3 && a.windows(2).all(|w| w[1].0 >= w[0].0 + 30), "now and then: {a:?}");
        let p = a[0].2;
        let h: usize = a[0].1["abwerbung:".len()..].split(':').next().unwrap().parse().unwrap();
        let zugesagt: f64 = a[0].1.rsplit(':').next().unwrap().parse().unwrap();
        assert!(c.world.stufe_von(c.world.clubs[h].league) < 6 && c.world.clubs[h].level > c.club().level);
        // a contract keeps him and ends the questions
        let mut d = c.clone();
        d.wahl(&a[0].1, &[p], "mitziehen");
        assert!(d.world.players[p].wage > 0.0 && !d.ohne_vertrag(p) && d.world.players[p].youth > 0);
        // let go: really there, once, and the money is ours
        let (kasse, dort) = (c.club().balance, c.world.clubs[h].balance);
        c.wahl(&a[0].1, &[p], "lassen");
        assert!(c.world.players[p].team == h as i32 && c.world.clubs[h].squad.contains(&p) && !c.world.clubs[0].squad.contains(&p) && c.world.players[p].youth == 0);
        let geld = c.club().balance - kasse;
        assert!(geld > 0.0 && (dort - c.world.clubs[h].balance - geld).abs() < 1.0, "{geld}");
        assert!((geld - zugesagt).abs() < 1.0, "the sum announced, however long he stayed since: {geld} / {zugesagt}");
        c.wahl(&a[0].1, &[p], "lassen");
        assert_eq!(c.world.clubs[h].squad.iter().filter(|&&x| x == p).count(), 1, "answered once");
        // with a youth league nobody asks, and the switch turns it off
        d.set_feature("nachwuchs", false);
        d.inbox.clear();
        for x in 0..300 { d.world.day = x; d.abwerbung_tag(); }
        assert!(anfragen(&d).is_empty());
        let l = d.league();
        d.world.leagues[l].stufe = 1;
        d.jugendligen_neu();
        assert!(jung(&d).iter().all(|&p| !d.ohne_vertrag(p)));
    }
    #[test]
    fn kurz_dabei_und_alter_stand() {
        let mut c = klein();
        c.world.day = 100;
        let p = jung(&c)[0];
        c.world.players[p].joined = 20;
        assert_eq!(c.entschaedigung(p, 1), 0.0, "less than half a year");
        let mut x = serde_json::to_value(&c).unwrap();
        x.as_object_mut().unwrap().remove("trainees_ab");
        let c: Career = serde_json::from_value(x).unwrap();
        assert_eq!(c.trainees_ab, 0);
    }
}
