use raylib_rl::prelude::*;

const NUM_TEXTURES: usize = 3;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - image rotate",
  );

  let mut image45 = Image::load("resources/raylib_logo.png");
  let mut image90 = Image::load("resources/raylib_logo.png");
  let mut image_neg90 = Image::load("resources/raylib_logo.png");

  image45.rotate(45);
  image90.rotate(90);
  image_neg90.rotate(-90);

  let mut textures: Vec<Texture> = vec![Texture::default(); NUM_TEXTURES];

  textures[0] = image45.to_texture();
  textures[1] = image90.to_texture();
  textures[2] = image_neg90.to_texture();

  let mut current_texture = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    if MouseButton::Left.is_pressed() || KeyboardKey::Right.is_pressed() {
      current_texture = (current_texture + 1) % NUM_TEXTURES;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      textures[current_texture].draw(
        SCREEN_WIDTH / 2 - textures[current_texture].width() / 2,
        SCREEN_HEIGHT / 2 - textures[current_texture].height() / 2,
        WHITE,
      );

      Text::new("Press LEFT MOUSE BUTTON to rotate the image clockwise", 10)
        .draw(250, 420, DARKGRAY);
    });
  }
}
