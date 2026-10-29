use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - srcrec dstrec",
  );

  let scarfy = Texture::load("resources/scarfy.png");

  let frame_width = scarfy.width() / 6;
  let frame_height = scarfy.height();

  let source_rec = Rectangle::new(0.0, 0.0, frame_width as f32, frame_height as f32);

  let dest_rec = Rectangle::new(
    SCREEN_WIDTH as f32 / 2.0,
    SCREEN_HEIGHT as f32 / 2.0,
    frame_width as f32 * 2.0,
    frame_height as f32 * 2.0,
  );

  let origin = Vector2::new(frame_width as f32, frame_height as f32);

  let mut rotation = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    rotation += 1;

    window.draw(|| {
      window.clear_background(RAYWHITE);

      scarfy.draw_pro(source_rec, dest_rec, origin, rotation as f32, WHITE);

      Line::new(
        Vector2::new(dest_rec.x.trunc(), 0.0),
        Vector2::new(dest_rec.x.trunc(), SCREEN_HEIGHT as f32),
      )
      .draw(GRAY);
      Line::new(
        Vector2::new(0.0, dest_rec.y.trunc()),
        Vector2::new(SCREEN_WIDTH as f32, dest_rec.y),
      )
      .draw(GRAY);

      Text::new("(c) Scarfy sprite by Eiden Marsal", 10).draw(
        SCREEN_WIDTH - 200,
        SCREEN_HEIGHT - 20,
        GRAY,
      );
    });
  }
}
