use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;
use sdl2::ttf::Sdl2TtfContext;
use crate::constants::*;

pub struct Renderer {
    canvas: Canvas<Window>,
    font: Option<sdl2::ttf::Font<'static, 'static>>,
    pixel_buffer: Vec<(u8, u8, u8)>,
}

impl Renderer {
    pub fn new(canvas: Canvas<Window>, ttf_context: &Sdl2TtfContext) -> Self {
        let font = ttf_context
            .load_font("/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf", 12)
            .ok()
            .map(|f| f.solid(true));

        Renderer {
            canvas,
            font,
            pixel_buffer: vec![(0, 0, 0); (SCREEN_WIDTH * SCREEN_HEIGHT) as usize],
        }
    }

    pub fn clear(&mut self) {
        for pixel in self.pixel_buffer.iter_mut() {
            *pixel = colors::BLACK;
        }
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: (u8, u8, u8)) {
        if x < SCREEN_WIDTH && y < SCREEN_HEIGHT {
            self.pixel_buffer[(y * SCREEN_WIDTH + x) as usize] = color;
        }
    }

    pub fn fill_rect(&mut self, x: u32, y: u32, w: u32, h: u32, color: (u8, u8, u8)) {
        for dy in 0..h {
            for dx in 0..w {
                self.set_pixel(x + dx, y + dy, color);
            }
        }
    }

    pub fn draw_tile(&mut self, col: u32, row: u32, tile_type: u8) {
        let x = col * TILE_SIZE;
        let y = row * TILE_SIZE;

        match tile_type {
            WALL => self.draw_wall_tile(col, row),
            DOT => self.draw_dot(x + 3, y + 3),
            POWER_PELLET_TILE => self.draw_power_pellet(x + 3, y + 3),
            GATE => self.draw_gate(x, y),
            _ => {}
        }
    }

    fn draw_wall_tile(&mut self, col: u32, row: u32) {
        let x = col * TILE_SIZE;
        let y = row * TILE_SIZE;

        // Draw wall segments based on neighbors
        let maze = crate::maze::get_maze();

        let up = if row > 0 { maze[row as usize - 1][col as usize] == WALL } else { false };
        let down = if row < maze.len() as u32 - 1 { maze[row as usize + 1][col as usize] == WALL } else { false };
        let left = if col > 0 { maze[row as usize][col as usize - 1] == WALL } else { false };
        let right = if col < maze[0].len() as u32 - 1 { maze[row as usize][col as usize + 1] == WALL } else { false };

        // Draw wall with rounded corners
        let blue = colors::MAZE_BLUE;

        // Always draw center
        self.fill_rect(x + 2, y + 2, 4, 4, blue);

        if up { self.fill_rect(x + 2, y, 4, 3, blue); }
        if down { self.fill_rect(x + 2, y + 5, 4, 3, blue); }
        if left { self.fill_rect(x, y + 2, 3, 4, blue); }
        if right { self.fill_rect(x + 5, y + 2, 3, 4, blue); }

        // Corners
        if up && left { self.fill_rect(x, y, 3, 3, blue); }
        if up && right { self.fill_rect(x + 5, y, 3, 3, blue); }
        if down && left { self.fill_rect(x, y + 5, 3, 3, blue); }
        if down && right { self.fill_rect(x + 5, y + 5, 3, 3, blue); }
    }

    fn draw_dot(&mut self, x: u32, y: u32) {
        self.set_pixel(x, y, colors::DOT_COLOR);
        self.set_pixel(x + 1, y, colors::DOT_COLOR);
        self.set_pixel(x, y + 1, colors::DOT_COLOR);
        self.set_pixel(x + 1, y + 1, colors::DOT_COLOR);
    }

    fn draw_power_pellet(&mut self, x: u32, y: u32) {
        // 4x4 power pellet
        for dy in 0..4 {
            for dx in 0..4 {
                self.set_pixel(x + dx - 1, y + dy - 1, colors::POWER_PELLET);
            }
        }
    }

    fn draw_gate(&mut self, x: u32, y: u32) {
        self.fill_rect(x, y + 3, TILE_SIZE, 2, colors::GATE_COLOR);
    }

    pub fn draw_pacman(&mut self, tile_x: f64, tile_y: f64, color: (u8, u8, u8), mouth_frame: u32, direction: Direction) {
        let px = (tile_x * TILE_SIZE as f64) as i32;
        let py = (tile_y * TILE_SIZE as f64) as i32;
        let cx = px + 4;
        let cy = py + 4;
        let radius = 3.5;

        // Mouth angle based on frame
        let mouth_angle = match mouth_frame {
            0 => 0.0,
            1 => 20.0,
            2 => 40.0,
            _ => 20.0,
        };

        let base_angle = match direction {
            Direction::Right => 0.0,
            Direction::Down => 90.0,
            Direction::Left => 180.0,
            Direction::Up => 270.0,
            Direction::None => 0.0,
        };

        let start_angle = base_angle + mouth_angle;
        let end_angle = base_angle + 360.0 - mouth_angle;

        // Draw filled circle with mouth cut out
        for dy in -5..=5 {
            for dx in -5..=5 {
                let dist = ((dx * dx + dy * dy) as f64).sqrt();
                if dist <= radius {
                    let angle = (dy as f64).atan2(dx as f64).to_degrees();
                    let norm_angle = (angle + 360.0) % 360.0;

                    let in_mouth = if start_angle < end_angle {
                        norm_angle > start_angle && norm_angle < end_angle
                    } else {
                        norm_angle > start_angle || norm_angle < end_angle
                    };

                    if !in_mouth {
                        let sx = (cx + dx) as u32;
                        let sy = (cy + dy) as u32;
                        if sx < SCREEN_WIDTH && sy < SCREEN_HEIGHT {
                            self.set_pixel(sx, sy, color);
                        }
                    }
                }
            }
        }
    }

    pub fn draw_pacman_death(&mut self, tile_x: f64, tile_y: f64, frame: u32) {
        let px = (tile_x * TILE_SIZE as f64) as i32;
        let py = (tile_y * TILE_SIZE as f64) as i32;
        let cx = px + 4;
        let cy = py + 4;

        // Death animation: Pac-Man opens mouth until he disappears
        let max_angle = 180.0;
        let angle = (frame as f64 / 12.0) * max_angle;

        if frame >= 12 { return; }

        let radius = 3.5;
        for dy in -5..=5 {
            for dx in -5..=5 {
                let dist = ((dx * dx + dy * dy) as f64).sqrt();
                if dist <= radius {
                    let a = (dy as f64).atan2(dx as f64).to_degrees();
                    let norm = (a + 360.0) % 360.0;

                    let half = 90.0 - angle / 2.0;
                    let in_mouth = norm > (360.0 - half) % 360.0 || norm < half;

                    if !in_mouth {
                        let sx = (cx + dx) as u32;
                        let sy = (cy + dy) as u32;
                        if sx < SCREEN_WIDTH && sy < SCREEN_HEIGHT {
                            self.set_pixel(sx, sy, colors::PACMAN_YELLOW);
                        }
                    }
                }
            }
        }
    }

    pub fn draw_ghost(&mut self, tile_x: f64, tile_y: f64, color: (u8, u8, u8), frightened: bool, eye_frame: u32, bob: f64) {
        let px = (tile_x * TILE_SIZE as f64) as i32;
        let py = (tile_y * TILE_SIZE as f64) as i32;
        let cx = px + 4;
        let cy = py + 4;

        let body_color = if frightened {
            colors::FRIGHTENED_BLUE
        } else {
            color
        };

        // Ghost body (top half circle + bottom wavy)
        let radius = 3.5;

        // Top dome
        for dy in -5..=0 {
            for dx in -5..=5 {
                let dist = ((dx * dx + dy * dy) as f64).sqrt();
                if dist <= radius {
                    let sx = (cx + dx) as u32;
                    let sy = (cy + dy) as u32;
                    if sx < SCREEN_WIDTH && sy < SCREEN_HEIGHT {
                        self.set_pixel(sx, sy, body_color);
                    }
                }
            }
        }

        // Body sides
        for dy in 0..4 {
            for dx in -4..=4 {
                let sx = (cx + dx) as u32;
                let sy = (cy + dy) as u32;
                if sx < SCREEN_WIDTH && sy < SCREEN_HEIGHT {
                    self.set_pixel(sx, sy, body_color);
                }
            }
        }

        // Wavy bottom
        let wave_offset = (bob * 10.0) as i32;
        for dx in -4..=4 {
            let wave_y = if (dx + wave_offset) % 3 == 0 { 4 } else { 3 };
            for dy in 0..=wave_y {
                let sx = (cx + dx) as u32;
                let sy = (cy + dy) as u32;
                if sx < SCREEN_WIDTH && sy < SCREEN_HEIGHT {
                    self.set_pixel(sx, sy, body_color);
                }
            }
        }

        // Eyes
        if frightened {
            // Frightened face
            let eye_color = colors::FRIGHTENED_WHITE;
            // Two dots for eyes
            self.set_pixel((cx - 2) as u32, (cy - 1) as u32, eye_color);
            self.set_pixel((cx + 2) as u32, (cy - 1) as u32, eye_color);
            // Wavy mouth
            for dx in -2..=2 {
                let my = if dx % 2 == 0 { cy + 2 } else { cy + 1 };
                self.set_pixel((cx + dx) as u32, my as u32, eye_color);
            }
        } else {
            // Normal eyes (white with blue pupils)
            let eye_dx = match eye_frame {
                0 => 0,
                _ => 1,
            };

            // Left eye
            self.set_pixel((cx - 2) as u32, (cy - 1) as u32, colors::GHOST_WHITE);
            self.set_pixel((cx - 1) as u32, (cy - 1) as u32, colors::GHOST_WHITE);
            self.set_pixel((cx - 2) as u32, (cy - 2) as u32, colors::GHOST_WHITE);
            self.set_pixel((cx - 1) as u32, (cy - 2) as u32, colors::GHOST_WHITE);
            // Pupil
            self.set_pixel((cx - 2 + eye_dx as i32) as u32, (cy - 1) as u32, colors::MAZE_BLUE);

            // Right eye
            self.set_pixel((cx + 1) as u32, (cy - 1) as u32, colors::GHOST_WHITE);
            self.set_pixel((cx + 2) as u32, (cy - 1) as u32, colors::GHOST_WHITE);
            self.set_pixel((cx + 1) as u32, (cy - 2) as u32, colors::GHOST_WHITE);
            self.set_pixel((cx + 2) as u32, (cy - 2) as u32, colors::GHOST_WHITE);
            // Pupil
            self.set_pixel((cx + 1 + eye_dx as i32) as u32, (cy - 1) as u32, colors::MAZE_BLUE);
        }
    }

    pub fn draw_ghost_eyes(&mut self, tile_x: f64, tile_y: f64, direction: Direction) {
        let px = (tile_x * TILE_SIZE as f64) as i32;
        let py = (tile_y * TILE_SIZE as f64) as i32;
        let cx = px + 4;
        let cy = py + 4;

        let (dx, dy) = match direction {
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::None => (0, 0),
        };

        // Left eye
        self.set_pixel((cx - 2) as u32, (cy - 1) as u32, colors::GHOST_WHITE);
        self.set_pixel((cx - 1) as u32, (cy - 1) as u32, colors::GHOST_WHITE);
        self.set_pixel((cx - 2) as u32, (cy - 2) as u32, colors::GHOST_WHITE);
        self.set_pixel((cx - 1) as u32, (cy - 2) as u32, colors::GHOST_WHITE);
        self.set_pixel((cx - 2 + dx) as u32, (cy - 1 + dy) as u32, colors::MAZE_BLUE);

        // Right eye
        self.set_pixel((cx + 1) as u32, (cy - 1) as u32, colors::GHOST_WHITE);
        self.set_pixel((cx + 2) as u32, (cy - 1) as u32, colors::GHOST_WHITE);
        self.set_pixel((cx + 1) as u32, (cy - 2) as u32, colors::GHOST_WHITE);
        self.set_pixel((cx + 2) as u32, (cy - 2) as u32, colors::GHOST_WHITE);
        self.set_pixel((cx + 1 + dx) as u32, (cy - 1 + dy) as u32, colors::MAZE_BLUE);
    }

    pub fn draw_fruit(&mut self, tile_x: f64, tile_y: f64, fruit_type: u8) {
        let px = (tile_x * TILE_SIZE as f64) as i32;
        let py = (tile_y * TILE_SIZE as f64) as i32;
        let cx = px + 4;
        let cy = py + 4;

        let color = match fruit_type {
            0 => colors::FRUIT_RED,    // Cherry
            1 => colors::FRUIT_RED,    // Strawberry
            2 => colors::FRUIT_ORANGE, // Peach
            3 => colors::FRUIT_RED,    // Apple
            4 => colors::FRUIT_GREEN,  // Grapes
            5 => colors::CYAN,         // Galaxian
            6 => colors::FRUIT_ORANGE, // Bell
            7 => colors::CYAN,         // Key
            _ => colors::FRUIT_RED,    // 1UP
        };

        // Simple fruit shape
        for dy in -2..=2 {
            for dx in -2..=2 {
                if dx * dx + dy * dy <= 5 {
                    let sx = (cx + dx) as u32;
                    let sy = (cy + dy) as u32;
                    if sx < SCREEN_WIDTH && sy < SCREEN_HEIGHT {
                        self.set_pixel(sx, sy, color);
                    }
                }
            }
        }

        // Stem for some fruits
        if fruit_type <= 3 {
            self.set_pixel(cx as u32, (cy - 3) as u32, colors::FRUIT_GREEN);
            self.set_pixel((cx + 1) as u32, (cy - 3) as u32, colors::FRUIT_GREEN);
        }
    }

    pub fn draw_lives(&mut self, count: u32) {
        for i in 0..count {
            let x = 2 + i * 8;
            let y = (MAZE_ROWS * TILE_SIZE + 8) as u32;
            self.draw_pacman_at(x, y, colors::PACMAN_YELLOW, 1, Direction::Right);
        }
    }

    fn draw_pacman_at(&mut self, x: u32, y: u32, color: (u8, u8, u8), mouth_frame: u32, direction: Direction) {
        let cx = x as i32 + 4;
        let cy = y as i32 + 4;
        let radius = 3.5;

        let mouth_angle = match mouth_frame {
            0 => 0.0,
            1 => 20.0,
            2 => 40.0,
            _ => 20.0,
        };

        let base_angle = match direction {
            Direction::Right => 0.0,
            Direction::Down => 90.0,
            Direction::Left => 180.0,
            Direction::Up => 270.0,
            Direction::None => 0.0,
        };

        let start_angle = base_angle + mouth_angle;
        let end_angle = base_angle + 360.0 - mouth_angle;

        for dy in -5..=5 {
            for dx in -5..=5 {
                let dist = ((dx * dx + dy * dy) as f64).sqrt();
                if dist <= radius {
                    let angle = (dy as f64).atan2(dx as f64).to_degrees();
                    let norm_angle = (angle + 360.0) % 360.0;

                    let in_mouth = if start_angle < end_angle {
                        norm_angle > start_angle && norm_angle < end_angle
                    } else {
                        norm_angle > start_angle || norm_angle < end_angle
                    };

                    if !in_mouth {
                        let sx = (cx + dx) as u32;
                        let sy = (cy + dy) as u32;
                        if sx < SCREEN_WIDTH && sy < SCREEN_HEIGHT {
                            self.set_pixel(sx, sy, color);
                        }
                    }
                }
            }
        }
    }

    pub fn draw_text_centered(&mut self, text: &str, row: u32, color: (u8, u8, u8)) {
        let y = row * TILE_SIZE;
        let x = (SCREEN_WIDTH - text.len() as u32 * 6) / 2;
        self.draw_text_at(text, x, y, color);
    }

    pub fn draw_text_centered_at(&mut self, text: &str, tile_x: f64, tile_y: f64, color: (u8, u8, u8)) {
        let x = (tile_x * TILE_SIZE as f64) as u32;
        let y = (tile_y * TILE_SIZE as f64) as u32;
        let text_x = x.saturating_sub((text.len() as u32 * 6) / 2);
        self.draw_text_at(text, text_x, y, color);
    }

    pub fn draw_text_at(&mut self, text: &str, x: u32, y: u32, color: (u8, u8, u8)) {
        // Simple pixel font - 5x7 characters
        let font_data = self::get_font_data();

        for (i, ch) in text.chars().enumerate() {
            let char_x = x + i as u32 * 6;
            if let Some(glyph) = font_data.get(&ch) {
                for row in 0..7 {
                    for col in 0..5 {
                        if (glyph[row] >> (4 - col)) & 1 == 1 {
                            let px = char_x + col;
                            let py = y + row;
                            if px < SCREEN_WIDTH && py < SCREEN_HEIGHT {
                                self.set_pixel(px, py, color);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn draw_score(&mut self, score: u32, lives: u32, level: u32) {
        // Score at top
        self.draw_text_at(
            &format!("{}", score),
            4,
            0,
            colors::SCORE_COLOR,
        );

        // Level indicator
        self.draw_text_at(
            &format!("LEVEL {}", level),
            SCREEN_WIDTH - 60,
            0,
            colors::SCORE_COLOR,
        );

        // Lives at bottom
        self.draw_lives(lives);
    }

    pub fn render_to_screen(&mut self) {
        // Draw pixel buffer to canvas
        for y in 0..SCREEN_HEIGHT {
            for x in 0..SCREEN_WIDTH {
                let (r, g, b) = self.pixel_buffer[(y * SCREEN_WIDTH + x) as usize];
                self.canvas.set_draw_color(Color::RGB(r, g, b));
                self.canvas
                    .draw_point(Rect::new(
                        (x * SCALE) as i32,
                        (y * SCALE) as i32,
                        SCALE,
                        SCALE,
                    ))
                    .unwrap();
            }
        }
        self.canvas.present();
    }

    pub fn render_fast(&mut self) {
        // More efficient rendering using SDL texture
        self.canvas.set_draw_color(Color::RGB(0, 0, 0));
        self.canvas.clear();

        // Draw each pixel as a scaled point
        for y in 0..SCREEN_HEIGHT {
            let mut x = 0;
            while x < SCREEN_WIDTH {
                let (r, g, b) = self.pixel_buffer[(y * SCREEN_WIDTH + x) as usize];
                if r != 0 || g != 0 || b != 0 {
                    self.canvas.set_draw_color(Color::RGB(r, g, b));
                    let _ = self.canvas.draw_point(Rect::new(
                        (x * SCALE) as i32,
                        (y * SCALE) as i32,
                        SCALE,
                        SCALE,
                    ));
                }
                x += 1;
            }
        }
        self.canvas.present();
    }
}

// Simple 5x7 pixel font
fn get_font_data() -> std::collections::HashMap<char, [u8; 7]> {
    let mut map = std::collections::HashMap::new();

    map.insert('0', [0x7C, 0x82, 0x82, 0x82, 0x82, 0x82, 0x7C]);
    map.insert('1', [0x18, 0x28, 0x08, 0x08, 0x08, 0x08, 0x7E]);
    map.insert('2', [0x7C, 0x02, 0x02, 0x7C, 0x80, 0x80, 0xFE]);
    map.insert('3', [0x7C, 0x02, 0x02, 0x3C, 0x02, 0x02, 0x7C]);
    map.insert('4', [0x84, 0x84, 0x84, 0xFE, 0x04, 0x04, 0x04]);
    map.insert('5', [0xFE, 0x80, 0x80, 0xFC, 0x02, 0x02, 0xFC]);
    map.insert('6', [0x7C, 0x80, 0x80, 0xFC, 0x82, 0x82, 0x7C]);
    map.insert('7', [0xFE, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40]);
    map.insert('8', [0x7C, 0x82, 0x82, 0x7C, 0x82, 0x82, 0x7C]);
    map.insert('9', [0x7C, 0x82, 0x82, 0x7E, 0x02, 0x02, 0x7C]);

    map.insert('A', [0x38, 0x44, 0x82, 0xFE, 0x82, 0x82, 0x82]);
    map.insert('B', [0xFC, 0x82, 0x82, 0xFC, 0x82, 0x82, 0xFC]);
    map.insert('C', [0x7C, 0x82, 0x80, 0x80, 0x80, 0x82, 0x7C]);
    map.insert('D', [0xF8, 0x84, 0x82, 0x82, 0x82, 0x84, 0xF8]);
    map.insert('E', [0xFE, 0x80, 0x80, 0xF8, 0x80, 0x80, 0xFE]);
    map.insert('F', [0xFE, 0x80, 0x80, 0xF8, 0x80, 0x80, 0x80]);
    map.insert('G', [0x7C, 0x82, 0x80, 0x8E, 0x82, 0x82, 0x7C]);
    map.insert('H', [0x82, 0x82, 0x82, 0xFE, 0x82, 0x82, 0x82]);
    map.insert('I', [0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x7E]);
    map.insert('J', [0x02, 0x02, 0x02, 0x02, 0x82, 0x82, 0x7C]);
    map.insert('K', [0x82, 0x84, 0x88, 0xF0, 0x88, 0x84, 0x82]);
    map.insert('L', [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xFE]);
    map.insert('M', [0x82, 0xC6, 0xAA, 0x92, 0x82, 0x82, 0x82]);
    map.insert('N', [0x82, 0xC2, 0xA2, 0x92, 0x8A, 0x86, 0x82]);
    map.insert('O', [0x7C, 0x82, 0x82, 0x82, 0x82, 0x82, 0x7C]);
    map.insert('P', [0xFC, 0x82, 0x82, 0xFC, 0x80, 0x80, 0x80]);
    map.insert('Q', [0x7C, 0x82, 0x82, 0x82, 0x8A, 0x84, 0x7A]);
    map.insert('R', [0xFC, 0x82, 0x82, 0xFC, 0x88, 0x84, 0x82]);
    map.insert('S', [0x7C, 0x82, 0x80, 0x7C, 0x02, 0x82, 0x7C]);
    map.insert('T', [0xFE, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18]);
    map.insert('U', [0x82, 0x82, 0x82, 0x82, 0x82, 0x82, 0x7C]);
    map.insert('V', [0x82, 0x82, 0x82, 0x82, 0x44, 0x28, 0x10]);
    map.insert('W', [0x82, 0x82, 0x82, 0x92, 0xAA, 0xC6, 0x82]);
    map.insert('X', [0x82, 0x82, 0x44, 0x28, 0x44, 0x82, 0x82]);
    map.insert('Y', [0x82, 0x82, 0x44, 0x28, 0x18, 0x18, 0x18]);
    map.insert('Z', [0xFE, 0x04, 0x08, 0x10, 0x20, 0x40, 0xFE]);

    map.insert(' ', [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    map.insert('-', [0x00, 0x00, 0x00, 0x7E, 0x00, 0x00, 0x00]);
    map.insert('.', [0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18]);
    map.insert('!', [0x18, 0x18, 0x18, 0x18, 0x00, 0x00, 0x18]);
    map.insert('(', [0x0C, 0x10, 0x20, 0x20, 0x20, 0x10, 0x0C]);
    map.insert(')', [0x30, 0x08, 0x04, 0x04, 0x04, 0x08, 0x30]);
    map.insert('\'', [0x18, 0x18, 0x08, 0x00, 0x00, 0x00, 0x00]);
    map.insert('"', [0x66, 0x66, 0x24, 0x00, 0x00, 0x00, 0x00]);
    map.insert(':', [0x00, 0x18, 0x18, 0x00, 0x18, 0x18, 0x00]);
    map.insert('/', [0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80]);

    map
}
