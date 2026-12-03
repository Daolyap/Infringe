//! The window: fixed 60 Hz simulation, the pixel buffer scaled up nearest,
//! mouse aim, a following camera with shake.

use crate::render::{draw_people, draw_player, draw_tracers, draw_vehicles, render, View};
use crate::sim::game::Game;
use crate::sim::player::{Event, Input};
use crate::sim::world::DT;
use macroquad::prelude::*;

pub const VW: usize = 640;
pub const VH: usize = 360;

pub fn conf() -> Conf {
    Conf {
        window_title: "Infringe".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        ..Default::default()
    }
}

struct Play {
    g: Game,
    cam: (f32, f32),
    shake: f32,
    seed: u64,
}

impl Play {
    fn new(seed: u64) -> Play {
        let g = Game::new(seed, 3200, 900);
        let cam = (g.player.x - VW as f32 / 2.0, g.player.y - VH as f32 * 0.6);
        Play { g, cam, shake: 0.0, seed }
    }
}

pub async fn run() {
    let mut g = Play::new(1);
    let mut buf = vec![0u8; VW * VH * 4];
    let tex = Texture2D::from_rgba8(VW as u16, VH as u16, &buf);
    tex.set_filter(FilterMode::Nearest);
    let mut acc = 0.0f32;
    let mut slow = false;
    let mut time = 0.0f32;
    let mut sim_ms = 0.0f32;
    loop {
        let frame = get_frame_time().min(0.1);
        // Hitstop freezes the world for a few frames; Z is slow motion.
        if g.g.hitstop > 0.0 {
            g.g.hitstop -= frame;
        } else {
            acc += frame * if slow { 0.3 } else { 1.0 };
        }
        time += frame;
        let scale = (screen_width() / VW as f32).min(screen_height() / VH as f32);
        let (offx, offy) = ((screen_width() - VW as f32 * scale) * 0.5, (screen_height() - VH as f32 * scale) * 0.5);
        let (mx, my) = mouse_position();
        let mwx = g.cam.0 + (mx - offx) / scale;
        let mwy = g.cam.1 + (my - offy) / scale;
        let (cx, cy) = g.g.player.chest();
        let key = |k: &[KeyCode]| k.iter().any(|c| is_key_down(*c));
        let inp = Input {
            move_x: (key(&[KeyCode::D, KeyCode::Right]) as i32 - key(&[KeyCode::A, KeyCode::Left]) as i32) as f32,
            move_y: (key(&[KeyCode::S, KeyCode::Down]) as i32 - key(&[KeyCode::W, KeyCode::Up]) as i32) as f32,
            jump: key(&[KeyCode::Space, KeyCode::W]),
            down: key(&[KeyCode::S, KeyCode::LeftControl]),
            punch: is_mouse_button_down(MouseButton::Left),
            boost: key(&[KeyCode::LeftShift]),
            aim: (mwx - cx, mwy - cy),
            grab: is_mouse_button_down(MouseButton::Right),
            use_: key(&[KeyCode::E]),
            dodge: key(&[KeyCode::V, KeyCode::LeftAlt]),
        };
        if is_key_pressed(KeyCode::Z) {
            slow = !slow;
        }
        // Dev keys.
        if is_key_pressed(KeyCode::R) {
            g = Play::new(g.seed + 1);
        }
        if is_key_pressed(KeyCode::F) {
            g.g.world.ignite(mwx as i32, mwy as i32, 5);
        }
        if is_key_pressed(KeyCode::G) {
            g.g.world.damage(mwx, mwy, 40.0, 900.0, (0.0, -200.0));
            g.shake = 6.0;
        }
        if is_key_pressed(KeyCode::B) {
            g.g.world.blood_spray(mwx, mwy, 0.0, -120.0, 200, 160.0);
        }
        let t0 = std::time::Instant::now();
        let mut n = 0;
        while acc >= DT && n < 4 {
            g.g.step(&inp);
            for e in &g.g.player.events {
                g.shake = g.shake.max(match e {
                    Event::Punch { energy, broke, .. } => if *broke > 0 { (energy / 400.0).min(5.0) } else { 0.5 },
                    Event::Ram { broke, .. } => (*broke as f32 / 60.0).min(4.0),
                    Event::Slam { speed, .. } => (speed / 150.0).min(9.0),
                    Event::Hurt(a) => (a / 6.0).min(4.0),
                    Event::Leap(k) => 1.0 + k,
                    _ => 0.0,
                });
            }
            acc -= DT;
            n += 1;
        }
        if n == 4 {
            acc = 0.0;
        }
        sim_ms = sim_ms * 0.9 + t0.elapsed().as_secs_f32() * 1000.0 / n.max(1) as f32 * 0.1;
        // Camera: ahead of you a little, smoothed.
        let tx = g.g.player.x - VW as f32 * 0.5 + g.g.player.vx * 0.15;
        let ty = g.g.player.y - VH as f32 * 0.62 + g.g.player.vy * 0.08;
        g.cam.0 += (tx - g.cam.0) * (1.0 - (-frame * 6.0).exp());
        g.cam.1 += (ty - g.cam.1) * (1.0 - (-frame * 6.0).exp());
        g.cam.0 = g.cam.0.clamp(0.0, (g.g.world.w - VW) as f32);
        g.cam.1 = g.cam.1.clamp(0.0, (g.g.world.h - VH) as f32);
        g.shake *= (-frame * 9.0).exp();
        let sh = (rand::gen_range(-1.0, 1.0) * g.shake, rand::gen_range(-1.0, 1.0) * g.shake);
        let view = View { x: g.cam.0 + sh.0, y: g.cam.1 + sh.1, w: VW, h: VH };
        render(&g.g.world, &view, g.g.street.ground, &mut buf);
        draw_people(&g.g.people, &view, &mut buf);
        draw_vehicles(&g.g.vehicles, &view, &mut buf, time);
        draw_player(&g.g.player, &view, &mut buf, time);
        draw_tracers(&g.g.tracers, &view, &mut buf);
        tex.update_from_bytes(VW as u32, VH as u32, &buf);
        clear_background(BLACK);
        draw_texture_ex(&tex, offx, offy, WHITE, DrawTextureParams { dest_size: Some(vec2(VW as f32 * scale, VH as f32 * scale)), ..Default::default() });
        // Crosshair.
        draw_circle_lines(mx, my, 6.0, 1.5, Color::new(0.5, 1.0, 0.9, 0.8));
        if g.g.player.charge > 0.05 {
            let k = (g.g.player.charge / g.g.player.t.haymaker_s).min(1.0);
            draw_circle_lines(mx, my, 6.0 + 10.0 * (1.0 - k), 2.0, Color::new(0.5, 1.0, 0.9, k));
        }
        draw_text(
            &format!(
                "{:.0} fps  sim {:.2} ms  particles {}  chunks {}  dead {}{}",
                get_fps(),
                sim_ms,
                g.g.world.particles.len(),
                g.g.world.active_chunks(),
                g.g.kills,
                if g.g.player.flying { "  FLYING" } else { "" }
            ),
            12.0,
            22.0,
            20.0,
            Color::new(0.8, 1.0, 0.95, 0.8),
        );
        draw_text(
            "A/D move  Space jump (double-tap: fly)  S slam / hold S then jump: leap  LMB punch (hold: haymaker)  RMB grab / rip, LMB or RMB throw  hold E: harvest  V dodge  Shift boost  Z slow  F fire  G blast  B blood  R new street",
            12.0,
            screen_height() - 12.0,
            16.0,
            Color::new(0.8, 1.0, 0.95, 0.6),
        );
        next_frame().await
    }
}
