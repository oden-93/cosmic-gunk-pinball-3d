//! A tiny software painter used to bake the playfield artwork and the app icon at startup.
use crate::sim::Sim;
use crate::table::*;

pub type Rgb = [f32; 3];
pub struct Paint { pub w: usize, pub h: usize, pub px: Vec<Rgb>, /** pixels per unit */ k: f64, /** table coords of the top-left pixel */ o: V2, font: Option<fontdue::Font> }

fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}
fn noise(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(x - xi), s(y - yi));
    let (i, j) = (xi as i32, yi as i32);
    let a = hash(i, j) + (hash(i + 1, j) - hash(i, j)) * u;
    let b = hash(i, j + 1) + (hash(i + 1, j + 1) - hash(i, j + 1)) * u;
    a + (b - a) * v
}
fn fbm(x: f32, y: f32) -> f32 { (0..4).map(|o| { let f = (1 << o) as f32; noise(x * f + 31.0 * o as f32, y * f) / (f * 1.875) }).sum() }

impl Paint {
    pub fn new(w: usize, h: usize, k: f64, o: V2, font: Option<&[u8]>) -> Paint {
        let font = font.and_then(|b| fontdue::Font::from_bytes(b, fontdue::FontSettings::default()).ok());
        Paint { w, h, px: vec![[0.0; 3]; w * h], k, o, font }
    }
    fn at(&self, i: usize, j: usize) -> V2 { v2(self.o.x + (i as f64 + 0.5) / self.k, self.o.y - (j as f64 + 0.5) / self.k) }
    fn mix(&mut self, i: usize, j: usize, c: Rgb, a: f32) {
        if a <= 0.0 { return; }
        let a = a.min(1.0);
        let p = &mut self.px[j * self.w + i];
        for n in 0..3 { p[n] += (c[n] - p[n]) * a; }
    }
    /// Shade every pixel within `r` of the box a..b using a coverage/colour function.
    pub fn shade(&mut self, a: V2, b: V2, r: f64, f: impl Fn(V2) -> (Rgb, f32)) {
        let (x0, x1) = (a.x.min(b.x) - r, a.x.max(b.x) + r);
        let (y0, y1) = (a.y.min(b.y) - r, a.y.max(b.y) + r);
        let i0 = ((x0 - self.o.x) * self.k).max(0.0) as usize; let i1 = (((x1 - self.o.x) * self.k).max(0.0) as usize + 1).min(self.w);
        let j0 = ((self.o.y - y1) * self.k).max(0.0) as usize; let j1 = (((self.o.y - y0) * self.k).max(0.0) as usize + 1).min(self.h);
        for j in j0..j1 { for i in i0..i1 { let (c, a) = f(self.at(i, j)); self.mix(i, j, c, a); } }
    }
    pub fn disc(&mut self, c: V2, r: f64, col: Rgb, a: f32) { let k = self.k; self.shade(c, c, r + 0.1, |p| (col, a * (0.5 - ((p - c).len() - r) * k).clamp(0.0, 1.0) as f32)); }
    pub fn glow(&mut self, c: V2, r: f64, col: Rgb, a: f32) { self.shade(c, c, r, |p| { let t = (1.0 - (p - c).len() / r).max(0.0) as f32; (col, a * t * t) }); }
    pub fn ring(&mut self, c: V2, r: f64, w: f64, col: Rgb, a: f32) { let k = self.k; self.shade(c, c, r + w + 0.1, |p| (col, a * (0.5 - (((p - c).len() - r).abs() - w * 0.5) * k).clamp(0.0, 1.0) as f32)); }
    pub fn line(&mut self, a: V2, b: V2, w: f64, col: Rgb, al: f32) {
        let k = self.k; let ab = b - a; let l2 = ab.dot(ab).max(1e-9);
        self.shade(a, b, w + 0.1, |p| { let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0); (col, al * (0.5 - ((p - (a + ab * t)).len() - w * 0.5) * k).clamp(0.0, 1.0) as f32) });
    }
    /// Convex polygon, either winding.
    pub fn poly(&mut self, pts: &[V2], col: Rgb, al: f32) {
        let area: f64 = (0..pts.len()).map(|i| { let (a, b) = (pts[i], pts[(i + 1) % pts.len()]); a.x * b.y - b.x * a.y }).sum();
        let sg = area.signum(); let k = self.k;
        let lo = v2(pts.iter().map(|p| p.x).fold(1e9, f64::min), pts.iter().map(|p| p.y).fold(1e9, f64::min));
        let hi = v2(pts.iter().map(|p| p.x).fold(-1e9, f64::max), pts.iter().map(|p| p.y).fold(-1e9, f64::max));
        self.shade(lo, hi, 0.1, |p| {
            let d = (0..pts.len()).map(|i| { let (a, b) = (pts[i], pts[(i + 1) % pts.len()]); -(b - a).perp().norm().dot(p - a) * sg }).fold(-1e9, f64::max);
            (col, al * (0.5 - d * k).clamp(0.0, 1.0) as f32)
        });
    }
    /// Bloodshot eyeball looking along `look` (roughly -0.5..0.5 on each axis).
    pub fn eyeball(&mut self, c: V2, r: f64, iris: Rgb, look: V2, seed: f32) {
        let k = self.k;
        self.shade(c, c, r * 1.3, |p| { let l = (p - c).len() / r; ([0.35, 0.05, 0.12], (((1.3 - l) / 0.3).clamp(0.0, 1.0) * 0.9) as f32) });
        self.shade(c, c, r + 0.1, |p| {
            let d = (p - c) * (1.0 / r); let l = d.len(); let z = (1.0 - l * l).max(0.0).sqrt();
            let lit = (0.25 + 0.85 * (-0.45 * d.x + 0.5 * d.y + 0.74 * z).max(0.0)) as f32;
            let q = d - look; let ql = q.len(); let a = q.y.atan2(q.x) as f32;
            let wob = fbm(a * 2.2 + seed, ql as f32 * 2.0) * 1.6;
            let vein = (1.0 - ((noise(a * 5.0 + wob * 2.0 + seed, ql as f32 * 1.6) - 0.5).abs() * 14.0)).max(0.0) * ((ql as f32 - 0.45) * 2.4).clamp(0.0, 1.0);
            let mut col = [0.95 - 0.10 * vein, 0.90 - 0.75 * vein, 0.70 - 0.60 * vein];
            if ql < 0.46 {
                let f = 0.55 + 0.7 * noise(a * 14.0 + seed, ql as f32 * 5.0);
                col = iris.map(|v| v * f * if ql > 0.41 { 0.25 } else { 1.0 });
                if q.x.abs() < 0.13 * (1.0 - (q.y / 0.36).powi(2)).max(0.0) { col = [0.01; 3]; } // slit pupil
            }
            let sp = (1.0 - (d - v2(-0.33, 0.38)).len() * 5.0).clamp(0.0, 1.0) as f32;
            (col.map(|v| v * lit + sp), (0.5 - (l - 1.0) * r * k).clamp(0.0, 1.0) as f32)
        });
    }
    pub fn skull(&mut self, c: V2, r: f64) {
        let (bone, dark) = ([0.80, 0.78, 0.60], [0.04, 0.05, 0.02]);
        self.glow(c, r * 2.0, [0.3, 0.9, 0.1], 0.35);
        for (o, w, h, col) in [(v2(0.03, -0.05), 1.08, 1.0, dark), (v2(0.0, 0.0), 1.0, 0.92, bone)] {
            self.shade(c, c, r * 1.8, |p| {
                let d = (p - c - o) * (1.0 / r);
                let top = (d.x / w).powi(2) + ((d.y - 0.12) / h).powi(2) - 1.0;
                let jaw = (d.x.abs() - 0.58 * w).max((d.y + 0.85).abs() - 0.42);
                let n = fbm(d.x as f32 * 3.0 + 7.0, d.y as f32 * 3.0);
                let sh = (0.62 + 0.35 * (d.y - d.x * 0.6)) as f32 * (0.7 + 0.6 * n);
                (if col == dark { dark } else { col.map(|v| v * sh.clamp(0.3, 1.15)) }, if top.min(jaw * 2.0) < 0.0 { 1.0 } else { 0.0 })
            });
        }
        for sx in [-1.0, 1.0] {
            self.disc(c + v2(0.40 * sx, 0.02) * r, 0.30 * r, dark, 1.0);
            self.glow(c + v2(0.40 * sx, 0.0) * r, 0.24 * r, [0.6, 1.0, 0.1], 1.0);
        }
        self.poly(&[c + v2(-0.12, -0.42) * r, c + v2(0.12, -0.42) * r, c + v2(0.0, -0.18) * r], dark, 1.0);
        for i in -3..=3 { let x = i as f64 * 0.16; self.line(c + v2(x, -0.68) * r, c + v2(x, -1.18) * r, 0.05 * r, dark, 1.0); }
        self.line(c + v2(-0.55, -0.92) * r, c + v2(0.55, -0.92) * r, 0.05 * r, dark, 1.0);
        for w in [(0.1, 1.0), (0.25, 0.72), (0.12, 0.55), (0.3, 0.38)].windows(2) { self.line(c + v2(w[0].0, w[0].1) * r, c + v2(w[1].0, w[1].1) * r, 0.045 * r, dark, 1.0); }
    }
    /// Tapering suckered tentacle along a quadratic curve.
    pub fn tentacle(&mut self, a: V2, b: V2, c: V2, w: f64, col: Rgb) {
        let at = |t: f64| a * ((1.0 - t) * (1.0 - t)) + b * (2.0 * t * (1.0 - t)) + c * (t * t);
        let n = 90;
        for i in 0..n { let t = i as f64 / n as f64; self.disc(at(t) + v2(0.06, -0.08), w * (1.0 - t * 0.9) + 0.05, [0.0; 3], 0.25); }
        for i in 0..n { let t = i as f64 / n as f64; let r = w * (1.0 - t * 0.9); let p = at(t);
            self.disc(p, r, col.map(|v| v * 0.45), 1.0); self.disc(p + v2(-0.2, 0.22) * r, r * 0.68, col, 0.5); self.disc(p + v2(-0.35, 0.4) * r, r * 0.25, [0.9, 1.0, 0.8], 0.25); }
        for i in 0..9 { let t = i as f64 / 9.5; let r = w * (1.0 - t * 0.9); let d = (at(t + 0.02) - at(t)).norm().perp(); let p = at(t) - d * (r * 0.55);
            self.disc(p, r * 0.34, [0.95, 0.65, 0.6], 0.9); self.disc(p, r * 0.17, [0.25, 0.05, 0.1], 1.0); }
    }
    /// Cratered little world with slime poured over the top.
    pub fn gunk_planet(&mut self, c: V2, r: f64, col: Rgb, seed: f32) {
        let k = self.k;
        self.glow(c, r * 1.8, col, 0.4);
        self.shade(c, c, r + 0.1, |p| {
            let d = (p - c) * (1.0 / r); let l = d.len(); let z = (1.0 - l * l).max(0.0).sqrt();
            let lit = (0.15 + 0.95 * (-0.5 * d.x + 0.5 * d.y + 0.7 * z).max(0.0)) as f32;
            let n = fbm(d.x as f32 * 2.0 + seed, d.y as f32 * 2.0 + seed); let line = 0.15 + 0.35 * (d.x * 9.0 + seed as f64).sin() * (d.x * 4.0).cos();
            let goo = d.y > line; let crater = if noise(d.x as f32 * 4.0 + seed, d.y as f32 * 4.0) > 0.68 { 0.55 } else { 1.0 };
            let base = if goo { [0.40, 0.88, 0.08] } else { col.map(|v| v * (0.5 + n) * crater) };
            let rim = if (d.y - line).abs() < 0.07 { 0.55 } else { 1.0 }; let sp = if goo { (1.0 - (d - v2(-0.3, 0.6)).len() * 4.5).clamp(0.0, 1.0) as f32 } else { 0.0 };
            (base.map(|v| v * lit * rim + sp), (0.5 - (l - 1.0) * r * k).clamp(0.0, 1.0) as f32)
        });
    }
    /// The drain: a slobbering mouth full of teeth.
    pub fn maw(&mut self, c: V2, rx: f64, ry: f64) {
        self.shade(c, c, rx * 1.35, |p| {
            let d = p - c; let l = ((d.x / rx).powi(2) + (d.y / ry).powi(2)).sqrt();
            let n = fbm(p.x as f32 * 1.3, p.y as f32 * 1.3 + 40.0);
            if l > 1.0 { // lips
                let e = l + (n as f64 - 0.5) * 0.12; let t = ((e - 1.0) / 0.26).clamp(0.0, 1.0);
                let sh = ((t * std::f64::consts::PI).sin() * 0.9 + 0.15) as f32 * (0.6 + 0.8 * n);
                ([0.62 * sh, 0.10 * sh + 0.02, 0.25 * sh + 0.02], if e < 1.26 { 1.0 } else { 0.0 })
            } else { let t = (l as f32).powi(3); ([0.02 + 0.42 * t * (0.5 + n), 0.0, 0.03 + 0.08 * t], 1.0) }
        });
        let teeth = 26;
        for i in 0..teeth {
            let a = (i as f64 + 0.5) / teeth as f64 * std::f64::consts::TAU; let len = 0.30 + 0.24 * hash(i, 77) as f64;
            let e = |a: f64, k: f64| c + v2(rx * a.cos() * k, ry * a.sin() * k); let h = 0.085;
            let (p, q, t) = (e(a - h, 1.03), e(a + h, 1.03), e(a + 0.05 * (hash(i, 8) as f64 - 0.5), 1.0 - len));
            self.poly(&[p + v2(0.05, -0.05), q + v2(0.05, -0.05), t + v2(0.05, -0.05)], [0.05, 0.0, 0.0], 0.8);
            self.poly(&[p, q, t], [0.90, 0.84, 0.55], 1.0); self.poly(&[(p + q) * 0.5, q, t], [0.62, 0.50, 0.25], 0.8);
        }
    }

    /// Text centred on `c`; `size` is the em height in table units.
    pub fn text(&mut self, c: V2, size: f64, s: &str, col: Rgb, al: f32) {
        for k in 0..8 { let a = k as f64 * std::f64::consts::FRAC_PI_4; self.glyphs(c + v2(a.cos(), a.sin()) * 0.05, size, s, [0.02, 0.03, 0.01], 1.0); }
        self.glyphs(c, size, s, col, al);
    }
    fn glyphs(&mut self, c: V2, size: f64, s: &str, col: Rgb, al: f32) {
        let Some(font) = self.font.take() else { return };
        let px = (size * self.k) as f32;
        let w: f32 = s.chars().map(|ch| font.metrics(ch, px).advance_width).sum();
        let mut x = ((c.x - self.o.x) * self.k) as f32 - w / 2.0;
        let base = ((self.o.y - c.y) * self.k) as f32 + px * 0.35;
        for ch in s.chars() {
            let (m, bm) = font.rasterize(ch, px);
            for j in 0..m.height { for i in 0..m.width {
                let (u, v) = ((x + m.xmin as f32) as i32 + i as i32, base as i32 - m.ymin - m.height as i32 + j as i32);
                if u >= 0 && v >= 0 && (u as usize) < self.w && (v as usize) < self.h { self.mix(u as usize, v as usize, col, al * bm[j * m.width + i] as f32 / 255.0); }
            } }
            x += m.advance_width;
        }
        self.font = Some(font);
    }
    pub fn rgba(&self) -> Vec<u8> { self.px.iter().flat_map(|p| { let f = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8; [f(p[0]), f(p[1]), f(p[2]), 255] }).collect() }
}

pub const TEX_K: f64 = 52.0;
pub const TEX_H: f64 = 38.4; // table y from -2 to 36.4

pub fn playfield(sim: &Sim, font: Option<&[u8]>) -> (usize, usize, Vec<u8>) {
    let (w, h) = ((TABLE_W * TEX_K) as usize, (TEX_H * TEX_K) as usize);
    let mut p = Paint::new(w, h, TEX_K, v2(0.0, TEX_H - 2.0), font);
    // Diseased ground with glossy slime pools. The height field is computed at half size, across threads.
    let (hw, hh) = (w / 2 + 2, h / 2 + 2);
    let mut field = vec![(0f32, 0f32, 0f32, 0f32); hw * hh];
    let jobs = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let rows = hh.div_ceil(jobs);
    std::thread::scope(|sc| for (t, part) in field.chunks_mut(rows * hw).enumerate() {
        sc.spawn(move || for (n, out) in part.iter_mut().enumerate() {
            let (x, y) = ((n % hw) as f32 * 2.0 / TEX_K as f32, (t * rows + n / hw) as f32 * 2.0 / TEX_K as f32);
            let wx = fbm(x * 0.35 + 5.0, y * 0.35); let wy = fbm(x * 0.35 + 50.0, y * 0.35 + 9.0);
            let pool = ((fbm(x * 0.22 + 2.2 * wx, y * 0.22 + 2.2 * wy) - 0.545) * 9.0).clamp(0.0, 1.0);
            let vein = 1.0 - (fbm(x * 0.55 + 3.0 * wy, y * 0.55 + 3.0 * wx) * 2.0 - 1.0).abs() * 7.0;
            let gas = |a: f32, b: f32| ((fbm(x * 0.17 + a + wx, y * 0.17 + b + wy) - 0.43) * 3.2).clamp(0.0, 1.0);
            *out = (pool * pool * (3.0 - 2.0 * pool), vein.max(0.0), gas(13.0, 4.0), gas(70.0, 31.0));
        });
    });
    for j in 0..h { for i in 0..w {
        let n = (j / 2) * hw + i / 2; let (pool, vein, ..) = field[n];
        let (dx, dy) = (field[n + 1].0 - pool, field[n + hw].0 - pool);
        let (x, y) = (i as f32 / TEX_K as f32, j as f32 / TEX_K as f32);
        let g = noise(x * 5.0, y * 5.0) * 0.5 + noise(x * 13.0, y * 13.0) * 0.5;
        // Deep space: magenta and blue gas with faint infected veins running through it.
        let (na, nb) = (field[n].2, field[n].3); let v = vein * 0.45 * (0.3 + na);
        let ground = [0.022 + 0.46 * na * na + 0.04 * nb + 0.34 * v + 0.02 * g, 0.018 + 0.05 * na + 0.13 * nb * nb + 0.02 * v, 0.065 + 0.34 * na + 0.38 * nb * nb + 0.10 * v];
        let edge = ((-dx - dy) * 5.0).clamp(-0.5, 1.0); let body = 0.42 + 0.22 * g;
        let shine = edge.max(0.0).powi(2) * 0.9;
        let goo = [0.20 * body + shine * 0.8 + 0.1 * edge, 0.62 * body + shine + 0.30 * edge, 0.03 + shine * 0.45];
        p.px[j * w + i] = [0, 1, 2].map(|c| (ground[c] + (goo[c] - ground[c]) * pool).max(0.0));
    } }
    // Bubbles in the pools, spores on the ground.
    for s in 0..900 {
        let c = v2(hash(s, 1) as f64 * TABLE_W, hash(s, 2) as f64 * TEX_H - 2.0); let b = hash(s, 3) as f64;
        let (i, j) = ((c.x * TEX_K) as usize / 2, ((TEX_H - 2.0 - c.y) * TEX_K) as usize / 2);
        if field[(j * hw + i).min(field.len() - 1)].0 > 0.7 {
            let r = 0.05 + 0.20 * b * b; p.disc(c, r, [0.10, 0.36, 0.02], 0.8); p.disc(c + v2(-0.1, 0.1) * r, r * 0.8, [0.45, 0.85, 0.10], 0.55); p.disc(c + v2(-0.35, 0.4) * r, r * 0.25, [1.0, 1.0, 0.8], 0.9);
        } else { // stars, the brightest with a sickly sparkle
            let q = b * b * b; p.disc(c, 0.016 + 0.035 * q, [0.90, 0.95, 1.0], (0.35 + 0.65 * q) as f32);
            if b > 0.95 { let col = if s % 2 == 0 { [0.7, 1.0, 0.4] } else { [1.0, 0.7, 0.95] }; p.glow(c, 0.55, col, 0.7); let l = 0.22 + 0.25 * hash(s, 9) as f64;
                p.line(c - v2(l, 0.0), c + v2(l, 0.0), 0.02, col, 0.7); p.line(c - v2(0.0, l), c + v2(0.0, l), 0.02, col, 0.7); }
        }
    }
    // Gunked-up planets and comets.
    p.gunk_planet(v2(15.4, 16.9), 0.62, [0.85, 0.35, 0.75], 3.0);
    p.gunk_planet(v2(3.0, 32.9), 0.75, [0.25, 0.60, 0.95], 9.0);
    p.gunk_planet(v2(15.9, 29.6), 0.95, [0.95, 0.50, 0.15], 15.0);
    p.gunk_planet(v2(2.4, 5.0), 0.85, [0.30, 0.75, 0.85], 21.0);
    p.gunk_planet(v2(15.6, 4.6), 0.70, [0.90, 0.65, 0.20], 27.0);
    for (a, d) in [(v2(12.4, 10.6), v2(1.7, 1.1)), (v2(7.6, 22.3), v2(0.8, 1.6)), (v2(6.3, 9.6), v2(-1.0, 1.5))] {
        for i in (0..30).rev() { let t = i as f64 / 30.0; p.glow(a + d * t, 0.30 * (1.0 - t * 0.6), [0.55, 1.0, 0.15], 0.30 * (1.0 - t) as f32); }
        p.disc(a, 0.13, [0.95, 1.0, 0.75], 1.0);
    }
    // Things living down here.
    let tc = [0.62, 0.22, 0.70];
    for i in 0..7 { let a = i as f64 / 7.0 * std::f64::consts::TAU + 0.3; let d = v2(a.cos(), a.sin()); let e = v2((a + 0.55).cos(), (a + 0.55).sin()); p.tentacle(WELL + d * 1.2, WELL + d * 3.0, WELL + e * 3.7, 0.34, tc); }
    p.tentacle(v2(0.0, 22.0), v2(3.5, 20.5), v2(4.2, 18.6), 0.55, [0.30, 0.62, 0.30]);
    p.tentacle(v2(18.4, 28.0), v2(14.5, 32.5), v2(12.5, 29.8), 0.6, [0.30, 0.62, 0.30]);
    p.eyeball(PLANET.0, PLANET.1, [0.95, 0.55, 0.05], v2(0.14, -0.08), 4.0);
    // Slime ring: an eyeball planet needs one.
    let (c, k) = (PLANET.0, TEX_K);
    p.shade(c, c, 3.6, |q| {
        let d = q - c; let (u, v) = (d.x * 0.95 + d.y * 0.31, (-d.x * 0.31 + d.y * 0.95) * 3.6); let r = (u * u + v * v).sqrt();
        let band = (0.5 - ((r - 2.75).abs() - 0.42) * k * 0.4).clamp(0.0, 1.0); let g = (0.55 + 0.45 * (r * 17.0).sin()) as f32;
        ([0.25 + 0.35 * g, 0.55 + 0.45 * g, 0.10], if v > 0.0 && d.len() < 1.7 { 0.0 } else { band as f32 * 0.92 })
    });
    for i in 0..9 { let a = 3.4 + i as f64 * 0.32; let (u, v) = (3.0 * a.cos(), 3.0 * a.sin() / 3.6); let q = c + v2(u * 0.95 - v * 0.31, u * 0.31 + v * 0.95); let l = 0.15 + 0.4 * hash(i, 12) as f64; p.line(q, q - v2(0.0, l), 0.10, [0.42, 0.85, 0.10], 1.0); p.disc(q - v2(0.0, l), 0.08, [0.55, 0.95, 0.15], 1.0); }
    // A long-lost cadet, still in the helmet.
    let c = v2(14.4, 14.3);
    p.disc(c + v2(0.0, -1.55), 0.75, [0.30, 0.30, 0.34], 1.0); p.disc(c, 1.78, [0.62, 0.62, 0.66], 1.0); p.disc(c, 1.60, [0.03, 0.06, 0.07], 1.0);
    p.skull(c + v2(0.0, 0.12), 1.12);
    p.shade(c, c, 1.6, |q| { let d = (q - c) * (1.0 / 1.6); let l = d.len(); let e = (d - v2(-0.45, 0.45)).len();
        ([0.80, 1.0, 0.85], if l > 1.0 { 0.0 } else { (0.10 + 0.35 * l.powi(6) + 0.55 * (1.0 - e * 3.2).max(0.0)) as f32 }) });
    for (x, l) in [(-1.2, 0.9), (-0.8, 0.5), (-0.35, 1.0), (0.1, 0.45), (0.6, 0.75)] { let y = (1.78f64 * 1.78 - x * x).sqrt(); p.line(c + v2(x, y), c + v2(x, y - l), 0.24, [0.40, 0.84, 0.08], 1.0); p.disc(c + v2(x, y - l), 0.17, [0.48, 0.92, 0.12], 1.0); p.disc(c + v2(x - 0.05, y - l + 0.05), 0.05, [1.0, 1.0, 0.8], 1.0); }
    p.maw(MAW, 3.9, 2.7);
    // Swirling throat of the gravity well, inside the promotion ring.
    p.shade(WELL, WELL, 1.7, |q| {
        let d = q - WELL; let r = d.len(); let a = d.y.atan2(d.x);
        let s = (0.5 + 0.5 * (a * 3.0 + r * 5.5).sin()) as f32;
        ([0.25 * s, 0.75 * s + 0.05, 0.05], ((1.0 - r / 1.7).clamp(0.0, 1.0) * 2.5).min(0.95) as f32)
    });
    p.disc(WELL, 0.45, [0.0, 0.02, 0.0], 0.95);
    p.ring(WELL, 1.95, 0.5, [0.10, 0.02, 0.10], 0.9);
    // Bumper zones and lane shading.
    for &c in &ATTACK { p.glow(c, 2.1, [0.75, 0.05, 0.15], 0.8); p.ring(c, 1.2, 0.16, [0.55, 0.04, 0.10], 0.9); }
    for &c in &LAUNCHB { p.glow(c, 1.15, [0.9, 0.3, 0.5], 0.7); p.ring(c, 0.60, 0.09, [0.75, 0.75, 0.1], 0.8); }
    p.poly(&[v2(18.5, -2.0), v2(20.0, -2.0), v2(20.0, 26.0), v2(18.5, 25.2)], [0.05, 0.05, 0.10], 0.75);
    for i in 0..6 { let y = 14.0 + i as f64 * 1.6; let col = [0.6, 1.0, 0.1]; p.line(v2(18.9, y), v2(19.25, y + 0.4), 0.1, col, 0.7); p.line(v2(19.25, y + 0.4), v2(19.6, y), 0.1, col, 0.7); }
    p.poly(&[v2(16.15, 20.3), v2(17.95, 20.3), v2(17.85, 24.9), v2(16.15, 24.3)], [0.08, 0.02, 0.16], 0.85);
    // Sinks.
    let wc = [[0.95, 0.85, 0.2], [0.25, 0.9, 0.35], [0.95, 0.3, 0.3]];
    for i in 0..3 { p.glow(WORM[i], 1.0, wc[i], 0.7); p.disc(WORM[i], 0.56, wc[i], 0.9); p.disc(WORM[i], 0.45, [0.0; 3], 1.0); }
    p.glow(HYPER, 1.1, [0.8, 0.4, 1.0], 0.8); p.disc(HYPER, 0.62, [0.7, 0.45, 1.0], 1.0); p.disc(HYPER, 0.5, [0.0; 3], 1.0);
    // Light inserts, unlit.
    for l in crate::render::lights(sim) {
        p.disc(l.p, l.r + 0.07, [0.72, 0.68, 0.48], 1.0);
        p.disc(l.p, l.r, l.col.map(|c| c * 0.26 + 0.02), 1.0);
    }
    let white = [0.95, 0.93, 0.78]; let gold = [1.0, 0.85, 0.15]; let cyan = [0.70, 1.0, 0.20];
    p.text(v2(8.8, 33.6), 0.75, "RE-ENTRY", cyan, 0.95);
    p.text(v2(2.95, 31.05), 0.44, "LAUNCH LANES", [1.0, 0.75, 0.45], 0.95);
    p.text(v2(10.5, 18.05), 0.56, "FIELD MULTIPLIER", white, 0.95);
    p.text(v2(1.95, 13.35), 0.6, "MISSION", gold, 1.0);
    p.text(v2(16.8, 12.95), 0.6, "HAZARD", [1.0, 0.5, 0.45], 1.0);
    p.text(v2(13.55, 20.55), 0.52, "MEDALS", gold, 1.0);
    p.text(v2(6.2, 16.55), 0.54, "LAUNCH RAMP", white, 1.0);
    p.text(v2(9.25, 10.1), 0.56, "PROMOTION", cyan, 0.95);
    p.text(v2(9.25, 5.75), 0.54, "RE-DEPLOY", white, 0.95);
    p.text(v2(15.0, 27.2), 0.54, "FLAG", white, 0.9);
    p.text(v2(9.25, 8.3), 0.95, "COSMIC GUNK", cyan, 0.95);
    // Soft contact shadows under the walls.
    for c in &sim.table.cols { if let Shape::Seg { a, b, .. } = c.shape {
        if matches!(c.id, Id::Drop(_) | Id::Gate) { continue; }
        let off = v2(0.10, -0.10); let ab = b - a; let l2 = ab.dot(ab).max(1e-9);
        p.shade(a + off, b + off, 0.35, |q| { let t = ((q - a - off).dot(ab) / l2).clamp(0.0, 1.0); let d = (q - (a + off + ab * t)).len(); ([0.0; 3], 0.6 * (1.0 - d / 0.35).max(0.0) as f32) });
    } }
    (w, h, p.rgba())
}

/// App icon: one big angry eyeball under a cap of slime. Few, bold shapes, so it reads at small sizes.
pub fn icon(n: usize) -> Vec<u8> {
    let mut p = Paint::new(n, n, n as f64 / 10.0, v2(-5.0, 5.0), None);
    for q in &mut p.px { *q = [0.20, 0.03, 0.30]; }
    let (c, r) = (v2(0.0, -0.75), 3.75);
    p.disc(c, r + 0.45, [0.05, 0.0, 0.08], 1.0);
    p.disc(c, r, [0.78, 0.70, 0.52], 1.0); p.disc(c + v2(-0.25, 0.3), r - 0.45, [0.99, 0.96, 0.84], 1.0);
    for (a, l) in [(3.5, 1.5), (4.15, 1.2), (5.2, 1.3), (5.9, 1.5)] { // fat veins with a single fork
        let at = |a: f64, d: f64| c + v2(f64::cos(a), f64::sin(a)) * d; let red = [0.85, 0.05, 0.08];
        let m = at(a + 0.10, r - l * 0.55);
        p.line(at(a, r - 0.1), m, 0.40, red, 1.0); p.line(m, at(a - 0.10, r - l), 0.26, red, 1.0); p.line(m, at(a + 0.30, r - l * 0.9), 0.24, red, 1.0);
    }
    let i = c + v2(0.0, -0.1);
    p.disc(i, 2.05, [0.25, 0.04, 0.0], 1.0); p.disc(i, 1.75, [1.0, 0.42, 0.0], 1.0); p.disc(i, 1.15, [1.0, 0.78, 0.10], 1.0);
    p.poly(&[i + v2(0.0, 1.65), i + v2(-0.52, 0.0), i + v2(0.0, -1.65), i + v2(0.52, 0.0)], [0.02, 0.0, 0.02], 1.0);
    p.disc(i + v2(-0.85, 0.85), 0.42, [1.0; 3], 1.0);
    for (o, col) in [(0.34, [0.04, 0.16, 0.0]), (0.0, [0.45, 0.95, 0.08])] {
        p.poly(&[v2(-5.0, 5.0), v2(5.0, 5.0), v2(5.0, 2.9 - o), v2(-5.0, 2.9 - o)], col, 1.0);
        for (x, y, w) in [(-3.6, -0.4, 0.95), (-0.9, 2.1, 0.80), (1.3, 2.5, 0.65), (3.7, 0.7, 0.95)] { p.line(v2(x, 4.0), v2(x, y), (w + o) * 2.0, col, 1.0); }
    }
    for q in [v2(-3.9, -0.4), v2(3.4, 0.7), v2(-1.15, 2.1)] { p.disc(q, 0.27, [1.0, 1.0, 0.85], 1.0); }
    let r = 1.6; let mut out = p.rgba();
    for j in 0..n { for i in 0..n { // rounded corners
        let q = p.at(i, j); let d = v2((q.x.abs() - 5.0 + r).max(0.0), (q.y.abs() - 5.0 + r).max(0.0)).len() - r;
        out[(j * n + i) * 4 + 3] = ((0.5 - d * n as f64 / 10.0).clamp(0.0, 1.0) * 255.0) as u8;
    } }
    out
}

/// Encode a Windows .ico with several sizes (32-bit BMP entries).
pub fn ico_file() -> Vec<u8> {
    let sizes = [16usize, 32, 48, 64, 128, 256];
    let mut head = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut body = vec![];
    for &n in &sizes {
        let px = icon(n);
        let mut img = vec![];
        for v in [40u32, n as u32, 2 * n as u32] { img.extend(v.to_le_bytes()); }
        img.extend([1, 0, 32, 0]); img.extend([0u8; 24]);
        for j in (0..n).rev() { for i in 0..n { let q = &px[(j * n + i) * 4..][..4]; img.extend([q[2], q[1], q[0], q[3]]); } }
        img.extend(vec![0u8; n.div_ceil(32) * 4 * n]);
        let b = if n == 256 { 0 } else { n as u8 };
        head.extend([b, b, 0, 0, 1, 0, 32, 0]);
        head.extend((img.len() as u32).to_le_bytes());
        head.extend(((6 + 16 * sizes.len() + body.len()) as u32).to_le_bytes());
        body.extend(img);
    }
    head.extend(body);
    head
}
