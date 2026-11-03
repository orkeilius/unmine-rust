use crate::screen::game_screen::GameScreen;
use crate::screen::main_screen::MainScreen;
use crate::screen::screen_state::{Screen, ScreenState};
use crate::screen::title_screen::TitleScreen;
use eframe::{App, Frame};
use egui::emath::TSTransform;
use egui::emath::easing::quadratic_in_out;
use egui::{Id, LayerId, Order, Ui, UiBuilder, vec2};

pub struct ScreenNavigator {
    current_screen: Box<dyn Screen>,
    previous_screen: Option<Box<dyn Screen>>,
}

impl Default for ScreenNavigator {
    fn default() -> Self {
        Self {
            current_screen: Box::new(TitleScreen::default()),
            previous_screen: None,
        }
    }
}

impl App for ScreenNavigator {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        let result = self.current_screen.ui(ui, frame);

        if let Some(previous_screen) = &mut self.previous_screen {
            #[cfg(feature = "profile")]
            puffin::profile_scope!("previous screen rendering");

            let layer_id = LayerId::new(Order::Foreground, Id::unique("screen_transition"));

            let transition = ui.ctx().animate_bool_with_time_and_easing(
                Id::unique("screen_transion_anim"),
                true,
                1.,
                quadratic_in_out,
            );
            println!("{}", transition);
            ui.scope_builder(
                UiBuilder::new().layer_id(layer_id).max_rect(ui.max_rect()),
                |ui| {
                    ui.ctx().set_transform_layer(
                        layer_id,
                        TSTransform::from_translation(vec2(
                            0.,
                            -(transition * ui.max_rect().height()),
                        )),
                    );
                    previous_screen.ui(ui, frame);
                },
            );

            if transition == 1. {
                self.previous_screen = None;
            }
        }

        if let Some(screen_state) = result {
            ui.ctx()
                .animate_bool_with_time(Id::unique("screen_transion_anim"), false, 0.);
            self.navigate_to(&screen_state);
        }
    }
}

impl ScreenNavigator {
    fn navigate_to(&mut self, screen_state: &ScreenState) {
        self.previous_screen = Some(std::mem::replace(
            &mut self.current_screen,
            match screen_state {
                ScreenState::Title => Box::new(TitleScreen::default()),
                ScreenState::MainMenu => Box::new(MainScreen::default()),
                ScreenState::Game => Box::new(GameScreen::default()),
            },
        ));
    }
}
