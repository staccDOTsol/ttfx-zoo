use crate::utils::geometry::Coord;

#[derive(Clone, Debug)]
pub struct Canvas {
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub left: i32,
    pub text_top: i32,
    pub text_right: i32,
    pub text_bottom: i32,
    pub text_left: i32,
}

impl Canvas {
    pub fn new(width: usize, height: usize, text_w: usize, text_h: usize) -> Self {
        let w = width.max(1) as i32;
        let h = height.max(1) as i32;
        let tw = text_w.max(1) as i32;
        let th = text_h.max(1) as i32;
        Self {
            top: h,
            right: w,
            bottom: 1,
            left: 1,
            text_top: th,
            text_right: tw,
            text_bottom: 1,
            text_left: 1,
        }
    }

    pub fn coord_is_in_canvas(&self, coord: Coord) -> bool {
        coord.column >= self.left
            && coord.column <= self.right
            && coord.row >= self.bottom
            && coord.row <= self.top
    }

    pub fn coord_is_in_text(&self, coord: Coord) -> bool {
        coord.column >= self.text_left
            && coord.column <= self.text_right
            && coord.row >= self.text_bottom
            && coord.row <= self.text_top
    }

    pub fn random_column(&self, within_text_boundary: bool) -> i32 {
        if within_text_boundary {
            self.text_left
        } else {
            self.left
        }
    }

    pub fn random_row(&self, within_text_boundary: bool) -> i32 {
        if within_text_boundary {
            self.text_bottom
        } else {
            self.bottom
        }
    }

    pub fn random_coord(&self, outside_scope: bool, within_text_boundary: bool) -> Coord {
        if outside_scope {
            return Coord {
                column: self.left - 1,
                row: self.bottom,
            };
        }
        Coord {
            column: self.random_column(within_text_boundary),
            row: self.random_row(within_text_boundary),
        }
    }
}
