use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - 3d camera mode",
  );

  let camera = Camera3D::new(
    Vector3::new(0.0, 10.0, 10.0),
    Vector3::zero(),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );
  let cube = Cube::new(Vector3::zero(), 2.0, 2.0, 2.0);

  window.set_target_fps(60);

  while !window.should_close() {
    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        cube.draw(RED);
        cube.draw_wires(MAROON);

        Grid::new(10, 1.0).draw();
      });

      Text::new("Welcome to the third dimension!", 20).draw(10, 40, DARKGRAY);

      Text::draw_fps(10, 10);
    });
  }
}
