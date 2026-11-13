use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [text] example - font filters",
  );

  let msg = "Loaded Font";

  let mut font = Font::load_ex("resources/KAISG.ttf", 96, &[], 0);

  font.mut_texture().gen_mipmaps();

  let mut font_size = font.base_size() as f32;
  let mut font_position = Vector2::new(40.0, SCREEN_HEIGHT as f32 / 2.0 - 80.0);

  font.texture().set_filter(TextureFilter::Point);
  let mut current_font_filter = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    font_size += Mouse::get_wheel_move() * 4.0;

    if KeyboardKey::One.is_pressed() {
      font.texture().set_filter(TextureFilter::Point);
      current_font_filter = 0;
    } else if KeyboardKey::Two.is_pressed() {
      font.texture().set_filter(TextureFilter::Bilinear);
      current_font_filter = 1;
    } else if KeyboardKey::Three.is_pressed() {
      font.texture().set_filter(TextureFilter::Trilinear);
      current_font_filter = 2;
    }

    let text_size = Text::new(msg, font_size as i32).measure_ex(font.clone(), 0.0);

    if KeyboardKey::Left.is_down() {
      font_position.x -= 10.0;
    } else if KeyboardKey::Right.is_down() {
      font_position.x += 10.0;
    }

    if window.is_file_dropped() {
      let dropped_files = window.load_dropped_files();

      if dropped_files[0].is_file_extension(".ttf") {
        font = Font::load_ex(&dropped_files[0], font_size as i32, &[], 0);
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("Use mouse wheel to change font size", 10).draw(20, 20, GRAY);
      Text::new("Use KEY_RIGHT and KEY_LEFT to move text", 10).draw(20, 40, GRAY);
      Text::new("Use 1, 2, 3 to change texture filter", 10).draw(20, 60, GRAY);
      Text::new("Drop a new TTF font for dynamic loading", 10).draw(20, 80, DARKGRAY);

      Text::new(msg, font_size as i32).draw_ex(&font, font_position, 0.0, BLACK);

      Rectangle::new(0.0, SCREEN_HEIGHT as f32 - 80.0, SCREEN_WIDTH as f32, 80.0).draw(LIGHTGRAY);
      Text::new(&format!("Font size: {:02.02}", font_size), 10).draw(
        20,
        SCREEN_HEIGHT - 50,
        DARKGRAY,
      );
      Text::new(
        &format!("Text size: [{:02.02}, {:02.02}]", text_size.x, text_size.y),
        10,
      )
      .draw(20, SCREEN_HEIGHT - 30, DARKGRAY);
      Text::new("CURRENT TEXTURE FILTER:", 20).draw(250, 400, GRAY);

      if current_font_filter == 0 {
        Text::new("POINT", 20).draw(570, 400, BLACK);
      } else if current_font_filter == 1 {
        Text::new("BILINEAR", 20).draw(570, 400, BLACK);
      } else if current_font_filter == 2 {
        Text::new("TRILINEAR", 20).draw(570, 400, BLACK);
      }
    });
  }
}
