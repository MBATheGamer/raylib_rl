use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [text] example - font loading",
  );

  let msg = "!#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHI\nJKLMNOPQRSTUVWXYZ[]^_`abcdefghijklmn\nopqrstuvwxyz{|}~¿ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓ\nÔÕÖ×ØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõö÷\nøùúûüýþÿ";

  let font_bm = Font::load("resources/pixantiqua.fnt");

  let font_ttf = Font::load_ex("resources/pixantiqua.ttf", 32, &[], 250);

  Text::set_line_spacing(16);

  // let use_ttf = false;

  window.set_target_fps(60);

  while !window.should_close() {
    // if (IsKeyDown(KEY_SPACE))
    //   useTtf = true;
    // else
    //   useTtf = false;

    let use_ttf = KeyboardKey::Space.is_down();

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("Hold SPACE to use TTF generated font", 20).draw(20, 20, LIGHTGRAY);

      if !use_ttf {
        Text::new(msg, font_bm.base_size()).draw_ex(
          &font_bm,
          Vector2::new(20.0, 100.0),
          2.0,
          MAROON,
        );
        Text::new("Using BMFont (Angelcode) imported", 20).draw(
          20,
          window.get_screen_height() - 30,
          GRAY,
        );
      } else {
        Text::new(msg, font_ttf.base_size()).draw_ex(
          &font_ttf,
          Vector2::new(20.0, 100.0),
          2.0,
          LIME,
        );
        Text::new("Using TTF font generated", 20).draw(20, window.get_screen_height() - 30, GRAY);
      }
    });
  }

  // UnloadFont(font_bm);
  // UnloadFont(font_ttf);

  // CloseWindow();

  // return 0;
}
