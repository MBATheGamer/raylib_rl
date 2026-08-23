use raylib_rl::prelude::*;

const MAX_SOUNDS: usize = 10;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [audio] example - sound multi",
  );

  let _audio_device = AudioDevice::new();

  let mut sound_array: Vec<Sound> = vec![];
  sound_array.push(Sound::load("resources/sound.wav"));

  for _ in 1..MAX_SOUNDS {
    sound_array.push(sound_array[0].load_alias());
  }

  let mut current_sound = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::Space.is_pressed() {
      sound_array[current_sound].play();
      current_sound += 1;

      if current_sound >= MAX_SOUNDS {
        current_sound = 0;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("Press SPACE to PLAY a WAV sound!", 20).draw(200, 180, LIGHTGRAY);
    });
  }
}
