// CalcioM (Rust): a football manager on a Football Life world database.
/// An identifier in the code (compared, stored, looked up), never shown and never translated.
pub const fn id(s: &'static str) -> &'static str { s }
mod update;
mod beobachten;
mod supporter;
mod atmosphaere;
mod ausserhalb;
mod eingespielt;
mod exverein;
mod leistung;
mod bericht;
mod bewerbung;
mod redaktion;
mod drama;
mod sandbox;
mod schalter;
mod schliessen;
mod wechselwunsch;
mod wechselmarkt;
mod pakete;
mod rfi;
mod marke;
mod netzbilder;
mod sofifa;
mod spielerwerte;
mod kalibrieren;
mod zufall_ereignis;
mod zentrum;
mod gutgespraech;
mod gedaechtnis;
mod wiederholung;
#[cfg(test)]
mod sprachtest;
mod cups;
mod farm;
mod inhalt;
mod ligaregeln;
mod pokalregeln;
mod entwicklung;
mod wertung;
mod gesamtwert;
mod cpk;
mod live;
mod livespiel;
mod pool;
mod verletzungen;
mod verletzungssuche;
mod vereinsfuehrung;
mod vereinsprofil;
mod sportdirektor;
mod taktik9;
mod spieltiefe;
mod gegnerplan;
mod transferki;
mod transferliste;
mod tauschangebot;
mod spielgefuehl;
mod klauseln;
mod ehrungen;
mod preise;
mod privat;
mod meldung;
mod sammeln;
mod sperren;
mod vorbereitung;
mod touren;
mod angebote;
mod trainerbank;
mod ruhestand;
mod realdaten;
mod meilensteine;
#[cfg(test)]
mod identitaet_messen;
#[cfg(test)]
mod verhalten_messen;
mod verhalten;
mod spieler_dna;
mod kimarkt;
mod kivorab;
mod kabinenlage;
mod kaderliste;
mod kaderplan;
mod hinweise;
mod kaderschutz;
mod wetter;
mod weltgeschehen;
mod berater;
mod altimport;
mod mlimport;
mod livestart;
mod challenge;
mod taktikprobe;
mod nationen;
mod geo;
mod date;
mod fl27;
mod fl27werte;
mod fl27taktik;
mod taktiklesen;
mod livetest;
mod ansprache;
mod gegnerelf;
mod lesart;
mod livetaktik;
mod trikots;
mod tv;
mod tvkarten;
mod tvlook;
mod standbild;
mod ingamebilder;
mod herausragend;
mod laufarbeit;
mod laufbahn;
mod eingewoehnung;
mod rivalitaet;
mod spielvorbereitung;
mod rekordjagd;
mod behandlung;
mod schiri;
mod sdeinwand;
mod game;
mod mensch;
mod regeln;
mod rest3;
mod taktik;
mod abwerbung;
mod akademie;
mod ki;
mod kidenkt;
mod storys;
mod personal;
mod vorgang;
mod medien;
mod wirtschaft;
mod stadionbetrieb;
mod wirtschaftsvorgaenge;
mod belastung;
mod arbeitserlaubnis;
mod belastungsplan;
mod ausdauer;
mod medizin;
mod haltung;
mod stableben;
mod merkliste;
mod zustaendig;
mod suchprofil;
mod termine;
mod wechseltermin;
mod praemien;
mod ffp;
mod sondierung;
mod jobverhandlung;
mod prematch;
mod spielweg;
mod vertragsanfrage;
mod geschichten;
mod kredit;
mod mitglieder;
mod musik;
mod hymnen;
mod krise;
mod trainingsplan;
mod jugend;
mod nachwuchs;
mod gesichter;
mod figur;
mod passfoto;
mod eigenfoto;
mod fotoordner;
mod spielerdetails;
mod entlassung;
mod kifoto;
mod spielerfotos;
mod scoutbericht;
mod standards;
mod statistik;
mod szene;
mod offen;
mod auftraege;
mod nationalteams;
mod natquali;
mod natturnier;
mod livepatch;
mod ovrspielplan;
mod spielertypen;
mod teamprofil;
mod praesidium;
mod handy;
mod kitstudio;
mod taktikwirkung;
mod turniere;
mod kontinental;
mod neubau;
mod stadion;
mod prognose;
mod umfeld;
mod trainerprofil;
mod skilltree;
mod vereinsbudget;
mod vereinsgeld;
mod scouting;
mod transfer;
mod verhandlung;
mod amtisch;
mod handel;
mod pages;
mod pesdb;
mod schriften;
mod ui;
mod controller;
mod world;
#[cfg(test)]
mod qa_tests;
#[cfg(test)]
mod verletzt_tests;
mod kaufsperre;
#[cfg(test)]
mod tempo;
mod nachtragen;
mod platzhalter;
mod spielername;
mod zusagen;
mod saisonjuli;
mod saisonrueckblick;

use game::Career;
use macroquad::prelude::*;
use crate::ui::{draw_circle, is_key_pressed, is_mouse_button_down, is_mouse_button_pressed};
use pages::*;
use ui::*;
use world::World;

const WORLD_JSON: &str = include_str!("../assets/world.json");

/// Guide §4 Bereichsfarben for the card heads of each page.
fn area_color(p: Page) -> u32 {
    match p {
        Page::Training => 0x3ecf8e, Page::Finanzen => 0xf5b942, Page::Presse | Page::Posteingang => 0x38bdf8, Page::Akademie => 0x2dd4bf,
        Page::Medizin => 0xf472b6, Page::Transfermarkt | Page::TransferNews | Page::Verhandlungen | Page::Scouting => 0xfb923c,
        Page::Kabine => 0xa78bfa, Page::Praesidium | Page::Trainer | Page::Optionen => 0x94a3b8, _ => 0x38bdf8,
    }
}

/// The search in the head line is shrunk to its icon (kopf decides, top_bar draws).
static KOPF_ENG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// A five-pointed star (the bookmark).
fn stern(x: f32, y: f32, r: f32, c: Color) {
    let p = |i: i32| { let w = (i as f32 / 10.0 - 0.25) * std::f32::consts::TAU; let r = if i % 2 == 0 { r } else { r * 0.45 }; vec2(x + w.cos() * r, y + w.sin() * r) };
    for i in 0..10 { draw_triangle(vec2(x, y), p(i), p(i + 1), c); }
}
/// The icons of the menu bar, drawn in a 24-unit box round (x, y) (the fonts have none): house, person, board, dumbbell,
/// arrows, sprout, stadium, cup, globe, coach, then settings (10) and match day (11).
fn menue_zeichen(g: usize, x: f32, y: f32, c: Color) {
    let d = 1.8;
    let zug = |p: &[(f32, f32)]| { for w in p.windows(2) { draw_line(x + w[0].0, y + w[0].1, x + w[1].0, y + w[1].1, d, c); } for q in p { draw_circle(x + q.0, y + q.1, d / 2.0, c); } };
    let k = |a: f32, b: f32, r: f32| crate::ui::ring(x + a, y + b, r + d / 2.0, d, 1.0, c);
    let q = |a: f32, b: f32, w: f32, h: f32| crate::ui::rrect_rand(x + a, y + b, w, h, 2.5, d, c);
    // part of a round line, from and to in turns (0 right, 0.25 down)
    let bogen = |a: f32, b: f32, r: f32, von: f32, bis: f32| zug(&(0..=10).map(|i| { let w = (von + (bis - von) * i as f32 / 10.0) * std::f32::consts::TAU; (a + r * w.cos(), b + r * w.sin()) }).collect::<Vec<_>>());
    match g {
        0 => { zug(&[(-9.0, -1.0), (0.0, -9.0), (9.0, -1.0)]); zug(&[(-7.0, -2.5), (-7.0, 9.0), (7.0, 9.0), (7.0, -2.5)]); zug(&[(-2.5, 9.0), (-2.5, 2.5), (2.5, 2.5), (2.5, 9.0)]); }
        1 => { k(0.0, -4.5, 4.0); bogen(0.0, 10.0, 7.5, 0.5, 1.0); }
        2 => { q(-10.0, -8.0, 20.0, 16.0); zug(&[(0.0, -7.0), (0.0, -3.0)]); zug(&[(0.0, 3.0), (0.0, 7.0)]); k(0.0, 0.0, 3.0); }
        3 => { zug(&[(-5.0, 0.0), (5.0, 0.0)]); for s in [-1.0, 1.0] { zug(&[(s * 6.0, -6.5), (s * 6.0, 6.5)]); zug(&[(s * 10.0, -3.5), (s * 10.0, 3.5)]); } }
        4 => { zug(&[(-9.0, -4.0), (8.0, -4.0)]); zug(&[(4.0, -8.5), (8.5, -4.0)]); zug(&[(9.0, 5.0), (-8.0, 5.0)]); zug(&[(-4.0, 9.5), (-8.5, 5.0)]); }
        5 => { zug(&[(0.0, 9.5), (0.0, -1.0)]); bogen(-8.0, -1.0, 8.0, 0.75, 1.0); zug(&[(-8.0, -9.0), (-8.0, -5.0)]); bogen(0.0, -9.0, 8.0, 0.25, 0.5); bogen(8.5, 4.0, 8.5, 0.5, 0.75); zug(&[(8.5, -4.5), (8.5, -2.0)]); bogen(0.0, -2.0, 8.5, 0.0, 0.25); }
        6 => { zug(&[(-9.5, -3.5), (0.0, -9.0), (9.5, -3.5), (-9.5, -3.5)]); for a in [-6.5, -2.2, 2.2, 6.5] { zug(&[(a, -1.0), (a, 5.5)]); } zug(&[(-9.5, 8.5), (9.5, 8.5)]); }
        7 => { zug(&[(-5.0, -9.0), (5.0, -9.0), (5.0, -3.0)]); zug(&[(-5.0, -9.0), (-5.0, -3.0)]); bogen(0.0, -3.0, 5.0, 0.0, 0.5); zug(&[(0.0, 2.0), (0.0, 8.0)]); zug(&[(-4.5, 9.0), (4.5, 9.0)]); bogen(-5.5, -4.5, 4.0, 0.25, 0.62); bogen(5.5, -4.5, 4.0, -0.12, 0.25); }
        8 => { k(0.0, 0.0, 9.0); zug(&[(-9.0, 0.0), (9.0, 0.0)]); let l: Vec<(f32, f32)> = (0..=24).map(|i| { let w = i as f32 / 24.0 * std::f32::consts::TAU; (4.0 * w.cos(), 9.0 * w.sin()) }).collect(); zug(&l); }
        9 => { k(0.0, -5.5, 3.6); bogen(0.0, 9.5, 8.0, 0.5, 1.0); zug(&[(-2.2, 2.5), (0.0, 5.0), (2.2, 2.5)]); zug(&[(0.0, 5.0), (0.0, 9.5)]); }
        10 => { zug(&[(-9.0, -5.0), (0.5, -5.0)]); k(3.5, -5.0, 2.6); zug(&[(6.5, -5.0), (9.0, -5.0)]); zug(&[(-9.0, 5.0), (-6.5, 5.0)]); k(-3.5, 5.0, 2.6); zug(&[(-0.5, 5.0), (9.0, 5.0)]); }
        _ => { k(0.0, 0.0, 9.5); let e: Vec<(f32, f32)> = (0..=5).map(|i| { let w = (i as f32 / 5.0 - 0.25) * std::f32::consts::TAU; (4.2 * w.cos(), 4.2 * w.sin()) }).collect(); zug(&e); }
    }
}

/// Stage banner: Überzeile, title and the one question the page answers (guide §1.3, §7).
fn stage_text(v: &View) -> (&'static str, &'static str, &'static str) {
    match v.page {
        Page::Posteingang => (crate::inhalt::t("gm.in.kicker"), crate::inhalt::t("zentrale.k.posteingang"), crate::inhalt::t("ui.main.dein_assistent_hat_die_post")),
        Page::Kalender => (crate::inhalt::t("gm.in.kicker"), crate::inhalt::t("gl.kopf.ergebnisse.alle"), crate::inhalt::t("ui.main.was_steht_wann_an")),
        Page::Kader => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("zentrale.k.kader"), crate::inhalt::t("ui.main.wer_spielt_wer_wartet_wer")),
        Page::Aufstellung => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("aktion.aufstellung"), crate::inhalt::t("ui.main.wer_laeuft_auf_und_wie")),
        Page::Kabine => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("vg.pg.dim.kabine"), crate::inhalt::t("kabine.neu.unter")),
        Page::Training => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("status.training"), crate::inhalt::t("ui.main.woran_arbeiten_wir_diese_woche")),
        Page::Medizin => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("kachel.medizin"), crate::inhalt::t("ui.main.wer_fehlt_wer_ist_angeschlagen")),
        Page::Praesidium => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("ui.main.praesidium"), crate::inhalt::t("ui.main.was_erwartet_der_vorstand")),
        Page::Finanzen => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("bereich.finanzen"), crate::inhalt::t("ui.main.wie_steht_der_verein_da")),
        Page::Trainer => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("aktion.trainerprofil"), crate::inhalt::t("ui.main.wie_laeuft_deine_laufbahn")),
        Page::Transfermarkt => (crate::inhalt::t("nav.gruppe.markt"), crate::inhalt::t("bereich.transfers"), crate::inhalt::t("ui.main.wen_suchen_wir")),
        Page::Verhandlungen => (crate::inhalt::t("nav.gruppe.markt"), crate::inhalt::t("ux.abschnitt.verhandlungen"), crate::inhalt::t("ui.main.bekommen_wir_ihn")),
        Page::TransferNews => (crate::inhalt::t("nav.gruppe.markt"), crate::inhalt::t("ui.tn.seite"), crate::inhalt::t("ui.main.wen_suchen_wir")),
        Page::Scouting => (crate::inhalt::t("nav.gruppe.markt"), crate::inhalt::t("profil.teil.8"), crate::inhalt::t("ui.main.wen_suchen_wir")),
        Page::Akademie => (crate::inhalt::t("profil.jugend"), crate::inhalt::t("aka.gruppe.akademie"), crate::inhalt::t("ui.main.wer_ist_das_naechste_talent")),
        Page::Tabellen => (crate::inhalt::t("ticker.kat.welt"), crate::inhalt::t("zentrale.wettbewerbe"), crate::inhalt::t("ui.main.was_passiert_in_europa")),
        Page::Presse => (crate::inhalt::t("ui.pages.medien"), crate::inhalt::t("feed.art.journalist"), crate::inhalt::t("ui.main.was_schreibt_die_presse")),
        Page::Spieltag => if v.mv.as_ref().map(|m| m.phase == 2).unwrap_or(false) { (crate::inhalt::t("bereich.spieltag"), crate::inhalt::t("bericht.titel"), crate::inhalt::t("ui.main.so_lief_das_spiel")) } else { (crate::inhalt::t("bereich.spieltag"), crate::inhalt::t("gl.anpfiff"), crate::inhalt::t("ui.main.mach_deine_elf_bereit")) },
        Page::Optionen => (crate::inhalt::t("menu.bereich.system"), crate::inhalt::t("bereich.system"), crate::inhalt::t("ui.main.wie_soll_pes_m_aussehen")),
        Page::Zusagen => (crate::inhalt::t("ui.menu.buero"), crate::inhalt::t("ui.zusagen.seite"), crate::inhalt::t("ui.zusagen.unter")),
        Page::Ziele => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("aktion.ziele"), crate::inhalt::t("ui.main.was_will_der_verein_erreichen")),
        Page::Manager => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("gm.mg.hero"), crate::inhalt::t("ui.main.wie_geht_es_dir")),
        Page::TrainerBaum => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("ui.mst.seite"), crate::inhalt::t("ui.mst.unter")),
        Page::Stadion => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("menu.stadion_und_anlagen.titel"), crate::inhalt::t("ui.main.wo_bauen_wir_aus")),
        Page::Personalmarkt => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("ui.main.personalmarkt"), crate::inhalt::t("ui.main.bewerber_und_freie_leute_trainer")),
        Page::Geschichte => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("menu.vereinsgeschichte.titel"), crate::inhalt::t("ui.main.was_haben_wir_erreicht")),
        Page::Saisonrueckblick => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("ui.rb.seite"), crate::inhalt::t("ui.rb.unter")),
        Page::Galerie => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("ui.galerie.seite"), crate::inhalt::t("ui.galerie.unter")),
        Page::Tagebuch => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("gm.tb.hero"), crate::inhalt::t("ui.main.was_ist_warum_passiert")),
        Page::Kadermeldung => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("ui.meldung.seite"), crate::inhalt::t("ui.meldung.unter")),
        Page::Spielplan => (crate::inhalt::t("ticker.kat.welt"), crate::inhalt::t("ui.spielplan.seite"), crate::inhalt::t("ui.spielplan.unter")),
        Page::Vereinsstatistik => (crate::inhalt::t("ticker.kat.welt"), crate::inhalt::t("ui.vstat.seite"), crate::inhalt::t("ui.vstat.unter")),
        Page::Uefa => (crate::inhalt::t("ticker.kat.welt"), crate::inhalt::t("ui.uefa.seite"), crate::inhalt::t("ui.uefa.unter")),
        Page::Privat => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("ui.privat.seite"), crate::inhalt::t("ui.privat.unter")),
        Page::Klima => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("ui.main.vereinsklima"), crate::inhalt::t("ui.main.wie_ist_die_stimmung_rund")),
        Page::Marken => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("ui.main.marken_und_sponsoren"), crate::inhalt::t("ui.main.wer_zahlt_fuer_unseren_namen")),
        Page::Kaderplanung => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("aktion.kaderplanung"), crate::inhalt::t("ui.main.was_braucht_der_kader")),
        Page::Vergleich => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("menu.spielervergleich.titel"), crate::inhalt::t("ui.main.wer_ist_besser")),
        Page::Vorbereitung => (crate::inhalt::t("bereich.spieltag"), crate::inhalt::t("gl.vorb.kicker"), crate::inhalt::t("ui.main.wie_gehen_wir_das_naechste")),
        Page::Analyse => (crate::inhalt::t("bereich.spieltag"), crate::inhalt::t("menu.analyse.titel"), crate::inhalt::t("ui.main.was_lief_im_letzten_spiel")),
        Page::Zeitung => (crate::inhalt::t("ui.pages.medien"), crate::inhalt::t("md.pool.typ.zeitung"), crate::inhalt::t("ui.main.was_steht_in_der_zeitung")),
        Page::Fans => (crate::inhalt::t("ui.pages.medien"), crate::inhalt::t("menu.fans_und_stimmung.titel"), crate::inhalt::t("ui.main.was_denken_die_fans")),
        Page::Ranglisten => (crate::inhalt::t("ticker.kat.welt"), crate::inhalt::t("ux.abschnitt.rankings"), crate::inhalt::t("ui.main.wer_ist_der_beste")),
        Page::Awards => (crate::inhalt::t("ui.award.seite"), crate::inhalt::t("ui.preis.ballon_seite"), crate::inhalt::t("ui.award.unter")),
        Page::TheBest => (crate::inhalt::t("ui.award.seite"), crate::inhalt::t("ui.preis.best_seite"), crate::inhalt::t("ui.preis.best_unter")),
        Page::LigaPreise => (crate::inhalt::t("ticker.kat.welt"), crate::inhalt::t("ui.preis.liga_seite"), crate::inhalt::t("ui.preis.liga_unter")),
        Page::Nationalteams => (crate::inhalt::t("ui.pages.national"), crate::inhalt::t("ui.nt.seite"), crate::inhalt::t("ui.nt.seite_unter")),
        Page::NtWettbewerbe => (crate::inhalt::t("ui.pages.national"), crate::inhalt::t("ui.nt.wb_seite"), crate::inhalt::t("ui.nt.wb_unter")),
        Page::U21Teams => (crate::inhalt::t("ui.pages.national"), crate::inhalt::t("ui.nt.u21_seite"), crate::inhalt::t("ui.nt.u21_unter")),
        Page::U21Wettbewerbe => (crate::inhalt::t("ui.pages.national"), crate::inhalt::t("ui.nt.u21_wb_seite"), crate::inhalt::t("ui.nt.wb_unter")),
        Page::Vereine => (crate::inhalt::t("ticker.kat.welt"), crate::inhalt::t("menu.vereine_und_spieler.titel"), crate::inhalt::t("ui.main.wer_spielt_wo")),
        Page::Vereinswelt => (crate::inhalt::t("ticker.kat.welt"), crate::inhalt::t("ui.main.vereinswelt"), crate::inhalt::t("ui.main.was_passiert_in_der_welt")),
        Page::Portal => (crate::inhalt::t("ticker.kat.welt"), crate::inhalt::t("md.pool.typ.portal"), crate::inhalt::t("ui.main.die_fl_welt_im_ueberblick")),
        Page::Handbuch => (crate::inhalt::t("menu.bereich.system"), crate::inhalt::t("ui.main.handbuch"), crate::inhalt::t("menu.handbuch.titel")),
        Page::Regeln => (crate::inhalt::t("menu.bereich.system"), crate::inhalt::t("menu.regeln_und_anpassung.titel"), crate::inhalt::t("ui.main.welche_zahlen_gelten")),
        Page::Spielerprofil => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("reiter.profil"), crate::inhalt::t("ui.main.alles_ueber_einen_spieler")),
        Page::Zentrale => (crate::inhalt::t("gm.in.kicker"), crate::inhalt::t("bereich.zentrale"), crate::inhalt::t("ui.main.alle_bereiche_auf_einen_blick")),
        Page::Kooperationen => (crate::inhalt::t("ui.pages.mannschaft"), crate::inhalt::t("ui.farm.kooperationen"), crate::inhalt::t("ui.main.zweite_mannschaft_farmteams_und_partners")),
        Page::ZweiteMannschaft => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("ui.game.zweite_mannschaft"), crate::inhalt::t("ui.main.wer_spielt_oben_wer_unten")),
        Page::Jugendnetz => (crate::inhalt::t("profil.jugend"), crate::inhalt::t("ui.main.jugendnetz"), crate::inhalt::t("ui.main.wo_wachsen_die_talente_von")),
        Page::Merkliste => (crate::inhalt::t("nav.gruppe.markt"), crate::inhalt::t("aka.pille.merkliste"), crate::inhalt::t("ui.main.wen_hast_du_im_blick")),
        Page::Zustaendig => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("ui.zst.seite"), crate::inhalt::t("ui.zst.unterzeile")),
        Page::Trainerteam => (crate::inhalt::t("bereich.verein"), crate::inhalt::t("ui.main.trainerteam"), crate::inhalt::t("ui.main.wer_arbeitet_mit_dir")),
        Page::Kits => (crate::inhalt::t("bereich.mannschaft"), crate::inhalt::t("kit.menu"), crate::inhalt::t("kit.unter")),
        Page::Profi => (crate::inhalt::t("menu.bereich.system"), crate::id("Profi-Details"), crate::inhalt::t("ui.main.wie_laeuft_pes_m")),
        Page::Spiele => (crate::inhalt::t("gm.in.kicker"), crate::inhalt::t("ui.pages.spielplan_eigen"), crate::inhalt::t("ui.spiele.unter")),
        Page::Bilanz => (crate::inhalt::t("gm.in.kicker"), crate::inhalt::t("ui.bilanz.seite"), crate::inhalt::t("ui.bilanz.unter")),
    }
}

fn conf() -> Conf {
    // preview aid: CALCIOM_FENSTER=1920x1080 starts with that window size (checks of other screen shapes)
    let (w, h) = std::env::var(crate::id("CALCIOM_FENSTER")).ok().and_then(|s| { let (a, b) = s.split_once('x')?; Some((a.parse().ok()?, b.parse().ok()?)) }).unwrap_or((crate::ui::W_BASIS as i32, 900));
    // Steam Deck in Gaming Mode (gamescope): a window bigger than the screen is shrunk to fit, but the pointer stops at
    // the screen's edge, so the lower part of a 1400×900 window (Settings at the foot of the menu) could not be clicked
    // (Zacstar 02.12.). There the window fills the screen; CALCIOM_VOLLBILD=1/0 forces it on or off.
    let gamescope = std::env::var_os("GAMESCOPE_WAYLAND_DISPLAY").is_some() || std::env::var_os("SteamGamepadUI").is_some()
        || std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.eq_ignore_ascii_case("gamescope")); // roh
    let vollbild = match std::env::var(crate::id("CALCIOM_VOLLBILD")).as_deref() { Ok("1") => true, Ok("0") => false, _ => gamescope && std::env::var_os(crate::id("CALCIOM_FENSTER")).is_none() };
    let (w, h) = if vollbild && std::env::var_os(crate::id("CALCIOM_FENSTER")).is_none() { (1280, 800) } else { (w, h) };
    Conf { window_title: "CalcioM".into(), window_width: w, window_height: h, fullscreen: vollbild, high_dpi: true, sample_count: 4, icon: Some(crate::marke::icon()), ..Default::default() } // roh
}

/// Splash: the start picture (its start time, negative until the first frame), then the start screen.
#[derive(PartialEq)]
enum Screen { Splash(f32), Start, Game }
/// The folder dialog of the start screen, running in the background.
static CPK_LESEN: std::sync::Mutex<Option<std::sync::mpsc::Receiver<Result<std::path::PathBuf, String>>>> = std::sync::Mutex::new(None);
/// Reads the database from the CPK files of the FL27 folder in the background (no extracted world needed).
fn cpk_starten() {
    let g = fl27::spielordner();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || { let _ = tx.send(pesdb::welt_aus_cpk(&g)); });
    *CPK_LESEN.lock().unwrap() = Some(rx);
}
/// Master League import (mlimport.rs): the file dialog and the reading of the chosen save, both in the background.
static ML_DIALOG: std::sync::Mutex<Option<std::sync::mpsc::Receiver<Option<std::path::PathBuf>>>> = std::sync::Mutex::new(None);
static ML_NAMEN: std::sync::Mutex<std::collections::BTreeMap<std::path::PathBuf, String>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
type MlGelesen = Result<(mlimport::MlStand, std::path::PathBuf, String), String>;
static ML_LESEN: std::sync::Mutex<Option<std::sync::mpsc::Receiver<MlGelesen>>> = std::sync::Mutex::new(None);
/// Live start (livestart.rs): the line of the source being read and the result of the reading, both from the background.
static LIVE_MELDUNG: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
type LiveGelesen = Result<livestart::Saisonstand, String>;
static LIVE_LESEN: std::sync::Mutex<Option<std::sync::mpsc::Receiver<LiveGelesen>>> = std::sync::Mutex::new(None);
static ORDNER_DIALOG: std::sync::Mutex<Option<std::sync::mpsc::Receiver<Option<std::path::PathBuf>>>> = std::sync::Mutex::new(None);

/// The countries of a world for the choice at the start, the one with the strongest first league first.
/// The leagues active and watched at the career start: countries in `aktiv` (and the own) play, with `stufen` > 0 only
/// that many tiers (the own league always); their lower tiers and the countries in `beob` are watched, the rest is off.
fn start_beobachten(w: &world::World, aktiv: &[String], beob: &[String], eigen: Option<&str>, eigene_liga: Option<usize>, stufen: u8) -> (Vec<usize>, Vec<usize>) {
    let (mut a, mut b) = (vec![], vec![]);
    for l in 0..w.leagues.len() {
        let lg = &w.leagues[l];
        let land_an = aktiv.contains(&lg.land) || eigen == Some(lg.land.as_str());
        if land_an && (stufen == 0 || lg.stufe.max(1) <= stufen || eigene_liga == Some(l)) { a.push(l); }
        else if land_an || beob.contains(&lg.land) { b.push(l); }
    }
    (a, b)
}
fn start_laender(w: &world::World) -> Vec<String> {
    let mut v: Vec<(String, f32)> = vec![];
    for l in &w.leagues {
        let st = if l.stufe <= 1 { l.level } else { 0.0 };
        match v.iter_mut().find(|x| x.0 == l.land) { Some(x) => x.1 = x.1.max(st), None => v.push((l.land.clone(), st)) }
    }
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().map(|x| x.0).collect()
}
/// The countries the last step shows, by name: with a search text the hits among all, else those of the tab (the
/// strongest, all, or a continent). `alle` comes from start_laender, the strongest first.
fn start_liste(w: &world::World, alle: &[String], reiter: &str, such: &str) -> Vec<String> {
    let mut v: Vec<String> = if !such.trim().is_empty() {
        let namen: Vec<String> = alle.iter().map(|l| start_landname(l)).collect();
        pages::treffer(&namen, such).into_iter().map(|i| alle[i].clone()).collect()
    } else {
        match reiter { "alle" => alle.to_vec(), "beste" => alle.iter().take(20).cloned().collect(), k => alle.iter().filter(|l| nationen::kontinent(w, l) == k).cloned().collect() }
    };
    nationen::sortieren(&mut v);
    v
}
fn start_landname(land: &str) -> String { if land.is_empty() { crate::inhalt::t("ui.wettbewerbe.weitere").to_string() } else { nationen::anzeige(land) } }
/// The club card of the career start: crest, name, league and country, strength per part of the team, stadium and
/// the real history (realdaten), and the map of its league with the club marked. Returns a club clicked on the map.
fn verein_info(ui: &mut Ui, r: Rect, w: &world::World, t: usize, zoom: &mut f32, off: &mut (f32, f32)) -> Option<usize> {
    let cl = &w.clubs[t];
    let lg = &w.leagues[cl.league];
    ui.card(r);
    ui.club_crest(r.x + 44.0, r.y + 44.0, 28.0, cl.id, hex(cl.c1), &cl.short);
    let nm = ui.fit(&cl.name, 24.0, r.w - 100.0);
    ui.title(&nm, r.x + 84.0, r.y + 40.0, 24.0, Theme::text());
    let unter = ui.fit(&format!("{} · {}", lg.anzeige(), nationen::anzeige(&lg.land)), 15.0, r.w - 100.0);
    ui.text(&unter, r.x + 84.0, r.y + 62.0, 15.0, Theme::text2());
    ui.text(&stufe_wort(wertung::verein(w, t)), r.x + 84.0, r.y + 82.0, 14.0, Theme::akzent());
    // strength per part of the team: the mean of the best players of each part (1 keeper, 4, 4, 2)
    let teile: [(&str, &[usize], usize); 4] = [(crate::inhalt::t("ui.wort.gross_tw"), &[0], 1), (crate::inhalt::t("ui.wort.gross_abw"), &[1, 2], 4), (crate::inhalt::t("ui.wort.gross_mit"), &[3, 4], 4), (crate::inhalt::t("ui.wort.gross_ang"), &[5], 2)];
    let mut y = r.y + 108.0;
    for (name, gr, n) in teile {
        let mut o: Vec<f32> = cl.squad.iter().filter(|&&p| gr.contains(&crate::kimarkt::gruppe(&w.players[p].pos))).map(|&p| wertung::anzeige(&w.players[p])).collect();
        o.sort_by(|a, b| b.partial_cmp(a).unwrap());
        let m = if o.is_empty() { 0.0 } else { o.iter().take(n).sum::<f32>() / o.len().min(n) as f32 };
        ui.text_semi(name, r.x + 16.0, y + 5.0, 13.0, Theme::text2());
        ui.bar(r.x + 60.0, y - 4.0, r.w - 120.0, 10.0, (m - 50.0) / 45.0, Theme::akzent());
        ui.text_right(&format!("{m:.0}"), r.x + r.w - 16.0, y + 5.0, 14.0, Theme::text());
        y += 22.0;
    }
    ui.zentrum(r.x + 16.0, y - 6.0, r.w - 32.0, w.zentrum(t), true);
    y += 48.0;
    // the real history (only when known)
    if let Some(rd) = crate::realdaten::verein(&cl.name) {
        let mut kopf = vec![];
        if let Some(g) = rd.gruendung { kopf.push(crate::tf!("ui.real.gruendung", g, realdaten::ort(rd))); }
        if !rd.stadion.is_empty() { kopf.push(rd.stadion.clone()); }
        if rd.meister > 0 { kopf.push(crate::tf!("ui.real.meister", rd.meister)); }
        let mut z = vec![];
        if !kopf.is_empty() { z.push(kopf.join(" · ")); }
        if !rd.rivalen.is_empty() { z.push(crate::tf!("ui.real.rivalen", rd.rivalen.iter().take(3).map(|(c, _)| c.clone()).collect::<Vec<_>>().join(", "))); }
        if !rd.legenden.is_empty() { z.push(crate::tf!("ui.real.legenden", rd.legenden.iter().take(4).map(|l| l.0.clone()).collect::<Vec<_>>().join(", "))); }
        y += 4.0;
        for x in z { y = ui.paragraph(&x, r.x + 16.0, y, 13.0, r.w - 32.0, Theme::text2()) + 2.0; }
    }
    // the map of the league
    let kr = Rect::new(r.x + 8.0, y + 6.0, r.w - 16.0, (r.y + r.h - 8.0 - y - 6.0).clamp(120.0, r.w * 0.9));
    let k = crate::geo::karte(ui, kr, w, &lg.teams, Some(t), zoom, off);
    // the stadium photo in the room left below the map
    let unten = r.y + r.h - 8.0 - (kr.y + kr.h + 8.0);
    if unten > 100.0 { ui.stadion_bild(Rect::new(r.x + 8.0, kr.y + kr.h + 8.0, r.w - 16.0, unten.min(r.w * 0.5)), cl.id, &cl.name); }
    k
}

/// One career in the list: crest, club and mode mark, place and league with the day, the next match with the
/// opponent's crest, the last five league results as pills.
fn karriere_karte(ui: &mut Ui, r: Rect, i: &serde_json::Value, datei: &str) {
    let t = crate::inhalt::t;
    let u = |k: &str| i[k].as_u64().unwrap_or(0);
    let s = |k: &str| i[k].as_str().unwrap_or_default().to_string();
    let farbe = |v: &serde_json::Value| ui::hex(v.as_u64().unwrap_or(0) as u32);
    ui.club_crest(r.x + 30.0, r.y + 30.0, 20.0, u("id") as u32, farbe(&i["c1"]), &s("kurz"));
    let breit = r.w - 190.0;
    let datei = game::kurzname(datei);
    let name = ui.fit(&s("verein"), 17.0, breit - 60.0);
    ui.text_semi(&name, r.x + 60.0, r.y + 24.0, 17.0, Theme::text());
    // the save's name, for two careers with the same club
    let rest = breit - ui.measure_semi(&name, 17.0) - 10.0;
    if rest > 40.0 { ui.text(&ui.fit(&datei, 13.0, rest), r.x + 70.0 + ui.measure_semi(&name, 17.0), r.y + 24.0, 13.0, Theme::text2()); }
    let platz = if u("platz") > 0 { crate::tf!("ui.karrieren.platz", u("platz"), s("liga")) } else { s("liga") };
    ui.text(&ui.fit(&format!("{platz} · {}", s("datum")), 13.0, r.w - 74.0), r.x + 60.0, r.y + 44.0, 13.0, Theme::text2()); // roh
    // the mode: live, or the challenge with its goal
    match i["modus"].as_str() {
        Some(m) => {
            let (txt, f) = if m == crate::id("live") { (t("ui.karrieren.live"), Theme::problem()) } else { (t("ui.karrieren.challenge"), Theme::gold()) };
            let bw = ui.measure(txt, 11.0) + 14.0;
            rrect(r.x + 14.0, r.y + 52.0, bw, 16.0, 8.0, f);
            ui.text(txt, r.x + 21.0, r.y + 64.0, 11.0, Theme::auf_akzent());
        }
        None => {}
    }
    if let Some(n) = i.get(crate::id("naechster")) {
        let y = r.y + 76.0;
        let g = |k: &str| n[k].as_str().unwrap_or_default().to_string();
        ui.club_crest(r.x + 68.0, y - 4.0, 8.0, n[crate::id("id")].as_u64().unwrap_or(0) as u32, farbe(&n["c1"]), &g("kurz")); // roh
        let wo = if n[crate::id("heim")].as_bool() == Some(true) { t("live.ueb.heim") } else { t("live.ueb.aus") };
        let tage = n[crate::id("tage")].as_u64().unwrap_or(0);
        let wann = if tage == 0 { t("ui.karrieren.heute").to_string() } else { crate::tf!("ui.karrieren.in_tagen", tage) };
        let txt = format!("{} ({wo}) · {} · {} · {wann}", g("name"), g("wettbewerb"), g("datum")); // roh
        ui.text(&ui.fit(&txt, 12.0, r.w - 92.0), r.x + 80.0, y, 12.0, Theme::text());
    } else if let Some(z) = i["ziel"].as_str() { ui.text(&ui.fit(z, 12.0, r.w - 92.0), r.x + 80.0, r.y + 80.0, 12.0, Theme::text2()); }
    // the last results, newest on the right, between the buttons and the line of the next match
    let form: Vec<char> = s("form").chars().collect();
    for (k, c) in form.iter().enumerate() {
        let x = r.x + r.w - 20.0 - (form.len() - k) as f32 * 20.0;
        let f = match c { 'S' => Theme::gut(), 'U' => Theme::achtung(), _ => Theme::problem() };
        rrect(x, r.y + 47.0, 18.0, 16.0, 8.0, f);
        let b = t(match c { 'S' => "live.s", 'U' => "live.u", _ => "live.n" }); // roh
        ui.text_center(b, x + 9.0, r.y + 59.0, 10.0, Theme::auf_akzent());
    }
}

/// The step before all others: the kind of career. Three cards, each with a sign, a sentence and what it brings;
/// the live start needs the live pack (a button loads it). Returns the mode clicked.
const MODUS: usize = 9;
fn modus_wahl(ui: &mut Ui, r: Rect) -> Option<u8> {
    let t = crate::inhalt::t;
    let live_da = livestart::quellen().is_some();
    let kw = (r.w - 2.0 * 14.0) / 3.0;
    let mut wahl = None;
    for m in 0..3u8 {
        let k = Rect::new(r.x + m as f32 * (kw + 14.0), r.y, kw, r.h - 10.0);
        let geht = m != 1 || live_da;
        let farbe = [Theme::akzent(), Theme::problem(), Theme::gold()][m as usize];
        draw_rectangle(k.x, k.y, k.w, k.h, if geht && ui.hover(k) { Theme::ueberlagerung() } else { Theme::erhoehung() });
        draw_rectangle(k.x, k.y, k.w, 4.0, alpha(farbe, if geht { 1.0 } else { 0.45 }));
        // the sign: a ball, the red live dot, stars
        let (cx, cy) = (k.x + k.w / 2.0, k.y + 78.0);
        match m {
            0 => { draw_circle(cx, cy, 34.0, farbe); draw_circle(cx, cy, 28.0, if ui.hover(k) { Theme::ueberlagerung() } else { Theme::erhoehung() }); draw_poly(cx, cy, 5, 11.0, -90.0, farbe); }
            1 => { let puls = 0.5 + 0.5 * (get_time() as f32 * 3.0).sin(); draw_circle(cx, cy, 30.0 + 6.0 * puls, alpha(farbe, 0.25)); draw_circle(cx, cy, 18.0, farbe); }
            _ => ui.sterne(cx - 80.0, cy + 8.0, 3.0, 15.0),
        }
        let a = if geht { 1.0 } else { 0.45 };
        let titel = t(&format!("start.modus.{m}")); // roh
        ui.title_center(titel, cx, k.y + 156.0, 32.0, alpha(Theme::text(), a));
        let mut y = ui.paragraph(t(&format!("start.modus.{m}.text")), k.x + 18.0, k.y + 192.0, 16.0, k.w - 36.0, alpha(Theme::text2(), a)) + 10.0; // roh
        for z in t(&format!("start.modus.{m}.punkte")).split('·') { // roh
            draw_circle(k.x + 24.0, y - 5.0, 3.0, alpha(farbe, a));
            y = ui.paragraph(z.trim(), k.x + 36.0, y, 15.0, k.w - 54.0, alpha(Theme::text(), a)) + 6.0;
        }
        if !geht {
            // the live pack is missing: load it from the catalogue (the sources in the settings)
            ui.paragraph(t("start.modus.paket_fehlt"), k.x + 18.0, k.y + k.h - 110.0, 13.0, k.w - 36.0, Theme::achtung());
            if ui.button(Rect::new(k.x + 18.0, k.y + k.h - 56.0, k.w - 36.0, 40.0), t("start.modus.pakete_laden"), true) {
                // switched off in the settings: on again; else the setup, which was passed over
                let quellen = crate::id("live-quellen");
                if crate::pakete::an(quellen) { crate::pakete::einrichten(); } else { crate::pakete::setzen(quellen, true); }
            }
        } else if ui.hit(k) { wahl = Some(m); }
    }
    wahl
}

/// Step 4 for a live start or a challenge: the scenario list, or the live switches, the reading, the preview and the
/// own players to mark as out. True when the career can start.
fn start_extra(ui: &mut Ui, s: &mut StartState, w: &World, r: Rect) -> bool {
    let t = crate::inhalt::t;
    let Some(team) = s.team.filter(|_| !s.ohne) else { ui.paragraph(t("live.verein_noetig"), r.x, r.y + 16.0, 15.0, r.w, Theme::text2()); return false };
    if s.modus == 2 {
        if s.szenarien.is_empty() { s.szenarien = challenge::alle(); }
        let (kw, kh) = ((r.w - 10.0) / 2.0, 112.0);
        for (i, sz) in s.szenarien.iter().enumerate() {
            let k = Rect::new(r.x + (i % 2) as f32 * (kw + 10.0), r.y + (i / 2) as f32 * (kh + 8.0), kw, kh);
            if k.y + k.h > r.y + r.h { break; }
            let an = s.szenario == Some(i);
            rrect(k.x, k.y, k.w, k.h, 10.0, if an { Theme::wahl() } else { Theme::linie() });
            rrect(k.x + 2.0, k.y + 2.0, k.w - 4.0, k.h - 4.0, 9.0, if an { Theme::wahl_grund() } else if ui.hover(k) { Theme::erhoehung() } else { Theme::flaeche() });
            ui.text_semi(&ui.fit(&sz.feld(crate::id("name")), 17.0, kw - 24.0), k.x + 12.0, k.y + 26.0, 17.0, Theme::text());
            ui.paragraph(&sz.feld(crate::id("text")), k.x + 12.0, k.y + 46.0, 13.0, kw - 24.0, Theme::text2());
            if ui.hit(k) { s.szenario = Some(i); }
        }
        let unten = r.y + ((s.szenarien.len() + 1) / 2) as f32 * (kh + 8.0) + 8.0;
        if let Some(sz) = s.szenario.and_then(|i| s.szenarien.get(i)) {
            let verein = sz.verein().and_then(|id| w.clubs.iter().find(|c| c.id == id)).map_or(w.clubs[team].name.clone(), |c| c.name.clone());
            if unten < r.y + r.h - 20.0 { ui.paragraph(&crate::tf!("challenge.mit", verein), r.x, unten + 10.0, 15.0, r.w, Theme::akzent()); }
        }
        return s.szenario.is_some();
    }
    if livestart::quellen().is_none() { ui.paragraph(t("live.kein_paket"), r.x, r.y + 16.0, 15.0, r.w, Theme::text2()); return false; }
    // the reading in the background has finished: keep it, mark the own absentees the extended source knows
    let fertig = LIVE_LESEN.lock().unwrap().as_ref().and_then(|rx| rx.try_recv().ok());
    if let Some(e) = fertig {
        *LIVE_LESEN.lock().unwrap() = None;
        s.live_verletzt.clear();
        if let Ok(st) = &e {
            for a in st.fehlend.iter().filter(|a| a.verein == w.clubs[team].id && !a.sperre) {
                if let Some(p) = livestart::spieler_finden(w, team, &a.name) { s.live_verletzt.push((w.players[p].id, a.tage)); }
            }
        }
        s.live = Some(e);
    }
    let liest = LIVE_LESEN.lock().unwrap().is_some();
    if !matches!(s.live, Some(Ok(_))) {
        let mut y = r.y;
        for (k, an) in [(crate::id("live.erweitert"), s.live_erweitert), (crate::id("live.folgen"), s.live_folgen), (crate::id("live.wechsel"), s.live_wechsel)] {
            ui.text_semi(t(k), r.x, y + 20.0, 15.0, Theme::text());
            let wahl = ui.segment(Rect::new(r.x + r.w - 220.0, y, 220.0, 30.0), &[t("live.aus"), t("live.an")], an as usize);
            if let Some(x) = wahl { match k { "live.erweitert" => s.live_erweitert = x == 1, "live.wechsel" => s.live_wechsel = x == 1, _ => s.live_folgen = x == 1 } } // roh
            y = ui.paragraph(t(&format!("{k}.info")), r.x, y + 42.0, 13.0, r.w - 240.0, if k == crate::id("live.erweitert") && s.live_erweitert { Theme::problem() } else { Theme::text2() }) + 14.0; // roh
        }
        if liest {
            ui.text_semi(&format!("{} …", LIVE_MELDUNG.lock().unwrap()), r.x, y + 24.0, 15.0, Theme::akzent()); // roh
        } else if ui.button(Rect::new(r.x, y + 4.0, 320.0, 44.0), t("live.lesen"), true) {
            let (wc, erw, wech) = (w.clone(), s.live_erweitert, s.live_wechsel);
            let (tx, rx) = std::sync::mpsc::channel();
            *LIVE_MELDUNG.lock().unwrap() = t("live.verbinde").into();
            std::thread::spawn(move || { let _ = tx.send(livestart::holen_mit(&wc, team, erw, wech, &|m| *LIVE_MELDUNG.lock().unwrap() = m)); });
            *LIVE_LESEN.lock().unwrap() = Some(rx);
        }
        if let Some(Err(e)) = &s.live { ui.paragraph(e, r.x, y + 70.0, 14.0, r.w, Theme::problem()); }
        return false;
    }
    live_uebersicht(ui, s, w, team, r);
    true
}

/// The live start's overview (Fabian 21.12.): the club's situation on the day in cards, the sources in one line with
/// the details behind a button. A click on an absentee changes the time out (about a week, 2–4 weeks, longer, fit).
fn live_uebersicht(ui: &mut Ui, s: &mut StartState, w: &World, team: usize, r: Rect) {
    let t = crate::inhalt::t;
    let Some(Ok(st)) = &s.live else { return };
    const TAGE: [u16; 4] = [0, 7, 21, 60];
    let stufe_von = |tage: u16| TAGE.iter().rposition(|&d| d <= tage).unwrap_or(0);
    let cl = &w.clubs[team];
    let verein = |id: u32| w.clubs.iter().find(|c| c.id == id);
    let fuss = Rect::new(r.x, r.y + r.h - 34.0, r.w, 34.0);
    // the line of the sources: leagues, cups, absentees, the day
    let ligen = st.ligen.len();
    let verletzte = st.fehlend.iter().filter(|a| !a.sperre).count();
    let zeile = crate::tf!("live.ueb.daten", ligen, st.pokale.len(), verletzte, crate::date::long(st.saison, st.stand + 1)) + &if st.wechsel.is_empty() { String::new() } else { format!(" · {}", crate::tf!("live.ueb.n_wechsel", st.wechsel.len())) } + &if st.neu.is_empty() { String::new() } else { format!(" · {}", crate::tf!("live.ueb.n_neu", st.neu.len())) }; // roh
    ui.text(&ui.fit(&zeile, 14.0, fuss.w - 330.0), fuss.x, fuss.y + 22.0, 14.0, Theme::text2());
    let knopf = match s.live_ansicht { 0 => t("live.ueb.details"), _ => t("live.ueb.zurueck") };
    if ui.button(Rect::new(fuss.x + fuss.w - 300.0, fuss.y, 150.0, 30.0), knopf, false) { s.live_ansicht = if s.live_ansicht == 0 { 1 } else { 0 }; }
    if ui.button(Rect::new(fuss.x + fuss.w - 140.0, fuss.y, 140.0, 30.0), t("live.neu_lesen"), false) { s.live = None; s.live_ansicht = 0; return; }
    let r = Rect::new(r.x, r.y, r.w, r.h - 44.0);
    if s.live_ansicht == 1 {
        let mut text = livestart::vorschau(w, st, team);
        if !st.offen.is_empty() { text += &format!("\n\n{}\n{}", t("live.ueb.nicht"), st.offen.join(", ")); } // roh
        ui.card(r);
        ui.paragraph(&text, r.x + 14.0, r.y + 22.0, 12.0, r.w - 28.0, Theme::text2());
        return;
    }
    if s.live_ansicht == 2 {
        // the whole squad: a click goes on through the times out
        let stufen = [t("live.fit"), t("live.woche"), t("live.wochen"), t("live.laenger")];
        let mut kader: Vec<usize> = cl.squad.iter().copied().filter(|&p| w.players[p].youth == 0).collect();
        kader.sort_by(|a, b| w.players[*b].ovr.total_cmp(&w.players[*a].ovr));
        let sp = 3usize;
        let zw = r.w / sp as f32;
        for (k, &p) in kader.iter().take(((r.h / 28.0) as usize).max(1) * sp).enumerate() {
            let id = w.players[p].id;
            let stufe = stufe_von(s.live_verletzt.iter().find(|x| x.0 == id).map_or(0, |x| x.1));
            let c = Rect::new(r.x + (k % sp) as f32 * zw, r.y + (k / sp) as f32 * 28.0, zw - 6.0, 24.0);
            rrect(c.x, c.y, c.w, c.h, 12.0, if stufe > 0 { Theme::problem() } else if ui.hover(c) { Theme::ueberlagerung() } else { Theme::erhoehung() });
            let txt = if stufe > 0 { format!("{} · {}", w.players[p].name, stufen[stufe]) } else { w.players[p].name.clone() }; // roh
            ui.text(&ui.fit(&txt, 13.0, c.w - 16.0), c.x + 8.0, c.y + 17.0, 13.0, if stufe > 0 { Theme::auf_akzent() } else { Theme::text() });
            if ui.hit(c) { s.live_verletzt.retain(|x| x.0 != id); let n = (stufe + 1) % 4; if n > 0 { s.live_verletzt.push((id, TAGE[n])); } }
        }
        return;
    }
    let lage = match livestart::lage(w, st, team) { Ok(l) => l, Err(e) => { ui.paragraph(&e, r.x, r.y + 20.0, 15.0, r.w, Theme::text2()); return } };
    let n = lage.tabelle.len();
    let punkte = |i: usize| lage.tabelle.get(i).map_or(0, |x| x.1);
    let eigen = lage.tabelle[lage.platz].1;
    // 1. the head: crest, club, league and day; the place large, points, the gap up and down
    let kopf = Rect::new(r.x, r.y, r.w, 96.0);
    ui.card(kopf);
    draw_rectangle(kopf.x + 10.0, kopf.y, kopf.w - 20.0, 3.0, hex(cl.c1));
    ui.club_crest(kopf.x + 50.0, kopf.y + 48.0, 30.0, cl.id, hex(cl.c1), &cl.short);
    ui.title(&ui.fit(&cl.name, 24.0, kopf.w - 360.0), kopf.x + 96.0, kopf.y + 42.0, 24.0, Theme::text());
    ui.text(&ui.fit(&format!("{} · {}", w.leagues[cl.league].anzeige(), crate::date::long(st.saison, st.stand + 1)), 14.0, kopf.w - 360.0), kopf.x + 96.0, kopf.y + 66.0, 14.0, Theme::text2()); // roh
    ui.title(&format!("{}.", lage.platz + 1), kopf.x + kopf.w - 250.0, kopf.y + 62.0, 46.0, Theme::akzent());
    ui.text_semi(&crate::tf!("live.ueb.punkte", eigen, lage.tabelle[lage.platz].4), kopf.x + kopf.w - 170.0, kopf.y + 30.0, 16.0, Theme::text());
    let (ab, _, _, auf, _, euro) = pages::tabellen::liga_zonen_w(w, cl.league);
    let euro_bis = euro.iter().map(|x| x.0).max().unwrap_or(0);
    let mut abstand = vec![];
    if auf > 0 && lage.platz >= auf { abstand.push(crate::tf!("live.ueb.bis_auf", punkte(auf - 1) - eigen)); }
    else if euro_bis > 0 && lage.platz >= euro_bis { abstand.push(crate::tf!("live.ueb.bis_europa", punkte(euro_bis - 1) - eigen)); }
    else if lage.platz > 0 { abstand.push(crate::tf!("live.ueb.bis_oben", punkte(lage.platz - 1) - eigen, lage.platz)); }
    if ab > 0 && n > ab {
        let rettung = n - ab;
        if lage.platz >= rettung { abstand.push(crate::tf!("live.ueb.bis_rettung", punkte(rettung - 1) - eigen)); }
        else { abstand.push(crate::tf!("live.ueb.vor_abstieg", eigen - punkte(rettung))); }
    }
    for (k, a) in abstand.iter().enumerate() { ui.text(&ui.fit(a, 13.0, 165.0), kopf.x + kopf.w - 170.0, kopf.y + 54.0 + k as f32 * 18.0, 13.0, Theme::text2()); }
    // 2. the table around the own place, 3. the last five and the next match
    let mitte = Rect::new(r.x, kopf.y + kopf.h + 10.0, r.w, 7.0 * 24.0 + 40.0);
    let (lw, rw) = (mitte.w * 0.55, mitte.w * 0.45 - 10.0);
    let links = Rect::new(mitte.x, mitte.y, lw, mitte.h);
    ui.card_titled(links, t("live.ueb.tabelle"), Theme::akzent());
    let von = lage.platz.saturating_sub(3).min(n.saturating_sub(7));
    for (k, i) in (von..n).take(7).enumerate() {
        let (id, p, d, _, sp) = lage.tabelle[i];
        let y = links.y + 40.0 + k as f32 * 24.0;
        if i == lage.platz { rrect(links.x + 6.0, y - 2.0, links.w - 12.0, 22.0, 4.0, alpha(Theme::akzent(), 0.18)); }
        ui.text_right(&format!("{}.", i + 1), links.x + 36.0, y + 15.0, 13.0, Theme::text2());
        if let Some(c) = verein(id) {
            ui.club_crest(links.x + 52.0, y + 9.0, 9.0, c.id, hex(c.c1), &c.short);
            ui.text(&ui.fit(&c.name, 13.0, links.w - 200.0), links.x + 68.0, y + 15.0, 13.0, Theme::text());
        }
        ui.text_right(&sp.to_string(), links.x + links.w - 96.0, y + 15.0, 13.0, Theme::text2());
        ui.text_right(&format!("{d:+}"), links.x + links.w - 52.0, y + 15.0, 13.0, Theme::text2()); // roh
        ui.text_right(&p.to_string(), links.x + links.w - 14.0, y + 15.0, 13.0, Theme::text());
    }
    let rechts = Rect::new(mitte.x + lw + 10.0, mitte.y, rw, mitte.h);
    ui.card_titled(rechts, t("live.ueb.letzte"), Theme::akzent());
    for (k, (g, f, a, heim)) in lage.letzte.iter().rev().enumerate() {
        let y = rechts.y + 40.0 + k as f32 * 24.0;
        let (txt, farbe) = if f > a { (t("live.s"), Theme::gut()) } else if f == a { (t("live.u"), Theme::achtung()) } else { (t("live.n"), Theme::problem()) };
        rrect(rechts.x + 12.0, y, 24.0, 20.0, 10.0, farbe);
        ui.text_center(txt, rechts.x + 24.0, y + 15.0, 12.0, Theme::auf_akzent());
        if let Some(c) = verein(*g) {
            ui.club_crest(rechts.x + 52.0, y + 10.0, 9.0, c.id, hex(c.c1), &c.short);
            let wo = if *heim { t("live.ueb.heim") } else { t("live.ueb.aus") };
            ui.text(&ui.fit(&format!("{} ({wo})", c.name), 13.0, rechts.w - 130.0), rechts.x + 68.0, y + 15.0, 13.0, Theme::text()); // roh
        }
        ui.text_right(&format!("{f}:{a}"), rechts.x + rechts.w - 14.0, y + 15.0, 14.0, Theme::text()); // roh
    }
    if let Some((g, tag, heim)) = lage.naechster {
        let y = rechts.y + rechts.h - 44.0;
        draw_rectangle(rechts.x + 10.0, y - 6.0, rechts.w - 20.0, 1.0, Theme::linie());
        if let Some(c) = verein(g) {
            ui.text(&crate::tf!("live.ueb.naechster", tag.saturating_sub(st.stand + 1)), rechts.x + 14.0, y + 10.0, 12.0, Theme::text2());
            ui.club_crest(rechts.x + 22.0, y + 26.0, 9.0, c.id, hex(c.c1), &c.short);
            let wo = if heim { t("live.ueb.heim") } else { t("live.ueb.aus") };
            ui.text_semi(&ui.fit(&format!("{} ({wo}) · {}", c.name, crate::date::short(st.saison, tag)), 13.0, rechts.w - 50.0), rechts.x + 38.0, y + 31.0, 13.0, Theme::text()); // roh
        }
    }
    // 4. the squad: absentees (a click changes the time out), form, scorers
    let unten = Rect::new(r.x, mitte.y + mitte.h + 10.0, r.w, r.y + r.h - mitte.y - mitte.h - 10.0);
    ui.card_titled(unten, t("live.ueb.kader"), Theme::akzent());
    let sw = (unten.w - 20.0) / 3.0;
    let spalte = |k: usize| unten.x + 10.0 + k as f32 * sw;
    let kopfzeile = |ui: &mut Ui, k: usize, txt: &str| ui.text_semi(txt, spalte(k) + 4.0, unten.y + 46.0, 13.0, Theme::text2());
    kopfzeile(ui, 0, t("live.ueb.ausfaelle"));
    kopfzeile(ui, 1, t("live.ueb.form"));
    kopfzeile(ui, 2, t("live.ueb.tore"));
    let zeilen = (((unten.h - 64.0) / 20.0) as usize).max(1);
    let stufen = [t("live.fit"), t("live.woche"), t("live.wochen"), t("live.laenger")];
    let mut y = unten.y + 66.0;
    let gesperrt: Vec<&livestart::Ausfall> = lage.fehlend.iter().filter(|a| a.sperre).collect();
    for (id, tage) in s.live_verletzt.clone().into_iter().take(zeilen.saturating_sub(gesperrt.len().min(2))) {
        let Some(p) = w.players.iter().position(|x| x.id == id) else { continue };
        let grund = lage.fehlend.iter().find(|a| !a.sperre && livestart::spieler_finden(w, team, &a.name) == Some(p)).map(|a| a.grund.clone()).filter(|g| !g.is_empty());
        let z = Rect::new(spalte(0), y - 14.0, sw - 8.0, 19.0);
        if ui.hover(z) { rrect(z.x, z.y, z.w, z.h, 4.0, Theme::ueberlagerung()); }
        let wann = if tage == 0 { stufen[0].to_string() } else { crate::tf!("live.ueb.zurueck_ca", crate::date::short(st.saison, st.stand + 1 + tage as u32)) };
        let txt = match grund { Some(g) => format!("{} · {g} · {wann}", w.players[p].name), None => format!("{} · {wann}", w.players[p].name) }; // roh
        ui.text(&ui.fit(&txt, 12.0, z.w - 8.0), z.x + 4.0, y, 12.0, if tage == 0 { Theme::gedaempft() } else { Theme::text() });
        if ui.hit(z) {
            let n = (stufe_von(tage) + 1) % 4;
            if let Some(x) = s.live_verletzt.iter_mut().find(|x| x.0 == id) { x.1 = TAGE[n]; }
        }
        y += 20.0;
    }
    for a in gesperrt.iter().take(2) { ui.text(&ui.fit(&crate::tf!("live.ueb.gesperrt", a.name), 12.0, sw - 12.0), spalte(0) + 4.0, y, 12.0, Theme::problem()); y += 20.0; }
    if s.live_verletzt.is_empty() && gesperrt.is_empty() { ui.text(t("live.ueb.keine"), spalte(0) + 4.0, y, 12.0, Theme::text2()); y += 20.0; }
    if ui.button(Rect::new(unten.x + unten.w - 190.0, unten.y + 6.0, 180.0, 24.0), t("live.ueb.spieler_dazu"), false) { s.live_ansicht = 2; }
    let mut y = unten.y + 66.0;
    for (name, pf) in lage.form_top.iter().chain(lage.form_flop.iter()).take(zeilen) {
        let (z, f) = if *pf > 0.0 { ("▲", Theme::gut()) } else { ("▼", Theme::problem()) }; // roh
        ui.text(z, spalte(1) + 4.0, y, 12.0, f);
        ui.text(&ui.fit(name, 12.0, sw - 30.0), spalte(1) + 22.0, y, 12.0, Theme::text());
        y += 20.0;
    }
    if lage.form_top.is_empty() && lage.form_flop.is_empty() { ui.text(t("live.ueb.form_leer"), spalte(1) + 4.0, y, 12.0, Theme::text2()); }
    let mut y = unten.y + 66.0;
    for (name, tore, vorl) in lage.torjaeger.iter().take(zeilen) {
        ui.text(&ui.fit(name, 12.0, sw - 70.0), spalte(2) + 4.0, y, 12.0, Theme::text());
        ui.text_right(&format!("{tore} · {vorl}"), spalte(2) + sw - 12.0, y, 12.0, Theme::text2()); // roh
        y += 20.0;
    }
    if lage.torjaeger.is_empty() { ui.text(t("live.ueb.tore_leer"), spalte(2) + 4.0, y, 12.0, Theme::text2()); }
}

/// The end of a challenge: reached or missed, then play on or start a new career.
fn challenge_ende_zeichnen(ui: &mut Ui, v: &mut View, c: &mut Career) {
    let Some(sz) = c.szenario.clone() else { return };
    let ok = sz.lauf.ergebnis == Some(true);
    draw_rectangle(0.0, 0.0, breite(), hoehe(), Color::new(0.0, 0.0, 0.0, 0.6));
    let r = Rect::new(breite() / 2.0 - 320.0, hoehe() / 2.0 - 170.0, 640.0, 340.0);
    ui.card_titled(r, &sz.feld(crate::id("name")), if ok { Theme::gold() } else { Theme::problem() });
    ui.title(crate::inhalt::t(if ok { "challenge.ende.geschafft" } else { "challenge.ende.verfehlt" }), r.x + 24.0, r.y + 96.0, 34.0, Theme::text()); // roh
    ui.paragraph(&c.szenario_ziel_text(&sz), r.x + 24.0, r.y + 130.0, 16.0, r.w - 48.0, Theme::text2());
    let weiter = ui.button(Rect::new(r.x + 24.0, r.y + r.h - 70.0, 280.0, 48.0), crate::inhalt::t("challenge.weiterspielen"), true);
    let neu = ui.button(Rect::new(r.x + r.w - 304.0, r.y + r.h - 70.0, 280.0, 48.0), crate::inhalt::t("challenge.neu"), false);
    if weiter || neu { if let Some(s) = c.szenario.as_mut() { s.lauf.gesehen = true; } }
    if neu { v.zum_start = true; }
}
/// A career start running in the background: the start page and its world come back with the result.
struct StartLauf { rx: std::sync::mpsc::Receiver<(Box<StartState>, Option<World>, Result<Box<Career>, String>)>, schritte: Vec<usize> }
/// The career of the start page's choices in the world `w` (runs in the background).
fn karriere_bauen(s: &StartState, mut w: World) -> Result<Career, String> {
    let mut ligen_neu = s.ligen.clone();
    // a challenge with a club of its own takes that club
    let szenario = if s.modus == 2 { s.szenario.and_then(|i| s.szenarien.get(i).cloned()) } else { None };
    let platz_id = szenario.as_ref().and_then(|z| z.verein()).or(s.team.map(|t| w.clubs[t].id));
    // only the chosen countries: the world is read again without the others (the own club's country and the
    // countries the offers may come from stay in)
    if let (true, Some(welt)) = (s.laender_wahl, s.welt.clone()) {
        let mut behalten = s.laender.clone();
        behalten.extend(s.team.map(|t| w.leagues[w.clubs[t].league].land.clone()));
        if s.ohne { behalten.push(s.profil.nation.clone()); behalten.extend(s.ligen.iter().map(|&l| w.leagues[l].land.clone())); }
        let aktiv = behalten.clone();
        behalten.extend(s.beobachten.iter().cloned());
        let keys: std::collections::HashSet<String> = w.leagues.iter().filter(|l| behalten.contains(&l.land)).map(|l| l.key.clone()).collect();
        let ligen: Vec<String> = s.ligen.iter().map(|&l| w.leagues[l].key.clone()).collect();
        let eigen = s.team.map(|t| w.leagues[w.clubs[t].league].land.clone());
        let (_, beob) = start_beobachten(&w, &aktiv, &s.beobachten, eigen.as_deref(), s.team.map(|t| w.clubs[t].league), s.stufen);
        let beob: std::collections::HashSet<String> = beob.into_iter().map(|l| w.leagues[l].key.clone()).collect();
        fl27::fort(fl27::FORT_WELT, 0);
        if let Ok(mut n) = World::from_pesdb_nur(&welt.join("common/etc/pesdb"), 7, &keys) {
            ligen_neu = ligen.iter().filter_map(|k| n.leagues.iter().position(|l| &l.key == k)).collect();
            let b: Vec<usize> = (0..n.leagues.len()).filter(|&l| beob.contains(&n.leagues[l].key)).collect();
            n.beobachten_setzen(&b);
            w = n;
        }
    }
    fl27::fort(fl27::FORT_AUFBAU, 0);
    // without a club the career is held by the smallest club of the world until an offer is taken
    let platz = platz_id.and_then(|id| w.clubs.iter().position(|c| c.id == id)).unwrap_or_else(|| (0..w.clubs.len()).filter(|&k| !w.beobachtet(k)).min_by(|a, b| w.clubs[*a].rep.partial_cmp(&w.clubs[*b].rep).unwrap()).unwrap_or(0));
    let mut c = Career::new(w, platz, s.coach.trim());
    // the answer to the direct start question holds for new careers too (still changeable in Settings)
    if std::fs::read_to_string(pages::direktstart_file()).is_ok_and(|t| t.trim() == crate::id("ja")) { c.direktstart = true; c.schnellstart = true; c.fl27_erlaubt = true; c.fl27_bestaetigt = true; }
    c.preset_start(s.preset, schalter::Eigenes::laden(&schalter::Eigenes::datei()).as_ref());
    c.trainer_uebernehmen(s.profil.clone());
    if s.fest != (0, 0) { (c.spielminuten, c.schwierigkeit, c.anpfiff_fest) = (s.fest.0, s.fest.1, true); }
    // live start: the real season up to today; challenge: its situation
    if let (1, Some(Ok(st))) = (s.modus, s.live.as_ref()) {
        let raus: Vec<(usize, u16)> = s.live_verletzt.iter().filter_map(|(id, t)| Some((c.world.players.iter().position(|p| p.id == *id)?, *t))).collect();
        livestart::anwenden(&mut c, st, &raus, s.live_folgen);
    }
    if let Some(z) = szenario { c.szenario_starten(z); }
    if c.world.day > date::KARRIERE_START { c.stichtag_start(); }
    if s.ohne {
        c.angebot_ligen = match s.angebot_modus { 1 => (0..c.world.leagues.len()).filter(|&l| c.world.leagues[l].land == s.profil.nation).collect(), 2 => ligen_neu, _ => vec![] };
        c.ohne_verein_starten();
    }
    if let Some(welt) = &s.welt { c.fl27_welt = welt.display().to_string(); }
    Ok(c)
}
/// The end of every career start: a name and folder of its own, the world's backup, the career's own database, the
/// first save. When it cannot be saved, the folder made here goes again; other careers are never touched.
fn start_fertigstellen(mut c: Career) -> Result<Career, String> {
    c.save_name = game::freier_name(&c.save_name).ok_or("no free save name")?; // roh
    let dir = c.karriere_dir();
    // create_dir fails on a folder that is there: from here on it is this start's own
    std::fs::create_dir_all(game::save_dir()).and_then(|_| std::fs::create_dir(&dir)).map_err(|e| format!("{}: {e}", dir.display()))?;
    if !c.fl27_welt.is_empty() {
        let welt = std::path::PathBuf::from(&c.fl27_welt);
        let s2 = welt.parent().and_then(|p| p.parent()).map(|p| p.to_path_buf()).unwrap_or_else(fl27::sider);
        // tens of thousands of files; without the backup the career runs, only not for FL27
        if let Err(e) = fl27::original_sichern(&dir, &s2, &welt).and_then(|_| fl27::karriere_pesdb_anlegen(&dir, &welt)) {
            fl27::log(&format!("Sicherung fehlgeschlagen: {e}")); // roh
            c.msg(5, "CalcioM", crate::inhalt::t("ui.main.sicherung_der_welt_fehlgeschlagen"), &crate::tf!("ui.main.die_karriere_laeuft_fuer_fl27", e), game::Action::None); // roh
        }
        let _ = c.fl27_cpk();
    }
    fl27::fort(fl27::FORT_SPEICHERN, 0);
    if let Err(e) = c.save() {
        let _ = std::fs::remove_dir_all(&dir);
        for x in [crate::id("tmp"), crate::id("info")] { let _ = std::fs::remove_file(c.save_path().with_extension(x)); }
        return Err(e);
    }
    fl27::log(&format!("Karriere gestartet: {}", c.save_name)); // roh
    Ok(c)
}

/// Height kept free above the buttons of the last start step for the preset.
const PRESET_H: f32 = 84.0;
struct StartState {
    /// Zoom and offset of the map in the club step.
    karte_zoom: f32,
    karte_off: (f32, f32),
    step: usize,
    db_path: String,
    db_focus: bool,
    league: usize,
    team: Option<usize>,
    coach: String,
    coach_focus: bool,
    saves: Vec<std::path::PathBuf>,
    /// Career to delete after the question, the save whose backups are open.
    loeschen: Option<std::path::PathBuf>,
    offen: Option<std::path::PathBuf>,
    error: String,
    scroll: usize,
    /// The marked league was chosen elsewhere: the list scrolls to it.
    liga_zeigen: bool,
    /// The chosen FL world folder (None = built-in demo world) and the result of its check.
    welt: Option<std::path::PathBuf>,
    welt_info: String,
    /// Team search of step 2: text, focus, country and league filter, the prepared index of the world, the marked hit.
    such: String,
    such_focus: bool,
    f_land: Option<String>,
    f_liga: Option<usize>,
    index: Option<world::SuchIndex>,
    /// The clubs' strengths as shown (wertung::verein) with the scale they were counted on; built with `index`.
    staerken: (wertung::Skala, Vec<f32>),
    treffer: usize,
    /// Second teams found in the chosen world (shown in step 1) and the unclear cases ("bitte prüfen").
    paare: Vec<String>,
    unklar: Vec<String>,
    /// The coach being created (trainerprofil.rs), a start without a club and where its offers may come from
    /// (0 whole database, 1 the own country's leagues, 2 up to three chosen leagues).
    profil: crate::trainerprofil::Trainerprofil,
    ohne: bool,
    angebot_modus: usize,
    ligen: Vec<usize>,
    ligen_scroll: usize,
    /// League list of the new career: 0 by strength, 1 grouped by country (Fabian 23.11.).
    liga_sort: u8,
    /// A Master League save read for the start: what it holds, the world it fits and the preview text.
    ml: Option<(mlimport::MlStand, std::path::PathBuf, String)>,
    /// Master League saves found on this computer (looked up once).
    ml_liste: Option<Vec<std::path::PathBuf>>,
    /// Only some countries simulated (Reddit 01.12.: the full GigaPack is slow): on/off, the countries kept, list scroll.
    laender_wahl: bool,
    laender: Vec<String>,
    laender_scroll: usize,
    /// Which of them are shown: the tab (start_liste) and the search text. Neither changes the choice.
    land_reiter: &'static str,
    land_such: String,
    /// Watch-only countries (beobachten.rs): clubs and players stay, no league matches; the rest of the chosen-mode
    /// countries are off. `stufen`: active tiers per active country (0 = all), the lower ones are watched.
    beobachten: Vec<String>,
    stufen: u8,
    /// Match length (minutes) and difficulty (entry) fixed for the whole career (yourdog 18.12.), 0 = left free.
    fest: (u8, u8),
    /// The preset of the features (schalter.rs) for the new career.
    preset: usize,
    /// Step 4: start at the season's beginning (0), today in the real season (1, livestart.rs) or in a challenge (2,
    /// challenge.rs); the live switches, what was read, own players marked as out (player id, days); the scenarios.
    modus: u8,
    live_erweitert: bool,
    live_folgen: bool,
    /// Real transfers from the current squads (on unless switched off, Fabian 21.12.).
    live_wechsel: bool,
    live: Option<LiveGelesen>,
    live_verletzt: Vec<(u32, u16)>,
    /// The live overview: 0 the club's situation, 1 the details of the sources, 2 the whole squad to mark absentees.
    live_ansicht: u8,
    szenarien: Vec<challenge::Szenario>,
    szenario: Option<usize>,
}
impl StartState {
    fn neu(default_db: String) -> StartState {
        StartState { step: MODUS, db_path: default_db, db_focus: false, league: 0, team: None, coach: String::new(), coach_focus: false, saves: game::list_saves(), loeschen: None, offen: None, error: String::new(), scroll: 0, liga_zeigen: false, welt: None, welt_info: String::new(), such: String::new(), such_focus: false, f_land: None, f_liga: None, index: None, staerken: (wertung::Skala::Fl27, vec![]), treffer: 0, paare: vec![], unklar: vec![], karte_zoom: 1.0, karte_off: (0.0, 0.0), profil: Default::default(), ohne: false, angebot_modus: 0, ligen: vec![], ligen_scroll: 0, liga_sort: 0, ml: None, ml_liste: None, laender_wahl: false, laender: vec![], laender_scroll: 0, land_reiter: "beste", land_such: String::new(), beobachten: vec![], stufen: 0, preset: if schalter::Eigenes::laden(&schalter::Eigenes::datei()).is_some() { schalter::EIGENES } else { schalter::STANDARD }, fest: (0, 0), modus: 0, live_erweitert: false, live_folgen: true, live_wechsel: true, live: None, live_verletzt: vec![], live_ansicht: 0, szenarien: vec![], szenario: None }
    }
    /// A competition chosen (in the list or the field): its clubs instead of the hits of an earlier search.
    fn liga_waehlen(&mut self, l: usize) {
        (self.f_liga, self.league, self.team, self.liga_zeigen) = (Some(l), l, None, true);
        self.such.clear();
    }
    /// A country chosen shows its leagues; "all" (None) only widens, so a search text stays and finds more.
    fn land_waehlen(&mut self, w: &World, land: Option<String>) {
        (self.f_land, self.f_liga, self.liga_zeigen) = (land, None, true);
        let Some(x) = self.f_land.as_deref() else { return };
        self.such.clear();
        self.team = self.team.filter(|&t| w.leagues[w.clubs[t].league].land == x);
        if w.leagues[self.league].land != x { self.league = w.leagues.iter().position(|l| l.land == x).unwrap_or(self.league); }
    }
    /// The search text changed: it searches the whole chosen country, not only the competition looked at before.
    fn suche_geaendert(&mut self) {
        self.treffer = 0;
        if !self.such.is_empty() { self.f_liga = None; }
    }
}

/// The round of all pages with the controller (rundgang_schritt).
struct Rundgang { path: String, frame: u32, i: usize, tab: usize, jetzt: Option<String>, bericht: Vec<serde_json::Value> }
struct SelfTest {
    path: String,
    frame: u32,
    day0: u32,
    steps: Vec<(String, bool, String)>,
    stage: u8,
}

/// `--start-test <bericht> [welt]`: clicks through the four start steps like a person (world, club via search,
/// coach, start). Its careers go to a fresh temporary folder (CALCIOM_KARRIEREN), never the person's or the game folder.
struct StartTest { path: String, welt: Option<String>, frame: u32, stage: u8, steps: Vec<(String, bool, String)>, team: String }

/// A day step in the background (App::tag_starten): the result channel, the picture of the page at its start and the
/// number of open decisions before it.
struct TagLauf {
    rx: std::sync::mpsc::Receiver<(Career, Result<(), String>, f32, Option<Result<String, String>>)>,
    bild: Texture2D,
    decisions: usize,
}

struct App {
    starttest: Option<StartTest>,
    ui: Ui,
    v: View,
    screen: Screen,
    start: StartState,
    template: Option<World>,
    career: Option<Career>,
    fast: bool,
    last_inbox: usize,
    selftest: Option<SelfTest>,
    rundgang: Option<Rundgang>,
    /// The phone server (handy/), when "Handy-Zugang" is on; the time of the last phone command that changed something.
    handy: Option<handy::Handy>,
    handy_geaendert: Option<f64>,
    /// Background music (Einstellungen → Musik), paused during a match.
    musik: musik::Musik,
    /// The menu anthem of a matchday (hymnen.rs).
    hymnen: hymnen::Hymnen,
    /// The song or stream title that just changed and when (popup bottom right for a few seconds).
    musik_titel: Option<(String, f32)>,
    /// A new career while the world is backed up in the background (loading bar instead of a frozen window).
    start_lauf: Option<StartLauf>,
    /// A save being read in the background (Fabian 26.11.: show that the app works, never a frozen window).
    ladend: Option<std::sync::mpsc::Receiver<Result<Career, String>>>,
    /// The saved career that opens as soon as the packs are updated.
    start_wartet: Option<std::path::PathBuf>,
    /// "Next day" was clicked on a slow day: the step runs in the next frame, after the hint is on screen.
    tag_bald: bool,
    /// A day step asked for in this frame (open decisions before it); it starts at the end of the frame (tag_starten).
    tag_start: Option<usize>,
    /// The day step running in the background with the picture of the page at its start (mysteini 02.12.).
    tag_lauf: Option<TagLauf>,
}

impl App {
    async fn new() -> App {
        let head = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/BarlowCondensed-Bold.ttf")).unwrap();
        let kursiv = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/BarlowCondensed-ExtraBoldItalic.ttf")).unwrap();
        let body = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/BarlowSemiCondensed-Medium.ttf")).unwrap();
        let semi = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/BarlowSemiCondensed-SemiBold.ttf")).unwrap();
        let mut sfx = vec![];
        for (n, b) in [
            (crate::id("klick"), &include_bytes!("../assets/sfx/klick.wav")[..]), (crate::id("tagesabschluss"), &include_bytes!("../assets/sfx/tagesabschluss.wav")[..]),
            (crate::id("angebot"), &include_bytes!("../assets/sfx/angebot.wav")[..]), (crate::id("posteingang"), &include_bytes!("../assets/sfx/posteingang.wav")[..]),
            ("wechsel_vollzogen", &include_bytes!("../assets/sfx/wechsel_vollzogen.wav")[..]), (crate::id("fehler"), &include_bytes!("../assets/sfx/fehler.wav")[..]),
            (crate::id("bestaetigt"), &include_bytes!("../assets/sfx/bestaetigt.wav")[..]), (crate::id("titel"), &include_bytes!("../assets/sfx/titel.wav")[..]),
            (crate::id("verletzung"), &include_bytes!("../assets/sfx/verletzung.wav")[..]),
            (crate::id("tor"), &include_bytes!("../assets/sfx/tor.wav")[..]), (crate::id("karte"), &include_bytes!("../assets/sfx/karte.wav")[..]),
            (crate::id("elfmeter_vorbei"), &include_bytes!("../assets/sfx/elfmeter_vorbei.wav")[..]),
            (crate::id("anpfiff"), &include_bytes!("../assets/sfx/anpfiff.wav")[..]), (crate::id("abpfiff"), &include_bytes!("../assets/sfx/abpfiff.wav")[..]),
            (crate::id("sieg"), &include_bytes!("../assets/sfx/sieg.wav")[..]), (crate::id("niederlage"), &include_bytes!("../assets/sfx/niederlage.wav")[..]),
            (crate::id("meilenstein"), &include_bytes!("../assets/sfx/meilenstein.wav")[..]), (crate::id("pressefrage"), &include_bytes!("../assets/sfx/pressefrage.wav")[..]),
        ] {
            sfx.push((n.to_string(), macroquad::audio::load_sound_from_bytes(b).await.ok()));
        }
        let ui = Ui { head, kursiv, body, semi, schriften: Default::default(), gekuerzt: Default::default(), fokus_orte: vec![], fokus: None, fokus_pos: vec2(160.0, 90.0), maus_roh: Vec2::ZERO, tasten_probe: 0, tippt: Default::default(), tasten_klick: false, pad: Default::default(), mouse: Vec2::ZERO, clicked: false, released_consumed: false, wheel: 0.0, time: 0.0, typed: vec![], key_back: false, key_enter: false, sfx, sound_queue: vec![], hover_any: false, tooltip: Default::default(), rechnung: Default::default(), rahmen: Default::default(), foto_orte: Default::default(), wappen_orte: Default::default(), inject_click: None, crests: Default::default(), lautstaerke: pages::klang_lesen(), wappen_farben: Default::default(), bilder: Default::default(), bilder_fuer: Default::default(), logos: Default::default(), fotos: Default::default(), ordner_fotos: Default::default(), trainer_fotos: Default::default(), trainer_treffer: Default::default(), stadien: Default::default(), trikots: Default::default(), foto_budget: std::cell::Cell::new(6), netz: Default::default(), nachweise: Default::default() };
        let default_db = fl27::welt_ordner(&fl27::sider()).display().to_string();
        App {
            ui, v: View::new(), screen: Screen::Splash(-1.0),
            start: StartState::neu(default_db),
            template: None, career: None, fast: false, last_inbox: 0, selftest: None, rundgang: None, starttest: None, handy: None, handy_geaendert: None, musik: Default::default(), hymnen: Default::default(), musik_titel: std::env::var(crate::id("CALCIOM_MUSIK_TITEL")).ok().map(|t| (t, 1e6)), start_lauf: None, start_wartet: None, ladend: None, tag_bald: false, tag_start: None, tag_lauf: None,
        }
    }

    fn builtin_world() -> World { World::load(WORLD_JSON, 7) }

    fn new_demo_career(&mut self) {
        let w = Self::builtin_world();
        let own = w.clubs.iter().position(|c| c.name.contains("Bayern")).unwrap_or(0); // roh
        let c = Career::new(w, own, crate::inhalt::t("ui.main.fabian_trainer"));
        self.last_inbox = c.inbox.len();
        self.career = Some(c);
        self.screen = Screen::Game;
    }

    // ------------------------------------------------------------ frame
    fn frame(&mut self) {
        figur::aufraeumen(self.career.as_ref().is_none_or(|c| c.feature("figur_3d"))); // roh
        if self.career.as_mut().is_some_and(|c| c.elf_halten()) { self.v.toast(crate::inhalt::t("ui.weg.gesperrt"), false); }
        if let Some(c) = &self.career { tv::standbilder(&self.v, c, self.ui.time); }
        // a day running in the background: the page as it was, dimmed, with the ring; no clicks until it is back
        if let Some(l) = &self.tag_lauf {
            match l.rx.try_recv() {
                Ok((c, r, ms, db_r)) => { let d = l.decisions; self.tag_lauf = None; self.tag_fertig(d, c, r, ms, db_r); }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    clear_background(Theme::grund());
                    self.ui.begin();
                    let k = crate::ui::view_scale();
                    draw_texture_ex(&l.bild, -crate::ui::versatz(), 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(screen_width() * k, screen_height() * k)), flip_y: true, ..Default::default() } /* the screen data comes bottom up */);
                    pages::ladekreis(&mut self.ui, crate::inhalt::t(crate::live::schritt_text()));
                    self.ui.fokus_zeichnen();
        self.ui.flush_sounds();
                    return;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    // the day step broke off: the career in memory is gone, the save on disk is the last state
                    self.tag_lauf = None;
                    fl27::log("Tageswechsel abgebrochen (Hintergrund-Thread beendet)"); // roh
                    self.v = View::new();
                    self.fast = false;
                    self.start.saves = game::list_saves();
                    self.start.step = 0;
                    self.screen = Screen::Start;
                }
            }
        }
        Theme::set(self.v.thema, crate::ui::MARKE_GRUEN, crate::ui::MARKE_GRUEN);
        Theme::set_akzent(crate::ui::MARKE_GRUEN);
        clear_background(Theme::grund());
        self.ui.begin();
        // the career's world (the built-in demo world uses the FL world folder of the game for its pictures)
        let welt = match (&self.screen, &self.career) { (Screen::Game, Some(c)) => Some(c.welt()).filter(|w| w.is_dir()), _ => self.start.welt.clone() };
        let karriere = match (&self.screen, &self.career) { (Screen::Game, Some(c)) => Some(c.karriere_dir()), _ => None };
        self.ui.bilder_fuer_welt(welt, karriere);
        if let Some(c) = &self.career { crate::gesichter::spender_setzen(&c.world.gesichter); }
        self.handy_bearbeiten();
        // a live start's match reports coming in the background
        if let (Screen::Game, Some(c)) = (&self.screen, self.career.as_mut()) { livestart::nachladen_tick(c); }
        // a bug report on screen (bericht.rs) takes the clicks; the page below is still drawn
        let eingabe = bericht::offen().then(|| self.ui.eingabe_sperren());
        match self.screen {
            Screen::Splash(_) => self.splash(),
            Screen::Start => { self.start_screen(); self.ui.nachweise_zeichnen(); }
            Screen::Game => self.game_screen(),
        }
        if let Some(e) = eingabe { self.ui.eingabe_freigeben(e); bericht::fenster(&mut self.ui); }
        if let Some(c) = &self.career { bericht::statistik(c); }
        self.ui.fokus_zeichnen();
        self.ui.flush_sounds();
        // a match running: FL27's reader sees a live score, or CalcioM's own match plays live
        let spiel = (self.v.fl27.is_some() && self.v.fl27_live.is_some()) || self.v.mv.as_ref().map(|m| m.phase == 1).unwrap_or(false);
        // the anthem of a matchday, until the match starts; silent with the sound off
        let vor_dem_spiel = self.v.fl27.is_none() && self.v.fl27_ko.is_none() && self.v.mv.as_ref().is_none_or(|m| m.phase == 0);
        let hymne = match (&self.screen, &self.career) { (Screen::Game, Some(c)) if vor_dem_spiel && self.ui.lautstaerke > 0.0 && !fl27::testmodus() => hymnen::heute(c), _ => None };
        // never both at once: the person's own music pauses first and comes back after the anthem (on Windows it cannot be paused, so the anthem waits)
        let pause = spiel || cfg!(unix) && (hymne.is_some() || hymnen::laeuft());
        if let Some(t) = self.musik.takt(&musik::url(), pause, get_frame_time()) { self.musik_titel = Some((t, get_time() as f32)); }
        self.hymnen.takt(hymne.filter(|_| self.musik.stumm()), self.ui.lautstaerke);
        self.musik_popup();
    }

    /// The new song or stream title, bottom right: slides in, stays five seconds, fades out.
    fn musik_popup(&mut self) {
        let Some((t, t0)) = self.musik_titel.clone() else { return };
        let age = if t0 >= 1e6 { 1.0 } else { get_time() as f32 - t0 }; // preview (CALCIOM_MUSIK_TITEL): stays on screen
        if age > 6.0 { self.musik_titel = None; return; }
        let ui = &mut self.ui;
        let text = ui.fit(&t, 16.0, 380.0);
        let w = ui.measure_semi(&text, 16.0).max(ui.measure(crate::inhalt::t("ui.musik.jetzt"), 12.0)) + 56.0 + 36.0;
        let a = (age * 4.0).min(1.0).min((6.0 - age).max(0.0));
        let (x, y) = (crate::ui::breite() - w - 56.0 + (1.0 - (age * 5.0).min(1.0)) * 40.0, crate::ui::hoehe() - 84.0);
        let mut f = Theme::flaeche(); f.a = a;
        let mut l = Theme::akzent(); l.a = a;
        let mut t1 = Theme::text(); t1.a = a;
        let mut t2 = Theme::text2(); t2.a = a;
        rrect(x + 3.0, y + 4.0, w, 58.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.25 * a)); // shadow, so it stands off the page
        rrect(x, y, w, 58.0, 8.0, f);
        draw_rectangle_lines(x, y, w, 58.0, 1.5, l);
        // a drawn note (the fonts have no ♪)
        draw_circle(x + 20.0, y + 38.0, 5.0, l);
        draw_rectangle(x + 23.5, y + 16.0, 2.0, 22.0, l);
        draw_rectangle(x + 23.5, y + 16.0, 7.0, 3.0, l);
        ui.text(crate::inhalt::t("ui.musik.jetzt"), x + 40.0, y + 22.0, 12.0, t2);
        ui.text_semi(&text, x + 40.0, y + 44.0, 16.0, t1);
        // skip to the next song (Fabian 23.11.)
        let b = Rect::new(x + w - 2.0, y + 13.0, 32.0, 32.0);
        rrect(b.x, b.y, b.w, b.h, 16.0, if ui.hover(b) { l } else { f });
        draw_triangle(vec2(b.x + 9.0, b.y + 9.0), vec2(b.x + 9.0, b.y + 23.0), vec2(b.x + 19.0, b.y + 16.0), t1);
        draw_rectangle(b.x + 20.0, b.y + 9.0, 3.0, 14.0, t1);
        if ui.hit(b) { musik::weiter(); }
    }

    /// The phone's requests of this frame: pages and commands through the same functions as the PC (handy/ansicht.rs);
    /// "Tag weiter" and "Bis zum nächsten Ereignis" go through advance() and the fast run like the PC button.
    fn handy_bearbeiten(&mut self) {
        // switched on in the settings (file handy.txt), started once; a taken port leaves it off with a note
        let an = handy::an();
        if an && self.handy.is_none() && !handy::start_fehlgeschlagen() { match handy::starten() { Ok(h) => self.handy = Some(h), Err(e) => { handy::merke_fehler(); self.v.toast(&crate::tf!("ui.handy.start_fehler", e), false); } } }
        if !an { self.handy = None; handy::info_setzen(None); return; }
        let Some(h) = self.handy.as_ref() else { return };
        handy::info_setzen(Some((h.adresse.clone(), h.code(), h.verbunden())));
        let mut auftraege = vec![];
        while let Ok(b) = h.rx.try_recv() { auftraege.push(b); }
        for b in auftraege {
            let stand = self.handy.as_ref().map(|h| h.stand.load(std::sync::atomic::Ordering::Relaxed)).unwrap_or(0);
            let antwort = match (&b.auftrag, self.career.is_some() && matches!(self.screen, Screen::Game)) {
                // crests and photos from the loaders CalcioM already has; DDS turned into PNG for the browser
                (handy::Auftrag::Bild(art, id), _) => {
                    let q = match art.as_str() { "verein" => self.ui.bilder.verein.get(id), _ => self.ui.bilder.spieler.get(id) }; // roh
                    handy::Antwort::Png(q.and_then(|q| q.lesen()).map(|b| if b.starts_with(b"\x89PNG") { b } else { image::load_from_memory(&b).ok().map(|i| { let mut out = std::io::Cursor::new(vec![]); let _ = i.write_to(&mut out, image::ImageFormat::Png); out.into_inner() }).unwrap_or_default() }).unwrap_or_default())
                }
                (_, false) => handy::Antwort::Json(serde_json::json!({"fehler": crate::inhalt::t("ui.handy.keine_karriere")})), // roh
                (handy::Auftrag::Seite(n), true) => handy::Antwort::Json(handy::ansicht::seite(self.career.as_mut().unwrap(), n, stand)),
                (handy::Auftrag::Befehl(v), true) => {
                    let was = v["befehl"].as_str().unwrap_or("").to_string(); // roh
                    let a = match was.as_str() {
                        "tag_weiter" => { let ok = self.advance(); serde_json::json!({"ok": ok, "meldung": ""}) } // roh
                        "bis_ereignis" => { self.fast = true; serde_json::json!({"ok": true, "meldung": crate::inhalt::t("ui.main.bis_zum_naechsten_termin")}) } // roh
                        _ => {
                            let c = self.career.as_mut().unwrap();
                            let a = handy::ansicht::befehl(c, v);
                            if c.elf_halten() { serde_json::json!({"ok": false, "meldung": crate::inhalt::t("ui.weg.gesperrt")}) } else { a } // roh
                        }
                    };
                    self.handy_geaendert = Some(get_time());
                    if let Some(h) = self.handy.as_ref() { h.stand.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
                    handy::Antwort::Json(a)
                }
            };
            let _ = b.antwort.send(antwort);
        }
        // the PC moved on by itself (day, match, a decision): the phone hears it through the state number
        if let (Some(h), Some(c)) = (self.handy.as_ref(), self.career.as_ref()) {
            let fp = (c.world.day as u64) << 32 | (c.inbox.len() as u64) << 8 | (c.unread() as u64 & 0xff);
            if handy::fingerabdruck_neu(fp) { h.stand.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
        }
        // saved two minutes after the last phone command (mobile-ansicht.md 2.8)
        if let (Some(t), Some(c)) = (self.handy_geaendert, self.career.as_ref()) {
            if get_time() - t > crate::regeln::f("handy", "speichern.nach_befehl_s") as f64 { c.save_hintergrund(true); self.handy_geaendert = None; }
        }
    }

    /// The loading card of a career start: phase, files done of all, bar; at the end into the game.
    fn start_laden(&mut self) {
        use std::sync::atomic::Ordering::Relaxed;
        let ui = &mut self.ui;
        let (phase, fertig, gesamt) = (fl27::FORT_PHASE.load(Relaxed), fl27::FORT_FERTIG.load(Relaxed), fl27::FORT_GESAMT.load(Relaxed));
        let r = Rect::new(crate::ui::breite() / 2.0 - 330.0, hoehe() / 2.0 - 110.0, 660.0, 220.0);
        ui.card_titled(r, crate::inhalt::t("ui.main.laden.titel"), Theme::akzent());
        let schritte = self.start_lauf.as_ref().map(|l| l.schritte.as_slice()).unwrap_or_default();
        ui.text_semi(crate::inhalt::t(&format!("ui.main.laden.phase.{phase}")), r.x + 24.0, r.y + 80.0, 18.0, Theme::text());
        if let Some(i) = schritte.iter().position(|&x| x == phase) { ui.text_right(&crate::tf!("ui.main.laden.schritt", i + 1, schritte.len()), r.x + r.w - 24.0, r.y + 80.0, 15.0, Theme::text2()); }
        let b = r.w - 48.0;
        ui.bar(r.x + 24.0, r.y + 104.0, b, 16.0, (fertig as f32 / gesamt.max(1) as f32).min(1.0), Theme::akzent());
        // no known length: a piece going to and fro, never a bar that looks nearly done
        if gesamt == 0 { rrect(r.x + 24.0 + b * 0.8 * (0.5 - 0.5 * (get_time() as f32 * 1.6).cos()), r.y + 104.0, b * 0.2, 16.0, 8.0, Theme::akzent()); }
        if gesamt > 0 { let k = if phase == fl27::FORT_TAGE { "ui.main.laden.tage" } else { "ui.main.laden.dateien" }; ui.text(&crate::tf!(k, fertig.min(gesamt), gesamt), r.x + 24.0, r.y + 150.0, 15.0, Theme::text2()); }
        if phase <= 3 { ui.paragraph(crate::inhalt::t("ui.main.laden.hinweis"), r.x + 24.0, r.y + 176.0, 14.0, r.w - 48.0, Theme::text2()); }
        let fertig_ = match self.start_lauf.as_ref().map(|l| l.rx.try_recv()) {
            Some(Ok(x)) => x,
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => { self.start_lauf = None; self.start.error = crate::tf!("ui.main.laden.fehler", "?"); return; }
            _ => return,
        };
        self.start_lauf = None;
        let (start, welt, r) = fertig_;
        (self.start, self.template) = (*start, welt);
        match r {
            Ok(c) => {
                self.start.ml = None;
                self.start.saves = game::list_saves();
                self.last_inbox = c.inbox.len();
                let ohne = c.fired;
                self.career = Some(*c);
                self.screen = Screen::Game;
                self.v = View::new();
                if ohne { self.v.go(Page::Posteingang); }
                self.ui.play(crate::id("titel"));
            }
            // nothing half done stays: back to the start page as it was, with the reason
            Err(e) => {
                fl27::log(&format!("Karrierestart fehlgeschlagen: {e}")); // roh
                self.start.error = crate::tf!("ui.main.laden.fehler", e);
            }
        }
    }
    /// A new career from the start page's choices.
    fn start_neu(&mut self) {
        let s = &self.start;
        let tage = match s.modus { 1 => matches!(s.live, Some(Ok(_))), 2 => s.szenario.is_some(), _ => false };
        let schritte = [(s.laender_wahl && s.welt.is_some()).then_some(fl27::FORT_WELT), Some(fl27::FORT_AUFBAU), tage.then_some(fl27::FORT_TAGE)].into_iter().flatten()
            .chain(if s.welt.is_some() { 0..4 } else { 0..0 }).chain([fl27::FORT_SPEICHERN]).collect();
        self.start_beginnen(schritte, |s, w| karriere_bauen(s, w.ok_or("?")?));
    }
    /// Everything after the click on "start career" in the background (Fabian 23.12.: the window stood still for six
    /// minutes): `bauen` makes the career, then the world's backup, its own database and the first save. `schritte`:
    /// the phases of the loading card this start goes through, in their order.
    fn start_beginnen(&mut self, schritte: Vec<usize>, bauen: impl FnOnce(&StartState, Option<World>) -> Result<Career, String> + Send + 'static) {
        fl27::fort(schritte[0], 0);
        self.start.error.clear();
        let start = std::mem::replace(&mut self.start, StartState::neu(String::new()));
        let welt = self.template.take();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| bauen(&start, welt.clone()).and_then(start_fertigstellen)));
            let r = r.unwrap_or_else(|p| Err(p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|x| x.to_string())).unwrap_or_default()));
            let welt = if r.is_ok() { None } else { welt }; // a started career has its own world
            let _ = tx.send((Box::new(start), welt, r.map(Box::new)));
        });
        self.start_lauf = Some(StartLauf { rx, schritte });
    }
    /// The start picture for a moment; a click or a key goes on at once. CALCIOM_PAGE=splash holds it (preview).
    fn splash(&mut self) {
        let Screen::Splash(t0) = self.screen else { return };
        let jetzt = get_time() as f32;
        if t0 < 0.0 { self.screen = Screen::Splash(jetzt); }
        let halten = std::env::var("CALCIOM_PAGE").as_deref() == Ok(crate::id("splash"));
        let t = if halten { 1.4 } else { jetzt - t0.max(0.0) };
        let taste = self.ui.clicked || self.ui.key_enter || is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Space);
        if !halten && t0 >= 0.0 && (t >= crate::marke::DAUER || (t > 0.3 && taste)) { self.screen = Screen::Start; return; }
        crate::marke::startbild(t);
    }
    fn start_screen(&mut self) {
        if self.start_lauf.is_some() { return self.start_laden(); }
        if let Some(rx) = &self.ladend {
            match rx.try_recv() {
                Ok(Ok(c)) => {
                    // an older save gets its card for the list now (club, place, next match)
                    if game::save_info(&c.save_path()).is_none_or(|i| i.get(crate::id("id")).is_none()) { let _ = std::fs::write(c.save_path().with_extension(crate::id("info")), c.info_karte().to_string()); }
                    self.ladend = None; self.last_inbox = c.inbox.len();
                    self.career = Some(c); self.screen = Screen::Game; self.v = View::new(); return; }
                Ok(Err(e)) => { self.ladend = None; self.start.error = crate::tf!("ui.main.spielstand_nicht_lesbar", e); }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { self.ladend = None; }
                Err(_) => { pages::arbeitet(&mut self.ui, crate::inhalt::t("ui.arbeitet.laden"), true); return; }
            }
        }
        let ui = &mut self.ui;
        // a newer release on GitHub: a banner with a button to its page
        if let Some(Some((tag, url, beta))) = update::NEUER.get() {
            let r = Rect::new(screen_width() - 520.0, 24.0, 490.0, 52.0);
            rrect(r.x, r.y, r.w, r.h, 10.0, alpha(Theme::akzent(), 0.18));
            let tag = if *beta { crate::tf!("ui.update.beta", tag) } else { tag.clone() };
            ui.text_semi(&crate::tf!("ui.update.neu", tag, update::VERSION), r.x + 16.0, r.y + 32.0, 16.0, Theme::text());
            if ui.button(Rect::new(r.x + r.w - 130.0, r.y + 10.0, 118.0, 32.0), crate::inhalt::t("ui.update.ansehen"), true) { update::oeffnen(url); }
        }
        // the packs of the setup come before a new career (Fabian 23.12.)
        let einrichtung = crate::pakete::einrichtung_offen();
        let s = &mut self.start;
        if einrichtung { ui.fokus_seite("start/pakete".into(), vec2(600.0, 520.0)); } else { ui.fokus_seite(format!("start/{}", s.step), vec2(560.0, 260.0)); } // roh
        // background stripes
        for i in 0..14 { let x = 600.0 + i as f32 * 70.0; draw_triangle(vec2(x, hoehe()), vec2(x + 260.0, 0.0), vec2(x + 300.0, 0.0), alpha(Theme::akzent(), 0.03)); }
        crate::marke::wortmarke(60.0, 44.0, 340.0, Theme::dark(), 1.0);
        ui.text_semi(crate::inhalt::t("ui.main.calcio_management_fussball"), 62.0, 176.0, 18.0, Theme::akzent());
        // left: continue
        let lr = Rect::new(60.0, 190.0, 420.0, (crate::ui::hoehe() - 220.0).max(650.0));
        ui.card_titled(lr, crate::inhalt::t("ui.main.karriere_fortsetzen"), Theme::akzent());
        if s.saves.is_empty() { ui.text(crate::inhalt::t("ui.main.noch_keine_karriere_gespeichert"), lr.x + 16.0, lr.y + 60.0, 18.0, Theme::text2()); }
        let mut load: Option<std::path::PathBuf> = None;
        // Karrieren verwalten (Punkt 6): club and date of each career, its backups, deleting with a question first
        let mut y = lr.y + 44.0;
        let mut neu_offen = s.offen.clone();
        let mut frage = s.loeschen.clone();
        for p in s.saves.iter().take(10) {
            let info = game::save_info(p).unwrap_or_default();
            // the card with crest, place and next match where the save has written it (Fabian 21.12.), else the plain line
            let karte = info.get(crate::id("id")).is_some();
            let hoch = if karte { 92.0 } else { 56.0 };
            if y + hoch > lr.y + lr.h - 8.0 { break; }
            let r = Rect::new(lr.x + 12.0, y, lr.w - 24.0, hoch);
            let haupt = Rect::new(r.x, r.y, r.w - 120.0, r.h);
            rrect(r.x, r.y, r.w, r.h, 6.0, if ui.hover(haupt) { Theme::ueberlagerung() } else { Theme::erhoehung() });
            if karte { draw_rectangle(r.x, r.y, 4.0, r.h, ui::hex(info["c1"].as_u64().unwrap_or(0) as u32)); }
            let n = p.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            let (verein, datum) = (info["verein"].as_str().unwrap_or(""), info["datum"].as_str().unwrap_or(""));
            if karte { karriere_karte(ui, r, &info, &n); } else {
            ui.text_semi(&ui.fit(&n, 18.0, r.w - 140.0), r.x + 14.0, r.y + 24.0, 18.0, Theme::text());
            let unter = if verein.is_empty() { String::new() } else { crate::tf!("ui.karrieren.zeile", verein, datum) };
            ui.text(&ui.fit(&unter, 13.0, r.w - 140.0), r.x + 14.0, r.y + 44.0, 13.0, Theme::text2());
            }
            if ui.hit(haupt) { load = Some(p.clone()); }
            let sich = game::sicherungen(p);
            if !sich.is_empty() && ui.button(Rect::new(r.x + r.w - 112.0, r.y + 14.0, 70.0, 28.0), crate::inhalt::t("ui.karrieren.sicherungen"), s.offen.as_ref() == Some(p)) {
                neu_offen = if s.offen.as_ref() == Some(p) { None } else { Some(p.clone()) };
            }
            if ui.button(Rect::new(r.x + r.w - 36.0, r.y + 14.0, 28.0, 28.0), "×", false) { frage = Some(p.clone()); }
            y += hoch + 6.0;
            if s.offen.as_ref() == Some(p) {
                for b in sich {
                    if y + 30.0 > lr.y + lr.h - 8.0 { break; }
                    let rb = Rect::new(r.x + 24.0, y, r.w - 24.0, 28.0);
                    rrect(rb.x, rb.y, rb.w, rb.h, 6.0, if ui.hover(rb) { Theme::ueberlagerung() } else { Theme::grund_tief() });
                    let bn = b.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
                    // the time in full on the right: several weeks are often played within an hour
                    let wann = game::dateizeit(&b).unwrap_or_default();
                    let bw = ui.measure(&wann, 13.0);
                    ui.text_right(&wann, rb.x + rb.w - 10.0, rb.y + 19.0, 13.0, Theme::text2());
                    ui.text(&ui.fit(&bn, 13.0, rb.w - 32.0 - bw), rb.x + 10.0, rb.y + 19.0, 13.0, Theme::text2());
                    if ui.hit(rb) { load = Some(b.clone()); }
                    y += 32.0;
                }
            }
        }
        s.offen = neu_offen;
        // the question before deleting: the career goes to the bin folder, nothing is lost for good
        if let Some(p) = frage.clone() {
            let q = Rect::new(lr.x + 12.0, lr.y + lr.h - 150.0, lr.w - 24.0, 140.0);
            ui.fokus_nur(q);
            rrect(q.x, q.y, q.w, q.h, 10.0, Theme::problem());
            rrect(q.x + 2.0, q.y + 2.0, q.w - 4.0, q.h - 4.0, 9.0, Theme::flaeche());
            let n = p.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            ui.text_semi(&ui.fit(&crate::tf!("ui.karrieren.frage", n), 17.0, q.w - 28.0), q.x + 14.0, q.y + 30.0, 17.0, Theme::text());
            ui.paragraph(crate::inhalt::t("ui.karrieren.frage_text"), q.x + 14.0, q.y + 54.0, 13.0, q.w - 28.0, Theme::text2());
            if ui.button(Rect::new(q.x + 14.0, q.y + q.h - 44.0, 150.0, 32.0), crate::inhalt::t("ui.karrieren.ja_loeschen"), false) {
                match game::karriere_wegwerfen(&p) { Ok(()) => { s.saves = game::list_saves(); s.error.clear(); } Err(e) => s.error = e }
                frage = None;
            }
            if ui.button(Rect::new(q.x + 174.0, q.y + q.h - 44.0, 150.0, 32.0), crate::inhalt::t("ui.karrieren.behalten"), true) { frage = None; }
        }
        s.loeschen = frage;
        // right: new career wizard
        let rr = Rect::new(510.0, 190.0, (crate::ui::breite() - 540.0).max(830.0), (crate::ui::hoehe() - 220.0).max(650.0));
        if einrichtung { pages::optionen::einrichtung(ui, rr); } else { ui.card_titled(rr, crate::inhalt::t("start.neu"), Theme::gold()); }
        // the mode first, then the world (Fabian 21.12.)
        let steps = [crate::inhalt::t("start.schritt_modus"), crate::inhalt::t("ui.main.1_welt"), crate::inhalt::t("ui.main.2_verein"), crate::inhalt::t("ui.main.3_trainer"), crate::inhalt::t("ui.main.4_start")];
        let jetzt = if s.step == MODUS { 0 } else { s.step + 1 };
        for (i, t) in steps.iter().enumerate().filter(|_| !einrichtung) {
            let sw = (rr.w - 214.0) / steps.len() as f32;
            let x = rr.x + 200.0 + i as f32 * sw;
            ui.text_semi(&ui.fit(t, 17.0, sw - 12.0), x, rr.y + 26.0, 17.0, if i == jetzt { Theme::akzent() } else { Theme::gedaempft() });
            // how far the wizard is
            draw_rectangle(x, rr.y + 34.0, sw - 12.0, 3.0, if i <= jetzt { Theme::akzent() } else { Theme::linie() });
        }
        let mut start_new = false;
        let mut ml_start = false;
        let mut start_felder: Vec<pages::Auswahl> = vec![];
        match s.step {
            _ if einrichtung => {}
            MODUS => if let Some(m) = modus_wahl(ui, Rect::new(rr.x + 20.0, rr.y + 60.0, rr.w - 40.0, rr.h - 80.0)) { s.modus = m; s.step = 0; s.live = None; },
            0 => {
                // Schritt 1: Welt-Ordner wählen und prüfen (Übergabe Daten §7)
                ui.paragraph(crate::inhalt::t("ui.main.waehle_die_fl_welt_auf"), rr.x + 20.0, rr.y + 70.0, 17.0, rr.w - 40.0, Theme::text2());
                let mut pick: Option<std::path::PathBuf> = None;
                let welten = pesdb::welten(&fl27::sider());
                for (k, w) in welten.iter().take(6).enumerate() {
                    let r = Rect::new(rr.x + 20.0 + (k % 3) as f32 * 266.0, rr.y + 120.0 + (k / 3) as f32 * 50.0, 256.0, 42.0);
                    if ui.button(r, &fl27::welt_name(w), false) { pick = Some(w.clone()); }
                }
                // beta 23.11.: the FL27 folder was not found on every PC and a path could not be pasted
                if welten.is_empty() { ui.paragraph(&crate::tf!("ui.main.ordner_nicht_gefunden", fl27::spielordner().display()), rr.x + 20.0, rr.y + 124.0, 15.0, rr.w - 40.0, Theme::achtung()); }
                // without an extracted world: the game's own database from its CPK files (in the background)
                if fl27::sider().is_dir() && welten.iter().all(|w| fl27::welt_name(w) != pesdb::CPK_WELT) {
                    let laeuft = CPK_LESEN.lock().unwrap().is_some();
                    let y = if welten.is_empty() { rr.y + 184.0 } else { rr.y + 220.0 - 44.0 };
                    if welten.len() <= 3 {
                        ui.text(crate::inhalt::t(if laeuft { "ui.main.aus_cpk_laeuft" } else { "ui.main.aus_cpk_hinweis" }), rr.x + 20.0, y + 26.0, 14.0, Theme::text2());
                        if !laeuft && ui.button(Rect::new(rr.x + rr.w - 400.0, y + 4.0, 380.0, 36.0), crate::inhalt::t("ui.main.aus_cpk"), false) { cpk_starten(); }
                    }
                }
                let fertig = CPK_LESEN.lock().unwrap().as_ref().and_then(|rx| rx.try_recv().ok());
                let aus_cpk = matches!(fertig, Some(Ok(_))); // its world failing must not start the CPK read again (endless loop)
                if let Some(r) = fertig { *CPK_LESEN.lock().unwrap() = None; match r { Ok(w) => pick = Some(w), Err(e) => { s.error = e; fl27::log(&s.error); } } }
                let ir = Rect::new(rr.x + 20.0, rr.y + 236.0, rr.w - 340.0, 40.0);
                if ui.hit(ir) { s.db_focus = true; }
                let f = s.db_focus;
                ui.input_max(ir, &mut s.db_path, f, crate::inhalt::t("ui.main.pfad_zu_einem_welt_ordner"), 300);
                if ui.button(Rect::new(rr.x + rr.w - 310.0, rr.y + 236.0, 140.0, 40.0), crate::inhalt::t("ui.main.durchsuchen"), false) { *ORDNER_DIALOG.lock().unwrap() = Some(fl27::ordner_dialog("SP Football Life 2027")); }
                if ui.button(Rect::new(rr.x + rr.w - 160.0, rr.y + 236.0, 140.0, 40.0), crate::inhalt::t("gm.in.pruefen"), false) { pick = Some(s.db_path.trim().trim_matches('"').into()); }
                let gewaehlt = ORDNER_DIALOG.lock().unwrap().as_ref().and_then(|rx| rx.try_recv().ok());
                if let Some(g) = gewaehlt { *ORDNER_DIALOG.lock().unwrap() = None; if let Some(p) = g { s.db_path = p.display().to_string(); pick = Some(p); } }
                // the game folder (or SiderAddons / livecpk) instead of a world: remember it and list its worlds
                if let Some(p) = pick.clone().filter(|p| pesdb::ableiten(p).is_none()) {
                    if let Some(g) = fl27::spielordner_aus(p.as_path()) {
                        fl27::spielordner_setzen(&g);
                        fl27::log(&format!("Spielordner gewählt: {}", g.display()));
                        let w = pesdb::welten(&fl27::sider());
                        // Reddit 25.11.: SiderAddons without an extracted world → straight to the game's CPK files
                        if w.is_empty() && CPK_LESEN.lock().unwrap().is_none() { s.error = crate::inhalt::t("ui.main.keine_welt_cpk").into(); cpk_starten(); }
                        pick = if w.len() == 1 { w.first().cloned() } else { if !w.is_empty() { s.error.clear(); } None };
                    }
                }
                if let Some(p) = pick {
                    if let Some((g, _)) = pesdb::ableiten(&p) { if g.join(fl27::EXE).is_file() || g.join("SiderAddons").is_dir() { fl27::spielordner_setzen(&g); } } // roh
                    match pesdb::ableiten(&p).ok_or_else(|| crate::inhalt::t("ui.main.dieser_pfad_liegt_in_keinem").to_string())
                        .and_then(|(_, w)| pesdb::pruefen(&w).map(|_| w))
                        .and_then(|w| World::from_pesdb(&w.join("common/etc/pesdb"), 7).map(|x| (w, x))) {
                        Ok((w, world)) => {
                            let ini = std::fs::read_to_string(fl27::sider().join("sider.ini")).unwrap_or_default();
                            let name = fl27::welt_name(&w);
                            let aktiv = ini.lines().any(|l| l.trim_start().starts_with("cpk.root") && l.contains(&format!("\\{name}")));
                            s.welt_info = crate::tf!("ui.main.ligen_vereine_spieler_in_den", name, world.leagues.len(), world.clubs.len(), world.players.iter().filter(|p| p.team >= 0).count(), world.players.iter().filter(|p| p.team < 0).count(), if aktiv { crate::inhalt::t("ui.main.die_welt_ist_in_sider") } else { crate::inhalt::t("ui.main.die_welt_ist_in_sider_2") });
                            let (paare, unklar) = world.zweite_erkennen();
                            s.paare = paare.iter().map(|(z, e)| format!("{} → {}", world.clubs[*z].name, world.clubs[*e].name)).collect();
                            s.unklar = unklar.iter().map(|(z, t)| format!("{}: {t}", world.clubs[*z].name)).collect();
                            // the field names the folder in use, also when it came from a button
                            s.db_path = w.display().to_string();
                            s.welt = Some(w);
                            self.template = Some(world);
                            s.error.clear();
                            ui.play(crate::id("bestaetigt"));
                        }
                        // a livecpk folder that is no extracted world (e.g. "no Competition.bin"): read the CPK files instead
                        Err(e) if !aus_cpk && pesdb::ableiten(&p).is_some() && fl27::sider().is_dir() && CPK_LESEN.lock().unwrap().is_none() => { fl27::log(&e); s.error = crate::inhalt::t("ui.main.keine_welt_cpk").into(); cpk_starten(); }
                        Err(e) => { s.error = e; ui.play(crate::id("fehler")); }
                    }
                }
                ui.paragraph(&s.error, rr.x + 20.0, rr.y + 300.0, 16.0, rr.w - 40.0, Theme::problem());
                if !s.welt_info.is_empty() {
                    let mut y = ui.paragraph(&s.welt_info, rr.x + 20.0, rr.y + 330.0, 17.0, rr.w - 40.0, Theme::gut()) + 10.0;
                    // second teams found by name (Team.bin has no field for the parent club)
                    let liste = if s.paare.is_empty() { crate::inhalt::t("ui.wort.keine").to_string() } else { s.paare.iter().take(6).cloned().collect::<Vec<_>>().join(", ") + if s.paare.len() > 6 { " …" } else { "" } };
                    y = ui.paragraph(&crate::tf!("ui.main.zweite_mannschaften_erkannt", s.paare.len(), liste), rr.x + 20.0, y, 15.0, rr.w - 40.0, Theme::text2()) + 6.0;
                    for u in s.unklar.iter().take(3) { y = ui.paragraph(&crate::tf!("ui.main.bitte_pruefen", u), rr.x + 20.0, y, 15.0, rr.w - 40.0, Theme::achtung()) + 2.0; }
                }
                // or a Master League save of FL27 as the start (Fabian 26.11.): choose, look at it, start; the save is only read.
                // Part of the normal career (the live and challenge starts take the world's squads)
                if s.modus == 0 {
                // the saves found on this computer as buttons (Fabian 26.11.: the file dialog did not get him there)
                if s.ml_liste.is_none() {
                    let l = mlimport::gefundene();
                    // club and date of each found save, read in the background (Fabian 26.11.)
                    let k = l.clone();
                    std::thread::spawn(move || for p in k.into_iter().take(3) { if let Some(n) = mlimport::kurz(&p) { ML_NAMEN.lock().unwrap().insert(p, n); } });
                    s.ml_liste = Some(l);
                }
                let gefunden = s.ml_liste.clone().unwrap_or_default();
                let mut gewaehlt = ML_DIALOG.lock().unwrap().as_ref().and_then(|rx| rx.try_recv().ok());
                if gewaehlt.is_some() { *ML_DIALOG.lock().unwrap() = None; }
                let yb = rr.y + rr.h - 112.0;
                let bw = (rr.w - 60.0) / 3.0;
                for (k, p) in gefunden.iter().take(3).enumerate() {
                    // "Sunderland AFC · 09.05.2027", until it is read the file and its folder without the word "save"
                    let ordner = p.parent().and_then(|d| d.file_name()).map(|x| x.to_string_lossy().trim_start_matches(crate::id("save")).trim_start_matches('_').to_string()).unwrap_or_default();
                    let name = ML_NAMEN.lock().unwrap().get(p).cloned().unwrap_or_else(|| format!("{} · {}", p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default(), if ordner.is_empty() { crate::id("FL27") } else { &ordner })); // roh
                    let r = Rect::new(rr.x + 20.0 + k as f32 * (bw + 10.0), yb - 48.0, bw, 40.0);
                    if ui.button(r, &ui.fit(&name, 14.0, r.w - 16.0), false) && ML_LESEN.lock().unwrap().is_none() { gewaehlt = Some(Some(p.clone())); }
                }
                if let Some(g) = gewaehlt {
                    if let Some(p) = g {
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || { let _ = tx.send(mlimport::lesen(&p).and_then(|st| { let (w, n) = mlimport::welt_waehlen(&st)?; let v = mlimport::vorschau(&st, &w, n); Ok((st, w, v)) })); });
                        *ML_LESEN.lock().unwrap() = Some(rx);
                    }
                }
                let gelesen = ML_LESEN.lock().unwrap().as_ref().and_then(|rx| rx.try_recv().ok());
                if let Some(r) = gelesen { *ML_LESEN.lock().unwrap() = None; match r { Ok(x) => { s.ml = Some(x); s.error.clear(); } Err(e) => { fl27::log(&e); s.error = e; } } }
                let laeuft = ML_LESEN.lock().unwrap().is_some();
                ui.text(crate::inhalt::t(if gefunden.is_empty() { "ui.mlimport.hinweis" } else { "ui.mlimport.gefunden" }), rr.x + 20.0, if gefunden.is_empty() { yb + 26.0 } else { yb - 58.0 }, 15.0, Theme::text2());
                if ui.button(Rect::new(rr.x + rr.w - 320.0, yb, 300.0, 40.0), crate::inhalt::t(if laeuft { "ui.mlimport.liest" } else { "ui.mlimport.waehlen" }), false) && !laeuft && ML_DIALOG.lock().unwrap().is_none() { *ML_DIALOG.lock().unwrap() = Some(fl27::datei_dialog(false)); }
                if let Some((_, _, text)) = s.ml.as_ref() {
                    let pr = Rect::new(rr.x + 20.0, rr.y + 290.0, rr.w - 40.0, rr.h - 290.0 - 184.0);
                    rrect(pr.x, pr.y, pr.w, pr.h, 10.0, Theme::gold());
                    rrect(pr.x + 2.0, pr.y + 2.0, pr.w - 4.0, pr.h - 4.0, 9.0, Theme::flaeche());
                    ui.paragraph(text, pr.x + 16.0, pr.y + 28.0, 15.0, pr.w - 32.0, Theme::text());
                    if ui.button_gold(Rect::new(pr.x + 16.0, pr.y + pr.h - 54.0, 300.0, 42.0), crate::inhalt::t("ui.mlimport.start")) {
                        ml_start = true;
                    }
                    if ui.button(Rect::new(pr.x + 330.0, pr.y + pr.h - 54.0, 140.0, 42.0), crate::inhalt::t("ui.mlimport.abbrechen"), false) { s.ml = None; }
                }
                }
                if ui.button(Rect::new(rr.x + 330.0, rr.y + rr.h - 56.0, 110.0, 44.0), crate::inhalt::t("karrieren.zurueck"), false) { s.step = MODUS; s.ml = None; }
                if self.template.is_some() && s.welt.is_some() && ui.button_gold(Rect::new(rr.x + rr.w - 220.0, rr.y + rr.h - 56.0, 200.0, 44.0), crate::inhalt::t("ui.wort.gross_weiter")) { s.step = 1; s.such_focus = true; s.index = None; }
                if ui.button(Rect::new(rr.x + 20.0, rr.y + rr.h - 56.0, 300.0, 44.0), crate::inhalt::t("ui.main.eingebaute_probewelt"), false) { self.template = Some(Self::builtin_world()); s.welt = None; s.step = 1; s.such_focus = true; s.index = None; }
            }
            1 => {
                let w = self.template.as_ref().unwrap();
                // right: the chosen (or marked) club with its map; the lists below use the left part
                let ganz = rr;
                // once per world and scale: the big world has 130,000 players
                if s.index.is_none() || s.staerken.0 != wertung::skala() || s.staerken.1.len() != w.clubs.len() { s.staerken = (wertung::skala(), (0..w.clubs.len()).map(|c| wertung::verein(w, c)).collect()); }
                let pw = (ganz.w * 0.34).clamp(380.0, 560.0);
                let info = Rect::new(ganz.x + ganz.w - pw - 8.0, ganz.y + 92.0, pw, ganz.h - 92.0 - 70.0);
                let zeigen = s.team.or_else(|| if s.such.trim().is_empty() { None } else { w.suche(s.index.as_ref()?, &s.such, s.f_land.as_deref(), s.f_liga).get(s.treffer).copied() }).unwrap_or_else(|| w.leagues[s.league.min(w.leagues.len() - 1)].teams.iter().copied().max_by(|a, b| s.staerken.1[*a].total_cmp(&s.staerken.1[*b])).unwrap_or(0));
                let (mut zoom, mut off) = (s.karte_zoom, s.karte_off);
                // an open list lies over the map: click and wheel are the list's
                let (klick, rad) = (ui.clicked, ui.wheel);
                if self.v.auswahl.is_some() { (ui.clicked, ui.wheel) = (false, 0.0); }
                if let Some(k) = verein_info(ui, info, w, zeigen, &mut zoom, &mut off) { if w.erste_von(k).is_none() { s.team = Some(k); } }
                if self.v.auswahl.is_some() { (ui.clicked, ui.wheel) = (klick, rad); }
                s.karte_zoom = zoom; s.karte_off = off;
                if s.index.is_none() { s.index = Some(w.such_index()); s.f_land = None; s.f_liga = None; s.league = s.league.min(w.leagues.len() - 1); }
                // search field and filters (country, league, all) on top
                let y0 = rr.y + 44.0;
                let fr = Rect::new(rr.x + 14.0, y0, 260.0, 36.0);
                if ui.hit(fr) { s.such_focus = true; }
                let alt = s.such.clone();
                // an open list takes the keys
                let zu = self.v.auswahl.is_none();
                let enter = ui.input(fr, &mut s.such, s.such_focus && zu, crate::inhalt::t("ui.main.verein_liga_oder_land_suchen"));
                if zu && !s.such.is_empty() && is_key_pressed(KeyCode::Escape) { s.such.clear(); }
                if s.such != alt { s.suche_geaendert(); }
                let laender = nationen::liga_laender(w);
                let ligen: Vec<usize> = (0..w.leagues.len()).filter(|&l| s.f_land.as_deref().map_or(true, |x| w.leagues[l].land == x)).collect();
                let li = s.f_land.as_deref().and_then(|x| laender.iter().position(|l| *l == x));
                // first the country, then its league, each a list with search (Fabian 23.11.); "all" on top
                let gi = s.f_liga.and_then(|x| ligen.iter().position(|l| *l == x));
                let alle = crate::inhalt::t("ui.wort.alle").to_string();
                start_felder = vec![
                    pages::Auswahl { r: Rect::new(rr.x + 284.0, y0, 190.0, 36.0), titel: crate::inhalt::t("ui.wettbewerbe.land").into(), items: std::iter::once(alle.clone()).chain(laender.iter().map(|x| nationen::anzeige(x))).collect(), sel: li.map_or(0, |i| i + 1) },
                    pages::Auswahl { r: Rect::new(rr.x + 484.0, y0, 210.0, 36.0), titel: crate::inhalt::t("ui.wettbewerbe.wettbewerb").into(), items: std::iter::once(alle).chain(ligen.iter().map(|&l| w.leagues[l].anzeige())).collect(), sel: gi.map_or(0, |i| i + 1) },
                ];
                match pages::auswahl_vorher(ui, &mut self.v, &start_felder) {
                    Some((0, i)) => s.land_waehlen(w, i.checked_sub(1).map(|i| laender[i].clone())),
                    Some((_, i)) => match i.checked_sub(1) { Some(i) => s.liga_waehlen(ligen[i]), None => s.f_liga = None },
                    None => {}
                }
                if self.v.auswahl.is_some() { ui.wheel = 0.0; }
                if ui.button(Rect::new(rr.x + 704.0, y0, 112.0, 36.0), crate::inhalt::t("suche.gruppe.alle"), s.f_land.is_none() && s.f_liga.is_none()) { s.land_waehlen(w, None); }
                // below the filter row the lists keep left of the club card
                let rr = Rect::new(ganz.x, ganz.y, ganz.w - pw - 12.0, ganz.h);
                let top = y0 + 48.0;
                let hoehe = rr.h - 44.0 - 48.0 - 70.0;
                if !s.such.trim().is_empty() {
                    // hits: crest, club, league, country, strength word; arrows move the mark, Enter takes it
                    let t = w.suche(s.index.as_ref().unwrap(), &s.such, s.f_land.as_deref(), s.f_liga);
                    if t.is_empty() {
                        ui.paragraph(crate::inhalt::t("ui.main.kein_verein_gefunden_pruefe_die"), rr.x + 20.0, top + 30.0, 18.0, rr.w - 40.0, Theme::text2());
                    } else {
                        if is_key_pressed(KeyCode::Down) { s.treffer = (s.treffer + 1).min(t.len() - 1); }
                        if is_key_pressed(KeyCode::Up) { s.treffer = s.treffer.saturating_sub(1); }
                        s.treffer = s.treffer.min(t.len() - 1);
                        if enter && w.erste_von(t[s.treffer]).is_none() { s.team = Some(t[s.treffer]); }
                        let rh = 40.0;
                        let vis = (hoehe / rh) as usize;
                        let ab = s.treffer.saturating_sub(vis - 1);
                        for (k, &c) in t.iter().enumerate().skip(ab).take(vis) {
                            let r = Rect::new(rr.x + 14.0, top + (k - ab) as f32 * rh, rr.w - 28.0, rh - 4.0);
                            let sel = s.team == Some(c);
                            rrect(r.x, r.y, r.w, r.h, 6.0, if sel { alpha(Theme::akzent(), 0.2) } else if k == s.treffer || ui.hover(r) { Theme::ueberlagerung() } else { Theme::erhoehung() });
                            let cl = &w.clubs[c];
                            let lg = &w.leagues[cl.league];
                            ui.club_crest(r.x + 20.0, r.y + r.h / 2.0, 14.0, cl.id, hex(cl.c1), &cl.short);
                            let nm = ui.fit(&cl.name, 17.0, 260.0);
                            let erste = w.erste_von(c);
                            ui.text_semi(&nm, r.x + 44.0, r.y + 25.0, 17.0, if erste.is_some() { Theme::gedaempft() } else { Theme::text() });
                            let ln = ui.fit(&erste.map(|e| crate::tf!("ui.main.gehoert_zu", w.clubs[e].name)).unwrap_or_else(|| lg.anzeige()), 15.0, 220.0);
                            // narrow list (club card beside it): club and league only
                            let breit = r.w >= 780.0;
                            let ln = if breit { ln } else { ui.fit(&ln, 15.0, r.w - 320.0 - 10.0) };
                            ui.text(&ln, r.x + 320.0, r.y + 24.0, 15.0, Theme::text2());
                            if breit {
                                let la = ui.fit(&nationen::anzeige(&lg.land), 15.0, 140.0);
                                ui.text(&la, r.x + 550.0, r.y + 24.0, 15.0, Theme::gedaempft());
                                ui.text(&stufe_wort(s.staerken.1[c]), r.x + 700.0, r.y + 24.0, 15.0, Theme::text2());
                            }
                            if ui.hit(r) && erste.is_none() { s.team = Some(c); s.treffer = k; }
                        }
                        ui.text(&crate::tf!("ui.main.treffer_pfeiltasten_und_enter_waehlen", t.len()), rr.x + 20.0, rr.y + rr.h - 70.0, 14.0, Theme::gedaempft());
                    }
                } else {
                    // the leagues with their overall value (mean strength of the clubs), by strength or grouped by country
                    let lw = 290.0;
                    if let Some(k) = ui.segment(Rect::new(rr.x + 14.0, top, lw, 28.0), &[crate::inhalt::t("ui.start.nach_staerke"), crate::inhalt::t("ui.start.nach_land")], s.liga_sort as usize) { s.liga_sort = k as u8; s.scroll = 0; s.liga_zeigen = true; }
                    let staerken = s.staerken.1.clone();
                    let wert = |l: usize| { let t = &w.leagues[l].teams; if t.is_empty() { 0.0 } else { t.iter().map(|&c| staerken[c]).sum::<f32>() / t.len() as f32 } };
                    let mut sortiert = ligen.clone();
                    if s.liga_sort == 0 { sortiert.sort_by(|a, b| wert(*b).partial_cmp(&wert(*a)).unwrap()); } else { sortiert.sort_by_cached_key(|&l| (world::falten(&nationen::anzeige(&w.leagues[l].land)), w.leagues[l].stufe, -(wert(l) as i32))); }
                    // rows: a country head before its leagues when grouped
                    let mut zeilen: Vec<Option<usize>> = vec![];
                    for (k, &l) in sortiert.iter().enumerate() { if s.liga_sort == 1 && (k == 0 || w.leagues[sortiert[k - 1]].land != w.leagues[l].land) { zeilen.push(None); } zeilen.push(Some(l)); }
                    let laender_kopf: Vec<String> = { let mut v = vec![]; for (k, &l) in sortiert.iter().enumerate() { if s.liga_sort == 1 && (k == 0 || w.leagues[sortiert[k - 1]].land != w.leagues[l].land) { v.push(nationen::anzeige(&w.leagues[l].land)); } } v };
                    let top_l = top + 36.0;
                    let vis = ((hoehe - 36.0) / 32.0) as usize;
                    let la = Rect::new(rr.x + 14.0, top_l, lw, hoehe - 36.0);
                    if std::mem::take(&mut s.liga_zeigen) { if let Some(k) = zeilen.iter().position(|z| *z == Some(s.league)) { if !(s.scroll..s.scroll + vis).contains(&k) { s.scroll = k.saturating_sub(vis / 2); } } }
                    let (vor, rad) = (s.scroll, controller::rollt(ui, la));
                    if rad != 0.0 { s.scroll = (s.scroll as i32 - rad.signum() as i32 * 2).clamp(0, zeilen.len().saturating_sub(vis) as i32) as usize; }
                    s.scroll = s.scroll.min(zeilen.len().saturating_sub(vis));
                    controller::liste(ui, la, vor, s.scroll, zeilen.len(), vis);
                    let mut kopf_i = zeilen.iter().take(s.scroll).filter(|z| z.is_none()).count();
                    for (k, z) in zeilen.iter().skip(s.scroll).take(vis).enumerate() {
                        let r = Rect::new(la.x, la.y + k as f32 * 32.0, lw, 30.0);
                        let Some(i) = *z else {
                            ui.text_semi(&laender_kopf.get(kopf_i).cloned().unwrap_or_default().to_uppercase(), r.x + 6.0, r.y + 22.0, 13.0, Theme::gedaempft());
                            kopf_i += 1;
                            continue;
                        };
                        if i == s.league { rrect(r.x, r.y, r.w, r.h, 4.0, alpha(Theme::akzent(), 0.18)); } else if ui.hover(r) { rrect(r.x, r.y, r.w, r.h, 4.0, Theme::erhoehung()); }
                        let zusatz = if s.liga_sort == 0 { format!("  {}", nationen::anzeige(&w.leagues[i].land)) } else { String::new() };
                        let nm = ui.fit(&format!("{}{zusatz}", w.leagues[i].anzeige()), 16.0, lw - 60.0);
                        ui.text(&nm, r.x + 10.0, r.y + 21.0, 16.0, if i == s.league { Theme::akzent() } else { Theme::text() });
                        ui.pill(r.x + r.w - 22.0, r.y + 15.0, wert(i), 34.0);
                        if ui.hit(r) { s.liga_waehlen(i); }
                    }
                    let mut ts: Vec<usize> = w.leagues[s.league].teams.clone();
                    ts.sort_by(|a, b| staerken[*b].total_cmp(&staerken[*a]).then(w.clubs[*b].level.total_cmp(&w.clubs[*a].level)));
                    let cols = (((rr.w - lw - 50.0) / 230.0) as usize).clamp(1, 3);
                    let cw = (rr.w - lw - 50.0) / cols as f32;
                    let rows = (hoehe / 54.0) as usize;
                    for (k, &t) in ts.iter().enumerate().take(rows * cols) {
                        let r = Rect::new(rr.x + lw + 30.0 + (k % cols) as f32 * cw, top + (k / cols) as f32 * 54.0, cw - 8.0, 48.0);
                        let sel = s.team == Some(t);
                        rrect(r.x, r.y, r.w, r.h, 6.0, if sel { alpha(Theme::akzent(), 0.2) } else if ui.hover(r) { Theme::ueberlagerung() } else { Theme::erhoehung() });
                        let cl = &w.clubs[t];
                        ui.club_crest(r.x + 24.0, r.y + 24.0, 16.0, cl.id, hex(cl.c1), &cl.short);
                        let nm = ui.fit(&cl.name, 16.0, r.w - 96.0);
                        // a second team belongs to its first team: shown greyed, not to be chosen
                        let erste = w.erste_von(t);
                        ui.text_semi(&nm, r.x + 48.0, r.y + 21.0, 16.0, if erste.is_some() { Theme::gedaempft() } else { Theme::text() });
                        let unter = erste.map(|e| ui.fit(&crate::tf!("ui.main.gehoert_zu", w.clubs[e].name), 13.0, r.w - 96.0)).unwrap_or_else(|| cl.goal_kind.clone());
                        ui.text(&unter, r.x + 48.0, r.y + 40.0, 13.0, Theme::gedaempft());
                        if erste.is_none() { ui.pill(r.x + r.w - 26.0, r.y + 24.0, staerken[t], 34.0); }
                        if ui.hit(r) && erste.is_none() { s.team = Some(t); }
                    }
                    if ts.len() > rows * cols { ui.text(&crate::tf!("ui.main.weitere_vereine_ueber_die_suche", ts.len() - rows * cols), rr.x + lw + 30.0, rr.y + rr.h - 70.0, 14.0, Theme::gedaempft()); }
                }
                if s.team.is_some() && ui.button_gold(Rect::new(ganz.x + ganz.w - 220.0, ganz.y + ganz.h - 56.0, 200.0, 44.0), crate::inhalt::t("ui.wort.gross_weiter")) { s.step = 2; s.ohne = false; s.coach_focus = true; s.such_focus = false; }
                // or no club at all: offers come (Fabian 23.11.)
                if ui.button(Rect::new(ganz.x + ganz.w - 600.0, ganz.y + ganz.h - 56.0, 250.0, 44.0), crate::inhalt::t("tp.ohne_knopf"), false) { s.team = None; s.ohne = true; s.step = 2; s.coach_focus = true; s.such_focus = false; }
                if ui.button(Rect::new(ganz.x + ganz.w - 340.0, ganz.y + ganz.h - 56.0, 110.0, 44.0), crate::inhalt::t("karrieren.zurueck"), false) { s.step = 0; }
            }
            2 => {
                // the coach is created here (Fabian 23.11., like FM): name, birth date, nationality, knowledge, own career, style
                let w = self.template.as_ref().unwrap();
                let t_ = crate::inhalt::t;
                if let Some(t) = s.team {
                    let cl = &w.clubs[t];
                    ui.club_crest(rr.x + 48.0, rr.y + 70.0, 26.0, cl.id, hex(cl.c1), &cl.short);
                    ui.title(&ui.fit(&cl.name, 26.0, rr.w - 120.0), rr.x + 86.0, rr.y + 76.0, 26.0, Theme::text());
                } else { ui.title(t_("tp.ohne_knopf"), rr.x + 20.0, rr.y + 76.0, 26.0, Theme::text()); }
                // nationality: the countries of the world, stepped through or searched in the open list, which takes the keys
                // and clicks first
                let laender = nationen::liga_laender(w);
                let p = &mut s.profil;
                if p.nation.is_empty() { p.nation = laender.iter().find(|l| l.as_str() == crate::id("Deutschland")).or(laender.first()).cloned().unwrap_or_default(); }
                let ni = laender.iter().position(|l| *l == p.nation).unwrap_or(0);
                start_felder = vec![pages::Auswahl { r: Rect::new(rr.x + 258.0, rr.y + 194.0, 256.0, 30.0), titel: String::new(), items: laender.iter().map(|l| nationen::anzeige(l)).collect(), sel: ni }];
                if let Some((_, i)) = pages::auswahl_vorher(ui, &mut self.v, &start_felder) { p.nation = laender[i].clone(); s.coach_focus = false; }
                let mut y = rr.y + 104.0;
                ui.text_semi(crate::inhalt::t("ui.main.dein_name_als_trainer"), rr.x + 20.0, y + 22.0, 15.0, Theme::text());
                let ir = Rect::new(rr.x + 220.0, y, 360.0, 34.0);
                if ui.hit(ir) { s.coach_focus = true; }
                let f = s.coach_focus && self.v.auswahl.is_none();
                ui.input(ir, &mut s.coach, f, crate::inhalt::t("ui.main.z_b_max_mustermann"));
                y += 46.0;
                // birth date with steppers
                ui.text_semi(t_("tp.geburt"), rr.x + 20.0, y + 20.0, 15.0, Theme::text());
                let p = &mut s.profil;
                for (k, (wert, lo, hi)) in [(p.tag as i32, 1, 31), (p.monat as i32, 1, 12), (p.jahr as i32, 1950, 2004)].into_iter().enumerate() {
                    let x = rr.x + 220.0 + k as f32 * 130.0;
                    let runter = ui.button_halten(Rect::new(x, y, 32.0, 30.0), "-");
                    ui.text_center(&wert.to_string(), x + 56.0, y + 21.0, 16.0, Theme::text());
                    let n = (wert - runter + ui.button_halten(Rect::new(x + 80.0, y, 32.0, 30.0), "+")).clamp(lo, hi);
                    match k { 0 => p.tag = n as u8, 1 => p.monat = n as u8, _ => p.jahr = n as u16 }
                }
                ui.text(&crate::tf!("tp.alter", p.alter()), rr.x + 620.0, y + 20.0, 14.0, Theme::text2());
                y += 44.0;
                ui.text_semi(t_("tp.nation"), rr.x + 20.0, y + 20.0, 15.0, Theme::text());
                let k = ui.button_halten(Rect::new(rr.x + 520.0, y, 32.0, 30.0), ">") - ui.button_halten(Rect::new(rr.x + 220.0, y, 32.0, 30.0), "<");
                if k != 0 && !laender.is_empty() { p.nation = laender[(ni as i32 + k).rem_euclid(laender.len() as i32) as usize].clone(); }
                y += 44.0;
                let reihen: [(&str, &str, u8); 3] = [("tp.vorwissen", "tp.vw", p.vorwissen), ("tp.karriere", "tp.ka", p.karriere), ("tp.stil", "tp.st", p.stil)]; // roh
                let mut neu = [p.vorwissen, p.karriere, p.stil];
                for (k, (titel, pre, sel)) in reihen.iter().enumerate() {
                    ui.text_semi(t_(titel), rr.x + 20.0, y + 12.0, 15.0, Theme::text());
                    let opts: Vec<&str> = (0..5).map(|i| crate::inhalt::t(&format!("{pre}.{i}"))).collect(); // roh
                    if let Some(x) = ui.segment(Rect::new(rr.x + 20.0, y + 22.0, rr.w - 40.0, 32.0), &opts, *sel as usize) { neu[k] = x as u8; }
                    y += 66.0;
                }
                p.vorwissen = neu[0]; p.karriere = neu[1]; p.stil = neu[2];
                let liz = p.start_lizenz();
                ui.text_semi(&crate::tf!("tp.lizenz", crate::inhalt::t(&format!("lb.lizenz.{liz}"))), rr.x + 20.0, y + 16.0, 17.0, Theme::gold()); // roh
                if (ui.button_gold(Rect::new(rr.x + rr.w - 220.0, rr.y + rr.h - 60.0, 200.0, 46.0), crate::inhalt::t("ui.wort.gross_weiter"))) && !s.coach.trim().is_empty() { s.step = 3; }
                if ui.button(Rect::new(rr.x + rr.w - 340.0, rr.y + rr.h - 60.0, 110.0, 46.0), crate::inhalt::t("karrieren.zurueck"), false) { s.step = 1; }
            }
            _ => {
                // Schritt 4: Start (Original sichern, Datenbank in den Karriere-Ordner kopieren)
                let w = self.template.as_ref().unwrap();
                // optional: match length and difficulty fixed for the whole career (FL27 gets them with the direct start),
                // first, as the open list lies over the page
                if s.welt.is_some() {
                    let t = crate::inhalt::t;
                    let mi = (0..7).position(|i| pages::minuten_stufe(i) == s.fest.0).unwrap_or(0);
                    start_felder = vec![
                        pages::Auswahl { r: Rect::new(rr.x + 470.0, rr.y + rr.h - 70.0, 165.0, 50.0), titel: t("ui.start.fest_minuten").into(), items: pages::minuten_namen(), sel: mi },
                        pages::Auswahl { r: Rect::new(rr.x + 645.0, rr.y + rr.h - 70.0, 165.0, 50.0), titel: t("ui.start.fest_sk").into(), items: pages::stufen_namen(), sel: s.fest.1 as usize },
                    ];
                    match pages::auswahl_vorher(ui, &mut self.v, &start_felder) {
                        Some((0, i)) => s.fest.0 = pages::minuten_stufe(i),
                        Some((_, i)) => s.fest.1 = i as u8,
                        None => {}
                    }
                }
                ui.paragraph(&s.error, rr.x + 470.0, rr.y + rr.h - 58.0, 13.0, rr.w - 490.0, Theme::problem());
                // the preset of the features, above the buttons in every kind of start
                {
                    let t = crate::inhalt::t;
                    let py = rr.y + rr.h - 84.0 - PRESET_H;
                    let name = |i: usize| format!("ui.preset.{}", schalter::preset_name(i)); // roh
                    ui.text_semi(t("ui.preset.start"), rr.x + 20.0, py + 20.0, 15.0, Theme::akzent());
                    if let Some(k) = ui.segment(Rect::new(rr.x + 230.0, py, rr.w - 250.0, 30.0), &(0..schalter::PRESETS.len() + self.v.eigenes_preset.is_some() as usize).map(|i| t(&name(i))).collect::<Vec<_>>(), s.preset) { s.preset = k; }
                    ui.paragraph(&format!("{} {}", t(&format!("{}.info", name(s.preset))), t("ui.preset.start_hinweis")), rr.x + 20.0, py + 48.0, 13.0, rr.w - 40.0, Theme::text2());
                }
                // a live start or a challenge (chosen in the first step)
                if s.modus != 0 {
                    let bereit = start_extra(ui, s, w, Rect::new(rr.x + 20.0, rr.y + 60.0, rr.w - 40.0, rr.h - 60.0 - 84.0 - PRESET_H));
                    if ui.button_gold(Rect::new(rr.x + 20.0, rr.y + rr.h - 70.0, 300.0, 50.0), crate::inhalt::t("ui.main.karriere_starten")) && bereit { start_new = true; }
                    if ui.button(Rect::new(rr.x + 340.0, rr.y + rr.h - 70.0, 110.0, 50.0), crate::inhalt::t("karrieren.zurueck"), false) { s.step = 2; }
                    if s.welt.is_none() { ui.paragraph(crate::inhalt::t("ui.main.die_probewelt_hat_keine_faehigkeiten"), rr.x + 470.0, rr.y + rr.h - 48.0, 15.0, rr.w - 490.0, Theme::achtung()); }
                } else {
                ui.title(crate::inhalt::t("ui.main.bereit_fuer_den_anstoss"), rr.x + 20.0, rr.y + 84.0, 34.0, Theme::text());
                let welt = s.welt.as_ref().map(|p| fl27::welt_name(p)).unwrap_or_else(|| crate::inhalt::t("ui.main.eingebaute_probewelt_2").into());
                let verein = match s.team {
                    Some(t) => { let cl = &w.clubs[t]; let farm = { let mut v = vec![]; if let Some(z) = w.zweite_von(t) { v.push(crate::tf!("ui.main.zweite_mannschaft", w.clubs[z].name)); } for p in w.partner_von(t) { v.push(crate::tf!("ui.main.farmteam", w.clubs[p].name)); } if v.is_empty() { crate::inhalt::t("ui.main.keine_zweite_mannschaft_kein_farmteam").to_string() } else { v.join(", ") } }; crate::tf!("ui.main.verein", cl.name, w.leagues[cl.league].name, farm) }
                    None => crate::inhalt::t("tp.ohne_zeile").to_string(),
                };
                if s.profil.nation.is_empty() { s.profil.nation = w.leagues.iter().map(|l| l.land.clone()).find(|l| l.as_str() == crate::id("Deutschland")).or_else(|| w.leagues.first().map(|l| l.land.clone())).unwrap_or_default(); }
                let liz = crate::inhalt::t(&format!("lb.lizenz.{}", s.profil.start_lizenz())); // roh
                let lines = [crate::tf!("training.trainer_ist", s.coach.trim()), crate::tf!("tp.zusammenfassung", nationen::anzeige(&s.profil.nation), s.profil.alter(), liz), verein, crate::tf!("ui.main.welt", welt),
                    if s.welt.is_some() { crate::inhalt::t("ui.main.beim_start_sichert_pes_m").into() } else { crate::inhalt::t("ui.main.die_probewelt_hat_keine_faehigkeiten").into() }];
                let mut y = rr.y + 118.0;
                for l in lines { y = ui.paragraph(&l, rr.x + 20.0, y, 17.0, rr.w - 40.0, Theme::text()) + 6.0; }
                // without a club: where the offers may come from
                if s.ohne {
                    ui.text_semi(crate::inhalt::t("tp.angebote_aus"), rr.x + 20.0, y + 16.0, 15.0, Theme::akzent());
                    let modi = [crate::inhalt::t("tp.modus.0"), crate::inhalt::t("tp.modus.1"), crate::inhalt::t("tp.modus.2")];
                    if let Some(k) = ui.segment(Rect::new(rr.x + 20.0, y + 26.0, rr.w - 40.0, 30.0), &modi, s.angebot_modus) { s.angebot_modus = k; }
                    y += 66.0;
                    if s.angebot_modus == 2 {
                        // up to three leagues, top divisions first
                        let mut ls: Vec<usize> = (0..w.leagues.len()).collect();
                        let st = |l: usize| if w.leagues[l].stufe == 0 { 99 } else { w.leagues[l].stufe };
                        ls.sort_by_cached_key(|&l| (st(l), world::falten(&nationen::anzeige(&w.leagues[l].land)), w.leagues[l].name.clone()));
                        let liste = Rect::new(rr.x + 20.0, y, rr.w - 40.0, (rr.y + rr.h - 80.0 - PRESET_H - y).min(if s.welt.is_none() { f32::MAX } else if s.laender_wahl { 60.0 } else { 120.0 }));
                        let (vor, rad) = (s.ligen_scroll, controller::rollt(ui, liste));
                        if rad != 0.0 { s.ligen_scroll = (s.ligen_scroll as i32 - rad.signum() as i32 * 3).clamp(0, ls.len().saturating_sub(3) as i32) as usize; }
                        let sp = 3usize;
                        controller::liste(ui, liste, vor / sp, s.ligen_scroll / sp, ls.len().div_ceil(sp), ((liste.h / 30.0) as usize).max(1));
                        let zw = liste.w / sp as f32;
                        let zeilen = ((liste.h / 30.0) as usize).max(1);
                        for (k, &l) in ls.iter().skip(s.ligen_scroll).take(zeilen * sp).enumerate() {
                            let r = Rect::new(liste.x + (k % sp) as f32 * zw, liste.y + (k / sp) as f32 * 30.0, zw - 6.0, 26.0);
                            let an = s.ligen.contains(&l);
                            rrect(r.x, r.y, r.w, r.h, 13.0, if an { Theme::akzent() } else if ui.hover(r) { Theme::ueberlagerung() } else { Theme::erhoehung() });
                            let lg = &w.leagues[l];
                            let land = nationen::anzeige(&lg.land);
                            let nm = if land.is_empty() || lg.anzeige().contains(&land) { lg.anzeige() } else { format!("{land} · {}", lg.anzeige()) };
                            ui.text(&ui.fit(&nm, 13.0, r.w - 16.0), r.x + 10.0, r.y + 18.0, 13.0, if an { Theme::auf_akzent() } else { Theme::text() });
                            if ui.hit(r) { if an { s.ligen.retain(|&x| x != l); } else if s.ligen.len() < 3 { s.ligen.push(l); } }
                        }
                        y += liste.h + 8.0;
                    }
                }
                // a real world: all countries simulated, or only the chosen ones (the own club's country always)
                if s.welt.is_some() {
                    ui.text_semi(crate::inhalt::t("ui.start.welt_titel"), rr.x + 20.0, y + 16.0, 15.0, Theme::akzent());
                    let modi = [crate::inhalt::t("ui.start.welt_alle"), crate::inhalt::t("ui.start.welt_wahl")];
                    if let Some(k) = ui.segment(Rect::new(rr.x + 20.0, y + 26.0, 300.0, 30.0), &modi, s.laender_wahl as usize) {
                        s.laender_wahl = k == 1;
                        // first choice: the ten countries with the strongest first league active, the others watched
                        if s.laender_wahl && s.laender.is_empty() { let alle = start_laender(w); s.laender = alle.iter().take(10).cloned().collect(); s.beobachten = alle.into_iter().skip(10).collect(); }
                    }
                    if s.laender_wahl {
                        let stufen = [crate::inhalt::t("ui.start.stufen_alle"), "1", "2", "3"];
                        ui.text(crate::inhalt::t("ui.start.stufen_titel"), rr.x + 340.0, y + 16.0, 13.0, Theme::text2());
                        if let Some(k) = ui.segment(Rect::new(rr.x + 340.0, y + 26.0, 180.0, 30.0), &stufen, s.stufen as usize) { s.stufen = k as u8; }
                        let fr = Rect::new(rr.x + 540.0, y + 26.0, rr.w - 560.0, 30.0);
                        let zu = self.v.auswahl.is_none();
                        if ui.clicked { s.such_focus = fr.contains(ui.mouse); }
                        ui.hit(fr);
                        let alt = s.land_such.clone();
                        ui.input(fr, &mut s.land_such, s.such_focus && zu, crate::inhalt::t("ui.start.land_suchen"));
                        if zu && !s.land_such.is_empty() && is_key_pressed(KeyCode::Escape) { s.land_such.clear(); }
                        if s.land_such != alt { s.laender_scroll = 0; }
                    }
                    y += 66.0;
                    if s.laender_wahl {
                        let alle = start_laender(w);
                        let eigen = s.team.map(|t| w.leagues[w.clubs[t].league].land.clone());
                        let an = |x: &String| s.laender.contains(x) || eigen.as_ref() == Some(x);
                        let (aktiv, beob) = start_beobachten(w, &s.laender, &s.beobachten, eigen.as_deref(), s.team.map(|t| w.clubs[t].league), s.stufen);
                        let vereine = |v: &[usize]| v.iter().map(|&l| w.leagues[l].teams.len()).sum::<usize>();
                        let info = crate::tf!("ui.start.welt_info", alle.iter().filter(|x| an(x)).count(), alle.iter().filter(|x| !an(x) && s.beobachten.contains(x)).count(), alle.len(), vereine(&aktiv), vereine(&beob));
                        y = ui.paragraph(&info, rr.x + 20.0, y + 10.0, 13.0, rr.w - 40.0, Theme::text2()) - 16.0;
                        // the tabs: the strongest, all, the continents; countries without a known one under "others"
                        let mut reiter = vec!["beste", "alle"]; // roh
                        reiter.extend(nationen::KONTINENTE);
                        if alle.iter().any(|l| nationen::kontinent(w, l) == "?") { reiter.push("?"); }
                        let namen: Vec<&str> = reiter.iter().map(|k| match *k { "beste" => crate::inhalt::t("ui.start.beste_laender"), "alle" => crate::inhalt::t("suche.gruppe.alle"), "NA" => crate::inhalt::t("ui.start.reiter_na"), "?" => crate::inhalt::t("ui.wettbewerbe.weitere"), k => crate::inhalt::t(&format!("ui.kontinent.{k}")) }).collect(); // roh
                        // a search goes over all countries: no tab is marked meanwhile, a click on one ends it
                        let sel = if s.land_such.trim().is_empty() { reiter.iter().position(|k| *k == s.land_reiter).unwrap_or(0) } else { usize::MAX };
                        if let Some(k) = ui.segment(Rect::new(rr.x + 20.0, y + 14.0, rr.w - 40.0, 28.0), &namen, sel) { s.land_reiter = reiter[k]; s.land_such.clear(); s.laender_scroll = 0; }
                        let gezeigt = start_liste(w, &alle, s.land_reiter, &s.land_such);
                        if gezeigt.is_empty() { ui.text(crate::inhalt::t("ui.suche.nichts"), rr.x + 30.0, y + 68.0, 14.0, Theme::text2()); }
                        let liste = Rect::new(rr.x + 20.0, y + 48.0, rr.w - 40.0, rr.y + rr.h - 80.0 - PRESET_H - y - 48.0);
                        let sp = 4usize;
                        let zeilen = ((liste.h / 30.0) as usize).max(1);
                        let (vor, rad) = (s.laender_scroll, if self.v.auswahl.is_none() { controller::rollt(ui, liste) } else { 0.0 });
                        if rad != 0.0 { s.laender_scroll = (s.laender_scroll as i32 - rad.signum() as i32 * sp as i32).clamp(0, gezeigt.len().saturating_sub(zeilen * sp).next_multiple_of(sp) as i32) as usize; }
                        controller::liste(ui, liste, vor / sp, s.laender_scroll / sp, gezeigt.len().div_ceil(sp), zeilen);
                        let zw = liste.w / sp as f32;
                        for (k, land) in gezeigt.iter().skip(s.laender_scroll).take(zeilen * sp).enumerate() {
                            let r = Rect::new(liste.x + (k % sp) as f32 * zw, liste.y + (k / sp) as f32 * 30.0, zw - 6.0, 26.0);
                            let fest = eigen.as_ref() == Some(land);
                            let ja = fest || s.laender.contains(land);
                            let halb = !ja && s.beobachten.contains(land);
                            rrect(r.x, r.y, r.w, r.h, 13.0, if ja { Theme::akzent() } else if halb { Theme::wahl_grund() } else if ui.hover(r) { Theme::ueberlagerung() } else { Theme::erhoehung() });
                            let nm = start_landname(land);
                            let nm = if halb { crate::tf!("ui.start.beobachten_chip", nm) } else { nm };
                            ui.text(&ui.fit(&nm, 13.0, r.w - 16.0), r.x + 10.0, r.y + 18.0, 13.0, if ja { Theme::auf_akzent() } else if halb { Theme::akzent() } else { Theme::gedaempft() });
                            // a click goes on: active → watch only → off → active
                            if ui.hit(r) && !fest {
                                if ja { s.laender.retain(|x| x != land); s.beobachten.push(land.clone()); }
                                else if halb { s.beobachten.retain(|x| x != land); }
                                else { s.laender.push(land.clone()); }
                            }
                        }
                    }
                }
                if ui.button_gold(Rect::new(rr.x + 20.0, rr.y + rr.h - 70.0, 300.0, 50.0), crate::inhalt::t("ui.main.karriere_starten")) { start_new = true; }
                if ui.button(Rect::new(rr.x + 340.0, rr.y + rr.h - 70.0, 110.0, 50.0), crate::inhalt::t("karrieren.zurueck"), false) { s.step = 2; }
                }
            }
        }
        // B on the controller, when nothing here took it: one step back
        if !(einrichtung && s.loeschen.is_none()) && controller::taste_nehmen(KeyCode::Escape) { if s.loeschen.is_some() { s.loeschen = None; } else { s.step = match s.step { MODUS | 0 => MODUS, n => n - 1 }; } }
        pages::auswahl_zeichnen(ui, &self.v, &start_felder);
        // the career from the Master League save: the world backup in the background like a new career
        if ml_start {
            self.start_beginnen(vec![fl27::FORT_AUFBAU, fl27::FORT_TAGE, 0, 1, 2, 3, fl27::FORT_SPEICHERN], |s, _| {
                let (st, welt, _) = s.ml.as_ref().ok_or("?")?;
                mlimport::karriere_anlegen(st, welt)
            });
            return;
        }
        if start_new {
            self.start_neu();
            return;
        }
        // a career clicked while updates load opens right after them; during the setup it stays closed (the card says so)
        if let Some(p) = load.or_else(|| self.start_wartet.take()) {
            if pakete::wartet() { if pakete::STORE.lock().unwrap().art != pakete::Art::Einrichten { self.start_wartet = Some(p); } return; }
            let (tx, rx) = std::sync::mpsc::channel();
            // a live career that follows reality reads the real results again (quiet when offline)
            std::thread::spawn(move || { let _ = tx.send(game::load(&p).map(|mut c| { livestart::auffrischen(&mut c); c })); });
            self.ladend = Some(rx);
        }
    }

    fn advance(&mut self) -> bool {
        let Some(c) = self.career.as_mut() else { return false };
        // playing on to a chosen day: arrived, or an own match or a press conference stops it
        if self.v.vorspulen_bis.is_some_and(|d| c.world.day >= d) { self.v.vorspulen_bis = None; self.fast = false; return false; }
        if c.today_match().is_some() || c.press.is_some() { self.v.vorspulen_bis = None; }
        if c.today_match().is_some() { pages::zum_spiel(&mut self.v, c); self.fast = false; return false; }
        // sandbox picks today: stop once at the fixtures; the next step simulates what was not played
        if let Some(&(wo, _)) = c.sandbox_heute().first().filter(|_| self.v.sandbox_halt != Some(c.abs())) {
            self.v.sandbox_halt = Some(c.abs());
            self.v.vorspulen_bis = None;
            self.v.table_league = Some(match wo { game::Wo::Liga(l) => l, game::Wo::Pokal(ci) => 1000 + ci });
            self.v.go(Page::Spielplan);
            self.v.toast(crate::inhalt::t("ui.sandbox.heute"), true);
            self.fast = false;
            return false;
        }
        let decisions = c.open_decisions();
        // the day itself runs in the background, started at the end of this frame (mysteini 02.12.: the page froze for
        // seconds after "next day"; now a turning ring shows exactly how long)
        if self.tag_lauf.is_some() { return false; }
        self.tag_start = Some(decisions);
        true
    }

    /// The window closes: the open career is written. Nothing to do on the start page.
    fn beim_schliessen_sichern(&self) -> Result<(), String> {
        let (Screen::Game, Some(c)) = (&self.screen, &self.career) else { return Ok(()) };
        let r = c.save();
        fl27::log(&match &r { Ok(()) => format!("Beim Schließen gespeichert: {}", c.save_name), Err(e) => format!("Beim Schließen nicht gespeichert: {e}") }); // roh
        r
    }

    /// End of a frame: a day step asked for starts now, with the finished picture of the page kept for the ring.
    /// In the background: the day, the autosave and the FL27 database write (before, that came two seconds later
    /// as a freeze of its own).
    fn tag_starten(&mut self) {
        // a database write that is due (pages::fl27_und_db) and no day step: only the write, in the background
        let nur_db = std::mem::take(&mut self.v.db_hintergrund) && self.tag_start.is_none() && self.tag_lauf.is_none();
        if nur_db { self.db_starten(); return; }
        let Some(decisions) = self.tag_start.take() else { return };
        let Some(mut c) = self.career.take() else { return };
        let bild = Texture2D::from_image(&get_screen_data());
        let db = self.v.fl27_ende.is_none();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (r, ms, db_r) = tagesschritt(&mut c, db);
            let _ = tx.send((c, r, ms, db_r));
        });
        self.tag_lauf = Some(TagLauf { rx, bild, decisions });
    }

    /// The FL27 database write alone in the background (after line-up or squad changes): before, it ran on the
    /// window's thread and froze it for seconds on big worlds. Same ring and same way back as a day step.
    fn db_starten(&mut self) {
        if self.v.fl27_ende.is_some() { return; }
        let Some(mut c) = self.career.take() else { return };
        let bild = Texture2D::from_image(&get_screen_data());
        let decisions = c.open_decisions();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            crate::live::SCHRITT.store(crate::live::SCHRITT_DATENBANK, std::sync::atomic::Ordering::Relaxed);
            c.db_unruhe = None;
            let db_r = Some(ohne_absturz(|| c.db_schreiben()));
            let _ = tx.send((c, Ok(()), -1.0, db_r));
        });
        self.tag_lauf = Some(TagLauf { rx, bild, decisions });
    }

    /// The day step is back: the career again, then what advance did after the day before.
    fn tag_fertig(&mut self, decisions: usize, c: Career, r: Result<(), String>, ms: f32, db_r: Option<Result<String, String>>) {
        self.career = Some(c);
        let c = self.career.as_mut().unwrap();
        // ms < 0: only a database write ran (db_starten), no day for the statistics
        if ms >= 0.0 { if let Ok(mut t) = pages::TAGESZEIT.lock() { t.push(ms); if t.len() > 200 { t.remove(0); } } }
        match db_r { Some(Ok(s)) if !s.is_empty() => self.v.toast(&s, true), Some(Err(e)) if !crate::fl27::testmodus() => self.v.toast(&crate::tf!("ui.pages.datenbank_nicht_geschrieben", e), false), _ => {} }
        match r {
            Ok(()) => {
                if c.inbox.len() > self.last_inbox { self.ui.play(crate::id("posteingang")); }
                self.last_inbox = c.inbox.len();
                // to a chosen day new decisions do not stop it: the staff decide when their deadline comes
                let ziel = self.v.vorspulen_bis.filter(|&d| c.world.day < d).is_some();
                if (c.open_decisions() > decisions && !ziel) || c.press.is_some() || c.today_match().is_some() { self.fast = false; }
                if self.v.vorspulen_bis.is_some() && !ziel { self.v.vorspulen_bis = None; self.fast = false; }
            }
            Err(e) => { self.v.toast(&e, false); self.fast = false; self.v.vorspulen_bis = None; }
        }
    }

    fn game_screen(&mut self) {
        // Einstellungen › Spielstand: save, then back to the start screen (load another career or start a new one)
        // a save that fails keeps the career open and is shown (SPEICHERFEHLER)
        if std::mem::take(&mut self.v.zum_start) && self.career.as_ref().is_none_or(|c| c.save_gemeldet()) {
            if let Some(c) = self.career.take() { fl27::log(&format!("Zurück zum Start: {}", c.save_name)); }
            self.v = View::new();
            self.fast = false;
            self.start.saves = game::list_saves();
            self.start.step = 0;
            if self.v.eigenes_preset.is_some() { self.start.preset = schalter::EIGENES; } // saved during this session
            self.screen = Screen::Start;
            return;
        }
        if self.v.vorspulen_bis.is_some() { self.fast = true; }
        // the season is over: its review opens by itself once
        if self.career.as_mut().is_some_and(|c| std::mem::take(&mut c.rueckblick.oeffnen)) { self.v.vorspulen_bis = None; self.fast = false; self.v.go(Page::Saisonrueckblick); }
        if self.fast { self.advance(); }
        let App { ui, v, career, .. } = self;
        let c = career.as_mut().unwrap();
        pages::fl27_und_db(v, c);
        v.hud_seen.clear();
        // accent from the own crest (Einstellungen: "Akzentfarbe aus dem Wappen"), else the shirt colour, else the default blue
        let akzent = if c.akzent_wappen {
            let cl = c.club();
            ui.wappen_farbe(cl.id).or_else(|| [cl.c1, cl.c2].iter().find_map(|&f| crate::ui::hauptfarbe(&[(f >> 16) as u8, (f >> 8) as u8, f as u8, 255])))
        } else { pages::eigener_akzent() };
        // with the crest accent the banners (club colour) and the blue card heads follow it too (Fabian 22.11.: still blue)
        // "per competition" theme (Fabian 24.11.): on a matchday the UI wears the competition's colours
        let spieltag = if c.thema_wettbewerb { c.today_match().map(|t| pages::thema_farben(&pages::wo_look(c, t.0))) } else { None };
        let akzent = spieltag.map(|x| x.1).or(akzent);
        let bereich = match (akzent, area_color(v.page)) { (Some(a), 0x38bdf8) => a, (_, b) => b };
        let bereich = spieltag.map_or(bereich, |x| x.0);
        // the tables and rankings wear the colour of the chosen competition
        let kopf = if matches!(v.page, Page::Tabellen | Page::Ranglisten | Page::Spielplan | Page::Vereinsstatistik | Page::LigaPreise) { pages::liga_farbe(v, c) } else if let Some(x) = spieltag { x.0 } else if let Some(wo) = matches!(v.page, Page::Zentrale | Page::Spieltag).then(|| pages::spieltag_wo(c)).flatten() { pages::thema_farben(&pages::wo_look(c, wo)).0 } else { akzent.unwrap_or(c.club().c1) };
        Theme::set(v.thema, kopf, bereich);
        Theme::set_akzent(akzent.unwrap_or(crate::ui::MARKE_GRUEN));
        // the KIT window (kitstudio.rs) follows club, season, theme and language
        crate::kitstudio::lage_setzen(c, false);
        clear_background(Theme::grund());
        if c.feature("atmosphaere") && !Theme::oled() { atmosphaere::zeichnen(Theme::grund(), Theme::verein(), 0.35, 1.0); } // roh
        // the shoulder buttons of the controller belong to a window that lies over the page
        let verdeckt = v.modal != Modal::None || v.kontext.is_some() || v.verein_kontext.is_some() || v.ds_frage > 0 || !c.feiern.is_empty() || !c.auslosungen.is_empty();
        // the questions before a release and before all assignments are cancelled: the frame always starts on Cancel
        if matches!(v.modal, Modal::Entlassen(_)) { ui.fokus_seite("entlassen".into(), pages::entlassen_start()); } // roh
        else if v.modal == Modal::ScoutsPause { ui.fokus_seite("scouts_pause".into(), pages::scouts_pause_start()); } // roh
        else { ui.fokus_seite(if verdeckt { crate::id("fenster").to_string() } else { format!("{:?}/{}", v.page, v.tab) }, vec2(pages::x0() + 24.0, pages::KOPF_H + 70.0)); } // roh
        ui.pad.fenster = verdeckt;
        let schultern = if verdeckt { ui.pad.sperren() } else { 0 };
        let (over, title, question) = stage_text(v);
        let challenge_ende = c.szenario.as_ref().is_some_and(|s| s.lauf.ergebnis.is_some() && !s.lauf.gesehen);
        // what lies behind a window gets no input: head line, page, bar and menu alike
        let eingabe = (verdeckt || challenge_ende).then(|| ui.eingabe_sperren());
        Self::kopf(ui, v, c, title, if over.is_empty() { "" } else { question });
        if let Some(e) = eingabe { ui.eingabe_freigeben(e); }
        // content
        if v.page != Page::Spieltag && v.mv.as_ref().map(|m| m.phase == 2).unwrap_or(false) { v.mv = None; }
        // a reward moment (meilensteine.rs) takes the whole screen and all clicks until it is closed
        if !c.feature("feiern") { c.feiern.clear(); } // roh
        // first start with the direct start version: ask once (Fabian 26.11.); screenshots only with CALCIOM_DIALOG
        static DS_GEPRUEFT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !DS_GEPRUEFT.swap(true, std::sync::atomic::Ordering::Relaxed) {
            let vorschau = std::env::var("CALCIOM_DIALOG").unwrap_or_default();
            if vorschau.starts_with(crate::id("direktstart")) { v.ds_frage = if vorschau.ends_with('2') { 2 } else { 1 }; }
            else if std::env::var("CALCIOM_PAGE").is_err() && !cfg!(test) && !pages::direktstart_file().exists() { v.ds_frage = 1; }
        }
        // a career without the direct start asks on every load what it misses (Fabian 26.11.), until "do not remind me"
        static DS_KARRIERE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
        if std::mem::replace(&mut *DS_KARRIERE.lock().unwrap(), c.save_name.clone()) != c.save_name {
            let vorschau = std::env::var("CALCIOM_DIALOG").is_ok_and(|d| d == crate::id("ohne_direktstart"));
            if vorschau || (v.ds_frage == 0 && !c.direktstart && !c.ds_nicht_erinnern && pages::direktstart_file().exists() && std::env::var("CALCIOM_PAGE").is_err() && !cfg!(test)) { v.ds_frage = 4; }
        }
        let feier_offen = !c.feiern.is_empty() || !c.auslosungen.is_empty();
        let modal_open = v.modal != Modal::None || feier_offen || v.ds_frage > 0 || challenge_ende;
        // an open right-click menu takes the clicks like a window (but without darkening the page)
        let kontext_offen = v.kontext.is_some() || v.verein_kontext.is_some();
        let eingabe = (modal_open || kontext_offen).then(|| ui.eingabe_sperren());
        // a page that was slow last time gets one frame with "Loading …" first, so it never looks frozen (Fabian 26.11.)
        let seite = (v.page as u16, v.tab);
        if pages::seitenzeit(seite) > pages::LANGSAM_S && v.vorab != Some(seite) {
            v.vorab = Some(seite);
            pages::arbeitet(ui, crate::inhalt::t("ui.arbeitet.seite"), true);
        } else {
            if v.vorab != Some(seite) { v.vorab = None; }
            let t0 = get_time();
            draw_page(ui, v, c);
            pages::seitenzeit_merken(seite, (get_time() - t0) as f32);
        }
        if let Some(e) = eingabe { ui.eingabe_freigeben(e); }
        // a right click on a player row opens his menu (the nearest photo in the row)
        if is_mouse_button_pressed(MouseButton::Right) && v.modal == Modal::None && !modal_open {
            if let Some(id) = ui.foto_unter_maus() { if let Some(p) = c.world.players.iter().position(|x| x.id == id) { v.kontext = Some((p, ui.mouse)); } }
            // else a club row (its crest): the club's menu
            else if let Some(id) = ui.wappen_unter_maus() { if let Some(k) = c.world.clubs.iter().position(|x| x.id == id) { v.verein_kontext = Some((k, ui.mouse)); } }
        }
        // guided first week: looking at the squad and handing in the line-up are steps
        match v.page { Page::Kader => c.erste_woche_schritt(0), Page::Aufstellung => c.erste_woche_schritt(2), _ => {} }
        // a frame holds only the texts of its own area: what is drawn later (bar, sidebar, windows, toasts) starts free
        ui.rahmen.borrow_mut().clear();
        let t = (get_time() as f32 - v.changed_at) / 0.3;
        if t < 1.0 { draw_rectangle(pages::leiste_breite(), pages::KOPF_H, breite() - pages::leiste_breite(), hoehe() - pages::KOPF_H, alpha(Theme::grund(), 1.0 - crate::ui::sanft(t))); }
        let eingabe = (modal_open || kontext_offen).then(|| ui.eingabe_sperren());
        let weiter = Self::top_bar(ui, v, c);
        Self::sidebar(ui, v, c);
        if let Some(e) = eingabe { ui.eingabe_freigeben(e); }
        ui.rahmen.borrow_mut().clear();
        // the selection frame moves only among what is on top: a window, or the page
        if modal_open || kontext_offen { ui.fokus_oben(); ui.pad.freigeben(schultern); }
        if v.modal == Modal::None && kontext_offen { pages::kontext_menue(ui, v, c); pages::verein_kontext_menue(ui, v, c); }
        if v.ds_frage > 0 {
            pages::direktstart_frage(ui, v, c);
        } else if challenge_ende {
            challenge_ende_zeichnen(ui, v, c);
        } else if feier_offen {
            if c.feiern.is_empty() { pages::auslosung_overlay(ui, v, c); } else { pages::feier_overlay(ui, v, c); }
        } else if modal_open {
            draw_rectangle(0.0, 0.0, breite(), hoehe(), Color::new(0.0, 0.0, 0.0, 0.6));
            match v.modal {
                Modal::Player(p) => { v.sel_player = Some(p); v.modal = Modal::None; v.go(Page::Spielerprofil); }
                Modal::Aktionen(p) => player_modal(ui, v, c, p),
                Modal::Anfrage(p, leihe) => anfrage_modal(ui, v, c, p, leihe),
                Modal::Neg(i) => neg_modal(ui, v, c, i),
                Modal::Tausch(i) => pages::tausch_modal(ui, v, c, i),
                Modal::Suche => pages::suche_overlay(ui, v, c),
                Modal::Spielplan(k) => pages::spielplan_modal(ui, v, c, k),
                Modal::Foto(p) => pages::foto_modal(ui, v, c, p),
                Modal::Details(p) => pages::details_modal(ui, v, c, p),
                Modal::Entlassen(p) => pages::entlassen_modal(ui, v, c, p),
                Modal::ScoutsPause => pages::scouts_pause_modal(ui, v, c),
                Modal::Bewerbung(cl) => pages::bewerbung_modal(ui, v, c, cl),
                Modal::None => {}
            }
        }
        ui.rahmen.borrow_mut().clear();
        // CALCIOM_ARBEITET=1: the badge as a preview
        if game::SPEICHERT.load(std::sync::atomic::Ordering::Relaxed) > 0 || std::env::var(crate::id("CALCIOM_ARBEITET")).is_ok() { pages::arbeitet(ui, crate::inhalt::t("ui.arbeitet.speichern"), false); }
        if let Some(e) = game::SPEICHERFEHLER.lock().unwrap_or_else(|e| e.into_inner()).take() { v.toast(&crate::tf!("ui.speicherfehler", e), false); }
        if let Some((s, t0, ok)) = v.toast.clone() {
            let age = get_time() as f32 - t0;
            // several lines (a loaded tactic names who is missing) stay longer; the box is dark in both themes
            let zeilen: Vec<String> = s.lines().flat_map(|l| ui.wrap(l, 18.0, breite() - 120.0)).collect();
            let mehr = zeilen.len().saturating_sub(1) as f32;
            if age > 3.0 + 2.0 * mehr { v.toast = None; } else {
                let w = zeilen.iter().map(|l| ui.measure_semi(l, 18.0)).fold(0.0, f32::max) + 40.0;
                let y = hoehe() - 70.0 - 24.0 * mehr + (1.0 - (age * 6.0).min(1.0)) * 30.0;
                rrect(breite() / 2.0 - w / 2.0, y, w, 40.0 + 24.0 * mehr, 8.0, if ok { hex(0x173828) } else { hex(0x3A1C1A) });
                for (k, l) in zeilen.iter().enumerate() { ui.text_center(l, breite() / 2.0, y + 26.0 + 24.0 * k as f32, 18.0, if ok { hex(0x7FE0AE) } else { hex(0xF4A59F) }); }
            }
        }
        crate::pages::wirkung_karte(ui, c);
        ui.nachweise_zeichnen();
        // the full text of a cut text under the mouse (text_passend, buttons)
        if ui.tooltip.borrow().is_some() || ui.rechnung.borrow().is_some() { ui.pad.eigen.set(true); }
        let tipp = ui.tooltip.borrow().clone().filter(|_| ui.details_offen());
        if let Some(t) = tipp {
            // a text with line breaks gets one line each (a break drawn as a character is a box)
            let zeilen: Vec<&str> = t.lines().collect();
            let w = zeilen.iter().map(|z| ui.measure(z, 15.0)).fold(0.0, f32::max) + 20.0;
            let h = 10.0 + 19.0 * zeilen.len() as f32;
            let (x, y) = ((ui.mouse.x + 12.0).min(crate::ui::breite() - w - 4.0), (ui.mouse.y + 22.0).min(crate::ui::hoehe() - h - 4.0));
            rrect(x, y, w, h, 6.0, Theme::flaeche());
            draw_rectangle_lines(x, y, w, h, 1.0, Theme::akzent());
            for (k, z) in zeilen.iter().enumerate() { ui.text(z, x + 10.0, y + 19.0 + 19.0 * k as f32, 15.0, Theme::text()); }
        }
        if ui.details_offen() { pages::rechnung_zeichnen(ui); }
        let key_weiter = !v.market_focus && v.auswahl.is_none() && v.modal == Modal::None && !verdeckt && !challenge_ende && (is_key_pressed(KeyCode::Space))
            // on the match day page the space bar steps through the run-up (pages/spieltag.rs), no day to end there
            && !(v.page == Page::Spieltag && self.career.as_ref().is_some_and(|c| c.today_match().is_some()));
        // B on the controller, when nothing on the page took it: the page before
        if !verdeckt && !challenge_ende && controller::taste_nehmen(KeyCode::Escape) { v.blaettern(false); }
        // the mouse's side buttons: the arrows in the head line, with the same locks
        if !verdeckt && !challenge_ende { if let Some(vor) = ui.seitentaste(v.auswahl.is_some()) { v.blaettern(vor); } }
        // F10: Settings from anywhere (a key that can be put on a controller button, e.g. on the Steam Deck)
        if v.modal == Modal::None && !verdeckt && !challenge_ende && !v.market_focus && is_key_pressed(KeyCode::F10) { v.go(Page::Optionen); }
        // Ctrl+Z: the last day step or own match undone, exactly as it was
        if v.modal == Modal::None && !verdeckt && !challenge_ende && is_key_pressed(KeyCode::Z) && (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl)) {
            if let Some(c) = self.career.as_mut() {
                if self.v.rueckgaengig(c) { self.last_inbox = c.inbox.len(); self.v.toast(crate::inhalt::t("undo.ok"), true); } else { self.v.toast(crate::inhalt::t("undo.nichts"), false); }
            }
        }
        // a slow day step shows "Simulating …" first and runs in the next frame (Fabian 26.11.)
        let langsam = pages::TAGESZEIT.lock().ok().and_then(|t| t.last().copied()).unwrap_or(0.0) / 1000.0 > pages::LANGSAM_S;
        if self.tag_bald { self.tag_bald = false; if self.advance() { self.ui.play(crate::id("tagesabschluss")); } }
        else if weiter == 1 || key_weiter {
            if langsam { self.tag_bald = true; pages::arbeitet(&mut self.ui, crate::inhalt::t("ui.arbeitet.tag"), false); }
            else if self.advance() { self.ui.play(crate::id("tagesabschluss")); }
        }
        if weiter == 2 { self.fast = true; }
        if self.fast || self.v.vorspulen_bis.is_some() { pages::arbeitet(&mut self.ui, crate::inhalt::t("ui.arbeitet.tag"), false); }
    }

    /// The right part of the head line: back and forward, search with bookmark, date, Continue. Its left edge.
    fn kopf_rechts(ui: &Ui, v: &View, c: &Career, eng: bool) -> (f32, Rect, Rect, f32) {
        let r = breite() - 12.0;
        let label = Self::weiter_text(c, v);
        let wr = { let w = (ui.measure_title(label, 22.0) + 56.0).clamp(150.0, 230.0); Rect::new(r - 44.0 - w, 10.0, w, 44.0) };
        let (tag, spiel) = Self::datum_text(c);
        let dx = wr.x - 24.0 - ui.measure_semi(&tag, 15.0).max(ui.measure(&spiel, 14.0)).min(230.0);
        // two buttons 38 wide, the search field (without its words when it is tight) and gaps to its left
        let sw = if eng { 80.0 } else { 196.0 };
        let sr = Rect::new(dx - 20.0 - sw, 10.0, sw, 44.0);
        let ende = v.fl27_laeuft && v.fl27_ende.is_none();
        (sr.x - 10.0 - 80.0 - if ende { 156.0 } else { 0.0 }, sr, wr, dx)
    }
    fn datum_text(c: &Career) -> (String, String) {
        (date::long(c.world.season, c.world.day), match c.next_match() {
            // the next match is that of the club the career is parked at
            _ if c.fired => crate::inhalt::t("tp.ohne_titel").into(),
            Some(f) => crate::tf!("ui.main.gegen", if f.h == c.own { crate::inhalt::t("zentrale.k.heim") } else { crate::inhalt::t("zentrale.k.auswaerts") }, c.world.clubs[if f.h == c.own { f.a } else { f.h }].short, if f.day == c.world.day { crate::inhalt::t("ui.wort.heute").to_string() } else { crate::tf!("zentrale.in_tagen.viele", f.day.saturating_sub(c.world.day)) }),
            None => crate::inhalt::t("ui.main.saisonende").into(),
        })
    }
    /// Something that can't wait (Was jetzt?, Spielgefühl Teil 4): „Weiter“ leads there instead of the next day. Once
    /// there, „Weiter“ starts the next day as usual: the person may leave it on purpose (a skipped press conference counts).
    fn zuerst(c: &Career, v: &View) -> Option<spielgefuehl::WasJetzt> { Some(c.was_jetzt()).filter(|w| w.vorrang && !c.fired && c.today_match().is_none() && w.ziel != Some(v.page)) }
    fn weiter_text(c: &Career, v: &View) -> &'static str {
        crate::inhalt::t(if c.fired { "ui.main.angebote_ansehen" } else if c.today_match().is_some() { "ui.main.zum_spiel" } else if Self::zuerst(c, v).is_some() { "ui.main.zuerst" } else if c.deadline() && c.dl_stunde < 12 { "ui.dl.naechste_stunde" } else { "ui.main.naechster_tag" })
    }

    /// Returns 1 when "Nächster Tag" was clicked, 2 for "bis zum nächsten Termin".
    fn top_bar(ui: &mut Ui, v: &mut View, c: &mut Career) -> u8 {
        let mut out = 0;
        let eng = KOPF_ENG.load(std::sync::atomic::Ordering::Relaxed);
        let (_, sr, wr, dx) = Self::kopf_rechts(ui, v, c, eng);
        // back, forward
        let pfeil = |x: f32, y: f32, s: f32, c: Color| { draw_line(x - 3.0 * s, y - 6.0, x + 3.0 * s, y, 2.0, c); draw_line(x + 3.0 * s, y, x - 3.0 * s, y + 6.0, 2.0, c); };
        for (i, vor) in [false, true].into_iter().enumerate() {
            let r = Rect::new(sr.x - 90.0 + i as f32 * 42.0, 10.0, 38.0, 44.0);
            let geht = if vor { !v.fwd.is_empty() } else { !v.back.is_empty() };
            rrect(r.x, r.y, r.w, r.h, 6.0, if ui.hover(r) && geht { Theme::ueberlagerung() } else { Theme::knopf() });
            pfeil(r.x + 19.0, r.y + 22.0, if vor { 1.0 } else { -1.0 }, if geht { Theme::text() } else { alpha(Theme::text2(), 0.5) });
            if ui.hit(r) {
                v.blaettern(vor);
            }
        }
        v.hud_seen.push(c.club().name.clone());
        // search; at its right end the bookmark of the page you are on (bookmarks show in the empty search)
        let br = Rect::new(sr.x + sr.w - 40.0, sr.y + 6.0, 32.0, 32.0);
        let key = format!("{:?}", v.page);
        let gemerkt = c.lesezeichen.contains(&key);
        rrect(sr.x, sr.y, sr.w, sr.h, 22.0, if ui.hover(sr) { Theme::ueberlagerung() } else { Theme::knopf() });
        crate::ui::ring(sr.x + 21.0, sr.y + 21.0, 7.5, 1.8, 1.0, Theme::text2());
        draw_line(sr.x + 26.0, sr.y + 26.0, sr.x + 31.0, sr.y + 31.0, 1.8, Theme::text2());
        if !eng { ui.text(&ui.fit(crate::inhalt::t("ui.main.spieler_oder_verein"), 16.0, sr.w - 84.0), sr.x + 40.0, sr.y + 28.0, 16.0, Theme::text2()); }
        stern(br.x + 16.0, br.y + 16.0, 9.0, if gemerkt { Theme::gold() } else if ui.hover(br) { Theme::text() } else { alpha(Theme::text2(), 0.55) });
        if ui.hover(br) { *ui.tooltip.borrow_mut() = Some(crate::inhalt::t(if gemerkt { "ui.main.lesezeichen_weg" } else { "ui.main.lesezeichen" }).to_string()); }
        if ui.hit(br) { if gemerkt { c.lesezeichen.retain(|x| *x != key); } else { c.lesezeichen.push(key); } }
        if ui.hit(sr) { v.modal = Modal::Suche; v.suche_text.clear(); v.suche_fuer = "-".into(); }
        // FL27 running: end it from anywhere (the result is saved first)
        if v.fl27_laeuft && v.fl27_ende.is_none() && ui.button(Rect::new(sr.x - 90.0 - 152.0, 14.0, 142.0, 36.0), crate::inhalt::t("ui.main.fl27_beenden"), false) { pages::fl27_beenden_klick(v); }
        // date and next match
        let (tag, spiel) = Self::datum_text(c);
        let rechts = wr.x - 24.0;
        ui.text_semi(&tag, rechts - ui.measure_semi(&tag, 15.0), 29.0, 15.0, Theme::text());
        ui.text_right(&ui.fit(&spiel, 14.0, rechts - dx + 1.0), rechts, 47.0, 14.0, Theme::text2());
        v.hud_seen.push(tag);
        // Nächster Tag (guide §2: a day is one step)
        let match_today = c.today_match().is_some();
        let zuerst = Self::zuerst(c, v);
        let label = Self::weiter_text(c, v);
        // deadline day: the clock under the button, red, ticking up hour by hour
        if c.deadline() && !c.fired {
            let uhr = crate::tf!("ui.dl.uhr", 9 + c.dl_stunde.min(12) as u32);
            let dr = Rect::new(wr.x, 58.0, wr.w + 44.0, 24.0);
            let puls = 0.75 + 0.25 * (ui.time * 3.0).sin().abs();
            let f = hex(0xb3243c);
            rrect(dr.x, dr.y, dr.w, dr.h, 6.0, alpha(f, puls));
            ui.text_center(&uhr, dr.x + dr.w / 2.0, dr.y + 17.0, 14.0, hex(0xffffff));
        }
        v.hud_seen.push("Weiter".into()); // roh
        let auf = on(Theme::haupt());
        let fr = Rect::new(wr.x + wr.w + 4.0, wr.y, 40.0, 44.0);
        for r in [wr, fr] { rrect(r.x, r.y, r.w, r.h, 6.0, if ui.hover(r) { Theme::haupt_hell() } else { Theme::haupt() }); }
        let g = (22.0 * (wr.w - 48.0) / ui.measure_title(label, 22.0).max(1.0)).min(22.0);
        ui.title(label, wr.x + (wr.w - 18.0 - ui.measure_title(label, g)) / 2.0, wr.y + 22.0 + g * 0.35, g, auf);
        pfeil(wr.x + wr.w - 18.0, wr.y + 22.0, 1.0, auf);
        draw_line(fr.x + 14.0, fr.y + 19.0, fr.x + 20.0, fr.y + 25.0, 2.0, auf);
        draw_line(fr.x + 20.0, fr.y + 25.0, fr.x + 26.0, fr.y + 19.0, 2.0, auf);
        if ui.hover(fr) { *ui.tooltip.borrow_mut() = Some(crate::inhalt::t("ui.main.bis_zum_naechsten_termin").to_string()); }
        if ui.hit(wr) {
            if c.fired { if !c.inbox.iter().any(|m| !m.done && matches!(m.action, game::Action::JobOffer { .. })) { c.angebote_ohne_verein(); } v.go(Page::Posteingang); } else if match_today { pages::zum_spiel(v, c); }
            else if let Some(z) = &zuerst { if let Some(p) = z.ziel { v.go(p); } if let Some(i) = z.msg { v.sel_msg = c.inbox.get(i).map(|m| m.id); } }
            else { out = 1; }
        }
        if ui.hit(fr) && !match_today && !c.fired && zuerst.is_none() { out = 2; v.toast(crate::inhalt::t("ui.main.bis_zum_naechsten_termin"), true); }
        out
    }

    /// The menu bar: crest, the ten entries, at its foot support, music, settings and match day. Narrow with the icon over
    /// the name, or folded out with club name, league and the song playing.
    fn sidebar(ui: &mut Ui, v: &mut View, c: &mut Career) {
        let sw = pages::leiste_breite();
        let zu = SEITENLEISTE_ZU.load(std::sync::atomic::Ordering::Relaxed);
        draw_rectangle(0.0, 0.0, sw, hoehe(), Theme::leiste());
        draw_rectangle(sw - 1.0, 0.0, 1.0, hoehe(), Theme::linie());
        ui.rahmen(Rect::new(0.0, 0.0, sw, hoehe()));
        let cl = c.club().clone();
        // without a club: no crest and no club name (the club the career is parked at is not ours)
        let (name, liga) = if c.fired { (crate::inhalt::t("tp.ohne_titel").to_string(), c.coach.clone()) } else { (cl.name.clone(), c.world.leagues[cl.league].anzeige()) };
        let (kx, kr) = if zu { (sw / 2.0, 30.0) } else { (38.0, 24.0) };
        if !c.fired { ui.club_crest(kx, 46.0, kr, cl.id, Theme::verein(), &cl.short); }
        if zu { if ui.hover(Rect::new(0.0, 12.0, sw, 70.0)) { *ui.tooltip.borrow_mut() = Some(format!("{name}\n{liga}")); } }
        else { ui.title(&ui.fit(&name, 20.0, sw - 84.0), 72.0, 44.0, 20.0, Theme::text()); ui.text(&ui.fit(&liga, 14.0, sw - 84.0), 72.0, 63.0, 14.0, Theme::text2()); }
        let fuss = if zu { 132.0 } else { 200.0 };
        let zh = ((hoehe() - 92.0 - fuss) / MENU.len() as f32).min(if zu { 68.0 } else { 52.0 });
        for g in 0..MENU.len() { Self::menue_zeile(ui, v, c, g, Rect::new(0.0, 92.0 + g as f32 * zh, sw, zh), !zu); }
        let spenden = supporter::knopf_sichtbar();
        let musik_an = !musik::url().is_empty();
        let heute = c.today_match().is_some() && !c.fired;
        // fold in or out
        let f = if zu { Rect::new(sw / 2.0 - 22.0, hoehe() - 128.0, 44.0, 24.0) } else { Rect::new(sw - 48.0, hoehe() - 194.0, 40.0, 24.0) };
        if ui.hover(f) { rrect(f.x, f.y, f.w, f.h, 6.0, Theme::knopf()); *ui.tooltip.borrow_mut() = Some(crate::inhalt::t(if zu { "ui.main.leiste_auf" } else { "ui.main.leiste_zu" }).to_string()); }
        for k in [-3.5, 3.5] { let (m, s) = (vec2(f.x + f.w / 2.0 + k, f.y + f.h / 2.0), if zu { 1.0 } else { -1.0 }); draw_line(m.x - 2.5 * s, m.y - 5.0, m.x + 2.5 * s, m.y, 1.8, Theme::text2()); draw_line(m.x + 2.5 * s, m.y, m.x - 2.5 * s, m.y + 5.0, 1.8, Theme::text2()); }
        if ui.hit(f) { SEITENLEISTE_ZU.store(!zu, std::sync::atomic::Ordering::Relaxed); }
        // the donation page (supporter.rs) and, with music on, the next song with the title playing now (Fabian 24.11.)
        if spenden { Self::spenden_knopf(ui, if zu { Rect::new(if musik_an { 14.0 } else { sw / 2.0 - 17.0 }, hoehe() - 100.0, 34.0, 34.0) } else { Rect::new(10.0, hoehe() - 164.0, sw - 20.0, 32.0) }, !zu); }
        if musik_an {
            let b = if zu { Rect::new(if spenden { 56.0 } else { sw / 2.0 - 17.0 }, hoehe() - 100.0, 34.0, 34.0) } else { Rect::new(10.0, hoehe() - 126.0, 32.0, 32.0) };
            rrect(b.x, b.y, b.w, b.h, b.h / 2.0, if ui.hover(b) { Theme::ueberlagerung() } else { Theme::knopf() });
            let m = b.center();
            draw_triangle(vec2(m.x - 6.0, m.y - 6.0), vec2(m.x - 6.0, m.y + 6.0), vec2(m.x + 3.0, m.y), Theme::text());
            draw_rectangle(m.x + 4.0, m.y - 6.0, 2.5, 12.0, Theme::text());
            if ui.hit(b) { musik::weiter(); }
            let t = musik::titel();
            let t = if t.is_empty() { "…" } else { &t };
            if zu { if ui.hover(b) { *ui.tooltip.borrow_mut() = Some(format!("{}: {t}", crate::inhalt::t("ui.musik.jetzt"))); } } // roh
            else { ui.text(crate::inhalt::t("ui.musik.jetzt"), 50.0, b.y + 12.0, 12.0, Theme::gedaempft()); ui.text(&ui.fit(t, 14.0, sw - 60.0), 50.0, b.y + 28.0, 14.0, Theme::text2()); }
        }
        // settings and match day; on a match day its button wears the club's colour
        for (i, (label, p)) in [(crate::inhalt::t("bereich.system"), Page::Optionen), (if heute { crate::inhalt::t("ui.main.heute_spieltag") } else { crate::inhalt::t("bereich.spieltag") }, Page::Spieltag)].into_iter().enumerate() {
            let r = if zu { Rect::new(6.0 + i as f32 * 48.0, hoehe() - 56.0, 44.0, 44.0) } else { Rect::new(10.0, hoehe() - 88.0 + i as f32 * 40.0, sw - 20.0, 38.0) };
            let (voll, h) = (i == 1 && heute, ui.hover(r));
            if voll { rrect(r.x, r.y, r.w, r.h, r.h / 2.0, Theme::verein()); } else if h || v.page == p { rrect(r.x, r.y, r.w, r.h, r.h / 2.0, Theme::knopf()); }
            let f = if voll { Theme::verein_auf() } else if h || v.page == p { Theme::text() } else { Theme::text2() };
            menue_zeichen(10 + i, if zu { r.x + 22.0 } else { r.x + 22.0 }, r.y + r.h / 2.0, f);
            if zu { if h { *ui.tooltip.borrow_mut() = Some(label.to_string()); } } else { ui.text_semi(&ui.fit(label, 16.0, r.w - 52.0), r.x + 44.0, r.y + r.h / 2.0 + 6.0, 16.0, f); }
            if ui.hit(r) && !(c.fired && nur_mit_verein(p)) { v.go(p); }
        }
    }

    /// The head line, left part: title and tabs of the menu entry (line-up and player profile bring their inner tabs);
    /// below it, when the open tab has several pages, the switch between them.
    fn kopf(ui: &mut Ui, v: &mut View, c: &Career, titel: &str, frage: &str) {
        let lb = pages::leiste_breite();
        draw_rectangle(lb, 0.0, breite() - lb, pages::KOPF_H, Theme::leiste());
        draw_rectangle(lb, pages::KOPF_H - 1.0, breite() - lb, 1.0, Theme::linie());
        // label, chosen, counter, the page and its inner tab
        let mut links: Vec<(&str, bool, usize, Option<Page>, usize)> = vec![];
        let mut name = titel;
        if let Some((g, h)) = haupt_von(v.page) {
            let (schluessel, hs) = MENU.get(g).copied().unwrap_or(EINSTELLUNGEN);
            name = crate::inhalt::t(schluessel);
            v.reiter_merk.insert(h.0, v.page);
            v.reiter_merk.insert(schluessel, v.page);
            for x in hs {
                let Some(p) = reiter_ziel(v, *x, c) else { continue };
                let innen = pages::kopf_reiter(p, c);
                if innen.is_empty() { links.push((crate::inhalt::t(x.0), x.0 == h.0, if x.0 == h.0 && x.1.len() > 1 { 0 } else { x.1.iter().map(|y| zaehler(y.0, c)).sum() }, Some(p), 0)); }
                for (i, l) in innen.into_iter().enumerate() { links.push((l, v.page == p && v.tab == i, 0, Some(p), i)); }
            }
        } else { for (i, l) in pages::kopf_reiter(v.page, c).into_iter().enumerate() { links.push((l, v.tab == i, 0, None, i)); } }
        let x1 = x0() + 6.0;
        // long languages or narrow windows: first the search shrinks to its icon, then the letters get smaller
        let (gap, w) = (24.0, |ui: &Ui, l: &(&str, bool, usize, Option<Page>, usize), gr: f32| ui.measure_semi(l.0, gr) + if l.2 > 0 { 8.0 + ui.measure(&l.2.to_string(), 14.0) } else { 0.0 });
        let summe = |ui: &Ui, gr: f32| ui.measure_title(name, 15.0 + gr) + if links.is_empty() { 0.0 } else { 34.0 } + links.iter().map(|l| w(ui, l, gr)).sum::<f32>() + gap * (gr / 17.0) * links.len().saturating_sub(1) as f32;
        let platz = |ui: &Ui, eng: bool| Self::kopf_rechts(ui, v, c, eng).0 - 16.0 - x1;
        let eng = summe(ui, 17.0) > platz(ui, false);
        KOPF_ENG.store(eng, std::sync::atomic::Ordering::Relaxed);
        let frei = platz(ui, eng);
        let gr = [17.0, 16.0, 15.0, 14.0, 13.0, 12.0].into_iter().find(|&g| summe(ui, g) <= frei).unwrap_or(11.0);
        ui.title(name, x1, 43.0, 15.0 + gr, Theme::text());
        let mut x = x1 + ui.measure_title(name, 15.0 + gr) + 34.0;
        if links.is_empty() && !frage.is_empty() { ui.text(&ui.fit(frage, 16.0, frei - (x - x1) + 8.0), x - 10.0, 41.0, 16.0, Theme::text2()); }
        let mut ziel = ui.pad.naechster_reiter(controller::LB, controller::RB, links.iter().position(|l| l.1).unwrap_or(0), links.len()).map(|i| (links[i].3, links[i].4));
        for l in &links {
            let b = w(ui, l, gr);
            let q = Rect::new(x - 6.0, 8.0, b + 12.0, 52.0);
            let h = ui.hover(q);
            ui.text_semi(l.0, x, 32.0 + gr * 0.35, gr, if l.1 || h { Theme::text() } else { Theme::text2() });
            if l.2 > 0 { let z = l.2.to_string(); ui.text(&z, x + b - ui.measure(&z, 14.0), 37.0, 14.0, Theme::text2()); }
            if l.1 { draw_rectangle(x, pages::KOPF_H - 3.0, b, 3.0, Theme::verein()); }
            if ui.hit(q) && !l.1 { ziel = Some((l.3, l.4)); }
            x += b + gap * (gr / 17.0);
        }
        // the pages of the open tab
        let mut x = x0() + 4.0;
        let um = pages::umschalter(v.page, c);
        // the club page walks its own eight tabs first and leaves over their ends (welt.rs)
        if v.page != Page::Vereine { if let Some(i) = ui.pad.naechster_reiter(controller::LT, controller::RT, um.iter().position(|x| x.0 == v.page).unwrap_or(0), um.len()) { ziel = Some((Some(um[i].0), 0)); } }
        for (p, l) in um {
            let (z, sel) = (zaehler(p, c), p == v.page);
            let b = ui.measure_semi(l, 16.0) + 24.0 + if z > 0 { 24.0 } else { 0.0 };
            let q = Rect::new(x, pages::KOPF_H + 14.0, b, 34.0);
            let h = ui.hover(q);
            if sel { draw_rectangle(q.x + 4.0, q.y + q.h - 3.0, q.w - 8.0, 3.0, Theme::verein()); }
            ui.text_semi(l, q.x + 12.0, q.y + 22.0, 16.0, if sel || h { Theme::text() } else { Theme::text2() });
            if z > 0 { ui.text(&z.to_string(), q.x + q.w - 26.0, q.y + 22.0, 14.0, Theme::text2()); }
            if ui.hit(q) && !sel { ziel = Some((Some(p), 0)); }
            x += b;
        }
        if let Some((p, t)) = ziel {
            if let Some(p) = p { v.go(p); }
            v.tab = t; v.scroll = 0.0; v.scrolls.clear(); v.changed_at = get_time() as f32;
            ui.play(crate::id("klick"));
        }
    }

    /// One entry of the menu bar. The keys 1 … 9, 0 open the entries; a click on the office's counter opens the inbox.
    fn menue_zeile(ui: &mut Ui, v: &mut View, c: &Career, g: usize, r: Rect, breit: bool) {
        let Some(ziel) = menue_ziel(v, g, c) else { return };
        let name = crate::inhalt::t(MENU[g].0);
        let sel = haupt_von(v.page).is_some_and(|x| x.0 == g);
        let h = ui.hover(r);
        // the pill: round the icon (narrow) or the whole row (folded out)
        let ph = (r.h - 18.0).clamp(26.0, 34.0);
        let p = if breit { Rect::new(r.x + 8.0, r.y + 3.0, r.w - 16.0, r.h - 6.0) } else { Rect::new(r.x + r.w / 2.0 - 26.0, r.y + (r.h - ph - 18.0) / 2.0, 52.0, ph) };
        if sel { rrect(p.x, p.y, p.w, p.h, p.h / 2.0, Theme::verein()); } else if h { rrect(p.x, p.y, p.w, p.h, p.h / 2.0, Theme::knopf()); }
        let col = if sel { Theme::verein_auf() } else if h { Theme::text() } else { Theme::text2() };
        menue_zeichen(g, if breit { p.x + 26.0 } else { p.x + 26.0 }, p.y + p.h / 2.0, col);
        let z = menue_zaehler(g, c);
        if breit { ui.text_semi(&ui.fit(name, 17.0, p.w - if z > 0 { 100.0 } else { 58.0 }), p.x + 50.0, p.y + p.h / 2.0 + 6.0, 17.0, col); }
        else {
            let g = (14.0 * (r.w - 8.0) / ui.measure_semi(name, 14.0).max(1.0)).min(14.0);
            ui.text_center(name, r.x + r.w / 2.0, p.y + p.h + 16.0, g, if sel || h { Theme::text() } else { Theme::text2() });
        }
        if z > 0 {
            let s = z.to_string();
            let w = (ui.measure_semi(&s, 13.0) + 12.0).max(22.0);
            let m = if breit { Rect::new(p.x + p.w - w - 12.0, p.y + p.h / 2.0 - 11.0, w, 22.0) } else { Rect::new((p.x + p.w - 6.0).min(r.x + r.w - w - 4.0), p.y - 6.0, w, 22.0) };
            rrect(m.x, m.y, m.w, m.h, 11.0, Theme::text());
            ui.text_center(&s, m.x + m.w / 2.0, m.y + 16.0, 13.0, Theme::grund());
            if g == 0 && ui.hit(m) { v.go(Page::Posteingang); }
            // the number at the squad: who it counts, and the page where they stand (Kai 27.12.)
            if g == 1 {
                if ui.hover(m) { *ui.tooltip.borrow_mut() = Some(crate::tf!("ui.pages.spieler_sind_unzufrieden", z)); }
                if ui.hit(m) { v.go(Page::Kabine); }
            }
        }
        let key = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8, KeyCode::Key9, KeyCode::Key0][g];
        let taste = is_key_pressed(key) && v.modal == Modal::None && !v.market_focus && v.page != Page::Posteingang && v.page != Page::Presse && v.page != Page::Spieltag && v.page != Page::Kabine;
        if ui.hit(r) || taste { v.go(ziel); }
    }

    /// The button to the donation page (supporter.rs): a heart, with its label in the wide bar, as a tooltip when folded.
    fn spenden_knopf(ui: &mut Ui, r: Rect, breit: bool) {
        let h = ui.hover(r);
        rrect(r.x, r.y, r.w, r.h, r.h / 2.0, if h { Theme::verein() } else { Theme::erhoehung() });
        let (hx, hy) = (if breit { r.x + 18.0 } else { r.x + r.w / 2.0 }, r.y + r.h / 2.0);
        let farbe = if h { Theme::verein_auf() } else { hex(0xe0565b) };
        draw_circle(hx - 3.2, hy - 2.0, 3.8, farbe);
        draw_circle(hx + 3.2, hy - 2.0, 3.8, farbe);
        draw_triangle(vec2(hx - 6.9, hy - 0.8), vec2(hx + 6.9, hy - 0.8), vec2(hx, hy + 6.5), farbe);
        let label = crate::inhalt::t("ui.supporter.knopf");
        if breit { ui.text_semi(&ui.fit(label, 15.0, r.w - 44.0), r.x + 34.0, r.y + r.h / 2.0 + 5.0, 15.0, if h { Theme::verein_auf() } else { Theme::text() }); }
        else if h { *ui.tooltip.borrow_mut() = Some(label.to_string()); }
        if ui.hit(r) { supporter::oeffnen(); }
    }

    // ------------------------------------------------------------ start test
    fn start_test_step(&mut self) -> bool {
        if self.start_lauf.is_some() { return false; } // the career is being made in the background
        let st = self.starttest.as_mut().unwrap();
        st.frame += 1;
        if st.frame % 6 != 0 { return false; }
        let s = &mut self.start;
        let (rx, ry, rw, rh) = (510.0, 190.0, 830.0, 650.0);
        let mut ende = st.frame > 3000;
        match st.stage {
            0 => {
                if s.step == MODUS { s.step = 0; }
                if let Some(w) = &st.welt { s.db_path = w.clone(); self.ui.inject_click = Some(vec2(rx + rw - 90.0, ry + 256.0)); } // Prüfen
                else { self.ui.inject_click = Some(vec2(rx + 170.0, ry + rh - 34.0)); } // Eingebaute Probewelt
                st.stage = 1;
            }
            1 => {
                if st.welt.is_some() && s.step == 0 {
                    if s.welt.is_some() { self.ui.inject_click = Some(vec2(rx + rw - 120.0, ry + rh - 34.0)); } // WEITER
                    else if !s.error.is_empty() { st.steps.push((crate::id("welt").into(), false, s.error.clone())); ende = true; }
                } else if s.step == 1 {
                    let w = self.template.as_ref().unwrap();
                    st.steps.push((crate::id("welt").into(), true, crate::tf!("ui.main.welt_geladen_ligen_vereine", w.leagues.len(), w.clubs.len())));
                    let best = (0..w.clubs.len()).max_by(|a, b| w.clubs[*a].level.partial_cmp(&w.clubs[*b].level).unwrap()).unwrap();
                    st.team = w.clubs[best].name.clone();
                    s.such = st.team.chars().take(5).collect();
                    st.stage = 2;
                }
            }
            2 => { self.ui.inject_click = Some(vec2(rx + 300.0, ry + 92.0 + 18.0)); st.stage = 3; } // first hit
            3 => {
                let w = self.template.as_ref().unwrap();
                let ok = s.team.map(|t| w.clubs[t].name == st.team).unwrap_or(false);
                st.steps.push((crate::id("verein").into(), ok, crate::tf!("ui.main.suche", s.such, s.team.map(|t| w.clubs[t].name.clone()).unwrap_or(crate::inhalt::t("ui.wort.nichts").into()))));
                if !ok { ende = true; } else { self.ui.inject_click = Some(vec2(rx + rw - 120.0, ry + rh - 34.0)); st.stage = 4; }
            }
            4 => {
                if s.step == 2 { s.coach = "Test Trainer".into(); self.ui.inject_click = Some(vec2(rx + rw - 120.0, ry + rh - 37.0)); st.stage = 5; } // roh
            }
            5 => {
                if s.step == 3 { st.steps.push((crate::id("trainer").into(), true, crate::inhalt::t("ui.main.trainername_uebernommen").into())); self.ui.inject_click = Some(vec2(rx + 170.0, ry + rh - 45.0)); st.stage = 6; }
            }
            _ => {
                let ok = self.screen == Screen::Game && self.career.as_ref().map(|c| c.club().name == st.team && c.coach == "Test Trainer").unwrap_or(false); // roh
                st.steps.push((crate::id("start").into(), ok, crate::tf!("ui.main.karriere_gestartet", self.career.as_ref().map(|c| c.club().name.clone()).unwrap_or_default())));
                ende = true;
            }
        }
        if ende {
            if st.stage < 6 && st.steps.iter().all(|x| x.1) { st.steps.push((crate::id("ablauf").into(), false, crate::tf!("ui.main.haengt_in_stufe_schritt", st.stage, s.step + 1))); }
            let steps: Vec<serde_json::Value> = st.steps.iter().map(|(s, p, d)| serde_json::json!({"step": s, "passed": p, "detail": d})).collect();
            let _ = std::fs::write(&st.path, serde_json::to_string_pretty(&serde_json::json!({"version": 1, "steps": steps})).unwrap());
        }
        ende
    }

    // ------------------------------------------------------------ round of all pages with the controller
    /// `--controller-rundgang <report.json>`: every page with its tabs, the windows and the start steps, one after the
    /// other: which clickable places the cross does not reach, and which lie wholly under another one.
    fn rundgang_schritt(&mut self) -> bool {
        if self.career.is_none() { return false; } // away in the background for a moment
        let r = self.rundgang.as_mut().unwrap();
        r.frame += 1;
        self.ui.pad.an = true;
        // the days before the first page and the first pictures of each page settle first
        if r.frame % 14 != 0 { return false; }
        if let Some(n) = r.jetzt.take() {
            let orte = self.ui.fokus_plaetze(self.ui.fokus_orte.clone());
            let weg = controller::unerreichbar(&orte);
            let zu: Vec<Rect> = orte.iter().filter(|o| !crate::ui::fokus_blatt(o)).filter(|o| { let p = controller::klickpunkt(&orte, **o); orte.iter().find(|x| x.contains(p)) != Some(*o) }).copied().collect();
            let l = |v: &[Rect]| v.iter().map(|o| format!("{:.0},{:.0} {:.0}x{:.0}", o.x, o.y, o.w, o.h)).collect::<Vec<_>>(); // roh
            r.bericht.push(serde_json::json!({"seite": n, "plaetze": orte.len(), "unerreichbar": l(&weg), "verdeckt": l(&zu)})); // roh
            let _ = std::fs::write(&r.path, serde_json::to_string_pretty(&r.bericht).unwrap());
            // the inner tabs of the page
            if self.screen == Screen::Game && self.v.modal == pages::Modal::None {
                let c = self.career.as_ref().unwrap();
                let tabs = pages::kopf_reiter(self.v.page, c).len().max(if self.v.page == pages::Page::Vereine || pages::umschalter(self.v.page, c).is_empty() { self.ui.pad.reiter_n.get() } else { 0 });
                if r.tab + 1 < tabs { r.tab += 1; self.v.tab = r.tab; r.jetzt = Some(format!("{:?}/{}", self.v.page, r.tab)); return false; }
            }
        }
        self.ui.pad.reiter_n.set(0);
        r.tab = 0; // a page may set its tab itself, so the round counts on its own
        let c = self.career.as_mut().unwrap();
        c.feiern.clear(); c.auslosungen.clear();
        self.v.ds_frage = 0; self.v.modal = pages::Modal::None;
        let seiten: Vec<pages::Page> = [pages::Page::Spieltag].into_iter().chain(pages::MENU.iter().chain([&pages::EINSTELLUNGEN]).flat_map(|m| m.1.iter().flat_map(|h| h.1.iter().map(|x| x.0)))).chain([pages::Page::Spielerprofil]).collect();
        let p = c.squad()[3];
        let fenster = [pages::Modal::Aktionen(p), pages::Modal::Anfrage(c.world.clubs[(c.own + 1) % c.world.clubs.len()].id as usize % c.world.players.len(), false), pages::Modal::Suche, pages::Modal::Spielplan(c.own), pages::Modal::Details(p), pages::Modal::Entlassen(p), pages::Modal::ScoutsPause];
        let i = r.i;
        r.i += 1;
        if let Some(s) = seiten.get(i) { self.v.sel_player = Some(p); self.v.go(*s); r.jetzt = Some(format!("{s:?}/0")); }
        else if let Some(m) = fenster.get(i - seiten.len()) { self.v.go(pages::Page::Kader); self.v.modal = *m; r.jetzt = Some(format!("{m:?}")); }
        else if let Some(s) = [MODUS, 0, 1, 2, 3].get(i - seiten.len() - fenster.len()) {
            self.screen = Screen::Start;
            if *s != MODUS && self.template.is_none() { self.template = Some(Self::builtin_world()); }
            if *s >= 1 { self.start.team = Some(0); self.start.coach = "Test Trainer".into(); } // roh
            self.start.step = *s;
            r.jetzt = Some(format!("Start/{s}")); // roh
        } else { return true; }
        false
    }

    // ------------------------------------------------------------ self-test
    fn self_test_step(&mut self) -> bool {
        // a day running in the background has the career: wait for it (the career is back in the next frames)
        if self.tag_lauf.is_some() || self.career.is_none() { return false; }
        let st = self.selftest.as_mut().unwrap();
        st.frame += 1;
        let f = st.frame;
        let c = self.career.as_ref().unwrap();
        match st.stage {
            0 => { st.day0 = c.world.day; st.stage = 1; }
            1 => {
                // press the "Weiter" button like a player would, every 4 frames
                if f % 4 == 0 { self.ui.inject_click = Some(vec2(1230.0, 27.0)); }
                let d = c.world.day - st.day0;
                if d >= 5 || f > 200 {
                    st.steps.push((crate::id("move").into(), d >= 3, crate::tf!("ui.main.tag_schritt_per_knopf_tage", d, date::short(c.world.season, st.day0), date::short(c.world.season, c.world.day))));
                    st.stage = 2;
                }
            }
            2 => {
                // keep pressing until the match day page opens, then kick off and play the match
                if self.v.page != Page::Spieltag {
                    if f % 3 == 0 { self.ui.inject_click = Some(vec2(1230.0, 27.0)); }
                    if f > 900 { st.steps.push((crate::id("act").into(), false, crate::inhalt::t("ui.main.kein_spieltag_erreicht").into())); st.stage = 3; }
                } else {
                    let c = self.career.as_mut().unwrap();
                    let before = c.world.table(c.league()).iter().find(|r| r.club == c.own).map(|r| r.p).unwrap_or(0);
                    let res = c.prepare_match(None);
                    let (hn, an, hg, ag) = (c.world.clubs[res.h].name.clone(), c.world.clubs[res.a].name.clone(), res.hg, res.ag);
                    let nratings = res.ratings.len();
                    c.apply_own_match(res);
                    let after = c.world.table(c.league()).iter().find(|r| r.club == c.own).map(|r| r.p).unwrap_or(0);
                    let ok = after == before + 1 && nratings >= 22 && c.end_day().is_ok();
                    st.steps.push((crate::id("act").into(), ok, crate::tf!("ui.main.spiel_gespielt_spielernoten_tabelle_spie", hn, an, hg, ag, nratings, before, after)));
                    self.v.go(Page::Zentrale);
                    st.stage = 3;
                }
            }
            3 => {
                if f % 30 == 0 {
                    let seen = &self.v.hud_seen;
                    let c = self.career.as_ref().unwrap();
                    let has_date = seen.iter().any(|s| s.contains(&date::long(c.world.season, c.world.day)));
                    let ok = has_date && seen.iter().any(|s| s == &c.club().name) && seen.iter().any(|s| s == "Weiter"); // roh
                    st.steps.push((crate::id("hud").into(), ok, crate::tf!("ui.main.kopfleiste_gezeichnet_datum_verein_weite", date::long(c.world.season, c.world.day), c.club().name, c.world.rank_of(c.own), c.world.leagues[c.league()].name)));
                    let steps: Vec<serde_json::Value> = st.steps.iter().map(|(s, p, d)| serde_json::json!({"step": s, "passed": p, "detail": d})).collect();
                    let out = serde_json::json!({"version": 1, "steps": steps});
                    let _ = std::fs::write(&st.path, serde_json::to_string_pretty(&out).unwrap());
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

#[macroquad::main(conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    // first start after the rename: the old folders move to CalcioM's names before anything writes there
    if !cfg!(test) { fl27::umzug(); }
    // one line at every start, so calciom.log always exists for bug reports (Discord 24.11.: not found on Windows)
    if !cfg!(test) && !args.iter().any(|a| a == "--screenshot") { fl27::log(&format!("CalcioM {} gestartet ({})", env!("CARGO_PKG_VERSION"), std::env::consts::OS)); fl27::unter_wine(); fl27::protokolle_sichern(); } // roh
    // a crash leaves a report, the next start asks whether to send it
    if !cfg!(test) && !args.iter().any(|a| a == "--screenshot") { bericht::absturz_pruefen(); bericht::absturz_haken(); }
    if std::env::var("CALCIOM_DIALOG").is_ok_and(|d| d == crate::id("bericht")) { bericht::zeigen(); } // preview
    let arg = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let shot = arg(crate::id("--screenshot"));
    let rundgang = arg(crate::id("--controller-rundgang"));
    // --vorschau: the preview career of CALCIOM_WELT / CALCIOM_VEREIN / CALCIOM_PAGE, but the program keeps running (phone test)
    let vorschau = shot.clone().or(rundgang.clone()).or(args.iter().any(|a| a == "--vorschau").then(String::new)); // roh
    if let Some(i) = args.iter().position(|a| a == crate::id("--neue-karriere")) {
        let g = |k: usize| args.get(i + k).cloned().unwrap_or_default();
        match altimport::neue_karriere(&g(1), &g(2), &g(3)) { Ok(t) => { println!("{t}"); std::process::exit(0) } Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
    }
    // calciom --laender-nachtragen <save.json> <world folder> <country,country,…>: countries of another world into a career
    if let Some(i) = args.iter().position(|a| a == "--laender-nachtragen") { // roh
        let g = |k: usize| args.get(i + k).cloned().unwrap_or_default();
        match nachtragen::kommando(&g(1), &g(2), &g(3)) { Ok(t) => { println!("{t}"); std::process::exit(0) } Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
    }
    // calciom --ruhestand-nachtragen <save.json> [year] [--zurueck "A,B"] / --ruhestand-liste <save.json> <list.md> [year] …: former players of an
    // older save matched against SoFIFA: back while under contract, otherwise career end in that summer (ruhestand.rs)
    if let Some(i) = args.iter().position(|a| a == "--ruhestand-nachtragen" || a == "--ruhestand-liste") { // roh
        let g = |k: usize| args.get(i + k).map(|s| s.as_str());
        let liste = args[i] == "--ruhestand-liste"; // roh
        // --zurueck "Name,Name": these come back in any case; the year is the next argument that is a number
        let immer = args.iter().position(|a| a == "--zurueck").and_then(|k| args.get(k + 1)).cloned().unwrap_or_default(); // roh
        let jahr = g(if liste { 3 } else { 2 }).filter(|x| x.parse::<u32>().is_ok());
        match ruhestand::kommando(g(1).unwrap_or_default(), jahr, if liste { g(2) } else { None }, &immer) { Ok(t) => { println!("{t}"); std::process::exit(0) } Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
    }
    // calciom --anstoss-nachtragen <save.json>: kick-off times of an older save's future matches by today's rules
    if let Some(i) = args.iter().position(|a| a == "--anstoss-nachtragen") { // roh
        match nachtragen::anstoss_kommando(&args.get(i + 1).cloned().unwrap_or_default()) { Ok(t) => { println!("{t}"); std::process::exit(0) } Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
    }
    // pesm --kalibrieren <seasons> [<league>]: the calibration report (Statistik Teil 9)
    if let Some(i) = args.iter().position(|a| a == "--kalibrieren") { // roh
        let n = args.get(i + 1).and_then(|x| x.parse().ok()).unwrap_or(1);
        println!("{}", kalibrieren::lauf(n, args.get(i + 2).map(|s| s.as_str())));
        std::process::exit(0);
    }
    // pesm --taktik-zeigen / --taktik-setzen / --formation-kopieren: probe tool for the in-game test (taktikprobe.rs)
    if let Some(r) = taktikprobe::kommando(&args) { match r { Ok(t) => { println!("{t}"); std::process::exit(0) } Err(e) => { eprintln!("{e}"); std::process::exit(1) } } }
    // pesm --import-alt <json> <alte-karriere> <welt>: a career of the Python version as a new career (altimport.rs)
    if let Some(i) = args.iter().position(|a| a == crate::id("--import-alt")) {
        let (j, alt, welt) = (args.get(i + 1).cloned().unwrap_or_default(), args.get(i + 2).cloned().unwrap_or_default(), args.get(i + 3).cloned().unwrap_or_default());
        match altimport::kommando(&j, &alt, &welt) { Ok(t) => { println!("{t}"); std::process::exit(0) } Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
    }
    // calciom --import-ml <save> [<welt>]: a career from a Master League save of FL27 (mlimport.rs), the save is only read
    if let Some(i) = args.iter().position(|a| a == crate::id("--import-ml")) {
        match mlimport::kommando(&args.get(i + 1).cloned().unwrap_or_default(), args.get(i + 2).map(|s| s.as_str())) { Ok(t) => { println!("{t}"); std::process::exit(0) } Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
    }
    // calciom --fl27-dump <out.json> [<Player.bin>]: all stat kinds of the running FL27 match, read only (docs/FL27_SPEICHER_ARTEN.md)
    if let Some(i) = args.iter().position(|a| a == crate::id("--fl27-dump")) {
        let pb = args.get(i + 2).and_then(|p| pesdb::PlayerBin::load(std::path::Path::new(p)).ok());
        let wer = |pid: u32| pb.as_ref().and_then(|b| b.index.get(&pid).map(|&j| (b.name(j), pesdb::POS[b.position(j).min(12) as usize].to_string()))).unwrap_or_default();
        let r = fl27::finder().and_then(|m| m.ok_or_else(|| "FL27 läuft nicht".to_string())).and_then(|mut m| { // roh
            let d = fl27::rohdump(m.as_mut(), &wer);
            std::fs::write(args.get(i + 1).cloned().unwrap_or_default(), serde_json::to_string_pretty(&d).unwrap_or_default()).map(|_| format!("{} Blöcke", d["bloecke"].as_array().map_or(0, |a| a.len()))).map_err(|e| e.to_string()) // roh
        });
        match r { Ok(t) => { println!("{t}"); std::process::exit(0) } Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
    }
    // calciom --live-taktik <pesdb> <team> …: one change of the opponent's tactic in a test match, by hand (livetest.rs)
    if let Some(i) = args.iter().position(|a| a == crate::id("--live-taktik")) {
        match livetest::kommando(&args[i + 1..]) { Ok(t) => println!("{t}"), Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
        return;
    }
    // calciom --taktik-lesen [<seconds>] [<log file>]: the live tactic of both sides, read only (docs/LIVE-WECHSEL.md)
    if let Some(i) = args.iter().position(|a| a == crate::id("--taktik-lesen")) {
        if let Err(e) = taktiklesen::kommando(&args[i + 1..]) { eprintln!("{e}"); std::process::exit(1) }
        std::process::exit(0)
    }
    // calciom --verletzung-auswerten [<folder>]: what changed only at the injured player in the recordings (verletzungssuche.rs)
    if let Some(i) = args.iter().position(|a| a == crate::id("--verletzung-auswerten")) {
        match verletzungssuche::auswerten(&args.get(i + 1).map_or_else(verletzungssuche::ordner, std::path::PathBuf::from)) { Ok(t) => { println!("{t}"); std::process::exit(0) } Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
    }
    let selftest = arg(crate::id("--self-test"));
    // check runs never touch the real FL27 process or game folder (fl27::testmodus)
    if shot.is_some() || selftest.is_some() || rundgang.is_some() || args.iter().any(|a| a == crate::id("--start-test")) { std::env::set_var("CALCIOM_TESTMODUS", "1"); }
    if arg(crate::id("--start-test")).is_some() {
        // never the person's careers: a fresh folder of its own, whatever the environment says
        let d = std::env::temp_dir().join(format!("calciom-starttest-{}", std::process::id())).join(crate::id("karrieren"));
        let _ = std::fs::create_dir_all(&d);
        std::env::set_var("CALCIOM_KARRIEREN", &d);
    }
    // the clubs' colours come from the kits: opening the game's archives takes a second or two, so it starts right away
    std::thread::spawn(|| crate::trikots::von_team(0));
    let mut app = App::new().await;
    // the start picture only on a plain start (previews, tests and command-line runs go straight on); CALCIOM_PAGE=splash shows it
    if (args.len() > 1 || std::env::var("CALCIOM_KARRIEREN").is_ok()) && std::env::var("CALCIOM_PAGE").as_deref() != Ok(crate::id("splash")) { app.screen = Screen::Start; }
    if shot.is_none() { update::pruefen(); }
    // Einstellungen → Sprache (sprache.txt); preview aid: CALCIOM_SPRACHE=en|de overrides it (e.g. for --screenshot)
    inhalt::sprache_setzen(inhalt::sprache_aus(&std::env::var("CALCIOM_SPRACHE").unwrap_or_else(|_| std::fs::read_to_string(sprache_file()).unwrap_or_default())));
    world::geldanzeige_setzen(world::Geldanzeige::aus(&std::fs::read_to_string(pages::geld_file()).unwrap_or_default()));
    if (shot.is_some() && !matches!(std::env::var("CALCIOM_PAGE").as_deref(), Ok("start" | "splash"))) || selftest.is_some() || rundgang.is_some() { app.new_demo_career(); } // roh
    // previews and check runs show the page itself and stay offline (CALCIOM_ERSTFRAGE=1 shows the packs of the setup, =2 with its button pressed)
    match std::env::var("CALCIOM_ERSTFRAGE").as_deref() {
        Ok("2") => pakete::einrichten(),
        Err(_) if std::env::var_os("CALCIOM_TESTMODUS").is_some() => pakete::trotzdem_weiter(),
        _ => pakete::beim_start(),
    }
    // preview aid: CALCIOM_PAGE=start CALCIOM_KARRIEREN_BEISPIEL=1 shows the list with two example careers (in the preview's own
    // folder, never the person's), one with backups, and the question before deleting the second
    if shot.is_some() && std::env::var("CALCIOM_KARRIEREN_BEISPIEL").is_ok() {
        for (k, verein) in [crate::id("Bayern"), crate::id("Dortmund")].iter().enumerate() {
            let w = App::builtin_world();
            let verein = if std::env::var("CALCIOM_KARRIEREN_BEISPIEL").as_deref() == Ok("2") { crate::id("Bayern") } else { *verein };
            let own = w.clubs.iter().position(|c| c.name.contains(verein)).unwrap_or(k);
            let mut c = Career::new(w, own, crate::inhalt::t("ui.main.fabian_trainer"));
            if std::env::var("CALCIOM_KARRIEREN_BEISPIEL").as_deref() != Ok("2") { c.save_name = format!("{}{}", crate::id("Beispiel"), k + 1); } // "2": the names CalcioM gives, twice the same club
            for _ in 0..(3 - 2 * k) { let _ = c.save_mit_sicherung(); }
        }
        app.start.saves = game::list_saves();
        app.start.offen = app.start.saves.iter().find(|p| p.to_string_lossy().contains(crate::id("Beispiel1"))).cloned();
        app.start.loeschen = app.start.saves.iter().find(|p| p.to_string_lossy().contains(crate::id("Beispiel2"))).cloned();
    }
    // preview aid: CALCIOM_PAGE=start CALCIOM_SUCHE=<text> [CALCIOM_WELT=<Weltordner>] shows the club step with that search
    if let (Some(_), Ok(q)) = (&shot, std::env::var("CALCIOM_SUCHE")) {
        let welt = std::env::var("CALCIOM_WELT").ok().map(std::path::PathBuf::from);
        app.template = Some(welt.as_ref().and_then(|w| World::from_pesdb(&w.join("common/etc/pesdb"), 7).ok()).unwrap_or_else(App::builtin_world));
        app.start.welt = welt;
        app.start.step = 1; app.start.such = q; app.start.such_focus = true;
        // CALCIOM_VEREIN=<name> with an empty search: that club chosen in the list of its league
        if let (true, Ok(n)) = (app.start.such.is_empty(), std::env::var("CALCIOM_VEREIN")) { let w = app.template.as_ref().unwrap(); if let Some(t) = w.clubs.iter().position(|c| c.name == n) { app.start.team = Some(t); app.start.league = w.clubs[t].league; app.start.liga_zeigen = true; } }
        // CALCIOM_SCHRITT=2|3: the coach step or the summary of a start without a club
        if let Ok(n) = std::env::var("CALCIOM_SCHRITT") { app.start.step = n.parse().unwrap_or(2); app.start.ohne = true; app.start.coach = crate::id("Max Muster").into(); app.start.angebot_modus = 2; }
        // CALCIOM_LIVE=<club>: the live overview of that club, read now (the sources as in the game, locally)
        if let Ok(v) = std::env::var("CALCIOM_LIVE") {
            // CALCIOM_LIVE_PAKETE=<folder of packs>: copied into the preview's own data folder first
            if let Ok(q) = std::env::var("CALCIOM_LIVE_PAKETE") {
                for id in [crate::id("live-quellen"), crate::id("echte-saison-live")] {
                    let ziel = fl27::datenordner().join(crate::id("pakete")).join(id);
                    let _ = std::fs::create_dir_all(fl27::datenordner().join(crate::id("pakete")));
                    let _ = std::process::Command::new(crate::id("cp")).args([crate::id("-r"), &format!("{q}/{id}"), &ziel.to_string_lossy()]).status(); // roh
                }
            }
            let w = app.template.as_ref().unwrap();
            if let Some(t) = w.clubs.iter().position(|c| c.name == v) {
                app.start.team = Some(t); app.start.ohne = false; app.start.modus = 1; app.start.step = 3; app.start.coach = crate::id("Max Muster").into();
                app.start.live = Some(livestart::holen(w, t, false, &|_| {}));
                if let Some(Ok(st)) = &app.start.live { for a in st.fehlend.iter().filter(|a| a.verein == w.clubs[t].id && !a.sperre) { if let Some(p) = livestart::spieler_finden(w, t, &a.name) { app.start.live_verletzt.push((w.players[p].id, a.tage)); } } }
            }
        }
        // CALCIOM_CHALLENGE=1: the last step with the challenges, for the first club
        if std::env::var("CALCIOM_CHALLENGE").is_ok() { app.start.team = Some(0); app.start.ohne = false; app.start.modus = 2; app.start.step = 3; }
        // CALCIOM_STARTEN=1: the career start itself, for the loading card
        if std::env::var("CALCIOM_STARTEN").is_ok() { app.start.ohne = false; app.start_neu(); }
        // CALCIOM_MODUS=1: the first step, the choice of the mode
        if std::env::var("CALCIOM_MODUS").is_ok() { app.start.step = MODUS; }
        // CALCIOM_LAENDER=1: with the country choice of the summary on
        if std::env::var("CALCIOM_LAENDER").is_ok() { app.start.laender_wahl = true; let alle = start_laender(app.template.as_ref().unwrap()); app.start.laender = alle.iter().take(10).cloned().collect(); app.start.beobachten = alle.into_iter().skip(10).collect(); }
    }
    // preview aid: CALCIOM_PAGE=start CALCIOM_ML=<Master League save> shows the import preview (the save is only read)
    if let (Some(_), Ok(f)) = (&shot, std::env::var("CALCIOM_ML")) {
        if let Ok(st) = mlimport::lesen(std::path::Path::new(&f)) { if let Ok((w, n)) = mlimport::welt_waehlen(&st) { let v = mlimport::vorschau(&st, &w, n); app.start.ml = Some((st, w, v)); } }
    }
    // preview aid: CALCIOM_WELT=<Weltordner> plays the preview on a real world (own club: the strongest of its first league)
    if let (Some(_), Ok(wp), true) = (&vorschau, std::env::var("CALCIOM_WELT"), std::env::var("CALCIOM_PAGE").as_deref() != Ok(crate::id("start"))) {
        if let Ok(mut w) = World::from_pesdb(&std::path::Path::new(&wp).join("common/etc/pesdb"), 7) {
            // CALCIOM_VEREIN=<Name>: that club (else the strongest of the first league)
            let own = std::env::var("CALCIOM_VEREIN").ok().and_then(|n| w.clubs.iter().position(|c| c.name == n))
                .unwrap_or_else(|| w.leagues[0].teams.iter().copied().max_by(|a, b| w.clubs[*a].level.partial_cmp(&w.clubs[*b].level).unwrap()).unwrap_or(0));
            // CALCIOM_BEOBACHTEN=1: every other country watch-only (beobachten.rs)
            if std::env::var_os("CALCIOM_BEOBACHTEN").is_some() { let land = w.leagues[w.clubs[own].league].land.clone(); let b: Vec<usize> = (0..w.leagues.len()).filter(|&l| w.leagues[l].land != land).collect(); w.beobachten_setzen(&b); }
            let mut c = Career::new(w, own, crate::inhalt::t("ui.main.fabian_trainer"));
            c.fl27_welt = wp.clone();
            // CALCIOM_KOOP_SUCHE=1: a farm-team search runs (applications come during CALCIOM_DAYS)
            if std::env::var("CALCIOM_KOOP_SUCHE").is_ok() { let _ = c.koop_suche_starten(crate::farm::KoopSuche { bis: 0, nur_land: true, stufe_von: 1, stufe_bis: 2, plaetze: 3, max_betrag: c.koop_rahmen() }); }
            app.career = Some(c);
            app.screen = Screen::Game;
        }
    }
    // preview aid: CALCIOM_SPIELSTAND=<copy of a career .json> shows that career (only read; saves go to CALCIOM_KARRIEREN)
    if let (Some(_), Ok(f)) = (&vorschau, std::env::var("CALCIOM_SPIELSTAND")) {
        match game::load(std::path::Path::new(&f)) { Ok(c) => { app.career = Some(c); app.screen = Screen::Game; } Err(e) => eprintln!("CALCIOM_SPIELSTAND: {e}") } // roh
    }
    // preview aid for checks: CALCIOM_PAGE=kader|aufstellung|... opens that page, CALCIOM_DAYS=n advances days first
    if let (Ok(pg), Some(_), true) = (std::env::var("CALCIOM_PAGE"), &vorschau, app.career.is_some()) {
        // CALCIOM_AUFTRAG=<group>: a player search of the first scout in the own league starts first (preview of assignments)
        if let (Ok(g), Some(c)) = (std::env::var("CALCIOM_AUFTRAG"), app.career.as_mut()) {
            let x = crate::auftraege::Auftrag { art: crate::auftraege::SUCHE, scout: c.scouts[0].name.clone(), gruppe: g, alter_min: 17, alter_max: 30, liga: Some(c.league()), ..Default::default() };
            let _ = c.auftrag_anlegen(x, 14);
        }
        // CALCIOM_AUS=<feature,feature>: those features switched off (before the days: e.g. no sacking on the way)
        if let Ok(a) = std::env::var("CALCIOM_AUS") { app.career.as_mut().unwrap().aus = a.split(',').map(String::from).collect(); }
        // CALCIOM_BAUM_BILD=1: "save as image" on the bracket pressed (preview of the export)
        if std::env::var_os("CALCIOM_BAUM_BILD").is_some() { pages::turnierbaum_bild_wuenschen(); }
        // CALCIOM_ZST=1: every job handed over before the days run (zustaendig.rs)
        if std::env::var("CALCIOM_ZST").is_ok() { let c = app.career.as_mut().unwrap(); c.zst.an = [true; 4]; c.co_press = true; }
        if let Ok(n) = std::env::var("CALCIOM_DAYS").unwrap_or_default().parse::<u32>() {
            let c = app.career.as_mut().unwrap();
            for _ in 0..n { if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); c.answer_press(Some(0)); } let _ = c.end_day(); }
        }
        // CALCIOM_THEMA=1: the "per competition" theme on; CALCIOM_BIS_SPIELTAG=1: on to the next matchday (not played)
        if std::env::var("CALCIOM_THEMA").is_ok() { app.career.as_mut().unwrap().thema_wettbewerb = true; }
        // CALCIOM_SAISONENDE=1: straight to the season's end after the days (season review, strength at the end)
        if std::env::var("CALCIOM_SAISONENDE").is_ok() { let c = app.career.as_mut().unwrap(); c.world.day = crate::date::SEASON_DAYS - 1; let _ = c.end_day(); }
        if std::env::var("CALCIOM_BIS_SPIELTAG").is_ok() { let c = app.career.as_mut().unwrap(); for _ in 0..14 { if c.today_match().is_some() { break; } let _ = c.end_day(); } }
        app.career.as_mut().unwrap().rueckblick.oeffnen = false;
        let p = match pg.as_str() { "rueckblick" => Page::Saisonrueckblick, "zustaendig" => Page::Zustaendig, "kit" => Page::Kits, "posteingang" => Page::Posteingang, "kalender" => Page::Kalender, "awards" => Page::Awards, "privat" => Page::Privat, "uefa" => Page::Uefa, "spielplan" => Page::Spielplan, "trainerbaum" => Page::TrainerBaum, "vereinsstatistik" => Page::Vereinsstatistik, "kadermeldung" => Page::Kadermeldung, "thebest" => Page::TheBest, "ligapreise" => Page::LigaPreise, "kader" => Page::Kader, "aufstellung" => Page::Aufstellung, "training" => Page::Training, "medizin" => Page::Medizin, "praesidium" => Page::Praesidium, "finanzen" => Page::Finanzen, "trainer" => Page::Trainer, "transfermarkt" => Page::Transfermarkt, "transfernews" => Page::TransferNews, "verhandlungen" => Page::Verhandlungen, "scouting" => Page::Scouting, "akademie" => Page::Akademie, "tabellen" => Page::Tabellen, "presse" => Page::Presse, "spieltag" => Page::Spieltag, "kabine" => Page::Kabine, "optionen" => Page::Optionen, "ziele" => Page::Ziele, "manager" => Page::Manager, "stadion" => Page::Stadion, "personalmarkt" => Page::Personalmarkt, "geschichte" => Page::Geschichte, "tagebuch" => Page::Tagebuch, "klima" => Page::Klima, "marken" => Page::Marken, "kaderplanung" => Page::Kaderplanung, "vergleich" => Page::Vergleich, "vorbereitung" => Page::Vorbereitung, "analyse" => Page::Analyse, "zeitung" => Page::Zeitung, "fans" => Page::Fans, "ranglisten" => Page::Ranglisten, "vereine" => Page::Vereine, "vereinswelt" => Page::Vereinswelt, "portal" => Page::Portal, "handbuch" => Page::Handbuch, "regeln" => Page::Regeln, "profi" => Page::Profi, "spielerprofil" => Page::Spielerprofil, "zentrale" => Page::Zentrale, "kooperationen" => Page::Kooperationen, "zweite" => Page::ZweiteMannschaft, "jugendnetz" => Page::Jugendnetz, "merkliste" => Page::Merkliste, "trainerteam" => Page::Trainerteam, "nationalteams" => Page::Nationalteams, "ntwettbewerbe" => Page::NtWettbewerbe, "u21" => Page::U21Teams, "u21wettbewerbe" => Page::U21Wettbewerbe, "spiele" => Page::Spiele, "bilanz" => Page::Bilanz, "zusagen" => Page::Zusagen, "galerie" => Page::Galerie, _ => Page::Zentrale };
        app.v.go(p);
        // CALCIOM_ZUSAGEN=1: a few promises for the page "My promises"
        if std::env::var_os("CALCIOM_ZUSAGEN").is_some() {
            let c = app.career.as_mut().unwrap();
            let (s, abs) = (c.squad(), c.abs());
            for (k, art) in ["spielzeit", "gehalt", "freigabe", "vertrag", "rolle"].iter().enumerate() { c.versprechen_geben(s[k * 4], art); }
            c.mensch.versprechen[0].frist = abs + 5;
            c.versprechen_entscheiden(3, false);
            c.me.zusagen.push(("nicht_verkaufen".into(), Some(s[2]), abs, abs + 60, 0));
            let _ = c.krise_antwort("plan");
            c.mensch.ziel_angenommen = true;
            c.bleibt_bis = abs + 500;
            let _ = c.bedingung_stellen(s[1]);
        }
        // CALCIOM_VEREIN_WECHSEL=1: the club with the most moves of the window on the club page
        if std::env::var_os("CALCIOM_VEREIN_WECHSEL").is_some() { let c = app.career.as_ref().unwrap(); let mut z: std::collections::HashMap<i32, usize> = Default::default(); for w in &c.world.wechsel { *z.entry(w.nach).or_default() += 1; *z.entry(w.von).or_default() += 1; } app.v.sel_club = z.into_iter().filter(|x| x.0 >= 0).max_by_key(|x| x.1).map(|x| x.0 as usize); }
        if p == Page::Tabellen || p == Page::Ranglisten { app.v.table_league = app.career.as_ref().unwrap().world.cups.iter().position(|c| c.kind == 1).map(|i| 1000 + i); }
        // CALCIOM_NT=<competition>,<view>,<year>,<days after the start>: that finals tournament on that day, played so far
        if let Ok(x) = std::env::var("CALCIOM_NT") {
            let t: Vec<&str> = x.split(',').collect();
            let zahl = |i: usize| t.get(i).and_then(|x| x.parse::<i32>().ok()).unwrap_or(0);
            let w = &mut app.career.as_mut().unwrap().world;
            if let Some(b) = natturnier::endrunden().iter().find(|r| r.kz == t[0]).and_then(|r| r.beginn(zahl(2))) {
                let tag = b + zahl(3) as u32;
                (w.season, w.day) = (tag / date::SEASON_DAYS, tag % date::SEASON_DAYS);
                w.nat_turniere_tag();
            }
            // a fifth part names a stage of the qualifiers: the breaks up to season <year>, day <days>, played one after the other
            if let Some(id) = t.get(4) {
                for tag in 0..=date::SEASON_DAYS * zahl(2) as u32 + zahl(3) as u32 { (w.season, w.day) = (tag / date::SEASON_DAYS, tag % date::SEASON_DAYS); w.laenderspielfenster(w.day); w.turnier_auslosungen_tag(); w.nat_turniere_tag(); }
                app.v.nt_stufe = w.nat_quali.iter().filter(|q| q.kz == t[0]).position(|q| q.stufe == *id).map_or(0, |i| i + 1);
            }
            app.v.nt_ansicht = zahl(1) as usize;
            app.v.nt_wb[0] = pages::nt_nummer(t[0]);
        }
        // CALCIOM_LIGA=eigene|<Liganame>: that league's table instead of the Champions League
        if let (true, Ok(n)) = (matches!(p, Page::Tabellen | Page::Spielplan), std::env::var("CALCIOM_LIGA")) { let c = app.career.as_ref().unwrap(); app.v.table_league = if n == crate::id("eigene") { Some(c.league()) } else { c.world.leagues.iter().position(|l| l.name == n).or_else(|| c.world.cups.iter().position(|x| x.name == n).map(|i| 1000 + i)) }; }
        // CALCIOM_MARKTSUCHE=<text>: the transfer search with that text
        if let Ok(q) = std::env::var("CALCIOM_MARKTSUCHE") { app.v.market_text = q; }
        if p == Page::Transfermarkt { app.v.sel_player = app.career.as_ref().unwrap().world.players.iter().position(|x| x.name.contains("Wirtz")); } // roh
        // CALCIOM_SPIELER=<Name>: that player; CALCIOM_REITER=<n>: that tab
        if let Ok(n) = std::env::var("CALCIOM_SPIELER") { app.v.sel_player = app.career.as_ref().unwrap().world.players.iter().position(|x| x.name.contains(&n)); }
        // CALCIOM_RUHESTAND=1: that player stopped last summer (preview of the career end, ruhestand.rs)
        // (without CALCIOM_SPIELER the best player of another club)
        if std::env::var_os("CALCIOM_RUHESTAND").is_some() {
            let c = app.career.as_mut().unwrap();
            let p = app.v.sel_player.or_else(|| { let k = (c.own + 1) % c.world.clubs.len(); c.world.clubs[k].squad.iter().copied().max_by(|a, b| c.world.players[*a].ovr.total_cmp(&c.world.players[*b].ovr)) });
            if let Some(p) = p { c.world.season += 1; c.karriere_beenden(p); c.world.players[p].profil.ende = c.world.season; app.v.sel_player = Some(p); }
        }
        // CALCIOM_KIFOTO=1: that player waits for his AI pass photo (check of kifoto.rs without promoting)
        if std::env::var_os("CALCIOM_KIFOTO").is_some() { if let (Some(c), Some(p)) = (app.career.as_mut(), app.v.sel_player) { let id = c.world.players[p].id; c.ki_fotos.push(id); } }
        // CALCIOM_ST=1: the chosen player with points and a few bought nodes (preview of the Skill Tree)
        if std::env::var("CALCIOM_ST").is_ok() { if let Some(p) = app.v.sel_player { let c = app.career.as_mut().unwrap(); c.world.players[p].st.konto = 6; let baum = crate::skilltree::baum_von(&c.world.players[p].pos); for k in crate::skilltree::knoten(&baum).into_iter().filter(|k| k.stufe == 1 && k.ast != 1) { let _ = c.knoten_kaufen(p, &k); } c.world.players[p].st.konto = 3; c.world.players[p].st.balken = 62.0; } }
        // CALCIOM_FEIER=1: a reward moment for the best own player (preview of the full-screen moment)
        // the moments the days collected stay away from other previews
        // CALCIOM_VORLAGE: two saved tactics (an old one, one with its eleven), the second loaded with three men missing
        if std::env::var_os("CALCIOM_VORLAGE").is_some() {
            let c = app.career.as_mut().unwrap();
            for _ in 0..2 { let _ = c.vorlage_speichern(); }
            c.std.vorlagen_elf[0] = None;
            let elf = c.xi.clone();
            c.world.players[elf[10]].inj = 20;
            c.world.players[elf[3]].susp = 1;
            let own = c.own;
            c.world.clubs[own].squad.retain(|&p| p != elf[6]);
            c.co_lineup = true;
            let text = c.vorlage_laden(1);
            app.v.toast(&text, true);
        }
        if std::env::var("CALCIOM_FEIER").is_err() { app.career.as_mut().unwrap().feiern.clear(); }
        if std::env::var("CALCIOM_AUSLOSUNG").is_err() { app.career.as_mut().unwrap().auslosungen.clear(); }
        // CALCIOM_FEIER=<art>: a full-screen moment of that kind (titel, gala, derby, finale, meilenstein, vertrag; else a signing)
        if let Ok(art) = std::env::var("CALCIOM_FEIER") {
            let c = app.career.as_mut().unwrap();
            let p = c.squad()[0];
            let own = c.own;
            let gegner = c.world.leagues[c.league()].teams.iter().copied().find(|&t| t != own).unwrap_or(0);
            match art.as_str() {
                "verletzung" => { c.feiern.clear(); c.world.players[p].inj = 14; c.world.players[p].inj_name = crate::id("Muskelfaserriss").into(); c.feier_ausfall(p, false); } // roh
                "sperre" => { c.feiern.clear(); c.world.players[p].susp = 1; c.feier_ausfall(p, true); } // roh
                "titel" | "gala" | "derby" | "finale" | "meilenstein" | "vertrag" => c.feiern.push(crate::meilensteine::Feier { art: art.clone(), titel: crate::id("Preview").into(), text: crate::id("Preview").into(), spieler: (art != "titel").then_some(p), club: Some(own), gegner: Some(gegner), wo: Some((false, c.league())), ..Default::default() }), // roh
                "siegerehrung" if !c.world.cups.is_empty() => { // roh
                    let sq = c.squad();
                    let res = crate::world::MatchResult { h: own, a: gegner, hg: 2, ag: 1, pens: None, events: vec![crate::world::MatchEvent { min: 23, side: 0, kind: 0, pid: sq[sq.len() - 1], pid2: None }, crate::world::MatchEvent { min: 67, side: 0, kind: 0, pid: sq[sq.len() - 1], pid2: None }, crate::world::MatchEvent { min: 81, side: 1, kind: 0, pid: c.world.leagues[c.league()].teams.iter().copied().find(|&t| t == gegner).and_then(|g| (0..c.world.players.len()).find(|&q| c.world.players[q].team == g as i32)).unwrap_or(p), pid2: None }], ..Default::default() };
                    c.siegerehrung(0, &res);
                }
                _ => c.feier_neuzugang(p, Some(gegner), 25_000_000.0, None),
            }
        }
        // CALCIOM_PRESSE=1: a press conference is waiting (preview of the scene)
        if std::env::var("CALCIOM_PRESSE").is_ok() { let c = app.career.as_mut().unwrap(); let q = c.press_question(false); c.press = Some(q); }
        // CALCIOM_PRESSE=5: with two real offers for the best player, at the question with five answers (after CALCIOM_TICKER=ende any value)
        if std::env::var("CALCIOM_PRESSE").as_deref() == Ok("5") { crate::medien::probe_abwerben(app.career.as_mut().unwrap()); }
        // CALCIOM_INTERVIEW=<0 TV, 1 podcast, 2 newspaper, 3 radio>[:<questions answered>]: an interview is running (preview)
        if let Ok(a) = std::env::var("CALCIOM_INTERVIEW") {
            let c = app.career.as_mut().unwrap();
            let (art, n) = a.split_once(':').unwrap_or((&a, "0"));
            let art: u8 = art.parse().unwrap_or(0);
            c.press = None;
            c.interview_starten(crate::medien::probe_sendung(c, art as usize), art);
            for _ in 0..n.parse().unwrap_or(0) { c.answer_press(Some(0)); }
        }
        // CALCIOM_KLUB=<Name>: that club on the clubs page
        if let Ok(n) = std::env::var("CALCIOM_KLUB") { let w = &app.career.as_ref().unwrap().world; app.v.sel_club = w.clubs.iter().position(|x| x.name == n); app.v.vereine_liga = app.v.sel_club.map(|k| w.clubs[k].league); }
        // CALCIOM_STAB=1: a year of experience, contracts near their end and an offer for someone (stableben.rs)
        if std::env::var("CALCIOM_STAB").is_ok() { let c = app.career.as_mut().unwrap(); c.stab_an(); let (abs, own) = (c.abs(), c.own); c.world.clubs[own].rep -= 20.0; for _ in 0..12 { c.stab_leben_monat(); } let (season, day, n) = (c.world.season, c.world.day, c.inbox.len()); for m in 0..60u32 { c.world.season = season + 1 + m / 12; c.world.day = m % 12 * 30; c.stab_abwerbung_zuletzt = 0; for s in c.stab.iter_mut() { s.leben.seit = 0; s.bis = 9999; } c.stab_leben_monat(); if c.inbox.len() > n { break; } } (c.world.season, c.world.day) = (season, day); if c.inbox.len() > n { c.inbox[0].frist = abs + 10; (c.inbox[0].season, c.inbox[0].day) = (season, day); } for (i, s) in c.stab.iter_mut().enumerate() { s.bis = abs + 120 + i as u32 / 3 * 200; s.leben.seit = 0; } c.stab_tag(); }
        // CALCIOM_KPLAN=1: contracts, a pre-contract and loans for the squad plan of the coming season
        if std::env::var("CALCIOM_KPLAN").is_ok() { let c = app.career.as_mut().unwrap(); let (s, own) = (c.world.season, c.own); let l = |von: usize, option: f64| Some(crate::transfer::Leihe { von, bis: s, anteil: 0.5, option, spielzeit: false, start: 0.0, bis_tag: 0, pflicht: false, gebuehr: 0.0, beginn: 0, grund: Default::default() }); let e = c.squad(); for k in [3, 9, 14] { c.world.players[e[k]].contract_end = s; } c.world.players[e[6]].leihe = l(own + 2, 0.0); let f: Vec<usize> = c.world.clubs[own + 1].squad.iter().copied().take(3).collect(); c.vorvertraege.push(crate::termine::Vorvertrag { pid: f[0], von: own + 1, nach: own, wage: 5e6, years: 3, tag: 0, ab: 0, ablose: 0.0, kl: None, grund: String::new() }); for (k, o) in [(1, 0.0), (2, 9e6)] { c.world.players[f[k]].leihe = l(own, o); c.world.players[f[k]].contract_end = s + 2; } } // roh
        // CALCIOM_ERLAUBNIS=1: work permits in England on (arbeitserlaubnis.rs)
        if std::env::var("CALCIOM_ERLAUBNIS").is_ok() { app.career.as_mut().unwrap().set_feature("arbeitserlaubnis", true); } // roh
        // CALCIOM_SUCHE=1: a search profile with several abilities and numbers of the season
        if std::env::var("CALCIOM_SUCHE").is_ok() { app.v.sp_edit = crate::suchprofil::Suchprofil { alter_max: 27, attr: vec![(0, 75), (4, 75), (3, 70)], einsaetze: 1, tore: 1, note: 65, ..Default::default() }; } // roh
        // CALCIOM_NOTIZ=1: a shortlist with notes, the second one open
        if std::env::var("CALCIOM_NOTIZ").is_ok() { let c = app.career.as_mut().unwrap(); let l: Vec<usize> = c.world.clubs[c.own + 1].squad.iter().copied().take(6).collect(); let d = c.abs() + 30; c.notizen.insert(l[0], crate::merkliste::Notiz { text: "Only if the fee drops below 20m".into(), vertrag: true, ..Default::default() }); c.notizen.insert(l[1], crate::merkliste::Notiz { text: "Ask his agent again after the cup".into(), datum: d, fenster: c.naechstes_fenster(), ..Default::default() }); app.v.notiz = Some(l[1]); c.merkliste = l; } // roh
        if let Ok(t) = std::env::var("CALCIOM_REITER") { app.v.tab = t.parse().unwrap_or(0); }
        // CALCIOM_DOSSIER=1: the scouting dossier of the player of CALCIOM_SPIELER
        if std::env::var_os("CALCIOM_DOSSIER").is_some() { app.v.dossier = app.v.sel_player; }
        // CALCIOM_SUCHTYP=<id of a type>: the player search for it
        if let Ok(t) = std::env::var("CALCIOM_SUCHTYP") { app.v.sp_edit.typ = t; }
        // CALCIOM_MONAT=<1-12>: the calendar's month
        if let Ok(m) = std::env::var("CALCIOM_MONAT") { app.v.cal_month = m.parse().unwrap_or(-1); }
        // CALCIOM_BERICHTE=<n>: the first scout's full reports on the n players best known to the club (preview of the reports)
        if let Ok(n) = std::env::var("CALCIOM_BERICHTE").unwrap_or_default().parse::<usize>() {
            let c = app.career.as_mut().unwrap();
            let mut ps: Vec<usize> = (0..c.world.players.len()).filter(|&p| c.world.players[p].team >= 0 && !c.gehoert_uns(p)).collect();
            ps.sort_by(|a, b| c.know_of(*b).total_cmp(&c.know_of(*a)));
            if !c.scouts.is_empty() { for &p in ps.iter().take(n) { c.bericht_von(0, p, "", auftraege::EIGENER_TIPP); } }
        }
        // CALCIOM_KARTE=<n>: that card of the line-up picked; CALCIOM_ANSICHT=<n>: the pitch view (0 combined … 3 both)
        if let Ok(n) = std::env::var("CALCIOM_KARTE") { app.v.pick = n.parse().ok(); }
        if let Ok(n) = std::env::var("CALCIOM_ANSICHT") { app.v.taktik_ansicht = n.parse().unwrap_or(0); }
        // CALCIOM_DUO=<slot>:<matches>,…: the men on those slots came today and have so many matches with the others (red and orange lines)
        if let Ok(x) = std::env::var("CALCIOM_DUO") {
            let c = app.career.as_mut().unwrap();
            let elf: Vec<usize> = c.current_xi().iter().map(|x| x.1).collect();
            let abs = c.abs();
            c.eingespielt_stand();
            for (i, n) in x.split(',').filter_map(|z| { let (i, n) = z.split_once(':')?; Some((i.parse::<usize>().ok()?, n.parse::<f32>().ok()?)) }) {
                c.world.players[elf[i]].joined = abs;
                for &q in elf.iter().filter(|q| **q != elf[i]) { c.eingespielt_test(&[elf[i], q], n * 180.0); }
            }
        }
        // CALCIOM_VG=<choice>,<role>,<minimum>: player comparison by CalcioM on, that choice, the lists sorted by it
        if let Ok(x) = std::env::var("CALCIOM_VG") {
            let n: Vec<usize> = x.split(',').filter_map(|z| z.trim().parse().ok()).collect();
            app.career.as_mut().unwrap().set_feature(crate::id("spielervergleich"), true);
            app.v.vg = (n.first().copied().unwrap_or(0), n.get(1).copied().unwrap_or(0), n.get(2).copied().unwrap_or(0) as u8);
            for l in [11, 20] { app.v.sortierung.insert(l, (4, false)); }
            app.v.features_offen = 1 << 7; // the display group of Settings › Features open
        }
        // CALCIOM_SCHALTER=<bits>: those groups of Settings › Features open; CALCIOM_PRESET=<n>: that preset applied; CALCIOM_SCHALTER_SUCHE=<text>: the search
        if let Ok(b) = std::env::var("CALCIOM_SCHALTER") { app.v.features_offen = b.parse().unwrap_or(0); }
        if let Ok(q) = std::env::var("CALCIOM_SCHALTER_SUCHE") { app.v.schalter_suche = q; }
        if let Some(i) = std::env::var("CALCIOM_PRESET").ok().and_then(|n| n.parse().ok()).filter(|&i: &usize| i < schalter::PRESETS.len()) { app.v.preset_vorher = app.career.as_mut().map(|c| c.preset_anwenden(i)); }
        // CALCIOM_SPIELPLAN=<club index> (anything else: own club): that club's match page (preview)
        if let Ok(k) = std::env::var("CALCIOM_SPIELPLAN") { let c = app.career.as_ref().unwrap(); app.v.modal = pages::Modal::Spielplan(k.parse().ok().filter(|&k: &usize| k < c.world.clubs.len()).unwrap_or(c.own)); }
        // CALCIOM_SAISON_ZURUECK=<n>: the tables that many seasons back
        if let Ok(n) = std::env::var("CALCIOM_SAISON_ZURUECK") { pages::saison_zurueck(n.parse().unwrap_or(1)); }
        // CALCIOM_RAD=fl27: the values measured in FL27; 1|kurz|vergleich|top5|top10: the wheel (summary, compared with the group's most-used player, against the top leagues)
        if let Ok(r) = std::env::var("CALCIOM_RAD") {
            if r == "fl27" { crate::pages::stat_fl27_an(); } else { crate::pages::stat_rad_an(); } // roh
            if r == "kurz" { crate::pages::stat_rad_kurz(); }
            if r == "top5" || r == "top10" { crate::pages::stat_rad_top(if r == "top5" { 1 } else { 2 }); }
            if let (true, Some(p)) = (r == "vergleich", app.v.sel_player) { crate::pages::stat_rad_vergleich(app.career.as_ref().unwrap(), p); }
        }
        // CALCIOM_STAT_FENSTER=<area>:<row>: the league ranking of that number open (needs CALCIOM_SPIELER)
        if let (Ok(t), Some(p)) = (std::env::var("CALCIOM_STAT_FENSTER"), app.v.sel_player) { if let Some((b, z)) = t.split_once(':') { crate::pages::stat_fenster_auf(p, b.parse().unwrap_or(0), z.parse().unwrap_or(0)); } }
        // CALCIOM_INTERESSE=<1|2|3>: the transfer market filtered by that interest (likely, maybe, no hope)
        if let Ok(t) = std::env::var("CALCIOM_INTERESSE") { app.v.market_interesse = t.parse().unwrap_or(0); }
        // CALCIOM_AUSWAHL=<n>: that choice field open; CALCIOM_LEISTE=zu|alle: side bar folded in or all groups open
        if let Ok(t) = std::env::var("CALCIOM_AUSWAHL") { app.v.auswahl = t.parse().ok(); }
        match std::env::var("CALCIOM_LEISTE").as_deref() { Ok("alle") => pages::SEITENLEISTE_ZU.store(false, std::sync::atomic::Ordering::Relaxed), _ => {} } // roh
        // CALCIOM_TP=<ready-made week>[:day,slot]: that training week, with a session chosen (preview of the plan)
        if let Ok(t) = std::env::var("CALCIOM_TP") { let mut it = t.split(':'); let n = it.next().unwrap_or(""); if let Some(w) = crate::trainingsplan::werk().into_iter().find(|w| w.0 == n) { if let Some(c) = app.career.as_mut() { c.wochenplan = w.1; c.plan_uebernehmen(); } } if let Some((d, s)) = it.next().and_then(|x| x.split_once(',')) { app.v.tp_zelle = Some((d.parse().unwrap_or(0), s.parse().unwrap_or(0))); } }
        // CALCIOM_SORT=<list>:<column>[:auf]: a sorted list (preview of the clickable header)
        if let Ok(s) = std::env::var("CALCIOM_SORT") { let t: Vec<&str> = s.split(':').collect(); if let (Some(l), Some(k)) = (t.first().and_then(|x| x.parse().ok()), t.get(1).and_then(|x| x.parse().ok())) { app.v.sortierung.insert(l, (k, t.get(2) == Some(&crate::id("auf")))); } }
        // CALCIOM_FOKUS=1: the three youngest own players get an individual programme with different focus groups (training preview)
        if std::env::var("CALCIOM_FOKUS").is_ok() {
            let c = app.career.as_mut().unwrap();
            let mut jung = c.squad();
            jung.sort_by_key(|&p| c.world.players[p].age);
            for (k, p) in jung.into_iter().take(3).enumerate() { c.world.players[p].program = if k == 2 { 2 } else { 1 }; c.world.players[p].ent.fokus = k as u8 * 2; }
        }
        // CALCIOM_BEISPIELE=1: one example message of every kind (previews of the inbox layouts)
        // (=2: instead a free agent "Max Muster" with a report, the shortlist's week, the advice for a long injury and an answered talk)
        match std::env::var("CALCIOM_BEISPIELE").as_deref() { Ok("2") => app.career.as_mut().unwrap().beispiel_gespraeche(), Ok(_) => app.career.as_mut().unwrap().beispiel_meldungen(), _ => {} } // roh
        // CALCIOM_POOL=<thema>: a pool conversation of that theme with the first squad player, opened in the inbox
        if let Ok(th) = std::env::var("CALCIOM_POOL") {
            let c = app.career.as_mut().unwrap();
            let p = c.squad()[0];
            if c.pool_starten(p, &th) { app.v.sel_msg = c.inbox.first().map(|m| m.id); app.v.go(Page::Posteingang); }
        }
        if let Ok(m) = std::env::var("CALCIOM_MELDUNG") { app.v.sel_msg = app.career.as_ref().and_then(|c| m.parse::<usize>().ok().or_else(|| c.inbox.iter().position(|x| x.title.contains(&m) || x.karte == m)).and_then(|i| c.inbox.get(i)).map(|x| x.id)); }
        // CALCIOM_VERLETZT=<n>: n squad players injured (5, 12, 25, 40 … days), for the medical page
        if let Ok(n) = std::env::var("CALCIOM_VERLETZT") {
            let c = app.career.as_mut().unwrap();
            for (k, p) in c.squad().into_iter().take(n.parse().unwrap_or(3)).enumerate() { let d = [5u16, 12, 25, 40, 18][k % 5]; c.world.players[p].inj = d; c.world.players[p].inj_name = crate::world::injury_names(d)[0].to_string(); c.world.players[p].ent.inj_gesamt = d + 6 * k as u16; }
        }
        // CALCIOM_LAGER=1: the Vorbereitung page shows the training camps
        if std::env::var("CALCIOM_LAGER").is_ok() { app.v.lager_reiter = 1; }
        // CALCIOM_KONTEXT=<name>: the right-click menu of that player over the page
        if let Ok(n) = std::env::var("CALCIOM_KONTEXT") {
            let c = app.career.as_ref().unwrap();
            if let Some(p) = c.world.players.iter().position(|x| x.name.contains(&n)) { app.v.kontext = Some((p, vec2(520.0, 360.0))); }
        }
        // CALCIOM_SUCHFENSTER=<text>: the search over the page with that text (empty: the bookmarks; two are set)
        if let Ok(q) = std::env::var("CALCIOM_SUCHFENSTER") {
            app.v.modal = pages::Modal::Suche;
            app.v.suche_text = q;
            app.v.suche_fuer = "-".into();
            let c = app.career.as_mut().unwrap();
            c.lesezeichen = vec![crate::id("Transfermarkt").into(), crate::id("Tabellen").into()];
        }
        // CALCIOM_VERHANDLUNG=<name>: the contract talks with that own player open (clauses, Punkt 6); CALCIOM_VERKAUF=1: a sale of him;
        // CALCIOM_TERMIN=<date>,<loan>[,1] with another club's player: that choice of the day and the loan after it; ,1: signed
        // CALCIOM_TAUSCH=1 with another club's player: our most valuable player offered in exchange
        if let Ok(n) = std::env::var("CALCIOM_VERHANDLUNG") {
            let c = app.career.as_mut().unwrap();
            // another club's player: the purchase talks (fee stage)
            if !c.squad().into_iter().any(|p| c.world.players[p].name.contains(&n)) {
                if let Some(p) = (0..c.world.players.len()).find(|&p| c.world.players[p].team >= 0 && c.world.players[p].name.contains(&n)) { match c.open_neg(p) { Ok(k) => { app.v.modal = pages::Modal::Neg(k); if let Ok(t) = std::env::var("CALCIOM_TERMIN") { c.termin_vorschau(k, &t); if c.negs[k].stage == 2 { app.v.modal = pages::Modal::None; } } if std::env::var("CALCIOM_TAUSCH").is_ok() { c.negs[k].mit = c.squad().into_iter().max_by(|a, b| c.world.players[*a].value.partial_cmp(&c.world.players[*b].value).unwrap()); } } Err(e) => eprintln!("open_neg: {e}") } }
            }
            if let Some(p) = c.squad().into_iter().find(|&p| c.world.players[p].name.contains(&n)) {
                let k = if std::env::var("CALCIOM_VERKAUF").is_ok() {
                    let kaeufer = (0..c.world.clubs.len()).find(|&k| k != c.own && c.world.erste_von(k).is_none()).unwrap_or(0);
                    Some(c.verkauf_verhandeln(p, kaeufer, c.world.players[p].value))
                } else { c.world.players[p].contract_end = c.world.season; c.open_neg(p).ok() };
                if let Some(k) = k {
                    app.v.modal = pages::Modal::Neg(k);
                    if let Some(ng) = c.negs.get_mut(k) { ng.kl.ausstieg = 1; ng.kl.tor = 1; ng.kl.weiterverkauf = 2; }
                    // with CALCIOM_VERKAUF=1, CALCIOM_TAUSCH=wahl: the choice of a player for a swap; =antwort: the club's answer to one
                    match std::env::var("CALCIOM_TAUSCH").as_deref() {
                        Ok("wahl") => app.v.modal = pages::Modal::Tausch(k), // roh
                        Ok("antwort") => { // roh
                            let kl = c.negs[k].kaeufer;
                            c.verhandlungstempo = 0;
                            for q in c.tausch_auswahl(kl) {
                                if c.tausch_tendenz(q, c.negs[k].ask) != 0 { continue; }
                                let Ok(j) = c.gegentausch(k, q) else { continue };
                                c.negs[j].fee = world::round_money((c.negs[j].ask * 0.9 - c.negs[j].gebot).max(0.0));
                                c.submit_neg(j);
                                app.v.modal = pages::Modal::Neg(j);
                                if c.negs[j].gefordert() { break; }
                            }
                        }
                        _ => {}
                    }
                    // CALCIOM_JAHRE=n: that contract length on the slider
                    if let (Some(j), Some(ng)) = (std::env::var("CALCIOM_JAHRE").ok().and_then(|x| x.parse().ok()), c.negs.get_mut(k)) { ng.years = j; }
                    // CALCIOM_RUNDEN=n: that many offers sent already, each a bit lower than asked (chat preview)
                    let runden: usize = std::env::var("CALCIOM_RUNDEN").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
                    for r in 0..runden { if c.negs[k].state != game::NegState::Counter { break; } c.negs[k].wage = world::round_lohn(c.negs[k].need * (0.7 + 0.08 * r as f64)); c.negs[k].argument = (r % 6 + 1) as u8; c.submit_neg(k); }
                }
            }
        }
        // CALCIOM_EIGENFOTO=<file.png> with CALCIOM_SPIELER: the preview of an own photo for him
        if let (Ok(f), Some(p)) = (std::env::var("CALCIOM_EIGENFOTO"), app.v.sel_player) {
            let c = app.career.as_ref().unwrap();
            match crate::eigenfoto::laden(std::path::Path::new(&f)) { Ok(b) => pages::foto_oeffnen(&mut app.v, c, c.world.players[p].id, b), Err(e) => eprintln!("{e}") }
        }
        // CALCIOM_AKTIONEN=1 with CALCIOM_SPIELER: his card with all actions open
        if std::env::var_os("CALCIOM_AKTIONEN").is_some() { if let Some(p) = app.v.sel_player { app.v.modal = pages::Modal::Aktionen(p); } }
        // CALCIOM_DETAILS=1 with CALCIOM_SPIELER: the window with his shirt name, number and boots
        if std::env::var_os("CALCIOM_DETAILS").is_some() { if let Some(p) = app.v.sel_player { app.v.modal = pages::Modal::Details(p); } }
        // CALCIOM_ENTLASSEN=1 with CALCIOM_SPIELER: the question before he is released
        if std::env::var_os("CALCIOM_ENTLASSEN").is_some() { if let Some(p) = app.v.sel_player { app.v.modal = pages::Modal::Entlassen(p); } }
        // CALCIOM_BETRAG=<text>: the amount field of the open talks with that text typed so far
        if let Ok(t) = std::env::var("CALCIOM_BETRAG") { let gehalt = app.career.as_ref().unwrap().negs.last().is_some_and(|n| n.stage == 1); pages::betrag_vorschau(&mut app.v, gehalt, t); }
        // CALCIOM_BEWERBUNG=<club>: the application with a plan for that club, two aims and a goal chosen
        if let Ok(n) = std::env::var("CALCIOM_BEWERBUNG") {
            let c = app.career.as_ref().unwrap();
            if let Some(k) = c.world.clubs.iter().position(|x| x.name == n) { pages::bewerbung_oeffnen(&mut app.v, c, k); app.v.plan.vorhaben = vec![0, 2]; app.v.plan.ziel = Some(1); }
        }
        // CALCIOM_ANFRAGE=<name>: the choice between transfer and loan for that player of another club; CALCIOM_LEIHE=1: loan chosen
        if let Ok(n) = std::env::var("CALCIOM_ANFRAGE") {
            let c = app.career.as_ref().unwrap();
            if let Some(p) = c.world.players.iter().position(|x| x.team >= 0 && x.team != c.own as i32 && x.name.contains(&n)) { app.v.modal = pages::Modal::Anfrage(p, std::env::var_os("CALCIOM_LEIHE").is_some()); }
        }
        // CALCIOM_TICKER=<minute|ende>: the simulated match on the ticker at that minute, or after the final whistle
        if let Ok(t) = std::env::var("CALCIOM_TICKER") {
            let c = app.career.as_mut().unwrap();
            for _ in 0..21 { if c.today_match().is_some() { break; } let _ = c.end_day(); }
            if c.today_match().is_some() {
                let mut res = c.prepare_match_offen();
                if std::env::var_os("CALCIOM_ELFER").is_some() { standards::vorschau(&mut res); }
                let ende = t == crate::id("ende");
                let mut mv = pages::MatchView { res: res.clone(), minute: t.parse().unwrap_or(90.0), speed: if ende { 1.0 } else { 0.0 }, phase: if ende { 2 } else { 1 }, ended_at: 0.0, manual: None, halbzeit: 2, wirkung: vec![], nach_gesagt: false, angesprochen: vec![], eingriff: Default::default(), vorlauf: 1, vor_pause: 1.0, duell: vec![], parallel: vec![], szene: None, gezeigt: vec![], offen: None };

                if !ende { let mut o = c.offen_start(&res); c.offen_lage(&res, mv.minute, &mut o, 0); mv.offen = Some(o); }
                c.auslosungen.clear();
                mv.parallel = c.parallel_spielen();
                // CALCIOM_NACH_REITER=1: the matchday view after the match
                mv.eingriff.nach_reiter = std::env::var("CALCIOM_NACH_REITER").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
                // CALCIOM_LIVE_REITER=<0|1|2>: that menu on the right
                if std::env::var_os("CALCIOM_TOR").is_none() { mv.eingriff.tor_gesehen = usize::MAX; }
                mv.eingriff.reiter = std::env::var("CALCIOM_LIVE_REITER").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
                if ende { c.undo_merken(); c.apply_own_match(res); c.press = None; if std::env::var_os("CALCIOM_PRESSE").is_some() { crate::medien::probe_abwerben(c); } if let Some(r) = c.last_result.clone() { mv.res = r; }
                    // CALCIOM_ELFER: the first goal a penalty, and as if it had gone to a penalty shoot-out
                    if std::env::var_os("CALCIOM_ELFER").is_some() { let e = c.world.elfmeterschiessen(&mut mv.res); (mv.res.pens, mv.res.et, mv.res.ag) = (e, true, mv.res.hg); }
                }
                app.v.mv = Some(mv);
                app.v.go(Page::Spieltag);
            }
        }
        // CALCIOM_WERTE=1: the next own match as if read from FL27, with made-up values (Analysis › FL27, profile, report)
        if std::env::var("CALCIOM_WERTE").is_ok() {
            let c = app.career.as_mut().unwrap();
            for _ in 0..21 { if c.today_match().is_some() { break; } let _ = c.end_day(); }
            c.auslosungen.clear();
            if let Some(f) = c.today_match().map(|t| c.fixture(t)) {
                let (d, _) = crate::fl27werte::beispiel(c, f.h, f.a);
                if let Ok(r) = c.fl27_ergebnis(&d, f) { c.apply_own_match(r); c.press = None; }
            }
        }
        // CALCIOM_TORMELDUNG=1: the note of the latest goal elsewhere; CALCIOM_LIVE_REITER=<n>: that tab of the FL27 ticker
        if std::env::var("CALCIOM_LIVE").is_ok() { app.v.fl27_reiter = std::env::var("CALCIOM_LIVE_REITER").ok().and_then(|x| x.parse().ok()).unwrap_or(0); }
        // CALCIOM_LIVE=1: the live view of a match in FL27 with made-up numbers (the next match day, minute 67)
        if std::env::var("CALCIOM_LIVE").is_ok() {
            let c = app.career.as_mut().unwrap();
            for _ in 0..21 { if c.today_match().is_some() { break; } let _ = c.end_day(); }
            c.auslosungen.clear();
            app.v.fl27_ansicht = crate::livespiel::beispiel(c);
            app.v.fl27_extra = app.v.fl27_ansicht.as_ref().map(crate::livespiel::beispiel_extra).unwrap_or_default();
            // CALCIOM_LIVE=halbzeit: the same at the break (half-time talk)
            if std::env::var("CALCIOM_LIVE").as_deref() == Ok(crate::id("halbzeit")) { if let Some(m) = app.v.fl27_ansicht.as_mut() { m.minute = 45; m.period = 2; app.v.fl27_extra.pause = true; } }
            app.v.fl27_vorschau = app.v.fl27_ansicht.is_some();
            app.v.fl27_seq = Some(7);
            if std::env::var("CALCIOM_TORMELDUNG").is_ok() { pages::tormeldung_vorschau(c); }
            app.v.go(Page::Spieltag);
        }
    }
    if let Some(p) = rundgang { app.rundgang = Some(Rundgang { path: p, frame: 0, i: 0, tab: 0, jetzt: None, bericht: vec![] }); }
    if let Some(p) = selftest { app.selftest = Some(SelfTest { path: p, frame: 0, day0: 0, steps: vec![], stage: 0 }); }
    if let Some(p) = arg(crate::id("--start-test")) { app.starttest = Some(StartTest { path: p, welt: arg(crate::id("--welt")), frame: 0, stage: 0, steps: vec![], team: String::new() }); }
    // the UI scale of the settings (skala.txt); CALCIOM_SKALA for previews
    if let Some(s) = std::env::var("CALCIOM_SKALA").ok().or_else(|| std::fs::read_to_string(pages::skala_file()).ok()).and_then(|x| x.trim().parse::<f32>().ok()) { crate::ui::ui_skala_setzen(s); }
    // Settings › Display › Overall (wertung::Skala); preview aid CALCIOM_GESAMTWERT=calciom or lower
    crate::wertung::laden();
    if let Ok(x) = std::env::var("CALCIOM_GESAMTWERT") { wertung::waehlen(wertung::skala_aus(&x)); }
    if let Some(s) = std::env::var("CALCIOM_TEXT").ok().or_else(|| std::fs::read_to_string(pages::textgroesse_file()).ok()).and_then(|x| x.trim().parse::<f32>().ok()) { crate::ui::text_groesse_setzen(s); }
    if let Some(s) = std::env::var("CALCIOM_FOTOZOOM").ok().or_else(|| std::fs::read_to_string(pages::fotozoom_file()).ok()).and_then(|x| x.trim().parse::<f32>().ok()) { crate::ui::foto_zoom_setzen(s); }
    if let Some(s) = std::env::var("CALCIOM_GRUNDSCHRIFT").ok().or_else(|| std::fs::read_to_string(pages::grundschrift_file()).ok()) { schriften::sofia_setzen(s.trim() == "sofia"); } // roh
    if let Some(s) = std::env::var("CALCIOM_SCHRIFT").ok().or_else(|| std::fs::read_to_string(pages::schrift_file()).ok()) { schriften::setzen(s.trim() != "0"); }
    if let Ok(s) = std::fs::read_to_string(pages::controller_file()) { controller::wahl_setzen(s.trim().parse().unwrap_or(0)); }
    // closing the window saves the open career first; never in previews and check runs, whose careers are only examples
    let mut schliessen = schliessen::Schliessen::default();
    if vorschau.is_none() && app.selftest.is_none() && app.starttest.is_none() { prevent_quit(); }
    let mut frames = 0;
    let (mut maus, mut eingabe_t) = (mouse_position(), get_time());
    loop {
        hoehe_setzen(screen_width(), screen_height(), app.ui.pad.leiste_h());
        crate::passfoto::vorbereiten();
        if let Some(c) = app.career.as_mut() { match crate::kifoto::takt(c) { Some(Ok((id, datei))) => app.ui.foto_neu(id, datei), Some(Err(e)) => app.v.toast(&e, false), None => {} } }
        if let Some(c) = app.career.as_mut() { if let Some((id, datei)) = crate::spielerfotos::takt(c) { app.ui.foto_neu(id, datei); } }
        if let Some(m) = app.career.as_ref().and_then(crate::fotoordner::takt) { app.ui.ordner_fotos.setzen(m); }
        if let Some(c) = app.career.as_mut() { crate::tv::takt(&app.ui, &app.v, c); }
        if let Some(c) = app.career.as_mut() { crate::ingamebilder::takt(&app.v, c); }
        // the CalcioM overall is part of the feature spielervergleich: shown only while the career has it on; the same for the
        // FL27-style ability hexagon (feature spinne_fl27)
        wertung::setzen(wertung::fuer(wertung::gewaehlt(), app.career.as_ref()));
        if let Some(c) = app.career.as_ref() { pages::spinne_fl27_setzen(c.feature(crate::id("spinne_fl27"))); }
        let k = view_scale();
        let mut cam = Camera2D::from_display_rect(Rect::new(-versatz(), 0.0, screen_width() * k, screen_height() * k));
        cam.zoom.y = -cam.zoom.y; // from_display_rect is made for render targets; the window needs y pointing down
        set_camera(&cam);
        let bild_t = std::time::Instant::now();
        app.frame();
        // "save as image" on a cup's bracket: the card's part of this frame as a PNG (Discord 06.12.)
        if let Some((r, datei)) = pages::turnierbaum_bild() {
            let img = get_screen_data();
            let (sx, sy) = (img.width as f32 / (screen_width() * k), img.height as f32 / (screen_height() * k));
            let (x0, y0) = (((r.x + versatz()) * sx).max(0.0), (r.y * sy).max(0.0));
            let (w, h) = ((r.w * sx).min(img.width as f32 - x0), (r.h * sy).min(img.height as f32 - y0));
            // the screen data is bottom-up; export_png turns it round
            let mut teil = img.sub_image(Rect::new(x0.floor(), (img.height as f32 - y0 - h).max(0.0).floor(), w.floor(), h.floor()));
            for px in teil.bytes.chunks_mut(4) { px[3] = 255; }
            match datei.parent().map(std::fs::create_dir_all) {
                Some(Ok(())) => { teil.export_png(&datei.to_string_lossy()); app.v.toast(&crate::tf!("ui.cup.bild_gespeichert", datei.display()), true); }
                _ => app.v.toast(&crate::tf!("ui.cup.bild_gespeichert", "–"), false),
            }
        }
        // the window was closed: the career is saved, then the loop ends (schliessen.rs)
        let arbeitet = app.tag_lauf.is_some() || game::SPEICHERT.load(std::sync::atomic::Ordering::Relaxed) > 0;
        match schliessen.schritt(is_quit_requested(), get_time(), arbeitet, || app.beim_schliessen_sichern()) {
            schliessen::Schritt::Ende => break,
            schliessen::Schritt::Fehler(e) => app.v.toast(&crate::tf!("ui.schliessen.fehler", e), false),
            schliessen::Schritt::Weiter if schliessen.laeuft() => {
                // no further day on the way out
                (app.tag_start, app.fast, app.v.vorspulen_bis) = (None, false, None);
                pages::arbeitet(&mut app.ui, crate::inhalt::t("ui.arbeitet.speichern"), true);
            }
            schliessen::Schritt::Weiter => {}
        }
        app.tag_starten();
        // CALCIOM_BILDZEIT=1: frames slower than 30 ms on stderr (performance checks on big worlds)
        let bild_ms = bild_t.elapsed().as_secs_f64() * 1000.0;
        if std::env::var_os("CALCIOM_BILDZEIT").is_some() && (bild_ms > 30.0 || frames < 3) { eprintln!("Bild {frames}: {bild_ms:.0} ms"); }
        // mysteini 02.12.: a frame over a second (a freeze the person notices) goes into calciom.log with the page
        if bild_ms > 1000.0 && frames > 5 { fl27::log(&format!("Langsames Bild: {bild_ms:.0} ms, Seite {:?}", app.v.page)); } // roh
        // the embedded KIT view follows the KIT page (shown, moved or hidden)
        kitstudio::takt();
        frames += 1;
        // for bug reports about blurry text: the window's pixel density and the UI's pixels per unit
        if frames == 2 { fl27::log(&format!("Anzeige: {}x{} Punkte, DPI-Faktor {:.2}, {:.2} Pixel je Einheit", screen_width(), screen_height(), screen_dpi_scale(), crate::ui::px_je_einheit())); } // roh
        if app.rundgang.is_some() && app.rundgang_schritt() { break; }
        if app.selftest.is_some() && app.self_test_step() { break; }
        if app.starttest.is_some() && app.start_test_step() { break; }
        if let Some(p) = &shot {
            // the window-size check records the last frames only (the layout has settled)
            if frames == 110 && std::env::var_os("CALCIOM_PRUEF").is_some() { crate::ui::pruefung_starten(); }
            // wait until the window manager gave the asked size (a tiling layout resizes it after the first frames)
            let soll = std::env::var("CALCIOM_FENSTER").ok().and_then(|f| f.split('x').next().and_then(|w| w.parse::<f32>().ok())).unwrap_or(0.0);
            if frames >= 120 && ((screen_width() * screen_dpi_scale() - soll).abs() <= 2.0 || soll == 0.0 || frames >= std::env::var("CALCIOM_BILDER").ok().and_then(|x| x.parse().ok()).unwrap_or(900)) {
                let mut img = get_screen_data();
                for px in img.bytes.chunks_mut(4) { px[3] = 255; }
                img.export_png(p);
                if let Ok(b) = std::env::var("CALCIOM_PRUEF") { let _ = std::fs::write(b, crate::ui::pruefung_bericht()); }
                break;
            }
        }
        // FL27 running and 2 s without input: about 11 frames a second, so CalcioM leaves the CPU (and on the Mac
        // CrossOver's wineserver) to the game; any input brings the full rate back at once
        let m = mouse_position();
        if m != maus || mouse_wheel() != (0.0, 0.0) || !get_keys_down().is_empty() || [MouseButton::Left, MouseButton::Right, MouseButton::Middle].into_iter().any(is_mouse_button_down) { (maus, eingabe_t) = (m, get_time()); }
        if shot.is_none() && get_time() - eingabe_t > 2.0 && fl27::laeuft_gemerkt() { std::thread::sleep(std::time::Duration::from_millis(80)); }
        next_frame().await;
    }
}

/// Runs `f`; a panic comes back as its text (absturz.txt has the whole report, bericht.rs).
fn ohne_absturz<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|p| Err(p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|x| x.to_string())).unwrap_or_default()))
}

/// One day with autosave and FL27 database, in the background thread. A day that panics leaves the career as it was
/// before it, with a message: before, the person landed in the start menu without a word, and after loading again.
fn tagesschritt(c: &mut Career, db: bool) -> (Result<(), String>, f32, Option<Result<String, String>>) {
    let t0 = std::time::Instant::now();
    crate::live::SCHRITT.store(crate::live::SCHRITT_TAG, std::sync::atomic::Ordering::Relaxed);
    c.undo_merken();
    let mut abgestuerzt = false;
    let r = ohne_absturz(|| Ok(c.weiter())).unwrap_or_else(|e| { abgestuerzt = true; Err(e) });
    let ms = t0.elapsed().as_secs_f32() * 1000.0;
    if abgestuerzt {
        if let Some(k) = c.undo.take() { *c = *k; }
        c.world.rng.next(); // the next try rolls anew: a crash that hangs on chance does not come back every time
        let e = r.unwrap_err();
        fl27::log(&format!("Tageswechsel abgestürzt, Karriere steht am Tag davor: {e}")); // roh
        return (Err(crate::tf!("ui.main.tag_abgestuerzt", fl27::datenordner().join(crate::id("absturz.txt")).display())), ms, None);
    }
    crate::live::SCHRITT.store(crate::live::SCHRITT_SICHERN, std::sync::atomic::Ordering::Relaxed);
    if r.is_ok() && c.autosave_heute() { c.save_hintergrund(true); }
    let mut db_r = None;
    if r.is_ok() && db {
        c.db_beobachten(std::time::Instant::now());
        if c.db_unruhe.take().is_some() { db_r = Some(ohne_absturz(|| c.db_schreiben())); }
    }
    (r, ms, db_r)
}

#[cfg(test)]
mod start_tests {
    use super::*;
    /// A day that panics keeps the career on the day before and says so; the next day works again.
    #[test]
    fn absturz_im_tag_behaelt_die_karriere() {
        let _g = crate::game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = Career::new(App::builtin_world(), 0, "Test");
        c.autosave = 2; // monthly: the two days here write no save
        let (tag, inbox, l) = (c.world.day, c.inbox.len(), c.league());
        let ganz = c.world.leagues[l].teams.clone();
        c.world.leagues[l].teams.push(usize::MAX); // a club that does not exist
        let (r, _, db) = tagesschritt(&mut c, false);
        assert!(r.unwrap_err().contains("absturz.txt") && db.is_none());
        assert_eq!((c.world.day, c.inbox.len()), (tag, inbox));
        c.world.leagues[l].teams = ganz;
        tagesschritt(&mut c, false).0.unwrap();
        assert_eq!(c.world.day, tag + 1);
        assert!(!c.autosave_heute());
    }

    /// A start in the background: the career is there and saved; when it cannot be saved, nothing of it stays and an
    /// older folder is left alone (Fabian 23.12.).
    #[test]
    fn karrierestart_fertig_oder_gar_nicht() {
        let mut s = StartState::neu(String::new());
        (s.team, s.coach) = (Some(3), "Startprobe".into());
        let bauen = |n: &str| { let mut c = karriere_bauen(&s, world::testwelt(7)).unwrap(); c.save_name = n.into(); c };
        let c = start_fertigstellen(bauen("startprobe-gut")).unwrap(); // roh
        assert_eq!((c.own, c.world.day), (3, date::KARRIERE_START));
        assert!(c.save_path().exists());
        // the save's temporary file cannot be written
        let c = bauen("startprobe-schlecht"); // roh
        std::fs::create_dir_all(c.save_path().with_extension("tmp")).unwrap();
        let dir = c.karriere_dir();
        assert!(start_fertigstellen(c).is_err());
        assert!(!dir.exists() && !game::save_dir().join("startprobe-schlecht.json").exists());
        for l in ["de", "en", "it", "es", "fr", "pt", "el"] {
            let t = std::fs::read_to_string(format!("{}/assets/texte/ui.{l}.json", env!("CARGO_MANIFEST_DIR"))).unwrap(); // roh
            for p in 0..=fl27::FORT_SPEICHERN { assert!(t.contains(&format!("\"ui.main.laden.phase.{p}\"")), "{l} {p}"); }
        }
    }
    /// A second career with the same club never touches the first one (Fabian 23.12.): normal, challenge and without a
    /// club, after deleting, with a folder in the way and when the start fails; a running career still saves over itself.
    #[test]
    fn zweite_karriere_ueberschreibt_nie() {
        let _g = game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner()); // other tests move the data folder
        let mut s = StartState::neu(String::new());
        (s.team, s.coach) = (Some(5), "Zweitprobe".into());
        let start = |s: &StartState| start_fertigstellen(karriere_bauen(s, world::testwelt(7)).unwrap());
        let nr = |c: &Career| c.save_name[c.save_name.len() - 2..].to_string();
        let mut erste = start(&s).unwrap();
        std::fs::write(erste.karriere_dir().join("eigen.txt"), b"1").unwrap();
        let inhalt = std::fs::read(erste.save_path()).unwrap();
        (s.modus, s.szenarien) = (2, challenge::alle());
        s.szenario = s.szenarien.iter().position(|z| z.verein().is_none());
        let zweite = start(&s).unwrap();
        (s.modus, s.szenario) = (0, None);
        let dritte = start(&s).unwrap();
        assert_eq!([nr(&erste), nr(&zweite), nr(&dritte)], ["01", "02", "03"]);
        // a failing start: the next name's temporary file is blocked
        let vier = format!("{}04", &erste.save_name[..erste.save_name.len() - 2]);
        let sperre = game::save_dir().join(format!("{vier}.tmp"));
        std::fs::create_dir_all(&sperre).unwrap();
        assert!(start(&s).is_err());
        assert!(!game::save_dir().join(&vier).exists());
        std::fs::remove_dir(&sperre).unwrap();
        assert_eq!(std::fs::read(erste.save_path()).unwrap(), inhalt);
        assert!(erste.karriere_dir().join("eigen.txt").exists() && zweite.save_path().exists() && dritte.save_path().exists());
        // the running career goes on under its name, with its backups
        erste.world.day += 1;
        erste.save_mit_sicherung().unwrap();
        assert_eq!(game::load(&erste.save_path()).unwrap().world.day, date::KARRIERE_START + 1);
        // a deleted career keeps its name in the bin, a lone backup and a lone folder keep theirs
        game::karriere_wegwerfen(&dritte.save_path()).unwrap();
        std::fs::copy(erste.save_path(), game::save_dir().join(format!("sicherungen/{vier}-1.json"))).unwrap(); // roh
        std::fs::create_dir_all(game::save_dir().join(vier.replace("04", "05"))).unwrap();
        assert_eq!(nr(&start(&s).unwrap()), "06");
        // without a club the coach names the save
        s.ohne = true;
        let (a, b) = (start(&s).unwrap(), start(&s).unwrap());
        assert_eq!((a.save_name.as_str(), b.save_name.as_str()), ("CalcioMZweitprobe01", "CalcioMZweitprobe02"));
        // the folders in the game: different before either has been there, and different from one in the bin
        let (mut a, mut b) = (a, b);
        let ca = a.fl27_cpk();
        game::karriere_wegwerfen(&a.save_path()).unwrap();
        assert_ne!(ca, b.fl27_cpk());
        assert_eq!((game::kurzname("CalcioMZweitprobe02"), game::kurzname("CalcioMZweitprobe01_2"), game::kurzname("Mein Spiel 2")), ("#02".into(), "#01_2".into(), "Mein Spiel 2".into()));
    }
    /// A career on the built-in test world has no folder of its own for FL27 (Windows user 26.12., challenge: "os error 3"):
    /// the match start names the missing world, in every mode, and leaves no half backup.
    #[test]
    fn probewelt_nennt_die_fehlende_welt() {
        use crate::fl27::Ablauf;
        let _g = game::HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut s = StartState::neu(String::new());
        (s.team, s.coach, s.szenarien) = (Some(6), "Probewelt".into(), challenge::alle()); // not club 5: the test above counts its save names
        for (modus, szenario) in [(0, None), (2, Some(0))] {
            (s.modus, s.szenario) = (modus, szenario);
            let mut c = start_fertigstellen(karriere_bauen(&s, world::testwelt(7)).unwrap()).unwrap();
            assert!(c.fl27_welt.is_empty());
            // stands in for the usual world folder, which exists on Fabian's PC
            let weg = game::save_dir().join("SiderAddons/livecpk/_Weg");
            c.fl27_welt = weg.display().to_string();
            let dir = c.karriere_dir();
            let e = game::Fl27Start { c: &mut c, assets: Default::default(), log: vec![] }.sicherung().unwrap_err();
            assert_eq!(e, crate::tf!("fl.welt_fehlt", weg.display()), "mode {modus}");
            assert!(!dir.join("original").exists());
        }
    }
    /// How long each phase of a start takes: MESSEN_WELT=<livecpk world> MESSEN_ART=normal|live|challenge, MESSEN_VEREIN.
    #[test]
    #[ignore]
    fn karrierestart_messen() {
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let welt = std::path::PathBuf::from(env("MESSEN_WELT"));
        let w = World::from_pesdb(&welt.join("common/etc/pesdb"), 7).unwrap(); // roh
        let mut s = StartState::neu(String::new());
        let t = w.clubs.iter().position(|c| c.name == env("MESSEN_VEREIN")).unwrap();
        (s.team, s.coach, s.laender_wahl, s.welt) = (Some(t), "Messung".into(), true, Some(welt.clone()));
        s.laender = start_laender(&w).into_iter().take(12).collect();
        match env("MESSEN_ART").as_str() {
            "live" => { s.modus = 1; s.live = Some(livestart::holen_mit(&w, t, true, true, &|_| {})); assert!(matches!(s.live, Some(Ok(_)))); } // roh
            "challenge" => { s.modus = 2; s.szenarien = challenge::alle(); s.szenario = Some(0); } // roh
            _ => {}
        }
        let ende = std::sync::atomic::AtomicBool::new(false);
        let da = |o: &std::sync::atomic::AtomicUsize| o.load(std::sync::atomic::Ordering::Relaxed);
        std::thread::scope(|x| {
            x.spawn(|| {
                let (mut phase, mut t) = (usize::MAX, std::time::Instant::now());
                while !ende.load(std::sync::atomic::Ordering::Relaxed) {
                    let p = da(&fl27::FORT_PHASE);
                    if p != phase { println!("Phase {phase} -> {p}: {} ms", t.elapsed().as_millis()); (phase, t) = (p, std::time::Instant::now()); } // roh
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                println!("Phase {phase} Ende: {} ms", t.elapsed().as_millis()); // roh
            });
            let t = std::time::Instant::now();
            let c = karriere_bauen(&s, w.clone()).unwrap();
            println!("gebaut (alles davor lief im Fenster): {} ms, Tag {}", t.elapsed().as_millis(), c.world.day); // roh
            let t = std::time::Instant::now();
            fl27::fort(fl27::FORT_SPEICHERN, 0);
            c.save().unwrap();
            println!("gespeichert: {} ms", t.elapsed().as_millis()); // roh
            ende.store(true, std::sync::atomic::Ordering::Relaxed);
        });
    }

    /// The last step's countries: every one under exactly one continent (or "others"), the search over all of them.
    #[test]
    fn laender_reiter_und_suche() {
        let mut w = world::testwelt(7);
        w.leagues[0].land = "Atlantis".into();
        w.leagues[1].land = String::new();
        for &c in &w.leagues[0].teams.clone() { for &p in &w.clubs[c].squad.clone() { w.players[p].nat = 0; } }
        let pruefen = |w: &World| {
            let alle = start_laender(w);
            let mut je: Vec<String> = nationen::KONTINENTE.iter().chain(&["?"]).flat_map(|k| start_liste(w, &alle, k, "")).collect();
            assert_eq!(je.len(), alle.len());
            je.sort();
            let mut soll = alle.clone();
            soll.sort();
            assert_eq!(je, soll);
            assert_eq!(start_liste(w, &alle, "alle", "").len(), alle.len());
            let beste = start_liste(w, &alle, "beste", "");
            assert!(beste.len() == alle.len().min(20) && alle.iter().take(20).all(|l| beste.contains(l)));
            alle
        };
        let alle = pruefen(&w);
        assert_eq!(start_liste(&w, &alle, "?", "").into_iter().collect::<std::collections::BTreeSet<_>>(), ["".to_string(), "Atlantis".into()].into());
        // whatever the tab, by the shown name, upper case aside
        for r in ["beste", "SA", "?"] { assert_eq!(start_liste(&w, &alle, r, &nationen::anzeige("Deutschland").to_uppercase()), ["Deutschland"]); }
        for (l, k) in [("Australien", "OZ"), ("Neuseeland", "OZ"), ("Türkei", "EU"), ("Nigeria", "AF"), ("Iran", "AS"), ("Jamaika", "NA"), ("Bolivien", "SA")] { assert_eq!(nationen::kontinent(&w, l), k, "{l}"); }
        // the real world, when it is there: nothing left over
        let d = fl27::sider().join("livecpk/_FL26Megapack/common/etc/pesdb");
        if let Some(w) = fl27::echte_welt(&d).then(|| World::from_pesdb(&d, 7).ok()).flatten() {
            let alle = pruefen(&w);
            eprintln!("{} Länder, ohne Kontinent: {:?}", alle.len(), start_liste(&w, &alle, "?", ""));
        }
    }

    /// The club step: competition, country and search text, whichever was set last wins (report for 1.9).
    #[test]
    fn vereinsschritt_auswahl() {
        let mut w = world::testwelt(7);
        // the test world has one league per country: a second tier for Germany
        let zwei = (0..w.leagues.len()).filter(|&l| w.leagues[l].land != "Deutschland").last().unwrap();
        w.leagues[zwei].land = "Deutschland".into();
        let mut s = StartState::neu(String::new());
        let de: Vec<usize> = (0..w.leagues.len()).filter(|&l| w.leagues[l].land == "Deutschland").collect();
        let fremd = (0..w.leagues.len()).find(|&l| w.leagues[l].land != "Deutschland").unwrap();
        assert!(de.len() > 1);
        s.land_waehlen(&w, Some("Deutschland".into()));
        assert!(de.contains(&s.league) && s.f_liga.is_none());
        // another tier while a competition is chosen
        s.liga_waehlen(de[0]);
        s.team = Some(w.leagues[de[0]].teams[0]);
        s.liga_waehlen(de[1]);
        assert_eq!((s.f_liga, s.league, s.team, s.f_land.as_deref()), (Some(de[1]), de[1], None, Some("Deutschland")));
        // a new text searches the country again, a chosen competition clears the text
        s.such = "china".into();
        s.suche_geaendert();
        assert_eq!((s.f_liga, s.f_land.as_deref()), (None, Some("Deutschland")));
        s.liga_waehlen(de[0]);
        assert!(s.such.is_empty() && s.f_liga == Some(de[0]));
        // another country drops the competition, the club and the text of before
        s.team = Some(w.leagues[de[0]].teams[0]);
        s.such = "china".into();
        s.land_waehlen(&w, Some(w.leagues[fremd].land.clone()));
        assert!(s.f_liga.is_none() && s.team.is_none() && s.such.is_empty() && w.leagues[s.league].land == w.leagues[fremd].land);
        // "all" only widens: the text and the league looked at stay
        s.such = "bay".into();
        let l = s.league;
        s.land_waehlen(&w, None);
        assert_eq!((s.such.as_str(), s.league, s.f_land.is_none()), ("bay", l, true));
    }
}
