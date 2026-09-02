use super::Effect;
use crate::utils::graphics::Color;

pub struct Thunderstorm;

impl Thunderstorm {
    pub fn new() -> Self {
        Self
    }
}

fn sgr_fg(c: Color) -> String {
    let rgb = c.rgb;
    let r = ((rgb >> 16) & 0xff) as u8;
    let g = ((rgb >> 8) & 0xff) as u8;
    let b = (rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m")
}

impl Effect for Thunderstorm {
    fn name(&self) -> &str {
        "thunderstorm"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let text = if input.is_empty() { "No Input." } else { input };
        let lines: Vec<&str> = text.lines().collect();
        let h = lines.len().max(1);
        let w = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1).max(1);

        let rain = Color::from_hex("4a6fa5");
        let bolt = Color::from_hex("ffffaa");
        let dim = Color::from_hex("2a3344");
        let flash = Color::from_hex("ffffff");
        let reset = "\x1b[0m";

        let mut out = Vec::new();
        let nframes = 24usize;

        for f in 0..nframes {
            let mut buf = String::new();
            let strike_col = ((f * 7) % w.max(1)) as i32;
            let is_flash = f % 8 == 3 || f % 8 == 4;

            for (ri, line) in lines.iter().enumerate() {
                let mut col = 0i32;
                for ch in line.chars() {
                    let raindrop = ((ri as i32 + f as i32 * 2 + col) % 5) == 0;
                    let on_bolt = (col - strike_col).abs() <= 1 && (ri as i32) < (h as i32 / 2 + (f as i32 % 3));

                    let color = if is_flash && on_bolt {
                        flash
                    } else if on_bolt {
                        bolt
                    } else if raindrop {
                        rain
                    } else {
                        dim
                    };

                    let glyph = if ch == ' ' {
                        if raindrop { '|' } else { ' ' }
                    } else if on_bolt && is_flash {
                        ch
                    } else if raindrop && ch != ' ' {
                        ch
                    } else {
                        ch
                    };

                    buf.push_str(&sgr_fg(color));
                    buf.push(glyph);
                    buf.push_str(reset);
                    col += 1;
                }
                while col < w as i32 {
                    let raindrop = ((ri as i32 + f as i32 * 2 + col) % 5) == 0;
                    buf.push_str(&sgr_fg(if raindrop { rain } else { dim }));
                    buf.push(if raindrop { '|' } else { ' ' });
                    buf.push_str(reset);
                    col += 1;
                }
                buf.push('\n');
            }
            out.push(buf);
        }
        out
    }
}
