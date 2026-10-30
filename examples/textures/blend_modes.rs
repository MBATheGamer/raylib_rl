use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - blend modes",
  );

  let bg_image = Image::load("resources/cyberpunk_street_background.png");
  let bg_texture = Texture::load_from_image(bg_image);

  let fg_image = Image::load("resources/cyberpunk_street_foreground.png");
  let fg_texture = Texture::load_from_image(fg_image);

  let mut blend_mode = BlendMode::Alpha;

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::Space.is_pressed() {
      if blend_mode == BlendMode::AddColors {
        blend_mode = BlendMode::Alpha;
      } else {
        blend_mode = blend_mode.next();
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      bg_texture.draw(
        SCREEN_WIDTH / 2 - bg_texture.width() / 2,
        SCREEN_HEIGHT / 2 - bg_texture.height() / 2,
        WHITE,
      );

      blend_mode.blend_mode(|| {
        fg_texture.draw(
          SCREEN_WIDTH / 2 - fg_texture.width() / 2,
          SCREEN_HEIGHT / 2 - fg_texture.height() / 2,
          WHITE,
        );
      });

      Text::new("Press SPACE to change blend modes.", 10).draw(310, 350, GRAY);

      match blend_mode {
        BlendMode::Alpha => {
          Text::new("Current: BLEND_ALPHA", 10).draw((SCREEN_WIDTH / 2) - 60, 370, GRAY)
        }
        BlendMode::Additive => {
          Text::new("Current: BLEND_ADDITIVE", 10).draw((SCREEN_WIDTH / 2) - 60, 370, GRAY)
        }
        BlendMode::Multiplied => {
          Text::new("Current: BLEND_MULTIPLIED", 10).draw((SCREEN_WIDTH / 2) - 60, 370, GRAY)
        }
        BlendMode::AddColors => {
          Text::new("Current: BLEND_ADD_COLORS", 10).draw((SCREEN_WIDTH / 2) - 60, 370, GRAY)
        }
        _ => {}
      }

      Text::new(
        "(c) Cyberpunk Street Environment by Luis Zuno (@ansimuz)",
        10,
      )
      .draw(SCREEN_WIDTH - 330, SCREEN_HEIGHT - 20, GRAY);
    });
  }
}
