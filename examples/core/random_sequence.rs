use raylib_rl::prelude::*;

#[derive(Clone, Copy)]
struct ColorRect {
  color: Color,
  rect: Rectangle,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - random sequence",
  );

  let mut rect_count = 20;
  let mut rect_size = SCREEN_WIDTH as f32 / rect_count as f32;
  let mut rectangles = generate_random_color_rect_sequence(
    rect_count as f32,
    rect_size,
    SCREEN_WIDTH as f32,
    0.75 * SCREEN_HEIGHT as f32,
  );

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::Space.is_pressed() {
      shuffle_color_rect_sequence(&mut rectangles);
    }

    if KeyboardKey::Up.is_pressed() {
      rect_count += 1;
      rect_size = SCREEN_WIDTH as f32 / rect_count as f32;
      rectangles = generate_random_color_rect_sequence(
        rect_count as f32,
        rect_size,
        SCREEN_WIDTH as f32,
        0.75 * SCREEN_HEIGHT as f32,
      );
    }

    if KeyboardKey::Down.is_pressed() {
      if rect_count >= 4 {
        rect_count -= 1;
        rect_size = SCREEN_WIDTH as f32 / rect_count as f32;
        rectangles = generate_random_color_rect_sequence(
          rect_count as f32,
          rect_size,
          SCREEN_WIDTH as f32,
          0.75 * SCREEN_HEIGHT as f32,
        );
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      for i in 0..rect_count {
        rectangles[i].rect.draw(rectangles[i].color);

        Text::new("Press SPACE to shuffle the sequence", 20).draw(10, SCREEN_HEIGHT - 96, BLACK);

        Text::new(
          "Press UP to add a rectangle and generate a new sequence",
          20,
        )
        .draw(10, SCREEN_HEIGHT - 64, BLACK);

        Text::new(
          "Press DOWN to remove a rectangle and generate a new sequence",
          20,
        )
        .draw(10, SCREEN_HEIGHT - 32, BLACK);
      }

      Text::new(&format!("Count: {} rectangles", rect_count), 20).draw(10, 10, MAROON);

      Text::draw_fps(SCREEN_WIDTH - 80, 10);
    });
  }
}

fn generate_random_color() -> Color {
  return Color::new(
    Random::get_value(0, 255) as u8,
    Random::get_value(0, 255) as u8,
    Random::get_value(0, 255) as u8,
    255,
  );
}

fn generate_random_color_rect_sequence(
  rect_count: f32,
  rect_width: f32,
  screen_width: f32,
  screen_height: f32,
) -> Vec<ColorRect> {
  let mut rectangles: Vec<ColorRect> = vec![];

  let seq = Random::load_sequence(rect_count as usize, 0, rect_count as i32 - 1);
  let rect_seq_width = rect_count * rect_width;
  let start_x = (screen_width - rect_seq_width) * 0.5;

  for i in 0..rect_count as usize {
    let rect_height = Utils::remap(seq[i] as f32, 0.0, rect_count - 1.0, 0.0, screen_height);

    rectangles.push(ColorRect {
      color: generate_random_color(),
      rect: Rectangle {
        x: start_x + i as f32 * rect_width,
        y: screen_height - rect_height,
        width: rect_width,
        height: rect_height,
      },
    });
  }

  return rectangles;
}

fn shuffle_color_rect_sequence(rectangles: &mut Vec<ColorRect>) {
  let seq = Random::load_sequence(rectangles.len(), 0, rectangles.len() as i32 - 1);

  for i in 0..rectangles.len() {
    let tmp = rectangles[i];
    rectangles[i] = rectangles[seq[i] as usize];
    rectangles[seq[i] as usize] = tmp;
  }
}
