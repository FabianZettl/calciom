//! Careers from before the season began on 1 July (until 28.12.2026 day 0 was 1 August): converted once at loading, so
//! that every match, loan, deadline and message keeps its calendar date. Which field is what: docs/SAISON-JULI.md.
//!
//! An absolute day (season * 365 + day) moves on by 31, and so does a day of the season. A (season, day) pair whose day
//! lay in July belongs to the next season now. Lengths, seasons and years stay, as do the week and month numbers
//! (`date::seit_start` counts them from 1 August 2026 as before).
use crate::date::{KARRIERE_START, SEASON_DAYS};
use crate::game::{Career, Neg};
use crate::world::{Club, Fixture, League, Player};

/// `Career::kalender` of a career on the July calendar.
pub const STAND: u8 = 1;
/// The old season's last days (1 to 31 July) come after its new end.
const JULI: u32 = SEASON_DAYS - KARRIERE_START;
/// Beyond every real day: "never", "always" (u32::MAX and the halves of it).
const NIE: u32 = u32::MAX / 4;

/// A day on which something happened or will: 0 is 1 August 2026.
fn tag(x: &mut u32) { if *x < NIE { *x += KARRIERE_START; } }
/// A day where 0 means "none": that stays.
fn frist(x: &mut u32) { if *x > 0 { tag(x); } }
fn tage<'a>(v: impl IntoIterator<Item = &'a mut u32>) { v.into_iter().for_each(tag); }
fn fristen<'a>(v: impl IntoIterator<Item = &'a mut u32>) { v.into_iter().for_each(frist); }
/// Season and day kept apart.
fn paar(season: &mut u32, day: &mut u32) { if *day >= JULI { *season += 1; *day -= JULI; } else { *day += KARRIERE_START; } }

fn verein(c: &mut Club) { frist(&mut c.ki_bis); if let Some(t) = &mut c.trainer { frist(&mut t.frei_ab); } }

/// Open matches after the end of June (title rounds could run into July) move forward to days of their own, in their
/// order. shortcut: a career in the last days of June may get them a day apart; the season's end does not wait.
fn vor_saisonende(l: &mut League, heute: u32) {
    let mut offen: Vec<u32> = l.fixtures.iter().filter(|f| f.hg < 0 && f.day > heute).map(|f| f.day).chain(l.turniere.iter().flat_map(|t| t.ko_tage.iter().copied()).filter(|&d| d > heute)).collect();
    offen.sort_unstable();
    offen.dedup();
    let (mut neu, mut grenze) = (std::collections::HashMap::new(), SEASON_DAYS - 3);
    for &d in offen.iter().rev() {
        if d <= grenze { break; }
        neu.insert(d, grenze.max(heute + 1).min(SEASON_DAYS - 1));
        grenze = grenze.saturating_sub(3);
    }
    let f = |d: &mut u32| if let Some(&n) = neu.get(d) { *d = n; };
    l.fixtures.iter_mut().filter(|x| x.hg < 0).for_each(|x| f(&mut x.day));
    for t in &mut l.turniere { t.tage.iter_mut().for_each(f); t.ko_tage.iter_mut().for_each(f); }
}
fn liga(l: &mut League, heute: u32) {
    tage(l.fixtures.iter_mut().map(|f: &mut Fixture| &mut f.day));
    for t in &mut l.turniere {
        tage([&mut t.von, &mut t.bis].into_iter().chain(&mut t.tage).chain(&mut t.ko_tage));
        t.bis = t.bis.min(SEASON_DAYS); // the open end
    }
    vor_saisonende(l, heute);
}

fn spieler(p: &mut Player) {
    fristen([&mut p.joined, &mut p.talk_day]);
    if let Some(l) = &mut p.leihe { fristen([&mut l.bis_tag, &mut l.beginn]); }
    let r = &mut p.profil;
    for v in &mut r.verletzungen { paar(&mut v.0, &mut v.1); }
    fristen([&mut r.oben, &mut r.schon.von, &mut r.schon.bis]);
    if let Some(d) = &mut r.daheim { frist(&mut d.1); }
    let e = &mut p.ent;
    fristen([&mut e.seit, &mut e.bis, &mut e.sperre_bis, &mut e.rueckkehr_bis, &mut e.inj_beginn, &mut e.rueck_bis, &mut e.reha_bei, &mut e.fitm_bis, &mut e.nw.seit, &mut e.nw.bis, &mut e.nw.gefragt]);
    tage(e.letzter_sprung.iter_mut().chain(e.anlaesse.iter_mut().map(|x| &mut x.1)).chain(e.verlauf.iter_mut().map(|x| &mut x.tag)).chain(&mut e.ausfaelle).chain(e.ohne_bedarf.iter_mut().map(|x| &mut x.1)).chain(e.nw.ende.iter_mut().map(|x| &mut x.1)));
    fristen(e.wege.iter_mut().map(|x| &mut x.2));
    let s = &mut p.ps;
    fristen([&mut s.vorfall, &mut s.streik_ab, &mut s.phase_bis, &mut s.phase_sperre, &mut s.sprung_sperre, &mut s.versprechen_gebrochen, &mut s.verlaengert]);
    tage(s.dyn_gruende.iter_mut().map(|x| &mut x.0).chain(s.gespr.iter_mut().map(|x| &mut x.0)).chain(&mut s.angebote).chain(s.sperre.iter_mut().map(|x| &mut x.1)).chain(s.umschulung.iter_mut().map(|x| &mut x.1)).chain(&mut s.umschulung_start));
    baum(&mut p.st);
}
fn baum(b: &mut crate::skilltree::Baum) {
    tage(b.lernziel.iter_mut().map(|x| &mut x.2).chain(b.pos_lernt.iter_mut().map(|x| &mut x.1)).chain(b.log.iter_mut().map(|x| &mut x.0)).chain(b.vorschlag.iter_mut().map(|x| &mut x.1)));
}
fn verhandlung(n: &mut Neg) { fristen([&mut n.reply_day, &mut n.ends, &mut n.liegt_bis, &mut n.haken_bis, &mut n.kl.ab, &mut n.kl.leihe_bis]); }
fn stadion(s: &mut crate::stadion::Stadion) { tage(s.bau.iter_mut().map(|x| &mut x.fertig).chain(s.chronik.iter_mut().map(|x| &mut x.0))); }

/// Converts a career once; nothing for one that has the July calendar. A career that stood in July gets the day of its
/// new season back, for `juli_nachholen` at the end of loading; until then it stands on 30 June.
pub(crate) fn umrechnen(c: &mut Career) -> Option<u32> {
    if c.kalender >= STAND { return None; }
    c.kalender = STAND;
    let juli = c.world.day.checked_sub(JULI);
    let w = &mut c.world;
    w.day = (w.day + KARRIERE_START).min(SEASON_DAYS - 1);
    let heute = w.day;
    w.leagues.iter_mut().for_each(|l| liga(l, heute));
    // a Club World Cup may have matches after 30 June: Cup::ueber_wechsel takes them along
    for x in &mut w.cups { tage(x.days.iter_mut().chain(x.fx.iter_mut().map(|x| &mut x.f.day))); }
    w.clubs.iter_mut().chain(w.amateure.iter_mut().map(|x| &mut x.0)).for_each(verein);
    fristen(w.trainer_pool.iter_mut().map(|t| &mut t.frei_ab));
    w.players.iter_mut().for_each(spieler);
    for b in &mut w.berichte { paar(&mut b.season, &mut b.day); }
    tage(w.wechsel.iter_mut().map(|x| &mut x.abs));
    fristen(w.nat_turniere.iter_mut().chain(&mut w.nat_quali).flat_map(|t| t.spiele.iter_mut().map(|s| &mut s.tag)));
    tage(w.nat_weg.values_mut().flat_map(|x| [&mut x.0, &mut x.1]));
    if let Some(s) = &mut w.eingespielt.seit { tag(&mut s.1); }
    fristen(w.eingespielt.ab.values_mut().chain([&mut w.eingespielt.vorher]));
    if let Some(p) = &mut w.echter_plan {
        tage(p.pausen.iter_mut().flat_map(|x| [&mut x.0, &mut x.1]).chain(p.europa.iter_mut().flatten()).chain(p.ligen.iter_mut().flat_map(|l| l.spiele.iter_mut().map(|s| &mut s.0))));
    }

    // a live start whose coach counts from the season's first day is put right at loading: that 0 stays
    if c.mgr_since > 0 || c.live_stand == 0 || !c.history.is_empty() { tag(&mut c.mgr_since); }
    tage([&mut c.erste_woche_ab, &mut c.stab_abwerbung_zuletzt]); // their 0 is the career's start
    fristen([&mut c.trainees_ab, &mut c.erlaubnis_ab, &mut c.vorfall_zuletzt.0, &mut c.welt_post.0, &mut c.lockruf_bis, &mut c.bleibt_bis, &mut c.ruhe_bis, &mut c.boykott_bis, &mut c.live_stand, &mut c.neubau.fertig, &mut c.zst.bericht]);
    fristen(c.wissen_info.values_mut().map(|x| &mut x.0).chain(c.notizen.values_mut().flat_map(|n| [&mut n.datum, &mut n.fenster])));
    let b = &mut c.belastungsplan;
    tage(b.pause.iter_mut().map(|x| &mut x.0).chain(b.wichtig.iter_mut().map(|x| &mut x.0)).chain(b.stamm.iter_mut().map(|x| &mut x.0)));
    tage(c.raten.iter_mut().map(|x| &mut x.faellig).chain(c.probetrainings.iter_mut().map(|x| &mut x.1)).chain(c.vorab.iter_mut().map(|x| &mut x.0)).chain(c.sandbox.iter_mut().map(|x| &mut x.3))
        .chain(c.vorkauf.iter_mut().map(|x| &mut x.1)).chain(c.gespraech_termine.iter_mut().map(|x| &mut x.0)).chain(&mut c.ultimatum).chain(c.bitten.iter_mut().map(|x| &mut x.0)).chain(c.trikotwahl.iter_mut().map(|x| &mut x.0)).chain(c.vfristen.iter_mut().map(|x| &mut x.1)));
    tage(c.meilensteine.iter_mut().map(|x| &mut x.1).chain(c.spieler_ms.iter_mut().flatten().map(|x| &mut x.2)).chain(c.pool_antworten.iter_mut().map(|x| &mut x.1)).chain(&mut c.pool_rauschen).chain(c.pool_zuletzt.iter_mut().map(|x| &mut x.1)).chain(c.pool_folgen.iter_mut().map(|x| &mut x.2))
        .chain(c.teamevents.iter_mut().map(|x| &mut x.1)).chain(c.event_punkte.iter_mut().map(|x| &mut x.0)).chain(c.spiele.iter_mut().map(|x| &mut x.abs)).chain(c.verlauf.iter_mut().map(|x| &mut x.abs)).chain(c.fl27_team.iter_mut().map(|x| &mut x.abs))
        .chain(c.ingame_bilder.iter_mut().map(|x| &mut x.abs)).chain(c.kredite.iter_mut().map(|x| &mut x.beginn)).chain(c.ansprache_vor.iter_mut().map(|x| &mut x.tag)).chain(c.gemeldet.iter_mut().map(|x| &mut x.tag)).chain(c.liste_ab.iter_mut().map(|x| &mut x.tag)).chain(c.zst.log.iter_mut().map(|x| &mut x.0)));
    for m in &mut c.momente { tag(&mut m.abs); frist(&mut m.feier.tag); }
    for m in &mut c.marktstatus { if m.seit != 0 { m.seit += KARRIERE_START as i32; } }
    for a in &mut c.anbahnung { tag(&mut a.fertig); frist(&mut a.ab); }
    for a in &mut c.auftraege { tage([&mut a.start, &mut a.ende]); }
    for m in &mut c.inbox { paar(&mut m.season, &mut m.day); frist(&mut m.frist); tage(&mut m.spieltag); }
    for n in &mut c.feed { paar(&mut n.season, &mut n.day); }
    fristen(c.koop_suche.iter_mut().map(|x| &mut x.bis).chain(c.koop_angebote.iter_mut().map(|x| &mut x.frist)).chain(c.bedingungen.iter_mut().map(|x| &mut x.frist)));
    for v in &mut c.vorvertraege {
        // the years count from the season of the move, and 1 July belongs to the next one now
        if v.ab % SEASON_DAYS >= JULI { v.years = v.years.saturating_sub(1); }
        tag(&mut v.tag); frist(&mut v.ab); if let Some(k) = &mut v.kl { fristen([&mut k.ab, &mut k.leihe_bis]); }
    }
    for s in &mut c.sondierungen { tage([&mut s.tag, &mut s.antwort]); }
    c.negs.iter_mut().chain(&mut c.geplant).for_each(verhandlung);
    stadion(&mut c.stadion);
    c.stadien_alt.values_mut().for_each(stadion);
    for p in c.scouts.iter_mut().filter_map(|s| s.p.as_mut()) { fristen([&mut p.bis, &mut p.auftrag_bis]); tage(p.pruefen.iter_mut().map(|x| &mut x.2)); }
    for s in &mut c.stab { fristen([&mut s.bis, &mut s.leben.seit]); }
    fristen(c.stab_alt.iter_mut().map(|x| &mut x.1)); // the same day as the `bis` it is looked up by
    tage(c.termine.iter_mut().map(|x| &mut x.tag).chain(c.touren.iter_mut().flat_map(|x| x.tage.iter_mut())));
    if let Some(s) = &mut c.szenario { frist(&mut s.szenario.tag); }
    baum(&mut c.mst);

    let g = &mut c.geschichten;
    for a in &mut g.arcs { tage([&mut a.start, &mut a.last]); frist(&mut a.tag); }
    frist(&mut g.mem_last);
    let g = &mut c.wg;
    tage(g.abgabe.iter_mut().map(|x| &mut x.bis).chain(g.shopping.iter_mut().map(|x| &mut x.1)).chain(g.gemeldet.iter_mut().map(|x| &mut x.1)));
    let m = &mut c.wm;
    fristen([&mut m.anruf, &mut m.angebot, &mut m.wunsch].into_iter().chain(m.wuensche.iter_mut().flat_map(|x| [&mut x.seit, &mut x.bis])).chain(m.faelle.iter_mut().map(|x| &mut x.bis)));
    let m = &mut c.me;
    tage(m.themen.iter_mut().map(|x| &mut x.1).chain(m.zusagen.iter_mut().flat_map(|x| [&mut x.2, &mut x.3])).chain(m.geruechte.iter_mut().map(|x| &mut x.1)).chain(m.aussagen.iter_mut().map(|x| &mut x.0)).chain(m.aktion_sperre.iter_mut().map(|x| &mut x.1)).chain(m.sendung.iter_mut().map(|x| &mut x.2)));
    fristen(&mut m.sendung_zuletzt);
    let m = &mut c.mensch;
    frist(&mut m.vertrag_bis);
    tage(m.gruende.iter_mut().map(|x| &mut x.abs).chain(m.konflikte.iter_mut().map(|x| &mut x.seit)).chain(m.strafen.iter_mut().map(|x| &mut x.0)).chain(&mut m.anliegen).chain(m.job_sperre.iter_mut().map(|x| &mut x.1)).chain(m.neg_sperre.iter_mut().map(|x| &mut x.1))
        .chain(m.co_eintraege.iter_mut().map(|x| &mut x.0)).chain(m.co_sperre.iter_mut().map(|x| &mut x.1)).chain(m.story_sperre.iter_mut().map(|x| &mut x.1)).chain(m.story_folgen.iter_mut().map(|x| &mut x.2)).chain(m.story_anliegen.iter_mut().map(|x| &mut x.1)).chain(m.story_erzaehlt.iter_mut().map(|x| &mut x.1)).chain(m.elfen.iter_mut().map(|x| &mut x.abs)));
    for v in &mut m.versprechen { tage([&mut v.seit, &mut v.frist]); frist(&mut v.entschieden); }
    let m = &mut c.mgr;
    tage(m.anwerbung.iter_mut().map(|x| &mut x.1).chain(m.bewerbung_sperre.iter_mut().map(|x| &mut x.1)).chain(m.bewerbungen.iter_mut().map(|x| &mut x.seit)));
    fristen(m.bewerbungen.iter_mut().flat_map(|x| [&mut x.halten_bis, &mut x.entscheid]));
    let p = &mut c.privat;
    p.jahrestag = (p.jahrestag + KARRIERE_START) % SEASON_DAYS; // comes round every year
    tage(p.gruende.iter_mut().map(|x| &mut x.0).chain(p.kinder.iter_mut().map(|x| &mut x.1)).chain(p.sponsoren.iter_mut().map(|x| &mut x.2)).chain(p.kurs.iter_mut().map(|x| &mut x.1)).chain(p.besuche.iter_mut().map(|x| &mut x.1)).chain(p.auszuege.iter_mut().map(|x| &mut x.abs)));
    fristen(p.termine.iter_mut().flat_map(|x| std::iter::once(&mut x.bis).chain(&mut x.abgesagt)).chain([&mut p.erschoepft_gemeldet]));
    let w = &mut c.wi;
    tage(w.bau.iter_mut().map(|x| &mut x.2).chain(w.heimspiele.iter_mut().map(|x| &mut x.0)).chain(w.investor.iter_mut().map(|x| &mut x.seit)));
    fristen(w.vertraege.iter_mut().chain(&mut w.angebote).map(|x| &mut x.frist).chain([&mut w.investor_frage, &mut w.ffp.sperre_bis]));
    juli
}

/// A career that stood in July: the season's end it had before it on 31 July was on 30 June now, so it comes at once and
/// the career goes on where it stood. Friendlies fixed for July stay.
pub(crate) fn juli_nachholen(c: &mut Career, tag: u32) {
    let mut termine = std::mem::take(&mut c.termine);
    termine.retain(|t| t.tag >= SEASON_DAYS);
    c.world.day = SEASON_DAYS; // the day step stands there when a season ends
    c.saisonwechsel(tag);
    c.liga_nicht.clear(); // otherwise on 1 July (kaderliste.rs)
    for t in &mut termine { t.tag -= SEASON_DAYS; }
    c.termine.extend(termine);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{abs_day, Action};
    use crate::termine::Vorvertrag;

    /// The date of a season day in the old calendar (day 0 = 1 August), counted here on its own.
    fn alt(season: u32, day: u32) -> (i32, u32, u32) {
        let (mut m, mut d) = (8, day);
        for l in [31, 30, 31, 30, 31, 31, 28, 31, 30, 31, 30, 31] {
            if d < l { break; }
            d -= l;
            m += 1;
        }
        let naechstes = (m > 12) as u32;
        (crate::date::START_YEAR + (season + naechstes) as i32, m - 12 * naechstes, d + 1)
    }
    fn neu(abs: u32) -> (i32, u32, u32) { crate::date::ymd(abs / SEASON_DAYS, abs % SEASON_DAYS) }
    fn karriere() -> Career { Career::new(crate::world::testwelt(7), 0, "Test") }
    /// A career saved with the old calendar on this day.
    fn alte_karriere(tag: u32) -> Career { auf_alt(karriere(), tag) }
    fn auf_alt(mut c: Career, tag: u32) -> Career {
        for l in &mut c.world.leagues {
            for f in &mut l.fixtures { f.day -= KARRIERE_START; }
            for t in &mut l.turniere { for d in t.tage.iter_mut().chain(&mut t.ko_tage) { *d -= KARRIERE_START; } t.von = t.von.saturating_sub(KARRIERE_START); }
        }
        c.world.cups.retain(|k| k.days.iter().chain(k.fx.iter().map(|x| &x.f.day)).all(|&d| d >= KARRIERE_START));
        assert!(!c.world.cups.is_empty());
        for k in &mut c.world.cups { for d in k.days.iter_mut().chain(k.fx.iter_mut().map(|x| &mut x.f.day)) { *d -= KARRIERE_START; } }
        (c.world.day, c.mgr_since, c.kalender) = (tag, 0, 0);
        c
    }
    fn laden(c: &Career, dir: &std::path::Path) -> Career {
        std::fs::create_dir_all(dir).unwrap();
        let datei = dir.join("alt.json");
        std::fs::write(&datei, serde_json::to_vec(c).unwrap()).unwrap();
        crate::game::load(&datei).unwrap()
    }
    fn ordner(name: &str) -> std::path::PathBuf { std::env::temp_dir().join(format!("calciom-juli-{name}-{}", std::process::id())) }
    /// A player of another club who comes to us on loan.
    fn leihspieler(c: &mut Career) -> usize {
        c.world.day = KARRIERE_START;
        c.transfer_budget = 1e9;
        let own = c.own as i32;
        (0..c.world.players.len()).find(|&p| c.world.players[p].team >= 0 && c.world.players[p].team != own && c.world.players[p].contract_end > 0 && c.leihe_holen(p).is_ok()).unwrap()
    }

    /// Every match, loan and message has the same date before and after; a second time changes nothing.
    #[test]
    fn alter_spielstand_behaelt_jedes_datum() {
        let mut c = alte_karriere(100);
        let p = leihspieler(&mut c);
        c.world.day = 100;
        let l = c.world.players[p].leihe.as_mut().unwrap();
        (l.beginn, l.bis_tag) = (0, 183);
        c.world.players[p].ps.verlaengert = 64;
        // month and week numbers, counted the old way
        (c.wi.anfrage[1], c.wi.angebot_monat, c.wg.woche.0) = (100 / 30 + 1, 100 / 30, 100 / 7);
        c.world.players[p].profil.verletzungen = vec![(0, 40, "a".into(), 5), (0, 340, "b".into(), 5)]; // roh
        c.inbox.clear();
        for (i, (season, day)) in [(0, 0), (0, 153), (0, 340), (1, 20)].into_iter().enumerate() {
            c.msg(1, "a", &format!("b{i}"), "c", Action::None); // roh
            let m = &mut c.inbox[0];
            (m.season, m.day, m.frist) = (season, day, abs_day(season, day) + 7);
        }
        c.spiele.push(crate::spielgefuehl::SpielZeile { abs: 64, ..Default::default() });
        c.anbahnung = [0, 153, 334].map(|ab| serde_json::from_value(serde_json::json!({ "p": 0, "von": 1, "nach": 2, "preis": 1.0, "grund": "leer", "fertig": 110, "ab": ab })).unwrap()).to_vec(); // roh
        let mut n = c.clone();
        assert_eq!(umrechnen(&mut n), None);
        assert_eq!(n.anbahnung.iter().map(|a| (a.fertig, a.ab)).collect::<Vec<_>>(), [(141, 0), (141, 184), (141, 365)], "at once, 1 January, 1 July");

        assert_eq!((n.world.season, n.world.day, n.mgr_since, n.kalender), (0, 131, 31, STAND));
        let heute = crate::date::seit_start(n.abs());
        assert_eq!((n.wi.anfrage, n.wi.angebot_monat, n.wg.woche.0), ([0, heute / 30 + 1, 0, 0, 0], heute / 30, heute / 7), "still this month and this week");
        let mut spiele = 0;
        for (a, b) in c.world.leagues.iter().flat_map(|l| &l.fixtures).zip(n.world.leagues.iter().flat_map(|l| &l.fixtures)) {
            assert_eq!((a.h, a.a, alt(0, a.day)), (b.h, b.a, neu(b.day)));
            spiele += 1;
        }
        for (a, b) in c.world.cups.iter().flat_map(|k| &k.fx).zip(n.world.cups.iter().flat_map(|k| &k.fx)) { assert_eq!((a.f.h, alt(0, a.f.day)), (b.f.h, neu(b.f.day))); spiele += 1; }
        assert!(spiele > 300, "{spiele}");
        assert_eq!(c.inbox.len(), 4);
        for (a, b) in c.inbox.iter().zip(&n.inbox) {
            assert_eq!(alt(a.season, a.day), crate::date::ymd(b.season, b.day));
            assert_eq!(alt(a.frist / 365, a.frist % 365), neu(b.frist));
        }
        let l = n.world.players[p].leihe.as_ref().unwrap();
        assert_eq!((l.beginn, neu(l.bis_tag)), (0, (2027, 1, 31)), "0 stays \"no date\"");
        assert_eq!(n.world.players[p].profil.verletzungen.iter().map(|v| (v.0, v.1)).collect::<Vec<_>>(), [(0, 71), (1, 6)]);
        assert_eq!(neu(n.spiele.last().unwrap().abs), alt(0, 64));
        assert_eq!(neu(n.world.players[p].ps.verlaengert), alt(0, 64));

        let vorher = serde_json::to_string(&n).unwrap();
        assert_eq!(umrechnen(&mut n), None);
        assert!(serde_json::to_string(&n).unwrap() == vorher, "converted once only");
    }

    /// Loading converts, keeps a copy of the save as it was, and does nothing to a save it has converted.
    #[test]
    fn laden_sichert_und_rechnet_um() {
        let dir = ordner("laden"); // roh
        let c = alte_karriere(100);
        let n = laden(&c, &dir);
        assert_eq!((n.world.season, n.world.day, n.kalender), (0, 131, STAND));
        let kopie = dir.join(crate::id("sicherungen")).join("alt.vor-saison-juli.json");
        let k: serde_json::Value = serde_json::from_slice(&std::fs::read(&kopie).unwrap()).unwrap();
        assert_eq!((k["world"]["day"].as_u64(), k["kalender"].as_u64()), (Some(100), Some(0)));
        assert_eq!(laden(&n, &dir).world.day, 131);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 7 July in the old calendar: the season's change comes at once, the date and a friendly of 17 July stay.
    #[test]
    fn karriere_im_juli() {
        let mut c = alte_karriere(0);
        let p = leihspieler(&mut c);
        let von = c.world.players[p].leihe.as_ref().unwrap().von;
        c.world.day = 340;
        c.termine = vec![crate::vorbereitung::Termin { tag: 350, gegner: 3, ..Default::default() }];
        let dir = ordner("juli"); // roh
        let n = laden(&c, &dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(crate::date::ymd(n.world.season, n.world.day), alt(0, 340));
        assert_eq!((n.world.season, n.world.day), (1, 6));
        assert_eq!(n.world.players[p].team, von as i32, "the loan is over");
        assert!(n.termine.iter().any(|t| t.tag == 16 && t.gegner == 3), "{:?}", n.termine);
        assert!(n.world.leagues.iter().all(|l| !l.fixtures.is_empty() && l.fixtures.iter().all(|f| f.hg < 0 && f.day > 6)));
        assert!(!n.history.is_empty());
    }

    /// 2 July 2029 in the old calendar, the round of 16 of the Club World Cup played and the quarter-finals drawn for the
    /// 4th: they keep their dates over the season's change that comes at once, the results stay, and it is played to its end.
    #[test]
    fn karriere_in_der_klub_wm() {
        fn klub_wm(w: &crate::world::World) -> usize { w.cups.iter().position(|c| c.plan().is_some_and(|p| p.kuerzel == "fifa_club_world_cup")).expect("the Club World Cup") } // roh
        fn spielen(w: &mut crate::world::World, tage: std::ops::Range<u32>) {
            for day in tage {
                w.day = day;
                let ci = klub_wm(w);
                for fi in 0..w.cups[ci].fx.len() {
                    let x = w.cups[ci].fx[fi].f;
                    if x.day != day || x.hg >= 0 { continue; }
                    let (hg, ag) = (w.rng.poisson(1.4) as u8, w.rng.poisson(1.1) as u8);
                    w.finish_cup_match(ci, fi, &mut crate::world::MatchResult { h: x.h, a: x.a, hg, ag, ..Default::default() });
                }
                w.cup_progress();
            }
        }
        // the small test world has no clubs of the other continents
        let p = std::env::var("CALCIOM_WELT").map(std::path::PathBuf::from).unwrap_or_else(|_| crate::fl27::sider().join("livecpk/_FL26Megapack/common/etc/pesdb"));
        if !crate::fl27::echte_welt(&p) { return; }
        let mut c = Career::new(crate::world::World::from_pesdb(&p, 5).unwrap(), 0, "Test");
        (c.world.season, c.world.day) = (2, 0);
        for p in &mut c.world.players { p.contract_end += 2; }
        c.world.setup_cups(None);
        spielen(&mut c.world, 340..SEASON_DAYS);
        let c = auf_alt(c, 335);
        let k = &c.world.cups[klub_wm(&c.world)];
        let offen: Vec<_> = k.fx.iter().filter(|x| x.f.hg < 0).map(|x| (x.f.h, x.f.a, alt(2, x.f.day))).collect();
        let gespielt: Vec<_> = k.fx.iter().filter(|x| x.f.hg >= 0).map(|x| (x.f.h, x.f.a, x.f.hg, x.f.ag)).collect();
        assert_eq!((offen.len(), gespielt.len()), (4, 48 + 8));
        assert!(offen.iter().all(|x| (x.2.0, x.2.1) == (2029, 7)), "{offen:?}");

        let dir = ordner("klubwm"); // roh
        let mut n = laden(&c, &dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!((n.world.season, n.world.day), (3, 1));
        assert_eq!(crate::date::ymd(3, 1), alt(2, 335));
        let k = &n.world.cups[klub_wm(&n.world)];
        assert_eq!(k.fx.iter().map(|x| (x.f.h, x.f.a, crate::date::ymd(3, x.f.day))).collect::<Vec<_>>(), offen);
        assert!(k.fx.iter().all(|x| x.f.hg < 0));
        assert_eq!(k.spiele().filter(|x| x.f.hg >= 0).map(|x| (x.f.h, x.f.a, x.f.hg, x.f.ag)).collect::<Vec<_>>(), gespielt);
        spielen(&mut n.world, 1..KARRIERE_START);
        let k = &n.world.cups[klub_wm(&n.world)];
        assert_eq!((k.spiele().count(), k.winner.is_some()), (63, true));
    }

    /// Saves written by the version before the change (CALCIOM_ALT: a folder with dezember.json and juli.json): every date
    /// stays, a second loading changes nothing, and the career goes on past 1 July.
    #[test]
    #[ignore]
    fn echtes_altformat() {
        let quelle = std::path::PathBuf::from(std::env::var("CALCIOM_ALT").unwrap());
        for name in ["dezember", "juli"] { // roh
            let dir = ordner(name);
            std::fs::create_dir_all(&dir).unwrap();
            let datei = dir.join("k.json");
            std::fs::copy(quelle.join(format!("{name}.json")), &datei).unwrap();
            let a: Career = serde_json::from_slice(&std::fs::read(&datei).unwrap()).unwrap();
            assert_eq!(a.kalender, 0);
            let mut n = crate::game::load(&datei).unwrap();
            assert_eq!(crate::date::ymd(n.world.season, n.world.day), alt(a.world.season, a.world.day));
            let juli = a.world.day >= JULI;
            // matches, by competition
            let (mut gleich, mut verlegt) = (0, 0);
            if !juli {
                for (x, y) in a.world.leagues.iter().zip(&n.world.leagues) {
                    assert_eq!(x.fixtures.len(), y.fixtures.len(), "{}", x.name);
                    let m = |l: &League, d: &dyn Fn(u32) -> (i32, u32, u32)| { let mut v: Vec<_> = l.fixtures.iter().map(|f| (f.h, f.a, f.hg, f.ag, f.zeit, d(f.day))).collect(); v.sort(); v };
                    for (i, j) in m(x, &|d| alt(0, d)).into_iter().zip(m(y, &neu)) { if i == j { gleich += 1; } else { verlegt += 1; println!("{name}, {}: {i:?} -> {j:?}", x.name); } }
                }
                let m = |c: &Career, d: &dyn Fn(u32) -> (i32, u32, u32)| { let mut v: Vec<_> = c.world.cups.iter().flat_map(|k| k.fx.iter().map(move |x| (k.name.clone(), x.stage, x.leg, x.f.h, x.f.a, x.f.hg, x.f.ag, x.f.day))).map(|x| (x.0, x.1, x.2, x.3, x.4, x.5, x.6, d(x.7))).collect(); v.sort(); v };
                let (x, y) = (m(&a, &|d| alt(0, d)), m(&n, &neu));
                assert!(x == y, "cup matches: {} and {}", x.len(), y.len());
                gleich += x.len();
            }
            // loans and contracts
            let (mut leihen, mut vertraege) = (0, 0);
            for (p, (x, y)) in a.world.players.iter().zip(&n.world.players).enumerate() {
                if !juli {
                    assert_eq!((x.team, x.contract_end, x.leihe.is_some()), (y.team, y.contract_end, y.leihe.is_some()), "{}", x.name);
                    if let (Some(l), Some(m)) = (&x.leihe, &y.leihe) { leihen += 1; assert_eq!((l.von, l.bis, l.bis_tag > 0), (m.von, m.bis, m.bis_tag > 0)); if l.bis_tag > 0 { assert_eq!(alt(l.bis_tag / 365, l.bis_tag % 365), neu(m.bis_tag)); } }
                    vertraege += 1;
                } else if let Some(l) = x.leihe.as_ref().filter(|l| l.bis_tag == 0) {
                    leihen += 1;
                    assert!(l.bis > a.world.season || y.leihe.as_ref().is_none_or(|m| m.bis >= n.world.season), "{p} {}: on loan until {}", x.name, l.bis);
                } else if x.team == a.own as i32 && x.youth == 0 {
                    vertraege += 1;
                    assert!(y.team != a.own as i32 || y.contract_end >= n.world.season, "{}: contract until {}", y.name, y.contract_end);
                }
            }
            // messages
            let mut da: std::collections::HashMap<_, usize> = Default::default();
            for m in &n.inbox { *da.entry((m.from.clone(), m.title.clone(), crate::date::ymd(m.season, m.day))).or_default() += 1; }
            let weg: Vec<_> = a.inbox.iter().filter(|m| !da.contains_key(&(m.from.clone(), m.title.clone(), alt(m.season, m.day)))).map(|m| (&m.title, alt(m.season, m.day))).collect();
            println!("{name}: {gleich} matches on their date, {verlegt} moved, {leihen} loans, {vertraege} contracts, {} messages, not found {weg:?}", a.inbox.len());
            assert!(verlegt == 0 && (juli || weg.is_empty()));

            // a second time: nothing is converted
            std::fs::write(&datei, serde_json::to_vec(&n).unwrap()).unwrap();
            let z = crate::game::load(&datei).unwrap();
            let tage = |c: &Career| (c.kalender, c.world.season, c.world.day, c.world.leagues.iter().flat_map(|l| l.fixtures.iter().map(|f| f.day)).collect::<Vec<_>>(), c.inbox.iter().map(|m| (m.season, m.day, m.frist)).collect::<Vec<_>>(), c.world.players.iter().map(|p| (p.joined, p.leihe.as_ref().map(|l| l.bis_tag))).collect::<Vec<_>>());
            assert!(tage(&z) == tage(&n), "converted once only");
            let _ = std::fs::remove_dir_all(&dir);

            // on past 1 July and the first matches
            let ziel = (n.world.season + !juli as u32) * SEASON_DAYS + 70;
            n.mensch.vertrag_bis = u32::MAX;
            while n.abs() < ziel {
                if n.today_match().is_some() { let r = n.prepare_match(None); n.apply_own_match(r); }
                (n.ultimatum, n.fired, n.press) = (None, false, None);
                n.end_day().unwrap();
                assert!(!n.own_fixtures().iter().any(|x| x.1.hg < 0 && x.1.day < n.world.day), "{name}, day {}: an own match left behind", n.world.day);
            }
            assert!(n.world.season == 1 && !n.history.is_empty() && n.world.players.iter().all(|p| p.leihe.as_ref().is_none_or(|l| l.bis >= 1)));
            assert!(n.world.leagues[n.league()].fixtures.iter().any(|f| f.hg >= 0), "the new season is being played");
        }
    }

    /// 1 July: the loan is back, the contract has ended, the pre-contract is carried out.
    #[test]
    fn erster_juli() {
        let mut c = karriere();
        let p = leihspieler(&mut c);
        let von = c.world.players[p].leihe.as_ref().unwrap().von;
        let frei = c.squad().into_iter().find(|&x| c.world.players[x].leihe.is_none()).unwrap();
        c.world.players[frei].contract_end = 0;
        let q = *c.world.clubs[c.own + 1].squad.iter().find(|&&x| c.world.players[x].leihe.is_none() && x != p).unwrap();
        c.world.players[q].contract_end = 0;
        c.vorvertraege.push(Vorvertrag { pid: q, von: c.own + 1, nach: c.own, wage: 1e6, years: 3, tag: 200, ab: 0, ablose: 0.0, grund: String::new(), kl: None });
        c.world.day = SEASON_DAYS - 1;
        assert_eq!(crate::date::ymd(0, c.world.day), (2027, 6, 30));
        assert_eq!([p, frei, q].map(|x| c.world.players[x].team), [c.own as i32, c.own as i32, c.own as i32 + 1], "still there on 30 June");
        c.world.day += 1;
        c.saisonwechsel(0);
        assert_eq!(crate::date::ymd(c.world.season, c.world.day), (2027, 7, 1));
        assert_eq!(c.world.players[p].team, von as i32);
        assert_ne!(c.world.players[frei].team, c.own as i32);
        assert_eq!(c.world.players[q].team, c.own as i32);
    }

    /// Everything agreed for 1 July, in a career on this calendar and in one saved with the old one: on that day the
    /// season changes first, then each of them moves once, on the terms agreed. Nobody is lost or in two squads.
    #[test]
    fn vereinbartes_zum_ersten_juli() {
        use crate::game::Anbahnung;
        const JUNI: u32 = 340; // 6 June
        for alt_stand in [false, true] {
            let mut c = karriere();
            let own = c.own;
            c.world.day = JUNI;
            c.gehalt_plus = 1e9;
            for k in &mut c.world.clubs { k.balance = 1e9; }
            for x in &mut c.world.players { if x.youth == 0 { (x.age, x.contract_end) = (24, 3); } }
            // more than the coming season's budget alone would pay
            let fee = c.saisonbudget() * 1.2;
            assert!(fee > 1e6 && fee < 9e8);
            c.transfer_budget = fee + 1e6;
            let mut vereine = (1..c.world.clubs.len()).filter(|&k| c.world.erste_von(k).is_none() && c.world.clubs[k].squad.len() > 20 && k != own).collect::<Vec<_>>().into_iter();
            let mut fremd = |c: &Career| vereine.find_map(|k| c.world.clubs[k].squad.iter().copied().find(|&p| c.world.players[p].youth == 0 && c.world.players[p].leihe.is_none() && c.kaderregel_verstoss(own, p).is_none()).map(|p| (p, k))).unwrap();
            let unsere: Vec<usize> = c.squad().into_iter().filter(|&p| c.world.players[p].youth == 0).skip(4).take(2).collect();

            let (kauf, _) = fremd(&c);
            let i = c.neg_anlegen(kauf);
            (c.negs[i].fee, c.negs[i].years, c.negs[i].wage) = (fee, 2, 1e6);
            let n = c.negs.remove(i);
            c.vormerken(n);
            let (her, _) = fremd(&c);
            let i = c.neg_anlegen(her);
            (c.negs[i].leihe, c.negs[i].fee) = (Some((12, 0, 0.0)), 1e5);
            let n = c.negs.remove(i);
            c.vormerken(n);
            let (verkauf, weg) = (unsere[0], unsere[1]);
            let n = c.verkauf_neg(verkauf, 1, 2e6);
            c.vormerken(Neg { fee: 2e6, ..n });
            let k = (2..60).find(|&k| c.leihe_will(weg, k, true)).unwrap();
            let n = c.verkauf_neg(weg, k, 1e5);
            c.vormerken(Neg { leihe: Some((0, 0, 0.0)), leih_anteil: 0.8, ..n });
            // between two other clubs
            let (ki, von) = fremd(&c);
            let nach = (1..c.world.clubs.len()).find(|&n| n != von && n != own && c.vollzug_verstoss(ki, von, n, 3e6).is_none()).unwrap();
            c.ki_vorab_abschliessen(&Anbahnung { p: ki, von, nach, preis: 3e6, grund: "leer".into(), fertig: JUNI, stufe: 0, ab: SEASON_DAYS }, SEASON_DAYS); // roh
            // here on loan since 1 January for six months, which end on 2 July; his contract at home ends on 30 June
            let (kurz, heim) = fremd(&c);
            c.world.day = 184;
            c.leihe_vollziehen(kurz, 6, 0, 0.0, 0.0, false);
            c.world.day = JUNI;
            c.world.players[kurz].contract_end = 0;
            assert_eq!(c.world.players[kurz].leihe.as_ref().unwrap().bis_tag, SEASON_DAYS + 1);

            let mut c = if alt_stand {
                for n in &mut c.geplant { n.kl.ab -= KARRIERE_START; }
                for v in &mut c.vorvertraege { (v.tag, v.ab, v.years) = (v.tag - KARRIERE_START, v.ab - KARRIERE_START, v.years + 1); }
                c.world.players[kurz].leihe.as_mut().unwrap().bis_tag -= KARRIERE_START;
                let dir = ordner("vereinbart"); // roh
                let n = laden(&auf_alt(c, JUNI - KARRIERE_START), &dir);
                let _ = std::fs::remove_dir_all(&dir);
                n
            } else { c };
            assert_eq!((c.world.season, c.world.day), (0, JUNI));
            assert!(c.geplant.len() == 4 && c.geplant.iter().map(|n| n.kl.ab).chain(c.vorvertraege.iter().map(|v| v.ab)).all(|ab| ab == SEASON_DAYS), "1 July");

            c.mensch.vertrag_bis = u32::MAX;
            let alle = [kauf, her, verkauf, weg, ki, kurz];
            let vorher = alle.map(|p| c.world.players[p].team);
            while c.abs() < SEASON_DAYS + 3 {
                if c.today_match().is_some() { let r = c.prepare_match(None); c.apply_own_match(r); }
                (c.ultimatum, c.fired, c.press) = (None, false, None);
                c.end_day().unwrap();
                if c.world.season == 0 { assert_eq!(alle.map(|p| c.world.players[p].team), vorher, "day {}", c.world.day); }
                for p in alle {
                    let da: Vec<i32> = (0..c.world.clubs.len()).filter(|&k| c.world.clubs[k].squad.contains(&p)).flat_map(|k| c.world.clubs[k].squad.iter().filter(|&&x| x == p).map(move |_| k as i32)).collect();
                    let t = c.world.players[p].team;
                    assert_eq!(da, if t >= 0 { vec![t] } else { vec![] }, "{alt_stand}, day {}, {p}", c.world.day);
                }
            }
            let x = |p: usize| &c.world.players[p];
            assert_eq!((x(kauf).team, x(kauf).contract_end, x(kauf).joined), (own as i32, 2, SEASON_DAYS), "two years from the new season on; {:?}", c.inbox.iter().take(12).map(|m| &m.body).collect::<Vec<_>>());
            assert_eq!((x(her).team, x(her).leihe.as_ref().map(|l| l.bis_tag)), (own as i32, Some(2 * SEASON_DAYS - 1)), "until 30 June");
            assert_eq!(x(verkauf).team, 1);
            assert_eq!((x(weg).team, x(weg).leihe.as_ref().map(|l| (l.von, l.bis))), (k as i32, Some((own, 1))));
            assert_eq!((x(ki).team, x(ki).contract_end, x(ki).joined), (nach as i32, crate::world::contract_years(24), SEASON_DAYS));
            assert!(x(kurz).leihe.is_none() && x(kurz).team != own as i32 && (x(kurz).team != heim as i32 || x(kurz).contract_end > 0), "his contract and the loan ended together");
            assert!(c.geplant.is_empty() && !c.vorvertraege.iter().any(|v| alle.contains(&v.pid)));
            for p in [kauf, her, verkauf, weg, ki] { assert_eq!(c.world.wechsel.iter().filter(|w| w.p == p && w.abs >= SEASON_DAYS).count(), 1, "one move in the log"); }
        }
    }
    /// While the season is being closed it is 1 July already: the summer window's moves are counted, not the winter's.
    #[test]
    fn letztes_fenster_am_saisonwechsel() {
        let mut c = karriere();
        for (tag, soll) in [(183, 0), (184, 184), (364, 184), (365, 365)] { c.world.day = tag; assert_eq!(c.world.letztes_fenster(), soll); }
    }
    /// Talks that miss the winter window about a man whose contract ends on 30 June: there is no 1 July deal to make.
    #[test]
    fn kauf_nach_vertragsende_gibt_es_nicht() {
        for (ende, laeuft) in [(0, false), (1, true)] {
            let mut c = karriere();
            c.world.day = crate::world::WINDOWS[1].1;
            let p = c.world.clubs[c.own + 1].squad[5];
            c.world.players[p].contract_end = ende;
            let i = c.neg_anlegen(p);
            c.negotiations(None);
            assert_eq!(c.negs[i].stage < 2, laeuft, "{}", c.negs[i].text);
        }
    }

    #[test]
    fn fenster_vom_ersten_juli() {
        let mut c = karriere();
        let offen: Vec<u32> = (0..SEASON_DAYS).filter(|&d| { c.world.day = d; c.in_window().is_some() }).collect();
        let datum = |d: u32| { let (_, m, t) = crate::date::ymd(0, d); (m, t) };
        assert_eq!((offen.len(), datum(offen[0]), datum(offen[61]), datum(offen[62]), datum(offen[92])), (93, (7, 1), (8, 31), (1, 1), (1, 31)));
    }
}
