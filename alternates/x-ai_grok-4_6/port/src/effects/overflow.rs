use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair, Gradient};

pub struct Overflow;

impl Overflow {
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
    let r = (ar + (br - ar) * t).round() as u32;
    let g = (ag + (bg - ag) * t).round() as u32;
    let bl = (ab + (bb - ab) * t).round() as u32;
    Color::new((r << 16) | (g << 8) | bl)
}

fn gradient_at(g: &Gradient, t: f64) -> Color {
    if g.stops.is_empty() {
        return Color::new(0xffffff);
    }
    if g.stops.len() == 1 {
        return g.stops[0];
    }
    let t = t.clamp(0.0, 1.0);
    let seg = t * (g.stops.len() - 1) as f64;
    let i = (seg.floor() as usize).min(g.stops.len() - 2);
    let f = seg - i as f64;
    lerp_color(g.stops[i], g.stops[i + 1], f)
}

impl Effect for Overflow {
    fn name(&self) -> &str {
        "overflow"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<_> = term.get_characters().to_vec();
        if chars.is_empty() {
            return vec!["\x1b[38;2;255;255;255m \x1b[0m\n".to_string()];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let width = max_col.max(1) as usize;
        let height = max_row.max(1) as usize;

        let gradient = Gradient::new(
            vec![
                Color::from_hex("#00d4ff"),
                Color::from_hex("#7b2cbf"),
                Color::from_hex("#ff6b35"),
                Color::from_hex("#f7fff7"),
            ],
            24,
        );

        let n_frames = (width + height + 12).max(16);
        let mut out = Vec::with_capacity(n_frames);

        for f in 0..n_frames {
            let mut grid: Vec<Vec<(char, ColorPair)>> =
                vec![vec![(' ', ColorPair::default()); width]; height];

            let progress = f as f64 / (n_frames as f64 - 1.0).max(1.0);
            // Rows overflow downward, wrapping like a scrolling buffer
            let shift = ((progress * (height as f64 + 4.0)) as i32).max(0);

            for ch in &chars {
                let col = (ch.input_coord.column - 1) as usize;
                if col >= width {
                    continue;
                }
                let mut row = ch.input_coord.row - 1 + shift;
                // wrap overflow
                if height > 0 {
                    row = row.rem_euclid(height as i32 + 2);
                }
                if row < 0 || row as usize >= height {
                    continue;
                }
                let t = (col as f64 / width.max(1) as f64 + progress).fract();
                let color = gradient_at(&gradient, t);
                let pair = ColorPair::fg(color);
                let symbol = ch
                    .input_symbol
                    .chars()
                    .next()
                    .unwrap_or(' ');
                grid[row as usize][col] = (symbol, pair);
            }

            let mut frame = String::new();
            for row in &grid {
                for (ch, pair) in row {
                    if let Some(fg) = pair.fg {
                        frame.push_str(&sgr_fg(fg));
                        frame.push(*ch);
                        frame.push_str("\x1b[0m");
                    } else {
                        frame.push_str("\x1b[38;2;40;40;60m");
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
