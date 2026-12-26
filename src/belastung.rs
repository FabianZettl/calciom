//! Load and relapses (Fabian 01.12.2026): the old injury can come back in a start made too early, many matches in the
//! legs slow the recovery (English weeks), the trip back from the national team costs fitness. Numbers: belastung.toml.
//! Each part can be switched off in the settings (`World::belastung_aus`, bits below).
use crate::game::*;
use crate::world::{Player, World};

pub const RUECKFALL: u8 = 1;
pub const DICHTE: u8 = 2;
pub const REISE: u8 = 4;
fn b(k: &str) -> f32 { crate::regeln::f("belastung", k) }
pub fn ueber(beine: f32) -> f32 { (beine - b("dichte.ab")).max(0.0) }
/// Distance in km between two (lon, lat) points.
fn km(a: (f32, f32), c: (f32, f32)) -> f32 {
    let (la, lc, dl) = (a.1.to_radians(), c.1.to_radians(), (c.0 - a.0).to_radians());
    let h = ((lc - la) / 2.0).sin().powi(2) + la.cos() * lc.cos() * (dl / 2.0).sin().powi(2);
    12742.0 * h.sqrt().min(1.0).asin()
}

/// A long injury is over (the player still has its name): the old spot is at risk for a while.
pub fn genesen(p: &mut Player, heute: u32) {
    let Some(v) = p.profil.verletzungen.last() else { return };
    if (v.3 as f32) < b("rueckfall.ab_tagen") { p.profil.behandlung = 0; return; }
    let dauer = ((v.3 as f32 * b("rueckfall.dauer_anteil")).min(b("rueckfall.dauer_hoechstens")) * crate::behandlung::fenster_faktor(p.profil.behandlung)).round() as u32;
    p.profil.behandlung = 0;
    p.profil.schon = Schon { von: heute, bis: heute + dauer, tage: v.3, art: p.inj_name.clone() };
}
/// The risk window after an injury: from and to (days of `World::heute`), days out and name of the injury.
#[derive(serde::Serialize, serde::Deserialize, Clone, Default, Debug, PartialEq)]
pub struct Schon { pub von: u32, pub bis: u32, pub tage: u16, pub art: String }

impl World {
    pub fn belastung_an(&self, teil: u8) -> bool { self.belastung_aus & teil == 0 }
    pub fn schont(&self, p: usize) -> bool { self.belastung_an(RUECKFALL) && self.players[p].profil.schon.bis > self.heute() }
    /// The relapse of a starter in this match: days out, or None.
    pub fn rueckfall_im_spiel(&mut self, p: usize) -> Option<u16> {
        if !self.schont(p) { return None; }
        let (heute, s) = (self.heute(), self.players[p].profil.schon.clone());
        let r = self.verletzung_faktor(crate::id("spiel")).min(1.0) * b("rueckfall.je_start") * (s.bis - heute) as f32 / (s.bis - s.von).max(1) as f32;
        self.rng.chance(r).then(|| (s.tage as f32 * b("rueckfall.ausfall_anteil")).max(b("rueckfall.ausfall_mindestens")).round() as u16)
    }
    /// The factor on the injury risk in a match for tired legs.
    /// Proneness around 1 (0.6 robust … 1.5 prone) from the robustness of the profile, as the medical light uses it
    /// (mysteini 07.12.): on every injury risk of a match and of training.
    pub fn anfaelligkeit(&self, p: usize) -> f32 { crate::pages::robustheit(&self.players[p]).map(|r| 1.5 - 0.9 * r / 100.0).unwrap_or(1.0) }
    pub fn muede_beine_risiko(&self, p: usize) -> f32 { if self.belastung_an(DICHTE) { 1.0 + b("dichte.verletzung_je") * ueber(self.players[p].profil.beine) } else { 1.0 } }
    /// The last day of an international break: the trip back costs fitness, by distance. Returns (player, points).
    pub fn reise_rueckkehr(&mut self, day: u32) -> Vec<(usize, f32)> {
        if !self.belastung_an(REISE) || !self.pausen().iter().any(|x| x.1 == day) { return vec![]; }
        let mut out = vec![];
        for t in 0..self.nationalteams.len() {
            let Some(ziel) = crate::geo::land_von(&crate::nationen::name(self, self.nationalteams[t].nat)).map(crate::geo::mitte) else { continue };
            let mut kader = self.nationalteams[t].kader.clone();
            kader.sort_by(|x, y| self.players[*y].ovr.partial_cmp(&self.players[*x].ovr).unwrap());
            for (i, p) in kader.into_iter().enumerate() {
                if self.players[p].team < 0 || self.players[p].inj > 0 { continue; }
                let Some((x, y, _)) = crate::geo::lage(self, self.players[p].team as usize) else { continue };
                // the eleven and three substitutes played (laenderspiel_spielen)
                let halb = if i < 14 { 1.0 } else { 0.5 };
                let ab = (b("reise.grund") + b("reise.je_1000km") * 2.0 * km((x, y), ziel) / 1000.0).min(b("reise.hoechstens")) * halb;
                let pl = &mut self.players[p];
                pl.fit = (pl.fit - ab).max(20.0);
                out.push((p, ab));
            }
        }
        out
    }
}

impl Career {
    /// Own club: what the trip back cost, for those who feel it.
    pub fn reise_folgen(&mut self, r: &[(usize, f32)]) {
        let own = self.own as i32;
        let mut z = vec![];
        for &(p, ab) in r.iter().filter(|x| x.1 >= b("reise.hinweis_ab")) {
            if self.world.players[p].team != own { continue; }
            let (n, land) = (self.world.players[p].name.clone(), crate::nationen::name_anzeige(&self.world, self.world.players[p].nat));
            let k = self.vkey("ui.bl.reise.zeile", &n);
            z.push(crate::tf!(&k, n, land, format!("{:.0}", ab)));
        }
        if z.is_empty() { return; }
        let abs = self.abs().to_string();
        let titel = self.vkey("ui.bl.reise.titel", &abs);
        self.msg(1, crate::inhalt::t("med.vg.absender"), crate::inhalt::t(&titel), &z.join(crate::id("\n")), Action::None);
    }
    /// Own club, daily: the physio names who is back from a long injury; every second week the assistant names those with
    /// many matches in the legs.
    pub fn beine_tag(&mut self) {
        let heute = self.world.heute();
        let sq = self.world.clubs[self.own].squad.clone();
        for &p in &sq {
            let s = self.world.players[p].profil.schon.clone();
            if s.von != heute || !self.world.schont(p) { continue; }
            let n = self.world.players[p].name.clone();
            let k = self.vkey("ui.bl.zurueck", &n);
            let text = crate::tf!(&k, n.clone(), s.art, s.bis - heute);
            self.msg(1, crate::inhalt::t("med.vg.absender"), &crate::tf!("ui.bl.zurueck_titel", n), &text, Action::None);
        }
        // shortcut: the pause between two notes is the calendar (every second week), a stored day when it gets more kinds
        if !self.world.belastung_an(DICHTE) || heute % 14 != 1 { return; }
        let v: Vec<String> = sq.iter().filter(|&&p| self.world.players[p].inj == 0 && self.world.players[p].profil.beine >= b("dichte.hinweis_ab")).map(|&p| self.world.players[p].name.clone()).collect();
        if (v.len() as f32) < b("dichte.hinweis_spieler") { return; }
        let co = self.co_name.clone();
        let (titel, text) = (self.vkey("ui.bl.dichte_titel", &heute.to_string()), self.vkey("ui.bl.dichte", &heute.to_string()));
        self.msg(1, &co, crate::inhalt::t(&titel), &crate::tf!(&text, v.join(", ")), Action::None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") }
    #[test]
    fn rueckfall_nur_in_der_schonzeit() {
        let mut c = karriere();
        let p = c.squad()[1];
        let w = &mut c.world;
        w.players[p].inj = 1;
        w.players[p].inj_name = "X".into();
        w.players[p].profil.verletzungen.push((0, 0, "X".into(), 40));
        w.recover_all();
        assert!(w.schont(p) && w.players[p].profil.schon.tage == 40);
        let n = (0..4000).filter(|_| w.rueckfall_im_spiel(p).is_some_and(|t| t == 24)).count();
        assert!((200..360).contains(&n), "about 7 percent on the first day: {n}");
        w.belastung_aus = RUECKFALL;
        assert!(!w.schont(p) && w.rueckfall_im_spiel(p).is_none());
        // a short injury leaves no risk
        w.belastung_aus = 0;
        let q = w.clubs[0].squad[2];
        w.players[q].inj = 1;
        w.players[q].profil.verletzungen.push((0, 0, "X".into(), 7));
        w.recover_all();
        assert!(!w.schont(q));
    }
    /// A relapse in a match: out with the same injury, named as a relapse, also through the minutes drawn again.
    #[test]
    fn rueckfall_kommt_im_spiel_an() {
        let mut c = karriere();
        let h = c.world.heute();
        let mut gesehen = false;
        for k in 0..200 {
            for p in c.world.clubs[0].squad.clone() { let pl = &mut c.world.players[p]; pl.inj = 0; pl.fit = 100.0; pl.profil.schon = Schon { von: h, bis: h + 28, tage: 56, art: "Kreuzband".into() }; }
            let r = c.world.play(0, 1, k % 2, None, None);
            if let Some(&p) = r.rueckfall.first() {
                c.world.apply_stats(&r, "liga");
                let pl = &c.world.players[p];
                assert!(pl.inj >= 34 && pl.inj_name == "Kreuzband" && pl.profil.schon.bis == 0, "{} {}", pl.inj, pl.inj_name);
                gesehen = true;
                break;
            }
        }
        assert!(gesehen);
    }
    /// A match every 3–4 days leaves a regular clearly more tired than one a week; switched off it is as before.
    #[test]
    fn englische_wochen_kosten_frische() {
        let lauf = |abstand: usize, aus: u8| {
            let mut w = crate::world::testwelt(7);
            w.belastung_aus = aus;
            for p in w.players.iter_mut() { p.gf = 0.0; p.fit = 100.0; }
            let p = w.clubs[0].squad[1];
            let mut vor = 100.0;
            for t in 0..36 {
                if t % abstand == 0 { vor = w.players[p].fit; let pl = &mut w.players[p]; pl.fit -= 16.0; pl.profil.beine += 1.0; }
                w.recover_all();
            }
            vor
        };
        assert!(lauf(7, 0) >= 99.0, "one match a week stays fresh: {}", lauf(7, 0));
        assert!(lauf(3, 0) < lauf(3, DICHTE) - 5.0, "{} {}", lauf(3, 0), lauf(3, DICHTE));
    }
    #[test]
    fn reise_kostet_frische() {
        assert!((km((13.4, 52.5), (-58.4, -34.6)) - 11900.0).abs() < 300.0, "Berlin–Buenos Aires");
        let mut w = Career::new(crate::world::testwelt(4), 3, "Test").world;
        for p in w.players.iter_mut() { p.nat = 210; p.fit = 100.0; }
        let nat = 210;
        let kader: Vec<usize> = w.clubs[0].squad.iter().copied().take(16).collect();
        w.nationalteams = vec![crate::nationalteams::Nationalteam { nat, kader: kader.clone(), ..Default::default() }];
        let tag = w.pausen()[0].1;
        assert!(w.reise_rueckkehr(tag - 1).is_empty());
        let r = w.reise_rueckkehr(tag);
        assert_eq!(r.len(), 16, "everybody called up");
        assert!(r.iter().all(|x| x.1 > 0.0 && w.players[x.0].fit < 100.0));
        let mut c = Career::new(crate::world::testwelt(4), 3, "Test");
        let (p, q) = (c.squad()[0], c.squad()[1]);
        c.world.players[p].nat = nat;
        let n = c.inbox.len();
        c.reise_folgen(&[(p, 12.0), (q, 3.0)]);
        assert!(c.inbox.len() == n + 1 && c.inbox.iter().any(|m| m.body.contains(&c.world.players[p].name) && m.body.contains("12")), "only the long trip is named");
        w.belastung_aus = REISE;
        assert!(w.reise_rueckkehr(tag).is_empty());
    }
}

/// `calciom --verletzungs-probe <save.json> [days]` (mysteini 07.12.): plays the days on a loaded copy without the FL27
/// world (nothing is written, the save stays as it is) and counts the new injuries and how many are out at a time.
pub fn verletzungs_probe(pfad: &str, tage: u32) -> Result<String, String> {
    let mut c = crate::game::load(std::path::Path::new(pfad))?;
    c.fl27_welt = Default::default();
    let vorher: Vec<usize> = c.world.players.iter().map(|p| p.profil.verletzungen.len()).collect();
    let ids: Vec<u32> = c.world.players.iter().map(|p| p.id).collect();
    let own_l = c.world.clubs[c.own].league;
    let ligen: Vec<usize> = (0..c.world.leagues.len()).filter(|&l| c.world.leagues[l].detail <= 1).collect();
    let mut aus = vec![0f64; c.world.leagues.len()];
    let mut aus_eigen = 0f64;
    let mut gespielt = 0u32;
    for _ in 0..tage {
        if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
        c.ultimatum = None;
        c.fired = false;
        if c.end_day().is_err() { break; }
        gespielt += 1;
        for &l in &ligen { aus[l] += c.world.leagues[l].teams.iter().map(|&k| c.world.clubs[k].squad.iter().filter(|&&p| c.world.players[p].inj > 0).count()).sum::<usize>() as f64; }
        aus_eigen += c.world.clubs[c.own].squad.iter().filter(|&&p| c.world.players[p].inj > 0).count() as f64;
    }
    let neu = |p: usize| if c.world.players[p].id == ids.get(p).copied().unwrap_or(u32::MAX) { c.world.players[p].profil.verletzungen.len().saturating_sub(vorher[p]) } else { 0 };
    let mut out = vec![format!("{gespielt} Tage simuliert (ohne FL27, nichts gespeichert)")];
    let mut zeile = |l: usize| {
        let lg = &c.world.leagues[l];
        let n: usize = lg.teams.iter().flat_map(|&k| c.world.clubs[k].squad.iter()).map(|&p| neu(p)).sum();
        let t = lg.teams.len().max(1) as f64;
        let st: Vec<u8> = lg.teams.iter().map(|&k| c.world.medizin_stufe(k)).collect();
        let (lo, hi) = (st.iter().min().copied().unwrap_or(0), st.iter().max().copied().unwrap_or(0));
        format!("{:<28} neue Verletzungen je Team {:>5.1} · im Schnitt gleichzeitig verletzt je Team {:>4.2} · Medizin Stufe {lo}–{hi}, Schnitt {:.1}", lg.key, n as f64 / t, aus[l] / t / gespielt.max(1) as f64, st.iter().map(|&x| x as f64).sum::<f64>() / t)
    };
    out.push(zeile(own_l));
    for &l in ligen.iter().filter(|&&l| l != own_l).take(8) { out.push(zeile(l)); }
    let eigen: Vec<String> = c.world.clubs[c.own].squad.iter().filter(|&&p| neu(p) > 0).map(|&p| { let pl = &c.world.players[p]; format!("{} ({})", pl.name, pl.profil.verletzungen.iter().rev().take(neu(p)).map(|v| format!("{} {} T.", v.2, v.3)).collect::<Vec<_>>().join(", ")) }).collect();
    out.push(format!("Eigener Verein: {} neue, im Schnitt gleichzeitig verletzt {:.2} · Medizin-Faktor {:.2} (Stufe {})", eigen.len(), aus_eigen / gespielt.max(1) as f64, c.world.med_eigen.map_or(1.0, |x| x.1), if c.wi.an { c.wi.stufen[4] } else { c.world.medizin_stufe(c.own) }));
    for e in eigen { out.push(format!("  {e}")); }
    Ok(out.join("\n"))
}
