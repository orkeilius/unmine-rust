use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;
use crate::rendering::Renderer;
use data::game_state::GameState;
use macroquad::prelude::*;
use macroquad::prelude::{BLACK, clear_background, next_frame};
use macroquad::telemetry::ZoneGuard;
use crate::input::handle_input;

pub mod geometry;
pub mod rendering;
pub mod benchmark;
pub mod data;
pub mod input;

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
    let mut game_state = GameState::new(Global2dVec::new(455, 455), 0, 0.05);
    let renderer = Renderer::default();
    game_state.camera.zoom = 10.0;
    loop {
        let guard = ZoneGuard::new("main");
        clear_background(BLACK);

        handle_input(&mut game_state);
        game_state.update();
        renderer.render_map(&mut game_state.map, &game_state.camera);

        game_state.camera.zoom -= 0.0001;
        std::mem::drop(guard);
        //renderer.camera.position.y += 1;
        macroquad_profiler::profiler(Default::default());
        next_frame().await;
    }
}
