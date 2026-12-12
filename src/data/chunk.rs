use crate::data::cell::{Cell, CellState};
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position as _;
use itertools::{Chunks, Itertools as _};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};

pub const CHUNK_SIZE: usize = u8::MAX as usize + 1;
pub const CHUNK_MAX_INDEX: u8 = u8::MAX;

pub struct Chunk {
    pub table: Vec<Cell>,
    pub size: Chunk2dVec,
    // offset for negative chunck
    pub offset: Chunk2dVec,
    pub nb_mines: u32,
}

impl Chunk {
    pub fn new(size: Chunk2dVec, pos: &Global2dVec, mine_density: &f32, seed: &u64) -> Self {
        let offset = Self::local_offset(&size, pos);
        let (table, nb_mines) = Self::generate_table(&size, &offset, pos, mine_density, seed);

        Self {
            table,
            size,
            offset,
            nb_mines,
        }
    }

    fn local_offset(size: &Chunk2dVec, pos: &Global2dVec) -> Chunk2dVec {
        // offset small chunk in negative pos
        Chunk2dVec::new(
            if pos.x < 0 {
                CHUNK_MAX_INDEX - size.x
            } else {
                0
            },
            if pos.y < 0 {
                CHUNK_MAX_INDEX - size.y
            } else {
                0
            },
        )
    }

    fn generate_table(
        size: &Chunk2dVec,
        offset: &Chunk2dVec,
        global_pos: &Global2dVec,
        mine_density: &f32,
        seed: &u64,
    ) -> (Vec<Cell>, u32) {
        let mut nb_mine: u32 = 0;
        let table: Vec<Cell> = (offset.x..=offset.x + size.x)
            .cartesian_product(offset.y..=offset.y + size.y)
            .map(|(x, y)| Chunk2dVec::new(x, y))
            .map(|pos| {
                let is_mine =
                    Self::calculate_cell_mine(&pos.to_global(global_pos), mine_density, seed);
                if is_mine {
                    nb_mine += 1;
                }
                Cell::new(CellState::Hidden, is_mine)
            })
            .collect();

        (table, nb_mine)
    }

    pub fn calculate_cell_mine(cell_pos: &Global2dVec, mine_density: &f32, seed: &u64) -> bool {
        let mut hasher = DefaultHasher::new();
        cell_pos.x().hash(&mut hasher);
        cell_pos.y().hash(&mut hasher);
        seed.hash(&mut hasher);

        let float_hash = hasher.finish() as f64 / u64::MAX as f64;
        float_hash < f64::from(*mine_density)
    }
    fn local_index(&self, pos: &Chunk2dVec) -> Option<usize> {
        if (!self.is_in_local_bound(pos)) {
            return None;
        }

        let x = (pos.x - self.offset.x) as usize;
        let y = (pos.y - self.offset.y) as usize;
        Some(y + x * (usize::from(self.size.y) + 1))
    }

    fn is_in_local_bound(&self, pos: &Chunk2dVec) -> bool {
        Self::is_in_local_bound_1d(self.offset.x, self.size.x, pos.x)
            && Self::is_in_local_bound_1d(self.offset.y, self.size.y, pos.y)
    }
    fn is_in_local_bound_1d(offset: u8, size: u8, pos: u8) -> bool {
        pos >= offset && pos <= offset + size
    }

    pub fn get_cell(&self, pos: &Chunk2dVec) -> Option<Cell> {
        let index = self.local_index(pos)?;
        self.table.get(index).copied()
    }
    pub fn set_cell(&mut self, pos: &Chunk2dVec, state: CellState) {
        let index = self.local_index(pos).expect("cell is outside chunk bounds");
        self.table[index] = Cell::new(state, self.table[index].is_mine());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod generate_mine {
        use super::*;

        fn is_mine_at(chunk: &Chunk, x: u8, y: u8) -> bool {
            chunk
                .get_cell(&Chunk2dVec::new(x, y))
                .expect("position is in bounds")
                .is_mine()
        }

        #[test]
        fn return_true_on_full() {
            let chunk = Chunk::new(Chunk2dVec::new(10, 10), &Global2dVec::new(0, 0), &1., &0);
            assert!(is_mine_at(&chunk, 4, 4));
        }

        #[test]
        fn return_false_on_empty() {
            let chunk = Chunk::new(Chunk2dVec::new(10, 10), &Global2dVec::new(0, 0), &0., &0);
            assert!(!is_mine_at(&chunk, 4, 4));
        }

        #[test]
        fn return_same_value_on_cell() {
            let mut expected: Option<bool> = None;
            for _ in 0..100 {
                let chunk = Chunk::new(Chunk2dVec::new(10, 10), &Global2dVec::new(0, 0), &0.5, &0);
                let value = is_mine_at(&chunk, 4, 4);
                if let Some(expected) = expected {
                    assert_eq!(value, expected);
                } else {
                    expected = Some(value);
                }
            }
        }

        #[test]
        fn return_value_depending_on_seed() {
            let chunk1 = Chunk::new(Chunk2dVec::new(10, 10), &Global2dVec::new(0, 0), &0.5, &0);

            let chunk2 = Chunk::new(Chunk2dVec::new(10, 10), &Global2dVec::new(0, 0), &0.5, &1);

            assert_ne!(chunk1.table, chunk2.table);
        }

        #[test]
        fn return_density_return_good_nb_bob() {
            let size = 100;
            let chunk = Chunk::new(
                Chunk2dVec::new(size, size),
                &Global2dVec::new(0, 0),
                &0.5,
                &0,
            );

            let nb_mine = chunk.table.iter().filter(|cell| cell.is_mine()).count();
            let expected = chunk.table.len() / 2;
            let margin = 200;
            assert!(nb_mine.abs_diff(expected) <= margin);
        }
    }
}
