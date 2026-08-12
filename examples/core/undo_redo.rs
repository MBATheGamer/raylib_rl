use raylib_rl::prelude::*;

#[derive(Clone, Copy, PartialEq)]
struct Point {
  x: i32,
  y: i32,
}

#[derive(Clone, Copy, PartialEq)]
struct PlayerState {
  cell: Point,
  color: Color,
}

const MAX_UNDO_STATES: i32 = 26;

const GRID_CELL_SIZE: i32 = 24;
const MAX_GRID_CELLS_X: i32 = 30;
const MAX_GRID_CELLS_Y: i32 = 13;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - undo redo",
  );

  let mut current_undo_index = 0;
  let mut first_undo_index = 0;
  let mut last_undo_index = 0;
  let mut undo_frame_counter = 0;
  let undo_info_pos = Vector2 { x: 110.0, y: 400.0 };

  let mut player = PlayerState {
    cell: Point { x: 10, y: 10 },
    color: RED,
  };

  let mut states: Vec<PlayerState> = vec![];

  for _ in 0..MAX_UNDO_STATES {
    states.push(player);
  }

  let grid_position = Vector2 { x: 40.0, y: 60.0 };

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::Right.is_pressed() {
      player.cell.x += 1;
    } else if KeyboardKey::Left.is_pressed() {
      player.cell.x -= 1;
    } else if KeyboardKey::Up.is_pressed() {
      player.cell.y -= 1;
    } else if KeyboardKey::Down.is_pressed() {
      player.cell.y += 1;
    }

    if player.cell.x < 0 {
      player.cell.x = 0;
    } else if player.cell.x >= MAX_GRID_CELLS_X {
      player.cell.x = MAX_GRID_CELLS_X - 1;
    }
    if player.cell.y < 0 {
      player.cell.y = 0;
    } else if player.cell.y >= MAX_GRID_CELLS_Y {
      player.cell.y = MAX_GRID_CELLS_Y - 1;
    }

    if KeyboardKey::Space.is_pressed() {
      player.color = Color::new(
        Random::get_value(20, 255) as u8,
        Random::get_value(20, 220) as u8,
        Random::get_value(20, 240) as u8,
        255,
      );
    }

    undo_frame_counter += 1;

    if undo_frame_counter >= 2 {
      if !states.contains(&player) {
        current_undo_index += 1;
        if current_undo_index >= MAX_UNDO_STATES {
          current_undo_index = 0;
        }
        if current_undo_index == first_undo_index {
          first_undo_index += 1;
        }
        if first_undo_index >= MAX_UNDO_STATES {
          first_undo_index = 0;
        }

        states[current_undo_index as usize] = player;
        last_undo_index = current_undo_index;
      }

      undo_frame_counter = 0;
    }

    if KeyboardKey::LeftControl.is_down() && KeyboardKey::Z.is_pressed() {
      if current_undo_index != first_undo_index {
        current_undo_index -= 1;
        if current_undo_index < 0 {
          current_undo_index = MAX_UNDO_STATES - 1;
        }

        if states[current_undo_index as usize] != player {
          player = states[current_undo_index as usize];
        }
      }
    }

    if KeyboardKey::LeftControl.is_down() && KeyboardKey::Y.is_pressed() {
      if current_undo_index != last_undo_index {
        let mut next_undo_index = current_undo_index + 1;
        if next_undo_index >= MAX_UNDO_STATES {
          next_undo_index = 0;
        }

        if next_undo_index != first_undo_index {
          current_undo_index = next_undo_index;

          if states[current_undo_index as usize] != player {
            player = states[current_undo_index as usize];
          }
        }
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("[ARROWS] MOVE PLAYER - [SPACE] CHANGE PLAYER COLOR", 20).draw(40, 20, DARKGRAY);

      if last_undo_index > first_undo_index {
        for i in first_undo_index..current_undo_index {
          Rectangle::new(
            grid_position.x + (states[i as usize].cell.x * GRID_CELL_SIZE) as f32,
            grid_position.y + (states[i as usize].cell.y * GRID_CELL_SIZE) as f32,
            GRID_CELL_SIZE as f32,
            GRID_CELL_SIZE as f32,
          )
          .draw(LIGHTGRAY);
        }
      } else if first_undo_index > last_undo_index {
        if current_undo_index < MAX_UNDO_STATES && current_undo_index > last_undo_index {
          for i in first_undo_index..current_undo_index {
            Rectangle::new(
              grid_position.x + (states[i as usize].cell.x * GRID_CELL_SIZE) as f32,
              grid_position.y + (states[i as usize].cell.y * GRID_CELL_SIZE) as f32,
              GRID_CELL_SIZE as f32,
              GRID_CELL_SIZE as f32,
            )
            .draw(LIGHTGRAY);
          }
        } else {
          for i in first_undo_index..MAX_UNDO_STATES {
            Rectangle::new(
              grid_position.x + (states[i as usize].cell.x * GRID_CELL_SIZE) as f32,
              grid_position.y + (states[i as usize].cell.y * GRID_CELL_SIZE) as f32,
              GRID_CELL_SIZE as f32,
              GRID_CELL_SIZE as f32,
            )
            .draw(LIGHTGRAY);
          }
          for i in 0..current_undo_index {
            Rectangle::new(
              grid_position.x + (states[i as usize].cell.x * GRID_CELL_SIZE) as f32,
              grid_position.y + (states[i as usize].cell.y * GRID_CELL_SIZE) as f32,
              GRID_CELL_SIZE as f32,
              GRID_CELL_SIZE as f32,
            )
            .draw(LIGHTGRAY);
          }
        }
      }

      for y in 0..MAX_GRID_CELLS_Y + 1 {
        Line::new(
          Vector2::new(
            grid_position.x,
            grid_position.y + (y * GRID_CELL_SIZE) as f32,
          ),
          Vector2::new(
            grid_position.x + (MAX_GRID_CELLS_X * GRID_CELL_SIZE) as f32,
            grid_position.y + (y * GRID_CELL_SIZE) as f32,
          ),
        )
        .draw(GRAY);
      }
      for x in 0..MAX_GRID_CELLS_X + 1 {
        Line::new(
          Vector2::new(
            grid_position.x + (x * GRID_CELL_SIZE) as f32,
            grid_position.y,
          ),
          Vector2::new(
            grid_position.x + (x * GRID_CELL_SIZE) as f32,
            grid_position.y + (MAX_GRID_CELLS_Y * GRID_CELL_SIZE) as f32,
          ),
        )
        .draw(GRAY);
      }
      Rectangle::new(
        grid_position.x + (player.cell.x * GRID_CELL_SIZE) as f32,
        grid_position.y + (player.cell.y * GRID_CELL_SIZE) as f32,
        GRID_CELL_SIZE as f32 + 1.0,
        GRID_CELL_SIZE as f32 + 1.0,
      )
      .draw(player.color);

      Text::new("UNDO STATES:", 10).draw(
        undo_info_pos.x as i32 - 85,
        undo_info_pos.y as i32 + 9,
        DARKGRAY,
      );
      draw_undo_buffer(
        undo_info_pos,
        first_undo_index,
        last_undo_index,
        current_undo_index,
        24,
      );
    });
  }
}

fn draw_undo_buffer(
  position: Vector2,
  first_undo_index: i32,
  last_undo_index: i32,
  current_undo_index: i32,
  slot_size: i32,
) {
  Rectangle::new(
    position.x + 8.0 + (slot_size * current_undo_index) as f32,
    position.y - 10.0,
    8.0,
    8.0,
  )
  .draw(RED);
  Rectangle::new(
    position.x + 2.0 + (slot_size * first_undo_index) as f32,
    position.y + 27.0,
    8.0,
    8.0,
  )
  .draw_border(BLACK);
  Rectangle::new(
    position.x + 14.0 + (slot_size * last_undo_index) as f32,
    position.y + 27.0,
    8.0,
    8.0,
  )
  .draw(BLACK);

  for i in 0..MAX_UNDO_STATES {
    Rectangle::new(
      position.x + (slot_size * i) as f32,
      position.y,
      slot_size as f32,
      slot_size as f32,
    )
    .draw(LIGHTGRAY);
    Rectangle::new(
      position.x + (slot_size * i) as f32,
      position.y,
      slot_size as f32,
      slot_size as f32,
    )
    .draw_border(GRAY);
  }

  if first_undo_index <= last_undo_index {
    for i in first_undo_index..last_undo_index + 1 {
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw(SKYBLUE);
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw_border(BLUE);
    }
  } else if last_undo_index < first_undo_index {
    for i in first_undo_index..MAX_UNDO_STATES {
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw(SKYBLUE);
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw_border(BLUE);
    }

    for i in 0..last_undo_index + 1 {
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw(SKYBLUE);
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw_border(BLUE);
    }
  }

  if first_undo_index < current_undo_index {
    for i in first_undo_index..current_undo_index {
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw(GREEN);
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw_border(LIME);
    }
  } else if current_undo_index < first_undo_index {
    for i in first_undo_index..MAX_UNDO_STATES {
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw(GREEN);
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw_border(LIME);
    }

    for i in 0..current_undo_index {
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw(GREEN);
      Rectangle::new(
        position.x + (slot_size * i) as f32,
        position.y,
        slot_size as f32,
        slot_size as f32,
      )
      .draw_border(LIME);
    }
  }

  Rectangle::new(
    position.x + (slot_size * current_undo_index) as f32,
    position.y,
    slot_size as f32,
    slot_size as f32,
  )
  .draw(GOLD);
  Rectangle::new(
    position.x + (slot_size * current_undo_index) as f32,
    position.y,
    slot_size as f32,
    slot_size as f32,
  )
  .draw_border(ORANGE);
}
