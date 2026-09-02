use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair, Gradient};

pub struct Smoke;

impl Smoke {
    pub fn new() -> Self {
        Self
    }
}

fn sgr_fg(rgb: u32) -> String {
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
    let r = (ar + (br - ar) * t) as u32;
    let g = (ag + (bg - ag) * t) as u32;
    let bl = (ab + (bb - ab) * t) as u32;
    Color::new((r << 16) | (g << 8) | bl)
}

impl Effect for Smoke {
    fn name(&self) -> &str {
        "smoke"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec![format!("\x1b[38;2;180;180;180m \x1b[0m")];
        }

        let gradient = Gradient::new(
            vec![
                Color::from_hex("#111111"),
                Color::from_hex("#555555"),
                Color::from_hex("#aaaaaa"),
                Color::from_hex("#ffffff"),
            ],
            24,
        );

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let n_frames = 36usize;

        let mut out = Vec::with_capacity(n_frames);
        for f in 0..n_frames {
            let t = f as f64 / (n_frames - 1).max(1) as f64;
            let mut grid: Vec<Vec<(char, ColorPair)>> =
                vec![vec![(' ', ColorPair::default()); max_col as usize]; max_row as usize];

            for ch in chars {
                let col = (ch.input_coord.column - 1).max(0) as usize;
                let row = (ch.input_coord.row - 1).max(0) as usize;
                if row >= grid.len() || col >= grid[0].len() {
                    continue;
                }
                let rise = ((1.0 - t) * (max_row as f64) * 0.35) as i32;
                let dest_row = (row as i32 - rise).max(0) as usize;
                if dest_row >= grid.len() {
                    continue;
                }

                let drift = (((ch.character_id as i32 * 13 + f as i32 * 7) % 5) - 2) as i32;
                let dest_col = (col as i32 + (drift * (t * 2.0) as i32))
                    .clamp(0, max_col - 1) as usize;

                let stop_n = gradient.stops.len().max(2) - 1;
                let gi = ((t * stop_n as f64) as usize).min(stop_n);
                let g0 = gradient.stops[gi];
                let g1 = gradient.stops[(gi + 1).min(stop_n)];
                let local = t * stop_n as f64 - gi as f64;
                let color = lerp_color(g0, g1, local);

                let fade = if t > 0.7 { ((1.0 - t) / 0.3).clamp(0.0, 1.0) } else { 1.0 };
                let faded = lerp_color(Color::from_hex("#000000"), color, fade);

                let symbol = ch.input_symbol.chars().next().unwrap_or(' ');
                if dest_col < grid[0].len() {
                    grid[dest_row][dest_col] = (symbol, ColorPair::fg(faded));
                }
            }

            let mut frame = String::new();
            for line in &grid {
                for (ch, pair) in line {
                    if let Some(fg) = pair.fg {
                        frame.push_str(&sgr_fg(fg.rgb));
                        frame.push(*ch);
                        frame.push_str("\x1b[0m");
                    } else {
                        frame.push_str("\x1b[38;2;20;20;20m");
                        frame.push(*ch);
                        frame.push_str("\x1b[0m");
                    }
                }
                frame.push('\n');
            }
            out.push(frame);
        }
        out
    }
}
