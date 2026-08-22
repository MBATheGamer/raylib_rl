use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [audio] example - sound loading",
  );

  let _audio_device = AudioDevice::new();

  let fx_wav = Sound::load("resources/sound.wav");
  let fx_ogg = Sound::load("resources/target.ogg");

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::Space.is_pressed() {
      fx_wav.play();
    }
    if KeyboardKey::Enter.is_pressed() {
      fx_ogg.play();
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("Press SPACE to PLAY the WAV sound!", 20).draw(200, 180, LIGHTGRAY);
      Text::new("Press ENTER to PLAY the OGG sound!", 20).draw(200, 220, LIGHTGRAY);
    });
  }

  // UnloadSound(fx_wav);
  // UnloadSound(fx_ogg);
}
