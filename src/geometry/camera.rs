use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;

pub struct Camera {
    pub position: Screen2dVec,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Camera {
        Camera {
            position: Screen2dVec::new(0.0, 0.0),
            zoom: 25.0, // every cell should be 25px per default
        }
    }
}

impl Camera {
    pub fn get_screen_space_position(&self, game_position: Global2dVec) -> Screen2dVec {
        (Screen2dVec::from(game_position) - self.position).scalar_multiply(self.zoom)
    }
}
