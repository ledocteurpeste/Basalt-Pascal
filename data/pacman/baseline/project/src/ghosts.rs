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
