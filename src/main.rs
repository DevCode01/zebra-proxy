use std::env;
use std::fs;
use std::io::{self, Read};

/// Count lines, words and bytes of a file (wc-style).
/// Reads stdin when no file argument is given.
fn main() {
    let args: Vec<String> = env::args().collect();

    // Read the full input: from a file argument, or stdin otherwise.
    let (content, label) = if args.len() > 1 {
        match fs::read_to_string(&args[1]) {
            Ok(c) => (c, args[1].clone()),
            Err(e) => {
                eprintln!("zebra-proxy: cannot read '{}': {}", args[1], e);
                std::process::exit(1);
            }
        }
    } else {
        let mut buf = String::new();
        if let Err(e) = io::stdin().read_to_string(&mut buf) {
            eprintln!("zebra-proxy: cannot read stdin: {}", e);
            std::process::exit(1);
        }
        (buf, "(stdin)".to_string())
    };

    let bytes = content.len();
    let mut lines = 0usize;
    let mut words = 0usize;
    for line in content.lines() {
        lines += 1;
        words += line.split_whitespace().count();
    }

    println!("{:8} {:8} {:8} {}", lines, words, bytes, label);
}
