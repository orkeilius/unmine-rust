use crate::screen::game_screen::GameScreen;
use crate::screen::screen_state::Screen as _;
use eframe::Frame;
use egui::Ui;

#[derive(Default)]
pub struct BenchUnzoomScreen {
    game_screen: GameScreen,
}
impl eframe::App for BenchUnzoomScreen {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();

        self.game_screen.game_state.camera.zoom -= 0.01;
        //clear_background(BLACK);

        self.game_screen.ui(ui, frame);
    }
}
