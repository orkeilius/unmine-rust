use crate::screen::screen_state::{Screen, ScreenState};
use crate::theme::color;
use eframe::Frame;
use egui::Ui;

#[derive(Default)]
pub struct MainScreen {}

impl Screen for MainScreen {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) -> Option<ScreenState> {
        ui.painter()
            .rect_filled(ui.max_rect(), 0., color::MENU_BACKGROUND);

        if ui.input(|i| i.pointer.any_click()) {
            return Some(ScreenState::Game);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton};
    use egui_kittest::Harness;

    struct TestState {
        screen: MainScreen,
        frame: Frame,
        result: Option<ScreenState>,
    }

    fn harness() -> Harness<'static, TestState> {
        Harness::new_ui_state(
            |ui, state| {
                if let Some(new_state) = state.screen.ui(ui, &mut state.frame) {
                    state.result = Some(new_state);
                }
            },
            TestState {
                screen: Default::default(),
                frame: Frame::_new_kittest(),
                result: None,
            },
        )
    }

    #[test]
    fn main_screen() {
        let mut harness = harness();
        harness.run();

        assert!(harness.state().result.is_none());

        let pos = harness.ctx.content_rect().center();
        harness.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        harness.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        });
        harness.run();

        assert!(matches!(harness.state().result, Some(ScreenState::Game)));
    }
}
