use std::io::{self, IsTerminal, Read};
use std::process::ExitCode;

use clap::{CommandFactory, Parser, ValueEnum};
use qrcode::render::unicode::Dense1x2;
use qrcode::{EcLevel, QrCode};

/// Render a QR code for TEXT in the terminal.
/// With no TEXT, reads from stdin (e.g. `echo hi | qr`).
#[derive(Parser)]
#[command(name = "qr", version, about)]
struct Cli {
    /// Text to encode (multiple words are joined with spaces)
    text: Vec<String>,

    /// Swap colours (use on light-background terminals)
    #[arg(short, long)]
    invert: bool,

    /// Error-correction level
    #[arg(short, long, value_enum, default_value_t = Ecc::M)]
    ecc: Ecc,
}

#[derive(Clone, Copy, ValueEnum)]
#[value(rename_all = "UPPER")]
enum Ecc {
    L,
    M,
    Q,
    H,
}

impl From<Ecc> for EcLevel {
    fn from(e: Ecc) -> Self {
        match e {
            Ecc::L => EcLevel::L,
            Ecc::M => EcLevel::M,
            Ecc::Q => EcLevel::Q,
            Ecc::H => EcLevel::H,
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let text = if !cli.text.is_empty() {
        cli.text.join(" ")
    } else if !io::stdin().is_terminal() {
        let mut buf = String::new();
        if let Err(e) = io::stdin().read_to_string(&mut buf) {
            eprintln!("error: failed to read stdin: {e}");
            return ExitCode::FAILURE;
        }
        buf.trim_end_matches(['\n', '\r']).to_string()
    } else {
        Cli::command().print_help().ok();
        return ExitCode::FAILURE;
    };

    if text.is_empty() {
        eprintln!("error: nothing to encode");
        return ExitCode::FAILURE;
    }

    let code = match QrCode::with_error_correction_level(text.as_bytes(), cli.ecc.into()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: could not encode text: {e}");
            return ExitCode::FAILURE;
        }
    };

    // Default targets dark terminals: QR "dark" modules drawn as light blocks.
    let (dark, light) = if cli.invert {
        (Dense1x2::Dark, Dense1x2::Light)
    } else {
        (Dense1x2::Light, Dense1x2::Dark)
    };

    let image = code
        .render::<Dense1x2>()
        .dark_color(dark)
        .light_color(light)
        .quiet_zone(true)
        .build();

    println!("{image}");
    ExitCode::SUCCESS
}
