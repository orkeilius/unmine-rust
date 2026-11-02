use eframe::Frame;
use egui::Ui;

pub enum ScreenState {
    Title,
    MainMenu,
    Game,
}
pub trait Screen {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) -> Option<ScreenState>;
}
