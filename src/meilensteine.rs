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
}

/// (id, kind of count, target) of the milestones, from meilensteine.toml.
pub fn liste() -> Vec<(String, String, f32)> {
    crate::mensch::arr("meilensteine", "meilenstein").iter().filter_map(|m| Some((m["id"].as_str()?.to_string(), m["zaehlt"].as_str()?.to_string(), m["ziel"].as_f64()? as f32))).collect()
}

impl Career {
    /// The current count of a milestone kind: wins, matches, longest unbeaten run, clean sheets (own matches), titles,
    /// seasons as a coach, own players up to 19 with a first-team match, licence level (0 c … 3 pro).
    pub fn meilenstein_stand(&self, zaehlt: &str) -> f32 {
        let sp = &self.spiele;
        match zaehlt {
            "siege" => sp.iter().filter(|x| x.tore > x.gegentore).count() as f32,
            "spiele" => sp.len() as f32,
            "serie" => { let (mut n, mut best) = (0, 0); for x in sp { if x.tore >= x.gegentore { n += 1; best = best.max(n); } else { n = 0; } } best as f32 }
            "zu_null" => sp.iter().filter(|x| x.gegentore == 0).count() as f32,
            "titel" => self.world.titles.iter().filter(|x| x.club == self.own).count() as f32,
            "saisons" => (self.abs().saturating_sub(self.mgr_since) / crate::date::SEASON_DAYS) as f32 + self.history.len() as f32,
            "talente" => self.squad().iter().filter(|&&p| self.world.players[p].age <= 19 && self.world.players[p].apps > 0).count() as f32,
            "lizenz" => crate::mensch::LIZENZEN.iter().position(|s| *s == self.lizenz()).unwrap_or(0) as f32,
            "kantersiege" => sp.iter().filter(|x| x.tore >= x.gegentore + 4).count() as f32,
            "derbysiege" => sp.iter().filter(|x| x.derby && x.tore > x.gegentore).count() as f32,
            "europa" => sp.iter().filter(|x| self.world.cups.iter().any(|c| (1..=3).contains(&c.kind) && c.name == x.wettbewerb)).count() as f32,
            "europa_siege" => sp.iter().filter(|x| x.tore > x.gegentore && self.world.cups.iter().any(|c| (1..=3).contains(&c.kind) && c.name == x.wettbewerb)).count() as f32,
            "tore" => sp.iter().map(|x| x.tore as f32).sum(),
            _ => 0.0,
        }
    }

    /// After every day: newly reached milestones are kept with their day, announced in the inbox and celebrated;
    /// a new own title is celebrated too.
    pub fn meilensteine_pruefen(&mut self) {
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
                let derby = crate::game::is_derby(&own_n, &opp_n);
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
                self.feiern.push(Feier { art: crate::id("titel").into(), titel: x.comp.clone(), text: crate::tf!("ui.feier.titel_text", self.club().name, x.comp, crate::date::season_label(x.season)), spieler: None, club: Some(own), stimmen: vec![], ..Default::default() });
            }
            self.titel_gefeiert = titel_jetzt;
        }
    }

    /// A player's count for a player milestone at the club: games and goals for the club (finished seasons in his
    /// career list plus this season), caps, a hat-trick this week.
    pub fn spieler_stand(&self, p: usize, zaehlt: &str) -> u32 {
        let pl = &self.world.players[p];
        let club = &self.club().name;
        let frueher = |i: usize| pl.profil.laufbahn.iter().filter(|x| &x.1 == club).map(|x| if i == 0 { x.2 as u32 } else { x.3 as u32 }).sum::<u32>();
        match zaehlt {
            "spiele" => frueher(0) + pl.apps as u32,
            "tore" => frueher(1) + pl.goals as u32,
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
    /// `von`: the club he leaves (None: he was without a club).
    pub fn feier_neuzugang(&mut self, p: usize, von: Option<usize>, abloese: f64) {
        let von_name = von.map_or_else(|| crate::inhalt::t("ui.wort.vereinslos").to_string(), |k| self.world.clubs[k].name.clone());
        let pl = &self.world.players[p];
        let text = crate::tf!("ui.feier.neuzugang_text", pl.name, von_name, crate::world::money(abloese), crate::world::pos_de(&pl.pos), pl.no);
        let titel = crate::tf!("ui.feier.neuzugang", pl.name);
        let own = self.own;
        let stimmen = self.feier_stimmen(p, false);
        let mehr = self.neuzugang_stimmen(p, von, abloese);
        self.feier_sammeln("f_neuzugang", Feier { art: crate::id("neuzugang").into(), titel, text, spieler: Some(p), club: Some(own), stimmen, gegner: von, abloese, mehr, ..Default::default() });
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
    pub fn neuzugang_stimmen(&mut self, p: usize, von: Option<usize>, abloese: f64) -> Vec<(String, String)> {
        let (n, alter) = (self.world.players[p].name.clone(), self.world.players[p].age);
        // a star signing as in `complete`: the fee is a real share of the club's turnover
        let gross = abloese / self.umsatz_prognose().max(1.0) >= 0.04;
        let spieler = if abloese <= 0.0 { "frei" } else if gross { "star" } else if alter <= 21 { "jung" } else if alter >= 31 { "alt" } else { "normal" }; // roh
        let z = |c: &mut Career, wer: String, k: String| { let v = c.variante(&format!("neuzugang_{k}"), 2, &n); (wer, crate::tf!(&format!("ui.feier.stimme.neuzugang.{k}.{v}"), n.clone())) };
        let mut out = vec![z(self, n.clone(), format!("spieler.{spieler}"))];
        if let Some(k) = von {
            let art = if abloese <= 0.0 { "frei" } else if gross { "star" } else { "normal" }; // roh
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
        let ersatz = self.squad().into_iter().filter(|&q| q != p && !self.xi.contains(&q) && self.world.verfuegbar(q) && crate::world::part_of(&self.world.players[q].pos) == teil)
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
        c.feier_neuzugang(p, Some(von), 5_000_000.0);
        let f = c.feiern.last().unwrap().clone();
        assert_eq!((f.gegner, f.abloese), (Some(von), 5_000_000.0));
        assert!(f.mehr.len() >= 2 && f.mehr.iter().all(|(w, t)| !w.is_empty() && !t.is_empty() && !t.contains("ui.")), "{:?}", f.mehr);
        assert!(f.mehr.iter().any(|(w, _)| *w == c.world.clubs[von].name), "the old club speaks");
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
}
