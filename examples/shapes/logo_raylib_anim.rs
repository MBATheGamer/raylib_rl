use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - logo raylib anim",
  );

  let logo_position_x = SCREEN_WIDTH / 2 - 128;
  let logo_position_y = SCREEN_HEIGHT / 2 - 128;

  let mut frames_counter = 0;
  let mut letters_count = 0;

  let mut top_side_rec_width = 16;
  let mut left_side_rec_height = 16;

  let mut bottom_side_rec_width = 16;
  let mut right_side_rec_height = 16;

  let mut state = 0;
  let mut alpha = 1.0;

  window.set_target_fps(60);

  while !window.should_close() {
    if state == 0 {
      frames_counter += 1;

      if frames_counter == 120 {
        state = 1;
        frames_counter = 0;
      }
    } else if state == 1 {
      top_side_rec_width += 4;
      left_side_rec_height += 4;

      if top_side_rec_width == 256 {
        state = 2;
      }
    } else if state == 2 {
      bottom_side_rec_width += 4;
      right_side_rec_height += 4;

      if bottom_side_rec_width == 256 {
        state = 3;
      }
    } else if state == 3 {
      frames_counter += 1;

      if frames_counter / 12 != 0 {
        letters_count += 1;
        frames_counter = 0;
      }

      if letters_count >= 10 {
        alpha -= 0.02;

        if alpha <= 0.0 {
          alpha = 0.0;
          state = 4;
        }
      }
    } else if state == 4 {
      if KeyboardKey::R.is_pressed() {
        frames_counter = 0;
        letters_count = 0;

        top_side_rec_width = 16;
        left_side_rec_height = 16;

        bottom_side_rec_width = 16;
        right_side_rec_height = 16;

        alpha = 1.0;
        state = 0;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      if state == 0 {
        if (frames_counter / 15) % 2 != 0 {
          Rectangle::new(logo_position_x as f32, logo_position_y as f32, 16.0, 16.0).draw(BLACK);
        }
      } else if state == 1 {
        Rectangle::new(
          logo_position_x as f32,
          logo_position_y as f32,
          top_side_rec_width as f32,
          16.0,
        )
        .draw(BLACK);
        Rectangle::new(
          logo_position_x as f32,
          logo_position_y as f32,
          16.0,
          left_side_rec_height as f32,
        )
        .draw(BLACK);
      } else if state == 2 {
        Rectangle::new(
          logo_position_x as f32,
          logo_position_y as f32,
          top_side_rec_width as f32,
          16.0,
        )
        .draw(BLACK);
        Rectangle::new(
          logo_position_x as f32,
          logo_position_y as f32,
          16.0,
          left_side_rec_height as f32,
        )
        .draw(BLACK);

        Rectangle::new(
          logo_position_x as f32 + 240.0,
          logo_position_y as f32,
          16.0,
          right_side_rec_height as f32,
        )
        .draw(BLACK);
        Rectangle::new(
          logo_position_x as f32,
          logo_position_y as f32 + 240.0,
          bottom_side_rec_width as f32,
          16.0,
        )
        .draw(BLACK);
      } else if state == 3 {
        Rectangle::new(
          logo_position_x as f32,
          logo_position_y as f32,
          top_side_rec_width as f32,
          16.0,
        )
        .draw(BLACK.fade(alpha));
        Rectangle::new(
          logo_position_x as f32,
          logo_position_y as f32 + 16.0,
          16.0,
          left_side_rec_height as f32 - 32.0,
        )
        .draw(BLACK.fade(alpha));

        Rectangle::new(
          logo_position_x as f32 + 240.0,
          logo_position_y as f32 + 16.0,
          16.0,
          right_side_rec_height as f32 - 32.0,
        )
        .draw(BLACK.fade(alpha));
        Rectangle::new(
          logo_position_x as f32,
          logo_position_y as f32 + 240.0,
          bottom_side_rec_width as f32,
          16.0,
        )
        .draw(BLACK.fade(alpha));

        Rectangle::new(
          window.get_screen_width() as f32 / 2.0 - 112.0,
          window.get_screen_height() as f32 / 2.0 - 112.0,
          224.0,
          224.0,
        )
        .draw(RAYWHITE.fade(alpha));

        let max_letter_count = if letters_count > "raylib".len() {
          "raylib".len()
        } else {
          letters_count
        };
        Text::new(&"raylib"[0..max_letter_count], 50).draw(
          window.get_screen_width() / 2 - 44,
          window.get_screen_height() / 2 + 48,
          BLACK.fade(alpha),
        );
      } else if state == 4 {
        Text::new("[R] REPLAY", 20).draw(340, 200, GRAY);
      }
    });
  }
}
