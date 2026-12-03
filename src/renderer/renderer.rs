use crate::data::cell::CellState;
use crate::data::chunk::{CHUNK_MAX_INDEX, CHUNK_SIZE};
use crate::data::game_state::GameState;
use crate::geometry::vector::chunk_2d_vec::Chunk2dVec;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position as _;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;
use eframe::emath::{Rect, pos2};
use eframe::epaint::{Color32, Pos2};
use egui::{ColorImage, Context, Id, ImageData, Painter, TextureHandle, TextureOptions};
use std::collections::HashMap;

pub const MOUSE_OVER_COLOR: Color32 = Color32::from_rgba_premultiplied(100, 100, 100, 128);
#[derive(Default)]
pub struct Renderer {
    chunk_buffer: HashMap<Global2dVec, TextureHandle>,
}

// #renderer
impl Renderer {
    pub(crate) fn render_map(&mut self, state: &mut GameState, ctx: &Context, painter: &Painter) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();

        let screen_min = state
            .camera
            .get_nearest_world_position(Screen2dVec::new(0., 0.))
            .get_parent_chunk();

        let screen_size = painter.ctx().content_rect().max;
        let screen_max = state
            .camera
            .get_nearest_world_position(Screen2dVec::new(screen_size.x, screen_size.y))
            .get_parent_chunk();

        for x in screen_min.x..=screen_max.x {
            for y in screen_min.y..=screen_max.y {
                let pos = Global2dVec::new(x, y);
                self.draw_chunk(state, painter, pos);
            }
        }

        self.render_hover_mouse(state, ctx, painter);
    }

    fn draw_chunk(&mut self, state: &mut GameState, painter: &Painter, pos: Global2dVec) {
        let texture = self.get_chunk_buffer(state, painter, pos);

        let next_chunk_pos = Global2dVec::new(1, 1) + pos;

        let chunk_min_pos = state
            .camera
            .get_screen_space_position(Chunk2dVec::new(0, 0).to_global(&pos));
        let chunk_max_pos = state
            .camera
            .get_screen_space_position(Chunk2dVec::new(0, 0).to_global(&next_chunk_pos));

        if texture.is_none() {
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2 {
                        x: chunk_min_pos.x,
                        y: chunk_min_pos.y,
                    },
                    Pos2 {
                        x: chunk_max_pos.x,
                        y: chunk_max_pos.y,
                    },
                ),
                0,
                Color32::DARK_GRAY,
            );
            return;
        }

        painter.image(
            texture.unwrap().id(),
            Rect::from_min_max(
                Pos2 {
                    x: chunk_min_pos.x,
                    y: chunk_min_pos.y,
                },
                Pos2 {
                    x: chunk_max_pos.x,
                    y: chunk_max_pos.y,
                },
            ),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    fn get_cell_color(&self, state: &mut GameState, pos: Global2dVec) -> Option<Color32> {
        let cell = state.map.get_cell(pos)?;
        let color = match cell.state() {
            CellState::Hidden => Color32::from_rgb(100, 100, 100),
            CellState::Flagged => Color32::from_rgb(255, 100, 100),
            CellState::Discovered if cell.is_mine() => Color32::from_rgb(255, 0, 0),
            CellState::Discovered => state.map.get_nb_mine_around(pos).color(),
        };
        Some(color)
    }

    fn render_hover_mouse(&self, state: &GameState, ctx: &Context, painter: &Painter) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();
        let Some(hovered_cell) = state.camera.get_mouse_pos_in_game(ctx) else {
            return;
        };

        let pos = state.camera.get_screen_space_position(hovered_cell);

        painter.rect_filled(
            Rect {
                min: pos2(pos.x, pos.y),
                max: pos2(pos.x + state.camera.zoom, pos.y + state.camera.zoom),
            },
            0,
            MOUSE_OVER_COLOR,
        );
    }

    fn get_chunk_buffer(
        &mut self,
        state: &mut GameState,
        painter: &Painter,
        pos: Global2dVec,
    ) -> Option<&TextureHandle> {
        //re render if necesary
        if state.map.updated_chunck_rerender_queue.remove(&pos) {
            self.chunk_buffer
                .insert(pos, self.render_chunk(state, painter, pos));
        }

        self.chunk_buffer.get(&pos)
    }

    fn render_chunk(
        &self,
        state: &mut GameState,
        painter: &Painter,
        pos: Global2dVec,
    ) -> TextureHandle {
        let mut image =
            ColorImage::filled([CHUNK_SIZE, CHUNK_SIZE], Color32::from_rgb(100, 100, 100));

        for x in 0..=CHUNK_MAX_INDEX {
            for y in 0..=CHUNK_MAX_INDEX {
                let cell_pos = Chunk2dVec::new(x, y).to_global(&pos);
                if let Some(color) = self.get_cell_color(state, cell_pos) {
                    image.pixels[CHUNK_SIZE * (y as usize) + (x as usize)] = color;
                }
            }
        }

        painter.ctx().load_texture_cached(
            "chunk",
            Id::unique(format!("chunk-0-{}-{}", pos.x, pos.y)),
            ImageData::from(image),
            TextureOptions::NEAREST,
        )
    }
}
