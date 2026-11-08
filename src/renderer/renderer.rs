use crate::data::game_state::GameState;
use eframe::epaint::Color32;
use egui::{Context, Painter};

pub trait Renderer {
    fn render_map(&mut self, state: &mut GameState, ctx: &Context, painter: &Painter);
}

pub const MOUSE_OVER_COLOR: Color32 = Color32::from_rgba_premultiplied(100, 100, 100, 128);
