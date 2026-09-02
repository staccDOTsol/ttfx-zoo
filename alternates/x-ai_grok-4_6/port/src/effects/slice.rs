use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::Color;

pub struct Slice;

impl Slice {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(c: Color, ch: char) -> String {
    let r = ((c.rgb >> 16) & 0xff) as u8;
    let g = ((c.rgb >> 8) & 0xff) as u8;
    let b = (c.rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m{ch}\x1b[0m")
}

impl Effect for Slice {
    fn name(&self) -> &str {
        "slice"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec!["\x1b[38;2;255;255;255m \x1b[0m".to_string()];
        }
        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let w = max_col as usize;
        let h = max_row as usize;

        let cyan = Color::from_hex("#00d4ff");
        let mag = Color::from_hex("#ff4d9a");
        let white = Color::from_hex("#ffffff");

        let n = 24usize;
        let mut out = Vec::with_capacity(n);
        for f in 0..n {
            let t = f as f64 / (n - 1).max(1) as f64;
            // slide out then back: offset peaks at mid
            let slide = if t < 0.5 {
                (t * 2.0) * (w as f64 * 0.6)
            } else {
                ((1.0 - t) * 2.0) * (w as f64 * 0.6)
            };
            let mut grid: Vec<Vec<String>> = vec![vec![" ".to_string(); w]; h];
            for ch in chars {
                let mut col = ch.input_coord.column;
                let row = ch.input_coord.row;
                let even = row % 2 == 0;
                let off = slide.round() as i32;
                col += if even { off } else { -off };
                if col < 1 || col > max_col || row < 1 || row > max_row {
                    continue;
                }
                let c = if t < 0.35 {
                    cyan
                } else if t > 0.65 {
                    white
                } else {
                    mag
                };
                let glyph = ch.input_symbol.chars().next().unwrap_or(' ');
                grid[(row - 1) as usize][(col - 1) as usize] = sgr(c, glyph);
            }
            let mut frame = String::new();
            for (i, line) in grid.iter().enumerate() {
                for cell in line {
                    frame.push_str(cell);
                }
                if i + 1 < h {
                    frame.push('\n');
                }
            }
            out.push(frame);
        }
        out
    }
}
