use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [text] example - writing anim",
  );

  const MESSAGE: &'static str =
    "This sample illustrates a text writing\nanimation effect! Check it out! ;)";

  let mut frames_counter = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::Space.is_down() {
      frames_counter += 8;
    } else {
      frames_counter += 1;
    }

    if KeyboardKey::Enter.is_pressed() {
      frames_counter = 0;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      let current_char = if frames_counter / 10 > MESSAGE.len() {
        MESSAGE.len()
      } else {
        frames_counter / 10
      };
      Text::new(&MESSAGE[0..current_char], 20).draw(210, 160, MAROON);

      Text::new("PRESS [ENTER] to RESTART!", 20).draw(240, 260, LIGHTGRAY);
      Text::new("HOLD [SPACE] to SPEED UP!", 20).draw(239, 300, LIGHTGRAY);
    });
  }
}
