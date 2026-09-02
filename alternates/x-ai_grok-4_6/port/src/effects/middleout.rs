use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::geometry::Coord;
use crate::utils::graphics::{Color, ColorPair};

pub struct Middleout;

impl Middleout {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(pair: ColorPair, ch: &str) -> String {
    let mut out = String::new();
    if let Some(fg) = pair.fg {
        let r = ((fg.rgb >> 16) & 0xff) as u8;
        let g = ((fg.rgb >> 8) & 0xff) as u8;
        let b = (fg.rgb & 0xff) as u8;
        out.push_str(&format!("\x1b[38;2;{r};{g};{b}m"));
    }
    if let Some(bg) = pair.bg {
        let r = ((bg.rgb >> 16) & 0xff) as u8;
        let g = ((bg.rgb >> 8) & 0xff) as u8;
        let b = (bg.rgb & 0xff) as u8;
        out.push_str(&format!("\x1b[48;2;{r};{g};{b}m"));
    }
    out.push_str(ch);
    out.push_str("\x1b[0m");
    out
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

impl Effect for Middleout {
    fn name(&self) -> &str {
        "middleout"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec!["\x1b[38;2;255;255;255m \x1b[0m\n".to_string()];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let center = Coord::new((max_col + 1) / 2, (max_row + 1) / 2);

        let max_dist = chars
            .iter()
            .map(|c| c.input_coord.manhattan(center))
            .max()
            .unwrap_or(0)
            .max(1);

        let inner = Color::from_hex("00d4ff");
        let outer = Color::from_hex("ff6b35");
        let settled = Color::from_hex("e0e0e0");
        let spark = Color::from_hex("fff200");

        let n_expand = (max_dist + 2) as usize;
        let n_hold = 4usize;
        let mut frames = Vec::with_capacity(n_expand + n_hold);

        for wave in 0..=max_dist {
            let mut grid: Vec<Vec<String>> = (0..max_row as usize)
                .map(|_| vec![" ".to_string(); max_col as usize])
                .collect();

            for ch in chars {
                let d = ch.input_coord.manhattan(center);
                if d > wave {
                    continue;
                }
                let t = d as f32 / max_dist as f32;
                let pair = if d == wave {
                    ColorPair::fg(spark)
                } else {
                    ColorPair::fg(lerp_color(inner, outer, t))
                };
                let r = (ch.input_coord.row - 1) as usize;
                let c = (ch.input_coord.column - 1) as usize;
                if r < grid.len() && c < grid[r].len() {
                    grid[r][c] = sgr(pair, &ch.input_symbol);
                }
            }

            let mut frame = String::new();
            for row in grid {
                for cell in row {
                    frame.push_str(&cell);
                }
                frame.push('\n');
            }
            frames.push(frame);
        }

        let mut final_grid: Vec<Vec<String>> = (0..max_row as usize)
            .map(|_| vec![" ".to_string(); max_col as usize])
            .collect();
        for ch in chars {
            let r = (ch.input_coord.row - 1) as usize;
            let c = (ch.input_coord.column - 1) as usize;
            if r < final_grid.len() && c < final_grid[r].len() {
                final_grid[r][c] = sgr(ColorPair::fg(settled), &ch.input_symbol);
            }
        }
        let mut settled_frame = String::new();
        for row in final_grid {
            for cell in row {
                settled_frame.push_str(&cell);
            }
            settled_frame.push('\n');
        }
        for _ in 0..n_hold {
            frames.push(settled_frame.clone());
        }

        frames
    }
}
