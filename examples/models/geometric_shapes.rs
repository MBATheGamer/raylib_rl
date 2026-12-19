use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - geometric shapes",
  );

  let camera = Camera3D::new(
    Vector3::new(0.0, 10.0, 10.0),
    Vector3::new(0.0, 0.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  window.set_target_fps(60);

  while !window.should_close() {
    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        Cube::new(Vector3::new(-4.0, 0.0, 2.0), 2.0, 5.0, 2.0).draw(RED);
        Cube::new(Vector3::new(-4.0, 0.0, 2.0), 2.0, 5.0, 2.0).draw_wires(GOLD);
        Cube::new(Vector3::new(-4.0, 0.0, -2.0), 3.0, 6.0, 2.0).draw_wires(MAROON);

        Sphere::new(Vector3::new(-1.0, 0.0, -2.0), 1.0).draw(GREEN);
        Sphere::new(Vector3::new(1.0, 0.0, 2.0), 2.0).draw_wires(16, 16, LIME);

        Cylinder::new(Vector3::new(4.0, 0.0, -2.0), 1.0, 2.0, 3.0, 4).draw(SKYBLUE);
        Cylinder::new(Vector3::new(4.0, 0.0, -2.0), 1.0, 2.0, 3.0, 4).draw_wires(DARKBLUE);
        Cylinder::new(Vector3::new(4.5, -1.0, 2.0), 1.0, 1.0, 2.0, 6).draw_wires(BROWN);

        Cylinder::new(Vector3::new(1.0, 0.0, -4.0), 0.0, 1.5, 3.0, 8).draw(GOLD);
        Cylinder::new(Vector3::new(1.0, 0.0, -4.0), 0.0, 1.5, 3.0, 8).draw_wires(PINK);

        Capsule::new(
          Vector3::new(-3.0, 1.5, -4.0),
          Vector3::new(-4.0, -1.0, -4.0),
          1.2,
          8,
          8,
        )
        .draw(VIOLET);
        Capsule::new(
          Vector3::new(-3.0, 1.5, -4.0),
          Vector3::new(-4.0, -1.0, -4.0),
          1.2,
          8,
          8,
        )
        .draw_wires(PURPLE);

        Grid::new(10, 1.0).draw();
      });

      Text::draw_fps(10, 10);
    });
  }
}
