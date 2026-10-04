use std::fmt::Debug;
use std::ops::Sub;
use num_traits::{Num, NumCast};

pub trait Position {
    type Coord: Num + NumCast + Copy + PartialOrd + Debug;
    fn x(&self) -> Self::Coord;
    fn y(&self) -> Self::Coord;
    fn new(x: Self::Coord, y: Self::Coord) -> Self;

    fn is_in_bounds<P: Position<Coord=Self::Coord>>(&self, other: &P) -> bool {
        self.x() >= other.x() && self.y() >= other.y()
    }

    fn scalar_multiply(&self, scalar: f64) -> Self where Self: Sized {
        let x_f64: f64 = NumCast::from(self.x()).unwrap();
        let y_f64: f64 = NumCast::from(self.y()).unwrap();

        Self::new(
            NumCast::from(x_f64 * scalar).unwrap(),
            NumCast::from(y_f64 * scalar).unwrap()
        )
    }
}
impl Sub for Global2dVec {
    type Output = Self;
    fn sub(self, other: Self) -> Self::Output {
        Self::new(self.x - other.x, self.y - other.y)

    }


}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Global2dVec {
    x:isize,
    y:isize,
}

impl Position for Global2dVec {
    type Coord = isize;
    fn x(&self) ->  isize { self.x }
    fn y(&self) ->  isize { self.y }
    fn new(x: isize, y: isize) -> Self {
        Global2dVec { x, y }
    }

}


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chunk2dVec {
    x: u8,
    y: u8
}
impl Position for Chunk2dVec {
    type Coord = u8;
    fn x(&self) ->  u8 { self.x }
    fn y(&self) ->  u8 { self.y }

    fn new(x: Self::Coord, y: Self::Coord) -> Self {
        Chunk2dVec { x, y }
    }
}

impl Chunk2dVec {
    pub fn to_global(&self, chunk_position: &Global2dVec) -> Global2dVec {
        let cell_position_of_chunk =  chunk_position.scalar_multiply(255f64);
        Global2dVec {
            x: cell_position_of_chunk.x() + self.x() as isize,
            y: cell_position_of_chunk.y() + self.y() as isize
        }
    }
}