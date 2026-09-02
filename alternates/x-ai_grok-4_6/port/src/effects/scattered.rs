use super::Effect;

pub struct Scattered;

impl Scattered {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[38;2;{r};{g};{b}m")
}

fn reset() -> &'static str {
    "\x1b[0m"
}

impl Effect for Scattered {
    fn name(&self) -> &str {
        "scattered"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let lines: Vec<&str> = if input.is_empty() {
            vec![""]
        } else {
            input.lines().collect()
        };
        let height = lines.len().max(1);
        let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1).max(1);
        let chars: Vec<Vec<char>> = lines
            .iter()
            .map(|l| {
                let mut row: Vec<char> = l.chars().collect();
                row.resize(width, ' ');
                row
            })
            .collect();

        let n_frames = 24usize;
        let mut frames = Vec::with_capacity(n_frames);

        for t in 0..n_frames {
            let mut out = String::new();
            let phase = t as f32 / n_frames as f32;
            for y in 0..height {
                for x in 0..width {
                    let ch = chars[y][x];
                    let scatter = ((x as i32 * 13 + y as i32 * 7 + t as i32 * 3) % 17) as f32 / 17.0;
                    let visible = scatter < phase + 0.35 || ch == ' ';
                    let r = (40.0 + 180.0 * ((x as f32 / width as f32) + phase).sin().abs()) as u8;
                    let g = (60.0 + 160.0 * ((y as f32 / height as f32) + phase * 1.7).cos().abs()) as u8;
                    let b = (90.0 + 140.0 * ((x + y + t) as f32 * 0.21).sin().abs()) as u8;
                    if ch == ' ' {
                        out.push(' ');
                    } else if visible {
                        out.push_str(&sgr(r, g, b));
                        out.push(ch);
                        out.push_str(reset());
                    } else {
                        let jitter = b".,`*"[((x + y + t) % 4) as usize] as char;
                        out.push_str(&sgr(r / 3, g / 3, b / 2));
                        out.push(jitter);
                        out.push_str(reset());
                    }
                }
                out.push('\n');
            }
            frames.push(out);
        }
        frames
    }
}
