use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  const VIRTUAL_SCREEN_WIDTH: i32 = 160;
  const VIRTUAL_SCREEN_HEIGHT: i32 = 90;

  const VIRTUAL_RATIO: f32 = SCREEN_WIDTH as f32 / VIRTUAL_SCREEN_WIDTH as f32;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - smooth pixelperfect",
  );

  let mut world_space_camera = Camera2D {
    zoom: 1.0,
    ..Default::default()
  };

  let mut screen_space_camera = Camera2D {
    zoom: 1.0,
    ..Default::default()
  };

  let target = RenderTexture::load(VIRTUAL_SCREEN_WIDTH, VIRTUAL_SCREEN_HEIGHT);

  let rec01 = Rectangle::new(70.0, 35.0, 20.0, 20.0);
  let rec02 = Rectangle::new(90.0, 55.0, 30.0, 10.0);
  let rec03 = Rectangle::new(80.0, 65.0, 15.0, 25.0);

  let source_rec = Rectangle::new(
    0.0,
    0.0,
    target.texture().width() as f32,
    -target.texture().height() as f32,
  );
  let dest_rec = Rectangle::new(
    -VIRTUAL_RATIO,
    -VIRTUAL_RATIO,
    SCREEN_WIDTH as f32 + (VIRTUAL_RATIO * 2.0),
    SCREEN_HEIGHT as f32 + (VIRTUAL_RATIO * 2.0),
  );

  let origin = Vector2::new(0.0, 0.0);

  let mut rotation = 0.0;

  window.set_target_fps(60);

  while !window.should_close() {
    rotation += 60.0 * window.get_frame_time();

    let camera_x = window.get_time().sin() * 50.0 - 10.0;
    let camera_y = window.get_time().cos() * 30.0;

    screen_space_camera.target = Vector2::new(camera_x as f32, camera_y as f32);

    world_space_camera.target.x = screen_space_camera.target.x.trunc();
    screen_space_camera.target.x -= world_space_camera.target.x;
    screen_space_camera.target.x *= VIRTUAL_RATIO;

    world_space_camera.target.y = screen_space_camera.target.y.trunc();
    screen_space_camera.target.y -= world_space_camera.target.y;
    screen_space_camera.target.y *= VIRTUAL_RATIO;

    target.texture_mode(|| {
      window.clear_background(RAYWHITE);

      world_space_camera.draw_mode(|| {
        rec01.draw_pro(origin, rotation, BLACK);
        rec02.draw_pro(origin, -rotation, RED);
        rec03.draw_pro(origin, rotation + 45.0, BLUE);
      });
    });

    window.draw(|| {
      window.clear_background(RED);

      screen_space_camera.draw_mode(|| {
        target
          .texture()
          .draw_pro(source_rec, dest_rec, origin, 0.0, WHITE);
      });

      Text::new(
        &format!("Screen resolution: {}x{}", SCREEN_WIDTH, SCREEN_HEIGHT),
        20,
      )
      .draw(10, 10, DARKBLUE);
      Text::new(
        &format!(
          "World resolution: {}x{}",
          VIRTUAL_SCREEN_WIDTH, VIRTUAL_SCREEN_HEIGHT
        ),
        20,
      )
      .draw(10, 40, DARKGREEN);
      Text::draw_fps(window.get_screen_width() - 95, 10);
    });
  }
}
