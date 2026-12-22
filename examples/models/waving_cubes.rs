use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - waving cubes",
  );

  let mut camera = Camera3D::new(
    Vector3::new(30.0, 20.0, 30.0),
    Vector3::new(0.0, 0.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    70.0,
    CameraProjection::Perspective,
  );

  const NUM_BLOCKS: i32 = 15;

  window.set_target_fps(60);

  while !window.should_close() {
    let time = window.time();

    let scale = (2.0 + time.sin() as f32) * 0.7;

    let camera_time = time * 0.3;
    camera.position.x = camera_time.cos() as f32 * 40.0;
    camera.position.z = camera_time.sin() as f32 * 40.0;

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        Grid::new(10, 5.0).draw();

        for x in 0..NUM_BLOCKS {
          for y in 0..NUM_BLOCKS {
            for z in 0..NUM_BLOCKS {
              let block_scale = (x + y + z) as f32 / 30.0;

              let scatter = (block_scale * 20.0 + (time * 4.0) as f32).sin();

              let cube_pos = Vector3::new(
                (x - NUM_BLOCKS / 2) as f32 * (scale * 3.0) + scatter,
                (y - NUM_BLOCKS / 2) as f32 * (scale * 2.0) + scatter,
                (z - NUM_BLOCKS / 2) as f32 * (scale * 3.0) + scatter,
              );

              let cube_color = Color::from_hsv((((x + y + z) * 18) % 360) as f32, 0.75, 0.9);

              let cube_size = (2.4 - scale) * block_scale;

              Cube::new(cube_pos, cube_size, cube_size, cube_size).draw(cube_color);
            }
          }
        }
      });

      Text::draw_fps(10, 10);
    });
  }
}
