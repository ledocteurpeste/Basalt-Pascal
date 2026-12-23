// src/main.rs
mod game;
mod maze;
mod pacman;
mod ghosts;
mod sound;
mod ui;
mod fruit;
mod highscore;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "PAC-MAN".to_string(),
        window_width: 560,
        window_height: 720,
        window_resizable: false,
        high_dpi: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = game::Game::new().await;
    game.run().await;
}
