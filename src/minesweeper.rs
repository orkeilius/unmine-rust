use std::hash::{DefaultHasher, Hash, Hasher};
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;

const CHUNK_SIZE: usize = u8::MAX as usize;

pub struct Chunk {
    table: [[CellInternal; CHUNK_SIZE]; CHUNK_SIZE],
    pub size: Chunk2dVec,
    pub chuck_position: Global2dVec,
    pub mine_density: f32,
    pub seed: u64,
}

#[derive(Copy, Clone, Default)]
struct CellInternal {
    is_discover: bool,
    flagged: bool,
}

#[derive(Debug)]
pub struct Cell {
    pub is_discover: bool,
    pub flagged: bool,
    pub is_mine: bool,
}

impl Chunk {
    pub fn new(
        size: Chunk2dVec,
        chunk_position: Global2dVec,
        mine_density: f32,
        seed: u64,
    ) -> Chunk {
        Chunk {
            table: [[CellInternal::default(); CHUNK_SIZE]; CHUNK_SIZE],
            chuck_position: chunk_position,
            mine_density,
            size,
            seed,
        }
    }

    pub fn get_cell(&self, pos: Chunk2dVec) -> Cell {
        let cell: CellInternal = self.table[pos.x() as usize][pos.y() as usize];
        if !self.size.is_in_bounds(&pos) {
            return Cell {
                is_discover: false,
                is_mine: false,
                flagged: false,
            };
        }

        Cell {
            is_discover: cell.is_discover,
            is_mine: self.calculate_cell_mine(pos), //TODO: this take 2ms per chunk rendering
            flagged: cell.flagged,
        }
    }

    pub fn calculate_cell_mine(&self, cell_pos: Chunk2dVec) -> bool {
        let global_pos = cell_pos.to_global(&self.chuck_position);

        let mut hasher = DefaultHasher::new();
        global_pos.x().hash(&mut hasher);
        global_pos.y().hash(&mut hasher);
        self.seed.hash(&mut hasher);

        let float_hash = hasher.finish() as f32 / u64::MAX as f32;
        float_hash < self.mine_density
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;
    use crate::geometry::vector::position::Position;

    #[test]
    fn get_cell() {
        let chunk = Chunk::new(Chunk2dVec::new(10, 10), Global2dVec::new(10, 10), 1.0, 0);

        assert_matches!(
            chunk.get_cell(Chunk2dVec::new(1, 1)),
            Cell {
                is_discover: false,
                is_mine: true,
                flagged: false,
            }
        );
        assert_matches!(
            chunk.get_cell(Chunk2dVec::new(10, 24)),
            Cell {
                is_discover: false,
                is_mine: false,
                flagged: false,
            }
        );
    }

    mod calculate_cell_mine {
        use crate::geometry::vector::position::Position;
        use super::*;
        #[test]
        fn return_true_on_full() {
            let chunk = Chunk::new(Chunk2dVec::new(10, 10), Global2dVec::new(10, 10), 1.0, 0);
            assert!(chunk.calculate_cell_mine(Chunk2dVec::new(4, 5)));
        }
        #[test]
        fn return_false_on_empty() {
            let chunk = Chunk::new(Chunk2dVec::new(10, 10), Global2dVec::new(10, 10), 0.0, 0);
            assert!(!chunk.calculate_cell_mine(Chunk2dVec::new(4, 5)));
        }

        #[test]
        fn return_same_value_on_cell() {
            let chunk = Chunk::new(Chunk2dVec::new(10, 10), Global2dVec::new(10, 10), 0.5, 0);
            let value = chunk.calculate_cell_mine(Chunk2dVec::new(5, 5));

            for _ in 0..100 {
                assert_eq!(chunk.calculate_cell_mine(Chunk2dVec::new(5, 5)), value);
            }
        }

        #[test]
        fn return_value_depending_on_seed() {
            let chunk1 = Chunk::new(Chunk2dVec::new(10, 10), Global2dVec::new(10, 10), 0.5, 0);
            let value1 = chunk1.calculate_cell_mine(Chunk2dVec::new(5, 5));
            let chunk2 = Chunk::new(Chunk2dVec::new(10, 10), Global2dVec::new(10, 10), 0.5, 1);
            let value2 = chunk2.calculate_cell_mine(Chunk2dVec::new(5, 5));
            assert_ne!(value1, value2);
        }

        #[test]
        fn return_density_return_good_nb_bob() {
            let size = u8::MAX as isize;
            let chunk = Chunk::new(
                Chunk2dVec::new(size as u8, size as u8),
                Global2dVec::new(0, 0),
                0.50,
                1,
            );

            let mut nb_mine: isize = 0;

            for i in 0..size {
                for j in 0..size {
                    if chunk.calculate_cell_mine(Chunk2dVec::new(i as u8, j as u8)) {
                        nb_mine += 1;
                    }
                }
            }
            let margin: isize = 100;
            println!("nb_mine={}", (nb_mine - (size * size) / 2).abs());
            assert!((nb_mine - (size * size) / 2).abs() <= margin);
        }
    }
}
