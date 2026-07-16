use raylib_rl::prelude::*;

fn main() {
  const MAX_BUILDINGS: usize = 100;
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - 2d camera",
  );

  let mut player = Rectangle::with_all(400.0, 280.0, 40.0, 40.0, RED);
  let mut buildings: Vec<Rectangle> = vec![];

  let mut spacing = 0.0;

  for i in 0..MAX_BUILDINGS {
    let height = Utils::get_random_value(100, 800);
    buildings.push(Rectangle::with_all(
      -6000.0 + spacing,
      (SCREEN_HEIGHT - 130 - height) as f32,
      Utils::get_random_value(50, 200) as f32,
      height as f32,
      Color::new(
        Utils::get_random_value(200, 240) as u8,
        Utils::get_random_value(200, 240) as u8,
        Utils::get_random_value(200, 250) as u8,
        255,
      ),
    ));

    spacing += buildings[i as usize].width;
  }

  let mut camera = Camera2D::new(
    Vector2::new(player.x + 20.0, player.y + 20.0),
    Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0),
    0.0,
    1.0,
  );

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::Right.is_down() {
      player.x += 2.0;
    } else if KeyboardKey::Left.is_down() {
      player.x -= 2.0;
    }

    camera.target = Vector2::new(player.x + 20.0, player.y + 20.0);

    if KeyboardKey::A.is_down() {
      camera.rotation -= 1.0;
    } else if KeyboardKey::S.is_down() {
      camera.rotation += 1.0;
    }

    if camera.rotation > 40.0 {
      camera.rotation = 40.0;
    } else if camera.rotation < -40.0 {
      camera.rotation = -40.0;
    }

    camera.zoom = (camera.zoom.ln() + Mouse::get_wheel_move() * 0.1).exp();

    if camera.zoom > 3.0 {
      camera.zoom = 3.0;
    } else if camera.zoom < 0.1 {
      camera.zoom = 0.1;
    }

    if KeyboardKey::R.is_pressed() {
      camera.zoom = 1.0;
      camera.rotation = 0.0;
    }

    window.prepare();

    window.clear_background(RAYWHITE);

    camera.draw_mode(|| {
      Rectangle::with_all(-6000.0, 320.0, 13000.0, 8000.0, DARKGRAY).draw();

      for i in 0..MAX_BUILDINGS {
        buildings[i].draw();
      }

      player.draw();

      Line::with_all(
        Vector2::new(camera.target.x, -SCREEN_HEIGHT as f32 * 10.0),
        Vector2::new(camera.target.x, SCREEN_HEIGHT as f32 * 10.0),
        1.0,
        GREEN,
      )
      .draw();
      Line::with_all(
        Vector2::new(-SCREEN_WIDTH as f32 * 10.0, camera.target.y),
        Vector2::new(SCREEN_WIDTH as f32 * 10.0, camera.target.y),
        1.0,
        GREEN,
      )
      .draw();
    });

    Text::with_all("SCREEN AREA", Vector2::new(640.0, 10.0), 20, RED).draw();

    Rectangle::with_all(0.0, 0.0, SCREEN_WIDTH as f32, 5.0, RED).draw();
    Rectangle::with_all(0.0, 5.0, 5.0, SCREEN_HEIGHT as f32 - 10.0, RED).draw();
    Rectangle::with_all(
      SCREEN_WIDTH as f32 - 5.0,
      5.0,
      5.0,
      SCREEN_HEIGHT as f32 - 10.0,
      RED,
    )
    .draw();
    Rectangle::with_all(
      0.0,
      SCREEN_HEIGHT as f32 - 5.0,
      SCREEN_WIDTH as f32,
      5.0,
      RED,
    )
    .draw();

    Rectangle::with_all(10.0, 10.0, 250.0, 113.0, SKYBLUE.fade(0.5)).draw();
    Rectangle::with_all(10.0, 10.0, 250.0, 113.0, BLUE).draw_lines();

    Text::with_all(
      "Free 2D camera controls:",
      Vector2::new(20.0, 20.0),
      10,
      BLACK,
    )
    .draw();
    Text::with_all(
      "- Right/Left to move player",
      Vector2::new(40.0, 40.0),
      10,
      DARKGRAY,
    )
    .draw();
    Text::with_all(
      "- Mouse Wheel to Zoom in-out",
      Vector2::new(40.0, 60.0),
      10,
      DARKGRAY,
    )
    .draw();
    Text::with_all("- A / S to Rotate", Vector2::new(40.0, 80.0), 10, DARKGRAY).draw();
    Text::with_all(
      "- R to reset Zoom and Rotation",
      Vector2::new(40.0, 100.0),
      10,
      DARKGRAY,
    )
    .draw();

    window.display();
  }
}
