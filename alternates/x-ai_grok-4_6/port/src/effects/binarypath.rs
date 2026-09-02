use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair};

pub struct Binarypath;

impl Binarypath {
    pub fn new() -> Self {
        Self
    }
}

fn sgr_fg(rgb: u32) -> String {
    let r = ((rgb >> 16) & 0xff) as u8;
    let g = ((rgb >> 8) & 0xff) as u8;
    let b = (rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m")
}

fn lerp_u8(a: u8, b: u8, t: f64) -> u8 {
    (a as f64 + (b as f64 - a as f64) * t).round() as u8
}

fn lerp_color(a: Color, b: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ar = ((a.rgb >> 16) & 0xff) as u8;
    let ag = ((a.rgb >> 8) & 0xff) as u8;
    let ab = (a.rgb & 0xff) as u8;
    let br = ((b.rgb >> 16) & 0xff) as u8;
    let bg = ((b.rgb >> 8) & 0xff) as u8;
    let bb = (b.rgb & 0xff) as u8;
    let r = lerp_u8(ar, br, t) as u32;
    let g = lerp_u8(ag, bg, t) as u32;
    let bch = lerp_u8(ab, bb, t) as u32;
    Color::new((r << 16) | (g << 8) | bch)
}

fn style_char(ch: &str, pair: ColorPair) -> String {
    let mut out = String::new();
    if let Some(fg) = pair.fg {
        out.push_str(&sgr_fg(fg.rgb));
    }
    out.push_str(ch);
    out.push_str("\x1b[0m");
    out
}

impl Effect for Binarypath {
    fn name(&self) -> &str {
        "binarypath"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let mut terminal = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<_> = terminal.get_characters().to_vec();
        if chars.is_empty() {
            return vec![format!("\x1b[38;2;0;255;65m \x1b[0m")];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let width = max_col.max(1) as usize;
        let height = max_row.max(1) as usize;

        let green = Color::from_hex("#00ff41");
        let dim_green = Color::from_hex("#003b00");
        let cyan = Color::from_hex("#00d4ff");
        let white = Color::from_hex("#e8ffe8");

        let n = chars.len();
        let travel = (width.max(height) + 8).max(12);
        let settle = 8usize;
        let hold = 6usize;
        let total = travel + settle + hold;

        let mut out_frames = Vec::with_capacity(total);

        for t in 0..total {
            let mut grid: Vec<Vec<String>> = (0..height)
                .map(|_| vec![" ".to_string(); width])
                .collect();

            for (i, ch) in chars.iter().enumerate() {
                let col = ch.input_coord.column.max(1) as usize;
                let row = ch.input_coord.row.max(1) as usize;
                if row == 0 || col == 0 || row > height || col > width {
                    continue;
                }
                let delay = (i * 3) % (travel / 2 + 1);
                let local = t.saturating_sub(delay);

                let (sym, color) = if local < travel {
                    let prog = local as f64 / travel as f64;
                    let bits = if ((i + local) % 2) == 0 { "0" } else { "1" };
                    let c = lerp_color(dim_green, green, prog);
                    (bits.to_string(), ColorPair::fg(c))
                } else if local < travel + settle {
                    let p = (local - travel) as f64 / settle as f64;
                    let c = lerp_color(cyan, white, p);
                    (ch.input_symbol.clone(), ColorPair::fg(c))
                } else {
                    (ch.input_symbol.clone(), ColorPair::fg(white))
                };

                grid[row - 1][col - 1] = style_char(&sym, color);
            }

            let mut frame = String::new();
            for (ri, line) in grid.iter().enumerate() {
                for cell in line {
                    frame.push_str(cell);
                }
                if ri + 1 < height {
                    frame.push('\n');
                }
            }
            out_frames.push(frame);
        }

        let _ = terminal.get_characters_mut();
        out_frames
    }
}
