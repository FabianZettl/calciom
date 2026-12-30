//! Vertragsklauseln (Punkt 6): release clause, bonuses per goal and per match, a yearly raise, and for sales a sell-on
//! share and a buy-back option. Negotiated in the round model (their worth counts like part of the wage, or for a buyer
//! like part of the fee), shown in the contract sheet and the profile, and they work: bonuses are paid after each match,
//! the raise comes each season, other clubs can pay the release clause, a sale passes the share on, a buy-back can be
//! drawn. Numbers in assets/regeln/klauseln.toml (from the original where it has them).
use crate::game::*;
use crate::world::{money, round_money};
use serde::{Deserialize, Serialize};

fn f(k: &str) -> f32 { crate::regeln::f("klauseln", k) }
fn stufe(k: &str, i: u8) -> f64 { crate::mensch::arr("klauseln", k).get(i as usize).and_then(|v| v.as_f64()).unwrap_or(0.0) }

/// Clauses of a contract (also the choice in a negotiation: the steps of klauseln.toml).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Klauseln {
    /// Release clause: the fee another club may pay (0 = none).
    pub ausstieg: f64,
    pub praemie_tor: f64,
    pub praemie_einsatz: f64,
    /// Bonus per title the club wins (paid at the end of the season).
    pub praemie_titel: f64,
    /// Bonus each time his season's matches for us (`saison_bei_uns`) reach a mark of `praemie.meilensteine` (10, 15, 20).
    pub praemie_meilenstein: f64,
    /// The season and its marks already paid; None only in saves from before 23.12. (`meilensteinpraemien_nachtragen`).
    pub meilensteine_bezahlt: Option<(u32, Vec<u32>)>,
    /// Bonus when the club stays up (paid at the end of the season).
    pub praemie_klassenerhalt: f64,
    /// Raise of the wage at each new season of the contract (0.05 = +5 %).
    pub steigerung: f32,
    /// Sell-on: the club that gets a share of the next sale, and the share in per cent.
    pub weiterverkauf: Option<(usize, u8)>,
    /// Buy-back: the club that may buy the player back, the fee, until which season.
    pub rueckkauf: Option<(usize, f64, u32)>,
}
/// The choice in a negotiation as step numbers (release, goal bonus, match bonus, raise, sell-on, buy-back).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Wahl { pub ausstieg: u8, pub tor: u8, pub einsatz: u8, pub steigerung: u8, pub weiterverkauf: u8, pub rueckkauf: u8, pub titel: u8, pub raten: u8, pub bonus: u8, pub meilenstein: u8, pub klassenerhalt: u8,
    /// A purchase (wechseltermin.rs), all as abs days: he moves from this day on (0: with the window), and after it stays
    /// at his club on loan until this day (0: he joins us).
    pub ab: u32, pub leihe_bis: u32,
    /// His market value at the signature, which the release clause is a multiple of (0: his value now).
    pub wert: f64 }

/// A payment still to come from a transfer in instalments (+ to us, − from us), due on an absolute day.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Rate { pub faellig: u32, pub betrag: f64, pub spieler: String, pub verein: usize }
/// A conditional add-on of a transfer: paid once the player has played `noetig` competitive matches for the buying club's
/// first team since the move. `taeglich`: counted match by match; false only in saves from before 23.12. (`boni_nachtragen`).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Bonus { pub pid: usize, pub kaeufer: usize, pub verkaeufer: usize, pub betrag: f64, pub noetig: u16, pub gespielt: u16, #[serde(default)] pub taeglich: bool }

/// What instalments and an add-on are worth to the selling club, as a share of the fee (− instalments, + expected add-on).
pub fn zahlweise_anteil(w: &Wahl) -> f64 {
    let a = crate::regeln::wert("klauseln", "raten.abschlag").as_array().and_then(|v| v.get(w.raten as usize)).and_then(|x| x.as_f64()).unwrap_or(0.0);
    let b = crate::regeln::wert("klauseln", "bonus.stufen").as_array().and_then(|v| v.get(w.bonus as usize)).and_then(|x| x.as_f64()).unwrap_or(0.0);
    -a + b * crate::regeln::f("klauseln", "bonus.erwartung") as f64
}

/// What is paid on the day of the move, the rest comes in equal instalments.
pub fn sofort(fee: f64, w: &Wahl) -> f64 { let teile = w.raten as f64 + 1.0; fee - round_money(fee / teile) * (teile - 1.0) }

/// The marks of the milestone bonus.
pub fn marken() -> Vec<u32> { crate::mensch::arr("klauseln", "praemie.meilensteine").iter().filter_map(|m| m.as_i64()).map(|m| m as u32).collect() }
/// The marks as shown in the negotiation and the contract: "10/15/20".
pub fn marken_text() -> String { marken().iter().map(|m| m.to_string()).collect::<Vec<_>>().join("/") }

impl Career {
    /// Does the player want a release clause? (werte.py: ego from 0.7 or the trait „selbstbewusst“)
    pub fn will_ausstieg(&self, p: usize) -> bool {
        let pl = &self.world.players[p];
        crate::mensch::cw(pl, crate::mensch::EGO) >= f("ausstieg.ego_ab") || crate::entwicklung::merkmale_schaetzen(pl).iter().any(|m| m == crate::id("selbstbewusst"))
    }
    /// What the chosen clauses are worth to the player per year, in wage (werte.py): bonuses by what he expects to score
    /// and play, the release clause by his ambition (half when it is so high nobody pays it), a raise by its average over
    /// the contract; a missing release clause he wants counts against.
    pub fn klausel_wert_spieler(&self, p: usize, w: &Wahl, wage: f64, years: u32) -> f64 {
        let pl = &self.world.players[p];
        let mut v = self.praemien_erwartung(p, w, wage);
        let ehrgeiz = crate::mensch::cw(pl, crate::mensch::EHRGEIZ) as f64 / 100.0;
        let a = stufe("ausstieg.stufen", w.ausstieg);
        if a > 0.0 { v += wage * f("ausstieg.wert") as f64 * if a > f("ausstieg.sicher_ab") as f64 { 0.5 } else { 1.0 } * (0.5 + ehrgeiz); }
        else if self.will_ausstieg(p) { v -= wage * f("ausstieg.fehlt") as f64; }
        v += wage * stufe("steigerung.stufen", w.steigerung) * (years.max(1) - 1) as f64 / 2.0;
        v
    }
    /// The bonuses he expects to earn in a year (and the club expects to pay): goals and matches by his position, the
    /// marks of matches, titles, staying up.
    pub fn praemien_erwartung(&self, p: usize, w: &Wahl, wage: f64) -> f64 {
        let pl = &self.world.players[p];
        let tore = crate::regeln::wert("klauseln", &format!("praemie.erwartung_tore.{}", pl.pos)).as_f64().unwrap_or(2.0);
        stufe("praemie.tor_stufen", w.tor) * wage * tore + stufe("praemie.einsatz_stufen", w.einsatz) * wage * f("praemie.erwartung_einsaetze") as f64
            + stufe("praemie.titel_stufen", w.titel) * wage * f("praemie.erwartung_titel") as f64
            + stufe("praemie.meilenstein_stufen", w.meilenstein) * wage * f("praemie.erwartung_meilensteine") as f64
            + stufe("praemie.klassenerhalt_stufen", w.klassenerhalt) * wage * f("praemie.erwartung_klassenerhalt") as f64
    }
    /// What the sell-on share and the buy-back option cost a buyer (transfer stage of a sale), as fee.
    pub fn klausel_kosten_kaeufer(&self, p: usize, w: &Wahl, fee: f64) -> f64 {
        let mw = self.world.players[p].value;
        let mut k = stufe("weiterverkauf.stufen", w.weiterverkauf) / 100.0 * mw * f("weiterverkauf.erwartung") as f64;
        let r = stufe("rueckkauf.stufen", w.rueckkauf) * mw;
        if r > 0.0 { k += (mw * f("rueckkauf.basis") as f64 - r).max(0.0) * f("rueckkauf.erwartung") as f64 + mw * f("rueckkauf.grund") as f64; }
        let _ = fee;
        k
    }
    /// The clauses' worth in the units of the round model for negotiation i: + for the player (wage), − for a buyer.
    pub fn klausel_kv(&self, n: &Neg) -> f64 {
        // instalments and add-ons on the fee (Fabian 24.11.): for a purchase they change what the seller gets; for a sale
        // (our demand against the buyer) the buyer saves what we give up
        if n.verkauf { -self.klausel_kosten_kaeufer(n.pid, &n.kl, n.fee) - n.fee * zahlweise_anteil(&n.kl) } else if n.stage == 1 { self.klausel_wert_spieler(n.pid, &n.kl, n.wage, n.years) + self.wunsch_wert(n) + self.warte_wert(n) } else { n.fee * zahlweise_anteil(&n.kl) + self.tauschwert(n) + self.termin_wert(n) }
    }
    /// The signed contract takes the clauses (purchase or renewal; for a sale the buyer's club holds them for us).
    pub fn klauseln_unterschrift(&mut self, n: &Neg) {
        if !n.verkauf { self.klauseln_antreten(n.pid, &n.kl, n.wage); return; }
        let (season, mw) = (self.world.season, self.world.players[n.pid].value);
        let k = &mut self.world.players[n.pid].profil.klauseln;
        let pct = stufe("weiterverkauf.stufen", n.kl.weiterverkauf) as u8;
        k.weiterverkauf = (pct > 0).then_some((self.own, pct));
        let r = stufe("rueckkauf.stufen", n.kl.rueckkauf) * mw;
        k.rueckkauf = (r > 0.0).then(|| (self.own, round_money(r), season + f("rueckkauf.saisons") as u32));
        k.ausstieg = 0.0; k.praemie_tor = 0.0; k.praemie_einsatz = 0.0; k.praemie_titel = 0.0; k.steigerung = 0.0; k.praemie_meilenstein = 0.0; k.praemie_klassenerhalt = 0.0;
    }
    /// His contract with us begins: the clauses `kl` at the wage `wage`.
    pub fn klauseln_antreten(&mut self, p: usize, kl: &Wahl, wage: f64) {
        let season = self.world.season;
        let mw = if kl.wert > 0.0 { kl.wert } else { self.world.players[p].value };
        let k = &mut self.world.players[p].profil.klauseln;
        k.ausstieg = round_money(stufe("ausstieg.stufen", kl.ausstieg) * mw);
        k.praemie_tor = round_money(stufe("praemie.tor_stufen", kl.tor) * wage);
        k.praemie_einsatz = round_money(stufe("praemie.einsatz_stufen", kl.einsatz) * wage);
        k.praemie_titel = round_money(stufe("praemie.titel_stufen", kl.titel) * wage);
        k.steigerung = stufe("steigerung.stufen", kl.steigerung) as f32;
        k.praemie_meilenstein = round_money(stufe("praemie.meilenstein_stufen", kl.meilenstein) * wage);
        k.praemie_klassenerhalt = round_money(stufe("praemie.klassenerhalt_stufen", kl.klassenerhalt) * wage);
        k.meilensteine_bezahlt.get_or_insert((season, vec![]));
    }
    /// After an own match: bonuses for goals and matches of own players with such clauses.
    pub fn praemien_nach_spiel(&mut self, res: &crate::world::MatchResult, freundschaft: bool) {
        let mut summe = 0.0;
        for &(p, _) in &res.minutes { if self.world.players[p].team == self.own as i32 { summe += self.world.players[p].profil.klauseln.praemie_einsatz; } }
        for e in res.events.iter().filter(|e| e.kind == 0) { if self.world.players[e.pid].team == self.own as i32 { summe += self.world.players[e.pid].profil.klauseln.praemie_tor; } }
        if !freundschaft { for &(p, _) in &res.minutes { summe += self.meilensteinpraemie(p); } }
        if summe > 0.0 { self.book(crate::inhalt::t("ui.klausel.buchung_praemien"), -summe); }
        if !freundschaft { self.boni_nach_spiel(&res.minutes.iter().map(|x| x.0).collect::<Vec<_>>()); }
    }
    /// The milestone bonus due after a competitive match he played (the figures already count it); each mark once a season.
    fn meilensteinpraemie(&mut self, p: usize) -> f64 {
        let (season, spiele) = (self.world.season, self.saison_bei_uns(p).0);
        let pl = &mut self.world.players[p];
        let k = &mut pl.profil.klauseln;
        if pl.team != self.own as i32 || k.praemie_meilenstein <= 0.0 || !marken().contains(&spiele) { return 0.0; }
        let bezahlt = k.meilensteine_bezahlt.get_or_insert_default();
        if bezahlt.0 != season { *bezahlt = (season, vec![]); }
        if bezahlt.1.contains(&spiele) { return 0.0; }
        bezahlt.1.push(spiele);
        k.praemie_meilenstein
    }
    /// Saves from before 23.12. paid by all matches of the season, wherever played: the marks passed in our matches
    /// count as paid, so none comes twice.
    /// shortcut: takes our matches as his latest of the season, a mark may stay unpaid once after a loan back; only the season of the update.
    pub fn meilensteinpraemien_nachtragen(&mut self) {
        for p in 0..self.world.players.len() {
            let pl = &self.world.players[p];
            if pl.profil.klauseln.praemie_meilenstein <= 0.0 || pl.profil.klauseln.meilensteine_bezahlt.is_some() { continue; }
            let alle = pl.apps as u32;
            let vorher = alle.saturating_sub(self.saison_bei_uns(p).0);
            let bezahlt = marken().into_iter().filter(|&m| m > vorher && m <= alle).collect();
            self.world.players[p].profil.klauseln.meilensteine_bezahlt = Some((self.world.season, bezahlt));
        }
    }
    /// The own club's titles of this season by name, the league title too before it is in the honours.
    pub fn eigene_saisontitel(&self) -> Vec<String> {
        let w = &self.world;
        let mut v: Vec<String> = w.titles.iter().filter(|t| t.club == self.own && t.season == w.season).map(|t| t.comp.clone()).collect();
        v.extend(w.offene_meister().into_iter().filter(|x| x.1 == self.own).map(|x| w.leagues[x.0].name.clone()));
        v
    }
    /// New season: title bonuses for the titles of the season just ended, the raise of every own player whose contract
    /// runs on.
    pub fn klauseln_saison(&mut self) {
        let season = self.world.season;
        // up to now a cup was paid at once and again a year later, the league title only a year later: what a save from
        // before still owes is last season's league title
        let offen = if self.titelpraemie_bis < season { self.world.titles.iter().filter(|t| t.club == self.own && t.season + 1 == season && self.world.leagues.iter().any(|l| l.name == t.comp)).count() } else { 0 };
        let titel = (self.eigene_saisontitel().len() + offen) as f64;
        self.titelpraemie_bis = season + 1;
        let l = self.league();
        let n = self.world.leagues[l].teams.len();
        let drin = self.world.table(l).iter().position(|r| r.club == self.own).map_or(false, |i| i + 1 + self.world.ab_von(l) <= n);
        let summe: f64 = self.squad().iter().map(|&p| { let k = &self.world.players[p].profil.klauseln; k.praemie_titel * titel + if drin { k.praemie_klassenerhalt } else { 0.0 } }).sum();
        if summe > 0.0 { self.book(crate::inhalt::t("ui.klausel.buchung_praemien"), -summe); }
        for p in self.squad() {
            let pl = &mut self.world.players[p];
            if pl.profil.klauseln.steigerung > 0.0 && pl.contract_end >= season { pl.wage = round_money(pl.wage * (1.0 + pl.profil.klauseln.steigerung as f64)); }
            if pl.contract_end < season { pl.profil.klauseln.ausstieg = 0.0; pl.profil.klauseln.praemie_tor = 0.0; pl.profil.klauseln.praemie_einsatz = 0.0; pl.profil.klauseln.praemie_titel = 0.0; pl.profil.klauseln.steigerung = 0.0; pl.profil.klauseln.praemie_meilenstein = 0.0; pl.profil.klauseln.praemie_klassenerhalt = 0.0; }
        }
    }
    /// Weekly in an open window: a club that can pay the release clause and offers a sporting step may pay it; the player
    /// goes, the coach can't stop it.
    pub fn ausstieg_woche(&mut self) {
        let abs = self.abs();
        let woche = (crate::date::seit_start(abs) / 7).to_string();
        // a player outgrows his release clause (FC-26 wish): a warning while there is still time to raise it
        let season = self.world.season;
        for p in self.squad() {
            let (a, value, id) = { let pl = &self.world.players[p]; (pl.profil.klauseln.ausstieg, pl.value, pl.id) };
            if a <= 0.0 || value * f("ausstieg.zieh_bis") as f64 * f("ausstieg.warnen_ab") as f64 <= a { continue; }
            if self.mensch.story_erzaehlt.iter().any(|x| x.0 == "warn_klausel" && x.2 == id && x.1 / crate::date::SEASON_DAYS == season) { continue; } // roh
            self.mensch.story_erzaehlt.push(("warn_klausel".into(), abs, id)); // roh
            let n = self.world.players[p].name.clone();
            let opts = vec![("verlaengern".to_string(), crate::inhalt::t("vv.warn.verlaengern").to_string()), ("lassen".to_string(), crate::inhalt::t("vv.warn.lassen").to_string())]; // roh
            self.msg(1, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.klausel.warn_titel", n.clone()), &crate::tf!("ui.klausel.warn_text", n, money(a), money(value)), Action::Wahl { art: "vvwarn:k".into(), bezug: vec![p], optionen: opts }); // roh
        }
        if self.ohne_ki_klauseln { return; }
        for p in self.squad() {
            let (a, value, ovr, id) = { let pl = &self.world.players[p]; (pl.profil.klauseln.ausstieg, pl.value, pl.ovr, pl.id) };
            if a <= 0.0 || a > value * f("ausstieg.zieh_bis") as f64 || self.world.players[p].leihe.is_some() || self.fester_wechsel(p).is_some() || self.ist_unverkaeuflich(p) { continue; }
            if crate::mensch::zufall(&[crate::id("ausstieg"), &id.to_string(), &woche]) >= f("ausstieg.chance_woche") { continue; }
            let eigen = self.club().level;
            let Some(k) = (0..self.world.clubs.len()).filter(|&k| k != self.own && self.world.erste_von(k).is_none() && self.world.clubs[k].level > eigen && self.world.clubs[k].balance >= a && (self.world.clubs[k].level - ovr).abs() <= 6.0)
                .max_by(|x, y| self.world.clubs[*x].level.partial_cmp(&self.world.clubs[*y].level).unwrap()) else { continue };
            let (n, kn) = (self.world.players[p].name.clone(), self.world.clubs[k].name.clone());
            if self.feature("berater") { self.klausel_fall(p, k, a); continue; } // roh
            self.sell(p, k, a);
            self.msg(2, &kn, &crate::tf!("ui.klausel.ausstieg_titel", n), &crate::tf!("ui.klausel.ausstieg_text", kn, money(a), n), Action::None);
        }
    }
    /// Release clauses of other clubs' players (fl/sim transfers.json markt.clause): at the world start a share of them gets
    /// one at market value × 1.7, so do a share of the AI's renewals. Each player decided once by his id.
    pub fn ki_klauseln_saeen(&mut self) {
        if self.klauseln_gesaet { return; }
        self.klauseln_gesaet = true;
        for p in 0..self.world.players.len() {
            let pl = &self.world.players[p];
            if pl.team < 0 || pl.team == self.own as i32 || pl.youth > 0 || pl.profil.sofifa > 0 { continue; } // real clauses come from SoFIFA (sofifa.rs)
            if crate::mensch::zufall(&[crate::id("klausel_welt"), &pl.id.to_string()]) < f("ki.anteil_welt") { let v = round_money(pl.value * f("ki.faktor") as f64); self.world.players[p].profil.klauseln.ausstieg = v; }
        }
    }
    /// An AI club renews a contract: with a share it carries a release clause.
    pub fn ki_verlaengerung_klausel(&mut self, p: usize) {
        let id = self.world.players[p].id.to_string();
        let s = self.world.season.to_string();
        if crate::mensch::zufall(&[crate::id("klausel_ki"), &id, &s]) < f("ki.anteil_verlaengerung") {
            self.world.players[p].profil.klauseln.ausstieg = round_money(self.world.players[p].value * f("ki.faktor") as f64);
        }
    }
    /// Weekly in an open window: AI clubs pay release clauses of other AI clubs' players (a sporting step, the money
    /// there, at most `ki.je_woche` a week); the buying club takes the clause's fee from its balance.
    pub fn ki_ausstieg_woche(&mut self) {
        self.ki_klauseln_saeen(); // new careers: once, before the first window week
        let woche = (crate::date::seit_start(self.abs()) / 7).to_string();
        let mut n = 0;
        for p in 0..self.world.players.len() {
            if n >= f("ki.je_woche") as usize { break; }
            let (a, value, ovr, team, id) = { let pl = &self.world.players[p]; (pl.profil.klauseln.ausstieg, pl.value, pl.ovr, pl.team, pl.id) };
            if a <= 0.0 || team < 0 || team == self.own as i32 || a > value * f("ausstieg.zieh_bis") as f64 { continue; }
            if crate::mensch::zufall(&[crate::id("ausstieg_ki"), &id.to_string(), &woche]) >= f("ki.chance_woche") { continue; }
            let von = team as usize;
            // a clause cannot be refused, so the buyer does not pull it when the seller would be left without cover
            if self.world.players[p].leihe.is_some() || self.fester_wechsel(p).is_some() || self.ki_sperre(p, von) || self.abgabe_kader_verstoss(p, von).is_some() { continue; }
            let lv = self.world.clubs[von].level;
            let Some(k) = (0..self.world.clubs.len()).filter(|&k| k != self.own && k != von && self.world.erste_von(k).is_none() && self.world.clubs[k].level > lv && self.world.clubs[k].balance >= a && (self.world.clubs[k].level - ovr).abs() <= 6.0 && self.world.clubs[k].squad.len() < 32 && self.zugang_verstoss(p, k, a, false).is_none())
                .max_by(|x, y| self.world.clubs[*x].level.partial_cmp(&self.world.clubs[*y].level).unwrap()) else { continue };
            if self.fenster_voll(p, k, false).is_some() { continue; }
            self.weiterverkauf_abrechnen(p, von, a);
            self.world.clubs[von].squad.retain(|&x| x != p);
            self.world.clubs[von].balance += a;
            self.world.clubs[k].squad.push(p);
            self.world.clubs[k].balance -= a;
            let season = self.world.season;
            let lk = self.world.lohnniveau(k);
            let abs = self.abs();
            let pl = &mut self.world.players[p];
            pl.team = k as i32;
            pl.joined = abs;
            pl.listed = false;
            pl.contract_end = season + crate::world::contract_years(pl.age) - 1;
            pl.wage = crate::world::fair_wage(pl, lk);
            pl.profil.klauseln.ausstieg = 0.0;
            let (nm, kn, vn) = (pl.name.clone(), self.world.clubs[k].name.clone(), self.world.clubs[von].name.clone());
            if ovr >= 78.0 { self.news(&crate::tf!("ui.klausel.ki_titel", nm, kn), &crate::tf!("ui.klausel.ki_text", kn, money(a), nm, vn)); }
            n += 1;
        }
    }
    /// A sale between other clubs or ours: the club with a sell-on share gets its part (for us booked with a message).
    pub fn weiterverkauf_abrechnen(&mut self, p: usize, verkaeufer: usize, fee: f64) {
        let Some((club, pct)) = self.world.players[p].profil.klauseln.weiterverkauf else { return };
        self.world.players[p].profil.klauseln.weiterverkauf = None;
        if club == verkaeufer { return; }
        let anteil = round_money(fee * pct as f64 / 100.0);
        self.world.clubs[verkaeufer].balance -= anteil;
        if club == self.own {
            self.book(crate::inhalt::t("ui.klausel.buchung_weiterverkauf"), anteil);
            let (n, vk) = (self.world.players[p].name.clone(), self.world.clubs[verkaeufer].name.clone());
            self.msg(3, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.klausel.weiterverkauf_titel", n), &crate::tf!("ui.klausel.weiterverkauf_text", vk, n, money(fee), pct, money(anteil)), Action::None);
        } else { self.world.clubs[club].balance += anteil; }
    }
    /// Draw the buy-back option: the player comes back for the agreed fee (Err with the reason when it can't be done).
    pub fn rueckkauf_ziehen(&mut self, p: usize) -> Result<String, String> {
        let Some((club, fee, bis)) = self.world.players[p].profil.klauseln.rueckkauf else { return Err(crate::inhalt::t("ui.klausel.keine_option").into()) };
        if club != self.own || self.world.season > bis { return Err(crate::inhalt::t("ui.klausel.keine_option").into()); }
        if self.world.players[p].team < 0 || self.world.players[p].team == self.own as i32 { return Err(crate::inhalt::t("ui.klausel.keine_option").into()); }
        if let Some(g) = self.kauf_grund(None, fee, 0.0, 0.0) { return Err(g); }
        let von = self.world.players[p].team as usize;
        self.world.clubs[von].squad.retain(|&x| x != p);
        self.world.clubs[von].balance += fee;
        self.world.clubs[self.own].squad.push(p);
        self.book(crate::inhalt::t("ui.klausel.buchung_rueckkauf"), -fee);
        self.transfer_budget -= fee;
        let lv = self.world.lohnniveau(self.own);
        let season = self.world.season;
        let pl = &mut self.world.players[p];
        pl.team = self.own as i32;
        pl.contract_end = season + 2;
        pl.wage = crate::world::fair_wage(pl, lv);
        pl.profil.klauseln = Klauseln::default();
        let n = self.world.players[p].name.clone();
        Ok(crate::tf!("ui.klausel.rueckkauf_ok", n, money(fee)))
    }
    /// The clauses of a contract as lines for the contract sheet and the profile (empty when there are none).
    pub fn klausel_zeilen(&self, p: usize) -> Vec<(String, String)> {
        let k = &self.world.players[p].profil.klauseln;
        let mut z = vec![];
        let t = crate::inhalt::t;
        if k.ausstieg > 0.0 { z.push((t("ui.klausel.ausstieg").to_string(), money(k.ausstieg))); }
        if k.praemie_tor > 0.0 { z.push((t("ui.klausel.tor").to_string(), crate::tf!("ui.klausel.je_tor", money(k.praemie_tor)))); }
        if k.praemie_titel > 0.0 { z.push((t("ui.klausel.titelpraemie").to_string(), crate::tf!("ui.klausel.je_titel", money(k.praemie_titel)))); }
        if k.praemie_einsatz > 0.0 { z.push((t("ui.klausel.einsatz").to_string(), crate::tf!("ui.klausel.je_spiel", money(k.praemie_einsatz)))); }
        if k.praemie_meilenstein > 0.0 { z.push((t("ui.klausel.meilenstein").to_string(), crate::tf!("ui.klausel.je_meilenstein", money(k.praemie_meilenstein), marken_text()))); }
        if k.praemie_klassenerhalt > 0.0 { z.push((t("ui.klausel.klassenerhalt").to_string(), money(k.praemie_klassenerhalt))); }
        if k.steigerung > 0.0 { z.push((t("ui.klausel.steigerung").to_string(), crate::tf!("ui.klausel.je_saison", format!("{:.0}", k.steigerung * 100.0)))); }
        if let Some((c, pct)) = k.weiterverkauf { z.push((t("ui.klausel.weiterverkauf").to_string(), crate::tf!("ui.klausel.fuer", format!("{pct}"), self.world.clubs[c].short.clone()))); }
        if let Some((c, fee, bis)) = k.rueckkauf { z.push((t("ui.klausel.rueckkauf").to_string(), crate::tf!("ui.klausel.rueckkauf_wert", money(fee), self.world.clubs[c].short.clone(), crate::date::season_label(bis)))); }
        z
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career {
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.name.contains("Sunderland")).unwrap_or(0); // roh
        Career::new(w, own, "Test") // roh
    }
    /// Title bonuses: every title once and in its own season; a save from before still pays last season's league title.
    #[test]
    fn titelpraemie_einmal_und_puenktlich() {
        let mut c = karriere();
        for p in c.squad() { c.world.players[p].profil.klauseln = Default::default(); }
        let p = c.squad()[3];
        c.world.players[p].profil.klauseln.praemie_titel = 100_000.0;
        c.world.players[p].contract_end = 9;
        let (own, l) = (c.own, c.league());
        let liga = c.world.leagues[l].name.clone();
        let titel = |season: u32, comp: &str| crate::cups::Title { season, comp: comp.into(), club: own };
        let zahlt = |c: &mut Career| { let k = c.club().balance; c.klauseln_saison(); ((k - c.club().balance) / 100_000.0).round() as i32 };
        // last season: the league title is still owed, the cup was paid; this season a cup and the league, not booked yet
        c.world.season = 1;
        c.world.titles = vec![titel(0, &liga), titel(0, "Pokal"), titel(1, "Pokal")]; // roh
        c.world.leagues[l].meister = Some(own);
        assert_eq!(c.eigene_saisontitel(), ["Pokal".to_string(), liga.clone()], "Coaching Points come for the league title too"); // roh
        assert_eq!(zahlt(&mut c), 3);
        c.world.season_honours();
        assert_eq!(c.eigene_saisontitel().len(), 2, "in the honours: not twice");
        // a year later without a title: nothing is paid again
        c.world.season = 2;
        c.world.leagues[l].meister = None;
        assert_eq!(zahlt(&mut c), 0);
    }
    #[test]
    fn klauseln_wert_wirkung() {
        let mut c = karriere();
        let p = c.squad()[3];
        let wage = 1_000_000.0;
        let ohne = c.klausel_wert_spieler(p, &Wahl::default(), wage, 3);
        let mit = c.klausel_wert_spieler(p, &Wahl { ausstieg: 1, tor: 2, einsatz: 2, steigerung: 1, ..Default::default() }, wage, 3);
        assert!(mit > ohne + 50_000.0, "clauses are worth something to him: {ohne} → {mit}");
        let hoch = c.klausel_wert_spieler(p, &Wahl { ausstieg: 3, ..Default::default() }, wage, 3);
        let niedrig = c.klausel_wert_spieler(p, &Wahl { ausstieg: 1, ..Default::default() }, wage, 3);
        assert!(niedrig > hoch, "a clause nobody pays is worth less");
        assert!(c.klausel_kosten_kaeufer(p, &Wahl { weiterverkauf: 2, rueckkauf: 1, ..Default::default() }, 1e6) > 0.0);
        // bonuses are paid after a match, the raise comes with the season
        c.world.players[p].profil.klauseln = Klauseln { praemie_einsatz: 10_000.0, praemie_tor: 50_000.0, steigerung: 0.1, ..Default::default() };
        let res = crate::world::MatchResult { h: c.own, a: c.own, minutes: vec![(p, 90)], events: vec![crate::world::MatchEvent { min: 10, side: 0, kind: 0, pid: p, pid2: None }], ..Default::default() };
        let k0 = c.club().balance;
        c.praemien_nach_spiel(&res, false);
        assert!((k0 - c.club().balance - 60_000.0).abs() < 1.0, "one match and one goal");
        let w0 = c.world.players[p].wage;
        c.world.players[p].contract_end = c.world.season + 2;
        c.klauseln_saison();
        assert!(c.world.players[p].wage > w0 * 1.09);
        // title bonus at the season's change, release clauses of the AI's players
        c.world.players[p].profil.klauseln.praemie_titel = 100_000.0;
        c.world.titles.push(crate::cups::Title { season: c.world.season, comp: "x".into(), club: c.own });
        let k2 = c.club().balance;
        c.klauseln_saison();
        assert!(k2 - c.club().balance >= 100_000.0 - 1.0, "title bonus paid");
        c.klauseln_gesaet = false;
        c.ki_klauseln_saeen();
        let mit = c.world.players.iter().filter(|x| x.team >= 0 && x.team != c.own as i32 && x.profil.klauseln.ausstieg > 0.0).count();
        let alle = c.world.players.iter().filter(|x| x.team >= 0 && x.team != c.own as i32 && x.youth == 0).count();
        assert!(mit as f32 > alle as f32 * 0.12 && (mit as f32) < alle as f32 * 0.28, "{mit} of {alle} with a clause");
        // a sell-on share comes back to us when the buyer sells on
        let fremd = (0..c.world.clubs.len()).find(|&k| k != c.own && c.world.erste_von(k).is_none()).unwrap();
        c.world.players[p].profil.klauseln.weiterverkauf = Some((c.own, 20));
        let k1 = c.club().balance;
        c.weiterverkauf_abrechnen(p, fremd, 10_000_000.0);
        assert!((c.club().balance - k1 - 2_000_000.0).abs() < 1.0);
        assert!(c.world.players[p].profil.klauseln.weiterverkauf.is_none(), "paid once");
        // milestones (10/15/20 matches) after the match that reaches them, staying up at the season's end (Fabian 29.11.)
        assert!(c.klausel_wert_spieler(p, &Wahl { meilenstein: 2, klassenerhalt: 2, ..Default::default() }, wage, 3) > ohne + 40_000.0);
        c.world.players[p].profil.klauseln = Klauseln { praemie_meilenstein: 30_000.0, praemie_klassenerhalt: 70_000.0, ..Default::default() };
        c.world.players[p].contract_end = c.world.season + 2;
        let res = crate::world::MatchResult { h: c.own, a: c.own, minutes: vec![(p, 90)], ..Default::default() };
        for (apps, soll) in [(9u16, 0.0), (10, 30_000.0), (11, 0.0), (15, 30_000.0)] {
            c.world.players[p].apps = apps;
            let k = c.club().balance;
            c.praemien_nach_spiel(&res, false);
            assert!((k - c.club().balance - soll).abs() < 1.0, "{apps} matches");
        }
        let l = c.league();
        let drin = c.world.table(l).iter().position(|r| r.club == c.own).map_or(false, |i| i + 1 + c.world.ab_von(l) <= c.world.leagues[l].teams.len());
        let k = c.club().balance;
        c.klauseln_saison();
        assert!((k - c.club().balance - if drin { 70_000.0 } else { 0.0 }).abs() < 1.0);
    }

    /// One own match as `apply_own_match` books it: the figures, the season's matches (a friendly leaves them), the bonuses.
    /// Returns what was paid.
    fn spiel(c: &mut Career, minuten: Vec<(usize, u8)>, freundschaft: bool) -> f64 {
        let res = crate::world::MatchResult { h: c.own, a: 1, minutes: minuten, ..Default::default() };
        if !freundschaft { for &(p, _) in &res.minutes { c.world.players[p].apps += 1; } }
        c.statistik_buchen(&res, if freundschaft { "Test" } else { "Liga" }, false, freundschaft); // roh
        let k = c.club().balance;
        c.praemien_nach_spiel(&res, freundschaft);
        k - c.club().balance
    }
    fn mit_praemie(c: &mut Career, p: usize) { c.world.players[p].profil.klauseln = Klauseln { praemie_meilenstein: 30_000.0, ..Default::default() }; }
    /// A newcomer with matches at his old club: only his matches for us reach the marks, each mark pays once.
    #[test]
    fn meilensteinpraemie_nur_spiele_bei_uns() {
        let mut c = karriere();
        c.world.wechsel_pruefen();
        let (own, alt) = (c.own, if c.own == 0 { 1 } else { 0 });
        let p = c.world.clubs[alt].squad[0];
        c.world.clubs[alt].squad.retain(|&x| x != p);
        c.world.clubs[own].squad.push(p);
        (c.world.players[p].team, c.world.players[p].apps) = (own as i32, 6);
        mit_praemie(&mut c, p);
        c.world.wechsel_pruefen();
        let bezahlt: Vec<usize> = (1..=21).filter(|_| spiel(&mut c, vec![(p, 20)], false) > 0.0).collect();
        assert_eq!(bezahlt, [10, 15, 20]);
    }
    /// A friendly on a mark and a match on the bench pay nothing.
    #[test]
    fn meilensteinpraemie_ohne_testspiel_und_bank() {
        let mut c = karriere();
        c.world.wechsel_pruefen();
        let (p, q) = (c.squad()[3], c.squad()[4]);
        mit_praemie(&mut c, p);
        for _ in 0..9 { assert_eq!(spiel(&mut c, vec![(p, 90)], false), 0.0); }
        assert_eq!(spiel(&mut c, vec![(p, 90)], true), 0.0, "a friendly is no tenth match");
        assert_eq!(spiel(&mut c, vec![(q, 90)], false), 0.0, "on the bench");
        assert_eq!(spiel(&mut c, vec![(p, 90)], false), 30_000.0);
        assert_eq!(spiel(&mut c, vec![(p, 90)], true), 0.0, "a friendly after the mark");
        assert_eq!(spiel(&mut c, vec![(q, 90)], false), 0.0);
        assert!(c.klausel_zeilen(p)[0].1.contains("10/15/20"), "{:?}", c.klausel_zeilen(p));
        // the next season starts again
        c.world.season += 1;
        c.statistik_saisonende();
        c.world.players[p].apps = 0;
        assert_eq!((1..=10).map(|_| spiel(&mut c, vec![(p, 90)], false)).sum::<f64>(), 30_000.0);
    }
    /// A save from before the paid marks were kept: what the old count paid does not come again.
    #[test]
    fn meilensteinpraemie_alter_stand() {
        let mut c = karriere();
        c.world.wechsel_pruefen();
        let p = c.squad()[3];
        c.world.team_stand[p] = 1;
        c.world.wechsel_pruefen(); // came to us this season
        mit_praemie(&mut c, p);
        for _ in 0..6 { spiel(&mut c, vec![(p, 90)], false); }
        c.world.players[p].apps = 11; // five elsewhere: the old count paid mark 10 in his fifth match for us
        c.world.players[p].profil.klauseln.meilensteine_bezahlt = None;
        let mut v = serde_json::to_value(&c).unwrap();
        v["world"]["players"][p]["profil"]["klauseln"].as_object_mut().unwrap().remove("meilensteine_bezahlt");
        let mut c: Career = serde_json::from_value(v).unwrap();
        c.meilensteinpraemien_nachtragen();
        assert_eq!(c.world.players[p].profil.klauseln.meilensteine_bezahlt, Some((c.world.season, vec![10])));
        let bezahlt: Vec<usize> = (7..=21).filter(|_| spiel(&mut c, vec![(p, 90)], false) > 0.0).collect();
        assert_eq!(bezahlt, [15, 20]);
    }
    /// The add-on on a player we bought: his competitive matches for us since the move, paid once at the mark.
    #[test]
    fn transferbonus_kauf_nur_pflichtspiele() {
        let mut c = karriere();
        let (p, q) = (c.squad()[3], c.squad()[4]);
        c.world.players[p].apps = 30; // his matches before the move
        c.zahlweise_buchen(9_000_000.0, Wahl { bonus: 1, ..Default::default() }, false, p, 1);
        c.boni[0].noetig = 3;
        assert_eq!(spiel(&mut c, vec![(p, 90)], false), 0.0);
        assert_eq!(spiel(&mut c, vec![(p, 90)], false), 0.0);
        assert_eq!(spiel(&mut c, vec![(p, 90)], true), 0.0, "a friendly is no third match");
        assert_eq!(spiel(&mut c, vec![(q, 90)], false), 0.0, "on the bench");
        assert_eq!(spiel(&mut c, vec![(p, 1)], false), 900_000.0, "coming on counts");
        assert_eq!((0..5).map(|_| spiel(&mut c, vec![(p, 90)], false)).sum::<f64>(), 0.0, "paid once");
    }
    /// A match of today for the clubs' match pages, as `World::apply_stats` keeps it.
    fn bericht(c: &mut Career, h: usize, a: usize, spieler: &[usize]) {
        let (season, day) = (c.world.season, c.world.day);
        c.world.berichte.push(crate::world::Spielbericht { season, day, h, a, noten: spieler.iter().map(|&p| (p, 6.5)).collect(), ..Default::default() });
    }
    /// The add-on on a player we sold: the buyer's competitive matches he played since the move, paid to us once.
    #[test]
    fn transferbonus_verkauf_nur_pflichtspiele_des_kaeufers() {
        let mut c = karriere();
        c.world.wechsel_pruefen();
        let (p, k) = (c.squad()[3], (0..c.world.clubs.len()).find(|&k| k != c.own && c.world.erste_von(k).is_none()).unwrap());
        let x = (0..c.world.clubs.len()).rfind(|&x| x != c.own && x != k).unwrap();
        c.world.players[p].apps = 30; // his matches for us
        c.zahlweise_buchen(9_000_000.0, Wahl { bonus: 1, ..Default::default() }, true, p, k);
        c.boni[0].noetig = 3;
        c.sell(p, k, 9_000_000.0);
        let stand = |c: &Career| c.boni.first().map(|b| b.gespielt);
        let tag = |c: &mut Career| { assert!(c.today_match().is_none()); c.end_day().unwrap() };
        bericht(&mut c, k, x, &[p]); tag(&mut c);
        assert_eq!(stand(&c), Some(1));
        bericht(&mut c, x, k, &[]); tag(&mut c);
        assert_eq!(stand(&c), Some(1), "on the bench");
        let mut test = c.world.cups[0].clone();
        test.kind = 6;
        test.fx = vec![crate::cups::CupFx { f: crate::world::Fixture { day: c.world.day, h: k, a: x, hg: 1, ag: 0, zeit: 0 }, stage: 0, leg: 0, neutral: false, pens: None, et: false, remis: 0 }];
        c.world.cups.push(test);
        bericht(&mut c, k, x, &[p]); tag(&mut c);
        assert_eq!(stand(&c), Some(1), "a friendly");
        c.world.players[p].team = x as i32; // on loan elsewhere
        bericht(&mut c, x, k, &[p]); tag(&mut c);
        c.world.players[p].team = k as i32;
        assert_eq!(stand(&c), Some(1), "not for the buyer");
        // against us he plays for the buyer too; the season's end adds nothing
        spiel(&mut c, vec![(p, 90)], true);
        spiel(&mut c, vec![(p, 90)], false);
        assert_eq!(stand(&c), Some(2));
        c.klauseln_saison();
        assert_eq!(stand(&c), Some(2));
        let kasse = |c: &Career| c.book.iter().find(|b| b.0 == crate::inhalt::t("ui.game.abloesen_verkauf")).map_or(0.0, |b| b.1);
        let vorher = kasse(&c);
        bericht(&mut c, k, x, &[p]); tag(&mut c);
        assert_eq!((stand(&c), kasse(&c) - vorher), (None, 900_000.0), "paid at the third match");
        bericht(&mut c, k, x, &[p]); tag(&mut c);
        assert_eq!(kasse(&c) - vorher, 900_000.0, "paid once");
    }
    /// A save from before the daily count: this season's matches for the buyer so far count once, nothing is paid on loading.
    #[test]
    fn transferbonus_alter_stand() {
        let mut c = karriere();
        c.world.wechsel_pruefen();
        let (p, k) = (c.squad()[3], (0..c.world.clubs.len()).find(|&k| k != c.own && c.world.erste_von(k).is_none()).unwrap());
        let x = (0..c.world.clubs.len()).rfind(|&x| x != c.own && x != k).unwrap();
        c.zahlweise_buchen(9_000_000.0, Wahl { bonus: 1, ..Default::default() }, true, p, k);
        bericht(&mut c, k, x, &[p]); // before the move
        c.world.day += 3;
        c.sell(p, k, 9_000_000.0);
        c.world.wechsel_pruefen();
        for _ in 0..4 { c.world.day += 1; bericht(&mut c, k, x, &[p]); }
        let mut v = serde_json::to_value(&c).unwrap();
        v["boni"][0].as_object_mut().unwrap().remove("taeglich");
        let mut c: Career = serde_json::from_value(v).unwrap();
        let kasse = c.club().balance;
        for _ in 0..2 { c.boni_nachtragen(); }
        assert_eq!((c.boni[0].gespielt, c.boni[0].taeglich, c.club().balance), (4, true, kasse));
    }
}

impl Career {
    /// Split an agreed fee by instalments and an add-on (Fabian 24.11.): returns what is paid today; the later
    /// instalments go to `raten` (due at the next season starts), the add-on to `boni`. `an_uns`: we sell.
    pub fn zahlweise_buchen(&mut self, fee: f64, w: Wahl, an_uns: bool, p: usize, anderer: usize) -> f64 {
        let teile = w.raten as u32 + 1;
        let rate = crate::world::round_money(fee / teile as f64);
        let name = self.world.players[p].name.clone();
        for k in 1..teile {
            let faellig = crate::game::abs_day(self.world.season + k, 0);
            self.raten.push(Rate { faellig, betrag: if an_uns { rate } else { -rate }, spieler: name.clone(), verein: anderer });
        }
        let b = crate::regeln::wert("klauseln", "bonus.stufen").as_array().and_then(|v| v.get(w.bonus as usize)).and_then(|x| x.as_f64()).unwrap_or(0.0);
        if b > 0.0 {
            let (kaeufer, verkaeufer) = if an_uns { (anderer, self.own) } else { (self.own, anderer) };
            self.boni.push(Bonus { pid: p, kaeufer, verkaeufer, betrag: crate::world::round_money(fee * b), noetig: f("bonus.einsaetze") as u16, gespielt: 0, taeglich: true });
        }
        sofort(fee, &w)
    }
    /// Daily: instalments that fall due are booked, each with a line in the inbox.
    pub fn raten_tag(&mut self) {
        let abs = self.abs();
        let faellig: Vec<Rate> = self.raten.iter().filter(|r| r.faellig <= abs).cloned().collect();
        self.raten.retain(|r| r.faellig > abs);
        for r in faellig {
            let titel = if r.betrag >= 0.0 { crate::inhalt::t("ui.game.abloesen_verkauf") } else { crate::inhalt::t("ui.game.abloesen_kauf") };
            self.book(titel, r.betrag);
            // like the first instalment: paid from the budget, half of a sale goes there
            self.transfer_budget += if r.betrag < 0.0 { r.betrag } else { r.betrag * 0.5 };
            if r.verein < self.world.clubs.len() { self.world.clubs[r.verein].balance -= r.betrag; }
            let vn = self.world.clubs.get(r.verein).map(|c| c.name.clone()).unwrap_or_default();
            self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.rate.titel", r.spieler.clone()), &crate::tf!(if r.betrag >= 0.0 { "ui.rate.ein" } else { "ui.rate.aus" }, money(r.betrag.abs()), r.spieler.clone(), vn), crate::game::Action::None);
            self.msg_sammeln("rate", None, &r.spieler);
        }
    }
    /// The competitive matches between other clubs from day `ab` on that the player played for `club`: the match pages'
    /// reports, which also know the line-ups of leagues without player figures.
    fn einsaetze_fuer(&self, p: usize, club: usize, ab: u32) -> u16 {
        self.world.berichte.iter().filter(|b| crate::game::abs_day(b.season, b.day) >= ab && (b.h == club || b.a == club) && b.h != self.own && b.a != self.own
            && b.noten.iter().any(|x| x.0 == p) && !self.world.ist_testspiel(b)).count() as u16
    }
    /// Daily after the matches: add-ons on players we sold count today's matches of the buyer (those against us: `praemien_nach_spiel`).
    pub fn boni_tag(&mut self) {
        let heute = self.abs();
        let gespielt: Vec<usize> = self.boni.iter().filter(|b| b.verkaeufer == self.own && self.einsaetze_fuer(b.pid, b.kaeufer, heute) > 0).map(|b| b.pid).collect();
        self.boni_nach_spiel(&gespielt);
    }
    /// Saves from before 23.12. counted sold players only at the season's end: this season's matches for the buyer so far.
    /// shortcut: without those against us, at most a few matches late, only in the season of the update.
    pub fn boni_nachtragen(&mut self) {
        for k in 0..self.boni.len() {
            let b = self.boni[k].clone();
            if b.taeglich { continue; }
            let kam = self.world.wechsel.iter().rev().find(|w| w.p == b.pid && w.nach == b.kaeufer as i32).map_or(0, |w| w.abs);
            let dazu = if b.verkaeufer == self.own { self.einsaetze_fuer(b.pid, b.kaeufer, kam.max(crate::game::abs_day(self.world.season, 0))) } else { 0 };
            (self.boni[k].gespielt, self.boni[k].taeglich) = (b.gespielt.saturating_add(dazu), true);
        }
    }
    /// After a competitive match: add-ons count the matches of players with one who play for the buyer; once reached, the
    /// add-on is paid (to or by us). Deals of a club the coach has left are not ours.
    pub fn boni_nach_spiel(&mut self, gespielt: &[usize]) {
        let mut fertig = vec![];
        for (k, b) in self.boni.iter_mut().enumerate() {
            if !gespielt.contains(&b.pid) || self.world.players[b.pid].team != b.kaeufer as i32 || (b.kaeufer != self.own && b.verkaeufer != self.own) { continue; }
            b.gespielt += 1;
            if b.gespielt >= b.noetig { fertig.push(k); }
        }
        for k in fertig.into_iter().rev() {
            let b = self.boni.remove(k);
            let an_uns = b.verkaeufer == self.own;
            self.book(crate::inhalt::t(if an_uns { "ui.game.abloesen_verkauf" } else { "ui.game.abloesen_kauf" }), if an_uns { b.betrag } else { -b.betrag });
            let name = self.world.players[b.pid].name.clone();
            self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.bonus.titel", name.clone()), &crate::tf!(if an_uns { "ui.bonus.ein" } else { "ui.bonus.aus" }, name, b.noetig, money(b.betrag)), crate::game::Action::None);
            self.msg_sammeln("bonus", Some(b.pid), &name);
        }
    }
}

#[cfg(test)]
mod zahlweise_tests {
    use crate::game::*;
    /// Fabian 24.11.: a fee in instalments is paid in parts at the season starts, an add-on after the agreed matches,
    /// and the seller values instalments less and an add-on at its chance.
    #[test]
    fn raten_und_bonus() {
        let w = crate::world::testwelt(6);
        let mut c = Career::new(w, 1, "Test");
        let p = c.squad()[2];
        let mut wahl = crate::klauseln::Wahl::default();
        assert_eq!(crate::klauseln::zahlweise_anteil(&wahl), 0.0);
        wahl.raten = 2;
        assert!(crate::klauseln::zahlweise_anteil(&wahl) < 0.0, "instalments are worth less to the seller");
        wahl.bonus = 2;
        let jetzt = c.zahlweise_buchen(9_000_000.0, wahl, false, p, 3);
        assert!((jetzt - 3_000_000.0).abs() < 1.0, "{jetzt}");
        assert_eq!(c.raten.len(), 2);
        assert_eq!(c.boni.len(), 1);
        // the next season start: one instalment goes out
        let kasse = c.world.clubs[c.own].balance;
        c.world.season += 1; c.world.day = 0;
        c.raten_tag();
        assert_eq!(c.raten.len(), 1);
        assert!(c.world.clubs[c.own].balance < kasse);
        // the add-on after its matches
        let noetig = c.boni[0].noetig;
        for _ in 0..noetig { c.boni_nach_spiel(&[p]); }
        assert!(c.boni.is_empty());
    }
}
