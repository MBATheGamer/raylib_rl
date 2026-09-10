use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - dashed line",
  );

  let line_start_position = Vector2::new(20.0, 50.0);

  let mut dash_length = 25.0;
  let mut blank_length = 15.0;

  let line_colors = [RED, ORANGE, GOLD, GREEN, BLUE, VIOLET, PINK, BLACK];
  let mut color_index = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    let line_end_position = Mouse::get_position();

    if KeyboardKey::Up.is_down() {
      dash_length += 1.0;
    }
    if KeyboardKey::Down.is_down() && dash_length > 1.0 {
      dash_length -= 1.0;
    }

    if KeyboardKey::Right.is_down() {
      blank_length += 1.0;
    }
    if KeyboardKey::Left.is_down() && blank_length > 1.0 {
      blank_length -= 1.0;
    }

    if KeyboardKey::C.is_pressed() {
      color_index = (color_index + 1) % line_colors.len();
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Line::new(line_start_position, line_end_position).draw_dashed(
        dash_length as i32,
        blank_length as i32,
        line_colors[color_index],
      );

      Rectangle::new(5.0, 5.0, 265.0, 95.0).draw(SKYBLUE.fade(0.5));
      Rectangle::new(5.0, 5.0, 265.0, 95.0).draw_border(BLUE);

      Text::new("CONTROLS:", 10).draw(15, 15, BLACK);
      Text::new("UP/DOWN: Change Dash Length", 10).draw(15, 35, BLACK);
      Text::new("LEFT/RIGHT: Change Space Length", 10).draw(15, 55, BLACK);
      Text::new("C: Cycle Color", 10).draw(15, 75, BLACK);

      Text::new(
        &format!("Dash: {:.0} | Space: {:.0}", dash_length, blank_length),
        10,
      )
      .draw(15, 115, DARKGRAY);

      Text::draw_fps(SCREEN_WIDTH - 80, 10);
    });
  }
}
