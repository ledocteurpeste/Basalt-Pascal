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
