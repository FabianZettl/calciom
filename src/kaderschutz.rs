//! Squad protection for AI clubs (Fabian 26.11.: "a club must not make stupid decisions"): one check every AI sale,
//! purchase and loan goes through, and a position-aware refill at the season's change. Numbers in kaderschutz.toml.
use crate::game::Career;
use crate::kimarkt::gruppe;

fn f(x: &str) -> f32 { crate::regeln::f("kaderschutz", x) }
/// The limits of a club that are the same for every free agent (Career::vereinsgrenzen): with thousands of them and a thousand
/// clubs the full check of every pair took ten seconds.
pub struct Platz { gruppen: [(bool, f32); 6], lohnniveau: f32, lohn_max: f64, summe: f64, budget: f64, level: f32, jung_bis: f32, alt_ab: f32, ueber: f32, ueber_alt: f32 }
impl Platz {
    /// False: zugang_verstoss surely refuses the free agent. True: it has to be asked.
    pub fn denkbar(&self, pl: &crate::world::Player, g: usize) -> bool {
        let (voll, schwelle) = self.gruppen[g];
        !voll && pl.ovr <= self.level + if pl.age as f32 >= self.alt_ab { self.ueber_alt } else { self.ueber }
            && (pl.age as f32 <= self.jung_bis || pl.ovr > schwelle)
            && { let l = crate::world::fair_wage(pl, self.lohnniveau); l <= self.lohn_max && self.summe + l <= self.budget }
    }
}
fn gr(x: &str, g: usize) -> usize { f(&format!("gruppe.{x}.{g}")) as usize }

impl Career {
    /// Healthy senior players of club `c` in group `g`, without `ohne`.
    fn gesund_in(&self, c: usize, g: usize, ohne: usize) -> usize {
        self.world.clubs[c].squad.iter().filter(|&&q| q != ohne && { let pl = &self.world.players[q]; pl.youth == 0 && gruppe(&pl.pos) == g && pl.inj < 60 }).count()
    }
    fn profis(&self, c: usize) -> usize { self.world.profis(c) }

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
        if von == self.own { None } else { self.kader_verstoss(p, von) }
    }
    /// The same limits for any club, our own included: what our staff may recommend (verleih_ratsam).
    pub fn kader_verstoss(&self, p: usize, von: usize) -> Option<&'static str> {
        let pl = &self.world.players[p];
        if pl.youth > 0 { return None; }
        if self.profis(von) <= f("kader.min") as usize { return Some("kader_min"); } // roh
        let g = gruppe(&pl.pos);
        if pl.inj < 60 && self.gesund_in(von, g, p) < gr("min", g) { return Some("position_min"); } // roh
        None
    }

    /// May our staff recommend a loan for our player `p` (gutgespraech.rs, kaderplanung.rs)? A keeper already up for loan
    /// or sale still counts in the squad: no second one on top of him.
    pub fn verleih_ratsam(&self, p: usize) -> bool {
        let tw_geht = self.world.clubs[self.own].squad.iter().any(|&q| { let pl = &self.world.players[q]; pl.youth == 0 && pl.pos == "GK" && (pl.ps.leihliste || pl.listed) });
        !(tw_geht && self.world.players[p].pos == "GK") && self.kader_verstoss(p, self.own).is_none()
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
        let start = self.world.letztes_fenster();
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
    /// What AI club `c` can spend on one fee: half its cash and a share of its revenue less what it has promised for later, twice that on a shopping spree.
    pub fn ki_budget(&self, c: usize) -> f64 {
        if self.world.amateur(c) { return 0.0; }
        (self.world.clubs[c].balance * f("geld.anteil_kasse") as f64 + self.world.revenue(c) * f("geld.reserve_umsatz") as f64 - self.ki_reserviert(c)).max(0.0) * if self.wg_shopping(c) { 2.0 } else { 1.0 }
    }
    /// Can AI club `nach` pay `p`: within its wage quota and the league's cap, and not far above its best-paid player?
    pub(crate) fn gehalt_passt(&self, p: usize, nach: usize, leihe: bool) -> bool {
        if leihe { return self.leih_lohn_traegt(p, nach) >= crate::transfer::LEIH_ANTEIL; }
        let w = &self.world;
        let lohn = crate::world::fair_wage(&w.players[p], w.lohnniveau(nach));
        let spitze = w.clubs[nach].squad.iter().map(|&q| w.players[q].wage).fold(0.0, f64::max) * crate::regeln::f("transfers", "leihe.lohn_spitze") as f64; // roh
        // a second team has no quota of its own, its wages count for the first (farm.rs)
        (spitze <= 0.0 || lohn <= spitze) && (w.erste_von(nach).is_some() || w.wage_bill(nach) + lohn <= w.revenue(nach) * self.gehaltsquote_ki(nach)) && self.deckel_haelt(nach, lohn, 0.0)
    }
    /// Steps down between leagues (Kai 23.12.: from the first to the sixth tier although better clubs would want him),
    /// measured by the leagues' strength, not their tier: nobody joins a club or league he is far too good for, and
    /// clubs of a clearly better league that he fits come first. Older players and those without a club may drop further.
    pub fn niveau_verstoss(&self, p: usize, nach: usize, fee: f64, leihe: bool) -> Option<&'static str> {
        let w = &self.world;
        let (pl, n) = (&w.players[p], |x: &str| f(&format!("niveau.{x}"))); // roh
        let liga = w.leagues[w.clubs[nach].league].level;
        let heimat = pl.leihe.as_ref().map_or(pl.team, |l| l.von as i32); // a purchase option after a loan
        let plausi = || if leihe { None } else { self.plausi_verstoss(p, usize::try_from(heimat).ok(), nach) };
        let von = (heimat >= 0).then(|| w.clubs[heimat as usize].league);
        if von.is_some_and(|l| w.leagues[l].level - liga <= n("liga_abstand")) { return plausi(); } // roh
        let alt = pl.age as f32 >= n("alt_ab"); // roh
        if pl.ovr > w.clubs[nach].level + n(if alt { "ueber_verein_alt" } else { "ueber_verein" }) || pl.ovr > liga + n("ueber_liga") { return Some("niveau"); } // roh
        let Some(von) = von.filter(|_| !alt) else { return plausi() };
        let (a, b) = (crate::transferki::land(w, von), crate::transferki::land(w, w.clubs[nach].league));
        let besser = (0..w.leagues.len()).filter(|&l| w.leagues[l].level - liga > n("liga_abstand") && !w.leagues[l].beobachten && { let x = crate::transferki::land(w, l); x == a || x == b }) // roh
            .flat_map(|l| &w.leagues[l].teams)
            .any(|&k| k != self.own && k as i32 != heimat && (-n("abnehmer_ueber")..=n("abnehmer_unter")).contains(&(pl.ovr - w.clubs[k].level)) && w.erste_von(k).is_none() && self.zugang_kader_geld(p, k, fee, leihe).is_none()); // roh
        besser.then_some("bessere_vereine").or_else(plausi) // roh
    }
    /// The one plausibility check of every lasting AI move, listed players and leagues of the same strength included: he fits
    /// the new club, or it is about as strong as his old one. Beyond that only older players, reserves, and players of
    /// a relegated club or one in debt step down, and never to a club they are far too good for.
    pub fn plausi_verstoss(&self, p: usize, von: Option<usize>, nach: usize) -> Option<&'static str> {
        let n = |x: &str| f(&format!("plausibel.{x}")); // roh
        let (w, pl) = (&self.world, &self.world.players[p]);
        let ueber = pl.ovr - w.clubs[nach].level;
        // to have no club is a reason to step down as well
        let Some(von) = von else { return (ueber > n("ausnahme_ueber") && self.feature("vereinsprofile")).then_some("unplausibel") }; // roh
        let schritt = w.clubs[von].level - w.clubs[nach].level;
        if ueber <= n("passt") || schritt <= n("schritt") || !self.feature("vereinsprofile") { return None; } // roh
        let rang = self.rang_im_kader(von, p).unwrap_or(0) as f32;
        let ausnahme = ueber <= n("ausnahme_ueber") && (pl.age as f32 >= f("niveau.alt_ab") // roh
            || rang >= n("reservist_rang") || rang >= n("reservist_bank") && pl.benched as f32 >= crate::regeln::f("transfers", "liste.bank") // roh
            || schritt <= n("not_schritt") && (w.clubs[von].balance < 0.0 || w.abgestiegen(von))); // roh
        (!ausnahme).then_some("unplausibel") // roh
    }
    /// Can AI club `nach` take `p` (purchase or loan) for `fee`? None: yes; else the reason code.
    pub fn zugang_verstoss(&self, p: usize, nach: usize, fee: f64, leihe: bool) -> Option<&'static str> {
        self.zugang_kader_geld(p, nach, fee, leihe).or_else(|| if nach == self.own { None } else { self.niveau_verstoss(p, nach, fee, leihe) })
    }
    fn zugang_kader_geld(&self, p: usize, nach: usize, fee: f64, leihe: bool) -> Option<&'static str> {
        if nach == self.own { return None; }
        let pl = &self.world.players[p];
        if self.profis(nach) >= f("kader.max") as usize { return Some("kader_max"); } // roh
        let g = gruppe(&pl.pos);
        let in_gruppe: Vec<f32> = self.world.clubs[nach].squad.iter().filter(|&&q| self.world.players[q].youth == 0 && gruppe(&self.world.players[q].pos) == g).map(|&q| self.world.players[q].ovr).collect();
        if in_gruppe.len() >= gr("max", g) { return Some("position_voll"); } // roh
        if !leihe && fee > pl.value * f("preis.max_anteil") as f64 { return Some("zu_teuer"); } // roh
        if fee > self.ki_budget(nach) { return Some("budget"); } // roh
        if !self.gehalt_passt(p, nach, leihe) { return Some("gehalt"); } // roh
        // a full group only takes a player who is better than its weakest regular, or a young one
        let mut sortiert = in_gruppe.clone();
        sortiert.sort_by(|a, b| b.partial_cmp(a).unwrap());
        let plan = crate::kimarkt::soll(g);
        if sortiert.len() >= plan && pl.age as f32 > f("verbesserung.jung_bis") && pl.ovr <= sortiert[plan - 1] { return Some("keine_verbesserung"); } // roh
        if self.kaderregel_verstoss(nach, p).is_some() { return Some("auslaender"); } // roh
        if self.gesund_in(nach, g, usize::MAX) >= gr(crate::id("min"), g) && self.liste_voll(nach, p) { return Some("liste_voll"); } // roh
        self.fenster_voll(p, nach, leihe)
    }
    /// What the checks above ask of club `c` that is the same for every free agent, worked out once.
    pub fn vereinsgrenzen(&self, c: usize) -> Platz {
        let w = &self.world;
        let gruppen: [(bool, f32); 6] = std::array::from_fn(|g| {
            let mut o: Vec<f32> = w.clubs[c].squad.iter().filter(|&&q| w.players[q].youth == 0 && gruppe(&w.players[q].pos) == g).map(|&q| w.players[q].ovr).collect();
            o.sort_by(|a, b| b.total_cmp(a));
            (self.profis(c) >= f("kader.max") as usize || o.len() >= gr("max", g) || self.fenster_voll_in(g, c, false).is_some(), o.get(crate::kimarkt::soll(g) - 1).copied().unwrap_or(f32::MIN)) // roh
        });
        let spitze = w.clubs[c].squad.iter().map(|&q| w.players[q].wage).fold(0.0, f64::max) * crate::regeln::f("transfers", "leihe.lohn_spitze") as f64; // roh
        Platz { gruppen, lohnniveau: w.lohnniveau(c), lohn_max: if spitze > 0.0 { spitze } else { f64::MAX }, summe: w.wage_bill(c), budget: if w.erste_von(c).is_some() { f64::MAX } else { w.revenue(c) * self.gehaltsquote_ki(c) }, level: w.clubs[c].level, jung_bis: f("verbesserung.jung_bis"), // roh
            alt_ab: f("niveau.alt_ab"), ueber: f("niveau.ueber_verein"), ueber_alt: f("niveau.ueber_verein_alt") } // roh
    }
    /// How many players a club may bring in this window, and how many on loan (kaderschutz.toml [fenster]): by its size in
    /// the league (0 big, 1 middle, 2 small; by reputation, the strength of the squad would grow with every loan) and its tier; smaller clubs and lower leagues turn over more and loan more.
    pub fn fenster_deckel(&self, c: usize) -> (usize, usize) {
        let l = &self.world.leagues[self.world.clubs[c].league];
        let besser = l.teams.iter().filter(|&&t| self.world.clubs[t].rep > self.world.clubs[c].rep).count() as f32 / l.teams.len().max(1) as f32;
        let groesse = if besser < f("fenster.gross_bis") { 0 } else if besser < f("fenster.mitte_bis") { 1 } else { 2 };
        let (von, bis) = crate::world::WINDOWS[1];
        let zeit = if (von..=bis).contains(&self.world.day) { "winter" } else { "sommer" }; // roh
        let liga = if l.stufe >= 2 { "unten" } else { "oben" }; // roh
        let w = |x: &str| f(&format!("fenster.{x}_{zeit}_{liga}.{groesse}")) as usize; // roh
        (w("zugaenge"), w("leihen")) // roh
    }
    /// The cap per window (Fabian 30.11.: realistic, but no squad runs thin). A gap is always filled: a squad under
    /// `kader.min` seniors or a group under its healthy minimum takes a player beyond the cap, a loan only up to
    /// `leihen_not` more.
    pub fn fenster_voll(&self, p: usize, nach: usize, leihe: bool) -> Option<&'static str> { self.fenster_voll_in(gruppe(&self.world.players[p].pos), nach, leihe) }
    fn fenster_voll_in(&self, g: usize, nach: usize, leihe: bool) -> Option<&'static str> {
        let not = self.profis(nach) < f("kader.min") as usize || self.gesund_in(nach, g, usize::MAX) < gr(crate::id("min"), g);
        let (zu, leihen) = self.zugaenge_fenster(nach);
        let (max_zu, max_leihen) = self.fenster_deckel(nach);
        if leihe && leihen >= max_leihen + if not { f("fenster.leihen_not") as usize } else { 0 } { return Some("leihen_voll"); } // roh
        if !not && zu >= max_zu { return Some("zugaenge_voll"); } // roh
        None
    }

    /// Can AI club `nach` buy nobody at all for position group `g` (the part of `zugang_kader_geld` that is the same for every
    /// player)? Asked once per need, before the search through the whole market; nothing is kept, so it is never out of date.
    pub(crate) fn kein_kauf(&self, nach: usize, g: usize) -> bool {
        self.profis(nach) >= f("kader.max") as usize
            || self.world.clubs[nach].squad.iter().filter(|&&q| self.world.players[q].youth == 0 && gruppe(&self.world.players[q].pos) == g).count() >= gr("max", g) // roh
            || self.fenster_voll_in(g, nach, false).is_some()
    }

    /// The whole move between two AI clubs (either may be None: free agent, release clause that the seller cannot refuse).
    pub fn ki_wechsel_verstoss(&self, p: usize, von: Option<usize>, nach: usize, fee: f64, leihe: bool) -> Option<&'static str> {
        von.and_then(|v| self.abgabe_verstoss(p, v, fee, leihe)).or_else(|| self.zugang_verstoss(p, nach, fee, leihe))
    }

    /// The day of a move agreed long before (kivorab.rs) has come: what still stops it. The price and the strength were
    /// settled at the signature, so only what the clubs can't get around counts.
    pub(crate) fn vollzug_verstoss(&self, p: usize, von: usize, nach: usize, fee: f64) -> Option<&'static str> {
        let g = gruppe(&self.world.players[p].pos);
        if self.ki_sperre(p, von) { return Some("einstellung"); } // roh
        if let Some(r) = self.abgabe_kader_verstoss(p, von) { return Some(r); }
        if self.profis(nach) >= f("kader.max") as usize { return Some("kader_max"); } // roh
        if self.world.clubs[nach].squad.iter().filter(|&&q| self.world.players[q].youth == 0 && gruppe(&self.world.players[q].pos) == g).count() >= gr("max", g) { return Some("position_voll"); } // roh
        if self.world.clubs[nach].balance + self.world.revenue(nach) * 0.1 < fee { return Some("budget"); } // roh
        if self.kaderregel_verstoss(nach, p).is_some() { return Some("auslaender"); } // roh
        self.fenster_voll(p, nach, false)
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
        if self.world.derby(von, nach).is_some() { return Some("derby"); } // roh
        if cv.league == cn.league && cv.rep >= r("spitze_ab") && cn.rep >= r("spitze_ab") { return Some("spitze"); } // roh
        if !rang.is_some_and(|r| r < 11) { return None; }
        // a regular who has only just come does not move on the next summer (Fabian 25.12.)
        if pl.joined > 0 && self.abs() < pl.joined + r("frisch_tage") as u32 { return Some("frisch"); } // roh
        if pl.age < 30 && cv.rep > cn.rep + r("abstieg_ruf") { return Some("abstieg"); } // roh
        let wurf = crate::mensch::zufall(&[crate::id("stammwechsel"), &pl.id.to_string(), &(crate::date::seit_start(self.abs()) / 7).to_string()]);
        let chance = self.verkauf_lust(von) * (r("stamm_chance") + self.world.ueberschuss(nach) * crate::regeln::f("vereinsgeld", "reich.stamm_chance")); // roh
        // liga_lockt is costly and at most 1: most throws are lost without it
        if wurf > chance || wurf > chance * self.world.liga_lockt(cv.league, cn.league) { return Some("stamm"); } // roh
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
        // and the strongest clubs choose first
        let mut reihe: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != self.own).collect();
        reihe.sort_by(|a, b| self.world.clubs[*b].level.total_cmp(&self.world.clubs[*a].level));
        for c in reihe {
            let lv = self.world.lohnniveau(c);
            let mut holen = |me: &mut Career, frei: &mut Vec<usize>, g: Option<usize>| -> bool {
                let i = frei.iter().position(|&q| { g.map_or(true, |g| gruppe(&me.world.players[q].pos) == g) && me.kaderregel_verstoss(c, q).is_none() && me.niveau_verstoss(q, c, 0.0, false).is_none() && me.gehalt_passt(q, c, false) });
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

    /// `kein_kauf` skips a search only where every single candidate would be refused, and sees a change of the same day at once.
    #[test]
    fn suche_nur_wo_ein_kauf_geht() {
        let mut c = karriere();
        c.world.day = 10;
        let k = (0..c.world.clubs.len()).find(|&k| k != c.own && (23..=28).contains(&c.world.clubs[k].squad.len()) && !c.kein_kauf(k, 0)).unwrap();
        let andere = |c: &Career, g: usize| -> Vec<usize> { (0..c.world.players.len()).filter(|&q| { let pl = &c.world.players[q]; pl.team >= 0 && pl.team as usize != k && pl.youth == 0 && gruppe(&pl.pos) == g }).collect() };
        let keiner = |c: &Career, g: usize| andere(c, g).iter().all(|&q| c.ki_kauf_verstoss(q, c.world.players[q].team as usize, k, c.world.players[q].value).is_some());
        c.world.clubs[k].balance = 1e10;
        // the position gets full, and has room again the same day
        while torhueter(&c, k) < 4 { let q = andere(&c, 0)[0]; let von = c.world.players[q].team as usize; c.world.clubs[von].squad.retain(|&x| x != q); c.world.clubs[k].squad.push(q); c.world.players[q].team = k as i32; }
        assert!(c.kein_kauf(k, 0) && keiner(&c, 0));
        let weg = *c.world.clubs[k].squad.last().unwrap();
        c.world.clubs[k].squad.pop();
        c.world.players[weg].team = -1;
        assert!(!c.kein_kauf(k, 0));
        // so does the window: all arrivals used up, then a gap that is always filled
        let g = (1..6).find(|&g| !c.kein_kauf(k, g)).unwrap();
        let heute = c.abs();
        let w = crate::world::Wechsel { nach: k as i32, von: -1, abs: heute, ..c.world.wechsel.first().cloned().unwrap_or_default() };
        c.world.wechsel.extend(vec![crate::world::Wechsel { art: 0, ..w }; 60]);
        assert!(c.kein_kauf(k, g) && keiner(&c, g));
        for q in c.world.clubs[k].squad.clone() { if gruppe(&c.world.players[q].pos) == g { c.world.players[q].inj = 90; } }
        assert!(!c.kein_kauf(k, g), "a gap is filled beyond the cap");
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
                if [184, 0].contains(&c.world.day) { deckel[k] = (0, 0); }
                deckel[k] = (deckel[k].0.max(jetzt.0), deckel[k].1.max(jetzt.1));
                let (mz, ml) = deckel[k];
                // the refill at the season's change is no market move: today's free signings on its first day
                if [184, 0].contains(&c.world.day) { gefuellt[k] = 0; }
                if c.world.day == 0 && c.world.season > start { gefuellt[k] = c.world.clubs[k].squad.iter().filter(|&&q| c.world.players[q].joined == c.abs() && c.world.players[q].leihe.is_none() && !c.world.abloese.contains_key(&q)).count(); }
                let zu = zu.saturating_sub(gefuellt[k]);
                let im_fenster = c.world.day <= 61 || (184..=214).contains(&c.world.day);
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
            // the snapshot is from the morning: a signing the same day may have made him the twelfth man before the talks
            for a in &c.anbahnung { beginn.entry(a.p).or_insert_with(|| vorher[a.p].3 && c.rang_im_kader(a.von, a.p).is_some_and(|r| r < 11)); }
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

    /// Kai 23.12.: a player of the first league went to the sixth tier. Clubs of the leagues between come first, nobody
    /// joins a club or league he is far too good for; older players and those without a club may drop further, and the
    /// leagues' strength counts, not their tier.
    #[test]
    fn bessere_vereine_zuerst() {
        let mut c = karriere();
        let l = |c: &Career, n: &str| c.world.leagues.iter().position(|x| x.name == n).unwrap();
        let (l1, l2, l3) = (l(&c, "England 1"), l(&c, "England 2"), l(&c, "England 3")); // roh
        // three steps of one country, clearly apart
        for (x, s) in [(l1, 78.0), (l2, 71.0), (l3, 64.0)] { c.world.leagues[x].level = s; for k in c.world.leagues[x].teams.clone() { c.world.clubs[k].level = s; c.world.clubs[k].balance = 1e8; c.world.clubs[k].comm = 1e9; } }
        let von = *c.world.leagues[l1].teams.iter().find(|&&k| k != c.own).unwrap();
        let p = *c.world.clubs[von].squad.iter().find(|&&q| gruppe(&c.world.players[q].pos) == 3).unwrap();
        let (oben, unten) = (c.world.leagues[l2].teams.clone(), c.world.leagues[l3].teams[0]);
        for &k in &oben { while c.gruppen(k)[3].len() > 4 { let q = c.gruppen(k)[3][0]; c.world.clubs[k].squad.retain(|&x| x != q); } }
        let setzen = |c: &mut Career, ovr: f32, age: u8| { let pl = &mut c.world.players[p]; pl.ovr = ovr; pl.age = age; pl.leihe = None; };
        setzen(&mut c, 71.0, 25);
        assert_eq!(c.niveau_verstoss(p, unten, 0.0, false), Some("niveau"), "far too good for the third tier");
        for &k in &oben { c.world.clubs[k].level = 68.0; }
        setzen(&mut c, 66.5, 25);
        assert_eq!(c.niveau_verstoss(p, unten, 0.0, false), Some("bessere_vereine"), "the second tier takes him first");
        assert_eq!(c.niveau_verstoss(p, oben[0], 0.0, false), None);
        let mut voll = c.clone();
        for &k in &oben { voll.world.clubs[k].balance = -1e12; }
        assert_eq!(voll.niveau_verstoss(p, unten, 1e6, false), None, "nobody above can pay for him: the third tier's turn");
        setzen(&mut c, 66.5, 33);
        assert_eq!(c.niveau_verstoss(p, unten, 0.0, false), None, "an old player may drop");
        setzen(&mut c, 66.5, 25);
        c.world.clubs[von].squad.retain(|&x| x != p);
        c.world.players[p].team = -1;
        assert_eq!(c.niveau_verstoss(p, unten, 0.0, false), None, "without a club he takes what comes");
        setzen(&mut c, 74.0, 33);
        assert_eq!(c.niveau_verstoss(p, unten, 0.0, false), Some("niveau"));
        // a second tier stronger than a first one is no step down
        c.world.players[p].team = c.world.leagues[l(&c, "Island 1")].teams[0] as i32; // roh
        assert_eq!(c.niveau_verstoss(p, oben[0], 0.0, false), None);
    }
    /// Kai's case of 23.12.: a right-back of 21 from the Hungarian second tier (league 59, inside about 57 where his page
    /// shows 67) went to a club of the sixth tier (league 48) for 50,000. Fee and wage were no obstacle, his level is.
    #[test]
    fn rechtsverteidiger_nicht_in_die_sechste_liga() {
        let mut c = karriere();
        c.world.day = 49;
        let l = |c: &Career, n: &str| c.world.leagues.iter().position(|x| x.name == n).unwrap();
        let (zwei, sechs) = (l(&c, "England 2"), l(&c, "England 4")); // roh
        let von = *c.world.leagues[zwei].teams.iter().find(|&&k| k != c.own).unwrap();
        let nach = *c.world.leagues[sechs].teams.iter().find(|&&k| c.profis(k) < 30 && c.gruppen(k)[2].len() < super::gr("max", 2) && c.gesund_in(von, 2, usize::MAX) > 3).unwrap(); // roh
        for (li, s) in [(zwei, 58.6), (sechs, 47.8)] { c.world.leagues[li].level = s; for k in c.world.leagues[li].teams.clone() { c.world.clubs[k].level = s; } }
        let p = c.gruppen(von)[2].pop().unwrap();
        { let (season, pl) = (c.world.season, &mut c.world.players[p]); pl.pos = "RB".into(); pl.age = 21; pl.ovr = 57.0; pl.pot = 58.0; pl.value = 60_000.0; pl.wage = 30_000.0; pl.contract_end = season + 3; pl.apps = 0; pl.listed = true; pl.inj = 0; }
        for q in c.world.clubs[nach].squad.clone() { let pl = &mut c.world.players[q]; pl.ovr = 47.8; pl.wage = 45_000.0; }
        c.world.clubs[nach].balance = 500_000.0;
        c.world.clubs[nach].comm = 2e6;
        assert_eq!(c.zugang_kader_geld(p, nach, 50_000.0, false), None, "the club could pay him and had room for him");
        assert_eq!(c.ki_kauf_verstoss(p, von, nach, 50_000.0), Some("niveau"));
        // at the level of the sixth tier the same player may go there
        c.world.players[p].ovr = 48.0;
        assert_eq!(c.niveau_verstoss(p, nach, 50_000.0, false).filter(|x| *x == "niveau"), None);
    }
    /// Money of the buyers: a fee from half the cash and a share of the revenue, no wage far above the best-paid player.
    #[test]
    fn ablose_und_gehalt_begrenzt() {
        let mut c = karriere();
        let k = (0..c.world.clubs.len()).find(|&k| k != c.own && c.profis(k) < 30 && (0..6).all(|g| c.gruppen(k)[g].len() < super::gr("max", g))).unwrap(); // roh
        let p = (0..c.world.players.len()).find(|&q| c.world.players[q].team >= 0 && c.world.players[q].team as usize != k && c.world.players[q].youth == 0 && c.world.players[q].leihe.is_none() && c.world.players[q].value > 1e6).unwrap();
        c.world.clubs[k].comm = 1e9;
        c.world.clubs[k].balance = 10.0 * c.world.players[p].value;
        assert!(c.world.players[p].value < c.ki_budget(k) && c.zugang_verstoss(p, k, c.world.players[p].value, false) != Some("budget"));
        c.world.clubs[k].comm = 0.0; c.world.clubs[k].tv = 0.0; c.world.clubs[k].gate = 0.0;
        c.world.clubs[k].balance = c.world.players[p].value * 1.5;
        assert_eq!(c.zugang_verstoss(p, k, c.world.players[p].value, false), Some("budget"), "not three quarters of the cash for one player");
        c.world.clubs[k].comm = 1e9;
        for q in c.world.clubs[k].squad.clone() { c.world.players[q].wage = 30_000.0; }
        assert_eq!(c.zugang_verstoss(p, k, 0.0, false), Some("gehalt"), "far above every wage of the squad");
    }
    /// Measures the AI moves of one season by way, tier step, strength and money, one CSV line per move (columns below).
    /// `CALCIOM_WELT=<pesdb folder with deep leagues> CALCIOM_CSV=<file> cargo test --release ligastufen_messen -- --ignored --nocapture`;
    /// without a world folder the demo world. Same `CALCIOM_SAMEN`, same start.
    #[test]
    #[ignore]
    fn ligastufen_messen() {
        use std::io::Write;
        let env = |k: &str| std::env::var(k).ok();
        let samen = env("CALCIOM_SAMEN").and_then(|x| x.parse().ok()).unwrap_or(7);
        let w = match env("CALCIOM_WELT") { Some(d) => crate::world::World::from_pesdb(std::path::Path::new(&d), samen).unwrap(), None => crate::world::testwelt(samen) };
        for l in &w.leagues { eprintln!("league {} tier {} {} level {:.1}, {} clubs", l.name, l.stufe, l.land, l.level, l.teams.len()); }
        let own = w.clubs.iter().position(|c| c.name.contains("Chelsea")).unwrap_or(3);
        let mut c = Career::new(w, own, "Test");
        let bis = env("CALCIOM_TAGE").and_then(|x| x.parse().ok()).unwrap_or(crate::date::SEASON_DAYS + 31);
        let mut aus = std::fs::File::create(env("CALCIOM_CSV").unwrap_or("/dev/null".into())).unwrap();
        writeln!(aus, "day,way,tier_from,tier_to,country_same,league_from,league_to,league_level_from,league_level_to,name,age,ovr,shown,listed,rank,rep_from,rep_to,club_from,club_to,level_from,level_to,fee,value,wage,fair_wage,balance,revenue,wage_bill").unwrap();
        // the last club of a player, also while he is without one
        let mut letzter: Vec<i32> = c.world.players.iter().map(|p| p.team).collect();
        let frei = |c: &Career| c.world.players.iter().filter(|p| p.team == -1).count();
        eprintln!("free agents at the start: {}", frei(&c));
        for tag in 0..bis {
            let team: Vec<i32> = c.world.players.iter().map(|p| p.team).collect();
            let leihe: Vec<bool> = c.world.players.iter().map(|p| p.leihe.is_some()).collect();
            let klausel: Vec<bool> = c.world.players.iter().map(|p| p.profil.klauseln.ausstieg > 0.0).collect();
            let gelistet: Vec<bool> = c.world.players.iter().map(|p| p.listed).collect();
            let ovr: Vec<f32> = c.world.players.iter().map(|p| p.ovr).collect();
            let geld: Vec<(f64, f64, f64, f32)> = (0..c.world.clubs.len()).map(|k| (c.world.clubs[k].balance, c.world.revenue(k), c.world.clubs[k].squad.iter().map(|&p| c.world.players[p].wage).sum(), c.world.clubs[k].level)).collect();
            let stufe: Vec<(usize, u8, f32)> = c.world.clubs.iter().map(|k| { let l = &c.world.leagues[k.league]; (k.league, l.stufe, l.level) }).collect();
            let saison = c.world.season;
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            c.ultimatum = None; c.fired = false; c.press = None;
            if c.end_day().is_err() { break; }
            let wechsel_saison = c.world.season != saison;
            for p in 0..team.len() {
                let pl = &c.world.players[p];
                if pl.team < 0 || pl.team == team[p] || pl.team == c.own as i32 || team[p] == c.own as i32 { continue; }
                let n = pl.team as usize;
                let von = if team[p] >= 0 { team[p] } else { letzter[p] };
                if von == n as i32 || leihe[p] || von >= 0 && (c.world.erste_von(von as usize) == Some(n) || c.world.erste_von(n) == Some(von as usize)) { continue; }
                let weg = if pl.leihe.is_some() { "loan" } else if wechsel_saison { "refill" } else if team[p] < 0 { "free" } else if c.strom_log.iter().any(|x| x.0 == p) { "flow" } // roh
                    else if c.welt_tag.iter().any(|x| x.0 == p && x.2 == n) { "daily" } else if klausel[p] && pl.profil.klauseln.ausstieg == 0.0 { "clause" } else { "round" }; // roh
                let (lv, sv, ls) = if von >= 0 { stufe[von as usize] } else { (usize::MAX, 0, 0.0) };
                let (ln, sn, lns) = stufe[n];
                let name = |l: usize| c.world.leagues.get(l).map_or(String::new(), |l| l.name.replace(',', " "));
                let gleich = lv != usize::MAX && c.world.leagues[lv].land == c.world.leagues[ln].land;
                let kn = |k: i32| if k >= 0 { c.world.clubs[k as usize].name.replace(',', " ") } else { String::new() };
                let rang = if von >= 0 { c.world.clubs[von as usize].squad.iter().filter(|&&q| c.world.players[q].ovr > pl.ovr).count() } else { 99 };
                writeln!(aus, "{tag},{weg},{sv},{sn},{},{},{},{ls:.1},{lns:.1},{},{},{:.1},{:.0},{},{rang},{:.0},{:.0},{},{},{:.1},{:.1},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0}", gleich as u8, name(lv), name(ln), pl.name.replace(',', " "), pl.age, ovr[p], crate::wertung::fl27_basis(pl, &pl.pos).unwrap_or(pl.ovr), gelistet[p] as u8,
                    if von >= 0 { c.world.clubs[von as usize].rep } else { 0.0 }, c.world.clubs[n].rep, kn(von), kn(n as i32), if von >= 0 { geld[von as usize].3 } else { 0.0 }, geld[n].3, c.world.abloese.get(&p).copied().unwrap_or(0.0), pl.value, pl.wage, crate::world::fair_wage(pl, lns), geld[n].0, geld[n].1, geld[n].2).unwrap();
            }
            letzter.resize(c.world.players.len(), -1);
            for (p, pl) in c.world.players.iter().enumerate() { if pl.team >= 0 { letzter[p] = pl.team; } }
            if tag % 30 == 0 || [31, 184].contains(&tag) || wechsel_saison {
                let g: Vec<usize> = (0..c.world.clubs.len()).filter(|&k| k != c.own && c.world.erste_von(k).is_none()).map(|k| c.profis(k)).collect();
                eprintln!("day {tag}: free agents {} (from 60 on {}), pros per club {:.1}, fewest {}", frei(&c), c.world.players.iter().filter(|p| p.team == -1 && p.ovr >= 60.0 && p.age < 33).count(), g.iter().sum::<usize>() as f32 / g.len() as f32, g.iter().min().unwrap());
            }
        }
    }
}
