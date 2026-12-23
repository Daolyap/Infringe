//! Store art from the engine: `infringe --store <dir>` (needs a window; on Linux run it under
//! xvfb-run). Renders the Steam capsules (a scene from the game, cropped close and scaled up
//! with hard pixels, the logo over it) and 1920x1080 screenshots. See docs/STEAM.md.

use super::ui::Ui;
use crate::render::Frame;
use crate::{VIEW_H, VIEW_W};
use macroquad::prelude::*;

/// A scene for the art: a `--shot` scenario, the hour, how long to run it.
struct Scene {
    shot: &'static str,
    hour: f32,
    ticks: u32,
    district: Option<&'static str>,
}

const COLLAPSE: Scene = Scene { shot: "jets", hour: 19.0, ticks: 160, district: None };
const THROWN: Scene = Scene { shot: "gore", hour: 19.0, ticks: 60, district: None };
const IMPACT: Scene = Scene { shot: "impact", hour: 18.0, ticks: 70, district: None };

/// One image: size, scene, the part of the 640x360 frame to fill it with (x, y, w; the height
/// follows the image's shape), and the logo: none, centred, or in the left third.
struct Art {
    file: &'static str,
    w: u32,
    h: u32,
    scene: &'static Scene,
    crop: (f32, f32, f32),
    logo: Logo,
}

#[derive(PartialEq, Clone, Copy)]
enum Logo {
    None,
    Centre,
    Left,
    /// The logo alone on a transparent background.
    Only,
}

const ARTS: [Art; 8] = [
    Art { file: "header_capsule_920x430.png", w: 920, h: 430, scene: &COLLAPSE, crop: (96.0, 150.0, 330.0), logo: Logo::Left },
    Art { file: "small_capsule_462x174.png", w: 462, h: 174, scene: &COLLAPSE, crop: (120.0, 200.0, 300.0), logo: Logo::Centre },
    Art { file: "main_capsule_1232x706.png", w: 1232, h: 706, scene: &COLLAPSE, crop: (60.0, 120.0, 360.0), logo: Logo::Left },
    Art { file: "vertical_capsule_748x896.png", w: 748, h: 896, scene: &COLLAPSE, crop: (130.0, 90.0, 220.0), logo: Logo::Centre },
    Art { file: "library_capsule_600x900.png", w: 600, h: 900, scene: &COLLAPSE, crop: (130.0, 90.0, 210.0), logo: Logo::Centre },
    Art { file: "library_hero_3840x1240.png", w: 3840, h: 1240, scene: &THROWN, crop: (0.0, 140.0, 640.0), logo: Logo::None },
    Art { file: "page_background_1438x810.png", w: 1438, h: 810, scene: &IMPACT, crop: (0.0, 0.0, 640.0), logo: Logo::None },
    Art { file: "library_logo_1280x720.png", w: 1280, h: 720, scene: &COLLAPSE, crop: (0.0, 0.0, 640.0), logo: Logo::Only },
];

fn frame_of(s: &Scene) -> Frame {
    std::env::set_var("HOUR", s.hour.to_string());
    std::env::set_var("NOTEXT", "1");
    match s.district {
        Some(d) => std::env::set_var("DISTRICT", d),
        None => std::env::remove_var("DISTRICT"),
    }
    crate::shots::frame_of(s.shot, s.ticks)
}

fn texture_of(f: &Frame) -> Texture2D {
    let mut bytes = vec![0u8; (VIEW_W * VIEW_H * 4) as usize];
    f.rgba(&mut bytes);
    let t = Texture2D::from_rgba8(VIEW_W as u16, VIEW_H as u16, &bytes);
    t.set_filter(FilterMode::Nearest);
    t
}

fn logo(ui: &Ui, cx: f32, cy: f32, size: f32, left: bool) {
    let big = size as u16;
    let small = (size * 0.2) as u16;
    let title = "INFRINGE";
    let tw = measure_text(title, Some(&ui.bold), big, 1.0).width;
    let x = if left { cx } else { cx - tw * 0.5 };
    // A hard drop shadow, then the title.
    for (dx, dy, c) in [(size * 0.03, size * 0.03, Color::new(0.0, 0.0, 0.0, 0.85)), (0.0, 0.0, Color::new(0.93, 0.91, 0.85, 1.0))] {
        draw_text_ex(title, x + dx, cy + dy, TextParams { font: Some(&ui.bold), font_size: big, color: c, ..Default::default() });
    }
    let sub = "PEYLEOFSHIRE IS SOFT";
    let sw = measure_text(sub, Some(&ui.semi), small, 1.0).width;
    let sx = if left { cx + size * 0.02 } else { cx - sw * 0.5 };
    draw_text_ex(sub, sx + size * 0.01, cy + size * 0.34 + size * 0.01, TextParams { font: Some(&ui.semi), font_size: small, color: Color::new(0.0, 0.0, 0.0, 0.8), ..Default::default() });
    draw_text_ex(sub, sx, cy + size * 0.34, TextParams { font: Some(&ui.semi), font_size: small, color: Color::new(0.25, 0.88, 0.78, 1.0), ..Default::default() });
}

fn save(rt: &RenderTarget, path: &str, w: u32, h: u32) {
    let img = rt.texture.get_texture_data();
    // Render targets come back upside down.
    let mut out = image::RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            let p = &img.bytes[i..i + 4];
            out.put_pixel(x, h - 1 - y, image::Rgba([p[0], p[1], p[2], p[3]]));
        }
    }
    out.save(path).expect("save store art");
}

pub async fn run(ui: &Ui, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let mut cache: Vec<(&'static str, Texture2D)> = Vec::new();
    for a in ARTS.iter() {
        let tex = match cache.iter().find(|(k, _)| *k == a.scene.shot) {
            Some((_, t)) => t.clone(),
            None => {
                let t = texture_of(&frame_of(a.scene));
                cache.push((a.scene.shot, t.clone()));
                t
            }
        };
        let rt = render_target(a.w, a.h);
        rt.texture.set_filter(FilterMode::Nearest);
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, a.w as f32, a.h as f32));
        cam.render_target = Some(rt.clone());
        set_camera(&cam);
        let (w, h) = (a.w as f32, a.h as f32);
        if a.logo == Logo::Only {
            clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
            logo(ui, w * 0.5, h * 0.58, h * 0.42, false);
        } else {
            clear_background(BLACK);
            let (cx, cy, cw) = a.crop;
            let ch = cw * h / w;
            draw_texture_ex(&tex, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(Rect::new(cx, cy.min(VIEW_H as f32 - ch).max(0.0), cw, ch)), ..Default::default() });
            match a.logo {
                Logo::Left => {
                    // Darken the left for the title.
                    for k in 0..40 {
                        let x = k as f32 / 40.0 * w * 0.6;
                        draw_rectangle(x, 0.0, w * 0.6 / 40.0 + 1.0, h, Color::new(0.02, 0.0, 0.02, 0.75 * (1.0 - k as f32 / 40.0)));
                    }
                    logo(ui, w * 0.05, h * 0.52, h * 0.36, true);
                }
                Logo::Centre => {
                    for k in 0..30 {
                        let y = h * 0.25 + k as f32 / 30.0 * h * 0.5;
                        let d = 1.0 - ((k as f32 / 30.0) - 0.5).abs() * 2.0;
                        draw_rectangle(0.0, y, w, h * 0.5 / 30.0 + 1.0, Color::new(0.02, 0.0, 0.02, 0.55 * d));
                    }
                    let size = (w / 4.6).min(h * 0.38);
                    logo(ui, w * 0.5, h * 0.5 + size * 0.15, size, false);
                }
                _ => {}
            }
        }
        set_default_camera();
        next_frame().await;
        save(&rt, &format!("{}/{}", dir, a.file), a.w, a.h);
        println!("{}/{}", dir, a.file);
    }
    // Screenshots: 1920x1080, the game's frame at 3x, no HUD.
    let shots: [(&str, f32, u32, Option<&str>); 8] = [
        ("jets", 19.0, 160, None),
        ("gore", 19.0, 60, None),
        ("impact", 18.0, 61, None),
        ("collapse", 14.0, 150, None),
        ("breach", 13.0, 90, None),
        ("rival_paragon", 16.0, 140, None),
        ("gas", 21.5, 140, Some("works")),
        ("army", 18.5, 150, None),
    ];
    for (k, (shot, hour, ticks, district)) in shots.iter().enumerate() {
        let f = frame_of(&Scene { shot, hour: *hour, ticks: *ticks, district: *district });
        let mut img = image::RgbImage::new(VIEW_W as u32 * 3, VIEW_H as u32 * 3);
        for (x, y, p) in img.enumerate_pixels_mut() {
            let c = f.c.px[((y / 3) * VIEW_W as u32 + x / 3) as usize];
            *p = image::Rgb([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        }
        let path = format!("{}/screenshot_{}_{}.png", dir, k + 1, shot);
        img.save(&path).expect("save screenshot");
        println!("{}", path);
    }
}
