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

pub(crate) const MOUSE_OVER_COLOR: Color32 = Color32::from_rgba_premultiplied(100, 100, 100, 128);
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

        Self::render_hover_mouse(state, ctx, painter);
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
            texture.expect("texture not found").id(),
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

    fn get_cell_color(state: &mut GameState, pos: Global2dVec) -> Option<Color32> {
        let cell = state.map.get_cell(pos)?;
        let color = match cell.state() {
            CellState::Hidden => Color32::from_rgb(100, 100, 100),
            CellState::Flagged => Color32::from_rgb(255, 100, 100),
            CellState::Discovered if cell.is_mine() => Color32::from_rgb(255, 0, 0),
            CellState::Discovered => state.map.get_nb_mine_around(pos).color(),
        };
        Some(color)
    }

    fn render_hover_mouse(state: &GameState, ctx: &Context, painter: &Painter) {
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
            let texture = Self::render_chunk(state, pos);
            let name = format!("chunk-0-{}-{}", pos.x, pos.y);
            let texture_id = painter.ctx().load_texture_cached(
                name.clone(),
                Id::unique(name),
                ImageData::from(texture),
                TextureOptions::NEAREST,
            );
            self.chunk_buffer.insert(pos, texture_id);
        }

        self.chunk_buffer.get(&pos)
    }

    fn render_chunk(state: &mut GameState, pos: Global2dVec) -> ColorImage {
        let mut image =
            ColorImage::filled([CHUNK_SIZE, CHUNK_SIZE], Color32::from_rgb(100, 100, 100));

        for x in 0..=CHUNK_MAX_INDEX {
            for y in 0..=CHUNK_MAX_INDEX {
                let cell_pos = Chunk2dVec::new(x, y).to_global(&pos);
                if let Some(color) = Self::get_cell_color(state, cell_pos) {
                    image.pixels[CHUNK_SIZE * (y as usize) + (x as usize)] = color;
                }
            }
        }
        image
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::cell::CellState;
    use crate::data::cell_around::CellAround;
    use egui::LayerId;
    use parameterized::parameterized;

    const DEFAULT_SIZE: isize = 1024;
    const DEFAULT_SEED: u64 = 42;
    const ORIGIN: Global2dVec = Global2dVec { x: 0, y: 0 };

    fn create_state_with_size(size: isize, mine_density: f32) -> GameState {
        GameState::new(Global2dVec::new(size, size), DEFAULT_SEED, mine_density)
    }

    fn create_state(mine_density: f32) -> GameState {
        create_state_with_size(DEFAULT_SIZE, mine_density)
    }

    mod render_chunk {
        use super::*;

        #[test]
        fn uncovered() {
            let mut state = create_state(0.25);
            let image = Renderer::render_chunk(&mut state, ORIGIN);
            verify(
                &image,
                &ColorImage::filled([CHUNK_SIZE, CHUNK_SIZE], Color32::from_rgb(100, 100, 100)),
            );
        }

        #[test]
        fn discovered_cell() {
            let mut state = create_state(0.0);
            state
                .map
                .discover_cell(ORIGIN)
                .expect("cell should be discoverable");

            let image = Renderer::render_chunk(&mut state, ORIGIN);

            let mut expected =
                ColorImage::filled([CHUNK_SIZE, CHUNK_SIZE], Color32::from_rgb(100, 100, 100));
            expected.pixels[0] = CellAround::Zero.color();

            verify(&image, &expected);
        }

        fn verify(image: &ColorImage, expected: &ColorImage) {
            assert_eq!(image.size, [CHUNK_SIZE, CHUNK_SIZE]);
            for (index, pixel) in image.pixels.iter().enumerate() {
                assert_eq!(pixel, &expected.pixels[index], "testing pixel nb {index}");
            }
        }
    }

    mod get_cell_color {
        use super::*;

        #[parameterized(
            state = {
                CellState::Hidden,
                CellState::Flagged,
                CellState::Discovered,
                CellState::Discovered,
            },
            mine_density = { 0.0, 0.0, 0.0, 1.0 },
            expected = {
                Color32::from_rgb(100, 100, 100),
                Color32::from_rgb(255, 100, 100),
                CellAround::Zero.color(),
                Color32::from_rgb(255, 0, 0),
            }
        )]
        fn color(state: CellState, mine_density: f32, expected: Color32) {
            let mut game_state = create_state(mine_density);

            match state {
                CellState::Hidden => {}
                CellState::Flagged => game_state
                    .map
                    .switch_flag(ORIGIN)
                    .expect("cell should be flaggable"),
                CellState::Discovered => game_state
                    .map
                    .discover_cell(ORIGIN)
                    .expect("cell should be discoverable"),
            }

            assert_eq!(
                Renderer::get_cell_color(&mut game_state, ORIGIN),
                Some(expected)
            );
        }

        #[test]
        fn out_of_bounds_returns_none() {
            let mut game_state = create_state_with_size(10, 0.0);

            assert_eq!(
                Renderer::get_cell_color(&mut game_state, Global2dVec::new(10, 0)),
                None
            );
        }
    }

    mod get_chunk_buffer {
        use super::*;

        struct TestContext {
            state: GameState,
            renderer: Renderer,
            painter: Painter,
        }

        impl TestContext {
            fn new(mine_density: f32) -> Self {
                Self {
                    state: create_state(mine_density),
                    renderer: Renderer::default(),
                    painter: Painter::new(
                        Context::default(),
                        LayerId::background(),
                        Rect::EVERYTHING,
                    ),
                }
            }

            fn queue_chunk(&mut self, pos: Global2dVec) {
                self.state.map.updated_chunck_rerender_queue.insert(pos);
            }

            fn get_chunk_buffer(&mut self, pos: Global2dVec) -> Option<&TextureHandle> {
                self.renderer
                    .get_chunk_buffer(&mut self.state, &self.painter, pos)
            }
        }

        #[test]
        fn returns_none_when_not_queued_and_not_cached() {
            let mut context = TestContext::new(0.0);

            assert!(context.get_chunk_buffer(ORIGIN).is_none());
            assert!(context.renderer.chunk_buffer.is_empty());
        }

        #[test]
        fn renders_and_caches_chunk_when_queued() {
            let mut context = TestContext::new(0.0);
            context.queue_chunk(ORIGIN);

            let texture_size = context
                .get_chunk_buffer(ORIGIN)
                .expect("chunk should be rendered")
                .size();

            assert_eq!(texture_size, [CHUNK_SIZE, CHUNK_SIZE]);
            assert!(
                !context
                    .state
                    .map
                    .updated_chunck_rerender_queue
                    .contains(&ORIGIN)
            );
            assert!(context.renderer.chunk_buffer.contains_key(&ORIGIN));
        }

        #[test]
        fn returns_cached_chunk_when_not_queued() {
            let mut context = TestContext::new(0.0);
            context.queue_chunk(ORIGIN);

            let texture_id = context
                .get_chunk_buffer(ORIGIN)
                .expect("chunk should be rendered")
                .id();

            let cached_texture_id = context
                .get_chunk_buffer(ORIGIN)
                .expect("chunk should already be cached")
                .id();

            assert_eq!(texture_id, cached_texture_id);
        }

        #[test]
        fn does_not_cache_other_chunks() {
            let mut context = TestContext::new(0.0);
            let other_pos = Global2dVec::new(1, 0);
            context.queue_chunk(ORIGIN);

            context
                .get_chunk_buffer(ORIGIN)
                .expect("chunk should be rendered");

            assert!(context.renderer.chunk_buffer.contains_key(&ORIGIN));
            assert!(!context.renderer.chunk_buffer.contains_key(&other_pos));
        }
    }
}
