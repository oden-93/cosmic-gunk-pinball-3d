//! Draws the table in 3D with baked-in lighting, plus the side panel.
use crate::paint;
use crate::sim::*;
use crate::table::*;
use macroquad::prelude::*;

type Rgb = [f32; 3];
pub struct Light { pub p: V2, pub r: f64, pub col: Rgb, pub on: f32 }

/// Every light insert on the playfield and how brightly it is lit right now.
pub fn lights(s: &Sim) -> Vec<Light> {
    let p = s.p();
    let mut v = vec![];
    let blink = |hz: f64| if (s.time * hz * 2.0) as i64 % 2 == 0 { 1.0 } else { 0.15 };
    let playing = !matches!(s.phase, Phase::Attract | Phase::Over);
    let want = match p.mission { MState::Active { tier, idx, step, .. } if playing => Some(MISSIONS[tier][idx].steps[step].0), _ => None };
    let offered = playing && matches!(p.mission, MState::Offered(..));
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    let guide = |k: Kind, base: f32| if want == Some(k) || (want == Some(Kind::AnyTarget) && matches!(k, Kind::Medal | Kind::Hazard | Kind::Drop)) { blink(2.5) } else { base };
    let mut add = |x: f64, y: f64, r: f64, col: Rgb, on: f32| v.push(Light { p: v2(x, y), r, col, on });
    let (red, gold, green, cyan, violet, white, orange) = ([1.0, 0.25, 0.2], [1.0, 0.82, 0.2], [0.3, 1.0, 0.4], [0.35, 0.85, 1.0], [0.8, 0.45, 1.0], [1.0, 1.0, 0.95], [1.0, 0.55, 0.15]);
    for i in 0..3 {
        let on = if s.skill == Some(i) && playing { blink(4.0) } else { guide(Kind::ReLane, b(p.relane[i])) };
        add(RELANE[i].x, 30.55, 0.24, cyan, on);
        add(LALANE[i].x, 27.75, 0.2, orange, b(p.lalane[i]));
        let k = i as f64;
        let sel = matches!(p.mission, MState::Offered(_, j) if j == i) && playing;
        add(0.75, 14.55 + 1.25 * k, 0.24, gold, if sel { blink(3.0) } else if want.is_none() && !offered && playing { blink(1.0) } else { 0.0 });
        add(17.75, 14.15 + 1.25 * k, 0.24, red, guide(Kind::Hazard, b(p.hazard[i])));
        add(13.95 + 0.62 * k, 21.4 - 0.56 * k, 0.2, gold, guide(Kind::Medal, b(p.medal[i])));
        add(FUEL[i].x, FUEL[i].y, 0.42, green, guide(Kind::Fuel, b(p.fuel_lit[i])));
        add(WORM[i].x + [0.95, -0.75, -0.95][i], WORM[i].y + [0.0, 0.75, 0.0][i], 0.17, [gold, green, red][i], guide(Kind::Worm, 0.0));
    }
    for i in 0..4 { add(9.0 + i as f64, 18.85, 0.26, [cyan, green, gold, red][i], if s.mult == i + 1 { 1.0 } else if s.mult > i + 1 { 0.5 } else { guide(Kind::Drop, 0.0) }); }
    add(6.2, 17.45, 0.34, orange, if offered { blink(3.0) } else { guide(Kind::Ramp, 0.0) });
    for i in 0..5 { add(16.98, 20.4 + 0.5 * i as f64, 0.17, violet, if i < p.hyper { 1.0 } else if i == 0 { guide(Kind::Hyper, 0.0) } else { 0.0 }); }
    for i in 0..2 {
        let x = OUTLANE[i].x;
        add(x, 8.3, 0.3, green, if p.kickback[i] { 1.0 } else { 0.0 });
    }
    for i in 0..PROG_NEEDED {
        let a = (90.0 - 30.0 * i as f64).to_radians();
        add(WELL.x + 1.95 * a.cos(), WELL.y + 1.95 * a.sin(), 0.17, violet, if i < p.prog { 1.0 } else if s.well_open() && playing { blink(3.0) } else { 0.0 });
    }
    for i in 0..2 { add(FLAG[i].0.x, FLAG[i].0.y - 1.0, 0.17, white, guide(Kind::Flag, 0.0)); }
    add(9.25, 6.6, 0.38, red, if !playing { 0.0 } else if s.save_t > 0.0 && s.launched { blink(if s.save_t < 3.0 { 5.0 } else { 2.0 }) } else { b(p.extra > 0) });
    v
}

#[derive(Default)]
struct MeshB { v: Vec<Vertex>, i: Vec<u16> }
fn sun() -> Vec3 { vec3(-0.38, -0.42, 0.82).normalize() }
fn lit(c: Rgb, n: Vec3, glow: f32) -> Color {
    let d = n.dot(sun()).max(0.0);
    let k = 0.34 + 0.76 * d + glow;
    let s = 0.22 * d.powi(12);
    Color::new((c[0] * k + s).min(1.0), (c[1] * k + s).min(1.0), (c[2] * k + s).min(1.0), 1.0)
}
fn v3(p: V2, z: f64) -> Vec3 { vec3(p.x as f32, p.y as f32, z as f32) }
impl MeshB {
    fn tri_n(&mut self, p: [Vec3; 3], c: [Color; 3]) { let b = self.v.len() as u16; for k in 0..3 { self.v.push(Vertex::new2(p[k], vec2(0.0, 0.0), c[k])); } self.i.extend([b, b + 1, b + 2]); }
    fn quad_c(&mut self, p: [Vec3; 4], c: [Color; 4]) { let b = self.v.len() as u16; for k in 0..4 { self.v.push(Vertex::new2(p[k], vec2(0.0, 0.0), c[k])); } self.i.extend([b, b + 1, b + 2, b, b + 2, b + 3]); }
    fn quad(&mut self, p: [Vec3; 4], n: Vec3, c: Rgb, glow: f32) { self.quad_c(p, [lit(c, n, glow); 4]); }
    /// Vertical-sided solid over a convex outline (counter-clockwise).
    fn prism(&mut self, pts: &[V2], z0: f64, z1: f64, top: Rgb, side: Rgb, glow: f32) {
        let n = pts.len();
        for k in 0..n {
            let (a, b) = (pts[k], pts[(k + 1) % n]); let e = (b - a).norm(); let o = vec3(e.y as f32, -e.x as f32, 0.0);
            let (hi, lo) = (lit(side, o, glow), lit(side.map(|c| c * 0.55), o, glow));
            self.quad_c([v3(a, z0), v3(b, z0), v3(b, z1), v3(a, z1)], [lo, lo, hi, hi]);
        }
        let c = lit(top, Vec3::Z, glow);
        for k in 1..n - 1 { self.tri_n([v3(pts[0], z1), v3(pts[k], z1), v3(pts[k + 1], z1)], [c; 3]); }
    }
    fn capsule(&mut self, a: V2, b: V2, r: f64, z0: f64, z1: f64, top: Rgb, side: Rgb) { self.prism(&taper(a, b, r, r, 5), z0, z1, top, side, 0.0); }
    /// Surface of revolution. `prof` is (radius, height) from bottom to top.
    fn lathe(&mut self, c: V2, prof: &[(f64, f64, Rgb)], n: usize, glow: f32) {
        for w in prof.windows(2) {
            let ((r0, z0, c0), (r1, z1, c1)) = (w[0], w[1]);
            let (dr, dz) = (r1 - r0, z1 - z0);
            for k in 0..n {
                let a = |k: usize| { let t = k as f64 / n as f64 * std::f64::consts::TAU; v2(t.cos(), t.sin()) };
                let (u, v) = (a(k), a(k + 1));
                let nn = |u: V2| vec3((u.x * dz) as f32, (u.y * dz) as f32, -dr as f32).normalize_or_zero();
                self.quad_c([v3(c + u * r0, z0), v3(c + v * r0, z0), v3(c + v * r1, z1), v3(c + u * r1, z1)], [lit(c0, nn(u), glow), lit(c0, nn(v), glow), lit(c1, nn(v), glow), lit(c1, nn(u), glow)]);
            }
        }
    }
    fn draw(self) { for m in self.split() { draw_mesh(&m); } }
    /// Cut into meshes that each fit one draw call.
    fn split(self) -> Vec<Mesh> {
        if self.v.len() < MAX_V && self.i.len() < MAX_I { return vec![Mesh { vertices: self.v, indices: self.i, texture: None }]; }
        let mut out = vec![];
        // Under MAX_V corners per piece, so neither limit can be passed.
        for ch in self.i.chunks((MAX_V - 1) / 3 * 3) {
            let mut map = vec![u16::MAX; self.v.len()]; let mut q = MeshB::default();
            for &i in ch { let k = &mut map[i as usize]; if *k == u16::MAX { *k = q.v.len() as u16; q.v.push(self.v[i as usize]); } q.i.push(*k); }
            out.push(Mesh { vertices: q.v, indices: q.i, texture: None });
        }
        out
    }
}
/// Outline of a tapered capsule, counter-clockwise.
fn taper(a: V2, b: V2, r1: f64, r2: f64, n: usize) -> Vec<V2> {
    let d = (b - a).norm(); let phi = ((r1 - r2) / (b - a).len().max(1e-6)).clamp(-1.0, 1.0).acos();
    let base = d.y.atan2(d.x); let mut o = vec![];
    for k in 0..=n { let t = base - phi + 2.0 * phi * k as f64 / n as f64; o.push(b + v2(t.cos(), t.sin()) * r2); }
    for k in 0..=n { let t = base + phi + (std::f64::consts::TAU - 2.0 * phi) * k as f64 / n as f64; o.push(a + v2(t.cos(), t.sin()) * r1); }
    o
}

/// Small repeatable random number for scattering decorations.
fn rnd(i: usize, k: u32) -> f64 { let mut h = (i as u32 + 1).wrapping_mul(374761393) ^ k.wrapping_mul(668265263); h = (h ^ (h >> 13)).wrapping_mul(1274126177); ((h ^ (h >> 16)) & 0xffff) as f64 / 65535.0 }
impl MeshB {
    fn wart(&mut self, c: V2, z: f64, r: f64, col: Rgb) {
        let tip = col.map(|v| (v * 1.5 + 0.1).min(1.0));
        self.lathe(c, &[(r, z, col), (r * 0.85, z + r * 0.5, col), (r * 0.45, z + r * 0.85, tip), (0.0, z + r * 0.95, tip)], 9, 0.0);
    }
    fn spike(&mut self, c: V2, z: f64, r: f64, h: f64) { self.lathe(c, &[(r, z, [0.55, 0.42, 0.22]), (r * 0.6, z + h * 0.5, BONE), (0.0, z + h, [1.0, 0.98, 0.85])], 8, 0.0); }
    /// Eyeball whose rings are centred on the gaze direction, so the iris edge stays crisp.
    fn eye(&mut self, c: Vec3, r: f32, look: Vec3, iris: Rgb, glow: f32, seed: usize) {
        let a = look.normalize(); let u = a.cross(vec3(0.3, 1.0, 0.1)).normalize(); let v = a.cross(u); let n = 26;
        let dir = |th: f32, k: usize| { let p = k as f32 / n as f32 * std::f32::consts::TAU; a * th.cos() + (u * p.cos() + v * p.sin()) * th.sin() };
        let white = [0.96, 0.92, 0.74]; let pink = [0.85, 0.35, 0.32];
        let rings = [(0.0, 0.24, [0.01; 3], [0.01; 3]), (0.24, 0.48, iris.map(|c| (c * 1.3).min(1.0)), iris.map(|c| c * 0.7)), (0.48, 0.56, [0.05; 3], [0.10; 3]), (0.56, 0.9, white, white), (0.9, 1.3, white, white), (1.3, 1.8, white, pink), (1.8, 2.5, pink, [0.6, 0.1, 0.15])];
        for (t0, t1, c0, c1) in rings { for k in 0..n {
            let (d0, d1, d2, d3) = (dir(t0, k), dir(t0, k + 1), dir(t1, k + 1), dir(t1, k));
            self.quad_c([c + d0 * r, c + d1 * r, c + d2 * r, c + d3 * r], [lit(c0, d0, glow), lit(c0, d1, glow), lit(c1, d2, glow), lit(c1, d3, glow)]);
        } }
        for i in 0..13 { // veins, creeping in from the back
            let mut p = i as f32 / 13.0 * std::f32::consts::TAU + rnd(seed * 20 + i, 3) as f32 * 0.4; let end = 0.62 + 0.45 * rnd(seed * 20 + i, 4) as f32; let mut th = 1.7f32;
            let at = |th: f32, p: f32| a * th.cos() + (u * p.cos() + v * p.sin()) * th.sin();
            for j in 0..7 {
                let nt = th - (1.7 - end) / 7.0; let np = p + (rnd(seed * 200 + i * 9 + j, 5) as f32 - 0.5) * 0.35; let w = 0.045 * (1.0 - j as f32 / 8.0);
                let (q0, q1) = (at(th, p), at(nt, np)); let s = (q1 - q0).cross(q0).normalize_or_zero() * w * r;
                let col = lit([0.75, 0.04, 0.06], q0, glow); let k = r * 1.012;
                self.quad_c([c + q0 * k - s, c + q0 * k + s, c + q1 * k + s * 0.8, c + q1 * k - s * 0.8], [col; 4]); th = nt; p = np;
            }
        }
        let g = (a + sun() * 0.9).normalize(); let (gu, gv) = (g.cross(Vec3::Y).normalize(), g.cross(g.cross(Vec3::Y)).normalize()); let m = c + g * r * 1.02;
        for k in 0..8 { let q = |k: i32| { let t = k as f32 * std::f32::consts::FRAC_PI_4; m + (gu * t.cos() + gv * t.sin()) * r * 0.10 }; self.tri_n([m, q(k), q(k + 1)], [WHITE; 3]); }
    }
}
struct Splat { p: V2, r: f64, c: Rgb, t: f32, seed: usize }
struct Spark { p: Vec3, v: Vec3, c: Rgb, t: f32 }
pub struct Renderer { field: Texture2D, glow: Texture2D, solid: Vec<Mesh>, ramp: Vec<Mesh>, sparks: Vec<Spark>, splats: Vec<Splat>, trail: Vec<(V2, f32)>, pub font: Option<Font>, big: Option<Font>, later: std::cell::RefCell<Option<Vec<Words>>>, /** Seconds into a gunknado, and whether it may spin the table. */ pub storm: Option<(f32, bool)>, cam: Option<((i32, i32), Vec3, Vec3)> }

/// Most vertices and indices in one draw call. The graphics library reserves this much memory for every
/// draw call in a frame, so large values cost gigabytes.
pub const MAX_V: usize = 12000;
pub const MAX_I: usize = 24000;
/// The only sizes letters are drawn at, in screen pixels; everything else is scaled from these. Each new size
/// or letter re-uploads the whole letter sheet and stalls the game, so they are all prepared at startup.
const FACES: [f32; 5] = [24.0, 40.0, 64.0, 96.0, 168.0];
const BIG_FACES: [f32; 2] = [72.0, 168.0];
/// Font size and scale that give text of this size from the nearest prepared letters.
fn face(size: f32, faces: &[f32]) -> (u16, f32) {
    let k = screen_dpi_scale();
    let px = faces.iter().copied().find(|f| *f >= size * k * 0.95).unwrap_or(faces[faces.len() - 1]);
    let f = (px / k).round().max(1.0);
    (f as u16, size / f)
}
type Words = (String, f32, f32, f32, Color);

const STEEL: Rgb = [0.70, 0.68, 0.52];
const BONE: Rgb = [0.90, 0.85, 0.64];
const SLIME: Rgb = [0.36, 0.80, 0.08];
const FOV: f32 = 0.42;

impl Renderer {
    pub fn new(sim: &Sim) -> Renderer {
        let bytes = ["C:/Windows/Fonts/arialbd.ttf", "C:/Windows/Fonts/segoeuib.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"].iter().find_map(|p| std::fs::read(p).ok());
        let heavy = std::fs::read("C:/Windows/Fonts/impact.ttf").ok().or_else(|| bytes.clone());
        let (w, h, px) = paint::playfield(sim, heavy.as_deref());
        let field = Texture2D::from_rgba8(w as u16, h as u16, &px);
        field.set_filter(FilterMode::Linear);
        let g: Vec<u8> = (0..64 * 64).flat_map(|k| { let (x, y) = ((k % 64) as f32 / 31.5 - 1.0, (k / 64) as f32 / 31.5 - 1.0); let r = (1.0 - (x * x + y * y).sqrt()).max(0.0); [255, 255, 255, (r * r * (3.0 - 2.0 * r) * 255.0) as u8] }).collect();
        let glow = Texture2D::from_rgba8(64, 64, &g);
        glow.set_filter(FilterMode::Linear);
        let (solid, ramp) = Self::build(&sim.table);
        Renderer { field, glow, solid, ramp, sparks: vec![], splats: vec![], trail: vec![], big: heavy.and_then(|b| load_ttf_font_from_bytes(&b).ok()), font: bytes.and_then(|b| load_ttf_font_from_bytes(&b).ok()), later: Default::default(), storm: None, cam: None }
    }

    fn build(t: &Table) -> (Vec<Mesh>, Vec<Mesh>) {
        let mut m = MeshB::default();
        for c in &t.cols {
            if let Shape::Seg { a, b, r } = c.shape {
                match c.id {
                    // Flaps the ball can pass one way.
                    Id::Rubber if c.one_way.is_some() => m.capsule(a, b, 0.09, 0.18, 0.42, [0.62, 1.0, 0.25], [0.30, 0.62, 0.08]),
                    Id::Metal => {
                        let outer = a.x < 0.0 || a.x > 20.0 || (a.x == 18.5 && b.x == 18.5);
                        if outer { m.capsule(a, b, r, 0.0, 1.0, SLIME, [0.24, 0.12, 0.26]); } else { m.capsule(a, b, r, 0.0, 0.85, SLIME, [0.42, 0.40, 0.26]); }
                    }
                    Id::Rubber | Id::Sling(_) => {
                        m.capsule(a, b, r, 0.25, 0.6, [0.95, 0.45, 0.50], [0.70, 0.22, 0.30]);
                        for q in [a, b] { m.lathe(q, &[(0.14, 0.0, STEEL), (0.14, 0.75, STEEL), (0.0, 0.85, STEEL)], 10, 0.0); }
                    }
                    _ => {}
                }
            }
        }
        for p in &t.polys {
            let mut q = p.pts.clone();
            let ar: f64 = (0..q.len()).map(|i| { let (a, b) = (q[i], q[(i + 1) % q.len()]); a.x * b.y - b.x * a.y }).sum();
            if ar < 0.0 { q.reverse(); }
            m.prism(&q, 0.0, p.h, p.color, p.color, 0.0);
            // Warty hide with a row of fangs along each edge.
            let mid = q.iter().fold(v2(0.0, 0.0), |a, &b| a + b) * (1.0 / q.len() as f64);
            for i in 0..q.len() {
                let (a, b) = (q[i] + (mid - q[i]) * 0.22, q[(i + 1) % q.len()] + (mid - q[(i + 1) % q.len()]) * 0.22);
                let n = ((b - a).len() / 0.42) as usize;
                for k in 0..n { m.spike(a + (b - a) * ((k as f64 + 0.5) / n as f64), p.h, 0.15, 0.32 + 0.25 * rnd(i * 31 + k, 1)); }
            }
            m.wart(mid, p.h, 0.24, [0.62, 0.70, 0.12]);
        }
        // Arch: inner rim, wall face, and the cabinet deck filling the corners.
        let n = 72; let top = 1.0;
        for k in 0..n {
            let a = |k: usize| { let t = std::f64::consts::PI * k as f64 / n as f64; v2(t.cos(), t.sin()) };
            let (u, v) = (a(k), a(k + 1));
            let nn = |u: V2| vec3(-u.x as f32, -u.y as f32, 0.0);
            let (c, d) = ([0.34, 0.14, 0.36], [0.12, 0.05, 0.14]);
            m.quad_c([v3(ARCH_C + u * ARCH_R, 0.0), v3(ARCH_C + v * ARCH_R, 0.0), v3(ARCH_C + v * ARCH_R, top), v3(ARCH_C + u * ARCH_R, top)], [lit(d, nn(u), 0.0), lit(d, nn(v), 0.0), lit(c, nn(v), 0.0), lit(c, nn(u), 0.0)]);
            m.quad([v3(ARCH_C + u * 10.0, top), v3(ARCH_C + v * 10.0, top), v3(ARCH_C + v * 10.18, top + 0.02), v3(ARCH_C + u * 10.18, top + 0.02)], Vec3::Z, SLIME, 0.1);
            let out = |u: V2| { let k = (10.9 / u.x.abs().max(1e-6)).min(11.0 / u.y.abs().max(1e-6)); ARCH_C + u * k };
            m.quad([v3(ARCH_C + u * 10.18, top), v3(ARCH_C + v * 10.18, top), v3(out(v), top), v3(out(u), top)], Vec3::Z, [0.20, 0.07, 0.22], 0.0);
        }
        for (x0, x1) in [(-0.9, -0.2), (20.2, 20.9)] { m.prism(&[v2(x0, -2.0), v2(x1, -2.0), v2(x1, 26.0), v2(x0, 26.0)], 0.0, 1.0, [0.20, 0.07, 0.22], [0.14, 0.05, 0.16], 0.0); }
        // Slime creeping over the arch rim, and warts across the cabinet.
        let lip = |k: usize| 10.3 + 0.35 * (k as f64 * 0.31).sin() + 0.2 * (k as f64 * 0.73).sin();
        for k in 0..144 { let a = |k: usize| { let t = std::f64::consts::PI * k as f64 / 144.0; v2(t.cos(), t.sin()) };
            m.quad([v3(ARCH_C + a(k) * 9.98, 1.03), v3(ARCH_C + a(k + 1) * 9.98, 1.03), v3(ARCH_C + a(k + 1) * lip(k + 1), 1.03), v3(ARCH_C + a(k) * lip(k), 1.03)], Vec3::Z, SLIME, 0.0); }
        for i in 0..90 {
            let r = 0.08 + 0.2 * rnd(i, 1).powi(2); let col = if i % 3 == 0 { [0.62, 0.70, 0.12] } else { [0.45, 0.14, 0.36] };
            let c = if i < 34 { v2(if i % 2 == 0 { -0.55 } else { 20.55 }, rnd(i, 2) * 27.0 - 1.5) } else { v2(rnd(i, 3) * 21.0 - 0.5, 27.0 + rnd(i, 4) * 9.8) };
            if i >= 34 && (c - ARCH_C).len() < 10.95 { continue; }
            m.wart(c, 1.0, r, col);
        }
        // Apron.
        for f in [|x: f64| x, |x: f64| FIELD_W - x] {
            let mut q = vec![v2(f(0.0), -2.0), v2(f(7.0), -2.0), v2(f(7.0), 0.4), v2(f(0.0), 3.0)];
            if f(0.0) > 1.0 { q.reverse(); }
            m.prism(&q, 0.85, 0.95, [0.34, 0.08, 0.20], [0.65, 0.20, 0.30], 0.0);
            for i in 0..16 { let x = 0.5 + 6.0 * rnd(i, 7); let y = -1.6 + rnd(i, 8) * (3.8 - x * 0.37); m.wart(v2(f(x), y), 0.95, 0.1 + 0.22 * rnd(i, 9), if i % 3 == 0 { [0.62, 0.70, 0.12] } else { [0.48, 0.12, 0.26] }); }
            for i in 0..11 { let x = 0.5 + 0.62 * i as f64; m.spike(v2(f(x), 2.72 - x * 0.371), 0.95, 0.17, 0.45 + 0.3 * rnd(i, 6)); }
        }
        // Launch ramp: translucent deck with steel side rails.
        let mut r = MeshB::default();
        let hw = 0.72;
        // One shared cross-section per point keeps the rails joined through the curl.
        let side = |i: usize| { let (a, b) = (t.ramp[i.saturating_sub(1)].0, t.ramp[(i + 1).min(t.ramp.len() - 1)].0); (b - a).norm().perp() * hw };
        for (i, w) in t.ramp.windows(2).enumerate() {
            let d = w[1].0 - w[0].0; let (s, e) = (side(i), side(i + 1));
            let up = vec3(-0.1, -((w[1].1 - w[0].1) / d.len()) as f32, 1.0).normalize();
            let mut c = lit([0.35, 0.85, 0.12], up, 0.0); c.a = 0.66;
            r.quad_c([v3(w[0].0 - s, w[0].1 + 0.02), v3(w[1].0 - e, w[1].1 + 0.02), v3(w[1].0 + e, w[1].1 + 0.02), v3(w[0].0 + s, w[0].1 + 0.02)], [c; 4]);
            if i % 6 == 3 { // rib cage over the gullet
                let z = w[0].1 + 0.35;
                for j in 0..12 {
                    let at = |j: usize| { let t = j as f64 / 12.0 * std::f64::consts::PI; (w[0].0 + s * (t.cos() * 1.12), z + 0.85 * t.sin(), t) };
                    let ((p, z0, t), (q, z1, _)) = (at(j), at(j + 1)); let o = d.norm() * 0.11;
                    let n = vec3((s.x * t.cos()) as f32, (s.y * t.cos() - 0.2) as f32, t.sin() as f32).normalize();
                    m.quad([v3(p - o, z0), v3(q - o, z1), v3(q + o, z1), v3(p + o, z0)], n, BONE, 0.0);
                }
            }
            for k in [-1.0, 1.0] {
                let (a, b) = (w[0].0 + s * k, w[1].0 + e * k);
                let n = vec3((s.x * k) as f32, (s.y * k) as f32, 0.0).normalize();
                m.quad([v3(a, w[0].1), v3(b, w[1].1), v3(b, w[1].1 + 0.4), v3(a, w[0].1 + 0.4)], n, STEEL, 0.1);
                let (o, q) = (s.norm() * 0.09, e.norm() * 0.09);
                m.quad([v3(a - o, w[0].1 + 0.4), v3(b - q, w[1].1 + 0.4), v3(b + q, w[1].1 + 0.4), v3(a + o, w[0].1 + 0.4)], Vec3::Z, STEEL, 0.0);
            }
        }
        // Split into chunks that fit 16-bit indices.
        let mut out = vec![];
        for ch in m.i.chunks(3 * 3000) {
            let mut map = std::collections::HashMap::new(); let mut q = MeshB::default();
            for &i in ch { let k = *map.entry(i).or_insert_with(|| { q.v.push(m.v[i as usize]); q.v.len() as u16 - 1 }); q.i.push(k); }
            out.push(Mesh { vertices: q.v, indices: q.i, texture: None });
        }
        (out, r.split())
    }

    pub fn fx(&mut self, p: V2, c: Rgb, n: u32) {
        for _ in 0..n { self.sparks.push(Spark { p: v3(p, 0.6), v: vec3(rand::gen_range(-8.0, 8.0), rand::gen_range(-8.0, 8.0), rand::gen_range(3.0, 11.0)), c, t: 2.0 }); }
    }

    /// Closest camera that keeps the whole table inside a viewport of the given shape.
    fn fit(&mut self, vw: i32, vh: i32) -> (Vec3, Vec3) {
        if let Some((k, a, b)) = self.cam { if k == (vw, vh) { return (a, b); } }
        let aspect = vw as f32 / vh as f32; let el = 52f32.to_radians();
        let back = vec3(0.0, -el.cos(), el.sin());
        let bounds = |d: f32, ty: f32| {
            let t = vec3(10.0, ty, 0.0);
            let m = Mat4::perspective_rh_gl(FOV, aspect, 1.0, 300.0) * Mat4::look_at_rh(t + back * d, t, Vec3::Z);
            let (mut x, mut lo, mut hi) = (0f32, 9f32, -9f32);
            for (cx, cy) in [(-0.9, -1.0), (20.9, -1.0), (-0.9, 37.0), (20.9, 37.0)] { for cz in [0.0, 1.0] { let q = m.project_point3(vec3(cx, cy, cz)); x = x.max(q.x.abs()); lo = lo.min(q.y); hi = hi.max(q.y); } }
            (x, lo, hi)
        };
        let (mut d, mut ty) = (40.0, 16.0);
        while d < 250.0 {
            for _ in 0..20 { let (_, lo, hi) = bounds(d, ty); ty += (lo + hi) * d * 0.12; }
            let (x, lo, hi) = bounds(d, ty);
            if x < 0.985 && lo > -0.985 && hi < 0.985 { break; }
            d += 0.5;
        }
        let t = vec3(10.0, ty, 0.0);
        self.cam = Some(((vw, vh), t + back * d, t));
        (t + back * d, t)
    }

    pub fn table(&mut self, s: &Sim, (x, y, w, h): (f32, f32, f32, f32), dt: f32) {
        let dpi = screen_dpi_scale();
        let vp = ((x * dpi) as i32, ((screen_height() - y - h) * dpi) as i32, (w * dpi) as i32, (h * dpi) as i32);
        let (pos, tgt) = self.fit(vp.2, vp.3);
        let mut sh = vec3(-s.shake.x as f32, -s.shake.y as f32, 0.0);
        let mut pos = pos;
        if let Some((t, spin)) = self.storm {
            let a = storm_shake(t) * if spin { 0.45 } else { 0.12 };
            sh += vec3((t * 61.0).sin() * a, (t * 47.0).cos() * a, 0.0);
            if spin { // circle the table, backing off so its corners stay in view, and stop exactly where we started
                let k = ((t - 0.9) / 2.7).clamp(0.0, 1.0); let turn = k * k * k * (k * (k * 6.0 - 15.0) + 10.0) * std::f32::consts::TAU * 2.0;
                let back = 1.0 + 0.6 * (k * std::f32::consts::PI).sin().max(0.0).powf(0.6);
                pos = tgt + Quat::from_rotation_z(turn) * (pos - tgt) * back;
            }
        }
        set_camera(&Camera3D { position: pos + sh, target: tgt + sh, up: Vec3::Z, fovy: FOV, aspect: Some(w / h), viewport: Some(vp), z_near: 10.0, z_far: 300.0, ..Default::default() });
        // Playfield.
        let (y0, y1) = (-2.0f32, paint::TEX_H as f32 - 2.0);
        let q = |x: f32, y: f32| Vertex::new2(vec3(x, y, 0.0), vec2(x / 20.0, (y1 - y) / (y1 - y0)), WHITE);
        draw_mesh(&Mesh { vertices: vec![q(0.0, y0), q(20.0, y0), q(20.0, y1), q(0.0, y1)], indices: vec![0, 1, 2, 0, 2, 3], texture: Some(self.field.clone()) });
        // Lit inserts and their glow, floating a hair above the surface.
        let mut l1 = MeshB::default(); let mut l2 = MeshB::default();
        let disc = |m: &mut MeshB, p: V2, r: f64, z: f64, c: Color| { for k in 0..14 { let a = |k: i32| { let t = k as f64 / 14.0 * std::f64::consts::TAU; v3(p + v2(t.cos(), t.sin()) * r, z) }; m.tri_n([v3(p, z), a(k), a(k + 1)], [c; 3]); } };
        let glow = |m: &mut MeshB, p: V2, r: f64, z: f64, c: Color| {
            let b = m.v.len() as u16;
            for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { m.v.push(Vertex::new2(v3(p + v2(u, v) * r, z), vec2(u as f32 * 0.5 + 0.5, v as f32 * 0.5 + 0.5), c)); }
            m.i.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        };
        // Splats left by flying gunk, and the ball's slime trail.
        for (k, q) in self.splats.iter().enumerate() {
            let mut c = Color::new(q.c[0] * 0.8, q.c[1] * 0.8, q.c[2] * 0.8, (q.t / 1.5).min(0.85)); let z = 0.008 + 0.0004 * (k % 20) as f64;
            for i in 0..11 { let a = |i: usize| { let t = i as f64 / 11.0 * std::f64::consts::TAU; v3(q.p + v2(t.cos(), t.sin()) * (q.r * (0.55 + 0.7 * rnd(q.seed + i % 11, 2))), z) }; l1.tri_n([v3(q.p, z), a(i), a(i + 1)], [c; 3]); }
            c = Color::new(1.0, 1.0, 0.8, c.a * 0.7); disc(&mut l1, q.p + v2(-0.25, 0.25) * q.r, q.r * 0.15, z + 0.001, c);
        }
        self.trail.retain_mut(|q| { q.1 -= dt; q.1 > 0.0 });
        if s.ball == Ball::Free && s.z < 0.1 && self.trail.last().is_none_or(|q| (q.0 - s.pos).len() > 0.16) { self.trail.push((s.pos, 0.55)); }
        for q in &self.trail { let k = q.1 / 0.55; glow(&mut l2, q.0, 0.30 + 0.35 * k as f64, 0.045, Color::new(0.45, 1.0, 0.08, 0.55 * k)); }
        for l in lights(s) { if l.on > 0.2 {
            let c = l.col.map(|c| c * 0.75 + 0.25);
            disc(&mut l1, l.p, l.r, 0.02, Color::new(c[0], c[1], c[2], l.on));
            glow(&mut l2, l.p, l.r * 3.2, 0.03, Color::new(l.col[0], l.col[1], l.col[2], 0.6 * l.on));
        } }
        // Bumpers a mission is asking for throb.
        if let (MState::Active { tier, idx, step, .. }, Phase::Play) = (s.p().mission, s.phase) {
            let a = 0.35 + 0.35 * (s.time * 7.0).sin() as f32; let want = MISSIONS[tier][idx].steps[step].0;
            if want == Kind::Attack { for c in ATTACK { glow(&mut l2, c, 2.2, 0.035, Color::new(1.0, 0.85, 0.2, a)); } }
            if want == Kind::LaunchB { for c in LAUNCHB { glow(&mut l2, c, 1.2, 0.035, Color::new(1.0, 0.85, 0.2, a)); } }
        }
        for (i, &t) in s.flash.attack.iter().enumerate() { if t > 0.0 { glow(&mut l2, ATTACK[i], 2.6, 0.04, Color::new(1.0, 0.1, 0.1, 0.95)); } }
        for (i, &t) in s.flash.launchb.iter().enumerate() { if t > 0.0 { glow(&mut l2, LAUNCHB[i], 1.5, 0.04, Color::new(1.0, 0.7, 0.3, 0.9)); } }
        if s.ball != Ball::Gone && s.z >= 0.0 { // ball shadow, sliding away as it climbs the ramp
            let o = v2(0.16, -0.16) * (1.0 + s.z * 1.5);
            glow(&mut l2, s.pos + o, 0.75, 0.05, Color::new(0.0, 0.0, 0.0, 0.85));
        }
        l1.draw();
        draw_mesh(&Mesh { vertices: l2.v, indices: l2.i, texture: Some(self.glow.clone()) });
        for m in &self.solid { draw_mesh(m); }

        let mut d = MeshB::default();
        let p = s.p();
        let lv = [[0.15, 0.42, 1.0], [0.15, 0.80, 0.35], [1.0, 0.80, 0.10], [1.0, 0.20, 0.15]];
        // Eyeball bumpers glare at the ball and bulge when hit.
        for i in 0..4 {
            let c = ATTACK[i]; let hot = s.flash.attack[i] > 0.0; let g = if hot { 0.45 } else { 0.0 };
            let to = if s.ball == Ball::Gone { v2(0.0, -1.0) } else { (s.pos - c).norm() };
            d.lathe(c, &[(1.12, 0.0, [0.30, 0.03, 0.10]), (1.10, 0.25, [0.60, 0.10, 0.18]), (0.96, 0.48, [0.80, 0.22, 0.28]), (0.86, 0.50, [0.4, 0.05, 0.1])], 22, g);
            for k in 0..9 { let a = k as f64 / 9.0 * std::f64::consts::TAU + i as f64; d.wart(c + v2(a.cos(), a.sin()) * 1.05, 0.16, 0.13, [0.62, 0.16, 0.22]); }
            d.eye(v3(c, 0.72), if hot { 1.04 } else { 0.93 }, vec3(to.x as f32 * 0.75, to.y as f32 * 0.75 - 0.35, 0.85), lv[p.attack_lv], g, i);
        }
        // Pustule bumpers throb, then flare when popped.
        for i in 0..3 {
            let c = LAUNCHB[i]; let hot = s.flash.launchb[i] > 0.0; let g = if hot { 0.6 } else { 0.0 };
            let k = 1.0 + 0.05 * (s.time * 4.0 + i as f64 * 2.0).sin() + if hot { 0.12 } else { 0.0 };
            let (skin, sore, pus) = ([0.72, 0.38, 0.34], [0.85, 0.16, 0.20], lv[p.launch_lv].map(|v| (v * 0.8 + 0.25).min(1.0)));
            let r = LAUNCHB_R / 0.7;
            d.lathe(c, &[(0.86 * r, 0.0, skin), (0.76 * r, 0.3, skin), (0.62 * k * r, 0.62 * k, sore), (0.42 * k * r, 0.80 * k, sore), (0.38 * k * r, 0.84 * k, pus), (0.24 * k * r, 0.98 * k, pus), (0.0, 1.04 * k, [1.0, 1.0, 0.8])], 22, g);
            for q in 0..6 { let a = q as f64 * 1.047 + i as f64 * 0.5; d.wart(c + v2(a.cos(), a.sin()) * 0.72 * r, 0.24, 0.12 * r, [0.80, 0.72, 0.25]); }
        }
        // Slime running down the arch wall and stretching as it drips.
        for i in 0..34 {
            let t = std::f64::consts::PI * (0.02 + 0.96 * (i as f64 + rnd(i, 1) * 0.7) / 34.0); let n = v2(-t.cos(), -t.sin());
            let len = 0.25 + 0.6 * rnd(i, 2) * (0.75 + 0.25 * (s.time * (0.5 + rnd(i, 4)) + i as f64).sin()); let w = 0.12 + 0.16 * rnd(i, 3);
            let c = ARCH_C - n * 9.97; let tan = n.perp(); let nn = vec3(n.x as f32, n.y as f32, 0.25).normalize();
            let q = |u: f64, z: f64| v3(c + tan * u + n * 0.03, z);
            d.quad([q(-w * 1.5, 1.04), q(w * 1.5, 1.04), q(w * 0.7, 1.04 - len), q(-w * 0.7, 1.04 - len)], nn, SLIME, 0.12);
            d.lathe(c + n * 0.06, &[(0.0, 0.92 - len, SLIME), (w * 0.8, 1.0 - len, SLIME), (w * 0.7, 1.12 - len, SLIME), (0.0, 1.25 - len, [0.8, 1.0, 0.4])], 8, 0.12);
        }
        for c in &s.table.cols {
            let Shape::Seg { a, b, r } = c.shape else { continue };
            let (col, t, z) = match c.id {
                Id::Mission(i) => ([1.0, 0.82, 0.15], s.flash.mission[i], 0.0),
                Id::Hazard(i) => ([1.0, 0.25, 0.2], s.flash.hazard[i], 0.0),
                Id::Medal(i) => ([0.95, 0.70, 0.25], s.flash.medal[i], 0.0),
                Id::Drop(i) => { if !s.drops[i] { continue; } ([0.35, 0.95, 0.85], 0.0, 0.0) }
                Id::Gate => { d.capsule(a, b, r, 0.5, 0.62, STEEL, STEEL); continue; }
                Id::Sling(i) if s.flash.sling[i] > 0.0 => {
                    let mid = (a + b) * 0.5; let o = if i == 0 { v2(0.88, 0.47) } else { v2(-0.88, 0.47) } * 0.32;
                    d.capsule(a, mid + o, r, 0.25, 0.62, [1.0, 1.0, 1.0], [0.9, 0.9, 0.9]); d.capsule(mid + o, b, r, 0.25, 0.62, [1.0, 1.0, 1.0], [0.9, 0.9, 0.9]); continue;
                }
                _ => continue,
            };
            let g = if t > 0.0 { 0.6 } else { 0.05 };
            if matches!(c.id, Id::Drop(_)) { // drop targets are rotten molars
                d.prism(&taper(a, b, r + 0.03, r + 0.03, 4), z, 0.8, BONE, [0.85, 0.76, 0.45], g);
                for k in [0.15, 0.85] { d.spike(a + (b - a) * k, 0.78, 0.17, 0.3); }
            } else { d.prism(&taper(a, b, r, r, 4), z, 0.95, col, col, g); d.wart(a + (b - a) * 0.5, 0.95, 0.12, col); }
        }
        if s.post_t > 0.0 && (s.post_t > 8.0 || (s.time * 6.0) as i64 % 2 == 0) { d.lathe(POST, &[(0.3, 0.0, [0.2, 0.9, 1.0]), (0.3, 0.7, [0.4, 1.0, 1.0]), (0.0, 0.85, [1.0; 3])], 16, 0.2); }
        tongue(&mut d, s);
        eyelids(&mut d, s.time);
        for i in 0..2 {
            let (c, hw) = FLAG[i]; let a = s.flag_a[i]; let z = 1.0;
            let (dy, dz) = (a.sin() * 0.62, -a.cos() * 0.62);
            for sx in [-1.0, 1.0] { d.lathe(c + v2(sx * (hw + 0.05), 0.0), &[(0.08, 0.0, STEEL), (0.08, 1.12, STEEL), (0.0, 1.15, STEEL)], 8, 0.0); }
            let e = |sx: f64, k: f64| vec3((c.x + sx * hw) as f32, (c.y + dy * k) as f32, (z + dz * k) as f32);
            let n = vec3(0.0, -dz.abs() as f32, dy.abs() as f32).normalize_or_zero();
            let col = if i == 0 { [1.0, 0.55, 0.2] } else { [0.3, 0.7, 1.0] };
            d.quad([e(-1.0, -0.5), e(1.0, -0.5), e(1.0, 0.25), e(-1.0, 0.25)], n, col, 0.25);
            d.quad([e(-1.0, 0.25), e(1.0, 0.25), e(1.0, 1.0), e(-1.0, 1.0)], n, [0.95, 0.95, 1.0], 0.2);
        }
        for i in 0..2 {
            let sx = if i == 0 { 1.0 } else { -1.0 }; let a = s.flip_a[i];
            let tip = FLIP_PIVOT[i] + v2(a.cos() * sx, a.sin()) * FLIP_LEN;
            d.prism(&taper(FLIP_PIVOT[i], tip, FLIP_R1, FLIP_R2, 10), 0.12, 0.66, SLIME, [0.30, 0.72, 0.06], 0.08);
            d.prism(&taper(FLIP_PIVOT[i], tip, FLIP_R1 - 0.13, FLIP_R2 - 0.1, 10), 0.6, 0.78, BONE, BONE, 0.0);
            let ax = (tip - FLIP_PIVOT[i]).norm();
            for k in 0..4 { let c = FLIP_PIVOT[i] + ax * (0.75 + 0.55 * k as f64); let h = ax.perp() * (0.20 - 0.03 * k as f64); d.capsule(c - h, c + h, 0.035, 0.78, 0.80, [0.35, 0.22, 0.10], [0.35, 0.22, 0.10]); }
            d.eye(v3(FLIP_PIVOT[i], 0.72), 0.27, vec3(0.0, -0.3, 0.9), [0.9, 0.15, 0.1], 0.0, 9 + i);
        }
        let py = PLUNGER_Y - 1.6 * s.plunger;
        d.prism(&[v2(LANE_X - 0.32, py - 0.35), v2(LANE_X + 0.32, py - 0.35), v2(LANE_X + 0.32, py), v2(LANE_X - 0.32, py)], 0.1, 0.8, [0.85, 0.2, 0.2], [0.8, 0.15, 0.15], 0.0);
        d.prism(&[v2(LANE_X - 0.12, -2.0), v2(LANE_X + 0.12, -2.0), v2(LANE_X + 0.12, py - 0.35), v2(LANE_X - 0.12, py - 0.35)], 0.25, 0.55, STEEL, STEEL, 0.0);
        if s.ball != Ball::Gone { ball(&mut d, v3(s.pos, s.z + BALL_R), BALL_R as f32, (pos - tgt).normalize()); }
        let splats = &mut self.splats;
        self.sparks.retain_mut(|k| {
            k.t -= dt; k.v.z -= 38.0 * dt; k.p += k.v * dt;
            let inside = k.p.x > 0.2 && k.p.x < 18.3 && k.p.y > 0.0 && (k.p.y < 26.0 || (k.p - vec3(10.0, 26.0, 0.0)).truncate().length() < 9.7);
            if k.p.z <= 0.0 && inside { let r = rand::gen_range(0.14, 0.36); splats.push(Splat { p: v2(k.p.x as f64, k.p.y as f64), r, c: k.c, t: 5.0, seed: rand::gen_range(0, 5000) }); }
            k.t > 0.0 && k.p.z > 0.0
        });
        splats.retain_mut(|q| { q.t -= dt; q.t > 0.0 });
        if splats.len() > 90 { let n = splats.len() - 90; splats.drain(..n); }
        // Gobs get their own mesh, and a cap, so a frantic moment cannot overflow one draw call.
        if self.sparks.len() > 140 { let n = self.sparks.len() - 140; self.sparks.drain(..n); }
        let mut gobs = MeshB::default();
        for k in &self.sparks { gobs.lathe(v2(k.p.x as f64, k.p.y as f64), &[(0.0, k.p.z as f64, k.c), (0.13, k.p.z as f64 + 0.10, k.c), (0.10, k.p.z as f64 + 0.2, k.c), (0.0, k.p.z as f64 + 0.32, [1.0, 1.0, 0.7])], 7, 0.25); }
        debug_assert!(d.v.len() < 30000 && gobs.v.len() < 30000, "{} {}", d.v.len(), gobs.v.len());
        d.draw();
        gobs.draw();
        for m in &self.ramp { draw_mesh(m); }
        if let Some((t, _)) = self.storm { funnel(t); }
        set_default_camera();
    }

    /// Gunk slapping onto the glass. It slides away before play resumes, so it never hides the ball.
    pub fn splatter(&self, t: f32, w: f32, h: f32) {
        let u = h / 100.0; let slide = (t - 3.0).max(0.0);
        for i in 0..38 {
            let hit = 0.75 + 2.1 * rnd(i, 41) as f32; if t < hit { continue; }
            let r = (1.6 + 5.2 * (rnd(i, 42) as f32).powi(2)) * u * ((t - hit) / 0.07).min(1.0);
            let (x, y0) = (rnd(i, 43) as f32 * w, rnd(i, 44) as f32 * h * 0.95);
            let y = y0 + (t - hit) * 2.5 * u + slide * slide * (1.1 + rnd(i, 45) as f32) * h; if y - 3.0 * r > h { continue; }
            let run = r * (0.6 + (t - hit) * (0.7 + rnd(i, 46) as f32)) + (slide * h * 0.2).min(r * 2.2);
            for (g, c) in [(0.20 * u, Color::new(0.10, 0.30, 0.01, 0.95)), (0.0, Color::new(0.40, 0.88, 0.08, 0.97))] {
                draw_circle(x, y, r + g, c);
                for j in 0..7 { let a = j as f32 * 0.8976 + i as f32; let d = r * (0.85 + 0.65 * rnd(i * 9 + j, 47) as f32); draw_circle(x + a.cos() * d, y + a.sin() * d, r * (0.18 + 0.24 * rnd(i * 9 + j, 48) as f32) + g, c); }
                // The smear it leaves, narrowing to nothing at the top.
                let b = r * 0.5 + g; draw_triangle(vec2(x - b, y), vec2(x + b, y), vec2(x, y - run - r * 0.9 - g), c);
            }
            draw_circle(x - r * 0.35, y - r * 0.35, r * 0.2, Color::new(0.92, 1.0, 0.70, 0.9));
        }
    }

    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        if let Some(q) = self.later.borrow_mut().as_mut() { q.push((s.to_string(), x, y, size, c)); return; }
        let (font_size, font_scale) = face(size, &FACES);
        draw_text_ex(s, x, y, TextParams { font: self.font.as_ref(), font_size, font_scale, color: c, ..Default::default() });
    }
    /// The maw's words, bursting out of it and trembling. The letters are always rasterised at one size and
    /// scaled: a new size every frame would rebuild the whole glyph texture each time and stall the game.
    pub fn shout(&self, s: &str, cx: f32, y: f32, u: f32, t: f32) {
        let wide = |px: u16| measure_text(s, self.big.as_ref(), px, 1.0).width / px as f32;
        // Pick the letters by the settled size, not the animated one, so they do not switch mid-word.
        let (px, _) = face((8.6 * u).min(57.0 * u / wide(face(8.6 * u, &BIG_FACES).0).max(0.01)), &BIG_FACES);
        let full = wide(px);
        let size = (8.6 * u).min(57.0 * u / full.max(0.01)) * (0.6 + 0.4 * (t * 9.0).min(1.0));
        let shake = 0.35 * u * (1.0 - t); let a = ((1.0 - t) * 4.0).min(1.0);
        let (x, y) = (cx - full * size / 2.0 + rand::gen_range(-shake, shake), y + rand::gen_range(-shake, shake));
        let put = |x: f32, y: f32, c: Color| { draw_text_ex(s, x, y, TextParams { font: self.big.as_ref(), font_size: px, font_scale: size / px as f32, color: c, ..Default::default() }); };
        for i in 0..10 { let r = i as f32 * 0.628; put(x + r.cos() * size * 0.05, y + r.sin() * size * 0.05 + size * 0.02, Color::new(0.06, 0.16, 0.0, a)); }
        put(x, y, Color::new(1.0, 0.16 + 0.5 * t, 0.10, a));
    }
    /// Prepare every letter the game uses, so none has to be made during play.
    pub fn warm_up(&self) {
        let k = screen_dpi_scale();
        let px = |f: f32| ((f / k).round().max(1.0) * k).ceil() as u16;
        let ascii: Vec<char> = (' '..='~').collect();
        // The heavy font only ever draws capitals: the logo and the voice lines.
        let caps: Vec<char> = ascii.iter().copied().filter(|c| !c.is_ascii_lowercase()).collect();
        if let Some(f) = &self.font { for &p in &FACES { f.populate_font_cache(&ascii, px(p)); } }
        if let Some(f) = &self.big { for &p in &BIG_FACES { f.populate_font_cache(&caps, px(p)); } }
        // Drawing one letter sends each finished sheet to the graphics chip.
        self.text("A", -9000.0, -9000.0, 10.0, WHITE);
        self.heavy("A", -9000.0, -9000.0, 10.0, WHITE);
    }
    fn heavy(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        let (font_size, font_scale) = face(size, &BIG_FACES);
        let put = |x: f32, y: f32, c: Color| { draw_text_ex(s, x, y, TextParams { font: self.big.as_ref(), font_size, font_scale, color: c, ..Default::default() }); };
        for i in 0..10 { let a = i as f32 * 0.628; put(x + a.cos() * size * 0.05, y + a.sin() * size * 0.05 + size * 0.02, Color::new(0.06, 0.16, 0.0, c.a)); }
        put(x, y, c);
    }
    /// Slime running down from a horizontal edge.
    pub fn drips(&self, x: f32, y: f32, w: f32, u: f32, len: f32, t: f64, seed: usize) {
        let c = Color::new(0.40, 0.86, 0.08, 1.0); let dark = Color::new(0.16, 0.42, 0.02, 1.0);
        draw_rectangle(x, y, w, 0.9 * u, dark); draw_rectangle(x, y, w, 0.7 * u, c);
        let n = (w / (2.3 * u)).max(1.0) as usize;
        for i in 0..n {
            let r = (0.45 + 0.6 * rnd(seed + i, 1) as f32) * u; let cx = (x + (i as f32 + 0.2 + 0.6 * rnd(seed + i, 2) as f32) * w / n as f32).clamp(x + r, x + w - r);
            let l = len * u * (0.15 + 0.85 * rnd(seed + i, 3) as f32) * (0.8 + 0.2 * (t * (0.4 + rnd(seed + i, 4)) + i as f64 * 1.7).sin() as f32);
            for (o, q) in [(0.18 * u, dark), (0.0, c)] { draw_rectangle(cx - r * 0.75, y, r * 1.5, l + o, q); draw_circle(cx, y + l + o, r, q); }
            draw_circle(cx - r * 0.3, y + l - r * 0.1, r * 0.24, Color::new(0.95, 1.0, 0.75, 0.9));
        }
    }
    pub fn width(&self, s: &str, size: f32) -> f32 { let (f, k) = face(size, &FACES); measure_text(s, self.font.as_ref(), f, k).width }
    pub fn center(&self, s: &str, cx: f32, y: f32, size: f32, c: Color) { self.text(s, cx - self.width(s, size) / 2.0, y, size, c); }
    /// Words broken into lines no wider than `w`.
    fn lines(&self, s: &str, w: f32, size: f32) -> Vec<String> {
        let mut out = vec![]; let mut line = String::new();
        for word in s.split(' ') {
            let t = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if self.width(&t, size) > w && !line.is_empty() { out.push(std::mem::replace(&mut line, word.to_string())); } else { line = t; }
        }
        out.push(line); out
    }
    /// Text inside a box whose inner top left is (x, y): as large as `size`, but shrunk until it fits `w` by `h`.
    fn fit_text(&self, s: &str, (x, y, w, h): (f32, f32, f32, f32), size: f32, c: Color) {
        let mut size = size; let mut l = self.lines(s, w, size);
        for _ in 0..20 {
            // The last line needs a little room below for letters like g and y.
            if (l.len() as f32 - 1.0) * 1.22 * size + size * 1.1 <= h && l.iter().all(|t| self.width(t, size) <= w) { break; }
            size *= 0.95; l = self.lines(s, w, size);
        }
        for (i, t) in l.iter().enumerate() { self.text(t, x, y + size * (0.85 + 1.22 * i as f32), size, c); }
    }
    /// Centred on one line, shrunk if it is wider than `w`.
    fn center_in(&self, s: &str, cx: f32, y: f32, w: f32, size: f32, c: Color) {
        self.center(s, cx, y, size * (w / self.width(s, size).max(1.0)).min(1.0), c);
    }

    pub fn panel(&self, s: &Sim, (x, y, w, h): (f32, f32, f32, f32), scores: &[(String, u64)], music: bool, muted: bool, voice: bool, spin: bool) {
        // Hold the words back and draw them together at the end: every switch between shapes and text is a draw call.
        *self.later.borrow_mut() = Some(vec![]);
        let u = h / 100.0;
        let gold = Color::new(1.0, 0.85, 0.35, 1.0); let cy = Color::new(0.66, 1.0, 0.25, 1.0); let dim = Color::new(0.80, 0.66, 0.80, 1.0);
        draw_rectangle(x, y, w, h, Color::new(0.085, 0.03, 0.10, 1.0));
        for i in 0..70 { // stars showing through the pocked hide
            let tw = 0.55 + 0.45 * (get_time() * (0.6 + 2.0 * rnd(i, 14)) + i as f64).sin() as f32;
            draw_circle(x + rnd(i, 11) as f32 * w, y + rnd(i, 12) as f32 * 20.0 * u, (0.08 + 0.17 * rnd(i, 13).powi(3) as f32) * u, Color::new(0.85, 0.95, 1.0, tw));
        }
        for i in 0..20 {
            let (px, py, r) = (x + rnd(i, 1) as f32 * w, y + rnd(i, 2) as f32 * h, (0.5 + 1.9 * rnd(i, 3) as f32) * u);
            draw_circle(px.clamp(x + r, x + w - r), py, r, Color::new(0.13, 0.05, 0.15, 1.0)); draw_circle(px.clamp(x + r, x + w - r) + r * 0.15, py + r * 0.15, r * 0.7, Color::new(0.06, 0.02, 0.07, 1.0));
        }
        let t = get_time(); let edge = Color::new(0.40, 0.86, 0.08, 1.0);
        let boxed = |by: f32, bh: f32| {
            draw_rectangle(x + 2.0 * u, by, w - 4.0 * u, bh, Color::new(0.03, 0.055, 0.02, 1.0));
            draw_rectangle_lines(x + 2.0 * u, by, w - 4.0 * u, bh, 0.8 * u, edge);
            self.drips(x + 2.4 * u, by + bh - 0.4 * u, w - 4.8 * u, u, 0.75, t, by as usize);
        };
        let cx = x + w / 2.0;
        self.drips(x, y, w, u, 4.5, t, 5);
        let ls = 8.0 * u * ((w - 6.5 * u) / { let (f, k) = face(8.0 * u, &BIG_FACES); measure_text("COSMIC GUNK", self.big.as_ref(), f, k).width }).min(1.15);
        self.heavy("COSMIC GUNK", x + 2.9 * u, y + 12.4 * u, ls, Color::new(0.62, 1.0, 0.12, 1.0));
        self.heavy("PINBALL 3D", x + 2.8 * u, y + 19.2 * u, 6.2 * u, Color::new(1.0, 0.36, 0.42, 1.0));
        self.text(concat!("v", env!("CARGO_PKG_VERSION")), x + 30.6 * u, y + 18.8 * u, 2.2 * u, dim);
        // The logo eye watches the ball, and blinks.
        let e = vec2(x + w - 8.4 * u, y + 16.4 * u); let r = 3.9 * u; let to = vec2(s.pos.x as f32 - 34.0, 31.0 - s.pos.y as f32).normalize_or_zero() * r * 0.36;
        draw_circle(e.x, e.y, r * 1.12, Color::new(0.45, 0.06, 0.14, 1.0)); draw_circle(e.x, e.y, r, Color::new(0.96, 0.92, 0.74, 1.0));
        for i in 0..11 { let a = i as f32 * 0.571; let mut q = e + vec2(a.cos(), a.sin()) * r * 0.98; for j in 0..3 { let b = a + (rnd(i * 3 + j, 5) as f32 - 0.5) * 0.5; let n = e + vec2(b.cos(), b.sin()) * r * (0.84 - 0.13 * j as f32); draw_line(q.x, q.y, n.x, n.y, 0.22 * u, Color::new(0.8, 0.08, 0.08, 1.0)); q = n; } }
        let c = e + to; draw_circle(c.x, c.y, r * 0.5, Color::new(0.35, 0.12, 0.02, 1.0)); draw_circle(c.x, c.y, r * 0.44, Color::new(1.0, 0.55, 0.05, 1.0));
        draw_ellipse(c.x, c.y, r * 0.13, r * 0.38, 0.0, BLACK); draw_circle(c.x - r * 0.18, c.y - r * 0.2, r * 0.1, WHITE);
        if t % 4.3 < 0.13 { draw_circle(e.x, e.y, r * 1.02, Color::new(0.55, 0.12, 0.20, 1.0)); draw_line(e.x - r, e.y, e.x + r, e.y, 0.4 * u, Color::new(0.2, 0.02, 0.06, 1.0)); }
        let p = s.p(); let game = !matches!(s.phase, Phase::Attract);
        // Scores.
        boxed(y + 21.0 * u, 23.0 * u);
        // After the last ball the final scores and the high score table take turns.
        let table = s.phase == Phase::Over && (get_time() * 0.25) as i64 % 2 == 1;
        // The end-of-ball bonus visibly pours into the score.
        let pour = |i: usize| match s.phase { Phase::BonusCount { t, total } if i == s.cur => (total as f64 * ((2.4 - t) / 1.5).clamp(0.0, 1.0)) as u64 / 10 * 10, _ => 0 };
        if game && !table {
            self.text(&format!("BALL {}", p.ball.min(3)), x + 4.0 * u, y + 25.6 * u, 3.6 * u, WHITE);
            let e = if p.extra > 0 { format!("EXTRA BALL x{}", p.extra) } else { String::new() };
            self.text(&e, x + w - 4.0 * u - self.width(&e, 2.8 * u), y + 25.2 * u, 2.8 * u, gold);
            let n = s.players.len();
            if n == 1 { let v = p.score + pour(s.cur); self.center_in(&commas(v), cx, y + 35.4 * u, w - 7.0 * u, 8.0 * u, gold);
                // The top score is the one to beat.
                let (line, c) = match scores.first().filter(|q| q.1 > v) {
                    Some((n, q)) => (format!("BEAT {}: {}", n, commas(*q)), cy),
                    None if scores.is_empty() => (String::new(), dim),
                    None => ("NEW BEST SCORE!".to_string(), if (get_time() * 3.0) as i64 % 2 == 0 { gold } else { Color::new(1.0, 0.5, 0.65, 1.0) }),
                };
                self.center_in(&line, cx, y + 41.0 * u, w - 7.0 * u, 2.6 * u, c);
            }
            else { for (i, q) in s.players.iter().enumerate() {
                let c = if i == s.cur { gold } else { dim }; let ty = y + (30.0 + 4.0 * i as f32) * u;
                self.text(&format!("P{}", i + 1), x + 4.0 * u, ty, 3.6 * u, c); let t = commas(q.score + pour(i)); self.text(&t, x + w - 4.0 * u - self.width(&t, 3.6 * u), ty, 3.6 * u, c);
            } }
        } else {
            self.center("HIGH SCORES", cx, y + 25.2 * u, 3.4 * u, gold);
            for (i, (n, v)) in scores.iter().take(5).enumerate() { let ty = y + (29.2 + 3.3 * i as f32) * u; let t = commas(*v); let n = format!("{}. {}", i + 1, n); let room = w - 9.5 * u - self.width(&t, 2.8 * u);
                self.text(&n, x + 4.0 * u, ty, 2.8 * u * (room / self.width(&n, 2.8 * u)).min(1.0), WHITE); self.text(&t, x + w - 4.0 * u - self.width(&t, 2.8 * u), ty, 2.8 * u, cy); }
            if scores.is_empty() { self.center("No scores yet", cx, y + 33.0 * u, 3.0 * u, dim); }
        }
        // Rank, fuel, multiplier.
        let row = |i: usize| y + (47.5 + 3.5 * i as f32) * u;
        let bar = |i: usize, fill: f32, col: &dyn Fn(usize) -> Color| for k in 0..10 {
            draw_rectangle(x + (14.0 + k as f32 * 2.6) * u, row(i) - 2.0 * u, 2.1 * u, 2.1 * u, if game && fill > k as f32 / 10.0 { col(k) } else { Color::new(0.20, 0.09, 0.22, 1.0) });
        };
        self.text("RANK", x + 3.0 * u, row(0), 2.6 * u, dim); self.text(RANKS[p.rank], x + 14.0 * u, row(0) + 0.1 * u, 3.2 * u, WHITE);
        if game && p.rank + 1 < RANKS.len() { let t = format!("{}/{}", p.prog, PROG_NEEDED); self.text(&t, x + w - 3.0 * u - self.width(&t, 2.4 * u), row(0), 2.4 * u, dim); }
        self.text("FUEL", x + 3.0 * u, row(1), 2.6 * u, dim); bar(1, p.fuel as f32 / 100.0, &|k| if k < 2 { RED } else if k < 5 { gold } else { GREEN });
        self.text("TONGUE", x + 3.0 * u, row(2), 2.3 * u, dim);
        if p.tongue_ready && game { self.text("LIKES YOU!", x + 14.0 * u, row(2) + 0.1 * u, 3.2 * u, if (s.time * 3.0) as i64 % 2 == 0 { gold } else { Color::new(1.0, 0.5, 0.65, 1.0) }); }
        else { bar(2, p.fed as f32 / p.hunger as f32, &|_| Color::new(1.0, 0.42, 0.58, 1.0)); }
        self.text("FIELD", x + 3.0 * u, row(3), 2.6 * u, dim); self.text(&format!("{}x", MULTS[s.mult]), x + 14.0 * u, row(3) + 0.1 * u, 3.2 * u, if s.mult > 0 { gold } else { WHITE });
        if game && s.mult > 0 { draw_rectangle(x + 14.0 * u, row(3) + 0.7 * u, 5.5 * u * (s.mult_t / 30.0).clamp(0.0, 1.0) as f32, 0.5 * u, gold); }
        self.text("JACKPOT", x + 21.0 * u, row(3), 2.6 * u, dim); self.text(&commas(p.jackpot), x + 34.0 * u, row(3) + 0.1 * u, 3.0 * u, WHITE);
        // Info and mission boxes.
        boxed(y + 59.6 * u, 10.9 * u);
        let note = (x + 4.0 * u, y + 60.7 * u, w - 8.0 * u, 8.0 * u);
        if s.tilted { self.center("TILTED, LOSER", cx, y + 66.8 * u, 6.0 * u, RED); }
        else if s.info_t > 0.0 { self.fit_text(&s.info, note, 3.1 * u, gold); }
        else if game && s.in_lane() { self.fit_text(&if s.skill.is_some() { format!("Hold SPACE to launch. Flashing lane pays {}", commas(25_000 * (p.rank as u64 + 1))) } else { "Hold SPACE, release to launch".to_string() }, note, 3.1 * u, cy); }
        else if s.phase == Phase::Play {
            let secs = |t: f64| (t / PACE).ceil() as u32;
            let mut on = vec![];
            if s.save_t > 0.0 && s.launched { on.push(format!("BALL SAVE {}", secs(s.save_t))); }
            if s.well_t > 0.0 { on.push(format!("GRAVITY WELL OPEN {}", secs(s.well_t))); }
            if s.post_t > 0.0 { on.push(format!("CENTER POST {}", secs(s.post_t))); }
            for (i, t) in on.iter().take(2).enumerate() { self.center(t, cx, y + (64.4 + 4.0 * i as f32) * u, 3.1 * u, cy); }
        }
        boxed(y + 72.0 * u, 14.5 * u);
        let (head, body) = match (game, p.mission) {
            (false, _) => ("FRESH MEAT".to_string(), "Press ENTER to play, or 2, 3 or 4 for more players".to_string()),
            (_, MState::None) => ("FEED ME".into(), "Hit a yellow target on the left wall to pick a mission".into()),
            (_, MState::Offered(t, i)) => (MISSIONS[t][i].name.to_uppercase(), "Shoot the launch ramp to accept".into()),
            (_, MState::Active { tier, idx, step, left }) => { let m = &MISSIONS[tier][idx]; (m.name.to_uppercase(), format!("{}{}", m.steps[step].2, if m.steps[step].1 > 1 { format!(": {left} to go") } else { String::new() })) }
        };
        self.text(&head, x + 4.0 * u, y + 76.3 * u, 3.2 * u, gold);
        self.fit_text(&body, (x + 4.0 * u, y + 77.8 * u, w - 8.0 * u, 7.2 * u), 3.0 * u, WHITE);
        let onoff = |b: bool| if b { "on" } else { "off" };
        for (i, t) in ["Flippers: Z and /  (or left and right arrows)".to_string(), format!("Nudge: X . up arrow  Pause: F3  Spin (G): {}", onoff(spin)), "New game: F2   Full screen: F4   Speed: - +".into(), format!("Music (M): {}   Sound (S): {}   Voice (V): {}", onoff(music && !muted), onoff(!muted), onoff(voice && !muted))].iter().enumerate() {
            self.text(t, x + 3.0 * u, y + (89.8 + 2.9 * i as f32) * u, 2.05 * u, dim);
        }
        let words = self.later.borrow_mut().take().unwrap_or_default();
        for (s, x, y, size, c) in words { self.text(&s, x, y, size, c); }
    }
}

/// How long a gunknado stops play, in seconds.
pub const STORM: f32 = 4.2;
/// Shaking builds up, holds, and dies away.
pub fn storm_shake(t: f32) -> f32 { (t / 0.9).clamp(0.0, 1.0).powi(2) * ((3.8 - t) / 0.6).clamp(0.0, 1.0) }

/// The twister itself: gobs and streaks of gunk whirling up from the middle of the table.
fn funnel(t: f32) {
    let k = ((t - 0.5) / 0.8).clamp(0.0, 1.0) * ((3.9 - t) / 0.7).clamp(0.0, 1.0); if k <= 0.0 { return; }
    let at = |h: f32, a: f32, spread: f32| {
        let r = (0.7 + 8.5 * h.powf(1.4)) * k * spread; let sway = vec2((t * 2.3 + h * 2.0).sin(), (t * 1.7 + h * 2.5).cos()) * 1.6 * h;
        vec3(9.5 + sway.x + a.cos() * r, 16.0 + sway.y + a.sin() * r, 0.3 + 15.0 * h * k)
    };
    let mut g = MeshB::default();
    for i in 0..190 {
        let h = (rnd(i, 31) as f32 + t * (0.25 + 0.25 * rnd(i, 32) as f32)).fract(); let a = rnd(i, 33) as f32 * 6.283 + t * (11.0 - 6.0 * h);
        let p = at(h, a, 0.85 + 0.5 * rnd(i, 34) as f32); let r = (0.10 + 0.34 * rnd(i, 35) * rnd(i, 35)) * k as f64; let c = if i % 5 == 0 { [0.72, 0.95, 0.15] } else { SLIME };
        g.lathe(v2(p.x as f64, p.y as f64), &[(0.0, p.z as f64 - r, c), (r, p.z as f64, c), (r * 0.7, p.z as f64 + r * 0.7, c), (0.0, p.z as f64 + r, [0.9, 1.0, 0.6])], 7, 0.2);
    }
    g.draw();
    let mut m = MeshB::default();
    for band in 0..6 { for i in 0..44 {
        let p = |i: usize, up: f32| { let h = i as f32 / 44.0; at((h + up).min(1.05), band as f32 * 1.047 + h * 7.0 + t * 9.0, 1.0) };
        let c = |i: usize| { let h = i as f32 / 44.0; Color::new(0.30 + 0.25 * h, 0.85, 0.10, 0.72 * k * (1.0 - h * 0.6)) };
        m.quad_c([p(i, 0.0), p(i + 1, 0.0), p(i + 1, 0.11), p(i, 0.11)], [c(i), c(i + 1), c(i + 1), c(i)]);
    } }
    m.draw();
}

/// The long wet tongue in the drain. It coils round a ball it has caught.
fn tongue(m: &mut MeshB, s: &Sim) {
    let root = vec3(MAW.x as f32, -1.7, 0.05); let tip = vec3(s.tongue.x as f32, s.tongue.y as f32, s.tongue_z as f32);
    let t = s.time as f32; let caught = matches!(s.ball, Ball::Tongue { t, .. } if t > 0.10);
    // Path: root, a swaying belly, then the tip.
    let sway = vec3((t * 1.9).sin() * 0.9 - (tip.x - root.x) * 0.35, 0.2, 0.75 + 0.2 * (t * 2.6).cos());
    let mid = (root + tip) * 0.5 + sway; let mut path: Vec<Vec3> = (0..=22).map(|i| { let k = i as f32 / 22.0; root * (1.0 - k) * (1.0 - k) + mid * 2.0 * k * (1.0 - k) + tip * k * k }).collect();
    let coil = 20;
    if caught { // one and a quarter turns around the ball
        let c = v3(s.pos, s.z + BALL_R); path.pop();
        for i in 0..=coil { let a = i as f32 / coil as f32 * std::f32::consts::TAU * 1.25 - 1.6; path.push(c + vec3(a.cos() * 0.52, a.sin() * 0.52, -0.22 + 0.5 * i as f32 / coil as f32)); }
    } else { // curl the end up
        for i in 1..=6 { let k = i as f32 / 6.0; let d = (tip - mid).normalize(); path.push(tip + d * 0.75 * k + Vec3::Z * 0.45 * k * k); }
    }
    // Stretched to a side lane, it slides over the fanged slab rather than through it.
    if !caught || (s.pos.x - MAW.x).abs() > 1.9 { for q in &mut path { q.z = q.z.max(slab_lift(q.x as f64) as f32); } }
    let n = path.len(); let glad = s.p().tongue_ready && s.phase == Phase::Play;
    let sides = 12; let mut rings: Vec<Vec<(Vec3, Vec3)>> = vec![];
    for i in 0..n {
        let dir = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or_zero();
        let side = dir.cross(Vec3::Z).normalize_or_zero(); let up = side.cross(dir).normalize_or_zero();
        let k = i as f32 / (n - 1) as f32;
        let body = if caught { 0.62 - 0.46 * (k * 1.25).min(1.0) } else { 0.66 - 0.30 * k };
        let w = body * (1.0 - ((k - 0.86) / 0.14).max(0.0).powi(2)).max(0.0).sqrt().max(0.03); let h = w * if caught { 0.6 } else { 0.42 };
        rings.push((0..sides).map(|j| {
            let a = j as f32 / sides as f32 * std::f32::consts::TAU; let groove = if j == 3 { 0.55 } else { 1.0 };
            (path[i] + side * a.cos() * w + up * a.sin() * h * groove, (side * a.cos() * h + up * a.sin() * w).normalize_or_zero())
        }).collect());
    }
    let shade = |i: usize, j: usize, nn: Vec3| {
        let bump = 0.88 + 0.12 * ((i * 7 + j * 3) % 5) as f32 / 4.0; let base = if glad { [1.0, 0.50, 0.62] } else { [0.86, 0.22, 0.36] };
        let c = if j == 3 { [0.52, 0.07, 0.18] } else { base }; lit(c.map(|v| v * bump), nn, if glad { 0.12 + 0.10 * (t * 5.0).sin() } else { 0.06 })
    };
    for i in 0..n - 1 { for j in 0..sides { let q = (j + 1) % sides; let (a, b, c, e) = (rings[i][j], rings[i][q], rings[i + 1][q], rings[i + 1][j]);
        m.quad_c([a.0, b.0, c.0, e.0], [shade(i, j, a.1), shade(i, q, b.1), shade(i + 1, q, c.1), shade(i + 1, j, e.1)]); } }
    // Taste buds, and strings of drool.
    for i in (3..20).step_by(2) { for j in [2, 4] { let p = rings[i][j].0; m.wart(v2(p.x as f64, p.y as f64), p.z as f64 - 0.03, 0.07, [0.95, 0.55, 0.60]); } }
    for i in [7, 12, 17] {
        let p = rings[i][0].0; let l = 0.25 + 0.18 * (t * 1.7 + i as f32).sin(); let w = 0.05;
        m.quad([p + vec3(-w, 0.0, 0.0), p + vec3(w, 0.0, 0.0), p + vec3(w * 0.5, -l, -0.1), p + vec3(-w * 0.5, -l, -0.1)], Vec3::Z, SLIME, 0.2);
        m.lathe(v2(p.x as f64, (p.y - l) as f64), &[(0.0, p.z as f64 - 0.2, SLIME), (0.09, p.z as f64 - 0.1, SLIME), (0.0, p.z as f64 + 0.02, [0.8, 1.0, 0.5])], 7, 0.2);
    }
}

/// How closed the eyeball planet is, 0 to 1: irregular blinks, sometimes a double.
fn blink(time: f64) -> f64 {
    let n = (time / 3.1).floor(); let t = time - n * 3.1; let i = n as usize;
    let at = 0.4 + 1.8 * rnd(i, 61);
    let one = |at: f64| { let k = (t - at) / 0.34; if (0.0..1.0).contains(&k) { (k * std::f64::consts::PI).sin().powf(0.6) } else { 0.0 } };
    one(at).max(if rnd(i, 62) > 0.7 { one(at + 0.42) } else { 0.0 })
}

/// Fleshy lids that sweep over the eyeball planet, behind the front of its slime ring.
fn eyelids(m: &mut MeshB, time: f64) {
    let b = blink(time); if b < 0.02 { return; }
    let (c, r) = PLANET; let r = r * 1.03; let n = 26;
    for lid in [1.0, -1.0] { for i in 0..n {
        let edge = |i: usize| { let x = -r + 2.0 * r * i as f64 / n as f64; let h = (r * r - x * x).max(0.0).sqrt(); let meet = -0.18 * h; (x, h * lid, h * lid + (meet - h * lid) * b) };
        let ((x0, a0, e0), (x1, a1, e1)) = (edge(i), edge(i + 1)); let z = 0.010;
        for q in 0..3 { // bands: dark rim, flesh, wet lash line
            let (k0, k1) = [(0.0, 0.18), (0.18, 0.86), (0.86, 1.0)][q]; let col = [[0.36, 0.10, 0.22], [0.66, 0.24, 0.38], [0.18, 0.02, 0.08]][q];
            let f = |x: f64, a: f64, e: f64, k: f64| v3(c + v2(x, a + (e - a) * k), z);
            let s = 0.80 + 0.30 * (lid * 0.5 - x0 / r * 0.4) as f32; let col = col.map(|v| v * s);
            m.quad([f(x0, a0, e0, k0), f(x1, a1, e1, k0), f(x1, a1, e1, k1), f(x0, a0, e0, k1)], Vec3::Z, col, 0.0);
        }
    } }
    for i in 0..30 { // front of the ring, matching the painted one
        let at = |i: usize, rr: f64| { let a = std::f64::consts::PI * (1.0 + i as f64 / 30.0); let (u, v) = (rr * a.cos(), rr * a.sin() / 3.6); c + v2(u * 0.95 - v * 0.31, u * 0.31 + v * 0.95) };
        if (at(i, 2.75) - c).len() > r + 0.25 { continue; }
        for (q, k) in [(2.36, 0.75), (2.55, 1.0), (2.74, 0.7), (2.93, 1.0)] { let g = k as f32;
            m.quad([v3(at(i, q), 0.014), v3(at(i + 1, q), 0.014), v3(at(i + 1, q + 0.20), 0.014), v3(at(i, q + 0.20), 0.014)], Vec3::Z, [0.52 * g, 0.86 * g, 0.10], 0.0); }
    }
}

/// Chrome ball: a cheap environment reflection evaluated per vertex.
fn ball(m: &mut MeshB, c: Vec3, r: f32, view: Vec3) {
    let (nu, nv) = (28, 18);
    let f = |i: usize, j: usize| {
        let (a, b) = (i as f32 / nu as f32 * std::f32::consts::TAU, j as f32 / nv as f32 * std::f32::consts::PI);
        let n = vec3(b.sin() * a.cos(), b.sin() * a.sin(), b.cos());
        let k = n * 2.0 * n.dot(view) - view; // tinted by the slime it reflects
        let sky = 0.30 + 0.45 * k.z.max(0.0) + if k.z < 0.0 { 0.10 * k.y } else { 0.12 * k.y };
        let s = k.dot(sun()).max(0.0);
        let g = sky + 0.9 * s.powi(14) + 0.25 * s.powi(3);
        (c + n * r, Color::new((g * 0.98).min(1.0), (g * 1.08 + 0.03).min(1.0), (g * 0.90).min(1.0), 1.0))
    };
    let b = m.v.len() as u16;
    for j in 0..=nv { for i in 0..=nu { let (p, c) = f(i, j); m.v.push(Vertex::new2(p, vec2(0.0, 0.0), c)); } }
    let w = nu as u16 + 1;
    for j in 0..nv as u16 { for i in 0..nu as u16 { let k = b + j * w + i; m.i.extend([k, k + 1, k + w + 1, k, k + w + 1, k + w]); } }
}
