use crate::progress::Progress;
use chrono::{Datelike, Local};
use std::{
    io::Write,
    process::{Command, Stdio},
};

pub fn build_share_text(progress: &Progress) -> String {
    let today = Local::now().date_naive();
    let day_name = match today.weekday() {
        chrono::Weekday::Mon => "Monday",
        chrono::Weekday::Tue => "Tuesday",
        chrono::Weekday::Wed => "Wednesday",
        chrono::Weekday::Thu => "Thursday",
        chrono::Weekday::Fri => "Friday",
        chrono::Weekday::Sat => "Saturday",
        chrono::Weekday::Sun => "Sunday",
    };
    let mut lines = vec![
        format!("Daily BORSE: {} ({day_name})", today),
        String::new(),
    ];

    for (mode, emoji, label) in [
        ("braille", "🟡", "braille"),
        ("morse", "📢", "morse"),
        ("semaphore", "🚩", "semaphore"),
        ("a1z26", "🔢", "a1z26"),
    ] {
        let Some(run) = progress.get_first_completed_run_today(mode) else {
            continue;
        };
        let grade2_suffix = if run.braille_grade == Some(2) {
            " (grade 2)"
        } else {
            ""
        };
        let audio_suffix = if run.morse_mode.as_deref() == Some("audio") {
            " (audio only)"
        } else {
            ""
        };
        let _ = label;
        lines.push(format!(
            "> {emoji} {}/{} in {}{grade2_suffix}{audio_suffix}",
            run.num_words,
            run.num_words,
            run.formatted_duration()
        ));
    }

    let alltime = progress.get_alltime_by_mode();
    lines.extend([
        String::new(),
        format!(
            "All-time words: {} ({} + {} + {} + {})",
            progress.get_alltime_total(),
            alltime.braille_words,
            alltime.morse_words,
            alltime.semaphore_words,
            alltime.a1z26_words
        ),
        "Play: run [`uvx borse`](https://github.com/vEnhance/borse) in a terminal".into(),
    ]);
    lines.join("\n")
}

pub fn has_completed_runs_today(progress: &Progress) -> bool {
    progress
        .runs
        .iter()
        .any(|run| run.completed && run.date_str() == Local::now().date_naive().to_string())
}

pub fn copy_to_clipboard(text: &str) -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let mut child = Command::new("powershell")
            .args(["-NoProfile", "-Command", "Set-Clipboard"])
            .stdin(Stdio::piped())
            .spawn()?;
        child.stdin.as_mut().unwrap().write_all(text.as_bytes())?;
        let status = child.wait()?;
        anyhow::ensure!(status.success(), "Set-Clipboard failed");
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        pipe_to("pbcopy", &[], text)
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if pipe_to("wl-copy", &[], text).is_ok() {
            return Ok(());
        }
        pipe_to("xclip", &["-selection", "clipboard"], text)
    }
}

#[cfg(not(target_os = "windows"))]
fn pipe_to(cmd: &str, args: &[&str], text: &str) -> anyhow::Result<()> {
    let mut child = Command::new(cmd).args(args).stdin(Stdio::piped()).spawn()?;
    child.stdin.as_mut().unwrap().write_all(text.as_bytes())?;
    let status = child.wait()?;
    anyhow::ensure!(status.success(), "{cmd} failed");
    Ok(())
}
