/*******************************************************************************************
*
*   raylib [audio] example - module playing
*
*   Example complexity rating: [★☆☆☆] 1/4
*
*   Example originally created with raylib 1.5, last time updated with raylib 3.5
*
*   Example licensed under an unmodified zlib/libpng license, which is an OSI-certified,
*   BSD-like license that allows static linking with closed source software
*
*   Copyright (c) 2016-2025 Ramon Santamaria (@raysan5)
*
********************************************************************************************/

use raylib_rl::prelude::*;

const MAX_CIRCLES: usize = 64;

#[derive(Clone, Copy)]
struct CircleWave {
  position: Vector2,
  radius: f32,
  alpha: f32,
  speed: f32,
  color: Color,
}

impl Default for CircleWave {
  fn default() -> Self {
    Self {
      position: Vector2::zero(),
      radius: 0.0,
      alpha: 0.0,
      speed: 0.0,
      color: BLACK,
    }
  }
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [audio] example - module playing",
  );
  window.set_config_flags(&[ConfigFlags::MSAA4xHint]);

  let _audio_device = AudioDevice::new();

  let colors = [
    ORANGE, RED, GOLD, LIME, BLUE, VIOLET, BROWN, LIGHTGRAY, PINK, YELLOW, GREEN, SKYBLUE, PURPLE,
    BEIGE,
  ];

  let mut circles = [CircleWave::default(); MAX_CIRCLES];

  for i in (0..MAX_CIRCLES).rev() {
    circles[i].alpha = 0.0;
    circles[i].radius = Random::get_value(10, 40) as f32;
    circles[i].position.x = Random::get_value(
      circles[i].radius as i32,
      SCREEN_WIDTH - circles[i].radius as i32,
    ) as f32;
    circles[i].position.y = Random::get_value(
      circles[i].radius as i32,
      SCREEN_HEIGHT - circles[i].radius as i32,
    ) as f32;
    circles[i].speed = Random::get_value(1, 100) as f32 / 2000.0;
    circles[i].color = colors[Random::get_value(0, 13) as usize];
  }

  // Music music = LoadMusicStream("resources/mini1111.xm");
  let mut music = Music::load("resources/mini1111.xm");
  music.looping = false;
  let mut pitch = 1.0;

  music.play();

  let mut time_played;
  let mut pause = false;

  window.set_target_fps(60);

  while !window.should_close() {
    music.update();

    if KeyboardKey::Space.is_pressed() {
      music.stop();
      music.play();
      pause = false;
    }

    if KeyboardKey::P.is_pressed() {
      pause = !pause;

      if pause {
        music.pause();
      } else {
        music.resume();
      }
    }

    if KeyboardKey::Down.is_down() {
      pitch -= 0.01;
    } else if KeyboardKey::Up.is_down() {
      pitch += 0.01;
    }

    music.set_pitch(pitch);

    time_played = music.get_time_played() / music.get_time_length() * (SCREEN_WIDTH as f32 - 40.0);

    for i in (0..MAX_CIRCLES).rev() {
      if pause {
        break;
      }

      circles[i].alpha += circles[i].speed;
      circles[i].radius += circles[i].speed * 10.0;

      if circles[i].alpha > 1.0 {
        circles[i].speed *= -1.0;
      }

      if circles[i].alpha <= 0.0 {
        circles[i].alpha = 0.0;
        circles[i].radius = Random::get_value(10, 40) as f32;
        circles[i].position.x = Random::get_value(
          circles[i].radius as i32,
          SCREEN_WIDTH - circles[i].radius as i32,
        ) as f32;
        circles[i].position.y = Random::get_value(
          circles[i].radius as i32,
          SCREEN_HEIGHT - circles[i].radius as i32,
        ) as f32;
        circles[i].color = colors[Random::get_value(0, 13) as usize];
        circles[i].speed = Random::get_value(1, 100) as f32 / 2000.0;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      for i in (0..MAX_CIRCLES).rev() {
        Circle::new(circles[i].position, circles[i].radius)
          .draw(circles[i].color.fade(circles[i].alpha));
      }

      Rectangle::new(
        20.0,
        SCREEN_HEIGHT as f32 - 20.0 - 12.0,
        SCREEN_WIDTH as f32 - 40.0,
        12.0,
      )
      .draw(LIGHTGRAY);
      Rectangle::new(20.0, SCREEN_HEIGHT as f32 - 20.0 - 12.0, time_played, 12.0).draw(MAROON);
      Rectangle::new(
        20.0,
        SCREEN_HEIGHT as f32 - 20.0 - 12.0,
        SCREEN_WIDTH as f32 - 40.0,
        12.0,
      )
      .draw_border(GRAY);

      Rectangle::new(20.0, 20.0, 425.0, 145.0).draw(WHITE);
      Rectangle::new(20.0, 20.0, 425.0, 145.0).draw_border(GRAY);
      Text::new("PRESS SPACE TO RESTART MUSIC", 20).draw(40, 40, BLACK);
      Text::new("PRESS P TO PAUSE/RESUME", 20).draw(40, 70, BLACK);
      Text::new("PRESS UP/DOWN TO CHANGE SPEED", 20).draw(40, 100, BLACK);
      Text::new(&format!("SPEED: {}", pitch), 20).draw(40, 130, MAROON);
    });
  }

  // UnloadMusicStream(music);

  // CloseAudioDevice();

  // CloseWindow();
}
