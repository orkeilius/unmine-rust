use macroquad::prelude::*;
use crate::rendering::Renderer;
use macroquad::prelude::{BLACK, clear_background, next_frame};
use crate::game_state::GameState;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;

pub mod geometry;
mod minesweeper;
pub mod rendering;
pub mod benchmark;
pub mod game_state;

fn window_conf() -> Conf {
    Conf {
        sample_count: 0,
        platform: miniquad::conf::Platform {
            swap_interval: Some(0), // 0: unlimited fps
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    #[cfg(feature = "benchmark")]
    benchmark::rendering::unzoom().await;

    #[cfg(not(feature = "benchmark"))]
    game_loop().await;
}

async fn game_loop() {
    let mut game_state = GameState::new(Global2dVec::new(255, 255), 0, 0.5);
    let renderer = Renderer::default();
    loop {
        clear_background(BLACK);

        renderer.render_chunk(&game_state.get_chunk(Global2dVec::new(0, 0)), &game_state.camera);

        game_state.camera.zoom -= 0.01;
        //renderer.camera.position.y += 1;
        macroquad_profiler::profiler(Default::default());
        next_frame().await;
    }
}
