use crate::screen::screen_state::{Screen, ScreenState};
use crate::theme::color;
use eframe::Frame;
use egui::Ui;

#[derive(Default)]
pub struct MainScreen {}

impl Screen for MainScreen {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) -> Option<ScreenState> {
        ui.painter()
            .rect_filled(ui.max_rect(), 0., color::MENU_BACKGROUND);

        if ui.input(|i| i.pointer.any_click()) {
            return Some(ScreenState::Game);
        }
        None
    }
}
