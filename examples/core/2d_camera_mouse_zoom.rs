use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - 2d camera mouse zoom",
  );

  let mut camera = Camera2D {
    zoom: 1.0,
    ..Camera2D::default()
  };

  let mut zoom_mode = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::One.is_pressed() {
      zoom_mode = 0;
    } else if KeyboardKey::Two.is_pressed() {
      zoom_mode = 1;
    }

    if MouseButton::Left.is_down() {
      let mut delta = Mouse::get_delta();
      delta = delta.scale(-1.0 / camera.zoom);
      camera.target = camera.target + delta;
    }

    if zoom_mode == 0 {
      let wheel = Mouse::get_wheel_move();
      if wheel != 0.0 {
        let mouse_world_pos = camera.get_screen_to_world(Mouse::get_position());

        camera.offset = Mouse::get_position();

        camera.target = mouse_world_pos;

        let scale = 0.2 * wheel;
        camera.zoom = (camera.zoom.ln() + scale).exp().clamp(0.125, 64.0);
      }
    } else {
      if MouseButton::Right.is_pressed() {
        let mouse_world_pos = camera.get_screen_to_world(Mouse::get_position());

        camera.offset = Mouse::get_position();

        camera.target = mouse_world_pos;
      }

      if MouseButton::Right.is_down() {
        let delta_x = Mouse::get_delta().x;
        let scale = 0.005 * delta_x;
        camera.zoom = (camera.zoom.ln() + scale).exp().clamp(0.125, 64.0);
      }
    }

    window.prepare();
    window.clear_background(RAYWHITE);

    camera.draw_mode(|| {
      Rl::matrix(|| {
        Rl::translate(0.0, 25.0 * 50.0, 0.0);
        Rl::rotate(90.0, 1.0, 0.0, 0.0);
        Grid::new(100, 50.0).draw();
      });

      Circle::with_all(
        Vector2::new(
          window.get_screen_width() as f32 / 2.0,
          window.get_screen_height() as f32 / 2.0,
        ),
        50.0,
        MAROON,
      );
    });

    Circle::with_all(Mouse::get_position(), 4.0, DARKGRAY).draw();
    Text::with_all(
      &format!("[{}, {}]", Mouse::get_x(), Mouse::get_y()),
      Mouse::get_position() + Vector2::new(-44.0, -24.0),
      20,
      BLACK,
    )
    .draw_ex(&Font::default(), 2.0);

    Text::with_all(
      "[1][2] Select mouse zoom mode (Wheel or Move)",
      Vector2::new(20.0, 20.0),
      20,
      DARKGRAY,
    )
    .draw();
    if zoom_mode == 0 {
      Text::with_all(
        "Mouse left button drag to move, mouse wheel to zoom",
        Vector2::new(20.0, 50.0),
        20,
        DARKGRAY,
      )
      .draw();
    } else {
      Text::with_all(
        "Mouse left button drag to move, mouse press and move to zoom",
        Vector2::new(20.0, 50.0),
        20,
        DARKGRAY,
      )
      .draw();
    }

    window.display();
  }
}
