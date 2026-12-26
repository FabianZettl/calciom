//! Live negotiations (Fabian 25.12.): the first offer to a club or player waits for its answer at the set pace, after that
//! both sit at the same table: every answer comes at once, in the words of the other side, and the talk can be paused and
//! picked up again as it was. The rounds themselves are the ones of game.rs (`submit_neg_runde`); with the switch
//! "live_verhandlung" off nothing here has a say.
use crate::game::{Career, Neg, NegState};
use crate::inhalt::t;
use crate::world::money;
use serde::{Deserialize, Serialize};

/// What a live talk remembers besides the round model.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Live {
    /// Paused by us: the next time the talk opens, the other side picks it up where it was.
    pub pause: bool,
    /// Text keys used in this talk: no sentence comes twice.
    pub saetze: Vec<String>,
    /// The mood this stage began with, why it is as it is now (ui.live.grund.*), and what our last offer was worth to them.
    pub start: f32,
    pub grund: String,
    pub letzt: Option<f64>,
    /// The trade on the table (handel.rs), what we turned down already, whether they insist on it, the trade we suggest with
    /// the next offer, and our word on playing time (given when the contract is signed).
    pub paket: Option<crate::handel::Paket>,
    pub nein: Vec<u8>,
    pub fest: bool,
    pub vorschlag: u8,
    pub spielzeit: bool,
}
fn s(k: &str) -> f32 { crate::regeln::f("amtisch", &format!("stimmung.{k}")) }

impl Neg {
    /// The first answer of this stage is there (or their bid was the first offer): from now on both talk directly.
    pub fn im_gespraech(&self) -> bool { self.stage < 2 && (self.verkauf || self.gegentausch() && self.stage == 0 || self.gesendet.starts_with(&format!("{}|", self.stage))) }
    /// Whose sentences: the selling club, the buyer, the club in a swap, the player's side.
    fn seite(&self) -> &'static str {
        if self.verkauf { crate::id("kaeufer") } else if self.stage == 1 { crate::id("spieler") } else if self.gegentausch() { crate::id("tausch") } else { crate::id("verein") }
    }
}

impl Career {
    pub fn live_an(&self) -> bool { self.feature("live_verhandlung") }
    /// This talk is live: the other side answers at once.
    pub fn ist_live(&self, n: &Neg) -> bool { self.live_an() && n.im_gespraech() }
    /// A variant of `basis` that was not used in this talk yet.
    pub(crate) fn satz(&mut self, i: usize, basis: &str) -> String {
        let frei = |c: &Career| (0..crate::inhalt::varianten(basis)).any(|k| !c.negs[i].live.saetze.contains(&crate::inhalt::variante_key(basis, k)));
        if !frei(self) { let kopf = format!("{basis}."); self.negs[i].live.saetze.retain(|x| !x.starts_with(&kopf)); }
        let genutzt = self.negs[i].live.saetze.clone();
        let salz = self.world.players[self.negs[i].pid].id.to_string();
        let k = self.vkey_ohne(basis, &genutzt.iter().map(|x| x.as_str()).collect::<Vec<_>>(), &salz);
        self.negs[i].live.saetze.push(k.clone());
        k
    }
    /// How the answer opens: warm, matter-of-fact or annoyed, as they are.
    fn auftakt(&mut self, i: usize) -> String {
        let l = self.laune(&self.negs[i]);
        let basis = if l >= 3 { "ui.live.auftakt_gut" } else if l <= 1 { "ui.live.auftakt_schlecht" } else { "ui.live.auftakt" }; // roh
        let frei = (0..crate::inhalt::varianten(basis)).any(|k| !self.negs[i].live.saetze.contains(&crate::inhalt::variante_key(basis, k)));
        self.satz(i, if frei { basis } else { "ui.live.auftakt" }) // roh
    }
    // ------------------------------------------------------------ mood
    /// Do we know how he felt before the talk? Our own players, clubs, and whoever is scouted.
    fn laune_bekannt(&self, n: &Neg) -> bool { n.stage == 0 || n.renew || self.know_of(n.pid) >= crate::regeln::f("scouting", "wissen.bericht_ab") / 100.0 }
    /// The mood as shown, 0 fed up … 4 very friendly. Of a player nobody scouted only what the talk itself has changed.
    pub fn laune(&self, n: &Neg) -> usize {
        let x = n.ph.as_ref().map_or(0.0, |ph| ph.beziehung) - if self.laune_bekannt(n) { 0.0 } else { n.live.start };
        if x <= -2.0 { 0 } else if x <= -0.75 { 1 } else if x < 0.75 { 2 } else if x < 2.0 { 3 } else { 4 }
    }
    /// "Mood: open · you took a fair step towards them".
    pub fn laune_zeile(&self, n: &Neg) -> String {
        let grund = match n.live.grund.as_str() { "" => crate::id("neutral"), "zuwenig" if n.verkauf => "zuviel", g => g }; // roh
        crate::tf!("ui.live.stimmung", t(&format!("ui.live.laune.{}", self.laune(n))), t(&format!("ui.live.grund.{grund}")))
    }
    /// A new counterpart: the mood it comes with, from its character, our relation (in the phase already) and, for our own
    /// players, whether we kept our word to him.
    pub(crate) fn live_beginn(&mut self, i: usize) {
        if !self.live_an() { return; }
        let n = &self.negs[i];
        let Some(ph) = n.ph.as_ref() else { return };
        let wort = if n.renew { ((self.vertrauen(n.pid) - crate::regeln::f("gespraeche", "motor.vertrauen_start")) / s("vertrauen_je")).clamp(-s("vertrauen_max"), s("vertrauen_max")) } else { 0.0 };
        let d = s(&format!("start.{}", ph.charakter)) + wort;
        let grund = if !self.laune_bekannt(n) { "unbekannt" } else if wort <= -0.5 { "wort" } else if wort >= 0.5 { "vertrauen" } // roh
            else if ph.beziehung.abs() < 0.75 { "neutral" } // roh
            else { match (n.stage == 0, ph.beziehung > 0.0) { (true, true) => "verein_gut", (true, false) => "verein_schlecht", (false, true) => "zufrieden", (false, false) => "unzufrieden" } }; // roh
        let n = &mut self.negs[i];
        let Some(ph) = n.ph.as_mut() else { return };
        ph.laune(d);
        (n.live.start, n.live.grund, n.live.letzt) = (ph.beziehung, grund.into(), None);
        (n.live.paket, n.live.nein, n.live.fest, n.live.vorschlag) = (None, vec![], false, 0);
    }
    /// The mood moves by one or more reasons; the strongest is the one named. Bad news hits a hardliner harder.
    pub(crate) fn laune_aendern(&mut self, i: usize, gruende: &[&str]) {
        let n = &mut self.negs[i];
        let Some(ph) = n.ph.as_mut() else { return };
        let w = |g: &str| { let x = s(g); if x < 0.0 { x * s(&format!("aerger.{}", ph.charakter)) } else { x } };
        let Some(erster) = gruende.iter().max_by(|a, b| w(a).abs().total_cmp(&w(b).abs())) else { return };
        n.live.grund = erster.to_string();
        let d = gruende.iter().map(|g| w(g)).sum();
        ph.laune(d);
    }
    /// After a round of ours: what our offer (`wert`, clauses counted in) and manner did to the mood. `n` is the talk as it
    /// was before, `argument` how the coach's argument worked.
    pub(crate) fn live_stimmung(&mut self, i: usize, n: &Neg, wert: f64, fall: &str, argument: f32) {
        if !self.live_an() || self.negs[i].stage != n.stage { return; }
        let Some(ph) = n.ph.as_ref() else { return };
        let schritt = match (n.live.letzt, ph.gegen) {
            _ if fall == "druck" => "geplatzt", // roh
            _ if fall == "unernst" => "unernst", // roh
            (Some(alt), _) if wert < alt - 1.0 => "rueckzug", // roh
            (Some(alt), Some(ziel)) => if wert >= ziel || wert - alt >= (ziel - alt) * s("schritt_ab") as f64 { "fair" } else { "stillstand" }, // roh
            _ if fall != "zuwenig" && (ph.ziel - wert) / ph.skala <= s("erstes_ab") as f64 => "fair", // roh
            _ => "zuwenig", // roh
        };
        let mut g: Vec<&str> = vec![schritt];
        if schritt != "geplatzt" && crate::verhandlung::handlungen_t()[n.handlung as usize].0 == crate::id("druck") { g.push(crate::id("druck")); } // roh
        if argument != 0.0 { g.push(if argument > 0.0 { "argument_gut" } else { "argument_schlecht" }); } // roh
        if self.handel_runde(i, n) { g.push("zusage"); } // roh
        self.negs[i].live.letzt = Some(wert);
        self.laune_aendern(i, &g);
    }
    /// The figure the other side has named, in its words; None before there is one.
    pub(crate) fn neg_stand(n: &Neg) -> Option<String> { n.gefordert().then(|| if n.gegentausch() && n.stage == 0 { crate::tauschangebot::ausgleich(n.counter) } else { money(n.counter) }) }
    /// The answer of a live round in the words of the other side.
    pub(crate) fn live_antwort(&mut self, i: usize, fall: &str) {
        let n = &self.negs[i];
        if n.stage >= 2 || !self.live_an() { return; }
        let (seite, stand, name) = (n.seite(), Career::neg_stand(n).unwrap_or_default(), self.world.players[n.pid].name.clone());
        let (verkauf, renew, jahre) = (n.verkauf, n.renew, self.wunsch_jahre(n.pid, n.renew));
        let text = match fall {
            "gegen" => { let (a, b) = (self.auftakt(i), self.satz(i, &format!("ui.live.gegen.{seite}"))); format!("{} {}", t(&a), crate::tf!(&b, stand)) } // roh
            "letztes" => { let k = self.satz(i, "ui.live.letztes"); crate::tf!(&k, stand) } // roh
            "zuwenig" => { let k = self.satz(i, if verkauf { "ui.live.zutief" } else { "ui.live.zuwenig" }); t(&k).to_string() } // roh
            "laufzeit" => { let k = self.satz(i, if renew { "ui.live.laufzeit_plus" } else { "ui.live.laufzeit" }); crate::tf!(&k, name, jahre) } // roh
            "veto" | "ausstieg" => { let k = self.satz(i, &format!("ui.live.{fall}")); crate::tf!(&k, name) } // roh
            _ => { let k = self.satz(i, &format!("ui.live.{fall}")); t(&k).to_string() }
        };
        self.negs[i].text = text;
        // and what they would take instead
        let dazu = match fall { "gegen" => self.handel_neu(i), "ausstieg" => self.handel_fest(i), _ => None }; // roh
        if let Some(s) = dazu { let n = &mut self.negs[i]; n.text = format!("{} {s}", n.text); }
    }
    /// We pause the talk: patience, mood and everything on the table stay; it can go on until its deadline.
    pub fn neg_pause(&mut self, i: usize) {
        let n = &mut self.negs[i];
        if n.stage >= 2 || n.live.pause { return; }
        n.live.pause = true;
        let tag = crate::date::short(n.ends / crate::date::SEASON_DAYS, n.ends % crate::date::SEASON_DAYS);
        n.verlauf.push((2, crate::tf!("ui.live.pause_notiz", tag)));
    }
    /// Back at the table after a pause.
    pub fn neg_weiter(&mut self, i: usize) {
        if !std::mem::take(&mut self.negs[i].live.pause) || self.negs[i].stage >= 2 || self.negs[i].state != NegState::Counter { return; }
        self.negs[i].text = match Career::neg_stand(&self.negs[i]) {
            Some(s) => { let k = self.satz(i, "ui.live.wieder"); crate::tf!(&k, s) }
            None => { let k = self.satz(i, "ui.live.wieder_ohne"); t(&k).to_string() }
        };
    }
    /// We end the talk for good. Once rounds were played there is no fresh start the next day with full patience.
    pub fn neg_beenden(&mut self, i: usize) {
        let sperre = self.live_sperre(i);
        let n = &mut self.negs[i];
        (n.stage, n.state, n.liegt_bis) = (2, NegState::Rejected, 0);
        n.text = if sperre { crate::tf!("ui.live.beendet", crate::verhandlung::ABKUEHL_TAGE) } else { t("ui.pages.du_hast_die_gespraeche_beendet").into() };
    }
    /// The other side needs time before new talks, as after a breakdown (a sale can't be opened by us anyway).
    pub(crate) fn live_sperre(&mut self, i: usize) -> bool {
        let n = &self.negs[i];
        if !self.live_an() || n.round == 0 || n.verkauf { return false; }
        let (p, bis) = (n.pid, self.abs() + crate::verhandlung::ABKUEHL_TAGE);
        self.mensch.neg_sperre.retain(|x| x.0 != p);
        self.mensch.neg_sperre.push((p, bis));
        true
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    /// A career in an open window with the default pace and money enough: only the rule under test decides.
    pub(crate) fn karriere() -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.day = 5;
        c.verhandlungstempo = crate::game::TEMPO_NEU;
        c.transfer_budget = 1e12; // many talks at once: what is promised in one is not free for the next (kaufsperre.rs)
        c.gehalt_plus = 1e9;
        c.world.clubs[0].balance = 1e12;
        c
    }
    /// The day the answer is due has come.
    pub(super) fn antwort_abwarten(c: &mut Career, i: usize) { c.world.day += c.negs[i].liegt_bis - c.abs(); c.negotiations(None); }
    /// Purchase talks whose first answer is there and which go on (a figure of theirs on the table).
    fn im_gespraech(c: &mut Career, wie_viele: usize) -> Vec<usize> {
        let mut l = vec![];
        let alle: Vec<usize> = c.world.clubs[1..].iter().flat_map(|k| k.squad.clone()).collect();
        for p in alle {
            if l.len() >= wie_viele { break; }
            let Ok(i) = c.open_neg(p) else { continue };
            c.negs[i].fee = c.negs[i].ask * 0.86;
            c.submit_neg(i);
            assert!(c.negs[i].liegt_bis > 0, "the first offer waits");
            l.push(i);
        }
        let i = l[0];
        antwort_abwarten(c, i);
        l.retain(|&i| c.negs[i].stage == 0 && c.negs[i].counter > 0.0 && c.negs[i].state == NegState::Counter);
        assert!(!l.is_empty());
        l
    }

    #[test]
    fn erst_warten_dann_live() {
        for an in [true, false] {
            let mut c = karriere();
            c.set_feature("live_verhandlung", an);
            let i = im_gespraech(&mut c, 12)[0];
            assert_eq!(c.ist_live(&c.negs[i]), an);
            let runde = c.negs[i].round;
            c.negs[i].fee = c.negs[i].counter * 0.99;
            c.submit_neg(i);
            assert_eq!((c.negs[i].liegt_bis == 0, c.negs[i].round > runde || c.negs[i].stage > 0), (an, an), "off: every offer waits, as before");
            // agreed with the club: the first offer to the player waits again, the second does not
            c.negs[i].liegt_bis = 0;
            if c.negs[i].stage == 0 { c.neg_annehmen(i); }
            assert_eq!(c.negs[i].stage, 1);
            c.negs[i].wage = c.negs[i].need * 0.8;
            c.submit_neg(i);
            assert!(c.negs[i].liegt_bis > 0 && !c.negs[i].im_gespraech());
            antwort_abwarten(&mut c, i);
            assert!(c.negs[i].stage == 1 && c.negs[i].im_gespraech(), "{}", c.negs[i].text);
            c.negs[i].wage = c.negs[i].need * 0.81;
            c.negs[i].state = NegState::Counter;
            c.submit_neg(i);
            assert_eq!(c.negs[i].liegt_bis == 0, an);
        }
    }
    /// Their bid is the first offer: our counter is answered at once, also with a swap; without the switch it waits.
    #[test]
    fn gebot_fuer_unseren_ist_live() {
        for an in [true, false] {
            let mut c = karriere();
            c.set_feature("live_verhandlung", an);
            let p = c.squad()[4];
            c.world.players[p].ps.schub = 200.0;
            let k = (1..c.world.clubs.len()).find(|&k| c.verkauf_verweigert(p, k).is_none() && c.tausch_auswahl(k).into_iter().any(|q| c.tausch_wunsch_grund(p, q).is_none())).unwrap();
            let i = c.verkauf_verhandeln(p, k, 5e6);
            let q = c.tausch_auswahl(k).into_iter().find(|&q| c.tausch_wunsch_grund(p, q).is_none()).unwrap();
            let j = c.gegentausch(i, q).unwrap();
            for i in [i, j] { c.submit_neg(i); assert_eq!(c.negs[i].liegt_bis == 0, an, "{}", c.negs[i].text); }
        }
    }
    /// Paused and picked up again: same patience, mood and figure on the table, and the same answer as without the pause.
    #[test]
    fn pause_behaelt_alles() {
        let mut c = karriere();
        let i = im_gespraech(&mut c, 12)[0];
        let mut ohne: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        let vorher = serde_json::to_string(&(ohne.negs[i].ph.clone(), ohne.negs[i].counter, ohne.negs[i].round, ohne.negs[i].ends)).unwrap();
        c.neg_pause(i);
        assert!(c.negs[i].stage == 0 && c.negs[i].verlauf.last().unwrap().0 == 2);
        // an evening later, from the save
        c.world.day += 1;
        let mut c: Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        c.neg_weiter(i);
        assert!(!c.negs[i].live.pause && c.negs[i].text.contains(&money(c.negs[i].counter)), "{}", c.negs[i].text);
        assert_eq!(serde_json::to_string(&(c.negs[i].ph.clone(), c.negs[i].counter, c.negs[i].round, c.negs[i].ends)).unwrap(), vorher);
        for x in [&mut c, &mut ohne] { x.negs[i].fee = x.negs[i].counter * 0.97; x.submit_neg(i); }
        assert_eq!((c.negs[i].stage, c.negs[i].counter, c.negs[i].ph.as_ref().unwrap().geduld), (ohne.negs[i].stage, ohne.negs[i].counter, ohne.negs[i].ph.as_ref().unwrap().geduld));
        // ended for good: no fresh start with full patience the same day
        let p = c.negs[i].pid;
        c.negs[i].stage = 0;
        c.neg_beenden(i);
        assert!(c.negs[i].stage == 2 && c.open_neg(p).is_err());
        // before the first round nothing is held against us
        let q = (0..c.world.players.len()).find(|&q| c.world.players[q].team == 2 && c.neg_grund(q).is_none()).unwrap();
        let j = c.open_neg(q).unwrap();
        c.neg_beenden(j);
        assert!(c.open_neg(q).is_ok());
    }
    /// A talk as long as it can be: no sentence of theirs comes twice.
    #[test]
    fn keine_antwort_doppelt() {
        let mut c = karriere();
        let mut lang = 0;
        for i in im_gespraech(&mut c, 40) {
            if c.negs[i].stage == 1 { continue; }
            for _ in 0..9 {
                if c.negs[i].stage != 0 { break; }
                c.negs[i].fee += c.negs[i].ask * 0.001;
                c.submit_neg(i);
                c.neg_verlauf_pflegen(i);
            }
            let ihre: Vec<&String> = c.negs[i].verlauf.iter().filter(|x| x.0 == 1).map(|x| &x.1).collect();
            for (k, z) in ihre.iter().enumerate() { assert!(!ihre[..k].contains(z), "twice: {z}"); }
            lang = lang.max(ihre.len());
        }
        assert!(lang >= 6, "{lang}");
    }
    /// A save from before with a talk running loads, and the talk goes on live.
    #[test]
    fn alter_stand_mit_gespraech() {
        let mut c = karriere();
        let i = im_gespraech(&mut c, 12)[0];
        let mut v = serde_json::to_value(&c).unwrap();
        for n in v["negs"].as_array_mut().unwrap() { n.as_object_mut().unwrap().remove("live").unwrap(); }
        let mut c: Career = serde_json::from_value(v).unwrap();
        assert!(c.ist_live(&c.negs[i]));
        c.negs[i].fee = c.negs[i].counter;
        c.submit_neg(i);
        assert_eq!(c.negs[i].stage, 1);
    }
    /// Mood in both directions: a fair step lifts it, an insult, pressure or no step lowers it; the same offer has a better
    /// chance in a better mood, they give way further and are more patient.
    #[test]
    fn stimmung_in_beide_richtungen() {
        let c0 = { let mut c = karriere(); im_gespraech(&mut c, 12); c };
        let i = (0..c0.negs.len()).find(|&i| c0.negs[i].stage == 0 && c0.negs[i].counter > 0.0 && c0.negs[i].round == 1).unwrap();
        let (vorher, ziel) = (c0.negs[i].ph.as_ref().unwrap().beziehung, c0.negs[i].counter);
        let nach = |f: &dyn Fn(&mut Neg)| {
            let mut c: Career = serde_json::from_str(&serde_json::to_string(&c0).unwrap()).unwrap();
            f(&mut c.negs[i]);
            c.submit_neg(i);
            let n = &c.negs[i];
            (n.stage, n.ph.as_ref().unwrap().beziehung - vorher, n.live.grund.clone(), c.laune_zeile(n))
        };
        let fee = c0.negs[i].fee;
        for (erwartet, plus, f) in [
            ("fair", true, &(|n: &mut Neg| n.fee = fee + (ziel - fee) * 0.4) as &dyn Fn(&mut Neg)),
            ("stillstand", false, &|n: &mut Neg| n.fee = fee + (ziel - fee) * 0.02),
            ("rueckzug", false, &|n: &mut Neg| n.fee = fee * 0.97),
            ("unernst", false, &|n: &mut Neg| n.fee = fee * 0.3),
        ] {
            let (stufe, d, grund, zeile) = nach(f);
            if stufe == 1 { continue; } // they took it
            assert!((d > 0.0) == plus && d != 0.0 && grund == erwartet && zeile.contains(t(&format!("ui.live.grund.{erwartet}"))), "{erwartet}: {d} {grund} {zeile}");
        }
        assert!(nach(&|n: &mut Neg| { n.handlung = 3; n.fee = fee + (ziel - fee) * 0.02; }).1 < nach(&|n: &mut Neg| n.fee = fee + (ziel - fee) * 0.02).1 || nach(&|n: &mut Neg| n.handlung = 3).0 != 0, "pressure on top");
        let mit = |d: f32| { let mut n = c0.negs[i].clone(); n.fee = ziel * 0.985; n.ph.as_mut().unwrap().laune(d); (c0.neg_chance(&n).0, n.ph.unwrap()) };
        let ((a, x), (b, y)) = (mit(-2.0), mit(2.0));
        assert!(a < b && x.schmerz > y.schmerz && x.geduld < y.geduld, "{a} {b}");
    }
    /// The shown chance is the one the answer is decided by, in the worst mood and in the best.
    #[test]
    fn stimmung_zeigt_was_gilt() {
        let mut c = karriere();
        let wen: Vec<usize> = (0..c.world.players.len()).filter(|&p| c.world.players[p].team > 0 && c.neg_grund(p).is_none()).step_by(5).take(500).collect();
        for d in [-6.0, 6.0] {
            let (mut soll, mut ja, mut n) = (0.0, 0, 0);
            for (k, &p) in wen.iter().enumerate() {
                for runde in 0..4 {
                    c.negs.clear();
                    let i = c.neg_anlegen(p);
                    let x = &mut c.negs[i];
                    x.gesendet = "0|".into(); // roh
                    let ph = x.ph.as_mut().unwrap();
                    ph.runde = runde;
                    ph.laune(d);
                    x.fee = x.ask * (0.88 + (k % 10) as f64 * 0.01);
                    let w = c.neg_chance(&c.negs[i]).0;
                    c.submit_neg(i);
                    if w > 0.0 && w < 1.0 { soll += w; ja += (c.negs[i].stage == 1) as u32; n += 1; } else { assert_eq!(c.negs[i].stage == 1, w >= 1.0); }
                }
            }
            let (soll, ist) = (soll / n as f32, ja as f32 / n as f32);
            assert!(n > 300 && (soll - ist).abs() < 0.05, "mood {d}: shown {soll}, answered {ist} ({n})");
        }
    }
    /// Our word counts: a broken promise makes our own player start cooler and says so; a stranger's morale never shows.
    #[test]
    fn stimmung_am_anfang() {
        let mut c = karriere();
        let p = c.squad()[3];
        c.world.players[p].morale = 50.0;
        let i = c.neg_anlegen(p);
        let vorher = c.negs[i].ph.as_ref().unwrap().beziehung;
        c.negs.clear();
        c.versprechen_geben(p, "vertrag"); // roh
        c.versprechen_entscheiden(c.mensch.versprechen.len() - 1, false);
        let i = c.neg_anlegen(p);
        assert!(c.negs[i].ph.as_ref().unwrap().beziehung < vorher && c.negs[i].live.grund == "wort", "{}", c.laune_zeile(&c.negs[i]));
        let q = (0..c.world.players.len()).find(|&q| c.world.players[q].team > 0 && c.neg_grund(q).is_none()).unwrap();
        c.world.players[q].team = -1;
        let mut zeilen = vec![];
        for moral in [5.0, 95.0] {
            c.negs.clear();
            (c.world.players[q].morale, c.world.players[q].know) = (moral, 0.0);
            let i = c.neg_anlegen(q);
            assert_eq!(c.negs[i].stage, 1);
            zeilen.push(c.laune_zeile(&c.negs[i]));
        }
        assert_eq!(zeilen[0], zeilen[1]);
    }
}
