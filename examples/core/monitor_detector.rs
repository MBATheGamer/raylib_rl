use raylib_rl::prelude::*;

#[derive(Clone, Copy)]
struct MonitorInfo {
  position: Vector2,
  name: &'static str,
  width: i32,
  height: i32,
  physical_width: i32,
  physical_height: i32,
  refresh_rate: i32,
}

impl Default for MonitorInfo {
  fn default() -> Self {
    Self {
      position: Vector2::zero(),
      name: "",
      width: 0,
      height: 0,
      physical_width: 0,
      physical_height: 0,
      refresh_rate: 0,
    }
  }
}

fn main() {
  const MAX_MONITORS: usize = 10;

  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let mut monitors: [MonitorInfo; MAX_MONITORS] = [Default::default(); MAX_MONITORS];

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - monitor detector",
  );

  let mut current_monitor_index = window.get_current_monitor();

  window.set_target_fps(60);

  while !window.should_close() {
    let mut max_width = 1;
    let mut max_height = 1;

    let mut monitor_offset_x = 0;

    let monitor_count = window.get_monitor_count();
    for i in 0..monitor_count as usize {
      monitors[i] = MonitorInfo {
        position: window.get_monitor_position(i as i32),
        name: window.get_monitor_name(i as i32),
        width: window.get_monitor_width(i as i32),
        height: window.get_monitor_height(i as i32),
        physical_width: window.get_monitor_physical_width(i as i32),
        physical_height: window.get_monitor_physical_height(i as i32),
        refresh_rate: window.get_monitor_refresh_rate(i as i32),
      };

      if (monitors[i].position.x as i32) < monitor_offset_x {
        monitor_offset_x = monitors[i].position.x as i32 * -1;
      }

      let width = monitors[i].position.x as i32 + monitors[i].width;
      let height = monitors[i].position.y as i32 + monitors[i].height;

      if max_width < width {
        max_width = width;
      }
      if max_height < height {
        max_height = height;
      }
    }

    if KeyboardKey::Enter.is_pressed() && monitor_count > 1 {
      current_monitor_index += 1;

      if current_monitor_index == monitor_count {
        current_monitor_index = 0;
      }

      window.set_window_monitor(current_monitor_index);
    } else {
      current_monitor_index = window.get_current_monitor();
    }

    let mut monitor_scale = 0.6;

    if max_height > max_width + monitor_offset_x {
      monitor_scale *= SCREEN_HEIGHT as f32 / max_height as f32;
    } else {
      monitor_scale *= SCREEN_WIDTH as f32 / (max_width + monitor_offset_x) as f32;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("Press [Enter] to move window to next monitor available",20,)
        .draw(20,20,DARKGRAY,);

      Rectangle::new(
        20.0,
        60.0,
        SCREEN_WIDTH as f32 - 40.0,
        SCREEN_HEIGHT as f32- 100.0,
      )
      .draw_border(DARKGRAY,);

      for i in 0..monitor_count as usize {
        let rec = Rectangle::new(
          (monitors[i].position.x + monitor_offset_x as f32) * monitor_scale + 140.0,
          monitors[i].position.y * monitor_scale + 80.0,
          monitors[i].width as f32 * monitor_scale,
          monitors[i].height as f32 * monitor_scale,
        );

        Text::new(&format!("[{}] {}", i, monitors[i].name), (120.0 * monitor_scale) as i32)
          .draw(rec.x as i32 + 10, (rec.y + (100.0 * monitor_scale)) as i32, BLUE);
        Text::new(
          &format!(
            "Resolution: [{}px x {}px]\nRefreshRate: [{}hz]\nPhysical Size: [{}mm x {}mm]\nPosition: {} x {}",
            monitors[i].width,
            monitors[i].height,
            monitors[i].refresh_rate,
            monitors[i].physical_width,
            monitors[i].physical_height,
            monitors[i].position.x,
            monitors[i].position.y
          ),
          (120.0 * monitor_scale) as i32)
        .draw(rec.x as i32 + 10, (rec.y + (200.0 * monitor_scale)) as i32,DARKGRAY);

        if i == current_monitor_index as usize {
          rec.draw_border_ex( 5.0, RED);
          let window_position = Vector2::new(
            (window.get_window_position().x + monitor_offset_x as f32) * monitor_scale + 140.0,
            window.get_window_position().y * monitor_scale + 80.0,
          );

          Rectangle::new(
            window_position.x,
            window_position.y,
            SCREEN_WIDTH as f32 * monitor_scale,
            SCREEN_HEIGHT as f32 * monitor_scale,
          )
          .draw(GREEN.fade(0.5));
        } else {
          rec.draw_border_ex( 5.0, GRAY);
        }
      }
    });
  }
}
