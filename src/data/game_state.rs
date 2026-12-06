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
}
