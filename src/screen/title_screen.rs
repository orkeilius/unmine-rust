use crate::data::screen_state::ScreenState;
use crate::geometry::vector::position::Position;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;
use crate::screen::screen_navigator::Screen;
use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::color::{GRAY, WHITE};
use macroquad::input::{MouseButton, is_mouse_button_down};
use macroquad::math::{vec2, Rect, Vec2};
use macroquad::miniquad::FilterMode;
use macroquad::miniquad::window::screen_size;
use macroquad::prelude::{draw_texture, draw_texture_ex, load_texture, render_target, DrawTextureParams, Image, Texture2D, RenderTarget};
use macroquad::ui::root_ui;
use macroquad::window::{clear_background, screen_height, screen_width};
use crate::screen::screen_utils::start_texture_buffer;

pub struct TitleScreen {
    texture_title: Texture2D,
    render_cache: Option<RenderTarget>,
}
impl Screen for TitleScreen {
    async fn new() -> Self
    where
        Self: Sized,
    {
        let texture_title: Texture2D = load_texture("assets/image/title.png").await.unwrap();
        texture_title.set_filter(FilterMode::Nearest);
        Self {
            texture_title,
            render_cache: None,
        }
    }

    fn render(&mut self) -> RenderTarget {
        if self.render_cache.is_none(){
            self.render_cache = Some(self.generate_render());
        }
        if self.render_cache.as_ref().unwrap().texture.size() != Vec2::from(screen_size()) {
            println!("render cache size changed! {} - {}", self.render_cache.as_ref().unwrap().texture.size(),Vec2::from(screen_size()));
            self.render_cache = Some(self.generate_render());
        }
        self.render_cache.clone().unwrap()
    }
    fn update(&mut self) -> Option<ScreenState> {
        if is_mouse_button_down(MouseButton::Left) {
            return Some(ScreenState::MainMenu);
        };
        None
    }
}

impl TitleScreen {
    fn generate_render(&self) -> RenderTarget {
        let camera = start_texture_buffer();

        clear_background(GRAY);
        let texture_pos =
            Screen2dVec::center_texture(&self.texture_title, Screen2dVec::new(368., 48.));
        println!("{:?}", texture_pos);
        draw_texture_ex(
            &self.texture_title,
            texture_pos.x,
            texture_pos.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(368., 48.)),
                ..Default::default()
            },
        );
        set_default_camera();

        camera.render_target.unwrap()
    }
}
