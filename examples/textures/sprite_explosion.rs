use raylib_rl::prelude::*;

const NUM_FRAMES_PER_LINE: usize = 5;
const NUM_LINES: usize = 5;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - sprite explosion",
  );

  let _audio_device = AudioDevice::new();

  let fx_boom = Sound::load("resources/boom.wav");

  let explosion = Texture::load("resources/explosion.png");

  let frame_width = explosion.width() as f32 / NUM_FRAMES_PER_LINE as f32;
  let frame_height = explosion.height() as f32 / NUM_LINES as f32;
  let mut current_frame = 0;
  let mut current_line = 0;

  let mut frame_rec = Rectangle::new(0.0, 0.0, frame_width, frame_height);
  let mut position = Vector2::new(0.0, 0.0);

  let mut active = false;
  let mut frames_counter = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    if MouseButton::Left.is_pressed() && !active {
      position = Mouse::get_position();
      active = true;

      position.x -= frame_width / 2.0;
      position.y -= frame_height / 2.0;

      fx_boom.play();
    }

    if active {
      frames_counter += 1;

      if frames_counter > 2 {
        current_frame += 1;

        if current_frame >= NUM_FRAMES_PER_LINE {
          current_frame = 0;
          current_line += 1;

          if current_line >= NUM_LINES {
            current_line = 0;
            active = false;
          }
        }

        frames_counter = 0;
      }
    }

    frame_rec.x = frame_width * current_frame as f32;
    frame_rec.y = frame_height * current_line as f32;

    window.draw(|| {
      window.clear_background(RAYWHITE);

      if active {
        explosion.draw_rec(frame_rec, position, WHITE);
      }
    });
  }
}
