use std::time::{SystemTime, UNIX_EPOCH};

use macroquad::prelude::*;

mod game;
mod render;

fn window_conf() -> Conf {
    Conf {
        window_title: "FLUGABWEHR".to_owned(),
        window_width: 960,
        window_height: 720,
        window_resizable: false,
        ..Default::default()
    }
}

fn initial_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x1234_5678_9ABC_DEF0)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut seed = initial_seed();
    let mut game = game::Game::new(seed);
    loop {
        if is_key_pressed(KeyCode::Escape) {
            macroquad::miniquad::window::quit();
            return;
        }
        if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::Enter) {
            seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
            game.restart(seed);
        }
        let input = game::InputState {
            rotate_left: is_key_down(KeyCode::Left),
            rotate_right: is_key_down(KeyCode::Right),
            fire: is_key_down(KeyCode::Space),
        };
        let dt = game::clamp_dt(get_frame_time());
        game.update(dt, input);
        render::draw(&game);
        next_frame().await;
    }
}
