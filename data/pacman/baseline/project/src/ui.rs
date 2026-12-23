// src/ui.rs
use macroquad::prelude::*;

pub struct UI {
    pub font_loaded: bool,
}

impl UI {
    pub fn new() -> Self {
        UI {
            font_loaded: false,
        }
    }

    pub fn draw_hud(&self, score: u32, lives: u32, level: u32) {
        // Score
        draw_text("1UP", 60.0, 20.0, 24.0, Color::new(1.0, 1.0, 1.0, 1.0));
        draw_text(&format!("{:06}", score), 40.0, 45.0, 24.0, Color::new(1.0, 1.0, 1.0, 1.0));

        // High score
        draw_text("HIGH SCORE", 160.0, 20.0, 24.0, Color::new(1.0, 1.0, 1.0, 1.0));

        // Level
        draw_text(&format!("LEVEL {}", level), 400.0, 45.0, 20.0, Color::new(1.0, 1.0, 1.0, 1.0));

        // Lives (as pac-man icons)
        for i in 0..lives.min(5) {
            let x = 40.0 + i as f32 * 28.0;
            let y = 680.0;
            let radius = 10.0;

            // Simple pac-man icon
            let segments = 16;
            let mut points: Vec<Vec2> = Vec::new();
            points.push(vec2(x, y));

            let mouth_half = 0.35;
            let start_angle = mouth_half;
            let end_angle = 2.0 * 3.14159 - mouth_half;

            for j in 0..=segments {
                let t = j as f32 / segments as f32;
                let angle = start_angle + t * (end_angle - start_angle);
                points.push(vec2(
                    x + angle.cos() * radius,
                    y + angle.sin() * radius,
                ));
            }

            draw_triangle_fan(&points, &[Color::new(1.0, 1.0, 0.0, 1.0); 1]);
        }

        // Fruit display area (right side)
        draw_text("FRUITS", 440.0, 680.0, 16.0, Color::new(0.5, 0.5, 0.5, 1.0));
    }
}
