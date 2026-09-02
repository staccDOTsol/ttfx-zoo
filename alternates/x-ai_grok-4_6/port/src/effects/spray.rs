use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::Color;

pub struct Spray;

impl Spray {
    pub fn new() -> Self {
        Self
    }
}

impl Effect for Spray {
    fn name(&self) -> &str {
        "spray"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let terminal = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<_> = terminal
            .get_characters()
            .iter()
            .map(|c| (c.input_symbol.clone(), c.input_coord))
            .collect();
        if chars.is_empty() {
            return vec!["\x1b[38;2;255;255;255m \x1b[0m\n".to_string()];
        }

        let max_col = chars.iter().map(|(_, c)| c.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|(_, c)| c.row).max().unwrap_or(1);
        let cx = (max_col as f64 + 1.0) / 2.0;
        let cy = (max_row as f64 + 1.0) / 2.0;

        let palette = [
            Color::from_hex("00d4ff"),
            Color::from_hex("7b2cbf"),
            Color::from_hex("ff6b35"),
            Color::from_hex("f7fff7"),
            Color::from_hex("4cc9f0"),
        ];

        let n_frames = 28usize;
        let mut out = Vec::with_capacity(n_frames);

        for f in 0..n_frames {
            let t = f as f64 / (n_frames - 1) as f64;
            // spray out then settle: 0..0.55 expand, 0.55..1 return
            let phase = if t < 0.55 {
                (t / 0.55).min(1.0)
            } else {
                1.0 - ((t - 0.55) / 0.45).min(1.0)
            };
            let ease = phase * phase * (3.0 - 2.0 * phase);
            let mut grid: Vec<Vec<Option<(String, Color)>>> =
                vec![vec![None; max_col as usize]; max_row as usize];

            for (i, (sym, coord)) in chars.iter().enumerate() {
                if sym == " " {
                    continue;
                }
                let dx = coord.column as f64 - cx;
                let dy = coord.row as f64 - cy;
                let spin = (i as f64) * 0.37 + t * 6.28318;
                let spray_x = cx + dx * (1.0 - ease) + (spin.cos()) * ease * 4.0 * (1.0 + (i % 5) as f64 * 0.3);
                let spray_y = cy + dy * (1.0 - ease) + (spin.sin()) * ease * 2.0;
                let col = spray_x.round() as i32;
                let row = spray_y.round() as i32;
                if col < 1 || row < 1 || col > max_col || row > max_row {
                    continue;
                }
                let c = palette[i % palette.len()];
                let settled = Color::from_hex("e0e0ff");
                let mix = if t < 0.55 { t / 0.55 } else { 1.0 };
                let color = lerp_color(c, settled, mix);
                grid[(row - 1) as usize][(col - 1) as usize] = Some((sym.clone(), color));
            }

            let mut frame = String::new();
            for row in &grid {
                for cell in row {
                    match cell {
                        Some((s, color)) => {
                            let r = ((color.rgb >> 16) & 0xff) as u8;
                            let g = ((color.rgb >> 8) & 0xff) as u8;
                            let b = (color.rgb & 0xff) as u8;
                            frame.push_str(&format!("\x1b[38;2;{r};{g};{b}m{s}\x1b[0m"));
                        }
                        None => frame.push(' '),
                    }
                }
                frame.push('\n');
            }
            out.push(frame);
        }
        out
    }
}

fn lerp_color(a: Color, b: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ar = ((a.rgb >> 16) & 0xff) as f64;
    let ag = ((a.rgb >> 8) & 0xff) as f64;
    let ab = (a.rgb & 0xff) as f64;
    let br = ((b.rgb >> 16) & 0xff) as f64;
    let bg = ((b.rgb >> 8) & 0xff) as f64;
    let bb = (b.rgb & 0xff) as f64;
    let r = (ar + (br - ar) * t).round() as u32;
    let g = (ag + (bg - ag) * t).round() as u32;
    let bl = (ab + (bb - ab) * t).round() as u32;
    Color::new((r << 16) | (g << 8) | bl)
}
