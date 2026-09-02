use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair, Gradient};

pub struct Colorshift;

impl Colorshift {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Colorshift {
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

fn sample_gradient(g: &Gradient, t: f64) -> Color {
    if g.stops.is_empty() {
        return Color::new(0xffffff);
    }
    if g.stops.len() == 1 {
        return g.stops[0];
    }
    let t = t.clamp(0.0, 1.0);
    let n = (g.stops.len() - 1) as f64;
    let x = t * n;
    let i = (x.floor() as usize).min(g.stops.len() - 2);
    let frac = x - i as f64;
    lerp_color(g.stops[i], g.stops[i + 1], frac)
}

impl Effect for Colorshift {
    fn name(&self) -> &str {
        "colorshift"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec!["\x1b[38;2;255;255;255m\x1b[0m\n".to_string()];
        }

        let gradient = Gradient::new(
            vec![
                Color::from_hex("00c3ff"),
                Color::from_hex("ffff1c"),
                Color::from_hex("ff00aa"),
                Color::from_hex("00ff88"),
                Color::from_hex("00c3ff"),
            ],
            24,
        );

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let width = max_col.max(1) as usize;
        let height = max_row.max(1) as usize;

        let n_frames = 48usize;
        let mut out = Vec::with_capacity(n_frames);

        for f in 0..n_frames {
            let phase = f as f64 / n_frames as f64;
            let mut grid: Vec<Vec<String>> = vec![vec![" ".to_string(); width]; height];
            for ch in chars {
                let col = (ch.input_coord.column - 1).max(0) as usize;
                let row = (ch.input_coord.row - 1).max(0) as usize;
                if row >= height || col >= width {
                    continue;
                }
                let along = (col as f64 / width.max(1) as f64 + phase).fract();
                let color = sample_gradient(&gradient, along);
                let _pair = ColorPair::fg(color);
                let mut cell = sgr_fg(color);
                cell.push_str(&ch.input_symbol);
                cell.push_str("\x1b[0m");
                grid[row][col] = cell;
            }
            let mut frame = String::new();
            for row in grid {
                for cell in row {
                    frame.push_str(&cell);
                }
                frame.push('\n');
            }
            out.push(frame);
        }
        out
    }
}
