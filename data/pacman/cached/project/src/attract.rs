use crate::constants::*;
use crate::renderer::Renderer;

pub struct AttractScreen {
    pub timer: f64,
    pub phase: u32,
    pub ghost_show_pos: Vec<(f64, f64)>,
    pub ghost_show_names: Vec<&'static str>,
    pub current_ghost: u32,
    pub ghost_anim_timer: f64,
    pub pacman_anim_timer: f64,
    pub pacman_mouth: u32,
    pub demo_mode: bool,
    pub demo_pacman_x: f64,
    pub demo_pacman_y: f64,
    pub demo_direction: Direction,
    pub demo_timer: f64,
}

impl AttractScreen {
    pub fn new() -> Self {
        AttractScreen {
            timer: 0.0,
            phase: 0,
            ghost_show_pos: vec![
                (4.0, 14.0),
                (10.0, 14.0),
                (16.0, 14.0),
                (22.0, 14.0),
            ],
            ghost_show_names: vec!["SHADOW\n\"Blinky\"", "SPEEDY\n\"Pinky\"", "BASHFUL\n\"Inky\"", "POKEY\n\"Clyde\""],
            current_ghost: 0,
            ghost_anim_timer: 0.0,
            pacman_anim_timer: 0.0,
            pacman_mouth: 0,
            demo_mode: false,
            demo_pacman_x: 13.5,
            demo_pacman_y: 23.0,
            demo_direction: Direction::Left,
            demo_timer: 0.0,
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.timer += dt;
        self.ghost_anim_timer += dt;
        self.pacman_anim_timer += dt;

        if self.pacman_anim_timer >= 0.15 {
            self.pacman_anim_timer = 0.0;
            self.pacman_mouth = (self.pacman_mouth + 1) % 4;
        }

        // Phase 0: Character introduction (cycles through ghosts)
        if self.ghost_anim_timer >= 3.0 {
            self.ghost_anim_timer = 0.0;
            self.current_ghost = (self.current_ghost + 1) % 4;
        }

        // Phase transitions
        if self.timer > 20.0 {
            self.phase = 1; // Show "PAC-MAN" title
        }
        if self.timer > 25.0 {
            self.phase = 2; // Show "GAME OVER" demo
        }
        if self.timer > 35.0 {
            self.phase = 0;
            self.timer = 0.0;
        }
    }

    pub fn render(&self, renderer: &mut Renderer) {
        renderer.clear();

        match self.phase {
            0 => self.render_character_intro(renderer),
            1 => self.render_title(renderer),
            2 => self.render_game_over(renderer),
            _ => {}
        }

        // "INSERT COIN" blinking
        if (self.timer * 2.0) as u32 % 2 == 0 {
            renderer.draw_text_centered("INSERT COIN", 28, colors::TEXT_COLOR);
        }

        // "PUSH START BUTTON" at bottom
        renderer.draw_text_centered("PUSH START BUTTON", 29, colors::TEXT_COLOR);
    }

    fn render_character_intro(&self, renderer: &mut Renderer) {
        // Draw "CHARACTER INTRODUCTION" header
        renderer.draw_text_centered("CHARACTER", 2, colors::TEXT_COLOR);
        renderer.draw_text_centered("INTRODUCTION", 3, colors::TEXT_COLOR);

        // Draw all four ghosts
        let ghost_colors = [
            colors::RED,
            colors::PINK,
            colors::CYAN,
            colors::ORANGE,
        ];

        for i in 0..4 {
            let x = 3 + (i as f64 * 6.0);
            let y = 10.0;

            // Draw ghost
            renderer.draw_ghost(x, y, ghost_colors[i], false, 0, 0.0);

            // Draw name below
            let names = ["SHADOW", "SPEEDY", "BASHFUL", "POKEY"];
            let nicknames = ["\"Blinky\"", "\"Pinky\"", "\"Inky\"", "\"Pokey\""];

            renderer.draw_text_centered_at(names[i], x + 1.0, 13.0, colors::TEXT_COLOR);
            renderer.draw_text_centered_at(nicknames[i], x + 1.0, 14.0, colors::TEXT_COLOR);

            // Highlight current ghost
            if i == self.current_ghost as usize {
                renderer.draw_text_centered_at("<<", x + 1.0, 15.0, colors::PACMAN_YELLOW);
            }
        }

        // Draw Pac-Man
        let pm_x = 13.0;
        let pm_y = 18.0;
        renderer.draw_pacman(pm_x, pm_y, colors::PACMAN_YELLOW, self.pacman_mouth, Direction::Right);
        renderer.draw_text_centered_at("PAC-MAN", pm_x + 1.0, 20.0, colors::PACMAN_YELLOW);

        // Draw "THEME SONG" text
        renderer.draw_text_centered("THEME SONG", 23, colors::TEXT_COLOR);

        // Draw score table preview
        renderer.draw_text_centered("HIGH SCORES", 25, colors::TEXT_COLOR);
    }

    fn render_title(&self, renderer: &mut Renderer) {
        // Big PAC-MAN title
        renderer.draw_text_centered("PAC-MAN", 8, colors::PACMAN_YELLOW);

        // Draw large Pac-Man
        renderer.draw_pacman(12.0, 12.0, colors::PACMAN_YELLOW, self.pacman_mouth, Direction::Right);

        // Draw ghosts chasing
        let ghost_colors = [colors::RED, colors::PINK, colors::CYAN, colors::ORANGE];
        for i in 0..4 {
            let x = 6.0 + (i as f64 * 4.0);
            renderer.draw_ghost(x, 16.0, ghost_colors[i], false, 0, 0.0);
        }

        renderer.draw_text_centered("A NAMCO PRODUCTION", 22, colors::TEXT_COLOR);
        renderer.draw_text_centered("(C) 1980 NAMCO LTD.", 24, colors::TEXT_COLOR);
    }

    fn render_game_over(&self, renderer: &mut Renderer) {
        renderer.draw_text_centered("GAME OVER", 10, colors::GAME_OVER_TEXT);

        // Draw death animation
        let frame = ((self.timer * 4.0) as u32) % 12;
        renderer.draw_pacman_death(13.0, 14.0, frame);

        renderer.draw_text_centered("HOW HIGH CAN YOU SCORE?", 20, colors::TEXT_COLOR);
    }
}
