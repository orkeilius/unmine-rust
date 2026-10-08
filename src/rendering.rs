use crate::geometry::camera::Camera;
use crate::minesweeper::{Cell, Chunk};
use macroquad::color::{RED, WHITE};
use macroquad::input::mouse_position;
use macroquad::prelude::{Color, draw_rectangle};
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::position::Position;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;

#[derive(Default)]
pub struct Renderer {
    pub camera: Camera,
}

const MOUSE_OVER_COLOR: Color = Color::new(0.5, 0.5, 0.5, 0.5);

impl Renderer {
    pub fn render_chunk(&self, chunk: &Chunk) {
        for x in 0..chunk.size.x() {
            for y in 0..chunk.size.y() {
                let pos = Chunk2dVec::new(x, y);
                self.render_cell(pos, chunk)
            }
        }
        self.render_hover_mouse(Screen2dVec::from(mouse_position()));
    }

    fn render_cell(&self, pos: Chunk2dVec, chunk: &Chunk) {
        let screen_pos = self
            .camera
            .get_screen_space_position(pos.to_global(&chunk.chuck_position));
        draw_rectangle(
            screen_pos.x(),
            screen_pos.y(),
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

    fn render_hover_mouse(&self,mouse_pos : Screen2dVec){
        let hovered_cell = self.camera.get_nearest_world_position(mouse_pos);


        let screen_pos = self
            .camera
            .get_screen_space_position(hovered_cell);
        draw_rectangle(
            screen_pos.x(),
            screen_pos.y(),
            self.camera.zoom,
            self.camera.zoom,
            MOUSE_OVER_COLOR,
        )
    }
}