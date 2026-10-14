use macroquad::ui::root_ui;
use crate::data::game_state::GameState;
use crate::data::screen_state::ScreenState;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;

pub fn title_screen(screen_state: &mut ScreenState) {

    root_ui().label(None, "Title");
    if root_ui().button(None, "play"){
        *screen_state = ScreenState::GameScreen(GameState::new(Global2dVec::new(455, 455), 0, 0.05));
    };
}