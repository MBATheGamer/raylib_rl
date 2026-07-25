use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - world screen",
  );

  let mut camera = Camera3D::new(
    Vector3::new(10.0, 10.0, 10.0),
    Vector3::new(0.0, 0.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let cube_position = Vector3::new(0.0, 0.0, 0.0);

  window.disable_cursor();

  window.set_target_fps(60);

  let cube = Cube::new(cube_position, 2.0, 2.0, 2.0);

  while !window.should_close() {
    camera.update(CameraMode::ThirdPerson);

    let cube_screen_position = camera.get_world_to_screen(Vector3::new(
      cube_position.x,
      cube_position.y + 2.5,
      cube_position.z,
    ));

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        cube.draw(RED);
        cube.draw_wires(MAROON);

        Grid::new(10, 1.0).draw();
      });

      Text::new("Enemy: 100/100", 20).draw(
        cube_screen_position.x as i32 - Text::new("Enemy: 100/100", 20).measure() / 2,
        cube_screen_position.y as i32,
        BLACK,
      );

      Text::new(
        &format!(
          "Cube position in screen space coordinates: [{}, {}]",
          cube_screen_position.x as i32, cube_screen_position.y as i32
        ),
        20,
      )
      .draw(10, 10, LIME);
      Text::new("Text 2d should be always on top of the cube", 20).draw(10, 40, GRAY);
    });
  }
}
