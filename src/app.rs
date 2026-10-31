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
        
    }
}




