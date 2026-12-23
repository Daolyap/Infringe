//! The people of Peyleofshire: civilians who stare, film, phone it in and run; believers who kneel;
//! police and soldiers who shoot. On their feet they're posed; hit, they go limp and break.

use super::body::*;
use super::mat::*;
use super::world::World;
use super::Cue;
use crate::rng::Rng;
use macroquad::math::{vec2, Vec2};

pub const G_BODY: f32 = 1100.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Civ,
    Believer,
    Police,
    Armed,
    Soldier,
    Rocket,
    /// DECON hunter: fires a net that pins you until you tear out.
    Netter,
    /// DECON hunter: a sonic cannon that knocks you out of the air and strips a disguise.
    Sonic,
}

impl Role {
    pub fn is_force(self) -> bool {
        matches!(self, Role::Police | Role::Armed | Role::Soldier | Role::Rocket | Role::Netter | Role::Sonic)
    }
    pub fn is_hunter(self) -> bool {
        matches!(self, Role::Netter | Role::Sonic)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Idle,
    Walk,
    Chat,
    Phone,
    Stare,
    Film,
    Flee,
    Cower,
    Call,
    Kneel,
    Pursue,
    Shoot,
    Reload,
    GetUp,
    /// Police: laying a plate over a hole in the road, or clearing rubble off it.
    Repair,
    /// Forces whose nerve broke: on their knees, hands up, gun on the ground. Some are faking.
    Surrender,
}

/// How someone was last hurt (for style).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum How {
    #[default]
    Other,
    Punch,
    Smash,
    Slam,
    Throw,
    Wall,
    Crush,
    Blast,
    Power,
    Harvest,
    Ram,
    Fire,
    /// Shot with a stolen gun.
    Gun,
    /// Dragged along a wall or the road while you hold them.
    Grind,
    /// Under a dive off a wall run.
    WallRun,
    /// Out through a hull breach.
    Spaced,
    /// Killed after they'd surrendered.
    Execution,
    /// Beaten with something: a body, a lamp post.
    Club,
    /// Run through by a thrown post.
    Impaled,
    /// An axe, or a road sign thrown flat.
    Chop,
    /// A stake or a broken bottle, or bled out from one.
    Stab,
    /// The disc cutter.
    Saw,
    /// Reeled in on a hook.
    Hook,
    /// Marked with the hunting sense, and hit there.
    Hunt,
    /// Out through the windscreen.
    Seatbelt,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weapon {
    Pistol,
    Rifle,
    Rocket,
    Net,
    Sonic,
}

#[derive(Clone)]
pub struct Person {
    pub role: Role,
    pub alive: bool,
    pub ragdoll: bool,
    pub gone: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub facing: f32,
    pub phase: f32,
    pub act: Act,
    pub t: f32,
    pub target: f32,
    pub xmin: f32,
    pub xmax: f32,
    pub indoors: bool,
    pub fear: f32,
    pub danger: Vec2,
    pub stare_t: f32,
    pub called: bool,
    pub cool: f32,
    pub ammo: i32,
    pub body: Body,
    pub bleed: f32,
    pub headless: bool,
    pub female: bool,
    pub skin: u32,
    pub hair: u32,
    pub shirt: u32,
    pub pants: u32,
    pub hairstyle: u8,
    pub held: bool,
    pub thrown: f32,
    /// Walls this throw has gone through.
    pub pierced: u8,
    pub how: How,
    pub down_t: f32,
    pub by_player: bool,
    pub burning: f32,
    pub counted: bool,
    pub seen_kill: bool,
    pub film_k: f32,
    pub id: u32,
    /// Their gun was taken.
    pub disarmed: bool,
    /// Forces: climbing over a wall of rubble.
    pub climbing: bool,
    /// On a rope between two levels: the height they're going to (`sim/land.rs`).
    pub rope: Option<f32>,
    /// Police: the road repair they're heading for.
    pub job: Option<f32>,
    /// Forces: the stretch of street they walk while there's nobody to chase.
    pub beat: Option<(f32, f32)>,
    /// Soaked (seconds): rain, standing water, an Undertow. Lightning hits the wet twice as hard.
    pub wet: f32,
    /// Blood left (100 full). Bleeding drains it: pale below 60, out cold below 22, dead at 0.
    pub blood: f32,
    /// Broken limbs (bits): 1 far leg, 2 near leg, 4 far arm, 8 near arm. A broken leg limps,
    /// two can't stand, a broken arm can't hold a gun.
    pub broken: u8,
    /// How beaten they look (0-1): blood and bruising on the face and clothes.
    pub hurt_k: f32,
    /// How burned (0-1): skin and clothes char.
    pub char_k: f32,
    /// Crawling: time to the next heave.
    pub crawl_t: f32,
    /// Forces' nerve (about 1 full): seeing their own torn apart, being hurt, the clap and the
    /// like drain it; at 0 they surrender or run.
    pub morale: f32,
    /// This surrender is a lie: there's a sidearm, and they'll use it when your back is turned.
    pub faking: bool,
    /// Seconds of you on their phone, and whether it's gone up yet.
    pub footage: f32,
    pub posted: bool,
    /// A fake surrender going for the gun: you have a moment to notice.
    pub reaching: bool,
    /// They've knelt once already (nobody gets to fake it twice).
    pub gave_up: bool,
    /// All they have is a pistol: drawn from behind the back, or picked up off the road.
    pub sidearm: bool,
    /// A gun on the ground they could get to (the game looks for one while they're disarmed).
    pub fetch: Option<Vec2>,
    /// Hung by the chest at a point: run through by a post. `skewer` is the post, still flying.
    pub pin: Option<Vec2>,
    pub skewer: u32,
    /// The sandbox's NUMB serum: nothing missing stops them walking.
    pub numb: bool,
    /// Whose side they're on in a brawl (`riot.rs`): 0 nobody's, 1 the rioters, 2 the officers.
    pub side: u8,
    /// What they're dressed as: 1 a prison jumpsuit, 2 an officer's white shirt, 3 a riot shield.
    pub kit: u8,
    /// Fighting someone (`riot.rs` moves them, not the street's manners).
    pub fight: Option<super::riot::Brawl>,
    /// On a stair: (which, going up, how far along).
    pub ride: Option<(usize, bool, f32)>,
    /// What they're got up as, and the part they're playing in a scene (`life.rs`).
    pub dress: super::life::Dress,
    pub part: Option<super::life::strangers::Part>,
}

/// A limb left on the ground when its owner got up without it.
#[derive(Clone, Debug)]
pub struct Limb {
    /// The torn end, the joint, the hand.
    pub p: [Vec2; 3],
    pub o: [Vec2; 3],
    pub len: [f32; 2],
    pub scale: f32,
    pub sleeve: u32,
    pub skin: u32,
    pub still: f32,
}

impl Limb {
    fn step(&mut self, w: &World, dt: f32) {
        if self.still > 1.0 {
            // Wakes when what it's lying on goes.
            if w.body_blocked(self.p[1].x as i32, self.p[1].y as i32 + 2) {
                return;
            }
            self.still = 0.0;
        }
        let mut most = 0.0f32;
        for k in 0..3 {
            let v = (self.p[k] - self.o[k]) * 0.98;
            self.o[k] = self.p[k];
            let np = self.p[k] + v + vec2(0.0, G_BODY * w.grav_k * dt * dt);
            if w.body_blocked(np.x.floor() as i32, np.y.floor() as i32) {
                self.o[k] = self.p[k] - vec2(v.x * 0.4, 0.0);
            } else {
                self.p[k] = np;
            }
            most = most.max((self.p[k] - self.o[k]).length());
        }
        for _ in 0..3 {
            for k in 0..2 {
                let d = self.p[k + 1] - self.p[k];
                let l = d.length().max(0.001);
                let off = d * ((l - self.len[k]) / l * 0.5);
                self.p[k] += off;
                self.p[k + 1] -= off;
            }
        }
        self.still = if most < 0.2 { self.still + dt } else { 0.0 };
    }
}

/// Seconds of footage before a clip goes up.
pub const CLIP_SECS: f32 = 3.5;

/// What the surrendered say.
pub const BEGGING: [&str; 6] = ["DON'T! PLEASE!", "I GIVE UP!", "IT'S DOWN, IT'S DOWN!", "I'VE GOT A MUM-", "NOT ME, NOT ME-", "I DIDN'T SIGN UP FOR THIS"];

/// The limb a bone belongs to, as a `broken` bit.
pub fn limb_bit(bone: usize) -> u8 {
    match bone {
        3 | 4 => 1,
        5 | 6 => 2,
        7 | 8 => 4,
        9 | 10 => 8,
        _ => 0,
    }
}

const SKINS: [u32; 6] = [0xf1c8a8, 0xe0ac88, 0xc68a64, 0x9a6444, 0x6e4630, 0xf6d6c0];
const HAIRS: [u32; 6] = [0x2a1c14, 0x4a3020, 0x8a6a40, 0xc8a868, 0x1a1a1a, 0x8a8a8a];
const SHIRTS: [u32; 10] = [0x3a5a8a, 0x8a3a3a, 0x3a7a4a, 0xd0d0c8, 0x2a2a2e, 0xa07a3a, 0x6a4a8a, 0xc06a2a, 0x4a8a8a, 0xb8b060];
const PANTS: [u32; 5] = [0x2a3448, 0x3a3a3a, 0x5a4a3a, 0x1e1e22, 0x6a6a70];

impl Person {
    pub fn new(role: Role, x: f32, y: f32, rng: &mut Rng, id: u32) -> Person {
        let female = rng.chance(0.45);
        let scale = rng.range(0.92, 1.06) * if female { 0.95 } else { 1.0 };
        let (shirt, pants, hp) = match role {
            Role::Civ => (*rng.pick(&SHIRTS), *rng.pick(&PANTS), 40.0),
            Role::Believer => (0xd8d4c8, 0xc8c4b8, 40.0),
            Role::Police => (0x1c2638, 0x1c2230, 60.0),
            Role::Armed => (0x16181e, 0x1a1c22, 85.0),
            Role::Soldier | Role::Rocket => (0x4a5236, 0x3e442e, 100.0),
            Role::Netter | Role::Sonic => (0x24262c, 0x1c1e22, 130.0),
        };
        let body = Body::new(vec2(x, y), scale);
        Person {
            role,
            alive: true,
            ragdoll: false,
            gone: false,
            hp,
            max_hp: hp,
            x,
            y,
            vx: 0.0,
            facing: if rng.chance(0.5) { 1.0 } else { -1.0 },
            phase: rng.f() * 6.0,
            act: Act::Idle,
            t: rng.range(0.5, 3.0),
            target: x,
            xmin: 0.0,
            xmax: 1e9,
            indoors: false,
            fear: 0.0,
            danger: Vec2::ZERO,
            stare_t: 0.0,
            called: false,
            cool: rng.range(0.5, 1.5),
            ammo: 8,
            body,
            bleed: 0.0,
            headless: false,
            female,
            skin: *rng.pick(&SKINS),
            hair: *rng.pick(&HAIRS),
            shirt,
            pants,
            hairstyle: rng.int(0, 4) as u8,
            held: false,
            thrown: 0.0,
            pierced: 0,
            how: How::Other,
            down_t: 0.0,
            by_player: false,
            burning: 0.0,
            counted: false,
            seen_kill: false,
            film_k: rng.f(),
            id,
            disarmed: false,
            wet: 0.0,
            blood: 100.0,
            broken: 0,
            hurt_k: 0.0,
            char_k: 0.0,
            crawl_t: 0.0,
            morale: match role {
                Role::Soldier => 1.2,
                Role::Rocket => 1.1,
                Role::Armed => 1.0,
                Role::Police => 0.8,
                Role::Netter | Role::Sonic => 1.5,
                _ => 1.0,
            },
            faking: false,
            footage: 0.0,
            posted: false,
            reaching: false,
            gave_up: false,
            sidearm: false,
            fetch: None,
            pin: None,
            skewer: 0,
            numb: false,
            side: 0,
            kit: 0,
            fight: None,
            ride: None,
            dress: Default::default(),
            part: None,
            climbing: false,
            rope: None,
            job: None,
            beat: None,
        }
    }

    pub fn chest(&self) -> Vec2 {
        if self.ragdoll {
            self.body.p[CHEST]
        } else {
            vec2(self.x, self.y - 20.0 * self.body.scale)
        }
    }
    pub fn head(&self) -> Vec2 {
        self.body.p[HEAD]
    }
    pub fn standing(&self) -> bool {
        self.alive && !self.ragdoll && !self.gone
    }
    pub fn weapon(&self) -> Option<Weapon> {
        if self.disarmed || self.broken & 12 != 0 {
            return None;
        }
        if self.sidearm {
            return Some(Weapon::Pistol);
        }
        match self.role {
            Role::Police => Some(Weapon::Pistol),
            Role::Armed | Role::Soldier => Some(Weapon::Rifle),
            Role::Rocket => Some(Weapon::Rocket),
            Role::Netter => Some(Weapon::Net),
            Role::Sonic => Some(Weapon::Sonic),
            _ => None,
        }
    }
}

/// What the people need to know about the rest of the game this tick.
pub struct Ctx {
    pub player: Vec2,
    pub player_vel: Vec2,
    /// The player looks like what they are (not disguised).
    pub monster: bool,
    /// The forces should treat the player as a target (the monster, or a gunman they know about).
    pub hostile: bool,
    /// Where the forces think the player is.
    pub target: Option<Vec2>,
    pub cam_x: f32,
    pub dt: f32,
    /// A thrall is the only one who can be hit (single-target blows).
    pub hold_fire: bool,
    /// Where the road ends (no repairs past it).
    pub road: f32,
    /// Which way you're facing (a fake surrender waits for your back).
    pub player_facing: f32,
    /// The lights are out (0-1): nobody sees far.
    pub dark: f32,
}

thread_local! {
    static ROAD_END: std::cell::Cell<f32> = std::cell::Cell::new(f32::MAX);
}

/// The nearest hole in the road surface, or rubble heaped on it, within `r` of `x`.
pub fn road_damage(w: &World, x: f32, r: f32) -> Option<f32> {
    let end = ROAD_END.with(|c| c.get()).min(w.w as f32 - 8.0);
    let mut best: Option<f32> = None;
    let mut xx = (x - r).max(8.0) as i32;
    while (xx as f32) < (x + r).min(end) {
        let gy = w.street_at(xx as f32) as i32;
        let hole = !w.body_blocked(xx, gy) && !w.body_blocked(xx, gy + 1);
        let heap = matches!(w.get(xx, gy - 3), RUBBLE | BRICK_RUBBLE | SPLINTERS | ASH | GORE | SPOIL) && matches!(w.get(xx, gy - 1), RUBBLE | BRICK_RUBBLE | SPLINTERS | ASH | GORE | SPOIL);
        if (hole || heap) && best.map(|b| (xx as f32 - x).abs() < (b - x).abs()).unwrap_or(true) {
            best = Some(xx as f32);
        }
        xx += 4;
    }
    best
}

/// Plate the road over a hole near `x` and shovel rubble off it. Returns cells changed.
pub fn mend_road(w: &mut World, x: f32) -> u32 {
    let mut n = 0;
    for xx in (x as i32 - 40)..(x as i32 + 40) {
        let gy = w.street_at(xx as f32) as i32;
        if !w.inb(xx, gy) {
            continue;
        }
        for y in gy..gy + 3 {
            let m = w.get(xx, y);
            if (!blocks_walk(m) || kind(m) == Kind::Powder) && m != GASPIPE {
                w.set(xx, y, PLATE);
                n += 1;
            }
        }
        for y in (gy - 40)..gy {
            if matches!(w.get(xx, y), RUBBLE | BRICK_RUBBLE | SPLINTERS | ASH | GORE | SPOIL) {
                w.set(xx, y, AIR);
                n += 1;
            }
        }
    }
    n
}

#[derive(Clone, Copy, Debug)]
pub enum PEvent {
    Shot { from: Vec2, dir: Vec2, weapon: Weapon },
    /// A witness got through on the phone.
    Called { at: Vec2, sev: f32 },
    Killed { role: Role, by_player: bool, at: Vec2, how: How },
    /// An officer saw the player.
    Spotted { at: Vec2 },
    /// A thrown body went through its `n`th wall.
    Through { at: Vec2, n: u8 },
    /// A gun hit the ground (a broken arm let it go).
    Dropped { at: Vec2, weapon: Weapon },
    /// Someone's nerve broke: they've surrendered.
    Surrendered { at: Vec2 },
    /// A fake surrender, going for the gun behind their back.
    Reaching { at: Vec2 },
    /// Caught at it: the hand comes back up.
    Caught { at: Vec2 },
    /// A fake surrender, turning on you.
    Betrayed { at: Vec2 },
    /// A clip of you went up online.
    Posted { at: Vec2, id: u32 },
    /// Someone filming you died before it went up.
    Deleted { at: Vec2 },
    /// A brawler's fist (or worse) reaching you.
    Blow { at: Vec2, dir: f32, dmg: f32 },
}

pub struct People {
    pub list: Vec<Person>,
    pub limbs: Vec<Limb>,
    pub rng: Rng,
    impacts: Vec<Impact>,
    next_id: u32,
    /// What's doing the hurting right now (set by the game around each source of harm).
    pub method: How,
    /// Limbs lost this tick by people who lived: (where, one of the forces).
    pub maimed: Vec<(Vec2, bool)>,
}

impl People {
    pub fn new(seed: u64) -> People {
        People { list: Vec::new(), limbs: Vec::new(), rng: Rng::new(seed ^ 0xBEEF), impacts: Vec::new(), next_id: 1, method: How::Other, maimed: Vec::new() }
    }

    pub fn spawn(&mut self, role: Role, x: f32, y: f32) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        let p = Person::new(role, x, y, &mut self.rng, id);
        self.list.push(p);
        self.list.len() - 1
    }

    pub fn alive_count(&self, f: impl Fn(&Person) -> bool) -> usize {
        self.list.iter().filter(|p| p.alive && !p.gone && f(p)).count()
    }

    /// Frighten everyone who can see or hear `at`.
    pub fn alarm(&mut self, w: &World, at: Vec2, radius: f32, amount: f32) {
        for p in self.list.iter_mut() {
            if !p.alive || p.ragdoll || p.role.is_force() || p.role == Role::Believer {
                continue;
            }
            let c = p.chest();
            let d = (c - at).length();
            if d > radius {
                continue;
            }
            let heard = d < radius * 0.3;
            if heard || w.line_of_sight(c + vec2(0.0, -8.0), at) {
                p.fear = (p.fear + amount * (1.0 - d / radius * 0.5)).min(3.0);
                p.danger = at;
            }
        }
    }

    /// Something terrible happened at `at`: forces within `r` who can see it lose nerve.
    pub fn shake_morale(&mut self, at: Vec2, r: f32, amount: f32, w: &World) {
        for p in self.list.iter_mut() {
            if !p.alive || p.ragdoll || p.gone || !p.role.is_force() {
                continue;
            }
            let d = (p.chest() - at).length();
            if d < r && w.line_of_sight(p.head(), at - vec2(0.0, 6.0)) {
                p.morale -= amount * (1.0 - 0.4 * d / r);
            }
        }
    }

    /// Run through by a thrown post: dead on it, whole, and carried along by it.
    pub fn impale(&mut self, i: usize, at: Vec2, dir: Vec2, post: u32, w: &mut World, cues: &mut Vec<Cue>) {
        let p = &mut self.list[i];
        if p.alive {
            p.how = How::Impaled;
            p.by_player = true;
            p.alive = false;
            p.hp = 0.0;
            cues.push(Cue::Death(at, p.female));
        }
        p.ragdoll = true;
        p.down_t = 0.0;
        p.bleed = 14.0;
        p.skewer = post;
        p.pin = Some(p.body.p[CHEST]);
        p.body.asleep = false;
        w.spray_blood(at, dir, 40, 380.0);
        w.spray_blood(at, -dir, 14, 180.0);
        cues.push(Cue::Splat(at));
    }

    /// Hit someone. `imp` is an impulse (cells/s). Returns (killed now, burst).
    pub fn hurt(&mut self, i: usize, at: Vec2, imp: Vec2, dmg: f32, w: &mut World, cues: &mut Vec<Cue>, by_player: bool) -> (bool, bool) {
        let rng = &mut self.rng;
        let p = &mut self.list[i];
        if p.gone {
            return (false, false);
        }
        if p.alive && dmg <= 90.0 && !p.body.attached(p.body.nearest(at)) {
            // Only the arm they've already lost.
            p.body.push(at, imp, 8.0);
            return (false, false);
        }
        let was_alive = p.alive;
        // A blow to an arm or a leg wrecks the limb, not the life: they live to bleed. Past 90 it
        // isn't the limb that's taking it.
        let limb = limb_bit(p.body.nearest_bone(at)) != 0 && dmg <= 90.0;
        p.hp -= if limb { dmg * 0.35 } else { dmg };
        if dmg > 0.0 {
            p.how = if p.act == Act::Surrender && p.alive { How::Execution } else { self.method };
            p.morale -= dmg / 90.0;
        }
        if by_player {
            p.by_player = true;
        }
        if !p.ragdoll && (imp.length() > 160.0 || p.hp <= 0.0) {
            p.ragdoll = true;
            p.down_t = 0.0;
            // Keep the walking velocity.
            let v = vec2(p.vx, 0.0);
            for k in 0..p.body.p.len() {
                p.body.o[k] = p.body.p[k] - v * crate::DT;
            }
        }
        p.body.push(at, imp, 14.0 * p.body.scale);
        let bone = p.body.nearest_bone(at);
        let mut burst = false;
        let dir = imp.normalize_or(vec2(0.0, -1.0));
        if dmg > 150.0 || (dmg > 90.0 && imp.length() > 1600.0) {
            // Burst.
            burst = true;
            let c = p.body.center();
            w.gibs(c, imp * 0.5, 26, p.skin);
            w.spray_blood(c, dir, 60, 320.0);
            w.spray_blood(c, -dir, 20, 160.0);
            w.splat(c, 9.0, 160);
            // Torn to pieces, not vaporised: every limb goes its own way, sometimes the trunk splits,
            // and the pieces land and bleed. Only a truly huge hit leaves nothing but the spray.
            if dmg > 600.0 {
                p.gone = true;
            } else {
                p.headless = true;
                let mut bones = vec![0usize, 3, 5, 7, 9, 4, 6, 8, 10];
                if rng.chance(0.5) {
                    bones.push(2);
                }
                for b in bones {
                    if p.body.sever(b) {
                        let (k, ch) = p.body.ends[b];
                        let v = imp * (0.35 + rng.f() * 0.35) + vec2(rng.sym() * 380.0, -rng.f() * 380.0);
                        p.body.o[ch] = p.body.p[ch] - v * crate::DT;
                        p.body.o[k] = p.body.p[k] - v * 0.9 * crate::DT;
                    }
                }
                p.bleed = 12.0;
                p.ragdoll = true;
            }
            p.alive = false;
            p.hp = p.hp.min(0.0);
            cues.push(Cue::Splat(c));
        } else if dmg > 32.0 {
            if bone == 0 && dmg > 60.0 && !p.headless {
                // The head goes.
                p.headless = true;
                let h = p.body.p[HEAD];
                w.gibs(h, imp * 0.6, 10, p.skin);
                w.spray_blood(h, dir, 30, 260.0);
                w.splat(h, 5.0, 150);
                p.body.sever(0);
                p.hp = -1.0;
                p.bleed = 6.0;
                cues.push(Cue::Splat(h));
            } else if bone != 1 && rng.chance(((dmg - 32.0) / 70.0).min(0.85)) {
                if p.body.sever(bone) {
                    let (a, c) = p.body.ends[bone];
                    let at = p.body.p[a];
                    w.spray_blood(at, dir, 24, 220.0);
                    p.bleed = p.bleed.max(5.0);
                    if limb {
                        // The blow leaves with the limb. The rest of them drops where it stood,
                        // rather than being thrown into the next wall with it.
                        for k in 0..p.body.p.len() {
                            p.body.o[k] = p.body.p[k] - (p.body.p[k] - p.body.o[k]) * 0.35;
                        }
                    }
                    p.body.push(p.body.p[c], imp * 0.6, 6.0);
                    cues.push(Cue::Sever(at));
                    if bone == 2 {
                        p.hp = -1.0;
                    } else if p.hp > 0.0 {
                        self.maimed.push((at, p.role.is_force()));
                    }
                }
            } else {
                cues.push(Cue::Bone(at));
            }
            w.spray_blood(at, dir, (dmg / 4.0) as usize, 140.0 + dmg);
            p.bleed = p.bleed.max(2.0);
        } else if dmg > 6.0 {
            w.spray_blood(at, dir, (dmg / 3.0) as usize + 2, 120.0);
            p.bleed = p.bleed.max(0.8);
        }
        // Survivable blows leave their mark: bruises and blood, and limbs that snap.
        if !burst && p.alive && dmg > 0.0 {
            p.hurt_k = (p.hurt_k + dmg / 70.0).min(1.0);
            p.blood -= dmg * 0.15;
            let bit = limb_bit(bone);
            if bit != 0 && p.broken & bit == 0 && dmg > 14.0 && imp.length() > 260.0 && rng.chance((dmg / 70.0).min(0.55)) {
                p.broken |= bit;
                cues.push(Cue::Bone(at));
            }
        }
        let killed = was_alive && p.hp <= 0.0;
        if killed {
            p.alive = false;
            if !burst && !p.headless {
                cues.push(Cue::Death(at, p.female));
            }
        } else if p.alive && dmg > 4.0 {
            cues.push(Cue::Pain(at, p.female));
            p.fear = 3.0;
        }
        (killed, burst)
    }

    pub fn step(&mut self, w: &mut World, ctx: &Ctx, cues: &mut Vec<Cue>, out: &mut Vec<PEvent>) {
        if !ctx.road.is_nan() {
            ROAD_END.with(|r| r.set(ctx.road));
        }
        let dt = ctx.dt;
        let n = self.list.len();
        for i in 0..n {
            if self.list[i].gone {
                // Burst: still counts as a death.
                let p = &mut self.list[i];
                if !p.counted {
                    p.counted = true;
                    out.push(PEvent::Killed { role: p.role, by_player: p.by_player, at: p.body.center(), how: p.how });
                }
                continue;
            }
            let near = (self.list[i].x - ctx.cam_x).abs() < 1000.0 || (self.list[i].body.p[CHEST].x - ctx.cam_x).abs() < 1000.0;
            if !near && !self.list[i].ragdoll {
                continue;
            }
            // Bleeding: stumps don't stop, other wounds slow and close. Blood runs out, and with
            // it consciousness, then life.
            let stumps = self.list[i].body.cut.iter().skip(1).filter(|c| **c).count();
            if stumps > 0 && self.list[i].blood > 0.0 {
                self.list[i].bleed = self.list[i].bleed.max(0.5);
            }
            if self.list[i].bleed > 0.0 {
                let p = &mut self.list[i];
                p.bleed -= dt;
                if p.alive {
                    let rate = if stumps > 0 { 2.5 + 2.0 * stumps as f32 } else { 1.0 + p.bleed.min(6.0) * 0.6 };
                    p.blood -= rate * dt;
                    if p.blood < 22.0 && !p.ragdoll {
                        // Out cold where they stand.
                        p.ragdoll = true;
                        p.down_t = 0.0;
                    }
                    if p.blood <= 0.0 {
                        p.blood = 0.0;
                        p.alive = false;
                        p.hp = p.hp.min(0.0);
                    }
                }
                if self.rng.chance(0.5) {
                    let p = &self.list[i];
                    // From the stumps first.
                    let mut from = p.body.p[CHEST];
                    let mut dir = vec2(0.0, -1.0);
                    for b in 0..11 {
                        if p.body.cut[b] {
                            let (k, c) = p.body.ends[b];
                            let (a0, _) = BONES[b];
                            from = if self.rng.chance(0.5) { p.body.p[k] } else { p.body.p[a0] };
                            dir = (p.body.p[k] - p.body.p[c]).normalize_or(vec2(0.0, -1.0));
                            break;
                        }
                    }
                    let k = (p.bleed / 4.0).min(1.0);
                    w.spray_blood(from, dir, 1 + (k * 2.0) as usize, 60.0 + 120.0 * k);
                }
            }
            // A broken arm lets the gun go.
            {
                let p = &mut self.list[i];
                if p.alive && p.broken & 12 != 0 && !p.disarmed {
                    let gun = match p.role {
                        _ if p.sidearm => Some(Weapon::Pistol),
                        Role::Police => Some(Weapon::Pistol),
                        Role::Armed | Role::Soldier => Some(Weapon::Rifle),
                        _ => None,
                    };
                    p.disarmed = true;
                    if let Some(weapon) = gun {
                        out.push(PEvent::Dropped { at: p.body.p[RHAND], weapon });
                    }
                }
            }
            // Fire catches whoever stands in it; the burning carry it with them.
            {
                let p = &self.list[i];
                let (fx, fy, cy) = (p.x as i32, p.y as i32 - 2, p.chest().y as i32);
                if !p.gone && (w.get(fx, fy) == FIRE || w.get(fx, cy) == FIRE) {
                    self.list[i].burning = self.list[i].burning.max(3.0);
                }
            }
            // Water at the feet or chest, or rain on the open street, soaks them; fire dries them.
            {
                let p = &self.list[i];
                let (fx, fy, cy) = (p.x as i32, p.y as i32 - 2, p.chest().y as i32);
                let soaked = w.get(fx, fy) == WATER || w.get(fx, cy) == WATER || (w.rain > 0.3 && !w.indoors_at(fx, cy));
                let p = &mut self.list[i];
                if soaked {
                    p.wet = p.wet.max(4.0);
                    p.burning = 0.0;
                } else {
                    p.wet = (p.wet - dt).max(0.0);
                }
            }
            if self.list[i].burning > 0.0 && self.rng.chance(0.04) {
                let c = self.list[i].chest();
                w.ignite(c.x as i32, c.y as i32, 2);
            }
            if self.list[i].burning > 0.0 {
                let p = &mut self.list[i];
                p.char_k = (p.char_k + dt * 0.18).min(1.0);
                p.burning -= dt;
                if p.alive {
                    p.hp -= dt * 14.0;
                    p.fear = 3.0;
                    if p.hp <= 0.0 {
                        p.alive = false;
                        cues.push(Cue::Death(p.chest(), p.female));
                    }
                }
            }
            if self.step_rope(i, dt) {
                continue;
            }
            if self.list[i].ragdoll {
                self.step_ragdoll(i, w, ctx, cues, out);
            } else if self.list[i].alive {
                if self.list[i].held {
                    continue;
                }
                if self.list[i].fight.is_some() && self.list[i].ride.is_none() {
                    self.step_brawler(i, w, ctx, cues, out);
                } else {
                    self.step_alive(i, w, ctx, cues, out);
                }
            }
            let p = &mut self.list[i];
            if !p.alive && !p.counted {
                p.counted = true;
                out.push(PEvent::Killed { role: p.role, by_player: p.by_player, at: p.body.p[CHEST], how: p.how });
                if p.footage > 0.8 && !p.posted {
                    out.push(PEvent::Deleted { at: p.body.p[CHEST] });
                }
            }
        }
        self.pile(w);
        for l in self.limbs.iter_mut() {
            l.step(w, dt);
        }
        // Thrown bodies bowl others over.
        for i in 0..n {
            if self.list[i].thrown <= 0.0 || self.list[i].gone {
                continue;
            }
            self.list[i].thrown -= dt;
            let c = self.list[i].body.p[CHEST];
            let v = self.list[i].body.vel(CHEST);
            if v.length() < 250.0 {
                continue;
            }
            for j in 0..n {
                if i == j || self.list[j].gone || self.list[j].held || self.list[j].side != 0 && self.list[j].thrown > 0.25 {
                    continue;
                }
                let cj = self.list[j].chest();
                if (cj - c).length() < 13.0 {
                    let dmg = v.length() * 0.05;
                    let was = self.method;
                    self.method = How::Throw;
                    let by = self.list[i].by_player;
                    let (_k, _b) = self.hurt(j, cj, v * 0.7, dmg, w, cues, by);
                    self.method = was;
                    self.list[j].thrown = 0.4;
                    let vi = v * 0.6;
                    self.list[i].body.push(c, -vi * 0.3, 30.0);
                    cues.push(Cue::Smash(cj, 0.4));
                }
            }
        }
    }

    /// Limp bodies rest on each other: a point sinking into another body's bone from above is
    /// lifted back onto it, so the dead stack into heaps instead of sharing the same cells.
    fn pile(&mut self, w: &World) {
        let mut limp: Vec<(f32, usize)> = (0..self.list.len())
            .filter(|&i| {
                let p = &self.list[i];
                p.ragdoll && !p.gone && !p.held
            })
            .map(|i| (self.list[i].body.p[CHEST].x, i))
            .collect();
        if limp.len() < 2 {
            return;
        }
        // Sorted by x, each body looks only at its near neighbours (at most 6), so a big heap
        // costs about as much per body as a small one.
        limp.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut other: Vec<(Vec2, Vec2, f32)> = Vec::with_capacity(16);
        for (li, &(xi, i)) in limp.iter().enumerate() {
            if self.list[i].body.asleep {
                continue;
            }
            let ci = self.list[i].body.p[CHEST];
            let lo = limp[..li].iter().rposition(|e| e.0 < xi - 40.0).map(|p| p + 1).unwrap_or(0);
            let mut seen = 0;
            for &(xj, j) in limp[lo..].iter() {
                if xj > xi + 40.0 || seen >= 6 {
                    break;
                }
                if i == j || (self.list[j].body.p[CHEST] - ci).length() > 40.0 {
                    continue;
                }
                seen += 1;
                other.clear();
                let bj = &self.list[j].body;
                for (b, (a, c)) in bj.ends.iter().enumerate() {
                    other.push((bj.p[*a], bj.p[*c], crate::sim::body::THICK[b] * bj.scale + 0.6));
                }
                let bi = &mut self.list[i].body;
                let mut moved = 0.0f32;
                for k in 0..bi.p.len() {
                    let q = bi.p[k];
                    for (a, c, r) in other.iter() {
                        let ab = *c - *a;
                        let t = ((q - *a).dot(ab) / ab.length_squared().max(0.0001)).clamp(0.0, 1.0);
                        let near = *a + ab * t;
                        let d = q - near;
                        let dist = d.length();
                        // Only from above: a body never pushes the one below it into the ground.
                        if dist >= *r || q.y > near.y + 0.5 {
                            continue;
                        }
                        let nrm = if dist > 0.01 { d / dist } else { vec2(0.0, -1.0) };
                        let nrm = (nrm + vec2(0.0, -0.6)).normalize();
                        let to = near + nrm * *r;
                        if w.body_blocked(to.x as i32, to.y as i32) || w.raycast(q, to, false).is_some() {
                            // A ceiling: the heap stops there.
                            continue;
                        }
                        moved = moved.max((near + nrm * *r - q).length());
                        bi.p[k] = near + nrm * *r;
                        // Rest there: lose the fall, and most of the slide.
                        let v = bi.p[k] - bi.o[k];
                        bi.o[k] = bi.p[k] - vec2(v.x * 0.5, v.y.min(0.0) * 0.3);
                    }
                }
                // A real shove keeps it awake; settling corrections let it fall asleep on the heap.
                if moved > 0.6 {
                    bi.still_t = 0.0;
                }
            }
        }
    }

    fn step_ragdoll(&mut self, i: usize, w: &mut World, ctx: &Ctx, cues: &mut Vec<Cue>, _out: &mut Vec<PEvent>) {
        let dt = ctx.dt;
        self.impacts.clear();
        let mut imps = std::mem::take(&mut self.impacts);
        let pre;
        {
            let p = &mut self.list[i];
            if p.held {
                p.pin = None;
                p.skewer = 0;
                return;
            }
            // Hung on a post: until the post goes.
            if let (Some(at), 0) = (p.pin, p.skewer) {
                let there = (-5..=5).any(|dy| (-5..=5).any(|dx| w.get(at.x as i32 + dx, at.y as i32 + dy) == POST));
                if !there {
                    p.pin = None;
                }
            }
            pre = p.body.vel(CHEST);
            let gk = w.grav_at(p.body.p[CHEST].y);
            p.body.step(w, G_BODY * gk, dt, p.pin.map(|at| (CHEST, at)), &mut imps);
            p.down_t += dt;
            if p.pin.is_some() {
                // The post did the damage; the wall behind it doesn't get a turn.
                imps.clear();
            }
        }
        // Hard landings and wall slams.
        let mut best: Option<Impact> = None;
        for im in imps.iter() {
            if self.list[i].alive && !self.list[i].body.attached(im.point) {
                if im.speed > 560.0 {
                    w.splat(im.at, 3.0, 120);
                }
                continue;
            }
            if best.map(|b| im.speed > b.speed).unwrap_or(true) {
                best = Some(*im);
            }
        }
        if let Some(im) = best {
            // Land hard enough and whatever hit first snaps.
            if im.speed > 430.0 && self.list[i].alive {
                let p = &self.list[i];
                let bit = limb_bit(p.body.nearest_bone(im.at));
                let bit = if bit == 0 && im.dir.y > 0.5 { if self.rng.chance(0.5) { 1 } else { 2 } } else { bit };
                if bit != 0 && p.broken & bit == 0 && self.rng.chance(((im.speed - 430.0) / 500.0).min(0.7)) {
                    self.list[i].broken |= bit;
                    cues.push(Cue::Bone(im.at));
                }
            }
            if im.speed > 320.0 {
                let by = self.list[i].by_player;
                let dmg = (im.speed - 320.0) * 0.09;
                if im.speed > 560.0 {
                    w.crack(im.at, im.dir, im.speed * 0.25);
                    w.splat(im.at, 3.0 + im.speed / 160.0, 140);
                    cues.push(Cue::Slam(im.at));
                    let thrown = self.list[i].thrown > 0.0 && self.list[i].pierced < 4;
                    if im.speed > 760.0 || thrown && im.speed > 600.0 {
                        // Through the wall. A thrown body keeps most of its speed and goes on
                        // into the next one.
                        let r = (im.speed / 110.0).clamp(8.0, 14.0);
                        let n = w.blast(im.at.x + im.dir.x * 3.0, im.at.y + im.dir.y * 3.0, r, im.speed * 0.28, im.dir * im.speed * 0.3);
                        // Only sideways: a body thrown at the ground stops there.
                        if thrown && n > 0 && im.dir.x.abs() > im.dir.y.abs() {
                            let p = &mut self.list[i];
                            p.pierced += 1;
                            p.thrown = p.thrown.max(0.6);
                            for k in 0..p.body.p.len() {
                                p.body.o[k] = p.body.p[k] - pre * 0.8 * crate::DT;
                            }
                            _out.push(PEvent::Through { at: im.at, n: p.pierced });
                        }
                    }
                }
                let imp = -im.dir * im.speed * 0.1;
                let was = self.method;
                self.method = if im.speed > 560.0 { How::Wall } else if self.list[i].thrown > 0.0 { How::Throw } else { self.list[i].how };
                self.hurt(i, im.at, imp, dmg, w, cues, by);
                self.method = was;
            }
        }
        self.impacts = imps;
        // Get up, if they can: not out cold, not on two broken legs, nothing missing.
        let p = &mut self.list[i];
        let lame = if p.numb { p.body.cut[1..3].iter().any(|c| *c) || p.body.cut[3..5].contains(&true) && p.body.cut[5..7].contains(&true) } else { p.body.cut[1..7].iter().any(|c| *c) || p.broken & 3 == 3 };
        let awake = p.blood > 22.0;
        if p.alive && !p.gone && lame && awake && p.down_t > 1.2 && p.body.speed() < 70.0 {
            // Can't stand: drag themselves away from you on their elbows, leaving a smear.
            p.crawl_t -= dt;
            if p.crawl_t <= 0.0 {
                p.crawl_t = 0.55 + (p.id % 5) as f32 * 0.04;
                let away = if p.body.p[CHEST].x >= ctx.player.x { 1.0 } else { -1.0 };
                let c = p.body.p[CHEST];
                p.body.push(c, vec2(away * 150.0, -70.0), 9.0);
                let h = p.body.p[HEAD];
                p.body.push(h, vec2(away * 90.0, -40.0), 4.0);
                let pel = p.body.p[PELVIS];
                w.splat(pel + vec2(0.0, 2.0), 1.6, 120);
                if self.rng.chance(0.25) {
                    cues.push(Cue::Pain(c, p.female));
                }
            }
        }
        if p.alive && !p.gone && p.down_t > 1.4 && p.body.speed() < 25.0 {
            if !lame && awake && p.hp > p.max_hp * 0.2 {
                let c = p.body.p[PELVIS];
                if let Some(gy) = w.surface_below(c.x as i32, c.y as i32 - 4, 30) {
                    if !w.walk_blocked(c.x as i32, gy - 20) {
                        // An arm short: it stays on the ground.
                        for (up, fore) in [(7usize, 8usize), (9, 10), (3, 4), (5, 6)] {
                            let b = if p.body.cut[up] { up } else if p.body.cut[fore] { fore } else { continue };
                            if p.body.lost[b] {
                                continue;
                            }
                            let (k, joint) = p.body.ends[b];
                            let hand = p.body.ends[fore].1;
                            let (torn, joint) = (p.body.p[k], p.body.p[joint]);
                            let end = p.body.p[hand];
                            let whole = b == up;
                            p.body.lost[fore] = true;
                            p.body.lost[up] |= whole;
                            p.broken |= limb_bit(b);
                            let mid = if whole { joint } else { (torn + end) * 0.5 };
                            let pts = [torn, mid, end];
                            let len = if whole { [p.body.len[up], p.body.len[fore]] } else { [p.body.len[fore] * 0.5; 2] };
                            let sleeve = if p.hairstyle == 2 && p.role == Role::Civ && !whole { p.skin } else if up < 7 { p.pants } else { p.shirt };
                            self.limbs.push(Limb { p: pts, o: pts, len, scale: p.body.scale, sleeve, skin: p.skin, still: 0.0 });
                            if self.limbs.len() > 60 {
                                self.limbs.remove(0);
                            }
                        }
                        p.ragdoll = false;
                        p.x = c.x;
                        p.y = gy as f32;
                        p.vx = 0.0;
                        p.act = if p.role.is_force() { Act::Pursue } else { Act::GetUp };
                        p.t = 0.4;
                        p.fear = p.fear.max(2.0);
                        p.thrown = 0.0;
                    }
                }
            }
        }
    }

    fn step_alive(&mut self, i: usize, w: &mut World, ctx: &Ctx, cues: &mut Vec<Cue>, out: &mut Vec<PEvent>) {
        let dt = ctx.dt;
        let rng = &mut self.rng;
        let p = &mut self.list[i];
        p.t -= dt;
        p.cool -= dt;
        if p.ride.is_some() {
            p.step_ride(w, dt);
            return;
        }
        if p.act_out(w, ctx) {
            return;
        }
        let me = p.chest();
        let to_player = ctx.player - me;
        let pd = to_player.length();
        let sees = |w: &World| pd < 380.0 - 270.0 * ctx.dark && w.line_of_sight(me + vec2(0.0, -8.0), ctx.player);
        // Fear fades slowly.
        p.fear = (p.fear - dt * 0.05).max(0.0);
        let mut speed = 0.0;
        let mut pose = Pose::Stand;
        match p.role {
            Role::Civ | Role::Believer => {
                // Noticing the thing in the street.
                if ctx.monster && pd < 260.0 && p.act != Act::Flee && p.act != Act::Call && p.act != Act::Cower && sees(w) {
                    if p.role == Role::Believer {
                        if p.act != Act::Kneel {
                            p.act = Act::Kneel;
                            p.t = 6.0;
                        }
                    } else if p.fear < 0.6 && p.stare_t < 1.0 {
                        p.stare_t += dt;
                        if p.act != Act::Stare && p.act != Act::Film {
                            p.act = Act::Stare;
                            p.t = rng.range(0.6, 1.4);
                        }
                    }
                    if p.role == Role::Civ && pd < 70.0 {
                        p.fear = p.fear.max(1.2);
                        p.danger = ctx.player;
                    }
                }
                if p.role == Role::Civ && p.fear > 0.8 && !matches!(p.act, Act::Flee | Act::Call | Act::Cower | Act::GetUp | Act::Film) {
                    // Some phone it in, some film, most run.
                    if !p.called && !p.indoors && rng.chance(0.35) {
                        p.act = Act::Call;
                        p.t = 2.6 + rng.f() * 1.2;
                    } else if p.film_k < 0.18 && pd > 90.0 {
                        p.act = Act::Film;
                        p.t = rng.range(3.0, 7.0);
                    } else {
                        p.act = Act::Flee;
                        p.t = rng.range(5.0, 9.0);
                        if rng.chance(0.5) {
                            cues.push(Cue::Scream(me, p.female));
                        }
                    }
                }
                match p.act {
                    Act::Idle | Act::Chat => {
                        if p.t <= 0.0 {
                            p.act = Act::Walk;
                            let span = if p.indoors { p.xmax - p.xmin } else { 300.0 };
                            p.target = if p.indoors { rng.range(p.xmin, p.xmax) } else { p.x + rng.sym() * span };
                            p.t = 8.0;
                        }
                    }
                    Act::Phone => {
                        pose = Pose::Phone;
                        if p.t <= 0.0 {
                            p.act = Act::Idle;
                            p.t = rng.range(1.0, 3.0);
                        }
                    }
                    Act::Walk => {
                        if !w.stairs.is_empty() && !p.indoors && rng.chance(0.015) {
                            p.take_stairs(w);
                        }
                        let d = p.target - p.x;
                        if d.abs() < 4.0 || p.t <= 0.0 {
                            p.act = match rng.int(0, 4) {
                                0 => Act::Phone,
                                1 => Act::Chat,
                                _ => Act::Idle,
                            };
                            p.t = rng.range(1.5, 5.0);
                        } else {
                            p.facing = d.signum();
                            speed = 34.0;
                            pose = Pose::Walk;
                        }
                    }
                    Act::Stare => {
                        p.facing = to_player.x.signum();
                        if p.t <= 0.0 {
                            if p.film_k < 0.45 {
                                p.act = Act::Film;
                                p.t = rng.range(3.0, 8.0);
                            } else {
                                p.act = Act::Walk;
                                p.target = p.x - to_player.x.signum() * 160.0;
                                p.t = 6.0;
                                p.fear = p.fear.max(0.4);
                            }
                        }
                    }
                    Act::Film => {
                        p.facing = (p.danger.x - p.x).signum();
                        if ctx.monster {
                            p.facing = to_player.x.signum();
                            // Getting it all.
                            if sees(w) {
                                p.footage += dt;
                                if p.footage >= CLIP_SECS && !p.posted {
                                    p.posted = true;
                                    out.push(PEvent::Posted { at: me, id: p.id });
                                }
                            }
                        }
                        pose = Pose::Film;
                        if p.t <= 0.0 || pd < 60.0 {
                            p.act = Act::Flee;
                            p.t = 6.0;
                        }
                    }
                    Act::Call => {
                        pose = Pose::Phone;
                        p.facing = -(p.danger.x - p.x).signum();
                        if p.t <= 0.0 {
                            p.called = true;
                            out.push(PEvent::Called { at: p.danger, sev: p.fear });
                            p.act = Act::Flee;
                            p.t = 6.0;
                        }
                    }
                    Act::Flee => {
                        let away = if (p.danger.x - p.x).abs() < 1.0 { -p.facing } else { -(p.danger.x - p.x).signum() };
                        p.facing = away;
                        speed = 96.0;
                        pose = Pose::Panic;
                        if !w.stairs.is_empty() && p.id % 3 != 0 {
                            p.flee_stairs(w);
                        }
                        if p.t <= 0.0 {
                            if (p.danger - me).length() > 300.0 {
                                p.act = Act::Walk;
                                p.target = p.x + away * 200.0;
                                p.t = 8.0;
                                p.fear *= 0.5;
                            } else {
                                p.t = 3.0;
                            }
                        }
                    }
                    Act::Cower => {
                        pose = Pose::Cower;
                        if p.t <= 0.0 {
                            p.act = if p.fear > 1.0 { Act::Flee } else { Act::Idle };
                            p.t = 4.0;
                        }
                    }
                    Act::Kneel => {
                        pose = Pose::Kneel;
                        p.facing = to_player.x.signum();
                        if p.t <= 0.0 && !(ctx.monster && pd < 260.0) {
                            p.act = Act::Idle;
                            p.t = 2.0;
                        }
                    }
                    Act::GetUp => {
                        pose = Pose::Cower;
                        if p.t <= 0.0 {
                            p.act = if p.fear > 0.5 && p.role == Role::Civ { Act::Flee } else { Act::Idle };
                            p.t = 5.0;
                        }
                    }
                    _ => {
                        p.act = Act::Idle;
                    }
                }
            }
            _ => {
                // Forces. Nerve first: once it breaks they run, or kneel and beg.
                let base = match p.role {
                    Role::Soldier => 1.2,
                    Role::Police => 0.8,
                    Role::Netter | Role::Sonic => 1.5,
                    _ => 1.0,
                };
                if p.act != Act::Surrender {
                    p.morale = (p.morale + dt * 0.025).min(base);
                }
                if p.morale <= 0.0 && !matches!(p.act, Act::Surrender | Act::Flee) {
                    if p.role.is_hunter() || rng.chance(0.25) {
                        p.act = Act::Flee;
                        p.t = 8.0;
                        p.facing = -to_player.x.signum();
                        cues.push(Cue::Scream(me, p.female));
                    } else {
                        p.act = Act::Surrender;
                        p.t = 25.0;
                        // Only with a gun to fake about, a hand to draw it, and only once.
                        p.faking = !p.gave_up
                            && !p.disarmed
                            && rng.chance(match p.role {
                                Role::Police => 0.08,
                                _ => 0.2,
                            });
                        p.gave_up = true;
                        p.reaching = false;
                        let gun = p.weapon().filter(|g| matches!(g, Weapon::Pistol | Weapon::Rifle));
                        if let Some(weapon) = gun {
                            out.push(PEvent::Dropped { at: p.body.p[RHAND], weapon });
                        }
                        // They've all put the gun down. The fakes have another under the vest.
                        p.disarmed = true;
                        p.facing = to_player.x.signum();
                        out.push(PEvent::Surrendered { at: me });
                        cues.push(Cue::Pain(me, p.female));
                    }
                }
                if p.act == Act::Surrender {
                    p.vx = 0.0;
                    let back_turned = ctx.player_facing * (p.x - ctx.player.x) < 0.0;
                    if p.faking && p.broken & 12 != 0 {
                        // No hand to draw it with.
                        p.faking = false;
                        p.reaching = false;
                    }
                    if p.faking && !p.reaching && pd < 220.0 && back_turned {
                        // Your back. The hand goes down.
                        p.reaching = true;
                        p.t = 0.75;
                        out.push(PEvent::Reaching { at: me });
                    } else if p.reaching && !back_turned {
                        // You looked. The hand comes back up.
                        p.reaching = false;
                        p.t = 25.0;
                        out.push(PEvent::Caught { at: me });
                    }
                    if p.t <= 0.0 {
                        if p.reaching {
                            p.faking = false;
                            p.reaching = false;
                            p.disarmed = false;
                            p.sidearm = true;
                            p.ammo = 8;
                            p.morale = 0.6;
                            p.act = Act::Shoot;
                            p.cool = 0.0;
                            p.facing = to_player.x.signum();
                            out.push(PEvent::Betrayed { at: me });
                        } else if pd > 420.0 && !p.faking {
                            p.act = Act::Flee;
                            p.t = 8.0;
                            p.facing = -to_player.x.signum();
                        } else {
                            p.t = 3.0;
                        }
                    }
                    let breathe = (p.phase * 0.3 + p.id as f32).sin() * 0.5;
                    p.phase += dt * 2.0;
                    let args = PoseArgs { root: vec2(p.x, p.y), facing: p.facing, phase: p.phase, pose: if p.reaching { Pose::Reach } else { Pose::Surrender }, aim: vec2(p.facing, 0.0), breathe };
                    p.body.pose(&args, Vec2::ZERO, false);
                    return;
                }
                let seen = ctx.hostile && sees(w) && !p.disarmed;
                if seen {
                    out.push(PEvent::Spotted { at: ctx.player });
                }
                if p.fear > 2.6 && !matches!(p.act, Act::Flee | Act::Surrender) && rng.chance(0.003) {
                    p.act = Act::Flee;
                    p.t = 5.0;
                    cues.push(Cue::Scream(me, p.female));
                }
                // Police between fights mend the road: find a hole, walk to it, plate it.
                if p.role == Role::Police && !seen && !p.disarmed && matches!(p.act, Act::Pursue) && ctx.target.map(|t| (t.x - p.x).abs() > 420.0).unwrap_or(true) {
                    if p.job.is_none() && p.cool <= 0.0 && (p.y - w.road_y as f32).abs() < 40.0 {
                        p.cool = 1.0;
                        p.job = road_damage(w, p.x, 260.0);
                    }
                    if let Some(jx) = p.job {
                        let d = jx - p.x;
                        if d.abs() < 14.0 {
                            p.act = Act::Repair;
                            p.t = 1.6;
                        } else {
                            p.facing = d.signum();
                            speed = 70.0;
                            pose = Pose::Run;
                        }
                    }
                }
                match p.act {
                    Act::Repair => {
                        pose = Pose::Cower;
                        if p.t <= 0.0 {
                            if let Some(jx) = p.job.take() {
                                if mend_road(w, jx) > 0 {
                                    cues.push(Cue::CarHit(vec2(jx, w.street_at(jx))));
                                }
                            }
                            p.act = Act::Pursue;
                            p.cool = 0.5;
                        }
                        if seen {
                            p.job = None;
                            p.act = Act::Pursue;
                        }
                    }
                    Act::Flee => {
                        speed = 100.0;
                        pose = Pose::Panic;
                        p.facing = -to_player.x.signum();
                        if p.t <= 0.0 {
                            p.fear = 1.0;
                            p.act = Act::Pursue;
                        }
                    }
                    Act::Reload => {
                        pose = Pose::Stand;
                        if p.t <= 0.0 {
                            p.ammo = match p.role {
                                Role::Police => 8,
                                Role::Rocket => 1,
                                _ => 24,
                            };
                            p.act = Act::Pursue;
                        }
                    }
                    Act::Shoot if seen => {
                        p.facing = to_player.x.signum();
                        pose = Pose::Aim;
                        let range = match p.role {
                            Role::Police => 200.0,
                            Role::Rocket => 300.0,
                            Role::Netter => 220.0,
                            Role::Sonic => 150.0,
                            _ => 260.0,
                        };
                        if pd < 80.0 {
                            // Too close: back off.
                            speed = -70.0;
                            pose = Pose::Run;
                        } else if pd > range + 60.0 {
                            speed = 70.0;
                            pose = Pose::Run;
                        }
                        if p.cool <= 0.0 && !ctx.hold_fire {
                            let wpn = p.weapon().unwrap();
                            let (cool, spread) = match wpn {
                                Weapon::Pistol => (rng.range(0.45, 0.9), 0.08),
                                Weapon::Rifle => (if p.ammo % 3 == 0 { rng.range(0.5, 0.9) } else { 0.09 }, 0.06),
                                Weapon::Rocket => (3.0, 0.03),
                                Weapon::Net => (rng.range(2.6, 3.6), 0.04),
                                Weapon::Sonic => (rng.range(1.8, 2.6), 0.02),
                            };
                            let lead = ctx.player + ctx.player_vel * (pd / 1400.0) * 0.5;
                            let from = me + vec2(p.facing * 8.0, -4.0);
                            let a = (lead - from).normalize_or(vec2(p.facing, 0.0)).rotate(Vec2::from_angle(rng.sym() * spread));
                            out.push(PEvent::Shot { from, dir: a, weapon: wpn });
                            p.cool = cool;
                            p.ammo -= 1;
                            if p.ammo <= 0 {
                                p.act = Act::Reload;
                                p.t = if wpn == Weapon::Rocket { 3.5 } else { 1.6 };
                            }
                        }
                    }
                    _ => {
                        // Pursue: toward where they think you are.
                        let goal = if seen { Some(ctx.player) } else { ctx.target.map(|g| p.via_stairs(w, g)) };
                        if p.disarmed {
                            // Nothing to fight with: back to a gun if there's one to get to and
                            // you're not on top of it, or else away from you.
                            let gun = p.fetch.filter(|g| p.broken & 12 == 0 && (*g - ctx.player).length() > 50.0);
                            if let Some(g) = gun {
                                p.facing = if g.x >= p.x { 1.0 } else { -1.0 };
                                speed = 105.0;
                                pose = Pose::Run;
                            } else if ctx.hostile && pd < 380.0 {
                                p.facing = if to_player.x > 0.0 { -1.0 } else { 1.0 };
                                speed = 95.0;
                                pose = Pose::Panic;
                            }
                            p.act = Act::Pursue;
                        } else
                        if seen && pd < 320.0 {
                            p.act = Act::Shoot;
                            p.cool = p.cool.max(rng.range(0.2, 0.7));
                        } else if let Some(g) = goal {
                            let d = g.x - p.x;
                            if d.abs() > 40.0 {
                                p.facing = d.signum();
                                speed = 80.0;
                                pose = Pose::Run;
                            }
                        } else if let Some((a, b)) = p.beat {
                            p.facing = if p.x < a { 1.0 } else if p.x > b { -1.0 } else { p.facing };
                            speed = 32.0;
                            pose = Pose::Walk;
                        }
                        p.act = if p.act == Act::Shoot { Act::Shoot } else { Act::Pursue };
                    }
                }
            }
        }
        if matches!(p.act, Act::Shoot) && !(ctx.hostile && pd < 420.0 && !p.disarmed) {
            p.act = Act::Pursue;
        }
        // Move: a broken leg drags.
        let speed = if p.broken & 3 != 0 { speed * 0.42 } else { speed };
        let vx = speed * p.facing;
        p.vx += (vx - p.vx) * (dt * 10.0).min(1.0);
        let nx = p.x + p.vx * dt;
        let h = p.body.height();
        let ahead = (nx + p.facing * 3.0) as i32;
        let mut blocked = false;
        let mut step_up = 0;
        for yy in 1..(h as i32 - 2) {
            if w.walk_blocked(ahead, p.y as i32 - yy) {
                if yy <= 5 && step_up == 0 || yy <= 4 && step_up == yy - 1 && !w.land_h.is_empty() {
                    step_up = yy;
                } else {
                    blocked = true;
                    break;
                }
            }
        }
        // The forces climb rubble and walls up to about a storey: up the face, then over the lip.
        let was_climbing = p.climbing;
        p.climbing = false;
        let mut lip = false;
        if (blocked || was_climbing) && p.role.is_force() && speed.abs() > 0.0 && !p.indoors {
            let probe = (p.x + p.facing * 4.0) as i32;
            let here = p.x as i32;
            let hh = h as i32 - 2;
            let feet = p.y as i32;
            let free = |lift: i32| (1..hh).all(|k| !w.walk_blocked(probe, feet - lift - k));
            if was_climbing && free(0) {
                lip = true;
                blocked = false;
            } else if let Some(top) = (1..48).find(|yy| free(*yy)).filter(|top| (1..(*top + hh)).all(|k| !w.walk_blocked(here, feet - k))) {
                p.climbing = true;
                blocked = true;
                p.y -= (90.0 * dt).min(top as f32);
                pose = Pose::Run;
                p.phase += dt * 12.0;
            }
        }
        if p.indoors && (nx < p.xmin || nx > p.xmax) {
            blocked = true;
        }
        if blocked {
            p.vx = 0.0;
            if p.act == Act::Flee {
                if p.indoors {
                    p.act = Act::Cower;
                    p.t = 4.0;
                } else {
                    p.facing = -p.facing;
                }
            } else if p.act == Act::Walk {
                p.target = p.x;
            }
        } else {
            if step_up > 0 {
                p.y -= step_up as f32;
            }
            p.x = if lip { p.x + p.facing * 5.0 } else { nx };
        }
        // Ground.
        if !p.climbing && !w.walk_blocked(p.x as i32, p.y as i32) {
            if let Some(g) = w.surface_below(p.x as i32, p.y as i32, 5) {
                p.y = g as f32;
            } else {
                // Nothing underfoot: fall.
                p.ragdoll = true;
                p.down_t = 0.0;
                let v = vec2(p.vx, 0.0);
                for k in 0..p.body.p.len() {
                    p.body.o[k] = p.body.p[k] - v * crate::DT;
                }
                return;
            }
        }
        if w.walk_blocked(p.x as i32, p.y as i32 - 1) {
            for up in 1..10 {
                if !w.walk_blocked(p.x as i32, p.y as i32 - 1 - up) {
                    p.y -= up as f32;
                    break;
                }
            }
        }
        if speed.abs() > 0.0 {
            p.phase += dt * speed.abs() * 0.16;
        }
        let breathe = (p.phase * 0.3 + p.id as f32).sin() * 0.5;
        let aim = to_player.normalize_or(vec2(p.facing, 0.0));
        let args = PoseArgs { root: vec2(p.x, p.y), facing: p.facing, phase: p.phase, pose, aim, breathe };
        p.body.pose(&args, vec2(p.vx, 0.0), false);
    }
}
