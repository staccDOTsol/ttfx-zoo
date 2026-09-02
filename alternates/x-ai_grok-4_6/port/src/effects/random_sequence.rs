use super::Effect;

pub struct RandomSequence;

impl RandomSequence {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(r: u8, g: u8, b: u8, ch: char) -> String {
    format!("\x1b[38;2;{r};{g};{b}m{ch}\x1b[0m")
}

impl Effect for RandomSequence {
    fn name(&self) -> &str {
        "random_sequence"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let chars: Vec<char> = input.chars().collect();
        let n = chars.len().max(1);
        let mut frames = Vec::new();
        let pal = [
            (255u8, 80u8, 80u8),
            (255, 180, 40),
            (80, 220, 120),
            (60, 160, 255),
            (180, 80, 255),
            (255, 80, 200),
        ];
        let steps = 24usize.max(n.min(48));
        for t in 0..steps {
            let mut line = String::new();
            for (i, &ch) in chars.iter().enumerate() {
                let idx = (i + t) % pal.len();
                let (r, g, b) = pal[idx];
                let fade = ((t * 7 + i * 13) % 80) as u8;
                let r = r.saturating_sub(fade / 4);
                let g = g.saturating_sub(fade / 5);
                let b = b.saturating_sub(fade / 6);
                if ch == '\n' {
                    line.push('\n');
                } else {
                    line.push_str(&sgr(r, g, b, ch));
                }
            }
            if !line.ends_with('\n') {
                line.push('\n');
            }
            frames.push(line);
        }
        frames
    }
}
