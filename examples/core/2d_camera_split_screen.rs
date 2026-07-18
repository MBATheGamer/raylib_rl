use raylib_rl::prelude::*;

fn main() {
  const PLAYER_SIZE: i32 = 40;

  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 440;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - 2d camera split screen",
  );

  let mut player1 = Rectangle::new(200.0, 200.0, PLAYER_SIZE as f32, PLAYER_SIZE as f32);
  let mut player2 = Rectangle::new(250.0, 200.0, PLAYER_SIZE as f32, PLAYER_SIZE as f32);

  let mut camera1 = Camera2D {
    target: Vector2::new(player1.x, player1.y),
    offset: Vector2::new(200.0, 200.0),
    rotation: 0.0,
    zoom: 1.0,
  };

  let mut camera2 = Camera2D {
    target: Vector2::new(player2.x, player2.y),
    offset: Vector2::new(200.0, 200.0),
    rotation: 0.0,
    zoom: 1.0,
  };

  let screen_camera1 = RenderTexture::load(SCREEN_WIDTH / 2, SCREEN_HEIGHT);
  let screen_camera2 = RenderTexture::load(SCREEN_WIDTH / 2, SCREEN_HEIGHT);

  let split_screen_rect = Rectangle::new(
    0.0,
    0.0,
    screen_camera1.texture.width as f32,
    -screen_camera1.texture.height as f32,
  );

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::S.is_down() {
      player1.y += 3.0;
    } else if KeyboardKey::W.is_down() {
      player1.y -= 3.0;
    }
    if KeyboardKey::D.is_down() {
      player1.x += 3.0;
    } else if KeyboardKey::A.is_down() {
      player1.x -= 3.0;
    }

    if KeyboardKey::Up.is_down() {
      player2.y -= 3.0;
    } else if KeyboardKey::Down.is_down() {
      player2.y += 3.0;
    }
    if KeyboardKey::Right.is_down() {
      player2.x += 3.0;
    } else if KeyboardKey::Left.is_down() {
      player2.x -= 3.0;
    }

    camera1.target = Vector2::new(player1.x, player1.y);
    camera2.target = Vector2::new(player2.x, player2.y);

    screen_camera1.texture_mode(|| {
      window.clear_background(RAYWHITE);

      camera1.draw_mode(|| {
        for i in 0..(SCREEN_WIDTH / PLAYER_SIZE + 1) {
          Line::new(
            Vector2::new((PLAYER_SIZE * i) as f32, 0.0),
            Vector2::new((PLAYER_SIZE * i) as f32, SCREEN_HEIGHT as f32),
          )
          .draw(LIGHTGRAY);
        }

        for i in 0..(SCREEN_HEIGHT / PLAYER_SIZE + 1) {
          Line::new(
            Vector2::new(0.0, (PLAYER_SIZE * i) as f32),
            Vector2::new(SCREEN_WIDTH as f32, (PLAYER_SIZE * i) as f32),
          )
          .draw(LIGHTGRAY);
        }

        for i in 0..(SCREEN_WIDTH / PLAYER_SIZE) {
          for j in 0..(SCREEN_HEIGHT / PLAYER_SIZE) {
            Text::with_all(
              &format!("[{},{}]", i, j),
              Vector2::new(
                10.0 + (PLAYER_SIZE * i) as f32,
                15.0 + (PLAYER_SIZE * j) as f32,
              ),
              10,
              LIGHTGRAY,
            )
            .draw();
          }
        }

        player1.draw(RED);
        player2.draw(BLUE);
      });

      Rectangle::new(0.0, 0.0, window.get_screen_width() as f32 / 2.0, 30.0)
        .draw(RAYWHITE.fade(0.6));
      Text::with_all(
        "PLAYER1: W/S/A/D to move",
        Vector2::new(10.0, 10.0),
        10,
        MAROON,
      )
      .draw();
    });

    screen_camera2.texture_mode(|| {
      window.clear_background(RAYWHITE);

      camera2.draw_mode(|| {
        for i in 0..(SCREEN_WIDTH / PLAYER_SIZE + 1) {
          Line::new(
            Vector2::new((PLAYER_SIZE * i) as f32, 0.0),
            Vector2::new((PLAYER_SIZE * i) as f32, SCREEN_HEIGHT as f32),
          )
          .draw(LIGHTGRAY);
        }

        for i in 0..(SCREEN_HEIGHT / PLAYER_SIZE + 1) {
          Line::new(
            Vector2::new(0.0, (PLAYER_SIZE * i) as f32),
            Vector2::new(SCREEN_WIDTH as f32, (PLAYER_SIZE * i) as f32),
          )
          .draw(LIGHTGRAY);
        }

        for i in 0..(SCREEN_WIDTH / PLAYER_SIZE) {
          for j in 0..(SCREEN_HEIGHT / PLAYER_SIZE) {
            Text::with_all(
              &format!("[{},{}]", i, j),
              Vector2::new(
                10.0 + (PLAYER_SIZE * i) as f32,
                15.0 + (PLAYER_SIZE * j) as f32,
              ),
              10,
              LIGHTGRAY,
            )
            .draw();
          }
        }

        player1.draw(RED);
        player2.draw(BLUE);
      });

      Rectangle::new(0.0, 0.0, window.get_screen_width() as f32 / 2.0, 30.0)
        .draw(RAYWHITE.fade(0.6));
      Text::with_all(
        "PLAYER2: UP/DOWN/LEFT/RIGHT to move",
        Vector2::new(10.0, 10.0),
        10,
        DARKBLUE,
      )
      .draw();
    });

    window.prepare();
    window.clear_background(BLACK);

    screen_camera1
      .texture
      .draw_rec(split_screen_rect, Vector2::zero(), WHITE);
    screen_camera2.texture.draw_rec(
      split_screen_rect,
      Vector2::new((SCREEN_WIDTH / 2) as f32, 0.0),
      WHITE,
    );
    Rectangle::new(
      window.get_screen_width() as f32 / 2.0 - 2.0,
      0.0,
      4.0,
      window.get_screen_height() as f32,
    )
    .draw(LIGHTGRAY);
    window.display();
  }
}
