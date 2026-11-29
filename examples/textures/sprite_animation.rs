use raylib_rl::prelude::*;

const MAX_FRAME_SPEED: usize = 15;
const MIN_FRAME_SPEED: usize = 1;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - sprite animation",
  );

  let scarfy = Texture::load("resources/scarfy.png");

  let position = Vector2::new(350.0, 280.0);
  let mut frame_rec = Rectangle::new(
    0.0,
    0.0,
    scarfy.width() as f32 / 6.0,
    scarfy.height() as f32,
  );
  let mut current_frame = 0;

  let mut frames_counter = 0;
  let mut frames_speed = 8;

  window.set_target_fps(60);

  while !window.should_close() {
    frames_counter += 1;

    if frames_counter >= 60 / frames_speed {
      frames_counter = 0;
      current_frame += 1;

      if current_frame > 5 {
        current_frame = 0;
      }

      frame_rec.x = (current_frame * scarfy.width() / 6) as f32;
    }

    if KeyboardKey::Right.is_pressed() {
      frames_speed += 1;
    } else if KeyboardKey::Left.is_pressed() {
      frames_speed -= 1;
    }

    if frames_speed > MAX_FRAME_SPEED {
      frames_speed = MAX_FRAME_SPEED;
    } else if frames_speed < MIN_FRAME_SPEED {
      frames_speed = MIN_FRAME_SPEED;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      scarfy.draw(15, 40, WHITE);
      Rectangle::new(15.0, 40.0, scarfy.width() as f32, scarfy.height() as f32).draw_outline(LIME);
      Rectangle::new(
        15.0 + frame_rec.x.trunc(),
        40.0 + frame_rec.y.trunc(),
        frame_rec.width.trunc(),
        frame_rec.height.trunc(),
      )
      .draw_outline(RED);

      Text::new("FRAME SPEED: ", 10).draw(165, 210, DARKGRAY);
      Text::new(&format!("{:02} FPS", frames_speed), 10).draw(575, 210, DARKGRAY);
      Text::new("PRESS RIGHT/LEFT KEYS to CHANGE SPEED!", 10).draw(290, 240, DARKGRAY);

      for i in 0..MAX_FRAME_SPEED {
        if i < frames_speed {
          Rectangle::new((250 + 21 * i) as f32, 205.0, 20.0, 20.0).draw(RED);
        }
        Rectangle::new((250 + 21 * i) as f32, 205.0, 20.0, 20.0).draw_outline(MAROON);
      }

      scarfy.draw_rec(frame_rec, position, WHITE);

      Text::new("(c) Scarfy sprite by Eiden Marsal", 10).draw(
        SCREEN_WIDTH - 200,
        SCREEN_HEIGHT - 20,
        GRAY,
      );
    });
  }
}
