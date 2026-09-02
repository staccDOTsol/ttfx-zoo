#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Coord {
    pub column: i32,
    pub row: i32,
}

impl Coord {
    pub fn new(column: i32, row: i32) -> Self {
        Self { column, row }
    }

    pub fn manhattan(self, other: Coord) -> i32 {
        (self.column - other.column).abs() + (self.row - other.row).abs()
    }
}
