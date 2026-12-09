use crate::data::game_state::GameState;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position as _;
use crate::renderer::screen_renderer::Renderer;
use crate::screen::screen_state::{Screen, ScreenState};
use eframe::Frame;
use egui::Ui;

mod input;

pub struct GameScreen {
    #[cfg(feature = "benchmark")]
    pub game_state: GameState,
    #[cfg(not(feature = "benchmark"))]
    game_state: GameState,

    renderer: Renderer,
}

impl Default for GameScreen {
    fn default() -> Self {
        Self {
            game_state: GameState::new(Global2dVec::new(4550, 4550), 0, 0.09),
            renderer: Renderer::default(),
        }
    }
}

impl GameScreen {
    pub fn new(game_state: Option<GameState>) -> Self {
        Self {
            game_state: game_state
                .unwrap_or_else(|| GameState::new(Global2dVec::new(455, 455), 0, 0.05)),
            ..Self::default()
        }
    }
}

impl Screen for GameScreen {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) -> Option<ScreenState> {
        #[cfg(feature = "profile")]
        puffin::profile_function!();

        let painter = ui.painter().with_clip_rect(ui.available_rect_before_wrap());

        self.handle_input(ui.ctx());
        self.game_state.update();
        self.renderer
            .render_map(&mut self.game_state, ui.ctx(), &painter);

        None
    }
}
