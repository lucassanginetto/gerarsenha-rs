use clap::Parser;
use rand::distr::{Distribution, Uniform};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Change default password LENGTH
    #[arg(short = 'l', long = "length", value_name = "LENGTH")]
    custom_length: Option<u16>,
    /// Disable majuscules
    #[arg(short = 'M', long)]
    no_majuscules: bool,
    /// Disable minuscules
    #[arg(short = 'm', long)]
    no_minuscules: bool,
    /// Disable numerals
    #[arg(short = 'n', long)]
    no_numerals: bool,
    /// Disable symbols
    #[arg(short = 's', long)]
    no_symbols: bool,
}

fn main() -> Result<(), String> {
    let args = Cli::parse();

    let length = args.custom_length.unwrap_or(16);

    const MAJUSCULES: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const MINUSCULES: &str = "abcdefghijklmnopqrstuvwxyz";
    const NUMERALS: &str = "0123456789";
    const SYMBOLS: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~";

    let enabled_chars: Vec<char> = format!(
        "{}{}{}{}",
        if args.no_majuscules { "" } else { MAJUSCULES },
        if args.no_minuscules { "" } else { MINUSCULES },
        if args.no_numerals { "" } else { NUMERALS },
        if args.no_symbols { "" } else { SYMBOLS },
    )
    .chars()
    .collect();

    let uniform = Uniform::try_from(0..enabled_chars.len())
        .map_err(|_| "can't generate password if all character sets are disabled")?;

    let mut rng = rand::rng();

    for _ in 0..length {
        print!("{}", enabled_chars[uniform.sample(&mut rng)]);
    }
    println!("");

    Ok(())
}
