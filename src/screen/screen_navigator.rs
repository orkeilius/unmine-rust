use macroquad::color::WHITE;
use macroquad::prelude::RenderTarget;
use macroquad::texture::draw_texture;
use macroquad::time::get_frame_time;
use macroquad::window::screen_height;
use num_traits::{Inv, ToPrimitive};
use crate::data::screen_state::ScreenState;
use crate::rendering::Renderer;
use crate::screen::main_screen::{MainScreen};
use crate::screen::title_screen::TitleScreen;

pub trait Screen {
    async fn new() -> Self where Self: Sized;
    fn render(&mut self) -> RenderTarget;
    fn update(&mut self) -> Option<ScreenState>;
}

pub struct ScreenNavigator {
    current_screen: Box<dyn Screen>,
    previous_screen_rendered: Option<RenderTarget>,
    transition_animation: f32
}
impl ScreenNavigator {

    pub async fn new() -> Self {
        Self{
            current_screen: Box::new(TitleScreen::new().await),
            previous_screen_rendered: None,
            transition_animation: -1.
        }
    }

    pub async fn render(&mut self) {
        let render = self.current_screen.render();

        draw_texture(
            &render.texture,
            0.,0.,WHITE
        );
        self.render_animation();

        let update = self.current_screen.update();
        if let Some(screen_state) = update {
            self.navigate_to(screen_state,render).await;
        }
    }

    pub fn render_animation(&mut self) {
        if(self.transition_animation == -1. || self.previous_screen_rendered.is_none()) {
            return;
        }

        self.transition_animation += get_frame_time() * 2000.;
        draw_texture(
            &self.previous_screen_rendered.as_ref().unwrap().texture,
            0., -self.transition_animation , WHITE
        );

        if (self.transition_animation >= screen_height()){
            self.transition_animation = -1.
        }

    }

    pub async fn navigate_to(&mut self, screen_state: ScreenState, render: RenderTarget) {

        self.current_screen = match screen_state {
            ScreenState::TitleScreen => Box::new(TitleScreen::new().await) ,
            ScreenState::MainMenu => Box::new(MainScreen::new().await),
            ScreenState::GameScreen(_) => todo!(),
            ScreenState::Settings => todo!(),
            ScreenState::NewGame => todo!(),
            ScreenState::EndScreen(_) => todo!()
        };
        self.previous_screen_rendered = Some(render);
        self.transition_animation = 0.;
    }
}