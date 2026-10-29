use raylib_rl::prelude::*;

const NUM_FRAMES: usize = 3;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - sprite button",
  );

  let _audio_device = AudioDevice::new();

  let fx_button = Sound::load("resources/buttonfx.wav");
  let button = Texture::load("resources/button.png");

  let frame_height = button.height() as f32 / NUM_FRAMES as f32;
  let mut source_rec = Rectangle::new(0.0, 0.0, button.width() as f32, frame_height);

  let btn_bounds = Rectangle::new(
    SCREEN_WIDTH as f32 / 2.0 - button.width() as f32 / 2.0,
    SCREEN_HEIGHT as f32 / 2.0 - button.height() as f32 / NUM_FRAMES as f32 / 2.0,
    button.width() as f32,
    frame_height,
  );

  let mut btn_state;

  window.set_target_fps(60);

  while !window.should_close() {
    let mouse_point = Mouse::get_position();
    let mut btn_action = false;

    if btn_bounds.contains(mouse_point) {
      if MouseButton::Left.is_down() {
        btn_state = 2;
      } else {
        btn_state = 1;
      }

      if MouseButton::Left.is_released() {
        btn_action = true;
      }
    } else {
      btn_state = 0;
    }

    if btn_action {
      fx_button.play();
    }

    source_rec.y = btn_state as f32 * frame_height;

    window.draw(|| {
      window.clear_background(RAYWHITE);

      button.draw_rec(source_rec, Vector2::new(btn_bounds.x, btn_bounds.y), WHITE);
    });
  }
}
