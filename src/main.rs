use crate::geometry::vector::{Chunk2dVec, Global2dVec, Position};
use crate::minesweeper::Chunk;
use crate::rendering::Renderer;
use macroquad::prelude::{BLACK, clear_background, next_frame};

pub mod geometry;
mod minesweeper;
pub mod rendering;

#[macroquad::main("MyGame")]
async fn main() {
    let chunk = Chunk::new(Chunk2dVec::new(255, 255), Global2dVec::new(0, 0), 0.5, 0);
    let mut renderer = Renderer::default();
    loop {
        clear_background(BLACK);

        renderer.render_chunk(&chunk);

        renderer.camera.zoom -= 0.01;
        //renderer.camera.position.y += 1;
        next_frame().await;
    }
}
