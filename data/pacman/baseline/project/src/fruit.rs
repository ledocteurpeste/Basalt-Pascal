// src/fruit.rs
use macroquad::prelude::*;
use crate::maze::Maze;

#[derive(PartialEq, Clone, Copy)]
pub enum FruitType {
    Cherry,
    Strawberry,
    Peach,
    Apple,
    Grapes,
    Galaxian,
    Bell,
    Key,
}

impl FruitType {
    pub fn for_level(level: u32) -> FruitType {
        match level {
            1 => FruitType::Cherry,
            2 => FruitType::Strawberry,
            3..=4 => FruitType::Peach,
            5..=6 => FruitType::Apple,
            7..=8 => FruitType::Grapes,
            9..=10 => FruitType::Galaxian,
            11..=14 => FruitType::Bell,
            _ => FruitType::Key,
        }
    }

    pub fn points(&self) -> u32 {
        match self {
            FruitType::Cherry => 100,
            FruitType::Strawberry => 300,
            FruitType::Peach => 500,
            FruitType::Apple => 700,
            FruitType::Grapes => 1000,
            FruitType::Galaxian => 2000,
            FruitType::Bell => 3000,
            FruitType::Key => 5000,
        }
    }

    pub fn color(&self) -> Color {
        match self {
            FruitType::Cherry => Color::new(1.0, 0.0, 0.0, 1.0),
            FruitType::Strawberry => Color::new(1.0, 0.2, 0.2, 1.0),
            FruitType::Peach => Color::new(1.0, 0.6, 0.4, 1.0),
            FruitType::Apple => Color::new(0.0, 1.0, 0.0, 1.0),
            FruitType::Grapes => Color::new(0.6, 0.0, 1.0, 1.0),
            FruitType::Galaxian => Color::new(0.0, 0.5, 1.0, 1.0),
            FruitType::Bell => Color::new(1.0, 1.0, 0.0, 1.0),
            FruitType::Key => Color::new(0.0, 1.0, 1.0, 1.0),
        }
    }
}

pub struct FruitManager {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub timer: f32,
    pub fruit_type: FruitType,
    pub show_timer: f32,
}

impl FruitManager {
    pub fn new() -> Self {
        FruitManager {
            active: false,
            x: 0.0,
            y: 0.0,
            timer: 0.0,
            fruit_type: FruitType::Cherry,
            show_timer: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.active = false;
        self.timer = 0.0;
        self.show_timer = 0.0;
    }

    pub fn spawn(&mut self) {
        let tile_size = 24.0;
        // Fruit appears below the ghost house
        self.x = 14.0 * tile_size + tile_size * 0.5;
        self.y = 20.0 * tile_size + tile_size * 0.5;
        self.active = true;
        self.timer = 10.0; // 10 seconds to grab it
        self.show_timer = 0.0;
    }

    pub fn update(&mut self, dt: f32, _maze: &Maze, level: u32) {
        if !self.active {
            return;
        }

        self.timer -= dt;
        self.show_timer += dt;

        if self.timer <= 0.0 {
            self.active = false;
        }
    }

    pub fn points(&self) -> u32 {
        self.fruit_type.points()
    }

    pub fn draw(&self, offset_x: f32, offset_y: f32) {
        if !self.active {
            return;
        }

        let x = offset_x + self.x;
        let y = offset_y + self.y;

        // Flash when about to disappear
        if self.timer < 2.0 && (self.show_timer * 4.0) as u32 % 2 == 0 {
            return;
        }

        let color = self.fruit_type.color();

        // Draw fruit as a simple shape
        match self.fruit_type {
            FruitType::Cherry => {
                draw_circle(x - 5.0, y + 3.0, 6.0, Color::new(1.0, 0.0, 0.0, 1.0));
                draw_circle(x + 5.0, y + 3.0, 6.0, Color::new(1.0, 0.0, 0.0, 1.0));
                draw_line(x - 5.0, y - 3.0, x, y - 8.0, 2.0, Color::new(0.0, 0.8, 0.0, 1.0));
                draw_line(x + 5.0, y - 3.0, x, y - 8.0, 2.0, Color::new(0.0, 0.8, 0.0, 1.0));
            }
            FruitType::Strawberry => {
                draw_triangle(
                    vec2(x, y - 8.0),
                    vec2(x - 7.0, y + 6.0),
                    vec2(x + 7.0, y + 6.0),
                    Color::new(1.0, 0.0, 0.0, 1.0),
                );
                draw_rectangle(x - 1.0, y - 10.0, 2.0, 4.0, Color::new(0.0, 0.8, 0.0, 1.0));
            }
            _ => {
                // Generic fruit circle
                draw_circle(x, y, 8.0, color);
            }
        }
    }
}
