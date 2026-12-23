use crate::constants::*;
use crate::maze::*;
use crate::pacman::Pacman;
use crate::ghost::Ghost;
use crate::fruit::Fruit;
use crate::sound::SoundManager;
use crate::renderer::Renderer;
use crate::highscore::HighScoreTable;
use crate::menu::{Menu, MenuState};
use crate::attract::AttractScreen;
use rand::Rng;

pub struct Game {
    pub pacman: Pacman,
    pub ghosts: Vec<Ghost>,
    pub maze: Vec<Vec<u8>>,
    pub original_maze: Vec<Vec<u8>>,
    pub fruit: Fruit,
    pub score: u32,
    pub lives: u32,
    pub level: u32,
    pub dots_remaining: u32,
    pub total_dots: u32,
    pub state: GameState,
    pub state_timer: f64,
    pub frighten_timer: f64,
    pub frighten_mode: u32,
    pub ghost_combo: u32,
    pub global_mode_timer: f64,
    pub scatter_mode: bool,
    pub elroy_timer: u32,
    pub elroy_level: u32,
    pub sound_manager: SoundManager,
    pub menu: Menu,
    pub attract: AttractScreen,
    pub high_scores: HighScoreTable,
    pub chomp_toggle: bool,
    pub chomp_timer: f64,
    pub level_transition: bool,
    pub flash_timer: f64,
    pub flash_on: bool,
    pub ready_timer: f64,
    pub game_just_started: bool,
    pub attract_timer: f64,
    pub show_level_screen: bool,
    pub level_screen_timer: f64,
}

#[derive(PartialEq, Clone, Copy)]
pub enum GameState {
    Attract,
    Ready,
    Playing,
    Dying,
    LevelComplete,
    GameOver,
    HighScoreEntry,
    HighScoreTable,
}

impl Game {
    pub fn new(sound_manager: SoundManager) -> Self {
        let maze = get_maze();
        let original_maze = maze.clone();
        let total_dots = Self::count_dots(&maze);

        let ghosts = vec![
            Ghost::new(GhostType::Blinky, BLINKY_START),
            Ghost::new(GhostType::Pinky, PINKY_START),
            Ghost::new(GhostType::Inky, INKY_START),
            Ghost::new(GhostType::Clyde, CLYDE_START),
        ];

        Game {
            pacman: Pacman::new(),
            ghosts,
            maze,
            original_maze,
            fruit: Fruit::new(),
            score: 0,
            lives: 3,
            level: 1,
            dots_remaining: total_dots,
            total_dots,
            state: GameState::Attract,
            state_timer: 0.0,
            frighten_timer: 0.0,
            frighten_mode: 1,
            ghost_combo: 0,
            global_mode_timer: 0.0,
            scatter_mode: true,
            elroy_timer: 0,
            elroy_level: 0,
            sound_manager,
            menu: Menu::new(),
            attract: AttractScreen::new(),
            high_scores: HighScoreTable::new(),
            chomp_toggle: false,
            chomp_timer: 0.0,
            level_transition: false,
            flash_timer: 0.0,
            flash_on: true,
            ready_timer: 0.0,
            game_just_started: false,
            attract_timer: 0.0,
            show_level_screen: false,
            level_screen_timer: 0.0,
        }
    }

    fn count_dots(maze: &Vec<Vec<u8>>) -> u32 {
        let mut count = 0;
        for row in maze.iter() {
            for &tile in row.iter() {
                if tile == DOT || tile == POWER_PELLET_TILE {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn start_game(&mut self) {
        self.score = 0;
        self.lives = 3;
        self.level = 1;
        self.state = GameState::Ready;
        self.ready_timer = 2.0;
        self.reset_level();
        self.game_just_started = true;
    }

    fn reset_level(&mut self) {
        self.maze = self.original_maze.clone();
        self.dots_remaining = self.total_dots;
        self.pacman.reset();
        for ghost in self.ghosts.iter_mut() {
            ghost.reset();
        }
        self.fruit = Fruit::new();
        self.frighten_timer = 0.0;
        self.ghost_combo = 0;
        self.global_mode_timer = 0.0;
        self.scatter_mode = true;
        self.elroy_timer = 0;
        self.elroy_level = 0;
        self.level_transition = false;
    }

    fn reset_after_death(&mut self) {
        self.pacman.reset();
        for ghost in self.ghosts.iter_mut() {
            ghost.reset();
        }
        self.frighten_timer = 0.0;
        self.ghost_combo = 0;
        self.global_mode_timer = 0.0;
        self.scatter_mode = true;
    }

    pub fn update(&mut self, dt: f64, keys: &Vec<bool>) {
        match self.state {
            GameState::Attract => {
                self.attract_timer += dt;
                self.attract.update(dt);

                // Check for start
                if keys[0] || keys[28] { // Enter or Space
                    self.state = GameState::Ready;
                    self.ready_timer = 2.0;
                    self.start_game();
                }
            }
            GameState::Ready => {
                self.ready_timer -= dt;
                if self.ready_timer <= 0.0 {
                    self.state = GameState::Playing;
                }
            }
            GameState::Playing => {
                self.update_playing(dt, keys);
            }
            GameState::Dying => {
                self.state_timer += dt;
                self.pacman.update(&self.maze, dt);

                if self.state_timer > 2.0 {
                    self.lives -= 1;
                    if self.lives == 0 {
                        self.check_high_score();
                        self.state = GameState::GameOver;
                        self.state_timer = 0.0;
                    } else {
                        self.reset_after_death();
                        self.state = GameState::Ready;
                        self.ready_timer = 1.5;
                    }
                }
            }
            GameState::LevelComplete => {
                self.state_timer += dt;
                if self.state_timer > 3.0 {
                    self.level += 1;
                    if self.level > MAX_LEVEL {
                        self.level = 1; // Wrap around
                    }
                    self.reset_level();
                    self.state = GameState::Ready;
                    self.ready_timer = 2.0;
                }
            }
            GameState::GameOver => {
                self.state_timer += dt;
                if self.state_timer > 3.0 {
                    if self.high_scores.is_high_score(self.score) {
                        self.state = GameState::HighScoreEntry;
                        self.menu.score_entry_chars = vec![' '; 8];
                        self.menu.score_entry_pos = 0;
                    } else {
                        self.state = GameState::Attract;
                        self.attract_timer = 0.0;
                        self.attract = AttractScreen::new();
                    }
                }
            }
            GameState::HighScoreEntry => {
                // Handled by input
            }
            GameState::HighScoreTable => {
                self.state_timer += dt;
                if self.state_timer > 5.0 {
                    self.state = GameState::Attract;
                    self.attract_timer = 0.0;
                    self.attract = AttractScreen::new();
                }
            }
        }
    }

    fn update_playing(&mut self, dt: f64, keys: &Vec<bool>) {
        // Update global mode timer (scatter/chase cycling)
        self.global_mode_timer += dt;

        // Mode cycling: scatter 7s, chase 20s, scatter 7s, chase 20s, scatter 5s, chase 20s, scatter 5s, chase forever
        let mode_phases = [7.0, 20.0, 7.0, 20.0, 5.0, 20.0, 5.0, f64::MAX];
        let mut elapsed = 0.0;
        let mut phase = 0;
        for (i, &duration) in mode_phases.iter().enumerate() {
            if self.global_mode_timer < elapsed + duration {
                phase = i;
                break;
            }
            elapsed += duration;
        }
        self.scatter_mode = phase % 2 == 0;

        // Update Pac-Man
        let old_x = self.pacman.x;
        let old_y = self.pacman.y;
        self.pacman.update(&self.maze, dt);

        // Chomp sound
        if (self.pacman.x - old_x).abs() > 0.01 || (self.pacman.y - old_y).abs() > 0.01 {
            self.chomp_timer += dt;
            if self.chomp_timer >= 0.2 {
                self.chomp_timer = 0.0;
                self.chomp_toggle = !self.chomp_toggle;
                if self.chomp_toggle {
                    self.sound_manager.play("chomp");
                }
            }
        }

        // Check dot eating
        self.check_dot_eating();

        // Check fruit collision
        self.check_fruit_collision();

        // Update frighten timer
        if self.frighten_timer > 0.0 {
            self.frighten_timer -= dt;
            if self.frighten_timer <= 0.0 {
                for ghost in self.ghosts.iter_mut() {
                    if ghost.state == GhostState::Frightened {
                        ghost.state = GhostState::Normal;
                    }
                }
                self.ghost_combo = 0;
            }
        }

        // Update ghosts
        let pacman_pos = (self.pacman.x, self.pacman.y);
        let blinky_pos = (self.ghosts[0].x, self.ghosts[0].y);
        let pinky_pos = (self.ghosts[1].x, self.ghosts[1].y);

        for ghost in self.ghosts.iter_mut() {
            ghost.update(
                &self.maze,
                pacman_pos,
                blinky_pos,
                pinky_pos,
                dt,
                self.level,
                self.dots_remaining,
                self.global_mode_timer,
            );

            // Check collision with Pac-Man
            if self.state == GameState::Playing {
                self.check_ghost_collision(ghost);
            }
        }

        // Update fruit
        self.fruit.update(dt);

        // Check level complete
        if self.dots_remaining == 0 {
            self.state = GameState::LevelComplete;
            self.state_timer = 0.0;
            self.sound_manager.stop_all();
        }

        // Blinky Elroy speed up when few dots remain
        if self.dots_remaining < 20 {
            self.elroy_level = 2;
        } else if self.dots_remaining < 40 {
            self.elroy_level = 1;
        }
    }

    fn check_dot_eating(&mut self) {
        let col = self.pacman.x.floor() as i32;
        let row = self.pacman.y.floor() as i32;

        if row >= 0 && row < self.maze.len() as i32 && col >= 0 && col < self.maze[0].len() as i32 {
            let tile = self.maze[row as usize][col as usize];

            if tile == DOT {
                self.maze[row as usize][col as usize] = EMPTY;
                self.score += 10;
                self.dots_remaining -= 1;
                self.check_extra_life();
            } else if tile == POWER_PELLET_TILE {
                self.maze[row as usize][col as usize] = EMPTY;
                self.score += 50;
                self.dots_remaining -= 1;
                self.check_extra_life();

                // Activate frightened mode
                self.frighten_timer = self.get_frighten_duration();
                self.ghost_combo = 0;

                for ghost in self.ghosts.iter_mut() {
                    ghost.enter_frightened();
                }
            }
        }
    }

    fn get_frighten_duration(&self) -> f64 {
        match self.level {
            1 => 6.0,
            2 => 5.0,
            3..=4 => 4.0,
            5..=8 => 3.0,
            9..=12 => 2.0,
            13..=16 => 1.0,
            17..=20 => 0.5,
            _ => 0.0,
        }
    }

    fn check_ghost_collision(&mut self, ghost: &mut Ghost) {
        let dx = (self.pacman.x - ghost.x).abs();
        let dy = (self.pacman.y - ghost.y).abs();

        if dx < 0.5 && dy < 0.5 {
            match ghost.state {
                GhostState::Frightened => {
                    ghost.eat();
                    self.ghost_combo += 1;
                    let points = 200 * 2u32.pow(self.ghost_combo - 1);
                    self.score += points.min(1600);
                    self.sound_manager.play("eat_ghost");
                }
                GhostState::Normal => {
                    // Pac-Man dies
                    self.state = GameState::Dying;
                    self.state_timer = 0.0;
                    self.pacman.alive = false;
                    self.sound_manager.stop_all();
                    self.sound_manager.play("death");
                }
                GhostState::Eaten => {
                    // Already eaten, ignore
                }
                _ => {}
            }
        }
    }

    fn check_fruit_collision(&mut self) {
        if !self.fruit.active { return; }

        let dx = (self.pacman.x - self.fruit.x).abs();
        let dy = (self.pacman.y - self.fruit.y).abs();

        if dx < 0.5 && dy < 0.5 {
            self.score += self.fruit.points;
            self.fruit.active = false;
            self.fruit.show();
            self.sound_manager.play("eat_fruit");
        }
    }

    fn check_extra_life(&mut self) {
        // Extra life at 10000 points
        let life_threshold = 10000;
        let current_threshold = ((self.score / life_threshold) as u32) * life_threshold;
        let prev_threshold = ((self.score - 10) / life_threshold) as u32 * life_threshold;

        if current_threshold > prev_threshold && current_threshold > 0 {
            self.lives += 1;
            self.sound_manager.play("extra_life");
        }
    }

    fn check_high_score(&mut self) {
        // Score is checked when entering high score screen
    }

    pub fn handle_input(&mut self, key: sdl2::keyboard::Keycode) {
        match self.state {
            GameState::Playing => {
                match key {
                    sdl2::keyboard::Keycode::Up => self.pacman.next_direction = Direction::Up,
                    sdl2::keyboard::Keycode::Down => self.pacman.next_direction = Direction::Down,
                    sdl2::keyboard::Keycode::Left => self.pacman.next_direction = Direction::Left,
                    sdl2::keyboard::Keycode::Right => self.pacman.next_direction = Direction::Right,
                    _ => {}
                }
            }
            GameState::HighScoreEntry => {
                self.handle_score_entry(key);
            }
            GameState::GameOver => {
                if self.state_timer > 1.0 {
                    if self.high_scores.is_high_score(self.score) {
                        self.state = GameState::HighScoreEntry;
                        self.menu.score_entry_chars = vec![' '; 8];
                        self.menu.score_entry_pos = 0;
                    } else {
                        self.state = GameState::Attract;
                        self.attract_timer = 0.0;
                        self.attract = AttractScreen::new();
                    }
                }
            }
            _ => {}
        }
    }

    fn handle_score_entry(&mut self, key: sdl2::keyboard::Keycode) {
        let chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.- ";

        match key {
            sdl2::keyboard::Keycode::Left => {
                if self.menu.score_entry_pos > 0 {
                    self.menu.score_entry_pos -= 1;
                }
            }
            sdl2::keyboard::Keycode::Right => {
                if self.menu.score_entry_pos < 7 {
                    self.menu.score_entry_pos += 1;
                }
            }
            sdl2::keyboard::Keycode::Up => {
                let current = self.menu.score_entry_chars[self.menu.score_entry_pos as usize];
                let idx = chars.chars().position(|c| c == current).unwrap_or(0);
                let new_idx = (idx + 1) % chars.len();
                self.menu.score_entry_chars[self.menu.score_entry_pos as usize] = chars.chars().nth(new_idx).unwrap();
            }
            sdl2::keyboard::Keycode::Down => {
                let current = self.menu.score_entry_chars[self.menu.score_entry_pos as usize];
                let idx = chars.chars().position(|c| c == current).unwrap_or(0);
                let new_idx = if idx == 0 { chars.len() - 1 } else { idx - 1 };
                self.menu.score_entry_chars[self.menu.score_entry_pos as usize] = chars.chars().nth(new_idx).unwrap();
            }
            sdl2::keyboard::Keycode::Enter => {
                let name: String = self.menu.score_entry_chars.iter().collect();
                let name = name.trim().to_string();
                if !name.is_empty() {
                    self.high_scores.add_score(&name, self.score);
                }
                self.state = GameState::HighScoreTable;
                self.state_timer = 0.0;
            }
            _ => {}
        }
    }

    pub fn render(&self, renderer: &mut Renderer) {
        match self.state {
            GameState::Attract => {
                self.attract.render(renderer);
            }
            GameState::Ready => {
                self.render_game(renderer);
                renderer.draw_text_centered("READY!", 17, colors::READY_TEXT);
            }
            GameState::Playing => {
                self.render_game(renderer);
            }
            GameState::Dying => {
                self.render_game(renderer);
                // Draw death animation
                let frame = (self.state_timer * 6.0) as u32;
                if frame < 12 {
                    renderer.draw_pacman_death(self.pacman.x, self.pacman.y, frame);
                }
            }
            GameState::LevelComplete => {
                self.render_game(renderer);
                // Flash maze
                if (self.state_timer * 4.0) as u32 % 2 == 0 {
                    // Draw maze in white
                    self.render_maze_white(renderer);
                }
            }
            GameState::GameOver => {
                self.render_game(renderer);
                renderer.draw_text_centered("GAME  OVER", 17, colors::GAME_OVER_TEXT);
            }
            GameState::HighScoreEntry => {
                self.menu.render(renderer, &self.high_scores);
            }
            GameState::HighScoreTable => {
                self.menu.render(renderer, &self.high_scores);
            }
        }
    }

    fn render_game(&self, renderer: &mut Renderer) {
        renderer.clear();

        // Draw maze
        for row in 0..self.maze.len() {
            for col in 0..self.maze[row].len() {
                let tile = self.maze[row][col];
                if tile != EMPTY && tile != PACMAN_START && tile != GHOST_START {
                    renderer.draw_tile(col as u32, row as u32, tile);
                }
            }
        }

        // Draw fruit
        if self.fruit.active {
            renderer.draw_fruit(self.fruit.x, self.fruit.y, self.fruit.fruit_type);
        }
        if self.fruit.showing {
            renderer.draw_fruit(13.5, 17.0, self.fruit.fruit_type);
        }

        // Draw Pac-Man
        if self.state != GameState::Dying {
            renderer.draw_pacman(
                self.pacman.x,
                self.pacman.y,
                colors::PACMAN_YELLOW,
                self.pacman.mouth_frame,
                self.pacman.direction,
            );
        }

        // Draw ghosts
        for ghost in &self.ghosts {
            match ghost.state {
                GhostState::Eaten => {
                    // Just draw eyes
                    renderer.draw_ghost_eyes(ghost.x, ghost.y, ghost.direction);
                }
                GhostState::Dead => {}
                _ => {
                    let color = match ghost.ghost_type {
                        GhostType::Blinky => colors::RED,
                        GhostType::Pinky => colors::PINK,
                        GhostType::Inky => colors::CYAN,
                        GhostType::Clyde => colors::ORANGE,
                    };

                    let frightened = ghost.state == GhostState::Frightened;

                    // Flash when frighten timer is low
                    let show_frightened = if frightened && self.frighten_timer < 2.0 {
                        (self.frighten_timer * 4.0) as u32 % 2 == 0
                    } else {
                        frightened
                    };

                    renderer.draw_ghost(
                        ghost.x,
                        ghost.y,
                        color,
                        show_frightened,
                        ghost.eye_frame,
                        ghost.bob_offset,
                    );
                }
            }
        }

        // Draw score and lives
        renderer.draw_score(self.score, self.lives, self.level);
    }

    fn render_maze_white(&self, renderer: &mut Renderer) {
        for row in 0..self.maze.len() {
            for col in 0..self.maze[row].len() {
                if self.maze[row][col] == WALL {
                    let x = col as u32 * TILE_SIZE;
                    let y = row as u32 * TILE_SIZE;
                    renderer.fill_rect(x, y, TILE_SIZE, TILE_SIZE, colors::GHOST_WHITE);
                }
            }
        }
    }
}
