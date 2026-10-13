use num_traits::Euclid;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chunk2dVec {
    pub x: u8,
    pub y: u8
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
        let cell_position_of_chunk =  chunk_position.scalar_multiply(255f32);
        Global2dVec {
            x: cell_position_of_chunk.x() + self.x() as isize,
            y: cell_position_of_chunk.y() + self.y() as isize
        }
    }
}

impl From<Global2dVec> for Chunk2dVec {
    fn from(global_position: Global2dVec) -> Self {
        Chunk2dVec::new(
            global_position.x.abs().rem_euclid(255) as u8,
            global_position.y.abs().rem_euclid(255) as u8
        )
    }
}