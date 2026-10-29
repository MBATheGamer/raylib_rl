use raylib_rl::prelude::*;

const OPT_WIDTH: usize = 220;
const MARGIN_SIZE: usize = 8;
const COLOR_SIZE: usize = 16;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  Window::set_config_flags(&[ConfigFlags::WindowResizable]);
  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - tiled drawing",
  );

  let tex_pattern = Texture::load("resources/patterns.png");
  tex_pattern.set_filter(TextureFilter::Bilinear);

  let rec_pattern = [
    Rectangle::new(3.0, 3.0, 66.0, 66.0),
    Rectangle::new(75.0, 3.0, 100.0, 100.0),
    Rectangle::new(3.0, 75.0, 66.0, 66.0),
    Rectangle::new(7.0, 156.0, 50.0, 50.0),
    Rectangle::new(85.0, 106.0, 90.0, 45.0),
    Rectangle::new(75.0, 154.0, 100.0, 60.0),
  ];

  let colors = [
    BLACK, MAROON, ORANGE, BLUE, PURPLE, BEIGE, LIME, RED, DARKGRAY, SKYBLUE,
  ];
  let mut color_rec = vec![];

  let mut x = 0;
  let mut y = 0;
  for i in 0..colors.len() {
    color_rec.push(Rectangle::new(
      (2 + MARGIN_SIZE + x) as f32,
      (22 + 256 + MARGIN_SIZE + y) as f32,
      (COLOR_SIZE * 2) as f32,
      COLOR_SIZE as f32,
    ));

    if i == (colors.len() / 2 - 1) {
      x = 0;
      y += COLOR_SIZE + MARGIN_SIZE;
    } else {
      x += COLOR_SIZE * 2 + MARGIN_SIZE;
    }
  }

  let mut active_pattern = 0;
  let mut active_col = 0;
  let mut scale = 1.0;
  let mut rotation = 0.0;

  window.set_target_fps(60);

  while !window.should_close() {
    if MouseButton::Left.is_pressed() {
      let mouse = Mouse::get_position();

      for i in 0..rec_pattern.len() {
        if Rectangle::new(
          (2 + MARGIN_SIZE) as f32 + rec_pattern[i].x,
          (40 + MARGIN_SIZE) as f32 + rec_pattern[i].y,
          rec_pattern[i].width,
          rec_pattern[i].height,
        )
        .contains(mouse)
        {
          active_pattern = i;
          break;
        }
      }

      for i in 0..colors.len() {
        if color_rec[i].contains(mouse) {
          active_col = i;
          break;
        }
      }
    }

    if KeyboardKey::Up.is_pressed() {
      scale += 0.25;
    }
    if KeyboardKey::Down.is_pressed() {
      scale -= 0.25;
    }
    if scale > 10.0 {
      scale = 10.0;
    } else if scale <= 0.0 {
      scale = 0.25;
    }

    if KeyboardKey::Left.is_pressed() {
      rotation -= 25.0;
    }
    if KeyboardKey::Right.is_pressed() {
      rotation += 25.0;
    }

    if KeyboardKey::Space.is_pressed() {
      rotation = 0.0;
      scale = 1.0;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      draw_texture_tiled(
        &tex_pattern,
        rec_pattern[active_pattern],
        Rectangle::new(
          (OPT_WIDTH + MARGIN_SIZE) as f32,
          MARGIN_SIZE as f32,
          (window.get_screen_width() - OPT_WIDTH as i32 - 2 * MARGIN_SIZE as i32) as f32,
          (window.get_screen_height() - 2 * MARGIN_SIZE as i32) as f32,
        ),
        Vector2::new(0.0, 0.0),
        rotation,
        scale,
        colors[active_col],
      );

      Rectangle::new(
        MARGIN_SIZE as f32,
        MARGIN_SIZE as f32,
        (OPT_WIDTH - MARGIN_SIZE) as f32,
        window.get_screen_height() as f32 - 2.0 * MARGIN_SIZE as f32,
      )
      .draw(LIGHTGRAY.fade(0.5));

      Text::new("Select Pattern", 10).draw(2 + MARGIN_SIZE as i32, 30 + MARGIN_SIZE as i32, BLACK);
      tex_pattern.draw(2 + MARGIN_SIZE as i32, 40 + MARGIN_SIZE as i32, BLACK);
      Rectangle::new(
        2.0 + MARGIN_SIZE as f32 + rec_pattern[active_pattern].x,
        40.0 + MARGIN_SIZE as f32 + rec_pattern[active_pattern].y,
        rec_pattern[active_pattern].width,
        rec_pattern[active_pattern].height,
      )
      .draw(DARKBLUE.fade(0.3));

      Text::new("Select Color", 10).draw(
        2 + MARGIN_SIZE as i32,
        10 + 256 + MARGIN_SIZE as i32,
        BLACK,
      );
      for i in 0..colors.len() {
        color_rec[i].draw(colors[i]);
        if active_col == i {
          color_rec[i].draw_border_ex(3.0, WHITE.fade(0.5));
        }
      }

      Text::new("Scale (UP/DOWN to change)", 10).draw(
        2 + MARGIN_SIZE as i32,
        80 + 256 + MARGIN_SIZE as i32,
        BLACK,
      );
      Text::new(&format!("{:.2}x", scale), 20).draw(
        2 + MARGIN_SIZE as i32,
        92 + 256 + MARGIN_SIZE as i32,
        BLACK,
      );

      Text::new("Rotation (LEFT/RIGHT to change)", 10).draw(
        2 + MARGIN_SIZE as i32,
        122 + 256 + MARGIN_SIZE as i32,
        BLACK,
      );
      Text::new(&format!("{:.0} degrees", rotation), 20).draw(
        2 + MARGIN_SIZE as i32,
        134 + 256 + MARGIN_SIZE as i32,
        BLACK,
      );

      Text::new("Press [SPACE] to reset", 10).draw(
        2 + MARGIN_SIZE as i32,
        164 + 256 + MARGIN_SIZE as i32,
        DARKBLUE,
      );

      Text::new(&format!("{} FPS", window.get_fps()), 20).draw(
        2 + MARGIN_SIZE as i32,
        2 + MARGIN_SIZE as i32,
        BLACK,
      );
    });
  }
}

fn draw_texture_tiled(
  texture: &Texture,
  source: Rectangle,
  dest: Rectangle,
  origin: Vector2,
  rotation: f32,
  scale: f32,
  tint: Color,
) {
  if texture.id() <= 0 || scale <= 0.0 {
    return;
  }
  if source.width == 0.0 || source.height == 0.0 {
    return;
  }

  let tile_width = (source.width * scale).trunc();
  let tile_height = (source.height * scale).trunc();
  if dest.width < tile_width && dest.height < tile_height {
    texture.draw_pro(
      Rectangle::new(
        source.x,
        source.y,
        (dest.width as f32 / tile_width) * source.width,
        (dest.height as f32 / tile_height) * source.height,
      ),
      Rectangle::new(dest.x, dest.y, dest.width, dest.height),
      origin,
      rotation,
      tint,
    );
  } else if dest.width <= tile_width {
    let mut dy = 0.0;
    while dy + tile_height < dest.height {
      texture.draw_pro(
        Rectangle::new(
          source.x,
          source.y,
          (dest.width as f32 / tile_width) * source.width,
          source.height,
        ),
        Rectangle::new(dest.x, dest.y + dy, dest.width, tile_height as f32),
        origin,
        rotation,
        tint,
      );
      dy += tile_height;
    }

    if dy < dest.height {
      texture.draw_pro(
        Rectangle::new(
          source.x,
          source.y,
          (dest.width as f32 / tile_width) * source.width,
          ((dest.height - dy) as f32 / tile_height) * source.height,
        ),
        Rectangle::new(dest.x, dest.y + dy, dest.width, dest.height - dy),
        origin,
        rotation,
        tint,
      );
    }
  } else if dest.height <= tile_height {
    let mut dx = 0.0;
    while dx + tile_width < dest.width {
      texture.draw_pro(
        Rectangle::new(
          source.x,
          source.y,
          source.width,
          (dest.height as f32 / tile_height) * source.height,
        ),
        Rectangle::new(dest.x + dx, dest.y, tile_width as f32, dest.height),
        origin,
        rotation,
        tint,
      );
      dx += tile_width;
    }

    if dx < dest.width {
      texture.draw_pro(
        Rectangle::new(
          source.x,
          source.y,
          ((dest.width - dx) as f32 / tile_width) * source.width,
          (dest.height as f32 / tile_height) * source.height,
        ),
        Rectangle::new(dest.x + dx, dest.y, dest.width - dx, dest.height),
        origin,
        rotation,
        tint,
      );
    }
  } else {
    let mut dx = 0.0;
    while dx + tile_width < dest.width {
      let mut dy = 0.0;
      while dy + tile_height < dest.height {
        texture.draw_pro(
          source,
          Rectangle::new(
            dest.x + dx,
            dest.y + dy,
            tile_width as f32,
            tile_height as f32,
          ),
          origin,
          rotation,
          tint,
        );
        dy += tile_height;
      }

      if dy < dest.height {
        texture.draw_pro(
          Rectangle::new(
            source.x,
            source.y,
            source.width,
            ((dest.height - dy) as f32 / tile_height) * source.height,
          ),
          Rectangle::new(
            dest.x + dx,
            dest.y + dy,
            tile_width as f32,
            dest.height - dy,
          ),
          origin,
          rotation,
          tint,
        );
      }
      dx += tile_width;
    }

    if dx < dest.width {
      let mut dy = 0.0;
      while dy + tile_height < dest.height {
        texture.draw_pro(
          Rectangle::new(
            source.x,
            source.y,
            ((dest.width - dx) as f32 / tile_width) * source.width,
            source.height,
          ),
          Rectangle::new(
            dest.x + dx,
            dest.y + dy,
            dest.width - dx,
            tile_height as f32,
          ),
          origin,
          rotation,
          tint,
        );
        dy += tile_height;
      }

      if dy < dest.height {
        texture.draw_pro(
          Rectangle::new(
            source.x,
            source.y,
            ((dest.width - dx) as f32 / tile_width) * source.width,
            ((dest.height - dy) as f32 / tile_height) * source.height,
          ),
          Rectangle::new(dest.x + dx, dest.y + dy, dest.width - dx, dest.height - dy),
          origin,
          rotation,
          tint,
        );
      }
    }
  }
}
