use eframe::{CreationContext, Frame};
use egui::Ui;

pub struct UnmineApp{
}

impl UnmineApp{
    pub fn new(cc: &CreationContext) -> UnmineApp {
        UnmineApp{
        }
    }
}

impl eframe::App for UnmineApp{
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        #[cfg(feature = "profile")]
        {
            puffin::profile_function!();
            //puffin::GlobalProfiler::lock().new_frame();
            puffin::profile_scope!("load_image");

            for i in (1..ui.ctx().cumulative_frame_nr().pow(2)) {
                let e = 99999999/i;
            }
            ui.request_repaint()
        }
    }
}




