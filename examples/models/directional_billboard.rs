use std::f32::consts::PI;

use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - directional billboard",
  );

  let mut camera = Camera3D::new(
    Vector3::new(2.0, 1.0, 2.0),
    Vector3::new(0.0, 0.5, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let skillbot_texture = Texture::load("resources/skillbot.png");

  let mut skillbot = Billboard::new(&skillbot_texture, Vector3::zero(), 1.0);
  skillbot.set_up(Vector3::new(0.0, 1.0, 0.0));
  skillbot.set_origin(Vector2::new(0.5, 0.0));
  skillbot.set_size(Vector2::one());

  let mut anim_timer = 0.0;

  let mut anim = 0u32;

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Orbital);

    anim_timer += window.frame_time();

    if anim_timer > 0.5 {
      anim_timer = 0.0;
      anim += 1;
    }

    if anim >= 4 {
      anim = 0;
    }

    let mut dir =
      (((Vector2::new(2.0, 0.0).angle(Vector2::new(camera.position.x, camera.position.z)) / PI)
        * 4.0)
        + 0.25)
        .floor();

    if dir < 0.0 {
      dir = 8.0 - (dir.abs() as i32) as f32;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        Grid::new(10, 1.0).draw();

        skillbot.set_source(Rectangle::new(
          0.0 + (anim as f32 * 24.0),
          0.0 + (dir * 24.0),
          24.0,
          24.0,
        ));

        skillbot.draw(&camera, WHITE);
      });

      Text::new(&format!("animation: {}", anim), 20).draw(10, 10, DARKGRAY);
      Text::new(&format!("direction frame: {:.0}", dir), 20).draw(10, 40, DARKGRAY);
    });
  }

  // UnloadTexture(skillbot);
}
