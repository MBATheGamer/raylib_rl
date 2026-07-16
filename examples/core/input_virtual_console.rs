use raylib_rl::prelude::*;

#[derive(Clone, Copy)]
enum PadButton {
  None = -1,
  Up = 0,
  Left = 1,
  Right = 2,
  Down = 3,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  const MAX_BUTTON: usize = 4;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input virtual controls",
  );

  let pad_position = Vector2::new(100.0, 350.0);
  let button_radius: f32 = 30.0;

  let button_positions: Vec<Vector2> = vec![
    Vector2::new(pad_position.x, pad_position.y - button_radius * 1.5),
    Vector2::new(pad_position.x - button_radius * 1.5, pad_position.y),
    Vector2::new(pad_position.x + button_radius * 1.5, pad_position.y),
    Vector2::new(pad_position.x, pad_position.y + button_radius * 1.5),
  ];

  let arrow_tris: Vec<Vec<Vector2>> = vec![
    vec![
      Vector2::new(button_positions[0].x, button_positions[0].y - 12.0),
      Vector2::new(button_positions[0].x - 9.0, button_positions[0].y + 9.0),
      Vector2::new(button_positions[0].x + 9.0, button_positions[0].y + 9.0),
    ],
    vec![
      Vector2::new(button_positions[1].x + 9.0, button_positions[1].y - 9.0),
      Vector2::new(button_positions[1].x - 12.0, button_positions[1].y),
      Vector2::new(button_positions[1].x + 9.0, button_positions[1].y + 9.0),
    ],
    vec![
      Vector2::new(button_positions[2].x + 12.0, button_positions[2].y),
      Vector2::new(button_positions[2].x - 9.0, button_positions[2].y - 9.0),
      Vector2::new(button_positions[2].x - 9.0, button_positions[2].y + 9.0),
    ],
    vec![
      Vector2::new(button_positions[3].x - 9.0, button_positions[3].y - 9.0),
      Vector2::new(button_positions[3].x, button_positions[3].y + 12.0),
      Vector2::new(button_positions[3].x + 9.0, button_positions[3].y - 9.0),
    ],
  ];

  let button_label_colors: Vec<Color> = vec![YELLOW, BLUE, RED, GREEN];

  let mut player_position = Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0);
  let player_speed = 75.0;

  window.set_target_fps(60);

  while !window.should_close() {
    let input_position: Vector2;

    if Touch::get_point_count() > 0 {
      input_position = Touch::get_position(0);
    } else {
      input_position = Mouse::get_position();
    }

    let mut pressed_button: PadButton = PadButton::None;

    if Touch::get_point_count() > 0
      || (Touch::get_point_count() == 0 && MouseButton::Left.is_down())
    {
      for i in 0..MAX_BUTTON {
        let dist_x = (button_positions[i as usize].x - input_position.x).abs();
        let dist_y = (button_positions[i as usize].y - input_position.y).abs();

        if dist_x + dist_y < button_radius {
          pressed_button = match i {
            0 => PadButton::Up,
            1 => PadButton::Left,
            2 => PadButton::Right,
            3 => PadButton::Down,
            _ => PadButton::None,
          };
          break;
        }
      }
    }

    match pressed_button {
      PadButton::Up => player_position.y -= player_speed * window.get_frame_time(),
      PadButton::Left => player_position.x -= player_speed * window.get_frame_time(),
      PadButton::Right => player_position.x += player_speed * window.get_frame_time(),
      PadButton::Down => player_position.y += player_speed * window.get_frame_time(),
      _ => {}
    };

    window.prepare();
    window.clear_background(RAYWHITE);

    Circle::with_all(player_position, 50.0, MAROON).draw();

    for i in 0..MAX_BUTTON as usize {
      Circle::with_all(
        button_positions[i],
        button_radius,
        if i == pressed_button as usize {
          DARKGRAY
        } else {
          BLACK
        },
      )
      .draw();

      Triangle::with_all(
        arrow_tris[i][0],
        arrow_tris[i][1],
        arrow_tris[i][2],
        button_label_colors[i],
      )
      .draw();
    }

    Text::with_all(
      "move the player with D-Pad buttons",
      Vector2::new(10.0, 10.0),
      20,
      DARKGRAY,
    )
    .draw();

    window.display();
  }
}
