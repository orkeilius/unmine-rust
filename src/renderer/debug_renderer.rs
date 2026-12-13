use crate::data::chunk;
use crate::data::game_state::GameState;

pub struct DebugRenderer {}

impl DebugRenderer {
    pub fn ui(&self, ui: &mut egui::Ui, state: &mut GameState) {
        ui.group(|ui| {
            ui.label(format!(
                "Queued discovery : {}",
                state.map.get_cell_in_discovery_queue()
            ));
            ui.label(format!(
                "discovered {}/{} - {}%",
                state.map.map_stat.nb_cell_discovered,
                state.map.map_stat.get_cell_to_discover(),
                state.map.map_stat.nb_cell_discovered as f64
                    / state.map.map_stat.get_cell_to_discover() as f64
                    * 100.
            ));

            if let Some(mouse_pos) = state.camera.get_mouse_pos_in_game(ui.ctx()) {
                ui.label(format!("mouse {}x {}y", mouse_pos.x, mouse_pos.y));
                ui.group(|ui| {
                    let game_pos = mouse_pos;
                    let chunk_pos = game_pos.get_parent_chunk();
                    if let Some(chunk) = state.map.get_chunk(chunk_pos) {
                        ui.label(format!("chunk {}-{}", chunk_pos.x, chunk_pos.y));
                        ui.label(format!(
                            "| size {} * {}",
                            chunk.borrow().size.x,
                            chunk.borrow().size.y
                        ));
                        ui.label(format!("| mine {}", chunk.borrow().nb_mines));
                    }
                });
            }
        });
    }
}
