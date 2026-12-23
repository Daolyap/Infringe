//! Wanted level. Only what's seen counts: a witness has to get through on the phone (you can see
//! them dialling, and stop them), or an officer has to see you. Unseen damage stays anonymous.

use macroquad::math::Vec2;

pub const STARS: [f32; 5] = [8.0, 40.0, 110.0, 220.0, 380.0];

#[derive(Clone, Debug)]
pub struct Heat {
    pub points: f32,
    pub stars: u8,
    pub max_stars: u8,
    pub last_known: Option<Vec2>,
    /// Seconds since a unit saw you.
    pub unseen: f32,
    pub dispatch_t: f32,
    pub heli_t: f32,
    pub rival_t: f32,
    pub warden_t: f32,
    pub jet_t: f32,
    /// What witnesses said you were wearing (your coat colour), while they're still looking.
    pub wanted: Option<u32>,
    pub searching: bool,
}

impl Default for Heat {
    fn default() -> Self {
        Heat { points: 0.0, stars: 0, max_stars: 0, last_known: None, unseen: 99.0, dispatch_t: 2.0, heli_t: 0.0, rival_t: 0.0, warden_t: 10.0, jet_t: 15.0, wanted: None, searching: false }
    }
}

impl Heat {
    pub fn add(&mut self, pts: f32, at: Vec2) {
        self.points = (self.points + pts).min(STARS[4] * 1.6);
        self.last_known = Some(at);
        self.update_stars();
    }

    /// An officer can see you.
    pub fn seen(&mut self, at: Vec2) {
        self.unseen = 0.0;
        self.last_known = Some(at);
        if self.points < STARS[0] {
            self.points = STARS[0];
        }
        self.update_stars();
    }

    fn update_stars(&mut self) {
        let mut s = 0;
        for (i, t) in STARS.iter().enumerate() {
            if self.points >= *t {
                s = i as u8 + 1;
            }
        }
        // Stars only climb while it's hot; they fall back as the points cool.
        self.stars = s;
        self.max_stars = self.max_stars.max(s);
    }

    pub fn step(&mut self, dt: f32, disguised: bool) {
        self.unseen += dt;
        self.searching = self.stars > 0 && self.unseen > 4.0;
        if self.unseen > 14.0 {
            let k = if disguised { 9.0 } else { 3.0 };
            self.points = (self.points - dt * k * (1.0 + self.points / 100.0)).max(0.0);
            self.update_stars();
            if self.stars == 0 {
                self.last_known = None;
                self.wanted = None;
            }
        }
    }

    /// How many of each kind of unit should be on you now.
    pub fn wanted_units(&self) -> (usize, usize, usize, usize) {
        // (police, armed, soldiers, rockets)
        match self.stars {
            0 => (0, 0, 0, 0),
            1 => (2, 0, 0, 0),
            2 => (5, 0, 0, 0),
            3 => (4, 4, 0, 0),
            4 => (2, 4, 6, 1),
            _ => (0, 4, 10, 3),
        }
    }
}
