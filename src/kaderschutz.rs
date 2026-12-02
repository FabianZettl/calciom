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

    /// When we ask to buy (Fabian 29.11.: too many players unsellable): only a squad that would really break says no
    /// outright, fewer than `kader.min_hart` seniors or no healthy player left in his group; the softer limits only
    /// raise the price (transfer.rs verkaufsbereitschaft).
    pub fn abgabe_hart(&self, p: usize, von: usize) -> Option<&'static str> {
        if von == self.own || self.world.players[p].youth > 0 { return None; }
        if self.profis(von) <= f("kader.min_hart") as usize { return Some("kader_min"); } // roh
        let g = gruppe(&self.world.players[p].pos);
        if self.world.players[p].inj < 60 && self.gesund_in(von, g, p) + 1 < gr("min", g) { return Some("position_min"); } // roh
        None
    }
    /// Arrivals of club `c` since the latest window opened, and how many of them on loan: the logged moves (World::wechsel)
    /// with free moves and free agents, plus today's, which the log only books at the day's end. Returns from a loan and
    /// moves between a first and its second team are none.
    pub fn zugaenge_fenster(&self, c: usize) -> (usize, usize) {
        // the summer window opens on 1 July of the season before (day 334) and runs into the new season's August
        let start = if self.world.day <= 30 && self.world.season > 0 { crate::game::abs_day(self.world.season - 1, 334) } else { self.world.letztes_fenster() };
        let haus = [self.world.erste_von(c), self.world.zweite_von(c)];
        let eigenes = |von: i32| von >= 0 && haus.contains(&Some(von as usize));
        let (mut zu, mut leihen, heute) = (0, 0, self.abs());
        for w in self.world.wechsel.iter().rev().take_while(|w| w.abs >= start) {
            if w.nach == c as i32 && w.art != 2 && !eigenes(w.von) { zu += 1; if w.art == 1 { leihen += 1; } }
        }
        for &q in &self.world.clubs[c].squad {
            if self.world.players[q].joined == heute && self.world.team_stand.get(q).is_some_and(|&t| t != c as i32 && t != -2 && !eigenes(t)) { zu += 1; if self.world.players[q].leihe.is_some() { leihen += 1; } }
        }
        (zu, leihen)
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
        if self.world.erste_von(nach).is_none() && self.world.wage_bill(nach) + lohn > umsatz * self.gehaltsquote_ki(nach) || !self.deckel_haelt(nach, lohn, 0.0) { return Some("gehalt"); } // roh
        // a full group only takes a player who is better than its weakest regular, or a young one
        let mut sortiert = in_gruppe.clone();
        sortiert.sort_by(|a, b| b.partial_cmp(a).unwrap());
        let plan = crate::kimarkt::soll(g);
        if sortiert.len() >= plan && pl.age as f32 > f("verbesserung.jung_bis") && pl.ovr <= sortiert[plan - 1] { return Some("keine_verbesserung"); } // roh
        if self.kaderregel_verstoss(nach, p).is_some() { return Some("auslaender"); } // roh
        if self.gesund_in(nach, g, usize::MAX) >= gr(crate::id("min"), g) && self.liste_voll(nach, p) { return Some("liste_voll"); } // roh
        self.fenster_voll(p, nach, leihe)
    }
    /// How many players a club may bring in this window, and how many on loan (kaderschutz.toml [fenster]): by its size in
    /// the league (0 big, 1 middle, 2 small; by reputation, the strength of the squad would grow with every loan) and its tier; smaller clubs and lower leagues turn over more and loan more.
    pub fn fenster_deckel(&self, c: usize) -> (usize, usize) {
        let l = &self.world.leagues[self.world.clubs[c].league];
        let besser = l.teams.iter().filter(|&&t| self.world.clubs[t].rep > self.world.clubs[c].rep).count() as f32 / l.teams.len().max(1) as f32;
        let groesse = if besser < f("fenster.gross_bis") { 0 } else if besser < f("fenster.mitte_bis") { 1 } else { 2 };
        let zeit = if (153..=183).contains(&self.world.day) { "winter" } else { "sommer" }; // roh
        let liga = if l.stufe >= 2 { "unten" } else { "oben" }; // roh
        let w = |x: &str| f(&format!("fenster.{x}_{zeit}_{liga}.{groesse}")) as usize; // roh
        (w("zugaenge"), w("leihen")) // roh
    }
    /// The cap per window (Fabian 30.11.: realistic, but no squad runs thin). A gap is always filled: a squad under
    /// `kader.min` seniors or a group under its healthy minimum takes a player beyond the cap, a loan only up to
    /// `leihen_not` more.
    pub fn fenster_voll(&self, p: usize, nach: usize, leihe: bool) -> Option<&'static str> {
        let g = gruppe(&self.world.players[p].pos);
        let not = self.profis(nach) < f("kader.min") as usize || self.gesund_in(nach, g, usize::MAX) < gr(crate::id("min"), g);
        let (zu, leihen) = self.zugaenge_fenster(nach);
        let (max_zu, max_leihen) = self.fenster_deckel(nach);
        if leihe && leihen >= max_leihen + if not { f("fenster.leihen_not") as usize } else { 0 } { return Some("leihen_voll"); } // roh
        if !not && zu >= max_zu { return Some("zugaenge_voll"); } // roh
        None
    }

    /// The whole move between two AI clubs (either may be None: free agent, release clause that the seller cannot refuse).
    pub fn ki_wechsel_verstoss(&self, p: usize, von: Option<usize>, nach: usize, fee: f64, leihe: bool) -> Option<&'static str> {
        von.and_then(|v| self.abgabe_verstoss(p, v, fee, leihe)).or_else(|| self.zugang_verstoss(p, nach, fee, leihe))
    }

    /// A club of a world added later (nachtragen.rs) whose squad lost players the career already had: new young
    /// players for the missing positions and up to the minimum, nothing taken from the other clubs.
    pub fn kader_regens(&mut self, c: usize) {
        for g in 0..6 { while self.gesund_in(c, g, usize::MAX) < gr(crate::id("min"), g) { self.regen_pos(c, crate::kimarkt::POS_JE_GRUPPE[g]); } }
        while self.profis(c) < f("kader.min") as usize {
            let g = (0..6).min_by(|&a, &b| (self.gesund_in(c, a, usize::MAX) as f32 / gr(crate::id("max"), a) as f32).partial_cmp(&(self.gesund_in(c, b, usize::MAX) as f32 / gr(crate::id("max"), b) as f32)).unwrap()).unwrap();
            self.regen_pos(c, crate::kimarkt::POS_JE_GRUPPE[g]);
        }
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
        let mut meiste = (0, 0, String::new());
        let (mut zu_viel, mut leih_zu_viel, mut vereinstage) = (0u32, 0u32, 0u32);
        // the cap of the window: promotion at the season's change may lower it in the middle of the summer
        let mut deckel = vec![(0usize, 0usize); c.world.clubs.len()];
        let mut gefuellt = vec![0usize; c.world.clubs.len()];
        while c.world.season < start + saisons {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.ultimatum = None; c.fired = false; c.press = None;
            if c.end_day().is_err() { break; }
            for &k in &ki {
                let ((zu, leihen), jetzt) = (c.zugaenge_fenster(k), c.fenster_deckel(k));
                if [153, 334].contains(&c.world.day) { deckel[k] = (0, 0); }
                deckel[k] = (deckel[k].0.max(jetzt.0), deckel[k].1.max(jetzt.1));
                let (mz, ml) = deckel[k];
                // the refill at the season's change is no market move: today's free signings on its first day
                if [153, 334].contains(&c.world.day) { gefuellt[k] = 0; }
                if c.world.day == 0 && c.world.season > start { gefuellt[k] = c.world.clubs[k].squad.iter().filter(|&&q| c.world.players[q].joined == c.abs() && c.world.players[q].leihe.is_none() && !c.world.abloese.contains_key(&q)).count(); }
                let zu = zu.saturating_sub(gefuellt[k]);
                let im_fenster = c.world.day <= 30 || (153..=183).contains(&c.world.day) || c.world.day >= 334;
                if im_fenster && zu > meiste.0 { meiste.0 = zu; meiste.2 = c.world.clubs[k].name.clone(); }
                if im_fenster { meiste.1 = meiste.1.max(leihen); if zu > mz { zu_viel += 1; let voll = c.world.clubs[k].squad.iter().filter(|&&q| c.world.players[q].youth == 0).count(); eprintln!("over: {} day {} {zu} of {mz}, squad {voll}, refilled {}", c.world.clubs[k].name, c.world.day, gefuellt[k]); } leih_zu_viel += (leihen > ml + super::f("fenster.leihen_not") as usize) as u32; vereinstage += 1; }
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
        // Fabian 29./30.11.: no club with 19 arrivals and 14 loans in one window. Loans never pass the cap with its
        // reserve, the market's arrivals pass theirs only for a gap (rarely); the refill is limited by its own size.
        eprintln!("most market arrivals in a window: {} ({}), most loans {}; over the cap {zu_viel} of {vereinstage} club days", meiste.0, meiste.2, meiste.1);
        assert_eq!(leih_zu_viel, 0, "loans within the cap");
        assert!((zu_viel as f32) < vereinstage as f32 * 0.001, "{meiste:?}, {zu_viel} of {vereinstage}");
        assert!(c.world.season >= start + saisons, "the seasons ran");
    }
}
