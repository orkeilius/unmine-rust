use crate::geometry::camera::Camera;
use crate::minesweeper::{Cell, Chunk};
use macroquad::color::{GRAY, RED, WHITE};
use macroquad::prelude::{Color, draw_rectangle};
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::position::Position;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;

#[derive(Default)]
pub struct Renderer {
    pub camera: Camera,
}

impl Renderer {
    pub fn render_chunk(&self, chunk: &Chunk) {
        for x in 0..chunk.size.x() {
            for y in 0..chunk.size.y() {
                let pos = Chunk2dVec::new(x, y);
                self.render_cell(pos, chunk)
            }
        }
    }

    fn render_cell(&self, pos: Chunk2dVec, chunk: &Chunk) {
        let screen_pos = self
            .camera
            .get_screen_space_position(pos.to_global(&chunk.chuck_position));
        draw_rectangle(
            screen_pos.x() as f32,
            screen_pos.y() as f32,
            self.camera.zoom,
            self.camera.zoom,
            Self::get_cell_color(&chunk.get_cell(pos)),
        )
    }

    fn get_cell_color(cell: &Cell) -> Color {
        if !cell.is_discover {
            //TODO : uncomment this (for debug)
            //return GRAY;
        }
        if cell.is_mine {
            return RED;
        }
        WHITE
    }
}
