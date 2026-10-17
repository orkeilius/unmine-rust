use crate::data::screen_state::ScreenState;
use crate::geometry::vector::screen_2d_vec::Screen2dVec;
use crate::screen::screen_navigator::Screen;
use macroquad::color::{GRAY, WHITE};
use macroquad::input::{is_mouse_button_down, MouseButton};
use macroquad::math::vec2;
use macroquad::miniquad::FilterMode;
use macroquad::prelude::{
    DrawTextureParams, Texture2D, draw_texture, draw_texture_ex, load_texture,
};
use macroquad::ui::root_ui;
use macroquad::window::{clear_background, screen_height, screen_width};
use crate::geometry::vector::position::Position;

pub struct TitleScreen {
    texture_title: Texture2D,
}
impl Screen for TitleScreen {
    async fn new() -> Self
    where
        Self: Sized,
    {
        let texture_title: Texture2D = load_texture("assets/image/title.png").await.unwrap();
        texture_title.set_filter(FilterMode::Nearest);
        Self {
            texture_title
        }
    }

    fn render(&self) -> Option<ScreenState> {
        clear_background(GRAY);

        let texture_pos = Screen2dVec::center_texture(&self.texture_title, Screen2dVec::new(368.,48.));
        println!("{:?}",texture_pos);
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

        if is_mouse_button_down(MouseButton::Left) {
            return Some(ScreenState::MainMenu);
        };

        None
    }
}
