//! The player in 3D on his profile (Fabian 29.12.2026): head and upper body in his club's shirt, breathing, blinking,
//! looking around a little. Everything is read from the person's own FL27 folder while CalcioM runs and nothing of it is
//! stored: the body and the shirt parts from the archives, the face of the player's id, the kit texture of his club.
//! A player without a 3D face keeps his photo. The movement is our own (`haltung`), no animation of the game is used.
use crate::fl27::Quelle;
use macroquad::miniquad::*;
use macroquad::prelude::{Mat3, Mat4, Quat, Rect, Texture2D, Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};

// ---------------------------------------------------------------- the files

type Verzeichnis = HashMap<String, Quelle>;
const GESICHT: &str = "asset/model/character/face/real/";
const KOERPER: &str = "asset/model/character/#win/common_package.fpk";
const HAUT: &str = "asset/model/character/common/sourceimages/#windx11/";
const STOFF: &str = "asset/model/character/uniform/nocloth/#win/";
const HANDSCHUH: &str = "asset/model/character/glove/";
/// Who wears which gloves: player id and glove number, four bytes each.
const HANDSCHUHLISTE: &str = "common/character0/model/character/glove/glovelist.bin";

/// Where the figure's files are, by lower-case path: read once per game folder (the tables of contents of the archives),
/// on a thread. None while it is still being read.
fn verzeichnis(sider: &Path) -> Option<Arc<Verzeichnis>> {
    static V: Mutex<Option<(PathBuf, Option<Arc<Verzeichnis>>)>> = Mutex::new(None);
    let mut v = V.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((p, x)) = v.as_ref() { if p == sider { return x.clone(); } }
    *v = Some((sider.to_path_buf(), None));
    let s = sider.to_path_buf();
    std::thread::spawn(move || {
        let t = std::time::Instant::now();
        let fertig = Arc::new(verzeichnis_lesen(&s));
        crate::fl27::log(&format!("Figuren: {} Dateien im Spielordner in {} ms", fertig.len(), t.elapsed().as_millis())); // roh
        let mut v = V.lock().unwrap_or_else(|e| e.into_inner());
        if v.as_ref().is_some_and(|x| x.0 == s) { *v = Some((s, Some(fertig))); }
    });
    None
}
fn verzeichnis_lesen(sider: &Path) -> Verzeichnis {
    let spiel = sider.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut out = Verzeichnis::new();
    for sub in [crate::id("Data"), crate::id("download")] {
        let mut a: Vec<PathBuf> = std::fs::read_dir(spiel.join(sub)).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(crate::id("cpk")))).collect()).unwrap_or_default();
        a.sort();
        for a in a {
            let Ok(k) = pesm_coaching_zone::cpk::Cpk::open(&a) else { continue };
            for (n, e) in k.files {
                let n = n.to_ascii_lowercase();
                if n.starts_with(GESICHT) || n == KOERPER || n.starts_with(HAUT) || n.starts_with(STOFF) || n.starts_with(HANDSCHUH) || n == HANDSCHUHLISTE { out.insert(n, Quelle::Cpk(a.clone(), (e.offset, e.size, e.extract_size))); }
            }
        }
    }
    // loose faces and gloves of the active folders win over the archives, the first folder over the later ones
    for w in crate::fl27::aktive_wurzeln(sider).iter().rev() {
        let orte: [(&[&str], &str, [&[&str]; 2]); 2] = [
            (&["Asset", "model", "character", "face", "real"], GESICHT, [&["#Win"], &["sourceimages", "#windx11"]]), // roh
            (&["Asset", "model", "character", "glove"], HANDSCHUH, [&["#Win"], &["#windx11"]]), // roh
        ];
        for (ort, vorn, unter) in orte {
            let Some(d) = crate::fl27::ordner_ci(w, ort) else { continue };
            for g in std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
                let Some(nr) = g.file_name().and_then(|n| n.to_str()).map(str::to_ascii_lowercase) else { continue };
                for teile in unter {
                    let Some(o) = crate::fl27::ordner_ci(&g, teile) else { continue };
                    for f in std::fs::read_dir(o).into_iter().flatten().flatten().map(|e| e.path()) {
                        if let Some(n) = f.file_name().and_then(|n| n.to_str()) { out.insert(format!("{vorn}{nr}/{}/{}", teile.join("/").to_ascii_lowercase(), n.to_ascii_lowercase()), Quelle::Datei(f.clone())); }
                    }
                }
            }
        }
        let liste = crate::fl27::ordner_ci(w, &["common", "character0", "model", "character", "glove"]).and_then(|d| crate::fl27::datei_ci(&d, "GloveList.bin")); // roh
        if let Some(f) = liste { out.insert(HANDSCHUHLISTE.into(), Quelle::Datei(f)); }
    }
    out
}
fn lesen(v: &Verzeichnis, p: &str) -> Option<Vec<u8>> { v.get(p)?.lesen().map(auspacken) }
fn auspacken(b: Vec<u8>) -> Vec<u8> { if b.len() > 16 && &b[3..8] == b"WESYS" { crate::fl27::unpack(&b).map(|x| x.1).unwrap_or(b) } else { b } }

fn zahl<const N: usize>(b: &[u8], o: usize) -> Option<[u8; N]> { b.get(o..o.checked_add(N)?)?.try_into().ok() }
fn u16_(b: &[u8], o: usize) -> Option<usize> { zahl(b, o).map(|x| u16::from_le_bytes(x) as usize) }
fn u32_(b: &[u8], o: usize) -> Option<usize> { zahl(b, o).map(|x| u32::from_le_bytes(x) as usize) }
fn u64_(b: &[u8], o: usize) -> Option<usize> { zahl(b, o).map(|x| u64::from_le_bytes(x) as usize) }
fn f32_(b: &[u8], o: usize) -> Option<f32> { zahl(b, o).map(f32::from_le_bytes) }
fn wort(b: &[u8], o: usize) -> Option<String> { Some(b.get(o..)?.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()) }

/// A Fox Engine package (.fpk): name (lower case, without its folders) → contents.
fn fpk(b: &[u8]) -> Option<HashMap<String, &[u8]>> {
    let mut out = HashMap::new();
    for i in 0..u32_(b, 36)?.min(4096) {
        let e = 48 + i * 48;
        let (o, n, no, nl) = (u64_(b, e)?, u64_(b, e + 8)?, u64_(b, e + 16)?, u64_(b, e + 24)?);
        let name = String::from_utf8_lossy(b.get(no..no.checked_add(nl)?)?).to_ascii_lowercase();
        let Some(d) = b.get(o..o.checked_add(n)?) else { continue };
        out.insert(name.rsplit('/').next().unwrap_or("").to_string(), d);
    }
    Some(out)
}

/// One mesh of a model in its rest position.
#[derive(Default, Clone)]
struct Netz { v: Vec<Vec3>, n: Vec<Vec3>, t: Vec<Vec4>, uv: Vec<Vec2>, uv1: Vec<Vec2>, bi: Vec<[u16; 4]>, w: Vec<[f32; 4]>, f: Vec<u16>, knochen: Vec<String>, mat: String, alpha: u8,
    /// The pictures its material names (lower case, without ending): colour, second colour, bumps; empty: none.
    bilder: [String; 3] }
fn halb(h: u16) -> f32 {
    let (s, e, m) = (if h >> 15 == 1 { -1.0 } else { 1.0 }, (h >> 10 & 31) as i32, (h & 1023) as f32);
    s * if e == 0 { m * 2f32.powi(-24) } else { (1.0 + m / 1024.0) * 2f32.powi(e - 15) }
}
/// A Fox Engine model (.fmdl), its best detail level: two tables of blocks (kind, count, place), the vertices as described
/// per mesh. Anything out of bounds ends the reading.
fn fmdl(b: &[u8]) -> Option<Vec<Netz>> {
    let (tab, n0, n1, s0, s1) = (u64_(b, 8)?, u32_(b, 32)?, u32_(b, 36)?, u32_(b, 40)?, u32_(b, 48)?);
    let mut a = [(0usize, 0usize); 32];
    for i in 0..n0.min(64) { let e = tab + 8 * i; if let Some(z) = a.get_mut(u16_(b, e)?) { *z = (u16_(b, e + 2)?, s0 + u32_(b, e + 4)?); } }
    let mut p = [0usize; 8];
    for i in 0..n1.min(16) { let e = tab + 8 * n0 + 12 * i; if let Some(z) = p.get_mut(u32_(b, e)?) { *z = s1 + u32_(b, e + 4)?; } }
    let text = |i: usize| -> Option<String> { let e = a[12].1 + 8 * i; let o = p[u16_(b, e)?.min(7)] + u32_(b, e + 4)?; Some(String::from_utf8_lossy(b.get(o..o + u16_(b, e + 2)?)?).into_owned()) };
    let mut knochen = vec![];
    for i in 0..a[0].0 { knochen.push(text(u16_(b, a[0].1 + 48 * i)?)?); }
    let puffer = |i: usize| u32_(b, a[14].1 + 16 * i + 8);
    let mut out = vec![];
    for i in 0..a[3].0 {
        let e = a[3].1 + 48 * i;
        let (alpha, mi, gi, fi, nv) = (*b.get(e)?, u16_(b, e + 4)?, u16_(b, e + 6)?, u16_(b, e + 8)?, u16_(b, e + 10)?);
        let (ff, li) = (u32_(b, e + 16)?, u64_(b, e + 24)?);
        let q = a[4].1 + 16 * mi;
        let mut m = Netz { alpha, mat: text(u16_(b, q)?)?, ..Default::default() };
        for k in 0..*b.get(q + 6)? as usize {
            let e = a[7].1 + 4 * (u16_(b, q + 8)? + k);
            let (Some(rolle), Some(bild)) = (u16_(b, e).and_then(&text), u16_(b, e + 2).and_then(|t| text(u16_(b, a[6].1 + 4 * t)?))) else { continue };
            let Some(i) = ["Base_Tex_SRGB", "Base_Tex_2_SRGB", "NormalMap_Tex_NRM"].iter().position(|r| rolle == *r) else { continue }; // roh
            m.bilder[i] = bild.rsplit_once('.').map_or(bild.as_str(), |x| x.0).to_ascii_lowercase();
        }
        let mut gruppe: Vec<usize> = vec![];
        if gi < a[5].0 { let g = a[5].1 + 68 * gi; for k in 0..u16_(b, g + 2)?.min(32) { gruppe.push(u16_(b, g + 4 + 2 * k)?); } }
        let d = a[9].1 + 8 * fi;
        let (ma, mf, mut vf) = (*b.get(d)? as usize, u16_(b, d + 4)?, u16_(b, d + 6)?);
        let mut roh_i: Vec<[u8; 4]> = vec![];
        for s in mf..mf + ma {
            let s = a[10].1 + 8 * s;
            let (bi, anz, schritt, off) = (*b.get(s)? as usize, *b.get(s + 1)? as usize, *b.get(s + 2)? as usize, u32_(b, s + 4)?);
            for _ in 0..anz {
                let q = a[11].1 + 4 * vf;
                vf += 1;
                let (art, form, o) = (*b.get(q)?, *b.get(q + 1)?, p[2] + puffer(bi)? + off + u16_(b, q + 2)?);
                b.get(o..o + schritt * nv.saturating_sub(1) + 4)?;
                let wert = |k: usize, c: usize| -> Option<f32> { match form { 1 | 2 => f32_(b, o + k * schritt + 4 * c), 6 | 7 => u16_(b, o + k * schritt + 2 * c).map(|x| halb(x as u16)), _ => b.get(o + k * schritt + c).map(|x| *x as f32) } };
                let v3 = |k| Some(vec3(wert(k, 0)?, wert(k, 1)?, wert(k, 2)?));
                let v2 = |k| Some(vec2(wert(k, 0)?, wert(k, 1)?));
                match art {
                    0 => m.v = (0..nv).map(v3).collect::<Option<_>>()?,
                    2 => m.n = (0..nv).map(v3).collect::<Option<_>>()?,
                    14 => m.t = (0..nv).map(|k| Some(v3(k)?.extend(wert(k, 3)?))).collect::<Option<_>>()?,
                    8 => m.uv = (0..nv).map(v2).collect::<Option<_>>()?,
                    9 => m.uv1 = (0..nv).map(v2).collect::<Option<_>>()?,
                    1 => m.w = (0..nv).map(|k| Some([wert(k, 0)?, wert(k, 1)?, wert(k, 2)?, wert(k, 3)?])).collect::<Option<_>>()?,
                    7 => roh_i = (0..nv).map(|k| zahl(b, o + k * schritt)).collect::<Option<_>>()?,
                    _ => {}
                }
            }
        }
        let l = a[17].1 + 8 * li;
        let (lf, lc) = (u32_(b, l)?, u32_(b, l + 4)?);
        let o = p[2] + puffer(2)? + 2 * (ff + lf);
        m.f = b.get(o..o + 2 * lc)?.chunks_exact(2).map(|x| u16::from_le_bytes([x[0], x[1]])).collect();
        if m.v.is_empty() || m.f.iter().any(|&x| x as usize >= nv) { continue; }
        for (w, i) in m.w.iter_mut().zip(&roh_i) {
            for k in 0..4 { if i[k] as usize >= gruppe.len() { w[k] = 0.0; } }
            let s = w.iter().sum::<f32>().max(1e-4);
            w.iter_mut().for_each(|x| *x /= s);
            m.bi.push(i.map(|x| gruppe.get(x as usize).copied().unwrap_or(0) as u16));
        }
        if m.bi.len() != nv { m.w.clear(); m.bi.clear(); }
        if !punkte_pruefen(&mut m) { continue; }
        halt_geben(&mut m);
        m.n.resize(nv, Vec3::Z);
        m.uv.resize(nv, Vec2::ZERO);
        if m.uv1.is_empty() { m.uv1 = m.uv.clone(); }
        if m.t.is_empty() { m.t = vec![Vec4::ZERO; nv]; }
        m.knochen = knochen.clone();
        out.push(m);
    }
    Some(out)
}
/// Some faces have points that are no numbers or lie far outside: the triangles on them go. false: nothing is left.
fn punkte_pruefen(m: &mut Netz) -> bool {
    let gut = |p: &Vec3| p.is_finite() && p.abs().max_element() < 4.0;
    let Some(&ort) = m.v.iter().find(|p| gut(p)) else { return false };
    m.f = m.f.chunks_exact(3).filter(|d| d.iter().all(|&i| gut(&m.v[i as usize]))).flatten().copied().collect();
    m.v.iter_mut().filter(|p| !gut(p)).for_each(|p| *p = ort);
    !m.f.is_empty()
}
/// Whether point `i` hangs mostly on the joints that begin with `stamm`, on the side `s` (_l, _r).
fn haengt_an(n: &Netz, i: usize, stamm: &str, s: &str) -> bool {
    n.w.get(i).is_some_and(|w| (0..4).filter(|&j| w[j] > 0.0 && n.knochen.get(n.bi[i][j] as usize).is_some_and(|k| k.starts_with(stamm) && k.ends_with(s))).map(|j| w[j]).sum::<f32>() > 0.5)
}
/// Lashes right at the eyes (their places; None: not known), not on the forehead or the cheek and not hidden inside the head,
/// from where they would show as a thread beside the nose. True ones are within 1 cm (measured in 500 faces).
fn wimper_sitzt(v: &[Vec3], augen: [Option<Vec3>; 2]) -> bool {
    [1.0, -1.0].into_iter().zip(augen).all(|(s, auge)| {
        let (a, b) = v.iter().filter(|p| p.x * s > 0.0).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        a.y > b.y || auge.is_none_or(|h| { let d = (a + b) / 2.0 - h; d.y.abs() < 0.008 && d.length() < 0.014 })
    })
}
/// Where the middle of the socket (x, y) and its front (z) are on the side `s` (1 left, -1 right): the shade of the lids shows
/// it. In about a thousand faces that has shrunk to a point or lies elsewhere; then the lids themselves tell. The distances
/// between the two are the same in every sound face (measured in 500 of them).
fn augenhoehle(schatten: &[Vec3], lider: &[Vec3], s: f32) -> Option<Vec3> {
    let rahmen = |v: &[Vec3]| v.iter().filter(|p| p.x * s > 0.0).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
    let ort = |(a, b): (Vec3, Vec3)| ((a + b) / 2.0).truncate().extend(b.z);
    let breit = |(a, b): (Vec3, Vec3)| (0.012..0.05).contains(&(b.x - a.x));
    let (h, l) = (rahmen(schatten), rahmen(lider));
    let l = breit(l).then(|| ort(l) - vec3(0.002 * s, 0.0, 0.0022));
    breit(h).then(|| ort(h)).filter(|h| l.is_none_or(|l| h.distance(l) < 0.01)).or(l)
}
/// Points that hang on no joint at all: some faces have a few at an eye, and they would fall to the floor and pull a strip of
/// skin down with them. Each moves with the nearest point that has a hold; a mesh without any hangs on the head (`laden`).
fn halt_geben(m: &mut Netz) {
    let (fest, lose): (Vec<usize>, Vec<usize>) = (0..m.w.len()).partition(|&i| m.w[i].iter().sum::<f32>() > 0.5);
    if fest.is_empty() { m.w.clear(); m.bi.clear(); return; }
    for i in lose {
        if let Some(&n) = fest.iter().min_by(|&&a, &&b| m.v[a].distance_squared(m.v[i]).total_cmp(&m.v[b].distance_squared(m.v[i]))) { (m.w[i], m.bi[i]) = (m.w[n], m.bi[n]); }
    }
}
/// The points of the lids on the side `s`. In a few faces one or two on the cheek or the forehead hang on a lid by mistake (a
/// true one is never 3.5 cm from the middle): each moves with the skin beside it instead.
fn lidpunkte(m: &mut Netz, s: &str) -> Vec<Vec3> {
    let alle: Vec<usize> = (0..m.v.len()).filter(|&i| haengt_an(m, i, "skf_eyelid_", s)).collect(); // roh
    if alle.is_empty() { return vec![]; }
    let mitte = |f: fn(&Vec3) -> f32| { let mut x: Vec<f32> = alle.iter().map(|&i| f(&m.v[i])).collect(); x.sort_by(f32::total_cmp); x[x.len() / 2] };
    let mitte = vec3(mitte(|p| p.x), mitte(|p| p.y), mitte(|p| p.z));
    let (gut, fremd): (Vec<usize>, Vec<usize>) = alle.into_iter().partition(|&i| m.v[i].distance(mitte) < 0.035);
    for &i in &fremd { m.w[i] = [0.0; 4]; }
    if !fremd.is_empty() { halt_geben(m); }
    gut.into_iter().map(|i| m.v[i]).collect()
}
/// The joints of a skeleton (.skl): name → (parent, place, side axis) in the rest position.
type Gelenke = HashMap<String, (Option<String>, Vec3, Vec3)>;
fn skl(b: &[u8], out: &mut Gelenke) -> Option<()> {
    let n = u32_(b, 4)?.min(1024);
    let name = |i: usize| wort(b, u32_(b, 12 + 56 * i)?);
    for i in 0..n {
        let q = 12 + 56 * i;
        let el = u32_(b, q + 4)? as i32;
        let m = |z: usize, s: usize| f32_(b, q + 8 + 4 * (4 * z + s));
        out.insert(name(i)?, (if el >= 0 { name(el as usize) } else { None }, vec3(m(0, 3)?, m(1, 3)?, m(2, 3)?), vec3(m(0, 2)?, m(1, 2)?, m(2, 2)?)));
    }
    Some(())
}

// ---------------------------------------------------------------- the figure, put together on a thread

#[derive(Clone, Copy, PartialEq, Debug)]
enum Art { Stoff, Haut, Haar, Auge, Wimper, Mund }
/// A mesh ready to be moved: bones as places in `Figur::namen`.
struct Teil { netz: Netz, art: Art, farbe: usize, normal: Option<usize>, /// Hair cards: their colour lies in a second picture over the whole head (second texture place).
    farbe2: Option<usize>, ton: Vec3, knochen: Vec<usize>,
    /// Shorts and thighs: only in a picture that reaches down to them (`BEINE_AB`).
    bein: bool }
/// `ecken`: the vertices as they go onto the graphics card, one list a part. `lider`: how far his upper lids turn (radians)
/// when he looks and when they are shut.
struct Roh { teile: Vec<Teil>, ecken: Vec<Vec<Ecke>>, bilder: Vec<(u32, u32, Vec<u8>)>, gelenke: Gelenke, namen: Vec<String>, lider: (f32, f32) }

impl Teil {
    /// Point `i` at the joints' `lagen`: turned, and its place.
    fn bewegt(&self, lagen: &[(Mat3, Vec3)], i: usize) -> (Mat3, Vec3) {
        let (n, mut r, mut q) = (&self.netz, Mat3::ZERO, Vec3::ZERO);
        for k in 0..4 { let w = n.w[i][k]; if w > 0.0 { let l = &lagen[self.knochen[n.bi[i][k] as usize]]; r += l.0 * w; q += l.1 * w; } }
        (r, r * n.v[i] + q)
    }
    fn am_kopf(&self) -> bool { !matches!(self.art, Art::Stoff) && self.netz.knochen.iter().any(|k| k == "sk_head") } // roh
}
impl Roh {
    fn kopf(&self, lagen: &[(Mat3, Vec3)]) -> Vec3 { let l = lagen[0]; l.0 * self.gelenke.get("sk_head").map_or(Vec3::ZERO, |x| x.1) + l.1 } // roh
}
/// The last check before he is drawn: no point of the face is ever this far from the head's joint. Hair may reach the hips
/// (dreadlocks), but not the ground.
fn verirrt(t: &Teil, p: Vec3, kopf: Vec3) -> bool { !p.is_finite() || t.am_kopf() && p.distance(kopf) > if t.art == Art::Haar { 0.95 } else { 0.45 } }

/// The kit files of a shirt: texture and collar model (kitserver config.txt: Collar=).
type Hemd = (Quelle, u32);
fn trikotdateien(team: u32, torwart: bool) -> Option<Hemd> {
    let mut q = crate::trikots::von_team(team).into_iter().find_map(|t| t.textur)?;
    if torwart {
        // the keeper's kit lies beside the first one: <team>/g1 with its own config.txt
        let d = q.datei()?.parent()?.parent()?.join(crate::id("g1"));
        q = std::fs::read_dir(&d).ok()?.flatten().map(|e| e.path()).find(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.to_ascii_lowercase().ends_with("g1.ftex"))).map(Quelle::Datei)?; // roh
    }
    let kragen = q.datei().and_then(|p| std::fs::read_to_string(p.parent()?.join(crate::id("config.txt"))).ok())
        .and_then(|t| t.lines().find_map(|z| z.trim().strip_prefix("Collar=")?.split(';').next()?.trim().parse().ok())).unwrap_or(1); // roh
    Some((q, kragen))
}
/// The picture of a shirt.
fn trikotbild(q: &Quelle) -> Option<(u32, u32, Vec<u8>)> { crate::trikots::ftex_rgba(&auspacken(q.lesen()?), 2048) }
fn linear(x: u8) -> f32 { (x as f32 / 255.0).powf(2.2) }
/// Mean colour (linear) of the opaque pixels of a part of a picture.
fn mittel((w, h, p): &(u32, u32, Vec<u8>), x: std::ops::Range<f32>, y: std::ops::Range<f32>) -> Vec3 {
    let (mut s, mut n) = (Vec3::ZERO, 0.0);
    for j in ((y.start * *h as f32) as u32..(y.end * *h as f32) as u32).step_by(4) { for i in ((x.start * *w as f32) as u32..(x.end * *w as f32) as u32).step_by(4) {
        let o = 4 * (j * w + i) as usize;
        s += vec3(linear(p[o]), linear(p[o + 1]), linear(p[o + 2]));
        n += 1.0;
    } }
    s / f32::max(n, 1.0)
}
/// The game's normal maps keep x in alpha when they use it, else in red, and y in green: both into red and green. Blue
/// takes the roughness and alpha the strength of the shine from the surface map `glanz` (even values without one).
fn normalbild(d: &[u8], max: u32, glanz: Option<(u32, u32, Vec<u8>)>) -> Option<(u32, u32, Vec<u8>)> {
    let (w, h, mut p) = crate::trikots::ftex_rgba(d, max)?;
    let in_alpha = u16_(d, 8)? != 9 && p.chunks_exact(4).step_by(97).any(|x| x[3] < 240);
    for (i, x) in p.chunks_exact_mut(4).enumerate() {
        if in_alpha { x[0] = x[3]; }
        (x[2], x[3]) = (150, 128);
        if let Some((gw, gh, g)) = &glanz { let o = 4 * ((i as u32 / w * gh / h) * gw + i as u32 % w * gw / w) as usize; (x[2], x[3]) = (g[o + 1], g[o]); }
    }
    Some((w, h, p))
}
/// The eye: the white with an iris set into it.
fn auge(weiss: (u32, u32, Vec<u8>), iris: (u32, u32, Vec<u8>)) -> (u32, u32, Vec<u8>) {
    let n = 256usize;
    let bei = |(w, h, p): &(u32, u32, Vec<u8>), x: f32, y: f32, k: usize| { let o = 4 * (((y * *h as f32) as u32).min(h - 1) * w + ((x * *w as f32) as u32).min(w - 1)) as usize; p[o + k] as f32 };
    let mut out = Vec::with_capacity(n * n * 4);
    for j in 0..n { for i in 0..n {
        let (x, y) = ((i as f32 + 0.5) / n as f32, (j as f32 + 0.5) / n as f32);
        let k = ((0.25 - ((x - 0.5).powi(2) + (y - 0.5).powi(2)).sqrt()) / 0.03).clamp(0.0, 1.0);
        let (u, v) = (((x - 0.5) / 0.9 + 0.5).clamp(0.0, 1.0), ((y - 0.5) / 0.9 + 0.5).clamp(0.0, 1.0));
        for c in 0..3 { out.push((bei(&weiss, x, y, c) * (1.0 - k) + (bei(&iris, u, v, c) * 1.5).min(255.0) * k) as u8); }
        out.push(255);
    } }
    (n as u32, n as u32, out)
}

/// The number of a player's gloves in the game's list.
fn handschuhnummer(liste: &[u8], id: u32) -> Option<usize> { liste.chunks_exact(8).find(|x| u32_(x, 0) == Some(id as usize)).and_then(|x| u32_(x, 4)) }
/// One glove: its meshes, colours and normal map.
type Handschuh = (Vec<Netz>, (u32, u32, Vec<u8>), Option<(u32, u32, Vec<u8>)>);
/// The left and the right glove of a number. None when anything is missing: he keeps his bare hands.
fn handschuhe(v: &Verzeichnis, nr: usize) -> Option<[Handschuh; 2]> {
    let ort = format!("{HANDSCHUH}g{nr:03}/");
    let paket = lesen(v, &format!("{ort}#win/glove.fpk"))?; // roh
    let p = fpk(&paket)?;
    // some folders bring pictures named after another number: only when there is none of their own
    let bild = |art: &str, seite: &str| {
        let (teil, eigen) = (format!("_{art}_{seite}_"), format!("/g{nr:03}_"));
        v.keys().filter(|k| k.starts_with(&ort) && k.contains(&teil) && k.ends_with(".ftex")).min_by_key(|k| (!k.contains(&eigen), k.as_str())).and_then(|k| lesen(v, k)) // roh
    };
    let einer = |seite: &str| {
        let mut n = fmdl(p.get(&format!("glove_{seite}.fmdl"))?)?; // roh
        // shortcut: the see-through edge of a strap (0x80) is left out, draw it with its own pipeline when it is missed
        n.retain(|n| n.alpha & 0x80 == 0);
        if n.is_empty() { return None; }
        let farbe = bild(crate::id("c"), seite).or_else(|| bild(crate::id("c"), crate::id("l"))).and_then(|d| crate::trikots::ftex_rgba(&d, 512))?;
        Some((n, farbe, bild(crate::id("n"), seite).or_else(|| bild(crate::id("n"), crate::id("l"))).and_then(|d| normalbild(&d, 512, None))))
    };
    Some([einer(crate::id("l"))?, einer(crate::id("r"))?])
}

/// The place of the shirt among a figure's pictures.
const HEMD: usize = 2;
/// Err: what is missing in the game's folder or cannot be read.
fn laden(v: &Verzeichnis, id: u32, trikot: &Hemd, tor: bool) -> Result<Roh, String> {
    let g = |n: &str| format!("{GESICHT}{id}/{n}"); // roh
    let ftex = |p: String, max: u32| crate::trikots::ftex_rgba(&lesen(v, &p)?, max);
    let kpaket = lesen(v, KOERPER).ok_or(KOERPER)?;
    let k = fpk(&kpaket).ok_or(KOERPER)?;
    let gpaket = lesen(v, &g("#win/face.fpk")).ok_or("face.fpk")?; // roh
    let ge = fpk(&gpaket).ok_or("face.fpk")?; // roh
    let mut gelenke = Gelenke::new();
    for n in ["face.skl", "hand_l.skl", "hand_r.skl", "body.skl"] { k.get(n).and_then(|b| skl(b, &mut gelenke)).ok_or(n)?; } // roh

    let mut bilder = vec![];
    let mut neu = |b: (u32, u32, Vec<u8>)| { bilder.push(b); bilder.len() - 1 };
    // older faces have their skin in face_bsm
    let gesicht = ["face_bsm_alp", "face_bsm"].iter().find_map(|n| ftex(g(&format!("sourceimages/#windx11/{n}.ftex")), 1024)).ok_or("face_bsm_alp.ftex")?; // roh
    // the body's skin in the face's tone: the cheeks set it, the nearest of the game's six skins gives the texture
    let wange = mittel(&gesicht, 0.3..0.7, 0.45..0.62);
    let arm = (1..=6).filter_map(|i| ftex(format!("{HAUT}arm_{i}_bsm.ftex"), 256).map(|b| (i, mittel(&b, 0.1..0.9, 0.1..0.9)))) // roh
        .min_by(|a, b| (a.1.element_sum() - wange.element_sum()).abs().total_cmp(&(b.1.element_sum() - wange.element_sum()).abs())).ok_or("arm_bsm.ftex")?; // roh
    let armton = (wange / arm.1.max(Vec3::splat(0.004))).clamp(Vec3::splat(0.6), Vec3::splat(1.7));
    let t_gesicht = neu(gesicht);
    let t_arm = neu(ftex(format!("{HAUT}arm_{}_bsm.ftex", arm.0), 1024).ok_or("arm_bsm.ftex")?); // roh
    let t_kit = neu(trikotbild(&trikot.0).ok_or("Trikotbild")?); // roh
    debug_assert_eq!(t_kit, HEMD);
    let n_gesicht = lesen(v, &g("sourceimages/#windx11/face_nrm.ftex")).and_then(|d| normalbild(&d, 1024, ftex(g("sourceimages/#windx11/face_srm.ftex"), 1024))).map(&mut neu); // roh
    let mut norm = |p: String, max: u32| lesen(v, &p).and_then(|d| normalbild(&d, max, None)).map(&mut neu);
    let n_haar = norm(g("sourceimages/#windx11/hair_parts_nrm.ftex"), 1024); // roh
    let n_arm = norm(format!("{HAUT}arm_nrm.ftex"), 1024); // roh
    let n_hemd = norm(format!("{HAUT}shirts_normal.ftex"), 1024); // roh
    let n_hose = norm(format!("{HAUT}pants_normal.ftex"), 1024); // roh
    let n_aermel = norm(format!("{HAUT}sleeve_normal.ftex"), 1024); // roh
    let t_haar = ftex(g("sourceimages/#windx11/hair_parts_bsm_alp.ftex"), 1024).map(&mut neu); // roh
    let t_wimper = ftex(format!("{HAUT}face_eyelash_alp.ftex"), 512).map(&mut neu); // roh
    let t_mund = ftex(format!("{HAUT}oral_bsm.ftex"), 512).map(&mut neu); // roh
    let t_auge = ftex(format!("{HAUT}cm_eyes0_def_bsm.ftex"), 512).zip(ftex(format!("{HAUT}eye_color_sub_01_brown.ftex"), 256)).map(|(a, b)| auge(a, b)).map(&mut neu); // roh

    let stoffteil = |n: &str| lesen(v, &format!("{STOFF}{n}.fmdl")).and_then(|b| fmdl(&b)); // roh
    let mut teile: Vec<Teil> = vec![];
    let mut dazu = |n: Vec<Netz>, art: Art, farbe: usize, normal: Option<usize>, ton: Vec3| for netz in n { teile.push(Teil { farbe2: None, netz, art, farbe, normal, ton, knochen: vec![], bein: false }); };
    dazu(stoffteil("shirt_out").ok_or("shirt_out.fmdl")?, Art::Stoff, t_kit, n_hemd, Vec3::ONE); // roh
    dazu(stoffteil("sleeve_short_001").ok_or("sleeve_short_001.fmdl")?, Art::Stoff, t_kit, n_aermel, Vec3::ONE); // roh
    dazu(stoffteil(&format!("collar_{:03}", trikot.1)).or_else(|| stoffteil("collar_001")).ok_or("collar_001.fmdl")?, Art::Stoff, t_kit, None, Vec3::ONE); // roh
    // a goalkeeper in the gloves the game gives him (605: its plain ones), on the arms made for gloves
    let paar = if tor && k.contains_key("arm_glove.fmdl") { // roh
        let nr = lesen(v, HANDSCHUHLISTE).and_then(|b| handschuhnummer(&b, id)).unwrap_or(605);
        handschuhe(v, nr).or_else(|| handschuhe(v, 605))
    } else { None };
    let haut: &[&str] = if paar.is_some() { &["arm_glove.fmdl"] } else { &["arm.fmdl", "hand_l.fmdl", "hand_r.fmdl"] }; // roh
    let koerper = |n: &str| k.get(n).and_then(|b| fmdl(b));
    for n in haut { dazu(koerper(n).ok_or(*n)?, Art::Haut, t_arm, n_arm, armton); }
    for (netze, farbe, normal) in paar.into_iter().flatten() { let (f, n) = (neu(farbe), normal.map(&mut neu)); dazu(netze, Art::Stoff, f, n, Vec3::ONE); }
    if let Some(t) = t_mund { dazu(koerper("mouth.fmdl").ok_or("mouth.fmdl")?, Art::Mund, t, None, Vec3::ONE); } // roh
    let (mut hoehle, mut am_lid, mut am_kopf) = (vec![], vec![], vec![]);
    let mut eigene: HashMap<String, usize> = [("face_bsm_alp", Some(t_gesicht)), ("face_bsm", Some(t_gesicht)), ("hair_parts_bsm_alp", t_haar)].into_iter().filter_map(|(n, t)| Some((n.to_string(), t?))).collect(); // roh
    let mut normalen: HashMap<String, Option<usize>> = [("hair_parts_nrm".to_string(), n_haar), ("face_nrm".to_string(), n_gesicht)].into(); // roh
    for (name, b) in ge.iter().filter(|x| x.0.ends_with(".fmdl")) { // roh
        for mut n in fmdl(b).ok_or_else(|| name.clone())? {
            // an unused part, shrunk into one point (often on the ground)
            if n.v.iter().all(|v| v.distance(n.v[0]) < 0.0005) { continue; }
            let m = n.mat.to_ascii_lowercase();
            let namen = n.bilder.clone();
            let (bild, zweites) = (namen[0].as_str(), namen[1].as_str());
            let schatten = m.contains("eyeocclusion") || bild.contains("eye_occlusion"); // roh
            if schatten || bild == "dummy" && n.alpha & 0x70 == 0x70 { if schatten || hoehle.is_empty() { hoehle = n.v; } continue; } // roh
            // a few bring eyeballs of their own: they get ours like everybody
            if m.contains("eyeline") || n.alpha == 0x50 || bild == "eye" { continue; } // roh
            // hair, beards, bands and caps lie in pictures of their own; which one, the material says
            let t = eigene.get(bild).copied().or_else(|| { let t = ftex(g(&format!("sourceimages/#windx11/{bild}.ftex")), 1024).map(&mut neu)?; eigene.insert(bild.into(), t); Some(t) }); // roh
            let nrm = &n.bilder[2];
            let norm = normalen.entry(nrm.clone()).or_insert_with(|| lesen(v, &g(&format!("sourceimages/#windx11/{nrm}.ftex"))).and_then(|d| normalbild(&d, 1024, None)).map(&mut neu)); // roh
            let (mut art, mut farbe, mut normal, mut farbe2) = (Art::Haut, t.unwrap_or(t_gesicht), n_gesicht, None);
            if m.contains("eyelash") || bild.contains("eyelash") { let Some(t) = t_wimper else { continue }; (art, farbe, normal) = (Art::Wimper, t, None); } // roh
            else if m.contains("shell") { (art, normal) = (Art::Haar, None); } // roh
            else if m.contains("hair") || n.alpha & 0x80 != 0 && t.is_some_and(|t| t != t_gesicht) { // roh
                (art, farbe, normal) = (Art::Haar, t.or(t_haar).unwrap_or(t_gesicht), *norm);
            } else {
                for s in ["_l", "_r"] { am_lid.extend(lidpunkte(&mut n, s)); } // roh
            }
            if m.contains("transfer") || m.contains("cap_shell") { // roh
                farbe2 = eigene.get(zweites).copied().or_else(|| { let t = ftex(g(&format!("sourceimages/#windx11/{zweites}.ftex")), 1024).map(&mut neu)?; eigene.insert(zweites.into(), t); Some(t) }).or(t_haar); // roh
            }
            am_kopf.push(Teil { netz: n, art, farbe, normal, farbe2, ton: Vec3::ONE, knochen: vec![], bein: false });
        }
    }
    // the eyes are the same model for everyone: each moves into the middle of its socket, right behind the thin skin (the
    // shade of the lids) that every face has in front of it. Eye and lids turn around the middle of the ball.
    if let Some(t) = t_auge {
        for mut n in koerper("eye.fmdl").ok_or("eye.fmdl")? { // roh
            for s in [1.0f32, -1.0] {
                let mitte = |v: &[Vec3]| { let (a, b) = v.iter().filter(|p| p.x * s > 0.0).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p))); (a + b) / 2.0 };
                let Some(h) = augenhoehle(&hoehle, &am_lid, s) else { continue };
                let vorn = |v: &[Vec3]| v.iter().filter(|p| p.x * s > 0.0).fold(f32::MIN, |a, p| a.max(p.z));
                let d = h - mitte(&n.v).truncate().extend(vorn(&n.v) + 0.0004);
                n.v.iter_mut().filter(|p| p.x * s > 0.0).for_each(|p| *p += d);
                let halb = n.v.iter().filter(|p| p.x * s > 0.0).fold(0f32, |a, p| a.max((p.x - mitte(&n.v).x).abs()));
                let ball = mitte(&n.v).truncate().extend(vorn(&n.v) - halb);
                if let Some(g) = gelenke.get_mut(if s > 0.0 { "skf_eye_l" } else { "skf_eye_r" }) { g.1 = ball; } // roh
            }
            dazu(vec![n], Art::Auge, t, None, Vec3::splat(0.72));
        }
    }
    // some faces were made from another one whose lashes stayed where its eyes were: he goes without
    let augen = [1.0, -1.0].map(|s| augenhoehle(&hoehle, &am_lid, s));
    am_kopf.retain(|t| t.art != Art::Wimper || wimper_sitzt(&t.netz.v, augen));
    teile.extend(am_kopf);
    // shorts and thighs without what the shirt and the shorts cover: it would show through when he moves
    let mut beine = |n: Vec<Netz>, art: Art, farbe: usize, normal: Option<usize>, ton: Vec3, bis: f32| for mut netz in n {
        netz.f = netz.f.chunks_exact(3).filter(|d| d.iter().any(|&i| netz.v[i as usize].y < bis)).flatten().copied().collect();
        teile.push(Teil { netz, art, farbe, normal, farbe2: None, ton, knochen: vec![], bein: true });
    };
    // without one of them he is shown to the hem of his shirt (`malen`)
    if let (Some(aussen), Some(oben), Some(schenkel)) = (stoffteil("pants_001"), koerper("pants_out_sub.fmdl"), koerper("thigh_middle.fmdl")) { // roh
        for n in [aussen, oben] { beine(n, Art::Stoff, t_kit, n_hose, Vec3::ONE, 0.95); }
        beine(schenkel, Art::Haut, t_arm, None, armton, 0.70);
    } else { crate::fl27::log(&format!("Figur {id}: Hose oder Beine fehlen im Spielordner, nur der Oberkörper")); } // roh
    teile.retain(|t| t.netz.mat != "skin_dirt" && t.netz.mat != "collar_ao" && t.netz.alpha != 0x50); // roh
    // meshes without weights hang on the head
    let mut namen: Vec<String> = vec![crate::id("sk_head").into()];
    for t in &mut teile {
        if t.netz.bi.is_empty() { t.netz.bi = vec![[0; 4]; t.netz.v.len()]; t.netz.w = vec![[1.0, 0.0, 0.0, 0.0]; t.netz.v.len()]; t.netz.knochen = vec![namen[0].clone()]; }
        t.knochen = t.netz.knochen.iter().map(|n| namen.iter().position(|x| x == n).unwrap_or_else(|| { namen.push(n.clone()); namen.len() - 1 })).collect();
    }
    // opaque parts first, the lashes last
    teile.sort_by_key(|t| (t.art == Art::Wimper) as u8);
    // the see-through ends of the hair are drawn from the back to the front (malen)
    // shortcut: seen from straight ahead; sort anew for his turn when it shows
    for t in teile.iter_mut().filter(|t| t.art == Art::Haar) {
        let n = &mut t.netz;
        let mut d: Vec<[u16; 3]> = n.f.chunks_exact(3).map(|d| [d[0], d[1], d[2]]).collect();
        d.sort_by(|a, b| { let z = |d: &[u16; 3]| d.iter().map(|&i| n.v[i as usize].z).sum::<f32>(); z(a).total_cmp(&z(b)) });
        n.f = d.concat();
    }
    // teeth and tongue are the same model for everyone too: behind the lips of this face, they must not show through
    if let Some(z) = lippen(teile.iter().filter(|t| t.art == Art::Haut && t.farbe != t_arm).map(|t| &t.netz), &gelenke) {
        let vorn = teile.iter().filter(|t| t.art == Art::Mund).flat_map(|t| &t.netz.v).fold(f32::MIN, |a, p| a.max(p.z));
        for p in teile.iter_mut().filter(|t| t.art == Art::Mund).flat_map(|t| &mut t.netz.v) { p.z -= (vorn - (z - 0.006)).max(0.0); }
    }
    let lider = lider(&teile, &gelenke);
    let ecken = teile.iter().map(|t| { let n = &t.netz; (0..n.v.len()).map(|i| Ecke { v: n.v[i], n: n.n[i], t: n.t[i], uv: [n.uv[i].x, n.uv[i].y, n.uv1[i].x, n.uv1[i].y] }).collect() }).collect();
    Ok(Roh { teile, ecken, bilder, gelenke, namen, lider })
}

const LIDER: (f32, f32) = (0.084, 0.42);
/// How far the upper lids of this face turn when he looks and when they are shut. The faces come with their lids open to
/// different degrees: at rest they cover the upper edge of the iris a little, whatever the model's own position is, and
/// shut they reach the lower lid. Lids that cannot be told apart stay as they are: he does not blink.
fn lider(teile: &[Teil], g: &Gelenke) -> (f32, f32) {
    let seite = |s: &str| {
        let dreh = g.get(&format!("skf_eye_{s}"))?.1; // roh
        let vorn = |n: &'static str| teile.iter().filter(|t| t.art == Art::Haut).flat_map(move |t| {
            (0..t.netz.v.len()).filter(move |&i| haengt_an(&t.netz, i, n, s)).map(|i| t.netz.v[i])
        });
        // the iris: a circle of a quarter of the texture around its middle
        let auge: Vec<(Vec3, f32)> = teile.iter().filter(|t| t.art == Art::Auge).flat_map(|t| t.netz.v.iter().zip(&t.netz.uv)).filter(|x| x.0.x * dreh.x > 0.0).map(|(v, uv)| (*v, uv.distance(vec2(0.5, 0.5)))).collect();
        let mitte = auge.iter().min_by(|a, b| a.1.total_cmp(&b.1))?.0;
        let (summe, zahl) = auge.iter().filter(|x| (0.12..0.4).contains(&x.1)).fold((0.0, 0.0), |a, x| (a.0 + (x.0 - mitte).truncate().length() * 0.25 / x.1, a.1 + 1.0));
        let iris: f32 = summe / zahl;
        let nah = |v: &Vec3| (v.x - mitte.x).abs() < 0.6 * iris;
        let kante = vorn("skf_eyelid_t").filter(nah).min_by(|a, b| a.y.total_cmp(&b.y))?; // roh
        let unten = vorn("skf_eyelid_b").filter(nah).max_by(|a, b| a.y.total_cmp(&b.y))?; // roh
        // the turn that brings the edge from where it is down to the height y
        let (hoch, tief) = (kante.y - dreh.y, kante.z - dreh.z);
        let bis = |y: f32| hoch.atan2(tief) - ((y - dreh.y) / hoch.hypot(tief)).clamp(-1.0, 1.0).asin();
        Some((bis(mitte.y + 0.72 * iris), bis(unten.y)))
    };
    let Some((l, r)) = seite("l").zip(seite("r")) else { return (0.0, 0.0) }; // roh
    let (ruhe, zu) = ((l.0 + r.0) / 2.0, l.1.max(r.1));
    // 99 of 100 faces rest below 0.19; more means that this mesh's lids cannot be measured: they stay as they were made
    if !(ruhe + zu).is_finite() || ruhe > 0.25 { return (0.0, 0.0); }
    (ruhe.max(0.0), zu.clamp(LIDER.1, 1.0))
}

/// How far back the crease between the lips lies: the deepest skin in the middle of the mouth, seen from the front.
fn lippen<'a>(netze: impl Iterator<Item = &'a Netz>, g: &Gelenke) -> Option<f32> {
    let (o, u) = (g.get("skf_lip_t_c")?, g.get("skf_lip_b_c")?); // roh
    let (mitte, x) = ((o.1 + u.1) / 2.0, 0.0007);
    let y = |i: usize| mitte.y + (i as f32 - 40.0) * 0.0005;
    let mut vorn = [f32::MIN; 81];
    for n in netze { for d in n.f.chunks_exact(3) {
        let [a, b, c] = [n.v[d[0] as usize], n.v[d[1] as usize], n.v[d[2] as usize]];
        if a.x.min(b.x).min(c.x) > x || a.x.max(b.x).max(c.x) < x || (a.y - mitte.y).abs() > 0.05 { continue; }
        let fl = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if fl.abs() < 1e-12 { continue; }
        for (i, z) in vorn.iter_mut().enumerate() {
            let (p, q) = (((x - a.x) * (c.y - a.y) - (c.x - a.x) * (y(i) - a.y)) / fl, ((b.x - a.x) * (y(i) - a.y) - (x - a.x) * (b.y - a.y)) / fl);
            if p >= 0.0 && q >= 0.0 && p + q <= 1.0 { *z = z.max(a.z + p * (b.z - a.z) + q * (c.z - a.z)); }
        }
    } }
    vorn[24..57].iter().copied().filter(|z| *z > mitte.z - 0.03).min_by(f32::total_cmp)
}

// ---------------------------------------------------------------- the calm pose with breathing, our own

/// A turn and a move of a bone away from the rest position: x → r·x + p.
#[derive(Clone, Copy)]
struct Lage { r: Quat, p: Vec3 }
impl Lage {
    fn um(r: Quat, gelenk: Vec3) -> Lage { Lage { r, p: gelenk - r * gelenk } }
    fn mal(self, o: Lage) -> Lage { Lage { r: self.r * o.r, p: self.r * o.p + self.p } }
    fn auf(self, x: Vec3) -> Vec3 { self.r * x + self.p }
}
fn grad(x: f32, y: f32, z: f32) -> Quat { Quat::from_rotation_y(y.to_radians()) * Quat::from_rotation_x(x.to_radians()) * Quat::from_rotation_z(z.to_radians()) }
/// 0 to 1, always the same for the same two numbers.
fn zufall(a: f32, b: f32) -> f32 { ((a * 12.9898 + b * 78.233).sin() * 43758.547).fract().abs() }
/// His own way of standing there, from his id: when and how deep he breathes, how he holds the head, when he looks around.
/// Several side by side never move alike. `dreh`: how far the whole man is turned (degrees, plus: to his left).
#[derive(Clone, Copy)]
struct Eigenart { saat: f32, atem: f32, tief: f32, versatz: f32, kopf: Vec3, dreh: f32, tor: bool, platz: u32, runde: f32, lider: (f32, f32) }
/// What he does with his arms (and the trunk with them).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Arme { Haengend, Verschraenkt, Ruecken, Huefte, Vorn, Trikot, Knie, Bereit, Handschuhe, Reiben, Dirigieren, Dehnen }
use Arme::*;
// eleven places, walked through in steps of 3, 4, 7 or 8: the same one never comes twice running, and never next to itself
const FELD: [Arme; 11] = [Haengend, Verschraenkt, Vorn, Huefte, Trikot, Ruecken, Knie, Verschraenkt, Vorn, Huefte, Haengend];
const TOR: [Arme; 11] = [Bereit, Huefte, Handschuhe, Haengend, Dirigieren, Bereit, Reiben, Knie, Dehnen, Verschraenkt, Ruecken];
impl Arme {
    /// How long he stays like that (seconds); the others he keeps until the next one comes.
    fn kurz(self) -> Option<f32> { match self { Trikot => Some(2.6), Dehnen => Some(4.0), Handschuhe | Knie => Some(6.0), Reiben => Some(4.5), Dirigieren => Some(4.5), _ => None } }
    /// How long he takes to get there (seconds).
    fn dorthin(self) -> f32 { match self { Dehnen => 2.0, _ => 1.4 } }
    /// The trunk forwards, how much lower he stands, sideways (degrees, metres, degrees).
    fn rumpf(self) -> Vec3 { match self { Knie => vec3(24.0, 0.05, 0.0), Bereit => vec3(13.0, 0.05, 0.0), Handschuhe => vec3(3.0, 0.0, 0.0), Dehnen => vec3(0.0, 0.0, -15.0), _ => Vec3::ZERO } }
}
impl Eigenart {
    fn neu(id: u32, dreh: f32, tor: bool, platz: u32, runde: f32) -> Eigenart {
        let saat = (id % 8191) as f32 * 0.137;
        let z = |k: f32| zufall(saat, k);
        Eigenart { saat, atem: 3.7 + 1.2 * z(1.0), tief: 0.85 + 0.35 * z(2.0), versatz: 40.0 * z(3.0), kopf: vec3(3.0 * z(4.0) - 1.5, 5.0 * z(5.0) - 2.5, 3.6 * z(6.0) - 1.8), dreh, tor, platz, runde, lider: LIDER }
    }
    /// How he stands at `t` (seconds of the page): from one way of holding himself to the next, 0..1 of the way there. Nobody
    /// keeps one for long. All in one scene go through the same round, each from another place in it and a little later.
    fn arme(&self, t: f32) -> (Arme, Arme, f32) {
        let (liste, lang) = (if self.tor { TOR } else { FELD }, 10.0 + 4.0 * zufall(self.runde, 21.0));
        let schritt = [3.0, 4.0, 7.0, 8.0][(zufall(self.runde, 22.0) * 3.99) as usize];
        let t = t + 600.0 * zufall(self.runde, 23.0) - 2.7 * self.platz as f32;
        let feld = (t / lang).floor();
        // turned to someone he does not bend forward: his head would go over his own name
        let nr = |f: f32| match liste[(f * schritt + 2.0 * self.platz as f32).rem_euclid(11.0) as usize] { Knie if self.dreh.abs() > 20.0 => Haengend, a => a };
        let (vor, jetzt, wo) = (nr(feld - 1.0), nr(feld), t - feld * lang);
        let vor = if vor.kurz().is_some() { Haengend } else { vor };
        // the arms always come down first, otherwise they would go through the body
        let los = if vor == Haengend { 0.0 } else { 1.1 };
        if wo < los { return (Haengend, vor, 1.0 - weich(wo / los)); }
        let weg = jetzt.kurz().map_or(1.0, |k| weich((los + 2.0 * jetzt.dorthin() + k - wo) / jetzt.dorthin()));
        (Haengend, jetzt, weich((wo - los) / jetzt.dorthin()) * weg)
    }
    /// The small thing he is doing at `t`, and how far through it he is (0..1): one every quarter of a minute or so.
    fn geste(&self, t: f32) -> Option<(Geste, f32)> {
        let lang = 11.0 + 6.0 * zufall(self.saat, 14.0);
        let feld = (t / lang).floor();
        let z = |k: f32| zufall(feld, self.saat + k);
        let g = match z(15.0) { x if x < 0.35 => Geste::Neigen, x if x < 0.65 => Geste::Nicken, _ => Geste::Schultern };
        let x = (t - feld * lang - z(16.0) * (lang - g.dauer())) / g.dauer();
        (0.0..1.0).contains(&x).then_some((g, x))
    }
    /// Which leg he stands on at `t`: -1 to 1, changing every ten seconds or so.
    fn stand(&self, t: f32) -> f32 {
        let lang = 8.0 + 5.0 * zufall(self.saat, 17.0);
        let feld = (t / lang).floor();
        let ziel = |f: f32| (if f.rem_euclid(2.0) < 1.0 { 1.0 } else { -1.0 }) * (0.55 + 0.45 * zufall(f, self.saat + 18.0));
        ziel(feld - 1.0) + (ziel(feld) - ziel(feld - 1.0)) * huegel(((t - feld * lang) / 2.0).min(1.0) * 0.5, 0.5)
    }
    /// Where he looks at `t` (degrees sideways, up and down): every few seconds somewhere else, in between he stays there.
    fn blick(&self, t: f32) -> (f32, f32) {
        let lang = 5.0 + 3.0 * zufall(self.saat, 7.0);
        let feld = (t / lang).floor();
        let ziel = |f: f32| { let z = |k: f32| zufall(f, self.saat + k); if z(11.0) < 0.2 { (0.0, 0.0) } else { (22.0 * z(12.0) - 11.0, 4.0 * z(13.0) - 2.0) } };
        // turned far to one side he has somebody opposite: he keeps looking at him
        let ruhe = if self.dreh.abs() > 24.0 { 0.25 } else { 1.0 };
        let (a, b) = (ziel(feld - 1.0), ziel(feld));
        let k = ((t - feld * lang) / 1.3).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        ((a.0 + (b.0 - a.0) * k) * ruhe, (a.1 + (b.1 - a.1) * k) * ruhe)
    }
}
/// One arm: upper arm and forearm (x: outwards), turn of the forearm about itself, the shoulder forwards, the hand turned
/// (degrees about y and z), fingers (curl, thumb, how close together).
#[derive(Clone, Copy)]
struct Griff { o: Vec3, u: Vec3, rolle: f32, vor: f32, hand: Vec2, finger: Vec3 }
impl Griff {
    fn von(arme: Arme, links: bool, t: f32) -> Griff {
        let g = |o: [f32; 3], u: [f32; 3], rolle, hand: [f32; 2], finger: [f32; 3]| Griff { o: o.into(), u: u.into(), rolle, vor: if arme == Ruecken { -0.012 } else if arme == Verschraenkt { 0.012 } else { 0.0 }, hand: hand.into(), finger: finger.into() };
        let offen = [1.0, 0.0, 0.0];
        let hin = (std::f32::consts::TAU * t * if arme == Dirigieren { 0.8 } else { 1.6 }).sin();
        match (arme, links) {
            (Haengend, _) => g([0.235, -1.0, -0.03], [0.10, -1.0, 0.24], 0.0, [0.0; 2], offen),
            (Verschraenkt, true) => g([0.10, -1.0, 0.70], [-1.0, 0.24, 0.0], 0.2, [10.0, 8.0], [0.5, 0.2, 1.0]),
            (Verschraenkt, false) => g([0.25, -1.0, 0.75], [-1.0, 0.13, 0.15], 0.4, [5.0, -8.0], [0.5, 0.2, 1.0]),
            (Ruecken, _) => g([0.26, -1.0, -0.34], [-0.62, -1.0, -0.30], 0.0, [0.0; 2], offen),
            (Huefte, _) => g([0.72, -1.0, -0.22], [-0.75, -0.80, 0.42], 0.0, [0.0; 2], offen),
            (Knie, _) => g([0.35, -1.0, 0.25], [0.0, -1.0, 0.1], 0.0, [0.0; 2], offen),
            (Vorn, true) => g([0.3, -1.0, 0.1], [-0.8, 0.15, 0.5], -0.8, [-20.0, 0.0], [0.9, 0.2, 1.0]),
            (Vorn, false) => g([0.3, -1.0, 0.2], [-0.75, 0.12, 0.62], 0.0, [30.0, -10.0], [0.9, 0.2, 1.0]),
            (Trikot, _) => g([0.3, -0.9, 0.45], [-0.7, 0.8, 0.1 + 0.03 * hin], -1.5, [0.0; 2], [1.2, 0.6, 1.0]),
            (Bereit, _) => g([0.45, -1.0, 0.2], [-0.3, 0.8, 0.8], 2.0, [0.0; 2], [0.5, 0.0, 0.0]),
            (Handschuhe, true) => g([0.3, -1.0, 0.2], [-0.75, 0.35, 0.6], 0.5 + 0.15 * hin, [0.0; 2], [0.6, 0.6, 1.0]),
            (Handschuhe, false) => g([0.4, -1.0, 0.25], [-0.8, 0.4, 0.6], 0.0, [20.0 + 5.0 * hin, -10.0], [1.1, 0.6, 1.0]),
            (Reiben, _) => g([0.35, -1.0, 0.3], [-0.75, 0.4, 0.6 + if links { 0.09 } else { -0.09 } * hin], 1.2, [0.0; 2], [0.3, 0.6, 1.0]),
            (Dirigieren, _) => g([0.5, -0.7, 0.5], [-0.3, 0.8, 0.7 + 0.12 * hin], 1.5, [0.0; 2], [0.3, 0.0, 0.0]),
            (Dehnen, true) => Griff::von(Haengend, true, t),
            (Dehnen, false) => g([0.25, 1.0, 0.1], [-0.9, 0.35, -0.1], 0.0, [0.0; 2], [0.4, 0.6, 1.0]),
        }
    }
    /// On the way to `z` (`k` from 0 to 1) the arm swings by `bogen` around the body instead of through it.
    fn zu(self, z: Griff, k: f32, (bo, bu): (Vec3, Vec3)) -> Griff {
        let s = (std::f32::consts::PI * k).sin();
        let m = |a: Vec3, b: Vec3, c: Vec3| a.normalize().lerp(b.normalize(), k) + c * s;
        Griff { o: m(self.o, z.o, bo), u: m(self.u, z.u, bu), rolle: self.rolle + (z.rolle - self.rolle) * k, vor: self.vor + (z.vor - self.vor) * k, hand: self.hand.lerp(z.hand, k), finger: self.finger.lerp(z.finger, k) }
    }
}
/// Something small he does now and then.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Geste { Schultern, Neigen, Nicken }
impl Geste { fn dauer(self) -> f32 { match self { Geste::Schultern => 2.6, Geste::Neigen => 3.4, Geste::Nicken => 1.5 } } }
/// 0 to 1, soft at both ends.
fn weich(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * k * (k * (6.0 * k - 15.0) + 10.0) }
/// Soft up, hold, soft down over 0..1; `r` is the share of the way up and of the way down.
fn huegel(x: f32, r: f32) -> f32 { weich(x.min(1.0 - x) / r) }
/// How open the eyelids are at `t` (0 open, 1 shut): a blink every three to six seconds, now and then a double one.
fn lid(t: f32, saat: f32) -> f32 {
    let feld = (t / 4.6).floor();
    let z = |k: f32| zufall(feld, saat + k);
    let (t0, wo) = (0.4 + 3.4 * z(1.0), t - feld * 4.6);
    let stoss = |c: f32| (1.5 * (1.0 - (wo - c).abs() / 0.11)).clamp(0.0, 1.0);
    if z(2.0) < 0.2 { stoss(t0).max(stoss(t0 + 0.35)) } else { stoss(t0) }
}
/// Helper bones between two of the body: (first, second, share of the second's turn).
fn helfer(n: &str) -> Option<(String, String, f32)> {
    let (stamm, s) = match n.strip_suffix("_l") { Some(x) => (x, "_l"), None => match n.strip_suffix("_r") { Some(x) => (x, "_r"), None => (n, "") } }; // roh
    let k = |x: &str| format!("{x}{s}"); // roh
    let (brust, bauch, huefte, hals, kopf) = ("sk_chest".to_string(), "sk_belly".to_string(), "dsk_hip".to_string(), "sk_neck".to_string(), "sk_head".to_string()); // roh
    let (schulter, oben, unten, hand) = (k("sk_shoulder"), k("sk_upperarm"), k("sk_forearm"), k("sk_hand")); // roh
    Some(match stamm.strip_prefix("dsk_")? { // roh
        "clavicle" => (brust, schulter, 0.5), "trapezius" => (brust, schulter, 0.4), "pectoralis" => (brust, oben, 0.2), "scapula" => (brust, oben, 0.25), "sternum" => (brust, oben, 0.1), // roh
        "collar" => (brust, hals, 0.3), "underarm" | "underarm_ba" => (brust, oben, 0.45), "deltoid" => (schulter, oben, 0.5), // roh
        "upperarm_skin" => (schulter, oben, 0.9), "upperarm" | "upperarm_skin_t" => (schulter, oben, 1.0), "elbow" => (oben, unten, 0.5), // roh
        "forearm" => (unten, hand, 0.5), "forearm_t" => (unten, hand, 0.25), "wrist" => (unten, hand, 0.6), // roh
        "belly_ba" | "belly_f" | "belly_o" => (huefte, bauch, 0.5), "back" => (bauch, brust, 0.5), "belly_scale" => (bauch.clone(), bauch, 0.0), // roh
        "neckback" => (hals, kopf, 0.5), "scm" => (hals, kopf, 0.4), "ear_t" | "ear_b" | "earlobe" => (kopf.clone(), kopf, 0.0), // roh
        x if x.starts_with("sleeve") => (schulter, oben, 0.9), // roh
        // hem, trousers and legs stand still with the hips
        _ => (huefte.clone(), huefte, 0.0),
    })
}
/// Every bone of `namen` at `t` seconds, as `wer` stands there. Breathing: about 4 s, in for 42 % of it; chest and shoulders rise, the head balances it.
/// Slow swaying of trunk and head with periods that never meet, so nothing repeats visibly.
fn haltung(g: &Gelenke, namen: &[String], t: f32, wer: &Eigenart) -> Vec<Lage> {
    use std::f32::consts::{PI, TAU};
    let wo = |n: &str| g.get(n).map_or(Vec3::ZERO, |x| x.1);
    let (von, nach, k) = wer.arme(t);
    let steht = von.rumpf().lerp(nach.rumpf(), k);
    let t = t + wer.versatz;
    let ph = (t / wer.atem).fract();
    let b = wer.tief * if ph < 0.42 { 0.5 - 0.5 * (PI * ph / 0.42).cos() } else { 0.5 + 0.5 * (PI * (ph - 0.42) / 0.58).cos() };
    let w = |sek: f32, v: f32| (TAU * t / sek + v).sin();
    let (s1, s2) = (w(8.3 + 1.7 * zufall(wer.saat, 8.0), 0.0), w(5.1 + zufall(wer.saat, 9.0), 1.1));
    // the eyes are there first, head and neck follow
    let (kopf, auge, haelt) = (wer.blick(t), wer.blick(t + 0.22), wer.kopf);
    // a goalkeeper with his hands on his hips watches his box: he looks further round
    let weit = if wer.tor && nach == Huefte { 1.0 + 1.2 * k } else { 1.0 };
    let (kopf, auge) = ((kopf.0 * weit, kopf.1), (auge.0 * weit, auge.1));
    let mut m: HashMap<String, Lage> = HashMap::new();
    let mut setze = |n: &str, eltern: Option<&str>, r: Quat, v: Vec3| { // roh
        let mut l = Lage::um(r, wo(n));
        l.p += v;
        let l = eltern.and_then(|e| m.get(e)).map_or(l, |e| e.mal(l));
        m.insert(n.to_string(), l);
    };
    let bein = wer.stand(t);
    let tut = wer.geste(t);
    let an = |g: Geste, r: f32| tut.filter(|x| x.0 == g).map_or(0.0, |x| huegel(x.1, r));
    let schwung = |g: Geste| tut.filter(|x| x.0 == g).map_or(0.0, |x| x.1);
    let (neigen, nicken) = (an(Geste::Neigen, 0.35) * if zufall(wer.saat, 19.0) < 0.5 { 1.0 } else { -1.0 }, an(Geste::Nicken, 0.3) * (0.5 - 0.5 * (2.0 * TAU * schwung(Geste::Nicken)).cos()));
    let ist = |a: Arme| if nach == a { k } else { 0.0 };
    let kreis = an(Geste::Schultern, 0.25);
    let rollt = kreis * 0.022 * vec2((2.0 * TAU * schwung(Geste::Schultern)).cos(), (2.0 * TAU * schwung(Geste::Schultern)).sin());
    // his weight on one leg: the hip goes there and drops on the other side, the trunk comes back above it
    setze("dsk_hip", None, grad(0.0, wer.dreh, 0.0) * grad(0.7 * steht.x, 0.0, 1.6 * bein + 0.2 * steht.z), Quat::from_rotation_y(wer.dreh.to_radians()) * vec3(0.016 * bein, -steht.y, -0.004 * steht.x)); // roh
    setze("sk_belly", Some("dsk_hip"), grad(0.3 - 0.35 * b + 0.2 * steht.x, 0.5 * s1 + 0.08 * kopf.0, 0.45 * s1 - 2.2 * bein + 0.45 * steht.z), Vec3::ZERO); // roh
    setze("sk_chest", Some("sk_belly"), grad(0.8 - 1.7 * b + 0.1 * steht.x, 0.4 * s1 + 0.1 * kopf.0, -0.3 * s1 - 0.5 * bein + 0.35 * steht.z), Vec3::ZERO); // roh
    setze("sk_neck", Some("sk_chest"), grad(2.0 + 0.8 * b + 0.2 * s2 + 2.0 * nicken - 0.45 * steht.x, -2.8 + 0.5 * s1 + 0.3 * (kopf.0 + haelt.y), 0.4 * haelt.z + 0.6 * bein + 3.0 * neigen - 0.2 * steht.z), Vec3::ZERO); // roh
    setze("sk_head", Some("sk_neck"), grad(-2.0 + 0.85 * b + 0.35 * s2 + haelt.x + kopf.1 + 5.0 * nicken - 0.45 * steht.x + 4.0 * ist(Handschuhe), -5.2 + 0.9 * w(9.7, -0.6) + 0.5 * w(23.0, 2.0) + 0.7 * (kopf.0 + haelt.y), 0.4 * s2 + 0.6 * haelt.z + 0.5 * bein + 5.0 * neigen), Vec3::ZERO); // roh
    // the legs stand with the hips, his feet are never in the picture
    for n in ["sk_thigh_l", "sk_thigh_r", "sk_leg_l", "sk_leg_r"] { setze(n, Some("dsk_hip"), Quat::IDENTITY, Vec3::ZERO); } // roh
    let griff = |links: bool| {
        // only one hand at the collar
        let nach = if nach == Trikot && links { Haengend } else { nach };
        let bogen = match nach { Trikot => (vec3(0.0, 0.0, 0.2), vec3(0.0, 0.0, 0.7)), Dehnen => (vec3(0.2, 0.0, 0.8), vec3(0.1, 0.2, 0.9)), Huefte | Dirigieren => (Vec3::ZERO, Vec3::ZERO), Ruecken => (vec3(0.25, 0.0, 0.0), vec3(0.45, 0.0, 0.0)), _ => (Vec3::ZERO, vec3(0.0, 0.0, 0.35)) };
        Griff::von(von, links, t).zu(Griff::von(nach, links, t), k, bogen)
    };
    for s in ["_l", "_r"] { // roh
        let k = |x: &str| format!("{x}{s}"); // roh
        let (schulter, oben, unten, hand) = (k("sk_shoulder"), k("sk_upperarm"), k("sk_forearm"), k("sk_hand")); // roh
        let auf = wo(&unten) - wo(&oben);
        let x = auf.x.signum();
        let mut a = griff(x > 0.0);
        a.o.x += 0.012 * b;
        let (o, u, rolle, vor) = (a.o, a.u, a.rolle, a.vor);
        let aussen = |v: Vec3| vec3(v.x * x, v.y, v.z).normalize();
        setze(&schulter, Some("sk_chest"), Quat::IDENTITY, vec3(0.002 * x, 0.009, -0.001) * b + vec3(-0.4 * vor * x, rollt.y + 0.045 * ist(Dehnen) * if x > 0.0 { 0.0 } else { 1.0 }, vor + rollt.x)); // roh
        // the rest position holds the arms away from the body
        let ro = Quat::from_rotation_arc(auf.normalize(), aussen(o));
        setze(&oben, Some(&schulter), ro, Vec3::ZERO);
        let ziel = aussen(u);
        let ru = Quat::from_axis_angle(ziel, rolle * x) * Quat::from_rotation_arc((ro * (wo(&hand) - wo(&unten))).normalize(), ziel);
        setze(&unten, Some(&oben), ro.inverse() * ru * ro, Vec3::ZERO);
        let ganz = ru * ro;
        let (hy, hz) = (a.hand.x, a.hand.y);
        setze(&hand, Some(&unten), ganz.inverse() * grad(0.0, hy * x, hz * x) * ganz, Vec3::ZERO);
    }
    let (zu, blick) = (wer.lider.0 + (wer.lider.1 - wer.lider.0) * lid(t, wer.saat), (1.6 * w(7.7, 0.4) + auge.0 - kopf.0).to_radians());
    let griffe = [griff(true).finger, griff(false).finger];
    fn holen(n: &str, g: &Gelenke, m: &mut HashMap<String, Lage>, b: f32, (zu, blick, griffe): (f32, f32, [Vec3; 2])) -> Lage {
        if let Some(l) = m.get(n) { return *l; }
        let da = |x: &str, m: &HashMap<String, Lage>| m.get(x).copied().unwrap_or(Lage { r: Quat::IDENTITY, p: Vec3::ZERO });
        let (ort, achse) = g.get(n).map_or((Vec3::ZERO, Vec3::Z), |x| (x.1, x.2));
        let seite = if n.ends_with("_r") { "_r" } else { "_l" }; // roh
        let l = if let Some((a, z, k)) = helfer(n) {
            let (a, z) = (da(&a, m), da(&z, m));
            let r = a.r.slerp(z.r, k);
            let mut q = a.auf(ort) * (1.0 - k) + z.auf(ort) * k;
            if n.contains("pector") || n.contains("sternum") { q += a.r * vec3(0.0, 0.003, 0.009) * b; } // roh
            if n.starts_with("dsk_belly") { q.z += 0.002 * b * if n.contains("_f") { 1.0 } else { 0.3 }; } // roh
            Lage { r, p: q - r * ort }
        } else if n.starts_with("skf_") { // roh
            let kopf = da("sk_head", m); // roh
            let auge = g.get(&format!("skf_eye{seite}")).map_or(Vec3::ZERO, |x| x.1); // roh
            if n.starts_with("skf_eyelid_t") { kopf.mal(Lage::um(Quat::from_rotation_x(zu), auge)) } // roh
            else if n.starts_with("skf_eyelid_b") { kopf.mal(Lage::um(Quat::from_rotation_x(-0.14 * zu), auge)) } // roh
            else if n == format!("skf_eye{seite}") { kopf.mal(Lage::um(Quat::from_rotation_y(blick), auge)) } // roh
            else { kopf }
        } else if n.starts_with("skh_") { // roh
            let (finger_k, daumen, nah) = griffe[(seite == "_r") as usize].into(); // roh
            // fingers loosely curled, more towards the little one; close together they curl alike
            let eltern = g.get(n).and_then(|x| x.0.clone()).filter(|e| e.starts_with("skh_")); // roh
            let e = match eltern { Some(e) => holen(&e, g, m, b, (zu, blick, griffe)), None => da(&format!("sk_hand{seite}"), m) }; // roh
            let finger = [("index", 0.42), ("middle", 0.52), ("ring", 0.6), ("pinky", 0.66)].iter().find(|f| n.contains(f.0)).map_or(if n.contains("thumb") { daumen } else { 0.0 }, |f| (f.1 + (0.52 - f.1) * 0.8 * nah) * finger_k); // roh
            let glied = if n.contains("_mcp") { 0.8 } else if n.contains("_pip") { 1.2 } else if n.contains("_dip") { 0.7 } else { 0.0 }; // roh
            // the rest position spreads the fingers and holds the thumb up; crossed arms lay them together, the thumb along the hand
            let eng = if nah > 0.0 && n.contains("_mcp") && !n.contains("thumb") && !n.contains("middle") { // roh
                let weg = |f: &str| Some((g.get(&format!("skh_{f}_pip{seite}"))?.1 - g.get(&format!("skh_{f}_mcp{seite}"))?.1).normalize_or_zero()); // roh
                let f = ["index", "ring", "pinky"].into_iter().find(|f| n.contains(f)).unwrap_or("ring"); // roh
                weg(f).zip(weg("middle")).map_or(Quat::IDENTITY, |(a, z)| Quat::IDENTITY.slerp(Quat::from_rotation_arc(a, z), nah)) // roh
            } else if nah > 0.0 && n.contains("thumb_mata") { // roh
                let wo = |f: &str| g.get(&format!("skh_{f}{seite}")).map(|x| x.1); // roh
                wo("thumb_pip").zip(wo("index_pip")).zip(wo("index_mcp")).map_or(Quat::IDENTITY, |((d, z), a)| Quat::IDENTITY.slerp(Quat::from_rotation_arc((d - ort).normalize_or(Vec3::Z), (z - a).normalize_or(Vec3::Z)), 0.9 * nah)) // roh
            } else { Quat::IDENTITY };
            e.mal(Lage::um(Quat::from_axis_angle(achse.normalize_or_zero(), -finger * glied) * eng, ort))
        } else { da("sk_chest", m) }; // roh
        m.insert(n.to_string(), l);
        l
    }
    namen.iter().map(|n| holen(n, g, &mut m, b, (zu, blick, griffe))).collect()
}

// ---------------------------------------------------------------- drawing

#[repr(C)]
#[derive(Clone, Copy)]
struct Ecke { v: Vec3, n: Vec3, t: Vec4, uv: [f32; 4] }
const VERTEX: &str = r#"#version 100
attribute vec3 v; attribute vec3 n; attribute vec4 t; attribute vec4 uv;
uniform mat4 mvp; uniform mat4 schatten;
varying highp vec3 fv; varying mediump vec3 fn; varying mediump vec4 ft; varying highp vec4 fuv; varying highp vec3 fs;
void main(){ gl_Position=mvp*vec4(v,1.0); fv=v; fn=n; ft=t; fuv=uv; vec4 s=schatten*vec4(v+n*0.006,1.0); fs=s.xyz*0.5+0.5; }"#;
const TIEFE: &str = r#"#version 100
precision highp float;
varying highp vec4 fuv; uniform sampler2D farbe; uniform vec4 stoff;
void main(){ if(texture2D(farbe,fuv.xy).a<stoff.x) discard; vec3 e=fract(gl_FragCoord.z*vec3(1.0,255.0,65025.0)); gl_FragColor=vec4(e-e.yzz*vec3(1.0/255.0,1.0/255.0,0.0),1.0); }"#;
const FRAGMENT: &str = r#"#version 100
precision highp float;
varying highp vec3 fv; varying mediump vec3 fn; varying mediump vec4 ft; varying highp vec4 fuv; varying highp vec3 fs;
uniform sampler2D farbe; uniform sampler2D normale; uniform sampler2D dunkel; uniform sampler2D farbe2;
uniform vec4 stoff; uniform vec4 ton; uniform vec4 auge;
float tiefe(vec2 p){ return dot(texture2D(dunkel,p).rgb,vec3(1.0,1.0/255.0,1.0/65025.0)); }
float wurf(vec2 p){ return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453); }
float korn(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.0-2.0*f); return mix(mix(wurf(i),wurf(i+vec2(1.0,0.0)),f.x),mix(wurf(i+vec2(0.0,1.0)),wurf(i+1.0),f.x),f.y); }
float licht(){ float s=0.0,d=6.2832*wurf(gl_FragCoord.xy); for(int i=0;i<20;i++){ float r=sqrt((float(i)+0.5)/20.0)*7.0/1024.0,w=float(i)*2.39996+d; s+=step(fs.z-0.004,tiefe(fs.xy+r*vec2(cos(w),sin(w)))); } return s/20.0; }
float glanz(vec3 n,vec3 b,vec3 l,float r){ vec3 h=normalize(l+b); float a=r*r,q=max(dot(n,h),0.0),d=q*q*(a*a-1.0)+1.0,nl=max(dot(n,l),0.0),nb=max(dot(n,b),0.05),k=(r+1.0)*(r+1.0)/8.0; return a*a/(d*d)*nl/(4.0*(nl*(1.0-k)+k)*(nb*(1.0-k)+k))*(0.2+0.8*pow(1.0-max(dot(h,b),0.0),5.0)*5.0+0.8); }
vec3 aces(vec3 x){ return clamp(x*(2.51*x+0.03)/(x*(2.43*x+0.59)+0.14),0.0,1.0); }
void main(){
  vec4 c=texture2D(farbe,fuv.xy);
  if(c.a<stoff.x) discard;
  if(auge.w>0.5) c.rgb=texture2D(farbe2,fuv.zw).rgb;
  bool haut=stoff.w>1.5;
  vec3 a=pow(c.rgb,vec3(2.2))*ton.rgb;
  vec3 g0=normalize(fn), n=g0, b=normalize(auge.xyz-fv);
  float r=stoff.z, f0=0.028;
  // hair cards lie flat: a shine like on cloth would show them as grey patches
  if(stoff.w>1.1&&stoff.w<1.4){ f0=0.006+0.10*dot(a,vec3(0.3,0.6,0.1)); r=0.75; }
  if(stoff.y>0.0){
    vec4 m4=texture2D(normale,stoff.y>1.5?fuv.zw:fuv.xy); vec2 m=m4.rg*2.0-1.0;
    if(haut){
      // pores and fine blotches: the game's skin is smooth at this size
      float p1=korn(fuv.xy*560.0),p2=korn(fuv.yx*560.0+31.7),p3=korn(fuv.xy*1150.0+7.0),p4=korn(fuv.yx*1150.0+3.0);
      m=m*1.15+(vec2(p1,p2)-0.5)*0.17+(vec2(p3,p4)-0.5)*0.13;
      float fl=korn(fuv.xy*95.0)*0.6+korn(fuv.xy*230.0+5.0)*0.4-0.5;
      a*=1.0+vec3(0.10,0.17,0.17)*fl; a*=0.965+0.07*p3;
      r=clamp(m4.b*0.72+0.10+(p1-0.5)*0.12,0.36,0.9); f0=0.018+0.024*m4.a;
      // short hair painted on the head does not shine like skin
      float haar=1.0-smoothstep(0.008,0.045,dot(a,vec3(0.3,0.6,0.1))); f0*=1.0-0.9*haar; r=mix(r,0.9,haar);
    } else if(stoff.w>0.5&&stoff.y>1.5) m*=1.1;
    if(dot(ft.xyz,ft.xyz)>0.1){ vec3 t=normalize(ft.xyz-n*dot(ft.xyz,n)); vec3 q=cross(n,t)*sign(ft.w); n=normalize(t*m.x+q*m.y+n*sqrt(max(1.0-dot(m,m),0.05))); }
  }
  if(!gl_FrontFacing&&stoff.w>0.5){ n=-n; g0=-g0; }
  vec3 l=normalize(vec3(0.95,1.75,3.0)), f=normalize(vec3(-3.2,0.5,2.2)), r1=normalize(vec3(-2.6,1.3,-1.6)), r2=normalize(vec3(2.8,1.2,-1.4));
  float s=licht(), nl=dot(n,l), oben=n.y*0.5+0.5;
  // skin: the edge of light and shade is soft and a little redder
  vec3 d=haut?max((vec3(nl)+vec3(0.30,0.13,0.09))/vec3(1.30,1.13,1.09),0.0):vec3(max(nl,0.0));
  vec3 sch=haut?pow(vec3(s),vec3(0.75,1.0,1.08)):vec3(s);
  vec3 e=vec3(1.0,0.965,0.92)*1.72*d*sch+vec3(0.93,0.96,1.0)*0.30*max(dot(n,f)*0.7+0.3,0.0)+vec3(0.9,0.95,1.0)*(0.42*max(dot(n,r1),0.0)+0.42*max(dot(n,r2),0.0));
  e+=mix(vec3(0.15,0.13,0.125),vec3(0.40,0.41,0.43),oben)*(0.62+0.38*s)*1.05;
  vec3 g=a*e;
  g+=(f0*(1.9*glanz(n,b,l,r)*s+0.45*glanz(n,b,f,r)+0.5*glanz(n,b,r1,r)+0.5*glanz(n,b,r2,r)))*vec3(1.0,0.98,0.95);
  if(stoff.w<0.25&&stoff.z<0.2) g+=smoothstep(0.985,0.997,dot(reflect(-b,g0),normalize(vec3(0.3,1.2,2.6))))*0.5;
  float o=c.a*ton.a; if(stoff.x<0.3&&stoff.x>0.0) o=min(o,1.0); else o=1.0;
  gl_FragColor=vec4(pow(aces(g*0.80),vec3(1.0/2.2)),o);
}"#;
/// The finished picture: the large one at half size, faded out below and at the side, with a soft shadow behind him.
/// ton: shadow strength, its shift (x, y), its softness; stoff: fade below from … to, fade at the right from … to; auge.x: fade at the left up to.
const FERTIG: &str = r#"#version 100
precision highp float;
varying highp vec4 fuv; uniform sampler2D farbe; uniform vec4 stoff; uniform vec4 ton; uniform vec4 auge;
void main(){ vec2 p=fuv.xy; vec4 c=texture2D(farbe,p); float s=0.0;
  if(ton.x>0.0){ for(int i=0;i<40;i++){ float r=sqrt((float(i)+0.5)/40.0)*ton.w,w=float(i)*2.39996; vec2 q=p-ton.yz+r*vec2(cos(w)*1.9,sin(w)); if(q.x>0.0&&q.x<1.0&&q.y<1.0) s+=texture2D(farbe,q).a; } s*=ton.x/40.0; }
  float v=smoothstep(stoff.x,stoff.y,p.y)*(1.0-smoothstep(stoff.z,stoff.w,p.x))*(auge.x>0.0?smoothstep(0.0,auge.x,p.x):1.0);
  float a=c.a+(1.0-c.a)*s; gl_FragColor=vec4(c.rgb/max(a,0.001),a*v); }"#;
#[repr(C)]
struct Werte { mvp: Mat4, schatten: Mat4, stoff: Vec4, ton: Vec4, auge: Vec4 }

struct Werk { tiefe: Pipeline, bild: Pipeline, haar: Pipeline, wimper: Pipeline, saum: Pipeline, fertig: Pipeline, schatten: (TextureId, TextureId, RenderPass), weiss: TextureId, flaeche: Bindings }
const SCHATTEN: u32 = 1024;
fn bildtextur(ctx: &mut dyn RenderingBackend, (w, h, d): &(u32, u32, Vec<u8>)) -> TextureId {
    let t = ctx.new_texture_from_data_and_format(d, TextureParams { width: *w, height: *h, format: TextureFormat::RGBA8, wrap: TextureWrap::Repeat, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::Linear, allocate_mipmaps: true, ..Default::default() });
    ctx.texture_generate_mipmaps(t);
    t
}
fn ziel(ctx: &mut dyn RenderingBackend, w: u32, h: u32) -> (TextureId, TextureId, RenderPass) {
    let p = TextureParams { width: w, height: h, format: TextureFormat::RGBA8, wrap: TextureWrap::Clamp, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, ..Default::default() };
    let f = ctx.new_render_texture(p);
    let t = ctx.new_render_texture(TextureParams { format: TextureFormat::Depth, min_filter: FilterMode::Nearest, mag_filter: FilterMode::Nearest, ..p });
    (f, t, ctx.new_render_pass(f, Some(t)))
}
fn ziele_weg(ctx: &mut dyn RenderingBackend, b: Option<((u32, u32), [(TextureId, TextureId, RenderPass); 2])>) {
    for (_, _, p) in b.into_iter().flat_map(|b| b.1) { ctx.delete_render_pass(p); } // its two pictures go with it
}
impl Werk {
    /// One of the three programs, TIEFE, FRAGMENT and FERTIG: translating one takes a while, so they come one a frame.
    fn programm(ctx: &mut dyn RenderingBackend, frag: &str) -> Option<ShaderId> {
        let meta = ShaderMeta { images: vec!["farbe".into(), "normale".into(), "dunkel".into(), "farbe2".into()], uniforms: UniformBlockLayout { uniforms: vec![UniformDesc::new("mvp", UniformType::Mat4), UniformDesc::new("schatten", UniformType::Mat4), UniformDesc::new("stoff", UniformType::Float4), UniformDesc::new("ton", UniformType::Float4), UniformDesc::new("auge", UniformType::Float4)] } }; // roh
        ctx.new_shader(ShaderSource::Glsl { vertex: VERTEX, fragment: frag }, meta).map_err(|e| eprintln!("figur: {e:?}")).ok() // roh
    }
    fn neu(ctx: &mut dyn RenderingBackend, [tiefe, bild, fertig]: [ShaderId; 3]) -> Werk {
        let attribute = [VertexAttribute::new("v", VertexFormat::Float3), VertexAttribute::new("n", VertexFormat::Float3), VertexAttribute::new("t", VertexFormat::Float4), VertexAttribute::new("uv", VertexFormat::Float4)]; // roh
        let werk = |ctx: &mut dyn RenderingBackend, s: ShaderId, p: PipelineParams| ctx.new_pipeline(&[BufferLayout::default()], &attribute, s, p);
        let fest = PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true, front_face_order: FrontFaceOrder::Clockwise, cull_face: CullFace::Back, ..Default::default() };
        let beide = PipelineParams { cull_face: CullFace::Nothing, ..fest };
        let mischen = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
        let tiefe = werk(ctx, tiefe, beide);
        let haar = werk(ctx, bild, beide);
        // where he is, the target stays opaque: only the colours are blended
        let wimper = werk(ctx, bild, PipelineParams { depth_write: false, color_blend: Some(mischen), alpha_blend: Some(BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)), ..beide });
        // the ends of the hair also stand before the empty ground. They keep their depth: without it miniquad does not ask for
        // the depth either, and the hair at the back of the head would lie over the face
        let saum = werk(ctx, bild, PipelineParams { color_blend: Some(mischen), alpha_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha))), ..beide });
        let fertig = werk(ctx, fertig, PipelineParams { depth_test: Comparison::Always, depth_write: false, ..beide });
        let bild = werk(ctx, bild, fest);
        let schatten = ziel(ctx, SCHATTEN, SCHATTEN);
        let weiss = ctx.new_texture_from_rgba8(1, 1, &[255; 4]);
        let e = |x: f32, y: f32| Ecke { v: vec3(x, y, 0.0), n: Vec3::Z, t: Vec4::ZERO, uv: [x * 0.5 + 0.5, y * 0.5 + 0.5, 0.0, 0.0] };
        let vb = ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&[e(-1.0, -1.0), e(1.0, -1.0), e(1.0, 1.0), e(-1.0, 1.0)]));
        let ib = ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&[0u16, 1, 2, 0, 2, 3]));
        Werk { tiefe, bild, haar, wimper, saum, fertig, schatten, weiss, flaeche: Bindings { vertex_buffers: vec![vb], index_buffer: ib, images: vec![weiss; 4] } }
    }
}
/// How long a picture can be, in heights of the usual one (head to hips): at the end his thighs have faded out. And from
/// where on his shorts can be seen in it.
pub const LANG: f32 = 1.6;
const BEINE_AB: f32 = 1.05;
/// The fade at the lower edge, from … to in parts of the picture's height, and the one at the side.
/// Short, he is all there above it (Fabian 29.12.: "fades too much everywhere"); every page uses this one.
const RAND: Vec4 = vec4(0.01, 0.11, 0.95, 1.0);
/// From where to where a crest behind his picture `r` fades out: it is gone where he begins to, else it would show through him.
/// shortcut: without shorts and legs in the game folder a high picture fades earlier (malen), pass that on when it shows
pub fn wappen_verlauf(r: Rect) -> (f32, f32) { let bis = r.y + r.h * (1.0 - RAND.y); (bis - 0.12 * r.h, bis) }
/// The camera to his right, he looks past it to the page; a wider column shows more beside him, not a larger head. `lang`:
/// the picture's height in usual ones; a longer or shorter one keeps his head as it is and ends further down or up.
fn kamera(breit: f32, lang: f32) -> (Vec3, Mat4) {
    let (auge, blick) = (vec3(-0.80, 1.55, 1.99), vec3(0.070, 1.435, 0.0));
    let ausschnitt = Mat4::from_translation(vec3(0.0, (lang - 1.0) / lang, 0.0)) * Mat4::from_scale(vec3(1.0, 1.0 / lang, 1.0));
    (auge, ausschnitt * Mat4::perspective_rh_gl(24f32.to_radians(), breit * lang, 0.3, 8.0) * Mat4::look_at_rh(auge, blick, Vec3::Y))
}
/// The figure on the graphics card, with its own picture (twice the size it is shown in: smooth edges).
struct Figur { roh: Roh, texturen: Vec<TextureId>, puffer: Vec<Bindings>, ecken: Vec<Vec<Ecke>>, bild: Option<((u32, u32), [(TextureId, TextureId, RenderPass); 2])>, weit: (f32, f32) }
impl Figur {
    /// `texturen`: the pictures of `roh` in their order.
    fn neu(ctx: &mut dyn RenderingBackend, w: &Werk, mut roh: Roh, texturen: Vec<TextureId>) -> Figur {
        let ecken = std::mem::take(&mut roh.ecken);
        let puffer = roh.teile.iter().zip(&ecken).map(|(t, e)| Bindings {
            vertex_buffers: vec![ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::slice(e))],
            index_buffer: ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&t.netz.f)),
            images: vec![texturen[t.farbe], t.normal.map_or(w.weiss, |n| texturen[n]), w.schatten.0, t.farbe2.map_or(w.weiss, |n| texturen[n])],
        }).collect();
        Figur { roh, texturen, puffer, ecken, bild: None, weit: (0.0, 1.0) }
    }
    /// Another shirt: only its picture changes.
    fn anziehen(&mut self, ctx: &mut dyn RenderingBackend, bild: &(u32, u32, Vec<u8>)) {
        let (alt, neu) = (self.texturen[HEMD], bildtextur(ctx, bild));
        for i in self.puffer.iter_mut().flat_map(|p| &mut p.images).filter(|i| **i == alt) { *i = neu; }
        self.texturen[HEMD] = neu;
        ctx.delete_texture(alt);
    }
    fn weg(self, ctx: &mut dyn RenderingBackend) {
        for t in self.texturen { ctx.delete_texture(t); }
        for p in self.puffer { ctx.delete_buffer(p.vertex_buffers[0]); ctx.delete_buffer(p.index_buffer); }
        ziele_weg(ctx, self.bild);
    }
    /// Moves the vertices to the pose of `wer` at `t`; `breit`: width by height of his picture.
    /// false: a point of the face has gone astray, he must not be shown.
    fn bewegen(&mut self, ctx: &mut dyn RenderingBackend, t: f32, wer: &Eigenart, breit: f32, lang: f32) -> bool {
        let mvp = kamera(breit, lang).1;
        let mut weit = (0.5f32, 0.5f32);
        let lagen: Vec<(Mat3, Vec3)> = haltung(&self.roh.gelenke, &self.roh.namen, t, wer).into_iter().map(|l| (Mat3::from_quat(l.r), l.p)).collect();
        let kopf = self.roh.kopf(&lagen);
        for ((teil, e), p) in self.roh.teile.iter().zip(&mut self.ecken).zip(&self.puffer).filter(|x| !x.0.0.bein || lang > BEINE_AB) {
            let n = &teil.netz;
            for (i, e) in e.iter_mut().enumerate() {
                let r;
                (r, e.v) = teil.bewegt(&lagen, i);
                if verirrt(teil, e.v, kopf) { return false; }
                // where he fades out he counts less and less: a hand coming up from there must not make him jump
                let c = mvp * e.v.extend(1.0);
                let da = (((c.y / c.w + 1.0) / 2.0 - RAND.x) / (RAND.y - RAND.x)).clamp(0.0, 1.0);
                let x = 0.5 + c.x / c.w / 2.0 * da;
                weit = (weit.0.min(x), weit.1.max(x));
                e.n = r * n.n[i];
                e.t = (r * n.t[i].truncate()).extend(n.t[i].w);
            }
            ctx.buffer_update(p.vertex_buffers[0], BufferSource::slice(e));
        }
        self.weit = weit;
        true
    }
    /// Draws the figure into its own picture of `gr` pixels, see-through around him; `lang`: kamera, `schein`, `links` (fade at the left): FERTIG.
    fn malen(&mut self, ctx: &mut dyn RenderingBackend, w: &Werk, gr: (u32, u32), lang: f32, schein: Vec4, links: f32) -> TextureId {
        if self.bild.as_ref().is_none_or(|b| b.0 != gr) {
            ziele_weg(ctx, self.bild.take());
            self.bild = Some((gr, [ziel(ctx, gr.0 * 2, gr.1 * 2), ziel(ctx, gr.0, gr.1)]));
        }
        let [(gross, _, pass), (bild, _, klein)] = self.bild.as_ref().unwrap().1;
        let (auge, mvp) = kamera(gr.0 as f32 / gr.1 as f32, lang);
        let von = vec3(0.0, 1.35, 0.0) + vec3(1.2, 2.1, 3.6).normalize() * 3.0;
        // with his legs the light reaches further down
        let schatten = Mat4::orthographic_rh_gl(-0.62, 0.62, if lang > BEINE_AB { -0.95 } else { -0.62 }, 0.62, 1.5, 4.5) * Mat4::look_at_rh(von, vec3(0.0, 1.35, 0.0), Vec3::Y);
        let stoff = |t: &Teil| { let normal = match (t.normal, t.art) { (None, _) => 0.0, (_, Art::Stoff) => 2.0, _ => 1.0 };
            match t.art { Art::Stoff => vec4(0.0, normal, 0.85, 1.0), Art::Haut => vec4(0.0, normal, 0.55, 2.0), Art::Haar => vec4(0.45, normal, 0.62, 1.25), Art::Auge => vec4(0.0, 0.0, 0.12, 0.0), Art::Wimper => vec4(0.02, 0.0, 0.8, 0.0), Art::Mund => vec4(0.0, 0.0, 0.4, 0.0) } };
        ctx.begin_pass(Some(w.schatten.2), PassAction::clear_color(1.0, 1.0, 1.0, 1.0));
        ctx.apply_pipeline(&w.tiefe);
        for (t, p) in self.roh.teile.iter().zip(&self.puffer).filter(|x| x.0.art != Art::Wimper && (!x.0.bein || lang > BEINE_AB)) {
            // not the shadow picture itself while it is being drawn
            ctx.apply_bindings(&Bindings { images: vec![p.images[0], w.weiss, w.weiss, w.weiss], ..p.clone() });
            ctx.apply_uniforms(UniformsSource::table(&Werte { mvp: schatten, schatten, stoff: stoff(t), ton: Vec4::ONE, auge: Vec4::ZERO }));
            ctx.draw(0, t.netz.f.len() as i32, 1);
        }
        ctx.end_render_pass();
        ctx.begin_pass(Some(pass), PassAction::clear_color(0.0, 0.0, 0.0, 0.0));
        for (t, p) in self.roh.teile.iter().zip(&self.puffer).filter(|x| !x.0.bein || lang > BEINE_AB) {
            ctx.apply_pipeline(match t.art { Art::Wimper => &w.wimper, Art::Haar | Art::Stoff => &w.haar, _ if t.netz.alpha & 0x20 != 0 => &w.haar, _ => &w.bild });
            ctx.apply_bindings(p);
            ctx.apply_uniforms(UniformsSource::table(&Werte { mvp, schatten, stoff: stoff(t), ton: t.ton.extend(1.0), auge: auge.extend(t.farbe2.is_some() as u8 as f32) }));
            ctx.draw(0, t.netz.f.len() as i32, 1);
        }
        // the hair stands with its dense parts; now its soft ends over them
        ctx.apply_pipeline(&w.saum);
        for (t, p) in self.roh.teile.iter().zip(&self.puffer).filter(|x| x.0.art == Art::Haar) {
            ctx.apply_bindings(p);
            ctx.apply_uniforms(UniformsSource::table(&Werte { mvp, schatten, stoff: vec4(0.02, stoff(t).y, 0.62, 1.25), ton: Vec4::ONE, auge: auge.extend(t.farbe2.is_some() as u8 as f32) }));
            ctx.draw(0, t.netz.f.len() as i32, 1);
        }
        ctx.end_render_pass();
        // no shorts and legs in this game folder: he fades out above the hem, not at the picture's end
        let mut rand = RAND;
        if lang > 1.0 && !self.roh.teile.iter().any(|t| t.bein) { let u = 1.0 - 1.0 / lang; (rand.x, rand.y) = (u + rand.x / lang, u + rand.y / lang); }
        ctx.begin_pass(Some(klein), PassAction::clear_color(0.0, 0.0, 0.0, 0.0));
        ctx.apply_pipeline(&w.fertig);
        ctx.apply_bindings(&Bindings { images: vec![gross, w.weiss, w.weiss, w.weiss], ..w.flaeche.clone() });
        ctx.apply_uniforms(UniformsSource::table(&Werte { mvp: Mat4::IDENTITY, schatten: Mat4::IDENTITY, stoff: rand, ton: schein, auge: vec4(links, 0.0, 0.0, 0.0) }));
        ctx.draw(0, 6, 1);
        ctx.end_render_pass();
        bild
    }
}

/// Hands freed memory back to the system: unpacking a player takes a lot for a moment, and glibc keeps it (measured: some
/// 500 MB after twenty profiles). Other systems do it by themselves.
fn speicher_zurueck() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        unsafe extern "C" { fn malloc_trim(rest: usize) -> i32; } // roh
        unsafe { malloc_trim(0); }
    }
}
/// CALCIOM_BILDZEIT=1 (main.rs, slow frames): a step of the figures that took longer than 3 ms on stderr.
fn gemessen<T>(schritt: &str, tun: impl FnOnce() -> T) -> T {
    let t = std::time::Instant::now();
    let fertig = tun();
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    if ms > 3.0 && std::env::var_os("CALCIOM_BILDZEIT").is_some() { eprintln!("Figur, {schritt}: {ms:.0} ms"); } // roh
    fertig
}
/// A figure shown or on its way: read on a thread, then its pictures go onto the graphics card, one a frame. Fehlt: this one
/// cannot be shown (a file is missing or broken).
enum Stand { Laedt(mpsc::Receiver<Result<Roh, String>>), Hoch(Box<Roh>, Vec<TextureId>), Da(Box<Figur>), Fehlt }
/// The programs of the graphics card on their way: those translated so far, all of them ready, or this card cannot.
enum Werkstatt { Baut(Vec<ShaderId>), Da(Box<Werk>), Fehlt }
/// Player, team (the game's ids), as goalkeeper.
pub type Wer = (u32, u32, bool);
/// One player in STAND. `alt`: frames since he was last asked for. `uhr`: his own time, which stands still in a pause so he
/// goes on where he stopped. `runde`: drawn anew each time, so he does not stand there the same way every time. `zuletzt`: when his
/// picture was last drawn, `gezeigt`: how (size in pixels, shadow, turn, `lang`). `hemd`: the kit number he wears once `anziehen` has
/// asked for one, `hemd_neu`: the one being read.
struct Eintrag { hemd: Option<u8>, hemd_neu: Option<(u8, mpsc::Receiver<Option<(u32, u32, Vec<u8>)>>)>, wer: Wer, stand: Stand, alt: u8, uhr: f32, runde: f32, zuletzt: f32, gezeigt: Option<((u32, u32), f32, f32, f32)> }
thread_local! {
    static STAND: std::cell::RefCell<(Werkstatt, Vec<Eintrag>)> = const { std::cell::RefCell::new((Werkstatt::Baut(vec![]), vec![])) };
    /// Another window is in front: the figures stand still.
    static HINTEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// FL27 is being played in front of CalcioM: nothing new is read or goes onto the graphics card (Fabian 29.12.: with FL27
/// open the 3D players show too).
pub fn ruht() -> bool { HINTEN.get() && crate::fl27::laeuft_gemerkt() }
/// Is a new picture due `seit` seconds after the last one? About 30 a second. If another figure has already moved in this
/// frame (`schon`) he waits for the next one, so the work is spread; not when the frames themselves (`bild` seconds) are slow.
fn faellig(seit: f32, schon: bool, bild: f32) -> bool { seit >= if schon && bild < 0.025 { 0.045 } else { 0.029 } }

/// Whether player `id` has a 3D face in the person's game (false while the archives are still being listed).
pub fn hat(sider: &Path, id: u32) -> bool { verzeichnis(sider).is_some_and(|v| v.contains_key(&format!("{GESICHT}{id}/#win/face.fpk"))) } // roh

/// Are the game's files listed and the programs for the graphics card made? Before that `hat` knows nobody.
pub fn bereit(sider: &Path) -> bool { verzeichnis(sider).is_some() && STAND.with(|s| matches!(s.borrow().0, Werkstatt::Da(_))) }

/// Players as they look at `t` seconds, each with how far he is turned (degrees, plus: to his left) and in his own picture
/// of `gr` pixels, `lang` times as high as the usual one from head to hips (at most LANG). None: not there (yet), the caller shows the photo. The picture
/// is see-through around him, with a soft shadow of the strength `schatten` (0: none). While another
/// window is in front they stand still; if FL27 runs too, none is loaded then (`ruht`).
pub fn gruppe(sider: &Path, wer: &[(Wer, f32)], gr: (u32, u32), lang: f32, t: f32, schatten: f32) -> Vec<Option<Texture2D>> {
    let Some(v) = verzeichnis(sider) else { return vec![None; wer.len()] };
    STAND.with(|s| {
        let (werk, stand) = &mut *s.borrow_mut();
        let ctx: &mut dyn RenderingBackend = unsafe { macroquad::window::get_internal_gl().quad_context };
        let Werkstatt::Da(w) = werk else { return vec![None; wer.len()] };
        // one picture a frame goes onto the graphics card, so the page does not stutter
        let mut neu = false;
        let mut schon = false;
        let (ruht, bild_s) = (ruht(), macroquad::time::get_frame_time());
        let pause = HINTEN.get();
        wer.iter().enumerate().map(|(platz, &(x, dreh))| {
            let da = stand.iter().position(|y| y.wer == x);
            if da.is_none() && ruht { return None; }
            let i = da.unwrap_or_else(|| {
                let (sender, empfang) = mpsc::channel();
                let v = v.clone();
                std::thread::spawn(move || { let _ = sender.send(trikotdateien(x.1, x.2).ok_or_else(|| "Trikot".to_string()).and_then(|k| laden(&v, x.0, &k, x.2))); speicher_zurueck(); }); // roh
                stand.push(Eintrag { hemd: None, hemd_neu: None, wer: x, stand: Stand::Laedt(empfang), alt: 1, uhr: 0.0, runde: rand::random::<f32>() * 1000.0, zuletzt: t, gezeigt: None });
                stand.len() - 1
            });
            // already in this frame's picture: a second one would draw over it
            if std::mem::replace(&mut stand[i].alt, 0) == 0 { return None; }
            // everybody in a scene goes through the first one's round
            let runde = stand.iter().find(|y| y.wer == wer[0].0).map_or(stand[i].runde, |y| y.runde);
            let Eintrag { stand: st, uhr, zuletzt, gezeigt, .. } = &mut stand[i];
            if let Stand::Laedt(e) = st {
                if ruht { return None; }
                match e.try_recv() {
                    Ok(Ok(r)) => *st = Stand::Hoch(Box::new(r), vec![]),
                    Err(mpsc::TryRecvError::Empty) => {}
                    e => {
                        let was = if let Ok(Err(w)) = e { format!("{w} fehlt oder ist nicht lesbar") } else { "abgebrochen".into() }; // roh
                        crate::fl27::log(&format!("Figur {} (Verein {}) nicht geladen, es bleibt beim Foto: {was}", x.0, x.1)); // roh
                        *st = Stand::Fehlt;
                    }
                }
                return None;
            }
            if let Stand::Hoch(r, texturen) = st {
                if ruht || std::mem::replace(&mut neu, true) { return None; }
                if let Some(b) = r.bilder.get_mut(texturen.len()) { texturen.push(gemessen("Textur", || bildtextur(ctx, &std::mem::take(b)))); return None; } // roh
                let Stand::Hoch(r, texturen) = std::mem::replace(st, Stand::Fehlt) else { return None };
                *st = Stand::Da(Box::new(gemessen("Netze", || Figur::neu(ctx, w, *r, texturen)))); // roh
                // CALCIOM_BILDZEIT=1 (main.rs, slow frames): also when a figure is there and how long it took
                if std::env::var_os("CALCIOM_BILDZEIT").is_some() { eprintln!("Figur {}: {:.0} ms, {t:.2} s", x.0, (t - *zuletzt) * 1000.0); } // roh
                // his first picture takes a frame of its own
                return None;
            }
            let Stand::Da(f) = st else { return None };
            let wie = Some((gr, schatten, dreh, lang));
            // another size, shadow or turn is drawn at once, also in a pause
            if *gezeigt == wie && (pause || !faellig(t - *zuletzt, schon, bild_s)) {
                if let Some(b) = &f.bild { return Some(Texture2D::from_miniquad_texture(b.1[1].0)); }
            }
            // after a pause he goes on where he stopped
            if !pause { *uhr += (t - *zuletzt).clamp(0.0, 0.1); }
            (*zuletzt, *gezeigt, schon) = (t, wie, true);
            if !gemessen("Haltung", || f.bewegen(ctx, *uhr, &Eigenart { lider: f.roh.lider, ..Eigenart::neu(x.0, dreh, x.2, platz as u32, runde) }, gr.0 as f32 / gr.1 as f32, lang)) { // roh
                crate::fl27::log(&format!("3D player {}: his face model is damaged, the photo is shown", x.0)); // roh
                *st = Stand::Fehlt;
                return None;
            }
            // facing us he stands at the page's edge; turned, a hand in front of him must not end in a hard line
            Some(Texture2D::from_miniquad_texture(gemessen("Bild", || f.malen(ctx, w, gr, lang, vec4(schatten, 0.03, -0.012, 0.035), if dreh == 0.0 { 0.0 } else { 0.04 })))) // roh
        }).collect()
    })
}
/// His picture was read back at once (standbild.rs): it may be drawn over in this same frame.
pub fn nochmal(id: u32, team: u32) { STAND.with(|s| if let Some(e) = s.borrow_mut().1.iter_mut().find(|e| (e.wer.0, e.wer.1) == (id, team)) { e.alt = 1; }) }
/// From where to where player `id` of `team` reaches across his picture as last drawn, hands and elbows too (0..1 of its width).
pub fn weit(id: u32, team: u32) -> Option<(f32, f32)> {
    STAND.with(|s| s.borrow().1.iter().find(|e| (e.wer.0, e.wer.1) == (id, team)).and_then(|e| if let Stand::Da(f) = &e.stand { Some(f.weit) } else { None }))
}
/// Player `id` of `team` in kit number `nr` (trikots::von_team), asked for in every frame. He keeps his shirt until the new
/// one is read. True once he has worn a kit asked for; a goalkeeper's shirt is not picked, a kit without a picture changes nothing.
/// shortcut: the collar stays that of his first kit, load its model too when it shows
pub fn anziehen(id: u32, team: u32, nr: u8) -> bool {
    STAND.with(|s| {
        let stand = &mut s.borrow_mut().1;
        let Some(e) = stand.iter_mut().find(|e| (e.wer.0, e.wer.1) == (id, team)) else { return false };
        let Stand::Da(f) = &mut e.stand else { return false };
        if e.wer.2 || e.hemd == Some(nr) { return true; }
        let alle = crate::trikots::von_team(team);
        let Some(q) = alle.get(nr as usize).and_then(|t| t.textur.clone()) else { return true };
        // he came in the first kit that has a picture
        if e.hemd.is_none() && alle.iter().position(|t| t.textur.is_some()) == Some(nr as usize) { e.hemd = Some(nr); return true; }
        match &e.hemd_neu {
            Some((n, empfang)) if *n == nr => match empfang.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {}
                b => {
                    if let Ok(Some(b)) = b { f.anziehen(unsafe { macroquad::window::get_internal_gl().quad_context }, &b); }
                    (e.hemd, e.hemd_neu, e.gezeigt) = (Some(nr), None, None);
                }
            },
            _ if ruht() => {}
            _ => {
                let (sender, empfang) = mpsc::channel();
                std::thread::spawn(move || { let _ = sender.send(trikotbild(&q)); });
                e.hemd_neu = Some((nr, empfang));
            }
        }
        e.hemd.is_some()
    })
}
/// From the program's start on, one step a frame: the game's files are listed (on a thread), then, if the bodies are there,
/// the programs for the graphics card are made, so the first figure does not wait for them.
fn vorbereiten(werk: &mut Werkstatt) {
    let Werkstatt::Baut(fertig) = werk else { return };
    if ruht() || !verzeichnis(&crate::fl27::sider()).is_some_and(|v| v.contains_key(KOERPER)) { return; }
    let ctx: &mut dyn RenderingBackend = unsafe { macroquad::window::get_internal_gl().quad_context };
    match fertig[..] {
        [a, b, c] => *werk = Werkstatt::Da(Box::new(gemessen("Werk", || Werk::neu(ctx, [a, b, c])))), // roh
        _ => match gemessen("Programm", || Werk::programm(ctx, [TIEFE, FRAGMENT, FERTIG][fertig.len()])) { Some(p) => fertig.push(p), None => { crate::fl27::log("Figuren: die Grafikkarte nimmt das Programm nicht an, es bleibt bei Fotos"); *werk = Werkstatt::Fehlt; } }, // roh
    }
}
/// At the start of every frame: a figure no page or window has asked for in the last three (while FL27 runs: in
/// the last one) leaves the graphics card.
/// Never within a frame: what it has drawn must stay until it is on the screen.
/// `an`: the switch "3D players"; without it nothing is prepared.
pub fn aufraeumen(an: bool) {
    // asked in every frame, else the events it is worked out from would pile up
    HINTEN.set(crate::controller::im_vordergrund() == Some(false));
    STAND.with(|s| {
        let (werk, stand) = &mut *s.borrow_mut();
        if an { vorbereiten(werk); }
        let bilder = if crate::fl27::laeuft_gemerkt() { 1 } else { 3 };
        for e in std::mem::take(stand) {
            if e.alt < bilder { stand.push(Eintrag { alt: e.alt + 1, ..e }); continue; }
            let ctx: &mut dyn RenderingBackend = unsafe { macroquad::window::get_internal_gl().quad_context };
            match e.stand { Stand::Da(f) => f.weg(ctx), Stand::Hoch(_, t) => t.into_iter().for_each(|t| ctx.delete_texture(t)), _ => {} }
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atmung_ist_ruhig() {
        // joints as in a standing body; nothing may jump from one picture to the next
        let g: Gelenke = [("dsk_hip", 0.0, 0.99), ("sk_belly", 0.0, 1.1), ("sk_chest", 0.0, 1.26), ("sk_neck", 0.0, 1.53), ("sk_head", 0.0, 1.64), ("sk_shoulder_l", 0.03, 1.45), ("sk_upperarm_l", 0.2, 1.47), ("sk_forearm_l", 0.4, 1.26), ("sk_hand_l", 0.6, 1.06), ("skf_eye_l", 0.03, 1.7)]
            .iter().map(|(n, x, y)| (n.to_string(), (None, vec3(*x, *y, 0.0), Vec3::Z))).collect();
        let namen: Vec<String> = ["sk_head", "sk_chest", "dsk_pectoralis_l", "sk_hand_l", "skf_eyelid_t_l", "skh_index_mcp_l"].map(String::from).to_vec();
        for id in [138000, 109005, 47287, 1, 999999] {
            let wer = Eigenart::neu(id, 14.0, id == 1, id % 3, id as f32);
            let mut vorher = haltung(&g, &namen, 0.0, &wer);
            for i in 1..12000 {
                let l = haltung(&g, &namen, i as f32 / 60.0, &wer);
                for (n, (a, b)) in namen.iter().zip(vorher.iter().zip(&l)) {
                    let x = if n.contains("hand") || n.contains("skh_") { vec3(0.65, 1.0, 0.0) } else { vec3(0.1, 1.5, 0.1) };
                    assert!(b.p.is_finite() && b.r.is_finite());
                    assert!((a.auf(x) - b.auf(x)).length() < if n.contains("eyelid") { 0.06 } else if n.contains("skh_") { 0.07 } else if n.contains("hand") { 0.04 } else { 0.012 }, "{n} of {id} at {i}");
                }
                vorher = l;
            }
        }
    }
    #[test]
    fn dreissig_bilder_versetzt() {
        // two figures at 30, 60 and 144 frames a second: about 30 pictures a second each, and at 60 and 144 never
        // both in one frame after the first
        for fps in [30.0f32, 60.0, 144.0] {
            let (mut zuletzt, mut zahl, mut beide) = ([0.0f32; 2], [0; 2], 0);
            for i in 1..=(fps as i32 * 10) {
                let (t, mut schon) = (i as f32 / fps, 0);
                for k in 0..2 { if faellig(t - zuletzt[k], schon > 0, 1.0 / fps) { zuletzt[k] = t; zahl[k] += 1; schon += 1; } }
                beide += (schon == 2) as i32;
            }
            assert!(zahl.iter().all(|n| (250..=301).contains(n)), "{fps}: {zahl:?}");
            assert!(fps < 45.0 || beide == 0, "{fps}: {beide}");
        }
    }
    #[test]
    fn jeder_bewegt_sich_anders() {
        let alle = [138000, 109005, 47287, 40352, 1].map(|id| (id, Eigenart::neu(id, 0.0, false, 0, 1.0)));
        for (i, (x, a)) in alle.iter().enumerate() { for (y, b) in &alle[..i] {
            let gleich = (0..600).filter(|k| {
                let t = *k as f32 * 0.1;
                let (p, q) = (a.blick(t + a.versatz), b.blick(t + b.versatz));
                (p.0 - q.0).abs() < 0.5 && (p.1 - q.1).abs() < 0.5
            }).count();
            assert!(gleich < 200, "{x} and {y}: {gleich}");
        } }
    }
    #[test]
    fn niemand_bleibt_lange_gleich() {
        for tor in [false, true] { for runde in [3.0, 77.0, 512.0] {
            let wer = [0, 1, 2].map(|p| Eigenart::neu(138000 + p, 0.0, tor, p, runde));
            let jetzt = |w: &Eigenart, t: f32| { let (a, b, k) = w.arme(t); if k > 0.5 { b } else { a } };
            for w in &wer {
                let v: Vec<Arme> = (0..1800).map(|i| jetzt(w, i as f32 / 10.0)).collect();
                let mut alle = v.clone(); alle.dedup();
                assert!(alle.len() > 10, "{alle:?}");
                assert!(v.chunk_by(|a, b| a == b).all(|x| x.len() < 320), "{alle:?}");
            }
            // side by side seldom the same, except with the arms down
            let gleich = (0..1800).filter(|i| { let t = *i as f32 / 10.0; let a = wer.each_ref().map(|w| jetzt(w, t)); a[0] != Haengend && a[0] == a[1] }).count();
            assert!(gleich < 180, "{gleich} of 1800");
        } }
    }
    /// With the person's game (ignored): how far everybody reaches to both sides in the profile, in heights of the picture
    /// from its middle, for each way of holding the arms; and how his lids stand.
    #[test]
    #[ignore]
    fn masse_im_profil() {
        let v = verzeichnis_lesen(&crate::fl27::sider());
        let mvp = kamera(1.0, 1.0).1;
        for id in [47287u32, 138000, 109005, 116655, 119907, 60884, 162163, 33185, 174911, 109002] {
            let tor = [33185, 174911, 109002].contains(&id);
            let r = laden(&v, id, &trikotdateien(127, tor).unwrap(), tor).unwrap();
            let mut weit: Vec<(Arme, f32, f32)> = vec![];
            for runde in [3.0, 77.0, 512.0] { for i in 0..110 {
                let (t, wer) = (i as f32 * 1.4, Eigenart { lider: r.lider, ..Eigenart::neu(id, 0.0, tor, 0, runde) });
                let (l, arme) = (haltung(&r.gelenke, &r.namen, t, &wer), wer.arme(t).1);
                let (mut links, mut rechts) = (0f32, 0f32);
                for n in &r.teile { for (i, p) in n.netz.v.iter().enumerate().step_by(3) {
                    let q: Vec3 = (0..4).filter(|&k| n.netz.w[i][k] > 0.0).map(|k| l[n.knochen[n.netz.bi[i][k] as usize]].auf(*p) * n.netz.w[i][k]).sum();
                    let c = mvp * q.extend(1.0);
                    // below he is faded out
                    if c.y / c.w > -0.6 { links = links.min(c.x / c.w / 2.0); rechts = rechts.max(c.x / c.w / 2.0); }
                } }
                match weit.iter_mut().find(|x| x.0 == arme) { Some(x) => { x.1 = x.1.min(links); x.2 = x.2.max(rechts); } None => weit.push((arme, links, rechts)) }
            } }
            println!("{id}: lids {:.3} {:.3} {}", r.lider.0, r.lider.1, weit.iter().map(|x| format!("{:?} {:.3} {:.3}", x.0, x.1, x.2)).collect::<Vec<_>>().join(", "));
        }
    }
    #[test]
    fn handschuhe_oder_blosse_haende() {
        let liste: Vec<u8> = [231u32, 111, 33185, 605].iter().flat_map(|x| x.to_le_bytes()).collect();
        assert_eq!((handschuhnummer(&liste, 33185), handschuhnummer(&liste, 111), handschuhnummer(&liste[..12], 33185)), (Some(605), None, None));
        assert!(handschuhe(&Verzeichnis::new(), 605).is_none());
    }
    /// Vinícius, Yamal and Openda (29.12.2026): eight points at the right eye without a joint drew strips down to the chest.
    #[test]
    fn jeder_punkt_hat_halt() {
        let v = vec![vec3(0.0, 1.70, 0.1), vec3(0.03, 1.70, 0.1), vec3(0.031, 1.70, 0.1), vec3(-0.01, 1.70, 0.1)];
        let mut m = Netz { v, w: vec![[0.5, 0.5, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [0.0; 4], [0.0; 4]], bi: vec![[0, 1, 0, 0], [2, 0, 0, 0], [0; 4], [0; 4]], ..Default::default() };
        halt_geben(&mut m);
        assert_eq!((m.w[2], m.bi[2], m.w[3], m.bi[3]), (m.w[1], m.bi[1], m.w[0], m.bi[0]));
        assert!(m.w.iter().all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 1e-3));
        m.w = vec![[0.0; 4]; 4];
        halt_geben(&mut m);
        assert!(m.w.is_empty() && m.bi.is_empty(), "hangs on the head as a whole");
    }
    #[test]
    fn ungueltige_punkte_fallen_weg() {
        let v = vec![vec3(0.0, 1.70, 0.1), vec3(0.03, 1.70, 0.1), vec3(0.03, 1.73, 0.1), vec3(f32::NAN, 1.7, 0.1), vec3(65536.0, 0.0, 0.0)];
        let mut m = Netz { v, f: vec![0, 1, 2, 0, 1, 3, 1, 2, 4], ..Default::default() };
        assert!(punkte_pruefen(&mut m));
        assert_eq!(m.f, [0, 1, 2]);
        assert!(m.v.iter().all(|p| p.is_finite() && p.length() < 2.0));
        assert!(!punkte_pruefen(&mut Netz { v: vec![Vec3::NAN; 3], f: vec![0, 1, 2], ..Default::default() }));
    }
    /// The shade over the eye shrunk to a point (a thousand faces) sent the eye and its lids to infinity.
    #[test]
    fn auge_sitzt_auch_ohne_schatten() {
        let ecken = |x: f32, y: f32, z: f32, b: f32| vec![vec3(x - b, y - 0.005, z - 0.01), vec3(x + b, y + 0.005, z), vec3(-x - b, y - 0.005, z - 0.01), vec3(b - x, y + 0.005, z)];
        let (gut, lider) = (ecken(0.032, 1.70, 0.155, 0.012), ecken(0.034, 1.70, 0.157, 0.015));
        for s in [1.0, -1.0] {
            let soll = augenhoehle(&gut, &lider, s).unwrap();
            assert!(soll.distance(vec3(0.032 * s, 1.70, 0.155)) < 1e-5, "a sound shade decides: {soll}");
            for schlecht in [vec![], vec![vec3(0.001, 1.70, 0.04); 40], vec![vec3(-0.001, 1.70, 0.04); 40], ecken(0.032, 1.70, 0.09, 0.012), ecken(0.032, 1.62, 0.155, 0.012)] {
                assert!(augenhoehle(&schlecht, &lider, s).unwrap().distance(soll) < 0.002, "{schlecht:?}");
            }
            assert!(augenhoehle(&[], &[], s).is_none());
        }
    }
    #[test]
    fn wimpern_nur_am_auge() {
        let v = [vec3(0.02, 1.691, 0.15), vec3(0.03, 1.707, 0.15), vec3(-0.02, 1.691, 0.15), vec3(-0.03, 1.707, 0.15)];
        let auge = |y: f32| [Some(vec3(0.03, y, 0.15)), Some(vec3(-0.03, y, 0.15))];
        assert!(wimper_sitzt(&v, auge(1.7015)) && wimper_sitzt(&v, [None; 2]));
        assert!(!wimper_sitzt(&v, auge(1.725)));
        assert!(!wimper_sitzt(&v.map(|p| p - vec3(0.0, 0.0, 0.08)), auge(1.7015)), "hidden inside the head");
    }
    #[test]
    fn wangenpunkt_gehoert_nicht_zum_lid() {
        let v = vec![vec3(0.02, 1.70, 0.15), vec3(0.03, 1.705, 0.15), vec3(0.04, 1.70, 0.15), vec3(0.03, 1.60, 0.14), vec3(0.03, 1.605, 0.14)];
        let mut m = Netz { v, bi: vec![[0; 4], [0; 4], [0; 4], [0; 4], [1, 0, 0, 0]], w: vec![[1.0, 0.0, 0.0, 0.0]; 5], knochen: vec!["skf_eyelid_t_l".into(), "sk_head".into()], ..Default::default() }; // roh
        assert_eq!(lidpunkte(&mut m, "_l").len(), 3);
        assert_eq!((m.bi[3][0], m.w[3][0]), (1, 1.0), "it moves with the skin beside it");
    }
    #[test]
    fn verirrte_punkte_werden_bemerkt() {
        let lagen = [(Mat3::IDENTITY, Vec3::ZERO)];
        let mut t = Teil { netz: Netz { v: vec![vec3(0.0, 1.75, 0.1), vec3(0.03, 1.70, 0.1)], bi: vec![[0; 4]; 2], w: vec![[1.0, 0.0, 0.0, 0.0], [0.0; 4]], knochen: vec!["sk_head".into()], ..Default::default() }, art: Art::Haut, farbe: 0, normal: None, farbe2: None, ton: Vec3::ONE, knochen: vec![0], bein: false };
        let kopf = vec3(0.0, 1.65, 0.05);
        assert!(!verirrt(&t, t.bewegt(&lagen, 0).1, kopf));
        assert!(verirrt(&t, t.bewegt(&lagen, 1).1, kopf), "without a joint he falls to the floor");
        assert!(verirrt(&t, Vec3::NAN, kopf));
        t.art = Art::Haar;
        assert!(!verirrt(&t, vec3(0.05, 0.98, -0.2), kopf) && verirrt(&t, Vec3::ZERO, kopf), "dreadlocks down to the hips");
        t.art = Art::Stoff;
        assert!(!verirrt(&t, vec3(0.0, 0.4, 0.0), kopf), "trousers may be there");
    }
    /// With the person's game (ignored): every 3D face there is, one line each: how far a point of it gets from the head's
    /// joint, how far the lids move their points, how the lids stand, how far the eyes are from the model's own place.
    /// CALCIOM_ARCHIV=1: without the loose folders; CALCIOM_JEDES=20: every twentieth.
    #[test]
    #[ignore]
    fn alle_gesichter() {
        let sider = crate::fl27::sider();
        let v = verzeichnis_lesen(&if std::env::var_os("CALCIOM_ARCHIV").is_some() { sider.with_file_name("none") } else { sider }); // roh
        let mut ids: Vec<u32> = v.keys().filter_map(|k| k.strip_prefix(GESICHT)?.strip_suffix("/#win/face.fpk")?.parse().ok()).collect(); // roh
        ids.sort_unstable();
        let jedes = std::env::var("CALCIOM_JEDES").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
        let (ids, hemd) = (ids.into_iter().step_by(jedes).collect::<Vec<_>>(), trikotdateien(127, false).unwrap());
        std::thread::scope(|s| for n in 0..12 { let (v, ids, hemd) = (&v, &ids, &hemd); s.spawn(move || for &id in ids.iter().skip(n).step_by(12) {
            let r = match laden(v, id, hemd, false) { Ok(r) => r, Err(e) => { println!("{id};nicht geladen;{e}"); continue } }; // roh
            let mut wer = Eigenart::neu(id, 0.0, false, 0, 3.0);
            let mut lage = |zu: f32| { wer.lider = (zu, zu); haltung(&r.gelenke, &r.namen, 0.0, &wer).into_iter().map(|l| (Mat3::from_quat(l.r), l.p)).collect::<Vec<_>>() };
            let offen = lage(0.0);
            let (mut weit, mut lid, mut weg) = (0f32, 0f32, false);
            for zu in [r.lider.0, (r.lider.0 + r.lider.1) / 2.0, r.lider.1] {
                let (l, mut hier) = (lage(zu), 0f32);
                let kopf = r.kopf(&l);
                for t in r.teile.iter() { for i in 0..t.netz.v.len() {
                    let p = t.bewegt(&l, i).1;
                    weg |= verirrt(t, p, kopf);
                    if t.am_kopf() { hier = hier.max(p.distance(kopf)); lid = lid.max(p.distance(t.bewegt(&offen, i).1)); }
                } }
                weit = weit.max(hier);
            }
            let auge = ["skf_eye_l", "skf_eye_r"].map(|k| r.gelenke[k].1); // roh
            println!("{id};{};{weit:.3};{lid:.4};{:.3};{:.3};{:.4};{:.4};{:.4};{:.4};{:.4};{:.4}", if weg { "Foto" } else { "gut" }, r.lider.0, r.lider.1, auge[0].x, auge[0].y, auge[0].z, auge[1].x, auge[1].y, auge[1].z); // roh
        }); });
    }
    #[test]
    fn kaputte_dateien_stuerzen_nicht_ab() {
        for n in [0usize, 7, 40, 64, 300] { let b = vec![0xffu8; n]; assert!(fpk(&b).is_none_or(|x| x.is_empty())); assert!(fmdl(&b).is_none_or(|x| x.is_empty())); skl(&b, &mut Gelenke::new()); }
    }
}
