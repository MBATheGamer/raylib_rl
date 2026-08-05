use raylib_rl::prelude::*;

enum GameScreen {
  Logo = 0,
  Title,
  Gameplay,
  Ending,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - basic screen manager",
  );

  let mut current_screen = GameScreen::Logo;

  let mut frames_counter = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    match current_screen {
      GameScreen::Logo => {
        frames_counter += 1;

        if frames_counter > 120 {
          current_screen = GameScreen::Title;
        }
      }
      GameScreen::Title => {
        if KeyboardKey::Enter.is_pressed() || Gesture::Tap.is_detected() {
          current_screen = GameScreen::Gameplay;
        }
      }
      GameScreen::Gameplay => {
        if KeyboardKey::Enter.is_pressed() || Gesture::Tap.is_detected() {
          current_screen = GameScreen::Ending;
        }
      }
      GameScreen::Ending => {
        if KeyboardKey::Enter.is_pressed() || Gesture::Tap.is_detected() {
          current_screen = GameScreen::Title;
        }
      }
    }
    window.draw(|| {
      window.clear_background(RAYWHITE);

      match current_screen {
        GameScreen::Logo => {
          Text::new("LOGO SCREEN", 40).draw(20, 20, LIGHTGRAY);
          Text::new("WAIT for 2 SECONDS...", 20).draw(290, 220, GRAY);
        }
        GameScreen::Title => {
          Rectangle::new(0.0, 0.0, SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32).draw(GREEN);
          Text::new("TITLE SCREEN", 40).draw(20, 20, DARKGREEN);
          Text::new("PRESS ENTER or TAP to JUMP to GAMEPLAY SCREEN", 20).draw(120, 220, DARKGREEN);
        }
        GameScreen::Gameplay => {
          Rectangle::new(0.0, 0.0, SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32).draw(PURPLE);
          Text::new("GAMEPLAY SCREEN", 40).draw(20, 20, MAROON);
          Text::new("PRESS ENTER or TAP to JUMP to ENDING SCREEN", 20).draw(130, 220, MAROON);
        }
        GameScreen::Ending => {
          Rectangle::new(0.0, 0.0, SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32).draw(BLUE);
          Text::new("ENDING SCREEN", 40).draw(20, 20, DARKBLUE);
          Text::new("PRESS ENTER or TAP to RETURN to TITLE SCREEN", 20).draw(120, 220, DARKBLUE);
        }
      }
    });
  }
}
