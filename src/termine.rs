//! Agreed moves of the future (pesm/fl/sim/termine.py): a pre-contract with a player whose contract ends this season
//! (from 1 January, outside the window), carried out on the deadline at the season's change; other clubs sign our
//! expiring players the same way. Each entry has its reason.
use crate::game::*;
use crate::inhalt::t;
use crate::mensch::zufall;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// 1 January, the half of the season from which pre-contracts are allowed.
pub const AB_TAG: u32 = 184;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Vorvertrag {
    pub pid: usize, pub von: usize, pub nach: usize, pub wage: f64, pub years: u32, pub tag: u32,
    /// A real move agreed for a day (live start: 1 January): carried out that day (0: at the season's change), and
    /// its real fee (paid when the own club is in it).
    #[serde(default)] pub ab: u32,
    #[serde(default)] pub ablose: f64,
    /// The clauses agreed with us; None for moves between others and in saves from before 26.12. (there they count already).
    #[serde(default)] pub kl: Option<crate::klauseln::Wahl>,
    /// Agreed between two AI clubs for a later window (kivorab.rs): why the buyer needs him. Empty for all others.
    #[serde(default)] pub grund: String,
}

impl Career {
    /// May we offer `p` a pre-contract? His contract ends this season, it is 1 January or later, he plays elsewhere.
    pub fn vorvertrag_moeglich(&self, p: usize) -> bool {
        let pl = &self.world.players[p];
        pl.team >= 0 && pl.team != self.own as i32 && pl.youth == 0 && pl.contract_end <= self.world.season && self.world.day >= AB_TAG
            && self.fester_wechsel(p).is_none()
    }
    /// Opens the talks with the player directly (no fee, the club has no say); the result is a pre-contract.
    pub fn vorvertrag_oeffnen(&mut self, p: usize) -> Result<usize, String> {
        if let Some(g) = self.schon_vergeben(p) { return Err(g); }
        if !self.vorvertrag_moeglich(p) { return Err(t("vv.nicht_moeglich").into()); }
        if self.negs.iter().any(|n| n.pid == p && n.stage < 2) { return Err(t("ui.game.es_laeuft_schon_eine_verhandlung").into()); }
        if self.winkt_ab(p) { return Err(crate::tf!("ui.game.winkt_ab_dein_verein_ist", self.world.players[p].name.clone())); }
        // like a free agent: straight to the player's phase
        let team = self.world.players[p].team;
        self.world.players[p].team = -1;
        let r = self.open_neg(p);
        self.world.players[p].team = team;
        let i = r?;
        self.negs[i].vorvertrag = true;
        self.negs[i].verein = team;
        self.negs[i].text = crate::tf!("vv.gespraech", self.world.players[p].name.clone());
        Ok(i)
    }
    /// The pre-contract is signed: the move happens at the season's change.
    pub fn vorvertrag_abschliessen(&mut self, n: &Neg) {
        let p = n.pid;
        let von = self.world.players[p].team.max(0) as usize;
        self.vorvertraege.push(Vorvertrag { pid: p, von, nach: self.own, wage: n.wage, years: n.years, tag: self.abs(), ab: 0, ablose: 0.0, kl: Some(crate::klauseln::Wahl { wert: self.world.players[p].value, ..n.kl }), grund: String::new() });
        let (nm, vn) = (self.world.players[p].name.clone(), self.world.clubs[von].name.clone());
        self.msg(2, t("ui.game.transferabteilung"), &crate::tf!("vv.titel", nm.clone()), &crate::tf!("vv.text", nm.clone(), vn.clone(), money(n.wage), n.years), Action::None);
        let own = self.club().name.clone();
        self.news(&crate::tf!("vv.news", nm, own), &crate::tf!("vv.news_text", vn));
    }
    /// Weekly from 1 January: other clubs sign our expiring players to pre-contracts (better players are wanted more;
    /// a player who wants to stay or is in renewal talks does not sign).
    pub fn vorvertraege_woche(&mut self) {
        if self.world.day < AB_TAG { return; }
        let season = self.world.season;
        let woche = (crate::date::seit_start(self.abs()) / 7).to_string();
        // a warning first (FC-26 wish): from now on other clubs may sign him for the summer; extend or let it happen
        let abs = self.abs();
        for p in self.squad() {
            let pl = &self.world.players[p];
            if pl.contract_end > season || pl.youth > 0 || pl.leihe.is_some() || self.fester_wechsel(p).is_some() { continue; }
            let id = pl.id;
            if self.mensch.story_erzaehlt.iter().any(|x| x.0 == "warn_vv" && x.2 == id && x.1 / crate::date::SEASON_DAYS == season) { continue; } // roh
            self.mensch.story_erzaehlt.push(("warn_vv".into(), abs, id)); // roh
            let nm = pl.name.clone();
            let opts = vec![("verlaengern".to_string(), t("vv.warn.verlaengern").to_string()), ("lassen".to_string(), t("vv.warn.lassen").to_string())]; // roh
            self.msg(1, t("ui.game.transferabteilung"), &crate::tf!("vv.warn.titel", nm.clone()), &crate::tf!("vv.warn.text", nm), Action::Wahl { art: "vvwarn:x".into(), bezug: vec![p], optionen: opts }); // roh
        }
        if self.ohne_ki_vorvertraege { return; }
        for p in self.squad() {
            if self.ist_unverkaeuflich(p) { continue; } // not for sale: no pre-contract either (mysteini 26.12.)
            let pl = &self.world.players[p];
            if pl.contract_end > season || pl.youth > 0 || pl.leihe.is_some() || self.fester_wechsel(p).is_some() || self.negs.iter().any(|n| n.pid == p && n.stage < 2) { continue; }
            let chance = 0.04 + 0.12 * ((pl.ovr - self.club().level + 8.0) / 16.0).clamp(0.0, 1.0) + if pl.ps.wunsch { 0.1 } else { 0.0 };
            if zufall(&[crate::id("vorvertrag"), &pl.id.to_string(), &woche]) as f32 >= chance { continue; }
            let ovr = pl.ovr;
            let cands: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.erste_von(c).is_none() && (self.world.clubs[c].level - ovr).abs() <= 5.0).collect();
            if cands.is_empty() { continue; }
            let nach = cands[(zufall(&[crate::id("vorvertrag_verein"), &pl.id.to_string(), &woche]) * cands.len() as f32) as usize % cands.len()];
            let lv = self.world.lohnniveau(nach);
            let wage = fair_wage(&self.world.players[p], lv);
            self.vorvertraege.push(Vorvertrag { pid: p, von: self.own, nach, wage, years: contract_years(self.world.players[p].age), tag: self.abs(), ab: 0, ablose: 0.0, kl: None, grund: String::new() });
            let (nm, cn) = (self.world.players[p].name.clone(), self.world.clubs[nach].name.clone());
            self.msg(1, t("ui.game.transferabteilung"), &crate::tf!("vv.weg_titel", nm.clone()), &crate::tf!("vv.weg_text", nm.clone(), cn.clone()), Action::None);
            self.msg_sammeln("vv_weg", Some(p), &nm);
            self.news(&crate::tf!("vv.news", nm, cn), &crate::tf!("vv.news_text", self.club().name.clone()));
            self.moral_wirkung(p, -3.0, 0, t("vv.weg_grund"));
        }
    }
    /// At the season's change, before contracts run out: every pre-contract is carried out (if he is still where he was),
    /// also one dated 1 July, the day that begins now.
    pub fn vorvertraege_vollziehen(&mut self) { let heute = self.abs() + 1; self.vollziehen_wenn(|v| v.ab <= heute); }
    /// Each day: the real moves agreed for a day before or on today (live start, winter window).
    pub fn vorvertraege_faellig(&mut self) {
        let heute = self.abs();
        if self.vorvertraege.iter().any(|v| v.ab > 0 && v.ab <= heute) { self.vollziehen_wenn(|v| v.ab > 0 && v.ab <= heute); }
    }
    /// He is still where the deal took him from, or on loan from there.
    pub(crate) fn vorvertrag_gilt(&self, v: &Vorvertrag) -> bool {
        let pl = &self.world.players[v.pid];
        pl.team >= 0 && (pl.team == v.von as i32 || pl.leihe.as_ref().is_some_and(|l| l.von == v.von))
    }
    fn vollziehen_wenn(&mut self, jetzt: impl Fn(&Vorvertrag) -> bool) {
        let (alle, rest): (Vec<Vorvertrag>, Vec<Vorvertrag>) = std::mem::take(&mut self.vorvertraege).into_iter().partition(|v| jetzt(v));
        self.vorvertraege = rest;
        let season = self.world.season;
        for v in alle {
            if !self.vorvertrag_gilt(&v) { continue; }
            if v.ki_vorab() && v.von != self.own && v.nach != self.own { self.ki_vorab_vollziehen(&v); continue; }
            // we coach one of the two clubs by now: the deal stands, both pay and receive
            let v = if v.ki_vorab() { Vorvertrag { kl: Some(crate::klauseln::Wahl { ab: v.ab, wert: self.world.players[v.pid].value, ..Default::default() }), ..v } } else { v };
            // still on loan: that ends now, and the club he belongs to is the one that sells him
            let v = Vorvertrag { von: self.leihe_vorbei(v.pid).unwrap_or(v.von), ..v };
            let bleibt = v.kl.filter(|k| k.leihe_bis > self.abs());
            if let Some(k) = bleibt {
                self.leihe_dort(v.pid, v.von, v.nach, v.wage, v.vertrag_bis(season), k.leihe_bis, v.ablose.max(0.0));
            } else {
                self.world.clubs[v.von].squad.retain(|&x| x != v.pid);
                self.world.clubs[v.nach].squad.push(v.pid);
                self.xi.retain(|&x| x != v.pid);
                let abs = self.abs();
                let pl = &mut self.world.players[v.pid];
                pl.team = v.nach as i32;
                pl.wage = v.wage;
                pl.contract_end = v.vertrag_bis(season);
                pl.joined = abs;
                pl.listed = false;
            }
            let nm = self.world.players[v.pid].name.clone();
            // a real move's fee: paid by the own club or to it
            if v.ablose != 0.0 && v.nach == self.own { self.book(t("ui.game.abloesen_kauf"), -v.ablose); }
            if v.ablose != 0.0 && v.von == self.own { self.book(t("ui.game.abloesen_verkauf"), v.ablose); }
            // a deal signed in the game by a coach who has left since: both clubs pay and receive like any other
            if v.kl.is_some() && v.ablose != 0.0 {
                if v.nach == self.own { self.transfer_budget -= v.ablose; } else { self.world.clubs[v.nach].balance -= v.ablose; }
                if v.von == self.own { self.transfer_budget += v.ablose * 0.5; } else { self.world.clubs[v.von].balance += v.ablose; }
                if bleibt.is_none() { self.world.abloese.insert(v.pid, v.ablose.max(0.0)); }
            }
            if v.nach == self.own {
                self.world.players[v.pid].know = 1.0;
                if let Some(kl) = v.kl { self.klauseln_antreten(v.pid, &kl, v.wage); }
                if let Some(k) = bleibt { self.rueckleihe_melden(v.pid, v.von, crate::tf!("tf.geplant_abloese", money(v.ablose)), k.leihe_bis); continue; }
                let vn = self.world.clubs[v.von].name.clone();
                self.msg(2, t("ui.game.transferabteilung"), &crate::tf!("vv.da_titel", nm.clone()), &crate::tf!("vv.da_text", nm, vn.clone()), Action::None);
                self.msg_sammeln("vv_da", Some(v.pid), &nm);
                self.feier_neuzugang(v.pid, Some(v.von), 0.0, None);
                self.eingewoehnung_start(v.pid);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Pre-contract talks with a young player of another club, opened on day `tag`: (career, player, his club, talks).
    fn gespraech(tag: u32) -> (Career, usize, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = tag;
        c.world.clubs[0].balance = 1e9;
        for p in 0..c.world.players.len() {
            let pl = &mut c.world.players[p];
            if pl.team <= 0 || pl.age > 26 || pl.youth > 0 || pl.leihe.is_some() { continue; }
            let (k, bisher) = (pl.team as usize, std::mem::replace(&mut pl.contract_end, c.world.season));
            if let Ok(i) = c.vorvertrag_oeffnen(p) { return (c, p, k, i); }
            c.world.players[p].contract_end = bisher;
        }
        panic!("nobody to talk to");
    }
    /// The talks took his own club for a new one and ended at the first check.
    #[test]
    fn vorvertrag_gespraech_bleibt_offen() {
        let (mut c, _, k, i) = gespraech(200);
        assert!(!c.negs_pruefen() && c.negs[i].stage == 1, "{}", c.negs[i].text);
        // from an older save: no club noted
        c.negs[i].verein = -1;
        assert!(!c.negs_pruefen() && c.negs[i].stage == 1 && c.negs[i].verein == k as i32);
    }
    #[test]
    fn vorvertrag_vom_gespraech_bis_zum_wechsel() {
        // in the winter window and after it: it does not matter for a pre-contract
        for tag in [201, 231] {
            let (mut c, p, k, i) = gespraech(tag);
            for l in &mut c.world.leagues { l.fixtures.retain(|f| f.day != tag && f.day != tag + 1); }
            for x in &mut c.world.cups { x.fx.retain(|x| x.f.day != tag && x.f.day != tag + 1); }
            c.end_day().unwrap();
            c.end_day().unwrap();
            assert!(c.world.day == tag + 2 && c.negs[i].pid == p && c.negs[i].stage == 1, "{}", c.negs[i].text);
            (c.negs[i].med, c.negs[i].gate) = (true, true);
            let geld = (c.transfer_budget, c.world.clubs[k].balance);
            c.neg_einig(i, 1000.0);
            assert!(c.negs[i].state == NegState::Accepted, "{}", c.negs[i].text);
            c.geplante_wechsel();
            assert!(c.geplant.is_empty() && c.world.players[p].team == k as i32, "he finishes the season there");
            assert!(geld == (c.transfer_budget, c.world.clubs[k].balance) && c.vorvertraege.iter().any(|v| v.pid == p && v.nach == 0 && v.ablose == 0.0));
            c.world.day = crate::date::SEASON_DAYS - 1;
            c.end_day().unwrap();
            assert_eq!(c.world.players[p].team, 0, "ours from the summer");
            assert!(c.squad().contains(&p) && !c.world.clubs[k].squad.contains(&p));
        }
    }
    #[test]
    fn vorvertrag_gespraech_endet_wenn_er_woanders_unterschreibt() {
        for (alt, wechsel) in [(false, true), (true, true), (false, false)] {
            let (mut c, p, k, i) = gespraech(200);
            if alt { c.negs[i].verein = -1; c.negs_pruefen(); }
            if wechsel {
                let neu = (1..c.world.clubs.len()).find(|&x| x != k).unwrap();
                c.world.clubs[k].squad.retain(|&x| x != p);
                c.world.clubs[neu].squad.push(p);
                c.world.players[p].team = neu as i32;
            } else { c.world.players[p].contract_end = c.world.season + 1; } // a new contract at his club
            c.neg_einig(i, 1000.0);
            assert!(c.negs[i].stage == 2 && c.negs[i].state == NegState::Rejected);
            assert!(!c.vorvertraege.iter().any(|v| v.pid == p));
        }
    }
    #[test]
    fn vorvertrag_vom_januar_bis_zum_sommer() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let andere = (0..c.world.clubs.len()).find(|&x| x != c.own && !c.world.clubs[x].squad.is_empty()).unwrap();
        let p = c.world.clubs[andere].squad[0];
        c.world.players[p].contract_end = c.world.season;
        assert!(!c.vorvertrag_moeglich(p), "not before 1 January");
        c.world.day = AB_TAG;
        assert!(c.vorvertrag_moeglich(p));
        let n = Neg { pid: p, renew: false, stage: 1, round: 0, ask: 0.0, fee: 0.0, counter: 0.0, wage: 1e6, need: 1e6, years: 3, state: NegState::Counter, reply_day: 0, ends: 0, text: String::new(), ph: None, ton: 0, handlung: 0, letzt: false, argument: 0, argumente: vec![], gefragt: false, tausch: false, mit: None, mit_offen: false, gebot: 0.0, haken: 0, haken_bis: 0, abschlag: 0.0, med: false, gate: false, verkauf: false, kaeufer: 0, gesendet: String::new(), kl: Default::default(), zeit: 0, vorvertrag: true, liegt_bis: 0, liegt_stunde: 0, leihe: None, leih_anteil: 0.0, verlauf: vec![], live: Default::default(), verein: i32::MIN };
        c.vorvertrag_abschliessen(&n);
        assert_eq!(c.world.players[p].team, andere as i32, "he stays until the summer");
        c.vorvertraege_vollziehen();
        assert_eq!(c.world.players[p].team, c.own as i32);
        assert!(c.world.clubs[c.own].squad.contains(&p) && !c.world.clubs[andere].squad.contains(&p));
    }
}
