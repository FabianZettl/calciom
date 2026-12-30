//! Jobs handed over for good: youth contracts, loan offers, new contracts for the backups and friendlies are decided by
//! the staff within simple limits, next to line-up, training and press (co_* in game.rs). What nobody may decide for the
//! person stays in the inbox: buying, selling, releasing, loans with an option to buy. A weekly report says what was done.
use crate::game::*;
use crate::inhalt::t;
use serde::{Deserialize, Serialize};

fn r(k: &str) -> f32 { crate::regeln::f("zustaendig", k) }

pub const JUGEND: u8 = 0;
pub const LEIHEN: u8 = 1;
pub const VERTRAEGE: u8 = 2;
pub const TESTSPIELE: u8 = 3;
pub const PRESSE: u8 = 4;
pub const TRAINING: u8 = 5;
pub const AUFSTELLUNG: u8 = 6;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Zustaendig {
    /// Handed over: youth, loans, contracts, friendlies.
    pub an: [bool; 4],
    /// The highest yearly salary he may sign (0: as much as our middle player earns).
    pub gehalt: f64,
    pub jahre: u32,
    /// Share of the wage the borrower pays at least, in percent.
    pub leih_anteil: u32,
    pub testspiele: u32,
    /// (abs day, area, what was done), newest last.
    pub log: Vec<(u32, u8, String)>,
    /// Day of the last weekly report.
    pub bericht: u32,
}
impl Default for Zustaendig {
    fn default() -> Self { Self { an: [false; 4], gehalt: 0.0, jahre: r("grenzen.jahre") as u32, leih_anteil: r("grenzen.leih_anteil") as u32, testspiele: r("grenzen.testspiele") as u32, log: vec![], bericht: 0 } }
}

impl Career {
    pub fn zst_an(&self, art: u8) -> bool {
        match art { PRESSE => self.co_press, TRAINING => self.co_training, AUFSTELLUNG => self.co_lineup, a => self.zst.an[a as usize] }
    }
    pub fn zst_setzen(&mut self, art: u8, an: bool) {
        match art { PRESSE => self.co_press = an, TRAINING => self.co_training = an, AUFSTELLUNG => self.co_lineup = an, a => self.zst.an[a as usize] = an }
    }
    /// Who looks after an area: the head of the academy, the transfer department, otherwise the assistant coach.
    pub fn zst_wer(&self, art: u8) -> String {
        match art {
            JUGEND => self.stab.iter().filter(|s| s.rolle == 4).max_by(|a, b| a.f.total_cmp(&b.f)).map_or_else(|| self.co_name.clone(), |s| s.name.clone()),
            LEIHEN | VERTRAEGE => t("ui.game.transferabteilung").into(),
            _ => self.co_name.clone(),
        }
    }
    /// The highest salary they may sign.
    pub fn zst_gehalt(&self) -> f64 {
        if self.zst.gehalt > 0.0 { return self.zst.gehalt; }
        let mut v: Vec<f64> = self.squad().iter().map(|&p| &self.world.players[p]).filter(|p| p.youth == 0).map(|p| p.wage).collect();
        v.sort_by(f64::total_cmp);
        crate::world::round_money(v.get(v.len() / 2).copied().unwrap_or(0.0))
    }
    pub fn zst_log(&mut self, art: u8, text: String) {
        self.zst.log.push((self.abs(), art, text));
        let zuviel = self.zst.log.len().saturating_sub(60);
        self.zst.log.drain(..zuviel);
    }
    /// The players the person has given his word to and it is still open (zusagen.rs): whatever concerns them stays his.
    fn zst_im_wort(&self) -> Vec<usize> {
        let heute = self.abs();
        // the day a word is decided still belongs to it: a promised contract does not come the moment it was broken
        self.zusagen().iter().filter(|z| !matches!(z.lage, crate::zusagen::Lage::Gehalten | crate::zusagen::Lage::Gebrochen)).filter_map(|z| z.pid)
            .chain(self.mensch.versprechen.iter().filter(|v| v.stand > 0 && v.entschieden == heute).map(|v| v.pid)).collect()
    }
    /// Answer message `i` with `key` for the person.
    fn zst_antwort(&mut self, i: usize, key: &str, art: u8) -> bool {
        let Action::Wahl { optionen, .. } = &self.inbox[i].action else { return false };
        let Some(k) = optionen.iter().position(|o| o.0 == key) else { return false };
        let id = self.inbox[i].id;
        self.answer(i, true, k as u8);
        let wer = self.zst_wer(art);
        let k = self.msg_platz(id, i);
        self.inbox[k].body += &format!("\n\n{}", crate::tf!("ui.zst.erledigt", wer)); // roh
        true
    }
    /// Daily, after the day's messages: the open questions of the areas handed over.
    pub fn zustaendig_tag(&mut self) {
        if self.fired || !self.zst.an.contains(&true) { return; }
        let offen: Vec<(u64, String, Vec<usize>)> = self.inbox.iter().filter(|m| !m.done).filter_map(|m| if let Action::Wahl { art, bezug, .. } = &m.action { Some((m.id, art.clone(), bezug.clone())) } else { None }).collect();
        let wort = self.zst_im_wort();
        let mut leihen: Vec<(u64, usize, f64, f32, String)> = vec![];
        for (id, art, bezug) in offen {
            let Some(i) = self.inbox.iter().position(|m| m.id == id && !m.done) else { continue };
            if bezug.first().is_some_and(|p| wort.contains(p)) { continue; }
            let (kind, sub) = art.split_once(':').unwrap_or((&art, ""));
            match (kind, bezug.first().copied()) {
                ("abschluss", Some(p)) if self.zst.an[JUGEND as usize] => self.zst_abschluss(i, p, true), // roh
                ("befoerderung", Some(p)) if self.zst.an[JUGEND as usize] => self.zst_abschluss(i, p, false), // roh
                ("testanfrage", _) if self.zst.an[TESTSPIELE as usize] => self.zst_testspiel(i, sub), // roh
                ("leihe", Some(p)) if self.zst.an[LEIHEN as usize] => { // roh
                    let x: Vec<f64> = sub.split(':').map(|x| x.parse().unwrap_or(0.0)).collect();
                    let (Some(&c), Some(&fee), Some(&anteil), Some(&stamm)) = (x.first(), x.get(1), x.get(2), x.get(3)) else { continue };
                    // an option to buy is half a sale: that one is for the person
                    if x.get(4).is_some_and(|&v| v > 0.0) { continue; }
                    let cn = self.world.clubs[c as usize].name.clone();
                    // a regular place first, then the money it brings
                    let wert = stamm * 1e12 + fee + self.world.players[p].wage * anteil / 100.0;
                    if anteil + 0.5 >= self.zst.leih_anteil as f64 && !self.leihe_fest(p) { leihen.push((id, p, wert, anteil as f32, cn)); }
                    else if self.zst_antwort(i, crate::id("nein"), LEIHEN) { let n = self.world.players[p].name.clone(); self.zst_log(LEIHEN, crate::tf!("ui.zst.log.leihe_nein", n, cn, anteil)); }
                }
                _ => {}
            }
        }
        leihen.sort_by(|a, b| b.2.total_cmp(&a.2));
        for (id, p, _, anteil, cn) in leihen {
            // the best offer took him already: the others lapse with it
            if self.leihe_fest(p) { continue; }
            let Some(i) = self.inbox.iter().position(|m| m.id == id && !m.done) else { continue };
            let n = self.world.players[p].name.clone();
            if !self.zst_antwort(i, crate::id("ja"), LEIHEN) { continue; }
            let k = if self.leihe_fest(p) { "ui.zst.log.leihe_ja" } else { "ui.zst.log.leihe_platzt" };
            self.zst_log(LEIHEN, crate::tf!(k, n, cn, format!("{anteil:.0}")));
        }
    }
    /// A youngster at the end of the academy (`ende`) or ready for the first team: professional when he is good enough
    /// and within the salary limit, on loan when he may become it. Nobody is released without the person.
    fn zst_abschluss(&mut self, i: usize, p: usize, ende: bool) {
        let schwach = self.xi.iter().map(|&q| self.world.players[q].ovr).fold(f32::MAX, f32::min);
        let pl = &self.world.players[p];
        let lohn = crate::world::fair_wage(pl, self.world.lohnniveau(self.own));
        let profis = self.squad().iter().filter(|&&q| self.world.players[q].youth == 0).count() as f32;
        let n = pl.name.clone();
        let gut = pl.ovr >= schwach - crate::regeln::f("akademie", "befoerderung.abstand_profi") && profis < crate::regeln::f("akademie", "befoerderung.kader_hoechstens");
        if gut && lohn <= self.zst_gehalt() && self.rahmen_pruefen(lohn, pl.wage).is_ok() {
            if self.zst_antwort(i, if ende { crate::id("profi") } else { crate::id("befoerdern") }, JUGEND) { let w = crate::world::lohn(self.world.players[p].wage); self.zst_log(JUGEND, crate::tf!("ui.zst.log.profi", n, w)); }
        } else if ende && !gut {
            let (a, b) = self.pot_range(p);
            if (a + b) / 2.0 >= schwach - r("jugend.potenzial_unter") && self.zst_antwort(i, crate::id("leihe"), JUGEND) && self.world.players[p].ps.leihliste { self.zst_log(JUGEND, crate::tf!("ui.zst.log.leihliste", n)); }
        }
    }
    fn zst_testspiel(&mut self, i: usize, sub: &str) {
        let mut it = sub.split(':').filter_map(|x| x.parse::<u32>().ok());
        let (Some(g), Some(tag)) = (it.next(), it.next()) else { return };
        // it would rule out a tour that is still to be decided: the person decides both
        if self.tour_offen_am(tag).is_some() { return; }
        let Some((von, bis, _)) = self.pausen().into_iter().find(|x| tag >= x.0 && tag <= x.1) else { return };
        let ab = r("testspiele.abstand") as u32;
        let schon = self.termine.iter().filter(|x| x.art == 0 && x.tag >= von && x.tag <= bis).count() as u32;
        let nah = self.termine.iter().any(|x| x.ergebnis.is_none() && x.tag < tag + ab && tag < x.tag + x.tage.max(1) + ab - 1);
        let kader = self.squad();
        let weg = kader.iter().filter(|&&p| self.world.abgestellt_am(p, tag).is_some()).count() as f32;
        let ja = schon < self.zst.testspiele && !nah && self.tag_frei(tag, 1) && weg <= r("testspiele.weg_anteil") * kader.len() as f32;
        let n = self.world.clubs[g as usize].name.clone();
        if self.zst_antwort(i, if ja { crate::id("zusagen") } else { crate::id("absagen") }, TESTSPIELE) {
            let d = crate::date::short(self.world.season, tag);
            self.zst_log(TESTSPIELE, crate::tf!(if ja { "ui.zst.log.test_ja" } else { "ui.zst.log.test_nein" }, n, d));
        }
    }
    /// New contracts for the backups (outside our best eleven) whose contract runs out.
    fn zst_vertraege(&mut self) {
        let (level, max) = (self.club().level, self.zst_gehalt());
        let wort = self.zst_im_wort();
        for p in self.squad() {
            if wort.contains(&p) { continue; }
            let pl = &self.world.players[p];
            let jung = pl.age as f32 <= r("vertraege.jung_bis") && pl.pot - pl.ovr >= r("vertraege.luecke");
            let will = pl.youth == 0 && pl.leihe.is_none() && !pl.listed && !pl.ps.leihliste && !pl.ps.wunsch && self.kaderrolle(p) > 0 && !self.xi.contains(&p)
                && (pl.age as f32) < r("vertraege.alter_ab") && (jung || pl.ovr >= level - r("vertraege.staerke_unter")) && self.monate_rest(p) <= r("vertraege.monate");
            if !will || self.neg_grund(p).is_some() { continue; }
            let (alt, ende, n) = (self.world.players[p].wage, self.world.players[p].contract_end, self.world.players[p].name.clone());
            let lohn = self.forderung(p);
            if lohn > max || lohn > alt * r("vertraege.aufschlag") as f64 || self.rahmen_pruefen(lohn, alt).is_err() { continue; }
            let i = self.neg_anlegen(p);
            self.negs[i].years = self.negs[i].years.min(self.zst.jahre).max(1);
            let feiern = self.feiern.len();
            self.neg_einig(i, lohn);
            // it goes into the report, not onto the full screen
            self.feiern.truncate(feiern);
            let bis = self.world.players[p].contract_end;
            if bis <= ende { self.negs.retain(|x| x.pid != p || x.stage >= 2); continue; }
            for m in self.inbox.iter_mut().filter(|m| m.action == Action::None && m.sammel.as_ref().is_some_and(|s| s.spieler().contains(&p))) { m.read = true; }
            self.zst_log(VERTRAEGE, crate::tf!("ui.zst.log.vertrag", n, crate::date::START_YEAR as u32 + bis + 1, crate::world::lohn(alt), crate::world::lohn(self.world.players[p].wage)));
        }
    }
    /// Weekly: the contracts, then the report of what was done since the last one.
    pub fn zustaendig_woche(&mut self) {
        if self.fired || !self.zst.an.contains(&true) { return; }
        if self.zst.an[VERTRAEGE as usize] { self.zst_vertraege(); }
        let seit = self.zst.bericht;
        let neu: Vec<(u8, String)> = self.zst.log.iter().filter(|x| x.0 > seit || x.0 == self.abs()).map(|x| (x.1, x.2.clone())).collect();
        self.zst.bericht = self.abs();
        if neu.is_empty() { return; }
        let mut bloecke: Vec<String> = (0..=TESTSPIELE).filter_map(|a| {
            let z: Vec<String> = neu.iter().filter(|x| x.0 == a).map(|x| format!("• {}", x.1)).collect(); // roh
            (!z.is_empty()).then(|| format!("{}\n{}", t(&format!("ui.zst.bereich.{a}")), z.join("\n"))) // roh
        }).collect();
        if self.co_training {
            let tage = |f: &dyn Fn(u8) -> bool| self.plan.iter().filter(|&&u| f(u)).count();
            bloecke.push(format!("{}\n• {}", t("ui.zst.bereich.5"), crate::tf!("ui.zst.log.training", tage(&|u| u == 5), tage(&|u| u == 0)))); // roh
        }
        let co = self.co_name.clone();
        let (kt, kx) = (self.vkey("ui.zst.titel", &co), self.vkey("ui.zst.intro", &co));
        self.msg(1, &co, t(&kt), &format!("{}\n\n{}", t(&kx), bloecke.join("\n\n")), Action::None); // roh
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.stab_an();
        c.auto_lineup();
        c.zst.gehalt = 1e9;
        c.gehalt_plus = 1e9;
        c
    }
    fn wahl(c: &mut Career, art: &str, p: Option<usize>, opt: &[&str]) {
        c.msg(1, "x", &format!("{art} {p:?}"), "x", Action::Wahl { art: art.into(), bezug: p.into_iter().collect(), optionen: opt.iter().map(|o| (o.to_string(), o.to_string())).collect() });
    }
    #[test]
    fn nur_was_abgegeben_ist_und_kein_verkauf() {
        let mut c = karriere();
        let p = *c.squad().iter().find(|p| !c.xi.contains(p) && c.world.players[**p].youth == 0).unwrap();
        c.world.day = 10;
        wahl(&mut c, "leihe:3:100000:80:1", Some(p), &["ja", "nein"]);
        c.zustaendig_tag();
        assert!(!c.inbox[0].done, "nothing handed over");
        c.zst.an = [true; 4];
        c.inbox[0].done = true;
        wahl(&mut c, "leihe:3:100000:80:1:5000000:0", Some(p), &["ja", "ohne", "nein"]);
        c.zustaendig_tag();
        assert!(!c.inbox[0].done, "an option to buy is for the person");
        wahl(&mut c, "leihe:4:100000:20:1", Some(p), &["ja", "nein"]);
        c.zustaendig_tag();
        assert!(c.inbox[0].done && c.world.players[p].leihe.is_none(), "too small a share of his wage");
        c.msg(2, "x", "x", "x", Action::TransferOffer { pid: p, club: 3, fee: 1e8 });
        c.zustaendig_tag();
        assert!(!c.inbox[0].done, "never sells");
        assert_eq!(c.zst.log.len(), 1);
    }
    /// A word given to a player (play time, a new contract, "he stays") is never broken or settled by the staff.
    #[test]
    fn zusagen_bleiben_beim_trainer() {
        let mut c = karriere();
        c.zst.an = [true; 4];
        c.world.day = 231;
        let level = c.club().level;
        let e: Vec<usize> = c.squad().into_iter().filter(|&p| c.kaderrolle(p) > 0 && !c.xi.contains(&p)).take(3).collect();
        let lohn = c.world.lohnniveau(c.own);
        for &p in &e { let pl = &mut c.world.players[p]; (pl.contract_end, pl.age, pl.ovr) = (0, 26, pl.ovr.max(level - 5.0)); pl.wage = crate::world::fair_wage(pl, lohn); }
        c.versprechen_geben(e[0], "spielzeit");
        c.versprechen_geben(e[1], "vertrag");
        for &p in &e[..2] { wahl(&mut c, "leihe:3:100000:80:1", Some(p), &["ja", "nein"]); }
        c.zustaendig_tag();
        assert!(c.inbox[..2].iter().all(|m| !m.done), "the loan stays with the person");
        c.zustaendig_woche();
        assert!(c.world.players[e[0]].contract_end == 0 && c.world.players[e[1]].contract_end == 0);
        assert!(c.world.players[e[2]].contract_end > 0, "no word given: extended");
        c.versprechen_entscheiden(1, false);
        c.zustaendig_woche();
        assert!(c.world.players[e[1]].contract_end == 0, "not on the day it was broken");
    }
    /// The line-up handed over: the assistant brings in the one who was promised play time, until the word is kept.
    #[test]
    fn aufstellung_haelt_die_zusage() {
        let mut c = karriere();
        let p = c.squad().into_iter().filter(|p| !c.xi.contains(p) && c.world.players[*p].youth == 0 && c.world.players[*p].pos == "CB" && c.world.verfuegbar(*p)).max_by(|a, b| c.world.players[*a].ovr.total_cmp(&c.world.players[*b].ovr)).unwrap();
        c.versprechen_geben(p, "spielzeit");
        c.auto_lineup();
        assert!(!c.xi.contains(&p), "not handed over: as before");
        c.zst_setzen(AUFSTELLUNG, true);
        c.auto_lineup();
        assert!(c.xi.contains(&p), "the word counts");
        c.world.players[p].ps.einsatz = vec![1.0; 5].into();
        c.auto_lineup();
        assert!(!c.xi.contains(&p), "kept: strength decides again");
    }
    #[test]
    fn jugend_profi_leihe_oder_du() {
        let mut c = karriere();
        c.zst.an[JUGEND as usize] = true;
        let schwach = c.xi.iter().map(|&q| c.world.players[q].ovr).fold(f32::MAX, f32::min);
        let j: Vec<usize> = c.world.clubs[0].squad.iter().copied().filter(|&p| c.world.players[p].youth > 0).take(3).collect();
        for (p, ovr, pot) in [(j[0], schwach, schwach + 5.0), (j[1], schwach - 12.0, schwach + 8.0), (j[2], schwach - 25.0, schwach - 20.0)] {
            let pl = &mut c.world.players[p];
            (pl.youth, pl.age, pl.ovr, pl.pot) = (19, 21, ovr, pot);
            wahl(&mut c, "abschluss", Some(p), &["profi", "leihe", "frei"]);
        }
        c.zustaendig_tag();
        assert_eq!(c.world.players[j[0]].youth, 0);
        assert!(c.world.players[j[1]].ps.leihliste);
        assert!(c.inbox.iter().any(|m| !m.done && matches!(&m.action, Action::Wahl { bezug, .. } if bezug == &vec![j[2]])), "nobody is released without asking");
    }
    #[test]
    fn ersatz_verlaengert_in_den_grenzen_und_wochenbericht() {
        let mut c = karriere();
        c.zst.an[VERTRAEGE as usize] = true;
        c.world.day = 231;
        let ersatz: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].youth == 0 && c.kaderrolle(p) > 0 && !c.xi.contains(&p)).collect();
        let stamm = *c.xi.iter().find(|&&p| c.kaderrolle(p) == 0).unwrap();
        let level = c.club().level;
        for &p in ersatz.iter().chain([&stamm]) { let pl = &mut c.world.players[p]; (pl.contract_end, pl.age, pl.ovr) = (0, 26, pl.ovr.max(level - 5.0)); }
        c.zst.gehalt = 1.0;
        c.zustaendig_woche();
        assert!(c.zst.log.is_empty(), "above the highest salary");
        c.zst.gehalt = 1e9;
        let vor = c.inbox.len();
        c.zustaendig_woche();
        assert!(!c.zst.log.is_empty() && c.zst.log.iter().all(|x| x.1 == VERTRAEGE));
        assert_eq!(c.world.players[stamm].contract_end, 0, "a starter is for the person");
        assert!(ersatz.iter().all(|&p| c.world.players[p].contract_end <= c.zst.jahre));
        assert!(c.inbox.len() > vor && c.inbox[0].body.contains(&c.zst.log[0].2));
        assert!(c.negs.iter().all(|n| n.stage >= 2));
        // the same is not reported twice
        c.world.day += 7;
        let (n, zahl) = (c.inbox.len(), c.zst.log.len());
        c.zustaendig_woche();
        assert!(c.zst.log.len() > zahl || c.inbox.len() == n);
    }
    #[test]
    fn testspiele_bis_zur_grenze_und_alter_stand() {
        let mut c = karriere();
        c.zst.an[TESTSPIELE as usize] = true;
        c.termine.clear();
        c.world.day = 33;
        for tag in [35, 37, 42] { wahl(&mut c, &format!("testanfrage:3:{tag}"), None, &["zusagen", "absagen"]); }
        let mut eng = c.clone();
        c.zustaendig_tag();
        assert_eq!(c.termine.iter().filter(|x| x.art == 0).map(|x| x.tag).collect::<Vec<_>>(), [42, 37], "two days apart is too close");
        eng.zst.testspiele = 1;
        eng.zustaendig_tag();
        assert_eq!(eng.termine.iter().filter(|x| x.art == 0).count(), 1);
        assert!(c.inbox.iter().all(|m| m.done || m.action_art() != Some("testanfrage")));
        let mut v = serde_json::to_value(&c).unwrap();
        v.as_object_mut().unwrap().remove("zst").unwrap();
        let alt: Career = serde_json::from_value(v).unwrap();
        assert!(alt.zst.an == [false; 4] && alt.zst.jahre == 2);
    }
    /// A whole season into the next one with everything handed over, against the same season without: the limits hold,
    /// the squad stays large enough and the club is not ruined by it.
    #[test]
    fn eine_saison_alles_abgegeben() {
        let lauf = |an: bool| {
            let mut c = Career::new(crate::world::testwelt(11), 5, "Test");
            // two seasons of the club are compared, a sacking would end one of them
            c.set_feature("entlassung", false);
            c.stab_an();
            c.auto_lineup();
            if an { for a in 0..=AUFSTELLUNG { c.zst_setzen(a, true); } }
            let (mut klein, mut lohn, mut zeilen, mut max) = (99, 0.0f64, [0usize; 4], 0.0f64);
            for p in c.squad().into_iter().filter(|&p| c.kaderrolle(p) > 0).take(4).collect::<Vec<_>>() { let _ = c.leihe_abgeben(p); }
            // some of the backups are in the last year of their contract
            for p in c.squad().into_iter().filter(|&p| c.kaderrolle(p) > 0 && !c.world.players[p].ps.leihliste).take(8).collect::<Vec<_>>() { let pl = &mut c.world.players[p]; (pl.contract_end, pl.age) = (0, pl.age.min(29)); }
            let (mut gesehen, mut kasse) = (0, 0.0f64);
            let mut vertrag: std::collections::HashMap<usize, u32> = Default::default();
            for _ in 0..430 {
                if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
                (c.ultimatum, c.mensch.vorstand) = (None, 60.0);
                max = max.max(c.zst_gehalt());
                for p in c.squad() { vertrag.insert(p, c.world.players[p].contract_end); }
                // what the club earned: a big extension of the grounds is an investment and no work of the staff
                if c.world.day == 364 { kasse = c.club().balance - c.book.iter().filter(|x| x.0.starts_with("Ausbau")).map(|x| x.1).sum::<f64>(); } // roh
                c.end_day().unwrap();
                for x in c.zst.log.iter().filter(|x| x.0 >= gesehen) { zeilen[x.1 as usize] += 1; }
                gesehen = c.abs();
                klein = klein.min(c.squad().len());
                lohn = lohn.max(c.gehaelter() / c.gehalt_grenze().max(1.0));
                if an {
                    for p in c.squad() { if let Some(&alt) = vertrag.get(&p) { let e = c.world.players[p].contract_end; if e > alt { assert!(c.world.players[p].wage <= max * 1.0001 && e <= alt.max(c.world.season) + 2, "limits"); } } }
                    for v in c.mensch.versprechen.iter().filter(|v| v.stand == 2 && v.entschieden + 1 >= c.abs()) { let n = &c.world.players[v.pid].name; assert!(!c.zst.log.iter().any(|x| x.0 >= v.seit && x.0 <= v.entschieden && x.2.contains(n.as_str())), "{n}: the staff acted against a word given"); }
                }
            }
            eprintln!("handed over {an}: squad at least {klein}, wages at most {:.2} of the limit, balance {:.1}M, lines {zeilen:?}", lohn, kasse / 1e6); // roh
            (klein, kasse, zeilen, lohn)
        };
        let (mit, ohne) = std::thread::scope(|s| { let a = s.spawn(|| lauf(true)); let b = s.spawn(|| lauf(false)); (a.join().unwrap(), b.join().unwrap()) });
        assert!(mit.2.iter().sum::<usize>() > 3, "the staff had something to do: {:?}", mit.2);
        assert!(mit.0 >= 18 && mit.0 + 5 >= ohne.0, "squad {} against {}", mit.0, ohne.0);
        assert!(mit.3 <= ohne.3.max(1.0) + 0.1, "wages {} against {}", mit.3, ohne.3);
        assert!(mit.1 > ohne.1 - 0.15 * ohne.1.abs() - 5e6, "balance {} against {}", mit.1, ohne.1);
    }
}
