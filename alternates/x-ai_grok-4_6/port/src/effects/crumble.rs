use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::geometry::Coord;
use crate::utils::graphics::{Color, ColorPair};

pub struct Crumble;

impl Crumble {
    pub fn new() -> Self {
        Self
    }
}

fn sgr_fg(rgb: u32) -> String {
    let r = ((rgb >> 16) & 0xff) as u8;
    let g = ((rgb >> 8) & 0xff) as u8;
    let b = (rgb & 0xff) as u8;
    format!("\x1b[38;2;{r};{g};{b}m")
}

fn paint(ch: &str, pair: ColorPair) -> String {
    match pair.fg {
        Some(c) => format!("{}{}\x1b[0m", sgr_fg(c.rgb), ch),
        None => format!("\x1b[38;2;200;180;140m{}\x1b[0m", ch),
    }
}

impl Effect for Crumble {
    fn name(&self) -> &str {
        "crumble"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let canvas = term.canvas.clone();
        let mut chars: Vec<_> = term.get_characters().to_vec();

        let dust = Color::from_hex("8B7355");
        let stone = Color::from_hex("C2B280");
        let spark = Color::from_hex("FFD580");
        let ash = Color::from_hex("5C4033");

        let width = canvas.right.max(1) as usize;
        let height = canvas.top.max(1) as usize;
        let n_frames = 48usize.max(height * 3 + 12);

        let mut out = Vec::with_capacity(n_frames);

        for f in 0..n_frames {
            let t = f as f64 / (n_frames as f64 - 1.0).max(1.0);
            let fall = (t * t * (height as f64 + 4.0)) as i32;

            let mut grid: Vec<Vec<String>> = vec![vec![" ".to_string(); width]; height];

            for ch in chars.iter_mut() {
                let origin = ch.input_coord;
                let delay = ((origin.column as u32).wrapping_mul(17)
                    ^ (origin.row as u32).wrapping_mul(31))
                    % 8;
                let local_t = ((f as i32) - delay as i32).max(0) as f64 / n_frames as f64;
                let drop = ((local_t * local_t) * (height as f64 + 6.0)) as i32;

                let jitter = if local_t > 0.15 {
                    (((origin.character_id() as i32) + f as i32) % 3) - 1
                } else {
                    0
                };

                let row = origin.row + drop.min(fall + 2);
                let col = origin.column + jitter;

                ch.motion.current_coord = Coord::new(col, row);

                let pair = if local_t < 0.2 {
                    ColorPair::fg(stone)
                } else if local_t < 0.45 {
                    ColorPair::fg(spark)
                } else if local_t < 0.75 {
                    ColorPair::fg(dust)
                } else {
                    ColorPair::fg(ash)
                };
                ch.colors = pair;

                let symbol = if local_t > 0.55 {
                    match (ch.character_id + f as u32) % 4 {
                        0 => ".",
                        1 => ",",
                        2 => "'",
                        _ => "*",
                    }
                } else {
                    ch.input_symbol.as_str()
                };

                let coord = ch.motion.current_coord;
                if canvas.coord_is_in_canvas(coord) {
                    let r = (coord.row - canvas.bottom) as usize;
                    let c = (coord.column - canvas.left) as usize;
                    if r < height && c < width {
                        grid[r][c] = paint(symbol, pair);
                    }
                }
            }

            let mut frame = String::new();
            for row in grid.iter() {
                for cell in row {
                    frame.push_str(cell);
                }
                frame.push('\n');
            }
            out.push(frame);
        }

        out
    }
}

trait CharacterId {
    fn character_id(&self) -> u32;
}

impl CharacterId for Coord {
    fn character_id(&self) -> u32 {
        (self.column as u32).wrapping_mul(31) ^ (self.row as u32)
    }
}
