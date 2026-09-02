use crate::engine::animation::Animation;
use crate::engine::motion::Motion;
use crate::utils::geometry::Coord;
use crate::utils::graphics::ColorPair;

#[derive(Clone, Debug)]
pub struct EffectCharacter {
    pub character_id: u32,
    pub input_symbol: String,
    pub input_coord: Coord,
    pub is_visible: bool,
    pub layer: i32,
    pub animation: Animation,
    pub motion: Motion,
    pub colors: ColorPair,
}

impl EffectCharacter {
    pub fn new(character_id: u32, symbol: String, input_coord: Coord) -> Self {
        Self {
            character_id,
            input_symbol: symbol.clone(),
            input_coord,
            is_visible: true,
            layer: 0,
            animation: Animation::new(symbol),
            motion: Motion::new(input_coord),
            colors: ColorPair::default(),
        }
    }
}
