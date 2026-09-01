use raylib_rl::prelude::*;

const MAX_COLORS_COUNT: usize = 21;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - colors palette",
  );

  let colors = [
    DARKGRAY, MAROON, ORANGE, DARKGREEN, DARKBLUE, DARKPURPLE, DARKBROWN, GRAY, RED, GOLD, LIME,
    BLUE, VIOLET, BROWN, LIGHTGRAY, PINK, YELLOW, GREEN, SKYBLUE, PURPLE, BEIGE,
  ];

  let color_names = [
    "DARKGRAY",
    "MAROON",
    "ORANGE",
    "DARKGREEN",
    "DARKBLUE",
    "DARKPURPLE",
    "DARKBROWN",
    "GRAY",
    "RED",
    "GOLD",
    "LIME",
    "BLUE",
    "VIOLET",
    "BROWN",
    "LIGHTGRAY",
    "PINK",
    "YELLOW",
    "GREEN",
    "SKYBLUE",
    "PURPLE",
    "BEIGE",
  ];

  let mut colors_recs = [Rectangle::default(); MAX_COLORS_COUNT];

  for i in 0..MAX_COLORS_COUNT {
    colors_recs[i].x = 20.0 + 100.0 * (i % 7) as f32 + 10.0 * (i % 7) as f32;
    colors_recs[i].y = 80.0 + 100.0 * (i / 7) as f32 + 10.0 * i as f32 / 7.0;
    colors_recs[i].width = 100.0;
    colors_recs[i].height = 100.0;
  }

  let mut color_state = [false; MAX_COLORS_COUNT];

  window.set_target_fps(60);

  while !window.should_close() {
    let mouse_point = Mouse::get_position();

    for i in 0..MAX_COLORS_COUNT {
      if colors_recs[i].contains(mouse_point) {
        color_state[i] = true;
      } else {
        color_state[i] = false;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("raylib colors palette", 20).draw(28, 42, BLACK);
      Text::new("press SPACE to see all colors", 10).draw(
        window.get_screen_width() - 180,
        window.get_screen_height() - 40,
        GRAY,
      );

      for i in 0..MAX_COLORS_COUNT {
        colors_recs[i].draw(colors[i].fade(if color_state[i] { 0.6 } else { 1.0 }));

        if KeyboardKey::Space.is_down() || color_state[i] {
          Rectangle::new(
            colors_recs[i].x,
            colors_recs[i].y + colors_recs[i].height - 26.0,
            colors_recs[i].width,
            20.0,
          )
          .draw(BLACK);
          colors_recs[i].draw_border_ex(6.0, BLACK.fade(0.3));
          Text::new(color_names[i], 10).draw(
            (colors_recs[i].x + colors_recs[i].width
              - Text::new(color_names[i], 10).measure() as f32
              - 12.0) as i32,
            (colors_recs[i].y + colors_recs[i].height - 20.0) as i32,
            colors[i],
          );
        }
      }
    });
  }
}
