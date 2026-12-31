// The manager's pages, drawn into the content area right of the sidebar (layout after the original's screenshots).
use crate::date;
use crate::game::*;
use crate::ui::*;
use crate::world::*;
use macroquad::prelude::*;
use crate::ui::{draw_circle, draw_circle_lines};
use crate::ui::{is_key_pressed, is_mouse_button_down, is_mouse_button_pressed, is_mouse_button_released};

// Paket 5: the pages that were still missing (included into pages.rs, so they use its building blocks).
// Each page shows data that the career already holds; texts in plain German.

mod akademie;
mod transferuebersicht;
use transferuebersicht::transfer_uebersicht;
mod analyse;
mod awards;
mod aufgebot;
mod aufstellung;
mod common;
mod finanzen;
mod details;
mod entlassung;
mod foto;
mod fl27_steuerung;
mod fl27_werte;
mod kabine;
mod kader;
mod kaderplanung;
mod kalender;
mod kits;
mod live;
mod manager;
mod medizin;
mod nationalteams;
pub mod optionen;
mod overlays;
mod personal;
mod rfi;
mod rueckblick;
mod galerie;
mod posteingang;
mod praesidium;
mod presse;
mod privat;
mod scouting;
mod skilltree;
mod spielerkarte;
mod spielerprofil;
mod spielersuche;
mod stil;
mod sandbox;
mod spieltag;
mod stadionplan;
mod statistik;
pub mod tabellen;
mod trainer;
mod training;
mod transfermarkt;
mod verein;
mod vereinsseite;
mod verhandlungen;
mod vorbereitung;
mod welt;
mod zentrale;
mod zusagen;
mod vergleichswerte;
mod zustaendig;
use zustaendig::*;
pub use vergleichswerte::rechnung_zeichnen;
pub(crate) use vergleichswerte::{bekannte_rolle, rolle_mit_position, typ_text};
use akademie::*;
use analyse::*;
use awards::*;
use aufgebot::*;
use aufstellung::*;
use stil::*;
pub use common::*;
use finanzen::*;
pub use fl27_steuerung::*;
pub use fl27_werte::*;
use kabine::*;
use kader::*;
use kaderplanung::*;
use kalender::*;
use kits::*;
pub use live::*;
pub use tabellen::{liga_zonen, tabellen_zone, turnierbaum_bild, turnierbaum_bild_wuenschen, zone_farbe};
use manager::*;
use medizin::*;
use nationalteams::*;
pub use nationalteams::nt_nummer;
use optionen::*;
pub use overlays::*;
pub use personal::*;
use rueckblick::*;
use posteingang::*;
use praesidium::*;
pub use presse::*;
use privat::*;
use scouting::*;
use spielersuche::*;
use skilltree::*;
pub use spielerkarte::*;
pub use details::details_modal;
pub use entlassung::{entlassen_modal, entlassen_start};
pub use scouting::{scouts_pause_modal, scouts_pause_start};
pub use foto::*;
pub use spielerprofil::*;
pub use spieltag::*;
pub use statistik::*;
pub use tabellen::*;
use trainer::*;
use training::*;
pub use transfermarkt::*;
use verein::*;
pub use verhandlungen::*;
use vorbereitung::*;
use welt::*;
use zentrale::*;
use vergleichswerte::*;


// ================================================================ dispatch
pub fn draw_page(ui: &mut Ui, v: &mut View, c: &mut Career) {
    if c.fired && nur_mit_verein(v.page) { v.page = Page::Posteingang; }
    oben_setzen(v.page, c);
    // an open in-game picture lies over the page: the page gets no input
    let eingabe = crate::ingamebilder::gross_offen().then(|| ui.eingabe_sperren());
    crate::ui::flach_setzen(true);
    crate::gesamtwert::bild(|| seite_zeichnen(ui, v, c));
    crate::ui::flach_setzen(false);
    // a page that returned inside a scrolled panel leaves no clipping behind, nor its column
    crate::ui::clip_setzen(None);
    spalte_setzen(0.0);
    let _ = crate::ui::seite_setzen(None);
    let gross_klick = eingabe.is_some_and(|e| { ui.eingabe_freigeben(e); std::mem::take(&mut ui.clicked) });
    crate::ingamebilder::gross(ui, v, c, gross_klick);
}
fn seite_zeichnen(ui: &mut Ui, v: &mut View, c: &mut Career) {
    match v.page {
        Page::Posteingang => posteingang(ui, v, c),
        Page::Kalender => kalender(ui, v, c),
        Page::Kader => kader(ui, v, c),
        Page::Aufstellung => aufstellung(ui, v, c),
        Page::Kabine => kabine(ui, v, c),
        Page::Training => training(ui, v, c),
        Page::Medizin => medizin(ui, v, c),
        Page::Praesidium => praesidium(ui, v, c),
        Page::Finanzen => finanzen(ui, v, c),
        Page::Trainer => trainer(ui, v, c),
        Page::Transfermarkt => transfermarkt(ui, v, c),
        Page::TransferNews => transfer_uebersicht(ui, v, c),
        Page::Verhandlungen => verhandlungen(ui, v, c),
        Page::Scouting => scouting(ui, v, c),
        Page::Akademie => akademie(ui, v, c),
        Page::Tabellen => tabellen(ui, v, c),
        Page::Presse => presse(ui, v, c),
        Page::Spieltag => spieltag(ui, v, c),
        Page::Optionen => optionen(ui, v, c),
        Page::Ziele => ziele(ui, v, c),
        Page::Zusagen => zusagen::zusagen(ui, v, c),
        Page::Manager => manager_seite(ui, v, c),
        Page::TrainerBaum => trainerbaum(ui, v, c),
        Page::Stadion => stadionplan::stadion_seite(ui, v, c),
        Page::Personalmarkt => personalmarkt(ui, v, c),
        Page::Zustaendig => zustaendigkeiten(ui, v, c),
        Page::Geschichte => geschichte(ui, v, c),
        Page::Saisonrueckblick => rueckblick_seite(ui, v, c),
        Page::Galerie => galerie::galerie_seite(ui, v, c),
        Page::Tagebuch => tagebuch(ui, v, c),
        Page::Privat => privat_seite(ui, v, c),
        Page::Klima => klima_seite(ui, v, c),
        Page::Marken => marken(ui, v, c),
        Page::Kaderplanung => kaderplanung(ui, v, c),
        Page::Vergleich => vergleich(ui, v, c),
        Page::Vorbereitung => gegner_seite(ui, v, c),
        Page::Analyse => analyse_seite(ui, v, c),
        Page::Zeitung => zeitung(ui, v, c),
        Page::Fans => fans_seite(ui, v, c),
        Page::Ranglisten => ranglisten(ui, v, c),
        Page::Awards => awards_seite(ui, v, c),
        Page::TheBest => the_best_seite(ui, v, c),
        Page::LigaPreise => liga_preise_seite(ui, v, c),
        Page::Uefa => uefa_seite(ui, v, c),
        Page::Spielplan => spielplan(ui, v, c),
        Page::Vereinsstatistik => vereinsstatistik(ui, v, c),
        Page::Kadermeldung => meldung_seite(ui, v, c),
        Page::Nationalteams => nationalteams_seite(ui, v, c),
        Page::U21Teams => u21_seite(ui, v, c),
        Page::NtWettbewerbe => nt_wettbewerbe(ui, v, c, false),
        Page::U21Wettbewerbe => nt_wettbewerbe(ui, v, c, true),
        Page::Vereine => vereine(ui, v, c),
        Page::Vereinswelt => vereinswelt(ui, v, c),
        Page::Portal => portal(ui, v, c),
        Page::Handbuch => handbuch(ui, v, c),
        Page::Regeln => regeln_seite(ui, v, c),
        Page::Profi => profi(ui, v, c),
        Page::Spielerprofil => spielerprofil(ui, v, c),
        Page::Zentrale => zentrale(ui, v, c),
        Page::Kooperationen => kooperationen(ui, v, c),
        Page::ZweiteMannschaft => zweite_mannschaft_tab(ui, v, c),
        Page::Jugendnetz => jugendnetz(ui, v, c),
        Page::Merkliste => merkliste(ui, v, c),
        Page::Trainerteam => trainerteam(ui, v, c),
        Page::Spiele => eigener_spielplan(ui, v, c),
        Page::Bilanz => bilanz_seite(ui, v, c),
        Page::Kits => kits_seite(ui, v, c),
    }
}

include!("../seiten_farm.rs");
include!("../postkarten.rs");

#[cfg(test)]
mod scroll_t {
    /// 30.11.: matchdays from the fixtures: every club once a round, a moved match does not tear its round apart.
    #[test]
    fn spieltage_je_verein_einmal() {
        let c = crate::game::Career::new(crate::world::testwelt(2), 0, "Test"); // roh
        let lg = &c.world.leagues[c.league()];
        let r = super::spieltage(&lg.fixtures);
        assert_eq!(r.iter().map(|x| x.len()).sum::<usize>(), lg.fixtures.len());
        for x in &r { let mut t: Vec<usize> = x.iter().flat_map(|f| [f.h, f.a]).collect(); let n = t.len(); t.sort(); t.dedup(); assert_eq!(t.len(), n); }
        assert!(super::wettbewerb_look(&c, "ENGLAND_D1_LEAGUE", 9, "England").seite.is_some()); // roh
        // every competition has its own page; its rows and the own club's row can be told apart and read
        let mut alle: Vec<(String, u8, String)> = c.world.leagues.iter().map(|l| (l.key.clone(), 9, l.land.clone())).collect();
        alle.extend(c.world.cups.iter().map(|k| (k.key.clone(), k.kind, k.country.clone())));
        for a in ["liga", "pokal", "land"] { for k in crate::regeln::wert("wettbewerbslook", a).as_object().unwrap().keys() { alle.push(if a == "liga" { (k.clone(), 9, String::new()) } else { (String::new(), if a == "pokal" { 0 } else { 9 }, k.clone()) }); } } // roh
        for (key, kind, land) in alle {
            let s = super::wettbewerb_look(&c, &key, kind, &land).seite.unwrap();
            for z in s.zeilen { let d = (s.eigen.r - z.r).abs() + (s.eigen.g - z.g).abs() + (s.eigen.b - z.b).abs(); assert!(d > 0.3, "{key} {kind} {land}: own row {d}"); } // by colour, not only brightness
            for z in [s.zeilen[0], s.zeilen[1], s.eigen] { assert!(crate::ui::kontrast(crate::ui::on(z), z) >= 4.0, "{key} {kind} {land}: text"); }
        }
        for cup in &c.world.cups { assert_eq!(super::tabellen::pokal_runden(cup, 0).iter().map(|r| r.1.len()).sum::<usize>(), cup.spiele().count()); }
    }
    /// Fabian 23.12.: the Coppa's preliminary round (four ties, 36 clubs still to come) was named the quarter-finals. Over
    /// a season a round is named by its size only when nobody comes in after it, the same on every day and afterwards.
    #[test]
    fn rundennamen_der_pokale() {
        rundennamen(crate::world::testwelt(2), false);
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        let p = crate::fl27::sider().join("livecpk/_FL26-27-Def/common/etc/pesdb");
        if crate::fl27::echte_welt(&p) { rundennamen(crate::world::World::from_pesdb(&p, 5).unwrap(), true); }
    }
    /// `echt`: the real FL world (the test world has no English tiers 3 and 4, its League Cup ends in the first round).
    fn rundennamen(mut w: crate::world::World, echt: bool) {
        let kos = [(8, "wb.runde.achtelfinale"), (4, "wb.runde.viertelfinale"), (2, "wb.runde.halbfinale"), (1, "wb.runde.finale")]; // roh
        let paare = |c: &crate::cups::Cup, st: u8| c.fx.iter().filter(|x| x.stage == st && x.leg <= 1).count();
        let mut namen: std::collections::BTreeMap<(usize, u8), String> = Default::default();
        for day in 0..crate::date::SEASON_DAYS {
            w.day = day;
            w.cup_day(day, usize::MAX);
            for (ci, c) in w.cups.iter().enumerate().filter(|(_, c)| c.kind == 0 && c.stage >= 20) {
                for st in c.fx.iter().map(|x| x.stage).filter(|s| *s >= 20).collect::<std::collections::BTreeSet<u8>>() {
                    let n = crate::cups::runden_name(c, st, paare(c, st));
                    let alt = namen.entry((ci, st)).or_insert_with(|| n.clone());
                    assert_eq!(*alt, n, "{} stage {st}, day {day}: the name changed", c.name);
                }
                if let Some((stages, i)) = super::tabellen::baum_start(c) { assert!(!c.kommen_noch(stages[i]), "{}: bracket from an early round", c.name); }
            }
        }
        let mut gesehen = vec![];
        for (ci, c) in w.cups.iter().enumerate().filter(|(_, c)| c.kind == 0 && c.lauf.is_some() && !c.country.is_empty()) {
            assert!(c.winner.is_some(), "{}", c.name);
            let l = c.lauf.as_ref().unwrap();
            let r: Vec<(usize, String)> = namen.iter().filter(|(k, _)| k.0 == ci).map(|(k, n)| (paare(c, k.1), n.clone())).collect();
            println!("{} {} {echt}: {r:?}", c.country, c.name);
            // the last rounds by their size, each name once; everything before is a numbered round
            let ende = r.len() - r.iter().rev().zip([1, 2, 4, 8]).take_while(|(x, n)| x.0 == *n).count();
            for (i, (p, n)) in r.iter().enumerate() {
                if i >= ende { assert_eq!(*n, crate::inhalt::t(kos.iter().find(|k| k.0 == *p).unwrap().1), "{}", c.name); }
                // Greece: play-offs behind the league phase; Russia's two paths have names of their own
                else if l.runden.iter().any(|r| r.gruppen > 0) && n == "Play-offs" || l.runden.iter().any(|r| !r.feld.is_empty()) {} // roh
                else { assert_eq!(*n, crate::tf!("wb.runde.nummer", i + 1), "{} round {i}", c.name); }
            }
            gesehen.push((c.country.clone(), l.ligapokal, r));
        }
        // the sponsors' "cup quarter-final reached": the Coppa's eight clubs of the preliminary round only if they got there
        let coppa = w.cups.iter().find(|c| c.country == "Italien" && c.lauf.as_ref().is_some_and(|l| l.zugang.len() > 2)).unwrap(); // roh
        let in_runde = |n: usize| -> std::collections::BTreeSet<usize> { let st = coppa.fx.iter().map(|x| x.stage).filter(|&st| paare(coppa, st) == n && !coppa.kommen_noch(st)).min().unwrap(); coppa.fx.iter().filter(|x| x.stage == st).flat_map(|x| [x.f.h, x.f.a]).collect() };
        assert_eq!(coppa.teams.iter().copied().filter(|&t| coppa.viertelfinale_erreicht(t)).collect::<std::collections::BTreeSet<_>>(), in_runde(4), "bonus for the eight quarter-finalists only");
        let pokal = |land: &str, liga: bool| &gesehen.iter().find(|g| g.0 == land && g.1 == liga).unwrap_or_else(|| panic!("{land}")).2;
        assert_eq!(pokal("Italien", false)[0], (4, crate::tf!("wb.runde.nummer", 1)), "the Coppa's preliminary round"); // roh
        for (land, liga) in [("Italien", false), ("Deutschland", false), ("England", false), ("England", true)] { // roh
            if liga && !echt { continue; }
            for k in &kos[1..] { assert_eq!(pokal(land, liga).iter().filter(|x| x.1 == crate::inhalt::t(k.1)).count(), 1, "{land} {liga}: {}", k.1); }
        }
    }
    /// Kai 22.12.: the match list crashed on a played cup tie against an amateur club (Bayeux in the Coupe de France).
    /// Every cup of the world: each played tie of a club against an amateur club opens with a report made up for the
    /// club alone, in a running career and in a loaded save.
    #[test]
    fn pokalspiel_gegen_amateure_oeffnet() {
        let mut c = crate::game::Career::new(crate::world::testwelt(5), 0, "Test"); // roh
        for d in 0..200 { c.world.day = d; c.world.cup_day(d, usize::MAX); }
        let c: crate::game::Career = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        let w = &c.world;
        let mut laender = std::collections::BTreeSet::new();
        for (ci, cup) in w.cups.iter().enumerate() {
            for x in cup.fx.iter().filter(|x| x.f.hg >= 0 && w.ist_amateur(x.f.h) != w.ist_amateur(x.f.a)) {
                let (k, seite, tore) = if w.ist_amateur(x.f.h) { (x.f.a, 1, x.f.ag) } else { (x.f.h, 0, x.f.hg) };
                assert!(super::spiele_des_vereins(&c, k).iter().any(|y| y.wo == crate::game::Wo::Pokal(ci) && y.f.day == x.f.day), "the tie is in the club's list");
                let b = w.bericht_simulieren(w.season, x.f.day, x.f.h, x.f.a, x.f.hg as u8, x.f.ag as u8);
                assert!(b.ev.iter().all(|e| e.side == seite && w.players[e.pid].team == k as i32), "{}: no players of the amateur club", cup.name);
                assert_eq!(b.ev.iter().filter(|e| e.kind == 0).count(), tore as usize, "{}: our scorers", cup.name);
                assert_eq!(b.noten.len(), 11, "{}: our grades", cup.name);
                laender.insert(cup.country.clone());
            }
        }
        assert!(laender.contains("Frankreich") && laender.len() > 3, "{laender:?}"); // roh
    }
    /// Fabian 01.12.: ten entries, at most five tabs each, every page in exactly one place.
    #[test]
    fn menue_jede_seite_einmal() {
        let mut gesehen = vec![];
        for (name, hs) in super::MENU.iter().chain([&super::EINSTELLUNGEN]) {
            assert!(!crate::inhalt::t(name).is_empty() && hs.len() <= 5, "{name}");
            for h in hs.iter() { assert!(!crate::inhalt::t(h.0).is_empty(), "{}", h.0); for (p, l) in h.1 { assert!(!crate::inhalt::t(l).is_empty() && !gesehen.contains(p), "{l}"); gesehen.push(*p); } }
        }
        assert_eq!(gesehen.len(), 65);
    }
    /// Fabian 24.11.: the competition colours of the theme: Premier League purple, Europa League orange, FA Cup red,
    /// Champions League navy, Bundesliga red.
    #[test]
    fn thema_farben_je_wettbewerb() {
        let c = crate::game::Career::new(crate::world::testwelt(2), 0, "Test");
        let farbe = |key: &str, kind: u8, land: &str| super::thema_farben(&super::wettbewerb_look(&c, key, kind, land)).0;
        assert_eq!(farbe("ENGLAND_D1_LEAGUE", 9, "England"), 0x37003c); // roh
        assert_eq!(farbe("", 2, ""), 0xf26522);
        assert_eq!(farbe("x", 0, "England"), 0xc8102e); // roh
        assert_eq!(farbe("", 1, ""), 0x0b1b4d);
        assert_eq!(farbe("GERMANY_D1_LEAGUE", 9, "Deutschland"), 0xd20515); // roh
    }

    /// Octoh 23.12.: every big cup has its own colour, found by its role (not its name), and reads in every theme.
    #[test]
    fn pokalfarben_je_wettbewerb_lesbar() {
        use macroquad::prelude::Color;
        use crate::ui::{kontrast, on, Theme};
        let mut c = crate::game::Career::new(crate::world::testwelt(2), 0, "Test"); // roh
        let mut cup = |kind: u8, key: &str, land: &str, liga: bool, trophy: bool| {
            let lauf = (liga || trophy).then(|| Box::new(crate::pokalregeln::Lauf { ligapokal: liga, trophy, ..Default::default() }));
            c.world.cups.push(crate::cups::Cup { name: "x".into(), key: key.into(), kind, country: land.into(), teams: vec![], fx: vec![], stage: 34, alive: vec![], winner: None, days: vec![], lauf });
            crate::game::Wo::Pokal(c.world.cups.len() - 1)
        };
        let mut alle = vec![cup(1, "a", "", false, false), cup(2, "a", "", false, false), cup(3, "a", "", false, false), cup(0, "", "", false, false), cup(0, "a", "England", true, false), cup(0, "a", "England", false, true)]; // roh
        for l in ["England", "Deutschland", "Italien", "Spanien", "Frankreich", "Niederlande", "Portugal", "Schottland"] { alle.push(cup(0, "a", l, false, false)); } // roh
        for k in crate::cups::KONTINENTAL { alle.push(cup(0, k.1, "", false, false)); }
        let ligapokal_ohne_eintrag = cup(0, "a", "Frankreich", true, false); // roh
        let farbe = |wo| { let l = super::wo_look(&c, wo); (super::thema_farben(&l).0, l.akzent) };
        assert!(farbe(ligapokal_ohne_eintrag) == farbe(alle[10]), "without an own entry: the country's");
        for (i, &a) in alle.iter().enumerate() { for &b in &alle[..i] { assert!(farbe(a) != farbe(b), "{i}: colours of its own"); } }
        let mix = |a: Color, b: Color, t: f32| Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, 1.0);
        let mut schlecht = vec![];
        for thema in 0..super::common::THEMEN.len() { for (i, &wo) in alle.iter().enumerate() {
            Theme::set(thema, 0x1e6bff, 0x38bdf8);
            let mut lk = super::wo_look(&c, wo);
            let s = lk.seite.clone().unwrap();
            lk.akzent_lesbar = crate::ui::lesbar(lk.akzent, s.farben[1], 4.5);
            super::look_an(&lk);
            let mut p = |was: &str, text: Color, grund: Color| { let k = kontrast(mix(grund, text, text.a), grund); if k < 4.5 { schlecht.push(format!("{thema} {i} {was}: {k:.2}")); } };
            p("accent text", lk.akzent_lesbar, s.farben[1]);
            p("chosen tab", on(lk.akzent_lesbar), lk.akzent_lesbar);
            p("text", Theme::text(), s.farben[1]);
            p("text2", Theme::text2(), s.farben[1]);
            for z in [s.zeilen[0], s.zeilen[1], s.eigen] { p("row", on(z), z); }
            // the banner: the name at its left, the status line up to about two thirds
            p("name", if s.schraeg { on(s.verlauf[0]) } else { lk.text }, s.verlauf[0]);
            p("status", lk.text, if s.schraeg { s.verlauf[1] } else { mix(s.verlauf[0], s.verlauf[1], 0.7) });
            crate::ui::seite_setzen(None);
        } }
        assert!(schlecht.is_empty(), "{schlecht:#?}");
    }

    /// thema.txt: every theme comes back as saved; files from before OLED, empty or unknown ones still load.
    #[test]
    fn thema_bleibt_gespeichert() {
        for (i, n) in super::common::THEMEN.iter().enumerate() { assert_eq!(super::common::thema_aus(n), i); }
        for (s, i) in [("", 0), ("unbekannt", 0), ("flutlicht\n", 1), ("oled\n", 2)] { assert_eq!(super::common::thema_aus(s), i, "{s}"); } // roh
    }

    /// A squad of 40 in the portrait grid (4 a row, 3 rows fit) and a bench of 12 (8 fit): scrolling shows every one.
    #[test]
    fn nach_dem_scrollen_sind_alle_zu_sehen() {
        for (total, vis) in [(10usize, 3usize), (12, 8), (40, 12), (5, 9), (0, 4)] {
            let mut gesehen = vec![false; total];
            for s in 0..=total { for i in super::fenster(total, vis, s) { gesehen[i] = true; } }
            assert!(gesehen.iter().all(|&g| g), "{total} Einträge, {vis} sichtbar");
            assert!(super::fenster(total, vis, 999).end == total, "ganz unten ist der letzte Eintrag");
        }
    }
}
