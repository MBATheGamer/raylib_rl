use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [text] example - format text",
  );

  let score = 100020;
  let hiscore = 200450;
  let lives = 5;

  window.set_target_fps(60);

  while !window.should_close() {
    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new(&format!("Score: {:08}", score), 20).draw(200, 80, RED);

      Text::new(&format!("HiScore: {:08}", hiscore), 20).draw(200, 120, GREEN);

      Text::new(&format!("Lives: {:02}", lives), 40).draw(200, 160, BLUE);

      Text::new(
        &format!(
          "Elapsed Time: {:02.02} ms",
          window.get_frame_time() * 1000.0
        ),
        20,
      )
      .draw(200, 220, BLACK);
    });
  }
}
