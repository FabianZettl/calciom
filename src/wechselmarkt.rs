//! Career realism around transfers (Fabian 1.12.): advisers who call on their own, release clauses with a say for the
//! player (and for us to pull), loans with an option or obligation to buy in both directions, and players who ask for
//! a move because of playing time or because the club has become too small. Numbers: transfers.toml [wechselmarkt].
use crate::game::{Action, Career};
use crate::inhalt::t;
use crate::mensch::{cw, zufall, EHRGEIZ, LOYAL};
use crate::world::{contract_years, fair_wage, money, round_money};
use serde::{Deserialize, Serialize};

fn r(k: &str) -> f32 { crate::regeln::f("transfers", &format!("wechselmarkt.{k}")) } // roh

/// A player's wish to leave. art 0: playing time, 1: a bigger club (`ziel`). stand 0 open, 1 release promised,
/// 2 put off (until `bis`), 3 refused.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Wunsch { pub id: u32, pub art: u8, pub ziel: usize, pub seit: u32, pub stand: u8, pub bis: u32, pub vertrag: u32 }
/// A club has paid the release clause of one of ours: he decides on day `bis`.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Fall { pub id: u32, pub club: usize, pub fee: f64, pub bis: u32, pub erledigt: bool, pub geredet: bool }
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Wechselmarkt {
    pub wuensche: Vec<Wunsch>,
    pub faelle: Vec<Fall>,
    /// abs day of the last call of an adviser (own player, client on offer) and of the last new wish.
    pub anruf: u32,
    pub angebot: u32,
    pub wunsch: u32,
}

impl Career {
    /// Two-part choice keys with their texts.
    fn wm_wahl(art: &str, p: usize, opts: &[(&str, &str)]) -> Action {
        Action::Wahl { art: art.into(), bezug: vec![p], optionen: opts.iter().map(|o| (o.0.to_string(), t(o.1).to_string())).collect() }
    }
    fn wm_text(&mut self, basis: &str, p: usize) -> String { let s = format!("{}{}", self.world.players[p].id, self.abs()); self.vkey(basis, &s) }
    pub fn wm_woche(&mut self) {
        if self.fired { return; }
        self.wm_wuensche_pflegen();
        if self.abs() >= self.ruhe_bis { self.wm_wunsch_neu(); self.wm_anruf_eigen(); }
        self.wm_anruf_angebot();
        self.wm_zielangebot();
    }
    pub fn wm_tag(&mut self) {
        self.klausel_faelle_tag();
        self.leih_erinnerung_tag();
    }

    // ------------------------------------------------------------ wishes to leave
    /// How much an open wish lifts his readiness to move (psyche_tag).
    pub fn wunsch_plus(&self, p: usize) -> f32 {
        let id = self.world.players[p].id;
        if self.feature("wechselwunsch") && self.wm.wuensche.iter().any(|w| w.id == id && w.stand != 2) { r("wunsch_plus") } else { 0.0 } // roh
    }
    fn wunsch_schalten(&mut self, p: usize, an: bool) {
        let ps = &mut self.world.players[p].ps;
        ps.wunsch = an;
        ps.wb = if an { ps.wb.max(r("wunsch_wb")) } else { ps.wb.min(r("wunsch_ruhe")) };
    }
    /// The bigger club he dreams of: a step up that fits his strength and could pay him; his own country counts extra.
    fn wunschverein(&self, p: usize) -> Option<usize> {
        let pl = &self.world.players[p];
        let (lv, rep) = (self.club().level, self.club().rep);
        let punkte = |c: usize| (if pl.nat != 0 && self.world.land_nat(self.world.clubs[c].league) == pl.nat { 8.0 } else { 0.0 }) + 10.0 * zufall(&["wunschverein", &pl.id.to_string(), &c.to_string()]); // roh
        (0..self.world.clubs.len()).filter(|&c| { let k = &self.world.clubs[c]; c != self.own && self.world.erste_von(c).is_none() && k.level >= lv + r("ziel_level") && (k.level - pl.ovr).abs() <= r("ziel_abstand") && k.rep >= rep + r("ziel_ruf") && k.balance >= pl.value && !self.rivale_tabu(p, self.own, c) })
            .max_by(|a, b| punkte(*a).partial_cmp(&punkte(*b)).unwrap())
    }
    /// Share of minutes in his last matches, None when there are too few to judge or he was out injured lately.
    fn spielanteil(&self, p: usize) -> Option<f32> {
        let pl = &self.world.players[p];
        let n = r(crate::id("spiele")) as usize;
        let verletzt = pl.profil.verletzungen.last().is_some_and(|v| self.abs() < v.0 * crate::date::SEASON_DAYS + v.1 + v.3 as u32 + r("nach_verletzung") as u32);
        if pl.ps.einsatz.len() < n || pl.inj > 0 || verletzt { return None; }
        let l: Vec<f32> = pl.ps.einsatz.iter().rev().take(n).copied().collect();
        Some(l.iter().sum::<f32>() / l.len() as f32)
    }
    fn wm_wunsch_neu(&mut self) {
        let abs = self.abs();
        if !self.feature("wechselwunsch") || (self.wm.wunsch > 0 && abs < self.wm.wunsch + r("wunsch_abstand") as u32) || self.wm.wuensche.len() >= r("wunsch_hoechstens") as usize { return; } // roh
        let woche = (crate::date::seit_start(abs) / 7).to_string();
        let lv = self.club().level;
        for p in self.squad() {
            let pl = &self.world.players[p];
            if pl.youth > 0 || pl.leihe.is_some() || pl.listed || pl.ps.leihliste || pl.age > 33 || self.monate_rest(p) <= 6.0 || (pl.joined > 0 && abs < pl.joined + r("neu_tage") as u32) { continue; }
            if self.wm.wuensche.iter().any(|w| w.id == pl.id) || self.mensch.versprechen.iter().any(|v| v.pid == p && v.stand == 0) { continue; }
            let eh = cw(pl, EHRGEIZ);
            let z = zufall(&["wechselwunsch", &pl.id.to_string(), &woche, &self.salz]); // roh
            let bank = self.spielzeit_grund(p) && !pl.ps.erweitert && pl.age >= 18 && pl.ovr >= lv - r("bank_staerke_unter") && self.spielanteil(p).is_some_and(|a| a < r("bank_anteil"));
            let chance = r("bank_chance") * (0.5 + eh / 100.0) * if pl.pos == "GK" { 0.4 } else { 1.0 }; // roh
            let gross = pl.ovr >= lv + r("gross_staerke_ueber") && eh >= r("gross_ehrgeiz") && cw(pl, LOYAL) < r("gross_treue");
            let (art, ziel) = if bank && z < chance { (0, 0) } else if gross && z < r("gross_chance") { match self.wunschverein(p) { Some(c) => (1, c), None => continue } } else { continue };
            let (id, vertrag) = (pl.id, pl.contract_end);
            self.wm.wunsch = abs;
            self.wm.wuensche.push(Wunsch { id, art, ziel, seit: abs, stand: 0, bis: 0, vertrag });
            self.wunsch_schalten(p, true);
            self.wunsch_melden(p, art, ziel, false);
            break;
        }
    }
    /// He comes to the coach himself and says why he wants to leave.
    pub(crate) fn wunsch_melden(&mut self, p: usize, art: u8, ziel: usize, abmachung: bool) {
        let n = self.world.players[p].name.clone();
        let titel = self.wm_text(if art == 0 { "ui.wm.wunsch.bank.titel" } else { "ui.wm.wunsch.gross.titel" }, p);
        let key = self.wm_text(if abmachung { "ui.wm.wunsch.abmachung" } else if art == 0 { "ui.wm.wunsch.bank.text" } else { "ui.wm.wunsch.gross.text" }, p);
        let l: Vec<f32> = self.world.players[p].ps.einsatz.iter().rev().take(r(crate::id("spiele")) as usize).copied().collect();
        let dabei = l.iter().filter(|x| **x > 0.0).count();
        let text = if art == 0 { crate::tf!(&key, n.clone(), dabei, l.len()) } else { crate::tf!(&key, n.clone(), self.world.clubs[ziel].name.clone(), self.club().name.clone()) };
        let mut o = vec![("freigabe", "ui.wm.wunsch.freigabe")]; // roh
        if art == 0 { o.push(("spielzeit", "ui.wm.wunsch.spielzeit")); } else if !abmachung { o.push(("saison", "ui.wm.wunsch.saison")); } // roh
        if art == 0 && self.world.players[p].age <= 21 { o.push(("leihe", "ui.wm.wunsch.leihe")); } // roh
        o.push(("nein", "ui.wm.wunsch.nein")); // roh
        self.msg(1, &n, &crate::tf!(&titel, n.clone()), &text, Self::wm_wahl("wunsch", p, &o)); // roh
    }
    pub fn wunsch_antwort(&mut self, p: usize, key: &str) -> String {
        let (id, n) = (self.world.players[p].id, self.world.players[p].name.clone());
        let Some(i) = self.wm.wuensche.iter().position(|w| w.id == id) else { return t("ui.wm.vorbei").into() };
        if self.world.players[p].team != self.own as i32 { return t("ui.mensch.er_ist_nicht_mehr_bei").into(); }
        let abs = self.abs();
        match key {
            "freigabe" => {
                self.wm.wuensche[i].stand = 1;
                self.wieder_verkaeuflich(p);
                if self.verkauf_gesperrt(p).is_none() { self.world.players[p].listed = true; }
                self.versprechen_geben(p, crate::id("freigabe"));
                self.beziehung(p, 3.0, t("ui.wm.wunsch.freigabe"));
                crate::tf!("ui.wm.wunsch.antwort.freigabe", n)
            }
            "spielzeit" | "saison" => {
                // whoever trusts the coach (and the club) gives him the time
                let pl = &self.world.players[p];
                let ja = self.vertrauen(p) + (cw(pl, LOYAL) - 50.0) * 0.4 + pl.ps.bez * 0.2 >= r("geduld_ab");
                if !ja { self.wm.wuensche[i].stand = 3; return crate::tf!("ui.wm.wunsch.antwort.zu_spaet", n); }
                self.wunsch_schalten(p, false);
                let w = &mut self.wm.wuensche[i];
                w.stand = 2;
                // a handshake for one more season: he brings it up again when the summer window opens
                w.bis = if key == "spielzeit" { abs + 35 } else { (self.world.season + 1) * crate::date::SEASON_DAYS };
                if key == "spielzeit" { self.versprechen_geben(p, crate::id("spielzeit")); return crate::tf!("ui.wm.wunsch.antwort.spielzeit", n); }
                crate::tf!("ui.wm.wunsch.antwort.saison", n)
            }
            "leihe" => {
                if let Err(e) = self.leihe_abgeben(p) { return e; }
                self.wunsch_schalten(p, false);
                let w = &mut self.wm.wuensche[i];
                w.stand = 2;
                w.bis = abs + 200;
                crate::tf!("ui.wm.wunsch.antwort.leihe", n)
            }
            _ => {
                self.wm.wuensche[i].stand = 3;
                self.moral_wirkung(p, -r("nein_moral"), 0, t("ui.wm.wunsch.grund"));
                self.beziehung(p, -r("nein_beziehung"), t("ui.wm.wunsch.grund"));
                let k = self.wm_text("ui.wm.wunsch.antwort.nein", p);
                crate::tf!(&k, n)
            }
        }
    }
    /// Weekly: wishes end by a move, a new contract, playing time or time; a put-off one comes back.
    fn wm_wuensche_pflegen(&mut self) {
        let abs = self.abs();
        let an = self.feature("wechselwunsch"); // roh
        for w in std::mem::take(&mut self.wm.wuensche) {
            let Some(p) = self.pid(w.id) else { continue };
            let pl = &self.world.players[p];
            if pl.team != self.own as i32 { self.world.players[p].ps.wunsch = false; continue; }
            if !an { self.wunsch_schalten(p, false); continue; }
            let spielt = w.art == 0 && abs >= w.seit + 21 && self.spielanteil(p).is_some_and(|a| a >= r("spielt_anteil"));
            if spielt || pl.contract_end != w.vertrag || abs >= w.seit + r("wunsch_tage") as u32 && w.stand != 2 {
                let n = pl.name.clone();
                if w.stand != 2 || spielt {
                    let k = self.wm_text(if spielt { "ui.wm.wunsch.ende.spielt" } else { "ui.wm.wunsch.ende.ruhe" }, p);
                    self.msg(2, &n, &crate::tf!("gs.vorfall.angebot_antwort_spieler_will_bleiben.betreff", n.clone()), &crate::tf!(&k, n.clone()), Action::None);
                }
                self.wunsch_schalten(p, false);
                continue;
            }
            let mut w = w;
            if w.stand == 2 && abs >= w.bis {
                if w.art == 0 {
                    // the promise was kept or he went through it: the matter is settled unless it was broken
                    if pl.ps.versprechen_gebrochen < w.seit { continue; }
                    w.stand = 3;
                    self.wunsch_schalten(p, true);
                } else {
                    w.stand = 0;
                    w.seit = abs;
                    self.wunsch_schalten(p, true);
                    self.wunsch_melden(p, 1, w.ziel, true);
                }
            }
            self.wm.wuensche.push(w);
        }
    }
    /// In the window, more rarely before it, the club he wants may really come with an offer.
    fn wm_zielangebot(&mut self) {
        let faktor = self.angebot_faktor();
        if faktor <= 0.0 || !self.feature("wechselwunsch") { return; } // roh
        let woche = (crate::date::seit_start(self.abs()) / 7).to_string();
        for w in self.wm.wuensche.clone() {
            let Some(p) = self.pid(w.id) else { continue };
            if w.art != 1 || w.stand == 2 || w.ziel == self.own || w.ziel >= self.world.clubs.len() || self.verkauf_gesperrt(p).is_some() || self.vertrag_kurz(p) { continue; }
            if zufall(&["zielangebot", &w.id.to_string(), &woche]) >= r("zielangebot") * faktor { continue; } // roh
            let pl = &self.world.players[p];
            let fee = round_money(pl.value * (0.95 + 0.25 * zufall(&["zielhoehe", &w.id.to_string(), &woche])) as f64); // roh
            if self.world.clubs[w.ziel].balance < fee || self.kein_platz(w.ziel, p).is_some() || pl.profil.mindestpreis > fee || self.inbox.iter().any(|m| !m.done && matches!(m.action, Action::TransferOffer { pid, .. } if pid == p)) { continue; }
            let (n, cn, wert) = (pl.name.clone(), self.world.clubs[w.ziel].name.clone(), money(pl.value));
            let k = self.wm_text("ui.wm.wunsch.angebot", p);
            let text = format!("{}\n\n{}", crate::tf!(&k, cn.clone(), money(fee), n.clone(), wert), self.haltung_text(p, w.ziel)) + &self.vollzug_zeile();
            self.msg(2, &cn, &crate::tf!("fenster.angebot.titel", n), &text, Action::TransferOffer { pid: p, club: w.ziel, fee });
            let abs = self.abs();
            self.world.players[p].ps.angebote.push(abs);
        }
    }

    // ------------------------------------------------------------ advisers call
    /// The adviser of an own player who plays well and earns too little asks for a better contract.
    fn wm_anruf_eigen(&mut self) {
        let abs = self.abs();
        if !self.feature("berater") || (self.wm.anruf > 0 && abs < self.wm.anruf + r("anruf_abstand") as u32) { return; } // roh
        let woche = (crate::date::seit_start(abs) / 7).to_string();
        let lv = self.world.lohnniveau(self.own);
        let verdient = |c: &Career, p: usize| { let pl = &c.world.players[p]; pl.wage / fair_wage(pl, lv).max(1.0) };
        let p = self.squad().into_iter().filter(|&p| {
            let pl = &self.world.players[p];
            pl.youth == 0 && pl.leihe.is_none() && !pl.listed && !pl.ps.wunsch && crate::berater::typ(pl) > 0 && self.monate_rest(p) > 12.0 && (pl.joined == 0 || abs >= pl.joined + 180)
                && pl.rn as f32 >= r("anruf_spiele") && pl.avg_rating() >= r("anruf_note") && verdient(self, p) < r("anruf_gehalt") as f64 && !self.gehalt_schonzeit(p)
                && !self.negs.iter().any(|n| n.pid == p && n.stage < 2) && zufall(&["berateranruf", &pl.id.to_string(), &woche]) < r("anruf_chance") // roh
        }).min_by(|a, b| verdient(self, *a).partial_cmp(&verdient(self, *b)).unwrap());
        let Some(p) = p else { return };
        self.wm.anruf = abs;
        let (typ, von) = (crate::berater::TYPEN[crate::berater::typ(&self.world.players[p])], self.berater_name(p));
        let k = self.wm_text(&format!("ui.wm.anruf.{typ}"), p); // roh
        let pl = &self.world.players[p];
        let (n, text) = (pl.name.clone(), crate::tf!(&k, pl.name.clone(), format!("{:.1}", pl.avg_rating()), money(pl.wage)));
        let o = [("verhandeln", "ui.wm.anruf.verhandeln"), ("spaeter", "ui.wm.anruf.spaeter"), ("nein", "ui.wm.anruf.nein")]; // roh
        self.msg(2, &von, &crate::tf!("ui.wm.anruf.titel", n), &text, Self::wm_wahl("berater:vertrag", p, &o)); // roh
    }
    /// In the window an adviser offers a client who hardly plays at his club and would fit a gap of ours.
    fn wm_anruf_angebot(&mut self) {
        let abs = self.abs();
        if !self.feature("berater") || self.angebot_faktor() <= 0.0 || (self.wm.angebot > 0 && abs < self.wm.angebot + r("angebot_abstand") as u32) { return; } // roh
        let woche = (crate::date::seit_start(abs) / 7).to_string();
        if zufall(&["beraterangebot", &woche, &self.salz]) >= r("angebot_chance") * self.angebot_faktor() { return; } // roh
        let bedarf: Vec<usize> = self.bedarf(self.own).into_iter().map(|b| b.0).collect();
        let (lv, budget) = (self.club().level, self.transfer_budget);
        let mut kand: Vec<(f32, usize)> = (0..self.world.players.len()).filter(|&p| {
            let pl = &self.world.players[p];
            pl.team >= 0 && pl.team != self.own as i32 && pl.youth == 0 && pl.leihe.is_none() && pl.age <= 32 && pl.ovr >= lv - 2.0 && pl.ovr <= lv + 4.0 && pl.value > 0.0 && pl.value <= budget
                && !matches!(crate::berater::typ(pl), 0 | 3) && bedarf.contains(&crate::kimarkt::gruppe(&pl.pos)) && self.kaderrolle(p) >= 1
        }).map(|p| (zufall(&["klient", &self.world.players[p].id.to_string(), &woche]) + self.berater_beziehung(p) * 0.1, p)).collect(); // roh
        kand.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        let Some(p) = kand.into_iter().take(20).map(|x| x.1).find(|&p| self.can_open(p).is_ok() && self.verkauf_gesperrt(p).is_none() && !self.rivale_tabu(p, self.world.players[p].team as usize, self.own)) else { return };
        self.wm.angebot = abs;
        let von = self.berater_name(p);
        let k = self.wm_text("ui.wm.klient.text", p);
        let pl = &self.world.players[p];
        let vn = self.world.clubs[pl.team as usize].name.clone();
        let (n, text) = (pl.name.clone(), crate::tf!(&k, pl.name.clone(), vn, crate::world::pos_de(&pl.pos), pl.age, money(pl.value), self.club().name.clone()));
        let o = [("verhandeln", "ui.wm.klient.verhandeln"), ("nein", "ui.wm.klient.nein")]; // roh
        self.msg(2, &von, &crate::tf!("ui.wm.klient.titel", n), &text, Self::wm_wahl("berater:klient", p, &o)); // roh
    }
    pub fn berater_antwort(&mut self, sub: &str, p: usize, key: &str) -> String {
        let n = self.world.players[p].name.clone();
        if sub == "klient" {
            if key != "verhandeln" { return t("ui.wm.klient.abgesagt").into(); }
            let pl = &self.world.players[p];
            if pl.team < 0 || pl.team == self.own as i32 { return t("ui.wm.vorbei").into(); }
            return match self.open_neg(p) { Ok(_) => { self.berater_merken(p, 0.5); t("ui.mensch.die_verhandlung_steht_unter_verhandlunge").into() } Err(e) => e };
        }
        if self.world.players[p].team != self.own as i32 { return t("ui.mensch.er_ist_nicht_mehr_bei").into(); }
        match key {
            "verhandeln" => match self.open_neg(p) { Ok(_) => t("ui.mensch.die_verhandlung_steht_unter_verhandlunge").into(), Err(e) => e },
            "spaeter" => {
                self.berater_merken(p, -0.3);
                self.moral_wirkung(p, -1.0, 0, t("ui.wm.anruf.grund"));
                crate::tf!("ui.wm.anruf.antwort.spaeter", n)
            }
            _ => {
                self.berater_merken(p, -1.0);
                self.moral_wirkung(p, -r("anruf_nein_moral"), 0, t("ui.wm.anruf.grund"));
                let ps = &mut self.world.players[p].ps;
                ps.wb = (ps.wb + r("anruf_nein_wb")).min(100.0);
                crate::tf!("ui.wm.anruf.antwort.nein", n)
            }
        }
    }

    // ------------------------------------------------------------ release clauses
    /// We pay another club's release clause: it cannot refuse, the talks with the player begin at once.
    pub fn klausel_ziehen(&mut self, p: usize) -> Result<usize, String> {
        let pl = &self.world.players[p];
        let a = pl.profil.klauseln.ausstieg;
        if a <= 0.0 || pl.team < 0 || pl.team == self.own as i32 { return Err(t("ui.wm.vorbei").into()); }
        if let Some(g) = self.vertrag_kurz_grund(p) { return Err(g); }
        if let Some(g) = self.verkauf_gesperrt(p) { return Err(g); }
        if a > self.transfer_budget { return Err(crate::tf!("ui.wm.klausel.zu_teuer", money(a))); }
        if let Some(x) = self.mensch.neg_sperre.iter().find(|x| x.0 == p && self.abs() < x.1) { return Err(crate::tf!("ui.game.nach_dem_scheitern_will_die", x.1 - self.abs())); }
        self.can_open_klausel(p)?;
        let i = self.neg_anlegen(p);
        self.neg_einig(i, a);
        let (n, vn) = (self.world.players[p].name.clone(), self.world.clubs[self.world.players[p].team as usize].name.clone());
        if self.negs[i].stage == 1 { self.negs[i].text = crate::tf!("ui.wm.klausel.gezogen", money(a), n, vn); }
        Ok(i)
    }
    /// A club pays the clause of one of ours: he has a few days to think, and we have them to fight for him.
    pub fn klausel_fall(&mut self, p: usize, k: usize, a: f64) {
        let id = self.world.players[p].id;
        if self.wm.faelle.iter().any(|f| f.id == id) { return; }
        let bis = self.abs() + self.frist(r("klausel_tage") as u32);
        self.wm.faelle.push(Fall { id, club: k, fee: a, bis, ..Default::default() });
        if bis == self.abs() { self.klausel_entscheiden(self.wm.faelle.len() - 1); return; }
        let (n, kn) = (self.world.players[p].name.clone(), self.world.clubs[k].name.clone());
        let key = self.wm_text("ui.wm.klausel.text", p);
        let text = format!("{}\n\n{}", crate::tf!(&key, kn.clone(), money(a), n.clone(), self.frist_text(bis - self.abs())), self.klausel_haltung(p, k));
        let o = [("kaempfen", "ui.wm.klausel.kaempfen"), ("gehalt", "ui.wm.klausel.gehalt"), ("ziehen", "ui.wm.klausel.ziehen")]; // roh
        self.msg(1, &kn, &crate::tf!("ui.klausel.ausstieg_titel", n), &text, Self::wm_wahl("klauselfall", p, &o)); // roh
        self.inbox[0].frist = bis;
    }
    /// His stance in words, without the line about sales against his will (a clause is no sale of ours).
    fn klausel_haltung(&self, p: usize, k: usize) -> String { self.haltung_text(p, k).replace(t("gs.angebot.ohne_zustimmung"), "").trim_end().to_string() }
    pub fn klauselfall_antwort(&mut self, p: usize, key: &str) -> String {
        let (id, n) = (self.world.players[p].id, self.world.players[p].name.clone());
        let Some(i) = self.wm.faelle.iter().position(|f| f.id == id && !f.erledigt) else { return t("ui.wm.vorbei").into() };
        let k = self.wm.faelle[i].club;
        if key == "ziehen" { self.wm.faelle[i].bis = self.abs(); return crate::tf!("ui.wm.klausel.antwort.ziehen", n); }
        if self.wm.faelle[i].geredet { return t("ui.wm.vorbei").into(); }
        self.wm.faelle[i].geredet = true;
        if key == "gehalt" {
            self.versprechen_geben(p, crate::id("gehalt"));
            let ps = &mut self.world.players[p].ps;
            ps.schub = (ps.schub - r("klausel_gehalt")).max(-30.0);
            let h = self.klausel_haltung(p, k);
            return format!("{}\n{h}", crate::tf!("ui.wm.klausel.antwort.gehalt", n));
        }
        let s = self.haltung_schieben(p, k, -1);
        format!("{s}\n{}", self.klausel_haltung(p, k))
    }
    fn klausel_entscheiden(&mut self, i: usize) {
        let f = self.wm.faelle[i].clone();
        self.wm.faelle[i].erledigt = true;
        let Some(p) = self.pid(f.id) else { return };
        if self.world.players[p].team != self.own as i32 || f.club == self.own || self.world.players[p].leihe.is_some() || self.vorgemerkt(p) { return; }
        for m in self.inbox.iter_mut() { if !m.done && m.action_art() == Some("klauselfall") && matches!(&m.action, Action::Wahl { bezug, .. } if bezug.first() == Some(&p)) { m.done = true; } } // roh
        let (n, kn) = (self.world.players[p].name.clone(), self.world.clubs[f.club].name.clone());
        if self.haltung(p, f.club).zustimmung {
            self.sell(p, f.club, f.fee);
            self.msg(2, &kn, &crate::tf!("ui.klausel.ausstieg_titel", n.clone()), &crate::tf!("ui.klausel.ausstieg_text", kn, money(f.fee), n), Action::None);
        } else {
            let key = self.wm_text("ui.wm.klausel.bleibt", p);
            self.msg(1, &n, &crate::tf!("ui.wm.klausel.bleibt_titel", n.clone()), &crate::tf!(&key, n.clone(), kn), Action::None);
        }
    }
    fn klausel_faelle_tag(&mut self) {
        let abs = self.abs();
        for i in 0..self.wm.faelle.len() { if !self.wm.faelle[i].erledigt && abs >= self.wm.faelle[i].bis { self.klausel_entscheiden(i); } }
        self.wm.faelle.retain(|f| !f.erledigt || abs < f.bis + r("klausel_ruhe") as u32);
    }

    // ------------------------------------------------------------ loans with a purchase option
    /// The buy terms a club attaches to its loan offer: (0 none, 1 option, 2 obligation) and the price.
    pub fn leihangebot_kauf(&self, p: usize, c: usize) -> (u8, f64) {
        if !self.feature("kaufoption") { return (0, 0.0); } // roh
        let pl = &self.world.players[p];
        let z = zufall(&["leihkauf", &pl.id.to_string(), &c.to_string(), &self.abs().to_string()]); // roh
        let preis = |k: &str| round_money(pl.value * r(k) as f64);
        if self.world.clubs[c].balance < pl.value { return (0, 0.0); }
        if z < r("leih_pflicht") && pl.age >= 21 { (2, preis("leih_preis_pflicht")) } else if z < r("leih_pflicht") + r("leih_option") { (1, preis("leih_preis_option")) } else { (0, 0.0) } // roh
    }
    /// „Yes, but without the purchase clause“: does the club still take him?
    pub fn leihe_ohne_kauf(&self, p: usize, c: usize, pflicht: bool) -> bool {
        zufall(&["ohnekauf", &self.world.players[p].id.to_string(), &c.to_string(), &self.world.season.to_string()]) < r(if pflicht { "ohne_pflicht" } else { "ohne_option" }) // roh
    }
    /// The loan of a player at another club ends: does that club buy him? True when he stays there.
    pub fn leihe_kauf_fremd(&mut self, p: usize) -> bool {
        let pl = &self.world.players[p];
        let Some(l) = pl.leihe.clone() else { return false };
        if l.option <= 0.0 || pl.team < 0 || pl.team == self.own as i32 || pl.team as usize == l.von { return false; }
        // he has signed with someone else for the summer: only an obligation still counts
        if !l.pflicht && self.fester_wechsel(p).is_some() { return false; }
        let c = pl.team as usize;
        let k = &self.world.clubs[c];
        let will = k.balance >= l.option && pl.ovr >= k.level - r("zieht_staerke_unter") && pl.value >= l.option * r("zieht_wert") as f64 && pl.apps as f32 >= r("zieht_spiele");
        if !(l.pflicht || will && !self.ki_sperre(p, l.von) && (l.von == self.own || self.ki_budget(c) >= l.option && self.niveau_verstoss(p, c, l.option, false).is_none()) && self.feature("kaufoption")) { return false; } // roh
        self.leihe_endet(p);
        self.weiterverkauf_abrechnen(p, l.von, l.option);
        self.world.clubs[c].balance -= l.option;
        self.world.abloese.insert(p, l.option);
        let (n, cn, vn) = (pl_name(self, p), self.world.clubs[c].name.clone(), self.world.clubs[l.von].name.clone());
        let lv = self.world.lohnniveau(c);
        let season = self.world.season;
        let abs = self.abs();
        let pl = &mut self.world.players[p];
        pl.leihe = None;
        pl.ent.nw.jugend = 0;
        pl.ent.nw.leih_start = None;
        pl.ent.nw.faktor = 0.0;
        pl.joined = abs;
        pl.listed = false;
        pl.ps.wunsch = false;
        pl.contract_end = season + contract_years(pl.age);
        pl.wage = fair_wage(pl, lv);
        let sell_on = pl.profil.klauseln.weiterverkauf;
        pl.profil.klauseln = Default::default();
        pl.profil.klauseln.weiterverkauf = sell_on;
        if l.von == self.own {
            self.book(t("ui.game.abloesen_verkauf"), l.option);
            self.transfer_budget += l.option * 0.5;
            let key = self.wm_text(if l.pflicht { "ui.wm.leihe.pflicht" } else { "ui.wm.leihe.gezogen" }, p);
            self.msg(2, t("ui.game.transferabteilung"), &crate::tf!("ui.wm.leihe.titel", n.clone(), cn.clone()), &crate::tf!(&key, cn.clone(), n.clone(), money(l.option)), Action::None);
        } else { self.world.clubs[l.von].balance += l.option; }
        if l.von == self.own || self.world.players[p].ovr >= 78.0 { self.news_transfer(&crate::tf!("ui.wm.leihe.titel", n.clone(), cn.clone()), &crate::tf!("ui.wm.leihe.news", cn, n, vn, money(l.option))); }
        true
    }
    /// Three weeks before the loan of one of ours ends: he says where he stands, the option is ours to draw.
    fn leih_erinnerung_tag(&mut self) {
        if !self.feature("kaufoption") { return; } // roh
        let abs = self.abs();
        for p in self.squad() {
            let Some(l) = self.world.players[p].leihe.clone() else { continue };
            let ende = if l.bis_tag > 0 { l.bis_tag } else { l.bis * crate::date::SEASON_DAYS + crate::world::LEAGUE_END };
            if l.von == self.own || l.option <= 0.0 || abs + r("leih_erinnerung") as u32 != ende { continue; }
            let (n, vn) = (pl_name(self, p), self.world.clubs[l.von].name.clone());
            let titel = crate::tf!("ui.wm.leihe.ende_titel", n.clone());
            if l.pflicht { self.msg(2, t("ui.game.transferabteilung"), &titel, &crate::tf!("ui.wm.leihe.ende_pflicht", n, money(l.option), vn), Action::None); continue; }
            let l8: Vec<f32> = self.world.players[p].ps.einsatz.iter().rev().take(8).copied().collect();
            let gern = l8.iter().sum::<f32>() / l8.len().max(1) as f32 >= 0.5;
            let key = self.wm_text(if gern { "ui.wm.leihe.ende_gern" } else { "ui.wm.leihe.ende_offen" }, p);
            let o = [("kaufen", "ui.wm.leihe.kaufen"), ("lassen", "ui.wm.leihe.lassen")]; // roh
            self.msg(1, t("ui.game.transferabteilung"), &titel, &crate::tf!(&key, n, money(l.option), vn, money(self.world.players[p].value), l.rueckkehr()), Self::wm_wahl("leihkauf", p, &o)); // roh
        }
    }
    pub fn leihkauf_antwort(&mut self, p: usize, key: &str) -> String {
        if key != "kaufen" { return t("ui.wm.leihe.gelassen").into(); }
        if self.world.players[p].team != self.own as i32 { return t("ui.mensch.er_ist_nicht_mehr_bei").into(); }
        match self.kaufoption(p) { Ok(()) => t("ui.pages.kaufoption_gezogen").into(), Err(e) => e }
    }
}
fn pl_name(c: &Career, p: usize) -> String { c.world.players[p].name.clone() }

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.psyche_an();
        c.world.day = 151;
        c
    }
    #[test]
    fn bankspieler_will_weg() {
        let mut c = karriere();
        let p = c.squad()[0];
        c.world.players[p].ovr = c.club().level + 1.0;
        c.world.players[p].pos = "CMF".into();
        c.world.players[p].age = 20;
        c.world.players[p].contract_end = c.world.season + 3;
        for q in c.squad() { c.world.players[q].ps.einsatz = vec![1.0; 10]; }
        c.world.players[p].ps.einsatz = vec![0.0; 10];
        let id = c.world.players[p].id;
        for q in c.squad() { let x = &mut c.world.players[q]; x.inj = 0; x.susp = 0; if q != p { x.ovr = x.ovr.min(c.world.clubs[c.own].level); } }
        for d in 1..=10 {
            let el = c.squad().into_iter().filter(|&q| q != p).map(|q| crate::kabinenlage::Einsatz { id: c.world.players[q].id, min: 90, start: true, note: 6.5 }).collect();
            c.mensch.elfen.push(crate::kabinenlage::Elf { abs: d, el, fehlt: vec![], gt: 1 });
        }
        c.aus.push("wechselwunsch".into());
        for _ in 0..60 { c.wm_wunsch_neu(); c.world.day += 1; }
        assert!(c.wm.wuensche.is_empty(), "switched off: no wishes");
        c.aus.clear();
        c.world.day = 151;
        for _ in 0..150 { c.wm_wunsch_neu(); if c.wm.wuensche.iter().any(|w| w.id == id) { break; } c.world.day = 151 + (c.world.day + 7) % 100; c.wm.wunsch = 0; c.wm.wuensche.clear(); c.salz.push('x'); }
        assert!(c.wm.wuensche.iter().any(|w| w.id == id), "match after match on the bench: he asks to leave");
        let m = c.inbox.iter().find(|m| m.action_art() == Some("wunsch")).unwrap();
        assert!(!m.title.is_empty() && !m.body.contains('%') && m.body.len() > 40, "{}", m.body);
        // he stays keen to leave day by day while the wish is open
        for _ in 0..20 { c.psyche_tag(); }
        assert!(c.world.players[p].ps.wunsch);
        // a refusal counts, regular matches end it
        assert!(!c.wunsch_antwort(p, "nein").is_empty());
        assert_eq!(c.wm.wuensche[0].stand, 3);
        c.world.players[p].ps.einsatz = vec![1.0; 10];
        c.world.players[p].profil.verletzungen.clear();
        c.world.players[p].inj = 0;
        c.wm.wuensche[0].seit = c.abs() - 30;
        c.wm_wuensche_pflegen();
        assert!(c.wm.wuensche.is_empty() && !c.world.players[p].ps.wunsch);
    }
    #[test]
    fn handschlag_bis_zum_sommer() {
        let mut c = karriere();
        let p = c.squad()[0];
        let (id, vertrag) = (c.world.players[p].id, c.world.players[p].contract_end);
        c.world.players[p].ps.bez = 100.0;
        let seit = c.abs();
        c.wm.wuensche.push(Wunsch { id, art: 1, ziel: 1, seit, vertrag, ..Default::default() });
        for i in 0..10 { c.world.players[p].ps.ch.resize(10, 50.0); c.world.players[p].ps.ch[i] = 100.0; }
        c.wunsch_antwort(p, "saison");
        assert_eq!(c.wm.wuensche[0].stand, 2, "one more season by handshake");
        assert_eq!(c.wunsch_plus(p), 0.0);
        c.world.season += 1; c.world.day = 2;
        c.wm_wuensche_pflegen();
        assert_eq!(c.wm.wuensche[0].stand, 0, "in summer he reminds the coach");
        c.wunsch_antwort(p, "freigabe");
        assert!(c.mensch.versprechen.iter().any(|v| v.pid == p && v.art == "freigabe"));
    }
    #[test]
    fn klausel_beide_richtungen() {
        let mut c = karriere();
        c.world.day = 10;
        c.transfer_budget = 1e9;
        // ours: another club pays, he has days to think and decides himself
        let p = c.squad()[0];
        let k = 1;
        c.world.clubs[k].balance = 1e9;
        c.klausel_fall(p, k, 5e6);
        assert_eq!(c.world.players[p].team, 0, "nobody is gone at once");
        c.world.players[p].ps.schub = -300.0;
        c.world.day += 3;
        c.klausel_faelle_tag();
        assert_eq!(c.world.players[p].team, 0, "he does not want to: he stays");
        c.wm.faelle.clear();
        c.klausel_fall(p, k, 5e6);
        c.world.players[p].ps.schub = 300.0;
        c.world.day += 3;
        c.klausel_faelle_tag();
        assert_eq!(c.world.players[p].team, k as i32);
        // theirs: an unsellable player can be had for his clause
        let q = c.world.clubs[2].squad.clone().into_iter().find(|&q| c.can_open_klausel(q).is_ok() && c.verkauf_gesperrt(q).is_none()).unwrap();
        assert!(c.klausel_ziehen(q).is_err(), "no clause");
        c.world.players[q].profil.klauseln.ausstieg = 3e6;
        let i = c.klausel_ziehen(q).unwrap();
        assert!(c.negs[i].stage == 1 && c.negs[i].fee == 3e6 && c.negs[i].text.contains(&c.world.players[q].name));
    }
    #[test]
    fn verliehen_mit_kauf() {
        let mut c = karriere();
        c.world.day = 10;
        let (p, q) = (c.squad()[20], c.squad()[19]);
        // a club both would join on loan (Kai 20.12.: a player can turn a loan down)
        let k = (1..c.world.clubs.len()).find(|&k| k != c.own && [p, q, c.squad()[18]].iter().all(|&x| c.leihe_will(x, k, true))).unwrap();
        c.world.clubs[k].balance = 1e9;
        c.leihe_antwort(&format!("{k}:0:50:1:2000000:1"), p, "ja");
        c.leihe_antwort(&format!("{k}:0:50:1:2000000:0"), q, "ja");
        let l = c.world.players[p].leihe.clone().unwrap();
        assert!(l.option == 2e6 && l.pflicht);
        c.world.players[q].value = 1.0; // the option is not worth it
        let b = c.club().balance;
        c.leihen_ende();
        assert_eq!((c.world.players[p].team, c.world.players[q].team), (k as i32, c.own as i32));
        assert!((c.club().balance - b - 2e6).abs() < 1.0);
        assert_eq!(c.world.clubs[k].squad.iter().filter(|&&x| x == p).count(), 1);
        // old messages without buy terms still work
        c.leihe_antwort(&format!("{k}:0:50:1"), c.squad()[18], "ja");
        assert_eq!(c.world.players.iter().filter(|x| x.leihe.as_ref().is_some_and(|l| l.von == 0 && l.option > 0.0)).count(), 0);
    }
    #[test]
    fn leihe_nie_bei_uns_verkauft() {
        let mut c = karriere();
        c.world.day = 10;
        let p = c.squad()[0];
        for q in 0..c.world.clubs.len() { c.world.clubs[q].balance = 1e9; }
        c.world.players[p].profil.klauseln.ausstieg = 1.0;
        c.world.players[p].leihe = Some(crate::transfer::Leihe { von: 1, bis: c.world.season, anteil: 0.5, option: 0.0, spielzeit: false, grund: String::new(), start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0 });
        for _ in 0..30 { c.ausstieg_woche(); c.world.day += 7; }
        assert!(c.wm.faelle.is_empty() && c.world.players[p].team == 0);
    }
    #[test]
    fn berater_rufen_an() {
        let mut c = karriere();
        c.world.day = 10;
        c.transfer_budget = 1e9;
        c.own = (1..c.world.clubs.len()).min_by_key(|&k| (c.world.clubs[k].level - 70.0).abs() as u32).unwrap(); // a mid-table club
        let p = c.squad().into_iter().find(|&p| crate::berater::typ(&c.world.players[p]) > 0).unwrap();
        let pl = &mut c.world.players[p];
        pl.contract_end = 5; pl.rn = 20; pl.rsum = 160.0; pl.wage = 1.0;
        for _ in 0..80 { c.wm_anruf_eigen(); c.wm_anruf_angebot(); c.world.day = 10 + (c.world.day + 7) % 30; c.world.season += (c.world.day < 17) as u32; c.world.players[p].contract_end = c.world.season + 4; }
        let art = |a: &str| c.inbox.iter().find(|m| matches!(&m.action, Action::Wahl { art, .. } if art == a)).map(|m| m.body.clone());
        let (a, b) = (art("berater:vertrag").expect("adviser of an own player"), art("berater:klient").expect("client on offer"));
        assert!(!a.contains('%') && !b.contains('%') && a.len() > 40 && b.len() > 40, "{a}\n{b}");
        let bez = c.berater_beziehung(p);
        c.berater_antwort("vertrag", p, "nein");
        assert!(c.berater_beziehung(p) < bez);
    }
    #[test]
    fn liegen_gelassen_entscheidet_nichts() {
        let mut c = karriere();
        let p = c.squad()[0];
        let (id, vertrag, seit) = (c.world.players[p].id, c.world.players[p].contract_end, c.abs());
        c.wm.wuensche.push(Wunsch { id, art: 1, ziel: 1, seit, vertrag, ..Default::default() });
        c.wunsch_melden(p, 1, 1, false);
        c.delegieren(0);
        assert!(c.inbox[0].done && c.wm.wuensche[0].stand == 0 && !c.world.players[p].listed, "the assistant releases nobody");
        // an adviser's client plays elsewhere: the offer is not closed as out of date
        let q = c.world.clubs[1].squad[0];
        c.msg(2, "x", "y", "z", Career::wm_wahl("berater:klient", q, &[("verhandeln", "a"), ("nein", "b")]));
        c.posteingang_tag();
        assert!(!c.inbox[0].done);
    }
    /// Discord 27.12.: Boca was offered River's players. No offer goes across a derby, either way, unless the player is on the transfer list.
    #[test]
    fn kein_angebot_ueber_das_derby() {
        let mut c = karriere();
        let v = |c: &Career, n: &str| c.world.clubs.iter().position(|x| x.name == n).unwrap();
        let (boca, river) = (v(&c, "CA Boca Juniors"), v(&c, "CA River Plate"));
        c.own = boca;
        c.world.day = 10;
        assert_eq!(c.world.derby(boca, river), Some("Superclásico"));
        // only River has money, and only River's players are worth anything
        let lv = c.club().level;
        for (k, x) in c.world.clubs.iter_mut().enumerate() { x.balance = if k == river { 1e12 } else { 0.0 }; }
        for x in c.world.players.iter_mut() { if x.team == river as i32 { x.value = 1e6; x.ovr = lv + 1.0; } else if x.team != boca as i32 { x.value = 0.0; } }
        // an adviser calls for somebody outside his club's first eleven
        for p in c.world.clubs[river].squad.clone().into_iter().take(11) { c.world.players[p].ovr = lv + 3.0; }
        c.world.clubs[river].level = lv + 3.0;
        c.world.clubs[river].rep = c.club().rep + 20.0;
        // our regulars are just below the club's level: that is the gap an adviser calls about
        for p in c.squad() { c.world.players[p].ovr = lv - 0.5; }
        c.world.clubs[boca].balance = 1e9;
        let lauf = |c: &Career, liste: bool| {
            let mut c = c.clone();
            for x in c.world.players.iter_mut() { x.listed = liste; }
            for i in 0..60 { c.world.day = 10 + i % 20; c.world.season += (i % 20 == 0) as u32; c.transfer_budget = 1e9; c.wm_anruf_angebot(); c.angebote_woche(); for p in c.squad() { c.world.players[p].listed = liste; } }
            let an_uns = c.inbox.iter().filter(|m| matches!(&m.action, Action::Wahl { art, bezug, .. } if art == "berater:klient" && c.world.players[bezug[0]].team == river as i32)).count();
            let fuer_uns = c.inbox.iter().filter(|m| matches!(m.action, Action::TransferOffer { club, .. } if club == river)).count();
            (an_uns, fuer_uns)
        };
        assert_eq!(lauf(&c, false), (0, 0));
        let (a, f) = lauf(&c, true);
        assert!(a > 0 && f > 0, "from the list it still goes: {a} {f}");
        let p = c.squad()[0];
        assert_ne!(c.wunschverein(p), Some(river));
        // the same names in two countries are no derby, and his stance on the move is 25 better then
        let wert = c.haltung(p, river).wert;
        assert!(c.haltung(p, river).gruende.contains(&("rivale", -1)));
        assert!(c.haltung_text(p, river).contains(&crate::tf!("gs.angebot.grund.rivale.minus", "CA River Plate")));
        let l = c.world.clubs[river].league;
        c.world.clubs[boca].league = (0..c.world.leagues.len()).find(|&x| c.world.leagues[x].land != c.world.leagues[l].land).unwrap();
        assert_eq!(c.world.derby(boca, river), None);
        assert_eq!(c.haltung(p, river).wert, wert + 25);
        assert_eq!(c.wunschverein(p), Some(river), "the only club that could pay him");
    }
}
