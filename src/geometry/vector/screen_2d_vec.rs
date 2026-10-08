use crate::geometry::vector::global_2d_vec::Global2dVec;
use std::ops::Sub;
use crate::geometry::vector::position::Position;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen2dVec {
    pub x: f32,
    pub y: f32
}

impl Position for Screen2dVec {
    type Coord = f32;
    fn x(&self) ->  f32 { self.x }
    fn y(&self) ->  f32 { self.y }

    fn new(x: Self::Coord, y: Self::Coord) -> Self {
        Screen2dVec { x, y }
    }
}

impl Sub for Screen2dVec {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl From<Global2dVec> for Screen2dVec {
    fn from(value: Global2dVec) -> Self {
        Screen2dVec::new(value.x as f32, value.y as f32)
    }
}
impl From<(f32,f32)> for Screen2dVec {
    fn from(value: (f32,f32)) -> Self {
        Screen2dVec::new(value.0, value.1)
    }
}