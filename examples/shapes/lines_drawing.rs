use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - lines drawing",
  );

  let mut start_text = true;

  let mut mouse_position_previous = Mouse::get_position();

  let canvas = RenderTexture::load(SCREEN_WIDTH, SCREEN_HEIGHT);

  let mut line_thickness = 8.0;

  let mut line_hue = 0.0;

  canvas.texture_mode(|| {
    window.clear_background(RAYWHITE);
  });

  window.set_target_fps(60);

  while !window.should_close() {
    if MouseButton::Left.is_pressed() && start_text {
      start_text = false;
    }

    if MouseButton::Middle.is_pressed() {
      canvas.texture_mode(|| {
        window.clear_background(RAYWHITE);
      });
    }

    let left_button_down = MouseButton::Left.is_down();
    let right_button_down = MouseButton::Right.is_down();

    if left_button_down || right_button_down {
      let draw_color = if left_button_down {
        line_hue += mouse_position_previous.distance(Mouse::get_position()) / 3.0;

        while line_hue >= 360.0 {
          line_hue -= 360.0;
        }

        Color::from_hsv(line_hue, 1.0, 1.0)
      } else if right_button_down {
        RAYWHITE
      } else {
        WHITE
      };

      canvas.texture_mode(|| {
        Circle::new(mouse_position_previous, line_thickness / 2.0).draw(draw_color);
        Circle::new(Mouse::get_position(), line_thickness / 2.0).draw(draw_color);
        Line::new(mouse_position_previous, Mouse::get_position())
          .draw_ex(line_thickness, draw_color);
      });
    }

    line_thickness += Mouse::get_wheel_move();
    line_thickness = line_thickness.clamp(1.0, 500.0);

    mouse_position_previous = Mouse::get_position();

    window.draw(|| {
      canvas.texture().draw_rec(
        Rectangle::new(
          0.0,
          0.0,
          canvas.texture().width() as f32,
          -canvas.texture().height() as f32,
        ),
        Vector2::zero(),
        WHITE,
      );

      if !left_button_down {
        Circle::new(Mouse::get_position(), line_thickness / 2.0)
          .draw_border(Color::new(127, 127, 127, 127));
      }

      if start_text {
        Text::new("try clicking and dragging!", 20).draw(275, 215, LIGHTGRAY);
      }
    });
  }
}
