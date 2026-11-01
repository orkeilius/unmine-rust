#[cfg(feature = "benchmark")]
use crate::benchmark::rendering::BenchUnzoomScreen;
#[cfg(not(feature = "benchmark"))]
use crate::screen::game_screen::GameScreen;
use eframe::{CreationContext, Frame};
use egui::Ui;

pub struct UnmineApp {
    screen: Box<dyn eframe::App>,
}

impl UnmineApp {
    pub fn new(_cc: &CreationContext<'_>) -> Self {
        Self {
            #[cfg(not(feature = "benchmark"))]
            screen: Box::new(GameScreen::new(None)),
            #[cfg(feature = "benchmark")]
            screen: Box::new(BenchUnzoomScreen::new()),
        }
    }
}

impl eframe::App for UnmineApp {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();

        self.screen.ui(ui, frame);
        ui.request_repaint();
    }
}
