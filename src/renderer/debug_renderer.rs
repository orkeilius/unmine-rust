use crate::data::game_state::GameState;

pub struct DebugRenderer {}

impl DebugRenderer {
    pub fn ui(&mut self, ui: &mut egui::Ui, state: &GameState) {
        ui.group(|ui| {
            ui.label(format!(
                "Queued discovery : {}",
                state.map.get_cell_in_discovery_queue()
            ));
            ui.label(format!(
                "discovered {}/{} - {}%",
                state.map.nb_cell_discover,
                state.map.get_nb_cell_to_discover(),
                state.map.nb_cell_discover as f64 / state.map.get_nb_cell_to_discover() as f64
                    * 100.
            ));

            if let Some(mouse_pos) = state.camera.get_mouse_pos_in_game(ui.ctx()) {
                ui.label(format!("mouse {}x {}y", mouse_pos.x, mouse_pos.y));
            }
        });
    }
}
