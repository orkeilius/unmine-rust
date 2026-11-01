#[cfg(feature = "benchmark")]
use crate::benchmark::rendering::BenchUnzoomScreen;
#[cfg(not(feature = "benchmark"))]
use crate::screen::game_screen::GameScreen;
use crate::screen::screen_navigator::ScreenNavigator;
use eframe::{CreationContext, Frame};
use egui::Ui;
use egui_extras::install_image_loaders;

pub struct UnmineApp {
    screen: Box<dyn eframe::App>,
}

impl UnmineApp {
    pub fn new(cc: &CreationContext<'_>) -> Self {
        install_image_loaders(&cc.egui_ctx);

        Self {
            #[cfg(not(feature = "benchmark"))]
            screen: Box::new(ScreenNavigator::default()),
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
