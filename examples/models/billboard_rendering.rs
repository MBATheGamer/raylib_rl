use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - billboard rendering",
  );

  let mut camera = Camera3D::new(
    Vector3::new(5.0, 4.0, 5.0),
    Vector3::new(0.0, 2.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let bill = Texture::load("resources/billboard.png");
  let bill_position_static = Vector3::new(0.0, 1.0, 0.0);
  let bill_position_rotating = Vector3::new(1.0, 1.0, 1.0);

  let source = Rectangle::new(0.0, 0.0, bill.width() as f32, bill.height() as f32);

  let bill_up = Vector3::new(0.0, 1.0, 0.0);

  let size = Vector2::new(source.width / source.height, 1.0);

  let origin = size * 0.5;

  let mut rotation = 0.0;

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Orbital);

    rotation += 0.4;
    let distance_static = camera.position.distance(bill_position_static);
    let distance_rotating = camera.position.distance(bill_position_rotating);

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        Grid::new(10, 1.0).draw();

        if distance_static > distance_rotating {
          camera.draw_billboard(bill.clone(), bill_position_static, 2.0, WHITE);
          camera.draw_billboard_pro(
            bill.clone(),
            source,
            bill_position_rotating,
            bill_up,
            size,
            origin,
            rotation,
            WHITE,
          );
        } else {
          camera.draw_billboard_pro(
            bill.clone(),
            source,
            bill_position_rotating,
            bill_up,
            size,
            origin,
            rotation,
            WHITE,
          );
          camera.draw_billboard(bill.clone(), bill_position_static, 2.0, WHITE);
        }
      });

      Text::draw_fps(10, 10);
    });
  }
}
