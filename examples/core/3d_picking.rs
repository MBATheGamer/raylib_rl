use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - 3d picking",
  );

  let mut camera = Camera3D::new(
    Vector3::new(10.0, 10.0, 10.0),
    Vector3::new(0.0, 0.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );
  let cube_position = Vector3::new(0.0, 1.0, 0.0);
  let cube_size = Vector3::new(2.0, 2.0, 2.0);

  let mut ray = Ray::new(Vector3::zero(), Vector3::zero());
  let mut collision = RayCollision::default();

  window.set_target_fps(60);

  while !window.should_close() {
    if window.is_cursor_hidden() {
      camera.update(CameraMode::FirstPerson);
    }

    if MouseButton::Right.is_pressed() {
      if window.is_cursor_hidden() {
        window.enable_cursor();
      } else {
        window.disable_cursor();
      }
    }

    if MouseButton::Left.is_pressed() {
      if !collision.hit {
        ray = camera.get_screen_to_world_ray(Mouse::get_position());

        collision = ray.get_collision_box(BoundingBox::new(
          Vector3::new(
            cube_position.x - cube_size.x / 2.0,
            cube_position.y - cube_size.y / 2.0,
            cube_position.z - cube_size.z / 2.0,
          ),
          Vector3::new(
            cube_position.x + cube_size.x / 2.0,
            cube_position.y + cube_size.y / 2.0,
            cube_position.z + cube_size.z / 2.0,
          ),
        ));
      } else {
        collision.hit = false;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        let cube = Cube::new(cube_position, cube_size.x, cube_size.y, cube_size.z);

        if collision.hit {
          cube.draw(RED);
          cube.draw_wires(MAROON);

          Cube::new(
            cube_position,
            cube_size.x + 0.2,
            cube_size.y + 0.2,
            cube_size.z + 0.2,
          )
          .draw_wires(GREEN);
        } else {
          cube.draw(GRAY);
          cube.draw_wires(DARKGRAY);
        }

        ray.draw(MAROON);
        Grid::new(10, 1.0).draw();
      });

      Text::new("Try clicking on the box with your mouse!", 20).draw(240, 10, DARKGRAY);

      if collision.hit {
        Text::new("BOX SELECTED", 30).draw(
          (SCREEN_WIDTH - Text::new("BOX SELECTED", 30).measure()) / 2,
          (SCREEN_HEIGHT as f32 * 0.1) as i32,
          GREEN,
        );
      }

      Text::new("Right click mouse to toggle camera controls", 10).draw(10, 430, GRAY);

      Text::draw_fps(10, 10);
    });
  }
}
