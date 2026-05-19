use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

pub fn format_duration(seconds: f64) -> String {
    let total = seconds as u64;
    format!("{:02}:{:02}", total / 60, total % 60)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Run {
    pub mode: String,
    pub start_time: String,
    pub end_time: String,
    pub num_words: usize,
    pub completed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub braille_grade: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub morse_mode: Option<String>,
}

impl Run {
    pub fn duration_seconds(&self) -> f64 {
        let Ok(start) = DateTime::parse_from_rfc3339(&self.start_time) else {
            return 0.0;
        };
        let Ok(end) = DateTime::parse_from_rfc3339(&self.end_time) else {
            return 0.0;
        };
        (end - start).num_milliseconds().max(0) as f64 / 1000.0
    }

    pub fn formatted_duration(&self) -> String {
        format_duration(self.duration_seconds())
    }

    pub fn date_str(&self) -> String {
        DateTime::parse_from_rfc3339(&self.start_time)
            .map(|dt| dt.with_timezone(&Local).date_naive().to_string())
            .unwrap_or_else(|_| self.start_time.chars().take(10).collect())
    }
}

#[derive(Clone, Debug, Default)]
pub struct DailyProgress {
    pub morse_words: usize,
    pub braille_words: usize,
    pub semaphore_words: usize,
    pub a1z26_words: usize,
}

impl DailyProgress {
    pub fn total_words(&self) -> usize {
        self.morse_words + self.braille_words + self.semaphore_words + self.a1z26_words
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Progress {
    #[serde(default)]
    pub runs: Vec<Run>,
}

impl Progress {
    pub fn get_today(&self) -> DailyProgress {
        let today = Local::now().date_naive().to_string();
        self.by_mode_for(|r| r.date_str() == today)
    }

    pub fn get_alltime_by_mode(&self) -> DailyProgress {
        self.by_mode_for(|_| true)
    }

    pub fn get_alltime_total(&self) -> usize {
        self.runs.iter().map(|r| r.num_words).sum()
    }

    fn by_mode_for(&self, pred: impl Fn(&Run) -> bool) -> DailyProgress {
        let mut out = DailyProgress::default();
        for run in self.runs.iter().filter(|r| pred(r)) {
            match run.mode.as_str() {
                "morse" => out.morse_words += run.num_words,
                "braille" => out.braille_words += run.num_words,
                "semaphore" => out.semaphore_words += run.num_words,
                "a1z26" => out.a1z26_words += run.num_words,
                _ => {}
            }
        }
        out
    }

    pub fn count_today_runs(&self, mode: &str) -> usize {
        let today = Local::now().date_naive().to_string();
        self.runs
            .iter()
            .filter(|r| r.mode == mode && r.date_str() == today)
            .count()
    }

    pub fn get_last_completed_run(&self, mode: &str) -> Option<&Run> {
        self.runs
            .iter()
            .rev()
            .find(|r| r.mode == mode && r.completed)
    }

    pub fn get_first_completed_run_today(&self, mode: &str) -> Option<&Run> {
        let today = Local::now().date_naive().to_string();
        self.runs
            .iter()
            .find(|r| r.mode == mode && r.completed && r.date_str() == today)
    }

    pub fn add_run(&mut self, run: Run) {
        if run.num_words > 0 {
            self.runs.push(run);
        }
    }
}

pub fn load_progress(path: impl AsRef<Path>) -> Progress {
    let Ok(text) = fs::read_to_string(path) else {
        return Progress::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save_progress(progress: &Progress, path: impl AsRef<Path>) -> anyhow::Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(progress)?)?;
    Ok(())
}

pub fn now_utc_string() -> String {
    Utc::now().to_rfc3339()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_duration() {
        assert_eq!(format_duration(323.9), "05:23");
        assert_eq!(format_duration(3661.0), "61:01");
    }
}
