//! The board escalates step by step (own addition between warning and ultimatum): when confidence falls below the crisis
//! line, the president calls a crisis meeting with three ways out (a plan with a points target in the next four league
//! matches, demanding backing, admitting mistakes); the press smells blood and names successors when an ultimatum is set.
//! A change of club gets its story: the farewell, the first days, the contracts waiting on the desk.
use crate::game::*;
use crate::inhalt::t;
use crate::mensch::zufall;
use serde::{Deserialize, Serialize};

const KRISE_UNTER: f32 = 32.0;
pub(crate) const PLAN_SPIELE: usize = 4;
const PLAN_PUNKTE: i32 = 7;
/// Board confidence for the plan kept (+) or missed (−).
pub(crate) const PLAN_WIRKUNG: f32 = 6.0;

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Krise { pub saison: u32, pub gehalten: bool, pub plan: Option<(usize, i32)>, pub umfeld: crate::umfeld::Umfeld }

impl Career {
    /// After each own match: the crisis meeting when confidence is low, the plan's check after four league matches.
    pub fn krise_pruefen(&mut self) {
        if self.fired { return; }
        let season = self.world.season;
        if let Some((_, ziel)) = self.krise.plan {
            if let Some((punkte, _, 0)) = self.krisenplan() {
                self.krise.plan = None;
                let ok = punkte >= ziel;
                self.klima(0.0, 0.0, if ok { PLAN_WIRKUNG } else { -PLAN_WIRKUNG }, t("kr2.plan"));
                self.msg(5, t("meldung.absender.praesident"), t(if ok { "kr2.plan_ok_titel" } else { "kr2.plan_nein_titel" }), &crate::tf!(if ok { "kr2.plan_ok" } else { "kr2.plan_nein" }, punkte, ziel), Action::None);
            }
        }
        if !self.feature("entlassung") { return; } // roh
        if self.mensch.vorstand >= KRISE_UNTER || self.seit_antritt_verbessert() || (self.krise.gehalten && self.krise.saison == season) || self.ultimatum.is_some() || self.abs() < self.mgr_since + 45 || self.abs() < self.ruhe_bis { return; }
        self.krise = Krise { saison: season, gehalten: true, plan: None, umfeld: std::mem::take(&mut self.krise.umfeld) };
        let opts = vec![(crate::id("plan").to_string(), crate::tf!("kr2.opt.plan", PLAN_PUNKTE, PLAN_SPIELE)), (crate::id("rueckhalt").to_string(), t("kr2.opt.rueckhalt").to_string()), (crate::id("fehler").to_string(), t("kr2.opt.fehler").to_string())];
        let (rang, ziel) = (self.world.rank_of(self.own), self.club().goal_pos);
        self.msg(5, t("meldung.absender.praesident"), t("kr2.titel"), &crate::tf!("kr2.text", rang, ziel), Action::Wahl { art: crate::id("krise").into(), bezug: vec![], optionen: opts });
        let cn = self.club().name.clone();
        self.news(&crate::tf!("kr2.news", cn), t("kr2.news_text"));
    }
    /// The running plan of the crisis meeting: points so far, points promised, matches left.
    pub fn krisenplan(&self) -> Option<(i32, i32, usize)> {
        let (start, ziel) = self.krise.plan?;
        let seit = self.spiele_seit(start, true);
        Some((punkte(&seit[..seit.len().min(PLAN_SPIELE)]), ziel, PLAN_SPIELE.saturating_sub(seit.len())))
    }
    pub fn krise_antwort(&mut self, key: &str) -> String {
        match key {
            "plan" => { self.krise.plan = Some((self.results.len(), PLAN_PUNKTE)); self.klima(0.0, 0.0, 3.0, t("kr2.plan")); crate::tf!("kr2.a_plan", PLAN_PUNKTE, PLAN_SPIELE) }
            "rueckhalt" => {
                let chance = (self.mgr_rep / 100.0 * 0.8 + 0.1).clamp(0.1, 0.85);
                if zufall(&[crate::id("rueckhalt"), &self.abs().to_string()]) < chance { self.klima(0.0, 1.0, 5.0, t("kr2.opt.rueckhalt")); t("kr2.a_rueckhalt_ja").into() }
                else { self.klima(0.0, -3.0, -5.0, t("kr2.opt.rueckhalt")); t("kr2.a_rueckhalt_nein").into() }
            }
            _ => { self.klima(1.0, 2.0, 2.0, t("kr2.opt.fehler")); t("kr2.a_fehler").into() }
        }
    }
    /// When the board sets an ultimatum, the papers name possible successors (free coaches of the coaches' bank).
    pub fn nachfolger_geruechte(&mut self) {
        let rep = self.club().rep;
        let mut namen: Vec<String> = self.world.trainer_pool.iter().map(|tr| tr.name.clone()).collect();
        if namen.is_empty() { return; }
        let s = (zufall(&[crate::id("nachfolger"), &self.abs().to_string()]) * namen.len() as f32) as usize % namen.len();
        namen.rotate_left(s);
        namen.truncate(2);
        let cn = self.club().name.clone();
        let _ = rep;
        self.news(&crate::tf!("kr2.nachfolger", cn), &crate::tf!("kr2.nachfolger_text", crate::sammeln::aufzaehlung(&namen.iter().map(String::as_str).collect::<Vec<_>>())));
    }
    /// The story of a change of club: farewell from the old, the first days, the contracts on the desk.
    pub fn wechsel_geschichte(&mut self, alt: usize, war_entlassen: bool) {
        let (an, nn, coach) = (self.world.clubs[alt].name.clone(), self.club().name.clone(), self.coach.clone());
        if !war_entlassen {
            self.news(&crate::tf!("kr2.abschied", coach.clone(), an.clone()), &crate::tf!("kr2.abschied_text", an.clone(), nn.clone()));
            self.msg(4, t("gw.von.fans"), &crate::tf!("kr2.abschied_fans_titel", an.clone()), &crate::tf!("kr2.abschied_fans", an), Action::None);
        }
        let op = self.co_opinion();
        let co = self.co_name.clone();
        self.msg(1, &co, t("kr2.erste_tage"), &op, Action::None);
        let n = self.squad().iter().filter(|&&p| self.world.players[p].contract_end <= self.world.season).count();
        if n > 0 { self.msg(2, t("ui.game.transferabteilung"), t("kr2.vertraege_titel"), &crate::tf!("kr2.vertraege", n), Action::None); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn krisensitzung_und_plan() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.mgr_since = 31;
        c.world.day = 131;
        c.mensch.vorstand = 25.0;
        c.krise_pruefen();
        let i = c.inbox.iter().position(|m| matches!(&m.action, Action::Wahl { art, .. } if art == "krise")).expect("crisis meeting");
        c.answer(i, true, 0);
        assert!(c.krise.plan.is_some());
        // only league matches count, as the plan says: no friendly, no cup match, nothing from before
        for _ in 0..3 { gewertet(&mut c, 'T', 0, 2); }
        gewertet(&mut c, 'P', 0, 2);
        c.krise_pruefen();
        assert_eq!(c.krisenplan(), Some((0, PLAN_PUNKTE, PLAN_SPIELE)));
        for k in 0..PLAN_SPIELE { c.krise_pruefen(); assert_eq!(c.krisenplan().unwrap().2, PLAN_SPIELE - k); gewertet(&mut c, 'L', 1, 0); }
        let v = c.mensch.vorstand;
        c.krise_pruefen();
        assert!(c.krise.plan.is_none() && c.mensch.vorstand > v, "plan met");
        c.krise_pruefen();
        assert_eq!(c.inbox.iter().filter(|m| matches!(&m.action, Action::Wahl { art, .. } if art == "krise")).count(), 1, "once a season");
    }
    #[test]
    fn rueckgaengig_stellt_genau_her() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let vorher = serde_json::to_string(&c).unwrap();
        c.undo_merken();
        for _ in 0..1 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } c.end_day().unwrap(); }
        assert!(c.rueckgaengig());
        assert_eq!(serde_json::to_string(&c).unwrap(), vorher, "the state is exactly the one before");
        assert!(!c.rueckgaengig(), "one step back only");
    }
    /// A result from FL27 or entered by hand is taken back to right before the match, not to the day before (kuka205
    /// 26.12.): the league, a cup tie with its next draw, the press; the same FL27 result can be booked again.
    #[test]
    fn gebuchtes_spiel_zuruecknehmen() {
        use crate::{fl27::{doc, Spieler, Stand, BALLTOUCH, GOAL}, game::Wo, pages::KoOffen};
        let w = crate::world::testwelt(7);
        // a club with a single knock-out tie ahead, both sides with squads (no amateurs)
        let voll = |k: usize| w.clubs.get(k).is_some_and(|c| c.squad.len() > 14);
        let (ci, i, own) = w.cups.iter().enumerate().find_map(|(ci, k)| k.fx.iter().enumerate().find(|(i, x)| k.kind == 0 && x.f.hg < 0 && voll(x.f.h) && voll(x.f.a) && w.ko_offen(ci, *i, 1, 1)).map(|(i, x)| (ci, i, x.f.h))).unwrap();
        let mut c = Career::new(w, own, "Test");
        c.save_name = format!("undo-test-{}", std::process::id());
        let bild = |c: &Career| serde_json::to_string(c).unwrap();
        let zurueck = |c: &mut Career, vorher: &str, was: &str| {
            assert!(c.today_match().is_none() && c.press.is_some() && c.undo_vor_spiel(), "{was}: booked, questions open, the button is there");
            assert!(c.rueckgaengig() && bild(c) == vorher, "{was}: right before the match");
            assert!(!c.undo_vor_spiel(), "{was}: nothing left to undo");
        };
        // as the window does it: Undo holds the day before when the match day comes
        c.undo_merken();
        c.end_day().unwrap();
        let heute = c.world.day;
        for pokal in [false, true] {
            if pokal {
                // ours is the last tie of the round: the next one is drawn with the result
                let stage = c.world.cups[ci].fx[i].stage;
                for (k, x) in c.world.cups[ci].fx.iter_mut().enumerate().filter(|(_, x)| x.stage == stage) { if k == i { x.f.day = heute; } else if x.f.hg < 0 { (x.f.hg, x.f.ag) = (1, 0); } }
            } else {
                let l = c.league();
                c.world.leagues[l].fixtures.iter_mut().find(|f| f.hg < 0 && (f.h == own || f.a == own)).unwrap().day = heute;
            }
            let (wo, k) = c.today_match().unwrap();
            assert_eq!(matches!(wo, Wo::Pokal(x) if x == ci), pokal);
            assert!(!c.undo_vor_spiel());
            let (f, runden) = (c.fixture((wo, k)), c.world.cups[ci].fx.len());
            let vorher = bild(&c);
            // by hand; a level cup tie goes on by the answer who won
            let res = c.hand_ergebnis((1, 1));
            assert!(c.eigenes_buchen(KoOffen::Hand(res), pokal.then_some((true, true))).1.is_ok());
            assert_eq!(c.world.cups[ci].fx.len() > runden, pokal, "the next round is drawn");
            zurueck(&mut c, &vorher, "by hand");
            // from FL27, twice the same match
            let seite = |k: usize| vec![Spieler { platz: 9, pid: c.world.players[c.world.clubs[k].squad[9]].id, w: vec![(BALLTOUCH, [9; 9]), (GOAL, [0, (k == f.h) as u32, 0, 0, 0, 0, 0, 0, 0])] }];
            let st = Stand { s: [seite(f.h), seite(f.a)] };
            let d = doc(&st, "undo".into(), c.world.clubs[f.h].id, c.world.clubs[f.a].id, &Default::default(), None);
            for _ in 0..2 {
                let (_, r) = c.eigenes_buchen(KoOffen::Doc(Box::new(d.clone())), None);
                assert!(r.is_ok(), "{r:?}");
                assert_eq!(c.last_result.as_ref().map(|r| (r.hg, r.ag)), Some((1, 0)));
                zurueck(&mut c, &vorher, "from FL27");
            }
            // played, so the cup tie is next
            let r = c.prepare_match(None);
            c.apply_own_match(r);
            c.press = None;
        }
        let _ = std::fs::remove_dir_all(c.karriere_dir());
        for e in ["json", "info"] { let _ = std::fs::remove_file(c.save_path().with_extension(e)); }
    }
    /// FL27's database was written after the match: Undo makes the next look notice the difference, so it is written again.
    #[test]
    fn rueckgaengig_schreibt_die_datenbank_neu() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.save_name = format!("undo-db-test-{}", std::process::id());
        c.fl27_welt = "x".into();
        let jetzt = std::time::Instant::now();
        c.db_beobachten(jetzt);
        c.db_unruhe = None; // written
        c.undo_merken();
        c.world.players[0].no = 98;
        c.db_beobachten(jetzt);
        assert!(c.db_unruhe.take().is_some(), "written with the new value");
        assert!(c.rueckgaengig());
        c.db_beobachten(jetzt);
        assert!(c.db_unruhe.is_some(), "the old value goes back into the database");
        for e in ["json", "info"] { let _ = std::fs::remove_file(c.save_path().with_extension(e)); }
    }
}
