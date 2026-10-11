use crate::data::game_map::GameMap;
use crate::geometry::camera::Camera;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;

pub struct GameState {
    pub camera: Camera,
    pub map: GameMap,
}

impl GameState {
    pub fn new(size: Global2dVec, seed: u64, mine_density: f32) -> Self {
        GameState {
            camera: Default::default(),
            map: GameMap::new(size, seed, mine_density),
        }
    }
    
    pub fn update(&mut self) {
        self.map.resolve_discovery_queue()
    }
}
