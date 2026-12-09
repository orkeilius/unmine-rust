use crate::screen::screen_state::{Screen, ScreenState};
use crate::theme::color;
use eframe::Frame;
use egui::{Image, ImageSource, TextureOptions, Ui, include_image, vec2};

const LOGO: ImageSource<'_> = include_image!("../../assets/image/title.png");

#[derive(Default)]
pub struct TitleScreen {}

impl Screen for TitleScreen {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) -> Option<ScreenState> {
        ui.painter()
            .rect_filled(ui.max_rect(), 0., color::TITLE_BACKGROUND);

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
