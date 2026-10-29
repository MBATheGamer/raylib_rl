use std::mem::ManuallyDrop;

use raylib_rl::prelude::*;

const MAX_COLORS_COUNT: usize = 23;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - mouse painting",
  );

  let colors = [
    RAYWHITE, YELLOW, GOLD, ORANGE, PINK, RED, MAROON, GREEN, LIME, DARKGREEN, SKYBLUE, BLUE,
    DARKBLUE, PURPLE, VIOLET, DARKPURPLE, BEIGE, BROWN, DARKBROWN, LIGHTGRAY, GRAY, DARKGRAY,
    BLACK,
  ];

  let mut colors_recs = [Rectangle::default(); MAX_COLORS_COUNT];

  for i in 0..MAX_COLORS_COUNT {
    colors_recs[i].x = (10 + 30 * i + 2 * i) as f32;
    colors_recs[i].y = 10.0;
    colors_recs[i].width = 30.0;
    colors_recs[i].height = 30.0;
  }

  let mut color_selected = 0;
  let mut color_selected_prev = color_selected;
  let mut color_mouse_hover = 0;
  let mut brush_size = 20.0;
  let mut mouse_was_pressed = false;

  let btn_save_rec = Rectangle::new(750.0, 10.0, 40.0, 30.0);
  let mut show_save_message = false;
  let mut save_message_counter = 0;

  let target = RenderTexture::load(SCREEN_WIDTH, SCREEN_HEIGHT);

  target.texture_mode(|| {
    window.clear_background(colors[0]);
  });

  window.set_target_fps(120);

  while !window.should_close() {
    let mouse_pos = Mouse::get_position();

    color_selected += if KeyboardKey::Right.is_pressed() {
      1
    } else if KeyboardKey::Left.is_pressed() {
      -1
    } else {
      0
    };

    if color_selected >= MAX_COLORS_COUNT as i32 {
      color_selected = MAX_COLORS_COUNT as i32 - 1;
    } else if color_selected < 0 {
      color_selected = 0;
    }

    for i in 0..MAX_COLORS_COUNT {
      if colors_recs[i].contains(mouse_pos) {
        color_mouse_hover = i as i32;
        break;
      } else {
        color_mouse_hover = -1;
      }
    }

    if color_mouse_hover >= 0 && MouseButton::Left.is_pressed() {
      color_selected = color_mouse_hover;
      color_selected_prev = color_selected;
    }

    brush_size += Mouse::get_wheel_move() * 5.0;
    if brush_size < 2.0 {
      brush_size = 2.0;
    }
    if brush_size > 50.0 {
      brush_size = 50.0;
    }

    if KeyboardKey::C.is_pressed() {
      target.texture_mode(|| {
        window.clear_background(colors[0]);
      });
    }

    if MouseButton::Left.is_down() || Gesture::get_detected() == Gesture::Drag {
      target.texture_mode(|| {
        if mouse_pos.y > 50.0 {
          Circle::new(mouse_pos, brush_size).draw(colors[color_selected as usize]);
        }
      });
    }

    if MouseButton::Right.is_down() {
      if !mouse_was_pressed {
        color_selected_prev = color_selected;
        color_selected = 0;
      }

      mouse_was_pressed = true;

      target.texture_mode(|| {
        if mouse_pos.y > 50.0 {
          Circle::new(mouse_pos, brush_size).draw(colors[0]);
        }
      });
    } else if MouseButton::Right.is_released() && mouse_was_pressed {
      color_selected = color_selected_prev;
      mouse_was_pressed = false;
    }

    let btn_save_mouse_hover = btn_save_rec.contains(mouse_pos);

    if (btn_save_mouse_hover && MouseButton::Left.is_released()) || KeyboardKey::S.is_pressed() {
      let texture = ManuallyDrop::into_inner(target.texture.clone());
      let mut image = Image::load_from_texture(texture);

      image.flip_vertical();
      image.export("my_amazing_texture_painting.png");
      show_save_message = true;
    }

    if show_save_message {
      save_message_counter += 1;
      if save_message_counter > 240 {
        show_save_message = false;
        save_message_counter = 0;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      target.texture.draw_rec(
        Rectangle::new(
          0.0,
          0.0,
          target.texture.width() as f32,
          -target.texture.height() as f32,
        ),
        Vector2::zero(),
        WHITE,
      );

      if mouse_pos.y > 50.0 {
        if MouseButton::Right.is_down() {
          Circle::new(mouse_pos, brush_size).draw_border(GRAY);
        } else {
          Circle::new(
            Vector2::new(Mouse::get_x() as f32, Mouse::get_y() as f32),
            brush_size,
          )
          .draw(colors[color_selected as usize]);
        }
      }

      Rectangle::new(0.0, 0.0, window.get_screen_width() as f32, 50.0).draw(RAYWHITE);
      Line::new(
        Vector2::new(0.0, 50.0),
        Vector2::new(window.get_screen_width() as f32, 50.0),
      )
      .draw(LIGHTGRAY);

      for i in 0..MAX_COLORS_COUNT {
        colors_recs[i].draw(colors[i]);
      }
      Rectangle::new(10.0, 10.0, 30.0, 30.0).draw_border(LIGHTGRAY);

      if color_mouse_hover >= 0 {
        colors_recs[color_mouse_hover as usize].draw(WHITE.fade(0.6));
      }

      Rectangle::new(
        colors_recs[color_selected as usize].x - 2.0,
        colors_recs[color_selected as usize].y - 2.0,
        colors_recs[color_selected as usize].width + 4.0,
        colors_recs[color_selected as usize].height + 4.0,
      )
      .draw_border_ex(2.0, BLACK);

      btn_save_rec.draw_border_ex(2.0, if btn_save_mouse_hover { RED } else { BLACK });
      Text::new("SAVE!", 10).draw(755, 20, if btn_save_mouse_hover { RED } else { BLACK });

      if show_save_message {
        Rectangle::new(
          0.0,
          0.0,
          window.get_screen_width() as f32,
          window.get_screen_height() as f32,
        )
        .draw(RAYWHITE.fade(0.8));
        Rectangle::new(0.0, 150.0, window.get_screen_width() as f32, 80.0).draw(BLACK);
        Text::new("IMAGE SAVED!", 20).draw(150, 180, RAYWHITE);
      }
    });
  }
}
