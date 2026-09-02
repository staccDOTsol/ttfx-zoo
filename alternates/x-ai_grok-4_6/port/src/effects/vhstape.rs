use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::Color;

pub struct Vhstape;

impl Vhstape {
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

impl Effect for Vhstape {
    fn name(&self) -> &str {
        "vhstape"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec!["\x1b[38;2;180;180;180mNo Input.\x1b[0m".to_string()];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);

        let snow = Color::from_hex("aaaaaa");
        let tracking = Color::from_hex("ffffff");
        let glitch_a = Color::from_hex("00ffff");
        let glitch_b = Color::from_hex("ff00ff");
        let tape = Color::from_hex("c8c8c8");
        let dim = Color::from_hex("555555");

        let n_frames = 36usize;
        let mut out = Vec::with_capacity(n_frames);

        for f in 0..n_frames {
            let snow_row = ((f as i32 * 3) % (max_row + 2)).max(1);
            let track_shift = ((f as i32 / 2) % 5) - 2;
            let glitch_on = f % 7 == 0 || f % 11 == 3;

            let mut grid: Vec<Vec<String>> = (0..max_row as usize)
                .map(|_| vec![" ".to_string(); max_col as usize])
                .collect();

            for ch in chars {
                let mut col = ch.input_coord.column;
                let row = ch.input_coord.row;
                if row == snow_row {
                    col += track_shift;
                }
                if col < 1 || col > max_col || row < 1 || row > max_row {
                    continue;
                }
                let r = (row - 1) as usize;
                let c = (col - 1) as usize;
                let color = if glitch_on && (ch.character_id as usize + f) % 13 == 0 {
                    if f % 2 == 0 {
                        glitch_a
                    } else {
                        glitch_b
                    }
                } else if row == snow_row {
                    tracking
                } else if (ch.character_id as usize + f * 3) % 17 == 0 {
                    snow
                } else if f > n_frames - 6 {
                    dim
                } else {
                    tape
                };
                let sym = if (ch.character_id as usize + f) % 23 == 0 && glitch_on {
                    if f % 2 == 0 { "░" } else { "▓" }
                } else {
                    ch.input_symbol.as_str()
                };
                grid[r][c] = format!("{}{}\x1b[0m", sgr_fg(color), sym);
            }

            let mut frame = String::new();
            for (i, line) in grid.iter().enumerate() {
                if i > 0 {
                    frame.push('\n');
                }
                frame.push_str(&line.join(""));
            }
            frame.push('\n');
            out.push(frame);
        }
        out
    }
}
