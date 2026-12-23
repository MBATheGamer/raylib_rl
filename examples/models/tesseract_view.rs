use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - tesseract view",
  );

  let camera = Camera3D::new(
    Vector3::new(4.0, 4.0, 4.0),
    Vector3::new(0.0, 0.0, 0.0),
    Vector3::new(0.0, 0.0, 1.0),
    50.0,
    CameraProjection::Perspective,
  );

  let tesseract = [
    Vector4::new(1.0, 1.0, 1.0, 1.0),
    Vector4::new(1.0, 1.0, 1.0, -1.0),
    Vector4::new(1.0, 1.0, -1.0, 1.0),
    Vector4::new(1.0, 1.0, -1.0, -1.0),
    Vector4::new(1.0, -1.0, 1.0, 1.0),
    Vector4::new(1.0, -1.0, 1.0, -1.0),
    Vector4::new(1.0, -1.0, -1.0, 1.0),
    Vector4::new(1.0, -1.0, -1.0, -1.0),
    Vector4::new(-1.0, 1.0, 1.0, 1.0),
    Vector4::new(-1.0, 1.0, 1.0, -1.0),
    Vector4::new(-1.0, 1.0, -1.0, 1.0),
    Vector4::new(-1.0, 1.0, -1.0, -1.0),
    Vector4::new(-1.0, -1.0, 1.0, 1.0),
    Vector4::new(-1.0, -1.0, 1.0, -1.0),
    Vector4::new(-1.0, -1.0, -1.0, 1.0),
    Vector4::new(-1.0, -1.0, -1.0, -1.0),
  ];

  let mut transformed = [Vector3::zero(); 16];
  let mut w_values = [0.0; 16];

  window.set_target_fps(60);

  while !window.should_close() {
    let rotation = 45.0f32.to_radians() * window.time() as f32;

    for i in 0..16 {
      let mut p = tesseract[i];

      let rot_xw = Vector2::rotate(Vector2::new(p.x, p.w), rotation);
      p.x = rot_xw.x;
      p.w = rot_xw.y;

      let c = 3.0 / (3.0 - p.w);
      p.x = c * p.x;
      p.y = c * p.y;
      p.z = c * p.z;

      transformed[i] = Vector3::new(p.x, p.y, p.z);
      w_values[i] = p.w;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        for i in 0..16 {
          Sphere::new(transformed[i], (w_values[i] * 0.1).abs()).draw(RED);

          for j in 0..16 {
            let v1 = tesseract[i];
            let v2 = tesseract[j];
            let diff = (v1.x == v2.x) as i32
              + (v1.y == v2.y) as i32
              + (v1.z == v2.z) as i32
              + (v1.w == v2.w) as i32;

            if diff == 3 && i < j {
              Line3D::new(transformed[i], transformed[j]).draw(MAROON);
            }
          }
        }
      });
    });
  }
}
