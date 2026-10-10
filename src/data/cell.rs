use crate::data::chunk::Chunk;
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;

#[derive(Clone, Copy, PartialEq, Eq, Default,Debug)]
pub enum CellState { #[default] Hidden, Flagged, Discovered }
#[derive(PartialEq,Debug)]
pub struct Cell {
    cell_state: CellState,
    is_mine: bool,
}
impl Cell {
    pub fn new(cell_state: CellState, is_mine: bool) -> Self {
        Self { cell_state, is_mine }
    }
    pub fn is_mine(&self) -> bool {
        self.is_mine
    }
    pub fn state(&self) -> CellState {
        self.cell_state
    }
}