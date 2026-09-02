use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::geometry::Coord;
use crate::utils::graphics::Color;

const KATAKANA: &[char] = &[
    'ｱ', 'ｲ', 'ｳ', 'ｴ', 'ｵ', 'ｶ', 'ｷ', 'ｸ', 'ｹ', 'ｺ', 'ｻ', 'ｼ', 'ｽ', 'ｾ', 'ｿ', 'ﾀ', 'ﾁ',
    'ﾂ', 'ﾃ', 'ﾄ', 'ﾅ', 'ﾆ', 'ﾇ', 'ﾈ', 'ﾉ', 'ﾊ', 'ﾋ', 'ﾌ', 'ﾍ', 'ﾎ', 'ﾏ', 'ﾐ', 'ﾑ', 'ﾒ',
    'ﾓ', 'ﾔ', 'ﾕ', 'ﾖ', 'ﾗ', 'ﾘ', 'ﾙ', 'ﾚ', 'ﾛ', 'ﾜ', 'ﾝ', '0', '1', '2', '3', '4', '5',
    '7', '8', '9', 'Z', ':', '.', '"', '=', '*', '+', '-', '<', '>',
];

fn sgr_fg(c: Color) -> String {
    let rgb = c.rgb;
    let r = ((rgb >> 16) & 0xff) as u8;
    let g = ((rgb >> 8) & 0xff) as u8;
    let b = (rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m")
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ar = ((a.rgb >> 16) & 0xff) as f32;
    let ag = ((a.rgb >> 8) & 0xff) as f32;
    let ab = (a.rgb & 0xff) as f32;
    let br = ((b.rgb >> 16) & 0xff) as f32;
    let bg = ((b.rgb >> 8) & 0xff) as f32;
    let bb = (b.rgb & 0xff) as f32;
    let r = (ar + (br - ar) * t) as u32;
    let g = (ag + (bg - ag) * t) as u32;
    let bch = (ab + (bb - ab) * t) as u32;
    Color::new((r << 16) | (g << 8) | bch)
}

fn glyph(seed: u64) -> char {
    KATAKANA[(seed as usize) % KATAKANA.len()]
}

pub struct Matrix;

impl Matrix {
    pub fn new() -> Self {
        Self
    }
}

impl Effect for Matrix {
    fn name(&self) -> &str {
        "matrix"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec!["\x1b[32mNo Input.\x1b[0m\n".to_string()];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let width = max_col.max(1) as usize;
        let height = max_row.max(1) as usize;

        let mut grid: Vec<Vec<char>> = vec![vec![' '; width]; height];
        for ch in chars {
            let c = ch.input_coord.column.max(1) as usize - 1;
            let r = ch.input_coord.row.max(1) as usize - 1;
            if r < height && c < width {
                let s = ch.input_symbol.chars().next().unwrap_or(' ');
                grid[r][c] = s;
            }
        }

        let dark = Color::from_hex("#003b00");
        let mid = Color::from_hex("#00a000");
        let bright = Color::from_hex("#e0ffe0");
        let white = Color::from_hex("#ffffff");
        let final_green = Color::from_hex("#33ff33");

        let n_frames = (height * 3 + 24).max(36);
        let mut out = Vec::with_capacity(n_frames);

        // rain heads per column: row position (can be off-canvas)
        let mut heads: Vec<i32> = (0..width)
            .map(|c| -((c as i32 * 3 + 7) % (height as i32 + 8)))
            .collect();
        let trail = (height as i32 / 2).clamp(4, 12);

        for f in 0..n_frames {
            let settle = (f as f32 / n_frames as f32).clamp(0.0, 1.0);
            let mut frame = String::from("\x1b[H\x1b[2J");
            for r in 0..height {
                for c in 0..width {
                    let head = heads[c];
                    let row = r as i32 + 1;
                    let dist = head - row; // 0 = head, positive = trail above (lower row# if rows grow down)
                    let input_ch = grid[r][c];
                    let rain_ch = glyph((f as u64).wrapping_mul(1103515245) ^ ((c as u64) << 8) ^ (r as u64));

                    let (ch, color) = if dist >= 0 && dist <= trail {
                        let t = dist as f32 / trail as f32;
                        if dist == 0 {
                            (rain_ch, white)
                        } else if settle > 0.55 && input_ch != ' ' {
                            let reveal = ((settle - 0.55) / 0.45).clamp(0.0, 1.0);
                            if t > 1.0 - reveal {
                                (input_ch, lerp_color(mid, final_green, reveal))
                            } else {
                                (rain_ch, lerp_color(bright, dark, t))
                            }
                        } else {
                            (rain_ch, lerp_color(bright, dark, t))
                        }
                    } else if settle > 0.7 && input_ch != ' ' {
                        let reveal = ((settle - 0.7) / 0.3).clamp(0.0, 1.0);
                        (input_ch, lerp_color(dark, final_green, reveal))
                    } else {
                        (' ', dark)
                    };

                    if ch == ' ' {
                        frame.push(' ');
                    } else {
                        frame.push_str(&sgr_fg(color));
                        frame.push(ch);
                        frame.push_str("\x1b[0m");
                    }
                    let _ = Coord::new(c as i32 + 1, r as i32 + 1);
                }
                frame.push('\n');
            }
            out.push(frame);
            for (c, h) in heads.iter_mut().enumerate() {
                let speed = 1 + ((c * 17 + f) % 2);
                *h += speed as i32;
                if *h > height as i32 + trail + 4 {
                    *h = -((f as i32 + c as i32 * 5) % 6);
                }
            }
        }

        // hold final resolved text
        let mut last = String::from("\x1b[H\x1b[2J");
        for r in 0..height {
            for c in 0..width {
                let ch = grid[r][c];
                if ch == ' ' {
                    last.push(' ');
                } else {
                    last.push_str(&sgr_fg(final_green));
                    last.push(ch);
                    last.push_str("\x1b[0m");
                }
            }
            last.push('\n');
        }
        out.push(last);
        out
    }
}
