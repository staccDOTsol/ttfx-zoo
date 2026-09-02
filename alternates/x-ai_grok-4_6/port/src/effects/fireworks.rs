use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::geometry::Coord;
use crate::utils::graphics::{Color, ColorPair, Gradient};

pub struct Fireworks;

impl Fireworks {
    pub fn new() -> Self {
        Self
    }
}

fn sgr_fg(color: Color) -> String {
    let r = ((color.rgb >> 16) & 0xff) as u8;
    let g = ((color.rgb >> 8) & 0xff) as u8;
    let b = (color.rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m")
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ar = ((a.rgb >> 16) & 0xff) as f32;
    let ag = ((a.rgb >> 8) & 0xff) as f32;
    let ab = (a.rgb & 0xff) as f32;
    let br = ((b.rgb >> 16) & 0xff) as f32;
    let bg = ((b.rgb >> 8) & 0xff) as f32;
    let bb = (b.rgb & 0xff) as f32;
    let r = (ar + (br - ar) * t) as u32;
    let g = (ag + (bg - ag) * t) as u32;
    let bl = (ab + (bb - ab) * t) as u32;
    Color::new((r << 16) | (g << 8) | bl)
}

fn gradient_at(g: &Gradient, t: f32) -> Color {
    if g.stops.is_empty() {
        return Color::new(0xffffff);
    }
    if g.stops.len() == 1 {
        return g.stops[0];
    }
    let t = t.clamp(0.0, 1.0);
    let n = (g.stops.len() - 1) as f32;
    let x = t * n;
    let i = (x.floor() as usize).min(g.stops.len() - 2);
    let local = x - i as f32;
    lerp_color(g.stops[i], g.stops[i + 1], local)
}

fn paint_grid(
    width: usize,
    height: usize,
    cells: &[(usize, usize, char, Color)],
) -> String {
    let mut grid: Vec<Vec<Option<(char, Color)>>> = vec![vec![None; width]; height];
    for &(c, r, ch, col) in cells {
        if r < height && c < width {
            grid[r][c] = Some((ch, col));
        }
    }
    let mut out = String::new();
    for row in grid {
        for cell in row {
            match cell {
                Some((ch, col)) => {
                    out.push_str(&sgr_fg(col));
                    out.push(ch);
                    out.push_str("\x1b[0m");
                }
                None => out.push(' '),
            }
        }
        out.push('\n');
    }
    out
}

impl Effect for Fireworks {
    fn name(&self) -> &str {
        "fireworks"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<_> = term
            .get_characters()
            .iter()
            .filter(|c| c.input_symbol != " ")
            .cloned()
            .collect();
        if chars.is_empty() {
            return vec!["\x1b[38;2;255;200;80m \x1b[0m\n".to_string()];
        }

        let width = term.canvas.right.max(1) as usize;
        let height = term.canvas.top.max(1) as usize;

        let launch_grad = Gradient::new(
            vec![
                Color::from_hex("ffffff"),
                Color::from_hex("ffd700"),
                Color::from_hex("ff8c00"),
                Color::from_hex("ff4500"),
            ],
            12,
        );
        let burst_palette = [
            Color::from_hex("ff004d"),
            Color::from_hex("00e5ff"),
            Color::from_hex("ffe600"),
            Color::from_hex("7cff00"),
            Color::from_hex("ff66cc"),
            Color::from_hex("ffa500"),
            Color::from_hex("66a3ff"),
        ];
        let fade_to = Color::from_hex("1a0a2e");

        // Group characters into firework clusters (origin + shell fragments)
        let cluster_size = 8usize.max(chars.len() / 6).min(18);
        let mut clusters: Vec<Vec<usize>> = Vec::new();
        for (i, _) in chars.iter().enumerate() {
            if i % cluster_size == 0 {
                clusters.push(Vec::new());
            }
            clusters.last_mut().unwrap().push(i);
        }

        let launch_frames = 10u32;
        let explode_frames = 14u32;
        let settle_frames = 8u32;
        let per_cluster = launch_frames + explode_frames + settle_frames;
        let stagger = 6u32;
        let total = per_cluster + stagger * (clusters.len().saturating_sub(1) as u32) + 4;

        let mut frames = Vec::with_capacity(total as usize);
        for t in 0..total {
            let mut cells: Vec<(usize, usize, char, Color)> = Vec::new();
            for (ci, cluster) in clusters.iter().enumerate() {
                let start = ci as u32 * stagger;
                if t < start {
                    continue;
                }
                let local = t - start;
                let origin = chars[cluster[0]].input_coord;
                let launch_x = origin.column;
                let ground = height as i32;

                if local < launch_frames {
                    // rocket rising from bottom toward origin
                    let p = local as f32 / launch_frames as f32;
                    let y = ground - ((ground - origin.row) as f32 * p).round() as i32;
                    let col = gradient_at(&launch_grad, p);
                    let c = (launch_x - 1).max(0) as usize;
                    let r = (y - 1).max(0) as usize;
                    cells.push((c, r, '*', col));
                    if y + 1 <= ground {
                        let trail = gradient_at(&launch_grad, (p - 0.25).max(0.0));
                        cells.push((c, (y.max(0) as usize).min(height.saturating_sub(1)), '.', trail));
                    }
                } else if local < launch_frames + explode_frames {
                    let p = (local - launch_frames) as f32 / explode_frames as f32;
                    let burst_color = burst_palette[ci % burst_palette.len()];
                    for (k, &idx) in cluster.iter().enumerate() {
                        let ch = &chars[idx];
                        let dest = ch.input_coord;
                        // expand from origin toward destination then slightly overshoot then settle
                        let expand = if p < 0.7 { p / 0.7 } else { 1.0 };
                        let col_f = origin.column as f32
                            + (dest.column - origin.column) as f32 * expand;
                        let row_f = origin.row as f32 + (dest.row - origin.row) as f32 * expand;
                        let sparkle = ((t as usize + k * 3) % 5) != 0;
                        let symbol = if sparkle {
                            ch.input_symbol.chars().next().unwrap_or('*')
                        } else {
                            '+'
                        };
                        let col = lerp_color(burst_color, Color::from_hex("ffffff"), 1.0 - p * 0.6);
                        let c = (col_f.round() as i32 - 1).max(0) as usize;
                        let r = (row_f.round() as i32 - 1).max(0) as usize;
                        cells.push((c, r, symbol, col));
                    }
                } else if local < per_cluster {
                    let p = (local - launch_frames - explode_frames) as f32 / settle_frames as f32;
                    let burst_color = burst_palette[ci % burst_palette.len()];
                    for &idx in cluster {
                        let ch = &chars[idx];
                        let dest = ch.input_coord;
                        let col = lerp_color(burst_color, fade_to, p * 0.35);
                        let c = (dest.column - 1).max(0) as usize;
                        let r = (dest.row - 1).max(0) as usize;
                        let symbol = ch.input_symbol.chars().next().unwrap_or(' ');
                        cells.push((c, r, symbol, col));
                    }
                } else {
                    let burst_color = burst_palette[ci % burst_palette.len()];
                    for &idx in cluster {
                        let ch = &chars[idx];
                        let dest = ch.input_coord;
                        let col = lerp_color(burst_color, Color::from_hex("e8e8ff"), 0.35);
                        let c = (dest.column - 1).max(0) as usize;
                        let r = (dest.row - 1).max(0) as usize;
                        let symbol = ch.input_symbol.chars().next().unwrap_or(' ');
                        cells.push((c, r, symbol, col));
                    }
                }
            }
            // keep landed characters from earlier clusters visible
            frames.push(paint_grid(width, height, &cells));
        }

        // final hold: full text in festive colors
        let mut cells = Vec::new();
        for (i, ch) in chars.iter().enumerate() {
            let dest = ch.input_coord;
            let col = burst_palette[i % burst_palette.len()];
            let c = (dest.column - 1).max(0) as usize;
            let r = (dest.row - 1).max(0) as usize;
            let symbol = ch.input_symbol.chars().next().unwrap_or(' ');
            cells.push((c, r, symbol, col));
        }
        let last = paint_grid(width, height, &cells);
        frames.push(last.clone());
        frames.push(last);
        let _ = ColorPair::fg(Color::from_hex("ffd700"));
        let _ = Coord::new(1, 1);
        frames
    }
}
