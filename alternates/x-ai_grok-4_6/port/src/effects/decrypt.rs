use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair};

pub struct Decrypt;

impl Decrypt {
    pub fn new() -> Self {
        Self
    }
}

const CIPHER: &[char] = &[
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F',
    '!', '@', '#', '$', '%', '&', '*', '+', '=', '?',
];

fn sgr_fg(color: Color, ch: char) -> String {
    let r = ((color.rgb >> 16) & 0xff) as u8;
    let g = ((color.rgb >> 8) & 0xff) as u8;
    let b = (color.rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m{ch}\x1b[0m")
}

fn lerp_color(a: Color, b: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ar = ((a.rgb >> 16) & 0xff) as f64;
    let ag = ((a.rgb >> 8) & 0xff) as f64;
    let ab = (a.rgb & 0xff) as f64;
    let br = ((b.rgb >> 16) & 0xff) as f64;
    let bg = ((b.rgb >> 8) & 0xff) as f64;
    let bb = (b.rgb & 0xff) as f64;
    let r = (ar + (br - ar) * t) as u32;
    let g = (ag + (bg - ag) * t) as u32;
    let bl = (ab + (bb - ab) * t) as u32;
    Color::new((r << 16) | (g << 8) | bl)
}

impl Effect for Decrypt {
    fn name(&self) -> &str {
        "decrypt"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec![];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);

        let cipher_color = Color::from_hex("00ff41");
        let mid_color = Color::from_hex("88ff88");
        let final_color = Color::from_hex("ffffff");
        let _pair = ColorPair::fg(cipher_color);

        let n = chars.len();
        let scramble_frames = 18usize;
        let reveal_frames = n.max(1);
        let total = scramble_frames + reveal_frames + 4;

        let mut out = Vec::with_capacity(total);
        for f in 0..total {
            let mut grid: Vec<Vec<String>> =
                vec![vec![" ".to_string(); max_col as usize]; max_row as usize];

            let revealed = if f < scramble_frames {
                0
            } else {
                ((f - scramble_frames) * n / reveal_frames.max(1)).min(n)
            };

            for (i, ch) in chars.iter().enumerate() {
                let col = (ch.input_coord.column - 1) as usize;
                let row = (ch.input_coord.row - 1) as usize;
                if row >= grid.len() || col >= grid[row].len() {
                    continue;
                }
                let orig = ch.input_symbol.chars().next().unwrap_or(' ');
                if orig == ' ' {
                    grid[row][col] = " ".to_string();
                    continue;
                }
                let cell = if i < revealed {
                    let t = ((f.saturating_sub(scramble_frames + i)) as f64 / 6.0).clamp(0.0, 1.0);
                    let c = lerp_color(mid_color, final_color, t);
                    sgr_fg(c, orig)
                } else {
                    let idx = (i * 17 + f * 13) % CIPHER.len();
                    let pulse = ((f + i) % 8) as f64 / 7.0;
                    let c = lerp_color(cipher_color, mid_color, pulse);
                    sgr_fg(c, CIPHER[idx])
                };
                grid[row][col] = cell;
            }

            let mut frame = String::new();
            for (ri, line) in grid.iter().enumerate() {
                for cell in line {
                    frame.push_str(cell);
                }
                if ri + 1 < grid.len() {
                    frame.push('\n');
                }
            }
            frame.push('\n');
            out.push(frame);
        }
        out
    }
}
