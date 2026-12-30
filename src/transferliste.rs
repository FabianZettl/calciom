//! The transfer and loan lists of the AI clubs, reviewed every week (Fabian 1.12.: "players must go on and off, something
//! new every week"). A player goes on the list for a reason and stays until there is a reason to take him off: sold, plays
//! again, good form, an injured regular, a new contract, no buyer … Outside the window the lists are prepared for the next
//! one, contracts are ended and free agents signed (who was released since the window closed waits for the next one), nobody is sold. Numbers: transfers.toml [liste].
use crate::game::*;
use crate::kimarkt::{gruppe, MarktStatus, Status, SOLL};
use crate::mensch::zufall;
use crate::regeln::f;
use serde::{Deserialize, Serialize};

fn r(k: &str) -> f32 { crate::regeln::f("transfers", &format!("liste.{k}")) } // roh
pub fn gelistet(s: Status) -> bool { matches!(s, Status::Transferliste | Status::Leihliste) }

/// A player who left a list: his club then, the list, why (ui.km.ab.*) and the abs day. Also keeps him off it for a while.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Abgang { pub p: usize, pub verein: usize, pub liste: Status, pub grund: String, pub tag: u32 }

/// How much a reason weighs when a club has more candidates than places.
fn gewicht(grund: &str) -> f32 {
    if crate::weltgeschehen::GRUENDE.contains(&grund) { return 5.0; }
    match grund { "wunsch" => 4.0, "formtief" => 3.6, "meldeliste" | "verdraengt" => 3.3, "bank" => 3.2, "kein_platz" | "praxis" => 3.0, "vertrag" => 2.6, "geldnot" => 2.5, "alter_vertrag" => 2.0, _ => 1.5 } // roh
}

impl Career {
    /// Why he is (or was) on the list, in one of the reason's wordings (the same one for him every time).
    pub fn grund_text(&self, p: usize, basis: &str, grund: &str, verein: usize) -> String {
        let (basis, id) = (format!("{basis}.{grund}"), self.world.players[p].id.to_string());
        let n = crate::inhalt::varianten(&basis);
        let k = crate::inhalt::variante_key(&basis, (zufall(&["listentext", &basis, &id]) * n as f32) as usize % n); // roh
        crate::tf!(&k, self.world.players[p].name.clone(), self.world.clubs.get(verein).map(|c| c.name.clone()).unwrap_or_default())
    }
    pub fn auf_liste(&mut self, p: usize, verein: usize, status: Status, grund: &str) -> MarktStatus {
        MarktStatus { p, status, grund: grund.into(), verein, seit: self.abs() as i32, apps: self.world.players[p].apps }
    }
    /// Takes him out of the market review; who was on a list is remembered with the reason.
    pub fn liste_raus(&mut self, p: usize, grund: &str) {
        let Some(i) = self.marktstatus.iter().position(|m| m.p == p) else { return };
        let m = self.marktstatus.remove(i);
        if gelistet(m.status) { self.abgang(&m, grund); }
    }
    fn abgang(&mut self, m: &MarktStatus, grund: &str) {
        let tag = self.abs();
        self.liste_ab.retain(|a| a.p != m.p && a.tag + if a.grund == "aufgeloest" { 150 } else { r("merken") as u32 } > tag); // roh
        self.liste_ab.push(Abgang { p: m.p, verein: m.verein, liste: m.status, grund: grund.into(), tag });
        // a sale of a watched player has its own message (kimarkt.rs)
        if grund != "verkauft" { self.liste_melden(m.p, m.verein, m.status, "ui.km.ab", grund); } // roh
    }
    /// A watched player goes on or off a list: the reason reaches the inbox.
    fn liste_melden(&mut self, p: usize, verein: usize, liste: Status, basis: &str, grund: &str) {
        if !self.merkliste.contains(&p) { return; }
        let neu = basis == "ui.km.grund"; // roh
        let titel = crate::tf!(if neu { "ui.km.liste.neu_titel" } else { "ui.km.liste.weg_titel" }, self.world.players[p].name.clone());
        let l = crate::inhalt::t(if liste == Status::Leihliste { "ui.leihe.leihliste" } else { "gl.chip.transferliste" });
        let text = format!("{l}: {}", self.grund_text(p, basis, grund, verein));
        self.msg(3, crate::inhalt::t("ui.game.transferabteilung"), &titel, &text, Action::None);
        if let Some(m) = self.inbox.first_mut() { m.spieler = vec![p]; m.vereine = vec![verein]; }
    }
    /// New on a list within the last week.
    pub fn neu_auf_liste(&self, m: &MarktStatus) -> bool { gelistet(m.status) && m.seit != 0 && self.abs() as i32 - m.seit < 7 }
    /// Who left `liste` within the last week, the newest first.
    pub fn liste_weg(&self, liste: Status) -> Vec<&Abgang> {
        let abs = self.abs();
        self.liste_ab.iter().rev().filter(|a| a.liste == liste && a.tag + 7 > abs).collect()
    }

    /// What club `c` thinks of each of its players today: status and reason.
    fn liste_urteil(&self, c: usize, g: &[Vec<usize>; 6]) -> Vec<(usize, Status, &'static str)> {
        let season = self.world.season;
        let day = self.world.day;
        let w = &self.world;
        let mut gehalt: Vec<usize> = w.clubs[c].squad.clone();
        gehalt.sort_by(|a, b| w.players[*b].wage.partial_cmp(&w.players[*a].wage).unwrap());
        let mut stark: Vec<usize> = w.clubs[c].squad.clone();
        stark.sort_by(|a, b| w.players[*b].ovr.partial_cmp(&w.players[*a].ovr).unwrap());
        let mut out = vec![];
        for (i, v) in g.iter().enumerate() {
            for (rang, &p) in v.iter().enumerate() {
                let pl = &w.players[p];
                if pl.leihe.is_some() { continue; }
                let platz = stark.iter().position(|&x| x == p).unwrap_or(99);
                let top = platz < 3;
                let ueber = rang >= SOLL[i].0 + SOLL[i].1;
                let bank = pl.benched as f32;
                let ereignis = self.wg_abgabe(p).and_then(|a| crate::weltgeschehen::GRUENDE.iter().copied().find(|g| *g == a.grund));
                let (status, grund): (Status, &'static str) =
                    // a world event put him up for sale (sell-off, clear-out, money trouble, wish to leave)
                    if let Some(g) = ereignis { (Status::Transferliste, g) }
                    else if top && pl.contract_end > season { (Status::Unverkaeuflich, "") }
                    else if rang < SOLL[i].0 { (Status::Stamm, "") }
                    // young players behind the starters go out on loan for minutes, from the summer on (Fabian 24.11.:
                    // "after two weeks only one player on the loan list"): no waiting for half a season
                    else if pl.age <= 22 && pl.pot >= pl.ovr + 3.0 && (pl.apps < 5 || day < 91) { (Status::Leihliste, crate::id("praxis")) }
                    // good enough to play and on the bench for weeks: he asks to leave
                    else if bank >= r("wunsch_bank") && (22..=32).contains(&pl.age) && pl.ovr >= w.clubs[c].level - r("wunsch_abstand") { (Status::Transferliste, crate::id("wunsch")) }
                    else if pl.rn as f32 >= r("form_spiele") && pl.form <= r("form_tief") && pl.age >= 22 { (Status::Transferliste, crate::id("formtief")) }
                    else if pl.age >= 24 && w.nicht_gemeldet.get(&p) == Some(&c) { (Status::Transferliste, crate::id("meldeliste")) }
                    else if ueber && pl.age >= 24 { (Status::Transferliste, crate::id("kein_platz")) }
                    else if bank >= r("bank") { if pl.age >= 24 { (Status::Transferliste, crate::id("bank")) } else { (Status::Leihliste, crate::id("bank")) } } // roh
                    else if pl.age >= 31 && pl.contract_end <= season { (Status::Transferliste, crate::id("alter_vertrag")) }
                    // the last window to get a fee for him
                    else if pl.contract_end <= season && day >= r("vertrag_ab") as u32 && day < 214 { (Status::Transferliste, crate::id("vertrag")) }
                    else if gehalt.iter().position(|&x| x == p).unwrap_or(99) + 8 < platz { (Status::Transferliste, crate::id("zu_teuer")) }
                    // a club in debt sells a good player who is not one of its best three
                    else if w.clubs[c].balance < 0.0 && !top && rang < SOLL[i].0 + 1 && pl.value > 1e6 { (Status::Transferliste, crate::id("geldnot")) }
                    else if pl.age <= 24 && pl.apps < 6 { (Status::Leihliste, crate::id("praxis")) }
                    // surplus beyond the planned depth who is not wanted on the transfer list: on loan
                    else if ueber && pl.age <= 27 { (Status::Leihliste, crate::id("kein_platz")) }
                    else { (Status::Abgebbar, "") };
                out.push((p, status, grund));
            }
        }
        out
    }

    /// Why a listed player comes off the list today, if so.
    fn liste_ab_grund(&self, m: &MarktStatus, g: &[Vec<usize>; 6]) -> Option<&'static str> {
        let (p, c) = (m.p, m.verein);
        let pl = &self.world.players[p];
        if self.anbahnung.iter().any(|a| a.p == p) { return None; }
        let abs = self.abs();
        let gr = gruppe(&pl.pos);
        if crate::weltgeschehen::GRUENDE.contains(&m.grund.as_str()) { return if self.wg_abgabe(p).is_none() { Some("ruhe") } else { None }; } // roh
        if self.vorvertraege.iter().any(|v| v.pid == p) { return Some("verkauft"); } // roh
        if pl.inj as f32 >= r("verletzt") { return Some("verletzt"); } // roh
        if ["vertrag", "alter_vertrag"].contains(&m.grund.as_str()) && pl.contract_end > self.world.season { return Some("verlaengert"); } // roh
        if m.grund == "geldnot" { if self.world.clubs[c].balance > 0.0 { return Some("geld"); } } // roh
        else if g[gr].iter().take(SOLL[gr].0).any(|&x| x == p) { return Some("stamm"); } // roh
        // a regular is out for weeks and he is the next in line
        else if g[gr].iter().filter(|&&x| self.world.players[x].inj as f32 <= r("verletzt")).take(SOLL[gr].0).any(|&x| x == p) { return Some("ausfall"); } // roh
        if !["geldnot", "zu_teuer", "vertrag", "alter_vertrag"].contains(&m.grund.as_str()) { // roh
            if pl.rn as f32 >= r("form_spiele") && pl.form >= r("form_gut") && pl.benched <= 1 { return Some("form"); } // roh
            // the games of a new season count from zero
            let seither = pl.apps.saturating_sub(if pl.apps < m.apps { 0 } else { m.apps });
            if seither as f32 >= r("spielt") && pl.benched <= 1 { return Some("spielt"); } // roh
        }
        let (id, woche) = (pl.id.to_string(), (crate::date::seit_start(abs) / 7).to_string());
        // nobody came in for him: between the windows he gets another chance
        let frist = r("frist") * (1.0 + zufall(&["listenfrist", &id])); // roh
        if self.in_window().is_none() && (abs as i32 - m.seit) as f32 >= frist && zufall(&["listenende", &id, &woche]) < r("ende_chance") { return Some("zurueck"); } // roh
        None
    }

    /// May club `c` put him on a list now? Not a fresh signing, an injured one or one taken off lately; never below its minimum.
    fn darf_auf_liste(&self, p: usize, c: usize) -> bool {
        let pl = &self.world.players[p];
        let abs = self.abs();
        (pl.inj as f32) < r(crate::id("verletzt")) && !self.liste_ab.iter().any(|a| a.p == p && a.tag + r(crate::id("sperre")) as u32 > abs)
            && self.verkauf_gesperrt(p).is_none() && self.abgabe_kader_verstoss(p, c).is_none() && !self.vorvertraege.iter().any(|v| v.pid == p)
    }

    /// Weekly review of every detailed AI club (konzept 1.5): status and reason per player, at most 15 % of a squad on the
    /// transfer list and 20 % on the loan list. The transfer list also sets `listed` (asking price 1.0 instead of 1.3).
    pub fn marktstatus_pruefen(&mut self) {
        let abs = self.abs();
        let mut alt: std::collections::HashMap<usize, MarktStatus> = std::mem::take(&mut self.marktstatus).into_iter().map(|m| (m.p, m)).collect();
        // a new career starts with full lists, partly some weeks old
        let erst = alt.is_empty();
        let fenster = self.in_window().is_some();
        let mut neu: Vec<MarktStatus> = vec![];
        for c in 0..self.world.clubs.len() {
            if c == self.own || !self.detailliert(c) { continue; }
            let g = self.gruppen(c);
            let n = self.world.clubs[c].squad.len() as f32;
            let mut kader: Vec<MarktStatus> = vec![];
            let mut kand: Vec<(f32, usize, Status, &'static str)> = vec![];
            for (p, status, grund) in self.liste_urteil(c, &g) {
                let vorher = alt.get(&p).filter(|m| gelistet(m.status) && (m.verein == c || m.seit == 0)).cloned();
                if let Some(mut m) = vorher {
                    alt.remove(&p);
                    if m.seit == 0 { m = self.auf_liste(p, c, m.status, &m.grund); self.schon_laenger(&mut m); } // from an older save
                    let ereignis = gewicht(grund) == 5.0 && m.grund != grund;
                    if ereignis { m = self.auf_liste(p, c, status, grund); self.liste_melden(p, c, status, "ui.km.grund", grund); } // roh
                    match self.liste_ab_grund(&m, &g) {
                        Some(ab) => { self.abgang(&m, ab); kader.push(MarktStatus { status: if gelistet(status) { Status::Abgebbar } else { status }, grund: String::new(), seit: 0, ..m }); }
                        None => kader.push(m),
                    }
                    continue;
                }
                if gelistet(status) { kand.push((gewicht(grund), p, status, grund)); }
                kader.push(MarktStatus { p, status: if gelistet(status) { Status::Abgebbar } else { status }, grund: String::new(), verein: c, seit: 0, apps: 0 });
            }
            kand.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(self.listenalter(a.1).cmp(&self.listenalter(b.1))));
            // gemäßigt: each list has its own cap (so the sales do not crowd out the loans), the strongest reasons first, and
            // a club adds only one or two names a week
            for (art, anteil) in [(Status::Transferliste, 0.15f32), (Status::Leihliste, 0.20)] {
                let max = (n * anteil).ceil() as usize;
                let mut frei = if erst { usize::MAX } else if fenster { r("neu_fenster") as usize } else { r(crate::id("neu")) as usize };
                for &(ge, p, _, grund) in kand.iter().filter(|x| x.2 == art) {
                    if frei == 0 && ge < 5.0 { break; }
                    if ge < 5.0 && !self.darf_auf_liste(p, c) { continue; }
                    if kader.iter().filter(|m| m.status == art).count() >= max {
                        // a pressing case takes the place of the weakest one, who has been there for some weeks
                        if erst || ge < r(crate::id("dringend")) { break; }
                        let schwach = kader.iter().enumerate().filter(|(_, m)| m.status == art && gewicht(&m.grund) < ge && abs as i32 - m.seit >= r("vorrang_tage") as i32 && !self.anbahnung.iter().any(|a| a.p == m.p))
                            .min_by(|a, b| gewicht(&a.1.grund).partial_cmp(&gewicht(&b.1.grund)).unwrap().then(a.1.seit.cmp(&b.1.seit))).map(|x| x.0);
                        let Some(i) = schwach else { break };
                        let m = kader[i].clone();
                        self.abgang(&m, crate::id("vorrang"));
                        kader[i].status = Status::Abgebbar; kader[i].grund.clear(); kader[i].seit = 0;
                    }
                    let mut m = self.auf_liste(p, c, art, grund);
                    if erst { self.schon_laenger(&mut m); } else { self.liste_melden(p, c, art, "ui.km.grund", grund); } // roh
                    if let Some(x) = kader.iter_mut().find(|x| x.p == p) { *x = m; }
                    frei = frei.saturating_sub(1);
                }
            }
            for m in &kader { self.world.players[m.p].listed = m.status == Status::Transferliste; }
            neu.append(&mut kader);
        }
        // the rest has moved since
        let mut weg: Vec<MarktStatus> = alt.into_values().filter(|m| gelistet(m.status) && m.seit != 0 && self.world.players[m.p].team != m.verein as i32).collect();
        weg.sort_by_key(|m| m.p);
        for m in weg {
            let pl = &self.world.players[m.p];
            let g = if pl.leihe.is_some() { "verliehen" } else if pl.team == -2 { "karriereende" } else if pl.team == -1 { "aufgeloest" } else { "verkauft" }; // roh
            self.abgang(&m, g);
        }
        self.marktstatus = neu;
        if !erst && !fenster { self.zwischen_den_fenstern(); }
        if !erst { self.freie_vermitteln(); }
    }
    /// How many days ago he was put on a list before the career began (fixed per player).
    fn listenalter(&self, p: usize) -> i32 { 8 + (zufall(&["listenalter", &self.world.players[p].id.to_string()]) * r("frist")) as i32 } // roh

    /// He was put on the list before the career began; 0 stands for "not known", so the day before 1 July then.
    fn schon_laenger(&self, m: &mut MarktStatus) { m.seit -= self.listenalter(m.p); if m.seit == 0 { m.seit = -1; } }

    /// Between the windows nobody is sold, but clubs extend contracts and part with a few older players they found no
    /// buyer for.
    fn zwischen_den_fenstern(&mut self) {
        let (season, abs) = (self.world.season, self.abs());
        let woche = (crate::date::seit_start(abs) / 7).to_string();
        // a contract that runs out: whoever still gets his games signs a new one, the next review takes him off the list
        for m in self.marktstatus.clone() {
            let pl = &self.world.players[m.p];
            if !["vertrag", "alter_vertrag"].contains(&m.grund.as_str()) || pl.contract_end > season || pl.age > 34 || self.negs.iter().any(|n| n.pid == m.p && n.stage < 2) || self.vorvertraege.iter().any(|v| v.pid == m.p) { continue; } // roh
            let z = zufall(&["listenvertrag", &pl.id.to_string(), &woche]); // roh
            if pl.benched <= 2 && z < r(crate::id("verlaengern")) { self.world.players[m.p].contract_end = season + 1; self.ki_verlaengerung_klausel(m.p); }
        }
        let mut n = 0;
        for m in self.marktstatus.clone() {
            if n >= r(crate::id("aufloesungen")) as usize { break; }
            let pl = &self.world.players[m.p];
            if m.status != Status::Transferliste || !["kein_platz", "bank", "verdraengt", "alter_vertrag"].contains(&m.grund.as_str()) || pl.age < 30 || pl.apps > 2 || ((abs as i32 - m.seit) as f32) < r("aufloesung_tage") { continue; } // roh
            if pl.value > r("aufloesung_wert") as f64 || zufall(&["aufloesung", &pl.id.to_string(), &woche]) > 0.05 || self.negs.iter().any(|x| x.pid == m.p && x.stage < 2) || self.abgabe_kader_verstoss(m.p, m.verein).is_some() { continue; } // roh
            // the rest of the contract costs an AI club what it would cost us (entlassung.rs); our second team is not its business
            let (a, kasse) = (self.abfindung(m.p), self.world.erste_von(m.verein).unwrap_or(m.verein));
            let betrag = a.einig.unwrap_or(a.voll);
            if kasse == self.own || self.world.clubs[kasse].balance < betrag { continue; }
            self.world.clubs[kasse].balance -= betrag;
            self.world.clubs[m.verein].squad.retain(|&x| x != m.p);
            let pl = &mut self.world.players[m.p];
            pl.team = -1; pl.listed = false;
            let (nm, vn) = (pl.name.clone(), self.world.clubs[m.verein].name.clone());
            self.liste_raus(m.p, crate::id("aufgeloest"));
            self.news_transfer(&crate::tf!("ui.km.frei_weg", vn, nm), &self.grund_text(m.p, "ui.km.ab", "aufgeloest", m.verein)); // roh
            n += 1;
        }
        self.world.refresh_levels();
    }

    /// Free agents, every week of the year: he looks for a club, the strong ones quickly. Every club that needs his position
    /// or gets a clearly better regular is asked, whatever its place in the list; of those where he fits, he takes the
    /// strongest whose profile likes him. Squad limits, wages, the plausibility check and the caps of the window as always.
    fn freie_vermitteln(&mut self) {
        let v = |k: &str| f("transfers", &format!("frei.{k}")); // roh
        let (season, abs) = (self.world.season, self.abs());
        let woche = (crate::date::seit_start(abs) / 7).to_string();
        let kurve: Vec<(f32, f32)> = crate::regeln::wert("transfers", "frei.chance").as_array().unwrap().iter().map(|x| (x[0].as_f64().unwrap() as f32, x[1].as_f64().unwrap() as f32)).collect(); // roh
        // not the ones released since the window closed: they may not be registered elsewhere before the next
        let gesperrt: std::collections::HashSet<usize> = self.liste_ab.iter().filter(|a| a.grund == "aufgeloest").map(|a| a.p).collect();
        let mut frei: Vec<usize> = (0..self.world.players.len()).filter(|&p| { let pl = &self.world.players[p];
            pl.team == -1 && pl.youth == 0 && pl.inj < 28 && pl.age <= 36 && !pl.ist_platzhalter() && !gesperrt.contains(&p) && !self.negs.iter().any(|x| x.pid == p && x.stage < 2)
                && zufall(&["freiblick", &pl.id.to_string(), &woche]) < crate::vereinsprofil::kurve(&kurve, pl.ovr) }).collect(); // roh
        if frei.is_empty() { return; }
        frei.sort_by(|a, b| self.world.players[*b].ovr.total_cmp(&self.world.players[*a].ovr));
        let profil = self.feature("vereinsprofile"); // roh
        let (besser, besser_dringend, unter, unter_dringend, charaktere) = (v("besser"), v("besser_dringend"), v("unter"), v("unter_dringend"), self.feature("charaktere")); // roh
        // per club: urgency and reason by group, the weakest regular of each group, its limits
        let mut vereine: Vec<_> = (0..self.world.clubs.len()).filter(|&c| c != self.own && self.world.erste_von(c).is_none() && !self.world.leagues[self.world.clubs[c].league].beobachten).map(|c| {
            let stamm: Vec<f32> = self.gruppen(c).iter().enumerate().map(|(g, x)| x.get(crate::kimarkt::SOLL[g].0 - 1).map_or(0.0, |&q| self.world.players[q].ovr)).collect();
            (c, self.bedarf(c), stamm, profil.then(|| self.vereinsprofil(c)), self.vereinsgrenzen(c))
        }).collect();
        for p in frei {
            let pl = &self.world.players[p];
            let gr = gruppe(&pl.pos);
            let mut wahl: Vec<(f32, usize, &'static str)> = vereine.iter().enumerate().filter_map(|(i, (c, bedarf, stamm, profil, platz))| {
                let (dringend, grund) = bedarf.iter().find(|b| b.0 == gr).map(|b| (b.1, b.2)).or_else(|| (pl.ovr >= stamm[gr] + besser).then_some((besser_dringend, "verstaerkung")))?; // roh
                if !platz.denkbar(pl, gr) { return None; }
                let ueber = pl.ovr - self.world.clubs[*c].level;
                if ueber < -(if dringend >= 70.0 { unter_dringend } else { unter }) || crate::transferki::faktor(&self.world, p, *c) <= 0.1 { return None; }
                let gefaellt = profil.as_ref().map_or(0.0, |x| 40.0 * x.passt(pl, season) + x.bonus(pl, season, String::new, charaktere)); // roh
                Some((0.3 * dringend + gefaellt - 2.0 * ueber, i, grund))
            }).collect();
            wahl.sort_by(|a, b| b.0.total_cmp(&a.0));
            let Some(&(_, i, grund)) = wahl.iter().find(|x| self.zugang_verstoss(p, vereine[x.1].0, 0.0, false).is_none()) else { continue };
            let c = vereine.swap_remove(i).0; // one a week per club
            let lohn = crate::world::fair_wage(&self.world.players[p], self.world.lohnniveau(c));
            self.world.clubs[c].squad.push(p);
            let pl = &mut self.world.players[p];
            (pl.team, pl.joined, pl.listed, pl.wage) = (c as i32, abs, false, lohn);
            pl.contract_end = season + crate::world::contract_years(pl.age);
            let (nm, cn) = (pl.name.clone(), self.world.clubs[c].name.clone());
            let k = self.vkey("ui.km.frei_da", &nm); // roh
            self.news_transfer(&crate::tf!(&k, cn, nm), crate::inhalt::t(&format!("ui.km.bedarf.{grund}")));
        }
        self.world.refresh_levels();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 3, "Test") }

    /// An AI club pays the same severance for a running contract as we would, and keeps the player when it can't.
    #[test]
    fn ki_aufloesung_kostet_abfindung() {
        let mut c = karriere();
        c.marktstatus_pruefen();
        let mut m = c.marktstatus.iter().find(|m| m.grund == "kein_platz" && m.status == Status::Transferliste && c.abgabe_kader_verstoss(m.p, m.verein).is_none() && c.world.erste_von(m.verein).is_none()).unwrap().clone();
        m.seit = -200;
        let (p, v) = (m.p, m.verein);
        let pl = &mut c.world.players[p];
        (pl.age, pl.apps, pl.value, pl.wage, pl.contract_end) = (31, 0, 1e6, 1e6, 20);
        c.marktstatus = vec![m];
        let wochen = |c: &mut Career, geld: f64| -> Option<(f64, f64)> {
            c.world.clubs[v].balance = geld;
            for _ in 0..150 {
                c.world.day += 7;
                let a = c.abfindung(p);
                c.zwischen_den_fenstern();
                if c.world.players[p].team == -1 { return Some((a.einig.unwrap_or(a.voll), geld - c.world.clubs[v].balance)); }
            }
            None
        };
        assert!(wochen(&mut c, 1000.0).is_none() && c.world.players[p].team == v as i32);
        let (soll, ist) = wochen(&mut c, 1e9).expect("5 % a week");
        assert!(soll > 0.0 && soll == ist, "{soll} {ist}");
    }

    #[test]
    fn rauf_und_runter_mit_grund() {
        let mut c = karriere();
        c.marktstatus_pruefen();
        assert!(c.marktstatus.iter().all(|m| !c.neu_auf_liste(m)), "the first lists are no news");
        c.world.day = 81; // closed window
        let m = c.marktstatus.iter().find(|m| m.grund == "kein_platz" && m.status == Status::Transferliste && c.world.players[m.p].inj == 0).unwrap().clone();
        c.merkliste.push(m.p);
        c.world.players[m.p].rn = 9; c.world.players[m.p].form = 2.5;
        let team = c.world.players[m.p].team;
        c.marktstatus_pruefen();
        let a = c.liste_ab.iter().find(|a| a.p == m.p).expect("good form takes him off");
        assert!(["form", "ausfall"].contains(&a.grund.as_str()), "{}", a.grund);
        assert!(!c.world.players[m.p].listed && c.world.players[m.p].team == team && c.inbox.iter().any(|x| x.spieler == vec![m.p]));
        // he does not come back at once
        c.world.day = 88; c.world.players[m.p].form = 0.0;
        c.marktstatus_pruefen();
        assert!(!c.status_von(m.p).is_some_and(|s| gelistet(s.status)));
        // a sale is an exit with its reason, on the buyer's squad he is no longer listed
        let v = c.marktstatus.iter().find(|m| m.status == Status::Transferliste).unwrap().clone();
        let nach = (0..c.world.clubs.len()).find(|&k| k != c.own && k != v.verein).unwrap();
        c.world.clubs[v.verein].squad.retain(|&x| x != v.p);
        c.world.clubs[nach].squad.push(v.p);
        c.world.players[v.p].team = nach as i32; c.world.players[v.p].joined = c.abs();
        c.world.day = 95;
        c.marktstatus_pruefen();
        assert_eq!(c.liste_ab.iter().find(|a| a.p == v.p).map(|a| a.grund.as_str()), Some("verkauft"));
    }

    #[test]
    fn jede_woche_bewegung_ohne_verkaeufe_ausserhalb() {
        let mut c = karriere();
        c.marktstatus_pruefen();
        let nr = |c: &Career| c.marktstatus.iter().filter(|m| m.status == Status::Transferliste).map(|m| m.p).collect::<std::collections::BTreeSet<_>>();
        let mut alt = nr(&c);
        for w in 0..6 {
            c.world.day = 91 + 7 * w;
            let teams: Vec<i32> = c.world.players.iter().map(|p| p.team).collect();
            c.marktstatus_pruefen();
            let neu = nr(&c);
            let (zu, ab): (Vec<_>, Vec<_>) = (neu.difference(&alt).copied().collect(), alt.difference(&neu).copied().collect());
            assert!(ab.iter().all(|p| c.liste_ab.iter().any(|a| a.p == *p && crate::inhalt::t(&format!("ui.km.ab.{}.0", a.grund)) != "")), "every exit has its reason");
            assert!(zu.iter().all(|p| c.status_von(*p).is_some_and(|s| !s.grund.is_empty() && c.neu_auf_liste(s))));
            if w > 0 { assert!(!zu.is_empty() && !ab.is_empty() && zu.len() < neu.len() / 4, "week {w}: +{} -{} of {}", zu.len(), ab.len(), neu.len()); }
            assert!(c.world.players.iter().zip(&teams).all(|(p, &t)| p.team == t || t < 0 || p.team == -1), "no transfers without a window");
            alt = neu;
        }
    }

    /// A big world stays fast (a real career had 1,750 free agents, 1,300 clubs and thousands of moves in the window: ten
    /// seconds for one day), and the limits worked out beforehand only leave out what the full check refuses as well.
    #[test]
    fn viele_vereinslose_schnell_und_gleich() {
        let mut c = karriere();
        let raus: Vec<usize> = (0..c.world.players.len()).filter(|&p| { let pl = &c.world.players[p]; pl.team >= 0 && pl.leihe.is_none() && pl.youth == 0 && !c.gehoert_uns(p) }).step_by(8).collect();
        for &p in &raus { c.release(p); }
        let (abs, n) = (c.abs(), c.world.clubs.len());
        for i in 0..4000 { c.world.wechsel.push(crate::world::Wechsel { p: raus[i % raus.len()], von: -1, nach: (i % n) as i32, abs, fee: 0.0, art: 0, grund: 0 }); }
        let grenzen: Vec<_> = (0..n).map(|k| c.vereinsgrenzen(k)).collect();
        let (mut nein, mut offen) = (0, 0);
        for &p in raus.iter().step_by(23) { for k in (0..n).filter(|&k| k != c.own) {
            let pl = &c.world.players[p];
            if grenzen[k].denkbar(pl, gruppe(&pl.pos)) { offen += 1; } else { nein += 1; assert!(c.zugang_verstoss(p, k, 0.0, false).is_some(), "{} {}", pl.name, c.world.clubs[k].name); }
        } }
        let t = std::time::Instant::now();
        c.freie_vermitteln();
        eprintln!("{} free agents, {n} clubs: {:?}; {nein} pairs left out beforehand, {offen} asked", raus.len(), t.elapsed());
        assert!(raus.len() > 2000 && nein > 10_000 && offen > 0);
        assert!(t.elapsed().as_secs_f32() < 2.0, "{:?}", t.elapsed());
    }

    /// Good players without a club find one within weeks, also in the summer window (before: never there, three a week in the
    /// world after it), by the rules of every arrival; one no club is good enough for stays free.
    #[test]
    fn vereinslose_finden_einen_verein() {
        let mut c = karriere();
        let sterne: Vec<usize> = {
            let mut v: Vec<usize> = (0..c.world.players.len()).filter(|&p| { let pl = &c.world.players[p]; pl.team >= 0 && !c.gehoert_uns(p) && pl.age < 30 && pl.leihe.is_none() && (76.0..83.0).contains(&pl.ovr) }).collect();
            v.sort_by_key(|&p| c.world.players[p].id);
            v.into_iter().step_by(9).take(20).collect()
        };
        for &p in &sterne { c.release(p); }
        let riese = sterne[0];
        c.world.players[riese].ovr = 97.0;
        for w in 1..=6 {
            c.world.day = 7 * w;
            let vorher: Vec<i32> = c.world.players.iter().map(|p| p.team).collect();
            c.freie_vermitteln();
            for (p, &t) in vorher.iter().enumerate() {
                let pl = &c.world.players[p];
                if pl.team == t { continue; }
                let k = pl.team as usize;
                assert!(t == -1 && k != c.own && pl.contract_end >= c.world.season && pl.wage > 0.0);
                assert!(pl.ovr <= c.world.clubs[k].level + f("kaderschutz", "plausibel.ausnahme_ueber"), "{} {} -> {}", pl.name, pl.ovr, c.world.clubs[k].level); // roh
                assert!(c.world.clubs[k].squad.iter().filter(|&&q| c.world.players[q].youth == 0).count() <= f("kaderschutz", "kader.max") as usize); // roh
            }
        }
        let da = sterne.iter().filter(|&&p| c.world.players[p].team >= 0).count();
        eprintln!("{da} of {} found a club within six weeks", sterne.len());
        assert!(da >= 13, "{da} of {}", sterne.len());
        assert_eq!(c.world.players[riese].team, -1);
    }

    /// A list from a save before 1.12. is taken over as it is, without a wave of news.
    #[test]
    fn alter_spielstand() {
        let mut c = karriere();
        c.marktstatus_pruefen();
        let j: Vec<MarktStatus> = c.marktstatus.iter().map(|m| serde_json::from_value(serde_json::json!({ "p": m.p, "status": m.status, "grund": m.grund })).unwrap()).collect();
        let vorher = j.iter().filter(|m| gelistet(m.status)).count();
        c.marktstatus = j;
        c.marktstatus_pruefen();
        let bleibt = c.marktstatus.iter().filter(|m| gelistet(m.status)).count();
        assert!(bleibt >= vorher * 9 / 10 && c.marktstatus.iter().filter(|m| gelistet(m.status)).all(|m| m.seit != 0), "{vorher} {bleibt}");
    }
}
