use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::geometry::Coord;
use crate::utils::graphics::{Color, ColorPair, Gradient};

pub struct Blackhole;

impl Blackhole {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Blackhole {
    fn default() -> Self {
        Self::new()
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

fn gradient_at(g: &Gradient, t: f64) -> Color {
    if g.stops.is_empty() {
        return Color::from_hex("ffffff");
    }
    if g.stops.len() == 1 {
        return g.stops[0];
    }
    let t = t.clamp(0.0, 1.0);
    let n = (g.stops.len() - 1) as f64;
    let x = t * n;
    let i = (x.floor() as usize).min(g.stops.len() - 2);
    let f = x - i as f64;
    lerp_color(g.stops[i], g.stops[i + 1], f)
}

fn pair_sgr(p: ColorPair) -> String {
    match p.fg {
        Some(c) => sgr_fg(c),
        None => "\x1b[38;2;255;255;255m".to_string(),
    }
}

impl Effect for Blackhole {
    fn name(&self) -> &str {
        "blackhole"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<_> = term.get_characters().to_vec();
        if chars.is_empty() {
            return vec!["\x1b[38;2;128;128;128m \x1b[0m\n".to_string()];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let center = Coord::new((max_col + 1) / 2, (max_row + 1) / 2);

        let star_grad = Gradient::new(
            vec![
                Color::from_hex("ffffff"),
                Color::from_hex("aaaaaa"),
                Color::from_hex("555555"),
                Color::from_hex("222222"),
            ],
            8,
        );
        let hole_grad = Gradient::new(
            vec![
                Color::from_hex("ffffff"),
                Color::from_hex("ffaa00"),
                Color::from_hex("ff5500"),
                Color::from_hex("880000"),
                Color::from_hex("220011"),
            ],
            12,
        );
        let final_grad = Gradient::new(
            vec![
                Color::from_hex("8A008A"),
                Color::from_hex("00D1FF"),
                Color::from_hex("FFFFFF"),
            ],
            12,
        );

        let n = chars.len().max(1);
        let collapse_frames = 24usize;
        let hold_frames = 8usize;
        let expand_frames = 28usize;
        let total = collapse_frames + hold_frames + expand_frames;

        let mut out = Vec::with_capacity(total);
        for f in 0..total {
            let mut grid: Vec<Vec<Option<(String, ColorPair)>>> =
                vec![vec![None; (max_col as usize) + 1]; (max_row as usize) + 1];

            let phase = if f < collapse_frames {
                0
            } else if f < collapse_frames + hold_frames {
                1
            } else {
                2
            };

            for (i, ch) in chars.iter().enumerate() {
                let dx = ch.input_coord.column - center.column;
                let dy = ch.input_coord.row - center.row;
                let dist = ((dx * dx + dy * dy) as f64).sqrt();
                let ang0 = (dy as f64).atan2(dx as f64);

                let (col, row, pair, vis) = match phase {
                    0 => {
                        let t = f as f64 / collapse_frames as f64;
                        let spin = t * 6.28318 * 1.5;
                        let r = dist * (1.0 - t);
                        let ang = ang0 + spin;
                        let cc = (center.column as f64 + r * ang.cos()).round() as i32;
                        let rr = (center.row as f64 + r * ang.sin()).round() as i32;
                        let c = gradient_at(&star_grad, t);
                        (cc, rr, ColorPair::fg(c), true)
                    }
                    1 => {
                        let t = (f - collapse_frames) as f64 / hold_frames.max(1) as f64;
                        let c = gradient_at(&hole_grad, t);
                        let pulse = if (i + f) % 3 == 0 { '*' } else { '●' };
                        (
                            center.column,
                            center.row,
                            ColorPair::fg(c),
                            i == (f % n),
                        )
                    }
                    _ => {
                        let t = (f - collapse_frames - hold_frames) as f64
                            / expand_frames as f64;
                        let spin = (1.0 - t) * 6.28318;
                        let r = dist * t;
                        let ang = ang0 - spin;
                        let cc = (center.column as f64 + r * ang.cos()).round() as i32;
                        let rr = (center.row as f64 + r * ang.sin()).round() as i32;
                        let c = gradient_at(&final_grad, t);
                        (cc, rr, ColorPair::fg(c), true)
                    }
                };

                let _ = vis;
                if col >= 1 && row >= 1 && (row as usize) < grid.len() && (col as usize) < grid[0].len()
                {
                    let sym = if phase == 1 {
                        if i == (f % n) {
                            "●".to_string()
                        } else {
                            continue;
                        }
                    } else if phase == 0 {
                        if f > collapse_frames / 2 {
                            "*".to_string()
                        } else {
                            ch.input_symbol.clone()
                        }
                    } else {
                        ch.input_symbol.clone()
                    };
                    grid[row as usize][col as usize] = Some((sym, pair));
                }
            }

            let mut frame = String::new();
            for r in 1..=max_row {
                for c in 1..=max_col {
                    if let Some((sym, pair)) = &grid[r as usize][c as usize] {
                        frame.push_str(&pair_sgr(*pair));
                        frame.push_str(sym);
                        frame.push_str("\x1b[0m");
                    } else {
                        frame.push(' ');
                    }
                }
                frame.push('\n');
            }
            out.push(frame);
        }
        out
    }
}
