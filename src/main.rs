use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("{} v0.1.0 — $DESC", "$NAME");
    if args.len() > 1 {
        println!("Processing: {}", args[1..].join(" "));
    } else {
        println!("Usage: {} [input]", "$NAME");
    }
    // TODO: implement core logic
}
