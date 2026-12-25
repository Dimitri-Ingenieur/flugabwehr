use std::sync::OnceLock;

use macroquad::prelude::*;

use crate::game::{
    Game, Mode, Rng, BARREL_LEN, BULLET_RADIUS, CANNON_PIVOT, GROUND_Y, LANDING_FLASH_TIME,
    MUZZLE_FLASH_TIME, PLANE_HALF_H, VIEW_H, VIEW_W,
};

const OUTLINE: Color = Color::new(0.05, 0.04, 0.09, 1.0);
const GROUND: Color = Color::new(0.07, 0.06, 0.10, 1.0);
const HORIZON: Color = Color::new(1.0, 0.74, 0.48, 1.0);
const HUD_TEXT: Color = Color::new(0.96, 0.96, 1.0, 1.0);
const HINT_TEXT: Color = Color::new(0.90, 0.91, 0.95, 1.0);
const SHADOW: Color = Color::new(0.0, 0.0, 0.0, 0.75);

const PLANE_BODY: Color = Color::new(0.84, 0.87, 0.93, 1.0);
const PLANE_RED: Color = Color::new(0.90, 0.16, 0.20, 1.0);

const BASE_GRAY: Color = Color::new(0.55, 0.57, 0.62, 1.0);
const BARREL_GRAY: Color = Color::new(0.80, 0.82, 0.86, 1.0);
const BARREL_HIGHLIGHT: Color = Color::new(0.96, 0.97, 1.0, 1.0);

const SKY_BANDS: usize = 96;
const STAR_COUNT: usize = 60;
const STAR_SEED: u64 = 0x57A2_5EED;

const HUD_FONT_SIZE: u16 = 28;
const HUD_MARGIN: f32 = 22.0;
const HUD_BASELINE_Y: f32 = 42.0;
const HINT_FONT_SIZE: u16 = 20;

pub fn draw(game: &Game) {
    clear_background(Color::new(0.0, 0.0, 0.0, 1.0));
    draw_sky();
    draw_stars();
    draw_ground();
    for plane in &game.planes {
        draw_plane(plane.pos);
    }
    draw_bullets(game);
    draw_cannon(game);
    draw_particles(game);
    draw_muzzle_flash(game);
    draw_landing_flash(game);
    draw_hud(game);
    if game.mode == Mode::GameOver {
        draw_game_over(game);
    }
}

fn draw_sky() {
    let band_h = GROUND_Y / SKY_BANDS as f32;
    for i in 0..SKY_BANDS {
        let t = (i as f32 + 0.5) / SKY_BANDS as f32;
        // The extra pixel overlaps the next band so no seams appear.
        draw_rectangle(0.0, i as f32 * band_h, VIEW_W, band_h + 1.0, sky_color(t));
    }
}

fn sky_color(t: f32) -> Color {
    const TOP: [f32; 3] = [0.02, 0.03, 0.11];
    const MID: [f32; 3] = [0.15, 0.08, 0.31];
    const HORIZON_GLOW: [f32; 3] = [0.64, 0.26, 0.36];
    let t = t.clamp(0.0, 1.0);
    let (from, to, k) = if t < 0.55 {
        (TOP, MID, t / 0.55)
    } else {
        (MID, HORIZON_GLOW, (t - 0.55) / 0.45)
    };
    Color::new(
        from[0] + (to[0] - from[0]) * k,
        from[1] + (to[1] - from[1]) * k,
        from[2] + (to[2] - from[2]) * k,
        1.0,
    )
}

struct Star {
    x: f32,
    y: f32,
    radius: f32,
    color: Color,
}

fn stars() -> &'static [Star] {
    static STARS: OnceLock<Vec<Star>> = OnceLock::new();
    STARS.get_or_init(|| {
        let mut rng = Rng::new(STAR_SEED);
        let mut stars = Vec::with_capacity(STAR_COUNT);
        for _ in 0..STAR_COUNT {
            let brightness = rng.range_f32(0.55, 1.0);
            stars.push(Star {
                x: rng.range_f32(6.0, VIEW_W - 6.0),
                y: rng.range_f32(6.0, GROUND_Y - 24.0),
                radius: rng.range_f32(0.8, 2.0),
                color: Color::new(
                    brightness,
                    brightness,
                    (brightness * 0.95 + 0.05).min(1.0),
                    0.9,
                ),
            });
        }
        stars
    })
}

fn draw_stars() {
    for star in stars() {
        draw_circle(star.x, star.y, star.radius, star.color);
    }
}

fn draw_ground() {
    draw_rectangle(0.0, GROUND_Y, VIEW_W, VIEW_H - GROUND_Y, GROUND);
    draw_line(0.0, GROUND_Y, VIEW_W, GROUND_Y, 3.0, HORIZON);
}

fn draw_plane(pos: crate::game::Vec2) {
    let c = Vec2::new(pos.x, pos.y);
    let at = |dx: f32, dy: f32| Vec2::new(c.x + dx, c.y + dy);

    // Dark outline layer: slightly larger than the bright body.
    fill_quad(
        at(-11.0, -16.0),
        at(11.0, -16.0),
        at(8.5, -11.0),
        at(-8.5, -11.0),
        OUTLINE,
    );
    for side in [-1.0_f32, 1.0] {
        fill_quad(
            at(side * 4.0, -11.0),
            at(side * 29.0, -6.0),
            at(side * 23.5, 4.0),
            at(side * 4.0, 1.0),
            OUTLINE,
        );
    }
    draw_rectangle(c.x - 8.0, c.y - 16.0, 16.0, 26.0, OUTLINE);
    draw_triangle(at(-8.0, 8.0), at(8.0, 8.0), at(0.0, PLANE_HALF_H), OUTLINE);

    // Bright frontal silhouette: symmetric wings, centered fuselage, nose down.
    fill_quad(
        at(-9.0, -14.0),
        at(9.0, -14.0),
        at(7.0, -12.0),
        at(-7.0, -12.0),
        PLANE_BODY,
    );
    for side in [-1.0_f32, 1.0] {
        fill_quad(
            at(side * 5.0, -9.0),
            at(side * 27.0, -5.0),
            at(side * 22.0, 2.0),
            at(side * 5.0, -1.0),
            PLANE_BODY,
        );
    }
    draw_rectangle(c.x - 6.0, c.y - 14.0, 12.0, 22.0, PLANE_BODY);
    draw_triangle(
        at(-6.0, 6.0),
        at(6.0, 6.0),
        at(0.0, PLANE_HALF_H - 2.0),
        PLANE_BODY,
    );

    // Red accents: wing tips, tail band, roundel and nose tip.
    for side in [-1.0_f32, 1.0] {
        fill_quad(
            at(side * 27.0, -5.0),
            at(side * 23.07, -5.72),
            at(side * 18.06, 1.30),
            at(side * 22.0, 2.0),
            PLANE_RED,
        );
    }
    draw_rectangle(c.x - 6.0, c.y - 14.0, 12.0, 3.0, PLANE_RED);
    draw_circle(c.x, c.y - 1.0, 3.5, PLANE_RED);
    draw_triangle(
        at(-2.14, 15.0),
        at(2.14, 15.0),
        at(0.0, PLANE_HALF_H - 2.0),
        PLANE_RED,
    );
}

fn draw_bullets(game: &Game) {
    for bullet in &game.bullets {
        let x = bullet.pos.x;
        let y = bullet.pos.y;
        draw_circle(x, y, BULLET_RADIUS * 2.4, Color::new(1.0, 0.85, 0.2, 0.18));
        draw_circle(x, y, BULLET_RADIUS * 1.6, Color::new(1.0, 0.88, 0.3, 0.38));
        draw_circle(x, y, BULLET_RADIUS, Color::new(1.0, 0.93, 0.45, 1.0));
        draw_circle(x, y, BULLET_RADIUS * 0.45, Color::new(1.0, 1.0, 0.85, 1.0));
    }
}

fn draw_cannon(game: &Game) {
    let pivot = Vec2::new(CANNON_PIVOT.x, CANNON_PIVOT.y);

    // Gray pedestal standing on the ground.
    fill_quad(
        Vec2::new(pivot.x - 34.0, GROUND_Y + 2.0),
        Vec2::new(pivot.x + 34.0, GROUND_Y + 2.0),
        Vec2::new(pivot.x + 20.0, pivot.y - 10.0),
        Vec2::new(pivot.x - 20.0, pivot.y - 10.0),
        OUTLINE,
    );
    fill_quad(
        Vec2::new(pivot.x - 30.0, GROUND_Y + 1.0),
        Vec2::new(pivot.x + 30.0, GROUND_Y + 1.0),
        Vec2::new(pivot.x + 17.5, pivot.y - 7.5),
        Vec2::new(pivot.x - 17.5, pivot.y - 7.5),
        BASE_GRAY,
    );

    // Thick bright barrel with dark contour, rotated along aim_dir().
    let dir = Vec2::new(game.aim_dir().x, game.aim_dir().y);
    let muzzle = pivot + dir * BARREL_LEN;
    draw_line(pivot.x, pivot.y, muzzle.x, muzzle.y, 15.0, OUTLINE);
    draw_line(pivot.x, pivot.y, muzzle.x, muzzle.y, 11.0, BARREL_GRAY);
    draw_line(pivot.x, pivot.y, muzzle.x, muzzle.y, 4.0, BARREL_HIGHLIGHT);
    let rim = Vec2::new(-dir.y, dir.x) * 8.0;
    draw_line(
        muzzle.x - rim.x,
        muzzle.y - rim.y,
        muzzle.x + rim.x,
        muzzle.y + rim.y,
        4.0,
        OUTLINE,
    );

    // Pivot hub covers the base of the barrel.
    draw_circle(pivot.x, pivot.y, 16.0, OUTLINE);
    draw_circle(pivot.x, pivot.y, 12.0, BASE_GRAY);
    draw_circle(pivot.x - 3.0, pivot.y - 3.0, 3.5, BARREL_HIGHLIGHT);
}

fn draw_particles(game: &Game) {
    for particle in &game.particles {
        draw_circle(
            particle.pos.x,
            particle.pos.y,
            particle.radius,
            Color::new(
                particle.color[0],
                particle.color[1],
                particle.color[2],
                particle.alpha(),
            ),
        );
    }
}

fn draw_muzzle_flash(game: &Game) {
    if game.muzzle_flash <= 0.0 {
        return;
    }
    let frac = (game.muzzle_flash / MUZZLE_FLASH_TIME).clamp(0.0, 1.0);
    let muzzle = game.muzzle_pos();
    let m = Vec2::new(muzzle.x, muzzle.y);
    let dir = Vec2::new(game.aim_dir().x, game.aim_dir().y);
    let perp = Vec2::new(-dir.y, dir.x) * 5.0;

    draw_circle(
        m.x,
        m.y,
        4.0 + 9.0 * frac,
        Color::new(1.0, 0.86, 0.35, 0.35 * frac),
    );
    let tip = m + dir * (4.0 + 14.0 * frac);
    draw_triangle(m + perp, m - perp, tip, Color::new(1.0, 0.93, 0.65, frac));
    draw_circle(
        m.x,
        m.y,
        1.5 + 4.0 * frac,
        Color::new(1.0, 0.98, 0.86, frac),
    );
}

fn draw_landing_flash(game: &Game) {
    if game.landing_flash <= 0.0 {
        return;
    }
    let alpha = 0.35 * (game.landing_flash / LANDING_FLASH_TIME).clamp(0.0, 1.0);
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color::new(1.0, 0.1, 0.1, alpha));
}

fn draw_hud(game: &Game) {
    let score_text = format!("PUNKTE: {}", game.score);
    draw_text_shadowed(
        &score_text,
        HUD_MARGIN,
        HUD_BASELINE_Y,
        HUD_FONT_SIZE,
        HUD_TEXT,
    );

    let landings_text = format!("LANDUNGEN: {}/3", game.landed);
    let landings_width = measure_text(&landings_text, None, HUD_FONT_SIZE, 1.0).width;
    draw_text_shadowed(
        &landings_text,
        VIEW_W - HUD_MARGIN - landings_width,
        HUD_BASELINE_Y,
        HUD_FONT_SIZE,
        HUD_TEXT,
    );

    let hint = "PFEILTASTEN: DREHEN | LEERTASTE: FEUERN | R: NEUSTART | ESC: BEENDEN";
    let hint_width = measure_text(hint, None, HINT_FONT_SIZE, 1.0).width;
    draw_text_shadowed(
        hint,
        (VIEW_W - hint_width) / 2.0,
        VIEW_H - 18.0,
        HINT_FONT_SIZE,
        HINT_TEXT,
    );
}

fn draw_game_over(game: &Game) {
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_centered_text("GAME OVER", 300.0, 64, Color::new(1.0, 0.40, 0.36, 1.0));
    let score_text = format!("PUNKTE: {}", game.score);
    draw_centered_text(&score_text, 368.0, 32, HUD_TEXT);
    draw_centered_text("3 FLUGZEUGE GELANDET", 414.0, 28, HUD_TEXT);
    draw_centered_text("R: NEUSTART | ESC: BEENDEN", 476.0, 24, HINT_TEXT);
}

fn fill_quad(a: Vec2, b: Vec2, c: Vec2, d: Vec2, color: Color) {
    draw_triangle(a, b, c, color);
    draw_triangle(a, c, d, color);
}

fn draw_text_shadowed(text: &str, x: f32, y: f32, font_size: u16, color: Color) {
    let size = font_size as f32;
    draw_text(text, x + 2.0, y + 2.0, size, SHADOW);
    draw_text(text, x, y, size, color);
}

fn draw_centered_text(text: &str, baseline_y: f32, font_size: u16, color: Color) {
    let width = measure_text(text, None, font_size, 1.0).width;
    draw_text_shadowed(text, (VIEW_W - width) / 2.0, baseline_y, font_size, color);
}
