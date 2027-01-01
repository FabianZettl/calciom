// FL27-Anbindung (Modul-Paket "FL27-Anbindung", Stand 2026-11-20): memory reader for the live match statistics,
// pesdb container and PlayerAssignment writing, career LiveCPK, sider.ini, Sider presets and the match start via Lutris.
// Pure std + flate2/sha2/serde_json and the Coaching Zone library (Punkt 4), no crate:: imports: the read-only helper
// binary (src/bin/calciom-speicher.rs) includes it too.
#![allow(dead_code)]
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use pesm_coaching_zone as cz;

// ---------------------------------------------------------------- environment (§0)
pub const PREFIX: &str = crate::id("/mnt/GAMES/sp-football-life-2027");
/// The prefix before it was renamed (27.11.): the test guard knows both.
const PREFIX_ALT: &str = crate::id("/mnt/GAMES/sp-football-life-2026");
pub const WELT_ROOT: &str = "_FL26MyWorld";
pub const DIRECT_ROOT: &str = "CalcioM_DirectMatch";
pub const EXE: &str = "FL_2027.exe";

/// Tests that move the data folder or HOME (both one for the whole test run) or read them for long hold this.
#[cfg(test)]
pub static HOME_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// CalcioM's own data folder (log, chosen game folder): Windows %APPDATA%\calciom, else ~/.local/share/calciom;
/// tests and previews use their CALCIOM_KARRIEREN folder.
pub fn datenordner() -> PathBuf {
    if let Ok(d) = std::env::var("CALCIOM_KARRIEREN") { return PathBuf::from(d); }
    match std::env::var("APPDATA") {
        Ok(a) => neu_oder_alt(PathBuf::from(&a).join(crate::id("calciom")), PathBuf::from(a).join(concat!("pe", "sm"))),
        Err(_) => neu_oder_alt(heim().join(".local/share/calciom"), heim().join(concat!(".local/share/pe", "sm-rust"))), // roh
    }
}
fn heim() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }
/// The new folder, or the old one of PES M while it is still there and the new one is not (the move at the start
/// failed, e.g. a file of it open on Windows): old careers and settings are read where they are, nothing is copied.
pub fn neu_oder_alt(neu: PathBuf, alt: PathBuf) -> PathBuf { if !neu.exists() && alt.is_dir() { alt } else { neu } }
/// The careers folder (game::save_dir and the memory helper): next to the settings, old or new name as above.
pub fn karrieren_ordner() -> PathBuf {
    if let Ok(d) = std::env::var("CALCIOM_KARRIEREN") { return PathBuf::from(d); }
    if let Some(d) = windows_daten() {
        let neu = d.join(crate::id("karrieren"));
        if neu.is_dir() { return neu; }
        // the old folder could not be moved (another drive): it is used where it is
        if let Some(alt) = std::fs::read_to_string(d.join(crate::id("karrieren.txt"))).ok().map(|t| PathBuf::from(t.trim())).filter(|p| p.is_dir()) { return alt; }
        return neu;
    }
    neu_oder_alt(heim().join(".local/share/calciom"), heim().join(concat!(".local/share/pe", "sm-rust"))).join(crate::id("karrieren")) // roh
}
static GEWAEHLT: std::sync::Mutex<Option<Option<PathBuf>>> = std::sync::Mutex::new(None);
/// The game folder the person chose (beta 23.11.: the search did not find every install), kept in spielordner.txt.
fn gewaehlt() -> Option<PathBuf> {
    GEWAEHLT.lock().unwrap().get_or_insert_with(|| std::fs::read_to_string(datenordner().join("spielordner.txt")).ok().map(|s| PathBuf::from(s.trim())).filter(|p| p.join("SiderAddons").is_dir())).clone() // roh
}
pub fn spielordner_setzen(p: &Path) {
    let _ = std::fs::create_dir_all(datenordner());
    let _ = std::fs::write(datenordner().join("spielordner.txt"), p.display().to_string()); // roh
    *GEWAEHLT.lock().unwrap() = Some(Some(p.to_path_buf()));
}
/// From any path the person pastes or picks (game folder, SiderAddons, livecpk or a world): the game folder.
pub fn spielordner_aus(p: &Path) -> Option<PathBuf> {
    p.ancestors().find(|a| a.join("SiderAddons").join("livecpk").is_dir()).map(Path::to_path_buf) // roh
}
/// Start of the dialog scripts: PowerShell answers in the console's code page unless told otherwise, which breaks paths with ü or č.
#[cfg(windows)]
const DIALOG_KOPF: &str = "[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false; Add-Type -AssemblyName System.Windows.Forms;"; // roh
/// The system's file dialog for a PNG picture in the background (manager photo); None when cancelled.
pub fn bild_dialog() -> std::sync::mpsc::Receiver<Option<PathBuf>> { datei_dialog(true) }
/// The system's file dialog in the background: a PNG picture, or (`png` false) any file such as a Master League save.
pub fn datei_dialog(png: bool) -> std::sync::mpsc::Receiver<Option<PathBuf>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let (win, zen, kde) = if png { ("PNG|*.png", "--file-filter=*.png", "*.png") } else { ("*|*.*", "--file-filter=*", "*") }; // roh
        #[cfg(windows)]
        let aus = still(std::process::Command::new("powershell").args(["-NoProfile", "-STA", "-Command", &format!("{DIALOG_KOPF} $f = New-Object System.Windows.Forms.OpenFileDialog; $f.Filter = '{win}'; if ($f.ShowDialog((New-Object System.Windows.Forms.Form -Property @{{TopMost=$true}})) -eq 'OK') {{ $f.FileName }}")])).output(); // roh
        #[cfg(not(windows))]
        let aus = { let _ = win; std::process::Command::new("zenity").args(["--file-selection", zen]).output().or_else(|_| std::process::Command::new("kdialog").args(["--getopenfilename", ".", kde]).output()) }; // roh
        let _ = tx.send(aus.ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty()).map(PathBuf::from));
    });
    rx
}
/// The system's folder dialog in the background (Windows: PowerShell, in front of every window; Linux: zenity or kdialog); None when cancelled.
pub fn ordner_dialog(titel: &'static str) -> std::sync::mpsc::Receiver<Option<PathBuf>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        #[cfg(windows)]
        let aus = still(std::process::Command::new("powershell").args(["-NoProfile", "-STA", "-Command", &format!("{DIALOG_KOPF} $f = New-Object System.Windows.Forms.FolderBrowserDialog; $f.Description = '{titel}'; if ($f.ShowDialog((New-Object System.Windows.Forms.Form -Property @{{TopMost=$true}})) -eq 'OK') {{ $f.SelectedPath }}")])).output(); // roh
        #[cfg(not(windows))]
        let aus = { let _ = titel; std::process::Command::new("zenity") }.args(["--file-selection", "--directory"]).output().or_else(|_| std::process::Command::new("kdialog").arg("--getexistingdirectory").output()); // roh
        let p = aus.ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty()).map(PathBuf::from);
        let _ = tx.send(p);
    });
    rx
}
/// Game folder G (CALCIOM_FL27_SPIEL overrides it, for tests).
pub fn spielordner() -> PathBuf {
    if let Ok(p) = std::env::var("CALCIOM_FL27_SPIEL") { return PathBuf::from(p); }
    if let Some(p) = gewaehlt() { return p; }
    #[cfg(windows)]
    { static ORT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new(); return ORT.get_or_init(spielordner_suchen).clone(); }
    #[allow(unreachable_code)]
    PathBuf::from(PREFIX).join(crate::inhalt::t("ui.fl27.drive_c_games_sp_football"))
}
/// Windows: the FL27 install next to CalcioM (any folder above it), else on any drive under the usual places.
#[cfg(windows)]
fn spielordner_suchen() -> PathBuf {
    const NAME: &str = "SP Football Life 2027"; // roh
    let passt = |d: &Path| d.join(EXE).is_file();
    let neben = std::env::current_exe().ok().into_iter().flat_map(|e| e.ancestors().skip(1).map(Path::to_path_buf).collect::<Vec<_>>());
    for d in neben { for k in [d.clone(), d.join(NAME), d.join(crate::id("Games")).join(NAME)] { if passt(&k) { return k; } } }
    for lw in b'C'..=b'Z' {
        let root = PathBuf::from(format!("{}:\\", lw as char));
        if !root.is_dir() { continue; }
        for k in [root.join(NAME), root.join(crate::id("Games")).join(NAME), root.join("Program Files (x86)").join(NAME), root.join("Program Files").join(NAME)] { if passt(&k) { return k; } } // roh
        // one level deeper: X:\<any folder>\SP Football Life 2027
        for e in std::fs::read_dir(&root).into_iter().flatten().flatten() { let k = e.path().join(NAME); if passt(&k) { return k; } }
    }
    PathBuf::from("C:\\Games").join(NAME)
}
pub fn sider() -> PathBuf { spielordner().join(crate::id("SiderAddons")) }
pub fn welt_ordner(s: &Path) -> PathBuf { s.join(crate::id("livecpk")).join(WELT_ROOT) }

/// Career CPK name (Übergabe Daten und Datenbank §8.1): "CalcioM" + club name (accents dropped, ASCII letters and digits,
/// at most 30) + the first number free in the livecpk folder and not `vergeben` to another career.
pub fn cpk_name(club: &str, livecpk: &Path, vergeben: &[String]) -> String {
    let base: String = club.chars().filter_map(|c| {
        let b = match c { 'ä' | 'á' | 'à' | 'â' | 'ã' | 'å' => 'a', 'Ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Å' => 'A', 'ö' | 'ó' | 'ò' | 'ô' | 'õ' | 'ø' => 'o', 'Ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ø' => 'O',
            'ü' | 'ú' | 'ù' | 'û' => 'u', 'Ü' | 'Ú' | 'Ù' | 'Û' => 'U', 'é' | 'è' | 'ê' | 'ë' => 'e', 'É' | 'È' | 'Ê' | 'Ë' => 'E', 'í' | 'ì' | 'î' | 'ï' | 'ı' => 'i', 'Í' | 'Ì' | 'Î' | 'Ï' | 'İ' => 'I',
            'ñ' => 'n', 'Ñ' => 'N', 'ç' => 'c', 'Ç' => 'C', 'ş' | 'š' => 's', 'Ş' | 'Š' => 'S', 'ğ' => 'g', 'Ğ' => 'G', 'ž' => 'z', 'Ž' => 'Z', 'č' | 'ć' => 'c', 'Č' | 'Ć' => 'C', x => x };
        b.is_ascii_alphanumeric().then_some(b)
    }).take(30).collect();
    (1..1000).map(|n| format!("CalcioM{base}{n:02}")).find(|n| !livecpk.join(n).exists() && !vergeben.contains(n)).unwrap_or_else(|| format!("CalcioM{base}999"))
}

/// Our own career folders: those from before the rename (26.11.2026) start with the old short name, new ones with CalcioM.
pub fn eigener_cpk(n: &str) -> bool { let n = n.to_ascii_lowercase(); n.starts_with(crate::id("pesm")) || n.starts_with(crate::id("calciom")) }
/// Our marker in other mods' Lua files: installs from before the rename carry the old name.
pub fn von_uns(t: &str) -> bool { t.contains(concat!("PES", " M")) || t.contains("CalcioM") }

/// First start after the rename to CalcioM (26.11.2026): the old data folders move to the new names, so careers,
/// log, chosen game folder and picture cache stay. On Linux the old name stays as a link to the new folder (an older
/// build still finds everything). Nothing happens when the new folder already exists or a test folder is set.
pub fn umzug() {
    if std::env::var(crate::id("CALCIOM_KARRIEREN")).is_ok() { return; }
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()));
    let mut paare = vec![(home.join(concat!(".local/share/pesm", "-rust")), home.join(".local/share/calciom"))];
    if let Ok(a) = std::env::var("APPDATA") { paare.push((PathBuf::from(&a).join(concat!("pe", "sm")), PathBuf::from(a).join("calciom"))); }
    let cache = std::env::var("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|_| home.join(crate::id(".cache")));
    paare.push((cache.join(concat!("pe", "sm")), cache.join("calciom")));
    for (alt, neu) in paare { umziehen(&alt, &neu); }
    if let Some(d) = windows_daten() { karrieren_windows(&d, &alte_karrieren_orte()); }
    let d = datenordner();
    umziehen(&d.join(concat!("pesm", ".log")), &d.join("calciom.log"));
}
/// Windows without HOME (the usual case): the careers live in %APPDATA%\calciom\karrieren next to the settings.
/// Up to 1.0.1 they were built from HOME and so landed in .local\share\calciom\karrieren inside the folder CalcioM was
/// started from; a new version unpacked into its own folder found none (Discord 03.12.: "can't continue my career after
/// updating"). Windows with HOME set (e.g. Git Bash) keeps the old place.
fn windows_daten() -> Option<PathBuf> {
    if std::env::var_os("HOME").is_some() || std::env::var_os("APPDATA").is_none() { return None; }
    Some(datenordner())
}
/// Where old Windows careers can be: in the start folder, next to calciom.exe and in the folders beside it (each
/// version unpacks into its own folder calciom-v…-windows-x86_64).
fn alte_karrieren_orte() -> Vec<PathBuf> {
    let mut basis = vec![];
    if let Ok(c) = std::env::current_dir() { basis.push(c); }
    if let Some(exe) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        if let Some(eltern) = exe.parent() {
            if let Ok(rd) = std::fs::read_dir(eltern) { basis.extend(rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir())); }
        }
        basis.push(exe);
    }
    let mut v: Vec<PathBuf> = vec![];
    for b in basis {
        for n in [".local/share/calciom/karrieren", concat!(".local/share/pe", "sm-rust/karrieren")] { // roh
            let p = b.join(n);
            if p.is_dir() && !v.contains(&p) { v.push(p); }
        }
    }
    v
}
/// Once, when `d`\karrieren does not exist yet: the old careers folder with the newest save moves there (with the
/// interface size beside it). On another drive the move fails; then karrieren.txt names the old folder and it stays in use.
pub fn karrieren_windows(d: &Path, orte: &[PathBuf]) -> Option<PathBuf> {
    let neu = d.join(crate::id("karrieren"));
    if neu.exists() || d.join(crate::id("karrieren.txt")).exists() { return None; }
    let juengste = |p: &PathBuf| std::fs::read_dir(p).ok().and_then(|rd| rd.filter_map(|e| e.ok()).filter(|e| e.path().extension().is_some_and(|x| x == "json")).filter_map(|e| e.metadata().ok()?.modified().ok()).max());
    let alt = orte.iter().filter_map(|p| Some((juengste(p)?, p))).max_by_key(|x| x.0).map(|x| x.1.clone())?;
    let _ = std::fs::create_dir_all(d);
    if let Some(sk) = alt.parent().map(|p| p.join(crate::id("skala.txt"))).filter(|p| p.exists()) {
        if !d.join(crate::id("skala.txt")).exists() { let _ = std::fs::copy(sk, d.join(crate::id("skala.txt"))); }
    }
    if std::fs::rename(&alt, &neu).is_ok() {
        log(&format!("Karrieren umgezogen: {} -> {}", alt.display(), neu.display())); // roh
        return Some(neu);
    }
    let _ = std::fs::write(d.join(crate::id("karrieren.txt")), alt.display().to_string());
    log(&format!("Karrieren bleiben in {} (Umzug nicht möglich)", alt.display())); // roh
    Some(alt)
}
fn umziehen(alt: &Path, neu: &Path) {
    if neu.exists() || !alt.exists() || alt.is_symlink() { return; }
    if std::fs::rename(alt, neu).is_ok() && neu.is_dir() {
        #[cfg(unix)] let _ = std::os::unix::fs::symlink(neu, alt);
    }
}

/// The old direct start in the game folder (before the rename): its folder, module and flow files go, its sider.ini
/// lines are switched off with ";". The caller sets up the new names right after, so nothing runs twice.
pub fn alte_namen_weg(s: &Path) -> Result<(), String> {
    let (root, modul) = (concat!("PE", "SM_DirectMatch"), concat!("pesm", "_direktmatch.lua"));
    if std::fs::read_to_string(s.join("sider.ini")).is_ok_and(|t| alte_zeilen_aus(&t, root, modul) != t) {
        sider_ini_anwenden(s, s, |t| Ok(alte_zeilen_aus(t, root, modul)))?;
    }
    let _ = std::fs::remove_dir_all(s.join(crate::id("livecpk")).join(root));
    let _ = std::fs::remove_file(s.join(crate::id("modules")).join(modul));
    let _ = std::fs::remove_dir_all(s.join(crate::id("content")).join(concat!("pesm", "-direktmatch")));
    Ok(())
}
fn alte_zeilen_aus(t: &str, root: &str, modul: &str) -> String {
    t.split_inclusive('\n').map(|l| {
        let r = l.trim_start();
        let alt = !r.starts_with(';') && !r.starts_with('#') && (r.contains(&format!("\\livecpk\\{root}\"")) || (r.starts_with("lua.module") && r.contains(&format!("\"{modul}\""))));
        if alt { format!("{};{r}", indent_of(l)) } else { l.to_string() }
    }).collect()
}

/// Tests with the real world: a missing world folder fails the test, unless CALCIOM_OHNE_SPIEL=1 says on purpose that
/// they run without the game (then they are reported as skipped, never silently green).
#[cfg(test)]
pub fn echte_welt(p: &Path) -> bool {
    if p.exists() { return true; }
    if std::env::var("CALCIOM_OHNE_SPIEL").is_ok() { eprintln!("ÜBERSPRUNGEN (CALCIOM_OHNE_SPIEL): {} fehlt", p.display()); return false; }
    panic!("Welt-Ordner fehlt: {}. Ohne das Spiel mit CALCIOM_OHNE_SPIEL=1 testen, dann werden diese Tests als übersprungen gemeldet.", p.display());
}

// ---------------------------------------------------------------- files
pub fn sha256_hex(b: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}
pub fn sha_file(p: &Path) -> Result<String, String> { std::fs::read(p).map(|b| sha256_hex(&b)).map_err(|e| format!("{}: {e}", p.display())) }

/// Atomic write (temp file + rename), then read back and compare.
/// Test mode (cargo test, --screenshot, --self-test, --start-test): never the real FL27 process, never the real game folder.
pub fn testmodus() -> bool { cfg!(test) || std::env::var_os("CALCIOM_TESTMODUS").is_some() }
/// Guard: in test mode, writing or deleting below the real game prefix aborts.
pub fn wache(p: &Path) {
    if testmodus() && (p.starts_with(PREFIX) || p.starts_with(PREFIX_ALT)) { panic!("Testmodus: CalcioM würde in den echten Spielordner schreiben: {}", p.display()); }
}
pub fn atomic_write(p: &Path, b: &[u8]) -> Result<(), String> {
    wache(p);
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?; }
    let tmp = p.with_extension(format!("{}.calciom-tmp", p.extension().and_then(|e| e.to_str()).unwrap_or("")));
    std::fs::write(&tmp, b).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, p).map_err(|e| format!("{}: {e}", p.display()))?;
    match std::fs::read(p) { Ok(back) if back == b => Ok(()), _ => Err(crate::tf!("fl.nicht_gleich", p.display())) }
}

/// Progress of the long career-start steps for the loading bar (beta 23.11.: Windows showed "Not Responding" while
/// ~46 000 Megapack files were copied and hashed in the foreground): phase (0 counting, 1 copying, 2 checking,
/// 3 career database), files done, files in all.
pub static FORT_PHASE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static FORT_FERTIG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static FORT_GESAMT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// The phases around the backup: reading the world, building the career, playing the season so far, the first save.
pub const FORT_WELT: usize = 4;
pub const FORT_AUFBAU: usize = 5;
pub const FORT_TAGE: usize = 6;
pub const FORT_SPEICHERN: usize = 7;
pub fn fort(phase: usize, gesamt: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    FORT_PHASE.store(phase, Relaxed); FORT_FERTIG.store(0, Relaxed); FORT_GESAMT.store(gesamt, Relaxed);
}
fn dateien_zaehlen(d: &Path) -> usize {
    std::fs::read_dir(d).map(|r| r.flatten().map(|e| match e.file_type() { Ok(t) if t.is_dir() => dateien_zaehlen(&e.path()), Ok(t) if t.is_file() => 1, _ => 0 }).sum()).unwrap_or(0)
}
/// One line into the log file users can send along (Windows %APPDATA%\calciom\calciom.log, else next to the careers).
pub fn log(zeile: &str) {
    let datei = datenordner().join("calciom.log");
    let _ = std::fs::create_dir_all(datei.parent().unwrap_or(Path::new(".")));
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&datei) { let _ = writeln!(f, "{} {zeile}", zeit()); }
}
/// Diagnostics for bug reports (Einstellungen › Spielstand): calciom.log, sider.log, sider.ini and versions in one archive
/// next to the log; the user name in paths is replaced, no save goes in. Returns the archive.
pub fn diagnose_paket() -> Result<PathBuf, String> {
    let d = datenordner();
    let tmp = d.join(format!("calciom-diagnose-{}", zeit()));
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let nutzer: Vec<String> = ["USERNAME", "USER"].iter().filter_map(|k| std::env::var(k).ok()).filter(|n| n.len() >= 2).collect();
    // the home folder first (it may hold a name other than the login), then the login name anywhere else
    let heim: Vec<String> = ["HOME", "USERPROFILE"].iter().filter_map(|k| std::env::var(k).ok()).filter(|h| h.len() > 3).collect(); // roh
    let sauber = |t: String| nutzer.iter().fold(heim.iter().fold(t, |t, h| t.replace(h.as_str(), "~")), |t, n| t.replace(n.as_str(), "<user>"));
    let g = spielordner();
    let mut quellen: Vec<(PathBuf, String)> = [(d.join("calciom.log"), "calciom.log"), (sider().join("sider.log"), "sider.log"), (g.join("sider.log"), "sider-spiel.log"), (sider().join("sider.ini"), "sider.ini")].map(|(p, n)| (p, n.to_string())).into(); // roh
    // the kept logs of earlier FL27 runs (protokolle_sichern)
    quellen.extend(std::fs::read_dir(d.join("fl27-protokolle")).into_iter().flatten().flatten().map(|e| (e.path(), e.file_name().to_string_lossy().into_owned()))); // roh
    for (q, n) in quellen { if let Ok(b) = std::fs::read(&q) { let _ = std::fs::write(tmp.join(n), sauber(String::from_utf8_lossy(&b).into_owned())); } }
    let info = format!("CalcioM {}\nOS {} {}\nSpielordner {}\nWelten {}\n", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH, g.display(), std::fs::read_dir(sider().join("livecpk")).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect::<Vec<_>>().join(", ")).unwrap_or_default()); // roh
    std::fs::write(tmp.join("versionen.txt"), sauber(info + &spiel_befund(&g))).map_err(|e| e.to_string())?; // roh
    #[cfg(windows)]
    let (ziel, st) = { let z = tmp.with_extension("zip"); let st = still(std::process::Command::new("powershell").args(["-NoProfile", "-Command", &format!("Compress-Archive -Path '{}\\*' -DestinationPath '{}' -Force", tmp.display(), z.display())])).status(); (z, st) }; // roh
    #[cfg(not(windows))]
    let (ziel, st) = { let z = tmp.with_extension("tar.gz"); let st = std::process::Command::new("tar").arg("czf").arg(&z).arg("-C").arg(&tmp).arg(".").status(); (z, st) }; // roh
    let _ = std::fs::remove_dir_all(&tmp);
    match st { Ok(s) if s.success() && ziel.exists() => Ok(ziel), _ => Err(crate::tf!("fl.archiv", ziel.display())) } // roh
}
/// FL27 overwrites sider.log at every start, so a crash is gone after the next one: before a start (and at CalcioM's
/// start) the last run's sider.log and ReShade.log are kept in fl27-protokolle, the newest 5 runs. Errors only go to the log.
pub fn protokolle_sichern() {
    let ziel = datenordner().join("fl27-protokolle"); // roh
    match protokolle_sichern_in(&sider().join("sider.log"), &spielordner().join("ReShade.log"), &ziel) { // roh
        Ok(Some(sauber)) => log(&format!("FL27 endete beim letzten Mal {}, Protokolle gesichert nach {}", if sauber { "sauber" } else { "ohne sauberes Ende (Absturz oder Fenster geschlossen/beendet)" }, ziel.display())), // roh
        Ok(None) => {}
        Err(e) => log(&format!("FL27-Protokolle nicht gesichert: {e}")), // roh
    }
}
/// Copies sider.log (and ReShade.log) to `ziel` as sider-<mtime>.log / reshade-<mtime>.log unless that run is kept already;
/// keeps the newest 5 pairs. Some(clean end) when it copied.
fn protokolle_sichern_in(sider_log: &Path, reshade: &Path, ziel: &Path) -> Result<Option<bool>, String> {
    let Ok(m) = std::fs::metadata(sider_log) else { return Ok(None) };
    let t = m.modified().map_err(|e| e.to_string())?.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let s = zeit_aus(t as i64);
    // stamps sort like times; only the own sider-*.log files in this folder count
    let mut alt: Vec<String> = std::fs::read_dir(ziel).into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.strip_prefix("sider-")?.strip_suffix(".log").map(String::from)).collect(); // roh
    alt.sort();
    if alt.last().is_some_and(|l| *l >= s) { return Ok(None); }
    wache(ziel);
    std::fs::create_dir_all(ziel).map_err(|e| format!("{}: {e}", ziel.display()))?;
    let text = std::fs::read(sider_log).map_err(|e| format!("{}: {e}", sider_log.display()))?;
    std::fs::write(ziel.join(format!("sider-{s}.log")), &text).map_err(|e| e.to_string())?; // roh
    if reshade.is_file() { std::fs::copy(reshade, ziel.join(format!("reshade-{s}.log"))).map_err(|e| format!("{}: {e}", reshade.display()))?; } // roh
    alt.push(s);
    for a in &alt[..alt.len().saturating_sub(5)] { for n in [format!("sider-{a}.log"), format!("reshade-{a}.log")] { let _ = std::fs::remove_file(ziel.join(n)); } } // roh
    Ok(Some(String::from_utf8_lossy(&text).contains("Unmapping from PES."))) // roh
}
/// For the help pack: name, size and sha256 of the game's exe, and why the world does not fit the game
/// when it does not (exe missing, world folder missing, a database file it cannot read).
fn spiel_befund(g: &Path) -> String {
    let exe = g.join(EXE);
    let mut t = match std::fs::metadata(&exe) {
        Ok(m) => format!("Spiel-exe {EXE} {} Bytes sha256 {}\n", m.len(), sha_gross(&exe).unwrap_or_else(|e| e.to_string())), // roh
        Err(_) => String::new(),
    };
    let welt = welt_ordner(&sider());
    let pesdb = welt.join("common/etc/pesdb"); // roh
    let mut gruende: Vec<String> = vec![];
    if t.is_empty() { gruende.push(format!("{EXE} fehlt im Spielordner")); } // roh
    if !welt.is_dir() { gruende.push(format!("Welt-Ordner fehlt: {}", welt.display())); } // roh
    else { for f in ["Player.bin", "Team.bin", "Competition.bin", "PlayerAssignment.bin"] { if let Err(e) = pesdb_datei(&pesdb, f) { gruende.push(format!("Welt-Datenbank: {e}")); } } } // roh
    t += &if gruende.is_empty() { "Welt passt zum Spiel: ja\n".to_string() } else { format!("Welt passt nicht zum Spiel: {}\n", gruende.join("; ")) }; // roh
    t
}
/// sha256 of a big file read in pieces (the game exe has some 450 MB).
fn sha_gross(p: &Path) -> std::io::Result<String> {
    use sha2::Digest;
    let (mut h, mut f, mut puffer) = (sha2::Sha256::new(), std::fs::File::open(p)?, vec![0u8; 1 << 20]);
    loop { let n = f.read(&mut puffer)?; if n == 0 { break; } h.update(&puffer[..n]); }
    Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect())
}
/// A whole folder copied (career copy), with the progress counters.
pub fn ordner_kopieren(from: &Path, to: &Path) -> Result<usize, String> {
    fort(1, dateien_zaehlen(from));
    let mut files = vec![];
    copy_dir(from, to, &mut files, Path::new(""))?;
    Ok(files.len())
}
fn copy_dir(from: &Path, to: &Path, files: &mut Vec<PathBuf>, rel: &Path) -> Result<(), String> {
    wache(to);
    std::fs::create_dir_all(to.join(rel)).map_err(|e| format!("{}: {e}", to.join(rel).display()))?;
    for e in std::fs::read_dir(from.join(rel)).map_err(|e| format!("{}: {e}", from.join(rel).display()))? {
        let e = e.map_err(|e| e.to_string())?;
        let r = rel.join(e.file_name());
        let ft = e.file_type().map_err(|e| e.to_string())?;
        if ft.is_dir() { copy_dir(from, to, files, &r)?; } else if ft.is_file() {
            // an unreadable picture (e.g. a damaged file on disk) is left out; everything else must copy
            if let Err(e) = std::fs::copy(from.join(&r), to.join(&r)) {
                let bild = r.components().any(|c| c.as_os_str().eq_ignore_ascii_case("render"));
                if !bild { return Err(format!("{}: {e}", r.display())); }
                let _ = std::fs::remove_file(to.join(&r));
                eprintln!("übersprungen (nicht lesbar): {}: {e}", from.join(&r).display()); // roh
                continue;
            }
            files.push(r);
            FORT_FERTIG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
    Ok(())
}

/// YYYYmmdd_HHMMSS (UTC) for backup names.
pub fn zeit() -> String { zeit_aus(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64) }
fn zeit_aus(t: i64) -> String {
    let (d, r) = (t.div_euclid(86400), t.rem_euclid(86400));
    let z = d + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let day = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}{m:02}{day:02}_{:02}{:02}{:02}", r / 3600, r / 60 % 60, r % 60)
}
fn stamp() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    format!("{t}")
}

// ---------------------------------------------------------------- pesdb container (§2.1)
/// 16-byte header (3 bytes id, "WESYS", u32 packed length, u32 unpacked length) + zlib data.
pub fn unpack(raw: &[u8]) -> Result<([u8; 8], Vec<u8>), String> {
    if raw.len() < 16 || !raw[3..8].eq_ignore_ascii_case(b"WESYS") { return Err(crate::inhalt::t("fl.kein_container").into()); }
    let mut head = [0u8; 8];
    head.copy_from_slice(&raw[..8]);
    let mut out = vec![];
    flate2::read::ZlibDecoder::new(&raw[16..]).read_to_end(&mut out).map_err(|e| format!("zlib: {e}"))?;
    let want = u32::from_le_bytes(raw[12..16].try_into().unwrap()) as usize;
    if want != out.len() { return Err(crate::tf!("fl.laenge", out.len(), want)); }
    Ok((head, out))
}
pub fn pack(head: [u8; 8], data: &[u8]) -> Vec<u8> {
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::new(9));
    enc.write_all(data).unwrap();
    let z = enc.finish().unwrap();
    let mut out = head.to_vec();
    out.extend_from_slice(&(z.len() as u32).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&z);
    out
}

// ---------------------------------------------------------------- PlayerAssignment.bin (§2.3)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Asg { pub nr: u32, pub pid: u32, pub team: u32, pub k: u32 }
const PLATZ_MASK: u32 = 63 << 10;
/// Set-piece takers and captain (schuetzen_setzen): bits 16..21.
const SCHUETZEN_MASK: u32 = 0x3f << 16;
impl Asg {
    pub fn platz(&self) -> u32 { (self.k >> 10) & 63 }
    pub fn nummer(&self) -> u32 { (self.k & 0x7f) + 1 }
}
pub fn asg_parse(d: &[u8]) -> Vec<Asg> {
    d.chunks_exact(16).map(|c| {
        let u = |i: usize| u32::from_le_bytes(c[i..i + 4].try_into().unwrap());
        Asg { nr: u(0), pid: u(4), team: u(8), k: u(12) }
    }).collect()
}
pub fn asg_bytes(a: &[Asg]) -> Vec<u8> {
    a.iter().flat_map(|x| [x.nr, x.pid, x.team, x.k].into_iter().flat_map(|v| v.to_le_bytes())).collect()
}
fn squad_order(a: &[Asg], team: u32) -> Vec<usize> {
    let mut v: Vec<usize> = (0..a.len()).filter(|&i| a[i].team == team).collect();
    v.sort_by_key(|&i| (a[i].platz(), i));
    v
}
/// Lineup: the wanted ids on places 0, 1, … (starting XI in formation order, then bench), everybody else behind in the
/// previous order. Only bits 10..15 change. Refuses players outside the club, duplicates and squads over 64.
/// Set-piece takers of a team in PlayerAssignment.bin: bits 16..21 of a record, exactly one player of the team each
/// (read from the FL27 world 24.11.: 21 captain, 20 penalties, 16/17 free kicks, 18/19 corners; which of each pair is
/// short/long or left/right is not confirmed, CalcioM has one taker for both). `takers`: free kick, corner, penalty,
/// captain; None or a player not in the team leaves that flag as it is.
pub fn schuetzen_setzen(a: &mut [Asg], team: u32, takers: [Option<u32>; 4]) {
    for (bits, pid) in [(&[16u32, 17][..], takers[0]), (&[18, 19][..], takers[1]), (&[20][..], takers[2]), (&[21][..], takers[3])] {
        let Some(pid) = pid else { continue };
        if !a.iter().any(|x| x.team == team && x.pid == pid) { continue; }
        for x in a.iter_mut().filter(|x| x.team == team) {
            for &b in bits { if x.pid == pid { x.k |= 1 << b; } else { x.k &= !(1 << b); } }
        }
    }
}
pub fn set_lineup(a: &mut [Asg], team: u32, order: &[u32]) -> Result<(), String> {
    let sq = squad_order(a, team);
    if sq.len() > 64 { return Err(crate::tf!("fl.kader_voll", team, sq.len())); }
    let mut seen = HashSet::new();
    for p in order {
        if !seen.insert(*p) { return Err(crate::tf!("fl.doppelt", p)); }
        if !sq.iter().any(|&i| a[i].pid == *p) { return Err(crate::tf!("fl.nicht_im_verein", p, team)); }
    }
    let mut folge: Vec<usize> = order.iter().map(|p| *sq.iter().find(|&&i| a[i].pid == *p).unwrap()).collect();
    folge.extend(sq.iter().copied().filter(|i| !order.contains(&a[*i].pid)));
    for (platz, i) in folge.into_iter().enumerate() { a[i].k = (a[i].k & !PLATZ_MASK) | ((platz as u32) << 10); }
    Ok(())
}
/// Players of `a` with a new record (not in `vorher`) get back the flags they carry at the same club in the world's own
/// file (folder `original`), as long as nobody else of the club has them.
pub fn schuetzen_zurueck(a: &mut [Asg], vorher: &[Asg], original: &Path) {
    let alt = vorher.iter().map(|x| x.nr).max().unwrap_or(0);
    if !a.iter().any(|x| x.nr > alt) { return; }
    let Ok((_, welt)) = asg_laden(original) else { return };
    let flaggen: HashMap<(u32, u32), u32> = welt.iter().filter(|x| x.k & SCHUETZEN_MASK != 0).map(|x| ((x.pid, x.team), x.k & SCHUETZEN_MASK)).collect();
    for i in 0..a.len() {
        let Some(f) = flaggen.get(&(a[i].pid, a[i].team)).filter(|_| a[i].nr > alt) else { continue };
        let vergeben = a.iter().filter(|x| x.team == a[i].team).fold(0, |v, x| v | x.k);
        a[i].k |= f & !vergeben;
    }
}
/// Transfer: the record at the old club gets the new team id; number = wish if free, else the first free one;
/// place = end of the new squad. No old record: new record with nr = max + 1. New team 0 (free agent): record removed.
pub fn transfer(a: &mut Vec<Asg>, pid: u32, from: u32, to: u32, wish: u32) -> Result<(), String> {
    let old = if from == 0 { None } else { a.iter().position(|x| x.pid == pid && x.team == from) };
    if to == 0 {
        if let Some(i) = old { a.remove(i); }
        return Ok(());
    }
    // already listed at the new club (a second record in the world, e.g. on loan or doubled in the data): keep that
    // one and drop the old record, so the squads stay as the career says (live writing failed here, 22.11.)
    if a.iter().any(|x| x.pid == pid && x.team == to) {
        if let Some(i) = old { a.remove(i); }
        return Ok(());
    }
    let used: HashSet<u32> = a.iter().filter(|x| x.team == to).map(|x| x.nummer()).collect();
    let no = if (1..=128).contains(&wish) && !used.contains(&wish) { wish } else { (1..=128).find(|n| !used.contains(n)).ok_or(crate::inhalt::t("fl.keine_nummer"))? };
    let platz = a.iter().filter(|x| x.team == to).map(|x| x.platz() + 1).max().unwrap_or(0).min(63);
    // the set-piece and captain flags (bits 16..21) stay at the old club (Discord 07.12.: a departed captain took the
    // armband along and left his old side without one)
    let k_new = |k: u32| (k & !0x7f & !PLATZ_MASK & !SCHUETZEN_MASK) | (no - 1) | (platz << 10);
    match old {
        Some(i) => { a[i].team = to; a[i].k = k_new(a[i].k); }
        None => {
            let nr = a.iter().map(|x| x.nr).max().unwrap_or(0) + 1;
            a.push(Asg { nr, pid, team: to, k: k_new(0) });
        }
    }
    Ok(())
}
/// Team of a side: the majority of the player ids' teams (§1.4.7).
pub fn team_majority(a: &[Asg], pids: &[u32], clubs: &HashSet<u32>) -> u32 {
    let mut c: HashMap<u32, u32> = HashMap::new();
    for x in a { if pids.contains(&x.pid) && (clubs.is_empty() || clubs.contains(&x.team)) { *c.entry(x.team).or_default() += 1; } }
    c.into_iter().max_by_key(|(t, n)| (*n, *t)).map(|x| x.0).unwrap_or(0)
}

// ---------------------------------------------------------------- competitions, stadium (§4)
/// Competition.bin: 36-byte records, 16-bit id = byte 5 | byte 7 << 8 (the FL_MegaPack has 726), name at +8.
pub fn competitions(d: &[u8]) -> Vec<(u16, String)> {
    d.chunks_exact(36).map(|r| (r[5] as u16 | (r[7] as u16) << 8, String::from_utf8_lossy(r[8..].split(|b| *b == 0).next().unwrap_or(&[])).to_string())).collect()
}
/// Competition.bin byte 3 marks the country: GERMANY_D1_LEAGUE and FL_011_LEAGUE (2. Bundesliga) share 176, England 16 (measured on MyWorld).
pub fn regionen(d: &[u8]) -> HashMap<u16, u8> { d.chunks_exact(36).map(|r| (r[5] as u16 | (r[7] as u16) << 8, r[3])).collect() }
/// One `league <n> key=wert … name=<Rest>` line of <Welt>/fl26world.txt. `above` and `cup` are numbers of the league
/// space (league lines and tournament ids of CompetitionRegulation), never competition ids.
#[derive(Clone, Debug, Default)]
pub struct FlLiga { pub n: u32, pub cid: u16, pub country: u32, pub tier: u8, pub above: Option<u32>, pub promote: u8, pub demote: u8, pub cup: Option<u32>, pub scup: Option<u32>, pub name: String }
pub fn fl26world(text: &str) -> Vec<FlLiga> {
    text.lines().filter_map(|z| {
        let rest = z.strip_prefix("league ")?;
        let (vorn, name) = rest.split_once(" name=").unwrap_or((rest, ""));
        let mut t = vorn.split_whitespace();
        let mut l = FlLiga { n: t.next()?.parse().ok()?, name: name.trim().to_string(), ..Default::default() };
        for kv in t {
            let Some((k, v)) = kv.split_once('=') else { continue };
            let Ok(x) = v.parse::<u32>() else { continue };
            match k { "cid" => l.cid = x as u16, "country" => l.country = x, "tier" => l.tier = x as u8, "above" => l.above = Some(x), "promote" => l.promote = x as u8, "demote" => l.demote = x as u8, "cup" => l.cup = Some(x), "scup" => l.scup = Some(x), _ => {} }
        }
        (l.cid > 0).then_some(l)
    }).collect()
}
/// A file in `dir` whatever its case (game folders come from Windows).
pub fn datei_ci(dir: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| p.file_name().and_then(|n| n.to_str()).map(|n| n.eq_ignore_ascii_case(name)).unwrap_or(false))
}
/// Crests and competition logos of a career (Übergabe Daten §5.1–5.3, fl/bilder.py): file names only, read once.
/// Order: the career's world, the other active cpk.root folders of sider.ini in their order, the other livecpk folders;
/// the first folder with a file wins, inside a folder the best crest variant. assets/wappen comes after (ui.rs).
#[derive(Default, Debug)]
pub struct Bilder { pub verein: HashMap<u32, Quelle>, pub emblem: HashMap<u16, Quelle>, pub spieler: HashMap<u32, Quelle>, pub stadion: HashMap<u32, Quelle>,
    /// Coach photos (symbol/coach/coach_<id>.png) and the names of the coaches that have one (lower case; the UI folds the accents).
    pub trainer: HashMap<u32, Quelle>, pub trainer_namen: Vec<(String, u32)> }
/// Where a picture is: a loose file, or an entry of a CPK archive (archive, (offset, size, unpacked size)).
#[derive(Clone, Debug, PartialEq)]
pub enum Quelle { Datei(PathBuf), Cpk(PathBuf, (u64, u64, u64)) }
impl Quelle {
    /// The picture's bytes (PNG or DDS), unpacked.
    pub fn lesen(&self) -> Option<Vec<u8>> { match self { Quelle::Datei(p) => std::fs::read(p).ok(), Quelle::Cpk(a, e) => crate::cpk::lesen(a, *e).ok() } }
    pub fn datei(&self) -> Option<&Path> { match self { Quelle::Datei(p) => Some(p), _ => None } }
}
pub const WAPPEN_VARIANTEN: [&str; 9] = ["r_l", "r_w_l", "r_b_l", "r", "r_w", "r_b", "r_ll", "r_w_ll", "r_b_ll"];
/// A folder below `base` by parts, whatever their case.
pub(crate) fn ordner_ci(base: &Path, teile: &[&str]) -> Option<PathBuf> { teile.iter().try_fold(base.to_path_buf(), |p, t| datei_ci(&p, t).filter(|x| x.is_dir())) }
/// Active `cpk.root` folders of sider.ini in their order (commented lines do not count).
pub fn aktive_wurzeln(sider: &Path) -> Vec<PathBuf> {
    let ini = std::fs::read(sider.join("sider.ini")).map(|b| ini_text(&b).0).unwrap_or_default();
    let mut v: Vec<PathBuf> = vec![];
    for z in ini.lines() {
        let Some(r) = z.trim_start().strip_prefix("cpk.root") else { continue };
        let r = r.trim_start().trim_start_matches('=').split(';').next().unwrap_or("").trim().trim_matches('"').replace('\\', "/");
        let p = sider.join(r.trim_start_matches("./"));
        if p.is_dir() && !v.contains(&p) { v.push(p); }
    }
    v
}
/// Kind, id and rank of a picture by its path (lower case): crest e_<id>_<variant>, logo emb_<id>_l, photo <id>;
/// .png before .dds, the better crest variant first (fl/bilder.py _schluessel_datei).
fn bild_schluessel(n: &str) -> Option<(u8, u32, usize)> {
    let (ordner, datei) = n.rsplit_once('/').unwrap_or(("", n));
    let (stamm, dds) = if let Some(x) = datei.strip_suffix(".png") { (x, 0) } else if let Some(x) = datei.strip_suffix(".dds") { (x, 1) } else { return None };
    let stamm = stamm.trim_end_matches(".png").trim_end_matches(".dds"); // "emb_0117_w_l.png.png"
    // the leading number after the prefix; unknown variants come after the known ones (.dds as well as .png)
    let nummer = |s: &str| -> Option<(u32, String)> { let n: String = s.chars().take_while(|c| c.is_ascii_digit()).collect(); Some((n.parse().ok()?, s[n.len()..].trim_start_matches('_').to_string())) };
    if ordner.ends_with("symbol/flag") || ordner == "flag" {
        let (id, var) = nummer(stamm.strip_prefix("e_")?)?;
        let rang = WAPPEN_VARIANTEN.iter().position(|v| *v == var).unwrap_or(WAPPEN_VARIANTEN.len() + usize::from(!var.is_empty()));
        return Some((0, id, rang * 2 + dds));
    }
    if ordner.ends_with("symbol/emblemlc") || ordner == "emblemlc" {
        let (id, var) = nummer(stamm.strip_prefix("emb_")?)?;
        let rang = ["l", "ll", "w_l", "w_ll", ""].iter().position(|v| *v == var).unwrap_or(5);
        return Some((1, id, rang * 2 + dds));
    }
    if ordner.ends_with("symbol/player") || ordner == "player" { return Some((2, stamm.parse().ok()?, dds)); }
    if ordner.ends_with("symbol/coach") || ordner == "coach" { return Some((3, stamm.strip_prefix("coach_")?.parse().ok()?, dds)); }
    None
}
impl Bilder {
    /// Take the pictures of one source; inside it the best rank, against earlier sources nothing (the first source wins).
    fn aufnehmen(&mut self, eintraege: impl Iterator<Item = (String, Quelle)>) {
        let mut best: HashMap<(u8, u32), (usize, Quelle)> = HashMap::new();
        for (n, q) in eintraege {
            let Some((art, id, rang)) = bild_schluessel(&n) else { continue };
            if best.get(&(art, id)).map_or(true, |x| rang < x.0) { best.insert((art, id), (rang, q)); }
        }
        for ((art, id), (_, q)) in best {
            match art { 0 => { self.verein.entry(id).or_insert(q); } 1 => { self.emblem.entry(id as u16).or_insert(q); } 3 => { self.trainer.entry(id).or_insert(q); } _ => { self.spieler.entry(id).or_insert(q); } }
        }
    }
}
/// Crests, logos and player photos of a career (Übergabe Daten §5, fl/bilder.py index_bauen): the world folder and the
/// active cpk.root folders of sider.ini, then the game's CPK archives in Data/ and download/ (a later archive wins),
/// then the other livecpk folders. File names only; nothing is written.
pub fn bilder_index(welt: &Path, sider: &Path) -> Bilder {
    let mut vorn = vec![welt.to_path_buf()];
    // never another career's folder: a player number created there is somebody else here (the open career's own photos
    // come from its folder, ui.rs bilder_fuer_welt)
    let fremd = |p: &Path| p.file_name().is_some_and(|n| eigener_cpk(&n.to_string_lossy()));
    for p in aktive_wurzeln(sider) { if !fremd(&p) && !vorn.iter().any(|o| same(o, &p)) { vorn.push(p); } }
    let mut rest: Vec<PathBuf> = std::fs::read_dir(sider.join("livecpk")).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default();
    rest.sort();
    rest.retain(|p| !fremd(p) && !vorn.iter().any(|o| same(o, p)));
    let ordner = |o: &Path| -> Vec<(String, Quelle)> {
        let mut v = vec![];
        for teil in ["flag", "emblemLc", "player", "coach"] {
            let Some(d) = ordner_ci(o, &["common", "render", "symbol", teil]) else { continue };
            for f in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                v.push((format!("symbol/{}/{}", teil.to_lowercase(), f.file_name().to_string_lossy().to_lowercase()), Quelle::Datei(f.path())));
            }
        }
        v
    };
    let mut b = Bilder::default();
    for o in &vorn { b.aufnehmen(ordner(o).into_iter()); }
    let spiel = sider.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let mut archive: Vec<PathBuf> = vec![];
    for sub in ["Data", "download"] {
        let mut v: Vec<PathBuf> = std::fs::read_dir(spiel.join(sub)).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().map_or(false, |e| e.eq_ignore_ascii_case("cpk"))).collect()).unwrap_or_default();
        v.sort();
        archive.extend(v);
    }
    for a in archive.iter().rev() {
        // an unreadable archive is skipped
        let Ok(c) = cz::cpk::Cpk::open(a) else { continue };
        b.aufnehmen(c.files.into_iter().filter(|(n, _)| n.contains("render/symbol/")).map(|(n, e)| (n, Quelle::Cpk(a.clone(), (e.offset, e.size, e.extract_size)))));
    }
    for o in &rest { b.aufnehmen(ordner(o).into_iter()); }
    b.stadion = stadien_index(sider);
    if !b.trainer.is_empty() {
        b.trainer_namen = pesdb_datei(&welt.join("common/etc/pesdb"), "Coach.bin").map(|d| trainer_namen(&d)).unwrap_or_default(); // roh
        b.trainer_namen.retain(|(_, id)| b.trainer.contains_key(id));
    }
    b
}
/// Coach.bin: records of 100 bytes, u32 coach id at 0, the name (UTF-8, zero padded) at 8..54. (lower-case name, id)
pub fn trainer_namen(d: &[u8]) -> Vec<(String, u32)> {
    d.chunks_exact(100).filter_map(|r| {
        let n = String::from_utf8_lossy(r[8..54].split(|x| *x == 0).next()?).trim().to_lowercase();
        // a single word or a very short name would match far too much in a headline
        (n.contains(' ') && n.len() >= 6).then(|| (n, u32::from_le_bytes(r[..4].try_into().unwrap())))
    }).collect()
}
/// Stadium pictures: content/stadiums/map_teams.txt names each team's stadium folder; its preview
/// common/render/thumbnail/stadium/stNNN.dds is the picture (first entry of a team; nothing is written).
pub fn stadien_index(sider: &Path) -> HashMap<u32, Quelle> {
    let root = sider.join("content").join("stadiums");
    let Ok(mt) = std::fs::read_to_string(root.join("map_teams.txt")) else { return HashMap::new() };
    let mut bild: HashMap<String, Option<PathBuf>> = HashMap::new();
    let mut out = HashMap::new();
    for z in mt.trim_start_matches('\u{feff}').lines() {
        let t: Vec<&str> = z.split('#').next().unwrap_or("").split(',').map(|x| x.trim()).collect();
        let (Some(id), Some(pfad)) = (t.first().and_then(|x| x.parse::<u32>().ok()), t.get(3).filter(|p| !p.is_empty())) else { continue };
        if out.contains_key(&id) { continue; }
        let b = bild.entry(pfad.to_string()).or_insert_with(|| {
            let d = pfad.split(['\\', '/']).try_fold(root.clone(), |p, s| datei_ci(&p, s))?;
            let t = ordner_ci(&d, &["common", "render", "thumbnail", "stadium"])?;
            let mut v: Vec<PathBuf> = std::fs::read_dir(t).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().map_or(false, |e| e.eq_ignore_ascii_case("dds") || e.eq_ignore_ascii_case("png"))).collect();
            v.sort();
            v.into_iter().next()
        });
        if let Some(p) = b { out.insert(id, Quelle::Datei(p.clone())); }
    }
    out
}
fn same(a: &Path, b: &Path) -> bool { a.canonicalize().ok().zip(b.canonicalize().ok()).map_or(a == b, |(x, y)| x == y) }
/// CompetitionRegulation.bin: records of 2352 bytes, u16 tournament id at +2, competition id at +8; the first one counts.
/// The competition id stays one byte here even in the FL_MegaPack (no byte layout gives more than 261 distinct ids
/// over its 1 268 records): competitions from id 256 have no regulation of their own.
pub fn turnier_ids(d: &[u8]) -> HashMap<u16, u16> {
    let mut out = HashMap::new();
    for r in d.chunks_exact(2352) { out.entry(r[8] as u16).or_insert(u16::from_le_bytes([r[2], r[3]])); }
    out
}
/// Tournament ids a map_competitions.txt (scoreboards, referee …) has an entry for: "tid, path  # comment". An entry
/// whose path starts with another world's folder (`fremd`, e.g. "_FL26Megapack\A-League Men" in a MyWorld career)
/// belongs to that world's ids and is left out.
pub fn karten_tids(text: &str, fremd: &[String]) -> HashSet<u16> {
    text.trim_start_matches('\u{feff}').lines().filter_map(|z| {
        let (id, pfad) = z.split('#').next()?.split_once(',')?;
        let erster = pfad.trim().split(['\\', '/']).next().unwrap_or("");
        if fremd.iter().any(|f| f.eq_ignore_ascii_case(erster)) { return None; }
        id.trim().parse().ok()
    }).collect()
}
/// Tournament ids Entrance.lua (walk-out scenes) has a branch for: every "tid == N" outside a "--" comment.
pub fn entrance_tids(lua: &str) -> HashSet<u16> {
    lua.lines().flat_map(|z| z.split("--").next().unwrap_or("").split("tid == ").skip(1).filter_map(|s| s.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).collect::<Vec<u16>>()).collect()
}
/// The tournament id for flw/wettbewerb.txt: the first candidate (closest first: exact, same kind, same country) that
/// any of the content maps knows; none known: the first candidate (the modules then use their exhibition look).
pub fn turnier_waehlen(kandidaten: &[u16], karten: &[HashSet<u16>]) -> Option<u16> {
    kandidaten.iter().find(|t| karten.iter().any(|k| k.contains(t))).or(kandidaten.first()).copied()
}
/// content/stadiums/map_teams.txt: "Team-ID, Stadion-ID, Name, Pfad  # Kommentar"; the first entry of the team.
pub fn heimstadion(text: &str, team: u32) -> Option<String> {
    text.lines().find_map(|z| {
        let t: Vec<&str> = z.split('#').next().unwrap_or("").split(',').map(|x| x.trim()).collect();
        (t.len() >= 4 && t[0].parse::<u32>().ok() == Some(team) && !t[3].is_empty()).then(|| t[3].to_string())
    })
}

/// "spiel" (Fabian 3.12.): weather.lua knows no such word, so it leaves what FL27's match menu set.
pub const WETTER: [&str; 5] = ["sunny", "cloudy", "rainy", "snowy", "spiel"];
pub const TAGESZEIT: [&str; 3] = ["tag", "nacht", "spiel"];
/// Writes S/flw/{wettbewerb,wetter,stadion}.txt (UTF-8, CRLF, atomic). None removes the file (the modules choose).
pub fn vorgaben_schreiben(s: &Path, turnier: Option<u16>, wetter: Option<&str>, tageszeit: Option<&str>, stadion: Option<&str>) -> Result<(), String> { vorgaben_schreiben_mit(s, turnier, None, wetter, tageszeit, false, stadion, None) }
/// The same plus the match rules for the LivePatch module (spielregeln.txt: extra time and penalties on or off,
/// the first leg's score as a note; idea after BlankState222's two_legs, written anew). `spiel`: a Competition.bin id as
/// the line "spiel=<id>" in wettbewerb.txt (the LivePatch's research line; CommonLib reads only the first number).
/// `fest`: the time of day was picked by hand, so the LivePatch lets it win over the stadium's force_weather.ini.
pub fn vorgaben_schreiben_mit(s: &Path, turnier: Option<u16>, spiel: Option<u16>, wetter: Option<&str>, tageszeit: Option<&str>, fest: bool, stadion: Option<&str>, regeln: Option<String>) -> Result<(), String> {
    if let Some(w) = wetter { if !WETTER.contains(&w) { return Err(format!("Wetter {w:?} unbekannt")); } }
    if let Some(t) = tageszeit { if !TAGESZEIT.contains(&t) { return Err(format!("Tageszeit {t:?} unbekannt")); } }
    let o = s.join("flw");
    let set = |name: &str, text: Option<String>| -> Result<(), String> {
        let p = o.join(name);
        match text {
            Some(t) => atomic_write(&p, t.as_bytes()),
            None => { wache(&p); if p.exists() { std::fs::remove_file(&p).map_err(|e| e.to_string())?; } Ok(()) }
        }
    };
    let wb = format!("{}{}", turnier.map(|t| format!("{t}\r\n")).unwrap_or_default(), spiel.map(|c| format!("spiel={c}\r\n")).unwrap_or_default()); // roh
    set("wettbewerb.txt", (!wb.is_empty()).then_some(wb))?;
    let wz: String = [("wetter", wetter), ("tageszeit", tageszeit), ("fest", (fest && tageszeit.is_some()).then_some("1"))].iter().filter_map(|(k, v)| v.map(|v| format!("{k}={v}\r\n"))).collect();
    set("wetter.txt", (!wz.is_empty()).then_some(wz))?;
    set("stadion.txt", stadion.filter(|x| !x.is_empty()).map(|x| format!("{x}\r\n")))?;
    set("spielregeln.txt", regeln)?; // roh
    set(OVR_DATEI, None)?; // written anew for each match
    Ok(())
}

/// The ratings for FL27's game plan and the module that shows them (ovrspielplan.rs; here, because calciom-speicher has this file too).
pub const OVR_DATEI: &str = "ovr.txt"; // roh
pub const OVR_MODUL: &str = "calciom_ovrspielplan.lua"; // roh
/// The three preset files of a match start (CommonLib.lua pesm_wettbewerb, stadiums.lua pesm_stadion, weather.lua): without
/// the file every module falls back to the game's normal choice by teams and home side.
pub const VORGABEN: [&str; 5] = ["wettbewerb.txt", "stadion.txt", "wetter.txt", "spielregeln.txt", OVR_DATEI]; // roh
/// The presets now in S/flw with their SHA-256: what CalcioM wrote, so only that is undone later.
pub fn vorgaben_merken(s: &Path) -> Vec<(String, String)> {
    VORGABEN.iter().filter_map(|n| std::fs::read(s.join("flw").join(n)).ok().map(|b| (n.to_string(), sha256_hex(&b)))).collect()
}
/// Undo after a match: removes the presets CalcioM wrote and nobody changed since. Changed files stay and are returned.
pub fn vorgaben_zuruecksetzen(s: &Path, gesetzt: &[(String, String)]) -> Result<Vec<String>, String> {
    let mut geaendert = vec![];
    for (n, sha) in gesetzt {
        let p = s.join("flw").join(n);
        let Ok(b) = std::fs::read(&p) else { continue };
        if sha256_hex(&b) == *sha { wache(&p); std::fs::remove_file(&p).map_err(|e| format!("{n}: {e}"))?; } else { geaendert.push(n.clone()); }
    }
    Ok(geaendert)
}

// ---------------------------------------------------------------- sider.ini (§3.3, §3.4, §4 Direktstart)
fn root_line(line: &str, name: &str) -> Option<bool> {
    let t = line.trim_start();
    let (active, rest) = if t.starts_with('#') || t.starts_with(';') { (false, t[1..].trim_start()) } else { (true, t) };
    (rest.starts_with("cpk.root") && rest.contains(&format!("\\livecpk\\{name}\""))).then_some(active)
}
fn uncomment(line: &str) -> String {
    let i = line.len() - line.trim_start().len();
    format!("{}{}", &line[..i], &line[i + 1..])
}
fn indent_of(l: &str) -> String { l.chars().take_while(|c| c.is_whitespace()).collect() }
fn root_line_of(l: &str, name: &str, indent: &str) -> String { format!("{indent}cpk.root = \".\\livecpk\\{name}\"") }
/// sider.ini for a career (Übergabe Daten und Datenbank §8.1, idempotent): active CPK lines of other CalcioM careers are
/// commented out with ";"; the career's own line is removed and set again as the first active line, directly below the
/// active CalcioM_DirectMatch line (without it: before the first cpk.root line); a commented world line is switched on,
/// a missing one is added directly below the career line. With `mit_direktstart` a missing CalcioM_DirectMatch line becomes
/// the first root (FL27 spec §4). Line endings and indentation are kept; a correct file stays byte-equal.
pub fn sider_ini_einrichten(text: &str, cpk: &str, welt: &str, andere: &[String], mit_direktstart: bool) -> Result<String, String> {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let trailing = text.ends_with('\n');
    let mut lines: Vec<String> = text.split(eol).map(|s| s.to_string()).collect();
    if trailing { lines.pop(); }
    let find = |lines: &Vec<String>, n: &str| lines.iter().position(|l| root_line(l, n).is_some());
    for n in andere.iter().filter(|n| n.as_str() != cpk) {
        for l in lines.iter_mut() { if root_line(l, n) == Some(true) { let i = indent_of(l); *l = format!("{i};{}", l.trim_start()); } }
    }
    // any other active CalcioM career folder (the list can miss one whose name was folded, e.g. „München“ → „Munchen“)
    for l in lines.iter_mut() {
        let t = l.trim_start();
        let Some(n) = t.strip_prefix("cpk.root").and_then(|r| r.split("\\livecpk\\").nth(1)).map(|r| r.trim_end().trim_end_matches('"')) else { continue };
        if crate::fl27::eigener_cpk(n) && n != DIRECT_ROOT && n != cpk { let i = indent_of(l); *l = format!("{i};{}", l.trim_start()); }
    }
    if mit_direktstart {
        match find(&lines, DIRECT_ROOT) {
            Some(i) if root_line(&lines[i], DIRECT_ROOT) == Some(false) => lines[i] = uncomment(&lines[i]),
            Some(_) => {}
            None => {
                let first = lines.iter().position(|l| root_line_any(l)).ok_or(crate::inhalt::t("fl.sider_zeile"))?;
                let indent = indent_of(&lines[first]);
                lines.insert(first, root_line_of("", DIRECT_ROOT, &indent));
                lines.insert(first, format!("{indent};--- CalcioM Direktstart (Stufe 1) ---"));
            }
        }
    }
    // own line: where it belongs
    let want_at = |lines: &Vec<String>| -> Option<usize> {
        find(lines, DIRECT_ROOT).filter(|&d| root_line(&lines[d], DIRECT_ROOT) == Some(true)).map(|d| d + 1)
            .or_else(|| lines.iter().position(|l| root_line_any(l)))
    };
    let own: Vec<usize> = (0..lines.len()).filter(|&i| root_line(&lines[i], cpk).is_some()).collect();
    let correct = own.len() == 1 && root_line(&lines[own[0]], cpk) == Some(true) && {
        let mut t = lines.clone(); t.remove(own[0]); want_at(&t) == Some(own[0])
    };
    if !correct {
        for i in own.into_iter().rev() { lines.remove(i); }
        let at = want_at(&lines).ok_or(crate::inhalt::t("fl.sider_zeile"))?;
        let indent = indent_of(&lines[at.min(lines.len() - 1)]);
        lines.insert(at, root_line_of("", cpk, &indent));
    }
    match find(&lines, welt) {
        Some(w) if root_line(&lines[w], welt) == Some(false) => lines[w] = uncomment(&lines[w]),
        Some(_) => {}
        None => {
            let c = find(&lines, cpk).unwrap();
            let indent = indent_of(&lines[c]);
            lines.insert(c + 1, root_line_of("", welt, &indent));
        }
    }
    // the world above the career would win with its own database (Sider: the first root wins): move it below
    if let (Some(w), Some(c)) = (find(&lines, welt), find(&lines, cpk)) {
        if w < c { let l = lines.remove(w); let c = find(&lines, cpk).unwrap(); lines.insert(c + 1, l); }
    }
    if luajit_ext_an(&mut lines) { log("sider.ini: luajit.ext.enabled auf 1 gesetzt (die CalcioM-Module brauchen ffi)"); }
    let mut out = lines.join(eol);
    if trailing { out.push_str(eol); }
    Ok(out)
}
/// Switches add-on folders on again that earlier versions switched off: active in the sider.ini from before the career
/// (`vorher`), commented out now, with pesdb files but no Player.bin (boots, derbies, a cup, stadiums).
pub fn zusaetze_wieder_an(text: &str, vorher: &str, s: &Path) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let name = |l: &str| l.split("\\livecpk\\").nth(1).map(|r| r.trim_end().trim_end_matches('"').to_string()); // roh
    let aktiv: HashSet<String> = vorher.lines().filter(|l| { let t = l.trim_start(); t.starts_with("cpk.root") }).filter_map(name).collect(); // roh
    text.split(eol).map(|l| match name(l) {
        Some(n) if aktiv.contains(&n) && root_line(l, &n) == Some(false) && !eigener_cpk(&n) && n != DIRECT_ROOT && {
            let db = s.join("livecpk").join(&n).join("common/etc/pesdb"); // roh
            db.is_dir() && !db.join("Player.bin").exists() // roh
        } => uncomment(l),
        _ => l.to_string(),
    }).collect::<Vec<_>>().join(eol)
}
/// `luajit.ext.enabled = 1` (Discord 18.12.: with 0 the Lua modules have no ffi, no teams or kits are set and FL27 crashes
/// at kick-off): an active 0 becomes 1, else a commented line is switched on, else a line goes directly below the active
/// `lua.enabled` line (without it: before the first lua.module line). Returns whether something changed.
fn luajit_ext_an(lines: &mut Vec<String>) -> bool {
    // (key text without the comment mark, active?)
    let key = |l: &str| { let t = l.trim_start(); let k = t.strip_prefix(';').or_else(|| t.strip_prefix('#')).unwrap_or(t).trim_start(); (k.starts_with("luajit.ext.enabled").then(|| k.to_string()), k.len() == t.len()) }; // roh
    let auf_eins = |l: &str| { let (k, v) = l.split_once('=').unwrap_or((l, "")); format!("{k}={}1", &v[..v.len() - v.trim_start().len()]) };
    let aktiv: Vec<usize> = (0..lines.len()).filter(|&i| matches!(key(&lines[i]), (Some(_), true))).collect();
    if !aktiv.is_empty() {
        let mut neu = false;
        for i in aktiv { if lines[i].split_once('=').map(|(_, v)| v.trim()) != Some("1") { lines[i] = auf_eins(&lines[i]); neu = true; } }
        return neu;
    }
    if let Some((i, k)) = lines.iter().enumerate().find_map(|(i, l)| key(l).0.map(|k| (i, k))) { lines[i] = auf_eins(&format!("{}{k}", indent_of(&lines[i]))); return true; }
    let neben = |p: &str| lines.iter().position(|l| l.trim_start().starts_with(p));
    let (at, vorbild) = match (neben("lua.enabled"), neben("lua.module")) { (Some(e), _) => (e + 1, e), (None, Some(m)) => (m, m), _ => return false }; // roh
    let indent = indent_of(&lines[vorbild]);
    lines.insert(at, format!("{indent}luajit.ext.enabled = 1")); // roh
    true
}
fn root_line_any(l: &str) -> bool { let t = l.trim_start(); let t = t.strip_prefix(';').or_else(|| t.strip_prefix('#')).unwrap_or(t).trim_start(); t.starts_with("cpk.root") }
/// Comments out the career's active line (after the match, if the person wants the career database off); the next match
/// start writes it active again (sider_ini_einrichten).
pub fn sider_ini_abschalten(text: &str, cpk: &str) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    text.split(eol).map(|l| if root_line(l, cpk) == Some(true) { format!("{};{}", indent_of(l), l.trim_start()) } else { l.to_string() }).collect::<Vec<_>>().join(eol)
}
/// sider.ini as without CalcioM (Fabian 26.11.: FL27 started by hand must open its main menu with its own database):
/// the career's folder, the direct start's folder and CalcioM's Lua modules are switched off with ";". Everything else
/// stays; the next match start from CalcioM switches them on again.
pub fn sider_ini_ohne_calciom(text: &str, cpk: &str) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let unser = |l: &str| {
        let t = l.trim_start();
        if t.starts_with(';') || t.starts_with('#') { return false; }
        root_line(l, cpk) == Some(true) || root_line(l, DIRECT_ROOT) == Some(true)
            || (t.starts_with("lua.module") && (t.contains("calciom_direktmatch.lua") || t.contains("pesm-livepatch.lua") || t.contains(OVR_MODUL))) // roh
    };
    text.split(eol).map(|l| if unser(l) { format!("{};{}", indent_of(l), l.trim_start()) } else { l.to_string() }).collect::<Vec<_>>().join(eol)
}
/// Removes the career's line; everything else stays.
pub fn sider_ini_rueckbau(text: &str, cpk: &str) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    text.split(eol).filter(|l| root_line(l, cpk).is_none()).collect::<Vec<_>>().join(eol)
}

// ---------------------------------------------------------------- original backup, career pesdb, loading (§2.4, §3)
/// Backs up the world folder and sider.ini once to <karriere>/original/ with a SHA-256 list (inhalt.json). Never overwrites.
pub fn welt_name(welt: &Path) -> String { welt.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| WELT_ROOT.into()) }
pub fn original_sichern(karriere: &Path, s: &Path, welt: &Path) -> Result<(), String> {
    let wn = welt_name(welt);
    let dest = karriere.join("original");
    if dest.join("inhalt.json").exists() { return original_pruefen(karriere); }
    // the built-in test world names no folder (welt() is then the usual one) or the folder is gone: Windows only said "os error 3"
    if !welt.is_dir() { return Err(crate::tf!("fl.welt_fehlt", welt.display())); }
    let mut files = vec![];
    fort(0, 0);
    let n = dateien_zaehlen(welt);
    log(&format!("Sicherung der Welt {} beginnt: {n} Dateien", welt.display()));
    fort(1, n);
    // slim (option, off by default, Fabian 24.11.): only the database CalcioM writes and restores, not the pictures
    let teil = if sicherung_schlank() { Path::new("common/etc/pesdb") } else { Path::new("") };
    copy_dir(welt, &dest.join(&wn), &mut files, teil)?;
    std::fs::copy(s.join("sider.ini"), dest.join("sider.ini")).map_err(|e| format!("{}: {e}", s.join("sider.ini").display()))?;
    fort(2, files.len());
    let mut list = serde_json::Map::new();
    for f in &files { let r = Path::new(&wn).join(f); list.insert(r.display().to_string(), sha_file(&dest.join(&r))?.into()); FORT_FERTIG.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
    list.insert("sider.ini".into(), sha_file(&dest.join("sider.ini"))?.into());
    let txt = serde_json::to_string_pretty(&list).unwrap();
    atomic_write(&dest.join("inhalt.json"), txt.as_bytes())?;
    // the sums were just made from the copy: checking them again at the next start would read every file a second time
    atomic_write(&dest.join("geprueft.stamp"), sha256_hex(txt.as_bytes()).as_bytes())?;
    log(&format!("Sicherung fertig: {} Dateien", files.len()));
    Ok(())
}
/// Whether new careers back up only the world's database (`sicherung_schlank.txt` next to the careers; the settings
/// switch writes it). Off by default: the full world copy stays the safe way back.
pub fn sicherung_schlank() -> bool { schlank_datei().exists() }
pub fn sicherung_schlank_setzen(an: bool) { let f = schlank_datei(); if an { let _ = std::fs::write(&f, b"1"); } else { let _ = std::fs::remove_file(&f); } }
/// Next to the careers folder (the same place as game::save_dir; fl27.rs is shared with calciom-speicher, which has no game).
fn schlank_datei() -> PathBuf {
    let k = karrieren_ordner();
    k.join("../sicherung_schlank.txt") // roh
}
pub fn original_pruefen(karriere: &Path) -> Result<(), String> {
    let dest = karriere.join("original");
    let txt = std::fs::read_to_string(dest.join("inhalt.json")).map_err(|_| crate::inhalt::t("fl.sicherung_fehlt").to_string())?;
    let list: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
    // the full hash pass runs once per manifest (tens of thousands of files froze every match start); after that a
    // stamp with the manifest's hash allows a cheap existence check. Deleting geprueft.stamp forces the full pass again.
    let stempel = dest.join("geprueft.stamp");
    let marke = sha256_hex(txt.as_bytes());
    if std::fs::read_to_string(&stempel).ok().as_deref() == Some(marke.as_str()) {
        return match list.keys().find(|f| !dest.join(f).is_file()) { Some(f) => Err(crate::tf!("fl.sicherung_kaputt", f)), None => Ok(()) };
    }
    fort(2, list.len());
    for (f, h) in &list {
        FORT_FERTIG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if sha_file(&dest.join(f)).ok().as_deref() != h.as_str() { return Err(crate::tf!("fl.sicherung_kaputt", f)); }
    }
    atomic_write(&stempel, marke.as_bytes())
}
pub fn karriere_pesdb(karriere: &Path) -> PathBuf { karriere.join("pesdb") }
/// The career works on its own copy of the pesdb (made from the original backup, never from the game folder).
pub fn karriere_pesdb_anlegen(karriere: &Path, welt: &Path) -> Result<(), String> {
    let to = karriere_pesdb(karriere);
    if to.join("PlayerAssignment.bin").exists() { return Ok(()); }
    fort(3, 0);
    let mut files = vec![];
    copy_dir(&karriere.join("original").join(welt_name(welt)).join("common/etc/pesdb"), &to, &mut files, Path::new(""))?;
    pesdb_ergaenzen(karriere, &spielordner()).map(|_| ())
}
/// The database files of a world (common/etc/pesdb).
pub const PESDB_DATEIEN: [&str; 9] = ["Team.bin", "Player.bin", "PlayerAssignment.bin", "Competition.bin", "CompetitionEntry.bin", "CompetitionRegulation.bin", "Coach.bin", "Tactics.bin", "TacticsFormation.bin"]; // roh
/// A database file from the game's own CPK archives, packed as it is there.
/// shortcut: the biggest copy wins (as in pesdb::quelle_fuer), not the game's real load order; compare with the game if a world looks wrong.
pub fn pesdb_aus_cpk(spiel: &Path, name: &str) -> Option<Vec<u8>> {
    type Index = std::collections::HashMap<String, (u64, PathBuf)>;
    static CACHE: std::sync::Mutex<Option<(PathBuf, Index)>> = std::sync::Mutex::new(None);
    let datei = format!("common/etc/pesdb/{name}").to_ascii_lowercase(); // roh
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if c.as_ref().map_or(true, |x| x.0 != spiel) {
        let mut idx = Index::new();
        for a in ["Data", "download"].iter().flat_map(|d| cz::cpk::find_files(&spiel.join(d), 1)) {
            let Ok(k) = cz::cpk::Cpk::open(&a) else { continue };
            for (n, e) in k.files.into_iter().filter(|(n, _)| n.starts_with("common/etc/pesdb/")) { // roh
                if idx.get(&n).map_or(true, |x| e.extract_size > x.0) { idx.insert(n, (e.extract_size, a.clone())); }
            }
        }
        *c = Some((spiel.to_path_buf(), idx));
    }
    let (_, a) = c.as_ref()?.1.get(&datei)?;
    cz::cpk::Cpk::open(a).ok()?.read(&datei).ok()
}
/// A database file as it lies in `dir`; when it is missing in a folder of the game, the game's own from its CPKs
/// (Fabian 30.11.). Only a missing file falls back: an unreadable one stays an error.
pub fn pesdb_roh(dir: &Path, name: &str) -> std::io::Result<Vec<u8>> {
    std::fs::read(dir.join(name)).or_else(|e| {
        if e.kind() != std::io::ErrorKind::NotFound { return Err(e); }
        spielordner_aus(dir).and_then(|g| pesdb_aus_cpk(&g, name)).ok_or(e)
    })
}
/// Files the career's own database copy lacks, from the game's CPKs; existing files are never touched. The names written.
pub fn pesdb_ergaenzen(karriere: &Path, spiel: &Path) -> Result<Vec<&'static str>, String> {
    let d = karriere_pesdb(karriere);
    let mut neu = vec![];
    for f in PESDB_DATEIEN.into_iter().filter(|f| !d.join(f).exists()) {
        let Some(b) = pesdb_aus_cpk(spiel, f) else { continue };
        atomic_write(&d.join(f), &b)?;
        log(&format!("Datenbank: {f} fehlte, aus den CPK-Dateien des Spiels ergänzt"));
        neu.push(f);
    }
    Ok(neu)
}
pub fn asg_laden(pesdb: &Path) -> Result<([u8; 8], Vec<Asg>), String> {
    let raw = pesdb_roh(pesdb, "PlayerAssignment.bin").map_err(|e| format!("PlayerAssignment.bin: {e}"))?;
    let (h, d) = unpack(&raw)?;
    Ok((h, asg_parse(&d)))
}
pub fn pesdb_datei(pesdb: &Path, name: &str) -> Result<Vec<u8>, String> {
    let raw = pesdb_roh(pesdb, name).map_err(|e| format!("{name}: {e}"))?;
    if raw.len() > 8 && raw[3..8].eq_ignore_ascii_case(b"WESYS") { Ok(unpack(&raw)?.1) } else { Ok(raw) }
}
/// Writes PlayerAssignment.bin of the career copy: backup (the last five kept), atomic write, read back and compare
/// every record with the intended list, otherwise the backup goes back.
/// Writes Player.bin (when given) and PlayerAssignment.bin of the career copy: backup of both (the last five kept),
/// atomic writes, read back and compared; on a difference both backups go back.
pub fn pesdb_schreiben(karriere: &Path, player: Option<&[u8]>, head: [u8; 8], a: Option<&[Asg]>) -> Result<(), String> {
    let pesdb = karriere_pesdb(karriere);
    // the backup of exactly this state; on an error it goes back, never an older one (QA-2)
    let sich = sichern(karriere)?;
    let res = (|| {
        if let Some(b) = player { atomic_write(&pesdb.join("Player.bin.neu"), b)?; }
        match a { Some(a) => asg_schreiben(karriere, head, a)?, None => {} }
        if player.is_some() { std::fs::rename(pesdb.join("Player.bin.neu"), pesdb.join("Player.bin")).map_err(|e| e.to_string())?; }
        if let Some(b) = player { if std::fs::read(pesdb.join("Player.bin")).ok().as_deref() != Some(b) { return Err(crate::tf!("fl.schreiben_ab", "Player.bin")); } }
        Ok(())
    })();
    if res.is_err() {
        let _ = std::fs::remove_file(pesdb.join("Player.bin.neu"));
        for f in ["Player.bin", "PlayerAssignment.bin"] { if sich.join(f).exists() { let _ = std::fs::copy(sich.join(f), pesdb.join(f)); } }
    }
    res
}
/// Backup of Player.bin and PlayerAssignment.bin of the career copy before a write (the last five kept).
fn sichern(karriere: &Path) -> Result<PathBuf, String> {
    let pesdb = karriere_pesdb(karriere);
    let sich = karriere.join("pesdb-sicherungen");
    let dir = sich.join(stamp());
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for f in ["Player.bin", "PlayerAssignment.bin"] { let _ = std::fs::copy(pesdb.join(f), dir.join(f)); }
    let mut old: Vec<PathBuf> = std::fs::read_dir(&sich).map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect()).unwrap_or_default();
    old.sort();
    while old.len() > 5 { let _ = std::fs::remove_dir_all(old.remove(0)); }
    Ok(dir)
}
/// Live writing: the changed files of the career copy also into its livecpk folder, when the career was loaded there
/// once (S/livecpk/<cpk>/common/etc/pesdb); atomic, compared by SHA-256, the previous file back on a difference.
pub fn spiegeln(karriere: &Path, s: &Path, cpk: &str, dateien: &[&str]) -> Result<(), String> {
    let ziel = s.join("livecpk").join(cpk).join("common/etc/pesdb");
    if !ziel.is_dir() { return Ok(()); }
    for f in dateien {
        let b = std::fs::read(karriere_pesdb(karriere).join(f)).map_err(|e| format!("{f}: {e}"))?;
        let p = ziel.join(f);
        let vorher = std::fs::read(&p).ok();
        atomic_write(&p, &b)?;
        if std::fs::read(&p).map(|x| sha256_hex(&x)).ok() != Some(sha256_hex(&b)) {
            if let Some(v) = vorher { let _ = atomic_write(&p, &v); }
            return Err(crate::tf!("fl.weicht_ab", f));
        }
    }
    Ok(())
}
/// The clubs whose record differs between two states of CompetitionEntry.bin (both sides of every change).
pub fn liga_wechsler(alt: &[u8], neu: &[u8]) -> Vec<u32> {
    let mut v: Vec<u32> = alt.chunks_exact(12).zip(neu.chunks_exact(12)).filter(|(a, b)| a != b).flat_map(|(a, b)| [le32(a, 0), le32(b, 0)]).collect();
    v.sort();
    v.dedup();
    v
}
/// Promotion and relegation into CompetitionEntry.bin of the career copy (Discord edwinsyah 22.12.: the database kept
/// the leagues of the career's start). `ligen`: name, competition id and club ids of every CalcioM league. Clubs only
/// swap records in closed rings (A down, B up), so no club is lost or in two leagues; record number, place, league id
/// and all cup and European records stay. A league without an id or with another number of records is left out and
/// logged; a club that moved into or out of it keeps its old record. Returns the clubs that changed (empty: not written).
pub fn ligen_schreiben(pesdb: &Path, ligen: &[(String, Option<u16>, Vec<u32>)]) -> Result<Vec<u32>, String> {
    let p = pesdb.join("CompetitionEntry.bin");
    let roh = std::fs::read(&p).map_err(|e| format!("CompetitionEntry.bin: {e}"))?;
    let (kopf, alt) = unpack(&roh)?;
    let mut saetze: HashMap<u16, Vec<usize>> = HashMap::new();
    for o in (0..alt.len() / 12).map(|i| i * 12) { saetze.entry(alt[o + 8] as u16 | (alt[o + 11] as u16) << 8).or_default().push(o); }
    let (mut soll, mut orte, mut aus) = (HashMap::new(), vec![], vec![]);
    for (l, (name, cid, teams)) in ligen.iter().enumerate() {
        let Some(cid) = cid else { aus.push(format!("{name} (keine Liga-ID)")); continue }; // roh
        let s = saetze.get(cid).map_or(&[][..], |v| &v[..]);
        if s.len() != teams.len() { aus.push(format!("{name} ({} Klubs, {} Sätze)", teams.len(), s.len())); continue; } // roh
        soll.extend(teams.iter().map(|&t| (t, l)));
        orte.extend(s.iter().map(|&o| (l, o)));
    }
    // every club in the wrong league: (from, to, its record)
    let mut wege: Vec<(usize, usize, usize)> = orte.into_iter().filter_map(|(l, o)| soll.get(&le32(&alt, o)).filter(|&&z| z != l).map(|&z| (l, z, o))).collect();
    let (mut neu, mut offen) = (alt.clone(), 0);
    while let Some(&(von, nach, ort)) = wege.first() {
        // the shortest way back from `nach` to `von` closes the ring
        let mut ueber: HashMap<usize, usize> = HashMap::new(); // league → the move that reached it
        let mut rand = std::collections::VecDeque::from([nach]);
        while let Some(l) = rand.pop_front() {
            if l == von { break; }
            for (i, w) in wege.iter().enumerate().skip(1) { if w.0 == l && w.1 != nach && !ueber.contains_key(&w.1) { ueber.insert(w.1, i); rand.push_back(w.1); } }
        }
        let (mut l, mut ring) = (von, vec![0]);
        if ueber.contains_key(&von) {
            // backwards: the record a club leaves takes the club that comes into its league
            let mut frei = ort;
            while l != nach { let i = ueber[&l]; neu[frei..frei + 4].copy_from_slice(&alt[wege[i].2..wege[i].2 + 4]); frei = wege[i].2; ring.push(i); l = wege[i].0; }
            neu[frei..frei + 4].copy_from_slice(&alt[ort..ort + 4]);
        } else { offen += 1; }
        ring.sort();
        for i in ring.into_iter().rev() { wege.remove(i); }
    }
    let bericht = if aus.is_empty() && offen == 0 { String::new() } else { format!("Ligen für FL27: ausgelassen: {}; {offen} Klubs ohne Tausch", aus.join(", ")) }; // roh
    // written every day: the same note goes into the log only once
    static ZULETZT: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let mut z = ZULETZT.lock().unwrap_or_else(|e| e.into_inner());
    if *z != bericht { if !bericht.is_empty() { log(&bericht); } *z = bericht; }
    drop(z);
    let wechsler = liga_wechsler(&alt, &neu);
    if wechsler.is_empty() { return Ok(wechsler); }
    let r = atomic_write(&p, &pack(kopf, &neu)).and_then(|_| if pesdb_datei(pesdb, "CompetitionEntry.bin")? == neu { Ok(()) } else { Err(crate::tf!("fl.schreiben_ab", "CompetitionEntry.bin")) }); // roh
    if let Err(e) = r { let _ = std::fs::write(&p, &roh); return Err(e); }
    log(&format!("Ligen für FL27: {} Klubs in CompetitionEntry.bin umgesetzt", wechsler.len())); // roh
    Ok(wechsler)
}
pub fn asg_schreiben(karriere: &Path, head: [u8; 8], a: &[Asg]) -> Result<(), String> {
    let pesdb = karriere_pesdb(karriere);
    let dir = sichern(karriere)?;
    let p = pesdb.join("PlayerAssignment.bin");
    let res = atomic_write(&p, &pack(head, &asg_bytes(a))).and_then(|_| {
        let (_, back) = asg_laden(&pesdb)?;
        if back == a { Ok(()) } else { Err(crate::tf!("fl.schreiben_ab", "PlayerAssignment.bin")) }
    });
    if res.is_err() { let _ = std::fs::copy(dir.join("PlayerAssignment.bin"), &p); }
    res
}
/// Puts the career's pesdb into S/livecpk/PESM_Karriere (copy of all pesdb files plus character0 of the world),
/// checks every copied file by SHA-256 and rolls back on a difference. The game must be closed.
// ---------------------------------------------------------------- formation (TacticsFormation.bin, docs/FORSCHUNG-TAKTIK.md)
fn le32(d: &[u8], o: usize) -> u32 { u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) }
/// The places of a team's records in Tactics.bin, Plan A first: the record whose bit 24 is 0 is Plan A, the one with 1
/// Plan B (docs/FORSCHUNG-TAKTIK.md). Most worlds list Plan A first, but not all: GigaPack has 78 teams with Plan B
/// first (Discord StephoSlash 20.12.: Spartak Pleven 73862, records 38309 B and 38310 A). CalcioM took the first record
/// for Plan A, so its 4-3-3 went into Plan B and the match was played with the world's own Plan A, a back three.
/// The order within the same mark stays the file's.
pub fn plan_orte(t: &[u8], team: u32) -> Vec<usize> {
    let mut orte: Vec<usize> = (0..t.len() / 12).map(|i| i * 12).filter(|&o| le32(t, o + 4) == team).collect();
    orte.sort_by_key(|&o| le32(t, o + 8) >> 24 & 1);
    orte
}
/// The formation id the game uses for a team: its Plan A record (see plan_orte; with Plan A first in the file, the
/// first record, as confirmed in game 22.11.).
fn formation_kennung(pesdb: &Path, team: u32) -> Result<u32, String> {
    let (_, t) = unpack(&std::fs::read(pesdb.join("Tactics.bin")).map_err(|e| format!("Tactics.bin: {e}"))?)?;
    plan_orte(&t, team).first().map(|&o| le32(&t, o)).ok_or_else(|| crate::tf!("fl.tactics", team)) // roh
}
/// Position codes (0 GK … 12 CF) of the formation the game uses for a team, in the order of its places 0..10.
pub fn formation_codes(pesdb: &Path, team: u32) -> Result<Vec<u8>, String> {
    let k = formation_kennung(pesdb, team)?;
    let (_, f) = unpack(&std::fs::read(pesdb.join("TacticsFormation.bin")).map_err(|e| format!("TacticsFormation.bin: {e}"))?)?;
    let mut v: Vec<(u16, u8)> = (0..f.len() / 12).map(|i| i * 12).filter(|&o| le32(&f, o) == k).map(|o| (u16::from_le_bytes([f[o + 10], f[o + 11]]), le32(&f, o + 4) as u8)).filter(|x| x.0 >> 4 == 0).collect();
    v.sort();
    Ok(v.into_iter().map(|x| x.1).collect())
}
/// Where the game lets each position code stand, as (depth from, to, width from, to), by code 0 GK … 12 CF: the ranges
/// all formations of the FL27 world use (_FL26MyWorld, 1,021 teams, both records, all three sets). Reddit 14.12.
/// (dr_Primus): a 3-5-2 from CalcioM came into the game as 4-3-3. Its outer centre-backs stood at width 29 and 75, outside
/// 30..73 where all 124 three-at-the-back teams of the world have theirs; 4-2-3-1 (wingers at depth 33) and 5-3-2
/// (full-backs at depth 16) were outside too, only 4-3-3 and 4-4-2 inside. Read from the data, not from the game's code.
pub const ZONEN: [(u8, u8, u8, u8); 13] = [(3, 3, 52, 52), (7, 11, 30, 73), (9, 15, 9, 20), (9, 15, 84, 96), (16, 25, 24, 80), (17, 34, 15, 90),
    (16, 34, 8, 20), (16, 34, 84, 97), (26, 34, 21, 83), (35, 44, 10, 20), (35, 44, 84, 94), (35, 43, 22, 82), (39, 46, 34, 70)];
/// A place moved into its code's zone (ZONEN); the code stays.
pub fn in_zone(p: (u8, u8, u8)) -> (u8, u8, u8) {
    let z = ZONEN[p.0.min(12) as usize];
    (p.0, p.1.clamp(z.0, z.1), p.2.clamp(z.2, z.3))
}
/// A spot of the CalcioM tactics board (x 0 left .. 1 right, y 0 own goal .. 1 opponent goal) as the game's place for
/// position code `code`: depth 3..47, width 0..104, inside the code's zone.
pub fn platz_aus_lage(code: u8, x: f32, y: f32) -> (u8, u8, u8) {
    in_zone((code, (3.0 + (y - 0.04).max(0.0) / 0.82 * 40.0).round().clamp(0.0, 47.0) as u8, (x * 104.0).round().clamp(0.0, 104.0) as u8))
}
/// Writes a formation for a team: place i gets (position code, depth 0..47, width 0..104) in all three sets, so the
/// game shows it whatever set it starts with. Returns whether the file changed.
pub fn formation_schreiben(pesdb: &Path, team: u32, plaetze: &[(u8, u8, u8)]) -> Result<bool, String> { formation_schreiben_saetze(pesdb, team, [plaetze, plaetze, plaetze]) }
/// The same with its own places per set (Fabian 24.11., three formations: 0 kick-off, 1 and 2 with and
/// against the ball – which of 1/2 is which is not confirmed in the game yet).
pub fn formation_schreiben_saetze(pesdb: &Path, team: u32, saetze: [&[(u8, u8, u8)]; 3]) -> Result<bool, String> {
    if saetze.iter().any(|plaetze| plaetze.len() != 11 || plaetze.iter().any(|p| p.0 > 12 || p.1 > 47 || p.2 > 104)) { return Err(crate::inhalt::t("fl.formation").into()); } // roh
    let k = formation_kennung(pesdb, team)?;
    let p = pesdb.join("TacticsFormation.bin");
    let (kopf, mut f) = unpack(&std::fs::read(&p).map_err(|e| format!("TacticsFormation.bin: {e}"))?)?;
    let orte: Vec<usize> = (0..f.len() / 12).map(|i| i * 12).filter(|&o| le32(&f, o) == k).collect();
    let alt = f.clone();
    for o in orte {
        let w = u16::from_le_bytes([f[o + 10], f[o + 11]]);
        let (platz, satz) = ((w & 15) as usize, ((w >> 4) as usize).min(2));
        if platz >= 11 { continue; }
        // every place inside its code's zone (ZONEN): with places outside, FL27 showed the world's 4-3-3 (Reddit 14.12.)
        let (c, t, q) = in_zone(saetze[satz][platz]);
        f[o + 4..o + 8].copy_from_slice(&(c as u32).to_le_bytes());
        f[o + 8] = t;
        f[o + 9] = q;
    }
    if f == alt { return Ok(false); }
    atomic_write(&p, &pack(kopf, &f))?;
    Ok(true)
}
/// Sliders of a team in the game (Tactics.bin, Plan A record; confirmed in game 22.11.: shown value = half-byte + 1):
/// compactness (half-byte 0), support range (1) and defensive line (2), each 1..10; None leaves a value as it is.
pub fn regler_schreiben(pesdb: &Path, team: u32, kompakt: Option<u8>, unterstuetzung: Option<u8>, linie: Option<u8>) -> Result<bool, String> { regler_schreiben_satz(pesdb, team, 0, kompakt, unterstuetzung, linie) }
/// The record of set `satz` (0/1) of a team in Tactics.bin: the one whose bit 24 says so (docs/FORSCHUNG-TAKTIK.md),
/// else the team's `satz`-th record.
fn satz_ort(t: &[u8], team: u32, satz: usize) -> Result<usize, String> {
    let orte = plan_orte(t, team);
    orte.iter().copied().find(|&o| (le32(t, o + 8) >> 24 & 1) as usize == satz).or_else(|| orte.get(satz).copied()).ok_or_else(|| crate::tf!("fl.tactics", team)) // roh
}
/// The sliders into set `satz` (1: the second set, the opponent's Plan B, feature gegner_fl27, unconfirmed in the game).
pub fn regler_schreiben_satz(pesdb: &Path, team: u32, satz: usize, kompakt: Option<u8>, unterstuetzung: Option<u8>, linie: Option<u8>) -> Result<bool, String> {
    let p = pesdb.join("Tactics.bin");
    let (kopf, mut t) = unpack(&std::fs::read(&p).map_err(|e| format!("Tactics.bin: {e}"))?)?;
    let o = satz_ort(&t, team, satz)?; // Plan A for set 0 (StephoSlash 20.12.)
    let alt = le32(&t, o + 8);
    let mut v = alt;
    for (sh, w) in [(0u32, kompakt), (4, unterstuetzung), (8, linie)] {
        if let Some(w) = w { v = (v & !(15 << sh)) | (((w.clamp(1, 10) - 1) as u32) << sh); }
    }
    if v == alt { return Ok(false); }
    t[o + 8..o + 12].copy_from_slice(&v.to_le_bytes());
    atomic_write(&p, &pack(kopf, &t))?;
    Ok(true)
}
/// The seven team switches of the game plan (Tactics.bin set 0, read in game 29.11. with Fabian on FC St. Pauli: one bit
/// each, flipped in five starts): attack style 25 (1 possession), build-up 30 (1 short), attacking area 28 (1 centre),
/// positioning 23 (1 flexible), defensive style 29 (1 all-out defence), containment area 27 (1 wide), pressing 26
/// (1 conservative). `w` in that order, in Tactic's own encoding, which is the same; the other bits stay. (Plain values:
/// this file is part of the calciom-speicher binary too, which has no game module.)
pub fn schalter_schreiben(pesdb: &Path, team: u32, w: [u8; 7]) -> Result<bool, String> { schalter_schreiben_satz(pesdb, team, 0, w) }
/// The switches into set `satz` (see regler_schreiben_satz).
pub fn schalter_schreiben_satz(pesdb: &Path, team: u32, satz: usize, w: [u8; 7]) -> Result<bool, String> {
    let p = pesdb.join("Tactics.bin");
    let (kopf, mut d) = unpack(&std::fs::read(&p).map_err(|e| format!("Tactics.bin: {e}"))?)?;
    let o = satz_ort(&d, team, satz)?; // Plan A for set 0 (StephoSlash 20.12.)
    let alt = le32(&d, o + 8);
    let mut v = alt;
    for (bit, w) in [25u32, 30, 28, 23, 29, 27, 26].into_iter().zip(w) {
        v = (v & !(1 << bit)) | (((w & 1) as u32) << bit);
    }
    if v == alt { return Ok(false); }
    d[o + 8..o + 12].copy_from_slice(&v.to_le_bytes());
    atomic_write(&p, &pack(kopf, &d))?;
    Ok(true)
}
/// A team's game plan (sliders and switches, Tactics.bin Plan A record) back to the one in `original`.
pub fn plan_zurueck(pesdb: &Path, original: &Path, team: u32) -> Result<bool, String> { plan_zurueck_satz(pesdb, original, team, 0) }
/// The same for set `satz` (1: the second set, after the feature gegner_fl27 is switched off).
pub fn plan_zurueck_satz(pesdb: &Path, original: &Path, team: u32, satz: usize) -> Result<bool, String> {
    let lesen = |d: &Path| -> Result<(Vec<u8>, usize, Vec<u8>), String> {
        let (kopf, d) = unpack(&pesdb_roh(d, "Tactics.bin").or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { pesdb_aus_cpk(&spielordner(), "Tactics.bin").ok_or(e) } else { Err(e) }).map_err(|e| format!("Tactics.bin: {e}"))?)?;
        let o = satz_ort(&d, team, satz)?; // Plan A for set 0 (StephoSlash 20.12.)
        Ok((d, o, kopf.to_vec()))
    };
    let ((alt, oa, _), (mut d, o, kopf)) = (lesen(original)?, lesen(pesdb)?);
    if d[o + 8..o + 12] == alt[oa + 8..oa + 12] { return Ok(false); }
    d[o + 8..o + 12].copy_from_slice(&alt[oa + 8..oa + 12]);
    atomic_write(&pesdb.join("Tactics.bin"), &pack(kopf.as_slice().try_into().map_err(|_| "Tactics.bin")?, &d))?;
    Ok(true)
}
/// Set 0 of a team's formation record `rec` (0 Plan A, the one the game uses, 1 Plan B): (code, depth, width) × 11.
pub fn formation_satz(pesdb: &Path, team: u32, rec: usize) -> Option<Vec<(u8, u8, u8)>> {
    let (_, t) = unpack(&std::fs::read(pesdb.join("Tactics.bin")).ok()?).ok()?;
    let k = plan_orte(&t, team).get(rec).map(|&o| le32(&t, o))?;
    let (_, f) = unpack(&std::fs::read(pesdb.join("TacticsFormation.bin")).ok()?).ok()?;
    formation_aus(&f, k)
}
fn formation_aus(f: &[u8], k: u32) -> Option<Vec<(u8, u8, u8)>> {
    let mut v: Vec<(u16, (u8, u8, u8))> = (0..f.len() / 12).map(|i| i * 12).filter(|&o| le32(f, o) == k).map(|o| (u16::from_le_bytes([f[o + 10], f[o + 11]]), (le32(f, o + 4) as u8, f[o + 8], f[o + 9]))).filter(|x| x.0 >> 4 == 0).collect();
    v.sort_by_key(|x| x.0);
    (v.len() == 11).then(|| v.into_iter().map(|x| x.1).collect())
}
/// Every team's formation (both records) of a world: team id → [Plan A, Plan B] (see plan_orte).
pub fn alle_formationen(pesdb: &Path) -> std::collections::HashMap<u32, Vec<Vec<(u8, u8, u8)>>> {
    let mut out: std::collections::HashMap<u32, Vec<Vec<(u8, u8, u8)>>> = Default::default();
    let (Some(t), Some(f)) = (std::fs::read(pesdb.join("Tactics.bin")).ok().and_then(|b| unpack(&b).ok()), std::fs::read(pesdb.join("TacticsFormation.bin")).ok().and_then(|b| unpack(&b).ok())) else { return out };
    let mut orte: Vec<usize> = (0..t.1.len() / 12).map(|i| i * 12).collect();
    orte.sort_by_key(|&o| le32(&t.1, o + 8) >> 24 & 1); // stable: Plan A of every team before its Plan B
    for o in orte {
        if let Some(x) = formation_aus(&f.1, le32(&t.1, o)) { out.entry(le32(&t.1, o + 4)).or_default().push(x); }
    }
    out
}
/// A team without a record in Tactics.bin gets two (Discord StephoSlash 20.12.: 38 clubs of GigaPack have none, among
/// them Lippói KSE 71964; CalcioM could then write neither formation nor game plan, the match ran with whatever FL27
/// makes of it). Plan A and Plan B are copies of the first team that has both, under two new ids after the highest one
/// (Tactics.bin is sorted by id), each with its 33 TacticsFormation.bin rows; CalcioM writes its own formation over them
/// right after. Not confirmed in the game yet that FL27 takes the new records (restart needed). Returns whether written.
pub fn tactics_anlegen(pesdb: &Path, team: u32) -> Result<bool, String> {
    let pt = pesdb.join("Tactics.bin");
    let (kt, mut t) = unpack(&std::fs::read(&pt).map_err(|e| format!("Tactics.bin: {e}"))?)?;
    if !plan_orte(&t, team).is_empty() { return Ok(false); }
    let pf = pesdb.join("TacticsFormation.bin");
    let (kf, mut f) = unpack(&std::fs::read(&pf).map_err(|e| format!("TacticsFormation.bin: {e}"))?)?;
    let zeilen = |k: u32| -> Vec<usize> { (0..f.len() / 12).map(|i| i * 12).filter(|&o| le32(&f, o) == k).collect() };
    // the template: the first team with a Plan A and a Plan B, each with all 33 rows
    let mut teams: Vec<u32> = (0..t.len() / 12).map(|i| le32(&t, i * 12 + 4)).collect();
    teams.dedup();
    let vorlage = teams.into_iter().find_map(|tm| {
        let o = plan_orte(&t, tm);
        if o.len() != 2 || le32(&t, o[0] + 8) >> 24 & 1 != 0 || le32(&t, o[1] + 8) >> 24 & 1 != 1 { return None; }
        let (za, zb) = (zeilen(le32(&t, o[0])), zeilen(le32(&t, o[1])));
        (za.len() == 33 && zb.len() == 33).then(|| [(le32(&t, o[0] + 8), za), (le32(&t, o[1] + 8), zb)])
    }).ok_or_else(|| crate::tf!("fl.keine_vorlage", "Tactics.bin"))?; // roh
    let max = (0..t.len() / 12).map(|i| le32(&t, i * 12)).max().unwrap_or(0);
    for (i, (wert, rows)) in vorlage.into_iter().enumerate() {
        let k = max + 1 + i as u32;
        for x in [k, team, wert] { t.extend(x.to_le_bytes()); }
        for o in rows {
            let mut r = f[o..o + 12].to_vec();
            r[..4].copy_from_slice(&k.to_le_bytes());
            f.extend(r);
        }
    }
    atomic_write(&pf, &pack(kf, &f))?;
    atomic_write(&pt, &pack(kt, &t))?;
    Ok(true)
}
/// The name of a formation as the game shows it („4-2-1-3“): the defenders, the midfield in rows by depth (gap of 4
/// or more), a second striker as a row of his own, the wingers and the centre forward together in front.
pub fn formation_name(p: &[(u8, u8, u8)]) -> String {
    let abwehr = p.iter().filter(|x| (1..=3).contains(&x.0)).count();
    let mut mitte: Vec<u8> = p.iter().filter(|x| (4..=8).contains(&x.0)).map(|x| x.1).collect();
    mitte.sort();
    let mut reihen: Vec<usize> = vec![abwehr];
    let mut vorher: Option<u8> = None;
    for d in mitte { if vorher.map_or(true, |v| d >= v + 4) { reihen.push(1); } else { *reihen.last_mut().unwrap() += 1; } vorher = Some(d); }
    let hs = p.iter().filter(|x| x.0 == 11).count();
    if hs > 0 { reihen.push(hs); }
    let vorn = p.iter().filter(|x| matches!(x.0, 9 | 10 | 12)).count();
    if vorn > 0 { reihen.push(vorn); }
    reihen.iter().filter(|&&n| n > 0).map(|n| n.to_string()).collect::<Vec<_>>().join("-")
}
/// The places in the order the world's data use: keeper, centre-backs, right back, left back, defensive, central, right,
/// left midfield, attacking midfield, right, left wing, second striker, centre forward; on the same role right before left.
pub fn formation_ordnen<T>(p: &mut [(u8, u8, u8, T)]) {
    let rang = |c: u8| [0u8, 1, 3, 2, 4, 5, 7, 6, 8, 10, 9, 11, 12].iter().position(|&x| x == c).unwrap_or(13);
    p.sort_by_key(|x| (rang(x.0), std::cmp::Reverse(x.2)));
}
/// The eleven in the order of the game's formation: each place takes the player whose CalcioM slot (or position) fits
/// its code best, so nobody ends up on the wrong place when the formation itself is the world's (opponents).
pub fn nach_formation(codes: &[u8], elf: &[(u8, u32)]) -> Vec<u32> {
    let gruppe = |c: u8| match c { 0 => 0, 1..=3 => 1, 4..=8 => 2, _ => 3 };
    let seite = |c: u8| -> i32 { match c { 2 | 6 | 9 => -1, 3 | 7 | 10 => 1, _ => 0 } };
    let mut frei: Vec<(u8, u32)> = elf.to_vec();
    let mut out = vec![0u32; codes.len()];
    let mut offen: Vec<usize> = vec![];
    for (i, &c) in codes.iter().enumerate() {
        if let Some(j) = frei.iter().position(|x| x.0 == c) { out[i] = frei.remove(j).1; } else { offen.push(i); }
    }
    for i in offen {
        let c = codes[i];
        let j = (0..frei.len()).min_by_key(|&j| { let x = frei[j].0; ((gruppe(x) as i32 - gruppe(c) as i32).abs() * 10 + (seite(x) - seite(c)).abs(), j) });
        if let Some(j) = j { out[i] = frei.remove(j).1; }
    }
    out
}
/// Every file of the career's pesdb that differs in the game's copy is written again (the live writing keeps only
/// Player.bin and PlayerAssignment.bin current; formation and tactics changes would otherwise never reach the game).
/// Returns the names of the files written.
pub fn karriere_abgleichen(karriere: &Path, s: &Path, cpk: &str) -> Result<Vec<String>, String> {
    let dst = s.join("livecpk").join(cpk).join("common/etc/pesdb");
    wache(&dst);
    let mut out = vec![];
    for e in std::fs::read_dir(karriere_pesdb(karriere)).map_err(|e| format!("{}: {e}", karriere_pesdb(karriere).display()))?.flatten() {
        if !e.path().is_file() { continue; }
        let b = std::fs::read(e.path()).map_err(|x| format!("{}: {x}", e.path().display()))?;
        let ziel = dst.join(e.file_name());
        if std::fs::read(&ziel).ok().as_deref() != Some(&b[..]) { atomic_write(&ziel, &b)?; out.push(e.file_name().to_string_lossy().to_string()); }
    }
    Ok(out)
}
pub fn karriere_laden(karriere: &Path, s: &Path, welt: &Path, cpk: &str) -> Result<(), String> {
    if fl27_pid().is_some() { return Err(crate::inhalt::t("fl.erst_beenden").into()); }
    let root = s.join("livecpk").join(cpk);
    wache(&root);
    let backup = karriere.join("cpk-vorher").join(stamp());
    if root.exists() { let mut f = vec![]; copy_dir(&root, &backup, &mut f, Path::new(""))?; }
    let result = (|| -> Result<(), String> {
        let src = karriere_pesdb(karriere);
        let dst = root.join("common/etc/pesdb");
        std::fs::create_dir_all(&dst).map_err(|e| format!("{}: {e}", dst.display()))?;
        for e in std::fs::read_dir(&src).map_err(|e| format!("{}: {e}", src.display()))? {
            let e = e.map_err(|e| e.to_string())?;
            let b = std::fs::read(e.path()).map_err(|x| format!("{}: {x}", e.path().display()))?;
            atomic_write(&dst.join(e.file_name()), &b)?;
        }
        let ch = root.join("common/character0");
        // a world read straight from the game's CPKs has no unpacked character0 (Reddit 25.11.: "character/0 missing"); the
        // game then keeps its own, nothing to copy
        let quelle = welt.join("common/character0");
        if !ch.exists() && quelle.is_dir() { let mut f = vec![]; copy_dir(&quelle, &ch, &mut f, Path::new(""))?; }
        Ok(())
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&root);
        if backup.exists() { let mut f = vec![]; let _ = copy_dir(&backup, &root, &mut f, Path::new("")); }
        return Err(e);
    }
    Ok(())
}
/// sider.ini: backup, career line and Direktstart in, write, read back; on a difference the backup goes back.
pub fn sider_ini_anwenden(karriere: &Path, s: &Path, f: impl Fn(&str) -> Result<String, String>) -> Result<bool, String> {
    if fl27_pid().is_some() { return Err(crate::inhalt::t("fl.erst_beenden").into()); }
    let p = s.join("sider.ini");
    let raw = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let (text, utf8) = ini_text(&raw);
    let neu = f(&text)?;
    if neu == text { return Ok(false); }
    let _ = karriere;
    let b = s.join(format!("sider.ini.bak-calciom-{}", zeit())); // Übergabe §8.1: backup next to sider.ini
    wache(&b);
    std::fs::write(&b, &raw).map_err(|e| e.to_string())?;
    if let Err(e) = atomic_write(&p, &ini_bytes(&neu, utf8)) { let _ = std::fs::write(&p, &raw); return Err(e); }
    Ok(true)
}
/// The text of a settings file without losing a byte: UTF-8, or (false) an old Windows editor's file, each byte one character.
pub fn ini_text(b: &[u8]) -> (String, bool) {
    match std::str::from_utf8(b) { Ok(t) => (t.to_string(), true), Err(_) => (b.iter().map(|&x| x as char).collect(), false) }
}
/// The way back; a character the old encoding does not have becomes "?" (CalcioM itself only adds ASCII lines).
pub fn ini_bytes(t: &str, utf8: bool) -> Vec<u8> {
    if utf8 { t.as_bytes().to_vec() } else { t.chars().map(|c| u8::try_from(c as u32).unwrap_or(b'?')).collect() }
}

/// The three Lua modules carry a small CalcioM addition (§4). Missing addition: if the file is exactly the known
/// original (SHA-256), it is backed up and replaced by the patched copy; a changed module is only reported.
pub const MODULE: [(&str, &str); 3] = [("modules/lib/CommonLib.lua", "CommonLib"), ("modules/common/weather.lua", "weather"), ("modules/common/stadiums.lua", "stadiums")];
/// CalcioM's own two modules right before a match (Fabian 30.11.: never start with old ones): the file in the game is
/// the one this CalcioM ships and sider.ini loads it. FL27 loads them once, so while it runs an old one needs a restart.
pub fn eigene_module_aktuell(s: &Path, assets: &Path, direktstart: bool) -> Result<(), String> {
    let ini = std::fs::read_to_string(s.join("sider.ini")).map_err(|e| format!("{}: {e}", s.join("sider.ini").display()))?;
    for (ordner, n) in [("livepatch", "pesm-livepatch.lua"), ("direktmatch", "calciom_direktmatch.lua")] { // roh
        if ordner == "direktmatch" && !direktstart { continue; } // roh
        let soll = std::fs::read(assets.join(ordner).join(n)).map_err(|_| crate::tf!("ui.fl27.modul_vorlage", n))?;
        if std::fs::read(s.join("modules").join(n)).ok().as_deref() != Some(&soll[..]) { return Err(crate::tf!("ui.fl27.modul_alt", n)); }
        let an = ini.lines().any(|z| { let z = z.trim(); z.starts_with("lua.module") && z.contains(&format!("\"{n}\"")) });
        if !an { return Err(crate::tf!("ui.fl27.modul_ini", n)); }
    }
    Ok(())
}
pub fn module_pruefen(s: &Path, assets: &Path, karriere: &Path, reparieren: bool) -> Vec<String> {
    let mut out = vec![];
    for (rel, name) in MODULE {
        let p = s.join(rel);
        let Ok(b) = std::fs::read(&p) else { out.push(crate::tf!("fl.m.fehlt", rel)); continue };
        if crate::fl27::von_uns(&String::from_utf8_lossy(&b)) {
            // an older CalcioM addition: the function gets the home stadium fallback (29.11.), the rest stays
            if let Some(t) = (name == "stadiums").then(|| stadion_auffrischen(&String::from_utf8_lossy(&b))).flatten() { // roh
                let sich = karriere.join("sicherungen").join(format!("{name}.lua.{}", stamp()));
                let ok = reparieren && std::fs::create_dir_all(sich.parent().unwrap()).and_then(|_| std::fs::write(&sich, &b)).is_ok() && atomic_write(&p, t.as_bytes()).is_ok();
                out.push(if ok { crate::tf!("fl.m.heim_ok", rel) } else { crate::tf!("fl.m.heim_fehlt", rel) });
            }
            continue;
        }
        let orig = std::fs::read_to_string(assets.join(format!("module/{name}.lua.orig.sha256"))).unwrap_or_default();
        // beta 23.11.: other packs ship a different stadiums.lua; the public release has no copy of the original at all
        // (export.sh): the addition goes in at its anchors either way, the copy is only the last resort
        let angepasst = (name == "stadiums").then(|| stadion_einsetzen(&String::from_utf8_lossy(&b))).flatten(); // roh
        if sha256_hex(&b) != orig.trim() && angepasst.is_none() { out.push(crate::tf!("fl.m.weicht_ab", rel)); continue; }
        if !reparieren { out.push(crate::tf!("fl.m.ergaenzung_fehlt", rel)); continue; }
        let sich = karriere.join("sicherungen").join(format!("{name}.lua.{}", stamp()));
        let neu = match angepasst { Some(t) => Ok(t.into_bytes()), None => std::fs::read(assets.join(format!("module/{name}.lua"))).map_err(|e| e.to_string()) };
        let ok = std::fs::create_dir_all(sich.parent().unwrap()).and_then(|_| std::fs::write(&sich, &b)).is_ok()
            && neu.and_then(|n| atomic_write(&p, &n)).is_ok();
        out.push(if ok { crate::tf!("fl.m.wieder", rel) } else { crate::tf!("fl.m.nicht_moeglich", rel) });
    }
    out
}
/// An older CalcioM pesm_stadion (before 29.11.b: without the checks for a stadiums.lua of another pack) replaced by the current one (home stadium without a preset); None when
/// it is current already or not found.
pub fn stadion_auffrischen(t: &str) -> Option<String> {
    let nl = if t.contains("\r\n") { "\r\n" } else { "\n" };
    if t.contains("CalcioM 29.11.b") { return None; }
    let z: Vec<&str> = t.split(nl).collect();
    let von = z.iter().position(|l| l.starts_with("-- CalcioM: Stadion-Vorgabe"))?;
    let bis = von + z[von..].iter().position(|l| *l == "end")?;
    let neu = stadion_einsetzen_funk(nl);
    let mut o: Vec<String> = z[..von].iter().map(|s| s.to_string()).collect();
    o.extend(neu.split(nl).map(str::to_string).take(neu.split(nl).count() - 2));
    o.extend(z[bis + 1..].iter().map(|s| s.to_string()));
    Some(o.join(nl))
}
/// The CalcioM stadium preset put into any stadiums.lua at its anchors: the function before get_new_stadium_path and
/// the exhibition branch (tid 65535) in both places that pick the stadium. None when an anchor is missing.
fn stadion_einsetzen_funk(nl: &str) -> String {
    ["-- CalcioM: Stadion-Vorgabe fuer Freundschaftsspiele aus flw\\stadion.txt.", "-- CalcioM 29.11.b: ohne Vorgabe immer das Heimstadion des Heimteams aus map_teams.txt (fehlt eine Tabelle: normale Wahl).", "local function pesm_stadion(ctx)", "    local f = io.open((ctx.sider_dir or \"\") .. \"flw\\\\stadion.txt\", \"r\")", "    if f then", "        local t = trim(f:read(\"*l\") or \"\")", "        f:close()", "        if t ~= \"\" then", "            local s = string.lower(t)", "            for i, row in ipairs(all_stadiums_map) do", "                if string.lower(row[2] or \"\") == s or string.lower(row[3] or \"\") == s then", "                    return i", "                end", "            end", "            log(\"CalcioM: Stadion-Vorgabe nicht gefunden: \" .. t)", "        end", "    end", "    local tam = type(team_assignment_map) == \"table\" and team_assignment_map or nil", "    local h = ctx.home_team and tam and tam[ctx.home_team]", "    if type(h) ~= \"table\" or type(all_stadiums_map) ~= \"table\" then return nil end", "    h = h[type(random_num_team) == \"number\" and random_num_team or 1] or h[1]", "    for i, row in ipairs(all_stadiums_map) do", "        if string.lower(row[3] or \"\") == string.lower(h[3] or \"\") then", "            return i", "        end", "    end", "    return nil", "end", "", ""].join(nl) // roh
}
pub fn stadion_einsetzen(t: &str) -> Option<String> {
    let nl = if t.contains("\r\n") { "\r\n" } else { "\n" };
    let funk = stadion_einsetzen_funk(nl);
    let anker = "local function get_new_stadium_path(ctx)"; // roh
    if t.matches(anker).count() != 1 || !t.contains("trim(") { return None; } // roh
    // the two places: "if tid == 65535 then" followed by the manual-selection line
    let zeilen: Vec<&str> = t.split(nl).collect();
    let orte: Vec<usize> = (0..zeilen.len().saturating_sub(1)).filter(|&i| zeilen[i].trim() == "if tid == 65535 then" && zeilen[i + 1].trim().starts_with("if manual_selection_status == \"On\" and manual_stad_idx then")).collect(); // roh
    if orte.len() != 2 { return None; }
    let mut out: Vec<String> = vec![];
    for (i, z) in zeilen.iter().enumerate() {
        let e = &z[..z.len() - z.trim_start().len()];
        if *z == anker { out.extend(funk.split(nl).map(str::to_string).take(funk.split(nl).count() - 1)); }
        if i == orte[0] {
            let e2 = &zeilen[i + 1][..zeilen[i + 1].len() - zeilen[i + 1].trim_start().len()];
            out.push(z.to_string());
            for x in ["local pesm_idx = pesm_stadion(ctx)", "if pesm_idx then"] { out.push(format!("{e2}{x}")); } // roh
            for x in ["stadium_path = all_stadiums_map[pesm_idx][3]", "custom_name = all_stadiums_map[pesm_idx][2]", "custom_st_id = all_stadiums_map[pesm_idx][1]"] { out.push(format!("{e2}\t{x}")); } // roh
            continue;
        }
        if i == orte[0] + 1 { out.push(z.replacen("if manual_selection_status", "elseif manual_selection_status", 1)); continue; } // roh
        if i == orte[1] {
            out.push(format!("{e}if tid == 65535 and pesm_stadion(ctx) then")); // roh
            for x in ["local pesm_idx = pesm_stadion(ctx)", "custom_st_id = all_stadiums_map[pesm_idx][1]", "custom_name = all_stadiums_map[pesm_idx][2]", "custom_path = all_stadiums_map[pesm_idx][3]", "stadium_switched = true", "log(\"Switching to stadium with ID \" .. custom_st_id .. \" (exhibition mode, CalcioM Vorgabe)\")"] { out.push(format!("{e}\t{x}")); } // roh
            out.push(format!("{e}elseif tid == 65535 then")); // roh
            continue;
        }
        out.push(z.to_string());
    }
    Some(out.join(nl))
}
/// Direktstart stage 1: replacement flow files and the 2-KB intro placeholder in S/livecpk/CalcioM_DirectMatch.
/// Without the templates (they are not in the public repository) the step is skipped: false.
pub fn direktstart_einrichten(s: &Path) -> Result<bool, String> {
    alte_namen_weg(s)?;
    let d = s.join("livecpk").join(DIRECT_ROOT);
    for dst in ["common/script/flow/PreStartup.json", "common/script/flow/Intro/MenuPreTitle.json"] { // roh
        if std::fs::read(d.join(dst)).ok().as_deref() != Some(FLOW_LADEN.as_bytes()) { atomic_write(&d.join(dst), FLOW_LADEN.as_bytes())?; }
    }
    // the module writes its switch (main menu or straight to the side selection) into Edit/Load at every start; Lua
    // cannot make folders, and the renamed root lacked it, so FL27 landed on the main menu (Fabian 26.11.)
    std::fs::create_dir_all(d.join("common/script/flow/Edit/Load")).map_err(|e| e.to_string())?; // roh
    // an old mod's short film replaced the game's intro even on a normal start (fl27-direktstart 26.11.): it goes
    let _ = std::fs::remove_file(d.join("movie/intro/FL2027.usm")); // roh
    Ok(true)
}
/// Stage 1: a flow step that goes straight on to loading the system data (no intro, no title screen).
const FLOW_LADEN: &str = "{\n\t\"events\": {\n\t\t\"proceed\": {\n\t\t\t\"to\": \"Intro/ProcSystemDataLoad\",\n\t\t\t\"go\": \"forward\",\n\t\t\t\"clear\": \"all\",\n\t\t\t\"fadeStart\": \"\",\n\t\t\t\"fadeEnd\": \"do\",\n\t\t\t\"bgType\": \"none\"\n\t\t}\n\t},\n\t\"data\": {\n\t\t\"type\": \"process\",\n\t\t\"bgId\": \"\",\n\t\t\"dialog\": \"\"\n\t},\n\t\"binFile\": {\n\t\t\"files\": []\n\t}\n}\n"; // roh

/// Direktstart stage 2 (fl27-direktstart, Fabian 26.11.): the module calciom_direktmatch.lua and the flow files it puts
/// in only for a direct start (side selection → match day screen without team choice, result menus skipped).
/// The flow files are the game's own, so they are never shipped: they are built here from the originals in the
/// player's Data/dt16_all.cpk with only the targets of FLOW_UMLEITUNGEN changed. False when that is not possible.
pub fn direktmatch_einrichten(s: &Path, assets: &Path) -> Result<bool, String> {
    let Ok(lua) = std::fs::read(assets.join("direktmatch/calciom_direktmatch.lua")) else { return Ok(false) };
    let Some(spiel) = s.parent() else { return Ok(false) };
    let Ok(cpk) = pesm_coaching_zone::cpk::Cpk::open(&spiel.join("Data/dt16_all.cpk")) else { return Ok(false) }; // roh
    let mut neu = vec![];
    for (f, quelle, evs) in FLOW_UMLEITUNGEN {
        let Ok(roh) = cpk.read(&format!("common/script/flow/{quelle}.json")) else { return Ok(false) }; // roh
        let roh = if roh.len() > 16 && &roh[3..8] == b"WESYS" { unpack(&roh)?.1 } else { roh };
        let mut t = String::from_utf8(roh).map_err(|e| format!("{f}: {e}"))?;
        for (ev, to) in evs.iter() { t = flow_umleiten(&t, ev, to).ok_or(format!("{f}: {ev}"))?; }
        neu.push((f, t));
    }
    let ziel = s.join("modules").join("calciom_direktmatch.lua");
    if std::fs::read(&ziel).ok().as_deref() != Some(&lua[..]) { atomic_write(&ziel, &lua)?; }
    // the module takes every file in the folder: old copies of dropped ones must go (replay hang, half-time menu back on 26.11.)
    for alt in ["Match/MatchReplay.json", "Match/MatchPreHalfTime.json"] { let _ = std::fs::remove_file(s.join("content/calciom-direktmatch/flow").join(alt)); } // roh
    for (f, t) in neu {
        let d = s.join("content/calciom-direktmatch/flow").join(format!("{f}.json")); // roh
        if std::fs::read(&d).ok().as_deref() != Some(t.as_bytes()) { atomic_write(&d, t.as_bytes())?; }
    }
    Ok(true)
}
/// GigaPack's fl26match.lua (another mod): its statistics file call starts a 5 s thread that reads a match pointer
/// unchecked and crashes FL27 at half-time or the end in the direct start (fl27-direktstart 26.11.). With direct start
/// on, that one call is commented out and the original kept next to it; true when the file was changed now.
pub fn fl26match_statistik_aus(s: &Path) -> Result<bool, String> {
    let p = s.join("modules/fl26match.lua"); // roh
    let Ok(t) = std::fs::read_to_string(&p) else { return Ok(false) };
    let aktiv = |z: &str| z.contains("\"fl26_match_statsfile\"") && !z.trim_start().starts_with("--"); // roh
    if !t.split_inclusive('\n').any(aktiv) { return Ok(false); }
    let sich = s.join("modules/fl26match.lua.pesm-original"); // roh
    if !sich.exists() { atomic_write(&sich, t.as_bytes())?; }
    let neu: String = t.split_inclusive('\n').map(|z| if aktiv(z) { let e = z.len() - z.trim_start().len(); format!("{}-- {}", &z[..e], &z[e..]) } else { z.to_string() }).collect();
    atomic_write(&p, neu.as_bytes())?;
    Ok(true)
}
/// Direct start off: fl26match.lua back as it was before CalcioM touched it.
pub fn fl26match_wiederherstellen(s: &Path) -> Result<(), String> {
    let sich = s.join("modules/fl26match.lua.pesm-original"); // roh
    let Ok(t) = std::fs::read(&sich) else { return Ok(()) };
    atomic_write(&s.join("modules/fl26match.lua"), &t)?; // roh
    std::fs::remove_file(&sich).map_err(|e| e.to_string())
}
/// The only changes to the game's flow (fl27-direktstart/ablauf/README.md): file written, original it comes from,
/// events and their new target. Schnell/* only count with schnell=1 (quick start: back to the side selection).
pub const FLOW_UMLEITUNGEN: [(&str, &str, &[(&str, &str)]); 7] = [
    ("Exhibition/ExhibiSideSetting", "Exhibition/ExhibiSideSetting", &[("proceed", "Exhibition/ExhibiChangeCompeDesignKind")]), // roh
    ("Match/MatchIdle", "Match/MatchIdle", &[("02_match_result", "Match/MatchPreResult")]), // roh
    ("Match/MatchPreResult", "Match/MatchPreResult", &[("proceed", "Match/MatchEnd")]), // roh
    ("Schnell/MatchEnd", "Match/MatchEnd", &[("01_discontinue", "Exhibition/ExhibiFlowInit"), ("04_postExhibition", "Exhibition/ExhibiFlowInit")]), // roh
    // a match broken off in the pause menu ends here, not at MatchEnd: it must come back to the side selection too
    ("Schnell/MatchDiscontinue", "Match/MatchDiscontinue", &[("0_discontinue", "Exhibition/ExhibiFlowInit"), ("2_modeEnd", "Exhibition/ExhibiFlowInit"), ("3_postExhibition", "Exhibition/ExhibiFlowInit")]), // roh
    ("Schnell/ExhibiFlowEnd", "Exhibition/ExhibiFlowEnd", &[("proceed", "Exhibition/ExhibiFlowInit")]), // roh
    // without the edit data (Fabian 26.11.: EDIT00000000 overwrote every change of the career database): after the
    // install step straight on, past Edit/Load/EditDataLoadProcess; the module takes it only with edit=0. Into the main
    // menu: only its "Local match" sets the exhibition mode, a jump past it played every match without the entrance
    ("Ohne/ProcInstall", "Intro/ProcInstall", &[("proceed", "TopMenu/TopMenu")]), // roh
];
/// The flow text with the "to" of `events.<ev>` set to `to`, everything else byte for byte as it was; None when the
/// event is missing or the result differs from the original in anything but that target.
pub fn flow_umleiten(t: &str, ev: &str, to: &str) -> Option<String> {
    let e = t.find("\"events\"")?;
    let k = e + t[e..].find(&format!("\"{ev}\""))?;
    let z = k + t[k..].find("\"to\"")?;
    let a = z + 4 + t[z + 4..].find('"')? + 1;
    let b = a + t[a..].find('"')?;
    let neu = format!("{}{to}{}", &t[..a], &t[b..]);
    let mut soll: serde_json::Value = serde_json::from_str(t).ok()?;
    *soll.get_mut("events")?.get_mut(ev)?.get_mut("to")? = to.into(); // roh
    (serde_json::from_str::<serde_json::Value>(&neu).ok()? == soll).then_some(neu)
}
/// The line of flw/direktmatch.txt the module reads at the game's start: "heim gast kit_h kit_a minuten menue" (kits:
/// the kitserver's numbers, trikots.rs) with
/// the rules: vl/em (extra time, penalties), finale=1 or mi=52 (semi-final: the mods' final look and full stands),
/// ast=1 (the players press "Kick-off" themselves; the side selection stays for the controllers anyway).
/// The module marks it "# benutzt" after the start, so the next plain start goes to the main menu.
/// CalcioM's kit choice before the match (kick-off screen, direct start): back on for every team, kitserver and the game's
/// own kits (Fabian 29.11. evening); module 1.32 sets it before the match day screen, a change in FL27 stays.
pub const TRIKOTWAHL: bool = true;
pub fn direktmatch_zeile(heim: u32, gast: u32, kits: (u8, u8), minuten: u8, vl: bool, em: bool, runde: Option<u8>, schnell: bool) -> String {
    let r = match runde { Some(53) => " finale=1".to_string(), Some(m) => format!(" mi={m}"), None => String::new() }; // roh
    let s = if schnell { " schnell=1" } else { "" }; // roh
    // edit=0: FL27 starts without its edit data, so the career database is what it plays with (Fabian 26.11.)
    // kit=0 (Fabian 29.11.): the kits are picked in FL27 again, the module leaves them alone (standard teams' kits are
    // not in the kitserver); with CalcioM's kit choice back on, kit=1
    let k = if TRIKOTWAHL { "" } else { " kit=0" }; // roh
    format!("{heim} {gast} {} {} {minuten} menue vl={} em={}{r} ast=1 edit=0{s}{k}", kits.0, kits.1, vl as u8, em as u8) // roh
}
/// Quick start: FL27 waits at the side selection, so its window comes to the front once the next match is written.
pub fn fenster_nach_vorne() {
    #[cfg(windows)]
    { let _ = still(std::process::Command::new("powershell").args(["-NoProfile", "-Command", "(New-Object -ComObject WScript.Shell).AppActivate((Get-Process FL_2027).Id)"])).status(); } // roh
    #[cfg(unix)]
    {
        // Hyprland first, then any X11 desktop; neither there: the player switches by hand
        let hypr = std::process::Command::new("hyprctl").args(["dispatch", "focuswindow", "class:(?i).*fl_2027.*"]).output().is_ok_and(|o| o.status.success() && !String::from_utf8_lossy(&o.stdout).contains("No such")); // roh
        if !hypr { let _ = std::process::Command::new("xdotool").args(["search", "--class", "fl_2027", "windowactivate"]).status(); } // roh
    }
}
pub fn direktmatch_schreiben(s: &Path, zeile: &str) -> Result<(), String> { atomic_write(&s.join("flw").join("direktmatch.txt"), format!("{zeile}\r\n").as_bytes()) }
/// The switch the LivePatch module reads once when FL27 loads it: only with "an=1" it registers display_frame.
pub fn halbzeitplan_schreiben(s: &Path, an: bool) -> Result<(), String> { atomic_write(&s.join("flw").join("halbzeitplan.txt"), format!("an={}\r\n", an as u8).as_bytes()) } // roh

// ---------------------------------------------------------------- process and start (§5)
/// FL_2027.exe from the process list (Toolhelp, no helper program: under Wine every started program is expensive);
/// with several, the first.
#[cfg(windows)]
pub fn fl27_pid() -> Option<u32> {
    if testmodus() { return None; }
    win::prozesse().into_iter().find(|(_, n)| n.eq_ignore_ascii_case(EXE)).map(|(p, _)| p)
}
/// A command without a console window popping up on Windows (CREATE_NO_WINDOW); elsewhere it stays as it is. Every
/// child process CalcioM starts goes through it: curl, PowerShell, cmd, mpv, tar …
pub fn still(c: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    c
}
#[cfg(windows)]
fn lebt(pid: u32) -> bool { win::lebt(pid) }
/// kernel32 directly (like kitstudio's user32): process list, process alive, Wine.
#[cfg(windows)]
mod win {
    #[repr(C)]
    struct Pe32 { size: u32, usage: u32, pid: u32, heap: usize, module: u32, threads: u32, parent: u32, prio: i32, flags: u32, exe: [u16; 260] } // PROCESSENTRY32W
    #[link(name = "kernel32")]
    extern "system" { // roh
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
        fn Process32FirstW(h: isize, e: *mut Pe32) -> i32;
        fn Process32NextW(h: isize, e: *mut Pe32) -> i32;
        fn CloseHandle(h: isize) -> i32;
        fn OpenProcess(access: u32, erben: i32, pid: u32) -> isize;
        fn GetExitCodeProcess(h: isize, code: *mut u32) -> i32;
        fn WriteProcessMemory(h: isize, adr: *mut std::ffi::c_void, b: *const std::ffi::c_void, n: usize, got: *mut usize) -> i32;
        fn GetLastError() -> u32;
        fn GetModuleHandleW(name: *const u16) -> isize;
        fn GetProcAddress(m: isize, name: *const u8) -> *const std::ffi::c_void;
    }
    /// (pid, program name) of every process.
    pub fn prozesse() -> Vec<(u32, String)> {
        let mut out = vec![];
        unsafe {
            let snap = CreateToolhelp32Snapshot(0x2, 0); // TH32CS_SNAPPROCESS
            if snap == -1 { return out; }
            let mut e: Pe32 = std::mem::zeroed();
            e.size = std::mem::size_of::<Pe32>() as u32;
            let mut ok = Process32FirstW(snap, &mut e) != 0;
            while ok {
                let n = e.exe.iter().position(|c| *c == 0).unwrap_or(e.exe.len());
                out.push((e.pid, String::from_utf16_lossy(&e.exe[..n])));
                ok = Process32NextW(snap, &mut e) != 0;
            }
            CloseHandle(snap);
        }
        out
    }
    /// Still running (exit code STILL_ACTIVE); a process we may not open (FL27 started elevated): by the process list.
    pub fn lebt(pid: u32) -> bool {
        unsafe {
            let h = OpenProcess(0x1000, 0, pid); // PROCESS_QUERY_LIMITED_INFORMATION
            if h == 0 { return prozesse().iter().any(|p| p.0 == pid); }
            let mut code = 0u32;
            let ok = GetExitCodeProcess(h, &mut code) != 0 && code == 259; // STILL_ACTIVE
            CloseHandle(h);
            ok
        }
    }
    /// A handle that may only write (PROCESS_VM_OPERATION | PROCESS_VM_WRITE), closed when dropped. Errors: GetLastError.
    pub struct Schreibgriff(isize);
    impl Drop for Schreibgriff { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }
    impl Schreibgriff {
        pub fn oeffnen(pid: u32) -> Result<Schreibgriff, u32> {
            let h = unsafe { OpenProcess(0x0008 | 0x0020, 0, pid) };
            if h == 0 { Err(unsafe { GetLastError() }) } else { Ok(Schreibgriff(h)) }
        }
        /// All bytes or an error.
        pub fn schreiben(&self, adr: u64, b: &[u8]) -> Result<(), u32> {
            let mut n = 0usize;
            if unsafe { WriteProcessMemory(self.0, adr as _, b.as_ptr() as _, b.len(), &mut n) } == 0 { return Err(unsafe { GetLastError() }); }
            if n == b.len() { Ok(()) } else { Err(299) } // ERROR_PARTIAL_COPY
        }
    }
    /// Wine's ntdll exports wine_get_version (CrossOver on the Mac, Proton, Wine).
    pub fn wine() -> bool {
        let name: Vec<u16> = "ntdll.dll".encode_utf16().chain([0]).collect(); // roh
        unsafe { let m = GetModuleHandleW(name.as_ptr()); m != 0 && !GetProcAddress(m, b"wine_get_version\0".as_ptr()).is_null() } // roh
    }
}
/// Runs CalcioM's Windows build under Wine (CrossOver on the Mac)? Checked once, noted in calciom.log.
pub fn unter_wine() -> bool {
    static W: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *W.get_or_init(|| {
        #[cfg(windows)]
        let w = win::wine();
        #[cfg(not(windows))]
        let w = false;
        if w { log("Läuft unter Wine/CrossOver"); } // roh
        w
    })
}
/// Is FL27 running, as a background thread last saw it (every 2 s). For the window's thread, which must never wait
/// for the process list; ending FL27 and the "Bitte FL27 erst beenden" checks still ask directly.
pub fn laeuft_gemerkt() -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    static L: AtomicBool = AtomicBool::new(false);
    static START: std::sync::Once = std::sync::Once::new();
    START.call_once(|| {
        L.store(fl27_pid().is_some(), Ordering::Relaxed);
        std::thread::spawn(|| loop { std::thread::sleep(std::time::Duration::from_secs(2)); L.store(fl27_pid().is_some(), Ordering::Relaxed); });
    });
    L.load(Ordering::Relaxed)
}
/// Is this process (/proc/<pid>/cmdline and comm) FL27 itself, however it was started? Its program is FL_2027.exe, at most
/// behind Wine's own loader; arguments may follow. A launcher or script that only names FL_2027.exe as an argument is not
/// the game: it starts earlier and may outlive it. Wine gives the process the program's name (comm), which helps where the
/// command line has another form (a short 8.3 name). A dead process has no command line.
#[cfg(unix)]
fn ist_fl27(cmd: &[u8], comm: &str) -> bool { ist_programm(cmd, comm, EXE) }
#[cfg(unix)]
fn ist_programm(cmd: &[u8], comm: &str, exe: &str) -> bool {
    let cmd = String::from_utf8_lossy(cmd);
    let programm = cmd.split('\0').map(|a| a.rsplit(['/', '\\']).next().unwrap_or(a)).find(|n| !n.starts_with("wine")); // roh
    !cmd.is_empty() && (programm.is_some_and(|n| n.eq_ignore_ascii_case(exe)) || comm.trim_end().eq_ignore_ascii_case(exe))
}
/// Is Sider open? It reads sider.ini and holds the modules, also before FL27 itself runs.
#[cfg(unix)]
pub fn sider_offen() -> bool {
    !testmodus() && std::fs::read_dir("/proc").into_iter().flatten().flatten().any(|e| {
        let d = e.path();
        std::fs::read(d.join("cmdline")).is_ok_and(|c| ist_programm(&c, &String::from_utf8_lossy(&std::fs::read(d.join("comm")).unwrap_or_default()), "sider.exe")) // roh
    })
}
#[cfg(windows)]
pub fn sider_offen() -> bool { !testmodus() && win::prozesse().iter().any(|p| p.1.eq_ignore_ascii_case("sider.exe")) }
/// The same for a process number below `proc` (/proc, in tests a folder built like it).
#[cfg(unix)]
fn ist_fl27_pid(proc: &Path, pid: u32) -> bool {
    let d = proc.join(pid.to_string());
    std::fs::read(d.join("cmdline")).is_ok_and(|c| ist_fl27(&c, &String::from_utf8_lossy(&std::fs::read(d.join("comm")).unwrap_or_default()))) // roh
}
/// May the memory helper touch this process? It holds a right CalcioM does not have, so any program of the person could
/// ask it: only FL27 is allowed, and only one that runs entirely as the person (`status`: /proc/<pid>/status), never a
/// program with more rights that was merely started under that name.
#[cfg(unix)]
fn helfer_erlaubt(fl27: bool, status: &str, eigener: &str) -> bool {
    let uid = |s: &str| s.lines().find(|l| l.starts_with("Uid:")).map(|l| l.split_whitespace().skip(1).map(String::from).collect::<Vec<_>>()).filter(|v| v.len() == 4 && v.iter().all(|x| *x == v[0]));
    fl27 && uid(status).is_some() && uid(status) == uid(eigener)
}
/// The same for a running process (calciom-speicher asks before every command).
#[cfg(unix)]
pub fn helfer_darf(pid: u32) -> bool {
    let status = |p: &str| std::fs::read_to_string(format!("/proc/{p}/status")).unwrap_or_default();
    helfer_erlaubt(ist_fl27_pid(Path::new("/proc"), pid), &status(&pid.to_string()), &status("self"))
}
#[cfg(unix)]
pub fn fl27_pid() -> Option<u32> {
    if testmodus() { return ersatz_pid(); }
    fl27_suchen(Path::new("/proc"))
}
/// FL27 among all processes; with several, the one with the most memory.
#[cfg(unix)]
fn fl27_suchen(proc: &Path) -> Option<u32> {
    let mut best: Option<(u64, u32)> = None;
    for e in std::fs::read_dir(proc).ok()?.flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        if !ist_fl27_pid(proc, pid) { continue; }
        let mem = std::fs::read_to_string(e.path().join("statm")).ok().and_then(|s| s.split_whitespace().nth(1).and_then(|x| x.parse().ok())).unwrap_or(0);
        if best.map(|b| mem > b.0).unwrap_or(true) { best = Some((mem, pid)); }
    }
    best.map(|b| b.1)
}
#[cfg(unix)]
/// Test mode: only the substitute process named in CALCIOM_FL27_ERSATZ_PID; a real FL_2027.exe there aborts.
fn ersatz_pid() -> Option<u32> {
    let pid: u32 = std::env::var("CALCIOM_FL27_ERSATZ_PID").ok()?.parse().ok()?;
    if ist_fl27_pid(Path::new("/proc"), pid) { panic!("Testmodus: PID {pid} ist das echte FL27"); }
    lebt(pid).then_some(pid)
}
/// Running and not a zombie.
#[cfg(unix)]
fn lebt(pid: u32) -> bool { std::fs::read_to_string(format!("/proc/{pid}/stat")).map_or(false, |s| !s.contains(") Z ")) }
/// Is the process being read still FL27? Wine's starter can carry the game's name for a moment and then become another program.
#[cfg(unix)]
fn noch_fl27(pid: u32) -> bool { if testmodus() { lebt(pid) } else { ist_fl27_pid(Path::new("/proc"), pid) } }
#[cfg(windows)]
fn noch_fl27(pid: u32) -> bool { lebt(pid) }
/// Reads `prefix`, `working_dir` and `exe` (section game) of a Lutris game .yml.
pub fn lutris_yml(text: &str) -> (Option<String>, Option<String>, Option<String>) {
    let (mut teil, mut out) = (String::new(), (None, None, None));
    // Lutris breaks values longer than 80 characters at a space: the rest stands on the next line, indented further
    let text = text.replace("\n    ", "\u{1}");
    for z in text.lines() {
        if !z.starts_with(' ') && z.trim_end().ends_with(':') { teil = z.trim_end().trim_end_matches(':').to_string(); continue; }
        let Some((k, v)) = z.strip_prefix("  ").and_then(|r| r.split_once(':')) else { continue };
        let v = Some(v.replace('\u{1}', " ").trim().trim_matches('\'').trim_matches('"').to_string());
        match (teil.as_str(), k.trim()) { ("game", "prefix") => out.0 = v, ("game", "working_dir") => out.1 = v, ("game", "exe") => out.2 = v, _ => {} } // roh
    }
    out
}
/// Does `p` lie in `ordner`? Links are followed: on image-based systems /home is a link to /var/home, and launchers write either.
fn liegt_in(p: &Path, ordner: &Path) -> bool {
    let echt = |x: &Path| x.canonicalize().unwrap_or_else(|_| x.to_path_buf());
    p.starts_with(ordner) || echt(p).starts_with(echt(ordner))
}
/// The Wine prefix in a process environment (/proc/<pid>/environ).
#[cfg(unix)]
fn wineprefix(environ: &[u8]) -> Option<String> {
    environ.split(|b| *b == 0).find_map(|e| e.strip_prefix(b"WINEPREFIX=")).map(|p| String::from_utf8_lossy(p).trim_end_matches('/').to_string()).filter(|p| !p.is_empty()) // roh
}
/// The wineserver processes of this Wine prefix.
#[cfg(unix)]
fn wineserver(proc: &Path, prefix: &str) -> Vec<String> {
    let ist = |d: &Path| std::fs::read_to_string(d.join("comm")).is_ok_and(|c| c.starts_with("wineserver")) && std::fs::read(d.join("environ")).ok().and_then(|e| wineprefix(&e)).as_deref() == Some(prefix); // roh
    std::fs::read_dir(proc).into_iter().flatten().flatten().filter(|e| ist(&e.path())).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.parse::<u32>().is_ok()).collect()
}
/// End FL27, whatever started it: only FL_2027.exe itself. SIGTERM, up to 10 s; else SIGKILL, and the wineserver of its
/// prefix gets SIGINT (what `wineserver -k` sends) so no Wine remains hang. The launcher and other programs stay open.
#[cfg(windows)]
pub fn fl27_beenden() -> Result<String, String> {
    let pid = fl27_pid().ok_or(crate::inhalt::t("fl.nicht"))?;
    let kill = |hart: bool| { let mut c = std::process::Command::new("taskkill"); c.args(["/PID", &pid.to_string()]); if hart { c.arg("/F"); } still(&mut c).status().map(|_| ()).map_err(|e| e.to_string()) };
    kill(false)?;
    for _ in 0..40 { if !lebt(pid) { return Ok(crate::inhalt::t("fl.beendet").into()); } std::thread::sleep(std::time::Duration::from_millis(250)); }
    kill(true)?;
    Ok(crate::inhalt::t("fl.beendet_hart").into())
}
#[cfg(unix)]
pub fn fl27_beenden() -> Result<String, String> {
    let pid = fl27_pid().ok_or(crate::inhalt::t("fl.nicht"))?;
    // test mode: only the substitute process, no wineserver
    let prefix = if testmodus() { None } else { std::fs::read(format!("/proc/{pid}/environ")).ok().and_then(|e| wineprefix(&e)) };
    let signal = |s: &str, pid: &str| std::process::Command::new("kill").args([s, pid]).status().map(|_| ()).map_err(|e| e.to_string());
    let fertig = |t: &'static str| Ok(if testmodus() { "Ersatzprozess beendet (Testmodus)." } else { crate::inhalt::t(t) }.into()); // roh
    signal("-TERM", &pid.to_string())?;
    for _ in 0..40 { if !lebt(pid) { return fertig("fl.beendet"); } std::thread::sleep(std::time::Duration::from_millis(250)); }
    signal("-KILL", &pid.to_string())?;
    std::thread::sleep(std::time::Duration::from_secs(1));
    for w in prefix.map(|p| wineserver(Path::new("/proc"), &p)).unwrap_or_default() { let _ = signal("-INT", &w); }
    fertig("fl.beendet_hart")
}
/// The pack's own launcher (.NET 10 desktop app, asks for admin rights): it starts sider, waits and starts FL27 inside its own
/// process. Without the .NET runtime Windows only shows a message, and its update window waits for the person.
#[cfg(any(windows, test))]
const LAUNCHER: &str = "FL 2027 start.exe"; // roh
/// After the launcher has closed without FL27: everything it starts comes from its own process, so nothing is pending any
/// more; the 15 s are for slow computers (virus scan of the 460 MB game).
#[cfg(any(windows, test))]
const LAUNCHER_NACHLAUF: f32 = 15.0;
/// An open launcher may still start the game, so CalcioM never starts it beside one; after this time it gives up
/// (the same 240 s as the match page).
#[cfg(any(windows, test))]
const LAUNCHER_OFFEN_MAX: f32 = 240.0;
/// What the Windows start sees now. `launcher_moeglich`: there, not skipped and not tried yet; `zu_seit`: seconds since a
/// launcher was last seen, None: there was none; `seit`: seconds since the start.
#[cfg(any(windows, test))]
struct StartLage { fl27: bool, sider: bool, launcher_offen: bool, launcher_moeglich: bool, zu_seit: Option<f32>, seit: f32 }
/// Direkt: sider (when `sider`) and the game without the launcher.
#[cfg(any(windows, test))]
#[derive(Debug, PartialEq)]
enum StartSchritt { Laeuft, Launcher, Warten, Direkt { sider: bool }, Aufgeben }
#[cfg(any(windows, test))]
fn start_schritt(l: &StartLage) -> StartSchritt {
    if l.fl27 { StartSchritt::Laeuft }
    else if l.launcher_offen { if l.seit < LAUNCHER_OFFEN_MAX { StartSchritt::Warten } else { StartSchritt::Aufgeben } }
    else if l.launcher_moeglich { StartSchritt::Launcher }
    else if l.zu_seit.is_some_and(|z| z < LAUNCHER_NACHLAUF) { StartSchritt::Warten }
    else { StartSchritt::Direkt { sider: !l.sider } }
}
/// News of the start running in the background (Windows): Ok a hint, Err FL27 did not come. Taken by the window's thread.
static START_MELDUNG: std::sync::Mutex<Option<Result<String, String>>> = std::sync::Mutex::new(None);
pub fn start_meldung() -> Option<Result<String, String>> { START_MELDUNG.lock().ok()?.take() }
/// The whole start on Windows, in its own thread: the launcher, and when it closes without FL27, sider and the game directly.
#[cfg(windows)]
fn windows_start() -> Result<(), String> {
    use std::time::{Duration, Instant};
    let g = spielordner();
    // beta 23.11.: the pack's launcher asks for admin rights (error 740, CreateProcess cannot elevate); then the
    // start goes through Windows' own elevation (UAC prompt) with PowerShell Start-Process -Verb RunAs
    let los = |p: &Path| {
        let dir = p.parent().unwrap_or(&g).to_path_buf();
        log(&format!("FL27-Start: starte {}", p.display()));
        match still(std::process::Command::new(p).current_dir(&dir)).spawn() {
            Ok(_) => Ok(()),
            Err(e) if e.raw_os_error() == Some(740) => {
                log(&format!("{} braucht Administratorrechte, Start mit Erhöhung", p.display()));
                let q = |x: &Path| x.display().to_string().replace('\'', "''");
                let st = still(std::process::Command::new("powershell").args(["-NoProfile", "-Command", &format!("Start-Process -FilePath '{}' -WorkingDirectory '{}' -Verb RunAs", q(p), q(&dir))])).status(); // roh
                if st.map(|s| s.success()).unwrap_or(false) { Ok(()) } else { Err(e.to_string()) }
            }
            Err(e) => Err(e.to_string()),
        }
    };
    let da = |p: &[(u32, String)], n: &str| p.iter().any(|x| x.1.eq_ignore_ascii_case(n));
    let melden = |t: String| if let Ok(mut m) = START_MELDUNG.lock() { *m = Some(Ok(t)); };
    let launcher = g.join(LAUNCHER);
    let (mut ab, mut zuletzt, mut hinweis) = (Instant::now(), None::<Instant>, false);
    let mut moeglich = launcher.is_file() && !launcher_ueberspringen();
    log(&format!("FL27-Start: Launcher vorhanden {}, überspringen {}", launcher.is_file(), launcher_ueberspringen()));
    let sider_neu = loop {
        let p = win::prozesse();
        // an empty list is a failed look, not "nothing runs"
        if p.is_empty() && ab.elapsed().as_secs_f32() < LAUNCHER_OFFEN_MAX { std::thread::sleep(Duration::from_millis(500)); continue; }
        // consent.exe is the UAC prompt: a launcher that asks for the rights itself is gone until the answer
        let offen = da(&p, LAUNCHER) || zuletzt.is_some() && da(&p, "consent.exe");
        let l = StartLage { fl27: da(&p, EXE), sider: da(&p, "sider.exe"), launcher_offen: offen, launcher_moeglich: moeglich, zu_seit: zuletzt.map(|z| z.elapsed().as_secs_f32()), seit: ab.elapsed().as_secs_f32() };
        match start_schritt(&l) {
            StartSchritt::Laeuft => { log(&format!("FL27-Start: {EXE} läuft nach {:.0} s", l.seit)); return Ok(()); }
            StartSchritt::Launcher => {
                moeglich = false;
                match los(&launcher) { Ok(()) => (ab, zuletzt) = (Instant::now(), Some(Instant::now())), Err(e) => log(&format!("FL27-Start: Launcher: {e}")) }
            }
            StartSchritt::Warten => {
                if offen {
                    (moeglich, zuletzt) = (false, Some(Instant::now()));
                    if !hinweis && l.seit > 30.0 { hinweis = true; log("FL27-Start: Launcher ist noch offen, FL27 fehlt"); melden(crate::inhalt::t("fl.launcher_offen").into()); }
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            StartSchritt::Aufgeben => return Err(crate::inhalt::t("fl.launcher_haengt").into()),
            StartSchritt::Direkt { sider } => { log(&format!("FL27-Start: ohne Launcher, Sider läuft schon {}", !sider)); break sider; }
        }
    };
    if zuletzt.is_some() { melden(crate::tf!("fl.startet", "sider.exe")); }
    let finden = |n: &str| [sider().join(n), g.join(n)].into_iter().find(|p| p.is_file()).ok_or_else(|| crate::tf!("fl.nicht_gefunden", n));
    let exe = [g.join(EXE), sider().join(EXE)].into_iter().find(|p| p.is_file()).ok_or_else(|| crate::tf!("fl.nicht_gefunden", EXE))?;
    let pause = || std::thread::sleep(Duration::from_millis(1500));
    // a sider seen running may be on its way out (it closes with the game before)
    let sider_fehlt = sider_neu || { pause(); !da(&win::prozesse(), "sider.exe") };
    // sider first, the game shortly after (sider.ini has no start.game, so sider alone would end without the game)
    if sider_fehlt { los(&finden("sider.exe")?).map_err(|e| crate::tf!("fl.kein_start", "sider.exe", e))?; pause(); }
    if da(&win::prozesse(), EXE) { log(&format!("FL27-Start: {EXE} läuft inzwischen, kein zweiter Start")); return Ok(()); }
    los(&exe).map_err(|e| crate::tf!("fl.kein_start", EXE, e))?;
    for _ in 0..40 { if da(&win::prozesse(), EXE) { log(&format!("FL27-Start: {EXE} läuft, ohne Launcher gestartet")); return Ok(()); } std::thread::sleep(Duration::from_millis(500)); }
    Err(crate::inhalt::t("fl.kommt_nicht").into())
}
/// Starts FL27 with sider: on Windows in the background (`windows_start`, news through `start_meldung`), on Linux through
/// Steam, Lutris or Heroic.
pub fn spiel_starten() -> Result<String, String> {
    if testmodus() { return Err("Testmodus: FL27 wird nicht gestartet.".into()); }
    protokolle_sichern();
    #[cfg(windows)]
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static STARTET: AtomicBool = AtomicBool::new(false);
        let weg = if spielordner().join(LAUNCHER).is_file() && !launcher_ueberspringen() { LAUNCHER } else { "sider.exe" };
        // a second click while the first start still waits: no second launcher, no second game
        if STARTET.swap(true, Ordering::SeqCst) { log("FL27-Start: läuft schon, kein zweiter Start"); return Ok(crate::tf!("fl.startet", weg)); }
        let _ = start_meldung(); // nothing old
        std::thread::spawn(|| {
            let r = windows_start();
            STARTET.store(false, Ordering::SeqCst);
            if let Err(e) = r { log(&format!("FL27-Start: {e}")); if let Ok(mut m) = START_MELDUNG.lock() { *m = Some(Err(e)); } }
        });
        return Ok(crate::tf!("fl.startet", weg));
    }
    // Linux (Fabian 28.11.): through the Steam shortcut when there is one (Steam Input, overlay), else Lutris, else Heroic, as
    // chosen in Einstellungen › Football Life 2027; CALCIOM_FL27_START (steam, lutris, heroic, selbst) overrides the choice.
    // Only a game found in this person's own launchers is started, never one by a fixed number (another game could have it).
    #[allow(unreachable_code)]
    {
        let wahl = std::env::var("CALCIOM_FL27_START").ok().and_then(|w| STARTWEGE.iter().position(|x| *x == w.to_ascii_lowercase())).unwrap_or_else(startweg);
        for (weg, name) in STARTWEGE.iter().enumerate().skip(1).take(3) {
            if wahl != 0 && wahl != weg { continue; }
            let r = match *name {
                "steam" => steam_verknuepfung().map(|id| steam_starten(id).map(|_| crate::tf!("fl.startet", "Steam"))), // roh
                "lutris" => lutris_slug().map(|(s, flatpak)| lutris_starten(&s, flatpak).map(|_| crate::tf!("fl.startet", "Lutris"))), // roh
                _ => heroic_spiel().map(|id| heroic_starten(&id).map(|_| crate::tf!("fl.startet", "Heroic"))),
            };
            match r { Some(Ok(t)) => return Ok(t), Some(Err(e)) => log(&e), None if wahl == weg => log(&format!("FL27 in {name} nicht gefunden")), None => {} }
        }
        // prepared; the person starts FL27, CalcioM waits for it
        Ok(crate::inhalt::t(if wahl == 4 { "ui.fl27.start_selbst" } else { "ui.fl27.start_nichts" }).into())
    }
}
/// The ways to start FL27 on Linux, in the order of the choice: automatic, Steam, Lutris, Heroic, only prepare.
pub const STARTWEGE: [&str; 5] = ["", "steam", "lutris", "heroic", "selbst"]; // roh
pub fn startweg() -> usize { std::fs::read_to_string(datenordner().join("fl27_start.txt")).ok().and_then(|t| STARTWEGE.iter().position(|x| *x == t.trim())).unwrap_or(0) } // roh
pub fn startweg_setzen(i: usize) { let _ = std::fs::create_dir_all(datenordner()); let _ = std::fs::write(datenordner().join("fl27_start.txt"), STARTWEGE[i.min(4)]); } // roh
/// Windows: sider and FL27 without the pack's launcher (Einstellungen › Football Life 2027), in the file of the Linux choice.
pub fn launcher_ueberspringen() -> bool { std::fs::read_to_string(datenordner().join("fl27_start.txt")).is_ok_and(|t| t.trim() == "direkt") } // roh
pub fn launcher_ueberspringen_setzen(an: bool) { let _ = std::fs::create_dir_all(datenordner()); let _ = std::fs::write(datenordner().join("fl27_start.txt"), if an { "direkt" } else { "" }); } // roh
/// The Heroic id of FL27 among the games added by hand: the one whose program lies in the game folder.
fn heroic_spiel() -> Option<String> {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    [".config/heroic", ".var/app/com.heroicgameslauncher.hgl/config/heroic"].iter()
        .find_map(|d| heroic_id(&std::fs::read_to_string(home.join(d).join("sideload_apps/library.json")).ok()?, &spielordner()))
}
fn heroic_id(json: &str, spiel: &Path) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    v["games"].as_array()?.iter().find(|g| g["install"]["executable"].as_str().is_some_and(|e| liegt_in(Path::new(e), spiel)))
        .and_then(|g| g["app_name"].as_str()).filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))).map(String::from) // roh
}
fn heroic_starten(id: &str) -> Result<(), String> {
    std::process::Command::new("setsid").args(["xdg-open", &format!("heroic://launch?appName={id}&runner=sideload")])
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
        .spawn().map(|_| ()).map_err(|e| crate::tf!("fl.kein_start", "Heroic", e))
}
/// The appid of a Steam shortcut ("non-Steam game") that starts FL27: name "Football Life 27/2027", or the game's exe or its
/// Lutris game in the target or launch options. Read from every userdata/*/config/shortcuts.vdf.
pub fn steam_verknuepfung() -> Option<u32> {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let slug = lutris_slug().map(|l| l.0);
    for basis in [".local/share/Steam/userdata", ".steam/steam/userdata"] {
        for u in std::fs::read_dir(home.join(basis)).into_iter().flatten().flatten() {
            let Ok(d) = std::fs::read(u.path().join("config/shortcuts.vdf")) else { continue };
            if let Some(id) = shortcuts_vdf(&d).into_iter().find(|e| ist_fl27_verknuepfung(e, slug.as_deref())).map(|e| e.0) { return Some(id); }
        }
    }
    None
}
/// (appid, AppName, Exe, LaunchOptions) of each entry of a binary shortcuts.vdf (0x00 map, 0x01 string, 0x02 u32, 0x08 end).
pub fn shortcuts_vdf(d: &[u8]) -> Vec<(u32, String, String, String)> {
    let mut out = vec![];
    let (mut i, mut tiefe) = (0usize, 0usize);
    let mut e = (0u32, String::new(), String::new(), String::new());
    let cstr = |i: &mut usize| -> Option<String> { let n = d.get(*i..)?.iter().position(|&b| b == 0)?; let s = String::from_utf8_lossy(&d[*i..*i + n]).into_owned(); *i += n + 1; Some(s) };
    while i < d.len() {
        let t = d[i];
        i += 1;
        if t == 0x08 { if tiefe == 2 { out.push(std::mem::take(&mut e)); } tiefe = tiefe.saturating_sub(1); continue; }
        let Some(k) = cstr(&mut i) else { break };
        match t {
            0x00 => tiefe += 1,
            0x01 => { let Some(v) = cstr(&mut i) else { break }; if tiefe == 2 { match k.to_ascii_lowercase().as_str() { "appname" => e.1 = v, "exe" => e.2 = v, "launchoptions" => e.3 = v, _ => {} } } }
            0x02 => { let Some(b) = d.get(i..i + 4) else { break }; if tiefe == 2 && k.eq_ignore_ascii_case("appid") { e.0 = u32::from_le_bytes([b[0], b[1], b[2], b[3]]); } i += 4; }
            _ => break,
        }
    }
    out
}
fn ist_fl27_verknuepfung(e: &(u32, String, String, String), slug: Option<&str>) -> bool {
    let n = e.1.to_ascii_lowercase();
    let ziel = format!("{} {}", e.2, e.3).to_ascii_lowercase();
    e.0 != 0 && ((n.contains("football life") && (n.contains("27") || n.contains("2027"))) || ziel.contains(&EXE.to_ascii_lowercase())
        || slug.map_or(false, |s| ziel.split("rungame/").skip(1).any(|r| r.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).next() == Some(s))))
}
/// FL27's Lutris slug, the file name of its games/*.yml without the trailing "-<number>", and whether that Lutris is the Flatpak.
fn lutris_slug() -> Option<(String, bool)> { lutris_suchen(&PathBuf::from(std::env::var("HOME").unwrap_or_default()), &spielordner()) }
/// Lutris keeps its games in ~/.config/lutris where that folder exists (installs from before 2023), else in ~/.local/share.
/// shortcut: found by the game folder among the games/*.yml, not through pga.db (no SQLite reader); read pga.db once one exists.
fn lutris_suchen(home: &Path, spiel: &Path) -> Option<(String, bool)> {
    let orte = [(".config", false), (".local/share", false), (".var/app/net.lutris.Lutris/config", true), (".var/app/net.lutris.Lutris/data", true)]; // roh
    orte.iter().find_map(|(ort, flatpak)| std::fs::read_dir(home.join(ort).join("lutris/games")).ok()?.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "yml")).find_map(|e| {
        let (prefix, wd, exe) = lutris_yml(&std::fs::read_to_string(e.path()).ok()?);
        // a program without a full path counts from the prefix
        let exe = exe.map(|x| Path::new(&prefix.unwrap_or_default()).join(x));
        if !wd.is_some_and(|w| liegt_in(Path::new(&w), spiel)) && !exe.is_some_and(|x| liegt_in(&x, spiel)) { return None; }
        let n = e.path().file_stem()?.to_string_lossy().into_owned();
        Some((n.rsplit_once('-').filter(|(_, z)| z.chars().all(|c| c.is_ascii_digit())).map_or(n.clone(), |(a, _)| a.to_string()), *flatpak))
    }))
}
/// Starts a Steam shortcut: steam://rungameid/ with the 64-bit id (appid << 32 | 0x02000000).
fn steam_starten(appid: u32) -> Result<(), String> {
    let url = format!("steam://rungameid/{}", (appid as u64) << 32 | 0x0200_0000);
    std::process::Command::new("setsid").args(["steam", &url])
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
        .spawn().map(|_| ()).map_err(|e| crate::tf!("fl.kein_start", "Steam", e))
}
/// Starts a game of this person's Lutris by its own name there.
fn lutris_starten(slug: &str, flatpak: bool) -> Result<(), String> {
    if testmodus() { return Err("Testmodus: FL27 wird nicht gestartet.".into()); }
    let programm: &[&str] = if flatpak { &["flatpak", "run", "net.lutris.Lutris"] } else { &["lutris"] }; // roh
    std::process::Command::new("setsid").args(programm).arg(format!("lutris:rungame/{slug}")).current_dir(spielordner())
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
        .spawn().map(|_| ()).map_err(|e| crate::tf!("fl.kein_start", "Lutris", e))
}

/// The steps of "Match starten", each one stops with a clear text (§5). Implemented by the career; faked in tests.
pub trait Ablauf {
    /// Why this match cannot be played in FL27 at all (a club from another world, nachtragen.rs); None: it can.
    fn hindernis(&self) -> Option<String> { None }
    fn erlaubt(&self) -> bool;
    fn bestaetigt(&self) -> bool;
    fn speichern(&mut self) -> Result<(), String>;
    fn spiel_laeuft(&self) -> bool;
    fn sicherung(&mut self) -> Result<(), String>;
    fn vorbereiten(&mut self) -> Result<(), String>;
    fn laden(&mut self) -> Result<(), String>;
    fn konfiguration(&mut self) -> Result<(), String>;
    fn vorgaben(&mut self) -> Result<(), String>;
    fn start(&mut self) -> Result<(), String>;
    /// The player types of this match for the gameplay modules, also into a running game; never stops the match.
    fn typen(&mut self);
    /// FL27 is open: can it take the career's changes without a restart (LivePatch module on, this career active)?
    fn live_bereit(&mut self) -> Result<(), String>;
    /// FL27 is open: the match teams as patch files, the person presses F7 and starts the match in the game.
    fn live_patch(&mut self) -> Result<(), String>;
}
pub fn match_starten(a: &mut dyn Ablauf) -> Result<(), String> {
    if !a.erlaubt() { return Err(crate::inhalt::t("fl.start_aus").into()); }
    if !a.bestaetigt() { return Err(crate::inhalt::t("fl.start_bestaetigen").into()); }
    if let Some(e) = a.hindernis() { return Err(e); }
    a.speichern()?;
    // FL27 stays open between matches (Fabian 23.11.): database and patches for the running game, no restart
    if a.spiel_laeuft() {
        a.live_bereit()?;
        a.vorbereiten()?;
        a.laden()?;
        a.vorgaben()?;
        a.typen();
        return a.live_patch();
    }
    a.sicherung()?;
    a.vorbereiten()?;
    a.laden()?;
    a.konfiguration()?;
    a.vorgaben()?;
    a.typen();
    a.start()
}

// ---------------------------------------------------------------- memory reader (§1)
pub const REC: usize = 0x2134;
pub const SEITE: usize = 0x59650;
pub const PLAETZE: usize = 40;
/// FL_2027.exe FUN_1408ca920 (0x1408ca920): kinds 0..=0xb0 (`kind < 0xb1`), value at record + 8 + kind·0x24.
pub const ARTEN: usize = 0xb1;
/// FL_2027.exe FUN_1408ca920 mode 5 (the total the stats getters use) adds sections 0..7; section 8 stays out
/// (modes 0/1 = sections 0-2 / 3-5 are the halves, modes 2/3/4 = sections 6/7/8 alone).
pub const ABSCHNITTE_SUMME: usize = 8;
pub const KOPF: [u32; 2] = [65533, 65534];
pub const STARTELF: u8 = 11;
pub const GOAL: u8 = 0; pub const OWNGOAL: u8 = 1; pub const ASSIST: u8 = 4; pub const SHOOT: u8 = 6; pub const SHOOT_INFRAME: u8 = 17;
pub const SHOOT_PK: u8 = 21; pub const PASS: u8 = 22; pub const PASS_OK: u8 = 23; pub const CENTERING: u8 = 30; pub const TACKLE_OK: u8 = 50;
pub const FOUL: u8 = 55; pub const OFFSIDE: u8 = 56; pub const CARD_Y: u8 = 57; pub const CARD_R: u8 = 58; pub const FK: u8 = 61; pub const CK: u8 = 63;
pub const BALLTOUCH: u8 = 67; pub const CUTPASS: u8 = 78; pub const GKSAVE: u8 = 133; pub const LAUF: u8 = 173;
/// Dribbles tried / won and balls lost (names from the game's own table).
pub const DRIBBLE: u8 = 65; pub const DRIBBLE_OK: u8 = 66; pub const VERLOREN: u8 = 89;
/// Shots split by body part: header + strong foot + weak foot = SHOOT. Passes split by direction, each tried / arrived:
/// forward + sideways + backward = PASS / PASS_OK. The sums hold for every player of the match of 20.11. (docs).
pub const KOPFSCHUSS: u8 = 9; pub const STARKER_FUSS: u8 = 10; pub const SCHWACHER_FUSS: u8 = 11; pub const SCHUSS_BOX: u8 = 19;
pub const PASS_RICHTUNG: [u8; 6] = [40, 41, 42, 43, 44, 45];
/// Further kinds kept in the match file beside STAT.
pub const ZUSATZ: [(&str, u8); 13] = [("schuesse_kopf", KOPFSCHUSS), ("schuesse_starker_fuss", STARKER_FUSS), ("schuesse_schwacher_fuss", SCHWACHER_FUSS), ("schuesse_strafraum", SCHUSS_BOX),
    ("paesse_vor", 40), ("paesse_vor_ok", 41), ("paesse_quer", 42), ("paesse_quer_ok", 43), ("paesse_rueck", 44), ("paesse_rueck_ok", 45),
    ("dribblings", DRIBBLE), ("dribblings_ok", DRIBBLE_OK), ("ballverluste", VERLOREN)];
pub const STAT: [(&str, u8); 14] = [("schuesse", SHOOT), ("schuesse_aufs_tor", SHOOT_INFRAME), ("paesse", PASS), ("paesse_erfolgreich", PASS_OK),
    ("flanken", CENTERING), ("fouls", FOUL), ("abseits", OFFSIDE), ("freistoesse", FK), ("ecken", CK), ("paraden", GKSAVE),
    ("abgefangene_paesse", CUTPASS), ("zweikaempfe_gewonnen", TACKLE_OK), ("gelb", CARD_Y), ("rot", CARD_R)];
const GB: u64 = 1 << 30;

/// Read-only access to the game's memory: writable regions and bytes. Exchangeable so the tests run without the game.
pub trait Mem: Send {
    fn regions(&mut self) -> Vec<(u64, u64)>;
    fn read(&mut self, adr: u64, n: usize) -> Option<Vec<u8>>;
    fn alive(&mut self) -> bool;
    /// The helper searches itself (one round trip instead of gigabytes over the pipe).
    fn bloecke(&mut self) -> Option<Vec<u64>> { None }
    /// Writes bytes into the game; only `wechsel` and fl27taktik.rs use it. False where writing is not possible.
    fn schreiben(&mut self, _adr: u64, _b: &[u8]) -> bool { false }
    /// Asked once every check has passed, before the first byte: may CalcioM write at all? The error is for the person.
    fn schreibrecht(&mut self) -> Result<(), String> { Ok(()) }
    /// The helper makes the substitution itself (it holds the right to the game's memory).
    fn wechsel_dienst(&mut self, _side: usize, _rein: u32, _raus: u32) -> Option<Result<(), String>> { None }
    /// The helper writes itself: tactic values (offset in the copy, value now, new value) or a sub (going off, coming on).
    fn taktik_dienst(&mut self, _side: usize, _kader: &[u32], _werte: &[(usize, u32, u32)], _wechsel: Option<(u32, u32)>) -> Option<Result<(), String>> { None }
}
#[cfg(unix)]
pub struct ProcMem { pub pid: u32, file: std::fs::File }
#[cfg(unix)]
impl ProcMem {
    pub fn open(pid: u32) -> std::io::Result<ProcMem> { Ok(ProcMem { pid, file: std::fs::File::open(format!("/proc/{pid}/mem"))? }) }
}
#[cfg(unix)]
impl Mem for ProcMem {
    fn regions(&mut self) -> Vec<(u64, u64)> {
        std::fs::read_to_string(format!("/proc/{}/maps", self.pid)).unwrap_or_default().lines().filter_map(|l| {
            let mut it = l.split_whitespace();
            let (range, perm) = (it.next()?, it.next()?);
            if !perm.starts_with("rw") { return None; }
            let (a, b) = range.split_once('-')?;
            Some((u64::from_str_radix(a, 16).ok()?, u64::from_str_radix(b, 16).ok()?))
        }).collect()
    }
    fn read(&mut self, adr: u64, n: usize) -> Option<Vec<u8>> {
        let mut b = vec![0u8; n];
        self.file.read_exact_at(&mut b, adr).ok().map(|_| b)
    }
    fn alive(&mut self) -> bool { noch_fl27(self.pid) }
    fn schreiben(&mut self, adr: u64, b: &[u8]) -> bool {
        use std::os::unix::fs::FileExt;
        std::fs::OpenOptions::new().write(true).open(format!("/proc/{}/mem", self.pid)).and_then(|f| f.write_all_at(b, adr)).is_ok()
    }
}

fn u32_at(b: &[u8], i: usize) -> u32 { u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) }

/// Our memory access seen as the Coaching Zone's (it reads through `&self`); regions over 1 GB stay out as before.
struct CzMem<'a>(std::cell::RefCell<&'a mut dyn Mem>);
impl cz::process::Memory for CzMem<'_> {
    fn read(&self, addr: u64, len: usize) -> Option<Vec<u8>> {
        let mut m = self.0.borrow_mut();
        if unter_wine() { lesen_schonend(&mut **m, addr, len, WINE_STUECK, std::time::Duration::from_millis(4)) } else { m.read(addr, len) }
    }
    fn regions(&self) -> Vec<cz::process::Region> {
        self.0.borrow_mut().regions().into_iter().filter(|(lo, hi)| hi - lo <= GB).map(|(lo, hi)| cz::process::Region { start: lo, len: hi - lo }).collect()
    }
}
// ---------------------------------------------------------------- live substitution (experiment, feature live_wechsel)
/// FL27 keeps both line-ups of the running match in one object; its pointer sits at a fixed place of FL_2027.exe 1.00
/// (read by the game's own getter at 0x1408e1af0). The home list is at +0x14, the away list 0x248 behind it, the
/// substitution queues as in `cz::lineup` (one block of 0x340 per side).
pub const AUFSTELLUNG_ZEIGER: u64 = 0x1436f38a0;
const AUFSTELLUNG_AB: u64 = 0x14;
/// The home list of the running match: through the fixed pointer, else by searching (both checked like the Coaching Zone does).
fn aufstellung_finden(m: &mut dyn Mem) -> Option<u64> {
    let g = m.read(AUFSTELLUNG_ZEIGER, 8).map(|b| u64::from_le_bytes(b[..8].try_into().unwrap()));
    let cm = CzMem(std::cell::RefCell::new(m));
    if let Some(l) = g.filter(|g| *g > 0x10000).map(|g| g + AUFSTELLUNG_AB) { if cz::lineup::verify(&cm, l) { return Some(l); } }
    let v = cz::lineup::find(&cm);
    (v.len() == 1).then(|| v[0])
}
/// Where the home list really is in that object in a running match (25.12.; AUFSTELLUNG_AB there holds the start formations).
const LIVE_ELF_AB: u64 = 0x1f8;
/// Per side: FL27's list of squad places (the first eleven are on the pitch) and its queue (coming on, going off, status).
pub struct LiveElf { pub liste: [Vec<u8>; 2], pub schlange: [Vec<(u32, u32, u32)>; 2] }
/// The line-ups through the fixed pointer only, no search.
pub fn live_elf(m: &mut dyn Mem) -> Result<LiveElf, String> {
    let g = m.read(AUFSTELLUNG_ZEIGER, 8).map(|b| u64::from_le_bytes(b[..8].try_into().unwrap())).filter(|g| *g > 0x10000).ok_or("keine Aufstellung im Speicher")?; // roh
    let l = g + LIVE_ELF_AB;
    let cm = CzMem(std::cell::RefCell::new(&mut *m));
    let lu = if cz::lineup::verify(&cm, l) { cz::lineup::read(&cm, l) } else { None }.ok_or("Aufstellung passt nicht")?; // roh
    let mut liste = |s: u64| m.read(l + s * cz::lineup::AWAY, 40).ok_or("Aufstellung nicht lesbar"); // roh
    Ok(LiveElf { liste: [liste(0)?, liste(1)?], schlange: lu.queue.map(|q| q.iter().map(|e| (e.in_slot, e.out_slot, e.status)).collect()) })
}
/// Asks FL27 for a substitution the way its own queue holds them: entry (in, out, requested) and the queue head pointing at
/// the player going off; FL27 makes it at the next stoppage. Seen working twice (21.11., both times slot 10) and failing
/// at other times, so it stays an experiment. `rein`/`raus`: squad slots (places in the stats block).
pub fn wechsel(m: &mut dyn Mem, side: usize, rein: u32, raus: u32) -> Result<(), String> {
    use crate::inhalt::t;
    if let Some(r) = m.wechsel_dienst(side, rein, raus) { return r; }
    use cz::lineup::{AWAY, QUEUE, QUEUE_LEN, STATUS_DONE, STATUS_REQUESTED};
    if side > 1 || rein >= 40 || raus >= 40 { return Err(t("ui.lw.nicht_gefunden").into()); }
    let l = aufstellung_finden(m).ok_or_else(|| t("ui.lw.keine_aufstellung").to_string())?;
    let lu = cz::lineup::read(&CzMem(std::cell::RefCell::new(m)), l).ok_or_else(|| t("ui.lw.keine_aufstellung").to_string())?;
    let liste = m.read(l + side as u64 * AWAY, 40).ok_or_else(|| t("ui.lw.keine_aufstellung").to_string())?;
    let (elf, bank) = liste.split_at(11);
    let (xi, q) = (&lu.xi[side], &lu.queue[side]);
    // FL27 drops a sub unless its own list has the man going off in the eleven and the one coming on on the bench
    if !elf.contains(&(raus as u8)) || !bank.contains(&(rein as u8)) || !xi.contains(&raus) || xi.contains(&rein) { return Err(t("ui.lw.passt_nicht").into()); }
    if q.iter().any(|e| e.status == STATUS_REQUESTED && (e.in_slot == rein || e.out_slot == raus)) { return Err(t("ui.lw.schon_angemeldet").into()); }
    if q.iter().any(|e| e.status == STATUS_DONE && e.out_slot == rein) { return Err(t("ui.lw.schon_raus").into()); }
    let frei = q.iter().position(|e| e.free()).filter(|_| q.iter().filter(|e| !e.free()).count() < lu.limit[side] as usize).ok_or_else(|| t("ui.lw.keine_mehr").to_string())?;
    m.schreibrecht()?;
    let e = l + QUEUE[side] + frei as u64 * 12;
    let mut b = rein.to_le_bytes().to_vec();
    b.extend(raus.to_le_bytes());
    if !m.schreiben(e, &b) || !m.schreiben(e + 8, &STATUS_REQUESTED.to_le_bytes()) || !m.schreiben(l + QUEUE[side] - 4, &[raus as u8]) { return Err(t("ui.lw.nicht_schreibbar").into()); }
    debug_assert!(QUEUE_LEN == 6);
    Ok(())
}

/// Under Wine every ReadProcessMemory goes through wineserver, which FL27 needs too: the search's 64 MB reads in
/// pieces of at most this size, with a short pause between them, so FL27 keeps its turn.
pub const WINE_STUECK: usize = 4 << 20;
fn lesen_schonend(m: &mut dyn Mem, adr: u64, len: usize, stueck: usize, pause: std::time::Duration) -> Option<Vec<u8>> {
    if len <= stueck { return m.read(adr, len); }
    let mut out = Vec::with_capacity(len);
    for off in (0..len).step_by(stueck) {
        if off > 0 { std::thread::sleep(pause); }
        out.extend(m.read(adr + off as u64, stueck.min(len - off))?);
    }
    Some(out)
}
/// All statistics blocks (address of the first home record), found by the Coaching Zone: three records in a row with the
/// home head, the away head one side further, a plausible player id; the head's upper 16 bits may vary between matches.
pub fn bloecke(m: &mut dyn Mem) -> Vec<u64> {
    if let Some(b) = m.bloecke() { return b; }
    cz::stats::find_blocks(&CzMem(std::cell::RefCell::new(m)))
}
/// The block of the running match through the match object (only FL_2027.exe 1.00, every step checked; no search).
fn laufender_block(m: &mut dyn Mem) -> Option<u64> { let sp = crate::fl27taktik::spiel(m).ok()?; crate::fl27taktik::statistik(m, sp).ok() }
/// One reading of the block at `basis` through the Coaching Zone (both sides, 40 places each).
/// None also for a block FL27 has given back and is writing over: a "goal count" of millions would be walked one by one
/// (memory full, CalcioM gone while FL27 runs on).
pub fn schnappschuss(m: &mut dyn Mem, basis: u64) -> Option<cz::stats::Snapshot> {
    let s = cz::stats::Snapshot::read(&CzMem(std::cell::RefCell::new(m)), basis)?;
    use cz::stats::kind::{FREE_KICK_GOAL, PENALTY_GOAL};
    let gezaehlt = [GOAL, OWNGOAL, ASSIST, SHOOT, SHOOT_INFRAME, SHOOT_PK, OFFSIDE, CARD_Y, CARD_R, FK, CK, GKSAVE].map(usize::from).into_iter().chain([FREE_KICK_GOAL, PENALTY_GOAL]);
    let gut = gezaehlt.into_iter().all(|k| s.players().all(|(_, _, p)| (0..cz::stats::PERIODS).all(|ab| p.get(k, ab) < 100)));
    gut.then_some(s)
}
/// The reading in CalcioM's form: per place the kinds with any value. The Coaching Zone reads kinds 0..0xAF; kind 0xB0
/// (the game knows it, `kind < 0xb1`) is used nowhere and stays out (wish in PAKETE.md).
pub fn stand(s: &cz::stats::Snapshot) -> Stand {
    let seite = |side: usize| s.sides[side].iter().enumerate().filter_map(|(pl, x)| x.as_ref().map(|x| Spieler {
        platz: pl as u8, pid: x.id,
        w: (0..cz::stats::KINDS).filter_map(|k| { let v: [u32; 9] = std::array::from_fn(|ab| x.get(k, ab)); v.iter().any(|y| *y > 0).then_some((k as u8, v)) }).collect(),
    })).collect();
    Stand { s: [seite(0), seite(1)] }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Spieler { pub platz: u8, pub pid: u32, pub w: Vec<(u8, [u32; 9])> }
impl Spieler {
    pub fn art(&self, k: u8) -> [u32; 9] { self.w.iter().find(|x| x.0 == k).map(|x| x.1).unwrap_or([0; 9]) }
    pub fn sum(&self, k: u8) -> u32 { self.art(k)[..ABSCHNITTE_SUMME].iter().sum() }
    pub fn im_spiel(&self) -> bool { !self.w.is_empty() }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Stand { pub s: [Vec<Spieler>; 2] }

pub fn lesen(m: &mut dyn Mem, basis: u64) -> Option<Stand> { schnappschuss(m, basis).map(|s| stand(&s)) }
pub fn summe(sp: &[Spieler], k: u8) -> u32 { sp.iter().map(|x| x.sum(k)).sum() }
pub fn kennung(st: &Stand) -> (Vec<u32>, Vec<u32>) {
    let f = |v: &Vec<Spieler>| v.iter().filter(|x| x.platz < STARTELF).map(|x| x.pid).collect();
    (f(&st.s[0]), f(&st.s[1]))
}
pub fn umfang(st: &Stand) -> u32 { st.s.iter().map(|v| summe(v, PASS) + summe(v, BALLTOUCH)).sum() }
/// Goals (incl. free kicks and penalties) plus the opponent's own goals.
pub fn endstand(st: &Stand) -> (u32, u32) {
    (summe(&st.s[0], GOAL) + summe(&st.s[1], OWNGOAL), summe(&st.s[1], GOAL) + summe(&st.s[0], OWNGOAL))
}
/// A match FL27 played without extra time (vl=0: friendlies, rounds straight to penalties) has nothing behind the 90
/// minutes and stoppage (sections 0..=6) but the shoot-out (Discord 18.12.: Audi Cup shoot-out goals came in as match
/// goals). Takes sections 7 and 8 out of the match (score, scorers, figures) and gives the shoot-out score; None: none.
pub fn elfer_abziehen(d: &mut SpielDoc) -> Option<(u8, u8)> {
    let tore = |s: usize| -> u32 { d.st.s[s].iter().map(|x| x.art(GOAL)[7..].iter().sum::<u32>()).sum() };
    let p = (tore(0), tore(1));
    if p == (0, 0) { return None; }
    for x in d.st.s.iter_mut().flatten() { for (_, v) in x.w.iter_mut() { v[7] = 0; v[8] = 0; } }
    (d.hg, d.ag) = endstand(&d.st);
    d.xg = [xg(&d.st.s[0]), xg(&d.st.s[1])];
    // section 7/8 events carry minute 91+ without stoppage (`minute`)
    d.ev.retain(|e| e.min <= 90 || e.plus > 0);
    Some((p.0.min(255) as u8, p.1.min(255) as u8))
}
/// Simple xG: penalty 0.76, on target 0.12, off target 0.04. shortcut: no shot location, upgrade when positions are found.
pub fn xg(sp: &[Spieler]) -> f32 {
    let pk = summe(sp, SHOOT_PK) as f32;
    let auf = (summe(sp, SHOOT_INFRAME) as f32 - pk).max(0.0);
    let neben = (summe(sp, SHOOT) as f32 - auf - pk).max(0.0);
    ((pk * 0.76 + auf * 0.12 + neben * 0.04) * 100.0).round() / 100.0
}
/// What FL27 keeps next to the player places and the Coaching Zone does not read: possession per minute, the game's own
/// live grades and where the attacks went. Each part is checked when read; a part with implausible values stays empty
/// and the views keep their own estimate (ball touches, CalcioM's grade). Offsets: docs/FL27_SPEICHER_ARTEN.md.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extra {
    /// Possession per match minute (0..120), [home, away]; the share is home / (home + away).
    pub besitz: Option<Vec<[f32; 2]>>,
    /// FL27's grade per (side, place).
    pub noten: Vec<(u8, u8, f32)>,
    /// Ball actions in the attacking third per side: [left, centre, right].
    pub angriff: Option<[[u32; 3]; 2]>,
    /// Everyone who is or was on the pitch, from behind the kinds of his place (empty when implausible).
    pub plaetze: Vec<Platz>,
    /// Pressure per match minute [home, away] (DRUCK), collected while following the match; the momentum curve is made of it.
    pub druck: Vec<[f32; 2]>,
    /// Entries of `druck` before the second half, before and between extra time, as far as played: added time is counted there.
    pub pausen: Vec<u32>,
    /// The running minute of the match (10 in minute 10).
    pub minute: Option<u32>,
    /// The first half is over (Mitlauf::zeit_weiter): from the break on.
    pub pause: bool,
}
/// A player's values behind the kinds. Every group was checked on its own: None / empty = implausible, not shown.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Platz { pub side: u8, pub platz: u8, pub pid: u32, pub auf: bool, pub pos: u8,
    /// On the pitch from this minute, until this one (None: still on).
    pub von: u32, pub bis: Option<u32>,
    /// FL27's stamina in per cent.
    pub kraft: Option<u8>,
    /// Distance run, with the ball, of his passes; in FL27's own metres (see `Extra::km`).
    pub weg: Option<[f32; 3]>,
    /// Seconds really played (a match of 2 × 2.5 minutes has about 330), the time the distances belong to.
    pub sek: u32,
    /// Where he was: RASTER_REIHEN rows from the own goal line × RASTER_SPALTEN columns from the left.
    pub raster: Vec<u32> }
impl Platz { pub fn minuten(&self, jetzt: u32) -> u32 { self.bis.unwrap_or(jetzt).saturating_sub(self.von) } }
pub const RASTER_REIHEN: usize = 14;
pub const RASTER_SPALTEN: usize = 10;
/// km per 90 minutes the middle outfield player of a match runs in real football; see `Extra::km`.
pub const KM_MITTE: std::ops::RangeInclusive<f32> = 9.5..=11.5;
/// How much of the players' differences in distance stays: 1.0 = all of FL27's, 0.0 = everyone alike.
pub const KM_SPREIZUNG: f32 = 0.6;
/// A side's own part starts this far before its first player place.
pub const SEITENKOPF: u64 = 0x64D8;
const BESITZ: usize = 0x2C;
const BESITZ_MINUTEN: usize = 120;
/// 14×10 u32 grid per section (0x234 bytes), section 6 = whole match; rows 9-13 = attacking third.
const RASTER: usize = 0xAE8;
const RASTER_ABSCHNITT: usize = 0x234;
/// Behind the last kind of a place (docs/FL27_SPEICHER_ARTEN.md, to be confirmed for FL27 with a dump): minutes on and
/// off, position (0 keeper … 12, 13 bench), captain, starter, grade (f32), 14×10 u32 grid, time, stamina, distances (f32).
const R_EIN: usize = 0x18EC; const R_AUS: usize = 0x18ED; const R_WECHSEL: usize = 0x18F0; const R_POS: usize = 0x18F8; const R_POSZEIT: usize = 0x18FC;
const R_KAPITAEN: usize = 0x1932; const R_STARTELF: usize = 0x1933; const NOTE: usize = 0x1934; const R_RASTER: usize = 0x1938;
const R_ZEIT: usize = 0x1B68; const R_KRAFT: usize = 0x1B88; const R_WEG: usize = 0x1B8C;
const BANK: u8 = 13;
/// A minute field with a real minute in it (0 and 0xFF = none).
fn minute_gesetzt(b: u8) -> Option<u32> { (1..=130).contains(&b).then_some(b as u32) }
fn f32_at(b: &[u8], i: usize) -> Option<f32> { b.get(i..i + 4).map(|x| f32::from_le_bytes(x.try_into().unwrap())) }
impl Extra {
    /// Possession [home, away] in per cent over minutes `von..bis`; None without values there.
    pub fn anteil(&self, von: usize, bis: usize) -> Option<[u32; 2]> {
        let b = self.besitz.as_ref()?;
        let s = b.iter().take(bis).skip(von).fold([0.0f32; 2], |a, x| [a[0] + x[0], a[1] + x[1]]);
        (s[0] + s[1] > 0.0).then(|| { let h = (100.0 * s[0] / (s[0] + s[1])).round() as u32; [h, 100 - h] })
    }
    pub fn platz(&self, side: usize, platz: usize) -> Option<&Platz> { self.plaetze.iter().find(|x| x.side as usize == side && x.platz as usize == platz) }
    /// FL27's metres → km of a full-length match: a match in FL27 lasts a few real minutes, so the metres are scaled from
    /// the seconds played to the minutes on the clock. Gives (km on the clock per FL27 metre, the middle outfield player's
    /// km per clock minute after that). None before minute 10 or when the middle outfield player would not run 5–20 km
    /// per 90 minutes (then only comparisons within the match are shown). Seen in game 14.12.: 1.6–4.4 m/s.
    pub fn km_mass(&self, minute: u32) -> Option<(f32, f32)> {
        let mut v: Vec<(f32, f32)> = self.plaetze.iter().filter(|x| x.pos != 0 && x.minuten(minute) >= 10 && x.sek > 0)
            .filter_map(|x| x.weg.map(|w| (w[0] / x.sek as f32, x.minuten(minute) as f32 * 60.0 / x.sek as f32))).collect();
        if v.len() < 7 { return None; }
        let mitte = v.len() / 2;
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        if !(5.0..=20.0).contains(&(v[mitte].0 * 5.4)) { return None; }
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        let f = v[mitte].1 / 1000.0;
        let mut r: Vec<f32> = self.plaetze.iter().filter(|x| x.pos != 0 && x.minuten(minute) >= 10)
            .filter_map(|x| x.weg.map(|w| w[0] * f / x.minuten(minute) as f32)).collect();
        r.sort_by(|a, b| a.total_cmp(b));
        let m = r[r.len() / 2];
        (m > 0.0).then_some((f, m))
    }
    /// A player's km, as a real match of that length would show them (Reddit 19.12.: "over 20 km"). FL27 is played at
    /// a few times the speed of a real match with hardly any pauses, so its distance scaled up to the clock comes out at
    /// 15–24 km per 90 minutes. So the middle outfield player is brought into a real band (KM_MITTE per 90 minutes; a
    /// match inside it stays as measured) and the differences between the players are kept, but narrowed by KM_SPREIZUNG,
    /// because FL27 spreads them wider than real football does (top runners 13–14 km, centre-backs 9–10 km).
    pub fn km(&self, p: &Platz, minute: u32) -> Option<f32> {
        let (f, mitte) = self.km_mass(minute)?;
        let min = p.minuten(minute);
        if min == 0 { return Some(0.0); }
        let rate = p.weg?[0] * f / min as f32;
        let ziel = (mitte * 90.0).clamp(*KM_MITTE.start(), *KM_MITTE.end()) / 90.0;
        Some(ziel * (rate / mitte).max(0.0).powf(KM_SPREIZUNG) * min as f32)
    }
    /// Kilometres of a whole side.
    pub fn km_team(&self, side: usize, minute: u32) -> Option<f32> { self.km_mass(minute)?; Some(self.plaetze.iter().filter(|x| x.side as usize == side).filter_map(|x| self.km(x, minute)).sum()) }
    /// Field tilt: the home side's share (per cent) of both sides' actions in the attacking third.
    pub fn tilt(&self) -> Option<f32> { let s = self.angriff?.map(|x| x.iter().sum::<u32>() as f32); (s[0] + s[1] > 0.0).then(|| 100.0 * s[0] / (s[0] + s[1])) }
    pub fn note(&self, side: usize, platz: usize) -> Option<f32> { self.noten.iter().find(|x| x.0 as usize == side && x.1 as usize == platz).map(|x| x.2) }
}
/// Reads the side heads and places of the block at `basis` (read only).
pub fn extra_lesen(m: &mut dyn Mem, basis: u64) -> Extra {
    let kopf = RASTER + 7 * RASTER_ABSCHNITT;
    let koepfe: Vec<Option<Vec<u8>>> = (0..2).map(|s| basis.checked_sub(SEITENKOPF).and_then(|a| m.read(a + (s * SEITE) as u64, kopf))).collect();
    let plaetze: Vec<Option<Vec<u8>>> = (0..2).map(|s| m.read(basis + (s * SEITE) as u64, PLAETZE * REC)).collect();
    let mut e = extra_aus([koepfe[0].as_deref(), koepfe[1].as_deref()], [plaetze[0].as_deref(), plaetze[1].as_deref()]);
    for s in 0..2 {
        let Some(jetzt) = crate::fl27taktik::ausdauer(m, basis, s) else { continue };
        for p in e.plaetze.iter_mut().filter(|p| p.side as usize == s && p.auf && p.kraft.is_some()) {
            if let Some(x) = jetzt.iter().find(|x| x.0 == p.pid) { p.kraft = Some(x.1); }
        }
    }
    e
}
/// The checks: possession finite, 0..=100 per minute and something there; the side grid below 100,000 per cell with
/// something in the last third. The places: 7..=11 on the pitch per side with exactly one keeper, else nothing of them;
/// then each on its own: grades 1..=10 for everyone on the pitch; stamina 0..=100; distances finite, with the ball ≤ all; the grids
/// filled for everyone with the keepers behind their team (else the rows run the other way).
pub fn extra_aus(kopf: [Option<&[u8]>; 2], plaetze: [Option<&[u8]>; 2]) -> Extra {
    let mut e = Extra::default();
    if let [Some(h), Some(a)] = kopf {
        let b: Option<Vec<[f32; 2]>> = (0..BESITZ_MINUTEN).map(|i| Some([f32_at(h, BESITZ + 4 * i)?, f32_at(a, BESITZ + 4 * i)?])).collect();
        e.besitz = b.filter(|v| v.iter().flatten().all(|x| x.is_finite() && (0.0..=100.0).contains(x)) && v.iter().flatten().sum::<f32>() > 0.0);
        let drittel = |k: &[u8]| -> Option<[u32; 3]> {
            let o = RASTER + 6 * RASTER_ABSCHNITT;
            let z: Vec<u32> = (0..140).map(|i| k.get(o + 4 * i..o + 4 * i + 4).map(|_| u32_at(k, o + 4 * i))).collect::<Option<_>>()?;
            if z.iter().any(|x| *x >= 100_000) { return None; }
            let sp = |a: usize, b: usize| (9..14).flat_map(|r| (a..b).map(move |c| r * 10 + c)).map(|i| z[i]).sum::<u32>();
            Some([sp(0, 3), sp(3, 7), sp(7, 10)])
        };
        e.angriff = drittel(h).zip(drittel(a)).map(|(x, y)| [x, y]).filter(|v| v.iter().flatten().sum::<u32>() > 0);
    }
    let mut roh: Vec<(u8, u8, Roh)> = vec![];
    for (side, p) in plaetze.iter().enumerate() {
        let Some(p) = p else { return e };
        roh.extend(p.chunks_exact(REC).enumerate().filter(|(_, r)| u32_at(r, 0) & 0xffff == KOPF[side] && u32_at(r, 4) != 0).map(|(pl, r)| (side as u8, pl as u8, Roh::aus(r))));
    }
    // "off" runs along with the clock for everyone still playing (seen in game 14.12.: 10 for all 22 in minute 10), so
    // only who stopped before the latest minute is off
    let letzte = roh.iter().filter_map(|x| minute_gesetzt(x.2.aus)).max().unwrap_or(0);
    let raus = |x: &Roh| minute_gesetzt(x.aus).filter(|m| *m < letzte);
    let auf = |x: &Roh| x.position < BANK && x.ein != 0xFF && raus(x).is_none();
    for side in 0..2u8 {
        let da: Vec<&Roh> = roh.iter().filter(|x| x.0 == side && auf(&x.2)).map(|x| &x.2).collect();
        // in the minute of a change the one who went off still has the latest minute too
        let frisch = da.iter().filter(|x| letzte > 0 && x.ein as u32 == letzte).count();
        if da.len() < 7 || da.len() > 11 + frisch || da.iter().filter(|x| x.position == 0).count() != 1 { return e; }
    }
    e.minute = (letzte > 0).then_some(letzte);
    let gut = |n: f32| (1.0..=10.0).contains(&n);
    if roh.iter().all(|x| !auf(&x.2) || gut(x.2.note)) { e.noten = roh.iter().filter(|x| gut(x.2.note)).map(|x| (x.0, x.1, x.2.note)).collect(); }
    // everyone on the pitch, for the checks: (side, keeper, values)
    let da: Vec<(u8, bool, &Roh)> = roh.iter().filter(|x| auf(&x.2)).map(|x| (x.0, x.2.position == 0, &x.2)).collect();
    let mittel = |f: &dyn Fn(&Roh) -> f32, side: u8, tw: bool| { let v: Vec<f32> = da.iter().filter(|x| x.1 == tw && side == x.0).map(|x| f(x.2)).collect(); v.iter().sum::<f32>() / v.len().max(1) as f32 };
    let kraft = da.iter().all(|x| x.2.kondition <= 100) && da.iter().any(|x| x.2.kondition > 0);
    let weg_gut = |w: &[f32; 3]| w.iter().all(|x| x.is_finite() && (0.0..=1e7).contains(x)) && w[1] <= w[0];
    let weg = da.iter().all(|x| weg_gut(&x.2.wege));
    let raster = da.iter().all(|x| x.2.raster.iter().all(|z| *z < 10_000_000) && reihe(&x.2.raster).is_some())
        && (0..2).all(|s| mittel(&|x| reihe(&x.raster).unwrap_or(0.0), s, true) < mittel(&|x| reihe(&x.raster).unwrap_or(0.0), s, false));
    e.plaetze = roh.into_iter().filter(|x| auf(&x.2) || (x.2.ein != 0xFF && raus(&x.2).is_some())).map(|(side, platz, x)| Platz { side, platz, pid: x.id, auf: auf(&x), pos: x.position,
        von: if platz < STARTELF { 0 } else { minute_gesetzt(x.ein).unwrap_or(0) }, bis: raus(&x), sek: x.spielzeit,
        kraft: (kraft && x.kondition <= 100).then_some(x.kondition as u8), weg: (weg && weg_gut(&x.wege)).then_some(x.wege), raster: if raster && x.raster.iter().all(|z| *z < 10_000_000) { x.raster } else { vec![] } }).collect();
    e
}
/// The mean row of a grid (0 = own goal line … 13); None when it is empty.
pub fn reihe(raster: &[u32]) -> Option<f32> {
    let n: u64 = raster.iter().map(|x| *x as u64).sum();
    (n > 0).then(|| raster.iter().enumerate().map(|(i, x)| (i / RASTER_SPALTEN) as f64 * *x as f64).sum::<f64>() as f32 / n as f32)
}
/// The same across the pitch: the mean column (0 left … 9 right).
pub fn spalte(raster: &[u32]) -> Option<f32> {
    let n: u64 = raster.iter().map(|x| *x as u64).sum();
    (n > 0).then(|| raster.iter().enumerate().map(|(i, x)| (i % RASTER_SPALTEN) as f64 * *x as f64).sum::<f64>() as f32 / n as f32)
}
/// The end of a place as it lies in memory, unchecked; the dump writes it whole.
#[derive(Clone, Debug, serde::Serialize)]
struct Roh { id: u32, ein: u8, aus: u8, wechsel: u8, position: u8, positionszeit: u32, kapitaen: u8, startelf: u8, note: f32, spielzeit: u32, kondition: u32, wege: [f32; 3], raster: Vec<u32> }
impl Roh {
    /// `r`: one whole place (REC bytes).
    fn aus(r: &[u8]) -> Roh {
        let f = |o: usize| f32_at(r, o).unwrap_or(f32::NAN);
        Roh { id: u32_at(r, 4), ein: r[R_EIN], aus: r[R_AUS], wechsel: r[R_WECHSEL], position: r[R_POS], positionszeit: u32_at(r, R_POSZEIT), kapitaen: r[R_KAPITAEN], startelf: r[R_STARTELF], note: f(NOTE),
            spielzeit: u32_at(r, R_ZEIT), kondition: u32_at(r, R_KRAFT), wege: [f(R_WEG), f(R_WEG + 4), f(R_WEG + 8)], raster: (0..RASTER_REIHEN * RASTER_SPALTEN).map(|i| u32_at(r, R_RASTER + 4 * i)).collect() }
    }
}
/// CalcioM's own momentum weights: what puts the other side under pressure, per action. A shot on target is a shot too
/// (3 together); an offside is a foul too (−0.5 together).
const DRUCK: [(u8, f32); 8] = [(SHOOT, 1.0), (SHOOT_INFRAME, 2.0), (CK, 1.0), (CENTERING, 0.5), (TACKLE_OK, 0.6), (CUTPASS, 0.4), (FOUL, -0.4), (OFFSIDE, -0.1)];
/// Adds what happened since the last beat to minute `minute` of `d` (added time counted, Zeit::platz). The first reading of a match already under way (or over)
/// is spread evenly over the minutes of its 15-minute sections.
fn druck_dazu(d: &mut Vec<[f32; 2]>, alt: Option<&Stand>, neu: &Stand, minute: u32) {
    let jetzt = (minute.max(1) as usize - 1).min(179); // 120 minutes and the added time of four parts
    if d.len() <= jetzt { d.resize(jetzt + 1, [0.0; 2]); }
    for side in 0..2 {
        for x in &neu.s[side] {
            let x0 = alt.and_then(|a| a.s[side].iter().find(|y| y.pid == x.pid));
            for (k, g) in DRUCK {
                let (v, v0) = (x.art(k), x0.map_or([0; 9], |y| y.art(k)));
                for ab in (0..ABSCHNITTE_SUMME).filter(|&ab| v[ab] > v0[ab]) {
                    let wert = g * (v[ab] - v0[ab]) as f32;
                    let (von, bis) = match ab { _ if alt.is_some() => (jetzt, jetzt), 0..=5 => (15 * ab, 15 * ab + 14), 6 => (89, 89), _ => (15 * ab - 15, 15 * ab - 1) };
                    let (von, bis) = (von.min(jetzt), bis.min(jetzt));
                    for m in von..=bis { d[m][side] += wert / (bis - von + 1) as f32; }
                }
            }
        }
    }
}
/// Research dump (docs/FL27_SPEICHER_ARTEN.md), read-only: every block, every filled place, all ARTEN kinds with their
/// nine sections, and the record's tail behind the last kind (u32 index → value, non-zero only) where a grid could sit.
/// `wer(pid)` gives (name, position). Minutes are rough: sections 0..6 with running (LAUF) × 15.
pub fn rohdump(m: &mut dyn Mem, wer: &dyn Fn(u32) -> (String, String)) -> serde_json::Value {
    let ende = 8 + ARTEN * 0x24;
    let bloecke: Vec<serde_json::Value> = bloecke(m).into_iter().map(|basis| {
        let seiten: Vec<serde_json::Value> = (0..2).map(|side| {
            let roh = m.read(basis + (side * SEITE) as u64, PLAETZE * REC).unwrap_or_default();
            roh.chunks_exact(REC).enumerate().filter(|(_, r)| u32_at(r, 0) & 0xffff == KOPF[side] && u32_at(r, 4) > 0).map(|(platz, r)| {
                let pid = u32_at(r, 4);
                let art = |k: usize| -> Vec<u32> { (0..9).map(|ab| u32_at(r, 8 + k * 0x24 + ab * 4)).collect() };
                let arten: serde_json::Map<String, serde_json::Value> = (0..ARTEN).filter_map(|k| { let v = art(k); v.iter().any(|x| *x > 0).then(|| (k.to_string(), serde_json::json!(v))) }).collect();
                let rest: serde_json::Map<String, serde_json::Value> = (ende..REC).step_by(4).filter_map(|o| { let v = u32_at(r, o); (v > 0).then(|| (((o - ende) / 4).to_string(), serde_json::json!(v))) }).collect();
                let (name, pos) = wer(pid);
                // the bytes around FL27's own grade (captain, starter, f32), to check its place
                let note_roh: String = r[NOTE - 2..NOTE + 4].iter().map(|x| format!("{x:02x}")).collect();
                let roh = serde_json::to_value(Roh::aus(r)).unwrap_or_default();
                serde_json::json!({"platz": platz, "id": pid, "name": name, "pos": pos, "minuten": art(LAUF as usize)[..7].iter().filter(|x| **x > 0).count() * 15, "arten": arten, "rest": rest, "note_roh": note_roh, "ende": roh})
            }).collect()
        }).collect();
        let e = extra_lesen(m, basis);
        // the side heads raw as well (possession floats, section-6 grid), so a dump confirms or corrects the offsets
        let kopf: Vec<serde_json::Value> = (0..2).map(|s| {
            let k = basis.checked_sub(SEITENKOPF).and_then(|a| m.read(a + (s * SEITE) as u64, RASTER + 7 * RASTER_ABSCHNITT)).unwrap_or_default();
            let besitz: Vec<f32> = (0..BESITZ_MINUTEN).filter_map(|i| f32_at(&k, BESITZ + 4 * i)).collect();
            let raster: Vec<u32> = (0..140).filter_map(|i| { let o = RASTER + 6 * RASTER_ABSCHNITT + 4 * i; k.get(o..o + 4).map(|_| u32_at(&k, o)) }).collect();
            serde_json::json!({"besitz": besitz, "raster_gesamt": raster})
        }).collect();
        serde_json::json!({"basis": format!("{basis:#x}"), "heim": seiten[0], "gast": seiten[1], "kopf": kopf,
            "geprueft": {"besitz": e.anteil(0, BESITZ_MINUTEN), "noten": e.noten.len(), "angriff": e.angriff, "plaetze": e.plaetze.len(), "kondition": e.plaetze.iter().any(|x| x.kraft.is_some()),
                "laufweg": e.plaetze.iter().any(|x| x.weg.is_some()), "raster": e.plaetze.iter().any(|x| !x.raster.is_empty()), "km_mass_45_min": e.km_mass(45), "km_mass_90_min": e.km_mass(90)}})
    }).collect();
    serde_json::json!({"arten": ARTEN, "rest_ab_byte": ende, "bloecke": bloecke})
}
/// (minute, stoppage) from the section (0 = 0-15 … 5 = 75-90, 6 = stoppage); share 0..1 inside the section, else the middle.
/// FL27 counts stoppage time into the sections 2 and 5: a share from 1 on (`anteil_uhr`) is 45+ or 90+ there.
pub fn minute(ab: u8, anteil: Option<f64>) -> (u8, u8) {
    let a = anteil.unwrap_or(0.5).max(0.0);
    if a >= 1.0 && matches!(ab, 2 | 5) { return (15 * ab + 15, 1 + (15.0 * (a - 1.0)) as u8); }
    let a = if ab == 6 { a } else { a.min(0.99) };
    match ab {
        0..=5 => (15 * ab + (15.0 * a) as u8 + 1, 0),
        6 => (90, 1 + (4.0 * a) as u8),
        _ => (90 + 15 * (ab - 7) + (15.0 * a) as u8 + 1, 0),
    }
}
/// The share inside a section for FL27's clock (full minutes played), the middle of that minute.
fn anteil_uhr(ab: u8, min: u32) -> f64 {
    let (von, dauer) = match ab { 0..=5 => (15.0 * ab as f64, 15.0), 6 => (90.0, 4.0), _ => (15.0 * ab as f64 - 15.0, 15.0) };
    (min as f64 + 0.5 - von) / dauer
}

#[derive(Clone, Debug, PartialEq)]
pub enum EvArt { Tor { vorlage: Option<u32>, eigentor: bool }, Karte { rot: bool }, Wechsel { raus: Option<u32> } }
#[derive(Clone, Debug, PartialEq)]
pub struct Ev { pub min: u8, pub plus: u8, pub seite: u8, pub pid: u32, pub art: EvArt, pub konfidenz: u8, pub unsicher: bool }
#[derive(Clone, Debug)]
pub struct SpielDoc { pub spiel_id: String, pub home: u32, pub away: u32, pub hg: u32, pub ag: u32, pub ev: Vec<Ev>, pub st: Stand, pub xg: [f32; 2],
    /// FL27's own grades at the last reading (player id, grade); empty when they could not be read.
    pub noten: Vec<(u32, f32)>, pub besitz: Option<[u32; 2]>,
    /// The checked values beside the kinds at the last reading, with the pressure per minute.
    pub extra: Extra }
impl SpielDoc {
    /// Any ball played at all: a block filled for a match before its kick-off reads as 0:0 too.
    pub fn gespielt(&self) -> bool { umfang(&self.st) > 0 }
    /// Followed into the last quarter of an hour. A match that vanishes earlier was left or restarted, its score is no result.
    pub fn zu_ende(&self) -> bool { self.st.s.iter().flatten().any(|x| [LAUF, PASS, BALLTOUCH].iter().any(|&k| x.art(k)[5..].iter().any(|v| *v > 0))) }
    pub fn team(&self, k: u8) -> [u32; 2] { [summe(&self.st.s[0], k), summe(&self.st.s[1], k)] }
    /// The match file (schema 1 of pesm/fl/beobachter/schema.json, reduced to what the reader knows).
    pub fn json(&self) -> serde_json::Value {
        use serde_json::json;
        let ev: Vec<serde_json::Value> = self.ev.iter().enumerate().map(|(i, e)| {
            let mut v = json!({"seq": i + 1, "quelle": "speicher", "min": e.min, "plus": e.plus, "seite": if e.seite == 0 { "h" } else { "a" }, "konfidenz": e.konfidenz, "unsicher": e.unsicher});
            match &e.art {
                EvArt::Tor { vorlage, eigentor } => { v["typ"] = "tor".into(); v["pid"] = e.pid.into(); v["vorlage"] = json!(vorlage); v["eigentor"] = (*eigentor).into(); }
                EvArt::Karte { rot } => { v["typ"] = "karte".into(); v["pid"] = e.pid.into(); v["farbe"] = if *rot { "rot" } else { "gelb" }.into(); }
                EvArt::Wechsel { raus } => { v["typ"] = "wechsel".into(); v["rein"] = e.pid.into(); v["raus"] = json!(raus); }
            }
            v
        }).collect();
        let mut werte = serde_json::Map::new();
        for (n, k) in STAT { werte.insert(n.into(), json!(self.team(k))); }
        werte.insert("xg".into(), json!(self.xg));
        if let Some(b) = self.besitz { werte.insert("ballbesitz".into(), json!(b)); }
        if !self.extra.druck.is_empty() { werte.insert("druck_je_minute".into(), json!(self.extra.druck)); werte.insert("druck_pausen".into(), json!(self.extra.pausen)); }
        if let Some(a) = self.extra.angriff { werte.insert("angriffsdrittel".into(), json!(a)); }
        let mut spieler = serde_json::Map::new();
        for (side, v) in self.st.s.iter().enumerate() {
            for x in v {
                let mut d = json!({"seite": if side == 0 { "h" } else { "a" }, "platz": x.platz, "im_spiel": x.im_spiel(), "tore": x.sum(GOAL), "vorlagen": x.sum(ASSIST), "eigentore": x.sum(OWNGOAL)});
                for (n, k) in STAT.into_iter().chain(ZUSATZ) { if x.sum(k) > 0 { d[n] = x.sum(k).into(); } }
                if let Some(p) = self.extra.platz(side, x.platz as usize) { d["fl27"] = json!(p); }
                spieler.insert(x.pid.to_string(), d);
            }
        }
        json!({"schema": 1, "spiel_id": self.spiel_id, "quelle": "fl27", "status": "beendet",
            "meta": {"home": self.home, "away": self.away, "modul": "speicher"},
            "endstand": {"home": self.hg, "away": self.ag, "quelle": "speicher", "konfidenz": 100},
            "aufstellung": {"home": kennung(&self.st).0, "away": kennung(&self.st).1, "quelle": "speicher"},
            "ereignisse": ev, "statistik": {"quelle": "speicher", "werte": werte, "spieler": spieler, "warn": if self.besitz.is_some() { json!(["xG einfach (ohne Schussort)"]) } else { json!(["Ballbesitz aus Ballkontakten (nicht im Speicherblock)", "xG einfach (ohne Schussort)"]) }}})
    }
}

type Key = (u8, u32, u8, u8, u32);
/// Events from a state; anteile[(side, pid, kind, section, n)] = share inside the section (from following the match)
/// makes the minute exact; subs from following the match, without it the subs appear without "raus".
pub fn doc(st: &Stand, spiel_id: String, home: u32, away: u32, anteile: &HashMap<Key, f64>, wechsel: Option<&Vec<(u8, Option<u32>, u32, u8)>>) -> SpielDoc {
    let vorkommen = |side: u8, art: u8| -> Vec<(u8, Option<f64>, u32, u32)> {
        let mut out = vec![];
        for x in &st.s[side as usize] {
            for (ab, anz) in x.art(art).iter().enumerate().take(ABSCHNITTE_SUMME) {
                for n in 0..*anz { out.push((ab as u8, anteile.get(&(side, x.pid, art, ab as u8, n)).copied(), x.pid, n)); }
            }
        }
        out.sort_by(|a, b| (a.0, a.1.unwrap_or(0.5)).partial_cmp(&(b.0, b.1.unwrap_or(0.5))).unwrap());
        out
    };
    let mut liste: Vec<(u8, Option<f64>, u8, u32, EvArt)> = vec![];
    for side in 0..2u8 {
        let gegner = 1 - side;
        let mut vorl = vorkommen(side, ASSIST);
        for (ab, a, pid, _) in vorkommen(side, GOAL) {
            let v = vorl.iter().position(|x| x.0 == ab).map(|i| vorl.remove(i).2);
            liste.push((ab, a, side, pid, EvArt::Tor { vorlage: v, eigentor: false }));
        }
        for (ab, a, pid, _) in vorkommen(gegner, OWNGOAL) { liste.push((ab, a, side, pid, EvArt::Tor { vorlage: None, eigentor: true })); }
        let rote: HashSet<u32> = vorkommen(side, CARD_R).into_iter().map(|x| x.2).collect();
        let mut gelbe: HashMap<u32, u32> = HashMap::new();
        for (ab, a, pid, _) in vorkommen(side, CARD_Y) {
            let n = gelbe.entry(pid).or_default();
            *n += 1;
            if !(*n == 2 && rote.contains(&pid)) { liste.push((ab, a, side, pid, EvArt::Karte { rot: false })); } // yellow-red: the 2nd yellow is the red
        }
        for (ab, a, pid, _) in vorkommen(side, CARD_R) { liste.push((ab, a, side, pid, EvArt::Karte { rot: true })); }
    }
    let auto: Vec<(u8, Option<u32>, u32, u8)> = (0..2u8).flat_map(|s| st.s[s as usize].iter().filter(|x| x.platz >= STARTELF && x.im_spiel())
        .map(move |x| (s, None, x.pid, x.w.iter().filter_map(|(_, v)| v.iter().position(|y| *y > 0)).min().unwrap_or(0) as u8))).collect();
    for (s, raus, rein, ab) in wechsel.cloned().unwrap_or(auto) { liste.push((ab, None, s, rein, EvArt::Wechsel { raus })); }
    liste.sort_by(|a, b| (a.0, a.1.unwrap_or(0.5)).partial_cmp(&(b.0, b.1.unwrap_or(0.5))).unwrap());
    let ev = liste.into_iter().map(|(ab, a, side, pid, art)| {
        let (min, plus) = minute(ab, a);
        let konfidenz = match &art { EvArt::Wechsel { raus } => if raus.is_some() { 80 } else { 50 }, _ => if a.is_some() { 100 } else { 60 } };
        Ev { min, plus, seite: side, pid, art, konfidenz, unsicher: a.is_none() }
    }).collect();
    let (hg, ag) = endstand(st);
    SpielDoc { spiel_id, home, away, hg, ag, ev, xg: [xg(&st.s[0]), xg(&st.s[1])], st: st.clone(), noten: vec![], besitz: None, extra: Extra::default() }
}

/// The match minute as shown: it never goes back within a match.
#[derive(Default)]
struct Zeit { minute: u32,
    /// The minute on the momentum chart: `minute` with the added time of the parts before (it has no place of its own on the clock).
    platz: u32,
    /// A real minute (module's clock or FL27's memory) was seen in this match; `bekannt`: or the length of a section was measured.
    echt: bool, bekannt: bool,
    /// The break was recognised without the clock.
    pause: bool,
    /// Passes and touches so far, and since when they stand still.
    ruhe: Option<(u32, f64)> }
/// Start and length of the match's parts on the clock: both halves, both halves of extra time.
const TEILE: [(u32, u32); 4] = [(0, 45), (45, 45), (90, 15), (105, 15)];
/// Without the clock: added time of the first half and nobody touches the ball for this long (s) is the break.
const PAUSE_RUHE: f64 = 30.0;

/// Follows the running match in a 2-second beat (§1.4).
pub struct Mitlauf {
    finder: Box<dyn FnMut() -> Result<Option<Box<dyn Mem>>, String> + Send>,
    team_fn: Box<dyn Fn(&[u32]) -> u32 + Send>,
    m: Option<Box<dyn Mem>>,
    pub basis: Option<u64>,
    pub st: Option<Stand>,
    kenn: Option<(Vec<u32>, Vec<u32>)>,
    pub fehler: Option<String>,
    suche_ab: f64,
    start: Option<f64>,
    gesehen: HashMap<Key, f64>,
    /// FL27's own clock now (full minutes, from the module's status file) and at the moment an event was seen.
    pub uhr: Option<u32>,
    /// The module saw the break (Modulstand::pause).
    pause_uhr: bool,
    zeit: Zeit,
    gesehen_uhr: HashMap<Key, u32>,
    ab_start: HashMap<u8, f64>,
    wechsel: Vec<(u8, Option<u32>, u32, u8)>,
    /// The Coaching Zone's live tracker: events, minute, grades and places for the live view.
    pub tracker: cz::live::Tracker,
    /// FL27's process ended since the last beat: a match that ends now was broken off, not whistled (Discord 26.11.).
    pub abgebrochen: bool,
    /// FL27 was already open at the match start: the first search notes the figures of the match before.
    pub war_offen: bool,
    /// Those figures (FL27 keeps them in memory until the next kick-off); they are not our match while they stand still.
    alt: Vec<((Vec<u32>, Vec<u32>), u32)>,
    /// Possession, FL27's grades and attack sides of the last beat (checked; empty parts when implausible).
    pub extra: Extra,
    /// Beats in a row without a reading although FL27 runs.
    luecke: u32,
}
/// So many beats (10 s) may fail before the match counts as gone: one failed reading is no final whistle.
const LUECKE: u32 = 5;
pub const SUCHE_S: f64 = 30.0;
/// Under Wine the search is slower and costs FL27 more: at most one every 90 s.
pub fn suche_s(wine: bool) -> f64 { if wine { 90.0 } else { SUCHE_S } }
impl Mitlauf {
    pub fn new(finder: Box<dyn FnMut() -> Result<Option<Box<dyn Mem>>, String> + Send>, team_fn: Box<dyn Fn(&[u32]) -> u32 + Send>) -> Mitlauf {
        Mitlauf { finder, team_fn, m: None, basis: None, st: None, kenn: None, fehler: None, suche_ab: 0.0, start: None, gesehen: HashMap::new(), uhr: None, pause_uhr: false, zeit: Zeit::default(), gesehen_uhr: HashMap::new(), ab_start: HashMap::new(), wechsel: vec![], tracker: cz::live::Tracker::new(), abgebrochen: false, war_offen: false, alt: vec![], extra: Extra::default(), luecke: 0 }
    }
    fn neu(&mut self) { self.zeit = Zeit::default(); self.extra = Extra::default(); self.start = None; self.gesehen.clear(); self.gesehen_uhr.clear(); self.ab_start.clear(); self.wechsel.clear(); }
    fn lesen(&mut self, jetzt: f64) -> Option<cz::stats::Snapshot> {
        if self.m.as_mut().is_some_and(|m| !m.alive()) { self.abgebrochen = true; }
        if self.m.as_mut().map(|m| !m.alive()).unwrap_or(true) {
            self.basis = None;
            match (self.finder)() { Ok(m) => { self.m = m; self.fehler = None; } Err(e) => { self.m = None; self.fehler = Some(e); } }
        }
        let m = self.m.as_mut()?;
        // FL27's own pointer names the block of the running match; the search may meet a leftover one first
        if !self.war_offen {
            if let Some(b) = laufender_block(m.as_mut()) {
                if let Some(s) = schnappschuss(m.as_mut(), b) {
                    let x = (kennung(&stand(&s)), umfang(&stand(&s)));
                    if self.basis == Some(b) || !self.alt.contains(&x) { self.basis = Some(b); return Some(s); }
                }
            }
        }
        // a block without a single ball played may be a leftover while the match runs in another one: keep searching
        if let Some(b) = self.basis { if let Some(s) = schnappschuss(m.as_mut(), b) { if jetzt < self.suche_ab || umfang(&stand(&s)) > 0 { return Some(s); } } }
        if jetzt < self.suche_ab { return None; }
        self.suche_ab = jetzt + suche_s(unter_wine()); // at most one search (about 4 s of work) every 30 s (Wine: 90 s)
        let mut bl = bloecke(m.as_mut());
        if self.war_offen || !self.alt.is_empty() {
            let erste = std::mem::take(&mut self.war_offen);
            bl.retain(|b| {
                let Some(s) = lesen(m.as_mut(), *b) else { return true };
                let x = (kennung(&s), umfang(&s));
                if erste && x.1 > 0 { self.alt.push(x); return false; }
                !self.alt.contains(&x)
            });
        }
        if bl.is_empty() { self.basis = None; return None; }
        let mut pick = bl.iter().copied().find(|b| lesen(m.as_mut(), *b).is_some_and(|s| umfang(&s) > 0)).or(self.basis.filter(|b| bl.contains(b))).unwrap_or(bl[0]);
        if let (Some(k), Some(alt)) = (&self.kenn, self.st.as_ref().filter(|s| umfang(s) > 0)) {
            for b in &bl { if let Some(s) = lesen(m.as_mut(), *b) { if &kennung(&s) == k && umfang(&s) >= umfang(alt) { pick = *b; break; } } }
        }
        self.basis = Some(pick);
        schnappschuss(m.as_mut(), pick)
    }
    /// The live view of the match being followed (score, minute, players with grades, events), from the Coaching Zone.
    /// FL27's own grade replaces the Coaching Zone's estimate for every player who has one.
    pub fn ansicht(&self) -> Option<cz::live::MatchView> {
        self.st.as_ref()?;
        let mut v = self.tracker.view(None)?;
        (v.minute, v.minute_tracked) = (self.zeit.minute, self.zeit.bekannt);
        for p in v.players.iter_mut().filter(|p| p.rating.is_some()) { if let Some(n) = self.extra.note(p.side, p.slot) { p.rating = Some((n * 10.0).round() / 10.0); } }
        for p in v.players.iter_mut() { p.fitness = self.extra.platz(p.side, p.slot).and_then(|x| x.kraft); }
        Some(v)
    }
    /// The minute of this beat and whether the first half is over. The clock of the module goes first, then the minute FL27
    /// keeps with the players, then the tracker's estimate; once a real minute was seen the estimate is out, and a gap keeps
    /// the last minute (at least the start of the section being played). Added time of the first half stays 45.
    fn zeit_weiter(&mut self, st: &Stand, jetzt: f64) {
        let Some((s, geschaetzt, gemessen)) = self.tracker.view(None).map(|v| (v.period as u32, v.minute, v.minute_tracked)) else { return };
        // a clock far beyond the section being played is still the match before
        let echt = self.uhr.or(self.extra.minute).filter(|&m| s == 2 || s >= 5 || m <= 15 * (s + 1) + 2);
        let z = &mut self.zeit;
        let n = umfang(st);
        if z.ruhe.is_none_or(|r| r.0 != n) { z.ruhe = Some((n, jetzt)); }
        z.pause |= s >= 3 || s == 2 && self.uhr.is_none() && echt.is_some_and(|m| m >= 45) && z.ruhe.is_some_and(|r| jetzt - r.1 >= PAUSE_RUHE);
        let pause = z.pause || self.pause_uhr && s >= 2;
        let ab = match s { 0..=5 => 15 * s, 6 | 7 => 90, _ => 105 };
        z.echt |= echt.is_some();
        z.bekannt |= z.echt || gemessen;
        let m = match echt { Some(m) if s >= 3 => m, Some(m) => m.min(45), None if z.echt => ab, None => geschaetzt };
        z.minute = z.minute.max(m).max(ab);
        self.extra.pause = pause;
        // the chart's minute: a new part starts behind the added time of the one before; at the break it stands still.
        // Sections 7 and 8 without a pass are a shoot-out, not extra time
        let verlaengert = st.s.iter().flatten().any(|x| x.art(PASS)[7..].iter().any(|v| *v > 0));
        let teil = match s { 0..=2 => 0, 7 if verlaengert => 2, 8.. if verlaengert => 3, _ => 1 };
        let e = &mut self.extra;
        let n = e.druck.len() as u32;
        while e.pausen.len() < teil { let p = (e.pausen.last().copied().unwrap_or(0) + TEILE[e.pausen.len()].1).max(n); e.pausen.push(p); }
        let (von, dauer) = TEILE[teil];
        z.platz = if pause && teil == 0 { n.max(45) } else { n.max(e.pausen.last().copied().unwrap_or(0) + echt.unwrap_or(z.minute).saturating_sub(von).clamp(1, dauer + 15)) };
        // the tracker's guess for an event of now must not lie ahead of the clock (the goal at 24:30 is one of minute 25)
        for e in self.tracker.events.iter_mut() { e.minute = e.minute.min(z.minute + 1); }
    }
    pub fn live(&self) -> Option<(u32, u32)> { self.st.as_ref().map(endstand) }
    pub fn takt(&mut self, jetzt: f64) -> Option<SpielDoc> {
        let snap = self.lesen(jetzt);
        let Some(st) = snap.as_ref().map(stand) else {
            if self.st.is_some() && !self.abgebrochen && self.luecke < LUECKE { self.luecke += 1; return None; }
            let fertig = self.st.is_some().then(|| self.abschluss(jetzt));
            self.st = None;
            self.kenn = None;
            self.tracker = cz::live::Tracker::new();
            return fertig;
        };
        self.luecke = 0;
        if let Some(s) = snap { self.tracker.update(s, std::time::Instant::now()); }
        let mut fertig = None;
        if let Some(alt) = &self.st {
            if Some(kennung(&st)) != self.kenn || umfang(&st) < umfang(alt) { let war = (kennung(alt), umfang(alt)); fertig = Some(self.abschluss(jetzt)); self.alt.push(war); self.st = None; }
        }
        if self.st.is_none() {
            self.neu();
            self.kenn = Some(kennung(&st));
            self.start = (umfang(&st) == 0).then_some(jetzt); // joined mid-match: minutes only from the sections
        }
        // after a finished match was closed above, so its grades stay with it
        if let (Some(m), Some(b)) = (self.m.as_mut(), self.basis) { let (druck, pausen) = (std::mem::take(&mut self.extra.druck), std::mem::take(&mut self.extra.pausen)); self.extra = extra_lesen(m.as_mut(), b); (self.extra.druck, self.extra.pausen) = (druck, pausen); }
        self.zeit_weiter(&st, jetzt);
        let alt = self.st.take();
        druck_dazu(&mut self.extra.druck, alt.as_ref(), &st, self.zeit.platz);
        self.vergleichen(alt.as_ref(), &st, jetzt);
        self.st = Some(st);
        fertig
    }
    fn vergleichen(&mut self, alt: Option<&Stand>, neu: &Stand, jetzt: f64) {
        // what the first reading already holds happened at an unknown moment
        let uhr = alt.and(self.uhr.or(self.extra.minute.map(|m| m - 1)));
        for side in 0..2u8 {
            for x in &neu.s[side as usize] {
                let x0 = alt.and_then(|a| a.s[side as usize].iter().find(|y| y.pid == x.pid));
                for (art, v) in &x.w {
                    // only what becomes an event (`doc`) needs its moment
                    let ereignis = [GOAL, OWNGOAL, ASSIST, CARD_Y, CARD_R].contains(art);
                    let v0 = x0.map(|y| y.art(*art)).unwrap_or([0; 9]);
                    for ab in 0..9 {
                        if v[ab] > 0 { self.ab_start.entry(ab as u8).or_insert(jetzt); }
                        for n in if ereignis { v0[ab]..v[ab] } else { 0..0 } {
                            let k = (side, x.pid, *art, ab as u8, n);
                            self.gesehen.entry(k).or_insert(jetzt);
                            if let Some(m) = uhr { self.gesehen_uhr.entry(k).or_insert(m); }
                        }
                    }
                }
                if let Some(a) = alt { if x.platz >= STARTELF && x.im_spiel() && x0.map(|y| !y.im_spiel()).unwrap_or(true) { self.eingewechselt(side, x, a, neu); } }
            }
        }
    }
    /// out = the only player of the side whose run value (kind 173) stood still since the last beat, else unknown.
    fn eingewechselt(&mut self, side: u8, x: &Spieler, alt: &Stand, neu: &Stand) {
        let vorher: HashMap<u32, u32> = alt.s[side as usize].iter().map(|y| (y.pid, y.sum(LAUF))).collect();
        let weg: HashSet<u32> = self.wechsel.iter().filter(|w| w.0 == side).filter_map(|w| w.1).chain(neu.s[side as usize].iter().filter(|y| y.sum(CARD_R) > 0).map(|y| y.pid)).collect();
        let steht: Vec<u32> = neu.s[side as usize].iter().filter(|y| y.im_spiel() && y.pid != x.pid && !weg.contains(&y.pid) && vorher.get(&y.pid) == Some(&y.sum(LAUF))).map(|y| y.pid).collect();
        let ab = x.w.iter().filter_map(|(_, v)| v.iter().position(|y| *y > 0)).min().unwrap_or(0) as u8;
        self.wechsel.push((side, if steht.len() == 1 { Some(steht[0]) } else { None }, x.pid, ab));
    }
    /// FL27's clock where it was read, else the time since the section began.
    fn anteile(&self) -> HashMap<Key, f64> {
        let mut a = self.anteile_zeit();
        a.extend(self.gesehen_uhr.iter().map(|(k, m)| (*k, anteil_uhr(k.3, *m))));
        a
    }
    fn anteile_zeit(&self) -> HashMap<Key, f64> {
        if self.start.is_none() { return HashMap::new(); }
        let mut anf: Vec<(u8, f64)> = self.ab_start.iter().map(|(a, t)| (*a, *t)).collect();
        anf.sort_by(|a, b| a.0.cmp(&b.0));
        let mut l: Vec<f64> = anf.windows(2).filter(|w| w[1].0 == w[0].0 + 1 && w[1].1 > w[0].1).map(|w| w[1].1 - w[0].1).collect();
        if l.is_empty() { return HashMap::new(); }
        l.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let dauer = l[l.len() / 2];
        self.gesehen.iter().filter_map(|(k, t)| self.ab_start.get(&k.3).map(|s| (*k, ((t - s) / dauer).clamp(0.0, 0.99)))).collect()
    }
    /// The match read so far as finished (no match read yet: nothing).
    pub fn jetzt_fertig(&mut self, jetzt: f64) -> Option<SpielDoc> { self.st.is_some().then(|| self.abschluss(jetzt)) }
    fn abschluss(&mut self, jetzt: f64) -> SpielDoc {
        let st = self.st.clone().unwrap();
        let home = (self.team_fn)(&st.s[0].iter().map(|x| x.pid).collect::<Vec<_>>());
        let away = (self.team_fn)(&st.s[1].iter().map(|x| x.pid).collect::<Vec<_>>());
        let id = format!("{}-{home}-{away}", (self.start.unwrap_or(jetzt) as u64));
        // not followed from the kick-off and no sub seen (joined late, or read only after the match): subs from the sections
        let w = (self.start.is_some() || !self.wechsel.is_empty()).then(|| self.wechsel.clone());
        let mut d = doc(&st, id, home, away, &self.anteile(), w.as_ref());
        d.noten = self.extra.noten.iter().filter_map(|&(side, platz, n)| st.s[side as usize].iter().find(|x| x.platz == platz).map(|x| (x.pid, n))).collect();
        d.besitz = self.extra.anteil(0, BESITZ_MINUTEN);
        d.extra = self.extra.clone();
        d
    }
}

// ---------------------------------------------------------------- helper process (read-only, cap_sys_ptrace)
/// Talks to the small helper binary (calciom-speicher, `setcap cap_sys_ptrace+ep`) over JSON lines: it can only
/// search blocks, read bytes and ask for one substitution (`wechsel`), nothing else is written. CalcioM itself stays unprivileged.
pub struct DienstMem { pid: u32, child: std::process::Child, inp: std::process::ChildStdin, out: BufReader<std::process::ChildStdout> }
/// The local clock as HH:MM (no time-zone crate: the system's own command).
pub fn uhrzeit() -> String {
    #[cfg(windows)]
    let o = still(std::process::Command::new("cmd").args(["/C", "time", "/t"])).output();
    #[cfg(not(windows))]
    let o = std::process::Command::new("date").arg("+%H:%M").output();
    o.ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}
pub fn helfer_pfad() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("calciom-speicher"))).unwrap_or_else(|| PathBuf::from("calciom-speicher")) }
impl DienstMem {
    pub fn start(pid: u32) -> Result<DienstMem, String> {
        let p = helfer_pfad();
        if !p.exists() { return Err(crate::tf!("fl.helfer_fehlt", p.display())); }
        let mut child = still(&mut std::process::Command::new(&p)).env("CALCIOM_SPRACHE", crate::inhalt::sprache().code()).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null())
            .spawn().map_err(|e| crate::tf!("fl.kein_start", "calciom-speicher", e))?;
        let inp = child.stdin.take().unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let mut d = DienstMem { pid, child, inp, out };
        let r = d.frage(serde_json::json!({"op": "offen", "pid": pid}))?;
        if r["ok"] != true { return Err(r["fehler"].as_str().unwrap_or(crate::inhalt::t("ui.speicher.leserecht_fehlt")).to_string()); }
        Ok(d)
    }
    fn frage(&mut self, q: serde_json::Value) -> Result<serde_json::Value, String> {
        writeln!(self.inp, "{q}").map_err(|e| e.to_string())?;
        let mut line = String::new();
        self.out.read_line(&mut line).map_err(|e| e.to_string())?;
        serde_json::from_str(&line).map_err(|e| e.to_string())
    }
}
impl Drop for DienstMem { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }
impl Mem for DienstMem {
    fn regions(&mut self) -> Vec<(u64, u64)> { vec![] }
    fn read(&mut self, adr: u64, n: usize) -> Option<Vec<u8>> {
        let r = self.frage(serde_json::json!({"op": "lesen", "pid": self.pid, "adresse": adr, "laenge": n})).ok()?;
        let h = r["daten"].as_str()?;
        (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).ok()).collect()
    }
    fn alive(&mut self) -> bool { noch_fl27(self.pid) }
    fn bloecke(&mut self) -> Option<Vec<u64>> {
        let r = self.frage(serde_json::json!({"op": "bloecke", "pid": self.pid})).ok()?;
        r["bloecke"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64()).collect())
    }
    fn wechsel_dienst(&mut self, side: usize, rein: u32, raus: u32) -> Option<Result<(), String>> {
        Some(self.frage(serde_json::json!({"op": "wechsel", "pid": self.pid, "seite": side, "rein": rein, "raus": raus}))
            .and_then(|r| if r["ok"] == true { Ok(()) } else { Err(r["fehler"].as_str().unwrap_or_default().to_string()) }))
    }
    fn taktik_dienst(&mut self, side: usize, kader: &[u32], werte: &[(usize, u32, u32)], wechsel: Option<(u32, u32)>) -> Option<Result<(), String>> {
        Some(self.frage(serde_json::json!({"op": "taktik", "pid": self.pid, "seite": side, "kader": kader, "werte": werte, "wechsel": wechsel}))
            .and_then(|r| if r["ok"] == true { Ok(()) } else { Err(r["fehler"].as_str().unwrap_or_default().to_string()) }))
    }
}
/// The FL27 process Windows refused to be written to (0: none). It is not asked again; a newly started FL27 is.
static VERWEIGERT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// That refusal has not been shown yet.
static VERWEIGERT_NEU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn schreiben_verweigert() -> bool { VERWEIGERT.load(std::sync::atomic::Ordering::Relaxed) != 0 }
/// True once after each refusal, for the hint in the interface.
pub fn verweigert_melden() -> bool { VERWEIGERT_NEU.swap(false, std::sync::atomic::Ordering::Relaxed) }
/// Opens process `pid` for writing for one moment; when Windows refuses (error 5: FL27 runs as administrator, or a
/// security program blocks it) this is noted once and the process left alone from then on.
#[cfg(windows)]
fn schreibgriff(pid: u32) -> Result<win::Schreibgriff, String> {
    use std::sync::atomic::Ordering::Relaxed;
    let zu = || crate::inhalt::t("ui.fl27.zugriff_windows").to_string();
    if VERWEIGERT.load(Relaxed) == pid { return Err(zu()); }
    match win::Schreibgriff::oeffnen(pid) {
        Ok(g) => { VERWEIGERT.store(0, Relaxed); Ok(g) }
        Err(5) => {
            VERWEIGERT.store(pid, Relaxed);
            VERWEIGERT_NEU.store(true, Relaxed);
            log("Windows verweigert den Schreibzugriff auf FL27 (Fehler 5)"); // roh
            Err(zu())
        }
        Err(e) => { log(&format!("FL27 lässt sich nicht zum Schreiben öffnen (Windows-Fehler {e})")); Err(crate::inhalt::t("ui.lw.nicht_schreibbar").into()) } // roh
    }
}
/// Windows reads FL27's memory directly through the Coaching Zone (OpenProcess/ReadProcessMemory), with a right to read
/// only. That handle stays open, so the process number cannot pass to another program while something is written.
#[cfg(windows)]
pub struct WinMem(cz::process::GameProcess);
#[cfg(windows)]
impl Mem for WinMem {
    fn regions(&mut self) -> Vec<(u64, u64)> { cz::process::Memory::regions(&self.0).into_iter().map(|r| (r.start, r.start + r.len)).collect() }
    fn read(&mut self, adr: u64, n: usize) -> Option<Vec<u8>> { cz::process::Memory::read(&self.0, adr, n) }
    fn alive(&mut self) -> bool { cz::process::is_alive(&self.0) }
    fn schreibrecht(&mut self) -> Result<(), String> { schreibgriff(self.0.pid).map(|_| ()) }
    fn schreiben(&mut self, adr: u64, b: &[u8]) -> bool { schreibgriff(self.0.pid).is_ok_and(|g| g.schreiben(adr, b).is_ok()) }
}
#[cfg(windows)]
pub fn freischalten_hinweis() -> String { crate::inhalt::t("fl.recht_windows").into() }
#[cfg(windows)]
pub fn finder() -> Result<Option<Box<dyn Mem>>, String> {
    if testmodus() { return Ok(None); }
    match cz::process::GameProcess::find() { Ok(Some(g)) => Ok(Some(Box::new(WinMem(g)))), Ok(None) => Ok(None),
        Err(e) => Err(if fl27_pid().is_some() { crate::inhalt::t("ui.fl27.zugriff_windows").into() } else { e.to_string() }) }
}
/// What the person runs once so the helper may read FL27's memory.
#[cfg(unix)]
pub fn freischalten_hinweis() -> String { crate::tf!("fl.recht_linux", format!("sudo setcap cap_sys_ptrace+ep \"{}\"", helfer_pfad().display())) }
/// The real finder: the game's process, read directly if allowed, else through the helper; without rights a clear message.
#[cfg(unix)]
pub fn finder() -> Result<Option<Box<dyn Mem>>, String> {
    let Some(pid) = fl27_pid() else { return Ok(None) };
    if let Ok(mut m) = ProcMem::open(pid) {
        if let Some(&(lo, _)) = m.regions().first() { if m.read(lo, 4).is_some() { return Ok(Some(Box::new(m))); } }
    }
    DienstMem::start(pid).map(|d| Some(Box::new(d) as Box<dyn Mem>))
        .map_err(|e| format!("{}: {e}. {}", crate::inhalt::t("fl.speicher_zu"), freischalten_hinweis()))
}

/// Runs a Mitlauf in its own thread (beat 2 s) and reports to the interface.
/// Abgebrochen: the match was not read to its end (FL27 closed, the match gone, or confirmed early by hand: true); the
/// figures so far, for the person to count or discard. Modul: the final score as CalcioM's module inside FL27 wrote it, when
/// the figures could not be read or say something else.
pub enum Meldung { Status(String), Live(u32, u32), Ansicht(Box<cz::live::MatchView>, Box<Extra>), Fertig(Box<SpielDoc>), Abgebrochen(Box<SpielDoc>, bool), Modul(u32, u32), Wechsel(Result<(), String>) }
/// What a match that ended for the reader means. An unknown result is never booked as the 0:0 (or 1:0) last read: without
/// a ball played there is nothing (None), before the last quarter of an hour the person decides. `weg`: FL27 was closed,
/// `hand`: confirmed by hand, `neu`: the next match is being read already (a restart in FL27: that one is ours),
/// `modul`: what the module inside FL27 says; when its final score differs or its clock still runs, nothing books itself.
fn ende_melden(d: SpielDoc, weg: bool, hand: bool, neu: bool, modul: &Modulstand) -> Option<Meldung> {
    log(&format!("FL27 mitlesen: Ende bei {}:{}, gespielt {}, bis zur letzten Viertelstunde {}, FL27 zu {weg}, von Hand {hand}, neues Spiel {neu}, Modul {:?}, läuft noch {}", d.hg, d.ag, d.gespielt(), d.zu_ende(), modul.ende, modul.laeuft)); // roh
    if !d.gespielt() { return None; }
    let anders = modul.ende.is_some_and(|m| m != (d.hg, d.ag));
    if d.zu_ende() && !weg && !anders && !modul.laeuft { return Some(Meldung::Fertig(Box::new(d))); }
    if neu && !anders && !weg && !hand { log(&format!("Spiel in FL27 neu begonnen, Stand {}:{} zählt nicht", d.hg, d.ag)); return None; } // roh
    Some(Meldung::Abgebrochen(Box::new(d), hand))
}
/// The final score from flw/pesm_status.txt: the direct-start module writes FL27's own score there every second, so it is
/// known even when Windows refuses CalcioM the memory (FL27 started as administrator). Only of a match seen before minute
/// 90 since the start; after extra time or a shoot-out nothing. Over is period 3 with the clock back at 90:00: in added
/// time the period went 3 at 91:25, 2 at 91:49, 3 at 92:55 while the match ran on (log of 26.12.). Back at the side
/// selection the module writes nothing, so the final score stays in the file until the next kick-off (27.12., 18 minutes).
/// `uhr`: the full minutes on its clock while it runs (the file is not older than 10 s); the clock goes back to 90:00 at the
/// whistle, the last minute stays.
/// `pause`: the first half is over. FL27 puts the clock back to exactly 45:00 with period 2 at the whistle (every match in the
/// sider.log); period 2 alone is no proof, in added time the period comes and goes.
struct Modulstand { ab: std::time::SystemTime, lief: bool, laeuft: bool, ende: Option<(u32, u32)>, ueber_90: bool, uhr: Option<u32>, pause: bool }
impl Modulstand {
    fn neu(ab: std::time::SystemTime) -> Modulstand { Modulstand { ab, lief: false, laeuft: false, ende: None, ueber_90: false, uhr: None, pause: false } }
    /// Only while FL27 plays our match: the module turns the line in direktmatch.txt into "# benutzt: <home> <away>" when it
    /// takes the teams. Until then an open FL27 may still be in the match before (quick start).
    fn lesen_unser(&mut self, flw: &Path, teams: Option<(u32, u32)>) {
        let zeile = std::fs::read_to_string(flw.join("direktmatch.txt")).unwrap_or_default(); // roh
        if teams.is_some_and(|(h, a)| zeile.trim_end() == format!("# benutzt: {h} {a}")) { self.lesen(&flw.join("pesm_status.txt")); } else { self.uhr = None; } // roh
    }
    fn lesen(&mut self, p: &Path) {
        let zeit = std::fs::metadata(p).and_then(|m| m.modified()).ok();
        if !zeit.and_then(|t| t.elapsed().ok()).is_some_and(|a| a.as_secs() < 10) { self.uhr = None; }
        if !zeit.is_some_and(|t| t > self.ab) { return; }
        let t = std::fs::read_to_string(p).unwrap_or_default();
        let w = |k: &str| t.lines().find_map(|z| z.strip_prefix(k)?.strip_prefix('=')?.trim().parse::<u32>().ok());
        let (Some(per), Some(min), Some(sek), Some(h), Some(a)) = (w("periode"), w("minute"), w("sekunde"), w("heim_tore"), w("gast_tore")) else { return }; // half written // roh
        self.lief |= matches!(per, 1 | 2);
        let aus = (per, min, sek) == (3, 90, 0);
        self.laeuft = matches!(per, 1..=3) && !aus;
        // extra time: the clock is not known there, the last minute of the second half would stand still for 30 minutes
        if self.laeuft { self.uhr = Some(min); } else if per > 3 { self.uhr = None; }
        self.pause = min >= 45 && (self.pause || (per, min, sek) == (2, 45, 0));
        self.ende = (self.lief && aus).then_some((h, a));
        self.ueber_90 = self.lief && per > 3;
    }
}
/// `live`: follows the match every 2 s; false (Einstellungen › Features › live_mitlesen off, for Macs with CrossOver):
/// FL27's memory is not read during the match, only once on "Ergebnis aus FL27 holen". `teams`: FL27's ids, home and away.
pub struct Beobachter { pub rx: std::sync::mpsc::Receiver<Meldung>, pub live: bool, stop: std::sync::Arc<std::sync::atomic::AtomicBool>, abschluss: std::sync::Arc<std::sync::atomic::AtomicBool>, wunsch: std::sync::Arc<std::sync::Mutex<Option<(usize, u32, u32)>>> }
impl Beobachter {
    /// A substitution for FL27 (side, slot coming on, slot going off); the answer comes as `Meldung::Wechsel`.
    pub fn wechseln(&self, side: usize, rein: u32, raus: u32) { if let Ok(mut w) = self.wunsch.lock() { *w = Some((side, rein, raus)); } }
    /// "Confirm result" (Fabian 24.11.: the final whistle is not always seen): the match as it stands is finished now.
    pub fn jetzt_abschliessen(&self) { self.abschluss.store(true, std::sync::atomic::Ordering::Relaxed); }
}
impl Drop for Beobachter { fn drop(&mut self) { self.stop.store(true, std::sync::atomic::Ordering::Relaxed); } }
pub fn beobachten(team_fn: Box<dyn Fn(&[u32]) -> u32 + Send>, war_offen: bool, live: bool, teams: Option<(u32, u32)>) -> Beobachter {
    let (tx, rx) = std::sync::mpsc::channel();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let s2 = stop.clone();
    let abschluss = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let a2 = abschluss.clone();
    let wunsch = std::sync::Arc::new(std::sync::Mutex::new(None));
    let w2 = wunsch.clone();
    std::thread::spawn(move || {
        let mut ml = Mitlauf::new(Box::new(finder), team_fn);
        ml.war_offen = war_offen;
        let t0 = std::time::Instant::now();
        let flw = sider().join("flw"); // roh
        if !live { return nach_dem_spiel(ml, &tx, &s2, &a2, t0, &flw, teams); }
        let mut last = String::new();
        let mut modul = Modulstand::neu(std::time::SystemTime::now());
        let mut gemeldet = None;
        while !s2.load(std::sync::atomic::Ordering::Relaxed) {
            modul.lesen_unser(&flw, teams);
            (ml.uhr, ml.pause_uhr) = (modul.uhr, modul.pause);
            let mut doc = ml.takt(t0.elapsed().as_secs_f64());
            let weg = std::mem::take(&mut ml.abgebrochen);
            // confirmed by hand: the figures so far are the result (once; the page drops the reader after booking)
            let mut weg = weg;
            let (mut hand, mut nichts) = (false, false);
            if doc.is_none() && a2.swap(false, std::sync::atomic::Ordering::Relaxed) {
                doc = ml.jetzt_fertig(t0.elapsed().as_secs_f64());
                (weg, hand) = (false, true);
                nichts = !doc.as_ref().is_some_and(SpielDoc::gespielt);
            }
            let status = if let Some(e) = &ml.fehler { e.clone() } else if ml.m.is_none() { crate::inhalt::t("fl.nicht").into() } else if ml.basis.is_none() { crate::inhalt::t("fl.wartet").into() } else { crate::inhalt::t("fl.liest").into() };
            if status != last { log(&format!("FL27 mitlesen: {status}")); let _ = tx.send(Meldung::Status(status.clone())); last = status; } // roh
            if nichts { let _ = tx.send(Meldung::Status(crate::inhalt::t("ui.pages.nicht_live_nichts").into())); }
            if let Some((h, a)) = ml.live() { let _ = tx.send(Meldung::Live(h, a)); }
            if let Some(a) = ml.ansicht() { let _ = tx.send(Meldung::Ansicht(Box::new(a), Box::new(ml.extra.clone()))); }
            if let Some((s, i, o)) = w2.lock().ok().and_then(|mut w| w.take()) {
                let _ = tx.send(Meldung::Wechsel(ml.m.as_mut().map_or(Err(crate::inhalt::t("ui.lw.keine_aufstellung").into()), |m| wechsel(m.as_mut(), s, i, o))));
            }
            modul.lesen_unser(&flw, teams);
            let m = doc.and_then(|d| ende_melden(d, weg, hand, ml.st.is_some(), &modul));
            if modul.ende != gemeldet && (matches!(m, Some(Meldung::Abgebrochen(..))) || ml.st.is_none() && m.is_none()) {
                gemeldet = modul.ende;
                if let Some((h, a)) = gemeldet { log(&format!("FL27 mitlesen: Endstand vom Modul {h}:{a}")); let _ = tx.send(Meldung::Modul(h, a)); } // roh
            }
            if let Some(m) = m { if tx.send(m).is_err() { break; } }
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    });
    Beobachter { rx, live, stop, abschluss, wunsch }
}
/// Reading without following the match: before the kick-off at most one search (FL27 already open: the figures of the
/// match before are noted, they are not ours), then only the module's small file until the person asks for the result after
/// the match. FL27 may have dropped the figures by then (evoweb 27.12.): the module's final score goes into the entry by hand.
fn nach_dem_spiel(mut ml: Mitlauf, tx: &std::sync::mpsc::Sender<Meldung>, stop: &std::sync::atomic::AtomicBool, abschluss: &std::sync::atomic::AtomicBool, t0: std::time::Instant, flw: &Path, teams: Option<(u32, u32)>) {
    use std::sync::atomic::Ordering::Relaxed;
    let _ = tx.send(Meldung::Status(crate::inhalt::t("ui.pages.nicht_live").into()));
    let mut modul = Modulstand::neu(std::time::SystemTime::now());
    if ml.war_offen { let _ = ml.takt(0.0); ml.st = None; ml.kenn = None; ml.basis = None; } // only the noted figures stay
    for i in 0u64.. {
        if stop.load(Relaxed) { return; }
        let klick = abschluss.swap(false, Relaxed);
        if klick || i % 8 == 0 { modul.lesen_unser(flw, teams); } // every 2 s
        if klick {
            let t = t0.elapsed().as_secs_f64();
            (ml.suche_ab, ml.basis, ml.st, ml.kenn) = (0.0, None, None, None); // every click reads anew
            let _ = ml.takt(t);
            let m = ml.jetzt_fertig(t).and_then(|d| ende_melden(d, false, true, false, &modul));
            if let (Some((h, a)), None | Some(Meldung::Abgebrochen(..))) = (modul.ende, &m) {
                log(&format!("FL27 nach dem Spiel: Endstand vom Modul {h}:{a}")); // roh
                let _ = tx.send(Meldung::Modul(h, a));
            } else if m.is_none() {
                let text = if modul.ueber_90 { "ui.pages.nicht_live_ueber_90" } else if ml.m.is_none() { "ui.pages.nicht_live_kein_fl27" } else { "ui.pages.nicht_live_nichts" };
                let _ = tx.send(Meldung::Status(ml.fehler.clone().unwrap_or_else(|| crate::inhalt::t(text).into())));
            }
            if let Some(m) = m { if tx.send(m).is_err() { return; } }
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

// ---------------------------------------------------------------- tests without the game (§7.1)
#[cfg(test)]
mod t {
    /// The other process of `windows_schreibt_in_einen_anderen_prozess` (this test program again), alone it does nothing:
    /// says where its bytes are, then for each line on stdin what they are now. "zu": it lets nobody write to it.
    #[cfg(windows)]
    #[test]
    fn windows_gegenstelle() {
        use std::io::BufRead;
        let Ok(art) = std::env::var("CALCIOM_TEST_GEGENSTELLE") else { return };
        #[link(name = "advapi32")]
        extern "system" {
            fn ConvertStringSecurityDescriptorToSecurityDescriptorA(s: *const u8, rev: u32, sd: *mut *mut std::ffi::c_void, n: *mut u32) -> i32;
            fn SetKernelObjectSecurity(h: isize, was: u32, sd: *mut std::ffi::c_void) -> i32;
        }
        if art == "zu" {
            let mut sd = std::ptr::null_mut();
            // everybody: writing (0x28) denied, the rest allowed; -1 is this process, 4 the access list
            unsafe { assert!(ConvertStringSecurityDescriptorToSecurityDescriptorA(b"D:(D;;0x28;;;WD)(A;;0x1fffff;;;WD)\0".as_ptr(), 1, &mut sd, std::ptr::null_mut()) != 0 && SetKernelObjectSecurity(-1, 4, sd) != 0); }
        }
        let b: &'static mut [u8; 8] = Box::leak(Box::new([1, 2, 3, 4, 5, 6, 7, 8]));
        println!("\n@{}", b.as_ptr() as usize);
        for z in std::io::stdin().lock().lines() { if z.is_err() { return; } println!("\n@{:?}", unsafe { std::ptr::read_volatile(b) }); }
    }
    /// Writing under Windows, into a process of our own: exactly these bytes, an address that is not there fails, and one
    /// that refuses is asked once only and shown once.
    #[cfg(windows)]
    #[test]
    fn windows_schreibt_in_einen_anderen_prozess() {
        use super::*;
        struct Gegen(std::process::Child, BufReader<std::process::ChildStdout>);
        impl Drop for Gegen { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }
        impl Gegen {
            fn start(art: &str) -> (Gegen, u64) {
                let mut c = std::process::Command::new(std::env::current_exe().unwrap()).args(["windows_gegenstelle", "--nocapture"]).env("CALCIOM_TEST_GEGENSTELLE", art)
                    .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
                let o = BufReader::new(c.stdout.take().unwrap());
                let mut g = Gegen(c, o);
                let adr = g.zeile().parse().unwrap();
                (g, adr)
            }
            fn zeile(&mut self) -> String {
                loop { let mut z = String::new(); assert!(self.1.read_line(&mut z).unwrap() > 0, "the other process ended"); if let Some(x) = z.trim().strip_prefix('@') { return x.into(); } }
            }
            fn stand(&mut self) -> String { writeln!(self.0.stdin.as_mut().unwrap()).unwrap(); self.zeile() }
        }
        let (mut g, adr) = Gegen::start("offen");
        let pid = g.0.id();
        schreibgriff(pid).unwrap().schreiben(adr + 2, &[70, 80]).unwrap();
        assert_eq!(g.stand(), "[1, 2, 70, 80, 5, 6, 7, 8]");
        assert!(schreibgriff(pid).unwrap().schreiben(0x10, &[1]).is_err(), "not an address of that process");
        assert!(!schreiben_verweigert() && !verweigert_melden());
        let (mut zu, adr) = Gegen::start("zu");
        let pid = zu.0.id();
        assert_eq!(win::Schreibgriff::oeffnen(pid).err(), Some(5));
        for _ in 0..2 { assert_eq!(schreibgriff(pid).err().as_deref(), Some(crate::inhalt::t("ui.fl27.zugriff_windows"))); }
        assert!(schreiben_verweigert() && verweigert_melden() && !verweigert_melden(), "shown once");
        assert_eq!(zu.stand(), "[1, 2, 3, 4, 5, 6, 7, 8]", "{adr:#x}");
        // another FL27 is asked again
        assert!(schreibgriff(g.0.id()).is_ok() && !schreiben_verweigert());
    }
    /// FL27 logs: a run is kept once, a crash shows as not clean, only the newest 5 runs stay (with their ReShade.log).
    #[test]
    fn protokolle_rotieren() {
        use super::*;
        let d = std::env::temp_dir().join(format!("calciom-protokolle-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (log, rs, ziel) = (d.join("sider.log"), d.join("ReShade.log"), d.join("fl27-protokolle"));
        assert_eq!(protokolle_sichern_in(&log, &rs, &ziel), Ok(None), "no sider.log: nothing");
        std::fs::write(&rs, "reshade").unwrap();
        let lauf = |t: u64, text: &str| {
            std::fs::write(&log, text).unwrap();
            std::fs::File::options().write(true).open(&log).unwrap().set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(t)).unwrap();
            protokolle_sichern_in(&log, &rs, &ziel)
        };
        assert_eq!(lauf(1_700_000_000, "ok\nUnmapping from PES.\n"), Ok(Some(true)));
        assert!(ziel.join("sider-20231114_221320.log").is_file() && ziel.join("reshade-20231114_221320.log").is_file());
        assert_eq!(lauf(1_700_000_000, "x"), Ok(None), "same run is not kept twice");
        assert_eq!(lauf(1_699_000_000, "x"), Ok(None), "older than the newest copy");
        for i in 1..=6 { assert_eq!(lauf(1_700_000_000 + i * 60, "crash"), Ok(Some(false))); }
        let mut n: Vec<String> = std::fs::read_dir(&ziel).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        n.sort();
        assert_eq!(n.len(), 10, "{n:?}");
        assert_eq!(n[0], "reshade-20231114_221520.log");
        assert_eq!(n[9], "sider-20231114_221920.log");
        let _ = std::fs::remove_dir_all(&d);
    }
    /// Rename CalcioM → CalcioM: old career folders still count as ours, the old direct start goes, the data folder moves.
    #[test]
    fn alte_namen_werden_uebernommen() {
        assert!(eigener_cpk(concat!("PE", "SMChelseaFC01")) && eigener_cpk("CalcioMChelseaFC01") && !eigener_cpk("_FL26Megapack"));
        assert!(von_uns(concat!("-- PES", " M: Stadion")) && von_uns("-- CalcioM: Stadion") && !von_uns("-- GigaPack"));
        let s = std::env::temp_dir().join(format!("calciom-umzug-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&s);
        let (root, modul) = (concat!("PE", "SM_DirectMatch"), concat!("pesm", "_direktmatch.lua"));
        std::fs::create_dir_all(s.join("livecpk").join(root).join("common")).unwrap();
        std::fs::create_dir_all(s.join("modules")).unwrap();
        std::fs::write(s.join("modules").join(modul), "x").unwrap();
        let ini = format!("[sider]\r\n\tcpk.root = \".\\livecpk\\{root}\"\r\n\tcpk.root = \".\\livecpk\\_FL26Megapack\"\r\n\tlua.module = \"{modul}\"\r\n\t;lua.module = \"{modul}\"\r\n\tlua.module = \"a.lua\"\r\n");
        std::fs::write(s.join("sider.ini"), &ini).unwrap();
        alte_namen_weg(&s).unwrap();
        let neu = std::fs::read_to_string(s.join("sider.ini")).unwrap();
        assert_eq!(neu, ini.replace(&format!("\tcpk.root = \".\\livecpk\\{root}"), &format!("\t;cpk.root = \".\\livecpk\\{root}")).replacen(&format!("\tlua.module = \"{modul}"), &format!("\t;lua.module = \"{modul}"), 1));
        assert!(!s.join("livecpk").join(root).exists() && !s.join("modules").join(modul).exists());
        alte_namen_weg(&s).unwrap();
        assert_eq!(std::fs::read_to_string(s.join("sider.ini")).unwrap(), neu, "a second run changes nothing");
        // data folder: moved, old name left as a link, an existing new folder is never overwritten
        let (alt, ziel) = (s.join("alt"), s.join("neu"));
        std::fs::create_dir_all(alt.join("karrieren")).unwrap();
        umziehen(&alt, &ziel);
        assert!(ziel.join("karrieren").is_dir());
        #[cfg(unix)] assert!(alt.is_symlink() && alt.join("karrieren").is_dir());
        std::fs::create_dir_all(s.join("alt2")).unwrap();
        umziehen(&s.join("alt2"), &ziel);
        assert!(s.join("alt2").is_dir() && !s.join("alt2").is_symlink());
        // a move that failed (Windows: a file still open): the old folder is read where it is, until the new one exists
        let (n3, a3) = (s.join("neu3"), s.join("alt3"));
        std::fs::create_dir_all(&a3).unwrap();
        assert_eq!(neu_oder_alt(n3.clone(), a3.clone()), a3);
        std::fs::create_dir_all(&n3).unwrap();
        assert_eq!(neu_oder_alt(n3.clone(), a3), n3);
        let _ = std::fs::remove_dir_all(&s);
    }
    /// Fabian 30.11.: old, missing or unlisted modules never start a match.
    #[test]
    fn eigene_module_vor_dem_start() {
        let d = std::env::temp_dir().join(format!("calciom-module-{}", std::process::id()));
        let (s, a) = (d.join("SiderAddons"), d.join("assets"));
        for (o, n) in [("livepatch", "pesm-livepatch.lua"), ("direktmatch", "calciom_direktmatch.lua")] {
            for x in [a.join(o), s.join("modules")] { std::fs::create_dir_all(&x).unwrap(); std::fs::write(x.join(n), n).unwrap(); }
        }
        let ini = |t: &str| std::fs::write(s.join("sider.ini"), t).unwrap();
        ini("lua.module = \"pesm-livepatch.lua\"\r\n\tlua.module = \"calciom_direktmatch.lua\"\r\n");
        assert_eq!(eigene_module_aktuell(&s, &a, true), Ok(()));
        ini("lua.module = \"pesm-livepatch.lua\"\n;lua.module = \"calciom_direktmatch.lua\"\n");
        assert!(eigene_module_aktuell(&s, &a, true).is_err(), "commented out");
        assert!(eigene_module_aktuell(&s, &a, false).is_ok(), "not needed without the direct start");
        std::fs::write(s.join("modules/pesm-livepatch.lua"), "old").unwrap();
        assert!(eigene_module_aktuell(&s, &a, false).is_err(), "old version");
        std::fs::remove_file(a.join("livepatch/pesm-livepatch.lua")).unwrap();
        assert!(eigene_module_aktuell(&s, &a, false).is_err(), "no template to compare with");
        let _ = std::fs::remove_dir_all(&d);
    }
    /// Fabian 30.11.: a world that lacks database files takes them from the game's CPKs; a broken file stays an error.
    #[test]
    fn fehlende_datenbank_aus_den_cpk() {
        let echt = spielordner();
        if !echt.join("download").is_dir() { return; }
        let g = std::env::temp_dir().join(format!("calciom-cpk-fallback-{}", std::process::id()));
        let db = g.join("SiderAddons/livecpk/Welt/common/etc/pesdb");
        std::fs::create_dir_all(&db).unwrap();
        for o in ["Data", "download"] { #[cfg(unix)] std::os::unix::fs::symlink(echt.join(o), g.join(o)).unwrap(); }
        for f in PESDB_DATEIEN { assert!(pesdb_roh(&db, f).is_ok_and(|b| b.len() > 100), "{f}"); }
        assert!(pesdb_roh(&g.join("anderswo"), "Nix.bin").is_err());
        std::fs::write(db.join("Team.bin"), b"kaputt").unwrap();
        assert_eq!(pesdb_roh(&db, "Team.bin").unwrap(), b"kaputt", "the world's own file wins");
        let k = g.join("karriere");
        std::fs::create_dir_all(k.join("pesdb")).unwrap();
        std::fs::write(k.join("pesdb/Coach.bin"), b"eigen").unwrap();
        assert_eq!(pesdb_ergaenzen(&k, &g).unwrap().len(), 8);
        assert_eq!(std::fs::read(k.join("pesdb/Coach.bin")).unwrap(), b"eigen");
        assert!(pesdb_ergaenzen(&k, &g).unwrap().is_empty());
        // the opponent's plan goes back to the world's own also when the world (its backup) never had a Tactics.bin
        let (kopf, mut t) = unpack(&std::fs::read(k.join("pesdb/Tactics.bin")).unwrap()).unwrap();
        let (team, alt) = (le32(&t, 4), le32(&t, 8));
        t[8] ^= 1;
        std::fs::write(k.join("pesdb/Tactics.bin"), pack(kopf, &t)).unwrap();
        assert!(plan_zurueck(&k.join("pesdb"), &k.join("original"), team).unwrap());
        assert_eq!(le32(&unpack(&std::fs::read(k.join("pesdb/Tactics.bin")).unwrap()).unwrap().1, 8), alt);
        let _ = std::fs::remove_dir_all(&g);
    }
    #[test]
    fn steam_verknuepfung_lesen() {
        // a binary shortcuts.vdf like Steam's: Crimson Desert, then FL27 through Lutris
        let mut d = b"\x00shortcuts\x00".to_vec();
        for (n, (id, name, ziel)) in [(7u32, "Crimson Desert", "lutris:rungame/crimson-desert"), (0xc28912ef, "Football Life 27", "lutris:rungame/sp-football-life-27")].iter().enumerate() {
            d.extend(format!("\x00{n}\x00").bytes());
            d.extend(b"\x02appid\x00"); d.extend(id.to_le_bytes());
            d.extend(format!("\x01AppName\x00{name}\x00\x01Exe\x00lutris\x00\x01LaunchOptions\x00{ziel}\x00").bytes());
            d.extend(b"\x00tags\x00\x08\x08");
        }
        d.extend(b"\x08\x08");
        let v = shortcuts_vdf(&d);
        assert_eq!(v.len(), 2, "{v:?}");
        assert_eq!(v[1], (0xc28912ef, "Football Life 27".into(), "lutris".into(), "lutris:rungame/sp-football-life-27".into()));
        assert!(!ist_fl27_verknuepfung(&v[0], None) && ist_fl27_verknuepfung(&v[1], None));
        let mut f = v[1].clone(); f.1 = "Fussball".into();
        assert!(ist_fl27_verknuepfung(&f, Some("sp-football-life-27")), "found by the Lutris game alone");
        // a number alone says nothing: 7 is another game on another computer; only the whole name counts
        f.3 = "lutris:rungameid/7".into();
        assert!(!ist_fl27_verknuepfung(&f, Some("sp-football-life-27")));
        f.3 = "lutris:rungame/sp-football-life-27-mod".into();
        assert!(!ist_fl27_verknuepfung(&f, Some("sp-football-life-27")), "a longer name is another game");
        let heroic = r#"{"games":[{"app_name":"abc","install":{"executable":"/spiele/anderes/x.exe"}},{"app_name":"k9-Z_1","install":{"executable":"/spiele/FL 2027/FL_2027.exe"}}]}"#;
        assert_eq!(heroic_id(heroic, Path::new("/spiele/FL 2027")).as_deref(), Some("k9-Z_1"));
        assert!(heroic_id(heroic, Path::new("/spiele/FL")).is_none() && heroic_id("", Path::new("/")).is_none());
        assert!(heroic_id(&heroic.replace("k9-Z_1", "a&b"), Path::new("/spiele/FL 2027")).is_none(), "nothing odd into the address");
        assert_eq!((0xc28912efu64) << 32 | 0x0200_0000, 14017756132907417600);
        if let Some(id) = steam_verknuepfung() { assert_ne!(id, 0, "this machine: {id:#x}"); }
    }
    #[test]
    fn lutris_findet_fl27() {
        let t = std::env::temp_dir().join(format!("calciom-lutris-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let spiel = t.join("var/home/x/SP Football Life 2027");
        std::fs::create_dir_all(&spiel).unwrap();
        for n in [EXE, "start.bat"] { std::fs::write(spiel.join(n), b"x").unwrap(); }
        // image-based systems: /home is a link to /var/home, Lutris wrote the one, the person picked the other
        #[cfg(unix)]
        std::os::unix::fs::symlink(t.join("var/home"), t.join("home")).unwrap();
        let home = t.join(if cfg!(windows) { "var/home/x" } else { "home/x" });
        let (alt, neu, flat) = (home.join(".config/lutris/games"), home.join(".local/share/lutris/games"), home.join(".var/app/net.lutris.Lutris/data/lutris/games"));
        let exe = home.join("SP Football Life 2027/FL_2027.exe").display().to_string().replace("Football Life", "Football\n    Life");
        let schreiben = |d: &Path, name: &str, yml: String| { std::fs::create_dir_all(d).unwrap(); std::fs::write(d.join(name), yml).unwrap(); };
        schreiben(&neu, "anderes-1.yml", "game:\n  exe: /spiele/anderes/x.exe\n  prefix: /p\n".into());
        assert_eq!(lutris_suchen(&home, &spiel), None, "another game is never taken");
        schreiben(&flat, "fl-27-1700000000.yml", format!("game:\n  exe: {exe}\n  prefix: /p\n"));
        assert_eq!(lutris_suchen(&home, &spiel), Some(("fl-27".into(), true)), "Flatpak, long path on two lines");
        schreiben(&neu, "football-life-2.yml", format!("game:\n  exe: SP Football Life 2027/start.bat\n  prefix: {}\nsystem:\n  env:\n    X: '1'\nwine:\n  version: system\n", home.display()));
        assert_eq!(lutris_suchen(&home, &spiel), Some(("football-life".into(), false)), "program relative to the prefix");
        schreiben(&alt, "fl-alt-3.yml", format!("game:\n  working_dir: {}\n", home.join("SP Football Life 2027").display()));
        assert_eq!(lutris_suchen(&home, &spiel), Some(("fl-alt".into(), false)), "older installs keep the games in .config");
        let _ = std::fs::remove_dir_all(&t);
    }
    /// The same game started in different ways, as /proc shows it: always the game itself, never what started it.
    #[cfg(unix)]
    #[test]
    fn fl27_gefunden_egal_wie_gestartet() {
        let t = std::env::temp_dir().join(format!("calciom-proc-{}", std::process::id()));
        // (pid, comm, command line, memory pages)
        let suchen = |l: &[(u32, &str, &str, u32)]| {
            let _ = std::fs::remove_dir_all(&t);
            std::fs::create_dir_all(t.join("self")).unwrap();
            for (pid, comm, cmd, mem) in l {
                let d = t.join(pid.to_string());
                std::fs::create_dir_all(&d).unwrap();
                for (n, x) in [("comm", format!("{comm}\n")), ("cmdline", cmd.to_string()), ("statm", format!("9999999 {mem} 1 1 0 1 0\n"))] { std::fs::write(d.join(n), x).unwrap(); }
            }
            fl27_suchen(&t)
        };
        let spiel = "Z:\\home\\x\\SP Football Life 2027\\FL_2027.exe\0";
        for (was, comm, cmd) in [("Wine", "FL_2027.exe", spiel), ("with an argument", "FL_2027.exe", "C:\\Games\\FL_2027.exe\0-windowed\0"), ("Unix path", "FL_2027.exe", "/spiele/FL_2027.exe\0"),
            ("lower case", "fl_2027.exe", "Z:\\fl27\\fl_2027.exe\0"), ("main thread renamed", "MainThread", spiel), ("short name", "FL_2027.exe", "C:\\GAMES\\FL_202~1.EXE\0"),
            ("Wine's loader still in front", "wine64-preloade", "/opt/wine/bin/wine64-preloader\0/opt/wine/bin/wine64\0/spiele/FL_2027.exe\0")] {
            assert_eq!(suchen(&[(50, comm, cmd, 9000)]), Some(50), "{was}");
        }
        // launchers and containers name the game too, start before it and stay after it, some with more memory at first
        let starter = [(10, "python3", "python3\0/opt/proton/proton\0waitforexitandrun\0/spiele/FL_2027.exe\0", 90000), (11, "bwrap", "bwrap\0--bind\0/\0/\0--\0wine\0/spiele/FL_2027.exe\0", 500),
            (12, "steam.exe", "c:\\windows\\system32\\steam.exe\0/spiele/FL_2027.exe\0", 3000), (13, "start.exe", "C:\\windows\\system32\\start.exe\0/exec\0/spiele/FL_2027.exe\0", 3000), (14, "sider.exe", "Z:\\spiele\\SiderAddons\\sider.exe\0", 3000)];
        assert_eq!(suchen(&starter), None, "only the launcher runs");
        assert_eq!(suchen(&[&starter[..], &[(50, "FL_2027.exe", spiel, 800)]].concat()), Some(50));
        assert_eq!(suchen(&[(50, "FL_2027.exe", "", 0)]), None, "ended, not yet cleared away");
        assert_eq!(suchen(&[(50, "FL_2027.exe", spiel, 10), (51, "FL_2027.exe", spiel, 9000)]), Some(51));
        // ending: the prefix is the game's own, other Wine games are left alone
        assert_eq!(wineprefix(b"A=1\0WINEPREFIX=/p/fl27/\0B=2\0").as_deref(), Some("/p/fl27"));
        assert_eq!(wineprefix(b"HOME=/x\0XWINEPREFIX=/y\0"), None);
        suchen(&[(60, "wineserver", "wineserver\0", 1), (61, "wineserver", "wineserver\0", 1), (62, "explorer.exe", "explorer.exe\0", 1)]);
        for (pid, p) in [(60, "/p/fl27"), (61, "/p/anderes"), (62, "/p/fl27")] { std::fs::write(t.join(format!("{pid}/environ")), format!("WINEPREFIX={p}\0")).unwrap(); }
        assert_eq!(wineserver(&t, "/p/fl27"), vec!["60".to_string()]);
        let _ = std::fs::remove_dir_all(&t);
    }
    #[test]
    fn wappen_namen_mit_varianten_und_dds() {
        assert_eq!(bild_schluessel("common/render/symbol/emblemlc/emb_0117_w_l.png.png").map(|x| (x.0, x.1)), Some((1, 117)), "doppelte Endung, Variante w_l");
        assert_eq!(bild_schluessel("common/render/symbol/emblemlc/emb_0037_l.dds").map(|x| (x.0, x.1)), Some((1, 37)), "Logo als .dds");
        assert_eq!(bild_schluessel("common/render/symbol/flag/e_002653_r_ll.dds").map(|x| (x.0, x.1)), Some((0, 2653)));
        assert_eq!(bild_schluessel("common/render/symbol/flag/e_002653.dds").map(|x| (x.0, x.1)), Some((0, 2653)), "Wappen ohne Variante");
        let (a, b) = (bild_schluessel("symbol/flag/e_000001_r_l.png").unwrap().2, bild_schluessel("symbol/flag/e_000001_zz.png").unwrap().2);
        assert!(a < b, "bekannte Varianten vor unbekannten");
    }
    /// A player number created in one career is somebody else in another: its photo stays in its career.
    #[test]
    fn keine_fotos_anderer_karrieren() {
        let t = std::env::temp_dir().join(format!("calciom-fotos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        for (o, n) in [("Welt", 1), ("PESMSunderlandAFC02", 5), ("CalcioMBayern01", 6), ("Fotos", 7)] {
            let d = t.join("livecpk").join(o).join("common/render/symbol/player");
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(format!("{n}.dds")), b"x").unwrap();
        }
        std::fs::write(t.join("sider.ini"), "cpk.root = \".\\livecpk\\CalcioMBayern01\"\n").unwrap();
        let mut ids: Vec<u32> = bilder_index(&t.join("livecpk/Welt"), &t).spieler.into_keys().collect();
        ids.sort();
        assert_eq!(ids, vec![1, 7]);
        let _ = std::fs::remove_dir_all(&t);
    }
    #[test]
    fn trainerfotos_und_namen() {
        assert_eq!(bild_schluessel("common/render/symbol/coach/coach_100751.png").map(|x| (x.0, x.1)), Some((3, 100751)));
        assert_eq!(bild_schluessel("common/render/symbol/coachml/6408.png"), None, "the other coach pictures are not portraits of the clubs' coaches");
        let mut d = vec![0u8; 300];
        for (k, (id, n)) in [(52u32, "Diego Simeone"), (7, "Pep"), (101986, "Vincent Kompany")].iter().enumerate() {
            d[k * 100..k * 100 + 4].copy_from_slice(&id.to_le_bytes());
            d[k * 100 + 8..k * 100 + 8 + n.len()].copy_from_slice(n.as_bytes());
        }
        assert_eq!(trainer_namen(&d), vec![("diego simeone".to_string(), 52), ("vincent kompany".to_string(), 101986)], "one-word names are left out");
    }
    #[test]
    fn wappen_und_logos_aus_der_welt() {
        let w = PathBuf::from("/mnt/GAMES/sp-football-life-2027/drive_c/Games/SP Football Life 2027/SiderAddons/livecpk/_FL26Megapack");
        if !echte_welt(&w) { return; }
        let b = bilder_index(&w, w.parent().unwrap().parent().unwrap());
        let e = b.verein.get(&71581).and_then(|q| q.datei()).expect("e_071581 in the world folder");
        assert!(e.starts_with(&w) && e.ends_with("e_071581_r_l.png"), "best variant first: {}", e.display());
        assert!(b.emblem.get(&130).and_then(|q| q.datei()).expect("emb_0130").ends_with("emb_0130_l.png"));
        assert!(!b.verein.contains_key(&999_999_999), "a club without a file falls back to assets/wappen or the drawn crest");
        assert!(b.verein.len() > 100 && b.emblem.len() > 10);
    }

    use super::*;
    /// Code audit 25.12.: the memory helper only takes FL27 itself, run by the same person.
    #[cfg(unix)]
    #[test]
    fn helfer_nur_fuer_fl27() {
        let ich = "Name:\tcalciom\nUid:\t1000\t1000\t1000\t1000\n";
        assert!(helfer_erlaubt(true, ich, ich));
        assert!(!helfer_erlaubt(false, ich, ich), "another program");
        for cmd in [&b"/usr/bin/keepassxc\0"[..], b"/usr/bin/keepassxc\0/x/FL_2027.exe\0", b"su\0FL_2027.exe\0", b""] { assert!(!ist_fl27(cmd, "keepassxc\n"), "the game's name as an argument is not enough"); }
        assert!(!helfer_erlaubt(true, "Uid:\t1000\t0\t0\t0\n", ich), "a program with more rights under that name");
        assert!(!helfer_erlaubt(true, "Uid:\t1001\t1001\t1001\t1001\n", ich), "another person's game");
        assert!(!helfer_erlaubt(true, "", ""));
        assert!(!helfer_darf(std::process::id()));
    }
    /// The diagnostics archive is made without the user name in it.
    #[test]
    fn diagnose_ohne_nutzernamen() {
        if std::env::var("CALCIOM_KARRIEREN").is_err() { return; }
        log(&format!("Test {}", std::env::var("USER").unwrap_or_default()));
        let p = diagnose_paket().unwrap();
        let aus = std::process::Command::new("tar").arg("xzOf").arg(&p).output().unwrap();
        let t = String::from_utf8_lossy(&aus.stdout);
        assert!(t.contains("Test <user>") && t.contains("CalcioM"), "{t}");
        assert!(t.contains("Welt passt"), "the verdict on the world is in versionen.txt: {t}"); // roh
        if let Ok(h) = std::env::var("HOME") { assert!(!t.contains(&h), "no home folder in the pack"); } // roh
        let _ = std::fs::remove_file(p);
    }
    /// Beta 23.11.: another pack's stadiums.lua (here: ours without the addition, with other comments) gets the preset
    /// at its anchors, and the result is valid Lua (luac -p, when installed).
    #[test]
    fn stadion_vorgabe_in_fremde_datei() {
        // the module files are not in the public repository
        let Ok(a) = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fl27/module/stadiums.lua")) else { return };
        let nl = "\r\n";
        let z: Vec<&str> = a.split(nl).collect();
        let von = z.iter().position(|l| l.starts_with("-- CalcioM: Stadion-Vorgabe")).unwrap();
        let bis = z.iter().position(|l| l.starts_with("local function get_new_stadium_path")).unwrap();
        let mut o: Vec<String> = z[..von].iter().chain(z[bis..].iter()).map(|s| s.to_string()).collect();
        let k = o.iter().position(|l| l.trim() == "local pesm_idx = pesm_stadion(ctx)").unwrap();
        o.drain(k..k + 6);
        o[k] = o[k].replacen("elseif manual_selection_status", "if manual_selection_status", 1);
        let k = o.iter().position(|l| l.trim() == "if tid == 65535 and pesm_stadion(ctx) then").unwrap();
        o.drain(k..k + 8);
        o.insert(k, "\t\tif tid == 65535 then".into());
        o.insert(1, "-- another pack's comment".into());
        let fremd = o.join(nl);
        assert!(!fremd.contains("pesm_stadion"));
        let neu = stadion_einsetzen(&fremd).expect("anchors found");
        assert_eq!(neu.matches("pesm_stadion(ctx)").count(), 4);
        if std::process::Command::new("luac5.1").arg("-v").output().is_ok() {
            let d = std::env::temp_dir().join(format!("calciom-stadion-{}.lua", std::process::id()));
            std::fs::write(&d, &neu).unwrap();
            let ok = std::process::Command::new("luac5.1").args(["-p"]).arg(&d).status().unwrap().success();
            let _ = std::fs::remove_file(&d);
            assert!(ok, "invalid Lua");
        }
        assert!(stadion_einsetzen("print(1)").is_none(), "no anchors: leave it");
        // an install with the addition before 29.11. gets the home stadium fallback, once
        let alt = neu.replace(&stadion_einsetzen_funk(nl), "-- CalcioM: Stadion-Vorgabe alt\r\nlocal function pesm_stadion(ctx)\r\n    return nil\r\nend\r\n\r\n");
        assert!(alt.contains("Stadion-Vorgabe alt"), "old function in place");
        let frisch = stadion_auffrischen(&alt).expect("refreshed");
        assert!(frisch.contains("CalcioM 29.11.") && !frisch.contains("Stadion-Vorgabe alt") && frisch.contains("local function get_new_stadium_path"));
        assert!(stadion_auffrischen(&frisch).is_none());
    }


    struct Fake { base: u64, data: Vec<u8>, alive: bool }
    impl Mem for Fake {
        fn regions(&mut self) -> Vec<(u64, u64)> { vec![(self.base, self.base + self.data.len() as u64)] }
        fn read(&mut self, adr: u64, n: usize) -> Option<Vec<u8>> {
            let o = adr.checked_sub(self.base)? as usize;
            (o + n <= self.data.len()).then(|| self.data[o..o + n].to_vec())
        }
        fn alive(&mut self) -> bool { self.alive }
    }
    fn put(d: &mut [u8], o: usize, v: u32) { d[o..o + 4].copy_from_slice(&v.to_le_bytes()); }
    /// A live substitution goes into FL27's queue like the game's own: found through the fixed pointer (or by searching),
    /// entry (in, out, requested), queue head on the player going off; wrong or repeated changes are refused unwritten.
    #[test]
    fn wechsel_in_die_warteschlange() {
        struct Schreib(Fake);
        impl Mem for Schreib {
            fn regions(&mut self) -> Vec<(u64, u64)> { self.0.regions() }
            fn read(&mut self, adr: u64, n: usize) -> Option<Vec<u8>> { self.0.read(adr, n) }
            fn alive(&mut self) -> bool { true }
            fn schreiben(&mut self, adr: u64, b: &[u8]) -> bool { let o = (adr - self.0.base) as usize; self.0.data[o..o + b.len()].copy_from_slice(b); true }
        }
        use cz::lineup::{AWAY, QUEUE};
        let base = AUFSTELLUNG_ZEIGER & !0xfff;
        let l = base + 0x1000 + AUFSTELLUNG_AB;
        let mut d = vec![0u8; 0x3000];
        let o = |a: u64| (a - base) as usize;
        for t in [l, l + AWAY] {
            for i in 0..40 { d[o(t) + i] = i as u8; }
            for i in 0..6 { d[o(t) + 0x28 + i] = i as u8; }
            d[o(t) + 0x2e..o(t) + 0x31].fill(0xff);
            for i in 0..11 { put(&mut d, o(t) + 0x38 + i * 4, i as u32); }
        }
        for (side, kopf) in [[0xff, 0xff, 0, 5], [0x05, 0xff, 0, 5]].iter().enumerate() {
            d[o(l + QUEUE[side]) - 4..o(l + QUEUE[side])].copy_from_slice(kopf);
            for e in 0..6 { put(&mut d, o(l + QUEUE[side]) + e * 12, 0xff); put(&mut d, o(l + QUEUE[side]) + e * 12 + 4, 0xff); }
        }
        d[o(AUFSTELLUNG_ZEIGER)..o(AUFSTELLUNG_ZEIGER) + 8].copy_from_slice(&(l - AUFSTELLUNG_AB).to_le_bytes());
        let mut m = Schreib(Fake { base, data: d, alive: true });
        let vorher = m.0.data.clone();
        assert!(wechsel(&mut m, 0, 5, 9).is_err() && wechsel(&mut m, 0, 20, 30).is_err() && wechsel(&mut m, 2, 20, 9).is_err(), "on the pitch already / not on the pitch / no side");
        assert!(m.0.data == vorher, "a refused change writes nothing");
        wechsel(&mut m, 0, 20, 9).unwrap();
        let q = o(l + QUEUE[0]);
        assert_eq!((&m.0.data[q..q + 12], m.0.data[q - 4]), (&[20, 0, 0, 0, 9, 0, 0, 0, 1, 0, 0, 0][..], 9));
        assert!(wechsel(&mut m, 0, 20, 8).is_err(), "already part of a sub");
        // without the pointer the search finds the list; the away side gets its own queue
        let z = o(AUFSTELLUNG_ZEIGER);
        m.0.data[z..z + 8].fill(0);
        wechsel(&mut m, 1, 15, 3).unwrap();
        let q = o(l + QUEUE[1]);
        assert_eq!((&m.0.data[q..q + 9], m.0.data[q - 4]), (&[15, 0, 0, 0, 3, 0, 0, 0, 1][..], 3));
    }
    /// A block at `at` with 14 players per side; set(side, place, kind, section, value)
    fn block(d: &mut [u8], at: usize, ids: u32) {
        for side in 0..2 { for pl in 0..14 { let o = at + side * SEITE + pl * REC; put(d, o, KOPF[side]); put(d, o + 4, ids + (side * 100 + pl) as u32); } }
    }
    fn set(d: &mut [u8], at: usize, side: usize, pl: usize, k: usize, ab: usize, v: u32) { put(d, at + side * SEITE + pl * REC + 8 + k * 36 + ab * 4, v); }
    fn mem(blocks: &[usize]) -> Fake {
        let mut d = vec![0u8; 0x200000];
        for (i, b) in blocks.iter().enumerate() { block(&mut d, *b, 1000 * (i as u32 + 1)); }
        Fake { base: 0x10000, data: d, alive: true }
    }

    /// The end of a place as the notes describe it: starters on the pitch (0 keeper), the rest on the bench; 1 km per
    /// place number in metres, stamina 90 (keeper 99), a grid with one cell in the row of his number.
    fn platz(d: &mut [u8], at: usize, side: usize, pl: usize) {
        let o = at + side * SEITE + pl * REC;
        let auf = pl < 11;
        (d[o + R_EIN], d[o + R_AUS], d[o + R_POS], d[o + R_STARTELF]) = (if auf { 0 } else { 0xFF }, if auf { 90 } else { 0xFF }, if auf { pl as u8 } else { BANK }, auf as u8);
        put(d, o + R_ZEIT, if auf { 5400 } else { 0 });
        put(d, o + R_KRAFT, if !auf { 0 } else if pl == 0 { 99 } else { 90 });
        for (i, x) in [3000.0 + 500.0 * pl as f32, 400.0, 900.0].into_iter().enumerate() { put(d, o + R_WEG + 4 * i, if auf { f32::to_bits(x) } else { 0 }); }
        if auf { put(d, o + R_RASTER + 4 * (pl * RASTER_SPALTEN + 5), 70); }
    }
    /// The values behind the kinds: each group is taken when plausible, dropped on its own when not.
    #[test]
    fn ende_des_platzes_mit_pruefung() {
        let at = 0x8000;
        let basis = 0x10000 + at as u64;
        let neu = || { let mut m = mem(&[at]); for side in 0..2 { for pl in 0..14 { platz(&mut m.data, at, side, pl); } } m };
        let lesen = |m: &mut Fake| extra_lesen(m, basis);
        let e = lesen(&mut neu());
        assert_eq!((e.plaetze.len(), e.noten.len()), (22, 0), "grades still 0 at the kick-off: none");
        let p = e.platz(1, 4).unwrap();
        assert_eq!((p.pid, p.auf, p.pos, p.kraft, p.weg, reihe(&p.raster), spalte(&p.raster)), (1104, true, 4, Some(90), Some([5000.0, 400.0, 900.0]), Some(4.0), Some(5.0)));
        // 3.5…8 km of outfield running in 90 real minutes: metres, the middle one (6 km) lifted to the real 9.5 km
        let (f, mitte) = e.km_mass(90).unwrap();
        assert!((f - 1e-3).abs() < 1e-7 && (mitte * 90.0 - 6.0).abs() < 1e-3 && e.km_mass(9).is_none(), "metres; too early to judge");
        let soll = |m: f32| 9.5 * (m / 6.0).powf(KM_SPREIZUNG);
        assert!((e.km(p, 90).unwrap() - soll(5.0)).abs() < 0.01);
        assert!((e.km_team(0, 90).unwrap() - (0..11).map(|pl| soll(3.0 + 0.5 * pl as f32)).sum::<f32>()).abs() < 0.05);
        // a sub: 12 for 5 in minute 60, both stay in the list with their minutes
        let mut m = neu();
        let o = |pl: usize| at + pl * REC;
        (m.data[o(5) + R_AUS], m.data[o(5) + R_POS]) = (60, BANK);
        platz(&mut m.data, at, 0, 5 + 7);
        (m.data[o(12) + R_EIN], m.data[o(12) + R_AUS], m.data[o(12) + R_POS]) = (60, 90, 5);
        put(&mut m.data, o(12) + R_WEG, 3500f32.to_bits()); put(&mut m.data, o(12) + R_RASTER + 4 * 99, 3);
        let e = lesen(&mut m);
        assert_eq!(e.plaetze.len(), 23);
        assert_eq!((e.platz(0, 5).unwrap().minuten(90), e.platz(0, 12).unwrap().minuten(90), e.platz(0, 5).unwrap().auf), (60, 30, false));
        // the minute of a change: both have the latest minute, the values stay
        m.data[o(5) + R_AUS] = 90; m.data[o(5) + R_POS] = 5; m.data[o(12) + R_EIN] = 90;
        assert_eq!(lesen(&mut m).plaetze.len(), 23);
        // a match of 330 real seconds: 900 m are 14.7 km on the clock, which no real match has: 11.5 km each
        let mut m = neu();
        for side in 0..2 { for pl in 0..11 { let o = at + side * SEITE + pl * REC; put(&mut m.data, o + R_ZEIT, 330); put(&mut m.data, o + R_WEG, 900f32.to_bits()); } }
        let e = lesen(&mut m);
        assert!((e.km_mass(90).unwrap().0 * 900.0 - 14.7).abs() < 0.1);
        assert!((e.km(e.platz(0, 4).unwrap(), 90).unwrap() - 11.5).abs() < 0.01);
        // as seen in game 14.12.: 1.6–4.4 m/s over 330 real seconds; nobody over 15 km, the middle in the real band
        let mut m = neu();
        for side in 0..2 { for pl in 0..11 { let o = at + side * SEITE + pl * REC; put(&mut m.data, o + R_ZEIT, 330); put(&mut m.data, o + R_WEG, (330.0 * (1.6 + 0.28 * pl as f32)).to_bits()); } }
        let e = lesen(&mut m);
        let km: Vec<f32> = e.plaetze.iter().filter(|x| x.pos != 0).map(|x| e.km(x, 90).unwrap()).collect();
        assert!(km.iter().all(|k| (6.0..15.0).contains(k)), "{km:?}");
        assert!(km.iter().any(|k| (11.0..=11.6).contains(k)) && e.km_team(0, 90).unwrap() < 130.0, "{km:?}");
        // stamina out of range, a broken distance, grids with the keeper in front: only that part goes
        let mut m = neu();
        put(&mut m.data, o(0) + R_KRAFT, 500);
        let e = lesen(&mut m);
        assert!(e.plaetze.iter().all(|x| x.kraft.is_none() && x.weg.is_some() && !x.raster.is_empty()));
        put(&mut m.data, o(3) + R_WEG, f32::NAN.to_bits());
        put(&mut m.data, o(0) + R_RASTER + 4 * 135, 9000);
        let e = lesen(&mut m);
        assert!(e.plaetze.len() == 22 && e.plaetze.iter().all(|x| x.weg.is_none() && x.raster.is_empty()));
        // two keepers: nothing of the places
        m.data[o(1) + R_POS] = 0;
        assert!(lesen(&mut m).plaetze.is_empty());
    }
    /// Pressure per minute: a beat counts in its minute, a match joined late is spread over its sections.
    #[test]
    fn druck_je_minute() {
        let at = 0x2000;
        let mut m = mem(&[at]);
        let mut stand = |v: &[(usize, u8, usize, u32)]| { for &(side, k, ab, n) in v { set(&mut m.data, at, side, 9, k as usize, ab, n); } super::lesen(&mut m, 0x10000 + at as u64).unwrap() };
        let mut d = vec![];
        let a = stand(&[]);
        druck_dazu(&mut d, None, &a, 1);
        let b = stand(&[(0, SHOOT, 0, 1), (0, SHOOT_INFRAME, 0, 1), (1, FOUL, 0, 1)]);
        druck_dazu(&mut d, Some(&a), &b, 12);
        druck_dazu(&mut d, Some(&b), &b, 14);
        assert_eq!((d.len(), d[11]), (14, [3.0, -0.4]));
        assert!((d.iter().map(|x| x[0]).sum::<f32>() - 3.0).abs() < 1e-5, "nothing counts twice");
        let mut spaet = vec![];
        druck_dazu(&mut spaet, None, &stand(&[(1, CK, 1, 3)]), 20);
        assert!(spaet.len() == 20 && (spaet[0][0] - 0.2).abs() < 1e-5 && (spaet[15][1] - 0.6).abs() < 1e-5 && (spaet.iter().map(|x| x[0]).sum::<f32>() - 3.0).abs() < 1e-4);
    }

    /// Possession, FL27's grades and attack sides beside the block: read when plausible, else empty (own estimate stays).
    #[test]
    fn extra_mit_pruefung() {
        let at = 0x8000;
        let mut m = mem(&[at]);
        let basis = 0x10000 + at as u64;
        let e = extra_lesen(&mut m, basis);
        assert_eq!(e, Extra::default(), "nothing there yet: no possession, no grades (no one on the pitch), no grid");
        let kopf = |side: usize| at - SEITENKOPF as usize + side * SEITE;
        let f = |d: &mut [u8], o: usize, x: f32| d[o..o + 4].copy_from_slice(&x.to_le_bytes());
        for min in 0..30 { f(&mut m.data, kopf(0) + BESITZ + 4 * min, if min < 15 { 40.0 } else { 20.0 }); f(&mut m.data, kopf(1) + BESITZ + 4 * min, 20.0); }
        let zelle = |side: usize, row: usize, col: usize| kopf(side) + RASTER + 6 * RASTER_ABSCHNITT + 4 * (row * 10 + col);
        put(&mut m.data, zelle(0, 9, 0), 3); put(&mut m.data, zelle(0, 13, 5), 5); put(&mut m.data, zelle(0, 12, 9), 2); put(&mut m.data, zelle(0, 2, 2), 99);
        put(&mut m.data, zelle(1, 10, 8), 4);
        for side in 0..2 { for pl in 0..14 { platz(&mut m.data, at, side, pl); f(&mut m.data, at + side * SEITE + pl * REC + NOTE, if pl < 12 { 6.0 + pl as f32 / 10.0 } else { 0.0 }); } }
        let e = extra_lesen(&mut m, basis);
        assert_eq!(e.anteil(0, 120), Some([60, 40]));
        assert_eq!(e.anteil(0, 15), Some([67, 33]));
        assert_eq!(e.anteil(15, 30), Some([50, 50]));
        assert_eq!(e.anteil(60, 75), None, "not played yet");
        assert_eq!(e.angriff, Some([[3, 5, 2], [0, 0, 4]]), "only the last third counts");
        assert_eq!((e.note(0, 9), e.note(1, 11), e.noten.len()), (Some(6.9), Some(7.1), 24), "a sub off the pitch keeps his grade");
        // one player on the pitch with a grade of 40: no grades at all; a NaN in possession: no possession
        f(&mut m.data, at + 3 * REC + NOTE, 40.0);
        f(&mut m.data, kopf(1) + BESITZ + 8, f32::NAN);
        let e = extra_lesen(&mut m, basis);
        assert!(e.noten.is_empty() && e.besitz.is_none() && e.angriff.is_some());
        // a block at the very start of memory: no side head below it, still no panic
        assert_eq!(extra_lesen(&mut mem(&[0x2000]), 0x12000).besitz, None);
    }

    #[test]
    fn finds_blocks_and_walks_back() {
        let mut m = mem(&[0x2000]);
        // a header in the middle of the block (place 5) is found and walked back to place 0
        let b = bloecke(&mut m);
        assert_eq!(b, vec![0x10000 + 0x2000]);
        let mut m = mem(&[0x2000, 0x2000 + 2 * SEITE + 0x4000]);
        assert_eq!(bloecke(&mut m).len(), 2);
    }

    #[test]
    fn rohdump_has_all_kinds_and_tail() {
        let mut m = mem(&[0x2000]);
        set(&mut m.data, 0x2000, 1, 3, ARTEN - 1, 8, 7);
        set(&mut m.data, 0x2000, 0, 0, LAUF as usize, 0, 5);
        put(&mut m.data, 0x2000 + REC - 4, 9);
        platz(&mut m.data, 0x2000, 0, 4);
        let d = rohdump(&mut m, &|p| (format!("P{p}"), "CB".into()));
        let b = &d["bloecke"][0];
        assert_eq!(b["gast"][3]["arten"]["176"][8], 7);
        assert_eq!((b["heim"][0]["minuten"].as_u64(), b["heim"][0]["name"].as_str()), (Some(15), Some("P1000")));
        assert_eq!((b["heim"][4]["ende"]["position"].as_u64(), b["heim"][4]["ende"]["wege"][0].as_f64(), b["heim"][4]["ende"]["raster"][45].as_u64()), (Some(4), Some(5000.0), Some(70)));
        assert_eq!(b["heim"][0]["rest"][((REC - 4 - (8 + ARTEN * 0x24)) / 4).to_string()], 9);
    }

    #[test]
    fn score_cards_stats() {
        let mut m = mem(&[0x2000]);
        let at = 0x2000;
        set(&mut m.data, at, 0, 9, GOAL as usize, 0, 1);      // home goal
        set(&mut m.data, at, 0, 8, GOAL as usize, 8, 1);      // section 8 (shoot-out) is not in the game's total (0x1408ca920 mode 5)
        set(&mut m.data, at, 0, 3, 176, 0, 1);                // kind 176 exists in the game (kind < 0xb1), the Coaching Zone reads 0..175
        set(&mut m.data, at, 1, 3, OWNGOAL as usize, 2, 1);   // away own goal counts for home
        set(&mut m.data, at, 1, 4, CARD_Y as usize, 1, 1);    // yellow-red: 2 yellows + 1 red
        set(&mut m.data, at, 1, 4, CARD_Y as usize, 4, 1);
        set(&mut m.data, at, 1, 4, CARD_R as usize, 4, 1);
        set(&mut m.data, at, 0, 9, SHOOT as usize, 0, 3);
        set(&mut m.data, at, 0, 9, SHOOT_INFRAME as usize, 0, 2);
        set(&mut m.data, at, 0, 7, SHOOT as usize, 3, 1);
        let st = lesen(&mut m, 0x10000 + at as u64).unwrap();
        assert_eq!(endstand(&st), (2, 0));
        assert_eq!(summe(&st.s[0], 176), 0, "kind 0xB0 is not read (unused; wish for the Coaching Zone in PAKETE.md)");
        let d = doc(&st, "x".into(), 1, 2, &HashMap::new(), None);
        let karten: Vec<&Ev> = d.ev.iter().filter(|e| matches!(e.art, EvArt::Karte { .. })).collect();
        assert_eq!(karten.len(), 2);
        assert_eq!(karten.iter().filter(|e| e.art == EvArt::Karte { rot: true }).count(), 1);
        assert_eq!(d.team(SHOOT), [4, 0]);
        assert!((d.xg[0] - 0.32).abs() < 1e-4, "{}", d.xg[0]);
        assert!(d.ev.iter().any(|e| e.art == EvArt::Tor { vorlage: None, eigentor: true } && e.seite == 0));
    }

    #[test]
    fn follows_match_minutes_subs_and_end() {
        let shared = std::sync::Arc::new(std::sync::Mutex::new(mem(&[0x2000])));
        let at = 0x2000;
        struct Shared(std::sync::Arc<std::sync::Mutex<Fake>>);
        impl Mem for Shared {
            fn regions(&mut self) -> Vec<(u64, u64)> { self.0.lock().unwrap().regions() }
            fn read(&mut self, a: u64, n: usize) -> Option<Vec<u8>> { self.0.lock().unwrap().read(a, n) }
            fn alive(&mut self) -> bool { self.0.lock().unwrap().alive }
        }
        let s2 = shared.clone();
        // like the real finder: no process, no memory
        let mut ml = Mitlauf::new(Box::new(move || Ok(s2.lock().unwrap().alive.then(|| Box::new(Shared(s2.clone())) as Box<dyn Mem>))), Box::new(|_| 7));
        let w = |f: &dyn Fn(&mut Vec<u8>)| f(&mut shared.lock().unwrap().data);
        // kick-off: everything 0, all starters run
        for pl in 0..11 { w(&|d| { set(d, at, 0, pl, LAUF as usize, 0, 1); set(d, at, 1, pl, LAUF as usize, 0, 1); }); }
        w(&|d| set(d, at, 0, 0, PASS as usize, 0, 0));
        assert!(ml.takt(0.0).is_none());
        // goal after 40 s in section 0, section 1 starts after 90 s
        w(&|d| { set(d, at, 0, 9, GOAL as usize, 0, 1); set(d, at, 0, 2, PASS as usize, 0, 5); });
        assert!(ml.takt(40.0).is_none());
        // a sub: bench player 12 gets values, only starter 6 of home stands still on kind 173
        w(&|d| { for pl in 0..11 { if pl != 6 { set(d, at, 0, pl, LAUF as usize, 1, 2); } set(d, at, 1, pl, LAUF as usize, 1, 2); } set(d, at, 0, 12, LAUF as usize, 1, 1); set(d, at, 0, 2, PASS as usize, 1, 3); });
        assert!(ml.takt(90.0).is_none());
        w(&|d| set(d, at, 0, 2, PASS as usize, 2, 3));
        assert!(ml.takt(180.0).is_none());
        // "Confirm result" before the whistle is seen: the score and figures as they stand
        let jetzt = ml.jetzt_fertig(181.0).expect("a match is read");
        assert_eq!((jetzt.hg, jetzt.ag), (1, 0));
        // values fall back to 0: new match, the old one is closed exactly once
        w(&|d| { for side in 0..2 { for pl in 0..14 { for k in 0..ARTEN { for ab in 0..9 { set(d, at, side, pl, k, ab, 0); } } } } });
        let d = ml.takt(200.0).expect("closed");
        assert_eq!((d.hg, d.ag), (1, 0));
        let tor = d.ev.iter().find(|e| matches!(e.art, EvArt::Tor { .. })).unwrap();
        assert!(tor.min < 15 && !tor.unsicher, "{tor:?}");
        let sub = d.ev.iter().find(|e| matches!(e.art, EvArt::Wechsel { .. })).unwrap();
        assert_eq!(sub.art, EvArt::Wechsel { raus: Some(1006) });
        assert_eq!(sub.pid, 1012);
        assert!(ml.takt(202.0).is_none());
        assert!(!ml.abgebrochen, "the game ran on: a whistled match, not a broken-off one");
        // a next match is under way and FL27 is closed: its figures come once, marked as broken off (Discord 26.11.)
        w(&|d| set(d, at, 0, 9, GOAL as usize, 0, 1));
        assert!(ml.takt(203.0).is_none());
        shared.lock().unwrap().alive = false;
        let d = ml.takt(204.0).expect("the broken-off match");
        assert!(ml.abgebrochen && (d.hg, d.ag) == (1, 0));
        ml.abgebrochen = false;
        assert!(ml.takt(206.0).is_none());
        // the next match start with FL27 open: the old figures still in memory are not shown, the new kick-off is
        shared.lock().unwrap().alive = true;
        w(&|d| set(d, at, 0, 2, PASS as usize, 0, 5));
        let s3 = shared.clone();
        let mut ml = Mitlauf::new(Box::new(move || Ok(Some(Box::new(Shared(s3.clone())) as Box<dyn Mem>))), Box::new(|_| 7));
        ml.war_offen = true;
        assert!(ml.takt(0.0).is_none() && ml.live().is_none());
        assert!(ml.takt(31.0).is_none() && ml.live().is_none(), "still the match before");
        w(&|d| { set(d, at, 0, 9, GOAL as usize, 0, 0); set(d, at, 0, 2, PASS as usize, 0, 0); });
        assert!(ml.takt(62.0).is_none() && ml.live() == Some((0, 0)));
    }

    /// Discord 27.12.: a goal in 90+5 stood at 83', the middle of its section, when the reader had joined after the kick-off.
    #[test]
    fn tor_in_der_nachspielzeit() {
        let at = 0x2000;
        let (g, mut ml) = geteilt(mem(&[at]));
        let w = |f: &dyn Fn(&mut Vec<u8>)| f(&mut g.lock().unwrap().0.data);
        // joined late: a goal of the fourth section is there already, its moment stays unknown
        w(&|d| { set(d, at, 0, 2, PASS as usize, 3, 9); set(d, at, 0, 9, GOAL as usize, 3, 1); });
        let p = std::env::temp_dir().join(format!("calciom-uhr-{}.txt", std::process::id()));
        let mut modul = Modulstand::neu(std::time::UNIX_EPOCH);
        let mut takt = |t: f64, per: u32, min: u32, sek: u32| {
            std::fs::write(&p, format!("periode={per}\r\nminute={min}\r\nsekunde={sek}\r\nheim_tore=0\r\ngast_tore=0\r\n")).unwrap();
            modul.lesen(&p);
            ml.uhr = modul.uhr;
            assert!(ml.takt(t).is_none());
        };
        takt(0.0, 2, 58, 0);
        w(&|d| set(d, at, 1, 9, GOAL as usize, 4, 1));
        takt(2.0, 2, 66, 17);
        w(&|d| set(d, at, 0, 9, GOAL as usize, 5, 1));
        takt(4.0, 2, 94, 20);
        // the last kick, read when the whistle has put the clock back to 90:00
        w(&|d| set(d, at, 1, 9, GOAL as usize, 5, 1));
        takt(6.0, 3, 90, 0);
        let _ = std::fs::remove_file(&p);
        let d = ml.jetzt_fertig(8.0).unwrap();
        let tore: Vec<_> = d.ev.iter().map(|e| (e.min, e.plus, e.seite, e.unsicher)).collect();
        assert_eq!(tore, [(53, 0, 0, true), (67, 0, 1, false), (90, 5, 0, false), (90, 5, 1, false)]);
        assert_eq!([minute(5, None), minute(5, Some(anteil_uhr(5, 82))), minute(2, Some(anteil_uhr(2, 46))), minute(6, Some(anteil_uhr(6, 94)))], [(83, 0), (83, 0), (45, 2), (90, 5)]);
        assert_eq!(minute(7, Some(anteil_uhr(7, 125))).1, 0, "a shoot-out carries no stoppage (elfer_abziehen)");
    }
    /// The shown minute follows the clock and never goes back: added time, the clock put back at the break and at the
    /// whistle, a missing clock. The first half is over only when the module saw the break.
    #[test]
    fn spielminute_springt_nie_zurueck() {
        let at = 0x2000;
        let (g, mut ml) = geteilt(mem(&[at]));
        let mut n = 0;
        let mut takt = |ab: usize, uhr: Option<u32>, pause: bool| {
            n += 1;
            set(&mut g.lock().unwrap().0.data, at, 0, 2, PASS as usize, ab, n);
            (ml.uhr, ml.pause_uhr) = (uhr, pause);
            assert!(ml.takt(n as f64 * 2.0).is_none());
            let a = ml.ansicht().unwrap();
            (a.minute, a.minute_tracked, ml.extra.pause)
        };
        assert_eq!(takt(0, None, false), (1, false, false), "only the estimate");
        assert_eq!(takt(0, Some(10), false), (10, true, false));
        assert_eq!(takt(0, None, false), (10, true, false), "the clock is missing: it stays, no estimate");
        assert_eq!(takt(1, None, false), (15, true, false), "still missing: at least the section being played");
        assert_eq!(takt(1, Some(17), false), (17, true, false));
        assert_eq!(takt(2, Some(44), false), (44, true, false));
        assert_eq!(takt(2, Some(47), false), (45, true, false), "added time is not the second half");
        assert_eq!(takt(2, Some(45), true), (45, true, true), "the break");
        assert_eq!(takt(3, Some(46), true), (46, true, true));
        for (uhr, soll) in [(Some(89), 89), (Some(93), 93), (Some(90), 93), (None, 93)] { assert_eq!(takt(5, uhr, true), (soll, true, true)); }
        // a new match starts at the beginning, also while the file still holds the old one
        leeren(&mut g.lock().unwrap().0.data, at);
        (ml.uhr, ml.pause_uhr) = (Some(70), true);
        assert!(ml.takt(100.0).is_some());
        let a = ml.ansicht().unwrap();
        assert_eq!((a.minute, a.minute_tracked, ml.extra.pause), (1, false, false));
    }
    /// User report 30.12.: added time has its own place on the momentum chart, in its minute, and the second half starts behind it.
    #[test]
    fn druck_mit_nachspielzeit_und_verlaengerung() {
        let at = 0x2000;
        let (g, mut ml) = geteilt(mem(&[at]));
        let (mut n, mut schuss) = (0, [0u32; 9]);
        // a beat; `s`: with a shot of the home side. Gives the chart's length and the minute (index) that grew
        let mut takt = |ab: usize, uhr: u32, pause: bool, s: bool| {
            n += 1;
            { let d = &mut g.lock().unwrap().0.data; set(d, at, 0, 2, PASS as usize, ab, n); if s { schuss[ab] += 1; set(d, at, 0, 9, SHOOT as usize, ab, schuss[ab]); } }
            (ml.uhr, ml.pause_uhr) = (Some(uhr), pause);
            let vor = ml.extra.druck.clone();
            assert!(ml.takt(n as f64 * 2.0).is_none());
            let neu = (0..ml.extra.druck.len()).find(|&i| ml.extra.druck[i][0] > vor.get(i).map_or(0.0, |x| x[0]));
            (ml.extra.druck.len(), neu, ml.extra.pausen.clone())
        };
        assert_eq!(takt(0, 1, false, false), (1, None, vec![]));
        assert_eq!(takt(2, 44, false, true), (44, Some(43), vec![]));
        assert_eq!(takt(2, 46, false, true), (46, Some(45), vec![]), "45+1 is not piled on minute 45");
        assert_eq!(takt(2, 48, false, true), (48, Some(47), vec![]));
        for _ in 0..3 { assert_eq!(takt(2, 45, true, false), (48, None, vec![]), "the break: it stands still"); }
        assert_eq!(takt(3, 46, true, true), (49, Some(48), vec![48]), "the second half starts behind 45+3");
        assert_eq!(takt(5, 90, true, true), (93, Some(92), vec![48]));
        assert_eq!(takt(5, 94, true, true), (97, Some(96), vec![48]));
        assert_eq!(takt(7, 91, true, true), (98, Some(97), vec![48, 97]), "extra time behind 90+4");
        // the shot sits in section 8, which FL27 leaves out of the match total: the part starts, nothing grows
        assert_eq!(takt(8, 106, true, true), (113, None, vec![48, 97, 112]));
    }
    /// The break in the module's file: 45:00 in period 2, not a period that comes and goes in added time.
    #[test]
    fn pause_aus_der_uhr() {
        let p = std::env::temp_dir().join(format!("calciom-pause-{}.txt", std::process::id()));
        let mut m = Modulstand::neu(std::time::UNIX_EPOCH);
        for (per, min, sek, soll) in [(1, 44, 33, false), (1, 45, 0, false), (1, 46, 10, false), (2, 46, 40, false), (1, 47, 5, false), (2, 45, 0, true), (2, 52, 0, true), (3, 90, 0, true), (1, 3, 0, false)] {
            std::fs::write(&p, format!("periode={per}\r\nminute={min}\r\nsekunde={sek}\r\nheim_tore=0\r\ngast_tore=0\r\n")).unwrap();
            m.lesen(&p);
            assert_eq!(m.pause, soll, "{per} {min}:{sek}");
        }
        let _ = std::fs::remove_file(&p);
    }
    /// Without the clock: added time and the ball untouched for half a minute, else the first touch of the second half.
    #[test]
    fn pause_ohne_uhr() {
        let at = 0x2000;
        let start = |min: u8| {
            let (g, ml) = geteilt(mem(&[at]));
            { let d = &mut g.lock().unwrap().0.data;
              for side in 0..2 { for pl in 0..14 { let o = at + side * SEITE + pl * REC; (d[o + R_EIN], d[o + R_AUS], d[o + R_POS]) = if pl < 11 { (0, min, pl as u8) } else { (0xFF, 0xFF, BANK) }; } }
              set(d, at, 0, 2, PASS as usize, 2, 9); }
            (g, ml)
        };
        let (g, mut ml) = start(45);
        for (t, n) in [(0.0, 9), (20.0, 9), (22.0, 10), (50.0, 10)] {
            set(&mut g.lock().unwrap().0.data, at, 0, 2, PASS as usize, 2, n);
            assert!(ml.takt(t).is_none() && !ml.extra.pause, "{t}");
        }
        assert!(ml.takt(52.0).is_none() && ml.extra.pause);
        // the pause menu in minute 40 is no break; the second half under way is past it
        let (g, mut ml) = start(40);
        assert!(ml.takt(0.0).is_none() && ml.takt(90.0).is_none() && !ml.extra.pause);
        set(&mut g.lock().unwrap().0.data, at, 0, 2, PASS as usize, 3, 1);
        assert!(ml.takt(92.0).is_none() && ml.extra.pause && ml.ansicht().unwrap().minute == 45);
    }
    /// Without the module's clock the minute FL27 keeps with the players places a goal.
    #[test]
    fn torminute_aus_dem_speicher() {
        let at = 0x2000;
        let (g, mut ml) = geteilt(mem(&[at]));
        let w = |f: &dyn Fn(&mut Vec<u8>)| f(&mut g.lock().unwrap().0.data);
        let uhr = |m: u8| w(&|d| for side in 0..2 { for pl in 0..14 { let o = at + side * SEITE + pl * REC; (d[o + R_EIN], d[o + R_AUS], d[o + R_POS]) = if pl < 11 { (0, m, pl as u8) } else { (0xFF, 0xFF, BANK) }; } });
        w(&|d| set(d, at, 0, 2, PASS as usize, 5, 9));
        uhr(88);
        assert!(ml.takt(0.0).is_none() && ml.extra.minute == Some(88));
        w(&|d| set(d, at, 0, 9, GOAL as usize, 5, 1));
        uhr(90);
        assert!(ml.takt(2.0).is_none());
        let d = ml.jetzt_fertig(4.0).unwrap();
        assert_eq!((d.ev[0].min, d.ev[0].plus), (90, 0));
    }

    #[test]
    fn kopf_mit_anderen_oberen_bytes_und_live_ansicht() {
        // FL27 writes the head as 0x0707FFFD in some matches (Coaching Zone, stats.rs): the block is still found and read
        let mut m = mem(&[]);
        let at = 0x2000;
        for side in 0..2 { for pl in 0..14 { let o = at + side * SEITE + pl * REC; put(&mut m.data, o, 0x0707_0000 | KOPF[side]); put(&mut m.data, o + 4, 500 + (side * 100 + pl) as u32); } }
        assert_eq!(bloecke(&mut m), vec![0x10000 + at as u64]);
        set(&mut m.data, at, 0, 9, GOAL as usize, 1, 1);
        assert_eq!(endstand(&lesen(&mut m, 0x10000 + at as u64).unwrap()), (1, 0));
        // the Coaching Zone's tracker in the Mitlauf gives the live view: score, the goal as an event, grades
        let shared = std::sync::Arc::new(std::sync::Mutex::new(mem(&[at])));
        struct Shared(std::sync::Arc<std::sync::Mutex<Fake>>);
        impl Mem for Shared {
            fn regions(&mut self) -> Vec<(u64, u64)> { self.0.lock().unwrap().regions() }
            fn read(&mut self, a: u64, n: usize) -> Option<Vec<u8>> { self.0.lock().unwrap().read(a, n) }
            fn alive(&mut self) -> bool { self.0.lock().unwrap().alive }
        }
        let s2 = shared.clone();
        let mut ml = Mitlauf::new(Box::new(move || Ok(Some(Box::new(Shared(s2.clone())) as Box<dyn Mem>))), Box::new(|_| 7));
        for pl in 0..11 { for side in 0..2 { set(&mut shared.lock().unwrap().data, at, side, pl, LAUF as usize, 0, 1); } }
        assert!(ml.takt(0.0).is_none());
        set(&mut shared.lock().unwrap().data, at, 0, 9, GOAL as usize, 0, 1);
        set(&mut shared.lock().unwrap().data, at, 0, 9, SHOOT as usize, 0, 1);
        assert!(ml.takt(2.0).is_none());
        let a = ml.ansicht().expect("live view");
        assert_eq!(a.score, [1, 0]);
        assert!(a.events.iter().any(|e| e.kind == cz::live::EventKind::Goal && e.side == 0 && e.slot == 9), "{:?}", a.events);
        assert!(a.players.iter().any(|p| p.id == 1009 && p.goals == 1 && p.rating.unwrap_or(0.0) > 6.0));
    }

    fn ohne() -> Modulstand { Modulstand::neu(std::time::SystemTime::now()) }
    /// A Fake shared with the reader, with a switch that lets every read fail while the game runs on.
    struct Geteilt(std::sync::Arc<std::sync::Mutex<(Fake, bool)>>);
    impl Mem for Geteilt {
        fn regions(&mut self) -> Vec<(u64, u64)> { self.0.lock().unwrap().0.regions() }
        fn read(&mut self, a: u64, n: usize) -> Option<Vec<u8>> { let mut g = self.0.lock().unwrap(); if g.1 { return None; } g.0.read(a, n) }
        fn alive(&mut self) -> bool { self.0.lock().unwrap().0.alive }
    }
    fn geteilt(f: Fake) -> (std::sync::Arc<std::sync::Mutex<(Fake, bool)>>, Mitlauf) {
        let g = std::sync::Arc::new(std::sync::Mutex::new((f, false)));
        let g2 = g.clone();
        (g, Mitlauf::new(Box::new(move || Ok(Some(Box::new(Geteilt(g2.clone())) as Box<dyn Mem>))), Box::new(|_| 7)))
    }
    fn leeren(d: &mut [u8], at: usize) { for side in 0..2 { for pl in 0..14 { for k in 0..ARTEN { for ab in 0..9 { set(d, at, side, pl, k, ab, 0); } } } } }

    /// Discord 26.12. (kuka205): CalcioM crashed in the first try, the second was booked as 0:0 and ended 3:2. Only a match
    /// read to its last quarter of an hour books itself; one that was left, restarted or never kicked off does not.
    #[test]
    fn unbekanntes_ergebnis_ist_kein_null_null() {
        let at = 0x2000;
        let (g, mut ml) = geteilt(mem(&[at]));
        let w = |f: &dyn Fn(&mut Vec<u8>)| f(&mut g.lock().unwrap().0.data);
        let neu = |ml: &Mitlauf| ml.st.is_some();
        // CalcioM starts again while FL27 is in the first try (0:0, minute 20): its figures are noted, then they move on
        w(&|d| { set(d, at, 0, 2, PASS as usize, 0, 9); set(d, at, 0, 2, PASS as usize, 1, 3); });
        ml.war_offen = true;
        assert!(ml.takt(0.0).is_none() && ml.live().is_none());
        w(&|d| set(d, at, 0, 2, PASS as usize, 1, 4));
        assert!(ml.takt(200.0).is_none() && ml.live() == Some((0, 0)));
        // the person leaves it and kicks off again: the first try's 0:0 is no result, the reader goes on
        w(&|d| leeren(d, at));
        let d = ml.takt(202.0).expect("the first try is closed");
        assert!((d.hg, d.ag) == (0, 0) && ende_melden(d, false, false, neu(&ml), &ohne()).is_none());
        // another eleven before the kick-off: the filled block without a ball played is nothing
        w(&|d| put(d, at + 3 * REC + 4, 1099));
        let d = ml.takt(204.0).expect("closed");
        assert!(!d.gespielt() && ende_melden(d.clone(), false, false, true, &ohne()).is_none() && ende_melden(d.clone(), true, false, false, &ohne()).is_none() && ende_melden(d, false, true, false, &ohne()).is_none());
        // the second try to the end
        w(&|d| { for ab in 0..6 { set(d, at, 0, 2, PASS as usize, ab, 5); } });
        assert!(ml.takt(206.0).is_none());
        // confirmed by hand it counts at once; a real 0:0 too
        assert!(matches!(ml.jetzt_fertig(207.0).and_then(|d| ende_melden(d, false, true, false, &ohne())), Some(Meldung::Fertig(d)) if (d.hg, d.ag) == (0, 0)));
        w(&|d| { set(d, at, 0, 9, GOAL as usize, 5, 3); set(d, at, 1, 9, GOAL as usize, 5, 2); });
        assert!(ml.takt(208.0).is_none());
        w(&|d| leeren(d, at));
        let d = ml.takt(210.0).expect("over");
        assert!(matches!(ende_melden(d, false, false, neu(&ml), &ohne()), Some(Meldung::Fertig(d)) if (d.hg, d.ag) == (3, 2)));
    }
    /// One failed reading is no final whistle; when the match stays away early, the person is asked.
    #[test]
    fn lesefehler_beendet_kein_spiel() {
        let at = 0x2000;
        let (g, mut ml) = geteilt(mem(&[at]));
        set(&mut g.lock().unwrap().0.data, at, 0, 2, PASS as usize, 0, 9);
        assert!(ml.takt(0.0).is_none() && ml.live() == Some((0, 0)));
        g.lock().unwrap().1 = true;
        assert!(ml.takt(2.0).is_none() && ml.live().is_some());
        g.lock().unwrap().1 = false;
        assert!(ml.takt(4.0).is_none() && ml.live().is_some());
        g.lock().unwrap().1 = true;
        let d = (0..=LUECKE).find_map(|i| ml.takt(6.0 + 2.0 * i as f64)).expect("gone for good");
        assert!(matches!(ende_melden(d, false, false, ml.st.is_some(), &ohne()), Some(Meldung::Abgebrochen(_, false))));
    }
    /// A leftover block with the line-ups but no ball played lies before the one the match runs in.
    #[test]
    fn leerer_block_verdeckt_das_spiel_nicht() {
        let (a, b) = (0x2000, 0x2000 + 2 * SEITE + 0x4000);
        let (g, mut ml) = geteilt(mem(&[a, b]));
        assert!(ml.takt(0.0).is_none() && ml.live() == Some((0, 0)));
        set(&mut g.lock().unwrap().0.data, b, 0, 9, GOAL as usize, 0, 1);
        set(&mut g.lock().unwrap().0.data, b, 0, 2, PASS as usize, 0, 9);
        let _ = ml.takt(2.0 + suche_s(true));
        assert_eq!(ml.live(), Some((1, 0)));
    }
    /// FL27 gives the block back and writes over it: millions of "goals" were walked one by one until the memory was full.
    #[test]
    fn ueberschriebener_block_wird_nicht_gelesen() {
        let at = 0x2000;
        let (g, mut ml) = geteilt(mem(&[at]));
        set(&mut g.lock().unwrap().0.data, at, 0, 2, PASS as usize, 0, 9);
        assert!(ml.takt(0.0).is_none() && ml.live().is_some());
        set(&mut g.lock().unwrap().0.data, at, 0, 9, GOAL as usize, 0, 300_000);
        assert!(ml.takt(2.0).is_none());
        assert_eq!(ml.live(), Some((0, 0)), "the last good reading stays");
        assert!(schnappschuss(&mut Geteilt(g), 0x10000 + at as u64).is_none());
    }

    /// The made-up memory with FL27's own pointer to the statistics block at `at`.
    struct MitZeiger(std::sync::Arc<std::sync::Mutex<(Fake, Vec<(u64, Vec<u8>)>)>>);
    impl Mem for MitZeiger {
        fn regions(&mut self) -> Vec<(u64, u64)> { self.0.lock().unwrap().0.regions() }
        fn read(&mut self, a: u64, n: usize) -> Option<Vec<u8>> { let mut g = self.0.lock().unwrap(); g.1.iter().find_map(|(b, d)| { let o = a.checked_sub(*b)? as usize; d.get(o..o + n).map(<[u8]>::to_vec) }).or_else(|| g.0.read(a, n)) }
        fn alive(&mut self) -> bool { true }
    }
    fn zeiger_auf(f: &Fake, at: usize) -> Vec<u8> { let mut r = vec![0u8; 0x18]; r[0x10..].copy_from_slice(&(f.base + at as u64 - 8 - 0x750d0 - 0x64d8).to_le_bytes()); r }
    fn mit_zeiger(f: Fake, at: usize) -> Mitlauf { mit_zeiger_geteilt(f, at).1 }
    #[allow(clippy::type_complexity)]
    fn mit_zeiger_geteilt(f: Fake, at: usize) -> (std::sync::Arc<std::sync::Mutex<(Fake, Vec<(u64, Vec<u8>)>)>>, Mitlauf) {
        use crate::fl27taktik::{EINTRAG_STATISTIK, MATCH_ZEIGER, PRUEF_CODE};
        let (sp, r) = (0x2000_0000u64, 0x2300_0000u64);
        let mut spiel = vec![0u8; EINTRAG_STATISTIK as usize + 0x28];
        spiel[EINTRAG_STATISTIK as usize + 8] = 1;
        spiel[EINTRAG_STATISTIK as usize + 0x10..][..8].copy_from_slice(&r.to_le_bytes());
        let res = zeiger_auf(&f, at);
        let v = vec![(PRUEF_CODE.0, PRUEF_CODE.1.to_vec()), (MATCH_ZEIGER, sp.to_le_bytes().to_vec()), (sp, spiel), (r, res)];
        let g = std::sync::Arc::new(std::sync::Mutex::new((f, v)));
        let g2 = g.clone();
        (g, Mitlauf::new(Box::new(move || Ok(Some(Box::new(MitZeiger(g2.clone())) as Box<dyn Mem>))), Box::new(|_| 7)))
    }
    /// A leftover match (same elevens, played to the end, 0:0) lies before ours in memory: it was followed to the end and
    /// booked. With FL27's pointer the running match is read, from the first beat on.
    #[test]
    fn alter_spielstand_wird_nicht_verfolgt() {
        let (a, b) = (0x2000, 0x2000 + 2 * SEITE + 0x4000);
        for fremd in [false, true] {
            let mut f = mem(&[a, b]);
            for ab in 0..6 { for at in [a, b] { set(&mut f.data, at, 0, 2, PASS as usize, ab, 9); } }
            if fremd { put(&mut f.data, a + 3 * REC + 4, 1099); }
            set(&mut f.data, b, 0, 9, GOAL as usize, 5, 3);
            set(&mut f.data, b, 1, 9, GOAL as usize, 5, 2);
            let mut ml = mit_zeiger(f, b);
            assert!(ml.takt(0.0).is_none());
            let d = ml.jetzt_fertig(2.0).unwrap();
            assert!(matches!(ende_melden(d, false, true, false, &ohne()), Some(Meldung::Fertig(d)) if (d.hg, d.ag) == (3, 2)));
        }
        // an empty block to the end is no 0:0
        let mut ml = mit_zeiger(mem(&[b]), b);
        for i in 0..5 { assert!(ml.takt(i as f64 * 2.0).is_none()); }
        assert!(ml.jetzt_fertig(10.0).and_then(|d| ende_melden(d, false, true, false, &ohne())).is_none());
    }
    /// The match before stays in FL27's object until the next one is set up: its figures are not ours.
    #[test]
    fn zeiger_auf_das_spiel_davor() {
        let b = 0x2000 + 2 * SEITE + 0x4000;
        let mut f = mem(&[b]);
        for ab in 0..6 { set(&mut f.data, b, 0, 2, PASS as usize, ab, 9); }
        let mut ml = mit_zeiger(f, b);
        ml.war_offen = true;
        for i in 0..40 { assert!(ml.takt(i as f64 * 2.0).is_none() && ml.live().is_none()); }
    }
    /// A result taken back while FL27 still shows that match: a new reader leaves a finished one alone, but follows one
    /// that runs on to its real end.
    #[test]
    fn nach_dem_zuruecknehmen_wird_nichts_doppelt_gebucht() {
        let a = 0x2000 + 2 * SEITE + 0x4000;
        let mut f = mem(&[a]);
        for ab in 0..3 { set(&mut f.data, a, 0, 2, PASS as usize, ab, 9); }
        let (m, mut ml) = mit_zeiger_geteilt(f, a);
        ml.war_offen = true;
        for i in 0..40 { assert!(ml.takt(i as f64 * 2.0).is_none() && ml.live().is_none()); }
        { let d = &mut m.lock().unwrap().0.data; for ab in 3..6 { set(d, a, 0, 2, PASS as usize, ab, 9); } set(d, a, 0, 9, GOAL as usize, 5, 1); }
        assert!(ml.takt(82.0).is_none() && ml.live() == Some((1, 0)), "it runs on: ours again");
    }
    /// FL27 as administrator: no memory, but the module's file names the final score. An old file or a match not seen
    /// running says nothing; a different score than the one read is asked, not booked.
    #[test]
    fn endstand_vom_modul() {
        let p = std::env::temp_dir().join(format!("calciom-status-{}.txt", std::process::id()));
        let uhr = |per: u32, min: u32, sek: u32, h: u32, a: u32| std::fs::write(&p, format!("periode={per}\r\nminute={min}\r\nsekunde={sek}\r\nheim_tore={h}\r\ngast_tore={a}\r\n")).unwrap();
        let schreiben = |per: u32, min: u32, h: u32, a: u32| uhr(per, min, 0, h, a);
        let neu = |s: i64| { let t = std::time::SystemTime::now(); Modulstand::neu(if s < 0 { t - std::time::Duration::from_secs(60) } else { t + std::time::Duration::from_secs(60) }) };
        let mut m = neu(-1);
        schreiben(3, 90, 1, 0);
        m.lesen(&p);
        assert_eq!(m.ende, None, "the match before, still on the screen");
        schreiben(1, 20, 0, 0);
        m.lesen(&p);
        assert_eq!(m.ende, None);
        // added time as FL27 showed it on 26.12.: period 3 comes and goes while the match runs, a late goal still falls
        for (per, min, sek) in [(3, 91, 25), (2, 91, 49), (3, 92, 55), (2, 93, 21)] { uhr(per, min, sek, 2, 2); m.lesen(&p); assert!(m.ende.is_none() && m.laeuft); }
        schreiben(3, 90, 3, 2);
        m.lesen(&p);
        assert_eq!(m.ende, Some((3, 2)));
        let mut alt = neu(1);
        alt.lief = true;
        alt.lesen(&p);
        assert_eq!(alt.ende, None, "written before the start");
        std::fs::remove_file(&p).ok();
        let at = 0x2000;
        let mut f = mem(&[at]);
        for ab in 0..6 { set(&mut f.data, at, 0, 2, PASS as usize, ab, 9); }
        let (_g, mut ml) = geteilt(f);
        assert!(ml.takt(0.0).is_none());
        let d = ml.jetzt_fertig(2.0).unwrap();
        assert!(matches!(ende_melden(d.clone(), false, false, true, &m), Some(Meldung::Abgebrochen(..))));
        m.ende = Some((0, 0));
        assert!(matches!(ende_melden(d.clone(), false, false, false, &m), Some(Meldung::Fertig(_))), "a real 0:0");
        // read into the last quarter of an hour, but FL27's clock still runs: lost, not over; left and started again: ours goes on
        (m.ende, m.laeuft) = (None, true);
        assert!(matches!(ende_melden(d.clone(), false, false, false, &m), Some(Meldung::Abgebrochen(..))));
        assert!(ende_melden(d, false, false, true, &m).is_none());
    }
    /// kuka205 26.12.: was the match taken as over before the goals fell? Half-time, the pause menu, replays or FL27 in the
    /// background only make the figures stand still, and that never ends it; nor does a new block after the break.
    #[test]
    fn stillstand_ist_kein_abpfiff() {
        let (a, b) = (0x2000 + 2 * SEITE + 0x4000, 0x2000 + 4 * SEITE + 0x8000);
        let mut f = mem(&[a]);
        f.data.resize(0x280000, 0);
        for ab in 0..3 { set(&mut f.data, a, 0, 2, PASS as usize, ab, 9); }
        let (g, mut ml) = mit_zeiger_geteilt(f, a);
        for i in 0..600 { assert!(ml.takt(i as f64 * 2.0).is_none() && ml.live() == Some((0, 0))); }
        // FL27 lays the block out anew for the second half and the figures go on there
        {
            let mut g = g.lock().unwrap();
            let halb = 2 * SEITE + 0x4000;
            g.0.data.copy_within(a..a + SEITE + 40 * REC, a + halb);
            assert_eq!(a + halb, b);
            leeren(&mut g.0.data, a);
            let r = zeiger_auf(&g.0, b);
            g.1.last_mut().unwrap().1 = r;
        }
        assert!(ml.takt(1202.0).is_none() && ml.live() == Some((0, 0)));
        { let d = &mut g.lock().unwrap().0.data; for ab in 3..6 { set(d, b, 0, 2, PASS as usize, ab, 9); } set(d, b, 0, 9, GOAL as usize, 5, 3); set(d, b, 1, 9, GOAL as usize, 5, 2); }
        assert!(ml.takt(1204.0).is_none());
        assert!(matches!(ml.jetzt_fertig(1204.0).and_then(|d| ende_melden(d, false, true, false, &ohne())), Some(Meldung::Fertig(d)) if (d.hg, d.ag) == (3, 2)));
    }

    /// Mac/CrossOver (live reading off): one reading after the final whistle books the match; subs from the sections.
    #[test]
    fn nur_nach_dem_spiel_gelesen() {
        let mut f = mem(&[0x2000]);
        let at = 0x2000;
        for pl in 0..11 { for side in 0..2 { for ab in 0..6 { if !(side == 0 && pl == 6 && ab >= 3) { set(&mut f.data, at, side, pl, LAUF as usize, ab, 1); } } } }
        for ab in 3..6 { set(&mut f.data, at, 0, 12, LAUF as usize, ab, 1); }
        set(&mut f.data, at, 0, 9, GOAL as usize, 4, 1);
        set(&mut f.data, at, 0, 2, PASS as usize, 0, 30);
        let mut ml = Mitlauf::new(Box::new(move || Ok(Some(Box::new(Fake { base: f.base, data: f.data.clone(), alive: true }) as Box<dyn Mem>))), Box::new(|_| 7));
        assert!(ml.takt(500.0).is_none(), "one reading, no match closed yet");
        let d = ml.jetzt_fertig(500.0).expect("the match read after the whistle");
        assert_eq!((d.hg, d.ag), (1, 0));
        let sub = d.ev.iter().find(|e| matches!(e.art, EvArt::Wechsel { .. })).expect("the sub from the sections");
        assert_eq!((sub.pid, sub.art.clone(), sub.min), (1012, EvArt::Wechsel { raus: None }, 53));
    }

    /// evoweb 27.12.: live reading off, FL27 is back at the side selection and has dropped the figures. The module's file
    /// still has the final score; it goes into the entry by hand, and only when it is surely our match and over.
    #[test]
    fn ohne_live_endstand_vom_modul() {
        use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
        // the module's file step by step ("line of direktmatch.txt", period, minute, home, away), then the click
        let lauf = |name: &str, fl27: bool, alt: Option<Fake>, schritte: &[(&str, u32, u32, u32, u32)]| -> Vec<Meldung> {
            let flw = std::env::temp_dir().join(format!("calciom-nachspiel-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&flw).unwrap();
            let (stop, klick) = (AtomicBool::new(false), AtomicBool::new(false));
            let (tx, rx) = std::sync::mpsc::channel();
            let ml = Mitlauf::new(Box::new(move || Ok(fl27.then(|| Box::new(alt.as_ref().map_or(Fake { base: 0x10000, data: vec![0; 0x1000], alive: true }, |f| Fake { base: f.base, data: f.data.clone(), alive: true })) as Box<dyn Mem>))), Box::new(|_| 7));
            std::thread::scope(|s| {
                let (st, k, f) = (&stop, &klick, &flw);
                s.spawn(move || nach_dem_spiel(ml, &tx, st, k, std::time::Instant::now(), f, Some((377, 396))));
                rx.recv().unwrap(); // "not reading live": run alone, the first text loads the language files, longer than the wait
                std::thread::sleep(std::time::Duration::from_millis(100));
                for &(zeile, per, min, h, a) in schritte {
                    std::fs::write(flw.join("direktmatch.txt"), format!("{zeile}\r\n")).unwrap();
                    std::fs::write(flw.join("pesm_status.txt"), format!("periode={per}\r\nminute={min}\r\nsekunde=0\r\nheim_tore={h}\r\ngast_tore={a}\r\n")).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(2300));
                }
                klick.store(true, Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(1500));
                stop.store(true, Relaxed);
            });
            let _ = std::fs::remove_dir_all(&flw);
            rx.try_iter().collect()
        };
        let status = |m: &[Meldung], k: &str| matches!(m, [Meldung::Status(t)] if t == crate::inhalt::t(k));
        const UNSER: &str = "# benutzt: 377 396";
        std::thread::scope(|s| {
            s.spawn(|| { let m = lauf("ende", true, None, &[(UNSER, 1, 20, 0, 0), (UNSER, 3, 90, 3, 4)]); assert!(matches!(m[..], [Meldung::Modul(3, 4)]), "figures gone, final score from the module"); });
            s.spawn(|| { let m = lauf("zu", false, None, &[(UNSER, 2, 80, 3, 3), (UNSER, 3, 90, 3, 4)]); assert!(matches!(m[..], [Meldung::Modul(3, 4)]), "FL27 closed since"); });
            s.spawn(|| assert!(status(&lauf("mitten", true, None, &[(UNSER, 2, 60, 1, 0)]), "ui.pages.nicht_live_nichts"), "a score in between"));
            s.spawn(|| assert!(status(&lauf("davor", true, None, &[(UNSER, 3, 90, 2, 0)]), "ui.pages.nicht_live_nichts"), "never seen running: the match before"));
            s.spawn(|| assert!(status(&lauf("fremd", true, None, &[("377 396 0 1 10 menue", 2, 70, 2, 0), ("377 396 0 1 10 menue", 3, 90, 2, 0), (UNSER, 3, 90, 2, 0)]), "ui.pages.nicht_live_nichts"), "quick start: FL27 was still in the match before"));
            s.spawn(|| assert!(status(&lauf("andere", true, None, &[("# benutzt: 1 2", 2, 70, 2, 0), ("# benutzt: 1 2", 3, 90, 2, 0)]), "ui.pages.nicht_live_nichts"), "other teams"));
            s.spawn(|| assert!(status(&lauf("verl", true, None, &[(UNSER, 2, 89, 1, 1), (UNSER, 3, 90, 1, 1), (UNSER, 4, 100, 1, 1)]), "ui.pages.nicht_live_ueber_90"), "extra time: not the 1:1 after 90 minutes"));
            s.spawn(|| assert!(status(&lauf("weg", false, None, &[]), "ui.pages.nicht_live_kein_fl27"), "no FL27: a text of its own"));
            // figures still there: they book themselves as before, unless the module says something else
            let voll = || { let mut f = mem(&[0x2000]); for ab in 0..6 { set(&mut f.data, 0x2000, 0, 2, PASS as usize, ab, 9); } set(&mut f.data, 0x2000, 0, 9, GOAL as usize, 4, 1); f };
            s.spawn(move || { let m = lauf("gleich", true, Some(voll()), &[(UNSER, 1, 20, 0, 0), (UNSER, 3, 90, 1, 0)]); assert!(matches!(&m[..], [Meldung::Fertig(d)] if (d.hg, d.ag) == (1, 0))); });
            s.spawn(move || { let m = lauf("anders", true, Some(voll()), &[(UNSER, 1, 20, 0, 0), (UNSER, 3, 90, 2, 0)]); assert!(matches!(m[..], [Meldung::Modul(2, 0), Meldung::Abgebrochen(_, true)])); });
        });
    }

    /// Under Wine the search reads at most WINE_STUECK at once, the bytes are the same.
    #[test]
    fn schonend_in_stuecken() {
        struct Zaehler(Fake, Vec<usize>);
        impl Mem for Zaehler {
            fn regions(&mut self) -> Vec<(u64, u64)> { self.0.regions() }
            fn read(&mut self, a: u64, n: usize) -> Option<Vec<u8>> { self.1.push(n); self.0.read(a, n) }
            fn alive(&mut self) -> bool { true }
        }
        let mut f = mem(&[0x2000]);
        for (i, b) in f.data.iter_mut().enumerate() { *b = (i % 251) as u8; }
        let ganz = f.data.clone();
        let mut z = Zaehler(f, vec![]);
        let r = lesen_schonend(&mut z, 0x10000, ganz.len(), 0x80000, std::time::Duration::ZERO).unwrap();
        assert!(r == ganz && z.1 == vec![0x80000; 4], "{:?}", z.1);
        assert!(lesen_schonend(&mut z, 0x10000, ganz.len() + 1, 0x80000, std::time::Duration::ZERO).is_none(), "a piece past the end: nothing");
        assert_eq!((suche_s(false), suche_s(true)), (SUCHE_S, 90.0));
    }

    #[test]
    fn no_rights_is_a_message() {
        let mut ml = Mitlauf::new(Box::new(|| Err("Speicherzugriff nicht freigeschaltet".into())), Box::new(|_| 0));
        assert!(ml.jetzt_fertig(0.0).is_none(), "nothing read, nothing to confirm");
        assert!(ml.takt(0.0).is_none());
        assert!(ml.fehler.as_deref().unwrap().contains("nicht freigeschaltet"));
    }

    /// Discord 24.11.: the set-piece takers from CalcioM land in PlayerAssignment.bin, one player per flag, other teams untouched.
    #[test]
    fn schuetzen_in_player_assignment() {
        let mut a = vec![Asg { nr: 1, pid: 10, team: 5, k: 0x3f << 16 }, Asg { nr: 2, pid: 11, team: 5, k: 3 }, Asg { nr: 3, pid: 20, team: 6, k: 0x3f << 16 }];
        schuetzen_setzen(&mut a, 5, [Some(11), None, Some(11), Some(99)]);
        assert_eq!((a[1].k >> 16) & 0x3f, 0b010011, "free kicks and penalty to 11");
        assert_eq!((a[0].k >> 16) & 0x3f, 0b101100, "10 keeps corners and captain (99 is not in the team)");
        assert_eq!(a[1].k & 0x7f, 3, "shirt number untouched");
        assert_eq!(a[2].k >> 16, 0x3f, "other team untouched");
    }
    #[test]
    fn pesdb_lineup_transfer() {
        let a0 = vec![Asg { nr: 1, pid: 10, team: 5, k: (0 << 10) | 0 }, Asg { nr: 2, pid: 11, team: 5, k: (1 << 10) | 8 }, Asg { nr: 3, pid: 12, team: 5, k: (2 << 10) | 9 | 0x10000 }, Asg { nr: 4, pid: 20, team: 6, k: 0 }];
        let raw = pack(*b"\x01\x02\x03WESYS", &asg_bytes(&a0));
        let (h, d) = unpack(&raw).unwrap();
        assert_eq!(asg_parse(&d), a0);
        assert_eq!(pack(h, &d), raw);
        let mut a = a0.clone();
        set_lineup(&mut a, 5, &[12, 10]).unwrap();
        assert_eq!((a[2].platz(), a[0].platz(), a[1].platz()), (0, 1, 2));
        assert_eq!((a[2].nummer(), a[2].k & 0x10000), (10, 0x10000)); // numbers and flags stay
        let before = a.clone();
        assert!(set_lineup(&mut a, 5, &[20]).is_err());
        assert!(set_lineup(&mut a, 5, &[10, 10]).is_err());
        assert_eq!(a, before);
        transfer(&mut a, 12, 5, 6, 0).unwrap();
        assert_eq!(a.iter().find(|x| x.pid == 12).unwrap().k & SCHUETZEN_MASK, 0, "the flags stay at the old club");
        transfer(&mut a, 12, 6, 5, 10).unwrap();
        transfer(&mut a, 11, 5, 6, 1).unwrap();             // number 1 is taken at team 6 -> first free is 2
        let x = a.iter().find(|x| x.pid == 11).unwrap();
        assert_eq!((x.team, x.nummer(), x.platz()), (6, 2, 1));
        transfer(&mut a, 99, 0, 6, 7).unwrap();
        assert_eq!(a.last().unwrap().nr, 5);
        transfer(&mut a, 99, 6, 0, 0).unwrap();
        assert!(a.iter().all(|x| x.pid != 99));
        let clubs: HashSet<u32> = [5, 6].into();
        assert_eq!(team_majority(&a, &[10, 12, 11], &clubs), 5);
    }

    #[test]
    fn welt_ueber_der_karriere_wird_verschoben() {
        // Fabian 22.11.: the world above the career and a second career active - the world's database won, Bischof was missing
        let ini = "[sider]\r\n\tcpk.root = \".\\livecpk\\_FL26Megapack\"\r\n\tcpk.root = \".\\livecpk\\CalcioM_DirectMatch\"\r\n\tcpk.root = \".\\livecpk\\PESMSunderlandAFC01\"\r\n\tcpk.root = \".\\livecpk\\PESMBayernMunchen01\"\r\n\tcpk.root = \".\\livecpk\\boot-root\"\r\n";
        let neu = sider_ini_einrichten(ini, "PESMSunderlandAFC01", "_FL26Megapack", &["PESMBayernMünchen01".into()], true).unwrap();
        let aktiv: Vec<&str> = neu.split("\r\n").filter(|l| l.trim_start().starts_with("cpk.root")).collect();
        assert!(aktiv[0].contains("CalcioM_DirectMatch") && aktiv[1].contains("PESMSunderlandAFC01") && aktiv[2].contains("_FL26Megapack"), "{neu}");
        assert!(!aktiv.iter().any(|l| l.contains("PESMBayernMunchen01")), "andere Karriere aus: {neu}");
        assert_eq!(sider_ini_einrichten(&neu, "PESMSunderlandAFC01", "_FL26Megapack", &[], true).unwrap(), neu, "bleibt gleich");
    }
    /// The LivePatch module outside the game (match rules, first leg, competition, weather).
    #[test]
    fn livepatch_modul_selbsttest() {
        let Ok(o) = std::process::Command::new("luajit").arg("tools/livepatch_pruefen.lua").current_dir(env!("CARGO_MANIFEST_DIR")).output() else { return };
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    }
    /// Form arrows on Normal: the bytes the direct start writes for both teams.
    #[test]
    fn formpfeile_auf_normal_im_direktstart() {
        if std::process::Command::new("luajit").arg("-v").output().is_err() { return; }
        let lua = r#"
local wurzel = arg[1]
local function u32(x) return string.char(x % 256, math.floor(x / 256) % 256, math.floor(x / 65536) % 256, math.floor(x / 16777216) % 256) end
local function lies(p) local f = assert(io.open(p, "rb")) local t = f:read("*a") f:close() return (t:gsub("\r\n", "\n")) end
local d = lies(wurzel .. "/direktmatch/calciom_direktmatch.lua")
local von = d:find("local function regel_code", 1, true)
local bis = select(2, d:find("\nend\n", von, true))
memory = { pack = function(_, x) return u32(x) end }
REGELN = {}
local code = assert(loadstring(d:sub(von, bis) .. " return regel_code(true)"))()
for _, o in ipairs({ 0x130, 0x134 }) do assert(code:find("\xc7\x80" .. u32(0x35960 + o) .. u32(2), 1, true), "direct start") end
for _, o in ipairs({ 0x130a7, 0x130a8 }) do assert(code:find("\xc6\x80" .. u32(o) .. "\2", 1, true), "remembered settings") end
"#;
        let d = std::env::temp_dir().join(format!("calciom-formpfeile-{}.lua", std::process::id()));
        std::fs::write(&d, lua).unwrap();
        let o = std::process::Command::new("luajit").arg(&d).arg(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fl27")).output().unwrap();
        let _ = std::fs::remove_file(&d);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    }
    /// FL27's matchday squad size (28.12.): written only with the switch file and only over a value that can be one.
    #[test]
    fn kadergroesse_nur_mit_schalter_und_plausibel() {
        if std::process::Command::new("luajit").arg("-v").output().is_err() { return; }
        let lua = r#"
local f = assert(io.open(arg[1] .. "/direktmatch/calciom_direktmatch.lua", "rb"))
local d = f:read("*a"):gsub("\r\n", "\n")
f:close()
local von = assert(d:find("local kader_an, kader_letzt", 1, true))
local bis = select(2, d:find("\nend\n", von, true))
local mem, zeilen = {}, {}
ffi = { cast = function(_, a) return setmetatable({}, { __index = function(_, i) return mem[a + i] or 0 end, __newindex = function(_, i, v) mem[a + i] = v end }) end }
log = function(z) zeilen[#zeilen + 1] = z end
REGELN = {}
local schalter = assert(loadstring(d:sub(von, bis) .. " return function(x) kader_an = x end"))()
local S, G = 0x20000 + 0x35960 + 0x33, 0x20000 + 0x130a4 + 9
local function lauf(an, bk, s, g, darf, soll_s, soll_g)
    mem[0x143705e10], mem[0x10050] = 0x10000, 0x20000
    mem[S], mem[G], REGELN.bk = s, g, bk
    mem[0x20000 + 0x35960 + 0x138 + 0x690 + 0x426] = 128 + 17
    for j = 0, 22 do mem[0x20000 + 0x35960 + 0x138 + 0x690 + 0x14c + j * 2 + 1] = 5 end
    schalter(an)
    kader({ tournament_id = 65535 }, "x", darf)
    assert(mem[S] == soll_s and mem[G] == soll_g, string.format("%s %s: %s %s", tostring(an), tostring(bk), mem[S], mem[G]))
end
lauf(false, 20, 18, 18, true, 18, 18)
lauf(true, 20, 18, 18, false, 18, 18)
lauf(true, 20, 18, 18, true, 20, 20)
lauf(true, 20, 0, 18, true, 0, 20)
lauf(true, 20, 24, 11, true, 24, 11)
lauf(true, 40, 18, 18, true, 18, 18)
lauf(true, nil, 18, 18, true, 18, 18)
assert(#zeilen == 7 and zeilen[3]:find("S+0x33=18 gemerkt=18", 1, true) and zeilen[3]:find("CalcioM=20", 1, true), "old values in the log")
assert(zeilen[3]:find("Heim 0/0 Gast 17/", 1, true), "what the screen has of the away side: " .. zeilen[3])
kader({ tournament_id = 65535 }, "x", true)
assert(#zeilen == 7, "the same line only once")
mem = {}
kader({}, "x", true)
assert(next(mem) == nil and #zeilen == 7, "no match setup yet")
-- the LivePatch: how many players a squad has, only with the switch and only when the byte is that count in most teams
f = assert(io.open(arg[1] .. "/livepatch/pesm-livepatch.lua", "rb"))
d = f:read("*a"):gsub("\r\n", "\n")
f:close()
von = assert(d:find("local function kaderzahl", 1, true))
bis = select(2, d:find("\nend\n", von, true))
local neu = {}
memory = { write = function(a, b) neu[a] = b end }
local zahl = assert(loadstring(d:sub(von, bis) .. " return kaderzahl"))()
local teams = { { 1, 128 + 17, 17, 23 }, { 2, 25, 25, 25 }, { 3, 21, 30, 20 }, { 4, 25, 25, 9 }, { 5, 25, 25, 41 } }
assert(zahl(teams, false):find("4 of 5 teams, differs from the new squad in 4", 1, true) and next(neu) == nil, "switched off")
zahl(teams, true)
assert(neu[1] == string.char(128 + 23) and neu[3] == string.char(20) and not neu[2] and not neu[4] and not neu[5], "the flag above the count stays")
neu = {}
zahl({ { 1, 3, 17, 23 }, { 2, 25, 25, 26 } }, true)
assert(next(neu) == nil, "not that field")
"#;
        let d = std::env::temp_dir().join(format!("calciom-kadergroesse-{}.lua", std::process::id()));
        std::fs::write(&d, lua).unwrap();
        let o = std::process::Command::new("luajit").arg(&d).arg(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fl27")).output().unwrap();
        let _ = std::fs::remove_file(&d);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    }
    #[test]
    fn luajit_ext_wird_eingeschaltet() {
        // Discord 18.12.: luajit.ext.enabled = 0 - no ffi in the Lua modules, empty local match screen, crash at kick-off
        let roots = "\tcpk.root = \".\\livecpk\\CalcioM_DirectMatch\"\r\n\tcpk.root = \".\\livecpk\\PESMChelseaFC01\"\r\n\tcpk.root = \".\\livecpk\\_FL26MyWorld\"\r\n";
        let ini = |lua: &str| format!("[sider]\r\n{roots}\tlua.enabled = 1\r\n{lua}\tlua.module = \"calciom_direktmatch.lua\"\r\n");
        let ein = |t: &str| sider_ini_einrichten(t, "PESMChelseaFC01", WELT_ROOT, &[], true).unwrap();
        let gut = ini("\tluajit.ext.enabled = 1\r\n");
        assert_eq!(ein(&gut), gut, "schon 1 bleibt byte-gleich");
        assert_eq!(ein(&ini("\tluajit.ext.enabled  =  0\r\n")), ini("\tluajit.ext.enabled  =  1\r\n"));
        assert_eq!(ein(&ini("\t;luajit.ext.enabled = 0\r\n")), gut, "auskommentiert wird eingeschaltet");
        assert_eq!(ein(&ini("\t; luajit.ext.enabled = 1\r\n\tluajit.ext.enabled = 0\r\n")), ini("\t; luajit.ext.enabled = 1\r\n\tluajit.ext.enabled = 1\r\n"), "die aktive Zeile zählt");
        assert_eq!(ein(&ini("")), gut, "fehlend: direkt unter lua.enabled");
        let ohne_enabled = gut.replace("\tlua.enabled = 1\r\n", "");
        assert_eq!(ein(&ohne_enabled.replace("\tluajit.ext.enabled = 1\r\n", "").replace("\r\n", "\n")), ohne_enabled.replace("\r\n", "\n"), "ohne lua.enabled: vor dem ersten lua.module, \\n bleibt");
        assert_eq!(ein(roots), roots, "ohne Lua-Zeilen bleibt alles");
        // after the match the line stays
        assert_eq!(sider_ini_ohne_calciom(&gut, "PESMChelseaFC01").matches("\tluajit.ext.enabled = 1\r\n").count(), 1);
    }
    /// Reddit 14.12.: a place outside its code's zone is moved to its edge (3-5-2: the outer centre-backs at width 73
    /// and 30); the board formations themselves are checked in taktik.rs.
    #[test]
    fn formationen_in_den_zonen() {
        assert_eq!(platz_aus_lage(1, 0.72, 0.2), (1, 11, 73));
        assert_eq!(platz_aus_lage(1, 0.28, 0.2), (1, 11, 30));
        assert_eq!(in_zone((3, 16, 92)), (3, 15, 92), "full-back no deeper than 15");
        assert_eq!(in_zone((10, 33, 88)), (10, 35, 88), "winger no lower than 35");
        assert_eq!(in_zone((5, 20, 64)), (5, 20, 64), "inside: unchanged");
    }
    #[test]
    fn formation_schreiben_und_elf_einsortieren() {
        // the eleven onto the places of a 4-2-1-3 by their positions
        let codes = [0u8, 1, 1, 3, 2, 4, 4, 8, 10, 9, 12];
        let elf = [(12u8, 11), (0, 1), (2, 5), (3, 4), (1, 2), (1, 3), (4, 6), (5, 7), (8, 8), (9, 10), (10, 9)];
        let o = nach_formation(&codes, &elf);
        assert_eq!(formation_name(&[(0, 3, 52), (1, 10, 63), (1, 10, 41), (3, 12, 89), (2, 12, 15), (4, 18, 64), (4, 18, 40), (8, 28, 53), (10, 37, 88), (9, 37, 16), (12, 43, 52)]), "4-2-1-3", "wie im Spiel");
        assert_eq!(o[0], 1, "Torwart auf Platz 0");
        assert_eq!(o[10], 11, "Mittelstürmer vorn");
        assert_eq!(o[4], 5, "Linksverteidiger links");
        assert!(o[5] == 6 || o[6] == 6 || o[6] == 7 || o[5] == 7, "Sechser im Mittelfeld");
        // own places in the order of the world's data: RB after the centre-backs, RM after the central midfield
        let mut f442 = vec![(0u8, 3u8, 52u8, 1u32), (3, 12, 88, 2), (1, 10, 64, 3), (1, 10, 40, 4), (2, 12, 16, 5), (7, 28, 88, 6), (5, 26, 64, 7), (5, 26, 40, 8), (6, 28, 16, 9), (12, 43, 64, 10), (12, 43, 40, 11)];
        formation_ordnen(&mut f442);
        assert_eq!(f442.iter().map(|x| x.3).collect::<Vec<_>>(), vec![1, 3, 4, 2, 5, 7, 8, 6, 9, 10, 11]);
        // a formation written into a copy of the world reads back the same
        let welt = sider().join("livecpk/_FL26MyWorld/common/etc/pesdb");
        if !welt.join("TacticsFormation.bin").exists() { return; }
        let d = std::env::temp_dir().join(format!("calciom-formation-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for n in ["Tactics.bin", "TacticsFormation.bin"] { std::fs::copy(welt.join(n), d.join(n)).unwrap(); }
        let p442: Vec<(u8, u8, u8)> = vec![(0, 3, 52), (3, 12, 89), (1, 10, 63), (1, 10, 41), (2, 12, 15), (7, 30, 87), (5, 20, 64), (5, 20, 40), (6, 30, 18), (12, 43, 66), (12, 43, 38)];
        assert!(formation_schreiben(&d, 102, &p442).unwrap());
        assert_eq!(formation_codes(&d, 102).unwrap(), p442.iter().map(|x| x.0).collect::<Vec<_>>());
        assert!(!formation_schreiben(&d, 102, &p442).unwrap(), "zweites Mal unverändert");
        // sliders: compactness 2 and line 8 in the game = half-bytes 1 and 7
        assert!(regler_schreiben(&d, 102, Some(2), None, Some(8)).unwrap());
        let (_, t) = unpack(&std::fs::read(d.join("Tactics.bin")).unwrap()).unwrap();
        let o = (0..t.len() / 12).map(|i| i * 12).find(|&o| le32(&t, o + 4) == 102).unwrap();
        let v = le32(&t, o + 8);
        assert_eq!((v & 15, (v >> 8) & 15), (1, 7));
        // switches: counter (25 = 0), long (30 = 0), centre (28 = 1), flexible (23 = 1), all-out defence (29 = 1),
        // wide (27 = 1), conservative (26 = 1); sliders untouched
        let t = [0, 0, 1, 1, 1, 1, 1];
        assert!(schalter_schreiben(&d, 102, t).unwrap());
        let (_, tb) = unpack(&std::fs::read(d.join("Tactics.bin")).unwrap()).unwrap();
        let w = le32(&tb, o + 8);
        assert_eq!([25, 30, 28, 23, 29, 27, 26].map(|b| (w >> b) & 1), [0, 0, 1, 1, 1, 1, 1]);
        assert_eq!(w & 0xfff, v & 0xfff, "sliders stay");
        assert!(!schalter_schreiben(&d, 102, t).unwrap(), "second time unchanged");
        // and back to the world's own plan, the formation kept
        assert!(plan_zurueck(&d, &welt, 102).unwrap());
        let (_, tb) = unpack(&std::fs::read(d.join("Tactics.bin")).unwrap()).unwrap();
        let (_, tw) = unpack(&std::fs::read(welt.join("Tactics.bin")).unwrap()).unwrap();
        assert_eq!(tb, tw, "only the plan differed");
        assert!(!plan_zurueck(&d, &welt, 102).unwrap(), "second time unchanged");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn plan_a_auch_wenn_plan_b_vorne_steht() {
        // Discord StephoSlash 20.12. (GigaPack, Spartak Pleven): Plan B (bit 24) first in the file, Plan A second. Formation,
        // sliders and switches go into Plan A, Plan B stays; a team without records gets two (copies of team 3's)
        let d = std::env::temp_dir().join(format!("calciom-plan-a-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let mut t = vec![];
        for (k, team, v) in [(10u32, 3u32, 0x0000_0111u32), (11, 3, 0x0100_0222), (20, 7, 0x0100_0333), (21, 7, 0x0000_0444)] { for x in [k, team, v] { t.extend(x.to_le_bytes()); } }
        let mut f = vec![];
        for k in [10u32, 11, 20, 21] { for satz in 0..3u16 { for pl in 0..11u16 { f.extend(k.to_le_bytes()); f.extend((pl.min(12) as u32).to_le_bytes()); f.extend([10u8, 52]); f.extend((satz << 4 | pl).to_le_bytes()); } } }
        let kopf = [0, 0, 1, b'W', b'E', b'S', b'Y', b'S'];
        std::fs::write(d.join("Tactics.bin"), pack(kopf, &t)).unwrap();
        std::fs::write(d.join("TacticsFormation.bin"), pack(kopf, &f)).unwrap();
        let p433: Vec<(u8, u8, u8)> = [(0, 3, 52), (1, 10, 40), (1, 10, 64), (3, 12, 90), (2, 12, 14), (4, 20, 52), (5, 26, 36), (5, 26, 68), (10, 40, 88), (9, 40, 16), (12, 44, 52)].to_vec();
        assert!(formation_schreiben(&d, 7, &p433).unwrap());
        let (_, fb) = unpack(&std::fs::read(d.join("TacticsFormation.bin")).unwrap()).unwrap();
        assert_eq!(formation_aus(&fb, 21).unwrap(), p433.iter().map(|&p| in_zone(p)).collect::<Vec<_>>(), "Plan A (21) has the 4-3-3");
        assert_eq!(formation_aus(&fb, 20), formation_aus(&f, 20), "Plan B (20) untouched");
        assert_eq!(formation_satz(&d, 7, 0), formation_aus(&fb, 21));
        assert_eq!(alle_formationen(&d)[&7][0], formation_aus(&fb, 21).unwrap());
        assert!(regler_schreiben(&d, 7, Some(9), None, None).unwrap());
        assert!(schalter_schreiben(&d, 7, [1, 1, 1, 1, 1, 1, 1]).unwrap());
        let (_, tb) = unpack(&std::fs::read(d.join("Tactics.bin")).unwrap()).unwrap();
        assert_eq!(le32(&tb, 32), 0x0100_0333, "Plan B sliders untouched");
        assert_eq!(le32(&tb, 44) & 0x00ff_ffff & !(1 << 23), 0x448, "Plan A sliders written");
        assert_eq!(le32(&tb, 44) >> 24 & 1, 0, "Plan A keeps its mark");
        // a club without any record (GigaPack: 38 clubs, Lippói KSE 71964)
        assert!(formation_schreiben(&d, 9, &p433).is_err());
        assert!(tactics_anlegen(&d, 9).unwrap());
        assert!(!tactics_anlegen(&d, 9).unwrap(), "only once");
        let (_, tc) = unpack(&std::fs::read(d.join("Tactics.bin")).unwrap()).unwrap();
        assert_eq!(&tc[..tb.len()], &tb[..], "the old records stay");
        assert_eq!(((le32(&tc, 48), le32(&tc, 52), le32(&tc, 56)), (le32(&tc, 60), le32(&tc, 64), le32(&tc, 68))), ((22, 9, 0x0000_0111), (23, 9, 0x0100_0222)));
        assert!(formation_schreiben(&d, 9, &p433).unwrap());
        let (_, fc) = unpack(&std::fs::read(d.join("TacticsFormation.bin")).unwrap()).unwrap();
        assert_eq!(fc.len(), f.len() + 2 * 33 * 12);
        assert_eq!(formation_aus(&fc, 22).unwrap(), p433.iter().map(|&p| in_zone(p)).collect::<Vec<_>>());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The same on GigaPack's real files (read only, the writes go to a temp copy):
    /// cargo test --release plan_a_im_gigapack -- --ignored
    #[test]
    #[ignore]
    fn plan_a_im_gigapack() {
        let welt = sider().join("livecpk/_FL26Megapack/common/etc/pesdb");
        let d = std::env::temp_dir().join(format!("calciom-gigapack-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for n in ["Tactics.bin", "TacticsFormation.bin"] { std::fs::copy(welt.join(n), d.join(n)).unwrap(); }
        let lesen = |n: &str| unpack(&std::fs::read(d.join(n)).unwrap()).unwrap().1;
        let (t0, f0) = (lesen("Tactics.bin"), lesen("TacticsFormation.bin"));
        let p433: Vec<(u8, u8, u8)> = [(0, 3, 52), (1, 10, 40), (1, 10, 64), (3, 12, 90), (2, 12, 14), (4, 20, 52), (5, 26, 36), (5, 26, 68), (10, 40, 88), (9, 40, 16), (12, 44, 52)].to_vec();
        assert!(formation_schreiben(&d, 73862, &p433).unwrap());
        let f1 = lesen("TacticsFormation.bin");
        assert_eq!(formation_aus(&f1, 38310).unwrap(), p433.iter().map(|&p| in_zone(p)).collect::<Vec<_>>(), "Plan A has the 4-3-3");
        let geaendert: std::collections::HashSet<u32> = f0.chunks_exact(12).zip(f1.chunks_exact(12)).filter(|(a, b)| a != b).map(|(a, _)| le32(a, 0)).collect();
        assert_eq!((f1.len(), geaendert), (f0.len(), [38310].into_iter().collect()), "only Plan A changed, Plan B (38309) and all other teams not");
        assert!(plan_orte(&t0, 71964).is_empty());
        assert!(tactics_anlegen(&d, 71964).unwrap());
        let (t2, f2) = (lesen("Tactics.bin"), lesen("TacticsFormation.bin"));
        assert_eq!((&t2[..t0.len()], &f2[..f1.len()]), (&t0[..], &f1[..]), "the old records stay");
        assert_eq!((t2.len() - t0.len(), f2.len() - f1.len()), (2 * 12, 2 * 33 * 12));
        assert_eq!(plan_orte(&t2, 71964).iter().map(|&o| le32(&t2, o + 8) >> 24 & 1).collect::<Vec<_>>(), [0, 1]);
        assert!(formation_schreiben(&d, 71964, &p433).unwrap());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn zweiter_satz() {
        // a team with two records, the second marked by bit 24: set 1 gets the plan, set 0 stays, and back again
        let d = std::env::temp_dir().join(format!("calciom-satz2-{}", std::process::id()));
        let o = d.join("original");
        std::fs::create_dir_all(&o).unwrap();
        let mut t = vec![];
        for (k, team, v) in [(1u32, 7u32, 0x0000_0555u32), (2, 7, 0x0100_0555), (3, 8, 0)] { for x in [k, team, v] { t.extend(x.to_le_bytes()); } }
        for p in [&d, &o] { std::fs::write(p.join("Tactics.bin"), pack([0, 0, 1, b'W', b'E', b'S', b'Y', b'S'], &t)).unwrap(); }
        assert!(regler_schreiben_satz(&d, 7, 1, Some(9), Some(2), Some(3)).unwrap());
        assert!(schalter_schreiben_satz(&d, 7, 1, [1, 1, 1, 1, 1, 1, 1]).unwrap());
        let (_, b) = unpack(&std::fs::read(d.join("Tactics.bin")).unwrap()).unwrap();
        assert_eq!(le32(&b, 8), 0x555, "set 0 untouched");
        let v = le32(&b, 20);
        assert_eq!((v & 15, v >> 4 & 15, v >> 8 & 15, v >> 24 & 1), (8, 1, 2, 1), "set 1 written, its mark kept");
        assert!([25, 30, 28, 23, 29, 27, 26].iter().all(|&x| v >> x & 1 == 1));
        assert!(plan_zurueck_satz(&d, &o, 7, 1).unwrap());
        assert_eq!(unpack(&std::fs::read(d.join("Tactics.bin")).unwrap()).unwrap().1, t);
        assert!(regler_schreiben_satz(&d, 9, 1, Some(1), None, None).is_err(), "unknown team");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fremde_welt_wird_abgeschaltet() {
        // a career on MyWorld while the Megapack line is active above it: the Megapack line goes out, MyWorld comes in below
        let ini = "[sider]\r\n\tcpk.root = \".\\livecpk\\_FL26Megapack\"\r\n\tcpk.root = \".\\livecpk\\CalcioM_DirectMatch\"\r\n\tcpk.root = \".\\livecpk\\PESMChelseaFC01\"\r\n\t#cpk.root = \".\\livecpk\\_FL26MyWorld\"\r\n";
        let neu = sider_ini_einrichten(ini, "PESMChelseaFC01", "_FL26MyWorld", &["_FL26Megapack".into()], true).unwrap();
        let aktiv: Vec<&str> = neu.split("\r\n").filter(|l| l.trim_start().starts_with("cpk.root")).collect();
        assert!(!aktiv.iter().any(|l| l.contains("_FL26Megapack")), "{neu}");
        let c = aktiv.iter().position(|l| l.contains("PESMChelseaFC01")).unwrap();
        let w = aktiv.iter().position(|l| l.contains("_FL26MyWorld")).unwrap();
        assert!(c < w, "{neu}");
    }

    #[test]
    fn wettbewerb_aus_den_karten() {
        // real lines of FL27's scoreboards map and Entrance.lua (24.11.)
        let sb = "\u{feff}# format: tournament_ID, scoreboard_path\r\n65535, Exhibición\\eFootball\r\n50, Germany\\Bundesliga\r\n#23, _FL26-27-Def\\_packs\\ENGC   # off\r\n11, _FL26Megapack\\A-League Men   # FL26 Mod Studio\r\n5, UEFA\\UEFA Europa League 21\\DAZN\r\n";
        let sb = karten_tids(sb, &["_FL26Megapack".into()]);
        assert!(sb.contains(&50) && sb.contains(&5) && !sb.contains(&23) && !sb.contains(&11), "{sb:?}");
        let ent = entrance_tids("\tif tid == 2 or tid == 1026 then\n\telseif tid == 23 then\n\t--elseif tid == 112 then\n");
        assert_eq!(ent, [2, 1026, 23].into_iter().collect());
        let k = [sb, ent];
        assert_eq!(turnier_waehlen(&[23, 17], &k), Some(23), "FA Cup keeps its walk-out, not the league look");
        assert_eq!(turnier_waehlen(&[186, 5, 2], &k), Some(5), "Conference League without a look: Europa League");
        assert_eq!(turnier_waehlen(&[11, 50], &k), Some(50), "2. Bundesliga on MyWorld: tid 11 is the Megapack's A-League");
        assert_eq!(turnier_waehlen(&[99], &k), Some(99));
        assert_eq!(turnier_waehlen(&[], &k), None);
    }

    #[test]
    fn presets_and_sider_ini() {
        let mut reg = vec![0u8; 2352 * 3];
        reg[2..4].copy_from_slice(&17u16.to_le_bytes()); reg[8] = 9;
        reg[2352 + 2..2352 + 4].copy_from_slice(&23u16.to_le_bytes()); reg[2352 + 8] = 9;
        reg[4704 + 2..4704 + 4].copy_from_slice(&50u16.to_le_bytes()); reg[4704 + 8] = 39;
        let t = turnier_ids(&unpack(&pack(*b"xyzWESYS", &reg)).unwrap().1);
        assert_eq!((t[&9], t[&39]), (17, 50));
        let mt = "#STADIUM\r\n396, 009, Stadium of Light, England\\Stadium of Light\t\t# Sunderland\r\n4071, 009, Vitality Stadium, England\\Dean Court  # B\r\n";
        assert_eq!(heimstadion(mt, 396).as_deref(), Some("England\\Stadium of Light"));
        // t2-ecom 26.11.: add-ons with a few pesdb files that an older version switched off come back on, worlds stay off
        let d = std::env::temp_dir().join(format!("calciom-zusatz-{}", std::process::id()));
        for (n, f) in [("boot-root", "Boots.bin"), ("_FL26Megapack", "Player.bin"), ("Mods", "Glove.bin")] { std::fs::create_dir_all(d.join("livecpk").join(n).join("common/etc/pesdb")).unwrap(); std::fs::write(d.join("livecpk").join(n).join("common/etc/pesdb").join(f), b"x").unwrap(); }
        let vorher = "\tcpk.root = \".\\livecpk\\boot-root\"\r\n\tcpk.root = \".\\livecpk\\_FL26Megapack\"\r\n\t;cpk.root = \".\\livecpk\\Mods\"";
        let jetzt = "\t;cpk.root = \".\\livecpk\\boot-root\"\r\n\t;cpk.root = \".\\livecpk\\_FL26Megapack\"\r\n\t;cpk.root = \".\\livecpk\\Mods\"";
        assert_eq!(zusaetze_wieder_an(jetzt, vorher, &d), "\tcpk.root = \".\\livecpk\\boot-root\"\r\n\t;cpk.root = \".\\livecpk\\_FL26Megapack\"\r\n\t;cpk.root = \".\\livecpk\\Mods\"");
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(heimstadion(mt, 1), None);
        let dir = std::env::temp_dir().join(format!("calciom-vorgaben-{}", std::process::id()));
        vorgaben_schreiben(&dir, Some(17), Some("rainy"), Some("nacht"), Some("England\\Stadium of Light")).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("flw/wetter.txt")).unwrap(), "wetter=rainy\r\ntageszeit=nacht\r\n");
        assert!(vorgaben_schreiben(&dir, None, Some("hagel"), None, None).is_err());
        // "spiel": weather.lua sets nothing for an unknown word, so FL27's own match menu decides (Fabian 3.12.)
        vorgaben_schreiben(&dir, None, Some("spiel"), Some("spiel"), None).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("flw/wetter.txt")).unwrap(), "wetter=spiel\r\ntageszeit=spiel\r\n");
        // the match rules for the LivePatch module (two legs): written with the presets, removed with them
        vorgaben_schreiben_mit(&dir, None, None, None, None, false, None, Some("verlaengerung=0\r\nelfmeter=0\r\nhinspiel=2:1\r\n".into())).unwrap();
        assert!(std::fs::read_to_string(dir.join("flw/spielregeln.txt")).unwrap().contains("hinspiel=2:1"));
        // spieltitel: the Competition.bin id as a second line, the tournament id stays first (CommonLib reads only that)
        vorgaben_schreiben_mit(&dir, Some(17), Some(42), None, None, false, None, None).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("flw/wettbewerb.txt")).unwrap(), "17\r\nspiel=42\r\n");
        vorgaben_schreiben(&dir, None, None, None, None).unwrap();
        // undo after the match: only what CalcioM wrote and nobody changed
        vorgaben_schreiben(&dir, Some(17), Some("rainy"), Some("nacht"), Some("England\\Stadium of Light")).unwrap();
        let gesetzt = vorgaben_merken(&dir);
        assert_eq!(gesetzt.len(), 3, "der Start setzt drei Dateien");
        assert_eq!(vorgaben_zuruecksetzen(&dir, &gesetzt).unwrap(), Vec::<String>::new());
        assert!(VORGABEN.iter().all(|n| !dir.join("flw").join(n).exists()), "Beenden entfernt genau diese");
        vorgaben_schreiben(&dir, Some(17), Some("rainy"), Some("nacht"), Some("England\\Stadium of Light")).unwrap();
        let gesetzt = vorgaben_merken(&dir);
        std::fs::write(dir.join("flw/stadion.txt"), "Deutschland\\Allianz Arena\r\n").unwrap();
        std::fs::write(dir.join("flw/fremd.txt"), "x").unwrap();
        assert_eq!(vorgaben_zuruecksetzen(&dir, &gesetzt).unwrap(), vec!["stadion.txt".to_string()], "eine fremd geänderte Datei bleibt");
        assert!(dir.join("flw/stadion.txt").exists() && dir.join("flw/fremd.txt").exists() && !dir.join("flw/wetter.txt").exists());
        let ini = "[cpk]\r\ncpk.root = \".\\livecpk\\PESM_Bayern\"\r\ncpk.root = \".\\livecpk\\_FL26Megapack\"\r\n";
        // after the match: as without CalcioM (career, direct start, our modules off; other mods untouched), twice the same
        let mit = "[sider]\r\n\tcpk.root = \".\\livecpk\\CalcioM_DirectMatch\"\r\n\tcpk.root = \".\\livecpk\\PESMBayern01\"\r\n\tcpk.root = \".\\livecpk\\_FL26Megapack\"\r\n\tlua.module = \"calciom_direktmatch.lua\"\r\n\tlua.module = \"pesm-livepatch.lua\"\r\n\tlua.module = \"calciom_ovrspielplan.lua\"\r\n\tlua.module = \"fl26match.lua\"\r\n";
        let ohne = sider_ini_ohne_calciom(mit, "PESMBayern01");
        assert_eq!(ohne, mit.replace("\tcpk.root = \".\\livecpk\\CalcioM", "\t;cpk.root = \".\\livecpk\\CalcioM").replace("\tcpk.root = \".\\livecpk\\PESMB", "\t;cpk.root = \".\\livecpk\\PESMB").replace("\tlua.module = \"calciom", "\t;lua.module = \"calciom").replace("\tlua.module = \"pesm-", "\t;lua.module = \"pesm-"));
        assert_eq!(sider_ini_ohne_calciom(&ohne, "PESMBayern01"), ohne);
        let aus = sider_ini_abschalten(ini, "PESM_Bayern");
        assert!(aus.contains(";cpk.root = \".\\livecpk\\PESM_Bayern\"") && aus.contains("\r\ncpk.root = \".\\livecpk\\_FL26Megapack\"") && aus.ends_with("\r\n"));
        assert!(sider_ini_einrichten(&aus, "PESM_Bayern", "_FL26Megapack", &[], false).unwrap().contains("\ncpk.root = \".\\livecpk\\PESM_Bayern\""), "der nächste Start schaltet sie wieder ein");
        vorgaben_schreiben(&dir, None, None, None, None).unwrap();
        assert!(!dir.join("flw/wettbewerb.txt").exists() && !dir.join("flw/stadion.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
        let ini = "[sider]\r\n\t;--- CalcioM Direktstart (Stufe 1) ---\r\n\tcpk.root = \".\\livecpk\\CalcioM_DirectMatch\"\r\n\tcpk.root = \".\\livecpk\\boot-root\"\r\n\t#cpk.root = \".\\livecpk\\_FL26MyWorld\"\r\n";
        let other = "\tcpk.root = \".\\livecpk\\PESMArsenalFC01\"\r\n";
        let ini2 = ini.replace("\tcpk.root = \".\\livecpk\\boot-root\"\r\n", &format!("{other}\tcpk.root = \".\\livecpk\\boot-root\"\r\n"));
        let neu = sider_ini_einrichten(&ini2, "PESMSunderlandAFC01", WELT_ROOT, &["PESMArsenalFC01".into()], true).unwrap();
        let lines: Vec<&str> = neu.split("\r\n").collect();
        assert_eq!(lines[3], "\tcpk.root = \".\\livecpk\\PESMSunderlandAFC01\"");
        assert_eq!(lines[4], "\t;cpk.root = \".\\livecpk\\PESMArsenalFC01\"");
        assert_eq!(lines[6], "\tcpk.root = \".\\livecpk\\_FL26MyWorld\"");
        assert!(neu.ends_with("\r\n") && !neu.replace("\r\n", "").contains('\n'));
        assert_eq!(sider_ini_einrichten(&neu, "PESMSunderlandAFC01", WELT_ROOT, &["PESMArsenalFC01".into()], true).unwrap(), neu); // stays byte-equal
        assert_eq!(sider_ini_rueckbau(&neu, "PESMSunderlandAFC01"), ini2.replace("#cpk.root", "cpk.root").replace("\tcpk.root = \".\\livecpk\\PESMArsenalFC01", "\t;cpk.root = \".\\livecpk\\PESMArsenalFC01"));
        // a misplaced own line moves up; a missing world line comes directly below the career line
        let ini3 = "\tcpk.root = \".\\livecpk\\boot-root\"\n\tcpk.root = \".\\livecpk\\PESMSunderlandAFC01\"\n";
        let n3 = sider_ini_einrichten(ini3, "PESMSunderlandAFC01", WELT_ROOT, &[], false).unwrap();
        assert_eq!(n3, "\tcpk.root = \".\\livecpk\\PESMSunderlandAFC01\"\n\tcpk.root = \".\\livecpk\\_FL26MyWorld\"\n\tcpk.root = \".\\livecpk\\boot-root\"\n");
        assert_eq!(cpk_name("Bayern München", Path::new("/nonexistent"), &[]), "CalcioMBayernMunchen01");
        assert_eq!(cpk_name("Bayern München", Path::new("/nonexistent"), &["CalcioMBayernMunchen01".into()]), "CalcioMBayernMunchen02");
        assert!(zeit().len() == 15);
    }

    /// Windows start: the launcher once, sider and the game directly only when no launcher can start them any more.
    #[test]
    fn windows_start_schritte() {
        use StartSchritt::*;
        let l = || StartLage { fl27: false, sider: false, launcher_offen: false, launcher_moeglich: false, zu_seit: None, seit: 0.0 };
        assert_eq!(start_schritt(&StartLage { launcher_moeglich: true, ..l() }), Launcher);
        assert_eq!(start_schritt(&StartLage { launcher_moeglich: true, launcher_offen: true, ..l() }), Warten, "one is open already: no second");
        assert_eq!(start_schritt(&StartLage { sider: true, launcher_offen: true, seit: 100.0, ..l() }), Warten, "an open launcher may still start the game");
        assert_eq!(start_schritt(&StartLage { launcher_offen: true, seit: LAUNCHER_OFFEN_MAX, zu_seit: Some(0.0), ..l() }), Aufgeben, "never beside an open launcher");
        assert_eq!(start_schritt(&StartLage { zu_seit: Some(LAUNCHER_NACHLAUF - 1.0), seit: 20.0, ..l() }), Warten);
        assert_eq!(start_schritt(&StartLage { zu_seit: Some(LAUNCHER_NACHLAUF), seit: 20.0, ..l() }), Direkt { sider: true }, "closed without FL27");
        assert_eq!(start_schritt(&StartLage { zu_seit: Some(LAUNCHER_NACHLAUF), sider: true, seit: 300.0, ..l() }), Direkt { sider: false }, "sider is there: only the game");
        assert_eq!(start_schritt(&l()), Direkt { sider: true }, "skipped, missing or not startable: at once");
        for launcher_offen in [false, true] { for launcher_moeglich in [false, true] { for seit in [0.0, 999.0] {
            assert_eq!(start_schritt(&StartLage { fl27: true, sider: true, launcher_offen, launcher_moeglich, zu_seit: Some(seit), seit }), Laeuft);
        } } }
    }
    #[test]
    fn start_order() {
        struct F { log: Vec<&'static str>, ok: bool, laeuft: bool, neustart: bool }
        impl Ablauf for F {
            fn erlaubt(&self) -> bool { self.ok }
            fn bestaetigt(&self) -> bool { true }
            fn speichern(&mut self) -> Result<(), String> { self.log.push("speichern"); Ok(()) }
            fn spiel_laeuft(&self) -> bool { self.laeuft }
            fn sicherung(&mut self) -> Result<(), String> { self.log.push("sicherung"); Ok(()) }
            fn vorbereiten(&mut self) -> Result<(), String> { self.log.push("vorbereiten"); Ok(()) }
            fn laden(&mut self) -> Result<(), String> { self.log.push("laden"); Ok(()) }
            fn konfiguration(&mut self) -> Result<(), String> { self.log.push("konfiguration"); Ok(()) }
            fn vorgaben(&mut self) -> Result<(), String> { self.log.push("vorgaben"); Ok(()) }
            fn start(&mut self) -> Result<(), String> { self.log.push("start"); Ok(()) }
            fn typen(&mut self) { self.log.push("typen"); }
            fn live_bereit(&mut self) -> Result<(), String> { self.log.push("live_bereit"); if self.neustart { Err("Bitte FL27 neu starten.".into()) } else { Ok(()) } }
            fn live_patch(&mut self) -> Result<(), String> { self.log.push("live_patch"); Ok(()) }
        }
        let mut f = F { log: vec![], ok: true, laeuft: false, neustart: false };
        match_starten(&mut f).unwrap();
        assert_eq!(f.log, ["speichern", "sicherung", "vorbereiten", "laden", "konfiguration", "vorgaben", "typen", "start"]);
        let mut f = F { log: vec![], ok: false, laeuft: false, neustart: false };
        assert!(match_starten(&mut f).is_err() && f.log.is_empty());
        let mut f = F { log: vec![], ok: true, laeuft: true, neustart: false };
        match_starten(&mut f).unwrap();
        assert_eq!(f.log, ["speichern", "live_bereit", "vorbereiten", "laden", "vorgaben", "typen", "live_patch"]);
        let mut f = F { log: vec![], ok: true, laeuft: true, neustart: true };
        assert!(match_starten(&mut f).unwrap_err().contains("neu starten") && f.log == ["speichern", "live_bereit"]);
    }
}

#[cfg(test)]
mod echt {
    use super::*;
    /// Read-only against the real world database, when it exists on this computer.
    #[test]
    fn real_pesdb() {
        let p = welt_ordner(&sider()).join("common/etc/pesdb");
        if !echte_welt(&p) { return; }
        let raw = std::fs::read(p.join("PlayerAssignment.bin")).unwrap();
        let (h, d) = unpack(&raw).unwrap();
        let a = asg_parse(&d);
        assert_eq!(asg_bytes(&a), d);
        assert_eq!(unpack(&pack(h, &d)).unwrap().1, d);
        let comps = competitions(&pesdb_datei(&p, "Competition.bin").unwrap());
        let t = turnier_ids(&pesdb_datei(&p, "CompetitionRegulation.bin").unwrap());
        let id = |n: &str| comps.iter().find(|c| c.1 == n).map(|c| c.0).unwrap();
        assert_eq!(t[&id("ENGLAND_D1_LEAGUE")], 17);
        assert_eq!(t[&id("GERMANY_D1_LEAGUE")], 50);
        assert_eq!(t[&id("UEFA_CHAMPIONS_LEAGUE")], 2);
        // places 0 are mostly keepers, the Sunderland squad has its players (spec §2.3, §7.3)
        let sq: Vec<&Asg> = a.iter().filter(|x| x.team == 396).collect();
        assert!(sq.len() >= 20 && sq.iter().any(|x| x.pid == 132157));
        let mt = std::fs::read_to_string(sider().join("content/stadiums/map_teams.txt")).unwrap_or_default();
        assert_eq!(heimstadion(&mt, 396).as_deref(), Some("England\\Stadium of Light"));
        eprintln!("{} assignments, {} competitions", a.len(), comps.len());
    }
}

#[cfg(test)]
mod pruefung_tests {
    use super::*;
    /// The slim backup copies only common/etc/pesdb (and sider.ini), the full one everything.
    #[test]
    fn schlanke_sicherung() {
        let t = std::env::temp_dir().join(format!("calciom-schlank-{}", std::process::id()));
        let welt = t.join("Welt");
        std::fs::create_dir_all(welt.join("common/etc/pesdb")).unwrap();
        std::fs::create_dir_all(welt.join("common/render/face")).unwrap();
        std::fs::write(welt.join("common/etc/pesdb/Player.bin"), b"db").unwrap();
        std::fs::write(welt.join("common/render/face/1.dds"), b"bild").unwrap();
        let s = t.join("sider");
        std::fs::create_dir_all(&s).unwrap();
        std::fs::write(s.join("sider.ini"), b"x").unwrap();
        let mut files = vec![];
        copy_dir(&welt, &t.join("k/Welt"), &mut files, Path::new("common/etc/pesdb")).unwrap();
        assert!(t.join("k/Welt/common/etc/pesdb/Player.bin").exists() && !t.join("k/Welt/common/render").exists());
        assert_eq!(files, vec![PathBuf::from("common/etc/pesdb/Player.bin")]);
        let _ = std::fs::remove_dir_all(&t);
    }
    #[test]
    fn original_pruefen_mit_stempel() {
        let k = std::env::temp_dir().join(format!("pesm-original-{}", std::process::id()));
        let o = k.join("original");
        std::fs::create_dir_all(&o).unwrap();
        std::fs::write(o.join("a.bin"), b"abc").unwrap();
        let list = serde_json::json!({"a.bin": sha256_hex(b"abc")});
        std::fs::write(o.join("inhalt.json"), list.to_string()).unwrap();
        assert!(original_pruefen(&k).is_ok());
        assert!(o.join("geprueft.stamp").exists(), "the full pass leaves its stamp");
        // with the stamp only existence counts; a missing file is still caught
        std::fs::write(o.join("a.bin"), b"xyz").unwrap();
        assert!(original_pruefen(&k).is_ok());
        std::fs::remove_file(o.join("a.bin")).unwrap();
        assert!(original_pruefen(&k).is_err());
        // without the stamp the hashes count again
        std::fs::write(o.join("a.bin"), b"xyz").unwrap();
        std::fs::remove_file(o.join("geprueft.stamp")).unwrap();
        assert!(original_pruefen(&k).is_err());
        let _ = std::fs::remove_dir_all(&k);
    }
}
#[cfg(test)]
mod anweisungen_forschung {
    use super::*;
    /// Research (Fabian 23.11.: individual instructions): which bits of Tactics.bin and TacticsFormation.bin vary.
    /// cargo test --release anweisungen_forschung -- --ignored --nocapture
    #[test]
    #[ignore]
    fn bits_zeigen() {
        let pesdb = sider().join("livecpk/_FL26-27-Def/common/etc/pesdb");
        let (_, t) = unpack(&std::fs::read(pesdb.join("Tactics.bin")).unwrap()).unwrap();
        let (_, f) = unpack(&std::fs::read(pesdb.join("TacticsFormation.bin")).unwrap()).unwrap();
        eprintln!("Tactics {} bytes ({} records), Formation {} bytes ({} records)", t.len(), t.len() / 12, f.len(), f.len() / 12);
        let mut bits = [0u32; 32];
        for o in (0..t.len() / 12).map(|i| i * 12) { let v = le32(&t, o + 8); for b in 0..32 { if v >> b & 1 == 1 { bits[b] += 1; } } }
        eprintln!("Tactics u32@8 bit set counts: {bits:?}");
        let mut b4 = [0u32; 32]; let mut b10 = [0u32; 16];
        for o in (0..f.len() / 12).map(|i| i * 12) {
            let v = le32(&f, o + 4); for b in 0..32 { if v >> b & 1 == 1 { b4[b] += 1; } }
            let w = u16::from_le_bytes([f[o + 10], f[o + 11]]); for b in 0..16 { if w >> b & 1 == 1 { b10[b] += 1; } }
        }
        eprintln!("Formation u32@4 bits: {b4:?}");
        eprintln!("Formation u16@10 bits: {b10:?}");
        // the first team's records in full
        let team = le32(&t, 4);
        for o in (0..t.len() / 12).map(|i| i * 12).filter(|&o| le32(&t, o + 4) == team) {
            let k = le32(&t, o);
            eprintln!("team {team} key {k} sliders {:032b}", le32(&t, o + 8));
            for p in (0..f.len() / 12).map(|i| i * 12).filter(|&p| le32(&f, p) == k) { eprintln!("  {:02x?}", &f[p..p + 12]); }
        }
    }
}

#[cfg(test)]
mod ligen_tests {
    use super::*;
    /// CompetitionEntry.bin with these (team, competition id) records; record number and place count up.
    fn datei(name: &str, v: &[(u32, u16)]) -> (PathBuf, Vec<u8>) {
        let d = std::env::temp_dir().join(format!("calciom-ligen-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let b: Vec<u8> = v.iter().enumerate().flat_map(|(i, &(t, c))| {
            let mut r = t.to_le_bytes().to_vec();
            r.extend((7000 + i as u32).to_le_bytes());
            r.extend([c as u8, i as u8 + 1, 0, (c >> 8) as u8]);
            r
        }).collect();
        std::fs::write(d.join("CompetitionEntry.bin"), pack(*b"\0\0\x01WESYS", &b)).unwrap();
        (d, b)
    }
    fn lesen(d: &Path) -> Vec<u8> { pesdb_datei(d, "CompetitionEntry.bin").unwrap() }
    fn teams(b: &[u8]) -> Vec<u32> { b.chunks_exact(12).map(|r| le32(r, 0)).collect() }
    fn liga(n: &str, cid: u16, t: &[u32]) -> (String, Option<u16>, Vec<u32>) { (n.into(), Some(cid), t.to_vec()) }
    /// Premier League 9, Championship 66, a third league with a 16-bit id, a cup (5) in between.
    const START: [(u32, u16); 11] = [(1, 9), (2, 9), (3, 9), (1, 5), (11, 66), (11, 5), (12, 66), (13, 66), (21, 300), (22, 300), (3, 5)];

    #[test]
    fn auf_und_abstieg_getauscht_pokal_bleibt() {
        let (d, vor) = datei("tausch", &START);
        // 2 and 3 down, 11 and 12 up; 13 down to the third league, 22 up
        let l = [liga("A", 9, &[1, 11, 12]), liga("B", 66, &[2, 3, 22]), liga("C", 300, &[21, 13])];
        assert_eq!(ligen_schreiben(&d, &l).unwrap(), vec![2, 3, 11, 12, 13, 22]);
        let nach = lesen(&d);
        // only team ids changed: record number, place and league id of every record stay
        assert!(vor.chunks_exact(12).zip(nach.chunks_exact(12)).all(|(a, b)| a[4..] == b[4..]) && vor.len() == nach.len());
        let t = teams(&nach);
        assert_eq!((t[0], t[3], t[5], t[8], t[10]), (1, 1, 11, 21, 3), "stayers and cup records untouched");
        for (_, cid, soll) in &l {
            let mut ist: Vec<u32> = nach.chunks_exact(12).filter(|r| Some(r[8] as u16 | (r[11] as u16) << 8) == *cid).map(|r| le32(r, 0)).collect();
            let mut soll = soll.clone();
            ist.sort(); soll.sort();
            assert_eq!(ist, soll);
        }
        // a second run writes nothing
        let zeit = std::fs::metadata(d.join("CompetitionEntry.bin")).unwrap().modified().unwrap();
        assert!(ligen_schreiben(&d, &l).unwrap().is_empty());
        assert_eq!(std::fs::metadata(d.join("CompetitionEntry.bin")).unwrap().modified().unwrap(), zeit);
        let _ = std::fs::remove_dir_all(&d);
    }
    /// Three regional moves in a ring: nobody swaps directly with his counterpart.
    #[test]
    fn ring_ueber_drei_ligen() {
        let (d, _) = datei("ring", &START);
        ligen_schreiben(&d, &[liga("A", 9, &[1, 2, 21]), liga("B", 66, &[3, 12, 13]), liga("C", 300, &[11, 22])]).unwrap();
        assert_eq!(teams(&lesen(&d)), [1, 2, 21, 1, 3, 11, 12, 13, 11, 22, 3]);
        let _ = std::fs::remove_dir_all(&d);
    }
    /// C has a club too many (or no id): it is left out, its clubs stay where they were, A and B still swap.
    #[test]
    fn unpassende_liga_ausgelassen_kein_klub_doppelt() {
        for c in [liga("C", 300, &[21, 13, 99]), ("C".into(), None, vec![21, 13])] {
            let (d, vor) = datei("aus", &START);
            ligen_schreiben(&d, &[liga("A", 9, &[1, 2, 11]), liga("B", 66, &[3, 12, 22]), c]).unwrap();
            let t = teams(&lesen(&d));
            assert_eq!(t, [1, 2, 11, 1, 3, 11, 12, 13, 21, 22, 3], "13 and 22 wait for league C");
            assert_eq!(vor.len() / 12, t.len());
            let _ = std::fs::remove_dir_all(&d);
        }
    }
}

#[cfg(test)]
mod karrieren_windows_test {
    use super::*;
    #[test]
    fn neueste_alte_karrieren_ziehen_um() {
        let t = std::env::temp_dir().join(format!("calciom-kw-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let (a, b, d) = (t.join("calciom-v1.0.0/.local/share/calciom/karrieren"), t.join("calciom-v0.9.0/.local/share/calciom/karrieren"), t.join("appdata/calciom"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("Alt.json"), "{}").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(a.join("Neu.json"), "{}").unwrap();
        std::fs::write(t.join("calciom-v1.0.0/.local/share/calciom/skala.txt"), "1.3").unwrap();
        assert_eq!(karrieren_windows(&d, &[b.clone(), a.clone()]), Some(d.join("karrieren")));
        assert!(d.join("karrieren/Neu.json").exists() && !a.exists() && b.join("Alt.json").exists());
        assert_eq!(std::fs::read_to_string(d.join("skala.txt")).unwrap(), "1.3");
        // only once: an existing careers folder is never replaced
        assert_eq!(karrieren_windows(&d, &[b.clone()]), None);
        let _ = std::fs::remove_dir_all(&t);
    }
}
