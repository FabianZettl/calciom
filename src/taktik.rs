//! Paket 4: tactics and match day in depth. Opponent report (core/gegner/bericht.py with gegner.toml), tactic verdict
//! and position suitability (taktikurteil.py / taktikeignung.py, heuristics of the original), set pieces, penalty
//! taker, captain, saved tactics, shirt numbers and the analysis after a match.
use crate::game::*;
use crate::regeln::f;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// Indices into the 25 abilities (pesdb::attr_de_t()).
const BALLKONTROLLE: usize = 1;
const DRIBBLING: usize = 2;
const FLACHPASS: usize = 4;
const ABSCHLUSS: usize = 6;
const KOPFBALL: usize = 7;
const STANDARDS: usize = 8;
const EFFET: usize = 9;
const SCHNELLIGKEIT: usize = 10;
const ANTRITT: usize = 11;
const SCHUSSKRAFT: usize = 12;
const SPRUNGKRAFT: usize = 13;
const AUSDAUER: usize = 16;

/// Set pieces and saved tactics (Paket 4).
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Standards { pub elfer: Option<u32>, pub freistoss: Option<u32>, pub ecken: Option<u32>, pub kapitaen: Option<u32>,
    /// Vice-captain chosen by the coach: wears the armband when the captain is not in the starting eleven.
    pub vize: Option<u32>, pub vorlagen: Vec<(String, usize, crate::game::Tactic)>,
    /// The eleven of each saved tactic, same index; None or missing for one saved before 25.12.2026.
    pub vorlagen_elf: Vec<Option<VorlageElf>>,
    /// Role per slot of the starting eleven (rollen.json ids) and instruction per player (anweisungen_t()).
    pub rollen: Vec<(usize, String)>, pub anweisungen: Vec<(u32, u8)>,
    /// Role per slot without the ball (spielideen.toml [ohne_ball]); `rollen` is the one with the ball.
    pub rollen_ohne: Vec<(usize, String)>,
    /// Only read: the chosen player types of the test builds of 28.12., moved to Profil.typ on loading.
    #[serde(skip_serializing)]
    pub spielertyp: Vec<(u32, String)> }

/// What a saved tactic keeps beside formation and style: the men (by id) and everything set for their places.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct VorlageElf { pub elf: Vec<u32>,
    /// The role with the ball of each of them (Player.style).
    pub stile: Vec<u8>,
    /// The player type chosen for each of them (Profil.typ).
    pub typen: Vec<String>, pub bank: Vec<u32>, pub frei: [Vec<(f32, f32)>; 3], pub ball: Option<usize>, pub gegen: Option<usize>, pub t9: crate::taktik9::Taktik9,
    pub vorgaben: [u8; 4], pub rollen: Vec<(usize, String)>, pub rollen_ohne: Vec<(usize, String)>, pub anweisungen: Vec<(u32, u8)>,
    /// Penalties, free kicks, corners.
    pub schuetzen: [Option<u32>; 3] }

pub fn anweisungen_t() -> [&'static str; 4] { [crate::inhalt::t("programm.intensitaet.normal"), crate::inhalt::t("ui.taktik.nach_vorn"), crate::inhalt::t("taktik.spielweise.schalter.7.1"), crate::inhalt::t("ui.taktik.pressen")] }
/// The roles of a position (config/taktik/rollen.json positionen), with German names.
pub fn rollen_fuer(slot: &str) -> Vec<(&'static str, &'static str)> {
    let i = crate::pesdb::pos_index(slot) as u64;
    crate::mensch::arr("rollen", "rollen").iter().filter(|r| r["positionen"].as_array().map_or(false, |a| a.iter().any(|x| x.as_u64() == Some(i)))).map(|r| { let id = r["id"].as_str().unwrap(); (id, rolle_de(id)) }).collect()
}
pub fn rolle_de(id: &str) -> &'static str {
    match id { "ball_playing_defender" => crate::inhalt::t("ui.taktik.spielstarker_verteidiger"), "stopper" => crate::inhalt::t("ui.taktik.vorstopper"), "cover_defender" => crate::inhalt::t("ui.taktik.absichernder_verteidiger"), "defensive_fullback" => crate::inhalt::t("taktik.rolle.defensive_fullback"), "attacking_fullback" => crate::inhalt::t("taktik.rolle.attacking_fullback"),
        "inverted_fullback" => crate::inhalt::t("taktik.rolle.inverted_fullback"), "holding_midfielder" => crate::inhalt::t("ui.taktik.abraeumer"), "deep_lying_playmaker" => crate::inhalt::t("taktik.rolle.deep_lying_playmaker"), "ball_winning_midfielder" => crate::inhalt::t("en2.typ.balleroberer"), "box_to_box" => "Box-to-Box", "advanced_playmaker" => crate::inhalt::t("ui.taktik.spielmacher"),
        "shadow_striker" => crate::inhalt::t("aka.pos.hs"), "traditional_winger" => crate::inhalt::t("ui.taktik.klassischer_fluegel"), "inverted_winger" => crate::inhalt::t("ui.taktik.inverser_fluegel"), "inside_forward" => crate::inhalt::t("ui.taktik.inside_forward"), "wide_playmaker" => crate::inhalt::t("ui.taktik.fluegelspielmacher"), "advanced_forward" => crate::inhalt::t("ui.taktik.tiefe_spitze"),
        "target_forward" => crate::inhalt::t("en2.typ.zielspieler"), "deep_lying_forward" => crate::inhalt::t("ui.taktik.mitspielender_stuermer"), "false_nine" => crate::inhalt::t("taktik.rolle.false_nine"), _ => crate::inhalt::t("attributgruppe.Torwart") }
}
/// Ability index for the names of rollen.json / rollenwissen.json.
fn attr_index(n: &str) -> Option<usize> {
    Some(match n { "abschluss" => 6, "ausdauer" => 16, "balleroberung" => 18, "ballkontrolle" => 1, "defensivgeist" => 17, "dribbling" => 2, "flachpass" => 4, "steilpass" => 5, "koerperkontakt" => 14, "kopfball" => 7, "offensivgeist" => 0, "reflexe" => 23, "schnelligkeit" => 10, "antritt" => 11, "aggressivitaet" => 19, "schusskraft" => 12, _ => return None })
}
/// Hard minimums of a role the player misses (taktikeignung.py luecken): (ability, has, needs).
pub fn rollen_luecken(p: &Player, rolle: &str) -> Vec<(&'static str, f32, f32)> {
    if p.attrs.len() != 25 { return vec![]; }
    let Some(m) = crate::regeln::wert_oder("rollenwissen", &format!("rollen.{rolle}.mindest")).and_then(|v| v.as_object()) else { return vec![] };
    m.iter().filter_map(|(n, s)| { let i = attr_index(n)?; let s = s.as_f64()? as f32; (p.attrs[i] < s).then_some((crate::pesdb::attr_de_t()[i], p.attrs[i], s)) }).collect()
}

fn faehig(p: &Player, idx: &[usize]) -> Option<f32> { if p.attrs.len() != 25 { return None; } Some(idx.iter().map(|&i| p.attrs[i]).sum::<f32>() / idx.len() as f32) }
/// How good a player is at penalties (0), free kicks (1) or corners (2). Without abilities (the built-in world) attackers
/// and creators go first, or the strongest man would take everything, a holding midfielder too.
pub fn schuetzen_wert(p: &Player, art: u8) -> f32 {
    faehig(p, match art { 0 => &[ABSCHLUSS, SCHUSSKRAFT], 1 => &[STANDARDS, SCHUSSKRAFT], _ => &[STANDARDS, EFFET] })
        .unwrap_or_else(|| p.ovr - match p.pos.as_str() { "AMF" | "LWF" | "RWF" | "SS" => 0.0, "CF" => if art == 0 { 0.0 } else { 8.0 }, "CMF" | "LMF" | "RMF" => 5.0, _ => 15.0 }) // roh
}
fn mittel(v: Vec<Option<f32>>) -> Option<f32> { let w: Vec<f32> = v.into_iter().flatten().collect(); if w.is_empty() { None } else { Some(w.iter().sum::<f32>() / w.len() as f32) } }

/// Key figures of a squad from the abilities (bericht.py merkmale): pace of the wide players and centre-backs,
/// aerial duels, technique in midfield, finishing, set pieces.
pub fn merkmale(w: &World, c: usize) -> Vec<(&'static str, Option<f32>)> {
    let sq: Vec<&Player> = w.clubs[c].squad.iter().map(|&p| &w.players[p]).filter(|p| p.youth == 0 && p.inj == 0).collect();
    let beste = |pos: &[&str], n: usize| -> Vec<&Player> { let mut v: Vec<&Player> = sq.iter().copied().filter(|p| pos.contains(&p.pos.as_str())).collect(); v.sort_by(|a, b| b.ovr.partial_cmp(&a.ovr).unwrap()); v.truncate(n); v };
    let aussen = beste(&[crate::id("LB"), crate::id("RB"), crate::id("LMF"), crate::id("RMF"), crate::id("LWF"), crate::id("RWF")], 4);
    let iv = beste(&[crate::id("CB")], 3);
    let zentrum = beste(&[crate::id("DMF"), crate::id("CMF"), crate::id("AMF")], 4);
    let sturm = beste(&[crate::id("SS"), crate::id("CF"), crate::id("LWF"), crate::id("RWF")], 3);
    let mut alle: Vec<&Player> = sq.clone();
    alle.sort_by(|a, b| b.ovr.partial_cmp(&a.ovr).unwrap());
    vec![
        ("tempo_aussen", mittel(aussen.iter().map(|p| faehig(p, &[SCHNELLIGKEIT, ANTRITT])).collect())),
        ("tempo_abwehr", mittel(iv.iter().map(|p| faehig(p, &[SCHNELLIGKEIT, ANTRITT])).collect())),
        (crate::id("luftduelle"), mittel(iv.iter().map(|p| faehig(p, &[SPRUNGKRAFT, KOPFBALL])).collect())),
        ("technik_zentrum", mittel(zentrum.iter().map(|p| faehig(p, &[BALLKONTROLLE, DRIBBLING, FLACHPASS])).collect())),
        (crate::id("abschluss"), mittel(sturm.iter().map(|p| faehig(p, &[ABSCHLUSS, SCHUSSKRAFT])).collect())),
        (crate::id("standards"), mittel(alle.iter().take(5).map(|p| faehig(p, &[STANDARDS, EFFET])).collect())),
        ("luft_angriff", mittel(sturm.iter().map(|p| faehig(p, &[SPRUNGKRAFT, KOPFBALL])).collect())),
    ]
}
pub fn bereich_wort(b: &str) -> &'static str {
    match b { "tempo_aussen" => crate::inhalt::t("ui.taktik.tempo_auf_aussen"), "tempo_abwehr" => crate::inhalt::t("ui.taktik.tempo_in_der_innenverteidigung"), "luftduelle" => crate::inhalt::t("ui.taktik.kopfballstaerke_hinten"), "technik_zentrum" => crate::inhalt::t("gb.bereich.technik_zentrum"), "abschluss" => crate::inhalt::t("ui.taktik.abschlussstaerke"), "standards" => crate::inhalt::t("attribut.Standardausfuehrung"), _ => crate::inhalt::t("ui.taktik.kopfballstaerke_vorne") }
}
/// Where the opponent is vulnerable (bericht.py schwaechen): clearly below the own squad (3 points) or below the
/// absolute limits for aerial duels and pace of the centre-backs (66) is a weakness, clearly above a strength.
pub fn schwaechen(w: &World, gegner: usize, eigen: usize) -> Vec<(&'static str, bool, f32)> {
    let (g, e) = (merkmale(w, gegner), merkmale(w, eigen));
    let ab = f("gegner", "schwelle.abstand");
    let mut aus = vec![];
    for (i, (bereich, gw)) in g.iter().enumerate() {
        let Some(gw) = *gw else { continue };
        let abstand = e[i].1.map(|r| gw - r);
        let abs_schwach = (*bereich == crate::id("luftduelle") && gw < f("gegner", "schwelle.luft_schwach")) || (*bereich == "tempo_abwehr" && gw < f("gegner", "schwelle.iv_tempo_schwach"));
        if (abs_schwach && !abstand.map_or(false, |a| a >= ab)) || abstand.map_or(false, |a| a <= -ab) { aus.push((*bereich, true, abstand.unwrap_or(0.0))); }
        else if abstand.map_or(false, |a| a >= ab) { aus.push((*bereich, false, abstand.unwrap())); }
    }
    aus.sort_by(|a, b| (!a.1).cmp(&!b.1).then(b.2.abs().partial_cmp(&a.2.abs()).unwrap()));
    aus
}

/// The usual shirt numbers of a position's part (keeper, defence, midfield, attack), best first.
pub fn uebliche_nummern(pos: &str) -> &'static [u8] {
    match part_of(pos) { 0 => &[1, 12, 13, 21, 30, 33, 40], 1 => &[2, 3, 4, 5, 15, 16, 23, 24, 26, 28], 2 => &[6, 8, 10, 14, 17, 18, 20, 27], _ => &[9, 7, 11, 19, 29] }
}
impl Career {
    /// The opponent report before a match (gegner/bericht.py): strength, form, key players, strengths and weaknesses, a plan.
    pub fn gegnerbericht(&self) -> Option<(String, Vec<String>)> {
        let f_ = self.next_match()?;
        let g = if f_.h == self.own { f_.a } else { f_.h };
        let gn = self.world.clubs[g].name.clone();
        let mut zeilen = vec![];
        let st = crate::mensch::kaderstaerke(&self.world, g) - crate::mensch::kaderstaerke(&self.world, self.own);
        zeilen.push(crate::tf!("scouting.staerke", if st >= 3.0 { crate::inhalt::t("ui.taktik.klar_staerker_als_wir") } else if st >= 1.0 { crate::inhalt::t("ui.taktik.etwas_staerker") } else if st <= -3.0 { crate::inhalt::t("ui.taktik.klar_schwaecher_als_wir") } else if st <= -1.0 { crate::inhalt::t("ui.taktik.etwas_schwaecher") } else { crate::inhalt::t("ui.world.auf_augenhoehe") }));
        let table = self.world.table(self.world.clubs[g].league);
        if let Some(r) = table.iter().find(|r| r.club == g && r.p > 0) { zeilen.push(crate::tf!("ui.taktik.form_platz", r.form.iter().map(|ch| crate::inhalt::t(&format!("ui.form.{ch}"))).collect::<String>(), table.iter().position(|x| x.club == g).unwrap() + 1)); }
        let stil = match self.world.clubs[g].style { -1 => crate::inhalt::t("ui.taktik.steht_tief_und_kontert"), 1 => crate::inhalt::t("ui.taktik.spielt_offensiv_nach_vorn"), _ => crate::inhalt::t("ui.taktik.spielt_ausgewogen") };
        zeilen.push(crate::tf!("ui.taktik.spielweise", gn, stil));
        // the danger men: field players (a goalkeeper with "0 goals so far" was named first)
        let mut beste: Vec<usize> = self.world.clubs[g].squad.iter().copied().filter(|&p| self.world.players[p].youth == 0 && self.world.verfuegbar(p) && self.world.players[p].pos != "GK").collect();
        beste.sort_by(|a, b| (self.world.players[*b].ovr + self.world.players[*b].goals as f32).partial_cmp(&(self.world.players[*a].ovr + self.world.players[*a].goals as f32)).unwrap());
        let n = f("gegner", "schluessel.anzahl") as usize;
        zeilen.push(crate::tf!("ui.taktik.schluesselspieler", beste.iter().take(n).map(|&p| { let pl = &self.world.players[p]; format!("{} ({}{})", pl.name, pos_de(&pl.pos), if pl.goals as f32 >= f("gegner", "schluessel.torjaeger_ab") { crate::tf!("ui.taktik.tore", pl.goals) } else { String::new() }) }).collect::<Vec<_>>().join(", ")));
        let sw = schwaechen(&self.world, g, self.own);
        let schw: Vec<&str> = sw.iter().filter(|x| x.1).map(|x| bereich_wort(x.0)).collect();
        let stark: Vec<&str> = sw.iter().filter(|x| !x.1).map(|x| bereich_wort(x.0)).collect();
        if !schw.is_empty() { zeilen.push(crate::tf!("ui.taktik.verwundbar", schw.join(", "))); }
        if !stark.is_empty() { zeilen.push(crate::tf!("ui.taktik.vorsicht", stark.join(", "))); }
        // the plan (bericht.py empfehlung): attack the weakest area, protect against the strongest
        let plan = match sw.iter().find(|x| x.1).map(|x| x.0) {
            Some("tempo_abwehr") => crate::inhalt::t("ui.taktik.steilpaesse_hinter_die_abwehr_die"),
            Some("luftduelle") => crate::inhalt::t("ui.taktik.flanken_und_standards_in_den"),
            Some("tempo_aussen") => crate::inhalt::t("ui.taktik.ueber_die_fluegel_kommen_auf"),
            Some("technik_zentrum") => crate::inhalt::t("ui.taktik.im_zentrum_frueh_stoeren_dort"),
            Some(_) => crate::inhalt::t("ui.taktik.geduldig_aufbauen_und_die_luecken"),
            None => if st >= 3.0 { crate::inhalt::t("ui.taktik.kompakt_stehen_und_auf_konter") } else { crate::inhalt::t("ui.taktik.das_eigene_spiel_durchziehen") },
        };
        zeilen.extend(self.fl27_gegnerzeile(g));
        zeilen.extend(self.gegner_erwartung(g));
        zeilen.extend(self.denk_zeilen(g));
        zeilen.push(crate::tf!("ui.taktik.plan", plan));
        Some((gn, zeilen))
    }
    /// The opponent's key players (strength and goals), as the report names them.
    pub fn schluesselspieler(&self) -> Vec<usize> {
        let Some(f_) = self.next_match() else { return vec![] };
        let g = if f_.h == self.own { f_.a } else { f_.h };
        // the danger men: field players (a goalkeeper with "0 goals so far" was named first)
        let mut beste: Vec<usize> = self.world.clubs[g].squad.iter().copied().filter(|&p| self.world.players[p].youth == 0 && self.world.verfuegbar(p) && self.world.players[p].pos != "GK").collect();
        beste.sort_by(|a, b| (self.world.players[*b].ovr + self.world.players[*b].goals as f32).partial_cmp(&(self.world.players[*a].ovr + self.world.players[*a].goals as f32)).unwrap());
        beste.truncate(f("gegner", "schluessel.anzahl") as usize);
        beste
    }
    /// Any club's key players for its page: the same measure on the SHOWN strength, so the choice gives nothing away.
    pub fn leistungstraeger(&self, club: usize) -> Vec<usize> {
        let pl = |p: usize| &self.world.players[p];
        let mut v: Vec<usize> = self.world.clubs[club].squad.iter().copied().filter(|&p| pl(p).youth == 0 && self.world.verfuegbar(p) && pl(p).pos != "GK").collect();
        v.sort_by_cached_key(|&p| std::cmp::Reverse(self.staerke_schluessel(p) + 2 * pl(p).goals as i32));
        v.truncate(f("gegner", "schluessel.anzahl") as usize);
        v
    }
    /// The probable eleven of any club for its page, from what everyone can see: how often he played this season, then the
    /// base SHOWN (form, morale and fitness are not public). The opponent report and the simulation keep `gegner_elf`.
    pub fn bekannte_elf(&self, club: usize) -> Vec<(String, usize, f32)> {
        let pl = |p: usize| &self.world.players[p];
        let meiste = self.world.clubs[club].squad.iter().map(|&p| pl(p).apps).max().unwrap_or(0).max(1) as f32;
        let g = f("vereinswelt", "vereinsseite.elf_einsaetze"); // roh
        self.world.elf_nach(club, self.gegner_lage(club).0, &|p| { let (a, b) = self.basis_range(p); (a + b) / 2.0 + g * pl(p).apps as f32 / meiste })
    }
    /// The day before a match the assistant sends the report.
    pub fn gegnerbericht_senden(&mut self) {
        if let Some((gn, mut z)) = self.gegnerbericht() {
            if let Some(f) = self.next_match() { let g = if f.h == self.own { f.a } else { f.h }; z.extend(self.vorbereitung_zeile(g)); z.extend(self.schiri_zeile(&f)); z.extend(self.wetter_zeile(&f).map(String::from)); z.extend(self.exverein_zeilen(f.h, f.a)); }
            let co = self.co_name.clone();
            self.msg(0, &co, &crate::tf!("ui.pages.gegnerbericht", gn), &z.join(" · "), Action::None);
            self.meldung_art(crate::pages::Art::Gegner, self.schluesselspieler());
            let g = self.next_match().map(|f| if f.h == self.own { f.a } else { f.h });
            if let Some(m) = self.inbox.first_mut() { m.vereine = g.into_iter().collect(); }
        }
    }
    /// Suitability of a player for a slot (taktikeignung.py): natural (main position or level 2), usable (level 1 or the
    /// same line), poor.
    pub fn eignung(&self, p: usize, slot: &str) -> u8 {
        let pl = &self.world.players[p];
        if pl.pos == slot { return 0; }
        if pl.pp.len() == 13 { let lv = pl.pp[crate::pesdb::pos_index(slot) as usize]; if lv == 2 { return 0; } if lv == 1 { return 1; } }
        if part_of(&pl.pos) == part_of(slot) { 1 } else { 2 }
    }
    /// The assistant's verdict on the tactic (taktikurteil.py heuristics): what the squad can carry and what not.
    pub fn taktikurteil(&self) -> Vec<String> {
        let mut v = vec![];
        let xi: Vec<(String, usize, f32)> = self.current_xi();
        let schlecht: Vec<String> = xi.iter().filter(|(s, p, _)| self.eignung(*p, s) == 2).map(|(s, p, _)| crate::tf!("ui.taktik.als", self.world.players[*p].name, pos_de(s))).collect();
        if !schlecht.is_empty() { v.push(crate::tf!("ui.taktik.ungewohnte_positionen", schlecht.join(", "))); }
        let m = merkmale(&self.world, self.own);
        let get = |k: &str| m.iter().find(|x| x.0 == k).and_then(|x| x.1);
        let ausdauer = mittel(xi.iter().map(|(_, p, _)| faehig(&self.world.players[*p], &[AUSDAUER])).collect());
        // rest defence and the final third (Fabian 29.11.)
        let hinten = self.absicherung_mit_ball();
        if (hinten as f32) < crate::regeln::f("spielideen", "wirkung.absicherung_soll") { v.push(crate::tf!("ui.taktik.absicherung_duenn", hinten)); }
        if self.t9.flanken >= 4 && get("luft_angriff").map_or(false, |l| l < crate::regeln::f("spielideen", "wirkung.flanken_luft_ab")) { v.push(crate::inhalt::t("ui.taktik.flanken_ohne_kopf").into()); }
        v.extend(self.fl27_trend());
        if self.tactic.pressing == 0 && ausdauer.map_or(false, |a| a < 68.0) { v.push(crate::inhalt::t("ui.taktik.hohes_pressing_kostet_kraft_die").into()); }
        if self.tactic.linie >= f("gegner", "schwelle.linie_hoch") as i32 && get("tempo_abwehr").map_or(false, |t| t < f("gegner", "schwelle.iv_tempo_schwach")) { v.push(crate::inhalt::t("ui.taktik.die_hohe_abwehrlinie_ist_riskant").into()); }
        if self.tactic.aufbau == 1 && get("technik_zentrum").map_or(false, |t| t < 68.0) { v.push(crate::inhalt::t("ui.taktik.kurzpassspiel_verlangt_technik_im_zentru").into()); }
        if get("tempo_aussen").map_or(false, |t| t >= f("gegner", "schwelle.tempo_hoch")) && self.tactic.breite == 1 { v.push(crate::inhalt::t("ui.taktik.wir_haben_schnelle_aussen_breiter").into()); }
        for (k, (slot, p, _)) in xi.iter().enumerate() {
            let Some(r) = self.std.rollen.iter().find(|x| x.0 == k).map(|x| x.1.clone()) else { continue };
            let _ = slot;
            if let Some((n, ist, soll)) = rollen_luecken(&self.world.players[*p], &r).first() { v.push(crate::tf!("ui.taktik.als_die_rolle_verlangt", self.world.players[*p].name, rolle_de(&r), n, format!("{:.0}", ist), format!("{:.0}", soll))); }
        }
        if v.is_empty() { v.push(crate::inhalt::t("ui.taktik.die_taktik_passt_zum_kader").into()); }
        v
    }
    /// Set-piece takers: the best by the matching abilities, unless the coach chose someone (Paket 4).
    pub fn schuetze(&self, art: u8) -> Option<usize> {
        let gewaehlt = match art { 0 => self.std.elfer, 1 => self.std.freistoss, 2 => self.std.ecken, _ => self.std.kapitaen };
        let im_team = |p: usize| self.xi.contains(&p);
        if let Some(id) = gewaehlt { if let Some(p) = self.pid(id) { if im_team(p) { return Some(p); } } }
        if art == 3 {
            // captain out of the eleven: the chosen vice, else the highest in the hierarchy who plays
            if let Some(p) = self.std.vize.and_then(|id| self.pid(id)).filter(|&p| im_team(p)) { return Some(p); }
            return self.xi.iter().copied().min_by_key(|&p| self.world.players[p].ps.rolle).or_else(|| self.kapitaen());
        }
        self.xi.iter().copied().max_by(|&a, &b| schuetzen_wert(&self.world.players[a], art).total_cmp(&schuetzen_wert(&self.world.players[b], art)))
    }
    pub fn schuetze_waehlen(&mut self, art: u8) {
        // cycles through the starting eleven
        let xi = self.xi.clone();
        if xi.is_empty() { return; }
        let jetzt = self.schuetze(art);
        let i = jetzt.and_then(|p| xi.iter().position(|&x| x == p)).map(|i| (i + 1) % xi.len()).unwrap_or(0);
        let id = Some(self.world.players[xi[i]].id);
        match art { 0 => self.std.elfer = id, 1 => self.std.freistoss = id, 2 => self.std.ecken = id, _ => { self.std.kapitaen = id; if self.std.vize == id { self.std.vize = None; } self.kapitaen_setzen(xi[i]); } }
    }
    /// The vice cycles through the starting eleven like a set-piece taker, never the captain himself.
    pub fn vize_waehlen(&mut self) {
        let kap = self.std.kapitaen.and_then(|id| self.pid(id));
        let xi: Vec<usize> = self.xi.iter().copied().filter(|&p| Some(p) != kap).collect();
        if xi.is_empty() { return; }
        let i = self.std.vize.and_then(|id| self.pid(id)).and_then(|p| xi.iter().position(|&x| x == p)).map(|i| (i + 1) % xi.len()).unwrap_or(0);
        self.std.vize = Some(self.world.players[xi[i]].id);
        if self.std.vize == self.std.kapitaen { self.std.vize = None; }
    }
    /// A captain chosen by the coach needs no leadership threshold (hierarchie.json).
    pub fn kapitaen_setzen(&mut self, p: usize) {
        for q in self.world.clubs[self.own].squad.clone() { if self.world.players[q].ps.rolle == 0 { self.world.players[q].ps.rolle = 1; } }
        self.world.players[p].ps.rolle = 0;
        let n = self.world.players[p].name.clone();
        self.moral_wirkung(p, 3.0, 0, crate::inhalt::t("ui.taktik.zum_kapitaen_ernannt"));
        self.grund(crate::inhalt::t("bereich.mannschaft"), "Kapitän", 0.0, &crate::tf!("ui.taktik.traegt_die_binde", n)); // roh
    }
    pub fn vorlage_speichern(&mut self) -> Result<(), String> {
        if self.std.vorlagen.len() >= 5 { return Err(crate::inhalt::t("ui.taktik.hoechstens_fuenf_vorlagen_loesche_erst").into()); }
        let n = crate::tf!("ui.taktik.vorlage", self.std.vorlagen.len() + 1, crate::world::formation_slots(self.formation).iter().filter(|s| **s != crate::id("GK")).count());
        let elf: Vec<usize> = self.current_xi().iter().map(|x| x.1).collect();
        let id = |v: &[usize]| v.iter().map(|&p| self.world.players[p].id).collect::<Vec<u32>>();
        let neu = VorlageElf { elf: id(&elf), stile: elf.iter().map(|&p| self.world.players[p].style).collect(), typen: elf.iter().map(|&p| self.world.players[p].profil.typ.clone()).collect(), bank: id(&self.bank), frei: [self.frei.clone(), self.frei_ball.clone(), self.frei_gegen.clone()], ball: self.formation_ball, gegen: self.formation_gegen,
            t9: self.t9.clone(), vorgaben: self.anweisungen, rollen: self.std.rollen.clone(), rollen_ohne: self.std.rollen_ohne.clone(), anweisungen: self.std.anweisungen.clone(), schuetzen: [self.std.elfer, self.std.freistoss, self.std.ecken] };
        self.std.vorlagen_elf.resize(self.std.vorlagen.len(), None);
        self.std.vorlagen_elf.push(Some(neu));
        self.std.vorlagen.push((n, self.formation, self.tactic.clone()));
        Ok(())
    }
    pub fn vorlage_loeschen(&mut self, i: usize) {
        self.std.vorlagen.remove(i);
        if i < self.std.vorlagen_elf.len() { self.std.vorlagen_elf.remove(i); }
    }
    /// Loads a saved tactic with its eleven. Whoever cannot play is replaced on his place only; the text for the coach
    /// names him, why, and who comes in. The assistant stops picking the team, or he would undo it before kick-off.
    pub fn vorlage_laden(&mut self, i: usize) -> String {
        let mut text = vec![crate::inhalt::t("ui.pages.taktik_geladen").to_string()];
        let Some((_, f_, t)) = self.std.vorlagen.get(i).cloned() else { return String::new() };
        self.formation_wechseln(f_, 0.0);
        self.frei.clear();
        self.tactic = t;
        // saved before the eleven was kept, or by the coach's former club: the best eleven as before
        let Some(m) = self.std.vorlagen_elf.get(i).cloned().flatten().filter(|m| m.elf.len() == 11 && m.elf.iter().any(|&x| self.pid(x).is_some())) else { self.auto_lineup(); return text.remove(0) };
        [self.frei, self.frei_ball, self.frei_gegen] = m.frei;
        (self.formation_ball, self.formation_gegen, self.t9, self.anweisungen) = (m.ball, m.gegen, m.t9, m.vorgaben);
        (self.std.rollen, self.std.rollen_ohne, self.std.anweisungen) = (m.rollen, m.rollen_ohne, m.anweisungen);
        [self.std.elfer, self.std.freistoss, self.std.ecken] = m.schuetzen;
        self.bank = m.bank.iter().filter_map(|&x| self.pid(x)).collect();
        let fehlt: Vec<Option<&str>> = m.elf.iter().map(|&x| self.fehlgrund(x)).collect();
        let wahl: Vec<usize> = m.elf.iter().zip(&fehlt).map(|(&x, g)| self.pid(x).filter(|_| g.is_none()).unwrap_or(usize::MAX)).collect();
        let (elf, _) = self.world.lineup_slots_mit(self.own, self.eigene_slots(), &wahl, &|p| self.co_zuschlag(p));
        if elf.len() != 11 { self.auto_lineup(); return text.remove(0); }
        self.xi = elf.iter().map(|x| x.1).collect();
        for (k, &p) in wahl.iter().enumerate() { if let (Some(pl), Some(&s)) = (self.world.players.get_mut(p), m.stile.get(k)) { pl.style = s; if let Some(t) = m.typen.get(k) { pl.profil.typ = t.clone(); } } }
        let name = |id: u32| self.world.players.iter().find(|p| p.id == id).map_or("?", |p| p.name.as_str());
        text.extend((0..11).filter_map(|k| Some(crate::tf!("ui.vorl.ersetzt", name(m.elf[k]), fehlt[k]?, self.world.players[self.xi[k]].name))));
        if std::mem::take(&mut self.co_lineup) { text.push(crate::inhalt::t("ui.vorl.co_aus").into()); }
        text.join("\n") // roh
    }
    /// Why the player with this id cannot start in the next match, None if he can.
    pub(crate) fn fehlgrund(&self, id: u32) -> Option<&'static str> {
        let Some(p) = self.pid(id) else { return Some(crate::inhalt::t("ui.vorl.weg")) };
        let w = &self.world;
        Some(crate::inhalt::t(if w.players[p].inj > 0 { "ui.merk.verletzt" } else if w.gesperrt(p) { "ui.wort.gesperrt" } else if w.abgestellt_bis(p).is_some() { "ui.vorl.nationalteam" }
            else if self.liga_gesperrt(p) || w.nicht_gemeldet.get(&p) == Some(&self.own) || !w.spielberechtigt(p, self.own) { "ui.vorl.gemeldet" } else if w.players[p].youth != 0 { "ui.vorl.weg" } else { return None }))
    }
    /// Change a shirt number (1…99, unique in the squad); FL27 gets it with the squad (PlayerAssignment).
    /// Only in a transfer window: during the season the numbers stay as registered.
    pub fn rueckennummer(&mut self, p: usize, d: i32) -> Result<(), String> {
        if self.in_window().is_none() { return Err(crate::inhalt::t("ui.nummer.nur_im_fenster").into()); }
        self.world.players[p].no = self.naechste_nummer(p, self.world.players[p].no, d);
        Ok(())
    }
    /// The next number from `n` in the direction `d` that no team mate wears.
    pub fn naechste_nummer(&self, p: usize, n: u8, d: i32) -> u8 {
        let belegt: Vec<u8> = self.world.clubs[self.own].squad.iter().filter(|&&q| q != p).map(|&q| self.world.players[q].no).collect();
        let mut n = n as i32;
        for _ in 0..99 { n = (n + d - 1).rem_euclid(99) + 1; if !belegt.contains(&(n as u8)) { break; } }
        n as u8
    }
    /// The numbers a new signing may pick in his welcome moment (Fabian 16.12.): none another first-team player wears;
    /// his own first, then the usual ones of his part, then the rest of 1…99.
    pub fn freie_nummern(&self, p: usize) -> Vec<u8> {
        let belegt: Vec<u8> = self.world.clubs[self.own].squad.iter().filter(|&&q| q != p && self.world.players[q].youth == 0).map(|&q| self.world.players[q].no).collect();
        let pl = &self.world.players[p];
        let mut out: Vec<u8> = vec![];
        for n in std::iter::once(pl.no).chain(uebliche_nummern(&pl.pos).iter().copied()).chain(1..=99) { if n > 0 && !belegt.contains(&n) && !out.contains(&n) { out.push(n); } }
        out
    }
    /// A new signing takes a free number at once, in a window or not: the window rule is for numbers already worn.
    pub fn nummer_neuzugang(&mut self, p: usize, n: u8) -> bool {
        if !self.freie_nummern(p).contains(&n) { return false; }
        self.world.players[p].no = n;
        true
    }
    /// Own first-team players without a number or with one already taken (new signings, promoted youth) get one: who was
    /// here first keeps his number, the newcomer his old one if free, else the first free of the usual ones for his part.
    pub fn nummern_vergeben(&mut self) { self.nummern_ordnen(self.own); }
    /// The same for the first team of any club (Lurchi 22.12.: two number 9s at an AI club, so FL27 got the first free
    /// number for one of them, a forward with the 1).
    pub fn nummern_ordnen(&mut self, club: usize) {
        let mut sq: Vec<usize> = self.world.clubs[club].squad.iter().copied().filter(|&p| self.world.players[p].youth == 0).collect();
        sq.sort_by_key(|&p| (self.world.players[p].no == 0, self.world.players[p].joined));
        // a new number is one nobody in the squad wears, so no one else has to change
        let getragen: Vec<u8> = sq.iter().map(|&p| self.world.players[p].no).collect();
        let mut belegt: Vec<u8> = vec![];
        for p in sq {
            let pl = &self.world.players[p];
            if pl.no != 0 && !belegt.contains(&pl.no) { belegt.push(pl.no); continue; }
            let Some(n) = uebliche_nummern(&pl.pos).iter().copied().chain(1..=99).find(|n| !belegt.contains(n) && !getragen.contains(n)) else { continue };
            belegt.push(n);
            self.world.players[p].no = n;
        }
    }
    /// Analysis after an own match (beobachter / taktikanalyse): grades per line, best and weakest, what to work on.
    pub fn analyse(&self, res: &MatchResult) -> String {
        let eigen: Vec<(usize, f32)> = res.ratings.iter().copied().filter(|r| self.world.players[r.0].team == self.own as i32).collect();
        if eigen.is_empty() { return String::new(); }
        let linie = |t: usize| { let v: Vec<f32> = eigen.iter().filter(|r| part_of(&self.world.players[r.0].pos) == t).map(|r| r.1).collect(); if v.is_empty() { None } else { Some(v.iter().sum::<f32>() / v.len() as f32) } };
        let namen = [crate::inhalt::t("gb2.sp.teil.tor"), crate::inhalt::t("achse.Abwehr"), crate::inhalt::t("gb2.vgl.mittel"), crate::inhalt::t("bericht.achse.angriff")];
        let teile: Vec<String> = (0..4).filter_map(|t| linie(t).map(|n| format!("{} {:.1}", namen[t], n))).collect();
        let best = eigen.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap();
        let schwach = eigen.iter().min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap();
        let home = res.h == self.own;
        let (sf, sg) = if home { res.shots } else { (res.shots.1, res.shots.0) };
        let ballbesitz = if home { res.possession } else { 100 - res.possession };
        let fazit = if sf < sg && ballbesitz < 45 { crate::inhalt::t("ui.taktik.wir_hatten_zu_wenig_vom") } else if sf > sg + 5 { crate::inhalt::t("ui.taktik.viele_abschluesse_an_der_chancenverwertu") } else { crate::inhalt::t("ui.taktik.ein_ausgeglichenes_spiel") };
        crate::tf!("ui.taktik.analyse_noten_je_mannschaftsteil_bester", teile.join(", "), self.world.players[best.0].name, format!("{:.1}", best.1), self.world.players[schwach.0].name, format!("{:.1}", schwach.1), sf, sg, ballbesitz, fazit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Reddit 14.12. (3-5-2 came into FL27 as 4-3-3): every formation of the tactics board reaches the game with each
    /// place inside the zone of its position code (fl27::ZONEN).
    #[test]
    fn formationen_in_den_fl27_zonen() {
        for f in 0..crate::world::FORMATIONS.len() {
            let (sl, sp) = (crate::world::formation_slots(f), crate::world::formation_spots(f));
            for (s, &(x, y)) in sl.iter().zip(sp.iter()) {
                let p = crate::fl27::platz_aus_lage(crate::pesdb::pos_index(s), x, y);
                let z = crate::fl27::ZONEN[p.0 as usize];
                assert!((z.0..=z.1).contains(&p.1) && (z.2..=z.3).contains(&p.2), "{} {s}: {p:?}", crate::world::FORMATIONS[f]);
            }
        }
    }
    /// Fabian 26.12.: a club's page names its key players by the strength shown, so an unknown star stays unknown.
    #[test]
    fn leistungstraeger_nach_angezeigter_staerke() {
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test"); // roh
        c.world.players.iter_mut().for_each(|p| p.goals = 0);
        let mut anders = 0;
        for k in (0..c.world.clubs.len()).filter(|&k| k != 2) {
            let w = c.leistungstraeger(k);
            let min = w.iter().map(|&p| c.staerke_schluessel(p)).min().unwrap_or(0);
            for &p in c.world.clubs[k].squad.iter().filter(|p| !w.contains(p)) {
                let pl = &c.world.players[p];
                if pl.youth > 0 || pl.pos == "GK" || !c.world.verfuegbar(p) { continue; }
                assert!(c.staerke_schluessel(p) <= min, "{} looks stronger than a key player", pl.name);
                if w.iter().any(|&x| c.world.players[x].ovr < pl.ovr) { anders += 1; }
            }
        }
        assert!(anders > 0, "the order follows the true strength");
    }
    /// A club's page picks its probable eleven by appearances and the strength shown: the true strength changes nothing,
    /// a regular plays before a stranger who looks as good, an injured one is out.
    #[test]
    fn bekannte_elf_ohne_wahre_staerke() {
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test"); // roh
        c.world.players.iter_mut().for_each(|p| p.apps = 0);
        let elf = |c: &Career, k: usize| c.bekannte_elf(k).into_iter().map(|x| x.1).collect::<Vec<_>>();
        let mut anders = 0;
        for k in (0..c.world.clubs.len()).filter(|&k| k != 2) {
            let e = elf(&c, k);
            assert_eq!(e.len(), 11, "{}", c.world.clubs[k].name);
            // within a position nobody on the bench looks stronger
            for &p in &e { for &q in c.world.clubs[k].squad.iter().filter(|q| !e.contains(q)) {
                let (a, b) = (&c.world.players[p], &c.world.players[q]);
                if a.pos != b.pos || b.youth > 0 || !c.world.verfuegbar(q) || c.bekannte_elf(k).iter().any(|x| x.1 == p && x.0 != a.pos) { continue; }
                assert!(c.staerke_schluessel(q) <= c.staerke_schluessel(p), "{} looks stronger than {}", b.name, a.name);
                if b.ovr > a.ovr { anders += 1; }
            } }
        }
        assert!(anders > 0, "the choice follows the true strength");
        // condition, morale and form are not public either
        let vorher = elf(&c, 5);
        for &p in &c.world.clubs[5].squad.clone() { let pl = &mut c.world.players[p]; (pl.fit, pl.morale, pl.form) = if vorher.contains(&p) { (30.0, 5.0, -5.0) } else { (100.0, 99.0, 5.0) }; }
        assert_eq!(elf(&c, 5), vorher);
        // the second keeper played every match: he is the one; injured, the other one again
        let tw = |c: &Career| c.bekannte_elf(5).into_iter().find(|x| x.0 == "GK").unwrap().1; // roh
        let erster = tw(&c);
        let zweiter = c.world.clubs[5].squad.iter().copied().find(|&p| p != erster && c.world.players[p].pos == "GK" && c.world.players[p].youth == 0).unwrap(); // roh
        c.world.players[zweiter].apps = 20;
        assert_eq!(tw(&c), zweiter);
        c.world.players[zweiter].inj = 10;
        assert_eq!(tw(&c), erster);
    }
    /// Discord 15.12.: 4-3-3 at kick-off and with the ball, 4-4-2 against it: each player takes the nearest 4-4-2 place.
    #[test]
    fn gegen_ball_naechster_platz() {
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test");
        c.formation = 0;
        c.formation_gegen = Some(1);
        let (s, sl) = (c.satz_slots(2), c.satz_spots(2));
        // 4-3-3: 0 GK, 1 RB, 2/3 CB, 4 LB, 5 DMF, 6/7 CMF, 8 RWF, 9 CF, 10 LWF
        assert_eq!((s[0], s[1], s[4]), ("GK", "RB", "LB"));
        assert_eq!((s[8], s[10]), ("RMF", "LMF"), "wingers drop to their own side");
        assert_eq!(s[9], "CF");
        assert_eq!(s.iter().filter(|x| **x == "CF").count(), 2);
        assert!(sl[8].0 > 0.5 && sl[10].0 < 0.5);
        // the same formation keeps everyone on his place
        c.formation_gegen = Some(0);
        assert_eq!(c.satz_spots(2), c.eigene_spots());
    }
    /// Discord 24.11.: players can be placed freely in the formations with and against the ball too.
    #[test]
    fn freie_plaetze_je_satz() {
        let mut c = Career::new(crate::world::testwelt(3), 2, "Test");
        assert_eq!(c.satz_spots(1), c.eigene_spots(), "no own formation with the ball: the kick-off one");
        c.formation_gegen = Some(1);
        let (mut a, mut b) = (c.satz_spots(2).to_vec(), crate::world::formation_spots(1).to_vec());
        a.sort_by(|x, y| x.partial_cmp(y).unwrap());
        b.sort_by(|x, y| x.partial_cmp(y).unwrap());
        assert_eq!(a, b, "the chosen formation's places, in the players' order");
        let mut f = c.satz_spots(2).to_vec();
        f[9] = (0.5, 0.9);
        *c.satz_frei(2) = f;
        assert_eq!(c.satz_spots(2)[9], (0.5, 0.9));
        assert_eq!(c.satz_spots(0), c.eigene_spots(), "kick-off untouched");
        assert_eq!(c.satz_slots(2).len(), 11);
    }
    #[test]
    fn gegnerbericht_und_urteil() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        let (_, z) = c.gegnerbericht().expect("a next match");
        assert!(c.schluesselspieler().iter().all(|&p| c.world.players[p].pos != "GK"), "no goalkeeper as danger man");
        assert!(z.iter().any(|l| l.starts_with("Plan:")));
        assert!(!c.taktikurteil().is_empty());
        let p = c.xi[3];
        c.rueckennummer(p, 1).unwrap();
        // a newcomer with a taken number gets a free one, the old holder keeps his
        let (q, alt) = (c.xi[4], c.world.players[p].no);
        c.world.players[q].no = alt;
        c.world.players[q].joined = 99;
        c.nummern_vergeben();
        assert_eq!(c.world.players[p].no, alt);
        assert_ne!(c.world.players[q].no, alt);
        // the same at an AI club after its transfers, by the daily step
        let sq: Vec<usize> = c.world.clubs[1].squad.iter().copied().filter(|&q| c.world.players[q].youth == 0).collect();
        let (alt, neu) = (sq[0], *sq.iter().find(|&&q| q != sq[0] && part_of(&c.world.players[q].pos) == 3).unwrap());
        c.world.players[alt].no = 9;
        c.world.players[neu].no = 9;
        c.world.players[neu].joined = 99;
        c.psyche_tag();
        assert_eq!(c.world.players[alt].no, 9);
        let mut nos: Vec<u8> = sq.iter().map(|&q| c.world.players[q].no).collect();
        nos.sort();
        nos.dedup();
        assert_eq!(nos.len(), sq.len(), "unique at the AI club too");
        c.world.day = 91;
        assert!(c.rueckennummer(p, 1).is_err(), "no changes outside a transfer window");
        c.world.day = 0;
        let nos: Vec<u8> = c.world.clubs[0].squad.iter().map(|&q| c.world.players[q].no).collect();
        assert_eq!(nos.iter().filter(|&&n| n == c.world.players[p].no).count(), 1, "numbers stay unique");
        c.vorlage_speichern().unwrap();
        c.tactic.pressing = 2;
        c.vorlage_laden(0);
        assert_ne!(c.tactic.pressing, 2);
        assert!(c.schuetze(0).is_some());
    }
    /// A saved tactic brings back its own eleven, bench, spots and takers; only who cannot play is replaced, and the
    /// assistant does not undo it before kick-off.
    #[test]
    fn vorlage_mit_elf() {
        let mut c = Career::new(crate::world::testwelt(3), 0, "Test");
        let (a, b) = (c.xi[9], c.xi[10]);
        c.xi.swap(9, 10);
        let ersatz = c.bank_fuer(&c.xi).into_iter().find(|&p| c.world.players[p].pos != "GK").unwrap(); // roh
        c.xi[5] = ersatz;
        let raus = c.squad().into_iter().filter(|p| !c.xi.contains(p)).last().unwrap();
        c.bank = vec![raus];
        let mut spots = c.eigene_spots().to_vec();
        spots[6].0 += 0.03;
        c.frei = spots.clone();
        c.formation_gegen = Some(1);
        c.std.freistoss = Some(c.world.players[a].id);
        c.std.rollen_ohne = vec![(3, "x".into())]; // roh
        let elf = c.xi.clone();
        c.vorlage_speichern().unwrap();
        let verstellen = |c: &mut Career| { c.formation = 1; c.frei.clear(); c.formation_gegen = None; c.std.freistoss = None; c.std.rollen_ohne.clear(); c.bank.clear(); c.auto_lineup(); c.co_lineup = true; };
        // the change goes through formation_wechseln: the template's formation gets its own cohesion back
        let own = c.own;
        c.world.clubs[own].fam = 80.0;
        c.formation_wechseln(1, 0.0);
        let neu = c.world.clubs[own].fam;
        assert!(neu < 80.0);
        c.vorlage_laden(0);
        assert_eq!(c.world.clubs[own].fam, 80.0);
        c.formation_wechseln(1, 0.0);
        assert_eq!(c.world.clubs[own].fam, neu, "and the other one keeps its own");
        verstellen(&mut c);
        let text = c.vorlage_laden(0);
        assert_eq!((c.xi.clone(), c.bank.clone(), c.frei.clone(), c.formation, c.formation_gegen), (elf.clone(), vec![raus], spots, 0, Some(1)));
        assert_eq!((c.std.freistoss, c.std.rollen_ohne.len(), c.co_lineup), (Some(c.world.players[a].id), 1, false));
        assert_eq!(text.lines().count(), 2, "loaded, and the assistant steps back: {text}");
        // one injured, one sold, one suspended: their places only
        let (verkauft, own) = (elf[2], c.own);
        c.world.players[b].inj = 20;
        c.world.players[elf[7]].susp = 1;
        c.world.clubs[own].squad.retain(|&p| p != verkauft);
        verstellen(&mut c);
        c.co_lineup = false;
        let text = c.vorlage_laden(0);
        for k in 0..11 { assert_eq!(c.xi[k] == elf[k], ![9, 2, 7].contains(&k), "place {k}"); }
        assert_eq!(text.lines().count(), 4, "{text}");
        for p in [b, verkauft, elf[7]] { assert!(text.contains(&c.world.players[p].name)); }
        assert_eq!(c.current_xi().iter().map(|x| x.1).collect::<Vec<_>>(), c.xi, "the match plays the same eleven");
        // saves from before: no eleven kept, and deleting keeps both lists in step
        let mut j = serde_json::to_value(&c.std).unwrap();
        j.as_object_mut().unwrap().remove("vorlagen_elf"); // roh
        c.std = serde_json::from_value(j).unwrap();
        c.auto_lineup();
        let beste = c.xi.clone();
        c.vorlage_laden(0);
        assert_eq!((c.xi.len(), c.frei.len()), (beste.len(), 0));
        c.vorlage_speichern().unwrap();
        c.vorlage_loeschen(0);
        assert!(c.std.vorlagen.len() == 1 && c.std.vorlagen_elf.len() == 1 && c.std.vorlagen_elf[0].is_some());
    }
}

/// One thing the assistant coach suggests against the next opponent, ready to apply with one click (Fabian 24.11.).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Vorschlag { Angriff(u8), Aufbau(u8), Breite(u8), Pressing(u8), Linie(i32), Tausch(usize, usize) }

impl Career {
    /// The opponent of the next match, if there is one.
    pub fn naechster_gegner(&self) -> Option<usize> { let f_ = self.next_match()?; Some(if f_.h == self.own { f_.a } else { f_.h }) }
    /// Season figures of a club in its league per match: goals for, against, points, xG, shots, pass accuracy, tackles.
    pub fn verein_zahlen(&self, club: usize) -> [f32; 7] {
        use crate::statistik as sx;
        let l = self.world.clubs[club].league;
        let tab = self.world.table(l);
        let Some(row) = tab.iter().find(|r| r.club == club) else { return [0.0; 7] };
        let sp = row.p.max(1) as f32;
        // shots and the like only over the matches that counted them: a live start takes over real results without them
        let v = self.world.vstat.iter().find(|x| x.club == club && x.l as usize == l && x.spiele > 0);
        let je = |i: usize| v.map_or(0.0, |x| sx::get(&x.eigen, i) as f32 / x.spiele as f32);
        [row.gf as f32 / sp, row.ga as f32 / sp, row.pts as f32 / sp, je(sx::XG) / 1000.0, je(sx::SCHUESSE), if je(sx::PAESSE) > 0.0 { je(sx::PAESSE_OK) / je(sx::PAESSE) * 100.0 } else { 0.0 }, je(sx::TACKL)]
    }
    /// What the assistant coach would change against the next opponent, each with its reason (at most five).
    pub fn gegner_vorschlaege(&self) -> Vec<(String, Vorschlag)> {
        let Some(g) = self.naechster_gegner() else { return vec![] };
        let t = |k: &str| crate::inhalt::t(k).to_string();
        let mut v: Vec<(String, Vorschlag)> = vec![];
        let st = crate::mensch::kaderstaerke(&self.world, g) - crate::mensch::kaderstaerke(&self.world, self.own);
        let tc = &self.tactic;
        // what FL27 measured goes first: it is what really happened on the pitch
        v.extend(self.fl27_vorschlaege(g));
        for (bereich, schwach, _) in schwaechen(&self.world, g, self.own) {
            match (bereich, schwach) {
                ("tempo_abwehr", true) if tc.aufbau != 0 => v.push((t("ui.gv.lang"), Vorschlag::Aufbau(0))), // roh
                ("luftduelle", true) | ("tempo_aussen", true) if tc.breite != 0 && !v.iter().any(|x| matches!(x.1, Vorschlag::Breite(_))) => v.push((t(if bereich == "luftduelle" { "ui.gv.flanken" } else { "ui.gv.fluegel" }), Vorschlag::Breite(0))), // roh
                ("technik_zentrum", true) if tc.pressing != 0 => v.push((t("ui.gv.pressing"), Vorschlag::Pressing(0))), // roh
                ("tempo_aussen", false) | ("tempo_abwehr", false) if tc.linie >= 6 => v.push((t("ui.gv.linie_tief"), Vorschlag::Linie(tc.linie - 2))), // roh
                _ => {}
            }
        }
        if st >= 3.0 && tc.angriff != 0 { v.push((t("ui.gv.kontern"), Vorschlag::Angriff(0))); }
        if st <= -3.0 && tc.angriff != 1 { v.push((t("ui.gv.ballbesitz"), Vorschlag::Angriff(1))); }
        // tired or out-of-form starters with a fresh man of the same position on the bench
        let bank: Vec<usize> = self.squad().into_iter().filter(|p| !self.xi.contains(p) && self.world.verfuegbar(*p) && !self.liga_gesperrt(*p) && self.world.players[*p].youth == 0).collect();
        for &p in &self.xi {
            if v.len() >= 5 { break; }
            let pl = &self.world.players[p];
            let muede = pl.fit < 75.0;
            let schwach = pl.form <= -2.0;
            if !muede && !schwach { continue; }
            let Some(&q) = bank.iter().filter(|&&q| self.world.players[q].pos == pl.pos && self.world.players[q].fit >= 85.0 && self.world.players[q].ovr >= pl.ovr - 3.0).max_by(|a, b| self.world.players[**a].ovr.partial_cmp(&self.world.players[**b].ovr).unwrap()) else { continue };
            let grund = if muede { crate::tf!("ui.gv.muede", pl.name.clone(), format!("{:.0}", pl.fit), self.world.players[q].name.clone()) } else { crate::tf!("ui.gv.form", pl.name.clone(), self.world.players[q].name.clone()) };
            v.push((grund, Vorschlag::Tausch(p, q)));
        }
        // one suggestion per setting: the first (measured) one wins
        let mut gesehen = vec![];
        v.retain(|x| matches!(x.1, Vorschlag::Tausch(..)) || { let d = std::mem::discriminant(&x.1); let neu = !gesehen.contains(&d); gesehen.push(d); neu });
        v.truncate(5);
        v
    }
    /// Carry out one suggestion; the reply says what changed.
    pub fn vorschlag_umsetzen(&mut self, s: Vorschlag) -> String {
        // With the CalcioM tactic the sliders lead: a change of the game's value alone is not seen and is translated away (lurchi2083 29.12.).
        let regler = |n: &str| crate::taktik9::REGLER.iter().position(|x| *x == n).unwrap_or(0);
        match s {
            Vorschlag::Angriff(x) => { self.tactic.angriff = x; self.t9.nach_gewinn = if x == 1 { 2 } else { 1 }; }
            Vorschlag::Aufbau(x) => { self.tactic.aufbau = x; self.t9.regler[regler("passweg")] = if x == 0 { 4 } else { 2 }; }
            Vorschlag::Breite(x) => { self.tactic.breite = x; self.t9.regler[regler("seite")] = if x == 0 { 4 } else { 3 }; }
            Vorschlag::Pressing(x) => { self.tactic.pressing = x; self.t9.regler[regler("haerte")] = if x == 0 { 4 } else { 3 }; }
            Vorschlag::Linie(x) => { self.tactic.linie = x.clamp(1, 10); self.t9.regler[regler("linie")] = (x / 2).clamp(1, 5) as u8; }
            Vorschlag::Tausch(raus, rein) => { if let Some(i) = self.xi.iter().position(|&x| x == raus) { self.xi[i] = rein; } return crate::tf!("ui.gv.getauscht", self.world.players[rein].name.clone(), self.world.players[raus].name.clone()); }
        }
        if self.t9.aktiv { self.t9.angepasst = true; self.taktik9_anwenden(); }
        crate::inhalt::t("ui.gv.umgestellt").into()
    }
}

#[cfg(test)]
mod vorschlag_tests {
    use crate::game::*;
    #[test]
    fn vorschlag_bleibt_auf_den_reglern() {
        use crate::taktik::Vorschlag as V;
        let mut c = Career::new(crate::world::testwelt(3), 1, "Test");
        c.stil_waehlen(0);
        for v in [V::Linie(4), V::Breite(0), V::Aufbau(0), V::Angriff(0), V::Pressing(0)] { c.vorschlag_umsetzen(v); }
        c.taktik9_anwenden();
        assert_eq!((c.tactic.linie / 2, c.tactic.breite, c.tactic.aufbau, c.tactic.angriff, c.tactic.pressing), (2, 0, 0, 0, 0));
    }
    #[test]
    fn vorschlaege_lassen_sich_umsetzen() {
        let w = crate::world::testwelt(3);
        let mut c = Career::new(w, 1, "Test");
        c.auto_lineup();
        // a tired starter with a fresh man of his position on the bench is suggested, and swapped on click
        let p = c.xi[3];
        let pos = c.world.players[p].pos.clone();
        if let Some(q) = c.squad().into_iter().find(|q| !c.xi.contains(q) && c.world.players[*q].pos == pos) {
            c.world.players[p].fit = 60.0;
            c.world.players[q].fit = 95.0;
            c.world.players[q].ovr = c.world.players[p].ovr;
            let v = c.gegner_vorschlaege();
            if let Some((_, s)) = v.iter().find(|x| matches!(x.1, crate::taktik::Vorschlag::Tausch(a, _) if a == p)) {
                c.vorschlag_umsetzen(*s);
                assert!(!c.xi.contains(&p));
            }
        }
        c.tactic.linie = 8;
        c.vorschlag_umsetzen(crate::taktik::Vorschlag::Linie(6));
        assert_eq!(c.tactic.linie, 6);
        // four matches with shots among twenty in the table: the shots are per one of those four
        let (own, l) = (c.own, c.league());
        c.world.vstat.retain(|x| x.club != own);
        let mut st = vec![0; crate::statistik::N];
        st[crate::statistik::SCHUESSE] = 48;
        c.world.vstat.push(crate::world::VereinStat { club: own, l: l as u16, spiele: 4, eigen: st, ..Default::default() });
        assert_eq!(c.verein_zahlen(own)[4], 12.0);
    }
}

impl Career {
    /// The assistant's assessment of the next opponent in his own words (Fabian 24.11.: "the assessments are missing"):
    /// strength against ours, their form, their danger man, where they are weak, the plan. Variants fixed per opponent and day.
    pub fn co_einschaetzung(&self, g: usize, siege: usize, bericht: &[String]) -> Vec<String> {
        let gn = self.world.clubs[g].name.clone();
        let tag = self.abs().to_string();
        let wahl = |basis: &str| { let n = crate::inhalt::varianten(basis); let i = (crate::mensch::zufall(&["einsch", basis, &gn, &tag]) * n as f32) as usize % n; crate::inhalt::variante_key(basis, i) }; // roh
        let st = crate::mensch::kaderstaerke(&self.world, g) - crate::mensch::kaderstaerke(&self.world, self.own);
        let mut v = vec![];
        let k = wahl(if st >= 3.0 { "ui.gb.staerker" } else if st <= -3.0 { "ui.gb.schwaecher" } else { "ui.gb.gleich" });
        v.push(crate::tf!(&k, gn.clone()));
        let k = wahl(if siege >= 3 { "ui.gb.form_gut" } else if siege <= 1 { "ui.gb.form_schlecht" } else { "ui.gb.form_mittel" });
        v.push(crate::tf!(&k, gn.clone(), siege));
        if let Some(&p) = self.schluesselspieler().first() {
            let k = wahl("ui.gb.gefahr");
            v.push(crate::tf!(&k, self.world.players[p].name.clone(), self.world.players[p].goals));
        }
        // the plan of the written report closes it
        if let Some(plan) = bericht.last() { v.push(plan.clone()); }
        v
    }
}
