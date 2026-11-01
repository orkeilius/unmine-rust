use crate::screen::title_screen::TitleScreen;
use eframe::{App, Frame};
use egui::{Ui, Widget};

pub struct ScreenNavigator {
    current_screen: Box<dyn App>,
    previous_screen_rendered: Option<Box<dyn App>>,
    transition_animation: f32,
}
impl Default for ScreenNavigator {
    fn default() -> Self {
        Self {
            current_screen: Box::new(TitleScreen::default()),
            previous_screen_rendered: None,
            transition_animation: -1.,
        }
    }
}

impl App for ScreenNavigator {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        self.current_screen.ui(ui, frame);
    }
}
