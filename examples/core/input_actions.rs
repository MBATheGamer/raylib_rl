use raylib_rl::prelude::*;

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum ActionType {
  NoAction = 0,
  ActionUp,
  ActionDown,
  ActionLeft,
  ActionRight,
  ActionFire,
  MaxAction,
}

impl Default for ActionType {
  fn default() -> Self {
    Self::NoAction
  }
}

#[derive(Clone, Copy)]
struct ActionInput {
  key: KeyboardKey,
  button: GamepadButton,
}

impl Default for ActionInput {
  fn default() -> Self {
    Self {
      key: KeyboardKey::Null,
      button: GamepadButton::Unknown,
    }
  }
}

struct State {
  gamepad_index: i32,
  action_inputs: [ActionInput; ActionType::MaxAction as usize],
}

impl Default for State {
  fn default() -> Self {
    Self {
      gamepad_index: 0,
      action_inputs: [ActionInput::default(); ActionType::MaxAction as usize],
    }
  }
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input actions",
  );

  let mut action_set: i8 = 0;
  let mut state = State::default();
  state.set_actions_default();

  let mut position = Vector2::new(400.0, 200.0);
  let size = Vector2::new(40.0, 40.0);

  window.set_target_fps(60);

  while !window.should_close() {
    state.gamepad_index = 0;

    if state.is_action_down(ActionType::ActionUp) {
      position.y -= 2.0;
    }
    if state.is_action_down(ActionType::ActionDown) {
      position.y += 2.0;
    }
    if state.is_action_down(ActionType::ActionLeft) {
      position.x -= 2.0;
    }
    if state.is_action_down(ActionType::ActionRight) {
      position.x += 2.0;
    }
    if state.is_action_pressed(ActionType::ActionFire) {
      position.x = (SCREEN_WIDTH as f32 - size.x) / 2.0;
      position.y = (SCREEN_HEIGHT as f32 - size.y) / 2.0;
    }

    if KeyboardKey::Tab.is_pressed() {
      action_set = !action_set;
      if action_set == 0 {
        state.set_actions_default();
      } else {
        state.set_actions_cursor();
      }
    }

    window.draw(|| {
      window.clear_background(GRAY);

      Rectangle::new(position.x, position.y, size.x, size.y).draw(RED);

      Text::new(
        if action_set == 0 {
          "Current input set: WASD (default)"
        } else {
          "Current input set: Cursor"
        },
        20,
      )
      .draw(10, 10, WHITE);
      Text::new("Use TAB key to toggles Actions keyset", 20).draw(10, 50, GREEN);
    });
  }
}

impl State {
  fn is_action_pressed(&self, action: ActionType) -> bool {
    return action < ActionType::MaxAction
      && (self.action_inputs[action as usize].key.is_pressed()
        || Gamepad::new(self.gamepad_index)
          .is_button_pressed(self.action_inputs[action as usize].button));
  }

  fn is_action_down(&self, action: ActionType) -> bool {
    return action < ActionType::MaxAction
      && (self.action_inputs[action as usize].key.is_down()
        || Gamepad::new(self.gamepad_index)
          .is_button_down(self.action_inputs[action as usize].button));
  }

  fn set_actions_default(&mut self) {
    self.action_inputs[ActionType::ActionUp as usize].key = KeyboardKey::W;
    self.action_inputs[ActionType::ActionDown as usize].key = KeyboardKey::S;
    self.action_inputs[ActionType::ActionLeft as usize].key = KeyboardKey::A;
    self.action_inputs[ActionType::ActionRight as usize].key = KeyboardKey::D;
    self.action_inputs[ActionType::ActionFire as usize].key = KeyboardKey::Space;

    self.action_inputs[ActionType::ActionUp as usize].button = GamepadButton::LeftFaceUp;
    self.action_inputs[ActionType::ActionDown as usize].button = GamepadButton::LeftFaceDown;
    self.action_inputs[ActionType::ActionLeft as usize].button = GamepadButton::LeftFaceLeft;
    self.action_inputs[ActionType::ActionRight as usize].button = GamepadButton::LeftFaceRight;
    self.action_inputs[ActionType::ActionFire as usize].button = GamepadButton::RightFaceDown;
  }

  fn set_actions_cursor(&mut self) {
    self.action_inputs[ActionType::ActionUp as usize].key = KeyboardKey::Up;
    self.action_inputs[ActionType::ActionDown as usize].key = KeyboardKey::Down;
    self.action_inputs[ActionType::ActionLeft as usize].key = KeyboardKey::Left;
    self.action_inputs[ActionType::ActionRight as usize].key = KeyboardKey::Right;
    self.action_inputs[ActionType::ActionFire as usize].key = KeyboardKey::Space;

    self.action_inputs[ActionType::ActionUp as usize].button = GamepadButton::RightFaceUp;
    self.action_inputs[ActionType::ActionDown as usize].button = GamepadButton::RightFaceDown;
    self.action_inputs[ActionType::ActionLeft as usize].button = GamepadButton::RightFaceLeft;
    self.action_inputs[ActionType::ActionRight as usize].button = GamepadButton::RightFaceRight;
    self.action_inputs[ActionType::ActionFire as usize].button = GamepadButton::LeftFaceDown;
  }
}
