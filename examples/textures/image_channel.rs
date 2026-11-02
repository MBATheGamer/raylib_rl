use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - image channel",
  );

  let fudesumi_image = Image::load("resources/fudesumi.png");

  let mut image_alpha = Image::from_channel(fudesumi_image.clone(), 3);
  image_alpha.alpha_mask(image_alpha.copy());

  let mut image_red = Image::from_channel(fudesumi_image.clone(), 0);
  image_red.alpha_mask(image_alpha.copy());

  let mut image_green = Image::from_channel(fudesumi_image.clone(), 1);
  image_green.alpha_mask(image_alpha.copy());

  let mut image_blue = Image::from_channel(fudesumi_image.clone(), 2);
  image_blue.alpha_mask(image_alpha.copy());

  let background_image = Image::gen_checked(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    SCREEN_WIDTH / 20,
    SCREEN_HEIGHT / 20,
    ORANGE,
    YELLOW,
  );

  let fudesumi_texture = Texture::load_from_image(fudesumi_image.clone());
  let texture_alpha = Texture::load_from_image(image_alpha);
  let texture_red = Texture::load_from_image(image_red);
  let texture_green = Texture::load_from_image(image_green);
  let texture_blue = Texture::load_from_image(image_blue);
  let background_texture = Texture::load_from_image(background_image);

  // UnloadImage(fudesumiImage);
  // UnloadImage(imageAlpha);
  // UnloadImage(imageRed);
  // UnloadImage(imageGreen);
  // UnloadImage(imageBlue);
  // UnloadImage(backgroundImage);

  let fudesumi_rec = Rectangle::new(
    0.0,
    0.0,
    fudesumi_image.width() as f32,
    fudesumi_image.height() as f32,
  );

  let fudesumi_pos = Rectangle::new(
    50.0,
    10.0,
    fudesumi_image.width() as f32 * 0.8,
    fudesumi_image.height() as f32 * 0.8,
  );
  let red_pos = Rectangle::new(
    410.0,
    10.0,
    fudesumi_pos.width as f32 / 2.0,
    fudesumi_pos.height as f32 / 2.0,
  );
  let green_pos = Rectangle::new(
    600.0,
    10.0,
    fudesumi_pos.width as f32 / 2.0,
    fudesumi_pos.height as f32 / 2.0,
  );
  let blue_pos = Rectangle::new(
    410.0,
    230.0,
    fudesumi_pos.width as f32 / 2.0,
    fudesumi_pos.height as f32 / 2.0,
  );
  let alpha_pos = Rectangle::new(
    600.0,
    230.0,
    fudesumi_pos.width as f32 / 2.0,
    fudesumi_pos.height as f32 / 2.0,
  );

  window.set_target_fps(60);

  while !window.should_close() {
    window.draw(|| {
      background_texture.draw(0, 0, WHITE);
      fudesumi_texture.draw_pro(fudesumi_rec, fudesumi_pos, Vector2::zero(), 0.0, WHITE);

      texture_red.draw_pro(fudesumi_rec, red_pos, Vector2::zero(), 0.0, RED);
      texture_green.draw_pro(fudesumi_rec, green_pos, Vector2::zero(), 0.0, GREEN);
      texture_blue.draw_pro(fudesumi_rec, blue_pos, Vector2::zero(), 0.0, BLUE);
      texture_alpha.draw_pro(fudesumi_rec, alpha_pos, Vector2::zero(), 0.0, WHITE);
    });
  }
}
