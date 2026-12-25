use std::ops::{Add, Mul, Sub};

pub const VIEW_W: f32 = 960.0;
pub const VIEW_H: f32 = 720.0;
pub const GROUND_Y: f32 = 660.0;
pub const CANNON_PIVOT: Vec2 = Vec2::new(480.0, 648.0);
pub const BARREL_LEN: f32 = 54.0;
pub const AIM_LIMIT: f32 = 1.3962634;
pub const ROT_SPEED: f32 = 2.6179939;
pub const DT_MAX: f32 = 0.05;
pub const FIRE_COOLDOWN: f32 = 0.18;
pub const BULLET_SPEED: f32 = 700.0;
pub const BULLET_RADIUS: f32 = 5.0;
pub const OFFSCREEN_MARGIN: f32 = 20.0;
pub const MUZZLE_FLASH_TIME: f32 = 0.06;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    pub fn length_sq(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    pub fn dist_sq(self, other: Vec2) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }
}

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: f32) -> Vec2 {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}

#[derive(Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        let state = seed ^ 0x9E37_79B9_7F4A_7C15;
        let state = if state == 0 { 0x9E37_79B9_7F4A_7C15 } else { state };
        Self { state }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }

    pub fn range_f32(&mut self, lo: f32, hi: f32) -> f32 {
        if hi <= lo {
            lo
        } else {
            lo + (hi - lo) * self.next_f32()
        }
    }

    pub fn range_usize(&mut self, upper: usize) -> usize {
        if upper == 0 {
            0
        } else {
            (self.next_u64() % upper as u64) as usize
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Playing,
    GameOver,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputState {
    pub rotate_left: bool,
    pub rotate_right: bool,
    pub fire: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
}

#[derive(Debug)]
pub struct Game {
    pub mode: Mode,
    pub aim: f32,
    pub rng: Rng,
    pub cooldown: f32,
    pub muzzle_flash: f32,
    pub bullets: Vec<Bullet>,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        Self {
            mode: Mode::Playing,
            aim: 0.0,
            rng: Rng::new(seed),
            cooldown: 0.0,
            muzzle_flash: 0.0,
            bullets: Vec::new(),
        }
    }

    pub fn update(&mut self, dt: f32, input: InputState) {
        self.muzzle_flash = (self.muzzle_flash - dt).max(0.0);
        if self.mode != Mode::Playing {
            return;
        }
        match (input.rotate_left, input.rotate_right) {
            (true, false) => self.aim -= ROT_SPEED * dt,
            (false, true) => self.aim += ROT_SPEED * dt,
            _ => {}
        }
        self.aim = self.aim.clamp(-AIM_LIMIT, AIM_LIMIT);

        self.cooldown = (self.cooldown - dt).max(0.0);
        if input.fire && self.cooldown == 0.0 {
            self.bullets.push(Bullet {
                pos: self.muzzle_pos(),
                vel: self.aim_dir() * BULLET_SPEED,
            });
            self.cooldown = FIRE_COOLDOWN;
            self.muzzle_flash = MUZZLE_FLASH_TIME;
        }

        for b in &mut self.bullets {
            b.pos = b.pos + b.vel * dt;
        }
        self.bullets.retain(|b| {
            b.pos.x >= -OFFSCREEN_MARGIN
                && b.pos.x <= VIEW_W + OFFSCREEN_MARGIN
                && b.pos.y >= -OFFSCREEN_MARGIN
                && b.pos.y <= VIEW_H + OFFSCREEN_MARGIN
        });
    }

    pub fn aim_dir(&self) -> Vec2 {
        Vec2::new(self.aim.sin(), -self.aim.cos())
    }

    pub fn muzzle_pos(&self) -> Vec2 {
        CANNON_PIVOT + self.aim_dir() * (BARREL_LEN + 4.0)
    }
}

pub fn clamp_dt(dt: f32) -> f32 {
    if !dt.is_finite() || dt <= 0.0 {
        0.0
    } else {
        dt.min(DT_MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec2_length_and_arithmetic() {
        let a = Vec2::new(3.0, 4.0);
        assert_eq!(a.length(), 5.0);
        assert_eq!(a.length_sq(), 25.0);
        assert_eq!(a.dist_sq(Vec2::new(0.0, 0.0)), 25.0);
        assert_eq!(a + Vec2::new(1.0, 1.0), Vec2::new(4.0, 5.0));
        assert_eq!(a - Vec2::new(1.0, 1.0), Vec2::new(2.0, 3.0));
        assert_eq!(a * 2.0, Vec2::new(6.0, 8.0));
    }

    #[test]
    fn rng_is_deterministic_and_bounded() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let mut other = Rng::new(43);
        assert_ne!(Rng::new(42).next_u64(), other.next_u64());
        assert_ne!(Rng::new(0).next_u64(), 0);

        let mut r = Rng::new(7);
        for _ in 0..1000 {
            let f = r.next_f32();
            assert!((0.0..1.0).contains(&f));
            let x = r.range_f32(-2.0, 5.0);
            assert!((-2.0..5.0).contains(&x));
            assert!(r.range_usize(3) < 3);
        }
        assert_eq!(r.range_f32(4.0, 4.0), 4.0);
    }

    #[test]
    fn new_game_starts_playing_aiming_up() {
        let g = Game::new(1);
        assert_eq!(g.mode, Mode::Playing);
        assert_eq!(g.aim, 0.0);
        assert_eq!(g.aim_dir(), Vec2::new(0.0, -1.0));
    }

    #[test]
    fn aim_rotates_and_clamps() {
        let right = InputState { rotate_right: true, ..Default::default() };
        let left = InputState { rotate_left: true, ..Default::default() };
        let mut g = Game::new(1);
        g.update(0.1, right);
        assert!((g.aim - ROT_SPEED * 0.1).abs() < 1e-5);
        let before = g.aim;
        g.update(0.0, right);
        assert_eq!(g.aim, before);
        g.update(0.1, InputState { rotate_left: true, rotate_right: true, ..Default::default() });
        assert_eq!(g.aim, before);
        g.update(1.0, right);
        assert_eq!(g.aim, AIM_LIMIT);
        let mut g = Game::new(1);
        g.update(1.0, left);
        assert_eq!(g.aim, -AIM_LIMIT);
    }

    #[test]
    fn aim_dir_is_unit_and_muzzle_on_barrel() {
        let mut g = Game::new(1);
        g.aim = -std::f32::consts::FRAC_PI_4;
        let d = g.aim_dir();
        assert!(d.x < 0.0 && d.y < 0.0);
        g.aim = std::f32::consts::FRAC_PI_4;
        let d = g.aim_dir();
        assert!((d.x - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((d.y + std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
        assert!((d.length() - 1.0).abs() < 1e-5);
        let dist = g.muzzle_pos().dist_sq(CANNON_PIVOT).sqrt();
        assert!((dist - (BARREL_LEN + 4.0)).abs() < 1e-3);
        let expected = CANNON_PIVOT + d * (BARREL_LEN + 4.0);
        assert!((g.muzzle_pos() - expected).length() < 1e-3);
    }

    #[test]
    fn clamp_dt_handles_hitches_and_bad_values() {
        assert_eq!(clamp_dt(0.016), 0.016);
        assert_eq!(clamp_dt(5.0), DT_MAX);
        assert_eq!(clamp_dt(0.0), 0.0);
        assert_eq!(clamp_dt(-1.0), 0.0);
        assert_eq!(clamp_dt(f32::NAN), 0.0);
    }

    #[test]
    fn fire_spawns_bullet_at_muzzle_when_playing() {
        let mut g = Game::new(1);
        g.update(0.01, InputState { fire: true, ..Default::default() });
        assert_eq!(g.bullets.len(), 1);
        let moved = g.bullets[0].pos.dist_sq(g.muzzle_pos()).sqrt();
        assert!((moved - BULLET_SPEED * 0.01).abs() < 1e-2);
        let vel = g.bullets[0].vel;
        assert!((vel.length() - BULLET_SPEED).abs() < 1e-3);
        assert!(vel.x.abs() < 1e-5 && vel.y < 0.0);
        assert!((g.muzzle_flash - MUZZLE_FLASH_TIME).abs() < 1e-6);
    }

    #[test]
    fn no_fire_without_space_and_no_fire_in_game_over() {
        let mut g = Game::new(1);
        g.update(0.1, InputState::default());
        assert!(g.bullets.is_empty());
        g.mode = Mode::GameOver;
        g.aim = 0.2;
        g.update(0.1, InputState { rotate_right: true, fire: true, ..Default::default() });
        assert!(g.bullets.is_empty());
        assert_eq!(g.aim, 0.2);
    }

    #[test]
    fn holding_fire_uses_cooldown_not_one_bullet_per_frame() {
        let mut g = Game::new(1);
        for _ in 0..6 {
            g.update(0.1, InputState { fire: true, ..Default::default() });
        }
        assert_eq!(g.bullets.len(), 3); // Schüsse in Frame 1, 3 und 5
    }

    #[test]
    fn bullet_moves_and_despawns_offscreen() {
        let mut g = Game::new(1);
        g.update(0.01, InputState { fire: true, ..Default::default() });
        let before = g.bullets[0].pos;
        let vel = g.bullets[0].vel;
        g.update(0.1, InputState::default());
        assert_eq!(g.bullets.len(), 1);
        assert!((g.bullets[0].pos - (before + vel * 0.1)).length() < 1e-3);

        let mut g = Game::new(1);
        g.bullets.push(Bullet { pos: Vec2::new(VIEW_W + 19.0, 100.0), vel: Vec2::new(100.0, 0.0) });
        g.bullets.push(Bullet { pos: Vec2::new(480.0, -19.0), vel: Vec2::new(0.0, -100.0) });
        g.update(0.1, InputState::default());
        assert!(g.bullets.is_empty());
    }

    #[test]
    fn muzzle_flash_decays() {
        let mut g = Game::new(1);
        g.update(0.01, InputState { fire: true, ..Default::default() });
        assert!((g.muzzle_flash - MUZZLE_FLASH_TIME).abs() < 1e-6);
        g.update(0.03, InputState::default());
        assert!((g.muzzle_flash - (MUZZLE_FLASH_TIME - 0.03)).abs() < 1e-6);
        g.update(0.1, InputState::default());
        assert_eq!(g.muzzle_flash, 0.0);
    }
}
