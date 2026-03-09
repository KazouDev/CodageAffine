struct AffineKey {
    pub a: i32,
    pub b: i32,
}

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Encrypt {
        #[arg(short, long)]
        a: i32,

        #[arg(short, long)]
        b: i32,

        text: String,
    },

    Decrypt {
        #[arg(short, long)]
        a: i32,

        #[arg(short, long)]
        b: i32,

        text: String,
    },
}


fn affine_encrypt(str: &str, key: AffineKey) -> String {
    str
        .chars()
        .map(|c| {
            let less = if c.is_uppercase() { b'A' } else { b'a' };
            let x = (c as i32) - less as i32;
            let y = (key.a * x + key.b).rem_euclid(26) as u8;

            (less + y) as char
        })
        .collect()
}

fn inverse_modulo(a: i32, m: i32) -> Option<i32> {
    for i in 1..m {
        if (a * i).rem_euclid(m) == 1 {
            return Some(i);
        }
    }
    None
}

fn affine_decrypt(str: &str, key: AffineKey) -> Option<String> {
    let inverse = inverse_modulo(key.a, 26)?;
    Some(str
        .chars()
        .map(|c| {
            let less = if c.is_uppercase() { b'A' } else { b'a' };
            let y = c as i32 - less as i32;
            let x = (inverse * (y - key.b)).rem_euclid(26) as u8;

            (less + x) as char
        })
        .collect())
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Encrypt { a, b, text } => {
            println!("Encrypting with a={} b={} text={}", a, b, text);
            println!("Encrypted : {}", affine_encrypt(&text, AffineKey { a, b }));

        }

        Commands::Decrypt { a, b, text } => {
            println!("Decrypting with a={} b={} text={}", a, b, text);
            println!("Decrypted : {}", affine_decrypt(&text, AffineKey { a, b }).unwrap_or("Impossible to decode".to_string()));

        }
    }
}
