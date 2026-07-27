use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - window letterbox",
  );

  window.set_config_flags(&[ConfigFlags::WindowResizable, ConfigFlags::VsyncHint]);
  window.set_min_size(320, 240);

  let game_screen_width = 640;
  let game_screen_height = 480;

  let target = RenderTexture::load(game_screen_width, game_screen_height);
  target.texture.set_filter(TextureFilter::Bilinear);

  let mut colors: Vec<Color> = vec![];

  for _ in 0..10 {
    colors.push(Color::new(
      Utils::get_random_value(100, 250) as u8,
      Utils::get_random_value(50, 150) as u8,
      Utils::get_random_value(10, 100) as u8,
      255,
    ));
  }

  window.set_target_fps(60);

  while !window.should_close() {
    let scale = (window.get_screen_width() as f32 / game_screen_width as f32)
      .min(window.get_screen_height() as f32 / game_screen_height as f32);

    if KeyboardKey::Space.is_pressed() {
      for i in 0..10 {
        colors[i] = Color::new(
          Utils::get_random_value(100, 250) as u8,
          Utils::get_random_value(50, 150) as u8,
          Utils::get_random_value(10, 100) as u8,
          255,
        );
      }
    }

    let mouse = Mouse::get_position();
    let mut virtual_mouse = Vector2::new(
      (mouse.x - (window.get_screen_width() as f32 - game_screen_width as f32 * scale) * 0.5)
        / scale as f32,
      (mouse.y - (window.get_screen_height() as f32 - game_screen_height as f32 * scale) * 0.5)
        / scale as f32,
    );
    virtual_mouse = virtual_mouse.clamp(
      Vector2::zero(),
      Vector2::new(game_screen_width as f32, game_screen_height as f32),
    );

    target.texture_mode(|| {
      window.clear_background(RAYWHITE);

      for i in 0..10 {
        Rectangle::new(
          0.0,
          ((game_screen_height / 10) * i) as f32,
          game_screen_width as f32,
          (game_screen_height / 10) as f32,
        )
        .draw(colors[i as usize]);
      }

      Text::new(
        "If executed inside a window,\nyou can resize the window,\nand see the screen scaling!",
        20,
      )
      .draw(10, 25, WHITE);
      Text::new(
        &format!("Default Mouse: [{} , {}]", mouse.x as i32, mouse.y as i32),
        20,
      )
      .draw(350, 25, GREEN);
      Text::new(
        &format!(
          "Virtual Mouse: [{} , {}]",
          virtual_mouse.x as i32, virtual_mouse.y as i32
        ),
        20,
      )
      .draw(350, 55, YELLOW);
    });

    window.draw(|| {
      window.clear_background(BLACK);

      target.texture.draw_pro(
        Rectangle::new(
          0.0,
          0.0,
          target.texture.width as f32,
          -target.texture.height as f32,
        ),
        Rectangle::new(
          (window.get_screen_width() as f32 - game_screen_width as f32 * scale) as f32 * 0.5,
          (window.get_screen_height() as f32 - game_screen_height as f32 * scale) as f32 * 0.5,
          (game_screen_width as f32 * scale) as f32,
          (game_screen_height as f32 * scale) as f32,
        ),
        Vector2::new(0.0, 0.0),
        0.0,
        WHITE,
      );
    });
  }
}
