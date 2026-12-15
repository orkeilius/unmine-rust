use crate::data::chunk::Chunk;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use num_traits::ToPrimitive as _;

#[derive(Debug, PartialEq)]
pub struct MapStat {
    size: Global2dVec,
    mine_density: f32,

    nb_mines: usize,
    nb_generated_cell: usize,
    pub nb_cell_discovered: usize,
}

impl MapStat {
    pub fn new(size: Global2dVec, mine_density: f32) -> Self {
        Self {
            size,
            mine_density,
            nb_mines: 0,
            nb_generated_cell: 0,
            nb_cell_discovered: 0,
        }
    }

    pub fn add_chuck_stat(&mut self, chunk: &Chunk) {
        self.nb_generated_cell += (chunk.size.y as usize + 1) * (chunk.size.x as usize + 1);
        self.nb_mines += chunk.nb_mines as usize;
    }

    pub fn get_nb_generated_mines(&self) -> usize {
        self.nb_mines
    }
    pub fn get_nb_generated_cell(&self) -> usize {
        self.nb_generated_cell
    }

    // return mine + non-generated chunk mines estimate
    pub fn get_nb_mines(&self) -> usize {
        let undiscovered_cell = self.size.area().saturating_sub(self.nb_generated_cell);
        let estimate = ((undiscovered_cell as f64) * (self.mine_density as f64))
            .to_usize()
            .expect("f32 to usize error");
        estimate + self.nb_mines
    }

    pub fn get_cell_to_discover(&self) -> usize {
        let nb_cell = self.size.area();
        nb_cell.saturating_sub(self.get_nb_mines())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::vector::position::Position as _;

    #[test]
    fn new() {
        let size = Global2dVec::new(50, 50);
        let mine_density = 0.55;
        let map = MapStat::new(size, mine_density);
        assert_eq!(
            map,
            MapStat {
                size,
                nb_cell_discovered: 0,
                nb_mines: 0,
                mine_density: 0.55,
                nb_generated_cell: 0
            }
        );
    }

    #[test]
    fn get_nb_discovered_mines() {
        let mut map = MapStat::new(Global2dVec::new(1000, 1000), 0.55);

        assert_eq!(map.get_nb_generated_mines(), 0);
        map.nb_mines = 100;
        assert_eq!(map.get_nb_generated_mines(), 100);
    }

    #[test]
    fn get_nb_discovered_cell() {
        let mut map = MapStat::new(Global2dVec::new(1000, 1000), 0.55);

        assert_eq!(map.get_nb_generated_cell(), 0);
        map.nb_generated_cell = 100;
        assert_eq!(map.get_nb_generated_cell(), 100);
    }

    #[test]
    fn get_nb_mines() {
        let map = MapStat::new(Global2dVec::new(1000, 1000), 0.50);

        assert_eq!(map.get_nb_mines(), 500_000);
    }
}
