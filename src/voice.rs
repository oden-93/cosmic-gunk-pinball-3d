//! The thing in the drain talks. Plain speech recordings are turned demonic at startup.
use crate::audio::wav_bytes;
use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, stop_sound};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Line { GetGunked, Yolo, Douglas, TrippyNicky, RedGold, Doogle, MrPoopyButthole, FeedMe, Nasty, Disgusting, YeeBoi,
    TripularNicholas, DougieDee, Peener, GnarGar, SickoMode, FunkyButtluvin, LeapingLizards, HolyConnoli, Frick, TwoTwos, RipIt, DataCenters, Ligma, BushLeague, AfterSchool, ThreeThrees, LickYou, FiveFives, WhyWePlay, TardoMode, TenTens, Gunknado }
use Line::*;

pub const LINES: [Line; 33] = [GetGunked, Yolo, Douglas, TrippyNicky, RedGold, Doogle, MrPoopyButthole, FeedMe, Nasty, Disgusting, YeeBoi,
    TripularNicholas, DougieDee, Peener, GnarGar, SickoMode, FunkyButtluvin, LeapingLizards, HolyConnoli, Frick, TwoTwos, RipIt, DataCenters, Ligma, BushLeague, AfterSchool, ThreeThrees, LickYou, FiveFives, WhyWePlay, TardoMode, TenTens, Gunknado];

impl Line {
    pub fn text(self) -> &'static str {
        match self {
            GetGunked => "GET GUNKED!", Yolo => "YOLO!", Douglas => "DOUGLAS!", TrippyNicky => "TRIPPY NICKY!", RedGold => "RED GOLD!",
            Doogle => "DOOGLE!", MrPoopyButthole => "MR POOPY BUTTHOLE", FeedMe => "FEED ME!", Nasty => "NASTY!", Disgusting => "DISGUSTING!", YeeBoi => "YEEEEEEEEE BOIIIIIIIII!",
            TripularNicholas => "TRIPULAR NICHOLAS!", DougieDee => "DOUGIE DEE!", Peener => "HOLD ONTO YOUR PEENER!", GnarGar => "GNAR GAR!", SickoMode => "SICKO MODE!", FunkyButtluvin => "FUNKY BUTTLUVIN!", LeapingLizards => "LEAPING LIZARDS!", HolyConnoli => "HOLY CONNOLI!", Frick => "FRICK!!",
            TwoTwos => "TWO TWOS MY POO POOS!", RipIt => "RIP IT!", DataCenters => "DATA CENTERS????", Ligma => "LIGMA!", BushLeague => "BUSH LEAGUE!", AfterSchool => "THIS AIN'T NO AFTER SCHOOL SPECIAL!",
            ThreeThrees => "THREE THREES MY PEE PEES!", LickYou => "LET ME LICK YOU!", FiveFives => "FIVE FIVES MY SWEET THIGHS!", WhyWePlay => "THIS IS WHY WE PLAY THE GAME!", TardoMode => "TARDO MODE!", TenTens => "TEN TENS IN MY REAR ENDS!", Gunknado => "GUNKNAAAAAAAAADO!!!!!",
        }
    }
    fn recording(self) -> &'static [u8] {
        match self {
            GetGunked => include_bytes!("../assets/voice/get_gunked.wav"), Yolo => include_bytes!("../assets/voice/yolo.wav"),
            Douglas => include_bytes!("../assets/voice/douglas.wav"), TrippyNicky => include_bytes!("../assets/voice/trippy_nicky.wav"),
            RedGold => include_bytes!("../assets/voice/red_gold.wav"), Doogle => include_bytes!("../assets/voice/doogle.wav"),
            MrPoopyButthole => include_bytes!("../assets/voice/mr_poopy_butthole.wav"), FeedMe => include_bytes!("../assets/voice/feed_me.wav"),
            Nasty => include_bytes!("../assets/voice/nasty.wav"), Disgusting => include_bytes!("../assets/voice/disgusting.wav"), YeeBoi => include_bytes!("../assets/voice/yee.wav"),
            TripularNicholas => include_bytes!("../assets/voice/tripular_nicholas.wav"),
            DougieDee => include_bytes!("../assets/voice/dougie_dee.wav"),
            Peener => include_bytes!("../assets/voice/peener.wav"),
            GnarGar => include_bytes!("../assets/voice/gnar_gar.wav"),
            SickoMode => include_bytes!("../assets/voice/sicko_mode.wav"),
            FunkyButtluvin => include_bytes!("../assets/voice/funky_buttluvin.wav"),
            LeapingLizards => include_bytes!("../assets/voice/leaping_lizards.wav"),
            HolyConnoli => include_bytes!("../assets/voice/holy_connoli.wav"),
            Frick => include_bytes!("../assets/voice/frick.wav"),
            TwoTwos => include_bytes!("../assets/voice/two_twos.wav"),
            RipIt => include_bytes!("../assets/voice/rip_it.wav"),
            DataCenters => include_bytes!("../assets/voice/data_centers.wav"),
            Ligma => include_bytes!("../assets/voice/ligma.wav"),
            BushLeague => include_bytes!("../assets/voice/bush_league.wav"),
            AfterSchool => include_bytes!("../assets/voice/after_school.wav"),
            ThreeThrees => include_bytes!("../assets/voice/three_threes.wav"),
            LickYou => include_bytes!("../assets/voice/lick_you.wav"),
            FiveFives => include_bytes!("../assets/voice/five_fives.wav"),
            WhyWePlay => include_bytes!("../assets/voice/why_we_play.wav"),
            TardoMode => include_bytes!("../assets/voice/tardo_mode.wav"),
            TenTens => include_bytes!("../assets/voice/ten_tens.wav"),
            Gunknado => include_bytes!("../assets/voice/gunknado.wav"),
        }
    }
    /// Who gets to interrupt whom, and how long to wait so the line lands after its sound effect.
    fn cue(self) -> (u8, f64) {
        match self {
            FeedMe => (5, 0.2), MrPoopyButthole => (4, 3.1), Douglas => (3, 0.9), GetGunked => (2, 1.6), RedGold => (2, 0.9), YeeBoi => (3, 1.0), Nasty => (2, 1.4),
            Yolo => (1, 0.25), Doogle => (1, 0.4), Disgusting => (1, 0.3), TrippyNicky => (1, 0.25),
            TripularNicholas => (1, 0.25), DougieDee => (1, 0.4), Peener => (1, 0.1), GnarGar => (1, 0.2), SickoMode => (2, 1.0), FunkyButtluvin => (1, 0.5), LeapingLizards => (1, 0.15), HolyConnoli => (1, 0.2), Frick => (1, 0.05),
            TwoTwos => (3, 1.0), RipIt => (1, 0.15), DataCenters => (1, 0.5), Ligma => (1, 0.05), BushLeague => (2, 1.6), AfterSchool => (2, 0.3),
            ThreeThrees => (3, 1.0), LickYou => (3, 0.7), FiveFives => (3, 1.0), WhyWePlay => (3, 0.9), TardoMode => (3, 1.0), TenTens => (3, 1.0), Gunknado => (6, 0.35),
        }
    }
}

const SR: f32 = 44_100.0;

/// Samples and rate of a 16-bit mono WAV file.
fn read_wav(b: &[u8]) -> (Vec<f32>, f32) {
    let u32_at = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize;
    let (mut i, mut rate) = (12, 22_050.0);
    while i + 8 <= b.len() {
        let n = u32_at(i + 4);
        if &b[i..i + 4] == b"fmt " { rate = u32_at(i + 12) as f32; }
        if &b[i..i + 4] == b"data" {
            let end = (i + 8 + n).min(b.len());
            return (b[i + 8..end].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect(), rate);
        }
        i += 8 + n + n % 2;
    }
    (vec![], rate)
}

/// Change pitch without changing speed, using two crossfading read heads.
fn shift(x: &[f32], ratio: f32) -> Vec<f32> {
    let win = 0.055 * SR;
    let get = |p: f32| { if p < 0.0 { return 0.0; } let i = p as usize; if i + 1 >= x.len() { 0.0 } else { x[i] + (x[i + 1] - x[i]) * p.fract() } };
    (0..x.len()).map(|i| {
        let t = (i as f32 * (1.0 - ratio) / win).rem_euclid(1.0);
        let head = |t: f32| get(i as f32 - t * win) * (std::f32::consts::PI * t).sin().powi(2);
        head(t) + head((t + 0.5).fract())
    }).collect()
}

/// Cut silence off both ends.
fn trim(raw: &[f32]) -> &[f32] {
    let loud = raw.iter().fold(0.0f32, |m, v| m.max(v.abs())) * 0.03;
    let a = raw.iter().position(|v| v.abs() > loud).unwrap_or(0).saturating_sub(200);
    let z = (raw.iter().rposition(|v| v.abs() > loud).unwrap_or(0) + 600).min(raw.len());
    &raw[a..z]
}

/// Hold the part of a word between fractions `a` and `b` for `secs`, without changing its pitch.
fn hold(x: &[f32], rate: f32, a: f32, b: f32, secs: f32) -> Vec<f32> {
    let (a, b) = ((x.len() as f32 * a) as usize, (x.len() as f32 * b) as usize);
    let hop = (rate * 0.020) as usize; let seek = (rate * 0.012) as usize;
    let grains = (secs * rate) as usize / hop;
    let mut out = x[..a + hop].to_vec();
    let mut next = a + hop; // where the previous grain would naturally continue
    for g in 0..grains {
        // Drift through the vowel, choosing the spot that best lines up with what was just played.
        let want = a + (b - a) * g / grains;
        let start = (want..want + seek).filter(|&s| s + 2 * hop < x.len()).max_by(|&p, &q| {
            let score = |s: usize| (0..hop).step_by(3).map(|i| x[s + i] * x.get(next + i).copied().unwrap_or(0.0)).sum::<f32>();
            score(p).total_cmp(&score(q))
        }).unwrap_or(want);
        for i in 0..hop {
            let k = i as f32 / hop as f32;
            let old = x.get(next + i).copied().unwrap_or(0.0);
            out.push(old * (1.0 - k) + x.get(start + i).copied().unwrap_or(0.0) * k);
        }
        next = start + hop;
    }
    out.extend_from_slice(&x[next.min(x.len())..]);
    out
}

/// Lean on the last two words: louder, and the final vowel drawn out. Words are told apart by the pauses between them.
fn punch(x: &[f32], rate: f32) -> Vec<f32> {
    let n = (rate * 0.01) as usize;
    let quiet: Vec<bool> = x.chunks(n).map(|c| c.iter().all(|v| v.abs() < 0.012)).collect();
    let (mut cuts, mut run) = (vec![], 0);
    for (i, &q) in quiet.iter().enumerate() { if q { run += 1; } else { if run >= 4 { cuts.push((i - 1) * n); } run = 0; } }
    let [.., sweet, thighs] = cuts[..] else { return x.to_vec() };
    let loud = |w: &[f32], g: f32| w.iter().map(|v| v * g).collect::<Vec<_>>();
    let mut out = x[..sweet].to_vec();
    out.extend(loud(&x[sweet..thighs], 1.35));
    out.extend(loud(&hold(&x[thighs..], rate, 0.30, 0.42, 0.22), 1.8));
    out
}

/// The undistorted recording of a line.
fn source(line: Line) -> (Vec<f32>, f32) {
    let (raw, rate) = read_wav(line.recording());
    if line == Gunknado { return (hold(trim(&raw), rate, 0.58, 0.63, 1.55), rate * 1.05); } // gunk-NAAAAAY-doh: held any earlier, it turns into gunk-NO-doh
    if line == FiveFives { return (punch(trim(&raw), rate), rate); }
    if line != YeeBoi { return (trim(&raw).to_vec(), rate); }
    let (boi, _) = read_wav(include_bytes!("../assets/voice/boi.wav"));
    let mut x = hold(trim(&raw), rate, 0.35, 0.65, 1.5);
    x.extend(vec![0.0; (rate * 0.05) as usize]);
    x.extend(hold(trim(&boi), rate, 0.50, 0.72, 1.7));
    (x, rate)
}

/// Turn a polite recording into the voice from the maw.
pub fn demon(line: Line) -> Vec<f32> {
    let (raw, rate) = source(line);
    // Slowing the recording lowers the pitch and makes the throat itself sound bigger.
    let step = rate / SR * 0.82;
    let n = (raw.len().saturating_sub(2) as f32 / step) as usize;
    let base: Vec<f32> = (0..n).map(|i| { let p = i as f32 * step; let k = p as usize; raw[k] + (raw[k + 1] - raw[k]) * p.fract() }).collect();
    let (low, twin) = (shift(&base, 0.5), shift(&base, 0.80));
    let mut noise = 0x2545_F491u32;
    let mut rnd = || { noise ^= noise << 13; noise ^= noise >> 17; noise ^= noise << 5; noise as i32 as f32 / 2_147_483_648.0 };
    let mut dull_base = 0.0f32;
    let (mut env, mut air, mut rattle, mut goal, mut hold) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let tail = (0.9 * SR) as usize;
    let mut dry = vec![0.0f32; n + tail];
    for i in 0..n {
        env += (base[i].abs() - env) * 0.004;
        hold -= 1.0;
        if hold <= 0.0 { hold = SR / (55.0 + 25.0 * rnd()); goal = rnd().abs(); } // irregular vocal fry
        rattle += (goal - rattle) * 0.012;
        let w = rnd(); air += (w - air) * 0.25;
        let growl = 0.65 + 0.70 * rattle;
        let late = if i > 700 { twin[i - 700] } else { 0.0 };
        dull_base += (base[i] - dull_base) * 0.22;
        let crisp = base[i] - dull_base; // consonants, so the words survive the growl
        let v = (base[i] * 1.0 + low[i] * 0.40 + late * 0.12) * growl + crisp * 1.2 + (w - air) * env * 0.12;
        dry[i] = (v * 2.0).tanh();
    }
    // A stone room somewhere unpleasant.
    let mut wet = vec![0.0f32; dry.len()];
    for (d, g) in [(1557, 0.78), (1867, 0.76), (2377, 0.74), (2903, 0.72)] {
        let (mut buf, mut dull) = (vec![0.0f32; d], 0.0f32);
        for i in 0..dry.len() { let o = buf[i % d]; dull += (o - dull) * 0.45; buf[i % d] = dry[i] + dull * g; wet[i] += o * 0.25; }
    }
    let mut out: Vec<f32> = dry.iter().zip(&wet).map(|(d, w)| d + 0.12 * w).collect();
    let len = out.len();
    for i in 0..200 { out[i] *= i as f32 / 200.0; }
    let fade = tail / 2;
    for i in 0..fade { out[len - 1 - i] *= i as f32 / fade as f32; }
    let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(1e-6);
    out.iter_mut().for_each(|v| *v *= 0.95 / peak);
    out
}

pub struct Voice {
    pub on: bool,
    sounds: Vec<Option<(Sound, f64)>>,
    pending: Option<(Line, f64)>,
    /// Line being spoken, when it started and when it ends.
    speaking: Option<(Line, f64, f64)>,
    last: [f64; LINES.len()],
    /// Minor lines stay quiet until this time, so he does not babble.
    rest: f64,
}

impl Voice {
    pub async fn new() -> Voice {
        // Each line is independent, so mangle them on separate threads.
        let made: Vec<Vec<f32>> = std::thread::scope(|s| {
            let jobs: Vec<_> = LINES.iter().map(|&l| s.spawn(move || demon(l))).collect();
            jobs.into_iter().map(|j| j.join().unwrap_or_default()).collect()
        });
        let mut sounds = vec![];
        for x in &made { sounds.push(load_sound_from_bytes(&wav_bytes(x)).await.ok().map(|s| (s, x.len() as f64 / SR as f64))); }
        Voice { on: true, sounds, pending: None, speaking: None, last: [-99.0; LINES.len()], rest: 0.0 }
    }

    /// Ask for a line. Only one plays at a time, and frequent ones are rationed.
    pub fn request(&mut self, line: Line, now: f64) {
        let (rank, delay) = line.cue();
        if self.pending.is_some_and(|(l, _)| l.cue().0 >= rank) { return; }
        if self.speaking.is_some_and(|(l, _, end)| now + delay < end - 0.6 && l.cue().0 >= rank) { return; }
        if rank == 1 && (now < self.rest || now - self.last[line as usize] < 12.0) { return; }
        self.pending = Some((line, now + delay));
    }

    pub fn update(&mut self, now: f64, muted: bool) {
        if self.speaking.is_some_and(|(_, _, end)| now > end) { self.speaking = None; }
        let Some((line, at)) = self.pending else { return };
        if now < at { return; }
        self.pending = None;
        self.last[line as usize] = now;
        if muted || !self.on { return; }
        self.hush();
        if let Some((s, len)) = &self.sounds[line as usize] {
            play_sound(s, PlaySoundParams { looped: false, volume: 1.0 });
            self.speaking = Some((line, now, now + len));
            self.rest = now + len + 3.0;
        }
    }

    pub fn hush(&mut self) {
        if let Some((l, ..)) = self.speaking.take() { if let Some((s, _)) = &self.sounds[l as usize] { stop_sound(s); } }
    }

    /// The line on its lips and how far through it is, 0 to 1.
    pub fn speaking(&self, now: f64) -> Option<(Line, f32)> { self.speaking.map(|(l, a, b)| (l, ((now - a) / (b - a)).clamp(0.0, 1.0) as f32)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_line_is_deep_loud_and_clean() {
        for (i, l) in LINES.into_iter().enumerate() {
            assert_eq!(i, l as usize);
            let x = demon(l); let secs = x.len() as f32 / SR;
            assert!((1.0..6.5).contains(&secs), "{l:?} lasts {secs}");
            assert!(x.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
            assert!(x[0].abs() < 0.01 && x[x.len() - 1].abs() < 0.01, "{l:?} clicks");
            let half = &x[..x.len() / 2]; let rms = (half.iter().map(|v| v * v).sum::<f32>() / half.len() as f32).sqrt();
            println!("{l:?}: {secs:.2} s, loudness {rms:.2}");
            assert!(rms > 0.12, "{l:?} too quiet: {rms}");
        }
    }
    #[test]
    fn yee_boi_is_held() {
        let (x, rate) = source(YeeBoi); let secs = x.len() as f32 / rate;
        println!("yee boi source {secs:.2} s");
        assert!(secs > 3.5);
        // No dropouts: every 50 ms of the held "yee" carries sound.
        let n = (rate * 0.05) as usize; let quiet = x[(rate * 0.3) as usize..(rate * 1.6) as usize].chunks_exact(n).filter(|c| c.iter().map(|v| v * v).sum::<f32>() / (n as f32) < 1e-4).count();
        assert_eq!(quiet, 0);
    }
    #[test]
    fn important_lines_win() {
        let mut v = Voice { on: true, sounds: (0..LINES.len()).map(|_| None).collect(), pending: None, speaking: None, last: [-99.0; LINES.len()], rest: 0.0 };
        v.request(TrippyNicky, 0.0); v.request(Doogle, 0.0); assert_eq!(v.pending.unwrap().0, TrippyNicky);
        v.request(Douglas, 0.1); assert_eq!(v.pending.unwrap().0, Douglas);
        v.update(2.0, true); assert!(v.pending.is_none());
        v.request(TrippyNicky, 3.0); v.update(4.0, true); v.request(TrippyNicky, 6.0); assert!(v.pending.is_none(), "rationed");
        v.rest = 21.0; v.request(TrippyNicky, 20.0); assert!(v.pending.is_none(), "resting");
        v.request(GetGunked, 20.0); assert!(v.pending.is_some(), "big moments ignore the rest");
    }
}
