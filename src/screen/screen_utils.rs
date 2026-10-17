use macroquad::camera::{set_camera, Camera2D};
use macroquad::math::Rect;
use macroquad::prelude::{render_target, screen_height, screen_width};

pub fn start_texture_buffer() -> Camera2D {
    let mut render_camera =
        Camera2D::from_display_rect(Rect::new(0., 0., screen_width(), screen_height()));
    render_camera.render_target = Some(render_target(screen_width() as u32, screen_height() as u32));
    set_camera(&render_camera);
    render_camera
}