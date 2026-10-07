use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - npatch drawing",
  );

  let n_patch_texture = Texture::load("resources/ninepatch_button.png");

  let origin = Vector2::zero();

  let mut dst_rec1 = Rectangle::new(480.0, 160.0, 32.0, 32.0);
  let mut dst_rec2 = Rectangle::new(160.0, 160.0, 32.0, 32.0);
  let mut dst_rec_h = Rectangle::new(160.0, 93.0, 32.0, 32.0);
  let mut dst_rec_v = Rectangle::new(92.0, 160.0, 32.0, 32.0);

  let nine_patch_info1 = NPatchInfo::new(
    Rectangle::new(0.0, 0.0, 64.0, 64.0),
    12,
    40,
    12,
    12,
    NPatchLayout::NinePatch,
  );
  let nine_patch_info2 = NPatchInfo::new(
    Rectangle::new(0.0, 128.0, 64.0, 64.0),
    16,
    16,
    16,
    16,
    NPatchLayout::NinePatch,
  );

  let h3_patch_info = NPatchInfo::new(
    Rectangle::new(0.0, 64.0, 64.0, 64.0),
    8,
    8,
    8,
    8,
    NPatchLayout::ThreePatchHorizontal,
  );

  let v3_patch_info = NPatchInfo::new(
    Rectangle::new(0.0, 192.0, 64.0, 64.0),
    6,
    6,
    6,
    6,
    NPatchLayout::ThreePatchVertical,
  );

  window.set_target_fps(60);

  while !window.should_close() {
    let mouse_position = Mouse::get_position();

    dst_rec1.width = mouse_position.x - dst_rec1.x;
    dst_rec1.height = mouse_position.y - dst_rec1.y;
    dst_rec2.width = mouse_position.x - dst_rec2.x;
    dst_rec2.height = mouse_position.y - dst_rec2.y;
    dst_rec_h.width = mouse_position.x - dst_rec_h.x;
    dst_rec_v.height = mouse_position.y - dst_rec_v.y;

    if dst_rec1.width < 1.0 {
      dst_rec1.width = 1.0;
    }
    if dst_rec1.width > 300.0 {
      dst_rec1.width = 300.0;
    }
    if dst_rec1.height < 1.0 {
      dst_rec1.height = 1.0;
    }
    if dst_rec2.width < 1.0 {
      dst_rec2.width = 1.0;
    }
    if dst_rec2.width > 300.0 {
      dst_rec2.width = 300.0;
    }
    if dst_rec2.height < 1.0 {
      dst_rec2.height = 1.0;
    }
    if dst_rec_h.width < 1.0 {
      dst_rec_h.width = 1.0;
    }
    if dst_rec_v.height < 1.0 {
      dst_rec_v.height = 1.0;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      n_patch_texture.draw_n_patch(nine_patch_info2, dst_rec2, origin, 0.0, WHITE);
      n_patch_texture.draw_n_patch(nine_patch_info1, dst_rec1, origin, 0.0, WHITE);
      n_patch_texture.draw_n_patch(h3_patch_info, dst_rec_h, origin, 0.0, WHITE);
      n_patch_texture.draw_n_patch(v3_patch_info, dst_rec_v, origin, 0.0, WHITE);

      Rectangle::new(5.0, 88.0, 74.0, 266.0).draw_border(BLUE);
      n_patch_texture.draw(10, 93, WHITE);
      Text::new("TEXTURE", 10).draw(15, 360, DARKGRAY);

      Text::new("Move the mouse to stretch or shrink the n-patches", 20).draw(10, 20, DARKGRAY);
    });
  }
}
