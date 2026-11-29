use raylib_rl::prelude::*;

const SCREEN_WIDTH: i32 = 800;
const SCREEN_HEIGHT: i32 = 450;
const IMAGE_WIDTH: i32 = 800;
const IMAGE_HEIGHT: i32 = 800 / 2;

const DRAW_RULE_START_X: i32 = 585;
const DRAW_RULE_START_Y: i32 = 10;
const DRAW_RULE_SPACING: i32 = 15;
const DRAW_RULE_GROUP_SPACING: i32 = 50;
const DRAW_RULE_SIZE: i32 = 14;
const DRAW_RULE_INNER_SIZE: i32 = 10;

const PRESETS_SIZE_X: i32 = 42;
const PRESETS_SIZE_Y: i32 = 22;

const LINES_UPDATED_PER_FRAME: i32 = 4;

fn compute_line(image: &mut Image, line: i32, rule: i32) {
  for i in 1..(IMAGE_WIDTH - 1) {
    let prev_value = if image.color(i - 1, line - 1).red < 5 {
      4
    } else {
      0
    } + if image.color(i, line - 1).red < 5 {
      2
    } else {
      0
    } + if image.color(i + 1, line - 1).red < 5 {
      1
    } else {
      0
    };

    let curr_value = rule & (1 << prev_value);

    Pixel::new(i as f32, line as f32)
      .draw_to_image(image, if curr_value != 0 { BLACK } else { RAYWHITE });
  }
}

fn main() {
  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - cellular automata",
  );

  let mut image = Image::gen_color(IMAGE_WIDTH, IMAGE_HEIGHT, RAYWHITE);

  Pixel::new(IMAGE_WIDTH as f32 / 2.0, 0.0).draw_to_image(&mut image, BLACK);

  let texture = image.to_texture();

  let presets = [18, 30, 60, 86, 102, 124, 126, 150, 182, 225];

  let mut rule = 30;
  let mut line = 1;

  window.set_target_fps(60);

  while !window.should_close() {
    let mouse = Mouse::position();
    let mut mouse_in_cell = -1;

    for i in 0..8 {
      let cell_x = DRAW_RULE_START_X - DRAW_RULE_GROUP_SPACING * i + DRAW_RULE_SPACING;
      let cell_y = DRAW_RULE_START_Y + DRAW_RULE_SPACING;
      if mouse.x as i32 >= cell_x
        && mouse.x as i32 <= cell_x + DRAW_RULE_SIZE
        && mouse.y as i32 >= cell_y
        && mouse.y as i32 <= cell_y + DRAW_RULE_SIZE
      {
        mouse_in_cell = i;
        break;
      }
    }

    if mouse_in_cell < 0 {
      for i in 0..presets.len() {
        let cell_x = 4 + (PRESETS_SIZE_X + 2) * (i as i32 / 2);
        let cell_y = 2 + (PRESETS_SIZE_Y + 2) * (i as i32 % 2);
        if mouse.x as i32 >= cell_x
          && mouse.x as i32 <= cell_x + PRESETS_SIZE_X
          && mouse.y as i32 >= cell_y
          && mouse.y as i32 <= cell_y + PRESETS_SIZE_Y
        {
          mouse_in_cell = i as i32 + 8;
          break;
        }
      }
    }

    if MouseButton::Left.is_pressed() && mouse_in_cell >= 0 {
      if mouse_in_cell < 8 {
        rule ^= 1 << mouse_in_cell;
      } else {
        rule = presets[mouse_in_cell as usize - 8];
      }

      image.clear_background(RAYWHITE);
      Pixel::new(IMAGE_WIDTH as f32 / 2.0, 0.0).draw_to_image(&mut image, BLACK);
      line = 1;
    }

    if line < IMAGE_HEIGHT {
      for i in 0..LINES_UPDATED_PER_FRAME {
        if (line + i) >= IMAGE_HEIGHT {
          break;
        }

        compute_line(&mut image, line + i, rule);
      }
      line += LINES_UPDATED_PER_FRAME;

      texture.update(image.data(0));
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      texture.draw(0, SCREEN_HEIGHT - IMAGE_HEIGHT, WHITE);

      for i in 0..presets.len() {
        Text::new(&format!("{}", presets[i]), 20).draw(
          8 + (PRESETS_SIZE_X + 2) * (i as i32 / 2),
          4 + (PRESETS_SIZE_Y + 2) * (i as i32 % 2),
          GRAY,
        );
        Rectangle::new(
          (4 + (PRESETS_SIZE_X + 2) * (i as i32 / 2)) as f32,
          (2 + (PRESETS_SIZE_Y + 2) * (i as i32 % 2)) as f32,
          PRESETS_SIZE_X as f32,
          PRESETS_SIZE_Y as f32,
        )
        .draw_outline(BLUE);

        if mouse_in_cell == i as i32 + 8 {
          Rectangle::new(
            (2 + (PRESETS_SIZE_X + 2) * (i as i32 / 2)) as f32,
            ((PRESETS_SIZE_Y + 2) * (i as i32 % 2)) as f32,
            PRESETS_SIZE_X as f32 + 4.0,
            PRESETS_SIZE_Y as f32 + 4.0,
          )
          .draw_outline_ex(3.0, RED);
        }
      }

      for i in 0..8 {
        for j in 0..3 {
          Rectangle::new(
            (DRAW_RULE_START_X - DRAW_RULE_GROUP_SPACING * i + DRAW_RULE_SPACING * j) as f32,
            DRAW_RULE_START_Y as f32,
            DRAW_RULE_SIZE as f32,
            DRAW_RULE_SIZE as f32,
          )
          .draw_outline(GRAY);
          if (i & (4 >> j)) != 0 {
            Rectangle::new(
              (DRAW_RULE_START_X + 2 - DRAW_RULE_GROUP_SPACING * i + DRAW_RULE_SPACING * j) as f32,
              DRAW_RULE_START_Y as f32 + 2.0,
              DRAW_RULE_INNER_SIZE as f32,
              DRAW_RULE_INNER_SIZE as f32,
            )
            .draw(BLACK);
          }
        }

        Rectangle::new(
          (DRAW_RULE_START_X - DRAW_RULE_GROUP_SPACING * i + DRAW_RULE_SPACING) as f32,
          (DRAW_RULE_START_Y + DRAW_RULE_SPACING) as f32,
          DRAW_RULE_SIZE as f32,
          DRAW_RULE_SIZE as f32,
        )
        .draw_outline(BLUE);
        if (rule & (1 << i)) != 0 {
          Rectangle::new(
            (DRAW_RULE_START_X + 2 - DRAW_RULE_GROUP_SPACING * i + DRAW_RULE_SPACING) as f32,
            (DRAW_RULE_START_Y + 2 + DRAW_RULE_SPACING) as f32,
            DRAW_RULE_INNER_SIZE as f32,
            DRAW_RULE_INNER_SIZE as f32,
          )
          .draw(BLACK);
        }

        if mouse_in_cell == i {
          Rectangle::new(
            (DRAW_RULE_START_X - DRAW_RULE_GROUP_SPACING * i + DRAW_RULE_SPACING - 2) as f32,
            (DRAW_RULE_START_Y + DRAW_RULE_SPACING - 2) as f32,
            DRAW_RULE_SIZE as f32 + 4.0,
            DRAW_RULE_SIZE as f32 + 4.0,
          )
          .draw_outline_ex(3.0, RED);
        }
      }

      Text::new(&format!("RULE: {}", rule), 30).draw(
        DRAW_RULE_START_X + DRAW_RULE_SPACING * 4,
        DRAW_RULE_START_Y + 1,
        GRAY,
      );
    });
  }
}
