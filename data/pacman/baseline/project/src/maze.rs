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
