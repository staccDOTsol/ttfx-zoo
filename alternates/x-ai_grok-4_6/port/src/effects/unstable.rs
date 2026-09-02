use super::Effect;
use crate::utils::graphics::Color;

pub struct Unstable;

impl Unstable {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(c: Color) -> String {
    let r = ((c.rgb >> 16) & 0xff) as u8;
    let g = ((c.rgb >> 8) & 0xff) as u8;
    let b = (c.rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m")
}

impl Effect for Unstable {
    fn name(&self) -> &str {
        "unstable"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let text = if input.is_empty() {
            "No Input."
        } else {
            input
        };
        let lines: Vec<&str> = text.lines().collect();
        let h = lines.len().max(1);
        let w = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1).max(1);

        let pal = [
            Color::from_hex("ffaa00"),
            Color::from_hex("ff5500"),
            Color::from_hex("ffff66"),
            Color::from_hex("88ffaa"),
            Color::from_hex("ffffff"),
        ];
        let scramble = ['#', '%', '@', '*', '?', '/', '\\', '+'];
        let n_frames = 24usize;
        let mut out = Vec::with_capacity(n_frames);

        for f in 0..n_frames {
            let mut buf = String::new();
            let shake = ((f as i32) % 3) - 1;
            for (ri, line) in lines.iter().enumerate() {
                let mut row = vec![' '; w];
                for (ci, ch) in line.chars().enumerate() {
                    let dest = (ci as i32 + shake).clamp(0, w as i32 - 1) as usize;
                    let jitter = (ri + ci + f) % 5 == 0 && f < n_frames - 4;
                    row[dest] = if jitter {
                        scramble[(ci + f) % scramble.len()]
                    } else {
                        ch
                    };
                }
                for (ci, ch) in row.iter().enumerate() {
                    let c = pal[(ri + ci + f) % pal.len()];
                    buf.push_str(&sgr(c));
                    buf.push(*ch);
                }
                buf.push_str("\x1b[0m\n");
            }
            let _ = (h, w);
            out.push(buf);
        }
        out
    }
}
