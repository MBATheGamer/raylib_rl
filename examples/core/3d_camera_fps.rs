use std::f32::consts::PI;

use raylib_rl::prelude::*;

const GRAVITY: f32 = 32.0;
const MAX_SPEED: f32 = 20.0;
const CROUCH_SPEED: f32 = 5.0;
const JUMP_FORCE: f32 = 12.0;
const MAX_ACCEL: f32 = 150.0;

const FRICTION: f32 = 0.86;

const AIR_DRAG: f32 = 0.98;

const CONTROL: f32 = 15.0;
const CROUCH_HEIGHT: f32 = 0.0;
const STAND_HEIGHT: f32 = 1.0;
const BOTTOM_HEIGHT: f32 = 0.5;

const NORMALIZE_INPUT: bool = false;

struct Body {
  position: Vector3,
  velocity: Vector3,
  dir: Vector3,
  is_grounded: bool,
}

const SENSITIVITY: Vector2 = Vector2::new(0.001, 0.001);

struct State {
  player: Body,
  look_rotation: Vector2,
  head_timer: f32,
  walk_lerp: f32,
  head_lerp: f32,
  lean: Vector2,
}

impl State {
  pub fn initialize() -> Self {
    return Self {
      player: Body {
        position: Vector3::new(0.0, 0.0, 0.0),
        velocity: Vector3::new(0.0, 0.0, 0.0),
        dir: Vector3::new(0.0, 0.0, 0.0),
        is_grounded: false,
      },
      look_rotation: Vector2::zero(),
      head_timer: 0.0,
      walk_lerp: 0.0,
      head_lerp: STAND_HEIGHT,
      lean: Vector2::zero(),
    };
  }
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - 3d camera fps",
  );

  let mut state = State::initialize();

  let mut camera = Camera3D::new(
    Vector3::new(
      state.player.position.x,
      state.player.position.y + (BOTTOM_HEIGHT + state.head_lerp),
      state.player.position.z,
    ),
    Vector3::zero(),
    Vector3::zero(),
    60.0,
    CameraProjection::Perspective,
  );

  state.update_camera_fps(&mut camera);

  window.disable_cursor();

  window.set_target_fps(60);

  while !window.should_close() {
    let mouse_delta = Mouse::get_delta();
    state.look_rotation.x -= mouse_delta.x * SENSITIVITY.x;
    state.look_rotation.y += mouse_delta.y * SENSITIVITY.y;

    let sideway = if KeyboardKey::D.is_down() {
      1.0
    } else if KeyboardKey::A.is_down() {
      -1.0
    } else {
      0.0
    };
    let forward = if KeyboardKey::W.is_down() {
      1.0
    } else if KeyboardKey::S.is_down() {
      -1.0
    } else {
      0.0
    };
    let crouching = KeyboardKey::LeftControl.is_down();
    state.player.update(
      state.look_rotation.x,
      sideway,
      forward,
      KeyboardKey::Space.is_pressed(),
      crouching,
      window.get_frame_time(),
    );

    let delta = window.get_frame_time();
    state.head_lerp = Utils::lerp(
      state.head_lerp,
      if crouching {
        CROUCH_HEIGHT
      } else {
        STAND_HEIGHT
      },
      20.0 * delta,
    );
    camera.position = Vector3::new(
      state.player.position.x,
      state.player.position.y + (BOTTOM_HEIGHT + state.head_lerp),
      state.player.position.z,
    );

    if state.player.is_grounded && (forward != 0.0 || sideway != 0.0) {
      state.head_timer += delta * 3.0;
      state.walk_lerp = Utils::lerp(state.walk_lerp, 1.0, 10.0 * delta);
      camera.fovy = Utils::lerp(camera.fovy, 55.0, 5.0 * delta);
    } else {
      state.walk_lerp = Utils::lerp(state.walk_lerp, 0.0, 10.0 * delta);
      camera.fovy = Utils::lerp(camera.fovy, 60.0, 5.0 * delta);
    }

    state.lean.x = Utils::lerp(state.lean.x, sideway * 0.02, 10.0 * delta);
    state.lean.y = Utils::lerp(state.lean.y, forward * 0.015, 10.0 * delta);

    state.update_camera_fps(&mut camera);

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        draw_level();
      });

      Rectangle::new(5.0, 5.0, 330.0, 75.0).draw(SKYBLUE.fade(0.5));
      Rectangle::new(5.0, 5.0, 330.0, 75.0).draw_border(BLUE);

      Text::new("Camera controls:", 10).draw(15, 15, BLACK);
      Text::new("- Move keys: W, A, S, D, Space, Left-Ctrl", 10).draw(15, 30, BLACK);
      Text::new("- Look around: arrow keys or mouse", 10).draw(15, 45, BLACK);
      Text::new(
        &format!(
          "- Velocity Len: ({:06.3})",
          Vector2::new(state.player.velocity.x, state.player.velocity.z).length()
        ),
        10,
      )
      .draw(15, 60, BLACK);
    });
  }
}

impl Body {
  fn update(
    &mut self,
    rot: f32,
    side: f32,
    forward: f32,
    jump_pressed: bool,
    crouch_hold: bool,
    delta_time: f32,
  ) {
    let mut input = Vector2::new(side, -forward);

    if NORMALIZE_INPUT {
      if side != 0.0 && forward != 0.0 {
        input = input.normalize();
      }
    }

    if !self.is_grounded {
      self.velocity.y -= GRAVITY * delta_time;
    }

    if self.is_grounded && jump_pressed {
      self.velocity.y = JUMP_FORCE;
      self.is_grounded = false;
    }

    let front = Vector3::new(rot.sin(), 0.0, rot.cos());
    let right = Vector3::new((-rot).cos(), 0.0, (-rot).sin());

    let desired_dir = Vector3::new(
      input.x * right.x + input.y * front.x,
      0.0,
      input.x * right.z + input.y * front.z,
    );
    self.dir = self.dir.lerp(desired_dir, CONTROL * delta_time);

    let decel = if self.is_grounded { FRICTION } else { AIR_DRAG };
    let mut hvel = Vector3::new(self.velocity.x * decel, 0.0, self.velocity.z * decel);

    let hvel_length = hvel.length();
    if hvel_length < (MAX_SPEED * 0.01) {
      hvel = Vector3::zero();
    }

    let speed = hvel.dot_product(self.dir);

    let max_speed = if crouch_hold { CROUCH_SPEED } else { MAX_SPEED };
    let accel = (max_speed - speed).clamp(0.0, MAX_ACCEL * delta_time);
    hvel.x += self.dir.x * accel;
    hvel.z += self.dir.z * accel;

    self.velocity.x = hvel.x;
    self.velocity.z = hvel.z;

    self.position.x += self.velocity.x * delta_time;
    self.position.y += self.velocity.y * delta_time;
    self.position.z += self.velocity.z * delta_time;

    if self.position.y <= 0.0 {
      self.position.y = 0.0;
      self.velocity.y = 0.0;
      self.is_grounded = true;
    }
  }
}
impl State {
  fn update_camera_fps(&mut self, camera: &mut Camera3D) {
    let up = Vector3::new(0.0, 1.0, 0.0);
    let target_offset = Vector3::new(0.0, 0.0, -1.0);

    let yaw = target_offset.rotate_by_axis_angle(up, self.look_rotation.x);

    let mut max_angle_up = up.angle(yaw);
    max_angle_up -= 0.001;
    if -self.look_rotation.y > max_angle_up {
      self.look_rotation.y = -max_angle_up;
    }

    let mut max_angle_down = (-up).angle(yaw);
    max_angle_down *= -1.0;
    max_angle_down += 0.001;
    if -self.look_rotation.y < max_angle_down {
      self.look_rotation.y = -max_angle_down;
    }

    let right = yaw.cross_product(up).normalize();

    let mut pitch_angle = -self.look_rotation.y - self.lean.y;
    pitch_angle = pitch_angle.clamp(-PI / 2.0 + 0.0001, PI / 2.0 - 0.0001);

    let pitch = yaw.rotate_by_axis_angle(right, pitch_angle);

    let head_sin = (self.head_timer * PI).sin();
    let head_cos = (self.head_timer * PI).cos();
    let step_rotation = 0.01;
    camera.up = up.rotate_by_axis_angle(pitch, head_sin * step_rotation + self.lean.x);

    let bob_side = 0.1;
    let bob_up = 0.15;
    let mut bobbing = right.scale(head_sin * bob_side);
    bobbing.y = (head_cos * bob_up).abs();

    camera.position = camera.position + bobbing.scale(self.walk_lerp);
    camera.target = camera.position + pitch;
  }
}

fn draw_level() {
  let floor_extent = 25;
  let tile_size = 5.0;
  let tile_color1 = Color::new(150, 200, 200, 255);

  for y in -floor_extent..floor_extent {
    for x in -floor_extent..floor_extent {
      if y & 1 != 0 && x & 1 != 0 {
        Plane::new(
          Vector3::new(x as f32 * tile_size, 0.0, y as f32 * tile_size),
          Vector2::new(tile_size, tile_size),
        )
        .draw(tile_color1);
      } else if y & 1 == 0 && x & 1 == 0 {
        Plane::new(
          Vector3::new(x as f32 * tile_size, 0.0, y as f32 * tile_size),
          Vector2::new(tile_size, tile_size),
        )
        .draw(LIGHTGRAY);
      }
    }
  }

  let tower_size = Vector3::new(16.0, 32.0, 16.0);
  let tower_color = Color::new(150, 200, 200, 255);

  let mut cube = Cube::new(
    Vector3::new(16.0, 16.0, 16.0),
    tower_size.x,
    tower_size.y,
    tower_size.z,
  );
  cube.draw(tower_color);
  cube.draw_wires(DARKBLUE);

  cube.position.x *= -1.0;
  cube.draw(tower_color);
  cube.draw_wires(DARKBLUE);

  cube.position.z *= -1.0;
  cube.draw(tower_color);
  cube.draw_wires(DARKBLUE);

  cube.position.x *= -1.0;
  cube.draw(tower_color);
  cube.draw_wires(DARKBLUE);

  Sphere::new(Vector3::new(300.0, 300.0, 0.0), 100.0).draw(Color::new(255, 0, 0, 255));
}
