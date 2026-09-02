use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair};

pub struct Burn;

impl Burn {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Burn {
    fn default() -> Self {
        Self::new()
    }
}

fn sgr_fg(c: Color) -> String {
    let rgb = c.rgb;
    let r = ((rgb >> 16) & 0xff) as u8;
    let g = ((rgb >> 8) & 0xff) as u8;
    let b = (rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m")
}

fn lerp_color(a: Color, b: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ar = ((a.rgb >> 16) & 0xff) as f64;
    let ag = ((a.rgb >> 8) & 0xff) as f64;
    let ab = (a.rgb & 0xff) as f64;
    let br = ((b.rgb >> 16) & 0xff) as f64;
    let bg = ((b.rgb >> 8) & 0xff) as f64;
    let bb = (b.rgb & 0xff) as f64;
    let r = (ar + (br - ar) * t).round() as u32;
    let g = (ag + (bg - ag) * t).round() as u32;
    let bl = (ab + (bb - ab) * t).round() as u32;
    Color::new((r << 16) | (g << 8) | bl)
}

impl Effect for Burn {
    fn name(&self) -> &str {
        "burn"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let terminal = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<_> = terminal.get_characters().to_vec();
        if chars.is_empty() {
            return vec!["\x1b[38;2;255;80;0m \x1b[0m\n".to_string()];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let width = max_col.max(1) as usize;
        let height = max_row.max(1) as usize;

        let ember = Color::from_hex("8B0000");
        let flame = Color::from_hex("FF4500");
        let yellow = Color::from_hex("FFD700");
        let ash = Color::from_hex("4A4A4A");
        let glow = Color::from_hex("FF6B00");

        let n_frames = 24usize;
        let mut out = Vec::with_capacity(n_frames);

        for f in 0..n_frames {
            let t = f as f64 / (n_frames - 1).max(1) as f64;
            let mut grid: Vec<Vec<String>> = vec![vec![" ".to_string(); width]; height];

            for ch in &chars {
                let col = (ch.input_coord.column - 1).max(0) as usize;
                let row = (ch.input_coord.row - 1).max(0) as usize;
                if row >= height || col >= width {
                    continue;
                }
                let ignite = (ch.input_coord.column as f64 / (max_col as f64 + 1.0)
                    + ch.input_coord.row as f64 * 0.07)
                    .fract();
                let phase = (t * 1.35 - ignite).clamp(0.0, 1.0);

                let (sym, pair) = if phase < 0.15 {
                    let c = lerp_color(ember, flame, phase / 0.15);
                    (ch.input_symbol.clone(), ColorPair::fg(c))
                } else if phase < 0.45 {
                    let p = (phase - 0.15) / 0.30;
                    let c = lerp_color(flame, yellow, p);
                    let flicker = if ((f + ch.character_id as usize) % 3) == 0 {
                        "*"
                    } else {
                        &ch.input_symbol
                    };
                    (flicker.to_string(), ColorPair::fg(c))
                } else if phase < 0.75 {
                    let p = (phase - 0.45) / 0.30;
                    let c = lerp_color(yellow, glow, p);
                    let glyph = if ((f + row + col) % 2) == 0 { "#" } else { "%" };
                    (glyph.to_string(), ColorPair::fg(c))
                } else {
                    let p = (phase - 0.75) / 0.25;
                    let c = lerp_color(glow, ash, p);
                    (".".to_string(), ColorPair::fg(c))
                };

                let color = pair.fg.unwrap_or(flame);
                grid[row][col] = format!("{}{}\x1b[0m", sgr_fg(color), sym);
            }

            let mut frame = String::new();
            for r in 0..height {
                for c in 0..width {
                    frame.push_str(&grid[r][c]);
                }
                frame.push('\n');
            }
            out.push(frame);
        }
        out
    }
}
