//! A player's own photo picked by the person (Fabian 23.12.): a PNG cut-out becomes a 128×128 DXT5 portrait like FL27's
//! own, kept per career in eigene_fotos/<id>.dds, apart from the painted and the free photos (passfotos/). It wins over
//! every other source: kifoto::fotos lists it last, so CalcioM and the career's livecpk both take it. Only the 2D portrait
//! changes; the 3D face in the match is a model and stays.
use crate::game::Career;
use image::{ImageBuffer, Rgba, RgbaImage};
use std::path::{Path, PathBuf};

const PORTRAET: u32 = 128;
/// Where FL27's own portraits have their content (median of 405 photos from the archives, test spielbilder_format): the
/// hair starts at row 14, the shoulders are 124 wide and run out of the picture at the bottom.
const OBEN: f32 = 14.0;
const BREIT: f32 = 124.0;
/// Limits of the file: bytes, edge and pixels (25 million take about 0.3 GB while they are read).
const MAX_DATEI: u64 = 40 << 20;
const MAX_KANTE: u32 = 8192;
const MAX_PIXEL: u64 = 25_000_000;
/// Smallest visible part: half the portrait, below it is only a blur.
const MIN_KANTE: u32 = 64;
/// The picture is kept this large for the preview: enough for 400 % zoom.
const ARBEIT: u32 = 1024;

type Bild16 = ImageBuffer<Rgba<u16>, Vec<u16>>;
/// The visible part of the picked picture, colours multiplied with alpha (so scaling draws no dark seams).
pub struct Vorlage { bild: Bild16, pub deckend: bool }
/// Zoom in percent and the shift in pixels of the finished portrait.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lage { pub zoom: i32, pub x: i32, pub y: i32 }
impl Default for Lage { fn default() -> Self { Lage { zoom: 100, x: 0, y: 0 } } }

/// Reads and checks a picked file; the error is the key of its text.
pub fn laden(p: &Path) -> Result<Vorlage, &'static str> {
    if std::fs::metadata(p).map_err(|_| "ui.eigenfoto.unlesbar")?.len() > MAX_DATEI { return Err("ui.eigenfoto.zu_gross"); }
    lesen(&std::fs::read(p).map_err(|_| "ui.eigenfoto.unlesbar")?)
}
fn lesen(b: &[u8]) -> Result<Vorlage, &'static str> {
    let leser = || image::io::Reader::with_format(std::io::Cursor::new(b), image::ImageFormat::Png);
    // the size stands in the header: a huge picture is refused before it is unpacked
    let (w, h) = leser().into_dimensions().map_err(|_| "ui.eigenfoto.unlesbar")?;
    if w.max(h) > MAX_KANTE || w as u64 * h as u64 > MAX_PIXEL { return Err("ui.eigenfoto.zu_gross"); }
    let b = leser().decode().map_err(|_| "ui.eigenfoto.unlesbar")?.to_rgba8();
    let (mut l, mut o, mut r, mut u, mut deckend) = (w, h, 0, 0, true);
    for (x, y, p) in b.enumerate_pixels() {
        deckend &= p.0[3] >= 250;
        if p.0[3] > 16 { l = l.min(x); r = r.max(x + 1); o = o.min(y); u = u.max(y + 1); }
    }
    if r <= l { return Err("ui.eigenfoto.leer"); }
    let (w, h) = (r - l, u - o);
    if w.min(h) < MIN_KANTE { return Err("ui.eigenfoto.zu_klein"); }
    let bild = Bild16::from_fn(w, h, |x, y| { let p = b.get_pixel(l + x, o + y).0; let a = p[3] as u32; Rgba([0, 1, 2, 3].map(|i| if i == 3 { a * 257 } else { p[i] as u32 * a * 257 / 255 } as u16)) });
    let k = ARBEIT as f32 / w.max(h) as f32;
    let bild = if k < 1.0 { image::imageops::resize(&bild, ((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1), image::imageops::FilterType::Triangle) } else { bild };
    Ok(Vorlage { bild, deckend })
}

/// The portrait: at 100 % as wide as FL27's own and filled down to the bottom edge, the top of the hair at their height.
pub fn einpassen(v: &Vorlage, l: Lage) -> RgbaImage {
    let (w, h) = (v.bild.width() as f32, v.bild.height() as f32);
    let n = PORTRAET as f32;
    // a picture without transparency fills the whole square: no empty strip above it
    let (oben, breit) = if v.deckend { (0.0, n) } else { (OBEN, BREIT) };
    let s = (breit / w).max((n - oben) / h) * l.zoom as f32 / 100.0;
    // the square of the picture that becomes the portrait, empty where it reaches over the edge
    let seite = (n / s).round().max(1.0) as u32;
    let mut q = Bild16::new(seite, seite);
    image::imageops::replace(&mut q, &v.bild, ((n / 2.0 + l.x as f32) / s - w / 2.0).round() as i64, ((oben + l.y as f32) / s).round() as i64);
    let q = image::imageops::resize(&q, PORTRAET, PORTRAET, image::imageops::FilterType::CatmullRom);
    abschliessen(&q)
}
/// The whole visible part, at most `kante` long, with a little air above a cut-out head (fotoordner.rs).
pub fn ganz(v: &Vorlage, kante: u32) -> RgbaImage {
    let (w, h) = v.bild.dimensions();
    let luft = if v.deckend { 0 } else { w / 16 };
    let mut q = Bild16::new(w, h + luft);
    image::imageops::replace(&mut q, &v.bild, 0, luft as i64);
    let k = kante as f32 / w.max(h + luft) as f32;
    if k < 1.0 { q = image::imageops::resize(&q, ((w as f32 * k) as u32).max(1), (((h + luft) as f32 * k) as u32).max(1), image::imageops::FilterType::Triangle); }
    abschliessen(&q)
}
/// Back to plain colours of 8 bits, with clean edges.
fn abschliessen(q: &Bild16) -> RgbaImage {
    let mut z = RgbaImage::from_fn(q.width(), q.height(), |x, y| {
        let p = q.get_pixel(x, y).0;
        let a = p[3] as u32;
        if a < 257 * 4 { return Rgba([0; 4]); }
        Rgba([0, 1, 2, 3].map(|i| if i == 3 { a / 257 } else { (p[i] as u32 * 255 / a).min(255) } as u8))
    });
    farbe_ausdehnen(&mut z);
    z
}
/// The colour of the edge runs on under the transparent pixels next to it: DXT blocks and the game's texture filter mix
/// them in, and black there would be a dark seam round the head.
fn farbe_ausdehnen(b: &mut RgbaImage) {
    let (w, h) = b.dimensions();
    let mut voll: Vec<bool> = b.pixels().map(|p| p.0[3] > 0).collect();
    for _ in 0..8 {
        let mut neu = vec![];
        for y in 0..h { for x in 0..w {
            if voll[(y * w + x) as usize] { continue; }
            let (mut sum, mut n) = ([0u32; 3], 0);
            for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                if nx < w && ny < h && voll[(ny * w + nx) as usize] { let p = b.get_pixel(nx, ny).0; for i in 0..3 { sum[i] += p[i] as u32; } n += 1; }
            }
            if n > 0 { neu.push((x, y, sum.map(|s| (s / n) as u8))); }
        } }
        for (x, y, f) in neu { b.put_pixel(x, y, Rgba([f[0], f[1], f[2], 0])); voll[(y * w + x) as usize] = true; }
    }
}

pub fn datei(karriere: &Path, id: u32) -> PathBuf { karriere.join(crate::id("eigene_fotos")).join(format!("{id}.dds")) }
/// Is this picture an uploaded one (a file in eigene_fotos)?
pub fn ist_eigenes(q: &crate::fl27::Quelle) -> bool { matches!(q, crate::fl27::Quelle::Datei(d) if d.parent().is_some_and(|o| o.ends_with(crate::id("eigene_fotos")))) }
/// Has the person given this player a photo?
pub fn hat(c: &Career, id: u32) -> bool { datei(&c.karriere_dir(), id).is_file() }
/// The player's portrait in the career's livecpk folder; None without a game folder.
fn im_spiel(c: &mut Career, id: u32) -> Option<PathBuf> { crate::fl27::sider().join(crate::id("livecpk")).is_dir().then(|| crate::kifoto::spiel_datei(&c.fl27_cpk(), id)) }

/// Keeps the portrait in the career and brings it into the career's livecpk. The game's own files are never touched.
pub fn speichern(c: &mut Career, id: u32, b: &RgbaImage) -> Result<PathBuf, String> {
    let spiel = im_spiel(c, id);
    let k = c.karriere_dir();
    ablegen(&k, id, &crate::kifoto::dds_dxt5(b), spiel.as_deref())
}
fn ablegen(karriere: &Path, id: u32, dds: &[u8], spiel: Option<&Path>) -> Result<PathBuf, String> {
    let d = datei(karriere, id);
    // a portrait in the career's livecpk that CalcioM did not put there comes back with "Reset photo"
    if !d.exists() {
        if let Some(b) = spiel.and_then(|s| std::fs::read(s).ok()).filter(|b| std::fs::read(crate::kifoto::passfoto_datei(karriere, id)).ok().as_ref() != Some(b)) { crate::fl27::atomic_write(&d.with_extension("vorher"), &b)?; } // roh
    }
    crate::fl27::atomic_write(&d, dds)?;
    // a failed copy is made up for at the next match start (kifoto::ins_spiel)
    if let Some(Err(e)) = spiel.map(|s| crate::fl27::atomic_write(s, dds)) { crate::fl27::log(&format!("Eigenes Foto {id}: {e}")); } // roh
    Ok(d)
}
/// "Reset photo": the painted or free photo of the career comes back, else what lay in its livecpk before, else the file
/// goes and FL27 finds the one of the game or a face pack again. The game first: if that fails, nothing has changed.
pub fn zuruecksetzen(c: &mut Career, id: u32) -> Result<(), String> {
    let spiel = im_spiel(c, id);
    zurueck(&c.karriere_dir(), id, spiel.as_deref())
}
fn zurueck(karriere: &Path, id: u32, spiel: Option<&Path>) -> Result<(), String> {
    let d = datei(karriere, id);
    let vorher = d.with_extension("vorher"); // roh
    if let Some(s) = spiel {
        match std::fs::read(crate::kifoto::passfoto_datei(karriere, id)).or_else(|_| std::fs::read(&vorher)) {
            Ok(b) => crate::fl27::atomic_write(s, &b)?,
            // only our own file goes, never one somebody else put there since
            Err(_) if s.exists() && std::fs::read(s).ok() == std::fs::read(&d).ok() => { crate::fl27::wache(s); std::fs::remove_file(s).map_err(|e| format!("{}: {e}", s.display()))?; }
            Err(_) => {}
        }
    }
    std::fs::remove_file(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    let _ = std::fs::remove_file(&vorher);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn png(b: &RgbaImage) -> Vec<u8> { let mut z = std::io::Cursor::new(vec![]); b.write_to(&mut z, image::ImageOutputFormat::Png).unwrap(); z.into_inner() }
    /// A drawn bust: a round red head on red shoulders, soft at the edge, black under the transparent pixels.
    fn figur(w: u32, h: u32) -> RgbaImage {
        RgbaImage::from_fn(w, h, |x, y| {
            let (dx, dy) = (x as f32 / w as f32 - 0.5, y as f32 / h as f32);
            let kopf = 0.22 - (dx * dx + (dy - 0.4) * (dy - 0.4)).sqrt();
            let rumpf = (0.35 - dx.abs()).min(dy - 0.65);
            let a = (kopf.max(rumpf) * w as f32 / 3.0).clamp(0.0, 1.0);
            if a > 0.0 { Rgba([200, 40, 40, (a * 255.0) as u8]) } else { Rgba([0; 4]) }
        })
    }
    fn ordner(n: &str) -> PathBuf { let t = std::env::temp_dir().join(format!("calciom-eigenfoto-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&t); std::fs::create_dir_all(&t).unwrap(); t }

    /// The finished file is FL27's format; the figure sits like the game's own portraits, with clean edges.
    #[test]
    fn umwandlung() {
        let v = lesen(&png(&figur(900, 1200))).unwrap();
        assert!(!v.deckend);
        let b = einpassen(&v, Lage::default());
        let sichtbar: Vec<(u32, u32)> = b.enumerate_pixels().filter(|p| p.2.0[3] > 40).map(|p| (p.0, p.1)).collect();
        let (oben, unten) = (sichtbar.iter().map(|p| p.1).min().unwrap(), sichtbar.iter().map(|p| p.1).max().unwrap());
        let (links, rechts) = (sichtbar.iter().map(|p| p.0).min().unwrap(), sichtbar.iter().map(|p| p.0).max().unwrap());
        assert!((13..=16).contains(&oben) && unten == 127, "top {oben}, bottom {unten}");
        assert!((1..=4).contains(&links) && (123..=126).contains(&rechts), "left {links}, right {rechts}");
        assert_eq!((b.get_pixel(0, 0).0[3], b.get_pixel(64, 40).0[3]), (0, 255));
        let d = crate::kifoto::dds_dxt5(&b);
        let u = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
        assert_eq!((&d[..4], d.len(), u(12), u(16), u(20), &d[84..88]), (&b"DDS "[..], 16_512, 128, 128, 16_384, &b"DXT5"[..]));
        // no dark seam, also after the compression: every pixel that shows, and those beside them, is as red as the figure
        let z = image::load_from_memory(&d).unwrap().to_rgba8();
        assert!(b.pixels().chain(z.pixels()).filter(|p| p.0[3] > 8).all(|p| p.0[0] > 180), "dark pixel at the edge");
        assert!(z.get_pixel(1, 1).0[3] < 8 && z.get_pixel(64, 40).0[3] > 245);
    }
    #[test]
    fn zoom_und_verschieben() {
        let v = lesen(&png(&figur(600, 600))).unwrap();
        let breite = |l: Lage| { let b = einpassen(&v, l); (0..128).filter(|&x| b.get_pixel(x, 40).0[3] > 128).count() as i32 };
        let mitte = |l: Lage| { let b = einpassen(&v, l); let x: Vec<u32> = (0..128).filter(|&x| b.get_pixel(x, 40).0[3] > 128).collect(); (x[0] + x[x.len() - 1]) as i32 / 2 };
        let n = Lage::default();
        assert!(breite(Lage { zoom: 60, ..n }) < breite(n));
        assert!((mitte(Lage { x: 20, ..n }) - mitte(n) - 20).abs() <= 1);
        // far out of the picture is empty, not a crash
        for l in [Lage { zoom: 400, x: 64, y: 64 }, Lage { zoom: 50, x: -64, y: -64 }] { einpassen(&v, l); }
    }
    /// Broken, huge, tiny and empty pictures are refused; one without transparency is taken and marked.
    #[test]
    fn pruefung_der_datei() {
        let e = |b: &[u8]| lesen(b).err();
        let gut = png(&figur(300, 300));
        assert_eq!(e(b"kein Bild"), Some("ui.eigenfoto.unlesbar"));
        assert_eq!(e(&gut[..gut.len() / 2]), Some("ui.eigenfoto.unlesbar"), "cut off");
        assert_eq!(e(&png(&RgbaImage::new(300, 300))), Some("ui.eigenfoto.leer"));
        assert_eq!(e(&png(&figur(40, 40))), Some("ui.eigenfoto.zu_klein"));
        assert_eq!(e(&png(&RgbaImage::from_pixel(8200, 64, Rgba([9, 9, 9, 255])))), Some("ui.eigenfoto.zu_gross"));
        assert_eq!(laden(Path::new("/gibt/es/nicht.png")).err(), Some("ui.eigenfoto.unlesbar"));
        let v = lesen(&png(&RgbaImage::from_pixel(200, 300, Rgba([90, 90, 90, 255])))).unwrap();
        assert!(v.deckend && einpassen(&v, Lage::default()).pixels().all(|p| p.0[3] == 255), "fills the whole square");
    }
    /// The own photo wins over the painted or free one in CalcioM and in the game, survives a reload, and "Reset photo"
    /// brings back what was there: the career's photo, a file put there by hand, or none (the game's or a pack's own).
    #[test]
    fn vorrang_und_zuruecksetzen() {
        let t = ordner("vorrang");
        let (k, spiel) = (t.join("karriere"), t.join("livecpk/CalcioMTest01/common/render/symbol/player"));
        let pack = t.join("livecpk/Pack/common/render/symbol/player/3.dds");
        for (p, b) in [(k.join("passfotos/1.dds"), &b"ki"[..]), (spiel.join("1.dds"), b"ki"), (spiel.join("2.dds"), b"hand"), (pack.clone(), b"pack")] { crate::fl27::atomic_write(&p, b).unwrap(); }
        for id in 1..=3 {
            let s = spiel.join(format!("{id}.dds"));
            ablegen(&k, id, b"eigen1", Some(&s)).unwrap();
            ablegen(&k, id, b"eigen", Some(&s)).unwrap(); // a second upload keeps the way back
            assert_eq!(std::fs::read(&s).unwrap(), b"eigen");
        }
        let f: std::collections::HashMap<u32, PathBuf> = crate::kifoto::fotos(&k).into_iter().collect(); // read from the disk, as after a restart
        assert!(f.len() == 3 && (1..=3).all(|id| f[&id] == datei(&k, id)), "{f:?}");
        assert_eq!(std::fs::read(k.join("passfotos/1.dds")).unwrap(), b"ki", "the other photo is kept");
        for id in 1..=3 { zurueck(&k, id, Some(&spiel.join(format!("{id}.dds")))).unwrap(); }
        assert_eq!((std::fs::read(spiel.join("1.dds")).unwrap(), std::fs::read(spiel.join("2.dds")).unwrap()), (b"ki".to_vec(), b"hand".to_vec()));
        assert!(!spiel.join("3.dds").exists() && std::fs::read(&pack).unwrap() == b"pack", "the pack's photo shows again");
        assert_eq!(crate::kifoto::fotos(&k), vec![(1, k.join("passfotos/1.dds"))]);
        assert_eq!(std::fs::read_dir(k.join("eigene_fotos")).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&t);
    }
    /// FL27's own portraits, read only: header, size and place of the head in the first 400 photos of the archives and
    /// folders: `cargo test --release spielbilder_format -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn spielbilder_format() {
        let sider = crate::fl27::sider();
        let b = crate::fl27::bilder_index(&crate::fl27::welt_ordner(&sider), &sider);
        let mut ids: Vec<u32> = b.spieler.keys().copied().collect();
        ids.sort();
        let mut arten: std::collections::BTreeMap<String, u32> = Default::default();
        let mut masse: Vec<[u32; 4]> = vec![];
        for id in ids.iter().step_by((ids.len() / 400).max(1)) {
            let q = &b.spieler[id];
            if let crate::fl27::Quelle::Cpk(a, e) = q {
                use std::io::{Read, Seek};
                let mut f = std::fs::File::open(a).unwrap();
                f.seek(std::io::SeekFrom::Start(e.0)).unwrap();
                let mut k = [0u8; 8];
                f.read_exact(&mut k).unwrap();
                *arten.entry(format!("archive {} first bytes {:?} packed {}", a.file_name().unwrap().to_string_lossy(), String::from_utf8_lossy(&k), e.1 != e.2)).or_default() += 1;
            } else { *arten.entry("folder".into()).or_default() += 1; }
            let d = q.lesen().unwrap();
            let u = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
            *arten.entry(format!("{} bytes, {}x{}, flags {:#x}, pitch {}, depth {}, mips {}, pf {:#x} {}, caps {:#x} {:#x}", d.len(), u(16), u(12), u(8), u(20), u(24), u(28), u(80), String::from_utf8_lossy(&d[84..88]), u(108), u(112))).or_default() += 1;
            let i = image::load_from_memory(&d).unwrap().to_rgba8();
            let p: Vec<(u32, u32)> = i.enumerate_pixels().filter(|x| x.2.0[3] > 40).map(|x| (x.0, x.1)).collect();
            if p.is_empty() { continue; }
            masse.push([p.iter().map(|x| x.0).min().unwrap(), p.iter().map(|x| x.0).max().unwrap(), p.iter().map(|x| x.1).min().unwrap(), p.iter().map(|x| x.1).max().unwrap()]);
        }
        eprintln!("{} photos; {arten:#?}", ids.len());
        for (k, n) in ["left", "right", "top", "bottom"].iter().enumerate() { let mut v: Vec<u32> = masse.iter().map(|m| m[k]).collect(); v.sort(); eprintln!("{n}: 10% {} median {} 90% {}", v[v.len() / 10], v[v.len() / 2], v[v.len() * 9 / 10]); }
    }
}
