//! When a move takes effect (Fabian 26.12.2026): one place that knows every signed move.
use crate::date::SEASON_DAYS;
use crate::game::{Career, Neg};
use crate::termine::Vorvertrag;
use crate::transfer::Leihe;
use crate::world::{money, WINDOWS};

fn zahl(k: &str) -> f64 { crate::regeln::f("klauseln", &format!("termin.{k}")) as f64 }

/// The first `n` days after `abs` on which a window opens.
pub(crate) fn oeffnungen(abs: u32, n: usize) -> Vec<u32> {
    (abs / SEASON_DAYS..).flat_map(|s| WINDOWS.iter().map(move |w| s * SEASON_DAYS + w.0)).filter(|&t| t > abs).take(n).collect()
}
pub fn tag(abs: u32) -> String { crate::date::short(abs / SEASON_DAYS, abs % SEASON_DAYS) }
/// Last season of a contract over `years` that begins on day `abs`: the season under way is its first.
pub fn vertragsende(abs: u32, years: u32) -> u32 { abs / SEASON_DAYS + years - 1 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Art { Vorvertrag, Kauf, Tausch, Verkauf, Leihe }
/// A signed move that is still to come: the club, the abs day, and until when he stays at his club on loan after it (0: not).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FesterWechsel { pub nach: usize, pub ab: u32, pub art: Art, pub leihe_bis: u32, /// His contract runs out: no fee.
pub frei: bool }

/// A move of ours that is signed and still to come: 0 comes, 1 leaves, 2 is ours already and comes back from his old club.
#[derive(Clone, Debug, PartialEq)]
pub struct Vereinbart { pub p: usize, pub ab: u32, pub art: u8, pub verein: usize, pub leihe_bis: u32, /// Only on loan (art 0 and 1).
pub leihe: bool }

impl Neg {
    /// A purchase whose day can still be chosen: with the club, not in a swap that answers a bid.
    pub fn termin_waehlbar(&self) -> bool { self.stage == 0 && !self.verkauf && !self.renew && self.leihe.is_none() && !self.gegentausch() }
}

impl Career {
    /// The days he could move on: at once in an open window (0), else the next one, and the one after. His contract with
    /// the seller has to last until then.
    pub fn wechsel_termine(&self, n: &Neg) -> Vec<u32> {
        let mut t = if self.in_window().is_some() { vec![0] } else { vec![] };
        t.extend(oeffnungen(self.abs(), 2));
        let bis = crate::game::abs_day(self.world.players[n.pid].contract_end, crate::transfer::SAISON_ENDE);
        t.truncate(t.iter().filter(|&&x| x <= bis).count().max(1));
        t
    }
    pub fn termin_sel(&self, n: &Neg) -> usize { self.wechsel_termine(n).iter().position(|&t| t == n.kl.ab).unwrap_or(0) }
    /// Years his club keeps him beyond the first day he could move on.
    fn bleibt_jahre(&self, n: &Neg) -> f64 {
        if n.verkauf || n.renew || n.leihe.is_some() || n.vorvertrag || self.world.players[n.pid].team < 0 { return 0.0; }
        let erster = if self.in_window().is_some() { self.abs() } else { self.naechstes_fenster() };
        self.geplant_ab(n).max(n.kl.leihe_bis).saturating_sub(erster) as f64 / SEASON_DAYS as f64
    }
    /// What it is worth to the selling club, in money, that he plays on for it.
    pub fn termin_wert(&self, n: &Neg) -> f64 { n.fee.max(0.0) * (self.bleibt_jahre(n) * zahl("je_jahr")).min(zahl(crate::id("hoechstens"))) }
    /// How he sees the wait: glad (1), rather at once because he hardly plays (2) or wants to leave (3); 0 no matter to him.
    pub fn warte_sicht(&self, n: &Neg) -> u8 {
        if self.bleibt_jahre(n) <= 0.0 { return 0; }
        if self.world.players[n.pid].ps.wunsch { return 3; }
        match self.rang_im_kader(self.world.players[n.pid].team as usize, n.pid) { Some(r) if r < 11 => 1, Some(r) if r >= zahl("bank_ab") as usize => 2, _ => 0 }
    }
    /// The same in wage: what it is worth to him, or costs us.
    pub(crate) fn warte_wert(&self, n: &Neg) -> f64 { n.need * match self.warte_sicht(n) { 0 => 0.0, 1 => zahl("stamm"), _ => -zahl(crate::id("bank")) } }
    pub fn warte_text(&self, n: &Neg) -> Option<&'static str> { Some(crate::inhalt::t(match self.warte_sicht(n) { 1 => "ui.tt.mag", 2 => "ui.tt.bank", 3 => "ui.tt.weg", _ => return None })) }
    /// Until when he could stay at his club on loan after the move: not at all (0), or one of the next four windows.
    pub fn leihe_termine(&self, n: &Neg) -> Vec<u32> { std::iter::once(0).chain(oeffnungen(self.geplant_ab(n), 4)).collect() }
    pub fn leihe_sel(&self, n: &Neg) -> usize { self.leihe_termine(n).iter().position(|&t| t == n.kl.leihe_bis).unwrap_or(0) }
    /// Our contract has to outlast that loan: its shortest length in years.
    pub fn leihe_jahre_min(&self, n: &Neg) -> u32 {
        let ab = self.geplant_ab(n);
        (1..5).find(|&j| crate::game::abs_day(vertragsende(ab, j), crate::transfer::SAISON_ENDE) > n.kl.leihe_bis).unwrap_or(5)
    }
    /// When he comes, for the head of the talks; None when he comes at once.
    pub fn termin_text(&self, n: &Neg) -> Option<String> {
        if n.verkauf && n.stage < 2 { return self.vollzug_am().map(|t| crate::tf!("ui.tt.geht_am", tag(t))); }
        if n.verkauf || n.renew || n.vorvertrag || n.stage >= 2 || self.world.players[n.pid].team < 0 { return None; }
        let ab = self.geplant_ab(n);
        if n.kl.leihe_bis > ab { return Some(if ab > self.abs() { crate::tf!("ui.tt.leihe_ab", tag(ab), tag(n.kl.leihe_bis)) } else { crate::tf!("ui.tt.leihe_sofort", tag(n.kl.leihe_bis)) }); }
        (ab > self.abs()).then(|| crate::tf!("ui.tt.kommt_am", tag(ab)))
    }
    /// The message about a signed move that is still to come.
    pub(crate) fn geplant_text(&self, n: &Neg) -> String {
        let (nm, vn, ab) = (self.world.players[n.pid].name.clone(), self.world.clubs[self.world.players[n.pid].team.max(0) as usize].name.clone(), self.geplant_ab(n));
        let preis = if n.mit.is_some() { crate::tauschangebot::ausgleich(n.fee) } else { crate::tf!("tf.geplant_abloese", money(n.fee)) };
        let text = if n.kl.leihe_bis > ab { crate::tf!("tf.geplant_leihe", nm, preis, tag(ab), vn.clone(), tag(n.kl.leihe_bis)) }
            else if self.in_window().is_some() || ab > self.naechstes_fenster() { crate::tf!("tf.geplant_termin", nm, preis, tag(ab), vn.clone()) }
            else if n.mit.is_some() { crate::tf!("tf.geplant_im_tausch", nm, preis, tag(ab)) } else { crate::tf!("tf.geplant", nm, money(n.fee), tag(ab)) };
        match n.mit { Some(q) => format!("{text} {}", crate::tf!("tf.geplant_tausch", self.world.players[q].name.clone(), vn)), None => text }
    }
    /// His club may have sent him to its second team meanwhile: for the deal he is back with the first.
    pub(crate) fn aus_der_zweiten(&mut self, n: &Neg) {
        if n.verein < 0 { return; }
        let v = n.verein as usize;
        if let Some(z) = self.world.zweite_von(v).filter(|&z| self.world.players[n.pid].team == z as i32) { self.world.umziehen(n.pid, z, v); }
    }
    /// His loan is over before its time because he moves: back to the club he belongs to, which is returned.
    pub(crate) fn leihe_vorbei(&mut self, p: usize) -> Option<usize> {
        let (von, t) = (self.world.players[p].leihe.as_ref()?.von, self.world.players[p].team);
        if t < 0 || t as usize == von { return None; }
        self.leihe_endet(p);
        self.world.umziehen(p, t as usize, von);
        self.xi.retain(|&x| x != p);
        self.world.players[p].leihe = None;
        self.leihe_heim(p);
        Some(von)
    }
    /// Why an agreed deal can't be carried out any more: he has retired or changed clubs, or ours of a swap has.
    pub(crate) fn geplant_hindernis(&self, n: &Neg) -> Option<String> {
        let pl = &self.world.players[n.pid];
        if pl.team == -2 { return Some(crate::tf!("tf.geplant_ende", pl.name.clone())); }
        if n.verkauf { return (pl.team != self.own as i32 && pl.team != n.verein).then(|| crate::tf!("tf.aus.weg", pl.name.clone(), self.world.clubs[n.kaeufer].name.clone())); }
        self.tausch_hindernis(n).or_else(|| (n.verein != i32::MIN && pl.team != n.verein && pl.team != self.own as i32 && !pl.leihe.as_ref().is_some_and(|l| l.von as i32 == n.verein)).then(|| crate::tf!("tf.geplant_klub", pl.name.clone())))
    }
    /// The squad rules on the day of the move (not for one who stays where he is); ours who goes in exchange makes room.
    pub(crate) fn geplant_regel(&mut self, n: &Neg) -> Option<String> {
        if n.kl.leihe_bis > self.abs() { return None; }
        let own = self.own;
        let platz = n.mit.and_then(|q| self.world.clubs[own].squad.iter().position(|&x| x == q));
        let q = platz.map(|i| self.world.clubs[own].squad.remove(i));
        let g = self.kaderregel_verstoss(own, n.pid);
        if let (Some(i), Some(q)) = (platz, q) { self.world.clubs[own].squad.insert(i, q); }
        g
    }
    /// `p` now belongs to `kaeufer` and stays at `von` on loan until day `bis`; `ende` is the last season of his new contract.
    /// `von` pays no more of his wage than it did before.
    pub(crate) fn leihe_dort(&mut self, p: usize, von: usize, kaeufer: usize, wage: f64, ende: u32, bis: u32, fee: f64) {
        let abs = self.abs();
        let pl = &mut self.world.players[p];
        let anteil = if wage > pl.wage { (pl.wage / wage) as f32 } else { 1.0 };
        (pl.wage, pl.contract_end, pl.joined, pl.listed) = (wage, ende, abs, false);
        pl.leihe = Some(Leihe { von: kaeufer, bis: (bis - 1) / SEASON_DAYS, anteil, option: 0.0, spielzeit: false, grund: String::new(), start: pl.ovr, bis_tag: bis, pflicht: false, gebuehr: 0.0, beginn: abs });
        // he never leaves the squad, so the transfer log gets both steps from here; his return is a loan's
        for (a, b, fee, art) in [(von, kaeufer, fee, 0), (kaeufer, von, 0.0, 1)] { self.world.wechsel.push(crate::world::Wechsel { p, von: a as i32, nach: b as i32, abs, fee, art, grund: if art == 1 { 6 } else { 0 } }); }
        if kaeufer == self.own { self.world.players[p].know = 1.0; self.leihe_beginnt(p, 0); }
    }
    /// Our purchase `n`, paid just now, plays on for his club `von`.
    pub(crate) fn rueckleihe_beginnt(&mut self, n: &Neg, von: usize) {
        let (p, fee) = (n.pid, n.fee.max(0.0));
        self.leihe_dort(p, von, self.own, n.wage, vertragsende(self.abs(), n.years), n.kl.leihe_bis, fee);
        self.klauseln_unterschrift(n);
        self.ffp_kauf(p, fee, n.years);
        let preis = match n.mit { Some(q) => crate::tauschangebot::preis(fee, &self.world.players[q].name), None => crate::tf!("tf.geplant_abloese", money(fee)) };
        self.rueckleihe_melden(p, von, preis, n.kl.leihe_bis);
        self.world.refresh_levels();
    }
    pub(crate) fn rueckleihe_melden(&mut self, p: usize, von: usize, preis: String, bis: u32) {
        let pl = &self.world.players[p];
        let (nm, vn, own) = (pl.name.clone(), self.world.clubs[von].name.clone(), self.club().name.clone());
        let (ende, anteil) = (crate::date::START_YEAR as u32 + pl.contract_end + 1, format!("{:.0}", pl.leihe.as_ref().map_or(1.0, |l| l.anteil) * 100.0));
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("tf.rueckleihe_titel", nm.clone(), vn.clone()), &crate::tf!("tf.rueckleihe", nm.clone(), preis.clone(), ende, vn.clone(), tag(bis), anteil), crate::game::Action::None);
        self.news_transfer(&crate::tf!("tf.rueckleihe_news", nm, own, vn), &crate::tf!("tf.rueckleihe_news_text", preis, tag(bis)));
    }
    /// The day a purchase of ours that waits is carried out.
    pub(crate) fn geplant_ab(&self, n: &Neg) -> u32 { n.kl.ab.max(if self.in_window().is_some() { self.abs() } else { self.naechstes_fenster() }) }
    /// The signed move of `p`, with us or without us; None when he is free to sign. Entries that fail because he has left
    /// the club he was to come from do not count.
    pub fn fester_wechsel(&self, p: usize) -> Option<FesterWechsel> {
        let team = self.world.players[p].team;
        if team < 0 { return None; }
        if let Some(v) = self.vorvertraege.iter().find(|v| v.pid == p && self.vorvertrag_gilt(v)) {
            return Some(FesterWechsel { nach: v.nach, ab: if v.ab > 0 { v.ab } else { (self.world.season + 1) * SEASON_DAYS }, art: Art::Vorvertrag, leihe_bis: v.kl.map_or(0, |k| k.leihe_bis), frei: v.ab == 0 && v.ablose == 0.0 && self.world.players[p].contract_end <= self.world.season });
        }
        self.geplant.iter().find_map(|n| {
            let von = self.world.players[n.pid].team;
            let art = if n.leihe.is_some() { Art::Leihe } else if n.verkauf { Art::Verkauf } else if n.mit_offen { Art::Tausch } else { Art::Kauf };
            if n.verkauf { (n.pid == p && (team == n.verein || team == self.own as i32)).then(|| FesterWechsel { nach: n.kaeufer, ab: self.geplant_ab(n), art, leihe_bis: 0, frei: false }) }
            else if n.pid == p && team != self.own as i32 && (n.verein == i32::MIN || n.verein == team) { Some(FesterWechsel { nach: self.own, ab: self.geplant_ab(n), art, leihe_bis: n.kl.leihe_bis, frei: false }) }
            else if n.mit_offen && n.mit == Some(p) && team == self.own as i32 && von >= 0 { Some(FesterWechsel { nach: von as usize, ab: self.geplant_ab(n), art, leihe_bis: 0, frei: false }) }
            else { None }
        })
    }
    /// Preview aid: the choices "<date>,<loan>[,1]" in talk `i`, signed with a third number.
    pub fn termin_vorschau(&mut self, i: usize, wahl: &str) {
        let w: Vec<usize> = wahl.split(',').filter_map(|x| x.parse().ok()).collect();
        let n = self.negs[i].clone();
        self.negs[i].kl.ab = self.wechsel_termine(&n).get(w.first().copied().unwrap_or(0)).copied().unwrap_or(0);
        self.negs[i].kl.leihe_bis = self.leihe_termine(&self.negs[i]).get(w.get(1).copied().unwrap_or(0)).copied().unwrap_or(0);
        if w.len() > 2 { self.negs[i].stage = 1; self.neg_einig(i, n.need.max(self.world.players[n.pid].wage)); }
    }
    /// Bought and left at his old club on loan: that loan began on the day he became ours, and it can't be cut short.
    pub fn rueckleihe(&self, p: usize) -> bool {
        let x = &self.world.players[p];
        x.team >= 0 && x.team != self.own as i32 && x.leihe.as_ref().is_some_and(|l| l.von == self.own && l.bis_tag > 0 && l.beginn == x.joined)
    }
    /// All agreed moves of ours, the next one first.
    pub fn vereinbarte(&self) -> Vec<Vereinbart> {
        let mut wer: Vec<usize> = self.geplant.iter().flat_map(|n| [Some(n.pid), n.mit]).flatten().chain(self.vorvertraege.iter().map(|v| v.pid)).collect();
        wer.sort_unstable();
        wer.dedup();
        let mut l: Vec<Vereinbart> = wer.into_iter().filter_map(|p| {
            let (w, team) = (self.fester_wechsel(p)?, self.world.players[p].team as usize);
            let unser = team == self.own || self.zweite_mannschaft() == Some(team);
            (w.nach == self.own || unser).then(|| Vereinbart { p, ab: w.ab, leihe: w.art == Art::Leihe, art: unser as u8, verein: if unser { w.nach } else { team }, leihe_bis: if w.leihe_bis > w.ab { w.leihe_bis } else { 0 } })
        }).collect();
        l.extend(self.world.players.iter().enumerate().filter_map(|(p, x)| {
            x.leihe.as_ref().filter(|_| self.rueckleihe(p)).map(|l| Vereinbart { p, ab: l.bis_tag, art: 2, verein: x.team as usize, leihe_bis: 0, leihe: false })
        }));
        l.sort_by_key(|x| (x.ab, x.p));
        l
    }
    /// What the calendar says about them on day `abs`.
    pub fn kalender_wechsel(&self, l: &[Vereinbart], abs: u32) -> Option<String> {
        l.iter().find_map(|x| {
            let key = if x.leihe_bis == abs || x.ab == abs && x.leihe_bis == 0 && x.art != 1 { "ui.kal.kommt" } else if x.ab != abs { return None } else if x.art == 1 { "ui.kal.geht" } else { "ui.kal.gekauft" };
            Some(crate::tf!(key, self.world.players[x.p].name.clone()))
        })
    }
    /// Yearly wages promised to players who have signed and are still to come, less those of ours who go for certain.
    pub fn gehalt_zugesagt(&self) -> f64 {
        let lohn = |p: usize| self.world.players[p].wage;
        let da = |v: &&Vorvertrag| self.world.players[v.pid].team == v.von as i32;
        let kauf: f64 = self.geplant.iter().map(|n| if n.leihe.is_some() { if n.verkauf { 0.0 } else { lohn(n.pid) * crate::transfer::LEIH_ANTEIL as f64 } } else if n.verkauf { -lohn(n.pid) } else { n.wage } - n.mit.filter(|_| n.mit_offen).map_or(0.0, lohn)).sum();
        let vv: f64 = self.vorvertraege.iter().filter(da).map(|v| if v.nach == self.own { v.wage } else if v.von == self.own { -lohn(v.pid) } else { 0.0 }).sum();
        (kauf + vv).max(0.0)
    }
    /// The coach leaves `alt`: what he has agreed there stays with the club, which carries it out by itself.
    /// shortcut: the club then pays the whole fee on the day, without instalments or add-ons, until AI clubs know those.
    pub(crate) fn geplant_beim_alten(&mut self, alt: usize) {
        for n in std::mem::take(&mut self.geplant) {
            // shortcut: an agreed loan lapses with the coach, until AI clubs can hold one for later
            if n.leihe.is_some() { continue; }
            if n.verkauf {
                let pl = &self.world.players[n.pid];
                let jahre = vertragsende(n.kl.ab, crate::world::contract_years(pl.age)) - n.kl.ab / SEASON_DAYS;
                self.vorvertraege.push(Vorvertrag { pid: n.pid, von: alt, nach: n.kaeufer, wage: crate::world::fair_wage(pl, self.world.lohnniveau(n.kaeufer)), years: jahre, tag: self.abs(), ab: n.kl.ab, ablose: n.fee, kl: Some(n.kl), grund: String::new() });
                continue;
            }
            let von = if n.verein == i32::MIN { self.world.players[n.pid].team } else { n.verein };
            if von < 0 || von as usize == alt { continue; }
            let (ab, von, tag) = (n.kl.ab.max(self.naechstes_fenster()), von as usize, self.abs());
            // Vorvertrag counts the years from the season after the move
            let jahre = vertragsende(ab, n.years) - ab / SEASON_DAYS;
            self.vorvertraege.push(Vorvertrag { pid: n.pid, von, nach: alt, wage: n.wage, years: jahre, tag, ab, ablose: n.fee, kl: Some(n.kl), grund: String::new() });
            if let Some(q) = n.mit.filter(|_| n.mit_offen) {
                let (lv, alter) = (self.world.lohnniveau(von), self.world.players[q].age);
                let jahre = vertragsende(ab, crate::world::contract_years(alter)) - ab / SEASON_DAYS;
                self.vorvertraege.push(Vorvertrag { pid: q, von: alt, nach: von, wage: crate::world::fair_wage(&self.world.players[q], lv), years: jahre, tag, ab, ablose: 0.0, kl: None, grund: String::new() });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::game::{Career, NegState};
    use crate::transfer::Leihe;
    use crate::world::WINDOWS;
    /// 1 July after the first season.
    const SOMMER: u32 = crate::date::SEASON_DAYS;

    /// Our club has money for everything and the talks about a player of club 1 stand at his contract: (career, player, talks).
    fn gespraech(tag: u32) -> (Career, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.verhandlungstempo = 0;
        (c.world.season, c.world.day) = (tag / 365, tag % 365);
        (c.transfer_budget, c.gehalt_plus, c.world.clubs[0].balance) = (1e9, 1e9, 1e9);
        let p = c.world.clubs[1].squad[5];
        let s = c.world.season;
        c.world.players[p].contract_end = s + 4;
        let i = c.neg_anlegen(p);
        c.neg_einig(i, 1e6);
        (c.negs[i].med, c.negs[i].gate) = (true, true);
        assert_eq!(c.negs[i].stage, 1, "{}", c.negs[i].text);
        (c, p, i)
    }
    fn unterschreiben(c: &mut Career, i: usize) {
        c.neg_einig(i, 1e6);
        assert!(c.negs[i].stage == 2 && c.negs[i].state == NegState::Accepted, "{}", c.negs[i].text);
    }
    fn fenster_auf(c: &mut Career, ab: u32) { (c.world.season, c.world.day) = (ab / 365, ab % 365); c.vorvertraege_faellig(); c.geplante_wechsel(); }

    fn geld(c: &Career) -> (f64, f64, f64) { (c.club().balance, c.transfer_budget, c.world.clubs[1].balance) }
    fn neu_laden(c: &Career) -> Career { serde_json::from_str(&serde_json::to_string(c).unwrap()).unwrap() }

    /// October: he can come in January or next summer, and comes exactly then, for one payment.
    #[test]
    fn oktober_kauf_fuer_den_sommer() {
        let (mut c, p, i) = gespraech(75);
        c.negs[i].stage = 0;
        let s = c.world.season;
        assert_eq!(c.wechsel_termine(&c.negs[i]), [WINDOWS[1].0, SOMMER]);
        c.negs[i].kl.ab = SOMMER;
        let datum = super::tag(SOMMER);
        assert!(c.termin_text(&c.negs[i]).is_some_and(|x| x.contains(&datum)), "the day is named before the signature");
        c.negs[i].stage = 1;
        c.negs[i].years = 2;
        // his agent is paid at the signature
        c.negs[i].fee = 1e6;
        unterschreiben(&mut c, i);
        assert!(c.inbox.iter().any(|m| m.body.contains(&datum)));
        let vor = geld(&c);
        assert_eq!(c.transfer_frei(), vor.1 - 1e6, "the fee is reserved");
        let mut c = neu_laden(&c);
        fenster_auf(&mut c, WINDOWS[1].0);
        assert!(c.world.players[p].team == 1 && geld(&c) == vor && c.verkauf_gesperrt(p).is_some(), "not in January");
        c.world.day = SOMMER - 1;
        c.geplante_wechsel();
        assert_eq!(c.world.players[p].team, 1);
        let mut c = neu_laden(&c);
        for _ in 0..2 { fenster_auf(&mut c, SOMMER); }
        assert_eq!((c.world.players[p].team, c.world.players[p].contract_end), (0, s + 2));
        assert_eq!(geld(&c), (vor.0 - 1e6, vor.1 - 1e6, vor.2 + 1e6), "once");
        assert!(c.geplant.is_empty() && c.fester_wechsel(p).is_none());
    }
    /// In an open window there is "at once" too; a contract that ends in the summer leaves no summer date.
    #[test]
    fn termine_zur_wahl() {
        let (mut c, p, i) = gespraech(5);
        assert_eq!(c.wechsel_termine(&c.negs[i]), [0, WINDOWS[1].0, SOMMER]);
        let s = c.world.season;
        c.world.players[p].contract_end = s;
        assert_eq!(c.wechsel_termine(&c.negs[i]), [0, WINDOWS[1].0]);
        c.world.day = 75;
        assert_eq!(c.wechsel_termine(&c.negs[i]), [WINDOWS[1].0]);
        c.world.players[p].contract_end = s + 3;
        (c.world.season, c.world.day) = (1, 5);
        assert_eq!(c.wechsel_termine(&c.negs[i]), [0, 365 + WINDOWS[1].0, 365 + SOMMER]);
        // signed in July for January
        c.world.season = 0;
        c.negs[i].kl.ab = WINDOWS[1].0;
        unterschreiben(&mut c, i);
        c.geplante_wechsel();
        assert_eq!((c.world.players[p].team, c.geplant.len()), (1, 1));
        fenster_auf(&mut c, WINDOWS[1].0);
        assert_eq!(c.world.players[p].team, 0);
    }
    /// Everything about a man of ours who still plays for club 1 until `bis`.
    fn dort_bis(c: &Career, p: usize, bis: u32) {
        let pl = &c.world.players[p];
        let l = pl.leihe.as_ref().expect("on loan");
        assert_eq!((pl.team, l.von, l.bis_tag, l.pflicht), (1, 0, bis, false));
        assert!(c.world.clubs[1].squad.contains(&p) && !c.squad().contains(&p) && c.gehoert_uns(p) && c.verkauf_gesperrt(p).is_some());
    }
    fn am(c: &mut Career, abs: u32) { (c.world.season, c.world.day) = (abs / 365, abs % 365); c.leihen_tag(); }

    /// Bought in October for 1 January, on loan at his club until the summer or for a year and a half.
    #[test]
    fn kauf_mit_leihe_dort() {
        for (k, monate) in [(1, 6.0), (3, 18.0)] {
            let (mut c, p, i) = gespraech(75);
            c.world.wechsel_pruefen();
            c.world.wechsel_pruefen();
            c.negs[i].kl.ab = WINDOWS[1].0;
            let bis = c.leihe_termine(&c.negs[i])[k];
            assert!(((bis - WINDOWS[1].0) as f32 / 30.4 - monate).abs() < 0.3);
            (c.negs[i].kl.leihe_bis, c.negs[i].kl.tor, c.negs[i].years) = (bis, 1, 1);
            let lohn = c.world.players[p].wage;
            c.neg_einig(i, lohn * 2.0);
            assert_eq!(c.negs[i].stage, 2, "{}", c.negs[i].text);
            assert!(c.inbox.iter().any(|m| m.body.contains(&super::tag(WINDOWS[1].0)) && m.body.contains(&super::tag(bis))), "both days in the message");
            // the list, the calendar and the squad plan know both days
            let l = c.vereinbarte();
            assert_eq!(l, [super::Vereinbart { p, ab: WINDOWS[1].0, art: 0, verein: 1, leihe_bis: bis, leihe: false }]);
            let nm = c.world.players[p].name.clone();
            assert_eq!([WINDOWS[1].0, bis, bis - 1].map(|t| c.kalender_wechsel(&l, t)), [Some(crate::tf!("ui.kal.gekauft", nm.clone())), Some(crate::tf!("ui.kal.kommt", nm)), None]);
            let plan = c.kaderplan();
            assert_eq!((plan.kommt.iter().any(|x| x.0 == p), plan.offen.iter().any(|x| x.0 == p)), (k == 1, k == 3));
            let vor = geld(&c);
            let mut c = neu_laden(&c);
            let (summe, frei) = (c.gehaelter(), c.gehalt_frei());
            for _ in 0..2 { fenster_auf(&mut c, WINDOWS[1].0); }
            dort_bis(&c, p, bis);
            assert_eq!(geld(&c), (vor.0 - 1e6, vor.1 - 1e6, vor.2 + 1e6), "once");
            let neu = c.world.players[p].wage;
            assert_eq!(c.vereinbarte(), [super::Vereinbart { p, ab: bis, art: 2, verein: 1, leihe_bis: 0, leihe: false }]);
            assert!((c.gehaelter() - summe - (neu - lohn)).abs() < 1.0 && c.gehalt_frei() >= frei, "his club pays what it paid");
            assert!(c.world.players[p].profil.klauseln.praemie_tor > 0.0);
            assert!(crate::game::abs_day(c.world.players[p].contract_end, crate::transfer::SAISON_ENDE) > bis, "the contract outlasts the loan");
            let mut c = neu_laden(&c);
            c.world.wechsel_pruefen();
            // the window is open: he was left there for the whole time
            c.leihstand_antwort(p, "holen"); // roh
            am(&mut c, bis - 1);
            dort_bis(&c, p, bis);
            am(&mut c, bis);
            let pl = &c.world.players[p];
            assert!(c.vereinbarte().is_empty() && pl.team == 0 && pl.leihe.is_none() && c.squad().contains(&p) && !c.world.clubs[1].squad.contains(&p));
            assert_eq!(geld(&c), (vor.0 - 1e6, vor.1 - 1e6, vor.2 + 1e6), "his return costs nothing");
            c.world.wechsel_pruefen();
            let log: Vec<(i32, i32, u8, f64)> = c.world.wechsel.iter().filter(|w| w.p == p).map(|w| (w.von, w.nach, w.art, w.fee)).collect();
            assert_eq!(log, [(1, 0, 0, 1e6), (0, 1, 1, 0.0), (1, 0, 2, 0.0)]);
        }
    }
    /// Bought at once in the window; the season's change in between ends neither the loan nor the contract.
    #[test]
    fn leihe_dort_ueber_den_saisonwechsel() {
        let (mut c, p, i) = gespraech(WINDOWS[1].0 + 2);
        let bis = c.leihe_termine(&c.negs[i])[2];
        assert_eq!(bis, 365 + WINDOWS[1].0);
        (c.negs[i].kl.leihe_bis, c.negs[i].years) = (bis, 2);
        c.world.players[p].age = 24;
        unterschreiben(&mut c, i);
        dort_bis(&c, p, bis);
        c.world.day = 364;
        c.end_day().unwrap();
        assert_eq!(c.world.season, 1);
        dort_bis(&c, p, bis);
        am(&mut c, bis);
        assert_eq!(c.world.players[p].team, 0);
    }
    /// The coach has left since: the old club buys him, leaves him there, and gets him in the end.
    #[test]
    fn trainer_geht_leihe_dort_bleibt() {
        let (mut c, p, i) = gespraech(75);
        (c.negs[i].kl.ab, c.negs[i].kl.leihe_bis) = (WINDOWS[1].0, SOMMER);
        unterschreiben(&mut c, i);
        c.switch_club(3, 1e5);
        let alt = (c.world.clubs[0].balance, c.world.clubs[1].balance);
        fenster_auf(&mut c, WINDOWS[1].0);
        let pl = &c.world.players[p];
        assert!(pl.team == 1 && pl.leihe.as_ref().is_some_and(|l| l.von == 0 && l.bis_tag == SOMMER));
        assert_eq!((c.world.clubs[0].balance, c.world.clubs[1].balance), (alt.0 - 1e6, alt.1 + 1e6));
        am(&mut c, SOMMER);
        assert!(c.world.players[p].team == 0 && c.world.clubs[0].squad.contains(&p) && !c.squad().contains(&p));
    }

    /// His club gives way a little for the time it keeps him; a regular is glad to stay, a man on the bench is not.
    #[test]
    fn preis_und_bereitschaft() {
        let (mut c, p, i) = gespraech(75);
        let mut n = c.negs[i].clone();
        n.stage = 0;
        assert_eq!((c.termin_wert(&n), c.warte_sicht(&n)), (0.0, 0), "the next window is the rule");
        let ohne = c.klausel_kv(&n);
        n.kl.ab = SOMMER;
        let sommer = c.termin_wert(&n);
        assert!(sommer > 0.0 && c.klausel_kv(&n) == ohne + sommer);
        n.kl.leihe_bis = c.leihe_termine(&n)[4];
        assert!(c.termin_wert(&n) > sommer && c.termin_wert(&n) <= n.fee * 0.1);
        n.stage = 1;
        let team = c.world.clubs[1].squad.clone();
        for &q in &team { c.world.players[q].ovr = 70.0; }
        c.world.players[p].ps.wunsch = false;
        let mut sicht = |ovr: f32, weg: bool| { (c.world.players[p].ovr, c.world.players[p].ps.wunsch) = (ovr, weg); (c.warte_sicht(&n), c.warte_wert(&n) > 0.0, c.warte_text(&n).is_some()) };
        assert_eq!([sicht(90.0, false), sicht(50.0, false), sicht(90.0, true)], [(1, true, true), (2, false, true), (3, false, true)]);
    }
    /// A deal from a save without the new fields: the next window, as before.
    #[test]
    fn alter_spielstand_ohne_termin() {
        let (mut c, p, i) = gespraech(75);
        unterschreiben(&mut c, i);
        let mut alt = serde_json::to_value(&c).unwrap();
        let kl = alt["geplant"][0]["kl"].as_object_mut().unwrap(); // roh
        for k in ["ab", "leihe_bis", "wert"] { assert!(kl.remove(k).is_some()); } // roh
        let mut c: Career = serde_json::from_value(alt).unwrap();
        assert_eq!((c.geplant.len(), c.geplant[0].kl.ab, c.geplant[0].fee), (1, 0, 1e6));
        fenster_auf(&mut c, WINDOWS[1].0);
        assert_eq!(c.world.players[p].team, 0);
        // a pre-contract from before keeps the clauses it wrote at the signature
        let q = c.world.clubs[2].squad[3];
        c.world.players[q].profil.klauseln.ausstieg = 4e6;
        c.vorvertraege.push(serde_json::from_value(serde_json::json!({ "pid": q, "von": 2, "nach": 0, "wage": 1e6, "years": 3, "tag": 1 })).unwrap()); // roh
        c.vorvertraege_vollziehen();
        assert_eq!((c.world.players[q].team, c.world.players[q].profil.klauseln.ausstieg), (0, 4e6));
    }
    /// He retires or loses his place before the day: told at once, nothing paid.
    #[test]
    fn karriereende_vor_dem_termin() {
        let (mut c, p, i) = gespraech(75);
        c.negs[i].kl.ab = SOMMER;
        unterschreiben(&mut c, i);
        let vor = geld(&c);
        c.karriere_beenden(p);
        c.geplante_wechsel();
        let text = crate::tf!("tf.geplant_ende", c.world.players[p].name.clone());
        assert!(c.geplant.is_empty() && geld(&c) == vor && c.inbox.iter().filter(|m| m.body == text).count() == 1);
        assert_eq!(c.transfer_frei(), vor.1, "the money is free again");
        fenster_auf(&mut c, SOMMER);
        assert_eq!((c.world.players[p].team, geld(&c)), (-2, vor));
    }
    /// The money has gone by the day of the move: it is off, and says why.
    #[test]
    fn kein_geld_am_termin() {
        let (mut c, p, i) = gespraech(75);
        unterschreiben(&mut c, i);
        c.transfer_budget = 1e5;
        let vor = geld(&c);
        fenster_auf(&mut c, WINDOWS[1].0);
        assert!(c.world.players[p].team == 1 && c.geplant.is_empty() && geld(&c) == vor);
    }

    /// Club 1 lends `p` to club 2 until `bis_tag` (0: the season's end).
    fn verliehen(c: &mut Career, p: usize, bis_tag: u32) {
        c.world.umziehen(p, 1, 2);
        c.world.players[p].leihe = Some(Leihe { von: 1, bis: bis_tag / 365, anteil: 1.0, option: 0.0, spielzeit: false, grund: String::new(), start: 70.0, bis_tag, pflicht: false, gebuehr: 0.0, beginn: 40 });
    }
    fn vereine_mit(c: &Career, p: usize) -> Vec<usize> { (0..c.world.clubs.len()).flat_map(|k| c.world.clubs[k].squad.iter().filter(move |&&x| x == p).map(move |_| k)).collect() }

    /// Club 1 lends him to club 2, and he has signed with a third club (or us) for the summer: he is there after the
    /// season's change, once, whenever the loan ends and whichever of the two the deal names.
    #[test]
    fn vorvertrag_waehrend_einer_leihe() {
        let mut falsch = vec![];
        for (nach, von) in [(3, 2), (3, 1), (0, 2)] {
            for bis in [0, 330, 400] {
                let (mut c, p, _) = gespraech(231);
                c.negs.clear();
                (c.world.players[p].contract_end, c.world.players[p].age) = (0, 24);
                verliehen(&mut c, p, bis);
                if nach == 0 {
                    let i = c.vorvertrag_oeffnen(p).unwrap();
                    (c.negs[i].med, c.negs[i].gate) = (true, true);
                    unterschreiben(&mut c, i);
                } else { c.vorvertraege.push(crate::termine::Vorvertrag { pid: p, von, nach, wage: 1e6, years: 3, tag: 231, ab: 0, ablose: 0.0, kl: None, grund: String::new() }); }
                if bis == 330 { c.world.day = bis; c.leihen_tag(); }
                c.world.day = 364;
                c.end_day().unwrap();
                let pl = &c.world.players[p];
                if vereine_mit(&c, p) != [nach] || pl.team != nach as i32 || pl.leihe.is_some() || c.vorvertraege.iter().any(|v| v.pid == p) { falsch.push((nach, von, bis, pl.team, vereine_mit(&c, p), pl.leihe.is_some())); }
            }
        }
        assert!(falsch.is_empty(), "to, from, loan until, club now, squads, still on loan: {falsch:?}");
    }
    /// A purchase can't be agreed for a man on loan, and one who is lent all the same (saves from before) comes on the day.
    #[test]
    fn geplanter_kauf_und_leihe() {
        for bis in [140, 0] {
            let (mut c, p, i) = gespraech(75);
            verliehen(&mut c, p, bis);
            assert!(c.neg_grund(p).is_some());
            c.world.umziehen(p, 2, 1);
            c.world.players[p].leihe = None;
            unterschreiben(&mut c, i);
            assert!(c.gesperrt_bis(p).is_some(), "nobody lends him now");
            verliehen(&mut c, p, bis);
            c.geplante_wechsel();
            assert_eq!(c.geplant.len(), 1, "the deal still stands");
            if bis > 0 { c.world.day = bis; c.leihen_tag(); }
            fenster_auf(&mut c, WINDOWS[1].0);
            assert_eq!((vereine_mit(&c, p), c.world.players[p].team, c.world.players[p].leihe.is_some()), (vec![0], 0, false));
        }
    }

    /// The deal belongs to the club that signed it, not to its coach.
    #[test]
    fn trainer_geht_kauf_bleibt_beim_alten_verein() {
        let (mut c, p, i) = gespraech(91);
        unterschreiben(&mut c, i);
        c.switch_club(3, 1e5);
        let vor = (c.club().balance, c.transfer_budget, c.world.clubs[0].balance, c.world.clubs[1].balance);
        fenster_auf(&mut c, WINDOWS[1].0);
        assert_eq!(c.world.players[p].team, 0, "he goes to the club that bought him");
        assert!(c.world.clubs[0].squad.contains(&p) && !c.world.clubs[1].squad.contains(&p) && !c.squad().contains(&p));
        assert_eq!((c.club().balance, c.transfer_budget, c.world.clubs[0].balance, c.world.clubs[1].balance), (vor.0, vor.1, vor.2 - 1e6, vor.3 + 1e6));
    }
    /// Nobody else gets a player who is promised to us, and ours who has signed elsewhere stays out of every other deal.
    #[test]
    fn vergebener_spieler_ist_gesperrt() {
        let (mut c, p, i) = gespraech(91);
        assert!(c.verkauf_gesperrt(p).is_none());
        unterschreiben(&mut c, i);
        assert!(c.gesperrt_bis(p).is_some() && c.verkauf_gesperrt(p).is_some() && c.neg_grund(p).is_some());
        let q = c.squad()[5];
        let (s, tag) = (c.world.season, c.abs());
        c.world.players[q].contract_end = s;
        c.vorvertraege.push(serde_json::from_value(serde_json::json!({ "pid": q, "von": 0, "nach": 2, "wage": 1e6, "years": 3, "tag": tag })).unwrap());
        c.world.day = WINDOWS[1].0;
        assert!(c.verkauf_gesperrt(q).is_some() && c.can_open_klausel(q).is_err() && c.leihe_abgeben(q).is_err());
        assert!(c.leihe_an(q, 2, 0.0, 1.0, false).is_err() && c.world.players[q].team == 0);
        // ours in an agreed swap
        c.vorvertraege.clear();
        assert!(c.can_open_klausel(q).is_ok());
        (c.geplant[0].mit, c.geplant[0].mit_offen) = (Some(q), true);
        assert!(c.verkauf_gesperrt(q).is_some() && c.can_open_klausel(q).is_err() && c.leihe_abgeben(q).is_err());
    }
    /// One year signed on or after 1 July is the season that begins; in January it is the rest of the one under way.
    #[test]
    fn juli_vertrag_zaehlt_ab_der_neuen_saison() {
        for (tag, plus) in [(WINDOWS[1].0, 0), (SOMMER + 3, 1), (WINDOWS[0].0 + 5, 0)] {
            let (mut c, p, i) = gespraech(tag);
            c.negs[i].years = 1;
            unterschreiben(&mut c, i);
            assert_eq!((c.world.players[p].team, c.world.players[p].contract_end), (0, plus), "day {tag}");
        }
    }
    /// Our clauses begin with his contract here; until then those of his club count.
    #[test]
    fn klauseln_erst_mit_dem_wechsel() {
        for vorvertrag in [false, true] {
            let (mut c, p, i) = gespraech(231);
            c.negs[i].kl.ausstieg = 1;
            c.negs[i].kl.tor = 1;
            if vorvertrag { let s = c.world.season; c.world.players[p].contract_end = s; (c.negs[i].vorvertrag, c.negs[i].fee) = (true, 0.0); }
            c.world.players[p].profil.klauseln.ausstieg = 7e6;
            let wert = c.world.players[p].value;
            unterschreiben(&mut c, i);
            assert_eq!((c.world.players[p].profil.klauseln.ausstieg, c.world.players[p].profil.klauseln.praemie_tor), (7e6, 0.0), "still at his club");
            // what was agreed holds, whatever he is worth by then
            c.world.players[p].value = wert * 3.0;
            if vorvertrag { c.vorvertraege_vollziehen(); } else { fenster_auf(&mut c, SOMMER); }
            assert_eq!(c.world.players[p].team, 0);
            let k = &c.world.players[p].profil.klauseln;
            assert!(k.praemie_tor > 0.0 && (k.ausstieg - wert * 1.5).abs() < wert * 0.05, "{} of {wert}", k.ausstieg);
        }
    }
    /// The release clause of a man on loan is no way to buy him from the club that borrowed him.
    #[test]
    fn klausel_kauft_keinen_verliehenen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.day = 5;
        c.ki_klauseln_saeen();
        for x in &mut c.world.players { x.profil.klauseln.ausstieg = 0.0; }
        for x in &mut c.world.clubs { x.balance = 1e9; }
        let k = (1..c.world.clubs.len()).min_by(|a, b| c.world.clubs[*a].level.total_cmp(&c.world.clubs[*b].level)).unwrap();
        let mut gezogen = 0;
        for verliehen in [false, true] {
            for p in c.world.clubs[k].squad.clone() {
                let mut d = c.clone();
                let pl = &mut d.world.players[p];
                (pl.profil.klauseln.ausstieg, pl.joined) = (pl.value, 0);
                if verliehen { pl.leihe = Some(Leihe { von: 0, bis: 99, anteil: 1.0, option: 0.0, spielzeit: false, grund: String::new(), start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0 }); }
                for s in 0..40 { d.world.season = s; d.ki_ausstieg_woche(); }
                if d.world.players[p].team != k as i32 { assert!(!verliehen, "bought from the borrower"); gezogen += 1; }
            }
        }
        assert!(gezogen > 0, "the clause works for the others");
    }
    /// The wages of those who are signed and still to come are spoken for.
    #[test]
    fn gehalt_der_kommenden_zaehlt() {
        let (mut c, _, i) = gespraech(91);
        let frei = c.gehalt_frei();
        c.neg_einig(i, 5e6);
        assert_eq!(c.negs[i].stage, 2, "{}", c.negs[i].text);
        assert!((c.gehalt_frei() - (frei - 5e6)).abs() < 1.0);
        assert!(c.rahmen_pruefen(frei - 4e6, 0.0).is_err() && c.rahmen_pruefen(frei - 6e6, 0.0).is_ok());
        // the wage limit itself moves with the season's income, so the bill is compared
        let summe = c.gehaelter() + c.gehalt_zugesagt();
        fenster_auf(&mut c, WINDOWS[1].0);
        assert!(c.gehalt_zugesagt() == 0.0 && (c.gehaelter() - summe).abs() < 1.0, "counted once");
    }
}
