//! What stands out about a player right now (Fabian 26.12.2026: "joins Tottenham in the summer of 2028", "currently
//! injured: muscle fibre tear, about 14 days"): the notes on top of his profile's overview, the most important first.
//! Another club's player only shows what is public; how long he is out needs the scouting level the profile asks for too.
use crate::date::SEASON_DAYS;
use crate::game::{Action, Career};
use crate::inhalt::t;
use crate::wechseltermin::FesterWechsel;
use crate::world::{money, WINDOWS};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ton { Problem, Achtung, Neutral }

#[derive(Clone, PartialEq, Debug)]
pub struct Hinweis { pub art: &'static str, pub text: String, pub ton: Ton, /// The club it names, for its crest and the way to its page.
pub verein: Option<usize> }

impl Career {
    /// "Joins Tottenham in the summer of 2028"; the exact day only when it is not the usual one of a window.
    pub(crate) fn wechsel_text(&self, w: &FesterWechsel) -> String {
        let (s, d) = (w.ab / SEASON_DAYS, w.ab % SEASON_DAYS);
        let (name, jahr) = (self.world.clubs[w.nach].name.clone(), crate::date::ymd(s, d).0);
        if w.art == crate::wechseltermin::Art::Leihe { crate::tf!("ui.hinw.wechsel_leihe", name, crate::date::short(s, d)) }
        else if w.frei { crate::tf!("ui.hinw.wechsel_frei", name, jahr) }
        else if d == WINDOWS[0].0 { crate::tf!("ui.hinw.wechsel_sommer", name, jahr) }
        else if d == WINDOWS[1].0 { crate::tf!("ui.hinw.wechsel_winter", name, jahr) }
        else { crate::tf!("ui.hinw.wechsel_tag", name, crate::date::short(s, d)) }
    }
    /// His club in a list, with the one he has signed for and the day.
    pub fn verein_kuenftig(&self, p: usize) -> Option<String> {
        let (w, t) = (self.fester_wechsel(p)?, self.world.players[p].team.max(0) as usize);
        Some(format!("{} → {}, {}", self.world.club(t).short, self.world.club(w.nach).short, crate::wechseltermin::tag(w.ab)))
    }
    /// That he stays at his old club on loan after the move. Nobody announces it before, so only for our own deals.
    pub fn rueckleihe_text(&self, p: usize, w: &FesterWechsel) -> Option<String> {
        let pl = &self.world.players[p];
        let von = pl.leihe.as_ref().map_or(pl.team, |l| l.von as i32);
        (w.leihe_bis > w.ab && von >= 0 && (w.nach == self.own || self.gehoert_uns(p))).then(|| crate::tf!("ui.hinw.rueckleihe", self.world.clubs[von as usize].name.clone(), crate::wechseltermin::tag(w.leihe_bis)))
    }
    /// Away with his national team or on holiday after its tournament, and when he is back.
    pub fn nat_hinweis(&self, p: usize) -> Option<String> {
        let bis = self.world.abgestellt_bis(p)?;
        Some(crate::tf!(if self.world.nat_weg.get(&p).is_some_and(|w| w.2) { "ui.nt.urlaub" } else { "ui.nt.abgestellt" }, crate::date::short(self.world.season, bis + 1)))
    }
    pub fn spieler_hinweise(&self, p: usize) -> Vec<Hinweis> {
        use Ton::*;
        let (w, pl, own) = (&self.world, &self.world.players[p], self.gehoert_uns(p));
        let mut l: Vec<Hinweis> = vec![];
        if pl.team == -2 { return l; }
        let mut dazu = |art: &'static str, ton: Ton, verein: Option<usize>, text: String| l.push(Hinweis { art, text, ton, verein });
        let name = |k: usize| w.clubs[k].name.clone();

        let wechsel = self.fester_wechsel(p);
        if let Some(v) = &wechsel {
            let text = self.wechsel_text(v);
            dazu(crate::id("wechsel"), Neutral, Some(v.nach), match self.rueckleihe_text(p, v) { Some(l) => format!("{text} · {l}"), None => text }); // roh
        }

        if pl.inj > 0 {
            let was = if pl.inj_name.is_empty() { t("en4.ursache.verletzung") } else { pl.inj_name.as_str() };
            dazu(crate::id("verletzt"), Problem, None, if !own && self.sicht(p) < 3 { crate::tf!("ui.hinw.verletzt", was) } else if pl.inj == 1 { crate::tf!("ui.hinw.verletzt_1", was) } else { crate::tf!("ui.hinw.verletzt_n", was, pl.inj) });
        }
        // on a match strike `susp` keeps him out: that is no ban
        let streik = own && pl.ps.streik >= 3;
        let sperre = w.sperren_text(p);
        if !sperre.is_empty() && !(streik && pl.profil.sperren.is_empty()) { dazu(crate::id("gesperrt"), Problem, None, crate::tf!("ui.hinw.gesperrt", sperre)); }

        if let Some(le) = pl.leihe.as_ref().filter(|_| pl.team >= 0) {
            let weg = le.von == self.own;
            let k = if weg { pl.team as usize } else { le.von };
            let mut text = crate::tf!(if weg { "ui.hinw.leihe_weg" } else { "ui.hinw.leihe_hier" }, name(k), le.rueckkehr());
            // the terms are only known to the two clubs
            if own && le.option > 0.0 { text = format!("{text} · {} ({})", t(if le.pflicht { "ui.leihe.kaufpflicht" } else { "ui.leihe.kaufoption" }), money(le.option)); } // roh
            dazu(crate::id("leihe"), Neutral, Some(k), text);
        }
        if let Some(text) = self.nat_hinweis(p) { dazu(crate::id("nation"), Achtung, None, text); }
        if !own { return l; }

        for m in self.inbox.iter().filter(|m| !m.done) {
            match &m.action {
                Action::TransferOffer { pid, club, fee } if *pid == p => dazu(crate::id("angebot"), Achtung, Some(*club), crate::tf!("ui.hinw.angebot", name(*club), money(*fee))),
                Action::Wahl { art, bezug, .. } if bezug.first() == Some(&p) => {
                    let Some(k) = art.strip_prefix("leihe:").and_then(|x| x.split(':').next()?.parse::<usize>().ok()).filter(|&k| k < w.clubs.len()) else { continue }; // roh
                    dazu(crate::id("angebot"), Achtung, Some(k), crate::tf!("ui.hinw.leihangebot", name(k)));
                }
                _ => {}
            }
        }
        for n in self.negs.iter().filter(|n| n.pid == p && n.verkauf && n.stage < 2 && n.kaeufer < w.clubs.len()) { dazu(crate::id("angebot"), Achtung, Some(n.kaeufer), crate::tf!("ui.hinw.verhandlung", name(n.kaeufer))); }
        if pl.ps.wunsch { dazu(crate::id("wunsch"), Achtung, None, match pl.ps.streik { 0 | 1 => t("ui.hinw.wunsch"), 2 => crate::inhalt::anzeige("Trainingsstreik"), _ => crate::inhalt::anzeige("Einsatzstreik") }.to_string()); } // roh
        if pl.team >= 0 && pl.youth == 0 && pl.contract_end <= w.season && wechsel.is_none() && pl.leihe.as_ref().is_none_or(|x| x.von == self.own) { dazu(crate::id("vertrag"), Achtung, None, t("ui.kp.vertrag_endet").into()); }
        // the assistant spends his players' points himself
        if pl.team == self.own as i32 && pl.st.konto > 0 && self.feature("skilltree") && !self.st_assistent(p) { // roh
            dazu(crate::id("punkte"), Neutral, None, if pl.st.konto == 1 { t("ui.hinw.punkte_1").into() } else { crate::tf!("ui.hinw.punkte_n", pl.st.konto) });
        }
        l
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Neg;
    use crate::termine::Vorvertrag;
    use crate::transfer::Leihe;

    /// A career without anything to report, one of our players and one of club 1 nobody has scouted.
    fn welt() -> (Career, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = 100;
        c.inbox.clear();
        c.world.nationalteams.clear();
        c.world.nat_weg.clear();
        let (p, q) = (c.squad()[0], c.world.clubs[1].squad[0]);
        for x in [p, q] {
            let s = c.world.season;
            let pl = &mut c.world.players[x];
            (pl.inj, pl.susp, pl.contract_end, pl.youth, pl.leihe, pl.know) = (0, 0, s + 2, 0, None, 0.0);
            pl.profil.sperren.clear();
            pl.st = Default::default();
            pl.ps.wunsch = false;
        }
        (c, p, q)
    }
    fn arten(c: &Career, p: usize) -> Vec<&'static str> { c.spieler_hinweise(p).iter().map(|h| h.art).collect() }
    fn vv(c: &Career, pid: usize, von: usize, nach: usize, ab: u32) -> Vorvertrag { Vorvertrag { pid, von, nach, wage: 1e6, years: 3, tag: c.abs(), ab, ablose: 0.0, kl: None, grund: String::new() } }
    fn leihe(von: usize, option: f64, pflicht: bool) -> Leihe { Leihe { von, bis: 0, anteil: 1.0, option, spielzeit: false, grund: String::new(), start: 0.0, bis_tag: 0, pflicht, gebuehr: 0.0, beginn: 0 } }

    #[test]
    fn gewoehnlicher_spieler_ohne_hinweis() {
        let (mut c, p, q) = welt();
        assert!(arten(&c, p).is_empty() && arten(&c, q).is_empty());
        // over is over: nothing about a retired player
        c.world.players[q].inj = 5;
        c.world.players[q].team = -2;
        assert!(arten(&c, q).is_empty());
    }
    #[test]
    fn fester_wechsel_im_hinweis() {
        let (mut c, p, q) = welt();
        let s = c.world.season;
        c.vorvertraege = vec![vv(&c, q, 1, 2, 0)];
        let h = c.spieler_hinweise(q);
        let jahr = crate::date::START_YEAR as u32 + s + 1;
        assert_eq!((h.len(), h[0].verein, h[0].text.clone()), (1, Some(2), crate::tf!("ui.hinw.wechsel_sommer", c.world.clubs[2].name, jahr)));
        // his contract ends then: no fee
        c.world.players[q].contract_end = s;
        assert_eq!(c.spieler_hinweise(q)[0].text, crate::tf!("ui.hinw.wechsel_frei", c.world.clubs[2].name, jahr));
        c.vorvertraege[0].ab = SEASON_DAYS * s + 184;
        assert_eq!(c.spieler_hinweise(q)[0].text, crate::tf!("ui.hinw.wechsel_winter", c.world.clubs[2].name, jahr));
        c.vorvertraege[0].ab = SEASON_DAYS * (s + 1);
        assert_eq!(c.spieler_hinweise(q)[0].text, crate::tf!("ui.hinw.wechsel_sommer", c.world.clubs[2].name, jahr));
        c.vorvertraege[0].ab = SEASON_DAYS * s + 191;
        assert_eq!(c.spieler_hinweise(q)[0].text, crate::tf!("ui.hinw.wechsel_tag", c.world.clubs[2].name, crate::date::short(s, 191)));
        // sold elsewhere meanwhile: the move is off
        c.vorvertraege[0].von = 3;
        assert!(arten(&c, q).is_empty());
        // our own man who has signed elsewhere: no word on his contract besides
        c.world.players[p].contract_end = s;
        assert_eq!(arten(&c, p), ["vertrag"]);
        c.vorvertraege = vec![vv(&c, p, 0, 2, 0)];
        assert_eq!(arten(&c, p), ["wechsel"]);
    }
    #[test]
    fn vereinbart_bis_zum_fenster() {
        let (mut c, p, q) = welt();
        let n = Neg { pid: q, mit: Some(p), mit_offen: true, verein: 1, ..neg(q) };
        c.geplant = vec![n];
        assert_eq!((c.spieler_hinweise(q)[0].verein, c.spieler_hinweise(p)[0].verein), (Some(0), Some(1)));
        let winter = |k: usize| crate::tf!("ui.hinw.wechsel_winter", c.world.clubs[k].name, crate::date::START_YEAR as u32 + c.world.season + 1);
        assert_eq!((c.spieler_hinweise(q)[0].text.clone(), c.spieler_hinweise(p)[0].text.clone()), (winter(0), winter(1)));
        c.geplant[0].verein = 5;
        assert!(arten(&c, q).is_empty(), "he has changed clubs since");
    }
    /// Lent out and signed elsewhere: the note names the club and the day he really goes, with and without a loan back.
    #[test]
    fn verliehen_mit_vorvertrag_haelt_was_der_hinweis_sagt() {
        for rueck in [false, true] {
            let (mut c, _, q) = welt();
            let s = c.world.season;
            // club 1's man, on loan at club 3, comes to us
            c.world.umziehen(q, 1, 3);
            c.world.players[q].leihe = Some(leihe(1, 0.0, false));
            (c.world.players[q].contract_end, c.world.players[q].age) = (s, 24);
            let (ab, bis) = ((s + 1) * SEASON_DAYS, (s + 1) * SEASON_DAYS + WINDOWS[1].0);
            let kl = crate::klauseln::Wahl { leihe_bis: if rueck { bis } else { 0 }, ..Default::default() };
            c.vorvertraege = vec![Vorvertrag { kl: Some(kl), ..vv(&c, q, 1, 0, 0) }];
            let h = c.spieler_hinweise(q)[0].clone();
            let zurueck = crate::tf!("ui.hinw.rueckleihe", c.world.clubs[1].name, crate::wechseltermin::tag(bis));
            assert!(h.verein == Some(0) && h.text.starts_with(&crate::tf!("ui.hinw.wechsel_frei", c.world.clubs[0].name, crate::date::ymd(s + 1, 0).0)), "{h:?}");
            assert_eq!(h.text.contains(&zurueck), rueck, "{h:?}");
            let w = c.fester_wechsel(q).unwrap();
            assert_eq!((w.nach, w.ab), (0, ab));
            // on the season's last day he is still there, with the change he goes
            c.world.day = SEASON_DAYS - 2;
            c.end_day().unwrap();
            assert_eq!((c.world.players[q].team, c.fester_wechsel(q)), (3, Some(w)));
            c.end_day().unwrap();
            assert_eq!(c.abs(), ab);
            let pl = &c.world.players[q];
            assert_eq!((pl.team, pl.leihe.as_ref().map(|l| (l.von, l.bis_tag))), if rueck { (1, Some((0, bis))) } else { (0, None) });
            assert!(!arten(&c, q).contains(&"wechsel"));
        }
    }
    /// A loan back that two other clubs have agreed is not public yet.
    #[test]
    fn rueckleihe_anderer_bleibt_geheim() {
        let (mut c, _, q) = welt();
        let kl = crate::klauseln::Wahl { leihe_bis: (c.world.season + 2) * SEASON_DAYS, ..Default::default() };
        c.vorvertraege = vec![Vorvertrag { kl: Some(kl), ..vv(&c, q, 1, 2, 0) }];
        c.world.players[q].know = 1.0;
        let jahr = crate::date::START_YEAR as u32 + c.world.season + 1;
        assert_eq!(c.spieler_hinweise(q)[0].text, crate::tf!("ui.hinw.wechsel_sommer", c.world.clubs[2].name, jahr));
    }
    fn neg(pid: usize) -> Neg {
        serde_json::from_value(serde_json::json!({ "pid": pid, "renew": false, "stage": 0, "round": 0, "ask": 0.0, "fee": 0.0, "counter": 0.0, "wage": 0.0, "need": 0.0, "years": 3, "state": "Counter", "reply_day": 0, "ends": 0, "text": "" })).unwrap()
    }
    #[test]
    fn verletzung_und_sperre() {
        let (mut c, p, q) = welt();
        for x in [p, q] { (c.world.players[x].inj, c.world.players[x].inj_name) = (14, "Knie".into()); }
        assert_eq!(c.spieler_hinweise(p)[0].text, crate::tf!("ui.hinw.verletzt_n", "Knie", 14));
        // how long an unknown man of another club is out stays with his club, as on the details tab
        assert_eq!(c.spieler_hinweise(q)[0].text, crate::tf!("ui.hinw.verletzt", "Knie"));
        c.world.players[q].know = 1.0;
        assert_eq!(c.spieler_hinweise(q)[0].text, crate::tf!("ui.hinw.verletzt_n", "Knie", 14));
        c.world.players[p].inj = 1;
        assert_eq!(c.spieler_hinweise(p)[0].text, crate::tf!("ui.hinw.verletzt_1", "Knie"));
        c.world.players[p].inj = 0;
        c.world.players[p].profil.sperren = vec![("liga".into(), 2)];
        assert_eq!(c.spieler_hinweise(p)[0].text, crate::tf!("ui.hinw.gesperrt", crate::tf!("ui.sperre.liga_n", 2, "")));
        // on strike he is not banned
        c.world.players[p].profil.sperren.clear();
        c.world.players[p].susp = 1;
        assert_eq!(arten(&c, p), ["gesperrt"]);
        (c.world.players[p].ps.wunsch, c.world.players[p].ps.streik) = (true, 3);
        assert_eq!(arten(&c, p), ["wunsch"]);
    }
    #[test]
    fn leihe_mit_bedingungen_nur_fuer_die_beteiligten() {
        let (mut c, p, q) = welt();
        let (option, pflicht) = (t("ui.leihe.kaufoption"), t("ui.leihe.kaufpflicht"));
        c.world.players[p].leihe = Some(leihe(3, 5e6, false));
        let h = c.spieler_hinweise(p);
        assert!(h.len() == 1 && h[0].verein == Some(3) && h[0].text.contains(option), "{h:?}");
        // ours at club 1, who have to buy him
        c.world.players[q].leihe = Some(leihe(0, 5e6, true));
        let h = c.spieler_hinweise(q);
        assert!(h[0].verein == Some(1) && h[0].text.contains(pflicht), "{h:?}");
        // a loan between two others: club and end, not the terms
        c.world.players[q].leihe = Some(leihe(3, 5e6, true));
        let h = c.spieler_hinweise(q);
        assert!(h[0].verein == Some(3) && !h[0].text.contains(pflicht) && !h[0].text.contains(&money(5e6)), "{h:?}");
    }
    #[test]
    fn fremder_spieler_verraet_nichts() {
        let (mut c, _, q) = welt();
        let s = c.world.season;
        c.world.players[q].know = 1.0;
        c.world.players[q].contract_end = s;
        c.world.players[q].st.konto = 3;
        c.world.players[q].ps.wunsch = true;
        c.msg(2, "x", "x", "x", Action::TransferOffer { pid: q, club: 2, fee: 1e6 });
        c.negs = vec![Neg { verkauf: true, kaeufer: 2, ..neg(q) }];
        assert!(arten(&c, q).is_empty());
    }
    #[test]
    fn alles_auf_einmal_nach_wichtigkeit() {
        let (mut c, p, _) = welt();
        let (s, abs) = (c.world.season, c.abs());
        let pl = &mut c.world.players[p];
        (pl.inj, pl.inj_name, pl.contract_end, pl.st.konto, pl.st.vergabe, pl.ps.wunsch) = (3, "Knie".into(), s, 1, 1, true);
        pl.profil.sperren = vec![("liga".into(), 1)];
        c.world.nat_weg.insert(p, (abs - 1, abs + 5, false));
        c.msg(2, "x", "x", "x", Action::TransferOffer { pid: p, club: 2, fee: 1e6 });
        c.msg(2, "x", "y", "y", Action::Wahl { art: "leihe:3:0:50:1".into(), bezug: vec![p], optionen: vec![] });
        c.negs = vec![Neg { verkauf: true, kaeufer: 4, ..neg(p) }];
        assert_eq!(arten(&c, p), ["verletzt", "gesperrt", "nation", "angebot", "angebot", "angebot", "wunsch", "vertrag", "punkte"]);
        // answered offers are gone, and so are the points with the feature off or with the assistant
        for m in &mut c.inbox { m.done = true; }
        c.negs.clear();
        c.world.players[p].st.vergabe = 2;
        assert_eq!(arten(&c, p), ["verletzt", "gesperrt", "nation", "wunsch", "vertrag"]);
        c.world.players[p].st.vergabe = 1;
        c.aus.push("skilltree".into());
        assert_eq!(arten(&c, p), ["verletzt", "gesperrt", "nation", "wunsch", "vertrag"]);
        c.vorvertraege = vec![vv(&c, p, 0, 2, 0)];
        assert_eq!(arten(&c, p)[0], "wechsel");
    }
}
