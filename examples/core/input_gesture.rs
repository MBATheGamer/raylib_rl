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

  let touch_area_border = Rectangle::with_all(
    220.0,
    10.0,
    SCREEN_WIDTH as f32 - 230.0,
    SCREEN_HEIGHT as f32 - 20.0,
    GRAY,
  );
  let touch_area = Rectangle::with_all(
    225.0,
    15.0,
    SCREEN_WIDTH as f32 - 240.0,
    SCREEN_HEIGHT as f32 - 30.0,
    RAYWHITE,
  );
  let touch_area_hint = Text::with_all(
    "GESTURES TEST AREA",
    Vector2::new(SCREEN_WIDTH as f32 - 270.0, SCREEN_HEIGHT as f32 - 40.0),
    20,
    GRAY.fade(0.5),
  );
  let detected_gesture_rect =
    Rectangle::with_all(10.0, 29.0, 200.0, SCREEN_HEIGHT as f32 - 50.0, GRAY);
  let detected_gesture_hint =
    Text::with_all("DETECTED GESTURES", Vector2::new(50.0, 15.0), 10, GRAY);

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
          let mut last_gesture_index = gesture_hints.len();

          gesture_hints.push(Text::with_all(
            gesture_hint,
            Vector2::new(35.0, 36.0 + 20.0 * gesture_hints.len() as f32),
            10,
            MAROON,
          ));

          let gesture_rect_color = if gesture_rects.len() % 2 == 0 {
            LIGHTGRAY.fade(0.5)
          } else {
            LIGHTGRAY.fade(0.3)
          };

          gesture_rects.push(Rectangle::with_all(
            10.0,
            30.0 + 20.0 * gesture_rects.len() as f32,
            200.0,
            20.0,
            gesture_rect_color,
          ));

          last_gesture_index = if last_gesture_index > 1 {
            last_gesture_index - 1
          } else {
            0
          };
          gesture_hints[last_gesture_index].color = DARKGRAY;

          if gesture_hints.len() >= MAX_GESTURE_STRINGS as usize {
            gesture_hints.clear();
            gesture_rects.clear();
          }
        }
      }
    }

    window.prepare();
    window.clear_background(RAYWHITE);
    touch_area_border.draw();
    touch_area.draw();
    touch_area_hint.draw();
    for i in 0..gesture_hints.len() {
      gesture_rects[i].draw();
      gesture_hints[i].draw();
    }
    detected_gesture_rect.draw_lines();
    detected_gesture_hint.draw();

    if current_gesture != Gesture::None {
      current_gesture_shape.set_center(touch_position.x, touch_position.y);
      current_gesture_shape.draw();
    }

    window.display();
  }
}
