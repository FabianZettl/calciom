//! Injured players (Kai, 23.12.2026): an 18-year-old out with a ligament injury stood at +5 in the weekly development
//! mail, among those who gained most in training, and asked for a regular place. And: a debut is no Skill Point.
#[cfg(test)] // the whole file: tools/kennungen.py leaves out what follows
use crate::game::Career;
use crate::pesdb::{ovr, pos_index};

/// A squad with abilities (the built-in world has none), Monday, a young CMF who is worth more as a DMF.
fn karriere() -> (Career, usize) {
    let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
    c.psyche_an();
    for p in c.squad() { let pl = &mut c.world.players[p]; pl.attrs = vec![pl.ovr.clamp(45.0, 90.0).round(); 25]; pl.ovr = ovr(&pl.attrs, pos_index(&pl.pos)).clamp(30.0, 99.0); }
    while crate::date::weekday(c.world.day) != 0 || c.world.day < 45 { c.world.day += 1; }
    let p = c.squad()[3];
    let pl = &mut c.world.players[p];
    (pl.age, pl.youth, pl.pot, pl.apps, pl.susp) = (18, 0, 80.0, 0, 0);
    pl.pos = "CMF".into();
    // Kai's player as his profile showed him: as a CMF 56, as a DMF 61
    pl.attrs = [54, 52, 55, 66, 51, 59, 62, 68, 74, 79, 66, 61, 81, 68, 72, 59, 67, 68, 76, 82, 40, 40, 40, 40, 40].map(|x| x as f32).to_vec();
    pl.ovr = ovr(&pl.attrs, pos_index("CMF"));
    (c, p)
}
/// The body of the newest mail with this title (a key or the text itself).
fn mail<'a>(c: &'a Career, titel: &str) -> &'a str { c.inbox.iter().find(|m| m.title == titel || m.title == crate::inhalt::t(titel)).map_or("", |m| m.body.as_str()) }

/// The weekly review of an injured week: the trained abilities stand still, the mental ones move a little at most.
#[test]
fn verletzte_wachsen_nicht_im_training() {
    let (mut c, p) = karriere();
    let fit = c.squad()[5];
    let (alt, name) = (c.world.players[p].clone(), c.world.players[p].name.clone());
    c.world.players[fit].attrs = alt.attrs.clone();
    (c.world.players[fit].age, c.world.players[fit].pos, c.world.players[fit].ovr, c.world.players[fit].pot, c.world.players[fit].youth, c.world.players[fit].inj) = (18, alt.pos.clone(), alt.ovr, 80.0, 0, 0);
    for q in [p, fit] { c.world.players[q].ent.an = true; }
    let stand = |c: &Career, q: usize| -> Vec<f32> { let pl = &c.world.players[q]; pl.attrs.iter().enumerate().map(|(i, a)| a + pl.ent.rest.get(i).copied().unwrap_or(0.0)).collect() };
    let vor = [stand(&c, p), stand(&c, fit)];
    for _ in 0..4 { c.world.players[p].inj = 16; c.entwicklung_woche(); c.trainingsbericht(); c.world.day += 7; }
    let plus = |v: &Vec<f32>, n: Vec<f32>, kopf: bool| (0..25).filter(|&i| (crate::entwicklung::GRUPPE[i] == 3) == kopf).map(|i| (n[i] - v[i]).max(0.0)).sum::<f32>();
    let (v, f) = (stand(&c, p), stand(&c, fit));
    eprintln!("4 weeks: injured {:.2} trained + {:.2} mental, fit {:.2} + {:.2}; strength injured {:+.2}", plus(&vor[0], v.clone(), false), plus(&vor[0], v.clone(), true), plus(&vor[1], f.clone(), false), plus(&vor[1], f.clone(), true), c.world.players[p].ovr - alt.ovr);
    assert!(plus(&vor[1], f, false) > 0.5, "a fit one grows");
    assert!(plus(&vor[0], v.clone(), false) < 1e-3, "no training growth");
    assert!((0.0..1.0).contains(&plus(&vor[0], v, true)), "mental");
    assert!(!mail(&c, "ui.tp.bericht.titel").contains(&name), "not among those who gained most");
    assert!(c.world.players[p].ent.verlauf.last().unwrap().gruende.iter().any(|g| g == "verletzt-"));
}
/// Kai's case: the new main position counts the same abilities with other weights; that is no development of the week.
#[test]
fn neue_hauptposition_ist_keine_wochenentwicklung() {
    for inj in [0, 20] {
        let (mut c, p) = karriere();
        let name = c.world.players[p].name.clone();
        c.entwicklung_woche();
        let vor = c.world.players[p].ovr;
        c.world.day += 7;
        c.world.players[p].ps.umschulung = Some(("DMF".into(), c.abs()));
        c.world.players[p].inj = inj;
        c.umschulung_tag();
        let brief = mail(&c, &crate::tf!("ui.personal.umschulung_fertig", name)).to_string();
        c.inbox.clear();
        c.entwicklung_woche();
        let pl = &c.world.players[p];
        let w = &pl.ent.verlauf;
        let n = w.len();
        eprintln!("injured {inj}: {brief:?} trend {:?} {vor:.1} -> {:.1} as {}, week {:+.1}, mail: {:?}", c.trend(p), pl.ovr, pl.pos, w[n - 1].ovr - w[n - 2].ovr, mail(&c, "ui.ent.woche.titel").lines().find(|l| l.contains(&name)));
        assert!((w[n - 1].ovr - w[n - 2].ovr).abs() < 1.5, "no jump in the history");
        if inj > 0 {
            assert_eq!((pl.pos.as_str(), pl.ps.umschulung.as_ref().unwrap().1), ("CMF", c.abs() + 1), "the retraining waits");
            assert!(!mail(&c, "ui.ent.woche.titel").contains(&name), "nothing to report about an injured one");
        } else {
            assert_eq!(pl.pos, "DMF");
            assert!(brief.contains("61") && (brief.contains("55") || brief.contains("56")), "the mail explains the new number: {brief}");
            assert!((pl.ovr - ovr(&pl.attrs, pos_index("DMF"))).abs() < 0.01 && pl.ovr > vor + 3.0, "the strength itself follows the position");
        }
    }
}
/// The other half of Kai's mail: a low form fades while he is out, and the weekly report booked its end as "+5 this week".
#[test]
fn abklingende_form_ist_keine_wochenentwicklung() {
    let (mut c, p) = karriere();
    let name = c.world.players[p].name.clone();
    let pl = &mut c.world.players[p];
    (pl.inj, pl.form, pl.morale, pl.fit) = (40, -2.0, 30.0, 55.0);
    pl.last = vec![5.4, 6.5];
    pl.ps.dyn_z = -1.0;
    let mut zeilen = vec![];
    for w in 0..5 {
        let pl = &c.world.players[p];
        let (basis, form) = (pl.ovr, crate::world::form_zuschlag(pl));
        c.inbox.clear();
        c.entwicklung_woche();
        // the lines of the change ("• name +5 …"); a word on his slump may stand there
        let z = mail(&c, "ui.ent.woche.titel").lines().find(|l| l.starts_with("• ") && l.contains(&name)).map(String::from);
        eprintln!("week {w}: base {basis:.1}, form {form:+.0}, {z:?}");
        zeilen.extend(z);
        for _ in 0..7 { c.world.recover_all(); c.world.day += 1; }
    }
    assert!(zeilen.is_empty(), "{zeilen:?}");
}
/// No talk about a place in the side while he is injured, from no source; fit again he may ask.
#[test]
fn verletzte_fordern_keinen_stammplatz() {
    let fragt = |inj: u16| {
        let (mut c, p) = karriere();
        let id = c.world.players[p].id;
        for q in c.squad() { if q != p { c.world.players[q].age = 27; } }
        c.xi.retain(|&x| x != p);
        for _ in 0..30 { c.world.players[p].inj = inj; c.gutgespraech_woche(); c.world.day += 7; }
        c.mensch.story_erzaehlt.iter().any(|x| x.0 == "gut_talent" && x.2 == id)
    };
    assert!(fragt(0), "fit he asks");
    assert!(!fragt(9), "injured he does not");
    let (mut c, p) = karriere();
    c.world.players[p].inj = 9;
    for t in crate::regeln::wert("drosselung", "verletzt.themen").as_array().unwrap() { assert!(!c.pool_starten(p, t.as_str().unwrap()), "{t}"); }
    // the matches he missed are no "not used"
    let q = c.squad().into_iter().find(|&q| q != p && c.world.players[q].inj == 0 && !c.xi.contains(&q)).unwrap();
    let vor = [p, q].map(|x| c.world.players[x].ps.einsatz.len());
    c.nach_spiel(&crate::world::MatchResult::default());
    assert_eq!([p, q].map(|x| c.world.players[x].ps.einsatz.len()), [vor[0], vor[1] + 1]);
}
/// The debut keeps its mail but gives no Skill Point; the other milestones still do.
#[test]
fn debuet_ohne_skillpunkt() {
    let (mut c, _) = karriere();
    c.spieler_meilensteine();
    let q = c.world.clubs[1].squad.remove(0);
    c.world.clubs[0].squad.push(q);
    { let pl = &mut c.world.players[q]; (pl.team, pl.apps) = (0, 0); pl.profil.laufbahn.clear(); pl.attrs = vec![60.0; 25]; }
    c.spieler_meilensteine();
    let (name, mails) = (c.world.players[q].name.clone(), c.inbox.len());
    c.world.players[q].apps = 1;
    c.spieler_meilensteine();
    let neu: Vec<&String> = c.inbox[..c.inbox.len() - mails].iter().map(|m| &m.title).collect();
    assert!(neu.len() == 1 && neu[0].contains(&name), "the debut mail and nothing about a point: {neu:?}");
    let konto = c.world.players[q].st.konto;
    c.world.noten_woche.push((q, 8.5, 3));
    c.spieler_meilensteine();
    assert_eq!((konto, c.world.players[q].st.konto), (0, 1), "a hat-trick still gives one");
}
