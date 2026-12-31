//! Career milestones and reward moments (SPIELGEFUEHL.md measures 3 and 4): ten milestones with progress and a seal,
//! and full-screen moments for a milestone, a title, a new licence and a signing. The milestones are CalcioM's own
//! (the Python version only had an empty tab), the numbers are in assets/regeln/meilensteine.toml.
use crate::game::*;
use serde::{Deserialize, Serialize};

/// A reward moment waiting to be shown full screen (shown once, then gone; not saved).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Feier {
    pub art: String,
    pub titel: String,
    pub text: String,
    pub spieler: Option<usize>,
    pub club: Option<usize>,
    /// Voices on a big signing or renewal (Fabian 24.11.): (who, what they say), shown under the text.
    #[serde(default)]
    pub stimmen: Vec<(String, String)>,
    /// An upcoming big match (Fabian 25.11.): the opponent and the competition (cup or not, index), for crests and colours.
    #[serde(default)]
    pub gegner: Option<usize>,
    #[serde(default)]
    pub wo: Option<(bool, usize)>,
    /// The day and the players of a moment that takes in others of its kind (sammeln.rs).
    #[serde(default)]
    pub tag: u32,
    #[serde(default)]
    pub sammel: Option<crate::sammeln::Sammel>,
    /// A signing (detailed announcement): the fee paid (`gegner` holds the club he came from) and the voices beyond
    /// fans, press and captain (the player, his old club, the assistant), shown only in the detailed version.
    #[serde(default)]
    pub abloese: f64,
    #[serde(default)]
    pub mehr: Vec<(String, String)>,
    /// The name of our player who went the other way: a swap is no free transfer.
    #[serde(default)]
    pub tausch: Option<String>,
}

/// (id, kind of count, target) of the milestones, from meilensteine.toml.
pub fn liste() -> Vec<(String, String, f32)> {
    crate::mensch::arr("meilensteine", "meilenstein").iter().filter_map(|m| Some((m["id"].as_str()?.to_string(), m["zaehlt"].as_str()?.to_string(), m["ziel"].as_f64()? as f32))).collect()
}

impl Career {
    /// The current count of a milestone kind (competitive matches only, meilensteine.toml testspiele_zaehlen): wins, matches, longest unbeaten run, clean sheets (own matches), titles,
    /// seasons as a coach, own players up to 19 with a first-team match, licence level (0 c … 3 pro).
    pub fn meilenstein_stand(&self, zaehlt: &str) -> f32 {
        let test = crate::regeln::wert("meilensteine", "testspiele_zaehlen").as_bool() == Some(true);
        let sp: Vec<_> = self.spiele.iter().filter(|x| test || !x.freundschaft).collect();
        match zaehlt {
            "siege" => sp.iter().filter(|x| x.tore > x.gegentore).count() as f32,
            "spiele" => sp.len() as f32,
            "serie" => { let (mut n, mut best) = (0, 0); for x in &sp { if x.tore >= x.gegentore { n += 1; best = best.max(n); } else { n = 0; } } best as f32 }
            "zu_null" => sp.iter().filter(|x| x.gegentore == 0).count() as f32,
            "titel" => (self.vereinstitel() - self.ms_start().1).max(0) as f32,
            // finished seasons with a match of ours; `history` also holds honours, dismissals and stadium news
            "saisons" => { let mut s: Vec<u32> = sp.iter().filter(|x| x.season < self.world.season && !x.freundschaft).map(|x| x.season).collect(); s.dedup(); s.len() as f32 },
            "talente" => self.squad().iter().filter(|&&p| self.world.players[p].age <= 19 && self.einsatz_bei_uns(p).1 as f32 >= crate::regeln::f("meilensteine", "talent_minuten")).count() as f32,
            "lizenz" => { let l = crate::mensch::lizenz_stufe(self.lizenz()); if l > self.ms_start().0 { l as f32 } else { 0.0 } },
            "kantersiege" => sp.iter().filter(|x| x.tore >= x.gegentore + 4).count() as f32,
            "derbysiege" => sp.iter().filter(|x| x.derby && x.tore > x.gegentore).count() as f32,
            "europa" => sp.iter().filter(|x| self.world.cups.iter().any(|c| (1..=3).contains(&c.kind) && c.name == x.wettbewerb)).count() as f32,
            "europa_siege" => sp.iter().filter(|x| x.tore > x.gegentore && self.world.cups.iter().any(|c| (1..=3).contains(&c.kind) && c.name == x.wettbewerb)).count() as f32,
            "tore" => sp.iter().map(|x| x.tore as f32).sum(),
            _ => 0.0,
        }
    }

    fn vereinstitel(&self) -> i32 { self.world.titles.iter().filter(|x| x.club == self.own).count() as i32 }
    /// What the start brought along and is no own achievement: the licence level and the club's titles. A professional
    /// coach chose the top licence with his background, also when his reputation only reaches it after some matches.
    /// Old saves without it: today's licence counts as the start, their titles as won.
    pub fn ms_start(&self) -> (u8, i32) {
        self.ms_start.unwrap_or_else(|| {
            let p = &self.trainerprofil;
            let stufe = if p.vorwissen >= 4 { crate::mensch::LIZENZEN.len() as u8 - 1 } else { crate::mensch::lizenz_stufe(p.start_lizenz()).max(crate::mensch::lizenz_stufe(self.lizenz())) };
            (stufe, if self.spieler_ms.is_none() { self.vereinstitel() } else { 0 })
        })
    }
    /// Keeps the start values, before the first own match or at the end of the first day.
    pub fn ms_start_merken(&mut self) {
        if self.ms_start.is_some() { return; }
        let s = self.ms_start();
        self.ms_start = Some(s);
        self.titel_gefeiert = self.titel_gefeiert.max(s.1 as usize);
    }
    /// A new club: its older titles and its squad's debuts are not ours, the own titles come along (`titel`: so many).
    pub fn ms_vereinswechsel(&mut self, titel: i32) {
        let da = self.vereinstitel();
        self.ms_start = Some((self.ms_start().0, da - titel));
        self.titel_gefeiert = da as usize;
        self.spieler_ms = None;
    }

    /// After every day: newly reached milestones are kept with their day, announced in the inbox and celebrated;
    /// a new own title is celebrated too.
    pub fn meilensteine_pruefen(&mut self) {
        self.ms_start_merken();
        let abs = self.abs();
        for (id, zaehlt, ziel) in liste() {
            if self.meilensteine.iter().any(|m| m.0 == id) { continue; }
            if self.meilenstein_stand(&zaehlt) < ziel { continue; }
            self.meilensteine.push((id.clone(), abs));
            let titel = crate::inhalt::t(&format!("ui.meilenstein.{id}")).to_string();
            let text = crate::tf!("ui.meilenstein.erreicht_text", titel, self.club().name);
            let co = self.co_name.clone();
            self.msg(0, &co, &crate::tf!("ui.meilenstein.erreicht", titel), &text, Action::None);
            self.meldung_art(crate::pages::Art::Meilenstein, vec![]);
            self.inbox[0].spieltag = self.ms_spieltag(&zaehlt);
            let own = self.own;
            self.feiern.push(Feier { art: crate::id("meilenstein").into(), titel, text, spieler: None, club: Some(own), stimmen: vec![], ..Default::default() });
        }
        self.spieler_meilensteine();
        // a big match today (Fabian 25.11.): a derby or a final is announced once, full screen, with both crests
        if let Some(t) = self.today_match() {
            let key = format!("ank:{}", self.abs()); // roh
            if !self.meilensteine.iter().any(|m| m.0 == key) {
                let f = self.fixture(t);
                let gegner = if f.h == self.own { f.a } else { f.h };
                let (own_n, opp_n) = (self.club().name.clone(), self.world.clubs[gegner].name.clone());
                let derby = self.world.derby(self.own, gegner);
                let finale = matches!(t.0, Wo::Pokal(ci) if self.world.cups[ci].fx[t.1].stage == 34 && self.world.cups[ci].kind != 6);
                if derby.is_some() || finale {
                    self.meilensteine.push((key, self.abs()));
                    let comp = self.comp_name(t);
                    let (art, titel) = if finale { (crate::id("finale"), crate::tf!("ui.feier.finale_titel", comp.clone())) } else { (crate::id("derby"), derby.map(|d| d.to_string()).unwrap_or_default()) };
                    let vk = self.vkey(&format!("ui.feier.{art}_text"), &opp_n);
                    let text = crate::tf!(&vk, own_n, opp_n, comp);
                    let wo = match t.0 { Wo::Liga(l) => (false, l), Wo::Pokal(ci) => (true, ci) };
                    let own = self.own;
                    self.feiern.push(Feier { art: art.into(), titel, text, spieler: None, club: Some(own), gegner: Some(gegner), wo: Some(wo), ..Default::default() });
                }
            }
        }
        let titel_jetzt = self.world.titles.iter().filter(|x| x.club == self.own).count();
        if titel_jetzt > self.titel_gefeiert {
            for x in self.world.titles.iter().filter(|x| x.club == self.own).skip(self.titel_gefeiert).cloned().collect::<Vec<_>>() {
                if self.meilensteine.iter().any(|m| m.0 == format!("sieg:{}:{}", x.season, x.comp)) { continue; } // roh
                let own = self.own;
                self.feiern.push(Feier { art: crate::id("titel").into(), titel: crate::world::liga_anzeige(&x.comp), text: crate::tf!("ui.feier.titel_text", self.club().name, crate::world::liga_anzeige(&x.comp), crate::date::season_label(x.season)), spieler: None, club: Some(own), stimmen: vec![], ..Default::default() });
            }
            self.titel_gefeiert = titel_jetzt;
        }
    }

    /// A player's competitive matches, minutes and goals for our first team this season (no friendlies, no other club).
    fn einsatz_bei_uns(&self, p: usize) -> (u32, u32, u32) {
        let (s, id) = (self.world.season, self.world.players[p].id);
        self.spieler_saison.iter().filter(|x| x.pid == id && !self.spiele.iter().any(|z| z.season == s && z.freundschaft && z.wettbewerb == x.wettbewerb))
            .fold((0, 0, 0), |a, x| (a.0 + x.spiele as u32, a.1 + x.minuten as u32, a.2 + x.tore as u32))
    }
    /// His matches and goals for us this season. `apps` and `goals` also hold what he did elsewhere (a transfer, a loan,
    /// the second team); they only count for who was here when we took over, whose matches before that nobody else has.
    pub fn saison_bei_uns(&self, p: usize) -> (u32, u32) {
        let (own, ab) = (self.own as i32, abs_day(self.world.season, 0));
        // a move of today is not booked yet: the club of yesterday tells
        let kam = self.world.team_stand.get(p).is_some_and(|&t| t != own) || self.world.wechsel.iter().any(|w| w.p == p && w.nach == own && w.abs >= ab);
        if kam || self.mgr_since < ab { let e = self.einsatz_bei_uns(p); return (e.0, e.2); }
        (self.world.players[p].apps as u32, self.world.players[p].goals as u32)
    }
    /// The day of the match behind a milestone found this morning: yesterday, when we (for caps: the national teams) played.
    fn ms_spieltag(&self, zaehlt: &str) -> Option<u32> {
        let gestern = self.abs().checked_sub(1)?;
        match zaehlt {
            "lizenz" | "saisons" => None,
            "laenderspiele" => Some(gestern),
            _ => self.spiele.iter().rev().any(|x| x.abs == gestern).then_some(gestern),
        }
    }
    /// Saves from before 23.12.: a newcomer's matches and goals at his old club counted for the player milestones. Such a
    /// mark of this season goes, with its message, so the real one is celebrated later. Only where two records agree on
    /// what he did for us (the season's figures and the reports of every match since he came); any doubt leaves it.
    pub fn falsche_meilensteine_zuruecknehmen(&mut self) {
        let (own, ab, abs) = (self.own as i32, abs_day(self.world.season, 0), self.abs());
        let marken: Vec<(String, String, u32)> = crate::mensch::arr("meilensteine", "spieler").iter().filter_map(|m| Some((m["id"].as_str()?.to_string(), m["zaehlt"].as_str()?.to_string(), m["ziel"].as_u64()? as u32))).collect();
        for (id, ms, tag) in self.spieler_ms.clone().unwrap_or_default() {
            let Some((_, zaehlt, ziel)) = marken.iter().find(|x| x.0 == ms && (x.1 == "spiele" || x.1 == "tore")) else { continue }; // roh
            let Some(p) = self.world.players.iter().position(|x| x.id == id && x.team == own) else { continue };
            // one move to us this season, before the mark, under this coach; never here before
            let hier: Vec<_> = self.world.wechsel.iter().filter(|w| w.p == p && (w.nach == own || w.von == own)).collect();
            let [w] = hier[..] else { continue };
            if w.nach != own || w.abs < ab.max(self.mgr_since) || w.abs >= tag || tag > abs || self.war_schon_hier(p) { continue; }
            if self.spieler_stand(p, zaehlt) >= *ziel || self.einsatz_laut_berichten(p, w.abs) != Some(self.saison_bei_uns(p)) { continue; }
            self.spieler_ms.as_mut().unwrap().retain(|x| !(x.0 == id && x.1 == ms));
            self.ms_meldung_entfernen(p, &ms, tag);
        }
    }
    fn war_schon_hier(&self, p: usize) -> bool {
        let (pl, club) = (&self.world.players[p], &self.club().name);
        let norm = crate::trainerbank::norm(club);
        pl.profil.laufbahn.iter().any(|x| &x.1 == club) || crate::realdaten::spieler(pl.id).is_some_and(|s| s.stationen.iter().any(|x| crate::trainerbank::norm(&x.verein) == norm))
    }
    /// His competitive matches and goals for us from day `ab` on by the match reports; None when a report is missing or
    /// does not explain every goal of ours.
    fn einsatz_laut_berichten(&self, p: usize, ab: u32) -> Option<(u32, u32)> {
        let (mut spiele, mut tore) = (0, 0);
        for s in self.spiele.iter().filter(|s| s.abs >= ab && !s.freundschaft) {
            let (h, a) = if s.heim { (self.own, s.gegner) } else { (s.gegner, self.own) };
            let b = self.world.berichte.iter().rev().find(|b| abs_day(b.season, b.day) == s.abs && (b.h, b.a) == (h, a) && !b.echt && !b.simuliert)?;
            let unsere: Vec<_> = b.ev.iter().filter(|e| e.kind <= 1 && e.side == !s.heim as u8).collect();
            if unsere.len() != s.tore as usize { return None; }
            spiele += b.noten.iter().any(|x| x.0 == p) as u32;
            tore += unsere.iter().filter(|e| e.kind == 0 && e.pid == p).count() as u32;
        }
        Some((spiele, tore))
    }
    /// The message of a mark goes; from a message about several players only his part.
    fn ms_meldung_entfernen(&mut self, p: usize, ms: &str, tag: u32) {
        let Some(i) = self.inbox.iter().position(|m| abs_day(m.season, m.day) == tag && m.sammel.as_ref().is_some_and(|s| s.art == ms && s.spieler().contains(&p))) else { return };
        let m = &mut self.inbox[i];
        let s = m.sammel.as_mut().unwrap();
        s.teile.retain(|t| t.pid != Some(p));
        match &s.teile[..] {
            [] => { self.inbox.remove(i); return; }
            [t] => { m.title = crate::tf!(&format!("ui.sms.{ms}.titel"), t.name.clone()); if let Some(pid) = t.pid { m.action = Action::Report { pid }; } s.key.clear(); }
            _ => m.title = s.titel(),
        }
        m.body = s.text();
        m.spieler = s.spieler();
    }
    /// His matches and goals of the running season for the club he is at: ours only what he did for us.
    pub fn saison_im_verein(&self, p: usize) -> (u32, u32) {
        let pl = &self.world.players[p];
        if pl.team == self.own as i32 { self.saison_bei_uns(p) } else { (pl.apps as u32, pl.goals as u32) }
    }
    /// The season just played as career stations: one of ours has only his matches for us under our name, those before a
    /// move of this season stand at the club he left (else they count as ours from the next season on).
    pub fn saison_stationen(&self, p: usize) -> Vec<(u32, String, u16, u16, f32)> {
        let (pl, season, own) = (&self.world.players[p], self.world.season, self.own as i32);
        if pl.team < 0 { return vec![]; }
        let (spiele, tore) = self.saison_im_verein(p);
        let mut v = vec![(pl.team, spiele as u16, tore as u16)];
        if pl.team == own {
            let ab = abs_day(season, 0);
            let von = self.world.team_stand.get(p).copied().into_iter().chain(self.world.wechsel.iter().rev().filter(|w| w.p == p && w.abs >= ab).map(|w| w.von)).find(|&t| t >= 0 && t != own);
            // our friendlies are in `apps` too, they belong to nobody
            let (s, t) = self.spieler_saison.iter().filter(|x| x.pid == pl.id).fold((0, 0), |a, x| (a.0 + x.spiele, a.1 + x.tore));
            if let Some(von) = von { v.insert(0, (von, pl.apps.saturating_sub(s), pl.goals.saturating_sub(t))); }
        }
        v.into_iter().filter(|x| x.1 > 0).map(|(c, s, t)| (season, self.world.clubs[c as usize].name.clone(), s, t, pl.avg_rating())).collect()
    }
    /// A player's count for a player milestone at the club: games and goals for the club (finished seasons in his
    /// career list plus this season), caps, a hat-trick this week.
    pub fn spieler_stand(&self, p: usize, zaehlt: &str) -> u32 {
        let pl = &self.world.players[p];
        let club = &self.club().name;
        let frueher = |i: usize| pl.profil.laufbahn.iter().filter(|x| &x.1 == club).map(|x| if i == 0 { x.2 as u32 } else { x.3 as u32 }).sum::<u32>();
        match zaehlt {
            "spiele" => frueher(0) + self.saison_bei_uns(p).0,
            "tore" => frueher(1) + self.saison_bei_uns(p).1,
            "laenderspiele" => pl.profil.laenderspiele as u32,
            "hattrick" => self.world.noten_woche.iter().any(|x| x.0 == p && x.2 >= 3) as u32,
            _ => 0,
        }
    }
    /// Player milestones of the own squad (meilensteine.toml [[spieler]]): debut, first goal, hat-trick, 50/100/200/300
    /// games, 25/50/100 goals, first cap; an inbox note with his banner, a boost for his morale, the big ones
    /// celebrated full screen. The first check only marks what was reached before.
    /// Our own trophy ceremony after a won final (Fabian 25.11.: FL27's own presentation can't be triggered): trophy,
    /// both crests, the score with penalties, the scorers of both sides. The plain title moment is skipped for this cup.
    pub fn siegerehrung(&mut self, ci: usize, res: &crate::world::MatchResult) {
        let (cup, own) = (self.world.cups[ci].name.clone(), self.own);
        self.meilensteine.push((format!("sieg:{}:{}", self.world.season, cup), self.abs())); // roh
        let home = res.h == own;
        let (opp, gf, ga) = if home { (res.a, res.hg, res.ag) } else { (res.h, res.ag, res.hg) };
        let mut text = format!("{} {gf}:{ga} {}", self.club().name, self.world.clubs[opp].name); // roh
        if let Some(p) = res.pens { text += &crate::tf!("ui.feier.elfer", crate::cups::pens_score(if home { p } else { (p.1, p.0) })); }
        // scorers per side in match order: "Kane 23', 67' · Musiala 80'"; an own goal carries the side it counts for
        let mut stimmen = vec![];
        for (seite, club) in [(if home { 0 } else { 1 }, own), (if home { 1 } else { 0 }, opp)] {
            let mut namen: Vec<(String, Vec<String>)> = vec![];
            for e in res.events.iter().filter(|e| e.kind <= 1 && e.side == seite) {
                let n = self.world.players[e.pid].name.clone() + if e.kind == 1 { crate::inhalt::t("ui.feier.eigentor") } else { "" };
                match namen.iter_mut().find(|x| x.0 == n) { Some(x) => x.1.push(format!("{}'", e.min)), None => namen.push((n, vec![format!("{}'", e.min)])) } // roh
            }
            if !namen.is_empty() { stimmen.push((self.world.clubs[club].name.clone(), namen.iter().map(|(n, m)| format!("{n} {}", m.join(", "))).collect::<Vec<_>>().join(" · "))); }
        }
        self.feiern.push(Feier { art: crate::id("siegerehrung").into(), titel: cup, text, spieler: None, club: Some(own), stimmen, gegner: Some(opp), wo: Some((true, ci)), ..Default::default() });
    }
    pub fn spieler_meilensteine(&mut self) {
        let liste: Vec<(String, String, u32, bool)> = crate::mensch::arr("meilensteine", "spieler").iter().filter_map(|m| Some((m["id"].as_str()?.to_string(), m["zaehlt"].as_str()?.to_string(), m["ziel"].as_u64()? as u32, m["feier"].as_bool().unwrap_or(false)))).collect();
        let erste = self.spieler_ms.is_none();
        let mut erreicht = self.spieler_ms.take().unwrap_or_default();
        let abs = self.abs();
        // the squad at the career start has played here before (the world has no history of it): no debut and no first
        // goal for each of them after the first match (Fabian 29.11.: too many messages); newcomers still get them
        if erste { for p in self.squad() { for ms in ["debuet", "erstes_tor"] { erreicht.push((self.world.players[p].id, ms.to_string(), abs)); } } } // roh
        for p in self.squad() {
            let id = self.world.players[p].id;
            for (ms, zaehlt, ziel, feier) in &liste {
                if erreicht.iter().any(|x| x.0 == id && &x.1 == ms) || self.spieler_stand(p, zaehlt) < *ziel { continue; }
                erreicht.push((id, ms.clone(), abs));
                // a hat-trick or a brace counts again in another week; the career ones once
                if erste { continue; }
                let name = self.world.players[p].name.clone();
                let titel = crate::tf!(&format!("ui.sms.{ms}.titel"), name.clone());
                let vk = self.vkey(&format!("ui.sms.{ms}.text"), &format!("{id}"));
                let text = crate::tf!(&vk, name.clone(), self.club().name.clone(), self.spieler_stand(p, zaehlt));
                self.world.players[p].morale = (self.world.players[p].morale + crate::regeln::f("meilensteine", "spieler_moral")).min(95.0);
                let co = self.co_name.clone();
                self.msg(0, &co, &titel, &text, Action::Report { pid: p });
                self.meldung_art(crate::pages::Art::Meilenstein, vec![p]);
                self.inbox[0].spieltag = self.ms_spieltag(zaehlt);
                self.msg_sammeln(ms, Some(p), &name);
                // a milestone of the Skill Tree list gives a point at once (skilltree.toml punkte.meilenstein_sp)
                if crate::regeln::wert("skilltree", "punkte.meilenstein_sp").as_array().into_iter().flatten().any(|x| x.as_str() == Some(ms.as_str())) { self.st_punkt(p, &titel); }
                if *feier { let own = self.own; self.feier_sammeln(ms, Feier { art: crate::id("meilenstein").into(), titel, text, spieler: Some(p), club: Some(own), stimmen: vec![], ..Default::default() }); }
            }
        }
        // a hat-trick is weekly: forgotten once the week's grades are gone, so the next one counts again
        erreicht.retain(|x| x.1 != crate::id("hattrick") || abs < x.2 + 8);
        self.spieler_ms = Some(erreicht);
    }
    /// A signing for the own club, celebrated full screen: photo, crest, number and what the scout said.
    /// `von`: the club he leaves (None: he was without a club); `tausch`: our player who goes there for him.
    pub fn feier_neuzugang(&mut self, p: usize, von: Option<usize>, abloese: f64, tausch: Option<usize>) {
        let tausch = tausch.map(|q| self.world.players[q].name.clone());
        let preis = tausch.as_ref().map_or_else(|| crate::world::money(abloese), |q| crate::tauschangebot::preis(abloese, q));
        let von_name = von.map_or_else(|| crate::inhalt::t("ui.wort.vereinslos").to_string(), |k| self.world.clubs[k].name.clone());
        let pl = &self.world.players[p];
        let text = crate::tf!("ui.feier.neuzugang_text", pl.name, von_name, preis, crate::world::pos_de(&pl.pos), pl.no);
        let titel = crate::tf!("ui.feier.neuzugang", pl.name);
        let own = self.own;
        let stimmen = self.feier_stimmen(p, false);
        let mehr = self.neuzugang_stimmen(p, von, abloese, abloese <= 0.0 && tausch.is_none());
        self.feier_sammeln("f_neuzugang", Feier { art: crate::id("neuzugang").into(), titel, text, spieler: Some(p), club: Some(own), stimmen, gegner: von, abloese, mehr, tausch, ..Default::default() });
    }
    /// His place in the own squad as a word: "stamm" (best at his position), "kampf" (one ahead of him), "breite",
    /// or "zukunft" for a young player who is not first choice yet.
    pub fn neuzugang_rolle(&self, p: usize) -> &'static str {
        let pl = &self.world.players[p];
        let vor = self.squad().into_iter().filter(|&q| q != p && self.world.players[q].youth == 0 && self.world.players[q].pos == pl.pos && self.world.players[q].ovr > pl.ovr).count();
        match vor { 0 => "stamm", _ if pl.age <= 21 => "zukunft", 1 => "kampf", _ => "breite" } // roh
    }
    /// The detailed announcement's other voices (Fabian 16.12.): the player himself, the club he left and the assistant,
    /// each by the deal (fee, age, free) or his role, each from its own shuffle bag.
    pub fn neuzugang_stimmen(&mut self, p: usize, von: Option<usize>, abloese: f64, frei: bool) -> Vec<(String, String)> {
        let (n, alter) = (self.world.players[p].name.clone(), self.world.players[p].age);
        // a star signing as in `complete`: the fee is a real share of the club's turnover
        let gross = abloese / self.umsatz_prognose().max(1.0) >= 0.04;
        let spieler = if frei { "frei" } else if gross { "star" } else if alter <= 21 { "jung" } else if alter >= 31 { "alt" } else { "normal" }; // roh
        let z = |c: &mut Career, wer: String, k: String| { let v = c.variante(&format!("neuzugang_{k}"), 2, &n); (wer, crate::tf!(&format!("ui.feier.stimme.neuzugang.{k}.{v}"), n.clone())) };
        let mut out = vec![z(self, n.clone(), format!("spieler.{spieler}"))];
        if let Some(k) = von {
            let art = if frei { "frei" } else if gross { "star" } else { "normal" }; // roh
            out.push(z(self, self.world.clubs[k].name.clone(), format!("exverein.{art}")));
        }
        if !self.co_name.is_empty() { let rolle = self.neuzugang_rolle(p); out.push(z(self, crate::tf!("ui.feier.d.co", self.co_name.clone()), format!("co.{rolle}"))); }
        out
    }
    /// An own player out for a while, full screen like a signing (Fabian 29.11.): an injury from 7 days on (he misses
    /// a match), a ban always. The matches he misses, and the assistant's stand-in from the same line.
    pub fn feier_ausfall(&mut self, p: usize, sperre: bool) {
        let pl = &self.world.players[p];
        if !sperre && pl.inj < crate::regeln::f("medizin", "vollbild_ab_tagen") as u16 { return; }
        if self.feiern.iter().any(|f| (f.spieler == Some(p) || f.sammel.as_ref().is_some_and(|s| s.spieler().contains(&p))) && (f.art == "verletzung" || f.art == "sperre")) { return; } // roh
        let (heute, bis) = (self.world.day, self.world.day + pl.inj as u32);
        let spiele = self.own_fixtures().into_iter().filter(|x| x.1.hg < 0 && x.1.day > heute);
        let verpasst: Vec<crate::world::Fixture> = if sperre {
            let (mut offen, mut allg) = (pl.profil.clone(), pl.susp);
            spiele.filter(|x| {
                let k = self.world.sperr_key(x.0);
                let fehlt = allg > 0 || offen.sperren.iter().any(|s| s.0 == k);
                offen.sperre_abbauen(&k);
                allg = allg.saturating_sub(1);
                fehlt
            }).map(|x| x.1).collect()
        } else { spiele.map(|x| x.1).filter(|f| f.day < bis).collect() };
        let gegner = |f: &crate::world::Fixture| self.world.club(if f.h == self.own { f.a } else { f.h }).name.clone();
        // no match missed (summer, international break, no date yet): the message is enough, there is no opponent to name
        let Some(naechster) = verpasst.first().map(gegner) else { return };
        let (titel, text) = if sperre {
            let text = crate::tf!("ui.feier.sperre_text", pl.name, self.world.sperren_text(p), naechster);
            (crate::tf!("ui.feier.sperre", pl.name), text)
        } else {
            (crate::tf!("ui.feier.verletzung", pl.name, pl.inj), if verpasst.len() == 1 { crate::tf!("ui.feier.verletzung_text_1", pl.name, pl.inj_name, naechster) } else { crate::tf!("ui.feier.verletzung_text", pl.name, pl.inj_name, verpasst.len(), naechster) })
        };
        // the stand-in: the best fit player of the same line who is not in the eleven
        let teil = crate::world::part_of(&pl.pos);
        let ersatz = self.squad().into_iter().filter(|&q| q != p && !self.xi.contains(&q) && self.world.verfuegbar(q) && !self.liga_gesperrt(q) && crate::world::part_of(&self.world.players[q].pos) == teil)
            .max_by(|a, b| self.world.players[*a].ovr.partial_cmp(&self.world.players[*b].ovr).unwrap());
        let stimmen = ersatz.map(|q| vec![(self.co_name.clone(), crate::tf!("ui.feier.ersatz", self.world.players[q].name.clone()))]).unwrap_or_default();
        let own = self.own;
        let f = Feier { art: (if sperre { crate::id("sperre") } else { crate::id("verletzung") }).into(), titel, text, spieler: Some(p), club: Some(own), stimmen, ..Default::default() };
        if !sperre && self.schwerer_ausfall(p) { self.feiern.push(f); } else { self.feier_sammeln(if sperre { "f_sperre" } else { "f_verletzung" }, f); }
    }
    /// Fans, a transfer reporter and the captain on a signing or renewal of a player at least at the club's level;
    /// each line from its own shuffle bag. None for smaller deals.
    pub fn feier_stimmen(&mut self, p: usize, verlaengerung: bool) -> Vec<(String, String)> {
        if self.world.players[p].ovr < self.club().level { return vec![]; }
        let art = if verlaengerung { "vertrag" } else { "neuzugang" }; // roh
        let n = self.world.players[p].name.clone();
        let mut z = |c: &mut Career, wer: String, k: &str| { let v = c.variante(&format!("feier_{art}_{k}"), 4, &n); (wer, crate::tf!(&format!("ui.feier.stimme.{art}.{k}.{v}"), n.clone())) };
        let mut out = vec![z(self, crate::inhalt::t("ui.feier.stimme.fans").into(), crate::id("fans"))];
        let blatt = self.blatt(0);
        if !blatt.is_empty() { out.push(z(self, blatt, crate::id("presse"))); }
        if let Some(k) = self.kapitaen().filter(|&k| k != p) { let kn = self.world.players[k].name.clone(); out.push(z(self, kn, crate::id("kapitaen"))); }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fabian 29.11.: an injury of a week or more and every ban come full screen, a short knock does not.
    #[test]
    fn ausfall_als_vollbild() {
        let mut c = Career::new(crate::world::testwelt(4), 0, "Test"); // roh
        let p = c.squad()[0];
        c.world.players[p].inj = 3;
        c.feier_ausfall(p, false);
        assert!(c.feiern.is_empty(), "three days: only the message");
        // in the summer no match is missed: no full screen either
        let heute = c.world.day;
        c.world.players[p].inj = 14;
        c.world.day = 345;
        c.feier_ausfall(p, false);
        assert!(c.feiern.is_empty(), "no match missed: only the message");
        c.world.day = heute;
        c.world.players[p].inj = 40;
        c.feier_ausfall(p, false);
        c.feier_ausfall(p, false);
        assert_eq!(c.feiern.len(), 1, "two weeks: once full screen");
        assert_eq!(c.feiern[0].art, "verletzung");
        c.world.players[p].inj = 0;
        c.world.players[p].susp = 1;
        c.feiern.clear();
        c.feier_ausfall(p, true);
        assert_eq!(c.feiern.first().map(|f| f.art.as_str()), Some("sperre"));
    }
    /// Fabian 24.11.: a big signing gets voices (fans, press, captain), a small one none; no voice twice in a row.
    #[test]
    fn grosse_transfers_mit_stimmen() {
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test");
        let lvl = c.club().level;
        let gross = (0..c.world.players.len()).find(|&p| c.world.players[p].ovr >= lvl + 2.0).unwrap();
        let klein = (0..c.world.players.len()).find(|&p| c.world.players[p].ovr < lvl - 10.0).unwrap();
        let a = c.feier_stimmen(gross, false);
        assert!(!a.is_empty() && a.iter().all(|(w, t)| !w.is_empty() && !t.is_empty() && !t.contains("ui.")), "{a:?}");
        assert!(c.feier_stimmen(klein, true).is_empty());
        let b = c.feier_stimmen(gross, false);
        assert_ne!(a[0].1, b[0].1, "the fans don't say the same twice");
    }
    /// Fabian 16.12.: the detailed signing announcement carries the fee, the old club and the player's, his old club's
    /// and the assistant's words; the number he picks there is his at once, also outside a transfer window.
    #[test]
    fn neuzugang_details_und_nummer() {
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test"); // roh
        let von = (0..c.world.clubs.len()).find(|&k| k != c.own).unwrap();
        let p = c.world.clubs[von].squad[0];
        c.world.players[p].team = c.own as i32;
        c.world.clubs[c.own].squad.push(p);
        c.feiern.clear();
        c.feier_neuzugang(p, Some(von), 5_000_000.0, None);
        let f = c.feiern.last().unwrap().clone();
        assert_eq!((f.gegner, f.abloese), (Some(von), 5_000_000.0));
        assert!(f.mehr.len() >= 2 && f.mehr.iter().all(|(w, t)| !w.is_empty() && !t.is_empty() && !t.contains("ui.")), "{:?}", f.mehr);
        assert!(f.mehr.iter().any(|(w, _)| *w == c.world.clubs[von].name), "the old club speaks");
        // a swap without money: named, and nobody says that he came for free
        let q = c.squad()[0];
        c.feiern.clear();
        c.feier_neuzugang(p, Some(von), 0.0, Some(q));
        let f = c.feiern.last().unwrap().clone();
        assert!(f.text.contains(&c.world.players[q].name) && f.tausch.as_ref() == Some(&c.world.players[q].name), "{}", f.text);
        let frei: Vec<String> = ["spieler", "exverein"].iter().flat_map(|w| (0..2).map(move |v| format!("ui.feier.stimme.neuzugang.{w}.frei.{v}"))).map(|k| crate::tf!(&k, c.world.players[p].name.clone())).collect(); // roh
        assert!(f.mehr.iter().all(|(_, t)| !frei.contains(t)), "{:?}", f.mehr);
        assert!(["stamm", "kampf", "breite", "zukunft"].contains(&c.neuzugang_rolle(p)));
        // outside a window the profile refuses a new number, the welcome moment does not
        while c.in_window().is_some() { c.world.day += 1; }
        assert!(c.rueckennummer(p, 1).is_err());
        let frei = c.freie_nummern(p);
        let belegt: Vec<u8> = c.squad().into_iter().filter(|&q| q != p).map(|q| c.world.players[q].no).collect();
        assert!(!frei.is_empty() && frei.iter().all(|n| (1..=99).contains(n) && !belegt.contains(n)));
        let n = *frei.last().unwrap();
        assert!(c.nummer_neuzugang(p, n));
        assert_eq!(c.world.players[p].no, n);
        if let Some(&b) = belegt.iter().find(|&&b| b > 0) { assert!(!c.nummer_neuzugang(p, b), "a number another player wears stays his"); }
    }
    /// An own goal carries the side it counts for: report (the decisive goal) and the late goals against.
    #[test]
    fn eigentor_zaehlt_fuer_die_richtige_seite() {
        for (seite_tor, siegt) in [(0u8, true), (1, false)] {
            let mut c = Career::new(crate::world::testwelt(3), 2, "Test");
            while c.today_match().is_none() { c.ultimatum = None; c.end_day().unwrap(); }
            let mut res = c.prepare_match(None);
            let home = res.h == c.own;
            // `seite_tor`: 0 = the own goal counts for us, 1 = for the opponent
            let fuer = if (seite_tor == 0) == home { 0u8 } else { 1 };
            let verein = if (fuer == 0) == home { res.a + res.h - c.own } else { c.own };
            let p = (0..c.world.players.len()).find(|&p| c.world.players[p].team == verein as i32).unwrap();
            let n = c.world.players[p].name.clone();
            res.events = vec![crate::world::MatchEvent { min: 80, side: fuer, kind: 1, pid: p, pid2: None }];
            (res.hg, res.ag, res.pens) = (if fuer == 0 { 1 } else { 0 }, if fuer == 1 { 1 } else { 0 }, None);
            c.inbox.clear();
            c.apply_own_match(res);
            let text = crate::tf!("sb2.entscheidend", format!("{n}{}", crate::inhalt::t("ui.feier.eigentor")), 80);
            assert!(c.inbox.iter().any(|m| m.body.contains(&text)), "the report names the own goal that decided it (we win: {siegt})");
            assert_eq!(c.spieldaten(c.squad()[0]).spaete_gt, if siegt { 0 } else { 1 });
        }
    }
    #[test]
    fn siegerehrung_nach_finale() {
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test");
        let (own, opp) = (c.own, 3);
        let p = c.squad()[0];
        let q = (0..c.world.players.len()).find(|&q| c.world.players[q].team == opp as i32).unwrap();
        let ev = |min, side, kind, pid| crate::world::MatchEvent { min, side, kind, pid, pid2: None };
        // we play away: our goals are side 1; their own goal (kind 1) carries the side it counts for, ours
        let res = crate::world::MatchResult { h: opp, a: own, hg: 1, ag: 2, pens: Some((3, 4)), events: vec![ev(10, 1, 0, p), ev(50, 0, 0, q), ev(70, 1, 0, p), ev(80, 1, 1, q)], ..Default::default() };
        let titel = c.world.titles.len();
        c.world.titles.push(crate::cups::Title { season: c.world.season, comp: c.world.cups[0].name.clone(), club: own });
        c.siegerehrung(0, &res);
        let f = c.feiern.last().unwrap().clone();
        assert_eq!(f.art, "siegerehrung");
        assert!(f.text.contains("2:1") && f.text.contains("4:3"), "{}", f.text);
        let n = c.world.players[p].name.clone();
        assert!(f.stimmen[0].1.starts_with(&format!("{n} 10', 70'")), "{:?}", f.stimmen);
        assert!(f.stimmen[0].1.contains("80'") && f.stimmen[1].1.contains("50'"), "{:?}", f.stimmen);
        // the plain title moment for the same cup stays away
        let vor = c.feiern.len();
        c.titel_gefeiert = titel;
        c.meilensteine_pruefen();
        assert!(!c.feiern[vor..].iter().any(|x| x.art == "titel"));
    }
    #[test]
    fn meilensteine_mit_fortschritt_und_feier() {
        let w = crate::world::testwelt(7);
        let own = w.clubs.iter().position(|c| c.name.contains("Sunderland")).unwrap_or(0);
        let mut c = Career::new(w, own, "Test");
        assert_eq!(liste().len(), 19, "19 Meilensteine");
        c.meilensteine_pruefen();
        let vorher = c.meilensteine.len();
        // a first win: the milestone comes once, with a message and a reward moment
        c.spiele.push(crate::spielgefuehl::SpielZeile { abs: 1, season: 0, wettbewerb: String::new(), gegner: (own + 1) % c.world.clubs.len(), heim: true, tore: 2, gegentore: 0, ..Default::default() });
        c.meilensteine_pruefen();
        assert!(c.meilensteine.iter().any(|m| m.0 == "erster_sieg"));
        assert!(c.meilensteine.len() > vorher);
        assert!(c.feiern.iter().any(|f| f.art == "meilenstein"));
        let n = c.meilensteine.len();
        c.meilensteine_pruefen();
        assert_eq!(c.meilensteine.len(), n, "nie doppelt");
        // a title is celebrated once
        c.world.titles.push(crate::cups::Title { season: 0, comp: "Pokal".into(), club: own });
        c.feiern.clear();
        c.meilensteine_pruefen();
        assert_eq!(c.feiern.iter().filter(|f| f.art == "titel").count(), 1);
        c.meilensteine_pruefen();
        assert_eq!(c.feiern.iter().filter(|f| f.art == "titel").count(), 1);
    }
    /// Fabian 24.11.: player milestones: what was reached before the career stays quiet, a debut and a hat-trick come
    /// with a message, a hat-trick full screen, and a second one in another week counts again.
    #[test]
    fn spieler_meilensteine() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let p = c.squad()[3];
        c.world.players[p].apps = 0;
        c.world.players[p].profil.laufbahn.clear();
        c.spieler_meilensteine();
        assert!(c.spieler_ms.is_some());
        let zaehlen = |c: &Career, p: usize| { let name = c.world.players[p].name.clone(); c.inbox.iter().filter(|m| m.title.contains(&name)).count() };
        c.world.players[p].apps = 1;
        c.spieler_meilensteine();
        assert_eq!(zaehlen(&c, p), 0, "the squad at the start makes no debut (Fabian 29.11.)");
        // a newcomer does
        let q = c.world.clubs[1].squad[0];
        c.world.clubs[1].squad.retain(|&x| x != q);
        c.world.clubs[0].squad.push(q);
        c.world.players[q].team = 0;
        c.world.players[q].apps = 0;
        c.world.players[q].profil.laufbahn.clear();
        c.spieler_meilensteine();
        let n0 = zaehlen(&c, q);
        c.world.players[q].apps = 1;
        c.spieler_meilensteine();
        assert_eq!(zaehlen(&c, q), n0 + 1, "debut");
        c.spieler_meilensteine();
        assert_eq!(zaehlen(&c, q), n0 + 1, "once");
        let name = c.world.players[p].name.clone();
        let zahl = |c: &Career| c.inbox.iter().filter(|m| m.title.contains(&name)).count();
        c.world.noten_woche.push((p, 8.5, 3));
        c.spieler_meilensteine();
        assert!(c.feiern.iter().any(|f| f.spieler == Some(p)), "hat-trick celebrated");
        c.world.noten_woche.clear();
        c.world.day += 10;
        c.spieler_meilensteine();
        c.world.noten_woche.push((p, 8.0, 3));
        let n = zahl(&c);
        c.spieler_meilensteine();
        assert_eq!(zahl(&c), n + 1, "a new week, a new hat-trick");
    }
    /// Fabian 23.12.: "a talent plays" came for a youngster who only stood in the line-up: his matches elsewhere counted.
    #[test]
    fn talent_braucht_minuten_bei_uns() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        let sq = c.squad();
        for &p in &sq { c.world.players[p].age = 25; }
        let (p, q) = (sq[3], sq[4]);
        c.world.players[p].age = 18;
        c.world.players[p].apps = 9; // matches before he came to us
        c.xi = vec![p];
        let da = |c: &mut Career| { c.meilensteine_pruefen(); c.meilensteine.iter().filter(|m| m.0 == "talent").count() };
        assert_eq!(da(&mut c), 0, "only lined up");
        let res = |min: Vec<(usize, u8)>| crate::world::MatchResult { h: 0, a: 1, minutes: min, ..Default::default() };
        c.statistik_buchen(&res(vec![(q, 90)]), "Liga", false, false);
        assert_eq!(da(&mut c), 0, "on the bench all match");
        c.statistik_buchen(&res(vec![(p, 90)]), "Test", false, true);
        assert_eq!(da(&mut c), 0, "a friendly");
        c.world.players[p].ps.jugend_spiele = 5;
        assert_eq!(da(&mut c), 0, "youth matches");
        c.statistik_buchen(&res(vec![(q, 70), (p, 20)]), "Liga", false, false);
        assert_eq!(da(&mut c), 1, "came on");
        c.statistik_buchen(&res(vec![(p, 90)]), "Liga", false, false);
        assert_eq!(da(&mut c), 1, "once");
    }
    /// A newcomer's matches and goals at his old club this season are no debut and no first goal for us.
    #[test]
    fn debuet_erst_mit_einsatz_bei_uns() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.wechsel_pruefen();
        c.spieler_meilensteine();
        let p = c.world.clubs[1].squad[0];
        c.world.clubs[1].squad.retain(|&x| x != p);
        c.world.clubs[0].squad.push(p);
        let pl = &mut c.world.players[p];
        (pl.team, pl.youth, pl.apps, pl.goals) = (0, 0, 12, 4);
        pl.profil.laufbahn.clear();
        let id = pl.id;
        let hat = |c: &Career, ms: &str| c.spieler_ms.iter().flatten().filter(|x| x.0 == id && x.1 == ms).count();
        for _ in 0..2 { // before and after the move is booked
            c.spieler_meilensteine();
            assert_eq!((hat(&c, "debuet"), hat(&c, "erstes_tor")), (0, 0));
            c.world.wechsel_pruefen();
        }
        c.statistik_buchen(&crate::world::MatchResult { h: 0, a: 1, minutes: vec![(p, 15)], ..Default::default() }, "Liga", false, false);
        c.world.players[p].apps += 1;
        c.spieler_meilensteine();
        c.spieler_meilensteine();
        assert_eq!((hat(&c, "debuet"), hat(&c, "erstes_tor")), (1, 0));
    }
    /// Fabian 23.12.: a winter signing with goals at his old club plays a 0:0: a debut, but no first goal and no mark, not
    /// that evening and not after the season's end, when the season goes into his career stations.
    #[test]
    fn wintertransfer_kein_erstes_tor_nach_0_0() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.wechsel_pruefen();
        c.spieler_meilensteine();
        let p = c.world.clubs[1].squad[0];
        c.world.clubs[1].squad.retain(|&x| x != p);
        c.world.clubs[0].squad.push(p);
        let pl = &mut c.world.players[p];
        (pl.team, pl.youth, pl.age, pl.contract_end, pl.apps, pl.goals) = (0, 0, 24, 4, 60, 26);
        pl.profil.laufbahn.clear();
        let id = pl.id;
        let hat = |c: &Career| ["debuet", "erstes_tor", "tore25", "spiele50"].map(|ms| c.spieler_ms.iter().flatten().filter(|x| x.0 == id && x.1 == ms).count());
        // bought on the match day: the move is not booked yet
        c.statistik_buchen(&crate::world::MatchResult { h: 0, a: 1, minutes: vec![(p, 90)], ..Default::default() }, "Liga", false, false); // roh
        c.world.players[p].apps += 1;
        c.spieler_meilensteine();
        assert_eq!(hat(&c), [1, 0, 0, 0], "after the 0:0");
        assert_eq!(c.vereinstore(p, &c.club().name.clone()), 0, "the club record counts goals for us");
        c.world.wechsel_pruefen();
        c.world.day = crate::date::SEASON_DAYS - 1;
        c.end_day().unwrap();
        assert_eq!((c.world.season, c.world.players[p].team), (1, 0));
        c.spieler_meilensteine();
        assert_eq!(hat(&c), [1, 0, 0, 0], "in the new season");
        let st: Vec<_> = c.world.players[p].profil.laufbahn.iter().map(|x| (x.1.clone(), x.2, x.3)).collect();
        assert_eq!(st, [(c.world.clubs[1].name.clone(), 60, 26), (c.world.clubs[0].name.clone(), 1, 0)]);
    }
    /// A save of the old count: a signing with six goals elsewhere, a 0:0 or a goal for us, the false marks and their message.
    fn alter_stand_mit_zugang(tore: u8) -> (Career, usize, usize) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.world.wechsel_pruefen();
        c.spieler_meilensteine();
        let neu: Vec<usize> = c.world.clubs[1].squad.iter().copied().filter(|&p| c.world.players[p].youth == 0).take(2).collect();
        c.world.day += 1;
        for (&p, goals) in neu.iter().zip([6, 0]) {
            c.world.clubs[1].squad.retain(|&x| x != p);
            c.world.clubs[0].squad.push(p);
            let pl = &mut c.world.players[p];
            (pl.team, pl.apps, pl.goals, pl.id) = (0, 20, goals, pl.id + 10_000_000); // ids without real careers
            pl.profil.laufbahn.clear();
        }
        c.world.wechsel_pruefen();
        c.world.day += 1;
        let ev: Vec<_> = (0..tore).map(|k| crate::world::MatchEvent { min: 10 + k, side: 0, kind: 0, pid: neu[0], pid2: None }).collect();
        let res = crate::world::MatchResult { h: 0, a: 1, hg: tore, minutes: neu.iter().map(|&p| (p, 90)).collect(), ratings: neu.iter().map(|&p| (p, 6.5)).collect(), events: ev.clone(), ..Default::default() };
        c.statistik_buchen(&res, "Liga", false, false); // roh
        c.world.berichte.push(crate::world::Spielbericht { season: 0, day: c.world.day, h: 0, a: 1, hg: tore, ev, noten: res.ratings.clone(), ..Default::default() });
        for &p in &neu { c.world.players[p].apps += 1; }
        c.world.players[neu[0]].goals += tore as u16;
        c.world.day += 1;
        c.spieler_meilensteine();
        if tore == 0 {
            // what the old count added
            let (id, name, abs) = (c.world.players[neu[0]].id, c.world.players[neu[0]].name.clone(), c.abs());
            c.spieler_ms.as_mut().unwrap().push((id, "erstes_tor".into(), abs));
            c.msg(0, "Co", &crate::tf!("ui.sms.erstes_tor.titel", name.clone()), &name, Action::Report { pid: neu[0] });
            c.meldung_art(crate::pages::Art::Meilenstein, vec![neu[0]]);
            c.msg_sammeln("erstes_tor", Some(neu[0]), &name);
        }
        (c, neu[0], neu[1])
    }
    fn hat_ms(c: &Career, p: usize, ms: &str) -> (usize, usize) {
        let id = c.world.players[p].id;
        (c.spieler_ms.iter().flatten().filter(|x| x.0 == id && x.1 == ms).count(), c.inbox.iter().filter(|m| m.sammel.as_ref().is_some_and(|s| s.art == ms && s.spieler().contains(&p))).count())
    }
    /// Through a file, as a save is loaded.
    fn neu_geladen(c: &Career) -> Career {
        let f = std::env::temp_dir().join(format!("calciom-ms-{}-{:?}.json", std::process::id(), std::thread::current().id())); // roh
        std::fs::write(&f, serde_json::to_string(c).unwrap()).unwrap();
        let c = crate::game::load(&f).unwrap();
        std::fs::remove_file(&f).unwrap();
        c
    }
    #[test]
    fn falsches_erstes_tor_geht_beim_laden() {
        let (c, p, q) = alter_stand_mit_zugang(0);
        assert_eq!(hat_ms(&c, p, "erstes_tor"), (1, 1));
        let mut c = neu_geladen(&c);
        assert_eq!((hat_ms(&c, p, "erstes_tor"), hat_ms(&c, p, "debuet"), hat_ms(&c, q, "debuet")), ((0, 0), (1, 1), (1, 1)));
        let (n, ms) = (c.inbox.len(), c.spieler_ms.clone());
        c = neu_geladen(&c);
        assert_eq!((c.inbox.len(), &c.spieler_ms), (n, &ms), "a second load changes nothing");
        c.spieler_meilensteine();
        assert_eq!(hat_ms(&c, p, "erstes_tor"), (0, 0));
        // his real first goal, once; the card shows the match day, the message comes the morning after
        let ev = vec![crate::world::MatchEvent { min: 50, side: 0, kind: 0, pid: p, pid2: None }];
        let spieltag = c.abs();
        c.statistik_buchen(&crate::world::MatchResult { h: 0, a: 2, hg: 1, minutes: vec![(p, 90)], events: ev, ..Default::default() }, "Liga", false, false); // roh
        c.world.day += 1;
        for _ in 0..2 { c.spieler_meilensteine(); }
        assert_eq!(hat_ms(&c, p, "erstes_tor"), (1, 1));
        let m = c.inbox.iter().find(|m| m.sammel.as_ref().is_some_and(|s| s.art == "erstes_tor")).unwrap();
        assert_eq!((m.spieltag, abs_day(m.season, m.day)), (Some(spieltag), spieltag + 1));
        c.falsche_meilensteine_zuruecknehmen();
        assert_eq!(hat_ms(&c, p, "erstes_tor").0, 1);
    }
    #[test]
    fn echtes_und_unklares_erstes_tor_bleibt() {
        let (mut c, p, _) = alter_stand_mit_zugang(1);
        c.falsche_meilensteine_zuruecknehmen();
        assert_eq!(hat_ms(&c, p, "erstes_tor"), (1, 1), "a real goal");
        let unklar: [(&str, fn(&mut Career, usize)); 6] = [
            ("no report", |c, _| c.world.berichte.clear()),
            ("a goal nobody is known for", |c, _| c.spiele.last_mut().unwrap().tore = 1),
            ("no figures", |c, _| c.spieler_saison.clear()),
            ("a finished season", |c, _| { c.world.season += 1; }),
            ("no move known", |c, _| c.world.wechsel.clear()),
            ("a coach who came later", |c, _| c.mgr_since = c.abs()),
        ];
        for (was, stoeren) in unklar {
            let (mut c, p, _) = alter_stand_mit_zugang(0);
            stoeren(&mut c, p);
            c.falsche_meilensteine_zuruecknehmen();
            assert_eq!(hat_ms(&c, p, "erstes_tor"), (1, 1), "{was}");
        }
    }
    /// The card's date: the match day where a match is behind it, the day of the message otherwise (and in old saves).
    #[test]
    fn karte_zeigt_den_spieltag() {
        let (mut c, _, _) = alter_stand_mit_zugang(1);
        let gestern = c.abs() - 1;
        assert_eq!(["spiele", "tore", "siege", "laenderspiele", "lizenz", "saisons"].map(|z| c.ms_spieltag(z)), [Some(gestern), Some(gestern), Some(gestern), Some(gestern), None, None]);
        let datum = |c: &Career, m: &Msg| format!("{:?}", crate::pages::bausteine(c, m));
        let mut m = c.inbox.iter().find(|m| m.sammel.as_ref().is_some_and(|s| s.art == "erstes_tor")).unwrap().clone();
        assert!(datum(&c, &m).contains(&crate::date::long(0, gestern)));
        m.spieltag = None;
        assert!(datum(&c, &m).contains(&crate::date::long(0, gestern + 1)));
        c.world.day += 1;
        assert_eq!(c.ms_spieltag("spiele"), None, "no match yesterday");
    }
    /// Fabian 23.12.: what the start brings along (licence of the chosen background, titles of the club) is no milestone.
    #[test]
    fn startwerte_sind_keine_meilensteine() {
        let w = crate::world::testwelt(7);
        let stark = (0..w.clubs.len()).max_by(|&a, &b| w.clubs[a].rep.total_cmp(&w.clubs[b].rep)).unwrap();
        for vorwissen in 0..5 {
            let mut c = Career::new(w.clone(), stark, "Test"); // roh
            c.trainer_uebernehmen(crate::trainerprofil::Trainerprofil { vorwissen, karriere: 4, ..Default::default() });
            c.world.titles.push(crate::cups::Title { season: 0, comp: "Supercup".into(), club: stark });
            let titel = c.world.titles.len();
            c.end_day().unwrap();
            assert!(!c.meilensteine.iter().any(|m| liste().iter().any(|l| l.0 == m.0)), "{vorwissen}: {:?}", c.meilensteine);
            assert_eq!(c.world.titles.len(), titel);
            assert!(!c.feiern.iter().any(|f| f.art == "titel" || f.art == "lizenz"));
            // more reputation later: a professional coach had the top licence from the start, the others earn it
            c.mensch.titel = 4;
            c.history = vec![String::new(); 3];
            c.lizenz_pruefen();
            c.meilensteine_pruefen();
            c.meilensteine_pruefen();
            assert_eq!(c.lizenz(), "pro");
            assert_eq!(c.meilensteine.iter().filter(|m| m.0 == "profi_lizenz").count(), (vorwissen < 4) as usize, "{vorwissen}");
            assert!(!c.meilensteine.iter().any(|m| m.0 == "erste_saison"), "a line in the history is no season");
        }
    }
    /// A new club's older titles and its squad's matches are not ours; the own titles come along.
    #[test]
    fn vereinswechsel_bringt_keine_fremden_titel() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.meilensteine_pruefen();
        let t = |club| crate::cups::Title { season: 0, comp: "Pokal".into(), club };
        for _ in 0..3 { c.world.titles.push(t(1)); }
        for p in c.world.clubs[1].squad.clone() { c.world.players[p].apps = 5; }
        c.switch_club(1, 1000.0);
        c.feiern.clear();
        c.meilensteine_pruefen();
        assert!(!c.meilensteine.iter().any(|m| m.0.contains("titel")));
        assert!(!c.feiern.iter().any(|f| f.art == "titel"));
        assert!(!c.spieler_ms.iter().flatten().any(|x| x.1 == "debuet" && c.inbox.iter().any(|m| m.title == crate::tf!("ui.sms.debuet.titel", c.world.players.iter().find(|p| p.id == x.0).unwrap().name))));
        c.world.titles.push(t(1));
        c.meilensteine_pruefen();
        assert_eq!(c.meilensteine.iter().filter(|m| m.0 == "erster_titel").count(), 1);
        assert_eq!(c.feiern.iter().filter(|f| f.art == "titel").count(), 1);
        c.switch_club(2, 1000.0);
        assert_eq!(c.meilenstein_stand("titel"), 1.0, "his title stays his");
    }
    /// Fabian 23.12.: a friendly won in pre-season is no "first win"; the first competitive one is, once.
    #[test]
    fn testspiele_zaehlen_nicht() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.meilensteine_pruefen();
        let p = c.squad()[0];
        let sieg = crate::world::MatchResult { h: 0, a: 1, hg: 5, ag: 0, minutes: vec![(p, 90)], ..Default::default() };
        let erster = |c: &mut Career| { c.meilensteine_pruefen(); c.meilensteine.iter().filter(|m| m.0 == "erster_sieg").count() };
        let kinds = ["siege", "spiele", "serie", "zu_null", "kantersiege", "derbysiege", "tore"];
        c.statistik_buchen(&sieg, "Testspiele", true, true);
        assert_eq!(erster(&mut c), 0);
        for z in kinds { assert_eq!(c.meilenstein_stand(z), 0.0, "{z}"); }
        c.statistik_buchen(&sieg, "Liga", true, false);
        assert_eq!((erster(&mut c), erster(&mut c)), (1, 1));
        for z in kinds { assert_eq!(c.meilenstein_stand(z), if z == "tore" { 5.0 } else { 1.0 }, "{z}"); }
        // given before friendlies stopped counting: it stays and does not come again
        c.spiele.retain(|x| x.freundschaft);
        assert_eq!(erster(&mut c), 1);
        c.statistik_buchen(&sieg, "Liga", false, false);
        assert_eq!(erster(&mut c), 1);
    }
    /// A save from before the start values were kept: its titles stay won, today's licence sets off no milestone.
    #[test]
    fn alter_stand_ohne_startwerte() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test"); // roh
        c.spieler_ms = Some(vec![]);
        c.world.titles.push(crate::cups::Title { season: 0, comp: "Pokal".into(), club: 0 });
        (c.trainerprofil.vorwissen, c.trainerprofil.karriere, c.mensch.titel) = (3, 4, 4);
        c.history = vec![String::new(); 3];
        let mut v = serde_json::to_value(&c).unwrap();
        v.as_object_mut().unwrap().remove("ms_start");
        let mut c: Career = serde_json::from_value(v).unwrap();
        assert_eq!((c.lizenz(), c.ms_start), ("pro", None));
        c.meilensteine_pruefen();
        assert!(!c.meilensteine.iter().any(|m| m.0 == "profi_lizenz"));
        assert!(c.meilensteine.iter().any(|m| m.0 == "erster_titel"));
    }
}
