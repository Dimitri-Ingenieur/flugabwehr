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

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = game::Game::new(1);
    loop {
        let dt = game::clamp_dt(get_frame_time());
        game.update(dt, game::InputState::default());
        render::draw(&game);
        next_frame().await;
    }
}
