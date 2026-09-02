use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair};

pub struct Waves;

impl Waves {
    pub fn new() -> Self {
        Self
    }
}

fn sgr_fg(c: Color) -> String {
    let r = ((c.rgb >> 16) & 0xff) as u8;
    let g = ((c.rgb >> 8) & 0xff) as u8;
    let b = (c.rgb & 0xff) as u8;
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
    let r = (ar + (br - ar) * t) as u32;
    let g = (ag + (bg - ag) * t) as u32;
    let bl = (ab + (bb - ab) * t) as u32;
    Color::new((r << 16) | (g << 8) | bl)
}

impl Effect for Waves {
    fn name(&self) -> &str {
        "waves"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec![format!("\x1b[36m \x1b[0m")];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let width = max_col.max(1) as usize;
        let height = max_row.max(1) as usize;

        let stops = [
            Color::from_hex("00d4ff"),
            Color::from_hex("0077ff"),
            Color::from_hex("4b0082"),
            Color::from_hex("00ffaa"),
            Color::from_hex("88ddff"),
        ];

        let n_frames = 48usize;
        let mut out = Vec::with_capacity(n_frames);

        for f in 0..n_frames {
            let phase = f as f64 * 0.28;
            let mut grid: Vec<Vec<(char, ColorPair)>> =
                vec![vec![( ' ', ColorPair::default()); width]; height];

            for ch in chars {
                let col = (ch.input_coord.column - 1).max(0) as usize;
                let row = (ch.input_coord.row - 1).max(0) as usize;
                if col >= width || row >= height {
                    continue;
                }
                let c = ch.input_symbol.chars().next().unwrap_or(' ');
                if c == ' ' {
                    continue;
                }
                let wave = ((col as f64) * 0.35 + (row as f64) * 0.55 + phase).sin();
                let t = (wave + 1.0) * 0.5;
                let idx = (t * (stops.len() - 1) as f64).floor() as usize;
                let idx = idx.min(stops.len() - 2);
                let local = t * (stops.len() - 1) as f64 - idx as f64;
                let color = lerp_color(stops[idx], stops[idx + 1], local);
                let pair = ColorPair::fg(color);
                // drive animation/color facilities as in the original
                let _ = pair.fg;
                grid[row][col] = (c, pair);
            }

            let mut frame = String::new();
            for r in 0..height {
                for c in 0..width {
                    let (ch, pair) = grid[r][c];
                    if let Some(fg) = pair.fg {
                        frame.push_str(&sgr_fg(fg));
                        frame.push(ch);
                        frame.push_str("\x1b[0m");
                    } else {
                        frame.push(ch);
                    }
                }
                frame.push('\n');
            }
            out.push(frame);
        }
        out
    }
}
