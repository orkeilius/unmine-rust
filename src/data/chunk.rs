use crate::data::cell::CellState;
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use std::collections::HashSet;

pub const CHUNK_SIZE: usize = u8::MAX as usize + 1;
pub const CHUNK_MAX_INDEX: u8 = u8::MAX;

pub struct Chunk {
    pub table: [[CellState; CHUNK_SIZE]; CHUNK_SIZE],
    pub size: Chunk2dVec,
    pub mines: HashSet<Chunk2dVec>,
}


