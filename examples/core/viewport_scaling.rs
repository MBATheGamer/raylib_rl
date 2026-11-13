use raylib_rl::prelude::*;

const RESOLUTION_COUNT: usize = 4;
const VIEWPORT_TYPE_COUNT: usize = 6;

#[derive(Clone, Copy)]
enum ViewportType {
  KeepAspectInteger = 0,
  KeepHeightInteger,
  KeepWidthInteger,
  KeepAspect,
  KeepHeight,
  KeepWidth,
}

fn get(value: i32) -> ViewportType {
  match value {
    1 => ViewportType::KeepHeightInteger,
    2 => ViewportType::KeepWidthInteger,
    3 => ViewportType::KeepAspect,
    4 => ViewportType::KeepHeight,
    5 => ViewportType::KeepWidth,
    _ => ViewportType::KeepAspectInteger,
  }
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let resolution_list: Vec<Vector2> = vec![
    Vector2::new(64.0, 64.0),
    Vector2::new(256.0, 240.0),
    Vector2::new(320.0, 180.0),
    Vector2::new(3840.0, 2160.0),
  ];

  let mut resolution_index = 0;
  let mut game_width = 64;
  let mut game_height = 64;

  let viewport_type_names: Vec<&str> = vec![
    "KEEP_ASPECT_INTEGER",
    "KEEP_HEIGHT_INTEGER",
    "KEEP_WIDTH_INTEGER",
    "KEEP_ASPECT",
    "KEEP_HEIGHT",
    "KEEP_WIDTH",
  ];
  let mut viewport_type = ViewportType::KeepAspectInteger;

  Window::set_config_flags(&[ConfigFlags::WindowResizable]);

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - viewport scaling",
  );

  let mut target = RenderTexture::default();
  let mut source_rect = Rectangle::default();
  let mut dest_rect = Rectangle::default();

  resize_render_size(
    viewport_type,
    window.get_screen_width(),
    window.get_screen_height(),
    game_width,
    game_height,
    &mut source_rect,
    &mut dest_rect,
    &mut target,
  );

  window.set_target_fps(60);

  let decrease_resolution_button = Rectangle::new(200.0, 30.0, 10.0, 10.0);
  let increase_resolution_button = Rectangle::new(215.0, 30.0, 10.0, 10.0);
  let decrease_type_button = Rectangle::new(200.0, 45.0, 10.0, 10.0);
  let increase_type_button = Rectangle::new(215.0, 45.0, 10.0, 10.0);

  while !window.should_close() {
    if window.is_resized() {
      resize_render_size(
        viewport_type,
        window.get_screen_width(),
        window.get_screen_height(),
        game_width,
        game_height,
        &mut source_rect,
        &mut dest_rect,
        &mut target,
      );
    }
    let mouse_position = Mouse::get_position();
    let mouse_pressed = MouseButton::Left.is_pressed();

    if decrease_resolution_button.contains(mouse_position) && mouse_pressed {
      resolution_index = (resolution_index + RESOLUTION_COUNT - 1) % RESOLUTION_COUNT;
      game_width = resolution_list[resolution_index].x as i32;
      game_height = resolution_list[resolution_index].y as i32;
      resize_render_size(
        viewport_type,
        window.get_screen_width(),
        window.get_screen_height(),
        game_width,
        game_height,
        &mut source_rect,
        &mut dest_rect,
        &mut target,
      );
    }
    if increase_resolution_button.contains(mouse_position) && mouse_pressed {
      resolution_index = (resolution_index + 1) % RESOLUTION_COUNT;
      game_width = resolution_list[resolution_index].x as i32;
      game_height = resolution_list[resolution_index].y as i32;
      resize_render_size(
        viewport_type,
        window.get_screen_width(),
        window.get_screen_height(),
        game_width,
        game_height,
        &mut source_rect,
        &mut dest_rect,
        &mut target,
      );
    }
    if decrease_type_button.contains(mouse_position) && mouse_pressed {
      viewport_type =
        get((viewport_type as i32 + VIEWPORT_TYPE_COUNT as i32 - 1) % VIEWPORT_TYPE_COUNT as i32);
      resize_render_size(
        viewport_type,
        window.get_screen_width(),
        window.get_screen_height(),
        game_width,
        game_height,
        &mut source_rect,
        &mut dest_rect,
        &mut target,
      );
    }
    if increase_type_button.contains(mouse_position) && mouse_pressed {
      viewport_type = get((viewport_type as i32 + 1) % VIEWPORT_TYPE_COUNT as i32);
      resize_render_size(
        viewport_type,
        window.get_screen_width(),
        window.get_screen_height(),
        game_width,
        game_height,
        &mut source_rect,
        &mut dest_rect,
        &mut target,
      );
    }

    let texture_mouse_position =
      screen_2_render_texture_position(mouse_position, &source_rect, &dest_rect);

    target.texture_mode(|| {
      window.clear_background(WHITE);
      Circle::new(texture_mouse_position, 20.0).draw(LIME);
    });

    window.draw(|| {
      window.clear_background(BLACK);

      const ORIGIN_POSITION: Vector2 = Vector2::new(0.0, 0.0);
      const ROTATION: f32 = 0.0;

      target
        .texture()
        .draw_pro(source_rect, dest_rect, ORIGIN_POSITION, ROTATION, WHITE);

      let info_rect = Rectangle::new(5.0, 5.0, 330.0, 105.0);
      info_rect.draw(LIGHTGRAY.fade(0.7));
      info_rect.draw_border(BLUE);

      Text::new(
        &format!(
          "Window Resolution: {} x {}",
          window.get_screen_width(),
          window.get_screen_height(),
        ),
        10,
      )
      .draw(15, 15, BLACK);
      Text::new(
        &format!("Game Resolution: {} x {}", game_width, game_height),
        10,
      )
      .draw(15, 30, BLACK);

      Text::new(
        &format!("Type: {}", viewport_type_names[viewport_type as usize]),
        10,
      )
      .draw(15, 45, BLACK);
      let scale_ratio = Vector2::new(
        dest_rect.width / source_rect.width,
        dest_rect.height / -source_rect.height,
      );
      if scale_ratio.x < 0.001 || scale_ratio.y < 0.001 {
        Text::new(&format!("Scale ratio: INVALID"), 10).draw(15, 60, BLACK);
      } else {
        Text::new(
          &format!("Scale ratio: {:.2} x {:.2}", scale_ratio.x, scale_ratio.y),
          10,
        )
        .draw(15, 60, BLACK);
      }
      Text::new(
        &format!(
          "Source size: {:.2} x {:.2}",
          source_rect.width, -source_rect.height
        ),
        10,
      )
      .draw(15, 75, BLACK);
      Text::new(
        &format!(
          "Destination size: {:.2} x {:.2}",
          dest_rect.width, dest_rect.height
        ),
        10,
      )
      .draw(15, 90, BLACK);

      decrease_type_button.draw(SKYBLUE);
      increase_type_button.draw(SKYBLUE);
      decrease_resolution_button.draw(SKYBLUE);
      increase_resolution_button.draw(SKYBLUE);
      Text::new("<", 10).draw(
        decrease_type_button.x as i32 + 3,
        decrease_type_button.y as i32 + 1,
        BLACK,
      );
      Text::new(">", 10).draw(
        increase_type_button.x as i32 + 3,
        increase_type_button.y as i32 + 1,
        BLACK,
      );
      Text::new("<", 10).draw(
        decrease_resolution_button.x as i32 + 3,
        decrease_resolution_button.y as i32 + 1,
        BLACK,
      );
      Text::new(">", 10).draw(
        increase_resolution_button.x as i32 + 3,
        increase_resolution_button.y as i32 + 1,
        BLACK,
      );
    });
  }
}

fn keep_aspect_centered_integer(
  screen_width: i32,
  screen_height: i32,
  game_width: i32,
  game_height: i32,
  source_rect: &mut Rectangle,
  dest_rect: &mut Rectangle,
) {
  source_rect.x = 0.;
  source_rect.y = game_height as f32;
  source_rect.width = game_width as f32;
  source_rect.height = -game_height as f32;

  let ratio_x = screen_width / game_width;
  let ratio_y = screen_height / game_height;
  let resize_ratio = (if ratio_x < ratio_y { ratio_x } else { ratio_y }) as f32;

  dest_rect.x = ((screen_width as f32 - game_width as f32 * resize_ratio) * 0.5) as i32 as f32;
  dest_rect.y = ((screen_height as f32 - game_height as f32 * resize_ratio) * 0.5) as i32 as f32;
  dest_rect.width = (game_width as f32 * resize_ratio) as i32 as f32;
  dest_rect.height = (game_height as f32 * resize_ratio) as i32 as f32;
}

fn keep_height_centered_integer(
  screen_width: i32,
  screen_height: i32,
  _: i32,
  game_height: i32,
  source_rect: &mut Rectangle,
  dest_rect: &mut Rectangle,
) {
  let resize_ratio = (screen_height / game_height) as f32;
  source_rect.x = 0.0;
  source_rect.y = 0.0;
  source_rect.width = (screen_width as f32 / resize_ratio) as i32 as f32;
  source_rect.height = -game_height as f32;

  dest_rect.x = ((screen_width as f32 - source_rect.width * resize_ratio) * 0.5) as i32 as f32;
  dest_rect.y = ((screen_height as f32 - game_height as f32 * resize_ratio) * 0.5) as i32 as f32;
  dest_rect.width = (source_rect.width * resize_ratio) as i32 as f32;
  dest_rect.height = (game_height as f32 * resize_ratio) as i32 as f32;
}

fn keep_width_centered_integer(
  screen_width: i32,
  screen_height: i32,
  game_width: i32,
  _: i32,
  source_rect: &mut Rectangle,
  dest_rect: &mut Rectangle,
) {
  let resize_ratio = (screen_width / game_width) as f32;
  source_rect.x = 0.0;
  source_rect.y = 0.0;
  source_rect.width = game_width as f32;
  source_rect.height = (screen_height as f32 / resize_ratio) as i32 as f32;

  dest_rect.x = ((screen_width as f32 - game_width as f32 * resize_ratio) * 0.5) as i32 as f32;
  dest_rect.y = ((screen_height as f32 - source_rect.height * resize_ratio) * 0.5) as i32 as f32;
  dest_rect.width = (game_width as f32 * resize_ratio) as i32 as f32;
  dest_rect.height = (source_rect.height * resize_ratio) as i32 as f32;

  source_rect.height *= -1.0;
}

fn keep_aspect_centered(
  screen_width: i32,
  screen_height: i32,
  game_width: i32,
  game_height: i32,
  source_rect: &mut Rectangle,
  dest_rect: &mut Rectangle,
) {
  source_rect.x = 0.0;
  source_rect.y = game_height as f32;
  source_rect.width = game_width as f32;
  source_rect.height = -game_height as f32;

  let ratio_x = screen_width as f32 / game_width as f32;
  let ratio_y = screen_height as f32 / game_height as f32;
  let resize_ratio = (if ratio_x < ratio_y { ratio_x } else { ratio_y }) as f32;

  dest_rect.x = ((screen_width as f32 - game_width as f32 * resize_ratio) * 0.5) as i32 as f32;
  dest_rect.y = ((screen_height as f32 - game_height as f32 * resize_ratio) * 0.5) as i32 as f32;
  dest_rect.width = (game_width as f32 * resize_ratio) as i32 as f32;
  dest_rect.height = (game_height as f32 * resize_ratio) as i32 as f32;
}

fn keep_height_centered(
  screen_width: i32,
  screen_height: i32,
  _: i32,
  game_height: i32,
  source_rect: &mut Rectangle,
  dest_rect: &mut Rectangle,
) {
  let resize_ratio = screen_height as f32 / game_height as f32;
  source_rect.x = 0.0;
  source_rect.y = 0.0;
  source_rect.width = (screen_width as f32 / resize_ratio as f32) as i32 as f32;
  source_rect.height = -game_height as f32;

  dest_rect.x = ((screen_width as f32 - source_rect.width * resize_ratio) * 0.5) as i32 as f32;
  dest_rect.y = ((screen_height as f32 - game_height as f32 * resize_ratio) * 0.5) as i32 as f32;
  dest_rect.width = (source_rect.width * resize_ratio) as i32 as f32;
  dest_rect.height = (game_height as f32 * resize_ratio) as i32 as f32;
}

fn keep_width_centered(
  screen_width: i32,
  screen_height: i32,
  game_width: i32,
  _: i32,
  source_rect: &mut Rectangle,
  dest_rect: &mut Rectangle,
) {
  let resize_ratio = screen_width as f32 / game_width as f32;
  source_rect.x = 0.0;
  source_rect.y = 0.0;
  source_rect.width = game_width as f32;
  source_rect.height = (screen_height as f32 / resize_ratio as f32) as i32 as f32;

  dest_rect.x = ((screen_width as f32 - game_width as f32 * resize_ratio) * 0.5) as f32;
  dest_rect.y = ((screen_height as f32 - source_rect.height * resize_ratio) * 0.5) as f32;
  dest_rect.width = (game_width as f32 * resize_ratio) as f32;
  dest_rect.height = (source_rect.height * resize_ratio) as f32;

  source_rect.height *= -1.0;
}

fn resize_render_size(
  viewport_type: ViewportType,
  screen_width: i32,
  screen_height: i32,
  game_width: i32,
  game_height: i32,
  source_rect: &mut Rectangle,
  dest_rect: &mut Rectangle,
  target: &mut RenderTexture,
) {
  match viewport_type {
    ViewportType::KeepAspectInteger => {
      keep_aspect_centered_integer(
        screen_width,
        screen_height,
        game_width,
        game_height,
        source_rect,
        dest_rect,
      );
    }
    ViewportType::KeepHeightInteger => {
      keep_height_centered_integer(
        screen_width,
        screen_height,
        game_width,
        game_height,
        source_rect,
        dest_rect,
      );
    }
    ViewportType::KeepWidthInteger => {
      keep_width_centered_integer(
        screen_width,
        screen_height,
        game_width,
        game_height,
        source_rect,
        dest_rect,
      );
    }
    ViewportType::KeepAspect => {
      keep_aspect_centered(
        screen_width,
        screen_height,
        game_width,
        game_height,
        source_rect,
        dest_rect,
      );
    }
    ViewportType::KeepHeight => {
      keep_height_centered(
        screen_width,
        screen_height,
        game_width,
        game_height,
        source_rect,
        dest_rect,
      );
    }
    ViewportType::KeepWidth => {
      keep_width_centered(
        screen_width,
        screen_height,
        game_width,
        game_height,
        source_rect,
        dest_rect,
      );
    }
  }
  // drop(target);
  *target = RenderTexture::load(source_rect.width as i32, -source_rect.height as i32);
}

fn screen_2_render_texture_position(
  point: Vector2,
  texture_rect: &Rectangle,
  scaled_rect: &Rectangle,
) -> Vector2 {
  let relative_position = Vector2::new(point.x - scaled_rect.x, point.y - scaled_rect.y);
  let ratio = Vector2::new(
    texture_rect.width / scaled_rect.width,
    -texture_rect.height / scaled_rect.height,
  );

  return Vector2::new(relative_position.x * ratio.x, relative_position.y * ratio.x);
}
