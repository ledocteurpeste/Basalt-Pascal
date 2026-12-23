use std::fs;
use std::io::{Read, Write};

#[derive(Clone, Debug)]
pub struct HighScoreEntry {
    pub name: String,
    pub score: u32,
}

pub struct HighScoreTable {
    pub entries: Vec<HighScoreEntry>,
    filename: String,
}

impl HighScoreTable {
    pub fn new() -> Self {
        let filename = "pacman_scores.dat".to_string();
        let mut table = HighScoreTable {
            entries: Vec::new(),
            filename,
        };
        table.load();
        if table.entries.is_empty() {
            table.init_defaults();
        }
        table
    }

    fn init_defaults(&mut self) {
        let defaults = [
            ("LUCAS", 32000u32),
            ("MORRIS", 25600),
            ("DAVE", 22400),
            ("WENDY", 19200),
            ("JULIE", 16800),
            ("VERA", 14400),
            ("BILL", 12000),
            ("TOM", 9600),
            ("SUE", 7200),
            ("BOB", 4800),
        ];
        for (name, score) in defaults.iter() {
            self.entries.push(HighScoreEntry {
                name: name.to_string(),
                score: *score,
            });
        }
        self.save();
    }

    pub fn load(&mut self) {
        if let Ok(mut file) = fs::File::open(&self.filename) {
            let mut contents = String::new();
            if file.read_to_string(&mut contents).is_ok() {
                self.entries.clear();
                for line in contents.lines() {
                    let parts: Vec<&str> = line.split(',').collect();
                    if parts.len() == 2 {
                        if let Ok(score) = parts[1].parse::<u32>() {
                            self.entries.push(HighScoreEntry {
                                name: parts[0].to_string(),
                                score,
                            });
                        }
                    }
                }
                self.entries.sort_by(|a, b| b.score.cmp(&a.score));
            }
        }
    }

    pub fn save(&self) {
        let mut contents = String::new();
        for entry in &self.entries {
            contents.push_str(&format!("{},{}\n", entry.name, entry.score));
        }
        if let Ok(mut file) = fs::File::create(&self.filename) {
            let _ = file.write_all(contents.as_bytes());
        }
    }

    pub fn add_score(&mut self, name: &str, score: u32) -> bool {
        // Check if it qualifies
        let qualifies = if self.entries.len() < 10 {
            true
        } else {
            score > self.entries.last().unwrap().score
        };

        if qualifies {
            self.entries.push(HighScoreEntry {
                name: name.to_string(),
                score,
            });
            self.entries.sort_by(|a, b| b.score.cmp(&a.score));
            self.entries.truncate(10);
            self.save();
        }

        qualifies
    }

    pub fn is_high_score(&self, score: u32) -> bool {
        if score == 0 { return false; }
        if self.entries.len() < 10 { return true; }
        score > self.entries.last().unwrap().score
    }

    pub fn get_rank(&self, score: u32) -> Option<usize> {
        for (i, entry) in self.entries.iter().enumerate() {
            if score >= entry.score {
                return Some(i);
            }
        }
        None
    }
}
