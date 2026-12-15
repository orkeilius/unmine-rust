use crate::data::game_state::GameState;
use crate::theme;
use egui::{Align, Frame, Layout, ProgressBar, Ui};
use num_traits::ToPrimitive as _;

pub struct GameUiRenderer {}
impl GameUiRenderer {
    pub fn ui(ui: &mut Ui, state: &GameState) {
        let percentage = state.map.map_stat.nb_cell_discovered as f64
            / state.map.map_stat.get_cell_to_discover() as f64;

        Frame::new()
            .fill(theme::color::MENU_BACKGROUND)
            .show(ui, |ui| {
                Frame::new().outer_margin(4.).show(ui, |ui| {
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        ui.heading(format!("{}%", (percentage * 100.).round()))
                    });
                });

                ui.add(
                    ProgressBar::new(percentage.to_f32().expect("percentage should be valid"))
                        .desired_height(10.)
                        .corner_radius(0)
                        .fill(theme::color::CELL_1),
                )
            });
    }
}
