use macroquad::color::BLACK;
use macroquad::prelude::{clear_background, next_frame};
use crate::geometry::vector::{Chunk2dVec, Global2dVec, Position};
use crate::minesweeper::Chunk;
use crate::rendering::Renderer;

pub async fn unzoom() {
    let chunk = Chunk::new(Chunk2dVec::new(255, 255), Global2dVec::new(0, 0), 0.5, 0);
    let mut renderer = Renderer::default();
    for i in 1..10000000 {
        clear_background(BLACK);

        renderer.render_chunk(&chunk);

        renderer.camera.zoom -= 0.01;
        next_frame().await;
    }
}