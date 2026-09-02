use clap::Parser;
use std::io::{self, Read};
use ttfx::effects;

#[derive(Parser, Debug)]
#[command(name = "ttfx", about = "Terminal text effects (Rust port)")]
struct Args {
    /// Effect name (optional; no-op if unregistered)
    #[arg(value_name = "EFFECT")]
    effect: Option<String>,
}

fn main() {
    let args = Args::parse();
    let mut input = String::new();
    let _ = io::stdin().read_to_string(&mut input);
    if input.is_empty() {
        input = "No Input.\n".to_string();
    }

    let registry = effects::registry();
    if let Some(name) = args.effect.as_deref() {
        if let Some(effect) = registry.iter().find(|e| e.name() == name) {
            for frame in effect.frames(&input) {
                print!("{frame}");
            }
            return;
        }
    }

    // No-op: reprint preprocessed input as a single frame.
    print!("{input}");
}
