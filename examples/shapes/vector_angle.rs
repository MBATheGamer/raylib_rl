use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - vector angle",
  );

  let v0 = Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0);
  let mut v1 = v0 + Vector2::new(100.0, 80.0);

  let mut angle = 0.0;
  let mut angle_mode = 0i8;

  window.set_target_fps(60);

  while !window.should_close() {
    let startangle = if angle_mode == 0 {
      -(v0.line_angle(v1)).to_degrees()
    } else {
      0.0
    };

    let v2 = Mouse::get_position();

    if KeyboardKey::Space.is_pressed() {
      angle_mode = (angle_mode - 1).abs();
    }

    if angle_mode == 0 && MouseButton::Right.is_down() {
      v1 = Mouse::get_position();
    }

    if angle_mode == 0 {
      let v1_normal = (v1 - v0).normalize();
      let v2_normal = (v2 - v0).normalize();

      angle = v1_normal.angle(v2_normal).to_degrees();
    } else if angle_mode == 1 {
      angle = v0.line_angle(v2).to_degrees();
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      if angle_mode == 0 {
        Text::new("MODE 0: Angle between V1 and V2", 20).draw(10, 10, BLACK);
        Text::new("Right Click to Move V2", 20).draw(10, 30, DARKGRAY);

        Line::new(v0, v1).draw_ex(2.0, BLACK);
        Line::new(v0, v2).draw_ex(2.0, RED);

        Circle::new(v0, 40.0).draw_sector(startangle, startangle + angle, 32, GREEN.fade(0.6));
      } else if angle_mode == 1 {
        Text::new("MODE 1: Angle formed by line V1 to V2", 20).draw(10, 10, BLACK);

        Line::new(
          Vector2::new(0.0, SCREEN_HEIGHT as f32 / 2.0),
          Vector2::new(SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32 / 2.0),
        )
        .draw(LIGHTGRAY);
        Line::new(v0, v2).draw_ex(2.0, RED);

        Circle::new(v0, 40.0).draw_sector(startangle, startangle - angle, 32, GREEN.fade(0.6));
      }

      Text::new("v0", 10).draw(v0.x as i32, v0.y as i32, DARKGRAY);

      if angle_mode == 0 {
        if (v0 - v1).y > 0.0 {
          Text::new("v1", 10).draw(v1.x as i32, v1.y as i32 - 10, DARKGRAY);
        }
        if (v0 - v1).y < 0.0 {
          Text::new("v1", 10).draw(v1.x as i32, v1.y as i32, DARKGRAY);
        }
      }

      if angle_mode == 1 {
        Text::new("v1", 10).draw(v0.x as i32 + 40, v0.y as i32, DARKGRAY);
      }

      Text::new("v2", 10).draw(v2.x as i32 - 10, v2.y as i32 - 10, DARKGRAY);

      Text::new("Press SPACE to change MODE", 20).draw(460, 10, DARKGRAY);
      Text::new(&format!("ANGLE: {:2.2}", angle), 20).draw(10, 70, LIME);
    });
  }
}
