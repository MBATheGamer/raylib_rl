use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - image kernel",
  );

  let mut image = Image::load("resources/cat.png");

  let mut gaussiankernel = [1.0, 2.0, 1.0, 2.0, 4.0, 2.0, 1.0, 2.0, 1.0];

  let mut sobelkernel = [1.0, 0.0, -1.0, 2.0, 0.0, -2.0, 1.0, 0.0, -1.0];

  let mut sharpenkernel = [0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0];

  normalize_kernel(&mut gaussiankernel);
  normalize_kernel(&mut sharpenkernel);
  normalize_kernel(&mut sobelkernel);

  let mut cat_sharpend = image.copy();
  cat_sharpend.kernel_convolution(&sharpenkernel);

  let mut cat_sobel = image.copy();
  cat_sobel.kernel_convolution(&sobelkernel);

  let mut cat_gaussian = image.copy();

  for _ in 0..6 {
    cat_gaussian.kernel_convolution(&gaussiankernel);
  }

  image.crop(Rectangle::new(0.0, 0.0, 200.0, 450.0));
  cat_gaussian.crop(Rectangle::new(0.0, 0.0, 200.0, 450.0));
  cat_sobel.crop(Rectangle::new(0.0, 0.0, 200.0, 450.0));
  cat_sharpend.crop(Rectangle::new(0.0, 0.0, 200.0, 450.0));

  let texture = Texture::load_from_image(image);
  let cat_sharpend_texture = Texture::load_from_image(cat_sharpend);
  let cat_sobel_texture = Texture::load_from_image(cat_sobel);
  let cat_gaussian_texture = Texture::load_from_image(cat_gaussian);

  window.set_target_fps(60);

  while !window.should_close() {
    window.draw(|| {
      window.clear_background(RAYWHITE);

      cat_sharpend_texture.draw(0, 0, WHITE);
      cat_sobel_texture.draw(200, 0, WHITE);
      cat_gaussian_texture.draw(400, 0, WHITE);
      texture.draw(600, 0, WHITE);
    });
  }
}

fn normalize_kernel(kernel: &mut [f32]) {
  let mut sum = 0.0;
  for i in 0..kernel.len() {
    sum += kernel[i];
  }

  if sum != 0.0 {
    for i in 0..kernel.len() {
      kernel[i] /= sum;
    }
  }
}
