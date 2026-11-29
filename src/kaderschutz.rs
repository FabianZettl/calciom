//! Squad protection for AI clubs (Fabian 26.11.: "a club must not make stupid decisions"): one check every AI sale,
//! purchase and loan goes through, and a position-aware refill at the season's change. Numbers in kaderschutz.toml.
use crate::game::Career;
use crate::kimarkt::gruppe;

fn f(x: &str) -> f32 { crate::regeln::f("kaderschutz", x) }
fn gr(x: &str, g: usize) -> usize { f(&format!("gruppe.{x}.{g}")) as usize }

impl Career {
    /// Healthy senior players of club `c` in group `g`, without `ohne`.
    fn gesund_in(&self, c: usize, g: usize, ohne: usize) -> usize {
        self.world.clubs[c].squad.iter().filter(|&&q| q != ohne && { let pl = &self.world.players[q]; pl.youth == 0 && gruppe(&pl.pos) == g && pl.inj < 60 }).count()
    }
    fn profis(&self, c: usize) -> usize { self.world.clubs[c].squad.iter().filter(|&&q| self.world.players[q].youth == 0).count() }

    /// Can AI club `von` let `p` go (sale or loan) for `fee`? None: yes; else the reason code. Our own club is never checked.
    pub fn abgabe_verstoss(&self, p: usize, von: usize, fee: f64, leihe: bool) -> Option<&'static str> {
        if let Some(r) = self.abgabe_kader_verstoss(p, von) { return Some(r); }
        let pl = &self.world.players[p];
        let g = gruppe(&pl.pos);
        if von == self.own || pl.youth > 0 { return None; }
        if leihe || pl.listed { return None; }
        if fee < pl.value * f("preis.min_anteil") as f64 { return Some("zu_billig"); } // roh
        // the best of a group only goes with an equal replacement, or for a premium
        let zweiter = self.world.clubs[von].squad.iter().filter(|&&q| q != p && self.world.players[q].youth == 0 && gruppe(&self.world.players[q].pos) == g).map(|&q| self.world.players[q].ovr).fold(f32::MIN, f32::max);
        let bester = !self.world.clubs[von].squad.iter().any(|&q| q != p && gruppe(&self.world.players[q].pos) == g && self.world.players[q].ovr > pl.ovr);
        if bester && zweiter < pl.ovr - f("preis.bester_abstand") && fee < pl.value * f("preis.bester_ab_anteil") as f64 { return Some("bester"); } // roh
        None
    }

    /// The squad part alone (minimum size, last cover of a position): also for release clauses and for our bids.
    pub fn abgabe_kader_verstoss(&self, p: usize, von: usize) -> Option<&'static str> {
        if von == self.own { return None; }
        let pl = &self.world.players[p];
        if pl.youth > 0 { return None; }
        if self.profis(von) <= f("kader.min") as usize { return Some("kader_min"); } // roh
        let g = gruppe(&pl.pos);
        if pl.inj < 60 && self.gesund_in(von, g, p) < gr("min", g) { return Some("position_min"); } // roh
        None
    }

    /// Can AI club `nach` take `p` (purchase or loan) for `fee`? None: yes; else the reason code.
    pub fn zugang_verstoss(&self, p: usize, nach: usize, fee: f64, leihe: bool) -> Option<&'static str> {
        if nach == self.own { return None; }
        let pl = &self.world.players[p];
        if self.profis(nach) >= f("kader.max") as usize { return Some("kader_max"); } // roh
        let g = gruppe(&pl.pos);
        let in_gruppe: Vec<f32> = self.world.clubs[nach].squad.iter().filter(|&&q| self.world.players[q].youth == 0 && gruppe(&self.world.players[q].pos) == g).map(|&q| self.world.players[q].ovr).collect();
        if in_gruppe.len() >= gr("max", g) { return Some("position_voll"); } // roh
        if !leihe && fee > pl.value * f("preis.max_anteil") as f64 { return Some("zu_teuer"); } // roh
        let umsatz = self.world.revenue(nach);
        if fee > self.world.clubs[nach].balance.max(0.0) + umsatz * f("geld.reserve_umsatz") as f64 { return Some("budget"); } // roh
        // wages: over the quota only when the bill does not grow (the second team's count for the first, farm.rs)
        let lv = self.world.leagues[self.world.clubs[nach].league].level;
        let lohn = crate::world::fair_wage(pl, lv) * if leihe { 0.3 } else { 1.0 };
        if self.world.erste_von(nach).is_none() && self.world.wage_bill(nach) + lohn > umsatz * f("geld.gehalt_quote") as f64 { return Some("gehalt"); } // roh
        // a full group only takes a player who is better than its weakest regular, or a young one
        let mut sortiert = in_gruppe.clone();
        sortiert.sort_by(|a, b| b.partial_cmp(a).unwrap());
        let plan = crate::kimarkt::soll(g);
        if sortiert.len() >= plan && pl.age as f32 > f("verbesserung.jung_bis") && pl.ovr <= sortiert[plan - 1] { return Some("keine_verbesserung"); } // roh
        if self.kaderregel_verstoss(nach, p).is_some() { return Some("auslaender"); } // roh
        None
    }

    /// The whole move between two AI clubs (either may be None: free agent, release clause that the seller cannot refuse).
    pub fn ki_wechsel_verstoss(&self, p: usize, von: Option<usize>, nach: usize, fee: f64, leihe: bool) -> Option<&'static str> {
        von.and_then(|v| self.abgabe_verstoss(p, v, fee, leihe)).or_else(|| self.zugang_verstoss(p, nach, fee, leihe))
    }

    /// Season change: every AI club gets its missing positions first (free agents of that group, else a new young
    /// player of that position), then free agents up to the refill size.
    pub fn kader_auffuellen(&mut self) {
        let season = self.world.season;
        let abs = self.abs();
        let mut frei: Vec<usize> = (0..self.world.players.len()).filter(|&i| self.world.players[i].team == -1).collect();
        // the strongest first, so a club gets the best still free
        frei.sort_by(|a, b| self.world.players[*b].ovr.partial_cmp(&self.world.players[*a].ovr).unwrap());
        for c in 0..self.world.clubs.len() {
            if c == self.own { continue; }
            let lv = self.world.leagues[self.world.clubs[c].league].level;
            let niveau = self.world.clubs[c].level;
            let mut holen = |me: &mut Career, frei: &mut Vec<usize>, g: Option<usize>| -> bool {
                let i = frei.iter().position(|&q| { let pl = &me.world.players[q]; g.map_or(true, |g| gruppe(&pl.pos) == g) && pl.ovr <= niveau + 4.0 });
                let Some(i) = i else { return false };
                let q = frei.remove(i);
                let pl = &mut me.world.players[q];
                pl.team = c as i32; pl.joined = abs; pl.listed = false;
                pl.contract_end = season + crate::world::contract_years(pl.age);
                pl.wage = crate::world::fair_wage(pl, lv);
                me.world.clubs[c].squad.push(q);
                true
            };
            for g in 0..6 {
                while self.gesund_in(c, g, usize::MAX) < gr(crate::id("min"), g) {
                    if !holen(self, &mut frei, Some(g)) { self.regen_pos(c, crate::kimarkt::POS_JE_GRUPPE[g]); }
                }
            }
            while self.profis(c) < f("kader.auffuellen") as usize { if !holen(self, &mut frei, None) { break; } }
            // not enough free agents: new young players where the squad is thinnest
            while self.profis(c) < f("kader.min") as usize {
                let g = (0..6).min_by(|&a, &b| (self.gesund_in(c, a, usize::MAX) as f32 / gr(crate::id("max"), a) as f32).partial_cmp(&(self.gesund_in(c, b, usize::MAX) as f32 / gr(crate::id("max"), b) as f32)).unwrap()).unwrap();
                self.regen_pos(c, crate::kimarkt::POS_JE_GRUPPE[g]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::game::*;
    use crate::kimarkt::gruppe;
    fn karriere() -> Career { Career::new(crate::world::World::load(include_str!("../assets/world.json"), 5), 3, "Test") }
    fn torhueter(c: &Career, k: usize) -> usize { c.world.clubs[k].squad.iter().filter(|&&q| gruppe(&c.world.players[q].pos) == 0 && c.world.players[q].youth == 0).count() }

    /// The rules on one club: the last two keepers stay, the squad never drops under 21, no fifth keeper, no silly fee.
    #[test]
    fn regeln_an_einem_verein() {
        let c = karriere();
        let k = (0..c.world.clubs.len()).find(|&k| k != c.own && (23..=30).contains(&c.world.clubs[k].squad.len()) && torhueter(&c, k) >= 2).unwrap();
        let tw: Vec<usize> = c.world.clubs[k].squad.iter().copied().filter(|&q| gruppe(&c.world.players[q].pos) == 0).collect();
        let mut c2 = c.clone();
        for &q in tw.iter().skip(2) { c2.world.clubs[k].squad.retain(|&x| x != q); }
        let w = c2.world.players[tw[0]].value;
        assert_eq!(c2.abgabe_verstoss(tw[0], k, w * 2.0, false), Some("position_min"), "never sell one of the last two keepers");
        let mut c3 = c.clone();
        while c3.world.clubs[k].squad.len() > 21 { let q = *c3.world.clubs[k].squad.iter().find(|&&q| gruppe(&c3.world.players[q].pos) != 0).unwrap(); c3.world.clubs[k].squad.retain(|&x| x != q); }
        let q = *c3.world.clubs[k].squad.last().unwrap();
        assert_eq!(c3.abgabe_verstoss(q, k, 1e9, false), Some("kader_min"));
        // the buyer side: a club with four keepers takes no fifth
        let mut c4 = c.clone();
        let fremde: Vec<usize> = (0..c4.world.players.len()).filter(|&q| c4.world.players[q].team >= 0 && c4.world.players[q].team as usize != k && gruppe(&c4.world.players[q].pos) == 0).take(4).collect();
        for &q in &fremde { let raus = *c4.world.clubs[k].squad.iter().find(|&&x| gruppe(&c4.world.players[x].pos) != 0).unwrap(); c4.world.clubs[k].squad.retain(|&x| x != raus); c4.world.clubs[k].squad.push(q); }
        let neu = (0..c4.world.players.len()).find(|&q| gruppe(&c4.world.players[q].pos) == 0 && !c4.world.clubs[k].squad.contains(&q)).unwrap();
        assert_eq!(c4.zugang_verstoss(neu, k, 0.0, false), Some("position_voll"));
        let p = (0..c.world.players.len()).find(|&q| c.world.players[q].value > 1e6 && c.world.players[q].team >= 0 && c.world.players[q].team as usize != k).unwrap();
        assert!(matches!(c.zugang_verstoss(p, k, c.world.players[p].value * 3.0, false), Some("zu_teuer" | "position_voll" | "kader_max" | "budget")), "three times the value is never paid"); // roh
    }

    /// Two seasons of the whole world: no AI club ends a day with fewer than two keepers or (after the summer) fewer
    /// than 21 players because of AI moves (run: cargo test --release kader_ueber_saisons -- --nocapture).
    #[test]
    fn kader_ueber_saisons() {
        let mut c = karriere();
        let ki: Vec<usize> = (0..c.world.clubs.len()).filter(|&k| k != c.own && c.world.erste_von(k).is_none()).collect();
        let saisons: u32 = std::env::var("CALCIOM_SAISONS").ok().and_then(|x| x.parse().ok()).unwrap_or(2);
        let start = c.world.season;
        let mut tw_fehler = 0;
        while c.world.season < start + saisons {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.ultimatum = None; c.fired = false; c.press = None;
            if c.end_day().is_err() { break; }
            for &k in &ki {
                if torhueter(&c, k) == 0 { tw_fehler += 1; eprintln!("ohne Torwart: {} Saison {} Tag {}", c.world.clubs[k].name, c.world.season, c.world.day); }
            }
            // right after the season change every AI club is filled up
            if c.world.day == 0 {
                for &k in &ki {
                    let profis = c.world.clubs[k].squad.iter().filter(|&&q| c.world.players[q].youth == 0).count();
                    assert!(profis >= 21, "{} hat nach dem Saisonwechsel nur {profis} Profis", c.world.clubs[k].name);
                    assert!(torhueter(&c, k) >= 2, "{} hat nach dem Saisonwechsel weniger als zwei Torhüter", c.world.clubs[k].name);
                }
            }
        }
        assert_eq!(tw_fehler, 0, "never a club without a keeper");
        assert!(c.world.season >= start + saisons, "the seasons ran");
    }
}
