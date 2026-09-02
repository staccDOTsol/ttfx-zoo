use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::geometry::Coord;
use crate::utils::graphics::{Color, ColorPair};

pub struct Highlight;

impl Highlight {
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

fn sgr_bg(c: Color) -> String {
    let rgb = c.rgb;
    let r = ((rgb >> 16) & 0xff) as u8;
    let g = ((rgb >> 8) & 0xff) as u8;
    let b = (rgb & 0xff) as u8;
    format!("\x1b[48;2;{r};{g};{b}m")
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
    let bl = (ab + (bb - ab) * t) as u32;
    Color::new((r << 16) | (g << 8) | bl)
}

fn render_grid(
    width: i32,
    height: i32,
    cells: &[(Coord, String, ColorPair)],
) -> String {
    let mut grid: Vec<Vec<(String, ColorPair)>> =
        vec![vec![(String::from(" "), ColorPair::default()); width.max(1) as usize]; height.max(1) as usize];
    for (coord, sym, colors) in cells {
        let c = (coord.column - 1) as usize;
        let r = (coord.row - 1) as usize;
        if r < grid.len() && c < grid[0].len() {
            grid[r][c] = (sym.clone(), *colors);
        }
    }
    let mut out = String::new();
    for row in &grid {
        for (sym, colors) in row {
            if let Some(bg) = colors.bg {
                out.push_str(&sgr_bg(bg));
            }
            if let Some(fg) = colors.fg {
                out.push_str(&sgr_fg(fg));
            }
            out.push_str(sym);
            out.push_str("\x1b[0m");
        }
        out.push('\n');
    }
    out
}

impl Effect for Highlight {
    fn name(&self) -> &str {
        "highlight"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<_> = term.get_characters().to_vec();
        if chars.is_empty() {
            return vec!["\x1b[38;2;255;255;255m \x1b[0m\n".to_string()];
        }

        let width = term.canvas.right.max(term.canvas.text_right).max(1);
        let height = term.canvas.top.max(term.canvas.text_top).max(1);

        let base_fg = Color::from_hex("aaaaaa");
        let hi_fg = Color::from_hex("ffffff");
        let hi_bg = Color::from_hex("3b4252");
        let trail_bg = Color::from_hex("2e3440");

        let mut by_row: Vec<Vec<usize>> = vec![Vec::new(); height as usize];
        for (i, ch) in chars.iter().enumerate() {
            let r = (ch.input_coord.row - 1).clamp(0, height - 1) as usize;
            by_row[r].push(i);
        }
        for row in &mut by_row {
            row.sort_by_key(|&i| chars[i].input_coord.column);
        }

        let mut frames = Vec::new();
        let mut revealed: Vec<bool> = vec![false; chars.len()];

        let sweep_hold = 3usize;
        for row in &by_row {
            if row.is_empty() {
                continue;
            }
            for sweep in 0..row.len() {
                for _ in 0..sweep_hold {
                    let mut cells = Vec::new();
                    for (i, ch) in chars.iter().enumerate() {
                        let mut pair = ColorPair::fg(base_fg);
                        let mut sym = ch.input_symbol.clone();
                        if revealed[i] {
                            pair = ColorPair {
                                fg: Some(hi_fg),
                                bg: Some(trail_bg),
                            };
                        }
                        cells.push((ch.input_coord, sym, pair));
                    }
                    let focus = row[sweep];
                    let ch = &chars[focus];
                    cells.retain(|(c, _, _)| *c != ch.input_coord);
                    cells.push((
                        ch.input_coord,
                        ch.input_symbol.clone(),
                        ColorPair {
                            fg: Some(hi_fg),
                            bg: Some(hi_bg),
                        },
                    ));
                    // trailing glow on previous chars in the row
                    for k in 0..sweep {
                        let idx = row[k];
                        let t = (k as f32) / (sweep as f32).max(1.0);
                        let bg = lerp_color(hi_bg, trail_bg, t);
                        let chp = &chars[idx];
                        cells.retain(|(c, _, _)| *c != chp.input_coord);
                        cells.push((
                            chp.input_coord,
                            chp.input_symbol.clone(),
                            ColorPair {
                                fg: Some(hi_fg),
                                bg: Some(bg),
                            },
                        ));
                    }
                    frames.push(render_grid(width, height, &cells));
                }
                revealed[row[sweep]] = true;
            }
        }

        // hold final highlighted text
        let mut cells = Vec::new();
        for ch in &chars {
            cells.push((
                ch.input_coord,
                ch.input_symbol.clone(),
                ColorPair {
                    fg: Some(hi_fg),
                    bg: Some(trail_bg),
                },
            ));
        }
        let last = render_grid(width, height, &cells);
        for _ in 0..8 {
            frames.push(last.clone());
        }
        if frames.is_empty() {
            frames.push(last);
        }
        frames
    }
}
