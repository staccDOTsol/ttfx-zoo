use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair};

pub struct Print;

impl Print {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(pair: ColorPair, ch: char) -> String {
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
    out.push(ch);
    out.push_str("\x1b[0m");
    out
}

impl Effect for Print {
    fn name(&self) -> &str {
        "print"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec!["\x1b[38;2;200;200;200m \x1b[0m\n".to_string()];
        }

        let width = term.canvas.text_right.max(1) as usize;
        let height = term.canvas.text_top.max(1) as usize;

        let print_head = Color::from_hex("#00e5ff");
        let printed = Color::from_hex("#b8f0ff");
        let dim = Color::from_hex("#3a5560");

        let mut frames = Vec::new();
        let n = chars.len();

        for reveal in 0..=n {
            let mut grid: Vec<Vec<String>> = vec![vec![" ".to_string(); width]; height];
            for (i, ch) in chars.iter().enumerate() {
                let col = (ch.input_coord.column - 1).max(0) as usize;
                let row = (ch.input_coord.row - 1).max(0) as usize;
                if row >= height || col >= width {
                    continue;
                }
                let c = ch.input_symbol.chars().next().unwrap_or(' ');
                let cell = if i < reveal {
                    sgr(ColorPair::fg(printed), c)
                } else if i == reveal {
                    sgr(ColorPair::fg(print_head), '█')
                } else {
                    sgr(ColorPair::fg(dim), ' ')
                };
                grid[row][col] = cell;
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

        frames
    }
}
