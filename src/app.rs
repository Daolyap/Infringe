//! The window: fixed 60 Hz simulation, the pixel buffer scaled up nearest,
//! mouse aim, a following camera with shake.

use crate::render::{draw_player, render, View};
use crate::sim::player::{Event, Input, Player};
use crate::sim::world::{World, DT};
use crate::sim::worldgen::{street, Street};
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

struct Game {
    world: World,
    street: Street,
    player: Player,
    cam: (f32, f32),
    shake: f32,
    seed: u64,
}

impl Game {
    fn new(seed: u64) -> Game {
        let (world, street) = street(seed, 3200, 900);
        let player = Player::new(street.start.0, street.start.1);
        let cam = (player.x - VW as f32 / 2.0, player.y - VH as f32 * 0.6);
        Game { world, street, player, cam, shake: 0.0, seed }
    }
}

pub async fn run() {
    let mut g = Game::new(1);
    let mut buf = vec![0u8; VW * VH * 4];
    let tex = Texture2D::from_rgba8(VW as u16, VH as u16, &buf);
    tex.set_filter(FilterMode::Nearest);
    let mut acc = 0.0f32;
    let mut time = 0.0f32;
    let mut sim_ms = 0.0f32;
    loop {
        let frame = get_frame_time().min(0.1);
        acc += frame;
        time += frame;
        let scale = (screen_width() / VW as f32).min(screen_height() / VH as f32);
        let (offx, offy) = ((screen_width() - VW as f32 * scale) * 0.5, (screen_height() - VH as f32 * scale) * 0.5);
        let (mx, my) = mouse_position();
        let mwx = g.cam.0 + (mx - offx) / scale;
        let mwy = g.cam.1 + (my - offy) / scale;
        let (cx, cy) = g.player.chest();
        let key = |k: &[KeyCode]| k.iter().any(|c| is_key_down(*c));
        let inp = Input {
            move_x: (key(&[KeyCode::D, KeyCode::Right]) as i32 - key(&[KeyCode::A, KeyCode::Left]) as i32) as f32,
            move_y: (key(&[KeyCode::S, KeyCode::Down]) as i32 - key(&[KeyCode::W, KeyCode::Up]) as i32) as f32,
            jump: key(&[KeyCode::Space, KeyCode::W]),
            down: key(&[KeyCode::S, KeyCode::LeftControl]),
            punch: is_mouse_button_down(MouseButton::Left),
            boost: key(&[KeyCode::LeftShift]),
            aim: (mwx - cx, mwy - cy),
        };
        // Dev keys.
        if is_key_pressed(KeyCode::R) {
            g = Game::new(g.seed + 1);
        }
        if is_key_pressed(KeyCode::F) {
            g.world.ignite(mwx as i32, mwy as i32, 5);
        }
        if is_key_pressed(KeyCode::G) {
            g.world.damage(mwx, mwy, 40.0, 900.0, (0.0, -200.0));
            g.shake = 6.0;
        }
        if is_mouse_button_pressed(MouseButton::Right) {
            g.world.blood_spray(mwx, mwy, 0.0, -120.0, 200, 160.0);
        }
        let t0 = std::time::Instant::now();
        let mut n = 0;
        while acc >= DT && n < 4 {
            g.player.step(&mut g.world, &inp);
            for e in &g.player.events {
                g.shake = g.shake.max(match e {
                    Event::Punch { energy, broke, .. } => if *broke > 0 { (energy / 400.0).min(5.0) } else { 0.5 },
                    Event::Ram { broke, .. } => (*broke as f32 / 60.0).min(4.0),
                    Event::Slam { speed, .. } => (speed / 150.0).min(9.0),
                    Event::Fly(_) => 0.0,
                });
            }
            g.world.step();
            acc -= DT;
            n += 1;
        }
        if n == 4 {
            acc = 0.0;
        }
        sim_ms = sim_ms * 0.9 + t0.elapsed().as_secs_f32() * 1000.0 / n.max(1) as f32 * 0.1;
        // Camera: ahead of you a little, smoothed.
        let tx = g.player.x - VW as f32 * 0.5 + g.player.vx * 0.15;
        let ty = g.player.y - VH as f32 * 0.62 + g.player.vy * 0.08;
        g.cam.0 += (tx - g.cam.0) * (1.0 - (-frame * 6.0).exp());
        g.cam.1 += (ty - g.cam.1) * (1.0 - (-frame * 6.0).exp());
        g.cam.0 = g.cam.0.clamp(0.0, (g.world.w - VW) as f32);
        g.cam.1 = g.cam.1.clamp(0.0, (g.world.h - VH) as f32);
        g.shake *= (-frame * 9.0).exp();
        let sh = (rand::gen_range(-1.0, 1.0) * g.shake, rand::gen_range(-1.0, 1.0) * g.shake);
        let view = View { x: g.cam.0 + sh.0, y: g.cam.1 + sh.1, w: VW, h: VH };
        render(&g.world, &view, g.street.ground, &mut buf);
        draw_player(&g.player, &view, &mut buf, time);
        tex.update_from_bytes(VW as u32, VH as u32, &buf);
        clear_background(BLACK);
        draw_texture_ex(&tex, offx, offy, WHITE, DrawTextureParams { dest_size: Some(vec2(VW as f32 * scale, VH as f32 * scale)), ..Default::default() });
        // Crosshair.
        draw_circle_lines(mx, my, 6.0, 1.5, Color::new(0.5, 1.0, 0.9, 0.8));
        if g.player.charge > 0.05 {
            let k = (g.player.charge / g.player.t.haymaker_s).min(1.0);
            draw_circle_lines(mx, my, 6.0 + 10.0 * (1.0 - k), 2.0, Color::new(0.5, 1.0, 0.9, k));
        }
        draw_text(
            &format!(
                "{:.0} fps  sim {:.2} ms  particles {}  chunks {}{}",
                get_fps(),
                sim_ms,
                g.world.particles.len(),
                g.world.active_chunks(),
                if g.player.flying { "  FLYING" } else { "" }
            ),
            12.0,
            22.0,
            20.0,
            Color::new(0.8, 1.0, 0.95, 0.8),
        );
        draw_text(
            "A/D move  Space jump (double-tap: fly)  S slam  LMB punch (hold: haymaker)  Shift boost  F fire  G blast  RMB blood  R new street",
            12.0,
            screen_height() - 12.0,
            16.0,
            Color::new(0.8, 1.0, 0.95, 0.6),
        );
        next_frame().await
    }
}
