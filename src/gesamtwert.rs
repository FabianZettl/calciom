//! The one overall of a player (Fabian 29.12.): what every list, the profile, the line-up and FL27's game plan show. His base (the
//! overall on his main position in the role he fills best) and on top of it everything that moves it now: another
//! position, the role chosen for him, morale, form, fitness and new neighbours. The mouse names the parts, and they add up.
//! Display only: the simulation, market value, wages, AI and development keep Player.ovr and World::eff. The history and the
//! potential stay on the base. The scale is the one of the settings (`wertung::skala`), nowhere another one.
use crate::game::Career;
use crate::wertung;
use crate::world::{pos_de, pos_penalty, World};

/// The parts of the overall in the order they are named; their texts are ui.gesamt.<key>.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Posten { Platz, Rolle, Moral, Form, Fitness, Selbst, Team, Eingew, Nachbarn, Grenze }
const ANZAHL: usize = 10;
const NAMEN: [(Posten, &str); ANZAHL] = [(Posten::Platz, "platz"), (Posten::Rolle, "rolle"), (Posten::Moral, "moral"), (Posten::Form, "form"), (Posten::Fitness, "fitness"), (Posten::Selbst, "selbst"), (Posten::Team, "team"), (Posten::Eingew, "eingew"), (Posten::Nachbarn, "nachbarn"), (Posten::Grenze, "grenze")]; // roh

/// A player's overall on `slot`: the whole number shown, his base and the whole points between the two (`posten`).
#[derive(Clone, PartialEq, Debug)]
pub struct Gesamt { pub wert: f32, pub basis: f32, pub slot: String, haupt: String, rolle: Option<u8>, posten: [i32; ANZAHL] }
impl Gesamt {
    pub fn posten(&self, x: Posten) -> i32 { self.posten[x as usize] }
    /// What today changes: all but his place and his role.
    pub fn tag(&self) -> i32 { self.posten.iter().sum::<i32>() - self.posten(Posten::Platz) - self.posten(Posten::Rolle) }
    /// "is AMF, plays RB: −7"; None: his place costs him nothing.
    pub fn platz_text(&self) -> Option<String> {
        let n = self.posten(Posten::Platz);
        (n != 0).then(|| crate::tf!("ui.gesamt.platz", pos_de(&self.haupt), pos_de(&self.slot), punkte(n)))
    }
    /// "Base 85, is AMF, plays RB: −7, +2 morale, +1 form"
    pub fn text(&self) -> String {
        let mut v = vec![crate::tf!("ui.gesamt.basis", format!("{:.0}", self.basis))];
        for (x, name) in NAMEN {
            let n = self.posten(x);
            if n == 0 { continue; }
            if x == Posten::Platz { v.extend(self.platz_text()); continue; }
            let n = punkte(n);
            v.push(match (x, self.rolle) {
                (Posten::Rolle, Some(t)) => format!("{n} {}", crate::inhalt::t(&format!("ui.typ.{}", wertung::typen_liste()[t as usize].id))), // roh
                _ => format!("{n} {}", crate::inhalt::t(&format!("ui.gesamt.{name}"))), // roh
            });
        }
        v.join(", ") // roh
    }
}
/// "+2", "−7"
fn punkte(n: i32) -> String { format!("{n:+}").replace('-', "−") }
/// Whole points for the parts `roh`, so that they make up exactly `summe`: rounded, then the ones the rounding moved most give way.
fn ganze_punkte(roh: &[f32; ANZAHL], summe: i32) -> [i32; ANZAHL] {
    let mut n = roh.map(|x| x.round() as i32);
    loop {
        let fehlt = summe - n.iter().sum::<i32>();
        let Some(i) = (0..ANZAHL).filter(|&i| fehlt != 0 && roh[i] != 0.0).max_by(|&a, &b| { let r = |i: usize| (roh[i] - n[i] as f32) * fehlt as f32; r(a).total_cmp(&r(b)) }) else { return n };
        n[i] += fehlt.signum();
    }
}
/// The overall of player `p` on `slot`: in the type `rolle` (None: as he plays there, the one chosen for him or his best), with
/// `nachbarn` points off for men beside him he does not know yet.
pub fn auf(w: &World, p: usize, slot: &str, rolle: Option<u8>, nachbarn: f32) -> Gesamt {
    let pl = &w.players[p];
    let rolle = rolle.or_else(|| wertung::gewaehlter_typ(pl, slot));
    let (basis, platz) = (wertung::anzeige(pl), wertung::karte_beste(pl, slot));
    let dort = rolle.map_or(platz, |t| wertung::typwert(pl, slot, t));
    let je = wertung::je_abzug(dort);
    // FL27 shows nobody below 40, the other scales do
    let unten = if wertung::skala() == wertung::Skala::Fl27 { dort.min(40.0) } else { 1.0 };
    let wert = (dort + (wertung::heute(w, p, slot) - nachbarn) * je).clamp(unten, 99.0);
    let [form, moral, fitness, selbst, team, eingew] = w.heute_teile(p, slot).map(|x| x * je);
    let mut roh = [platz - basis, dort - platz, moral, form, fitness, selbst, team, eingew, -nachbarn * je, 0.0];
    // what the limits of a day and of the scale take off or give back
    roh[Posten::Grenze as usize] = wert - basis - roh.iter().sum::<f32>();
    let roh = roh.map(|x| if x.abs() < 1e-3 { 0.0 } else { x });
    let (basis, wert) = (basis.round(), if roh == [0.0; ANZAHL] { basis.round() } else { wert.round() });
    Gesamt { wert, basis, slot: slot.into(), haupt: pl.pos.clone(), rolle, posten: ganze_punkte(&roh, (wert - basis) as i32) }
}

/// Our eleven as last worked out: slot, player and the points his new neighbours cost him, with what it came from.
type Elf = (Option<u64>, Vec<(String, usize, f32)>);
thread_local! { static BILD: std::cell::RefCell<Option<Elf>> = const { std::cell::RefCell::new(None) }; }
/// Runs `f`, which draws one frame's page: a list asks for each of our players, so the eleven is worked out once for all of them and
/// again as soon as something it comes from changes (`elf_abdruck`). Only places are kept, never an overall, and nothing after `f`.
pub fn bild<R>(f: impl FnOnce() -> R) -> R {
    BILD.with(|b| *b.borrow_mut() = Some((None, vec![])));
    let r = f();
    BILD.with(|b| *b.borrow_mut() = None);
    r
}

impl Career {
    fn elf_plaetze(&self) -> Vec<(String, usize, f32)> {
        let xi = self.current_xi();
        let ab = self.duos(&xi).1;
        xi.into_iter().zip(ab).map(|((slot, p, _), ab)| (slot, p, ab)).collect()
    }
    /// What `elf_plaetze` comes from: line-up, formation, day, who can play and how strong he is, and who knows whom.
    fn elf_abdruck(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let (w, mut h) = (&self.world, std::collections::hash_map::DefaultHasher::new());
        (self.own, self.abs(), self.formation, &self.xi, w.ohne_meldung, self.liga_gesperrte()).hash(&mut h);
        for (x, y) in &self.frei { (x.to_bits(), y.to_bits()).hash(&mut h); }
        for &p in &w.clubs[self.own].squad {
            let pl = &w.players[p];
            (p, pl.id, pl.team, pl.youth, pl.inj, pl.susp, pl.joined, w.nicht_gemeldet.get(&p)).hash(&mut h);
            (&pl.pos, &pl.pp, w.eff(p, &pl.pos).to_bits(), &pl.profil.sperren, pl.profil.oben, pl.profil.daheim, pl.profil.laufbahn.len(), pl.leihe.as_ref().map(|l| (l.von, l.beginn))).hash(&mut h);
        }
        let e = &w.eingespielt;
        (e.aus, e.seit, e.vorher, &e.ab, e.spiele.len(), e.spiele.values().sum::<f32>().to_bits()).hash(&mut h);
        h.finish()
    }
    /// His place in our eleven at kick-off and the points his new neighbours cost him there; None: not in it.
    fn elf_platz(&self, p: usize) -> Option<(String, f32)> {
        let pl = &self.world.players[p];
        if pl.team != self.own as i32 || pl.youth > 0 { return None; }
        let suche = |elf: &[(String, usize, f32)]| elf.iter().find(|x| x.1 == p).map(|x| (x.0.clone(), x.2));
        BILD.with(|b| match b.borrow_mut().as_mut() {
            None => suche(&self.elf_plaetze()),
            Some(m) => {
                let k = Some(self.elf_abdruck());
                if m.0 != k { *m = (k, self.elf_plaetze()); }
                suche(&m.1)
            }
        })
    }
    /// The one overall of player `p`: on his place while he is in our eleven, else on his main position. The true one: whoever shows
    /// another club's player takes `anzeige_range`, `platz_zeigen` or `gesamt_hinweis`.
    pub fn gesamt(&self, p: usize) -> Gesamt {
        let (slot, ab) = self.elf_platz(p).unwrap_or_else(|| (self.world.players[p].pos.clone(), 0.0));
        auf(&self.world, p, &slot, None, ab)
    }
    /// What it would be on `slot` in type `rolle` (None: as he plays there).
    pub fn gesamt_auf(&self, p: usize, slot: &str, rolle: Option<u8>) -> Gesamt {
        auf(&self.world, p, slot, rolle, self.elf_platz(p).filter(|x| x.0 == slot).map_or(0.0, |x| x.1))
    }
    /// The overalls of our eleven `xi`, each on his place.
    pub fn gesamt_elf(&self, xi: &[(String, usize, f32)]) -> Vec<Gesamt> {
        let ab = self.duos(xi).1;
        xi.iter().enumerate().map(|(i, (slot, p, _))| auf(&self.world, *p, slot, None, ab[i])).collect()
    }
    /// His overall on `slot` as far as we know him, and what the mouse says about it: from knowledge level 4 on the number, below
    /// it the range of his base less the usual points for a strange position. His day stays hidden then.
    pub fn platz_zeigen(&self, p: usize, slot: &str) -> ((f32, f32), String) {
        if let Some(t) = self.schaetz_hinweis(p) {
            let ((a, b), ab) = (self.anzeige_range(p), pos_penalty(&self.world.players[p], slot));
            return ((wertung::mit_abzug(a, ab).round(), wertung::mit_abzug(b, ab).round()), t);
        }
        let g = self.gesamt_auf(p, slot, None);
        ((g.wert, g.wert), g.text())
    }
    /// What the mouse says about his overall: why it is a range, else what it is made of.
    pub fn gesamt_hinweis(&self, p: usize) -> String { self.schaetz_hinweis(p).unwrap_or_else(|| self.gesamt(p).text()) }
    /// Best first by the overall shown, then by Player.ovr (our own lists).
    pub fn nach_staerke(&self, v: &mut [usize]) { v.sort_by_cached_key(|&p| std::cmp::Reverse((self.staerke_schluessel(p), (self.world.players[p].ovr * 100.0) as i32))) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wertung::{setzen, Skala};
    const SKALEN: [Skala; 3] = [Skala::CalcioM, Skala::Fl27, Skala::Untere];
    /// A career on a match day with abilities for everybody and a day of his own for each of ours.
    fn karriere() -> Career {
        let mut c = Career::new(crate::world::testwelt(7), 0, "Test");
        for (k, p) in c.world.players.iter_mut().enumerate() {
            let b = p.ovr.clamp(45.0, 90.0);
            p.attrs = (0..25).map(|i| (b + ((k * 7 + i * 13) % 11) as f32 - 5.0).clamp(40.0, 99.0)).collect();
            (p.form, p.morale, p.fit) = ([-5.0, 0.0, 8.0][k % 3], [20.0, 55.0, 95.0, 70.0][k % 4], [100.0, 88.0, 55.0][k / 2 % 3]);
        }
        while c.today_match().is_none() { c.world.day += 1; assert!(c.world.day < 400); }
        c.xi = c.current_xi().iter().map(|x| x.1).collect();
        c
    }
    fn stimmt(g: &Gesamt) { assert_eq!(g.basis + g.posten.iter().sum::<i32>() as f32, g.wert, "{g:?}"); }
    /// Every way a page takes to one of ours gives the same number, and its parts make it up.
    fn ueberall_gleich(c: &Career) {
        let (xi, datei) = (c.current_xi(), c.ovr_text().unwrap());
        let elf = c.gesamt_elf(&xi);
        assert!((c.elf_anzeige() - elf.iter().map(|x| x.wert).sum::<f32>() / 11.0).abs() < 1e-3);
        for p in c.squad() {
            let (g, pl) = (c.gesamt(p), &c.world.players[p]);
            stimmt(&g);
            match xi.iter().position(|x| x.1 == p) { Some(i) => assert_eq!((&g, &g.slot), (&elf[i], &xi[i].0)), None => assert_eq!(g.slot, pl.pos) }
            assert_eq!((c.anzeige_range(p), c.staerke_text(p), c.staerke_schluessel(p)), ((g.wert, g.wert), format!("{:.0}", g.wert), 2 * g.wert as i32), "{}", pl.name);
            assert_eq!((c.platz_zeigen(p, &g.slot), c.gesamt_hinweis(p)), (((g.wert, g.wert), g.text()), g.text()));
            // the role list: the role he plays has the number of the card
            assert_eq!(c.gesamt_auf(p, &g.slot, c.typ_platz(p, &g.slot)).wert, g.wert);
            // FL27's game plan
            let z: Vec<f32> = datei.lines().skip(1).map(|l| l.split(' ').map(|x| x.parse().unwrap()).collect::<Vec<f32>>()).find(|z| z[0] as u32 == pl.id).unwrap();
            assert_eq!(z[2 + z[1] as usize], g.wert, "{} {}", pl.name, g.slot);
        }
    }
    /// Lists, profile, line-up, mean of the eleven and FL27's file agree on every scale: as set up, with two men on strange positions,
    /// after a role change and in another formation. A role moves the number on every scale (Fabian 29.12.), and never what the
    /// simulation, the market and the wages count with.
    #[test]
    fn ein_wert_auf_allen_wegen() {
        for skala in SKALEN {
            setzen(skala);
            let mut c = karriere();
            ueberall_gleich(&c);
            c.xi.swap(2, 10);
            ueberall_gleich(&c);
            let xi = c.current_xi();
            assert!([2, 10].iter().any(|&i| c.gesamt(xi[i].1).slot != c.world.players[xi[i].1].pos), "on a strange position");
            let innen = |c: &Career| xi.iter().map(|(s, p, _)| { let pl = &c.world.players[*p]; (pl.ovr, pl.pot, pl.value, pl.wage, c.world.eff(*p, s), wertung::anzeige(pl)) }).collect::<Vec<_>>();
            let (vor, vorher) = (innen(&c), c.gesamt_elf(&xi));
            for (slot, p, _) in &xi { let t = wertung::typen_passung(&c.world.players[*p], slot).last().map(|x| x.0); c.rolle_waehlen(*p, slot, t); }
            ueberall_gleich(&c);
            assert_eq!(innen(&c), vor, "{skala:?}");
            let nachher = c.gesamt_elf(&xi);
            assert!(nachher.iter().any(|g| g.posten(Posten::Rolle) < 0) && nachher.iter().zip(&vorher).all(|(a, b)| a.wert <= b.wert), "{skala:?}");
            c.formation_wechseln((c.formation + 1) % crate::world::FORMATIONS.len(), 0.0);
            ueberall_gleich(&c);
        }
        setzen(Skala::Fl27);
    }
    /// What another position costs is an item of its own: none on his main position, the usual points on one he plays fully, more on a
    /// strange one, most for a man of the field in goal.
    #[test]
    fn posten_der_position() {
        let mut w = crate::world::testwelt(3);
        let i = w.players.iter().position(|p| p.pos == "CF").unwrap(); // roh
        let p = &mut w.players[i];
        p.attrs = vec![80.0; 25];
        p.pp = vec![0; 13];
        p.pp[crate::pesdb::pos_index("SS") as usize] = 2; // roh
        p.profil.typ.clear();
        (p.form, p.morale, p.fit, p.ps.an, p.ps.dyn_z, p.ps.eingew) = (0.0, 50.0, 100.0, false, 0.0, 0.0);
        for skala in SKALEN {
            setzen(skala);
            for (slot, kostet) in [("CF", 0), ("SS", 4), ("CB", 11), ("GK", 40)] { // roh
                let g = auf(&w, i, slot, None, 0.0);
                stimmt(&g);
                assert_eq!((g.tag(), g.posten(Posten::Platz) as f32), (0, g.wert - g.basis), "{skala:?} {slot}: nothing but the place");
                if skala == Skala::CalcioM { assert!(g.posten(Posten::Platz) <= -kostet, "{slot}: {g:?}"); }
                match g.platz_text() {
                    None => assert_eq!(g.text(), crate::tf!("ui.gesamt.basis", format!("{:.0}", g.basis))),
                    Some(t) => assert!(slot != "CF" && t.contains(pos_de("CF")) && t.contains(pos_de(slot)) && g.text().ends_with(&t), "{t}"), // roh
                }
            }
        }
        setzen(Skala::Fl27);
    }
    /// The mouse text as Fabian wants it, and whole points that always make up the number, also at the top of the scale.
    #[test]
    fn hinweis_geht_auf() {
        let g = Gesamt { wert: 81.0, basis: 85.0, slot: "RB".into(), haupt: "AMF".into(), rolle: None, posten: [-7, 0, 2, 1, 0, 0, 0, 0, 0, 0] }; // roh
        let t = crate::inhalt::t;
        assert_eq!(g.text(), [crate::tf!("ui.gesamt.basis", "85"), crate::tf!("ui.gesamt.platz", pos_de("AMF"), pos_de("RB"), "−7"), format!("+2 {}", t("ui.gesamt.moral")), format!("+1 {}", t("ui.gesamt.form"))].join(", ")); // roh
        assert_eq!(g.tag(), 3);
        for k in 0..200 {
            let roh: [f32; ANZAHL] = std::array::from_fn(|i| if (k + i) % 3 == 0 { 0.0 } else { ((k * 37 + i * 53) % 90) as f32 / 10.0 - 4.5 });
            let summe = roh.iter().sum::<f32>().round() as i32;
            let n = ganze_punkte(&roh, summe);
            assert_eq!(n.iter().sum::<i32>(), summe);
            assert!((0..ANZAHL).all(|i| (n[i] as f32 - roh[i]).abs() < 1.5 && (roh[i] != 0.0 || n[i] == 0)), "{roh:?} {n:?}");
        }
        let mut w = crate::world::testwelt(3);
        let p = &mut w.players[0];
        (p.attrs, p.form, p.morale, p.fit) = (vec![99.0; 25], 8.0, 95.0, 100.0);
        for skala in SKALEN {
            setzen(skala);
            let g = auf(&w, 0, &w.players[0].pos.clone(), None, 0.0);
            stimmt(&g);
            assert!(g.wert == 99.0 && g.posten(Posten::Grenze) < 0, "{skala:?} {g:?}");
        }
        setzen(Skala::Fl27);
    }
    /// While a page is drawn the eleven is kept, but nothing old is ever shown: after every change that a click or a day can bring, each of our
    /// players has at once the number worked out afresh. After the frame nothing is kept.
    #[test]
    fn im_bild_nie_veraltet() {
        let mut c = karriere();
        setzen(Skala::CalcioM);
        type Schritt = fn(&mut Career);
        let schritte: [(&str, Schritt); 11] = [
            ("nothing", |_| ()),
            ("two men swapped", |c| c.xi.swap(2, 10)),
            ("a role", |c| { let (slot, p, _) = c.current_xi()[9].clone(); let t = wertung::typen_passung(&c.world.players[p], &slot).last().map(|x| x.0); c.rolle_waehlen(p, &slot, t); }),
            ("a substitute for a starter", |c| { let q = c.squad().into_iter().find(|p| !c.xi.contains(p) && c.world.players[*p].pos != "GK").unwrap(); c.xi[5] = q; }), // roh
            ("another formation", |c| c.formation_wechseln((c.formation + 1) % crate::world::FORMATIONS.len(), 0.0)),
            ("a starter injured", |c| { let p = c.xi[4]; c.world.players[p].inj = 20; }),
            ("a starter banned", |c| { let p = c.xi[6]; c.world.players[p].susp = 1; }),
            ("form, morale and fitness", |c| for p in c.squad() { let pl = &mut c.world.players[p]; (pl.form, pl.morale, pl.fit) = (-pl.form, 100.0 - pl.morale, 70.0); }),
            ("a new man", |c| { let (id, heute) = (c.world.players[c.xi[3]].id, c.abs()); c.world.eingespielt.ab.insert(id, heute); }),
            ("days later", |c| c.world.day += 30),
            ("another scale", |_| setzen(Skala::Untere)),
        ];
        // what they must be, without asking `elf_platz`
        let frisch = |c: &Career| -> Vec<Gesamt> {
            let xi = c.current_xi();
            let elf = c.gesamt_elf(&xi);
            c.squad().into_iter().map(|p| xi.iter().position(|x| x.1 == p).map_or_else(|| auf(&c.world, p, &c.world.players[p].pos, None, 0.0), |i| elf[i].clone())).collect()
        };
        bild(|| for (was, schritt) in schritte {
            let vor = (c.current_xi(), frisch(&c));
            schritt(&mut c);
            let soll = frisch(&c);
            assert!(["nothing", "days later"].contains(&was) || vor != (c.current_xi(), soll.clone()), "{was}: moves the eleven or a number");
            assert_eq!(c.squad().into_iter().map(|p| c.gesamt(p)).collect::<Vec<_>>(), soll, "{was}");
            assert!(BILD.with(|b| b.borrow().as_ref().is_some_and(|m| m.0 == Some(c.elf_abdruck()))), "{was}: kept for the next player");
        });
        assert!(BILD.with(|b| b.borrow().is_none()));
        setzen(Skala::Fl27);
    }
    /// Our own lists take the overall from here, never the base or another number straight from `wertung`.
    #[test]
    fn listen_nehmen_den_einen_wert() {
        for (name, text) in [("kader", include_str!("pages/kader.rs")), ("training", include_str!("pages/training.rs")), ("verhandlungen", include_str!("pages/verhandlungen.rs")), ("medizin", include_str!("pages/medizin.rs")),
            ("live", include_str!("pages/live.rs")), ("farm", include_str!("farm.rs")), ("seiten_farm", include_str!("seiten_farm.rs")), ("handy", include_str!("handy/ansicht.rs"))] {
            assert_eq!(text.lines().find(|z| ["wertung::anzeige(", "wertung::karte", "wertung::im_spiel("].iter().any(|x| z.contains(x))), None, "{name}");
        }
    }
}
