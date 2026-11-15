use raylib_rl::prelude::*;

const GRAVITY: f32 = 400.0;
const PLAYER_JUMP_SPD: f32 = 350.0;
const PLAYER_HOR_SPD: f32 = 200.0;

const MAX_ENVIRONMENT_ELEMENTS: usize = 5;

struct Player {
  position: Vector2,
  speed: f32,
  can_jump: bool,
}

struct EnvElement {
  rect: Rectangle,
  blocking: bool,
  color: Color,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - automation events",
  );

  let mut player = Player {
    position: Vector2::new(400.0, 280.0),
    speed: 0.0,
    can_jump: false,
  };

  let env_elements: Vec<EnvElement> = vec![
    EnvElement {
      rect: Rectangle::new(0.0, 0.0, 1000.0, 400.0),
      blocking: false,
      color: LIGHTGRAY,
    },
    EnvElement {
      rect: Rectangle::new(0.0, 400.0, 1000.0, 200.0),
      blocking: true,
      color: GRAY,
    },
    EnvElement {
      rect: Rectangle::new(300.0, 200.0, 400.0, 10.0),
      blocking: true,
      color: GRAY,
    },
    EnvElement {
      rect: Rectangle::new(250.0, 300.0, 100.0, 10.0),
      blocking: true,
      color: GRAY,
    },
    EnvElement {
      rect: Rectangle::new(650.0, 300.0, 100.0, 10.0),
      blocking: true,
      color: GRAY,
    },
  ];

  let mut camera = Camera2D {
    target: player.position,
    offset: Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0),
    rotation: 0.0,
    zoom: 1.0,
  };

  let mut automation_event_list = AutomationEventList::load("");
  automation_event_list.set();
  let mut event_recording = false;
  let mut event_playing = false;

  let mut frame_counter: u32 = 0;
  let mut play_frame_counter: u32 = 0;
  let mut current_play_frame: u32 = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    let delta_time = 0.015;

    if window.is_file_dropped() {
      let dropped_files = window.load_dropped_files();

      if dropped_files[0].is_file_extension(".txt;.rae") {
        automation_event_list = AutomationEventList::load(&dropped_files[0]);

        event_recording = false;

        event_playing = true;
        play_frame_counter = 0;
        current_play_frame = 0;

        player.position = Vector2::new(400.0, 280.0);
        player.speed = 0.0;
        player.can_jump = false;

        camera.target = player.position;
        camera.offset = Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0);
        camera.rotation = 0.0;
        camera.zoom = 1.0;
      }
    }

    if KeyboardKey::Left.is_down() {
      player.position.x -= PLAYER_HOR_SPD * delta_time;
    }
    if KeyboardKey::Right.is_down() {
      player.position.x += PLAYER_HOR_SPD * delta_time;
    }
    if KeyboardKey::Space.is_down() && player.can_jump {
      player.speed = -PLAYER_JUMP_SPD;
      player.can_jump = false;
    }

    let mut hit_obstacle = false;
    for i in 0..MAX_ENVIRONMENT_ELEMENTS {
      let element = &env_elements[i];
      let p = &mut player.position;
      if element.blocking
        && element.rect.x <= p.x
        && element.rect.x + element.rect.width >= p.x
        && element.rect.y >= p.y
        && element.rect.y <= p.y + player.speed * delta_time
      {
        hit_obstacle = true;
        player.speed = 0.0;
        p.y = element.rect.y;
      }
    }

    if !hit_obstacle {
      player.position.y += player.speed * delta_time;
      player.speed += GRAVITY * delta_time;
      player.can_jump = false;
    } else {
      player.can_jump = true;
    }

    if KeyboardKey::R.is_pressed() {
      player.position = Vector2::new(400.0, 280.0);
      player.speed = 0.0;
      player.can_jump = false;

      camera.target = player.position;
      camera.offset = Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0);
      camera.rotation = 0.0;
      camera.zoom = 1.0;
    }

    if event_playing {
      let mut automation_event = automation_event_list[current_play_frame as usize];
      while play_frame_counter == automation_event.frame() {
        automation_event.play();
        current_play_frame += 1;

        if current_play_frame == automation_event_list.count() {
          event_playing = false;
          current_play_frame = 0;
          play_frame_counter = 0;

          println!("[INFO] FINISH PLAYING!");
          break;
        }

        automation_event = automation_event_list[current_play_frame as usize];
      }

      play_frame_counter += 1;
    }

    camera.target = player.position;
    camera.offset = Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0);
    let mut min_x = 1000.0;
    let mut min_y = 1000.0;
    let mut max_x = -1000.0;
    let mut max_y = -1000.0;

    camera.zoom += Mouse::get_wheel_move() * 0.05;
    if camera.zoom > 3.0 {
      camera.zoom = 3.0;
    } else if camera.zoom < 0.25 {
      camera.zoom = 0.25;
    }

    for i in 0..MAX_ENVIRONMENT_ELEMENTS {
      let element = &env_elements[i];
      min_x = element.rect.x.min(min_x);
      max_x = (element.rect.x + element.rect.width).max(max_x);
      min_y = element.rect.y.min(min_y);
      max_y = (element.rect.y + element.rect.height).max(max_y);
    }

    let max = camera.get_world_to_screen(Vector2::new(max_x, max_y));
    let min = camera.get_world_to_screen(Vector2::new(min_x, min_y));

    if max.x < SCREEN_WIDTH as f32 {
      camera.offset.x = SCREEN_WIDTH as f32 - (max.x - SCREEN_WIDTH as f32 / 2.0);
    }
    if max.y < SCREEN_HEIGHT as f32 {
      camera.offset.y = SCREEN_HEIGHT as f32 - (max.y - SCREEN_HEIGHT as f32 / 2.0);
    }
    if min.x > 0.0 {
      camera.offset.x = SCREEN_WIDTH as f32 / 2.0 - min.x;
    }
    if min.y > 0.0 {
      camera.offset.y = SCREEN_HEIGHT as f32 / 2.0 - min.y;
    }

    if KeyboardKey::S.is_pressed() {
      if !event_playing {
        if event_recording {
          AutomationEvent::stop_recording();
          event_recording = false;

          automation_event_list.export("automation.rae");

          println!("[INFO] RECORDED FRAMES: {}", automation_event_list.count());
        } else {
          AutomationEvent::set_base_frame(180);
          AutomationEvent::start_recording();
          event_recording = true;
        }
      }
    } else if KeyboardKey::A.is_pressed() {
      if !event_recording && automation_event_list.count() > 0 {
        event_playing = true;
        play_frame_counter = 0;
        current_play_frame = 0;

        player.position = Vector2::new(400.0, 280.0);
        player.speed = 0.0;
        player.can_jump = false;

        camera.target = player.position;
        camera.offset = Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0);
        camera.rotation = 0.0;
        camera.zoom = 1.0;
      }
    }

    if event_recording || event_playing {
      frame_counter += 1;
    } else {
      frame_counter = 0;
    }

    window.draw(|| {
      window.clear_background(LIGHTGRAY);

      camera.draw_mode(|| {
        for i in 0..MAX_ENVIRONMENT_ELEMENTS {
          env_elements[i].rect.draw(env_elements[i].color);
        }

        Rectangle::new(
          player.position.x - 20.0,
          player.position.y - 40.0,
          40.0,
          40.0,
        )
        .draw(RED);
      });

      Rectangle::new(10.0, 10.0, 290.0, 145.0).draw(SKYBLUE.fade(0.5));
      Rectangle::new(10.0, 10.0, 290.0, 145.0).draw_border(BLUE.fade(0.8));

      Text::new("Controls:", 10).draw(20, 20, BLACK);
      Text::new("- RIGHT | LEFT: Player movement", 10).draw(30, 40, DARKGRAY);
      Text::new("- SPACE: Player jump", 10).draw(30, 60, DARKGRAY);
      Text::new("- R: Reset game state", 10).draw(30, 80, DARKGRAY);

      Text::new("- S: START/STOP RECORDING INPUT EVENTS", 10).draw(30, 110, BLACK);
      Text::new("- A: REPLAY LAST RECORDED INPUT EVENTS", 10).draw(30, 130, BLACK);

      if event_recording {
        Rectangle::new(10.0, 160.0, 290.0, 30.0).draw(RED.fade(0.3));
        Rectangle::new(10.0, 160.0, 290.0, 30.0).draw_border(MAROON.fade(0.8));
        Circle::new(Vector2::new(30.0, 175.0), 10.0).draw(MAROON);

        if (frame_counter / 15) % 2 == 1 {
          Text::new(
            &format!("RECORDING EVENTS... [{}]", automation_event_list.count()),
            10,
          )
          .draw(50, 170, MAROON);
        }
      } else if event_playing {
        Rectangle::new(10.0, 160.0, 290.0, 30.0).draw(LIME.fade(0.3));
        Rectangle::new(10.0, 160.0, 290.0, 30.0).draw_border(DARKGREEN.fade(0.8));
        Triangle::new(
          Vector2::new(20.0, 155.0 + 10.0),
          Vector2::new(20.0, 155.0 + 30.0),
          Vector2::new(40.0, 155.0 + 20.0),
        )
        .draw(DARKGREEN);

        if (frame_counter / 15) % 2 == 1 {
          Text::new(
            &format!("PLAYING RECORDED EVENTS... [{}]", current_play_frame),
            10,
          )
          .draw(50, 170, DARKGREEN);
        }
      }
    });
  }
}
