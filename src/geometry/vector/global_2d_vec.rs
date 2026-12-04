use crate::data::chunk::CHUNK_SIZE;
use crate::geometry::vector::position::Position;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;
use std::ops::{Add, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Global2dVec {
    pub x: isize,
    pub y: isize,
}

impl Global2dVec {
    pub fn get_parent_chunk(self) -> Self {
        Self {
            x: self.x.div_euclid(CHUNK_SIZE.cast_signed()),
            y: self.y.div_euclid(CHUNK_SIZE.cast_signed()),
        }
    }
}

impl Sub for Global2dVec {
    type Output = Self;
    fn sub(self, other: Self) -> Self::Output {
        Self::new(self.x - other.x, self.y - other.y)
    }
}
impl Add for Global2dVec {
    type Output = Self;
    fn add(self, other: Self) -> Self::Output {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl Position for Global2dVec {
    type Coord = isize;
    fn x(&self) -> isize {
        self.x
    }
    fn y(&self) -> isize {
        self.y
    }
    fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }
}

impl From<Screen2dVec> for Global2dVec {
    fn from(value: Screen2dVec) -> Self {
        #[expect(clippy::cast_possible_truncation)]
        Self::new(value.x.floor() as isize, value.y.floor() as isize)
    }
}
