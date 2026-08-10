use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - high dpi",
  );
  window.set_config_flags(&[ConfigFlags::WindowHighDPI, ConfigFlags::WindowResizable]);
  window.set_min_size(450, 450);

  let logical_grid_desc_y = 120;
  let logical_grid_label_y = logical_grid_desc_y + 30;
  let logical_grid_top = logical_grid_label_y + 30;
  let logical_grid_bottom = logical_grid_top + 80;
  let pixel_grid_top = logical_grid_bottom - 20;
  let pixel_grid_bottom = pixel_grid_top + 80;
  let pixel_grid_label_y = pixel_grid_bottom + 30;
  let pixel_grid_desc_y = pixel_grid_label_y + 30;
  let cell_size = 50;

  window.set_target_fps(60);

  while !window.should_close() {
    let monitor_count = window.get_monitor_count();

    if monitor_count > 1 && KeyboardKey::N.is_pressed() {
      window.set_monitor((window.get_current_monitor() + 1) % monitor_count);
    }

    let current_monitor = window.get_current_monitor();
    let dpi_scale = window.get_scale_dpi();
    let cell_size_px = cell_size as f32 / dpi_scale.x;

    window.draw(|| {
      window.clear_background(RAYWHITE);

      let window_center = window.get_screen_width() / 2;
      draw_text_center(
        &format!("Dpi Scale: {}", dpi_scale.x),
        window_center,
        30,
        40,
        DARKGRAY,
      );
      draw_text_center(
        &format!(
          "Monitor: {}/{} ([N] next monitor)",
          current_monitor + 1,
          monitor_count
        ),
        window_center,
        70,
        20,
        LIGHTGRAY,
      );
      draw_text_center(
        &format!(
          "Window is {} \"logical points\" wide",
          window.get_screen_width()
        ),
        window_center,
        logical_grid_desc_y,
        20,
        ORANGE,
      );

      let mut odd = true;
      let mut i = cell_size;
      while i < window.get_screen_width() {
        if odd {
          Rectangle::new(
            i as f32,
            logical_grid_top as f32,
            cell_size as f32,
            (logical_grid_bottom - logical_grid_top) as f32,
          )
          .draw(ORANGE);
        }
        draw_text_center(&format!("{}", i), i, logical_grid_label_y, 10, LIGHTGRAY);
        Line::new(
          Vector2::new(i as f32, logical_grid_label_y as f32 + 10.0),
          Vector2::new(i as f32, logical_grid_bottom as f32),
        )
        .draw(GRAY);
        i += cell_size;
        odd = !odd;
      }

      odd = true;
      let min_text_space = 30;
      let mut last_text_x = -min_text_space;
      let mut i = cell_size;
      while i < window.get_render_width() {
        let x = i / dpi_scale.x as i32;
        if odd {
          Rectangle::new(
            x as f32,
            pixel_grid_top as f32,
            cell_size_px,
            (pixel_grid_bottom - pixel_grid_top) as f32,
          )
          .draw(Color::new(0, 121, 241, 100));
        }
        Line::new(
          Vector2::new(x as f32, pixel_grid_top as f32),
          Vector2::new(i as f32 / dpi_scale.x, pixel_grid_label_y as f32 - 10.0),
        )
        .draw(GRAY);

        if (x - last_text_x) >= min_text_space {
          draw_text_center(&format!("{}", i), x, pixel_grid_label_y, 10, LIGHTGRAY);
          last_text_x = x;
        }

        i += cell_size;
        odd = !odd;
      }

      draw_text_center(
        &format!(
          "Window is {} \"physical pixels\" wide",
          window.get_render_width()
        ),
        window_center,
        pixel_grid_desc_y,
        20,
        BLUE,
      );

      let text = Text::new("Can you see this?", 20);
      let size = text.measure_ex(Font::default(), 3.0);
      let pos = Vector2::new(
        window.get_screen_width() as f32 - size.x - 5.0,
        window.get_screen_height() as f32 - size.y - 5.0,
      );
      text.draw_ex(&Font::default(), pos, 3.0, LIGHTGRAY);
    });
  }
}

fn draw_text_center(text: &str, x: i32, y: i32, font_size: i32, color: Color) {
  let text = Text::new(text, font_size);
  let font = Font::default();
  let size = text.measure_ex(font, 3.0);
  let pos = Vector2::new(x as f32 - size.x / 2.0, y as f32 - size.y / 2.0);

  text.draw_ex(&font, pos, 3.0, color);
}
