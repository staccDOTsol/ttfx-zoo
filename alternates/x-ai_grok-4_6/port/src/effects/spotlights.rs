use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::geometry::Coord;
use crate::utils::graphics::Color;

pub struct Spotlights;

impl Spotlights {
    pub fn new() -> Self {
        Self
    }
}

fn sgr_fg(c: Color) -> String {
    let r = ((c.rgb >> 16) & 0xff) as u8;
    let g = ((c.rgb >> 8) & 0xff) as u8;
    let b = (c.rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m")
}

fn dim_color(c: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    let r = ((c.rgb >> 16) & 0xff) as f64;
    let g = ((c.rgb >> 8) & 0xff) as f64;
    let b = (c.rgb & 0xff) as f64;
    let r = (r * t) as u32;
    let g = (g * t) as u32;
    let b = (b * t) as u32;
    Color::new((r << 16) | (g << 8) | b)
}

struct Spot {
    pos: Coord,
    vel_c: i32,
    vel_r: i32,
    radius: i32,
    color: Color,
}

impl Effect for Spotlights {
    fn name(&self) -> &str {
        "spotlights"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<_> = term
            .get_characters()
            .iter()
            .map(|c| (c.input_coord, c.input_symbol.clone()))
            .collect();
        if chars.is_empty() {
            return vec![];
        }

        let max_col = chars.iter().map(|(c, _)| c.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|(c, _)| c.row).max().unwrap_or(1);

        let palette = [
            Color::from_hex("#ffffaa"),
            Color::from_hex("#88ccff"),
            Color::from_hex("#ffaa66"),
            Color::from_hex("#ccff88"),
        ];

        let mut spots = vec![
            Spot {
                pos: Coord::new(1, 1),
                vel_c: 1,
                vel_r: 1,
                radius: 4,
                color: palette[0],
            },
            Spot {
                pos: Coord::new(max_col.max(2), max_row.max(2) / 2 + 1),
                vel_c: -1,
                vel_r: 1,
                radius: 5,
                color: palette[1],
            },
            Spot {
                pos: Coord::new(max_col.max(2) / 2 + 1, max_row.max(2)),
                vel_c: 1,
                vel_r: -1,
                radius: 3,
                color: palette[2],
            },
        ];

        let n_frames = 48usize;
        let mut out = Vec::with_capacity(n_frames);
        let reset = "\x1b[0m";
        let dark = Color::from_hex("#222233");

        for f in 0..n_frames {
            for s in &mut spots {
                s.pos.column += s.vel_c;
                s.pos.row += s.vel_r;
                if s.pos.column <= 1 || s.pos.column >= max_col {
                    s.vel_c = -s.vel_c;
                    s.pos.column = s.pos.column.clamp(1, max_col);
                }
                if s.pos.row <= 1 || s.pos.row >= max_row {
                    s.vel_r = -s.vel_r;
                    s.pos.row = s.pos.row.clamp(1, max_row);
                }
            }

            let mut lines: Vec<String> = (0..=max_row as usize)
                .map(|_| String::new())
                .collect();
            let mut last_row = 1i32;
            let mut last_col = 0i32;

            for (coord, sym) in &chars {
                if coord.row != last_row {
                    last_row = coord.row;
                    last_col = 0;
                }
                while last_col + 1 < coord.column {
                    lines[coord.row as usize].push(' ');
                    last_col += 1;
                }

                let mut best_t = 0.08f64;
                let mut best_c = dark;
                for s in &spots {
                    let d = coord.manhattan(s.pos);
                    if d <= s.radius {
                        let t = 1.0 - (d as f64 / (s.radius as f64 + 0.001));
                        if t > best_t {
                            best_t = t;
                            best_c = s.color;
                        }
                    }
                }
                let pulse = 0.75 + 0.25 * ((f as f64 * 0.25).sin());
                let c = dim_color(best_c, best_t * pulse);
                lines[coord.row as usize].push_str(&sgr_fg(c));
                lines[coord.row as usize].push_str(sym);
                lines[coord.row as usize].push_str(reset);
                last_col = coord.column;
            }

            let mut frame = String::new();
            for r in 1..=max_row {
                frame.push_str(&lines[r as usize]);
                frame.push('\n');
            }
            out.push(frame);
        }
        out
    }
}
