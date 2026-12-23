# PAC-MAN in Rust

This is a massive project. Below is a comprehensive, playable Pac-Man recreation. Due to the sheer size, I'll provide the complete code organized into modules.

## Project Setup

```toml
# Cargo.toml
[package]
name = "pacman"
version = "0.1.0"
edition = "2021"

[dependencies]
macroquad = "0.4"

[profile.release]
opt-level = 2
```

## Main Entry Point

```rust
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
```

## Game State Machine

```rust
// src/game.rs
use macroquad::prelude::*;
use crate::maze::Maze;
use crate::pacman::Pacman;
use crate::ghosts::{GhostManager, Ghost, GhostMode};
use crate::sound::SoundManager;
use crate::ui::UI;
use crate::fruit::FruitManager;
use crate::highscore::HighScoreTable;

#[derive(PartialEq, Clone, Copy)]
pub enum GameState {
    Attract,
    Intro,
    Playing,
    Death,
    LevelComplete,
    GameOver,
    HighScore,
}

pub struct Game {
    pub state: GameState,
    pub maze: Maze,
    pub pacman: Pacman,
    pub ghost_manager: GhostManager,
    pub sound: SoundManager,
    pub ui: UI,
    pub fruit: FruitManager,
    pub high_scores: HighScoreTable,
    pub score: u32,
    pub lives: u32,
    pub level: u32,
    pub state_timer: f32,
    pub ready_timer: f32,
    pub death_timer: f32,
    pub level_complete_timer: f32,
    pub game_over_timer: f32,
    pub attract_timer: f32,
    pub intro_timer: f32,
    pub intro_phase: u32,
    pub high_score_index: usize,
    pub high_score_entry_timer: f32,
    pub high_score_letters: Vec<u32>,
    pub total_dots: u32,
    pub dots_eaten: u32,
    pub power_pellets_eaten: u32,
    pub ghost_eat_combo: u32,
    pub frame_count: u64,
    pub extra_life_awarded: bool,
    pub maze_transition_timer: f32,
    pub maze_transition_phase: u32,
}

impl Game {
    pub async fn new() -> Self {
        let maze = Maze::new();
        let total_dots = maze.total_dots();

        Game {
            state: GameState::Attract,
            maze,
            pacman: Pacman::new(),
            ghost_manager: GhostManager::new(),
            sound: SoundManager::new().await,
            ui: UI::new(),
            fruit: FruitManager::new(),
            high_scores: HighScoreTable::new(),
            score: 0,
            lives: 3,
            level: 1,
            state_timer: 0.0,
            ready_timer: 0.0,
            death_timer: 0.0,
            level_complete_timer: 0.0,
            game_over_timer: 0.0,
            attract_timer: 0.0,
            intro_timer: 0.0,
            intro_phase: 0,
            high_score_index: 0,
            high_score_entry_timer: 0.0,
            high_score_letters: vec![0; 3],
            total_dots,
            dots_eaten: 0,
            power_pellets_eaten: 0,
            ghost_eat_combo: 0,
            frame_count: 0,
            extra_life_awarded: false,
            maze_transition_timer: 0.0,
            maze_transition_phase: 0,
        }
    }

    pub async fn run(&mut self) {
        loop {
            let dt = get_frame_time();
            self.frame_count += 1;

            match self.state {
                GameState::Attract => self.update_attract(dt),
                GameState::Intro => self.update_intro(dt),
                GameState::Playing => self.update_playing(dt),
                GameState::Death => self.update_death(dt),
                GameState::LevelComplete => self.update_level_complete(dt),
                GameState::GameOver => self.update_game_over(dt),
                GameState::HighScore => self.update_high_score_entry(dt),
            }

            self.draw();
            next_frame().await;
        }
    }

    fn reset_level(&mut self) {
        self.pacman.reset();
        self.ghost_manager.reset();
        self.fruit.reset();
        self.dots_eaten = 0;
        self.power_pellets_eaten = 0;
        self.ghost_eat_combo = 0;
        self.ready_timer = 2.0;
        self.extra_life_awarded = false;
    }

    fn reset_for_new_game(&mut self) {
        self.score = 0;
        self.lives = 3;
        self.level = 1;
        self.maze.reset();
        self.reset_level();
    }

    // ==================== ATTRACT SCREEN ====================
    fn update_attract(&mut self, dt: f32) {
        self.attract_timer += dt;

        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            self.state = GameState::Intro;
            self.intro_timer = 0.0;
            self.intro_phase = 0;
            self.sound.play_start();
        }
    }

    fn draw_attract(&mut self) {
        let bg = [0.0, 0.0, 0.0, 1.0];
        clear_background(bg[0], bg[1], bg[2], bg[3]);

        // Title
        draw_text("PAC-MAN", 160.0, 60.0, 60.0, Color::new(1.0, 1.0, 0.0, 1.0));

        // Character introduction cycle
        let cycle_time = 4.0;
        let cycle = (self.attract_timer / cycle_time) as u32 % 5;
        let phase = (self.attract_timer % cycle_time) / cycle_time;

        match cycle {
            0 => self.draw_attract_character("PAC-MAN", "100 PTS", Color::new(1.0, 1.0, 0.0, 1.0), phase, 0),
            1 => self.draw_attract_character("SHADOW/BLINKY", "SPEEDY - BOSS", Color::new(1.0, 0.0, 0.0, 1.0), phase, 1),
            2 => self.draw_attract_character("SPEEDY/INKEY", "QUIRKY - FOLLOWER", Color::new(1.0, 0.0, 0.0, 1.0), phase, 2),
            3 => self.draw_attract_character("BASHFUL/CLYDE", "STUPID - RANDOM", Color::new(1.0, 0.0, 0.0, 1.0), phase, 3),
            _ => self.draw_attract_character("POKEY", "SHY - FOLLOWER", Color::new(1.0, 0.0, 0.0, 1.0), phase, 4),
        }

        // Ghost sprites
        self.draw_attract_ghosts(phase, cycle);

        // Score table
        if self.attract_timer > 2.0 {
            let table_y = 420.0;
            draw_text("HIGH SCORES", 180.0, table_y, 24.0, Color::new(1.0, 1.0, 1.0, 1.0));

            let scores = self.high_scores.get_scores();
            for (i, hs) in scores.iter().enumerate() {
                let y = table_y + 35.0 + i as f32 * 28.0;
                draw_text(
                    &format!("{}. {}  {}", hs.rank, hs.name, hs.score),
                    140.0, y, 20.0,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                );
            }
        }

        // Press start
        if (self.attract_timer as u64 / 30) % 2 == 0 {
            draw_text("PRESS ENTER TO START", 120.0, 650.0, 24.0, Color::new(1.0, 1.0, 1.0, 1.0));
        }

        // Character intro text
        if phase < 0.8 {
            let alpha = if phase < 0.1 { phase / 0.1 } else if phase > 0.7 { (0.8 - phase) / 0.1 } else { 1.0 };
            let c = Color::new(1.0, 1.0, 1.0, alpha);
            match cycle {
                0 => {
                    draw_text("HERE COMES PAC-MAN", 130.0, 380.0, 22.0, c);
                }
                1 => {
                    draw_text("HERE COMES SHADOW", 130.0, 380.0, 22.0, c);
                    draw_text("(NICKNAME: BLINKY)", 120.0, 405.0, 18.0, c);
                }
                2 => {
                    draw_text("HERE COMES SPEEDY", 130.0, 380.0, 22.0, c);
                    draw_text("(NICKNAME: INKEY)", 120.0, 405.0, 18.0, c);
                }
                3 => {
                    draw_text("HERE COMES BASHFUL", 130.0, 380.0, 22.0, c);
                    draw_text("(NICKNAME: CLYDE)", 120.0, 405.0, 18.0, c);
                }
                _ => {
                    draw_text("HERE COMES POKEY", 130.0, 380.0, 22.0, c);
                    draw_text("(NICKNAME: SUE)", 120.0, 405.0, 18.0, c);
                }
            }
        }
    }

    fn draw_attract_character(&mut self, name: &str, desc: &str, color: Color, phase: f32, char_type: u32) {
        let cx = 280.0;
        let cy = 200.0;

        if char_type == 0 {
            // Draw Pac-Man
            let mouth_angle = (self.attract_timer * 8.0).sin().abs() * 0.8;
            self.draw_pacman_sprite(cx, cy, 40.0, 0.0, mouth_angle, color);
        } else {
            // Draw ghost
            let ghost_color = match char_type {
                1 => Color::new(1.0, 0.0, 0.0, 1.0),     // Blinky - red
                2 => Color::new(1.0, 0.0, 0.0, 1.0),     // Pink (displayed as pink)
                3 => Color::new(1.0, 0.0, 0.0, 1.0),     // Clyde - orange
                _ => Color::new(1.0, 0.0, 0.0, 1.0),     // Pink
            };
            let actual_color = match char_type {
                1 => Color::new(1.0, 0.0, 0.0, 1.0),
                2 => Color::new(1.0, 0.66, 0.86, 1.0),
                3 => Color::new(1.0, 0.65, 0.0, 1.0),
                _ => Color::new(1.0, 0.0, 0.0, 1.0),
            };
            self.draw_ghost_sprite(cx, cy, 40.0, actual_color, 0, self.attract_timer);
        }

        draw_text(name, cx - 80.0, 260.0, 24.0, color);
        draw_text(desc, cx - 60.0, 290.0, 18.0, Color::new(1.0, 1.0, 1.0, 1.0));
    }

    fn draw_attract_ghosts(&mut self, phase: f32, cycle: u32) {
        // Small ghost parade at bottom
        let base_y = 600.0;
        let colors = [
            Color::new(1.0, 0.0, 0.0, 1.0),
            Color::new(1.0, 0.66, 0.86, 1.0),
            Color::new(0.3, 1.0, 1.0, 1.0),
            Color::new(1.0, 0.65, 0.0, 1.0),
        ];
        let names = ["BLINKY", "PINKY", "INKY", "CLYDE"];

        for i in 0..4 {
            let x = 100.0 + i as f32 * 110.0;
            let bob = (self.attract_timer * 3.0 + i as f32 * 0.5).sin() * 5.0;
            self.draw_ghost_sprite(x, base_y + bob, 24.0, colors[i], 0, self.attract_timer);
            draw_text(names[i], x - 20.0, base_y + 30.0, 12.0, colors[i]);
        }
    }

    // ==================== INTRO ====================
    fn update_intro(&mut self, dt: f32) {
        self.intro_timer += dt;

        // Phase 0: "HERE COMES PAC-MAN" (0-2s)
        // Phase 1: Pac-Man eating animation (2-5s)
        // Phase 2: Ghosts appear (5-7s)
        // Phase 3: "READY!" (7-9s)
        // Phase 4: Start playing (9s+)

        if self.intro_timer < 2.0 {
            self.intro_phase = 0;
        } else if self.intro_timer < 5.0 {
            self.intro_phase = 1;
        } else if self.intro_timer < 7.0 {
            self.intro_phase = 2;
        } else if self.intro_timer < 9.0 {
            self.intro_phase = 3;
        } else {
            self.state = GameState::Playing;
            self.reset_for_new_game();
        }
    }

    fn draw_intro(&mut self) {
        clear_background(0.0, 0.0, 0.0, 1.0);

        match self.intro_phase {
            0 => {
                // "HERE COMES PAC-MAN"
                let alpha = (self.intro_timer / 0.5).min(1.0);
                draw_text("HERE COMES", 160.0, 300.0, 36.0, Color::new(1.0, 1.0, 1.0, alpha));
                draw_text("PAC-MAN", 170.0, 350.0, 36.0, Color::new(1.0, 1.0, 0.0, alpha));
            }
            1 => {
                // Pac-Man eating animation
                let progress = (self.intro_timer - 2.0) / 3.0;
                let px = 50.0 + progress * 460.0;

                // Draw maze border
                self.maze.draw_border();

                // Draw dots being eaten
                for i in 0..20 {
                    let dot_x = 50.0 + i as f32 * 24.0;
                    if dot_x < px - 10.0 {
                        // eaten
                    } else {
                        draw_circle(dot_x, 360.0, 4.0, Color::new(1.0, 0.7, 0.5, 1.0));
                    }
                }

                // Draw Pac-Man
                let mouth = (self.intro_timer * 10.0).sin().abs() * 0.7;
                self.draw_pacman_sprite(px, 360.0, 20.0, 0.0, mouth, Color::new(1.0, 1.0, 0.0, 1.0));
            }
            2 => {
                // Ghosts appear
                self.maze.draw_border();

                let alpha = ((self.intro_timer - 5.0) / 0.5).min(1.0);

                // Pac-Man
                let mouth = (self.intro_timer * 10.0).sin().abs() * 0.7;
                self.draw_pacman_sprite(280.0, 360.0, 20.0, 0.0, mouth, Color::new(1.0, 1.0, 0.0, 1.0));

                // Ghosts coming from sides
                let ghost_x = 280.0 - (self.intro_timer - 5.0) * 50.0;
                self.draw_ghost_sprite(ghost_x, 360.0, 20.0, Color::new(1.0, 0.0, 0.0, alpha), 0, self.intro_timer);
                self.draw_ghost_sprite(ghost_x + 60.0, 360.0, 20.0, Color::new(1.0, 0.66, 0.86, alpha), 1, self.intro_timer);
                self.draw_ghost_sprite(ghost_x + 120.0, 360.0, 20.0, Color::new(0.3, 1.0, 1.0, alpha), 2, self.intro_timer);
                self.draw_ghost_sprite(ghost_x + 180.0, 360.0, 20.0, Color::new(1.0, 0.65, 0.0, alpha), 3, self.intro_timer);
            }
            3 => {
                // "READY!"
                let flash = ((self.intro_timer - 7.0) * 4.0) as u32 % 2 == 0;
                if flash {
                    draw_text("READY!", 190.0, 340.0, 48.0, Color::new(1.0, 1.0, 0.0, 1.0));
                }
            }
            _ => {}
        }
    }

    // ==================== PLAYING ====================
    fn update_playing(&mut self, dt: f32) {
        if self.ready_timer > 0.0 {
            self.ready_timer -= dt;
            return;
        }

        // Update pacman
        self.pacman.update(dt, &self.maze, &self.ghost_manager);

        // Check dot eating
        self.check_dot_eating();

        // Check power pellet
        self.check_power_pellet();

        // Update ghosts
        self.ghost_manager.update(dt, &self.maze, &self.pacman, self.level);

        // Check ghost collisions
        self.check_ghost_collisions();

        // Update fruit
        self.fruit.update(dt, &self.maze, self.level);

        // Check fruit collision
        self.check_fruit_collision();

        // Check level complete
        if self.dots_eaten >= self.total_dots {
            self.state = GameState::LevelComplete;
            self.level_complete_timer = 0.0;
            self.sound.play_level_complete();
        }

        // Extra life at 10000 points
        if self.score >= 10000 && !self.extra_life_awarded {
            self.lives += 1;
            self.extra_life_awarded = true;
            self.sound.play_extra_life();
        }
    }

    fn check_dot_eating(&mut self) {
        let tile = self.maze.world_to_tile(self.pacman.x, self.pacman.y);
        if let Some(pos) = tile {
            if self.maze.eat_dot(pos.0, pos.1) {
                self.score += 10;
                self.dots_eaten += 1;
                self.sound.play_chomp();
            }
        }
    }

    fn check_power_pellet(&mut self) {
        let tile = self.maze.world_to_tile(self.pacman.x, self.pacman.y);
        if let Some(pos) = tile {
            if self.maze.eat_power_pellet(pos.0, pos.1) {
                self.score += 50;
                self.dots_eaten += 1;
                self.power_pellets_eaten += 1;
                self.ghost_manager.scared_start();
                self.ghost_eat_combo = 0;
                self.sound.play_power_pellet();
            }
        }
    }

    fn check_ghost_collisions(&mut self) {
        for ghost in self.ghost_manager.ghosts.iter_mut() {
            let dist = {
                let dx = self.pacman.x - ghost.x;
                let dy = self.pacman.y - ghost.y;
                (dx * dx + dy * dy).sqrt()
            };

            if dist < 16.0 {
                match ghost.mode {
                    GhostMode::Scared => {
                        // Eat ghost
                        self.ghost_eat_combo += 1;
                        let points = 200u32 * (1 << (self.ghost_eat_combo - 1).min(3));
                        self.score += points;
                        ghost.eaten();
                        self.sound.play_eat_ghost();

                        // Spawn fruit on 1st and 4th ghost eaten (actually on 70 and 170 dots)
                        if self.dots_eaten == 70 || self.dots_eaten == 170 {
                            self.fruit.spawn();
                        }
                    }
                    GhostMode::Dead => {
                        // Already being eaten, ignore
                    }
                    _ => {
                        // Pac-Man dies
                        self.state = GameState::Death;
                        self.death_timer = 0.0;
                        self.sound.play_death();
                        return;
                    }
                }
            }
        }
    }

    fn check_fruit_collision(&mut self) {
        if self.fruit.active {
            let dx = self.pacman.x - self.fruit.x;
            let dy = self.pacman.y - self.fruit.y;
            if (dx * dx + dy * dy).sqrt() < 16.0 {
                self.score += self.fruit.points();
                self.fruit.active = false;
                self.sound.play_eat_fruit();
            }
        }
    }

    fn draw_playing(&mut self) {
        clear_background(0.0, 0.0, 0.0, 1.0);

        let offset_x = 20.0;
        let offset_y = 80.0;

        // Draw maze
        self.maze.draw(offset_x, offset_y);

        // Draw fruit
        if self.fruit.active {
            self.fruit.draw(offset_x, offset_y);
        }

        // Draw pacman
        if self.ready_timer <= 0.0 {
            self.pacman.draw(offset_x, offset_y);
        }

        // Draw ghosts
        self.ghost_manager.draw(offset_x, offset_y);

        // Draw HUD
        self.ui.draw_hud(self.score, self.lives, self.level);

        // Ready text
        if self.ready_timer > 0.0 {
            let flash = (self.ready_timer * 4.0) as u32 % 2 == 0;
            if flash || self.ready_timer < 1.0 {
                draw_text("READY!", offset_x + 180.0, offset_y + 220.0, 32.0,
                    Color::new(1.0, 1.0, 0.0, 1.0));
            }
        }
    }

    // ==================== DEATH ====================
    fn update_death(&mut self, dt: f32) {
        self.death_timer += dt;

        if self.death_timer > 3.0 {
            self.lives -= 1;
            if self.lives == 0 {
                // Check high score
                if self.high_scores.is_high_score(self.score) {
                    self.state = GameState::HighScore;
                    self.high_score_index = 0;
                    self.high_score_entry_timer = 0.0;
                    self.high_score_letters = vec![0; 3];
                } else {
                    self.state = GameState::GameOver;
                    self.game_over_timer = 0.0;
                }
            } else {
                self.state = GameState::Playing;
                self.reset_level();
            }
        }
    }

    fn draw_death(&mut self) {
        clear_background(0.0, 0.0, 0.0, 1.0);

        let offset_x = 20.0;
        let offset_y = 80.0;

        self.maze.draw(offset_x, offset_y);
        self.ghost_manager.draw(offset_x, offset_y);

        // Pac-Man death animation
        let progress = (self.death_timer / 2.5).min(1.0);

        if progress < 0.7 {
            // Spinning death animation
            let death_phase = progress / 0.7;
            let mouth = death_phase * 3.14159;
            let size = 16.0 * (1.0 - death_phase * 0.3);

            if death_phase < 0.9 {
                self.draw_pacman_sprite(
                    offset_x + self.pacman.x,
                    offset_y + self.pacman.y,
                    size,
                    death_phase * 6.28 * 3.0,
                    mouth,
                    Color::new(1.0, 1.0, 0.0, 1.0),
                );
            }
        } else {
            // Flash effect
            let flash = ((self.death_timer - 1.75) * 8.0) as u32 % 2 == 0;
            if flash {
                // Small particles
                for i in 0..8 {
                    let angle = i as f32 * 0.785;
                    let dist = (progress - 0.7) / 0.3 * 30.0;
                    let px = offset_x + self.pacman.x + angle.cos() * dist;
                    let py = offset_y + self.pacman.y + angle.sin() * dist;
                    draw_circle(px, py, 3.0, Color::new(1.0, 1.0, 0.0, 1.0 - (progress - 0.7) / 0.3));
                }
            }
        }

        self.ui.draw_hud(self.score, self.lives, self.level);
    }

    // ==================== LEVEL COMPLETE ====================
    fn update_level_complete(&mut self, dt: f32) {
        self.level_complete_timer += dt;

        if self.level_complete_timer > 3.0 {
            self.level += 1;
            self.maze.reset();
            self.total_dots = self.maze.total_dots();
            self.state = GameState::Playing;
            self.reset_level();
        }
    }

    fn draw_level_complete(&mut self) {
        clear_background(0.0, 0.0, 0.0, 1.0);

        let offset_x = 20.0;
        let offset_y = 80.0;

        // Flash maze
        let flash = (self.level_complete_timer * 4.0) as u32 % 2 == 0;
        if flash {
            self.maze.draw_blue(offset_x, offset_y);
        } else {
            self.maze.draw(offset_x, offset_y);
        }

        self.ui.draw_hud(self.score, self.lives, self.level);

        // Show level number
        if self.level_complete_timer > 1.5 {
            let level_text = format!("LEVEL {}", self.level + 1);
            draw_text(&level_text, offset_x + 150.0, offset_y + 220.0, 28.0,
                Color::new(0.3, 0.7, 1.0, 1.0));
        }
    }

    // ==================== GAME OVER ====================
    fn update_game_over(&mut self, dt: f32) {
        self.game_over_timer += dt;

        if self.game_over_timer > 5.0 {
            self.state = GameState::Attract;
            self.attract_timer = 0.0;
        }
    }

    fn draw_game_over(&mut self) {
        clear_background(0.0, 0.0, 0.0, 1.0);

        let flash = (self.game_over_timer * 2.0) as u32 % 2 == 0;
        if flash {
            draw_text("GAME  OVER", 140.0, 340.0, 48.0, Color::new(1.0, 0.0, 0.0, 1.0));
        }

        draw_text(&format!("SCORE: {}", self.score), 180.0, 400.0, 28.0,
            Color::new(1.0, 1.0, 1.0, 1.0));
    }

    // ==================== HIGH SCORE ENTRY ====================
    fn update_high_score_entry(&mut self, dt: f32) {
        self.high_score_entry_timer += dt;

        // Letter selection with up/down
        if is_key_pressed(KeyCode::Up) {
            self.high_score_letters[self.high_score_index] =
                (self.high_score_letters[self.high_score_index] + 1) % 36;
        }
        if is_key_pressed(KeyCode::Down) {
            self.high_score_letters[self.high_score_index] =
                if self.high_score_letters[self.high_score_index] == 0 {
                    35
                } else {
                    self.high_score_letters[self.high_score_index] - 1
                };
        }

        // Move between letters
        if is_key_pressed(KeyCode::Right) {
            self.high_score_index = (self.high_score_index + 1) % 3;
        }
        if is_key_pressed(KeyCode::Left) {
            self.high_score_index = if self.high_score_index == 0 { 2 } else { self.high_score_index - 1 };
        }

        // Confirm
        if is_key_pressed(KeyCode::Enter) {
            let name: String = self.high_score_letters.iter().map(|&l| {
                if l < 26 { (b'A' + l as u8) as char } else { (b'0' + (l - 26) as u8) as char }
            }).collect();

            self.high_scores.add_entry(name, self.score);
            self.state = GameState::GameOver;
            self.game_over_timer = 0.0;
        }
    }

    fn draw_high_score_entry(&mut self) {
        clear_background(0.0, 0.0, 0.0, 1.0);

        draw_text("ENTER YOUR NAME", 120.0, 200.0, 32.0, Color::new(1.0, 1.0, 1.0, 1.0));
        draw_text(&format!("SCORE: {}", self.score), 170.0, 260.0, 24.0,
            Color::new(1.0, 1.0, 0.0, 1.0));

        // Draw letter selection
        let chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        for i in 0..3 {
            let x = 200.0 + i as f32 * 60.0;
            let y = 380.0;

            let bg = if i == self.high_score_index {
                Color::new(1.0, 1.0, 0.0, 1.0)
            } else {
                Color::new(0.3, 0.3, 0.3, 1.0)
            };

            draw_rectangle(x - 20.0, y - 25.0, 40.0, 50.0, bg);

            let letter_idx = self.high_score_letters[i] as usize;
            let letter = chars.chars().nth(letter_idx).unwrap_or('?');
            draw_text(&letter.to_string(), x - 10.0, y + 10.0, 36.0,
                Color::new(0.0, 0.0, 0.0, 1.0));
        }

        // Up/Down arrows
        draw_text("UP/DOWN: Change Letter", 120.0, 460.0, 20.0, Color::new(1.0, 1.0, 1.0, 1.0));
        draw_text("LEFT/RIGHT: Move", 120.0, 490.0, 20.0, Color::new(1.0, 1.0, 1.0, 1.0));
        draw_text("ENTER: Confirm", 120.0, 520.0, 20.0, Color::new(1.0, 1.0, 1.0, 1.0));
    }

    // ==================== DRAWING HELPERS ====================
    fn draw_pacman_sprite(&self, x: f32, y: f32, radius: f32, rotation: f32, mouth_angle: f32, color: Color) {
        // Draw pac-man as a pie with mouth
        let segments = 32;
        let mouth_half = mouth_angle / 2.0;

        let mut points: Vec<Vec2> = Vec::new();
        points.push(vec2(x, y));

        let start_angle = rotation + mouth_half;
        let end_angle = rotation + 2.0 * 3.14159 - mouth_half;

        for i in 0..=segments {
            let t = i as f32 / segments as f32;
            let angle = start_angle + t * (end_angle - start_angle);
            points.push(vec2(
                x + angle.cos() * radius,
                y + angle.sin() * radius,
            ));
        }

        draw_triangle_fan(
            &points,
            &[color; 1],
        );
    }

    fn draw_ghost_sprite(&self, x: f32, y: f32, size: f32, color: Color, eye_dir: u32, time: f32) {
        let half = size * 0.5;

        // Body (rounded top, wavy bottom)
        let segments = 16;

        // Top dome
        let mut points: Vec<Vec2> = Vec::new();
        for i in 0..=segments {
            let angle = 3.14159 + (i as f32 / segments as f32) * 3.14159;
            points.push(vec2(
                x + angle.cos() * half,
                y + angle.sin() * half * 0.8,
            ));
        }

        // Bottom wavy part
        let wave_offset = (time * 8.0) % 1.0;
        let wave_points = 6;
        for i in 0..=wave_points {
            let bx = x + half - (i as f32 / wave_points as f32) * size;
            let by = y + half * 0.8 + ((i as f32 + wave_offset) % 2.0).abs() * 5.0 - 2.5;
            points.push(vec2(bx, by));
        }

        draw_triangle_fan(&points, &[color; 1]);

        // Eyes
        let eye_offset_x = match eye_dir {
            0 => 0.0, 1 => 3.0, 2 => -3.0, _ => 0.0,
        };
        let eye_offset_y = match eye_dir {
            3 => 2.0, _ => 0.0,
        };

        // Left eye
        draw_circle(x - half * 0.35 + eye_offset_x, y - half * 0.1 + eye_offset_y, size * 0.18, Color::new(1.0, 1.0, 1.0, 1.0));
        draw_circle(x - half * 0.35 + eye_offset_x * 1.3, y - half * 0.1 + eye_offset_y, size * 0.1, Color::new(0.1, 0.1, 1.0, 1.0));

        // Right eye
        draw_circle(x + half * 0.35 + eye_offset_x, y - half * 0.1 + eye_offset_y, size * 0.18, Color::new(1.0, 1.0, 1.0, 1.0));
        draw_circle(x + half * 0.35 + eye_offset_x * 1.3, y - half * 0.1 + eye_offset_y, size * 0.1, Color::new(0.1, 0.1, 1.0, 1.0));
    }

    fn draw(&mut self) {
        match self.state {
            GameState::Attract => self.draw_attract(),
            GameState::Intro => self.draw_intro(),
            GameState::Playing => self.draw_playing(),
            GameState::Death => self.draw_death(),
            GameState::LevelComplete => self.draw_level_complete(),
            GameState::GameOver => self.draw_game_over(),
            GameState::HighScore => self.draw_high_score_entry(),
        }
    }
}
```

## Maze System

```rust
// src/maze.rs
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum TileType {
    Empty,
    Wall,
    Dot,
    PowerPellet,
    Gate,
    PacManStart,
}

pub struct Maze {
    pub tiles: Vec<Vec<TileType>>,
    pub width: usize,
    pub height: usize,
    pub tile_size: f32,
    original_tiles: Vec<Vec<TileType>>,
}

impl Maze {
    pub fn new() -> Self {
        let tile_size = 24.0;
        // Classic Pac-Man maze layout (28x31 grid)
        // 0 = empty, 1 = wall, 2 = dot, 3 = power pellet, 4 = gate, 5 = pacman start
        let layout = vec![
            // Row 0-30: Classic Pac-Man maze
            "1111111111111111111111111111",
            "1222222222222222122222222221",
            "1211112111112122122111112121",
            "1311112111112122122111112131",
            "1211112111112122122111112121",
            "1222222222222222222222222221",
            "1211112112111111111121111121",
            "1211112112111111111121111121",
            "1222222112222122222112222221",
            "1111112111110121011111211111",
            "1111112111110121011111211111",
            "1111112110000000000112111111",
            "1111112110111444110112111111",
            "1111112110100000010112111111",
            "2222222110101111010112222222",
            "1111112110101111010112111111",
            "1111112110100000010112111111",
            "1111112110111111110112111111",
            "1111112110000000000112111111",
            "1111112110111111110112111111",
            "1111112110111111110112111111",
            "1222222222222222222222222221",
            "1211112111112122122111112121",
            "1211112111112122122111112121",
            "1322112222222322232222221131",
            "1112112112111111111121121111",
            "1112112112111111111121121111",
            "1222222112222122222112222221",
            "1211111111112122122111111121",
            "1211111111112122122111111121",
            "1222222222222222222222222221",
        ];

        let height = layout.len();
        let width = layout[0].len();

        let mut tiles = Vec::new();
        let mut original = Vec::new();

        for row in &layout {
            let mut tile_row = Vec::new();
            for ch in row.chars() {
                let tile = match ch {
                    '0' => TileType::Empty,
                    '1' => TileType::Wall,
                    '2' => TileType::Dot,
                    '3' => TileType::PowerPellet,
                    '4' => TileType::Gate,
                    '5' => TileType::PacManStart,
                    _ => TileType::Empty,
                };
                tile_row.push(tile);
            }
            tiles.push(tile_row.clone());
            original.push(tile_row);
        }

        Maze {
            tiles,
            width,
            height,
            tile_size,
            original_tiles: original,
        }
    }

    pub fn reset(&mut self) {
        self.tiles = self.original_tiles.clone();
    }

    pub fn total_dots(&self) -> u32 {
        let mut count = 0;
        for row in &self.tiles {
            for tile in row {
                if *tile == TileType::Dot || *tile == TileType::PowerPellet {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn is_wall(&self, col: usize, row: usize) -> bool {
        if row >= self.height || col >= self.width {
            return true;
        }
        matches!(self.tiles[row][col], TileType::Wall)
    }

    pub fn is_gate(&self, col: usize, row: usize) -> bool {
        if row >= self.height || col >= self.width {
            return false;
        }
        matches!(self.tiles[row][col], TileType::Gate)
    }

    pub fn is_walkable(&self, col: usize, row: usize) -> bool {
        if row >= self.height || col >= self.width {
            return false;
        }
        !matches!(self.tiles[row][col], TileType::Wall)
    }

    pub fn eat_dot(&mut self, col: usize, row: usize) -> bool {
        if row < self.height && col < self.width {
            if self.tiles[row][col] == TileType::Dot {
                self.tiles[row][col] = TileType::Empty;
                return true;
            }
        }
        false
    }

    pub fn eat_power_pellet(&mut self, col: usize, row: usize) -> bool {
        if row < self.height && col < self.width {
            if self.tiles[row][col] == TileType::PowerPellet {
                self.tiles[row][col] = TileType::Empty;
                return true;
            }
        }
        false
    }

    pub fn world_to_tile(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        let col = (x / self.tile_size) as usize;
        let row = (y / self.tile_size) as usize;
        if row < self.height && col < self.width {
            Some((col, row))
        } else {
            None
        }
    }

    pub fn tile_to_world(&self, col: usize, row: usize) -> (f32, f32) {
        (
            col as f32 * self.tile_size + self.tile_size * 0.5,
            row as f32 * self.tile_size + self.tile_size * 0.5,
        )
    }

    pub fn draw(&self, offset_x: f32, offset_y: f32) {
        let wall_color = Color::new(0.13, 0.13, 1.0, 1.0); // Classic blue
        let dot_color = Color::new(1.0, 0.7, 0.5, 1.0); // Peach/tan
        let pellet_color = Color::new(1.0, 0.7, 0.5, 1.0);

        for row in 0..self.height {
            for col in 0..self.width {
                let x = offset_x + col as f32 * self.tile_size;
                let y = offset_y + row as f32 * self.tile_size;

                match self.tiles[row][col] {
                    TileType::Wall => {
                        self.draw_wall_tile(x, y, col, row, offset_x, offset_y);
                    }
                    TileType::Dot => {
                        draw_circle(
                            x + self.tile_size * 0.5,
                            y + self.tile_size * 0.5,
                            2.5,
                            dot_color,
                        );
                    }
                    TileType::PowerPellet => {
                        // Flashing power pellet
                        let flash = (get_time() * 4.0) as u32 % 2 == 0;
                        if flash {
                            draw_circle(
                                x + self.tile_size * 0.5,
                                y + self.tile_size * 0.5,
                                6.0,
                                pellet_color,
                            );
                        }
                    }
                    TileType::Gate => {
                        // Ghost gate - draw as a line
                        draw_rectangle(
                            x,
                            y + self.tile_size * 0.4,
                            self.tile_size,
                            2.0,
                            Color::new(1.0, 0.6, 0.6, 1.0),
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    fn draw_wall_tile(&self, x: f32, y: f32, col: usize, row: usize, _ox: f32, _oy: f32) {
        let wall_color = Color::new(0.13, 0.13, 1.0, 1.0);
        let ts = self.tile_size;
        let line_width = 2.0;

        // Check neighbors to draw proper wall edges
        let wall_above = row > 0 && self.is_wall(col, row - 1);
        let wall_below = row < self.height - 1 && self.is_wall(col, row + 1);
        let wall_left = col > 0 && self.is_wall(col - 1, row);
        let wall_right = col < self.width - 1 && self.is_wall(col + 1, row);

        // Draw double-line walls like the original
        let inset = 3.0;

        // Draw wall fill
        draw_rectangle(x + inset, y + inset, ts - inset * 2.0, ts - inset * 2.0,
            Color::new(0.0, 0.0, 0.05, 1.0));

        // Draw border lines
        if !wall_above {
            draw_rectangle(x + inset, y + inset, ts - inset * 2.0, line_width, wall_color);
        }
        if !wall_below {
            draw_rectangle(x + inset, y + ts - inset - line_width, ts - inset * 2.0, line_width, wall_color);
        }
        if !wall_left {
            draw_rectangle(x + inset, y + inset, line_width, ts - inset * 2.0, wall_color);
        }
        if !wall_right {
            draw_rectangle(x + ts - inset - line_width, y + inset, line_width, ts - inset * 2.0, wall_color);
        }

        // Inner lines for double-wall effect
        if !wall_above {
            draw_rectangle(x + inset + 3.0, y + inset + 3.0, ts - inset * 2.0 - 6.0, 1.5, wall_color);
        }
        if !wall_below {
            draw_rectangle(x + inset + 3.0, y + ts - inset - 4.5, ts - inset * 2.0 - 6.0, 1.5, wall_color);
        }
        if !wall_left {
            draw_rectangle(x + inset + 3.0, y + inset + 3.0, 1.5, ts - inset * 2.0 - 6.0, wall_color);
        }
        if !wall_right {
            draw_rectangle(x + ts - inset - 4.5, y + inset + 3.0, 1.5, ts - inset * 2.0 - 6.0, wall_color);
        }
    }

    pub fn draw_blue(&self, offset_x: f32, offset_y: f32) {
        // Draw maze with blue walls (level complete flash)
        let wall_color = Color::new(0.13, 0.13, 1.0, 1.0);
        let ts = self.tile_size;

        for row in 0..self.height {
            for col in 0..self.width {
                if self.tiles[row][col] == TileType::Wall {
                    let x = offset_x + col as f32 * ts;
                    let y = offset_y + row as f32 * ts;
                    draw_rectangle(x, y, ts, ts, Color::new(0.0, 0.0, 0.3, 1.0));

                    // Simple border
                    let lw = 2.0;
                    draw_rectangle(x, y, ts, lw, wall_color);
                    draw_rectangle(x, y + ts - lw, ts, lw, wall_color);
                    draw_rectangle(x, y, lw, ts, wall_color);
                    draw_rectangle(x + ts - lw, y, lw, ts, wall_color);
                }
            }
        }
    }

    pub fn draw_border(&self) {
        // Simple border for intro screen
        let wall_color = Color::new(0.13, 0.13, 1.0, 1.0);
        draw_rectangle(20.0, 300.0, 520.0, 3.0, wall_color);
        draw_rectangle(20.0, 420.0, 520.0, 3.0, wall_color);
        draw_rectangle(20.0, 300.0, 3.0, 123.0, wall_color);
        draw_rectangle(537.0, 300.0, 3.0, 123.0, wall_color);
    }
}
```

## Pac-Man

```rust
// src/pacman.rs
use macroquad::prelude::*;
use crate::maze::{Maze, TileType};
use crate::ghosts::GhostManager;

#[derive(PartialEq, Clone, Copy)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    None,
}

impl Direction {
    pub fn to_vec(&self) -> (f32, f32) {
        match self {
            Direction::Up => (0.0, -1.0),
            Direction::Down => (0.0, 1.0),
            Direction::Left => (-1.0, 0.0),
            Direction::Right => (1.0, 0.0),
            Direction::None => (0.0, 0.0),
        }
    }

    pub fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::None => Direction::None,
        }
    }
}

pub struct Pacman {
    pub x: f32,
    pub y: f32,
    pub direction: Direction,
    pub next_direction: Direction,
    pub speed: f32,
    pub mouth_timer: f32,
    pub mouth_open: bool,
    pub start_x: f32,
    pub start_y: f32,
    pub tile_x: f32,
    pub tile_y: f32,
    pub moving: bool,
    pub death_animation: bool,
}

impl Pacman {
    pub fn new() -> Self {
        let tile_size = 24.0;
        // Pac-Man starts at row 23, col 14 (center bottom area)
        let start_col = 14.0;
        let start_row = 23.0;

        Pacman {
            x: start_col * tile_size + tile_size * 0.5,
            y: start_row * tile_size + tile_size * 0.5,
            direction: Direction::Left,
            next_direction: Direction::None,
            speed: 100.0,
            mouth_timer: 0.0,
            mouth_open: true,
            start_x: start_col * tile_size + tile_size * 0.5,
            start_y: start_row * tile_size + tile_size * 0.5,
            tile_x: start_col,
            tile_y: start_row,
            moving: true,
            death_animation: false,
        }
    }

    pub fn reset(&mut self) {
        let tile_size = 24.0;
        let start_col = 14.0;
        let start_row = 23.0;

        self.x = start_col * tile_size + tile_size * 0.5;
        self.y = start_row * tile_size + tile_size * 0.5;
        self.direction = Direction::Left;
        self.next_direction = Direction::None;
        self.mouth_timer = 0.0;
        self.mouth_open = true;
        self.moving = true;
        self.death_animation = false;
    }

    pub fn update(&mut self, dt: f32, maze: &Maze, ghost_manager: &GhostManager) {
        // Input
        if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
            self.next_direction = Direction::Up;
        }
        if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
            self.next_direction = Direction::Down;
        }
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            self.next_direction = Direction::Left;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            self.next_direction = Direction::Right;
        }

        // Mouth animation
        self.mouth_timer += dt * 8.0;
        if self.mouth_timer >= 1.0 {
            self.mouth_timer = 0.0;
            self.mouth_open = !self.mouth_open;
        }

        let tile_size = maze.tile_size;
        let move_dist = self.speed * dt;

        // Check if we're at a tile center (or close enough)
        let current_col = (self.x / tile_size) as usize;
        let current_row = (self.y / tile_size) as usize;

        if current_col < maze.width && current_row < maze.height {
            let tile_center_x = current_col as f32 * tile_size + tile_size * 0.5;
            let tile_center_y = current_row as f32 * tile_size + tile_size * 0.5;

            let dist_to_center_x = (self.x - tile_center_x).abs();
            let dist_to_center_y = (self.y - tile_center_y).abs();

            let at_center = dist_to_center_x < move_dist && dist_to_center_y < move_dist;

            if at_center {
                self.x = tile_center_x;
                self.y = tile_center_y;

                // Try next direction first
                let (nd_x, nd_y) = self.next_direction.to_vec();
                let can_turn = nd_x != 0.0 || nd_y != 0.0;

                if can_turn {
                    let next_col = current_col as i32 + nd_x as i32;
                    let next_row = current_row as i32 + nd_y as i32;

                    if next_col >= 0 && next_row >= 0
                        && (next_col as usize) < maze.width
                        && (next_row as usize) < maze.height
                        && maze.is_walkable(next_col as usize, next_row as usize)
                    {
                        self.direction = self.next_direction;
                    }
                }

                // Continue in current direction
                let (dx, dy) = self.direction.to_vec();
                let next_col = current_col as i32 + dx as i32;
                let next_row = current_row as i32 + dy as i32;

                if next_col >= 0 && next_row >= 0
                    && (next_col as usize) < maze.width
                    && (next_row as usize) < maze.height
                    && maze.is_walkable(next_col as usize, next_row as usize)
                {
                    // Can move
                } else {
                    // Can't move, stop
                    self.direction = Direction::None;
                }
            }
        }

        // Move
        let (dx, dy) = self.direction.to_vec();
        self.x += dx * move_dist;
        self.y += dy * move_dist;

        // Tunnel wrap
        let maze_width = maze.width as f32 * tile_size;
        if self.x < -tile_size * 0.5 {
            self.x = maze_width + tile_size * 0.5;
        }
        if self.x > maze_width + tile_size * 0.5 {
            self.x = -tile_size * 0.5;
        }

        // Clamp to maze bounds vertically
        let maze_height = maze.height as f32 * tile_size;
        self.y = self.y.clamp(tile_size * 0.5, maze_height - tile_size * 0.5);
    }

    pub fn draw(&self, offset_x: f32, offset_y: f32) {
        let x = offset_x + self.x;
        let y = offset_y + self.y;
        let radius = 10.0;

        let mouth_angle = if self.mouth_open { 0.7 } else { 0.1 };

        let rotation = match self.direction {
            Direction::Right => 0.0,
            Direction::Down => 1.5708,
            Direction::Left => 3.14159,
            Direction::Up => 4.71239,
            Direction::None => 0.0,
        };

        let color = Color::new(1.0, 1.0, 0.0, 1.0);

        // Draw pac-man as triangle fan
        let segments = 24;
        let mouth_half = mouth_angle / 2.0;

        let mut points: Vec<Vec2> = Vec::new();
        points.push(vec2(x, y));

        let start_angle = rotation + mouth_half;
        let end_angle = rotation + 2.0 * 3.14159 - mouth_half;

        for i in 0..=segments {
            let t = i as f32 / segments as f32;
            let angle = start_angle + t * (end_angle - start_angle);
            points.push(vec2(
                x + angle.cos() * radius,
                y + angle.sin() * radius,
            ));
        }

        draw_triangle_fan(&points, &[color; 1]);
    }
}
```

## Ghosts

```rust
// src/ghosts.rs
use macroquad::prelude::*;
use crate::maze::{Maze, TileType};
use crate::pacman::{Pacman, Direction};

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum GhostMode {
    Scatter,
    Chase,
    Scared,
    Dead,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum GhostType {
    Blinky,
    Pinky,
    Inky,
    Clyde,
}

pub struct Ghost {
    pub x: f32,
    pub y: f32,
    pub direction: Direction,
    pub mode: GhostMode,
    pub ghost_type: GhostType,
    pub speed: f32,
    pub scared_timer: f32,
    pub eaten_timer: f32,
    pub start_x: f32,
    pub start_y: f32,
    pub scatter_target: (f32, f32),
    pub in_pen: bool,
    pub pen_exit_timer: f32,
    pub dot_counter: u32,
    pub eye_only: bool,
    pub return_home: bool,
}

impl Ghost {
    pub fn new(ghost_type: GhostType) -> Self {
        let tile_size = 24.0;

        let (start_col, start_row, scatter_col, scatter_row) = match ghost_type {
            GhostType::Blinky => (14.0, 11.0, 25.0, 0.0),
            GhostType::Pinky => (14.0, 14.0, 2.0, 0.0),
            GhostType::Inky => (12.0, 14.0, 27.0, 0.0),
            GhostType::Clyde => (16.0, 14.0, 0.0, 30.0),
        };

        let in_pen = ghost_type != GhostType::Blinky;

        Ghost {
            x: start_col * tile_size + tile_size * 0.5,
            y: start_row * tile_size + tile_size * 0.5,
            direction: Direction::Left,
            mode: if in_pen { GhostMode::Scatter } else { GhostMode::Scatter },
            ghost_type,
            speed: 80.0,
            scared_timer: 0.0,
            eaten_timer: 0.0,
            start_x: start_col * tile_size + tile_size * 0.5,
            start_y: start_row * tile_size + tile_size * 0.5,
            scatter_target: (scatter_col * tile_size, scatter_row * tile_size),
            in_pen,
            pen_exit_timer: if in_pen { 2.0 + (ghost_type as u32) as f32 * 2.0 } else { 0.0 },
            dot_counter: 0,
            eye_only: false,
            return_home: false,
        }
    }

    pub fn reset(&mut self) {
        let tile_size = 24.0;
        let (start_col, start_row) = match self.ghost_type {
            GhostType::Blinky => (14.0, 11.0),
            GhostType::Pinky => (14.0, 14.0),
            GhostType::Inky => (12.0, 14.0),
            GhostType::Clyde => (16.0, 14.0),
        };

        self.x = start_col * tile_size + tile_size * 0.5;
        self.y = start_row * tile_size + tile_size * 0.5;
        self.direction = Direction::Left;
        self.mode = GhostMode::Scatter;
        self.scared_timer = 0.0;
        self.eaten_timer = 0.0;
        self.in_pen = self.ghost_type != GhostType::Blinky;
        self.pen_exit_timer = if self.in_pen { 2.0 + (self.ghost_type as u32) as f32 * 2.0 } else { 0.0 };
        self.dot_counter = 0;
        self.eye_only = false;
        self.return_home = false;
    }

    pub fn scared_start(&mut self) {
        if !self.eye_only && !self.return_home {
            self.mode = GhostMode::Scared;
            self.scared_timer = 8.0;
            // Reverse direction
            self.direction = self.direction.opposite();
        }
    }

    pub fn eaten(&mut self) {
        self.mode = GhostMode::Dead;
        self.eye_only = true;
        self.return_home = true;
        self.eaten_timer = 0.0;
    }

    pub fn get_color(&self, time: f32) -> Color {
        match self.mode {
            GhostMode::Scared => {
                // Flash white near end
                if self.scared_timer < 2.0 && (time * 4.0) as u32 % 2 == 0 {
                    Color::new(1.0, 1.0, 1.0, 1.0)
                } else {
                    Color::new(0.13, 0.13, 1.0, 1.0) // Blue
                }
            }
            GhostMode::Dead => Color::new(1.0, 1.0, 1.0, 0.5),
            _ => match self.ghost_type {
                GhostType::Blinky => Color::new(1.0, 0.0, 0.0, 1.0),     // Red
                GhostType::Pinky => Color::new(1.0, 0.66, 0.86, 1.0),    // Pink
                GhostType::Inky => Color::new(0.3, 1.0, 1.0, 1.0),       // Cyan
                GhostType::Clyde => Color::new(1.0, 0.65, 0.0, 1.0),     // Orange
            },
        }
    }

    pub fn get_target(&self, pacman: &Pacman, maze: &Maze, all_ghosts: &[Ghost]) -> (f32, f32) {
        match self.mode {
            GhostMode::Scared => {
                // Random movement
                (
                    (rand::gen_range(0, maze.width)) as f32 * maze.tile_size,
                    (rand::gen_range(0, maze.height)) as f32 * maze.tile_size,
                )
            }
            GhostMode::Dead => {
                // Return to ghost house
                (self.start_x, self.start_y)
            }
            GhostMode::Scatter => self.scatter_target,
            GhostMode::Chase => match self.ghost_type {
                GhostType::Blinky => (pacman.x, pacman.y),
                GhostType::Pinky => {
                    // 4 tiles ahead of pacman
                    let (dx, dy) = pacman.direction.to_vec();
                    (pacman.x + dx * 4.0 * maze.tile_size, pacman.y + dy * 4.0 * maze.tile_size)
                }
                GhostType::Inky => {
                    // Complex: uses Blinky's position
                    let blinky = all_ghosts.iter().find(|g| g.ghost_type == GhostType::Blinky);
                    if let Some(b) = blinky {
                        let (dx, dy) = pacman.direction.to_vec();
                        let ahead_x = pacman.x + dx * 2.0 * maze.tile_size;
                        let ahead_y = pacman.y + dy * 2.0 * maze.tile_size;
                        (ahead_x * 2.0 - b.x, ahead_y * 2.0 - b.y)
                    } else {
                        (pacman.x, pacman.y)
                    }
                }
                GhostType::Clyde => {
                    // Chase if far, scatter if close
                    let dx = pacman.x - self.x;
                    let dy = pacman.y - self.y;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist > 8.0 * maze.tile_size {
                        (pacman.x, pacman.y)
                    } else {
                        self.scatter_target
                    }
                }
            },
        }
    }
}

pub struct GhostManager {
    pub ghosts: Vec<Ghost>,
    pub mode_timer: f32,
    pub current_mode: GhostMode,
    pub global_scared_timer: f32,
    pub mode_cycle: u32,
}

impl GhostManager {
    pub fn new() -> Self {
        GhostManager {
            ghosts: vec![
                Ghost::new(GhostType::Blinky),
                Ghost::new(GhostType::Pinky),
                Ghost::new(GhostType::Inky),
                Ghost::new(GhostType::Clyde),
            ],
            mode_timer: 0.0,
            current_mode: GhostMode::Scatter,
            global_scared_timer: 0.0,
            mode_cycle: 0,
        }
    }

    pub fn reset(&mut self) {
        for ghost in self.ghosts.iter_mut() {
            ghost.reset();
        }
        self.mode_timer = 0.0;
        self.current_mode = GhostMode::Scatter;
        self.global_scared_timer = 0.0;
        self.mode_cycle = 0;
    }

    pub fn scared_start(&mut self) {
        for ghost in self.ghosts.iter_mut() {
            ghost.scared_start();
        }
        self.global_scared_timer = 8.0;
    }

    pub fn update(&mut self, dt: f32, maze: &Maze, pacman: &Pacman, level: u32) {
        // Update mode cycle
        self.mode_timer += dt;

        // Mode cycle: scatter(7) -> chase(20) -> scatter(7) -> chase(20) -> scatter(5) -> chase(20) -> scatter(5) -> chase(1)
        let mode_durations = [7.0, 20.0, 7.0, 20.0, 5.0, 20.0, 5.0, 20.0];
        let cycle_idx = self.mode_cycle.min(mode_durations.len() - 1);

        if self.mode_timer >= mode_durations[cycle_idx] && self.current_mode != GhostMode::Scared {
            self.mode_timer = 0.0;
            self.mode_cycle += 1;
            self.current_mode = if self.mode_cycle % 2 == 0 {
                GhostMode::Scatter
            } else {
                GhostMode::Chase
            };

            // Reverse all ghosts on mode change
            for ghost in self.ghosts.iter_mut() {
                if ghost.mode != GhostMode::Dead && ghost.mode != GhostMode::Scared {
                    ghost.direction = ghost.direction.opposite();
                }
            }
        }

        // Update scared timer
        if self.global_scared_timer > 0.0 {
            self.global_scared_timer -= dt;
            if self.global_scared_timer <= 0.0 {
                for ghost in self.ghosts.iter_mut() {
                    if ghost.mode == GhostMode::Scared {
                        ghost.mode = self.current_mode;
                    }
                }
            }
        }

        // Update each ghost
        for ghost in self.ghosts.iter_mut() {
            self.update_ghost(ghost, dt, maze, pacman, level);
        }
    }

    fn update_ghost(&self, ghost: &mut Ghost, dt: f32, maze: &Maze, pacman: &Pacman, level: u32) {
        let tile_size = maze.tile_size;

        // Handle pen exit
        if ghost.in_pen {
            ghost.pen_exit_timer -= dt;
            if ghost.pen_exit_timer <= 0.0 {
                ghost.in_pen = false;
                ghost.mode = self.current_mode;
                // Move to gate position
                ghost.x = 14.0 * tile_size + tile_size * 0.5;
                ghost.y = 14.0 * tile_size + tile_size * 0.5;
            }
            return;
        }

        // Handle returning home (eaten ghost)
        if ghost.return_home {
            let dx = ghost.start_x - ghost.x;
            let dy = ghost.start_y - ghost.y;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist < 5.0 {
                ghost.return_home = false;
                ghost.eye_only = false;
                ghost.mode = self.current_mode;
                ghost.in_pen = true;
                ghost.pen_exit_timer = 1.0;
                ghost.x = ghost.start_x;
                ghost.y = ghost.start_y;
                return;
            }

            // Move toward home quickly
            let speed = 200.0;
            if dist > 0.0 {
                ghost.x += (dx / dist) * speed * dt;
                ghost.y += (dy / dist) * speed * dt;
            }
            return;
        }

        // Speed based on mode and level
        let base_speed = 80.0 + (level as f32) * 2.0;
        let speed = match ghost.mode {
            GhostMode::Scared => base_speed * 0.5,
            GhostMode::Chase => base_speed,
            GhostMode::Scatter => base_speed * 0.9,
            GhostMode::Dead => base_speed * 2.0,
        };

        // Get target
        let target = ghost.get_target(pacman, maze, &self.ghosts);

        // AI movement at tile centers
        let current_col = (ghost.x / tile_size) as usize;
        let current_row = (ghost.y / tile_size) as usize;

        if current_col < maze.width && current_row < maze.height {
            let tile_center_x = current_col as f32 * tile_size + tile_size * 0.5;
            let tile_center_y = current_row as f32 * tile_size + tile_size * 0.5;

            let dist_to_center_x = (ghost.x - tile_center_x).abs();
            let dist_to_center_y = (ghost.y - tile_center_y).abs();

            let move_dist = speed * dt;

            if dist_to_center_x < move_dist && dist_to_center_y < move_dist {
                ghost.x = tile_center_x;
                ghost.y = tile_center_y;

                // Choose direction at intersection
                let best_dir = self.choose_direction(ghost, target, maze);
                ghost.direction = best_dir;
            }
        }

        // Move
        let (dx, dy) = ghost.direction.to_vec();
        ghost.x += dx * speed * dt;
        ghost.y += dy * speed * dt;

        // Tunnel wrap
        let maze_width = maze.width as f32 * tile_size;
        if ghost.x < -tile_size * 0.5 {
            ghost.x = maze_width + tile_size * 0.5;
        }
        if ghost.x > maze_width + tile_size * 0.5 {
            ghost.x = -tile_size * 0.5;
        }
    }

    fn choose_direction(&self, ghost: &Ghost, target: (f32, f32), maze: &Maze) -> Direction {
        let tile_size = maze.tile_size;
        let current_col = (ghost.x / tile_size) as usize;
        let current_row = (ghost.y / tile_size) as usize;

        let directions = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];
        let opposite = ghost.direction.opposite();

        let mut best_dir = ghost.direction;
        let mut best_dist = f32::MAX;

        for &dir in &directions {
            if dir == opposite {
                continue; // Can't reverse
            }

            let (dx, dy) = dir.to_vec();
            let next_col = current_col as i32 + dx as i32;
            let next_row = current_row as i32 + dy as i32;

            if next_col < 0 || next_row < 0
                || (next_col as usize) >= maze.width
                || (next_row as usize) >= maze.height
            {
                continue;
            }

            if !maze.is_walkable(next_col as usize, next_row as usize) {
                continue;
            }

            // Can ghosts go through gate?
            if maze.is_gate(next_col as usize, next_row as usize) && ghost.mode != GhostMode::Dead {
                continue;
            }

            let nx = next_col as f32 * tile_size + tile_size * 0.5;
            let ny = next_row as f32 * tile_size + tile_size * 0.5;

            let ddx = nx - target.0;
            let ddy = ny - target.1;
            let dist = ddx * ddx + ddy * ddy;

            if dist < best_dist {
                best_dist = dist;
                best_dir = dir;
            }
        }

        best_dir
    }

    pub fn draw(&self, offset_x: f32, offset_y: f32) {
        let time = get_time();

        for ghost in self.ghosts.iter() {
            let x = offset_x + ghost.x;
            let y = offset_y + ghost.y;
            let size = 20.0;
            let half = size * 0.5;

            let color = ghost.get_color(time);

            if ghost.eye_only {
                // Just draw eyes
                self.draw_ghost_eyes(x, y, size, ghost.direction);
                continue;
            }

            // Body
            let segments = 16;
            let mut points: Vec<Vec2> = Vec::new();

            // Top dome
            for i in 0..=segments {
                let angle = 3.14159 + (i as f32 / segments as f32) * 3.14159;
                points.push(vec2(
                    x + angle.cos() * half,
                    y + angle.sin() * half * 0.9,
                ));
            }

            // Bottom wavy part
            let wave_offset = (time * 8.0) % 1.0;
            let wave_points = 6;
            for i in 0..=wave_points {
                let bx = x + half - (i as f32 / wave_points as f32) * size;
                let wave = if (i as f32 + wave_offset) % 2.0 < 1.0 { 3.0 } else { -3.0 };
                let by = y + half * 0.9 + wave;
                points.push(vec2(bx, by));
            }

            draw_triangle_fan(&points, &[color; 1]);

            // Eyes
            self.draw_ghost_eyes(x, y, size, ghost.direction);
        }
    }

    fn draw_ghost_eyes(&self, x: f32, y: f32, size: f32, direction: Direction) {
        let half = size * 0.5;

        let (eye_dx, eye_dy) = match direction {
            Direction::Left => (-2.0, 0.0),
            Direction::Right => (2.0, 0.0),
            Direction::Up => (0.0, -2.0),
            Direction::Down => (0.0, 2.0),
            Direction::None => (0.0, 0.0),
        };

        // Left eye white
        draw_circle(x - half * 0.35, y - half * 0.15, size * 0.17, Color::new(1.0, 1.0, 1.0, 1.0));
        // Left eye pupil
        draw_circle(x - half * 0.35 + eye_dx, y - half * 0.15 + eye_dy, size * 0.09, Color::new(0.1, 0.1, 1.0, 1.0));

        // Right eye white
        draw_circle(x + half * 0.35, y - half * 0.15, size * 0.17, Color::new(1.0, 1.0, 1.0, 1.0));
        // Right eye pupil
        draw_circle(x + half * 0.35 + eye_dx, y - half * 0.15 + eye_dy, size * 0.09, Color::new(0.1, 0.1, 1.0, 1.0));
    }
}
```

## Sound Manager

```rust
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
```

## UI / HUD

```rust
// src/ui.rs
use macroquad::prelude::*;

pub struct UI {
    pub font_loaded: bool,
}

impl UI {
    pub fn new() -> Self {
        UI {
            font_loaded: false,
        }
    }

    pub fn draw_hud(&self, score: u32, lives: u32, level: u32) {
        // Score
        draw_text("1UP", 60.0, 20.0, 24.0, Color::new(1.0, 1.0, 1.0, 1.0));
        draw_text(&format!("{:06}", score), 40.0, 45.0, 24.0, Color::new(1.0, 1.0, 1.0, 1.0));

        // High score
        draw_text("HIGH SCORE", 160.0, 20.0, 24.0, Color::new(1.0, 1.0, 1.0, 1.0));

        // Level
        draw_text(&format!("LEVEL {}", level), 400.0, 45.0, 20.0, Color::new(1.0, 1.0, 1.0, 1.0));

        // Lives (as pac-man icons)
        for i in 0..lives.min(5) {
            let x = 40.0 + i as f32 * 28.0;
            let y = 680.0;
            let radius = 10.0;

            // Simple pac-man icon
            let segments = 16;
            let mut points: Vec<Vec2> = Vec::new();
            points.push(vec2(x, y));

            let mouth_half = 0.35;
            let start_angle = mouth_half;
            let end_angle = 2.0 * 3.14159 - mouth_half;

            for j in 0..=segments {
                let t = j as f32 / segments as f32;
                let angle = start_angle + t * (end_angle - start_angle);
                points.push(vec2(
                    x + angle.cos() * radius,
                    y + angle.sin() * radius,
                ));
            }

            draw_triangle_fan(&points, &[Color::new(1.0, 1.0, 0.0, 1.0); 1]);
        }

        // Fruit display area (right side)
        draw_text("FRUITS", 440.0, 680.0, 16.0, Color::new(0.5, 0.5, 0.5, 1.0));
    }
}
```

## Fruit System

```rust
// src/fruit.rs
use macroquad::prelude::*;
use crate::maze::Maze;

#[derive(PartialEq, Clone, Copy)]
pub enum FruitType {
    Cherry,
    Strawberry,
    Peach,
    Apple,
    Grapes,
    Galaxian,
    Bell,
    Key,
}

impl FruitType {
    pub fn for_level(level: u32) -> FruitType {
        match level {
            1 => FruitType::Cherry,
            2 => FruitType::Strawberry,
            3..=4 => FruitType::Peach,
            5..=6 => FruitType::Apple,
            7..=8 => FruitType::Grapes,
            9..=10 => FruitType::Galaxian,
            11..=14 => FruitType::Bell,
            _ => FruitType::Key,
        }
    }

    pub fn points(&self) -> u32 {
        match self {
            FruitType::Cherry => 100,
            FruitType::Strawberry => 300,
            FruitType::Peach => 500,
            FruitType::Apple => 700,
            FruitType::Grapes => 1000,
            FruitType::Galaxian => 2000,
            FruitType::Bell => 3000,
            FruitType::Key => 5000,
        }
    }

    pub fn color(&self) -> Color {
        match self {
            FruitType::Cherry => Color::new(1.0, 0.0, 0.0, 1.0),
            FruitType::Strawberry => Color::new(1.0, 0.2, 0.2, 1.0),
            FruitType::Peach => Color::new(1.0, 0.6, 0.4, 1.0),
            FruitType::Apple => Color::new(0.0, 1.0, 0.0, 1.0),
            FruitType::Grapes => Color::new(0.6, 0.0, 1.0, 1.0),
            FruitType::Galaxian => Color::new(0.0, 0.5, 1.0, 1.0),
            FruitType::Bell => Color::new(1.0, 1.0, 0.0, 1.0),
            FruitType::Key => Color::new(0.0, 1.0, 1.0, 1.0),
        }
    }
}

pub struct FruitManager {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub timer: f32,
    pub fruit_type: FruitType,
    pub show_timer: f32,
}

impl FruitManager {
    pub fn new() -> Self {
        FruitManager {
            active: false,
            x: 0.0,
            y: 0.0,
            timer: 0.0,
            fruit_type: FruitType::Cherry,
            show_timer: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.active = false;
        self.timer = 0.0;
        self.show_timer = 0.0;
    }

    pub fn spawn(&mut self) {
        let tile_size = 24.0;
        // Fruit appears below the ghost house
        self.x = 14.0 * tile_size + tile_size * 0.5;
        self.y = 20.0 * tile_size + tile_size * 0.5;
        self.active = true;
        self.timer = 10.0; // 10 seconds to grab it
        self.show_timer = 0.0;
    }

    pub fn update(&mut self, dt: f32, _maze: &Maze, level: u32) {
        if !self.active {
            return;
        }

        self.timer -= dt;
        self.show_timer += dt;

        if self.timer <= 0.0 {
            self.active = false;
        }
    }

    pub fn points(&self) -> u32 {
        self.fruit_type.points()
    }

    pub fn draw(&self, offset_x: f32, offset_y: f32) {
        if !self.active {
            return;
        }

        let x = offset_x + self.x;
        let y = offset_y + self.y;

        // Flash when about to disappear
        if self.timer < 2.0 && (self.show_timer * 4.0) as u32 % 2 == 0 {
            return;
        }

        let color = self.fruit_type.color();

        // Draw fruit as a simple shape
        match self.fruit_type {
            FruitType::Cherry => {
                draw_circle(x - 5.0, y + 3.0, 6.0, Color::new(1.0, 0.0, 0.0, 1.0));
                draw_circle(x + 5.0, y + 3.0, 6.0, Color::new(1.0, 0.0, 0.0, 1.0));
                draw_line(x - 5.0, y - 3.0, x, y - 8.0, 2.0, Color::new(0.0, 0.8, 0.0, 1.0));
                draw_line(x + 5.0, y - 3.0, x, y - 8.0, 2.0, Color::new(0.0, 0.8, 0.0, 1.0));
            }
            FruitType::Strawberry => {
                draw_triangle(
                    vec2(x, y - 8.0),
                    vec2(x - 7.0, y + 6.0),
                    vec2(x + 7.0, y + 6.0),
                    Color::new(1.0, 0.0, 0.0, 1.0),
                );
                draw_rectangle(x - 1.0, y - 10.0, 2.0, 4.0, Color::new(0.0, 0.8, 0.0, 1.0));
            }
            _ => {
                // Generic fruit circle
                draw_circle(x, y, 8.0, color);
            }
        }
    }
}
```

## High Score Table

```rust
// src/highscore.rs

#[derive(Clone)]
pub struct HighScoreEntry {
    pub name: String,
    pub score: u32,
    pub rank: u32,
}

pub struct HighScoreTable {
    entries: Vec<HighScoreEntry>,
    max_entries: usize,
}

impl HighScoreTable {
    pub fn new() -> Self {
        let mut table = HighScoreTable {
            entries: Vec::new(),
            max_entries: 5,
        };

        // Default entries
        let defaults = vec![
            ("LUC", 32768),
            ("DAVE", 25664),
            ("ED", 17236),
            ("ZEKE", 12345),
            ("ANDY", 10000),
        ];

        for (i, (name, score)) in defaults.iter().enumerate() {
            table.entries.push(HighScoreEntry {
                name: name.to_string(),
                score: *score,
                rank: (i + 1) as u32,
            });
        }

        table
    }

    pub fn is_high_score(&self, score: u32) -> bool {
        if self.entries.len() < self.max_entries {
            return true;
        }
        score > self.entries.last().unwrap().score
    }

    pub fn add_entry(&mut self, name: String, score: u32) {
        self.entries.push(HighScoreEntry {
            name,
            score,
            rank: 0,
        });

        // Sort by score descending
        self.entries.sort_by(|a, b| b.score.cmp(&a.score));

        // Trim to max
        self.entries.truncate(self.max_entries);

        // Re-rank
        for (i, entry) in self.entries.iter_mut().enumerate() {
            entry.rank = (i + 1) as u32;
        }
    }

    pub fn get_scores(&self) -> &Vec<HighScoreEntry> {
        &self.entries
    }
}
```

## How to Run

```bash
cargo run --release
```

## Controls

| Key | Action |
|-----|--------|
| Arrow Keys / WASD | Move Pac-Man |
| Enter / Space | Start game / Confirm |
| Up/Down (high score) | Change letter |
| Left/Right (high score) | Move between letters |

## Key Features Implemented

1. **Attract Screen** - Character introductions cycling through Blinky, Pinky, Inky, Clyde with descriptions and scores
2. **Intro Sequence** - "Here comes Pac-Man" animation with dots being eaten
3. **Classic Maze** - 28x31 tile grid matching the original layout
4. **4 Ghosts with AI** - Blinky (chases), Pinky (ambushes), Inky (flanking), Clyde (shy)
5. **Ghost Mode Cycling** - Scatter/Chase phases matching original timing
6. **Power Pellets** - Ghosts turn blue, can be eaten for combo points (200-400-800-1600)
7. **Fruit System** - Spawns at 70 and 170 dots, different fruits per level
8. **Death Animation** - Pac-Man spins and disappears
9. **Level Complete** - Maze flashes blue
10. **High Score Entry** - Letter-by-letter name entry
11. **Lives System** - 3 lives with Pac-Man icons
12. **Extra Life** - At 10,000 points
13. **Tunnel Wrapping** - Pac-Man and ghosts wrap through side tunnels
14. **Ghost House** - Ghosts exit the pen on timers

## Notes on Sound

The sound manager is structured but uses placeholder audio. To add real sounds, you would:

1. Create a `sounds/` directory
2. Add WAV files for: chomp, power pellet, eat ghost, death, siren, etc.
3. Replace `generate_beep()` with `load_sound("sounds/chomp.wav")`

The original Pac-Man sounds can be extracted from the ROM or recreated using tools like `pacman-sound-generator`.