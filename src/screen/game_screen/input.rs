use super::GameScreen;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position as _;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;
use egui::Context;

const ZOOM_SPEED: f32 = 0.0015;
const MAX_ZOOM: f32 = 256.0;

// ## Input
impl GameScreen {
    pub(super) fn handle_input(&mut self, ctx: &Context) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();

        let Some(mouse_screen) = ctx.input(|e| e.pointer.hover_pos()) else {
            return;
        };
        let mouse_screen = Screen2dVec::from(mouse_screen);
        let mouse_pos = self
            .game_state
            .camera
            .get_nearest_world_position(mouse_screen);

        self.handle_unzoom(ctx.input(|e| e.smooth_scroll_delta).y, mouse_screen);

        if ctx.input(|e| e.pointer.primary_pressed()) {
            self.handle_discovering(mouse_pos);
        }
        if ctx.input(|e| e.pointer.secondary_pressed()) {
            self.handle_flagging(mouse_pos);
        }
    }

    fn handle_unzoom(&mut self, scroll: f32, mouse_screen: Screen2dVec) {
        if scroll == 0. {
            return;
        }

        let camera = &mut self.game_state.camera;

        // zoom is a multiplicative value like decibel
        let zoom_factor = (scroll * ZOOM_SPEED).exp();

        let old_zoom = camera.zoom;
        camera.zoom = (old_zoom * zoom_factor).min(MAX_ZOOM);

        // move camera pos so it stay pin to cursor when zooming
        camera.position += mouse_screen.scalar_multiply(1.0 / old_zoom - 1.0 / camera.zoom);
    }

    fn handle_discovering(&mut self, pos: Global2dVec) {
        let _ = self.game_state.map.discover_cell(pos);
    }

    fn handle_flagging(&mut self, pos: Global2dVec) {
        let _ = self.game_state.map.switch_flag(pos);
    }
}
