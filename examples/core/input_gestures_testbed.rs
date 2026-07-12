use std::f32::consts::PI;

use raylib_rl::prelude::*;

fn main() {
  const GESTURE_LOG_SIZE: i32 = 20;

  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input gestures testbed",
  );

  let message_position = Vector2::new(160.0, 7.0);

  let mut last_gesture = Gesture::None;
  let last_gesture_position = Vector2::new(165.0, 130.0);

  let mut gesture_log: Vec<&str> = vec![
    "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "",
  ];

  let mut gesture_log_index = GESTURE_LOG_SIZE - 1;
  let mut previous_gesture = Gesture::None;

  let mut log_mode = 1;

  let mut gesture_color = BLACK;
  let mut log_button1 = Rectangle::new(53.0, 7.0, 48.0, 26.0);
  let mut log_button2 = Rectangle::new(108.0, 7.0, 36.0, 26.0);
  let gesture_log_position = Vector2::new(10.0, 10.0);

  let angle_length = 90.0;
  let mut current_angle_degrees = 0.0;
  let protractor_position = Vector2::new(266.0, 315.0);

  window.set_target_fps(60);

  while !window.should_close() {
    let current_gesture = Gesture::get_detected();
    let current_drag_degrees = Gesture::get_drag_angle();
    let current_pitch_degrees = Gesture::get_pinch_angle();
    let touch_count: i32 = Touch::get_point_count();

    if current_gesture != Gesture::None
      && current_gesture != Gesture::Hold
      && current_gesture != previous_gesture
    {
      last_gesture = current_gesture;
    }

    if MouseButton::Left.is_released() {
      if log_button1.contains(Mouse::get_position()) {
        match log_mode {
          3 => log_mode = 2,
          2 => log_mode = 3,
          1 => log_mode = 0,
          _ => log_mode = 1,
        }
      } else if log_button2.contains(Mouse::get_position()) {
        match log_mode {
          3 => log_mode = 1,
          2 => log_mode = 0,
          1 => log_mode = 3,
          _ => log_mode = 2,
        }
      }
    }

    let mut fill_log = 0;
    if current_gesture != Gesture::None {
      if log_mode == 3 {
        if current_gesture != Gesture::Hold && current_gesture != previous_gesture
          || current_gesture < Gesture::Hold
        {
          fill_log = 1;
        }
      } else if log_mode == 2 {
        if current_gesture != Gesture::Hold {
          fill_log = 1;
        }
      } else if log_mode == 1 {
        if current_gesture != previous_gesture {
          fill_log = 1;
        }
      } else {
        fill_log = 1;
      }
    }

    if fill_log != 0 {
      previous_gesture = current_gesture;
      gesture_color = get_gesture_color(current_gesture);
      if gesture_log_index <= 0 {
        gesture_log_index = GESTURE_LOG_SIZE;
      }
      gesture_log_index -= 1;

      gesture_log[gesture_log_index as usize] = get_gesture_name(current_gesture);
    }

    if current_gesture > Gesture::SwipeDown {
      current_angle_degrees = current_pitch_degrees;
    } else if current_gesture > Gesture::Drag {
      current_angle_degrees = current_drag_degrees;
    } else if current_gesture > Gesture::None {
      current_angle_degrees = 0.0;
    }

    let current_angle_radians: f32 = (current_angle_degrees + 90.0) * PI / 180.0;

    let final_vector = Vector2::new(
      (angle_length * current_angle_radians.sin()) + protractor_position.x,
      (angle_length * current_angle_radians.cos()) + protractor_position.y,
    );

    let mut touch_position: Vec<Vector2<f32>> = vec![];
    let mut mouse_position: Vector2<f32> = Vector2::default();

    if current_gesture != Gesture::None {
      if touch_count != 0 {
        for i in 0..touch_count {
          touch_position.push(Touch::get_position(i));
        }
      } else {
        mouse_position = Mouse::get_position();
      }
    }

    window.prepare();
    window.clear_background(RAYWHITE);

    Text::with_all(
      "*",
      message_position.x as i32 + 5,
      message_position.y as i32 + 5,
      10,
      BLACK,
    )
    .draw();
    Text::with_all(
      "Example optimized for Web/HTML5\non Smartphones with Touch Screen.",
      message_position.x as i32 + 15,
      message_position.y as i32 + 5,
      10,
      BLACK,
    )
    .draw();
    Text::with_all(
      "*",
      message_position.x as i32 + 5,
      message_position.y as i32 + 35,
      10,
      BLACK,
    )
    .draw();
    Text::with_all(
      "While running on Desktop Web Browsers,\ninspect and turn on Touch Emulation.",
      message_position.x as i32 + 15,
      message_position.y as i32 + 35,
      10,
      BLACK,
    )
    .draw();

    Text::with_all(
      "Last gesture",
      last_gesture_position.x as i32 + 33,
      last_gesture_position.y as i32 - 47,
      20,
      BLACK,
    )
    .draw();
    Text::with_all(
      "Swipe         Tap       Pinch  Touch",
      last_gesture_position.x as i32 + 17,
      last_gesture_position.y as i32 - 18,
      10,
      BLACK,
    )
    .draw();
    Rectangle::with_all(
      last_gesture_position.x + 20.0,
      last_gesture_position.y,
      20.0,
      20.0,
      if last_gesture == Gesture::SwipeUp {
        RED
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Rectangle::with_all(
      last_gesture_position.x,
      last_gesture_position.y + 20.0,
      20.0,
      20.0,
      if last_gesture == Gesture::SwipeLeft {
        RED
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Rectangle::with_all(
      last_gesture_position.x + 40.0,
      last_gesture_position.y + 20.0,
      20.0,
      20.0,
      if last_gesture == Gesture::SwipeRight {
        RED
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Rectangle::with_all(
      last_gesture_position.x + 20.0,
      last_gesture_position.y + 40.0,
      20.0,
      20.0,
      if last_gesture == Gesture::SwipeDown {
        RED
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Circle::with_all(
      Vector2::new(
        last_gesture_position.x + 80.0,
        last_gesture_position.y + 16.0,
      ),
      10.0,
      if last_gesture == Gesture::Tap {
        BLUE
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Ring::with_all(
      Vector2::new(
        last_gesture_position.x + 103.0,
        last_gesture_position.y + 16.0,
      ),
      6.0,
      11.0,
      0.0,
      360.0,
      0,
      if last_gesture == Gesture::Drag {
        LIME
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Circle::with_all(
      Vector2::new(
        last_gesture_position.x + 80.0,
        last_gesture_position.y + 43.0,
      ),
      10.0,
      if last_gesture == Gesture::DoubleTap {
        SKYBLUE
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Circle::with_all(
      Vector2::new(
        last_gesture_position.x + 103.0,
        last_gesture_position.y + 43.0,
      ),
      10.0,
      if last_gesture == Gesture::DoubleTap {
        SKYBLUE
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Triangle::with_all(
      Vector2::new(
        last_gesture_position.x + 122.0,
        last_gesture_position.y + 16.0,
      ),
      Vector2::new(
        last_gesture_position.x + 137.0,
        last_gesture_position.y + 26.0,
      ),
      Vector2::new(
        last_gesture_position.x + 137.0,
        last_gesture_position.y + 6.0,
      ),
      if last_gesture == Gesture::PinchOut {
        ORANGE
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Triangle::with_all(
      Vector2::new(
        last_gesture_position.x + 147.0,
        last_gesture_position.y + 6.0,
      ),
      Vector2::new(
        last_gesture_position.x + 147.0,
        last_gesture_position.y + 26.0,
      ),
      Vector2::new(
        last_gesture_position.x + 162.0,
        last_gesture_position.y + 16.0,
      ),
      if last_gesture == Gesture::PinchOut {
        ORANGE
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Triangle::with_all(
      Vector2::new(
        last_gesture_position.x + 125.0,
        last_gesture_position.y + 33.0,
      ),
      Vector2::new(
        last_gesture_position.x + 125.0,
        last_gesture_position.y + 53.0,
      ),
      Vector2::new(
        last_gesture_position.x + 140.0,
        last_gesture_position.y + 43.0,
      ),
      if last_gesture == Gesture::PinchIn {
        VIOLET
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    Triangle::with_all(
      Vector2::new(
        last_gesture_position.x + 144.0,
        last_gesture_position.y + 43.0,
      ),
      Vector2::new(
        last_gesture_position.x + 159.0,
        last_gesture_position.y + 53.0,
      ),
      Vector2::new(
        last_gesture_position.x + 159.0,
        last_gesture_position.y + 33.0,
      ),
      if last_gesture == Gesture::PinchIn {
        VIOLET
      } else {
        LIGHTGRAY
      },
    )
    .draw();
    for i in 0..4 {
      Circle::with_all(
        Vector2::new(
          last_gesture_position.x + 180.0,
          last_gesture_position.y + 7.0 + i as f32 * 15.0,
        ),
        5.0,
        if touch_count <= i {
          LIGHTGRAY
        } else {
          gesture_color
        },
      )
      .draw();
    }

    Text::with_all(
      "Log",
      gesture_log_position.x as i32,
      gesture_log_position.y as i32,
      20,
      BLACK,
    )
    .draw();

    let mut ii = gesture_log_index;
    for i in 0..GESTURE_LOG_SIZE {
      Text::with_all(
        gesture_log[ii as usize],
        gesture_log_position.x as i32,
        gesture_log_position.y as i32 + 410 - i * 20,
        20,
        if i == 0 { gesture_color } else { LIGHTGRAY },
      )
      .draw();

      ii = (ii + 1) % GESTURE_LOG_SIZE;
    }
    let log_button1_color: Color;
    let log_button2_color: Color;
    match log_mode {
      3 => {
        log_button1_color = MAROON;
        log_button2_color = MAROON;
      }
      2 => {
        log_button1_color = GRAY;
        log_button2_color = MAROON;
      }
      1 => {
        log_button1_color = MAROON;
        log_button2_color = GRAY;
      }
      _ => {
        log_button1_color = GRAY;
        log_button2_color = GRAY;
      }
    }
    log_button1.set_color(log_button1_color);
    log_button1.draw();
    Text::with_all(
      "Hide",
      log_button1.x as i32 + 7,
      log_button1.y as i32 + 3,
      10,
      WHITE,
    )
    .draw();
    Text::with_all(
      "Repeat",
      log_button1.x as i32 + 7,
      log_button1.y as i32 + 13,
      10,
      WHITE,
    )
    .draw();
    log_button2.set_color(log_button2_color);
    log_button2.draw();
    Text::with_all(
      "Hide",
      log_button1.x as i32 + 62,
      log_button1.y as i32 + 3,
      10,
      WHITE,
    )
    .draw();
    Text::with_all(
      "Hold",
      log_button1.x as i32 + 62,
      log_button1.y as i32 + 13,
      10,
      WHITE,
    )
    .draw();

    Text::with_all(
      "Angle",
      protractor_position.x as i32 + 55,
      protractor_position.y as i32 + 76,
      10,
      BLACK,
    )
    .draw();
    let angle_string: &str = &format!("{}", current_angle_degrees);
    let angle_string_dot = angle_string.find(".");
    match angle_string_dot {
      Some(index) => {
        let angle_string_trim: &str = &angle_string[0..index + 3];
        Text::with_all(
          angle_string_trim,
          protractor_position.x as i32 + 55,
          protractor_position.y as i32 + 92,
          20,
          gesture_color,
        )
        .draw();
      }
      None => {}
    }
    Circle::with_all(protractor_position, 80.0, WHITE).draw();
    Line::with_all(
      Vector2::new(protractor_position.x - 90.0, protractor_position.y),
      Vector2::new(protractor_position.x + 90.0, protractor_position.y),
      3.0,
      LIGHTGRAY,
    )
    .draw_ex();
    Line::with_all(
      Vector2::new(protractor_position.x, protractor_position.y - 90.0),
      Vector2::new(protractor_position.x, protractor_position.y + 90.0),
      3.0,
      LIGHTGRAY,
    )
    .draw_ex();
    Line::with_all(
      Vector2::new(protractor_position.x - 80.0, protractor_position.y - 45.0),
      Vector2::new(protractor_position.x + 80.0, protractor_position.y + 45.0),
      3.0,
      GREEN,
    )
    .draw_ex();
    Line::with_all(
      Vector2::new(protractor_position.x - 80.0, protractor_position.y + 45.0),
      Vector2::new(protractor_position.x + 80.0, protractor_position.y - 45.0),
      3.0,
      GREEN,
    )
    .draw_ex();
    Text::with_all(
      "0",
      protractor_position.x as i32 + 96,
      protractor_position.y as i32 - 9,
      20,
      BLACK,
    )
    .draw();
    Text::with_all(
      "30",
      protractor_position.x as i32 + 74,
      protractor_position.y as i32 - 68,
      20,
      BLACK,
    )
    .draw();
    Text::with_all(
      "90",
      protractor_position.x as i32 - 11,
      protractor_position.y as i32 - 110,
      20,
      BLACK,
    )
    .draw();
    Text::with_all(
      "150",
      protractor_position.x as i32 - 100,
      protractor_position.y as i32 - 68,
      20,
      BLACK,
    )
    .draw();
    Text::with_all(
      "180",
      protractor_position.x as i32 - 124,
      protractor_position.y as i32 - 9,
      20,
      BLACK,
    )
    .draw();
    Text::with_all(
      "210",
      protractor_position.x as i32 - 100,
      protractor_position.y as i32 + 50,
      20,
      BLACK,
    )
    .draw();
    Text::with_all(
      "270",
      protractor_position.x as i32 - 18,
      protractor_position.y as i32 + 92,
      20,
      BLACK,
    )
    .draw();
    Text::with_all(
      "330",
      protractor_position.x as i32 + 72,
      protractor_position.y as i32 + 50,
      20,
      BLACK,
    )
    .draw();

    if current_angle_degrees != 0.0 {
      Line::with_all(protractor_position, final_vector, 3.0, gesture_color).draw_ex();
    }

    if current_gesture != Gesture::None {
      if touch_count != 0 {
        for i in 0..touch_count {
          Circle::with_all(touch_position[i as usize], 50.0, gesture_color.fade(0.5)).draw();
          Circle::with_all(touch_position[i as usize], 5.0, gesture_color).draw();
        }

        if touch_count == 2 {
          Line::with_all(
            touch_position[0],
            touch_position[1],
            if current_gesture == Gesture::PinchOut {
              8.0
            } else {
              12.0
            },
            gesture_color,
          )
          .draw_ex();
        }
      } else {
        Circle::with_all(mouse_position, 35.0, gesture_color.fade(0.5)).draw();
        Circle::with_all(mouse_position, 5.0, gesture_color).draw();
      }
    }

    window.display();
  }
}

fn get_gesture_name(gesture: Gesture) -> &'static str {
  return match gesture {
    Gesture::None => "None",
    Gesture::Tap => "Tap",
    Gesture::DoubleTap => "Double Tap",
    Gesture::Hold => "Hold",
    Gesture::Drag => "Drag",
    Gesture::SwipeRight => "Swipe Right",
    Gesture::SwipeLeft => "Swipe Left",
    Gesture::SwipeUp => "Swipe Up",
    Gesture::SwipeDown => "Swipe Down",
    Gesture::PinchIn => "Pinch In",
    Gesture::PinchOut => "Pinch Out",
  };
}

fn get_gesture_color(gesture: Gesture) -> Color {
  return match gesture {
    Gesture::None => BLACK,
    Gesture::Tap => BLUE,
    Gesture::DoubleTap => SKYBLUE,
    Gesture::Hold => BLACK,
    Gesture::Drag => LIME,
    Gesture::SwipeRight => RED,
    Gesture::SwipeLeft => RED,
    Gesture::SwipeUp => RED,
    Gesture::SwipeDown => RED,
    Gesture::PinchIn => VIOLET,
    Gesture::PinchOut => ORANGE,
  };
}
