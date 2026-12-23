// src/sound.rs
use macroquad::prelude::*;
use macroquad::audio::*;

pub struct SoundManager {
    pub enabled: bool,
}

impl SoundManager {
    pub async fn new() -> Self {
        SoundManager {
            enabled: true,
        }
    }

    pub fn play_chomp(&self) {
        // Pac-Man chomp sound - generated procedurally
        // In a real implementation, you'd load a WAV file
        // For now we use a simple beep
        play_sound(generate_beep(440.0, 0.05), None);
    }

    pub fn play_power_pellet(&self) {
        play_sound(generate_beep(220.0, 0.2), None);
    }

    pub fn play_eat_ghost(&self) {
        play_sound(generate_beep(880.0, 0.15), None);
    }

    pub fn play_death(&self) {
        play_sound(generate_beep(200.0, 0.5), None);
    }

    pub fn play_start(&self) {
        play_sound(generate_beep(660.0, 0.1), None);
    }

    pub fn play_level_complete(&self) {
        play_sound(generate_beep(440.0, 0.3), None);
    }

    pub fn play_extra_life(&self) {
        play_sound(generate_beep(1000.0, 0.2), None);
    }

    pub fn play_eat_fruit(&self) {
        play_sound(generate_beep(550.0, 0.1), None);
    }
}

fn generate_beep(_freq: f32, _duration: f32) -> AudioStream {
    // Placeholder - in production, load actual sound files
    // For now, return a silent stream
    // You would use: load_sound("sounds/chomp.wav")
    AudioStream::default()
}
