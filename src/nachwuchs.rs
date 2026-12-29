//! Young players (Fabian 01.12.): the ups and downs of the own talents (a leap or a standstill over some weeks, always with
//! a reason from his situation) and loans with feedback: matches, grades and the host coach's verdict every month, growth
//! by playing time and level, a recall when he does not play, a summary at the end. Numbers in nachwuchs.toml.
use crate::game::*;
use crate::mensch::{cw, zufall, PROF};
use crate::regeln::{f, wert};
use serde::{Deserialize, Serialize};

fn k(p: &str) -> f32 { f("nachwuchs", p) } // roh
fn reihe(p: &str) -> Vec<f32> { wert("nachwuchs", p).as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect() } // roh

fn zahl(x: f32) -> String { let s = format!("{x:.1}"); if crate::inhalt::sprache() == crate::inhalt::Sprache::De { s.replace('.', ",") } else { s } }

/// Matches of the club and of the player at a point of a loan.
#[derive(Serialize, Deserialize, Clone, Copy, Default, Debug)]
pub struct Stand { pub spiele: u32, pub apps: u16, pub goals: u16, pub rsum: f32, pub rn: u16, pub ovr: f32 }
/// What the young-player module keeps per player (in Ent).
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Nw {
    /// 0 steady, 1 leap, 2 standstill; since and until (abs day), the reason (key of ui.nw.grund).
    pub kurve: u8,
    pub seit: u32,
    pub bis: u32,
    pub grund: String,
    /// The last one that ended: what it was, when, the change of the potential.
    pub ende: Option<(u8, u32, f32)>,
    /// Factor on this week's growth (0 = none set).
    pub faktor: f32,
    /// On loan: the team's and his figures at the start of the loan and at the last report.
    pub leih_start: Option<Stand>,
    pub leih_monat: Stand,
    /// The team's matches and his appearances already looked at (weekly).
    pub leih_woche: Stand,
    pub gefragt: u32,
    /// The academy team he came from (17, 19): back there after the loan while young enough.
    pub jugend: u8,
}
impl Nw { pub fn wachstum(&self) -> f32 { if self.faktor > 0.0 { self.faktor } else { 1.0 } } }

impl Career {
    /// Our players at other clubs on loan.
    pub(crate) fn verliehene(&self) -> Vec<usize> {
        (0..self.world.players.len()).filter(|&p| { let pl = &self.world.players[p]; pl.leihe.as_ref().is_some_and(|l| l.von == self.own) && pl.team >= 0 && pl.team != self.own as i32 }).collect()
    }
    /// The situation that makes a leap (art 1) or a standstill (art 2) likelier for him, None for plain chance.
    fn nw_lage(&self, p: usize, art: u8) -> Option<&'static str> {
        let pl = &self.world.players[p];
        let hat = |m: &str| pl.ent.merkmale.iter().any(|x| x == m);
        let (spaet, frueh, prof) = (hat("spaetzuender"), hat("fruehentwickler"), cw(pl, PROF)); // roh
        let quote = self.leih_quote(p);
        let v: Vec<(bool, &'static str)> = if art == 1 {
            vec![(spaet && pl.age >= 18, "spaet"), (frueh && pl.age <= 16, "frueh"), (quote.is_some_and(|q| q >= k("leihe.viel_ab")), "leihe"), (pl.ps.gast, "gast"), // roh
                (pl.ps.mentor.is_some(), "mentor"), (prof >= k("kurve.prof_hoch"), "fleiss"), (pl.morale >= k("kurve.moral_hoch"), "moral")] // roh
        } else {
            vec![(spaet && pl.age <= 17, "spaet"), (frueh && pl.age >= 17, "frueh"), (quote.is_some_and(|q| q <= k("leihe.kaum_bis")), "leihe"), // roh
                (pl.youth > 0 && self.schule.get(&pl.id) == Some(&1), "schule"), (pl.morale <= k("kurve.moral_tief"), "moral"), // roh
                (pl.youth == 19 && pl.ps.ohne_spiel >= 3, "spielzeit"), (prof <= k("kurve.prof_tief"), "fleiss"), (pl.age as f32 <= k("kurve.wachstum_bis"), "wachstum")] // roh
        };
        let v: Vec<&'static str> = v.into_iter().filter(|x| x.0).map(|x| x.1).collect();
        if v.is_empty() { return None; }
        Some(v[(zufall(&["nw_grund", &pl.id.to_string(), &self.abs().to_string()]) * v.len() as f32) as usize % v.len()]) // roh
    }
    /// Share of the club's matches since the last report he played in on loan (None before the first match).
    fn leih_quote(&self, p: usize) -> Option<f32> {
        let nw = &self.world.players[p].ent.nw;
        nw.leih_start?;
        let n = nw.leih_woche.spiele.saturating_sub(nw.leih_monat.spiele);
        (n > 0).then(|| (self.world.players[p].apps.saturating_sub(nw.leih_monat.apps) as f32 / n as f32).min(1.0))
    }
    fn liga_spiele(&self, c: usize) -> u32 { self.world.table(self.world.clubs[c].league).iter().find(|r| r.club == c).map_or(0, |r| r.p) }

    /// Once a week, before the development: leaps and standstills begin and end, the loan figures and the growth factors.
    pub fn nachwuchs_woche(&mut self) {
        let (kurven, leihen, abs) = (self.feature("nachwuchs"), self.feature("leihen"), self.abs()); // roh
        let weg = self.verliehene();
        if leihen { for &p in &weg { self.leih_woche(p); } }
        let eigene: Vec<usize> = self.world.clubs[self.own].squad.clone();
        for p in eigene.into_iter().chain(weg.iter().copied()) {
            let leih = self.world.players[p].team != self.own as i32;
            let dabei = kurven && (self.world.players[p].youth > 0 || leih && self.world.players[p].age as f32 <= k("kurve.alter_bis"));
            let mut fa = 1.0;
            if dabei { self.kurve_woche(p, abs); fa = match self.world.players[p].ent.nw.kurve { 1 => k("kurve.schub_faktor"), 2 => k("kurve.stillstand_faktor"), _ => 1.0 }; }
            else { self.world.players[p].ent.nw.kurve = 0; }
            if leih && leihen { fa *= self.leih_faktor(p); }
            self.world.players[p].ent.nw.faktor = if fa == 1.0 { 0.0 } else { fa };
        }
    }
    fn kurve_woche(&mut self, p: usize, abs: u32) {
        let id = self.world.players[p].id.to_string();
        let tag = abs.to_string();
        let z = |s: &str| zufall(&["nw", s, &id, &tag]); // roh
        let nw = self.world.players[p].ent.nw.clone();
        let tief = (2..=3).contains(&self.world.players[p].ent.phase);
        if nw.kurve > 0 {
            // a slump or a crisis ends a leap at once
            if abs < nw.bis && !(nw.kurve == 1 && tief) { return; }
            let schub = nw.kurve == 1;
            let pp = reihe("kurve.pot_punkte");
            let pl = &mut self.world.players[p];
            let vor = pl.pot;
            if z("pot") < k(if schub { "kurve.schub_pot_chance" } else { "kurve.stillstand_pot_chance" }) { // roh
                let d = pp[0] + (z("punkte") * (pp[1] - pp[0] + 1.0)).floor(); // roh
                // never below what he is, and a leap never lowers someone already above the ceiling
                pl.pot = if schub { (pl.pot + d).min(k("kurve.pot_decke")).max(vor) } else { (pl.pot - d).max(pl.ovr + 1.0).min(vor) };
            }
            pl.ent.nw.kurve = 0;
            pl.ent.nw.ende = Some((nw.kurve, abs, pl.pot - vor));
            return;
        }
        if nw.ende.is_some_and(|e| abs < e.1 + k("kurve.pause_wochen") as u32 * 7) || self.world.players[p].pot - self.world.players[p].ovr < 2.0 { return; }
        for (art, n) in [(1u8, "schub"), (2, "stillstand")] { // roh
            if art == 1 && tief { continue; }
            let lage = self.nw_lage(p, art);
            if z(n) >= k(&format!("kurve.{n}_chance")) * if lage.is_some() { k("kurve.grund_mal") } else { 1.0 } { continue; } // roh
            let d = reihe(&format!("kurve.{n}_dauer")); // roh
            let wochen = (d[0] + z("dauer") * (d[1] - d[0])).round() as u32; // roh
            let nw = &mut self.world.players[p].ent.nw;
            nw.kurve = art;
            nw.seit = abs;
            nw.bis = abs + wochen * 7;
            nw.grund = lage.unwrap_or("zufall").into(); // roh
            if art == 1 { self.schub_punkte(p); }
            break;
        }
    }
    /// A leap shows at once: some points on the abilities his position needs most, never above his potential.
    fn schub_punkte(&mut self, p: usize) {
        let pl = &mut self.world.players[p];
        if pl.attrs.len() != 25 { return; }
        let pos = crate::pesdb::pos_index(&pl.pos);
        let gewicht = crate::pesdb::wvec(pos);
        let mut kand: Vec<usize> = (0..25).filter(|&i| gewicht[i] > 0.0 && !crate::pesdb::tw_fremd(i, pos)).collect();
        kand.sort_by(|a, b| gewicht[*b].total_cmp(&gewicht[*a]));
        kand.truncate(6);
        for n in 0..k("kurve.schub_punkte") as usize {
            if kand.is_empty() || pl.ovr >= pl.pot { break; }
            let i = kand[n % kand.len()];
            pl.attrs[i] = (pl.attrs[i] + 1.0).min(99.0);
            pl.ovr = crate::pesdb::ovr(&pl.attrs, pos).clamp(30.0, 99.0);
        }
        pl.pot = pl.pot.max(pl.ovr);
    }
    /// The state as a line: "leap: mentor" (None when steady).
    pub fn kurve_text(&self, p: usize) -> Option<String> {
        let nw = &self.world.players[p].ent.nw;
        if nw.kurve == 0 || !self.feature("nachwuchs") { return None; } // roh
        Some(crate::tf!(&format!("ui.nw.kurve.{}", nw.kurve), crate::inhalt::t(&format!("ui.nw.grund.{}.{}", nw.kurve, nw.grund)))) // roh
    }
    /// The lines of the monthly academy report: what began and what ended in the last month.
    pub fn kurven_bericht(&self, jung: &[usize]) -> Vec<String> {
        if !self.feature("nachwuchs") { return vec![]; } // roh
        let abs = self.abs();
        let mut v = vec![];
        for &p in jung {
            let pl = &self.world.players[p];
            let nw = &pl.ent.nw;
            if nw.kurve > 0 && abs < nw.seit + 31 { v.push(format!("{}: {}", pl.name, self.kurve_text(p).unwrap_or_default())); } // roh
            else if let Some((art, _, pot)) = nw.ende.filter(|e| nw.kurve == 0 && abs < e.1 + 31) {
                let art = if pot > 0.0 { "plus" } else if pot < 0.0 { "minus" } else if art == 1 { "schub" } else { "stillstand" }; // roh
                v.push(crate::tf!(&format!("ui.nw.ende.{art}"), pl.name)); // roh
            }
        }
        v.truncate(8);
        v
    }

    // ------------------------------------------------------------ loans
    fn stand(&self, p: usize, c: usize) -> Stand {
        let pl = &self.world.players[p];
        Stand { spiele: self.liga_spiele(c), apps: pl.apps, goals: pl.goals, rsum: pl.rsum, rn: pl.rn, ovr: pl.ovr }
    }
    /// An own player has gone on loan (he is at his new club already); `jugend`: the academy team he came from.
    pub fn leihe_beginnt(&mut self, p: usize, jugend: u8) {
        let s = self.stand(p, self.world.players[p].team.max(0) as usize);
        let pl = &mut self.world.players[p];
        pl.youth = 0;
        pl.ps.gast = false;
        pl.ps.leihliste = false;
        let nw = &mut pl.ent.nw;
        nw.jugend = jugend;
        nw.leih_start = Some(s);
        nw.leih_monat = s;
        nw.leih_woche = s;
        nw.gefragt = 0;
    }
    /// The week of one loan: a season change starts the counts anew; matches of a league simulated by result only get his
    /// appearances, goals and grades here (without them he would look like someone who never plays).
    fn leih_woche(&mut self, p: usize) {
        let c = self.world.players[p].team as usize;
        // a loan from before this module starts counting now
        if self.world.players[p].ent.nw.leih_start.is_none() { self.leihe_beginnt(p, 0); return; }
        let jetzt = self.liga_spiele(c);
        if jetzt < self.world.players[p].ent.nw.leih_woche.spiele {
            let ovr = self.world.players[p].ent.nw.leih_start.map_or(0.0, |s| s.ovr);
            let leer = Stand { ovr, ..Default::default() };
            let nw = &mut self.world.players[p].ent.nw;
            (nw.leih_start, nw.leih_monat, nw.leih_woche) = (Some(leer), leer, leer);
        }
        let vor = self.world.players[p].ent.nw.leih_woche;
        let neu = jetzt.saturating_sub(vor.spiele);
        let (level, detail) = (self.world.clubs[c].level, self.world.leagues[self.world.clubs[c].league].detail);
        let rang = self.world.clubs[c].squad.iter().filter(|&&q| self.world.players[q].ovr > self.world.players[p].ovr).count();
        let zusage = self.world.players[p].leihe.as_ref().is_some_and(|l| l.spielzeit);
        let (es, nt, tr) = (reihe("leihe.einsatz"), reihe("leihe.note"), reihe("leihe.tore"));
        let chance = es[if rang < 11 { 0 } else if rang < 16 { 1 } else { 2 }].max(if zusage { k("leihe.einsatz_zusage") } else { 0.0 });
        let pl = &mut self.world.players[p];
        let id = pl.id.to_string();
        let z = |s: &str, i: u32| zufall(&["leihspiel", s, &id, &self.world.season.to_string(), &i.to_string()]); // roh
        if detail > 1 && pl.inj == 0 {
            for i in vor.spiele..vor.spiele + neu {
                if z("einsatz", i) >= chance { continue; } // roh
                pl.apps += 1;
                let teil = crate::world::part_of(&pl.pos);
                if teil > 0 && z("tor", i) < tr[(teil - 1).min(2)] { pl.goals += 1; } // roh
            }
        }
        // a match without grades (result-only and light leagues) gets his own
        let ohne = pl.apps.saturating_sub(vor.apps).saturating_sub(pl.rn.saturating_sub(vor.rn));
        for i in 0..ohne as u32 {
            let streu = (z("n1", jetzt * 10 + i) + z("n2", jetzt * 10 + i) - 1.0) * 2.0 * nt[2]; // roh
            let note = (nt[0] + nt[1] * (pl.ovr - level) + streu).clamp(4.0, 9.5);
            pl.rsum += note;
            pl.rn += 1;
            pl.last.push(note);
            if pl.last.len() > 5 { pl.last.remove(0); }
        }
        let s = self.stand(p, c);
        self.world.players[p].ent.nw.leih_woche = s;
    }
    /// How well the loan does him good: playing time and whether the level suits him.
    fn leih_faktor(&self, p: usize) -> f32 {
        let Some(q) = self.leih_quote(p) else { return 1.0 };
        let pl = &self.world.players[p];
        let w = reihe("leihe.wachstum");
        let d = self.world.clubs[pl.team as usize].level - pl.ovr;
        (w[0] + w[1] * q) * if d >= k("leihe.ueberfordert_ab") { k("leihe.ueberfordert") } else if -d >= k("leihe.unterfordert_ab") { k("leihe.unterfordert") } else { 1.0 }
    }
    /// The monthly report of the players out on loan: the month's matches, his grade, how he grew, what the coach there says.
    pub fn leih_bericht_neu(&mut self) {
        let weg = self.verliehene();
        if weg.is_empty() { return; }
        let mut zeilen = vec![];
        let mut karte = vec![];
        for &p in &weg {
            self.leih_woche(p);
            let pl = &self.world.players[p];
            let c = pl.team as usize;
            let (nw, level) = (pl.ent.nw.clone(), self.world.clubs[c].level);
            let (m, s, start) = (nw.leih_monat, self.stand(p, c), nw.leih_start.unwrap_or_default());
            let n = s.spiele.saturating_sub(m.spiele);
            let e = s.apps.saturating_sub(m.apps);
            let q = e as f32 / n.max(1) as f32;
            let note = (s.rn > m.rn).then(|| (s.rsum - m.rsum) / (s.rn - m.rn) as f32);
            let d = level - pl.ovr;
            let urteil = if n < k("leihe.spiele_mindestens") as u32 { "offen" } // roh
                else if pl.inj > 0 { "verletzt" } // roh
                else if q <= k("leihe.kaum_bis") { if d >= k("leihe.ueberfordert_ab") { "ueberfordert" } else { "kaum" } } // roh
                else if -d >= k("leihe.unterfordert_ab") { "unterfordert" } // roh
                else if note.is_some_and(|x| x <= k("leihe.note_schwach")) { "schwach" } // roh
                else if pl.ovr - m.ovr >= 0.5 || nw.kurve == 1 { "waechst" } // roh
                else if note.is_some_and(|x| x >= k("leihe.note_stark")) { "stark" } // roh
                else if nw.kurve == 2 { "stillstand" } // roh
                else { "ordentlich" }; // roh
            let (name, cn, ln, ovr, sz) = (pl.name.clone(), self.world.clubs[c].name.clone(), self.world.leagues[self.world.clubs[c].league].anzeige(), pl.ovr, pl.leihe.as_ref().is_some_and(|l| l.spielzeit));
            let key = self.vkey(&format!("ui.nw.urteil.{urteil}"), &name); // roh
            let notentext = note.map_or("–".into(), |x| zahl(x));
            let delta = crate::wertung::schritt(&self.world.players[p], ovr - start.ovr);
            let entw = format!("{delta:+.0}");
            zeilen.push(format!("{}\n{}", crate::tf!("ui.nw.leihe.zeile", name.clone(), cn.clone(), ln, e, n, s.goals.saturating_sub(m.goals), notentext, entw), crate::tf!(&key, name.clone()))); // roh
            karte.push((p, delta)); // the card shows the change since the loan began, not his strength (Discord kai_josecar 28.12.)
            if n >= k("leihe.spiele_mindestens") as u32 && self.world.players[p].inj == 0 {
                let (mo, txt) = if q <= k("leihe.kaum_bis") { (k("leihe.moral_kaum"), "ui.nw.moral.kaum") } else if q >= k("leihe.viel_ab") { (k("leihe.moral_viel"), "ui.nw.moral.viel") } else { (0.0, "") }; // roh
                if mo != 0.0 { self.moral_wirkung(p, mo, 0, crate::inhalt::t(txt)); }
                let abs = self.abs();
                if q <= k("leihe.kaum_bis") && self.rueckruf_moeglich(p) && (nw.gefragt == 0 || abs >= nw.gefragt + k("leihe.frage_abstand_tage") as u32) {
                    self.world.players[p].ent.nw.gefragt = abs;
                    // the clause decides what a recall costs: broken, it is free; kept, we pay back the unused fee
                    let (gebrochen, kosten) = (self.klausel_gebrochen(p), self.rueckruf_kosten(p));
                    let holen = if kosten > 0.0 { crate::tf!("ui.nw.frage.holen_kosten", crate::world::money(kosten)) } else { crate::inhalt::t("ui.nw.frage.holen").to_string() };
                    let opts = vec![(crate::id("holen").to_string(), holen), (crate::id("warten").to_string(), crate::inhalt::t("ui.nw.frage.warten").to_string())];
                    let mut body = crate::tf!(if sz { "ui.nw.frage.zusage" } else { "ui.nw.frage.text" }, name.clone(), cn.clone(), e, n); // roh
                    let (ea, na, quote) = self.klausel_stand(p);
                    if gebrochen { body = format!("{body} {}", crate::tf!("ui.nw.frage.klausel_gebrochen", cn, ea, na, format!("{:.0}", quote * 100.0))); }
                    else if kosten > 0.0 { body = format!("{body} {}", crate::tf!("ui.nw.frage.kosten", format!("{:.0}", quote * 100.0), crate::regeln::f("transfers", "leihe.klausel_ab_spielen") as u32, crate::world::money(kosten))); } // roh
                    self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.nw.frage.titel", name), &body, Action::Wahl { art: crate::id("leihstand").into(), bezug: vec![p], optionen: opts });
                }
            }
            self.world.players[p].ent.nw.leih_monat = s;
        }
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), crate::inhalt::t("ui.leihe.bericht_titel"), &zeilen.join(crate::id("\n\n")), Action::None);
        self.meldung_karte(crate::pages::Art::Talent, crate::id("entwicklung"), karte.into_iter().take(6).collect());
    }
    /// A recall: in a transfer window, or any time when the borrower breaks the playing-time clause.
    pub(crate) fn rueckruf_moeglich(&self, p: usize) -> bool { self.in_window().is_some() && !self.rueckleihe(p) || self.klausel_gebrochen(p) }
    /// His appearances and the borrower's league matches since the loan began, and the share the clause asks for.
    pub(crate) fn klausel_stand(&self, p: usize) -> (u32, u32, f32) {
        let pl = &self.world.players[p];
        let quote = Career::leih_klausel(pl.leihe.as_ref().is_some_and(|l| l.spielzeit));
        let (Some(s), true) = (pl.ent.nw.leih_start, pl.team >= 0) else { return (0, 0, quote) };
        (pl.apps.saturating_sub(s.apps) as u32, self.liga_spiele(pl.team as usize).saturating_sub(s.spiele), quote)
    }
    /// The borrower kept him out more than the clause allows (counted once enough league matches are played).
    pub fn klausel_gebrochen(&self, p: usize) -> bool {
        if !self.world.players[p].leihe.as_ref().is_some_and(|l| l.von == self.own) { return false; }
        let (e, n, quote) = self.klausel_stand(p);
        n >= crate::regeln::f("transfers", "leihe.klausel_ab_spielen") as u32 && (e as f32) < quote * n as f32 // roh
    }
    /// What a recall costs us now: nothing when the clause is broken; else the part of the fee for the time he
    /// will not be there, plus a compensation, never more than the fee itself.
    pub fn rueckruf_kosten(&self, p: usize) -> f64 {
        let Some(l) = self.world.players[p].leihe.as_ref().filter(|l| l.von == self.own) else { return 0.0 };
        if self.klausel_gebrochen(p) { return 0.0; }
        // loans from before the clause: the fee was noted as his transfer fee
        let fee = if l.gebuehr > 0.0 || l.beginn > 0 { l.gebuehr } else { self.world.abloese.get(&p).copied().unwrap_or(0.0) };
        if fee <= 0.0 { return 0.0; }
        let ende = if l.bis_tag > 0 { l.bis_tag } else { abs_day(l.bis, crate::transfer::SAISON_ENDE) };
        let beginn = if l.beginn > 0 { l.beginn } else { abs_day(l.bis, 0) };
        let rest = ende.saturating_sub(self.abs()) as f64 / ende.saturating_sub(beginn).max(1) as f64;
        crate::world::round_money(fee * (rest.min(1.0) + crate::regeln::f("transfers", "leihe.rueckruf_aufschlag") as f64).min(1.0)) // roh
    }
    pub fn leihstand_antwort(&mut self, p: usize, key: &str) -> String {
        let n = self.world.players[p].name.clone();
        if key != "holen" { return crate::tf!("ui.nw.antwort.warten", n); } // roh
        let Some(l) = self.world.players[p].leihe.clone().filter(|l| l.von == self.own) else { return crate::inhalt::t("ui.farm.er_ist_nicht_verliehen").into() };
        if self.rueckleihe(p) && !self.klausel_gebrochen(p) { return crate::tf!("ui.tt.fest", self.world.clubs[self.world.players[p].team.max(0) as usize].name.clone(), crate::wechseltermin::tag(l.bis_tag)); }
        if !self.rueckruf_moeglich(p) { return crate::inhalt::t("ui.farm.das_transferfenster_ist_geschlossen").into(); }
        let t = self.world.players[p].team;
        if t < 0 { return String::new(); }
        let (gebrochen, kosten, cn) = (self.klausel_gebrochen(p), self.rueckruf_kosten(p), self.world.clubs[t as usize].name.clone());
        if kosten > 0.0 {
            self.world.clubs[t as usize].balance += kosten;
            self.book(crate::inhalt::t("ui.transfer.leihgebuehren"), -kosten);
        }
        self.leihe_endet(p);
        self.world.umziehen(p, t as usize, l.von);
        self.world.players[p].leihe = None;
        self.leihe_heim(p);
        self.world.refresh_levels();
        if gebrochen { crate::tf!("ui.nw.antwort.holen_klausel", n, cn) }
        else if kosten > 0.0 { crate::tf!("ui.nw.antwort.holen_kosten", n, crate::world::money(kosten), cn) }
        else { crate::tf!("ui.nw.antwort.holen", n) }
    }
    /// The summary when a loan of ours ends; called while he still is at the other club.
    pub fn leihe_endet(&mut self, p: usize) {
        let pl = &self.world.players[p];
        if !self.feature("leihen") || pl.team < 0 || !pl.leihe.as_ref().is_some_and(|l| l.von == self.own) || pl.team == self.own as i32 { return; } // roh
        let Some(s) = pl.ent.nw.leih_start else { return };
        self.leih_woche(p);
        let pl = &self.world.players[p];
        let e = pl.apps.saturating_sub(s.apps);
        let note = if pl.rn > s.rn { zahl((pl.rsum - s.rsum) / (pl.rn - s.rn) as f32) } else { "–".into() };
        let d = pl.ovr - s.ovr;
        let urteil = if d >= 2.0 { "gut" } else if e < 8 { "kaum" } else if d < 0.5 { "ohne" } else { "solide" }; // roh
        let (n, cn) = (pl.name.clone(), self.world.clubs[pl.team as usize].name.clone());
        let body = format!("{} {}", crate::tf!("ui.nw.bilanz.text", n.clone(), cn, e, pl.goals.saturating_sub(s.goals), note, format!("{:+.0}", crate::wertung::schritt(pl, d))), crate::inhalt::t(&format!("ui.nw.bilanz.{urteil}"))); // roh
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ui.nw.bilanz.titel", n.clone()), &body, Action::None);
        self.msg_sammeln(crate::id("leihbilanz"), Some(p), &n);
    }
    /// He is back with us: the academy takes him again while he is young enough, otherwise he is a first-team player.
    pub fn leihe_heim(&mut self, p: usize) {
        let (heim, season) = (self.own as i32, self.world.season);
        let pl = &mut self.world.players[p];
        // a pre-contract signed during the loan named the borrower; from now on it takes him from here
        for v in self.vorvertraege.iter_mut().filter(|v| v.pid == p && pl.team >= 0) { v.von = pl.team as usize; }
        let jugend = std::mem::take(&mut pl.ent.nw.jugend);
        pl.ent.nw.leih_start = None;
        pl.ent.nw.faktor = 0.0;
        if pl.team != heim || jugend == 0 { return; }
        if pl.age <= 19 { pl.youth = jugend; } else { pl.contract_end = pl.contract_end.max(season + 1); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); c.world.day = 2; c } // roh
    fn jugend(c: &Career) -> Vec<usize> { c.world.clubs[c.own].squad.iter().copied().filter(|&p| c.world.players[p].youth > 0).collect() }
    /// One season of weeks for the academy.
    fn jahr(an: bool) -> (Career, Vec<(f32, u8, u8)>) {
        let mut c = karriere();
        if !an { c.aus.push("nachwuchs".into()); } // roh
        c.akademie_jahrgang();
        let j = jugend(&c);
        let vor: Vec<f32> = j.iter().map(|&p| c.world.players[p].ovr).collect();
        let mut ph = vec![(0u8, 0u8); j.len()];
        for _ in 0..44 {
            c.world.day += 7;
            c.nachwuchs_woche(); c.world.develop_week(c.own, c.tempo); c.akademie_woche(); c.entwicklung_woche();
            for (i, &p) in j.iter().enumerate() { match c.world.players[p].ent.nw.kurve { 1 => ph[i].0 += 1, 2 => ph[i].1 += 1, _ => {} } }
        }
        let v = j.iter().enumerate().map(|(i, &p)| (c.world.players[p].ovr - vor[i], ph[i].0, ph[i].1)).collect();
        (c, v)
    }
    #[test]
    fn spruenge_und_stillstand() {
        let ((c, an), (a, aus)) = (jahr(true), jahr(false));
        let m = |v: &[(f32, u8, u8)]| v.iter().map(|x| x.0).sum::<f32>() / v.len() as f32;
        eprintln!("growth on {:.2} off {:.2} {an:?}", m(&an), m(&aus)); // roh
        assert!(an.iter().any(|x| x.1 > 0) && an.iter().any(|x| x.2 > 0), "both happen in a season");
        assert!(aus.iter().all(|x| x.1 + x.2 == 0) && jugend(&a).iter().all(|&p| a.world.players[p].ent.nw.faktor == 0.0), "off: nothing");
        assert!((m(&an) - m(&aus)).abs() < 1.5, "the mean stays close");
        assert!(c.inbox.iter().any(|m| m.body.contains("Sprung") || m.body.contains("leap") || m.body.contains("Stillstand") || m.body.contains("standstill")), "the academy report names it"); // roh
        // every reason has its text
        for p in jugend(&c) { if let Some(t) = c.kurve_text(p) { assert!(!t.contains("ui.nw"), "{t}"); } } // roh
    }
    /// With the 25 abilities (a real game world; the test world has none) a leap and a standstill show in the rating too.
    #[test]
    fn wirkt_je_faehigkeit() {
        // the mean of ten worlds (Fabian 01.12.): one world alone is chance
        let lauf = |kurve: u8, faktor: f32| (1..=10u64).map(|saat| {
            let mut c = Career::new(crate::world::testwelt(saat), 0, "Test"); c.world.day = 33; // roh
            c.aus.push("nachwuchs".into()); // roh
            c.akademie_jahrgang();
            let j = jugend(&c);
            for &p in &j {
                let pl = &mut c.world.players[p];
                pl.attrs = (0..25).map(|i| (pl.ovr + (i % 5) as f32 - 2.0).round().clamp(40.0, 99.0)).collect();
                pl.ovr = crate::pesdb::ovr(&pl.attrs, crate::pesdb::pos_index(&pl.pos)).clamp(30.0, 99.0);
                pl.pot = pl.ovr + 16.0;
            }
            let vor: f32 = j.iter().map(|&p| c.world.players[p].ovr).sum();
            for _ in 0..8 {
                c.world.day += 7;
                if kurve == 1 && c.world.day == 40 { for &p in &j { c.schub_punkte(p); } }
                for &p in &j { let nw = &mut c.world.players[p].ent.nw; nw.kurve = kurve; nw.faktor = faktor; }
                c.world.develop_week(c.own, c.tempo); c.akademie_woche(); c.entwicklung_woche();
            }
            (j.iter().map(|&p| c.world.players[p].ovr).sum::<f32>() - vor) / j.len() as f32
        }).sum::<f32>() / 10.0;
        let (normal, schub, still) = (lauf(0, 0.0), lauf(1, k("kurve.schub_faktor")), lauf(2, k("kurve.stillstand_faktor")));
        eprintln!("eight weeks: normal {normal:.2} leap {schub:.2} standstill {still:.2}"); // roh
        assert!(schub > normal + 0.5 && still < 0.7 * normal, "{normal} {schub} {still}");
    }
    #[test]
    fn leihe_mit_rueckmeldung_und_heimkehr() {
        let mut c = karriere();
        let p = *jugend(&c).iter().find(|&&p| c.world.players[p].age >= 17).unwrap();
        let alt = c.world.players[p].youth;
        c.leihe_abgeben(p).unwrap();
        // a league simulated by result only, below ours
        let k = (0..c.world.clubs.len()).filter(|&k| k != c.own && c.world.leagues[c.world.clubs[k].league].detail > 1).min_by(|a, b| c.world.clubs[*a].level.total_cmp(&c.world.clubs[*b].level)).unwrap_or(1);
        c.leihe_an(p, k, 0.0, 1.0, true).unwrap();
        assert_eq!((c.world.players[p].youth, c.world.players[p].team), (0, k as i32));
        let l = c.world.clubs[k].league;
        c.world.leagues[l].detail = 2;
        let n = (0..c.world.leagues[l].fixtures.len()).filter(|&i| { let f = &c.world.leagues[l].fixtures[i]; f.h == k || f.a == k }).take(8).collect::<Vec<_>>();
        for i in n { let f = &mut c.world.leagues[l].fixtures[i]; f.hg = 1; f.ag = 0; }
        c.nachwuchs_woche();
        let pl = &c.world.players[p];
        assert!(pl.apps >= 1 && pl.rn == pl.apps, "appearances with grades: {} {}", pl.apps, pl.rn);
        assert!(pl.ent.nw.faktor > 0.0);
        c.leih_bericht();
        let m = c.inbox.iter().find(|m| m.title == crate::inhalt::t("ui.leihe.bericht_titel")).unwrap();
        assert!(m.body.contains(&c.world.players[p].name) && m.body.contains('\n') && !m.body.contains("ui.nw"), "{}", m.body); // roh
        assert!(!m.werte.is_empty() && m.werte.iter().all(|w| w.abs() < 10.0), "the card shows the change, not the strength: {:?}", m.werte);
        // he does not play any more: the question comes, and he comes home to the academy
        c.world.players[p].ent.nw.leih_monat.spiele = 0;
        c.world.players[p].ent.nw.leih_monat.apps = c.world.players[p].apps;
        c.leih_bericht();
        let i = c.inbox.iter().position(|m| m.action_art() == Some("leihstand")).expect("question"); // roh
        c.answer(i, true, 0);
        let pl = &c.world.players[p];
        assert!(pl.leihe.is_none() && pl.team == c.own as i32 && pl.youth == alt, "{:?} {} {}", pl.leihe, pl.team, pl.youth);
        assert!(c.inbox.iter().any(|m| m.title.contains(&pl.name) && m.title == crate::tf!("ui.nw.bilanz.titel", pl.name.clone())));
        let jung = *jugend(&c).iter().min_by_key(|&&p| c.world.players[p].age).unwrap();
        c.world.players[jung].age = 16;
        assert!(c.leihe_abgeben(jung).is_err());
    }
    /// Discord 21.12.: take the fee, recall him, loan him again. A recall of our own choice pays the unused fee back
    /// with compensation; a broken playing-time clause makes it free; a loan from January costs less.
    #[test]
    fn rueckruf_zahlt_gebuehr_zurueck_ausser_bei_gebrochener_klausel() {
        let mut c = karriere();
        let profis: Vec<usize> = c.world.clubs[c.own].squad.iter().copied().filter(|&p| c.world.players[p].youth == 0).take(2).collect();
        let (p, q) = (profis[0], profis[1]);
        let k = (0..c.world.clubs.len()).find(|&k| k != c.own && c.world.erste_von(k).is_none()).unwrap();
        let fee = 1_000_000.0;
        c.leihe_an(p, k, fee, 1.0, false).unwrap();
        c.leihe_an(q, k, fee, 1.0, false).unwrap();
        assert_eq!(c.world.players[p].leihe.as_ref().map(|l| (l.gebuehr, l.beginn)), Some((fee, c.abs())));
        // a week in: the whole fee back, never more
        c.world.day += 7;
        let kosten = c.rueckruf_kosten(p);
        assert!(kosten > 0.95 * fee && kosten <= fee, "{kosten}");
        // later in the season less, but still the compensation on top of the unused part
        c.world.day = crate::world::WINDOWS[1].0;
        let spaet = c.rueckruf_kosten(p);
        assert!(spaet < kosten && spaet > 0.25 * fee, "{spaet}");
        let (kasse, gast) = (c.world.clubs[c.own].balance, c.world.clubs[k].balance);
        c.leihstand_antwort(p, "holen"); // roh
        assert_eq!(c.world.players[p].team, c.own as i32);
        assert!((kasse - c.world.clubs[c.own].balance - spaet).abs() < 1.0 && (c.world.clubs[k].balance - gast - spaet).abs() < 1.0);
        // twelve league matches since the loan began and he played none: the clause is broken, the recall is free
        let l = c.world.clubs[k].league;
        let n: Vec<usize> = (0..c.world.leagues[l].fixtures.len()).filter(|&i| { let f = &c.world.leagues[l].fixtures[i]; f.h == k || f.a == k }).take(12).collect();
        for i in n { let f = &mut c.world.leagues[l].fixtures[i]; f.hg = 1; f.ag = 0; }
        let start = c.world.players[q].ent.nw.leih_start.unwrap();
        c.world.players[q].ent.nw.leih_start = Some(Stand { spiele: 0, apps: c.world.players[q].apps, ..start });
        assert!(c.liga_spiele(k) >= 10, "{}", c.liga_spiele(k));
        assert!(c.klausel_gebrochen(q) && c.rueckruf_kosten(q) == 0.0);
        c.world.day = crate::world::WINDOWS[1].1 + 10;
        let kasse = c.world.clubs[c.own].balance;
        let t = c.leihstand_antwort(q, "holen"); // roh
        assert!(c.world.players[q].team == c.own as i32 && c.world.clubs[c.own].balance == kasse, "{t}");
        // the fee of an offer follows the rest of the season
        let gebuehr = |c: &Career| c.inbox.iter().find_map(|m| if let Action::Wahl { art, .. } = &m.action { art.strip_prefix("leihe:").and_then(|a| a.split(':').nth(1)).and_then(|x| x.parse::<f64>().ok()) } else { None }).unwrap(); // roh
        c.world.day = 2;
        c.leihangebot_senden(p, k, 0.5, false);
        let sommer = gebuehr(&c);
        c.world.day = crate::world::WINDOWS[1].0 + 10;
        c.leihangebot_senden(p, k, 0.5, false);
        let winter = gebuehr(&c);
        assert!(winter < 0.6 * sommer && winter > 0.0, "{sommer} {winter}");
        eprintln!("recall a week in {kosten}, in January {spaet}; offer fee summer {sommer}, winter {winter}"); // roh
        assert!(c.inbox.iter().any(|m| ["20", "50"].iter().any(|q| m.body.contains(&crate::tf!("ui.leihe.klausel_zeile", *q, 10)))), "the offer names the clause"); // roh
    }
    #[test]
    fn akademiespieler_auf_der_leihliste_bekommen_angebote() {
        let mut c = karriere();
        let p = *jugend(&c).iter().max_by(|a, b| c.world.players[**a].ovr.total_cmp(&c.world.players[**b].ovr)).unwrap();
        c.world.players[p].age = 18;
        let land = crate::cups::country(&c.world.leagues[c.league()]);
        let min = c.world.clubs.iter().filter(|k| k.id != c.club().id && crate::cups::country(&c.world.leagues[k.league]) == land).map(|k| k.level).fold(f32::MAX, f32::min);
        c.world.players[p].ovr = min - 5.0;
        c.leihe_abgeben(p).unwrap();
        for _ in 0..25 { c.leihangebote_tag(); c.world.day += 1; }
        assert!(c.inbox.iter().any(|m| m.action_art() == Some("leihe")), "offers"); // roh
    }
}
