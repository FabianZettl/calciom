//! No German in the other languages: every text table, every message kind and a simulated season, checked against the
//! words that only the German texts use. The language is one switch for the whole program, so each language runs in a
//! process of its own (the ignored test `lauf`, started by `kein_deutsch_in_anderen_sprachen`).
#[cfg(test)] // the whole file: tools/kennungen.py leaves out what follows
use crate::inhalt::*;
use crate::game::{Action, Career};
use std::collections::{BTreeMap, BTreeSet, HashSet};

const EIGENE: [&str; 8] = ["mensch", "presse", "spielerprofil", "farm", "handbuch", "handbuch_texte", "geschichten", "storys"];

fn woerter(s: &str) -> impl Iterator<Item = String> + '_ {
    s.split(|c: char| !c.is_alphabetic()).filter(|w| w.chars().count() >= 3).map(|w| w.to_lowercase())
}
/// Without the placeholders: `{verein}` is no German word on the screen.
fn ohne_platzhalter(s: &str) -> String {
    let (mut aus, mut tief) = (String::new(), 0);
    for c in s.chars() { match c { '{' => tief += 1, '}' => tief -= 1, _ if tief == 0 => aus.push(c), _ => {} } }
    aus
}
/// Every text the program can show in the chosen language, with its key (the way the code reads it, fallbacks included).
fn alle_texte() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = schluessel_tabelle().keys().map(|k| (k.clone(), ohne_platzhalter(t(k)))).collect();
    for n in EIGENE { let mut m = Texte::new(); flach(eigen(n), n, &mut m); v.extend(m.into_iter().map(|(k, x)| (k, ohne_platzhalter(&x)))); }
    v
}
/// Words of the German texts that neither English nor the language itself uses, and no name of the world contains.
struct Pruefer { deutsch: HashSet<String>, wettbewerbe: Vec<String>, funde: BTreeMap<String, String> }
impl Pruefer {
    fn neu(s: Sprache, namen: &str) -> Self {
        let mut deutsch: HashSet<String> = HashSet::new();
        sprache_setzen(Sprache::De);
        for (_, x) in alle_texte() { deutsch.extend(woerter(&x)); }
        // the translations as they are, without fallback: a German text shown for want of a translation must not count
        for i in [Sprache::En as usize, s as usize] {
            for (_, z) in schluessel_tabelle() { if z[i] != z[0] { for w in woerter(&ohne_platzhalter(z[i])) { deutsch.remove(&w); } } }
            sprache_setzen(SPRACHEN[i]);
            for n in EIGENE { let mut m = Texte::new(); flach(eigen(n), "", &mut m); for x in m.values() { for w in woerter(&ohne_platzhalter(x)) { deutsch.remove(&w); } } }
        }
        for w in woerter(namen).chain(GLEICH.iter().map(|w| w.to_string())).chain(GLEICH_IN.iter().filter(|x| x.0 == s).map(|x| x.1.to_string())) { deutsch.remove(&w); }
        sprache_setzen(s);
        Pruefer { deutsch, wettbewerbe: wettbewerbsnamen(), funde: BTreeMap::new() }
    }
    fn pruefe(&mut self, wo: &str, text: &str) {
        // a competition's real name as a whole ("DFB-Pokal"), never its words alone
        let text = &self.wettbewerbe.iter().fold(text.to_string(), |t, n| t.replace(n.as_str(), "·"));
        // a row of results in this language's letters is no word (Spanish won, drawn, won: "GEG", in German short for "against")
        let form: Vec<char> = ["ui.form.S", "ui.form.U", "ui.form.N"].iter().flat_map(|k| t(k).chars()).collect();
        let ohne_form = text.split_inclusive(|c: char| !c.is_alphanumeric()).filter(|x| { let x = x.trim_end_matches(|c: char| !c.is_alphanumeric()); x.is_empty() || x.chars().count() > 5 || !x.chars().all(|c| form.contains(&c)) }).collect::<String>();
        let w: BTreeSet<String> = woerter(&ohne_form).filter(|w| self.deutsch.contains(w)).collect();
        // a key in place of its text ("gp.g.heim")
        for k in text.split(|c: char| !(c.is_ascii_alphanumeric() || "._".contains(c))).map(|k| k.trim_matches('.')).filter(|k| k.contains('.') && schluessel_tabelle().contains_key(*k)) {
            self.funde.entry(format!("key {k}")).or_insert_with(|| format!("{wo}: {text:?}"));
        }
        if !w.is_empty() { self.funde.entry(wo.to_string()).or_insert_with(|| format!("{w:?} in {:?}", text)); }
    }
    fn post(&mut self, c: &Career, ab: u64) {
        for m in c.inbox.iter().filter(|m| m.id > ab) {
            let art = match &m.action { Action::Wahl { art, .. } => art.split(':').take(2).collect::<Vec<_>>().join(":"), _ => m.art.clone() };
            // what the inbox shows as the sender
            let von = crate::pool::absender_echt(c.club().id, &c.club().name, &m.from).map_or_else(|| anzeige(&m.from).to_string(), |x| format!("{} {}", x.0, x.1));
            for (teil, x) in [("from", &von), ("title", &m.title), ("body", &m.body)] { self.pruefe(&format!("mail {art} {teil} {}", muster(x)), x); }
            if let Action::Wahl { optionen, .. } = &m.action { for o in optionen { self.pruefe(&format!("mail {art} option {}", o.0), &o.1); } }
        }
    }
}
/// The real names of the competitions as the packs bring them, longest first; a German description ("Kroatischer Pokal") is none.
fn wettbewerbsnamen() -> Vec<String> {
    let datei: serde_json::Value = serde_json::from_str(&crate::pakete::oder("wettbewerbsnamen.json", include_str!("../assets/wettbewerbsnamen.json"))).unwrap();
    let tafel = |k: &str| crate::regeln::wert_oder("pokalnamen", k).and_then(|v| v.as_object().cloned()).unwrap_or_default();
    let mut v: Vec<String> = datei.as_object().unwrap().clone().into_iter().filter(|(k, _)| !k.starts_with('_') && !k.starts_with("FIFA_")).chain(tafel("pokal")).chain(tafel("supercup"))
        .filter_map(|(_, n)| n.as_str().map(str::to_string)).filter(|n| !crate::cups::beschreibung(n)).collect();
    v.sort_by_key(|n| std::cmp::Reverse(n.len()));
    v.dedup();
    v
}
/// The start of a text, to group findings of the same kind.
fn muster(s: &str) -> String { s.chars().take(24).collect() }
/// Words that are the same in German and in another language, and people's names of the program: no finding.
const GLEICH: &[&str] = &["aug", "feb", "apr", "optimal", "ultra", "alt", "pos", "comedy", "satire", "streaming", "fps", "showman", "deutsch", "dominant", "variante", "playout", "superstar",
    "trainer", "turbo", "economy", "dribbler", "overlapper", "florida", "xga", "xgd", "china", "haldorsen", "brück", "lev", "moreau", "muster",
    "april", "jul", "japan", "london", "teamwork", "sprinter", "essay", "rehabilitation", "mindset", "clique", "motivator", "minimal", "commander", "concacaf", "copa", "ofc", "mezzala", "regista"];
/// The same for one language only: "Nizza" is right in Italian, in English and French it would be German.
const GLEICH_IN: &[(Sprache, &str)] = &[(Sprache::En, "turin"), (Sprache::En, "raumdeuter"), (Sprache::Fr, "turin"), (Sprache::It, "nizza")];
/// Every name of the world (clubs, players, coaches, staff …) in one string: names are no German text.
fn namen(c: &Career) -> String {
    let w = &c.world;
    let mut v: Vec<String> = w.players.iter().map(|p| p.name.clone()).chain(w.clubs.iter().map(|k| k.name.clone())).collect();
    v.push(serde_json::to_string(crate::regeln::wert("namen", "vereinswoerter")).unwrap());
    v.join(" ")
}

/// Every language has every German text, no shorter list and nothing left empty (a gap would show English or German).
#[test]
fn nichts_fehlt() {
    let mut fehlt = vec![];
    for (k, z) in schluessel_tabelle() {
        if z[0].trim().is_empty() || k.split('.').any(|x| x.starts_with('_')) { continue; }
        for s in &SPRACHEN[1..] { if z[*s as usize].trim().is_empty() { fehlt.push(format!("{} {k}", s.code())); } }
    }
    let lies = |datei: String| { let mut m = Texte::new(); flach(&serde_json::from_str(&std::fs::read_to_string(format!("{}/assets/texte/{datei}.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap(), "", &mut m); m };
    for n in EIGENE {
        let de = lies(n.to_string());
        for s in &SPRACHEN[1..] {
            let m = lies(format!("{n}.{}", s.code()));
            fehlt.extend(de.iter().filter(|(k, x)| !x.trim().is_empty() && !k.starts_with('_') && m.get(*k).is_none_or(|y| y.trim().is_empty())).map(|(k, _)| format!("{} {n}.{k}", s.code())));
        }
    }
    fehlt.sort();
    assert!(fehlt.is_empty(), "{} texts missing:\n{}", fehlt.len(), fehlt.iter().take(80).cloned().collect::<Vec<_>>().join("\n"));
}
/// `crate::id("SIEG!")`: a word with a mark behind it is a shown text, id() only hides it from tools/kennungen.py.
#[test]
fn kein_satz_als_kennung() {
    fn dateien(d: &std::path::Path, v: &mut Vec<std::path::PathBuf>) { for e in std::fs::read_dir(d).unwrap().flatten() { let p = e.path(); if p.is_dir() { dateien(&p, v) } else if p.extension().is_some_and(|x| x == "rs") { v.push(p) } } }
    let (mut v, mut funde) = (vec![], vec![]);
    dateien(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")), &mut v);
    for p in v.iter().filter(|p| !p.ends_with("sprachtest.rs")) {
        let t = std::fs::read_to_string(p).unwrap();
        for x in t.split("\n#[cfg(test)]").next().unwrap().split("id(\"").skip(1).filter_map(|x| x.split('"').next()) {
            let wort = x.chars().filter(|c| c.is_alphabetic()).count() >= 3;
            if wort && x.ends_with(['!', '?', '…']) || matches!(x.trim(), "heute" | "morgen" | "gestern" | "keine") || x.starts_with(' ') && matches!(x.trim(), "und" | "oder" | "gegen" | "mit") { funde.push(format!("{}: {x}", p.display())); }
        }
    }
    assert!(funde.is_empty(), "{funde:#?}");
}

#[test]
#[ignore = "checks against the real world names; the public world has made-up ones"]
fn kein_deutsch_in_anderen_sprachen() {
    let exe = std::env::current_exe().unwrap();
    let kinder: Vec<_> = SPRACHEN[1..].iter().map(|s| {
        let d = std::env::temp_dir().join(format!("calciom-sprachtest-{}-{}", std::process::id(), s.code()));
        std::fs::create_dir_all(&d).unwrap();
        let k = std::process::Command::new(&exe).args(["sprachtest::lauf", "--exact", "--ignored", "--nocapture"])
            .env("CALCIOM_TEST_SPRACHE", s.code()).env("CALCIOM_KARRIEREN", &d).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
        (s.code(), d, std::thread::spawn(move || k.wait_with_output().unwrap()))
    }).collect();
    let mut fehler = vec![];
    for (code, d, k) in kinder {
        let o = k.join().unwrap();
        let _ = std::fs::remove_dir_all(d);
        let aus = String::from_utf8_lossy(&o.stderr).to_string();
        assert!(String::from_utf8_lossy(&o.stdout).contains("1 test"), "{code}: the run did not start: {aus}");
        if !o.status.success() { fehler.push(format!("== {code}\n{aus}")); }
    }
    assert!(fehler.is_empty(), "German in another language:\n{}", fehler.join("\n"));
}

/// One language (CALCIOM_TEST_SPRACHE); started by the test above.
#[test]
#[ignore]
fn lauf() {
    let Ok(code) = std::env::var("CALCIOM_TEST_SPRACHE") else { return };
    let s = sprache_aus(&code);
    sprache_setzen(s);
    let mut c = Career::new(crate::world::testwelt(9), 3, "Test");
    let mut p = Pruefer::neu(s, &namen(&c));
    // 0. the check itself: a real cup name is no German, German words about cups still are, with and without that name
    p.wettbewerbe.push("DFB-Pokal".into());
    for (text, rot) in [("DFB-Pokal", false), ("Pokal gewonnen", true), ("DFB-Pokal gewonnen", true), ("Kroatischer Pokal", true), ("Nizza", s != Sprache::It), ("Turin", !matches!(s, Sprache::En | Sprache::Fr))] {
        p.pruefe("probe", text);
        assert_eq!(p.funde.remove("probe").is_some(), rot, "{code}: {text}");
    }
    p.wettbewerbe.pop();
    // cups and supercups without a real name: made in this language, also when the save was made in German
    for land in ["Polen", "Kroatien", "Russland", "Ukraine", "Serbien", "Belgien"] {
        let mut w = crate::world::testwelt(9);
        let (vor, nach) = (|k: &str| tf_in(Sprache::De, k, &[land.into()]), |k: &str| tf_in(s, k, &[crate::nationen::anzeige(land)]));
        for (teams, name) in [(vec![0; 2], vor("ui.cups.supercup_fallback")), (vec![0; 8], vor("ui.cups.pokal_fallback"))] {
            w.titles.push(crate::cups::Title { season: 0, comp: name.clone(), club: 0 });
            w.cups.push(crate::cups::Cup { name, key: String::new(), kind: 0, country: land.into(), teams, fx: vec![], stage: 34, alive: vec![], winner: None, days: vec![], lauf: None });
        }
        w.pokale_benennen();
        let n: Vec<&String> = w.cups[w.cups.len() - 2..].iter().map(|x| &x.name).collect();
        assert_eq!(*n[0], nach("ui.cups.supercup_fallback"));
        assert_eq!(w.titles[w.titles.len() - 2..].iter().map(|x| &x.comp).collect::<Vec<_>>(), n);
        for x in n { p.pruefe(&format!("cup {land}"), x); }
    }
    // 1. every text of every table, with the fallbacks the program uses
    for (k, x) in alle_texte() { p.pruefe(&format!("text {k}"), &x); }
    // 2. results: neither the words nor the letters of the German form row
    for k in ["liga.ausgang.", "liga.form.", "tabelle.", "ui.saison.", "ui.cup.", "live."] {
        let drei = |s: Sprache| ["s", "u", "n"].map(|x| t_in(s, &format!("{k}{x}")));
        if drei(s) == drei(Sprache::De) { p.funde.insert(format!("result {k}"), format!("{:?}", drei(s))); }
    }
    // 3. one message of every kind, then a season with every message, headline, question and reason
    c.beispiel_meldungen();
    let mut ab = 0;
    let mut feed: HashSet<String> = HashSet::new();
    // the whole season (its end included) in English, the first weeks in the others: their texts are all checked in 1.
    for _ in 0..if s == Sprache::En { crate::date::SEASON_DAYS + 10 } else { 60 } {
        if c.today_match().is_some() { let r = c.prepare_match(None); p.pruefe("match reason", &r.reason); c.apply_own_match(r); }
        for _ in 0..6 { let Some(q) = c.press.clone() else { break }; p.pruefe("press question", &q.q); for a in &q.answers { p.pruefe("press answer", &a.0); } c.answer_press(Some(0)); }
        p.post(&c, ab);
        ab = c.inbox.iter().map(|m| m.id).max().unwrap_or(ab).max(ab);
        for x in &c.feed { if feed.insert(x.head.clone()) { p.pruefe(&format!("news {}", muster(&x.head)), &format!("{} {}", x.head, x.text)); } }
        c.ultimatum = None;
        c.fired = false;
        c.end_day().unwrap();
        for i in 0..c.inbox.len() {
            if c.inbox.get(i).is_none_or(|m| m.done || !matches!(m.action, Action::Wahl { .. })) { continue; }
            let id = c.inbox[i].id;
            c.answer(i, true, (id % 3) as u8);
            if let Some(m) = c.inbox.iter().find(|m| m.id == id) { let b = m.body.clone(); p.pruefe(&format!("answer {}", muster(&m.title)), &b); }
        }
    }
    for g in c.mensch.gruende.clone() { p.pruefe(&format!("reason {}", muster(&g.grund)), &format!("{} · {} · {}", anzeige(&g.bezug), anzeige(&g.was), g.grund)); }
    // 4. a key player out of form (Kai 23.12.): the mail with its buttons and the reply to each of them
    let r = crate::storys::regel("fuehrungsspieler_ausser_form").unwrap();
    let q = c.squad()[0];
    for k in 0..r["antworten"].as_array().unwrap().len() as u8 {
        let ab = c.inbox.iter().map(|m| m.id).max().unwrap_or(0);
        c.story_senden(r, Some(q));
        p.post(&c, ab);
        let id = c.inbox[0].id;
        c.answer(0, true, k);
        let m = c.inbox.iter().find(|m| m.id == id).unwrap();
        p.pruefe(&format!("form answer {k}"), &m.body);
    }
    // 5. every other club under a caretaker: a fixed case, in the season above it depends on who gets sacked when
    let mut c = Career::new(crate::world::testwelt(9), 3, "Test");
    let l = c.league();
    c.world.day = (150..).find(|&d| crate::date::ymd(c.world.season, d).2 == 1).unwrap();
    let heute = c.world.day;
    for f in c.world.leagues[l].fixtures.iter_mut().filter(|f| f.day < heute) { (f.hg, f.ag) = (1, 0); }
    let own = c.own;
    for (k, x) in c.world.clubs.iter_mut().enumerate() { if k != own { x.manager = "Interimstrainer".into(); x.pressure = 100.0; } } // roh
    let fremd = c.world.leagues[l].teams.iter().copied().find(|&t| t != own).unwrap();
    let name = crate::preise::trainer_name(&c, fremd);
    assert_eq!(name, anzeige("Interimstrainer")); // roh
    c.feed.clear();
    c.board_check();
    c.ehrungen_monat();
    for x in &c.feed { p.pruefe(&format!("caretaker {}", muster(&x.head)), &format!("{} {}", x.head, x.text)); }
    assert!(c.feed.iter().any(|x| x.head.contains(&name)), "no headline names the caretaker");
    assert!(c.ehrungen.iter().any(|e| e.art == "trainer_monat" && e.titel.contains(&name)), "{:?}", c.ehrungen.iter().map(|e| &e.titel).collect::<Vec<_>>()); // roh
    for e in &c.ehrungen { p.pruefe(&format!("caretaker award {}", e.art), &e.titel); }
    let n = p.funde.len();
    for (k, v) in &p.funde { eprintln!("{k}: {v}"); }
    assert!(n == 0, "{code}: {n} findings");
}
