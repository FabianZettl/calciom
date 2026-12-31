//! Player DNA (Scouting 2.0): what kind of player someone is as far as we know him, how sure that is, what speaks for and
//! against him, and who he reminds of (spieler_dna.toml). Three layers: his nature (types he fills), his coach (the role
//! there) and the pitch (actions counted in matches really played, never projected ones). Everything comes from what the
//! scouts know (`werte_bekannt`), never from the true values, so neither a text nor an order gives anything away.
use crate::game::*;
use crate::regeln::f;
use crate::statistik::{get, Stat, MIN, NF};
use crate::suchprofil::Suchprofil;
use crate::world::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const D: &str = "spieler_dna"; // roh
fn r(k: &str) -> f32 { f(D, k) }
/// The counted action of each family (statistik.rs F_*), in their order.
const AKTIONEN: [usize; NF] = {
    use crate::statistik::*;
    [PAESSE, PROG_PAESSE, PROG_LAEUFE, DRIBB, FLANKEN, SCHUESSE, STRAFRAUM, SCHLUESSEL, TACKL, ABGEF, KOPF, KLAER, BLOCKS, FOULS, BALLVERL]
};

/// One trait against the players of his position: percentile from–to (the wider, the less sure), and the word for it (0–4).
#[derive(Clone, Debug, PartialEq)]
pub struct Merkmal { pub id: String, pub pz: (f32, f32), pub wort: Option<usize> }
#[derive(Clone, Debug, PartialEq)]
pub struct Dna {
    /// The type he is by nature, and the one his matches show; None: nothing known.
    pub natur: Option<u8>,
    pub platz: Option<u8>,
    /// Minutes counted for the pitch layer.
    pub minuten: u32,
    pub haupt: Option<u8>,
    /// Only once his values are known in part.
    pub neben: Option<u8>,
    /// 0 unsure, 1 fairly sure, 2 sure.
    pub sicher: u8,
    pub merkmale: Vec<Merkmal>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Aehnlich { pub p: usize, pub wert: f32, /// Abilities both rely on, and the one that differs most (more with him: true).
    pub gleich: Vec<usize>, pub anders: Option<(usize, bool)> }
/// How a player fits what is searched, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Passt { Gut, Unklar, Anders }
/// A position of our formation that needs someone: 2 a gap, 1 thin; why (bedarf.grund.*).
#[derive(Clone, Debug, PartialEq)]
pub struct Bedarf { pub gruppe: &'static str, pub stufe: u8, pub grund: &'static str }
/// Someone who came up this week, and where from.
#[derive(Clone, Debug, PartialEq)]
pub struct Fund { pub p: usize, pub woher: String }

/// What the players of a position group are like on average, to compare one with.
struct Bezug { mittel: Vec<f32>, gewicht: Vec<f32>, felder: Vec<(String, Vec<usize>, Vec<f32>)>, aktion: [f32; NF] }
/// What a comparison of two players needs: known abilities against the position's mean, and the counted actions.
struct Form { werte: Vec<Option<f32>>, aktion: Option<[f32; NF]> }

/// Worked out once a day and thrown away with the next one.
#[derive(Default)]
struct Speicher { stand: (String, u32, usize, u64), bezug: HashMap<&'static str, Rc<Bezug>>, dna: HashMap<(usize, u32), Rc<Dna>>, form: HashMap<(usize, u32), Rc<Form>>, wie: HashMap<(usize, u32), Rc<Vec<Aehnlich>>> }
thread_local! { static SPEICHER: RefCell<Speicher> = RefCell::default(); }

fn mitte((a, b): (f32, f32)) -> f32 { (a + b) / 2.0 }
fn anteil(v: &[f32], x: f32) -> f32 { v.partition_point(|y| *y < x) as f32 / v.len().max(1) as f32 * 100.0 }
/// How alike two shapes are, −1 to 1: only where they point, not how high they are.
fn gleichlauf(x: &[(f32, f32, f32)]) -> f32 {
    let g: f32 = x.iter().map(|v| v.2).sum();
    let (ma, mb) = (x.iter().map(|v| v.0 * v.2).sum::<f32>() / g, x.iter().map(|v| v.1 * v.2).sum::<f32>() / g);
    let s = |h: &dyn Fn(&(f32, f32, f32)) -> f32| x.iter().map(|v| h(v) * v.2).sum::<f32>();
    let (ab, aa, bb) = (s(&|v| (v.0 - ma) * (v.1 - mb)), s(&|v| (v.0 - ma).powi(2)), s(&|v| (v.1 - mb).powi(2)));
    if aa * bb < 1e-6 { 0.0 } else { ab / (aa * bb).sqrt() }
}

impl Career {
    /// Runs `h` with today's store, emptied when the day, the career or the scouts changed.
    fn dna_speicher<R>(&self, h: impl FnOnce(&mut Speicher) -> R) -> R {
        // whoever judges best sets the width of every estimate
        let scouts = self.scouts.iter().filter_map(|s| s.p.as_ref()).map(|p| (p.f[0].to_bits() as u64) << 3 | p.typ as u64).fold(self.scouts.len() as u64, |a, b| a.wrapping_mul(31).wrapping_add(b));
        let stand = (self.save_name.clone(), self.abs(), self.world.players.len(), scouts);
        SPEICHER.with(|s| { let mut s = s.borrow_mut(); if s.stand != stand { *s = Speicher { stand, ..Default::default() }; } h(&mut s) })
    }
    fn dna_schluessel(&self, p: usize) -> (usize, u32) { (p, self.know_of(p).to_bits()) }
    fn bezug(&self, gr: &'static str) -> Rc<Bezug> {
        if let Some(b) = self.dna_speicher(|s| s.bezug.get(gr).cloned()) { return b; }
        let alle: Vec<&Player> = self.world.players.iter().filter(|p| p.team != -2 && p.youth == 0 && crate::scoutbericht::gruppe(&p.pos) == gr).collect();
        let werte: Vec<&Vec<f32>> = alle.iter().map(|p| &p.attrs).filter(|a| a.len() == 25).collect();
        let n = werte.len().max(1) as f32;
        // his traits against those he would meet with us: the position's players of our league, all of them where it has too few
        let liga: Vec<&Vec<f32>> = alle.iter().filter(|p| p.team >= 0 && self.world.clubs[p.team as usize].league == self.league()).map(|p| &p.attrs).filter(|a| a.len() == 25).collect();
        let mass = if liga.len() as f32 >= r("merkmale.liga_ab") { &liga } else { &werte };
        let felder = crate::regeln::wert(D, if gr == "tw" { "merkmale.tor" } else { "merkmale.feld" }).as_object().into_iter().flatten().map(|(id, v)| { // roh
            let ix: Vec<usize> = v.as_array().into_iter().flatten().filter_map(|x| crate::entwicklung::NAMEN.iter().position(|n| Some(*n) == x.as_str())).collect();
            let mut alle: Vec<f32> = mass.iter().map(|a| ix.iter().map(|&i| a[i]).sum::<f32>() / ix.len() as f32).collect();
            alle.sort_by(f32::total_cmp);
            (id.clone(), ix, alle)
        }).collect();
        let gezaehlt: Vec<Stat> = alle.iter().filter_map(|p| self.archiv_zahlen(p)).collect();
        let minuten = gezaehlt.iter().map(|s| get(s, MIN)).sum::<u32>().max(1) as f32;
        let b = Rc::new(Bezug {
            mittel: (0..25).map(|i| werte.iter().map(|a| a[i]).sum::<f32>() / n).collect(),
            gewicht: (0..25).map(|i| crate::scoutbericht::wichtig(gr, i) as f32).collect(),
            felder, aktion: AKTIONEN.map(|i| gezaehlt.iter().map(|s| get(s, i)).sum::<u32>() as f32 * 90.0 / minuten) });
        self.dna_speicher(|s| s.bezug.insert(gr, b.clone()));
        b
    }
    /// His actions in matches really played, this season and the last ones; None with too few minutes. The archive never holds
    /// projected figures (leagues with only results).
    fn archiv_zahlen(&self, p: &Player) -> Option<Stat> {
        let mut st: Stat = vec![];
        for a in p.profil.archiv.iter().filter(|a| a.season + r("platz.saisons") as u32 >= self.world.season) { crate::statistik::add(&mut st, &a.st); }
        (get(&st, MIN) as f32 >= r("platz.minuten_ab")).then_some(st)
    }
    /// How much more or less often than usual for the position he does each thing, as a logarithm. Only where we see his numbers.
    fn aktionen(&self, p: usize, b: &Bezug) -> Option<([f32; NF], u32)> {
        if !self.gehoert_uns(p) && !crate::pages::markt_erweitert(self, p) { return None; }
        let st = self.archiv_zahlen(&self.world.players[p])?;
        let (min, d) = (get(&st, MIN), r("platz.daempfung"));
        Some((std::array::from_fn(|k| {
            let m = b.aktion[k];
            if m < 0.05 { return 0.0; }
            (((get(&st, AKTIONEN[k]) as f32 * 90.0 + m * d) / (min as f32 + d)) / m).ln()
        }), min))
    }
    /// He as we know him, with the middle of the scouts' range where a value is not known.
    fn geschaetzter(&self, p: usize) -> Option<Player> {
        if self.sicht(p) == 0 && !self.gehoert_uns(p) { return None; }
        let mut pl = self.world.players[p].clone();
        if pl.attrs.len() != 25 { return None; }
        pl.attrs = self.werte_bekannt(p).into_iter().map(mitte).collect();
        Some(pl)
    }
    /// What kind of player he is, as far as we know him.
    pub fn dna(&self, p: usize) -> Rc<Dna> {
        let k = self.dna_schluessel(p);
        if let Some(d) = self.dna_speicher(|s| s.dna.get(&k).cloned()) { return d; }
        let d = Rc::new(self.dna_rechnen(p));
        self.dna_speicher(|s| s.dna.insert(k, d.clone()));
        d
    }
    fn dna_rechnen(&self, p: usize) -> Dna {
        let pl = &self.world.players[p];
        let gr = crate::scoutbericht::gruppe(&pl.pos);
        let b = self.bezug(gr);
        let bekannt = self.geschaetzter(p);
        let natur = bekannt.as_ref().map(|e| crate::wertung::typen_passung(e, &pl.pos)).unwrap_or_default();
        let aktionen = self.aktionen(p, &b);
        let minuten = aktionen.map_or(0, |a| a.1);
        // the pitch: which type's habits his actions follow, against the mean of the types possible there
        let typen: Vec<u8> = crate::wertung::moegliche(pl, &pl.pos).collect();
        let platz: Vec<(u8, f32)> = aktionen.map(|(a, _)| {
            let ln = |t: u8, k: usize| crate::verhalten::typ_neigung(t)[k].ln();
            let schnitt: [f32; NF] = std::array::from_fn(|k| typen.iter().map(|&t| ln(t, k)).sum::<f32>() / typen.len().max(1) as f32);
            typen.iter().map(|&t| (t, gleichlauf(&(0..NF).map(|k| (a[k], ln(t, k) - schnitt[k], 1.0)).collect::<Vec<_>>()))).collect()
        }).unwrap_or_default();
        let bester = |v: &[(u8, f32)]| v.iter().copied().reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|x| x.0);
        // both together, each as shares that add up to 1
        let anteile = |v: &[(u8, f32)], s: f32| { let oben = v.iter().map(|x| x.1).fold(f32::MIN, f32::max); let w: Vec<(u8, f32)> = v.iter().map(|x| (x.0, ((x.1 - oben) * s).exp())).collect(); let n: f32 = w.iter().map(|x| x.1).sum(); w.into_iter().map(|x| (x.0, x.1 / n)).collect::<Vec<_>>() };
        let (na, pa) = (anteile(&natur, 1.0 / r("typ.breite")), anteile(&platz, r("typ.schaerfe")));
        let g = if na.is_empty() { 1.0 } else if pa.is_empty() { 0.0 } else { r("typ.platz") * minuten as f32 / (minuten as f32 + r("typ.halb")) };
        let von = |v: &[(u8, f32)], t: u8| v.iter().find(|x| x.0 == t).map_or(0.0, |x| x.1);
        let mut misch: Vec<(u8, f32)> = if na.is_empty() && pa.is_empty() { vec![] } else { typen.iter().map(|&t| (t, (1.0 - g) * von(&na, t) + g * von(&pa, t))).collect() };
        misch.sort_by(|a, b| b.1.total_cmp(&a.1));
        let unser = self.gehoert_uns(p);
        let teilweise = unser || self.sicht(p) >= 2;
        let s = r("sicherheit.wissen") * self.know_of(p) + (1.0 - r("sicherheit.wissen")) * (minuten as f32 / r("sicherheit.voll")).min(1.0);
        let sicher = if unser { 2 } else if !teilweise { 0 } else { (s >= r("sicherheit.ziemlich")) as u8 + (s >= r("sicherheit.sicher")) as u8 };
        let stufen: Vec<f32> = crate::mensch::arr(D, "merkmale.stufen").iter().filter_map(|x| x.as_f64()).map(|x| x as f32).collect();
        let merkmale = bekannt.filter(|_| teilweise).map(|_| {
            let w = self.werte_bekannt(p);
            b.felder.iter().map(|(id, ix, alle)| {
                let m = |h: &dyn Fn((f32, f32)) -> f32| ix.iter().map(|&i| h(w[i])).sum::<f32>() / ix.len() as f32;
                let pz = (anteil(alle, m(&|x| x.0)), anteil(alle, m(&|x| x.1)));
                Merkmal { id: id.clone(), pz, wort: (pz.1 - pz.0 <= r("merkmale.unklar")).then(|| stufen.iter().filter(|x| mitte(pz) >= **x).count()) }
            }).collect()
        }).unwrap_or_default();
        Dna { natur: bester(&natur), platz: bester(&platz), minuten, haupt: misch.first().map(|x| x.0),
            neben: misch.get(1).filter(|x| teilweise && x.1 >= r("typ.nebentyp_ab") * misch[0].1).map(|x| x.0), sicher, merkmale }
    }
    /// What his coach wants him to be, judged by what we know of him; None without a club.
    pub fn dna_trainer(&self, p: usize) -> Option<u8> {
        let t = self.world.players[p].team;
        if t < 0 { return None; }
        if t == self.own as i32 { return self.rolle_beim_verein(p); }
        crate::spielertypen::trainer_rolle(&self.trainer_plan(t as usize), &self.geschaetzter(p)?).0
    }

    // ------------------------------------------------------------ who he reminds of
    fn form(&self, p: usize) -> Rc<Form> {
        let k = self.dna_schluessel(p);
        if let Some(x) = self.dna_speicher(|s| s.form.get(&k).cloned()) { return x; }
        let x = Rc::new(self.form_rechnen(p, &crate::pages::bekannte_werte(self, p)));
        self.dna_speicher(|s| s.form.insert(k, x.clone()));
        x
    }
    fn form_rechnen(&self, p: usize, kennt: &[bool]) -> Form {
        let pl = &self.world.players[p];
        let b = self.bezug(crate::scoutbericht::gruppe(&pl.pos));
        Form { werte: (0..25).map(|i| (kennt[i] && b.gewicht[i] > 0.0 && pl.attrs.len() == 25).then(|| pl.attrs[i] - b.mittel[i])).collect(), aktion: self.aktionen(p, &b).map(|a| a.0) }
    }
    /// How much two players of a position play alike, 0–100, by what we know of both; None: too little. How good they are
    /// does not count.
    pub fn aehnlichkeit(&self, p: usize, q: usize) -> Option<f32> {
        let gr = crate::scoutbericht::gruppe(&self.world.players[p].pos);
        if gr != crate::scoutbericht::gruppe(&self.world.players[q].pos) { return None; }
        self.aehnlich_wert(&self.form(p), &self.form(q), &self.bezug(gr))
    }
    fn aehnlich_wert(&self, a: &Form, b: &Form, bz: &Bezug) -> Option<f32> {
        let x: Vec<(f32, f32, f32)> = (0..25).filter_map(|i| Some((a.werte[i]?, b.werte[i]?, bz.gewicht[i]))).collect();
        if (x.len() as f32) < r("aehnlich.gemeinsam") { return None; }
        let mut w = gleichlauf(&x);
        if let (Some(m), Some(n)) = (&a.aktion, &b.aktion) {
            let g = r("aehnlich.aktionen");
            w = (1.0 - g) * w + g * gleichlauf(&(0..NF).map(|k| (m[k], n[k], 1.0)).collect::<Vec<_>>());
        }
        Some(w.max(0.0) * 100.0)
    }
    /// The players we know well who play most like him, with what they share and where they differ.
    pub fn erinnert_an(&self, p: usize) -> Rc<Vec<Aehnlich>> {
        let k = self.dna_schluessel(p);
        if let Some(x) = self.dna_speicher(|s| s.wie.get(&k).cloned()) { return x; }
        let gr = crate::scoutbericht::gruppe(&self.world.players[p].pos);
        let mut v: Vec<(usize, f32)> = (0..self.world.players.len()).filter(|&q| { let x = &self.world.players[q]; q != p && x.team != -2 && x.youth == 0 && self.know_of(q) * 100.0 >= r("aehnlich.wissen") && crate::scoutbericht::gruppe(&x.pos) == gr })
            .filter_map(|q| Some((q, self.aehnlichkeit(p, q).filter(|w| *w >= r("aehnlich.ab"))?))).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1).then(self.world.players[a.0].id.cmp(&self.world.players[b.0].id)));
        // of those about equally alike, the ones with the biggest clubs: names that say something
        if let Some(oben) = v.first().map(|x| x.1) {
            v.retain(|x| x.1 >= oben - r("aehnlich.spielraum"));
            let ruf = |q: usize| { let t = self.world.players[q].team; if t >= 0 { self.world.clubs[t as usize].rep } else { 0.0 } };
            v.sort_by(|a, b| ruf(b.0).total_cmp(&ruf(a.0)).then(b.1.total_cmp(&a.1)));
        }
        v.truncate(r("aehnlich.anzahl") as usize);
        let x = Rc::new(v.into_iter().map(|(q, wert)| self.vergleich_worte(p, q, wert)).collect::<Vec<_>>());
        self.dna_speicher(|s| s.wie.insert(k, x.clone()));
        x
    }
    fn vergleich_worte(&self, p: usize, q: usize, wert: f32) -> Aehnlich {
        let (a, b) = (self.form(p), self.form(q));
        let x: Vec<(usize, f32, f32)> = (0..25).filter_map(|i| Some((i, a.werte[i]?, b.werte[i]?))).collect();
        let n = x.len().max(1) as f32;
        let (ma, mb) = (x.iter().map(|v| v.1).sum::<f32>() / n, x.iter().map(|v| v.2).sum::<f32>() / n);
        let mut gleich: Vec<(usize, f32)> = x.iter().map(|v| (v.0, (v.1 - ma).min(v.2 - mb))).filter(|v| v.1 > 0.0).collect();
        gleich.sort_by(|a, b| b.1.total_cmp(&a.1));
        let anders = x.iter().map(|v| (v.0, (v.1 - ma) - (v.2 - mb))).max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).filter(|v| v.1.abs() >= 3.0).map(|v| (v.0, v.1 > 0.0));
        Aehnlich { p: q, wert, gleich: gleich.into_iter().take(2).map(|v| v.0).collect(), anders }
    }
    /// The sentence to it: what they share, then the difference.
    pub fn aehnlich_text(&self, p: usize, x: &Aehnlich) -> String {
        let n = |i: &usize| crate::inhalt::t(&format!("faehigkeit.{}", crate::entwicklung::NAMEN[*i])); // roh
        let (er, vorbild) = (self.world.players[p].kurz(), self.world.players[x.p].kurz());
        let gleich = if x.gleich.is_empty() { crate::inhalt::t("dna.wie.form").to_string() } else { crate::tf!("dna.wie.gemeinsam", x.gleich.iter().map(n).collect::<Vec<_>>().join(", ")) };
        let anders = x.anders.map(|(i, mehr)| crate::tf!(if mehr { "dna.wie.mehr" } else { "dna.wie.weniger" }, er, n(&i), vorbild)).unwrap_or_default();
        format!("{gleich} {anders}").trim().to_string() // roh
    }

    // ------------------------------------------------------------ search
    /// How he fits the wanted type and model player of `k`; None: neither is asked for. Unsure stays unsure.
    pub fn dna_klasse(&self, p: usize, k: &Suchprofil) -> Option<Passt> {
        let typ = (!k.typ.is_empty()).then(|| {
            let d = self.dna(p);
            let ist = |t: Option<u8>| t.is_some_and(|t| crate::wertung::typen_liste()[t as usize].id == k.typ);
            if d.haupt.is_none() || d.sicher == 0 { Passt::Unklar } else if ist(d.haupt) || ist(d.neben) { Passt::Gut } else { Passt::Anders }
        });
        let wie = self.vorbild(k).map(|q| match self.aehnlichkeit(q, p) { None => Passt::Unklar, Some(w) if w >= r("aehnlich.ab") => Passt::Gut, _ => Passt::Anders });
        typ.max(wie)
    }
    /// The type and model player of `k`, for the search of the market (`geschaetzt`: only sure fits, as we know him) or for a
    /// scout who stands beside the pitch and sees what he can do.
    pub fn dna_passt(&self, p: usize, k: &Suchprofil, geschaetzt: bool) -> bool {
        if k.typ.is_empty() && k.wie == 0 { return true; }
        if geschaetzt { return self.dna_klasse(p, k).is_none_or(|x| x == Passt::Gut); }
        let pl = &self.world.players[p];
        let typ = k.typ.is_empty() || crate::wertung::typen_passung(pl, &pl.pos).first().is_some_and(|x| crate::wertung::typen_liste()[x.0 as usize].id == k.typ);
        typ && self.vorbild(k).is_none_or(|q| {
            let gr = crate::scoutbericht::gruppe(&pl.pos);
            gr == crate::scoutbericht::gruppe(&self.world.players[q].pos) && self.aehnlich_wert(&self.form(q), &self.form_rechnen(p, &[true; 25]), &self.bezug(gr)).is_some_and(|w| w >= r("aehnlich.ab"))
        })
    }
    pub fn vorbild(&self, k: &Suchprofil) -> Option<usize> { (k.wie > 0).then(|| self.world.players.iter().position(|x| x.id == k.wie)).flatten() }
    /// The search: who fits `k`, sure fits first, then those we do not know well enough, then the others; inside by what
    /// is shown of them.
    pub fn dna_suche(&self, k: &Suchprofil, max: usize) -> Vec<(usize, Option<Passt>)> {
        let ohne = Suchprofil { typ: String::new(), wie: 0, ..k.clone() };
        // someone no position of whom allows the type can never be it
        let typ = crate::wertung::typen_liste().iter().position(|t| t.id == k.typ).map(|t| t as u8);
        let vorbild = self.vorbild(k);
        let mut v: Vec<(usize, Option<Passt>)> = self.profil_treffer(&ohne, usize::MAX).into_iter()
            .filter(|&p| Some(p) != vorbild && typ.is_none_or(|t| { let pl = &self.world.players[p]; crate::wertung::moegliche(pl, &pl.pos).any(|x| x == t) }))
            .filter(|&p| vorbild.is_none_or(|q| crate::scoutbericht::gruppe(&self.world.players[p].pos) == crate::scoutbericht::gruppe(&self.world.players[q].pos)))
            .map(|p| (p, self.dna_klasse(p, k))).collect();
        // whose main type it is before those who can also play it
        v.sort_by_cached_key(|x| (x.1, x.1 == Some(Passt::Gut) && typ.is_some() && self.dna(x.0).haupt != typ));
        v.truncate(max);
        v
    }

    // ------------------------------------------------------------ the week
    /// Where our squad needs someone, worst first; only positions our formation has.
    pub fn kader_bedarf(&self) -> Vec<Bedarf> {
        let elf = self.current_xi();
        let mut v: Vec<Bedarf> = crate::kaderplan::GRUPPEN.into_iter().filter(|g| elf.iter().any(|x| crate::scoutbericht::gruppe(&x.0) == *g)).filter_map(|gruppe| {
            let sq: Vec<usize> = self.squad().into_iter().filter(|&p| crate::scoutbericht::gruppe(&self.world.players[p].pos) == gruppe).collect();
            let (stufe, grund) = self.luecke_grund(gruppe, &sq, 0, &|p| self.world.players[p].contract_end);
            (stufe > 0).then_some(Bedarf { gruppe, stufe, grund })
        }).collect();
        v.sort_by_key(|b| std::cmp::Reverse(b.stufe));
        v
    }
    /// Who came up in the last seven days: the analyst's list, proposals of the assignments and the scouts' reports.
    pub fn funde_woche(&self) -> Vec<Fund> {
        let (abs, t) = (self.abs(), crate::inhalt::t);
        let mut v: Vec<Fund> = vec![];
        let analyst = self.analyst().map(|s| self.scouts[s].name.clone());
        for a in self.auftraege.iter().rev() {
            for &(p, _) in &a.vorschlaege {
                // nobody looks at him any more once he is proposed: the last look is the day of the proposal
                if self.wissen_info.get(&self.world.players[p].id).is_some_and(|x| x.0 + 7 >= abs) { v.push(Fund { p, woher: crate::tf!("dna.woher", a.scout, t("ui.scout.herkunft.1")) }); }
            }
        }
        for m in self.inbox.iter().filter(|m| m.herkunft > 0 && abs_day(m.season, m.day) + 7 >= abs) {
            let Action::Report { pid } = m.action else { continue };
            if self.scouts.iter().any(|s| s.name == m.from) && Some(&m.from) != analyst.as_ref() { v.push(Fund { p: pid, woher: crate::tf!("dna.woher", m.from, m.herkunft_text().unwrap_or_default()) }); }
        }
        if let Some(n) = analyst { v.extend(self.analyst_liste.iter().map(|&p| Fund { p, woher: crate::tf!("dna.woher", n, t("ui.analyst.reiter")) })); }
        let mut da = std::collections::HashSet::new();
        v.retain(|x| x.p < self.world.players.len() && !self.gehoert_uns(x.p) && self.world.players[x.p].team != -2 && da.insert(x.p));
        v
    }
    /// How many of his matches our scouts have watched.
    pub fn gesehene_spiele(&self, p: usize) -> u16 { self.gesehen_spiele.get(&self.world.players[p].id).map_or(0, |x| x.1) }
    /// His fee as we can tell it: a range until he is known exactly.
    pub fn abloese_text(&self, p: usize) -> String {
        if self.world.players[p].team < 0 { return crate::inhalt::t("ui.vgl.vereinslos").into(); }
        self.geld_text(p, self.ask_price(p), "abloese") // roh
    }
    /// What speaks for signing him and what against, the weightiest first. Only from what we really know.
    pub fn gruende(&self, p: usize) -> (Vec<String>, Vec<String>) {
        let t = crate::inhalt::t;
        let (pl, b, d) = (&self.world.players[p], self.scout_urteil(p), self.dna(p));
        let faehig = |i: usize| t(&format!("faehigkeit.{}", crate::entwicklung::NAMEN[i]));
        let (mut plus, mut minus): (Vec<String>, Vec<String>) = (vec![], vec![]);
        let gr = t(&format!("ui.stat.gruppe_lang.{}", b.gruppe));
        // the squad
        match self.kaderluecke(b.gruppe) { 2 => plus.push(crate::tf!("dna.fuer.luecke", gr)), 1 => {} _ => minus.push(crate::tf!("dna.gegen.gedeckt", gr)) }
        if let Some(x) = b.rang.first().filter(|x| b.spanne.0 > x.1) { plus.push(crate::tf!("dna.fuer.besser", self.world.players[x.0].kurz())); }
        if let Some(x) = b.rang.get(1).filter(|x| b.spanne.1 < x.1) { minus.push(crate::tf!("dna.gegen.schwaecher", self.world.players[x.0].kurz())); }
        // our tactic
        if let Some(h) = d.haupt.filter(|_| d.sicher > 0) {
            let name = t(&format!("ui.typ.{}", crate::wertung::typen_liste()[h as usize].id));
            if crate::spielertypen::wuensche(&self.t9, "typen", &crate::wertung::typen_liste()[h as usize].id) > 0.0 { plus.push(crate::tf!("dna.fuer.taktik", name)); } // roh
        }
        // money
        if pl.team < 0 { plus.push(t("dna.fuer.vereinslos").into()); } else {
            let (von, bis) = self.geld_range(p, self.ask_price(p), "abloese"); // roh
            let frei = self.transfer_frei();
            if von > frei { minus.push(t("dna.gegen.teuer").into()); } else if bis > frei { minus.push(t("dna.gegen.vielleicht_teuer").into()); }
            let mb = self.moneyball(p);
            if mb >= 4.0 { plus.push(t("dna.fuer.guenstig").into()); } else if mb <= -4.0 { minus.push(t("dna.gegen.preis").into()); }
            if self.geld_range(p, pl.wage, crate::id("lohn")).0 > self.gehalt_frei() { minus.push(t("dna.gegen.gehalt").into()); }
            if self.monate_rest(p) <= r("gruende.vertrag_monate") { plus.push(t("dna.fuer.vertrag").into()); }
        }
        // he himself; single abilities only once some are known
        let kennt = !d.merkmale.is_empty();
        if let Some(m) = b.staerken.first().filter(|_| kennt) { plus.push(crate::tf!("dna.fuer.staerke", faehig(m.i))); }
        if let Some(m) = b.schwaechen.first().filter(|_| kennt) { minus.push(crate::tf!("dna.gegen.schwaeche", faehig(m.i))); }
        if self.kaderluecke(b.gruppe) == 1 { plus.push(crate::tf!("dna.fuer.duenn", gr)); }
        if pl.apps as f32 >= r("gruende.stamm_spiele") { plus.push(crate::tf!("dna.fuer.spielt", pl.apps)); }
        if pl.age as f32 >= r("gruende.alter_ab") { minus.push(crate::tf!("dna.gegen.alter", pl.age)); }
        if pl.inj > 0 { minus.push(t("dna.gegen.verletzt").into()); }
        let n = self.gesehene_spiele(p);
        if d.sicher == 0 { minus.insert(0, t("dna.gegen.unbekannt").into()); } else if n as f32 >= r("gruende.gesehen_viel") { plus.push(crate::tf!("dna.fuer.gesehen", n)); }
        let max = r("gruende.hoechstens") as usize;
        plus.truncate(max);
        minus.truncate(max);
        (plus, minus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A career whose strikers have abilities: every one his own shape around his own level.
    fn karriere() -> (Career, Vec<usize>) {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        for p in 0..c.world.players.len() {
            let niveau = 55.0 + (p * 7 % 20) as f32;
            c.world.players[p].attrs = (0..25).map(|i| niveau + ((i * 13 + p * 5) % 17) as f32 - 8.0).collect();
            c.world.players[p].know = 0.0;
        }
        let v = (0..c.world.players.len()).filter(|&p| { let x = &c.world.players[p]; x.pos == "CF" && x.team > 0 && !c.gehoert_uns(p) }).collect(); // roh
        (c, v)
    }
    /// The store is per day: a test that changes players within one empties it.
    fn neu() { SPEICHER.with(|s| *s.borrow_mut() = Speicher::default()); }

    #[test]
    fn ungescoutetes_bleibt_geheim() {
        let (mut c, v) = karriere();
        let p = v[0];
        // nothing known: the same answer whatever he can do
        neu();
        let vorher = c.dna(p);
        assert_eq!((vorher.haupt, vorher.neben, vorher.sicher, vorher.merkmale.len()), (None, None, 0, 0));
        c.world.players[p].attrs.reverse();
        neu();
        assert_eq!(*c.dna(p), *vorher);
        assert!(c.aehnlichkeit(p, v[1]).is_none() && c.erinnert_an(p).is_empty());
        // heard of: a tendency, no second type, no trait
        c.world.players[p].know = 0.2;
        let d = c.dna(p);
        assert!(d.haupt.is_some() && d.neben.is_none() && d.sicher == 0 && d.merkmale.is_empty());
        // half known: ranges that hold the truth and get narrower
        let breite = |c: &mut Career, k: f32| { c.world.players[p].know = k; let d = c.dna(p); d.merkmale.iter().map(|m| { assert!(m.pz.0 <= m.pz.1); m.pz.1 - m.pz.0 }).sum::<f32>() };
        let (halb, viel) = (breite(&mut c, 0.45), breite(&mut c, 1.0));
        assert!(halb > viel && viel == 0.0, "{halb} {viel}");
        c.world.players[p].know = 0.45;
        let unten: Vec<f32> = c.dna(p).merkmale.iter().map(|m| m.pz.0).collect();
        let oben: Vec<f32> = c.dna(p).merkmale.iter().map(|m| m.pz.1).collect();
        c.world.players[p].know = 1.0;
        for (i, m) in c.dna(p).merkmale.iter().enumerate() { assert!(unten[i] <= m.pz.0 && m.pz.1 <= oben[i], "{}", m.id); }
    }
    /// The likeness only looks at known abilities: one we do not know may be anything.
    #[test]
    fn aehnlichkeit_nur_aus_bekanntem() {
        let (mut c, v) = karriere();
        let (p, q) = (v[0], v[1]);
        (c.world.players[p].know, c.world.players[q].know) = (0.65, 1.0);
        neu();
        let a = c.aehnlichkeit(p, q);
        assert!(a.is_some());
        let kennt = crate::pages::bekannte_werte(&c, p);
        assert!(kennt.iter().any(|x| !x));
        for i in 0..25 { if !kennt[i] { c.world.players[p].attrs[i] -= 9.0; } }
        SPEICHER.with(|s| s.borrow_mut().form.clear());
        assert_eq!(c.aehnlichkeit(p, q), a);
    }
    #[test]
    fn aehnlich_heisst_nicht_gleich_gut() {
        let (mut c, v) = karriere();
        let (p, q, x) = (v[0], v[1], v[2]);
        for y in [p, q, x] { c.world.players[y].know = 1.0; }
        // the same player 15 points weaker, beside another one
        c.world.players[q].attrs = c.world.players[p].attrs.iter().map(|a| a - 15.0).collect();
        neu();
        assert!(c.aehnlichkeit(p, q).unwrap() > 99.0);
        let vorher = c.aehnlichkeit(p, x).unwrap();
        for a in c.world.players[x].attrs.iter_mut() { *a -= 10.0; }
        SPEICHER.with(|s| s.borrow_mut().form.clear());
        assert!((c.aehnlichkeit(p, x).unwrap() - vorher).abs() < 0.01);
        assert_eq!(c.erinnert_an(p)[0].p, q);
        neu();
        let erst = c.erinnert_an(p);
        neu();
        assert_eq!(*c.erinnert_an(p), *erst, "the same every time");
    }
    /// A league with only results has no pitch layer, whatever its projected figures say; real matches make one.
    #[test]
    fn platz_nur_aus_echten_spielen() {
        let (mut c, v) = karriere();
        let p = v[0];
        c.world.players[p].know = 1.0;
        let l = c.world.clubs[c.world.players[p].team as usize].league;
        c.world.leagues[l].detail = 2;
        c.world.players[p].profil.archiv.clear();
        let mut hoch = crate::statistik::hochrechnen(&c.world, p);
        if hoch.is_empty() { hoch = vec![900; crate::statistik::N]; }
        c.world.players[p].profil.saison = hoch;
        neu();
        assert_eq!((c.dna(p).platz, c.dna(p).minuten), (None, 0));
        let mut st = vec![40; crate::statistik::N];
        st[MIN] = 900;
        c.world.players[p].profil.archiv.push(crate::verhalten::Aktionen { season: c.world.season, quelle: crate::verhalten::SIMULIERT, st });
        neu();
        assert!(c.dna(p).platz.is_some() && c.dna(p).minuten == 900);
    }
    /// The order of a search tells nothing of players nobody has scouted, and unsure ones never count as a fit.
    #[test]
    fn suche_verraet_nichts() {
        let (mut c, v) = karriere();
        for &p in v.iter().take(5) { c.world.players[p].know = 1.0; }
        neu();
        let k = Suchprofil { pos: vec!["CF".into()], typ: "poacher".into(), ..Default::default() }; // roh
        let a = c.dna_suche(&k, usize::MAX);
        assert!(a.iter().all(|x| c.know_of(x.0) > 0.0 || x.1 == Some(Passt::Unklar)));
        assert!(a.windows(2).all(|x| x[0].1 <= x[1].1));
        // their abilities turned round: nobody moves to another class
        for &p in v.iter().skip(5) { if c.sicht(p) < 2 { c.world.players[p].attrs.reverse(); } }
        neu();
        let sorte = |v: Vec<(usize, Option<Passt>)>| { let mut v = v; v.sort(); v };
        assert_eq!(sorte(c.dna_suche(&k, usize::MAX)), sorte(a));
    }
}
