use raylib_rl::prelude::*;

const MAX_GESTURE_STRINGS: i32 = 20;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input gesture",
  );

  let touch_area_border = Rectangle::new(
    220.0,
    10.0,
    SCREEN_WIDTH as f32 - 230.0,
    SCREEN_HEIGHT as f32 - 20.0,
  );
  let touch_area = Rectangle::new(
    225.0,
    15.0,
    SCREEN_WIDTH as f32 - 240.0,
    SCREEN_HEIGHT as f32 - 30.0,
  );
  let touch_area_hint = Text::new("GESTURES TEST AREA", 20);
  let detected_gesture_rect = Rectangle::new(10.0, 29.0, 200.0, SCREEN_HEIGHT as f32 - 50.0);
  let detected_gesture_hint = Text::new("DETECTED GESTURES", 10);

  let mut gesture_hints: Vec<Text> = vec![];
  let mut gesture_rects: Vec<Rectangle> = vec![];

  let mut current_gesture = Gesture::None;
  let mut current_gesture_shape = Circle::with_all(Vector2::new(0.0, 0.0), 30.0, MAROON);

  window.set_target_fps(60);

  while !window.should_close() {
    let last_gesture = current_gesture;
    let touch_position = Touch::get_position(0);

    current_gesture = Gesture::get_detected();

    if touch_area_border.contains(touch_position) && current_gesture != Gesture::None {
      if current_gesture != last_gesture {
        let gesture_hint = match current_gesture {
          Gesture::Tap => "GESTURE TAP",
          Gesture::DoubleTap => "GESTURE DOUBLE TAP",
          Gesture::Hold => "GESTURE HOLD",
          Gesture::Drag => "GESTURE DRAG",
          Gesture::SwipeRight => "GESTURE SWIPE RIGHT",
          Gesture::SwipeLeft => "GESTURE SWIPE LEFT",
          Gesture::SwipeUp => "GESTURE SWIPE UP",
          Gesture::SwipeDown => "GESTURE SWIPE DOWN",
          Gesture::PinchIn => "GESTURE PINCH IN",
          Gesture::PinchOut => "GESTURE PINCH OUT",
          _ => "GESTURE NONE",
        };

        if gesture_hint != "GESTURE NONE" {
          gesture_hints.push(Text::new(gesture_hint, 10));

          gesture_rects.push(Rectangle::new(
            10.0,
            30.0 + 20.0 * gesture_rects.len() as f32,
            200.0,
            20.0,
          ));

          if gesture_hints.len() >= MAX_GESTURE_STRINGS as usize {
            gesture_hints.clear();
            gesture_rects.clear();
          }
        }
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);
      touch_area_border.draw(GRAY);
      touch_area.draw(RAYWHITE);
      touch_area_hint.draw(SCREEN_WIDTH - 270, SCREEN_HEIGHT - 40, GRAY.fade(0.5));
      for i in 0..gesture_hints.len() {
        gesture_rects[i].draw(if gesture_rects.len() % 2 == 0 {
          LIGHTGRAY.fade(0.5)
        } else {
          LIGHTGRAY.fade(0.3)
        });
        gesture_hints[i].draw(
          35,
          36 + 20 * gesture_hints.len() as i32,
          if i == gesture_hints.len() - 1 {
            MAROON
          } else {
            DARKGRAY
          },
        );
      }
      detected_gesture_rect.draw_border(GRAY);
      detected_gesture_hint.draw(50, 15, GRAY);

      if current_gesture != Gesture::None {
        current_gesture_shape.set_center(touch_position.x, touch_position.y);
        current_gesture_shape.draw();
      }
    });
  }
}
