use crate::geometry::vector::{Global2dVec, Position};

pub struct Camera {
    pub position: Global2dVec,
    pub zoom: f32,
}
impl Default for Camera {
    fn default() -> Camera {
        Camera {
            position: Global2dVec::new(0, 0),
            zoom: 25.0, // every cell should be 25px per default
        }
    }
}

impl Camera {
    pub fn get_screen_space_position(&self, game_position: Global2dVec) -> Global2dVec {
        (game_position - self.position).scalar_multiply(self.zoom)
    }
}
