use raylib_rl::prelude::*;

const MAX_INPUT_CHARS: usize = 9;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [text] example - input box",
  );

  let mut name = String::new();

  let text_box = Rectangle::new(SCREEN_WIDTH as f32 / 2.0 - 100.0, 180.0, 225.0, 50.0);

  let mut frames_counter = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    let mouse_on_text = text_box.contains(Mouse::get_position());

    if mouse_on_text {
      Mouse::set_cursor(MouseCursor::IBeam);

      let mut key = KeyboardKey::get_char_pressed();

      while key > 0 {
        if key >= 32 && key <= 125 && name.len() < MAX_INPUT_CHARS {
          name.push(char::from_u32(key as u32).expect("Expecting a valid char"));
        }

        key = KeyboardKey::get_char_pressed();
      }

      if KeyboardKey::Backspace.is_pressed() {
        name.pop();
      }
    } else {
      Mouse::set_cursor(MouseCursor::Default);
    }

    if mouse_on_text {
      frames_counter += 1;
    } else {
      frames_counter = 0;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("PLACE MOUSE OVER INPUT BOX!", 20).draw(240, 140, GRAY);

      text_box.draw(LIGHTGRAY);
      if mouse_on_text {
        text_box.draw_border(RED);
      } else {
        text_box.draw_border(DARKGRAY);
      }

      Text::new(&name, 40).draw(text_box.x as i32 + 5, text_box.y as i32 + 8, MAROON);

      Text::new(
        &format!("INPUT CHARS: {}/{}", name.len(), MAX_INPUT_CHARS),
        20,
      )
      .draw(315, 250, DARKGRAY);

      if mouse_on_text {
        if name.len() < MAX_INPUT_CHARS {
          if (frames_counter / 20) % 2 == 0 {
            Text::new("_", 40).draw(
              text_box.x as i32 + 8 + Text::new(&name, 40).measure(),
              text_box.y as i32 + 12,
              MAROON,
            );
          }
        } else {
          Text::new("Press BACKSPACE to delete chars...", 20).draw(230, 300, GRAY);
        }
      }
    });
  }
}

#[allow(dead_code)]
fn is_any_key_pressed() -> bool {
  let mut key_pressed = false;
  let key = KeyboardKey::get_key_pressed();

  if key as usize >= 32 && key as usize <= 126 {
    key_pressed = true;
  }

  return key_pressed;
}
