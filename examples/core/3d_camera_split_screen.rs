use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - 3d camera split screen",
  );

  let mut camera_player1 = Camera3D::new(
    Vector3::new(0.0, 1.0, -3.0),
    Vector3::new(0.0, 1.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let screen_player1 = RenderTexture::load(SCREEN_WIDTH / 2, SCREEN_HEIGHT);

  let mut camera_player2 = Camera3D::new(
    Vector3::new(-3.0, 3.0, 0.0),
    Vector3::new(0.0, 3.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let screen_player2 = RenderTexture::load(SCREEN_WIDTH / 2, SCREEN_HEIGHT);

  let split_screen_rect = Rectangle {
    x: 0.0,
    y: 0.0,
    width: screen_player1.texture().width() as f32,
    height: -screen_player1.texture().height() as f32,
  };

  let count = 5;
  let spacing = 4.0;

  window.set_target_fps(60);

  while !window.should_close() {
    let offset_this_frame = 10.0 * window.get_frame_time();

    if KeyboardKey::W.is_down() {
      camera_player1.position.z += offset_this_frame;
      camera_player1.target.z += offset_this_frame;
    } else if KeyboardKey::S.is_down() {
      camera_player1.position.z -= offset_this_frame;
      camera_player1.target.z -= offset_this_frame;
    }

    if KeyboardKey::Up.is_down() {
      camera_player2.position.x += offset_this_frame;
      camera_player2.target.x += offset_this_frame;
    } else if KeyboardKey::Down.is_down() {
      camera_player2.position.x -= offset_this_frame;
      camera_player2.target.x -= offset_this_frame;
    }

    screen_player1.texture_mode(|| {
      window.clear_background(SKYBLUE);

      camera_player1.draw_mode(|| {
        Plane::new(Vector3::new(0.0, 0.0, 0.0), Vector2::new(50.0, 50.0)).draw(BEIGE);

        let mut x = -count as f32 * spacing;
        while x <= count as f32 * spacing {
          let mut z = -count as f32 * spacing;
          while z <= count as f32 * spacing {
            Cube::new(Vector3::new(x, 1.5, z), 1.0, 1.0, 1.0).draw(LIME);
            Cube::new(Vector3::new(x, 0.5, z), 0.25, 1.0, 0.25).draw(BROWN);
            z += spacing;
          }

          x += spacing;
        }

        Cube::new(camera_player1.position, 1.0, 1.0, 1.0).draw(RED);
        Cube::new(camera_player2.position, 1.0, 1.0, 1.0).draw(BLUE);
      });

      Rectangle::new(0.0, 0.0, window.get_screen_width() as f32 / 2.0, 40.0)
        .draw(RAYWHITE.fade(0.8));
      Text::new("PLAYER1: W/S to move", 20).draw(10, 10, MAROON);
    });

    screen_player2.texture_mode(|| {
      window.clear_background(SKYBLUE);

      camera_player2.draw_mode(|| {
        Plane::new(Vector3::zero(), Vector2::new(50.0, 50.0)).draw(BEIGE);

        let mut x = -count as f32 * spacing;
        while x <= count as f32 * spacing {
          let mut z = -count as f32 * spacing;
          while z <= count as f32 * spacing {
            Cube::new(Vector3::new(x, 1.5, z), 1.0, 1.0, 1.0).draw(LIME);
            Cube::new(Vector3::new(x, 0.5, z), 0.25, 1.0, 0.25).draw(BROWN);
            z += spacing;
          }

          x += spacing;
        }

        Cube::new(camera_player1.position, 1.0, 1.0, 1.0).draw(RED);
        Cube::new(camera_player2.position, 1.0, 1.0, 1.0).draw(BLUE);
      });

      Rectangle::new(0.0, 0.0, window.get_screen_width() as f32 / 2.0, 40.0)
        .draw(RAYWHITE.fade(0.8));
      Text::new("PLAYER2: UP/DOWN to move", 20).draw(10, 10, DARKBLUE);
    });

    window.draw(|| {
      window.clear_background(BLACK);

      screen_player1
        .texture()
        .draw_rec(split_screen_rect, Vector2::zero(), WHITE);
      screen_player2.texture().draw_rec(
        split_screen_rect,
        Vector2::new(SCREEN_WIDTH as f32 / 2.0, 0.0),
        WHITE,
      );

      Rectangle::new(
        window.get_screen_width() as f32 / 2.0 - 2.0,
        0.0,
        4.0,
        window.get_screen_height() as f32,
      )
      .draw(LIGHTGRAY);
    });
  }
}
