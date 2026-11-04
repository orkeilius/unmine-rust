use crate::data::game_map::GameMap;
use crate::geometry::camera::Camera;
use crate::geometry::vector::global_2d_vec::Global2dVec;

pub struct GameState {
    pub camera: Camera,
    pub map: GameMap,
}

impl GameState {
    pub fn new(size: Global2dVec, seed: u64, mine_density: f32) -> Self {
        Self {
            camera: Default::default(),
            map: GameMap::new(size, seed, mine_density),
        }
    }

    pub fn update(&mut self) {
        self.map.resolve_discovery_queue();
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::data::cell::CellState;
    use crate::geometry::vector::position::Position as _;
    use crate::geometry::vector::screen_2d_vec::Screen2dVec;
    use parameterized::parameterized;

    #[parameterized(
        size_x = { 10, 50, 100 },
        size_y = { 10, 50, 100 },
        seed = { 0, 42, 12345 },
        mine_density = { 0.0, 0.25, 0.5 }
    )]
    fn new(size_x: isize, size_y: isize, seed: u64, mine_density: f32) {
        let size = Global2dVec::new(size_x, size_y);
        let game_state = GameState::new(size, seed, mine_density);

        assert_eq!(game_state.map.size, size);
        assert_eq!(game_state.map.seed, seed);
        assert_eq!(game_state.map.mine_density, mine_density);
        assert_eq!(game_state.camera.position, Screen2dVec::new(0.0, 0.0));
        assert_eq!(game_state.camera.zoom, 25.0);
    }

    #[parameterized(
        initial_pos = {
            Global2dVec::new(0, 0),
            Global2dVec::new(1, 1),
            Global2dVec::new(-1, -1),
        },
        neighbor_pos = {
            Global2dVec::new(0, 1),
            Global2dVec::new(1, 2),
            Global2dVec::new(-1, 0),
        }
    )]
    fn update(initial_pos: Global2dVec, neighbor_pos: Global2dVec) {
        let mut game_state = GameState::new(Global2dVec::new(20, 20), 0, 0.0);
        game_state
            .map
            .discover_cell(initial_pos)
            .expect("cell discovering error in test");
        assert_eq!(
            game_state
                .map
                .get_cell(neighbor_pos)
                .expect("should get cell")
                .state(),
            CellState::Hidden
        );

        game_state.update();

        assert_eq!(
            game_state
                .map
                .get_cell(neighbor_pos)
                .expect("should get cell")
                .state(),
            CellState::Discovered
        );
    }
}
