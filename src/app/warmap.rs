//! THE COUNTY: the war map (districts, their resistance, what's on offer there), the sheet you read
//! before an operation (its front page, the night's conditions, the calls you take), and the end of
//! a war. The rules are in `sim/operations.rs`; the hide is drawn by `render/county.rs`.

use super::ui::*;
use super::{esc, front_page, pad, App, Scene, ShipView};
use crate::render::{county, flesh};
use crate::sim::gen::District;
use crate::sim::operations::{self as ops, Know, Operation, Picked, EARTH, SKY_AT, SLOTS};
use crate::sim::support::Call;
use crate::sim::Cue;
use macroquad::prelude::*;

const ORANGE: Color = Color::new(0.95, 0.52, 0.16, 1.0);
const GOLD: Color = Color::new(1.0, 0.82, 0.45, 1.0);
const GREY: Color = Color::new(0.66, 0.60, 0.60, 1.0);

/// Where you are on the screen.
#[derive(Default)]
pub struct WarUi {
    /// The district under the eye.
    pub sel: usize,
    /// Choosing among its operations, and which.
    pub cards: bool,
    pub card: usize,
    /// The operation being read, before you go.
    pub sheet: Option<Operation>,
    pub said: String,
}

fn ui_cue(app: &mut App, c: Cue) {
    if let Some(a) = &mut app.audio {
        a.cue(c, Vec2::ZERO);
    }
}

/// Open the map (setting up a war if there isn't one).
pub(super) fn enter(app: &mut App) {
    let seed = app.seed ^ (get_time() * 1e6) as u64;
    app.profile.war.begin(seed);
    app.war = WarUi { sel: app.war.sel, ..Default::default() };
    app.sub = Menu::new();
    app.sub.sel = app.war.sel;
    app.view = ShipView::War;
}

/// Behind the text.
pub(super) fn paint(app: &mut App) {
    let w = &app.profile.war;
    flesh::wall(&mut app.frame.c, app.t, if app.war.sheet.is_some() { 0.5 } else { 0.38 });
    if app.war.sheet.is_some() {
        return;
    }
    let spots: Vec<county::Spot> = (0..13)
        .map(|i| {
            let d = county::district(i);
            let f = w.front(d);
            county::Spot { left: w.left(d), held: f.infested, dug: f.dug, supe: !f.supe.is_empty(), raid: w.raided(d).is_some(), open: w.is_open(d) }
        })
        .collect();
    county::county(&mut app.frame.c, &spots, if w.won { 99 } else { app.war.sel }, app.t);
}

/// Canvas pixels to the window.
fn on_screen(p: (f32, f32)) -> Vec2 {
    let k = (screen_width() / crate::VIEW_W as f32).min(screen_height() / crate::VIEW_H as f32);
    vec2((screen_width() - crate::VIEW_W as f32 * k) * 0.5 + p.0 * k, (screen_height() - crate::VIEW_H as f32 * k) * 0.5 + p.1 * k)
}

fn sum(app: &App) -> String {
    let w = &app.profile.war;
    format!("{} OF {} HELD   ·   DESCENT {}{}", w.held(), EARTH.len(), w.turn + 1, if w.n > 0 { format!("   ·   WAR {}", w.n + 1) } else { String::new() })
}

pub(super) fn screen(app: &mut App, back: bool) -> Option<Scene> {
    if app.profile.war.won {
        return won(app, back);
    }
    if app.war.sheet.is_some() {
        return sheet(app, back);
    }
    let s = app.ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    app.ui.shadow_text("THE COUNTY", 28.0 * s, 58.0 * s, 44.0, BONE, &app.ui.head);
    app.ui.shadow_text(&sum(app), 30.0 * s, 82.0 * s, 17.0, TEAL, &app.ui.semi);
    // Names on the map.
    for i in 0..13 {
        let d = county::district(i);
        let w = &app.profile.war;
        let q = on_screen((county::AT[i].0, county::AT[i].1 + 31.0));
        let on = i == app.war.sel;
        let c = if on { WHITE } else if w.holds(d) { TEAL } else if w.is_open(d) { BONE } else { GREY };
        app.ui.center(ops::short(d).trim_start_matches("THE "), q.x, q.y, 15.0, c, &app.ui.bold);
        if let Some(t) = w.raided(d) {
            app.ui.center(&format!("RAID IN {}", t), q.x, q.y + 15.0 * s, 14.0, Color::new(1.0, 0.36, 0.28, 1.0), &app.ui.bold);
        }
    }
    // What they've been doing about it.
    let mut y = sh - 50.0 * s;
    draw_rectangle(0.0, y - 20.0 * s, 806.0 * s, 70.0 * s, Color::new(0.03, 0.01, 0.02, 0.6));
    for (k, l) in app.profile.war.news.iter().take(2).enumerate() {
        let c = if k == 0 { BONE } else { GREY };
        let l = app.ui.wrap(l, 770.0 * s, 16.0, &app.ui.med);
        app.ui.shadow_text(&l[0], 28.0 * s, y, 16.0, c, &app.ui.med);
        y += 24.0 * s;
    }
    // The map takes the arrows until you've chosen a district; then its operations do.
    let mouse = app.cursor_canvas();
    let mut go = false;
    if !app.war.cards {
        let at: Vec<Vec2> = county::AT.iter().map(|p| vec2(p.0, p.1)).collect();
        if mouse.x < 405.0 || !is_mouse_button_pressed(MouseButton::Left) {
            go = app.pick_spatial(&at, county::REACH);
        }
        if app.sub.sel != app.war.sel {
            app.war.sel = app.sub.sel;
            app.war.card = 0;
            ui_cue(app, Cue::Ui);
        }
    }
    let d = county::district(app.war.sel);
    let offers = app.profile.war.offers(d, Know::of(&app.profile));
    let (px, py, pw) = (822.0 * s, 96.0 * s, sw - 848.0 * s);
    app.ui.panel(px, py, pw, sh - py - 24.0 * s);
    let ix = px + 24.0 * s;
    let iw = pw - 48.0 * s;
    let ui = &app.ui;
    let w = &app.profile.war;
    let f = w.front(d);
    let mut y = py + 42.0 * s;
    ui.shadow_text(d.name(), ix, y, 28.0, BONE, &ui.bold);
    y += 26.0 * s;
    let para = |ui: &Ui, t: &str, y: &mut f32, c: Color| {
        for l in ui.wrap(t, iw, 17.0, &ui.med) {
            ui.shadow_text(&l, ix, *y, 17.0, c, &ui.med);
            *y += 21.0 * s;
        }
    };
    if f.infested {
        para(ui, "Ours. It sends up 6 souls every time you come home, and wears down whatever it borders.", &mut y, TEAL);
        if let Some(t) = w.raided(d) {
            para(ui, &format!("They go in to burn it out in {} descent{}. Be there first.", t, if t == 1 { "" } else { "s" }), &mut y, Color::new(1.0, 0.45, 0.35, 1.0));
        } else {
            para(ui, "Nothing to do here but visit: FREE DESCENT.", &mut y, GREY);
        }
    } else if !w.is_open(d) {
        para(ui, &format!("Out of reach until you hold {} districts.", SKY_AT), &mut y, GREY);
        para(ui, sky(d), &mut y, GREY);
    } else {
        ui.shadow_text(&format!("RESISTANCE {:.0}", f.resist.ceil()), ix, y, 17.0, ORANGE, &ui.semi);
        let (bx, bw) = (ix + 142.0 * s, iw - 142.0 * s);
        draw_rectangle(bx, y - 11.0 * s, bw, 11.0 * s, Color::new(0.05, 0.02, 0.03, 0.9));
        draw_rectangle(bx, y - 11.0 * s, bw * w.left(d), 11.0 * s, ORANGE);
        for k in 1..10 {
            draw_rectangle(bx + bw * k as f32 / 10.0, y - 11.0 * s, 2.0 * s, 11.0 * s, Color::new(0.05, 0.02, 0.03, 0.9));
        }
        y += 23.0 * s;
        if f.resist <= 0.0 {
            para(ui, "Nothing left but the supe. Finish it and it's ours.", &mut y, TEAL);
        } else if f.dug {
            para(ui, "DECON has dug in. Win anything here to shift them.", &mut y, ORANGE);
        }
        if !f.supe.is_empty() {
            para(ui, &format!("{} is in charge: anything else counts for less.", w.supe(d).name()), &mut y, GOLD);
        } else if f.resist > 0.0 && !f.dug {
            para(ui, if d.off_world() { sky(d) } else { "Win here to wear it down. Leave it and it creeps back." }, &mut y, GREY);
        }
    }
    // The operations.
    let ch = 122.0 * s;
    let top = (sh - 52.0 * s - 3.0 * (ch + 10.0 * s)).max(y + 4.0 * s);
    let m = Vec2::from(mouse_position());
    let moved = mouse_delta_position().length() > 0.0;
    let mut chosen = None;
    for (i, o) in offers.iter().enumerate() {
        let cy = top + i as f32 * (ch + 10.0 * s);
        let over = m.x > ix && m.x < ix + iw && m.y > cy && m.y < cy + ch && app.fake_mouse.is_none();
        if over && moved {
            app.war.cards = true;
            app.war.card = i;
        }
        if over && is_mouse_button_pressed(MouseButton::Left) {
            chosen = Some(i);
        }
        card(&app.ui, o, ix, cy, iw, ch, app.war.cards && app.war.card == i, app.t);
    }
    if m.x < px && moved && app.war.cards {
        app.war.cards = false;
        app.sub.sel = app.war.sel;
    }
    let hint = if app.war.cards { "ENTER  read it      ESC  the map" } else if offers.is_empty() { "ARROWS or the mouse: look around      ESC  the table" } else { "ENTER  see what's on      ESC  the table" };
    app.ui.shadow_text(hint, ix, sh - 38.0 * s, 15.0, GREY, &app.ui.med);
    if app.war.cards && !offers.is_empty() {
        let n = offers.len();
        app.war.card = app.war.card.min(n - 1);
        if !go {
            if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) || pad::menu_down() {
                app.war.card = (app.war.card + 1) % n;
                ui_cue(app, Cue::Ui);
            }
            if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || pad::menu_up() {
                app.war.card = (app.war.card + n - 1) % n;
                ui_cue(app, Cue::Ui);
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || pad::menu_ok() {
                chosen = Some(app.war.card);
            }
        }
    } else if go && !offers.is_empty() {
        app.war.cards = true;
        app.war.card = 0;
        ui_cue(app, Cue::Ui);
    }
    if let Some(i) = chosen {
        app.war.sheet = Some(offers[i].clone());
        app.war.said.clear();
        app.sub = Menu::new();
        app.sub.sel = Call::ALL.len();
        ui_cue(app, Cue::Ui);
        return None;
    }
    if back {
        if app.war.cards {
            app.war.cards = false;
            app.sub.sel = app.war.sel;
        } else {
            app.view = ShipView::Main;
        }
    }
    None
}

fn sky(d: District) -> &'static str {
    if d == District::Orbit { "Take it and DECON goes blind: no more digging in." } else { "Take it and nobody sends the county any more supes." }
}

/// Teeth, one for each grade.
fn grade(ui: &Ui, g: u8, x: f32, y: f32) -> f32 {
    let s = ui.s;
    for k in 0..g {
        let cx = x + (5.0 + 10.0 * k as f32) * s;
        draw_triangle(vec2(cx - 4.0 * s, y - 11.0 * s), vec2(cx + 4.0 * s, y - 11.0 * s), vec2(cx, y), BLOOD);
    }
    x + (10.0 * g as f32 + 8.0) * s
}

fn card(ui: &Ui, o: &Operation, x: f32, y: f32, w: f32, h: f32, on: bool, t: f32) {
    let s = ui.s;
    let pulse = 0.75 + 0.25 * (t * 5.0).sin();
    draw_rectangle(x, y, w, h, if on { Color::new(0.20, 0.06, 0.09, 0.95) } else { Color::new(0.07, 0.03, 0.045, 0.85) });
    draw_rectangle(x, y, 4.0 * s, h, if on { Color::new(TEAL.r, TEAL.g, TEAL.b, pulse) } else { Color::new(0.45, 0.16, 0.18, 1.0) });
    if on {
        draw_rectangle_lines(x, y, w, h, 2.0 * s, Color::new(TEAL.r, TEAL.g, TEAL.b, 0.6));
    }
    let ix = x + 16.0 * s;
    let head = if o.last { "FINISH IT" } else if o.defend { "DEFEND IT" } else { o.kind.label() };
    ui.shadow_text(head, ix, y + 26.0 * s, 24.0, if on { TEAL } else { BONE }, &ui.bold);
    let pay = format!("{} SOULS", o.dir.souls);
    let pw = ui.measure(&pay, 18.0, &ui.bold);
    ui.shadow_text(&pay, x + w - pw - 12.0 * s, y + 24.0 * s, 18.0, GOLD, &ui.bold);
    let gx = grade(ui, o.grade, ix, y + 46.0 * s);
    ui.shadow_text(ops::grade_name(o.grade), gx, y + 46.0 * s, 14.0, Color::new(0.85, 0.5, 0.48, 1.0), &ui.semi);
    let goals = o.dir.stages.iter().map(|st| st.goals[0].label()).collect::<Vec<_>>().join(". ");
    for (k, l) in ui.wrap(&goals, w - 30.0 * s, 16.0, &ui.med).iter().take(2).enumerate() {
        ui.shadow_text(l, ix, y + (67.0 + 19.0 * k as f32) * s, 16.0, BONE, &ui.med);
    }
    let conds = o.conditions.iter().map(|c| c.name()).collect::<Vec<_>>().join("  ·  ");
    ui.shadow_text(&conds, ix, y + h - 11.0 * s, 15.0, Color::new(0.62, 0.82, 0.86, 1.0), &ui.semi);
}

/// The sheet: tonight's front page, the night, and what you take down.
fn sheet(app: &mut App, back: bool) -> Option<Scene> {
    let op = app.war.sheet.clone()?;
    let s = app.ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    let (x, y0) = (26.0 * s, 24.0 * s);
    let w = 500.0 * s;
    app.ui.panel(x, y0, w, sh - 48.0 * s);
    let ix = x + 26.0 * s;
    let ui = &app.ui;
    ui.shadow_text("BEFORE YOU GO", ix, y0 + 50.0 * s, 36.0, BONE, &ui.head);
    let souls = format!("{} SOULS", app.profile.souls);
    let tw = ui.measure(&souls, 20.0, &ui.bold);
    ui.shadow_text(&souls, x + w - tw - 24.0 * s, y0 + 46.0 * s, 20.0, TEAL, &ui.bold);
    let gx = grade(ui, op.grade, ix, y0 + 74.0 * s);
    ui.shadow_text(&format!("{}   {}", ops::grade_name(op.grade), op.kind.label()), gx, y0 + 74.0 * s, 16.0, Color::new(0.88, 0.55, 0.52, 1.0), &ui.semi);
    let mut y = y0 + 102.0 * s;
    ui.shadow_text(&format!("TONIGHT   +{:.0}% SOULS FOR THE BOTHER", op.bonus() * 100.0), ix, y, 16.0, Color::new(0.62, 0.82, 0.86, 1.0), &ui.semi);
    y += 23.0 * s;
    for c in &op.conditions {
        let nw = ui.shadow_text(c.name(), ix, y, 18.0, BONE, &ui.bold) + 12.0 * s;
        for (k, l) in ui.wrap(c.desc(), w - 60.0 * s - nw, 16.0, &ui.med).iter().take(2).enumerate() {
            if k > 0 {
                y += 18.0 * s;
            }
            ui.shadow_text(l, ix + nw, y, 16.0, Color::new(0.8, 0.76, 0.74, 1.0), &ui.med);
        }
        y += 23.0 * s;
    }
    y += 12.0 * s;
    let took = ops::loadout(&app.profile);
    ui.shadow_text(&format!("TAKE WITH YOU   {} OF {}", took.len(), SLOTS), ix, y, 16.0, Color::new(0.62, 0.82, 0.86, 1.0), &ui.semi);
    // Four sockets, filled or not.
    for k in 0..SLOTS {
        let c = vec2(x + w - (100.0 - 22.0 * k as f32) * s, y - 5.0 * s);
        draw_circle(c.x, c.y, 8.0 * s, Color::new(0.35, 0.10, 0.13, 1.0));
        draw_circle(c.x, c.y, 5.5 * s, if k < took.len() { TEAL } else { Color::new(0.07, 0.02, 0.04, 1.0) });
    }
    y += 32.0 * s;
    let items: Vec<(String, bool)> = Call::ALL.iter().map(|c| (c.name().to_string(), true)).chain([("GO DOWN".to_string(), true), ("BACK".to_string(), true)]).collect();
    let n = Call::ALL.len();
    let rows = 30.0;
    app.sub.nav(items.len());
    let chosen = app.sub.draw(&app.ui, &items[..n], ix + 20.0 * s, y, 22.0, rows);
    for (i, c) in Call::ALL.iter().enumerate() {
        let ly = y + rows * i as f32 * s;
        let (t, col) = if took.contains(c) {
            ("TAKING".to_string(), TEAL)
        } else if ops::owns(&app.profile, *c) {
            ("LEFT BEHIND".to_string(), GREY)
        } else {
            let cost = ops::call_cost(*c);
            (format!("LEARN IT: {} SOULS", cost), if app.profile.souls >= cost { GOLD } else { Color::new(0.6, 0.4, 0.4, 1.0) })
        };
        let tw = app.ui.measure(&t, 16.0, &app.ui.semi);
        app.ui.shadow_text(&t, x + w - tw - 28.0 * s, ly, 16.0, col, &app.ui.semi);
    }
    y += rows * n as f32 * s;
    // What the one under the eye does, or what just happened.
    let line = if !app.war.said.is_empty() { app.war.said.clone() } else { Call::ALL.get(app.sub.sel).map(|c| c.desc().to_string()).unwrap_or_else(|| "Hold X down there and draw the signal. The ship sends it.".into()) };
    for l in app.ui.wrap(&line, w - 56.0 * s, 16.0, &app.ui.med).iter().take(2) {
        app.ui.shadow_text(l, ix, y, 16.0, Color::new(0.85, 0.80, 0.76, 1.0), &app.ui.med);
        y += 19.0 * s;
    }
    // Then the two that matter, at the foot.
    let fy = sh - 92.0 * s;
    let sel = app.sub.sel;
    let mut foot = Menu { sel: sel.wrapping_sub(n), top: 0 };
    let last = foot.draw(&app.ui, &items[n..], ix + 20.0 * s, fy, 28.0, 38.0);
    if foot.sel < 2 {
        app.sub.sel = n + foot.sel;
    }
    front_page(app, &op.dir, x + w + 34.0 * s, 26.0 * s, sw - x - w - 60.0 * s, sh - 60.0 * s);
    if app.sub.sel != sel {
        app.war.said.clear();
    }
    if let Some(i) = chosen {
        let c = Call::ALL[i];
        let r = ops::pick_call(&mut app.profile, c);
        app.war.said = match r {
            Picked::Bought => format!("The ship remembers how. {} is yours to call.", c.name()),
            Picked::In | Picked::Out => String::new(),
            Picked::Full => "Four is all you can hold in your head. Leave one behind first.".into(),
            Picked::Poor => "Not enough yet. Go and get some.".into(),
        };
        app.profile.save();
        ui_cue(app, if r == Picked::Bought { Cue::Absorb(Vec2::ZERO) } else if matches!(r, Picked::Full | Picked::Poor) { Cue::QteBad } else { Cue::Ui });
    }
    if last == Some(0) {
        let (district, hour, dir) = (op.district, op.dir.hour, op.dir.clone());
        app.op = Some(op);
        app.war.sheet = None;
        app.war.cards = false;
        app.descend(Some(dir), district, hour);
        return Some(std::mem::replace(&mut app.scene, Scene::Ship));
    }
    if back || last == Some(1) {
        app.war.sheet = None;
        app.war.cards = true;
        app.sub = Menu::new();
        app.sub.sel = app.war.sel;
    }
    None
}

/// All eleven.
fn won(app: &mut App, back: bool) -> Option<Scene> {
    let s = app.ui.s;
    let (sw, sh) = (screen_width(), screen_height());
    let ui = &app.ui;
    let w = &app.profile.war;
    ui.shadow_text("THE COUNTY IS OURS", 28.0 * s, 62.0 * s, 52.0, BONE, &ui.head);
    ui.shadow_text("ALL ELEVEN. THE COUNCIL TAX IS BEING LOOKED INTO.", 30.0 * s, 88.0 * s, 17.0, TEAL, &ui.semi);
    let (px, py, pw) = (822.0 * s, 96.0 * s, sw - 848.0 * s);
    ui.panel(px, py, pw, sh - py - 24.0 * s);
    let ix = px + 26.0 * s;
    let iw = pw - 52.0 * s;
    let mut y = py + 44.0 * s;
    ui.shadow_text(&format!("WAR {}: WHAT IT CAME TO", w.n + 1), ix, y, 22.0, TEAL, &ui.bold);
    y += 32.0 * s;
    let t = &w.tally;
    for (k, v) in [
        ("Operations", format!("{}", t.ops)),
        ("Of them botched", format!("{}", t.failed)),
        ("Lives ended", format!("{}", t.kills)),
        ("Specimens brought home", format!("{}", t.specimens)),
        ("Opportunities taken", format!("{}", t.finds)),
        ("Districts lost, and taken again", format!("{}", t.lost)),
        ("Souls", format!("{}", t.souls)),
    ] {
        ui.shadow_text(k, ix, y, 18.0, BONE, &ui.med);
        let vw = ui.measure(&v, 18.0, &ui.bold);
        ui.shadow_text(&v, ix + iw - vw, y, 18.0, GOLD, &ui.bold);
        draw_rectangle(ix, y + 6.0 * s, iw, 1.0, Color::new(0.8, 0.5, 0.5, 0.2));
        y += 27.0 * s;
    }
    y += 10.0 * s;
    let kept = District::from_str(&w.taken_last);
    for (head, text) in [
        ("WHAT YOU KEEP", format!("{} stays ours: it was the last to go, and the roots are fresh. And {}% more souls from every operation, for good.", kept.name(), 10 * (w.n + 1).min(5))),
        ("WHAT'S NEXT", "In the spring somebody in London will notice, and send better people. They'll know your name, or most of it. The next war starts a grade higher.".to_string()),
    ] {
        ui.shadow_text(head, ix, y, 17.0, TEAL, &ui.semi);
        y += 23.0 * s;
        for l in ui.wrap(&text, iw, 17.0, &ui.med) {
            ui.shadow_text(&l, ix, y, 17.0, BONE, &ui.med);
            y += 21.0 * s;
        }
        y += 10.0 * s;
    }
    let items = vec![("BEGIN THE NEXT WAR".to_string(), true), ("SAVOUR IT".to_string(), true)];
    app.sub.nav(items.len());
    match app.sub.draw(&app.ui, &items, ix + 20.0 * s, sh - 96.0 * s, 26.0, 38.0) {
        Some(0) => {
            let seed = app.seed ^ (get_time() * 1e6) as u64;
            app.profile.war.again(seed);
            app.profile.save();
            ui_cue(app, Cue::Horn(Vec2::ZERO));
            enter(app);
        }
        Some(_) => app.view = ShipView::Main,
        None => {
            if back || esc() {
                app.view = ShipView::Main;
            }
        }
    }
    None
}

/// Captures: a war half won (or all of it).
pub(super) fn stage(app: &mut App, name: &str) {
    app.profile.done.insert("the_party".into(), "A".into());
    app.profile.done.insert("convergence".into(), "A".into());
    app.profile.souls = 230;
    let w = &mut app.profile.war;
    w.begin(11);
    w.turn = 13;
    for (d, r) in [(District::High, 0.0), (District::Estate, 0.0), (District::Metro, 0.0), (District::Civic, 62.0), (District::Works, 31.0), (District::Moor, 0.0), (District::Prison, 85.0)] {
        w.front_mut(d).resist = r;
        w.front_mut(d).infested = r == 0.0 && d != District::Moor;
    }
    w.front_mut(District::Docks).dug = true;
    w.front_mut(District::Sprawl).supe = "gravitas".into();
    w.raid = Some(("estate".into(), 2));
    w.news = vec!["RAID: they're massing outside St Ragnar's Estate. 2 descents, then they go in.".into(), "GRAVITAS has taken charge of Greater Peyle. What you do there counts for less until they're gone.".into()];
    if name == "war_won" {
        for d in EARTH {
            *w.front_mut(d) = ops::Front { infested: true, ..Default::default() };
        }
        w.raid = None;
        w.won = true;
        w.taken_last = "civic".into();
        w.tally = ops::WarTally { ops: 34, failed: 6, kills: 2911, specimens: 41, finds: 27, lost: 2, souls: 8140 };
    }
    app.profile.calls = vec!["spores".into()];
    enter(app);
    let id = std::env::var("DISTRICT").unwrap_or_else(|_| "docks".into());
    app.war.sel = (0..13).position(|i| county::district(i).id() == id).unwrap_or(2);
    app.sub.sel = app.war.sel;
    if name != "war_won" {
        app.war.cards = true;
        app.war.card = std::env::var("CARD").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
        if name == "loadout" {
            let o = app.profile.war.offers(county::district(app.war.sel), Know::of(&app.profile));
            app.war.sheet = o.get(app.war.card).cloned();
            app.sub = Menu::new();
        }
    } else {
        app.sub.sel = 0;
    }
}
