use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [audio] example - sound positioning",
  );

  let _audio_device = AudioDevice::new();

  let sound = Sound::load("resources/coin.wav");

  let mut camera = Camera3D::new(
    Vector3::new(0.0, 5.0, 5.0),
    Vector3::new(0.0, 0.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    60.0,
    CameraProjection::Perspective,
  );

  window.disable_cursor();

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Free);

    let th = window.get_time() as f32;

    let sphere_pos = Vector3::new(5.0 * th.cos(), 0.0, 5.0 * th.sin());

    set_sound_position(camera, &sound, sphere_pos, 1.0);

    if !sound.is_playing() {
      sound.play();
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        Grid::new(10, 2.0).draw();
        Sphere::new(sphere_pos, 0.5).draw(RED);
      });
    });
  }
}

fn set_sound_position(listener: Camera3D, sound: &Sound, position: Vector3, max_dist: f32) {
  let direction = position - listener.position;
  let distance = direction.length();

  let mut attenuation = 1.0 / (1.0 + (distance / max_dist));
  attenuation = attenuation.clamp(0.0, 1.0);

  let normalized_direction = direction.normalize();
  let forward = (listener.target - listener.position).normalize();
  let right = listener.up.cross_product(forward).normalize();

  let dot_product = forward.dot_product(normalized_direction);
  if dot_product < 0.0 {
    attenuation *= 1.0 + dot_product * 0.5;
  }

  let pan = 0.5 + 0.5 * normalized_direction.dot_product(right);

  sound.set_volume(attenuation);
  sound.set_pan(pan);
}
