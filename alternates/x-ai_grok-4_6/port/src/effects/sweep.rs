use super::Effect;
use crate::utils::graphics::Color;

pub struct Sweep;

impl Sweep {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(c: Color, ch: char) -> String {
    let r = ((c.rgb >> 16) & 0xff) as u8;
    let g = ((c.rgb >> 8) & 0xff) as u8;
    let b = (c.rgb & 0xff) as u8;
    if ch == ' ' {
        " ".to_string()
    } else {
        format!("\x1b[38;2;{r};{g};{b}m{ch}\x1b[0m")
    }
}

impl Effect for Sweep {
    fn name(&self) -> &str {
        "sweep"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let lines: Vec<Vec<char>> = if input.is_empty() {
            vec!["No Input.".chars().collect()]
        } else {
            input.lines().map(|l| l.chars().collect()).collect()
        };
        let height = lines.len().max(1);
        let width = lines.iter().map(|l| l.len()).max().unwrap_or(1).max(1);
        let cyan = Color::from_hex("#00d4ff");
        let white = Color::from_hex("#ffffff");
        let mut out = Vec::new();
        for sweep in 0..=width {
            let mut frame = String::new();
            for y in 0..height {
                let row = &lines[y];
                for x in 0..width {
                    let ch = row.get(x).copied().unwrap_or(' ');
                    if x < sweep {
                        frame.push_str(&sgr(white, ch));
                    } else if x == sweep {
                        frame.push_str(&sgr(cyan, if ch == ' ' { '│' } else { ch }));
                    } else {
                        frame.push(' ');
                    }
                }
                frame.push('\n');
            }
            out.push(frame);
        }
        out
    }
}
