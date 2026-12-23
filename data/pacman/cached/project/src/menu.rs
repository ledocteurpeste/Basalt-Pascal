use crate::constants::*;
use crate::renderer::Renderer;
use crate::highscore::HighScoreTable;

#[derive(PartialEq)]
pub enum MenuState {
    Title,
    CharacterSelect,
    StageSelect,
    Playing,
    GameOver,
    HighScoreEntry,
    HighScoreTable,
}

pub struct Menu {
    pub state: MenuState,
    pub selected_option: u32,
    pub blink_timer: f64,
    pub blink_on: bool,
    pub transition_timer: f64,
    pub score_entry_pos: u32,
    pub score_entry_chars: Vec<char>,
    pub score_entry_name: String,
    pub selected_stage: u32,
    pub start_flash_timer: f64,
}

impl Menu {
    pub fn new() -> Self {
        Menu {
            state: MenuState::Title,
            selected_option: 0,
            blink_timer: 0.0,
            blink_on: true,
            transition_timer: 0.0,
            score_entry_pos: 0,
            score_entry_chars: vec![' '; 8],
            score_entry_name: String::new(),
            selected_stage: 1,
            start_flash_timer: 0.0,
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.blink_timer += dt;
        if self.blink_timer >= 0.5 {
            self.blink_timer = 0.0;
            self.blink_on = !self.blink_on;
        }

        self.start_flash_timer += dt;
        if self.transition_timer > 0.0 {
            self.transition_timer -= dt;
        }
    }

    pub fn render(&self, renderer: &mut Renderer, high_scores: &HighScoreTable) {
        match self.state {
            MenuState::Title => self.render_title(renderer),
            MenuState::CharacterSelect => self.render_character_select(renderer),
            MenuState::StageSelect => self.render_stage_select(renderer),
            MenuState::GameOver => self.render_game_over(renderer),
            MenuState::HighScoreEntry => self.render_score_entry(renderer),
            MenuState::HighScoreTable => self.render_high_score_table(renderer, high_scores),
            _ => {}
        }
    }

    fn render_title(&self, renderer: &mut Renderer) {
        renderer.clear();

        // PAC-MAN logo
        renderer.draw_text_centered("PAC-MAN", 5, colors::PACMAN_YELLOW);

        // Draw Pac-Man character
        renderer.draw_pacman(12.0, 9.0, colors::PACMAN_YELLOW, 1, Direction::Right);

        // Menu options
        let options = ["1 PLAYER GAME", "2 PLAYER GAME", "CHARACTER SELECT", "STAGE SELECT"];
        for (i, opt) in options.iter().enumerate() {
            let y = 14 + i as u32 * 2;
            if i == self.selected_option as usize {
                if self.blink_on {
                    renderer.draw_text_centered(&format!("-> {} <-", opt), y, colors::PACMAN_YELLOW);
                } else {
                    renderer.draw_text_centered(opt, y, colors::TEXT_COLOR);
                }
            } else {
                renderer.draw_text_centered(opt, y, colors::TEXT_COLOR);
            }
        }

        // High scores
        renderer.draw_text_centered("HIGH SCORES", 24, colors::TEXT_COLOR);
        if let Some(top) = high_scores.entries.first() {
            renderer.draw_text_centered(
                &format!("{}. {}  {:>6}", top.name, top.score),
                26,
                colors::TEXT_COLOR,
            );
        }

        // Copyright
        renderer.draw_text_centered("(C) 1980 NAMCO LTD.", 29, colors::TEXT_COLOR);
    }

    fn render_character_select(&self, renderer: &mut Renderer) {
        renderer.clear();
        renderer.draw_text_centered("CHARACTER SELECT", 3, colors::TEXT_COLOR);

        let ghosts = [
            ("SHADOW", colors::RED),
            ("SPEEDY", colors::PINK),
            ("BASHFUL", colors::CYAN),
            ("POKEY", colors::ORANGE),
        ];

        for (i, (name, color)) in ghosts.iter().enumerate() {
            let y = 8 + i as u32 * 4;
            renderer.draw_ghost(4.0, y as f64, *color, false, 0, 0.0);
            renderer.draw_text_centered_at(name, 8.0, y as f64 + 0.5, *color);

            if i == self.selected_option as usize {
                renderer.draw_text_centered_at("SELECTED", 16.0, y as f64 + 0.5, colors::PACMAN_YELLOW);
            }
        }

        renderer.draw_text_centered("PRESS ENTER TO CONFIRM", 27, colors::TEXT_COLOR);
    }

    fn render_stage_select(&self, renderer: &mut Renderer) {
        renderer.clear();
        renderer.draw_text_centered("STAGE SELECT", 3, colors::TEXT_COLOR);

        for row in 0..8 {
            for col in 0..4 {
                let stage = row * 4 + col + 1;
                let x = 4 + col as u32 * 6;
                let y = 6 + row as u32 * 2;

                let text = format!("{:>3}", stage);
                if stage == self.selected_stage {
                    renderer.draw_text_centered_at(&text, x as f64 + 1.0, y as f64, colors::PACMAN_YELLOW);
                } else {
                    renderer.draw_text_centered_at(&text, x as f64 + 1.0, y as f64, colors::TEXT_COLOR);
                }
            }
        }

        renderer.draw_text_centered("PRESS ENTER TO START", 25, colors::TEXT_COLOR);
    }

    fn render_game_over(&self, renderer: &mut Renderer) {
        renderer.clear();
        renderer.draw_text_centered("GAME  OVER", 12, colors::GAME_OVER_TEXT);

        if self.blink_on {
            renderer.draw_text_centered("PRESS ANY KEY", 18, colors::TEXT_COLOR);
        }
    }

    fn render_score_entry(&self, renderer: &mut Renderer) {
        renderer.clear();
        renderer.draw_text_centered("HIGH SCORE!", 5, colors::PACMAN_YELLOW);
        renderer.draw_text_centered("ENTER YOUR NAME", 8, colors::TEXT_COLOR);

        // Draw name entry
        let mut name_display = String::new();
        for i in 0..8 {
            if i < self.score_entry_chars.len() {
                name_display.push(self.score_entry_chars[i]);
            }
        }

        let cursor = if self.blink_on { "_" } else { " " };
        renderer.draw_text_centered(
            &format!("{}{}", name_display, cursor),
            14,
            colors::PACMAN_YELLOW,
        );

        // Character palette
        let chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.- ";
        renderer.draw_text_centered(chars, 18, colors::TEXT_COLOR);

        renderer.draw_text_centered("UP/DOWN: SELECT  LEFT/RIGHT: MOVE", 22, colors::TEXT_COLOR);
        renderer.draw_text_centered("ENTER: CONFIRM", 24, colors::TEXT_COLOR);
    }

    fn render_high_score_table(&self, renderer: &mut Renderer, high_scores: &HighScoreTable) {
        renderer.clear();
        renderer.draw_text_centered("HIGH SCORES", 2, colors::PACMAN_YELLOW);

        renderer.draw_text_centered("RANK  NAME      SCORE", 5, colors::TEXT_COLOR);
        renderer.draw_text_centered("----  --------  ------", 6, colors::TEXT_COLOR);

        for (i, entry) in high_scores.entries.iter().enumerate() {
            let y = 8 + i as u32 * 2;
            renderer.draw_text_centered(
                &format!("{:>4}  {:<8}  {:>6}", i + 1, entry.name, entry.score),
                y,
                colors::TEXT_COLOR,
            );
        }

        if self.blink_on {
            renderer.draw_text_centered("PRESS ANY KEY", 28, colors::TEXT_COLOR);
        }
    }
}
