use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position as _;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;
use egui::Context;

pub struct Camera {
    pub position: Screen2dVec,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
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
        let pos = ctx.input(|i| i.pointer.hover_pos())?;

        Some(self.get_nearest_world_position(Screen2dVec::from(pos)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(
        camera_x = {0.,1.,-1.,-1.,30.,0.,-2.},
        camera_y = {0.,1.,-1.,-1.,25.,0.,-2.},
        zoom = {1.,1.,1.,1.,1.,123.,0.25},
        pos_x = { 0, 0, 0 ,27,423,1000,300},
        pos_y = { 0, 0, 0 ,1000,54,2000,450},
        expected_x = { 0., -1., 1., 28.,393.,123000.,75.5},
        expected_y = { 0., -1., 1., 1001.,29.,246000.,113.}
    )]
    fn get_screen_space_position(
        camera_x: f32,
        camera_y: f32,
        zoom: f32,
        pos_x: isize,
        pos_y: isize,
        expected_x: f32,
        expected_y: f32,
    ) {
        let camera = Camera {
            position: Screen2dVec::new(camera_x, camera_y),
            zoom,
        };
        let input = Global2dVec::new(pos_x, pos_y);

        assert_eq!(
            camera.get_screen_space_position(input),
            Screen2dVec::new(expected_x, expected_y)
        );
    }

    #[parameterized(
        camera_x = {0.,1.,-1.,-1.,30.,0.,-2.},
        camera_y = {0.,1.,-1.,-1.,25.,0.,-2.},
        zoom = {1.,1.,1.,1.,1.,123.,0.25},
        expected_x = { 0, 0, 0 ,27,423,1000,300},
        expected_y = { 0, 0, 0 ,1000,54,2000,450},
        pos_x = { 0., -1., 1., 28.,393.,123010.,75.5},
        pos_y = { 0., -1., 1., 1001.,29.,246010.,113.}
    )]
    fn get_nearest_world_position(
        camera_x: f32,
        camera_y: f32,
        zoom: f32,
        pos_x: f32,
        pos_y: f32,
        expected_x: isize,
        expected_y: isize,
    ) {
        let camera = Camera {
            position: Screen2dVec::new(camera_x, camera_y),
            zoom,
        };
        let input = Screen2dVec::new(pos_x, pos_y);

        assert_eq!(
            camera.get_nearest_world_position(input),
            Global2dVec::new(expected_x, expected_y)
        );
    }
}
