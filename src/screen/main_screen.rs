use macroquad::color::GREEN;
use macroquad::ui::root_ui;
use macroquad::window::clear_background;
use crate::data::screen_state::ScreenState;
use crate::screen::screen_navigator::Screen;

pub struct MainScreen {}

impl Screen for MainScreen {
    async fn new() -> Self
    where
        Self: Sized
    {
       Self{}
    }

    fn render(&self) -> Option<ScreenState> {
        clear_background(GREEN);
        root_ui().label(None, "Title");
        if root_ui().button(None, "new"){
            return Some(ScreenState::NewGame);
        };

        if root_ui().button(None, "setting"){
            return Some(ScreenState::Settings);
        };

        None
    }
}