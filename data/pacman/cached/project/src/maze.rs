use crate::constants::*;

// The classic Pac-Man maze layout
// 0=empty, 1=wall, 2=dot, 3=power pellet, 4=gate, 5=pacman start
// 6=ghost start, 7=tunnel left, 8=tunnel right, 9=ghost house
pub fn get_maze() -> Vec<Vec<u8>> {
    vec![
        // Row 0
        vec![1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
        // Row 1
        vec![1,2,2,2,2,2,2,2,2,2,2,2,2,1,1,2,2,2,2,2,2,2,2,2,2,2,2,1],
        // Row 2
        vec![1,2,1,1,1,1,2,1,1,1,1,1,2,1,1,2,1,1,1,1,1,2,1,1,1,1,2,1],
        // Row 3
        vec![1,3,1,1,1,1,2,1,1,1,1,1,2,1,1,2,1,1,1,1,1,2,1,1,1,1,3,1],
        // Row 4
        vec![1,2,1,1,1,1,2,1,1,1,1,1,2,1,1,2,1,1,1,1,1,2,1,1,1,1,2,1],
        // Row 5
        vec![1,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,1],
        // Row 6
        vec![1,2,1,1,1,1,2,1,1,2,1,1,1,1,1,1,1,1,2,1,1,2,1,1,1,1,2,1],
        // Row 7
        vec![1,2,1,1,1,1,2,1,1,2,1,1,1,1,1,1,1,1,2,1,1,2,1,1,1,1,2,1],
        // Row 8
        vec![1,2,2,2,2,2,2,1,1,2,2,2,2,1,1,2,2,2,2,1,1,2,2,2,2,2,2,1],
        // Row 9
        vec![1,1,1,1,1,1,2,1,1,1,1,1,0,1,1,0,1,1,1,1,1,2,1,1,1,1,1,1],
        // Row 10
        vec![0,0,0,0,0,1,2,1,1,1,1,0,0,0,0,0,0,1,1,1,1,2,1,0,0,0,0,0],
        // Row 11
        vec![0,0,0,0,0,1,2,1,1,0,0,0,0,0,0,0,0,0,0,1,1,2,1,0,0,0,0,0],
        // Row 12
        vec![0,0,0,0,0,1,2,1,1,0,1,1,1,9,9,1,1,1,0,1,1,2,1,0,0,0,0,0],
        // Row 13
        vec![7,0,0,0,0,1,2,1,1,0,1,9,9,9,9,9,9,1,0,1,1,2,1,0,0,0,0,8],
        // Row 14
        vec![0,0,0,0,0,1,2,1,1,0,1,9,9,9,9,9,9,1,0,1,1,2,1,0,0,0,0,0],
        // Row 15
        vec![0,0,0,0,0,1,2,1,1,0,1,1,1,1,1,1,1,1,0,1,1,2,1,0,0,0,0,0],
        // Row 16
        vec![0,0,0,0,0,1,2,1,1,0,0,0,0,0,0,0,0,0,0,1,1,2,1,0,0,0,0,0],
        // Row 17
        vec![0,0,0,0,0,1,2,1,1,0,1,1,1,1,1,1,1,1,0,1,1,2,1,0,0,0,0,0],
        // Row 18
        vec![1,1,1,1,1,1,2,1,1,0,1,1,1,1,1,1,1,1,0,1,1,2,1,1,1,1,1,1],
        // Row 19
        vec![1,2,2,2,2,2,2,2,2,2,2,2,2,1,1,2,2,2,2,2,2,2,2,2,2,2,2,1],
        // Row 20
        vec![1,2,1,1,1,1,2,1,1,1,1,1,2,1,1,2,1,1,1,1,1,2,1,1,1,1,2,1],
        // Row 21
        vec![1,2,1,1,1,1,2,1,1,1,1,1,2,1,1,2,1,1,1,1,1,2,1,1,1,1,2,1],
        // Row 22
        vec![1,3,2,2,1,1,2,2,2,2,2,2,2,0,0,2,2,2,2,2,2,2,1,1,2,2,3,1],
        // Row 23
        vec![1,1,1,2,1,1,2,1,1,2,1,1,1,1,1,1,1,1,2,1,1,2,1,1,2,1,1,1],
        // Row 24
        vec![1,1,1,2,1,1,2,1,1,2,1,1,1,1,1,1,1,1,2,1,1,2,1,1,2,1,1,1],
        // Row 25
        vec![1,2,2,2,2,2,2,2,2,2,2,2,2,1,1,2,2,2,2,2,2,2,2,2,2,2,2,1],
        // Row 26
        vec![1,2,1,1,1,1,1,1,1,1,1,1,2,1,1,2,1,1,1,1,1,1,1,1,1,1,2,1],
        // Row 27
        vec![1,2,1,1,1,1,1,1,1,1,1,1,2,1,1,2,1,1,1,1,1,1,1,1,1,1,2,1],
        // Row 28
        vec![1,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,1],
        // Row 29
        vec![1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
        // Row 30
        vec![0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
    ]
}

// Pac-Man start position (tile coordinates)
pub const PACMAN_START_POS: (f64, f64) = (13.5, 23.0);

// Ghost start positions (tile coordinates)
pub const BLINKY_START: (f64, f64) = (13.5, 11.0);
pub const PINKY_START: (f64, f64) = (13.5, 14.0);
pub const INKY_START: (f64, f64) = (11.5, 14.0);
pub const CLYDE_START: (f64, f64) = (15.5, 14.0);

// Ghost house exit
pub const GHOST_HOUSE_EXIT: (f64, f64) = (13.5, 11.0);

pub fn is_wall(maze: &Vec<Vec<u8>>, col: i32, row: i32) -> bool {
    if row < 0 || row >= maze.len() as i32 { return true; }
    if col < 0 || col >= maze[0].len() as i32 { return false; } // tunnel
    maze[row as usize][col as usize] == WALL
}

pub fn is_gate(maze: &Vec<Vec<u8>>, col: i32, row: i32) -> bool {
    if row < 0 || row >= maze.len() as i32 { return true; }
    if col < 0 || col >= maze[0].len() as i32 { return false; }
    maze[row as usize][col as usize] == GATE
}

pub fn is_walkable(maze: &Vec<Vec<u8>>, col: i32, row: i32, ghost: bool) -> bool {
    if row < 0 || row >= maze.len() as i32 { return false; }
    if col < 0 || col >= maze[0].len() as i32 {
        // Tunnel area - wrap around
        return row >= 13 && row <= 15;
    }
    let tile = maze[row as usize][col as usize];
    match tile {
        WALL => false,
        GATE => ghost, // Only ghosts can pass through gate
        _ => true,
    }
}

pub fn wrap_position(x: f64, y: f64) -> (f64, f64) {
    let max_x = MAZE_COLS as f64;
    if x < -0.5 { (max_x - 0.5, y) }
    else if x > max_x - 0.5 + 1.0 { (-0.5, y) }
    else { (x, y) }
}
