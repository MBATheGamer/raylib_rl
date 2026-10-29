use raylib_rl::prelude::*;

const MAX_TEXTURE_COLLECTION: usize = 20;

struct TextureCollection {
  texture: Texture,
  position: Vector2,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - clipboard image",
  );

  let mut collection: Vec<TextureCollection> = vec![];

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::R.is_pressed() {
      collection.clear();
    }

    if KeyboardKey::LeftControl.is_down()
      && KeyboardKey::V.is_pressed()
      && collection.len() < MAX_TEXTURE_COLLECTION
    {
      let image = window.get_clipboard();

      if image.is_valid() {
        collection.push(TextureCollection {
          texture: Texture::load_from_image(image),
          position: Mouse::get_position(),
        });
      } else {
        println!("[INFO] IMAGE: Could not retrieve image from clipboard");
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      for texture in &collection {
        if texture.texture.is_valid() {
          texture.texture.draw_pro(
            Rectangle::new(
              0.0,
              0.0,
              texture.texture.width() as f32,
              texture.texture.height() as f32,
            ),
            Rectangle::new(
              texture.position.x,
              texture.position.y,
              texture.texture.width() as f32,
              texture.texture.height() as f32,
            ),
            Vector2::new(
              texture.texture.width() as f32 * 0.5,
              texture.texture.height() as f32 * 0.5,
            ),
            0.0,
            WHITE,
          );
        }
      }

      Rectangle::new(0.0, 0.0, SCREEN_WIDTH as f32, 40.0).draw(BLACK);
      Text::new("Clipboard Image - Ctrl+V to Paste and R to Reset ", 20).draw(120, 10, LIGHTGRAY);
    });
  }
}
