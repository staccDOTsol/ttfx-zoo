#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    pub rgb: u32,
}

impl Color {
    pub fn new(rgb: u32) -> Self {
        Self { rgb }
    }

    pub fn from_hex(hex: &str) -> Self {
        let h = hex.trim_start_matches('#');
        let rgb = u32::from_str_radix(h, 16).unwrap_or(0xffffff);
        Self { rgb }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColorPair {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
}

impl ColorPair {
    pub fn fg(color: Color) -> Self {
        Self {
            fg: Some(color),
            bg: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Gradient {
    pub stops: Vec<Color>,
    pub steps: u32,
}

impl Gradient {
    pub fn new(stops: Vec<Color>, steps: u32) -> Self {
        Self { stops, steps }
    }
}
