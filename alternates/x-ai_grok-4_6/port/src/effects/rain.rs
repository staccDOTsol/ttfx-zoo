use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair};

pub struct Rain;

impl Rain {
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

impl Effect for Rain {
    fn name(&self) -> &str {
        "rain"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec!["\x1b[36m \x1b[0m".to_string()];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let width = max_col.max(1) as usize;
        let height = max_row.max(1) as usize;

        let rain_colors = [
            Color::from_hex("003366"),
            Color::from_hex("0066aa"),
            Color::from_hex("3399cc"),
            Color::from_hex("66ccff"),
            Color::from_hex("aaddff"),
            Color::from_hex("ffffff"),
        ];
        let settled = Color::from_hex("88ccee");

        let n_drop_frames = (height as i32 + 8).max(12) as usize;
        let mut out = Vec::with_capacity(n_drop_frames + 4);

        for t in 0..n_drop_frames {
            let mut grid: Vec<Vec<(char, Color)>> =
                vec![vec![(' ', rain_colors[0]); width]; height];

            for ch in chars {
                if ch.input_symbol.trim().is_empty() {
                    continue;
                }
                let target_r = ch.input_coord.row;
                let col = ch.input_coord.column;
                if col < 1 || target_r < 1 {
                    continue;
                }
                let delay = ((ch.character_id as i32).wrapping_mul(17) % 7) as i32;
                let fall = (t as i32) - delay;
                if fall < 0 {
                    continue;
                }
                let y = 1 + fall;
                let glyph = ch.input_symbol.chars().next().unwrap_or(' ');
                if y >= target_r {
                    let ci = (col as usize).saturating_sub(1);
                    let ri = (target_r as usize).saturating_sub(1);
                    if ri < height && ci < width {
                        grid[ri][ci] = (glyph, settled);
                    }
                } else {
                    let ci = (col as usize).saturating_sub(1);
                    let ri = (y as usize).saturating_sub(1);
                    if ri < height && ci < width {
                        let trail = (fall as usize) % rain_colors.len();
                        grid[ri][ci] = (glyph, rain_colors[trail]);
                    }
                }
            }

            let mut frame = String::new();
            for row in &grid {
                for &(g, colr) in row {
                    frame.push_str(&sgr_fg(colr));
                    frame.push(g);
                    frame.push_str("\x1b[0m");
                }
                frame.push('\n');
            }
            let _ = ColorPair::fg(settled);
            out.push(frame);
        }

        // hold final settled text
        if let Some(last) = out.last().cloned() {
            out.push(last);
        }
        out
    }
}
