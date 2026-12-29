//! Career end (Fabian 3.12.): a retired player stays in the world with the season he stopped, his last club and what he
//! does now: coach (into the coach pool after his licence), co-trainer, youth coach or scout (he applies, our own former
//! players first), pundit, ambassador or private life. In the first seasons after it a few can be brought back for a lot
//! of money (ruhestand.toml).
use crate::game::Career;
use crate::mensch::zufall;

pub const TRAINER: u8 = 1;
pub const CO_TRAINER: u8 = 2;
pub const SCOUT: u8 = 3;
pub const JUGENDTRAINER: u8 = 4;
pub const EXPERTE: u8 = 5;
pub const BOTSCHAFTER: u8 = 6;
pub const PRIVAT: u8 = 7;
const SCHLUESSEL: [&str; 8] = [crate::id("unbekannt"), crate::id("trainer"), crate::id("co_trainer"), crate::id("scout"), crate::id("jugendtrainer"), crate::id("experte"), crate::id("botschafter"), crate::id("privat")];

fn f(k: &str) -> f32 { crate::regeln::f("ruhestand", k) }

/// What a player does after his career: fixed per player (his id), good players lean to coach, pundit or ambassador.
pub fn danach_waehlen(id: u32, ovr: f32) -> u8 {
    let ueber = (ovr - f("danach.ovr_gut")).max(0.0);
    let g = [
        (TRAINER, f("danach.trainer") + ueber * f("danach.trainer_je_punkt")),
        (CO_TRAINER, f("danach.co_trainer")),
        (SCOUT, f("danach.scout")),
        (JUGENDTRAINER, f("danach.jugendtrainer")),
        (EXPERTE, f("danach.experte") + ueber * f("danach.experte_je_punkt")),
        (BOTSCHAFTER, f("danach.botschafter") + ueber * f("danach.botschafter_je_punkt")),
        (PRIVAT, f("danach.privat")),
    ];
    let summe: f32 = g.iter().map(|x| x.1).sum();
    let mut z = zufall(&[crate::id("danach"), &id.to_string()]) * summe;
    for (k, w) in g { if z < w { return k; } z -= w; }
    PRIVAT
}

/// The chance that he stops at this season's end (`age` is his new age): the age table, good players and keepers count
/// younger, stars never before `star_alter`, a valid contract makes it rarer, a long injury likelier (ruhestand.toml [ende]).
pub fn ende_chance(pl: &crate::world::Player, age: u8, season: u32) -> f32 {
    if age as f32 >= f("ende.alter_max") { return 1.0; }
    if pl.ovr >= f("ende.star_ovr") && (age as f32) < f("ende.star_alter") { return 0.0; }
    let mut jaenger = ((pl.ovr - f("ende.ovr_ab")) / f("ende.ovr_je_jahr")).clamp(0.0, f("ende.ovr_max_jahre")).floor();
    if pl.pos == crate::id("GK") { jaenger += f("ende.torwart_jahre"); }
    let mut c = crate::world::retire_chance((age as f32 - jaenger).max(0.0) as u8);
    if pl.contract_end > season { c *= f("ende.vertrag_faktor"); }
    if pl.inj as f32 >= f("ende.verletzt_tage") { c *= f("ende.verletzt_faktor"); }
    c.min(1.0)
}

impl Career {
    /// He stops (end of season, before the age goes up): out of his squad, the season played into his career stations,
    /// the year, the last club and what comes next kept; a future coach goes into the coach pool.
    pub fn karriere_beenden(&mut self, i: usize) {
        let season = self.world.season;
        let abs = self.abs();
        let (id, t, ovr) = { let p = &self.world.players[i]; (p.id, p.team, p.ovr) };
        let club = if t >= 0 { self.world.clubs[t as usize].name.clone() } else { String::new() };
        if t >= 0 { self.world.clubs[t as usize].squad.retain(|&x| x != i); }
        self.xi.retain(|&x| x != i);
        let danach = danach_waehlen(id, ovr);
        let cm = crate::wertung::wert(&self.world, i);
        let stationen = self.saison_stationen(i);
        let p = &mut self.world.players[i];
        p.profil.laufbahn.extend(stationen);
        p.profil.staerke_merken(season, p.ovr, cm);
        p.team = -2;
        p.listed = false;
        p.leihe = None;
        p.profil.ligen.clear();
        p.profil.ende = season + 1;
        p.profil.ende_verein = if club.is_empty() { p.profil.laufbahn.last().map(|x| x.1.clone()).unwrap_or_default() } else { club };
        p.profil.danach = danach;
        if danach == TRAINER { self.trainer_werden(i, t, abs); }
    }

    /// A future coach into the coach pool, free a licence after `ab`; he learned from the coach of club `t`: his playing
    /// idea and formations come along.
    fn trainer_werden(&mut self, i: usize, t: i32, ab: u32) {
        let (id, ovr) = (self.world.players[i].id, self.world.players[i].ovr);
        let vorbild = if t >= 0 { self.world.clubs[t as usize].trainer.clone() } else { None };
        let land = if t >= 0 { self.world.leagues[self.world.clubs[t as usize].league].land.clone() } else { String::new() };
        let ideen = [crate::id("ballbesitz"), crate::id("konter"), crate::id("pragmatisch")];
        let idee = vorbild.as_ref().map(|v| v.idee.clone()).filter(|x| !x.is_empty()).unwrap_or_else(|| ideen[(zufall(&[crate::id("idee"), &id.to_string()]) * 3.0) as usize % 3].to_string());
        let tr = crate::trainerbank::Trainer {
            name: self.world.players[i].name.clone(), land, idee, fame: ((ovr - 66.0) / 6.0).round().clamp(1.0, 4.0) as u8,
            frei_ab: ab + f("danach.trainerschein_saisons") as u32 * crate::date::SEASON_DAYS,
            formation: vorbild.as_ref().map(|v| v.formation.clone()).unwrap_or_default(), ausweich: vorbild.map(|v| v.ausweich).unwrap_or_default(),
            spieler: id, ..Default::default()
        };
        self.world.trainer_pool.push(tr);
    }

    /// Former players of a save from before the career end (year 0, nothing planned): with a SoFIFA contract beyond the
    /// summer of `ende` (season index, as karriere_beenden sets it) he comes back to his SoFIFA club (free agent when that
    /// is not in the world), otherwise he gets that career end, his last club and what he does now.
    /// Players named in `immer` (stopped too early) come back in any case, at least for one season. Returns (player, SoFIFA row, back).
    pub fn ruhestand_nachtragen(&mut self, ende: u32, rows: &[crate::sofifa::Zeile], immer: &[String]) -> Vec<(usize, Option<usize>, bool)> {
        let zu = crate::sofifa::zuordnen(&self.world, rows, &crate::sofifa::fest(), true);
        let sommer = crate::date::START_YEAR + ende as i32;
        let alte: Vec<usize> = (0..self.world.players.len()).filter(|&i| { let p = &self.world.players[i]; p.team == -2 && p.profil.ende == 0 && !p.ausgeblendet() }).collect();
        let mut v = vec![];
        for i in alte {
            let r = zu.get(&i).copied();
            let bis = r.and_then(|r| vertrag_bis(&rows[r]));
            let muss = immer.iter().any(|n| n.trim().eq_ignore_ascii_case(&self.world.players[i].name));
            if muss || bis.is_some_and(|b| b > sommer) {
                let verein = r.map_or_else(|| self.letzter_verein(i), |r| rows[r].verein.clone());
                self.zurueckholen(i, &verein, bis.unwrap_or(0).max(sommer + 1), r.map(|r| &rows[r]));
                v.push((i, r, true));
                continue;
            }
            // last club: his career, else where SoFIFA has him
            let verein = Some(self.letzter_verein(i)).filter(|v| !v.is_empty()).or_else(|| r.and_then(|r| self.verein_finden(&rows[r].verein)).map(|c| self.world.clubs[c].name.clone())).unwrap_or_default();
            let t = self.world.clubs.iter().position(|c| c.name == verein).map_or(-1, |c| c as i32);
            let danach = danach_waehlen(self.world.players[i].id, self.world.players[i].ovr);
            let p = &mut self.world.players[i];
            p.profil.ende = ende;
            p.profil.ende_verein = verein;
            p.profil.danach = danach;
            if danach == TRAINER { self.trainer_werden(i, t, crate::game::abs_day(ende, 0)); }
            v.push((i, r, false));
        }
        if v.iter().any(|x| x.2) { self.world.update_values(); self.world.refresh_levels(); }
        v
    }
    /// The world's club of a SoFIFA club name: the same words, or one name's words in the other's when the extra words
    /// only qualify it ("FC", "1899", "de Vigo"), not when they name another club ("II", "New", "del Valle"); else the one
    /// club sharing a longer word.
    fn verein_finden(&self, name: &str) -> Option<usize> {
        let vt = crate::sofifa::teile(name);
        self.world.clubs.iter().position(|c| {
            let ct = crate::sofifa::teile(&c.name);
            crate::sofifa::gleicher_verein(&ct, &vt) && ct.iter().filter(|x| !vt.contains(x)).chain(vt.iter().filter(|x| !ct.contains(x)))
                .all(|x| (x.chars().count() <= 4 || x.chars().all(|c| c.is_ascii_digit())) && !["ii", "b", "u19", "u21", "u23", "new"].contains(&x.as_str())) // roh
        }).or_else(|| {
            // otherwise the one club sharing a longer word ("Lille OSC" / "LOSC Lille", "Aarhus Gymnastikforening" / "Aarhus GF")
            let v: Vec<usize> = (0..self.world.clubs.len()).filter(|&c| crate::sofifa::teile(&self.world.clubs[c].name).iter().any(|x| x.chars().count() >= 5 && vt.contains(x))).collect();
            (v.len() == 1).then(|| v[0])
        })
    }
    /// Back from retirement: club `verein` (when it is in the world, not ours and he was not sold from there), contract
    /// until summer `bis`, his SoFIFA wage.
    fn zurueckholen(&mut self, p: usize, verein: &str, bis: i32, r: Option<&crate::sofifa::Zeile>) {
        // never to our club, nor to one that already let him go: then to the buyer, else a free agent
        let t = self.verein_finden(verein).and_then(|c| match self.world.wechsel.iter().rev().find(|w| w.p == p && w.von == c as i32) {
            Some(w) => (w.nach >= 0).then_some(w.nach as usize),
            None => Some(c),
        }).filter(|&c| c != self.own);
        let (abs, season) = (self.abs(), self.world.season);
        let pl = &mut self.world.players[p];
        pl.team = t.map_or(-1, |t| t as i32);
        pl.contract_end = crate::sofifa::letzte_saison(bis, 6).max(season);
        if let Some(r) = r {
            if r.lohn > 0.0 { pl.wage = ((r.lohn * 52.0 / 1000.0).round() * 1000.0).max(1000.0); } // SoFIFA wages are per week
            pl.profil.sofifa = r.id;
        }
        pl.listed = false;
        pl.leihe = None;
        pl.joined = abs;
        if let Some(t) = t { self.world.clubs[t].squad.push(p); }
    }

    /// Seasons since he stopped (1 in the first season after it); None while he plays or when the year is unknown.
    pub fn saisons_weg(&self, p: usize) -> Option<u32> {
        let pl = &self.world.players[p];
        (pl.team == -2 && pl.profil.ende > 0).then(|| (self.world.season + 1).saturating_sub(pl.profil.ende))
    }
    /// "Retired 2027" (the calendar year the last season ended), or just "Retired" for an old save.
    pub fn ruhestand_kurz(&self, p: usize) -> String {
        let pl = &self.world.players[p];
        if pl.profil.ende == 0 { return crate::inhalt::t("ui.pages.karriereende").into(); }
        crate::tf!("ru.seit", crate::date::START_YEAR as u32 + pl.profil.ende)
    }
    /// His last club (kept, or the last career station of an old save).
    pub fn letzter_verein(&self, p: usize) -> String {
        let pl = &self.world.players[p];
        if !pl.profil.ende_verein.is_empty() { return pl.profil.ende_verein.clone(); }
        pl.profil.laufbahn.last().map(|x| x.1.clone()).unwrap_or_default()
    }
    /// What he does today: coach of a club, on our staff, licence or job hunt for a future coach, otherwise his plan.
    pub fn ruhestand_heute(&self, p: usize) -> String {
        let pl = &self.world.players[p];
        if let Some(c) = self.world.clubs.iter().position(|c| c.trainer.as_ref().is_some_and(|t| t.spieler == pl.id && pl.id != 0)) {
            return crate::tf!("ru.heute.trainer_bei", self.world.clubs[c].name.clone());
        }
        let wir = self.club().name.clone();
        if let Some(s) = self.stab.iter().find(|s| s.name == pl.name) { return crate::tf!("ru.heute.stab_bei", crate::personal::rollen_de_t()[s.rolle as usize % 5], wir); }
        if self.scouts.iter().any(|s| s.name == pl.name) { return crate::tf!("ru.heute.scout_bei", wir); }
        if pl.profil.danach == TRAINER {
            let frei = self.world.trainer_pool.iter().find(|t| t.spieler == pl.id && pl.id != 0).map(|t| t.frei_ab);
            return match frei { Some(ab) if ab > self.abs() => crate::inhalt::t("ru.heute.trainerschein").into(), Some(_) => crate::inhalt::t("ru.heute.sucht_job").into(), None => crate::inhalt::t("ru.danach.trainer").into() };
        }
        crate::inhalt::t(&format!("ru.danach.{}", SCHLUESSEL[pl.profil.danach.min(7) as usize])).into()
    }
    /// One line for the profile and the market: "Last club: X · Today: …".
    pub fn ruhestand_zeile(&self, p: usize) -> String {
        let v = self.letzter_verein(p);
        let heute = self.ruhestand_heute(p);
        if v.is_empty() { heute } else { crate::tf!("ru.zeile", v, heute) }
    }

    /// Former players who apply this month with a plan `arten` (fixed per month), our own former players first, then
    /// those whose last club played in our country; at most `bewerber.je_monat`.
    fn ehemalige_bewerber(&self, arten: &[u8], art_key: &str) -> Vec<usize> {
        let monat = crate::date::seit_start(self.abs()) / 30;
        let bis = f("bewerber.bis_saisons") as u32;
        let wir = self.club().name.clone();
        let land = self.world.leagues[self.league()].land.to_lowercase();
        let mut v: Vec<(f32, usize)> = vec![];
        for (i, pl) in self.world.players.iter().enumerate() {
            if pl.team != -2 || pl.profil.ende == 0 || !arten.contains(&pl.profil.danach) { continue; }
            if (self.world.season + 1).saturating_sub(pl.profil.ende) > bis { continue; }
            if self.stab.iter().any(|s| s.name == pl.name) || self.scouts.iter().any(|s| s.name == pl.name) { continue; }
            let eigener = pl.profil.laufbahn.iter().any(|x| x.1 == wir);
            let nah = !land.is_empty() && self.world.clubs.iter().any(|c| c.name == pl.profil.ende_verein && self.world.leagues[c.league].land.to_lowercase() == land);
            let z = zufall(&[crate::id("ehemalige"), art_key, &monat.to_string(), &pl.id.to_string()]);
            // own former players nearly always, others now and then
            let schwelle = if eigener { 0.8 } else if nah { 0.25 } else { 0.04 };
            if z < schwelle { v.push((if eigener { 2.0 } else if nah { 1.0 } else { 0.0 } + z, i)); }
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().take(f("bewerber.je_monat") as usize).map(|x| x.1).collect()
    }
    /// His ability as staff: base plus a part of his old strength, plus chance (fixed per player and role).
    fn ehemaliger_wert(&self, p: usize, k: &str) -> f32 {
        let pl = &self.world.players[p];
        (f("bewerber.grund") + (pl.ovr - 60.0).max(0.0) * f("bewerber.je_ovr") + zufall(&[crate::id("ehemaliger"), k, &pl.id.to_string()]) * f("bewerber.zufall")).clamp(20.0, 92.0).round()
    }
    /// Former players among the staff applicants: a keeper as goalkeeping coach, others as co-trainer or youth coach.
    pub fn ehemalige_stab(&self) -> Vec<crate::personal::Stab> {
        self.ehemalige_bewerber(&[CO_TRAINER, JUGENDTRAINER], crate::id("stab")).into_iter().map(|p| {
            let pl = &self.world.players[p];
            let (rolle, bereich) = if pl.profil.danach == JUGENDTRAINER { (4u8, 4u8) } else if pl.pos == crate::id("GK") { (0, 0) } else { (1, 4) };
            let fz = self.ehemaliger_wert(p, crate::id("stab"));
            crate::personal::Stab { rolle, name: pl.name.clone(), f: fz, bereich, gehalt: crate::personal::gehalt(rolle, fz), bis: 0, leben: Default::default() }
        }).collect()
    }
    /// Former players among the scout applicants; his speciality follows his position.
    pub fn ehemalige_scouts(&self) -> Vec<(String, crate::scouting::Person)> {
        self.ehemalige_bewerber(&[SCOUT], crate::id("scout")).into_iter().map(|p| {
            let pl = &self.world.players[p];
            let b = self.ehemaliger_wert(p, crate::id("scout"));
            let fs = [b, (b - 4.0).max(20.0), (b + 3.0).min(95.0), (b - 8.0).max(20.0)];
            let spezial = crate::world::part_of(&pl.pos).min(3) as u8;
            (pl.name.clone(), crate::scouting::Person { f: fs, spezial, typ: 2, gehalt: self.scout_gehalt(&fs), bis: 0, vertrauen: crate::regeln::f("scouting", "vertrauen.start"), auftrag_bis: 0, alter_max: 99, alter_min: 0, profil: None, pruefen: vec![], treffer: 0, fehler: 0, aufgabe: 0 })
        }).collect()
    }
    /// A former player among applicants or staff: the note shown after his name.
    pub fn ehemaliger_vermerk(&self, name: &str) -> Option<String> {
        let pl = self.world.players.iter().find(|p| p.team == -2 && p.profil.ende > 0 && p.name == name)?;
        let wir = self.club().name.clone();
        Some(crate::inhalt::t(if pl.profil.laufbahn.iter().any(|x| x.1 == wir) { "ru.vermerk.unser" } else { "ru.vermerk.ehemalig" }).into())
    }

    /// The comeback's price: signing-on fee and yearly wage.
    pub fn comeback_preis(&mut self, p: usize) -> (f64, f64) {
        let ovr = self.world.players[p].ovr;
        let gehalt = crate::world::round_money(self.forderung(p) * (1.0 + f("comeback.gehalt_aufschlag") as f64));
        let handgeld = (gehalt * f("comeback.handgeld_gehaelter") as f64).max(f("comeback.handgeld_min") as f64) * (1.0 + ((ovr - 70.0).max(0.0) * f("comeback.handgeld_je_ovr")) as f64);
        (crate::world::round_money(handgeld), gehalt)
    }
    /// Why no comeback is possible (None: we can ask him).
    pub fn comeback_grund(&self, p: usize) -> Option<String> {
        let pl = &self.world.players[p];
        let t = |k: &str| crate::inhalt::t(k).to_string();
        let Some(weg) = self.saisons_weg(p) else { return Some(t("ru.cb.nein.zu_lange")) };
        if pl.comebacks_erlaubt() == 0 { return Some(t("ru.cb.nein.schon")); }
        if weg > f("comeback.bis_saisons") as u32 { return Some(t("ru.cb.nein.zu_lange")); }
        if pl.age as f32 > f("comeback.alter_max") { return Some(t("ru.cb.nein.alter")); }
        if self.world.clubs.iter().any(|c| c.trainer.as_ref().is_some_and(|x| x.spieler == pl.id)) || self.stab.iter().any(|s| s.name == pl.name) || self.scouts.iter().any(|s| s.name == pl.name) { return Some(t("ru.cb.nein.job")); }
        if pl.profil.comeback_frage == self.world.season + 1 { return Some(t("ru.cb.nein.gefragt")); }
        None
    }
    /// How likely he says yes: our own former player more, older and longer out less, our reputation against his.
    pub fn comeback_chance(&self, p: usize) -> f32 {
        let pl = &self.world.players[p];
        let wir = self.club().name.clone();
        let eigener = pl.profil.laufbahn.iter().any(|x| x.1 == wir);
        let weg = self.saisons_weg(p).unwrap_or(1) as f32;
        let c = f("comeback.chance_grund") + if eigener { f("comeback.chance_eigener") } else { 0.0 } - (pl.age as f32 - 34.0).max(0.0) * f("comeback.chance_je_alter")
            - (weg - 1.0).max(0.0) * f("comeback.chance_je_saison") + (self.club().rep - self.player_rep(p)) * f("comeback.ruf_gewicht");
        c.clamp(f("comeback.chance_min"), f("comeback.chance_max"))
    }
    /// Ask him to come back: one answer a season. Yes: he signs until the end of the season (in the second half until
    /// the end of the next), with the fee paid at once, rusty (strength and base fitness down).
    pub fn comeback(&mut self, p: usize) -> Result<String, String> {
        if let Some(g) = self.comeback_grund(p) { return Err(g); }
        if let Some(g) = self.kaderregel_verstoss(self.own, p) { return Err(g); }
        let (handgeld, gehalt) = self.comeback_preis(p);
        if handgeld > self.transfer_budget { return Err(crate::tf!("ru.cb.nein.budget", crate::world::money(handgeld))); }
        let season = self.world.season;
        self.world.players[p].profil.comeback_frage = season + 1;
        let name = self.world.players[p].name.clone();
        if zufall(&[crate::id("comeback"), &self.world.players[p].id.to_string(), &season.to_string()]) >= self.comeback_chance(p) {
            return Err(crate::tf!("ru.cb.absage", name));
        }
        let weg = self.saisons_weg(p).unwrap_or(1) as f32;
        let abs = self.abs();
        let bis = season + if self.world.day >= crate::world::WINDOWS[1].1 { 1 } else { 0 };
        let pl = &mut self.world.players[p];
        pl.ovr = (pl.ovr - weg * f("comeback.verlust_je_saison")).max(40.0);
        pl.pot = pl.pot.max(pl.ovr);
        pl.team = self.own as i32;
        pl.youth = 0;
        pl.wage = gehalt;
        pl.contract_end = bis;
        pl.know = 1.0;
        pl.listed = false;
        pl.joined = abs;
        pl.morale = 75.0;
        pl.form = -1.0;
        pl.gf = f("comeback.grundfitness");
        pl.inj = 0;
        pl.susp = 0;
        pl.profil.comebacks = pl.profil.comebacks.saturating_add(1);
        self.world.clubs[self.own].squad.push(p);
        self.book(crate::inhalt::t("ru.cb.buchung"), -handgeld);
        self.transfer_budget -= handgeld;
        let wir = self.club().name.clone();
        self.msg(2, crate::inhalt::t("ui.game.transferabteilung"), &crate::tf!("ru.cb.titel", name.clone()), &crate::tf!("ru.cb.text", name.clone(), crate::world::money(handgeld), crate::world::money(gehalt), crate::date::START_YEAR as u32 + bis + 1), crate::game::Action::None);
        self.news(&crate::tf!("ru.cb.news_titel", name.clone(), wir), &crate::tf!("ru.cb.news_text", name.clone()));
        self.world.update_values();
        self.world.refresh_levels();
        Ok(crate::tf!("ru.cb.zusage", name))
    }
}

/// Year a SoFIFA contract ends ("2020 ~ 2029" → 2029; on loan the loan's end, his contract runs at least that long).
fn vertrag_bis(r: &crate::sofifa::Zeile) -> Option<i32> { r.vertrag.rsplit('~').next().and_then(|x| x.trim().parse().ok()).or(r.leihe_bis.map(|x| x.0)) }

/// The command line (`--ruhestand-nachtragen <save.json> [year]`, `--ruhestand-liste <save.json> <list.md> [year]`):
/// former players of an older save matched against SoFIFA: back with a contract beyond summer `year` (default 2027),
/// otherwise career end then. The list only writes the decisions as Markdown; applying keeps the save as
/// sicherungen/<name>.vor-ruhestand.json first. CalcioM must be closed (it would save its own state over it).
/// `immer`: names (comma separated) that come back in any case.
pub fn kommando(spielstand: &str, jahr: Option<&str>, liste: Option<&str>, immer: &str) -> Result<String, String> {
    let pfad = std::path::Path::new(spielstand);
    let mut c = crate::game::load(pfad)?;
    let jahr: u32 = jahr.unwrap_or("2027").parse().map_err(|_| format!("Kein Jahr: {}", jahr.unwrap_or_default()))?; // roh
    let ende = jahr.checked_sub(crate::date::START_YEAR as u32).filter(|&e| e >= 1 && e <= c.world.season + 1)
        .ok_or_else(|| format!("{jahr} geht nicht: Sommer {} bis {}", crate::date::START_YEAR + 1, crate::date::START_YEAR as u32 + c.world.season + 1))?; // roh
    let ordner = crate::sofifa::ordner();
    let (quelle, rows) = crate::sofifa::laden_aus(&ordner).ok_or_else(|| format!("Keine SoFIFA-Daten mit Vertragsende (volle deutsche CSV) in: {}", ordner.iter().map(|o| o.display().to_string()).collect::<Vec<_>>().join(", ")))?; // roh
    let immer: Vec<String> = immer.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
    let v = c.ruhestand_nachtragen(ende, &rows, &immer);
    if v.is_empty() { return Err("Nichts nachgetragen: kein Ehemaliger ohne Karriereende-Jahr.".into()); } // roh
    let zurueck = v.iter().filter(|x| x.2).count();
    let kopf = format!("{} Ehemalige ohne Karriereende-Jahr, SoFIFA: {quelle} ({} zugeordnet): {zurueck} zurück (Vertrag über {jahr} hinaus), {} Karriereende Sommer {jahr}.", v.len(), v.iter().filter(|x| x.1.is_some()).count(), v.len() - zurueck); // roh
    if let Some(l) = liste {
        let mut z = v.clone();
        z.sort_by(|a, b| b.2.cmp(&a.2).then(c.world.players[b.0].ovr.total_cmp(&c.world.players[a.0].ovr)));
        let mut md = format!("# Ehemalige ohne Karriereende-Jahr: {}\n\n{kopf}\n\n| Name | Alter | Stärke | Verein | SoFIFA-Vertrag | Entscheidung |\n|---|---|---|---|---|---|\n", c.club().name); // roh
        for (p, r, zu) in z {
            let pl = &c.world.players[p];
            let sv = r.map(|r| format!("{} ({})", rows[r].vertrag, rows[r].verein)).unwrap_or_else(|| "– (nicht gefunden)".into()); // roh
            let (verein, ent) = if zu {
                (if pl.team >= 0 { c.world.clubs[pl.team as usize].name.clone() } else { "vereinslos".into() }, format!("zurück{}, Vertrag bis {}", if immer.iter().any(|n| n.eq_ignore_ascii_case(&pl.name)) { " (zu früh aufgehört)" } else { "" }, crate::date::START_YEAR as u32 + pl.contract_end + 1)) // roh
            } else { (c.letzter_verein(p), format!("Karriereende {jahr}: {}", c.ruhestand_heute(p))) }; // roh
            md += &format!("| {} | {} | {:.0} | {verein} | {sv} | {ent} |\n", pl.name, pl.age, pl.ovr);
        }
        std::fs::write(l, md).map_err(|e| e.to_string())?;
        return Ok(format!("{kopf}\nListe: {l} (Spielstand unverändert)")); // roh
    }
    let ordner = pfad.parent().unwrap_or(std::path::Path::new(".")).join(crate::id("sicherungen"));
    std::fs::create_dir_all(&ordner).map_err(|e| e.to_string())?;
    let sicherung = ordner.join(pfad.with_extension(crate::id("vor-ruhestand.json")).file_name().unwrap_or_default());
    std::fs::copy(pfad, &sicherung).map_err(|e| e.to_string())?;
    let tmp = pfad.with_extension(crate::id("tmp"));
    std::fs::write(&tmp, serde_json::to_vec(&c).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, pfad).map_err(|e| e.to_string())?;
    Ok(format!("{kopf} Sicherung: {}", sicherung.display())) // roh
}

impl crate::world::Player {
    /// Comebacks he still allows (one per player).
    pub fn comebacks_erlaubt(&self) -> u8 { 1u8.saturating_sub(self.profil.comebacks) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn danach_verteilung_und_gute_werden_eher_trainer() {
        let n = 4000;
        let zaehlen = |ovr: f32| { let mut z = [0usize; 8]; for id in 0..n { z[danach_waehlen(id, ovr) as usize] += 1; } z };
        let schwach = zaehlen(65.0);
        let gut = zaehlen(86.0);
        assert_eq!(schwach[0], 0, "jeder bekommt eine Tätigkeit");
        assert!(schwach[PRIVAT as usize] > n as usize / 4, "viele hören einfach auf: {schwach:?}");
        assert!(gut[TRAINER as usize] * 2 > schwach[TRAINER as usize] * 3, "gute Spieler werden eher Trainer: {gut:?} / {schwach:?}");
        assert!(gut[EXPERTE as usize] > schwach[EXPERTE as usize], "und eher Experten");
    }

    #[test]
    fn stars_hoeren_spaet_auf() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let p = c.world.clubs[1].squad[0];
        let pl = &mut c.world.players[p];
        pl.pos = crate::id("AMF").into();
        pl.contract_end = 5;
        pl.inj = 0;
        // Fernandes: 32, now 33, strength 88, under contract
        pl.ovr = 88.0;
        for a in [33u8, 34] { assert_eq!(ende_chance(pl, a, 0), 0.0, "Star mit {a}"); }
        assert!(ende_chance(pl, 37, 0) < 0.05, "Star mit 37 spielt meist weiter");
        assert_eq!(ende_chance(pl, 41, 0), 1.0);
        // an ordinary player without a contract: the table as before
        pl.ovr = 66.0;
        pl.contract_end = 0;
        assert!((ende_chance(pl, 35, 0) - crate::world::retire_chance(35)).abs() < 1e-6);
        pl.inj = 90;
        assert!(ende_chance(pl, 35, 0) > crate::world::retire_chance(35), "lange verletzt hört eher auf");
    }

    fn id_mit(danach: u8, ovr: f32) -> u32 { (1_000_000..).find(|&i| danach_waehlen(i, ovr) == danach).unwrap() }

    #[test]
    fn alte_ehemalige_bekommen_jahr_und_taetigkeit() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.season = 1;
        let p = c.world.clubs[1].squad[0];
        let verein = c.world.clubs[1].name.clone();
        let pl = &mut c.world.players[p];
        // as an old save has him: out of the world's squads, no year, no plan
        pl.team = -2;
        pl.id = id_mit(TRAINER, 84.0);
        pl.ovr = 84.0;
        pl.age = 34;
        pl.profil.laufbahn.push((0, verein.clone(), 30, 5, 7.0));
        c.world.clubs[1].squad.retain(|&x| x != p);
        let pool = c.world.trainer_pool.len();
        // a second one still under contract at SoFIFA beyond 2027 comes back to his club
        let q = c.world.clubs[2].squad[0];
        c.world.clubs[2].squad.retain(|&x| x != q);
        c.world.players[q].team = -2;
        c.world.players[q].db = true;
        c.world.players[q].youth = 0;
        let r = crate::sofifa::Zeile { id: 9, name: c.world.players[q].name.clone(), alter: c.world.players[q].age, verein: c.world.clubs[2].name.clone(), vertrag: "2024 ~ 2029".into(), ..Default::default() };
        let mut v = c.ruhestand_nachtragen(1, &[r], &[]);
        v.sort_by_key(|x| x.2);
        assert_eq!(v, vec![(p, None, false), (q, Some(0), true)]);
        assert_eq!((c.world.players[q].team, c.world.players[q].contract_end, c.world.players[q].profil.ende), (2, 2, 0));
        assert!(c.world.clubs[2].squad.contains(&q));
        // one SoFIFA has at our club, one his club sold: never to us, to the buyer instead
        let (u, x) = (c.world.clubs[3].squad[0], c.world.clubs[3].squad[1]);
        for &k in &[u, x] { c.world.clubs[3].squad.retain(|&y| y != k); c.world.players[k].team = -2; c.world.players[k].db = true; c.world.players[k].youth = 0; }
        c.world.wechsel.push(crate::world::Wechsel { p: x, von: 2, nach: 4, abs: 0, fee: 1e6, art: 0, grund: 0 });
        let zeile = |k: usize, verein: String| crate::sofifa::Zeile { id: k as u32 + 100, name: c.world.players[k].name.clone(), alter: c.world.players[k].age, verein, vertrag: "2024 ~ 2029".into(), ..Default::default() };
        let rows = [zeile(u, c.world.clubs[c.own].name.clone()), zeile(x, c.world.clubs[2].name.clone())];
        c.ruhestand_nachtragen(1, &rows, &[]);
        assert_eq!((c.world.players[u].team, c.world.players[x].team), (-1, 4));
        assert!(!c.world.clubs[c.own].squad.contains(&u) && c.world.clubs[4].squad.contains(&x));
        let pl = &c.world.players[p];
        assert_eq!((pl.profil.ende, pl.profil.ende_verein.as_str(), pl.profil.danach), (1, verein.as_str(), TRAINER));
        assert!(c.ruhestand_kurz(p).contains("2027"));
        assert_eq!(c.world.trainer_pool.len(), pool + 1, "der künftige Trainer ist im Pool");
        assert_eq!(c.saisons_weg(p), Some(1));
        assert!(c.ruhestand_nachtragen(1, &[], &[]).is_empty(), "nur einmal");
    }

    #[test]
    fn ehemalige_bleiben_mit_jahr_verein_und_taetigkeit() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let p = c.world.clubs[1].squad[0];
        c.world.players[p].ovr = 84.0;
        c.world.players[p].id = id_mit(TRAINER, 84.0);
        c.world.players[p].apps = 20;
        let verein = c.world.clubs[1].name.clone();
        let saison = c.world.season;
        c.karriere_beenden(p);
        let pl = &c.world.players[p];
        assert_eq!(pl.team, -2);
        assert!(!c.world.clubs[1].squad.contains(&p));
        assert_eq!((pl.profil.ende, pl.profil.ende_verein.as_str(), pl.profil.danach), (saison + 1, verein.as_str(), TRAINER));
        assert_eq!(pl.profil.laufbahn.last().map(|x| x.1.clone()), Some(verein.clone()), "die letzte Saison steht in der Laufbahn");
        assert!(c.ruhestand_kurz(p).contains(&(crate::date::START_YEAR as u32 + saison + 1).to_string()));
        // a future coach: in the pool, first the licence, then free for a club
        let t = c.world.trainer_pool.iter().find(|t| t.spieler == pl.id).expect("im Trainerpool");
        assert!(t.frei_ab > c.abs() && t.fame >= 3);
        assert_eq!(c.ruhestand_heute(p), crate::inhalt::t("ru.heute.trainerschein"));
        let i = c.world.trainer_pool.iter().position(|t| t.spieler == c.world.players[p].id).unwrap();
        c.world.trainer_verpflichten(2, i, saison + 1);
        assert_eq!(c.ruhestand_heute(p), crate::tf!("ru.heute.trainer_bei", c.world.clubs[2].name.clone()));
        assert!(c.comeback_grund(p).is_some(), "wer Trainer ist, kommt nicht zurück");
    }

    #[test]
    fn eigene_ehemalige_bewerben_sich() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let wir = c.club().name.clone();
        let p = c.world.clubs[0].squad[1];
        c.world.players[p].id = id_mit(CO_TRAINER, 70.0);
        c.world.players[p].ovr = 70.0;
        c.world.players[p].pos = crate::id("CMF").into();
        c.world.players[p].profil.laufbahn.push((0, wir.clone(), 30, 2, 6.8));
        c.karriere_beenden(p);
        let name = c.world.players[p].name.clone();
        let mut gesehen = false;
        for monat in 0..6 { c.world.day = monat * 30; if c.stab_bewerber().iter().any(|s| s.name == name && s.rolle == 1) { gesehen = true; break; } }
        assert!(gesehen, "unser Ex-Spieler bewirbt sich als Co-Trainer");
        assert_eq!(c.ehemaliger_vermerk(&name).as_deref(), Some(crate::inhalt::t("ru.vermerk.unser")));
        let i = c.stab_bewerber().iter().position(|s| s.name == name).unwrap();
        let n = c.stab.len();
        let _ = c.stab_einstellen(i);
        if c.stab.len() > n { assert!(c.ruhestand_heute(p).contains(&wir)); assert!(!c.stab_bewerber().iter().any(|s| s.name == name), "nicht zweimal"); }
    }

    #[test]
    fn comeback_kostet_viel_und_nur_einmal_im_jahr_fragen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.transfer_budget = 1e10;
        c.world.season = 1;
        let mut ja = None;
        let mut gefragt = 0;
        for k in 0..12 {
            let club = 1 + k % 5;
            let Some(&p) = c.world.clubs[club].squad.get(2 + k / 5) else { continue };
            c.world.players[p].age = 33;
            c.world.players[p].ovr = 80.0;
            c.karriere_beenden(p);
            c.world.players[p].profil.danach = PRIVAT;
            // stopped last summer: the first season after it
            c.world.players[p].profil.ende = c.world.season;
            assert!(c.comeback_grund(p).is_none(), "{:?}", c.comeback_grund(p));
            let (handgeld, _) = c.comeback_preis(p);
            assert!(handgeld >= crate::regeln::f("ruhestand", "comeback.handgeld_min") as f64);
            let budget = c.transfer_budget;
            let ovr = c.world.players[p].ovr;
            gefragt += 1;
            match c.comeback(p) {
                Ok(_) => {
                    assert_eq!(c.world.players[p].team, 0);
                    assert!(c.world.clubs[0].squad.contains(&p));
                    assert!(c.world.players[p].ovr < ovr, "eingerostet");
                    assert!((budget - c.transfer_budget - handgeld).abs() < 1.0);
                    ja = Some(p);
                    break;
                }
                Err(_) => assert_eq!(c.comeback_grund(p).as_deref(), Some(crate::inhalt::t("ru.cb.nein.gefragt")), "nur einmal im Jahr fragen"),
            }
        }
        let p = ja.unwrap_or_else(|| panic!("in {gefragt} Anfragen kein Ja"));
        // retired again later: no second comeback
        c.karriere_beenden(p);
        c.world.players[p].profil.ende = c.world.season;
        assert_eq!(c.comeback_grund(p).as_deref(), Some(crate::inhalt::t("ru.cb.nein.schon")));
    }
}
