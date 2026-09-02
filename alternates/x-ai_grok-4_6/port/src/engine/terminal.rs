use crate::engine::canvas::Canvas;
use crate::engine::character::EffectCharacter;
use crate::utils::geometry::Coord;

#[derive(Clone, Debug)]
pub struct TerminalConfig {
    pub frame_rate: u32,
    pub canvas_width: i32,
    pub canvas_height: i32,
    pub ignore_terminal_dimensions: bool,
    pub no_color: bool,
    pub xterm_color: bool,
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self {
            frame_rate: 60,
            canvas_width: 0,
            canvas_height: 0,
            ignore_terminal_dimensions: false,
            no_color: false,
            xterm_color: false,
        }
    }
}

pub struct Terminal {
    pub config: TerminalConfig,
    pub canvas: Canvas,
    characters: Vec<EffectCharacter>,
}

impl Terminal {
    pub fn new(input_data: &str, config: TerminalConfig) -> Self {
        let lines: Vec<&str> = if input_data.is_empty() {
            vec!["No Input."]
        } else {
            input_data.lines().collect()
        };
        let text_w = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1).max(1);
        let text_h = lines.len().max(1);

        let mut width = if config.canvas_width > 0 {
            config.canvas_width as usize
        } else {
            text_w
        };
        let mut height = if config.canvas_height > 0 {
            config.canvas_height as usize
        } else {
            text_h
        };
        width = width.max(text_w);
        height = height.max(text_h);

        let canvas = Canvas::new(width, height, text_w, text_h);
        let mut characters = Vec::new();
        let mut id = 0u32;
        for (row_i, line) in lines.iter().enumerate() {
            for (col_i, ch) in line.chars().enumerate() {
                let col = (col_i + 1) as i32;
                let row = (row_i + 1) as i32;
                characters.push(EffectCharacter::new(
                    id,
                    ch.to_string(),
                    Coord { column: col, row },
                ));
                id += 1;
            }
        }
        Self {
            config,
            canvas,
            characters,
        }
    }

    pub fn get_characters(&self) -> &[EffectCharacter] {
        &self.characters
    }

    pub fn get_characters_mut(&mut self) -> &mut [EffectCharacter] {
        &mut self.characters
    }
}
