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
pub const PLANE_HIT_RADIUS: f32 = 20.0;
pub const PLANE_HALF_H: f32 = 22.0;
pub const PLANE_SPAWN_X_MIN: f32 = 40.0;
pub const PLANE_SPAWN_X_MAX: f32 = 920.0;
pub const SPAWN_INTERVAL_START: f32 = 1.3;
pub const SPAWN_INTERVAL_MIN: f32 = 0.5;
pub const SPAWN_RAMP_SECS: f32 = 45.0;
pub const FALL_SPEED_BASE: f32 = 110.0;
pub const FALL_SPEED_RAMP: f32 = 2.5;
pub const FALL_SPEED_JITTER: f32 = 15.0;
pub const FALL_SPEED_MIN: f32 = 90.0;
pub const FALL_SPEED_MAX: f32 = 280.0;
pub const LANDINGS_TO_END: u32 = 3;
pub const LANDING_FLASH_TIME: f32 = 0.35;
pub const HIT_SCORE: u32 = 10;
pub const EXPLOSION_PARTICLES: usize = 20;
pub const PARTICLE_SPEED_MIN: f32 = 60.0;
pub const PARTICLE_SPEED_MAX: f32 = 280.0;
pub const PARTICLE_LIFE_MIN: f32 = 0.35;
pub const PARTICLE_LIFE_MAX: f32 = 0.75;
pub const PARTICLE_RADIUS_MIN: f32 = 2.0;
pub const PARTICLE_RADIUS_MAX: f32 = 5.0;
pub const PARTICLE_COLORS: [[f32; 3]; 3] = [
    [1.0, 0.8470588, 0.4],
    [1.0, 0.6235294, 0.2627451],
    [1.0, 0.3019608, 0.3019608],
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    // Part of the Vec2 API; exercised by unit tests, so only unused in non-test builds.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    // Part of the Vec2 API; exercised by unit tests, so only unused in non-test builds.
    #[cfg_attr(not(test), allow(dead_code))]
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
        let state = if state == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            state
        };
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    pub pos: Vec2,
    pub speed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub age: f32,
    pub lifetime: f32,
    pub radius: f32,
    pub color: [f32; 3],
}

impl Particle {
    pub fn alpha(&self) -> f32 {
        (1.0 - self.age / self.lifetime).clamp(0.0, 1.0)
    }
}

#[derive(Debug)]
pub struct Game {
    pub mode: Mode,
    pub aim: f32,
    pub rng: Rng,
    pub cooldown: f32,
    pub muzzle_flash: f32,
    pub bullets: Vec<Bullet>,
    pub elapsed: f32,
    pub spawn_timer: f32,
    pub planes: Vec<Plane>,
    pub landed: u32,
    pub landing_flash: f32,
    pub score: u32,
    pub particles: Vec<Particle>,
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
            elapsed: 0.0,
            spawn_timer: 0.0,
            planes: Vec::new(),
            landed: 0,
            landing_flash: 0.0,
            score: 0,
            particles: Vec::new(),
        }
    }

    pub fn restart(&mut self, seed: u64) {
        *self = Game::new(seed);
    }

    pub fn update(&mut self, dt: f32, input: InputState) {
        self.muzzle_flash = (self.muzzle_flash - dt).max(0.0);
        self.landing_flash = (self.landing_flash - dt).max(0.0);
        self.update_particles(dt);
        if self.mode != Mode::Playing {
            return;
        }

        self.elapsed += dt;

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

        self.spawn_timer -= dt;
        while self.spawn_timer <= 0.0 {
            let x = self.rng.range_f32(PLANE_SPAWN_X_MIN, PLANE_SPAWN_X_MAX);
            let jitter = self.rng.range_f32(-FALL_SPEED_JITTER, FALL_SPEED_JITTER);
            let speed = fall_speed(self.elapsed, jitter);
            self.planes.push(Plane {
                pos: Vec2::new(x, -PLANE_HALF_H),
                speed,
            });
            self.spawn_timer += spawn_interval(self.elapsed);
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

        for p in &mut self.planes {
            p.pos.y += p.speed * dt;
        }
        self.handle_collisions(dt);
        self.handle_landings();
    }

    fn spawn_explosion(&mut self, pos: Vec2) {
        for _ in 0..EXPLOSION_PARTICLES {
            let angle = self.rng.range_f32(0.0, std::f32::consts::TAU);
            let speed = self.rng.range_f32(PARTICLE_SPEED_MIN, PARTICLE_SPEED_MAX);
            let lifetime = self.rng.range_f32(PARTICLE_LIFE_MIN, PARTICLE_LIFE_MAX);
            let radius = self.rng.range_f32(PARTICLE_RADIUS_MIN, PARTICLE_RADIUS_MAX);
            let color = PARTICLE_COLORS[self.rng.range_usize(PARTICLE_COLORS.len())];
            self.particles.push(Particle {
                pos,
                vel: Vec2::new(angle.cos(), angle.sin()) * speed,
                age: 0.0,
                lifetime,
                radius,
                color,
            });
        }
    }

    fn handle_collisions(&mut self, dt: f32) {
        let hit_radius = BULLET_RADIUS + PLANE_HIT_RADIUS;
        let hit_radius_sq = hit_radius * hit_radius;
        let mut bullets_hit = vec![false; self.bullets.len()];
        let mut planes_hit = vec![false; self.planes.len()];
        for (bi, bullet) in self.bullets.iter().enumerate() {
            for (pi, plane) in self.planes.iter().enumerate() {
                if planes_hit[pi] {
                    continue;
                }
                // Swept circle test over the clamped frame's relative motion. The
                // bullet's position relative to the plane moves from `rel_start`
                // (pre-move) to `rel_end` (post-move); both are reconstructed from the
                // velocities, so a freshly fired bullet starts at the muzzle and a
                // freshly spawned plane at its spawn point.
                let rel_end = bullet.pos - plane.pos;
                let rel_step = (bullet.vel - Vec2::new(0.0, plane.speed)) * dt;
                let rel_start = rel_end - rel_step;
                if segment_dist_sq(rel_start, rel_end) <= hit_radius_sq {
                    bullets_hit[bi] = true;
                    planes_hit[pi] = true;
                    break;
                }
            }
        }

        let exploded: Vec<Vec2> = self
            .planes
            .iter()
            .zip(&planes_hit)
            .filter(|(_, &hit)| hit)
            .map(|(plane, _)| plane.pos)
            .collect();

        let mut bi = 0;
        self.bullets.retain(|_| {
            let hit = bullets_hit[bi];
            bi += 1;
            !hit
        });
        let mut pi = 0;
        self.planes.retain(|_| {
            let hit = planes_hit[pi];
            pi += 1;
            !hit
        });

        for pos in exploded {
            self.score += HIT_SCORE;
            self.spawn_explosion(pos);
        }
    }

    fn update_particles(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.age += dt;
            p.pos = p.pos + p.vel * dt;
        }
        self.particles.retain(|p| p.age < p.lifetime);
    }

    fn handle_landings(&mut self) {
        let mut planes = std::mem::take(&mut self.planes);
        planes.retain(|p| {
            if p.pos.y + PLANE_HALF_H < GROUND_Y {
                return true;
            }
            if self.mode == Mode::Playing {
                self.landed = (self.landed + 1).min(LANDINGS_TO_END);
                self.landing_flash = LANDING_FLASH_TIME;
                if self.landed >= LANDINGS_TO_END {
                    self.mode = Mode::GameOver;
                }
            }
            false
        });
        self.planes = planes;
    }

    pub fn aim_dir(&self) -> Vec2 {
        Vec2::new(self.aim.sin(), -self.aim.cos())
    }

    pub fn muzzle_pos(&self) -> Vec2 {
        CANNON_PIVOT + self.aim_dir() * (BARREL_LEN + 4.0)
    }
}

// Squared minimum distance from the origin to the segment [start, end].
fn segment_dist_sq(start: Vec2, end: Vec2) -> f32 {
    let d = end - start;
    let len_sq = d.length_sq();
    let t = if len_sq > 0.0 {
        (-(start.x * d.x + start.y * d.y) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (start + d * t).dist_sq(Vec2::new(0.0, 0.0))
}

pub fn clamp_dt(dt: f32) -> f32 {
    if !dt.is_finite() || dt <= 0.0 {
        0.0
    } else {
        dt.min(DT_MAX)
    }
}

pub fn spawn_interval(elapsed: f32) -> f32 {
    (SPAWN_INTERVAL_START
        - (SPAWN_INTERVAL_START - SPAWN_INTERVAL_MIN) * (elapsed / SPAWN_RAMP_SECS))
        .clamp(SPAWN_INTERVAL_MIN, SPAWN_INTERVAL_START)
}

pub fn fall_speed(elapsed: f32, jitter: f32) -> f32 {
    (FALL_SPEED_BASE + FALL_SPEED_RAMP * elapsed + jitter).clamp(FALL_SPEED_MIN, FALL_SPEED_MAX)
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
        let right = InputState {
            rotate_right: true,
            ..Default::default()
        };
        let left = InputState {
            rotate_left: true,
            ..Default::default()
        };
        let mut g = Game::new(1);
        g.update(0.1, right);
        assert!((g.aim - ROT_SPEED * 0.1).abs() < 1e-5);
        let before = g.aim;
        g.update(0.0, right);
        assert_eq!(g.aim, before);
        g.update(
            0.1,
            InputState {
                rotate_left: true,
                rotate_right: true,
                ..Default::default()
            },
        );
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
        assert_eq!(clamp_dt(f32::INFINITY), 0.0);
    }

    #[test]
    fn fire_spawns_bullet_at_muzzle_when_playing() {
        let mut g = Game::new(1);
        g.update(
            0.01,
            InputState {
                fire: true,
                ..Default::default()
            },
        );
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
        g.update(
            0.1,
            InputState {
                rotate_right: true,
                fire: true,
                ..Default::default()
            },
        );
        assert!(g.bullets.is_empty());
        assert_eq!(g.aim, 0.2);
    }

    #[test]
    fn holding_fire_uses_cooldown_not_one_bullet_per_frame() {
        let mut g = Game::new(1);
        for _ in 0..6 {
            g.update(
                0.1,
                InputState {
                    fire: true,
                    ..Default::default()
                },
            );
        }
        assert_eq!(g.bullets.len(), 3); // Schüsse in Frame 1, 3 und 5
    }

    #[test]
    fn bullet_moves_and_despawns_offscreen() {
        let mut g = Game::new(1);
        g.update(
            0.01,
            InputState {
                fire: true,
                ..Default::default()
            },
        );
        let before = g.bullets[0].pos;
        let vel = g.bullets[0].vel;
        g.update(0.1, InputState::default());
        assert_eq!(g.bullets.len(), 1);
        assert!((g.bullets[0].pos - (before + vel * 0.1)).length() < 1e-3);

        let mut g = Game::new(1);
        g.bullets.push(Bullet {
            pos: Vec2::new(VIEW_W + 19.0, 100.0),
            vel: Vec2::new(100.0, 0.0),
        });
        g.bullets.push(Bullet {
            pos: Vec2::new(480.0, -19.0),
            vel: Vec2::new(0.0, -100.0),
        });
        g.update(0.1, InputState::default());
        assert!(g.bullets.is_empty());
    }

    #[test]
    fn muzzle_flash_decays() {
        let mut g = Game::new(1);
        g.update(
            0.01,
            InputState {
                fire: true,
                ..Default::default()
            },
        );
        assert!((g.muzzle_flash - MUZZLE_FLASH_TIME).abs() < 1e-6);
        g.update(0.03, InputState::default());
        assert!((g.muzzle_flash - (MUZZLE_FLASH_TIME - 0.03)).abs() < 1e-6);
        g.update(0.1, InputState::default());
        assert_eq!(g.muzzle_flash, 0.0);
    }

    #[test]
    fn spawn_interval_and_fall_speed_follow_spec() {
        assert!((spawn_interval(0.0) - 1.3).abs() < 1e-5);
        assert!((spawn_interval(22.5) - 0.9).abs() < 1e-4);
        assert!((spawn_interval(45.0) - 0.5).abs() < 1e-4);
        assert_eq!(spawn_interval(500.0), 0.5);
        let mut prev = spawn_interval(0.0);
        for i in 1..=60 {
            let cur = spawn_interval(i as f32);
            assert!(cur <= prev && cur >= 0.5);
            prev = cur;
        }
        assert!((fall_speed(0.0, 0.0) - 110.0).abs() < 1e-5);
        assert!((fall_speed(10.0, 0.0) - 135.0).abs() < 1e-5);
        assert_eq!(fall_speed(100.0, 0.0), 280.0);
        assert_eq!(fall_speed(0.0, -100.0), 90.0);
        assert_eq!(fall_speed(0.0, 250.0), 280.0);
    }

    #[test]
    fn first_plane_spawns_and_falls_straight_down() {
        let mut g = Game::new(1);
        assert!(g.planes.is_empty());
        g.update(0.01, InputState::default());
        assert_eq!(g.planes.len(), 1);
        let p = g.planes[0];
        assert!((PLANE_SPAWN_X_MIN..=PLANE_SPAWN_X_MAX).contains(&p.pos.x));
        assert!((FALL_SPEED_MIN..=FALL_SPEED_MAX).contains(&p.speed));
        assert!(p.pos.y < 0.0);
        g.update(0.1, InputState::default());
        assert_eq!(g.planes.len(), 1);
        assert_eq!(g.planes[0].pos.x, p.pos.x);
        assert!((g.planes[0].pos.y - (p.pos.y + p.speed * 0.1)).abs() < 1e-3);
    }

    #[test]
    fn spawner_produces_bounded_planes_over_three_seconds() {
        let mut g = Game::new(7);
        for _ in 0..60 {
            g.update(0.05, InputState::default());
        }
        assert!(g.planes.len() >= 2);
        for p in &g.planes {
            assert!((PLANE_SPAWN_X_MIN..=PLANE_SPAWN_X_MAX).contains(&p.pos.x));
            assert!((FALL_SPEED_MIN..=FALL_SPEED_MAX).contains(&p.speed));
        }
    }

    #[test]
    fn plane_lands_at_ground_removed_and_counted() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane {
            pos: Vec2::new(300.0, GROUND_Y - PLANE_HALF_H - 0.5),
            speed: 100.0,
        });
        g.update(0.02, InputState::default());
        assert!(g.planes.is_empty());
        assert_eq!(g.landed, 1);
        assert_eq!(g.landing_flash, LANDING_FLASH_TIME);
        assert_eq!(g.mode, Mode::Playing);
    }

    #[test]
    fn plane_above_ground_keeps_falling() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane {
            pos: Vec2::new(300.0, 100.0),
            speed: 50.0,
        });
        g.update(0.05, InputState::default());
        assert_eq!(g.planes.len(), 1);
        assert_eq!(g.landed, 0);
        assert!((g.planes[0].pos.y - 102.5).abs() < 1e-4);
    }

    #[test]
    fn third_landing_ends_game() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        for expected in 1..=3 {
            g.planes.push(Plane {
                pos: Vec2::new(300.0, GROUND_Y - PLANE_HALF_H - 0.5),
                speed: 100.0,
            });
            g.update(0.02, InputState::default());
            assert_eq!(g.landed, expected);
            assert_eq!(
                g.mode,
                if expected < 3 {
                    Mode::Playing
                } else {
                    Mode::GameOver
                }
            );
        }
    }

    #[test]
    fn multiple_landings_same_frame_never_exceed_three() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.landed = 2;
        g.planes.push(Plane {
            pos: Vec2::new(200.0, GROUND_Y - PLANE_HALF_H - 0.5),
            speed: 100.0,
        });
        g.planes.push(Plane {
            pos: Vec2::new(500.0, GROUND_Y - PLANE_HALF_H - 0.5),
            speed: 100.0,
        });
        g.update(0.02, InputState::default());
        assert_eq!(g.landed, 3);
        assert_eq!(g.mode, Mode::GameOver);
        assert_eq!(g.landing_flash, LANDING_FLASH_TIME);
    }

    #[test]
    fn game_over_freezes_world_and_ignores_input() {
        let mut g = Game::new(1);
        g.mode = Mode::GameOver;
        g.aim = 0.0;
        g.elapsed = 1.0;
        g.spawn_timer = 0.5;
        g.cooldown = 0.1;
        g.landing_flash = LANDING_FLASH_TIME;
        g.planes.push(Plane {
            pos: Vec2::new(300.0, 100.0),
            speed: 100.0,
        });
        g.bullets.push(Bullet {
            pos: Vec2::new(400.0, 200.0),
            vel: Vec2::new(0.0, -700.0),
        });
        g.update(
            0.1,
            InputState {
                rotate_right: true,
                fire: true,
                ..Default::default()
            },
        );
        assert_eq!(g.aim, 0.0);
        assert_eq!(g.elapsed, 1.0);
        assert_eq!(g.spawn_timer, 0.5);
        assert_eq!(g.cooldown, 0.1);
        assert_eq!(g.bullets.len(), 1);
        assert_eq!(g.bullets[0].pos, Vec2::new(400.0, 200.0));
        assert_eq!(g.planes[0].pos, Vec2::new(300.0, 100.0));
        assert!((g.landing_flash - (LANDING_FLASH_TIME - 0.1)).abs() < 1e-6);
    }

    #[test]
    fn restart_clears_state_and_resumes() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.update(
            0.1,
            InputState {
                rotate_right: true,
                fire: true,
                ..Default::default()
            },
        );
        g.landed = 3;
        g.mode = Mode::GameOver;
        g.landing_flash = 0.3;
        g.restart(2);
        assert_eq!(g.mode, Mode::Playing);
        assert_eq!(g.aim, 0.0);
        assert_eq!(g.landed, 0);
        assert_eq!(g.cooldown, 0.0);
        assert_eq!(g.muzzle_flash, 0.0);
        assert_eq!(g.elapsed, 0.0);
        assert_eq!(g.spawn_timer, 0.0);
        assert_eq!(g.landing_flash, 0.0);
        assert!(g.bullets.is_empty());
        assert!(g.planes.is_empty());
        let mut other = Game::new(1);
        assert_ne!(g.rng.next_u64(), other.rng.next_u64());
    }

    #[test]
    fn bullet_hits_plane_scores_and_spawns_particles() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane {
            pos: Vec2::new(500.0, 300.0),
            speed: 0.0,
        });
        g.bullets.push(Bullet {
            pos: Vec2::new(500.0, 300.0),
            vel: Vec2::new(0.0, 0.0),
        });
        g.update(0.01, InputState::default());
        assert!(g.planes.is_empty());
        assert!(g.bullets.is_empty());
        assert_eq!(g.score, HIT_SCORE);
        assert_eq!(g.particles.len(), EXPLOSION_PARTICLES);
        for p in &g.particles {
            assert_eq!(p.age, 0.0);
            assert!((PARTICLE_LIFE_MIN..=PARTICLE_LIFE_MAX).contains(&p.lifetime));
            assert!((PARTICLE_RADIUS_MIN..=PARTICLE_RADIUS_MAX).contains(&p.radius));
            let speed = p.vel.length();
            assert!((PARTICLE_SPEED_MIN - 1e-3..=PARTICLE_SPEED_MAX + 1e-3).contains(&speed));
            assert!(PARTICLE_COLORS.contains(&p.color));
        }
        assert!((g.particles[0].alpha() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn non_overlapping_bullet_misses() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane {
            pos: Vec2::new(500.0, 300.0),
            speed: 0.0,
        });
        g.bullets.push(Bullet {
            pos: Vec2::new(500.0, 340.0),
            vel: Vec2::new(0.0, 0.0),
        });
        g.update(0.01, InputState::default());
        assert_eq!(g.score, 0);
        assert_eq!(g.planes.len(), 1);
        assert_eq!(g.bullets.len(), 1);
        assert!(g.particles.is_empty());
    }

    #[test]
    fn one_plane_only_scores_once_with_two_bullets() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane {
            pos: Vec2::new(500.0, 300.0),
            speed: 0.0,
        });
        g.bullets.push(Bullet {
            pos: Vec2::new(500.0, 300.0),
            vel: Vec2::new(0.0, 0.0),
        });
        g.bullets.push(Bullet {
            pos: Vec2::new(500.0, 300.0),
            vel: Vec2::new(0.0, 0.0),
        });
        g.update(0.01, InputState::default());
        assert_eq!(g.score, HIT_SCORE);
        assert!(g.planes.is_empty());
        assert_eq!(g.particles.len(), EXPLOSION_PARTICLES);
        assert_eq!(g.bullets.len(), 1);
    }

    #[test]
    fn hit_takes_priority_over_landing_in_same_frame() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane {
            pos: Vec2::new(500.0, GROUND_Y - PLANE_HALF_H),
            speed: 0.0,
        });
        g.bullets.push(Bullet {
            pos: Vec2::new(500.0, GROUND_Y - PLANE_HALF_H),
            vel: Vec2::new(0.0, 0.0),
        });
        g.update(0.01, InputState::default());
        assert_eq!(g.score, HIT_SCORE);
        assert_eq!(g.landed, 0);
        assert_eq!(g.mode, Mode::Playing);
        assert!(g.planes.is_empty());
        assert_eq!(g.particles.len(), EXPLOSION_PARTICLES);
    }

    #[test]
    fn hit_detected_at_max_frame_step() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.planes.push(Plane {
            pos: Vec2::new(500.0, 300.0),
            speed: 0.0,
        });
        g.bullets.push(Bullet {
            pos: Vec2::new(500.0, 358.0),
            vel: Vec2::new(0.0, -BULLET_SPEED),
        });
        g.update(DT_MAX, InputState::default());
        assert_eq!(g.score, HIT_SCORE);
        assert!(g.planes.is_empty());
        assert!(g.bullets.is_empty());
    }

    #[test]
    fn off_center_bullet_hits_moving_plane_at_max_frame_step() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        // Plane moves 280 px/s down (14 px/frame) and bullet 700 px/s up (35 px/frame),
        // so relative displacement is 49 px. Relative to the plane the bullet goes from
        // (10, +24.5) to (10, -24.5): both endpoints are ~26.46 px from the centre,
        // but the swept path passes 10 px away and must count as a hit.
        let plane_before = Vec2::new(500.0, 286.0);
        let bullet_before = Vec2::new(510.0, 310.5);
        let plane_after = Vec2::new(500.0, 286.0 + 280.0 * DT_MAX);
        let bullet_after = Vec2::new(510.0, 310.5 - BULLET_SPEED * DT_MAX);
        let hit_radius = BULLET_RADIUS + PLANE_HIT_RADIUS;
        assert!((bullet_before - plane_before).length() > hit_radius);
        assert!((bullet_after - plane_after).length() > hit_radius);
        g.planes.push(Plane {
            pos: plane_before,
            speed: 280.0,
        });
        g.bullets.push(Bullet {
            pos: bullet_before,
            vel: Vec2::new(0.0, -BULLET_SPEED),
        });
        g.update(DT_MAX, InputState::default());
        assert_eq!(g.score, HIT_SCORE);
        assert!(g.planes.is_empty());
        assert!(g.bullets.is_empty());
        assert_eq!(g.particles.len(), EXPLOSION_PARTICLES);
        for p in &g.particles {
            assert!((p.pos - plane_after).length() < 1e-2);
        }
    }

    #[test]
    fn lateral_offset_bullet_misses_at_max_frame_step() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        // Same relative motion as the off-center hit above, shifted to a 26 px lateral
        // offset: the closest swept approach is 26 px > 25 px, so no hit.
        g.planes.push(Plane {
            pos: Vec2::new(500.0, 286.0),
            speed: 280.0,
        });
        g.bullets.push(Bullet {
            pos: Vec2::new(526.0, 310.5),
            vel: Vec2::new(0.0, -BULLET_SPEED),
        });
        g.update(DT_MAX, InputState::default());
        assert_eq!(g.score, 0);
        assert_eq!(g.planes.len(), 1);
        assert_eq!(g.bullets.len(), 1);
        assert!(g.particles.is_empty());
    }

    #[test]
    fn freshly_fired_point_blank_bullet_hits_in_same_frame() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        let muzzle = g.muzzle_pos();
        assert_eq!(muzzle, Vec2::new(480.0, 590.0));
        // Freshly fired bullet starts at the muzzle and moves up 35 px in one DT_MAX
        // frame. The plane sits 10 px to the side: relative positions go from
        // (-10, +24.5) to (-10, -24.5), so both endpoints are ~26.46 px away and only
        // the swept path (10 px from centre) catches the crossing.
        let plane_before = Vec2::new(muzzle.x + 10.0, muzzle.y - 24.5);
        let plane_after = Vec2::new(plane_before.x, plane_before.y + 280.0 * DT_MAX);
        let bullet_after = Vec2::new(muzzle.x, muzzle.y - BULLET_SPEED * DT_MAX);
        let hit_radius = BULLET_RADIUS + PLANE_HIT_RADIUS;
        assert!((muzzle - plane_before).length() > hit_radius);
        assert!((bullet_after - plane_after).length() > hit_radius);
        g.planes.push(Plane {
            pos: plane_before,
            speed: 280.0,
        });
        g.update(
            DT_MAX,
            InputState {
                fire: true,
                ..Default::default()
            },
        );
        assert_eq!(g.score, HIT_SCORE);
        assert!(g.planes.is_empty());
        assert!(g.bullets.is_empty());
        assert_eq!(g.particles.len(), EXPLOSION_PARTICLES);
        for p in &g.particles {
            assert!((p.pos - plane_after).length() < 1e-2);
        }
    }

    #[test]
    fn particles_age_move_and_expire() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.particles.push(Particle {
            pos: Vec2::new(100.0, 100.0),
            vel: Vec2::new(100.0, 0.0),
            age: 0.0,
            lifetime: 0.5,
            radius: 3.0,
            color: PARTICLE_COLORS[0],
        });
        g.update(0.2, InputState::default());
        assert_eq!(g.particles.len(), 1);
        assert!((g.particles[0].age - 0.2).abs() < 1e-6);
        assert!((g.particles[0].pos.x - 120.0).abs() < 1e-3);
        assert!((g.particles[0].alpha() - 0.6).abs() < 1e-5);
        g.update(0.4, InputState::default());
        assert!(g.particles.is_empty());
        let old = Particle {
            pos: Vec2::new(0.0, 0.0),
            vel: Vec2::new(0.0, 0.0),
            age: 2.0,
            lifetime: 1.0,
            radius: 2.0,
            color: PARTICLE_COLORS[0],
        };
        assert_eq!(old.alpha(), 0.0);
    }

    #[test]
    fn particles_keep_fading_in_game_over() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.mode = Mode::GameOver;
        g.particles.push(Particle {
            pos: Vec2::new(100.0, 100.0),
            vel: Vec2::new(50.0, 0.0),
            age: 0.0,
            lifetime: 1.0,
            radius: 3.0,
            color: PARTICLE_COLORS[0],
        });
        g.update(0.1, InputState::default());
        assert_eq!(g.particles.len(), 1);
        assert!((g.particles[0].age - 0.1).abs() < 1e-6);
        assert!((g.particles[0].pos.x - 105.0).abs() < 1e-3);
    }

    #[test]
    fn restart_clears_particles_and_resumes() {
        let mut g = Game::new(1);
        g.spawn_timer = 1000.0;
        g.spawn_explosion(Vec2::new(480.0, 300.0));
        g.score = 10;
        g.landed = 3;
        g.mode = Mode::GameOver;
        g.landing_flash = 0.35;
        assert_eq!(g.particles.len(), EXPLOSION_PARTICLES);
        g.restart(99);
        assert_eq!(g.mode, Mode::Playing);
        assert!(g.particles.is_empty());
        assert_eq!(g.score, 0);
        assert_eq!(g.landed, 0);
        assert_eq!(g.landing_flash, 0.0);
        g.update(0.01, InputState::default());
        assert_eq!(g.planes.len(), 1);
    }
}
