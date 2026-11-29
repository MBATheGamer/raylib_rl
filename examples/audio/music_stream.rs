use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [audio] example - music stream",
  );

  let _audio_device = AudioDevice::new();

  let music = Music::load("resources/country.mp3");

  music.play();

  let mut pause = false;

  let mut pan = 0.0;
  music.set_pan(pan);

  let mut volume = 0.8;
  music.set_volume(volume);

  window.set_target_fps(30);

  while !window.should_close() {
    music.update();

    if KeyboardKey::Space.is_pressed() {
      music.stop();
      music.play();
    }

    if KeyboardKey::P.is_pressed() {
      pause = !pause;

      if pause {
        music.pause();
      } else {
        music.resume();
      }
    }

    if KeyboardKey::Left.is_down() {
      pan -= 0.05;
      if pan < -1.0 {
        pan = -1.0;
      }
      music.set_pan(pan);
    } else if KeyboardKey::Right.is_down() {
      pan += 0.05;
      if pan > 1.0 {
        pan = 1.0;
      }
      music.set_pan(pan);
    }

    if KeyboardKey::Down.is_down() {
      volume -= 0.05;
      if volume < 0.0 {
        volume = 0.0;
      }
      music.set_volume(volume);
    } else if KeyboardKey::Up.is_down() {
      volume += 0.05;
      if volume > 1.0 {
        volume = 1.0;
      }
      music.set_volume(volume);
    }

    let mut time_played = music.get_time_played() / music.get_time_length();

    if time_played > 1.0 {
      time_played = 1.0;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("MUSIC SHOULD BE PLAYING!", 20).draw(255, 150, LIGHTGRAY);

      Text::new("LEFT-RIGHT for PAN CONTROL", 10).draw(320, 74, DARKBLUE);
      Rectangle::new(300.0, 100.0, 200.0, 12.0).draw(LIGHTGRAY);
      Rectangle::new(300.0, 100.0, 200.0, 12.0).draw_outline(GRAY);
      Rectangle::new(300.0 + (pan + 1.0) / 2.0 * 200.0 - 5.0, 92.0, 10.0, 28.0).draw(DARKGRAY);

      Rectangle::new(200.0, 200.0, 400.0, 12.0).draw(LIGHTGRAY);
      Rectangle::new(200.0, 200.0, time_played * 400.0, 12.0).draw(MAROON);
      Rectangle::new(200.0, 200.0, 400.0, 12.0).draw_outline(GRAY);

      Text::new("PRESS SPACE TO RESTART MUSIC", 20).draw(215, 250, LIGHTGRAY);
      Text::new("PRESS P TO PAUSE/RESUME MUSIC", 20).draw(208, 280, LIGHTGRAY);

      Text::new("UP-DOWN for VOLUME CONTROL", 10).draw(320, 334, DARKGREEN);
      Rectangle::new(300.0, 360.0, 200.0, 12.0).draw(LIGHTGRAY);
      Rectangle::new(300.0, 360.0, 200.0, 12.0).draw_outline(GRAY);
      Rectangle::new(300.0 + volume * 200.0 - 5.0, 352.0, 10.0, 28.0).draw(DARKGRAY);
    });
  }
}
