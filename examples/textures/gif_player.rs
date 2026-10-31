use raylib_rl::prelude::*;

const MAX_FRAME_DELAY: usize = 20;
const MIN_FRAME_DELAY: usize = 1;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - gif player",
  );

  let (im_scarfy_anim, anim_frames) = Image::load_anim("resources/scarfy_run.gif");

  let tex_scarfy_anim = Texture::load_from_image(im_scarfy_anim.clone());

  let mut next_frame_data_offset = 0;

  let mut current_anim_frame = 0;
  let mut frame_delay = 8;
  let mut frame_counter = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    frame_counter += 1;
    if frame_counter >= frame_delay {
      current_anim_frame += 1;
      if current_anim_frame >= anim_frames {
        current_anim_frame = 0;
      }

      next_frame_data_offset =
        (im_scarfy_anim.width() * im_scarfy_anim.height() * 4 * current_anim_frame) as usize;

      tex_scarfy_anim.update(im_scarfy_anim.data(next_frame_data_offset));

      frame_counter = 0;
    }

    if KeyboardKey::Right.is_pressed() {
      frame_delay += 1;
    } else if KeyboardKey::Left.is_pressed() {
      frame_delay -= 1;
    }

    if frame_delay > MAX_FRAME_DELAY {
      frame_delay = MAX_FRAME_DELAY;
    } else if frame_delay < MIN_FRAME_DELAY {
      frame_delay = MIN_FRAME_DELAY;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new(&format!("TOTAL GIF FRAMES:  {:02}", anim_frames), 20).draw(50, 30, LIGHTGRAY);
      Text::new(&format!("CURRENT FRAME: {:02}", current_anim_frame), 20).draw(50, 60, GRAY);
      Text::new(
        &format!(
          "CURRENT FRAME IMAGE.DATA OFFSET: {:02}",
          next_frame_data_offset
        ),
        20,
      )
      .draw(50, 90, GRAY);

      Text::new("FRAMES DELAY: ", 10).draw(100, 305, DARKGRAY);
      Text::new(&format!("{:02} frames", frame_delay), 10).draw(620, 305, DARKGRAY);
      Text::new("PRESS RIGHT/LEFT KEYS to CHANGE SPEED!", 10).draw(290, 350, DARKGRAY);

      for i in 0..MAX_FRAME_DELAY {
        if i < frame_delay {
          Rectangle::new((190 + 21 * i) as f32, 300.0, 20.0, 20.0).draw(RED);
        }
        Rectangle::new((190 + 21 * i) as f32, 300.0, 20.0, 20.0).draw_border(MAROON);
      }

      tex_scarfy_anim.draw(
        window.get_screen_width() / 2 - tex_scarfy_anim.width() / 2,
        140,
        WHITE,
      );

      Text::new("(c) Scarfy sprite by Eiden Marsal", 10).draw(
        SCREEN_WIDTH - 200,
        SCREEN_HEIGHT - 20,
        GRAY,
      );
    });
  }
}
