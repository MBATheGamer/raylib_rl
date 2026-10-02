use std::os::raw::c_void;

use raylib_rl::prelude::*;

const NUM_PROCESSES: usize = 9;

#[derive(Clone, Copy)]
enum ImageProcess {
  None = 0,
  ColorGrayscale,
  ColorTint,
  ColorInvert,
  ColorContrast,
  ColorBrightness,
  GaussianBlur,
  FlipVertical,
  FlipHorizontal,
}

impl ImageProcess {
  pub fn get(i: usize) -> ImageProcess {
    match i {
      1 => ImageProcess::ColorGrayscale,
      2 => ImageProcess::ColorTint,
      3 => ImageProcess::ColorInvert,
      4 => ImageProcess::ColorContrast,
      5 => ImageProcess::ColorBrightness,
      6 => ImageProcess::GaussianBlur,
      7 => ImageProcess::FlipVertical,
      8 => ImageProcess::FlipHorizontal,
      _ => ImageProcess::None,
    }
  }

  pub fn next(&self) -> ImageProcess {
    let next = *self as usize + 1;
    if next > 8 {
      ImageProcess::None
    } else {
      ImageProcess::get(next)
    }
  }

  pub fn prev(&self) -> ImageProcess {
    let prev = *self as i32 - 1;
    if prev < 0 {
      ImageProcess::FlipHorizontal
    } else {
      ImageProcess::get(prev as usize)
    }
  }
}

const PROCESS_TEXT: [&'static str; 9] = [
  "NO PROCESSING",
  "COLOR GRAYSCALE",
  "COLOR TINT",
  "COLOR INVERT",
  "COLOR CONTRAST",
  "COLOR BRIGHTNESS",
  "GAUSSIAN BLUR",
  "FLIP VERTICAL",
  "FLIP HORIZONTAL",
];

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - image processing",
  );

  let mut im_origin = Image::load("resources/parrots.png");
  im_origin.format(PixelFormat::UncompressedR8G8B8A8);
  let texture = Texture::load_from_image(im_origin.clone());

  // let mut im_copy = im_origin.copy();

  let mut current_process = ImageProcess::None;
  let mut texture_reload = false;

  let mut toggle_recs = [Rectangle::default(); NUM_PROCESSES];
  let mut mouse_hover_rec = -1;

  for i in 0..NUM_PROCESSES {
    toggle_recs[i] = Rectangle::new(40.0, (50 + 32 * i) as f32, 150.0, 30.0);
  }

  window.set_target_fps(60);

  while !window.should_close() {
    for i in 0..NUM_PROCESSES {
      if toggle_recs[i].contains(Mouse::get_position()) {
        mouse_hover_rec = i as i32;

        if MouseButton::Left.is_released() {
          current_process = ImageProcess::get(i);
          texture_reload = true;
        }
        break;
      } else {
        mouse_hover_rec = -1;
      }
    }

    if KeyboardKey::Down.is_pressed() {
      current_process = current_process.next();
      texture_reload = true;
    } else if KeyboardKey::Up.is_pressed() {
      current_process = current_process.prev();
      texture_reload = true;
    }

    if texture_reload {
      let mut im_copy = im_origin.copy();

      match current_process {
        ImageProcess::ColorGrayscale => im_copy.color_grayscale(),
        ImageProcess::ColorTint => im_copy.color_tint(GREEN),
        ImageProcess::ColorInvert => im_copy.color_invert(),
        ImageProcess::ColorContrast => im_copy.color_contrast(-40.0),
        ImageProcess::ColorBrightness => im_copy.color_brightness(-80),
        ImageProcess::GaussianBlur => im_copy.blur_gaussian(10),
        ImageProcess::FlipVertical => im_copy.flip_vertical(),
        ImageProcess::FlipHorizontal => im_copy.flip_horizontal(),
        ImageProcess::None => {}
      }

      let pixels = im_copy.to_colors();
      texture.update(pixels as *const c_void);
      // UnloadImageColors(pixels);

      texture_reload = false;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("IMAGE PROCESSING:", 10).draw(40, 30, DARKGRAY);

      for i in 0..NUM_PROCESSES {
        toggle_recs[i].draw(
          if i == current_process as usize || i == mouse_hover_rec as usize {
            SKYBLUE
          } else {
            LIGHTGRAY
          },
        );
        toggle_recs[i].draw_border(
          if i == current_process as usize || i == mouse_hover_rec as usize {
            BLUE
          } else {
            GRAY
          },
        );
        Text::new(PROCESS_TEXT[i], 10).draw(
          (toggle_recs[i].x + toggle_recs[i].width / 2.0
            - Text::new(PROCESS_TEXT[i], 10).measure() as f32 / 2.0) as i32,
          toggle_recs[i].y as i32 + 11,
          if i == current_process as usize || i == mouse_hover_rec as usize {
            DARKBLUE
          } else {
            DARKGRAY
          },
        );
      }

      texture.draw(
        SCREEN_WIDTH - texture.width - 60,
        SCREEN_HEIGHT / 2 - texture.height / 2,
        WHITE,
      );
      Rectangle::new(
        (SCREEN_WIDTH - texture.width - 60) as f32,
        (SCREEN_HEIGHT / 2 - texture.height / 2) as f32,
        texture.width as f32,
        texture.height as f32,
      )
      .draw_border(BLACK);
    });
  }
}
