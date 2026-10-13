use crate::data::cell::{Cell, CellState};
use crate::data::chunk::{CHUNK_SIZE, Chunk};
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;
use std::cell::RefCell;
use std::cmp::{min};
use std::collections::{HashMap, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use crate::data::cell_around::CellAround;

#[derive(Default)]
pub struct GameMap {
    pub size: Global2dVec, // size extend in positive and negative
    pub seed: u64,
    pub nb_cell_discover: u128,
    pub mine_density: f32,
    chunks: HashMap<Global2dVec, Rc<RefCell<Chunk>>>,
    discovery_queue: VecDeque<Global2dVec>,
}

const DISPLACEMENT_VEC: [(isize, isize); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

const MAX_QUEUE_WORK_BY_FRAME:usize = 100;

impl GameMap {
    pub fn new(size: Global2dVec, seed: u64, mine_density: f32) -> Self {
        Self {
            size,
            seed,
            mine_density,
            ..Default::default()
        }
    }
    pub fn get_chunk(&mut self, position: Global2dVec) -> Rc<RefCell<Chunk>> {
        if !self.chunks.contains_key(&position) {
            let new_chunck: Chunk = self.generate_chunk(position);
            self.chunks
                .insert(position, Rc::from(RefCell::new(new_chunck)));
        }
        self.chunks.get(&position).unwrap().clone()
    }
    fn generate_chunk(&mut self, position: Global2dVec) -> Chunk {
        let max_cell_position = Global2dVec::get_chunk_of_pos(position);
        let max_size_abs = self.size.scalar_multiply(0.5);
        let chunk_size = Chunk2dVec {
            x: (min(max_size_abs.x, max_cell_position.x + 255) % 256) as u8,
            y: (min(max_size_abs.y, max_cell_position.y + 255) % 256) as u8,
        };

        Chunk {
            table: [[CellState::default(); CHUNK_SIZE]; CHUNK_SIZE],
            size: chunk_size,
        }
    }

    pub fn discover_cell(&mut self, pos: Global2dVec) {
        if self.get_cell_state(pos) != CellState::Hidden {return}

        self.set_cell_state(pos, CellState::Discovered);

        if self.get_nb_mine_around(pos) == CellAround::Zero {
            let cells_to_discover: Vec<Global2dVec> = DISPLACEMENT_VEC
                .iter()
                .map(|displacement| pos + Global2dVec::new(displacement.0, displacement.1))
                .filter(|displaced_pos| {
                    self.get_cell(*displaced_pos).state() != CellState::Discovered
                })
                .collect();

            self.discovery_queue.extend(cells_to_discover);
        }
    }

    pub fn resolve_discovery_queue(&mut self) {
        let mut resolved = 0usize;
        while let Some(position) = self.discovery_queue.pop_front() {
            self.discover_cell(position);
            resolved += 1;
            if resolved == MAX_QUEUE_WORK_BY_FRAME {break}
        }

        #[cfg(feature = "debug_task")]
        println!("cell in queue : {}",self.discovery_queue.len());
    }

    pub fn flag_cell(&mut self, pos: Global2dVec) {
        self.set_cell_state(pos, CellState::Flagged);
    }

    pub fn get_cell(&mut self, pos: Global2dVec) -> Cell {
        if !self.is_in_bounds(&pos) {
            return Cell::new(CellState::Discovered, false);
        }

        Cell::new(
            self.get_cell_state(pos),
            self.calculate_cell_mine(pos), //TODO: this take 2ms per chunk rendering
        )
    }
    fn get_cell_state(&mut self, position: Global2dVec) -> CellState {
        if !self.is_in_bounds(&position) {return CellState::Discovered;}
        let chunk_pos = Chunk2dVec::from(position);
        let chunk_position = Global2dVec::get_chunk_of_pos(position);
        self.get_chunk(chunk_position).borrow().table[chunk_pos.x as usize][chunk_pos.y as usize]
    }
    fn set_cell_state(&mut self, position: Global2dVec, state: CellState) {
        if !self.is_in_bounds(&position) {
            return;
        }

        let chunk_pos = Chunk2dVec::from(position);
        self.get_chunk(Global2dVec::get_chunk_of_pos(position))
            .borrow_mut()
            .table[chunk_pos.x as usize][chunk_pos.y as usize] = state;
    }

    pub fn get_nb_mine_around(&mut self, cell_pos: Global2dVec) -> CellAround {
        if !self.is_in_bounds(&cell_pos) {return CellAround::Zero;}
        CellAround::new(
        DISPLACEMENT_VEC
            .iter()
            .map(|displacement| -> bool {
                self.calculate_cell_mine(
                    cell_pos + Global2dVec::new(displacement.0, displacement.1),
                )
            })
            .filter(|b| *b)
            .count() )
    }
    pub fn is_in_bounds(&self, position: &Global2dVec) -> bool {
        position.x.abs() < self.size.x / 2 && position.y.abs() < self.size.y / 2
    }

    pub fn calculate_cell_mine(&self, cell_pos: Global2dVec) -> bool {
        let mut hasher = DefaultHasher::new();
        cell_pos.x().hash(&mut hasher);
        cell_pos.y().hash(&mut hasher);
        self.seed.hash(&mut hasher);

        let float_hash = hasher.finish() as f32 / u64::MAX as f32;
        float_hash < self.mine_density
    }

    pub fn switch_flag(&mut self, pos :Global2dVec) {
        let new_statut = match self.get_cell_state(pos) {
            CellState::Flagged => CellState::Hidden,
            CellState::Hidden => CellState::Flagged,
            CellState::Discovered => CellState::Discovered
        };
        self.set_cell_state(pos, new_statut);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::vector::position::Position;

    #[test]
    fn get_cell() {
        let mut chunk = GameMap::new(Global2dVec::new(10, 10), 0, 1.0);

        assert_eq!(
            chunk.get_cell(Global2dVec::new(1, 1)),
            Cell::new(CellState::Hidden, true)
        );
        assert_eq!(
            chunk.get_cell(Global2dVec::new(10, 24)),
            Cell::new(CellState::Hidden, false)
        );
    }

    mod calculate_cell_mine {
        use super::*;
        #[test]
        fn return_true_on_full() {
            let chunk = GameMap::new(Global2dVec::new(10, 10), 0, 1.0);
            assert!(chunk.calculate_cell_mine(Global2dVec::new(4, 5)));
        }
        #[test]
        fn return_false_on_empty() {
            let chunk = GameMap::new(Global2dVec::new(10, 10), 0, 0.0);
            assert!(!chunk.calculate_cell_mine(Global2dVec::new(4, 5)));
        }

        #[test]
        fn return_same_value_on_cell() {
            let chunk = GameMap::new(Global2dVec::new(10, 10), 0, 0.5);
            let value = chunk.calculate_cell_mine(Global2dVec::new(5, 5));

            for _ in 0..100 {
                assert_eq!(chunk.calculate_cell_mine(Global2dVec::new(5, 5)), value);
            }
        }

        #[test]
        fn return_value_depending_on_seed() {
            let chunk1 = GameMap::new(Global2dVec::new(10, 10), 0, 0.5);
            let value1 = chunk1.calculate_cell_mine(Global2dVec::new(5, 5));
            let chunk2 = GameMap::new(Global2dVec::new(10, 10), 1, 0.5);
            let value2 = chunk2.calculate_cell_mine(Global2dVec::new(5, 5));
            assert_ne!(value1, value2);
        }

        #[test]
        fn return_density_return_good_nb_bob() {
            let size = u8::MAX as isize;
            let chunk = GameMap::new(Global2dVec::new(0, 0), 1, 0.50);

            let mut nb_mine: isize = 0;

            for i in 0..size {
                for j in 0..size {
                    if chunk.calculate_cell_mine(Global2dVec::new(i, j)) {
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
