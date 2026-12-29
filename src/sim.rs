//! Ball physics and pinball rules. Knows nothing about drawing, so it can be tested headless.
use crate::audio::Snd;
use crate::voice::Line;
use crate::table::*;

pub const DT: f64 = 1.0 / 2400.0;
/// How fast simulated time runs at the normal speed setting. Slowing time (rather than changing forces) keeps
/// every shot on the same path. The effective gravity is G * PACE^2, about 24 in/s^2: a gentle 5 degree slope.
pub const PACE: f64 = 0.78;
/// Down-table acceleration (in/s^2) in simulated time.
const G: f64 = 40.0;
const MAX_SPEED: f64 = 170.0;
const FLIP_W_UP: f64 = 23.0;
const FLIP_W_DOWN: f64 = 13.0;
const BALLS: u32 = 3;
const REPLAY_SCORE: u64 = 5_000_000;
/// Eyeball bumper hits that win the tongue over the first time, and how much hungrier it gets after each rescue.
const TONGUE_FEED: u32 = 35;
const TONGUE_MORE: u32 = 15;
/// Seconds the tongue takes to swallow a ball, or to wind up and fling it.
pub const TONGUE_EAT: f64 = 1.0;
pub const TONGUE_FLING: f64 = 0.55;
/// How hard the ramp slope pulls the ball back.
const RAMP_CLIMB: f64 = 60.0;
const TILT_LIMIT: f64 = 2.6;

pub const RANKS: [&str; 9] = ["Maggot", "Slug", "Slimeball", "Ooze Rat", "Gunk Punk", "Sludge Lord", "Vile Baron", "Filth Emperor", "Cosmic Gunk God"];
pub const PROG_NEEDED: u32 = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Attack, LaunchB, Ramp, ReLane, AnyTarget, Flag, Hyper, Worm, Fuel, Medal, Hazard, Drop, Well }
pub struct Mission { pub name: &'static str, pub steps: &'static [(Kind, u32, &'static str)], pub points: u64, pub prog: u32 }
use Kind::*;
#[rustfmt::skip]
pub const MISSIONS: [[Mission; 3]; 4] = [
    [Mission { name: "Eyeball Bash", steps: &[(Attack, 8, "Smash the eyeball bumpers")], points: 500_000, prog: 6 },
     Mission { name: "Gullet Run", steps: &[(Ramp, 3, "Fly up the launch ramp")], points: 500_000, prog: 6 },
     Mission { name: "Belly Flop", steps: &[(ReLane, 3, "Pass through the re-entry lanes")], points: 500_000, prog: 6 }],
    [Mission { name: "Tooth Collector", steps: &[(AnyTarget, 12, "Hit any targets")], points: 750_000, prog: 6 },
     Mission { name: "Flesh Flags", steps: &[(Flag, 40, "Spin the flags")], points: 750_000, prog: 6 },
     Mission { name: "Worm Feast", steps: &[(Worm, 2, "Enter any wormhole"), (Hyper, 1, "Report via the hyperspace chute")], points: 1_000_000, prog: 8 }],
    [Mission { name: "Bile Heist", steps: &[(Fuel, 6, "Roll over the fuel cells"), (Ramp, 1, "Escape up the launch ramp")], points: 1_000_000, prog: 6 },
     Mission { name: "Pus Storm", steps: &[(Attack, 25, "Smash the eyeball bumpers"), (LaunchB, 6, "Pop the pustule bumpers")], points: 1_250_000, prog: 8 },
     Mission { name: "Barf Up the Crew", steps: &[(Medal, 3, "Hit the medal targets"), (Hyper, 1, "Jump home through hyperspace")], points: 1_250_000, prog: 8 }],
    [Mission { name: "Rancid Rift", steps: &[(Worm, 3, "Enter the wormholes"), (Flag, 50, "Spin the flags to wind back time"), (Hyper, 1, "Seal it from the hyperspace chute")], points: 2_000_000, prog: 8 },
     Mission { name: "Mutant Siege", steps: &[(Hazard, 6, "Raise shields: hit the hazard targets"), (Attack, 30, "Smash the eyeball bumpers"), (Ramp, 1, "Break out up the launch ramp")], points: 2_500_000, prog: 8 },
     Mission { name: "Into the Guts", steps: &[(Ramp, 2, "Gather speed on the launch ramp"), (Well, 1, "Dive into the gravity well")], points: 3_000_000, prog: 12 }],
];
const RANK_TIER: [usize; 9] = [0, 0, 1, 1, 2, 2, 2, 3, 3];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MState { None, Offered(usize, usize), Active { tier: usize, idx: usize, step: usize, left: u32 } }

/// Everything that belongs to one player and survives between their balls.
#[derive(Clone, Debug)]
pub struct Player {
    pub score: u64, pub ball: u32, pub extra: u32, pub rank: usize, pub prog: u32, pub mission: MState, pub fuel: f64,
    pub bonus: u64, pub jackpot: u64, pub relane: [bool; 3], pub lalane: [bool; 3], pub attack_lv: usize, pub launch_lv: usize,
    pub medal: [bool; 3], pub medal_lv: usize, pub hazard: [bool; 3], pub kickback: [bool; 2], pub hyper: usize,
    pub fuel_lit: [bool; 3], pub replayed: bool, pub hyper_extra: bool, pub missions_done: u32, pub done: bool,
    /// Eyeballs fed to the tongue, how many it wants, and whether it now owes a rescue.
    pub fed: u32, pub hunger: u32, pub tongue_ready: bool,
}
impl Player {
    fn new() -> Player {
        Player { score: 0, ball: 1, extra: 0, rank: 0, prog: 0, mission: MState::None, fuel: 100.0, bonus: 0, jackpot: 20_000, relane: [false; 3], lalane: [false; 3],
            attack_lv: 0, launch_lv: 0, medal: [false; 3], medal_lv: 0, hazard: [false; 3], kickback: [true; 2], hyper: 0, fuel_lit: [false; 3],
            replayed: false, hyper_extra: false, missions_done: 0, done: false, fed: 0, hunger: TONGUE_FEED, tongue_ready: false }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sink { Worm(usize), Hyper, Well }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ball { Free, Ramp { s: f64, v: f64, scored: bool }, Held { sink: Sink, t: f64 }, /** Caught by the tongue in the drain. */ Tongue { t: f64, from: V2, save: bool }, Gone }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { Attract, Play, BonusCount { t: f64, total: u64 }, Over }
#[derive(Clone, Copy, Debug)]
pub enum Fx { Snd(Snd, f32), Say(Line), Spark(V2, [f32; 3], u32), /** Something awesome happened: stop the table and unleash the gunk. */ Storm }

#[derive(Clone, Copy, Default, Debug)]
pub struct Input { pub flip: [bool; 2], pub plunge: bool, /** One-shot nudge direction. */ pub nudge: Option<V2> }

#[derive(Default, Clone, Copy)]
pub struct Flash { pub attack: [f64; 4], pub launchb: [f64; 3], pub sling: [f64; 2], pub mission: [f64; 3], pub hazard: [f64; 3], pub medal: [f64; 3], pub kick: [f64; 2], pub post: f64 }

pub struct Sim {
    pub table: Table,
    pub pos: V2, pub vel: V2, pub z: f64, pub spin: f64, pub ball: Ball,
    /// Tip of the tongue: position and height.
    pub tongue: V2, pub tongue_z: f64,
    /// Launch bumper hits and time during the current visit to their nest.
    nest: u32, nest_t: f64,
    /// No gunknado before this time.
    calm_until: f64,
    /// Seconds the current ball has been in play.
    ball_t: f64,
    pub flip_a: [f64; 2], pub flip_w: [f64; 2],
    pub plunger: f64,
    pub flag_a: [f64; 2], pub flag_w: [f64; 2],
    pub drops: [bool; 3], drop_reset: f64,
    pub mult: usize, pub mult_t: f64,
    pub flash: Flash,
    pub tilt: f64, pub tilted: bool, pub shake: V2,
    pub save_t: f64, pub launched: bool,
    pub skill: Option<usize>, skill_t: f64,
    pub post_t: f64, pub well_t: f64,
    lv_t: [f64; 2], hyper_t: f64,
    pub phase: Phase, pub players: Vec<Player>, pub cur: usize,
    pub info: String, pub info_t: f64, queue: std::collections::VecDeque<String>,
    pub time: f64, pub fx: Vec<Fx>,
    sink_cd: f64, in_roll: Option<(u8, usize)>, stuck: f64, stuck_n: u32, wall_cd: f64,
    rng: u64, pub stats: std::collections::BTreeMap<String, u32>,
    bot_hold: [f64; 2], bot_wait: f64, bot_pull: f64, bot_cd: [f64; 2],
    /// How well the autopilot plays: 0 flips at random moments, 1 lets it roll and picks a shot.
    pub bot_skill: f64, bot_aim: f64,
}

pub const MULTS: [u64; 5] = [1, 2, 3, 5, 10];

/// Closest vector from flipper surface to `p`: (signed distance, outward normal).
pub fn flipper_dist(side: usize, ang: f64, p: V2) -> (f64, V2) {
    let sx = if side == 0 { 1.0 } else { -1.0 };
    let rel = p - FLIP_PIVOT[side];
    let rel = v2(rel.x * sx, rel.y); // mirror the right flipper into left-flipper space
    let (sn, cs) = ang.sin_cos();
    let (u, w) = (rel.x * cs + rel.y * sn, -rel.x * sn + rel.y * cs);
    let ws = if w < 0.0 { -1.0 } else { 1.0 };
    let sinp = (FLIP_R1 - FLIP_R2) / FLIP_LEN;
    let cosp = (1.0 - sinp * sinp).sqrt();
    let q = u - w.abs() * sinp / cosp;
    let (d, nu, nw) = if q <= 0.0 {
        let l = (u * u + w * w).sqrt().max(1e-9);
        (l - FLIP_R1, u / l, w / l)
    } else if q >= FLIP_LEN {
        let du = u - FLIP_LEN;
        let l = (du * du + w * w).sqrt().max(1e-9);
        (l - FLIP_R2, du / l, w / l)
    } else {
        (u * sinp + w.abs() * cosp - FLIP_R1, sinp, cosp * ws)
    };
    let n = v2(nu * cs - nw * sn, nu * sn + nw * cs);
    (d, v2(n.x * sx, n.y))
}

impl Sim {
    pub fn new(seed: u64) -> Sim {
        Sim {
            table: Table::new(), pos: v2(LANE_X, PLUNGER_Y + BALL_R), vel: v2(0.0, 0.0), z: 0.0, spin: 0.0, ball: Ball::Free,
            tongue: v2(MAW.x, 1.6), tongue_z: 0.5, nest: 0, nest_t: 0.0, calm_until: 0.0, ball_t: 0.0,
            flip_a: [FLIP_REST; 2], flip_w: [0.0; 2], plunger: 0.0, flag_a: [0.0; 2], flag_w: [0.0; 2], drops: [true; 3], drop_reset: 0.0,
            mult: 0, mult_t: 0.0, flash: Flash::default(), tilt: 0.0, tilted: false, shake: v2(0.0, 0.0), save_t: 0.0, launched: false,
            skill: None, skill_t: 0.0, post_t: 0.0, well_t: 0.0, lv_t: [0.0; 2], hyper_t: 0.0, phase: Phase::Attract, players: vec![Player::new()], cur: 0,
            info: String::new(), info_t: 0.0, queue: Default::default(), time: 0.0, fx: vec![], sink_cd: 0.0, in_roll: None, stuck: 0.0, stuck_n: 0, wall_cd: 0.0,
            rng: seed | 1, stats: Default::default(), bot_hold: [0.0; 2], bot_wait: 1.0, bot_pull: 0.8, bot_cd: [0.0; 2], bot_skill: 0.0, bot_aim: 0.0,
        }
    }
    pub fn rand(&mut self) -> f64 {
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 7; self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn p(&self) -> &Player { &self.players[self.cur] }
    fn pm(&mut self) -> &mut Player { &mut self.players[self.cur] }
    fn stat(&mut self, k: &str) { *self.stats.entry(k.to_string()).or_insert(0) += 1; }
    fn shout(&mut self, l: Line) { self.stat(&format!("voice {l:?}")); self.fx.push(Fx::Say(l)); }
    fn snd(&mut self, s: Snd, v: f32) { self.fx.push(Fx::Snd(s, v)); }
    /// Show a message. One that arrives while another is still fresh waits its turn, so big moments are not wiped out.
    pub fn say(&mut self, s: impl Into<String>) {
        if self.info_t > 2.8 { if self.queue.len() < 3 { self.queue.push_back(s.into()); } } else { self.info = s.into(); self.info_t = 4.0; }
    }
    /// Show a message at once and forget the ones waiting.
    pub fn say_now(&mut self, s: impl Into<String>) { self.queue.clear(); self.info = s.into(); self.info_t = 4.0; }

    pub fn start_game(&mut self, players: usize) {
        self.players = (0..players.clamp(1, 4)).map(|_| Player::new()).collect();
        self.cur = 0;
        self.phase = Phase::Play;
        self.new_ball();
        self.shout(Line::FeedMe);
        self.info_t = 0.0;
        if players > 1 { self.say_now(format!("Player 1, ball 1. {} players", players)); self.info_t = 2.5; }
    }
    /// Put a ball on the plunger. Table-level timers reset; player progress stays.
    fn new_ball(&mut self) {
        self.deploy();
        self.ball_t = 0.0;
        self.tilted = false; self.tilt = 0.0; self.launched = false; self.save_t = 0.0;
        self.mult = 0; self.mult_t = 0.0; self.drops = [true; 3]; self.drop_reset = 0.0; self.post_t = 0.0; self.well_t = 0.0;
        self.pm().bonus = 10_000;
        // Upgrades belong to the player, so each ball starts with a full countdown.
        let up = |on: bool| if on { 60.0 } else { 0.0 };
        self.lv_t = [up(self.p().attack_lv > 0), up(self.p().launch_lv > 0)]; self.hyper_t = up(self.p().hyper > 0);
        self.pm().kickback = [true; 2];
        self.skill = Some((self.rand() * 3.0) as usize % 3); self.skill_t = 0.0;
    }
    fn deploy(&mut self) {
        self.pos = v2(LANE_X, PLUNGER_Y + BALL_R); self.vel = v2(0.0, 0.0); self.z = 0.0; self.spin = 0.0;
        self.ball = Ball::Free; self.plunger = 0.0; self.stuck = 0.0; self.stuck_n = 0; self.in_roll = None;
    }
    pub fn in_lane(&self) -> bool { self.ball == Ball::Free && self.pos.x > FIELD_W && self.pos.y < 25.5 }
    fn on_plunger(&self) -> bool { self.in_lane() && self.pos.y < PLUNGER_Y + BALL_R + 0.3 }

    fn award(&mut self, pts: u64) {
        if self.tilted || self.phase != Phase::Play { return; }
        let m = MULTS[self.mult];
        self.pm().score += pts * m;
        self.pm().bonus += pts / 20;
        if self.p().score >= REPLAY_SCORE && !self.p().replayed { self.pm().replayed = true; self.extra_ball("Replay! Extra ball"); }
    }
    fn extra_ball(&mut self, why: &str) {
        self.pm().extra += 1; self.stat("extra ball"); self.shout(Line::TardoMode); self.snd(Snd::ExtraBall, 0.9); self.say(why);
    }

    /// The biggest celebration there is. Saved for rare feats and never twice in quick succession, in which case
    /// it returns false. Whoever draws the game freezes play while it lasts, and ball save covers the restart.
    fn gunknado(&mut self) -> bool {
        if self.tilted || self.phase != Phase::Play || self.time < self.calm_until { return false; }
        self.calm_until = self.time + 45.0 * PACE;
        self.save_t = self.save_t.max(6.0 * PACE);
        self.stat("gunknado"); self.fx.push(Fx::Storm); self.snd(Snd::Storm, 1.0); self.shout(Line::Gunknado);
        self.award(50_000);
        true
    }

    // ---------------------------------------------------------------- missions
    pub fn offer(&self, i: usize) -> (usize, usize) { (RANK_TIER[self.p().rank], i) }
    fn count(&mut self, k: Kind, n: u32) {
        if self.tilted { return; }
        let MState::Active { tier, idx, step, left } = self.p().mission else { return };
        let m = &MISSIONS[tier][idx];
        let want = m.steps[step].0;
        if !(want == k || (want == AnyTarget && matches!(k, Medal | Hazard | Drop))) { return; }
        if left > n { self.pm().mission = MState::Active { tier, idx, step, left: left - n }; return; }
        if step + 1 < m.steps.len() {
            self.pm().mission = MState::Active { tier, idx, step: step + 1, left: m.steps[step + 1].1 };
            self.snd(Snd::MissionSelect, 0.8); self.say("Objective complete");
            return;
        }
        self.pm().mission = MState::None;
        self.pm().missions_done += 1;
        self.stat("mission done");
        self.award(m.points);
        self.snd(Snd::MissionDone, 0.9);
        let l = [Line::SickoMode, Line::Nasty, Line::YeeBoi][(self.rand() * 3.0) as usize % 3]; self.shout(l);
        self.say(format!("Mission complete! {}", commas(m.points * MULTS[self.mult])));
        self.pm().prog += m.prog;
        if self.p().prog >= PROG_NEEDED && self.p().rank < RANKS.len() - 1 {
            self.pm().prog -= PROG_NEEDED;
            self.pm().rank += 1;
            let r = self.p().rank;
            self.stat("promotion"); if !self.gunknado() { self.shout(Line::YeeBoi); }
            self.snd(Snd::RankUp, 1.0);
            self.say(format!("Promotion to {}!", RANKS[r]));
        } else { let p = self.p().prog.min(PROG_NEEDED); self.pm().prog = p; }
    }
    fn select_mission(&mut self, i: usize) {
        if matches!(self.p().mission, MState::Active { .. }) { return; }
        let (t, i) = self.offer(i);
        self.pm().mission = MState::Offered(t, i);
        self.snd(Snd::MissionSelect, 0.8);
        self.say(format!("{} selected. Shoot the launch ramp to accept", MISSIONS[t][i].name));
    }

    // ---------------------------------------------------------------- features
    fn hit(&mut self, id: Id, vn: f64, at: V2, n: V2) {
        let live = !self.tilted;
        match id {
            Id::Attack(i) => {
                self.stat("attack bumper");
                self.flash.attack[i] = 0.18;
                self.snd(Snd::Bumper, 0.8);
                self.fx.push(Fx::Spark(at, [0.80, 0.06, 0.10], 9));
                let lv = self.p().attack_lv;
                self.award([500, 1000, 1500, 2000][lv]);
                if live { self.pm().jackpot += 500; self.feed_tongue(); }
                self.count(Attack, 1);
            }
            Id::LaunchB(i) => {
                self.stat("launch bumper");
                self.flash.launchb[i] = 0.18;
                self.snd(Snd::Pop, 0.75);
                self.fx.push(Fx::Spark(at, [0.85, 0.90, 0.15], 9));
                let lv = self.p().launch_lv;
                self.award([1500, 2500, 3500, 4500][lv]);
                self.count(LaunchB, 1);
            }
            Id::Sling(i) => { self.stat("slingshot"); self.fx.push(Fx::Spark(at, [0.45, 0.95, 0.10], 5)); self.flash.sling[i] = 0.12; self.snd(Snd::Sling, 0.7); self.award(100); }
            Id::Mission(i) if vn > 4.0 && live => {
                self.stat("mission target");
                self.flash.mission[i] = 0.4; self.snd(Snd::Target, 0.7); self.award(1000);
                self.count(AnyTarget, 1);
                self.select_mission(i);
            }
            Id::Hazard(i) if vn > 4.0 && live => {
                self.stat("hazard target");
                self.flash.hazard[i] = 0.4; self.snd(Snd::Target, 0.7); self.award(750);
                self.count(Hazard, 1);
                self.pm().hazard[i] = true;
                if self.p().hazard == [true; 3] {
                    self.pm().hazard = [false; 3]; self.pm().kickback = [true; 2];
                    self.award(5000); self.say("Shields up: both kickbacks restored");
                }
            }
            Id::Medal(i) if vn > 4.0 && live => {
                self.stat("medal target");
                self.flash.medal[i] = 0.4; self.snd(Snd::Target, 0.7); self.award(1500);
                self.count(Medal, 1);
                self.pm().medal[i] = true;
                if self.p().medal == [true; 3] {
                    self.pm().medal = [false; 3];
                    self.shout(Line::RedGold);
                    let lv = self.p().medal_lv + 1;
                    self.pm().medal_lv = lv;
                    match lv {
                        1 => { self.award(10_000); self.say("Bronze medal: 10,000"); self.snd(Snd::MissionSelect, 0.8); }
                        2 => { self.award(50_000); self.say("Silver medal: 50,000"); self.snd(Snd::MissionSelect, 0.8); }
                        3 => self.extra_ball("Gold medal: extra ball"),
                        _ => { self.award(100_000); self.say("Medal of honor: 100,000"); }
                    }
                }
            }
            Id::Drop(i) if vn > 3.0 => {
                self.stat("drop target");
                self.drops[i] = false; self.snd(Snd::Drop, 0.8); self.award(500);
                self.count(Drop, 1);
                if self.drops == [false; 3] {
                    self.drop_reset = 0.8;
                    if live {
                        self.mult = (self.mult + 1).min(MULTS.len() - 1); self.mult_t = 30.0;
                        self.shout(match MULTS[self.mult] { 2 => Line::TwoTwos, 3 => Line::ThreeThrees, 5 => Line::FiveFives, _ => Line::TenTens });
                        self.say(format!("Field multiplier {}x", MULTS[self.mult]));
                    }
                }
            }
            Id::Post => { self.flash.post = 0.2; self.snd(Snd::Wall, 0.8); }
            _ => if vn > 7.0 && self.wall_cd <= 0.0 { self.wall_cd = 0.05; self.snd(Snd::Wall, (vn as f32 / 60.0).min(0.7)); }
        }
        let _ = n;
    }

    fn feed_tongue(&mut self) {
        if self.phase != Phase::Play || self.p().tongue_ready { return; }
        self.pm().fed += 1;
        if self.p().fed >= self.p().hunger {
            let p = self.pm(); p.fed = 0; p.hunger += TONGUE_MORE; p.tongue_ready = true;
            self.stat("tongue ready"); self.snd(Snd::MissionSelect, 0.9); self.shout(Line::LickYou);
            self.say("The tongue likes you! It will fling your next ball back");
        }
    }

    fn roll(&mut self, k: (u8, usize)) {
        let i = k.1;
        match k.0 {
            0 => {
                self.stat("re-entry lane"); self.snd(Snd::Rollover, 0.7); self.award(500); self.count(ReLane, 1);
                if self.skill.take() == Some(i) {
                    self.stat("skill shot"); self.shout(Line::Disgusting);
                    let v = 25_000 * (self.p().rank as u64 + 1);
                    self.award(v); self.say(format!("Skill shot! {}", commas(v))); self.snd(Snd::MissionSelect, 0.9);
                }
                self.pm().relane[i] = true;
                if self.p().relane == [true; 3] {
                    self.pm().relane = [false; 3];
                    let l = (self.p().attack_lv + 1).min(3); self.pm().attack_lv = l; self.lv_t[0] = 60.0;
                    self.award(5000); self.say("Eyeball bumpers upgraded"); self.shout(Line::GnarGar);
                }
            }
            1 => {
                self.stat("launch lane"); self.snd(Snd::Rollover, 0.7); self.award(500);
                self.pm().lalane[i] = true;
                if self.p().lalane == [true; 3] {
                    self.pm().lalane = [false; 3];
                    let l = (self.p().launch_lv + 1).min(3); self.pm().launch_lv = l; self.lv_t[1] = 60.0;
                    self.award(5000); self.say("Pustule bumpers upgraded"); self.shout(Line::GnarGar);
                }
            }
            2 => { self.stat("return lane"); self.snd(Snd::Rollover, 0.6); self.award(5000); }
            3 => { if !self.p().kickback[i] { self.shout(Line::Frick); } self.stat("outlane"); self.snd(Snd::Rollover, 0.6); self.award(20_000); }
            _ => {
                self.stat("fuel cell"); self.snd(Snd::Rollover, 0.6); self.award(500); self.count(Fuel, 1);
                self.pm().fuel_lit[i] = true;
                let f = (self.p().fuel + 20.0).min(100.0); self.pm().fuel = f;
                if self.p().fuel_lit == [true; 3] { self.pm().fuel_lit = [false; 3]; self.pm().fuel = 100.0; self.award(10_000); self.say("Fully refueled: 10,000"); self.shout(Line::HolyConnoli); }
            }
        }
    }
    fn ramp_done(&mut self) {
        self.stat("ramp"); self.snd(Snd::Ramp, 0.8); self.award(5000);
        if self.tilted { return; }
        self.pm().fuel = 100.0;
        if let MState::Offered(tier, idx) = self.p().mission {
            let m = &MISSIONS[tier][idx];
            self.pm().mission = MState::Active { tier, idx, step: 0, left: m.steps[0].1 };
            self.stat("mission start"); self.shout(Line::WhyWePlay); self.snd(Snd::MissionStart, 0.9);
            self.say(format!("{} accepted", m.name));
        } else if self.p().mission == MState::None {
            // Going up the ramp with nothing picked offers a mission, so a good shot is never wasted.
            let i = (self.rand() * 3.0) as usize % 3; self.select_mission(i);
        } else { self.count(Ramp, 1); }
    }
    fn sink_in(&mut self, s: Sink) {
        self.vel = v2(0.0, 0.0);
        self.snd(Snd::SinkIn, 0.8);
        let mut hold = 0.9;
        match s {
            Sink::Worm(_) => { self.stat("wormhole"); let l = if self.rand() < 0.5 { Line::TrippyNicky } else { Line::TripularNicholas }; self.shout(l); self.award(2000); self.count(Worm, 1); }
            Sink::Hyper => {
                self.stat("hyperspace"); hold = 1.3;
                self.shout(Line::FunkyButtluvin);
                if !self.tilted {
                    self.count(Hyper, 1);
                    let l = self.p().hyper; self.pm().hyper = (l + 1) % 5; self.hyper_t = 60.0;
                    match l {
                        0 => { self.award(10_000); self.say("Hyperspace bonus: 10,000"); }
                        1 => { if !self.gunknado() { self.shout(Line::RedGold); } let j = self.p().jackpot; self.award(j); self.pm().jackpot = 20_000; self.say(format!("Jackpot! {}", commas(j * MULTS[self.mult]))); self.snd(Snd::MissionDone, 0.8); }
                        2 => { self.post_t = 60.0 * PACE; self.say("Center post raised for 60 seconds"); }
                        3 => { self.well_t = 45.0; self.say("Gravity well open"); }
                        _ => if !self.p().hyper_extra { self.pm().hyper_extra = true; self.extra_ball("Hyperspace: extra ball"); } else { self.award(150_000); self.say("Hyperspace bonus: 150,000"); }
                    }
                }
            }
            Sink::Well => { self.stat("gravity well"); if !self.gunknado() { self.shout(Line::TripularNicholas); } hold = 1.6; self.award(150_000); self.say("Gravity well: 150,000"); self.well_t = 0.0; self.count(Well, 1); }
        }
        self.ball = Ball::Held { sink: s, t: hold };
    }
    fn sink_out(&mut self, s: Sink) {
        let j = v2(self.rand() - 0.5, self.rand() - 0.5) * 5.0;
        self.ball = Ball::Free; self.sink_cd = 0.6; self.spin = 0.0;
        self.snd(Snd::Kickout, 0.8);
        match s {
            Sink::Worm(i) => { let o = (i + 1) % 3; self.pos = WORM[o]; self.vel = WORM_KICK[o] + j; }
            Sink::Hyper => { self.pos = HYPER; self.vel = v2(-1.5, -26.0) + v2(j.x * 0.6, j.y); }
            Sink::Well => { self.pos = WELL; self.vel = v2(j.x * 4.0, 45.0); }
        }
    }
    pub fn well_open(&self) -> bool {
        if self.well_t > 0.0 { return true; }
        matches!(self.p().mission, MState::Active { tier, idx, step, .. } if MISSIONS[tier][idx].steps[step].0 == Well)
    }

    fn drain(&mut self) {
        if self.phase != Phase::Play { self.deploy(); return; }
        if !self.tilted && self.save_t > 0.0 {
            self.stat("ball save"); let l = if self.rand() < 0.5 { Line::Doogle } else { Line::DougieDee }; self.shout(l); self.deploy(); self.save_t = 0.0; self.launched = true;
            self.snd(Snd::Reflex, 0.8); self.say_now("Ball saved. Launch it again"); return;
        }
        self.stat("drain");
        self.snd(Snd::Drain, 0.9);
        // A ball that barely got going earns contempt.
        self.shout(if self.ball_t < 15.0 * PACE { Line::BushLeague } else { Line::GetGunked });
        self.ball = Ball::Gone;
        let total = if self.tilted { 0 } else { self.p().bonus };
        self.say_now(if self.tilted { "Tilt: no bonus".to_string() } else { format!("End of ball bonus: {}", commas(total)) });
        self.phase = Phase::BonusCount { t: 2.6, total };
    }
    fn next_ball(&mut self, total: u64) {
        self.pm().score += total;
        if self.p().extra > 0 {
            self.pm().extra -= 1;
            self.phase = Phase::Play; self.new_ball(); self.say_now("Extra ball! Shoot again"); return;
        }
        let was = self.p().ball;
        if was >= BALLS { self.pm().done = true; } else { self.pm().ball += 1; }
        let n = self.players.len();
        for k in 1..=n {
            let c = (self.cur + k) % n;
            if !self.players[c].done {
                self.cur = c; self.phase = Phase::Play; self.new_ball();
                let b = self.p().ball;
                self.say_now(if n > 1 { format!("Player {}, ball {}", c + 1, b) } else { format!("Ball {} of {}", b, BALLS) });
                return;
            }
        }
        self.phase = Phase::Over; self.deploy(); self.snd(Snd::GameOver, 0.9); self.shout(Line::MrPoopyButthole); self.say_now("Game over. Press F2 or Enter to play again");
    }

    // ---------------------------------------------------------------- physics
    fn nudge(&mut self, d: V2) {
        self.shake = d * 0.28;
        if self.phase != Phase::Play || self.tilted || self.in_lane() { return; }
        self.snd(Snd::Nudge, 0.7);
        if self.ball == Ball::Free && !self.in_lane() { self.vel += d * 7.0; }
        self.tilt += 1.0;
        if self.tilt > TILT_LIMIT {
            self.tilted = true; self.stat("tilt"); self.snd(Snd::Tilt, 1.0); self.shout(Line::Douglas); self.say_now("TILT!");
            self.pm().mission = MState::None;
        } else if self.tilt > TILT_LIMIT - 1.0 { self.snd(Snd::Reflex, 0.8); self.say_now("Warning: tilt"); self.shout(Line::AfterSchool); }
    }

    /// Resolve a contact. `n` points at the ball, `sv` is the surface velocity there. Returns impact speed.
    fn bounce(&mut self, n: V2, pen: f64, sv: V2, e: f64, mu: f64) -> f64 {
        self.pos += n * pen;
        let rel = self.vel - sv;
        let vn = rel.dot(n);
        if vn >= 0.0 { return 0.0; }
        // Rubber and steel both get "deader" at speed, and slow contacts do not bounce at all.
        let e = if vn > -1.5 { 0.0 } else { e / (1.0 + 0.0035 * -vn) };
        let jn = -(1.0 + e) * vn;
        self.vel += n * jn;
        let t = n.perp();
        let slip = rel.dot(t) - BALL_R * self.spin;
        let jt = (-slip / 3.5).clamp(-mu * jn, mu * jn); // solid sphere, Coulomb limited
        self.vel += t * jt;
        self.spin -= 2.5 * jt / BALL_R;
        -vn
    }

    pub fn step(&mut self, inp: &Input) {
        self.time += DT;
        if let Some(d) = inp.nudge { self.nudge(d); }
        self.shake = self.shake * (1.0 - 14.0 * DT);
        self.tilt = (self.tilt - 0.4 * DT).max(0.0);
        self.timers();
        let alive = !self.tilted && matches!(self.phase, Phase::Play | Phase::Attract);
        for s in 0..2 {
            let on = inp.flip[s] && alive;
            let was = self.flip_w[s];
            let (target, acc) = if on { (FLIP_W_UP, 2200.0) } else { (-FLIP_W_DOWN, 900.0) };
            let w = if was < target { (was + acc * DT).min(target) } else { (was - acc * DT).max(target) };
            let a = self.flip_a[s] + w * DT;
            if on && was <= 0.0 && self.flip_a[s] < FLIP_UP - 0.05 { self.snd(Snd::FlipUp, 0.6); }
            if !on && was >= 0.0 && self.flip_a[s] > FLIP_REST + 0.3 { self.snd(Snd::FlipDown, 0.4); }
            if a >= FLIP_UP { self.flip_a[s] = FLIP_UP; self.flip_w[s] = 0.0; }
            else if a <= FLIP_REST { self.flip_a[s] = FLIP_REST; self.flip_w[s] = 0.0; }
            else { self.flip_a[s] = a; self.flip_w[s] = w; }
        }
        // Plunger: pull back while held, spring forward on release.
        let can_plunge = matches!(self.phase, Phase::Play | Phase::Attract);
        if inp.plunge && can_plunge { self.plunger = (self.plunger + DT / (1.3 * PACE)).min(1.0); }
        else if self.plunger > 0.0 {
            if self.on_plunger() && self.plunger > 0.05 {
                let k = 1.0 + (self.rand() - 0.5) * 0.012;
                self.vel = v2(0.0, 84.0 * self.plunger.sqrt() * k);
                // Last ball, or a full-power launch.
                if (self.p().ball >= BALLS && self.p().extra == 0 && self.plunger > 0.25) || self.plunger > 0.97 { self.shout(Line::Yolo); } else if self.plunger > 0.3 { self.shout(Line::RipIt); }
                self.snd(Snd::Launch, 0.4 + 0.5 * self.plunger as f32);
            }
            self.plunger = 0.0;
        }
        for i in 0..2 {
            let before = (self.flag_a[i] / std::f64::consts::PI).floor();
            self.flag_a[i] += self.flag_w[i] * DT;
            let n = ((self.flag_a[i] / std::f64::consts::PI).floor() - before).abs() as u32;
            if n > 0 { self.stat("flag spin"); self.snd(Snd::Spinner, 0.4); self.award(500); self.count(Flag, n); }
            self.flag_w[i] *= 1.0 - 1.1 * DT;
            if self.flag_w[i].abs() < 2.0 { // settle hanging straight down
                let rest = (self.flag_a[i] / std::f64::consts::PI).round() * std::f64::consts::PI;
                self.flag_w[i] = 0.0; self.flag_a[i] += (rest - self.flag_a[i]) * 6.0 * DT;
            }
        }
        // The tongue sways lazily, drifting toward the ball when it comes near, and lunges when it can reach it.
        let near = if self.ball == Ball::Free && self.pos.y < 9.0 && self.pos.x < FIELD_W { (1.0 - self.pos.y / 9.0).clamp(0.0, 1.0) } else { 0.0 };
        let (goal, gz, quick) = if let Ball::Tongue { .. } = self.ball { (self.pos, self.z + 0.35, 24.0) } else {
            let t = self.time;
            let idle = v2(MAW.x + 1.25 * (t * 1.5).sin() + 0.45 * (t * 3.7).sin(), 1.75 + 0.45 * (t * 2.3).sin());
            (idle + v2((self.pos.x - MAW.x).clamp(-2.0, 2.0) - idle.x + MAW.x, 0.5) * (near * 0.6), 0.55 + 0.25 * (t * 2.9).sin(), 7.0)
        };
        self.tongue += (goal - self.tongue) * (quick * DT); self.tongue_z += (gz - self.tongue_z) * quick * DT;
        // Balls that linger among the launch bumpers get a push toward the exit.
        if self.ball == Ball::Free && self.pos.x < 6.3 && self.pos.y > 21.3 {
            self.nest_t += DT; if self.nest_t > 0.8 { self.vel.y -= 60.0 * DT; }
        } else { self.nest = 0; self.nest_t = 0.0; }
        match self.ball {
            Ball::Gone => {}
            Ball::Held { sink, t } => {
                let c = match sink { Sink::Worm(i) => WORM[i], Sink::Hyper => HYPER, Sink::Well => WELL };
                self.pos += (c - self.pos) * (25.0 * DT);
                self.z = (self.z - 5.0 * DT).max(-1.2);
                if t <= DT { self.z = 0.0; self.sink_out(sink); } else { self.ball = Ball::Held { sink, t: t - DT }; }
            }
            Ball::Tongue { t, from, save } => {
                let t = t + DT; self.ball = Ball::Tongue { t, from, save }; self.vel = v2(0.0, 0.0);
                let ease = |k: f64| { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) };
                if save { // coil round it, wind up, and fling
                    let k = ease((t - 0.18) / 0.34);
                    self.pos = from + (v2(MAW.x, 0.3) - from) * k; self.z = 0.25 * k + slab_lift(self.pos.x) * ease(t / 0.10);
                    if t >= TONGUE_FLING {
                        self.stat("tongue save");
                        // While ball save is running that pays for the rescue, and the tongue keeps its favour.
                        let free = self.save_t > 0.0; self.save_t = 0.0; self.pm().tongue_ready = free;
                        self.ball = Ball::Free; self.z = 0.0; self.pos = v2(MAW.x, 3.95); self.spin = 0.0; self.sink_cd = 0.3;
                        let side = if self.rand() < 0.5 { -1.0 } else { 1.0 };
                        self.vel = v2(side * (7.0 + 4.0 * self.rand()), 76.0);
                        self.snd(Snd::Kickout, 0.9); self.snd(Snd::Sling, 0.9); self.shout(Line::Peener);
                        self.fx.push(Fx::Spark(v2(MAW.x, 3.0), [0.95, 0.45, 0.6], 14)); self.say_now(if free { "Flung back! The tongue still likes you" } else { "Flung back by the tongue!" });
                    }
                } else { // taste it, then drag it down the throat
                    let k = ease((t - 0.5) / 0.45); let w = ((t - 0.18) * 26.0).sin() * 0.12 * ease((t - 0.18) / 0.1) * (1.0 - k);
                    self.pos = from + (v2(MAW.x, -0.7) - from) * k + v2(w, 0.35 * ease((t - 0.15) / 0.2) * (1.0 - k)); self.z = 0.3 * ease((t - 0.15) / 0.2) * (1.0 - k) - 1.3 * k * k;
                    if t >= TONGUE_EAT { self.z = 0.0; self.drain(); }
                }
            }
            Ball::Ramp { s, v, scored } => self.step_ramp(s, v, scored),
            Ball::Free => self.step_free(),
        }
    }

    fn step_ramp(&mut self, s: f64, v: f64, scored: bool) {
        let (_, _, dir, dz) = self.table.ramp_at(s);
        let mut v = v + (-G * dir.y - RAMP_CLIMB * dz) * DT;
        v -= v * 0.15 * DT;
        let len = self.table.ramp_len;
        if s > len * 0.8 && v > 14.0 { v -= 200.0 * DT; }
        let s = s + v * DT;
        let (p, z, dir, _) = self.table.ramp_at(s);
        self.pos = p; self.z = z; self.vel = dir * v;
        if s <= 0.0 { self.ball = Ball::Free; self.z = 0.0; self.pos = RAMP_MOUTH - v2(0.0, 0.05); self.vel = v2(self.vel.x * 0.5, self.vel.y); return; }
        let mut scored = scored;
        if !scored && s > len * 0.72 { scored = true; self.ramp_done(); }
        self.ball = if s >= len { self.sink_cd = 0.2; Ball::Free } else { Ball::Ramp { s, v, scored } };
        self.spin = 0.0;
    }

    fn step_free(&mut self) {
        self.z = (self.z - 6.0 * DT).max(0.0);
        self.vel.y -= G * DT;
        self.vel = self.vel * (1.0 - 0.05 * DT); // rolling drag
        self.spin *= 1.0 - 0.6 * DT;
        if self.sink_cd <= 0.0 && !self.tilted && self.well_open() {
            let d = WELL - self.pos; let l = d.len();
            if l < 4.5 { self.vel += d.norm() * (260.0 / (1.0 + l)) * DT; self.vel = self.vel * (1.0 - 0.8 * DT); }
        }
        let sp = self.vel.len();
        if sp > MAX_SPEED { self.vel = self.vel * (MAX_SPEED / sp); }
        let prev = self.pos;
        self.pos += self.vel * DT;

        if self.pos.x > FIELD_W && self.pos.y < PLUNGER_Y + BALL_R { // resting on the plunger tip
            let pen = PLUNGER_Y + BALL_R - self.pos.y;
            self.bounce(v2(0.0, 1.0), pen, v2(0.0, 0.0), 0.25, 0.1);
        }
        for k in 0..self.table.cols.len() {
            let c = self.table.cols[k];
            match c.id {
                Id::Drop(i) if !self.drops[i] => continue,
                Id::Post if self.post_t <= 0.0 => continue,
                _ => {}
            }
            let (n, gap) = match c.shape {
                Shape::Seg { a, b, r } => {
                    let ab = b - a;
                    let t = ((self.pos - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
                    let d = self.pos - (a + ab * t);
                    if d.x.abs() > 1.0 || d.y.abs() > 1.0 { continue; }
                    (d.norm(), d.len() - r - BALL_R)
                }
                Shape::Circ { c, r } => { let d = self.pos - c; (d.norm(), d.len() - r - BALL_R) }
                Shape::Arch { c, r } => { let d = self.pos - c; if d.y < 0.0 { continue; } (-d.norm(), r - d.len() - BALL_R) }
            };
            if gap >= 0.0 { continue; }
            if let Some(f) = c.one_way { if n.dot(f) < 0.0 || self.vel.dot(f) > 0.0 { continue; } }
            let mu = if matches!(c.id, Id::Metal | Id::Gate) { 0.08 } else { 0.25 };
            let vn = self.bounce(n, -gap, v2(0.0, 0.0), c.e, mu);
            if vn <= 0.0 { continue; }
            // Powered elements add energy; they are dead after a tilt, like the real thing.
            let kick = match c.id { Id::Attack(_) => 40.0, Id::LaunchB(_) => { self.nest += 1; if self.nest <= 3 { 34.0 * 0.82f64.powi(self.nest as i32 - 1) } else { 6.0 } } Id::Sling(_) if vn > 3.0 => 40.0, _ => 0.0 };
            let powered = matches!(c.id, Id::Attack(_) | Id::LaunchB(_) | Id::Sling(_));
            if kick > 0.0 && !self.tilted {
                let out = self.vel.dot(n);
                let j = 1.0 + (self.rand() - 0.5) * 0.12;
                if out < kick * j { self.vel += n * (kick * j - out); }
                // Never let a ball bounce straight up and down on top of one bumper.
                if matches!(c.id, Id::LaunchB(_)) && n.x.abs() < 0.35 { self.vel.x += if n.x == 0.0 { 7.0 } else { 7.0 * n.x.signum() }; }
            }
            if !powered || (kick > 0.0 && !self.tilted) { self.hit(c.id, vn, self.pos - n * BALL_R, n); }
        }
        for s in 0..2 {
            let (d, n) = flipper_dist(s, self.flip_a[s], self.pos);
            let gap = d - BALL_R;
            if gap >= 0.0 { continue; }
            let arm = self.pos - n * BALL_R - FLIP_PIVOT[s];
            let w = if s == 0 { self.flip_w[s] } else { -self.flip_w[s] };
            let vn = self.bounce(n, -gap, arm.perp() * w, 0.62, 0.3);
            if vn > 8.0 && self.wall_cd <= 0.0 { self.wall_cd = 0.05; self.snd(Snd::Wall, 0.3); }
        }
        self.sensors(prev);
        self.unstick();
    }

    fn sensors(&mut self, prev: V2) {
        let p = self.pos;
        // Leaving the plunger lane starts the ball-save clock.
        if !self.launched && self.phase == Phase::Play && p.x < 18.0 && p.y > 24.0 { self.launched = true; self.save_t = 10.0 * PACE; self.skill_t = 6.0; }
        if p.y < -1.0 { self.drain(); return; }
        // A tongue that likes you reaches all the way across for the ball; otherwise it eats what falls in its mouth.
        let save = self.phase == Phase::Play && !self.tilted && self.p().tongue_ready;
        let edge = if save { (slab_y(p.x) + 0.5).max(1.9) } else { 1.9 }; // caught before it slips under the slab
        if p.y < edge && p.x < FIELD_W && (save || (p.x - MAW.x).abs() < 2.3) && self.vel.y < 0.0 {
            self.stat(if save { "tongue grab (save)" } else { "tongue grab" });
            if !save { self.shout(Line::Ligma); }
            self.snd(Snd::SinkIn, 0.8); self.ball = Ball::Tongue { t: 0.0, from: p, save }; return;
        }
        if prev.y < RAMP_MOUTH.y && p.y >= RAMP_MOUTH.y && p.x > 5.2 && p.x < 7.2 && self.vel.y > 0.0 {
            let v = self.vel.y * 0.97; self.stat("ramp entry"); self.shout(Line::Peener);
            self.ball = Ball::Ramp { s: 0.01, v, scored: false }; return;
        }
        for i in 0..2 {
            let (c, hw) = FLAG[i];
            if (prev.y - c.y) * (p.y - c.y) <= 0.0 && prev.y != p.y && (p.x - c.x).abs() < hw {
                self.flag_w[i] = self.vel.y * 0.9; self.vel = self.vel * 0.96;
            }
        }
        if self.sink_cd <= 0.0 {
            let sp = self.vel.len();
            for i in 0..3 { if (p - WORM[i]).len() < 0.5 && sp < 60.0 { self.sink_in(Sink::Worm(i)); return; } }
            if (p - HYPER).len() < 0.8 || (p.x > 16.1 && p.x < 17.75 && p.y > HYPER.y && p.y < 24.4) { self.sink_in(Sink::Hyper); return; }
            if self.well_open() && !self.tilted && (p - WELL).len() < 0.45 && sp < 50.0 { self.sink_in(Sink::Well); return; }
        }
        // Rollovers fire once per pass.
        let mut now = None;
        for (g, set, hx, hy) in [(0u8, &RELANE[..], 0.75, 0.3), (1, &LALANE[..], 0.7, 0.3), (2, &INLANE[..], 0.7, 0.3), (3, &OUTLANE[..], 0.8, 0.3), (4, &FUEL[..], 0.6, 0.6)] {
            for (i, c) in set.iter().enumerate() { if (p.x - c.x).abs() < hx && (p.y - c.y).abs() < hy { now = Some((g, i)); } }
        }
        if now != self.in_roll { self.in_roll = now; if let Some(k) = now { self.roll(k); } }
        for s in 0..2 {
            if (p.x - OUTLANE[s].x).abs() < 0.8 && p.y < 7.2 && p.y > 3.0 && self.vel.y < 0.0 && !self.tilted && self.p().kickback[s] {
                self.pm().kickback[s] = false; self.flash.kick[s] = 0.5; self.stat("kickback"); self.shout(Line::LeapingLizards);
                self.vel = v2(0.0, 62.0); self.snd(Snd::Kickout, 0.9); self.say("Kickback! Hit the hazard targets to restore it");
            }
        }
    }

    fn unstick(&mut self) {
        let cradled = self.flip_a.iter().any(|&a| a > FLIP_REST + 0.2);
        if self.vel.len() < 0.6 && !self.in_lane() && !cradled { self.stuck += DT; } else if self.vel.len() > 4.0 { self.stuck = 0.0; }
        if self.pos.y > 14.0 && self.vel.len() > 15.0 { self.stuck_n = 0; }
        if self.stuck > 3.0 {
            self.stuck = 0.0; self.stuck_n += 1; self.stat("stuck");
            let msg = format!("stuck at {:.0},{:.0}", self.pos.x, self.pos.y); self.stat(&msg);
            if self.stuck_n > 3 { self.deploy(); self.say("Ball recovered. Re-deploy"); }
            else { self.vel = v2((self.rand() - 0.5) * 30.0, 10.0 + self.rand() * 15.0); }
        }
        if !self.pos.x.is_finite() || self.pos.x < -0.6 || self.pos.x > 20.6 || self.pos.y > 36.6 { self.stat("ESCAPED"); self.deploy(); }
    }

    fn timers(&mut self) {
        let dec = |t: &mut f64| *t = (*t - DT).max(0.0);
        let f = &mut self.flash;
        for t in f.attack.iter_mut().chain(&mut f.launchb).chain(&mut f.sling).chain(&mut f.mission).chain(&mut f.hazard).chain(&mut f.medal).chain(&mut f.kick) { dec(t); }
        dec(&mut f.post); dec(&mut self.sink_cd); dec(&mut self.wall_cd); dec(&mut self.info_t);
        if self.info_t < 2.6 { if let Some(m) = self.queue.pop_front() { self.info = m; self.info_t = 4.0; } }
        if let Phase::BonusCount { t, total } = self.phase {
            if (t * 9.0) as i32 != ((t - DT) * 9.0) as i32 && total > 0 && t > 0.9 { self.snd(Snd::BonusTick, 0.4); }
            if t <= DT { self.next_ball(total); } else { self.phase = Phase::BonusCount { t: t - DT, total }; }
            return;
        }
        if self.drop_reset > 0.0 { self.drop_reset -= DT; if self.drop_reset <= 0.0 { self.drops = [true; 3]; self.snd(Snd::Drop, 0.6); } }
        if self.phase != Phase::Play || self.in_lane() { return; }
        self.ball_t += DT;
        if !matches!(self.ball, Ball::Tongue { .. }) { dec(&mut self.save_t); }
        dec(&mut self.post_t); dec(&mut self.well_t);
        if self.skill_t > 0.0 { self.skill_t -= DT; if self.skill_t <= 0.0 { self.skill = None; } }
        if self.mult > 0 { self.mult_t -= DT; if self.mult_t <= 0.0 { self.mult -= 1; self.mult_t = 30.0; } }
        for i in 0..2 {
            if self.lv_t[i] > 0.0 { self.lv_t[i] -= DT; if self.lv_t[i] <= 0.0 {
                let p = &mut self.players[self.cur];
                let l = if i == 0 { &mut p.attack_lv } else { &mut p.launch_lv };
                *l = l.saturating_sub(1); if *l > 0 { self.lv_t[i] = 60.0; }
            } }
        }
        if self.hyper_t > 0.0 { self.hyper_t -= DT; if self.hyper_t <= 0.0 && self.p().hyper > 0 { self.pm().hyper -= 1; self.hyper_t = 60.0; } }
        if matches!(self.p().mission, MState::Active { .. }) {
            let was = self.p().fuel;
            let now = was - 100.0 / 90.0 * DT;
            self.pm().fuel = now;
            if was >= 20.0 && now < 20.0 { self.snd(Snd::Reflex, 0.8); self.say("Fuel low! Roll over fuel cells or take the ramp"); self.shout(Line::DataCenters); }
            if now <= 0.0 { self.pm().fuel = 100.0; self.pm().mission = MState::None; self.stat("mission aborted"); self.shout(Line::Frick); self.snd(Snd::Tilt, 0.5); self.say("Out of fuel. Mission aborted"); }
        }
    }

    // ---------------------------------------------------------------- autopilot (demo mode and tests)
    pub fn autopilot(&mut self) -> Input {
        let mut inp = Input::default();
        if self.on_plunger() && self.vel.len() < 1.0 {
            self.bot_wait -= DT;
            if self.bot_wait <= 0.0 {
                if self.plunger < self.bot_pull { inp.plunge = true; }
                else { self.bot_wait = 0.8; self.bot_pull = 0.45 + 0.54 * self.rand(); }
            }
        }
        if self.bot_skill > 0.0 { self.bot_aimed(&mut inp); return inp; }
        for s in 0..2 {
            self.bot_hold[s] -= DT; self.bot_cd[s] -= DT;
            if self.ball == Ball::Free && self.bot_cd[s] <= 0.0 {
                let sx = if s == 0 { 1.0 } else { -1.0 };
                let u = (self.pos.x - FLIP_PIVOT[s].x) * sx;
                let (d, _) = flipper_dist(s, self.flip_a[s], self.pos);
                if u > 0.9 && u < 3.2 && d < 1.0 && self.vel.y < 2.0 && self.pos.y > 3.4 {
                    self.bot_cd[s] = 0.03;
                    if self.rand() < 0.35 { self.bot_hold[s] = 0.16; self.bot_cd[s] = 0.35; }
                }
            }
            inp.flip[s] = self.bot_hold[s] > 0.0;
        }
        inp
    }
    /// A steadier player: lets the ball roll and flips at a chosen spot, with
    /// aim that gets shakier as skill drops.
    fn bot_aimed(&mut self, inp: &mut Input) {
        for s in 0..2 {
            self.bot_hold[s] -= DT; self.bot_cd[s] -= DT;
            let sx = if s == 0 { 1.0 } else { -1.0 };
            let u = (self.pos.x - FLIP_PIVOT[s].x) * sx;
            let (d, _) = flipper_dist(s, self.flip_a[s], self.pos);
            if self.ball == Ball::Free && self.bot_cd[s] <= 0.0 && self.bot_hold[s] <= 0.0 && self.pos.y > 3.2 && u > 0.2 && u < 3.3 {
                if self.bot_aim == 0.0 { self.bot_aim = 1.15 + 1.45 * self.rand() + (self.rand() - 0.5) * 1.6 * (1.0 - self.bot_skill); }
                // Reacts to where the ball will be a moment from now.
                let soon = u + self.vel.x * sx * 0.012;
                if d < 0.75 && self.vel.y < 3.0 && (soon >= self.bot_aim || self.vel.y < -28.0) { self.bot_hold[s] = 0.17; self.bot_cd[s] = 0.3; self.bot_aim = 0.0; self.stat("bot flip"); }
            }
            inp.flip[s] = self.bot_hold[s] > 0.0;
        }
        // Save a ball heading between the flippers with a nudge now and then.
        if self.ball == Ball::Free && self.tilt < 0.3 && self.pos.y < 9.0 && self.pos.y > 7.0 && (self.pos.x - MAW.x).abs() < 0.7 && self.vel.y < -12.0 && self.rand() < 0.004 * self.bot_skill {
            inp.nudge = Some(v2(if self.pos.x < MAW.x { -1.0 } else { 1.0 }, 0.25));
        }
    }
}

pub fn commas(n: u64) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { o.push(','); } o.push(c); }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sim(seed: u64) -> Sim { let mut s = Sim::new(seed.wrapping_mul(0x9E3779B97F4A7C15)); s.start_game(1); s.info_t = 0.0; s }

    #[test]
    fn full_games_are_healthy() {
        let mut all = std::collections::BTreeMap::<String, u32>::new();
        let (mut scores, mut secs) = (vec![], 0.0);
        for g in 0..40 {
            let mut s = sim(g + 1);
            let mut n = 0u64;
            while s.phase != Phase::Over && n < 2400 * 1800 { let i = s.autopilot(); s.step(&i); s.fx.clear(); n += 1; }
            assert!(s.phase == Phase::Over, "game {g} never ended: {:?} {:?}", s.pos, s.ball);
            secs += s.time; scores.push(s.p().score);
            for (k, v) in s.stats { *all.entry(k).or_insert(0) += v; }
        }
        scores.sort();
        println!("mean ball {:.0}s, scores min {} median {} max {}", secs / 120.0, scores[0], scores[20], scores[39]);
        for (k, v) in &all { println!("{k:20} {:.2}/game", *v as f64 / 40.0); }
        assert!(!all.contains_key("ESCAPED"));
        for k in ["attack bumper", "launch bumper", "slingshot", "mission target", "hazard target", "medal target", "drop target", "re-entry lane", "launch lane", "return lane", "outlane", "fuel cell", "ramp", "wormhole", "hyperspace", "flag spin", "kickback", "ball save", "skill shot", "mission start", "voice FeedMe", "voice GetGunked", "voice Yolo", "voice TrippyNicky", "voice RedGold", "voice Doogle", "voice MrPoopyButthole", "voice Nasty", "voice Disgusting", "voice TripularNicholas", "voice DougieDee", "voice Peener", "voice GnarGar", "voice SickoMode", "voice FunkyButtluvin", "voice LeapingLizards", "voice HolyConnoli", "voice Frick", "voice TwoTwos", "voice RipIt", "voice Ligma", "voice BushLeague", "voice LickYou", "voice WhyWePlay", "voice YeeBoi", "voice Gunknado", "tongue grab", "tongue ready", "tongue save"] {
            assert!(all.contains_key(k), "feature never reached: {k}");
        }
        assert!(all.get("stuck").copied().unwrap_or(0) < 20, "ball sticks too often");
    }
    /// Not a check: plays many games on all cores and reports how they feel. Run with `cargo test --release survey -- --ignored --nocapture`.
    #[test] #[ignore]
    fn survey() {
        for skill in [0.0, 1.0] {
            let runs: Vec<_> = std::thread::scope(|sc| { let js: Vec<_> = (0..6u64).map(|t| sc.spawn(move || {
                let mut out = vec![]; for g in 0..15 {
                    let mut s = sim(1000 + t * 1000 + g); s.bot_skill = skill;
                    let (mut balls, mut last, mut b0) = (vec![], None::<&str>, 0.0); let mut nest = vec![]; let (mut inn, mut h0, mut after) = (0.0, 0u32, None::<f64>); let mut fate = std::collections::BTreeMap::<&str, u32>::new(); let mut lost = std::collections::BTreeMap::<String, u32>::new();
                    let mut drains = 0; let mut n = 0u64; let mut feature = "launch"; let mut seen = s.stats.clone();
                    while s.phase != Phase::Over && n < 2400 * 3600 {
                        let i = s.autopilot(); s.step(&i); s.fx.clear(); n += 1;
                        let hits = s.stats.get("launch bumper").copied().unwrap_or(0);
                        let inside = s.ball == Ball::Free && s.pos.x < 4.9 && s.pos.y > 21.5;
                        if inside { if inn == 0.0 { h0 = hits; } inn += DT / PACE; } else if inn > 0.0 { nest.push((inn, hits - h0)); inn = 0.0; if s.pos.y < 21.6 && s.ball == Ball::Free { after = Some(0.0); } }
                        if let Some(t) = &mut after { *t += DT / PACE; let f = if s.pos.x < 1.7 && s.pos.y < 11.0 { Some("left outlane") } else if s.pos.x > 16.8 && s.pos.x < 18.5 && s.pos.y < 11.0 { Some("right outlane") } else if (0..2).any(|k| flipper_dist(k, s.flip_a[k], s.pos).0 < BALL_R + 0.05) { Some("reaches a flipper") } else if s.pos.y < 3.0 { Some("straight down the middle") } else if s.pos.y > 24.0 { Some("back up top") } else if *t > 8.0 { Some("elsewhere") } else { None }; if let Some(f) = f { *fate.entry(f).or_insert(0) += 1; after = None; } }
                        if n % 24 == 0 { for f in ["attack bumper", "launch bumper", "slingshot", "wormhole", "hyperspace", "kickback", "mission target", "hazard target", "medal target", "drop target", "ramp"] { if s.stats.get(f) != seen.get(f) { feature = f; } } seen = s.stats.clone(); }
                        if s.ball == Ball::Free && s.pos.y < 7.0 { if s.pos.x < 1.7 { last = Some("left outlane"); } else if s.pos.x > 16.8 && s.pos.x < 18.5 { last = Some("right outlane"); } else if s.pos.y > 5.0 { last = Some("middle"); } }
                        let d = s.stats.get("drain").copied().unwrap_or(0);
                        if d > drains { drains = d; balls.push(s.ball_t / PACE - b0); b0 = 0.0; *lost.entry(format!("lost by {}", last.unwrap_or("?"))).or_insert(0) += 1; *lost.entry(format!("after {feature}")).or_insert(0) += 1; }
                    }
                    out.push((s.p().score, s.p().rank, balls, nest, fate, lost, s.stats.clone(), s.time / PACE));
                } out })).collect(); js.into_iter().flat_map(|j| j.join().unwrap()).collect() });
            let g = runs.len(); let mut sc: Vec<u64> = runs.iter().map(|r| r.0).collect(); sc.sort();
            let mut b: Vec<f64> = runs.iter().flat_map(|r| r.2.clone()).collect(); b.sort_by(f64::total_cmp); let q = |v: &[f64], k: f64| v[((v.len() - 1) as f64 * k) as usize];
            println!("\n===== skill {skill}: {g} games, {} balls. ball seconds p10 {:.0} p25 {:.0} p50 {:.0} p75 {:.0} p90 {:.0}; under 10 s {:.0}%; game {:.0} s", b.len(), q(&b, 0.1), q(&b, 0.25), q(&b, 0.5), q(&b, 0.75), q(&b, 0.9), 100.0 * b.iter().filter(|x| **x < 10.0).count() as f64 / b.len() as f64, runs.iter().map(|r| r.7).sum::<f64>() / g as f64);
            println!("score p10 {} p50 {} p90 {} max {}; ranks {:?}", commas(sc[g / 10]), commas(sc[g / 2]), commas(sc[g * 9 / 10]), commas(sc[g - 1]), (0..9).map(|k| runs.iter().filter(|r| r.1 == k).count()).collect::<Vec<_>>());
            let mut nt: Vec<f64> = runs.iter().flat_map(|r| r.3.iter().map(|x| x.0)).collect(); nt.sort_by(f64::total_cmp); let nh: Vec<u32> = runs.iter().flat_map(|r| r.3.iter().map(|x| x.1)).collect();
            println!("nest: {} visits ({:.1}/game), secs p50 {:.1} p90 {:.1} max {:.1}; hits mean {:.1}, share with 0/1/2/3/4/5+ hits {:?}", nt.len(), nt.len() as f64 / g as f64, q(&nt, 0.5), q(&nt, 0.9), q(&nt, 1.0), nh.iter().sum::<u32>() as f64 / nh.len() as f64, (0..6).map(|k| 100 * nh.iter().filter(|h| (**h).min(5) == k).count() / nh.len()).collect::<Vec<_>>());
            for w in 4..6 { let mut m = std::collections::BTreeMap::<String, u32>::new(); for r in &runs { if w == 4 { for (k, v) in &r.4 { *m.entry(format!("nest exit: {k}")).or_insert(0) += v; } } else { for (k, v) in &r.5 { *m.entry(k.clone()).or_insert(0) += v; } } }
                let t: u32 = m.values().sum(); let t = if w == 5 { t / 2 } else { t }; for (k, v) in m { println!("  {k}: {}%", v * 100 / t.max(1)); } }
            let mut all = std::collections::BTreeMap::<String, u32>::new(); for r in &runs { for (k, v) in &r.6 { *all.entry(k.clone()).or_insert(0) += v; } }
            println!("{}", all.iter().filter(|(k, _)| !k.starts_with("voice") && !k.starts_with("stuck at")).map(|(k, v)| format!("{k} {:.2}", *v as f64 / g as f64)).collect::<Vec<_>>().join(", "));
        }
    }
    /// The nest left of the ramp should spit balls out promptly, in real seconds at normal speed.
    #[test]
    fn left_bumpers_do_not_hog_the_ball() {
        let mut stays: Vec<(f64, u32)> = vec![];
        let mut slow = std::collections::BTreeMap::new();
        for g in 0..40 {
            let mut s = sim(g + 500); let (mut t, mut hits0, mut n) = (0.0, 0, 0u64);
            while s.phase != Phase::Over && n < 2400 * 1800 {
                let i = s.autopilot(); s.step(&i); s.fx.clear(); n += 1;
                let hits = s.stats.get("launch bumper").copied().unwrap_or(0);
                if s.ball == Ball::Free && s.pos.x < 4.9 && s.pos.y > 21.5 { if t == 0.0 { hits0 = hits; } t += DT / PACE; if t > 3.0 { *slow.entry((s.pos.x.round() as i32, s.pos.y.round() as i32)).or_insert(0u32) += 1; } }
                else if t > 0.0 { if hits > hits0 { stays.push((t, hits - hits0)); } t = 0.0; }
            }
        }
        println!("where slow balls sit: {slow:?}");
        stays.sort_by(|a, b| a.0.total_cmp(&b.0)); let k = stays.len();
        println!("left nest: {k} visits, typical {:.1} s, slowest tenth {:.1} s, worst {:.1} s, mean hits {:.1}", stays[k / 2].0, stays[k * 9 / 10].0, stays[k - 1].0, stays.iter().map(|s| s.1 as f64).sum::<f64>() / k as f64);
        assert!(stays[k * 9 / 10].0 < 3.0 && stays[k - 1].0 < 6.0, "nest holds the ball too long");
        assert!(stays.iter().map(|s| s.1 as f64).sum::<f64>() / k as f64 > 4.0, "nest drops the ball too easily");
    }
    #[test]
    fn plunge_strength_matters() {
        for k in 1..=20 {
            let pull = k as f64 / 20.0;
            let mut s = sim(7);
            while s.plunger < pull - 1e-3 { s.step(&Input { plunge: true, ..Default::default() }); }
            let mut lane = "returned to lane".to_string();
            let mut left = false;
            for _ in 0..2400 * 6 {
                s.step(&Input::default());
                left |= s.pos.x < 18.0;
                if let Some((0, i)) = s.in_roll { lane = format!("re-entry lane {i}"); break; }
                if left && s.pos.y < 30.0 { lane = format!("fell at x={:.1}", s.pos.x); break; }
            }
            println!("pull {pull:.2}: {lane}");
            if pull <= 0.2 { assert!(!left, "pull {pull}"); }
            if pull >= 0.4 { assert!(left, "pull {pull}"); }
        }
    }
    #[test]
    fn flippers_reach_the_top_and_can_cradle() {
        let mut best: f64 = 0.0;
        for k in 0..60 {
            let mut s = sim(3);
            s.pos = v2(3.0, 8.2); s.launched = true;
            for n in 0..2400 * 3 { let on = n > 600 + k * 24; s.step(&Input { flip: [on, false], ..Default::default() }); best = best.max(s.pos.y); }
        }
        println!("highest shot from a rolling ball: {best:.1}");
        assert!(best > 30.0);
        let mut s = sim(3);
        s.pos = v2(3.0, 8.2); s.launched = true;
        for _ in 0..2400 * 5 { s.step(&Input { flip: [true, false], ..Default::default() }); }
        println!("cradled at {:?} v={:?}", s.pos, s.vel);
        assert!(s.vel.len() < 0.5 && s.pos.y > 5.0);
    }
    /// Roll a ball down each inlane, flip at every possible moment, and see how wide each shot's timing window is.
    #[test]
    fn main_shots_are_makeable() {
        let mut win = std::collections::BTreeMap::<(usize, &str), u32>::new();
        for side in 0..2 {
            for k in 0..300 { // 2 ms steps
                let mut s = sim(3);
                s.pos = v2(if side == 0 { 3.0 } else { FIELD_W - 3.0 }, 8.2); s.launched = true;
                for n in 0..2400 * 2 {
                    let mut i = Input::default(); i.flip[side] = n > 600 + k * 5; s.step(&i);
                    let hit = ["ramp", "hyperspace", "mission target", "hazard target", "medal target", "drop target", "wormhole", "attack bumper"].into_iter().find(|h| s.stats.contains_key(*h));
                    if let Some(h) = hit { *win.entry((side, h)).or_insert(0) += 2; break; }
                }
            }
        }
        for ((s, h), ms) in &win { println!("{} flipper -> {h}: {ms} ms window", ["left", "right"][*s]); }
        assert!(win.contains_key(&(1, "ramp")) && win.contains_key(&(0, "hyperspace")) && win.contains_key(&(1, "mission target")));
    }
    #[test]
    fn tilt_kills_flippers_and_bonus() {
        let mut s = sim(1);
        s.pos = v2(9.0, 20.0);
        for _ in 0..3 { s.step(&Input { nudge: Some(v2(1.0, 0.0)), ..Default::default() }); }
        assert!(s.tilted && s.stats.contains_key("voice Douglas") && s.stats.contains_key("voice AfterSchool"));
        s.extra_ball("test"); assert!(s.stats.contains_key("voice TardoMode")); s.pm().extra = 0;
        let score = s.p().score;
        s.pos = v2(9.25, 2.0); s.vel = v2(0.0, -5.0); s.save_t = 9.0;
        for _ in 0..2700 { s.step(&Input { flip: [true, true], ..Default::default() }); }
        assert_eq!(s.flip_a, [FLIP_REST; 2]);
        assert!(matches!(s.phase, Phase::BonusCount { total: 0, .. }), "ball save must not apply after a tilt");
        for _ in 0..2400 * 3 { s.step(&Input::default()); }
        assert_eq!((s.p().score, s.p().ball, s.tilted), (score, 2, false));
    }
    #[test]
    fn tongue_eats_unless_fed() {
        let drop = |s: &mut Sim| { s.launched = true; s.save_t = 0.0; s.ball = Ball::Free; s.pos = v2(9.6, 3.0); s.vel = v2(0.0, -8.0); };
        let mut s = sim(4); drop(&mut s);
        for _ in 0..2400 * 2 { s.step(&Input::default()); }
        assert!(matches!(s.phase, Phase::BonusCount { .. }), "an unfed tongue swallows the ball");
        for seed in 0..30 {
            let mut s = sim(seed + 40);
            for _ in 0..TONGUE_FEED { assert!(!s.p().tongue_ready); s.hit(Id::Attack(0), 20.0, ATTACK[0], v2(0.0, 1.0)); }
            assert!(s.p().tongue_ready && s.p().hunger == TONGUE_FEED + TONGUE_MORE);
            drop(&mut s); let mut top: f64 = 0.0;
            for _ in 0..2400 * 3 / 2 { s.step(&Input::default()); if s.ball == Ball::Free { top = top.max(s.pos.y); } }
            assert!(top > 15.0 && s.phase == Phase::Play && !s.p().tongue_ready, "seed {seed}: flung only to {top}");
        }
        // It reaches a ball anywhere across the drain, side lanes included, and ball save spares the favour.
        for x in [0.7, 3.0, 5.5, 9.25, 13.0, 15.5, 17.6] { for safe in [0.0, 3.0] {
            let mut s = sim(12); s.pm().tongue_ready = true; s.pm().kickback = [false; 2]; drop(&mut s); s.save_t = safe; s.pos = v2(x, 2.5);
            let mut top: f64 = 0.0;
            for _ in 0..2400 * 3 / 2 { s.step(&Input::default()); if s.ball == Ball::Free { top = top.max(s.pos.y); } }
            assert!(top > 15.0 && s.phase == Phase::Play && s.stats.contains_key("tongue save"), "x {x}: flung only to {top}");
            assert_eq!(s.p().tongue_ready, safe > 0.0);
        } }
        // After a tilt it eats the ball no matter what, and keeps owing the favour.
        let mut s = sim(9); s.pm().tongue_ready = true; s.tilted = true; drop(&mut s);
        for _ in 0..2400 * 2 { s.step(&Input::default()); }
        assert!(matches!(s.phase, Phase::BonusCount { total: 0, .. }) && s.p().tongue_ready);
    }
    #[test]
    fn messages_wait_and_ball_save_is_honoured() {
        let mut s = sim(2); s.say("one"); s.say("two"); assert_eq!(s.info, "one");
        for _ in 0..2400 * 2 { s.step(&Input::default()); } assert_eq!(s.info, "two");
        // Nudging a ball that has not been launched is harmless.
        for _ in 0..6 { s.step(&Input { nudge: Some(v2(0.0, 1.0)), ..Default::default() }); } assert!(!s.tilted);
        // Swallowed with a sliver of ball save left: the ball comes back.
        s.launched = true; s.save_t = 0.3; s.pos = v2(9.3, 1.95); s.vel = v2(0.0, -8.0);
        for _ in 0..2400 * 2 { s.step(&Input::default()); }
        assert!(s.phase == Phase::Play && s.in_lane());
    }
    #[test]
    fn each_multiplier_has_its_line() {
        let mut s = sim(6);
        for line in [Line::TwoTwos, Line::ThreeThrees, Line::FiveFives, Line::TenTens] {
            s.fx.clear(); s.drops = [true; 3];
            for i in 0..3 { s.hit(Id::Drop(i), 20.0, s.pos, v2(0.0, -1.0)); }
            let said: Vec<_> = s.fx.iter().filter_map(|f| if let Fx::Say(l) = f { Some(*l) } else { None }).collect();
            assert_eq!(said, [line], "at {}x", MULTS[s.mult]);
        }
    }
    #[test]
    fn mission_flow_and_promotion() {
        let mut s = sim(1);
        for _ in 0..2 {
            s.hit(Id::Mission(0), 20.0, s.pos, v2(1.0, 0.0));
            assert!(matches!(s.p().mission, MState::Offered(0, 0)));
            s.ramp_done();
            for _ in 0..8 { assert!(matches!(s.p().mission, MState::Active { .. })); s.count(Attack, 1); }
            assert_eq!(s.p().mission, MState::None);
        }
        assert_eq!(s.p().rank, 1);
        assert!(s.stats.contains_key("voice Gunknado") && s.fx.iter().any(|f| matches!(f, Fx::Storm)) && s.save_t > 4.0);
        // Not again straight away, never after a tilt, and never in the demo.
        assert!(!s.gunknado()); s.time += 60.0; assert!(s.gunknado());
        s.time += 60.0; s.tilted = true; assert!(!s.gunknado()); s.tilted = false; s.phase = Phase::Attract; assert!(!s.gunknado());
    }
    #[test]
    fn players_alternate_and_extra_ball_repeats() {
        let mut s = Sim::new(5); s.start_game(2);
        s.next_ball(0); assert_eq!((s.cur, s.p().ball), (1, 1));
        s.pm().extra = 1; s.next_ball(0); assert_eq!((s.cur, s.p().ball), (1, 1));
        for _ in 0..5 { s.next_ball(0); }
        assert_eq!(s.phase, Phase::Over);
    }
}
