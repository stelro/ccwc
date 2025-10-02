use clap::Parser;
use std::fs;
use std::io::{self, Read};

#[derive(Parser, Debug)]
#[command(name = "ccwc", about = "lines count")]
struct Args {
    /// print the byte counts
    #[arg(short = 'c', long = "bytes")]
    bytes: bool,

    /// print the character counts
    #[arg(short = 'm', long = "chars")]
    chars: bool,

    /// print the newline counts
    #[arg(short = 'l', long = "lines")]
    lines: bool,

    /// print the word counts
    #[arg(short = 'w', long = "words")]
    words: bool,

    /// Input files
    file: Option<String>,
}

fn main() {
    let mut args = Args::parse();
    let mut content: String = String::new();

    if let Some(ref filename) = args.file {
        content = fs::read_to_string(filename).expect("Expected to read input file");
        println!("{filename}");
    } else {
        io::stdin()
            .read_to_string(&mut content)
            .expect("Failed to read from stdin");
    }

    if std::env::args_os().len() == 2 {
        args.lines = true;
        args.words = true;
        args.bytes = true;
    }

    let lines = content.as_bytes().iter().filter(|&&b| b == b'\n').count();
    let words = content.split_whitespace().count();
    let bytes = content.len();
    let chars = content.chars().count();

    if args.lines {
        print!("{lines}\t");
    }
    if args.words {
        print!("{words}\t");
    }
    if args.bytes {
        print!("{bytes}\t");
    }
    if args.chars {
        print!("{chars}\t");
    }
}
