use macroquad::color::BLACK;
use macroquad::prelude::{clear_background};
use macroquad::telemetry::ZoneGuard;
use crate::data::screen_state::ScreenState;
use crate::input::handle_input;
use crate::rendering::Renderer;

pub fn game_screen(screen_state: &mut ScreenState) {
    let ScreenState::GameScreen(game_state) = screen_state else {return};

    let guard = ZoneGuard::new("main");

    clear_background(BLACK);

    handle_input(game_state);
    game_state.update();
    Renderer::default().render_map(&mut game_state.map, &game_state.camera);

    game_state.camera.zoom -= 0.0001;
}