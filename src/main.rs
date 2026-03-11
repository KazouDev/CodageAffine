#[derive(Debug)]
struct AffineKey {
    pub a: i32,
    pub b: i32,
}

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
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

    BruteForce {
        text: String,

        #[arg(short, long)]
        dictionary: Option<String>
    }
}

fn affine_encrypt(str: &str, key: AffineKey) -> String {
    str.chars()
        .map(|c| {
            if !c.is_alphabetic() { return c;}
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

fn affine_decrypt(str: &str, key: &AffineKey) -> Option<String> {
    let inverse = inverse_modulo(key.a, 26)?;
    Some(
        str.chars()
            .map(|c| {
                if !c.is_alphabetic() {
                    return c;
                }
                let less = if c.is_uppercase() { b'A' } else { b'a' };
                let y = c as i32 - less as i32;
                let x = (inverse * (y - key.b)).rem_euclid(26) as u8;

                (less + x) as char
            })
            .collect(),
    )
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
            println!(
                "Decrypted : {}",
                affine_decrypt(&text, &AffineKey { a, b })
                    .unwrap_or("Impossible to decode".to_string())
            );
        }

        Commands::BruteForce { text, dictionary } => {
            let mut words_list: HashSet<String> = HashSet::new();

            if let Some(path_str) = dictionary {
                let Ok(file) = File::open(&path_str) else {
                    eprintln!("Error: Could not open dictionary file '{}'", path_str);
                    return;
                };

                let reader = BufReader::new(file);

                words_list = reader.lines()
                    .map_while(Result::ok)
                    .map(|l| l.trim().to_lowercase())
                    .collect();

                println!("Loaded {} words for scoring.", words_list.len());
            }

            println!("====== Start BruteForcing ======");

            let mut bruteforced: Vec<(u32, String, AffineKey)> = Vec::new();

            for a in 0..25 {
                for b in 0..25 {
                    let key = AffineKey { a, b };
                    if let Some(decoded) = affine_decrypt(&text, &key) {
                        let mut score = 0;

                        if !words_list.is_empty() {
                            let decoded_lower = decoded.to_lowercase();
                            for word in decoded_lower.split_whitespace() {
                                if words_list.contains(word) {
                                    dbg!(&word, &key, &decoded);
                                    score += 1;
                                }
                            }
                        }
                        bruteforced.push((score, decoded, AffineKey { a, b }));
                    }
                }
            }
            bruteforced.sort_unstable_by(|a, b| b.0.cmp(&a.0));
            for (score, decoded, key) in bruteforced.iter().rev() {
                println!(
                    "[Score: {}] (a={}, b={}) => {}",
                    score, key.a, key.b, decoded
                );
            }
        }
    }
}
