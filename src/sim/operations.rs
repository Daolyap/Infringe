//! The war for Peyleofshire: each district's resistance, what the other side does about you between
//! descents, and the operations on offer (generated from a seed, out of the staged directives'
//! parts). The cases, marked men and opportunities you find on site are in `heist.rs`.

use super::conditions::Kind as Cond;
use super::directive::{Directive, Goal, StageDef};
use super::gen::District;
use super::heist::ExtraK;
use super::profile::Profile;
use super::rival::RKind;
use super::support::Call;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The county: take all eleven and the war's won. The sky hangs over it, and opens later.
pub const EARTH: [District; 11] = [District::High, District::Estate, District::Docks, District::Seafront, District::Civic, District::Works, District::Sprawl, District::Moor, District::Motorway, District::Metro, District::Prison];
pub const SKY: [District; 2] = [District::Orbit, District::Moon];
/// Districts held before the sky opens.
pub const SKY_AT: usize = 5;
/// Turns between a raid being planned and it landing.
pub const RAID_TURNS: u32 = 3;

/// What an operation is mostly about.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    Heist,
    Clearance,
    Tithe,
    Supe,
    Hold,
    Convoy,
    Dark,
    OnAir,
    Purge,
    Goliath,
    List,
    Vent,
    Crash,
}

impl Kind {
    pub const ALL: [Kind; 13] = [Kind::Heist, Kind::Clearance, Kind::Tithe, Kind::Supe, Kind::Hold, Kind::Convoy, Kind::Dark, Kind::OnAir, Kind::Purge, Kind::Goliath, Kind::List, Kind::Vent, Kind::Crash];

    pub fn id(self) -> &'static str {
        match self {
            Kind::Heist => "heist",
            Kind::Clearance => "clearance",
            Kind::Tithe => "tithe",
            Kind::Supe => "supe",
            Kind::Hold => "hold",
            Kind::Convoy => "convoy",
            Kind::Dark => "dark",
            Kind::OnAir => "onair",
            Kind::Purge => "purge",
            Kind::Goliath => "goliath",
            Kind::List => "list",
            Kind::Vent => "vent",
            Kind::Crash => "crash",
        }
    }

    /// What it is, in a word or two, for the cards.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Heist => "HEIST",
            Kind::Clearance => "DEMOLITION",
            Kind::Tithe => "HARVEST",
            Kind::Supe => "SUPE",
            Kind::Hold => "LAST STAND",
            Kind::Convoy => "INTERCEPTION",
            Kind::Dark => "SABOTAGE",
            Kind::OnAir => "BROADCAST",
            Kind::Purge => "DECON HUNT",
            Kind::Goliath => "GIANT",
            Kind::List => "MARKED MEN",
            Kind::Vent => "DECOMPRESSION",
            Kind::Crash => "AIR DISASTER",
        }
    }

    /// Whether there's what it takes to do it in a district.
    pub fn fits(self, d: District) -> bool {
        match self {
            Kind::Heist | Kind::Supe | Kind::Hold | Kind::Purge => true,
            Kind::Clearance => street(d) || matches!(d, District::Moon | District::Prison | District::Moor | District::Motorway),
            Kind::Tithe | Kind::List => !d.off_world(),
            Kind::Convoy => street(d) || matches!(d, District::Motorway | District::Moor),
            Kind::OnAir => !d.off_world() && d != District::Metro,
            // These want flat ground with nothing in the way.
            Kind::Dark | Kind::Goliath => street(d),
            Kind::Vent => d == District::Orbit,
            Kind::Crash => street(d) || d == District::Moon,
        }
    }
}

/// An ordinary flat street of buildings, with a road down the middle.
pub fn street(d: District) -> bool {
    matches!(d, District::High | District::Estate | District::Docks | District::Seafront | District::Civic | District::Works | District::Sprawl)
}

/// What a place is called in a headline.
pub fn short(d: District) -> &'static str {
    match d {
        District::High => "THE HIGH STREET",
        District::Estate => "THE ESTATE",
        District::Docks => "THE DOCKS",
        District::Seafront => "THE FRONT",
        District::Civic => "CANARY DWARF",
        District::Works => "THE GASWORKS",
        District::Sprawl => "GREATER PEYLE",
        District::Moor => "THE MOOR",
        District::Motorway => "THE ORBITAL",
        District::Metro => "THE UNDERGROUND",
        District::Prison => "DREADNOUGHT",
        District::Moon => "THE MOON",
        District::Orbit => "THE HALO",
    }
}

/// Who shares a border: what you hold spreads along these.
pub fn neighbours(d: District) -> &'static [District] {
    use District::*;
    match d {
        High => &[Estate, Motorway, Civic, Metro],
        Estate => &[Moor, Prison, High, Works],
        Docks => &[Civic, Seafront],
        Seafront => &[Docks, Sprawl],
        Civic => &[High, Motorway, Docks, Metro],
        Works => &[Estate, Sprawl],
        Sprawl => &[Works, Metro, Seafront],
        Moor => &[Prison, Estate, Motorway],
        Motorway => &[Moor, High, Civic],
        Metro => &[High, Civic, Sprawl],
        Prison => &[Moor, Estate],
        Moon | Orbit => &[],
    }
}

/// Whose district it is: the supe its last operation is against, unless another has taken charge.
pub fn warden_of(d: District) -> RKind {
    match d {
        District::High | District::Motorway => RKind::Paragon,
        District::Docks | District::Prison => RKind::Bulwark,
        District::Estate => RKind::Blitz,
        District::Civic => RKind::Lumen,
        District::Works | District::Metro => RKind::Static,
        District::Seafront => RKind::Riptide,
        District::Sprawl => RKind::Regal,
        District::Moor => RKind::Pontifex,
        District::Moon | District::Orbit => RKind::Gravitas,
    }
}

/// How dug in a district is when a war starts.
pub fn strength(d: District, n: u32) -> f32 {
    let s: f32 = match d {
        District::High | District::Estate => 45.0,
        District::Seafront | District::Moor => 55.0,
        District::Docks | District::Works => 60.0,
        District::Metro | District::Motorway => 65.0,
        District::Sprawl => 75.0,
        District::Prison => 85.0,
        District::Civic => 100.0,
        District::Moon | District::Orbit => 90.0,
    };
    (s * (1.0 + 0.08 * n.min(5) as f32)).min(125.0)
}

pub const GRADES: [&str; 8] = ["A QUIET WORD", "DISTURBANCE", "INCIDENT", "OUTRAGE", "MASSACRE", "NATIONAL EMERGENCY", "ACT OF GOD", "END OF DAYS"];

pub fn grade_name(g: u8) -> &'static str {
    GRADES[(g.max(1) as usize - 1).min(7)]
}

#[derive(Clone, Debug)]
pub struct Operation {
    pub district: District,
    pub kind: Kind,
    pub grade: u8,
    pub conditions: Vec<Cond>,
    /// What else is there to be found, if you look.
    pub extras: Vec<ExtraK>,
    pub dir: Directive,
    /// The town's seed: fixed, so trying again is the same town and the same rooms.
    pub seed: u64,
    /// The one that breaks the district.
    pub last: bool,
    /// Holding a district you already have.
    pub defend: bool,
    pub infested: bool,
}

impl Operation {
    /// What finishing it takes off the district.
    pub fn cut(&self) -> f32 {
        if self.kind == Kind::Supe { 45.0 + 5.0 * self.grade as f32 } else { 25.0 + 7.0 * self.grade as f32 }
    }
    /// Extra pay from the night's conditions (0.2 is 20%).
    pub fn bonus(&self) -> f32 {
        self.conditions.iter().map(|c| c.bonus()).sum()
    }
    pub fn jammed(&self) -> bool {
        self.conditions.contains(&Cond::Jammed)
    }
}

/// Is this directive one of the war's?
pub fn is_op(id: &str) -> bool {
    id.starts_with("op_")
}

/// The photograph that goes with an operation's front page: one the paper already has.
pub fn photo_of(id: &str) -> &str {
    if !is_op(id) {
        return id;
    }
    let mut p = id.split('_').skip(1);
    let d = District::from_str(p.next().unwrap_or(""));
    let (k, who) = (p.next().unwrap_or(""), p.next().unwrap_or(""));
    match (k, d) {
        ("heist", _) => "recovery",
        ("clearance", District::Civic) => "high_rise",
        ("clearance", District::Moon) => "dark_side",
        ("clearance", District::Works) => "gas_main",
        ("clearance", _) => "demolition",
        ("tithe", District::Estate | District::Moor) => "feeding",
        ("tithe", District::Seafront) => "first_light",
        ("tithe", _) => "the_yield",
        ("supe", _) => match who {
            "bulwark" => "iron_hide",
            "blitz" => "blur",
            "lumen" => "spotlight",
            "static" => "live_wire",
            "riptide" => "undertow",
            "pontifex" => "high_mass",
            "regal" => "procession",
            "gravitas" => "dark_side",
            _ => "golden_boy",
        },
        ("hold", District::Moon) => "low_orbit",
        ("hold" | "purge", District::Orbit) => "cold_open",
        ("hold", _) => "rampage",
        ("convoy", _) => "rush_hour",
        ("dark", _) => "blackout",
        ("onair", District::Seafront) => "tonight",
        ("onair", _) => "showboat",
        ("purge", District::Docks) => "nets",
        ("purge", _) => "pest_control",
        ("goliath", _) => "convergence",
        ("list", District::Civic) => "lunch_hour",
        ("list", _) => "the_party",
        ("vent", _) => "cold_open",
        ("crash", District::Moon) => "dark_side",
        ("crash", _) => "second_convoy",
        _ => "cull",
    }
}

/// What your campaign has shown you: the war doesn't spoil the rest.
#[derive(Clone, Copy, Debug)]
pub struct Know {
    pub goliath: bool,
    pub wardens: bool,
}

impl Know {
    pub const ALL: Know = Know { goliath: true, wardens: true };
    pub fn of(p: &Profile) -> Know {
        let done = |id: &str| p.ended || p.war.n > 0 || p.done.contains_key(id);
        Know { goliath: done("convergence"), wardens: done("the_warden") }
    }
}

/// The war opens at the end of the first act.
pub fn open(p: &Profile) -> bool {
    p.ended || p.done.contains_key("the_party")
}

// ---------------------------------------------------------------- conditions

/// Whether a condition can hold for an operation, by itself.
pub fn allowed(c: Cond, k: Kind, d: District) -> bool {
    if c.weather() && (d.off_world() || d == District::Metro) {
        return false;
    }
    if d.off_world() && matches!(c, Cond::Curfew | Cond::Unrest | Cond::Viral) {
        return false;
    }
    match c {
        // These bring their own dark, or need the lights on, or a crowd.
        Cond::Blackout => !matches!(k, Kind::Dark | Kind::OnAir),
        Cond::Curfew => !matches!(k, Kind::Tithe | Kind::OnAir | Kind::List),
        _ => true,
    }
}

/// Whether two conditions make sense together.
pub fn together(a: Cond, b: Cond) -> bool {
    let pair = |x: Cond, y: Cond| a == x && b == y || a == y && b == x;
    a != b && !(a.weather() && b.weather()) && !pair(Cond::Curfew, Cond::Unrest) && !pair(Cond::Curfew, Cond::Viral)
}

fn conditions(rng: &mut Rng, k: Kind, d: District, n: usize) -> Vec<Cond> {
    let mut out: Vec<Cond> = Vec::new();
    for _ in 0..n {
        let pool: Vec<Cond> = Cond::ALL.into_iter().filter(|c| allowed(*c, k, d) && out.iter().all(|o| together(*o, *c))).collect();
        if pool.is_empty() {
            break;
        }
        out.push(*rng.pick(&pool));
    }
    out
}

// ---------------------------------------------------------------- the generator

fn todo(what: &str, n: f32, text: String) -> Goal {
    Goal::Do { what: what.into(), n, text }
}

fn stage(title: &str, goals: Vec<Goal>, enter: &[String]) -> StageDef {
    StageDef { title: title.into(), goals, enter: enter.to_vec(), ..Default::default() }
}

fn s(x: &str) -> String {
    x.to_string()
}

fn reveal(mut st: StageDef, a: &str, b: &str) -> StageDef {
    st.reveal = Some((s(a), s(b)));
    st
}

struct Plan {
    title: String,
    brief: String,
    stages: Vec<StageDef>,
    /// Headlines before and after; {} is the place.
    before: &'static [&'static str],
    after: &'static [&'static str],
    done: &'static str,
    rival: Option<RKind>,
    hour: Option<f32>,
}

fn plan(k: Kind, d: District, g: u8, rng: &mut Rng, know: Know, supe: RKind) -> Plan {
    let g = g as u32;
    let title: &str;
    let brief: String;
    let stages: Vec<StageDef>;
    let before: &'static [&'static str];
    let after: &'static [&'static str];
    let done: &'static str;
    let mut rival = None;
    let mut hour = None;
    match k {
        Kind::Heist => {
            let need = (3 + g / 3).min(4);
            title = *rng.pick(&["SPECIMENS", "SMASH AND GRAB", "PROPERTY OF DECON", "LATE RETURNS"]);
            brief = format!("DECON keeps {} of us in glass, in {} different rooms. Look round first: nobody minds a visitor. Open the walls you'll need. Then take one, and run.", need, need);
            // Tens are what you need, units what's there besides.
            let arg = format!("heist:{}", need * 10 + 1 + (g > 5) as u32);
            stages = vec![stage("LOOK ROUND, THEN RUN", vec![todo("case", need as f32, format!("Take {} specimens (E at a case)", need)), todo("away", 1.0, s("Get to the ship before the jets"))], &[arg])];
            before = &["DECON: OUR SPECIMENS ARE SAFE IN {}", "{} ART SHOW 'NOT A LABORATORY'", "NOTHING IN THE GLASS AT {}"];
            after = &["GLASS EVERYWHERE, SPECIMENS NOWHERE", "SMASH, GRAB, GONE"];
            done = "They'll be warm by morning. Well carried.";
        }
        Kind::Clearance => {
            let n = if street(d) { 2 + (g / 2).min(4) } else { 1 + (g / 3).min(2) };
            title = *rng.pick(&["PLANNING PERMISSION", "URBAN RENEWAL", "MIND YOUR HEADS", "CHANGE OF USE"]);
            brief = format!("They've dug in behind other people's walls. Take {} of the buildings away.", n);
            let mut v = vec![stage("TAKE IT DOWN", vec![Goal::Topple { n }], &[])];
            if street(d) && rng.chance(0.55) {
                v.push(reveal(stage("THEY'VE WIRED ONE", vec![todo("escaped", 1.0, s("Get out from under it"))], &[s("doom:15")]), "THEY'VE WIRED THIS ONE", "If they can't have it, you can."));
            } else if street(d) {
                v[0].limit = Some(170.0 + 20.0 * g as f32);
                v[0].late = Some((s("J-RV7XBH"), s("Too slow. They've had the surveyors round. Again.")));
            }
            stages = v;
            before = &["{} 'STRUCTURALLY SOUND', SAYS MAN", "HOUSE PRICES SOAR IN {}", "SCAFFOLDING FIRM EYES {}"];
            after = &["SEA VIEWS FOR ALL", "{} NOW MOSTLY GARDEN"];
            done = "Flat. It suits them.";
        }
        Kind::Tithe => {
            let n = 4 + g;
            title = *rng.pick(&["THE TITHE", "SUNDAY ROAST", "MEALS ON LEGS", "ROOM FOR MORE"]);
            brief = format!("The ship's larder is low and {} is well fed. Bring {} home inside you.", d.name(), n);
            let mut v = vec![stage("EAT", vec![Goal::Harvest { n }], &[s("crowd:12")])];
            if street(d) && rng.chance(0.6) {
                let m = 6 + 2 * g.min(6);
                v.push(reveal(stage("SEND THE REST UP", vec![todo("beamed", m as f32, format!("Send {} of them up the beam", m))], &[s("beam"), format!("crowd:{}", 12 + 2 * g)]), "THE SHIP CAN MANAGE FROM HERE", "Drive them into the light."));
            } else {
                v[0].goals.push(Goal::Style { rank: (2 + g / 3).min(5) as u8 });
            }
            stages = v;
            before = &["{} FOOD FESTIVAL: BRING A FRIEND", "LOCALS IN {} 'LOOKING HEALTHY'", "EAT UP, SAYS {} COUNCILLOR"];
            after = &["FESTIVAL RUNS OUT OF FRIENDS", "TABLE FOR ONE"];
            done = "Good. I can feel you getting heavier.";
        }
        Kind::Supe => {
            title = supe.name();
            brief = format!("{} is living in {} on the taxpayer. Draw them out, break them, and don't waste any.", supe.name(), d.name());
            let cars = street(d) || d == District::Motorway;
            let first = if cars { stage("MAKE A NOISE", vec![Goal::Cars { n: 2 + g / 2 }], &[]) } else { stage("MAKE A NOISE", vec![Goal::KillForces { n: 3 + g }], &[format!("raid:{}", 5 + g)]) };
            let mut v = vec![first, reveal(stage("HERE THEY COME", vec![todo("half", 1.0, s("Hurt them"))], &[s("rival")]), supe.name(), supe.tagline())];
            if street(d) && rng.chance(0.4) {
                let mut st = stage("SOMETHING BIGGER", vec![todo("wrecked", 1.0, s("Get them in front of the train"))], &[s("rival"), s("train:freight")]);
                st.rules = vec![s("shrug")];
                v.push(st);
            }
            v.push(stage("TAKE THEM IN", vec![Goal::Absorb { kind: s(supe.id()) }], &[s("rival")]));
            stages = v;
            rival = Some(supe);
            before = &["{} SLEEPS SOUNDLY WITH ITS OWN SUPE", "'NOT ON MY WATCH': A HERO FOR {}", "SELFIES WITH A SUPE AT {}"];
            after = &["WATCH FOUND. WRIST MISSING", "HERO LEAVES {} IN SEVERAL BAGS"];
            done = "Theirs, now yours.";
        }
        Kind::Hold => {
            let secs = 35.0 + 7.0 * g as f32;
            let stars = (2 + g / 2).min(5) as u8;
            title = *rng.pick(&["STAND YOUR GROUND", "RIGHT TO REMAIN", "STAYING IN", "NOT MOVING"]);
            brief = format!("The ship is putting down a root in {}. Be the thing they look at instead. {:.0} seconds.", d.name(), secs);
            let mut v = vec![stage("BE LOOKED AT", vec![Goal::Survive { stars, secs }], &[format!("stars:{}", stars), format!("raid:{}", 4 + g)])];
            if street(d) && (g >= 5 || rng.chance(0.4)) {
                v.push(reveal(stage("THEIR LAST IDEA", vec![todo("barrage", 1.0, s("Live through the bombing run"))], &[format!("barrage:{}", 18 + 2 * g)]), "THEY'VE GIVEN UP ON THE STREET", "So they're removing it."));
            } else if street(d) {
                let n = 1 + g / 2;
                v.push(stage("ARMOUR", vec![todo("tanks", n as f32, format!("Wreck {} tank{}", n, if n == 1 { "" } else { "s" }))], &[format!("tanks:{}", n)]));
            } else {
                v.push(stage("CLEAR UP", vec![Goal::KillForces { n: 4 + g }], &[format!("raid:{}", 6 + g)]));
            }
            stages = v;
            before = &["ARMY 'HAPPENED TO BE NEAR' {}", "RING OF STEEL AROUND {}", "{}: STAY INDOORS, OR DON'T"];
            after = &["RING OF STEEL FOUND, BENT", "IT IS STILL THERE"];
            done = "The root has taken. They can shoot at it all they like.";
        }
        Kind::Convoy => {
            let n = 2 + (g / 2).min(4);
            title = *rng.pick(&["ABNORMAL LOAD", "SIGNED FOR", "NEXT DAY DELIVERY", "WIDE VEHICLES"]);
            brief = format!("DECON is moving something through {} in black vans. It doesn't arrive.", d.name());
            let mut v = vec![stage("BLACK VANS", vec![todo("vans", n as f32, format!("Wreck {} DECON vans", n))], &[format!("convoy:{}", n)])];
            match if street(d) { rng.int(0, 3) } else { rng.int(1, 3) } {
                0 => v.push(reveal(stage("AND BY RAIL", vec![todo("relic", 1.0, s("Stop the freight. Take what's on it."))], &[s("train:freight")]), "THE REST WENT BY TRAIN", "They thought you'd only look at the road.")),
                1 => v.push(reveal(stage("THE ESCORT", vec![todo("tanks", 2.0, s("Wreck the tanks"))], &[s("tanks:2")]), "THE ESCORT", "Late, and sorry about it.")),
                _ => v.push(reveal(stage("EYES IN THE SKY", vec![todo("aircraft", 1.0, s("Bring down the helicopter"))], &[s("heli")]), "SOMEBODY'S WATCHING", "Bring them down for a closer look.")),
            }
            stages = v;
            before = &["DELAYS LIKELY AT {}: VANS", "WHAT'S IN THE VANS AT {}?", "{} ROADWORKS TO END 'ANY DAY'"];
            after = &["SORRY WE MISSED YOU", "PARCEL LEFT WITH NEIGHBOUR, AS WAS DRIVER"];
            done = "Undeliverable.";
        }
        Kind::Dark => {
            let n = 2 + (g / 3).min(2);
            title = *rng.pick(&["LIGHTS OUT", "METER READING", "ESSENTIAL MAINTENANCE", "OFF PEAK"]);
            brief = format!("{} feels brave because it can see. Smash {} substations, then show them what the dark was for.", d.name(), n);
            let mut second = stage("WHAT THE DARK IS FOR", vec![todo("unseen", (3 + g) as f32, format!("Kill {} who never see you", 3 + g))], &[format!("raid:{}", 6 + g)]);
            second.rules = vec![s("dark")];
            stages = vec![stage("PULL THE PLUG", vec![todo("substation", n as f32, format!("Smash {} substations", n))], &[format!("substations:{}", n)]), reveal(second, "THERE IT GOES", "You can see perfectly well.")];
            hour = Some(22.5);
            before = &["LIGHTS TO STAY ON IN {}", "{} SAYS NO TO CANDLES", "BRIGHT FUTURE FOR {}"];
            after = &["POWER TO RETURN BY SPRING", "ALL QUIET IN {}. TOO QUIET"];
            done = "Leave it off. It hides the mess.";
        }
        Kind::OnAir => {
            let n = 2.0 + (g as f32 * 0.5).min(3.0);
            title = *rng.pick(&["PRIME TIME", "OUTSIDE BROADCAST", "BY POPULAR DEMAND", "LIVE FROM THE SCENE"]);
            brief = format!("The county only believes what's on the telly. Get {:.1} million of them to watch what you do to {}.", n, d.name());
            let mut a = stage("ON THE AIR", vec![todo("viewers", n, format!("Get {:.1} million watching", n))], &[s("crowd:14")]);
            a.rules = vec![s("live")];
            let mut v = vec![reveal(a, "WE'RE GOING LIVE", "Don't be dull.")];
            if street(d) {
                let mut b = if rng.chance(0.5) {
                    reveal(stage("AN INFLATABLE GUEST", vec![todo("balloon", 1.0, s("Bring down the parade balloon"))], &[s("balloon"), s("crowd:10")]), "A SPECIAL GUEST", "Full of itself. Helium, mostly.")
                } else {
                    reveal(stage("THE BIG WHEEL", vec![todo("wheel", 1.0, s("Knock the big wheel loose"))], &[s("wheel"), s("crowd:10")]), "THE BIG WHEEL", "Room for everyone.")
                };
                b.rules = vec![s("live")];
                v.push(b);
            } else {
                v[0].goals.push(Goal::Style { rank: (3 + g / 3).min(5) as u8 });
            }
            stages = v;
            hour = Some(19.0);
            before = &["TONIGHT: ROLO LIVE FROM {}", "{} GETS ITS OWN PROGRAMME", "WHAT'S ON: {}, 7PM"];
            after = &["RATINGS UP, POPULATION DOWN", "VIEWERS COMPLAIN: 'WANTED MORE'"];
            done = "They'll repeat it at Christmas.";
        }
        Kind::Purge => {
            let n = 4 + g;
            title = *rng.pick(&["PEST CONTROL", "HI-VIS", "OCCUPATIONAL HEALTH", "ORANGE PEEL"]);
            brief = format!("Orange vests in {}, with nets, asking after you. Answer them.", d.name());
            let mut v = vec![stage("ORANGE VESTS", vec![Goal::Hunters { n }], &[format!("hunters:{}", n + 1)])];
            if know.wardens && g >= 2 {
                let w = 1 + (g / 4).min(2);
                v.push(reveal(stage("THE EXPENSIVE ONE", vec![Goal::Wardens { n: w }], &[format!("warden:{}", w)]), "THEY BROUGHT A SUIT", "Nine hundred million pounds. Still opens."));
            } else {
                v.push(stage("WHOEVER SENT THEM", vec![Goal::KillForces { n: 4 + g }], &[format!("raid:{}", 6 + g)]));
            }
            stages = v;
            before = &["MEN IN ORANGE 'JUST LOOKING' ROUND {}", "DECON OPENS OFFICE AT {}", "NETS SELL OUT IN {}"];
            after = &["VACANCIES AT DECON", "ORANGE IS SO LAST SEASON"];
            done = "They'll advertise for more.";
        }
        Kind::Goliath => {
            title = *rng.pick(&["ANOTHER ONE", "BIG GAME", "BUDGET OVERRUN"]);
            brief = format!("They've built another GOLIATH and stood it in {}, where everyone can see what they paid for.", d.name());
            let mut v = vec![stage("ITS MINDERS", vec![Goal::KillForces { n: 3 + g }], &[format!("raid:{}", 5 + g)]), reveal(stage("GOLIATH", vec![todo("walker", 1.0, s("Break its knees. Tear out the core."))], &[s("walker")]), "GOLIATH", "The new one has cup holders.")];
            if g >= 4 {
                v[1].enter.insert(0, s("tanks:1"));
            }
            stages = v;
            before = &["GOLIATH TO OPEN {} FETE", "£2BN MACHINE 'WON'T FALL OVER' IN {}", "{} GETS A GIANT"];
            after = &["TIMBER", "GIANT LEAP, THEN A THUD"];
            done = "They'll want the receipt.";
        }
        Kind::List => {
            let n = 3 + (g / 3).min(2);
            title = *rng.pick(&["A SHORT LIST", "PERSONNEL MATTERS", "EXIT INTERVIEWS", "NAMED INDIVIDUALS"]);
            brief = format!("{} people in {} know what DECON knows. They're out walking, like anybody. They'll run the moment you look like yourself.", n, d.name());
            let mut v = vec![stage("NAMED INDIVIDUALS", vec![todo("marked", n as f32, format!("End the {} on the list", n))], &[format!("marked:{}", n), s("crowd:8")])];
            if rng.chance(0.5) {
                v.push(stage("NO WITNESSES", vec![Goal::Kill { n: 8 + 2 * g }], &[s("crowd:14")]));
            }
            stages = v;
            before = &["WE NAME THE EXPERTS OF {}", "{} 'FULL OF CLEVER PEOPLE'", "TEN TO WATCH IN {}"];
            after = &["CORRECTION: NINE TO WATCH", "EXPERTS UNAVAILABLE FOR COMMENT"];
            done = "Nobody left who can spell it.";
        }
        Kind::Vent => {
            let n = 4 + 2 * g.min(5);
            title = *rng.pick(&["FRESH AIR", "OPEN A WINDOW", "EMERGENCY EXIT"]);
            brief = s("It's stuffy up there. Break the hull, and stand well back.");
            stages = vec![stage("KNOCK KNOCK", vec![Goal::KillForces { n: 3 + g }], &[format!("raid:{}", 5 + g)]), stage("LET THE AIR OUT", vec![Goal::Spaced { n }], &[format!("raid:{}", 6 + g), s("crowd:14")])];
            before = &["HALO CREW 'LOVE THE VIEW'", "AIRTIGHT: INSIDE THE HALO"];
            after = &["SHOOTING STARS TONIGHT, SOME OF THEM STAFF", "HALO CREW GET CLOSER LOOK"];
            done = "Quiet, isn't it.";
        }
        Kind::Crash => {
            let moon = d == District::Moon;
            title = *rng.pick(&["EARLY ARRIVAL", "FINAL APPROACH", "PLEASE REMAIN SEATED"]);
            brief = if moon { s("The relief crew lands today. Meet them on the way in, and choose where.") } else { format!("Their cargo flight comes in low over {}. Get to it, and bring it down on somebody important.", d.name()) };
            let to = if moon { s("plane:Tranquillity") } else if d == District::Civic { s("plane:The DEP Tower") } else { s("plane") };
            stages = vec![
                reveal(stage("FINAL APPROACH", vec![todo("plane", 1.0, s("Get to the plane. Steer it into the mark."))], &[to]), if moon { "THE RELIEF CREW" } else { "FLIGHT 402" }, "Diverted."),
                stage("SURVIVORS", vec![Goal::KillForces { n: 5 + g }], &[format!("raid:{}", 7 + g)]),
            ];
            before = &["{} NOT UNDER FLIGHT PATH: OFFICIAL", "PLANE NOISE AT {} 'EXAGGERATED'", "PLANE SPOTTERS FLOCK TO {}"];
            after = &["PLANE SPOTTED", "{} AIRPORT OPENS EARLY"];
            done = "Any landing they can be hosed away from.";
        }
    }
    Plan { title: title.into(), brief, stages, before, after, done, rival, hour }
}

fn kicker(c: Cond) -> &'static str {
    match c {
        Cond::Snow => "SNOW JOKE",
        Cond::Fog => "FOG AGAIN",
        Cond::Storm => "BRACE",
        Cond::Heatwave => "PHEW",
        Cond::Blackout => "LIGHTS OUT",
        Cond::Curfew => "GO HOME",
        Cond::Unrest => "RIOT LATEST",
        Cond::Hunted => "THEY'RE HERE",
        Cond::Jammed => "NO SIGNAL",
        Cond::Viral => "GONE VIRAL",
    }
}

/// The longest headline the front page prints at a decent size.
pub const HEAD_MAX: usize = 64;

/// An empty directive, by way of its own defaults (so new fields don't matter here).
fn blank(id: String, d: District) -> Directive {
    let mut x: Directive = serde_json::from_str(r#"{"id":"","act":0,"title":"","district":"high","hour":13.0,"brief":"","souls":0}"#).expect("blank directive");
    x.id = id;
    x.district = d.id().into();
    x
}

/// Build one operation. The same arguments always give the same one.
pub fn make(kind: Kind, district: District, grade: u8, seed: u64, know: Know, supe: RKind) -> Operation {
    let mut rng = Rng::new(seed ^ (kind as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (grade as u64) << 40);
    let p = plan(kind, district, grade, &mut rng, know, supe);
    // One condition at the bottom, three at the top.
    let n = 1 + (grade >= 3) as usize + (grade >= 5) as usize;
    let conds = conditions(&mut rng, kind, district, n);
    let place = short(district);
    let mut before = rng.pick(p.before).replace("{}", place);
    let after = rng.pick(p.after).replace("{}", place);
    // Tonight's conditions get into the headline when there's room.
    if let Some(c) = conds.first().filter(|_| rng.chance(0.55)) {
        let long = format!("{}: {}", kicker(*c), before);
        if long.chars().count() <= HEAD_MAX && !before.contains(':') {
            before = long;
        }
    }
    let mut left: Vec<ExtraK> = ExtraK::ALL.into_iter().filter(|e| e.fits(district) && !matches!((kind, *e), (Kind::Heist, ExtraK::Stray) | (Kind::List, ExtraK::Informer) | (Kind::Clearance, ExtraK::House))).collect();
    let mut extras = Vec::new();
    for _ in 0..1 + (grade >= 2) as usize {
        if !left.is_empty() {
            let i = rng.int(0, left.len() as i32) as usize;
            extras.push(left.remove(i));
        }
    }
    let who = if kind == Kind::Supe { supe.id() } else { "x" };
    let mut dir = blank(format!("op_{}_{}_{}_{:x}", district.id(), kind.id(), who, seed & 0xffffff), district);
    dir.title = p.title;
    dir.brief = p.brief;
    dir.stages = p.stages;
    dir.goals = dir.stages[0].goals.clone();
    dir.rival = p.rival.map(|r| r.id().to_string());
    dir.hour = if district.off_world() { 13.0 } else if conds.contains(&Cond::Blackout) { 23.0 } else { p.hour.unwrap_or_else(|| *rng.pick(&[7.5, 11.0, 14.0, 17.5, 20.5, 23.0])) };
    if !conds.iter().any(|c| c.weather()) && !district.off_world() && district != District::Metro && rng.chance(0.2) {
        dir.rain = 0.6;
    }
    let top = if know.wardens { 3 } else { 2 };
    let mut hunters = match grade {
        1 => 0,
        2 | 3 => 1,
        4 => 2,
        _ => top,
    };
    if conds.contains(&Cond::Hunted) || kind == Kind::Purge {
        hunters = hunters.max(2);
    }
    dir.hunters = Some(hunters);
    dir.escalate = Some(0.9 + 0.12 * grade as f32);
    dir.side = true;
    dir.paper = vec![before, after];
    dir.done_lines = vec![format!("{} Hold R to rise, or see what else is lying about.", p.done)];
    let base = 40.0 + 34.0 * grade as f32 + match kind {
        Kind::Heist => 30.0,
        Kind::Supe | Kind::Goliath => 25.0,
        _ => 0.0,
    };
    let mut op = Operation { district, kind, grade, conditions: conds, extras, dir, seed, last: false, defend: false, infested: false };
    op.dir.souls = (base * (1.0 + op.bonus())) as u32;
    op
}

/// The one that breaks a district: its supe, with something of the district's to hit them with.
fn last_op(district: District, grade: u8, seed: u64, know: Know, supe: RKind) -> Operation {
    let mut op = make(Kind::Supe, district, grade, seed, know, supe);
    op.last = true;
    op.dir.id += "_last";
    op.dir.title = format!("THE LAST OF {}", short(district));
    op.dir.brief = format!("There's nobody left in {} who'd stand in your way but {}. Go and stand in theirs. After this it's ours.", district.name(), supe.name());
    let g = grade as u32;
    let mut mid = if matches!(district, District::Docks | District::Seafront) {
        reveal(stage("SOMETHING BIGGER", vec![todo("wrecked", 1.0, s("Get them in front of the ship"))], &[s("rival"), s("ship")]), "THE 9:15 FERRY", "It can't stop. Nor can you.")
    } else if street(district) {
        reveal(stage("SOMETHING BIGGER", vec![todo("wrecked", 1.0, s("Get them in front of the train"))], &[s("rival"), s("train")]), "THE LAST TRAIN", "Every seat taken.")
    } else {
        stage("THEIR FRIENDS", vec![Goal::KillForces { n: 5 + g }], &[s("rival"), format!("raid:{}", 7 + g)])
    };
    if street(district) {
        mid.rules = vec![s("shrug")];
    }
    op.dir.stages = vec![
        stage("WHAT'S LEFT OF THE GARRISON", vec![Goal::KillForces { n: 5 + g }], &[format!("raid:{}", 7 + g)]),
        reveal(stage("WHOSE TOWN IT WAS", vec![todo("half", 1.0, s("Hurt them"))], &[s("rival")]), supe.name(), supe.tagline()),
        mid,
        stage("WHOSE IT IS NOW", vec![Goal::Absorb { kind: s(supe.id()) }], &[s("rival")]),
    ];
    op.dir.goals = op.dir.stages[0].goals.clone();
    op.dir.paper = vec![format!("{} 'WILL NEVER FALL'", short(district)), format!("{} FALLS", short(district))];
    op.dir.done_lines = vec![s("That's the last of them. Hold R to rise, and let it grow.")];
    op.dir.souls += 80;
    op
}

fn defend_op(district: District, grade: u8, seed: u64, know: Know) -> Operation {
    let mut op = make(Kind::Hold, district, grade, seed, know, warden_of(district));
    op.defend = true;
    op.infested = true;
    op.dir.title = s("KEEP WHAT'S YOURS");
    op.dir.brief = format!("They've come to burn us out of {}. It took a while to grow. Stay until they stop coming.", district.name());
    op.dir.paper = vec![format!("ARMY TO 'WEED' {}", short(district)), s("WEEDS WIN")];
    op.dir.souls += 30;
    op
}

// ---------------------------------------------------------------- the war

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Front {
    pub resist: f32,
    pub infested: bool,
    /// DECON has dug in: more of them, and it hardens faster until you win something there.
    pub dug: bool,
    /// The supe who's taken charge (an `RKind` id), if one has.
    pub supe: String,
    /// Turns since you last did anything there.
    pub ignored: u32,
    /// Which set of offers is up.
    pub round: u32,
    /// What you did there last (a `Kind` id), so it isn't offered straight back.
    pub last: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct WarTally {
    pub ops: u32,
    pub failed: u32,
    pub kills: u64,
    pub specimens: u32,
    pub finds: u32,
    pub lost: u32,
    pub souls: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct War {
    /// Wars already won: each makes the next harder, and pays a tenth more for ever.
    pub n: u32,
    pub seed: u64,
    pub turn: u32,
    pub fronts: BTreeMap<String, Front>,
    /// A raid on a district you hold: where, and turns until it lands.
    pub raid: Option<(String, u32)>,
    /// What the other side has been up to, newest first.
    pub news: Vec<String>,
    /// The last district you broke: what you keep.
    pub taken_last: String,
    pub won: bool,
    pub tally: WarTally,
}

impl War {
    /// Set the table for a war, if there isn't one on.
    pub fn begin(&mut self, seed: u64) {
        if self.fronts.len() >= EARTH.len() + SKY.len() {
            return;
        }
        self.seed = seed | 1;
        self.turn = 0;
        self.raid = None;
        self.won = false;
        self.tally = WarTally::default();
        self.news = vec![s("The county doesn't know it's at war. That's the best time to start one.")];
        for d in EARTH.into_iter().chain(SKY) {
            let kept = self.n > 0 && self.taken_last == d.id();
            let new = Front { resist: if kept { 0.0 } else { strength(d, self.n) }, infested: kept, ..Default::default() };
            self.fronts.entry(d.id().into()).or_insert(new);
        }
    }

    /// The war's over: the next one, a grade harder, with what you kept.
    pub fn again(&mut self, seed: u64) {
        self.n += 1;
        self.fronts.clear();
        self.begin(seed);
    }

    pub fn front(&self, d: District) -> Front {
        self.fronts.get(d.id()).cloned().unwrap_or_else(|| Front { resist: strength(d, self.n), ..Default::default() })
    }

    pub fn front_mut(&mut self, d: District) -> &mut Front {
        let full = strength(d, self.n);
        self.fronts.entry(d.id().into()).or_insert_with(|| Front { resist: full, ..Default::default() })
    }

    pub fn holds(&self, d: District) -> bool {
        self.fronts.get(d.id()).map(|f| f.infested).unwrap_or(false)
    }

    pub fn held(&self) -> usize {
        EARTH.iter().filter(|d| self.holds(**d)).count()
    }

    pub fn is_open(&self, d: District) -> bool {
        !d.off_world() || self.held() >= SKY_AT || self.holds(d)
    }

    /// How much of the district is still against you (0-1, for the map).
    pub fn left(&self, d: District) -> f32 {
        (self.front(d).resist / strength(d, self.n)).clamp(0.0, 1.0)
    }

    pub fn supe(&self, d: District) -> RKind {
        RKind::from_str(&self.front(d).supe).unwrap_or(warden_of(d))
    }

    pub fn raided(&self, d: District) -> Option<u32> {
        self.raid.as_ref().filter(|r| r.0 == d.id()).map(|r| r.1)
    }

    /// The lowest grade on offer: up with wars won and ground held.
    pub fn grade(&self) -> u8 {
        (1 + self.n + self.held() as u32 / 4).min(6) as u8
    }

    /// What there is to do in a district.
    pub fn offers(&self, d: District, know: Know) -> Vec<Operation> {
        if self.won || !self.is_open(d) {
            return Vec::new();
        }
        let f = self.front(d);
        let g = self.grade();
        let at = EARTH.iter().chain(SKY.iter()).position(|x| *x == d).unwrap_or(0) as u64;
        let seed = self.seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ (at + 1).wrapping_mul(0xD1B5_4A32_D192_ED03) ^ (f.round as u64 + 1).wrapping_mul(0x9E37_79B9);
        if f.infested {
            return self.raided(d).map(|_| defend_op(d, g + 1, seed, know)).into_iter().collect();
        }
        let supe = self.supe(d);
        if f.resist <= 0.0 {
            return vec![last_op(d, g + 1, seed, know, supe)];
        }
        let mut rng = Rng::new(seed);
        // A heist every other time, and always the supe who's in charge.
        let mut kinds = Vec::new();
        if f.round % 2 == 0 && f.last != Kind::Heist.id() {
            kinds.push(Kind::Heist);
        }
        if !f.supe.is_empty() && f.last != Kind::Supe.id() {
            kinds.push(Kind::Supe);
        }
        let mut pool: Vec<Kind> = Kind::ALL.into_iter().filter(|k| k.fits(d) && k.id() != f.last && !kinds.contains(k) && (*k != Kind::Goliath || know.goliath)).collect();
        while kinds.len() < 3 && !pool.is_empty() {
            let i = rng.int(0, pool.len() as i32) as usize;
            kinds.push(pool.remove(i));
        }
        // Shuffled, so the grade isn't tied to the kind; a supe is never the easy one.
        for i in (1..kinds.len()).rev() {
            kinds.swap(i, rng.int(0, i as i32 + 1) as usize);
        }
        if kinds[0] == Kind::Supe {
            kinds.swap(0, 2);
        }
        let ops = kinds.into_iter().enumerate().map(|(i, k)| {
            let mut o = make(k, d, (g + i as u8).min(8), seed ^ (i as u64) << 50, know, supe);
            if f.dug {
                o.dir.hunters = o.dir.hunters.map(|h| h.max(2));
            }
            o
        });
        ops.collect()
    }

    fn say(&mut self, line: String) {
        self.news.insert(0, line);
        self.news.truncate(6);
    }

    /// The other side's move, after every operation: districts you've left alone harden, what you
    /// hold spreads, and they do one thing about you.
    pub fn enemy_turn(&mut self, visited: District) {
        self.turn += 1;
        let mut rng = Rng::new(self.seed ^ (self.turn as u64).wrapping_mul(0xA24B_AED4_963E_E407));
        let held: Vec<District> = EARTH.into_iter().filter(|d| self.holds(*d)).collect();
        let n = self.n;
        for d in EARTH.into_iter().chain(SKY) {
            let near = neighbours(d).iter().filter(|x| held.contains(x)).count() as f32;
            let f = self.front_mut(d);
            if f.infested {
                continue;
            }
            f.ignored = if d == visited { 0 } else { f.ignored + 1 };
            // At nothing it stays there: it's waiting for you to finish it, though not for ever.
            if f.resist <= 0.0 && f.ignored < 5 {
                continue;
            }
            let creep = if d == visited { 0.0 } else { (1.0 + 0.5 * f.ignored.min(6) as f32) * if f.dug { 2.0 } else { 1.0 } };
            f.resist = (f.resist + creep - 5.0 * near).clamp(0.0, strength(d, n));
        }
        // A raid already coming comes closer.
        if let Some((id, t)) = self.raid.clone() {
            let d = District::from_str(&id);
            if t > 1 {
                self.raid = Some((id, t - 1));
                return;
            }
            self.raid = None;
            let f = self.front_mut(d);
            f.infested = false;
            f.resist = strength(d, n) * 0.5;
            f.round += 1;
            self.tally.lost += 1;
            self.say(format!("LOST: they burned us out of {}. It will have to be taken again.", d.name()));
            return;
        }
        let roll = rng.f();
        let (blind, deaf) = (self.holds(District::Orbit), self.holds(District::Moon));
        let free: Vec<District> = EARTH.into_iter().filter(|d| !self.holds(*d) && *d != visited).collect();
        if held.len() >= 2 && roll < 0.3 {
            let d = *rng.pick(&held);
            self.raid = Some((d.id().into(), RAID_TURNS));
            self.say(format!("RAID: they're massing outside {}. {} descents, then they go in.", d.name(), RAID_TURNS));
        } else if roll < 0.6 && !blind && !free.is_empty() {
            let d = *rng.pick(&free);
            let f = self.front_mut(d);
            if !f.dug {
                f.dug = true;
                f.resist = (f.resist + 10.0).min(strength(d, n));
                self.say(format!("DECON has dug in at {}. It hardens twice as fast until you win something there.", d.name()));
            }
        } else if roll < 0.8 && !deaf && !free.is_empty() {
            let d = *rng.pick(&free);
            let k = *rng.pick(&RKind::POWERS);
            if self.front(d).supe.is_empty() && k != warden_of(d) {
                self.front_mut(d).supe = k.id().into();
                self.say(format!("{} has taken charge of {}. What you do there counts for less until they're gone.", k.name(), d.name()));
            }
        }
    }

    /// Souls the ground you hold sends home after each operation.
    pub fn tithe(&self) -> u32 {
        6 * EARTH.into_iter().chain(SKY).filter(|d| self.holds(*d)).count() as u32
    }
}

/// How a descent went, as far as the war cares.
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts {
    pub won: bool,
    pub kills: u32,
    pub specimens: u32,
    /// Opportunities taken, and what they pay.
    pub finds: u32,
    pub find_souls: u32,
    /// Challenges met.
    pub challenges: u32,
    /// Seconds left on the heist's clock.
    pub spare: Option<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub souls: u32,
    pub lines: Vec<(String, String)>,
    pub war_won: bool,
}

/// Put an operation's result into the war, and let the other side move.
pub fn settle(p: &mut Profile, op: &Operation, f: Facts) -> Outcome {
    let mut out = Outcome::default();
    let d = op.district;
    let w = &mut p.war;
    w.tally.kills += f.kills as u64;
    w.tally.specimens += f.specimens;
    w.tally.finds += f.finds;
    let mut souls = f.find_souls as f32;
    if op.kind == Kind::Heist {
        out.lines.push((s("Specimens carried out"), format!("{}", f.specimens)));
        if let Some(t) = f.spare.filter(|_| f.won) {
            out.lines.push((s("On the clock when you left"), format!("{:.0} seconds", t)));
        }
        if !f.won {
            // What you got out with is still ours.
            souls += 12.0 * f.specimens as f32;
        }
    }
    if f.finds > 0 {
        out.lines.push((s("Opportunities taken"), format!("{}  (+{} souls)", f.finds, f.find_souls)));
    }
    let was = w.front(d);
    if f.won {
        w.tally.ops += 1;
        souls += op.dir.souls as f32 * (1.0 + 0.2 * f.challenges as f32);
        let slow = if !was.supe.is_empty() && op.kind != Kind::Supe { 0.7 } else { 1.0 };
        let cut = op.cut() * slow + 8.0 * f.finds as f32;
        let fr = w.front_mut(d);
        fr.round += 1;
        fr.last = op.kind.id().into();
        fr.dug = false;
        if op.kind == Kind::Supe {
            fr.supe.clear();
        }
        if op.defend && was.infested {
            w.raid = None;
            w.say(format!("HELD: whoever went into {} is part of it now.", d.name()));
            out.lines.push((s("The raid"), s("BROKEN")));
        } else if op.last {
            fr.infested = true;
            fr.resist = 0.0;
            fr.ignored = 0;
            w.taken_last = d.id().into();
            w.say(format!("TAKEN: {} is ours, down to the drains.", d.name()));
            out.lines.push((d.name().into(), s("TAKEN")));
        } else {
            fr.resist = (fr.resist - cut).max(0.0);
            if fr.resist <= 0.0 {
                w.say(format!("{} has nothing left but {}. One more descent and it's ours.", d.name(), w.supe(d).name()));
            }
        }
    } else {
        w.tally.failed += 1;
        if !op.defend {
            let top = strength(d, w.n);
            let fr = w.front_mut(d);
            fr.resist = (fr.resist + 5.0).min(top);
        }
    }
    if !op.last && !op.defend {
        out.lines.push((s("Resistance there"), format!("{:.0} to {:.0}", was.resist.ceil(), w.front(d).resist.ceil())));
    }
    if w.held() == EARTH.len() {
        w.won = true;
        out.war_won = true;
    } else {
        w.enemy_turn(d);
    }
    let tithe = w.tithe();
    if tithe > 0 {
        out.lines.push((s("Sent up from what you hold"), format!("+{} souls", tithe)));
    }
    out.souls = (souls * (1.0 + 0.1 * w.n.min(5) as f32)) as u32 + tithe;
    w.tally.souls += out.souls as u64;
    out
}

// ---------------------------------------------------------------- loadout

/// Most calls you can take down.
pub const SLOTS: usize = 4;

/// What the ship wants for teaching you a call.
pub fn call_cost(c: Call) -> u32 {
    match c.id() {
        "lash" | "pod" => 0,
        "spores" => 100,
        "tendril" => 140,
        "polyp" => 160,
        _ => 200,
    }
}

pub fn owns(p: &Profile, c: Call) -> bool {
    call_cost(c) == 0 || p.calls.iter().any(|x| x == c.id())
}

/// What you'd take down now: what you've picked, or the first of what you have.
pub fn loadout(p: &Profile) -> Vec<Call> {
    if p.loadout.is_empty() {
        return Call::ALL.into_iter().filter(|c| owns(p, *c)).take(SLOTS).collect();
    }
    p.loadout.iter().filter_map(|id| Call::ALL.into_iter().find(|c| c.id() == id)).filter(|c| owns(p, *c)).take(SLOTS).collect()
}

/// What picking a call did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Picked {
    Bought,
    In,
    Out,
    Full,
    Poor,
}

/// Buy a call, or put it in or out of the four you take.
pub fn pick_call(p: &mut Profile, c: Call) -> Picked {
    // From here on it's a choice.
    p.loadout = loadout(p).iter().map(|c| c.id().to_string()).collect();
    if !owns(p, c) {
        if p.souls < call_cost(c) {
            return Picked::Poor;
        }
        p.souls -= call_cost(c);
        p.calls.push(c.id().into());
        if loadout(p).len() < SLOTS {
            p.loadout.push(c.id().into());
        }
        return Picked::Bought;
    }
    if let Some(i) = p.loadout.iter().position(|x| x == c.id()) {
        // Never none at all: that would mean "whatever you've got".
        if p.loadout.len() == 1 {
            return Picked::In;
        }
        p.loadout.remove(i);
        return Picked::Out;
    }
    if loadout(p).len() >= SLOTS {
        return Picked::Full;
    }
    p.loadout.push(c.id().into());
    Picked::In
}
