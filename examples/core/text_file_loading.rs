use std::fs;

use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - text file loading",
  );

  let mut camera = Camera2D::new(Vector2::zero(), Vector2::zero(), 0.0, 1.0);

  let file_name = "resources/text_file.txt";
  let text = fs::read_to_string(file_name).expect("[ERROR] Expecting a valid file name");

  let lines: Vec<String> = text.lines().map(String::from).collect();

  let font_size = 20;
  let text_top = 25 + font_size;
  let wrap_width = SCREEN_WIDTH - 20;

  let sanitized_text = lines
    .iter()
    .map(|l| {
      let mut line: Vec<char> = l.chars().collect();
      let mut j = 0;
      let mut last_space = 0;
      let mut last_wrap_start = 0;

      while j <= line.len() {
        if j == line.len() || line[j] == ' ' {
          let slice: String = line[last_wrap_start..j].iter().collect();

          if Text::new(&slice, font_size).measure() > wrap_width {
            line[last_space] = '\n';
            last_wrap_start = last_space + 1;
          }

          last_space = j;
        }

        j += 1;
      }

      line.iter().collect::<String>()
    })
    .collect::<Vec<String>>()
    .join("\n");

  let lines: Vec<&str> = sanitized_text.lines().collect();

  let mut text_height = 0;

  for i in 0..lines.len() {
    let size = Text::new(&lines[i], font_size).measure_ex(Font::default(), 2.0);
    text_height += size.y as i32 + 10;
  }

  let mut scroll_bar = Rectangle::new(
    SCREEN_WIDTH as f32 - 5.0,
    0.0,
    5.0,
    SCREEN_HEIGHT as f32 * 100.0 / (text_height - SCREEN_HEIGHT) as f32,
  );

  window.set_target_fps(60);

  while !window.should_close() {
    let scroll = Mouse::get_wheel_move();
    camera.target.y -= scroll * font_size as f32 * 1.5;

    if camera.target.y < 0.0 {
      camera.target.y = 0.0;
    }

    if camera.target.y > (text_height - SCREEN_HEIGHT + text_top) as f32 {
      camera.target.y = (text_height - SCREEN_HEIGHT + text_top) as f32;
    }

    scroll_bar.y = Utils::lerp(
      text_top as f32,
      SCREEN_HEIGHT as f32 - scroll_bar.height,
      (camera.target.y - text_top as f32) / (text_height - SCREEN_HEIGHT) as f32,
    );

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        let mut t = text_top;
        for line in &lines {
          let size = if line.is_empty() {
            Text::new(&line, font_size).measure_ex(Font::default(), 2.0)
          } else {
            Text::new(" ", font_size).measure_ex(Font::default(), 2.0)
          };

          Text::new(&line, font_size).draw(10, t, RED);

          t += size.y as i32 + 10;
        }
      });

      Rectangle::new(0.0, 0.0, SCREEN_WIDTH as f32, text_top as f32 - 10.0).draw(BEIGE);
      Text::new(&format!("File: {}", file_name), font_size).draw(10, 10, MAROON);

      scroll_bar.draw(MAROON);
    });
  }
}
