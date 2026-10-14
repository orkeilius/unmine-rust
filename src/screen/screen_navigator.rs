use crate::data::screen_state::ScreenState;
use crate::screen::game_screen::game_screen;
use crate::screen::title_screen::title_screen;

pub trait Screen {
    fn render(screen_state: &mut ScreenState);
}

pub struct ScreenNavigator {
    screen_state: ScreenState,
}

impl ScreenNavigator {

    pub fn new() -> Self {
        Self{
            screen_state: ScreenState::TitleScreen
        }
    }

    pub fn render(&mut self) {
        match self.screen_state {
            ScreenState::TitleScreen => title_screen(&mut self.screen_state),
            ScreenState::MainMenu(_) => todo!(),
            ScreenState::GameScreen(_) => game_screen(&mut self.screen_state),
            ScreenState::Settings => todo!(),
            ScreenState::NewGame => todo!(),
            ScreenState::EndScreen(_) => todo!()
        }
    }
}