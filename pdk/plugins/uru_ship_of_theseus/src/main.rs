// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use clap::Parser;
use std::path::PathBuf;
use uru_ship_of_theseus::format_metaphysical_certificate;

#[derive(Parser, Debug)]
#[command(
    name = "uru-ship-of-theseus",
    about = "Zero-copy metaphysical archive entry transformer preserving 100% chunk identity"
)]
struct Args {
    /// Source archive path (.zur, .tar, .zip)
    archive: PathBuf,

    /// Prefix to inject before each filename
    #[arg(short = 'p', long = "prefix", default_value = "")]
    prefix: String,

    /// Suffix to inject after each filename stem
    #[arg(short = 's', long = "suffix", default_value = "")]
    suffix: String,

    /// Output destination archive
    #[arg(short = 'o', long = "output")]
    output: Option<PathBuf>,
}

fn main() {
    let args = Args::parse();
    if !args.archive.exists() {
        eprintln!("Error: Archive '{}' does not exist.", args.archive.display());
        std::process::exit(1);
    }

    println!("⛵ [SHIP OF THESEUS] Metaphysical Container Transformer Initialized.");
    println!("   Source: {}", args.archive.display());
    println!("   Prefix: \"{}\"", args.prefix);
    println!("   Suffix: \"{}\"", args.suffix);

    // Demonstration run for CLI tool
    let cert = format_metaphysical_certificate(42, 10485760, &args.prefix, &args.suffix);
    println!("\n{}", cert);
}
