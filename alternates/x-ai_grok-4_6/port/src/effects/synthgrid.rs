use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair};

pub struct Synthgrid;

impl Synthgrid {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(c: Color, ch: char) -> String {
    let r = ((c.rgb >> 16) & 0xff) as u8;
    let g = ((c.rgb >> 8) & 0xff) as u8;
    let b = (c.rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m{ch}\x1b[0m")
}

impl Effect for Synthgrid {
    fn name(&self) -> &str {
        "synthgrid"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec!["\x1b[38;2;255;0;255m \x1b[0m".to_string()];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);

        let stops = [
            Color::from_hex("ff00ff"),
            Color::from_hex("00ffff"),
            Color::from_hex("7b2cbf"),
            Color::from_hex("ff6d00"),
            Color::from_hex("4361ee"),
        ];
        let grid_sym = ['┼', '─', '│', '░', '▒'];

        let mut frames: Vec<String> = Vec::new();
        let n_grid = 12u32;
        for t in 0..n_grid {
            let mut lines: Vec<String> = (0..max_row).map(|_| String::new()).collect();
            for r in 1..=max_row {
                let mut line = String::new();
                for c in 1..=max_col {
                    let pulse = ((t as i32 + r + c) as usize) % stops.len();
                    let col = stops[pulse];
                    let ch = grid_sym[((t as i32 + r * 3 + c) as usize) % grid_sym.len()];
                    line.push_str(&sgr(col, ch));
                }
                lines[(r - 1) as usize] = line;
            }
            frames.push(lines.join("\n") + "\n");
        }

        let n_reveal = 16u32;
        for t in 0..=n_reveal {
            let mut grid: Vec<Vec<String>> = (0..max_row)
                .map(|_| (0..max_col).map(|_| " ".to_string()).collect())
                .collect();
            for ch in chars {
                let r = (ch.input_coord.row - 1) as usize;
                let c = (ch.input_coord.column - 1) as usize;
                if r >= grid.len() || c >= grid[r].len() {
                    continue;
                }
                let dist = ch.input_coord.column + ch.input_coord.row;
                let thresh = (t as i32 * (max_col + max_row)) / n_reveal as i32;
                let pulse = ((t as i32 + ch.input_coord.row + ch.input_coord.column) as usize)
                    % stops.len();
                let color = stops[pulse];
                let pair = ColorPair::fg(color);
                let _ = pair;
                let glyph = ch.input_symbol.chars().next().unwrap_or(' ');
                if dist <= thresh {
                    grid[r][c] = sgr(color, glyph);
                } else {
                    let gch = grid_sym[((t as usize) + r + c) % grid_sym.len()];
                    grid[r][c] = sgr(stops[(pulse + 1) % stops.len()], gch);
                }
            }
            let mut out = String::new();
            for row in &grid {
                for cell in row {
                    out.push_str(cell);
                }
                out.push('\n');
            }
            frames.push(out);
        }

        frames
    }
}
