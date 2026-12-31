//! Scouting assignments (konzepte/scouting.md Teil 3, 23.11.2026): player search, watching one player, exploring a
//! league, a second opinion, finding a successor. Scouts propose only players the club can afford and who would come
//! (3.3); a fresh search brings its first proposals after 3–5 days. Numbers in assets/regeln/scouting.toml [auftrag].
use crate::game::*;
use crate::mensch::zufall;
use crate::regeln::f;
use crate::world::*;
use serde::{Deserialize, Serialize};

pub const SUCHE: u8 = 0;
pub const BEOBACHTEN: u8 = 1;
pub const GEBIET: u8 = 2;
pub const ZWEITE: u8 = 3;
pub const NACHFOLGER: u8 = 4;
/// Where a scout's message comes from (Msg.herkunft, texts ui.scout.herkunft.*); 0: not known (older saves, other messages).
pub const AUS_AUFTRAG: u8 = 1;
pub const AUF_ANFRAGE: u8 = 2;
pub const EIGENER_TIPP: u8 = 3;
pub const ARTEN: [&str; 5] = [crate::id("suche"), crate::id("beobachten"), crate::id("gebiet"), crate::id("zweite"), crate::id("nachfolger")];

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Auftrag {
    pub id: u32,
    pub art: u8,
    /// The scout by name (scouts come and go, their index changes).
    pub scout: String,
    /// Position group (scoutbericht.rs gruppe) for searches.
    pub gruppe: String,
    pub alter_min: u8,
    pub alter_max: u8,
    /// The league to work in (None: the scout's region).
    pub liga: Option<usize>,
    /// The player of a watch, second opinion or successor assignment.
    pub spieler: Option<usize>,
    /// Show players up to 15 % over budget in their own section.
    pub knapp: bool,
    pub start: u32,
    pub ende: u32,
    /// Players being looked at right now (at most `auftrag.im_blick`).
    pub im_blick: Vec<usize>,
    /// Proposals with their points (at most 6, the better replace the worse).
    pub vorschlaege: Vec<(usize, f32)>,
    /// Looked at and not good enough, or already proposed once.
    pub gesehen: Vec<usize>,
    pub fertig: bool,
    /// How far the search reaches (Fabian 24.11.): 0 the league, 1 its country, 2 its continent, 3 the world; for 1 and 2
    /// the country or continent code it is about.
    #[serde(default)]
    pub weite: u8,
    #[serde(default)]
    pub weite_wo: String,
    /// Minimum role strength (successor: his own minus 3).
    #[serde(default)]
    pub staerke_min: f32,
    /// A player profile to search for (scouting.toml [profil.*]) or "wie" with a model player.
    #[serde(default)]
    pub profil: String,
    #[serde(default)]
    pub vorbild: Option<usize>,
    /// The player search a scout was put on (type, "plays like", position, fee …); empty: none.
    #[serde(default)]
    pub suche: crate::suchprofil::Suchprofil,
}

fn a(k: &str) -> f32 { f("scouting", &format!("auftrag.{k}")) }

impl Career {
    /// The club's yearly wage limit: the target wage share of the expected turnover plus what the board added or was moved.
    pub fn gehalt_grenze(&self) -> f64 {
        self.umsatz_prognose() * (a(crate::id("gehaltsquote")) as f64).min(self.gehaltsquote()) * self.szenario_gehalt_faktor() + self.gehalt_plus + self.world.zuschuss(self.own)
    }
    /// The club's wage room: the wage limit minus the current wage bill.
    pub fn gehalt_frei(&self) -> f64 { (self.gehalt_grenze() - self.gehaelter() - self.gehalt_zugesagt()).max(0.0) }
    /// Konzept 3.3: can we do it? None if yes, else the reason's text key. `knapp`: up to 15 % over budget counts.
    pub fn machbar(&self, p: usize, knapp: bool) -> Option<&'static str> {
        let pl = &self.world.players[p];
        // the lock of open_neg comes first: before the next window no money and no reputation helps
        if self.gesperrt_bis(p).is_some() { return Some(if pl.leihe.is_some() { "ui.auftrag.grund.leihe" } else if self.fester_wechsel(p).is_some() { "ui.auftrag.grund.vergeben" } else { "ui.auftrag.grund.frisch" }); }
        // no work permit (arbeitserlaubnis.rs): neither the scouts nor the search suggest him
        if self.erlaubnis_verstoss(self.own, p).is_some() { return Some("ui.auftrag.grund.erlaubnis"); }
        let rand = if knapp { 1.0 + a("knapp_drueber") as f64 } else { 1.0 };
        if pl.team >= 0 && self.ask_price(p) > self.kauf_mittel() * rand { return Some("ui.auftrag.grund.budget"); }
        let wunsch = crate::verhandlung::wunschgehalt(pl, self.world.lohn_basis(p, self.own), self.world.lohnniveau(self.own), 2);
        if wunsch > self.gehalt_frei() * rand { return Some("ui.auftrag.grund.gehalt"); }
        // would he come? The same rule he answers by when we ask him
        if self.winkt_ab(p) { return Some("ui.auftrag.grund.kommt_nicht"); }
        if pl.inj as f32 >= a("verletzt_ab") { return Some("ui.auftrag.grund.verletzt"); }
        None
    }
    /// The scouts only bring players whose name is not far above ours (reputation like the base knowledge), long before
    /// one would wave us off.
    fn scout_schlaegt_vor(&self, p: usize, knapp: bool) -> bool {
        let pl = &self.world.players[p];
        let ruf = pl.ovr * f("scouting", "grundwissen.ruf_ovr") + if pl.team >= 0 { self.world.clubs[pl.team as usize].rep * (1.0 - f("scouting", "grundwissen.ruf_ovr")) } else { 0.0 };
        self.club().rep >= ruf - a("prestige_luecke") && self.machbar(p, knapp).is_none()
    }
    /// How well a player fits the assignment's profile, 0–100: the mean percentile of the profile's numbers against his
    /// league's position group, or for "wie" the likeness to the model player. None without numbers to judge.
    pub fn profil_passung(&self, p: usize, x: &Auftrag) -> Option<f32> {
        if x.profil == crate::id("wie") { let v = x.vorbild?; return crate::statistik::aehnliche(&self.world, v, &[p], 1).first().map(|y| y.1); }
        let keys: Vec<String> = crate::regeln::wert_oder("scouting", &format!("profil.{}.zahlen", x.profil))?.as_array()?.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
        let pl = &self.world.players[p];
        if pl.team < 0 { return None; }
        let gr = crate::scoutbericht::gruppe(&pl.pos);
        let (st, _) = crate::statistik::saison_von(&self.world, p);
        let vergleich = crate::statistik::liga_vergleich(&self.world, self.world.clubs[pl.team as usize].league, gr);
        let werte: Vec<f32> = crate::statistik::kernzahlen(gr).into_iter().filter(|k| keys.iter().any(|x| x == k.0)).filter_map(|(_, fk, _)| crate::statistik::perzentil(&vergleich, fk, fk(&st)?, false)).collect();
        (!werte.is_empty()).then(|| werte.iter().sum::<f32>() / werte.len() as f32)
    }
    pub fn auftraege_laufend(&self) -> usize { self.auftraege.iter().filter(|x| !x.fertig).count() }
    /// Starts an assignment: one per scout, at most as many as the club level allows.
    pub fn auftrag_anlegen(&mut self, mut x: Auftrag, tage: u32) -> Result<String, String> {
        if self.auftraege_laufend() >= self.auftraege_max() { return Err(crate::tf!("ui.scouting.mehr_als_auftraege_gleichzeitig_erlaubt", self.auftraege_max())); }
        if !self.scouts.iter().any(|s| s.name == x.scout) { return Err(crate::inhalt::t("sup.kein_scout").into()); }
        if self.auftraege.iter().any(|y| !y.fertig && y.scout == x.scout) { return Err(crate::tf!("ui.auftrag.scout_belegt", x.scout.clone())); }
        if matches!(x.art, BEOBACHTEN | ZWEITE | NACHFOLGER) && x.spieler.is_none() { return Err(crate::inhalt::t("ui.auftrag.spieler_fehlt").into()); }
        if x.art == NACHFOLGER {
            let p = x.spieler.unwrap();
            let pl = &self.world.players[p];
            x.gruppe = crate::scoutbericht::gruppe(&pl.pos).to_string();
            x.alter_max = pl.age.saturating_sub(1).max(17);
            x.staerke_min = self.rollen_staerke(p, &x.gruppe) - a("nachfolger_abstand");
        }
        self.auftrag_id += 1;
        x.id = self.auftrag_id;
        x.start = self.abs();
        x.ende = self.abs() + tage;
        let t = crate::tf!("ui.auftrag.gestartet", x.scout.clone(), crate::inhalt::t(&format!("ui.auftrag.art.{}", ARTEN[x.art as usize])));
        if let Some(s) = self.scout_index(&x.scout) { self.scouts[s].pause = false; }
        self.auftraege.push(x);
        Ok(t)
    }
    /// The scout has something to do, of either kind of assignment.
    pub fn scout_beauftragt(&self, s: usize) -> bool {
        let x = &self.scouts[s];
        x.watch.is_some() || x.p.as_ref().is_some_and(|p| p.auftrag_bis > self.abs()) || self.auftraege.iter().any(|y| !y.fertig && y.scout == x.name)
    }
    /// Fabian 28.12.: ends everything the scout is doing, and he brings no tips of his own either until his next
    /// assignment. What he found so far stays, also on the list; an assignment without proposals leaves it.
    pub fn scout_pausieren(&mut self, s: usize) {
        let p = self.person(s);
        (p.auftrag_bis, p.profil) = (0, None);
        let x = &mut self.scouts[s];
        (x.watch, x.pause) = (None, true);
        let name = x.name.clone();
        self.auftraege.retain(|y| y.fertig || y.scout != name || !y.vorschlaege.is_empty());
        for y in self.auftraege.iter_mut().filter(|y| y.scout == name) { y.fertig = true; }
    }
    pub fn scouts_pausieren(&mut self) { for s in 0..self.scouts.len() { self.scout_pausieren(s); } }
    fn scout_index(&self, name: &str) -> Option<usize> { self.scouts.iter().position(|s| s.name == name) }
    /// The leagues an assignment searches: its own league, else the scout's region, else the own league.
    fn auftrag_ligen(&self, x: &Auftrag) -> Vec<usize> {
        // a country, a continent or the world: every league there the scout may work in
        if x.weite > 0 {
            let s = self.scout_index(&x.scout).unwrap_or(0);
            let passt = |l: usize| match x.weite { 1 => crate::preise::liga_land(&self.world, l) == x.weite_wo, 2 => crate::transferki::land_info(&crate::preise::liga_land(&self.world, l)).0 == x.weite_wo, _ => true };
            let v: Vec<usize> = (0..self.world.leagues.len()).filter(|&l| passt(l) && (l == self.league() || self.gebiet_erlaubt(s, Some(l)))).collect();
            if !v.is_empty() { return v; }
        }
        if let Some(l) = x.liga { return vec![l]; }
        let s = self.scout_index(&x.scout).and_then(|s| self.scouts[s].league);
        vec![s.unwrap_or(self.league())]
    }
    /// Who fits a search: group, age, strength floor, not ours, affordable (or just over with `knapp`).
    fn auftrag_passt(&self, x: &Auftrag, p: usize) -> bool {
        let pl = &self.world.players[p];
        if pl.youth != 0 || pl.team < 0 || self.gehoert_uns(p) { return false; }
        if !x.gruppe.is_empty() && crate::scoutbericht::gruppe(&pl.pos) != x.gruppe { return false; }
        if (x.alter_min > 0 && pl.age < x.alter_min) || (x.alter_max > 0 && pl.age > x.alter_max) { return false; }
        if x.staerke_min > 0.0 && self.rollen_staerke(p, &x.gruppe) < x.staerke_min - 2.0 { return false; }
        self.scout_schlaegt_vor(p, x.knapp) && (x.suche.aktiv() == 0 || self.profil_passt(p, &x.suche, false))
    }
    /// Puts the first free scout on a player search, where it looks (else in his own area).
    pub fn suche_beauftragen(&mut self, k: &crate::suchprofil::Suchprofil, tage: u32) -> Result<String, String> {
        let analyst = self.analyst();
        let scout = (0..self.scouts.len()).find(|&s| Some(s) != analyst && !self.scout_beauftragt(s)).map(|s| self.scouts[s].name.clone()).ok_or_else(|| crate::inhalt::t("sup.kein_scout").to_string())?;
        let x = Auftrag { art: SUCHE, scout, liga: k.liga, weite: (k.liga.is_none() && !k.land.is_empty()) as u8, weite_wo: k.land.clone(), suche: k.clone(), ..Default::default() };
        self.auftrag_anlegen(x, tage)
    }
    /// One day of all assignments (Konzept 3.4): discover, look at, propose; summary message once a day.
    pub fn auftraege_tag(&mut self) {
        let abs = self.abs();
        let mut neu: Vec<(usize, usize)> = vec![];
        for k in 0..self.auftraege.len() {
            if self.auftraege[k].fertig { continue; }
            let x = self.auftraege[k].clone();
            let Some(s) = self.scout_index(&x.scout) else { self.auftraege[k].fertig = true; continue };
            let pe = self.person(s).clone();
            // a week of expenses, by distance
            if (abs - x.start) % 7 == 0 && abs > x.start {
                let fern = if self.auftrag_ligen(&x).iter().any(|&l| l != self.league()) { 1 } else { 0 };
                let sp = crate::mensch::arr("scouting", "einsatz.spesen_woche")[fern].as_f64().unwrap() * self.world.klein(self.own);
                self.book(crate::inhalt::t("profil.teil.8"), -sp);
            }
            let heim = self.scouts[s].league.map_or(false, |l| self.auftrag_ligen(&x).contains(&l));
            let tempo = a("je_tag") / 100.0 * pe.f[0] / 70.0 * if heim { 1.0 } else { a("fremd_faktor") };
            match x.art {
                BEOBACHTEN | ZWEITE => {
                    let p = x.spieler.unwrap();
                    let k2 = (self.world.players[p].know + tempo * if x.art == ZWEITE { 0.5 } else { 1.0 }).min(1.0);
                    self.world.players[p].know = k2;
                    self.wissen_gesehen(p);
                    let dauer = if x.art == ZWEITE { a("zweite_tage") as u32 } else { u32::MAX };
                    if k2 >= f("scouting", "wissen.genau_ab") / 100.0 || abs >= x.ende || abs >= x.start + dauer {
                        if x.art == ZWEITE { self.zweite_meinung(s, p); } else { self.bericht_von(s, p, crate::inhalt::t("ui.scouting.bericht"), AUF_ANFRAGE); }
                        self.auftraege[k].fertig = true;
                    }
                }
                GEBIET => {
                    if abs >= x.ende {
                        self.gebiet_abschluss(s, x.liga.unwrap_or(self.league()));
                        self.auftraege[k].fertig = true;
                    }
                }
                _ => {
                    // discover: 1 + network/40 a day (home region ×1,5), the hidden good ones preferred
                    let n = ((1.0 + pe.f[3] / 40.0) * if heim { 1.5 } else { 1.0 }).round() as usize;
                    if self.auftraege[k].im_blick.len() < a("im_blick") as usize {
                        let pool: Vec<usize> = self.auftrag_ligen(&x).iter().flat_map(|&l| self.world.leagues[l].teams.clone()).filter(|&t| t != self.own)
                            .flat_map(|t| self.world.clubs[t].squad.clone()).filter(|p| !x.gesehen.contains(p) && !x.im_blick.contains(p) && !x.vorschlaege.iter().any(|v| v.0 == *p)).filter(|&p| self.auftrag_passt(&x, p)).collect();
                        let niveau = self.club().level;
                        let mut w: Vec<f32> = pool.iter().map(|&p| {
                            let st = self.rollen_staerke(p, crate::scoutbericht::gruppe(&self.world.players[p].pos));
                            let unbekannt = 1.0 - self.grundwissen(p);
                            ((st - niveau) / 5.0).exp().min(20.0) * (1.0 + unbekannt * (0.5 + pe.f[0] / 100.0)) * (0.5 + zufall(&[crate::id("auftrag"), &x.id.to_string(), &p.to_string()]))
                        }).collect();
                        for _ in 0..n.min(pool.len()) {
                            if w.iter().sum::<f32>() <= 0.0 { break; }
                            let i = self.world.rng.weighted(&w);
                            w[i] = 0.0;
                            self.auftraege[k].im_blick.push(pool[i]);
                        }
                    }
                    // look at those in view; at the report threshold judge them
                    for p in self.auftraege[k].im_blick.clone() {
                        let k2 = (self.world.players[p].know + tempo).min(1.0);
                        self.world.players[p].know = k2;
                        self.wissen_gesehen(p);
                        if k2 < f("scouting", "wissen.bericht_ab") / 100.0 { continue; }
                        let y = &mut self.auftraege[k];
                        y.im_blick.retain(|&q| q != p);
                        y.gesehen.push(p);
                        let b = self.scout_urteil(p);
                        if b.urteil > 4 { continue; }
                        // a profile search proposes only who plays like the profile (or like the model player)
                        if !x.profil.is_empty() && self.profil_passung(p, &x).map_or(true, |s| s < f("scouting", "profil_schwelle")) { continue; }
                        let y = &mut self.auftraege[k];
                        if y.vorschlaege.len() >= 6 {
                            let (i, schwach) = y.vorschlaege.iter().enumerate().min_by(|a, b| a.1 .1.partial_cmp(&b.1 .1).unwrap()).map(|(i, v)| (i, v.1)).unwrap();
                            if b.punkte <= schwach { continue; }
                            y.vorschlaege.remove(i);
                        }
                        y.vorschlaege.push((p, b.punkte));
                        neu.push((s, p));
                    }
                    // a proposal whose verdict fell to "Nicht holen" with more knowledge drops out
                    let alt = self.auftraege[k].vorschlaege.clone();
                    let bleiben: Vec<(usize, f32)> = alt.into_iter().filter(|&(p, _)| self.scout_urteil(p).urteil <= 4).collect();
                    self.auftraege[k].vorschlaege = bleiben;
                    if abs >= x.ende { self.auftraege[k].fertig = true; }
                }
            }
        }
        if !neu.is_empty() { self.vorschlaege_melden(&neu); }
    }
    /// One message a day for all new proposals (Konzept Teil 7), "Sofort holen" first.
    fn vorschlaege_melden(&mut self, neu: &[(usize, usize)]) {
        let mut v: Vec<(usize, usize, usize)> = neu.iter().map(|&(s, p)| (self.scout_urteil(p).urteil, s, p)).collect();
        v.sort();
        let sofort = v.iter().filter(|x| x.0 == 0).count();
        let zeilen: Vec<String> = v.iter().map(|&(u, s, p)| {
            let pl = &self.world.players[p];
            let club = if pl.team >= 0 { self.world.clubs[pl.team as usize].name.clone() } else { String::new() };
            crate::tf!("ui.auftrag.zeile", pl.name.clone(), club, pl.age, crate::inhalt::t(&format!("ui.sb.urteil.{u}")), self.scouts[s].name.clone())
        }).collect();
        let titel = if sofort > 0 { crate::tf!("ui.auftrag.neu_sofort", v.len(), sofort) } else { crate::tf!("ui.auftrag.neu", v.len()) };
        let von = self.scouts[v[0].1].name.clone();
        let p = v[0].2;
        for &(_, s, q) in &v { let (lo, hi) = self.ovr_range(q); let abs = self.abs(); self.person(s).pruefen.push((q, (lo + hi) / 2.0, abs)); }
        self.msg(if sofort > 0 { 1 } else { 6 }, &von, &titel, &zeilen.join(crate::id("\n")), Action::Report { pid: p });
        self.inbox[0].herkunft = AUS_AUFTRAG;
    }
    /// A full report of one player from scout `s` (inbox, with the report card).
    pub fn bericht_von(&mut self, s: usize, p: usize, art: &str, herkunft: u8) {
        // the verdict of the scouting concept (scoutbericht.rs) under the short estimate
        let body = format!("{}\n\n{}", self.report_text(p), self.urteil_text(p));
        let (lo, hi) = self.ovr_range(p);
        let abs = self.abs();
        self.person(s).pruefen.push((p, (lo + hi) / 2.0, abs));
        let (n2, sn) = (self.world.players[p].name.clone(), self.scouts[s].name.clone());
        self.msg(6, &sn, &format!("{art}{n2}"), &body, Action::Report { pid: p });
        self.inbox[0].herkunft = herkunft;
    }
    /// Konzept 3.2 "Zweite Meinung": another scout's view, his personality moves the points; the difference is shown.
    fn zweite_meinung(&mut self, s: usize, p: usize) {
        let b = self.scout_urteil(p);
        let typ = self.person(s).typ as usize % crate::scouting::TYPEN.len();
        let bias = crate::regeln::f_oder("scouting", &format!("persoenlichkeit.{}.bias", crate::scouting::TYPEN[typ]), 0.0);
        let urteil = self.urteil_stufe(&b, bias);
        let (n, sn) = (self.world.players[p].name.clone(), self.scouts[s].name.clone());
        let satz = if urteil == b.urteil { crate::inhalt::t("ui.auftrag.zweite.gleich").to_string() } else if urteil < b.urteil { crate::inhalt::t("ui.auftrag.zweite.besser").to_string() } else { crate::inhalt::t("ui.auftrag.zweite.schlechter").to_string() };
        let body = crate::tf!("ui.auftrag.zweite.text", sn.clone(), n.clone(), crate::inhalt::t(&format!("ui.sb.urteil.{urteil}")), crate::inhalt::t(&format!("ui.sb.urteil.{}", b.urteil)), satz);
        self.msg(6, &sn, &crate::tf!("ui.auftrag.zweite.titel", n), &body, Action::Report { pid: p });
        self.inbox[0].herkunft = AUF_ANFRAGE;
    }
    /// Konzept 3.2 "Gebiet erkunden": the league's regulars get better known (+15) and the ten most interesting are named.
    fn gebiet_abschluss(&mut self, s: usize, l: usize) {
        let mut alle: Vec<(usize, f32)> = vec![];
        for t in self.world.leagues[l].teams.clone() {
            if t == self.own { continue; }
            let lvl = self.world.clubs[t].level;
            for p in self.world.clubs[t].squad.clone() {
                if self.world.players[p].youth != 0 { continue; }
                if self.world.players[p].ovr >= lvl - 1.0 { let k = &mut self.world.players[p].know; *k = (*k + a("gebiet_plus") / 100.0).min(1.0); self.wissen_gesehen(p); }
                if self.scout_schlaegt_vor(p, false) { alle.push((p, self.rollen_staerke(p, crate::scoutbericht::gruppe(&self.world.players[p].pos)) - self.club().level + self.moneyball(p) * 0.5)); }
            }
        }
        alle.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let zeilen: Vec<String> = alle.iter().take(10).map(|&(p, _)| { let pl = &self.world.players[p]; format!("{} ({}, {}, {})", pl.name, pos_de(&pl.pos), pl.age, self.world.clubs[pl.team as usize].name) }).collect();
        let sn = self.scouts[s].name.clone();
        let p = alle.first().map(|x| x.0);
        self.msg(6, &sn, &crate::tf!("ui.auftrag.gebiet.titel", self.world.leagues[l].anzeige()), &crate::tf!("ui.auftrag.gebiet.text", zeilen.join(crate::id("\n"))), p.map_or(Action::None, |p| Action::Report { pid: p }));
        self.inbox[0].herkunft = AUS_AUFTRAG;
    }
}

impl Career {
    /// The data analyst (Konzept 3.1, 5.2): a scout with that task, from club level 3.
    pub fn analyst(&self) -> Option<usize> { self.scouts.iter().position(|s| s.p.as_ref().map_or(false, |p| p.aufgabe == 2)) }
    pub fn analyst_erlaubt(&self) -> bool { self.scout_stufe() + 1 >= a("analyst_ab_stufe") as usize }
    /// The leagues whose extended numbers we see (Konzept Spielerstatistiken 8.1): every detailed league, and with an
    /// analyst 3 more results-only leagues (strongest first), 3 more from judgement 60 and from 75.
    pub fn analyst_ligen(&self) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.world.leagues.len()).filter(|&l| self.world.leagues[l].detail < 2).collect();
        // bought data packages count like the analyst's leagues for their season
        v.extend(self.datenpakete.iter().filter(|x| x.1 == self.world.season && x.0 < self.world.leagues.len()).map(|x| x.0));
        if let Some(s) = self.analyst() {
            let u = self.scouts[s].p.as_ref().map_or(50.0, |p| p.f[0]);
            let n = 3 + if u >= 60.0 { 3 } else { 0 } + if u >= 75.0 { 3 } else { 0 };
            let mut rest: Vec<usize> = (0..self.world.leagues.len()).filter(|&l| self.world.leagues[l].detail == 2 && self.world.leagues[l].teams.len() >= 8).collect();
            rest.sort_by(|x, y| crate::statistik::liga_staerke(&self.world, *y).partial_cmp(&crate::statistik::liga_staerke(&self.world, *x)).unwrap());
            v.extend(rest.into_iter().take(n));
        }
        v
    }
    /// The price of a league's data package for a season (Statistik 8.1): by the league's strength, in the club's money scale.
    pub fn datenpaket_preis(&self, l: usize) -> f64 {
        crate::world::round_money(crate::regeln::f("scouting", "datenpaket.basis") as f64 * (crate::statistik::liga_staerke(&self.world, l) as f64 / 70.0).powi(3) * self.skala())
    }
    pub fn datenpaket_kaufen(&mut self, l: usize) -> Result<String, String> {
        let s = self.world.season;
        if self.datenpakete.contains(&(l, s)) { return Err(crate::inhalt::t("ui.daten.schon").into()); }
        let preis = self.datenpaket_preis(l);
        if preis > self.club().balance.max(0.0) + self.transfer_budget { return Err(crate::inhalt::t("tv.drama.rueckmeldung.budget").into()); }
        self.book(crate::inhalt::t("ui.daten.buchung"), -preis);
        self.datenpakete.push((l, s));
        Ok(crate::tf!("ui.daten.gekauft", self.world.leagues[l].anzeige(), money(preis)))
    }
    /// Konzept 5.2 "Auffällige Zahlen", once a week: performance against price in the analyst's leagues, ten players with a
    /// sentence each; a hit lifts the knowledge to 15 ("heard of"). A weak analyst looks at goals more than at xG and falls
    /// for hot streaks more often.
    pub fn analyst_woche(&mut self) {
        let Some(s) = self.analyst().filter(|&s| !self.scouts[s].pause) else { return };
        let u = self.scouts[s].p.as_ref().map_or(50.0, |p| p.f[0]);
        let gut = ((u - 40.0) / 40.0).clamp(0.0, 1.0);
        let eigene = self.league();
        let ligen = self.analyst_ligen();
        let mut treffer: Vec<(usize, f32, f32)> = vec![];
        for &l in &ligen {
            if l == eigene { continue; }
            for &t in &self.world.leagues[l].teams {
                for &p in &self.world.clubs[t].squad {
                    let pl = &self.world.players[p];
                    if pl.youth != 0 || self.gehoert_uns(p) { continue; }
                    let (st, _) = crate::statistik::saison_von(&self.world, p);
                    let min = crate::statistik::get(&st, crate::statistik::MIN) as f32;
                    if min < a("analyst_min") { continue; }
                    let Some(e) = crate::statistik::einfluss90(&st) else { continue };
                    let tore90 = crate::statistik::get(&st, crate::statistik::TORE) as f32 * 90.0 / min;
                    let xg90 = crate::statistik::get(&st, crate::statistik::XG) as f32 / 1000.0 * 90.0 / min;
                    // the weak analyst swaps xG for goals in the attack part
                    let roh = e + (1.0 - gut) * (tore90 - xg90);
                    let um = crate::statistik::umrechnen(&self.world, roh, l, eigene, 0);
                    let geschrumpft = (um * min + a("analyst_mittel") * 600.0) / (min + 600.0);
                    let jung = (23.0 - pl.age as f32).max(0.0) * 0.05;
                    let preis = (pl.value.max(1e5) as f32).log10();
                    treffer.push((p, geschrumpft + jung - a("analyst_preisgewicht") * (preis - 6.0), um));
                }
            }
        }
        treffer.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
        let zehn: Vec<(usize, f32, f32)> = treffer.into_iter().filter(|x| self.scout_schlaegt_vor(x.0, true)).take(10).collect();
        if zehn.is_empty() { return; }
        let mut zeilen = vec![];
        for &(p, _, um) in &zehn {
            let k = self.world.players[p].know.max(a("analyst_wissen") / 100.0);
            self.world.players[p].know = k;
            let pl = &self.world.players[p];
            let l = self.world.clubs[pl.team as usize].league;
            zeilen.push(crate::tf!("ui.analyst.zeile", pl.name.clone(), pos_de(&pl.pos), pl.age, self.world.clubs[pl.team as usize].name.clone(), self.world.leagues[l].anzeige(), format!("{um:.2}"), money(pl.value)));
        }
        let n = self.scouts[s].name.clone();
        self.analyst_liste = zehn.iter().map(|x| x.0).collect();
        self.msg(6, &n, crate::inhalt::t("ui.analyst.titel"), &format!("{}\n{}", crate::inhalt::t("ui.analyst.einleitung"), zeilen.join(crate::id("\n"))), Action::Report { pid: zehn[0].0 });
        self.inbox[0].herkunft = EIGENER_TIPP;
    }
}

impl Career {
    /// Konzept 4.4 "Kaderlücke": per position group 0 green (well covered), 1 yellow (thin, old or contract ending),
    /// 2 red (empty or clearly weaker than the league's regulars).
    pub fn kaderluecke(&self, gr: &str) -> u8 {
        let sq: Vec<usize> = self.squad().into_iter().filter(|&p| crate::scoutbericht::gruppe(&self.world.players[p].pos) == gr).collect();
        self.luecke_in(gr, &sq, 0, &|p| self.world.players[p].contract_end)
    }
    /// The same for the players `sq` of the group in `spaeter` seasons, with the end of their contracts by `ende`.
    pub fn luecke_in(&self, gr: &str, sq: &[usize], spaeter: u8, ende: &dyn Fn(usize) -> u32) -> u8 {
        self.luecke_grund(gr, sq, spaeter, ende).0
    }
    /// The gap and why (text key bedarf.grund.*, empty when well covered).
    pub fn luecke_grund(&self, gr: &str, sq: &[usize], spaeter: u8, ende: &dyn Fn(usize) -> u32) -> (u8, &'static str) {
        let Some(&beste) = sq.iter().max_by(|a, b| self.rollen_staerke(**a, gr).partial_cmp(&self.rollen_staerke(**b, gr)).unwrap()) else { return (2, "leer") }; // roh
        let mass = self.massstab(gr);
        let liga = if mass.len() == 25 { (0..25).map(|i| mass[i] * if crate::scoutbericht::wichtig(gr, i) >= 2 { 1.0 } else { 0.0 }).sum::<f32>() / (0..25).filter(|&i| crate::scoutbericht::wichtig(gr, i) >= 2).count().max(1) as f32 } else { 70.0 };
        let st = self.rollen_staerke(beste, gr);
        if st < liga - a("luecke_rot") { return (2, "schwach"); } // roh
        let bl = &self.world.players[beste];
        let braucht = match gr { "iv" | "av" | "zm" | "fl" => 3, _ => 2 };
        if sq.len() < braucht { (1, "duenn") } else if bl.age + spaeter >= 31 { (1, "alt") } else if ende(beste) <= self.world.season + spaeter as u32 { (1, "vertrag") } else { (0, "") } // roh
    }
    /// Konzept 5.4: once a week the shortlist's state — transfer list, contract ending, other clubs after him.
    pub fn merkliste_woche(&mut self) {
        let (mut zeilen, mut wer) = (vec![], vec![]);
        for &p in &self.merkliste {
            let pl = &self.world.players[p];
            if pl.team == self.own as i32 { continue; }
            let mut was = vec![];
            if pl.listed { was.push(crate::inhalt::t("ui.merk.transferliste")); }
            if pl.team >= 0 && pl.contract_end <= self.world.season { was.push(crate::inhalt::t("ui.merk.vertrag")); }
            if self.anbahnung.iter().any(|x| x.p == p) { was.push(crate::inhalt::t("ui.merk.konkurrenz")); }
            if pl.inj > 0 { was.push(crate::inhalt::t("ui.merk.verletzt")); }
            if !was.is_empty() { wer.push(p); zeilen.push(format!("{}: {}", pl.name, was.join(", "))); }
        }
        let Some(&p) = wer.first() else { return };
        self.msg(6, crate::inhalt::t("ui.merk.absender"), crate::inhalt::t("ui.merk.titel"), &zeilen.join(crate::id("\n")), Action::Report { pid: p });
        if let Some(m) = self.inbox.first_mut() { m.spieler = wer; }
        self.inbox[0].herkunft = AUF_ANFRAGE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn analyst_meldet_auffaellige_zahlen() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.transfer_budget = 5e7;
        let s = 0;
        c.person(s).aufgabe = 2;
        assert_eq!(c.analyst(), Some(s));
        for _ in 0..60 { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); } let _ = c.end_day(); }
        c.analyst_woche();
        assert!(!c.analyst_liste.is_empty(), "a list of standout numbers");
        assert!(c.analyst_liste.iter().all(|&p| !c.gehoert_uns(p) && c.world.players[p].know >= 0.15));
    }
    #[test]
    fn suche_liefert_machbare_vorschlaege() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.transfer_budget = 8e6;
        let scout = c.scouts[0].name.clone();
        let x = Auftrag { art: SUCHE, scout, gruppe: "av".into(), alter_max: 30, ..Default::default() };
        c.auftrag_anlegen(x, 14).unwrap();
        for _ in 0..6 { c.auftraege_tag(); c.world.day += 1; }
        let v = &c.auftraege[0].vorschlaege;
        assert!(!v.is_empty(), "a search brings proposals within days");
        for &(p, _) in v {
            assert!(c.machbar(p, false).is_none(), "only affordable players");
            assert_eq!(crate::scoutbericht::gruppe(&c.world.players[p].pos), "av");
        }
        // a second assignment for the same scout is refused
        let x2 = Auftrag { art: SUCHE, scout: c.scouts[0].name.clone(), ..Default::default() };
        assert!(c.auftrag_anlegen(x2, 14).is_err());
        // Fabian 24.11.: a search can reach the league, its country, its continent or the world
        let l = c.league();
        let land = crate::preise::liga_land(&c.world, l);
        let welt = Auftrag { weite: 3, ..Default::default() };
        let im_land = Auftrag { weite: 1, weite_wo: land.clone(), ..Default::default() };
        let liga = Auftrag { liga: Some(l), ..Default::default() };
        assert_eq!(c.auftrag_ligen(&liga), vec![l]);
        assert!(c.auftrag_ligen(&im_land).iter().all(|&k| crate::preise::liga_land(&c.world, k) == land));
        assert!(c.auftrag_ligen(&welt).len() >= c.auftrag_ligen(&im_land).len());
        // a tiny budget leaves no proposal over it
        c.transfer_budget = 1.0;
        assert!(c.world.players.iter().enumerate().filter(|(_, p)| p.team >= 0 && p.team != c.own as i32 && p.youth == 0).take(400).all(|(p, _)| c.machbar(p, false).is_some() || c.world.players[p].team < 0 || c.ask_price(p) <= 1.0));
    }

    /// Fabian 1.12.: "over budget" showed everywhere although the budget was there.
    #[test]
    fn ueber_budget_nur_wenn_es_stimmt() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let p = (0..c.world.players.len()).find(|&p| c.world.players[p].team > 0 && c.world.players[p].youth == 0 && c.can_open(p).is_ok()).unwrap();
        c.transfer_budget = c.ask_price(p) * 1.05;
        c.world.clubs[0].balance = 1e12;
        let i = c.neg_anlegen(p);
        let budget = c.transfer_budget;
        let mut frei = |stage: u8, state: NegState, verkauf: bool| { let n = &mut c.negs[i]; n.fee = 5e5; n.stage = stage; n.state = state; n.verkauf = verkauf; budget - c.transfer_frei() };
        assert_eq!(frei(2, NegState::Accepted, false), 0.0, "a done deal is paid already");
        assert_eq!(frei(2, NegState::Rejected, false), 0.0);
        assert_eq!(frei(1, NegState::Counter, true), 0.0, "a sale costs nothing");
        assert_eq!(frei(0, NegState::Waiting, false), 5e5f64.min(budget), "an offer on the table is spoken for");
        c.negs.clear();
        assert_ne!(c.machbar(p, false), Some("ui.auftrag.grund.budget"));
        c.transfer_budget = c.ask_price(p) * 0.9;
        assert_eq!(c.machbar(p, false), Some("ui.auftrag.grund.budget"));
    }

    /// A club that can pay and tempt everyone, so only the lock decides.
    fn reicher_verein() -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        (c.transfer_budget, c.gehalt_plus) = (1e12, 1e12);
        let own = c.own;
        c.world.clubs[own].balance = 1e12;
        c.world.clubs[own].rep = 99.0;
        c.world.day = 71;
        c
    }
    fn fremde(c: &Career) -> Vec<usize> { (0..c.world.players.len()).filter(|&p| { let pl = &c.world.players[p]; pl.team >= 0 && pl.team != c.own as i32 && pl.youth == 0 && pl.leihe.is_none() }).collect() }
    fn leihe() -> crate::transfer::Leihe { crate::transfer::Leihe { von: 1, bis: 9, anteil: 0.5, option: 0.0, spielzeit: false, grund: String::new(), start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0 } }
    /// The players of all scout reports in the inbox with that origin.
    fn gemeldet(c: &Career, herkunft: u8) -> Vec<usize> { c.inbox.iter().filter(|m| m.herkunft == herkunft).filter_map(|m| if let Action::Report { pid } = m.action { Some(pid) } else { None }).collect() }

    /// Kai: a scout without an assignment recommended a player who had only just joined his club.
    #[test]
    fn eigensuche_meldet_keinen_gesperrten() {
        let mut c = reicher_verein();
        let abs = c.abs();
        for (k, p) in fremde(&c).into_iter().enumerate() { match k % 3 { 0 => c.world.players[p].joined = abs, 1 => c.world.players[p].leihe = Some(leihe()), _ => {} } }
        assert!(c.in_window().is_none(), "the shut window alone keeps nobody out");
        for _ in 0..12 { c.scouting_week(); c.world.day += 7; }
        let v = gemeldet(&c, EIGENER_TIPP);
        assert!(!v.is_empty(), "he still finds players on his own");
        assert!(v.iter().all(|&p| c.world.players[p].joined == 0 && c.world.players[p].leihe.is_none()));
    }
    #[test]
    fn eigensuche_laeuft_nach_kurzauftrag_weiter() {
        let mut c = reicher_verein();
        c.scouts.truncate(1);
        c.auftrag(0, 7, 0, 99).unwrap();
        c.scouting_week();
        assert!(!gemeldet(&c, AUS_AUFTRAG).is_empty() && gemeldet(&c, EIGENER_TIPP).is_empty(), "the assignment's own finds");
        for _ in 0..8 { c.world.day += 7; c.scouting_week(); }
        assert!(!gemeldet(&c, EIGENER_TIPP).is_empty(), "then he looks around on his own again");
    }
    /// Weeks of the scouts' work, day by day like end_day.
    fn wochen(c: &mut Career, n: usize) { for _ in 0..n { for _ in 0..7 { c.auftraege_tag(); c.world.day += 1; } c.scouting_week(); } }
    fn scoutpost(c: &Career) -> usize { c.inbox.iter().filter(|m| m.herkunft > 0).count() }
    fn suche(c: &Career, s: usize) -> Auftrag { Auftrag { art: SUCHE, scout: c.scouts[s].name.clone(), gruppe: "av".into(), alter_max: 30, liga: Some(c.league()), ..Default::default() } } // roh
    /// Fabian 28.12.: a cancelled assignment brings no more reports, nor does its scout on his own; the others go on.
    #[test]
    fn abbruch_einzeln_gibt_ruhe() {
        let mut c = reicher_verein();
        c.scouts[1].league = Some(c.league());
        c.auftrag_anlegen(suche(&c, 0), 28).unwrap();
        c.auftrag(0, 21, 0, 99).unwrap();
        wochen(&mut c, 1);
        let (name, anderer) = (c.scouts[0].name.clone(), c.scouts[1].name.clone());
        let von = |c: &Career, n: &str| c.inbox.iter().filter(|m| m.from == n && m.herkunft > 0).count();
        let (post, wissen) = (c.inbox.len(), c.world.players.iter().map(|p| p.know).collect::<Vec<_>>());
        let gefunden = c.auftraege[0].vorschlaege.clone();
        assert!(!gefunden.is_empty() && c.scout_beauftragt(0));
        c.scout_pausieren(0);
        assert!(!c.scout_beauftragt(0) && c.auftraege_laufend() == 0 && c.scouts[0].pause && !c.scouts[1].pause);
        assert_eq!(c.auftraege[0].vorschlaege, gefunden, "what he found stays");
        assert_eq!((c.inbox.len(), c.world.players.iter().map(|p| p.know).collect::<Vec<_>>()), (post, wissen), "inbox and knowledge too");
        let (vorher, andere) = (von(&c, &name), von(&c, &anderer));
        wochen(&mut c, 10);
        assert_eq!(von(&c, &name), vorher, "ten weeks of silence");
        assert!(von(&c, &anderer) > andere, "the other one still looks around");
    }
    /// Every kind of assignment, the analyst and an old watch; at small clubs too. A new assignment wakes a scout.
    #[test]
    fn alle_abbrechen_bis_zum_neuen_auftrag() {
        let mut faelle = vec![reicher_verein()];
        let w = crate::world::testwelt(7);
        for own in kleine_vereine(&w).into_iter().take(3) { let mut c = Career::new(w.clone(), own, "Test"); c.world.day = 71; faelle.push(c); }
        for mut c in faelle {
            let q = fremde(&c)[0];
            for art in [SUCHE, BEOBACHTEN, GEBIET, ZWEITE, NACHFOLGER] {
                let spieler = match art { BEOBACHTEN | ZWEITE => Some(q), NACHFOLGER => Some(c.squad()[0]), _ => None };
                c.auftrag_anlegen(Auftrag { art, spieler, ..suche(&c, 0) }, 14).unwrap();
                c.auftrag(1, 14, 0, 99).unwrap();
                c.scouts[1].watch = Some(q);
                c.person(1).aufgabe = 2;
                c.scouts_pausieren();
                assert!(c.scouts.iter().all(|s| s.pause) && (0..c.scouts.len()).all(|s| !c.scout_beauftragt(s)));
                assert!(c.auftraege.is_empty(), "nothing found, nothing to keep");
                let n = scoutpost(&c);
                wochen(&mut c, 5);
                assert_eq!(scoutpost(&c), n, "{}: five weeks after {}", c.club().name, ARTEN[art as usize]);
            }
            // each kind of assignment wakes its scout, the other one sleeps on
            c.auftrag(0, 7, 0, 99).unwrap();
            assert!(!c.scouts[0].pause && c.scouts[1].pause);
            let n = scoutpost(&c);
            c.scouting_week();
            assert!(scoutpost(&c) > n, "{}: he reports again", c.club().name);
            c.scouts_pausieren();
            c.auftrag_anlegen(suche(&c, 1), 14).unwrap();
            assert!(c.scouts[0].pause && !c.scouts[1].pause);
        }
    }
    /// A save from before the pause: the scouts look around on their own as ever.
    #[test]
    fn alter_spielstand_ohne_pause() {
        let mut c = reicher_verein();
        c.scouts_pausieren();
        let mut j = serde_json::to_value(&c).unwrap();
        for s in j["scouts"].as_array_mut().unwrap() { assert!(s.as_object_mut().unwrap().remove("pause").is_some()); }
        let mut alt: Career = serde_json::from_value(j).unwrap();
        assert!(alt.scouts.iter().all(|s| !s.pause));
        wochen(&mut alt, 10);
        assert!(!gemeldet(&alt, EIGENER_TIPP).is_empty());
        // and the pause itself is saved
        let neu: Career = serde_json::from_value(serde_json::to_value(&c).unwrap()).unwrap();
        assert!(neu.scouts.iter().all(|s| s.pause));
    }
    #[test]
    fn machbar_und_sperre_stimmen_ueberein() {
        let mut c = reicher_verein();
        let p = fremde(&c).into_iter().find(|&p| c.machbar(p, false).is_none() && c.can_open(p).is_ok()).unwrap();
        // (joined, today): more than 150 days in the same half of the season, fewer than 150 with a new window between
        for (kam, heute, frei) in [(1, 183, false), (40, 184, true)] {
            c.world.day = kam;
            c.world.players[p].joined = c.abs();
            c.world.day = heute;
            assert_eq!((c.machbar(p, false).is_none(), c.verkauf_gesperrt(p).is_none(), c.neg_grund(p).is_none()), (frei, frei, frei), "day {heute}");
        }
        c.world.day = 183;
        c.world.clubs[0].rep = 0.0;
        assert_eq!(c.machbar(p, false), Some("ui.auftrag.grund.frisch"), "the lock before \"would not come\"");
        c.world.players[p].leihe = Some(leihe());
        assert_eq!(c.machbar(p, false), Some("ui.auftrag.grund.leihe"));
    }
    /// kai_josecar 28.12.: "would not come" in the list is the very no he gives when we ask, free agents included.
    #[test]
    fn wuerde_nicht_kommen_wie_in_der_verhandlung() {
        let mut c = reicher_verein();
        c.world.day = 20;
        let v: Vec<usize> = fremde(&c).into_iter().step_by(23).take(60).collect();
        let mut n = [0; 2];
        for ruf in [5.0, 25.0, 45.0, 70.0] {
            c.world.clubs[0].rep = ruf;
            for (k, &p) in v.iter().enumerate() {
                let team = c.world.players[p].team;
                if k % 2 == 0 { c.world.players[p].team = -1; }
                let liste = c.machbar(p, false);
                if liste.is_none() || liste == Some("ui.auftrag.grund.kommt_nicht") {
                    let nein = crate::tf!("ui.game.winkt_ab_dein_verein_ist", c.world.players[p].name);
                    assert_eq!(liste.is_some(), c.can_open_klausel(p).err() == Some(nein), "{ruf} {p}");
                    n[liste.is_some() as usize] += 1;
                }
                c.world.players[p].team = team;
            }
        }
        assert!(n[0] > 10 && n[1] > 10, "{n:?}");
    }
    /// The window before the talks names exactly what open_neg would refuse, in and outside the transfer window.
    #[test]
    fn dialoggrund_ist_die_ablehnung() {
        let mut c = reicher_verein();
        let v: Vec<usize> = fremde(&c).into_iter().step_by(37).take(40).collect();
        let (mut ja, mut nein) = (0, 0);
        for tag in [51, 91, 191, 231] {
            c.world.day = tag;
            for (k, &p) in v.iter().enumerate() {
                c.world.players[p].joined = if k % 2 == 0 { c.abs() } else { 0 };
                c.world.players[p].contract_end = c.world.season + (k % 4 / 2) as u32;
                let team = c.world.players[p].team;
                let grund = c.neg_grund(p);
                assert_eq!(c.world.players[p].team, team);
                let r = c.open_neg(p);
                if r.is_ok() { ja += 1; c.negs.pop(); } else { nein += 1; }
                assert_eq!(grund, r.err(), "day {tag}");
            }
        }
        assert!(ja > 0 && nein > 0, "{ja} {nein}");
        // a pre-contract stays open to him although his club could not sell him
        let q = v.into_iter().find(|&p| c.world.players[p].joined > 0 && c.vorvertrag_moeglich(p) && c.neg_grund(p).is_none());
        assert!(q.is_some_and(|p| c.in_window().is_none() && c.verkauf_gesperrt(p).is_some()));
    }
    #[test]
    fn alte_nachricht_ohne_herkunft() {
        let mut c = reicher_verein();
        let p = fremde(&c)[0];
        c.bericht_von(0, p, "", AUF_ANFRAGE);
        assert!(c.inbox[0].herkunft_text().is_some());
        let mut j = serde_json::to_value(&c).unwrap();
        assert!(j["inbox"][0].as_object_mut().unwrap().remove("herkunft").is_some());
        let alt: Career = serde_json::from_value(j).unwrap();
        assert!(alt.inbox[0].herkunft_text().is_none() && alt.inbox[0].title == c.inbox[0].title);
    }
    /// The weaker half of the clubs by reputation, a few of them.
    fn kleine_vereine(w: &World) -> Vec<usize> {
        let mut k: Vec<usize> = (0..w.clubs.len()).filter(|&k| w.clubs[k].squad.len() >= 18 && w.clubs[k].league < w.leagues.len()).collect();
        k.sort_by(|a, b| w.clubs[*a].rep.total_cmp(&w.clubs[*b].rep));
        k[..k.len() / 2].iter().copied().step_by(k.len() / 8).collect()
    }
    /// At a small club machbar rules out nearly everyone; its scouts still find players, on their own and on an assignment.
    #[test]
    fn scouts_kleiner_vereine_finden_spieler() {
        let w = crate::world::testwelt(7);
        for own in kleine_vereine(&w) {
            let mut c = Career::new(w.clone(), own, "Test");
            c.world.day = 71;
            let abs = c.abs();
            for (k, p) in fremde(&c).into_iter().enumerate() { if k % 3 == 0 { c.world.players[p].joined = abs; } }
            let mut n = 0;
            // the lock ends with the winter window on day 184
            for woche in 0..40 {
                c.scouting_week();
                for m in c.inbox.iter().filter(|m| m.herkunft == EIGENER_TIPP && m.day == c.world.day && m.season == c.world.season) {
                    n += 1;
                    let Action::Report { pid } = m.action else { panic!("a report") };
                    assert!(c.world.day >= 184 || c.world.players[pid].joined == 0, "week {woche}: a locked player");
                    assert!(!m.body.contains(crate::inhalt::t("ui.sb.urteil.5")), "{}", m.body);
                }
                c.world.day += 7;
            }
            assert!(n >= 5, "{} (reputation {}): {n} tips in 40 weeks", c.club().name, c.club().rep);
            let mut c = Career::new(w.clone(), own, "Test");
            c.world.day = 71;
            c.auftrag(0, 7, 0, 99).unwrap();
            c.scouting_week();
            assert!(!gemeldet(&c, AUS_AUFTRAG).is_empty(), "{}: a short assignment brings reports", c.club().name);
        }
    }
}
