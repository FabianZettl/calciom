//! Applying for a coaching job with an own plan (Fabian 23.12., laufbahn.toml [bewerbung]): formation and style, one or
//! two aims and a season goal. A vacant club asks two questions and answers after some days; at a club whose coach is
//! wobbling the application is an interest that waits until the post is free and lapses if it never is. It never touches
//! the pressure on that coach. While an application runs the club waits with its new coach, up to a limit (`halten_bis`).
use crate::game::*;
use crate::inhalt::t;
use crate::mensch::zufall;
use crate::regeln::{f, f_oder, wert};
use crate::rest3::{PERSONA, SCHRITTE};
use crate::taktik9::{Taktik9, FREI, IDEEN};
use crate::world::*;
use serde::{Deserialize, Serialize};

pub const VORHABEN: [&str; 4] = [crate::id("jugend"), crate::id("erfolg"), crate::id("finanzen"), crate::id("neuaufbau")];
pub const ZIELE: [&str; 5] = [crate::id("klassenerhalt"), crate::id("obere"), crate::id("international"), crate::id("aufstieg"), crate::id("titel")];
/// The seven parts of the verdict, each with its weight in laufbahn.toml [bewerbung.gewicht].
pub const TEILE: [&str; 7] = [crate::id("name"), crate::id("ergebnisse"), crate::id("formation"), crate::id("taktik"), crate::id("vorhaben"), crate::id("ziel"), crate::id("antworten")];

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Plan {
    /// Index into FORMATIONS and IDEEN.
    pub formation: usize,
    pub stil: usize,
    /// One or two indices into VORHABEN.
    pub vorhaben: Vec<usize>,
    /// Index into ZIELE; None only for applications from before the plan.
    pub ziel: Option<usize>,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Bewerbung {
    pub club: usize,
    pub plan: Plan,
    pub seit: u32,
    /// What the club could reach when the plan was made: a goal that was fair then is not held against him later.
    pub ziel_damals: usize,
    /// The post is vacant; before that the application only waits.
    pub frei: bool,
    /// The club keeps the post open for us until this day.
    pub halten_bis: u32,
    /// The question asked now (SCHRITTE; the plan stands for the first two), and the effect of each answer so far.
    pub schritt: u8,
    pub antworten: Vec<f32>,
    /// Day of the verdict once all questions are answered.
    pub entscheid: u32,
    /// Accepted: its offer or the contract talks are open.
    pub angebot: bool,
}

fn b(k: &str) -> f32 { f("laufbahn", &format!("bewerbung.{k}")) } // roh
/// The day an interest shown on day `seit` lapses: with the season, as the boards measure their coaches by the season.
pub fn verfall(seit: u32) -> u32 { (seit / crate::date::SEASON_DAYS * crate::date::SEASON_DAYS + b("verfall_saisontag") as u32).max(seit + b("verfall_tage") as u32) }
fn datum(abs: u32) -> String { crate::date::long(abs / crate::date::SEASON_DAYS, abs % crate::date::SEASON_DAYS) }
pub fn vorhaben_t(i: usize) -> &'static str { t(&format!("tm.vorhaben.{}", VORHABEN[i.min(3)])) } // roh
pub fn ziel_t(i: usize) -> &'static str { t(&format!("tm.ziele.{}", ZIELE[i.min(4)])) } // roh

/// The season goals one can promise in this club's league: (index into ZIELE, place).
pub fn ziele(w: &World, c: usize) -> Vec<(usize, usize)> {
    let l = w.clubs[c].league;
    let n = w.leagues[l].teams.len().max(1);
    let (ab, rel, pout, auf, _, euro) = crate::pages::liga_zonen_w(w, l);
    let mut v = vec![];
    if ab > 0 || !rel.is_empty() || !pout.is_empty() { v.push((0, crate::mensch::letzter_sicherer(w, l))); }
    v.push((1, (n / 2).max(1)));
    if let Some(p) = euro.iter().map(|e| e.0).max().filter(|&p| p > 1 && p < n / 2) { v.push((2, p)); }
    if auf > 0 { v.push((3, auf)); }
    // "champions" next to a single promoted place would be the same place twice
    if auf != 1 { v.push((4, 1)); }
    v
}

impl Career {
    fn vakant(&self, c: usize) -> bool { self.world.clubs[c].manager == "Interimstrainer" } // roh
    pub fn bewerbung_bei(&self, c: usize) -> Option<&Bewerbung> { self.mgr.bewerbungen.iter().find(|x| x.club == c) }
    /// The club waits with its new coach while our application is open, at the longest until `halten_bis`.
    pub fn bewerbung_haelt(&self, c: usize) -> bool { let abs = self.abs(); self.bewerbung_bei(c).is_some_and(|x| x.frei && abs < x.halten_bis) }
    pub fn bewerbung_hat_angebot(&self, c: usize) -> bool { self.bewerbung_bei(c).is_some_and(|x| x.angebot) }
    /// The plan to start from: the own formation and style as they are now. Only read, the own tactic stays as it is.
    pub fn plan_vorlage(&self) -> Plan {
        let stil = if self.t9.aktiv { self.t9.idee } else { Taktik9::aus_tactic(&self.tactic).idee } as usize;
        Plan { formation: self.formation.min(FORMATIONS.len() - 1), stil: stil.min(FREI), ..Default::default() }
    }
    pub fn bewerben(&mut self, c: usize, plan: Plan) -> Result<(), String> {
        let abs = self.abs();
        if c == self.own || self.bewerbung_bei(c).is_some() { return Err(t("ui.rest3.es_laeuft_schon_eine_bewerbung").into()); }
        if self.world.beobachtet(c) { return Err(t("ui.rest3.beobachtet").into()); }
        if self.mgr.bewerbungen.len() >= b(crate::id("hoechstens")) as usize { return Err(crate::tf!("tm.zu_viele", b(crate::id("hoechstens")) as u32)); }
        self.mgr.bewerbung_sperre.retain(|x| abs < x.1);
        if let Some(x) = self.mgr.bewerbung_sperre.iter().find(|x| x.0 == c) { return Err(crate::tf!("tm.gesperrt", datum(x.1))); }
        if self.angebot_offen(c) { return Err(t("tm.angebot_liegt_vor").into()); }
        let frei = self.vakant(c);
        let grund = self.stelle_grund(c, frei);
        if !grund.is_empty() { return Err(t(&format!("tm.grund.{grund}")).into()); } // roh
        if plan.vorhaben.is_empty() || plan.vorhaben.len() > 2 || plan.vorhaben.iter().any(|&x| x >= VORHABEN.len()) || !ziele(&self.world, c).iter().any(|z| Some(z.0) == plan.ziel) || plan.formation >= FORMATIONS.len() || plan.stil > FREI { return Err(t("tm.plan.unvollstaendig").into()); }
        // applying while in a job gets out: the own board takes it badly, the papers write about it
        if !self.fired {
            let (cn, zn) = (self.club().name.clone(), self.world.clubs[c].name.clone());
            self.klima(-2.0, -1.0, -5.0, t("tm.bewerbung_grund"));
            self.news(&crate::tf!("tm.bewerbung_news", self.coach.clone(), zn), &crate::tf!("tm.bewerbung_news_text", cn));
        }
        self.mgr.bewerbungen.push(Bewerbung { club: c, plan, seit: abs, ziel_damals: self.vereinsziel(c), frei, halten_bis: if frei { abs + b("halten_tage") as u32 } else { 0 }, schritt: 2, ..Default::default() });
        if frei { self.bewerbung_frage(c, None); } else {
            let n = self.world.clubs[c].name.clone();
            let text = crate::tf!("tm.wartet.text", n, datum(verfall(abs)), self.plan_text(c));
            self.verein_meldet(c, &crate::tf!("tm.wartet.titel", n), &text, Action::None);
        }
        Ok(())
    }
    /// A message from that club, with its crest and without the own board's figures.
    fn verein_meldet(&mut self, c: usize, titel: &str, text: &str, action: Action) {
        let (n, info) = (self.world.clubs[c].name.clone(), action == Action::None);
        self.msg(5, &n, titel, text, action);
        if info { self.meldung_art(crate::pages::Art::Allgemein, vec![]); }
        if let Some(m) = self.inbox.first_mut() { m.vereine = vec![c]; }
    }
    /// Why the coach cannot apply there: licence, reputation, or an interest that could never be answered because time
    /// stands still without a club, or the club has only just heard him ("" = he can).
    pub fn stelle_grund(&self, c: usize, frei: bool) -> &'static str {
        let r = self.world.clubs[c].rep / 100.0;
        let abs = self.abs();
        if self.mgr.bewerbung_sperre.iter().any(|x| x.0 == c && abs < x.1) { crate::id("gesperrt") } else if r > self.lizenz_grenze() { crate::id("lizenz") } else if r > self.mgr_rep / 100.0 + f("laufbahn", "interesse.ruf_luft") { crate::id("ruf") } else if !frei && self.fired { crate::id("besetzt") } else { "" }
    }
    fn angebot_offen(&self, c: usize) -> bool { self.inbox.iter().any(|m| !m.done && matches!(m.action, Action::JobOffer { club, .. } if club == c)) || (self.mgr.verh.as_ref().is_some_and(|j| j.club == c) && self.inbox.iter().any(|m| !m.done && matches!(&m.action, Action::Wahl { art, .. } if art == "jobverh"))) }
    /// The plan in one line for the messages.
    fn plan_text(&self, c: usize) -> String {
        let Some(x) = self.bewerbung_bei(c) else { return String::new() };
        let v: Vec<&str> = x.plan.vorhaben.iter().map(|&i| vorhaben_t(i)).collect();
        crate::tf!("tm.plan.zeile", FORMATIONS[x.plan.formation], t(&format!("ui.t9.idee.{}", IDEEN[x.plan.stil])), v.join(", "), x.plan.ziel.map_or("", ziel_t)) // roh
    }
    /// The board's next question; the first one is about the plan.
    fn bewerbung_frage(&mut self, c: usize, vorspann: Option<String>) {
        let Some(x) = self.bewerbung_bei(c).cloned() else { return };
        let s = x.schritt.min(3) as usize;
        let schritt = SCHRITTE[s];
        let opts: Vec<(String, String)> = wert("laufbahn", &format!("bewerbung.wirkung.{schritt}")).as_object().unwrap().keys().filter(|k| *k != "finanzen").map(|k| (k.clone(), match k.as_str() {
            "entwicklung" => t("ui.rest3.ich_will_den_verein_entwickeln"), "erfolg" => t("ui.rest3.ich_will_sofort_erfolg"), "stabilitaet" => t("ui.rest3.ich_bringe_ruhe_und_stabilitaet"), "jugend" => t("ui.rest3.ich_setze_auf_die_eigene"), "neuaufbau" => t("ui.rest3.ich_baue_die_mannschaft_neu"),
            "eigener" => t("ui.rest3.ich_bringe_meinen_eigenen_stil"), "anpassen" => t("ui.rest3.ich_passe_mich_dem_kader"), "ueberzeugen" => t("ui.rest3.ich_ueberzeuge_die_spieler_von"),
            "ehrlich" => t("ui.rest3.ehrlich_antworten"), "ausweichend" => t("ui.rest3.ausweichend_antworten"), "versprechen" => t("ui.rest3.grosse_versprechen_machen"),
            "loyal" => t("ui.rest3.ich_bleibe_dem_verein_treu"), "offen" => t("ui.rest3.ich_bin_offen_fuer_alles"), _ => t("ui.rest3.ich_wiegle_ab"),
        }.to_string())).collect();
        let text = match s {
            0 => t("ui.rest3.erzaehlen_sie_uns_von_ihrem").to_string(),
            1 => t("ui.rest3.welchen_fussball_wollen_sie_spielen").to_string(),
            2 if self.formation_passung(c, x.plan.formation) < 0.5 => crate::tf!("tm.frage.formation", FORMATIONS[x.plan.formation]),
            2 if self.ziel_passung(&x) .1 < 0 => crate::tf!("tm.frage.ziel", x.plan.ziel.map_or("", ziel_t)),
            2 => x.plan.vorhaben.first().map_or(t("ui.rest3.eine_rueckfrage_des_praesidiums"), |&i| t(&format!("tm.frage.{}", VORHABEN[i]))).to_string(), // roh
            _ => t("ui.rest3.wie_reagieren_sie_auf_gegenwind").to_string(),
        };
        let n = self.world.clubs[c].name.clone();
        let text = vorspann.map_or(text.clone(), |v| format!("{v}\n\n{text}"));
        self.verein_meldet(c, &crate::tf!("tm.frage.titel", n), &text, Action::Wahl { art: format!("bewerbung:{c}:{s}"), bezug: vec![], optionen: opts }); // roh
        if let Some(m) = self.inbox.first_mut() { m.frist = x.halten_bis; }
    }
    /// One answer (`sub` = "club:step"): its effect for the club's persona (−1…+1); after the last one the board
    /// confers for some days. Without a club time stands still, so the verdict comes at once.
    pub fn bewerbung_antwort(&mut self, sub: &str, key: &str) -> String {
        let mut teil = sub.split(':').map(|x| x.parse::<usize>().unwrap_or(usize::MAX));
        let (c, s) = (teil.next().unwrap_or(usize::MAX), teil.next().unwrap_or(usize::MAX));
        let abs = self.abs();
        let Some(i) = self.mgr.bewerbungen.iter().position(|x| x.club == c && x.schritt as usize == s && x.entscheid == 0 && !x.angebot) else { return t("ui.rest3.die_bewerbung_ist_vorbei").into() };
        let w = f_oder("laufbahn", &format!("bewerbung.wirkung.{}.{key}.{}", SCHRITTE[s.min(3)], self.persona_von(c)), 0.0);
        let x = &mut self.mgr.bewerbungen[i];
        x.antworten.push(w);
        if x.schritt < 3 { x.schritt += 1; self.bewerbung_frage(c, None); return t("ui.rest3.weiter_geht_s").into(); }
        x.entscheid = abs + b("antwort_tage") as u32;
        let tag = x.entscheid;
        if self.fired { self.bewerbung_entscheiden(c); return t("tm.antwort_sofort").into(); }
        crate::tf!("tm.antwort_am", datum(tag))
    }

    // ------------------------------------------------------------ the verdict
    /// How well a formation suits the club's squad: its best eleven in it against that in the formation it plays best.
    pub fn formation_passung(&self, c: usize, formation: usize) -> f32 {
        let staerke = |k: usize| self.world.lineup(c, k, &[]).0.iter().map(|x| x.2).sum::<f32>() / 11.0;
        let beste = (0..FORMATIONS.len()).map(staerke).fold(f32::MIN, f32::max);
        (1.0 - (beste - staerke(formation)) / b("formation_spanne")).clamp(0.0, 1.0)
    }
    /// What the club's squad lacks for a style, as text keys (None: abilities unknown, or no style promised).
    fn stil_fehlt(&self, c: usize, stil: usize) -> Option<Vec<String>> {
        if stil == FREI { return None; }
        let elf: Vec<usize> = (0..FORMATIONS.len()).map(|k| self.world.lineup(c, k, &[]).0).max_by(|a, b| { let s = |v: &Vec<(String, usize, f32)>| v.iter().map(|x| x.2).sum::<f32>(); s(a).total_cmp(&s(b)) })?.iter().map(|x| x.1).collect();
        if elf.is_empty() { None } else { self.world.stil_luecken_bei(c, &elf, stil) }
    }
    /// The goal against what the club can still reach this season: (fit 0…1, −1 unrealistic / 1 too modest / 0 fine).
    fn ziel_passung(&self, x: &Bewerbung) -> (f32, i8) {
        let c = x.club;
        let Some(platz) = x.plan.ziel.map(|z| ziele(&self.world, c).iter().find(|y| y.0 == z).map_or(self.world.clubs[c].goal_pos, |y| y.1)) else { return (0.5, 0) };
        let n = self.world.leagues[self.world.clubs[c].league].teams.len() as f32;
        let abstand = |ziel: usize| platz as f32 - ziel as f32;
        let mut ab = abstand(self.vereinsziel(c));
        if x.ziel_damals > 0 && abstand(x.ziel_damals).abs() < ab.abs() { ab = abstand(x.ziel_damals); }
        let zuviel = (ab.abs() - n * b("ziel_luft")).max(0.0);
        let k = if ab < 0.0 { b("ziel_unrealistisch") } else { b("ziel_zu_niedrig") };
        ((1.0 - zuviel / (n * k)).clamp(0.0, 1.0), if zuviel <= 0.0 { 0 } else if ab < 0.0 { -1 } else { 1 })
    }
    /// One aim for this club: what its board's persona thinks of it and what the club's situation asks for.
    fn vorhaben_passung(&self, c: usize, i: usize) -> f32 {
        let (w, cl) = (&self.world, &self.world.clubs[c]);
        let kader: Vec<u8> = cl.squad.iter().filter(|&&p| w.players[p].youth == 0).map(|&p| w.players[p].age).collect();
        let alt = kader.iter().map(|&a| a as f32).sum::<f32>() / kader.len().max(1) as f32 >= b("lage.alt_ab");
        let gespielt = w.table(cl.league).iter().find(|r| r.club == c).is_some_and(|r| r.p >= 6);
        let ab = if gespielt { w.rank_of(c) as f32 - cl.goal_pos as f32 } else { 0.0 };
        let (krise, schulden, reich) = (ab >= b("lage.krise_plaetze"), cl.balance < 0.0, cl.balance > w.revenue(c) * b("lage.reich_anteil") as f64);
        let lage = match i {
            0 => alt as i32 - krise as i32,
            1 => krise as i32,
            2 => 2 * schulden as i32 - reich as i32,
            _ => (alt || krise) as i32 - (schulden || ab < 0.0) as i32,
        };
        ((f_oder("laufbahn", &format!("bewerbung.wirkung.projekt.{}.{}", VORHABEN[i.min(3)], self.persona_von(c)), 0.0) + lage as f32 * b("lage.wirkung") + 1.0) / 2.0).clamp(0.0, 1.0)
    }
    /// Own results since he took over, against what a club with his board's goal takes; few matches count as unproven.
    fn ergebnis_note(&self) -> f32 {
        let (n, ppg) = self.eigene_bilanz();
        let anteil = (n as f32 / b("ergebnis_voll_spiele")).min(1.0);
        // early in the season the table says nothing yet: then what clubs usually take on that place
        let liga = self.world.leagues[self.league()].teams.len().max(2) as f32;
        let ziel = self.zielpunkte().unwrap_or(b("punkte_meister") - (b("punkte_meister") - b("punkte_letzter")) * (self.club().goal_pos as f32 - 1.0) / (liga - 1.0));
        let echt = ppg.map_or(b("ergebnis_ohne"), |p| (0.5 + (p - ziel) * b("ergebnis_je_punkt")).clamp(0.0, 1.0));
        b("ergebnis_ohne") * (1.0 - anteil) + echt * anteil
    }
    /// The seven parts (TEILE), each 0…1, and their weighted sum.
    pub fn bewerbung_wert(&self, x: &Bewerbung) -> ([f32; 7], f32) {
        let c = x.club;
        let mittel = |v: &[f32], leer: f32| if v.is_empty() { leer } else { v.iter().sum::<f32>() / v.len() as f32 };
        let vorhaben: Vec<f32> = x.plan.vorhaben.iter().map(|&i| self.vorhaben_passung(c, i)).collect();
        // a question left open counts like a bad answer
        let mut antw: Vec<f32> = x.antworten.iter().map(|w| (w + 1.0) / 2.0).collect();
        if x.entscheid == 0 { antw.extend((x.schritt..4).map(|_| b("ohne_antwort"))); }
        let teile = [
            (0.5 + (self.mgr_rep - self.world.clubs[c].rep) / 100.0 * b("name_steil")).clamp(0.0, 1.0),
            self.ergebnis_note(),
            self.formation_passung(c, x.plan.formation),
            self.stil_fehlt(c, x.plan.stil).map_or(b("neutral"), |l| { let n = crate::regeln::wert_oder("spielideen", &format!("ideen.{}.braucht", IDEEN[x.plan.stil.min(FREI)])).and_then(|v| v.as_object()).map_or(0, |o| o.len()); 1.0 - l.len() as f32 / n.max(1) as f32 }), // roh
            mittel(&vorhaben, 0.5),
            self.ziel_passung(x).0,
            mittel(&antw, b("ohne_antwort")),
        ];
        let summe = (0..7).map(|i| b(&format!("gewicht.{}", TEILE[i])) * teile[i]).sum(); // roh
        (teile, summe)
    }
    /// The part that moved the verdict most, in the club's words.
    fn bewerbung_grund(&self, x: &Bewerbung, teile: &[f32; 7], zusage: bool) -> String {
        let last = |i: usize| b(&format!("gewicht.{}", TEILE[i])) * (teile[i] - b("neutral")) * if zusage { 1.0 } else { -1.0 }; // roh
        let i = (0..7).max_by(|&p, &q| last(p).total_cmp(&last(q))).unwrap_or(0);
        let art = if zusage { "gut" } else { "schlecht" }; // roh
        let k = format!("tm.warum.{}.{art}", TEILE[i]); // roh
        let (n, ppg) = self.eigene_bilanz();
        match i {
            1 if !zusage && (n as f32) < b("ergebnis_voll_spiele") => crate::tf!("tm.warum.ergebnisse.wenig", n),
            1 => crate::tf!(&k, self.club().name.clone(), crate::entwicklung::komma(ppg.unwrap_or(0.0))),
            2 => crate::tf!(&k, FORMATIONS[x.plan.formation]),
            3 => crate::tf!(&k, t(&format!("ui.t9.idee.{}", IDEEN[x.plan.stil.min(FREI)])), self.stil_fehlt(x.club, x.plan.stil).unwrap_or_default().iter().map(|k| t(k)).collect::<Vec<_>>().join(", ")), // roh
            4 => { let v = x.plan.vorhaben.iter().copied().max_by(|&p, &q| { let s = |i| self.vorhaben_passung(x.club, i) * if zusage { 1.0 } else { -1.0 }; s(p).total_cmp(&s(q)) }).unwrap_or(0); crate::tf!(&k, vorhaben_t(v)) }
            5 => crate::tf!(if !zusage && self.ziel_passung(x).1 < 0 { "tm.warum.ziel.unrealistisch" } else { k.as_str() }, x.plan.ziel.map_or("", ziel_t)),
            _ => t(&k).to_string(),
        }
    }
    fn bewerbung_entscheiden(&mut self, c: usize) {
        let Some(x) = self.bewerbung_bei(c).cloned() else { return };
        let (teile, wert) = self.bewerbung_wert(&x);
        let ja = wert >= b("zusage_ab");
        let grund = self.bewerbung_grund(&x, &teile, ja);
        let n = self.world.clubs[c].name.clone();
        self.bewerbung_post_zu(c, false); // an offer the club made by itself stays
        if !ja {
            self.bewerbung_weg(c, true);
            self.verein_meldet(c, &crate::tf!("tm.absage.titel", n), &crate::tf!("tm.absage.text", grund), Action::None);
            return;
        }
        let bis = self.abs() + b("angebot_tage") as u32;
        if let Some(y) = self.mgr.bewerbungen.iter_mut().find(|y| y.club == c) { y.angebot = true; y.halten_bis = bis; }
        let wage = self.trainergehalt(c);
        self.verein_meldet(c, &crate::tf!("lb.bewerbung.zusage.betreff", n), &crate::tf!("tm.zusage.text", grund, money(wage), datum(bis)), Action::JobOffer { club: c, wage });
        if let Some(m) = self.inbox.first_mut() { m.frist = bis; }
    }

    // ------------------------------------------------------------ course and end
    /// Take the application out; `sperre`: the same club does not listen again for a while (so it cannot be kept waiting
    /// by applying over and over).
    fn bewerbung_weg(&mut self, c: usize, sperre: bool) {
        self.mgr.bewerbungen.retain(|x| x.club != c);
        if sperre { let bis = self.abs() + f("laufbahn", "motor.erneut_sperre_tage") as u32; self.mgr.bewerbung_sperre.push((c, bis)); }
    }
    /// Close what is still open in the inbox about this application: the question, and with `alles` offer and talks too.
    fn bewerbung_post_zu(&mut self, c: usize, alles: bool) {
        let verh = alles && self.mgr.verh.as_ref().is_some_and(|j| j.club == c);
        let frage = format!("bewerbung:{c}:"); // roh
        for m in self.inbox.iter_mut().filter(|m| !m.done) {
            if match &m.action { Action::JobOffer { club, .. } => alles && *club == c, Action::Wahl { art, .. } => art.starts_with(&frage) || (verh && art == "jobverh"), _ => false } {
                m.done = true;
                m.read = true;
                m.body = format!("{}\n\n{}", m.body, t("ui.rest3.die_bewerbung_ist_vorbei"));
            }
        }
        if verh { self.mgr.verh = None; }
    }
    pub fn bewerbung_zurueckziehen(&mut self, c: usize) {
        if self.bewerbung_bei(c).is_none() { return; }
        self.bewerbung_post_zu(c, true);
        self.bewerbung_weg(c, true);
    }
    /// Daily: a post that became free asks its questions, a waiting interest lapses, an answer falls due, and what the
    /// club filled otherwise ends.
    pub fn bewerbungen_tag(&mut self) {
        let abs = self.abs();
        for x in self.mgr.bewerbungen.clone() {
            let c = x.club;
            let n = self.world.clubs[c].name.clone();
            let vakant = self.vakant(c);
            if !x.frei {
                if vakant && self.angebot_offen(c) { self.bewerbung_weg(c, false); } // the club asked us by itself
                else if vakant {
                    let bis = self.world.clubs[c].ki_bis.max(abs) + b("halten_tage") as u32;
                    if let Some(y) = self.mgr.bewerbungen.iter_mut().find(|y| y.club == c) { y.frei = true; y.halten_bis = bis; }
                    self.bewerbung_frage(c, Some(crate::tf!("tm.jetzt_frei", n)));
                } else if abs >= verfall(x.seit) {
                    self.bewerbung_weg(c, false);
                    self.verein_meldet(c, &crate::tf!("tm.verfall.titel", n), &crate::tf!("tm.verfall.text", n), Action::None);
                }
            } else if !vakant {
                self.bewerbung_post_zu(c, true);
                self.bewerbung_weg(c, false);
                self.verein_meldet(c, &crate::tf!("tm.besetzt.titel", n), &crate::tf!("tm.besetzt.text", n), Action::None);
            } else if x.angebot { if !self.angebot_offen(c) { self.bewerbung_weg(c, true); } }
            else if (x.entscheid > 0 && abs >= x.entscheid) || abs >= x.halten_bis { self.bewerbung_entscheiden(c); }
        }
    }
    /// The coach was sacked: without a club no day passes, so an interest can never be answered and ends, and a board
    /// that knows all answers decides now.
    pub fn bewerbungen_ohne_verein(&mut self) {
        for x in self.mgr.bewerbungen.clone() {
            if !x.frei {
                let n = self.world.clubs[x.club].name.clone();
                self.bewerbung_weg(x.club, false);
                self.verein_meldet(x.club, &crate::tf!("tm.verfall.titel", n), &crate::tf!("tm.verfall.entlassen", n), Action::None);
            } else if x.entscheid > 0 && !x.angebot { self.bewerbung_entscheiden(x.club); }
        }
    }
    /// Saves from before the plan: the one running application goes on with the own formation and style as its plan.
    pub fn bewerbung_uebernehmen(&mut self) {
        let Some((c, s, summe)) = self.mgr.bewerbung.take() else { return };
        if c >= self.world.clubs.len() { return; }
        let abs = self.abs();
        self.mgr.bewerbungen.push(Bewerbung { club: c, plan: self.plan_vorlage(), seit: abs, frei: true, halten_bis: abs + b("halten_tage") as u32, schritt: s.min(3), antworten: if s > 0 { vec![summe / s as f32; s as usize] } else { vec![] }, ..Default::default() });
    }
    /// The boards of the other detailed leagues measure their coaches like those of the own one (board_check), so a
    /// wobbling coach there can really lose his post. Without news and without calling us.
    pub fn trainer_anderer_ligen(&mut self) {
        let heute = self.abs();
        for l in (0..self.world.leagues.len()).filter(|&l| l != self.league() && self.world.leagues[l].detail <= 1 && !self.world.leagues[l].beobachten).collect::<Vec<_>>() {
            let table = self.world.table(l);
            if table.iter().map(|r| r.p).min().unwrap_or(0) < 8 { continue; }
            for (i, r) in table.iter().enumerate() {
                if r.club == self.own || self.vakant(r.club) { continue; }
                let cl = &mut self.world.clubs[r.club];
                let gap = (i + 1) as f32 - cl.goal_pos as f32;
                cl.pressure = if gap > 0.0 { cl.pressure + (2.0 * gap).min(10.0) } else { (cl.pressure - 6.0).max(0.0) };
                if cl.pressure < cl.patience { continue; }
                cl.pressure = 0.0;
                self.world.trainer_entlassen(r.club, heute);
                self.world.clubs[r.club].manager = "Interimstrainer".into(); // roh
                self.ki_entlassung(r.club);
            }
        }
    }
    pub fn persona_von(&self, c: usize) -> &'static str { PERSONA[(zufall(&["2026", crate::id("persona"), &self.world.clubs[c].id.to_string()]) * 4.0) as usize % 4] }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A coach with 20 own matches (`siege` of them won, the rest lost), his league half way, club 5 of another strength.
    fn trainer(siege: usize) -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = 181;
        c.mgr_since = 1;
        let l = c.league();
        for f in c.world.leagues[l].fixtures.iter_mut().filter(|f| f.day < 181 && f.hg < 0) { (f.hg, f.ag) = (1, 1); }
        for i in 0..20 { c.spiele.push(crate::spielgefuehl::SpielZeile { abs: 10 + i, tore: (i < siege as u32) as u8, gegentore: (i >= siege as u32) as u8, ..Default::default() }); }
        c
    }
    fn frei(c: &mut Career, k: usize) { c.world.clubs[k].manager = "Interimstrainer".into(); c.world.clubs[k].ki_bis = c.abs() + 14; (c.mgr_rep, c.world.clubs[k].rep) = (34.0, 34.0); }
    /// The best and the worst plan for a club by its own measure.
    fn plaene(c: &Career, k: usize) -> (Plan, Plan) {
        // the parts add up independently, so each is chosen on its own
        let mm = |v: Vec<(usize, f32)>| (v.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0, v.iter().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0);
        let f = mm((0..FORMATIONS.len()).map(|i| (i, c.formation_passung(k, i))).collect());
        let v = mm((0..4).map(|i| (i, c.vorhaben_passung(k, i))).collect());
        let z = mm(ziele(&c.world, k).iter().map(|z| (z.0, c.ziel_passung(&Bewerbung { club: k, plan: Plan { ziel: Some(z.0), ..Default::default() }, ..Default::default() }).0)).collect());
        (Plan { formation: f.0, stil: 6, vorhaben: vec![v.0], ziel: Some(z.0) }, Plan { formation: f.1, stil: 6, vorhaben: vec![v.1], ziel: Some(z.1) })
    }
    fn frage(c: &Career, k: usize) -> Option<usize> { c.inbox.iter().position(|m| !m.done && matches!(&m.action, Action::Wahl { art, .. } if art.starts_with(&format!("bewerbung:{k}:")))) }
    /// Answers both questions, honest and loyal (or evasive).
    fn antworten(c: &mut Career, k: usize, gut: bool) {
        for _ in 0..2 {
            let i = frage(c, k).expect("a question is open");
            let Action::Wahl { optionen, .. } = &c.inbox[i].action else { unreachable!() };
            let o = optionen.iter().position(|o| if gut { o.0 == "ehrlich" || o.0 == "loyal" } else { o.0 == "ausweichend" || o.0 == "abwiegeln" }).unwrap();
            c.answer(i, true, o as u8);
        }
        assert!(frage(c, k).is_none());
    }
    fn tage(c: &mut Career, n: u32) { for _ in 0..n { c.world.day += 1; c.bewerbungen_tag(); } }
    fn ausgang(mut c: Career, k: usize, p: Plan, gut: bool) -> (bool, Career) {
        c.bewerben(k, p).unwrap();
        antworten(&mut c, k, gut);
        tage(&mut c, b("antwort_tage") as u32 - 1);
        assert!(c.bewerbung_bei(k).is_some_and(|x| !x.angebot), "the board takes its time");
        tage(&mut c, 1);
        (c.bewerbung_hat_angebot(k), c)
    }

    #[test]
    fn bewerbung_guter_gegen_schlechter_plan() {
        let mut c = trainer(9);
        frei(&mut c, 5);
        let (gut, schlecht) = plaene(&c, 5);
        let (vor_f, vor_t) = (c.formation, serde_json::to_string(&(&c.tactic, &c.t9)).unwrap());
        let (ja, a) = ausgang(c, 5, gut, true);
        assert!(ja, "{}", a.inbox[0].body);
        assert!(matches!(a.inbox[0].action, Action::JobOffer { club: 5, .. }));
        assert_eq!((a.formation, serde_json::to_string(&(&a.tactic, &a.t9)).unwrap()), (vor_f, vor_t), "the own tactic stays");
        let mut c = trainer(9);
        frei(&mut c, 5);
        let (ja, a) = ausgang(c, 5, schlecht, false);
        assert!(!ja && a.bewerbung_bei(5).is_none() && a.inbox[0].title.contains(&a.world.clubs[5].name));
        assert!(a.clone_fehler(5), "the club does not listen again at once");
    }
    impl Career { fn clone_fehler(mut self, k: usize) -> bool { let p = Plan { vorhaben: vec![0], ziel: Some(1), ..self.plan_vorlage() }; self.bewerben(k, p).is_err() } }

    #[test]
    fn bewerbung_formation_ziel_und_ergebnisse() {
        let mut c = trainer(9);
        frei(&mut c, 5);
        // no full-backs and wingers left, many centre-backs and strikers: only a back three or five with two strikers fits
        let kader = c.world.clubs[5].squad.clone();
        for (i, &p) in kader.iter().enumerate() { let pl = &mut c.world.players[p]; if pl.pos != "GK" { pl.pos = ["CB", "CB", "CB", "CF", "CMF", "CMF", "LMF", "RMF"][i % 8].into(); } }
        let n: Vec<f32> = (0..5).map(|f| c.formation_passung(5, f)).collect();
        assert!(n[3] > n[0] + 0.2, "3-5-2 suits, 4-3-3 does not: {n:?}");
        let x = |z: usize, v: usize, f: usize| Bewerbung { club: 5, plan: Plan { formation: f, stil: FREI, vorhaben: vec![v], ziel: Some(z) }, schritt: 4, antworten: vec![0.5, 0.5], ..Default::default() };
        let w = |c: &Career, y: &Bewerbung| c.bewerbung_wert(y).1;
        assert!(w(&c, &x(1, 0, 3)) > w(&c, &x(1, 0, 0)));
        let t = c.bewerbung_wert(&x(1, 0, 0)).0;
        // the reason is the true one, not the first on the list
        assert_eq!(c.bewerbung_grund(&x(1, 0, 0), &[0.6, 0.6, t[2].min(0.2), 0.6, 0.6, 0.6, 0.6], false), crate::tf!("tm.warum.formation.schlecht", "4-3-3"));
        // the goal: a relegation candidate promising the title, a title candidate promising to stay up
        let (l, n) = (c.world.clubs[5].league, c.world.leagues[c.world.clubs[5].league].teams.len());
        assert!(n >= 10, "{l}");
        for f in c.world.leagues[l].fixtures.iter_mut() { (f.hg, f.ag) = (-1, -1); } // before the season: the board's goal counts as it is
        c.world.clubs[5].goal_pos = n - 4;
        let (hoch, passt) = (c.ziel_passung(&x(4, 0, 0)), c.ziel_passung(&x(0, 0, 0)));
        assert!(hoch.1 == -1 && hoch.0 < 0.2 && passt == (1.0, 0), "{hoch:?} {passt:?}");
        c.world.clubs[5].goal_pos = 1;
        let (tief, passt) = (c.ziel_passung(&x(0, 0, 0)), c.ziel_passung(&x(4, 0, 0)));
        assert!(tief.1 == 1 && tief.0 < 0.2 && passt == (1.0, 0), "{tief:?} {passt:?}");
        c.world.clubs[5].goal_pos = n - 4;
        assert_eq!(c.ziel_passung(&Bewerbung { ziel_damals: 1, ..x(4, 0, 0) }), (1.0, 0), "it was fair when he made the plan");
        // a big name without results is no sure thing: an ordinary plan fails, own results carry it
        let y = Bewerbung { club: 5, plan: Plan { stil: FREI, vorhaben: vec![0], ziel: Some(4), formation: 3 }, schritt: 4, antworten: vec![0.0, 0.0], entscheid: 1, ..Default::default() };
        for (p, v) in [(20, true), (0, false)] {
            let mut d = trainer(16);
            d.world = c.world.clone();
            d.mgr_rep = d.world.clubs[5].rep + 20.0;
            d.world.clubs[5].goal_pos = 8;
            d.spiele.truncate(p);
            assert_eq!(w(&d, &y) >= b("zusage_ab"), v, "{p} matches: {:?}", d.bewerbung_wert(&y));
        }
    }

    #[test]
    fn bewerbung_bei_wackelndem_trainer_wartet() {
        let bau = || { let mut c = trainer(12); frei(&mut c, 5); let p = plaene(&c, 5).0; c.world.clubs[5].manager = "Jemand".into(); c.world.clubs[5].ki_bis = 0; c.world.clubs[5].pressure = 40.0; c.bewerben(5, p).unwrap(); c };
        // stays in office: nothing happens, then it lapses with a message; the pressure on him is untouched
        let mut c = bau();
        assert!(frage(&c, 5).is_none() && !c.bewerbung_haelt(5));
        let bis = verfall(c.abs()) - c.abs();
        tage(&mut c, bis - 1);
        assert!(c.bewerbung_bei(5).is_some() && c.world.clubs[5].pressure == 40.0 && c.world.clubs[5].manager == "Jemand");
        tage(&mut c, 1);
        assert!(c.bewerbung_bei(5).is_none());
        assert_eq!(c.inbox[0].body, crate::tf!("tm.verfall.text", c.world.clubs[5].name.clone()));
        // sacked: the questions come, then the answer
        let mut c = bau();
        tage(&mut c, 10);
        c.world.clubs[5].manager = "Interimstrainer".into();
        c.ki_entlassung(5);
        tage(&mut c, 1);
        antworten(&mut c, 5, true);
        tage(&mut c, b("antwort_tage") as u32);
        assert!(c.bewerbung_hat_angebot(5));
        // taking the offer ends every other application; the talks lead to the new club
        let i = c.inbox.iter().position(|m| matches!(m.action, Action::JobOffer { club: 5, .. })).unwrap();
        c.answer(i, true, 0);
        assert!(c.own == 5 && c.mgr.bewerbungen.is_empty());
        // sacked himself: an interest cannot be answered any more
        let mut c = bau();
        c.fire("x");
        assert!(c.mgr.bewerbungen.is_empty() && c.inbox.iter().any(|m| m.body == crate::tf!("tm.verfall.entlassen", c.world.clubs[5].name.clone())));
        // without a club a vacant post answers at once: no day passes
        frei(&mut c, 7);
        let p = plaene(&c, 7).0;
        c.bewerben(7, p).unwrap();
        antworten(&mut c, 7, true);
        assert!(c.bewerbung_hat_angebot(7) || c.bewerbung_bei(7).is_none());
    }

    #[test]
    fn bewerbung_verein_wartet_nicht_ewig() {
        // neither answers nor decides: the club asks nobody else before the limit and hires within the week after it
        let mut c = trainer(12);
        let k = c.world.leagues[c.league()].teams.iter().copied().find(|&k| k != c.own).unwrap();
        frei(&mut c, k);
        c.world.clubs[k].ki_bis = c.abs();
        let p = plaene(&c, k).0;
        c.bewerben(k, p).unwrap();
        let ende = b("halten_tage") as u32 + b("angebot_tage") as u32;
        for t in 1..=ende + 7 {
            tage(&mut c, 1);
            c.ki_woche();
            if t < b("halten_tage") as u32 { assert_eq!(c.world.clubs[k].manager, "Interimstrainer", "day {t}"); }
        }
        assert_ne!(c.world.clubs[k].manager, "Interimstrainer");
        tage(&mut c, 1);
        assert!(c.bewerbung_bei(k).is_none() && frage(&c, k).is_none());
        // withdrawn: the question closes, the club goes on at once, and is not kept waiting by a new try
        let mut c = trainer(12);
        frei(&mut c, k);
        c.world.clubs[k].ki_bis = c.abs();
        let p = plaene(&c, k).0;
        c.bewerben(k, p.clone()).unwrap();
        c.bewerbung_zurueckziehen(k);
        assert!(frage(&c, k).is_none() && c.bewerben(k, p).is_err());
        c.ki_woche();
        assert_ne!(c.world.clubs[k].manager, "Interimstrainer");
    }

    #[test]
    fn bewerbung_alter_spielstand() {
        let mut c = trainer(12);
        frei(&mut c, 5);
        c.mgr.an = true;
        c.bleiben_zusagen(1); // the promise to stay blocks no own application
        let mut j = serde_json::to_value(&c).unwrap();
        let m = j["mgr"].as_object_mut().unwrap();
        m.remove("bewerbungen");
        m.remove("bewerbung_sperre");
        m.insert("bewerbung".into(), serde_json::json!([5, 1, 0.5]));
        let p = std::env::temp_dir().join(format!("bewerbung-alt-{}.json", std::process::id()));
        std::fs::write(&p, j.to_string()).unwrap();
        let d = crate::game::load(&p);
        let _ = std::fs::remove_file(&p);
        let mut d = d.unwrap();
        assert!(d.mgr.bewerbung.is_none() && d.bewerbung_bei(5).is_some_and(|x| x.frei && x.schritt == 1 && x.antworten == [0.5]));
        d.bewerbung_antwort("5:1", "eigener");
        antworten(&mut d, 5, true);
        tage(&mut d, b("antwort_tage") as u32);
        assert!(d.bewerbung_hat_angebot(5) || d.bewerbung_bei(5).is_none());
        frei(&mut c, 6);
        c.bewerben(6, Plan { vorhaben: vec![0], ziel: Some(1), ..c.plan_vorlage() }).unwrap();
    }

    /// Measurement, not a check: how often clubs of three sizes accept typical plans (cargo test bewerbung_quoten -- --ignored --nocapture).
    #[test]
    #[ignore]
    fn bewerbung_quoten() {
        for (name, siege) in [("schwach", 4), ("wie erwartet", 6), ("stark", 8)] {
            let mut c = trainer(siege);
            for z in c.spiele.iter_mut().skip(siege).take(2) { z.gegentore = 0; } // two draws
            let (_, ppg) = c.eigene_bilanz();
            println!("Ergebnisse {name}: {:.2} Punkte je Spiel, Zielplatz-Verein {:?}, Note {:.2}", ppg.unwrap(), c.zielpunkte(), c.ergebnis_note());
            for (gr, diff) in [("kleiner", 15.0), ("gleich", 0.0), ("größer", -15.0)] {
                let (mut n, mut ja) = (0, [0; 4]);
                let mut summe = [0.0f32; 7];
                for k in (0..c.world.clubs.len()).filter(|&k| k != c.own && c.world.clubs[k].squad.len() >= 18).step_by(9).collect::<Vec<_>>() {
                    c.mgr_rep = c.world.clubs[k].rep + diff;
                    let (gut, schlecht) = plaene(&c, k);
                    n += 1;
                    // an ordinary application: own formation and style as they are, an aim by chance, the goal nearest to the club's
                    let z = ziele(&c.world, k).into_iter().min_by_key(|z| z.1.abs_diff(c.world.clubs[k].goal_pos)).unwrap();
                    let normal = Plan { vorhaben: vec![k % 4], ziel: Some(z.0), formation: k % 5, stil: (k / 5) % 10 };
                    let blind = Plan { vorhaben: vec![k % 4], ziel: Some(ziele(&c.world, k)[(k / 3) % ziele(&c.world, k).len()].0), formation: k % 5, stil: (k / 5) % 10 };
                    for (i, (p, a)) in [(gut, 0.5), (normal, 0.4), (blind, 0.2), (schlecht, -0.2)].into_iter().enumerate() {
                        let (t, w) = c.bewerbung_wert(&Bewerbung { club: k, plan: p, schritt: 4, antworten: vec![a, a], entscheid: 1, ..Default::default() });
                        if w >= b("zusage_ab") { ja[i] += 1; }
                        if i == 1 { for q in 0..7 { summe[q] += t[q]; } }
                    }
                }
                println!("  {gr:8} n={n}  guter Plan {:3.0} %  üblicher {:3.0} %  zufälliger {:3.0} %  schlechter {:3.0} %   Teilnoten üblich {:?}", 100.0 * ja[0] as f32 / n as f32, 100.0 * ja[1] as f32 / n as f32, 100.0 * ja[2] as f32 / n as f32, 100.0 * ja[3] as f32 / n as f32, summe.map(|s| (s / n as f32 * 100.0).round() / 100.0));
            }
        }
    }

    /// Measurement: a season day by day. How many coaches lose their job, and how many of those who wobble do so before an
    /// interest lapses (cargo test bewerbung_wackler -- --ignored --nocapture).
    #[test]
    #[ignore]
    fn bewerbung_wackler() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let mut wackler: std::collections::HashMap<usize, (u32, i32)> = Default::default();
        let mut entlassen = [0; 2];
        let mut warten = 0;
        while c.world.day < 361 && c.world.season == 0 {
            c.ultimatum = None; c.fired = false; c.press = None;
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
            let vor: Vec<bool> = (0..c.world.clubs.len()).map(|k| c.vakant(k)).collect();
            c.end_day().unwrap();
            let abs = c.abs();
            for k in 0..vor.len() {
                if !vor[k] && c.vakant(k) { entlassen[(c.world.clubs[k].league != c.league()) as usize] += 1; if let Some(w) = wackler.get_mut(&k) { if w.1 < 0 { w.1 = (abs - w.0) as i32; } } }
            }
            if crate::date::seit_start(abs) % 7 == 0 { let rep = c.mgr_rep; c.mgr_rep = 100.0; for (k, frei, ..) in c.trainermarkt() { if !frei { wackler.entry(k).or_insert((abs, -1)); } } c.mgr_rep = rep; }
            // an interest at a wobbling club, through the real days
            if c.world.day >= 201 && c.mgr.bewerbungen.len() < 3 {
                let k = c.trainermarkt().into_iter().filter(|x| x.2 && !x.1 && c.bewerbung_bei(x.0).is_none()).map(|x| x.0).max_by(|&p, &q| { let s = |k: usize| c.world.clubs[k].pressure / c.world.clubs[k].patience; s(p).total_cmp(&s(q)) });
                if let Some(k) = k { let p = plaene(&c, k).0; if c.bewerben(k, p).is_ok() { warten += 1; println!("Tag {} Interesse an {} (Platz {}, Ziel {}, Druck {:.0}/{:.0})", c.world.day, c.world.clubs[k].name, c.world.rank_of(k), c.world.clubs[k].goal_pos, c.world.clubs[k].pressure, c.world.clubs[k].patience); } }
            }
            for x in c.mgr.bewerbungen.clone() { while frage(&c, x.club).is_some() { let i = frage(&c, x.club).unwrap(); println!("Tag {} Frage: {}", c.world.day, c.inbox[i].body.replace('\n', " ")); c.answer(i, true, 0); } }
            for m in c.inbox.iter().filter(|m| m.day == c.world.day && m.season == c.world.season && ["tm.absage.titel", "tm.verfall.titel", "tm.besetzt.titel", "lb.bewerbung.zusage.betreff"].iter().any(|k| m.title == crate::tf!(k, m.from.clone()))) { println!("Tag {} {}: {}", c.world.day, m.title, m.body.replace('\n', " ")); }
        }
        let bald = |t: i32| wackler.values().filter(|w| w.1 >= 0 && w.1 <= t).count();
        println!("Entlassungen: {} in der eigenen Liga, {} in den anderen; Wackler {}, davon frei nach 60 Tagen {}, 90 {}, 120 {}, bis Saisonende {}; Bewerbungen {warten}", entlassen[0], entlassen[1], wackler.len(), bald(60), bald(90), bald(120), bald(999));
    }
}
