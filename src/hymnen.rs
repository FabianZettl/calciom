//! Menu anthems: on the day of an own match in one of the competitions below, its music loops on every career page,
//! faded in, until the match starts (FL27 or the simulation). Off with the switches of the group "hymnen" (schalter.rs).
//! Loading and fading happen in their own thread: decoding two minutes of ogg takes too long for a frame.
use crate::game::{Career, Wo};
use quad_snd::{AudioContext, PlaySoundParams, Sound};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

/// Competition (its key in Competition.bin), the feature that switches it, its piece in assets/musik.
type Zeile = (&'static str, &'static str, &'static [u8]);
static TABELLE: [Zeile; 5] = [
    ("UEFA_CHAMPIONS_LEAGUE", "hymnen_europa", include_bytes!("../assets/musik/champions-abend-menue.ogg")), // roh
    ("UEFA_EUROPE_LEAGUE", "hymnen_europa", include_bytes!("../assets/musik/europa-abend-menue.ogg")), // roh
    ("FL_UECL", "hymnen_europa", include_bytes!("../assets/musik/conference-abend-menue.ogg")), // roh
    ("GERMANY_D1_CUP", "hymnen_pokale", include_bytes!("../assets/musik/dfb-pokal-menue.ogg")), // roh
    ("ENGLAND_D1_CUP", "hymnen_pokale", include_bytes!("../assets/musik/fa-cup-menue.ogg")), // roh
];

/// The line of TABELLE for today's own match that is still to be played; None: another competition or switched off.
pub fn heute(c: &Career) -> Option<usize> {
    let Wo::Pokal(p) = c.today_match()?.0 else { return None }; // league days stay silent (Fabian 24.12.)
    TABELLE.iter().position(|(k, schalter, _)| *k == c.world.cups[p].key && c.feature(schalter))
}

/// Full loudness as a share of the sound setting (Fabian 24.12.: 75 %), seconds to fade in and out.
const LAUT: f32 = 0.75;
const EIN: f32 = 3.0;
const AUS: f32 = 2.5;

/// What sounds now and how far it is faded in (0…1). Another piece starts once the old one has faded out.
#[derive(Default)]
struct Blende { stueck: Option<usize>, pegel: f32 }
impl Blende {
    fn takt(&mut self, ziel: Option<usize>, dt: f32) {
        if self.stueck == ziel { self.pegel = if ziel.is_some() { (self.pegel + dt / EIN).min(1.0) } else { 0.0 }; return; }
        self.pegel = (self.pegel - dt / AUS).max(0.0);
        if self.pegel == 0.0 { self.stueck = ziel; }
    }
}

/// A piece sounds, also while it fades out: the person's own music (musik.rs) waits for it.
static LAEUFT: AtomicBool = AtomicBool::new(false);
pub fn laeuft() -> bool { LAEUFT.load(Ordering::Relaxed) }

#[derive(Default)]
pub struct Hymnen { tx: Option<Sender<(Option<usize>, f32)>>, gesendet: (Option<usize>, f32) }
impl Hymnen {
    /// Once per frame: the piece wanted now and the sound setting (0…1). The thread starts with the first piece.
    pub fn takt(&mut self, ziel: Option<usize>, regler: f32) {
        let neu = (ziel, regler * LAUT);
        if neu == self.gesendet || (ziel.is_none() && self.tx.is_none()) { return; }
        self.gesendet = neu;
        let tx = self.tx.get_or_insert_with(|| { let (tx, rx) = channel(); std::thread::spawn(move || spielen(rx)); tx });
        let _ = tx.send(neu);
    }
}

fn spielen(rx: Receiver<(Option<usize>, f32)>) {
    let ctx = AudioContext::new();
    let (mut ziel, mut laut) = (None, 0.0);
    let mut b = Blende::default();
    let mut ton: Option<Sound> = None;
    let mut zuletzt = Instant::now();
    loop {
        // nothing sounds and nothing is wanted: sleep until the next wish
        let ruhe = b.stueck.is_none() && ziel.is_none();
        match if ruhe { rx.recv().map_err(|_| RecvTimeoutError::Disconnected) } else { rx.recv_timeout(Duration::from_millis(20)) } {
            Ok(x) => { (ziel, laut) = x; if ruhe { zuletzt = Instant::now(); } }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let vorher = b.stueck;
        b.takt(ziel, zuletzt.elapsed().as_secs_f32());
        zuletzt = Instant::now();
        LAEUFT.store(b.stueck.is_some(), Ordering::Relaxed);
        if b.stueck != vorher {
            // only the piece that sounds stays decoded (about 40 MB)
            if let Some(t) = ton.take() { t.delete(&ctx); }
            ton = b.stueck.map(|i| Sound::load(&ctx, TABELLE[i].2));
            if let Some(t) = &ton { t.play(&ctx, PlaySoundParams { looped: true, volume: 0.0 }); }
            zuletzt = Instant::now(); // the fade starts after loading
        }
        if let Some(t) = &ton { t.set_volume(&ctx, b.pegel * laut); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Fixture;

    /// A career with one own match today, in the league or cup with this key.
    fn spieltag(key: &str) -> Career {
        let mut w = crate::world::testwelt(7);
        let liga = w.leagues.iter().position(|l| l.key == key).or_else(|| w.leagues.iter().position(|l| key.starts_with(l.key.trim_end_matches("LEAGUE")))).unwrap_or(4); // roh
        let own = w.leagues[liga].teams[0];
        w.cups.retain(|c| c.kind <= 3);
        let mut c = Career::new(w, own, "Test");
        let (day, gegner) = (c.world.day, c.world.leagues[liga].teams[1]);
        let l = c.league();
        for f in c.world.leagues[l].fixtures.iter_mut().filter(|f| f.day == day) { f.day += 1; }
        for x in c.world.cups.iter_mut().flat_map(|c| c.fx.iter_mut()).filter(|x| x.f.day == day) { x.f.day += 1; }
        let f = Fixture { day, h: own, a: gegner, hg: -1, ..c.world.leagues[l].fixtures[0] };
        if c.world.leagues[l].key == key { c.world.leagues[l].fixtures.push(f); }
        else {
            let p = c.world.cups.iter_mut().find(|p| p.key == key).unwrap_or_else(|| panic!("no cup {key}"));
            p.fx.push(crate::cups::CupFx { f, stage: 0, leg: 0, neutral: false, pens: None, et: false, remis: 0 });
        }
        assert!(c.today_match().is_some());
        c
    }

    #[test]
    fn jeder_wettbewerb_hat_seine_zeile_und_seinen_schalter() {
        for (i, (key, schalter, _)) in TABELLE.iter().enumerate() {
            let mut c = spieltag(key);
            assert_eq!(heute(&c), Some(i), "{key}");
            for (_, s, _) in &TABELLE { c.set_feature(s, s != schalter); }
            assert_eq!(heute(&c), None, "{key}: switched off");
            for (_, s, _) in &TABELLE { c.set_feature(s, s == schalter); }
            assert_eq!(heute(&c), Some(i), "{key}: the other switches do not matter");
        }
    }
    #[test]
    fn sonst_still() {
        for liga in ["GERMANY_D1_LEAGUE", "ENGLAND_D1_LEAGUE", "FL_011_LEAGUE", "SPAIN_D1_LEAGUE"] { assert_eq!(heute(&spieltag(liga)), None, "{liga}"); }
        // played: over for today
        let mut c = spieltag("UEFA_CHAMPIONS_LEAGUE");
        let Some((Wo::Pokal(p), i)) = c.today_match() else { panic!() };
        (c.world.cups[p].fx[i].f.hg, c.world.cups[p].fx[i].f.ag) = (2, 1);
        assert_eq!(heute(&c), None);
    }
    /// The cups' keys are unique: no league cup, EFL Trophy or supercup shares one with the national cup.
    #[test]
    fn pokalschluessel_eindeutig() {
        let w = crate::world::testwelt(7);
        for (key, ..) in &TABELLE {
            assert_eq!(w.cups.iter().filter(|c| c.kind <= 3 && c.key == *key).count(), 1, "{key}");
        }
        assert!(w.cups.iter().filter(|c| c.key == "GERMANY_D1_CUP" || c.key == "ENGLAND_D1_CUP").all(|c| !c.ist_supercup() && !c.lauf.as_ref().is_some_and(|l| l.ligapokal || l.trophy)));
    }
    #[test]
    fn ein_und_ausblenden() {
        let mut b = Blende::default();
        let mut lauf = |ziel, s: f32| { for _ in 0..(s * 50.0).round() as usize { b.takt(ziel, 0.02); } (b.stueck, (b.pegel * 100.0).round()) };
        assert_eq!(lauf(None, 1.0), (None, 0.0));
        lauf(Some(0), 0.02); // picks the piece
        assert_eq!(lauf(Some(0), 1.5), (Some(0), 50.0));
        assert_eq!(lauf(Some(0), 1.6), (Some(0), 100.0));
        assert_eq!(lauf(Some(0), 60.0), (Some(0), 100.0));
        assert_eq!(lauf(None, 1.25), (Some(0), 50.0));
        assert_eq!(lauf(Some(0), 0.3), (Some(0), 60.0), "wanted again while fading out: no restart");
        assert_eq!(lauf(None, 1.6), (None, 0.0));
        lauf(Some(0), 4.0);
        assert_eq!(lauf(Some(1), 1.25), (Some(0), 50.0), "the old piece fades out first");
        assert_eq!(lauf(Some(1), 4.5), (Some(1), 100.0));
    }
    /// Real playback through ALSA's default device, half a minute, every piece: a call never holds the frame up, the piece ends after its fade.
    /// Audible, unless ALSA_CONFIG_PATH names a silent device. cargo test -- --ignored hymnen
    #[test]
    #[ignore]
    fn wirklich_abspielen() {
        let mut h = Hymnen::default();
        let mut lauf = |ziel, s: f32| {
            let mut laengste = 0.0f32;
            for _ in 0..(s * 60.0) as usize {
                let t = Instant::now();
                h.takt(ziel, 0.6);
                laengste = laengste.max(t.elapsed().as_secs_f32() * 1000.0);
                std::thread::sleep(Duration::from_millis(16));
            }
            (laeuft(), laengste)
        };
        for i in 1..TABELLE.len() { assert!(lauf(Some(i), 5.0).0, "{}", TABELLE[i].0); }
        let (an, ein) = lauf(Some(0), 6.0);
        let (noch, _) = lauf(None, 1.5);
        let (aus, ab) = lauf(None, 3.5);
        println!("longest call: {ein:.2} ms at the start, {ab:.2} ms later");
        assert!(an && noch && !aus && ein < 5.0);
    }
}
