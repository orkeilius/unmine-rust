use crate::data::cell::{Cell, CellState};
use crate::data::cell_around::CellAround;
use crate::data::chunk::{CHUNK_MAX_INDEX, CHUNK_SIZE, Chunk};
use crate::data::error::MapError;
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position as _;
use log::{trace, warn};
use std::cell::RefCell;
use std::cmp::min;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::rc::Rc;

#[derive(Default)]
pub struct GameMap {
    pub size: Global2dVec, // size extend in positive and negative
    pub seed: u64,
    pub nb_cell_discover: u128,
    pub mine_density: f32,
    chunks: HashMap<Global2dVec, Rc<RefCell<Chunk>>>,
    discovery_queue: VecDeque<Global2dVec>,
    pub updated_chunck_rerender_queue: HashSet<Global2dVec>,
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

const MAX_QUEUE_WORK_BY_FRAME: usize = 1000000;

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
            let new_chunck = self.generate_chunk(position);
            self.chunks
                .insert(position, Rc::from(RefCell::new(new_chunck)));
        }
        Rc::clone(&self.chunks[&position])
    }
    fn generate_chunk(&self, position: Global2dVec) -> Chunk {
        let max_cell_position = position.get_parent_chunk();
        let max_size_abs = self.size.scalar_multiply(0.5);
        let chunk_size = Chunk2dVec::from(Global2dVec {
            x: min(
                max_size_abs.x,
                max_cell_position.x + CHUNK_MAX_INDEX as isize,
            ),
            y: min(
                max_size_abs.y,
                max_cell_position.y + CHUNK_MAX_INDEX as isize,
            ),
        });

        Chunk {
            #[expect(clippy::large_stack_arrays)]
            table: [[CellState::default(); CHUNK_SIZE]; CHUNK_SIZE],
            size: chunk_size,
        }
    }

    /// # Errors
    /// Will throw error when cell are Out of Bounds
    pub fn discover_cell(&mut self, pos: Global2dVec) -> Result<(), MapError> {
        if self.get_cell_state(pos) != Some(CellState::Hidden) {
            return Err(MapError);
        }

        self.set_cell_state(pos, CellState::Discovered)?;

        self.nb_cell_discover += 1;

        if self.get_nb_mine_around(pos) == CellAround::Zero {
            let cells_to_discover: Vec<Global2dVec> = DISPLACEMENT_VEC
                .iter()
                .map(|displacement| pos + Global2dVec::new(displacement.0, displacement.1))
                .filter(|displaced_pos| {
                    self.get_cell(*displaced_pos)
                        .map(|c| c.state() != CellState::Discovered)
                        .unwrap_or(false)
                })
                .collect();

            self.discovery_queue.extend(cells_to_discover);
        }

        self.updated_chunck_rerender_queue
            .insert(pos.get_parent_chunk());
        Ok(())
    }

    pub fn resolve_discovery_queue(&mut self) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();

        let mut resolved = 0usize;
        while let Some(position) = self.discovery_queue.pop_front() {
            if let Err(e) = self.discover_cell(position) {
                warn!("error in discovery_queue: {e:?}");
            }
            resolved += 1;
            if resolved == MAX_QUEUE_WORK_BY_FRAME {
                break;
            }
        }

        #[cfg(feature = "debug_task")]
        trace!("cell in queue : {}", self.discovery_queue.len());
    }

    pub fn get_cell(&mut self, pos: Global2dVec) -> Option<Cell> {
        Some(Cell::new(
            self.get_cell_state(pos)?,
            self.calculate_cell_mine(pos), //TODO: this take 2ms per chunk rendering
        ))
    }
    fn get_cell_state(&mut self, position: Global2dVec) -> Option<CellState> {
        if !self.is_in_bounds(&position) {
            return None;
        }
        let chunk_pos = Chunk2dVec::from(position);
        let chunk_position = position.get_parent_chunk();
        Some(
            self.get_chunk(chunk_position).borrow().table[chunk_pos.x as usize]
                [chunk_pos.y as usize],
        )
    }
    fn set_cell_state(&mut self, position: Global2dVec, state: CellState) -> Result<(), MapError> {
        if !self.is_in_bounds(&position) {
            return Err(MapError);
        }

        let chunk_pos = Chunk2dVec::from(position);
        self.get_chunk(position.get_parent_chunk())
            .borrow_mut()
            .table[chunk_pos.x as usize][chunk_pos.y as usize] = state;
        Ok(())
    }

    pub fn get_nb_mine_around(&mut self, cell_pos: Global2dVec) -> CellAround {
        if !self.is_in_bounds(&cell_pos) {
            return CellAround::Zero;
        }
        CellAround::new(
            DISPLACEMENT_VEC
                .iter()
                .map(|displacement| -> bool {
                    self.calculate_cell_mine(
                        cell_pos + Global2dVec::new(displacement.0, displacement.1),
                    )
                })
                .filter(|b| *b)
                .count(),
        )
    }
    pub fn is_in_bounds(&self, position: &Global2dVec) -> bool {
        Self::is_in_bound_1d(position.x, self.size.x)
            && Self::is_in_bound_1d(position.y, self.size.y)
    }
    fn is_in_bound_1d(pos: isize, size: isize) -> bool {
        // bias because of zero
        // so size 10 = [-4,5] = 10 element
        let bias = isize::from(pos > 0);

        pos.abs() * 2 < size + bias
    }
    pub fn calculate_cell_mine(&self, cell_pos: Global2dVec) -> bool {
        if !self.is_in_bounds(&cell_pos) {
            return false;
        }
        let mut hasher = DefaultHasher::new();
        cell_pos.x().hash(&mut hasher);
        cell_pos.y().hash(&mut hasher);
        self.seed.hash(&mut hasher);

        let float_hash = hasher.finish() as f32 / u64::MAX as f32;
        float_hash < self.mine_density
    }

    /// # Errors
    /// Will return error when cell is Out of Bounds
    pub fn switch_flag(&mut self, pos: Global2dVec) -> Result<(), MapError> {
        let new_statut = match self.get_cell_state(pos) {
            Some(CellState::Flagged) => CellState::Hidden,
            Some(CellState::Hidden) => CellState::Flagged,
            _ => return Err(MapError),
        };
        self.set_cell_state(pos, new_statut).expect("no error");
        self.updated_chunck_rerender_queue
            .insert(pos.get_parent_chunk());
        Ok(())
    }

    pub fn get_nb_cell_to_discover(&self) -> usize {
        let cell_in_map = (self.size.x * self.size.y) as usize;
        let nb_mine_in_map = (cell_in_map as f32 * self.mine_density) as usize;
        cell_in_map - nb_mine_in_map
    }

    pub fn get_cell_in_discovery_queue(&self) -> usize {
        self.discovery_queue.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[test]
    fn get_cell() {
        let mut chunk = GameMap::new(Global2dVec::new(10, 10), 0, 1.0);

        assert_eq!(
            chunk.get_cell(Global2dVec::new(1, 1)).expect("no OoB"),
            Cell::new(CellState::Hidden, true)
        );
        assert_eq!(chunk.get_cell(Global2dVec::new(10, 24)), None);
    }

    mod swich_flag {
        use super::*;
        use parameterized::parameterized;

        #[parameterized(
            val={CellState::Hidden, CellState::Flagged,CellState::Discovered },
            expected={Ok(CellState::Flagged), Ok(CellState::Hidden), Err(MapError)},
        )]
        fn cell_state(val: CellState, expected: Result<CellState, MapError>) {
            let mut chunk = GameMap::new(Global2dVec::new(10, 10), 0, 1.0);
            chunk.set_cell_state(Global2dVec::new(0, 0), val).expect("");

            let result = chunk.switch_flag(Global2dVec::new(0, 0));

            match expected {
                Ok(expected) => {
                    assert_eq!(
                        chunk
                            .get_cell_state(Global2dVec::new(0, 0))
                            .expect("no OoB"),
                        expected
                    );
                    assert_eq!(
                        chunk.updated_chunck_rerender_queue,
                        HashSet::from_iter(vec![Global2dVec::new(0, 0)])
                    );
                }
                Err(_) => assert!(result.is_err()),
            }
        }

        #[test]
        fn out_of_bound() {
            let mut chunk = GameMap::new(Global2dVec::new(10, 10), 0, 1.0);
            assert_eq!(chunk.switch_flag(Global2dVec::new(11, 11)), Err(MapError));
        }
    }
    mod calculate_cell_mine {
        use super::*;
        #[test]
        fn return_true_on_full() {
            let chunk = GameMap::new(Global2dVec::new(10, 10), 0, 1.0);
            assert!(chunk.calculate_cell_mine(Global2dVec::new(4, 4)));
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
            let chunk1 = GameMap::new(Global2dVec::new(20, 20), 0, 0.5);
            let value1 = chunk1.calculate_cell_mine(Global2dVec::new(5, 5));
            let chunk2 = GameMap::new(Global2dVec::new(20, 20), 1, 0.5);
            let value2 = chunk2.calculate_cell_mine(Global2dVec::new(5, 5));
            assert_ne!(value1, value2);
        }

        #[test]
        fn return_density_return_good_nb_bob() {
            let size = u8::MAX as isize;
            let chunk = GameMap::new(Global2dVec::new(size * 2, size * 2), 1, 0.50);

            let mut nb_mine: isize = 0;

            for i in 0..size {
                for j in 0..size {
                    if chunk.calculate_cell_mine(Global2dVec::new(i, j)) {
                        nb_mine += 1;
                    }
                }
            }
            let margin: isize = 100;
            assert!((nb_mine - (size * size) / 2).abs() <= margin);
        }
    }

    #[parameterized(
        pos={5,-5,-4,0,-1,1,33,34,-33,-32},
        size={10,10,10,1,1,1,66,66,66,66},
        expected={true,false,true,true,false,false,true,false,false,true},
    )]
    fn is_in_bounds_1d(pos: isize, size: isize, expected: bool) {
        assert_eq!(GameMap::is_in_bound_1d(pos, size), expected);
    }
}
