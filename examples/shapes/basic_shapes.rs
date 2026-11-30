use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - basic shapes",
  );

  let mut rotation = 0.0;

  window.set_target_fps(60);

  while !window.should_close() {
    rotation += 0.2;

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("some basic shapes available on raylib", 20).draw(20, 20, DARKGRAY);

      Circle::new(Vector2::new(SCREEN_WIDTH as f32 / 5.0, 120.0), 35.0).draw(DARKBLUE);
      Circle::new(Vector2::new(SCREEN_WIDTH as f32 / 5.0, 220.0), 60.0)
        .draw_gradient(GREEN, SKYBLUE);
      Circle::new(Vector2::new(SCREEN_WIDTH as f32 / 5.0, 340.0), 80.0).draw_outline(DARKBLUE);
      Ellipse::new(
        Vector2::new(SCREEN_WIDTH as f32 / 5.0, 120.0),
        Vector2::new(25.0, 20.0),
      )
      .draw(YELLOW);
      Ellipse::new(
        Vector2::new(SCREEN_WIDTH as f32 / 5.0, 120.0),
        Vector2::new(30.0, 25.0),
      )
      .draw_outline(YELLOW);

      Rectangle::new(SCREEN_WIDTH as f32 / 4.0 * 2.0 - 60.0, 100.0, 120.0, 60.0).draw(RED);
      Rectangle::new(SCREEN_WIDTH as f32 / 4.0 * 2.0 - 90.0, 170.0, 180.0, 130.0)
        .draw_gradient_h(MAROON, GOLD);
      Rectangle::new(SCREEN_WIDTH as f32 / 4.0 * 2.0 - 40.0, 320.0, 80.0, 60.0)
        .draw_outline(ORANGE);

      Triangle::new(
        Vector2::new(SCREEN_WIDTH as f32 / 4.0 * 3.0, 80.0),
        Vector2::new(SCREEN_WIDTH as f32 / 4.0 * 3.0 - 60.0, 150.0),
        Vector2::new(SCREEN_WIDTH as f32 / 4.0 * 3.0 + 60.0, 150.0),
      )
      .draw(VIOLET);
      Triangle::new(
        Vector2::new(SCREEN_WIDTH as f32 / 4.0 * 3.0, 160.0),
        Vector2::new(SCREEN_WIDTH as f32 / 4.0 * 3.0 - 20.0, 230.0),
        Vector2::new(SCREEN_WIDTH as f32 / 4.0 * 3.0 + 20.0, 230.0),
      )
      .draw_outline(DARKBLUE);

      Polygon::new(
        Vector2::new(SCREEN_WIDTH as f32 / 4.0 * 3.0, 330.0),
        6,
        80.0,
        rotation,
      )
      .draw(BROWN);
      Polygon::new(
        Vector2::new(SCREEN_WIDTH as f32 / 4.0 * 3.0, 330.0),
        6,
        90.0,
        rotation,
      )
      .draw_outline(BROWN);
      Polygon::new(
        Vector2::new(SCREEN_WIDTH as f32 / 4.0 * 3.0, 330.0),
        6,
        85.0,
        rotation,
      )
      .draw_outline_ex(6.0, BEIGE);

      Line::new(
        Vector2::new(18.0, 42.0),
        Vector2::new(SCREEN_WIDTH as f32 - 18.0, 42.0),
      )
      .draw(BLACK);
    });
  }
}
