use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [text] example - font spritefont",
  );

  let msg1 = "THIS IS A custom SPRITE FONT...";
  let msg2 = "...and this is ANOTHER CUSTOM font...";
  let msg3 = "...and a THIRD one! GREAT! :D";

  let font1 = Font::load("resources/custom_mecha.png");
  let font2 = Font::load("resources/custom_alagard.png");
  let font3 = Font::load("resources/custom_jupiter_crash.png");

  let font_position1 = Vector2::new(
    SCREEN_WIDTH as f32 / 2.0
      - Text::new(msg1, font1.base_size())
        .measure_ex(font1.clone(), -3.0)
        .x
        / 2.0,
    SCREEN_HEIGHT as f32 / 2.0 - font1.base_size() as f32 / 2.0 - 80.0,
  );

  let font_position2 = Vector2::new(
    SCREEN_WIDTH as f32 / 2.0
      - Text::new(msg2, font2.base_size())
        .measure_ex(font2.clone(), -2.0)
        .x
        / 2.0,
    SCREEN_HEIGHT as f32 / 2.0 - font2.base_size() as f32 / 2.0 - 10.0,
  );

  let font_position3 = Vector2::new(
    SCREEN_WIDTH as f32 / 2.0
      - Text::new(msg3, font3.base_size())
        .measure_ex(font3.clone(), 2.0)
        .x
        / 2.0,
    SCREEN_HEIGHT as f32 / 2.0 - font3.base_size() as f32 / 2.0 + 50.0,
  );

  window.set_target_fps(60);

  while !window.should_close() {
    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new(msg1, font1.base_size()).draw_ex(&font1, font_position1, -3.0, WHITE);
      Text::new(msg2, font2.base_size()).draw_ex(&font2, font_position2, -2.0, WHITE);
      Text::new(msg3, font3.base_size()).draw_ex(&font3, font_position3, 2.0, WHITE);
    });
  }
}
