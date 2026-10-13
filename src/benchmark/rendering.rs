use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;
use crate::rendering::Renderer;
use macroquad::color::BLACK;
use macroquad::prelude::{clear_background, next_frame};
use crate::data::game_state::GameState;

pub async fn unzoom() {

    let mut game_state = GameState::new(Global2dVec::new(255, 255), 0, 0.5);
    let renderer = Renderer::default();
    for _ in 1..10000 {
        clear_background(BLACK);

        renderer.render_map(&mut game_state.map, &game_state.camera);

        game_state.camera.zoom -= 0.01;
        next_frame().await;
    }
}