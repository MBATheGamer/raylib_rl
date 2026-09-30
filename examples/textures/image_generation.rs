use raylib_rl::prelude::*;

const NUM_TEXTURES: usize = 9;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - image generation",
  );

  let vertical_gradient = Image::gen_gradient_linear(SCREEN_WIDTH, SCREEN_HEIGHT, 0, RED, BLUE);
  let horizontal_gradient = Image::gen_gradient_linear(SCREEN_WIDTH, SCREEN_HEIGHT, 90, RED, BLUE);
  let diagonal_gradient = Image::gen_gradient_linear(SCREEN_WIDTH, SCREEN_HEIGHT, 45, RED, BLUE);
  let radial_gradient = Image::gen_gradient_radial(SCREEN_WIDTH, SCREEN_HEIGHT, 0.0, WHITE, BLACK);
  let square_gradient = Image::gen_gradient_square(SCREEN_WIDTH, SCREEN_HEIGHT, 0.0, WHITE, BLACK);
  let checked = Image::gen_checked(SCREEN_WIDTH, SCREEN_HEIGHT, 32, 32, RED, BLUE);
  let white_noise = Image::gen_white_noise(SCREEN_WIDTH, SCREEN_HEIGHT, 0.5);
  let perlin_noise = Image::gen_perlin_noise(SCREEN_WIDTH, SCREEN_HEIGHT, 50, 50, 4.0);
  let cellular = Image::gen_cellular(SCREEN_WIDTH, SCREEN_HEIGHT, 32);

  let mut textures = vec![Texture::default(); NUM_TEXTURES];

  textures[0] = Texture::load_from_image(vertical_gradient);
  textures[1] = Texture::load_from_image(horizontal_gradient);
  textures[2] = Texture::load_from_image(diagonal_gradient);
  textures[3] = Texture::load_from_image(radial_gradient);
  textures[4] = Texture::load_from_image(square_gradient);
  textures[5] = Texture::load_from_image(checked);
  textures[6] = Texture::load_from_image(white_noise);
  textures[7] = Texture::load_from_image(perlin_noise);
  textures[8] = Texture::load_from_image(cellular);

  // UnloadImage(vertical_gradient);
  // UnloadImage(horizontal_gradient);
  // UnloadImage(diagonal_gradient);
  // UnloadImage(radial_gradient);
  // UnloadImage(square_gradient);
  // UnloadImage(checked);
  // UnloadImage(white_noise);
  // UnloadImage(perlin_noise);
  // UnloadImage(cellular);

  let mut current_texture = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    if MouseButton::Left.is_pressed() || KeyboardKey::Right.is_pressed() {
      current_texture = (current_texture + 1) % NUM_TEXTURES;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      textures[current_texture].draw(0, 0, WHITE);

      Rectangle::new(30.0, 400.0, 325.0, 30.0).draw(SKYBLUE.fade(0.5));
      Rectangle::new(30.0, 400.0, 325.0, 30.0).draw_border(WHITE.fade(0.5));
      Text::new("MOUSE LEFT BUTTON to CYCLE PROCEDURAL TEXTURES", 10).draw(40, 410, WHITE);

      match current_texture {
        0 => Text::new("VERTICAL GRADIENT", 20).draw(560, 10, RAYWHITE),
        1 => Text::new("HORIZONTAL GRADIENT", 20).draw(540, 10, RAYWHITE),
        2 => Text::new("DIAGONAL GRADIENT", 20).draw(540, 10, RAYWHITE),
        3 => Text::new("RADIAL GRADIENT", 20).draw(580, 10, LIGHTGRAY),
        4 => Text::new("SQUARE GRADIENT", 20).draw(580, 10, LIGHTGRAY),
        5 => Text::new("CHECKED", 20).draw(680, 10, RAYWHITE),
        6 => Text::new("WHITE NOISE", 20).draw(640, 10, RED),
        7 => Text::new("PERLIN NOISE", 20).draw(640, 10, RED),
        8 => Text::new("CELLULAR", 20).draw(670, 10, RAYWHITE),
        _ => {}
      }
    });
  }
}
