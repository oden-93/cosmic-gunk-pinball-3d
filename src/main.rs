#![cfg_attr(not(test), windows_subsystem = "windows")]
mod audio;
mod paint;
mod render;
mod sim;
mod table;
mod voice;

use macroquad::prelude::*;
use sim::*;
use table::v2;

fn conf() -> macroquad::conf::Conf {
    let ic = |n| paint::icon(n);
    macroquad::conf::Conf {
        miniquad_conf: miniquad::conf::Conf {
            window_title: concat!("Cosmic Gunk Pinball 3D  v", env!("CARGO_PKG_VERSION")).into(),
            window_width: 1120, window_height: 820, high_dpi: true, sample_count: 4, window_resizable: true,
            icon: Some(miniquad::conf::Icon { small: ic(16).try_into().unwrap(), medium: ic(32).try_into().unwrap(), big: ic(64).try_into().unwrap() }),
            ..Default::default()
        },
        draw_call_vertex_capacity: render::MAX_V,
        draw_call_index_capacity: render::MAX_I,
        ..Default::default()
    }
}

/// Notices when the window loses focus.
struct Away(bool);
impl miniquad::EventHandler for Away {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn window_minimized_event(&mut self) { self.0 = true; }
}

fn score_path() -> std::path::PathBuf {
    std::env::var_os("APPDATA").map(std::path::PathBuf::from).unwrap_or_else(|| ".".into()).join("CosmicGunkPinball3D").join("scores.txt")
}
/// Read a saved file, falling back to the folder used before the game was renamed.
fn read_saved(p: std::path::PathBuf) -> Option<String> {
    std::fs::read_to_string(&p).ok().or_else(|| std::fs::read_to_string(p.parent()?.with_file_name("CosmicCadetPinball").join(p.file_name()?)).ok())
}
fn load_scores() -> Vec<(String, u64)> {
    let mut v: Vec<(String, u64)> = read_saved(score_path()).unwrap_or_default().lines()
        .filter_map(|l| { let (n, s) = l.split_once('\t')?; Some((n.to_string(), s.trim().parse().ok()?)) }).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.truncate(5);
    v
}
fn speed_path() -> std::path::PathBuf { score_path().with_file_name("speed.txt") }
/// Ball speed setting in percent of normal.
fn load_speed() -> i32 { read_saved(speed_path()).and_then(|s| s.trim().parse().ok()).unwrap_or(100).clamp(60, 150) }
fn save_speed(v: i32) {
    let p = speed_path();
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    let _ = std::fs::write(p, v.to_string());
}
/// Whether a gunknado may spin the table. Some people get queasy.
fn load_spin() -> bool { read_saved(speed_path().with_file_name("spin.txt")).is_none_or(|s| s.trim() != "off") }
fn save_spin(on: bool) {
    let p = speed_path().with_file_name("spin.txt");
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    let _ = std::fs::write(p, if on { "on" } else { "off" });
}
fn save_scores(v: &[(String, u64)]) {
    let p = score_path();
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    let _ = std::fs::write(p, v.iter().map(|(n, s)| format!("{n}\t{s}\n")).collect::<String>());
}

#[macroquad::main(conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--icon") { let _ = std::fs::write(&args[i + 1], paint::ico_file()); return; }
    // Developer aid: --shot out.png <seconds> plays that long on autopilot, saves a picture and exits.
    // Developer aid: --wavs <folder> writes every sound out for listening.
    if let Some(i) = args.iter().position(|a| a == "--wavs") { audio::export(std::path::Path::new(&args[i + 1])); return; }
    let shot = args.iter().position(|a| a == "--shot").map(|i| (args[i + 1].clone(), args.get(i + 2).and_then(|s| s.parse::<f64>().ok()).unwrap_or(5.0)));

    clear_background(BLACK);
    draw_text("Loading...", 40.0, 60.0, 32.0, WHITE);
    next_frame().await;

    let mut sim = Sim::new((macroquad::miniquad::date::now() * 1000.0) as u64);
    let mut gfx = render::Renderer::new(&sim);
    let mut snd = audio::Audio::new().await;
    let mut maw = voice::Voice::new().await;
    let mut scores = load_scores();
    let mut speed = load_speed();
    let (mut paused, mut full, mut acc) = (false, false, 0.0f64);
    let mut entry: Vec<usize> = vec![]; // players still to type a name
    let mut name = String::new();
    let mut last_name = String::from("Player");
    let mut handled_over = false;
    // The suggested name is replaced by the first key typed; flipper keys mashed at the end are ignored briefly.
    let (mut fresh, mut entry_at) = (true, 0.0f64);
    if let Some((_, t)) = &shot {
        snd.set_muted(true); sim = Sim::new(12345);
        if *t > 0.0 { sim.start_game(1); }
        while sim.time < *t { let i = sim.autopilot(); sim.step(&i); }
        // --shot out.png <seconds> tongue: also drop the ball in the drain and stop mid-bite.
        if args.last().is_some_and(|a| a == "tongue") {
            sim.ball = Ball::Free; sim.pos = v2(9.9, 3.0); sim.vel = v2(0.0, -8.0); sim.phase = Phase::Play;
            let mut n = 0; while n < 700 { sim.step(&Input::default()); if matches!(sim.ball, Ball::Tongue { .. }) { n += 1; } }
        }
        sim.fx.clear();
    }
    // Developer aid: --say "text" shows a message in the box, to check that it fits.
    if let Some(t) = args.iter().position(|a| a == "--say").and_then(|i| args.get(i + 1)) { sim.say_now(t.clone()); }
    // Developer aid: --over skips to the end of an autopilot game, to try the high score prompt.
    if args.iter().any(|a| a == "--over") {
        sim.start_game(1);
        while sim.phase != Phase::Over { let i = sim.autopilot(); sim.step(&i); }
        sim.fx.clear();
    }
    // Developer aid: --perf [full] [seconds] times a real autopilot game (nearly silent), optionally full screen, then exits.
    let perf = args.iter().any(|a| a == "--perf");
    if perf { sim = Sim::new(77); sim.start_game(1); if args.iter().any(|a| a == "full") { full = true; set_fullscreen(true); } }
    let perf_for = args.iter().filter_map(|a| a.parse::<f64>().ok()).next().unwrap_or(9.0);
    let (mut times, mut work) = (vec![], vec![]);
    let began = get_time();
    gfx.warm_up();
    // A gunknado in progress, and how long ago the last one ended (play eases back in after it). --storm <secs> shows one for a picture.
    let mut storm: Option<f64> = args.iter().position(|a| a == "--storm").and_then(|i| args.get(i + 1)?.parse().ok());
    let mut since = 9.0; let mut spin = load_spin();
    let mut frames = 0;
    let watcher = macroquad::input::utils::register_input_subscriber(); let mut restart_at = -9.0; let mut bested = false; let mut windowed = (screen_width(), screen_height());
    loop {
        frames += 1;
        let dt = (get_frame_time() as f64).min(0.05);
        if perf {
            let t = get_time() - began;
            if t > 2.0 { times.push(get_frame_time() * 1000.0); }
            if t > perf_for {
                for (n, v) in [("frame", &mut times), ("our share", &mut work)] {
                    v.sort_by(f32::total_cmp);
                    println!("{n}: {} frames, typical {:.1} ms, slowest 5% {:.1} ms, slowest 1% {:.1} ms, worst {:.1} ms", v.len(), v[v.len() / 2], v[v.len() * 95 / 100], v[v.len() * 99 / 100], v[v.len() - 1]);
                }
                println!("size {}x{}", screen_width() * screen_dpi_scale(), screen_height() * screen_dpi_scale());
                return;
            }
        }
        let started = get_time();
        let typing = !entry.is_empty();
        let mut inp = Input::default();
        if typing {
            let pressed = !get_keys_pressed().is_empty();
            while let Some(c) = get_char_pressed() {
                // Only a new key press counts: a flipper key still held from play auto-repeats and would fill the name.
                let game_key = "zZxX/. ".contains(c) && get_time() - entry_at < 0.8;
                if !pressed || game_key || !(c.is_alphanumeric() || " -_'.!".contains(c)) { continue; }
                if fresh { name.clear(); fresh = false; }
                if name.chars().count() < 14 { name.push(c); }
            }
            if is_key_pressed(KeyCode::Backspace) { name.pop(); fresh = false; }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                let i = entry.remove(0);
                let n = if name.trim().is_empty() { "Player".to_string() } else { name.trim().to_string() };
                last_name = n.clone();
                scores.push((n, sim.players[i].score));
                scores.sort_by(|a, b| b.1.cmp(&a.1)); scores.truncate(5); save_scores(&scores);
                name = last_name.clone(); fresh = true;
            }
        } else {
            while get_char_pressed().is_some() {}
            let idle = matches!(sim.phase, Phase::Attract | Phase::Over);
            let mut start = 0;
            if is_key_pressed(KeyCode::F2) {
                // Easy to hit by accident, so a game in progress asks for a second press.
                if idle || get_time() - restart_at < 2.5 { start = 1; } else { restart_at = get_time(); sim.say_now("Press F2 again to start over"); }
            }
            if idle {
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) { start = 1; }
                for (n, k) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4].into_iter().enumerate() { if is_key_pressed(k) { start = n + 1; } }
            }
            if start > 0 { sim.start_game(start); paused = false; handled_over = false; restart_at = -9.0; bested = false; storm = None; since = 9.0; }
            if is_key_pressed(KeyCode::F3) || is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) { paused = !paused && sim.phase != Phase::Attract; }
            let up = is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd);
            let down = is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract);
            if up || down {
                speed = (speed + if up { 10 } else { -10 }).clamp(60, 150);
                save_speed(speed); sim.say_now(format!("Ball speed: {speed}%"));
            }
            if is_key_pressed(KeyCode::M) { let on = !snd.music_on; snd.set_music(on); }
            if is_key_pressed(KeyCode::S) { let m = !snd.muted; snd.set_muted(m); if m { maw.hush(); } }
            if is_key_pressed(KeyCode::V) { maw.on = !maw.on; if !maw.on { maw.hush(); } }
            if is_key_pressed(KeyCode::G) { spin = !spin; save_spin(spin); sim.say_now(if spin { "Gunknado spin on" } else { "Gunknado spin off" }); }
            // Impatient players can cut a gunknado short.
            if is_key_pressed(KeyCode::Enter) && let Some(t) = &mut storm { *t = t.max(3.7); }
            inp.flip = [[KeyCode::Z, KeyCode::Left, KeyCode::LeftShift].iter().any(|&k| is_key_down(k)), [KeyCode::Slash, KeyCode::Right, KeyCode::RightShift].iter().any(|&k| is_key_down(k))];
            inp.plunge = is_key_down(KeyCode::Space) || is_key_down(KeyCode::Down);
            if is_key_pressed(KeyCode::X) { inp.nudge = Some(v2(1.0, 0.25)); }
            if is_key_pressed(KeyCode::Period) { inp.nudge = Some(v2(-1.0, 0.25)); }
            if is_key_pressed(KeyCode::Up) { inp.nudge = Some(v2(0.0, 1.0)); }
        }
        if is_key_pressed(KeyCode::F4) || is_key_pressed(KeyCode::F11) {
            full = !full;
            if full { windowed = (screen_width(), screen_height()); }
            set_fullscreen(full);
            if !full { request_new_screen_size(windowed.0, windowed.1); } // back to the size it had
        }

        let mut away = Away(false); macroquad::input::utils::repeat_all_miniquad_input(&mut away, watcher);
        if away.0 && !perf && matches!(sim.phase, Phase::Play | Phase::BonusCount { .. }) { paused = true; }
        if !paused && shot.is_none() {
            if let Some(t) = &mut storm {
                *t += dt;
                if (0.8..3.0).contains(t) && frames % 4 == 0 { gfx.fx(v2(rand::gen_range(2.0, 16.0), rand::gen_range(8.0, 32.0)), [0.36, 0.80, 0.08], 3); }
                if *t >= render::STORM as f64 { storm = None; since = 0.0; }
            } else {
                // Play stands still during a gunknado, then picks up from slow motion so the ball is easy to find again.
                since += dt;
                acc += dt * PACE * speed as f64 / 100.0 * (0.25 + 0.75 * (since / 1.1).min(1.0));
            }
            while acc >= DT {
                acc -= DT;
                if sim.phase == Phase::Attract || perf { let i = sim.autopilot(); sim.step(&i); } else { sim.step(&inp); }
                inp.nudge = None;
                if sim.fx.iter().any(|f| matches!(f, Fx::Storm)) { storm = Some(0.0); acc = 0.0; }
            }
        }
        if sim.phase == Phase::Play && !bested && sim.players.len() == 1 && scores.first().is_some_and(|b| sim.p().score > b.1) {
            bested = true; sim.say("NEW BEST SCORE!"); maw.request(voice::Line::YeeBoi, get_time()); snd.play(audio::Snd::RankUp, 0.9);
        }
        let quiet = sim.phase == Phase::Attract;
        for f in std::mem::take(&mut sim.fx) {
            match f { Fx::Snd(s, v) => if !quiet { snd.play(s, if perf { v * 0.01 } else { v }) }, Fx::Say(l) => if !quiet { maw.request(l, get_time()) }, Fx::Spark(p, c, n) => gfx.fx(p, c, n), Fx::Storm => {} }
        }
        maw.update(get_time(), snd.muted);
        if sim.phase == Phase::Over && !handled_over {
            handled_over = true;
            let low = if scores.len() < 5 { 0 } else { scores[4].1 };
            entry = (0..sim.players.len()).filter(|&i| sim.players[i].score > low).collect();
            name = last_name.clone(); fresh = true; entry_at = get_time();
        }

        // Layout: keep a fixed shape and centre it in the window.
        clear_background(BLACK);
        let (sw, sh) = (screen_width(), screen_height());
        let h = sh.min(sw / 1.36); let w = h * 1.36; let (mut ox, mut oy) = ((sw - w) / 2.0, (sh - h) / 2.0);
        gfx.storm = storm.map(|t| (t as f32, spin));
        if let Some((t, _)) = gfx.storm { let a = render::storm_shake(t) * h * if spin { 0.010 } else { 0.004 }; ox += (t * 53.0).sin() * a; oy += (t * 67.0).cos() * a; }
        let tw = w * 0.635;
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.045, 0.015, 0.055, 1.0));
        for i in 0..130 { let f = |k: f32| ((i as f32 + 1.0) * k).sin().mul_add(43758.5, 0.0).fract().abs(); draw_circle(f(12.98) * sw, f(78.23) * sh, (0.08 + 0.16 * f(3.7)) * h / 100.0, Color::new(0.85, 0.95, 1.0, 0.3 + 0.6 * f(9.1))); }
        gfx.drips(0.0, 0.0, ox + tw, h / 100.0, 13.0, get_time(), 70);
        gfx.table(&sim, (ox, oy, tw, h), dt as f32);
        gfx.panel(&sim, (ox + tw, oy, w - tw, h), &scores, snd.music_on, snd.muted, maw.on, spin);
        if let Some((t, _)) = gfx.storm { gfx.splatter(t, sw, sh); }
        let u = h / 100.0; let cx = ox + tw / 2.0;
        if let Some((l, t)) = maw.speaking(get_time()).filter(|q| q.0 != voice::Line::Gunknado) { let n = if l == voice::Line::YeeBoi { (3 + (t * 28.0) as usize).min(l.text().len()) } else { l.text().len() }; gfx.shout(&l.text()[..n], cx - 1.5 * u, oy + 94.0 * u, u, t); }
        if let Some((t, _)) = gfx.storm && t > 0.35 && t < 3.8 { gfx.shout(voice::Line::Gunknado.text(), cx, oy + 52.0 * u, u * 1.12, (t - 0.35) / 3.45); }
        let banner = |title: &str, line: &str, c: Color| {
            draw_rectangle(cx - 34.0 * u, oy + 38.0 * u, 68.0 * u, 19.0 * u, Color::new(0.05, 0.02, 0.06, 0.92));
            draw_rectangle_lines(cx - 34.0 * u, oy + 38.0 * u, 68.0 * u, 19.0 * u, 0.9 * u, Color::new(0.40, 0.86, 0.08, 1.0));
            gfx.drips(cx - 33.6 * u, oy + 56.6 * u, 67.2 * u, u, 4.5, get_time(), 40);
            gfx.center(title, cx, oy + 46.5 * u, 6.0 * u, c); gfx.center(line, cx, oy + 53.0 * u, 3.0 * u, WHITE);
        };
        let gold = Color::new(1.0, 0.85, 0.35, 1.0);
        if !entry.is_empty() {
            let who = if sim.players.len() > 1 { format!("Player {}: ", entry[0] + 1) } else { String::new() };
            let cur = if (get_time() * 2.0) as i64 % 2 == 0 { "_" } else { " " };
            banner("NEW HIGH SCORE", "", gold);
            gfx.center(&format!("{who}Type your name, then press ENTER"), cx, oy + 50.2 * u, 2.6 * u, WHITE);
            let nx = cx - gfx.width(&name, 3.8 * u) / 2.0;
            gfx.text(&name, nx, oy + 55.0 * u, 3.8 * u, Color::new(0.55, 0.88, 1.0, if fresh { 0.5 } else { 1.0 }));
            gfx.text(cur, nx + gfx.width(&name, 3.8 * u), oy + 55.0 * u, 3.8 * u, WHITE);
        } else if paused { banner("PAUSED", "Press F3 to continue", WHITE); }
        else if sim.phase == Phase::Over { 
            let p = sim.p(); let line = if sim.players.len() > 1 { "Press ENTER to play again".to_string() } else { format!("{}  Press ENTER to play again", commas(p.score)) };
            banner("GAME OVER", &line, gold); }
        else if sim.phase == Phase::Attract { banner("COSMIC GUNK", "Press ENTER to play", gold); }

        if let (Some((path, _)), 3) = (&shot, frames) {
            unsafe { get_internal_gl().flush(); }
            get_screen_data().export_png(path);
            return;
        }
        work.push(((get_time() - started) * 1000.0) as f32);
        if !perf { work.clear(); }
        next_frame().await;
    }
}
