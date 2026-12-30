//! Paket 3m and 3n: the inbox as cases (Mechanik-Übergabe §16: Muss/Soll/Info, rating, deadlines, threads, weekly
//! world summary) and the assistant coach (§17: recommendations, relation, taking over Soll cases at the deadline).
use crate::game::*;
use crate::mensch::{arr, zufall};
use crate::regeln::f;
use crate::world::*;

pub fn stufen_t() -> [&'static str; 4] { [crate::inhalt::t("es.stufe.hintergrund"), crate::inhalt::t("story.prioritaet.gruen"), crate::inhalt::t("chat.dringend"), crate::inhalt::t("es.stufe.eil")] }
pub fn pflicht_t() -> [&'static str; 3] { [crate::inhalt::t("md.ui.prio.1"), crate::inhalt::t("ui.vorgang.soll"), crate::inhalt::t("ui.vorgang.muss")] }

/// A text variant for the co-trainer's advice: by day and player, so it changes (Fabian 23.11.: never the same words).
fn zufall_v(basis: &str, abs: u32, p: usize) -> usize { let n = crate::inhalt::varianten(basis); (crate::mensch::zufall(&["co_rat", basis, &abs.to_string(), &p.to_string()]) * n as f32) as usize % n } // roh

impl Career {
    /// Rate a new message (einstufung.toml / pflicht.toml): Muss, Soll or Info, the level, the deadline and the thread.
    pub fn einstufen(&mut self, m: &mut Msg) {
        let abs = self.abs();
        let (pflicht, pid) = match &m.action {
            // stories are answered by the person or stay unanswered (−3 mood after 14 days), the assistant does not take them
            Action::Wahl { art, bezug, .. } if art.starts_with("story:") => (0, bezug.first().copied()),
            Action::Wahl { art, bezug, .. } => (if [crate::id("konflikt"), crate::id("disziplin"), crate::id("medizin"), crate::id("nachforderung"), crate::id("hijack")].iter().any(|k| art.starts_with(k)) { 2 } else { 1 }, bezug.first().copied()),
            Action::JobOffer { .. } | Action::Graduate { .. } => (2, None),
            Action::TransferOffer { pid, .. } | Action::Expiring { pid } | Action::Complaint { pid } => (1, Some(*pid)),
            Action::Report { pid } => (0, Some(*pid)),
            Action::None => (0, None),
        };
        m.pflicht = pflicht;
        let tage = match pflicht { 2 => f("medien", "posteingang.frist_tage") as u32, 1 if matches!(m.action, Action::TransferOffer { .. }) => crate::transfer::ANGEBOT_TAGE, 1 => 5, _ => 0 };
        // a request at the last minute of deadline day is due today; the rest can still be agreed for the next window
        let fenster = matches!(m.action, Action::TransferOffer { .. }) || matches!(m.action_art(), Some("leihe" | "dl" | "medizin" | "nachforderung" | "hijack")); // roh
        m.frist = abs + if m.action_art() == Some("dl") { self.frist(tage) } else { tage }; // roh
        // medical, demand and rival end with the talks (`drama_tag`): that day, as the text says
        if pflicht == 2 && fenster { if let Some(n) = self.negs.iter().find(|n| Some(n.pid) == pid && n.haken != 0 && n.stage < 2) { m.frist = n.haken_bis; } }
        m.faden = pid.map(|p| format!("{}|{}", self.world.players[p].id, m.cat)).unwrap_or_default();
        let eil = ["Ultimatum", "entlassen", "Medizincheck", "grätscht", "Streik", "geplatzt", "will weg", "Trainingsstreik", "Einsatzstreik", "berät über deine Zukunft"].iter().any(|k| m.title.contains(k)); // roh
        let stamm = pid.map_or(false, |p| self.world.players[p].team == self.own as i32 && (self.world.players[p].ps.rolle <= 3 || self.xi.contains(&p)));
        let mut stufe = if eil { 3 } else { match pflicht { 2 => 2, 1 => 1, _ => 0 } };
        if stamm && stufe < 3 && pflicht > 0 { stufe += 1; }
        if matches!(m.action, Action::TransferOffer { fee, .. } if fee >= 30_000_000.0) && stufe < 3 { stufe += 1; }
        // at most 3 flash messages a day, at most 4 in full priority (medien.toml posteingang.je_tag_hoechstens)
        let heute: Vec<&Msg> = self.inbox.iter().filter(|x| x.day == m.day && x.season == m.season).collect();
        if stufe == 3 && heute.iter().filter(|x| x.stufe == 3).count() >= 3 { stufe = 2; }
        if stufe >= 2 && heute.iter().filter(|x| x.stufe >= 2).count() as f32 >= f("medien", "posteingang.je_tag_hoechstens") { stufe = 1; }
        m.stufe = stufe;
    }
    /// Saves from before 2.2.1: a bid said seven days and its case ended after five. An open one gets the days its text says.
    pub fn angebotsfristen_nachziehen(&mut self) {
        let abs = self.abs();
        for i in 0..self.inbox.len() {
            let m = &self.inbox[i];
            let von = abs_day(m.season, m.day);
            if m.done || !matches!(m.action, Action::TransferOffer { .. }) || m.frist != von + 5 { continue; }
            self.inbox[i].frist = abs.max(von + crate::transfer::ANGEBOT_TAGE);
        }
    }
    /// Tasks about one match end with it, without any effect: the talk to the press before the match, the tip about the
    /// next opponent, the board's word before the cup match. Also the press question before a match that is not played.
    pub fn spielaufgaben_verfallen(&mut self) {
        let (abs, season, heute) = (self.abs(), self.world.season, self.today_match().is_some());
        // the last day of this season on which we have played; the tasks come up on a day before their match
        let gespielt = self.own_fixtures().iter().filter(|x| x.1.hg >= 0).map(|x| x.1.day).max();
        for m in self.inbox.iter_mut().filter(|m| !m.done) {
            let Action::Wahl { art, .. } = &m.action else { continue };
            let vor_presse = art.starts_with("mind:"); // roh
            if !vor_presse && !["pool:scout_vertragstipp:", "pool:praesident_pokalpraemie:"].iter().any(|k| art.starts_with(k)) { continue; } // roh
            // the press talk is always about the match of the next day, also when that one was called off
            let morgen = abs_day(m.season, m.day) + 1;
            if m.season == season && gespielt.map_or(true, |t| t <= m.day) && !(vor_presse && (abs > morgen || abs == morgen && !heute)) { continue; }
            m.done = true;
            m.read = true;
            m.body += crate::inhalt::t("ui.vorgang.spiel_vorbei");
        }
        // a show on TV uses the same card without a match (medien.rs)
        if !heute && self.me.sendung_aktiv.is_none() && self.press.as_ref().is_some_and(|q| !q.post) { self.press = None; }
    }
    /// Why a case is outdated (text key): its player has left us or, when it is about somebody else's player, he can no
    /// longer be had. A new kind about a player outside our squad needs its own line here, or it closes overnight.
    fn ueberholt(&self, a: &Action) -> Option<&'static str> {
        let own = self.own as i32;
        let (k, vorbei) = match a {
            Action::TransferOffer { pid, .. } | Action::Complaint { pid } | Action::Expiring { pid } => ("ui.vorgang.ueberholt_er_ist_nicht_mehr", self.world.players[*pid].team != own),
            Action::Wahl { art, bezug, .. } => {
                let (kind, sub) = art.split_once(':').unwrap_or((art.as_str(), ""));
                match kind {
                    // the end of the talks closes these (`drama_tag`)
                    "medizin" | "nachforderung" | "hijack" => return None, // roh
                    "berater" if sub == "klient" => return None, // roh
                    "leihgabe" => { // roh
                        let h = sub.split(':').next().and_then(|x| x.parse().ok()).unwrap_or(usize::MAX);
                        ("ui.vorgang.ueberholt_nicht_zu_haben", !bezug.iter().any(|&p| self.leihgabe_frei(h, p)))
                    }
                    "sichtung" => ("ui.vorgang.ueberholt_nicht_zu_haben", !bezug.iter().any(|&p| self.world.players[p].team == -1)), // roh
                    // about our talks for another club's player
                    "nachfrage" | "sdeinwand" => ("ui.vorgang.ueberholt_gespraeche", !self.negs.iter().any(|n| bezug.first() == Some(&n.pid) && n.stage < 2 && !n.renew && !n.verkauf)), // roh
                    // our player, out on loan
                    "leihstand" => ("ui.vorgang.ueberholt_leihe", !bezug.iter().any(|&p| self.world.players[p].leihe.as_ref().is_some_and(|l| l.von == self.own))), // roh
                    _ => ("ui.vorgang.ueberholt_er_ist_nicht_mehr", bezug.iter().any(|&p| self.world.players[p].team != own)),
                }
            }
            _ => return None,
        };
        vorbei.then_some(k)
    }
    /// Daily: outdated cases go to the archive, the assistant answers Soll cases at their deadline (cotrainer.py),
    /// Muss cases are never taken over: they escalate.
    pub fn posteingang_tag(&mut self) {
        let abs = self.abs();
        for i in 0..self.inbox.len() {
            if self.inbox[i].done { continue; }
            let grund = self.ueberholt(&self.inbox[i].action);
            let m = &mut self.inbox[i];
            if let Some(k) = grund { m.done = true; m.read = true; m.body += crate::inhalt::t(k); }
            // a contract that was extended meanwhile (Fabian 06.12.: the assistant answered the old warning with "extend"
            // and opened new talks with a player who had just signed, which then stood as a task for ever)
            let verlaengert = match &m.action {
                Action::Wahl { art, bezug, .. } if art == "vvwarn:x" => bezug.first().map_or(false, |&p| self.world.players[p].contract_end > self.world.season),
                _ => false,
            };
            if verlaengert { m.done = true; m.read = true; m.body += crate::inhalt::t("ui.vorgang.ueberholt_verlaengert"); }
        }
        self.spielaufgaben_verfallen();
        // Fabian 23.11.: nothing stays open for ever. A case left unanswered runs out at its deadline (a week for those
        // without one); the assistant answers it. A must-case first escalates and gets three more days.
        let faellig: Vec<usize> = (0..self.inbox.len()).filter(|&i| {
            let m = &self.inbox[i];
            let offen = !m.done && m.action != Action::None && !matches!(m.action, Action::Report { .. });
            let frist = if m.frist > 0 { m.frist } else { abs_day(m.season, m.day) + 7 } + if m.pflicht == 2 { 3 } else { 0 };
            offen && abs >= frist
        }).collect();
        for m in self.inbox.iter_mut() { if !m.done && m.pflicht == 2 && m.frist > 0 && abs >= m.frist && m.stufe < 3 { m.stufe = 3; m.title = crate::tf!("ui.vorgang.eskaliert", m.title); } }
        for i in faellig { self.cotrainer_uebernimmt(i); }
    }
    /// The assistant answers a Soll case with his standard line: calm and neutral (cotrainer.py); conversations cost
    /// −1 relation to the player, at most −3 per player in 30 days.
    /// The person hands a case to the assistant (delegate): he answers it at once, in his calm way.
    pub fn delegieren(&mut self, i: usize) { if i < self.inbox.len() && !self.inbox[i].done { self.cotrainer_uebernimmt(i); } }
    /// The open talks with players, and all of them to the assistant at once (Kai 27.12.).
    pub fn offene_gespraeche(&self) -> usize { self.inbox.iter().filter(|m| !m.done && ist_gespraech(&m.action)).count() }
    pub fn alle_gespraeche_delegieren(&mut self) {
        let ids: Vec<u64> = self.inbox.iter().filter(|m| !m.done && ist_gespraech(&m.action)).map(|m| m.id).collect();
        for id in ids { if let Some(i) = self.inbox.iter().position(|m| m.id == id) { self.delegieren(i); } }
    }
    fn cotrainer_uebernimmt(&mut self, i: usize) {
        let a = self.inbox[i].action.clone();
        let id = self.inbox[i].id; // answer() may put new messages on top: afterwards the message is found by its number
        match a {
            Action::Wahl { art, bezug, optionen } if art.starts_with("gespraech") => {
                let thema = art.split_once(':').map(|x| x.1).unwrap_or("");
                // the first answer with a warm or matter-of-fact tone
                let opts = arr("gespraeche", &format!("thema.{thema}.optionen"));
                let k = optionen.iter().position(|o| opts.iter().any(|x| x["id"].as_str() == Some(&o.0) && matches!(x["ton"].as_str(), Some("warm") | Some("sachlich")) && x["versprechen"].is_null())).unwrap_or(0);
                self.answer(i, true, k as u8);
                let p = bezug[0];
                let abs = self.abs();
                let n = self.world.players[p].name.clone();
                let schon: f32 = self.mensch.gruende.iter().filter(|g| g.bezug == n && g.grund.starts_with("Der Co-Trainer") && abs < g.abs + 30).map(|g| g.wert).sum(); // roh
                if schon > -3.0 { self.beziehung(p, -1.0 * (1.0 - 0.3 * (self.co_staerke() - 50.0) / 50.0), crate::inhalt::t("ui.vorgang.der_co_trainer_hat_das")); }
                { let k = self.msg_platz(id, i); self.inbox[k].body += crate::inhalt::t("ui.vorgang.vom_co_trainer_beantwortet"); }
            }
            Action::TransferOffer { .. } => { self.answer(i, false, 0); { let k = self.msg_platz(id, i); self.inbox[k].body += crate::inhalt::t("ui.vorgang.ohne_antwort_abgelaufen"); } }
            // a job offer runs out, an expiring contract is put off, a complaint gets the matter-of-fact answer, a graduate is kept
            Action::JobOffer { .. } => { self.answer(i, false, 0); { let k = self.msg_platz(id, i); self.inbox[k].body += crate::inhalt::t("ui.vorgang.ohne_antwort_abgelaufen"); } }
            Action::Expiring { .. } => { self.answer(i, true, 2); { let k = self.msg_platz(id, i); self.inbox[k].body += crate::inhalt::t("ui.vorgang.vom_co_trainer_beantwortet"); } }
            Action::Complaint { .. } => { self.answer(i, true, 1); { let k = self.msg_platz(id, i); self.inbox[k].body += crate::inhalt::t("ui.vorgang.vom_co_trainer_beantwortet"); } }
            Action::Graduate { .. } => { self.answer(i, true, 0); { let k = self.msg_platz(id, i); self.inbox[k].body += crate::inhalt::t("ui.vorgang.vom_co_trainer_beantwortet"); } }
            // nobody promises, releases or buys in the coach's name (wechselmarkt.rs): put off, or the matter stays open
            Action::Wahl { art, optionen, .. } if matches!(art.split(':').next(), Some("wunsch" | "berater" | "klauselfall" | "leihkauf" | "koopoben" | "leihgabe" | "abwerbung" | "leihe" | "dl" | "stab" | "sichtung" | "leihstand" | "nachfrage" | "sdeinwand")) || art.starts_with("wv:sponsor|") => { // roh
                let k = optionen.iter().position(|o| o.0 == "spaeter" || o.0 == "lassen" || art == "leihstand" && o.0 == "warten" || art.starts_with("nachfrage") && o.0 == "schweigen").or_else(|| (art == "berater:klient").then_some(1)); // roh
                if let Some(k) = k { self.answer(i, true, k as u8); }
                let k = self.msg_platz(id, i);
                let m = &mut self.inbox[k];
                m.done = true;
                m.read = true;
                m.body += crate::inhalt::t("ui.vorgang.ohne_antwort_abgelaufen");
            }
            Action::Wahl { .. } => {
                // the calm answer: the first matter-of-fact option, else the first friendly one, else the first
                let antw = crate::pages::antworten(self, &self.inbox[i]);
                let k = antw.iter().find(|a| a.3 == 1).or_else(|| antw.iter().find(|a| a.3 == 0)).map(|a| a.1).unwrap_or(0);
                self.answer(i, true, k);
                { let k = self.msg_platz(id, i); self.inbox[k].body += crate::inhalt::t("ui.vorgang.vom_co_trainer_beantwortet"); }
            }
            _ => { self.inbox[i].done = true; self.inbox[i].body += crate::inhalt::t("ui.vorgang.erledigt_durch_den_co_trainer"); }
        }
    }
    // ------------------------------------------------------------ assistant coach (§17, assistent/regeln.toml)
    pub fn co_staerke(&self) -> f32 { self.mensch.co_staerke.max(1.0) }
    /// Relation coach – assistant: start 55, accepted +2, refused −2 (fading over 60 days), +1/−1 per win/loss of the last five.
    pub fn co_beziehung(&self) -> f32 {
        let abs = self.abs();
        let heilt = f("assistent", "beziehung.heilt_tage");
        let s: f32 = self.mensch.co_eintraege.iter().map(|(d, w)| w * (1.0 - (abs.saturating_sub(*d)) as f32 / heilt).max(0.0)).sum();
        let res: f32 = self.ergebnisse().into_iter().rev().take(5).map(|x| if x == 'S' { f("assistent", "beziehung.sieg") } else if x == 'N' { f("assistent", "beziehung.niederlage") } else { 0.0 }).sum();
        (f("assistent", "beziehung.start") + s + res).clamp(0.0, 100.0)
    }
    /// Weekly recommendations (from 3 own matches): form, play time, talents, unhappy players, long injuries, gaps.
    pub fn cotrainer_woche(&mut self) {
        self.umschulung_vorschlag();
        let r = |k: &str| f("assistent", k);
        // after the last match of the season there is nobody to bring in or rest
        if (self.results.len() as f32) < r("min_spiele") || self.next_match().is_none() { return; }
        let abs = self.abs();
        let sperre = r("ablauf.tage") as u32;
        self.mensch.co_sperre.retain(|x| abs < x.1);
        let co = self.co_name.clone();
        let mut raete: Vec<(String, usize, String, bool)> = vec![];
        // his own eleven, picked as on the lineup page: "bring him in" only for one he would pick there too
        let (elf, _) = self.world.lineup_slots_mit(self.own, self.eigene_slots(), &[], &|p| self.co_zuschlag(p));
        for p in self.squad() {
            let pl = &self.world.players[p];
            if pl.youth > 0 || !pl.ps.an { continue; }
            let anteil = if pl.ps.einsatz.is_empty() { 0.0 } else { pl.ps.einsatz.iter().sum::<f32>() / pl.ps.einsatz.len() as f32 };
            let note = if pl.last.is_empty() { 6.75 } else { pl.last.iter().sum::<f32>() / pl.last.len() as f32 };
            let n = pl.name.clone();
            if (note >= r("form.gut_note") || pl.form >= r("form.gut_form")) && anteil < r("form.wenig_anteil") && pl.inj == 0 && self.co_wuerde_bringen(&elf, p) { raete.push((crate::id("bringen").into(), p, crate::tf!(&crate::inhalt::variante_key("ui.vorgang.ist_in_form_spielt_aber", zufall_v("ui.vorgang.ist_in_form_spielt_aber", abs, p)), n), false)); }
            else if (note <= r("form.schwach_note") || pl.form <= r("form.tief_form")) && anteil >= r("form.stamm_anteil") && !pl.last.is_empty() { raete.push((crate::id("rausnehmen").into(), p, crate::tf!(&crate::inhalt::variante_key("ui.vorgang.steckt_im_formtief_setz_ihn", zufall_v("ui.vorgang.steckt_im_formtief_setz_ihn", abs, p)), n), false)); }
            else if pl.age as f32 <= r("jugend.max_alter") && pl.inj == 0 && pl.pot - pl.ovr >= r("jugend.pot_luecke") && anteil < r("jugend.wenig_anteil") { raete.push((crate::id("talent").into(), p, crate::tf!(&crate::inhalt::variante_key("ui.vorgang.hat_grosses_potenzial_gib_ihm", zufall_v("ui.vorgang.hat_grosses_potenzial_gib_ihm", abs, p)), n), false)); }
            else if pl.morale < r("stimmung.unzufrieden") { raete.push((crate::id("gespraech").into(), p, crate::tf!(&crate::inhalt::variante_key("ui.vorgang.ist_unzufrieden_rede_mit_ihm", zufall_v("ui.vorgang.ist_unzufrieden_rede_mit_ihm", abs, p)), n, if pl.morale < r("stimmung.sehr") { crate::inhalt::t("ui.vorgang.sehr_sogar") } else { "" }), pl.morale < r("stimmung.sehr"))); }
            else if pl.inj as f32 >= r("verletzt.lang_tage") { raete.push((crate::id("verletzt").into(), p, crate::tf!(&crate::inhalt::variante_key("ui.vorgang.faellt_lange_aus_tage_wir", zufall_v("ui.vorgang.faellt_lange_aus_tage_wir", abs, p)), n, pl.inj), false)); }
        }
        let bereit = |teil: usize| self.squad().iter().filter(|&&p| self.world.verfuegbar(p) && self.world.players[p].youth == 0 && part_of(&self.world.players[p].pos) == teil).count() as f32;
        for (teil, k, wort) in [(0usize, "luecken.tor", crate::inhalt::t("aka.pos.tw")), (1, "luecken.abwehr", crate::inhalt::t("ui.vorgang.abwehrspieler")), (2, "luecken.mittelfeld", crate::inhalt::t("ui.vorgang.mittelfeldspieler")), (3, "luecken.angriff", crate::inhalt::t("aka.pos.st"))] {
            if bereit(teil) < r(k) { raete.push((crate::id("luecke").into(), usize::MAX, crate::tf!(&crate::inhalt::variante_key("ui.vorgang.uns_gehen_die_aus_wir", zufall_v("ui.vorgang.uns_gehen_die_aus_wir", abs, teil)), wort), true)); }
        }
        let mut n = 0;
        for (art, p, text, dringend) in raete {
            if n >= 3 { break; }
            let key = format!("{art}|{p}");
            if self.mensch.co_sperre.iter().any(|x| x.0 == key) { continue; }
            self.mensch.co_sperre.push((key, abs + sperre));
            // a long injury: his ideas by name as a list, each with its own answer
            let ideen = if art == "verletzt" { self.luecken_ideen(p) } else { vec![] };
            let kopf = match ideen.len() { 0 => "", 1 => crate::inhalt::t("ui.vorgang.idee.eine"), _ => crate::inhalt::t("ui.vorgang.idee.zwei") };
            let text = if ideen.is_empty() { text } else { format!("{text} {kopf}{}", ideen.iter().map(|x| format!("\n• {}", x.0)).collect::<String>()) };
            let mut opts: Vec<(String, String)> = ideen.into_iter().enumerate().map(|(k, x)| (format!("annehmen_{k}"), x.1)).collect();
            if opts.is_empty() { opts.push((crate::id("annehmen").to_string(), crate::inhalt::t("ui.vorgang.einverstanden").to_string())); }
            opts.push((crate::id("ablehnen").to_string(), crate::inhalt::t("ui.vorgang.nein_ich_sehe_das_anders").to_string()));
            let bezug = if p == usize::MAX { vec![] } else { vec![p] };
            self.msg(1, &co, &crate::tf!("ui.vorgang.rat_vom_co_trainer", if dringend { crate::inhalt::t("ui.vorgang.dringend") } else { "" }), &text, Action::Wahl { art: format!("rat:{art}:{}", dringend as u8), bezug, optionen: opts });
            n += 1;
        }
    }
    /// What the assistant thinks of while `p` is out for long, at most two as (line, answer): who is next in line for his
    /// position, then a youngster near our level, the open market or a starter who can move over. Names only, no ratings;
    /// the answers promise no more than to think about it.
    fn luecken_ideen(&self, p: usize) -> Vec<(String, String)> {
        let w = &self.world;
        let stufe = |q: usize| platz_stufe(&w.players[q], &w.players[p].pos);
        let bester = |wer: &dyn Fn(usize) -> bool| w.clubs[self.own].squad.iter().copied()
            .filter(|&q| q != p && wer(q) && stufe(q) <= 1 && w.verfuegbar(q) && w.spielberechtigt(q, self.own) && !self.liga_gesperrt(q))
            .min_by(|&a, &b| stufe(a).cmp(&stufe(b)).then(w.eff(b, &w.players[p].pos).total_cmp(&w.eff(a, &w.players[p].pos))));
        let idee = |k: &str, x: String| (crate::tf!(&format!("ui.vorgang.idee.{k}"), x), crate::tf!(&format!("ui.vorgang.idee.{k}_antwort"), x));
        let name = |q: usize| w.players[q].name.clone();
        // near our level: the academy's own bar for a promotion
        let nah = self.xi.iter().map(|&q| w.players[q].ovr).fold(f32::MAX, f32::min) - f("akademie", "befoerderung.abstand_profi");
        let ersatz = bester(&|q| w.players[q].youth == 0 && !self.xi.contains(&q)).map(|q| idee(crate::id("ersatz"), name(q)));
        let zweite = bester(&|q| w.players[q].youth > 0 && w.players[q].ovr >= nah).map(|q| idee(crate::id("jugend"), name(q)))
            .or_else(|| self.in_window().filter(|_| w.players[p].inj as f32 >= f("assistent", "verletzt.markt_tage")).map(|(_, b)| idee(crate::id("markt"), crate::date::short(w.season, b))))
            .or_else(|| bester(&|q| self.xi.contains(&q) && w.players[q].pos != w.players[p].pos).map(|q| idee(crate::id("umbau"), name(q))));
        ersatz.into_iter().chain(zweite).collect()
    }
    pub fn rat_antwort(&mut self, sub: &str, bezug: &[usize], key: &str) -> String {
        let (art, dringend) = sub.split_once(':').unwrap_or((sub, "0"));
        let faktor = if dringend == "1" { f("assistent", "beziehung.hoch_faktor") } else { 1.0 };
        let abs = self.abs();
        let ja = key.starts_with(crate::id("annehmen"));
        let w = if ja { f("assistent", "beziehung.angenommen") } else { f("assistent", "beziehung.abgelehnt") } * faktor;
        self.mensch.co_eintraege.push((abs, w));
        self.mensch.co_eintraege.retain(|x| abs < x.0 + 60);
        let co = self.co_name.clone();
        self.grund(&co, crate::inhalt::t("ui.vorgang.beziehung_zum_co_trainer"), w, if ja { crate::inhalt::t("ui.vorgang.rat_angenommen") } else { crate::inhalt::t("ui.vorgang.rat_abgelehnt") });
        if !ja { return crate::inhalt::t("ui.vorgang.er_nimmt_es_hin").into(); }
        let Some(&p) = bezug.first() else { return crate::inhalt::t("ui.akademie.notiert").into() };
        match art {
            "bringen" | "talent" => {
                self.co_wort_geben(p, true);
                if !self.xi.contains(&p) { self.co_bringt(p); }
                crate::inhalt::t("ui.vorgang.er_steht_in_der_naechsten").into()
            }
            "rausnehmen" => {
                self.co_wort_geben(p, false);
                self.co_nimmt_raus(p);
                // nobody else for his position (the only keeper): he plays on, and the assistant takes nothing back
                if self.xi.contains(&p) { self.co_wort_vergessen(p); return crate::inhalt::t("ui.akademie.notiert").into(); }
                crate::inhalt::t("ui.vorgang.er_sitzt_erst_einmal_draussen").into()
            }
            "gespraech" => { self.anliegen(p, crate::id("form"), true); crate::inhalt::t("ui.vorgang.ein_gespraech_steht_an").into() }
            _ => crate::inhalt::t("ui.akademie.notiert").into(),
        }
    }
    // ------------------------------------------------------------ the assistant keeps his word (edwinsyah 23.12.: "bring
    // him in", agreed, and on matchday the same assistant wanted somebody else). Kept in `co_sperre` with its days.
    pub(crate) fn wort_key(&self, p: usize, rein: bool) -> String { format!("{}|{}", if rein { "wort_rein" } else { "wort_raus" }, self.world.players[p].id) } // roh
    /// Did coach and assistant agree that `p` starts next (`rein`), or that he sits out?
    pub fn co_wort(&self, p: usize, rein: bool) -> bool {
        if self.mensch.co_sperre.is_empty() { return false; }
        let (abs, key) = (self.abs(), self.wort_key(p, rein));
        self.mensch.co_sperre.iter().any(|x| x.0 == key && abs < x.1)
    }
    fn co_wort_vergessen(&mut self, p: usize) {
        let k = [self.wort_key(p, true), self.wort_key(p, false)];
        self.mensch.co_sperre.retain(|x| !k.contains(&x.0));
    }
    fn co_wort_geben(&mut self, p: usize, rein: bool) {
        self.co_wort_vergessen(p);
        let eintrag = (self.wort_key(p, rein), self.abs() + f("assistent", "ablauf.tage") as u32);
        self.mensch.co_sperre.push(eintrag);
    }
    /// After an own match the word is kept: he played at least a half, or he was left out.
    pub(crate) fn co_wort_nach_spiel(&mut self, played: &[(usize, u8)]) {
        let minuten = |id: &str| played.iter().find(|m| self.world.players[m.0].id.to_string() == id).map_or(0, |m| m.1);
        self.mensch.co_sperre.retain(|x| match x.0.split_once('|') {
            Some(("wort_rein", id)) => minuten(id) < 45, // roh
            Some(("wort_raus", id)) => minuten(id) > 0, // roh
            _ => true,
        });
    }
    /// The assistant's extra points when he picks an eleven: his word outweighs strength, never the position (a step of
    /// `platz_stufe` costs more). None for one who may not play.
    pub fn co_zuschlag(&self, p: usize) -> Option<f32> {
        if self.liga_gesperrt(p) { return None; }
        // the line-up is handed over: he keeps the play time the coach has promised
        let zugesagt = self.co_lineup && self.mensch.versprechen.iter().any(|v| v.pid == p && v.stand == 0 && matches!(v.art.as_str(), "spielzeit" | "rolle") && !self.versprechen_erfuellt(v)); // roh
        // a rest the coach has set for this match day (belastungsplan.rs)
        if self.pause_am(p, self.abs()) { return Some(-30.0); }
        Some(if self.co_wort(p, true) { 30.0 } else if self.co_wort(p, false) { -30.0 } else if zugesagt { 30.0 } else { 0.0 })
    }
    /// Would he pick `p` himself, while the coach does not? Only then he says "bring him in".
    fn co_wuerde_bringen(&self, elf: &[(String, usize, f32)], p: usize) -> bool { elf.iter().any(|x| x.1 == p) && !self.current_xi().iter().any(|x| x.1 == p) }
    /// `p` into the eleven on the slot that suits him best, there for the weakest; everyone else stays where he is.
    fn co_bringt(&mut self, p: usize) {
        let elf = self.current_xi();
        if self.xi.len() != 11 || elf.len() != 11 { self.auto_lineup(); return; }
        let stufe = |k: usize| platz_stufe(&self.world.players[p], &elf[k].0);
        let k = elf.iter().position(|x| x.1 == p).or_else(|| (0..11).filter(|&k| !self.co_wort(elf[k].1, true)).min_by(|&a, &b| stufe(a).cmp(&stufe(b)).then(elf[a].2.total_cmp(&elf[b].2))));
        if let Some(k) = k { self.xi[k] = p; }
    }
    /// `p` out of the eleven: only his slot is filled anew. The list is read by slot, so it must not get shorter.
    pub(crate) fn co_nimmt_raus(&mut self, p: usize) {
        let Some(k) = self.xi.iter().position(|&x| x == p) else { return };
        let mut wahl = self.xi.clone();
        wahl[k] = usize::MAX;
        let (elf, _) = self.world.lineup_slots_mit(self.own, self.eigene_slots(), &wahl, &|q| self.co_zuschlag(q));
        if self.xi.len() != 11 || elf.len() != 11 { self.auto_lineup(); return; }
        self.xi[k] = elf[k].1;
    }
}

fn ist_gespraech(a: &Action) -> bool { matches!(a, Action::Wahl { art, .. } if art.starts_with("gespraech")) }

#[cfg(test)]
mod tests {
    use super::*;
    /// The demand's text said three days, the case beside it seven: the case takes the day the talks really end.
    #[test]
    fn frist_der_nachforderung_wie_im_text() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let fremd: Vec<usize> = (1..c.world.clubs.len()).flat_map(|k| c.world.clubs[k].squad.clone()).filter(|&p| c.world.players[p].youth == 0).take(400).collect();
        let mut gesehen = std::collections::BTreeSet::new();
        for p in fremd {
            c.negs.clear();
            c.inbox.clear();
            let i = c.neg_anlegen(p);
            if c.vor_unterschrift(i) { continue; }
            let m = &c.inbox[0];
            assert_eq!(m.frist, c.negs[i].haken_bis, "{}", m.title);
            assert!(m.body.contains(&c.frist_text(m.frist - c.abs())), "{}", m.body);
            gesehen.insert(m.action_art().unwrap().to_string());
        }
        assert_eq!(gesehen.len(), 2, "medical and demand: {gesehen:?}");
    }
    /// A bid said seven days and was gone after five: text, case and the day it runs out are one, also at the end of
    /// the window. An open bid of an older save gets its seven days too.
    #[test]
    fn frist_des_angebots_wie_im_text() {
        let ende = crate::world::WINDOWS[0].1;
        let tage = 7;
        for tag in [ende - 20, ende - 6, ende - 3, ende] {
            let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
            for k in 0..c.world.clubs.len() { c.world.clubs[k].balance = 1e9; c.world.clubs[k].level = 70.0; }
            for p in c.squad() { c.world.players[p].listed = true; c.world.players[p].ovr = 70.0; }
            c.world.day = tag;
            c.angebote_woche();
            let i = c.inbox.iter().position(|m| matches!(m.action, Action::TransferOffer { .. })).expect("a bid");
            let (id, heute) = (c.inbox[i].id, c.abs());
            assert_eq!(c.inbox[i].frist, heute + tage, "day {tag}");
            assert!(c.inbox[i].body.contains(&c.frist_text(tage)), "{}", c.inbox[i].body);
            c.inbox[i].frist = heute + 5;
            c.angebotsfristen_nachziehen();
            assert_eq!(c.inbox[i].frist, heute + 7, "an older save");
            let mut offen = 0;
            while !c.inbox[c.msg_platz(id, 0)].done { offen += 1; c.world.day += 1; c.posteingang_tag(); }
            assert_eq!(offen, tage, "open as long as the text says");
        }
    }
    /// A question tied to a match is over with the match (user wish 22.12.: the talk before the game stayed a task after it).
    #[test]
    fn aufgaben_vor_dem_spiel_verfallen_danach() {
        let ende = crate::inhalt::t("ui.vorgang.spiel_vorbei");
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.auto_lineup();
        // the evening before the first match
        while c.next_match().unwrap().day > c.world.day + 1 { c.ultimatum = None; c.end_day().unwrap(); }
        c.mensch.co_sperre.clear();
        c.inbox.clear();
        c.mind_games_frage();
        let p = c.squad()[0];
        c.msg(4, "x", "Tipp", "Text", Action::Wahl { art: "pool:scout_vertragstipp:1".into(), bezug: vec![p], optionen: vec![("a".into(), "A".into())] });
        c.msg(4, "x", "Anderes", "Text", Action::Wahl { art: "pool:joker_will_starten:1".into(), bezug: vec![p], optionen: vec![("a".into(), "A".into())] });
        let ids: Vec<u64> = c.inbox.iter().map(|m| m.id).collect(); // newest first: other, tip, talk before the match
        c.world.day += 1;
        assert!(c.today_match().is_some());
        c.spielaufgaben_verfallen();
        assert!(ids.iter().all(|id| !c.inbox[c.msg_platz(*id, 0)].done), "before the match everything can be answered");
        let r = c.prepare_match(None);
        c.apply_own_match(r);
        let stand = |c: &Career, k: usize| { let m = &c.inbox[c.msg_platz(ids[k], 0)]; (m.done, m.body.ends_with(ende)) };
        assert_eq!((stand(&c, 0), stand(&c, 1), stand(&c, 2)), ((false, false), (true, true), (true, true)));
        assert!(c.press.as_ref().is_some_and(|q| q.post), "the press conference after the match stays");
        // a save from before: the open task is cleaned when it is loaded
        let i = c.msg_platz(ids[2], 0);
        c.inbox[i].done = false;
        let datei = std::env::temp_dir().join(format!("calciom-spielaufgaben-{}.json", std::process::id()));
        std::fs::write(&datei, serde_json::to_vec(&c).unwrap()).unwrap();
        let d = load(&datei);
        let _ = std::fs::remove_file(&datei);
        let d = d.unwrap();
        assert!(d.inbox[d.msg_platz(ids[2], 0)].done && d.press.is_some_and(|q| q.post));
    }
    /// What an answer sets off goes on top of the inbox; the answer's own text stays in its message.
    #[test]
    fn antwort_bleibt_in_ihrer_meldung() {
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        let p = c.squad()[0];
        let k = (0..c.world.clubs.len()).find(|&x| x != c.own).unwrap();
        (c.world.players[p].ps.wunsch, c.world.players[p].ps.wb) = (true, 100.0);
        c.msg(2, "x", "Angebot", "Text", Action::TransferOffer { pid: p, club: k, fee: 1e6 });
        let (id, n) = (c.inbox[0].id, c.inbox.len());
        c.delegieren(0);
        assert!(c.inbox.len() > n, "the protest is a new message on top");
        let ende = crate::inhalt::t("ui.vorgang.ohne_antwort_abgelaufen");
        assert!(c.inbox.iter().find(|m| m.id == id).unwrap().body.ends_with(ende));
        assert!(!c.inbox[0].body.ends_with(ende), "the protest keeps its own text");
    }
    /// A sale he does not want is refused in one clear line, the offer stays open.
    #[test]
    fn verkauf_gegen_seinen_willen_sagt_nein() {
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        let p = c.squad()[0];
        let k = (0..c.world.clubs.len()).find(|&x| x != c.own).unwrap();
        c.world.players[p].ps.schub = -500.0;
        c.msg(2, "x", "Angebot", "Text", Action::TransferOffer { pid: p, club: k, fee: 1e6 });
        let nein = c.verkauf_verweigert(p, k).expect("he does not want to go");
        c.answer(0, true, 0);
        assert!(!c.inbox[0].done && c.inbox[0].body.contains(&nein) && c.world.players[p].team == c.own as i32);
    }
    #[test]
    fn aufstellung_nach_kriterien() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.auto_lineup();
        let alter = |c: &Career| c.xi.iter().map(|&p| c.world.players[p].age as f32).sum::<f32>() / 11.0;
        let a0 = alter(&c);
        c.aufstellung_kriterien = 1 | 1 << 6;
        c.auto_lineup();
        assert!(alter(&c) <= a0, "young players criterion makes the eleven younger");
        c.aufstellung_kriterien = 1 << 2;
        let p = c.xi[3];
        c.world.players[p].fit = 30.0;
        c.auto_lineup();
        assert!(!c.xi.contains(&p), "fitness alone leaves the exhausted out");
    }
    /// A squad of 22 for a 4-3-3 (formation 0): two per slot, the four centre-backs far stronger than the forwards
    /// (the others strong enough that no centre-back is clearly better in a related position).
    fn kader_433() -> (Career, [&'static str; 11]) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let slots = crate::world::formation_slots(0);
        c.formation = 0;
        c.frei.clear();
        let own = c.own;
        let alle = c.squad();
        assert!(alle.len() >= 22);
        c.world.clubs[own].squad = alle[..22].to_vec();
        for (k, &p) in alle[..22].iter().enumerate() {
            let pl = &mut c.world.players[p];
            pl.pos = slots[k % 11].into();
            pl.ovr = match pl.pos.as_str() { "CB" => 88.0, "CF" | "LWF" | "RWF" => 62.0, _ => 80.0 } - (k / 11) as f32; // roh
            (pl.inj, pl.susp, pl.fit, pl.morale, pl.form) = (0, 0, 100.0, 50.0, 0.0);
            pl.attrs.clear();
            pl.pp.clear();
        }
        (c, slots)
    }
    fn elf_auf(c: &Career, slot: &str) -> Vec<String> { c.current_xi().iter().filter(|x| x.0 == slot).map(|x| c.world.players[x.1].pos.clone()).collect() }
    /// User report 22.12.: the co-trainer put a centre-back (Tah) up front, his rating beat the weaker strikers.
    #[test]
    fn co_trainer_stellt_nach_position_auf() {
        let (mut c, slots) = kader_433();
        c.auto_lineup();
        for (i, &p) in c.xi.iter().enumerate() { assert_eq!(c.world.players[p].pos, slots[i], "everyone on his own position"); }
        // both strikers injured
        let vorn: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].pos == "CF").collect();
        for &p in &vorn { c.world.players[p].inj = 20; }
        c.auto_lineup();
        assert!(!c.xi.iter().any(|p| vorn.contains(p)), "injured players stay out");
        assert!(["LWF", "RWF"].contains(&elf_auf(&c, "CF")[0].as_str()), "a related position before the centre-back: {:?}", elf_auf(&c, "CF"));
        // no forward at all: midfielders move up, still no centre-back
        for p in c.squad() { if ["LWF", "RWF"].contains(&c.world.players[p].pos.as_str()) { c.world.players[p].susp = 1; } }
        c.auto_lineup();
        assert_eq!(c.xi.len(), 11);
        assert!(c.xi.iter().all(|&p| c.world.verfuegbar(p)));
        for s in ["CF", "LWF", "RWF"] { assert!(!elf_auf(&c, s).iter().any(|p| p == "CB" || p == "GK"), "{s}: {:?}", elf_auf(&c, s)); }
        // a learned position counts like his own
        let (mut c, _) = kader_433();
        let cb = c.squad().into_iter().find(|&p| c.world.players[p].pos == "CB" && c.world.players[p].ovr < 88.0).unwrap();
        c.world.players[cb].pp = vec![0; 13];
        c.world.players[cb].pp[crate::pesdb::pos_index("CF") as usize] = 1;
        c.auto_lineup();
        assert_eq!(elf_auf(&c, "CF"), ["CB"]);
    }
    /// A related position goes before a learned one only when he is clearly stronger there (Díaz 75, Cardozo 56), the
    /// next line and a centre-back never do, however strong.
    #[test]
    fn co_trainer_verwandt_nur_deutlich_staerker() {
        let vorn = |stark: f32, pos: &str| {
            let (mut c, _) = kader_433();
            let st: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].pos == "CF").collect();
            c.world.players[st[1]].inj = 9;
            c.world.players[st[0]].ovr = 56.0;
            // a third man who is not needed on his own position
            let p = c.world.clubs[c.own].squad.iter().copied().filter(|&p| c.world.players[p].pos == "RB").min_by(|a, b| c.world.players[*a].ovr.total_cmp(&c.world.players[*b].ovr)).unwrap();
            (c.world.players[p].pos, c.world.players[p].ovr) = (pos.into(), 62.0);
            for q in c.squad() { if c.world.players[q].pos == pos { c.world.players[q].ovr = stark; } }
            c.auto_lineup();
            elf_auf(&c, "CF")[0].clone()
        };
        // LWF to CF costs 11 points: 83 is 72 up front, 71 is 60
        assert_eq!(vorn(83.0, "LWF"), "LWF", "16 points stronger on the slot");
        assert_eq!(vorn(71.0, "LWF"), "CF", "4 points are not enough");
        assert_eq!(vorn(99.0, "AMF"), "CF", "the next line stays behind");
        assert_eq!(vorn(99.0, "CB"), "CF", "a centre-back stays behind");
    }
    /// The points off follow what he knows: Olise in attacking midfield fully, half or not learned, keeper and field mixed.
    /// They are the same for the display and the match, and training a position brings them down.
    #[test]
    fn abzug_nach_koennen() {
        use crate::world::pos_penalty;
        let (mut c, _) = kader_433();
        let p = c.squad().into_iter().find(|&p| c.world.players[p].pos == "RWF").unwrap();
        let om = crate::pesdb::pos_index("AMF") as usize;
        { let pl = &mut c.world.players[p]; (pl.ovr, pl.age, pl.attrs, pl.pp) = (93.0, 21, vec![90.0; 25], vec![0; 13]); pl.pp[10] = 2; }
        let mut vorher = c.world.eff(p, "RWF");
        for (stufe, ab) in [(2u8, 4.0f32), (1, 7.0), (0, 11.0)] {
            c.world.players[p].pp[om] = stufe;
            assert_eq!(pos_penalty(&c.world.players[p], "AMF"), ab);
            let e = c.world.eff(p, "AMF");
            assert!((c.world.eff(p, "RWF") - e - ab).abs() < 1e-3 && e < vorher, "the match");
            vorher = e;
            let pl = &c.world.players[p];
            assert!((crate::wertung::stilwert_platz(pl, "AMF", 14) - (90.0 - ab)).abs() < 1e-3, "the display");
        }
        assert_eq!((pos_penalty(&c.world.players[p], "RWF"), pos_penalty(&c.world.players[p], "GK")), (0.0, 40.0));
        c.world.players[p].pp.clear();
        assert_eq!(pos_penalty(&c.world.players[p], "AMF"), 11.0, "no levels known");
        let tw = c.squad().into_iter().find(|&p| c.world.players[p].pos == "GK").unwrap();
        assert_eq!(pos_penalty(&c.world.players[tw], "CF"), 40.0);
        // training: halfway half learned, at the end his main position, and the old one stays fully learned
        c.world.players[p].pp = vec![0; 13];
        c.world.players[p].pp[10] = 2;
        let tage = c.umschulen(p, "AMF").unwrap();
        let mut stufen = vec![];
        for _ in 0..=tage {
            let ab = pos_penalty(&c.world.players[p], "AMF");
            if stufen.last() != Some(&ab) { stufen.push(ab); }
            c.world.day += 1;
            c.umschulung_tag();
        }
        assert_eq!((stufen, pos_penalty(&c.world.players[p], "RWF")), (vec![11.0, 7.0, 0.0], 4.0));
    }
    /// Cherki and Tah: a much stronger forward never fills in at centre-back while a defender is there, nor a centre-back
    /// up front; without any the eleven is still full.
    #[test]
    fn fremde_linie_nur_in_der_not() {
        let (mut c, _) = kader_433();
        let auf = |c: &Career, pos: &str| -> Vec<usize> { c.squad().into_iter().filter(|&p| c.world.players[p].pos == pos).collect() };
        for p in c.squad() { let pl = &mut c.world.players[p]; pl.pp = vec![0; 13]; pl.pp[crate::pesdb::pos_index(&pl.pos) as usize] = 2; pl.ovr = if ["CF", "LWF", "RWF"].contains(&pl.pos.as_str()) { 97.0 } else { 60.0 }; }
        let iv = auf(&c, "CB");
        for &p in &iv[1..] { c.world.players[p].inj = 9; }
        c.auto_lineup();
        for s in ["CB", "LB", "RB"] { assert!(elf_auf(&c, s).iter().all(|p| ["CB", "LB", "RB"].contains(&p.as_str())), "{s}: {:?}", elf_auf(&c, s)); }
        for p in c.squad() { let pl = &mut c.world.players[p]; if ["CB", "LB", "RB"].contains(&pl.pos.as_str()) { pl.inj = 9; } }
        c.auto_lineup();
        assert_eq!(c.xi.len(), 11);
        assert!(c.xi.iter().all(|&p| c.world.verfuegbar(p)), "in need somebody plays there");
    }
    /// The slots are shared out together, unregistered players stay out, and without anyone fitting there are still eleven.
    #[test]
    fn co_trainer_verteilt_gemeinsam_und_findet_immer_elf() {
        // one player for two slots: the right winger who also plays left goes where nobody else can
        let (mut c, _) = kader_433();
        let auf = |c: &Career, pos: &str| -> Vec<usize> { c.squad().into_iter().filter(|&p| c.world.players[p].pos == pos).collect() };
        for p in auf(&c, "LWF") { c.world.players[p].inj = 9; }
        let rw = auf(&c, "RWF");
        c.world.players[rw[0]].ovr = 80.0;
        c.world.players[rw[0]].pp = vec![0; 13];
        c.world.players[rw[0]].pp[crate::pesdb::pos_index("LWF") as usize] = 1;
        c.auto_lineup();
        let auf_platz = |c: &Career, s: &str| c.current_xi().iter().find(|x| x.0 == s).unwrap().1;
        assert_eq!((auf_platz(&c, "LWF"), auf_platz(&c, "RWF")), (rw[0], rw[1]));
        // not registered for the league: not suggested
        let (mut c, _) = kader_433();
        let st = auf(&c, "CF");
        assert!(matches!(c.next_termin(), Some((Wo::Liga(_), _))));
        c.liga_nicht.insert(st[0]);
        c.auto_lineup();
        assert_eq!(auf_platz(&c, "CF"), st[1]);
        // a centre-back picked up front by hand: the co-trainer names the weaker striker
        let cb = auf(&c, "CB").into_iter().find(|p| !c.xi.contains(p)).unwrap();
        let i = c.xi.iter().position(|&p| p == st[1]).unwrap();
        c.xi[i] = cb;
        assert!(c.co_opinion().contains(&c.world.players[st[1]].name), "{}", c.co_opinion());
        // only defenders fit, both keepers out: eleven all the same, a fit field player in goal before an injured keeper
        let (mut c, _) = kader_433();
        for p in auf(&c, "GK") { c.world.players[p].inj = 9; }
        for p in c.squad() { if c.world.players[p].pos != "GK" { c.world.players[p].pos = "CB".into(); } }
        for p in c.squad().into_iter().filter(|&p| c.world.players[p].inj == 0).skip(11).collect::<Vec<_>>() { c.world.players[p].susp = 1; }
        c.auto_lineup();
        assert_eq!(c.xi.len(), 11);
        assert!(c.xi.iter().all(|&p| c.world.verfuegbar(p)));
        // fewer than eleven fit: the unavailable only fill up
        c.world.players[c.xi[4]].inj = 9;
        c.auto_lineup();
        assert_eq!((c.xi.len(), c.xi.iter().filter(|&&p| c.world.verfuegbar(p)).count()), (11, 10));
    }
    /// Offers and questions about players who are not in our squad closed on the next day ("he's no longer with us") and
    /// could never be answered. They stay open until he can no longer be had, or the talks or the loan are over.
    #[test]
    fn faelle_um_fremde_spieler_bleiben_offen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let fremd: Vec<usize> = c.world.clubs[1].squad.iter().copied().filter(|&p| c.world.players[p].youth == 0 && c.world.players[p].leihe.is_none()).take(2).collect();
        let (ziel, gabe) = (fremd[0], fremd[1]);
        let (frei, verliehen, eigen) = (c.squad()[20], c.squad()[19], c.squad()[18]);
        c.neg_anlegen(ziel);
        c.release(frei);
        c.world.an_partner(verliehen, 0, 2, false);
        c.world.koops.clear();
        c.world.koops.push(crate::farm::Koop { haupt: 1, partner: 0, bis: c.world.season + 2, betrag: 0.0, plaetze: 3, min_leihen: 0, bleiben: false, verstoesse: 0 });
        c.inbox.clear();
        let faelle = [("leihgabe:1:70", gabe, "nicht_zu_haben"), ("sichtung", frei, "nicht_zu_haben"), ("nachfrage:1", ziel, "gespraeche"), ("sdeinwand:", ziel, "gespraeche"), ("leihstand", verliehen, "leihe"), ("umschulen:CF", eigen, "er_ist_nicht_mehr")];
        for (art, p, _) in faelle { c.msg(1, art, art, art, Action::Wahl { art: art.into(), bezug: vec![p], optionen: vec![("a".into(), "A".into())] }); }
        c.world.day += 1;
        c.posteingang_tag();
        for m in &c.inbox { assert!(!m.done, "{} stays open: {}", m.title, m.body); }
        // now each has lost its ground
        for p in [gabe, frei, eigen] { c.world.players[p].team = 3; }
        c.negs.clear();
        c.world.umziehen(verliehen, 2, 0);
        c.world.players[verliehen].leihe = None;
        c.posteingang_tag();
        for (art, _, k) in faelle {
            let m = c.inbox.iter().find(|m| m.title == art).unwrap();
            assert!(m.done && m.body.ends_with(crate::inhalt::t(&format!("ui.vorgang.ueberholt_{k}"))), "{art}: {}", m.body);
        }
    }
    /// They now reach their deadline: the assistant signs, recalls and confirms nothing in the coach's name.
    #[test]
    fn ohne_antwort_keine_zusage_um_fremde_spieler() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let (frei, verliehen) = (c.squad()[20], c.squad()[19]);
        c.release(frei);
        c.world.an_partner(verliehen, 0, 2, false);
        c.inbox.clear();
        let o = |x: &[&str]| x.iter().map(|k| (k.to_string(), k.to_string())).collect::<Vec<_>>();
        c.msg(1, "s", "s", "s", Action::Wahl { art: "sichtung".into(), bezug: vec![frei], optionen: o(&[&frei.to_string(), "keinen"]) });
        c.msg(1, "l", "l", "l", Action::Wahl { art: "leihstand".into(), bezug: vec![verliehen], optionen: o(&["holen", "warten"]) });
        for _ in 0..10 { c.world.day += 1; c.posteingang_tag(); }
        assert!(c.inbox.iter().all(|m| m.done));
        assert_eq!((c.world.players[frei].team, c.world.players[verliehen].team), (-1, 2));
    }
    #[test]
    fn warnung_nach_verlaengerung_ueberholt() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let p = c.squad()[3];
        c.msg(1, "Test", "Vertrag läuft aus", "", Action::Wahl { art: "vvwarn:x".into(), bezug: vec![p], optionen: vec![("verlaengern".into(), "x".into()), ("lassen".into(), "y".into())] });
        c.world.players[p].contract_end = c.world.season + 3;
        c.posteingang_tag();
        let i = c.inbox.iter().position(|m| matches!(&m.action, Action::Wahl { art, .. } if art == "vvwarn:x")).unwrap();
        assert!(c.inbox[i].done, "the extended contract makes the warning outdated");
        assert!(!c.negs.iter().any(|n| n.pid == p), "no new talks opened");
    }
    #[test]
    fn soll_uebernimmt_der_co_trainer() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        c.world.day = crate::world::LEAGUE_START + 10; // in the season: no playing-time complaints in the off-season
        let p = c.squad()[5];
        c.anliegen(p, "spielzeit", true);
        let i = c.inbox.iter().position(|m| matches!(m.action, Action::Wahl { .. })).unwrap();
        assert_eq!(c.inbox[i].pflicht, 1);
        let b0 = c.world.players[p].ps.bez;
        for _ in 0..6 { c.world.day += 1; c.posteingang_tag(); }
        let i = c.inbox.iter().position(|m| matches!(m.action, Action::Wahl { .. })).unwrap();
        assert!(c.inbox[i].done, "taken over at the deadline");
        assert!(c.inbox[i].body.contains("Co-Trainer"));
        let _ = b0;
        assert!((c.co_beziehung() - 55.0).abs() < 1e-3);
        c.rat_antwort("bringen:0", &[p], "annehmen");
        assert!(c.co_beziehung() > 55.0);
    }
    /// The assistant names what he announces: two ideas, one or none, with as many answers.
    #[test]
    fn rat_bei_langer_verletzung_nennt_seine_ideen() {
        let t = crate::inhalt::t;
        let rat = |c: &mut Career, p: usize| {
            c.inbox.clear();
            c.mensch.co_sperre.clear();
            c.results = vec!["S".into(); 5];
            for q in c.squad() { c.world.players[q].ps.an = q == p; }
            c.cotrainer_woche();
            let m = c.inbox.iter().find(|m| matches!(&m.action, Action::Wahl { art, .. } if art.starts_with("rat:verletzt"))).expect("his advice").clone();
            let Action::Wahl { optionen, .. } = m.action else { unreachable!() };
            (m.body, optionen)
        };
        let (mut c, _) = kader_433();
        c.world.day = 100; // no transfer window
        assert!(c.in_window().is_none());
        c.auto_lineup();
        let auf = |c: &Career, pos: &str| -> Vec<usize> { c.squad().into_iter().filter(|&p| c.world.players[p].pos == pos).collect() };
        let st = auf(&c, "CF");
        let p = *st.iter().find(|q| c.xi.contains(q)).unwrap();
        let q = *st.iter().find(|&&q| q != p).unwrap();
        (c.world.players[p].inj, c.world.players[q].name) = (62, "Pál Kerkézy".into());
        { let pl = &mut c.world.players[p]; pl.age = 28; pl.last.clear(); } // no other advice about him
        // a youngster near our level
        let y = c.squad().into_iter().find(|&y| c.world.players[y].pos == "RB" && !c.xi.contains(&y)).unwrap();
        { let pl = &mut c.world.players[y]; (pl.youth, pl.pos, pl.ovr, pl.name) = (19, "CF".into(), 61.0, "Bence Orlay".into()); }
        let (text, opts) = rat(&mut c, p);
        assert!(text.contains(t("ui.vorgang.idee.zwei")) && text.contains("Pál Kerkézy") && text.contains("Bence Orlay"), "{text}");
        assert_eq!((text.matches("\n• ").count(), opts.len()), (2, 3));
        // the answer moves only the relationship with the assistant
        let vorher = (c.world.players[p].form, c.world.players[p].morale, c.xi.clone(), c.co_beziehung());
        assert_eq!(c.rat_antwort("verletzt:0", &[p], &opts[1].0), t("ui.akademie.notiert"));
        assert!(c.co_beziehung() > vorher.3 && (c.world.players[p].form, c.world.players[p].morale, c.xi.clone()) == (vorher.0, vorher.1, vorher.2));
        // no youngster, the window open: the market, but not for a short absence
        c.world.players[y].inj = 9;
        c.world.day = WINDOWS[1].0;
        let bis = crate::date::short(c.world.season, WINDOWS[1].1);
        assert!(rat(&mut c, p).0.contains(&bis));
        c.world.players[p].inj = 30;
        assert!(!rat(&mut c, p).0.contains(&bis));
        // nobody can move over: one idea; the next in line injured too: none
        c.world.day = 100;
        for q in c.squad() { if ["LWF", "RWF"].contains(&c.world.players[q].pos.as_str()) { c.world.players[q].susp = 1; } }
        for q in c.squad() { if platz_stufe(&c.world.players[q], "CF") == 1 { c.world.players[q].inj = 9; } }
        let (text, opts) = rat(&mut c, p);
        assert!(text.contains(t("ui.vorgang.idee.eine")) && text.contains("Pál Kerkézy"), "{text}");
        assert_eq!((text.matches("\n• ").count(), opts.len()), (1, 2));
        c.world.players[q].inj = 9;
        let (text, opts) = rat(&mut c, p);
        assert!(!text.contains('•') && !text.contains(t("ui.vorgang.idee.eine")) && !text.contains(t("ui.vorgang.idee.zwei")), "{text}");
        assert_eq!(opts.iter().map(|o| o.0.as_str()).collect::<Vec<_>>(), ["annehmen", "ablehnen"]);
    }
    fn auf_platz(c: &Career, slot: &str) -> usize { c.current_xi().iter().find(|x| x.0 == slot).unwrap().1 }
    fn zweiter(c: &Career, pos: &str) -> usize { c.squad().into_iter().find(|&p| c.world.players[p].pos == pos && !c.xi.contains(&p)).unwrap() }
    /// edwinsyah 23.12.: "bring Josh Key in", agreed, and on matchday the same assistant wanted another right-back.
    #[test]
    fn co_trainer_haelt_sein_wort() {
        let (mut c, _) = kader_433();
        c.auto_lineup();
        let (p, erster, vorher) = (zweiter(&c, "RB"), auf_platz(&c, "RB"), c.xi.clone());
        c.world.players[p].ovr = 70.0; // ten points behind the other one
        assert_eq!(c.rat_antwort("bringen:0", &[p], "annehmen"), crate::inhalt::t("ui.vorgang.er_steht_in_der_naechsten"));
        assert_eq!(auf_platz(&c, "RB"), p, "on his own position, not for the weakest defender");
        assert_eq!(c.xi.iter().zip(&vorher).filter(|(a, b)| a != b).count(), 1);
        assert!(!c.co_opinion().contains(&c.world.players[erster].name), "{}", c.co_opinion());
        c.auto_lineup();
        assert!(c.xi.contains(&p), "accepting his eleven keeps him in");
        // injured: no word helps
        c.world.players[p].inj = 9;
        c.auto_lineup();
        assert!(!c.xi.contains(&p));
        c.world.players[p].inj = 0;
        // a short appearance is no start; after a half the word is kept and strength counts again
        c.co_wort_nach_spiel(&[(p, 20)]);
        assert!(c.co_wort(p, true));
        c.co_wort_nach_spiel(&[(p, 90)]);
        assert!(!c.co_wort(p, true));
        c.auto_lineup();
        assert_eq!(auf_platz(&c, "RB"), erster);
    }
    /// "Leave him out" moved everybody behind him one slot on.
    #[test]
    fn co_trainer_nimmt_nur_einen_raus() {
        let (mut c, _) = kader_433();
        c.auto_lineup();
        let (p, vorher) = (auf_platz(&c, "RB"), c.xi.clone());
        c.rat_antwort("rausnehmen:0", &[p], "annehmen");
        assert_eq!(c.xi.len(), 11);
        for (a, b) in c.xi.iter().zip(&vorher) { assert!(if *b == p { *a != p && c.world.players[*a].pos == "RB" } else { a == b }); }
        assert!(!c.co_opinion().contains(&c.world.players[p].name), "{}", c.co_opinion());
        c.auto_lineup();
        assert!(!c.xi.contains(&p));
        c.co_wort_nach_spiel(&[]);
        c.auto_lineup();
        assert!(c.xi.contains(&p), "one match out, then strength counts again");
        // the only keeper stays
        let tw: Vec<usize> = c.squad().into_iter().filter(|&q| c.world.players[q].pos == "GK").collect();
        let nr1 = *tw.iter().find(|q| c.xi.contains(q)).unwrap();
        for &q in &tw { if q != nr1 { c.world.players[q].inj = 9; } }
        assert_eq!(c.rat_antwort("rausnehmen:0", &[nr1], "annehmen"), crate::inhalt::t("ui.akademie.notiert"));
        assert!(c.xi.contains(&nr1) && !c.co_wort(nr1, false));
    }
    /// He recommends only whom he would pick himself.
    #[test]
    fn co_trainer_empfiehlt_nur_wen_er_aufstellt() {
        let (mut c, _) = kader_433();
        c.world.day = crate::world::LEAGUE_START + 10;
        c.auto_lineup();
        c.results = vec!["S".into(); 5];
        let p = zweiter(&c, "RB");
        for q in c.squad() { c.world.players[q].ps.an = q == p; }
        { let pl = &mut c.world.players[p]; pl.last = vec![8.0; 3]; pl.ps.einsatz = vec![0.0; 5]; pl.age = 28; pl.ovr = 60.0; }
        let rat = |c: &mut Career| { c.inbox.clear(); c.mensch.co_sperre.clear(); c.cotrainer_woche(); c.inbox.iter().any(|m| matches!(&m.action, Action::Wahl { art, .. } if art.starts_with("rat:bringen"))) };
        assert!(!rat(&mut c), "in form, but clearly weaker than the starter");
        c.world.players[p].ovr = 90.0;
        assert!(rat(&mut c));
    }
}
