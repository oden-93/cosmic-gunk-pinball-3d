//! Sound for the table. Every effect and the music loop are synthesized in
//! code at startup; there are no asset files.
//!
//! `synth_variant` and `synth_music` are pure (deterministic, no audio device needed),
//! so they can be unit tested. `Audio` wraps the results for playback.

use macroquad::audio::{
    PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume, stop_sound,
};
use std::f32::consts::TAU;

const RATE: u32 = 44_100;
const SR: f32 = RATE as f32;
/// Playback volume of the music loop, on top of its already quiet mix.
const MUSIC_VOLUME: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Snd {
    FlipUp,
    FlipDown,
    Bumper,
    Sling,
    Target,
    Drop,
    Rollover,
    Spinner,
    SinkIn,
    Kickout,
    Launch,
    Ramp,
    Wall,
    Drain,
    Nudge,
    Tilt,
    MissionSelect,
    MissionStart,
    MissionDone,
    RankUp,
    ExtraBall,
    BonusTick,
    GameOver,
    Reflex,
    Pop,
    Storm,
}

/// Every sound, in declaration order, so `ALL[s as usize] == s`.
const ALL: [Snd; 26] = [
    Snd::FlipUp,
    Snd::FlipDown,
    Snd::Bumper,
    Snd::Sling,
    Snd::Target,
    Snd::Drop,
    Snd::Rollover,
    Snd::Spinner,
    Snd::SinkIn,
    Snd::Kickout,
    Snd::Launch,
    Snd::Ramp,
    Snd::Wall,
    Snd::Drain,
    Snd::Nudge,
    Snd::Tilt,
    Snd::MissionSelect,
    Snd::MissionStart,
    Snd::MissionDone,
    Snd::RankUp,
    Snd::ExtraBall,
    Snd::BonusTick,
    Snd::GameOver,
    Snd::Reflex,
    Snd::Pop,
    Snd::Storm,
];

// ---------------------------------------------------------------- playback

pub struct Audio {
    pub muted: bool,
    pub music_on: bool,
    /// Variations of each effect, indexed by `Snd as usize`.
    sounds: Vec<Vec<Sound>>,
    turn: std::cell::Cell<usize>,
    music: Option<Sound>,
}

impl Audio {
    pub async fn new() -> Audio {
        let mut sounds = Vec::with_capacity(ALL.len());
        for s in ALL {
            let mut set = vec![];
            for v in 0..variants(s) {
                set.extend(load_sound_from_bytes(&wav_bytes(&synth_variant(s, v))).await.ok());
            }
            sounds.push(set);
        }
        let music = load_sound_from_bytes(&wav_bytes(&synth_music())).await.ok();
        Audio {
            muted: false,
            music_on: false,
            sounds,
            turn: Default::default(),
            music,
        }
    }

    /// Play an effect at `vol` 0..1. Does nothing while muted.
    pub fn play(&self, s: Snd, vol: f32) {
        // Written so that a NaN volume is rejected too.
        if self.muted || !(vol > 0.0) {
            return;
        }
        let set = &self.sounds[s as usize];
        // Step by an irregular amount so the variations do not settle into a pattern.
        let t = self.turn.get().wrapping_mul(5).wrapping_add(3 + s as usize) % 8191;
        self.turn.set(t);
        if let Some(sound) = set.get((t >> 3) % set.len().max(1)) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: vol.min(1.0),
                },
            );
        }
    }

    /// Start (from the top) or stop the looping music.
    pub fn set_music(&mut self, on: bool) {
        if on == self.music_on {
            return;
        }
        self.music_on = on;
        if let Some(music) = &self.music {
            if on {
                play_sound(
                    music,
                    PlaySoundParams {
                        looped: true,
                        volume: self.music_volume(),
                    },
                );
            } else {
                stop_sound(music);
            }
        }
    }

    /// Mute or unmute everything. Music keeps its place while muted.
    pub fn set_muted(&mut self, m: bool) {
        self.muted = m;
        if let Some(music) = &self.music {
            set_sound_volume(music, self.music_volume());
        }
        if m {
            for sound in self.sounds.iter().flatten() {
                stop_sound(sound);
            }
        }
    }

    fn music_volume(&self) -> f32 {
        if self.muted { 0.0 } else { MUSIC_VOLUME }
    }
}

/// Write every effect and the music as WAV files.
pub fn export(dir: &std::path::Path) {
    let _ = std::fs::create_dir_all(dir);
    for s in ALL {
        for v in 0..variants(s) {
            let _ = std::fs::write(dir.join(format!("{s:?}-{v}.wav")), wav_bytes(&synth_variant(s, v)));
        }
    }
    for l in crate::voice::LINES {
        let _ = std::fs::write(dir.join(format!("Voice-{l:?}.wav")), wav_bytes(&crate::voice::demon(l)));
    }
    let _ = std::fs::write(dir.join("Music.wav"), wav_bytes(&synth_music()));
}

/// Wrap samples as a 16-bit mono WAV file.
pub fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes()); // bytes per second
    out.extend_from_slice(&2u16.to_le_bytes()); // bytes per frame
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

// ---------------------------------------------------------- building blocks

/// Frequency of a MIDI note number (69 = A4 = 440 Hz).
fn hz(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}

/// One cycle of a waveform, read with a phase in 0..1.
struct Wave(Vec<f32>);

impl Wave {
    const SIZE: usize = 2048;

    /// Sum of sine harmonics given as (multiple, amplitude), peak 1.
    fn new(harmonics: &[(f32, f32)]) -> Wave {
        let mut t: Vec<f32> = (0..Self::SIZE)
            .map(|i| {
                let x = i as f32 / Self::SIZE as f32 * TAU;
                harmonics.iter().map(|&(n, a)| a * (x * n).sin()).sum()
            })
            .collect();
        let peak = t.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        t.iter_mut().for_each(|s| *s /= peak);
        t.push(t[0]); // guard point for interpolation
        Wave(t)
    }

    #[inline]
    fn at(&self, phase: f32) -> f32 {
        let x = phase * Self::SIZE as f32;
        let i = (x as usize).min(Self::SIZE - 1);
        let f = x - i as f32;
        self.0[i] + (self.0[i + 1] - self.0[i]) * f
    }
}

/// The few timbres everything is built from.
struct Waves {
    sine: Wave,
    /// Hollow, square-like.
    reed: Wave,
    /// Bright, saw-like.
    brass: Wave,
}

impl Waves {
    fn new() -> Waves {
        Waves {
            sine: Wave::new(&[(1.0, 1.0)]),
            reed: Wave::new(&[(1.0, 1.0), (3.0, 0.3), (5.0, 0.13), (7.0, 0.05)]),
            brass: Wave::new(&[
                (1.0, 1.0),
                (2.0, 0.5),
                (3.0, 0.33),
                (4.0, 0.2),
                (5.0, 0.12),
                (6.0, 0.07),
            ]),
        }
    }
}

/// Small deterministic noise source.
struct Rng(u32);

impl Rng {
    /// Uniform in -1..1.
    #[inline]
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 / 2_147_483_648.0
    }
}

/// A tone that glides exponentially from `f0` to `f1` while decaying.
#[derive(Clone, Copy)]
struct Tone {
    at: f32,
    dur: f32,
    f0: f32,
    f1: f32,
    amp: f32,
    /// Time constant of the exponential decay, in seconds.
    decay: f32,
    attack: f32,
    /// Vibrato (rate in Hz, depth as a fraction of the frequency).
    vibrato: (f32, f32),
}

impl Tone {
    fn new(at: f32, dur: f32, f0: f32, f1: f32, amp: f32, decay: f32) -> Tone {
        Tone {
            at,
            dur,
            f0,
            f1,
            amp,
            decay,
            attack: 0.001,
            vibrato: (0.0, 0.0),
        }
    }

    fn vibrato(mut self, rate: f32, depth: f32) -> Tone {
        self.vibrato = (rate, depth);
        self
    }

    fn attack(mut self, seconds: f32) -> Tone {
        self.attack = seconds;
        self
    }
}

/// Resonant band-pass filter whose frequency may move every sample.
#[derive(Clone, Copy, Default)]
struct Reso(f32, f32);

impl Reso {
    #[inline]
    fn run(&mut self, x: f32, f: f32, q: f32) -> f32 {
        let g = (std::f32::consts::PI * f.clamp(20.0, 16_000.0) / SR).tan();
        let a = 1.0 / (1.0 + g * (g + 1.0 / q));
        let v3 = x - self.1;
        let v1 = a * self.0 + g * a * v3;
        let v2 = self.1 + g * v1;
        self.0 = 2.0 * v1 - self.0;
        self.1 = 2.0 * v2 - self.1;
        v1 / q
    }
}

// Mouth shapes: the resonances that make a buzz sound like a throat.
const AH: [f32; 3] = [750.0, 1150.0, 2500.0];
const UH: [f32; 3] = [560.0, 980.0, 2350.0];
const OO: [f32; 3] = [310.0, 780.0, 2200.0];
const EH: [f32; 3] = [530.0, 1750.0, 2500.0];
const BUTT: [f32; 3] = [240.0, 520.0, 1250.0];

/// A flapping, slobbery voice: burps, gags and farts depending on the settings.
#[derive(Clone, Copy)]
struct Throat {
    at: f32,
    dur: f32,
    f0: f32,
    f1: f32,
    amp: f32,
    from: [f32; 3],
    to: [f32; 3],
    /// 0 = clean voice, 1 = barely holding together.
    rough: f32,
    /// How much spit.
    wet: f32,
}

/// Mixing buffer. Writes past the end wrap to the start, which is what makes
/// the music loop seamless: note tails and echoes carry over the loop point.
/// Effects are laid out so nothing audible reaches the end.
struct Buf {
    s: Vec<f32>,
    rng: Rng,
}

impl Buf {
    fn new(samples: usize) -> Buf {
        Buf {
            s: vec![0.0; samples],
            rng: Rng(0x9E37_79B9),
        }
    }

    fn secs(seconds: f32) -> Buf {
        Buf::new((seconds * SR) as usize)
    }

    /// Mix in `n` samples from `voice`, shaped by attack, decay and release.
    #[inline]
    fn add(
        &mut self,
        (at, dur, amp, decay, attack): (f32, f32, f32, f32, f32),
        mut voice: impl FnMut(&mut Rng) -> f32,
    ) {
        let len = self.s.len();
        let n = ((dur * SR) as usize).min(len);
        let mut pos = (at * SR) as usize % len;
        let up = 1.0 / (attack * SR).max(1.0);
        let down = 1.0 / (0.006 * SR).min(n as f32 * 0.5);
        let fall = (-1.0 / (decay * SR)).exp();
        let mut env = amp;
        for i in 0..n {
            let edge = (i as f32 * up).min((n - i) as f32 * down).min(1.0);
            self.s[pos] += voice(&mut self.rng) * env * edge;
            env *= fall;
            pos += 1;
            if pos == len {
                pos = 0;
            }
        }
    }

    fn tone(&mut self, wave: &Wave, t: Tone) {
        let mut step = t.f0 / SR;
        let glide = ((t.f1 / t.f0).ln() / (t.dur * SR)).exp();
        let (rate, depth) = t.vibrato;
        let mut phase = 0.0f32;
        let mut lfo = 0.0f32;
        self.add((t.at, t.dur, t.amp, t.decay, t.attack), |_| {
            let v = wave.at(phase);
            let mut inc = step;
            if depth > 0.0 {
                inc *= 1.0 + depth * (lfo * TAU).sin();
                lfo = (lfo + rate / SR).fract();
            }
            phase = (phase + inc).fract();
            step *= glide;
            v
        });
    }

    /// Decaying noise kept roughly between `low` and `high` Hz.
    fn noise(&mut self, at: f32, dur: f32, amp: f32, decay: f32, low: f32, high: f32) {
        let a_hi = 1.0 - (-TAU * high / SR).exp();
        let a_lo = 1.0 - (-TAU * low / SR).exp();
        let (mut hi, mut lo) = (0.0f32, 0.0f32);
        self.add((at, dur, amp, decay, 0.0006), |rng| {
            hi += a_hi * (rng.next() - hi);
            lo += a_lo * (hi - lo);
            hi - lo
        });
    }

    fn throat(&mut self, t: Throat) {
        let n = t.dur * SR;
        let mut reso = [Reso::default(); 3];
        let (mut i, mut phase, mut speed, mut power, mut weak) = (0.0f32, 1.0f32, 1.0f32, 1.0f32, false);
        self.add((t.at, t.dur, t.amp, 100.0, 0.012), |rng| {
            let k = i / n;
            i += 1.0;
            if phase >= 1.0 {
                // Every flap differs in length and strength, and every other one is weaker.
                phase -= 1.0;
                weak = !weak;
                speed = 1.0 + t.rough * 0.45 * rng.next();
                power = (1.0 - t.rough * 0.8 * rng.next().abs()) * if weak { 1.0 - 0.45 * t.rough } else { 1.0 };
            }
            // Swells in pitch a little before sinking.
            let f = (t.f0 + (t.f1 - t.f0) * k) * (1.0 + 0.18 * (k * 3.1).sin());
            phase += f * speed / SR;
            let flap = (1.0 - phase).max(0.0).powi(5) - 0.166;
            let x = power * (flap + t.wet * 0.5 * rng.next() * (1.0 - phase).max(0.0).powi(2));
            let mut out = 0.25 * x;
            for (j, (r, gain)) in reso.iter_mut().zip([1.0, 0.7, 0.35]).enumerate() {
                out += gain * r.run(x, t.from[j] + (t.to[j] - t.from[j]) * k, 5.0) * 2.5;
            }
            out * (6.0 * (1.0 - k)).min(1.0)
        });
    }

    fn burp(&mut self, at: f32, dur: f32, pitch: f32, amp: f32) {
        self.throat(Throat { at, dur, f0: pitch, f1: pitch * 0.72, amp, from: AH, to: OO, rough: 0.55, wet: 0.5 });
    }

    fn fart(&mut self, at: f32, dur: f32, f0: f32, f1: f32, amp: f32) {
        self.throat(Throat { at, dur, f0, f1, amp, from: BUTT, to: [310.0, 640.0, 1500.0], rough: 0.95, wet: 1.1 });
    }

    /// Slimy crackling noise around a frequency that slides from `f0` to `f1`.
    fn squish(&mut self, at: f32, dur: f32, amp: f32, f0: f32, f1: f32, decay: f32) {
        let n = dur * SR;
        let (mut a, mut b) = (Reso::default(), Reso::default());
        let (mut i, mut hold, mut target, mut gate) = (0.0f32, 0.0f32, 1.0f32, 1.0f32);
        self.add((at, dur, amp, decay, 0.002), |rng| {
            let k = i / n;
            i += 1.0;
            hold -= 1.0;
            if hold <= 0.0 {
                hold = SR * (0.004 + 0.010 * rng.next().abs());
                target = rng.next().abs().powi(2) * 1.6 + 0.08;
            }
            gate += (target - gate) * 0.02;
            let f = f0 * (f1 / f0).powf(k) * (0.75 + 0.5 * gate);
            let x = rng.next() * gate;
            a.run(x, f, 5.0) * 3.0 + b.run(x, f * 2.3, 4.0) * 1.2
        });
    }

    /// One air bubble: a tiny tone that chirps upward as it bursts.
    fn bubble(&mut self, at: f32, f: f32, amp: f32) {
        let d = (22.0 / f).clamp(0.018, 0.09);
        self.tone(&Wave::new(&[(1.0, 1.0)]), Tone::new(at, d, f, f * 2.3, amp, d * 0.45).attack(0.002));
    }

    /// A scatter of bubbles between two pitches.
    fn gurgle(&mut self, at: f32, dur: f32, count: usize, low: f32, high: f32, amp: f32) {
        let sine = Wave::new(&[(1.0, 1.0)]);
        for i in 0..count {
            let t = at + dur * (i as f32 + 0.8 * self.rng.next().abs()) / count as f32;
            let f = low * (high / low).powf(self.rng.next().abs());
            let d = (22.0 / f).clamp(0.018, 0.09);
            let a = amp * (0.4 + 0.6 * self.rng.next().abs());
            self.tone(&sine, Tone::new(t, d, f, f * 2.3, a, d * 0.45).attack(0.002));
        }
    }

    /// Something soft hitting something hard.
    fn splat(&mut self, at: f32, amp: f32) {
        self.noise(at, 0.05, amp, 0.010, 150.0, 2600.0);
        self.squish(at + 0.004, 0.13, amp * 1.1, 1500.0, 380.0, 0.045);
        self.gurgle(at + 0.02, 0.08, 3, 350.0, 1100.0, amp * 0.35);
    }

    /// Notes given as (start, length, MIDI note), belched.
    fn choir(&mut self, notes: &[(f32, f32, f32)], amp: f32, rough: f32) {
        for &(at, dur, note) in notes {
            let f = hz(note);
            // Cancel most of the pitch swell so the tune stays recognisable.
            self.throat(Throat { at, dur, f0: f * 0.93, f1: f * 0.93, amp, from: AH, to: UH, rough, wet: 0.35 });
        }
    }

    /// Notes given as (start, length, MIDI note), each ringing slightly.
    fn phrase(&mut self, wave: &Wave, notes: &[(f32, f32, f32)], amp: f32) {
        for &(at, dur, note) in notes {
            let f = hz(note);
            self.tone(wave, Tone::new(at, dur, f, f, amp, dur * 0.7).attack(0.004));
        }
    }

    /// Fade the edges and set the level. `level` is the loudest 50 ms RMS, so
    /// short and long sounds come out comparably loud; the peak is limited.
    fn finish(mut self, level: f32) -> Vec<f32> {
        let len = self.s.len();
        let fade_in = 24.min(len / 4);
        let fade_out = 350.min(len / 4);
        for i in 0..fade_in {
            self.s[i] *= i as f32 / fade_in as f32;
        }
        for i in 0..fade_out {
            self.s[len - 1 - i] *= i as f32 / fade_out as f32;
        }

        let half = (0.025 * SR) as usize;
        let energy: Vec<f32> = self
            .s
            .chunks(half)
            .map(|c| c.iter().map(|s| s * s).sum())
            .collect();
        let loudest = (0..energy.len())
            .map(|i| energy[i] + energy.get(i + 1).unwrap_or(&0.0))
            .fold(0.0f32, f32::max);
        let rms = (loudest / (2 * half) as f32).sqrt();
        let peak = self.s.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        let gain = (level / rms.max(1e-6)).min(0.9 / peak.max(1e-6));
        self.s.iter_mut().for_each(|s| *s *= gain);
        self.s
    }
}

// ----------------------------------------------------------------- effects

/// How many variations of a sound to prepare: more for the ones heard constantly.
pub fn variants(s: Snd) -> usize {
    match s {
        Snd::Bumper | Snd::Pop | Snd::Sling => 5,
        Snd::Target | Snd::Wall | Snd::Rollover | Snd::Drop | Snd::Spinner | Snd::BonusTick => 3,
        Snd::FlipUp | Snd::FlipDown | Snd::SinkIn | Snd::Kickout | Snd::Drain | Snd::MissionSelect | Snd::Nudge => 3,
        _ => 1,
    }
}

/// Synthesize variation `v` of an effect: different slobber, slightly different pitch.
pub fn synth_variant(s: Snd, v: usize) -> Vec<f32> {
    let raw = gunk(s, 0x9E37_79B9 ^ (v as u32).wrapping_mul(0x5851_F42D));
    let rate = [1.0, 1.13, 0.90, 1.24, 0.95][v % 5];
    if v == 0 {
        return raw;
    }
    (0..(raw.len() as f32 / rate) as usize)
        .map(|i| {
            let x = i as f32 * rate;
            let k = x as usize;
            let (a, b) = (raw[k.min(raw.len() - 1)], raw[(k + 1).min(raw.len() - 1)]);
            a + (b - a) * (x - k as f32)
        })
        .collect()
}

/// Every effect, in all its horrible glory. Samples are within -1..1.
fn gunk(s: Snd, seed: u32) -> Vec<f32> {
    let w = Waves::new();
    let start = |seconds: f32| {
        let mut b = Buf::secs(seconds);
        b.rng = Rng(seed);
        b
    };
    match s {
        // Bone clunk with a wet slap. The clunk stays crisp so flips feel instant.
        Snd::FlipUp => {
            let mut b = start(0.12);
            b.noise(0.0, 0.012, 0.9, 0.003, 700.0, 5000.0);
            b.tone(&w.sine, Tone::new(0.0, 0.09, 200.0, 85.0, 1.0, 0.020));
            b.squish(0.008, 0.10, 0.9, 900.0, 1900.0, 0.030);
            b.finish(0.20)
        }
        Snd::FlipDown => {
            let mut b = start(0.10);
            b.tone(&w.sine, Tone::new(0.0, 0.07, 150.0, 75.0, 0.9, 0.015));
            b.squish(0.0, 0.09, 0.8, 1300.0, 500.0, 0.025);
            b.finish(0.12)
        }
        // Eyeball bumper: thump, squish, and the jelly inside wobbling back.
        Snd::Bumper => {
            let mut b = start(0.175);
            b.noise(0.0, 0.015, 0.8, 0.004, 300.0, 5000.0);
            b.tone(&w.sine, Tone::new(0.0, 0.12, 330.0, 62.0, 1.2, 0.040));
            b.squish(0.004, 0.15, 1.3, 2400.0, 480.0, 0.055);
            b.tone(&w.reed, Tone::new(0.02, 0.14, 190.0, 420.0, 0.30, 0.050).vibrato(34.0, 0.30));
            b.finish(0.25)
        }
        // Pustule bumper: a cork-like pop, then the contents.
        Snd::Pop => {
            let mut b = start(0.175);
            b.tone(&w.sine, Tone::new(0.0, 0.05, 280.0, 1250.0, 1.3, 0.020));
            b.noise(0.022, 0.02, 1.0, 0.005, 500.0, 7000.0);
            b.squish(0.028, 0.14, 1.4, 3200.0, 900.0, 0.050);
            b.gurgle(0.04, 0.09, 4, 500.0, 1500.0, 0.5);
            b.finish(0.24)
        }
        Snd::Sling => {
            let mut b = start(0.17);
            b.splat(0.0, 1.0);
            b.tone(&w.sine, Tone::new(0.0, 0.09, 260.0, 90.0, 0.8, 0.025));
            b.finish(0.23)
        }
        // Poked flab, with a blip so scoring still reads.
        Snd::Target => {
            let mut b = start(0.175);
            b.squish(0.0, 0.10, 1.0, 700.0, 2100.0, 0.035);
            b.bubble(0.0, 480.0, 0.9);
            b.bubble(0.06, 860.0, 1.0);
            b.finish(0.19)
        }
        // A rotten tooth snapping off.
        Snd::Drop => {
            let mut b = start(0.175);
            for (t, a) in [(0.0, 1.0), (0.013, 0.7), (0.031, 0.85), (0.052, 0.4)] {
                b.noise(t, 0.012, a, 0.003, 900.0, 8000.0);
            }
            b.tone(&w.reed, Tone::new(0.0, 0.05, 640.0, 210.0, 0.6, 0.012));
            b.squish(0.05, 0.12, 0.9, 1400.0, 420.0, 0.045);
            b.finish(0.20)
        }
        Snd::Rollover => {
            let mut b = start(0.14);
            b.bubble(0.0, 520.0, 1.0);
            b.bubble(0.05, 780.0, 0.9);
            b.finish(0.16)
        }
        Snd::Spinner => {
            let mut b = start(0.04);
            b.noise(0.0, 0.006, 0.6, 0.002, 1200.0, 8000.0);
            b.bubble(0.002, 1150.0, 0.9);
            b.finish(0.07)
        }
        // Swallowed: glug, glug, and a stomach settling.
        Snd::SinkIn => {
            let mut b = start(0.80);
            for (t, f, a) in [(0.0, 210.0, 1.0), (0.17, 165.0, 1.0), (0.33, 125.0, 0.9)] {
                b.tone(&w.sine, Tone::new(t, 0.13, f * 2.2, f, a, 0.05).attack(0.01));
                b.squish(t, 0.12, 0.7, 380.0, 950.0, 0.045);
            }
            b.gurgle(0.45, 0.28, 9, 180.0, 700.0, 0.6);
            b.finish(0.19)
        }
        // Thrown back up.
        Snd::Kickout => {
            let mut b = start(0.62);
            b.throat(Throat { at: 0.0, dur: 0.30, f0: 88.0, f1: 170.0, amp: 1.0, from: OO, to: EH, rough: 0.7, wet: 1.0 });
            b.squish(0.20, 0.28, 1.4, 700.0, 2300.0, 0.14);
            b.splat(0.33, 1.2);
            b.gurgle(0.40, 0.16, 5, 300.0, 1100.0, 0.5);
            b.finish(0.22)
        }
        // Hawked and spat: a phlegmy snort, then the plunger's thwack.
        Snd::Launch => {
            let mut b = start(0.52);
            b.noise(0.0, 0.03, 1.0, 0.007, 300.0, 5000.0);
            b.tone(&w.sine, Tone::new(0.0, 0.12, 230.0, 65.0, 1.2, 0.035));
            b.fart(0.02, 0.42, 72.0, 170.0, 0.9);
            b.squish(0.03, 0.40, 0.6, 600.0, 2600.0, 0.20);
            b.finish(0.22)
        }
        // One long slurp up the gullet.
        Snd::Ramp => {
            let mut b = start(0.80);
            b.squish(0.0, 0.62, 1.2, 380.0, 3000.0, 0.8);
            b.throat(Throat { at: 0.05, dur: 0.50, f0: 60.0, f1: 130.0, amp: 0.45, from: OO, to: EH, rough: 0.9, wet: 1.4 });
            b.bubble(0.64, 420.0, 1.2);
            b.splat(0.66, 0.6);
            b.finish(0.19)
        }
        // Very soft: this one fires constantly.
        Snd::Wall => {
            let mut b = start(0.05);
            b.noise(0.0, 0.008, 0.45, 0.002, 300.0, 2500.0);
            b.tone(&w.sine, Tone::new(0.0, 0.035, 300.0, 180.0, 1.0, 0.007));
            b.squish(0.002, 0.04, 0.5, 1100.0, 600.0, 0.010);
            b.finish(0.045)
        }
        // The maw eats the ball: slurp, gulp, satisfied belch.
        Snd::Drain => {
            let mut b = start(1.75);
            b.squish(0.0, 0.36, 1.1, 2400.0, 420.0, 0.30);
            b.tone(&w.sine, Tone::new(0.38, 0.16, 420.0, 95.0, 1.2, 0.07).attack(0.01));
            b.squish(0.38, 0.12, 0.7, 380.0, 900.0, 0.05);
            b.burp(0.68, 0.95, 84.0, 1.5);
            b.gurgle(1.35, 0.30, 5, 200.0, 600.0, 0.35);
            b.finish(0.22)
        }
        // Shoving a big wet gut.
        Snd::Nudge => {
            let mut b = start(0.178);
            b.tone(&w.sine, Tone::new(0.0, 0.17, 115.0, 48.0, 1.3, 0.050));
            b.noise(0.0, 0.05, 0.7, 0.012, 80.0, 800.0);
            b.squish(0.02, 0.15, 0.8, 300.0, 750.0, 0.060);
            b.finish(0.21)
        }
        // The big one.
        Snd::Tilt => {
            let mut b = start(1.75);
            b.fart(0.0, 0.95, 118.0, 62.0, 1.2);
            b.fart(0.98, 0.16, 100.0, 125.0, 0.9);
            b.fart(1.19, 0.44, 80.0, 38.0, 1.1);
            b.squish(1.30, 0.38, 0.5, 700.0, 300.0, 0.20);
            b.finish(0.24)
        }
        Snd::MissionSelect => {
            let mut b = start(0.42);
            b.throat(Throat { at: 0.0, dur: 0.15, f0: 92.0, f1: 105.0, amp: 1.0, from: UH, to: AH, rough: 0.45, wet: 0.5 });
            b.throat(Throat { at: 0.15, dur: 0.24, f0: 138.0, f1: 120.0, amp: 1.1, from: AH, to: EH, rough: 0.45, wet: 0.5 });
            b.finish(0.18)
        }
        // A growl that opens into three belched notes.
        Snd::MissionStart => {
            let mut b = start(1.15);
            b.throat(Throat { at: 0.0, dur: 0.45, f0: 48.0, f1: 74.0, amp: 1.0, from: OO, to: AH, rough: 0.7, wet: 0.7 });
            b.choir(&[(0.45, 0.13, 45.0), (0.58, 0.13, 50.0), (0.71, 0.40, 57.0)], 1.2, 0.22);
            b.phrase(&w.brass, &[(0.45, 0.12, 57.0), (0.58, 0.12, 62.0), (0.71, 0.38, 69.0)], 0.22);
            b.splat(0.71, 0.9);
            b.finish(0.20)
        }
        // Fanfares, performed by something with too many stomachs.
        Snd::MissionDone => {
            let mut b = start(1.70);
            let tune = [(0.00, 0.14, 48.0), (0.15, 0.09, 48.0), (0.25, 0.15, 53.0), (0.41, 0.15, 57.0), (0.57, 0.17, 55.0), (0.75, 0.70, 60.0)];
            b.choir(&tune, 1.2, 0.20);
            b.phrase(&w.brass, &tune.map(|(t, d, n)| (t, d, n + 12.0)), 0.25);
            b.choir(&[(0.75, 0.70, 53.0), (0.75, 0.70, 57.0)], 0.6, 0.25);
            b.splat(0.75, 1.1);
            b.gurgle(1.2, 0.4, 7, 300.0, 1400.0, 0.5);
            b.finish(0.21)
        }
        Snd::RankUp => {
            let mut b = start(2.35);
            for (at, dur, root) in [(0.0, 0.28, 44.0), (0.30, 0.28, 46.0), (0.60, 1.00, 48.0)] {
                b.choir(&[(at, dur, root), (at, dur, root + 7.0), (at, dur, root + 12.0), (at, dur, root + 16.0)], 0.6, 0.18);
                b.phrase(&w.brass, &[(at, dur, root + 12.0), (at, dur, root + 19.0), (at, dur, root + 24.0)], 0.16);
                b.splat(at, 1.0);
            }
            b.gurgle(0.7, 0.8, 18, 500.0, 2400.0, 0.4);
            b.burp(1.62, 0.66, 70.0, 1.3);
            b.finish(0.22)
        }
        // A wet tornado: a rumble that climbs, gusts swinging past, and gobs slapping into everything.
        Snd::Storm => {
            let mut b = start(4.3);
            b.noise(0.0, 4.0, 0.55, 1.9, 35.0, 170.0);
            for i in 0..11 {
                let at = 0.15 + i as f32 * 0.31; let swell = (at / 1.2).min(1.0) * (1.0 - (at - 2.6).max(0.0) / 1.4);
                b.squish(at, 0.55, 0.85 * swell, 260.0 + 60.0 * i as f32, 900.0 - 40.0 * (i % 4) as f32, 0.30);
                b.noise(at, 0.50, 0.40 * swell, 0.22, 180.0, 1100.0);
            }
            for i in 0..13 { let k = i as f32; b.splat(0.95 + 0.19 * k + 0.07 * (k * 2.4).sin(), 0.8); }
            b.gurgle(1.0, 2.4, 34, 300.0, 1900.0, 0.35);
            b.burp(3.45, 0.60, 58.0, 1.1);
            b.finish(0.22)
        }
        // Bubbles boiling upward, then a cheerful little burp.
        Snd::ExtraBall => {
            let mut b = start(1.25);
            for i in 0..12 {
                let step = [0.0, 4.0, 7.0][i % 3] + 12.0 * (i / 3) as f32;
                b.bubble(i as f32 * 0.062, hz(60.0 + step), 1.0);
            }
            b.throat(Throat { at: 0.80, dur: 0.38, f0: 105.0, f1: 150.0, amp: 1.2, from: OO, to: AH, rough: 0.4, wet: 0.4 });
            b.finish(0.20)
        }
        Snd::BonusTick => {
            let mut b = start(0.07);
            b.bubble(0.0, 620.0, 1.0);
            b.finish(0.13)
        }
        // A dying groan, then the whole mess gets flushed.
        Snd::GameOver => {
            let mut b = start(3.6);
            b.throat(Throat { at: 0.0, dur: 1.15, f0: 112.0, f1: 50.0, amp: 1.3, from: AH, to: OO, rough: 0.5, wet: 0.6 });
            b.squish(1.10, 1.70, 1.2, 1500.0, 420.0, 1.1);
            b.noise(1.10, 1.60, 0.35, 0.8, 250.0, 2200.0);
            b.gurgle(1.7, 1.3, 26, 130.0, 600.0, 0.8);
            for (t, f) in [(2.95, 170.0), (3.15, 130.0), (3.34, 100.0)] {
                b.tone(&w.sine, Tone::new(t, 0.15, f, f * 2.4, 1.0, 0.06).attack(0.01));
            }
            b.finish(0.20)
        }
        // Warning gag: "urk-urk".
        Snd::Reflex => {
            let mut b = start(0.44);
            for t in [0.0, 0.21] {
                b.throat(Throat { at: t, dur: 0.16, f0: 150.0, f1: 205.0, amp: 1.0, from: EH, to: UH, rough: 0.6, wet: 0.8 });
            }
            b.finish(0.17)
        }
    }
}

// ------------------------------------------------------------------- music

/// Samples per sixteenth note: about 132 beats per minute.
const STEP: usize = 5012;
const BARS: usize = 16;

/// One chord per bar: bass note and the four notes the arpeggio cycles over.
const CHORDS: [(f32, [f32; 4]); BARS] = [
    (40.0, [64.0, 67.0, 71.0, 74.0]), // Em7
    (40.0, [64.0, 67.0, 71.0, 78.0]), // Em9
    (36.0, [64.0, 67.0, 71.0, 72.0]), // Cmaj7
    (38.0, [62.0, 66.0, 69.0, 76.0]), // Dadd9
    (40.0, [64.0, 67.0, 71.0, 74.0]), // Em7
    (43.0, [62.0, 67.0, 71.0, 74.0]), // G
    (45.0, [64.0, 67.0, 69.0, 72.0]), // Am7
    (47.0, [64.0, 66.0, 69.0, 71.0]), // B7sus4
    (36.0, [64.0, 67.0, 72.0, 74.0]), // Cadd9
    (38.0, [62.0, 66.0, 69.0, 74.0]), // D
    (47.0, [62.0, 66.0, 69.0, 71.0]), // Bm7
    (40.0, [64.0, 67.0, 71.0, 74.0]), // Em7
    (36.0, [64.0, 67.0, 71.0, 72.0]), // Cmaj7
    (38.0, [62.0, 66.0, 69.0, 74.0]), // D
    (45.0, [64.0, 67.0, 71.0, 72.0]), // Am9
    (47.0, [63.0, 66.0, 69.0, 71.0]), // B7, leading back to Em
];

/// Lead melody as (step, length in steps, MIDI note).
const LEAD: [(usize, usize, f32); 40] = [
    (0, 6, 76.0),
    (6, 3, 79.0),
    (10, 6, 78.0),
    (16, 4, 74.0),
    (20, 10, 71.0),
    (32, 6, 72.0),
    (38, 3, 76.0),
    (42, 6, 79.0),
    (48, 4, 78.0),
    (52, 4, 76.0),
    (56, 8, 74.0),
    (64, 6, 76.0),
    (70, 3, 79.0),
    (74, 6, 83.0),
    (80, 4, 81.0),
    (84, 4, 79.0),
    (88, 8, 74.0),
    (96, 6, 76.0),
    (102, 3, 72.0),
    (106, 6, 69.0),
    (112, 14, 71.0),
    // Second half: higher and more open.
    (128, 8, 79.0),
    (136, 4, 76.0),
    (140, 4, 79.0),
    (144, 8, 81.0),
    (152, 8, 78.0),
    (160, 4, 74.0),
    (164, 4, 78.0),
    (168, 8, 81.0),
    (176, 14, 79.0),
    (192, 4, 79.0),
    (196, 4, 76.0),
    (200, 8, 83.0),
    (208, 6, 81.0),
    (214, 3, 78.0),
    (218, 6, 74.0),
    (224, 6, 72.0),
    (230, 10, 76.0),
    (240, 8, 75.0),
    (248, 7, 71.0),
];

/// The background loop: 16 bars, about 29 seconds, seamless when repeated.
pub fn synth_music() -> Vec<f32> {
    /// Echo time: a dotted eighth.
    const DELAY: usize = STEP * 3;

    let w = Waves::new();
    let len = STEP * 16 * BARS;
    let step = STEP as f32 / SR;
    let time = |s: usize| s as f32 * step;

    // Arpeggio and lead go through an echo that wraps around the loop.
    let mut wet = Buf::new(len);
    for (bar, (_, chord)) in CHORDS.iter().enumerate() {
        const ORDER: [usize; 8] = [0, 2, 1, 3, 2, 1, 3, 2];
        for s in 0..16 {
            let octave = if s % 8 >= 6 { 12.0 } else { 0.0 };
            let f = hz(chord[ORDER[s % 8]] + octave);
            let amp = if s % 4 == 0 { 0.13 } else { 0.09 };
            wet.tone(
                &w.reed,
                Tone::new(time(bar * 16 + s), step * 1.3, f, f, amp, 0.07).attack(0.003),
            );
        }
    }
    for (s, n, note) in LEAD {
        let f = hz(note);
        let dur = n as f32 * step;
        wet.tone(
            &w.brass,
            Tone::new(time(s), dur, f, f, 0.17, dur.max(0.3))
                .vibrato(5.5, 0.005)
                .attack(0.012),
        );
    }

    let mut b = Buf::new(len);
    let dry = &wet.s;
    for (i, out) in b.s.iter_mut().enumerate() {
        let back = |d: usize| dry[if i >= d { i - d } else { i + len - d }];
        *out = dry[i] + 0.34 * back(DELAY) + 0.13 * back(2 * DELAY);
    }

    for (bar, (root, _)) in CHORDS.iter().enumerate() {
        let start = bar * 16;
        // Bass: (step, length in steps, semitones above the root).
        for (s, n, up) in [
            (0, 3.0, 0.0),
            (3, 2.5, 0.0),
            (6, 1.8, 12.0),
            (8, 1.8, 0.0),
            (10, 1.8, 0.0),
            (12, 1.8, 7.0),
            (14, 1.8, 12.0),
        ] {
            let f = hz(root + up);
            b.tone(
                &w.brass,
                Tone::new(time(start + s), n * step, f, f, 0.30, 0.22).attack(0.004),
            );
        }
        for s in [0, 4, 8, 12] {
            b.tone(
                &w.sine,
                Tone::new(time(start + s), 0.16, 150.0, 48.0, 0.42, 0.06).attack(0.002),
            );
        }
        for s in [4, 12] {
            b.noise(time(start + s), 0.13, 0.20, 0.04, 900.0, 7000.0);
            b.squish(time(start + s), 0.13, 0.40, 1500.0, 400.0, 0.05);
        }
        for s in (2..16).step_by(4) {
            b.noise(time(start + s), 0.05, 0.13, 0.015, 6000.0, 14000.0);
        }
        // Swamp noises: bubbles on the off-beats and a belch closing every other bar.
        b.gurgle(time(start + 5), step * 3.0, 3, 300.0, 1200.0, 0.13);
        b.gurgle(time(start + 11), step * 4.0, 3, 300.0, 1200.0, 0.13);
        if bar % 2 == 1 {
            b.choir(&[(time(start + 14), step * 1.9, *root)], 0.42, 0.45);
        }
        // Pick-up fill at the end of every fourth bar.
        if bar % 4 == 3 {
            for (s, amp) in [(13, 0.10), (14, 0.15), (15, 0.20)] {
                b.noise(time(start + s), 0.09, amp, 0.03, 900.0, 7000.0);
            }
        }
    }

    // No edge fades here: they would put a dip at the loop point.
    let peak = b.s.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let gain = 0.55 / peak;
    b.s.iter_mut().for_each(|s| *s *= gain);
    b.s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(s: &[f32]) -> f32 {
        s.iter().fold(0.0, |m, x| m.max(x.abs()))
    }

    #[test]
    fn all_is_indexed_by_discriminant() {
        for (i, s) in ALL.iter().enumerate() {
            assert_eq!(i, *s as usize);
        }
        assert_eq!(ALL.len(), Snd::Storm as usize + 1);
    }

    #[test]
    fn effects_are_well_formed() {
        for (s, v) in ALL.into_iter().flat_map(|s| (0..variants(s)).map(move |v| (s, synth_variant(s, v)))) {
            assert!(!v.is_empty(), "{s:?} is empty");
            assert!(v.iter().all(|x| x.is_finite()), "{s:?} is not finite");
            let p = peak(&v);
            assert!((0.15..=1.0).contains(&p), "{s:?} peak {p}");
            assert!(v[0].abs() < 0.01, "{s:?} starts with a click");
            assert!(v[v.len() - 1].abs() < 0.01, "{s:?} ends with a click");
        }
    }

    #[test]
    fn mechanical_effects_are_short() {
        use Snd::*;
        for s in [
            FlipUp, FlipDown, Bumper, Sling, Target, Drop, Rollover, Spinner, Wall, Nudge, Pop,
        ] {
            for v in 0..variants(s) {
                assert!(synth_variant(s, v).len() < RATE as usize / 5, "{s:?} is too long");
            }
        }
    }

    /// The throat must actually flap: burps and farts need strong low-rate pulsing, not a steady hiss or tone.
    #[test]
    fn voices_pulse_and_variations_differ() {
        for (name, f) in [("burp", 80.0), ("fart", 90.0)] {
            let mut b = Buf::secs(0.6);
            if name == "burp" { b.burp(0.0, 0.6, f, 1.0) } else { b.fart(0.0, 0.6, f, f, 1.0) }
            let env: Vec<f32> = b.s[4000..22000].chunks(88).map(|c| c.iter().map(|x| x * x).sum::<f32>().sqrt()).collect();
            let mean = env.iter().sum::<f32>() / env.len() as f32;
            let swing = (env.iter().map(|e| (e - mean).powi(2)).sum::<f32>() / env.len() as f32).sqrt() / mean;
            println!("{name}: pulsing depth {swing:.2}");
            assert!(swing > 0.35, "{name} does not flap: {swing}");
        }
        for s in ALL { for v in 1..variants(s) { assert_ne!(synth_variant(s, 0), synth_variant(s, v), "{s:?}"); } }
    }

    #[test]
    fn music_loops_cleanly() {
        let m = synth_music();
        let secs = m.len() as f32 / SR;
        assert!((20.0..=30.0).contains(&secs), "{secs} s");
        assert!(m.iter().all(|x| x.is_finite()));
        assert!((0.15..=1.0).contains(&peak(&m)));

        // The step across the loop point, and the change in slope there, must
        // be no larger than what ordinary playback does close by.
        let n = m.len();
        let around: Vec<f32> = m[n - 400..].iter().chain(&m[..400]).copied().collect();
        let jump = (m[0] - m[n - 1]).abs();
        let bend = (m[1] - 2.0 * m[0] + m[n - 1]).abs();
        assert!(jump < 0.03, "jump {jump}");
        assert!(bend < 0.03, "bend {bend}");
        // And the music must not dip to silence there.
        let rms = (around.iter().map(|x| x * x).sum::<f32>() / around.len() as f32).sqrt();
        assert!(rms > 0.005, "silent gap at the loop point: {rms}");
    }

    #[test]
    fn wav_header_matches_data() {
        let w = wav_bytes(&[0.0, 1.0, -1.0]);
        assert_eq!(w.len(), 44 + 6);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(
            u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize,
            w.len() - 8
        );
        assert_eq!(&w[36..40], b"data");
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()), 6);
        assert_eq!(i16::from_le_bytes(w[46..48].try_into().unwrap()), 32767);
    }
}
