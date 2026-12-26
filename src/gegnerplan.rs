//! The opponent sets up against us (Fabian 15.12.: "the opponent adapts his tactic to us, depending on who he is and who
//! his coach is; matches must feel real"). On top of taktik9.rs gegner_taktik: how much a coach adapts (his type from
//! ki_trainer.toml, his tags from the coach bank), the situation before the match (home or away, table, second leg,
//! derby, our name, his form, tired legs), what he sees in us (squad and season), what he learnt from the last meeting
//! with his coach, and his reactions during the match (the opponent's Plan B) in the simulation and for FL27.
//! Numbers in gegner.toml [plan] / [plan_b] and ki_trainer.toml [typ.*], all estimated.
use crate::game::{Career, Wo};
use crate::taktik9::{Taktik9, IDEEN, REGLER, FREI};
use crate::world::{MatchEvent, MatchResult};
use serde::{Deserialize, Serialize};

fn g(k: &str) -> f32 { crate::regeln::f("gegner", k) }
fn typ_wert(typ: usize, k: &str) -> f32 { crate::regeln::f("ki_trainer", &format!("typ.{}.{k}", crate::ki::TYPEN[typ])) }

/// The last meeting with a club, from the opponent's view, kept for his coach (feature gegner_lernt).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Duell { pub club: usize, pub trainer: String, pub season: u32, pub tore: u8, pub gegentore: u8, pub pressing: u8, pub tempo: u8, pub seite: u8 }

/// The opponent's plan for a match against us: the tactic, the reasons as the report tells them (weightiest first), and
/// how strongly his coach adapted (1 = as the situation asks).
pub struct GegnerPlan { pub k: Taktik9, pub t: crate::game::Tactic, pub gruende: Vec<String>, pub faktor: f32 }

/// What the situation asks of his plan, in steps (rounded only at the end, after the coach's type).
#[derive(Default)]
struct Wunsch { r: [f32; 9], ment: f32, gruende: Vec<(f32, String)> }
impl Wunsch {
    fn regler(&mut self, n: &str, v: f32) { if let Some(i) = REGLER.iter().position(|x| *x == n) { self.r[i] += v; } }
    /// `text`: a finished sentence or the key of one without placeholders.
    fn grund(&mut self, gewicht: f32, text: String) { let t = crate::inhalt::t(&text); self.gruende.push((gewicht, if t.is_empty() { text } else { t.to_string() })); }
}

/// A reaction of the opponent's bench during the match.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Art { Aufmachen, Verwalten, Rot, Pause }
impl Art {
    fn key(self) -> &'static str { match self { Art::Aufmachen => "aufmachen", Art::Verwalten => "verwalten", Art::Rot => "rot", Art::Pause => "pause" } } // roh
}

pub(crate) fn add(k: &mut Taktik9, n: &str, um: i8) { if let Some(i) = REGLER.iter().position(|x| *x == n) { k.regler[i] = (k.regler[i] as i8 + um).clamp(1, 5) as u8; } }
/// The plan after a reaction: open up (higher, faster, pressing, one step more attacking), hold a lead (deeper,
/// tighter, less pressing), ten men (tighter, deeper).
pub fn plan_nach(k: &Taktik9, art: Art) -> Taktik9 {
    let mut n = k.clone();
    let (m, sl): (i8, &[(&str, i8)]) = match art {
        Art::Aufmachen | Art::Pause => (1, &[("linie", 1), ("pressing", 1), ("tempo", 1)]), // roh
        Art::Verwalten => (-1, &[("linie", -1), ("kompakt", 1), ("pressing", -1)]), // roh
        Art::Rot => (-1, &[("kompakt", 1), ("linie", -1)]), // roh
    };
    for (s, v) in sl { add(&mut n, s, *v); }
    n.mentalitaet = (n.mentalitaet as i8 + m).clamp(1, 7) as u8;
    n
}

impl Career {
    /// A text variant chosen by the match (for texts made without a mutable career; the report keeps its shuffle bag).
    fn vk(&self, basis: &str, salz: &str) -> String {
        let n = crate::inhalt::varianten(basis);
        crate::inhalt::variante_key(basis, (crate::mensch::zufall(&[basis, salz, &self.abs().to_string()]) * n as f32) as usize % n)
    }
    /// Today's or the next own match when it is against `club`: (where, fixture, index).
    fn spiel_gegen(&self, club: usize) -> Option<(Wo, crate::world::Fixture, usize)> {
        let t = self.next_termin()?;
        let f = self.fixture(t);
        (f.h == club || f.a == club).then_some((t.0, f, t.1))
    }
    /// The opponent's whole plan (see the module text); None with the feature gegnertaktik off.
    pub fn gegner_plan(&self, club: usize) -> Option<GegnerPlan> {
        if !self.feature("gegnertaktik") { return None; } // roh
        let (typ_an, lage_an, scout_an, lernt_an) = (self.feature("gegner_typ"), self.feature("gegner_lage"), self.feature("gegner_scout"), self.feature("gegner_lernt")); // roh
        let typ = self.ki_typ(club);
        let cl = &self.world.clubs[club];
        let tags: Vec<String> = cl.trainer.as_ref().map(|t| { let mut v = t.tags.clone(); let p = t.persona.to_lowercase(); if p.contains("emotional") || p.contains("leidenschaft") { v.push("emotional".into()); } v }).unwrap_or_default(); // roh
        let spiel = self.spiel_gegen(club);
        let salz = format!("{}|{}", cl.id, spiel.map_or(0, |s| s.1.day));
        let mut gruende: Vec<String> = vec![];
        let mut idee = self.trainer_stil(club);
        // a coach who likes to try things now and then comes with another idea
        if typ_an && crate::mensch::zufall(&["gp", "ueberraschung", &salz]) < typ_wert(typ, "ueberraschung") { // roh
            idee = (idee + 1 + (crate::mensch::zufall(&["gp", "idee", &salz]) * (FREI - 1) as f32) as usize % (FREI - 1)) % FREI; // roh
            gruende.push(crate::tf!(&self.vk("gp.g.ueberraschung", &salz), crate::inhalt::t(&format!("ui.t9.idee.{}", IDEEN[idee])))); // roh
        }
        // his own tactic (trainertaktik.rs, mysteini 26.12.); a surprise idea starts from that idea alone
        let profil = idee == self.trainer_stil(club) && self.world.trainer_taktik_von(club).is_some_and(|x| x.1 > 0);
        let mut k = if idee == self.trainer_stil(club) { self.world.trainer_taktik(club) } else { Taktik9::aus_idee(idee) };
        // his tags colour the idea: his own football, not an adaptation to us
        let mut faktor = 1.0f32;
        if typ_an {
            faktor = typ_wert(typ, crate::id("anpassung"));
            for tag in &tags {
                let Some(m) = crate::regeln::wert_oder("gegner", &format!("plan.tags.{tag}")).and_then(|v| v.as_object()) else { continue };
                for (n, v) in m {
                    // with a profile from the data or the admin page the tags only change how much he adapts
                    if profil && n != "anpassung" { continue; } // roh
                    match (n.as_str(), v) {
                        ("anpassung", v) => faktor *= v.as_f64().unwrap_or(1.0) as f32, // roh
                        ("mentalitaet", v) => k.mentalitaet = (k.mentalitaet as i64 + v.as_i64().unwrap_or(0)).clamp(1, 7) as u8, // roh
                        (s, serde_json::Value::Bool(b)) => if let Some(i) = crate::taktik9::SCHALTER.iter().position(|x| *x == s) { k.schalter[i] = *b; },
                        (s, v) => add(&mut k, s, v.as_i64().unwrap_or(0) as i8),
                    }
                }
            }
        }
        let mut w = Wunsch::default();
        // the gap in strength and how we play (as before: a clearly weaker side sits deeper, a stronger one pushes on)
        // (mysteini 07.12.: plus the table when both play in the same league, World::lage_abstand)
        let d = self.world.lage_abstand(club, self.own);
        // our weak spots: his key figures against ours (None where the abilities are unknown; mysteini 07.12.)
        let (er, unsere) = (crate::taktik::merkmale(&self.world, club), crate::taktik::merkmale(&self.world, self.own));
        let mk = |v: &[(&str, Option<f32>)], n: &str| v.iter().find(|x| x.0 == n).and_then(|x| x.1);
        let gp = |n: &str| crate::regeln::f("spielideen", &format!("gegnerplan.{n}")); // roh
        let besser = |a: &str, b: &str| mk(&er, a).zip(mk(&unsere, b)).is_some_and(|(a, b)| a - b >= gp(crate::id("abstand")));
        let (technik, luft, hinter) = (besser("technik_zentrum", "technik_zentrum"), besser("luft_angriff", "luftduelle"), besser("tempo_aussen", "tempo_abwehr")); // roh
        let schwaecher = d > gp("schwaecher_ab");
        if d > 6.0 { w.ment -= 2.0; w.regler("linie", -1.0); w.regler("kompakt", 1.0); w.regler("pressing", -1.0); w.grund(3.0, self.vk("gp.g.wir_staerker", &salz)); } // roh
        else if d > 2.0 { w.ment -= 1.0; w.regler("linie", -1.0); w.grund(2.0, self.vk("gp.g.wir_staerker", &salz)); } // roh
        else if d < -4.0 { w.ment += 1.0; w.regler("pressing", 1.0); w.regler("linie", 1.0); w.grund(2.0, self.vk("gp.g.er_staerker", &salz)); } // roh
        let wir = &self.t9;
        // against our press he goes long, unless he is the better side on the ball (mysteini 07.12.: it pushed every side long)
        if (wir.r("pressing") >= 4 || wir.s("gegenpressing")) && !technik { w.regler("passweg", 1.0); w.grund(1.0, self.vk("gp.g.unser_pressing", &salz)); } // roh
        // the weaker side waits for the counter and goes long early, unless he is the better side on the ball
        let mut konter = false;
        if schwaecher { konter = true; if !technik { w.regler("passweg", 1.0); } w.grund(2.2, "gp.g.konter_lang".into()); } // roh
        // aimed at our weak spots, whatever the gap: pace behind our usual high line, the air, our build-up
        let schnitt = self.t9_schnitt.unwrap_or(self.t9.regler.map(|x| x as f32));
        let unser = |n: &str| crate::taktik9::REGLER.iter().position(|x| *x == n).map_or(3.0, |i| schnitt[i]);
        if hinter && unser("linie") >= 3.5 { w.regler("tempo", 1.0); konter = true; w.grund(1.6, "gp.g.hinter_kette".into()); } // roh
        if luft { if !schwaecher { w.regler("passweg", 1.0); } w.grund(1.4, "gp.g.luft".into()); } // roh
        if technik && !schwaecher { w.regler("pressing", 1.0); w.grund(1.3, "gp.g.technik".into()); } // roh
        if wir.r("tempo") <= 2 { if d > 6.0 { w.regler("kompakt", 1.0); } else { w.regler("pressing", 1.0); } w.grund(1.0, self.vk("gp.g.unser_aufbau", &salz)); } // roh
        if wir.r("seite") >= 4 { w.regler("kompakt", -1.0); w.grund(1.0, self.vk("gp.g.unsere_fluegel", &salz)); } // roh
        let mut muede = false;
        if lage_an { muede = self.lage_wuensche(club, spiel, &salz, &mut w); }
        if scout_an { self.scout_wuensche(club, d, &salz, &mut w); }
        if lernt_an {
            let s = self.world.season;
            if let Some(du) = self.duelle.iter().find(|x| x.club == club && x.trainer == cl.manager && x.season + g("plan.lern_saisons") as u32 >= s) {
                let ergebnis = format!("{}:{}", du.tore, du.gegentore);
                if du.tore as f32 + g("plan.lern_klar") <= du.gegentore as f32 {
                    faktor *= 1.0 + g("plan.lern_staerker");
                    if du.pressing >= 4 { w.regler("passweg", 1.0); } // roh
                    if du.seite >= 4 { w.regler("kompakt", -1.0); } // roh
                    if du.tempo >= 4 { w.regler("linie", -1.0); } // roh
                    w.grund(2.5, crate::tf!(&self.vk("gp.g.lernt", &salz), ergebnis));
                } else if du.tore > du.gegentore {
                    faktor *= g("plan.lern_sieg");
                    w.grund(1.5, crate::tf!(&self.vk("gp.g.bleibt", &salz), ergebnis));
                }
            }
        }
        // the coach's type: a stubborn one keeps his football, a pragmatic one turns to what the day asks
        for (i, v) in w.r.iter().enumerate() { k.regler[i] = (k.regler[i] as f32 + (v * faktor).round()).clamp(1.0, 5.0) as u8; }
        k.mentalitaet = (k.mentalitaet as f32 + (w.ment * faktor).round()).clamp(1.0, 7.0) as u8;
        // tired legs are no choice: less pressing whatever his type
        if muede {
            add(&mut k, "pressing", g("plan.muede_pressing") as i8); // roh
            k.mentalitaet = (k.mentalitaet as f32 + g("plan.muede_mentalitaet")).round().clamp(1.0, 7.0) as u8;
            k.schalter[0] = false;
        }
        if konter { k.nach_gewinn = 1; }
        if luft { k.flanken = k.flanken.max(4); }
        k.angepasst = true;
        w.gruende.sort_by(|a, b| b.0.total_cmp(&a.0));
        if typ_an { gruende.insert(0, crate::tf!(&self.vk(&format!("gp.typ.{}", crate::ki::TYPEN[typ]), &salz), crate::inhalt::anzeige(&cl.manager))); } // roh
        gruende.extend(w.gruende.into_iter().map(|x| x.1));
        let mut t = crate::game::Tactic::default();
        crate::taktik9::uebersetzen(&k, &mut t, false);
        Some(GegnerPlan { k, t, gruende, faktor })
    }
    /// The situation before the match: home or away, our name, the table, a second leg, a derby, his form, tired legs.
    /// Returns whether his legs are tired.
    fn lage_wuensche(&self, club: usize, spiel: Option<(Wo, crate::world::Fixture, usize)>, salz: &str, w: &mut Wunsch) -> bool {
        let cl = &self.world.clubs[club];
        if let Some((wo, f, i)) = spiel {
            if !matches!(wo, Wo::Pokal(ci) if self.world.cups[ci].fx[i].neutral) {
                if f.h == club { w.ment += g("plan.heim_mentalitaet"); w.regler("pressing", g("plan.heim_pressing")); w.grund(0.8, self.vk("gp.g.heim", salz)); } // roh
                else { w.ment += g("plan.auswaerts_mentalitaet"); w.regler("linie", g("plan.auswaerts_linie")); w.grund(0.8, self.vk("gp.g.auswaerts", salz)); } // roh
            }
            match wo {
                Wo::Liga(l) => {
                    let tab = self.world.table(l);
                    if let Some(pos) = tab.iter().position(|r| r.club == club) {
                        let gesamt = self.world.leagues[l].fixtures.iter().filter(|x| x.h == club || x.a == club).count().max(1) as f32;
                        let gespielt = tab[pos].p as f32;
                        let letzter = gespielt + 1.0 >= gesamt;
                        let x = if letzter { g("plan.letzter_faktor") } else { 1.0 };
                        if gespielt / gesamt >= g("plan.spaet") {
                            let n = tab.len();
                            if pos + g("plan.abstieg_platz") as usize >= n {
                                if f.h == club { w.ment += x; } else { w.regler("kompakt", x); w.regler("haerte", x); } // roh
                                w.grund(2.0 * x, self.vk(if letzter { "gp.g.letzter_abstieg" } else { "gp.g.abstieg" }, salz)); // roh
                            } else if pos <= 1 && n > 1 && (tab[0].pts - tab[1].pts) as f32 <= g("plan.titel_punkte") {
                                w.ment += x;
                                w.grund(2.0 * x, self.vk(if letzter { "gp.g.letzter_titel" } else { "gp.g.titel" }, salz)); // roh
                            } else if letzter || gespielt / gesamt >= 0.9 && pos >= 4 && pos + 6 < n {
                                w.regler("pressing", -1.0); // roh
                                w.grund(1.0, self.vk("gp.g.ausklang", salz));
                            }
                        }
                        // his form: the last games of the table
                        let n = g("plan.form_spiele") as usize;
                        let letzte: Vec<char> = tab[pos].form.iter().rev().take(n).copied().collect();
                        let (s, nl) = (letzte.iter().filter(|&&c| c == 'S' || c == 'W').count(), letzte.iter().filter(|&&c| c == 'N' || c == 'L').count());
                        if s as f32 >= g("plan.form_ab") { w.ment += 0.5; w.grund(1.0, self.vk("gp.g.form_gut", salz)); }
                        else if nl as f32 >= g("plan.form_ab") { w.ment -= 0.5; w.regler("kompakt", 0.5); w.grund(1.0, self.vk("gp.g.form_schlecht", salz)); } // roh
                    }
                }
                Wo::Pokal(ci) => {
                    // a second leg: behind on aggregate he must come, ahead he sits on it
                    let x = &self.world.cups[ci].fx[i];
                    if x.leg == 2 {
                        if let Some(y) = self.world.cups[ci].fx.iter().find(|y| y.stage == x.stage && y.leg == 1 && y.f.h == x.f.a && y.f.a == x.f.h && y.f.hg >= 0) {
                            let (er, wir) = if y.f.h == club { (y.f.hg, y.f.ag) } else { (y.f.ag, y.f.hg) };
                            let dd = (er - wir) as f32;
                            let stand = format!("{er}:{wir}");
                            if dd < 0.0 { w.ment += (-dd).min(2.0); w.regler("pressing", 1.0); w.grund(3.0, crate::tf!(&self.vk("gp.g.rueckspiel_hinten", salz), stand)); } // roh
                            else if dd > 0.0 { w.ment -= dd.min(2.0); w.regler("linie", -1.0); w.grund(3.0, crate::tf!(&self.vk("gp.g.rueckspiel_vorn", salz), stand)); } // roh
                        }
                    }
                }
            }
        }
        if crate::game::is_derby(&self.club().name, &cl.name).is_some() || self.rivale_verein(club).is_some() {
            w.regler("haerte", g("plan.derby_haerte")); w.regler("pressing", g("plan.derby_pressing")); // roh
            w.grund(2.0, self.vk("gp.g.derby", salz));
        }
        if self.club().rep - cl.rep >= g("plan.respekt_ab") {
            w.ment += g("plan.respekt_mentalitaet"); w.regler("linie", g("plan.respekt_linie")); // roh
            w.grund(1.5, crate::tf!(&self.vk("gp.g.respekt", salz), self.club().name.clone()));
        }
        // tired legs: an English week or a squad low on fitness
        let xi = self.gegner_elf(club);
        let fit = xi.iter().map(|x| self.world.players[x.1].fit).sum::<f32>() / xi.len().max(1) as f32;
        let muede = !xi.is_empty() && fit < g("plan.muede_unter");
        if muede { w.grund(1.5, self.vk("gp.g.muede", salz)); }
        muede
    }
    /// What he sees in us: fast wide men, a striker strong in the air, our possession, our top scorer.
    fn scout_wuensche(&self, club: usize, d: f32, salz: &str, w: &mut Wunsch) {
        let m = crate::taktik::merkmale(&self.world, self.own);
        let get = |k: &str| m.iter().find(|x| x.0 == k).and_then(|x| x.1);
        if get("tempo_aussen").is_some_and(|x| x >= g("schwelle.tempo_hoch")) { w.regler("linie", -1.0); w.grund(1.5, self.vk("gp.g.schnelle_aussen", salz)); } // roh
        if get("luft_angriff").is_some_and(|x| x >= g("schwelle.tempo_hoch")) { w.regler("kompakt", -1.0); w.grund(1.2, self.vk("gp.g.kopfball", salz)); } // roh
        let (n, b) = self.world.vstat.iter().filter(|v| v.club == self.own).fold((0u32, 0u32), |a, v| (a.0 + v.spiele as u32, a.1 + v.besitz));
        if n >= 3 && b as f32 / n as f32 >= g("plan.ballbesitz_ab") {
            if d > 2.0 { w.regler("kompakt", 1.0); } else { w.regler("pressing", 1.0); } // roh
            w.grund(1.2, crate::tf!(&self.vk("gp.g.ballbesitz", salz), format!("{:.0}", b as f32 / n as f32)));
        }
        let _ = club;
        if let Some(&p) = self.squad().iter().max_by_key(|&&p| self.world.players[p].goals) {
            let pl = &self.world.players[p];
            if pl.goals as f32 >= g("plan.torjaeger_ab") { w.regler("haerte", 1.0); w.grund(1.3, crate::tf!(&self.vk("gp.g.torjaeger", salz), pl.name.clone(), pl.goals)); } // roh
        }
    }
    /// How well we know his squad, 0 to 1.
    fn gegner_wissen(&self, club: usize) -> f32 {
        let sq = &self.world.clubs[club].squad;
        sq.iter().map(|&q| self.world.players[q].know).sum::<f32>() / sq.len().max(1) as f32
    }
    /// His plan as the sliders name it (label, value) for the report; empty while we know too little of him.
    pub fn gegner_stil(&self, club: usize) -> Vec<(&'static str, &'static str)> {
        if self.gegner_wissen(club) < g("plan.wissen_vage") { return vec![]; }
        let Some((k, _)) = self.gegner_taktik(club) else { return vec![] };
        ["pressing", "linie", "tempo", "passweg", "seite"].iter().map(|n| (crate::inhalt::t(&format!("ui.t9.r.{n}")), crate::inhalt::t(&format!("ui.t9.r.{n}.{}", k.r(n))))).collect() // roh
    }
    /// For the report: "how he will probably set up", as exact as our knowledge of his squad allows.
    pub fn gegner_erwartung(&self, club: usize) -> Option<String> {
        if !self.feature("gegner_scout") { return None; } // roh
        let p = self.gegner_plan(club)?;
        let wissen = self.gegner_wissen(club);
        let salz = format!("{}|e", self.world.clubs[club].id);
        let ment = crate::inhalt::t(&format!("ui.t9.ment.{}", p.k.mentalitaet.clamp(1, 7)));
        if wissen < g("plan.wissen_vage") { return Some(crate::tf!(&self.vk("gp.erwartung.vage", &salz), ment)); }
        let n = if wissen >= g("plan.wissen_genau") { g("plan.gruende") as usize } else { 1 };
        let idee = crate::inhalt::t(&format!("ui.t9.idee.{}", IDEEN[(p.k.idee as usize).min(FREI)]));
        let gr: Vec<String> = p.gruende.into_iter().take(n).collect();
        Some(crate::tf!(&self.vk("gp.erwartung", &salz), idee, ment, gr.join("; ")))
    }
    /// Keep the meeting for his coach (feature gegner_lernt reads it before the next one).
    pub fn duell_merken(&mut self, club: usize, unsere: u8, seine: u8) {
        let d = Duell { club, trainer: self.world.clubs[club].manager.clone(), season: self.world.season, tore: seine, gegentore: unsere, pressing: self.t9.r("pressing"), tempo: self.t9.r("tempo"), seite: self.t9.r("seite") }; // roh
        self.duelle.retain(|x| x.club != club);
        self.duelle.push(d);
        if self.duelle.len() > 80 { self.duelle.remove(0); }
    }

    // ------------------------------------------------------------ during the match
    /// Does the opponent's bench react at minute `m` (`diff` his goals minus ours, `rot` he lost a man just now)?
    pub fn gegner_reaktion(&self, club: usize, m: u8, diff: i32, rot: bool, pokal: bool) -> Option<Art> {
        let typ = self.ki_typ(club);
        let r = typ_wert(typ, "rueckstand_ab") - if pokal { g("plan_b.pokal_frueher") } else { 0.0 };
        let f = typ_wert(typ, "fuehrung_ab");
        if rot { return Some(Art::Rot); }
        if m == 46 && diff < 0 && crate::regeln::wert("ki_trainer", &format!("typ.{}.pause", crate::ki::TYPEN[typ])).as_bool() == Some(true) { return Some(Art::Pause); }
        if diff < 0 && m as f32 >= r && m > 46 { return Some(Art::Aufmachen); }
        if diff > 0 && f > 0.0 && m as f32 >= f { return Some(Art::Verwalten); }
        None
    }
    /// The opponent's minutes for the open match (offen.rs): open up from, hold a lead from (0 never).
    pub fn gegner_minuten(&self, club: usize) -> (f32, f32) {
        let typ = self.ki_typ(club);
        (typ_wert(typ, "rueckstand_ab"), match typ_wert(typ, "fuehrung_ab") { x if x <= 0.0 => 99.0, x => x })
    }
    /// The sub his bench makes for a reaction: (off, on) among the players on the pitch and his bench.
    fn gegner_wechsel(&self, res: &MatchResult, side: u8, elf: &[usize], art: Art, m: u8, rot_pos: Option<&str>) -> Option<(usize, usize)> {
        let club = if side == 0 { res.h } else { res.a };
        let gemacht = res.events.iter().filter(|e| e.side == side && e.kind == 5 && e.min <= m).count();
        let regel = self.world.wechsel_regel(if let Some((Wo::Pokal(ci), _)) = self.today_match() { Some(ci) } else { None }, res.h);
        if gemacht >= regel.max as usize { return None; }
        let war: Vec<usize> = res.events.iter().filter(|e| e.side == side && e.kind == 5).flat_map(|e| [Some(e.pid), e.pid2]).flatten().collect();
        let (_, mut bank) = self.world.lineup(club, 0, &[]);
        bank.truncate(regel.bank as usize); // the bench World::play used
        self.wechsel_waehlen(&bank, elf, &war, art, rot_pos)
    }
    /// The sub that fits a reaction, (off, on): the best man of the right line from the bench for the weakest of the other;
    /// `war`: everyone already subbed on or off.
    pub(crate) fn wechsel_waehlen(&self, bank: &[usize], elf: &[usize], war: &[usize], art: Art, rot_pos: Option<&str>) -> Option<(usize, usize)> {
        fn vorne(p: &str) -> bool { matches!(p, "CF" | "SS" | "LWF" | "RWF" | "AMF") } // roh
        fn hinten(p: &str) -> bool { matches!(p, "CB" | "DMF") } // roh
        fn mitte(p: &str) -> bool { matches!(p, "DMF" | "CMF" | "CB") } // roh
        let pos = |p: usize| self.world.players[p].pos.clone();
        let (rein_ok, raus_ok): (fn(&str) -> bool, fn(&str) -> bool) = match art {
            Art::Aufmachen | Art::Pause => (vorne, mitte),
            Art::Verwalten => (hinten, vorne),
            Art::Rot => { if !rot_pos.is_some_and(|p| matches!(p, "CB" | "LB" | "RB" | "DMF")) { return None; } (hinten, vorne) } // roh
        };
        let rein = bank.iter().copied().filter(|p| !war.contains(p) && !elf.contains(p) && rein_ok(&pos(*p)) && self.world.verfuegbar(*p)).max_by(|a, b| self.world.players[*a].ovr.total_cmp(&self.world.players[*b].ovr))?;
        let raus = elf.iter().copied().filter(|&p| raus_ok(&pos(p)) && !war.contains(&p)).min_by(|a, b| self.world.players[*a].ovr.total_cmp(&self.world.players[*b].ovr))?;
        Some((raus, rein))
    }
    /// Both Plan Bs in the simulation (ours and the opponent's), minute by minute: whoever's minute comes first changes
    /// the rest of the match; the factors of an earlier change stay in the later one. Returns the sentences for the report.
    pub(crate) fn plaene_im_spiel(&mut self, res: &mut MatchResult) -> Vec<String> {
        let side = if res.h == self.own { 0u8 } else if res.a == self.own { 1 } else { return vec![] };
        let gs = 1 - side;
        let geg = if side == 0 { res.a } else { res.h };
        let pb = self.plan_b.clone();
        let (mut eigen, mut gegner) = (pb.an, self.feature("gegner_plan_b") && self.feature("gegnertaktik")); // roh
        let pokal = matches!(self.today_match(), Some((Wo::Pokal(_), _)));
        let mut faktor = [1.0f32; 2];
        let mut saetze = vec![];
        let tore = |res: &MatchResult, s: u8, m: u8| res.events.iter().filter(|e| e.side == s && e.kind <= 1 && e.min <= m).count() as i32;
        let elf_bis = |res: &MatchResult, s: u8, m: u8| -> Vec<usize> {
            let mut elf: Vec<usize> = (if s == 0 { &res.xi_h } else { &res.xi_a }).iter().map(|x| x.1).collect();
            for e in res.events.iter().filter(|e| e.side == s && e.min <= m) {
                match e.kind { 5 => { if let (Some(i), Some(on)) = (elf.iter().position(|&p| p == e.pid), e.pid2) { elf[i] = on; } } 3 => elf.retain(|&p| p != e.pid), _ => {} }
            }
            elf
        };
        for m in 1..90u8 {
            if !eigen && !gegner { break; }
            if eigen && m == pb.minute {
                eigen = false;
                let d = tore(res, side, m) - tore(res, gs, m);
                if match pb.wenn { 0 => d < 0, 1 => d <= 0, _ => d > 0 } {
                    let (fe, fg) = match pb.mentalitaet { -1 => (0.85, 0.88), 1 => (1.12, 1.10), _ => (1.0, 1.0) };
                    faktor[side as usize] *= fe; faktor[gs as usize] *= fg;
                    let elf = elf_bis(res, side, m);
                    self.world.rest_neu(res, m, side, &elf, faktor[side as usize], faktor[gs as usize]);
                    saetze.push(crate::tf!("ui.planb.bericht", pb.minute, crate::inhalt::t(&format!("ui.live.ment.{}", pb.mentalitaet + 1))));
                }
            }
            if gegner {
                let rot = res.events.iter().find(|e| e.side == gs && e.kind == 3 && e.min + g("plan_b.rot_nach") as u8 == m).map(|e| self.world.players[e.pid].pos.clone());
                let diff = tore(res, gs, m) - tore(res, side, m);
                let Some(art) = self.gegner_reaktion(geg, m, diff, rot.is_some(), pokal) else { continue };
                gegner = false;
                let mut elf = elf_bis(res, gs, m);
                let wechsel = self.gegner_wechsel(res, gs, &elf, art, m, rot.as_deref());
                if let Some((raus, rein)) = wechsel {
                    if let Some(i) = elf.iter().position(|&p| p == raus) { elf[i] = rein; }
                    res.events.push(MatchEvent { min: m, side: gs, kind: 5, pid: raus, pid2: Some(rein) });
                }
                let fx = crate::regeln::wert("gegner", &format!("plan_b.{}", art.key()));
                let (fe, fg) = (fx[0].as_f64().unwrap_or(1.0) as f32, fx[1].as_f64().unwrap_or(1.0) as f32);
                faktor[gs as usize] *= fe; faktor[side as usize] *= fg;
                self.world.rest_neu(res, m, gs, &elf, faktor[gs as usize], faktor[side as usize]);
                saetze.push(self.reaktion_satz(geg, art, m, wechsel));
            }
        }
        saetze
    }
    /// The report's sentence for a reaction of the opponent's bench (coach, club, minute, the sub when there was one).
    pub fn reaktion_satz(&mut self, club: usize, art: Art, m: u8, wechsel: Option<(usize, usize)>) -> String {
        let cl = &self.world.clubs[club];
        let (trainer, name) = (crate::inhalt::anzeige(&cl.manager).to_string(), cl.name.clone());
        let form = cl.trainer.as_ref().filter(|t| t.ausweich.len() == 11).map(|t| crate::fl27::formation_name(&t.ausweich));
        let basis = match (art, &form) { (Art::Pause, Some(_)) => "gp.b.pause_form".to_string(), (a, _) => format!("gp.b.{}", a.key()) }; // roh
        let key = self.vkey(&basis, &name);
        let mut s = crate::tf!(&key, trainer, name, m, form.unwrap_or_default());
        if let Some((raus, rein)) = wechsel {
            let k = self.vkey("gp.b.wechsel", &name);
            s = format!("{s} {}", crate::tf!(&k, self.world.players[rein].name.clone(), self.world.players[raus].name.clone()));
        }
        s
    }
    /// The live control writes the opponent's changes into FL27: switched on, and possible on this computer.
    pub fn gegner_live_an(&self) -> bool { self.feature("gegner_fl27") && crate::livetaktik::bereit() } // roh
    /// The half-time plan is on: also what the LivePatch module is told before FL27 starts (fl27::halbzeitplan_schreiben).
    /// Never confirmed in the game, so nobody gets it by default: only a save that had switched on that earlier test
    /// ("+gegner_pause_fl27") keeps it where the live control cannot write. One writer for the opponent's plan, never two.
    pub fn halbzeitplan_an(&self) -> bool { self.halbzeitplan_wenn(crate::livetaktik::bereit()) }
    fn halbzeitplan_wenn(&self, live: bool) -> bool { !live && self.feature("gegner_fl27") && self.feature("gegnertaktik") && self.aus.iter().any(|a| a == "+gegner_pause_fl27") } // roh
    /// FL27 at half-time (`halbzeitplan_an`): when his bench reacts to the score, his new plan into the career's
    /// database and halbzeit.txt, which the LivePatch module applies by itself in the break (no F7). Returns the hint for the live view, None when he
    /// stays as he is.
    pub fn gegner_pause_fl27(&self, club: usize, diff: i32, rot: bool) -> Option<String> {
        if !self.halbzeitplan_an() { return None; }
        let pokal = matches!(self.today_match(), Some((Wo::Pokal(_), _)));
        let art = self.gegner_reaktion(club, 46, diff, rot, pokal)?;
        let p = self.gegner_plan(club)?;
        let k = plan_nach(&p.k, art);
        let mut t = crate::game::Tactic::default();
        crate::taktik9::uebersetzen(&k, &mut t, false);
        let pesdb = crate::fl27::karriere_pesdb(&self.karriere_dir());
        let id = self.world.clubs[club].id;
        crate::fl27::regler_schreiben(&pesdb, id, Some(t.kompakt.clamp(1, 10) as u8), Some(crate::taktik9::unterstuetzung(&k)), Some(t.linie.clamp(1, 10) as u8)).ok()?;
        crate::fl27::schalter_schreiben(&pesdb, id, [t.angriff, t.aufbau, t.breite, t.stellung, t.abwehr, t.kontrolle, t.pressing]).ok()?;
        // applied by the module itself in the break (no F7): a stamp per match and change
        crate::livepatch::halbzeit_plan(&pesdb, id, &format!("{}-{id}-{}", self.abs(), art.key())).ok()?.then_some(())?;
        let cl = &self.world.clubs[club];
        Some(crate::tf!(&self.vk("gp.live.hinweis", &cl.name), crate::inhalt::anzeige(&cl.manager), cl.name.clone(), crate::inhalt::t(&format!("gp.live.art.{}", art.key()))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") } // roh
    /// The club of a given coach type (by its index in ki::TYPEN), not ours.
    fn verein_vom_typ(c: &Career, typ: usize) -> Option<usize> { (0..c.world.clubs.len()).find(|&k| k != c.own && c.ki_typ(k) == typ) }
    fn abstand(c: &Career, k: usize) -> i32 {
        let basis = Taktik9::aus_idee(c.trainer_stil(k));
        let p = c.gegner_plan(k).unwrap().k;
        p.regler.iter().zip(basis.regler.iter()).map(|(a, b)| (*a as i32 - *b as i32).abs()).sum::<i32>() + (p.mentalitaet as i32 - basis.mentalitaet as i32).abs()
    }
    #[test]
    fn starr_aendert_weniger_als_pragmatisch() {
        let mut c = karriere();
        // a lot to adapt to: we press high, play slowly and over the wings
        c.t9 = Taktik9::aus_idee(0); c.t9.regler[0] = 1; c.t9.regler[2] = 5;
        let (Some(st), Some(pr)) = (verein_vom_typ(&c, 0), verein_vom_typ(&c, 4)) else { panic!("no stubborn or pragmatic coach") };
        // the same club, once with each type's factor: the coach's type alone makes the difference
        let p_pr = c.gegner_plan(pr).unwrap();
        let p_st = c.gegner_plan(st).unwrap();
        assert!(p_pr.faktor > p_st.faktor, "{} {}", p_pr.faktor, p_st.faktor);
        assert!(abstand(&c, pr) >= abstand(&c, st), "pragmatic {} stubborn {}", abstand(&c, pr), abstand(&c, st));
        // with the feature off every coach adapts the same (factor 1) and names no type
        c.set_feature("gegner_typ", false); // roh
        assert_eq!(c.gegner_plan(st).unwrap().faktor, 1.0);
        assert!(!c.gegner_plan(st).unwrap().gruende.iter().any(|g| g.contains(&c.world.clubs[st].manager)) || c.world.clubs[st].manager.is_empty());
    }
    #[test]
    fn halbzeitplan_schalter() {
        let mut c = karriere();
        let s = std::env::temp_dir().join(format!("calciom-halbzeitplan-{}", std::process::id()));
        let datei = |an: bool| { crate::fl27::halbzeitplan_schreiben(&s, an).unwrap(); std::fs::read_to_string(s.join("flw/halbzeitplan.txt")).unwrap() };
        assert_eq!((datei(false), datei(true)), ("an=0\r\n".into(), "an=1\r\n".into()));
        assert!(!c.halbzeitplan_wenn(false), "nobody gets the unconfirmed plan by default");
        c.aus.push("+gegner_pause_fl27".into()); // roh
        assert!(c.halbzeitplan_wenn(false) && !c.halbzeitplan_wenn(true), "the earlier test stays, but only without the live control");
        for f in ["gegner_fl27", "gegnertaktik"] { c.set_feature(f, false); assert!(!c.halbzeitplan_wenn(false), "{f}"); c.set_feature(f, true); }
        let _ = std::fs::remove_dir_all(&s);
    }
    #[test]
    fn rueckspiel_lage() {
        let mut c = karriere();
        // the next match against a club, made a second leg after a 0:3 in the first leg from his view
        let t = c.next_termin().expect("a next match");
        let f = c.fixture(t);
        let geg = if f.h == c.own { f.a } else { f.h };
        let ci = c.world.cups.len();
        let mut cup = c.world.cups.first().cloned().expect("a cup");
        cup.fx.clear();
        cup.fx.push(crate::cups::CupFx { f: crate::world::Fixture { day: f.day.saturating_sub(7), h: geg, a: c.own, hg: 0, ag: 3, zeit: 0 }, stage: 30, leg: 1, neutral: false, pens: None, et: false, remis: 0 });
        cup.fx.push(crate::cups::CupFx { f: crate::world::Fixture { day: f.day, h: c.own, a: geg, hg: -1, ag: -1, zeit: 0 }, stage: 30, leg: 2, neutral: false, pens: None, et: false, remis: 0 });
        c.world.cups.push(cup);
        let w = c.spiel_gegen(geg);
        assert!(w.is_some());
        let mut wn = Wunsch::default();
        c.lage_wuensche(geg, Some((Wo::Pokal(ci), c.world.cups[ci].fx[1].f, 1)), "t", &mut wn);
        assert!(wn.ment >= 1.5, "three down from the first leg: he has to come ({})", wn.ment);
        assert!(wn.gruende.iter().any(|g| g.1.contains("0:3")), "the report names the first leg");
        // ahead from the first leg: he sits deeper
        c.world.cups[ci].fx[0].f.hg = 2; c.world.cups[ci].fx[0].f.ag = 0;
        let mut wv = Wunsch::default();
        c.lage_wuensche(geg, Some((Wo::Pokal(ci), c.world.cups[ci].fx[1].f, 1)), "t", &mut wv);
        assert!(wv.ment < wn.ment && wv.r[7] < 0.0, "{} {:?}", wv.ment, wv.r);
    }
    #[test]
    fn gegner_plan_b_greift_und_bleibt_stimmig() {
        let mut c = karriere();
        while c.today_match().is_none() { c.end_day().unwrap(); }
        let f = c.fixture(c.today_match().unwrap());
        let geg = if f.h == c.own { f.a } else { f.h };
        // he is behind after an hour: every type but none at all opens up
        assert_eq!(c.gegner_reaktion(geg, 89, -1, false, false), Some(Art::Aufmachen));
        assert_eq!(c.gegner_reaktion(geg, 30, 0, false, false), None);
        assert_eq!(c.gegner_reaktion(geg, 50, 0, true, false), Some(Art::Rot));
        let mut gegriffen = 0;
        let mut beide = 0;
        c.plan_b = crate::game::PlanB { an: true, minute: 46, wenn: 1, mentalitaet: 1 };
        for _ in 0..60 {
            let r = c.prepare_match(None);
            // goals and score agree, every sub's man coming on was not on the pitch before
            assert_eq!(r.hg as usize, r.events.iter().filter(|e| e.side == 0 && e.kind <= 1).count());
            assert_eq!(r.ag as usize, r.events.iter().filter(|e| e.side == 1 && e.kind <= 1).count());
            let name = c.world.clubs[geg].manager.clone();
            let gs = if f.h == c.own { 1 } else { 0 };
            if r.reason.contains(&name) && !name.is_empty() {
                gegriffen += 1;
                let mut seen: Vec<usize> = (if gs == 0 { &r.xi_h } else { &r.xi_a }).iter().map(|x| x.1).collect();
                for e in r.events.iter().filter(|e| e.kind == 5 && e.side == gs) { let on = e.pid2.unwrap(); assert!(!seen.contains(&on), "a sub came on twice"); seen.push(on); }
            }
            if r.reason.contains(&crate::tf!("ui.planb.bericht", 46, crate::inhalt::t("ui.live.ment.2"))) && r.reason.contains(&name) { beide += 1; }
        }
        assert!(gegriffen > 0, "the opponent's bench never reacted");
        // our Plan B still works next to his (both in one match at least once)
        assert!(beide > 0, "never both Plan Bs in one match");
        // switched off: no reaction of his
        c.set_feature("gegner_plan_b", false); // roh
        for _ in 0..10 { let r = c.prepare_match(None); assert!(!r.reason.contains(&c.world.clubs[geg].manager) || c.world.clubs[geg].manager.is_empty()); }
    }
    #[test]
    fn lernt_aus_dem_letzten_duell() {
        let mut c = karriere();
        let k = (0..c.world.clubs.len()).find(|&k| k != c.own).unwrap();
        let ohne = c.gegner_plan(k).unwrap().faktor;
        c.t9 = Taktik9::aus_idee(0);
        c.duell_merken(k, 4, 0);
        let nach = c.gegner_plan(k).unwrap();
        assert!(nach.faktor > ohne, "a clear defeat makes him adapt more ({ohne} → {})", nach.faktor);
        assert!(nach.gruende.iter().any(|g| g.contains("0:4")));
        // a win against us: he changes less; a new coach has learnt nothing
        c.duell_merken(k, 0, 2);
        assert!(c.gegner_plan(k).unwrap().faktor < ohne);
        c.world.clubs[k].manager = "Neu".into(); // roh
        let neu = c.gegner_plan(k).unwrap().faktor;
        let merk = std::mem::take(&mut c.duelle);
        assert_eq!(c.gegner_plan(k).unwrap().faktor, neu, "the new coach ignores his predecessor's defeat");
        c.duelle = merk;
        // kept in the save: one entry per club, read back with serde default
        assert_eq!(c.duelle.iter().filter(|d| d.club == k).count(), 1);
        let j = serde_json::to_string(&c.duelle).unwrap();
        assert_eq!(serde_json::from_str::<Vec<Duell>>(&j).unwrap(), c.duelle);
        c.set_feature("gegner_lernt", false); // roh
        c.world.clubs[k].manager = c.duelle[0].trainer.clone();
        assert_eq!(c.gegner_plan(k).unwrap().faktor, ohne);
    }
}
