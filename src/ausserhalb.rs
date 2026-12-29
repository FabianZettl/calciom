//! Talks about transfers, loans and swaps all year (Fabian 28.12.2026): with the window
//! shut everything can be asked for and agreed, the move itself happens on the day the next one opens. Purchases waited in
//! `Career::geplant` already (wechseltermin.rs); sales and loans in both directions wait there too, and bids for our
//! players come between the windows, more of them shortly before one opens. AI clubs among themselves still trade only in
//! the window.
use crate::game::{Action, Career, Neg, NegState};
use crate::inhalt::t;
use crate::transfer::SAISON_ENDE;
use crate::wechseltermin::tag;
use crate::world::money;

fn zahl(k: &str) -> f32 { crate::regeln::f("transfers", &format!("ausserhalb.{k}")) }
/// The day a loan of `monate` that begins on `ab` ends.
pub fn leihe_ende(ab: u32, monate: u32) -> u32 { ab + (monate as f32 * 30.4) as u32 }

impl Career {
    /// The day a move agreed today is carried out; None: at once.
    pub fn vollzug_am(&self) -> Option<u32> { self.in_window().is_none().then(|| self.naechstes_fenster()) }
    /// His contract runs out before day `ab`: there is nobody left to sell or lend.
    pub fn vertrag_zu_kurz(&self, p: usize, ab: u32) -> Option<String> {
        let pl = &self.world.players[p];
        (pl.team >= 0 && crate::game::abs_day(pl.contract_end, SAISON_ENDE) < ab).then(|| crate::tf!("tf.aus.vertrag", pl.name.clone(), tag(ab)))
    }
    /// The same for a deal agreed today; never in an open window.
    pub fn vertrag_kurz_grund(&self, p: usize) -> Option<String> { self.vertrag_zu_kurz(p, self.vollzug_am()?) }
    pub fn vertrag_kurz(&self, p: usize) -> bool { self.vertrag_kurz_grund(p).is_some() }
    /// He is part of a deal that waits for the window.
    pub fn vorgemerkt(&self, p: usize) -> bool { self.geplant.iter().any(|n| n.pid == p || n.mit_offen && n.mit == Some(p)) }
    /// Why our yes to a bid for him comes too late.
    pub fn verkauf_zu_spaet(&self, p: usize) -> Option<String> {
        if self.world.players[p].team != self.own as i32 { return None; }
        if self.vorgemerkt(p) { return self.schon_vergeben(p); }
        self.vertrag_kurz_grund(p)
    }
    /// On loan, or the loan is agreed.
    pub fn leihe_fest(&self, p: usize) -> bool { self.world.players[p].leihe.is_some() || self.vorgemerkt(p) }
    /// Why our `p` can't be promised to a club on loan.
    pub(crate) fn leihe_weg_grund(&self, p: usize) -> Option<String> {
        let pl = &self.world.players[p];
        if pl.team != self.own as i32 || pl.leihe.is_some() { return Some(t("ui.farm.das_geht_nur_mit_eigenen").into()); }
        self.schon_vergeben(p).or_else(|| self.vertrag_kurz_grund(p))
    }
    /// The next window opens within a few weeks, or one is open.
    pub fn fenster_nah(&self) -> bool { self.vollzug_am().is_none_or(|ab| ab - self.abs() <= zahl("nah_tage") as u32) }
    /// How often bids come today, as a share of the window's.
    pub fn angebot_faktor(&self) -> f32 {
        if self.in_window().is_some() { 1.0 } else { zahl(if self.fenster_nah() { crate::id("nah") } else { crate::id("fern") }) } 
    }
    /// Under an offer for one of ours with the window shut: when he would go.
    pub(crate) fn vollzug_zeile(&self) -> String { self.vollzug_am().map_or(String::new(), |ab| format!("\n\n{}", crate::tf!("tf.aus.zeile", tag(ab)))) }

    /// A sale or a loan is agreed with the window shut: it waits for the day it opens. Returns what was agreed.
    pub(crate) fn vormerken(&mut self, mut n: Neg) -> String {
        let p = n.pid;
        let (name, ab) = (self.world.players[p].name.clone(), self.naechstes_fenster());
        n.kl.ab = ab;
        (n.stage, n.state, n.liegt_bis, n.verein) = (2, NegState::Accepted, 0, self.world.players[p].team);
        let verein = self.world.clubs[if n.verkauf { n.kaeufer } else { n.verein.max(0) as usize }].name.clone();
        let text = match (n.verkauf, n.leihe.is_some()) {
            (true, false) => crate::tf!("tf.aus.verkauf", name.clone(), verein, money(n.fee), tag(ab)),
            (true, true) => crate::tf!("tf.aus.leihe_weg", name.clone(), verein, tag(ab), money(n.fee)),
            _ => crate::tf!("tf.aus.leihe_her", name.clone(), verein, tag(ab), money(n.fee)),
        };
        self.geplant.push(n);
        self.andere_beenden(p);
        self.msg(2, t("ui.game.transferabteilung"), &crate::tf!("tf.geplant_titel", name), &text, Action::None);
        text
    }
    /// He is spoken for: every other talk and offer about him is over.
    pub(crate) fn andere_beenden(&mut self, p: usize) {
        let text = crate::tf!("tf.gt.vorgemerkt", self.world.players[p].name.clone());
        for i in 0..self.negs.len() {
            let n = &mut self.negs[i];
            if n.stage >= 2 || n.pid != p && n.mit != Some(p) { continue; }
            (n.stage, n.state, n.liegt_bis, n.text) = (2, NegState::Rejected, 0, text.clone());
            self.neg_verlauf_pflegen(i);
        }
        for m in self.inbox.iter_mut().filter(|m| !m.done) {
            let um_ihn = match &m.action {
                Action::TransferOffer { pid, .. } => *pid == p,
                Action::Wahl { art, bezug, .. } => bezug.first() == Some(&p) && ["leihe:", "dl:", "klauselfall:"].iter().any(|k| art.starts_with(k)), // roh
                _ => false,
            };
            if um_ihn { m.done = true; m.read = true; m.body += &format!("\n\n{text}"); }
        }
    }
    /// The sale is carried out: the money, the move, the clauses.
    pub(crate) fn verkauf_vollziehen(&mut self, n: &Neg) {
        let jetzt = self.zahlweise_buchen(n.fee, n.kl, true, n.pid, n.kaeufer);
        self.sell(n.pid, n.kaeufer, jetzt);
        self.klauseln_unterschrift(n);
    }
    /// Why the other club can't take him on the day: the money is gone or its squad is full.
    fn abnehmer_hindernis(&self, n: &Neg) -> Option<String> {
        let k = &self.world.clubs[n.kaeufer];
        let (name, kn) = (self.world.players[n.pid].name.clone(), k.name.clone());
        let heute = crate::klauseln::sofort(n.fee, &n.kl);
        // the same credit as for a move between AI clubs (kimarkt.rs)
        if heute > 0.0 && k.balance + self.world.revenue(n.kaeufer) * 0.1 < heute { return Some(crate::tf!("tf.aus.geld", kn, name)); }
        (k.squad.len() >= crate::fl27::PLAETZE).then(|| crate::tf!("tf.aus.platz", kn, name))
    }
    /// The day has come for a sale or a loan of ours.
    pub(crate) fn vorgemerkt_ausfuehren(&mut self, n: &Neg) {
        let (p, k) = (n.pid, n.kaeufer);
        if let Some(text) = self.abnehmer_hindernis(n) { self.geplant_absagen(p, &text); return; }
        let (name, kn) = (self.world.players[p].name.clone(), self.world.clubs[k].name.clone());
        let (titel, text) = match n.leihe {
            None => { self.verkauf_vollziehen(n); (crate::tf!("tf.aus.weg_titel", name.clone(), kn.clone()), crate::tf!("tf.aus.vollzogen", name, kn, money(n.fee))) }
            Some(_) if n.leih_anteil <= 0.0 => (crate::tf!("ui.transfer.wird_verliehen", name), self.partnerleihe(p, k, n.live.spielzeit)),
            Some((_, kauf, preis)) => {
                if let Err(e) = self.leihe_an(p, k, n.fee, n.leih_anteil, n.live.spielzeit) { self.geplant_absagen(p, &e); return; }
                if let Some(l) = self.world.players[p].leihe.as_mut().filter(|_| kauf > 0) { (l.option, l.pflicht) = (preis, kauf == 2); }
                (crate::tf!("ui.transfer.wird_verliehen", name.clone()), crate::tf!("ui.leihe.ok", name, kn))
            }
        };
        self.msg(2, t("ui.game.transferabteilung"), &titel, &text, Action::None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{testwelt, WINDOWS};
    const WINTER: u32 = WINDOWS[1].0;
    /// 1 July after the first season.
    const SOMMER: u32 = crate::date::SEASON_DAYS;

    /// Our club on day `tag`, instant answers, money everywhere; `p` is one of ours who would go, with years left.
    fn karriere(tag: u32) -> (Career, usize) {
        let mut c = Career::new(testwelt(7), 0, "Test"); // roh
        c.world.day = tag;
        c.verhandlungstempo = 0;
        (c.transfer_budget, c.gehalt_plus) = (1e9, 1e9);
        for k in &mut c.world.clubs { k.balance = 1e9; }
        let p = c.squad()[5];
        c.world.players[p].ps.schub = 200.0;
        c.world.players[p].contract_end = c.world.season + 3;
        c.inbox.clear();
        (c, p)
    }
    fn gebot(c: &mut Career, p: usize, k: usize, fee: f64) -> usize {
        c.msg(2, "x", "Bid", "x", Action::TransferOffer { pid: p, club: k, fee });
        0
    }
    fn geld(c: &Career, k: usize) -> (f64, f64, f64) { (c.club().balance, c.transfer_budget, c.world.clubs[k].balance) }
    fn neu_laden(c: &Career) -> Career { serde_json::from_str(&serde_json::to_string(c).unwrap()).unwrap() }

    /// Our yes to a bid with the window shut: he plays on, no money moves, every other bid is off; on the first day of
    /// the window he goes and the fee is paid once. Also through a save, and out of the talks.
    #[test]
    fn verkauf_wartet_auf_das_fenster() {
        for im_gespraech in [false, true] {
            let (mut c, p) = karriere(100);
            let vor = geld(&c, 1);
            gebot(&mut c, p, 2, 9e6);
            let andere = c.verkauf_verhandeln(p, 3, 6e6);
            if im_gespraech {
                let i = c.verkauf_verhandeln(p, 1, 5e6);
                c.neg_annehmen(i);
                assert!(c.negs[i].stage == 2 && c.negs[i].state == NegState::Accepted && c.negs[i].text.contains(&tag(WINTER)), "{}", c.negs[i].text);
            } else {
                let i = gebot(&mut c, p, 1, 5e6);
                let id = c.inbox[i].id;
                c.answer(i, true, 0);
                assert!(c.inbox.iter().find(|m| m.id == id).unwrap().body.contains(&tag(WINTER)), "the day stands in the answer");
            }
            assert!(c.world.players[p].team == 0 && c.squad().contains(&p) && geld(&c, 1) == vor);
            assert!(c.negs[andere].stage == 2 && c.inbox.iter().all(|m| m.done || !matches!(m.action, Action::TransferOffer { .. })), "nobody else bids any more");
            let w = c.fester_wechsel(p).unwrap();
            assert_eq!((w.nach, w.ab, w.art), (1, WINTER, crate::wechseltermin::Art::Verkauf));
            assert!(c.vereinbarte().iter().any(|v| v.p == p && v.art == 1 && v.verein == 1 && !v.leihe));
            assert_eq!(c.kauf_budget(), c.transfer_budget, "money to come is not reserved");
            // a second yes and a loan are refused
            let i = gebot(&mut c, p, 2, 9e6);
            c.answer(i, true, 0);
            assert!(c.geplant.len() == 1 && c.leihe_abgeben(p).is_err() && c.open_neg(p).is_err());
            let mut c = neu_laden(&c);
            c.geplante_wechsel();
            assert_eq!(c.world.players[p].team, 0, "still shut");
            c.world.day = WINTER;
            for _ in 0..2 {
                c.geplante_wechsel();
                assert!(c.world.players[p].team == 1 && !c.squad().contains(&p) && c.world.clubs[1].squad.contains(&p));
                assert_eq!(geld(&c, 1), (vor.0 + 5e6, vor.1 + 2.5e6, vor.2 - 5e6));
            }
        }
    }
    /// A save from before, made on the last day of the window: a sale, a loan and a purchase under discussion, a bid and a
    /// loan offer due tonight. It loads, the talks go on into the next window, the messages end as their text said.
    #[test]
    fn alter_stand_am_fensterende() {
        let (mut c, p) = karriere(WINDOWS[0].1);
        c.verhandlungstempo = 1;
        let (heute, verkauf) = (c.abs(), c.verkauf_verhandeln(p, 1, 5e6));
        let kauf = c.world.clubs[2].squad[12];
        c.world.players[kauf].contract_end = c.world.season + 3;
        let kauf = c.neg_anlegen(kauf);
        let leihe = (0..c.world.players.len()).find_map(|q| (c.world.players[q].team > 0 && c.world.players[q].contract_end > c.world.season + 1).then(|| c.leihanfrage(q, 12, 0).ok()).flatten()).unwrap();
        let (q, r) = (c.squad()[6], c.squad()[7]);
        let gebot = { gebot(&mut c, q, 1, 1e6); c.inbox[0].id };
        c.leihangebot_senden(r, 1, 0.5, false);
        let angebot = c.inbox[0].id;
        for m in c.inbox.iter_mut().filter(|m| [gebot, angebot].contains(&m.id)) { m.frist = heute; }
        let mut v = serde_json::to_value(&c).unwrap();
        for n in v["negs"].as_array_mut().unwrap() { n.as_object_mut().unwrap().remove("leih_anteil").unwrap(); } // roh
        let datei = std::env::temp_dir().join(format!("calciom-fensterende-{}.json", std::process::id()));
        std::fs::write(&datei, serde_json::to_vec(&v).unwrap()).unwrap();
        let d = crate::game::load(&datei);
        let _ = std::fs::remove_file(&datei);
        let mut d = d.unwrap();
        d.negotiations(None);
        d.world.day += 1;
        d.posteingang_tag();
        for i in [verkauf, kauf, leihe] { assert!(d.negs[i].stage < 2, "{}", d.negs[i].text); }
        for id in [gebot, angebot] { let m = &d.inbox[d.msg_platz(id, 0)]; assert!(m.id == id && m.done, "{}", m.title); }
        assert!([p, q, r].iter().all(|&x| d.world.players[x].team == 0 && d.world.players[x].leihe.is_none()), "nobody left without a yes");
        d.neg_annehmen(verkauf);
        assert_eq!(d.fester_wechsel(p).map(|w| w.ab), Some(WINTER));
    }
    /// The window shuts on open talks: they go on and end in a move for the next one; not when his contract ends first.
    #[test]
    fn gespraeche_ueberleben_den_fensterschluss() {
        for (schluss, naechstes) in [(WINDOWS[0].1, WINTER), (WINDOWS[1].1, SOMMER)] {
            let (mut c, p) = karriere(schluss);
            let i = c.verkauf_verhandeln(p, 1, 5e6);
            let m = gebot(&mut c, p, 2, 5e6);
            assert!(c.inbox[m].frist >= c.abs() + 5, "the bid stays open past the evening");
            c.negotiations(None);
            assert_eq!(c.negs[i].stage, 0);
            c.world.day += 1;
            c.neg_annehmen(i);
            assert_eq!(c.fester_wechsel(p).map(|w| w.ab), Some(naechstes), "{}", c.negs[i].text);
        }
        let (mut c, p) = karriere(WINDOWS[1].1);
        c.world.players[p].contract_end = c.world.season;
        let i = c.verkauf_verhandeln(p, 1, 5e6);
        c.negotiations(None);
        assert!(c.negs[i].state == NegState::Rejected && c.negs[i].text.contains(&tag(SOMMER)), "{}", c.negs[i].text);
        c.world.day += 1;
        let m = gebot(&mut c, p, 2, 5e6);
        c.answer(m, true, 0);
        assert!(c.geplant.is_empty() && c.world.players[p].team == 0, "no sale of an expiring contract");
        c.world.players[p].ps.leihliste = true;
        for _ in 0..60 { c.leihangebote_tag(); c.angebote_woche(); c.world.day += 1; }
        assert!(!c.inbox.iter().any(|m| m.day > WINDOWS[1].1 + 1 && matches!(&m.action, Action::TransferOffer { pid, .. } if *pid == p) || m.action_art() == Some("leihe")), "and nobody asks for him");
    }
    /// What can go wrong before the day: each calls the sale off with a message, he stays and can be sold again.
    #[test]
    fn geplatzt_und_wieder_frei() {
        for fall in 0..4 {
            let (mut c, p) = karriere(100);
            let m = gebot(&mut c, p, 1, 5e6);
            c.answer(m, true, 0);
            let vor = c.inbox.len();
            c.world.day = WINTER;
            match fall {
                0 => c.world.clubs[1].balance = -1e9,
                1 => { while c.world.clubs[1].squad.len() < crate::fl27::PLAETZE { c.world.clubs[1].squad.push(0); } }
                2 => { c.world.clubs[0].squad.retain(|&x| x != p); c.world.players[p].team = -2; }
                _ => { c.world.clubs[0].squad.retain(|&x| x != p); c.world.players[p].team = -1; }
            }
            let kasse = c.club().balance;
            c.geplante_wechsel();
            assert!(c.geplant.is_empty() && c.inbox.len() == vor + 1 && c.club().balance == kasse, "case {fall}");
            if fall < 2 { assert!(c.world.players[p].team == 0 && c.squad().contains(&p) && c.verkauf_gesperrt(p).is_none(), "case {fall}"); }
        }
        // an injury does not undo a signed deal
        let (mut c, p) = karriere(100);
        let m = gebot(&mut c, p, 1, 5e6);
        c.answer(m, true, 0);
        c.world.players[p].inj = 90;
        c.world.day = WINTER;
        c.geplante_wechsel();
        assert_eq!(c.world.players[p].team, 1);
    }
    /// The coach leaves: the club carries the sale out by itself.
    #[test]
    fn trainer_geht_verkauf_bleibt() {
        let (mut c, p) = karriere(100);
        let m = gebot(&mut c, p, 1, 5e6);
        c.answer(m, true, 0);
        c.switch_club(4, 1e6);
        assert!(c.geplant.is_empty() && c.world.players[p].team == 0);
        let vor = (c.world.clubs[0].balance, c.world.clubs[1].balance, c.club().balance);
        c.world.day = WINTER;
        c.vorvertraege_faellig();
        assert_eq!(c.world.players[p].team, 1);
        assert_eq!((c.world.clubs[0].balance, c.world.clubs[1].balance, c.club().balance), (vor.0 + 5e6, vor.1 - 5e6, vor.2));
        assert!(c.world.players[p].contract_end >= c.world.season);
    }
    /// One of ours goes on loan: agreed in autumn or spring, away from the first day of the window until the season ends.
    /// One that begins on 1 July lasts the whole season to come, not four weeks.
    #[test]
    fn leihe_weg_wartet() {
        for (heute, ab) in [(100, WINTER), (250, SOMMER)] {
            let (mut c, p) = karriere(heute);
            let ja = |c: &mut Career| (1..60).find(|&k| c.leihe_will(p, k, true)).expect("a club he would join");
            let k = ja(&mut c);
            let vor = geld(&c, k);
            let text = c.leihe_antwort(&format!("{k}:200000:80:1:4000000:0"), p, "ja");
            assert!(text.contains(&tag(ab)), "{text}");
            assert!(c.world.players[p].team == 0 && c.world.players[p].leihe.is_none() && c.leihe_fest(p) && geld(&c, k) == vor);
            assert!(c.vereinbarte().iter().any(|v| v.p == p && v.leihe && v.art == 1));
            c.leihe_antwort(&format!("{k}:200000:80:1"), p, "ja");
            assert_eq!(c.geplant.len(), 1, "once");
            (c.world.season, c.world.day) = (ab / 365, ab % 365);
            c.geplante_wechsel();
            let l = c.world.players[p].leihe.clone().expect("on loan");
            assert_eq!((c.world.players[p].team, l.von, l.option, l.pflicht, l.anteil), (k as i32, 0, 4e6, false, 0.8));
            assert_eq!((geld(&c, k).0 - vor.0, l.bis), (2e5, c.world.season));
            c.world.season = 0;
            c.leihen_ende();
            assert_eq!(c.world.players[p].team == 0, ab == WINTER, "the first season's end brings him back only from a winter loan");
            c.world.season = 1;
            c.leihen_ende();
            assert_eq!(c.world.players[p].team, 0, "the next one from the summer's too");
        }
    }
    /// The same to our farm team, by its own terms.
    #[test]
    fn leihe_an_farmteam_wartet() {
        let (mut c, p) = karriere(100);
        c.world.koops.retain(|k| k.haupt != 0 && k.partner != 0);
        c.koop_schliessen(1, 0.0, 0, false, 1).unwrap();
        while c.leihe_an_partner(p, 1, true).is_err() { c.world.day += 1; assert!(c.world.day < WINTER); }
        let q = c.squad()[6];
        c.world.players[q].contract_end = c.world.season + 3;
        assert!(c.leihe_an_partner(q, 1, true).is_err(), "the one place is taken");
        assert_eq!(c.world.players[p].team, 0);
        c.world.day = WINTER;
        c.geplante_wechsel();
        assert!(c.world.players[p].team == 1 && c.world.players[p].leihe.as_ref().is_some_and(|l| l.von == 0 && l.spielzeit));
    }
    /// A loan to us: asked for and agreed with the window shut, the fee is set aside and paid on the day.
    #[test]
    fn leihe_her_wartet() {
        let (mut c, _) = karriere(100);
        let (p, i) = (0..c.world.players.len()).find_map(|p| {
            if c.world.players[p].team <= 0 || c.world.players[p].contract_end < c.world.season + 2 || c.kaderregel_verstoss(0, p).is_some() { return None; }
            c.leihanfrage(p, 12, 1).ok().map(|i| (p, i))
        }).expect("somebody to borrow");
        assert!(c.termin_text(&c.negs[i]).is_some_and(|x| x.contains(&tag(WINTER))), "the talks name the day");
        c.leihe_verein_einig(i, 3e5);
        c.world.players[p].ovr = c.club().level + 3.0;
        c.leihe_spieler(i, true);
        assert!(c.negs[i].state == NegState::Accepted, "{}", c.negs[i].text);
        let von = c.world.players[p].team;
        assert!(von > 0 && c.geplant.len() == 1 && c.transfer_frei() == 1e9 - 3e5 && c.transfer_budget == 1e9);
        assert!(c.vereinbarte().iter().any(|v| v.p == p && v.leihe && v.art == 0));
        c.world.day = WINTER;
        for _ in 0..2 { c.geplante_wechsel(); }
        let l = c.world.players[p].leihe.clone().expect("here on loan");
        assert_eq!((c.world.players[p].team, l.von as i32, l.bis_tag, c.transfer_budget), (0, von, leihe_ende(WINTER, 12), 1e9 - 3e5));
        assert!(l.option > 0.0);
    }
    /// The money for the loan is gone on the day: it is off, nobody pays.
    #[test]
    fn leihe_her_ohne_geld() {
        let (mut c, _) = karriere(100);
        let p = c.world.clubs[1].squad[5];
        let i = c.neg_anlegen(p);
        (c.negs[i].leihe, c.negs[i].fee) = (Some((12, 0, 0.0)), 3e5);
        let n = c.negs.remove(i);
        c.vormerken(n);
        (c.transfer_budget, c.world.day) = (0.0, WINTER);
        c.geplante_wechsel();
        assert!(c.geplant.is_empty() && c.world.players[p].team == 1 && c.world.players[p].leihe.is_none());
    }
    /// A swap in answer to a bid, agreed with the window shut: both stay until it opens, then both go.
    #[test]
    fn gegentausch_wartet() {
        let (mut c, p) = karriere(100);
        let (i, q, k) = (1..c.world.clubs.len()).find_map(|k| {
            if c.world.clubs[k].squad.len() <= 22 || c.tausch_sperre(p, k).is_some() { return None; }
            let q = c.tausch_auswahl(k).into_iter().rev().find(|&q| c.world.players[q].contract_end > c.world.season + 1 && c.tausch_wunsch_grund(p, q).is_none())?;
            Some((c.verkauf_verhandeln(p, k, 5e6), q, k))
        }).expect("somebody to swap");
        let j = c.gegentausch(i, q).unwrap();
        c.neg_einig(j, 1e6);
        (c.negs[j].med, c.negs[j].gate) = (true, true);
        c.neg_einig(j, 1000.0);
        assert!(c.negs[j].state == NegState::Accepted && c.negs[i].stage == 2, "{}", c.negs[j].text);
        assert_eq!((c.world.players[p].team, c.world.players[q].team, c.geplant.len()), (0, k as i32, 1));
        c.world.day = WINTER;
        c.geplante_wechsel();
        assert_eq!((c.world.players[p].team, c.world.players[q].team, c.transfer_budget), (k as i32, 0, 1e9 - 1e6));
    }
    /// Bids between the windows: some, clearly fewer than in one, more in the last weeks before it opens.
    #[test]
    fn anfragen_zwischen_den_fenstern() {
        let zaehlen = |von: u32, leihe: bool| -> usize {
            let (mut c, _) = karriere(von);
            let l: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].ovr >= 55.0).take(12).collect();
            for &p in &l { c.world.players[p].contract_end = c.world.season + 3; }
            let mut n = 0;
            for w in 0..60 {
                // one player at a time: at most two bids a week
                let p = l[w % l.len()];
                for &q in &l { c.world.players[q].listed = q == p && !leihe; c.world.players[q].ps.leihliste = q == p && leihe; }
                c.inbox.clear();
                c.world.season = w as u32;
                c.world.players[p].contract_end = c.world.season + 3;
                if leihe { c.leihangebote_tag(); } else { c.angebote_woche(); }
                n += c.inbox.iter().filter(|m| m.day == von && (m.action_art() == Some("leihe") || matches!(m.action, Action::TransferOffer { pid, .. } if pid == p))).count();
            }
            n
        };
        for leihe in [false, true] {
            let (fern, nah, offen) = (zaehlen(80, leihe), zaehlen(WINTER - 10, leihe), zaehlen(WINTER + 10, leihe));
            assert!(fern < nah && nah < offen && nah > 0, "loan {leihe}: {fern} {nah} {offen}");
        }
    }
    /// Measurement: offers per month for one player on both lists, in the window only (before) and all year. The days and hooks are
    /// those of `end_day`; every player of the squad is listed on his own, over three seasons.
    #[test]
    #[ignore]
    fn anfragen_messen() {
        for an in [false, true] {
            let (mut c, _) = karriere(0);
            let l: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].ovr >= 55.0 && c.world.players[p].leihe.is_none()).collect();
            let mut m = [[0u32; 2]; 12];
            for (saison, &p) in (0..3).flat_map(|s| l.iter().map(move |p| (s, p))) {
                c.world.season = saison;
                c.inbox.clear();
                for &q in &l { let pl = &mut c.world.players[q]; (pl.listed, pl.ps.leihliste, pl.contract_end) = (q == p, q == p, saison + 3); }
                for tag in 0..365u32 {
                    c.world.day = tag;
                    match c.in_window() { Some((a, _)) if (tag - a) % 7 == 3 => c.angebote_woche(), None if an && tag % 7 == 3 => c.angebote_woche(), _ => {} }
                    if tag % 3 == 1 && (an || c.in_window().is_some()) { c.leihangebote_tag(); }
                    for x in c.inbox.drain(..) {
                        let art = match &x.action { Action::TransferOffer { pid, .. } if *pid == p => 0, Action::Wahl { art, .. } if art.starts_with("leihe:") => 1, _ => continue }; // roh
                        m[((tag as f32 / 30.4) as usize).min(11)][art] += 1;
                    }
                }
            }
            for art in 0..2 { println!("all year {an} {} Jul..Jun: {}", ["bids", "loans"][art], m.iter().map(|x| format!("{:.2}", x[art] as f32 / (3 * l.len()) as f32)).collect::<Vec<_>>().join(" ")); }
        }
    }
}
