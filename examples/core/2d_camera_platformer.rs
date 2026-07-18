use raylib_rl::prelude::*;

const G: f32 = 400.0;
const PLAYER_JUMP_SPD: f32 = 350.0;
const PLAYER_HOR_SPD: f32 = 200.0;

struct Player {
  position: Vector2,
  speed: f32,
  can_jump: bool,
}

struct EnvItem {
  rect: Rectangle,
  blocking: bool,
  color: Color,
}

struct CameraUpdater {
  pub camera: Camera2D,
  pub player: Player,
  pub env_items: Vec<EnvItem>,
  pub delta_time: f32,
  pub width: i32,
  pub height: i32,
  pub evening_out: bool,
  pub evening_out_target: f32,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - 2d camera platformer",
  );

  let mut camera_updater = CameraUpdater::new(
    Camera2D {
      target: Vector2 { x: 400.0, y: 280.0 },
      offset: Vector2 {
        x: SCREEN_WIDTH as f32 / 2.0,
        y: SCREEN_HEIGHT as f32 / 2.0,
      },
      rotation: 0.0,
      zoom: 1.0,
    },
    Player {
      position: Vector2 { x: 400.0, y: 280.0 },
      speed: 0.0,
      can_jump: false,
    },
    vec![
      EnvItem {
        rect: Rectangle::new(0.0, 0.0, 1000.0, 400.0),
        blocking: false,
        color: LIGHTGRAY,
      },
      EnvItem {
        rect: Rectangle::new(0.0, 400.0, 1000.0, 200.0),
        blocking: true,
        color: GRAY,
      },
      EnvItem {
        rect: Rectangle::new(300.0, 200.0, 400.0, 10.0),
        blocking: true,
        color: GRAY,
      },
      EnvItem {
        rect: Rectangle::new(250.0, 300.0, 100.0, 10.0),
        blocking: true,
        color: GRAY,
      },
      EnvItem {
        rect: Rectangle::new(650.0, 300.0, 100.0, 10.0),
        blocking: true,
        color: GRAY,
      },
    ],
    0.0,
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
  );

  let mut camera_option = 0;

  let camera_descriptions: Vec<&str> = vec![
    "Follow player center",
    "Follow player center, but clamp to map edges",
    "Follow player center; smoothed",
    "Follow player center horizontally; update player center vertically after landing",
    "Player push camera on getting too close to screen edge",
  ];

  window.set_target_fps(60);

  while !window.should_close() {
    camera_updater.delta_time = window.get_frame_time();

    camera_updater
      .player
      .update(&camera_updater.env_items, camera_updater.delta_time);

    camera_updater.camera.zoom += Mouse::get_wheel_move() as f32 * 0.05;

    if camera_updater.camera.zoom > 3.0 {
      camera_updater.camera.zoom = 3.0;
    } else if camera_updater.camera.zoom < 0.25 {
      camera_updater.camera.zoom = 0.25;
    }

    if KeyboardKey::R.is_pressed() {
      camera_updater.camera.zoom = 1.0;
      camera_updater.player.position = Vector2 { x: 400.0, y: 280.0 };
    }

    if KeyboardKey::C.is_pressed() {
      camera_option = (camera_option + 1) % 5;
    }

    match camera_option {
      0 => camera_updater.center(),
      1 => camera_updater.center_inside_map(),
      2 => camera_updater.center_smooth_follow(),
      3 => camera_updater.even_out_on_landing(),
      4 => camera_updater.player_bounds_push(),
      _ => {}
    }

    window.prepare();

    window.clear_background(LIGHTGRAY);

    camera_updater.camera.draw_mode(|| {
      for i in 0..camera_updater.env_items.len() {
        camera_updater.env_items[i]
          .rect
          .draw(camera_updater.env_items[i].color);
      }

      let player_rect = Rectangle::new(
        camera_updater.player.position.x - 20.0,
        camera_updater.player.position.y - 40.0,
        40.0,
        40.0,
      );
      player_rect.draw(RED);

      Circle::with_all(camera_updater.player.position, 5.0, GOLD).draw();
    });

    Text::with_all("Controls:", Vector2::new(20.0, 20.0), 10, BLACK).draw();
    Text::with_all(
      "- Right/Left to move",
      Vector2::new(40.0, 40.0),
      10,
      DARKGRAY,
    )
    .draw();
    Text::with_all("- Space to jump", Vector2::new(40.0, 60.0), 10, DARKGRAY).draw();
    Text::with_all(
      "- Mouse Wheel to Zoom in-out",
      Vector2::new(40.0, 80.0),
      10,
      DARKGRAY,
    )
    .draw();

    Text::with_all("- R to reset zoom", Vector2::new(40.0, 100.0), 10, DARKGRAY).draw();
    Text::with_all(
      "- C to change camera mode",
      Vector2::new(40.0, 120.0),
      10,
      DARKGRAY,
    )
    .draw();
    Text::with_all("Current camera mode:", Vector2::new(20.0, 140.0), 10, BLACK).draw();
    Text::with_all(
      camera_descriptions[camera_option],
      Vector2::new(40.0, 160.0),
      10,
      DARKGRAY,
    )
    .draw();

    window.display();
  }
}

impl Player {
  fn update(&mut self, env_items: &Vec<EnvItem>, delta: f32) {
    if KeyboardKey::Left.is_down() {
      self.position.x -= PLAYER_HOR_SPD * delta;
    }
    if KeyboardKey::Right.is_down() {
      self.position.x += PLAYER_HOR_SPD * delta;
    }
    if KeyboardKey::Space.is_down() && self.can_jump {
      self.speed = -PLAYER_JUMP_SPD;
      self.can_jump = false;
    }

    let mut hit_obstacle = false;
    for i in 0..env_items.len() {
      let ei = &env_items[i];
      if ei.blocking
        && ei.rect.x <= self.position.x
        && ei.rect.x + ei.rect.width >= self.position.x
        && ei.rect.y >= self.position.y
        && ei.rect.y <= self.position.y + self.speed * delta
      {
        hit_obstacle = true;
        self.speed = 0.0;
        self.position.y = ei.rect.y;
        break;
      }
    }

    if !hit_obstacle {
      self.position.y += self.speed * delta;
      self.speed += G * delta;
      self.can_jump = false;
    } else {
      self.can_jump = true;
    }
  }
}

impl CameraUpdater {
  fn new(
    camera: Camera2D,
    player: Player,
    env_items: Vec<EnvItem>,
    delta_time: f32,
    width: i32,
    height: i32,
  ) -> Self {
    return Self {
      camera,
      player,
      env_items,
      delta_time,
      width,
      height,
      evening_out: false,
      evening_out_target: 0.0,
    };
  }

  fn center(&mut self) {
    self.camera.offset = Vector2 {
      x: self.width as f32 / 2.0,
      y: self.height as f32 / 2.0,
    };
    self.camera.target = self.player.position;
  }

  fn center_inside_map(&mut self) {
    self.camera.target = self.player.position;
    self.camera.offset = Vector2 {
      x: self.width as f32 / 2.0,
      y: self.height as f32 / 2.0,
    };
    let mut min_x = 1000.0;
    let mut min_y = 1000.0;
    let mut max_x = -1000.0;
    let mut max_y = -1000.0;

    for i in 0..self.env_items.len() {
      let ei = &self.env_items[i];
      min_x = ei.rect.x.min(min_x);
      max_x = (ei.rect.x + ei.rect.width).max(max_x);
      min_y = ei.rect.y.min(min_y);
      max_y = (ei.rect.y + ei.rect.height).max(max_y);
    }

    let max = self.camera.get_world_to_screen(Vector2::new(max_x, max_y));
    let min = self.camera.get_world_to_screen(Vector2::new(min_x, min_y));

    if max.x < self.width as f32 {
      self.camera.offset.x = self.width as f32 - (max.x - self.width as f32 / 2.0) as f32;
    }
    if max.y < self.height as f32 {
      self.camera.offset.y = self.height as f32 - (max.y - self.height as f32 / 2.0);
    }
    if min.x > 0.0 {
      self.camera.offset.x = self.width as f32 / 2.0 - min.x;
    }
    if min.y > 0.0 {
      self.camera.offset.y = self.height as f32 / 2.0 - min.y;
    }
  }

  fn center_smooth_follow(&mut self) {
    static MIN_SPEED: f32 = 30.0;
    static MIN_EFFECT_LENGTH: f32 = 10.0;
    static FRACTION_SPEED: f32 = 0.8;

    self.camera.offset = Vector2 {
      x: self.width as f32 / 2.0,
      y: self.height as f32 / 2.0,
    };
    let diff = self.player.position - self.camera.target;
    let length = diff.length();

    if length > MIN_EFFECT_LENGTH {
      let speed = (FRACTION_SPEED * length).max(MIN_SPEED);
      self.camera.target = self.camera.target + diff * (speed * self.delta_time / length);
    }
  }

  fn even_out_on_landing(&mut self) {
    const EVEN_OUT_SPEED: f32 = 700.0;

    self.camera.offset = Vector2 {
      x: self.width as f32 / 2.0,
      y: self.height as f32 / 2.0,
    };
    self.camera.target.x = self.player.position.x;

    if self.evening_out {
      if self.evening_out_target > self.camera.target.y {
        self.camera.target.y += EVEN_OUT_SPEED * self.delta_time;

        if self.camera.target.y > self.evening_out_target {
          self.camera.target.y = self.evening_out_target;
          self.evening_out = false;
        }
      } else {
        self.camera.target.y -= EVEN_OUT_SPEED * self.delta_time;

        if self.camera.target.y < self.evening_out_target {
          self.camera.target.y = self.evening_out_target;
          self.evening_out = false;
        }
      }
    } else {
      if self.player.can_jump
        && self.player.speed == 0.0
        && self.player.position.y != self.camera.target.y
      {
        self.evening_out = true;
        self.evening_out_target = self.player.position.y;
      }
    }
  }

  fn player_bounds_push(&mut self) {
    const BBOX: Vector2 = Vector2 { x: 0.2, y: 0.2 };

    let bbox_world_min = self.camera.get_screen_to_world(Vector2 {
      x: (1.0 - BBOX.x) * 0.5 * self.width as f32,
      y: (1.0 - BBOX.y) * 0.5 * self.height as f32,
    });
    let bbox_world_max = self.camera.get_screen_to_world(Vector2 {
      x: (1.0 + BBOX.x) * 0.5 * self.width as f32,
      y: (1.0 + BBOX.y) * 0.5 * self.height as f32,
    });
    self.camera.offset = Vector2 {
      x: (1.0 - BBOX.x) * 0.5 * self.width as f32,
      y: (1.0 - BBOX.y) * 0.5 * self.height as f32,
    };

    if self.player.position.x < bbox_world_min.x {
      self.camera.target.x = self.player.position.x;
    }
    if self.player.position.y < bbox_world_min.y {
      self.camera.target.y = self.player.position.y;
    }
    if self.player.position.x > bbox_world_max.x {
      self.camera.target.x = bbox_world_min.x + (self.player.position.x - bbox_world_max.x);
    }
    if self.player.position.y > bbox_world_max.y {
      self.camera.target.y = bbox_world_min.y + (self.player.position.y - bbox_world_max.y);
    }
  }
}
