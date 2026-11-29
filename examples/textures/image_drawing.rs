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

  cat.draw_to_image_pro(
    &mut parrots,
    Rectangle::new(0.0, 0.0, cat.width() as f32, cat.height() as f32),
    Rectangle::new(
      30.0,
      40.0,
      cat.width() as f32 * 1.5,
      cat.height() as f32 * 1.5,
    ),
    Vector2::zero(),
    0.0,
    WHITE,
  );

  parrots.crop(Rectangle::new(
    0.0,
    50.0,
    parrots.width() as f32,
    (parrots.height() - 100) as f32,
  ));

  Pixel::new(10.0, 10.0).draw_to_image(&mut parrots, RAYWHITE);
  Circle::new(Vector2::new(10.0, 10.0), 5.0).draw_outline_to_image(&mut parrots, RAYWHITE);
  Rectangle::new(5.0, 20.0, 10.0, 10.0).draw_to_image(&mut parrots, RAYWHITE);

  let font = Font::load("resources/custom_jupiter_crash.png");

  Text::new("PARROTS & CAT", font.base_size()).draw_to_image_ex(
    &mut parrots,
    &font,
    Vector2::new(300.0, 230.0),
    -2.0,
    WHITE,
  );

  let texture = parrots.to_texture();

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
      .draw_outline(DARKGRAY);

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
