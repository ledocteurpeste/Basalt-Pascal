use crate::constants::*;

pub struct Fruit {
    pub active: bool,
    pub x: f64,
    pub y: f64,
    pub timer: f64,
    pub fruit_type: u8,
    pub points: u32,
    pub show_timer: f64,
    pub showing: bool,
}

impl Fruit {
    pub fn new() -> Self {
        Fruit {
            active: false,
            x: 13.5,
            y: 17.0,
            timer: 0.0,
            fruit_type: 0,
            points: 100,
            show_timer: 0.0,
            showing: false,
        }
    }

    pub fn spawn(&mut self, level: u32) {
        let (ftype, points) = fruit_for_level(level);
        self.fruit_type = ftype;
        self.points = points;
        self.active = true;
        self.timer = 10.0; // 10 seconds
        self.x = 13.5;
        self.y = 17.0;
    }

    pub fn update(&mut self, dt: f64) {
        if self.active {
            self.timer -= dt;
            if self.timer <= 0.0 {
                self.active = false;
            }
        }
        if self.showing {
            self.show_timer -= dt;
            if self.show_timer <= 0.0 {
                self.showing = false;
            }
        }
    }

    pub fn show(&mut self) {
        self.showing = true;
        self.show_timer = 2.0;
    }
}
