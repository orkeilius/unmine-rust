use crate::data::game_state::GameState;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position as _;
use crate::input::handle_input;
use crate::rendering::Renderer;
use eframe::Frame;
use egui::{Painter, Ui};

pub struct GameScreen {
    game_state: GameState,
    renderer: Renderer,
}
impl GameScreen {
    pub fn new(game_state: Option<GameState>) -> Self {
        Self {
            game_state: game_state
                .unwrap_or_else(|| GameState::new(Global2dVec::new(455, 455), 0, 0.05)),
            renderer: Default::default(),
        }
    }
}

impl eframe::App for GameScreen {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        #[cfg(feature = "profile")]
        puffin::profile_function!();

        self.game_state.camera.zoom -= 0.01;
        let painter = Painter::new(
            ui.ctx().clone(),
            ui.layer_id(),
            ui.available_rect_before_wrap(),
        );
        //clear_background(BLACK);

        handle_input(ui.ctx(), &mut self.game_state);
        self.game_state.update();
        self.renderer.render_map(
            ui.ctx(),
            &painter,
            &mut self.game_state.map,
            &self.game_state.camera,
        );
    }
}
