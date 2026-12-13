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
    pub fn surface(&self) -> usize {
        (self.x.abs() * self.y.abs()) as usize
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

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;
    #[parameterized(
        pos_x = {0,1,-1,10,255,2000},
        pos_y = {0,1,-1,10,256,-2000},
        expected_x = {0,0,-1,0,0,7},
        expected_y = {0,0,-1,0,1,-8}
    )]
    fn get_parent_chunk(pos_x: isize, pos_y: isize, expected_x: isize, expected_y: isize) {
        let input = Global2dVec { x: pos_x, y: pos_y };
        assert_eq!(
            input.get_parent_chunk(),
            Global2dVec {
                x: expected_x,
                y: expected_y
            }
        );
    }

    #[parameterized(
        in1_x = {0, 100},
        in1_y = {0, -100},
        in2_x = {1, -50},
        in2_y = {1, 0},
        expected_x = {-1,150},
        expected_y = {-1,-100}
    )]
    fn sub(
        in1_x: isize,
        in1_y: isize,
        in2_x: isize,
        in2_y: isize,
        expected_x: isize,
        expected_y: isize,
    ) {
        let input1 = Global2dVec { x: in1_x, y: in1_y };
        let input2 = Global2dVec { x: in2_x, y: in2_y };

        assert_eq!(
            input1 - input2,
            Global2dVec {
                x: expected_x,
                y: expected_y
            }
        );
    }

    #[parameterized(
        in1_x = {0, 100},
        in1_y = {0, -100},
        in2_x = {1, -50},
        in2_y = {1, 0},
        expected_x = {1,50},
        expected_y = {1,-100}
    )]
    fn add(
        in1_x: isize,
        in1_y: isize,
        in2_x: isize,
        in2_y: isize,
        expected_x: isize,
        expected_y: isize,
    ) {
        let input1 = Global2dVec { x: in1_x, y: in1_y };
        let input2 = Global2dVec { x: in2_x, y: in2_y };

        assert_eq!(
            input1 + input2,
            Global2dVec {
                x: expected_x,
                y: expected_y
            }
        );
    }
}
