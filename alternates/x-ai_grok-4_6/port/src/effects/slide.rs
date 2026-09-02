use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::{Color, ColorPair, Gradient};

pub struct Slide;

impl Slide {
    pub fn new() -> Self {
        Self
    }
}

fn sgr(c: Color) -> String {
    let rgb = c.rgb;
    let r = ((rgb >> 16) & 0xff) as u8;
    let g = ((rgb >> 8) & 0xff) as u8;
    let b = (rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m")
}

fn lerp_color(a: Color, b: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ar = ((a.rgb >> 16) & 0xff) as f64;
    let ag = ((a.rgb >> 8) & 0xff) as f64;
    let ab = (a.rgb & 0xff) as f64;
    let br = ((b.rgb >> 16) & 0xff) as f64;
    let bg = ((b.rgb >> 8) & 0xff) as f64;
    let bb = (b.rgb & 0xff) as f64;
    let r = (ar + (br - ar) * t) as u32;
    let g = (ag + (bg - ag) * t) as u32;
    let b = (ab + (bb - ab) * t) as u32;
    Color::new((r << 16) | (g << 8) | b)
}

fn gradient_at(g: &Gradient, t: f64) -> Color {
    if g.stops.is_empty() {
        return Color::new(0xffffff);
    }
    if g.stops.len() == 1 {
        return g.stops[0];
    }
    let t = t.clamp(0.0, 1.0);
    let n = (g.stops.len() - 1) as f64;
    let x = t * n;
    let i = (x.floor() as usize).min(g.stops.len() - 2);
    let f = x - i as f64;
    lerp_color(g.stops[i], g.stops[i + 1], f)
}

impl Effect for Slide {
    fn name(&self) -> &str {
        "slide"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        if chars.is_empty() {
            return vec![format!("\x1b[38;2;255;255;255m \x1b[0m")];
        }

        let gradient = Gradient::new(
            vec![
                Color::from_hex("00d4ff"),
                Color::from_hex("7b2cbf"),
                Color::from_hex("ff6b6b"),
                Color::from_hex("ffe66d"),
            ],
            24,
        );

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);
        let width = max_col.max(1);
        let height = max_row.max(1);

        // Group by row; each row slides in from the left with a stagger.
        let mut rows: Vec<Vec<(i32, String)>> = vec![Vec::new(); height as usize];
        for ch in chars {
            let r = (ch.input_coord.row - 1).clamp(0, height - 1) as usize;
            rows[r].push((ch.input_coord.column, ch.input_symbol.clone()));
        }
        for row in rows.iter_mut() {
            row.sort_by_key(|(c, _)| *c);
        }

        let slide_span = width + 2;
        let stagger = 2i32;
        let total_frames = slide_span + stagger * (height - 1) + 4;
        let mut out = Vec::with_capacity(total_frames as usize);

        for f in 0..total_frames {
            let mut grid: Vec<Vec<Option<(String, Color)>>> =
                vec![vec![None; width as usize]; height as usize];

            for (ri, row) in rows.iter().enumerate() {
                let start = f - ri as i32 * stagger;
                let offset = (start - slide_span).min(0);
                // offset goes from -slide_span .. 0 (settled)
                for (col, sym) in row {
                    let dest = *col;
                    let drawn_col = dest + offset;
                    if drawn_col >= 1 && drawn_col <= width {
                        let t = (ri as f64 + dest as f64 * 0.07 + f as f64 * 0.04) % 1.0;
                        let color = gradient_at(&gradient, t);
                        let _pair = ColorPair::fg(color);
                        grid[(ri)][(drawn_col - 1) as usize] = Some((sym.clone(), color));
                    }
                }
            }

            let mut frame = String::new();
            for r in 0..height as usize {
                for c in 0..width as usize {
                    match &grid[r][c] {
                        Some((sym, color)) => {
                            frame.push_str(&sgr(*color));
                            frame.push_str(sym);
                            frame.push_str("\x1b[0m");
                        }
                        None => frame.push(' '),
                    }
                }
                if r + 1 < height as usize {
                    frame.push('\n');
                }
            }
            // Guarantee SGR even if empty cells dominate
            if !frame.contains("\x1b[") {
                frame = format!("\x1b[38;2;0;212;255m{frame}\x1b[0m");
            }
            out.push(frame);
        }

        out
    }
}
