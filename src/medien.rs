//! Paket 3k and 3l: fans (Mechanik-Übergabe §14) and media, press conferences, journalists, public promises,
//! rumours and denials (§15, medien.toml). Numbers from assets/regeln, texts from assets/texte/presse.json.
use crate::game::*;
use crate::mensch::{arr, zufall};
use crate::regeln::f;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

fn presse() -> &'static serde_json::Value { crate::inhalt::eigen("presse") }
pub const TOENE: [&str; 7] = [crate::id("ehrlich"), crate::id("kaempferisch"), crate::id("ausweichend"), crate::id("lob"), crate::id("kritik"), crate::id("diplomatisch"), crate::id("kontern")];
pub const STILE: [&str; 4] = [crate::id("sachlich"), crate::id("boulevard"), crate::id("wohlwollend"), crate::id("kritisch")];
const JOURNALISTEN: [&str; 10] = ["Katrin Albers", "Mehmet Kaya", "Sophie Brandl", "Jan Wiegand", "Lena Hofer", "Tobias Rehm", "Clara Neumann", "Marco Salis", "Ines Vogt", "Rafael Duarte"]; // roh

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Medien {
    /// Journalists: (name, style index, attitude to the coach).
    pub journalisten: Vec<(String, u8, f32)>,
    /// The paper or outlet each journalist writes for (medienpool.json, from the own country), same order.
    pub blaetter: Vec<String>,
    /// What was asked about when, press conferences and interviews together: topic or "topic:player" → abs day.
    pub themen: Vec<(String, u32)>,
    /// The variants used last (key → index), so a question, an answer or a rumour does not come twice in a row.
    pub zuletzt: Vec<(String, usize)>,
    /// What the last answer brought (the journalist's reaction, the needles it moved, what it did to a player): shown
    /// on the press card after the click, on the day it was given.
    #[serde(skip)]
    pub letzte_wirkung: String,
    #[serde(skip)]
    pub wirkung_tag: u32,
    /// Public promises: (kind nicht_verkaufen | saisonziel, player, since, deadline, state 0 open 1 kept 2 broken).
    pub zusagen: Vec<(String, Option<usize>, u32, u32, u8)>,
    /// Rumours: (player, abs day, real?, denied?).
    pub geruechte: Vec<(usize, u32, bool, bool)>,
    /// The coach's statements at press conferences (abs day, tone, quote, number of own results then), for the weekly paper.
    pub aussagen: Vec<(u32, String, String, usize)>,
    pub fan_transfer: f32,
    pub fan_wirtschaft: f32,
    pub fan_aktion: f32,
    pub aktion_sperre: Vec<(String, u32)>,
    pub protest_stufe: u8,
    /// TV shows and podcasts (Konzept 6b): an open invitation (name, 0 TV / 1 podcast), an accepted appearance (name,
    /// kind, abs day), the one running now (name, effect factor) and the last invitation per kind.
    #[serde(default)]
    pub sendung_angebot: Option<(String, u8)>,
    #[serde(default)]
    pub sendung: Option<(String, u8, u32)>,
    #[serde(default)]
    pub sendung_aktiv: Option<(String, f32)>,
    /// By kind (ART_*); older saves hold only TV and podcast.
    #[serde(default)]
    pub sendung_zuletzt: Vec<u32>,
    /// How far the running interview is.
    #[serde(default)]
    pub sendung_stand: Stand,
}
/// The running interview: its kind, the questions answered, the follow-ups left and the sentence that sticks.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Stand { pub art: u8, pub gestellt: u8, pub nachfragen: u8, pub zitat: String, pub ton: String, pub gewicht: f32 }
/// The kinds of interview (medien.toml [interview.<kind>]): the place in the list is `Stand::art`.
pub const MEDIEN: [&str; 4] = ["tv", "podcast", "zeitung", "radio"]; // roh
/// The journalist of an interview question: nobody of the press room, the show itself asks.
pub const GASTGEBER: u8 = u8::MAX;

/// A quote as it goes into the "%1" of `vorlage`: without its own full stop when a full stop or comma follows the closing mark.
fn zitat_in<'a>(vorlage: &str, zitat: &'a str) -> &'a str {
    let danach = vorlage.split("%1").nth(1).unwrap_or("").trim_start_matches([' ', '\u{a0}', '"', '”', '“', '»']);
    if danach.starts_with(['.', ',']) { zitat.trim_end_matches('.') } else { zitat }
}
impl Career {
    // ------------------------------------------------------------ fans (§14)
    /// Effective fan mood = climate fans + transfer effect + economy mood + fan actions, 0…100.
    pub fn fans_eff(&self) -> f32 { (self.fans + self.me.fan_transfer + self.me.fan_wirtschaft + self.me.fan_aktion).clamp(0.0, 100.0) }
    /// A transfer moves the fans: ±40 · fee / yearly income (buy +, sale −), at most ±15 (vereinswelt.toml [fans]).
    pub fn fans_transfer(&mut self, fee: f64, kauf: bool) {
        let u = self.umsatz_prognose().max(1.0);
        let g = f("vereinswelt", "fans.transfer_wirkung_grenze");
        let d = (f("vereinswelt", "fans.transfer_wirkung_je_anteil") * (fee / u) as f32 * if kauf { 1.0 } else { -1.0 }).clamp(-g, g);
        self.me.fan_transfer = (self.me.fan_transfer + d).clamp(-g, g);
        self.grund("Fans", crate::inhalt::t("ui.medien.transferwirkung"), d, if kauf { crate::inhalt::t("ui.medien.ein_neuzugang_begeistert_die_fans") } else { crate::inhalt::t("ui.medien.ein_verkauf_aergert_die_fans") }); // roh
    }
    /// Monthly: transfer effect decays to 80 %, the economy mood follows its target by 30 % (prices), actions fade.
    pub fn fans_monat(&mut self) {
        self.me.fan_transfer *= f("vereinswelt", "fans.abklingen");
        self.me.fan_aktion *= f("vereinswelt", "fans.abklingen");
        // prices, atmosphere, catering and advertising set the target of the economy mood (wirtschaft.py monatsabschluss)
        let ziel = self.spiel_neutral().stimmung_ziel as f32;
        let alt = self.me.fan_wirtschaft;
        self.me.fan_wirtschaft += f("vereinswelt", "wirtschaft.stimmung_glaettung") * (ziel - alt);
        if (self.me.fan_wirtschaft - alt).abs() > 0.05 { let d = self.me.fan_wirtschaft - alt; self.grund("Fans", crate::inhalt::t("ui.medien.wirtschaftsstimmung"), d, crate::inhalt::t("vw.preis.titel")); } // roh
        let abs = self.abs();
        self.me.aktion_sperre.retain(|x| abs < x.1);
        let st = self.protest_stufe();
        if st > self.me.protest_stufe {
            let cn = self.club().name.clone();
            let w = self.protest_wort(st);
            let vk = self.vkey("ui.medien.die_anhaenger_machen_ihrem_aerger", "");
            self.news(&crate::tf!("ui.medien.bei", w, cn), crate::inhalt::t(&vk));
        }
        self.me.protest_stufe = st;
    }
    /// Fan actions (Fanfest, Familientag, Legendenspiel, Wohltätigkeit, Auswärtsfahrt): cost scaled by club power, fans and media, lock.
    pub fn fanaktionen(&self) -> Vec<(String, String, f64, f32, f32, u32)> {
        presse()["aktionen"].as_array().unwrap().iter().map(|a| (a[0].as_str().unwrap().to_string(), a[1].as_str().unwrap().to_string(), a[2].as_f64().unwrap() * (0.3 + 0.7 * self.kraft()), a[3].as_f64().unwrap() as f32, a[4].as_f64().unwrap() as f32, a[5].as_u64().unwrap() as u32)).collect()
    }
    pub fn fanaktion(&mut self, i: usize) -> Result<(), String> {
        let (id, name, kosten, fans, medien, sperre) = self.fanaktionen()[i].clone();
        let abs = self.abs();
        if let Some(x) = self.me.aktion_sperre.iter().find(|x| x.0 == id) { return Err(crate::tf!("ui.medien.geht_erst_in_tagen_wieder", name, x.1 - abs)); }
        self.book(crate::inhalt::t("ui.medien.fanaktionen"), -kosten);
        self.me.fan_aktion = (self.me.fan_aktion + fans).min(15.0);
        self.grund("Fans", crate::inhalt::t("ui.medien.fanaktion"), fans, &name); // roh
        if medien != 0.0 { self.klima(0.0, medien, 0.0, &name); }
        self.me.aktion_sperre.push((id, abs + sperre));
        Ok(())
    }
    /// Protest value (medien.toml [proteste]): effective fans − 4 per loss in a row from the second − 8 if the board barely trusts the coach.
    pub fn protest_wert(&self) -> f32 {
        let n = self.serie(|x| x == 'N') as f32;
        self.fans_eff() - f("medien", "proteste.abzug_je_niederlage") * (n - 1.0).max(0.0) - if self.mensch.vorstand < 30.0 { f("medien", "proteste.abzug_vertrauen") } else { 0.0 }
    }
    /// 0 calm, 1 murmurs, 2 whistles, 3 banners, 4 stadium protest.
    pub fn protest_stufe(&self) -> u8 {
        let w = self.protest_wert();
        let st = arr("medien", "proteste.stufen");
        (st.iter().filter(|s| w < s[1].as_f64().unwrap() as f32).count()) as u8
    }
    pub fn protest_wort(&self, st: u8) -> &'static str {
        match st { 4 => crate::inhalt::t("ui.medien.stadionprotest"), 3 => crate::inhalt::t("ui.medien.transparente_gegen_die_fuehrung"), 2 => crate::inhalt::t("ui.medien.pfiffe_im_stadion"), 1 => crate::inhalt::t("ui.medien.murren_auf_den_raengen"), _ => crate::inhalt::t("ui.medien.ruhe_auf_den_raengen") }
    }

    // ------------------------------------------------------------ press conference (§15)
    /// Every journalist gets an outlet from the press pool of the own country (medienpool.json), chosen by his
    /// style: factual → serious/tactics, tabloid → tabloid/rumours, friendly → fan culture/insider, critical →
    /// investigative/serious. Fills the gaps of old saves too.
    pub fn blaetter_an(&mut self) {
        // older saves: a real reporter keeps his own outlet; one without a checked outlet gives way to an invented one
        for i in 0..self.me.journalisten.len() {
            let name = self.me.journalisten[i].0.clone();
            if pool_medium(&name).is_none() && pool_eintraege().iter().any(|e| e.0 == name && e.2 == "reporter") {
                let frei = JOURNALISTEN.iter().find(|n| !self.me.journalisten.iter().any(|j| j.0 == **n)).map(|n| n.to_string());
                if let Some(n) = frei { self.me.journalisten[i].0 = n; }
            }
            if let (Some(m), Some(b)) = (pool_medium(&self.me.journalisten[i].0), self.me.blaetter.get_mut(i)) { *b = m; }
        }
        if self.me.blaetter.len() >= self.me.journalisten.len() { return; }
        let land = land_kuerzel(&self.world.leagues[self.league()].land);
        let pool = medienpool();
        let seed = self.club().id.to_string();
        for i in self.me.blaetter.len()..self.me.journalisten.len() {
            // a real reporter writes for his own outlet (Fabian 24.11.: not one drawn by tone)
            if let Some(m) = pool_medium(&self.me.journalisten[i].0) { self.me.blaetter.push(m); continue; }
            let toene: &[&str] = match self.me.journalisten[i].1 { 0 => &["serioes", "taktik"], 1 => &["boulevard", "geruechte"], 2 => &["fankultur", "insider"], _ => &[crate::id("investigativ"), crate::id("serioes")] };
            let mut kand: Vec<&(String, String, String)> = pool.iter().filter(|m| m.1 == land && toene.contains(&m.2.as_str()) && !self.me.blaetter.contains(&m.0)).collect();
            if kand.is_empty() { kand = pool.iter().filter(|m| m.1 == land && !self.me.blaetter.contains(&m.0)).collect(); }
            if kand.is_empty() { kand = pool.iter().filter(|m| m.1 == "INT" && !self.me.blaetter.contains(&m.0)).collect(); }
            let name = if kand.is_empty() { PAPERS[i % PAPERS.len()].to_string() } else { kand[(zufall(&["2026", crate::id("blatt"), &seed, &i.to_string()]) * kand.len() as f32) as usize % kand.len()].0.clone() };
            self.me.blaetter.push(name);
        }
    }
    /// The two beats of journalist `j` (FAECHER): a real reporter by the keywords of his media pool entry, else by
    /// his tone; an invented one by his style, the second beat fixed by his name.
    pub fn faecher(&self, j: usize) -> Vec<&'static str> {
        let Some((name, stil, _)) = self.me.journalisten.get(j) else { return vec![] };
        let mut v: Vec<&'static str> = vec![];
        if let Some(tags) = pool_schlagworte().get(name) {
            for fach in FAECHER { let w = crate::regeln::wert("medien", &format!("journalist.fach_schlagworte.{fach}")); if tags.iter().any(|t| w.as_array().map_or(false, |a| a.iter().any(|x| x.as_str() == Some(t.as_str())))) { v.push(fach); } }
        }
        let erst = match pool_eintraege().iter().find(|e| &e.0 == name).map(|e| e.3.as_str()) {
            Some("geruechte") => "transfers", Some("taktik") => "taktik", Some("insider") | Some("investigativ") => "interna", Some("fankultur") => crate::id("spieler"),
            _ => match stil { 0 => "taktik", 1 => "transfers", 2 => "spieler", _ => crate::id("meinung") },
        };
        if !v.contains(&erst) { v.insert(0, erst); }
        let h = name.bytes().fold(7usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize));
        let rest: Vec<&'static str> = FAECHER.iter().copied().filter(|f| !v.contains(f)).collect();
        if v.len() < 2 && !rest.is_empty() { v.push(rest[h % rest.len()]); }
        v.truncate(2);
        v
    }
    /// The journalists whose beats cover `thema` (medien.toml journalist.fach).
    fn fuer_thema(&self, thema: &str) -> Vec<usize> {
        (0..self.me.journalisten.len()).filter(|&j| self.faecher(j).iter().any(|f| crate::regeln::wert("medien", &format!("journalist.fach.{f}")).as_array().map_or(false, |a| a.iter().any(|x| x.as_str() == Some(thema))))).collect()
    }
    /// The outlet of journalist `j` ("" when unknown).
    pub fn blatt(&self, j: usize) -> String { self.me.blaetter.get(j).cloned().unwrap_or_default() }

    fn journalisten_an(&mut self) {
        if !self.me.journalisten.is_empty() { self.blaetter_an(); return; }
        let seed = self.club().id.to_string();
        let n = f("medien", "journalist.anzahl") as usize;
        // Konzept 1.4 (Fabian 23.11.): the real reporters of the own country first (medienpool.json), the rest invented;
        // their tone sets their style (rumours → boulevard, tactics → serious)
        let land = land_kuerzel(&self.world.leagues[self.league()].land);
        if f("medien", "journalist.echte_personen") > 0.0 {
            for (name, _, typ, ton) in pool_eintraege().iter().filter(|e| e.1 == land && e.2 == "reporter" && pool_medium(&e.0).is_some()).take(n / 2) {
                let _ = typ;
                let stil = match ton.as_str() { "geruechte" | "boulevard" => 1, "fankultur" | "insider" => 2, "investigativ" => 3, _ => 0 };
                self.me.journalisten.push((name.clone(), stil, 0.0));
            }
        }
        for i in self.me.journalisten.len()..n {
            let k = (zufall(&["2026", crate::id("journalist"), &seed, &i.to_string()]) * JOURNALISTEN.len() as f32) as usize % JOURNALISTEN.len();
            let name = JOURNALISTEN[(k + i) % JOURNALISTEN.len()].to_string();
            self.me.journalisten.push((name, (i % 4) as u8, 0.0));
        }
        self.blaetter_an();
    }
    /// The last own match: opponent, own goals, goals against, day. From the fixtures of the season (a live start has
    /// real results there, but no match played in CalcioM), else the last match in memory.
    fn letztes_spiel(&self) -> Option<(usize, u8, u8, u32)> {
        let aus = |h: usize, a: usize, hg: i32, ag: i32, tag: u32| if h == self.own { (a, hg as u8, ag as u8, tag) } else { (h, ag as u8, hg as u8, tag) };
        self.own_fixtures().iter().rev().map(|x| x.1).find(|f| f.hg >= 0 && f.day <= self.world.day).map(|f| aus(f.h, f.a, f.hg as i32, f.ag as i32, abs_day(self.world.season, f.day)))
            .or_else(|| self.last_result.as_ref().filter(|r| r.h == self.own || r.a == self.own).map(|r| aus(r.h, r.a, r.hg as i32, r.ag as i32, 0)))
    }
    /// Is the match a topic is about a cup match: the next one before a match ("standard"), else the last one?
    pub fn um_pokal(&self, thema: &str) -> bool {
        let v = self.own_fixtures();
        let spiel = if thema == crate::id("standard") { v.iter().find(|x| x.1.hg < 0) } else { v.iter().rev().find(|x| x.1.hg >= 0 && x.1.day <= self.world.day) };
        spiel.is_some_and(|x| matches!(x.0, Wo::Pokal(_)))
    }
    /// S, U or N of the own competitive matches, oldest first; without one in CalcioM yet from the fixtures played.
    fn verlauf(&self) -> Vec<char> {
        let eigene = self.ergebnisse();
        if !eigene.is_empty() { return eigene; }
        self.own_fixtures().iter().filter(|x| !matches!(x.0, Wo::Pokal(k) if self.world.cups[k].kind == 6)).map(|x| x.1).filter(|f| f.hg >= 0).map(|f| { let (g, k) = if f.h == self.own { (f.hg, f.ag) } else { (f.ag, f.hg) }; if g > k { 'S' } else if g < k { 'N' } else { 'U' } }).collect()
    }
    /// May the topic come (again)? Not within its pause (konferenz.pause_tage), unless something new has happened since
    /// (`anlass`, abs day); two players of the same topic keep a distance (konferenz.abstand_tage).
    fn thema_frei(&self, thema: &str, p: Option<usize>, anlass: u32) -> bool {
        let abs = self.abs();
        let k = |name: &str, sonst: f32| crate::regeln::f_oder("medien", &format!("konferenz.{name}.{thema}"), sonst) as u32;
        // the bare topic of a player: saves from before 23.12. did not note whom the question was about
        let zuletzt = self.me.themen.iter().filter(|y| y.0 == thema_key(thema, p) || y.0 == thema).map(|y| y.1).max();
        if zuletzt.is_some_and(|z| anlass <= z && abs < z + k("pause_tage", f("medien", "konferenz.wiederholung_tage"))) { return false; }
        let gruppe = format!("{thema}:");
        p.is_none() || !self.me.themen.iter().any(|y| y.0.starts_with(&gruppe) && abs < y.1 + k("abstand_tage", 0.0))
    }
    fn thema_merken(&mut self, thema: &str, p: Option<usize>) {
        let (abs, key) = (self.abs(), thema_key(thema, p));
        self.me.themen.retain(|x| x.0 != key && abs < x.1 + 2 * crate::date::SEASON_DAYS);
        self.me.themen.push((key, abs));
    }
    /// The best own player `wer` picks out about whom `thema` may be asked.
    fn thema_spieler(&self, thema: &str, wer: impl Fn(&crate::world::Player) -> Option<u32>) -> Option<(String, Option<usize>)> {
        self.squad().into_iter().filter(|&p| wer(&self.world.players[p]).is_some_and(|anlass| self.thema_frei(thema, Some(p), anlass)))
            .max_by(|&a, &b| self.world.players[a].ovr.partial_cmp(&self.world.players[b].ovr).unwrap()).map(|p| (thema.to_string(), Some(p)))
    }
    /// The standing topics of the press that fit now (medien.toml [toene] keys): only what may be asked again. A
    /// conference with little to ask is short, it does not repeat itself (Fabian 23.12.).
    fn themen_lage(&self) -> Vec<(String, Option<usize>)> {
        let mut t: Vec<(String, Option<usize>)> = vec![];
        let abs = self.abs();
        let res = self.verlauf();
        let mut allgemein = |thema: &str, gilt: bool| if gilt && self.thema_frei(thema, None, 0) { t.push((thema.into(), None)); };
        allgemein("serie_gut", res.iter().rev().take_while(|&&x| x == 'S').count() >= 3);
        allgemein("serie_schlecht", res.iter().rev().take_while(|&&x| x != 'S').count() >= 3);
        allgemein(crate::id("vorstand"), self.mensch.vorstand < 45.0);
        // the first goal of a new signing in the last match: something new to ask about him
        let tore: Vec<usize> = self.last_result.as_ref().map(|r| r.events.iter().filter(|e| e.kind == 0).map(|e| e.pid).collect()).unwrap_or_default();
        t.extend(self.squad().into_iter().find(|&p| tore.contains(&p) && self.world.players[p].joined > 0 && abs < self.world.players[p].joined + 120 && self.thema_frei("neuzugang_tor", Some(p), 0)).map(|p| ("neuzugang_tor".to_string(), Some(p))));
        // the rumour about one of ours: asked about once in a while, not at every conference (Fabian 23.11.)
        // (only one with an offer behind it, and none from before he came: that was our own offer for him, Fabian 23.12.)
        if let Some(&(p, tag, _, dementi)) = self.me.geruechte.iter().rev().find(|g| g.2 && self.seit_ankunft(g.0, g.1) && !self.interessenten(g.0).is_empty()) {
            if self.thema_frei(crate::id("geruecht"), Some(p), if dementi { 0 } else { tag }) {
                t.push((crate::id("geruecht").into(), Some(p)));
                if self.thema_frei("zusage_spieler", Some(p), 0) && !self.me.zusagen.iter().any(|z| z.0 == "nicht_verkaufen" && z.1 == Some(p) && z.4 == 0) { t.push(("zusage_spieler".into(), Some(p))); }
            }
        }
        t.extend(self.thema_spieler(crate::id("ausfall"), |pl| (pl.inj >= 14 && pl.ps.rolle <= 3).then_some(0)));
        t.extend(self.thema_spieler(crate::id("neuzugang"), |pl| (pl.joined > 0 && abs < pl.joined + 30).then_some(pl.joined)));
        if !self.me.zusagen.iter().any(|z| z.0 == crate::id("saisonziel") && z.4 == 0) && self.world.day < 151 && self.thema_frei("zusage_ziel", None, 0) { t.push(("zusage_ziel".into(), None)); }
        t
    }
    /// May the press ask whether our player `p` leaves? Not on loan (not ours to sell), not soon after he came.
    fn abwerbbar(&self, p: usize) -> bool {
        let pl = &self.world.players[p];
        pl.team == self.own as i32 && pl.leihe.is_none() && (pl.joined == 0 || self.abs() >= pl.joined + f("medien", "konferenz.abwerben_ab_tage") as u32)
    }
    /// Was that day after he came to us (`joined` 0: here from the start)?
    fn seit_ankunft(&self, p: usize, tag: u32) -> bool { let j = self.world.players[p].joined; j == 0 || tag > j }
    /// The clubs that made us an offer for our player `p` lately, the newest first; empty while nobody may ask about it.
    fn interessenten(&self, p: usize) -> Vec<usize> {
        let mut v = vec![];
        if !self.abwerbbar(p) { return v; }
        let (abs, dauer) = (self.abs(), f("medien", "konferenz.interesse_tage") as u32);
        for m in &self.inbox {
            let Action::TransferOffer { pid, club, .. } = m.action else { continue };
            let tag = abs_day(m.season, m.day);
            if pid == p && self.seit_ankunft(p, tag) && abs < tag + dauer && !v.contains(&club) { v.push(club); }
        }
        v
    }
    /// The topics of a press conference: the match first, then what else is going on.
    fn themen_jetzt(&self, post: bool) -> Vec<(String, Option<usize>)> {
        let mut t: Vec<(String, Option<usize>)> = vec![];
        if post {
            if let Some(last) = self.results.last().and_then(|r| r.chars().next()) { t.push((match last { 'S' => "sieg", 'N' => "niederlage", _ => crate::id("remis") }.into(), None)); }
            if let Some(b) = self.last_result.as_ref().and_then(|r| r.ratings.iter().filter(|x| self.world.players[x.0].team == self.own as i32).max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())) {
                if b.1 >= 7.75 && self.thema_frei(crate::id("star"), Some(b.0), 0) { t.push((crate::id("star").into(), Some(b.0))); }
            }
        }
        if t.is_empty() { t.push((crate::id("standard").into(), None)); }
        t.extend(self.themen_lage());
        t
    }
    /// Everything an interview can be about now, by topic: the press topics and those only interviews have.
    fn themen_interview(&self) -> Vec<(String, Option<usize>)> {
        let mut t = self.themen_lage();
        let abs = self.abs();
        let mut allgemein = |thema: &str, gilt: bool, anlass: u32| if gilt && self.thema_frei(thema, None, anlass) { t.push((thema.into(), None)); };
        let zuletzt = self.letztes_spiel();
        allgemein("letztes_spiel", zuletzt.is_some_and(|x| x.3 > 0 && abs <= x.3 + 14), zuletzt.map_or(0, |x| x.3));
        allgemein("naechstes_spiel", self.next_match().is_some_and(|x| x.day <= self.world.day + 14), self.next_match().map_or(0, |x| abs_day(self.world.season, x.day)));
        allgemein(crate::id("tabelle"), self.world.table(self.league()).iter().any(|r| r.club == self.own && r.p >= 4), 0);
        allgemein(crate::id("transferfenster"), self.in_window().is_some(), 0);
        allgemein(crate::id("trainervertrag"), self.mensch.vertrag_bis > abs && self.mensch.vertrag_bis < abs + 270, 0);
        allgemein(crate::id("pokal"), self.pokal_name(false).is_some(), 0);
        allgemein(crate::id("europa"), self.pokal_name(true).is_some(), 0);
        for thema in [crate::id("fans"), crate::id("kabine"), crate::id("philosophie"), crate::id("werdegang"), crate::id("druck")] { allgemein(thema, true, 0); }
        let schnitt = |pl: &crate::world::Player| (pl.last.len() >= 3).then(|| pl.last.iter().rev().take(3).sum::<f32>() / 3.0);
        t.extend(self.thema_spieler(crate::id("topform"), |pl| (schnitt(pl)? >= f("medien", "interview.topform_ab")).then_some(0)));
        t.extend(self.thema_spieler(crate::id("formkrise"), |pl| (schnitt(pl)? <= f("medien", "interview.formkrise_bis")).then_some(0)));
        t.extend(self.thema_spieler(crate::id("jugend"), |pl| (pl.age <= 20 && pl.youth == 0 && pl.apps >= 2).then_some(0)));
        t
    }
    /// The cup (or European competition) in which our next match is already fixed.
    fn pokal_name(&self, europa: bool) -> Option<String> {
        self.own_fixtures().iter().filter(|x| x.1.hg < 0).find_map(|x| match x.0 { Wo::Pokal(k) if if europa { (1..=3).contains(&self.world.cups[k].kind) } else { self.world.cups[k].kind == 0 } => Some(self.world.cups[k].name.clone()), _ => None })
    }
    /// A variant out of `n` like a shuffle bag (Fabian 23.11.: nothing may repeat): never one already used for this
    /// key until all were used; then the bag starts again, but not with the one used last.
    pub fn variante(&mut self, schluessel: &str, n: usize, salz: &str) -> usize { self.variante_aus(schluessel, &(0..n).collect::<Vec<_>>(), salz) }
    /// The same out of the variants `wahl` only (those whose placeholders can be filled now).
    pub(crate) fn variante_aus(&mut self, schluessel: &str, wahl: &[usize], salz: &str) -> usize {
        if wahl.len() <= 1 { return wahl.first().copied().unwrap_or(0); }
        let mut benutzt: Vec<usize> = self.me.zuletzt.iter().filter(|x| x.0 == schluessel).map(|x| x.1).collect();
        let letzte = benutzt.last().copied();
        if wahl.iter().all(|i| benutzt.contains(i)) {
            self.me.zuletzt.retain(|x| x.0 != schluessel || !wahl.contains(&x.1));
            benutzt = letzte.into_iter().collect();
        }
        let frei: Vec<usize> = wahl.iter().copied().filter(|i| !benutzt.contains(i)).collect();
        let i = frei[(zufall(&["variante", schluessel, salz, &self.abs().to_string()]) * frei.len() as f32) as usize % frei.len()]; // roh
        if benutzt.len() == 1 && self.me.zuletzt.iter().all(|x| x.0 != schluessel) { if let Some(l) = letzte { self.me.zuletzt.push((schluessel.to_string(), l)); } }
        self.me.zuletzt.push((schluessel.to_string(), i));
        i
    }
    /// The key of the next variant of `basis` (basis, basis.1, basis.2 …) out of its own shuffle bag.
    pub fn vkey(&mut self, basis: &str, salz: &str) -> String { let i = self.variante(&format!("v:{basis}"), crate::inhalt::varianten(basis), salz); crate::inhalt::variante_key(basis, i) } // roh
    /// The same without the variants `ohne`.
    pub fn vkey_ohne(&mut self, basis: &str, ohne: &[&str], salz: &str) -> String {
        let wahl: Vec<usize> = (0..crate::inhalt::varianten(basis)).filter(|&i| !ohne.contains(&crate::inhalt::variante_key(basis, i).as_str())).collect();
        let i = self.variante_aus(&format!("v:{basis}"), &wahl, salz); // roh
        crate::inhalt::variante_key(basis, i)
    }
    /// One text of `liste` from its bag, filled in; None when none of them fits what has happened so far.
    fn text_aus(&mut self, bag: &str, liste: &[serde_json::Value], thema: &str, p: Option<usize>, salz: &str) -> Option<String> {
        let werte = self.platzhalter_werte(thema, p);
        let liga = NUR_LIGA.iter().find(|x| x.0 == bag && self.um_pokal(thema)).map_or(&[][..], |x| x.1);
        let wahl: Vec<usize> = (0..liste.len()).filter(|&i| !liga.contains(&i) && liste[i].as_str().is_some_and(|s| fuellen(s, &werte).is_some())).collect();
        if wahl.is_empty() { return None; }
        let i = self.variante_aus(bag, &wahl, salz);
        fuellen(liste[i].as_str()?, &werte)
    }
    /// The question with a lead-in; `medium`: an interview (MEDIEN), with its own lead-ins and questions on top.
    fn frage_text(&mut self, thema: &str, p: Option<usize>, medium: Option<&str>, salz: &str) -> Option<String> {
        let liste = |v: &serde_json::Value| v.as_array().cloned().unwrap_or_default();
        let mut fr = liste(&presse()["fragen"][thema]);
        if let Some(m) = medium { fr.extend(liste(&presse()["fragen_medium"][m][thema])); }
        let q = self.text_aus(&format!("frage:{thema}"), &fr, thema, p, salz)?;
        // a lead-in with the real context (score, streak, table, next opponent) in front of most questions, from its
        // own bag, so question and lead-in combine anew each time (Fabian 23.11.: every question completely new)
        let (bag, ein, anteil) = match medium { Some(m) => (m, liste(&presse()["einleitung_medium"][m]), 0.4), None => (thema, liste(&presse()["einleitung"][thema]), 0.9) };
        if zufall(&["einleitung", thema, salz, &self.abs().to_string()]) >= anteil { return Some(q); } // roh
        Some(match self.text_aus(&format!("einleitung:{bag}"), &ein, thema, p, salz) { Some(e) => {
            // the full name once is enough: after the lead-in only the short one
            let pl = p.map(|p| &self.world.players[p]).filter(|x| e.contains(x.name.as_str()));
            format!("{e} {}", pl.map_or(q.clone(), |x| q.replace(&x.name, x.kurz())))
        } None => q })
    }
    /// What {gegner}, {spieler}, {platz}, {ziel} … stand for in a question or an answer; empty: not known now.
    /// {gegner} is the opponent of the last match, before a match ("standard") the next one.
    pub(crate) fn platzhalter_werte(&self, thema: &str, p: Option<usize>) -> Vec<(&'static str, String)> {
        let name = |k: usize| self.world.clubs[k].name.clone();
        let naechster = self.next_match().map(|f| name(if f.h == self.own { f.a } else { f.h })).unwrap_or_default();
        let letztes = self.letztes_spiel();
        let res = self.verlauf();
        let wer = p.map(|p| self.interessenten(p)).unwrap_or_default();
        let interessent = |i: usize| wer.get(i).map(|&k| name(k)).unwrap_or_default();
        // a run is one from two matches on
        let serie = |passt: &dyn Fn(char) -> bool| { let n = res.iter().rev().take_while(|&&x| passt(x)).count(); if n >= 2 { n.to_string() } else { String::new() } };
        vec![
            ("{gegner}", if thema == crate::id("standard") { naechster.clone() } else { letztes.map(|x| name(x.0)).unwrap_or_default() }),
            ("{naechster}", naechster), ("{ergebnis}", letztes.map(|x| format!("{}:{}", x.1, x.2)).unwrap_or_default()),
            ("{spieler}", p.map(|p| self.world.players[p].name.clone()).unwrap_or_default()), ("{verein}", self.club().name.clone()),
            ("{platz}", self.world.platz_gespielt(self.own).map(|p| p.to_string()).unwrap_or_default()), ("{ziel}", self.club().goal_pos.to_string()),
            ("{serie}", serie(&|x| x == 'S')), ("{sieglos}", serie(&|x| x != 'S')), ("{remisserie}", serie(&|x| x == 'U')),
            ("{punkte}", self.world.table(self.league()).iter().find(|x| x.club == self.own).map_or(0, |x| x.pts).to_string()),
            ("{pokal}", self.pokal_name(thema == crate::id("europa")).unwrap_or_default()),
            // clubs with a real offer for him; the second one only when there are several
            ("{interessent}", interessent(0)), ("{interessent2}", interessent(1)),
            ("{zitat}", kurz(&self.me.sendung_stand.zitat, 90)),
        ]
    }
    /// The answers to a topic: one text per tone (medien.toml [toene]), fitting the question (Fabian 22.11.).
    fn antworten(&mut self, thema: &str, p: Option<usize>, salz: &str) -> Vec<(String, u8)> {
        let toene = crate::regeln::wert("medien", &format!("toene.{thema}")).as_array().cloned().unwrap_or_default();
        toene.iter().filter_map(|t| t.as_str()).map(|t| {
            let v = presse()["antworten_thema"][thema][t].as_array().cloned().unwrap_or_default();
            // the generic one only as a fallback
            let text = self.text_aus(&format!("antwort:{thema}:{t}"), &v, thema, p, salz).unwrap_or_else(|| presse()["antworten"][t].as_str().unwrap_or("").to_string());
            (text, TOENE.iter().position(|x| *x == t).unwrap_or(0) as u8)
        }).collect()
    }
    /// A conference of up to 4 questions (konferenz.fragen); answers are the tones of the topic.
    pub fn press_question(&mut self, post: bool) -> PressQ {
        self.journalisten_an();
        // who is fit again and gets injured once more is news again
        let fit: Vec<String> = self.squad().into_iter().filter(|&p| self.world.players[p].inj == 0).map(|p| thema_key(crate::id("ausfall"), Some(p))).collect();
        self.me.themen.retain(|x| !fit.contains(&x.0));
        let themen = self.themen_jetzt(post);
        let n = (f("medien", "konferenz.fragen") as usize).min(themen.len()).max(1);
        let abs = self.abs();
        let mut fragen: Vec<PressQ> = vec![];
        for (k, (thema, p)) in themen.into_iter().take(n).enumerate() {
            let Some(q) = self.frage_text(&thema, p, None, &k.to_string()) else { continue };
            let mut answers = self.antworten(&thema, p, &k.to_string());
            if thema.starts_with(crate::id("zusage")) {
                let z = fuellen(presse()["zusage_antwort"][&thema].as_str().unwrap_or(""), &self.platzhalter_werte(&thema, p)).unwrap_or_default();
                let ton = if thema == "zusage_ziel" { 1 } else { 0 };
                answers.insert(0, (z, ton + 10)); // + 10 marks the answer that gives the public promise
            }
            // the question comes from a journalist whose beat it is (Fabian 24.11.), else from anyone
            let wer = { let v = self.fuer_thema(&thema); if v.is_empty() { (0..self.me.journalisten.len()).collect() } else { v } };
            let j = wer[(zufall(&["2026", crate::id("frage"), &abs.to_string(), &k.to_string()]) * wer.len() as f32) as usize % wer.len().max(1)] as u8;
            self.thema_merken(&thema, p);
            fragen.push(PressQ { q, answers, post, thema, journalist: j, bezug: p, rest: vec![], summe: [0.0; 4] });
        }
        let mut erste = fragen.remove(0);
        erste.rest = fragen;
        erste
    }
    /// The assistant takes the whole conference (Fabian 06.12.: he answered only the first question, the rest stayed
    /// open and "press conference pending" never went away); he never gives a public promise.
    pub fn presse_assistent(&mut self) {
        while let Some(pq) = &self.press { let i = pq.answers.iter().position(|a| a.1 < 10).unwrap_or(0); self.answer_press(Some(i)); }
    }
    /// Answer the current question (None = not attended); after the last one the effects are booked, at most ±6 per target.
    pub fn answer_press(&mut self, choice: Option<usize>) {
        let Some(mut pq) = self.press.take() else { return };
        let Some(i) = choice else {
            // the interview: the empty chair, or cut short; what was said before no longer counts
            if let Some((name, _)) = self.me.sendung_aktiv.take() {
                let da = std::mem::take(&mut self.me.sendung_stand).gestellt > 0;
                let k = |s: &str| f("medien", &format!("konferenz.nicht_erschienen.{s}"));
                self.klima(k(crate::id("fanstimmung")), k(crate::id("medienbild")), k(crate::id("vorstandsvertrauen")), &crate::tf!(if da { "ui.sendung.abbruch" } else { "ui.sendung.gefehlt" }, name.clone()));
                let coach = self.coach.clone();
                self.news_eigen(&crate::tf!(if da { "ui.sendung.abbruch_titel" } else { "ui.sendung.gefehlt_titel" }, coach.clone(), name.clone()), &crate::tf!(if da { "ui.sendung.abbruch_text" } else { "ui.sendung.gefehlt_text" }, coach, name));
                return;
            }
            let k = |s: &str| f("medien", &format!("konferenz.nicht_erschienen.{s}"));
            self.klima(k(crate::id("fanstimmung")), k(crate::id("medienbild")), k(crate::id("vorstandsvertrauen")), crate::inhalt::t("ui.medien.nicht_zur_pressekonferenz_erschienen"));
            let coach = self.coach.clone();
            self.news_eigen(&crate::tf!("ui.medien.schwaenzt_die_pressekonferenz", coach), crate::inhalt::t("ui.medien.die_journalisten_warteten_vergeblich"));
            return;
        };
        let code = pq.answers[i].1;
        let ton = TOENE[(code % 10) as usize];
        let w = |ziel: &str| -> f32 {
            let basis = f("medien", &format!("ton.{ton}.{ziel}"));
            basis * crate::regeln::f_oder("medien", &format!("thema.{}.{ton}.{ziel}", pq.thema), 1.0)
        };
        let mut eff = [w(crate::id("medienbild")) * self.mgr_faktor(3), w(crate::id("vorstandsvertrauen")), w(crate::id("fanstimmung")), w(crate::id("moral"))];
        let stil = crate::regeln::wert_oder("manager", &format!("presse_ton.{ton}")).and_then(|v| v.as_str()).unwrap_or(crate::id("ruhig"));
        // a long interview shapes the coach's style no more than a press conference
        if self.me.sendung_aktiv.is_none() || (self.me.sendung_stand.gestellt as f32) < f("medien", "konferenz.fragen") { self.stil_punkte(crate::id("presse"), stil); }
        if let Some(j) = self.me.journalisten.get_mut(pq.journalist as usize) {
            let neigung = crate::regeln::f_oder("medien", &format!("journalist.neigung.{}.{ton}", STILE[j.1 as usize % 4]), 0.0);
            let v = f("medien", "journalist.verstaerkung");
            if neigung > 0.0 { eff[0] *= 1.0 + v; } else if neigung < 0.0 { eff[0] *= 1.0 - v; }
            j.2 = (j.2 + neigung * f("medien", "journalist.haltung_je_antwort")).clamp(-100.0, 100.0);
        }
        for k in 0..4 { pq.summe[k] += eff[k]; }
        if code >= 10 { self.zusage_geben(&pq.thema, pq.bezug); }
        // what the answer brought, told after the click (Fabian 29.11.): the journalist's reaction by how it landed with
        // the media, the board and the fans, from shuffle bags, then the needles it moved
        let jn = self.me.journalisten.get(pq.journalist as usize).map(|j| j.0.clone()).unwrap_or_default();
        let gesamt = eff[0] + 0.5 * (eff[1] + eff[2]);
        let g = if gesamt > 0.4 { "gut" } else if gesamt < -0.4 { "schlecht" } else { "neutral" }; // roh
        let gast = self.me.sendung_aktiv.as_ref().map(|x| x.0.clone());
        let mut reaktion = match &gast { Some(_) => crate::inhalt::t(&self.vkey(&format!("ui.sendung.reaktion.{g}"), &pq.q)).to_string(), None => crate::tf!(&self.vkey(&format!("ui.presse.reaktion.{g}"), &pq.q), jn) };
        let zeiger: Vec<String> = [("ui.presse.medien", eff[0]), ("ui.presse.vorstand", eff[1]), ("ui.presse.fans", eff[2]), ("ui.presse.kabine", eff[3])].iter()
            .filter(|x| x.1.abs() >= 0.3).map(|(k, d)| crate::tf!("ui.post.folge.eine", crate::inhalt::t(k), if *d > 0.0 { "+" } else { "−" })).collect();
        if !zeiger.is_empty() { reaktion = crate::tf!("ui.post.ergebnis.satz", reaktion, zeiger.join(", ")); }
        // an answer about one of our players hits him straight away (Fabian 24.11.): morale and form by the tone,
        // stronger with his character, with the reason in his diary and on the card
        if let Some(p) = pq.bezug.filter(|&p| self.world.players[p].team == self.own as i32) {
            let sw = |x: &str| crate::regeln::f_oder("medien", &format!("spieler_ton.{ton}.{x}"), 0.0);
            let pl = &self.world.players[p];
            let (ego, temp) = (crate::mensch::cw(pl, crate::mensch::EGO) / 100.0, crate::mensch::cw(pl, crate::mensch::TEMPERAMENT) / 100.0);
            let mut moral = sw(crate::id("moral"));
            if moral < 0.0 { moral *= 1.0 + (f("medien", "spieler_ton.ego_kritik") - 1.0) * ego; }
            let mut form = sw(crate::id("form"));
            if form > 0.0 { form *= 1.0 + (f("medien", "spieler_ton.temperament_form") - 1.0) * temp; }
            let (name, grund) = (pl.name.clone(), crate::tf!("ui.medien.ueber_ihn", crate::inhalt::t(&format!("md.ui.ton.{ton}"))));
            if moral != 0.0 { self.moral_wirkung(p, moral, 0, &grund); }
            if form != 0.0 { let pl = &mut self.world.players[p]; pl.form = (pl.form + form).clamp(-3.0, 3.0); }
            reaktion = format!("{reaktion} {}", crate::tf!("ui.medien.wirkung_spieler", name, format!("{moral:+.0}"), format!("{form:+.1}")));
        }
        self.me.letzte_wirkung = reaktion;
        self.me.wirkung_tag = self.abs();
        let quote = pq.answers[i].0.clone();
        let mut rest = std::mem::take(&mut pq.rest);
        if gast.is_some() {
            let st = &mut self.me.sendung_stand;
            st.gestellt += 1;
            let frage = pq.thema != "nachfrage"; // roh
            let nach = frage && st.nachfragen > 0 && (ton == crate::id("ausweichend") || zufall(&["nachfrage", &pq.q, &quote]) < f("medien", "interview.nachfrage_chance")); // roh
            // the sentence that sticks: the one that moved most
            let gewicht = eff.iter().map(|x| x.abs()).sum::<f32>();
            let (bester, bg) = ((st.zitat.clone(), st.ton.clone()), st.gewicht);
            if nach {
                // the host asks back on this very answer
                st.nachfragen -= 1;
                st.zitat = quote.clone();
                let liste = presse()["nachfrage"][ton].as_array().cloned().unwrap_or_default();
                if let Some(q) = self.text_aus(&format!("nachfrage:{ton}"), &liste, crate::id("nachfrage"), None, &quote) {
                    let answers = self.antworten(crate::id("nachfrage"), None, &quote);
                    rest.insert(0, PressQ { q, answers, post: false, thema: "nachfrage".into(), journalist: GASTGEBER, bezug: None, rest: vec![], summe: [0.0; 4] });
                }
            }
            let st = &mut self.me.sendung_stand;
            (st.zitat, st.ton) = bester;
            if frage && (st.zitat.is_empty() || gewicht > bg) { (st.zitat, st.ton, st.gewicht) = (quote.clone(), ton.to_string(), gewicht); }
        }
        if let Some(mut next) = rest.first().cloned() {
            next.rest = rest[1..].to_vec();
            next.summe = pq.summe;
            self.press = Some(next);
            return;
        }
        if let Some((name, faktor)) = self.me.sendung_aktiv.take() { self.sendung_ende(name, faktor, pq.summe, quote, ton); return; }
        let cap = f("medien", "konferenz.deckel");
        let s = pq.summe.map(|x| x.clamp(-cap, cap));
        let g = crate::inhalt::t("ui.medien.auftritt_auf_der_pressekonferenz");
        self.klima(s[2], s[0], s[1], g);
        if s[3] != 0.0 { for p in self.squad() { self.moral_wirkung(p, s[3], 0, g); } }
        let coach = self.coach.clone();
        let abs = self.abs();
        let n_res = self.results.len();
        self.me.aussagen.push((abs, ton.to_string(), quote.clone(), n_res));
        if self.me.aussagen.len() > 20 { self.me.aussagen.remove(0); }
        // the press writes about the quote with the original's articles (zeitung.json zt.pk.<tone>), where it has them
        let tt = crate::pool::varianten(&format!("zt.pk.{ton}.titel"));
        let tx = crate::pool::varianten(&format!("zt.pk.{ton}.text"));
        if !tt.is_empty() && !tx.is_empty() {
            // from the no-repeat bag (Fabian 23.11.: every newspaper report one of a kind)
            let (it, ix) = (self.variante(&format!("zt.pk.{ton}.titel"), tt.len(), &quote), self.variante(&format!("zt.pk.{ton}.text"), tx.len(), &quote));
            let kurz = kurz(&quote, 70);
            self.news_eigen(&tt[it].replace("%1", zitat_in(&tt[it], &kurz)), &tx[ix].replace("%1", zitat_in(&tx[ix], &quote)));
            return;
        }
        let head = match ton { "kaempferisch" => crate::inhalt::t("sp.ton.vor.bestimmt"), "kritik" => crate::inhalt::t("ui.medien.trainer_kritisiert_eigene_spieler"), "kontern" => crate::inhalt::t("ui.medien.trainer_teilt_aus"), "ausweichend" => crate::inhalt::t("ui.medien.schweigen_auf_dem_podium"), "lob" => crate::inhalt::t("ui.medien.rueckendeckung_fuer_die_mannschaft"), _ => crate::inhalt::t("ui.medien.klare_worte_vom_trainer") };
        self.news_eigen(head, &crate::tf!("ui.medien.auf_der_pressekonferenz", coach, quote));
    }
    /// The weekly paper (Teil 2, posteingang.toml [zeitung]): on its weekday the headlines of the own club from the last
    /// seven days, led by what the coach said at the podium and what has happened since (results after the quote).
    pub fn zeitung_woche(&mut self) {
        if !self.feature("medien") { return; } // roh
        let z = |k: &str| crate::regeln::f("posteingang", &format!("zeitung.{k}")) as u32;
        if (crate::date::weekday(self.world.day) as u32 + 6) % 7 != z(crate::id("wochentag")) { return; }
        let abs = self.abs();
        let own = self.club().name.clone();
        let mut zeilen: Vec<String> = vec![];
        for (tag, ton, quote, n) in self.me.aussagen.iter().rev().filter(|a| abs < a.0 + z("aussagen_tage")) {
            // the own matches since then, without friendlies; only the league answers for a league target
            let liga = liga_aussage(quote);
            let mut seit = self.spiele_seit(*n, liga);
            seit.retain(|x| x.0 >= *tag);
            let zahl = |c: char| seit.iter().filter(|x| x.1 == c).count();
            let (s, u, nl) = (zahl('S'), zahl('U'), zahl('N'));
            let bilanz = [crate::tf!("ui.zeitung.siege", s), crate::tf!("ui.zeitung.remis", u), crate::tf!("ui.zeitung.niederlagen", nl)].join(", ");
            let kurz = kurz(quote, 60);
            let tage = match abs.saturating_sub(*tag) { 0 => crate::inhalt::t("ui.zeitung.heute").to_string(), n => crate::tf!("ui.zeitung.tage", n) };
            let art = if seit.is_empty() { if liga { "liga_offen" } else { crate::id("offen") } } else if nl > s { crate::id("verpufft") } else { crate::id("gehalten") };
            let _ = ton;
            zeilen.push(format!("{art}\t{kurz}\t{tage}\t{bilanz}")); // roh
            if zeilen.len() >= 2 { break; }
        }
        let mut zeilen: Vec<String> = zeilen.into_iter().map(|z| { let v: Vec<&str> = z.splitn(4, '\t').collect(); let k = self.vkey(&format!("ui.zeitung.bezug.{}", v[0]), v[1]); gross(&crate::tf!(&k, zitat_in(crate::inhalt::t(&k), v[1]), v[2], v[3])) }).collect();
        let max = z(crate::id("schlagzeilen")) as usize;
        // rumour, talks, medical, signing: of one player's move only the newest headline (Kai 27.12.: one transfer three times)
        let mut schon = std::collections::HashSet::new();
        let mut neu = |n: &crate::game::News| {
            if !n.transfer { return true; }
            let (wer, rest) = crate::pages::namen_im_text(&self.world, self.own, &n.head);
            let namen: Vec<String> = wer.into_iter().map(|p| self.world.players[p].name.clone()).chain(rest).collect();
            let erste = !namen.iter().any(|x| schon.contains(x));
            schon.extend(namen);
            erste
        };
        for nw in self.feed.iter().filter(|n| crate::game::abs_day(n.season, n.day) + 7 > abs && n.betrifft(self.own, &own)) {
            if zeilen.len() >= max { break; }
            if neu(nw) { zeilen.push(nw.head.clone()); }
        }
        // one weekly paper instead of two (Posteingang, five questions): the rest of the league follows the own club's lines
        // … with the league's name; what happened in other leagues stands apart
        let l = self.league();
        let teams = &self.world.leagues[l].teams;
        let welt: Vec<&crate::game::News> = self.feed.iter().filter(|n| crate::game::abs_day(n.season, n.day) + 7 > abs && !n.betrifft(self.own, &own) && neu(n)).take(max).collect();
        if welt.len() >= 3 {
            let (liga, fern): (Vec<_>, Vec<_>) = welt.into_iter().partition(|n| n.verein.is_some_and(|k| teams.contains(&k)) || teams.iter().any(|&k| n.head.contains(self.world.clubs[k].name.as_str())));
            let kette = |v: Vec<&crate::game::News>| v.iter().map(|n| n.head.as_str()).collect::<Vec<_>>().join(" · ");
            if !liga.is_empty() { zeilen.push(crate::tf!("ui.zeitung.aus_der_liga", self.world.leagues[l].anzeige(), kette(liga))); }
            if !fern.is_empty() { zeilen.push(crate::tf!("ui.zeitung.anderswo", kette(fern))); }
        }
        if zeilen.is_empty() { return; }
        self.journalisten_an();
        let blatt_s = if self.me.blaetter.is_empty() { PAPERS[(abs as usize / 7) % PAPERS.len()].to_string() } else { self.me.blaetter[(abs as usize / 7) % self.me.blaetter.len()].clone() };
        let blatt = blatt_s.as_str();
        self.msg(4, blatt, crate::inhalt::t("ui.zeitung.wochenschau"), &zeilen.iter().map(|z| format!("• {z}")).collect::<Vec<_>>().join(crate::id("\n")), Action::None);
    }
    /// A promise to the public (gespraeche.toml [zusage_verein]): not selling a player (120 days) or the season goal (300 days).
    fn zusage_geben(&mut self, thema: &str, p: Option<usize>) {
        let art = if thema == "zusage_ziel" { crate::id("saisonziel") } else { "nicht_verkaufen" };
        let abs = self.abs();
        let frist = f("gespraeche", &format!("zusage_verein.frist_tage.{art}")) as u32;
        self.me.zusagen.push((art.into(), p, abs, abs + frist, 0));
        self.grund(crate::inhalt::t("ui.medien.oeffentlichkeit"), crate::inhalt::t("chat.zusage"), 0.0, &crate::tf!("ui.medien.oeffentlich_versprochen", if art == crate::id("saisonziel") { crate::inhalt::t("ui.medien.das_saisonziel").to_string() } else { crate::tf!("ui.seiten.bleibt", p.map(|p| self.world.players[p].name.clone()).unwrap_or_default()) }));
    }
    fn zusage_entscheiden(&mut self, i: usize, gehalten: bool) {
        let z = self.me.zusagen[i].clone();
        if z.4 != 0 { return; }
        self.me.zusagen[i].4 = if gehalten { 1 } else { 2 };
        let teil = if gehalten { crate::id("gehalten") } else { crate::id("gebrochen") };
        let k = |s: &str| crate::regeln::f_oder("gespraeche", &format!("zusage_verein.{teil}.{}.{s}", z.0), 0.0);
        let grund = crate::tf!(if gehalten { "ui.medien.versprechen_gehalten" } else { "ui.medien.versprechen_gebrochen" }, if z.0 == crate::id("saisonziel") { crate::inhalt::t("zentrale.k.ziel").to_string() } else { z.1.map(|p| crate::tf!("ui.seiten.bleibt", self.world.players[p].name)).unwrap_or_default() });
        self.klima(k(crate::id("fanstimmung")), k(crate::id("medienbild")), k(crate::id("vorstandsvertrauen")), &grund);
        if k(crate::id("moral")) != 0.0 { for p in self.squad() { self.moral_wirkung(p, k(crate::id("moral")), 0, &grund); } }
    }
    /// Daily: public promises and rumours, a made-up rumour about a key player (4 % a day, 21 days lock).
    pub fn medien_tag(&mut self) {
        if !self.feature("medien") { return; } // roh
        let abs = self.abs();
        for i in 0..self.me.zusagen.len() {
            let z = self.me.zusagen[i].clone();
            if z.4 != 0 || z.0 != "nicht_verkaufen" { continue; }
            let weg = z.1.map_or(false, |p| self.world.players[p].team != self.own as i32 && self.world.players[p].team >= -1);
            if weg { self.zusage_entscheiden(i, false); } else if abs >= z.3 { self.zusage_entscheiden(i, true); }
        }
        // denials: after 45 days or when the player left
        let frist = f("medien", "geruecht.dementi_frist_tage") as u32;
        for i in 0..self.me.geruechte.len() {
            let (p, d, echt, dementi) = self.me.geruechte[i];
            if !dementi || d == u32::MAX { continue; }
            let weg = self.world.players[p].team != self.own as i32;
            let teil = if weg { crate::id("widerlegt") } else if abs >= d + frist { if echt { crate::id("bestaetigt") } else { "dementiert_falsch" } } else { continue };
            let k = |s: &str| crate::regeln::f_oder("medien", &format!("geruecht.{teil}.{s}"), 0.0);
            let n = self.world.players[p].name.clone();
            self.klima(k(crate::id("fanstimmung")), k(crate::id("medienbild")), k(crate::id("vorstandsvertrauen")), &crate::tf!("ui.medien.dementi_zu", n, if weg { crate::inhalt::t("ui.medien.der_wechsel_kam_doch") } else { crate::inhalt::t("ui.medien.er_ist_geblieben") }));
            self.me.geruechte[i].1 = u32::MAX;
        }
        self.me.geruechte.retain(|g| g.1 != u32::MAX && abs < g.1 + 90);
        let key = self.squad().into_iter().filter(|&p| self.world.players[p].ps.rolle <= 3 && self.abwerbbar(p)).max_by(|&a, &b| self.world.players[a].ovr.partial_cmp(&self.world.players[b].ovr).unwrap());
        let gesperrt = self.me.geruechte.iter().any(|g| !g.2 && abs < g.1 + f("medien", "geruecht.falsch_sperre_tage") as u32);
        // a rumour needs a core (Medien-Konzept 5.1/5.2): only a club that needs his position, can pay and is at least as big
        if let Some(p) = key { if !gesperrt && zufall(&["2026", crate::id("falschgeruecht"), &abs.to_string()]) < f("medien", "geruecht.falsch_wahrscheinlichkeit") {
            if let Some(c) = self.plausibler_interessent(p) { self.geruecht_mit(p, false, Some(c)); }
        } }
    }
    /// A rumour about an own player (real after an offer, or made up): the person may deny it.
    pub fn geruecht(&mut self, p: usize, echt: bool) { self.geruecht_mit(p, echt, None) }
    /// Is he good enough for club `c`'s team? The interest in him has to be believable, like a real offer (transfer.rs). No limit
    /// the other way: a world star is far better than the average of every team.
    pub fn staerke_passt(&self, c: usize, p: usize) -> bool { self.world.clubs[c].level - self.world.players[p].ovr <= f("medien", "geruecht.staerke_abstand") }
    /// A club that could really want him: he is good enough for it, it needs his position group, has the money, at least the own club's reputation.
    pub fn plausibler_interessent(&self, p: usize) -> Option<usize> {
        let pl = &self.world.players[p];
        let gr = crate::kimarkt::gruppe(&pl.pos);
        let own_rep = self.club().rep;
        (0..self.world.clubs.len()).filter(|&c| c != self.own && self.staerke_passt(c, p) && self.world.clubs[c].rep >= own_rep - 5.0 && self.world.clubs[c].balance * 0.5 + self.world.revenue(c) * 0.1 >= pl.value && self.world.derby(c, self.own).is_none())
            .filter(|&c| self.bedarf(c).iter().any(|b| b.0 == gr)).max_by(|a, b| self.world.clubs[*a].rep.partial_cmp(&self.world.clubs[*b].rep).unwrap())
    }
    pub fn geruecht_mit(&mut self, p: usize, echt: bool, club: Option<usize>) {
        let abs = self.abs();
        // Fabian 23.11.: a denied rumour does not come back the next day — none while the denial runs, and no new one
        // for the same player within the quiet time after the last
        let ruhe = |g: &(usize, u32, bool, bool)| g.1 + if g.3 { f("medien", "geruecht.dementi_frist_tage") as u32 } else { f("medien", "geruecht.ruhe_tage") as u32 };
        if self.me.geruechte.iter().any(|g| g.0 == p && abs < ruhe(g)) { return; }
        self.me.geruechte.push((p, abs, echt, false));
        let n = self.world.players[p].name.clone();
        // the rumour comes from a tabloid journalist of the own country's press (medienpool), else any outlet
        self.journalisten_an();
        let j = (0..self.me.journalisten.len()).find(|&j| self.faecher(j).first() == Some(&crate::id("transfers"))).or_else(|| self.me.journalisten.iter().position(|x| x.1 == 1)).unwrap_or(abs as usize % self.me.journalisten.len().max(1));
        let paper_s = { let b = self.blatt(j); if b.is_empty() { PAPERS[(abs as usize) % PAPERS.len()].to_string() } else { b } };
        let paper = paper_s.as_str();
        let v = self.variante("geruecht_text", crate::inhalt::varianten("ui.medien.geruecht_verein"), &n);
        let text = match club { Some(c) => crate::tf!(&format!("ui.medien.geruecht_verein.{v}"), paper, self.world.clubs[c].name.clone(), n.clone()), None => crate::tf!("ui.medien.laut_gibt_es_interesse_anderer", paper) };
        let vk = self.variante("geruecht_kopf", crate::inhalt::varianten("ui.medien.geruecht_kopf"), &n);
        self.news_eigen(&crate::tf!(&format!("ui.medien.geruecht_kopf.{vk}"), n.clone(), club.map(|c| self.world.clubs[c].name.clone()).unwrap_or_default()), &text);
        // the press office's note and its answers in a variant (Fabian 23.11.: not always the same words); as many as the text files hold
        let (vd, vs, vt, vb) = (self.variante("geruecht_dementi", crate::inhalt::varianten("ui.medien.geruecht_dementi"), &n), self.variante("geruecht_schweigen", crate::inhalt::varianten("ui.medien.geruecht_schweigen"), &n), self.variante("geruecht_titel", crate::inhalt::varianten("ui.medien.geruecht_titel"), &n), self.variante("geruecht_body", crate::inhalt::varianten("ui.medien.geruecht_body"), &n));
        let opts = vec![(crate::id("dementieren").to_string(), crate::inhalt::t(&format!("ui.medien.geruecht_dementi.{vd}")).to_string()), (crate::id("schweigen").to_string(), crate::inhalt::t(&format!("ui.medien.geruecht_schweigen.{vs}")).to_string())];
        let klub = club.map(|c| self.world.clubs[c].name.clone()).unwrap_or_else(|| crate::inhalt::t("ui.medien.ein_verein").to_string());
        self.msg(4, crate::inhalt::t("ui.medien.pressestelle"), &crate::tf!(&format!("ui.medien.geruecht_titel.{vt}"), n.clone()), &crate::tf!(&format!("ui.medien.geruecht_body.{vb}"), n.clone(), klub, paper.to_string()), Action::Wahl { art: crate::id("geruecht").into(), bezug: vec![p], optionen: opts });
    }
    // ------------------------------------------------------------ TV shows and podcasts (Konzept 6b)
    /// Once a week: an invitation when there is a reason (success, crisis, else the club's standing), at most one TV
    /// show and one podcast a month; shows and podcasts of the own country from medienpool.json.
    pub fn sendungen_woche(&mut self) {
        if !self.feature("medien") { return; } // roh
        if self.me.sendung_angebot.is_some() || self.me.sendung.is_some() { return; }
        let abs = self.abs();
        let res = self.ergebnisse();
        let gespielt = self.world.table(self.league()).iter().find(|r| r.club == self.own).map_or(0, |r| r.p);
        let erfolg = (gespielt >= 5 && self.world.rank_of(self.own) <= 3) || res.iter().rev().take_while(|&&x| x == 'S').count() >= 3;
        let krise = res.len() >= 4 && res.iter().rev().take(4).all(|&x| x != 'S');
        let g = |k: &str| f("medien", &format!("sendung.{k}"));
        let chance = if erfolg { g("chance_erfolg") } else if krise { g("chance_krise") } else { g("chance_grund") } * (0.4 + 0.6 * self.club().rep / 100.0);
        if zufall(&["sendung", &self.club().id.to_string(), &(crate::date::seit_start(abs) / 7).to_string()]) >= chance { return; } // roh
        let land = land_kuerzel(&self.world.leagues[self.league()].land);
        let kandidaten = |art: usize| -> Vec<&(String, String, String, String)> { pool_eintraege().iter().filter(|e| e.1 == land && medienart(e) == Some(art)).collect() };
        let frei = |art: usize| { let z = self.me.sendung_zuletzt.get(art).copied().unwrap_or(0); (z == 0 || abs >= z + 28) && !kandidaten(art).is_empty() };
        // the big stage first when the club is the story, else the quieter ones
        let reihe = if erfolg || krise { [0, 1, 2, 3] } else { [1, 2, 3, 0] };
        let Some(art) = reihe.into_iter().find(|&a| frei(a)) else { return };
        let kand = kandidaten(art);
        let Some(e) = kand.get((zufall(&["sendung_wahl", &abs.to_string()]) * kand.len() as f32) as usize % kand.len().max(1)) else { return }; // roh
        if self.me.sendung_zuletzt.len() < MEDIEN.len() { self.me.sendung_zuletzt.resize(MEDIEN.len(), 0); }
        self.me.sendung_zuletzt[art] = abs;
        self.me.sendung_angebot = Some((e.0.clone(), art as u8));
        let anlass = crate::inhalt::t(if erfolg { "ui.sendung.anlass.erfolg" } else if krise { "ui.sendung.anlass.krise" } else { "ui.sendung.anlass.ruf" });
        let opts = vec![(crate::id("zusage").to_string(), crate::inhalt::t("ui.sendung.zusage").to_string()), (crate::id("absage").to_string(), crate::inhalt::t("ui.sendung.absage").to_string())];
        self.msg(4, &e.0.clone(), &crate::tf!("ui.sendung.einladung_titel", e.0.clone()), &crate::tf!(&format!("ui.sendung.einladung_{}", MEDIEN[art]), e.0.clone(), anlass), Action::Wahl { art: crate::id("sendung").into(), bezug: vec![], optionen: opts });
    }
    pub fn sendung_antwort(&mut self, key: &str) -> String {
        let Some((name, art)) = self.me.sendung_angebot.take() else { return crate::inhalt::t("ui.akademie.notiert").into() };
        if key != crate::id("zusage") { return crate::tf!("ui.sendung.abgesagt", name); }
        let tag = self.abs() + f("medien", "sendung.tage_bis") as u32;
        self.me.sendung = Some((name.clone(), art, tag));
        crate::tf!("ui.sendung.zugesagt", name)
    }
    /// Daily, on the new day: the accepted appearance begins, on a match day or with a conference waiting a day later.
    pub fn sendung_tag(&mut self) {
        let Some((name, art, tag)) = self.me.sendung.clone() else { return };
        if self.abs() < tag || self.press.is_some() || self.today_match().is_some() { return; }
        self.me.sendung = None;
        self.interview_starten(name, art);
    }
    /// The interview (Fabian 23.12.): the topics of the moment in the order that suits the medium, each once, at most
    /// `spielerfragen` about single players and one per player. It runs on the card of the press conference.
    pub fn interview_starten(&mut self, name: String, art: u8) {
        let medium = MEDIEN[art as usize % MEDIEN.len()];
        let r = |k: &str| crate::regeln::wert("medien", &format!("interview.{medium}.{k}"));
        let zahl = |k: &str| r(k).as_f64().unwrap_or(0.0) as usize;
        self.me.sendung_stand = Stand { art, nachfragen: zahl(crate::id("nachfragen")) as u8, ..Default::default() };
        let offen = self.themen_interview();
        let mut fragen: Vec<PressQ> = vec![];
        for thema in r(crate::id("themen")).as_array().into_iter().flatten().filter_map(|x| x.as_str()) {
            if fragen.len() >= zahl(crate::id("fragen")) { break; }
            let Some((_, p)) = offen.iter().find(|x| x.0 == thema).cloned() else { continue };
            if p.is_some() && (fragen.iter().any(|q| q.bezug == p) || fragen.iter().filter(|q| q.bezug.is_some()).count() >= f("medien", "interview.spielerfragen") as usize) { continue; }
            let salz = format!("{medium}{}", fragen.len());
            let Some(q) = self.frage_text(thema, p, Some(medium), &salz) else { continue };
            let answers = self.antworten(thema, p, &salz);
            self.thema_merken(thema, p);
            fragen.push(PressQ { q, answers, post: false, thema: thema.into(), journalist: GASTGEBER, bezug: p, rest: vec![], summe: [0.0; 4] });
        }
        if fragen.is_empty() { return; }
        let mut erste = fragen.remove(0);
        erste.rest = fragen;
        erste.q = format!("{name}: {}", erste.q); // who asks, on the phone page too
        self.me.sendung_aktiv = Some((name, f("medien", &format!("sendung.faktor_{medium}"))));
        self.press = Some(erste);
    }
    /// The end of an interview: its effects, the headline and the summary on the card. The number of questions does not
    /// make it stronger: beyond those of a press conference the average counts.
    fn sendung_ende(&mut self, name: String, faktor: f32, summe: [f32; 4], quote: String, ton: &str) {
        let st = std::mem::take(&mut self.me.sendung_stand);
        let anteil = (f("medien", "konferenz.fragen") / (st.gestellt.max(1) as f32)).min(1.0);
        let (cap, kabine) = (f("medien", "sendung.deckel"), f("medien", "konferenz.deckel"));
        let s = summe.map(|x| (x * anteil * faktor).clamp(-cap, cap));
        let grund = crate::tf!("ui.sendung.auftritt", name.clone());
        self.klima(s[2], s[0], s[1], &grund);
        let moral = s[3].clamp(-kabine, kabine);
        if moral != 0.0 { for p in self.squad() { self.moral_wirkung(p, moral, 0, &grund); } }
        let (zitat, ton) = if st.zitat.is_empty() { (quote, ton.to_string()) } else { (st.zitat, st.ton) };
        let (abs, n_res, coach) = (self.abs(), self.results.len(), self.coach.clone());
        self.me.aussagen.push((abs, ton, zitat.clone(), n_res));
        if self.me.aussagen.len() > 20 { self.me.aussagen.remove(0); }
        let gesamt = s[0] + 0.5 * (s[1] + s[2]);
        let g = if gesamt > 1.5 { "gut" } else if gesamt < -1.5 { "schlecht" } else { "neutral" }; // roh
        let titel = self.vkey(&format!("ui.sendung.schlagzeile.{g}"), &name);
        self.news_eigen(&crate::tf!(&titel, coach.clone(), name.clone()), &crate::tf!("ui.sendung.nachlese_text", coach, name.clone(), zitat));
        let zeiger: Vec<String> = [("ui.presse.medien", s[0]), ("ui.presse.vorstand", s[1]), ("ui.presse.fans", s[2]), ("ui.presse.kabine", moral)].iter()
            .filter(|x| x.1.abs() >= 0.5).map(|(k, d)| format!("{} {d:+.0}", crate::inhalt::t(k))).collect();
        let fazit = crate::tf!(&format!("ui.sendung.fazit.{g}"), name, st.gestellt);
        self.me.letzte_wirkung = if zeiger.is_empty() { fazit } else { crate::tf!("ui.post.ergebnis.satz", fazit, zeiger.join(", ")) };
    }
    /// A new press conference comes up: an interview nobody finished is over.
    pub fn presse_neu(&mut self, post: bool) {
        if self.me.sendung_aktiv.is_some() { self.answer_press(None); self.me.sendung_aktiv = None; }
        let q = self.press_question(post);
        self.press = Some(q);
        if self.co_press { self.presse_assistent(); }
    }
    /// Loading: a show from before 23.12. ran on press conference questions, some about a match nobody played ("Another
    /// draw, ." with the next opponent). It starts anew as an interview; a conference about no match closes.
    pub fn presse_nachtragen(&mut self) {
        let alt = self.press.as_ref().is_some_and(|q| q.journalist != GASTGEBER);
        match self.me.sendung_aktiv.clone() {
            Some((name, faktor)) if alt => { self.press = None; self.me.sendung_aktiv = None; self.interview_starten(name, (faktor < 1.0) as u8); }
            Some(_) if self.press.is_none() => self.me.sendung_aktiv = None,
            None if self.last_result.is_none() && self.press.as_ref().is_some_and(|q| q.post) => self.press = None,
            _ => {}
        }
        self.abwerbefragen_pruefen();
    }
    /// Loading: open questions about clubs after a player nobody asked for (Fabian 23.12.: Havertz, a week after he
    /// signed) go; when none is left another one takes the place, the answers given so far keep counting.
    fn abwerbefragen_pruefen(&mut self) {
        let Some(mut erste) = self.press.take() else { return };
        let (summe, rest, vorlage) = (erste.summe, std::mem::take(&mut erste.rest), erste.clone());
        let mut fragen: Vec<PressQ> = std::iter::once(erste).chain(rest).collect();
        fragen.retain(|q| !["geruecht", "zusage_spieler"].contains(&q.thema.as_str()) || q.bezug.is_some_and(|p| !self.interessenten(p).is_empty())); // roh
        if fragen.is_empty() {
            let medium = self.me.sendung_aktiv.is_some().then(|| MEDIEN[self.me.sendung_stand.art as usize % MEDIEN.len()]);
            let thema = medium.and_then(|_| self.themen_interview().into_iter().find(|x| x.1.is_none())).map_or(crate::id("standard").to_string(), |x| x.0);
            let Some(q) = self.frage_text(&thema, None, medium, "ersatz") else { return }; // roh
            let answers = self.antworten(&thema, None, "ersatz"); // roh
            self.thema_merken(&thema, None);
            fragen.push(PressQ { q, answers, thema, bezug: None, ..vorlage.clone() });
        }
        let mut neu = fragen.remove(0);
        // the show's name stands before its first question
        if let Some((name, _)) = self.me.sendung_aktiv.as_ref().filter(|_| neu.q != vorlage.q && self.me.sendung_stand.gestellt == 0) { neu.q = format!("{name}: {}", neu.q); }
        neu.summe = summe;
        neu.rest = fragen;
        self.press = Some(neu);
    }
    /// Our first offer for player `p` (Fabian 24.11.): the bigger the deal, the likelier a transfer reporter asks
    /// the press office whether we are negotiating. Once per player within the rumour quiet time.
    pub fn presse_nachfrage(&mut self, p: usize) {
        if !self.feature("medien") { return; } // roh
        let r = |k: &str| f("medien", &format!("nachfrage.{k}"));
        let abs = self.abs();
        if self.me.geruechte.iter().any(|g| g.0 == p && abs < g.1 + f("medien", "geruecht_angebot.sperre_tage") as u32) { return; }
        let pl = self.world.players[p].clone();
        let lvl = self.club().level;
        let chance = if pl.ovr >= lvl + r("gross_ab_ueber_niveau") || pl.value >= r("grosse_summe") as f64 { r(crate::id("gross")) } else if pl.ovr >= lvl { r(crate::id("mittel")) } else { 0.0 };
        if crate::mensch::zufall(&[crate::id("nachfrage"), &pl.id.to_string(), &abs.to_string()]) >= chance { return; }
        self.me.geruechte.push((p, abs, true, false));
        self.journalisten_an();
        let j = self.fuer_thema(crate::id("geruecht")).first().copied().unwrap_or(abs as usize % self.me.journalisten.len().max(1));
        let wer = self.me.journalisten.get(j).map(|x| x.0.clone()).unwrap_or_default();
        let blatt = { let b = self.blatt(j); if b.is_empty() { PAPERS[(abs as usize) % PAPERS.len()].to_string() } else { b } };
        let n = pl.name.clone();
        let von = if pl.team >= 0 { self.world.clubs[pl.team as usize].name.clone() } else { crate::inhalt::t("ui.wort.vereinslos").to_string() };
        let (vt, vb, va, vd, vs) = (self.variante("nachfrage_titel", crate::inhalt::varianten("ui.nachfrage.titel"), &n), self.variante("nachfrage_body", crate::inhalt::varianten("ui.nachfrage.body"), &n), self.variante("nachfrage_ja", crate::inhalt::varianten("ui.nachfrage.ja"), &n), self.variante("nachfrage_nein", crate::inhalt::varianten("ui.nachfrage.nein"), &n), self.variante("nachfrage_still", crate::inhalt::varianten("ui.nachfrage.still"), &n));
        let t = |k: &str, v: usize| crate::inhalt::t(&format!("ui.nachfrage.{k}.{v}")).to_string();
        let opts = vec![(crate::id("bestaetigen").to_string(), t("ja", va)), (crate::id("dementieren").to_string(), t("nein", vd)), (crate::id("schweigen").to_string(), t("still", vs))];
        self.msg(4, &blatt, &crate::tf!(&format!("ui.nachfrage.titel.{vt}"), n.clone()), &crate::tf!(&format!("ui.nachfrage.body.{vb}"), wer, blatt.clone(), n, von), Action::Wahl { art: format!("nachfrage:{p}"), bezug: vec![p], optionen: opts });
        self.inbox[0].spieler = vec![p];
    }
    /// The press office's answer to a question about our talks with `p`, each with its visible effect.
    pub fn nachfrage_antwort(&mut self, p: usize, key: &str) -> String {
        let r = |k: &str| f("medien", &format!("nachfrage.{k}"));
        let name = self.world.players[p].name.clone();
        match key {
            "bestaetigen" => {
                let d = r("fans_bestaetigt");
                self.me.fan_aktion = (self.me.fan_aktion + d).min(15.0);
                self.grund(crate::id("Fans"), crate::inhalt::t("ui.nachfrage.wirkung_fans"), d, &crate::tf!("ui.nachfrage.grund_bestaetigt", name.clone()));
                let x = r("preis_bestaetigt") as f64;
                if let Some(n) = self.negs.iter_mut().rev().find(|n| n.pid == p && n.stage == 0 && !n.verkauf) { n.ask = crate::world::round_money(n.ask * (1.0 + x)); }
                self.grund(&name, crate::inhalt::t("ui.nachfrage.wirkung_preis"), (x * 100.0) as f32, crate::inhalt::t("ui.nachfrage.grund_preis"));
                crate::tf!("ui.nachfrage.ergebnis_ja", name)
            }
            "dementieren" => {
                let d = r("berater_dementi");
                self.berater_merken(p, d);
                self.grund(&name, crate::inhalt::t("ui.nachfrage.wirkung_berater"), d, crate::inhalt::t("ui.nachfrage.grund_dementi"));
                crate::tf!("ui.nachfrage.ergebnis_nein", name)
            }
            _ => crate::inhalt::t("ui.medien.wir_schweigen").into(),
        }
    }
    pub fn geruecht_antwort(&mut self, p: usize, key: &str) -> String {
        if key != crate::id("dementieren") { return crate::inhalt::t("ui.medien.wir_schweigen").into(); }
        if let Some(g) = self.me.geruechte.iter_mut().rev().find(|g| g.0 == p && !g.3) { g.3 = true; g.1 = self.world.season * crate::date::SEASON_DAYS + self.world.day; }
        crate::inhalt::t("ui.medien.dementiert_die_frist_laeuft_45").into()
    }
    /// Season end: the public promise of the season goal is kept or broken.
    pub fn zusagen_saisonende(&mut self, ziel_erreicht: bool) {
        for i in 0..self.me.zusagen.len() { if self.me.zusagen[i].0 == crate::id("saisonziel") && self.me.zusagen[i].4 == 0 { self.zusage_entscheiden(i, ziel_erreicht); } }
        self.me.zusagen.retain(|z| z.4 == 0);
    }
}

#[cfg(test)]
mod tests {
    /// Every topic of a press scene with its player, in the order it comes.
    fn themen_von(q: &crate::game::PressQ) -> Vec<(String, Option<usize>)> { std::iter::once(q).chain(q.rest.iter()).map(|x| (x.thema.clone(), x.bezug)).collect() }
    /// Fabian 23.12.: a new signing came up at every single press conference for a month. Over real match days no topic
    /// about a player comes back, and none of the other standing topics within its pause.
    /// The weekly paper: no double full stop behind a quote, one item a line, "1 win" and "1 day".
    #[test]
    fn wochenschau_liste_und_einzahl() {
        assert_eq!(zitat_in("He said: “%1”. Well.", "That's normal."), "That's normal");
        assert_eq!(zitat_in("« %1 », a-t-il dit", "C'est normal."), "C'est normal");
        assert_eq!(zitat_in("He said: “%1”", "That's normal."), "That's normal.");
        for (s, sieg, tag) in [(crate::inhalt::Sprache::En, "1 win", "yesterday"), (crate::inhalt::Sprache::De, "1 Sieg", "gestern")] {
            assert_eq!((crate::inhalt::tf_in(s, "ui.zeitung.siege", &["1".into()]), crate::inhalt::tf_in(s, "ui.zeitung.tage", &["1".into()])), (sieg.to_string(), tag.to_string()));
        }
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        c.inbox.clear();
        c.results = vec!["S".into()];
        c.world.day = 10;
        let tag = crate::regeln::f("posteingang", "zeitung.wochentag") as u32;
        while (crate::date::weekday(c.world.day) as u32 + 6) % 7 != tag { c.world.day += 1; }
        let abs = c.abs();
        for i in 0..2 { c.me.aussagen.push((abs - 1, "ruhig".into(), format!("That's normal {i}."), 0)); }
        c.zeitung_woche();
        let text = &c.inbox.iter().find(|m| m.title == crate::inhalt::t("ui.zeitung.wochenschau")).expect("a weekly paper").body;
        assert!(text.lines().count() >= 2 && text.lines().all(|l| l.starts_with("• ") && !l[3..].contains(" • ")), "{text}");
        assert!(!text.contains(".“.") && !text.contains(".\".") && !text.contains(".”."), "{text}");
    }
    /// Kai 27.12.: the league has its name, other leagues stand apart, and one move is one headline, the newest.
    #[test]
    fn wochenschau_liga_und_ein_wechsel_einmal() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = 10;
        am_zeitungstag(&mut c);
        (c.inbox, c.feed) = (vec![], vec![]);
        let l = c.league();
        let nah = *c.world.leagues[l].teams.iter().find(|&&k| k != c.own).unwrap();
        let fern = (0..c.world.clubs.len()).find(|k| !c.world.leagues[l].teams.contains(k)).unwrap();
        let p = c.world.clubs[fern].squad[0];
        c.world.players[p].name = "Umberto Quoxley".into();
        let (nn, fnn) = (c.world.clubs[nah].name.clone(), c.world.clubs[fern].name.clone());
        let news = |c: &mut crate::game::Career, head: String, transfer| c.feed.insert(0, crate::game::News { day: c.world.day, season: c.world.season, paper: String::new(), medium: String::new(), head, text: String::new(), sammel: None, verein: None, transfer });
        for w in ["rumour", "medical", "signed"] { news(&mut c, format!("{fnn} and Umberto Quoxley: {w}"), true); }
        news(&mut c, format!("{nn} win"), false);
        news(&mut c, format!("{nn} win again"), false);
        c.zeitung_woche();
        let text = &c.inbox[0].body;
        assert!(text.contains("signed") && !text.contains("medical") && !text.contains("rumour"), "{text}");
        let zeile = |s: &str| text.lines().find(|x| x.contains(s)).unwrap().to_string();
        assert!(zeile("win again").contains(&c.world.leagues[l].anzeige()) && !zeile("win again").contains("Quoxley"), "{text}");
    }
    /// The line of the weekly paper about the quote `zitat`, said `vor` days before, `n` results known then.
    fn wochenschau_zeile(c: &mut crate::game::Career, zitat: &str, vor: u32, n: usize) -> String {
        c.inbox.clear();
        c.me.aussagen = vec![(c.abs() - vor, "ehrlich".into(), zitat.into(), n)];
        c.zeitung_woche();
        c.inbox.iter().find(|m| m.title == crate::inhalt::t("ui.zeitung.wochenschau")).expect("a weekly paper").body.lines().next().unwrap().to_string()
    }
    fn am_zeitungstag(c: &mut crate::game::Career) {
        let tag = crate::regeln::f("posteingang", "zeitung.wochentag") as u32;
        while (crate::date::weekday(c.world.day) as u32 + 6) % 7 != tag { c.world.day += 1; }
    }
    /// "0 days ago the coach said": today, yesterday, then days, in every text and language, a capital at the start.
    #[test]
    fn wochenschau_heute_gestern_vor_tagen() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = 10;
        am_zeitungstag(&mut c);
        for (vor, wort) in [(0, crate::inhalt::t("ui.zeitung.heute").to_string()), (1, crate::inhalt::t("ui.zeitung.tage_eins").to_string()), (3, crate::tf!("ui.zeitung.tage", 3))] {
            for _ in 0..crate::inhalt::varianten("ui.zeitung.bezug.offen") {
                let z = wochenschau_zeile(&mut c, "Ask me again.", vor, 0);
                assert!(z.contains(&wort) || z.contains(&gross(&wort)), "{vor}: {z}");
                assert!(!z.contains(&format!("• {wort}")) && !z.contains("0 ") && !z.contains("1 "), "{vor}: {z}");
            }
        }
        for s in crate::inhalt::SPRACHEN {
            for art in ["offen", "liga_offen", "gehalten", "verpufft"] {
                let basis = format!("ui.zeitung.bezug.{art}");
                for i in 0..crate::inhalt::varianten(&basis) {
                    let t = crate::inhalt::t_in(s, &crate::inhalt::variante_key(&basis, i));
                    // the day brings its own "ago"
                    for w in ["%2 ago", "vor %2", "hace %2", "il y a %2", "%2 fa", "há %2", "πριν από %2"] { assert!(!t.to_lowercase().contains(w), "{t}"); }
                }
            }
        }
    }
    /// A won friendly answered "Position 6 is achievable": only the league does, a cup match only for other quotes, and
    /// only matches after the quote.
    #[test]
    fn wochenschau_testspiel_ist_keine_antwort() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        let ziel = c.antworten("zusage_ziel", None, "x").into_iter().map(|a| a.0).collect::<Vec<_>>();
        assert!(ziel.iter().all(|z| liga_aussage(z)) && !liga_aussage("Ask me again after the final whistle."));
        gespielt(&mut c, &[(2, 0), (3, 0)]);
        c.results = vec!["S".into(); 2];
        am_zeitungstag(&mut c);
        // the match of the day before: a friendly, a cup match
        let (own, ci) = (c.own, c.world.cups.iter().position(|x| x.kind == 0 && !x.fx.is_empty()).expect("a national cup"));
        let gegner = c.letztes_spiel().unwrap().0;
        let f = &mut c.world.cups[ci].fx[0].f;
        (f.h, f.a, f.day, f.hg, f.ag) = (own, gegner, c.world.day - 1, 1, 0);
        c.results.push("S".into());
        let siege = |n: usize| crate::tf!("ui.zeitung.siege", n);
        for (kind, zitat, zaehlt) in [(6, ziel[0].as_str(), false), (6, "We go on.", false), (0, ziel[0].as_str(), false), (0, "We go on.", true)] {
            c.world.cups[ci].kind = kind;
            let z = wochenschau_zeile(&mut c, zitat, 2, 2);
            assert_eq!(z.contains(&siege(1)), zaehlt, "{kind}: {z}");
            assert!(zaehlt || !z.contains(&siege(0)), "no record without a match: {z}");
        }
        // the league match answers, the two before the quote do not
        c.world.cups[ci].kind = 6;
        let (l, tag) = (c.league(), c.world.day);
        let i = c.world.leagues[l].fixtures.iter().position(|f| f.hg < 0 && (f.h == own || f.a == own)).unwrap();
        let f = &mut c.world.leagues[l].fixtures[i];
        (f.day, f.hg, f.ag) = (tag, 1, 1);
        c.results.push("U".into());
        let z = wochenschau_zeile(&mut c, &ziel[0], 2, 2);
        assert!(z.contains(&siege(0)) && z.contains(&crate::tf!("ui.zeitung.remis", 1)), "{z}");
    }
    #[test]
    fn neuzugang_nicht_nach_jedem_spiel() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        while c.next_match().unwrap().day > c.world.day + 1 { c.ultimatum = None; c.press = None; c.end_day().unwrap(); }
        let p = c.squad()[3];
        c.world.players[p].joined = c.abs();
        let start = c.abs();
        let mut gefragt: Vec<(String, Option<usize>, u32)> = vec![];
        let mut spiele = 0;
        while c.abs() < start + 29 {
            let abs = c.abs();
            if let Some(q) = c.press.take() { gefragt.extend(themen_von(&q).into_iter().map(|(t, b)| (t, b, abs))); }
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); spiele += 1; }
            if let Some(q) = c.press.take() { gefragt.extend(themen_von(&q).into_iter().map(|(t, b)| (t, b, abs))); }
            c.ultimatum = None;
            c.fired = false;
            c.end_day().unwrap();
        }
        assert!(spiele >= 3, "{spiele} matches");
        assert_eq!(gefragt.iter().filter(|x| x.0 == "neuzugang" && x.1 == Some(p)).count(), 1, "{gefragt:?}");
        for (i, x) in gefragt.iter().enumerate() {
            if ["standard", "sieg", "niederlage", "remis"].contains(&x.0.as_str()) { continue; } // each about its own match
            assert!(!gefragt[..i].iter().any(|y| y.0 == x.0 && y.1 == x.1), "{x:?} again: {gefragt:?}");
        }
    }
    /// Fabian 23.12.: after a live start (no own match in CalcioM yet, the next one in three days) his podcast asked
    /// "Wieder ein Remis, . Wer war die bessere Mannschaft gegen Gladbach?" – a draw nobody played, the next opponent, no score.
    #[test]
    fn auftritt_ohne_gespieltes_spiel_fragt_nicht_nach_einem() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        assert!(c.results.is_empty() && c.last_result.is_none());
        c.me.sendung = Some(("Rasenfunk".into(), 1, c.abs()));
        c.press = None;
        c.sendung_tag();
        let q = c.press.clone().expect("the show starts");
        for x in std::iter::once(&q).chain(q.rest.iter()) {
            assert!(!["sieg", "niederlage", "remis"].contains(&x.thema.as_str()), "{}: {}", x.thema, x.q);
            assert!(!x.q.contains(", .") && !x.q.contains('{'), "{}", x.q);
        }
    }
    /// An offer for our player `p` from the club `club`, `vor` days ago, and the rumour in the papers about it.
    fn angebot(c: &mut crate::game::Career, p: usize, club: usize, vor: u32) {
        c.msg(2, "x", &format!("Offer {club}"), "x", Action::TransferOffer { pid: p, club, fee: 5e6 });
        let abs = c.abs() - vor;
        (c.inbox[0].season, c.inbox[0].day) = (abs / crate::date::SEASON_DAYS, abs % crate::date::SEASON_DAYS);
        c.me.geruechte.push((p, abs, true, false));
    }
    const ABWERBEN: [&str; 2] = ["geruecht", "zusage_spieler"];
    /// Is `p` a topic of poaching now, in the press room or in an interview?
    fn umworben(c: &crate::game::Career, p: usize) -> bool { c.themen_jetzt(false).iter().chain(c.themen_interview().iter()).any(|x| ABWERBEN.contains(&x.0.as_str()) && x.1 == Some(p)) }
    /// Fabian 23.12.: Havertz signed a week ago, and BILD asked what he tells the clubs queuing up for him. Our own first
    /// offer for him had gone into the list of rumours and counted as one about our player once he was here.
    #[test]
    fn neuzugang_wird_nicht_umworben() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = 231;
        let p = c.squad()[3];
        let abs = c.abs();
        c.me.geruechte.push((p, abs - 12, true, false)); // presse_nachfrage: our own offer
        c.world.players[p].joined = abs - 7;
        assert!(!umworben(&c, p), "our own offer for him is no interest of others");
        angebot(&mut c, p, 1, 1);
        assert!(!umworben(&c, p), "a week at the club, even with an offer");
        c.world.players[p].joined = abs - 59;
        assert!(!umworben(&c, p));
        c.world.players[p].joined = abs - 60;
        assert!(umworben(&c, p), "after the time with a real offer");
        c.inbox.clear();
        assert!(!umworben(&c, p), "without an offer nobody asks");
        angebot(&mut c, p, 1, 1);
        c.world.players[p].leihe = Some(crate::transfer::Leihe { von: 1, bis: c.world.season, anteil: 0.5, option: 0.0, spielzeit: false, grund: String::new(), start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0 });
        assert!(!umworben(&c, p), "a player on loan is not ours to sell");
    }
    /// Clubs queue up only when there are several; with one offer the press names that one club, in every language.
    #[test]
    fn schlange_nur_bei_mehreren_vereinen() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = 231;
        let p = c.squad()[3];
        let (a, b) = (c.world.clubs[1].name.clone(), c.world.clubs[2].name.clone());
        for sp in ["", ".en", ".es", ".fr", ".it", ".el", ".pt"] {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{}/assets/texte/presse{sp}.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
            let texte: Vec<&str> = ["fragen", "einleitung"].iter().flat_map(|t| ABWERBEN.iter().flat_map(|k| v[*t][*k].as_array().unwrap())).filter_map(|x| x.as_str()).collect();
            let gefuellt = |c: &crate::game::Career| -> Vec<String> { let w = c.platzhalter_werte("zusage_spieler", Some(p)); texte.iter().filter(|t| t.contains("{interessent")).filter_map(|t| fuellen(t, &w)).collect() };
            c.inbox.clear();
            c.me.geruechte.clear();
            assert!(gefuellt(&c).is_empty(), "presse{sp}: nobody asked for him");
            angebot(&mut c, p, 1, 5);
            let eins = gefuellt(&c);
            assert!(eins.len() >= 3 && eins.iter().all(|t| t.contains(&a) && !t.contains(&b) && !t.contains('{')), "presse{sp}: {eins:?}");
            angebot(&mut c, p, 1, 3);
            assert_eq!(gefuellt(&c).len(), eins.len(), "the same club twice is one club");
            angebot(&mut c, p, 2, 1);
            let zwei = gefuellt(&c);
            assert!(zwei.len() > eins.len() && zwei.iter().any(|t| t.contains(&a) && t.contains(&b)), "presse{sp}: {zwei:?}");
        }
        c.world.day += 60;
        assert!(c.interessenten(p).is_empty(), "old offers no longer count");
    }
    /// The full name stands once in a question: in the lead-in, then the surname.
    #[test]
    fn voller_name_nur_einmal() {
        for (n, kurz) in [("Kai Havertz", "Havertz"), ("Virgil van Dijk", "van Dijk"), ("Vinícius Júnior", "Vinícius Júnior"), ("Neymar", "Neymar")] { assert_eq!(crate::spielername::kurz(n, 0), kurz); }
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        let p = c.squad()[3];
        c.world.players[p].name = "Kai Havertz".into();
        let mut kurz = 0;
        for i in 0..60 { let q = c.frage_text("neuzugang", Some(p), None, &i.to_string()).unwrap(); assert!(q.matches("Kai Havertz").count() <= 1, "{q}"); kurz += (q.matches("Havertz").count() == 2) as u32; }
        assert!(kurz > 0);
    }
    /// An open question of this kind in a save is replaced on loading, in a conference and in an interview; one with a
    /// real offer behind it stays, and so do the effects of the answers given.
    #[test]
    fn offene_abwerbefrage_wird_ersetzt() {
        let datei = std::env::temp_dir().join(format!("calciom-abwerben-{}.json", std::process::id()));
        let laden = |c: &crate::game::Career| { std::fs::write(&datei, serde_json::to_vec(c).unwrap()).unwrap(); let c = crate::game::load(&datei); let _ = std::fs::remove_file(&datei); c.unwrap() };
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day = 100;
        c.world.day = c.next_match().unwrap().day; // a conference before a match is over with that match's day (vorgang.rs)
        let p = c.squad()[3];
        c.world.players[p].joined = c.abs() - 7;
        let frage = |thema: &str, j: u8| PressQ { q: "Clubs are queuing up.".into(), answers: vec![("Yes.".into(), 10)], post: false, thema: thema.into(), journalist: j, bezug: Some(p), rest: vec![], summe: [1.0, 0.0, 0.0, 0.0] };
        c.press = Some(frage("zusage_spieler", 0));
        let q = laden(&c).press.unwrap();
        assert!(q.thema == "standard" && q.bezug.is_none() && q.answers.len() >= 3 && q.summe[0] == 1.0, "{}", q.q);
        // the next question of the conference moves up
        let mut erste = frage("geruecht", 0);
        erste.rest = vec![PressQ { q: "New here?".into(), thema: "neuzugang".into(), ..frage("", 0) }, frage("zusage_spieler", 0)];
        c.press = Some(erste);
        let q = laden(&c).press.unwrap();
        assert!(q.q == "New here?" && q.rest.is_empty() && q.summe[0] == 1.0);
        // an interview
        c.interview_starten("Sendung".into(), 0);
        c.press = Some(frage("geruecht", GASTGEBER));
        let d = laden(&c);
        let q = d.press.unwrap();
        assert!(d.me.sendung_aktiv.is_some() && q.journalist == GASTGEBER && q.bezug.is_none() && q.q.starts_with("Sendung: ") && q.answers.len() >= 3, "{}", q.q);
        // a real offer: the question stays
        c.me.sendung_aktiv = None;
        c.world.players[p].joined = 0;
        angebot(&mut c, p, 1, 1);
        c.press = Some(frage("zusage_spieler", 0));
        assert_eq!(laden(&c).press.unwrap().q, "Clubs are queuing up.");
    }
    /// The first own league matches played with these scores (own goals first), the day after the last of them.
    fn gespielt(c: &mut crate::game::Career, stand: &[(i8, i8)]) {
        let (l, own) = (c.league(), c.own);
        let mut fx: Vec<usize> = (0..c.world.leagues[l].fixtures.len()).filter(|&i| { let f = &c.world.leagues[l].fixtures[i]; f.h == own || f.a == own }).collect();
        fx.sort_by_key(|&i| c.world.leagues[l].fixtures[i].day);
        for (&i, &(g, k)) in fx.iter().zip(stand) {
            let f = &mut c.world.leagues[l].fixtures[i];
            (f.hg, f.ag) = if f.h == own { (g as _, k as _) } else { (k as _, g as _) };
            c.world.day = f.day + 1;
        }
        c.press = None;
    }
    /// An interview from the first to the last answer: the questions in their order.
    fn durchspielen(c: &mut crate::game::Career, name: &str, art: u8, antwort: usize) -> Vec<crate::game::PressQ> {
        c.interview_starten(name.into(), art);
        let mut v = vec![];
        while let Some(q) = c.press.clone() { c.answer_press(Some(antwort.min(q.answers.len() - 1))); v.push(q); assert!(v.len() < 20); }
        v
    }
    /// Fabian 23.12.: an accepted invitation is a real conversation: as long as the medium, each topic once, only what
    /// the save gives, and questions that suit the medium.
    #[test]
    fn interview_laenge_und_themen_je_medium() {
        for (art, von, bis) in [(0u8, 6, 8), (1, 7, 9), (2, 4, 6), (3, 3, 4)] {
            let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
            gespielt(&mut c, &[(1, 0), (2, 2), (0, 1), (1, 1), (3, 1)]);
            let v = durchspielen(&mut c, "Sendung", art, 0);
            assert!((von..=bis).contains(&v.len()), "{}: {} questions {:?}", MEDIEN[art as usize], v.len(), v.iter().map(|q| &q.thema).collect::<Vec<_>>());
            let liste = crate::regeln::wert("medien", &format!("interview.{}.themen", MEDIEN[art as usize]));
            let erlaubt: Vec<&str> = liste.as_array().unwrap().iter().filter_map(|x| x.as_str()).collect();
            let themen: Vec<&str> = v.iter().map(|q| q.thema.as_str()).filter(|t| *t != "nachfrage").collect();
            for (i, t) in themen.iter().enumerate() { assert!(erlaubt.contains(t) && !themen[..i].contains(t), "{t} in {themen:?}"); }
            // nothing without a reason: no run, no board trouble, no contract running out in this save
            for t in ["serie_gut", "serie_schlecht", "geruecht", "formkrise"] { assert!(!themen.contains(&t), "{t}"); }
            assert!(v.iter().all(|q| q.journalist == GASTGEBER && q.answers.len() >= 3 && q.answers.iter().all(|a| !a.0.is_empty())));
            assert!(c.me.sendung_aktiv.is_none() && !c.me.letzte_wirkung.is_empty(), "a summary at the end");
            assert!(c.me.aussagen.len() == 1 && c.feed.first().is_some_and(|n| n.text.contains(&c.me.aussagen[0].2)), "the headline quotes an answer that was given");
        }
        // every topic of every medium has its questions and answers
        for m in MEDIEN { for t in crate::regeln::wert("medien", &format!("interview.{m}.themen")).as_array().unwrap() {
            let t = t.as_str().unwrap();
            assert!(presse()["fragen"][t].as_array().is_some_and(|v| v.len() >= 4), "{t}");
            for ton in crate::regeln::wert("medien", &format!("toene.{t}")).as_array().unwrap() { assert!(presse()["antworten_thema"][t][ton.as_str().unwrap()].as_array().is_some_and(|v| v.len() >= 2), "{t} {ton}"); }
        } }
    }
    /// A topic exists only while there is a reason for it, and what the press asked is not asked again on television.
    #[test]
    fn interview_themen_aus_der_lage() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        let hat = |c: &crate::game::Career, t: &str| c.themen_interview().iter().any(|x| x.0 == t);
        assert!(!hat(&c, "letztes_spiel") && !hat(&c, "tabelle") && !hat(&c, "trainervertrag"));
        gespielt(&mut c, &[(1, 0), (2, 0), (1, 0), (3, 1)]);
        assert!(hat(&c, "letztes_spiel") && hat(&c, "tabelle") && hat(&c, "serie_gut") && !hat(&c, "serie_schlecht"));
        c.mensch.vertrag_bis = c.abs() + 100;
        assert!(hat(&c, "trainervertrag"));
        let p = c.squad()[4];
        c.world.players[p].last = vec![8.0, 7.9, 8.1];
        assert!(hat(&c, "topform"));
        c.world.players[p].joined = c.abs();
        let q = c.press_question(false);
        assert!(themen_von(&q).contains(&("neuzugang".into(), Some(p))));
        assert!(!hat(&c, "neuzugang"), "one memory for the press room and the interviews");
    }
    /// Something new opens a topic again: a second injury after he was fit, a player signed once more.
    #[test]
    fn neuer_anlass_neue_frage() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        let p = c.squad()[2];
        c.world.players[p].ps.rolle = 1;
        let gefragt = |c: &mut crate::game::Career, t: &str| themen_von(&c.press_question(false)).contains(&(t.to_string(), Some(p)));
        c.world.players[p].inj = 60;
        assert!(gefragt(&mut c, "ausfall"));
        c.world.day += 30;
        assert!(!gefragt(&mut c, "ausfall"), "the same injury");
        c.world.players[p].inj = 0;
        assert!(!gefragt(&mut c, "ausfall"));
        c.world.players[p].inj = 40;
        assert!(gefragt(&mut c, "ausfall"), "a new injury");
        c.world.players[p].joined = c.abs();
        c.me.themen.push(("neuzugang".into(), c.abs()));
        assert!(!gefragt(&mut c, "neuzugang"), "an older save has already asked about him");
        c.world.day += 10;
        assert!(!gefragt(&mut c, "neuzugang"));
        c.world.players[p].joined = c.abs();
        assert!(gefragt(&mut c, "neuzugang"));
    }
    /// A long interview does not count more than a short one with the same answers, and never above the cap.
    #[test]
    fn interview_wirkung_gedeckelt() {
        let wirkung = |n: u8, je: f32| {
            let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
            (c.media, c.fans, c.mensch.vorstand) = (50.0, 50.0, 50.0);
            c.me.sendung_stand.gestellt = n;
            c.sendung_ende("Sendung".into(), 1.5, [je * n as f32, 0.0, je * n as f32, 0.0], "x".into(), "lob");
            (c.media - 50.0, c.fans - 50.0)
        };
        let (vier, acht) = (wirkung(4, 0.5), wirkung(8, 0.5));
        assert!(vier.0 > 0.0 && (vier.0 - acht.0).abs() < 1e-3 && (vier.1 - acht.1).abs() < 1e-3, "{vier:?} {acht:?}");
        let viel = wirkung(9, 5.0);
        assert!(viel.0 <= 8.0 + 1e-3 && viel.1 <= 8.0 + 1e-3, "{viel:?}");
    }
    /// Accept, wait two days, talk: through the real day step, also when a match follows the next day. A show left open
    /// ends with the next press conference and does not lend it its reach.
    #[test]
    fn interview_kommt_im_tageslauf() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        while c.next_match().unwrap().day > c.world.day + 3 { c.ultimatum = None; c.press = None; c.end_day().unwrap(); }
        c.me.sendung_angebot = Some(("Sendung".into(), 0));
        c.sendung_antwort("zusage");
        let mut da = false;
        for _ in 0..8 {
            c.ultimatum = None;
            if c.today_match().is_some() { c.press = None; let r = c.prepare_match(None); c.apply_own_match(r); }
            if c.press.as_ref().is_some_and(|q| q.journalist == GASTGEBER) { da = true; break; }
            c.end_day().unwrap();
        }
        assert!(da && c.me.sendung_aktiv.is_some());
        c.answer_press(Some(0));
        let m = c.media;
        c.presse_neu(false);
        assert!(c.me.sendung_aktiv.is_none() && c.media < m && c.press.as_ref().is_some_and(|q| q.journalist != GASTGEBER));
    }
    /// Saving in the middle of an interview and loading goes on at the same question; a save from before 23.12. loads,
    /// and its open show about a match nobody played starts anew.
    #[test]
    fn interview_speichern_und_alte_spielstaende() {
        let datei = std::env::temp_dir().join(format!("calciom-interview-{}.json", std::process::id()));
        let laden = |v: &serde_json::Value| { std::fs::write(&datei, serde_json::to_vec(v).unwrap()).unwrap(); let c = crate::game::load(&datei); let _ = std::fs::remove_file(&datei); c.unwrap() };
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        c.interview_starten("Sendung".into(), 1);
        for _ in 0..3 { c.answer_press(Some(0)); }
        let d = laden(&serde_json::to_value(&c).unwrap());
        let (a, b) = (c.press.as_ref().unwrap(), d.press.as_ref().unwrap());
        assert!(a.q == b.q && a.rest.len() == b.rest.len() && a.summe == b.summe && d.me.sendung_stand.gestellt == 3);
        let mut d = d;
        while d.press.is_some() { d.answer_press(Some(0)); }
        assert!(d.me.sendung_aktiv.is_none());
        // the save of 22.12.: no `sendung_stand`, two kinds of show, topics without a player, the wrong question open
        let mut v = serde_json::to_value(&c).unwrap();
        let me = v["me"].as_object_mut().unwrap();
        me.remove("sendung_stand");
        me.insert("sendung_zuletzt".into(), serde_json::json!([0, 154]));
        me.insert("themen".into(), serde_json::json!([["neuzugang", 3], ["remis", 5]]));
        me.insert("sendung_aktiv".into(), serde_json::json!(["Sendung", 0.8]));
        v["press"] = serde_json::json!({"q": "Another draw, . Who was better?", "answers": [["x", 0]], "post": true, "thema": "remis", "journalist": 0});
        let mut e = laden(&v);
        let q = e.press.clone().expect("the interview");
        assert!(q.journalist == GASTGEBER && !themen_von(&q).iter().any(|x| x.0 == "remis" || x.0 == "letztes_spiel"));
        while e.press.is_some() { e.answer_press(Some(0)); }
        // without a show a conference about no match closes
        v["me"]["sendung_aktiv"] = serde_json::Value::Null;
        assert!(laden(&v).press.is_none());
    }
    /// Community report 25.12.: "The win lifts you to 4." and "Three points against Newcastle United" after a cup
    /// semi-final. Around a cup match nobody talks about points, the table or the league, in every language.
    #[test]
    fn pokalspiel_ohne_punkte_und_tabelle() {
        // the words of points, table and league per language; idioms that only look like it are taken out first
        let sprachen: [(&str, &[&str]); 7] = [
            ("", &["Punkt", "Tabelle", "Liga"]), (".en", &["point", " table", "league"]), (".es", &["punto", "clasificación", "la tabla", "la liga"]),
            (".fr", &["point", "classement", "championnat"]), (".it", &["punto", "punti", "classifica", "campionato"]),
            (".pt", &["ponto", "classificação", "campeonato"]), (".el", &["βαθμ", "πρωτάθλημα"]),
        ];
        for (sp, worte) in sprachen {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{}/assets/texte/presse{sp}.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
            for thema in ["sieg", "niederlage", "remis", "standard"] {
                let mut beutel = vec![(format!("frage:{thema}"), &v["fragen"][thema]), (format!("einleitung:{thema}"), &v["einleitung"][thema])];
                for (ton, x) in v["antworten_thema"][thema].as_object().unwrap() { beutel.push((format!("antwort:{thema}:{ton}"), x)); }
                for (bag, texte) in beutel {
                    let liga = NUR_LIGA.iter().find(|x| x.0 == bag).map_or(&[][..], |x| x.1);
                    let frei: Vec<&str> = texte.as_array().unwrap().iter().enumerate().filter(|(i, _)| !liga.contains(i)).map(|x| x.1.as_str().unwrap()).collect();
                    assert!(!frei.is_empty(), "presse{sp} {bag}: nothing left for a cup match");
                    for t in frei {
                        let rein = t.replace("turning point", "").replace("punto de inflexión", "");
                        assert!(!worte.iter().chain(&["{platz}", "{punkte}"]).any(|w| rein.contains(w)), "presse{sp} {bag}: {t}");
                    }
                }
            }
        }
        // the same career after a league win and after a cup win: only the first one hears about points and the table
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        gespielt(&mut c, &[(1, 0)]);
        let gezogen = |c: &mut crate::game::Career, thema: &str, bag: &str, liste: &serde_json::Value| -> std::collections::HashSet<usize> {
            let l = liste.as_array().unwrap().clone();
            // every one drawn: the bag itself starts again once all were used, and then remembers only the last ones
            (0..l.len()).filter_map(|k| { c.text_aus(bag, &l, thema, None, &k.to_string()); c.me.zuletzt.iter().rev().find(|x| x.0 == bag).map(|x| x.1) }).collect()
        };
        assert!(!c.um_pokal("sieg") && gezogen(&mut c, "sieg", "einleitung:sieg", &presse()["einleitung"]["sieg"]).contains(&10));
        // the league opponent as cup opponent: a match against an amateur club is no own match day
        let (own, tag, gegner) = (c.own, c.world.day, c.letztes_spiel().unwrap().0);
        let ci = c.world.cups.iter().position(|x| x.kind == 0 && !x.fx.is_empty()).expect("a national cup");
        let f = &mut c.world.cups[ci].fx[0].f;
        (f.h, f.a, f.hg, f.ag, f.day) = (own, gegner, 1, 0, tag);
        assert!(c.um_pokal("sieg"));
        c.me.zuletzt.clear();
        for (bag, liste) in [("einleitung:sieg", &presse()["einleitung"]["sieg"]), ("frage:sieg", &presse()["fragen"]["sieg"]), ("antwort:sieg:kritik", &presse()["antworten_thema"]["sieg"]["kritik"])] {
            let g = gezogen(&mut c, "sieg", bag, liste);
            let liga = NUR_LIGA.iter().find(|x| x.0 == bag).unwrap().1;
            assert!(!g.is_empty() && g.iter().all(|i| !liga.contains(i)), "{bag}: {g:?}");
        }
        // before a match the next one counts
        let f = &mut c.world.cups[ci].fx[0].f;
        (f.hg, f.ag) = (-1, -1);
        assert!(c.um_pokal("standard") && !c.um_pokal("sieg"));
    }
    /// Every question, lead-in and answer in every language, before the first match and after a draw, two draws, wins and
    /// defeats: filled in completely, or not asked at all.
    #[test]
    fn fragen_ohne_leere_platzhalter() {
        fn flach(v: &serde_json::Value, aus: &mut Vec<String>) { match v { serde_json::Value::String(s) => aus.push(s.clone()), serde_json::Value::Array(a) => a.iter().for_each(|x| flach(x, aus)), serde_json::Value::Object(o) => o.values().for_each(|x| flach(x, aus)), _ => {} } }
        let lagen: [&[(i8, i8)]; 5] = [&[], &[(1, 1)], &[(1, 1), (0, 0)], &[(1, 0), (2, 0), (3, 1)], &[(0, 1), (1, 2)]];
        let mut karrieren: Vec<crate::game::Career> = lagen.iter().map(|l| { let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test"); gespielt(&mut c, l); c.me.sendung_stand.zitat = "Ein Satz.".into(); c }).collect();
        let en: serde_json::Value = serde_json::from_str(include_str!("../assets/texte/presse.en.json")).unwrap();
        let mut fehler = vec![];
        for sp in ["", ".en", ".es", ".fr", ".it", ".el", ".pt"] {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{}/assets/texte/presse{sp}.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
            for teil in ["fragen", "einleitung", "antworten_thema", "nachfrage", "einleitung_medium", "fragen_medium"] {
                for (thema, x) in v[teil].as_object().unwrap() {
                    let mut texte = vec![];
                    flach(x, &mut texte);
                    for (l, c) in karrieren.iter_mut().enumerate() {
                        let p = Some(c.squad()[0]);
                        let werte = c.platzhalter_werte(thema, p);
                        for t in &texte {
                            let Some(f) = fuellen(t, &werte) else { continue };
                            let schlecht = f.is_empty() || f.contains(['{', '}']) || f.contains("  ") || [", .", ",.", " .", " ,", ", :", "::", "..", "()"].iter().any(|z| f.contains(z)) || f.starts_with(['.', ',', ':', ' ']);
                            if schlecht { fehler.push(format!("presse{sp} {teil}.{thema} [{l}]: {f}")); }
                            if l == 0 && ["{gegner}", "{ergebnis}"].iter().any(|z| t.contains(z)) && thema != "standard" { fehler.push(format!("presse{sp} {teil}.{thema}: about a match nobody played: {f}")); }
                            if l != 2 && t.contains("{remisserie}") { fehler.push(format!("presse{sp} {thema} [{l}]: no run of draws: {f}")); }
                        }
                    }
                }
            }
            // the interview texts are complete in every language
            for teil in ["nachfrage", "einleitung_medium", "fragen_medium", "antworten_thema", "fragen"] {
                let (mut a, mut b) = (vec![], vec![]);
                for t in en[teil].as_object().unwrap().keys().filter(|t| !en["einleitung"].as_object().unwrap().contains_key(*t)) { flach(&en[teil][t], &mut a); flach(&v[teil][t], &mut b); }
                if a.len() != b.len() || b.iter().any(|x| x.trim().is_empty()) { fehler.push(format!("presse{sp} {teil}: {} of {} texts", b.iter().filter(|x| !x.trim().is_empty()).count(), a.len())); }
            }
        }
        // the right match: opponent and score of the last one, the next one before a match
        let c = &karrieren[1];
        let letztes = c.letztes_spiel().unwrap();
        let w = c.platzhalter_werte("letztes_spiel", None);
        assert_eq!(fuellen("{gegner} {ergebnis}", &w).unwrap(), format!("{} 1:1", c.world.clubs[letztes.0].name));
        let f = c.next_match().unwrap();
        assert_eq!(fuellen("{gegner}", &c.platzhalter_werte("standard", None)).unwrap(), c.world.clubs[if f.h == c.own { f.a } else { f.h }].name);
        assert!(fehler.is_empty(), "{} Befunde:\n{}", fehler.len(), fehler.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
    }
    #[test]
    fn sendung_einladung_und_auftritt() {
        let w = crate::world::testwelt(7);
        let mut c = crate::game::Career::new(w, 0, "Test");
        c.me.sendung_angebot = Some(("Rasenfunk".into(), 1));
        c.sendung_antwort("zusage");
        assert!(c.me.sendung.is_some());
        c.world.day += 3;
        if c.today_match().is_some() { c.world.day += 1; }
        c.sendung_tag();
        let q = c.press.clone().expect("the show starts as a press scene");
        assert!(q.q.starts_with("Rasenfunk") && !q.rest.is_empty());
        let f0 = c.fans;
        while c.press.is_some() { c.answer_press(Some(0)); }
        assert!(c.me.sendung_aktiv.is_none() && (c.fans - f0).abs() <= 8.0 + 1e-3);
    }
    #[test]
    fn dementiertes_geruecht_kommt_nicht_wieder() {
        let w = crate::world::testwelt(7);
        let mut c = crate::game::Career::new(w, 0, "Test");
        let p = c.squad()[0];
        c.geruecht(p, true);
        let n = c.me.geruechte.len();
        c.geruecht_antwort(p, "dementieren");
        c.world.day += 1;
        c.geruecht(p, true);
        assert_eq!(c.me.geruechte.len(), n, "no new rumour the day after a denial");
    }
    /// Kai 27.12.: Real Madrid and PSG were linked with players far below their level; nobody fits means no rumour.
    #[test]
    fn interesse_nur_von_passenden_vereinen() {
        let mut c = crate::game::Career::new(crate::world::testwelt(7), 0, "Test");
        let (own, p) = (c.own, c.squad()[0]);
        c.world.clubs[own].rep = 0.0;
        for k in c.world.clubs.iter_mut() { k.balance = 1e9; }
        // whoever is asked: the club found is never far above him in strength, however famous the others are
        let mut gefunden = 0;
        for ovr in (45..100).step_by(5) {
            c.world.players[p].ovr = ovr as f32;
            if let Some(k) = c.plausibler_interessent(p) { gefunden += 1; assert!(c.world.clubs[k].level - ovr as f32 <= 5.0, "{ovr}: {}", c.world.clubs[k].level); }
        }
        assert!(gefunden > 0 && c.plausibler_interessent(p).is_some(), "a world star is still wanted");
        c.world.players[p].ovr = 5.0;
        assert_eq!(c.plausibler_interessent(p), None);
    }
    #[test]
    fn varianten_wiederholen_sich_nicht() {
        let w = crate::world::testwelt(7);
        let mut c = crate::game::Career::new(w, 0, "Test");
        let mut alt = usize::MAX;
        // a bag: five picks in a row are five different ones
        let erste: std::collections::HashSet<usize> = (0..5).map(|k| { c.world.day += 1; c.variante("beutel", 5, &k.to_string()) }).collect();
        assert_eq!(erste.len(), 5, "no repeat until the bag is empty");
        for k in 0..30 { let i = c.variante("probe", 5, &k.to_string()); assert!(i < 5 && i != alt, "{i} twice"); alt = i; c.world.day += 1; }
        // press conferences in a row do not open with the same question
        let a = c.press_question(false).q;
        let b = c.press_question(false).q;
        assert_ne!(a, b);
    }
    use super::*;
    #[test]
    fn medium_wechselt_je_aufruf() {
        // why the blog stores an outlet once (presse.rs webblog): asked again, the shuffle bag names another one
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let own = c.club().name.clone();
        let h = format!("{own} gewinnt");
        let v: std::collections::HashSet<String> = (0..4).map(|_| c.medium_fuer(&h, "")).collect();
        assert!(v.len() > 1, "the same article gets different outlets: never pick it per frame");
    }
    #[test]
    fn assistent_beantwortet_die_ganze_konferenz() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let mut pq = c.press_question(false);
        let zweite = c.press_question(true);
        pq.rest = vec![zweite.clone(), zweite];
        c.press = Some(pq);
        c.presse_assistent();
        assert!(c.press.is_none(), "no question of the conference stays open");
    }
    #[test]
    fn pressekonferenz_vier_fragen_und_deckel() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let pq = c.press_question(false);
        let n = 1 + pq.rest.len();
        assert!(n >= 1 && n <= 4);
        c.press = Some(pq);
        let m0 = c.media;
        for _ in 0..n { let i = c.press.as_ref().map(|p| p.answers.iter().position(|a| a.1 % 10 == 0).unwrap_or(0)).unwrap(); c.answer_press(Some(i)); }
        assert!(c.press.is_none());
        assert!((c.media - m0).abs() <= 6.0 + 1e-3, "at most ±6 per target and conference");
        // not attending costs media 3
        c.press = Some(c.press_question(false));
        let m1 = c.media;
        c.answer_press(None);
        assert!((c.media - (m1 - 3.0)).abs() < 1e-3);
    }
    #[test]
    fn fans_transfer_und_proteste() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let u = c.umsatz_prognose();
        c.fans_transfer(u, true);
        assert_eq!(c.me.fan_transfer, 15.0, "capped at 15");
        c.fans_monat();
        assert!((c.me.fan_transfer - 12.0).abs() < 1e-3, "decays to 80 %");
        let (fans, medien) = (c.fans, c.media);
        let _ = fans;
        c.fanaktion(0).unwrap();
        assert!(c.fanaktion(0).is_err(), "locked");
        assert!(c.media > medien);
        assert_eq!(c.protest_stufe(), 0);
    }
}

/// Preview: two clubs have made an offer for our best player, and the press asks whether he stays (five answers).
pub fn probe_abwerben(c: &mut Career) {
    let Some(p) = c.squad().into_iter().max_by(|&a, &b| c.world.players[a].ovr.total_cmp(&c.world.players[b].ovr)) else { return };
    c.world.players[p].joined = 0;
    let (own, abs) = (c.own, c.abs());
    let andere: Vec<usize> = c.world.leagues[c.league()].teams.iter().copied().filter(|&t| t != own).take(2).collect();
    for k in andere { let n = c.world.clubs[k].name.clone(); c.msg(2, &n, &n, "", Action::TransferOffer { pid: p, club: k, fee: c.world.players[p].value }); }
    c.me.geruechte = vec![(p, abs, true, false)];
    c.me.themen.clear();
    let q = c.press_question(false);
    c.press = Some(q);
    while c.press.as_ref().is_some_and(|q| q.thema != "zusage_spieler") { c.answer_press(Some(0)); }
}
/// An outlet of the own country that gives interviews of this kind (preview).
pub fn probe_sendung(c: &Career, art: usize) -> String {
    let land = land_kuerzel(&c.world.leagues[c.league()].land);
    pool_eintraege().iter().find(|e| e.1 == land && medienart(e) == Some(art)).map_or(MEDIEN[art % MEDIEN.len()].to_string(), |e| e.0.clone())
}
/// The key of the memory `Medien::themen`.
fn thema_key(thema: &str, p: Option<usize>) -> String { p.map_or(thema.to_string(), |p| format!("{thema}:{p}")) }
/// Press texts about points, the table or the league, by bag: not around a cup match (community report 25.12.: "The win
/// lifts you to 4." after a League Cup semi-final). The lists of all languages have the same order.
const NUR_LIGA: &[(&str, &[usize])] = &[
    ("frage:sieg", &[4, 17, 18]), ("frage:remis", &[0, 1, 2, 6, 11]), ("frage:standard", &[1, 14, 19]), // roh
    ("einleitung:sieg", &[2, 4, 5, 10]), ("einleitung:niederlage", &[2, 4, 8]), ("einleitung:remis", &[1, 5, 7, 8, 9]), ("einleitung:standard", &[2, 3, 7]), ("einleitung:serie_gut", &[3]), // roh
    ("antwort:sieg:kritik", &[1]), ("antwort:remis:ehrlich", &[0, 2]), ("antwort:remis:kaempferisch", &[0, 1, 2]), ("antwort:remis:kritik", &[0]), // roh
    ("antwort:standard:ehrlich", &[1]), ("antwort:standard:kaempferisch", &[0]), ("antwort:standard:diplomatisch", &[2]), ("antwort:neuzugang_tor:diplomatisch", &[0]), // roh
];
/// `s` with its placeholders filled; None when one of them has no value now or is unknown.
fn fuellen(s: &str, werte: &[(&'static str, String)]) -> Option<String> {
    if werte.iter().any(|(k, w)| w.is_empty() && s.contains(k)) { return None; }
    let offen = werte.iter().fold(s.to_string(), |a, (k, _)| a.replace(k, ""));
    (!offen.contains('{')).then(|| werte.iter().fold(s.to_string(), |a, (k, w)| a.replace(k, w)))
}
/// A sentence can start with a day ("yesterday the coach said …").
pub(crate) fn gross(s: &str) -> String { let mut z = s.chars(); z.next().map(|c| c.to_uppercase().collect::<String>() + z.as_str()).unwrap_or_default() }
/// Is the quote about the league: an answer on the season target or the table? Known by its text, so also in older saves.
fn liga_aussage(zitat: &str) -> bool {
    let p = presse();
    let antworten = ["zusage_ziel", crate::id("tabelle")].into_iter().filter_map(|t| p["antworten_thema"][t].as_object()).flat_map(|o| o.values()).filter_map(|v| v.as_array()).flatten();
    antworten.chain([&p["zusage_antwort"]["zusage_ziel"]]).filter_map(|v| v.as_str()).any(|s| {
        // the text around the placeholders, piece by piece
        let mut rest = zitat;
        s.split('{').map(|t| t.split_once('}').map_or(t, |x| x.1)).all(|t| rest.find(t).map(|i| rest = &rest[i + t.len()..]).is_some())
    })
}
/// A quote of at most `max` characters, cut after a whole word.
fn kurz(s: &str, max: usize) -> String {
    if s.chars().count() <= max { return s.to_string(); }
    let a: String = s.chars().take(max - 1).collect();
    a.rsplit_once(' ').map_or(a.as_str(), |x| x.0).trim_end_matches([',', ' ']).to_string() + "…"
}
#[test]
fn zitat_endet_mit_ganzem_wort() {
    assert_eq!(kurz("hoy no había para más", 12), "hoy no…"); // roh
    assert_eq!(kurz("Vale", 12), "Vale"); // roh
}
/// The kind of interview an entry of the media pool gives (index of MEDIEN); radio stations by their name.
fn medienart(e: &(String, String, String, String)) -> Option<usize> {
    let radio = || e.0.to_lowercase().contains("radio") || pool_schlagworte().get(&e.0).is_some_and(|t| t.iter().any(|x| x == "radio")); // roh
    match e.2.as_str() { "tv_radio" => Some(if radio() { 3 } else { 0 }), "podcast" | "youtube" => Some(1), "zeitung" | "magazin" => Some(2), _ => None }
}

/// The press pool (pesm/core/config/story/medienpool.json): (name, country code, tone) of 175 outlets.
/// Every entry of medienpool.json with its kind: (name, country, typ, tone).
pub fn pool_eintraege() -> &'static Vec<(String, String, String, String)> {
    static P: std::sync::OnceLock<Vec<(String, String, String, String)>> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(&crate::pakete::oder("medienpool.json", include_str!("../assets/inhalt/pesm/core/config/story/medienpool.json"))).expect("medienpool.json");
        v["medien"].as_array().map(|a| a.iter().map(|m| (m["name"].as_str().unwrap_or("").to_string(), m["land"].as_str().unwrap_or("").to_string(), m["typ"].as_str().unwrap_or("").to_string(), m["ton"].as_str().unwrap_or("").to_string())).filter(|m| !m.0.is_empty()).collect()).unwrap_or_default()
    })
}
/// The outlet a real reporter works for ("medium" in medienpool.json), checked by hand.
pub fn pool_medium(name: &str) -> Option<String> {
    static P: std::sync::OnceLock<std::collections::HashMap<String, String>> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(&crate::pakete::oder("medienpool.json", include_str!("../assets/inhalt/pesm/core/config/story/medienpool.json"))).expect("medienpool.json");
        v["medien"].as_array().map(|a| a.iter().filter_map(|m| Some((m["name"].as_str()?.to_string(), m["medium"].as_str()?.to_string()))).collect()).unwrap_or_default()
    }).get(name).cloned()
}
/// Beats a journalist can have (medien.toml journalist.fach).
pub const FAECHER: [&str; 5] = ["transfers", "taktik", "interna", "meinung", "spieler"];
/// Keywords of the media pool entries, lower case, by name.
fn pool_schlagworte() -> &'static std::collections::HashMap<String, Vec<String>> {
    static P: std::sync::OnceLock<std::collections::HashMap<String, Vec<String>>> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(&crate::pakete::oder("medienpool.json", include_str!("../assets/inhalt/pesm/core/config/story/medienpool.json"))).expect("medienpool.json");
        v["medien"].as_array().map(|a| a.iter().map(|m| (m["name"].as_str().unwrap_or("").to_string(), m["tags"].as_array().map(|t| t.iter().filter_map(|x| x.as_str()).map(|x| x.to_lowercase()).collect()).unwrap_or_default())).collect()).unwrap_or_default()
    })
}
/// The country code of an outlet or reporter of the media pool ("" when unknown).
pub fn pool_land(name: &str) -> &'static str { pool_eintraege().iter().find(|e| e.0 == name).map_or("", |e| e.1.as_str()) }
pub fn medienpool() -> &'static Vec<(String, String, String)> {
    static P: std::sync::OnceLock<Vec<(String, String, String)>> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(&crate::pakete::oder("medienpool.json", include_str!("../assets/inhalt/pesm/core/config/story/medienpool.json"))).expect("medienpool.json");
        v["medien"].as_array().map(|a| a.iter().map(|m| (m["name"].as_str().unwrap_or("").to_string(), m["land"].as_str().unwrap_or("").to_string(), m["ton"].as_str().unwrap_or("").to_string())).filter(|m| !m.0.is_empty()).collect()).unwrap_or_default()
    })
}
/// The press pool with the layout of the web blog: (name, country code, layout). Reporters are people, not outlets.
pub fn medienpool_voll() -> &'static Vec<(String, String, String)> {
    static P: std::sync::OnceLock<Vec<(String, String, String)>> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(&crate::pakete::oder("medienpool.json", include_str!("../assets/inhalt/pesm/core/config/story/medienpool.json"))).expect("medienpool.json");
        v["medien"].as_array().map(|a| a.iter().filter_map(|m| {
            let (typ, ton, land) = (m["typ"].as_str()?, m["ton"].as_str().unwrap_or(""), m["land"].as_str().unwrap_or(""));
            let layout = match (typ, ton) {
                ("reporter", _) => return None,
                ("daten_app", _) => "datenportal",
                ("zeitung", "boulevard") => if land == "GB" { "tabloid_en" } else { "boulevard" },
                ("tv_radio", _) => "tv",
                ("podcast" | "youtube", _) => "podcast",
                ("vereinsmedium", _) => "verein",
                ("portal" | "magazin", "taktik" | "investigativ") | ("portal", "insider") => "analyse",
                ("magazin", _) => "fachmagazin",
                ("zeitung", "fankultur") => if land == "GB" { "serioes" } else { "lokal" },
                _ => "serioes",
            };
            Some((m["name"].as_str()?.to_string(), land.to_string(), layout.to_string()))
        }).collect()).unwrap_or_default()
    })
}
/// The core of a club name for a local paper ("Hertha BSC" → "Hertha", "FC Bayern München" → "Bayern München").
pub fn kern_name(n: &str) -> String {
    let weg = ["FC", "SC", "SV", "VfB", "VfL", "TSG", "1.", "BSC", "AFC", "CF", "SSC", "AS", "AC", "SL", "CD", "RCD", "UD", "SD", "FK", "SK", "BV", "Borussia", "Eintracht", "Hertha"];
    let teile: Vec<&str> = n.split_whitespace().filter(|t| !weg.contains(t) || *t == "Hertha" || *t == "Borussia" || *t == "Eintracht").collect(); // roh
    if teile.is_empty() { n.to_string() } else { teile.join(" ") }
}
/// Country code of the press pool for a league country (display name, German or English).
pub fn land_kuerzel(land: &str) -> &'static str {
    match land {
        "England" | "Wales" => "GB", "Schottland" | "Scotland" => "SC", "Deutschland" | "Germany" => "DE", "Spanien" | "Spain" => "ES", "Italien" | "Italy" => "IT",
        "Frankreich" | "France" => "FR", "Portugal" => "PT", "Österreich" | "Austria" => "AT", "Schweiz" | "Switzerland" => "CH", "Niederlande" | "Netherlands" => "NL",
        "Türkei" | "Turkey" => "TR", "Brasilien" | "Brazil" => "BR", "Argentinien" | "Argentina" => "AR", "Belgien" | "Belgium" => "BE", "Mexiko" | "Mexico" => "MX",
        "Japan" => "JP", "USA" => "US", "Saudi-Arabien" | "Katar" | "VAE" | "Saudi Arabia" | "Qatar" => "ME",
        _ => "INT",
    }
}

#[cfg(test)]
mod spieler_wirkung_tests {
    use crate::game::*;
    /// Fabian 24.11.: what we say about a player at the podium hits him directly – praise lifts morale and form,
    /// criticism costs, stronger for a big ego.
    #[test]
    fn antwort_ueber_spieler_wirkt_direkt() {
        let w = crate::world::testwelt(4);
        let mut c = Career::new(w, 1, "Test");
        let p = c.squad()[5];
        let mut probe = |c: &mut Career, ton: u8| -> (f32, f32) {
            c.world.players[p].form = 0.0;
            c.world.players[p].morale = 50.0;
            let mut q = c.press_question(false);
            q.bezug = Some(p);
            q.rest.clear();
            q.answers = vec![("x".into(), ton)];
            c.press = Some(q);
            c.answer_press(Some(0));
            // morale moves through its "talk" driver: the newest entry is this answer
            (c.world.players[p].ps.gespr.last().map_or(0.0, |x| x.1), c.world.players[p].form)
        };
        let lob = crate::medien::TOENE.iter().position(|t| *t == "lob").unwrap() as u8;
        let kritik = crate::medien::TOENE.iter().position(|t| *t == "kritik").unwrap() as u8;
        let (ml, fl) = probe(&mut c, lob);
        let (mk, fk) = probe(&mut c, kritik);
        assert!(ml > mk && fl > fk, "praise {ml}/{fl} must beat criticism {mk}/{fk}");
        assert!(fl > 0.0 && fk < 0.0 && ml > 0.0 && mk < 0.0);
    }
}

#[cfg(test)]
mod fach_tests {
    /// Fabian 24.11.: a big first offer brings a press question; confirming excites the fans and lifts the asking
    /// price, every move in the talks lands in the inbox with the player attached.
    #[test]
    fn nachfrage_bei_grossem_angebot() {
        let w = crate::world::testwelt(9);
        let mut c = crate::game::Career::new(w, 0, "Test");
        c.world.day = 3;
        let lvl = c.club().level;
        let kand: Vec<usize> = (0..c.world.players.len()).filter(|&p| { let pl = &c.world.players[p]; pl.team >= 0 && pl.team != c.own as i32 && pl.ovr >= lvl + 1.0 && c.abgabe_kader_verstoss(p, pl.team as usize).is_none() }).collect();
        let (p, i) = kand.into_iter().find_map(|p| c.open_neg(p).ok().map(|i| (p, i))).expect("one is for sale");
        c.verhandlungstempo = 1;
        c.submit_neg(i);
        let m = c.inbox.iter().position(|m| matches!(&m.action, crate::game::Action::Wahl { art, .. } if art == &format!("nachfrage:{p}"))).expect("the press asks");
        let ask = c.negs[i].ask;
        let f0 = c.me.fan_aktion;
        assert!(!c.nachfrage_antwort(p, "bestaetigen").is_empty());
        assert!(c.negs[i].ask > ask && c.me.fan_aktion > f0);
        assert!(m < c.inbox.len());
        // not twice for the same player
        let n = c.inbox.len();
        c.presse_nachfrage(p);
        assert_eq!(c.inbox.len(), n);
        // the answer to the offer arrives as a message with the player and a way back to the talks
        for _ in 0..4 { let _ = c.end_day(); }
        assert!(c.inbox.iter().any(|m| m.spieler == vec![p] && m.art == "angebot"), "a move in the talks reaches the inbox");
    }
    /// Fabian 24.11.: a real reporter writes for his own outlet, not one drawn by tone; one without a checked outlet is
    /// replaced by an invented reporter in old saves. (The public copy has no real reporters: then only the second part.)
    #[test]
    fn echte_reporter_beim_richtigen_medium() {
        use crate::medien::{pool_eintraege, pool_medium, JOURNALISTEN};
        let mut c = crate::game::Career::new(crate::world::testwelt(4), 0, "Test");
        let echt = pool_eintraege().iter().find(|e| e.2 == "reporter" && pool_medium(&e.0).is_some()).map(|e| e.0.clone());
        let unsicher = pool_eintraege().iter().find(|e| e.2 == "reporter" && pool_medium(&e.0).is_none() && !JOURNALISTEN.contains(&e.0.as_str())).map(|e| e.0.clone());
        c.me.journalisten = vec![(echt.clone().unwrap_or_else(|| JOURNALISTEN[0].into()), 1, 0.0), (unsicher.clone().unwrap_or_else(|| JOURNALISTEN[1].into()), 0, 0.0)];
        c.me.blaetter = vec!["Rasenfunk".into(), "kicker".into()];
        c.blaetter_an();
        if let Some(e) = echt { assert_eq!(c.blatt(0), pool_medium(&e).unwrap()); }
        if let Some(u) = unsicher { assert_ne!(c.me.journalisten[1].0, u); }
    }
    /// Fabian 24.11.: journalists have beats; a transfer reporter asks the transfer questions.
    #[test]
    fn faecher_und_fragesteller() {
        let mut c = crate::game::Career::new(crate::world::testwelt(4), 0, "Test");
        c.me.journalisten = vec![("Lukas Brenner".into(), 1, 0.0), ("Jonas Feldmann".into(), 0, 0.0), ("Ines Vogt".into(), 2, 0.0)];
        assert_eq!(c.faecher(0)[0], "transfers");
        assert!(c.faecher(1).contains(&"taktik"));
        for j in 0..3 { assert_eq!(c.faecher(j).len(), 2, "{:?}", c.faecher(j)); }
        assert!(c.fuer_thema("geruecht").contains(&0));
        assert!(!c.fuer_thema("geruecht").contains(&1) || c.faecher(1).contains(&"transfers"));
    }
}
