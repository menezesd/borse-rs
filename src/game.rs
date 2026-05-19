use crate::{
    a1z26,
    audio::MorsePlayer,
    braille,
    config::{Config, save_config},
    morse,
    progress::{Progress, Run, format_duration, now_utc_string, save_progress},
    python_rng::PythonRng,
    semaphore, share, words,
};
use anyhow::Context;
use chrono::Local;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute, queue,
    style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{
    io::{self, Stdout, Write},
    path::Path,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Braille,
    Morse,
    Semaphore,
    A1z26,
}

impl Mode {
    fn all() -> [Self; 4] {
        [Self::Braille, Self::Morse, Self::Semaphore, Self::A1z26]
    }

    fn value(self) -> &'static str {
        match self {
            Self::Braille => "braille",
            Self::Morse => "morse",
            Self::Semaphore => "semaphore",
            Self::A1z26 => "a1z26",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Braille => "Braille",
            Self::Morse => "Morse code",
            Self::Semaphore => "Semaphore",
            Self::A1z26 => "A1Z26",
        }
    }
}

enum MenuChoice {
    Mode(Mode),
    Settings,
    Share,
    Quit,
}

pub fn run(mut config: Config, mut progress: Progress) -> anyhow::Result<()> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide)?;
    let result = run_inner(&mut stdout, &mut config, &mut progress);
    execute!(stdout, Show, LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    result
}

fn run_inner(
    stdout: &mut Stdout,
    config: &mut Config,
    progress: &mut Progress,
) -> anyhow::Result<()> {
    loop {
        match show_menu(stdout, config, progress)? {
            MenuChoice::Mode(mode) => play_mode(stdout, mode, config, progress)?,
            MenuChoice::Settings => show_settings(stdout, config)?,
            MenuChoice::Share => show_share(stdout, progress)?,
            MenuChoice::Quit => break,
        }
    }
    Ok(())
}

fn draw_title(stdout: &mut Stdout, title: &str) -> anyhow::Result<u16> {
    queue!(
        stdout,
        Clear(ClearType::All),
        MoveTo(2, 1),
        SetForegroundColor(Color::Yellow),
        SetAttribute(Attribute::Bold),
        Print(title),
        ResetColor,
        SetAttribute(Attribute::Reset)
    )?;
    Ok(3)
}

fn show_menu(
    stdout: &mut Stdout,
    _config: &Config,
    progress: &Progress,
) -> anyhow::Result<MenuChoice> {
    let mut selected = 0usize;
    let items = [
        "[B] Braille",
        "[M] Morse code",
        "[S] Semaphore",
        "[A] A1Z26",
        "[O] Options",
        "[D] Daily share",
        "[Q] Quit",
    ];

    loop {
        let mut row = draw_title(stdout, "BORSE - Braille mORse SEmaphore, by vEnhance")?;
        queue!(
            stdout,
            MoveTo(2, row),
            Print(format!("Version {}", env!("CARGO_PKG_VERSION")))
        )?;
        row += 2;

        let today = progress.get_today();
        let alltime = progress.get_alltime_by_mode();
        queue!(stdout, SetForegroundColor(Color::Cyan))?;
        queue!(
            stdout,
            MoveTo(2, row),
            Print("                  Braille  Morse  Semph  A1Z26")
        )?;
        row += 1;
        queue!(
            stdout,
            MoveTo(2, row),
            Print(format!(
                "{:<9} {:>5} | {:>7} {:>5} {:>5} {:>5}",
                "Today:",
                today.total_words(),
                today.braille_words,
                today.morse_words,
                today.semaphore_words,
                today.a1z26_words
            ))
        )?;
        row += 1;
        queue!(
            stdout,
            MoveTo(2, row),
            Print(format!(
                "{:<9} {:>5} | {:>7} {:>5} {:>5} {:>5}",
                "All-time:",
                alltime.total_words(),
                alltime.braille_words,
                alltime.morse_words,
                alltime.semaphore_words,
                alltime.a1z26_words
            )),
            ResetColor
        )?;
        row += 2;

        queue!(stdout, MoveTo(2, row), Print("Select a mode to practice:"))?;
        row += 2;
        let last_run_col = 24;
        for (i, item) in items.iter().enumerate() {
            queue!(stdout, MoveTo(4, row + i as u16))?;
            if i == selected {
                queue!(stdout, SetAttribute(Attribute::Reverse))?;
            }
            queue!(
                stdout,
                Print(format!("  {item}  ")),
                SetAttribute(Attribute::Reset)
            )?;

            if i < Mode::all().len() {
                let mode = Mode::all()[i];
                if let Some(run) = progress.get_last_completed_run(mode.value()) {
                    let today = Local::now().date_naive();
                    let run_date = chrono::NaiveDate::parse_from_str(&run.date_str(), "%Y-%m-%d")
                        .unwrap_or(today);
                    let age = if run_date == today {
                        "(today)".to_string()
                    } else {
                        format!("({} days ago)", (today - run_date).num_days())
                    };
                    queue!(
                        stdout,
                        MoveTo(last_run_col, row + i as u16),
                        SetForegroundColor(if run_date == today {
                            Color::Green
                        } else {
                            Color::DarkGrey
                        }),
                        Print(format!("Last run: {} {}", run.formatted_duration(), age)),
                        ResetColor
                    )?;
                }
            }
        }

        let today_str = Local::now().date_naive().to_string();
        let today_secs: f64 = progress
            .runs
            .iter()
            .filter(|r| r.completed && r.date_str() == today_str)
            .map(Run::duration_seconds)
            .sum();
        queue!(
            stdout,
            MoveTo(4, row + items.len() as u16 + 1),
            SetForegroundColor(if today_secs > 0.0 {
                Color::Green
            } else {
                Color::DarkGrey
            }),
            Print(format!("Total time today: {}", format_duration(today_secs))),
            ResetColor
        )?;
        stdout.flush()?;

        match read_key()? {
            KeyCode::Up => selected = selected.checked_sub(1).unwrap_or(items.len() - 1),
            KeyCode::Down => selected = (selected + 1) % items.len(),
            KeyCode::Enter => {
                return Ok(match selected {
                    0 => MenuChoice::Mode(Mode::Braille),
                    1 => MenuChoice::Mode(Mode::Morse),
                    2 => MenuChoice::Mode(Mode::Semaphore),
                    3 => MenuChoice::Mode(Mode::A1z26),
                    4 => MenuChoice::Settings,
                    5 => MenuChoice::Share,
                    _ => MenuChoice::Quit,
                });
            }
            KeyCode::Char('b') | KeyCode::Char('B') => return Ok(MenuChoice::Mode(Mode::Braille)),
            KeyCode::Char('m') | KeyCode::Char('M') => return Ok(MenuChoice::Mode(Mode::Morse)),
            KeyCode::Char('s') | KeyCode::Char('S') => {
                return Ok(MenuChoice::Mode(Mode::Semaphore));
            }
            KeyCode::Char('a') | KeyCode::Char('A') => return Ok(MenuChoice::Mode(Mode::A1z26)),
            KeyCode::Char('o') | KeyCode::Char('O') => return Ok(MenuChoice::Settings),
            KeyCode::Char('d') | KeyCode::Char('D') => return Ok(MenuChoice::Share),
            KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => return Ok(MenuChoice::Quit),
            _ => {}
        }
    }
}

fn play_mode(
    stdout: &mut Stdout,
    mode: Mode,
    config: &Config,
    progress: &mut Progress,
) -> anyhow::Result<()> {
    let run_index = progress.count_today_runs(mode.value());
    let today = Local::now().date_naive().to_string();
    let seed = if mode == Mode::Braille {
        format!("{today}-braille-grade{}-v{run_index}", config.braille_grade)
    } else {
        format!("{today}-{}-v{run_index}", mode.value())
    };
    let mut rng = PythonRng::seeded(&seed);
    let start_time = now_utc_string();
    let start = Instant::now();
    let mut completed_words = Vec::new();
    let mut morse_player = MorsePlayer::default();

    for word_index in 0..config.words_per_game {
        let extra = if mode == Mode::Braille && config.braille_grade == 2 {
            braille::grade2_glyphs()
        } else {
            Vec::new()
        };
        let word = words::random_word_or_letter(config.single_letter_probability, &extra, &mut rng);
        let play_audio =
            mode == Mode::Morse && matches!(config.morse_display_mode.as_str(), "audio" | "both");
        let show_visual =
            mode != Mode::Morse || matches!(config.morse_display_mode.as_str(), "visual" | "both");
        if play_audio {
            morse_player.play(&word, config.morse_volume);
        }
        let mut input = String::new();

        loop {
            draw_game(
                stdout,
                mode,
                config,
                &word,
                show_visual,
                play_audio,
                word_index,
                config.words_per_game,
                start.elapsed().as_secs_f64(),
                &input,
                &completed_words,
            )?;

            if event::poll(Duration::from_millis(100))? {
                let Event::Key(key) = event::read()? else {
                    continue;
                };
                match key.code {
                    KeyCode::Esc if confirm_abort(stdout)? => {
                        morse_player.stop();
                        record_run(
                            mode,
                            config,
                            progress,
                            start_time,
                            completed_words.len(),
                            false,
                            seed,
                        )?;
                        return Ok(());
                    }
                    KeyCode::Tab if play_audio => morse_player.replay(),
                    KeyCode::Backspace => {
                        input.pop();
                    }
                    KeyCode::Char(c)
                        if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
                    {
                        input.push(c);
                        if input.eq_ignore_ascii_case(&word) {
                            completed_words.push(word.clone());
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    morse_player.stop();
    let duration = start.elapsed().as_secs_f64();
    record_run(
        mode,
        config,
        progress,
        start_time,
        completed_words.len(),
        true,
        seed,
    )?;
    show_completion(
        stdout,
        mode.name(),
        completed_words.len(),
        &completed_words,
        duration,
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn draw_game(
    stdout: &mut Stdout,
    mode: Mode,
    config: &Config,
    word: &str,
    show_visual: bool,
    play_audio: bool,
    word_index: usize,
    total_words: usize,
    elapsed: f64,
    input: &str,
    completed_words: &[String],
) -> anyhow::Result<()> {
    let mut row = draw_title(
        stdout,
        &format!(
            "BORSE - {} - Word {}/{}",
            mode.name(),
            word_index + 1,
            total_words
        ),
    )?;
    queue!(
        stdout,
        MoveTo(2, row),
        Print(format!("Time: {}", format_duration(elapsed)))
    )?;
    row += 2;

    if show_visual {
        for line in display_lines(mode, word, config) {
            queue!(stdout, MoveTo(4, row), Print(line))?;
            row += 1;
        }
        row += 1;
    } else {
        queue!(
            stdout,
            MoveTo(4, row),
            Print("[audio only - press Tab to replay]")
        )?;
        row += 3;
    }

    queue!(stdout, MoveTo(2, row), Print("Type the word: "))?;
    let input_col = 17;
    queue!(stdout, MoveTo(input_col, row))?;
    for (i, c) in input.chars().enumerate() {
        if word
            .chars()
            .nth(i)
            .is_some_and(|w| w.eq_ignore_ascii_case(&c))
        {
            queue!(stdout, SetForegroundColor(Color::Green))?;
        }
        queue!(stdout, Print(c.to_ascii_uppercase()), ResetColor)?;
    }
    row += 2;

    let instruction = if play_audio {
        "Tab: replay audio  |  Esc: abort run"
    } else {
        "Press Esc to abort run"
    };
    queue!(stdout, MoveTo(2, row), Print(instruction))?;
    row += 2;

    if !completed_words.is_empty() {
        queue!(
            stdout,
            MoveTo(2, row),
            SetForegroundColor(Color::Green),
            Print("Completed: ")
        )?;
        let words = completed_words
            .iter()
            .map(|w| w.to_ascii_uppercase())
            .collect::<Vec<_>>()
            .join(", ");
        queue!(stdout, Print(words), ResetColor)?;
    }
    queue!(
        stdout,
        MoveTo(
            input_col + input.len() as u16,
            row.saturating_sub(if completed_words.is_empty() { 2 } else { 0 })
        )
    )?;
    stdout.flush()?;
    Ok(())
}

fn display_lines(mode: Mode, word: &str, config: &Config) -> Vec<String> {
    match mode {
        Mode::Braille => braille::get_display_lines(word, config.braille_grade),
        Mode::Morse => morse::get_display_lines(word),
        Mode::Semaphore => semaphore::get_display_lines(word, config.semaphore_compact),
        Mode::A1z26 => a1z26::get_display_lines(word),
    }
}

fn show_settings(stdout: &mut Stdout, config: &mut Config) -> anyhow::Result<()> {
    let mut selected = 0usize;
    let settings = [
        "words_per_game",
        "single_letter_probability",
        "morse_volume",
        "morse_display_mode",
        "braille_grade",
        "semaphore_compact",
    ];
    let mut editing: Option<usize> = None;
    let mut edit_buffer = String::new();

    loop {
        let mut row = draw_title(stdout, "BORSE - Options")?;
        queue!(stdout, MoveTo(2, row), Print("Edit game options:"))?;
        row += 2;

        for (i, setting) in settings.iter().enumerate() {
            queue!(stdout, MoveTo(4, row + i as u16))?;
            if editing == Some(i) {
                queue!(
                    stdout,
                    Print(format!("  {setting}: ")),
                    SetAttribute(Attribute::Underlined),
                    Print(format!("{edit_buffer}_")),
                    SetAttribute(Attribute::Reset)
                )?;
            } else {
                if i == selected {
                    queue!(stdout, SetAttribute(Attribute::Reverse))?;
                }
                queue!(
                    stdout,
                    Print(format!("  {setting}: {}  ", setting_value(config, setting))),
                    SetAttribute(Attribute::Reset)
                )?;
            }
        }
        row += settings.len() as u16 + 2;

        let hint = if editing.is_some() {
            "Enter: save, Esc: cancel"
        } else if selected >= 3 {
            "Enter/Space: cycle value, Esc: back to menu"
        } else {
            "Enter: edit, Esc: back to menu"
        };
        queue!(stdout, MoveTo(2, row), Print(hint))?;
        stdout.flush()?;

        let key = read_key()?;
        if let Some(editing_idx) = editing {
            match key {
                KeyCode::Esc => {
                    editing = None;
                    edit_buffer.clear();
                }
                KeyCode::Enter => {
                    save_setting(config, settings[editing_idx], &edit_buffer)?;
                    editing = None;
                    edit_buffer.clear();
                }
                KeyCode::Backspace => {
                    edit_buffer.pop();
                }
                KeyCode::Char(c) => edit_buffer.push(c),
                _ => {}
            }
        } else {
            match key {
                KeyCode::Esc => return Ok(()),
                KeyCode::Up => selected = selected.checked_sub(1).unwrap_or(settings.len() - 1),
                KeyCode::Down => selected = (selected + 1) % settings.len(),
                KeyCode::Enter | KeyCode::Char(' ') if selected >= 3 => {
                    cycle_setting(config, settings[selected])?;
                }
                KeyCode::Enter => {
                    editing = Some(selected);
                    edit_buffer = match settings[selected] {
                        "single_letter_probability" => {
                            format!("{}", (config.single_letter_probability * 100.0) as u32)
                        }
                        "morse_volume" => format!("{}", (config.morse_volume * 100.0) as u32),
                        "words_per_game" => config.words_per_game.to_string(),
                        _ => String::new(),
                    };
                }
                _ => {}
            }
        }
    }
}

fn setting_value(config: &Config, setting: &str) -> String {
    match setting {
        "words_per_game" => config.words_per_game.to_string(),
        "single_letter_probability" => format!("{:.0}%", config.single_letter_probability * 100.0),
        "morse_volume" => format!("{:.0}%", config.morse_volume * 100.0),
        "morse_display_mode" => config.morse_display_mode.clone(),
        "braille_grade" => config.braille_grade.to_string(),
        "semaphore_compact" => config.semaphore_compact.to_string(),
        _ => String::new(),
    }
}

fn save_setting(config: &mut Config, setting: &str, value: &str) -> anyhow::Result<()> {
    match setting {
        "words_per_game" => {
            if let Ok(v) = value.parse::<usize>()
                && v > 0
            {
                config.words_per_game = v;
            }
        }
        "single_letter_probability" => {
            if let Ok(mut v) = value.parse::<f64>() {
                if v > 1.0 {
                    v /= 100.0;
                }
                if (0.0..=1.0).contains(&v) {
                    config.single_letter_probability = v;
                }
            }
        }
        "morse_volume" => {
            if let Ok(mut v) = value.parse::<f64>() {
                if v > 1.0 {
                    v /= 100.0;
                }
                config.morse_volume = v.clamp(0.0, 1.0);
            }
        }
        _ => {}
    }
    save_config(config)?;
    Ok(())
}

fn cycle_setting(config: &mut Config, setting: &str) -> anyhow::Result<()> {
    match setting {
        "morse_display_mode" => {
            config.morse_display_mode = match config.morse_display_mode.as_str() {
                "both" => "visual",
                "visual" => "audio",
                _ => "both",
            }
            .into();
        }
        "braille_grade" => config.braille_grade = if config.braille_grade == 1 { 2 } else { 1 },
        "semaphore_compact" => config.semaphore_compact = !config.semaphore_compact,
        _ => {}
    }
    save_config(config)?;
    Ok(())
}

fn show_share(stdout: &mut Stdout, progress: &Progress) -> anyhow::Result<()> {
    let mut copied = false;
    loop {
        let mut row = draw_title(stdout, "BORSE - Share daily scores")?;
        let text =
            share::has_completed_runs_today(progress).then(|| share::build_share_text(progress));
        if let Some(text) = &text {
            queue!(
                stdout,
                MoveTo(2, row),
                Print("idk why dailies are a thing but here we are:")
            )?;
            row += 2;
            queue!(stdout, SetForegroundColor(Color::Cyan))?;
            for line in text.lines() {
                queue!(stdout, MoveTo(4, row), Print(line), ResetColor)?;
                row += 1;
            }
            row += 1;
            if copied {
                queue!(
                    stdout,
                    MoveTo(4, row),
                    SetForegroundColor(Color::Green),
                    SetAttribute(Attribute::Bold),
                    Print("✔ Copied!"),
                    ResetColor,
                    SetAttribute(Attribute::Reset)
                )?;
            } else {
                queue!(stdout, MoveTo(4, row), Print("[Enter] Copy to clipboard"))?;
            }
            row += 1;
        } else {
            queue!(
                stdout,
                MoveTo(2, row),
                Print("No completed runs today! Nothing to post.")
            )?;
            row += 2;
        }
        queue!(stdout, MoveTo(4, row), Print("[Esc] Back"))?;
        stdout.flush()?;

        match read_key()? {
            KeyCode::Esc => return Ok(()),
            KeyCode::Enter if text.is_some() => {
                share::copy_to_clipboard(text.as_ref().unwrap())?;
                copied = true;
            }
            _ => {}
        }
    }
}

fn confirm_abort(stdout: &mut Stdout) -> anyhow::Result<bool> {
    let mut selected_abort = true;
    loop {
        let (width, height) = terminal::size()?;
        let left = width.saturating_sub(38) / 2;
        let top = height.saturating_sub(7) / 2;
        queue!(
            stdout,
            MoveTo(left, top),
            SetForegroundColor(Color::Red),
            SetAttribute(Attribute::Bold),
            Print("╔════════════════════════════════════╗"),
            MoveTo(left, top + 1),
            Print("║                                    ║"),
            MoveTo(left, top + 2),
            Print("║          Abort this run?           ║"),
            MoveTo(left, top + 3),
            Print("║                                    ║"),
            MoveTo(left, top + 4),
            Print("║                                    ║"),
            MoveTo(left, top + 5),
            Print("║                                    ║"),
            MoveTo(left, top + 6),
            Print("╚════════════════════════════════════╝"),
            ResetColor,
            SetAttribute(Attribute::Reset)
        )?;
        queue!(stdout, MoveTo(left + 4, top + 4))?;
        if !selected_abort {
            queue!(stdout, SetAttribute(Attribute::Reverse))?;
        }
        queue!(
            stdout,
            Print("[ Continue run ]"),
            SetAttribute(Attribute::Reset),
            MoveTo(left + 22, top + 4)
        )?;
        if selected_abort {
            queue!(stdout, SetAttribute(Attribute::Reverse))?;
        }
        queue!(
            stdout,
            Print("[ Abort run ]"),
            SetAttribute(Attribute::Reset)
        )?;
        stdout.flush()?;
        match read_key()? {
            KeyCode::Left | KeyCode::Right => selected_abort = !selected_abort,
            KeyCode::Enter => return Ok(selected_abort),
            KeyCode::Esc => return Ok(false),
            _ => {}
        }
    }
}

fn show_completion(
    stdout: &mut Stdout,
    mode_name: &str,
    count: usize,
    words: &[String],
    duration: f64,
) -> anyhow::Result<()> {
    loop {
        let (width, height) = terminal::size()?;
        let box_w = 48u16;
        let box_h = 13u16;
        let left = width.saturating_sub(box_w) / 2;
        let top = height.saturating_sub(box_h) / 2;
        queue!(
            stdout,
            Clear(ClearType::All),
            SetForegroundColor(Color::Green),
            SetAttribute(Attribute::Bold)
        )?;
        queue!(
            stdout,
            MoveTo(left, top),
            Print(format!("╔{}╗", "═".repeat((box_w - 2) as usize)))
        )?;
        for r in 1..box_h - 1 {
            queue!(
                stdout,
                MoveTo(left, top + r),
                Print("║"),
                MoveTo(left + box_w - 1, top + r),
                Print("║")
            )?;
        }
        queue!(
            stdout,
            MoveTo(left, top + box_h - 1),
            Print(format!("╚{}╝", "═".repeat((box_w - 2) as usize))),
            ResetColor,
            SetAttribute(Attribute::Reset)
        )?;
        queue!(
            stdout,
            MoveTo(left + 2, top + 1),
            Print(format!("You completed {count} {mode_name} words!")),
            MoveTo(left + 2, top + 2),
            Print(format!("Total time: {}", format_duration(duration)))
        )?;
        if !words.is_empty() {
            queue!(
                stdout,
                MoveTo(left + 2, top + 4),
                Print("Words completed:"),
                SetForegroundColor(Color::Green)
            )?;
            let words_str = words
                .iter()
                .map(|w| w.to_ascii_uppercase())
                .collect::<Vec<_>>()
                .join(", ");
            for (i, line) in wrap_text(&words_str, 42).into_iter().take(6).enumerate() {
                queue!(stdout, MoveTo(left + 4, top + 5 + i as u16), Print(line))?;
            }
            queue!(stdout, ResetColor)?;
        }
        queue!(
            stdout,
            MoveTo(left + 21, top + box_h - 2),
            SetAttribute(Attribute::Reverse),
            Print("[ OK ]"),
            SetAttribute(Attribute::Reset)
        )?;
        stdout.flush()?;
        if event::poll(Duration::from_millis(100))? && matches!(event::read()?, Event::Key(_)) {
            return Ok(());
        }
    }
}

fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for token in text.split(' ') {
        let candidate = if line.is_empty() {
            token.to_string()
        } else {
            format!("{line} {token}")
        };
        if candidate.len() <= width {
            line = candidate;
        } else {
            out.push(line);
            line = token.to_string();
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

fn record_run(
    mode: Mode,
    config: &Config,
    progress: &mut Progress,
    start_time: String,
    num_words: usize,
    completed: bool,
    seed: String,
) -> anyhow::Result<()> {
    progress.add_run(Run {
        mode: mode.value().into(),
        start_time,
        end_time: now_utc_string(),
        num_words,
        completed,
        seed: Some(seed),
        braille_grade: (mode == Mode::Braille).then_some(config.braille_grade),
        morse_mode: (mode == Mode::Morse).then_some(config.morse_display_mode.clone()),
    });
    if num_words > 0 {
        save_progress(progress, Path::new(&config.progress_file))
            .with_context(|| format!("failed to save {}", config.progress_file))?;
    }
    Ok(())
}

fn read_key() -> anyhow::Result<KeyCode> {
    loop {
        if let Event::Key(KeyEvent { code, .. }) = event::read()? {
            return Ok(code);
        }
    }
}
