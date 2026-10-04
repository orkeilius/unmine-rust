use std::ops::Sub;
use crate::geometry::vector::{Global2dVec, Position};

pub struct camera{
    position: Global2dVec,
    zoom: f64,
}
impl Default for camera{
    fn default() -> camera{
        camera{
            position: Global2dVec::new(0,0),
            zoom: 25.0, // every cell should be 25px per default
        }
    }
}




impl camera{
    pub fn get_screen_space_position(&self,game_position: Global2dVec) -> Global2dVec {
        (game_position - self.position.clone()).scalar_multiply(self.zoom)
    }
}

