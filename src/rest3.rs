//! Rest of Paket 3: the manager as a person (manager.toml, §12), half-time talk and mind games (§6, kabine.toml),
//! the youth network (jugend.toml, §19) and the market of coaching jobs (the application itself: bewerbung.rs).
use crate::game::*;
use crate::mensch::{arr, zufall};
use crate::regeln::f;
use crate::world::*;
use serde::{Deserialize, Serialize};

pub const WERTE: [&str; 7] = [crate::id("menschenfuehrung"), crate::id("taktikwissen"), crate::id("autoritaet"), crate::id("medienwirkung"), crate::id("nachwuchsarbeit"), crate::id("fitnesswissen"), crate::id("verhandlungsgeschick")];
pub fn werte_de_t() -> [&'static str; 7] { [crate::inhalt::t("manager.wert.menschenfuehrung"), crate::inhalt::t("manager.wert.taktikwissen"), crate::inhalt::t("manager.wert.autoritaet"), crate::inhalt::t("manager.wert.medienwirkung"), crate::inhalt::t("manager.wert.nachwuchsarbeit"), crate::inhalt::t("manager.wert.fitnesswissen"), crate::inhalt::t("manager.wert.verhandlungsgeschick")] }
pub const STILE: [&str; 4] = [crate::id("hart"), crate::id("fuersorglich"), crate::id("diplomatisch"), crate::id("kumpelhaft")];
pub fn stile_de_t() -> [&'static str; 4] { [crate::inhalt::t("tp.last.hoch"), crate::inhalt::t("ui.rest3.fuersorglich"), crate::inhalt::t("ui.rest3.diplomatisch"), crate::inhalt::t("ui.rest3.kumpelhaft")] }
pub const PERSONA: [&str; 4] = [crate::id("traditionell"), crate::id("ehrgeizig"), crate::id("sparsam"), crate::id("geduldig")];
pub const SCHRITTE: [&str; 4] = [crate::id("projekt"), crate::id("spielstil"), crate::id("rueckfrage"), crate::id("reaktion")];

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Manager {
    pub an: bool,
    pub werte: [f32; 7],
    pub energie: f32,
    pub stress: f32,
    pub motivation: f32,
    pub stil: [f32; 4],
    /// Free-time slots used this week.
    pub frei: u8,
    /// Youth network: (country, strength, investment level 0…3), contacts (country, strength), running recruitments (talent key, until).
    pub netz: Vec<(String, f32, u8)>,
    pub kontakte: Vec<(String, f32)>,
    pub anwerbung: Vec<(String, u32)>,
    /// The talents of those recruitments as agreed (the fee shown is the fee booked), and those decided this month.
    pub geworben: Vec<Talent>,
    /// Keys of the talents the inbox or the page has shown already, those of the current list only.
    pub talente_bekannt: Vec<String>,
    /// Talents of this month's list another club has signed: (talent, club, reported in the inbox).
    pub weggeholt: Vec<(Talent, usize, bool)>,
    /// Running applications (bewerbung.rs) and clubs that do not listen again yet: (club, until).
    pub bewerbungen: Vec<crate::bewerbung::Bewerbung>,
    pub bewerbung_sperre: Vec<(usize, u32)>,
    /// Application of a save from before the plan: (club, step 0…3, summed answer effects); taken over in `load`.
    pub bewerbung: Option<(usize, u8, f32)>,
    /// Running talks about the coach's own contract with new clubs, one per club (jobverhandlung.rs).
    pub verhandlungen: Vec<crate::jobverhandlung::JobVerh>,
    /// The only talk of a save from before several at once; taken over in `load`.
    pub verh: Option<crate::jobverhandlung::JobVerh>,
}

/// A fictive U17 talent of a region (jugend.toml): visible from network 20, fixed per country and month.
#[derive(Serialize, Deserialize, Clone)]
pub struct Talent { pub key: String, pub name: String, pub land: String, pub alter: u8, pub ovr: f32, pub pot: f32, pub pos: String, pub wert: f64 }

/// Mind games about the table or the last matches: only when both clubs are in one table and have played in it.
pub(crate) const MIND_TABELLE: &[&str] = &["ui.mind.text.favorit", "ui.mind.text.favorit.4", "ui.mind.text.offen", "ui.mind.text.aussenseiter", "ui.mind.opt.respekt.3", "ui.mind.opt.sticheln.3"];

impl Career {
    fn m(k: &str) -> f32 { f("manager", k) }
    pub fn manager_an(&mut self) {
        if self.mgr.an { return; }
        for (i, w) in WERTE.iter().enumerate() { self.mgr.werte[i] = Self::m(&format!("start.werte.{w}")); }
        self.mgr.energie = Self::m("start.zustand.energie");
        self.mgr.stress = Self::m("start.zustand.stress");
        self.mgr.motivation = Self::m("start.zustand.motivation");
        self.mgr.an = true;
    }
    /// A skill of the manager after exhaustion (stress ≥ 70 up to −8, energy < 30 up to −6; manager.toml [abzug]).
    pub fn mgr_wert(&self, i: usize) -> f32 {
        if !self.mgr.an { return 50.0; }
        // switched off, the exhaustion would stay for good: nothing brings it down any more
        if !self.feature("manager") { return self.mgr.werte[i]; } // roh
        let a = |k: &str| Self::m(&format!("abzug.{k}"));
        let s = ((self.mgr.stress - a("stress_ab")) / (100.0 - a("stress_ab"))).clamp(0.0, 1.0) * a("stress_max");
        let e = ((a("energie_unter") - self.mgr.energie) / a("energie_unter")).clamp(0.0, 1.0) * a("energie_max");
        (self.mgr.werte[i] - s - e).clamp(0.0, 100.0)
    }
    /// Weekly: the job costs stress and energy, motivation drifts to the middle, the style fades (0.97).
    pub fn manager_woche(&mut self) {
        if !self.feature("manager") { return; } // roh
        self.manager_an();
        let w = |k: &str| Self::m(&format!("woche.{k}"));
        self.mgr.stress = (self.mgr.stress + w(crate::id("stress"))).clamp(0.0, 100.0);
        self.mgr.energie = (self.mgr.energie + w(crate::id("energie"))).clamp(0.0, 100.0);
        self.mgr.motivation += (50.0 - self.mgr.motivation) * w("motivation_zu_mitte");
        let ab = Self::m("stil.abklingen");
        for s in self.mgr.stil.iter_mut() { *s *= ab; }
        self.mgr.frei = 0;
    }
    /// Free time (manager.toml woche.zeitplaetze 3 a week): own decision, each slot −10 stress, +10 energy.
    pub fn freizeit(&mut self) -> Result<(), String> {
        self.manager_an();
        if self.mgr.frei as f32 >= Self::m("woche.zeitplaetze") { return Err(crate::inhalt::t("ui.rest3.diese_woche_ist_keine_freizeit").into()); }
        self.mgr.frei += 1;
        self.mgr.stress = (self.mgr.stress - 10.0).max(0.0);
        self.mgr.energie = (self.mgr.energie + 10.0).min(100.0);
        Ok(())
    }
    /// Behaviour collects style points (manager.toml [verhalten.*]).
    pub fn stil_punkte(&mut self, gruppe: &str, art: &str) {
        self.manager_an();
        if let Some(m) = crate::regeln::wert_oder("manager", &format!("verhalten.{gruppe}.{art}")).and_then(|v| v.as_object().cloned()) {
            for (k, v) in m { if let Some(i) = STILE.iter().position(|s| *s == k) { self.mgr.stil[i] += v.as_f64().unwrap_or(0.0) as f32; } }
        }
    }
    /// The recognisable style (at least 3 points and 35 % of all), else None.
    pub fn stil(&self) -> Option<usize> {
        let sum: f32 = self.mgr.stil.iter().sum();
        let (i, v) = self.mgr.stil.iter().enumerate().max_by(|a, b| a.1.partial_cmp(b.1).unwrap())?;
        (sum >= Self::m("stil.mindest_summe") && *v / sum >= Self::m("stil.mindest_anteil")).then_some(i)
    }
    /// Effect factor of a skill: 50 neutral, ±10 % at 0/100 (own decision: how the person's skills act on the game).
    pub fn mgr_faktor(&self, i: usize) -> f32 { 1.0 + 0.2 * (self.mgr_wert(i) - 50.0) / 100.0 }
    /// After an own match: following the assistant's line-up raises tactical knowledge (+0.3).
    pub fn manager_nach_spiel(&mut self) {
        self.manager_an();
        if self.co_lineup { self.mgr.werte[1] = (self.mgr.werte[1] + Self::m("taktik.folgt_rat")).min(100.0); }
    }

    // ------------------------------------------------------------ half-time talk and mind games (§6)
    /// After an own match: what did the coach say at half-time? (kabine.toml halbzeit_passung by the score at the break)
    /// The tones of the half-time talk (key, words).
    pub fn halbzeit_optionen() -> Vec<(String, String)> {
         [(crate::id("warm"), crate::inhalt::t("ui.rest3.ruhig_und_aufbauend")), (crate::id("sachlich"), crate::inhalt::t("ui.rest3.sachlich_mit_klaren_anweisungen")), (crate::id("bestimmt"), crate::inhalt::t("ui.rest3.bestimmt_jetzt_mehr")), (crate::id("hart"), crate::inhalt::t("ui.rest3.laut_und_hart")), (crate::id("lob"), crate::inhalt::t("ui.rest3.lob_fuer_die_erste_haelfte"))].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }
    /// The score at the break as the fit key of kabine.toml (rueckstand, fuehrung, remis).
    pub fn halbzeit_stand(gf: u8, ga: u8) -> &'static str { if gf < ga { crate::id("rueckstand") } else if gf > ga { crate::id("fuehrung") } else { crate::id("remis") } }
    /// The score at the break of a simulated match from its events (own goals first).
    pub fn halbzeit_tore(&self, res: &MatchResult) -> (u8, u8) {
        let home = res.h == self.own;
        let (mut gf, mut ga) = (0, 0);
        for e in res.events.iter().filter(|e| e.min <= 45 && (e.kind == 0 || e.kind == 1)) {
            // an own goal carries the side it counts for
            let tor_fuer_uns = (e.side == 0) == home;
            if tor_fuer_uns { gf += 1; } else { ga += 1; }
        }
        (gf, ga)
    }
    /// Tone effect as in the conversation engine plus the fit to the score; the team's morale gets half of the mean (ansprachen.py:30).
    pub fn halbzeit_antwort(&mut self, stand: &str, ton: &str) -> String {
        let pass = crate::regeln::f_oder("kabine", &format!("halbzeit_passung.{stand}.{ton}"), 0.0);
        let mut summe = 0.0;
        let sq: Vec<usize> = self.xi.clone();
        for &p in &sq {
            let pl = &self.world.players[p];
            let chs: Vec<f32> = (0..10).map(|i| crate::mensch::cw(pl, i)).collect();
            summe += crate::mensch::ton_aenderung(ton, &chs, 50.0, self.vertrauen(p)) * self.mgr_faktor(0) + pass;
        }
        let mittel = if sq.is_empty() { 0.0 } else { summe / sq.len() as f32 };
        self.hz_wirkung = mittel;
        for &p in &sq { self.moral_wirkung(p, mittel / 2.0, 0, &crate::tf!("ui.rest3.halbzeitansprache", ton)); }
        let tendenz = f("kabine", "ansprache.form_schwelle");
        if mittel >= tendenz { for &p in &sq { self.world.players[p].form += 0.5; } }
        if mittel <= -tendenz { for &p in &sq { self.world.players[p].form -= 0.5; } }
        self.stil_punkte(crate::id("ton"), match ton { "warm" => "einfuehlsam", "sachlich" => "sachlich", "hart" => "hart", "bestimmt" => "bestimmt", _ => crate::id("offen") });
        let urteil = if mittel >= 2.0 { crate::inhalt::t("ui.rest3.die_ansprache_kam_an") } else if mittel <= -2.0 { crate::inhalt::t("ui.rest3.die_ansprache_ging_daneben") } else { crate::inhalt::t("ui.rest3.die_ansprache_verpuffte") };
        // what it brought, in numbers (Fabian 23.11.): the team's morale, the form, and a push for the one it reached most
        let mut s = format!("{urteil} {}", crate::tf!("ans.wirkung", format!("{:+.1}", mittel / 2.0).replace('.', ",")));
        if mittel >= tendenz { s = format!("{s} {}", crate::inhalt::t("ans.form_plus")); } else if mittel <= -tendenz { s = format!("{s} {}", crate::inhalt::t("ans.form_minus")); }
        if mittel >= 2.0 {
            if let Some(&p) = sq.iter().max_by(|a, b| crate::mensch::cw(&self.world.players[**a], crate::mensch::EHRGEIZ).partial_cmp(&crate::mensch::cw(&self.world.players[**b], crate::mensch::EHRGEIZ)).unwrap()) {
                self.world.players[p].form += 1.0;
                s = format!("{s} {}", crate::tf!("ans.push", self.world.players[p].name.clone()));
            }
        }
        s
    }
    /// One player addressed after the match: praise or criticism, judged against his grade (spieltag.toml note_*).
    pub fn spieler_ansprechen(&mut self, p: usize, lob: bool, note: f32) -> String {
        let k = |x: &str| f("spieltag", &format!("teamgespraech.{x}"));
        let stark = note >= f("spieltag", "bericht.note_spieler_des_spiels");
        let schwach = note <= f("spieltag", "bericht.note_schwach_spieler");
        let d = match (lob, stark, schwach) {
            (true, true, _) => 3.0 + k("note_verdient"),
            (true, _, true) => k("note_hohl"),
            (true, _, _) => 1.5,
            (false, true, _) => k("note_unfair"),
            (false, _, true) => k("note_verdient") + 0.5,
            (false, _, _) => -1.5,
        };
        let n = self.world.players[p].name.clone();
        self.moral_wirkung(p, d, 0, crate::inhalt::t(if lob { "ans.lob" } else { "ans.kritik" }));
        self.beziehung(p, d / 2.0, crate::inhalt::t(if lob { "ans.lob" } else { "ans.kritik" }));
        crate::tf!("ans.einzeln", n, format!("{d:+.0}"))
    }
    /// Mind games the day before a match: statement × balance of strength (favourite, open, underdog) → morale and media.
    pub fn mind_games_frage(&mut self) {
        if !self.feature("manager") { return; } // roh
        let Some(f_) = self.next_match() else { return };
        // not before every match (Fabian 23.11.: the same question again and again): at most every ten days
        let abs = self.abs();
        if self.mensch.co_sperre.iter().any(|x| x.0 == "mind" && abs < x.1) { return; } // roh
        self.mensch.co_sperre.retain(|x| x.0 != "mind"); // roh
        self.mensch.co_sperre.push(("mind".into(), abs + 10)); // roh
        let g = if f_.h == self.own { f_.a } else { f_.h };
        let d = crate::mensch::kaderstaerke(&self.world, self.own) - crate::mensch::kaderstaerke(&self.world, g);
        let lage = if d >= 2.0 { crate::id("favorit") } else if d <= -2.0 { crate::id("aussenseiter") } else { crate::id("offen") };
        let gn = self.world.clubs[g].name.clone();
        // the opponent in the words (Fabian 24.11.: "the same every time, the same for every opponent"): their coach,
        // their best player, both places; title, question and the three answers each from their own bag
        let trainer = { let m = crate::inhalt::anzeige(&self.world.clubs[g].manager).to_string(); if m.is_empty() { gn.clone() } else { m } };
        let star = self.world.clubs[g].squad.iter().copied().max_by(|a, b| self.world.players[*a].ovr.partial_cmp(&self.world.players[*b].ovr).unwrap()).map(|p| self.world.players[p].name.clone()).unwrap_or_else(|| gn.clone());
        // without a common table with matches in it nobody speaks of places or of what they showed lately
        let plaetze = self.world.plaetze(g, self.own);
        let ohne = if plaetze.is_some() { &[][..] } else { MIND_TABELLE };
        let (rg, ro) = plaetze.unwrap_or_default();
        let kt = self.vkey("ui.mind.titel", &gn);
        let titel = crate::tf!(&kt, gn.clone());
        let kx = self.vkey_ohne(&format!("ui.mind.text.{lage}"), ohne, &gn);
        let text = crate::tf!(&kx, gn.clone(), trainer.clone(), star.clone(), rg, ro);
        let mut opts = vec![];
        for key in [crate::id("respekt"), crate::id("selbstbewusst"), crate::id("sticheln")] {
            let k = self.vkey_ohne(&format!("ui.mind.opt.{key}"), ohne, &gn);
            opts.push((key.to_string(), crate::tf!(&k, gn.clone(), trainer.clone(), star.clone())));
        }
        self.msg(4, crate::inhalt::t("ui.medien.pressestelle"), &titel, &text, Action::Wahl { art: format!("mind:{lage}"), bezug: vec![], optionen: opts });
        // whoever left the press to the assistant leaves the talk before the match to him too (Kai 27.12.)
        if self.co_press { self.delegieren(0); }
    }
    pub fn mind_antwort(&mut self, lage: &str, key: &str) -> String {
        let mo = crate::regeln::f_oder("kabine", &format!("mind.{key}.moral.{lage}"), 0.0);
        let me = crate::regeln::f_oder("kabine", &format!("mind.{key}.medien.{lage}"), 0.0) * self.mgr_faktor(3);
        for p in self.xi.clone() { self.moral_wirkung(p, mo, 0, &crate::tf!("ui.rest3.mind_games", crate::inhalt::t(&format!("ui.mind.ton.{key}")))); }
        if me != 0.0 { self.klima(0.0, me, 0.0, &crate::tf!("ui.rest3.mind_games", crate::inhalt::t(&format!("ui.mind.ton.{key}")))); }
        self.stil_punkte(crate::id("presse"), if key == crate::id("sticheln") { crate::id("angriff") } else if key == crate::id("respekt") { crate::id("ruhig") } else { crate::id("locker") });
        crate::inhalt::t("ui.rest3.gesagt_ist_gesagt").into()
    }

    // ------------------------------------------------------------ youth network (§19, jugend.toml)
    fn j(k: &str) -> f32 { f("jugend", k) }
    pub fn netz_an(&mut self) {
        if !self.mgr.netz.is_empty() { return; }
        let heim = crate::cups::country(&self.world.leagues[self.league()]).unwrap_or_default();
        let scout: Vec<String> = self.scouts.iter().filter_map(|s| s.league.and_then(|l| crate::cups::country(&self.world.leagues[l]))).collect();
        let mut laender: Vec<String> = self.world.leagues.iter().filter_map(|l| crate::cups::country(&l)).collect();
        laender.sort();
        laender.dedup();
        for l in laender {
            let s = if l == heim { Self::j("netz.start_heimat") } else if scout.contains(&l) { Self::j("netz.start_scout") } else { Self::j("netz.start_fremd") };
            self.mgr.netz.push((l, s, 0));
        }
    }
    fn jugendleiter(&self) -> f32 { self.stab.iter().filter(|s| s.rolle == 4).map(|s| s.f).fold(0.0, f32::max) }
    /// What the investment levels 0…3 cost per country and month (the page shows it, netz_monat books it).
    pub fn netz_stufenkosten() -> [f64; 4] { let k = arr("jugend", "netz.invest_kosten"); std::array::from_fn(|i| k[i].as_f64().unwrap()) }
    /// The running costs of all countries a month.
    pub fn netz_kosten(&self) -> f64 { let k = Self::netz_stufenkosten(); self.mgr.netz.iter().map(|r| k[r.2 as usize]).sum() }
    /// What a talent costs when he signs: (fee once, wage a year, years of contract), all from the balance.
    pub fn talent_kosten(t: &Talent) -> (f64, f64, u32) {
        let a = |k: &str| Self::j(&format!("anwerbung.{k}")) as f64;
        ((t.wert * a(crate::id("entschaedigung"))).max(a("mindest_entschaedigung")), f("akademie", "aufnahme.gehalt") as f64, f("akademie", "aufnahme.jahre") as u32)
    }
    /// The days until the list of talents changes.
    pub fn talente_tage(&self) -> u32 { 30 - crate::date::seit_start(self.abs()) % 30 }
    /// Monthly: investment and youth leader grow a region, without care it decays 0.6; contacts grow; costs are booked.
    pub fn netz_monat(&mut self) {
        self.netz_an();
        let jl = self.jugendleiter() / 100.0 * self.mgr_faktor(4);
        let zuw = arr("jugend", "netz.invest_zuwachs");
        let summe = self.netz_kosten();
        for r in self.mgr.netz.iter_mut() {
            let st = r.2 as usize;
            let plus = zuw[st].as_f64().unwrap() as f32 + if st > 0 { Self::j("netz.leiter_zuwachs") * jl } else { 0.0 };
            r.1 = (r.1 + if st > 0 { plus } else { -Self::j("netz.verfall") }).clamp(0.0, 100.0);
        }
        for k in self.mgr.kontakte.iter_mut() { k.1 = (k.1 + Self::j("kontakt.zuwachs") * jl.max(0.8)).min(100.0); }
        if summe > 0.0 { self.book(crate::inhalt::t("ui.main.jugendnetz"), -summe); }
    }
    pub fn netz_stufe(&mut self, land: &str, stufe: u8) { if let Some(r) = self.mgr.netz.iter_mut().find(|r| r.0 == land) { r.2 = stufe.min(3); } }
    pub fn kontakt_knuepfen(&mut self, land: &str) -> Result<(), String> {
        if self.mgr.kontakte.len() as f32 >= Self::j("kontakt.hoechstens") { return Err(crate::inhalt::t("ui.rest3.mehr_kontakte_gehen_nicht").into()); }
        if self.mgr.kontakte.iter().any(|k| k.0 == land) { return Err(crate::inhalt::t("ui.rest3.dort_gibt_es_schon_einen").into()); }
        self.book(crate::inhalt::t("ui.main.jugendnetz"), -(Self::j("kontakt.kosten") as f64));
        self.mgr.kontakte.push((land.to_string(), Self::j("kontakt.start")));
        Ok(())
    }
    /// The talents a region shows this month (from network 20), at most liste_hoechstens over all regions.
    pub fn talente(&self) -> Vec<Talent> {
        let monat = crate::date::seit_start(self.abs()) / 30;
        let mut v: Vec<Talent> = self.mgr.netz.iter().filter(|r| r.1 >= Self::j("netz.sicht_ab")).flat_map(|r| (0..3).map(move |i| Self::talent(&r.0, r.1, monat, i))).collect();
        v.truncate(Self::j("spieler.liste_hoechstens") as usize);
        // decided already: he is ours or has said no
        v.retain(|t| !self.mgr.geworben.iter().any(|g| g.key == t.key) || self.mgr.anwerbung.iter().any(|a| a.0 == t.key));
        v.retain(|t| !self.mgr.weggeholt.iter().any(|w| w.0.key == t.key));
        v
    }
    /// The talents for the page: the running recruitments first, as agreed, then the others of this month.
    pub fn talente_seite(&self) -> Vec<Talent> {
        let laeuft: Vec<Talent> = self.mgr.geworben.iter().filter(|g| self.mgr.anwerbung.iter().any(|a| a.0 == g.key)).cloned().collect();
        let rest: Vec<Talent> = self.talente().into_iter().filter(|t| !laeuft.iter().any(|g| g.key == t.key)).collect();
        laeuft.into_iter().chain(rest).collect()
    }
    fn netz_von(&self, land: &str) -> f32 { self.mgr.netz.iter().find(|r| r.0 == land).map_or(0.0, |r| r.1) }
    /// The sentence about the deadline (page and message); None when we may not recruit anywhere yet or the switch is off.
    /// The grace period runs from the first day of the list: a country is strong enough to recruit long after its talents
    /// show, so no talent is seen later than that.
    pub fn abwerbe_frist(&self) -> Option<String> {
        let ab = Self::j("netz.anwerben_ab");
        if !self.feature("nachwuchs") || !self.mgr.netz.iter().any(|r| r.1 >= ab) { return None; } // roh
        let rest = (Self::j("abwerben.schonfrist_tage") as u32).saturating_sub(crate::date::seit_start(self.abs()) % 30);
        Some(if rest > 0 { crate::tf!("ui.jn.frist_in", format!("{ab:.0}"), rest) } else { crate::tf!("ui.jn.frist_jetzt", format!("{ab:.0}")) })
    }
    /// Daily (Kai 23.12.): after the grace period a club of his country may sign a talent we could recruit ourselves; never
    /// one we are recruiting. He is a real player there. The names come in one message a week at most.
    pub fn abwerben_tag(&mut self) {
        let abs = self.abs();
        let monat = (crate::date::seit_start(abs) / 30).to_string();
        self.mgr.weggeholt.retain(|w| w.0.key.split('|').nth(1) == Some(monat.as_str()));
        let tag = crate::date::seit_start(abs) % 30;
        let frist = Self::j("abwerben.schonfrist_tage") as u32;
        if tag < frist || !self.feature("nachwuchs") { return; } // roh
        for t in self.talente() {
            if self.netz_von(&t.land) < Self::j("netz.anwerben_ab") || self.mgr.anwerbung.iter().any(|a| a.0 == t.key) || zufall(&["2026", crate::id("abwerben"), &t.key, &abs.to_string()]) >= Self::j("abwerben.je_tag") { continue; }
            // a club of the country he fits: he is behind its first team, but not hopelessly
            let w = &self.world;
            let zu: Vec<usize> = (0..w.clubs.len()).filter(|&c| c != self.own && w.erste_von(c).is_none() && w.leagues[w.clubs[c].league].land == t.land && !w.clubs[c].squad.is_empty()
                && w.profis(c) < crate::regeln::f("jugendakademie", "absolventen.kader_hoechstens") as usize && (0.0..=Self::j("abwerben.abstand")).contains(&(w.clubs[c].level - t.ovr))).collect();
            if zu.is_empty() { continue; }
            let c = zu[(zufall(&["2026", crate::id("abwerben_wer"), &t.key]) * zu.len() as f32) as usize % zu.len()];
            let nat = self.world.land_nat(self.world.clubs[c].league);
            let p = self.nachwuchs_anlegen(c, t.name.clone(), &t.pos, t.alter, t.ovr, t.pot, nat, 0);
            self.world.players[p].joined = abs;
            self.mgr.weggeholt.push((t, c, false));
        }
        if (tag - frist) % 7 != 6 && tag != 29 { return; }
        let neu: Vec<(Talent, usize)> = self.mgr.weggeholt.iter().filter(|w| !w.2).map(|w| (w.0.clone(), w.1)).collect();
        if neu.is_empty() { return; }
        for w in self.mgr.weggeholt.iter_mut() { w.2 = true; }
        let zeilen: Vec<String> = neu.iter().map(|(t, c)| crate::tf!("ui.jn.weg_zeile", crate::tf!("ui.wort.name_alter_land", t.name, t.alter, crate::nationen::anzeige(&t.land)), self.world.clubs[*c].name)).collect();
        let k = self.vkey("ui.jn.weg_text", &neu[0].0.key);
        self.msg(1, crate::inhalt::t("meldung.absender.jugendleiter"), &crate::tf!("ui.jn.weg_titel", neu.len()), &format!("{}\n\n{}", crate::inhalt::t(&k), zeilen.join(crate::id("\n"))), Action::None);
    }
    /// Talent `i` of a country in a month, at that network strength.
    fn talent(land: &str, netz: f32, monat: u32, i: u32) -> Talent {
        let pos = [crate::id("GK"), crate::id("CB"), crate::id("LB"), crate::id("RB"), crate::id("DMF"), crate::id("CMF"), crate::id("AMF"), crate::id("LMF"), crate::id("RMF"), crate::id("LWF"), crate::id("RWF"), crate::id("CF")];
        let key = format!("{land}|{monat}|{i}");
        let z = |k: &str| zufall(&["2026", crate::id("talent"), &key, k]);
        let ovr = 36.0 + z(crate::id("o")) * 14.0 + netz / 20.0;
        let pot = (ovr + 15.0 + z(crate::id("p")) * 25.0).min(92.0);
        let name = format!("{} {}", [crate::inhalt::t("ui.rest3.ilyas"), crate::inhalt::t("ui.rest3.mattia"), crate::inhalt::t("ui.rest3.kofi"), crate::inhalt::t("ui.rest3.yannick"), crate::inhalt::t("ui.rest3.sami"), crate::inhalt::t("ui.rest3.oskar"), crate::inhalt::t("ui.rest3.rui"), crate::inhalt::t("ui.rest3.lev"), crate::inhalt::t("ui.rest3.dario"), crate::inhalt::t("ui.game.anton")][(z(crate::id("v")) * 10.0) as usize % 10], [crate::inhalt::t("ui.rest3.varga"), crate::inhalt::t("ui.rest3.okoro"), crate::inhalt::t("ui.rest3.silva"), crate::inhalt::t("ui.akademie.novak"), crate::inhalt::t("ui.game.haas"), crate::inhalt::t("ui.rest3.moreau"), crate::inhalt::t("ui.rest3.ricci"), crate::inhalt::t("ui.rest3.berg"), crate::inhalt::t("ui.rest3.petrov"), crate::inhalt::t("ui.rest3.lund")][(z(crate::id("n")) * 10.0) as usize % 10]);
        let (alter, posi) = (15 + (z(crate::id("a")) * 3.0) as u8 % 3, pos[(z(crate::id("x")) * 12.0) as usize % 12].to_string());
        Talent { key: key.clone(), name, land: land.to_string(), alter, ovr, pot, pos: posi, wert: round_money(10_000.0 + (pot as f64 - 55.0).max(0.0) * 15_000.0) }
    }
    /// The talents on the list now are known (the page shows them): no message about them.
    pub fn talente_gesehen(&mut self) { self.mgr.talente_bekannt = self.talente().into_iter().map(|t| t.key).collect(); }
    /// Daily: talents new on the list come in one message; the one about an older list goes, its names are gone.
    pub fn talente_melden(&mut self) {
        let neu: Vec<Talent> = self.talente().into_iter().filter(|t| !self.mgr.talente_bekannt.contains(&t.key)).collect();
        if neu.is_empty() { return; }
        self.talente_gesehen();
        self.inbox.retain(|m| m.karte != "jugendnetz"); // roh
        if !self.feature("nachwuchs") { return; } // roh
        let zeilen: Vec<String> = neu.iter().map(|t| crate::tf!("ui.jn.mail.zeile", crate::tf!("ui.wort.name_alter_land", t.name, t.alter, crate::nationen::anzeige(&t.land)), pos_de(&t.pos), crate::pages::stufe_wort(t.pot), money(Self::talent_kosten(t).0))).collect();
        let k = self.vkey("ui.jn.mail.text", &neu[0].key);
        let schluss = crate::tf!("ui.jn.mail.schluss", format!("{:.0}", Self::j("netz.anwerben_ab")), self.talente_tage());
        let schluss = match self.abwerbe_frist() { Some(f) => format!("{schluss} {f}"), None => schluss };
        let text = format!("{}\n\n{}\n\n{schluss}", crate::inhalt::t(&k), zeilen.join(crate::id("\n")));
        self.msg(1, crate::inhalt::t("meldung.absender.jugendleiter"), &crate::tf!("ui.jn.mail.titel", neu.len()), &text, Action::None);
        if let Some(m) = self.inbox.first_mut() { m.karte = crate::id("jugendnetz").into(); }
    }
    /// Recruit a talent (from network 35): 28 days, at most 2 at once; chance 0.25 + 0.45·network + 0.15·contact + 0.2·(own − their reputation).
    pub fn anwerben(&mut self, t: &Talent) -> Result<(), String> {
        let netz = self.mgr.netz.iter().find(|r| r.0 == t.land).map(|r| r.1).unwrap_or(0.0);
        if netz < Self::j("netz.anwerben_ab") { return Err(crate::tf!("ui.rest3.das_netz_in_ist_noch", crate::nationen::anzeige(&t.land), format!("{:.0}", Self::j("netz.anwerben_ab")))); }
        if self.mgr.anwerbung.len() as f32 >= Self::j("anwerbung.gleichzeitig") { return Err(crate::inhalt::t("ui.rest3.es_laufen_schon_zwei_anwerbungen").into()); }
        if self.mgr.anwerbung.iter().any(|a| a.0 == t.key) { return Err(crate::inhalt::t("ui.rest3.laeuft_schon").into()); }
        let abs = self.abs();
        self.mgr.anwerbung.push((t.key.clone(), abs + Self::j("anwerbung.dauer_tage") as u32));
        self.mgr.geworben.push(t.clone());
        Ok(())
    }
    /// Daily: finished recruitments decide with the fixed chance; a success joins the academy and costs 25 % of his value (at least 10 000 €).
    pub fn anwerbung_tag(&mut self) {
        let abs = self.abs();
        let fertig: Vec<String> = self.mgr.anwerbung.iter().filter(|a| abs >= a.1).map(|a| a.0.clone()).collect();
        self.mgr.anwerbung.retain(|a| abs < a.1);
        for key in fertig {
            let land = key.split('|').next().unwrap_or("").to_string();
            let monat: u32 = key.split('|').nth(1).and_then(|m| m.parse().ok()).unwrap_or(0);
            let netz = self.mgr.netz.iter().find(|r| r.0 == land).map(|r| r.1).unwrap_or(0.0) / 100.0;
            let kontakt = self.mgr.kontakte.iter().find(|k| k.0 == land).map(|k| k.1).unwrap_or(0.0) / 100.0;
            let a = |k: &str| Self::j(&format!("anwerbung.{k}"));
            let chance = a(crate::id("basis")) + a("netz_gewicht") * netz + a("kontakt_gewicht") * kontakt + a("ruf_gewicht") * (self.club().rep - 50.0) / 100.0;
            // as agreed; a recruitment from a save without that: the talent of that month again
            let i = key.split('|').nth(2).and_then(|i| i.parse().ok()).unwrap_or(0);
            let t = self.mgr.geworben.iter().find(|t| t.key == key).cloned().unwrap_or_else(|| Self::talent(&land, netz * 100.0, monat, i));
            if zufall(&["2026", crate::id("anwerbung"), &key]) < chance {
                let (ent, gehalt, jahre) = Self::talent_kosten(&t);
                self.book(crate::inhalt::t("ui.rest3.abloesen_jugend"), -ent);
                let id = self.world.new_id();
                let (attrs, pp) = self.world.werte_erzeugen(id, &t.pos, t.ovr);
                let season = self.world.season;
                let pl = Player { nat: 0, id, name: t.name.clone(), pos: t.pos.clone(), age: t.alter, ovr: t.ovr, pot: t.pot, talent: 1.0, no: 0, team: self.own as i32, youth: 17, form: 0.0, fit: 100.0, gf: 0.0, morale: 60.0, inj: 0, inj_name: String::new(), susp: 0,
                    wage: gehalt, contract_end: season + jahre, value: t.wert, apps: 0, goals: 0, assists: 0, rsum: 0.0, rn: 0, yellow: 0, last: vec![], know: 1.0,
                    listed: false, persona: 0, unhappy_days: 0, benched: 0, promise: 0, program: 0, joined: abs, talk_day: 0, ps: Default::default(), leihe: None, ent: Default::default(), st: Default::default(), attrs, pp, style: 0, skills: 0, db: false, profil: crate::world::Profil { koerper: crate::world::koerper_erzeugen(id, &t.pos), ..Default::default() } };
                let idx = self.world.players.len();
                self.world.players.push(pl);
                self.world.clubs[self.own].squad.push(idx);
                self.msg(1, crate::inhalt::t("meldung.absender.jugendleiter"), &crate::tf!("ui.rest3.kommt_zu_uns", t.name), &crate::tf!("ui.rest3.jahre_wechselt_in_unsere_akademie", t.name, t.alter, crate::nationen::anzeige(&t.land), money(ent)), Action::None);
                self.msg_sammeln("akademie_kommt", Some(idx), &t.name);
            } else {
                self.msg(1, crate::inhalt::t("meldung.absender.jugendleiter"), &crate::tf!("ui.rest3.sagt_ab", t.name), crate::inhalt::t("ui.rest3.seine_familie_hat_sich_fuer"), Action::None);
                self.msg_sammeln("akademie_absage", None, &t.name);
            }
        }
        // the decided ones stay known while their month's list is up, so nobody is asked twice
        let (monat, laufend) = ((crate::date::seit_start(abs) / 30).to_string(), &self.mgr.anwerbung);
        self.mgr.geworben.retain(|t| laufend.iter().any(|a| a.0 == t.key) || t.key.split('|').nth(1) == Some(monat.as_str()));
    }

    // ------------------------------------------------------------ applying for a vacant job (laufbahn.toml [bewerbung])
    /// Vacant posts (interim coaches), at most motor.vakanzen_hoechstens, that fit the coach's reputation.
    pub fn vakanzen(&self) -> Vec<usize> {
        let rt = self.mgr_rep / 100.0;
        let luft = f("laufbahn", "interesse.ruf_luft");
        let mut v: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.clubs[c].manager == "Interimstrainer" && self.world.clubs[c].rep / 100.0 <= (rt + luft).min(self.lizenz_grenze())).collect(); // roh
        v.sort_by(|a, b| self.world.clubs[*b].rep.partial_cmp(&self.world.clubs[*a].rep).unwrap());
        v.truncate(f("laufbahn", "motor.vakanzen_hoechstens") as usize);
        v
    }
    /// The coach market (Fabian 23.11.): every vacant post and every coach on a hot seat, with whether we may apply
    /// (reputation and licence) and why not: (club, vacant, reachable, reason key).
    pub fn trainermarkt(&self) -> Vec<(usize, bool, bool, &'static str)> {
        let mut v: Vec<(usize, bool, bool, &'static str)> = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.erste_von(c).is_none() && self.world.leagues[self.world.clubs[c].league].detail <= 1).filter_map(|c| {
            let cl = &self.world.clubs[c];
            let frei = cl.manager == "Interimstrainer"; // roh
            // a hot seat: far below the goal after a few matches, or the board's patience nearly used up
            let gespielt = self.world.table(cl.league).iter().find(|r| r.club == c).map(|r| r.p).unwrap_or(0);
            let wackelt = !frei && ((gespielt >= 6 && self.world.rank_of(c) as i32 - cl.goal_pos as i32 >= 4) || (cl.pressure > 0.0 && cl.pressure >= 0.7 * cl.patience));
            let laeuft = self.bewerbung_bei(c).is_some();
            if !frei && !wackelt && !laeuft { return None; }
            let grund = self.stelle_grund(c, frei);
            Some((c, frei, grund.is_empty(), grund))
        }).collect();
        v.sort_by(|a, b| (self.bewerbung_bei(b.0).is_some(), b.1, b.2).cmp(&(self.bewerbung_bei(a.0).is_some(), a.1, a.2)).then(self.world.clubs[b.0].rep.partial_cmp(&self.world.clubs[a.0].rep).unwrap()));
        v.truncate(40);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manager_netz() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.manager_an();
        let e0 = c.mgr_wert(0);
        for _ in 0..12 { c.manager_woche(); }
        assert!(c.mgr.stress > 70.0 && c.mgr_wert(0) < e0, "exhaustion lowers the skills");
        c.freizeit().unwrap();
        c.stil_punkte("ton", "hart");
        c.stil_punkte("ton", "hart");
        c.stil_punkte("ton", "hart");
        assert_eq!(c.stil(), Some(0));
        c.netz_an();
        let heim = c.mgr.netz.iter().find(|r| r.1 >= 25.0).map(|r| r.0.clone()).unwrap();
        assert!(c.talente().iter().any(|t| t.land == heim));
        c.netz_stufe(&heim, 3);
        for _ in 0..3 { c.netz_monat(); }
        let t = c.talente().into_iter().find(|t| t.land == heim).unwrap();
        c.anwerben(&t).unwrap();
    }
    /// What the page says the network costs is what the month books, from the balance, not from the transfer budget.
    #[test]
    fn netz_kosten_wie_gebucht() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.netz_an();
        let l: Vec<String> = c.mgr.netz.iter().take(3).map(|r| r.0.clone()).collect();
        for (i, x) in l.iter().enumerate() { c.netz_stufe(x, i as u8 + 1); }
        let (soll, kasse, budget) = (c.netz_kosten(), c.club().balance, c.transfer_budget);
        assert_eq!((Career::netz_stufenkosten(), soll), ([0.0, 6_000.0, 18_000.0, 45_000.0], 69_000.0));
        c.netz_monat();
        assert_eq!((c.club().balance, c.transfer_budget), (kasse - soll, budget));
    }
    /// The fee and wage shown when he is asked are booked, although the month has changed and the network has grown by then;
    /// a no costs nothing, and every recruitment gets an answer.
    #[test]
    fn talent_kosten_wie_gebucht() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.netz_an();
        for r in c.mgr.netz.iter_mut() { r.1 = 60.0; }
        c.world.day = 71;
        let (mut ja, mut nein) = (0, 0);
        for _ in 0..12 {
            let t = c.talente_seite().into_iter().find(|t| !c.mgr.geworben.iter().any(|g| g.key == t.key)).unwrap();
            c.anwerben(&t).unwrap();
            let (abloese, gehalt, jahre) = Career::talent_kosten(&t);
            c.world.day += 27;
            for r in c.mgr.netz.iter_mut() { r.1 += 3.0; }
            let (kasse, budget, kader, post) = (c.club().balance, c.transfer_budget, c.club().squad.len(), c.inbox.len());
            c.anwerbung_tag();
            assert!(c.mgr.anwerbung.len() == 1 && c.talente_seite()[0].wert == t.wert, "still running, as agreed");
            c.world.day += 1;
            c.anwerbung_tag();
            assert!(c.mgr.anwerbung.is_empty() && c.inbox.len() > post, "an answer");
            assert!(!c.talente_seite().iter().any(|x| x.key == t.key), "not asked twice");
            assert_eq!(c.transfer_budget, budget);
            if c.club().squad.len() > kader {
                ja += 1;
                let p = &c.world.players[*c.club().squad.last().unwrap()];
                assert_eq!((c.club().balance, p.wage, p.contract_end, &p.name), (kasse - abloese, gehalt, c.world.season + jahre, &t.name));
            } else { nein += 1; assert_eq!(c.club().balance, kasse); }
        }
        assert!(ja > 0 && nein > 0, "{ja} yes, {nein} no");
    }
    /// A save from before knows only the key of a running recruitment; it loads and still gets its answer.
    #[test]
    fn anwerbung_aus_altem_stand() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.netz_an();
        for r in c.mgr.netz.iter_mut() { r.1 = 60.0; }
        c.world.day = 71;
        let t = c.talente()[0].clone();
        c.anwerben(&t).unwrap();
        let mut x = serde_json::to_value(&c).unwrap();
        let m = x["mgr"].as_object_mut().unwrap();
        assert!(m.remove("geworben").is_some() && m.remove("talente_bekannt").is_some());
        let datei = std::env::temp_dir().join(format!("calciom-jugendnetz-{}.json", std::process::id()));
        std::fs::write(&datei, serde_json::to_vec(&x).unwrap()).unwrap();
        let mut g = crate::game::load(&datei).unwrap();
        let _ = std::fs::remove_file(&datei);
        assert!(g.mgr.geworben.is_empty() && g.mgr.anwerbung.len() == 1);
        g.world.day += 28;
        let n = g.inbox.len();
        g.anwerbung_tag();
        assert!(g.mgr.anwerbung.is_empty() && g.inbox.len() == n + 1 && g.inbox[0].title.contains(&t.name));
    }
    /// One message for all new talents, never the same ones again, the next list replaces it; none when the page has shown
    /// them or the switch is off.
    #[test]
    fn neue_talente_in_einer_nachricht() {
        let post = |c: &Career| c.inbox.iter().filter(|m| m.karte == "jugendnetz").map(|m| m.body.clone()).collect::<Vec<_>>();
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.talente_melden();
        assert!(post(&c).is_empty(), "nothing before the network runs");
        c.netz_an();
        c.mgr.netz[1].1 = 30.0;
        c.world.day = 62;
        let t = c.talente();
        assert!(t.len() >= 6);
        c.talente_melden();
        let p = post(&c);
        assert!(p.len() == 1 && t.iter().all(|t| p[0].contains(&t.name) && p[0].contains(&money(Career::talent_kosten(t).0))));
        c.inbox.clear();
        for _ in 0..20 { c.world.day += 1; c.talente_melden(); }
        assert!(post(&c).is_empty(), "the same list is no news");
        c.world.day = 91;
        c.talente_melden();
        c.world.day = 121;
        c.talente_melden();
        assert_eq!(post(&c).len(), 1, "the newer list replaces the older one");
        c.inbox.clear();
        c.world.day = 151;
        c.talente_gesehen();
        c.talente_melden();
        c.world.day = 181;
        c.set_feature("nachwuchs", false);
        c.talente_melden();
        assert!(post(&c).is_empty());
    }
    /// Another club signs a talent only after the grace period, only where we may recruit, never one we are recruiting;
    /// he is a real player there, reported once; a save from before loads.
    #[test]
    fn andere_vereine_holen_talente() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.netz_an();
        let da: Vec<String> = c.mgr.netz.iter().map(|r| r.0.clone()).filter(|l| c.world.leagues.iter().filter(|x| x.land == *l).map(|x| x.teams.len()).sum::<usize>() > 10).take(2).collect();
        let (stark, schwach) = (da[0].clone(), da[1].clone());
        for r in c.mgr.netz.iter_mut() { r.1 = if r.0 == stark { 60.0 } else if r.0 == schwach { 34.0 } else { 4.0 }; }
        // the test clubs are all much stronger than a 16-year-old: some small ones
        for (k, x) in c.world.clubs.iter_mut().enumerate() { if k > 0 { x.level = 55.0; x.squad.truncate(24); } }
        let (mut weg, mut post) = (0, 0);
        for monat in 1..13 {
            c.world.day = crate::date::KARRIERE_START + monat * 30;
            c.abwerben_tag();
            let liste = c.talente();
            assert!(liste.iter().any(|t| t.land == schwach) && c.mgr.weggeholt.is_empty(), "a new list starts clean");
            let unser = liste.iter().find(|t| t.land == stark).unwrap().clone();
            c.mgr.anwerbung.clear();
            c.anwerben(&unser).unwrap();
            c.inbox.clear();
            for d in 1..30 {
                c.world.day = crate::date::KARRIERE_START + monat * 30 + d;
                let n = c.world.players.len();
                c.abwerben_tag();
                assert!(d >= 12 || c.mgr.weggeholt.is_empty(), "grace period, day {d}");
                for p in &c.world.players[n..] { assert!(p.team > 0 && c.world.clubs[p.team as usize].squad.iter().any(|&q| c.world.players[q].id == p.id), "a real player of a real club"); }
            }
            assert!(c.mgr.weggeholt.iter().all(|w| w.0.land == stark && w.0.key != unser.key && w.2 && !c.talente().iter().any(|t| t.key == w.0.key)));
            let text: Vec<&crate::game::Msg> = c.inbox.iter().filter(|m| m.cat == 1).collect();
            assert!(text.len() <= 3 && c.mgr.weggeholt.iter().all(|w| text.iter().filter(|m| m.body.contains(&w.0.name)).count() == 1), "each one reported once");
            weg += c.mgr.weggeholt.len(); post += text.len();
        }
        assert!(weg > 1 && weg < 20 && post <= weg, "now and then, not all: {weg} of 24");
        c.set_feature("nachwuchs", false);
        c.world.day += 1; c.abwerben_tag();
        let n = c.mgr.weggeholt.len();
        for d in 0..28 { c.world.day = crate::date::KARRIERE_START + 13 * 30 + 1 + d; c.abwerben_tag(); }
        assert!(c.mgr.weggeholt.is_empty() && c.abwerbe_frist().is_none(), "switched off ({n})");
        let mut x = serde_json::to_value(&c.mgr).unwrap();
        assert!(x.as_object_mut().unwrap().remove("weggeholt").is_some());
        assert!(serde_json::from_value::<Manager>(x).unwrap().weggeholt.is_empty());
    }
}
