use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair};

pub struct Pour;

impl Pour {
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
    let r = (ar + (br - ar) * t) as u32;
    let g = (ag + (bg - ag) * t) as u32;
    let bl = (ab + (bb - ab) * t) as u32;
    Color::new((r << 16) | (g << 8) | bl)
}

impl Effect for Pour {
    fn name(&self) -> &str {
        "pour"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec![format!("\x1b[36mNo Input.\x1b[0m\n")];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let width = max_col.max(1) as usize;
        let height = max_row.max(1) as usize;

        let c_start = Color::from_hex("#00d4ff");
        let c_end = Color::from_hex("#0044aa");
        let drip = Color::from_hex("#88ffff");

        let pour_steps = height + 4;
        let mut out = Vec::new();

        // Characters pour downward from above the canvas into their final rows,
        // column by column with a slight delay so the fill reads as a pour.
        for step in 0..=pour_steps + width {
            let mut grid: Vec<Vec<Option<(String, ColorPair)>>> =
                vec![vec![None; width]; height];

            for ch in chars {
                if ch.input_symbol.trim().is_empty() && ch.input_symbol != " " {
                    continue;
                }
                let col = ch.input_coord.column;
                let row = ch.input_coord.row;
                let col_delay = (col as usize).saturating_sub(1) / 2;
                let progress = step.saturating_sub(col_delay) as i32;
                let start_row = 0;
                let dest = row;
                let current = start_row + progress.min(dest);
                if current < 1 {
                    continue;
                }
                let r_i = (current as usize).saturating_sub(1);
                let c_i = (col as usize).saturating_sub(1);
                if r_i >= height || c_i >= width {
                    continue;
                }
                let t = if height <= 1 {
                    0.5
                } else {
                    (row as f64 - 1.0) / (height as f64 - 1.0)
                };
                let mut color = lerp_color(c_start, c_end, t);
                let arrived = current >= dest;
                if !arrived {
                    color = drip;
                }
                grid[r_i][c_i] = Some((
                    ch.input_symbol.clone(),
                    ColorPair::fg(color),
                ));
            }

            let mut frame = String::new();
            for r in 0..height {
                for c in 0..width {
                    match &grid[r][c] {
                        Some((sym, pair)) => {
                            if let Some(fg) = pair.fg {
                                frame.push_str(&sgr_fg(fg));
                            }
                            frame.push_str(sym);
                            frame.push_str("\x1b[0m");
                        }
                        None => frame.push(' '),
                    }
                }
                frame.push('\n');
            }
            out.push(frame);
        }

        // Hold the fully poured, gradient-colored text.
        let mut hold = String::new();
        let mut grid: Vec<Vec<Option<(String, Color)>>> = vec![vec![None; width]; height];
        for ch in chars {
            let r_i = (ch.input_coord.row as usize).saturating_sub(1);
            let c_i = (ch.input_coord.column as usize).saturating_sub(1);
            if r_i < height && c_i < width {
                let t = if height <= 1 {
                    0.5
                } else {
                    r_i as f64 / (height as f64 - 1.0).max(1.0)
                };
                grid[r_i][c_i] = Some((ch.input_symbol.clone(), lerp_color(c_start, c_end, t)));
            }
        }
        for r in 0..height {
            for c in 0..width {
                match &grid[r][c] {
                    Some((sym, col)) => {
                        hold.push_str(&sgr_fg(*col));
                        hold.push_str(sym);
                        hold.push_str("\x1b[0m");
                    }
                    None => hold.push(' '),
                }
            }
            hold.push('\n');
        }
        out.push(hold);
        out
    }
}
