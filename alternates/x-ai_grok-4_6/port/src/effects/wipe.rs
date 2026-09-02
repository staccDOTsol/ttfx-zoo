use super::Effect;
use crate::engine::terminal::{Terminal, TerminalConfig};
use crate::utils::graphics::Color;

pub struct Wipe;

impl Wipe {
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

impl Effect for Wipe {
    fn name(&self) -> &str {
        "wipe"
    }

    fn frames(&self, input: &str) -> Vec<String> {
        let term = Terminal::new(input, TerminalConfig::default());
        let chars = term.get_characters();
        let max_col = term.canvas.text_right.max(1);
        let max_row = term.canvas.text_top.max(1);

        let wipe_c = Color::from_hex("#00d4ff");
        let final_c = Color::from_hex("#e0f7ff");
        let trail_c = Color::from_hex("#004466");

        let mut out = Vec::new();
        // wipe column by column left -> right
        for reveal in 0..=max_col {
            let mut grid: Vec<Vec<String>> = vec![vec![" ".to_string(); max_col as usize]; max_row as usize];
            for ch in chars {
                let cidx = (ch.input_coord.column - 1) as usize;
                let ridx = (ch.input_coord.row - 1) as usize;
                if ridx >= grid.len() || cidx >= grid[0].len() {
                    continue;
                }
                let col = ch.input_coord.column;
                if col < reveal {
                    let t = (col as f64) / (max_col as f64).max(1.0);
                    let color = lerp_color(wipe_c, final_c, t);
                    grid[ridx][cidx] = format!("{}{}\x1b[0m", sgr_fg(color), ch.input_symbol);
                } else if col == reveal {
                    grid[ridx][cidx] = format!("{}█\x1b[0m", sgr_fg(wipe_c));
                } else if col == reveal + 1 {
                    grid[ridx][cidx] = format!("{}░\x1b[0m", sgr_fg(trail_c));
                }
            }
            let mut frame = String::new();
            for (i, row) in grid.iter().enumerate() {
                if i > 0 {
                    frame.push('\n');
                }
                frame.push_str(&row.join(""));
            }
            frame.push('\n');
            out.push(frame);
        }
        // hold final fully colored text
        let mut grid: Vec<Vec<String>> = vec![vec![" ".to_string(); max_col as usize]; max_row as usize];
        for ch in chars {
            let cidx = (ch.input_coord.column - 1) as usize;
            let ridx = (ch.input_coord.row - 1) as usize;
            if ridx >= grid.len() || cidx >= grid[0].len() {
                continue;
            }
            let t = (ch.input_coord.column as f64) / (max_col as f64).max(1.0);
            let color = lerp_color(wipe_c, final_c, t);
            grid[ridx][cidx] = format!("{}{}\x1b[0m", sgr_fg(color), ch.input_symbol);
        }
        let mut frame = String::new();
        for (i, row) in grid.iter().enumerate() {
            if i > 0 {
                frame.push('\n');
            }
            frame.push_str(&row.join(""));
        }
        frame.push('\n');
        out.push(frame);
        out
    }
}
