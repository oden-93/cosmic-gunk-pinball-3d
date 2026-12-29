//! Table geometry. Units are roughly real-world inches: x right, y up the table.
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct V2 { pub x: f64, pub y: f64 }
pub const fn v2(x: f64, y: f64) -> V2 { V2 { x, y } }
impl V2 {
    pub fn dot(self, o: V2) -> f64 { self.x * o.x + self.y * o.y }
    pub fn len(self) -> f64 { self.dot(self).sqrt() }
    pub fn norm(self) -> V2 { let l = self.len(); if l > 1e-12 { self * (1.0 / l) } else { v2(0.0, 1.0) } }
    /// Counter-clockwise perpendicular.
    pub fn perp(self) -> V2 { v2(-self.y, self.x) }
}
impl Add for V2 { type Output = V2; fn add(self, o: V2) -> V2 { v2(self.x + o.x, self.y + o.y) } }
impl Sub for V2 { type Output = V2; fn sub(self, o: V2) -> V2 { v2(self.x - o.x, self.y - o.y) } }
impl Mul<f64> for V2 { type Output = V2; fn mul(self, k: f64) -> V2 { v2(self.x * k, self.y * k) } }
impl Neg for V2 { type Output = V2; fn neg(self) -> V2 { v2(-self.x, -self.y) } }
impl AddAssign for V2 { fn add_assign(&mut self, o: V2) { *self = *self + o } }
impl SubAssign for V2 { fn sub_assign(&mut self, o: V2) { *self = *self - o } }

/// Width of the playfield proper (the plunger lane lies to its right).
pub const FIELD_W: f64 = 18.5;
pub const TABLE_W: f64 = 20.0;
pub const BALL_R: f64 = 0.42;
pub const ARCH_C: V2 = v2(10.0, 26.0);
pub const ARCH_R: f64 = 10.0;
pub const PLUNGER_Y: f64 = 3.0;
pub const LANE_X: f64 = 19.25;

pub const FLIP_PIVOT: [V2; 2] = [v2(5.6, 5.4), v2(FIELD_W - 5.6, 5.4)];
pub const FLIP_LEN: f64 = 2.85;
pub const FLIP_R1: f64 = 0.45;
pub const FLIP_R2: f64 = 0.27;
pub const FLIP_REST: f64 = -28.0 * std::f64::consts::PI / 180.0;
pub const FLIP_UP: f64 = 28.0 * std::f64::consts::PI / 180.0;

pub const ATTACK: [V2; 4] = [v2(10.6, 28.4), v2(8.4, 26.2), v2(12.8, 26.2), v2(10.6, 24.0)];
pub const ATTACK_R: f64 = 0.95;
/// Small enough that a ball fits through every gap around them, so none can settle there.
pub const LAUNCHB: [V2; 3] = [v2(1.42, 26.0), v2(3.33, 26.0), v2(2.38, 24.2)];
pub const LAUNCHB_R: f64 = 0.45;
/// One-way flaps under the nest: balls pass up through them, but going down they roll onto the lowest bumper.
pub const FLAP: [(V2, V2); 2] = [(v2(0.0, 25.05), v2(0.88, 24.3)), (v2(4.9, 25.05), v2(3.88, 24.3))];
pub const RELANE: [V2; 3] = [v2(7.2, 31.8), v2(8.8, 31.8), v2(10.4, 31.8)];
pub const LALANE: [V2; 3] = [v2(1.25, 29.0), v2(2.7, 29.0), v2(4.05, 29.0)];
/// One-way lips that steer balls sliding down the side walls toward the flipper lane instead of the drain lane.
pub const LIP: [(V2, V2); 2] = [(v2(0.0, 13.25), v2(0.55, 12.6)), (v2(18.45, 13.25), v2(17.95, 12.6))];
/// Wall between the drain lane at the side and the lane back to the flipper.
pub const DIVIDER: f64 = 1.45;
pub const INLANE: [V2; 2] = [v2(2.4, 10.6), v2(FIELD_W - 2.4, 10.6)];
pub const OUTLANE: [V2; 2] = [v2(0.72, 9.6), v2(FIELD_W - 0.72, 9.6)];
pub const FUEL: [V2; 3] = [v2(6.2, 15.4), v2(9.25, 16.4), v2(12.3, 15.4)];
pub const WORM: [V2; 3] = [v2(1.0, 20.6), v2(17.3, 18.7), v2(13.9, 31.0)];
pub const WORM_KICK: [V2; 3] = [v2(14.0, -20.0), v2(-20.0, -12.0), v2(-10.0, -20.0)];
pub const HYPER: V2 = v2(16.9, 23.4);
pub const WELL: V2 = v2(9.25, 12.6);
/// Middle of the mouth that serves as the drain, and the eyeball planet painted on the table.
pub const MAW: V2 = v2(9.25, 0.9);
/// Top edge of the fanged slab either side of the mouth, and how high the tongue must lift to pass over it.
pub fn slab_y(x: f64) -> f64 { let d = x.min(FIELD_W - x); if d < 7.0 { 3.0 - d * 0.371 } else { 0.0 } }
pub fn slab_lift(x: f64) -> f64 { let k = (((x - MAW.x).abs() - 1.9) / 1.2).clamp(0.0, 1.0); 1.5 * k * k * (3.0 - 2.0 * k) }
pub const PLANET: (V2, f64) = (v2(4.3, 14.3), 1.7);
pub const POST: V2 = v2(9.25, 3.1);
/// Spinner flags: centre and half-width (their axles are horizontal).
pub const FLAG: [(V2, f64); 2] = [(v2(3.7, 20.9), 1.1), (v2(14.95, 25.4), 1.05)];
pub const RAMP_MOUTH: V2 = v2(6.2, 18.7);
pub const GATE: (V2, V2) = (v2(18.5, 25.2), v2(19.97, 26.7));

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Seg { a: V2, b: V2, r: f64 },
    Circ { c: V2, r: f64 },
    /// Upper half circle, collided with from the inside.
    Arch { c: V2, r: f64 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Id { Metal, Rubber, Attack(usize), LaunchB(usize), Sling(usize), Mission(usize), Hazard(usize), Medal(usize), Drop(usize), Gate, Post }

#[derive(Clone, Copy, Debug)]
pub struct Col { pub shape: Shape, pub id: Id, pub e: f64, pub one_way: Option<V2> }

pub struct Poly { pub pts: Vec<V2>, pub h: f64, pub color: [f32; 3] }

pub struct Table {
    pub cols: Vec<Col>,
    /// Solid raised blocks, for drawing only (their edges are in `cols`).
    pub polys: Vec<Poly>,
    pub ramp: Vec<(V2, f64)>,
    pub ramp_len: f64,
}

fn catmull(p: &[(f64, f64, f64)], n: usize) -> Vec<(V2, f64)> {
    let mut out = vec![];
    let g = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    for i in 0..p.len() - 1 {
        let i = i as isize;
        let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        for k in 0..n {
            let t = k as f64 / n as f64;
            let f = |a: f64, b: f64, c: f64, d: f64| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.push((v2(f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)), f(a.2, b.2, c.2, d.2).max(0.0)));
        }
    }
    let l = p[p.len() - 1];
    out.push((v2(l.0, l.1), l.2));
    out
}

impl Table {
    pub fn new() -> Table {
        let mut cols: Vec<Col> = vec![];
        let mut polys = vec![];
        let mut line = |pts: &[(f64, f64)], id: Id, e: f64, r: f64| {
            for w in pts.windows(2) {
                cols.push(Col { shape: Shape::Seg { a: v2(w[0].0, w[0].1), b: v2(w[1].0, w[1].1), r }, id, e, one_way: None });
            }
        };
        let m = |x: f64| FIELD_W - x;
        use Id::*;
        // Cabinet sides, plunger lane.
        line(&[(-0.1, -2.0), (-0.1, 26.0)], Metal, 0.45, 0.1);
        line(&[(20.1, -2.0), (20.1, 26.0)], Metal, 0.45, 0.1);
        line(&[(18.5, -2.0), (18.5, 25.2)], Metal, 0.45, 0.08);
        // Lane guides: outlane divider, then the inlane down to the flipper.
        line(&[(DIVIDER, 11.5), (DIVIDER, 8.139), (5.38, 5.96)], Metal, 0.35, 0.08);
        line(&[(m(DIVIDER), 11.5), (m(DIVIDER), 8.139), (m(5.38), 5.96)], Metal, 0.35, 0.08);
        // Slingshots: two passive rubbers and one kicking face each.
        for s in 0..2 {
            let f = |x: f64| if s == 0 { x } else { m(x) };
            let (a, b, c) = ((f(3.35), 12.0), (f(3.35), 9.05), (f(5.85), 7.65));
            line(&[a, b, c], Rubber, 0.55, 0.12);
            line(&[c, a], Sling(s), 0.6, 0.12);
            polys.push(Poly { pts: vec![v2(a.0, a.1), v2(b.0, b.1), v2(c.0, c.1)], h: 0.7, color: [0.50, 0.12, 0.26] });
        }
        // Launch ramp structure (solid at ground level) and the partition above it.
        line(&[(4.55, 17.3), (5.2, 18.6), (4.95, 22.5), (4.8, 27.0), (4.75, 30.2), (6.35, 31.5)], Metal, 0.4, 0.08);
        line(&[(7.85, 17.3), (7.2, 18.7), (6.6, 22.5), (6.4, 27.0), (6.35, 35.3)], Metal, 0.4, 0.08);
        // Re-entry lane dividers and launch lane dividers.
        for x in [8.0, 9.6, 11.2] { line(&[(x, 31.0), (x, 32.6)], Rubber, 0.5, 0.13); }
        for x in [2.0, 3.4] { line(&[(x, 28.4), (x, 29.7)], Rubber, 0.5, 0.13); }
        // Hyperspace chute, with a sloping roof so nothing can rest on it.
        line(&[(14.0, 22.2), (16.1, 24.3), (18.5, 25.2)], Metal, 0.35, 0.08);
        line(&[(14.0, 22.2), (16.1, 20.3), (16.1, 24.3)], Metal, 0.35, 0.08);
        line(&[(18.5, 19.6), (18.0, 20.3), (17.85, 24.95)], Metal, 0.35, 0.08);
        polys.push(Poly { pts: vec![v2(14.0, 22.2), v2(16.1, 20.3), v2(16.1, 24.3)], h: 0.9, color: [0.40, 0.14, 0.46] });
        polys.push(Poly { pts: vec![v2(18.0, 20.3), v2(18.5, 19.6), v2(18.5, 25.2), v2(17.85, 24.95)], h: 0.9, color: [0.40, 0.14, 0.46] });
        // Drop target island.
        line(&[(8.9, 20.0), (12.1, 20.0), (10.5, 21.4), (8.9, 20.0)], Metal, 0.4, 0.08);
        polys.push(Poly { pts: vec![v2(8.9, 20.0), v2(12.1, 20.0), v2(10.5, 21.4)], h: 0.9, color: [0.50, 0.12, 0.26] });
        // Targets.
        for i in 0..3 {
            let k = i as f64;
            line(&[(0.1, 14.1 + 1.25 * k), (0.1, 15.0 + 1.25 * k)], Mission(i), 0.5, 0.12);
            line(&[(18.35, 13.7 + 1.25 * k), (18.35, 14.6 + 1.25 * k)], Hazard(i), 0.5, 0.12);
            line(&[(9.1 + 1.0 * k, 19.8), (9.9 + 1.0 * k, 19.8)], Drop(i), 0.35, 0.1);
            let p = |t: f64| (14.0 + 2.1 * t - 0.1, 22.2 - 1.9 * t - 0.11);
            line(&[p(0.06 + 0.31 * k), p(0.32 + 0.31 * k)], Medal(i), 0.5, 0.1);
        }
        cols.push(Col { shape: Shape::Arch { c: ARCH_C, r: ARCH_R }, id: Metal, e: 0.35, one_way: None });
        for (i, &c) in ATTACK.iter().enumerate() { cols.push(Col { shape: Shape::Circ { c, r: ATTACK_R }, id: Attack(i), e: 0.6, one_way: None }); }
        for (i, &c) in LAUNCHB.iter().enumerate() { cols.push(Col { shape: Shape::Circ { c, r: LAUNCHB_R }, id: LaunchB(i), e: 0.6, one_way: None }); }
        cols.push(Col { shape: Shape::Circ { c: POST, r: 0.3 }, id: Post, e: 0.75, one_way: None });
        let n = (GATE.1 - GATE.0).perp().norm();
        cols.push(Col { shape: Shape::Seg { a: GATE.0, b: GATE.1, r: 0.05 }, id: Gate, e: 0.2, one_way: Some(n) });

        for (a, b) in FLAP.into_iter().chain(LIP) {
            let n = (b - a).perp().norm(); let n = if n.y < 0.0 { -n } else { n };
            cols.push(Col { shape: Shape::Seg { a, b, r: 0.05 }, id: Rubber, e: 0.4, one_way: Some(n) });
        }

        let ramp = catmull(&[(6.2, 18.7, 0.0), (5.95, 20.8, 0.9), (5.75, 22.7, 1.6), (5.58, 27.0, 2.1), (5.5, 30.0, 2.1), (5.2, 31.4, 1.9), (4.5, 32.1, 1.4), (3.7, 32.2, 0.5)], 10);
        let ramp_len = ramp.windows(2).map(|w| (w[1].0 - w[0].0).len()).sum();
        Table { cols, polys, ramp, ramp_len }
    }

    /// Position, height, tangent and vertical slope at arc length `s` along the ramp.
    pub fn ramp_at(&self, s: f64) -> (V2, f64, V2, f64) {
        let mut left = s.max(0.0);
        for (i, w) in self.ramp.windows(2).enumerate() {
            let d = w[1].0 - w[0].0;
            let l = d.len();
            if left <= l || i == self.ramp.len() - 2 {
                let t = (left / l).min(1.0);
                return (w[0].0 + d * t, w[0].1 + (w[1].1 - w[0].1) * t, d.norm(), (w[1].1 - w[0].1) / l);
            }
            left -= l;
        }
        unreachable!()
    }
}
