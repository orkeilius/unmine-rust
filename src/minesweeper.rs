use bevy::reflect::tuple::Tuple;
use std::hash::{DefaultHasher, Hash, Hasher};

const CHUNK_SIZE: usize = u8::MAX as usize;

pub struct Chunk {
    table: [[CellInternal; CHUNK_SIZE]; CHUNK_SIZE],
    size: (u8, u8),
    chuck_position: (isize, isize),
    mine_density: f32,
    seed: u64,
}

#[derive(Copy, Clone, Default)]
struct CellInternal {
    is_discover: bool,
}

#[derive(Debug)]
struct Cell {
    is_discover: bool,
    is_mine: bool,
}

impl Chunk {
    pub fn new(
        size: (u8, u8),
        chunk_position: (isize, isize),
        mine_density: f32,
        seed: u64,
    ) -> Chunk {
        Chunk {
            table: [[CellInternal::default(); CHUNK_SIZE]; CHUNK_SIZE],
            chuck_position: chunk_position,
            mine_density,
            size,
            seed: seed,
        }
    }

    pub fn get_cell(&self, pos: (u8, u8)) -> Cell {
        let mut cell: CellInternal = self.table[pos.0 as usize][pos.1 as usize];
        if pos.0 > self.size.0 || pos.1 > self.size.1 {
            return Cell {
                is_discover: false,
                is_mine: false,
            };
        }

        Cell {
            is_discover: cell.is_discover,
            is_mine: self.calculate_cell_mine(pos),
        }
    }

    pub fn calculate_cell_mine(&self, cell_pos: (u8, u8)) -> bool {
        let global_pos = self.get_global_cell_position(cell_pos);

        let mut hasher = DefaultHasher::new();
        global_pos.hash(&mut hasher);
        self.seed.hash(&mut hasher);
        let float_hash = hasher.finish() as f32 / u64::MAX as f32;
        //println!("hash for cell ({},{}) -> {}",cell_pos.0,cell_pos.1,float_hash);
        float_hash < self.mine_density
    }

    pub fn get_global_cell_position(&self, cell_pos: (u8, u8)) -> (isize, isize) {
        let mut global_pos = (
            self.chuck_position.0 * CHUNK_SIZE as isize,
            self.chuck_position.1 * CHUNK_SIZE as isize,
        );

        global_pos.0 += cell_pos.0 as isize;
        global_pos.1 += cell_pos.1 as isize;

        global_pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn get_cell() {
        let chunk = Chunk::new((10, 10), (10, 10), 1.0, 0);

        assert_matches!(
            chunk.get_cell((1, 1)),
            Cell {
                is_discover: false,
                is_mine: true
            }
        );
        assert_matches!(
            chunk.get_cell((10, 24)),
            Cell {
                is_discover: false,
                is_mine: false
            }
        );
    }

    mod calculate_cell_mine {
        use super::*;
        #[test]
        fn return_true_on_full() {
            let chunk = Chunk::new((10, 10), (10, 10), 1.0, 0);
            assert!(chunk.calculate_cell_mine((5, 1)));
        }
        #[test]
        fn return_false_on_empty() {
            let chunk = Chunk::new((10, 10), (10, 10), 0.0, 0);
            assert!(!chunk.calculate_cell_mine((4, 5)));
        }

        #[test]
        fn return_same_value_on_cell() {
            let chunk = Chunk::new((10, 10), (10, 10), 0.5, 0);
            let value = chunk.calculate_cell_mine((5, 5));

            for i in 0..100 {
                assert_eq!(chunk.calculate_cell_mine((5, 5)), value);
            }
        }

        #[test]
        fn return_value_depending_on_seed() {
            let chunk1 = Chunk::new((10, 10), (10, 10), 0.5, 0);
            let value1 = chunk1.calculate_cell_mine((5, 5));
            let chunk2 = Chunk::new((10, 10), (10, 10), 0.5, 1);
            let value2 = chunk2.calculate_cell_mine((5, 5));
            assert_ne!(value1, value2);
        }

        #[test]
        fn return_density_return_good_nb_bob() {
            let size = u8::MAX as isize;
            let chunk = Chunk::new((size as u8, size as u8), (0, 0), 0.50, 1);

            let mut nb_mine: isize = 0;

            for i in 0..size {
                for j in 0..size {
                    if chunk.calculate_cell_mine((i as u8, j as u8)) {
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
