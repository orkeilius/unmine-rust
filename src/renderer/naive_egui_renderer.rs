use crate::data::cell::CellState;
use crate::data::game_state::GameState;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position as _;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;
use crate::renderer::renderer::{MOUSE_OVER_COLOR, Renderer};
use crate::screen::game_screen::GameScreen;
use eframe::emath::{Rect, pos2};
use eframe::epaint::Color32;
use egui::{Context, Painter};

#[derive(Default)]
pub struct NaiveEguiRenderer {}

// #renderer
impl Renderer for NaiveEguiRenderer {
    fn render_map(&mut self, state: &mut GameState, ctx: &Context, painter: &Painter) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();

        let screen_min = state
            .camera
            .get_nearest_world_position(Screen2dVec::new(0., 0.));

        let screen_size = painter.ctx().content_rect().max;
        let screen_max = state
            .camera
            .get_nearest_world_position(Screen2dVec::new(screen_size.x, screen_size.y));

        for x in screen_min.x..=screen_max.x {
            for y in screen_min.y..=screen_max.y {
                let pos = Global2dVec::new(x, y);
                self.render_cell(state, painter, pos);
            }
        }

        self.render_hover_mouse(state, ctx, painter);
    }
}
impl NaiveEguiRenderer {
    fn render_cell(&mut self, state: &mut GameState, painter: &Painter, pos: Global2dVec) {
        let Some(color) = self.get_cell_color(state, pos) else {
            return;
        };
        let screen_pos = state.camera.get_screen_space_position(pos);

        self.draw_cell(state, painter, &screen_pos, color);
    }

    fn get_cell_color(&mut self, state: &mut GameState, pos: Global2dVec) -> Option<Color32> {
        let cell = state.map.get_cell(pos)?;
        let color = match cell.state() {
            CellState::Hidden => Color32::from_rgb(100, 100, 100),
            CellState::Flagged => Color32::from_rgb(255, 100, 100),
            CellState::Discovered if cell.is_mine() => Color32::from_rgb(255, 0, 0),
            CellState::Discovered => state.map.get_nb_mine_around(pos).color(),
        };
        Some(color)
    }

    fn render_hover_mouse(&mut self, state: &GameState, ctx: &Context, painter: &Painter) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();
        let Some(hovered_cell) = state.camera.get_mouse_pos_in_game(ctx) else {
            return;
        };

        let screen_pos = state.camera.get_screen_space_position(hovered_cell);

        self.draw_cell(state, painter, &screen_pos, MOUSE_OVER_COLOR);
    }

    fn draw_cell(&self, state: &GameState, painter: &Painter, pos: &Screen2dVec, color: Color32) {
        painter.rect_filled(
            Rect {
                min: pos2(pos.x, pos.y),
                max: pos2(pos.x + state.camera.zoom, pos.y + state.camera.zoom),
            },
            0,
            color,
        );
    }
}
