use crate::data::cell::CellState;
use crate::data::game_map::GameMap;
use crate::geometry::camera::Camera;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;
use egui::{Color32, Context, Painter, Rect, pos2};

#[derive(Default)]
pub struct Renderer {}

const MOUSE_OVER_COLOR: Color32 = Color32::from_rgba_premultiplied(100, 100, 100, 128);

impl Renderer {
    pub fn render_map(
        &self,
        ctx: &Context,
        painter: &Painter,
        chunk: &mut GameMap,
        camera: &Camera,
    ) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();

        let screen_min = camera.get_nearest_world_position(Screen2dVec::new(0., 0.));

        let screen_size = painter.ctx().content_rect().max;
        let screen_max =
            camera.get_nearest_world_position(Screen2dVec::new(screen_size.x, screen_size.y));

        for x in screen_min.x..screen_max.x + 1 {
            for y in screen_min.y..screen_max.y + 1 {
                let pos = Global2dVec::new(x, y);
                self.render_cell(painter, pos, chunk, camera);
            }
        }

        self.render_hover_mouse(ctx, painter, camera);
    }

    fn render_cell(
        &self,
        painter: &Painter,
        pos: Global2dVec,
        chunk: &mut GameMap,
        camera: &Camera,
    ) {
        let Some(color) = Self::get_cell_color(pos, chunk) else {
            return;
        };
        let screen_pos = camera.get_screen_space_position(pos);
        painter.rect_filled(
            Rect {
                min: pos2(screen_pos.x, screen_pos.y),
                max: pos2(screen_pos.x + camera.zoom, screen_pos.y + camera.zoom),
            },
            0,
            color,
        );
    }

    fn get_cell_color(pos: Global2dVec, map: &mut GameMap) -> Option<Color32> {
        let cell = map.get_cell(pos)?;
        let color = match cell.state() {
            CellState::Hidden => Color32::from_rgb(100, 100, 100),
            CellState::Flagged => Color32::from_rgb(255, 100, 100),
            CellState::Discovered if cell.is_mine() => Color32::from_rgb(255, 0, 0),
            CellState::Discovered => map.get_nb_mine_around(pos).color(),
        };
        Some(color)
    }

    fn render_hover_mouse(&self, ctx: &Context, painter: &Painter, camera: &Camera) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();
        let Some(hovered_cell) = camera.get_mouse_pos_in_game(ctx) else {
            return;
        };

        let screen_pos = camera.get_screen_space_position(hovered_cell);

        painter.rect_filled(
            Rect {
                min: pos2(screen_pos.x, screen_pos.y),
                max: pos2(screen_pos.x + camera.zoom, screen_pos.y + camera.zoom),
            },
            0,
            MOUSE_OVER_COLOR,
        );
    }
}
