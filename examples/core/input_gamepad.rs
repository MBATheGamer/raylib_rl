use raylib_rl::prelude::*;

const XBOX_ALIAS_1: &str = "xbox";
const XBOX_ALIAS_2: &str = "x-box";
const PS_ALIAS_1: &str = "playstation";
const PS_ALIAS_2: &str = "sony";

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input gamepad",
  );
  window.set_config_flags(&[ConfigFlags::MSAA4xHint]);

  let ps3_pad_texture = Texture::load("resources/ps3.png");
  let xbox_pad_texture = Texture::load("resources/xbox.png");

  const LEFT_STICK_DEADZONE: Vector2 = Vector2::new(0.1, 0.1);
  const RIGHT_STICK_DEADZONE: Vector2 = Vector2::new(0.1, 0.1);
  const LEFT_TRIGGER_DEADZONE: f32 = -0.9;
  const RIGHT_TRIGGER_DEADZONE: f32 = -0.9;

  let mut vibrate_button = Rectangle::with_all(10.0, 90.0, 75.0, 24.0, SKYBLUE);

  window.set_target_fps(60);

  let mut hint_detected = Text::with_all("GP0: NOT DETECTED", Vector2::new(10.0, 10.0), 10, GRAY);
  let mut hint_vibration = Text::with_all(
    "VIBRATE",
    Vector2::new(vibrate_button.x + 14.0, vibrate_button.y + 1.0),
    10,
    DARKGRAY,
  );
  let mut hint_button_detected =
    Text::with_all("DETECTED BUTTON: NONE", Vector2::new(10.0, 430.0), 10, GRAY);

  let mut gamepad_id = 0;

  let mut left_stick = Vector2::new(0.0, 0.0);
  let mut right_stick = Vector2::new(0.0, 0.0);

  while !window.should_close() {
    if KeyboardKey::Left.is_pressed() && gamepad_id > 0 {
      gamepad_id -= 1;
    }
    if KeyboardKey::Right.is_pressed() {
      gamepad_id += 1;
    }
    let mouse_position = Mouse::get_position();

    window.prepare();

    window.clear_background(RAYWHITE);

    let gamepad = Gamepad::new(gamepad_id);

    if gamepad.is_available() {
      vibrate_button.y = 70.0 + 20.0 * gamepad.get_axis_count() as f32 + 20.0;
      hint_vibration.position.y = vibrate_button.y + 1.0;

      if MouseButton::Left.is_pressed() && vibrate_button.contains(mouse_position) {
        gamepad.set_vibration(1.0, 1.0, 1.0);
      }

      hint_detected.set_content(&format!("GP{}: {}", gamepad_id, gamepad.get_name()));
      hint_detected.color = BLACK;
      hint_detected.draw();

      left_stick.x = gamepad.get_axis_movement(GamepadAxis::LeftX);
      left_stick.y = gamepad.get_axis_movement(GamepadAxis::LeftY);
      right_stick.x = gamepad.get_axis_movement(GamepadAxis::RightX);
      right_stick.y = gamepad.get_axis_movement(GamepadAxis::RightY);
      let mut left_trigger = gamepad.get_axis_movement(GamepadAxis::LeftTrigger);
      let mut right_trigger = gamepad.get_axis_movement(GamepadAxis::RightTrigger);

      if left_stick.x > -LEFT_STICK_DEADZONE.x && left_stick.x < LEFT_STICK_DEADZONE.x {
        left_stick.x = 0.0;
      }
      if left_stick.y > -LEFT_STICK_DEADZONE.y && left_stick.y < LEFT_STICK_DEADZONE.y {
        left_stick.y = 0.0;
      }
      if right_stick.x > -RIGHT_STICK_DEADZONE.x && right_stick.x < RIGHT_STICK_DEADZONE.x {
        right_stick.x = 0.0;
      }
      if right_stick.y > -RIGHT_STICK_DEADZONE.y && right_stick.y < RIGHT_STICK_DEADZONE.y {
        right_stick.y = 0.0;
      }
      if left_trigger < LEFT_TRIGGER_DEADZONE {
        left_trigger = -1.0;
      }
      if right_trigger < RIGHT_TRIGGER_DEADZONE {
        right_trigger = -1.0;
      }

      if gamepad.get_name().to_lowercase().find(XBOX_ALIAS_1) != None
        || gamepad.get_name().to_lowercase().find(XBOX_ALIAS_2) != None
      {
        xbox_pad_texture.draw(0, 0, DARKGRAY);

        if gamepad.is_button_down(GamepadButton::Middle) {
          Circle::with_all(Vector2::new(394.0, 89.0), 19.0, RED).draw();
        }

        if gamepad.is_button_down(GamepadButton::MiddleRight) {
          Circle::with_all(Vector2::new(436.0, 150.0), 9.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::MiddleLeft) {
          Circle::with_all(Vector2::new(352.0, 150.0), 9.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceLeft) {
          Circle::with_all(Vector2::new(501.0, 151.0), 15.0, BLUE).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceDown) {
          Circle::with_all(Vector2::new(536.0, 187.0), 15.0, LIME).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceRight) {
          Circle::with_all(Vector2::new(572.0, 151.0), 15.0, MAROON).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceUp) {
          Circle::with_all(Vector2::new(536.0, 115.0), 15.0, GOLD).draw();
        }

        Rectangle::with_all(317.0, 202.0, 19.0, 71.0, BLACK).draw();
        Rectangle::with_all(293.0, 228.0, 69.0, 19.0, BLACK).draw();

        if gamepad.is_button_down(GamepadButton::LeftFaceUp) {
          Rectangle::with_all(317.0, 202.0, 19.0, 26.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::LeftFaceDown) {
          Rectangle::with_all(317.0, 202.0 + 45.0, 19.0, 26.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::LeftFaceLeft) {
          Rectangle::with_all(292.0, 228.0, 25.0, 19.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::LeftFaceRight) {
          Rectangle::with_all(292.0 + 44.0, 228.0, 26.0, 19.0, RED).draw();
        }

        if gamepad.is_button_down(GamepadButton::LeftTrigger1) {
          Circle::with_all(Vector2::new(259.0, 61.0), 20.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightTrigger1) {
          Circle::with_all(Vector2::new(536.0, 61.0), 20.0, RED).draw();
        }

        let left_gamepad_color = if gamepad.is_button_down(GamepadButton::LeftThumb) {
          RED
        } else {
          BLACK
        };
        Circle::with_all(Vector2::new(259.0, 152.0), 39.0, BLACK).draw();
        Circle::with_all(Vector2::new(259.0, 152.0), 34.0, LIGHTGRAY).draw();
        Circle::with_all(
          Vector2::new(259.0 + left_stick.x * 20.0, 152.0 + left_stick.y * 20.0),
          25.0,
          left_gamepad_color,
        )
        .draw();

        let right_gamepad_color = if gamepad.is_button_down(GamepadButton::RightThumb) {
          RED
        } else {
          BLACK
        };
        Circle::with_all(Vector2::new(461.0, 237.0), 38.0, BLACK).draw();
        Circle::with_all(Vector2::new(461.0, 237.0), 33.0, LIGHTGRAY).draw();
        Circle::with_all(
          Vector2::new(461.0 + right_stick.x * 20.0, 237.0 + right_stick.y * 20.0),
          25.0,
          right_gamepad_color,
        )
        .draw();

        Rectangle::with_all(170.0, 30.0, 15.0, 70.0, GRAY).draw();
        Rectangle::with_all(604.0, 30.0, 15.0, 70.0, GRAY).draw();
        Rectangle::with_all(170.0, 30.0, 15.0, ((1.0 + left_trigger) / 2.0) * 70.0, RED).draw();
        Rectangle::with_all(604.0, 30.0, 15.0, ((1.0 + right_trigger) / 2.0) * 70.0, RED).draw();
      } else if gamepad.get_name().to_lowercase().find(PS_ALIAS_1) != None
        || gamepad.get_name().to_lowercase().find(PS_ALIAS_2) != None
      {
        ps3_pad_texture.draw(0, 0, DARKGRAY);

        if gamepad.is_button_down(GamepadButton::Middle) {
          Circle::with_all(Vector2::new(396.0, 222.0), 13.0, RED).draw();
        }

        if gamepad.is_button_down(GamepadButton::MiddleLeft) {
          Rectangle::with_all(328.0, 170.0, 32.0, 13.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::MiddleRight) {
          Triangle::with_all(
            Vector2::new(436.0, 168.0),
            Vector2::new(436.0, 185.0),
            Vector2::new(464.0, 177.0),
            RED,
          )
          .draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceUp) {
          Circle::with_all(Vector2::new(557.0, 144.0), 13.0, LIME).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceRight) {
          Circle::with_all(Vector2::new(586.0, 173.0), 13.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceDown) {
          Circle::with_all(Vector2::new(557.0, 203.0), 13.0, VIOLET).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceLeft) {
          Circle::with_all(Vector2::new(527.0, 173.0), 13.0, PINK).draw();
        }

        Rectangle::with_all(225.0, 132.0, 24.0, 84.0, BLACK).draw();
        Rectangle::with_all(195.0, 161.0, 84.0, 25.0, BLACK).draw();
        if gamepad.is_button_down(GamepadButton::LeftFaceUp) {
          Rectangle::with_all(225.0, 132.0, 24.0, 29.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::LeftFaceDown) {
          Rectangle::with_all(225.0, 132.0 + 54.0, 24.0, 30.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::LeftFaceLeft) {
          Rectangle::with_all(195.0, 161.0, 30.0, 25.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::LeftFaceRight) {
          Rectangle::with_all(195.0 + 54.0, 161.0, 30.0, 25.0, RED).draw();
        }

        if gamepad.is_button_down(GamepadButton::LeftTrigger1) {
          Circle::with_all(Vector2::new(239.0, 82.0), 20.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightTrigger1) {
          Circle::with_all(Vector2::new(557.0, 82.0), 20.0, RED).draw();
        }

        let left_gamepad_color = if gamepad.is_button_down(GamepadButton::LeftThumb) {
          RED
        } else {
          BLACK
        };
        Circle::with_all(Vector2::new(319.0, 255.0), 35.0, BLACK).draw();
        Circle::with_all(Vector2::new(319.0, 255.0), 31.0, LIGHTGRAY).draw();
        Circle::with_all(
          Vector2::new(319.0 + left_stick.x * 20.0, 255.0 + left_stick.y * 20.0),
          25.0,
          left_gamepad_color,
        )
        .draw();

        let right_gamepad_color = if gamepad.is_button_down(GamepadButton::RightThumb) {
          RED
        } else {
          BLACK
        };
        Circle::with_all(Vector2::new(475.0, 255.0), 35.0, BLACK).draw();
        Circle::with_all(Vector2::new(475.0, 255.0), 31.0, LIGHTGRAY).draw();
        Circle::with_all(
          Vector2::new(475.0 + right_stick.x * 20.0, 255.0 + right_stick.y * 20.0),
          25.0,
          right_gamepad_color,
        )
        .draw();

        Rectangle::with_all(169.0, 48.0, 15.0, 70.0, GRAY).draw();
        Rectangle::with_all(611.0, 48.0, 15.0, 70.0, GRAY).draw();
        Rectangle::with_all(169.0, 48.0, 15.0, ((1.0 + left_trigger) / 2.0) * 70.0, RED).draw();
        Rectangle::with_all(611.0, 48.0, 15.0, ((1.0 + right_trigger) / 2.0) * 70.0, RED).draw();
      } else {
        RectangleRounded::with_all(
          Rectangle::new(175.0, 110.0, 460.0, 220.0),
          0.3,
          16,
          DARKGRAY,
        )
        .draw();

        Circle::with_all(Vector2::new(365.0, 170.0), 12.0, RAYWHITE).draw();
        Circle::with_all(Vector2::new(405.0, 170.0), 12.0, RAYWHITE).draw();
        Circle::with_all(Vector2::new(445.0, 170.0), 12.0, RAYWHITE).draw();
        Circle::with_all(Vector2::new(516.0, 191.0), 17.0, RAYWHITE).draw();
        Circle::with_all(Vector2::new(551.0, 227.0), 17.0, RAYWHITE).draw();
        Circle::with_all(Vector2::new(587.0, 191.0), 17.0, RAYWHITE).draw();
        Circle::with_all(Vector2::new(551.0, 155.0), 17.0, RAYWHITE).draw();
        if gamepad.is_button_down(GamepadButton::MiddleLeft) {
          Circle::with_all(Vector2::new(365.0, 170.0), 10.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::Middle) {
          Circle::with_all(Vector2::new(405.0, 170.0), 10.0, GREEN).draw();
        }
        if gamepad.is_button_down(GamepadButton::MiddleRight) {
          Circle::with_all(Vector2::new(445.0, 170.0), 10.0, BLUE).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceLeft) {
          Circle::with_all(Vector2::new(516.0, 191.0), 15.0, GOLD).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceDown) {
          Circle::with_all(Vector2::new(551.0, 227.0), 15.0, BLUE).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceRight) {
          Circle::with_all(Vector2::new(587.0, 191.0), 15.0, GREEN).draw();
        }
        if gamepad.is_button_down(GamepadButton::RightFaceUp) {
          Circle::with_all(Vector2::new(551.0, 155.0), 15.0, RED).draw();
        }

        Rectangle::with_all(245.0, 145.0, 28.0, 88.0, RAYWHITE).draw();
        Rectangle::with_all(215.0, 174.0, 88.0, 29.0, RAYWHITE).draw();
        Rectangle::with_all(247.0, 147.0, 24.0, 84.0, BLACK).draw();
        Rectangle::with_all(217.0, 176.0, 84.0, 25.0, BLACK).draw();
        if gamepad.is_button_down(GamepadButton::LeftFaceUp) {
          Rectangle::with_all(247.0, 147.0, 24.0, 29.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::LeftFaceDown) {
          Rectangle::with_all(247.0, 147.0 + 54.0, 24.0, 30.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::LeftFaceLeft) {
          Rectangle::with_all(217.0, 176.0, 30.0, 25.0, RED).draw();
        }
        if gamepad.is_button_down(GamepadButton::LeftFaceRight) {
          Rectangle::with_all(217.0 + 54.0, 176.0, 30.0, 25.0, RED).draw();
        }

        RectangleRounded::with_all(Rectangle::new(215.0, 98.0, 100.0, 10.0), 0.5, 16, DARKGRAY)
          .draw();
        RectangleRounded::with_all(Rectangle::new(495.0, 98.0, 100.0, 10.0), 0.5, 16, DARKGRAY)
          .draw();
        if gamepad.is_button_down(GamepadButton::LeftTrigger1) {
          RectangleRounded::with_all(Rectangle::new(215.0, 98.0, 100.0, 10.0), 0.5, 16, RED);
        }
        if gamepad.is_button_down(GamepadButton::RightTrigger1) {
          RectangleRounded::with_all(Rectangle::new(495.0, 98.0, 100.0, 10.0), 0.5, 16, RED);
        }

        let left_gamepad_color = if gamepad.is_button_down(GamepadButton::LeftThumb) {
          RED
        } else {
          BLACK
        };
        Circle::with_all(Vector2::new(345.0, 260.0), 40.0, BLACK).draw();
        Circle::with_all(Vector2::new(345.0, 260.0), 35.0, LIGHTGRAY).draw();
        Circle::with_all(
          Vector2::new(345.0 + left_stick.x * 20.0, 260.0 + left_stick.y * 20.0),
          25.0,
          left_gamepad_color,
        )
        .draw();

        let right_gamepad_color = if gamepad.is_button_down(GamepadButton::RightThumb) {
          RED
        } else {
          BLACK
        };
        Circle::with_all(Vector2::new(465.0, 260.0), 40.0, BLACK).draw();
        Circle::with_all(Vector2::new(465.0, 260.0), 35.0, LIGHTGRAY).draw();
        Circle::with_all(
          Vector2::new(465.0 + right_stick.x * 20.0, 260.0 + right_stick.y * 20.0),
          25.0,
          right_gamepad_color,
        )
        .draw();

        Rectangle::with_all(151.0, 110.0, 15.0, 70.0, GRAY).draw();
        Rectangle::with_all(644.0, 110.0, 15.0, 70.0, GRAY).draw();
        Rectangle::with_all(151.0, 110.0, 15.0, ((1.0 + left_trigger) / 2.0) * 70.0, RED).draw();
        Rectangle::with_all(
          644.0,
          110.0,
          15.0,
          ((1.0 + right_trigger) / 2.0) * 70.0,
          RED,
        )
        .draw();
      }

      Text::with_all("DETECTED AXIS 0:", Vector2::new(10.0, 50.0), 10, MAROON).draw();

      for i in 0..gamepad.get_axis_count() {
        Text::with_all(
          &format!(
            "AXIS {}: {:.02}",
            i,
            gamepad.get_axis_movement(gamepad.get_axis(i as i32))
          ),
          Vector2::new(20.0, 70.0 + i as f32 * 20.0),
          10,
          DARKGRAY,
        )
        .draw();
      }

      vibrate_button.draw();

      hint_vibration.draw();

      if gamepad.get_button_pressed() != GamepadButton::Unknown {
        hint_button_detected.set_content(&format!(
          "DETECTED BUTTON: {}",
          gamepad.get_button_pressed() as i32
        ));
        hint_button_detected.color = RED;
      } else {
        hint_button_detected.set_content("DETECTED BUTTON: NONE");
        hint_button_detected.color = GRAY;
      }
      hint_button_detected.draw();
    } else {
      hint_detected.set_content(&format!("GP{}: NOT DETECTED", gamepad_id));
      hint_detected.draw();
      xbox_pad_texture.draw(0, 0, LIGHTGRAY);
    }

    window.display();
  }
}
