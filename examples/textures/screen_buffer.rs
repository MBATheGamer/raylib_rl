use raylib_rl::prelude::*;

const MAX_COLORS: usize = 256;
const SCALE_FACTOR: usize = 2;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - screen buffer",
  );

  let image_width = SCREEN_WIDTH / SCALE_FACTOR as i32;
  let image_height = SCREEN_HEIGHT / SCALE_FACTOR as i32;
  let flame_width = SCREEN_WIDTH / SCALE_FACTOR as i32;

  let mut palette = [Color::new(0, 0, 0, 0); MAX_COLORS];
  let mut index_buffer = vec![0u8; (image_width * image_width) as usize];
  let mut flame_root_buffer: Vec<u8> = vec![0; flame_width as usize];

  let mut screen_image = Image::gen_color(image_width, image_height, BLACK);
  let screen_texture = screen_image.to_texture();

  for i in 0..MAX_COLORS {
    let t = i as f32 / (MAX_COLORS - 1) as f32;
    let hue = t * t;
    let saturation = t;
    let value = t;

    palette[i] = Color::from_hsv(250.0 + 150.0 * hue, saturation, value);
  }

  window.set_target_fps(60);

  while !window.should_close() {
    for x in 2..flame_width as usize {
      let mut flame = flame_root_buffer[x] as i32;
      flame += Random::get_value(0, 2);
      flame_root_buffer[x] = if flame > 255 { 255 } else { flame as u8 };
    }

    for x in 0..flame_width as usize {
      let i = x as i32 + (image_height - 1) * image_width;
      index_buffer[i as usize] = flame_root_buffer[x];
    }

    for x in 0..image_width as usize {
      if index_buffer[x] != 0 {
        index_buffer[x] = 0;
      }
    }

    for y in 1..image_height {
      for x in 0..image_width {
        let i = (x + y * image_width) as usize;
        let mut color_index = index_buffer[i];

        if color_index != 0 {
          index_buffer[i] = 0;
          let move_x = Random::get_value(0, 2) - 1;
          let new_x = x + move_x;

          if new_x > 0 && new_x < image_width {
            let iabove = (i as i32 - image_width + move_x) as usize;
            let decay = Random::get_value(0, 3);
            color_index -= if decay < color_index as i32 {
              decay as u8
            } else {
              color_index
            };
            index_buffer[iabove] = color_index;
          }
        }
      }
    }

    for y in 1..image_height {
      for x in 0..image_width {
        let i = (x + y * image_width) as usize;
        let color_index = index_buffer[i];
        let col = palette[color_index as usize];

        screen_image.draw_pixel(x, y, col);
      }
    }

    screen_texture.update(screen_image.data(0));

    window.draw(|| {
      window.clear_background(RAYWHITE);

      screen_texture.draw_ex(Vector2::zero(), 0.0, 2.0, WHITE);
    });
  }
}
