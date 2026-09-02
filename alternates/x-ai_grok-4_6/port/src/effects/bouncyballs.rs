use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair, Gradient};

pub struct Bouncyballs;

impl Bouncyballs {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Bouncyballs {
    fn default() -> Self {
        Self::new()
    }
}

fn sgr_fg(color: Color) -> String {
    let rgb = color.rgb;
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

fn gradient_at(gradient: &Gradient, t: f64) -> Color {
    if gradient.stops.is_empty() {
        return Color::new(0xffffff);
    }
    if gradient.stops.len() == 1 {
        return gradient.stops[0];
    }
    let t = t.clamp(0.0, 1.0);
    let n = (gradient.stops.len() - 1) as f64;
    let pos = t * n;
    let i = pos.floor() as usize;
    let i = i.min(gradient.stops.len() - 2);
    let frac = pos - i as f64;
    lerp_color(gradient.stops[i], gradient.stops[i + 1], frac)
}

fn color_pair_sgr(pair: ColorPair) -> String {
    if let Some(fg) = pair.fg {
        sgr_fg(fg)
    } else {
        String::from("\x1b[38;2;255;255;255m")
    }
}

impl Effect for Bouncyballs {
    fn name(&self) -> &str {
        "bouncyballs"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let terminal = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<_> = terminal.get_characters().to_vec();
        if chars.is_empty() {
            return vec![format!("\x1b[38;2;255;255;255m \x1b[0m\n")];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let width = max_col.max(1) as usize;
        let height = max_row.max(1) as usize;

        let ball_colors = Gradient::new(
            vec![
                Color::from_hex("ff0000"),
                Color::from_hex("ffff00"),
                Color::from_hex("00ff00"),
                Color::from_hex("00ffff"),
                Color::from_hex("0000ff"),
                Color::from_hex("ff00ff"),
            ],
            12,
        );
        let settle_colors = Gradient::new(
            vec![Color::from_hex("00d1ff"), Color::from_hex("ffffff")],
            8,
        );

        let mut frames: Vec<String> = Vec::new();
        let n = chars.len().max(1);
        let drop_frames = (height as i32 + 4).max(8) as usize;
        let bounce_frames = 10usize;
        let settle_frames = 12usize;
        let total = drop_frames + bounce_frames + settle_frames;

        for f in 0..total {
            let mut grid: Vec<Vec<(char, ColorPair)>> =
                vec![vec![(' ', ColorPair::default()); width]; height];

            for (i, ch) in chars.iter().enumerate() {
                let col = (ch.input_coord.column - 1).max(0) as usize;
                let dest_row = (ch.input_coord.row - 1).max(0) as usize;
                let col = col.min(width.saturating_sub(1));
                let dest_row = dest_row.min(height.saturating_sub(1));

                let delay = (i * 3 / n.max(1)) as usize;
                let local = f.saturating_sub(delay);

                let (row, pair) = if local < drop_frames {
                    let t = local as f64 / drop_frames.max(1) as f64;
                    let start = 0i32;
                    let end = dest_row as i32;
                    let y = start + ((end - start) as f64 * t * t).round() as i32;
                    let y = y.clamp(0, height as i32 - 1) as usize;
                    let hue_t = (i as f64 / n as f64 + t * 0.4) % 1.0;
                    let c = gradient_at(&ball_colors, hue_t);
                    (y, ColorPair::fg(c))
                } else if local < drop_frames + bounce_frames {
                    let bt = (local - drop_frames) as f64 / bounce_frames as f64;
                    let bounce = ((1.0 - bt) * 2.0 * std::f64::consts::PI).sin().abs();
                    let lift = (bounce * (height as f64 * 0.25)).round() as i32;
                    let y = (dest_row as i32 - lift).clamp(0, height as i32 - 1) as usize;
                    let c = gradient_at(&ball_colors, (i as f64 / n as f64 + bt) % 1.0);
                    (y, ColorPair::fg(c))
                } else {
                    let st = ((local - drop_frames - bounce_frames) as f64
                        / settle_frames.max(1) as f64)
                        .clamp(0.0, 1.0);
                    let c = gradient_at(&settle_colors, st);
                    (dest_row, ColorPair::fg(c))
                };

                let symbol = ch.input_symbol.chars().next().unwrap_or(' ');
                if symbol != ' ' {
                    grid[row][col] = (symbol, pair);
                } else if local >= drop_frames + bounce_frames {
                    grid[row][col] = (symbol, pair);
                }
            }

            let mut out = String::new();
            for (ri, row) in grid.iter().enumerate() {
                for (ch, pair) in row {
                    if *ch == ' ' && pair.fg.is_none() {
                        out.push(' ');
                    } else {
                        out.push_str(&color_pair_sgr(*pair));
                        out.push(*ch);
                        out.push_str("\x1b[0m");
                    }
                }
                if ri + 1 < height {
                    out.push('\n');
                }
            }
            if !out.ends_with('\n') {
                out.push('\n');
            }
            frames.push(out);
        }

        frames
    }
}
