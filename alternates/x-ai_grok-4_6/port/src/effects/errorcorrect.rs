use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::Color;

pub struct Errorcorrect;

impl Errorcorrect {
    pub fn new() -> Self {
        Self
    }
}

fn sgr_fg(rgb: u32) -> String {
    let r = (rgb >> 16) & 0xff;
    let g = (rgb >> 8) & 0xff;
    let b = rgb & 0xff;
    format!("\x1b[38;2;{r};{g};{b}m")
}

impl Effect for Errorcorrect {
    fn name(&self) -> &str {
        "errorcorrect"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<(i32, i32, String)> = term
            .get_characters()
            .iter()
            .map(|c| (c.input_coord.column, c.input_coord.row, c.input_symbol.clone()))
            .collect();

        let max_col = chars.iter().map(|(c, _, _)| *c).max().unwrap_or(1);
        let max_row = chars.iter().map(|(_, r, _)| *r).max().unwrap_or(1);

        let error_color = Color::from_hex("bb0000");
        let correct_color = Color::from_hex("00bb00");
        let scan_color = Color::from_hex("ffffff");
        let final_color = Color::from_hex("8A008A");
        let reset = "\x1b[0m";

        let n = chars.len().max(1);
        let scan_frames = (max_row as usize).saturating_mul(2).max(8) + 4;
        let flip_frames = n.min(24) + 8;
        let settle = 6usize;
        let total = scan_frames + flip_frames + settle;

        let mut out = Vec::with_capacity(total);
        for f in 0..total {
            let mut grid: Vec<Vec<String>> =
                vec![vec![" ".to_string(); max_col as usize]; max_row as usize];

            let scan_row = if f < scan_frames {
                ((f as i32) % (max_row.max(1))) + 1
            } else {
                -1
            };
            let revealed = if f < scan_frames {
                0
            } else {
                ((f - scan_frames) * n) / flip_frames.max(1)
            };

            for (i, (col, row, sym)) in chars.iter().enumerate() {
                let cidx = (*col as usize).saturating_sub(1);
                let ridx = (*row as usize).saturating_sub(1);
                if ridx >= grid.len() || cidx >= grid[0].len() {
                    continue;
                }
                let rgb = if *row == scan_row {
                    scan_color.rgb
                } else if f < scan_frames {
                    error_color.rgb
                } else if i < revealed {
                    if f >= scan_frames + flip_frames {
                        final_color.rgb
                    } else {
                        correct_color.rgb
                    }
                } else {
                    error_color.rgb
                };
                let glyph = if f < scan_frames && i % 3 == (f % 3) {
                    match (i + f) % 5 {
                        0 => "#".to_string(),
                        1 => "%".to_string(),
                        2 => "&".to_string(),
                        3 => "*".to_string(),
                        _ => "?".to_string(),
                    }
                } else {
                    sym.clone()
                };
                grid[ridx][cidx] = format!("{}{}{}", sgr_fg(rgb), glyph, reset);
            }

            let mut frame = String::new();
            for (ri, row) in grid.iter().enumerate() {
                if ri > 0 {
                    frame.push('\n');
                }
                for cell in row {
                    frame.push_str(cell);
                }
            }
            frame.push('\n');
            out.push(frame);
        }
        out
    }
}
