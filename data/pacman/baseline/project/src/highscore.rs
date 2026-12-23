// src/highscore.rs

#[derive(Clone)]
pub struct HighScoreEntry {
    pub name: String,
    pub score: u32,
    pub rank: u32,
}

pub struct HighScoreTable {
    entries: Vec<HighScoreEntry>,
    max_entries: usize,
}

impl HighScoreTable {
    pub fn new() -> Self {
        let mut table = HighScoreTable {
            entries: Vec::new(),
            max_entries: 5,
        };

        // Default entries
        let defaults = vec![
            ("LUC", 32768),
            ("DAVE", 25664),
            ("ED", 17236),
            ("ZEKE", 12345),
            ("ANDY", 10000),
        ];

        for (i, (name, score)) in defaults.iter().enumerate() {
            table.entries.push(HighScoreEntry {
                name: name.to_string(),
                score: *score,
                rank: (i + 1) as u32,
            });
        }

        table
    }

    pub fn is_high_score(&self, score: u32) -> bool {
        if self.entries.len() < self.max_entries {
            return true;
        }
        score > self.entries.last().unwrap().score
    }

    pub fn add_entry(&mut self, name: String, score: u32) {
        self.entries.push(HighScoreEntry {
            name,
            score,
            rank: 0,
        });

        // Sort by score descending
        self.entries.sort_by(|a, b| b.score.cmp(&a.score));

        // Trim to max
        self.entries.truncate(self.max_entries);

        // Re-rank
        for (i, entry) in self.entries.iter_mut().enumerate() {
            entry.rank = (i + 1) as u32;
        }
    }

    pub fn get_scores(&self) -> &Vec<HighScoreEntry> {
        &self.entries
    }
}
