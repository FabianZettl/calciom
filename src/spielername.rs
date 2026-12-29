//! Short names of players on the screen (Fabian 29.12.: "Jr" for Vini Jr., "Jae" for Kim Min Jae). One rule for every
//! place that has no room for the full name; the order of the words was checked on the game's own databases.
//! Matching names (livestart.rs, sofifa.rs) has its own rules; the shirt name of a generated player is built on this one
//! (pesdb::trikotname_kurz).
use crate::ui::Ui;
use crate::world::Player;

/// Words at the end that are no name of their own: the word before stays with them ("Vini Jr.").
const ZUSATZ: [&str; 11] = ["jr", "jnr", "junior", "júnior", "sr", "snr", "filho", "neto", "ii", "iii", "iv"]; // roh
/// Words a surname starts with ("van Dijk", "Al Ghamdi", "Mac Allister").
const PARTIKEL: [&str; 47] = ["al", "el", "de", "van", "von", "zu", "di", "da", "le", "la", "lo", "del", "della", "dalla", "dal", "do", "dos", "das", "du", "des", // roh
    "den", "der", "los", "las", "ter", "ten", "te", "st", "san", "santa", "mac", "mc", "ben", "bin", "abu", "abou", "abo", "bou", "bani", "ait", "aït", "haj", "ould", "abd", "abdul", "abdel", "'t"]; // roh
/// Particles that are first names at the start of a name ("Ben Fox", "Abu Kamara").
const AUCH_VORNAME: [&str; 10] = ["ben", "abu", "abou", "abo", "abdul", "abdel", "mac", "ten", "san", "santa"]; // roh
/// The most common Korean surnames: they tell "Min Jae Kim" from "Kim Min Jae".
const KOREANISCH: [&str; 5] = ["Kim", "Lee", "Park", "Choi", "Son"]; // roh

/// Surnames of China, Korea, Hong Kong, Macau and Taiwan as the packs spell them (read from all their players): a name
/// with one of them at either end is an East Asian one, "Jens Castrop" is not.
const FAMILIEN: &str = include_str!("../assets/familiennamen_ostasien.txt");
fn familie(w: &str) -> bool {
    static F: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    F.get_or_init(|| FAMILIEN.split_whitespace().collect()).contains(w)
}

fn ist(liste: &[&str], w: &str) -> bool { liste.contains(&w.trim_end_matches('.').to_lowercase().as_str()) }
fn zusatz(w: &str) -> bool { ist(&ZUSATZ, w) || w.ends_with('.') && w.chars().count() == 2 } // roh
/// An East Asian name of a player from China, Hong Kong, the Koreas, Macau or Taiwan (298 in the packs, which other
/// countries share): only the whole name tells who it is, and the surname mostly stands first. Known by the surname or
/// by the given name's hyphen; the nationality alone does not decide.
fn ostasiatisch(w: &[&str], nat: u16) -> bool {
    matches!(nat, 7 | 8 | 15 | 16 | 20 | 298) && [w.first(), w.last()].into_iter().flatten().any(|x| familie(x) || x.contains('-'))
}
/// Does the surname of an East Asian name stand last ("Gwang-won Kim")?
fn familie_hinten(w: &[&str]) -> bool {
    let (v, h) = (w[0], w[w.len() - 1]);
    !h.contains('-') && (v.contains('-') && !familie(v) || familie(h) && !familie(v) || KOREANISCH.contains(&h) && !KOREANISCH.contains(&v))
}

/// The short name, always the end of `name`: the surname with its particles and suffix; the whole name where a part of
/// it says nothing. `nat`: Player::nat, 0 unknown.
pub fn kurz(name: &str, nat: u16) -> &str {
    let name = name.trim();
    let w: Vec<&str> = name.split_whitespace().collect();
    let n = w.len();
    if n < 2 || ostasiatisch(&w, nat) { return name; }
    let ab = |i: usize| &name[w[i].as_ptr() as usize - name.as_ptr() as usize..];
    // Myanmar and Vietnam: known by the given names, "Nguyen Cong Phuong" is "Cong Phuong"
    if matches!(nat, 24 | 38) { return if n > 2 { ab(1) } else { name }; }
    ab(nachname(&w).0)
}
/// First and last word of the surname in a name that ends with it; from 0 when no first name stands before it.
fn nachname(w: &[&str]) -> (usize, usize) {
    let k = (0..w.len()).rev().find(|&i| !zusatz(w[i])).unwrap_or(0);
    if k == 0 || w[..k].iter().all(|x| ist(&PARTIKEL, x)) && !ist(&AUCH_VORNAME, w[0]) { return (0, k); }
    ((1..k).find(|&i| ist(&PARTIKEL, w[i])).unwrap_or(k), k)
}

/// A name in two parts in the order they are said, to put invented names together from: ("Virgil", "van Dijk"),
/// ("Kim", "Min-Jae"). None where there is no surname to give away ("Vini Jr.", "Pedro Neto", one word) or it stands
/// last where the others of the country have it first ("Gwang-won Kim").
pub fn vor_nach(name: &str, nat: u16) -> Option<(String, String)> {
    let w: Vec<&str> = name.split_whitespace().collect();
    if w.len() < 2 { return None; }
    if matches!(nat, 24 | 38) || ostasiatisch(&w, nat) {
        return (!zusatz(w[w.len() - 1]) && (matches!(nat, 24 | 38) || !familie_hinten(&w))).then(|| (w[0].to_string(), w[1..].join(" ")));
    }
    let (von, bis) = nachname(&w);
    (von > 0).then(|| (w[0].to_string(), w[von..=bis].join(" ")))
}

/// What his father is called: the family's name, "Vini" for Vini Jr.
pub fn vatername(name: &str, nat: u16) -> String {
    let w: Vec<&str> = name.split_whitespace().collect();
    if w.len() < 2 { return name.trim().to_string(); }
    if ostasiatisch(&w, nat) { return w[if familie_hinten(&w) { w.len() - 1 } else { 0 }].to_string(); }
    if matches!(nat, 24 | 38) { return if nat == 38 && w.len() > 2 { w[0].to_string() } else { kurz(name, nat).to_string() }; }
    let (von, bis) = nachname(&w);
    // a "Neto" is a grandson, and often it is the surname
    if w.get(bis + 1).is_some_and(|x| x.to_lowercase() == "neto") { kurz(name, nat).to_string() } else { w[von..=bis].join(" ") } // roh
}

/// A still shorter form for a narrow place: "Kim M. J.", "Vinícius Jr."; None where there is none.
pub(crate) fn eng(name: &str, nat: u16) -> Option<String> {
    let w: Vec<&str> = name.split_whitespace().collect();
    let (&erstes, &letztes) = (w.first()?, w.last()?);
    if !ostasiatisch(&w, nat) {
        let k = kurz(name, nat);
        return ["Júnior", "Junior"].iter().find_map(|j| k.strip_suffix(*j)).filter(|v| v.ends_with(' ')).map(|v| format!("{v}Jr.")); // roh
    }
    // two words without a hyphen are short enough ("Zhang Hongjiang")
    if w.len() < 2 || w.len() == 2 && !name.contains('-') { return None; }
    let kurze = |v: &[&str]| v.iter().flat_map(|x| x.split('-')).filter_map(|x| x.chars().next()).map(|c| format!("{}.", c.to_uppercase())).collect::<Vec<_>>().join(" ");
    Some(if familie_hinten(&w) { format!("{} {letztes}", kurze(&w[..w.len() - 1])) } else { format!("{erstes} {}", kurze(&w[1..])) })
}

/// The short name of `p` among `elf`: with the initial in front when another one there has the same.
pub fn in_elf<'a>(p: &Player, elf: impl IntoIterator<Item = &'a Player>) -> String {
    let k = p.kurz();
    let doppelt = elf.into_iter().any(|q| q.id != p.id && q.kurz() == k);
    match p.name.trim().chars().next().filter(|_| doppelt && k.len() < p.name.trim().len()) { Some(c) => format!("{c}. {k}"), None => k.to_string() }
}

/// `text` (the short name of `p`) in `platz` pixels: whole, else the narrow form, else cut.
pub fn passend(ui: &Ui, text: &str, p: &Player, groesse: f32, platz: f32) -> String {
    let passt = |s: &str| ui.measure_semi(s, groesse) <= platz;
    if passt(text) { return text.to_string(); }
    eng(&p.name, p.nat).filter(|e| passt(e)).unwrap_or_else(|| ui.fit(text, groesse, platz))
}

impl Player {
    pub fn kurz(&self) -> &str { kurz(&self.name, self.nat) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Names as they stand in the players' database of the packs (Player.bin; only "K. Mbappé" is made up), "ganz":
    /// the whole name.
    const NAMEN: &[(u16, &str, &str)] = &[
        // suffixes never alone
        (146, "Vini Jr.", "ganz"), (146, "Vinícius Júnior", "ganz"), (146, "Neymar Jr", "ganz"), (146, "Carlos Júnior", "ganz"), (146, "Mauro Júnior", "ganz"),
        (146, "Anderson Junior", "ganz"), (146, "Aldo Filho", "ganz"), (146, "Guilherme Neto", "ganz"), (146, "Luiz II", "ganz"), (115, "José Jáquez Jr.", "Jáquez Jr."),
        (133, "Ross Russell Jr.", "Russell Jr."), (135, "Earl Edwards Jr.", "Edwards Jr."), (106, "Christopher Rahming JR", "Rahming JR"), (13, "Ojay Dabao III", "Dabao III"), (115, "Junior Firpo", "Firpo"),
        // China, Korea, Hong Kong, Macau, Taiwan: the whole name, whichever end the surname stands at
        (16, "Kim Min Jae", "ganz"), (16, "Kim Min-Jae", "ganz"), (16, "Son Heung-Min", "ganz"), (16, "Lee Kang-In", "ganz"), (16, "Hwang Hee-Chan", "ganz"), (16, "Gwang-won Kim", "ganz"),
        (16, "Kwon Hyeok Kyu", "ganz"), (15, "Choe Ju Song", "ganz"), (15, "An Il-Bom", "ganz"), (7, "Wu Lei", "ganz"), (7, "Yan Junling", "ganz"), (7, "Baoxuan Chen", "ganz"), (7, "Alkut", "ganz"),
        (8, "Chan Siu Kwan", "ganz"), (8, "Chi-Lok Lau", "ganz"), (20, "Kuok Chon In", "ganz"), (298, "Chen Wei-jen", "ganz"), (298, "Andrea Josan", "Josan"),
        (298, "Andrea Chun-yao", "ganz"), (7, "Yang Yun", "ganz"), (7, "Jiahao Liang", "ganz"), (20, "Ieong Chi Hin", "ganz"), (16, "Je-Gal Jae-Min", "ganz"), (15, "Om Chol-Song", "ganz"),
        // western and Uyghur names there as everywhere
        (16, "Jens Castrop", "Castrop"), (8, "Matt Orr", "Orr"), (8, "Everton Camargo", "Camargo"), (20, "Mariano da Luz", "da Luz"), (7, "Tyias Browning", "Browning"), (7, "Behram Abduweli", "Abduweli"),
        // Vietnam and Myanmar: the given names; Japan: the surname, it stands last
        (38, "Nguyen Cong Phuong", "Cong Phuong"), (38, "Do Duy Manh", "Duy Manh"), (38, "Bui Hoang Viet Anh", "Hoang Viet Anh"), (38, "Tran Vuong", "ganz"), (24, "Kyaw Min Oo", "Min Oo"), (24, "Paing Zin", "ganz"),
        (13, "Kaoru Mitoma", "Mitoma"), (13, "Takefusa Kubo", "Kubo"), (13, "Wataru Endo", "Endo"), (13, "Joel Chima Fujita", "Fujita"),
        // particles stay with the surname
        (0, "Virgil van Dijk", "van Dijk"), (0, "Robin Van Persie", "Van Persie"), (0, "Luc van der Graaf", "van der Graaf"), (0, "Omar de la Cruz", "de la Cruz"), (0, "Marco Di Cesare", "Di Cesare"),
        (0, "Nelson da Luz", "da Luz"), (0, "Luís dos Santos", "dos Santos"), (0, "Raphael da Silva Correia", "da Silva Correia"), (0, "Kévin Le Corvaisier", "Le Corvaisier"), (0, "Salvatore La Vardera", "La Vardera"),
        (0, "Romain Del Castillo", "Del Castillo"), (0, "Souffian El Karouani", "El Karouani"), (31, "Faisal Al Ghamdi", "Al Ghamdi"), (31, "Abdulaziz Al-Barrak", "Al-Barrak"), (28, "Gassan Abu Hammad", "Abu Hammad"),
        (0, "Youssef Ben Ammar", "Ben Ammar"), (0, "Rayan Aït Nouri", "Aït Nouri"), (0, "Malik St. Prix", "St. Prix"), (0, "Alexis Mac Allister", "Mac Allister"), (0, "Mohamed Abdel Rahman", "Abdel Rahman"),
        (0, "Di María", "ganz"), (0, "Van Der Sar", "ganz"), (0, "Ben Fox", "Fox"), (0, "Abu Kamara", "Kamara"), (0, "St. Derrick Pryce", "Pryce"),
        // one word, initials, the ordinary name
        (146, "Vinicius", "ganz"), (0, "H. Van Crombrugge", "Van Crombrugge"), (0, "J. Marshall-Rutty", "Marshall-Rutty"), (0, "Phitiwat S.", "ganz"), (0, "Antonis Nikopolidis", "Nikopolidis"),
        (0, "Ben Brereton Díaz", "Díaz"), (212, "Péter Váradi", "Váradi"), (0, "K. Mbappé", "Mbappé"),
    ];

    #[test]
    fn kurznamen_echter_spieler() {
        assert!(NAMEN.len() >= 60);
        for &(nat, name, soll) in NAMEN {
            let k = kurz(name, nat);
            assert_eq!(k, if soll == "ganz" { name } else { soll }, "{name}");
            assert!(name.ends_with(k) && !k.is_empty() && !zusatz(k), "{name}: {k}");
        }
        for leer in ["", "  "] { assert_eq!((kurz(leer, 16), eng(leer, 16)), ("", None)); }
        assert_eq!(kurz("  Virgil  van Dijk ", 0), "van Dijk");
        assert_eq!(kurz("Jr.", 0), "Jr.", "nothing else there");
    }
    #[test]
    fn enge_form() {
        for (nat, name, soll) in [(16, "Kim Min Jae", Some("Kim M. J.")), (16, "Kim Min-Jae", Some("Kim M. J.")), (16, "Min Jae Kim", Some("M. J. Kim")), (16, "Gwang-won Kim", Some("G. W. Kim")),
            (8, "Chan Siu Kwan", Some("Chan S. K.")), (7, "Wu Lei", None), (16, "Jens Castrop", None), (16, "Je-Gal Jae-Min", Some("Je-Gal J. M.")), (146, "Vinícius Júnior", Some("Vinícius Jr.")), (146, "Vini Jr.", None), (0, "Kai Havertz", None)] {
            assert_eq!(eng(name, nat).as_deref(), soll, "{name}");
        }
    }
    /// Parts for invented names: no suffix as a surname, particles stay with it.
    #[test]
    fn teile_fuer_erfundene_namen() {
        for (nat, name, soll) in [(0, "Virgil van Dijk", Some(("Virgil", "van Dijk"))), (133, "Ross Russell Jr.", Some(("Ross", "Russell"))), (16, "Kim Min-Jae", Some(("Kim", "Min-Jae"))), (16, "Kim Min Jae", Some(("Kim", "Min Jae"))),
            (38, "Nguyen Cong Phuong", Some(("Nguyen", "Cong Phuong"))), (16, "Jens Castrop", Some(("Jens", "Castrop"))), (16, "Gwang-won Kim", None), (24, "Pyae Phyo Aung II", None), (146, "Vini Jr.", None), (146, "Carlos Júnior", None),
            (146, "Guilherme Neto", None), (0, "Di María", None), (146, "Vinicius", None), (0, "", None)] {
            assert_eq!(vor_nach(name, nat), soll.map(|(v, n)| (v.to_string(), n.to_string())), "{name}");
        }
        let mut w = crate::world::testwelt(7);
        for (i, p) in w.players.iter_mut().enumerate() { if i % 2 == 0 { p.name = format!("Vorname{i} Júnior"); } else { p.name = format!("Vorname{i} van Nach{i}"); } }
        let mut c = crate::game::Career::new(w, 0, "Test");
        for cl in c.world.clubs.iter_mut() { cl.trainer = None; cl.manager.clear(); }
        c.world.trainernamen_vergeben();
        assert!(c.world.clubs.iter().all(|x| x.manager.contains(" van Nach")), "{:?}", c.world.clubs.iter().map(|x| &x.manager).take(5).collect::<Vec<_>>());
        let (_, nach) = c.namen_von(c.world.land_nat(c.league()));
        assert!(!nach.is_empty() && nach.iter().all(|n| n.starts_with("van Nach")));
    }
    #[test]
    fn name_des_vaters() {
        for (nat, name, soll) in [(146, "Vini Jr.", "Vini"), (115, "José Jáquez Jr.", "Jáquez"), (146, "Aldo Filho", "Aldo"), (0, "Pedro Neto", "Pedro Neto"), (0, "Virgil van Dijk", "van Dijk"),
            (16, "Kim Min Jae", "Kim"), (16, "Gwang-won Kim", "Kim"), (16, "Jens Castrop", "Castrop"), (38, "Nguyen Cong Phuong", "Nguyen"), (24, "Kyaw Min Oo", "Min Oo"), (146, "Vinicius", "Vinicius")] {
            assert_eq!(vatername(name, nat), soll, "{name}");
        }
    }
    /// Two of the same short name in one eleven get their initial, a whole name stays as it is.
    #[test]
    fn gleiche_namen_in_der_elf() {
        let w = crate::world::testwelt(7);
        let elf: Vec<Player> = [("Jordan Henderson", 0), ("Dean Henderson", 0), ("Virgil van Dijk", 0), ("Kim Min-Jae", 16), ("Vini Jr.", 146)].iter().zip(&w.players)
            .map(|(&(name, nat), p)| Player { name: name.into(), nat, ..p.clone() }).collect();
        let namen: Vec<String> = elf.iter().map(|p| in_elf(p, &elf)).collect();
        assert_eq!(namen, ["J. Henderson", "D. Henderson", "van Dijk", "Kim Min-Jae", "Vini Jr."]);
    }
}
