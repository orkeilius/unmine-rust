use crate::data::cell::CellState;
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;

pub const CHUNK_SIZE: usize = u8::MAX as usize;

pub struct Chunk {
    pub table: [[CellState; CHUNK_SIZE]; CHUNK_SIZE],
    pub size: Chunk2dVec,
}


