use crate::constants::*;
use crate::maze::*;
use rand::Rng;

pub struct Ghost {
    pub x: f64,
    pub y: f64,
    pub direction: Direction,
    pub state: GhostState,
    pub ghost_type: GhostType,
    pub start_pos: (f64, f64),
    pub frighten_timer: f64,
    pub eaten_timer: f64,
    pub scatter_target: (i32, i32),
    pub house_timer: f64,
    pub eye_frame: u32,
    pub eye_timer: u32,
    pub bob_offset: f64,
    pub bob_timer: f64,
}

impl Ghost {
    pub fn new(ghost_type: GhostType, start_pos: (f64, f64)) -> Self {
        let scatter_target = match ghost_type {
            GhostType::Blinky => (25, 0),
            GhostType::Pinky => (2, 0),
            GhostType::Inky => (27, 30),
            GhostType::Clyde => (0, 30),
        };

        Ghost {
            x: start_pos.0,
            y: start_pos.1,
            direction: Direction::Up,
            state: GhostState::InHouse,
            ghost_type,
            start_pos,
            frighten_timer: 0.0,
            eaten_timer: 0.0,
            scatter_target,
            house_timer: 0.0,
            eye_frame: 0,
            eye_timer: 0,
            bob_offset: 0.0,
            bob_timer: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.x = self.start_pos.0;
        self.y = self.start_pos.1;
        self.direction = Direction::Up;
        self.state = GhostState::InHouse;
        self.frighten_timer = 0.0;
        self.eaten_timer = 0.0;
        self.house_timer = 0.0;
    }

    pub fn enter_frightened(&mut self) {
        if self.state != GhostState::Eaten && self.state != GhostState::Dead {
            self.state = GhostState::Frightened;
            self.direction = self.direction.opposite();
        }
    }

    pub fn eat(&mut self) {
        self.state = GhostState::Eaten;
        self.eaten_timer = 0.0;
    }

    pub fn update(
        &mut self,
        maze: &Vec<Vec<u8>>,
        pacman_pos: (f64, f64),
        blinky_pos: (f64, f64),
        pinky_pos: (f64, f64),
        dt: f64,
        level: u32,
        dots_eaten: u32,
        global_mode_timer: f64,
    ) {
        // Bob animation for eyes
        self.bob_timer += dt;
        self.bob_offset = (self.bob_timer * 4.0).sin() * 0.1;

        // Eye animation
        self.eye_timer += dt;
        if self.eye_timer >= 0.3 {
            self.eye_timer = 0.0;
            self.eye_frame = (self.eye_frame + 1) % 2;
        }

        match self.state {
            GhostState::InHouse => {
                self.house_timer += dt;
                // Bob up and down in house
                self.y = self.start_pos.1 + (self.bob_timer * 2.0).sin() * 0.3;

                let release_time = match self.ghost_type {
                    GhostType::Blinky => 0.0,
                    GhostType::Pinky => 2.0,
                    GhostType::Inky => 5.0,
                    GhostType::Clyde => 8.0,
                };

                if self.house_timer >= release_time {
                    self.state = GhostState::Normal;
                    self.x = GHOST_HOUSE_EXIT.0;
                    self.y = GHOST_HOUSE_EXIT.1;
                    self.direction = Direction::Up;
                }
                return;
            }
            GhostState::Eaten => {
                self.eaten_timer += dt;
                let speed = EATEN_GHOST_SPEED * dt * 60.0;

                if self.move_toward(maze, GHOST_HOUSE_EXIT.0, GHOST_HOUSE_EXIT.1, speed) {
                    self.state = GhostState::InHouse;
                    self.house_timer = 0.0;
                    self.x = self.start_pos.0;
                    self.y = self.start_pos.1;
                }
                return;
            }
            GhostState::Dead => return,
            GhostState::Frightened => {
                self.frighten_timer -= dt;
                if self.frighten_timer <= 0.0 {
                    self.state = GhostState::Normal;
                }
            }
            GhostState::Normal => {}
        }

        // Determine target
        let target = self.get_target(pacman_pos, blinky_pos, pinky_pos, global_mode_timer);

        let speed = match self.state {
            GhostState::Frightened => FRIGHTENED_GHOST_SPEED,
            _ => {
                // Speed increases with level
                let base = GHOST_SPEED;
                if level >= 5 { base * 1.05 }
                else if level >= 3 { base * 1.02 }
                else { base }
            }
        } * dt * 60.0;

        self.move_toward_target(maze, target, speed);

        // Handle tunnel wrapping
        let (new_x, new_y) = wrap_position(self.x, self.y);
        self.x = new_x;
        self.y = new_y;
    }

    fn get_target(
        &self,
        pacman_pos: (f64, f64),
        blinky_pos: (f64, f64),
        pinky_pos: (f64, f64),
        _global_mode_timer: f64,
    ) -> (f64, f64) {
        match self.ghost_type {
            GhostType::Blinky => {
                // Direct chase
                (pacman_pos.0, pacman_pos.1)
            }
            GhostType::Pinky => {
                // Target 4 tiles ahead of Pac-Man
                let dx = pacman_pos.0 + self.direction.dx() as f64 * 4.0;
                let dy = pacman_pos.1 + self.direction.dy() as f64 * 4.0;
                (dx, dy)
            }
            GhostType::Inky => {
                // Use Blinky and Pinky positions
                let ahead_x = pacman_pos.0 + self.direction.dx() as f64 * 2.0;
                let ahead_y = pacman_pos.1 + self.direction.dy() as f64 * 2.0;
                let dx = ahead_x * 2.0 - blinky_pos.0;
                let dy = ahead_y * 2.0 - blinky_pos.1;
                (dx, dy)
            }
            GhostType::Clyde => {
                // Chase when far, scatter when close
                let dist = ((self.x - pacman_pos.0).powi(2) + (self.y - pacman_pos.1).powi(2)).sqrt();
                if dist > 8.0 {
                    (pacman_pos.0, pacman_pos.1)
                } else {
                    (self.scatter_target.0 as f64, self.scatter_target.1 as f64)
                }
            }
        }
    }

    fn move_toward_target(
        &mut self,
        maze: &Vec<Vec<u8>>,
        target: (f64, f64),
        speed: f64,
    ) {
        let can_ghost = self.state == GhostState::Eaten || self.state == GhostState::Normal;

        // At intersections, choose direction
        let col = self.x.floor() as i32;
        let row = self.y.floor() as i32;

        // Check if near center of tile
        let near_center = (self.x - col as f64 - 0.5).abs() < 0.15
            && (self.y - row as f64 - 0.5).abs() < 0.15;

        if near_center {
            self.x = col as f64 + 0.5;
            self.y = row as f64 + 0.5;

            let best_dir = if self.state == GhostState::Frightened {
                self.get_random_direction(maze, can_ghost)
            } else {
                self.get_best_direction(maze, target, can_ghost)
            };

            if best_dir != Direction::None {
                self.direction = best_dir;
            }
        }

        // Move
        let new_x = self.x + self.direction.dx() as f64 * speed;
        let new_y = self.y + self.direction.dy() as f64 * speed;

        let next_col = new_x.floor() as i32;
        let next_row = new_y.floor() as i32;

        if is_walkable(maze, next_col, next_row, can_ghost) {
            self.x = new_x;
            self.y = new_y;
        } else {
            // Snap to center
            self.x = col as f64 + 0.5;
            self.y = row as f64 + 0.5;
        }
    }

    fn move_toward(&mut self, maze: &Vec<Vec<u8>>, tx: f64, ty: f64, speed: f64) -> bool {
        let col = self.x.floor() as i32;
        let row = self.y.floor() as i32;

        let near_center = (self.x - col as f64 - 0.5).abs() < 0.2
            && (self.y - row as f64 - 0.5).abs() < 0.2;

        if near_center {
            self.x = col as f64 + 0.5;
            self.y = row as f64 + 0.5;

            let best = self.get_best_direction_to(maze, tx, ty, true);
            if best != Direction::None {
                self.direction = best;
            }
        }

        let new_x = self.x + self.direction.dx() as f64 * speed;
        let new_y = self.y + self.direction.dy() as f64 * speed;

        let next_col = new_x.floor() as i32;
        let next_row = new_y.floor() as i32;

        if is_walkable(maze, next_col, next_row, true) {
            self.x = new_x;
            self.y = new_y;
        } else {
            self.x = col as f64 + 0.5;
            self.y = row as f64 + 0.5;
        }

        // Check if reached ghost house
        ((self.x - tx).abs() < 1.0 && (self.y - ty).abs() < 1.0)
    }

    fn get_best_direction(
        &self,
        maze: &Vec<Vec<u8>>,
        target: (f64, f64),
        can_ghost: bool,
    ) -> Direction {
        let dirs = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];
        let opposite = self.direction.opposite();

        let mut best_dir = Direction::None;
        let mut best_dist = f64::MAX;

        for &dir in &dirs {
            if dir == opposite { continue; }

            let col = (self.x + dir.dx() as f64 * 0.5).floor() as i32;
            let row = (self.y + dir.dy() as f64 * 0.5).floor() as i32;

            if !is_walkable(maze, col, row, can_ghost) { continue; }

            let dist = ((col as f64 + 0.5 - target.0).powi(2)
                + (row as f64 + 0.5 - target.1).powi(2)).sqrt();

            if dist < best_dist {
                best_dist = dist;
                best_dir = dir;
            }
        }

        best_dir
    }

    fn get_best_direction_to(
        &self,
        maze: &Vec<Vec<u8>>,
        tx: f64,
        ty: f64,
        can_ghost: bool,
    ) -> Direction {
        self.get_best_direction(maze, (tx, ty), can_ghost)
    }

    fn get_random_direction(&self, maze: &Vec<Vec<u8>>, can_ghost: bool) -> Direction {
        let dirs = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];
        let opposite = self.direction.opposite();

        let mut valid = Vec::new();
        for &dir in &dirs {
            if dir == opposite { continue; }
            let col = (self.x + dir.dx() as f64 * 0.5).floor() as i32;
            let row = (self.y + dir.dy() as f64 * 0.5).floor() as i32;
            if is_walkable(maze, col, row, can_ghost) {
                valid.push(dir);
            }
        }

        if valid.is_empty() {
            opposite
        } else {
            let mut rng = rand::thread_rng();
            valid[rng.gen_range(0..valid.len())]
        }
    }

    pub fn get_tile(&self) -> (i32, i32) {
        (self.x.floor() as i32, self.y.floor() as i32)
    }
}
