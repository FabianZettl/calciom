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

    /// The setting "AI transfers" (ki_transfers): may `p` not leave AI club `von` for another AI club at all? Level 1 keeps
    /// the eleven strongest (equal ones count as well) even when listed, by clause or on loan, level 2 keeps everyone.
    pub fn ki_sperre(&self, p: usize, von: usize) -> bool {
        let pl = &self.world.players[p];
        von != self.own && match self.ki_transfers { 0 => false, 1 => self.world.clubs[von].squad.iter().filter(|&&q| q != p && self.world.players[q].ovr > pl.ovr).count() < 11, _ => true }
    }

    /// Realistic moves (Fabian 23.11.: nobody goes from Barça to Real because there is a gap): no deals between rivals,
    /// no starter leaves a clearly bigger club for a smaller one, starters only rarely at all (one throw per player and week).
    fn realismus_verstoss(&self, p: usize, von: usize, nach: usize) -> Option<&'static str> {
        let pl = &self.world.players[p];
        let (cv, cn) = (&self.world.clubs[von], &self.world.clubs[nach]);
        let rang = self.rang_im_kader(von, p);
        // a top-5 player never goes to a clearly weaker club of the same league
        if cv.league == cn.league && cv.rep > cn.rep + 5.0 && rang.is_some_and(|r| r < 5) { return Some("topstar"); } // roh
        if pl.listed { return None; }
        let r = |k: &str| crate::regeln::f("transfers", &format!("realismus.{k}")); // roh
        if crate::game::is_derby(&cv.name, &cn.name).is_some() { return Some("derby"); } // roh
        if cv.league == cn.league && cv.rep >= r("spitze_ab") && cn.rep >= r("spitze_ab") { return Some("spitze"); } // roh
        if !rang.is_some_and(|r| r < 11) { return None; }
        if pl.age < 30 && cv.rep > cn.rep + r("abstieg_ruf") { return Some("abstieg"); } // roh
        if crate::mensch::zufall(&["stammwechsel", &pl.id.to_string(), &(self.abs() / 7).to_string()]) > r("stamm_chance") { return Some("stamm"); } // roh
        None
    }

    /// A new purchase between two AI clubs, the one check of all three markets (kimarkt.rs, transferki.rs, market_round).
    /// An agreed deal is completed with ki_wechsel_verstoss: the weekly throw for starters counts once, when talks begin.
    pub fn ki_kauf_verstoss(&self, p: usize, von: usize, nach: usize, fee: f64) -> Option<&'static str> {
        if self.ki_sperre(p, von) { return Some("einstellung"); } // roh
        self.realismus_verstoss(p, von, nach).or_else(|| self.ki_wechsel_verstoss(p, Some(von), nach, fee, false))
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

    /// AI-to-AI moves up to `bis` (day of the first season), counted from outside, day by day.
    #[derive(Default, Debug)]
    struct Markt { kaeufe: u32, leihen: u32, optionen: u32, stamm: u32, stamm_leihe: u32, abstieg: u32, beispiele: Vec<String> }
    fn staerkere(c: &Career, k: usize, p: usize) -> usize { c.world.clubs[k].squad.iter().filter(|&&q| q != p && c.world.players[q].ovr > c.world.players[p].ovr).count() }
    fn markt_laufen(c: &mut Career, bis: u32) -> Markt {
        let mut m = Markt::default();
        let saison = c.world.season;
        // a starter or not is asked when the talks begin, which can be weeks before the move
        let mut beginn: std::collections::HashMap<usize, bool> = Default::default();
        while c.world.season == saison && c.world.day < bis {
            let vorher: Vec<(i32, bool, Option<usize>, bool, bool)> = (0..c.world.players.len()).map(|p| { let pl = &c.world.players[p]; (pl.team, pl.listed, pl.leihe.as_ref().map(|l| l.von), pl.team >= 0 && c.rang_im_kader(pl.team as usize, p).is_some_and(|r| r < 11), pl.team >= 0 && staerkere(c, pl.team as usize, p) < 11) }).collect();
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.ultimatum = None; c.fired = false; c.press = None;
            if c.end_day().is_err() { break; }
            let abgemacht = beginn.clone();
            beginn.retain(|p, _| c.anbahnung.iter().any(|a| a.p == *p));
            for a in &c.anbahnung { beginn.entry(a.p).or_insert(vorher[a.p].3); }
            for (p, &(von, gelistet, leihe, elf, stamm)) in vorher.iter().enumerate() {
                let pl = &c.world.players[p];
                if von < 0 || pl.team < 0 || von == c.own as i32 || pl.team == c.own as i32 { continue; }
                let (v, n) = (von as usize, pl.team as usize);
                if v == n { m.optionen += (leihe.is_some_and(|l| l != c.own) && pl.leihe.is_none()) as u32; continue; }
                // loans that end, first and second team, and the refill at the season's change are no market moves
                if leihe.is_some() || c.world.season != saison || c.world.erste_von(v) == Some(n) || c.world.erste_von(n) == Some(v) { continue; }
                let stamm = stamm && staerkere(c, v, p) < 11;
                if pl.leihe.is_some() { m.leihen += 1; m.stamm_leihe += stamm as u32; continue; }
                m.kaeufe += 1; m.stamm += stamm as u32;
                // the review may have listed him this very day, before he was sold
                let gelistet = gelistet || c.liste_ab.iter().any(|a| a.p == p && a.verein == v && a.tag + 1 >= c.abs()) || c.status_von(p).is_some_and(|x| x.verein == v && x.status == crate::kimarkt::Status::Transferliste);
                let elf = abgemacht.get(&p).copied().unwrap_or(elf);
                if stamm && elf && !gelistet && pl.age < 30 && c.world.clubs[v].rep > c.world.clubs[n].rep + 15.0 {
                    m.abstieg += 1;
                    m.beispiele.push(format!("day {} {} ({:.0}) {} -> {}", c.world.day, pl.name, pl.ovr, c.world.clubs[v].name, c.world.clubs[n].name));
                }
            }
        }
        m
    }
    /// luismás 22.12.: Aston Villa sold two starters to the second division in January. No unlisted starter under 30
    /// goes to a clearly smaller club, whichever of the three markets the buyer uses.
    #[test]
    fn stammspieler_nicht_zum_kleinen_verein() {
        let mut c = karriere();
        let m = markt_laufen(&mut c, 184);
        eprintln!("{m:#?}");
        assert_eq!(m.abstieg, 0, "{:#?}", m.beispiele);
        assert!(m.kaeufe > 300, "the market stays alive: {m:?}");
    }

    /// "Starters protected": over a whole season no starter moves between AI clubs, not from the list, by clause or on loan.
    #[test]
    fn ki_transfers_stammspieler_geschuetzt() {
        let mut c = karriere();
        c.ki_transfers = 1;
        let m = markt_laufen(&mut c, crate::date::SEASON_DAYS);
        eprintln!("{m:?}");
        assert_eq!((m.stamm, m.stamm_leihe), (0, 0), "{m:?}");
        assert!(m.kaeufe > 300 && m.leihen > 50, "the others still move: {m:?}");
    }
    /// "Off": no purchase, clause, option or new loan between AI clubs in a season; the squads stay playable, clubs
    /// still ask for our players, and a save from before the setting loads as normal.
    #[test]
    fn ki_transfers_aus() {
        let mut c = karriere();
        c.ki_transfers = 2;
        for p in c.squad() { if c.verkauf_gesperrt(p).is_none() { c.world.players[p].listed = true; } }
        let season = c.world.season;
        let mut m = markt_laufen(&mut c, 32);
        assert!(c.inbox.iter().any(|x| matches!(x.action, Action::TransferOffer { .. })), "offers for our players still come");
        let rest = markt_laufen(&mut c, crate::date::SEASON_DAYS);
        m.kaeufe += rest.kaeufe; m.leihen += rest.leihen; m.optionen += rest.optionen;
        assert_eq!((m.kaeufe, m.leihen, m.optionen), (0, 0, 0), "{m:?} {rest:?}");
        assert_eq!(c.world.season, season + 1);
        for k in (0..c.world.clubs.len()).filter(|&k| k != c.own && c.world.erste_von(k).is_none()) {
            assert!(c.profis(k) >= 21 && torhueter(&c, k) >= 2, "{} has {} pros", c.world.clubs[k].name, c.profis(k));
        }
        let mut alt = serde_json::to_value(&c).unwrap();
        assert_eq!(serde_json::from_value::<Career>(alt.clone()).unwrap().ki_transfers, 2);
        alt.as_object_mut().unwrap().remove("ki_transfers").unwrap();
        assert_eq!(serde_json::from_value::<Career>(alt).unwrap().ki_transfers, 0);
    }
}
