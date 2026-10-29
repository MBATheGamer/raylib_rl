use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - image drawing",
  );

  let mut cat = Image::load("resources/cat.png");
  cat.crop(Rectangle::new(100.0, 10.0, 280.0, 380.0));
  cat.flip_horizontal();
  cat.resize(150, 200);

  let mut parrots = Image::load("resources/parrots.png");

  parrots.draw(
    cat.clone(),
    Rectangle::new(0.0, 0.0, cat.width() as f32, cat.height() as f32),
    Rectangle::new(
      30.0,
      40.0,
      cat.width() as f32 * 1.5,
      cat.height() as f32 * 1.5,
    ),
    WHITE,
  );
  parrots.crop(Rectangle::new(
    0.0,
    50.0,
    parrots.width() as f32,
    (parrots.height() - 100) as f32,
  ));

  parrots.draw_pixel(10, 10, RAYWHITE);
  parrots.draw_circle_border(Vector2::new(10.0, 10.0), 5, RAYWHITE);
  parrots.draw_rectangle(Rectangle::new(5.0, 20.0, 10.0, 10.0), RAYWHITE);

  // UnloadImage(cat);

  let font = Font::load("resources/custom_jupiter_crash.png");

  parrots.draw_text_ex(
    font.clone(),
    "PARROTS & CAT",
    Vector2::new(300.0, 230.0),
    font.base_size as f32,
    -2.0,
    WHITE,
  );

  // UnloadFont(font);

  let texture = Texture::load_from_image(parrots);
  // UnloadImage(parrots);

  window.set_target_fps(60);

  while !window.should_close() {
    window.draw(|| {
      window.clear_background(RAYWHITE);

      texture.draw(
        SCREEN_WIDTH / 2 - texture.width() / 2,
        SCREEN_HEIGHT / 2 - texture.height() / 2 - 40,
        WHITE,
      );
      Rectangle::new(
        (SCREEN_WIDTH / 2 - texture.width() / 2) as f32,
        (SCREEN_HEIGHT / 2 - texture.height() / 2 - 40) as f32,
        texture.width() as f32,
        texture.height() as f32,
      )
      .draw_border(DARKGRAY);

      Text::new(
        "We are drawing only one texture from various images composed!",
        10,
      )
      .draw(240, 350, DARKGRAY);
      Text::new(
        "Source images have been cropped, scaled, flipped and copied one over the other.",
        10,
      )
      .draw(190, 370, DARKGRAY);
    });
  }
}
