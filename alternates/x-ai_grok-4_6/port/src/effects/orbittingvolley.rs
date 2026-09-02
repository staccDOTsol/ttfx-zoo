use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::geometry::Coord;
use crate::utils::graphics::{Color, ColorPair};

pub struct Orbittingvolley;

impl Orbittingvolley {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(pair: ColorPair, ch: char) -> String {
    let mut s = String::new();
    if let Some(fg) = pair.fg {
        let r = ((fg.rgb >> 16) & 0xff) as u8;
        let g = ((fg.rgb >> 8) & 0xff) as u8;
        let b = (fg.rgb & 0xff) as u8;
        s.push_str(&format!("\x1b[38;2;{r};{g};{b}m"));
    }
    if let Some(bg) = pair.bg {
        let r = ((bg.rgb >> 16) & 0xff) as u8;
        let g = ((bg.rgb >> 8) & 0xff) as u8;
        let b = (bg.rgb & 0xff) as u8;
        s.push_str(&format!("\x1b[48;2;{r};{g};{b}m"));
    }
    s.push(ch);
    s.push_str("\x1b[0m");
    s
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

impl Effect for Orbittingvolley {
    fn name(&self) -> &str {
        "orbittingvolley"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let canvas = term.canvas.clone();
        let chars: Vec<_> = term.get_characters().to_vec();
        if chars.is_empty() {
            return vec!["\x1b[38;2;255;255;255m \x1b[0m\n".to_string()];
        }

        let w = canvas.right.max(1);
        let h = canvas.top.max(1);
        let cx = (canvas.left + canvas.right) as f64 / 2.0;
        let cy = (canvas.bottom + canvas.top) as f64 / 2.0;
        let rx = (w as f64 / 2.0).max(2.0);
        let ry = (h as f64 / 2.0).max(2.0);

        let c_orbit = Color::from_hex("#88c0d0");
        let c_trail = Color::from_hex("#5e81ac");
        let c_final = Color::from_hex("#eceff4");
        let c_volley = Color::from_hex("#bf616a");

        let n = chars.len();
        let orbit_frames = 36usize;
        let volley_frames = 24usize;
        let settle_frames = 12usize;
        let total = orbit_frames + volley_frames + settle_frames;

        let mut out = Vec::with_capacity(total);

        for f in 0..total {
            let mut grid: Vec<Vec<Option<(char, ColorPair)>>> =
                vec![vec![None; w as usize]; h as usize];

            for (i, ch) in chars.iter().enumerate() {
                let dest = ch.input_coord;
                let phase = (i as f64) / (n.max(1) as f64) * std::f64::consts::TAU;
                let t_orbit = f as f64 / orbit_frames.max(1) as f64;
                let (col, row, pair) = if f < orbit_frames {
                    let ang = phase + t_orbit * std::f64::consts::TAU * 1.5;
                    let col = (cx + rx * 0.85 * ang.cos()).round() as i32;
                    let row = (cy + ry * 0.85 * ang.sin()).round() as i32;
                    let pulse = 0.5 + 0.5 * ((ang + phase).sin());
                    let c = lerp_color(c_trail, c_orbit, pulse);
                    (col, row, ColorPair::fg(c))
                } else if f < orbit_frames + volley_frames {
                    let vf = (f - orbit_frames) as f64 / volley_frames as f64;
                    let ang = phase + std::f64::consts::TAU * 1.5;
                    let ox = cx + rx * 0.85 * ang.cos();
                    let oy = cy + ry * 0.85 * ang.sin();
                    let col = (ox + (dest.column as f64 - ox) * vf).round() as i32;
                    let row = (oy + (dest.row as f64 - oy) * vf).round() as i32;
                    let c = lerp_color(c_volley, c_final, vf);
                    (col, row, ColorPair::fg(c))
                } else {
                    (dest.column, dest.row, ColorPair::fg(c_final))
                };

                let cc = col.clamp(canvas.left, canvas.right);
                let rr = row.clamp(canvas.bottom, canvas.top);
                let gi = (rr - canvas.bottom) as usize;
                let gj = (cc - canvas.left) as usize;
                if gi < grid.len() && gj < grid[0].len() {
                    let symbol = ch
                        .input_symbol
                        .chars()
                        .next()
                        .unwrap_or(' ');
                    grid[gi][gj] = Some((symbol, pair));
                }
            }

            let mut frame = String::new();
            for row in grid.iter().rev() {
                for cell in row {
                    match cell {
                        Some((c, p)) => frame.push_str(&sgr(*p, *c)),
                        None => frame.push_str(&sgr(ColorPair::fg(Color::from_hex("#2e3440")), ' ')),
                    }
                }
                frame.push('\n');
            }
            out.push(frame);
        }

        out
    }
}
