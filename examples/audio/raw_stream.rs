use std::f32::consts::PI;

use raylib_rl::prelude::*;

const BUFFER_SIZE: i32 = 4096;
const SAMPLE_RATE: i32 = 44100;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [audio] example - raw stream",
  );

  let _audio_device = AudioDevice::new();

  AudioStream::set_buffer_default_size(BUFFER_SIZE);

  let mut buffer = [0.0; BUFFER_SIZE as usize];

  let stream = AudioStream::load(SAMPLE_RATE as u32, 32, 1);
  let mut pan = 0.0;
  stream.set_pan(pan);
  stream.play();

  let mut sine_frequency = 440;
  let mut new_sine_frequency = 440;
  let mut sine_index = 0;
  let mut sine_start_time = 0.0f64;

  window.set_target_fps(30);

  while !window.should_close() {
    if KeyboardKey::Up.is_down() {
      new_sine_frequency += 10;
      if new_sine_frequency > 12500 {
        new_sine_frequency = 12500;
      }
    }

    if KeyboardKey::Down.is_down() {
      new_sine_frequency -= 10;
      if new_sine_frequency < 20 {
        new_sine_frequency = 20;
      }
    }

    if KeyboardKey::Left.is_down() {
      pan -= 0.01;
      if pan < -1.0 {
        pan = -1.0;
      }
      stream.set_pan(pan);
    }

    if KeyboardKey::Right.is_down() {
      pan += 0.01;
      if pan > 1.0 {
        pan = 1.0;
      }
      stream.set_pan(pan);
    }

    if stream.is_processed() {
      for i in 0..BUFFER_SIZE as usize {
        let wavelength = SAMPLE_RATE / sine_frequency;
        buffer[i] = (2.0 * PI * sine_index as f32 / wavelength as f32).sin();
        sine_index += 1;

        if sine_index >= wavelength {
          sine_frequency = new_sine_frequency;
          sine_index = 0;
          sine_start_time = window.get_time();
        }
      }

      stream.update(&buffer, BUFFER_SIZE);
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new(&format!("sine frequency: {}", sine_frequency), 20).draw(
        SCREEN_WIDTH - 220,
        10,
        RED,
      );
      Text::new(&format!("pan: {:.2}", pan), 20).draw(SCREEN_WIDTH - 220, 30, RED);
      Text::new("Up/down to change frequency", 20).draw(10, 10, DARKGRAY);
      Text::new("Left/right to pan", 20).draw(10, 30, DARKGRAY);

      let window_start = ((window.get_time() - sine_start_time) * SAMPLE_RATE as f64) as i32;
      let window_size = (0.1 * SAMPLE_RATE as f32) as i32;
      let wavelength = SAMPLE_RATE / sine_frequency;

      for i in 0..SCREEN_WIDTH {
        let t0 = window_start + i * window_size / SCREEN_WIDTH;
        let t1 = window_start + (i + 1) * window_size / SCREEN_WIDTH;
        let start_pos = Vector2::new(
          i as f32,
          250.0 + 50.0 * (2.0 * PI * t0 as f32 / wavelength as f32).sin(),
        );
        let end_pos = Vector2::new(
          i as f32 + 1.0,
          250.0 + 50.0 * (2.0 * PI * t1 as f32 / wavelength as f32).sin(),
        );
        Line::new(start_pos, end_pos).draw(RED);
      }
    });
  }
}
