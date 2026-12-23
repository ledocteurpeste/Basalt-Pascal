pub const TILE_SIZE: u32 = 8;
pub const MAZE_COLS: u32 = 28;
pub const MAZE_ROWS: u32 = 31;
pub const SCREEN_WIDTH: u32 = MAZE_COLS * TILE_SIZE; // 224
pub const SCREEN_HEIGHT: u32 = MAZE_ROWS * TILE_SIZE + 56; // 304 (extra for score/HUD)
pub const SCALE: u32 = 3;
pub const SCALED_WIDTH: u32 = SCREEN_WIDTH * SCALE;  // 672
pub const SCALED_HEIGHT: u32 = SCREEN_HEIGHT * SCALE; // 912

pub const FPS: u32 = 60;
pub const PACMAN_SPEED: f64 = 0.08;
pub const GHOST_SPEED: f64 = 0.075;
pub const FRIGHTENED_GHOST_SPEED: f64 = 0.05;
pub const EATEN_GHOST_SPEED: f64 = 0.15;
pub const ELROY_SPEED: f64 = 0.08;
pub const ELROY2_SPEED: f64 = 0.085;

pub const FRUITS_PER_LEVEL: usize = 7;
pub const MAX_LEVEL: u32 = 256;

// Colors (exact arcade RGB values)
pub mod colors {
    pub const BLACK: (u8, u8, u8) = (0, 0, 0);
    pub const PACMAN_YELLOW: (u8, u8, u8) = (255, 255, 0);
    pub const MAZE_BLUE: (u8, u8, u8) = (33, 33, 255);
    pub const DOT_COLOR: (u8, u8, u8) = (255, 180, 150);
    pub const POWER_PELLET: (u8, u8, u8) = (255, 180, 150);
    pub const GHOST_WHITE: (u8, u8, u8) = (255, 255, 255);
    pub const FRIGHTENED_BLUE: (u8, u8, u8) = (33, 33, 255);
    pub const FRIGHTENED_WHITE: (u8, u8, u8) = (255, 255, 255);
    pub const RED: (u8, u8, u8) = (255, 0, 0);
    pub const PINK: (u8, u8, u8) = (255, 180, 255);
    pub const CYAN: (u8, u8, u8) = (0, 255, 255);
    pub const ORANGE: (u8, u8, u8) = (255, 180, 50);
    pub const GATE_COLOR: (u8, u8, u8) = (255, 180, 255);
    pub const TEXT_COLOR: (u8, u8, u8) = (255, 255, 255);
    pub const FRUIT_RED: (u8, u8, u8) = (255, 0, 0);
    pub const FRUIT_ORANGE: (u8, u8, u8) = (255, 128, 0);
    pub const FRUIT_GREEN: (u8, u8, u8) = (0, 255, 0);
    pub const LIVES_COLOR: (u8, u8, u8) = (255, 255, 0);
    pub const SCORE_COLOR: (u8, u8, u8) = (255, 255, 255);
    pub const READY_TEXT: (u8, u8, u8) = (255, 255, 0);
    pub const GAME_OVER_TEXT: (u8, u8, u8) = (255, 0, 0);
}

// Tile types
pub const EMPTY: u8 = 0;
pub const WALL: u8 = 1;
pub const DOT: u8 = 2;
pub const POWER_PELLET_TILE: u8 = 3;
pub const GATE: u8 = 4;
pub const PACMAN_START: u8 = 5;
pub const GHOST_START: u8 = 6;
pub const TUNNEL_LEFT: u8 = 7;
pub const TUNNEL_RIGHT: u8 = 8;
pub const GHOST_HOUSE: u8 = 9;

// Ghost states
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GhostState {
    Normal,
    Frightened,
    Eaten,
    Dead,
    InHouse,
}

// Directions
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    None,
}

impl Direction {
    pub fn dx(&self) -> i32 {
        match self {
            Direction::Left => -1,
            Direction::Right => 1,
            _ => 0,
        }
    }
    pub fn dy(&self) -> i32 {
        match self {
            Direction::Up => -1,
            Direction::Down => 1,
            _ => 0,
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

// Ghost personality types
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GhostType {
    Blinky, // Red - chases Pac-Man directly
    Pinky,  // Pink - targets 4 tiles ahead of Pac-Man
    Inky,   // Cyan - uses Blinky and Pinky positions
    Clyde,  // Orange - chases but flees when close
}

// Fruit types per level
pub fn fruit_for_level(level: u32) -> (u8, u32) {
    // Returns (fruit_type, points)
    match level {
        1 => (0, 100),   // Cherry
        2 => (1, 300),   // Strawberry
        3 => (2, 500),   // Peach
        4 => (3, 700),   // Apple
        5 => (4, 1000),  // Grapes
        6 => (5, 2000),  // Galaxian
        7 => (6, 3000),  // Bell
        _ => {
            if level < 19 { (6, 3000) }
            else if level < 29 { (7, 5000) } // Key
            else { (8, 50000) } // 1UP
        }
    }
}
