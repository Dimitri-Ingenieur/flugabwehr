use macroquad::prelude::*;

mod game;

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
    loop {
        clear_background(BLACK);
        next_frame().await;
    }
}
