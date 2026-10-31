use eframe::wgpu::Color;
use crate::data::cell::CellState;
use crate::data::game_map::GameMap;
use crate::geometry::camera::Camera;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;

#[derive(Default)]
pub struct Renderer {
}

// TODO: const MOUSE_OVER_COLOR: Color = Color::new(0.5, 0.5, 0.5, 0.5);

impl Renderer {
    pub fn render_map(&self, chunk: &mut GameMap, camera: &Camera) {
        //TODO: let guard = ZoneGuard::new("map rendering");
        for x in 0..chunk.size.x {
            for y in 0..chunk.size.y {
                let pos = Global2dVec::new(x, y);
                self.render_cell(pos, chunk, camera);
            }
        }

        //TODO: drop(guard);
        self.render_hover_mouse(camera);
    }

    fn render_cell(&self, pos: Global2dVec, chunk: &mut GameMap, camera: &Camera) {
        let Some(color) = Self::get_cell_color(pos, chunk) else {return};
        let screen_pos = camera
            .get_screen_space_position(pos);
        //TODO: draw_rectangle(
        //     screen_pos.x(),
        //     screen_pos.y(),
        //     camera.zoom,
        //     camera.zoom,
        //     color,
        // )
    }

    fn get_cell_color(pos: Global2dVec, map: &mut GameMap) -> Option<Color> {
        let cell = map.get_cell(pos)?;
        None
        //TODO let color = match cell.state() {
        //     CellState::Hidden => GRAY,
        //     CellState::Flagged => PINK,
        //     CellState::Discovered if cell.is_mine() => RED,
        //     CellState::Discovered => map.get_nb_mine_around(pos).color(),
        // };
        // Some(color)
    }

    fn render_hover_mouse(&self, camera: &Camera) {
        let hovered_cell = camera.get_mouse_pos_in_game();


        let screen_pos = camera
            .get_screen_space_position(hovered_cell);
        // TODO: draw_rectangle(
        //     screen_pos.x(),
        //     screen_pos.y(),
        //     camera.zoom,
        //     camera.zoom,
        //     MOUSE_OVER_COLOR,
        // )
    }
}