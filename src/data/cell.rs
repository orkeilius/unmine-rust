#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum CellState {
    #[default]
    Hidden,
    Flagged,
    Discovered,
}
#[derive(PartialEq, Eq, Debug, Default, Copy, Clone)]
pub struct Cell {
    cell_state: CellState,
    is_mine: bool,
}
impl Cell {
    pub fn new(cell_state: CellState, is_mine: bool) -> Self {
        Self {
            cell_state,
            is_mine,
        }
    }
    pub fn is_mine(&self) -> bool {
        self.is_mine
    }
    pub fn state(&self) -> CellState {
        self.cell_state
    }
}

#[cfg(test)]
mod test {
    use crate::data::cell::{Cell, CellState};
    use parameterized::parameterized;

    #[parameterized(val= {true,false})]
    fn is_mine(val: bool) {
        let cell = Cell {
            is_mine: val,
            ..Default::default()
        };
        assert_eq!(cell.is_mine(), val);
    }

    #[parameterized(val= {CellState::Hidden,CellState::Flagged,CellState::Discovered})]
    fn state(val: CellState) {
        let cell = Cell {
            cell_state: val,
            ..Default::default()
        };
        assert_eq!(cell.state(), val);
    }
}
