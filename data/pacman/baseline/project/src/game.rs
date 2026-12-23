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
