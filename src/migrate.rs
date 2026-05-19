use crate::progress::{Progress, Run, save_progress};
use serde_json::Value;
use std::{fs, path::Path};

pub fn is_old_format(path: impl AsRef<Path>) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    value.get("daily").is_some_and(Value::is_object)
}

pub fn migrate_progress(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    let Some(daily) = value.get("daily").and_then(Value::as_object) else {
        return false;
    };

    let mut dates = daily.keys().cloned().collect::<Vec<_>>();
    dates.sort();
    let mut progress = Progress::default();
    for day in dates {
        let Some(stats) = daily.get(&day).and_then(Value::as_object) else {
            continue;
        };
        for (mode, key) in [
            ("morse", "morse_words"),
            ("braille", "braille_words"),
            ("semaphore", "semaphore_words"),
            ("a1z26", "a1z26_words"),
        ] {
            let words = stats.get(key).and_then(Value::as_u64).unwrap_or(0) as usize;
            if words == 0 {
                continue;
            }
            progress.add_run(Run {
                mode: mode.into(),
                start_time: format!("{day}T00:00:00+00:00"),
                end_time: format!("{day}T00:00:00+00:00"),
                num_words: words,
                completed: true,
                seed: None,
                braille_grade: None,
                morse_mode: None,
            });
        }
    }

    let backup = path.with_extension("bak");
    if fs::write(&backup, text).is_err() {
        return false;
    }
    save_progress(&progress, path).is_ok()
}
