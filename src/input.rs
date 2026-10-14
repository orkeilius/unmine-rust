use macroquad::input::{is_mouse_button_pressed, MouseButton};
use crate::data::game_state::GameState;
use crate::geometry::vector::global_2d_vec::Global2dVec;

pub fn handle_input(state: &mut GameState){
    let mouse_pos = state.camera.get_mouse_pos_in_game();
    if is_mouse_button_pressed(MouseButton::Left) {
       handle_discovering(mouse_pos,state);
    }
    if is_mouse_button_pressed(MouseButton::Right) { 
        handle_flaging(mouse_pos,state)
    }
}

fn handle_discovering(pos: Global2dVec, state: &mut GameState) {
    let _ = state.map.discover_cell(pos);
}

fn handle_flaging(pos: Global2dVec, state: &mut GameState) {
   let _ =state.map.switch_flag(pos);
}