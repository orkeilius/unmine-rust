use crate::data::screen_state::ScreenState;
use crate::screen::main_screen::{MainScreen};
use crate::screen::title_screen::TitleScreen;

pub trait Screen {
    async fn new() -> Self where Self: Sized;
    fn render(&self) -> Option<ScreenState>;
}

pub struct ScreenNavigator {
    current_screen: Box<dyn Screen>,
}
impl ScreenNavigator {

    pub async fn new() -> Self {
        Self{
            current_screen: Box::new(TitleScreen::new().await)
        }
    }

    pub async fn render(&mut self) {
        let result = self.current_screen.render();

        if let Some(screen_state) = result {
            self.navigate_to(screen_state).await;
        }
    }

    pub async fn navigate_to(&mut self, screen_state: ScreenState) {

        self.current_screen = match screen_state {
            ScreenState::TitleScreen => Box::new(TitleScreen::new().await) ,
            ScreenState::MainMenu => Box::new(MainScreen::new().await),
            ScreenState::GameScreen(_) => todo!(),
            ScreenState::Settings => todo!(),
            ScreenState::NewGame => todo!(),
            ScreenState::EndScreen(_) => todo!()
        }
    }
}