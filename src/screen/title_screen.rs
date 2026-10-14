use macroquad::color::{GRAY, WHITE};
use crate::data::screen_state::ScreenState;
use crate::screen::screen_navigator::{Screen};
use macroquad::prelude::{draw_texture, load_texture, Texture2D};
use macroquad::ui::root_ui;
use macroquad::window::clear_background;

pub struct TitleScreen {
    texture_title: Texture2D,
}
impl Screen for TitleScreen {
    async fn new() -> Self
    where
        Self: Sized,
    {
        Self {
            texture_title: load_texture("assets/image/title.png").await.unwrap(),
        }
    }

    fn render(&self) -> Option<ScreenState> {
        clear_background(GRAY);

        draw_texture(&self.texture_title, 200., 200., WHITE);

        if root_ui().button(None, "play") {
            //*screen_state = ScreenState::GameScreen(GameState::new(Global2dVec::new(455, 455), 0, 0.05));
            return Some(ScreenState::MainMenu);
        };

        None
    }
}
