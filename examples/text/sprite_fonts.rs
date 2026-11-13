use raylib_rl::prelude::*;

const MAX_FONTS: usize = 8;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [text] example - sprite fonts",
  );

  let fonts = [
    Font::load("resources/sprite_fonts/alagard.png"),
    Font::load("resources/sprite_fonts/pixelplay.png"),
    Font::load("resources/sprite_fonts/mecha.png"),
    Font::load("resources/sprite_fonts/setback.png"),
    Font::load("resources/sprite_fonts/romulus.png"),
    Font::load("resources/sprite_fonts/pixantiqua.png"),
    Font::load("resources/sprite_fonts/alpha_beta.png"),
    Font::load("resources/sprite_fonts/jupiter_crash.png"),
  ];
  let messages = [
    "ALAGARD FONT designed by Hewett Tsoi",
    "PIXELPLAY FONT designed by Aleksander Shevchuk",
    "MECHA FONT designed by Captain Falcon",
    "SETBACK FONT designed by Brian Kent (AEnigma)",
    "ROMULUS FONT designed by Hewett Tsoi",
    "PIXANTIQUA FONT designed by Gerhard Grossmann",
    "ALPHA_BETA FONT designed by Brian Kent (AEnigma)",
    "JUPITER_CRASH FONT designed by Brian Kent (AEnigma)",
  ];

  let spacings = [2, 4, 8, 4, 3, 4, 4, 1];

  let mut positions = [Vector2::zero(); MAX_FONTS];

  for i in 0..MAX_FONTS {
    positions[i].x = SCREEN_WIDTH as f32 / 2.0
      - Text::new(messages[i], fonts[i].base_size() * 2)
        .measure_ex(fonts[i].clone(), spacings[i] as f32)
        .x
        / 2.0;
    positions[i].y = 60.0 + fonts[i].base_size() as f32 + 45.0 * i as f32;
  }

  positions[3].y += 8.0;
  positions[4].y += 2.0;
  positions[7].y -= 8.0;

  let colors = [
    MAROON, ORANGE, DARKGREEN, DARKBLUE, DARKPURPLE, LIME, GOLD, RED,
  ];

  window.set_target_fps(60);

  while !window.should_close() {
    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("free sprite fonts included with raylib", 20).draw(220, 20, DARKGRAY);
      Line::new(Vector2::new(220.0, 50.0), Vector2::new(600.0, 50.0)).draw(DARKGRAY);

      for i in 0..MAX_FONTS {
        Text::new(messages[i], fonts[i].base_size() * 2).draw_ex(
          &fonts[i],
          positions[i],
          spacings[i] as f32,
          colors[i],
        );
      }
    });
  }
}
