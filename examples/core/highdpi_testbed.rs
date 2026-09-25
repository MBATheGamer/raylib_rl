use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  Window::set_config_flags(&[ConfigFlags::WindowResizable, ConfigFlags::WindowHighDPI]);

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - highdpi testbed",
  );

  let grid_spacing = 40;

  window.set_target_fps(60);
  while !window.should_close() {
    let mouse_pos = Mouse::get_position();
    let current_monitor = window.get_current_monitor();
    let scale_dpi = window.get_scale_dpi();
    let window_pos = window.get_window_position();

    if KeyboardKey::Space.is_pressed() {
      window.toggle_borderless();
    }
    if KeyboardKey::F.is_pressed() {
      window.toggle_fullscreen();
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      for h in 0..=(window.get_screen_height() / grid_spacing) {
        Text::new(&format!("{:02}", h * grid_spacing), 10).draw(4, h * grid_spacing - 4, GRAY);
        Line::new(
          Vector2::new(24.0, (h * grid_spacing) as f32),
          Vector2::new(window.get_screen_width() as f32, (h * grid_spacing) as f32),
        )
        .draw(LIGHTGRAY);
      }
      for v in 0..=(window.get_screen_width() / grid_spacing) {
        Text::new(&format!("{:02}", v * grid_spacing), 10).draw(v * grid_spacing - 10, 4, GRAY);
        Line::new(
          Vector2::new((v * grid_spacing) as f32, 20.0),
          Vector2::new((v * grid_spacing) as f32, window.get_screen_height() as f32),
        )
        .draw(LIGHTGRAY);
      }

      Text::new(
        &format!(
          "CURRENT MONITOR: {}/{} ({}x{})",
          current_monitor + 1,
          window.get_monitor_count(),
          window.get_monitor_width(current_monitor),
          window.get_monitor_height(current_monitor)
        ),
        20,
      )
      .draw(50, 50, DARKGRAY);
      Text::new(
        &format!(
          "WINDOW POSITION: {}x{}",
          window_pos.x as i32, window_pos.y as i32
        ),
        20,
      )
      .draw(50, 90, DARKGRAY);
      Text::new(
        &format!(
          "SCREEN SIZE: {}x{}",
          window.get_screen_width(),
          window.get_screen_height()
        ),
        20,
      )
      .draw(50, 130, DARKGRAY);
      Text::new(
        &format!(
          "RENDER SIZE: {}x{}",
          window.get_render_width(),
          window.get_render_height()
        ),
        20,
      )
      .draw(50, 170, DARKGRAY);
      Text::new(
        &format!("SCALE FACTOR: {:.2}x{:.2}", scale_dpi.x, scale_dpi.y),
        20,
      )
      .draw(50, 210, GRAY);

      Rectangle::new(0.0, 0.0, 30.0, 60.0).draw(RED);
      Rectangle::new(
        window.get_screen_width() as f32 - 30.0,
        window.get_screen_height() as f32 - 60.0,
        30.0,
        60.0,
      )
      .draw(BLUE);

      Circle::new(Mouse::get_position(), 20.0).draw(MAROON);
      Rectangle::new(mouse_pos.x - 25.0, mouse_pos.y, 50.0, 2.0).draw(BLACK);
      Rectangle::new(mouse_pos.x, mouse_pos.y - 25.0, 2.0, 50.0).draw(BLACK);
      Text::new(&format!("[{},{}]", Mouse::get_x(), Mouse::get_y()), 20).draw(
        mouse_pos.x as i32 - 44,
        if mouse_pos.y as i32 > (window.get_screen_height() - 60) {
          mouse_pos.y as i32 - 46
        } else {
          mouse_pos.y as i32 + 30
        },
        BLACK,
      );
    });
  }
}
