use super::GameScreen;
use crate::geometry::vector::position::Position as _;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;
use egui::Context;
use log::info;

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

        self.handle_unzoom(ctx.input(|e| e.smooth_scroll_delta).y, mouse_screen);

        if ctx.input(|e| e.pointer.is_decidedly_dragging()) {
            self.handle_drag(ctx);
        } else {
            self.handle_click(ctx);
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

    fn handle_drag(&mut self, ctx: &Context) {
        self.game_state.camera.position += Screen2dVec::from(ctx.input(|e| e.pointer.delta()))
            .scalar_multiply(-1. / self.game_state.camera.zoom);
    }

    fn handle_click(&mut self, ctx: &Context) {
        let Some(pos) = self.game_state.camera.get_mouse_pos_in_game(ctx) else {
            return;
        };

        if ctx.input(|e| e.pointer.primary_released())
            && let Err(e) = self.game_state.map.discover_cell(pos)
        {
            info!("error on discover cell : {e}");
        }
        if ctx.input(|e| e.pointer.secondary_released())
            && let Err(e) = self.game_state.map.switch_flag(pos)
        {
            info!("error on switch cell : {e}");
        }
    }
}
