use macroquad::prelude::*;
use macroquad::prelude::{next_frame};
use crate::screen::screen_navigator::ScreenNavigator;

pub mod geometry;
pub mod rendering;
pub mod benchmark;
pub mod data;
pub mod input;
pub mod screen;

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
    let mut navigator = ScreenNavigator::new().await;
    loop {
        navigator.render().await;
        macroquad_profiler::profiler(Default::default());
        next_frame().await;
    }
}
