//! The season review (a documentary in chapters, kept per season) and the team of the season of every competition,
//! chosen when it ends. Only facts of the save; numbers in assets/regeln/saisonrueckblick.toml. Switch: "saisonrueckblick".
use crate::game::*;
use crate::world::{money, part_of, World};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

fn f(k: &str) -> f32 { crate::regeln::f("saisonrueckblick", k) }

/// A text as key and values, so a kept review follows the language; without a key the value itself.
pub type Satz = (String, Vec<String>);
pub fn satz(s: &Satz) -> String { if s.0.is_empty() { s.1.join(" ") } else { crate::inhalt::tf(&s.0, &s.1) } }
fn roh(s: impl ToString) -> Satz { (String::new(), vec![s.to_string()]) }
fn mit(k: &str, v: &[&dyn std::fmt::Display]) -> Satz { (k.into(), v.iter().map(|x| x.to_string()).collect()) }

/// The team of the season of one competition (its name as in the honours): keeper, four defenders, three midfielders,
/// three forwards, each line from left to right; (player, club, average grade, games). Empty: ended without a team.
/// `wo`: a cup or not, and its index that season; `dabei`: our club took part.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SaisonElf { pub season: u32, pub wettbewerb: String, pub wo: (bool, usize), pub dabei: bool, pub spieler: Vec<(usize, usize, f32, u16)> }
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Zeile { pub p: Option<usize>, pub club: Option<usize>, pub text: Satz, pub wert: Satz }
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Karte { pub titel: String, pub zeilen: Vec<Zeile> }
/// One chapter: its id (title ui.rb.k.<id>), the story, a few figures (label key, value), the lists.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Kapitel { pub id: String, pub saetze: Vec<Satz>, pub zahlen: Vec<(String, Satz)>, pub karten: Vec<Karte> }
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Rueckblick { pub season: u32, pub club: usize, pub kapitel: Vec<Kapitel>,
    /// Our league and its clubs as the season ended, for who went up and down.
    #[serde(default)] pub liga: (usize, Vec<usize>) }
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Rueckblicke {
    pub saisons: Vec<Rueckblick>,
    pub elfen: Vec<SaisonElf>,
    /// The new review opens by itself once.
    pub oeffnen: bool,
}
impl Kapitel {
    fn neu(id: &str) -> Kapitel { Kapitel { id: id.into(), ..Default::default() } }
    /// Adds a list, never an empty one.
    fn karte(&mut self, titel: &str, zeilen: Vec<Zeile>) { if !zeilen.is_empty() { self.karten.push(Karte { titel: titel.into(), zeilen }); } }
}

impl World {
    /// The team of the season of a league or cup from the grades of its match reports (the ones the match pages show).
    pub fn saison_elf(&self, wo: Wo) -> Vec<(usize, usize, f32, u16)> {
        let spiele: HashSet<(u32, usize, usize)> = match wo {
            Wo::Liga(l) => self.leagues[l].fixtures.iter().filter(|x| x.hg >= 0).map(|x| (x.day, x.h, x.a)).collect(),
            Wo::Pokal(ci) => self.cups[ci].fx.iter().filter(|x| x.f.hg >= 0).map(|x| (x.f.day, x.f.h, x.f.a)).collect(),
        };
        let mut je_club: HashMap<usize, u16> = HashMap::new();
        for x in &spiele { for c in [x.1, x.2] { *je_club.entry(c).or_default() += 1; } }
        let min = match wo {
            Wo::Liga(_) => je_club.values().copied().max().unwrap_or(0) as f32 * f("elf.anteil_liga"),
            Wo::Pokal(ci) => {
                let n = self.cups[ci].winner.and_then(|w| je_club.get(&w)).copied().unwrap_or(0) as f32;
                if n < f("elf.pokal_min_spiele") { return vec![]; }
                n * f("elf.anteil_pokal")
            }
        }.ceil().max(1.0) as u16;
        let mut noten: HashMap<usize, (f32, u16)> = HashMap::new();
        for b in self.berichte.iter().filter(|b| b.season == self.season && spiele.contains(&(b.day, b.h, b.a))) {
            for &(p, n) in &b.noten { let x = noten.entry(p).or_default(); x.0 += n; x.1 += 1; }
        }
        let mut v: Vec<(usize, usize, f32, u16)> = noten.into_iter().filter(|(p, x)| x.1 >= min && self.players[*p].team >= 0).map(|(p, x)| (p, self.players[p].team as usize, x.0 / x.1 as f32, x.1)).collect();
        v.sort_by(|a, b| b.2.total_cmp(&a.2).then(b.3.cmp(&a.3)).then(a.0.cmp(&b.0)));
        let aussen = |p: usize| matches!(self.players[p].pos.as_str(), "LB" | "RB"); // roh
        let mut elf: Vec<(usize, usize, f32, u16)> = vec![];
        // the best first, over all lines at once: the club limit then never costs the best man his place
        let gruppe = |p: usize| match part_of(&self.players[p].pos) { 0 => 0, 1 => 1 + aussen(p) as usize, t => t + 1 };
        let mut frei = [1, 2, 2, 3, 3];
        for x in &v {
            let g = gruppe(x.0);
            if frei[g] == 0 || elf.iter().filter(|e| e.1 == x.1).count() >= f("elf.verein_max") as usize { continue; }
            frei[g] -= 1;
            elf.push(*x);
        }
        if elf.len() < 11 { return vec![]; }
        let seite = |p: usize| match self.players[p].pos.as_bytes()[0] { b'L' => 0, b'R' => 2, _ => 1 };
        elf.sort_by_key(|x| (part_of(&self.players[x.0].pos), seite(x.0)));
        elf
    }
}

impl Career {
    /// After every day: the competitions that ended get their team of the season.
    pub fn saison_elfen_tag(&mut self) {
        if !self.feature(crate::id("saisonrueckblick")) { return; }
        let s = self.world.season;
        let w = &self.world;
        let neu = |wo: (bool, usize)| !self.rueckblick.elfen.iter().any(|e| e.season == s && e.wo == wo);
        let mut fertig: Vec<(Wo, String)> = w.leagues.iter().enumerate().filter(|(l, x)| neu((false, *l)) && !x.fixtures.is_empty() && x.fixtures.iter().all(|y| y.hg >= 0)).map(|(l, x)| (Wo::Liga(l), x.name.clone())).collect();
        fertig.extend(w.cups.iter().enumerate().filter(|(ci, x)| x.kind <= 3 && x.winner.is_some() && neu((true, *ci))).map(|(ci, x)| (Wo::Pokal(ci), x.name.clone())));
        for (wo, name) in fertig {
            let elf = self.world.saison_elf(wo);
            let own = self.own;
            let dabei = match wo { Wo::Liga(l) => l == self.league(), Wo::Pokal(ci) => self.world.cups[ci].teams.contains(&own) };
            self.saison_elf_melden(dabei, matches!(wo, Wo::Pokal(_)), &crate::world::liga_anzeige(&name), &elf);
            let wo = match wo { Wo::Liga(l) => (false, l), Wo::Pokal(ci) => (true, ci) };
            self.rueckblick.elfen.push(SaisonElf { season: s, wettbewerb: name, wo, dabei, spieler: elf });
        }
        self.rueckblick.elfen.retain(|e| e.season + f("elf.saisons") as u32 > s);
    }
    /// Our competitions as a picture card in the inbox, the others in the papers; what it brings our players.
    fn saison_elf_melden(&mut self, dabei: bool, pokal: bool, name: &str, elf: &[(usize, usize, f32, u16)]) {
        let Some(bester) = elf.iter().copied().max_by(|a, b| a.2.total_cmp(&b.2)) else { return };
        let (titel, own) = (if pokal { crate::tf!("ui.rb.elf.titel_pokal", name) } else { crate::tf!("ui.rb.elf.titel", name) }, self.own);
                let meine: Vec<usize> = elf.iter().filter(|x| x.1 == own).map(|x| x.0).collect();
        let (n, cn) = (self.world.players[bester.0].name.clone(), self.world.clubs[bester.1].name.clone());
        let k = self.vkey("ui.rb.elf.text", name);
        let mut text = crate::tf!(&k, name, n, cn, format!("{:.2}", bester.2));
        if !meine.is_empty() {
            let k = self.vkey("ui.rb.elf.meine", name);
            let namen: Vec<String> = meine.iter().map(|&p| self.world.players[p].name.clone()).collect();
            text += &format!(" {}", crate::tf!(&k, namen.join(", ")));
        }
        if dabei {
            self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), &titel, &text, Action::None);
            if let Some(m) = self.inbox.first_mut() { m.karte = crate::id("elf").into(); m.spieler = elf.iter().map(|x| x.0).collect(); m.werte = elf.iter().map(|x| x.2).collect(); }
        }
        self.news_verein(bester.1, &titel, &text);
        if meine.is_empty() { return; }
        let s = self.world.season;
        for p in meine {
            let erste = !self.rueckblick.elfen.iter().any(|e| e.season == s && e.spieler.iter().any(|x| x.0 == p));
            self.moral_wirkung(p, f("wirkung.moral"), 0, &titel);
            let pl = &mut self.world.players[p];
            if erste {
                let alt = if pl.profil.wert_faktor > 0.0 { pl.profil.wert_faktor } else { 1.0 };
                pl.profil.wert_faktor = alt * f("wirkung.marktwert");
                pl.value *= f("wirkung.marktwert") as f64;
            }
            let pid = Some(pl.id);
            self.ehrungen.push(crate::ehrungen::Ehrung { season: s, art: crate::id("saison_elf").into(), pid, club: Some(own), titel: titel.clone() });
        }
        let c = &mut self.world.clubs[own];
        c.rep = (c.rep + f("wirkung.ruf")).min(100.0);
    }

    fn rb_satz(&mut self, basis: &str, v: &[&dyn std::fmt::Display]) -> Satz { let k = self.vkey(basis, ""); mit(&k, v) }
    /// The review's first part, at the season's end before the figures start again: our season, the squad, the team of
    /// the season and the football world.
    pub fn rueckblick_anfang(&mut self) -> Option<Rueckblick> {
        if !self.feature(crate::id("saisonrueckblick")) { return None; }
        let l = self.league();
        let mut r = Rueckblick { season: self.world.season, club: self.own, kapitel: vec![], liga: (l, self.world.leagues[l].teams.clone()) };
        for k in [self.rb_sport(), self.rb_kader(), self.rb_elf(), self.rb_welt()] { if !(k.saetze.is_empty() && k.karten.is_empty()) { r.kapitel.push(k); } }
        Some(r)
    }
    /// Our players' season in our competitive matches: (player, games, goals, assists, average grade).
    fn rb_spieler(&self) -> Vec<(usize, u16, u16, u16, f32)> {
        let (s, ab) = (self.world.season, abs_day(self.world.season, 0));
        let test: HashSet<&str> = self.spiele.iter().filter(|z| z.season == s && z.freundschaft).map(|z| z.wettbewerb.as_str()).collect();
        let mut je: HashMap<u32, (u16, u16, u16, f32, u16)> = HashMap::new();
        for x in self.spieler_saison.iter().filter(|x| !test.contains(x.wettbewerb.as_str())) {
            let e = je.entry(x.pid).or_default();
            e.0 += x.spiele; e.1 += x.tore; e.2 += x.vorlagen; e.3 += x.notensumme; e.4 += x.noten;
        }
        // still here, or left us this season (a coach's old club does not count)
        let ging: HashSet<usize> = self.world.wechsel.iter().filter(|w| w.abs >= ab && w.von == self.own as i32).map(|w| w.p).collect();
        let mut v: Vec<(usize, u16, u16, u16, f32)> = self.world.players.iter().enumerate().filter(|(i, pl)| pl.team == self.own as i32 || ging.contains(i))
            .filter_map(|(i, pl)| je.get(&pl.id).map(|e| (i, e.0, e.1, e.2, e.3 / e.4.max(1) as f32))).collect();
        v.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0));
        v
    }
    fn rb_zeile(&self, p: usize, wert: Satz) -> Zeile { Zeile { p: Some(p), text: roh(&self.world.players[p].name), wert, ..Default::default() } }
    fn rb_club(&self, club: usize, text: &str) -> Zeile { Zeile { club: Some(club), text: roh(text), wert: roh(&self.world.club(club).name), ..Default::default() } }
    /// The winners of the European competitions.
    fn rb_europa(&self) -> Vec<Zeile> { self.world.cups.iter().filter(|c| (1..=3).contains(&c.kind)).filter_map(|c| c.winner.map(|w| self.rb_club(w, &c.name))).collect() }

    fn rb_sport(&mut self) -> Kapitel {
        let mut k = Kapitel::neu(crate::id("sport"));
        let (own, l) = (self.own, self.league());
        let tab = self.world.table(l);
        let cn = self.club().name.clone();
        let n = f("rueckblick.zeilen") as usize;
        if let Some((i, r)) = tab.iter().enumerate().find(|(_, r)| r.club == own && r.p > 0) {
            let (platz, ziel) = (i + 1, self.club().goal_pos);
            let lage = if self.world.ist_meister(l, own) { "meister" } else if platz < ziel { "ueber" } else if platz == ziel { "plan" } else { "unter" }; // roh
            let ln = self.world.leagues[l].anzeige();
            let t = self.rb_satz(&format!("ui.rb.sport.{lage}"), &[&cn, &ln, &platz, &r.pts, &ziel]);
            k.saetze.push(t);
            k.zahlen = vec![("ui.rb.z.platz".into(), roh(platz)), ("ui.rb.z.punkte".into(), roh(r.pts)), ("ui.rb.z.bilanz".into(), roh(format!("{}-{}-{}", r.w, r.d, r.l))), ("ui.rb.z.tore".into(), roh(format!("{}:{}", r.gf, r.ga)))];
        }
        let sp = self.rb_spieler();
        let rang = |wert: &dyn Fn(&(usize, u16, u16, u16, f32)) -> u16| { let mut v: Vec<(usize, u16)> = sp.iter().map(|x| (x.0, wert(x))).filter(|x| x.1 > 0).collect(); v.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0)); v.truncate(n); v };
        let (tore, vorlagen) = (rang(&|x| x.2), rang(&|x| x.3));
        if let Some(&(p, g)) = tore.first() { let nm = self.world.players[p].name.clone(); let t = self.rb_satz("ui.rb.torjaeger", &[&nm, &g, &cn]); k.saetze.push(t); }
        // our cups: how far we came
        let pokale: Vec<Zeile> = self.world.cups.iter().filter(|c| c.kind <= 3).filter_map(|c| {
            let x = c.fx.iter().filter(|x| x.f.hg >= 0 && (x.f.h == own || x.f.a == own)).max_by_key(|x| x.f.day)?;
            let paare = c.fx.iter().filter(|y| y.stage == x.stage && y.leg <= 1).count();
            let wert = if c.winner == Some(own) { mit("ui.rb.sieger", &[]) } else if x.stage < 10 { mit("ui.rb.ligaphase", &[]) } else { roh(crate::cups::runden_name(c, x.stage, paare)) };
            Some(Zeile { text: roh(&c.name), wert, ..Default::default() })
        }).collect();
        k.karte("ui.rb.karte.pokale", pokale);
        k.karte("ui.rb.karte.tore", tore.iter().map(|&(p, g)| self.rb_zeile(p, roh(g))).collect());
        k.karte("ui.rb.karte.vorlagen", vorlagen.iter().map(|&(p, g)| self.rb_zeile(p, roh(g))).collect());
        // the champions and cup winners of our country, then Europe
        let lg = &self.world.leagues[l];
        let land = crate::cups::country(lg);
        let mut sieger: Vec<Zeile> = self.world.meister(l).filter(|_| tab.iter().any(|r| r.p > 0)).map(|m| self.rb_club(m, &lg.anzeige())).into_iter().collect();
        sieger.extend(self.world.cups.iter().filter(|c| c.kind == 0 && land.as_deref() == Some(c.country.as_str())).filter_map(|c| c.winner.map(|w| self.rb_club(w, &c.name))));
        sieger.extend(self.rb_europa());
        k.karte("ui.rb.karte.sieger", sieger);
        k
    }
    pub(crate) fn rb_kader(&mut self) -> Kapitel {
        let mut k = Kapitel::neu(crate::id("kader"));
        let n = f("rueckblick.zeilen") as usize;
        let (own, ab) = (self.own as i32, abs_day(self.world.season, 0));
        let mut auf: Vec<(usize, f32, f32)> = self.squad().into_iter().filter_map(|p| self.anzeige_saisonstart(p).map(|x| (p, x.round(), crate::wertung::anzeige(&self.world.players[p]).round()))).filter(|x| x.2 - x.1 >= 1.0).collect();
        auf.sort_by(|a, b| (b.2 - b.1).total_cmp(&(a.2 - a.1)).then(b.2.total_cmp(&a.2)));
        auf.truncate(n);
        if let Some(&(p, a, b)) = auf.first() { let nm = self.world.players[p].name.clone(); let t = self.rb_satz("ui.rb.aufsteiger", &[&nm, &a, &b]); k.saetze.push(t); }
        let sp = self.rb_spieler();
        if let Some(&(p, spiele, ..)) = sp.first() { let nm = self.world.players[p].name.clone(); let t = self.rb_satz("ui.rb.stuetze", &[&nm, &spiele]); k.saetze.push(t); }
        // best grades: at least half of the games of the most-used player
        let min = sp.first().map_or(0, |x| x.1.div_ceil(2));
        let mut noten: Vec<(usize, f32)> = sp.iter().filter(|x| x.1 >= min && x.4 > 0.0).map(|x| (x.0, x.4)).collect();
        noten.sort_by(|a, b| b.1.total_cmp(&a.1));
        // our player of the year: the best grades among the regulars
        if let Some(&(p, note)) = noten.first() {
            if let Some(&(_, spiele, tore, ..)) = sp.iter().find(|x| x.0 == p) { let nm = self.world.players[p].name.clone(); let t = self.rb_satz("ui.rb.jahr", &[&nm, &spiele, &tore, &format!("{note:.2}")]); k.saetze.insert(0, t); }
        }
        k.karte("ui.rb.karte.entwicklung", auf.iter().map(|&(p, a, b)| self.rb_zeile(p, roh(format!("{a:.0} → {b:.0}")))).collect());
        k.karte("ui.rb.karte.einsaetze", sp.iter().take(n).map(|x| self.rb_zeile(x.0, roh(x.1))).collect());
        k.karte("ui.rb.karte.noten", noten.iter().take(n).map(|&(p, x)| self.rb_zeile(p, roh(format!("{x:.2}")))).collect());
        // signings and departures without loans and without moves to or from our own second team
        let zweite = self.world.zweite_von(self.own).map_or(-9, |z| z as i32);
        for (titel, zu) in [("ui.rb.karte.zugaenge", true), ("ui.rb.karte.abgaenge", false)] {
            let mut v: Vec<(usize, f64, bool)> = self.world.wechsel.iter().filter(|w| w.abs >= ab && matches!(w.art, 0 | 3) && if zu { w.nach == own && w.von != zweite } else { w.von == own && w.nach != zweite })
                .filter(|w| self.world.players[w.p].youth == 0).map(|w| (w.p, w.fee, self.world.ist_tausch(w))).collect();
            v.sort_by(|a, b| b.1.total_cmp(&a.1).then(self.world.players[b.0].ovr.total_cmp(&self.world.players[a.0].ovr)));
            k.karte(titel, v.iter().take(n).map(|&(p, fee, tausch)| self.rb_zeile(p, if fee > 0.0 { roh(money(fee)) } else { mit(if tausch { "tf.gt.abschnitt" } else { "ui.rb.abloesefrei" }, &[]) })).collect());
        }
        k
    }
    /// The chapter of the teams: the page draws them from `elfen`; here only whether ours are in one.
    fn rb_elf(&mut self) -> Kapitel {
        let mut k = Kapitel::neu(crate::id("elf"));
        let (s, own) = (self.world.season, self.own);
        let elfen: Vec<SaisonElf> = self.rueckblick.elfen.iter().filter(|e| e.season == s && !e.spieler.is_empty()).cloned().collect();
        if elfen.is_empty() { return k; }
        let meine: Vec<(usize, String)> = elfen.iter().flat_map(|e| e.spieler.iter().filter(|x| x.1 == own).map(move |x| (x.0, crate::world::liga_anzeige(&e.wettbewerb)))).collect();
        let t = if meine.is_empty() { self.rb_satz("ui.rb.elf.keiner", &[]) } else {
            let mut namen: Vec<String> = vec![];
            for (p, _) in &meine { let n = self.world.players[*p].name.clone(); if !namen.contains(&n) { namen.push(n); } }
            self.rb_satz("ui.rb.elf.geehrt", &[&namen.join(", ")])
        };
        k.saetze.push(t);
        k.karte("ui.rb.karte.unsere", meine.into_iter().map(|(p, w)| self.rb_zeile(p, roh(w))).collect());
        k
    }
    fn rb_welt(&mut self) -> Kapitel {
        let mut k = Kapitel::neu(crate::id("welt"));
        let ab = abs_day(self.world.season, 0);
        let w = &self.world;
        let name = |t: i32| usize::try_from(t).ok().and_then(|i| w.clubs.get(i)).map(|c| c.name.clone()).unwrap_or_default();
        let mut teuer: Vec<(usize, i32, i32, f64)> = w.wechsel.iter().filter(|x| x.abs >= ab && x.art == 0 && x.fee > 0.0).map(|x| (x.p, x.von, x.nach, x.fee)).collect();
        teuer.sort_by(|a, b| b.3.total_cmp(&a.3));
        teuer.truncate(f("rueckblick.zeilen") as usize);
        let transfers: Vec<Zeile> = teuer.iter().map(|&(p, _, nach, fee)| Zeile { p: Some(p), text: mit("ui.rb.wechsel", &[&w.players[p].name, &name(nach)]), wert: roh(money(fee)), ..Default::default() }).collect();
        let erster = teuer.first().map(|&(p, von, nach, fee)| (w.players[p].name.clone(), name(von), name(nach), money(fee)));
        let mut ligen: Vec<usize> = (0..w.leagues.len()).filter(|&l| w.leagues[l].stufe <= 1 && w.leagues[l].fixtures.iter().any(|x| x.hg >= 0)).collect();
        ligen.sort_by(|a, b| w.leagues[*b].level.total_cmp(&w.leagues[*a].level));
        let meister: Vec<Zeile> = ligen.iter().take(f("rueckblick.ligen") as usize).filter_map(|&l| w.meister(l).map(|m| self.rb_club(m, &w.leagues[l].anzeige()))).collect();
        let europa = self.rb_europa();
        let cl = w.cups.iter().find(|c| c.kind == 1).and_then(|c| c.winner.map(|x| (w.club(x).name.clone(), c.name.clone())));
        if let Some((n, von, nach, fee)) = erster { let t = self.rb_satz("ui.rb.rekord", &[&n, &von, &nach, &fee]); k.saetze.push(t); }
        if let Some((n, c)) = cl { let t = self.rb_satz("ui.rb.krone", &[&n, &c]); k.saetze.push(t); }
        k.karte("ui.rb.karte.transfers", transfers);
        k.karte("ui.rb.karte.meister", meister);
        k.karte("ui.rb.karte.europa", europa);
        k
    }
    /// The chapter on board and money, before the books of the season are closed. `ruf_vorher`: the club's reputation
    /// before the season's honours; the reason for a change is named here.
    pub fn rueckblick_vorstand(&mut self, r: &mut Option<Rueckblick>, ruf_vorher: f32) {
        let Some(r) = r else { return };
        let mut k = Kapitel::neu(crate::id("vorstand"));
        let (b, fans) = (self.mensch.vorstand, self.fans_eff());
        let lage = if b >= f("rueckblick.hoch_ab") { "hoch" } else if b < f("rueckblick.tief_unter") { "tief" } else { "mittel" }; // roh
        let cn = self.club().name.clone();
        let t = self.rb_satz(&format!("ui.rb.vorstand.{lage}"), &[&cn]);
        k.saetze.push(t);
        k.zahlen = vec![("ui.mensch.vorstandsvertrauen".into(), roh(format!("{b:.0}"))), ("story.groesse.fanstimmung".into(), roh(format!("{fans:.0}")))];
        let ruf = self.club().rep - ruf_vorher;
        if ruf.abs() >= f("ruf.nennen_ab") { let t = self.rb_satz(if ruf > 0.0 { "ui.rb.ruf.plus" } else { "ui.rb.ruf.minus" }, &[&cn]); k.saetze.push(t); }
        let (ein, aus) = self.book.iter().fold((0.0f64, 0.0f64), |a, x| if x.1 > 0.0 { (a.0 + x.1, a.1) } else { (a.0, a.1 - x.1) });
        if ein > 0.0 || aus > 0.0 {
            let saldo = ein - aus;
            let t = self.rb_satz(if saldo >= 0.0 { "ui.rb.geld.plus" } else { "ui.rb.geld.minus" }, &[&money(saldo.abs())]);
            k.saetze.push(t);
            k.zahlen.push(("ui.rb.z.einnahmen".into(), roh(money(ein))));
            k.zahlen.push(("ui.rb.z.ausgaben".into(), roh(money(aus))));
            for (titel, vz) in [("ui.rb.karte.einnahmen", 1.0), ("ui.rb.karte.ausgaben", -1.0)] {
                let mut v: Vec<(&String, f64)> = self.book.iter().map(|x| (&x.0, x.1 * vz)).filter(|x| x.1 > 0.0).collect();
                v.sort_by(|a, b| b.1.total_cmp(&a.1));
                k.karte(titel, v.into_iter().take(f("rueckblick.zeilen") as usize).map(|(n, x)| Zeile { text: roh(n), wert: roh(money(x)), ..Default::default() }).collect());
            }
        }
        // the ground: works finished this season (stadion.rs)
        let ab = crate::game::abs_day(self.world.season, 0);
        let bau: Vec<Zeile> = self.stadion.chronik.iter().filter(|x| x.0 >= ab).map(|x| Zeile { text: x.1.clone(), wert: roh(crate::date::short(self.world.season, x.0 - ab)), ..Default::default() }).collect();
        k.karte("ui.rb.karte.stadion", bau);
        // before the football world, which closes the story
        let i = r.kapitel.iter().position(|x| x.id == "welt").unwrap_or(r.kapitel.len());
        r.kapitel.insert(i, k);
    }
    /// The last part once the new season stands: the board's goal, the fans' hope, the transfer budget. Keeps the
    /// review, tells the inbox and lets the page open once.
    pub fn rueckblick_fertig(&mut self, r: Option<Rueckblick>) {
        let Some(mut r) = r else { return };
        if !self.fired {
            let c = self.club();
            let zeile = |text: &str, wert: Satz| Zeile { text: mit(text, &[]), wert, ..Default::default() };
            let mut v = vec![zeile("ui.rb.n.liga", roh(&self.world.leagues[c.league].anzeige())), zeile("ui.rb.n.ziel", mit("ui.rb.n.platz", &[&c.goal_kind, &c.goal_pos]))];
            if self.feature("fanerwartung") { v.push(zeile("ui.rb.n.fans", mit("ui.rb.n.fanplatz", &[&self.fan_platz()]))); } // roh
            v.push(zeile("ui.rb.n.budget", roh(money(self.transfer_budget))));
            if let Some(k) = r.kapitel.iter_mut().find(|x| x.id == "vorstand") { k.karte("ui.rb.karte.naechste", v); }
        }
        // who left our division, up or down (Kai 28.12.); clubs are only moved now that the new season stands
        let (l, alte) = std::mem::take(&mut r.liga);
        let weg: Vec<Zeile> = self.world.leagues.get(l).into_iter().flat_map(|lg| alte.iter().filter(|t| !lg.teams.contains(t)).map(|&t| {
            let auf = self.world.leagues[self.world.clubs[t].league].stufe < lg.stufe;
            Zeile { club: Some(t), text: mit(if auf { "ui.rb.auf" } else { "ui.rb.ab" }, &[]), wert: roh(&self.world.clubs[t].name), ..Default::default() }
        })).collect();
        if let Some(k) = r.kapitel.iter_mut().find(|x| x.id == "sport") { k.karte("ui.rb.karte.auf_ab", weg); }
        let label = crate::date::season_label(r.season);
        let k = self.vkey("ui.rb.post", "");
        let text = crate::tf!(&k, label, self.world.clubs[r.club].name);
        self.msg(0, crate::inhalt::t("zentrale.kennzahl.liga"), &crate::tf!("ui.rb.post_titel", label), &text, Action::None);
        if let Some(m) = self.inbox.first_mut() { m.karte = crate::id("rueckblick").into(); }
        let ab = r.season;
        self.rueckblick.saisons.push(r);
        self.rueckblick.saisons.retain(|x| x.season + f("rueckblick.saisons") as u32 > ab);
        self.rueckblick.oeffnen = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Reputation falls when the squad is far weaker than the name, and rises the other way round, 12 % of the gap a season
    /// plus titles; both ways the review names the reason.
    #[test]
    fn ruf_faellt_und_steigt() {
        let mut w = crate::world::testwelt(7);
        let ziel = w.ruf_nach_staerke();
        let mut nach: Vec<usize> = (0..ziel.len()).collect();
        nach.sort_by(|a, b| ziel[*a].total_cmp(&ziel[*b]));
        let (schwach, stark) = (nach[0], nach[nach.len() - 1]);
        (w.clubs[schwach].rep, w.clubs[stark].rep) = (80.0, 20.0);
        for c in &mut w.cups { c.teams.clear(); }
        w.season_honours();
        let unten = 80.0 + (ziel[schwach] - 80.0) * 0.12;
        assert!((unten - 0.01..=unten + 4.01).contains(&w.clubs[schwach].rep) && w.clubs[schwach].rep < 80.0, "{}", w.clubs[schwach].rep); // a title is worth 4 at most
        assert!(w.clubs[stark].rep >= 20.0 + (ziel[stark] - 20.0) * 0.12 - 0.01, "{}", w.clubs[stark].rep);
        let mut c = Career::new(crate::world::testwelt(7), 2, "Test"); // roh
        for (vorher, key) in [(5.0, Some("ui.rb.ruf.minus")), (-5.0, Some("ui.rb.ruf.plus")), (0.2, None)] {
            let mut r = Some(Rueckblick { club: c.own, ..Default::default() });
            c.world.clubs[c.own].rep = 50.0;
            c.rueckblick_vorstand(&mut r, 50.0 + vorher);
            let k: Vec<String> = r.unwrap().kapitel[0].saetze.iter().filter(|s| s.0.starts_with("ui.rb.ruf")).map(|s| s.0.clone()).collect();
            assert!(match key { Some(x) => k.len() == 1 && k[0].starts_with(x), None => k.is_empty() }, "{vorher}: {k:?}");
        }
    }
    /// A whole season: every league ends with its eleven, our review stands, opens once and survives a save; a save
    /// from before loads; switched off nothing is kept.
    #[test]
    fn rueckblick_und_elf_der_saison() {
        let mut c = Career::new(crate::world::testwelt(7), 2, "Test"); // roh
        c.set_feature("entlassung", false); // roh
        let mut wert: HashMap<usize, f32> = HashMap::new();
        while c.world.season == 0 {
            if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); c.answer_press(Some(0)); }
            c.ultimatum = None;
            c.end_day().unwrap();
            for e in &c.rueckblick.elfen { for x in e.spieler.iter().filter(|x| x.1 == c.own) { wert.entry(x.0).or_insert(c.world.players[x.0].profil.wert_faktor); } }
        }
        let l = c.rueckblick.elfen.iter().find(|e| e.dabei && !e.wo.0).expect("our league's team");
        assert_eq!(l.spieler.len(), 11);
        let teile: Vec<usize> = l.spieler.iter().map(|x| part_of(&c.world.players[x.0].pos)).collect();
        assert_eq!(teile, [0, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3]);
        for e in &c.rueckblick.elfen {
            let mut p: Vec<usize> = e.spieler.iter().map(|x| x.0).collect(); p.sort(); p.dedup();
            assert_eq!(p.len(), e.spieler.len(), "nobody twice: {}", e.wettbewerb);
            for x in &e.spieler { assert!(e.spieler.iter().filter(|y| y.1 == x.1).count() <= f("elf.verein_max") as usize); }
        }
        assert!(c.rueckblick.elfen.iter().any(|e| e.wo.0 && e.spieler.len() == 11), "a cup's team");
        assert!(wert.values().all(|w| *w > 1.0), "our players gain value: {wert:?}");
        assert!(c.rueckblick.oeffnen);
        let r = &c.rueckblick.saisons[0];
        assert_eq!(r.kapitel.iter().map(|k| k.id.as_str()).collect::<Vec<_>>(), ["sport", "kader", "elf", "vorstand", "welt"]); // roh
        for k in &r.kapitel {
            assert!(!k.saetze.is_empty() && k.saetze.iter().all(|s| !satz(s).is_empty() && !satz(s).contains('%')), "{}: {:?}", k.id, k.saetze);
            assert!(!crate::inhalt::t(&format!("ui.rb.k.{}", k.id)).is_empty());
            for (n, w) in &k.zahlen { assert!(!crate::inhalt::t(n).is_empty() && !satz(w).is_empty(), "{n}"); }
            for x in &k.karten { assert!(!crate::inhalt::t(&x.titel).is_empty() && !x.zeilen.is_empty() && x.zeilen.iter().all(|z| !satz(&z.text).is_empty() && !satz(&z.wert).is_empty()), "{x:?}"); }
        }
        let mut j = serde_json::to_value(&c).unwrap();
        let d: Career = serde_json::from_value(j.clone()).unwrap();
        assert_eq!(d.rueckblick.saisons.len(), 1);
        j.as_object_mut().unwrap().remove("rueckblick"); // roh
        let mut alt: Career = serde_json::from_value(j).unwrap();
        assert!(alt.rueckblick.saisons.is_empty(), "an old save");
        alt.set_feature("saisonrueckblick", false); // roh
        assert!(alt.rueckblick_anfang().is_none());
    }
}
