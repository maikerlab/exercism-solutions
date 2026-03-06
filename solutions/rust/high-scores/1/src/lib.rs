#[derive(Debug)]
pub struct HighScores {
    scores: Vec<u32>,
}

impl HighScores {
    pub fn new(scores: &[u32]) -> Self {
        Self {
            scores: scores.to_vec(),
        }
    }

    pub fn scores(&self) -> &[u32] {
        self.scores.as_slice()
    }

    pub fn latest(&self) -> Option<u32> {
        self.scores.last().cloned()
    }

    pub fn personal_best(&self) -> Option<u32> {
        match self.scores.is_empty() {
            true => None,
            false => {
                let mut sorted = self.scores.clone();
                sorted.sort();
                Some(sorted.last().cloned().unwrap())
            }
        }
    }

    pub fn personal_top_three(&self) -> Vec<u32> {
        let mut sorted = self.scores.clone();
        sorted.sort();
        let top3: Vec<u32> = sorted.iter().rev().take(3).copied().collect();
        top3
    }
}
