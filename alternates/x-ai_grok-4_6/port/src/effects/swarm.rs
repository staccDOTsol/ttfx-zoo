use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::Color;

pub struct Swarm;

impl Swarm {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(rgb: u32, ch: char) -> String {
    let r = (rgb >> 16) & 0xff;
    let g = (rgb >> 8) & 0xff;
    let b = rgb & 0xff;
    format!("\x1b[38;2;{r};{g};{b}m{ch}\x1b[0m")
}

impl Effect for Swarm {
    fn name(&self) -> &str {
        "swarm"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec!["\x1b[38;2;200;200;200m \x1b[0m".to_string()];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let w = max_col.max(1) as usize;
        let h = max_row.max(1) as usize;

        let hive = Color::from_hex("4b0082");
        let swarm_c = Color::from_hex("ffd700");
        let settle = Color::from_hex("87ceeb");
        let n = chars.len().max(1);
        let total = (n + 12).min(80);

        let mut out = Vec::with_capacity(total);
        for t in 0..total {
            let mut grid: Vec<Vec<Option<(char, u32)>>> = vec![vec![None; w]; h];
            let phase = t as f64 / total as f64;
            for (i, ch) in chars.iter().enumerate() {
                let col = ch.input_coord.column.max(1) as usize - 1;
                let row = ch.input_coord.row.max(1) as usize - 1;
                if row >= h || col >= w {
                    continue;
                }
                let c = ch.input_symbol.chars().next().unwrap_or(' ');
                if c == ' ' {
                    continue;
                }
                let delay = (i % 7) as f64 / 7.0;
                let local = ((phase - delay * 0.4).clamp(0.0, 1.0) * 1.25).min(1.0);
                let orbit = ((i as f64 * 0.37 + t as f64 * 0.31).sin() * (1.0 - local) * 3.0) as i32;
                let dc = (col as i32 + orbit).clamp(0, w as i32 - 1) as usize;
                let dr = (row as i32 + ((i as f64 * 0.21 + t as f64 * 0.19).cos() * (1.0 - local) * 2.0) as i32)
                    .clamp(0, h as i32 - 1) as usize;
                let rgb = if local < 0.35 {
                    hive.rgb
                } else if local < 0.85 {
                    swarm_c.rgb
                } else {
                    settle.rgb
                };
                grid[dr][dc] = Some((c, rgb));
            }
            let mut frame = String::new();
            for r in 0..h {
                for c in 0..w {
                    match grid[r][c] {
                        Some((ch, rgb)) => frame.push_str(&sgr(rgb, ch)),
                        None => frame.push(' '),
                    }
                }
                frame.push('\n');
            }
            out.push(frame);
        }
        out
    }
}
