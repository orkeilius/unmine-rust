use crate::data::cell::{Cell, CellState};
use crate::data::cell_around::CellAround;
use crate::data::chunk::{CHUNK_MAX_INDEX, CHUNK_SIZE, Chunk};
use crate::data::error::MapError;
use crate::data::map_stat::MapStat;
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position as _;
use log::{trace, warn};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

pub struct GameMap {
    pub size: Global2dVec, // size extend in positive and negative
    pub seed: u64,
    pub mine_density: f32,
    chunks: HashMap<Global2dVec, Rc<RefCell<Chunk>>>,
    discovery_queue: VecDeque<Global2dVec>,
    pub updated_chunck_rerender_queue: HashSet<Global2dVec>,
    pub map_stat: MapStat,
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

const MAX_QUEUE_WORK_BY_FRAME: usize = 10000;

impl GameMap {
    pub fn new(size: Global2dVec, seed: u64, mine_density: f32) -> Self {
        Self {
            size,
            seed,
            mine_density,
            map_stat: MapStat::new(size, mine_density),

            chunks: Default::default(),
            updated_chunck_rerender_queue: Default::default(),
            discovery_queue: Default::default(),
        }
    }
    pub fn get_chunk(&mut self, position: Global2dVec) -> Option<Rc<RefCell<Chunk>>> {
        if !self.chunks.contains_key(&position) {
            let new_chunck = self.generate_chunk(position)?;
            self.chunks
                .insert(position, Rc::from(RefCell::new(new_chunck)));
            self.map_stat
                .add_chuck_stat(&self.chunks[&position].borrow());
        }
        Some(Rc::clone(&self.chunks[&position]))
    }
    fn generate_chunk(&self, position: Global2dVec) -> Option<Chunk> {
        let chunk_size = Chunk2dVec::new(
            Self::chunk_size_1d(position.x, self.size.x),
            Self::chunk_size_1d(position.y, self.size.y),
        );

        if chunk_size.x == 0 || chunk_size.y == 0 {
            return None;
        }
        Some(Chunk::new(
            chunk_size,
            &position,
            &self.mine_density,
            &self.seed,
        ))
    }

    /// Number of cells in the chunk along one axis, minus one.
    fn chunk_size_1d(chunk_pos: isize, map_size: isize) -> u8 {
        let chunk_origin = chunk_pos * CHUNK_SIZE.cast_signed();
        // Map bounds are [-((size - 1) / 2), size / 2].
        let min_global = -((map_size - 1) / 2);
        let max_global = map_size / 2;

        let chunk_start = chunk_origin.max(min_global);
        let chunk_end = (chunk_origin + CHUNK_MAX_INDEX as isize).min(max_global);

        u8::try_from((chunk_end - chunk_start).clamp(0, CHUNK_MAX_INDEX as isize))
            .expect("value is clamped to u8 range")
    }

    /// # Errors
    /// Will throw error when cell are Out of Bounds
    pub fn discover_cell(&mut self, pos: Global2dVec) -> Result<(), MapError> {
        if self.get_cell_state(pos) != Some(CellState::Hidden) {
            return Err(MapError);
        }

        self.set_cell_state(pos, CellState::Discovered)?;
        self.updated_chunck_rerender_queue
            .insert(pos.get_parent_chunk());
        if self.get_cell(pos).ok_or(MapError)?.is_mine() {
            return Ok(());
        }

        self.map_stat.nb_cell_discovered += 1;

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
        if !self.is_in_bounds(&pos) {
            return None;
        }
        let local_pos = Chunk2dVec::from(pos);
        let chunk_position = pos.get_parent_chunk();

        self.get_chunk(chunk_position)?
            .borrow()
            .get_cell(&local_pos)
    }
    fn get_cell_state(&mut self, position: Global2dVec) -> Option<CellState> {
        if !self.is_in_bounds(&position) {
            return None;
        }
        Some(self.get_cell(position)?.state())
    }

    fn set_cell_state(&mut self, pos: Global2dVec, state: CellState) -> Result<(), MapError> {
        let local_pos = Chunk2dVec::from(pos);
        let chunk_position = pos.get_parent_chunk();

        self.get_chunk(chunk_position)
            .ok_or(MapError)?
            .borrow_mut()
            .set_cell(&local_pos, state);
        Ok(())
    }

    pub fn get_nb_mine_around(&mut self, cell_pos: Global2dVec) -> CellAround {
        if !self.is_in_bounds(&cell_pos) {
            return CellAround::Zero;
        }
        CellAround::new(
            DISPLACEMENT_VEC
                .iter()
                .map(|displacement| {
                    self.get_cell(cell_pos + Global2dVec::new(displacement.0, displacement.1))
                })
                .map(|e| e.is_some_and(|c| c.is_mine()))
                .filter(|e| *e)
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

    #[test]
    fn cell_mine_matches_global_position_in_every_chunk() {
        let density = 0.5;
        let seed = 7;
        let mut map = GameMap::new(Global2dVec::new(20, 20), seed, density);

        for x in -9..=10 {
            for y in -9..=10 {
                let pos = Global2dVec::new(x, y);
                let cell = map.get_cell(pos).expect("position is in bounds");
                assert_eq!(
                    cell.is_mine(),
                    Chunk::calculate_cell_mine(&pos, &density, &seed),
                    "mine mismatch at {pos:?}"
                );
            }
        }
    }

    #[test]
    fn chunk_size_is_trimmed_on_both_map_edges() {
        let map = GameMap::new(Global2dVec::new(20, 20), 0, 0.0);

        let negative_chunk = map
            .generate_chunk(Global2dVec::new(-1, -1))
            .expect("no negative chunk");
        assert_eq!(negative_chunk.size, Chunk2dVec::new(8, 8));
        assert_eq!(negative_chunk.offset, Chunk2dVec::new(247, 247));
        assert_eq!(negative_chunk.table.len(), 9 * 9);

        let positive_chunk = map
            .generate_chunk(Global2dVec::new(0, 0))
            .expect("no positive chunk");
        assert_eq!(positive_chunk.size, Chunk2dVec::new(10, 10));
        assert_eq!(positive_chunk.offset, Chunk2dVec::new(0, 0));
        assert_eq!(positive_chunk.table.len(), 11 * 11);
    }

    #[test]
    fn discovery_crosses_chunk_boundary_in_negative_direction() {
        let mut map = GameMap::new(Global2dVec::new(20, 20), 0, 0.0);

        map.discover_cell(Global2dVec::new(0, 0))
            .expect("position is in bounds");
        map.resolve_discovery_queue();

        assert_eq!(
            map.get_cell_state(Global2dVec::new(-5, 0)),
            Some(CellState::Discovered)
        );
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

    #[parameterized(
        pos={5,-5,-4,0,-1,1,33,34,-33,-32},
        size={10,10,10,1,1,1,66,66,66,66},
        expected={true,false,true,true,false,false,true,false,false,true},
    )]
    fn is_in_bounds_1d(pos: isize, size: isize, expected: bool) {
        assert_eq!(GameMap::is_in_bound_1d(pos, size), expected);
    }

    mod get_chunk {
        use super::*;

        #[parameterized(
            pos_x = {0,-1,1,0,0,1},
            pos_y = {0,0,1,2,0,0},
            size = {10,10,10,10,512,512},
            expected={true,true,false,false,true,false}
        )]
        fn bound_check(pos_x: isize, pos_y: isize, size: isize, expected: bool) {
            let mut map = GameMap::new(Global2dVec::new(size, size), 0, 1.0);
            let pos = Global2dVec::new(pos_x, pos_y);

            let output = map.get_chunk(pos);

            assert_eq!(output.is_some(), expected);
        }
    }
}
