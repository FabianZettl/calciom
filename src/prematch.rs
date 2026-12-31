//! Before the match (pesm/core/spieltag/prematch.py, werte.py team_reaktion/auswertung, spieltag.toml [teamgespraech]):
//! the expectation (must-win, favourite, open, underdog, derby) from places, home, form, the season goal and absences,
//! with a recommended goal, tone and focus; the team talk moves every starter's morale and today's strength (spielweg.rs), and after the final whistle the
//! goal set is judged (met: the team's morale up, missed: down).
use crate::game::*;
use crate::inhalt::t;
use crate::regeln::f;
use serde::{Deserialize, Serialize};

/// What the talk is about; the first two are goals the result is measured by.
pub const ZIELE: [&str; 5] = [crate::id("sieg"), crate::id("punkt"), crate::id("einsatz"), crate::id("ruhe"), crate::id("fans")];
pub const TOENE: [&str; 5] = [crate::id("warm"), crate::id("sachlich"), crate::id("bestimmt"), crate::id("hart"), crate::id("ausweichend")];
pub const FOKUS: [&str; 4] = [crate::id("gegner"), crate::id("eigen"), crate::id("fuehrung"), crate::id("unsicher")];
pub const EINORDNUNG: [&str; 5] = [crate::id("pflichtsieg"), crate::id("favorit"), crate::id("offen"), crate::id("aussenseiter"), crate::id("derby")];

/// The talk given before today's match: (abs day, goal, strength 0 favourite / 1 open / 2 underdog).
#[derive(Serialize, Deserialize, Clone, Copy, Default, Debug, PartialEq)]
pub struct Vorgabe { pub tag: u32, pub ziel: u8, pub staerke: u8 }

fn k(x: &str) -> f32 { f("spieltag", &format!("teamgespraech.{x}")) } // roh

/// The circumstances of today's talk: 0 favourite / 1 open / 2 underdog, the run, what the leaders give the others.
struct Lage { staerke: u8, derby: bool, heim: bool, lauf: i32, fuehrung: f32, vertrauen: std::collections::HashMap<usize, f32> }
impl Lage { fn vertrauen(&self, p: usize) -> f32 { self.vertrauen.get(&p).copied().unwrap_or(50.0) } }

pub struct Erwartung { pub einordnung: usize, pub ziel: usize, pub ton: usize, pub fokus: usize, pub gruende: Vec<&'static str> }

impl Career {
    fn form_von(&self, club: usize) -> i32 {
        let mut spiele: Vec<(u32, i32)> = vec![];
        for l in &self.world.leagues { for x in l.fixtures.iter().filter(|x| x.hg >= 0 && (x.h == club || x.a == club)) { let (g, a) = if x.h == club { (x.hg, x.ag) } else { (x.ag, x.hg) }; spiele.push((x.day, (g - a).signum() as i32)); } }
        spiele.sort();
        spiele.iter().rev().take(5).map(|x| x.1).sum()
    }
    /// The expectation of today's match (prematch.py erwartung).
    pub fn spiel_erwartung(&self) -> Option<Erwartung> {
        let fx = self.fixture(self.today_match()?);
        let heim = fx.h == self.own;
        let geg = if heim { fx.a } else { fx.h };
        let mut gruende = vec![];
        let gleiche_liga = self.world.clubs[geg].league == self.league();
        let (pe, pg) = (self.world.rank_of(self.own) as i32, self.world.rank_of(geg) as i32);
        // the table says something only after a few matches (Tabellensperre); before that the squads' strength counts
        let gespielt = self.world.table(self.league()).iter().find(|r| r.club == self.own).map(|r| r.p).unwrap_or(0);
        let abstand = if gleiche_liga && gespielt >= 5 { pg - pe } else { ((self.club().level - self.world.clubs[geg].level) * 1.5).round() as i32 };
        gruende.push(if abstand > 2 { crate::id("abstand_vorn") } else if abstand < -2 { crate::id("abstand_hinten") } else { crate::id("abstand_eng") });
        let mut punkte = abstand + if heim { 3 } else { -3 };
        gruende.push(if heim { crate::id("heim") } else { crate::id("auswaerts") });
        let fd = self.form_von(self.own) - self.form_von(geg);
        punkte += fd;
        if fd >= 2 { gruende.push(crate::id("form_besser")); } else if fd <= -2 { gruende.push(crate::id("form_schlechter")); }
        let aus = self.squad().iter().filter(|&&p| !self.world.verfuegbar(p)).count() as i32;
        if aus > 2 { punkte -= aus - 2; gruende.push(crate::id("ausfaelle")); }
        let anspruch = gleiche_liga && gespielt >= 5 && pe > self.club().goal_pos as i32;
        gruende.push(if anspruch { crate::id("ziel_verfehlt") } else { crate::id("ziel_erreicht") });
        let n = self.world.leagues[self.league()].teams.len() as i32;
        let schwach = gleiche_liga && gespielt >= 5 && pg >= n - 2;
        let derby = self.world.derby(self.own, geg).is_some() || self.rivale_verein(geg).is_some();
        let e = if derby { 4 } else if punkte >= 8 || (schwach && heim && (anspruch || abstand >= 6)) { 0 } else if punkte >= 3 { 1 } else if punkte <= -5 { 3 } else { 2 };
        let (mut ziel, ton, fokus) = [(0, 2, 1), (0, 1, 1), (1, 1, 1), (1, 0, 0), (2, 2, 1)][e];
        if e == 2 && anspruch && heim { ziel = 0; }
        // nothing to share in a knock-out match: win it, or give everything as the underdog and over two legs
        if ziel == 1 && !self.punkt_zaehlt() { ziel = if e == 3 || self.zwei_spiele() { 2 } else { 0 }; }
        Some(Erwartung { einordnung: e, ziel, ton, fokus, gruende })
    }
    /// Today's match gives points: a league match, a group or league phase, not a knock-out match (Kai 26.12.).
    fn punkt_zaehlt(&self) -> bool { !matches!(self.today_match(), Some((Wo::Pokal(ci), i)) if self.world.cups[ci].fx[i].stage >= crate::cups::Q_STUFE) }
    fn zwei_spiele(&self) -> bool { matches!(self.today_match(), Some((Wo::Pokal(ci), i)) if self.world.cups[ci].fx[i].leg > 0) }
    /// The goals of the talk to choose from today (places in ZIELE).
    pub fn ziele_heute(&self) -> Vec<usize> { (0..ZIELE.len()).filter(|&z| z != 1 || self.punkt_zaehlt()).collect() }
    /// Strength for the talk's context: 0 favourite, 1 open, 2 underdog.
    fn staerke_von(e: usize) -> u8 { match e { 0 | 1 => 0, 3 => 2, _ => 1 } }
    /// The last three results: 1 all won, -1 all lost.
    fn lauf(&self) -> i32 {
        let serie: Vec<char> = self.ergebnisse().into_iter().rev().take(k("serie_laenge") as usize).collect();
        if serie.len() < k("serie_laenge") as usize { 0 } else if serie.iter().all(|&c| c == 'S') { 1 } else if serie.iter().all(|&c| c == 'N') { -1 } else { 0 }
    }
    /// How a talk goes down with `p`: character, trust and mood, the tone's fit to the run, topic and focus to the match.
    /// Before the mean of all talks comes off.
    fn ansprache_roh(&self, p: usize, [ziel, ton, fokus]: [usize; 3], l: &Lage) -> f32 {
        let pl = &self.world.players[p];
        let chs: Vec<f32> = (0..10).map(|i| crate::mensch::cw(pl, i)).collect();
        let (ehrgeizig, nervoes) = (chs[crate::mensch::EHRGEIZ] >= 60.0, chs[crate::mensch::NERVEN] < k("nervoes_unter"));
        let mut d = crate::mensch::ton_aenderung(TOENE[ton], &chs, pl.morale, l.vertrauen(p));
        d += match ziel {
            0 => (if l.staerke == 2 { k("ziel_unrealistisch") } else if l.staerke == 0 { k("ziel_realistisch") } else { 0.0 }) + if ehrgeizig { 1.0 } else { 0.0 },
            1 => if l.staerke == 0 && ehrgeizig { k("ziel_unterfordert") } else if l.staerke == 2 { k("ziel_realistisch") } else { 0.0 },
            3 => (if l.staerke == 2 || l.lauf < 0 { k("ruhe_passt") } else if l.staerke == 0 { -k("ruhe_passt") } else { 0.0 }) + if nervoes { k("ruhe_nervoes") } else { 0.0 },
            4 => (if l.derby { k("fans_derby") } else if l.heim { k("fans_heim") } else { -k("fans_heim") }) - if nervoes { k("fans_nervoes") } else { 0.0 },
            _ => 0.0,
        };
        d += match fokus {
            2 => if chs[crate::mensch::FUEHRUNG] >= k("fuehrung_ab") { k("fuehrung_selbst") } else { l.fuehrung },
            3 => if pl.ps.an && pl.ps.sv < k("unsicher_unter") { k("unsicher_passt") } else { k("unsicher_rest") },
            f => if (f == 0) == (l.staerke == 2) && l.staerke != 1 { k("fokus_passt") } else { 0.0 },
        };
        // words that belong together, and words that do not
        d += match (ziel, TOENE[ton]) { (3, "hart") => k("ruhe_hart"), (3, "warm") => k("ruhe_warm"), (0, "ausweichend") => k("sieg_ausweichend"), (2, "hart") => k("einsatz_hart"), _ => 0.0 }; // roh
        if l.lauf < 0 && ton <= 1 { d += k("serie_trost"); }
        if l.lauf < 0 && ton == 3 { d -= k("serie_trost"); }
        if l.lauf > 0 && (ton == 2 || ton == 3) { d += k("serie_euphorie"); }
        d
    }
    fn lage_heute(&self) -> Option<Lage> {
        let e = self.spiel_erwartung()?;
        let fx = self.fixture(self.today_match()?);
        // the leaders carry it when they are in a good mood themselves
        let l: Vec<f32> = self.xi.iter().filter_map(|&p| self.world.players.get(p)).filter(|p| crate::mensch::cw(p, crate::mensch::FUEHRUNG) >= k("fuehrung_ab")).map(|p| p.morale).collect();
        let fuehrung = if l.is_empty() { -k("fuehrung_grenze") } else { ((l.iter().sum::<f32>() / l.len() as f32 - 55.0) / 15.0).clamp(-k("fuehrung_grenze"), k("fuehrung_grenze")) };
        Some(Lage { staerke: Self::staerke_von(e.einordnung), derby: e.einordnung == 4, heim: fx.h == self.own, lauf: self.lauf(), fuehrung, vertrauen: self.squad().into_iter().map(|p| (p, self.vertrauen(p))).collect() })
    }
    /// What the coach should know before he speaks: facts, no sure prediction.
    pub fn ansprache_hinweise(&self) -> Vec<String> {
        let Some(l) = self.lage_heute() else { return vec![] };
        let n = |f: &dyn Fn(&crate::world::Player) -> bool| self.xi.iter().filter_map(|&p| self.world.players.get(p)).filter(|p| f(p)).count();
        let (nervoes, unsicher) = (n(&|p| crate::mensch::cw(p, crate::mensch::NERVEN) < k("nervoes_unter")), n(&|p| p.ps.an && p.ps.sv < k("unsicher_unter")));
        let gleich = self.ansprachen.last().filter(|a| self.ansprachen.iter().rev().take(2).filter(|b| b[1] == a[1]).count() == 2);
        let mut v = vec![];
        if let Some(a) = gleich { v.push(crate::tf!("ui.weg.hin.wieder", t(&format!("sp.ton.vor.{}", TOENE[(a[1] as usize).min(TOENE.len() - 1)])))); } // roh
        if l.lauf != 0 { v.push(t(if l.lauf < 0 { "ui.weg.hin.pleiten" } else { "ui.weg.hin.siege" }).into()); }
        if nervoes >= 3 { v.push(crate::tf!("ui.weg.hin.nervoes", nervoes)); }
        if unsicher >= 3 { v.push(crate::tf!("ui.weg.hin.unsicher", unsicher)); }
        v.push(t(if l.fuehrung >= 0.5 { "ui.weg.hin.fuehrung" } else if l.fuehrung <= -0.5 { "ui.weg.hin.fuehrung_schlecht" } else if l.heim { "ui.weg.hin.heim" } else { "ui.weg.hin.auswaerts" }).into());
        v.truncate(3);
        v
    }
    /// The team talk before the match, once. The mean of all talks possible today comes off, so a blind choice brings
    /// nothing on average; the same words again and again wear off.
    pub fn teamgespraech_vor(&mut self, ziel: usize, ton: usize, fokus: usize) -> Result<String, String> {
        let abs = self.abs();
        if self.ansprache_vor.is_some_and(|v| v.tag == abs) { return Err(t("pm.schon_gesprochen").into()); }
        let l = self.lage_heute().ok_or_else(|| t("ui.pages.heute_ist_kein_spiel").to_string())?;
        let sq = if self.xi.is_empty() { self.squad().into_iter().take(11).collect() } else { self.xi.clone() };
        // a stressed coach, or one without the language, reaches them less (Fabian 24.11., privat.rs)
        let reich = self.mgr_faktor(0) * self.stress_faktor() * self.sprach_faktor();
        let alle: Vec<[usize; 3]> = self.ziele_heute().into_iter().flat_map(|z| (0..TOENE.len()).flat_map(move |t| (0..FOKUS.len()).map(move |f| [z, t, f]))).collect();
        let wieder = (self.ansprachen.iter().filter(|a| a[1] as usize == ton && a[0] as usize == ziel).count() as f32 * k(crate::id("wiederholt"))).max(k("wiederholt_grenze"));
        let je: Vec<(usize, f32)> = sq.iter().filter(|&&p| p < self.world.players.len()).map(|&p| {
            let mittel = alle.iter().map(|&w| self.ansprache_roh(p, w, &l)).sum::<f32>() / alle.len() as f32;
            let glueck = (crate::mensch::zufall(&["ansprache", &abs.to_string(), &self.world.players[p].id.to_string(), &format!("{ziel}{ton}{fokus}")]) - 0.5) * 2.0 * k("streuung"); // roh
            (p, (self.ansprache_roh(p, [ziel, ton, fokus], &l) - mittel) * reich + glueck + wieder)
        }).collect();
        let mittel = je.iter().map(|x| x.1).sum::<f32>() / je.len().max(1) as f32;
        for &(p, d) in &je { self.gespraech_wirkt(p, d, t("pm.grund")); }
        self.ansprache_vor = Some(Vorgabe { tag: abs, ziel: ziel as u8, staerke: l.staerke });
        self.ansprachen.push([ziel as u8, ton as u8, fokus as u8]);
        if self.ansprachen.len() > k("wiederholt_spiele") as usize { self.ansprachen.remove(0); }
        let mut satz = t(if mittel >= 2.0 { "ui.rest3.die_ansprache_kam_an" } else if mittel <= -2.0 { "ui.rest3.die_ansprache_ging_daneben" } else { "ui.rest3.die_ansprache_verpuffte" }).to_string();
        let kurz = |p: usize| self.world.players[p].kurz().to_string();
        if let Some(x) = je.iter().max_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| x.1 >= 4.0) { satz = format!("{satz} {}", crate::tf!("ui.weg.brennt", kurz(x.0))); }
        if let Some(x) = je.iter().min_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| x.1 <= -4.0) { satz = format!("{satz} {}", crate::tf!("ui.weg.schaut_weg", kurz(x.0))); }
        Ok(if self.stress_faktor() < 1.0 { format!("{satz} {}", t("ui.privat.ansprache_gestresst")) } else { satz })
    }
    /// After the own match: was the goal of the talk met? The team's morale follows (werte.py auswertung).
    pub fn teamgespraech_auswertung(&mut self, gf: u8, ga: u8) {
        let Some(v) = self.ansprache_vor.take() else { return };
        if v.tag != self.abs() || v.ziel >= 2 { return; }
        let ok = if v.ziel == 0 { gf > ga } else { gf >= ga };
        let mut d = if ok { k("auswertung_erfuellt") } else { k("auswertung_verfehlt") };
        if !ok && v.staerke == 2 { d = (d / 2.0).trunc(); } else if !ok && v.staerke == 0 { d -= k("auswertung_gegner_schwach") - 1.0; }
        let grund = t(if ok { "pm.erfuellt" } else { "pm.verfehlt" });
        for p in self.xi.clone() { self.moral_wirkung(p, d, 0, grund); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ansprache_vor_dem_spiel() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        while c.today_match().is_none() { c.end_day().unwrap(); }
        let e = c.spiel_erwartung().unwrap();
        assert!(e.einordnung < 5 && !e.gruende.is_empty());
        c.auto_lineup();
        let m0: f32 = c.xi.iter().map(|&p| c.world.players[p].morale).sum();
        c.teamgespraech_vor(e.ziel, 0, e.fokus).unwrap();
        assert!(c.teamgespraech_vor(e.ziel, 0, e.fokus).is_err(), "one talk per match");
        let _ = m0;
        c.teamgespraech_auswertung(2, 0);
        assert!(c.ansprache_vor.is_none());
    }
    /// Kai 26.12.: before a cup match the talk asked for "a point". Knock-out matches offer and recommend it never, over two
    /// legs neither; league matches and the league phase keep it.
    #[test]
    fn kein_punkt_im_pokal() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let ci = c.world.cups.iter().position(|x| x.kind == 0 && x.teams.contains(&c.own)).unwrap();
        let g = *c.world.leagues[c.league()].teams.iter().find(|&&t| t != c.own).unwrap();
        for l in &mut c.world.leagues { l.fixtures.retain(|f| f.day != 71); }
        for x in &mut c.world.cups { x.fx.retain(|x| x.f.day != 71); }
        c.world.day = 71;
        let mut f = c.world.leagues[c.league()].fixtures[0];
        (f.h, f.a, f.day, f.hg, f.ag) = (c.own, g, 71, -1, -1);
        let stark = c.world.clubs[c.own].level;
        // (stage, leg, their level against ours) -> goal; None: a league match
        for (spiel, d, soll) in [(None, 1.5, 1), (None, 12.0, 1), (Some((3, 0)), 12.0, 1), (Some((20, 0)), 12.0, 2), (Some((20, 0)), 1.5, 0), (Some((33, 1)), 1.5, 2), (Some((20, 0)), -12.0, 0)] {
            let l = c.league();
            c.world.leagues[l].fixtures.retain(|f| f.day != 71);
            c.world.cups[ci].fx.retain(|x| x.f.day != 71);
            match spiel {
                None => c.world.leagues[l].fixtures.push(f),
                Some((stage, leg)) => c.world.cups[ci].fx.push(crate::cups::CupFx { f, stage, leg, neutral: false, pens: None, et: false, remis: 0 }),
            }
            c.world.clubs[g].level = stark + d;
            let e = c.spiel_erwartung().unwrap();
            if e.einordnung == 4 { continue; }
            assert_eq!((e.ziel, c.ziele_heute().contains(&1)), (soll, spiel.is_none_or(|s| s.0 < 10)), "{spiel:?} {d} {}", EINORDNUNG[e.einordnung]);
        }
    }
    /// Community report 26.12.: "<opponent> are in position 7 and have shown courage lately" before the first league match.
    /// Places only between clubs of one table with matches in it: not before the first one, not after friendlies, not
    /// against a club of another league; after the first league match they come again.
    #[test]
    fn plaetze_erst_nach_dem_ersten_ligaspiel() {
        use crate::inhalt::{t_in, variante_key, varianten, SPRACHEN};
        use crate::rest3::MIND_TABELLE;
        // every text with a place in it is on the list
        for (basis, liste) in [("ui.mind.text.favorit", MIND_TABELLE), ("ui.mind.text.offen", MIND_TABELLE), ("ui.mind.text.aussenseiter", MIND_TABELLE)] {
            let platz = ["%4", "%5"];
            for k in (0..varianten(basis)).map(|i| variante_key(basis, i)).filter(|k| !liste.contains(&k.as_str())) {
                for sp in SPRACHEN { assert!(!platz.iter().any(|w| t_in(sp, &k).contains(w)), "{k}: {}", t_in(sp, &k)); }
            }
        }
        // what comes out of the bags before the match: which variants were drawn
        let gezogen = |c: &mut Career| -> Vec<String> {
            c.me.zuletzt.clear();
            let f = c.next_match().unwrap();
            for _ in 0..12 { c.mensch.co_sperre.clear(); c.mind_games_frage(); c.duell_stimmen(f.h, f.a, 80.0, 80.0, c.world.clubs[f.h].squad[0], c.world.clubs[f.a].squad[0]); }
            c.me.zuletzt.iter().filter_map(|x| Some((x.0.strip_prefix("v:")?, x.1))).filter(|x| x.0.starts_with("ui.mind.") || x.0 == "ui.duell.coach.tabelle").map(|x| variante_key(x.0, x.1)).collect()
        };
        let tabelle = |v: &[String]| v.iter().any(|k| MIND_TABELLE.contains(&k.as_str())) || v.iter().any(|k| k.starts_with("ui.duell.coach.tabelle"));
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.cups.clear();
        let platz = |c: &Career| c.platzhalter_werte("standard", None).into_iter().find(|x| x.0 == "{platz}").unwrap().1;
        let bericht = |c: &Career| c.gegnerbericht().unwrap().1.iter().any(|z| z.starts_with(crate::inhalt::t("ui.taktik.form_platz").split("%1").next().unwrap()));
        let v = gezogen(&mut c);
        assert!(!v.is_empty() && !tabelle(&v) && platz(&c).is_empty() && !bericht(&c), "{v:?}");
        // a friendly changes nothing
        crate::game::gewertet(&mut c, 'T', 2, 0);
        assert!(!tabelle(&gezogen(&mut c)) && platz(&c).is_empty() && !bericht(&c));
        // after the first league matches of both the places are back
        crate::game::gewertet(&mut c, 'L', 2, 0);
        let (l, own) = (c.league(), c.own);
        let f = c.next_match().unwrap();
        let g = if f.h == own { f.a } else { f.h };
        if c.world.platz_gespielt(g).is_none() {
            assert!(!tabelle(&gezogen(&mut c)), "the opponent has not played yet");
            let x = c.world.leagues[l].fixtures.iter_mut().find(|x| x.hg < 0 && (x.h == g || x.a == g) && x.h != own && x.a != own).unwrap();
            (x.hg, x.ag) = (1, 1);
        }
        assert!(tabelle(&gezogen(&mut c)) && !platz(&c).is_empty() && bericht(&c));
        // a club of another league: two places that say nothing about each other
        let fremd = (0..c.world.clubs.len()).find(|&k| c.world.clubs[k].league != l).unwrap();
        assert!(c.world.plaetze(own, g).is_some() && c.world.plaetze(own, fremd).is_none());
    }
    /// Community report 25.12.: after a cup match "Three points are three points". Points and the table only after a
    /// league match, in every language.
    #[test]
    fn stimmen_nach_pokalspiel_ohne_punkte() {
        use crate::inhalt::{t_in, variante_key, varianten, Sprache};
        let sprachen: [(Sprache, &[&str]); 7] = [
            (Sprache::De, &["Punkt", "Tabelle"]), (Sprache::En, &[" point", "Point", " table"]), (Sprache::Es, &["punto", "la tabla"]), (Sprache::Fr, &["point", "classement"]),
            (Sprache::It, &[" punto", " punti", "classifica"]), (Sprache::Pt, &["ponto", "classificação"]), (Sprache::El, &["βαθμ"]),
        ];
        for wer in ["tv", "presse", "fans"] { for art in ["hoch", "sieg", "remis", "niederlage", "debakel"] {
            let basis = format!("ui.nach.{wer}.{art}");
            for k in (0..varianten(&basis)).map(|i| variante_key(&basis, i)).filter(|k| !NACH_PUNKTE.contains(&k.as_str())) {
                for (sp, worte) in sprachen { let t = t_in(sp, &k); assert!(!worte.iter().any(|w| t.contains(w)), "{k}: {t}"); }
            }
        } }
        // drawn from the bag: with the points after a league match, never without
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let ohne: Vec<String> = (0..12).map(|i| c.vkey_ohne("ui.nach.fans.sieg", NACH_PUNKTE, &i.to_string())).collect();
        assert!(ohne.iter().all(|k| !NACH_PUNKTE.contains(&k.as_str())), "{ohne:?}");
        assert!((0..12).any(|i| NACH_PUNKTE.contains(&c.vkey("ui.nach.fans.sieg", &i.to_string()).as_str())));
        // a whole cup match day
        for _ in 0..200 {
            let pokal = matches!(c.today_match(), Some((Wo::Pokal(_), _)));
            if c.today_match().is_some() {
                let r = c.prepare_match(None);
                c.apply_own_match(r);
                if pokal {
                    let mut r = c.last_result.clone().unwrap();
                    (r.hg, r.ag) = if r.h == c.own { (1, 0) } else { (0, 1) };
                    for _ in 0..4 { c.nach_stimmen(&r); }
                    let i = c.me.zuletzt.iter().filter(|x| x.0 == "v:ui.nach.tv.sieg").map(|x| x.1).collect::<Vec<_>>();
                    assert!(!i.is_empty() && !i.contains(&0), "{i:?}");
                    return;
                }
            }
            c.ultimatum = None;
            c.press = None;
            c.end_day().unwrap();
        }
        panic!("no cup match in 200 days");
    }
}

impl Career {
    /// The voices before the match (Fabian 29.12.): a TV pundit, then the other coach on how the match looks to him, the
    /// table, our record against each other or his last results, whatever is true today. Each from its own shuffle bag, so
    /// the next match sounds different.
    pub fn duell_stimmen(&mut self, h: usize, a: usize, sh: f32, sa: f32, key_h: usize, key_a: usize) -> Vec<String> {
        let (hn, an) = (self.world.clubs[h].name.clone(), self.world.clubs[a].name.clone());
        let d = sh + 4.0 - sa;
        let (fav, anderer, key) = if d >= 0.0 { (hn.clone(), an.clone(), key_h) } else { (an.clone(), hn.clone(), key_a) };
        let tv = if d.abs() >= 6.0 { "ui.duell.tv.fav" } else { "ui.duell.tv.offen" }; // roh
        let k = self.vkey(tv, &hn);
        let tv = crate::tf!(&k, fav, anderer, self.world.players[key].name.clone());
        let (opp, wir, fuer_ihn) = if h == self.own { (a, hn, -d) } else { (h, an, d) };
        let plaetze = self.world.plaetze(self.own, opp);
        let bilanz: i32 = self.spiele.iter().filter(|x| x.gegner == opp).map(|x| (x.gegentore as i32 - x.tore as i32).signum()).sum();
        let form = self.world.table(self.world.clubs[opp].league).into_iter().find(|x| x.club == opp).map(|x| x.form).unwrap_or_default();
        let dreimal = |z: char| form.len() >= 3 && form[form.len() - 3..].iter().all(|&x| x == z);
        let lage = if fuer_ihn >= 6.0 { "favorit" } else if fuer_ihn <= -6.0 { "aussenseiter" } else { "offen" }; // roh
        let themen = [(true, lage), (plaetze.is_some(), "tabelle"), (bilanz > 0, "bilanz_gut"), (bilanz < 0, "bilanz_schlecht"), (dreimal('S'), "serie"), (dreimal('N'), "krise")]; // roh
        let wahl: Vec<usize> = (0..themen.len()).filter(|&i| themen[i].0).collect();
        let thema = themen[self.variante_aus("duell.coach", &wahl, &wir)].1; // roh
        let k = self.vkey(&format!("ui.duell.coach.{thema}"), &wir); // roh
        let (rw, rg) = plaetze.unwrap_or_default();
        vec![tv, crate::tf!(&k, wir, rw, rg)]
    }
}

/// Voices after the match about points or the table: not after a cup match (community report 25.12.).
const NACH_PUNKTE: &[&str] = &["ui.nach.tv.sieg", "ui.nach.tv.remis.2", "ui.nach.presse.sieg.1", "ui.nach.presse.remis.1", "ui.nach.fans.sieg", "ui.nach.fans.remis.1"];

impl Career {
    /// Voices on our result after the match (Fabian 24.11.): pundit, press and the fans, by win/draw/defeat and margin.
    pub fn nach_stimmen(&mut self, res: &crate::world::MatchResult) -> Vec<String> {
        let heim = res.h == self.own;
        let (g, gg) = if heim { (res.hg, res.ag) } else { (res.ag, res.hg) };
        let geg = self.world.clubs[if heim { res.a } else { res.h }].name.clone();
        let ich = self.world.clubs[self.own].name.clone();
        let art = if g > gg + 2 { "hoch" } else if g > gg { "sieg" } else if g == gg { "remis" } else if gg > g + 2 { "debakel" } else { "niederlage" }; // roh
        let pokal = self.um_pokal(art);
        let mut v = vec![];
        for wer in ["tv", "presse", "fans"] { // roh
            let k = if pokal { self.vkey_ohne(&format!("ui.nach.{wer}.{art}"), NACH_PUNKTE, &geg) } else { self.vkey(&format!("ui.nach.{wer}.{art}"), &geg) };
            v.push(crate::tf!(&k, ich.clone(), geg.clone(), format!("{g}:{gg}")));
        }
        v
    }
}
