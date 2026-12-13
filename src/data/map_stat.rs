use crate::data::chunk::Chunk;
use crate::geometry::vector::global_2d_vec::Global2dVec;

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

    pub fn get_nb_discovered_mines(&self) -> usize {
        self.nb_mines
    }
    pub fn get_nb_discovered_cell(&self) -> usize {
        self.nb_generated_cell
    }

    // return mine + non-generated chunk mines estimate
    pub fn get_nb_mines(&self) -> usize {
        println!(
            "MapStat get_nb_discovered_mines: {}/{}",
            self.nb_mines,
            (self.size.x as usize) * (self.size.y as usize)
        );
        let undiscovered_cell =
            (self.size.x as usize) * (self.size.y as usize) - self.nb_generated_cell;
        let estimate = ((undiscovered_cell as f64) * (self.mine_density as f64)) as usize;
        estimate + self.nb_mines
    }

    pub fn get_cell_to_discover(&self) -> usize {
        let nb_cell = (self.size.x * self.size.y) as usize;
        nb_cell - self.get_nb_mines()
    }
}
