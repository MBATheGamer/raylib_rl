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

  let billboard_texture = Texture::load("resources/billboard.png");

  let billboard_static =
    Billboard::new(billboard_texture.clone(), Vector3::new(0.0, 1.0, 0.0), 2.0);
  let mut billboard_rotating =
    Billboard::new(billboard_texture.clone(), Vector3::new(1.0, 1.0, 1.0), 1.0);

  billboard_rotating.set_source(Rectangle::new(
    0.0,
    0.0,
    billboard_texture.width() as f32,
    billboard_texture.height() as f32,
  ));

  billboard_rotating.set_up(Vector3::new(0.0, 1.0, 0.0));

  billboard_rotating.set_size(Vector2::new(
    billboard_rotating.source().width / billboard_rotating.source().height,
    1.0,
  ));

  billboard_rotating.set_origin(billboard_rotating.size() * 0.5);

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Orbital);

    billboard_rotating.set_rotation(billboard_rotating.rotation() + 0.4);
    let distance_static = camera.position.distance(billboard_static.position());
    let distance_rotating = camera.position.distance(billboard_rotating.position());

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        Grid::new(10, 1.0).draw();

        if distance_static > distance_rotating {
          billboard_static.draw(&camera, WHITE);
          billboard_rotating.draw(&camera, WHITE);
          // camera.draw_billboard(bill.clone(), bill_position_static, WHITE);
          // camera.draw_billboard_pro(bill.clone(), source, bill_position_rotating, bill_up, size, origin, rotation, WHITE);
        } else {
          // camera.draw_billboard_pro(bill.clone(), source, bill_position_rotating, bill_up, size, origin, rotation, WHITE);
          // camera.draw_billboard(bill.clone(), bill_position_static, 2.0, WHITE);
          billboard_rotating.draw(&camera, WHITE);
          billboard_static.draw(&camera, WHITE);
        }
      });

      Text::draw_fps(10, 10);
    });
  }
}
