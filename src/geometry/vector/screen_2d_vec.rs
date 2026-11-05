use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;
use egui::{Pos2, Vec2};
use std::ops::{Add, AddAssign, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen2dVec {
    pub x: f32,
    pub y: f32,
}

impl Position for Screen2dVec {
    type Coord = f32;
    fn x(&self) -> f32 {
        self.x
    }
    fn y(&self) -> f32 {
        self.y
    }

    fn new(x: Self::Coord, y: Self::Coord) -> Self {
        Self { x, y }
    }
}

impl Sub for Screen2dVec {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl Add for Screen2dVec {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self::new(self.x + other.x, self.y + other.y)
    }
}
impl AddAssign for Screen2dVec {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl From<Global2dVec> for Screen2dVec {
    fn from(value: Global2dVec) -> Self {
        Self::new(value.x as f32, value.y as f32)
    }
}
impl From<(f32, f32)> for Screen2dVec {
    fn from(value: (f32, f32)) -> Self {
        Self::new(value.0, value.1)
    }
}
impl From<Pos2> for Screen2dVec {
    fn from(value: Pos2) -> Self {
        Self::new(value.x, value.y)
    }
}
impl From<Vec2> for Screen2dVec {
    fn from(value: Vec2) -> Self {
        Self::new(value.x, value.y)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use parameterized::parameterized;

    #[test]
    fn new_and_coordinates() {
        let vec = Screen2dVec::new(12.5, 34.75);
        assert_eq!(vec.x, 12.5);
        assert_eq!(vec.y, 34.75);
        assert_eq!(vec.x(), 12.5);
        assert_eq!(vec.y(), 34.75);
    }

    #[parameterized(
        gx = { 0, 100, -50 },
        gy = { 0, -200, 300 },
        expected_x = { 0.0, 100.0, -50.0 },
        expected_y = { 0.0, -200.0, 300.0 }
    )]
    fn from_global_2d_vec(gx: isize, gy: isize, expected_x: f32, expected_y: f32) {
        let global = Global2dVec::new(gx, gy);
        let screen = Screen2dVec::from(global);
        assert_eq!(screen, Screen2dVec::new(expected_x, expected_y));
    }

    #[parameterized(
        x = { 0.0, 15.5, -42.25 },
        y = { 0.0, -99.125, 7.5 }
    )]
    fn from_tuple(x: f32, y: f32) {
        let screen = Screen2dVec::from((x, y));
        assert_eq!(screen, Screen2dVec::new(x, y));
    }
}
