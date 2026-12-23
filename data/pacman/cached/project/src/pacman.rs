use crate::constants::*;
use crate::maze::*;

pub struct Pacman {
    pub x: f64,
    pub y: f64,
    pub direction: Direction,
    pub next_direction: Direction,
    pub mouth_frame: u32,
    pub mouth_timer: u32,
    pub anim_frame: u32,
    pub alive: bool,
    pub death_frame: u32,
    pub dots_eaten: u32,
}

impl Pacman {
    pub fn new() -> Self {
        Pacman {
            x: PACMAN_START_POS.0,
            y: PACMAN_START_POS.1,
            direction: Direction::Left,
            next_direction: Direction::Left,
            mouth_frame: 0,
            mouth_timer: 0,
            anim_frame: 0,
            alive: true,
            death_frame: 0,
            dots_eaten: 0,
        }
    }

    pub fn reset(&mut self) {
        self.x = PACMAN_START_POS.0;
        self.y = PACMAN_START_POS.1;
        self.direction = Direction::Left;
        self.next_direction = Direction::Left;
        self.mouth_frame = 0;
        self.mouth_timer = 0;
        self.alive = true;
        self.death_frame = 0;
    }

    pub fn update(&mut self, maze: &Vec<Vec<u8>>, dt: f64) {
        if !self.alive {
            self.death_frame += 1;
            return;
        }

        // Mouth animation
        self.mouth_timer += 1;
        if self.mouth_timer >= 4 {
            self.mouth_timer = 0;
            self.mouth_frame = (self.mouth_frame + 1) % 4;
        }

        let speed = PACMAN_SPEED * dt * 60.0;

        // Try to change direction
        if self.can_move(maze, self.next_direction) {
            self.direction = self.next_direction;
        }

        // Move in current direction
        if self.can_move(maze, self.direction) {
            self.x += self.direction.dx() as f64 * speed;
            self.y += self.direction.dy() as f64 * speed;
        }

        // Snap to center of tile when turning
        self.snap_to_center(maze);

        // Handle tunnel wrapping
        let (new_x, new_y) = wrap_position(self.x, self.y);
        self.x = new_x;
        self.y = new_y;
    }

    fn can_move(&self, maze: &Vec<Vec<u8>>, dir: Direction) -> bool {
        if dir == Direction::None { return false; }

        let next_x = self.x + dir.dx() as f64 * 0.5;
        let next_y = self.y + dir.dy() as f64 * 0.5;

        let col = next_x.floor() as i32;
        let row = next_y.floor() as i32;

        is_walkable(maze, col, row, false)
    }

    fn snap_to_center(&mut self, maze: &Vec<Vec<u8>>) {
        let col = self.x.floor();
        let row = self.y.floor();

        // Snap to center of corridor
        let center_x = col + 0.5;
        let center_y = row + 0.5;

        if (self.x - center_x).abs() < 0.15 {
            self.x = center_x;
        }
        if (self.y - center_y).abs() < 0.15 {
            self.y = center_y;
        }
    }

    pub fn get_tile(&self) -> (i32, i32) {
        (self.x.floor() as i32, self.y.floor() as i32)
    }
}
