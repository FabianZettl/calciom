//! AI clubs among themselves agree on moves for the next window or the one after, all year (Fabian 28.12.2026). They are
//! found by the same market as every other (kimarkt.rs), wait as a `Vorvertrag` with a day and a fee like every signed
//! move, and are carried out on the first day of that window. A small part of the season's moves is agreed earlier, none
//! come on top: a club has at most one such deal in each direction, and the money for it is set aside. Clubs in detail
//! only; the quiet market of the small leagues (transferki.rs) stays in its window. Shares in transfers.toml [ki_vorab].
use crate::date::SEASON_DAYS;
use crate::game::{Anbahnung, Career};
use crate::mensch::zufall;
use crate::termine::Vorvertrag;
use crate::wechseltermin::{oeffnungen, tag, vertragsende};
use crate::world::money;

fn zahl(k: &str) -> f32 { crate::regeln::f("transfers", &format!("ki_vorab.{k}")) }

impl Vorvertrag {
    /// Agreed between two AI clubs for a later window.
    pub fn ki_vorab(&self) -> bool { !self.grund.is_empty() }
    /// Last season of the contract he signed: `years` come after the season he moves in, or after `season`, the one that
    /// ends, for a pre-contract. A move dated 1 July is carried out while the old season is still being closed.
    pub fn vertrag_bis(&self, season: u32) -> u32 { (if self.ab > 0 { self.ab / SEASON_DAYS } else { season }) + self.years }
}

impl Career {
    /// Fees club `c` has promised for later: to other AI clubs, and to us for players of ours it takes.
    pub fn ki_reserviert(&self, c: usize) -> f64 {
        self.vorvertraege.iter().filter(|v| v.nach == c && v.ki_vorab()).map(|v| v.ablose).sum::<f64>()
            + self.geplant.iter().filter(|n| n.verkauf && n.kaeufer == c).map(|n| crate::klauseln::sofort(n.fee, &n.kl)).sum::<f64>()
    }
    /// Is there a deal for later, signed or in talks, whose clubs (from, to) fit?
    pub(crate) fn ki_vorab_da(&self, passt: impl Fn(usize, usize) -> bool) -> bool {
        self.vorvertraege.iter().any(|v| v.ki_vorab() && passt(v.von, v.nach)) || self.anbahnung.iter().any(|a| a.ab > 0 && passt(a.von, a.nach))
    }
    /// When `p` would move from `von` to `nach`, who needs him with this urgency: 0 at once, else the day a later window
    /// opens. None: with the window shut there is no deal to make.
    pub(crate) fn ki_termin(&self, p: usize, von: usize, nach: usize, dringend: f32) -> Option<u32> {
        let (abs, offen) = (self.abs(), self.in_window().is_some());
        let sonst = offen.then_some(0);
        let z = |was: &str| zufall(&["kivorab", was, &p.to_string(), &nach.to_string(), &abs.to_string()]); // roh
        // on deadline day everybody wants it done today
        if offen && (self.deadline() || z("spaeter") >= zahl("im_fenster")) { return sonst; } // roh
        if self.ki_vorab_da(|a, b| a == von || b == nach) { return sonst; }
        let t = oeffnungen(abs, 2);
        // in winter clubs only fill what hurts, as on the market itself
        let winter = t[0] % SEASON_DAYS == crate::world::WINDOWS[1].0;
        let ab = t[(winter && dringend < zahl("winter_dringend") || z("wann") < zahl("uebernaechstes")) as usize]; // roh
        if self.vertrag_zu_kurz(p, ab).is_some() { sonst } else { Some(ab) }
    }
    /// The talks between two AI clubs end in a deal for the window that opens on `ab`.
    pub(crate) fn ki_vorab_abschliessen(&mut self, a: &Anbahnung, ab: u32) {
        let (p, abs) = (a.p, self.abs());
        let pl = &self.world.players[p];
        let years = vertragsende(ab, crate::world::contract_years(pl.age)) - ab / SEASON_DAYS;
        let wage = crate::world::fair_wage(pl, self.world.lohnniveau(a.nach));
        self.world.players[p].listed = false;
        self.liste_raus(p, crate::id("verkauft"));
        self.vorvertraege.push(Vorvertrag { pid: p, von: a.von, nach: a.nach, wage, years, tag: abs, ab, ablose: a.preis, kl: None, grund: a.grund.clone() });
        let (nm, vn, nn) = (self.world.players[p].name.clone(), self.world.clubs[a.von].name.clone(), self.world.clubs[a.nach].name.clone());
        let text = crate::tf!("ui.km.vorab_text", nn.clone(), nm.clone(), vn, money(a.preis), tag(ab));
        if self.geruecht_wert(a.von, a.nach, a.preis) { self.news_transfer(&crate::tf!("ui.km.vorab", nm, nn, tag(ab)), &text); }
        self.welt_melden(p, a.von, a.nach, a.preis, &text);
    }
    /// The day has come: he moves like in every AI deal, or it is off because the squads, the money or the rules changed.
    pub(crate) fn ki_vorab_vollziehen(&mut self, v: &Vorvertrag) {
        if self.vollzug_verstoss(v.pid, v.von, v.nach, v.ablose).is_none() && self.world.players[v.pid].leihe.is_none() {
            self.ki_wechsel(v.pid, v.von, v.nach, v.ablose, &v.grund);
            (self.world.players[v.pid].contract_end, self.world.players[v.pid].wage) = (v.vertrag_bis(self.world.season), v.wage);
        } else if self.geruecht_wert(v.von, v.nach, v.ablose) {
            let (nm, bn) = (self.world.players[v.pid].name.clone(), self.world.clubs[v.nach].name.clone());
            let k = self.vkey("ui.km.geplatzt", &nm); // roh
            self.news_transfer(&crate::tf!(&k, nm, bn), crate::inhalt::t("ui.km.vorab_geplatzt"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{testwelt, WINDOWS};

    fn karriere(tag: u32) -> Career {
        let mut c = Career::new(testwelt(7), 0, "Test"); // roh
        c.world.day = tag;
        for k in &mut c.world.clubs { k.balance = 1e9; }
        c
    }
    /// A deal between two AI clubs for the window after day `tag`: (career, player, from, to, fee).
    fn einig(tag: u32) -> (Career, usize, usize, usize, f64) {
        let mut c = karriere(tag);
        let ab = c.naechstes_fenster();
        for von in 1..c.world.clubs.len() {
            for p in c.world.clubs[von].squad.clone() {
                let fee = c.world.players[p].value;
                c.world.players[p].contract_end = c.world.season + 3;
                let Some(nach) = (1..c.world.clubs.len()).find(|&n| n != von && c.ki_kauf_verstoss(p, von, n, fee).is_none()) else { continue };
                c.ki_vorab_abschliessen(&Anbahnung { p, von, nach, preis: fee, grund: "leer".into(), fertig: c.abs(), stufe: 0, ab }, ab);
                return (c, p, von, nach, fee);
            }
        }
        panic!("no deal");
    }
    /// He plays on at his club, the money is set aside, nobody else gets him, us included; he goes on the first day of the
    /// window, once, also through a save.
    #[test]
    fn vereinbart_und_am_ersten_tag_vollzogen() {
        for (tag_, ab) in [(100, WINDOWS[1].0), (250, SEASON_DAYS), (10, WINDOWS[1].0)] {
            let (mut c, p, von, nach, fee) = einig(tag_);
            let kasse = (c.world.clubs[von].balance, c.world.clubs[nach].balance);
            assert!(c.world.players[p].team == von as i32 && kasse == (1e9, 1e9));
            assert_eq!(c.ki_reserviert(nach), fee);
            let w = c.fester_wechsel(p).unwrap();
            assert_eq!((w.nach, w.ab), (nach, c.world.season * SEASON_DAYS + ab));
            assert!(c.verein_kuenftig(p).unwrap().contains(&tag(w.ab)) && c.spieler_hinweise(p).iter().any(|h| h.verein == Some(nach)));
            assert!(c.verkauf_gesperrt(p).is_some() && c.neg_grund(p).is_some() && c.vereinbarte().is_empty(), "not for us, and no deal of ours");
            let mut c: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
            (c.world.season, c.world.day) = ((ab - 1) / SEASON_DAYS, (ab - 1) % SEASON_DAYS);
            c.vorvertraege_faellig();
            assert_eq!(c.world.players[p].team, von as i32);
            (c.world.season, c.world.day) = (ab / SEASON_DAYS, ab % SEASON_DAYS);
            for _ in 0..2 { c.vorvertraege_faellig(); }
            assert!(c.world.players[p].team == nach as i32 && c.world.clubs[nach].squad.iter().filter(|&&x| x == p).count() == 1 && !c.world.clubs[von].squad.contains(&p));
            assert_eq!((c.world.clubs[von].balance, c.world.clubs[nach].balance, c.ki_reserviert(nach)), (kasse.0 + fee, kasse.1 - fee, 0.0));
            assert!(c.world.players[p].contract_end >= c.world.season);
        }
    }
    /// Nobody can ask for him any more: no offer, loan, swap, release clause or pre-contract begins, whichever way it is
    /// asked, and the answer names his new club. Watching him stays possible.
    #[test]
    fn anfragen_fuer_vergebene_abgewiesen() {
        // window shut, open, and from January on, when his contract runs out
        for (heute, kurz) in [(100, false), (10, false), (190, true)] {
            let (mut c, p, _, nach, _) = einig(heute);
            c.world.players[p].profil.klauseln.ausstieg = 1.0;
            if kurz { c.world.players[p].contract_end = c.world.season; c.vorvertraege[0].ab = 0; }
            let g = c.schon_vergeben(p).expect("agreed");
            assert!(g.contains(&c.world.clubs[nach].name) && g.contains(&c.world.players[p].name), "{g}");
            let unser = c.world.clubs[0].squad[0];
            assert_eq!(c.open_neg(p).err(), Some(g.clone()));
            assert_eq!(c.neg_grund(p), Some(g.clone()));
            assert_eq!(c.leihanfrage(p, 6, 0).err(), Some(g.clone()));
            assert_eq!(c.vorvertrag_oeffnen(p).err(), Some(g.clone()));
            assert_eq!(c.tausch_wunsch_grund(unser, p), Some(g.clone()));
            assert!(c.klausel_ziehen(p).is_err());
            for leihe in [false, true] { assert_eq!(crate::pages::anfrage_fenster(&mut c, p, leihe).err(), Some(g.clone()), "no window opens"); }
            assert!(c.negs.is_empty(), "no talks");
            let scout = c.scouts[0].name.clone();
            let x = crate::auftraege::Auftrag { art: crate::auftraege::BEOBACHTEN, scout, spieler: Some(p), ..Default::default() };
            assert!(c.auftrag_anlegen(x, 21).is_ok(), "a scout may still watch him");
        }
    }
    /// What can come between: bankrupt, a full squad, retired, gone, the setting "AI transfers". He stays, no money moves.
    #[test]
    fn unmoeglich_geworden() {
        for fall in 0..5 {
            let (mut c, p, von, nach, _) = einig(100);
            c.world.day = WINDOWS[1].0;
            match fall {
                0 => c.world.clubs[nach].balance = -1e9,
                1 => { let x = c.world.clubs[nach].squad[0]; c.world.clubs[nach].squad.extend([x; 30]); }
                2 => { c.world.clubs[von].squad.retain(|&x| x != p); c.world.players[p].team = -2; }
                3 => { c.world.clubs[von].squad.retain(|&x| x != p); c.world.players[p].team = -1; }
                _ => c.ki_transfers = 2,
            }
            let (team, geld) = (c.world.players[p].team, c.world.clubs[von].balance);
            c.vorvertraege_faellig();
            assert!(c.world.players[p].team == team && c.world.clubs[von].balance == geld && !c.world.clubs[nach].squad.contains(&p), "case {fall}");
            assert!(c.vorvertraege.is_empty() && c.fester_wechsel(p).is_none(), "case {fall}: free again");
        }
    }
    /// We negotiate for him, and he signs for somebody else for a later window: our talks end and we hear about it.
    #[test]
    fn unsere_verhandlung_endet() {
        let (mut c, p, ..) = einig(100);
        let v = c.vorvertraege.pop().unwrap();
        let i = c.neg_anlegen(p);
        assert!(!c.negs_pruefen());
        c.vorvertraege.push(v);
        assert!(c.negs_pruefen() && c.negs[i].stage == 2 && Some(&c.negs[i].text) == c.schon_vergeben(p).as_ref());
    }
    /// We take over one of the two clubs: the deal stands and the money goes through our books.
    #[test]
    fn trainer_uebernimmt_einen_der_vereine() {
        let (mut c, p, von, nach, fee) = einig(100);
        c.switch_club(nach, 1e6);
        let geld = (c.club().balance, c.world.clubs[von].balance);
        c.world.day = WINDOWS[1].0;
        c.vorvertraege_faellig();
        assert_eq!((c.world.players[p].team, c.club().balance, c.world.clubs[von].balance), (nach as i32, geld.0 - fee, geld.1 + fee));
    }
    /// With the window shut a club that has signed one for later, or is in talks about one, does not search any more; the
    /// others look on the same days as before, and in the window everybody does.
    #[test]
    fn wer_schon_vereinbart_hat_sucht_nicht() {
        let mut c = karriere(60);
        (c.anbahnung.clear(), c.vorvertraege.clear());
        let vorher = c.ki_sucher(true, false);
        let k = *vorher.first().expect("somebody looks");
        let (von, p) = (1..c.world.clubs.len()).filter(|&x| x != k).find_map(|x| c.world.clubs[x].squad.first().map(|&p| (x, p))).unwrap();
        let ab = c.naechstes_fenster();
        let a = Anbahnung { p, von, nach: k, preis: 1e6, grund: "leer".into(), fertig: c.abs() + 3, stufe: 0, ab }; // roh
        let ohne: Vec<usize> = vorher.iter().copied().filter(|&x| x != k).collect();
        c.anbahnung.push(a.clone());
        assert_eq!(c.ki_sucher(true, false), ohne, "in talks");
        c.anbahnung.clear();
        c.ki_vorab_abschliessen(&a, ab);
        assert_eq!(c.ki_sucher(true, false), ohne, "signed");
        assert!(c.ki_sucher(false, false).contains(&k), "in the window he may still buy at once");
        // an ordinary deal at once does not count
        c.vorvertraege.clear();
        c.anbahnung.push(Anbahnung { ab: 0, ..a });
        assert_eq!(c.ki_sucher(true, false), vorher);
    }
    /// With the window shut the market signs a few for later and moves nobody; at most one deal a club in each direction,
    /// never past the end of a contract, and in autumn only urgent needs aim at the winter.
    #[test]
    fn markt_ausserhalb_des_fensters() {
        let mut c = karriere(70);
        let teams: Vec<i32> = c.world.players.iter().map(|x| x.team).collect();
        c.anbahnung.clear();
        while c.world.day < WINDOWS[1].0 - 1 { c.ki_markt_tag(); c.world.day += 1; }
        let v: Vec<_> = c.vorvertraege.iter().filter(|v| v.ki_vorab()).cloned().collect();
        assert!(v.len() > 3, "{}", v.len());
        // released and signed free agents apart, everybody is where he was
        assert!((0..teams.len()).all(|p| teams[p] < 0 || c.world.players[p].team < 0 || c.world.players[p].team == teams[p]));
        for x in &v {
            assert!(v.iter().filter(|y| y.von == x.von).count() == 1 && v.iter().filter(|y| y.nach == x.nach).count() == 1);
            assert!(c.vertrag_zu_kurz(x.pid, x.ab).is_none() && x.von != c.own && x.nach != c.own);
        }
        assert!(v.iter().any(|x| x.ab % SEASON_DAYS == WINDOWS[0].0));
        // an old save with talks still open after the window: agreed for the next one, not done with the window shut
        let (mut c, p, von, nach, fee) = einig(100);
        c.vorvertraege.clear();
        for t in 0..40 {
            c.anbahnung = vec![serde_json::from_value(serde_json::json!({ "p": p, "von": von, "nach": nach, "preis": fee, "grund": "leer", "fertig": c.abs() - t })).unwrap()]; // roh
            c.ki_markt_tag();
            assert_eq!(c.world.players[p].team, von as i32);
            if c.fester_wechsel(p).is_some() { return; }
        }
        panic!("never agreed");
    }
}
