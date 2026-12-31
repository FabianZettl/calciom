//! Akademie-Konzept (konzepte/akademie.md, 23.11.2026): youth strength 1–10 for every club, the yearly Talenttag, graduates
//! of the AI clubs (real players first), mentors only for the young with the co-trainer's proposals, training guests with
//! the first team, the closing round for those turning 19, the academy factors of the development and the monthly report.
//! Numbers in assets/regeln/jugendakademie.toml.
use crate::game::*;
use crate::mensch::{cw, zufall, EGO, FUEHRUNG, PROF, TEMPERAMENT};
use crate::regeln::{f, wert};
use crate::world::*;

pub(crate) fn k(p: &str) -> f32 { f("jugendakademie", p) }
fn money_txt(v: f64) -> String { crate::world::money(v) }
pub(crate) fn reihe(p: &str) -> Vec<f32> { wert("jugendakademie", p).as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect()).unwrap_or_default() }
/// A normal draw from two keyed uniform draws (Box-Muller), so a year group stays the same on reload.
fn normal(schluessel: &str, m: f32, sd: f32) -> f32 {
    let u1 = zufall(&[schluessel, "n1"]).max(1e-6); // roh
    let u2 = zufall(&[schluessel, "n2"]); // roh
    m + sd * (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos()
}

/// The word for an estimated potential (Konzept 3.4).
pub fn stufe_wort(pot: f32) -> &'static str {
    let i = [88.0, 82.0, 76.0, 70.0].iter().position(|&g| pot >= g).unwrap_or(4);
    crate::inhalt::t(&format!("ui.jugend.stufe.{i}"))
}

/// The parts of a club's youth strength (all 1–10) and the value itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct Jugend { pub anlagen: f32, pub stab: f32, pub region: f32, pub tradition: f32, pub wert: f32, pub bekannt: Option<f32> }

/// One first and one last name of the pool, always the same for `salz`.
pub(crate) fn name_ziehen(namen: &(Vec<String>, Vec<String>), salz: &str) -> String {
    let (a, b) = namen;
    let vor = ["Luca", "Noah", "Jonas", "Leon", "Elias", "Finn", "Milan", "Emil", "Mats", "Malik", "Theo", "Arda", "Ben", "Paul", "Felix", "Jakob", "Lukas", "Max", "Julian", "Tim", "Niklas", "Moritz", "David", "Samuel", "Tom", "Jan", "Nils", "Leo", "Henri", "Mika"]; // roh
    let nach = ["Becker", "Kramer", "Hoffmann", "Keller", "Brandt", "Vogel", "Novak", "Lindner", "Arslan", "Roth", "Seidel", "Kuhn", "Schulz", "Wagner", "Bauer", "Richter", "Klein", "Wolf", "Neumann", "Schwarz", "Zimmermann", "Braun", "Krüger", "Hartmann", "Lange", "Werner", "Krause", "Lehmann", "Köhler", "Maier"]; // roh
    if a.is_empty() || b.is_empty() {
        format!("{} {}", vor[(zufall(&[salz, "v"]) * vor.len() as f32) as usize % vor.len()], nach[(zufall(&[salz, "n"]) * nach.len() as f32) as usize % nach.len()]) // roh
    } else {
        format!("{} {}", a[(zufall(&[salz, "v"]) * a.len() as f32) as usize % a.len()], b[(zufall(&[salz, "n"]) * b.len() as f32) as usize % b.len()]) // roh
    }
}

impl Career {
    /// Youth strength (Konzept 1.2): 0,35·Anlagen + 0,25·Stab + 0,20·Region + 0,20·Tradition; a club rated in trainingszentren.toml starts from that value.
    pub fn jugendstaerke(&self, club: usize) -> Jugend {
        let cl = &self.world.clubs[club];
        let rep = cl.rep;
        let lin = |p: &str| { let r = reihe(p); r[0] + r[1] * rep };
        let own = club == self.own;
        let anlagen = self.zentrum(club).1;
        let stab = if own { self.trainingsqualitaet() / 10.0 } else { lin("staerke.ki_stab") }.clamp(1.0, 10.0);
        let land = &self.world.leagues[cl.league].land;
        let region = wert("jugendakademie", "region").get(land.as_str()).and_then(|x| x.as_f64()).map(|x| x as f32).unwrap_or(k("staerke.region_standard"));
        let eigene = cl.squad.iter().filter(|&&p| self.world.eigen.get(&self.world.players[p].id) == Some(&cl.id)).count() as f32;
        let tradition = (lin("staerke.tradition_basis") + k("staerke.tradition_je_eigengewaechs") * eigene).clamp(1.0, 10.0);
        let formel = k("staerke.anlagen") * anlagen + k("staerke.stab") * stab + k("staerke.region") * region + k("staerke.tradition") * tradition;
        // levels built above the rating count in full
        let bekannt = self.world.zentrum_eintrag(club).map(|w| w.1.max(anlagen));
        let g = k("staerke.bekannt_gewicht");
        let wert = bekannt.map_or(formel, |b| g * b + (1.0 - g) * formel).clamp(1.0, 10.0);
        Jugend { anlagen, stab, region, tradition, wert, bekannt }
    }
    /// Which youth teams play a league at the level of our league: (U17, U19). An unknown tier has both.
    pub fn jugend_ligen(&self) -> (bool, bool) {
        let l = self.league();
        let (st, lv) = (self.world.stufe_von(l) as f32, self.world.leagues[l].level);
        (st <= k("liga.u17_stufe") || lv >= k("liga.u17_ab"), st <= k("liga.u19_stufe") || lv >= k("liga.u19_ab"))
    }
    /// No youth league this season: all youngsters are one group of amateur trainees.
    pub fn amateurjugend(&self) -> bool { self.youth[1].rows.len() < 2 }
    /// New young players fit their club (Kai 23.12.: the academy of a sixth-tier club was far better than its first team):
    /// how far the averages go down so that a new player of `alter` starts `verein.abstand` below the first team on average.
    /// 0 where they start lower anyway, so big clubs keep their numbers.
    pub(crate) fn jugend_abzug(&self, club: usize, alter: f32, mittel: f32) -> f32 {
        let lv = self.world.clubs[club].level;
        // a squad still empty says nothing about the club
        if lv < k("verein.unten") { return 0.0; }
        ((lv - k("verein.abstand") - (17.5 - alter).max(0.0) * k("verein.je_jahr")).max(k("verein.unten")) - mittel).min(0.0)
    }
    /// The youth reputation in stars 1–5.
    pub fn jugend_ruf(&self) -> u8 { ((self.jugendstaerke(self.own).wert / 2.0).round() as u8).clamp(1, 5) }

    /// A new player of a club built from the template of the position (talent day, graduates).
    pub(crate) fn nachwuchs_anlegen(&mut self, club: usize, name: String, pos: &str, alter: u8, ovr: f32, pot: f32, nat: u16, youth: u8) -> usize {
        let id = self.world.new_id();
        let (attrs, pp) = self.world.werte_erzeugen(id, pos, ovr);
        let mut p = self.world.players[0].clone();
        p.id = id;
        p.attrs = attrs; p.pp = pp; p.db = false; p.skills = 0; p.style = 0; p.name = name; p.pos = pos.into(); p.age = alter; p.ovr = ovr; p.pot = pot.max(ovr + 1.0); p.talent = 1.0;
        p.nat = nat; p.team = club as i32; p.youth = youth; p.no = 0; p.know = if club == self.own { 1.0 } else { 0.1 };
        p.inj = 0; p.inj_name.clear(); p.susp = 0; p.form = 0.0; p.fit = 100.0; p.morale = 60.0; p.last.clear(); p.listed = false; p.program = 0;
        p.apps = 0; p.goals = 0; p.assists = 0; p.rsum = 0.0; p.rn = 0; p.yellow = 0; p.leihe = None; p.ps = Default::default(); p.ent = Default::default(); p.profil = crate::world::Profil { koerper: crate::world::koerper_erzeugen(p.id, pos), ..Default::default() };
        p.unhappy_days = 0; p.benched = 0; p.promise = 0; p.joined = 0; p.talk_day = 0; p.value = 0.0;
        p.contract_end = self.world.season + if youth > 0 { k("jahrgang.jahre") as u32 } else { 3 };
        p.wage = fair_wage(&p, self.world.lohnniveau(club));
        if youth > 0 { p.wage = p.wage.min(k("jahrgang.gehalt") as f64); }
        p.persona = (zufall(&["persona", &p.id.to_string()]) * 5.0) as u8 % 5; // roh
        let i = self.world.players.len();
        if youth == 0 && self.abs() > crate::date::KARRIERE_START { self.world.eingespielt.ab.insert(p.id, self.abs()); }
        self.world.players.push(p);
        self.world.clubs[club].squad.push(i);
        i
    }
    /// The country of a new young player of a club (Fabian 24.11.: a small club almost only home-grown, a big one now and
    /// then someone from abroad): home, or by a chance growing with the reputation a country weighted by how often it plays in
    /// the club's league (only countries with enough real names).
    pub(crate) fn jugend_nat(&self, club: usize, schluessel: &str) -> u16 {
        let l = self.world.clubs[club].league;
        let heim = self.world.land_nat(l);
        let rep = (self.world.clubs[club].rep / 100.0).clamp(0.0, 1.0);
        let h = reihe("herkunft.ausland");
        if zufall(&[schluessel, crate::id("herkunft")]) >= h[0] + h[1] * rep * rep { return heim; }
        let mut alle: std::collections::HashMap<u16, usize> = Default::default();
        for p in &self.world.players { *alle.entry(p.nat).or_default() += 1; }
        let mut liga: std::collections::BTreeMap<u16, usize> = Default::default();
        for &t in &self.world.leagues[l].teams { for &p in &self.world.clubs[t].squad { let n = self.world.players[p].nat; if n > 0 && n != heim && alle[&n] >= k("herkunft.namen_mindestens") as usize { *liga.entry(n).or_default() += 1; } } }
        let summe: usize = liga.values().sum();
        if summe == 0 { return heim; }
        let mut x = zufall(&[schluessel, crate::id("land")]) * summe as f32;
        liga.iter().find(|(_, &z)| { x -= z as f32; x < 0.0 }).map_or(heim, |(&n, _)| n)
    }
    /// First and last names to combine (Fabian 23.11.: realistic, a large pool): every player of the nationality, with too
    /// few of them also those of the countries with similar names, else every player of the own league's clubs. Duplicates
    /// removed. Kept for the day: invented players only carry names that are in it already.
    pub(crate) fn namen_von(&self, nat: u16) -> std::rc::Rc<(Vec<String>, Vec<String>)> {
        type Topf = std::collections::HashMap<u16, std::rc::Rc<(Vec<String>, Vec<String>)>>;
        thread_local! { static T: std::cell::RefCell<((usize, u32), Topf)> = Default::default(); }
        let stand = (self.world.players.as_ptr() as usize, self.abs());
        T.with(|t| {
            let mut t = t.borrow_mut();
            if t.0 != stand { *t = (stand, Default::default()); }
            t.1.entry(nat).or_insert_with(|| std::rc::Rc::new(self.namen_aus(nat, |p| crate::spielername::vor_nach(&p.name, p.nat)))).clone()
        })
    }
    /// The same with another way to part a name.
    pub(crate) fn namen_aus(&self, nat: u16, teile: fn(&crate::world::Player) -> Option<(String, String)>) -> (Vec<String>, Vec<String>) {
        let teilen = |it: &mut dyn Iterator<Item = &crate::world::Player>| -> (Vec<String>, Vec<String>) {
            let (mut a, mut b): (Vec<String>, Vec<String>) = (vec![], vec![]);
            for p in it {
                let Some((v, n)) = teile(p) else { continue };
                if v.chars().count() > 2 && n.chars().count() > 2 && !v.ends_with('.') { a.push(v); b.push(n); }
            }
            a.sort(); a.dedup(); b.sort(); b.dedup();
            (a, b)
        };
        let mut laender = vec![nat];
        let mut v = teilen(&mut self.world.players.iter().filter(|p| nat > 0 && p.nat == nat));
        let genug = |v: &(Vec<String>, Vec<String>), n: usize| v.0.len() >= n && v.1.len() >= n;
        for g in crate::regeln::wert("jugendakademie", "herkunft.aehnliche_namen").as_array().into_iter().flatten() {
            if genug(&v, 25) { break; }
            let g: Vec<u16> = g.as_array().into_iter().flatten().filter_map(|x| x.as_i64()).map(|x| x as u16).collect();
            if !g.contains(&nat) { continue; }
            laender.extend(g);
            v = teilen(&mut self.world.players.iter().filter(|p| laender.contains(&p.nat)));
        }
        // a few fitting names are better than many of another country
        if genug(&v, 5) { return v; }
        let liga: std::collections::HashSet<usize> = self.world.leagues[self.league()].teams.iter().copied().collect();
        teilen(&mut self.world.players.iter().filter(|p| p.team >= 0 && liga.contains(&(p.team as usize))))
    }
    /// A name nobody in the world has yet (up to 40 tries with a fresh draw), remembered so it does not come again.
    pub(crate) fn name_aus(&self, namen: &(Vec<String>, Vec<String>), schluessel: &str) -> String {
        thread_local! { static VERGEBEN: std::cell::RefCell<(usize, std::collections::HashSet<String>)> = Default::default(); }
        VERGEBEN.with(|v| {
            let mut v = v.borrow_mut();
            // only the players added since the last look (a new career starts from scratch)
            let n = self.world.players.len();
            if v.0 > n { *v = Default::default(); }
            let neu: Vec<String> = self.world.players[v.0..].iter().map(|p| p.name.clone()).collect();
            v.1.extend(neu);
            v.0 = n;
            let mut name = String::new();
            for k in 0..40 {
                let salz = format!("{schluessel}:{k}");
                name = name_ziehen(namen, &salz);
                if !v.1.contains(&name) { break; }
            }
            v.1.insert(name.clone());
            name
        })
    }

    /// How many goalkeepers the youth team `gruppe` (17, 19) lacks: two each, one for the small group of amateur trainees.
    pub(crate) fn tor_fehlt(&self, gruppe: u8) -> usize {
        let amateure = !self.jugend_ligen().1;
        let da = self.world.clubs[self.own].squad.iter().map(|&p| &self.world.players[p]).filter(|p| p.pos == crate::id("GK") && (p.youth == gruppe || amateure && p.youth > 0)).count();
        (k(if amateure { "amateure.torhueter" } else { "jahrgang.torhueter_je_team" }) as usize).saturating_sub(da)
    }
    /// Saves from before 25.12.: the missing goalkeepers of the youth teams join once, a message says so.
    pub fn jugend_tor_nachtragen(&mut self) {
        if self.jugend_tor || self.fired { return; }
        self.jugend_tor = true;
        let js = self.jugendstaerke(self.own).wert;
        let (gw, pt) = (reihe("jahrgang.gw"), reihe("jahrgang.pot"));
        let ab = self.jugend_abzug(self.own, 15.5, gw[0] + gw[1] * js);
        let amateure = !self.jugend_ligen().1;
        let mut neu = vec![];
        for g in [17u8, 19] {
            // an empty group is no team (with a second team the older ones play there)
            if self.youth_squad(g).is_empty() { continue; }
            for i in 0..self.tor_fehlt(g) {
                let sk = format!("jugendtor:{}:{}:{g}:{i}", self.club().id, self.world.season); // roh
                let alter = if g == 17 { 16 } else { 17 };
                let ovr = (normal(&format!("{sk}:gw"), gw[0] + gw[1] * js, gw[2]) + (alter as f32 - 15.5) * 3.0).clamp(gw[3], gw[4] + 6.0) + ab;
                let pot = (normal(&format!("{sk}:pot"), pt[0] + pt[1] * js, pt[2]).clamp(pt[3], pt[4]) + ab).max(ovr + 2.0);
                let nat = self.jugend_nat(self.own, &sk);
                let name = self.name_aus(&self.namen_von(nat), &sk);
                let p = self.nachwuchs_anlegen(self.own, name, crate::id("GK"), alter, ovr, pot, nat, g);
                let abs = self.abs();
                let pl = &mut self.world.players[p];
                pl.joined = abs;
                if amateure { pl.wage = 0.0; }
                neu.push(format!("{} ({})", pl.name, pl.age));
                self.world.eigen.insert(self.world.players[p].id, self.club().id);
            }
        }
        if !neu.is_empty() { self.msg(1, crate::inhalt::t("meldung.absender.jugendleiter"), crate::inhalt::t("ui.jugend.torhueter.titel"), &crate::tf!("ui.jugend.torhueter.text", neu.join(", ")), Action::None); }
    }

    /// The Talenttag (Konzept 3.1): the new U17 year group in July, size and quality from the youth strength, now and then a
    /// jewel; one message with every card, a jewel gets its own from the academy head.
    pub fn talenttag(&mut self) -> Vec<usize> {
        let js = self.jugendstaerke(self.own).wert;
        let stufe = self.wi.stufen[3].max(1) as f32;
        let s = format!("talenttag:{}:{}", self.club().id, self.world.season);
        let zr = reihe("jahrgang.zufall");
        let mut n = (k("jahrgang.groesse_basis") + stufe + zr[0] + (zufall(&[&s, "groesse"]) * (zr[1] - zr[0] + 1.0)).floor()).max(0.0) as usize; // roh
        let u17 = self.world.clubs[self.own].squad.iter().filter(|&&p| self.world.players[p].youth == 17).count();
        n = n.min(self.akademie_plaetze().0.saturating_sub(u17));
        // by the league of the new season: the leagues are drawn after this day
        let amateure = !self.jugend_ligen().1;
        if amateure { n = n.min(k("amateure.jahrgang") as usize); }
        if n == 0 { return vec![]; }
        let (gw, pt, jp, juwel) = (reihe("jahrgang.gw"), reihe("jahrgang.pot"), reihe("jahrgang.juwel_pot"), reihe("jahrgang.juwel"));
        let ab = self.jugend_abzug(self.own, 15.5, gw[0] + gw[1] * js);
        let tw = reihe("jahrgang.torhueter");
        let torhueter = (tw[0] + (zufall(&[&s, "tw"]) * (tw[1] - tw[0] + 1.0)).floor()) as usize; // roh
        let torhueter = torhueter.max(self.tor_fehlt(17));
        let felder = [[crate::id("CB"), crate::id("LB"), crate::id("RB"), crate::id("CB")], [crate::id("DMF"), crate::id("CMF"), crate::id("AMF"), crate::id("CMF")], [crate::id("CF"), crate::id("LWF"), crate::id("RWF"), crate::id("SS")]];
        let mut neu = vec![];
        let mut zeilen = vec![];
        let mut juwelen = vec![];
        for i in 0..n {
            let sk = format!("{s}:{i}");
            let alter = if zufall(&[&sk, "alter"]) < k("jahrgang.alter_15_anteil") { 15 } else { 16 }; // roh
            let pos = if i < torhueter { "GK".to_string() } else { let g = felder[(zufall(&[&sk, "teil"]) * 3.0) as usize % 3]; g[(zufall(&[&sk, "pos"]) * 4.0) as usize % 4].to_string() }; // roh
            let mut ovr = normal(&format!("{sk}:gw"), gw[0] + gw[1] * js, gw[2]).clamp(gw[3], gw[4]) + ab;
            let ist_juwel = zufall(&[&sk, "juwel"]) < juwel[0] + juwel[1] * js; // roh
            // the rare jewel stays one, only less high at a small club
            let mut pot = if ist_juwel { normal(&format!("{sk}:jp"), jp[0], jp[1]).min(jp[2]) + ab / 2.0 } else { normal(&format!("{sk}:pot"), pt[0] + pt[1] * js, pt[2]).clamp(pt[3], pt[4]) + ab };
            let mz = zufall(&[&sk, "merkmal"]); // roh
            let merkmal = if mz < k("jahrgang.spaetzuender") { Some("spaetzuender") } else if mz < k("jahrgang.spaetzuender") + k("jahrgang.fruehentwickler") { Some("fruehentwickler") } else { None }; // roh
            if merkmal == Some("fruehentwickler") { ovr += 3.0; pot -= 2.0; } // roh
            if merkmal == Some("spaetzuender") { ovr -= 2.0; } // roh
            let nat = self.jugend_nat(self.own, &sk);
            let name = self.name_aus(&self.namen_von(nat), &sk);
            let p = self.nachwuchs_anlegen(self.own, name, &pos, alter, ovr, pot.max(ovr + 2.0), nat, 17);
            if amateure { let abs = self.abs(); let pl = &mut self.world.players[p]; pl.wage = 0.0; pl.joined = abs; } // no contract (abwerbung.rs)
            if let Some(m) = merkmal { self.world.players[p].ent.merkmale.push(m.into()); }
            self.world.eigen.insert(self.world.players[p].id, self.club().id);
            let pl = &self.world.players[p];
            let ((pa, pb), (za, zb)) = (self.pot_range(p), self.anzeige_pot_range(p));
            zeilen.push(format!("{}{}, {}, {} – {} ({za:.0}–{zb:.0}){}", if ist_juwel { crate::inhalt::t("ui.jugend.juwel.kurz") } else { "" }, pl.name, pl.age, crate::world::pos_de(&pl.pos), stufe_wort((pa + pb) / 2.0), merkmal.map(|m| format!(" ({})", crate::inhalt::t(&format!("ui.jugend.merkmal.{m}")))).unwrap_or_default())); // roh
            if ist_juwel { juwelen.push(p); }
            neu.push(p);
        }
        let leiter = crate::inhalt::t("meldung.absender.jugendleiter");
        let text = format!("{}\n\n{}", crate::tf!(if amateure { "ui.jugend.amateure.talenttag" } else { "ui.jugend.talenttag.text" }, n, format!("{js:.1}")), zeilen.join(crate::id("\n")));
        self.msg(1, leiter, crate::inhalt::t("ui.jugend.talenttag.titel"), &text, Action::None);
        // the range of the text on the tiles too: the lower ends, then the upper ends (postkarten.rs)
        let karte: Vec<(usize, (f32, f32))> = neu.iter().take(6).map(|&p| (p, self.anzeige_pot_range(p))).collect();
        self.meldung_karte(crate::pages::Art::Talent, crate::id("talente"), karte.iter().map(|x| (x.0, x.1.0)).collect());
        if let Some(m) = self.inbox.first_mut() { m.werte.extend(karte.iter().map(|x| x.1.1)); }
        for p in juwelen {
            let pl = &self.world.players[p];
            let (n, pos) = (pl.name.clone(), crate::world::pos_de(&pl.pos).to_string());
            self.msg(1, leiter, &crate::tf!("ui.jugend.juwel.titel", n), &crate::tf!("ui.jugend.juwel.text", n, pos), Action::None);
            self.meldung_art(crate::pages::Art::Talent, vec![p]);
        }
        neu
    }

    /// Graduates of the AI clubs once a year (Konzept 6.3): number and quality from the youth strength; first the club's own
    /// real young players, then unattached young players of its country, only the rest is generated. Each is marked home-grown.
    /// Youngsters our coach left at a former club come before all of them.
    pub fn absolventen_jahr(&mut self) {
        let alter_bis = k("absolventen.alter_bis") as u8;
        let (gw, pt, lb) = (reihe("absolventen.gw"), reihe("absolventen.pot"), reihe("absolventen.liga_bonus"));
        let mut frei: std::collections::HashMap<u16, Vec<usize>> = Default::default();
        for (i, p) in self.world.players.iter().enumerate() { if p.team == -1 && p.age <= alter_bis { frei.entry(p.nat).or_default().push(i); } }
        let season = self.world.season;
        for c in 0..self.world.clubs.len() {
            if c == self.own || self.world.clubs[c].squad.is_empty() { continue; }
            let js = self.jugendstaerke(c).wert;
            let cid = self.world.clubs[c].id;
            let s = format!("absolventen:{cid}:{season}");
            let mut n = (zufall(&[&s, "n"]) + js / k("absolventen.anzahl_teiler")).round() as usize; // roh
            // left behind by our coach: whoever finishes the youth is a graduate, the best
            // first and even in a full squad (a great talent is not sent away), the others look for a club
            let jung: Vec<usize> = self.world.clubs[c].squad.iter().copied().filter(|&p| self.world.players[p].youth > 0).collect();
            for &p in &jung { let pl = &mut self.world.players[p]; if pl.age >= 17 { pl.youth = 19; } }
            let mut fertig: Vec<usize> = jung.into_iter().filter(|&p| self.world.players[p].age >= k("hochziehen.abschluss_alter") as u8).collect();
            fertig.sort_by(|&a, &b| { let w = |p: usize| self.world.players[p].ovr + self.world.players[p].pot; w(b).total_cmp(&w(a)) });
            for p in fertig {
                if n == 0 { self.release(p); continue; }
                n -= 1;
                let (lv, abs) = (self.world.leagues[self.world.clubs[c].league].level, self.abs());
                let pl = &mut self.world.players[p];
                pl.youth = 0; pl.contract_end = season + 3; pl.wage = fair_wage(pl, lv);
                self.world.eingespielt.ab.insert(pl.id, abs);
                self.world.eigen.insert(self.world.players[p].id, cid);
            }
            n = n.min((k("absolventen.kader_hoechstens") as usize).saturating_sub(self.world.profis(c)));
            // the club's own real young players come up first
            let eigene: Vec<usize> = self.world.clubs[c].squad.iter().copied().filter(|&p| { let pl = &self.world.players[p]; pl.db && pl.youth == 0 && pl.age <= alter_bis && !self.world.eigen.contains_key(&pl.id) }).take(n).collect();
            for &p in &eigene { self.world.eigen.insert(self.world.players[p].id, cid); }
            let mut rest = n.saturating_sub(eigene.len());
            let l = self.world.clubs[c].league;
            let nat = self.world.land_nat(l);
            let luft = self.world.clubs[c].level - k("absolventen.pot_unter");
            while rest > 0 {
                // only who can grow near the club's level (Bayern took a striker of 54, potential 58, from the third league)
                let Some(p) = frei.get_mut(&nat).and_then(|v| v.iter().rposition(|&q| self.world.players[q].team == -1 && self.world.players[q].pot >= luft).map(|i| v.remove(i))) else { break };
                let lv = self.world.lohnniveau(c);
                let pl = &mut self.world.players[p];
                pl.team = c as i32; pl.contract_end = season + 3; pl.wage = fair_wage(pl, lv);
                self.world.clubs[c].squad.push(p);
                self.world.eigen.insert(self.world.players[p].id, cid);
                rest -= 1;
            }
            if rest == 0 { continue; }
            let bonus = match self.world.leagues[l].stufe { 1 => lb[0], 2 => lb[1], _ => 0.0 };
            let ab = self.jugend_abzug(c, 17.5, gw[0] + gw[1] * js + bonus);
            for i in 0..rest {
                let sk = format!("{s}:{i}");
                let nat = self.jugend_nat(c, &sk);
                let nm = self.namen_von(nat);
                let ovr = normal(&format!("{sk}:gw"), gw[0] + gw[1] * js + bonus, gw[2]).clamp(38.0, 75.0) + ab;
                let pot = normal(&format!("{sk}:pot"), pt[0] + pt[1] * js + ab, pt[2]).clamp(ovr + 2.0, 92.0);
                let pos = ["GK", "CB", "CB", "LB", "RB", "DMF", "CMF", "AMF", "LWF", "RWF", "CF"][(zufall(&[&sk, "pos"]) * 11.0) as usize % 11]; // roh
                let alter = 17 + (zufall(&[&sk, "alter"]) * 2.0) as u8 % 2; // roh
                let name = self.name_aus(&nm, &sk);
                let p = self.nachwuchs_anlegen(c, name, pos, alter, ovr, pot, nat, 0);
                self.world.eigen.insert(self.world.players[p].id, cid);
            }
        }
    }

    // ------------------------------------------------------------ scouting tournament (Konzept 3.2)
    /// Once a season the club holds a scouting tournament: 4–10 youngsters of the region show themselves, 0–2 of them really
    /// good; the best three can be taken into the U17 straight away, the others stay unattached (the pool).
    pub fn sichtungsturnier(&mut self) -> Result<String, String> {
        let season = self.world.season;
        if self.sichtung_saison == season + 1 { return Err(crate::inhalt::t("ui.jugend.sichtung.schon").into()); }
        let stufe = self.wi.stufen[3].max(1) as f32;
        let kosten = (k("sichtung.kosten_basis") + k("sichtung.kosten_je_stufe") * stufe) as f64;
        if self.club().balance < kosten { return Err(crate::inhalt::t("ui.jugend.sichtung.geld").into()); }
        self.sichtung_saison = season + 1;
        self.book(crate::inhalt::t("ui.jugend.sichtung.titel"), -kosten);
        let js = self.jugendstaerke(self.own).wert;
        let s = format!("sichtung:{}:{season}", self.club().id);
        let n = 4 + (zufall(&[&s, "n"]) * 7.0) as usize; // roh
        let nat = self.world.land_nat(self.league());
        let namen = self.namen_von(nat);
        let ab = self.jugend_abzug(self.own, 15.5, k("sichtung.gw") + 1.2 * js);
        let mut talente = vec![];
        for i in 0..n {
            let sk = format!("{s}:{i}");
            let gut = zufall(&[&sk, "gut"]) < k("sichtung.gut_chance"); // roh
            let ovr = normal(&format!("{sk}:gw"), k("sichtung.gw") + 1.2 * js + if gut { 6.0 } else { 0.0 }, 5.0).clamp(35.0, 64.0) + ab;
            let pot = normal(&format!("{sk}:pot"), k("sichtung.pot") + 2.0 * js + if gut { 12.0 } else { 0.0 } + ab, 7.0).clamp(ovr + 2.0, 92.0);
            let pos = ["GK", "CB", "LB", "RB", "DMF", "CMF", "AMF", "LWF", "RWF", "CF"][(zufall(&[&sk, "pos"]) * 10.0) as usize % 10]; // roh
            let alter = 15 + (zufall(&[&sk, "alter"]) * 2.0) as u8 % 2; // roh
            let name = self.name_aus(&namen, &sk);
            let p = self.nachwuchs_anlegen(self.own, name, pos, alter, ovr, pot, nat, 17);
            self.release(p);
            self.world.players[p].know = 0.6;
            talente.push(p);
        }
        talente.sort_by(|a, b| self.world.players[*b].pot.partial_cmp(&self.world.players[*a].pot).unwrap());
        let zeilen: Vec<String> = talente.iter().map(|&p| { let pl = &self.world.players[p]; let ((pa, pb), (za, zb)) = (self.pot_range(p), self.anzeige_pot_range(p)); format!("{}, {}, {} – {} ({za:.0}–{zb:.0})", pl.name, pl.age, crate::world::pos_de(&pl.pos), stufe_wort((pa + pb) / 2.0)) }).collect();
        let mut opts: Vec<(String, String)> = talente.iter().take(3).map(|&p| (format!("{p}"), crate::tf!(if self.amateurjugend() { "ui.jugend.amateure.nehmen" } else { "ui.jugend.sichtung.nehmen" }, self.world.players[p].name.clone()))).collect();
        // Konzept 3.2: a trial first — a few days with us, then the estimate is much sharper
        opts.extend(talente.iter().take(3).map(|&p| (format!("probe:{p}"), crate::tf!("ui.jugend.probe.knopf", self.world.players[p].name.clone()))));
        opts.push((crate::id("keinen").into(), crate::inhalt::t("ui.jugend.sichtung.keinen").into()));
        let text = format!("{}\n\n{}", crate::tf!(if self.amateurjugend() { "ui.jugend.amateure.sichtung" } else { "ui.jugend.sichtung.text" }, n, money_txt(kosten)), zeilen.join(crate::id("\n")));
        self.msg(1, crate::inhalt::t("meldung.absender.jugendleiter"), crate::inhalt::t("ui.jugend.sichtung.titel"), &text, Action::Wahl { art: crate::id("sichtung").into(), bezug: talente.iter().take(3).copied().collect(), optionen: opts });
        Ok(crate::tf!("ui.jugend.sichtung.ok", n))
    }
    pub fn sichtung_antwort(&mut self, key: &str) -> String {
        if let Some(p) = key.strip_prefix(crate::id("probe:")).and_then(|x| x.parse::<usize>().ok()) { return self.probetraining(p).unwrap_or_else(|e| e); }
        let Ok(p) = key.parse::<usize>() else { return crate::inhalt::t("ui.akademie.notiert").into() };
        if p >= self.world.players.len() || self.world.players[p].team != -1 { return crate::inhalt::t("ui.jugend.sichtung.weg").into(); }
        let (amateure, abs) = (self.amateurjugend(), self.abs());
        let lv = self.world.lohnniveau(self.own);
        let pl = &mut self.world.players[p];
        pl.team = self.own as i32; pl.youth = 17; pl.know = 1.0; pl.contract_end = self.world.season + k("jahrgang.jahre") as u32; pl.wage = if amateure { 0.0 } else { fair_wage(pl, lv).min(k("jahrgang.gehalt") as f64) }; pl.joined = abs;
        self.world.clubs[self.own].squad.push(p);
        self.world.eigen.insert(self.world.players[p].id, self.club().id);
        crate::tf!(if self.amateurjugend() { "ui.jugend.amateure.aufgenommen" } else { "ui.jugend.sichtung.aufgenommen" }, self.world.players[p].name.clone())
    }

    // ------------------------------------------------------------ trial training (Konzept 3.2)
    /// Invites a talent for a trial of a few days (cost, at most 3 at once); its end sharpens the estimate.
    pub fn probetraining(&mut self, p: usize) -> Result<String, String> {
        if p >= self.world.players.len() || self.world.players[p].team != -1 { return Err(crate::inhalt::t("ui.jugend.sichtung.weg").into()); }
        if self.probetrainings.len() >= k("probe.hoechstens") as usize { return Err(crate::inhalt::t("ui.jugend.probe.voll").into()); }
        if self.probetrainings.iter().any(|x| x.0 == p) { return Err(crate::inhalt::t("ui.jugend.probe.schon").into()); }
        let kosten = k("probe.kosten") as f64;
        self.book(crate::inhalt::t("ui.jugend.probe.buchung"), -kosten);
        let bis = self.abs() + k("probe.tage") as u32;
        self.probetrainings.push((p, bis));
        Ok(crate::tf!("ui.jugend.probe.ok", self.world.players[p].name.clone(), k("probe.tage")))
    }
    /// Daily: finished trials report back — knowledge +30, family warmer when it went well, and the choice to take him.
    pub fn probetraining_tag(&mut self) {
        let abs = self.abs();
        let (fertig, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.probetrainings).into_iter().partition(|x| x.1 <= abs);
        self.probetrainings = rest;
        for (p, _) in fertig {
            if self.world.players[p].team != -1 { continue; }
            let k2 = (self.world.players[p].know + k("probe.wissen") / 100.0).min(0.97);
            self.world.players[p].know = k2;
            let ((pa, pb), (za, zb)) = (self.pot_range(p), self.anzeige_pot_range(p));
            let gut = (pa + pb) / 2.0 >= k("probe.gut_ab");
            let n = self.world.players[p].name.clone();
            let text = crate::tf!(if gut { "ui.jugend.probe.gut" } else { "ui.jugend.probe.mittel" }, n.clone(), za, zb, stufe_wort((pa + pb) / 2.0));
            let opts = vec![(format!("{p}"), crate::tf!(if self.amateurjugend() { "ui.jugend.amateure.nehmen" } else { "ui.jugend.sichtung.nehmen" }, n.clone())), (crate::id("keinen").into(), crate::inhalt::t("ui.jugend.probe.nein").into())];
            self.msg(1, crate::inhalt::t("meldung.absender.jugendleiter"), &crate::tf!("ui.jugend.probe.titel", n), &text, Action::Wahl { art: crate::id("sichtung").into(), bezug: vec![p], optionen: opts });
        }
    }

    // ------------------------------------------------------------ school (Konzept 4.3, kept light)
    /// Once a month for the own players up to 18: travelling (first-team trips, national youth) lets school wobble,
    /// a boarding school (academy level 3+) keeps it steady; a wobbling one recovers or breaks off.
    pub fn schule_monat(&mut self) {
        let heute = self.world.heute();
        let internat = self.wi.stufen[3] >= k("schule.internat_ab") as u8;
        for p in self.world.clubs[self.own].squad.clone() {
            let pl = &self.world.players[p];
            if pl.age > 18 { continue; }
            let id = pl.id;
            let reist = pl.profil.oben + 30 > heute + 1 && pl.profil.oben > 0 || pl.profil.laenderspiele > 0;
            let st = self.schule.get(&id).copied().unwrap_or(0);
            let z = zufall(&["schule", &id.to_string(), &(crate::date::seit_start(self.abs()) / 28).to_string()]); // roh
            let neu = match st {
                0 if reist && z < k("schule.wackeln") * if internat { 0.2 } else { 1.0 } => 1,
                1 if reist && z < k("schule.abbruch") => 2,
                1 if !reist && z < k("schule.erholen") => 0,
                x => x,
            };
            if neu == st { continue; }
            self.schule.insert(id, neu);
            let n = self.world.players[p].name.clone();
            let titel = crate::tf!(&format!("ui.jugend.schule.{neu}"), n.clone());
            if neu == 2 && cw(&self.world.players[p], PROF) < 60.0 { self.world.players[p].morale = (self.world.players[p].morale - 3.0).max(5.0); }
            self.msg(6, crate::inhalt::t("meldung.absender.jugendleiter"), &titel, &crate::tf!(&format!("ui.jugend.schule.{neu}.text"), n), Action::None);
            self.msg_sammeln(&format!("schule{neu}"), Some(p), &n); // roh
        }
    }

    // ------------------------------------------------------------ mentors (Konzept 5.3)
    fn darf_mentor(&self, m: usize) -> bool {
        let pl = &self.world.players[m];
        pl.youth == 0 && pl.age as f32 >= k("mentor.mentor_ab") && cw(pl, FUEHRUNG) >= k("mentor.fuehrung_ab") && cw(pl, PROF) >= k("mentor.prof_ab") && cw(pl, EGO) <= k("mentor.ego_bis")
            && self.world.clubs[self.own].squad.iter().filter(|&&s| self.world.players[s].ps.mentor == Some(pl.id)).count() < k("mentor.schuetzlinge") as usize
    }
    fn darf_schuetzling(&self, s: usize) -> bool {
        let pl = &self.world.players[s];
        pl.age as f32 <= k("mentor.schuetzling_bis") && pl.ps.mentor.is_none() && (pl.youth != 17 || pl.ps.gast)
    }
    /// Do two nationalities share a language (korridore.toml [land])? Unknown languages only match within a nationality.
    fn gleiche_sprache(&self, a: u16, b: u16) -> bool {
        let s = |n: u16| crate::transferki::land_info(&crate::nationen::name(&self.world, n)).1;
        a > 0 && b > 0 && (a == b || { let x = s(a); x != "?" && x == s(b) }) // roh
    }
    /// New in the country and without its language: only he gains from a mentor who speaks his own (Kai 25.12.).
    fn sprache_fehlt(&self, p: usize) -> bool {
        let pl = &self.world.players[p];
        pl.nat > 0 && pl.joined > 0 && self.abs() < pl.joined + k("mentor.sprache_tage") as u32 && {
            let land = self.world.land_nat(self.league());
            land > 0 && !self.gleiche_sprache(pl.nat, land)
        }
    }
    /// Fit of a pair (0–1) and its reasons: 0,35·position + 0,25·personality + 0,20·what he can learn, and 0,20·language for
    /// a pupil who does not speak the country's yet; for all others the three weights count for the whole.
    pub fn mentor_paar(&self, m: usize, s: usize) -> (f32, Vec<&'static str>) {
        let (mp, sp) = (&self.world.players[m], &self.world.players[s]);
        let mut gruende = vec![];
        let pos = if mp.pos == sp.pos { gruende.push("ui.jugend.grund.position"); 1.0 } else if crate::entwicklung::bereich(crate::pesdb::pos_index(&mp.pos) as usize) == crate::entwicklung::bereich(crate::pesdb::pos_index(&sp.pos) as usize) { 0.6 } else { 0.2 };
        let sprache = self.sprache_fehlt(s).then(|| if self.gleiche_sprache(mp.nat, sp.nat) { gruende.push("ui.jugend.grund.land"); 1.0 } else { 0.3 });
        let (tm, ts) = (cw(mp, TEMPERAMENT), cw(sp, TEMPERAMENT));
        let mut pers = (cw(mp, PROF) / 100.0 + (1.0 - (cw(mp, EGO) / 100.0))) / 2.0;
        if tm < 40.0 && ts > 65.0 { pers *= 1.2; gruende.push("ui.jugend.grund.ruhig"); }
        if tm > 65.0 && ts > 65.0 { pers *= 0.5; }
        let lernen = if mp.attrs.len() == 25 && sp.attrs.len() == 25 {
            let pos = crate::pesdb::pos_index(&sp.pos);
            let w = crate::pesdb::wvec(pos);
            let haupt: Vec<usize> = (0..25).filter(|&i| w[i] > 0.0 && !crate::pesdb::tw_fremd(i, pos)).collect();
            haupt.iter().filter(|&&i| mp.attrs[i] - sp.attrs[i] >= 8.0).count() as f32 / haupt.len().max(1) as f32
        } else { 0.5 };
        if lernen >= 0.5 { gruende.push("ui.jugend.grund.lernen"); }
        let rest = 0.35 * pos + 0.25 * pers.min(1.0) + 0.20 * lernen;
        (sprache.map_or(rest / 0.8, |x| rest + 0.20 * x).clamp(0.0, 1.0), gruende)
    }
    /// The co-trainer's proposals: at most two new pairs, best fit first (monthly, or on the mentor page).
    pub fn mentor_vorschlaege(&mut self) -> usize {
        let sq = self.world.clubs[self.own].squad.clone();
        let mut paare: Vec<(f32, usize, usize)> = vec![];
        for &s in sq.iter().filter(|&&s| self.darf_schuetzling(s)) {
            for &m in sq.iter().filter(|&&m| m != s && self.darf_mentor(m)) {
                if (self.world.players[m].age as f32) < self.world.players[s].age as f32 + k("mentor.abstand") { continue; }
                // a mentor must be better than his pupil, or there is nothing to pass on
                if self.world.players[m].ovr < self.world.players[s].ovr + k("mentor.staerker_um") { continue; }
                let (p, _) = self.mentor_paar(m, s);
                if p >= k("mentor.passung_ab") { paare.push((p, m, s)); }
            }
        }
        paare.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        let (mut genutzt, mut n) = (vec![], 0);
        let co = self.co_name.clone();
        for (p, m, s) in paare {
            if n >= k("mentor.vorschlaege") as usize || genutzt.contains(&m) || genutzt.contains(&s) { continue; }
            genutzt.extend([m, s]);
            n += 1;
            let (mn, sn) = (self.world.players[m].name.clone(), self.world.players[s].name.clone());
            let gruende = self.mentor_paar(m, s).1.iter().map(|g| crate::inhalt::t(g)).collect::<Vec<_>>().join(" ");
            let opts = vec![(crate::id("ja").to_string(), crate::inhalt::t("ui.jugend.mentor.ja").to_string()), (crate::id("nein").to_string(), crate::inhalt::t("ui.jugend.mentor.nein").to_string())];
            self.msg(1, &co, &crate::tf!("ui.jugend.mentor.titel", mn, sn), &crate::tf!("ui.jugend.mentor.text", mn, sn, gruende, format!("{:.0}", p * 100.0)), Action::Wahl { art: crate::id("mentor").into(), bezug: vec![s, m], optionen: opts });
        }
        n
    }
    pub fn mentor_antwort(&mut self, s: usize, m: usize, key: &str) -> String {
        if key != "ja" { return crate::inhalt::t("ui.jugend.mentor.abgelehnt").into(); }
        if self.world.players[s].team != self.own as i32 || self.world.players[m].team != self.own as i32 { return crate::inhalt::t("ui.mensch.er_ist_nicht_mehr_bei").into(); }
        let mp = &self.world.players[m];
        let chance = k("mentor.ja_basis") + k("mentor.ja_fuehrung") * cw(mp, FUEHRUNG) / 100.0;
        let mn = mp.name.clone();
        if mp.morale < k("mentor.moral_nein") || zufall(&["mentor_ja", &mp.id.to_string(), &self.abs().to_string()]) >= chance { // roh
            return crate::tf!("ui.jugend.mentor.will_nicht", mn);
        }
        self.world.players[s].ps.mentor = Some(self.world.players[m].id);
        let sn = self.world.players[s].name.clone();
        self.moral_wirkung(s, 2.0, 0, &crate::tf!("ui.jugend.mentor.grund", mn));
        crate::tf!("ui.jugend.mentor.ok", mn, sn)
    }

    // ------------------------------------------------------------ training guests, closing round (Konzept 5.4)
    pub fn gast_setzen(&mut self, p: usize, an: bool) -> Result<String, String> {
        if !an { self.world.players[p].ps.gast = false; return Ok(crate::inhalt::t("ui.jugend.gast.zurueck").into()); }
        let jetzt = self.world.clubs[self.own].squad.iter().filter(|&&q| self.world.players[q].ps.gast).count();
        if jetzt >= k("hochziehen.gast_hoechstens") as usize { return Err(crate::tf!("ui.jugend.gast.voll", k("hochziehen.gast_hoechstens"))); }
        self.world.players[p].ps.gast = true;
        self.moral_wirkung(p, k("hochziehen.gast_moral"), 0, crate::inhalt::t("ui.jugend.gast.grund"));
        Ok(crate::tf!("ui.jugend.gast.ok", self.world.players[p].name.clone()))
    }
    /// Development factor of an academy player (Konzept 5.2): youth coaches, facilities, level against his league, guest.
    pub fn akademie_faktor(&self, p: usize) -> f32 {
        let pl = &self.world.players[p];
        if pl.youth == 0 { return 1.0; }
        let trainer = 1.0 + k("faktoren.trainer_hebel") * (self.trainingsqualitaet() - 50.0) / 50.0;
        let a = reihe("faktoren.anlagen");
        let anlagen = a[0] + a[1] * self.wi.stufen[3].max(1) as f32;
        let yk = if pl.youth == 17 { 0 } else { 1 };
        let gegner: Vec<f32> = self.youth[yk].rows.iter().filter(|r| !r.own).map(|r| r.str_).collect();
        let schnitt = if gegner.is_empty() { pl.ovr } else { gegner.iter().sum::<f32>() / gegner.len() as f32 };
        let abst = k("faktoren.niveau_abstand");
        let niveau = if pl.ps.gast { k("hochziehen.gast_faktor") } else if pl.ovr >= schnitt + abst { k("faktoren.unterfordert") } else if pl.ovr <= schnitt - abst { k("faktoren.ueberfordert") } else { 1.0 };
        trainer * anlagen * niveau
    }
    /// Season start: U17 → U19 by birth year; who turns 19 comes to the closing round (Profis, Leihe, Freigabe); mentorships end at 22.
    pub fn jugend_saisonwechsel(&mut self) {
        let ab = k("hochziehen.abschluss_alter") as u8;
        let ohne_zweite = self.world.zweite_von(self.own).is_none();
        let leiter = crate::inhalt::t("meldung.absender.jugendleiter");
        for p in self.world.clubs[self.own].squad.clone() {
            let pl = &mut self.world.players[p];
            if pl.youth == 17 && pl.age >= 17 { pl.youth = 19; }
            // Konzept 4.3: at 18 the school is done — a small note and morale for a good finish
            if pl.age == 18 && self.schule.get(&pl.id).copied().unwrap_or(0) == 0 && pl.youth > 0 {
                pl.morale = (pl.morale + 2.0).min(95.0);
                let n = pl.name.clone();
                self.schule.insert(self.world.players[p].id, 3);
                let vk = self.vkey("ui.jugend.schule.abschluss.text", "");
                self.msg(6, leiter, &crate::tf!("ui.jugend.schule.abschluss", n.clone()), &crate::tf!(&vk, n), Action::None);
                self.msg_sammeln(crate::id("abschluss"), Some(p), &n);
                continue;
            }
            let pl = &mut self.world.players[p];
            if pl.ps.mentor.is_some() && pl.age as f32 > k("mentor.schuetzling_bis") {
                pl.ps.mentor = None;
                let n = pl.name.clone();
                self.msg(1, leiter, &crate::tf!("ui.jugend.mentor.ende", n), &crate::tf!("ui.jugend.mentor.ende_text", n), Action::None);
                self.msg_sammeln("mentor_ende", Some(p), &n);
                continue;
            }
            let pl = &self.world.players[p];
            if pl.youth == 19 && pl.age >= ab && ohne_zweite {
                let n = pl.name.clone();
                let opts = vec![(crate::id("profi").to_string(), crate::inhalt::t("ui.jugend.abschluss.profi").to_string()), (crate::id("leihe").to_string(), crate::inhalt::t("ui.jugend.abschluss.leihe").to_string()), (crate::id("frei").to_string(), crate::inhalt::t("ui.jugend.abschluss.frei").to_string())];
                let (pa, pb) = self.anzeige_pot_range(p);
                self.msg(1, leiter, &crate::tf!("ui.jugend.abschluss.titel", n), &crate::tf!(if self.amateurjugend() { "ui.jugend.amateure.abschluss" } else { "ui.jugend.abschluss.text" }, n, format!("{:.0}", self.gesamt(p).wert), pa, pb), Action::Wahl { art: crate::id("abschluss").into(), bezug: vec![p], optionen: opts });
            }
        }
        self.absolventen_jahr();
    }
    pub fn abschluss_antwort(&mut self, p: usize, key: &str) -> String {
        if self.world.players[p].team != self.own as i32 { return crate::inhalt::t("ui.mensch.er_ist_nicht_mehr_bei").into(); }
        match key {
            "profi" => { self.promote(p); crate::inhalt::t("ui.akademie.er_gehoert_jetzt_zum_profikader").into() }
            "leihe" => match self.leihe_abgeben(p) { Ok(()) => crate::inhalt::t("ui.leihe.auf_liste").into(), Err(e) => e },
            _ => match self.entlassen(p, false) { Ok(_) => crate::inhalt::t("ui.jugend.abschluss.frei_ok").into(), Err(e) => e },
        }
    }

    /// The monthly academy report (Konzept 8.2): winners, worries, table places, who is ready for the first team.
    pub fn akademie_bericht(&mut self) {
        self.schule_monat();
        let jung: Vec<usize> = self.world.clubs[self.own].squad.iter().copied().filter(|&p| self.world.players[p].youth > 0).collect();
        if jung.is_empty() { return; }
        let summe = |p: usize| self.world.players[p].ent.verlauf.iter().rev().take(4).map(|w| w.gruppen.iter().sum::<f32>()).sum::<f32>();
        let mut v: Vec<(usize, f32)> = jung.iter().map(|&p| (p, summe(p))).collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let name = |p: usize| self.world.players[p].name.clone();
        let mut body = vec![crate::tf!("ui.jugend.bericht.staerke", format!("{:.1}", self.jugendstaerke(self.own).wert), self.jugend_ruf())];
        let gew: Vec<String> = v.iter().filter(|x| x.1 > 0.0).take(3).map(|x| name(x.0)).collect();
        if !gew.is_empty() { body.push(crate::tf!("ui.jugend.bericht.gewinner", gew.join(", "))); }
        let sorgen: Vec<String> = jung.iter().filter(|&&p| self.world.players[p].morale < 40.0).take(2).map(|&p| name(p)).chain(v.iter().rev().filter(|x| x.1 < 0.0).take(1).map(|x| name(x.0))).collect();
        if !sorgen.is_empty() { body.push(crate::tf!("ui.jugend.bericht.sorgen", sorgen.join(", "))); }
        for (k, tag) in [crate::id("U17"), crate::id("U19")].iter().enumerate() {
            if let Some(pl) = self.youth[k].rows.iter().position(|r| r.own) { body.push(crate::tf!("ui.jugend.bericht.tabelle", crate::tf!("ui.pages.jugendliga", tag), pl + 1)); }
        }
        body.extend(self.kurven_bericht(&jung));
        let schwach = self.xi.iter().map(|&p| self.world.players[p].ovr).fold(f32::MAX, f32::min);
        let bereit: Vec<String> = jung.iter().filter(|&&p| self.world.players[p].ovr >= schwach - f("akademie", "befoerderung.abstand_profi")).map(|&p| name(p)).collect();
        if !bereit.is_empty() { body.push(crate::tf!("ui.jugend.bericht.bereit", bereit.join(", "))); }
        self.msg(1, crate::inhalt::t("meldung.absender.jugendleiter"), crate::inhalt::t("ui.jugend.bericht.titel"), &body.join(crate::id("\n")), Action::None);
        self.meldung_karte(crate::pages::Art::Talent, crate::id("entwicklung"), v.into_iter().take(6).collect());
    }
}

impl Career {
    /// Saves from before the youth spread (Fabian 24.11.: an old academy where nearly everyone is 66): the own
    /// academy players are drawn once more like a talent day's group (rating by age, potential with few talents).
    /// True when it happened.
    pub fn jugend_neu_wuerfeln(&mut self) -> bool {
        let z = self.zweite_mannschaft();
        let jung: Vec<usize> = (0..self.world.players.len()).filter(|&p| { let pl = &self.world.players[p]; pl.youth > 0 && (pl.team == self.own as i32 || z.is_some_and(|z| pl.team == z as i32)) }).collect();
        if jung.len() < 5 { return false; }
        let mut zahl: std::collections::HashMap<i32, usize> = Default::default();
        for &p in &jung { *zahl.entry(self.world.players[p].ovr.round() as i32).or_default() += 1; }
        // a small club's group can lie together at the game's lower limit, that is no old save
        if !zahl.iter().any(|(&o, &n)| o >= 50 && n * 10 >= jung.len() * 6) { return false; }
        let js = self.jugendstaerke(self.own).wert;
        let (gw, pt, jp, juwel) = (reihe("jahrgang.gw"), reihe("jahrgang.pot"), reihe("jahrgang.juwel_pot"), reihe("jahrgang.juwel"));
        for p in jung {
            let age = self.world.players[p].age;
            let pos = self.world.players[p].pos.clone();
            let r = &mut self.world.rng;
            let ovr = (gw[0] + gw[1] * js + (age as f32 - 15.5) * 3.0 + r.gauss(gw[2])).clamp(gw[3], gw[4] + 6.0);
            let pot = if r.f() < juwel[0] + juwel[1] * js { (jp[0] + r.gauss(jp[1])).min(jp[2]) } else { (pt[0] + pt[1] * js + r.gauss(pt[2])).clamp(pt[3], pt[4]) }.max(ovr + 3.0);
            let (attrs, pp) = self.world.werte_erzeugen(self.world.players[p].id, &pos, ovr);
            let pl = &mut self.world.players[p];
            (pl.ovr, pl.pot, pl.attrs, pl.pp) = (ovr, pot, attrs, pp);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Fabian 24.11.: an old save with every academy player at 66 gets a spread once, and only once.
    #[test]
    fn alte_akademie_neu_gewuerfelt() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let jung: Vec<usize> = (0..c.world.players.len()).filter(|&p| c.world.players[p].youth > 0 && c.world.players[p].team == c.own as i32).collect();
        if jung.len() < 5 { return; }
        for &p in &jung { c.world.players[p].ovr = 66.0; }
        assert!(c.jugend_neu_wuerfeln());
        let v: Vec<f32> = jung.iter().map(|&p| c.world.players[p].ovr).collect();
        assert!(v.iter().any(|&x| (x - 66.0).abs() > 1.0), "{v:?}");
        assert!(!c.jugend_neu_wuerfeln(), "a spread academy stays as it is");
    }
    #[test]
    fn jugend_hat_streuung() {
        let w = crate::world::testwelt(7);
        let c = Career::new(w, 0, "Test");
        let v: Vec<f32> = c.world.clubs[c.own].squad.iter().copied().filter(|&p| c.world.players[p].youth > 0).map(|p| c.world.players[p].ovr).collect();
        if v.len() >= 5 {
            let m = v.iter().sum::<f32>() / v.len() as f32;
            let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt();
            assert!(sd > 2.0, "youth ratings spread: {v:?}");
        }
        // few talents: most potentials stay below 80 (Fabian 24.11.: nearly all were 80–95); over several worlds,
        // one academy alone swings between 5 and 10 of 30 with the draw
        let mut pot: Vec<f32> = vec![];
        for seed in 1..=6 {
            let c = Career::new(crate::world::testwelt(seed), 0, "Test");
            pot.extend(c.world.clubs[c.own].squad.iter().copied().filter(|&p| c.world.players[p].youth > 0).map(|p| c.world.players[p].pot));
        }
        assert!(pot.iter().filter(|&&x| x >= 80.0).count() * 3 <= pot.len(), "potentials: {pot:?}");
    }
    #[test]
    fn jugend_herkunft_nach_ruf() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        // the built-in world has no countries: two thirds home (1), the rest from country 2
        for (i, p) in c.world.players.iter_mut().enumerate() { p.nat = if i % 3 == 0 { 2 } else { 1 }; }
        let heim = c.world.land_nat(c.world.clubs[0].league);
        assert_eq!(heim, 1);
        let mut anteil = |rep: f32| { c.world.clubs[0].rep = rep; (0..400).filter(|i| c.jugend_nat(0, &format!("h{i}")) != heim).count() as f32 / 400.0 };
        let (klein, gross) = (anteil(0.0), anteil(100.0));
        assert!(klein < 0.1 && gross > 0.2 && gross < 0.5, "foreigners small club {klein}, big club {gross}");
    }
    /// Every way a player is made (academy, graduates, refill, youth network) gives him a name of his own country, or of a
    /// country with similar names when his has none.
    #[test]
    fn name_passt_zur_nationalitaet() {
        let mut w = crate::world::testwelt(7);
        // a third each from England, Germany and Brazil; Austria has no player at all
        for (i, p) in w.players.iter_mut().enumerate() { let (nat, k) = [(204, "En"), (210, "De"), (146, "Br")][i % 3]; p.nat = nat; p.name = format!("{k}vor{i} {k}nach{i}"); } // roh
        for l in w.leagues.iter_mut() { l.land = "Deutschland".into(); }
        for (l, land) in ["Österreich", "England", "Brasilien"].iter().enumerate() { w.leagues[l].land = land.to_string(); }
        let kuerzel = |nat: u16| match nat { 204 => "En", 146 => "Br", _ => "De" };
        let n0 = w.players.len();
        let mut c = Career::new(w, 0, "Test");
        c.talenttag();
        for x in 1..40 { for pos in ["GK", "CB", "CF"] { c.regen_pos(x, pos); } }
        c.absolventen_jahr();
        c.netz_an();
        for r in c.mgr.netz.iter_mut() { r.1 = 60.0; }
        for t in c.talente() { let k = kuerzel(c.world.nat_von_land(&t.land)); assert!(t.name.starts_with(&format!("{k}vor")) && t.name.contains(&format!(" {k}nach")), "{} from {}", t.name, t.land); }
        for land in ["Österreich", "England", "Brasilien"] { assert!(c.talente().iter().any(|t| t.land == land), "no talent from {land}"); }
        for monat in 1..12 {
            c.world.day = monat * 30;
            for t in c.talente().into_iter().skip(monat as usize * 3 % 12).take(2) { let _ = c.anwerben(&t); }
            c.world.day += 28;
            c.anwerbung_tag();
        }
        let neu = &c.world.players[n0..];
        for p in neu {
            let k = kuerzel(p.nat);
            assert!([146, 194, 204, 210].contains(&p.nat) && p.name.starts_with(&format!("{k}vor")) && p.name.contains(&format!(" {k}nach")), "{} has nationality {}", p.name, p.nat);
        }
        for n in [146, 194, 204, 210] { assert!(neu.iter().any(|p| p.nat == n), "nobody of {n}"); }
    }
    #[test]
    fn jugendnamen_wiederholen_sich_nicht() {
        let w = crate::world::testwelt(7);
        let c = Career::new(w, 0, "Test");
        let namen = c.namen_von(c.world.land_nat(c.league()));
        let v: Vec<String> = (0..200).map(|i| c.name_aus(&namen, &format!("t{i}"))).collect();
        let mut u = v.clone(); u.sort(); u.dedup();
        assert_eq!(u.len(), v.len(), "no name twice");
        assert!(v.iter().all(|n| !c.world.players.iter().any(|p| &p.name == n)), "nobody in the world has it already");
    }
    #[test]
    fn jugendstaerke_talenttag_absolventen_mentor() {
        let w = crate::world::testwelt(7);
        let mut c = Career::new(w, 0, "Test");
        // every club has a youth strength 1–10, a known academy sits high
        for cl in 0..c.world.clubs.len() { let j = c.jugendstaerke(cl); assert!((1.0..=10.0).contains(&j.wert), "{:?}", j); }
        // the talent day brings a U17 year group of 15/16-year-olds, all home-grown
        let neu = c.talenttag();
        assert!(!neu.is_empty());
        for &p in &neu { let pl = &c.world.players[p]; assert!(pl.youth == 17 && (15..=16).contains(&pl.age) && pl.pot > pl.ovr); assert!(c.world.eigen.contains_key(&pl.id)); }
        assert!(c.talenttag().len() <= c.akademie_plaetze().0, "places cap the group");
        // graduates: strong youth brings more over five years than weak youth, ids stay unique
        let mut nach_staerke = [(0usize, 0usize); 2];
        for _ in 0..5 {
            let vor: std::collections::HashSet<u32> = c.world.eigen.keys().copied().collect();
            let js: Vec<f32> = (0..c.world.clubs.len()).map(|x| c.jugendstaerke(x).wert).collect();
            for cl in 0..c.world.clubs.len() { let sq = c.world.clubs[cl].squad.clone(); for p in sq.into_iter().skip(24) { c.world.players[p].team = -2; c.world.clubs[cl].squad.retain(|&x| x != p); } }
            c.absolventen_jahr();
            for (cl, &j) in js.iter().enumerate() {
                if cl == c.own { continue; }
                let n = c.world.clubs[cl].squad.iter().filter(|&&p| { let id = c.world.players[p].id; !vor.contains(&id) && c.world.eigen.get(&id) == Some(&c.world.clubs[cl].id) }).count();
                let g = if j >= 6.0 { 1 } else { 0 };
                nach_staerke[g].0 += n; nach_staerke[g].1 += 1;
            }
            c.world.season += 1;
        }
        let schnitt = |g: usize| nach_staerke[g].0 as f32 / nach_staerke[g].1.max(1) as f32;
        assert!(nach_staerke[0].1 == 0 || nach_staerke[1].1 == 0 || schnitt(1) > schnitt(0), "stark {} schwach {}", schnitt(1), schnitt(0));
        let ids: std::collections::HashSet<u32> = c.world.players.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), c.world.players.len(), "no duplicate ids");
        // mentors: only the young as protégés, the fit is 0–1
        let sq = c.squad();
        let alt = sq.iter().copied().max_by_key(|&p| c.world.players[p].age).unwrap();
        let jung = sq.iter().copied().min_by_key(|&p| c.world.players[p].age).unwrap();
        let (p, _) = c.mentor_paar(alt, jung);
        assert!((0.0..=1.0).contains(&p));
        c.mentor_vorschlaege();
        // proposals only for the young, and the mentor is always the better player
        for m in c.inbox.iter().filter_map(|m| match &m.action { Action::Wahl { art, bezug, .. } if art == "mentor" => Some(bezug.clone()), _ => None }) {
            let (s, mt) = (&c.world.players[m[0]], &c.world.players[m[1]]);
            assert!(s.age <= 21 && mt.ovr > s.ovr, "{} ({}, {}) as pupil of {} ({})", s.name, s.age, s.ovr, mt.name, mt.ovr);
        }
        // the scouting tournament: once a season, talents in the pool, one taken into the U17
        c.world.clubs[c.own].balance = 1e9;
        let n_vor = c.world.players.len();
        assert!(c.sichtungsturnier().is_ok());
        assert!(c.sichtungsturnier().is_err(), "only once a season");
        let neu: Vec<usize> = (n_vor..c.world.players.len()).collect();
        assert!((4..=10).contains(&neu.len()) && neu.iter().all(|&p| c.world.players[p].team == -1));
        let wahl = neu.iter().copied().max_by(|a, b| c.world.players[*a].pot.partial_cmp(&c.world.players[*b].pot).unwrap()).unwrap();
        c.sichtung_antwort(&wahl.to_string());
        assert!(c.world.players[wahl].team == c.own as i32 && c.world.players[wahl].youth == 17);
        // the academy factor stays in a sensible band
        for &p in &neu { let f = c.akademie_faktor(p); assert!((0.6..=1.5).contains(&f), "{f}"); }
    }
    /// Kai 25.12.: "they speak the same language" among Hungarians in Hungary. It counts only for a newcomer without the
    /// country's language.
    #[test]
    fn mentor_sprache_nur_wenn_sie_hilft() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        c.world.day += 30;
        let nr = |n: &str| (1..=400u16).find(|&x| crate::nationen::name(&c.world, x) == n).unwrap();
        let (de, at, br, pt) = (nr("Deutschland"), nr("Österreich"), nr("Brasilien"), nr("Portugal"));
        for t in c.world.leagues[c.league()].teams.clone() { for p in c.world.clubs[t].squad.clone() { c.world.players[p].nat = de; } }
        let (m, s, abs) = (c.squad()[0], c.squad()[1], c.abs());
        let mut paar = |mn: u16, sn: u16, seit: u32| { c.world.players[m].nat = mn; c.world.players[s].nat = sn; c.world.players[s].joined = seit; let (p, g) = c.mentor_paar(m, s); (p, g.contains(&"ui.jugend.grund.land")) };
        let daheim = paar(de, de, abs);
        assert!(!daheim.1, "both from the country, even a new one");
        assert_eq!(paar(br, br, 0), daheim, "a foreigner who has been here from the start");
        assert_eq!(paar(de, at, abs), daheim, "an Austrian knows the language in Germany");
        assert_eq!(paar(de, 0, abs), daheim, "unknown nationality");
        let (hilft, fremd) = (paar(br, br, abs), paar(de, br, abs));
        assert!(hilft.1 && !fremd.1 && hilft.0 > fremd.0, "{hilft:?} {fremd:?}");
        assert_eq!(paar(pt, br, abs), hilft, "another country, the same language");
        // a year on he has learned it
        let jahr = k("mentor.sprache_tage") as u32;
        c.world.season += 1;
        c.world.players[s].joined = c.abs() - jahr;
        assert!(!c.sprache_fehlt(s));
        c.world.players[s].joined += 1;
        assert!(c.sprache_fehlt(s));
    }
    /// A career in the first club, its league on `stufe` and with every player of the world `minus` weaker.
    fn kleiner_verein(stufe: u8, minus: f32) -> Career {
        let mut w = crate::world::testwelt(7);
        for p in w.players.iter_mut() { p.ovr = (p.ovr - minus).max(25.0); p.pot = p.pot.max(p.ovr); }
        w.refresh_levels();
        let l = w.clubs[0].league;
        w.leagues[l].stufe = stufe;
        Career::new(w, 0, "Test")
    }
    /// Kai 23.12.: the youngsters of a small club stay behind its first team, a big club keeps its numbers.
    #[test]
    fn jugend_passt_zum_verein() {
        let gross = Career::new(crate::world::testwelt(7), 0, "Test");
        let gw = reihe("jahrgang.gw");
        assert_eq!(gross.jugend_abzug(0, 15.5, gw[0] + gw[1] * gross.jugendstaerke(0).wert), 0.0);
        let minus = gross.world.clubs[0].level - 40.0;
        let mut c = kleiner_verein(6, minus);
        let lv = c.world.clubs[0].level;
        assert!((35.0..45.0).contains(&lv), "{lv}");
        let schnitt = |c: &Career, v: &[usize]| v.iter().map(|&p| c.world.players[p].ovr).sum::<f32>() / v.len() as f32;
        let jung: Vec<usize> = c.world.clubs[0].squad.iter().copied().filter(|&p| c.world.players[p].youth > 0).collect();
        assert!(schnitt(&c, &jung) < lv - 3.0 && jung.iter().all(|&p| c.world.players[p].pot > c.world.players[p].ovr));
        let mut neu = vec![];
        for _ in 0..30 { c.world.season += 1; let v = c.talenttag(); assert!(v.len() <= 4); for &p in &v { c.world.clubs[0].squad.retain(|&x| x != p); } neu.extend(v); }
        assert!(schnitt(&c, &neu) < lv - 8.0, "{} at {lv}", schnitt(&c, &neu));
        assert!(neu.iter().any(|&p| c.world.players[p].pot > 65.0), "a rare talent stays possible");
        assert!(neu.iter().filter(|&&p| c.world.players[p].pot > 65.0).count() * 5 < neu.len(), "but rare");
    }
    /// Kai 23.12.: tier 1–2 U19 and U17, tier 3 U19, below a small group without a league; a strong league keeps both
    /// teams further down. In a running career everybody stays, up and down.
    #[test]
    fn jugendligen_nach_stufe() {
        let c = Career::new(crate::world::testwelt(7), 0, "Test");
        let minus = c.world.clubs[0].level - 40.0;
        assert_eq!(kleiner_verein(2, minus).jugend_ligen(), (true, true));
        assert_eq!(kleiner_verein(3, minus).jugend_ligen(), (false, true));
        assert_eq!(kleiner_verein(4, 0.0).jugend_ligen(), (true, true), "a strong fourth tier");
        let mut c = kleiner_verein(5, minus);
        let zahl = |c: &Career| c.world.clubs[0].squad.iter().filter(|&&p| c.world.players[p].youth > 0).count();
        assert!(c.amateurjugend() && c.youth[0].rows.is_empty() && zahl(&c) == 12);
        c.inbox.clear();
        for _ in 0..12 { c.youth_round(); c.world.day += 7; c.akademie_woche(); }
        assert!(!c.inbox.iter().any(|m| matches!(&m.action, Action::Wahl { art, .. } if art == "eltern")), "nobody asks for league matches");
        let c2: Career = serde_json::from_value(serde_json::to_value(&c).unwrap()).unwrap();
        assert!(c2.amateurjugend());
        // a career from before: full leagues and 30 youngsters, the new season brings the group and nobody leaves
        let mut c = kleiner_verein(1, minus);
        assert_eq!((c.youth[0].rows.len() > 1, zahl(&c)), (true, 30));
        for (stufe, rows) in [(5, (false, false)), (3, (false, true)), (1, (true, true))] {
            let l = c.league();
            c.world.leagues[l].stufe = stufe;
            c.inbox.clear();
            c.jugendligen_neu();
            assert_eq!((c.youth[0].rows.len() > 1, c.youth[1].rows.len() > 1), rows);
            assert_eq!((zahl(&c), c.inbox.len()), (30, 1));
            c.jugendligen_neu();
            assert_eq!(c.inbox.len(), 1, "only when something changes");
        }
    }
    /// Fabian 23.12.: the new players of the AI clubs fit their club too, graduates and the season refill; big clubs keep
    /// their numbers.
    #[test]
    fn ki_nachwuchs_passt_zum_verein() {
        let mut c = kleiner_verein(6, 0.0);
        let gw = reihe("absolventen.gw");
        let gross: Vec<usize> = (1..c.world.clubs.len()).filter(|&x| c.world.clubs[x].level >= 74.0).collect();
        assert!(!gross.is_empty() && gross.iter().all(|&x| c.jugend_abzug(x, 17.5, gw[0] + gw[1] * c.jugendstaerke(x).wert + 4.0) == 0.0));
        for x in 1..c.world.clubs.len() { for p in c.world.clubs[x].squad.clone() { let pl = &mut c.world.players[p]; pl.ovr = (pl.ovr - 32.0).max(25.0); } }
        c.world.refresh_levels();
        let n = c.world.players.len();
        for x in 1..c.world.clubs.len() { let weg = c.world.clubs[x].squad.split_off(20); for p in weg { c.world.players[p].team = -2; } }
        c.absolventen_jahr();
        let mitte = |c: &Career, ab: usize| { let v: Vec<f32> = c.world.players[ab..].iter().filter(|p| p.team > 0).map(|p| p.ovr - c.world.clubs[p.team as usize].level).collect(); assert!(v.len() > 20); v.iter().sum::<f32>() / v.len() as f32 };
        assert!((-13.0..-5.0).contains(&mitte(&c, n)), "graduates {}", mitte(&c, n));
        let n = c.world.players.len();
        for x in 1..60.min(c.world.clubs.len()) { c.regen_pos(x, "CB"); }
        assert!((-13.0..-5.0).contains(&mitte(&c, n)), "refill {}", mitte(&c, n));
    }
    /// Fabian 29.12.: Bayern took a striker of 54, potential 58, from the third league as a graduate. An unattached youngster
    /// joins only a club whose level is within reach of the potential.
    #[test]
    fn absolventen_nur_mit_potenzial_zum_verein() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let mut frei = vec![];
        for x in 1..c.world.clubs.len() { frei.extend(c.world.clubs[x].squad.split_off(20)); }
        for (k, &p) in frei.iter().enumerate() { let l = c.world.clubs[1 + k % 40].league; let nat = c.world.land_nat(l); let pl = &mut c.world.players[p]; pl.team = -1; pl.age = 18; pl.youth = 0; pl.nat = nat; pl.ovr = 50.0; pl.pot = 52.0 + (k % 36) as f32; }
        c.absolventen_jahr();
        let dabei: Vec<usize> = frei.into_iter().filter(|&p| c.world.players[p].team > 0).collect();
        assert!(dabei.len() > 10, "{} unattached youngsters found a club", dabei.len());
        for p in dabei { let pl = &c.world.players[p]; let v = &c.world.clubs[pl.team as usize]; assert!(pl.pot >= v.level - k("absolventen.pot_unter"), "{:.0} at {} {:.0}", pl.pot, v.name, v.level); }
    }
    fn jugend_von(c: &Career, club: usize) -> Vec<usize> { c.world.clubs[club].squad.iter().copied().filter(|&p| c.world.players[p].youth > 0).collect() }
    fn torhueter(c: &Career, g: u8) -> usize { c.youth_squad(g).iter().filter(|&&p| c.world.players[p].pos == "GK").count() }
    /// Fabian 25.12.: leaving a club made its whole academy professionals. They stay youngsters, come up year by year
    /// (the best as graduates, the others without a club), nobody vanishes, and back at the club they are still there.
    #[test]
    fn vereinswechsel_laesst_die_jugend_jugend_sein() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        let jung = jugend_von(&c, 0);
        let profis = c.world.clubs[0].squad.len() - jung.len();
        // one with a professional contract sent down is a first-team player again
        let unten = *c.squad().iter().min_by_key(|&&p| c.world.players[p].age).unwrap();
        c.world.players[unten].age = 18;
        c.zur_u19(unten).unwrap();
        c.switch_club(1, 1000.0);
        assert_eq!(jugend_von(&c, 0), jung, "the academy stays");
        assert_eq!(c.world.clubs[0].squad.len() - jung.len(), profis);
        assert_eq!(jugend_von(&c, 1).len(), 30);
        // back at once: the same youngsters, not a second academy
        c.switch_club(0, 1000.0);
        assert_eq!(jugend_von(&c, 0), jung);
        c.switch_club(1, 1000.0);
        for _ in 0..5 {
            let vorher = jugend_von(&c, 0);
            for p in c.world.players.iter_mut() { p.age += 1; }
            c.absolventen_jahr();
            let hoch = vorher.iter().filter(|&&p| c.world.players[p].team == 0 && c.world.players[p].youth == 0).count();
            assert!(hoch <= 4, "{hoch} graduates in one summer");
            for &p in &vorher { let pl = &c.world.players[p]; assert!(pl.team == 0 && c.world.clubs[0].squad.contains(&p) || pl.team == -1 && !c.world.clubs[0].squad.contains(&p)); assert!(pl.youth == 0 || pl.age < 19); }
            c.world.season += 1;
        }
        assert!(jugend_von(&c, 0).is_empty());
        assert!(jung.iter().any(|&p| c.world.players[p].team == 0), "the best ones came up");
    }
    /// Fabian 25.12.: every youth team has two goalkeepers from the start, the small amateur group one.
    #[test]
    fn jugend_hat_torhueter() {
        for seed in 1..=8 {
            let c = Career::new(crate::world::testwelt(seed), seed as usize, "Test");
            for g in [17, 19] { assert!(torhueter(&c, g) >= 2, "U{g} of seed {seed}: {}", torhueter(&c, g)); }
        }
        let c = Career::new(crate::world::testwelt(7), 0, "Test");
        let c = kleiner_verein(5, c.world.clubs[0].level - 40.0);
        assert!(c.amateurjugend() && torhueter(&c, 17) + torhueter(&c, 19) >= 1);
        // the talent day brings what the U17 lacks
        for seed in 1..=8 {
            let mut c = Career::new(crate::world::testwelt(seed), 0, "Test");
            for p in c.youth_squad(17) { c.release(p); }
            c.talenttag();
            assert!(torhueter(&c, 17) >= 2, "talent day of seed {seed}");
        }
    }
    /// A running career without youth goalkeepers gets them once with the first load, never again.
    #[test]
    fn torhueter_nachgetragen() {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        for g in [17, 19] { for p in c.youth_squad(g) { if c.world.players[p].pos == "GK" { c.release(p); } } }
        let dir = std::env::temp_dir().join(format!("calciom-jugendtor-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let datei = dir.join("alt.json");
        let mut alt = serde_json::to_value(&c).unwrap();
        alt.as_object_mut().unwrap().remove("jugend_tor");
        std::fs::write(&datei, serde_json::to_vec(&alt).unwrap()).unwrap();
        let laden = || crate::game::load(&datei).unwrap();
        let (a, mut b) = (laden(), laden());
        for g in [17, 19] { assert_eq!((torhueter(&a, g), torhueter(&b, g)), (2, 2), "U{g}"); }
        assert_eq!(a.world.players.len(), c.world.players.len() + 4);
        assert_eq!(a.inbox.len(), c.inbox.len() + 1, "one message says so");
        // released later: the next load adds nobody
        let n = b.world.players.len();
        for p in b.youth_squad(19) { if b.world.players[p].pos == "GK" { b.release(p); } }
        std::fs::write(&datei, serde_json::to_vec(&b).unwrap()).unwrap();
        let d = laden();
        assert_eq!((d.world.players.len(), torhueter(&d, 19), torhueter(&d, 17)), (n, 0, 2));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
