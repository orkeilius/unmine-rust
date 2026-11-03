use super::GameScreen;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use egui::Context;

// ## Input
impl GameScreen {
    pub(super) fn handle_input(&mut self, ctx: &Context) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();

        let Some(mouse_pos) = self.game_state.camera.get_mouse_pos_in_game(ctx) else {
            return;
        };
        if ctx.input(|e| e.pointer.primary_pressed()) {
            self.handle_discovering(mouse_pos);
        }
        if ctx.input(|e| e.pointer.secondary_pressed()) {
            self.handle_flagging(mouse_pos);
        }
    }

    fn handle_discovering(&mut self, pos: Global2dVec) {
        let _ = self.game_state.map.discover_cell(pos);
    }

    fn handle_flagging(&mut self, pos: Global2dVec) {
        let _ = self.game_state.map.switch_flag(pos);
    }
}
