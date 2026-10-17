use macroquad::color::GREEN;
use macroquad::prelude::{set_default_camera, RenderTarget};
use macroquad::ui::root_ui;
use macroquad::window::clear_background;
use crate::data::screen_state::ScreenState;
use crate::screen::screen_navigator::Screen;
use crate::screen::screen_utils::start_texture_buffer;

pub struct MainScreen {}

impl Screen for MainScreen {
    async fn new() -> Self
    where
        Self: Sized
    {
       Self{}
    }

    fn render(&mut self) -> RenderTarget {
        let camera = start_texture_buffer();
        clear_background(GREEN);
        root_ui().label(None, "Title");
        
        set_default_camera();
        camera.render_target.clone().unwrap()
    }

    fn update(&mut self) -> Option<ScreenState> {
       None
    }
}