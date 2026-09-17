use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 720;
  const SCREEN_HEIGHT: i32 = 400;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - math angle rotation",
  );
  window.set_target_fps(60);

  let center = Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0);
  const LINE_LENGTH: f32 = 150.0;

  let angles = [0.0f32, 30.0, 60.0, 90.0];

  let mut total_angle = 0.0f32;

  while !window.should_close() {
    total_angle += 1.0;
    if total_angle >= 360.0 {
      total_angle -= 360.0;
    }

    window.draw(|| {
      window.clear_background(WHITE);

      Text::new("Fixed angles + rotating line", 20).draw(10, 10, LIGHTGRAY);

      for i in 0..angles.len() {
        let rad = angles[i].to_radians();
        let end = Vector2::new(
          center.x + rad.cos() * LINE_LENGTH,
          center.y + rad.sin() * LINE_LENGTH,
        );

        let col = match i {
          0 => GREEN,
          1 => ORANGE,
          2 => BLUE,
          3 => MAGENTA,
          _ => WHITE,
        };

        Line::new(center, end).draw_ex(5.0, col);

        let text_pos = Vector2::new(
          center.x + rad.cos() * (LINE_LENGTH + 20.0),
          center.y + rad.sin() * (LINE_LENGTH + 20.0),
        );
        Text::new(&format!("{}°", angles[i]), 20).draw(text_pos.x as i32, text_pos.y as i32, col);
      }

      let anim_rad = total_angle.to_radians();
      let anim_end = Vector2::new(
        center.x + anim_rad.cos() * LINE_LENGTH,
        center.y + anim_rad.sin() * LINE_LENGTH,
      );

      let anim_col = Color::from_hsv(total_angle % 360.0, 0.8, 0.9);
      Line::new(center, anim_end).draw_ex(5.0, anim_col);
    });
  }
}
