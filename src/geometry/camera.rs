use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;
use egui::{Context, Pos2};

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

    pub fn get_nearest_world_position(&self, screen_position: Screen2dVec) -> Global2dVec {
        Global2dVec::from(screen_position.scalar_multiply(1.0 / self.zoom) + self.position)
    }
    pub fn get_mouse_pos_in_game(&self, ctx: &Context) -> Option<Global2dVec> {
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
            return None;
        };

        Some(self.get_nearest_world_position(Screen2dVec::from(pos)))
    }
}
