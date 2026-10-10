use macroquad::color::{RED, WHITE};
use macroquad::prelude::{Color, draw_rectangle};
use crate::data::cell::Cell;
use crate::data::chunk::Chunk;
use crate::geometry::camera::Camera;
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::position::Position;

#[derive(Default)]
pub struct Renderer {
}

const MOUSE_OVER_COLOR: Color = Color::new(0.5, 0.5, 0.5, 0.5);

impl Renderer {
    pub fn render_chunk(&self, chunk: &Chunk, camera: &Camera) {
        for x in 0..chunk.size.x() {
            for y in 0..chunk.size.y() {
                let pos = Chunk2dVec::new(x, y);
                self.render_cell(pos, chunk, camera);
            }
        }
        self.render_hover_mouse(camera);
    }

    fn render_cell(&self, pos: Chunk2dVec, chunk: &Chunk, camera: &Camera) {
        let screen_pos = camera
            .get_screen_space_position(pos.to_global(&chunk.chuck_position));
        draw_rectangle(
            screen_pos.x(),
            screen_pos.y(),
            camera.zoom,
            camera.zoom,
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

    fn render_hover_mouse(&self, camera: &Camera) {
        let hovered_cell = camera.get_mouse_pos_in_game();


        let screen_pos = camera
            .get_screen_space_position(hovered_cell);
        draw_rectangle(
            screen_pos.x(),
            screen_pos.y(),
            camera.zoom,
            camera.zoom,
            MOUSE_OVER_COLOR,
        )
    }
}