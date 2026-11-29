use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - 3d camera free",
  );

  let mut camera = Camera3D {
    position: Vector3::new(10.0, 10.0, 10.0),
    target: Vector3::zero(),
    up: Vector3::new(0.0, 1.0, 0.0),
    fovy: 45.0,
    projection: CameraProjection::Perspective,
  };

  let cube = Cube::new(Vector3::zero(), 2.0, 2.0, 2.0);

  window.disable_cursor();

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Free);

    if KeyboardKey::Z.is_pressed() {
      camera.target = Vector3::zero();
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        cube.draw(RED);
        cube.draw_wires(MAROON);

        Grid::new(10, 1.0).draw();
      });

      Rectangle::new(10.0, 10.0, 320.0, 93.0).draw(SKYBLUE.fade(0.5));
      Rectangle::new(10.0, 10.0, 320.0, 93.0).draw_outline(BLUE);

      Text::new("Free camera default controls:", 10).draw(20, 20, BLACK);
      Text::new("- Mouse Wheel to Zoom in-out", 10).draw(40, 40, DARKGRAY);
      Text::new("- Mouse Wheel Pressed to Pan", 10).draw(40, 60, DARKGRAY);
      Text::new("- Z to zoom to (0, 0, 0)", 10).draw(40, 80, DARKGRAY);
    });
  }
}
