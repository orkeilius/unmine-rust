use crate::data::game_state::GameState;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use egui::Context;

pub fn handle_input(ctx: &Context, state: &mut GameState) {
    #[cfg(feature = "profile")]
    puffin::profile_function!();

    let Some(mouse_pos) = state.camera.get_mouse_pos_in_game(ctx) else {
        return;
    };
    if ctx.input(|e| e.pointer.primary_pressed()) {
        handle_discovering(mouse_pos, state);
    }
    if ctx.input(|e| e.pointer.secondary_pressed()) {
        handle_flaging(mouse_pos, state)
    }
}

fn handle_discovering(pos: Global2dVec, state: &mut GameState) {
    let _ = state.map.discover_cell(pos);
}

fn handle_flaging(pos: Global2dVec, state: &mut GameState) {
    let _ = state.map.switch_flag(pos);
}
