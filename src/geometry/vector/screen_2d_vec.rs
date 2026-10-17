use crate::geometry::vector::global_2d_vec::Global2dVec;
use std::ops::Sub;
use macroquad::prelude::{screen_width, Texture2D, screen_height};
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

impl Screen2dVec {
    pub fn center_texture(texture: &Texture2D, size: Screen2dVec) -> Screen2dVec {
        Screen2dVec{
            x: screen_width()/2. - (size.x / 2.),
            y: screen_height()/2. - (size.y / 2.),
        }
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
