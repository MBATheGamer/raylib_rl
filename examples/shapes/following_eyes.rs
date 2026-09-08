use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - following eyes",
  );

  let sclera_left_position = Vector2::new(
    window.get_screen_width() as f32 / 2.0 - 100.0,
    window.get_screen_height() as f32 / 2.0,
  );
  let sclera_right_position = Vector2::new(
    window.get_screen_width() as f32 / 2.0 + 100.0,
    window.get_screen_height() as f32 / 2.0,
  );
  let sclera_radius = 80.0;

  let iris_radius = 24.0;

  window.set_target_fps(60);

  while !window.should_close() {
    let mut iris_left_position = Mouse::get_position();
    let mut iris_right_position = Mouse::get_position();

    let sclera_left = Circle::new(sclera_left_position, sclera_radius - iris_radius);
    if !sclera_left.contains(iris_left_position) {
      let dx = iris_left_position.x - sclera_left_position.x;
      let dy = iris_left_position.y - sclera_left_position.y;

      let angle = dy.atan2(dx);

      let dxx = (sclera_radius - iris_radius) * angle.cos();
      let dyy = (sclera_radius - iris_radius) * angle.sin();

      iris_left_position.x = sclera_left_position.x + dxx;
      iris_left_position.y = sclera_left_position.y + dyy;
    }

    let sclera_right = Circle::new(sclera_right_position, sclera_radius - iris_radius);
    if !sclera_right.contains(iris_right_position) {
      let dx = iris_right_position.x - sclera_right_position.x;
      let dy = iris_right_position.y - sclera_right_position.y;

      let angle = dy.atan2(dx);

      let dxx = (sclera_radius - iris_radius) * angle.cos();
      let dyy = (sclera_radius - iris_radius) * angle.sin();

      iris_right_position.x = sclera_right_position.x + dxx;
      iris_right_position.y = sclera_right_position.y + dyy;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Circle::new(sclera_left_position, sclera_radius).draw(LIGHTGRAY);
      Circle::new(iris_left_position, iris_radius).draw(BROWN);
      Circle::new(iris_left_position, 10.0).draw(BLACK);

      Circle::new(sclera_right_position, sclera_radius).draw(LIGHTGRAY);
      Circle::new(iris_right_position, iris_radius).draw(DARKGREEN);
      Circle::new(iris_right_position, 10.0).draw(BLACK);

      Text::draw_fps(10, 10);
    });
  }
}
