use crate::screen::screen_state::{Screen, ScreenState};
use eframe::Frame;
use egui::{Color32, Ui};

#[derive(Default)]
pub struct MainScreen {}

const BG_COLOR: Color32 = Color32::from_rgb(244, 244, 244);

impl Screen for MainScreen {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) -> Option<ScreenState> {
        ui.painter().rect_filled(ui.max_rect(), 0., BG_COLOR);

        if ui.input(|i| i.pointer.any_click()) {
            return Some(ScreenState::Game);
        }
        None
    }
}
