use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::geometry::Coord;
use crate::utils::graphics::Color;

pub struct Laseretch;

impl Laseretch {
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

const RESET: &str = "\x1b[0m";

impl Effect for Laseretch {
    fn name(&self) -> &str {
        "laseretch"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars: Vec<_> = term
            .get_characters()
            .iter()
            .filter(|c| c.input_symbol != " ")
            .cloned()
            .collect();
        if chars.is_empty() {
            return vec![format!("{RESET}\n")];
        }

        let max_col = chars.iter().map(|c| c.input_coord.column).max().unwrap_or(1);
        let max_row = chars.iter().map(|c| c.input_coord.row).max().unwrap_or(1);

        let laser = Color::from_hex("ff2222");
        let etch = Color::from_hex("b0b0ff");
        let trail = Color::from_hex("ffaa55");
        let done = Color::from_hex("e0e0e0");

        let mut order: Vec<usize> = (0..chars.len()).collect();
        order.sort_by_key(|&i| {
            let c = &chars[i];
            c.input_coord.row * 10000 + c.input_coord.column
        });

        let mut revealed = vec![false; chars.len()];
        let mut out = Vec::new();
        let mut laser_pos = Coord::new(1, 1);

        for &idx in &order {
            let target = chars[idx].input_coord;
            let dist = laser_pos.manhattan(target).max(1);
            let steps = (dist as usize).min(8).max(1);
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                let col = laser_pos.column as f32 + (target.column - laser_pos.column) as f32 * t;
                let row = laser_pos.row as f32 + (target.row - laser_pos.row) as f32 * t;
                let beam = Coord::new(col.round() as i32, row.round() as i32);
                out.push(render_frame(
                    &chars, &revealed, max_col, max_row, beam, target, laser, trail, etch, done,
                ));
            }
            revealed[idx] = true;
            laser_pos = target;
            out.push(render_frame(
                &chars, &revealed, max_col, max_row, target, target, laser, trail, etch, done,
            ));
        }

        // hold final etched text
        for _ in 0..6 {
            out.push(render_frame(
                &chars,
                &revealed,
                max_col,
                max_row,
                Coord::new(-1, -1),
                Coord::new(-1, -1),
                laser,
                trail,
                etch,
                done,
            ));
        }
        out
    }
}

fn render_frame(
    chars: &[crate::engine::character::EffectCharacter],
    revealed: &[bool],
    max_col: i32,
    max_row: i32,
    beam: Coord,
    target: Coord,
    laser: Color,
    trail: Color,
    etch: Color,
    done: Color,
) -> String {
    let mut grid: Vec<Vec<Option<(char, Color)>>> =
        vec![vec![None; max_col as usize]; max_row as usize];

    for (i, ch) in chars.iter().enumerate() {
        let r = (ch.input_coord.row - 1) as usize;
        let c = (ch.input_coord.column - 1) as usize;
        if r >= grid.len() || c >= grid[0].len() {
            continue;
        }
        let glyph = ch.input_symbol.chars().next().unwrap_or(' ');
        if revealed[i] {
            grid[r][c] = Some((glyph, done));
        } else if ch.input_coord == target {
            grid[r][c] = Some((glyph, etch));
        }
    }

    // laser beam glyph
    if beam.row >= 1 && beam.column >= 1 {
        let r = (beam.row - 1) as usize;
        let c = (beam.column - 1) as usize;
        if r < grid.len() && c < grid[0].len() {
            let g = if beam == target { '*' } else { '+' };
            grid[r][c] = Some((g, laser));
        }
    }

    // short trail toward target
    if beam != target && beam.row >= 1 && beam.column >= 1 {
        let tr = (beam.row - 1) as usize;
        let tc = (beam.column - 1) as usize;
        if tr < grid.len() && tc < grid[0].len() {
            if grid[tr][tc].is_none() {
                grid[tr][tc] = Some(('.', trail));
            }
        }
    }

    let mut s = String::new();
    for row in &grid {
        for cell in row {
            match cell {
                Some((ch, col)) => {
                    s.push_str(&sgr_fg(*col));
                    s.push(*ch);
                    s.push_str(RESET);
                }
                None => s.push(' '),
            }
        }
        s.push('\n');
    }
    s
}
