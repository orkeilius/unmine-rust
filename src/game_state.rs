use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;
use crate::minesweeper::Chunk;
use std::cmp::{min};
use std::collections::HashMap;

pub struct GameState {
    pub size: Global2dVec, // size extend in positive and negative
    pub seed: u64,
    pub nb_cell_discover: u128,
    pub mine_density: f32,
    chunks: HashMap<Global2dVec, Chunk>,
}

impl GameState {
    pub fn new(size: Global2dVec, seed: u64, mine_density: f32) -> Self {
        GameState {
            size,
            seed,
            mine_density,
            nb_cell_discover: 0,
            chunks: Default::default(),
        }
    }

    pub fn get_chunk(&mut self, position: Global2dVec) -> &Chunk {
        if !self.chunks.contains_key(&position) {
            let new_chunck: Chunk = self.generate_chunk(position);
            self.chunks.insert(position, new_chunck);
        }
        self.chunks.get(&position).unwrap()
    }
    fn generate_chunk(&mut self, position: Global2dVec) -> Chunk {
        let max_cell_position = position.scalar_multiply(255.0);
        let max_size_abs = self.size.scalar_multiply(0.5);
        let chunk_size = Chunk2dVec {
            x: (min(max_size_abs.x, max_cell_position.x + 255) % 256) as u8,
            y: (min(max_size_abs.y, max_cell_position.y + 255) % 256) as u8,
        };

        Chunk::new(chunk_size, position, self.mine_density, self.seed)
    }
}
