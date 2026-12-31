//! How an AI team plays, eleven values from -10 to 10, in a small file beside the FL27 gameplay modules. They come from what the bank says
//! about the coach (teamprofil.toml turns his text and tags into values), and where that is silent from his squad. The modules mix
//! them with FL27's own tactics; a value nobody knows stays "-" and FL27's tactic counts alone. Never our own team: it follows our tactic.
use crate::{game::Career, trainerbank::Trainer, world::Player};
use serde_json::Value;

pub(crate) const DATEI: &str = "CalcioM_TeamProfiles.txt"; // roh
/// In the order of the file, `felder` of the rules.
pub type Profil = [Option<i32>; 11];

fn r(pfad: &str) -> &'static Value { crate::regeln::wert("teamprofil", pfad) } // roh
fn feld(k: &str) -> usize { r("felder").as_array().and_then(|a| a.iter().position(|x| x == k)).unwrap_or_else(|| panic!("teamprofil.toml: {k}")) } // roh
fn worte<'a>(v: &'a Value) -> impl Iterator<Item = &'a str> { v.as_array().into_iter().flatten().filter_map(Value::as_str) }
fn eines(v: &Value, satz: &str) -> bool { worte(v).any(|w| satz.contains(w)) }
/// The longest of the words that begins somewhere in `x`, not in the middle of another word.
fn finde<'a>(v: &'a Value, x: &str) -> Option<(usize, &'a str)> {
    let mut w: Vec<&str> = worte(v).collect();
    w.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
    w.into_iter().find_map(|w| x.match_indices(w).find(|(i, _)| !x[..*i].chars().next_back().is_some_and(char::is_alphabetic)).map(|(i, _)| (i, w)))
}
/// What the bank says about a coach. Text first, then his own fields in the bank, last the short entries where all else is silent.
pub fn vom_trainer(t: &Trainer, angaben: Option<&Value>) -> Profil {
    let zahl = |k: &str| r(k).as_f64().unwrap_or(1.0);
    let (mut plus, mut minus) = ([0f64; 11], [0f64; 11]);
    let text = format!("{} ", t.stil.to_lowercase().trim_end_matches([' ', '.'])).replace("; ", "\n").replace(". ", "\n"); // roh
    let saetze = text.split('\n').map(|s| (s.to_string(), 1.0)).chain(t.tags.iter().map(|g| (g.replace('_', " "), zahl("merkmal_faktor")))); // roh
    for (satz, g) in saetze {
        // what stands before "but" counts less
        let teile = match worte(r("heute")).find_map(|h| satz.split_once(h)) { Some((a, b)) => vec![(a, g * zahl("heute_faktor")), (b, g)], None => vec![(satz.as_str(), g)] }; // roh
        for (x, g) in teile {
            if eines(r("schweigt"), x) { continue; } // roh
            for regel in r("regel").as_array().into_iter().flatten() { // roh
                let Some((i, w)) = finde(&regel["text"], x) else { continue }; // roh
                if eines(&regel["ohne"], x) { continue; } // roh
                let davor = [",", " und ", " mit "].iter().fold(&x[..i], |s, t| s.rsplit(t).next().unwrap_or(s)); // roh
                if eines(r("nein"), &format!(" {davor}")) { continue; } // roh
                let g = if eines(r("halb"), &format!(" {davor}{w}")) { g * zahl("halb_faktor") } else { g }; // roh
                for (k, v) in regel["wert"].as_object().into_iter().flatten() { // roh
                    let (k, v) = (feld(k), v.as_f64().unwrap_or(0.0) * g);
                    plus[k] = plus[k].max(v);
                    minus[k] = minus[k].min(v);
                }
            }
        }
    }
    let mut p: Profil = std::array::from_fn(|k| (plus[k] != 0.0 || minus[k] != 0.0).then(|| (plus[k] + minus[k]).round() as i32));
    let kurz = |p: &mut Profil, art: &str, wort: &str, streit: bool| for (k, v) in r(art)[wort].as_object().into_iter().flatten() {
        let k = feld(k);
        if p[k].is_none() || streit && plus[k] > 0.0 && minus[k] < 0.0 { p[k] = v.as_i64().map(|v| v as i32); }
    };
    // a text that says both about the pressing: the bank's own short entry decides
    kurz(&mut p, "pressing", &t.pressing, true); // roh
    if p[feld("aufbau")].is_none() && p[feld("tempo")].is_none() { kurz(&mut p, "idee", &t.idee, false); } // roh
    if let Some(a) = angaben {
        for k in ["linie", "kette"] { kurz(&mut p, k, a[k].as_str().unwrap_or(""), false); } // roh
        for (k, v) in a["spielweise"].as_object().into_iter().flatten() { // roh
            let Some(k) = worte(r("felder")).position(|x| x == k) else { continue }; // roh
            p[k] = v.as_f64().map(|v| v.clamp(-10.0, 10.0).round() as i32).or(p[k]);
        }
    }
    // a deep block does not press high up the pitch
    if p[feld("linie")].is_some_and(|v| v as f64 <= zahl("block_linie")) { let k = feld("pressing"); p[k] = p[k].map(|v| v.min(zahl("block_pressing") as i32)); } // roh
    p
}
/// What a squad is good at, against all clubs of the world; nothing for what a squad does not tell.
pub fn vom_kader<'a>(kader: impl Iterator<Item = &'a Player>) -> Profil {
    let k = |x: &str| r("kader")[x].as_f64().unwrap_or(0.0) as f32; // roh
    let mut s: Vec<&Player> = kader.filter(|p| p.attrs.len() == 25 && p.pos != "GK").collect(); // roh
    s.sort_by(|a, b| b.ovr.total_cmp(&a.ovr));
    s.truncate(k("spieler") as usize); // roh
    if s.len() < 11 { return Profil::default(); }
    let schnitt = |v: Vec<f32>| (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32);
    // mean of the attributes `i` (pesdb::ATTRS) over the players on these positions
    let m = |pos: &[&str], i: &[usize]| schnitt(s.iter().filter(|p| pos.is_empty() || pos.contains(&p.pos.as_str())).map(|p| i.iter().map(|&i| p.attrs[i]).sum::<f32>() / i.len() as f32).collect());
    let beste = |i: usize, n: usize, pos: &[&str]| { let mut v: Vec<f32> = s.iter().filter(|p| pos.is_empty() || pos.contains(&p.pos.as_str())).map(|p| p.attrs[i]).collect(); v.sort_by(|a, b| b.total_cmp(a)); v.truncate(n); schnitt(v) };
    let ovr = |pos: &[&str]| schnitt(s.iter().filter(|p| pos.contains(&p.pos.as_str())).map(|p| p.ovr).collect());
    const AUSSEN: [&str; 6] = ["LB", "RB", "LMF", "RMF", "LWF", "RWF"]; // roh
    const VORN: [&str; 7] = ["CF", "SS", "LWF", "RWF", "AMF", "LMF", "RMF"]; // roh
    const INNEN: [&str; 5] = ["CMF", "AMF", "DMF", "CF", "SS"]; // roh
    const KOPF: [&str; 9] = ["CF", "SS", "LWF", "RWF", "AMF", "LMF", "RMF", "CMF", "DMF"]; // roh
    let minus = |a: Option<f32>, b: Option<f32>| Some(a? - b?);
    let roh = [
        ("aufbau", minus(m(&[], &[5, 7, 14]), m(&[], &[1, 4]))), // roh
        ("tempo", minus(m(&VORN, &[10, 11]), m(&INNEN, &[4]))), // roh
        ("breite", minus(ovr(&AUSSEN), ovr(&INNEN))), // roh
        ("flanken", minus(m(&AUSSEN, &[5]), m(&[], &[4])).zip(minus(beste(7, 2, &KOPF), m(&[], &[4]))).map(|(a, b)| a + b)), // roh
        ("dribbling", minus(beste(2, 3, &[]), m(&[], &[4]))), // roh
        ("fernschuss", minus(beste(12, 3, &[]), m(&[], &[6]))), // roh
        ("nachruecken", minus(m(&AUSSEN[..2], &[0]), m(&AUSSEN[..2], &[17]))), // roh
    ];
    let mut p = Profil::default();
    for (n, v) in roh {
        let z = &r("kader")[n]; // roh
        let (mitte, streu, g) = (z[0].as_f64().unwrap_or(0.0) as f32, z[1].as_f64().unwrap_or(1.0) as f32, k("grenze")); // roh
        p[feld(n)] = v.map(|v| (k("faktor") * (v - mitte) / streu).clamp(-g, g).round() as i32); // roh
    }
    p
}
fn zeile(p: &Profil, ids: impl Iterator<Item = u32>) -> String {
    let w: Vec<String> = p.iter().map(|v| v.map_or("-".to_string(), |v| v.to_string())).collect();
    format!("{} : {}\r\n", w.join(" "), ids.map(|i| i.to_string()).collect::<Vec<_>>().join(" ")) // roh
}
impl Career {
    /// How the club plays: its coach, and its squad where nothing is known about him.
    pub fn teamprofil(&self, club: usize) -> Profil {
        let c = &self.world.clubs[club];
        let t = c.trainer.as_ref().map_or(Profil::default(), |t| vom_trainer(t, crate::trainerbank::angaben(&t.name)));
        let k = vom_kader(c.squad.iter().map(|&p| &self.world.players[p]));
        std::array::from_fn(|i| t[i].or(k[i]))
    }
    /// Where his coach attacks: Some(true) out wide, Some(false) through the middle, None when nothing clear is known.
    pub(crate) fn ueber_aussen(&self, club: usize) -> Option<bool> {
        let (b, ab) = (self.teamprofil(club)[feld("breite")]?, r("seite_ab").as_i64().unwrap_or(5) as i32); // roh
        (b.abs() >= ab).then_some(b > 0)
    }
    /// One line for the opponent of the next match: his eleven values and the ids of his squad, by which the module knows him.
    pub(crate) fn teamprofil_text(&self) -> Option<String> {
        let f = self.next_match()?;
        let g = [f.h, f.a].into_iter().find(|&c| c != self.own)?;
        Some(format!("# CalcioM: how the opponent plays, -10 to 10: {}\r\n", worte(r("felder")).collect::<Vec<_>>().join(" ")) // roh
            + &zeile(&self.teamprofil(g), self.world.clubs[g].squad.iter().map(|&p| self.world.players[p].id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(stil: &str, tags: &[&str], idee: &str, pressing: &str) -> Trainer { Trainer { stil: stil.into(), tags: tags.iter().map(|x| x.to_string()).collect(), idee: idee.into(), pressing: pressing.into(), ..Default::default() } }
    fn p(v: &str) -> Profil { let v: Vec<Option<i32>> = v.split(' ').map(|x| x.parse().ok()).collect(); v.try_into().unwrap() }
    /// The same sentences give the same values as in the script the check list is made with.
    #[test]
    fn text_wird_zu_werten() {
        let proben: &[(&str, &[&str], &str, &str, &str)] = &[
            ("Positionsspiel mit hohem Ballbesitz und Pressing.", &["ballbesitz"], "ballbesitz", "hoch", "-8 -6 - - 5 4 - - - - 4"), // roh
            ("Vertikaler Fußball mit aggressivem Gegenpressing; hohe Abwehrlinie, aggressives Gegenpressing.", &[], "", "", "- 7 - - 9 9 10 5 - - -"), // roh
            ("Tiefer Block, schnelles Umschalten und Konter.", &["kompakt"], "konter", "tief", "- 7 - - -7 -9 - - - - -5"), // roh
            ("Früher tiefer Block, inzwischen hohes Pressing.", &[], "", "", "- - - - 8 2 - - - - -1"), // roh
            ("Wenig dokumentiert; Co-Trainer mit Ballbesitz.", &[], "ballbesitz", "tief", "-5 -4 - - -5 -4 - - - - -"), // roh
            ("Kein Ballbesitz, eher direktes Spiel über die Flügel.", &["pragmatisch"], "", "hoch", "1 5 6 4 5 - - -3 - - -1"), // roh
            ("Wenig Ballbesitz und Konter.", &[], "ballbesitz", "", "1 7 - - - - - - - - -"), // roh
            ("", &["gegenpressing", "offensiv_mutig"], "pragmatisch", "", "- - - - 5 3 6 4 - - 2"), // roh
            ("", &[], "konter", "hoch", "- 5 - - 5 - - - - - -"), // roh
            ("Kompakte Defensive, aber mutig nach vorne. Hohes Tempo", &[], "", "", "- 6 - - -1 -2 - 4 - - 5"), // roh
            ("Kompakt und defensiv stabil, laufarbeit und zweikämpfe.", &[], "", "hoch", "- - - - 2 -5 - -4 - - -4"), // roh
            ("Ohne Pressing und mit viel Tempo; statt Kontern Spielkontrolle", &[], "", "", "- 6 - - - - - - - - -"), // roh
            ("Überlappende Außen, Dribbling, Fernschüsse, fließende Strukturen.", &[], "", "", "- - 6 5 - - - - 8 8 6"), // roh
        ];
        for (stil, tags, idee, pressing, soll) in proben { assert_eq!(vom_trainer(&t(stil, tags, idee, pressing), None), p(soll), "{stil} {tags:?}"); }
    }
    #[test]
    fn angaben_gehen_vor_kader_fuellt_auf() {
        let a = serde_json::json!({ "linie": "hoch", "kette": "drei", "spielweise": { "tempo": 42, "pressing": -3, "quatsch": 5, "risiko": "x" } }); // roh
        let q = vom_trainer(&t("Hohes Pressing.", &[], "", ""), Some(&a));
        assert_eq!((q[feld("tempo")], q[feld("pressing")], q[feld("linie")], q[feld("breite")], q[feld("risiko")]), (Some(10), Some(-3), Some(4), Some(3), None));
        let mut c = Career::new(crate::world::testwelt(1), 0, "Test");
        let f = c.next_match().unwrap();
        let g = if f.h == c.own { f.a } else { f.h };
        for (j, &p) in c.world.clubs[g].squad.clone().iter().enumerate() { c.world.players[p].attrs = (0..25).map(|i| 60.0 + ((i * 7 + j * 5) % 23) as f32).collect(); }
        c.world.clubs[g].trainer = None;
        let k = c.teamprofil(g);
        assert!(k[0].is_some() && k.iter().flatten().all(|v| v.abs() <= 4), "{k:?}");
        assert!(["pressing", "linie", "gegenpressing", "risiko"].iter().all(|x| k[feld(x)].is_none()), "a squad says nothing about it");
        // another coach, another way of playing; his values stay, the squad fills the rest
        c.world.clubs[g].trainer = Some(t("Hohes Pressing, direktes Spiel.", &[], "", ""));
        let m = c.teamprofil(g);
        assert_eq!((m[0], m[feld("pressing")], m[feld("dribbling")]), (Some(2), Some(9), k[feld("dribbling")]));
        // FL27's attacking area says the same as the profile
        assert_eq!(c.ueber_aussen(g), None);
        c.world.clubs[g].trainer.as_mut().unwrap().stil = "Flügelspiel.".into(); // roh
        assert_eq!((c.ueber_aussen(g), c.gegner_plan(g).unwrap().t.breite), (Some(true), 0));
        c.world.clubs[g].trainer.as_mut().unwrap().stil = "Aufbau durch Mitte.".into(); // roh
        assert_eq!((c.ueber_aussen(g), c.gegner_plan(g).unwrap().t.breite), (Some(false), 1));
        // the file: one line, the opponent only
        let text = c.teamprofil_text().unwrap();
        let z: Vec<&str> = text.lines().skip(1).collect();
        assert_eq!(z.len(), 1);
        let (w, ids) = z[0].split_once(" : ").unwrap();
        assert_eq!((w.split(' ').count(), ids.split(' ').count()), (11, c.world.clubs[g].squad.len()));
        assert!(c.world.clubs[c.own].squad.iter().all(|&p| !ids.split(' ').any(|x| x == c.world.players[p].id.to_string())));
        assert_eq!(vom_kader(std::iter::empty()), Profil::default());
    }
}
