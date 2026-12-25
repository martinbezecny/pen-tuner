//! Builds and checks firmware files without the window. It never writes to a pen.

use clap::{Parser, Subcommand};
use pen_tuner_core::{Pen, Settings, build, device, pens};
use std::{error::Error, fs, path::PathBuf};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print example settings as a file for `build`.
    Settings,
    /// Build a changed firmware file.
    Build {
        /// pen-2.0 (USB-C) or pen-1.0 (micro USB)
        #[arg(long)]
        pen: String,
        /// Albi's original updatea.chp
        #[arg(long)]
        original: PathBuf,
        #[arg(long)]
        settings: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Show the connected pen and the state of its update file.
    Status,
}

fn main() -> Result<(), Box<dyn Error>> {
    match Cli::parse().command {
        Command::Settings => print!("{}", toml::to_string(&Settings::example())?),
        Command::Build {
            pen,
            original,
            settings,
            out,
        } => {
            let pen: Pen = pens::by_id(&pen).ok_or("unknown pen")?;
            let settings: Settings = toml::from_str(&fs::read_to_string(settings)?)?;
            let image = build(&pen, &fs::read(original)?, &settings)?;
            for change in &image.changes {
                println!(
                    "{:#08x} {:3} bytes  {}",
                    change.range.start,
                    change.range.len(),
                    change.what
                );
            }
            fs::write(out, image.bytes)?;
        }
        Command::Status => match device::find_pen() {
            Some(pen) => println!(
                "{} ({}): {} books, {} MB free, update file: {:?}",
                pen.root.display(),
                pen.device,
                pen.books,
                pen.free / 1_000_000,
                device::update_state(&pen.root)?
            ),
            None => println!("no pen found"),
        },
    }
    Ok(())
}
