mod constants;
mod maze;
mod pacman;
mod ghost;
mod fruit;
mod sound;
mod menu;
mod attract;
mod highscore;
mod renderer;
mod game;

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::time::{Duration, Instant};

use crate::game::Game;
use crate::sound::SoundManager;
use crate::renderer::Renderer;
use crate::constants::*;

fn main() -> Result<(), String> {
    // Initialize SDL2
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;

    let window = video_subsystem
        .window("PAC-MAN", SCALED_WIDTH, SCALED_HEIGHT)
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;

    let canvas = window
        .into_canvas()
        .accelerated()
        .present_vsync()
        .build()
        .map_err(|e| e.to_string())?;

    let mut renderer = Renderer::new(canvas, &ttf_context);

    // Initialize sound
    let sound_manager = SoundManager::new()?;

    // Initialize game
    let mut game = Game::new(sound_manager);

    let mut event_pump = sdl_context.event_pump()?;
    let mut keys = vec![false; 324]; // Key state tracking

    let frame_duration = Duration::from_nanos(1_000_000_000 / FPS as u64);
    let mut last_time = Instant::now();
    let mut accumulator = 0.0f64;

    'running: loop {
        let current_time = Instant::now();
        let frame_time = current_time.duration_since(last_time).as_secs_f64();
        last_time = current_time;
        accumulator += frame_time;

        // Handle events
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } |
                Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                    break 'running;
                }
                Event::KeyDown { keycode: Some(key), repeat, .. } => {
                    if !repeat {
                        game.handle_input(key);
                    }
                    let idx = keycode_to_index(key);
                    if idx < keys.len() {
                        keys[idx] = true;
                    }
                }
                Event::KeyUp { keycode: Some(key), .. } => {
                    let idx = keycode_to_index(key);
                    if idx < keys.len() {
                        keys[idx] = false;
                    }
                }
                _ => {}
            }
        }

        // Fixed timestep updates
        while accumulator >= 1.0 / FPS as f64 {
            game.update(1.0 / FPS as f64, &keys);
            accumulator -= 1.0 / FPS as f64;
        }

        // Render
        game.render(&mut renderer);
        renderer.render_fast();
    }

    Ok(())
}

fn keycode_to_index(key: Keycode) -> usize {
    match key {
        Keycode::Up => 0,
        Keycode::Down => 1,
        Keycode::Left => 2,
        Keycode::Right => 3,
        Keycode::Return => 4,
        Keycode::Space => 5,
        _ => 323, // Out of bounds, won't set anything
    }
}
