//! Paket 3f: transfers with drama, loans and purchase options (Mechanik-Übergabe §9; core/transfers/werte.py,
//! verhandlung.py, drama.py). The market value stays the world's (sim/transfers.py, calibrated); asking price,
//! sale readiness, offers for own players, drama, medical, aftermath, strike and loans follow the core.
use crate::game::*;
use crate::mensch::{cw, zufall, LOYAL};
use crate::world::*;
use serde::{Deserialize, Serialize};

/// drama.py KONF (Startwerte of the original).
pub const DRAMA_TAG: f32 = 0.035;
pub const DEADLINE_FAKTOR: f32 = 4.0;
pub const GATE: f32 = 0.09;
pub const GATE_DEADLINE: f32 = 3.0;
pub const HIJACK_TAGE: u32 = 4;
/// Days to answer a bid for our player, fewer at the end of the window (`frist`): for its text and its case (`einstufen`).
pub const ANGEBOT_TAGE: u32 = 7;
pub const MED_BEFUND: f32 = 0.07;
pub const MED_DURCHFALL: f32 = 0.28;
pub const MED_AUSFALL_JE_TAG: f32 = 0.012;
pub const MED_ALTER_AB: f32 = 31.0;
pub const MED_ALTER_JE_JAHR: f32 = 0.08;
pub const MED_DECKEL: f32 = 0.7;
pub const MED_NACHLASS_CHANCE: f32 = 0.62;
pub const STREIK_AB: f32 = 60.0;
/// Days until a protest can grow again.
pub const STREIK_PAUSE: u32 = 14;
/// Influence on the dressing room by role (drama.py EINFLUSS).
pub const EINFLUSS: [f32; 7] = [100.0, 85.0, 75.0, 45.0, 25.0, 10.0, 5.0];
/// Loans (§9): fee 15 % of the market value, the borrowing club pays 70 % of the wage.
pub const LEIH_GEBUEHR: f64 = 0.15;
pub const LEIH_ANTEIL: f32 = 0.7;
/// The last day of the season and of its loans and contracts, 30 June.
pub const SAISON_ENDE: u32 = crate::date::SEASON_DAYS - 1;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Leihe { pub von: usize, pub bis: u32, pub anteil: f32, pub option: f64, #[serde(default)] pub spielzeit: bool, #[serde(default)] pub grund: String, /// Strength when the loan began (monthly report). 
#[serde(default)] pub start: f32,
/// Loan request (Fabian 23.11.): the abs day it ends (0 = season end) and whether the buy at its end is an obligation.
#[serde(default)] pub bis_tag: u32, #[serde(default)] pub pflicht: bool,
/// Our loans out: the fee the borrower paid and the abs day it began (a recall pays back the unused part).
#[serde(default)] pub gebuehr: f64, #[serde(default)] pub beginn: u32 }
impl Leihe {
    /// The day he goes back to `von`: the end day, else the end of the season `bis` (shown as 30 June).
    pub fn rueckkehr(&self) -> String { if self.bis_tag > 0 { crate::date::short(self.bis_tag / crate::date::SEASON_DAYS, self.bis_tag % crate::date::SEASON_DAYS) } else { crate::date::short(self.bis, SAISON_ENDE) } }
}

/// Medical risk and verdict (drama.py medizin_risiko / medizin_urteil / medizin_abschlag).
pub fn medizin(ausfall_tage: u16, alter: u8, u: f32) -> (&'static str, f32, f32) {
    let p = (MED_BEFUND * (1.0 + ausfall_tage as f32 * MED_AUSFALL_JE_TAG) * (1.0 + (alter as f32 - MED_ALTER_AB).max(0.0) * MED_ALTER_JE_JAHR)).min(MED_DECKEL);
    let urteil = if u < p * MED_DURCHFALL { crate::id("durchgefallen") } else if u < p { crate::id("auffaellig") } else { crate::id("bestanden") };
    (urteil, p, (0.04 + 0.5 * p).min(0.2))
}

/// What the discount after the medical comes off: (the wage instead of the fee, before, after). The fee, or his wage when
/// there is none (free agents, pre-contracts, free loans); None when there is nothing to take it from.
pub fn medizin_nachlass(n: &Neg) -> Option<(bool, f64, f64)> {
    // the rounding must not eat it on a small amount
    let ab = |v: f64| { let x = v * (1.0 - n.abschlag); let r = round_money(x); (v, if r < v { r } else { x.round() }) };
    if n.gegentausch() { let mut m = n.clone(); m.fee_um(-n.abschlag); return Some((false, n.fee, m.fee)); }
    let lohn = n.fee <= 0.0;
    let (alt, neu) = ab(if lohn { n.wage } else { n.fee });
    (neu < alt).then_some((lohn, alt, neu))
}

impl Career {
    /// What the doctors point at, from what is known of him: hurt right now, hurt often, hurt before, or only wear.
    fn medizin_grund(&self, p: usize) -> String {
        let pl = &self.world.players[p];
        let v = &pl.profil.verletzungen;
        if pl.inj > 0 && !pl.inj_name.is_empty() { return crate::tf!("ui.med.grund.verletzt", pl.inj_name.clone()); }
        match v.last() {
            Some(_) if v.len() >= 3 => crate::tf!("ui.med.grund.oft", v.len()),
            Some(x) => crate::tf!("ui.med.grund.frueher", x.2.clone()),
            None => crate::inhalt::t("ui.med.grund.allgemein").into(),
        }
    }
    /// Role of a player in his club's squad by rating: 0 star/regular (best 11), 1 rotation (12–18), 2 reserve.
    pub(crate) fn kaderrolle(&self, p: usize) -> u8 {
        let pl = &self.world.players[p];
        if pl.team < 0 { return 3; }
        let rang = self.world.clubs[pl.team as usize].squad.iter().filter(|&&q| self.world.players[q].ovr > pl.ovr).count();
        if rang < 11 { 0 } else if rang < 18 { 1 } else { 2 }
    }
    /// An own player marked "not for sale" (mysteini 26.12.).
    pub fn ist_unverkaeuflich(&self, p: usize) -> bool { self.world.players[p].team == self.own as i32 && self.unverkaeuflich.contains(&self.world.players[p].id) }
    /// Whoever puts him on the transfer list or lets him go takes "not for sale" back with it.
    pub fn wieder_verkaeuflich(&mut self, p: usize) { let id = self.world.players[p].id; self.unverkaeuflich.retain(|&x| x != id); }
    /// A player who cannot be sold right now (Fabian 24.11.): on loan, or signed since the last transfer window opened;
    /// he can be sold again from the next window. The reason in words, for buttons, offers and the AI.
    pub fn verkauf_gesperrt(&self, p: usize) -> Option<String> {
        let pl = &self.world.players[p];
        if pl.team == self.own as i32 { if let Some(g) = self.szenario_sperre(false) { return Some(g); } }
        if let Some(g) = self.schon_vergeben(p) { return Some(g); }
        if self.ist_unverkaeuflich(p) { return Some(crate::tf!("ui.transfer.gesperrt.unverkaeuflich", pl.name.clone())); }
        let naechster = self.gesperrt_bis(p)?;
        if pl.leihe.is_some() { return Some(crate::tf!("ui.transfer.gesperrt.leihe", pl.name.clone())); }
        let (s, d) = (naechster / crate::date::SEASON_DAYS, naechster % crate::date::SEASON_DAYS);
        Some(crate::tf!("ui.transfer.gesperrt.neu", pl.name.clone(), crate::date::long(s, d)))
    }
    /// verkauf_gesperrt without the sentence (the AI market asks for thousands of players a day): the day the lock ends.
    pub fn gesperrt_bis(&self, p: usize) -> Option<u32> {
        let pl = &self.world.players[p];
        if pl.team < 0 { return None; }
        if pl.leihe.is_some() { return Some(0); }
        if let Some(w) = self.fester_wechsel(p) { return Some(w.ab); }
        if pl.joined == 0 { return None; }
        // the start of the window that opened last (today or before), and the next one
        let abs = self.abs();
        // long at the club: the latest window opened less than two seasons back
        if pl.joined + 2 * crate::date::SEASON_DAYS < abs { return None; }
        let starts: Vec<u32> = (self.world.season.saturating_sub(1)..=self.world.season + 1).flat_map(|s| crate::world::WINDOWS.iter().map(move |w| abs_day(s, w.0))).collect();
        let letzter = starts.iter().copied().filter(|&x| x <= abs).max().unwrap_or(0);
        if pl.joined < letzter { return None; }
        let naechster = starts.iter().copied().filter(|&x| x > abs).min().unwrap_or(abs);
        Some(naechster)
    }
    /// Readiness of the club to sell (own decision from §9: listed 0.9, wish to leave 0.8, by squad role 0.3/0.5/0.7;
    /// one of its three best with more than two years left is not for sale).
    /// Why a club will not sell at any price, if so (Fabian 29.11.: only a few real exceptions): a squad that would break,
    /// the club's idol (its best player, very loyal, long contract), a top club's young regular without a release clause.
    pub fn unverkaeuflich_grund(&self, p: usize) -> Option<&'static str> {
        let pl = &self.world.players[p];
        if pl.team < 0 || pl.team == self.own as i32 { return None; }
        let c = pl.team as usize;
        if let Some(g) = self.abgabe_hart(p, c) { return Some(g); }
        if pl.listed || pl.ps.wunsch { return None; }
        let rang = self.world.clubs[c].squad.iter().filter(|&&q| self.world.players[q].ovr > pl.ovr).count();
        if rang == 0 && crate::mensch::cw(pl, crate::mensch::LOYAL) >= crate::regeln::f("transfers", "unverkaeuflich.idol_treue_ab") && pl.contract_end >= self.world.season + 2 { return Some("idol"); } // roh
        let gross = crate::regeln::f("medien", "relevanz.grosser_verein_ab");
        if self.world.clubs[c].level >= gross && pl.age <= crate::regeln::f("transfers", "topklub.jung_bis") as u8 && self.kaderrolle(p) == 0 && pl.profil.klauseln.ausstieg <= 0.0 { return Some("jung_top"); } // roh
        None
    }
    pub fn verkaufsbereitschaft(&self, p: usize) -> f32 {
        let pl = &self.world.players[p];
        if pl.team < 0 { return 1.0; }
        if self.unverkaeuflich_grund(p).is_some() { return 0.05; }
        if pl.listed { return 0.9; }
        if pl.ps.wunsch { return 0.8; }
        // the softer limits make him expensive, not unsellable: a thin squad or position needs a replacement first, and a
        // top-three player under a long contract is a key man (both: readiness 0.15, the asking price goes up)
        if self.abgabe_kader_verstoss(p, pl.team as usize).is_some() { return 0.15; }
        let rang = self.world.clubs[pl.team as usize].squad.iter().filter(|&&q| self.world.players[q].ovr > pl.ovr).count();
        if rang < 3 && pl.contract_end >= self.world.season + 2 { return 0.15; }
        [0.3, 0.5, 0.7, 1.0][self.kaderrolle(p) as usize]
    }
    /// Asking fee (werte.py:75): market value × role (Stamm 1.25, Rotation 1.05, Reserve 0.85), × 0.7 at ≤ 6 months left.
    pub fn abloese_forderung(&self, p: usize) -> f64 {
        let pl = &self.world.players[p];
        if pl.team < 0 { return 0.0; }
        let rest = self.monate_rest(p);
        pl.value * [1.25, 1.05, 0.85, 0.0][self.kaderrolle(p) as usize] * if rest <= 6.0 { 0.7 } else { 1.0 }
    }
    /// The club's price target (verhandlung.py:108): demand · (1 + (0.5 − readiness)·0.3), × 1.06 when upset with us,
    /// × 1.1 for a regular of a thin squad.
    pub fn ask_price(&self, p: usize) -> f64 {
        let pl = &self.world.players[p];
        if pl.team < 0 || pl.team == self.own as i32 { return 0.0; }
        let c = pl.team as usize;
        let mut v = self.abloese_forderung(p) * (1.0 + (0.5 - self.verkaufsbereitschaft(p)) as f64 * 0.3) * self.wg_preisfaktor(p) * self.verhandlungsfaktor(c, self.own);
        if self.mensch.vereine.iter().any(|x| x.0 == c && x.1 < 0.0) { v *= 1.06; }
        if self.world.clubs[c].squad.len() <= 20 && self.kaderrolle(p) == 0 { v *= 1.1; }
        // a key man or the last cover: not a no, but a price well above his value (Fabian 29.11.)
        if self.verkaufsbereitschaft(p) < 0.25 { v *= crate::regeln::f("transfers", "unverkaeuflich.schluessel_aufschlag") as f64; }
        round_money(v.max(50000.0))
    }

    // ------------------------------------------------------------ offers for own players (§9 Verkauf)
    /// Weekly in an open window, more rarely outside it (ausserhalb.rs): at most 2 offers, only from rating 55, 85–125 % of the market value (+10 % with a wish to leave), 7 days to answer.
    pub fn angebote_woche(&mut self) {
        if self.in_window().is_some() { self.ausstieg_woche(); self.ki_ausstieg_woche(); }
        let (abs, faktor, zeile) = (self.abs(), self.angebot_faktor(), self.vollzug_zeile());
        let woche = (crate::date::seit_start(abs) / 7).to_string();
        for p in self.squad() { if self.world.players[p].listed && !self.vorgemerkt(p) && self.verkauf_gesperrt(p).is_some() { self.world.players[p].listed = false; } }
        let mut n = 0;
        for p in self.squad() {
            if n >= 2 { break; }
            let pl = &self.world.players[p];
            if pl.ovr < 55.0 || pl.youth > 0 || self.verkauf_gesperrt(p).is_some() || self.vertrag_kurz(p) { continue; }
            let chance = if pl.listed { 0.5 } else if pl.ps.wunsch { 0.4 } else if pl.ovr >= self.club().level { 0.08 } else { 0.03 };
            let id = pl.id.to_string();
            if zufall(&["2026", crate::id("angebot"), &id, &woche]) >= chance * faktor { continue; }
            let (ovr, value, wunsch) = (pl.ovr, pl.value, pl.ps.wunsch);
            let cands: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.erste_von(c).is_none() && (self.world.clubs[c].level - ovr).abs() <= 4.0 && self.world.clubs[c].balance > value && self.kein_platz(c, p).is_none() && !self.rivale_tabu(p, self.own, c)).collect();
            if cands.is_empty() { continue; }
            let c = cands[(zufall(&["2026", "angebot_verein", &id, &woche]) * cands.len() as f32) as usize % cands.len()];
            let f = 0.85 + 0.4 * zufall(&["2026", "angebot_hoehe", &id, &woche]) as f64 + if wunsch { 0.1 } else { 0.0 };
            let fee = round_money(value * f * self.verhandlungsfaktor(self.own, c));
            // on the list with a minimum price: lower offers are turned down without asking
            if self.world.players[p].listed && self.world.players[p].profil.mindestpreis > fee { continue; }
            let (nm, cn) = (self.world.players[p].name.clone(), self.world.clubs[c].name.clone());
            let ampel = if fee >= value * 1.1 { crate::inhalt::t("ui.transfer.der_preis_ist_gut") } else if fee >= value * 0.95 { crate::inhalt::t("ui.transfer.der_preis_ist_fair") } else { crate::inhalt::t("ui.transfer.das_ist_unter_wert") };
            let wort = if wunsch { crate::inhalt::t("ui.transfer.er_selbst_will_wechseln") } else { "" };
            let body = format!("{}\n\n{}", crate::tf!("ui.transfer.bietet_fuer_sein_marktwert_liegt", cn, money(fee), nm, money(value), ampel, wort, self.frist_text(ANGEBOT_TAGE)), self.haltung_text(p, c)) + &zeile;
            self.msg(2, &cn, &crate::tf!("fenster.angebot.titel", nm), &body, Action::TransferOffer { pid: p, club: c, fee });
            self.angebot_reaktion(p, c);
            self.world.players[p].ps.angebote.push(abs);
            // medien.toml [fremd]: from 2 Mio. the papers pick it up as a rumour
            // the papers only pick it up when it is a story: a key player, a big club or big money, and not again within weeks
            let r = |k: &str| crate::regeln::f("medien", &format!("geruecht_angebot.{k}"));
            let pl = &self.world.players[p];
            let wichtig = if pl.ovr >= self.club().level { r(crate::id("stammspieler")) } else { 0.0 } + if self.world.clubs[c].level >= crate::regeln::f("medien", "relevanz.grosser_verein_ab") { r("grosser_verein") } else { 0.0 } + if fee >= self.world.revenue(self.own) * 0.1 { r("grosse_summe") } else { 0.0 };
            let neulich = self.me.geruechte.iter().any(|g| g.0 == p && abs < g.1 + r("sperre_tage") as u32);
            if fee >= 2_000_000.0 && !neulich && zufall(&["geruecht_angebot", &id, &woche]) < r("basis") + wichtig { self.geruecht_mit(p, true, Some(c)); } // roh
            n += 1;
        }
    }

    // ------------------------------------------------------------ drama during talks (drama.py)
    /// The last day of the open window (31 August, 31 January); the window shuts when this day ends.
    pub fn deadline(&self) -> bool { self.in_window().map_or(false, |(_, b)| self.world.day == b) }
    /// Deadline day is played hour by hour (kimarkt.rs weiter); on a match day only once the match is over.
    pub fn stundenmodus(&self) -> bool { self.deadline() && !self.fired && self.today_match().is_none() }
    /// The hour (`dl_stunde`) an answer about `p` comes on deadline day: 1 to 3 hours by the pace, `letzte` at the
    /// latest; None outside deadline day.
    pub fn antwort_stunde(&self, p: usize, letzte: u8) -> Option<u8> {
        if !self.stundenmodus() { return None; }
        let h = if self.verhandlungstempo < 2 { 1 } else { 2 + (zufall(&["tempo", &p.to_string(), &self.abs().to_string(), &self.dl_stunde.to_string()]) * 2.0) as u8 }; // roh
        Some((self.dl_stunde + h).min(letzte))
    }
    pub fn drama_tag(&mut self) {
        let abs = self.abs();
        let fak = if self.deadline() { DEADLINE_FAKTOR } else { 1.0 };
        for i in 0..self.negs.len() {
            let n = self.negs[i].clone();
            if n.stage >= 2 || n.renew || n.haken != 0 || n.leihe.is_some() { continue; }
            let id = self.world.players[n.pid].id.to_string();
            let u = zufall(&["2026", crate::id("drama"), &id, &abs.to_string()]);
            if u >= DRAMA_TAG * fak { continue; }
            let art = (zufall(&["2026", "drama_art", &id, &abs.to_string()]) * 3.0) as u8;
            let name = self.world.players[n.pid].name.clone();
            match art {
                0 => {
                    let tage = self.frist(2);
                    let ft = self.frist_text(tage);
                    let nn = &mut self.negs[i];
                    nn.state = NegState::Waiting;
                    nn.reply_day = abs + tage;
                    nn.text = crate::tf!("ui.transfer.der_berater_von_laesst_sich", name, ft);
                    let t = nn.text.clone();
                    self.neg_msg(n.pid, &crate::tf!("ui.game.antwort_im_fall", name), &t);
                }
                1 => {
                    let rival = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.clubs[c].rep >= self.club().rep - 5.0 && self.world.players[n.pid].team != c as i32)
                        .min_by(|&a, &b| (self.world.clubs[a].rep - self.club().rep).abs().partial_cmp(&(self.world.clubs[b].rep - self.club().rep).abs()).unwrap());
                    let Some(r) = rival else { continue };
                    let rn = self.world.clubs[r].name.clone();
                    let tage = HIJACK_TAGE;
                    let ft = self.frist_text(tage);
                    self.negs[i].haken = 3;
                    self.negs[i].haken_bis = abs + tage;
                    let opts = vec![(crate::id("ueberbieten").to_string(), crate::inhalt::t("ui.transfer.wir_legen_10_drauf").to_string()), (crate::id("verzichten").to_string(), crate::inhalt::t("ui.transfer.dann_soll_er_gehen").to_string())];
                    self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.transfer.graetscht_dazwischen", rn), &crate::tf!("ui.transfer.will_auch_und_bietet_mehr", rn, name, ft), Action::Wahl { art: crate::id("hijack").into(), bezug: vec![n.pid], optionen: opts });
                }
                _ if n.stage == 0 && n.round >= 2 => {
                    let nn = &mut self.negs[i];
                    nn.stage = 2;
                    nn.state = NegState::Rejected;
                    nn.text = crate::tf!("ui.transfer.der_verein_von_zieht_sich", name);
                    let t = nn.text.clone();
                    self.neg_msg(n.pid, &crate::tf!("ui.transfer.aus_fuer", name), &t);
                }
                _ => {}
            }
        }
        // whoever does not answer decides against the deal (drama.py STANDARD)
        for i in 0..self.negs.len() {
            if self.negs[i].haken != 0 && self.negs[i].stage < 2 && abs >= self.negs[i].haken_bis {
                let p = self.negs[i].pid;
                let art = ["", crate::id("medizin"), crate::id("nachforderung"), crate::id("hijack")][self.negs[i].haken as usize];
                let key = ["", crate::id("abbrechen"), crate::id("ablehnen"), crate::id("verzichten")][self.negs[i].haken as usize];
                for m in self.inbox.iter_mut() { if !m.done && matches!(&m.action, Action::Wahl { art: a, bezug, .. } if a == art && bezug.first() == Some(&p)) { m.done = true; m.body += crate::inhalt::t("ui.transfer.keine_antwort_die_frist_ist"); } }
                self.drama_antwort(art, p, key);
            }
        }
    }
    /// Gate before the signature: medical (own buys), then a last-minute demand (9 %, 3× on deadline day).
    /// Returns true when the contract may be signed now.
    pub fn vor_unterschrift(&mut self, i: usize) -> bool {
        let n = self.negs[i].clone();
        if n.renew { return true; }
        let p = n.pid;
        let id = self.world.players[p].id.to_string();
        let name = self.world.players[p].name.clone();
        let abs = self.abs();
        if !n.med {
            self.negs[i].med = true;
            let pl = &self.world.players[p];
            let (urteil, risiko, abschlag) = medizin(pl.inj, pl.age, zufall(&["2026", crate::id("medizin"), &id, &abs.to_string()]));
            if urteil != crate::id("bestanden") {
                let tage = 3;
                self.negs[i].haken = 1;
                self.negs[i].haken_bis = abs + tage;
                self.negs[i].abschlag = abschlag as f64;
                let text = if urteil == crate::id("durchgefallen") { crate::tf!("ui.transfer.ist_beim_medizincheck_durchgefallen_risi", name, format!("{:.0}", risiko * 100.0)) } else { crate::tf!("ui.transfer.beim_medizincheck_von_gibt_es", name, format!("{:.0}", risiko * 100.0)) };
                let text = format!("{text} {}", self.medizin_grund(p));
                let mut opts = vec![(crate::id("trotzdem").to_string(), crate::inhalt::t("ui.transfer.wir_holen_ihn_trotzdem").to_string()), (crate::id("abbrechen").to_string(), crate::inhalt::t("ui.transfer.wir_lassen_es").to_string())];
                if let Some((lohn, alt, neu)) = medizin_nachlass(&self.negs[i]) {
                    opts.insert(0, (crate::id("nachverhandeln").to_string(), crate::tf!(if lohn { "ui.med.nachlass_gehalt" } else { "ui.med.nachlass_abloese" }, format!("{:.0}", abschlag * 100.0), money(neu), money(alt))));
                }
                self.msg(2, crate::inhalt::t("med.vg.absender"), &crate::tf!("ui.transfer.medizincheck", name), &crate::tf!("ui.transfer.du_hast_3_tage", text, self.frist_text(tage)), Action::Wahl { art: crate::id("medizin").into(), bezug: vec![p], optionen: opts });
                self.negs[i].state = NegState::Waiting;
                self.negs[i].reply_day = u32::MAX;
                return false;
            }
        }
        if !n.gate {
            self.negs[i].gate = true;
            let fak = if self.deadline() { GATE_DEADLINE } else { 1.0 };
            if zufall(&["2026", crate::id("gate"), &id, &abs.to_string()]) < GATE * fak {
                let tage = 3;
                self.negs[i].haken = 2;
                self.negs[i].haken_bis = abs + tage;
                let opts = vec![(crate::id("zahlen").to_string(), crate::inhalt::t("ui.transfer.wir_zahlen_10_mehr_gehalt").to_string()), (crate::id("verhandeln").to_string(), crate::inhalt::t("ui.transfer.wir_verhandeln_noch_einmal").to_string()), (crate::id("ablehnen").to_string(), crate::inhalt::t("ui.transfer.nein_es_bleibt_beim_vereinbarten").to_string())];
                self.msg(2, crate::inhalt::t("meldung.absender.berater"), &crate::tf!("ui.transfer.nachforderung_im_fall", name), &crate::tf!("ui.transfer.kurz_vor_der_unterschrift_will", name, self.frist_text(tage)), Action::Wahl { art: crate::id("nachforderung").into(), bezug: vec![p], optionen: opts });
                self.negs[i].state = NegState::Waiting;
                self.negs[i].reply_day = u32::MAX;
                return false;
            }
        }
        true
    }
    /// The answer to a drama choice; the deal goes on or ends.
    pub fn drama_antwort(&mut self, art: &str, p: usize, key: &str) -> String {
        let Some(i) = self.negs.iter().position(|n| n.pid == p && n.stage < 2) else { return crate::inhalt::t("ui.transfer.die_verhandlung_ist_schon_vorbei").into() };
        let name = self.world.players[p].name.clone();
        let abs = self.abs();
        self.negs[i].haken = 0;
        self.negs[i].state = NegState::Counter;
        let weiter = match (art, key) {
            ("medizin", "nachverhandeln") => {
                if zufall(&["2026", crate::id("nachlass"), &p.to_string(), &abs.to_string()]) < MED_NACHLASS_CHANCE {
                    match medizin_nachlass(&self.negs[i]) { Some((true, _, neu)) => self.negs[i].wage = neu, Some((_, _, neu)) => self.negs[i].fee = neu, None => {} }
                    true
                } else { false }
            }
            ("medizin", "trotzdem") | ("nachforderung", "zahlen") => { if art == crate::id("nachforderung") { self.negs[i].wage = round_money(self.negs[i].wage * 1.1); } true }
            ("nachforderung", "verhandeln") => zufall(&["2026", crate::id("nachverhandeln"), &p.to_string(), &abs.to_string()]) < 0.5,
            ("hijack", "ueberbieten") => { self.negs[i].fee_um(0.1); self.transfer_budget >= self.negs[i].fee }
            _ => false,
        };
        if !weiter {
            let n = &mut self.negs[i];
            n.stage = 2;
            n.state = NegState::Rejected;
            n.text = crate::tf!("ui.transfer.der_wechsel_von_ist_geplatzt", name);
            self.news_eigen(&crate::tf!("ui.transfer.wechsel_von_geplatzt", name), crate::inhalt::t("ui.transfer.auf_den_letzten_metern_ist"));
            return crate::inhalt::t("ui.transfer.der_wechsel_ist_geplatzt").into();
        }
        if art == crate::id("hijack") { self.negs[i].text = crate::tf!("ui.transfer.wir_haben_nachgelegt_abloese", money(self.negs[i].fee)); return crate::inhalt::t("ui.transfer.wir_bleiben_im_rennen").into(); }
        let v = self.negs[i].wage;
        self.neg_einig(i, v);
        crate::inhalt::t("ui.transfer.es_geht_weiter").into()
    }
    /// Aftermath of a signing (§9 step 7): finds his place +2 or needs weeks −1.5; up to 2 rivals on his position
    /// (at most 8 weaker) −2 each; at most 5 morale points in sum.
    pub fn nachspiel(&mut self, p: usize) {
        self.psyche_an();
        let id = self.world.players[p].id.to_string();
        let (pos, ovr, name) = (self.world.players[p].pos.clone(), self.world.players[p].ovr, self.world.players[p].name.clone());
        // with settling in on, the reasons decide (eingewoehnung.rs); else the coin of the original
        self.eingewoehnung_start(p);
        let schnell = if self.feature("eingewoehnung") { self.world.players[p].ps.eingew <= 0.0 } else { zufall(&["2026", crate::id("anschluss"), &id]) < 0.5 }; // roh
        if schnell { self.moral_wirkung(p, 2.0, 0, crate::inhalt::t("ui.transfer.findet_schnell_anschluss_im_neuen")); } else { self.moral_wirkung(p, -1.5, 0, crate::inhalt::t("ui.transfer.braucht_wochen_um_anzukommen")); }
        let mut rivals: Vec<usize> = self.squad().into_iter().filter(|&q| q != p && self.world.players[q].pos == pos && self.world.players[q].ovr >= ovr - 8.0).collect();
        rivals.sort_by(|a, b| self.world.players[*b].ovr.partial_cmp(&self.world.players[*a].ovr).unwrap());
        let mut summe = 0.0;
        for q in rivals.into_iter().take(2) {
            if summe >= 5.0 { break; }
            self.moral_wirkung(q, -2.0, 0, &crate::tf!("ui.transfer.neue_konkurrenz_auf_seiner_position", name));
            summe += 2.0;
        }
    }

    // ------------------------------------------------------------ strike of a player who wants to leave (drama.py streik)
    /// A refused offer for a player with a wish to leave (readiness ≥ 60) raises his protest: unrest → training strike → match strike.
    pub fn streik_pruefen(&mut self, p: usize) {
        if self.world.players[p].ps.wb < STREIK_AB { return; }
        // it grows at most every two weeks (Fabian 30.11.): in July several offers run out on the same day and took one
        // player two steps at once
        let abs = self.abs();
        if abs < self.world.players[p].ps.streik_ab { return; }
        self.world.players[p].ps.streik_ab = abs + STREIK_PAUSE;
        let vorher = self.world.players[p].ps.streik;
        let stufe = (vorher + 1).min(3);
        self.world.players[p].ps.streik = stufe;
        let einfluss = EINFLUSS[self.world.players[p].ps.rolle.min(6) as usize];
        // the dressing room suffers when the protest grows, not again with every further offer (Fabian 30.11.: one leader cost
        // 11 points every week)
        let d = if stufe > vorher { -einfluss / 20.0 * stufe as f32 } else { 0.0 };
        self.mensch.teamgeist = (self.mensch.teamgeist + d).clamp(0.0, 100.0);
        let name = self.world.players[p].name.clone();
        self.grund(crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("charakter.teamgeist"), d, &crate::tf!("ui.transfer.protestiert_gegen_den_geplatzten_wechsel", name));
        let (t, b) = match stufe { 1 => (crate::inhalt::t("dr.ui.streik.stufe.1"), crate::tf!("ui.transfer.ist_sauer_ueber_das_abgelehnte", name)), 2 => (crate::inhalt::anzeige("Trainingsstreik"), crate::tf!("ui.transfer.erscheint_nicht_mehr_zum_training", name)), _ => (crate::inhalt::anzeige("Einsatzstreik"), crate::tf!("ui.transfer.weigert_sich_zu_spielen_bis", name)) }; // roh
        self.msg(1, &self.co_name.clone(), &crate::tf!("diagnose.schalter", t, name), &b, Action::None);
        if stufe >= 2 { let n2 = name.clone(); self.news_eigen(&crate::tf!("ui.transfer.streikt", n2), crate::inhalt::t("ui.transfer.der_spieler_will_den_verein")); }
    }
    pub fn streik_tag(&mut self) {
        for p in self.squad() {
            let pl = &mut self.world.players[p];
            if pl.ps.streik == 0 { continue; }
            if !pl.ps.wunsch { pl.ps.streik = 0; continue; }
            if pl.ps.streik >= 3 { pl.susp = pl.susp.max(1); }
            if pl.ps.streik >= 2 { pl.fit = (pl.fit - 0.5).max(60.0); }
        }
    }

    // ------------------------------------------------------------ loans (§9: fee 15 %, wage share 70 %, purchase option)
    pub fn leihe_holen(&mut self, p: usize) -> Result<(), String> {
        if self.in_window().is_none() { return Err(crate::inhalt::t("ui.farm.das_transferfenster_ist_geschlossen").into()); }
        let pl = &self.world.players[p];
        if pl.team < 0 || pl.team == self.own as i32 { return Err(crate::inhalt::t("ui.transfer.nur_spieler_anderer_vereine_lassen").into()); }
        if pl.leihe.is_some() { return Err(crate::inhalt::t("ui.farm.er_ist_schon_verliehen").into()); }
        if self.kaderrolle(p) == 0 { return Err(crate::tf!("ui.transfer.ist_bei_seinem_verein_stammspieler", pl.name)); }
        let fee = round_money(pl.value * LEIH_GEBUEHR);
        if let Some(g) = self.kauf_grund(None, fee, 0.0, 0.0) { return Err(g); }
        let von = pl.team as usize;
        let option = round_money(pl.value);
        let (name, vn) = (pl.name.clone(), self.world.clubs[von].name.clone());
        self.world.clubs[von].squad.retain(|&x| x != p);
        self.world.clubs[von].balance += fee;
        self.book(crate::inhalt::t("ui.transfer.leihgebuehren"), -fee);
        self.transfer_budget -= fee;
        let (season, abs) = (self.world.season, self.abs());
        let pl = &mut self.world.players[p];
        pl.team = self.own as i32;
        pl.leihe = Some(Leihe { von, bis: season, anteil: LEIH_ANTEIL, option, spielzeit: false, grund: String::new(), start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0 });
        pl.profil.daheim = Some((von, pl.joined));
        pl.know = 1.0;
        pl.joined = abs;
        self.world.clubs[self.own].squad.push(p);
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("vhd.titel.loan", name), &crate::tf!("ui.transfer.kommt_bis_saisonende_von_leihgebuehr", name, vn, money(fee), money(option)), Action::None);
        self.nachspiel(p);
        self.world.refresh_levels();
        Ok(())
    }
    /// What a loan request costs: the fee the club has in mind and the price of the buy clause (0 without one).
    fn leih_kosten(&self, p: usize, monate: u32, kauf: u8) -> (f64, f64) {
        let r = |k: &str| crate::regeln::f("transfers", &format!("leihe.anfrage_{k}"));
        let (value, pflicht) = (self.world.players[p].value, kauf == 2);
        let fee = round_money(value * (r("gebuehr_jahr") * (monate as f32 / 12.0) * if pflicht { r("gebuehr_pflicht") } else { 1.0 }) as f64);
        (fee, if kauf == 0 { 0.0 } else { round_money(value * if pflicht { r("preis_pflicht") } else { r("preis_option") } as f64) })
    }
    /// The same as the lines of the request window, as exact as we know his value and wage.
    /// Fee and price move with his value: a second range of their own would narrow the true one down.
    pub fn leih_kosten_zeilen(&self, p: usize, monate: u32, kauf: u8) -> [String; 3] {
        let (fee, preis) = self.leih_kosten(p, monate, kauf);
        let klausel = if kauf == 0 { format!("{}.", crate::inhalt::t("ui.leihe.ohne_kauf")) } else { self.leih_kaufzeile(kauf, self.geld_text(p, preis, crate::id("wert"))).trim().to_string() };
        [crate::tf!("ui.leihe.kosten_gebuehr", self.geld_text(p, fee, crate::id("wert"))), self.leih_lohnzeile(p), klausel]
    }
    /// The share of his wage we pay while he is on loan with us.
    fn leih_lohnzeile(&self, p: usize) -> String {
        crate::tf!(crate::world::lohn_key("ui.leihe.kosten_lohn", "ui.leihe.kosten_lohn_woche"), format!("{:.0}", LEIH_ANTEIL * 100.0), self.lohn_teil_text(p, LEIH_ANTEIL as f64))
    }
    /// A loan request like a transfer request (Fabian 23.11.): 6 to 24 months, none, an option or an obligation to buy.
    /// A club that will not lend him says so at once (his role, its loan list, the terms); else the talks begin (Fabian 1.12.:
    /// nothing is settled by the request): the fee with the club, then the player. Returns the index of the talks.
    pub fn leihanfrage(&mut self, p: usize, monate: u32, kauf: u8) -> Result<usize, String> {
        let r = |k: &str| crate::regeln::f("transfers", &format!("leihe.anfrage_{k}"));
        if let Some(g) = self.schon_vergeben(p) { return Err(g); }
        if let Some(g) = self.vertrag_kurz_grund(p) { return Err(g); }
        let pl = &self.world.players[p];
        if pl.team < 0 || pl.team == self.own as i32 { return Err(crate::inhalt::t("ui.transfer.nur_spieler_anderer_vereine_lassen").into()); }
        if pl.leihe.is_some() { return Err(crate::inhalt::t("ui.farm.er_ist_schon_verliehen").into()); }
        if self.negs.iter().any(|n| n.pid == p && n.stage < 2) { return Err(crate::inhalt::t("ui.game.es_laeuft_schon_eine_verhandlung").into()); }
        if let Some(x) = self.mensch.neg_sperre.iter().find(|x| x.0 == p && self.abs() < x.1) { return Err(crate::tf!("ui.game.nach_dem_scheitern_will_die", x.1 - self.abs())); }
        let von = pl.team as usize;
        let jahre = monate as f32 / 12.0;
        let (fee, preis) = self.leih_kosten(p, monate, kauf);
        if let Some(g) = self.kauf_grund(None, fee, 0.0, if kauf == 2 { preis } else { 0.0 }) { return Err(g); }
        // Octoh 14.12.: a club lends a young player with a future at the club only without a buy clause, and nobody it
        // has no replacement for
        if kauf > 0 && self.leih_talent(p, von) { return Err(crate::tf!("ui.leihe.anfrage_talent", self.world.clubs[von].name.clone(), self.world.players[p].name.clone())); }
        if self.abgabe_kader_verstoss(p, von).is_some() { return Err(crate::tf!("ui.leihe.anfrage_ersatz", self.world.clubs[von].name.clone(), self.world.players[p].name.clone())); }
        let auf_liste = self.status_von(p).map_or(false, |s| s.status == crate::kimarkt::Status::Leihliste);
        let bereit = [r(crate::id("stamm")), r(crate::id("rotation")), r(crate::id("rand")), r(crate::id("rand"))][self.kaderrolle(p) as usize] + if auf_liste { r(crate::id("leihliste")) } else { 0.0 }
            + match kauf { 2 => r("pflicht"), 1 => r("option"), _ => 0.0 } + (jahre - 1.0).max(0.0) * r("lang_je_jahr");
        let (name, vn) = (pl.name.clone(), self.world.clubs[von].name.clone());
        if bereit < r("ja_ab") { return Err(crate::tf!("ui.leihe.anfrage_nein", vn, name)); }
        let i = self.neg_anlegen(p);
        // the keener the club, the more it gives way on the fee
        let mut ph = self.vereins_phase(p, fee);
        ph.schmerz = fee * (1.0 - 0.4 * (bereit - r("ja_ab")).clamp(0.0, 0.5) as f64 - 0.1);
        let (kaufzeile, lohnzeile) = (self.leih_kaufzeile(kauf, money(preis)), self.leih_lohnzeile(p));
        let n = &mut self.negs[i];
        n.ask = fee;
        n.fee = round_money(fee * 0.8);
        n.ph = Some(ph);
        n.leihe = Some((monate, kauf, preis));
        n.text = format!("{} {lohnzeile}", crate::tf!("ui.leihe.neg.verein", vn, name, monate, money(fee), kaufzeile));
        self.live_beginn(i);
        Ok(i)
    }
    /// A young player the club `von` builds on (Octoh 14.12.): young, with room to grow and the potential to become a
    /// regular there. It lends him, but puts no price on him: no option, no obligation to buy.
    pub(crate) fn leih_talent(&self, p: usize, von: usize) -> bool {
        let r = |k: &str| crate::regeln::f("transfers", &format!("leihe.talent_{k}"));
        let pl = &self.world.players[p];
        pl.age as f32 <= r("bis_alter") && pl.pot - pl.ovr >= r(crate::id("luft")) && pl.pot >= self.world.clubs[von].level
    }
    fn leih_kaufzeile(&self, kauf: u8, preis: String) -> String { match kauf { 2 => crate::tf!("ui.leihe.mit_pflicht", preis), 1 => crate::tf!("ui.leihe.mit_option", preis), _ => String::new() } }
    /// The club agrees to the loan fee: now the player has his say.
    pub fn leihe_verein_einig(&mut self, i: usize, fee: f64) {
        let p = self.negs[i].pid;
        let name = self.world.players[p].name.clone();
        let text = crate::tf!("ui.leihe.neg.einig", money(fee), name.clone());
        let ends = self.abs() + crate::verhandlung::FRIST_TAGE;
        let n = &mut self.negs[i];
        n.fee = fee; n.stage = 1; n.state = NegState::Counter; n.counter = 0.0; n.letzt = false; n.ends = ends;
        n.text = text.clone();
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.leihe.neg.einig_titel", name), &text, Action::None);
    }
    /// Would he come on loan? Playing time counts most: what he gets at his club, what he would be here, what we promise.
    fn leihe_lust(&self, p: usize, versprochen: bool) -> f32 {
        let pl = &self.world.players[p];
        let bank = [0.0, 0.1, 0.25, 0.25][self.kaderrolle(p) as usize];
        let ruf = ((self.club().rep - self.player_rep(p)) / 100.0).clamp(-0.4, 0.2);
        let hier = ((pl.ovr - self.club().level + 3.0) / 20.0).clamp(-0.2, 0.15);
        0.4 + bank + ruf + hier + if versprochen { 0.25 } else { 0.0 } + 0.2 * zufall(&["leihlust", &pl.id.to_string(), &self.world.season.to_string()]) // roh
    }
    /// The talk with the player: with or without a promise of playing time. Without one he may ask for it first; a no to
    /// the promise ends the talks.
    pub fn leihe_spieler(&mut self, i: usize, versprochen: bool) {
        let n = self.negs[i].clone();
        let Some((monate, kauf, preis)) = n.leihe.filter(|_| n.stage == 1 && n.state == NegState::Counter) else { return };
        let p = n.pid;
        let name = self.world.players[p].name.clone();
        self.negs[i].verlauf.push((0, crate::inhalt::t(if versprochen { "ui.leihe.neg.wir_zeit" } else { "ui.leihe.neg.wir_offen" }).into()));
        // agreed in the window, gone after it
        if self.negs_pruefen() && self.negs[i].stage >= 2 { return; }
        let grund = if let Some(g) = self.vertrag_kurz_grund(p) { Some(g) }
            else if let Some(g) = self.neg_kauf_grund(i, n.fee) { Some(g) }
            else if let Some(g) = self.kaderregel_verstoss(self.own, p) { Some(g) }
            else if self.leihe_lust(p, versprochen) < crate::regeln::f("transfers", "leihe.spieler_ja_ab") {
                if !versprochen { let k = self.vkey("ui.leihe.neg.will_spielen", &name); self.negs[i].text = crate::tf!(&k, name); self.neg_verlauf_pflegen(i); return; } // roh
                let k = self.vkey("ui.leihe.neg.nein", &name); // roh
                Some(crate::tf!(&k, name.clone()))
            } else { None };
        if let Some(text) = grund {
            let x = &mut self.negs[i];
            x.stage = 2; x.state = NegState::Rejected; x.text = text.clone();
            self.neg_verlauf_pflegen(i);
            self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.game.verhandlung_mit_gescheitert", name), &text, Action::None);
            return;
        }
        let k = self.vkey("ui.leihe.neg.ja", &name); // roh
        let x = &mut self.negs[i];
        x.stage = 2; x.state = NegState::Accepted; x.text = crate::tf!(&k, name.clone());
        self.neg_verlauf_pflegen(i);
        if self.in_window().is_some() { self.leihe_vollziehen(p, monate, kauf, preis, n.fee, versprochen); return; }
        let mut n = self.negs[i].clone();
        n.live.spielzeit = versprochen;
        self.vormerken(n);
    }
    pub(crate) fn leihe_vollziehen(&mut self, p: usize, monate: u32, kauf: u8, preis: f64, fee: f64, spielzeit: bool) {
        let von = self.world.players[p].team as usize;
        let (name, vn) = (self.world.players[p].name.clone(), self.world.clubs[von].name.clone());
        self.world.clubs[von].squad.retain(|&x| x != p);
        self.world.clubs[von].balance += fee;
        if fee > 0.0 { self.book(crate::inhalt::t("ui.transfer.leihgebuehren"), -fee); }
        self.transfer_budget -= fee;
        let (season, abs) = (self.world.season, self.abs());
        let pl = &mut self.world.players[p];
        pl.team = self.own as i32;
        pl.leihe = Some(Leihe { von, bis: season + 2, anteil: LEIH_ANTEIL, option: preis, spielzeit: false, grund: String::new(), start: pl.ovr, bis_tag: crate::ausserhalb::leihe_ende(abs, monate), pflicht: kauf == 2, gebuehr: 0.0, beginn: 0 });
        pl.profil.daheim = Some((von, pl.joined));
        pl.know = 1.0;
        pl.joined = abs;
        self.world.clubs[self.own].squad.push(p);
        if spielzeit { self.versprechen_geben(p, crate::id("spielzeit")); }
        let text = format!("{} {}", crate::tf!("ui.leihe.anfrage_ja", name.clone(), vn, monate, money(fee), self.leih_kaufzeile(kauf, money(preis))), self.leih_lohnzeile(p));
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("vhd.titel.loan", name), &text, Action::None);
        self.nachspiel(p);
        self.world.refresh_levels();
    }
    /// Loans with an end day: back to the club, or bought when the deal says so (daily).
    pub fn leihen_tag(&mut self) { self.leihen_mit_tag(false); }
    /// `saisonende`: also the loan of one whose contract with his club ends with the season, whatever day it was to end.
    fn leihen_mit_tag(&mut self, saisonende: bool) {
        let (abs, season) = (self.abs(), self.world.season);
        for p in 0..self.world.players.len() {
            let Some(l) = self.world.players[p].leihe.clone() else { continue };
            if l.bis_tag == 0 || abs < l.bis_tag && !(saisonende && self.world.players[p].contract_end <= season) { continue; }
            if l.pflicht && l.von != self.own && self.world.players[p].team == self.own as i32 {
                // the obligation is paid even beyond the budget (it was agreed)
                self.world.clubs[l.von].balance += l.option;
                self.book(crate::inhalt::t("ui.game.abloesen_kauf"), -l.option);
                self.transfer_budget -= l.option;
                let pl = &mut self.world.players[p];
                pl.leihe = None;
                pl.contract_end = crate::wechseltermin::vertragsende(abs, contract_years(pl.age));
                let n = pl.name.clone();
                self.news_sammeln("n_fest", self.own, Some(p), &n, &[], &crate::tf!("ui.transfer.bleibt_fest", n), &crate::tf!("ui.leihe.pflicht_gezogen", money(l.option)));
                continue;
            }
            if self.leihe_kauf_fremd(p) { continue; }
            self.leihe_endet(p);
            let t = self.world.players[p].team;
            if t >= 0 { self.world.clubs[t as usize].squad.retain(|&x| x != p); }
            self.world.clubs[l.von].squad.push(p);
            self.xi.retain(|&x| x != p);
            let pl = &mut self.world.players[p];
            pl.team = l.von as i32;
            pl.leihe = None;
            let n = pl.name.clone();
            self.leihe_heim(p);
            // only our loans, in and out: the other clubs' returns would flood the paper
            if l.von == self.own || t == self.own as i32 { self.news_sammeln("n_rueckkehr", self.own, Some(p), &n, &[], &crate::tf!("ui.leihe.zurueck", n), ""); }
        }
    }
    /// Puts an own player on the loan list (Fabian 23.11.: like the transfer list): clubs make offers, the person chooses.
    pub fn leihe_abgeben(&mut self, p: usize) -> Result<(), String> {
        let pl = &self.world.players[p];
        if pl.team != self.own as i32 || pl.leihe.is_some() { return Err(crate::inhalt::t("ui.farm.das_geht_nur_mit_eigenen").into()); }
        if let Some(g) = self.schon_vergeben(p) { return Err(g); }
        if pl.youth > 0 && self.feature("leihen") && (pl.age as f32) < crate::regeln::f("nachwuchs", "leihe.alter_ab") { return Err(crate::inhalt::t("ui.nw.zu_jung").into()); } // roh
        self.world.players[p].ps.leihliste = true;
        Ok(())
    }
    /// His contract ends before a loan that begins today would.
    pub(crate) fn leihe_vertrag_grund(&self, p: usize) -> Option<String> {
        let pl = &self.world.players[p];
        (pl.contract_end < self.world.season).then(|| crate::tf!("ui.leihe.vertrag_endet", pl.name.clone()))
    }
    /// Loan an own player to `c` on these terms (fee to us, wage share the borrower pays, a promise of play time).
    pub fn leihe_an(&mut self, p: usize, c: usize, fee: f64, anteil: f32, spielzeit: bool) -> Result<(), String> {
        self.world.abloese.insert(p, fee);
        if self.in_window().is_none() { return Err(crate::inhalt::t("ui.farm.das_transferfenster_ist_geschlossen").into()); }
        let pl = &self.world.players[p];
        if pl.team != self.own as i32 || pl.leihe.is_some() { return Err(crate::inhalt::t("ui.farm.das_geht_nur_mit_eigenen").into()); }
        if let Some(g) = self.schon_vergeben(p).or_else(|| self.leihe_vertrag_grund(p)) { return Err(g); }
        let (bis, beginn) = (self.world.season, self.abs());
        let (name, cn, start, jugend) = (pl.name.clone(), self.world.clubs[c].name.clone(), pl.ovr, pl.youth);
        self.world.clubs[self.own].squad.retain(|&x| x != p);
        self.world.clubs[c].squad.push(p);
        self.world.clubs[c].balance -= fee;
        if fee > 0.0 { self.book(crate::inhalt::t("ui.transfer.leihgebuehren"), fee); }
        self.xi.retain(|&x| x != p);
        let own = self.own;
        let pl = &mut self.world.players[p];
        pl.team = c as i32;
        pl.ps.leihliste = false;
        pl.youth = 0;
        pl.leihe = Some(Leihe { von: own, bis, anteil, option: 0.0, spielzeit, grund: String::new(), start, bis_tag: 0, pflicht: false, gebuehr: fee, beginn });
        self.leihe_beginnt(p, jugend);
        self.news_sammeln("n_verliehen", self.own, Some(p), &name, &[], &crate::tf!("ui.transfer.wird_verliehen", name), &crate::tf!("ui.transfer.spielt_bis_saisonende_fuer", name, cn));
        self.world.refresh_levels();
        Ok(())
    }
    /// Loan offers for the players on the own loan list (in a window, every few days): the more a player promises,
    /// the more clubs ask; each offer names the club, the role he would have, the fee and the wage share.
    pub fn leihangebote_tag(&mut self) {
        let faktor = self.angebot_faktor();
        if faktor <= 0.0 { return; }
        let abs = self.abs();
        let r = |k: &str| crate::regeln::f("transfers", &format!("leihe.{k}"));
        for m in self.inbox.iter_mut() { if !m.done && m.action_art() == Some(crate::id("leihe")) && abs >= abs_day(m.season, m.day) + r("frist_tage") as u32 { m.done = true; m.body += crate::inhalt::t("ui.transfer.die_frist_ist_abgelaufen"); } }
        let akademie = self.feature("leihen"); // roh
        let liste: Vec<usize> = self.world.clubs[self.own].squad.iter().copied().filter(|&p| self.world.players[p].ps.leihliste && (akademie || self.world.players[p].youth == 0) && self.fester_wechsel(p).is_none() && !self.vertrag_kurz(p) && self.leihe_vertrag_grund(p).is_none()).collect();
        let land = crate::cups::country(&self.world.leagues[self.league()]);
        for p in liste {
            let pl = &self.world.players[p];
            let (ovr, id) = (pl.ovr, pl.id);
            if self.inbox.iter().filter(|m| !m.done && m.action_art() == Some(crate::id("leihe")) && matches!(&m.action, Action::Wahl { bezug, .. } if bezug.first() == Some(&p))).count() >= r("offen_hoechstens") as usize { continue; }
            let reiz = self.leih_reiz(p);
            // interest: young with room to grow and already good enough for a lower club draw more clubs
            if zufall(&["leihangebot", &id.to_string(), &abs.to_string()]) > (r("chance_basis") + r("chance_reiz") * reiz) * faktor { continue; } // roh
            // clubs of the own country first; when none fits his level, clubs abroad
            // Kai 20.12.: only clubs that can carry at least the smallest wage share, and that he would think about joining
            let passt = |c: usize, inland: bool, ueber: f32| c != self.own && self.world.erste_von(c).is_none() && self.world.clubs[c].level <= ovr + ueber && self.world.clubs[c].level >= ovr - 12.0
                && (crate::cups::country(&self.world.leagues[self.world.clubs[c].league]) == land) == inland
                && self.leih_lohn_traegt(p, c) >= r("anteil_min") && self.leihe_denkbar(p, c, ovr >= self.world.clubs[c].level - 1.0) && self.kein_platz(c, p).is_none() && !self.rivale_tabu(p, self.own, c)
                && !self.inbox.iter().any(|m| !m.done && m.action_art() == Some(crate::id("leihe")) && matches!(&m.action, Action::Wahl { art, bezug, .. } if bezug.first() == Some(&p) && art.starts_with(&format!("leihe:{c}:"))));
            let mut cands: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| passt(c, true, 3.0)).collect();
            // for a youngster also clubs a bit too strong for him: in the lower leagues he would otherwise find nobody
            if cands.is_empty() && akademie && self.world.players[p].age as f32 <= crate::regeln::f("nachwuchs", "leihe.jung_bis") { cands = (0..self.world.clubs.len()).filter(|&c| passt(c, true, crate::regeln::f("nachwuchs", "leihe.jung_zuschlag"))).collect(); } // roh
            if cands.is_empty() { cands = (0..self.world.clubs.len()).filter(|&c| passt(c, false, 3.0)).collect(); }
            if cands.is_empty() { continue; }
            let c = cands[(zufall(&["leihverein", &id.to_string(), &abs.to_string()]) * cands.len() as f32) as usize % cands.len()]; // roh
            self.leihangebot_senden(p, c, reiz, false);
        }
    }
    /// How much a player draws clubs that look for a loan (0 to 1): strength, room to grow, youth.
    pub(crate) fn leih_reiz(&self, p: usize) -> f32 {
        let pl = &self.world.players[p];
        ((pl.ovr - 55.0) / 20.0).clamp(0.0, 1.0) * 0.6 + ((pl.pot - pl.ovr) / 15.0).clamp(0.0, 1.0) * 0.3 + if pl.age <= 23 { 0.1 } else { 0.0 }
    }
    /// The playing-time clause of a loan: the share of the borrower's league matches he must play, by the role
    /// they planned for him (regular or rotation). Below it, once enough matches are played, we may recall him at any
    /// time and keep the fee.
    pub fn leih_klausel(stamm: bool) -> f32 { crate::regeln::f("transfers", if stamm { "leihe.klausel_stamm" } else { "leihe.klausel_rotation" }) } // roh
    /// The share of `p`'s wage that club `c` can carry on loan, 0 to 1 (Kai 20.12.: a small club cannot pay a star's
    /// wage): what is left under its wage quota, and never much more than its best-paid player earns.
    pub(crate) fn leih_lohn_traegt(&self, p: usize, c: usize) -> f32 {
        let lohn = self.world.players[p].wage;
        if lohn <= 0.0 || c == self.own { return 1.0; }
        let w = &self.world;
        let raum = (w.revenue(c) * self.gehaltsquote_ki(c) - w.wage_bill(c)).max(0.0);
        let spitze = w.clubs[c].squad.iter().map(|&q| w.players[q].wage).fold(0.0, f64::max) * crate::regeln::f("transfers", "leihe.lohn_spitze") as f64; // roh
        let geht = if spitze > 0.0 { raum.min(spitze) } else { raum };
        let anteil = (geht / lohn).min(1.0) as f32;
        if self.deckel_haelt(c, lohn * anteil as f64, 0.0) { anteil } else { 0.0 }
    }
    /// Would our player `p` go to club `c` on loan, without the part chance adds (Kai 20.12.)? Little playing time here
    /// makes him keen; a club far below his level or his name puts him off; a regular place there and youth help.
    fn leihe_lust_weg(&self, p: usize, c: usize, stamm: bool) -> f32 {
        let r = |k: &str| crate::regeln::f("transfers", &format!("leihe.weg_{k}")); // roh
        let pl = &self.world.players[p];
        let bank = [0.0, 0.15, 0.3, 0.3][self.kaderrolle(p) as usize];
        let ruf = ((self.world.clubs[c].rep - self.player_rep(p)) / 100.0).clamp(-0.4, 0.1);
        let tiefer = ((pl.ovr - self.world.clubs[c].level - 3.0) / 20.0).clamp(0.0, 0.3);
        r(crate::id("basis")) + bank + ruf - tiefer + if stamm { r(crate::id("stamm")) } else { 0.0 } + if pl.age as f32 <= r("jung_bis") { r(crate::id("jung")) } else { 0.0 }
    }
    /// Says he yes to a loan to `c`? Up to `weg_zufall` more by chance, the same for a club all season.
    pub(crate) fn leihe_will(&self, p: usize, c: usize, stamm: bool) -> bool {
        let r = |k: &str| crate::regeln::f("transfers", &format!("leihe.weg_{k}")); // roh
        let z = zufall(&["leihweg", &self.world.players[p].id.to_string(), &c.to_string(), &self.world.season.to_string()]); // roh
        self.leihe_lust_weg(p, c, stamm) + r(crate::id("zufall")) * z >= r("ja_ab")
    }
    /// Does partner `c` ask about `p` at all: it can carry his wage and he could say yes (Kai 20.12.)?
    pub(crate) fn partner_geht(&self, p: usize, c: usize) -> bool {
        self.leih_lohn_traegt(p, c) >= crate::regeln::f("transfers", "leihe.anteil_min") && self.leihe_denkbar(p, c, true) && self.kein_platz(c, p).is_none() // roh
    }
    /// Could he say yes at all? Clubs do not ask for a player who would turn them down whatever happens.
    pub(crate) fn leihe_denkbar(&self, p: usize, c: usize, stamm: bool) -> bool {
        let r = |k: &str| crate::regeln::f("transfers", &format!("leihe.weg_{k}")); // roh
        self.leihe_lust_weg(p, c, stamm) + r(crate::id("zufall")) >= r("ja_ab")
    }
    /// Is a loan of `p` to club `c` realistic (Kai 23.12.: no stars in much worse teams)? The one rule for the AI clubs and
    /// for the offers to us: not far above the best eleven there and above their league, one of the players who get
    /// matches there, and he could say yes.
    pub(crate) fn leihe_realistisch(&self, p: usize, c: usize) -> bool {
        let r = |k: &str| crate::regeln::f("transfers", &format!("leihe.{k}")); // roh
        let w = &self.world;
        let ovr = w.players[p].ovr;
        let mut dort: Vec<f32> = w.clubs[c].squad.iter().filter(|&&q| q != p && w.players[q].youth == 0).map(|&q| w.players[q].ovr).collect();
        dort.sort_by(|a, b| b.partial_cmp(a).unwrap());
        // without those on loan there: else every loan would open the door for a stronger one
        let mut eigene: Vec<f32> = w.clubs[c].squad.iter().filter(|&&q| q != p && w.players[q].youth == 0 && w.players[q].leihe.is_none()).map(|&q| w.players[q].ovr).collect();
        eigene.sort_by(|a, b| b.partial_cmp(a).unwrap());
        let elf = eigene.iter().take(11).sum::<f32>() / eigene.len().clamp(1, 11) as f32;
        ovr <= elf + r("ueber_elf") && ovr <= w.leagues[w.clubs[c].league].level + r("ueber_liga")
            && dort.iter().filter(|&&x| x > ovr).count() < r("einsatz_rang") as usize && self.leihe_denkbar(p, c, true)
    }
    /// Daily: our partner clubs ask about every player on the loan list, academy players included (Fabian 01.12.).
    pub fn partner_leihanfragen_tag(&mut self) {
        for p in self.world.clubs[self.own].squad.clone() { if self.world.players[p].ps.leihliste { self.partner_fragen(p, false); } }
    }
    /// Every partner club asks about the loan-list player `p`, whatever his level. Only its own open offer stops it, and
    /// after an answer a pause of two deadlines, unless he was put on the list just now (`neu`).
    pub fn partner_fragen(&mut self, p: usize, neu: bool) {
        if !neu && !self.fenster_nah() || self.leihe_vertrag_grund(p).is_some() || self.world.players[p].leihe.is_some() || self.fester_wechsel(p).is_some() || self.vertrag_kurz(p) { return; }
        let (abs, frist) = (self.abs(), crate::regeln::f("transfers", "leihe.frist_tage") as u32);
        for c in self.world.partner_von(self.own) {
            let gefragt = self.inbox.iter().any(|m| {
                let alter = abs.saturating_sub(abs_day(m.season, m.day));
                ((!m.done && alter < frist) || (!neu && alter < 2 * frist)) && matches!(&m.action, Action::Wahl { art, bezug, .. } if bezug.first() == Some(&p) && art.starts_with(&format!("leihe:{c}:")))
            });
            // FL27 knows 40 squad places per club, more would not fit into its files
            // a partner pays what it can (Kai 20.12.), and does not ask for a player who would never come
            if !gefragt && self.partner_geht(p, c) && self.world.clubs[c].squad.len() < crate::fl27::PLAETZE { self.leihangebot_senden(p, c, self.leih_reiz(p), true); }
        }
    }
    /// The terms of a loan offer from club `c` for our player `p`: as the key `leihe_antwort` books, as text and as
    /// answers. A partner club takes him without fee and promises play time unless he is far below its level.
    pub(crate) fn leih_konditionen(&self, p: usize, c: usize, reiz: f32, partner: bool) -> (String, String, Vec<(String, String)>) {
        let r = |k: &str| crate::regeln::f("transfers", &format!("leihe.{k}"));
        let (ovr, value) = (self.world.players[p].ovr, self.world.players[p].value);
        let stamm = ovr >= self.world.clubs[c].level - if partner { 5.0 } else { 1.0 };
        let anteil = if partner { 1.0 } else { (r("anteil_von") + (r("anteil_bis") - r("anteil_von")) * reiz).min(1.0) };
        // never more of his wage than the club can carry (Kai 20.12.), in steps of 5 %
        let anteil = (anteil.min(self.leih_lohn_traegt(p, c)) * 20.0).floor() / 20.0;
        // the fee pays for the rest of the season only: a loan from January costs about half (no profit from a recall and a new loan)
        let day = self.vollzug_am().map_or(self.world.day, |t| t % crate::date::SEASON_DAYS);
        let voll = SAISON_ENDE - crate::date::KARRIERE_START; // from August on it counts down
        let zeit = ((SAISON_ENDE - day).min(voll) as f32 / voll as f32).max(r("gebuehr_zeit_min"));
        let fee = if partner { 0.0 } else { round_money(value * ((r("gebuehr_von") + (r("gebuehr_bis") - r("gebuehr_von")) * reiz) * zeit) as f64) };
        let (nm, cn, ln) = (self.world.players[p].name.clone(), self.world.clubs[c].name.clone(), self.world.leagues[self.world.clubs[c].league].anzeige());
        let rolle = crate::inhalt::t(if stamm { "ui.leihe.rolle_stamm" } else { "ui.leihe.rolle_rotation" });
        // the day it ends: an offer at the turn of the season left open which season is meant (Kai 28.12.)
        let ende = crate::date::short(self.vollzug_am().map_or(self.world.season, |t| t / crate::date::SEASON_DAYS), SAISON_ENDE);
        let mut body = crate::tf!("ui.leihe.angebot_text", cn.clone(), ln, nm.clone(), rolle, money(fee), format!("{:.0}", anteil * 100.0), ende);
        body = format!("{body}\n\n{}", crate::tf!("ui.leihe.klausel_zeile", format!("{:.0}", Self::leih_klausel(stamm) * 100.0), r("klausel_ab_spielen") as u32));
        let lohn = self.world.players[p].wage;
        if lohn > 0.0 { body = format!("{body}\n\n{}", crate::tf!("ui.leihe.gehalt_zeile", crate::world::lohn(lohn), crate::world::lohn(lohn * anteil as f64), crate::world::lohn(lohn * (1.0 - anteil as f64)))); }
        if partner { body = format!("{}\n\n{body}", crate::tf!(if stamm { "ui.leihe.partner_fragt" } else { "ui.leihe.partner_fragt_rotation" }, cn.clone(), nm.clone())); }
        let (kauf, preis) = if partner { (0, 0.0) } else { self.leihangebot_kauf(p, c) };
        let mut opts = vec![(crate::id("ja").to_string(), crate::inhalt::t("ui.leihe.annehmen").to_string()), (crate::id("nein").to_string(), crate::inhalt::t("ui.leihe.ablehnen").to_string())];
        let mut art = format!("{c}:{}:{}:{}", fee as u64, (anteil * 100.0).round() as u32, stamm as u8);
        if kauf > 0 {
            art += &format!(":{}:{}", preis as u64, (kauf == 2) as u8);
            body = format!("{body}\n\n{}", crate::tf!(if kauf == 2 { "ui.wm.leihe.angebot_pflicht" } else { "ui.wm.leihe.angebot_option" }, cn.clone(), crate::world::money(preis)));
            opts.insert(1, (crate::id("ohne").to_string(), crate::inhalt::t("ui.wm.leihe.ohne").to_string()));
        } else { body = format!("{body}\n\n{}.", crate::inhalt::t("ui.leihe.ohne_kauf")); }
        body += &self.vollzug_zeile();
        (art, body, opts)
    }
    /// One loan offer from club `c` for our player `p`.
    pub(crate) fn leihangebot_senden(&mut self, p: usize, c: usize, reiz: f32, partner: bool) {
        let (art, body, opts) = self.leih_konditionen(p, c, reiz, partner);
        let (nm, cn) = (self.world.players[p].name.clone(), self.world.clubs[c].name.clone());
        self.msg(2, &cn, &crate::tf!("ui.leihe.angebot_titel", nm), &body, Action::Wahl { art: format!("leihe:{art}"), bezug: vec![p], optionen: opts });
        // the club next to the player in the message, one click to its page (Kai 20.12.)
        if let Some(m) = self.inbox.first_mut() { m.vereine = vec![c]; }
    }
    pub fn leihe_antwort(&mut self, sub: &str, p: usize, key: &str) -> String {
        if key != "ja" && key != "ohne" { return crate::inhalt::t("ui.leihe.abgelehnt").into(); }
        let t: Vec<&str> = sub.split(':').collect();
        let (c, fee, anteil, stamm) = (t.first().and_then(|x| x.parse().ok()).unwrap_or(usize::MAX), t.get(1).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0), t.get(2).and_then(|x| x.parse::<f32>().ok()).unwrap_or(50.0) / 100.0, t.get(3) == Some(&"1"));
        if c >= self.world.clubs.len() { return String::new(); }
        // buy terms of the offer; "ohne" asks to drop them
        let (preis, pflicht) = (t.get(4).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0), t.get(5) == Some(&"1"));
        if key == "ohne" && !self.leihe_ohne_kauf(p, c, pflicht) { return crate::tf!("ui.wm.leihe.ohne_nein", self.world.clubs[c].name.clone()); }
        // the clubs agree, now the player decides (Kai 20.12.)
        if !self.leihe_will(p, c, stamm) { return crate::tf!("ui.leihe.spieler_nein", self.world.players[p].name.clone(), self.world.clubs[c].name.clone()); }
        if self.in_window().is_none() {
            if let Some(g) = self.leihe_weg_grund(p) { return g; }
            let kauf = if key == "ohne" || preis <= 0.0 { 0 } else { 1 + pflicht as u8 };
            let mut n = self.verkauf_neg(p, c, fee);
            (n.fee, n.leihe, n.leih_anteil, n.live.spielzeit) = (fee, Some((0, kauf, preis)), anteil.max(0.01), stamm);
            return self.vormerken(n);
        }
        let r = self.leihe_an(p, c, fee, anteil, stamm);
        if r.is_ok() && key == "ja" { if let Some(l) = self.world.players[p].leihe.as_mut() { l.option = preis; l.pflicht = pflicht; } }
        match r { Ok(()) => crate::tf!("ui.leihe.ok", self.world.players[p].name.clone(), self.world.clubs[c].name.clone()), Err(e) => e }
    }
    /// The monthly report of the players we have out on loan: games, goals, grade and how they grew.
    pub fn leih_bericht(&mut self) {
        if self.feature("leihen") { self.leih_bericht_neu(); return; } // roh
        let weg: Vec<usize> = (0..self.world.players.len()).filter(|&p| self.world.players[p].leihe.as_ref().map_or(false, |l| l.von == self.own) && self.world.players[p].team != self.own as i32 && self.world.players[p].team >= 0).collect();
        if weg.is_empty() { return; }
        let zeilen: Vec<String> = weg.iter().map(|&p| {
            let pl = &self.world.players[p];
            let l = pl.leihe.as_ref().unwrap();
            let entw = if l.start > 0.0 { pl.ovr - l.start } else { 0.0 };
            let note = if pl.rn > 0 { format!("{:.1}", pl.avg_rating()) } else { "–".into() };
            let urteil = crate::inhalt::t(if pl.apps < 3 { "ui.leihe.kaum_spielzeit" } else if entw >= 1.0 { "ui.leihe.waechst" } else { "ui.leihe.spielt" });
            crate::tf!("ui.leihe.bericht_zeile", pl.name.clone(), self.world.clubs[pl.team as usize].name.clone(), pl.apps, pl.goals, note, format!("{:+.0}", crate::wertung::schritt(pl, entw)), urteil)
        }).collect();
        // the change of the text, not his rating
        let karte: Vec<(usize, f32)> = weg.iter().map(|&p| { let pl = &self.world.players[p]; (p, pl.leihe.as_ref().filter(|l| l.start > 0.0).map_or(0.0, |l| crate::wertung::schritt(pl, pl.ovr - l.start))) }).collect();
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), crate::inhalt::t("ui.leihe.bericht_titel"), &zeilen.join(crate::id("\n")), Action::None);
        self.meldung_karte(crate::pages::Art::Talent, crate::id("entwicklung"), karte.into_iter().take(6).collect());
    }
    /// Draw the purchase option of a loaned player.
    pub fn kaufoption(&mut self, p: usize) -> Result<(), String> {
        let Some(l) = self.world.players[p].leihe.clone() else { return Err(crate::inhalt::t("ui.transfer.er_ist_nicht_ausgeliehen").into()) };
        if l.von == self.own || l.option <= 0.0 { return Err(crate::inhalt::t("ui.transfer.es_gibt_keine_kaufoption").into()); }
        if let Some(g) = self.schon_vergeben(p) { return Err(g); }
        if let Some(g) = self.kauf_grund(None, l.option, 0.0, 0.0) { return Err(g); }
        self.world.clubs[l.von].balance += l.option;
        self.book(crate::inhalt::t("ui.game.abloesen_kauf"), -l.option);
        self.transfer_budget -= l.option;
        let season = self.world.season;
        let pl = &mut self.world.players[p];
        pl.leihe = None;
        pl.contract_end = season + contract_years(pl.age) - 1;
        let n = pl.name.clone();
        self.news_eigen(&crate::tf!("ui.transfer.bleibt_fest", n), &crate::tf!("ui.transfer.die_kaufoption_ist_gezogen", money(l.option)));
        Ok(())
    }
    /// Season end: loaned players go back, before contracts run out and before moves of 1 July are carried out.
    pub fn leihen_ende(&mut self) {
        self.leihen_mit_tag(true);
        let season = self.world.season;
        for p in 0..self.world.players.len() {
            let Some(l) = self.world.players[p].leihe.clone() else { continue };
            if l.bis > season || l.bis_tag > 0 || self.leihe_kauf_fremd(p) { continue; }
            self.leihe_endet(p);
            let t = self.world.players[p].team;
            if t >= 0 { self.world.clubs[t as usize].squad.retain(|&x| x != p); }
            self.world.clubs[l.von].squad.push(p);
            self.xi.retain(|&x| x != p);
            let pl = &mut self.world.players[p];
            pl.team = l.von as i32;
            pl.leihe = None;
            self.leihe_heim(p);
        }
    }
    /// The share of the wage bill the own club does not pay because of loans (in and out).
    pub fn leih_entlastung(&self) -> f64 {
        let mut v = 0.0;
        for pl in &self.world.players {
            let Some(l) = &pl.leihe else { continue };
            if pl.team == self.own as i32 && l.von != self.own { v += pl.wage * (1.0 - l.anteil as f64); }
            if l.von == self.own && pl.team != self.own as i32 { v -= pl.wage * (1.0 - l.anteil as f64); }
        }
        v
    }
    /// The yearly wages the own club really pays: the squad's, with our share only for loans (in and out). The wage budget counts these.
    pub fn gehaelter(&self) -> f64 { self.world.wage_bill(self.own) - self.leih_entlastung() }
    pub fn treue_wort(&self, p: usize) -> &'static str { if cw(&self.world.players[p], LOYAL) >= 60.0 { crate::id("treu") } else { crate::inhalt::t("ui.transfer.offen_fuer_neues") } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn medizin_wie_vorlage() {
        let (u, p, a) = medizin(0, 25, 0.5);
        assert_eq!(u, "bestanden");
        assert!((p - 0.07).abs() < 1e-6);
        assert!((a - 0.075).abs() < 1e-6);
        assert_eq!(medizin(0, 25, 0.01).0, "durchgefallen");
        assert_eq!(medizin(0, 25, 0.05).0, "auffaellig");
        assert!(medizin(60, 35, 0.5).1 > 0.15, "injured and old players carry more risk");
    }
    /// kai_josecar 28.12.: the discount comes off the fee, or off the wage when there is no fee; the message says which,
    /// how much, and what the doctors found.
    #[test]
    fn medizin_nachlass_auf_abloese_oder_gehalt() {
        for (fee, lohn, verletzt) in [(10e6, 2e6, 0), (0.0, 2e6, 1), (0.0, 1200.0, 2), (500.0, 900.0, 3)] {
            let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
            c.world.day = 5;
            let own = c.own;
            (c.transfer_budget, c.gehalt_plus, c.world.clubs[own].balance) = (1e9, 1e9, 1e9);
            let p = (0..c.world.players.len()).find(|&p| c.world.players[p].team > 0 && c.world.players[p].youth == 0 && c.neg_grund(p).is_none()).unwrap();
            if fee == 0.0 { let t = c.world.players[p].team as usize; c.world.clubs[t].squad.retain(|&x| x != p); c.world.players[p].team = -1; }
            let pl = &mut c.world.players[p];
            (pl.inj, pl.age) = (60, 36);
            match verletzt { 1 => pl.inj_name = "XY".into(), 2 => pl.profil.verletzungen = vec![(0, 0, "XY".into(), 9)], 3 => pl.profil.verletzungen = vec![(0, 0, "XY".into(), 9); 3], _ => {} } // roh
            let i = c.neg_anlegen(p);
            (c.negs[i].stage, c.negs[i].fee, c.negs[i].wage) = (1, fee, lohn);
            // the draw hangs on the day: the first one with a finding
            while c.vor_unterschrift(i) || c.negs[i].haken != 1 { c.world.day += 1; (c.negs[i].med, c.negs[i].gate, c.negs[i].haken) = (false, true, 0); }
            let m = c.inbox.iter().rev().find(|m| m.action_art() == Some("medizin")).unwrap(); // roh
            let Action::Wahl { optionen, .. } = &m.action else { panic!() };
            let (auf_lohn, alt, neu) = medizin_nachlass(&c.negs[i]).unwrap();
            assert_eq!((auf_lohn, alt), (fee == 0.0, if fee == 0.0 { lohn } else { fee }));
            assert!(neu < alt && neu > alt * 0.7, "{alt} {neu}");
            assert!(optionen[0].1.contains(&money(neu)) && optionen[0].1.contains(&money(alt)), "{}", optionen[0].1);
            assert!(m.body.contains(&c.medizin_grund(p)) && m.body.contains("XY") == (1..3).contains(&verletzt), "{}", m.body);
            // the other club or he agrees on some days: then exactly this is taken off
            let mut ja = false;
            for _ in 0..12 {
                let mut d = c.clone();
                d.negs[i].gate = true;
                d.drama_antwort("medizin", p, "nachverhandeln"); // roh
                if d.negs[i].state != NegState::Rejected { assert_eq!((d.negs[i].fee, d.negs[i].wage), if auf_lohn { (fee, neu) } else { (neu, lohn) }); ja = true; break; }
                c.world.day += 1;
            }
            assert!(ja);
        }
    }
    #[test]
    fn mindestpreis_haelt_billige_angebote_ab() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let sq = c.squad();
        for &p in &sq { c.world.players[p].listed = true; c.world.players[p].profil.mindestpreis = c.world.players[p].value * 10.0; }
        for _ in 0..30 { c.angebote_woche(); for _ in 0..7 { c.world.day += 1; } }
        assert!(!c.inbox.iter().any(|m| matches!(m.action, Action::TransferOffer { .. })), "no offer below the minimum price reaches the person");
        for &p in &sq { c.world.players[p].profil.mindestpreis = 0.0; }
        for _ in 0..30 { c.angebote_woche(); for _ in 0..7 { c.world.day += 1; } }
        assert!(c.inbox.iter().any(|m| matches!(m.action, Action::TransferOffer { .. })), "without a minimum price offers come");
    }
    #[test]
    fn doppeltes_senden_wirkt_einmal() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let other = (1..c.world.clubs.len()).find(|&k| c.world.clubs[k].squad.len() > 22).unwrap();
        let p = *c.world.clubs[other].squad.iter().min_by(|a, b| c.world.players[**a].ovr.partial_cmp(&c.world.players[**b].ovr).unwrap()).unwrap();
        let i = c.open_neg(p).unwrap();
        c.negs[i].fee = round_money(c.negs[i].ask * 0.93);
        c.submit_neg(i);
        let (runde, geduld, text) = (c.negs[i].ph.as_ref().unwrap().runde, c.negs[i].ph.as_ref().unwrap().geduld, c.negs[i].text.clone());
        if c.negs[i].state == NegState::Counter && c.negs[i].stage == 0 {
            c.submit_neg(i);
            assert_eq!((c.negs[i].ph.as_ref().unwrap().runde, c.negs[i].ph.as_ref().unwrap().geduld, c.negs[i].text.clone()), (runde, geduld, text));
        }
        // Fabian 24.11.: contract talks with our own players are always possible, years before the end too
        let own = c.squad()[0];
        c.world.players[own].contract_end = c.world.season + 4;
        let r = c.open_neg(own); assert!(r.is_ok(), "{:?}", r.err());
    }
    /// Reddit 15.12.: one of our players as part of the fee; worth more to a club that needs him, the money part is
    /// what is left, and he joins the selling club when the deal is signed.
    #[test]
    fn spieler_im_tausch() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.transfer_budget = 1e9;
        let other = (1..c.world.clubs.len()).find(|&k| c.world.clubs[k].squad.len() > 22).unwrap();
        let p = c.world.clubs[other].squad[0];
        let i = c.neg_anlegen(p);
        let ohne = c.klausel_kv(&c.negs[i]);
        let q = *c.squad().iter().max_by(|a, b| c.world.players[**a].value.partial_cmp(&c.world.players[**b].value).unwrap()).unwrap();
        c.negs[i].mit = Some(q);
        let tw = c.tauschwert(&c.negs[i]);
        assert!(tw > c.world.players[q].value * 0.4 && tw < c.world.players[q].value * 1.1, "{tw}");
        assert!((c.klausel_kv(&c.negs[i]) - ohne - tw).abs() < 1.0, "the player counts like money in the offer");
        // a player worth more than the asking price: the club pays nothing back
        c.neg_einig(i, -1e6);
        assert!(c.negs[i].stage == 1 && c.negs[i].fee == 0.0);
        c.tausch_vollziehen(p, q);
        assert_eq!(c.world.players[q].team, other as i32);
        assert!(c.world.clubs[other].squad.contains(&q) && !c.squad().contains(&q));
    }
    /// Fabian 23.11.: a loan request with duration and an obligation to buy; a regular says no, a fringe player yes;
    /// at the end day the obligation buys him, without it he goes back.
    #[test]
    fn leihanfrage_mit_kaufpflicht() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.transfer_budget = 1e9;
        let other = (1..c.world.clubs.len()).find(|&k| c.world.clubs[k].squad.len() > 22).unwrap();
        let mut sq = c.world.clubs[other].squad.clone();
        sq.sort_by(|a, b| c.world.players[*b].ovr.partial_cmp(&c.world.players[*a].ovr).unwrap());
        assert!(c.leihanfrage(sq[0], 24, 0).is_err(), "the best player is not loaned out for two years");
        let (rand, rand2) = (sq[sq.len() - 1], sq[sq.len() - 2]);
        let geld = c.transfer_budget;
        for (p, kauf) in [(rand, 2), (rand2, 0)] {
            c.world.clubs[0].level = c.world.players[p].ovr;
            let i = c.leihanfrage(p, 6, kauf).unwrap();
            assert!(c.world.players[p].team == other as i32 && c.negs[i].stage == 0, "the request alone settles nothing");
            assert!(c.leihanfrage(p, 6, kauf).is_err(), "one talk at a time");
            let ask = c.negs[i].ask;
            c.neg_einig(i, ask);
            assert!(c.world.players[p].team == other as i32 && c.negs[i].stage == 1, "then the player has his say");
            c.leihe_spieler(i, true);
            assert!(c.negs[i].state == NegState::Accepted, "{}", c.negs[i].text);
            assert!(c.mensch.versprechen.iter().any(|v| v.pid == p), "the promised playing time counts");
        }
        assert!(c.transfer_budget < geld);
        assert_eq!(c.world.players[rand].team, 0);
        c.world.day += 190;
        c.leihen_tag();
        assert!(c.world.players[rand].leihe.is_none() && c.world.players[rand].team == 0, "obligation: he stays");
        assert_eq!(c.world.players[rand2].team, other as i32, "without: back to his club");
    }
    /// Kai 23.12.: the request window names what the loan costs, and exactly that is booked, for every length and buy
    /// clause; of a player we hardly know it shows a range only.
    #[test]
    fn leihanfrage_angezeigt_ist_verbucht() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.transfer_budget = 1e9;
        let other = (1..c.world.clubs.len()).find(|&k| c.world.clubs[k].squad.len() > 22).unwrap();
        let p = *c.world.clubs[other].squad.iter().min_by(|a, b| c.world.players[**a].ovr.partial_cmp(&c.world.players[**b].ovr).unwrap()).unwrap();
        c.world.clubs[0].level = c.world.players[p].ovr;
        { let pl = &mut c.world.players[p]; (pl.age, pl.value, pl.wage) = (30, 4.3e6, 7.3e5); }
        for (monate, kauf) in [6, 12, 18, 24].into_iter().flat_map(|m| [0, 1, 2].map(|k| (m, k))) {
            let mut n = c.clone();
            n.world.players[p].know = 1.0;
            let zeilen = n.leih_kosten_zeilen(p, monate, kauf);
            let i = n.leihanfrage(p, monate, kauf).unwrap();
            assert!(n.negs[i].text.contains(&zeilen[1]), "{}", n.negs[i].text);
            let (kasse, ask) = (n.transfer_budget, n.negs[i].ask);
            n.neg_einig(i, ask);
            n.leihe_spieler(i, true);
            let l = n.world.players[p].leihe.clone().expect("he comes");
            let fee = kasse - n.transfer_budget;
            assert!(fee > 0.0 && zeilen[0] == crate::tf!("ui.leihe.kosten_gebuehr", money(fee)), "{zeilen:?} {fee}");
            assert!(zeilen[1].contains(&format!("{:.0} %", l.anteil * 100.0)) && zeilen[1].contains(&money(7.3e5 * l.anteil as f64)), "{zeilen:?}");
            assert!((l.option > 0.0) == (kauf > 0) && l.pflicht == (kauf == 2) && (kauf == 0 || zeilen[2].contains(&money(l.option))), "{zeilen:?} {l:?}");
            let m = n.inbox.iter().find(|m| m.title == crate::tf!("vhd.titel.loan", n.world.players[p].name.clone())).unwrap();
            assert!(m.body.contains(&zeilen[1]) && m.body.contains(&money(fee)), "{}", m.body);
            // hardly known: every amount is a range, in the first words of the club too
            c.world.players[p].know = 0.0;
            assert!(c.sicht(p) < 5);
            let grob = c.leih_kosten_zeilen(p, monate, kauf);
            assert!(grob[0].contains('–') && grob[1].contains('–') && (kauf == 0 || grob[2].contains('–')) && grob[1] != zeilen[1], "{grob:?}");
            let mut u = c.clone();
            let i = u.leihanfrage(p, monate, kauf).unwrap();
            assert!(u.negs[i].text.contains(&grob[1]), "{}", u.negs[i].text);
        }
    }
    /// Octoh 14.12.: a young talent comes on loan only without a buy clause; nobody leaves a club without cover.
    #[test]
    fn leihanfrage_talent_und_ersatz() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.transfer_budget = 1e9;
        let other = (1..c.world.clubs.len()).find(|&k| c.world.clubs[k].squad.len() > 22).unwrap();
        let mut sq = c.world.clubs[other].squad.clone();
        sq.sort_by(|a, b| c.world.players[*b].ovr.partial_cmp(&c.world.players[*a].ovr).unwrap());
        sq.retain(|&q| c.world.players[q].youth == 0);
        let (talent, alter) = (sq[sq.len() - 1], sq[sq.len() - 2]);
        let lv = c.world.clubs[other].level;
        { let pl = &mut c.world.players[talent]; pl.age = 19; pl.pot = lv + 5.0; pl.ovr = pl.ovr.min(pl.pot - 10.0); }
        { let pl = &mut c.world.players[alter]; pl.age = 30; pl.pot = pl.ovr; }
        assert!(c.leih_talent(talent, other) && !c.leih_talent(alter, other));
        let e = c.leihanfrage(talent, 12, 1).unwrap_err();
        assert_eq!(e, crate::tf!("ui.leihe.anfrage_talent", c.world.clubs[other].name.clone(), c.world.players[talent].name.clone()));
        assert!(c.leihanfrage(talent, 12, 0).is_ok(), "without a buy clause the club lends him");
        // the last healthy players of a position: the club cannot spare him
        let g = crate::kimarkt::gruppe(&c.world.players[alter].pos);
        for q in c.world.clubs[other].squad.clone() { if q != alter && crate::kimarkt::gruppe(&c.world.players[q].pos) == g { c.world.players[q].inj = 100; } }
        let e = c.leihanfrage(alter, 6, 2).unwrap_err();
        assert_eq!(e, crate::tf!("ui.leihe.anfrage_ersatz", c.world.clubs[other].name.clone(), c.world.players[alter].name.clone()));
    }
    /// Kai 20.12.: a small club neither pays a star's whole wage nor gets him; its offer names the club.
    #[test]
    fn leihe_kleiner_verein_lohn_und_lust() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.world.day = 10;
        let p = *c.squad().iter().max_by(|a, b| c.world.players[**a].ovr.partial_cmp(&c.world.players[**b].ovr).unwrap()).unwrap();
        let klein = (1..c.world.clubs.len()).filter(|&k| c.world.erste_von(k).is_none() && !c.world.clubs[k].squad.is_empty())
            .min_by(|a, b| c.world.clubs[*a].level.partial_cmp(&c.world.clubs[*b].level).unwrap()).unwrap();
        assert!(c.leih_lohn_traegt(p, klein) < 1.0, "a small club cannot carry a star's whole wage");
        assert!(!c.leihe_denkbar(p, klein, true), "our best player would never go there");
        let r = c.leihe_antwort(&format!("{klein}:0:50:1"), p, "ja");
        assert_eq!(c.world.players[p].team, c.own as i32, "he stays: {r}");
        c.leihangebot_senden(p, klein, 1.0, false);
        assert_eq!(c.inbox[0].vereine, vec![klein]);
        let anteil: f32 = match &c.inbox[0].action { Action::Wahl { art, .. } => art.split(':').nth(3).unwrap().parse().unwrap(), _ => panic!() };
        assert!(anteil <= c.leih_lohn_traegt(p, klein) * 100.0 + 0.5, "share {anteil}");
    }
    #[test]
    fn leihe_hin_und_zurueck() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.transfer_budget = 1e9;
        let other = (1..c.world.clubs.len()).find(|&k| c.world.clubs[k].squad.len() > 22).unwrap();
        let p = *c.world.clubs[other].squad.iter().min_by(|a, b| c.world.players[**a].ovr.partial_cmp(&c.world.players[**b].ovr).unwrap()).unwrap();
        c.leihe_holen(p).unwrap();
        assert_eq!(c.world.players[p].team, 0);
        assert!(c.leih_entlastung() > 0.0);
        assert_eq!(c.open_neg(p).err().as_deref(), Some(crate::inhalt::t("ui.abf.leihe")), "no new contract for a borrowed player");
        c.leihen_ende();
        assert_eq!(c.world.players[p].team, other as i32, "back at the end of the season");
        assert!(c.world.players[p].leihe.is_none());
    }
}

#[cfg(test)]
mod sperre_tests {
    use crate::game::*;
    /// "Not for sale" (mysteini 26.12.): no bids, swaps, late loan requests, clauses or pre-contracts, until he is listed again.
    #[test]
    fn unverkaeuflich_ohne_angebote() {
        let mut c = Career::new(crate::world::testwelt(5), 2, "Test");
        let season = c.world.season;
        // everybody is a bargain on the list, with a cheap clause and an ending contract
        for p in c.squad() { let pl = &mut c.world.players[p]; (pl.listed, pl.contract_end, pl.profil.klauseln.ausstieg) = (true, season, pl.value * 0.5); }
        let wege = |mut c: Career| {
            c.world.day = 41;
            for _ in 0..6 { c.angebote_woche(); c.world.day += 7; }
            for _ in 0..3 { c.deadline_stunde(); }
            c.world.day = 231;
            for _ in 0..8 { c.vorvertraege_woche(); c.world.day += 7; }
            let eigen = c.own as i32;
            let gebote = c.inbox.iter().filter(|m| match &m.action { Action::TransferOffer { .. } => true, Action::Wahl { art, .. } => art.starts_with("dl:") || art.starts_with("klauselfall"), _ => false }).count();
            (gebote, c.vorvertraege.iter().filter(|v| v.von as i32 == eigen).count())
        };
        let (g, v) = wege(c.clone());
        assert!(g > 0 && v > 0, "without the mark they come: {g} {v}");
        c.unverkaeuflich = c.squad().iter().map(|&p| c.world.players[p].id).collect();
        assert_eq!(wege(c.clone()), (0, 0));
        let p = c.squad()[3];
        c.world.day = 10;
        assert!(c.tausch_sperre(p, 1).is_some_and(|g| g == c.verkauf_gesperrt(p).unwrap()), "no swap either");
        c.wieder_verkaeuflich(p);
        assert!(c.verkauf_gesperrt(p).is_none() && c.unverkaeuflich.len() == c.squad().len() - 1);
        // a save from before knows neither the mark nor the job filter
        let mut alt = serde_json::to_value(&c).unwrap();
        alt.as_object_mut().unwrap().remove("unverkaeuflich").unwrap();
        for k in ["job_auto", "job_ligen", "job_vereine", "job_gehalt_min"] { alt["privat"].as_object_mut().unwrap().remove(k).unwrap(); }
        let alt: Career = serde_json::from_value(alt).unwrap();
        assert!(alt.unverkaeuflich.is_empty() && !alt.privat.job_auto);
    }
    /// Fabian 24.11.: a new signing or a loan player cannot be sold, listed or bid for before the next window.
    #[test]
    fn frisch_gewechselt_und_leihe_gesperrt() {
        let w = crate::world::testwelt(5);
        let mut c = Career::new(w, 2, "Test");
        c.world.day = 10; // summer window
        let p = c.squad()[3];
        assert!(c.verkauf_gesperrt(p).is_none(), "a player who was there before the window is free");
        let abs = c.abs();
        c.world.players[p].joined = abs;
        let g = c.verkauf_gesperrt(p).expect("a signing of this window is locked");
        assert!(!g.is_empty());
        // listed anyway: the weekly offers take him off the list and never make an offer for him
        c.world.players[p].listed = true;
        for _ in 0..3 { c.angebote_woche(); }
        assert!(!c.world.players[p].listed);
        assert!(!c.inbox.iter().any(|m| matches!(m.action, Action::TransferOffer { pid, .. } if pid == p)));
        // the next window opens: free again
        c.world.day = crate::world::WINDOWS[1].0;
        assert!(c.verkauf_gesperrt(p).is_none(), "from the next window he can go");
        // a loan player stays locked
        let q = c.squad()[4];
        c.world.players[q].leihe = Some(crate::transfer::Leihe { von: 0, bis: c.world.season, anteil: 0.5, option: 0.0, spielzeit: false, grund: String::new(), start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0 });
        assert!(c.verkauf_gesperrt(q).is_some());
        // another club's new signing cannot be bid for
        let fremd = (0..c.world.players.len()).find(|&x| c.world.players[x].team >= 0 && c.world.players[x].team != c.own as i32).unwrap();
        c.world.players[fremd].joined = c.abs();
        assert!(c.open_neg(fremd).is_err());
        // Fabian 24.11. (Tah): a player we sell is locked at his new club too
        let r = c.squad()[6];
        let k = (0..c.world.clubs.len()).find(|&k| k != c.own).unwrap();
        c.sell(r, k, 1e6);
        assert!(c.verkauf_gesperrt(r).is_some(), "sold today, cannot move on this window");
    }
}

#[cfg(test)]
mod frist_tests {
    use crate::game::*;
    /// Fabian 24.11.: near the end of the window no deadline goes past it; on its last day the answer comes today.
    #[test]
    fn fristen_enden_mit_dem_fenster() {
        let w = crate::world::testwelt(5);
        let mut c = Career::new(w, 2, "Test");
        let (a, b) = crate::world::WINDOWS[0];
        // Fabian 24.11.: the summer window opens on 1 July and runs on through August
        c.world.day = a + 1;
        assert_eq!(crate::date::ymd(1, a), (2027, 7, 1));
        assert!(c.in_window().is_some() && c.frist(4) == 4 && !c.deadline());
        let p0 = (0..c.world.players.len()).find(|&x| c.world.players[x].team >= 0 && c.world.players[x].leihe.is_none()).unwrap();
        c.world.players[p0].joined = c.abs();
        c.world.day = 41;
        assert!(c.verkauf_gesperrt(p0).is_some(), "signed in July, still locked in August: one window");
        // Fabian 24.11.: deadline day is 31 August, on 1 September the window is shut
        assert_eq!(crate::date::ymd(0, b), (2026, 8, 31));
        c.world.day = b + 1;
        assert!(c.in_window().is_none(), "1 September: closed");
        c.world.day = a + 1;
        assert_eq!(c.frist(4), 4);
        c.world.day = b - 1;
        assert_eq!(c.frist(4), 1, "one day left: one day");
        c.world.day = b;
        assert_eq!(c.frist(4), 0, "deadline day: today");
        assert!(!c.frist_text(0).is_empty() && c.frist_text(0) != c.frist_text(1));
        // an offer sent in the last hour of deadline day is answered at once, not left lying
        c.verhandlungstempo = 2;
        c.dl_stunde = 12;
        let p = (0..c.world.players.len()).find(|&x| c.world.players[x].team >= 0 && c.world.players[x].team != c.own as i32 && c.world.players[x].joined == 0 && c.world.players[x].leihe.is_none()).unwrap();
        if let Ok(i) = c.open_neg(p) {
            c.submit_neg(i);
            assert_eq!(c.negs[i].liegt_bis, 0, "nothing lies on the table past the window");
        }
        // outside the window the full time stays
        c.world.day = b + 5;
        assert_eq!(c.frist(4), 4);
    }
}

impl Career {
    /// Talks about a player who has meanwhile joined another club end at once (Fabian 24.11.: Kostoulas went to
    /// Thessaloniki and a day later still accepted our offer). Also the club offers for him in the inbox. Returns
    /// whether any talks ended.
    pub fn negs_pruefen(&mut self) -> bool {
        let mut ende = false;
        for i in 0..self.negs.len() {
            let n = &self.negs[i];
            if n.stage >= 2 || n.renew || n.verkauf { continue; }
            let p = n.pid;
            let jetzt = self.world.players[p].team;
            // pre-contract talks of older saves were opened without his club
            let unbekannt = n.verein == i32::MIN || n.vorvertrag && n.verein < 0;
            // a pre-contract needs a contract that runs out: he has signed a new one where he is
            let verlaengert = n.vorvertrag && (self.world.players[p].contract_end > self.world.season || self.world.day < crate::termine::AB_TAG);
            if unbekannt { self.negs[i].verein = jetzt; }
            // a swap in answer to a bid also ends when our player has left
            let tausch = if self.negs[i].gegentausch() { self.tausch_hindernis(&self.negs[i]) } else { None };
            // or he has signed for another club for a later window
            let vergeben = self.fester_wechsel(p).filter(|w| w.nach != self.own && jetzt >= 0).and_then(|_| self.schon_vergeben(p));
            if (unbekannt || jetzt == self.negs[i].verein) && !verlaengert && tausch.is_none() && vergeben.is_none() { continue; }
            let name = self.world.players[p].name.clone();
            let neu = if jetzt >= 0 { self.world.clubs[jetzt as usize].name.clone() } else { crate::inhalt::t("ui.wort.vereinslos").to_string() };
            let nn = &mut self.negs[i];
            nn.stage = 2;
            nn.state = NegState::Rejected;
            nn.liegt_bis = 0;
            nn.text = tausch.or(vergeben).unwrap_or_else(|| crate::tf!("ui.neg.weggeschnappt", name.clone(), neu.clone()));
            let t = nn.text.clone();
            nn.verlauf.push((2, t.clone()));
            self.neg_msg(p, &crate::tf!("ui.neg.weggeschnappt_titel", name), &t);
            ende = true;
        }
        ende
    }
}

#[cfg(test)]
mod julileihe_tests {
    use crate::game::*;
    /// A loan agreed in July is for the season that begins, whose end it lasts to; one from winter ends with its own.
    #[test]
    fn leihe_im_juli_gilt_fuer_die_neue_saison() {
        for (season, tag, bleibt) in [(1, 6, true), (0, 191, false)] {
            let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
            (c.world.season, c.world.day) = (season, tag);
            for k in &mut c.world.clubs { k.balance = 1e9; }
            let (p, q) = (c.squad()[5], c.squad()[6]);
            let ki = c.world.clubs[2].squad[18];
            for x in [p, q, ki] { c.world.players[x].contract_end = c.world.season + 3; }
            c.leihe_an(p, 1, 0.0, 1.0, false).unwrap();
            c.world.an_partner(ki, 2, 3, false);
            c.marktstatus_pruefen();
            for t in 0..20 { c.ki_leihen_tag(c.abs() + t); }
            let weg: Vec<usize> = (0..c.world.players.len()).filter(|&x| c.world.players[x].leihe.is_some()).collect();
            assert!(weg.len() > 2, "AI clubs lend as well");
            assert!(weg.iter().all(|&x| c.world.players[x].leihe.as_ref().unwrap().bis == season && c.world.players[x].contract_end >= season));
            c.world.season = 0;
            c.leihen_ende(); // the first season's end
            for x in [p, ki] { assert_eq!(c.world.players[x].leihe.is_some(), bleibt, "day {tag}"); }
            c.world.players[q].contract_end = 0;
            c.world.season = season;
            assert_eq!(c.leihe_an(q, 1, 0.0, 1.0, false).is_err(), bleibt, "his contract has to last as long");
        }
    }
}

#[cfg(test)]
mod weggeschnappt_tests {
    use crate::game::*;
    /// A player we negotiate for joins another club: the talks end with a message, and nothing is signed later.
    #[test]
    fn verhandlung_endet_wenn_er_woanders_unterschreibt() {
        let w = crate::world::World::load(include_str!("../assets/world.json"), 7);
        let mut c = Career::new(w, 1, "Test");
        c.world.day = 5;
        let p = (0..c.world.players.len()).find(|&x| c.world.players[x].team >= 0 && c.world.players[x].team != c.own as i32 && c.world.players[x].ovr < 70.0 && c.world.players[x].leihe.is_none()).unwrap();
        let Ok(i) = c.open_neg(p) else { return };
        assert!(!c.negs_pruefen(), "nothing moved yet");
        // he moves to a third club
        let von = c.world.players[p].team as usize;
        let dritter = (0..c.world.clubs.len()).find(|&k| k != von && k != c.own).unwrap();
        c.world.clubs[von].squad.retain(|&x| x != p);
        c.world.clubs[dritter].squad.push(p);
        c.world.players[p].team = dritter as i32;
        assert!(c.negs_pruefen());
        assert_eq!(c.negs[i].stage, 2);
        assert!(c.inbox.iter().any(|m| m.body.contains(&c.world.players[p].name)));
    }
}

#[cfg(test)]
mod unverkaeuflich {
    /// Fabian 29.11.: almost everyone can be bought with the right offer; only a few real exceptions say no.
    #[test]
    fn fast_jeder_ist_zu_haben() {
        let c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        let fremde: Vec<usize> = (0..c.world.players.len()).filter(|&p| { let pl = &c.world.players[p]; pl.team >= 0 && pl.team != c.own as i32 && pl.youth == 0 }).collect();
        let nein = fremde.iter().filter(|&&p| c.unverkaeuflich_grund(p).is_some()).count();
        let teuer_n = fremde.iter().filter(|&&p| c.unverkaeuflich_grund(p).is_none() && c.verkaufsbereitschaft(p) < 0.25).count();
        eprintln!("{nein} of {} unsellable, {teuer_n} key men at a premium", fremde.len());
        assert!((nein as f32) < fremde.len() as f32 * 0.08, "{nein} of {} unsellable", fremde.len());
        // a key man is expensive, not a no
        let teuer = fremde.iter().copied().find(|&p| c.unverkaeuflich_grund(p).is_none() && c.verkaufsbereitschaft(p) < 0.25).expect("a key man");
        assert!(c.can_open(teuer).is_ok() || c.kaderregel_verstoss(c.own, teuer).is_some() || c.player_rep(teuer) - c.club().rep > 45.0);
        assert!(c.ask_price(teuer) > c.world.players[teuer].value * 1.3, "well above his value");
    }
}

#[cfg(test)]
mod protest {
    /// Fabian 30.11.: offers that run out together take a protest one step, the next step comes two weeks later at the
    /// earliest, and a full protest costs no more team spirit.
    #[test]
    fn protest_steigt_hoechstens_alle_zwei_wochen() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = 100;
        let p = c.squad()[0];
        c.world.players[p].ps.wb = 90.0;
        c.streik_pruefen(p);
        c.streik_pruefen(p);
        assert_eq!(c.world.players[p].ps.streik, 1, "two offers on one day are one step");
        for soll in [2, 3] { c.world.day += super::STREIK_PAUSE; c.streik_pruefen(p); assert_eq!(c.world.players[p].ps.streik, soll); }
        let vorher = c.mensch.teamgeist;
        c.world.day += super::STREIK_PAUSE;
        c.streik_pruefen(p);
        assert_eq!(c.mensch.teamgeist, vorher);
    }
}
