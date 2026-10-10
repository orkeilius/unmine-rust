use crate::data::cell::{Cell, CellState};
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;
use std::hash::{DefaultHasher, Hash, Hasher};

pub const CHUNK_SIZE: usize = u8::MAX as usize;

pub struct Chunk {
    pub table: [[CellState; CHUNK_SIZE]; CHUNK_SIZE],
    pub size: Chunk2dVec,
}


