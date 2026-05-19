use clap::Parser;

#[derive(Parser)]
#[command(version, about = "Practice braille, Morse code, semaphore, and A1Z26.")]
struct Args {
    /// Migrate progress.json from the old daily format to the run-based format.
    #[arg(long)]
    migrate: bool,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let config = borse::config::load_config();

    if args.migrate {
        if borse::migrate::migrate_progress(&config.progress_file) {
            println!(
                "Migrated {} to the new run-based format.",
                config.progress_file
            );
        } else {
            println!(
                "Nothing to migrate: file is already in the new format, does not exist, or could not be read."
            );
        }
        return Ok(());
    }

    if borse::migrate::is_old_format(&config.progress_file) {
        eprintln!(
            "Error: {} uses the old progress format.",
            config.progress_file
        );
        eprintln!("Please run:  borse --migrate");
        std::process::exit(1);
    }

    let progress = borse::progress::load_progress(&config.progress_file);
    borse::game::run(config, progress)
}
