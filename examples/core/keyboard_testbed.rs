use raylib_rl::prelude::*;

const KEY_REC_SPACING: i32 = 4;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - keyboard testbed",
  );
  window.set_exit_key(KeyboardKey::Null);

  let mut line01_key_widths = [45; 15];
  line01_key_widths[13] = 62;
  let line01_keys = [
    KeyboardKey::Escape,
    KeyboardKey::F1,
    KeyboardKey::F2,
    KeyboardKey::F3,
    KeyboardKey::F4,
    KeyboardKey::F5,
    KeyboardKey::F6,
    KeyboardKey::F7,
    KeyboardKey::F8,
    KeyboardKey::F9,
    KeyboardKey::F10,
    KeyboardKey::F11,
    KeyboardKey::F12,
    KeyboardKey::PrintScreen,
    KeyboardKey::Pause,
  ];

  let mut line02_key_widths = [45; 15];
  line02_key_widths[0] = 25;
  line02_key_widths[13] = 82;
  let line02_keys = [
    KeyboardKey::Grave,
    KeyboardKey::One,
    KeyboardKey::Two,
    KeyboardKey::Three,
    KeyboardKey::Four,
    KeyboardKey::Five,
    KeyboardKey::Six,
    KeyboardKey::Seven,
    KeyboardKey::Eight,
    KeyboardKey::Nine,
    KeyboardKey::Zero,
    KeyboardKey::Minus,
    KeyboardKey::Equal,
    KeyboardKey::Backspace,
    KeyboardKey::Delete,
  ];

  let mut line03_key_widths = [45; 15];
  line03_key_widths[0] = 50;
  line03_key_widths[13] = 57;
  let line03_keys = [
    KeyboardKey::Tab,
    KeyboardKey::Q,
    KeyboardKey::W,
    KeyboardKey::E,
    KeyboardKey::R,
    KeyboardKey::T,
    KeyboardKey::Y,
    KeyboardKey::U,
    KeyboardKey::I,
    KeyboardKey::O,
    KeyboardKey::P,
    KeyboardKey::LeftBracket,
    KeyboardKey::RightBracket,
    KeyboardKey::Backslash,
    KeyboardKey::Insert,
  ];

  let mut line04_key_widths = [45; 14];
  line04_key_widths[0] = 68;
  line04_key_widths[12] = 88;
  let line04_keys = [
    KeyboardKey::CapsLock,
    KeyboardKey::A,
    KeyboardKey::S,
    KeyboardKey::D,
    KeyboardKey::F,
    KeyboardKey::G,
    KeyboardKey::H,
    KeyboardKey::J,
    KeyboardKey::K,
    KeyboardKey::L,
    KeyboardKey::Semicolon,
    KeyboardKey::Apostrophe,
    KeyboardKey::Enter,
    KeyboardKey::PageUp,
  ];

  let mut line05_key_widths = [45; 14];
  line05_key_widths[0] = 80;
  line05_key_widths[11] = 76;
  let line05_keys = [
    KeyboardKey::LeftShift,
    KeyboardKey::Z,
    KeyboardKey::X,
    KeyboardKey::C,
    KeyboardKey::V,
    KeyboardKey::B,
    KeyboardKey::N,
    KeyboardKey::M,
    KeyboardKey::Comma,
    KeyboardKey::Period, /*KeyboardKey::MINUS*/
    KeyboardKey::Slash,
    KeyboardKey::RightShift,
    KeyboardKey::Up,
    KeyboardKey::PageDown,
  ];

  let mut line06_key_widths = [45; 11];
  line06_key_widths[0] = 80;
  line06_key_widths[3] = 208;
  line06_key_widths[7] = 60;
  let line06_keys = [
    KeyboardKey::LeftControl,
    KeyboardKey::LeftSuper,
    KeyboardKey::LeftAlt,
    KeyboardKey::Space,
    KeyboardKey::RightAlt,
    // 162,
    KeyboardKey::Null,
    KeyboardKey::Null,
    KeyboardKey::RightControl,
    KeyboardKey::Left,
    KeyboardKey::Down,
    KeyboardKey::Right,
  ];

  let keyboard_offset = Vector2::new(26.0, 80.0);

  window.set_target_fps(60);

  while !window.should_close() {
    let key = KeyboardKey::get_key_pressed();
    if key > KeyboardKey::Null {
      println!("[INFO] KEYBOARD TESTBED: KEY PRESSED:    {}", key as i32);
    }

    let ch = KeyboardKey::get_char_pressed();
    if ch > 0 {
      println!(
        "[INFO] KEYBOARD TESTBED: CHAR PRESSED:   {} ({})",
        ch as u8 as char, ch
      );
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("KEYBOARD LAYOUT: ENG-US", 20).draw(26, 38, LIGHTGRAY);

      let mut rec_offset_x = 0;
      for i in 0..15 {
        gui_keyboard_key(
          Rectangle::new(
            keyboard_offset.x + rec_offset_x as f32,
            keyboard_offset.y,
            line01_key_widths[i] as f32,
            30.0,
          ),
          line01_keys[i],
        );
        rec_offset_x += line01_key_widths[i] + KEY_REC_SPACING;
      }

      rec_offset_x = 0;
      for i in 0..15 {
        gui_keyboard_key(
          Rectangle::new(
            keyboard_offset.x + rec_offset_x as f32,
            keyboard_offset.y + 30.0 + KEY_REC_SPACING as f32,
            line02_key_widths[i] as f32,
            38.0,
          ),
          line02_keys[i],
        );
        rec_offset_x += line02_key_widths[i] + KEY_REC_SPACING;
      }

      rec_offset_x = 0;
      for i in 0..15 {
        gui_keyboard_key(
          Rectangle::new(
            keyboard_offset.x + rec_offset_x as f32,
            keyboard_offset.y + 30.0 + 38.0 + KEY_REC_SPACING as f32 * 2.0,
            line03_key_widths[i] as f32,
            38.0,
          ),
          line03_keys[i],
        );
        rec_offset_x += line03_key_widths[i] + KEY_REC_SPACING;
      }

      rec_offset_x = 0;
      for i in 0..14 {
        gui_keyboard_key(
          Rectangle::new(
            keyboard_offset.x + rec_offset_x as f32,
            keyboard_offset.y + 30.0 + 38.0 * 2.0 + KEY_REC_SPACING as f32 * 3.0,
            line04_key_widths[i] as f32,
            38.0,
          ),
          line04_keys[i],
        );
        rec_offset_x += line04_key_widths[i] + KEY_REC_SPACING;
      }

      rec_offset_x = 0;
      for i in 0..14 {
        gui_keyboard_key(
          Rectangle::new(
            keyboard_offset.x + rec_offset_x as f32,
            keyboard_offset.y + 30.0 + 38.0 * 3.0 + KEY_REC_SPACING as f32 * 4.0,
            line05_key_widths[i] as f32,
            38.0,
          ),
          line05_keys[i],
        );
        rec_offset_x += line05_key_widths[i] + KEY_REC_SPACING;
      }

      rec_offset_x = 0;
      for i in 0..11 {
        gui_keyboard_key(
          Rectangle::new(
            keyboard_offset.x + rec_offset_x as f32,
            keyboard_offset.y + 30.0 + 38.0 * 4.0 + KEY_REC_SPACING as f32 * 5.0,
            line06_key_widths[i] as f32,
            38.0,
          ),
          line06_keys[i],
        );
        rec_offset_x += line06_key_widths[i] + KEY_REC_SPACING;
      }
    });
  }
}

fn get_key_text(key: KeyboardKey) -> &'static str {
  match key {
    KeyboardKey::Apostrophe => "'",
    KeyboardKey::Comma => ",",
    KeyboardKey::Minus => "-",
    KeyboardKey::Period => ".",
    KeyboardKey::Slash => "/",
    KeyboardKey::Zero => "0",
    KeyboardKey::One => "1",
    KeyboardKey::Two => "2",
    KeyboardKey::Three => "3",
    KeyboardKey::Four => "4",
    KeyboardKey::Five => "5",
    KeyboardKey::Six => "6",
    KeyboardKey::Seven => "7",
    KeyboardKey::Eight => "8",
    KeyboardKey::Nine => "9",
    KeyboardKey::Semicolon => ",",
    KeyboardKey::Equal => "=",
    KeyboardKey::A => "A",
    KeyboardKey::B => "B",
    KeyboardKey::C => "C",
    KeyboardKey::D => "D",
    KeyboardKey::E => "E",
    KeyboardKey::F => "F",
    KeyboardKey::G => "G",
    KeyboardKey::H => "H",
    KeyboardKey::I => "I",
    KeyboardKey::J => "J",
    KeyboardKey::K => "K",
    KeyboardKey::L => "L",
    KeyboardKey::M => "M",
    KeyboardKey::N => "N",
    KeyboardKey::O => "O",
    KeyboardKey::P => "P",
    KeyboardKey::Q => "Q",
    KeyboardKey::R => "R",
    KeyboardKey::S => "S",
    KeyboardKey::T => "T",
    KeyboardKey::U => "U",
    KeyboardKey::V => "V",
    KeyboardKey::W => "W",
    KeyboardKey::X => "X",
    KeyboardKey::Y => "Y",
    KeyboardKey::Z => "Z",
    KeyboardKey::LeftBracket => "[",
    KeyboardKey::Backslash => "\\",
    KeyboardKey::RightBracket => "]",
    KeyboardKey::Grave => "`",
    KeyboardKey::Space => "SPACE",
    KeyboardKey::Escape => "ESC",
    KeyboardKey::Enter => "ENTER",
    KeyboardKey::Tab => "TAB",
    KeyboardKey::Backspace => "BACK",
    KeyboardKey::Insert => "INS",
    KeyboardKey::Delete => "DEL",
    KeyboardKey::Right => "RIGHT",
    KeyboardKey::Left => "LEFT",
    KeyboardKey::Down => "DOWN",
    KeyboardKey::Up => "UP",
    KeyboardKey::PageUp => "PGUP",
    KeyboardKey::PageDown => "PGDOWN",
    KeyboardKey::Home => "HOME",
    KeyboardKey::End => "END",
    KeyboardKey::CapsLock => "CAPS",
    KeyboardKey::ScrollLock => "LOCK",
    KeyboardKey::NumLock => "NUMLOCK",
    KeyboardKey::PrintScreen => "PRINTSCR",
    KeyboardKey::Pause => "PAUSE",
    KeyboardKey::F1 => "F1",
    KeyboardKey::F2 => "F2",
    KeyboardKey::F3 => "F3",
    KeyboardKey::F4 => "F4",
    KeyboardKey::F5 => "F5",
    KeyboardKey::F6 => "F6",
    KeyboardKey::F7 => "F7",
    KeyboardKey::F8 => "F8",
    KeyboardKey::F9 => "F9",
    KeyboardKey::F10 => "F10",
    KeyboardKey::F11 => "F11",
    KeyboardKey::F12 => "F12",
    KeyboardKey::LeftShift => "LSHIFT",
    KeyboardKey::LeftControl => "LCTRL",
    KeyboardKey::LeftAlt => "LALT",
    KeyboardKey::LeftSuper => "WIN",
    KeyboardKey::RightShift => "RSHIFT",
    KeyboardKey::RightControl => "RCTRL",
    KeyboardKey::RightAlt => "ALTGR",
    KeyboardKey::RightSuper => "RSUPER",
    KeyboardKey::KbMenu => "KBMENU",
    KeyboardKey::Kp0 => "KP0",
    KeyboardKey::Kp1 => "KP1",
    KeyboardKey::Kp2 => "KP2",
    KeyboardKey::Kp3 => "KP3",
    KeyboardKey::Kp4 => "KP4",
    KeyboardKey::Kp5 => "KP5",
    KeyboardKey::Kp6 => "KP6",
    KeyboardKey::Kp7 => "KP7",
    KeyboardKey::Kp8 => "KP8",
    KeyboardKey::Kp9 => "KP9",
    KeyboardKey::KpDecimal => "KPDEC",
    KeyboardKey::KpDivide => "KPDIV",
    KeyboardKey::KpMultiply => "KPMUL",
    KeyboardKey::KpSubtract => "KPSUB",
    KeyboardKey::KpAdd => "KPADD",
    KeyboardKey::KpEnter => "KPENTER",
    KeyboardKey::KpEqual => "KPEQU",
    _ => "",
  }
}

fn gui_keyboard_key(bounds: Rectangle, key: KeyboardKey) {
  if key == KeyboardKey::Null {
    bounds.draw_border_ex(2.0, LIGHTGRAY);
  } else {
    if key.is_down() {
      bounds.draw_border_ex(2.0, MAROON);
      Text::new(get_key_text(key), 10).draw(bounds.x as i32 + 4, bounds.y as i32 + 4, MAROON);
    } else {
      bounds.draw_border_ex(2.0, DARKGRAY);
      Text::new(get_key_text(key), 10).draw(bounds.x as i32 + 4, bounds.y as i32 + 4, DARKGRAY);
    }
  }

  if bounds.contains(Mouse::get_position()) {
    bounds.draw(RED.fade(0.2));
    bounds.draw_border_ex(3.0, RED);
  }
}
