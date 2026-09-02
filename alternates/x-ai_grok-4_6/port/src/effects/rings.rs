use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair, Gradient};

pub struct Rings;

impl Rings {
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

fn lerp_color(stops: &[Color], t: f64) -> Color {
    if stops.is_empty() {
        return Color::new(0xffffff);
    }
    if stops.len() == 1 {
        return stops[0];
    }
    let t = t.clamp(0.0, 1.0);
    let n = (stops.len() - 1) as f64;
    let x = t * n;
    let i = (x.floor() as usize).min(stops.len() - 2);
    let f = x - i as f64;
    let a = stops[i].rgb;
    let b = stops[i + 1].rgb;
    let mix = |ca: u32, cb: u32| -> u32 {
        let ca = ca as f64;
        let cb = cb as f64;
        (ca + (cb - ca) * f).round() as u32
    };
    let r = mix((a >> 16) & 0xff, (b >> 16) & 0xff);
    let g = mix((a >> 8) & 0xff, (b >> 8) & 0xff);
    let bl = mix(a & 0xff, b & 0xff);
    Color::new((r << 16) | (g << 8) | bl)
}

fn dist_from_center(col: i32, row: i32, cx: f64, cy: f64) -> f64 {
    let dx = col as f64 - cx;
    let dy = (row as f64 - cy) * 0.5;
    (dx * dx + dy * dy).sqrt()
}

impl Effect for Rings {
    fn name(&self) -> &str {
        "rings"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec!["\x1b[38;2;80;160;255m \x1b[0m".to_string()];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let cx = (max_col as f64 + 1.0) / 2.0;
        let cy = (max_row as f64 + 1.0) / 2.0;
        let max_r = dist_from_center(1, 1, cx, cy)
            .max(dist_from_center(max_col, 1, cx, cy))
            .max(dist_from_center(1, max_row, cx, cy))
            .max(dist_from_center(max_col, max_row, cx, cy))
            .max(1.0);

        let gradient = Gradient::new(
            vec![
                Color::from_hex("#0d1b2a"),
                Color::from_hex("#1b263b"),
                Color::from_hex("#415a77"),
                Color::from_hex("#778da9"),
                Color::from_hex("#e0e1dd"),
                Color::from_hex("#48cae4"),
                Color::from_hex("#0077b6"),
                Color::from_hex("#90e0ef"),
            ],
            24,
        );

        let n_frames = 48usize;
        let mut out = Vec::with_capacity(n_frames);

        for f in 0..n_frames {
            let phase = f as f64 / n_frames as f64;
            let mut grid: Vec<Vec<(char, ColorPair)>> =
                vec![vec![(' ', ColorPair::default()); max_col as usize]; max_row as usize];

            for ch in chars {
                let col = ch.input_coord.column;
                let row = ch.input_coord.row;
                if col < 1 || row < 1 {
                    continue;
                }
                let r = dist_from_center(col, row, cx, cy);
                let rings = (r / max_r) * 6.0 + phase * 6.0;
                let wave = ((rings * std::f64::consts::TAU).sin() + 1.0) * 0.5;
                let t = ((r / max_r) + phase).fract();
                let color = lerp_color(&gradient.stops, t * 0.7 + wave * 0.3);
                let pair = ColorPair::fg(color);
                let gi = (row - 1) as usize;
                let gj = (col - 1) as usize;
                if gi < grid.len() && gj < grid[gi].len() {
                    let sym = ch.input_symbol.chars().next().unwrap_or(' ');
                    grid[gi][gj] = (sym, pair);
                }
            }

            let mut frame = String::new();
            for line in &grid {
                for (sym, pair) in line {
                    if let Some(fg) = pair.fg {
                        frame.push_str(&sgr_fg(fg));
                    }
                    frame.push(*sym);
                    frame.push_str("\x1b[0m");
                }
                frame.push('\n');
            }
            out.push(frame);
        }

        out
    }
}
