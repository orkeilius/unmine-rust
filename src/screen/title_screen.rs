use crate::screen::screen_state::{Screen, ScreenState};
use eframe::Frame;
use egui::{Color32, Image, ImageSource, TextureOptions, Ui, include_image, vec2};

const LOGO: ImageSource<'_> = include_image!("../../assets/image/title.png");

const BG_COLOR: Color32 = Color32::from_rgb(100, 100, 100);

#[derive(Default)]
pub struct TitleScreen {}

impl Screen for TitleScreen {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) -> Option<ScreenState> {
        ui.painter().rect_filled(ui.max_rect(), 0., BG_COLOR);

        ui.centered_and_justified(|ui| {
            ui.add(
                Image::new(LOGO)
                    .texture_options(TextureOptions::NEAREST)
                    .fit_to_exact_size(vec2(300.0, 300.0)),
            );
        });

        if ui.input(|i| i.pointer.any_click()) {
            return Some(ScreenState::MainMenu);
        }
        None
    }
}
