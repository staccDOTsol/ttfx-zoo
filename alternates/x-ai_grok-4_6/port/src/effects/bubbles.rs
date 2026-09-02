use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::geometry::Coord;
use crate::utils::graphics::{Color, ColorPair, Gradient};

pub struct Bubbles;

impl Bubbles {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Bubbles {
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

fn gradient_at(g: &Gradient, t: f64) -> Color {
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
    let local = x - i as f64;
    lerp_color(g.stops[i], g.stops[i + 1], local)
}

fn sample_palette(idx: usize) -> Color {
    let stops = vec![
        Color::from_hex("00d4ff"),
        Color::from_hex("7b2cbf"),
        Color::from_hex("ff6b9d"),
        Color::from_hex("4cc9f0"),
        Color::from_hex("80ffdb"),
        Color::from_hex("f72585"),
    ];
    let g = Gradient::new(stops, 24);
    gradient_at(&g, (idx % 24) as f64 / 23.0)
}

struct Cell {
    ch: char,
    coord: Coord,
    color: Color,
}

impl Effect for Bubbles {
    fn name(&self) -> &str {
        "bubbles"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let canvas = &term.canvas;
        let width = (canvas.right - canvas.left + 1).max(1) as usize;
        let height = (canvas.top - canvas.bottom + 1).max(1) as usize;

        let chars: Vec<Cell> = term
            .get_characters()
            .iter()
            .filter(|c| c.input_symbol != " ")
            .enumerate()
            .map(|(i, c)| Cell {
                ch: c.input_symbol.chars().next().unwrap_or(' '),
                coord: c.input_coord,
                color: sample_palette(i),
            })
            .collect();

        if chars.is_empty() {
            return vec![format!("\x1b[38;2;80;200;255m \x1b[0m\n")];
        }

        let bubble_size = 5i32;
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut used = vec![false; chars.len()];
        for i in 0..chars.len() {
            if used[i] {
                continue;
            }
            let mut group = vec![i];
            used[i] = true;
            let origin = chars[i].coord;
            for j in 0..chars.len() {
                if used[j] {
                    continue;
                }
                if origin.manhattan(chars[j].coord) <= bubble_size {
                    used[j] = true;
                    group.push(j);
                }
            }
            groups.push(group);
        }

        let mut frames = Vec::new();
        let n_groups = groups.len().max(1);
        let rise_frames = 18usize;
        let settle = 8usize;
        let total = n_groups * 4 + rise_frames + settle;

        for t in 0..total {
            let mut grid: Vec<Vec<Option<(char, Color)>>> = vec![vec![None; width]; height];

            let phase = t as f64 / total.max(1) as f64;
            for (gi, group) in groups.iter().enumerate() {
                let start = gi * 3;
                if t < start {
                    continue;
                }
                let local = t.saturating_sub(start);
                let rise = (local as f64 / rise_frames as f64).min(1.0);
                let bob = ((t as f64 * 0.35 + gi as f64) * 0.8).sin() * (1.0 - rise) * 2.0;
                let dy = ((1.0 - rise) * (canvas.top as f64 * 0.6) + bob).round() as i32;

                for &idx in group {
                    let c = &chars[idx];
                    let col = c.coord.column - canvas.left;
                    let row = c.coord.row - canvas.bottom + dy;
                    if col < 0 || row < 0 {
                        continue;
                    }
                    let cu = col as usize;
                    let ru = row as usize;
                    if ru < height && cu < width {
                        let pulse = 0.5 + 0.5 * ((t as f64 * 0.2 + idx as f64 * 0.1).sin());
                        let colr = lerp_color(c.color, Color::from_hex("ffffff"), pulse * 0.25 * (1.0 - phase));
                        grid[ru][cu] = Some((c.ch, colr));
                    }
                }
            }

            if t >= total.saturating_sub(settle) {
                for c in &chars {
                    let col = (c.coord.column - canvas.left) as usize;
                    let row = (c.coord.row - canvas.bottom) as usize;
                    if row < height && col < width {
                        grid[row][col] = Some((c.ch, c.color));
                    }
                }
            }

            let mut out = String::new();
            for row in grid.iter().rev() {
                for cell in row {
                    match cell {
                        Some((ch, color)) => {
                            let _ = ColorPair::fg(*color);
                            out.push_str(&sgr_fg(*color));
                            out.push(*ch);
                            out.push_str("\x1b[0m");
                        }
                        None => out.push(' '),
                    }
                }
                out.push('\n');
            }
            frames.push(out);
        }

        frames
    }
}
