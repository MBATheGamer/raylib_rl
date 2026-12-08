#[repr(C)]
#[derive(Clone, Copy)]
/// Camera, defines position/orientation in 3d space
pub struct Camera3D {
  /// Camera position
  pub position: crate::vector3::Vector3,

  /// Camera target it looks-at
  pub target: crate::vector3::Vector3,

  /// Camera up vector (rotation over its axis)
  pub up: crate::vector3::Vector3,

  /// Camera field-of-view aperture in Y (degrees) in perspective, used as near plane height in world units in orthographic
  pub fovy: std::ffi::c_float,

  /// Camera projection: CameraProjection::Perspective or CameraProjection::Orthographic
  pub projection: crate::camera_projection::CameraProjection,
}

impl Camera3D {
  /// Camera3D constructor
  pub const fn new(
    position: crate::vector3::Vector3,
    target: crate::vector3::Vector3,
    up: crate::vector3::Vector3,
    fovy: f32,
    projection: crate::camera_projection::CameraProjection,
  ) -> Camera3D {
    return Camera3D {
      position,
      target,
      up,
      fovy,
      projection,
    };
  }

  /// Returns the cameras forward vector (normalized)
  pub fn forward(&self) -> crate::vector3::Vector3 {
    return (self.target - self.position).normalize();
  }

  /// Returns the cameras up vector (normalized)
  /// Note: The up vector might not be perpendicular to the forward vector
  pub fn up(&self) -> crate::vector3::Vector3 {
    return self.up.normalize();
  }

  /// Returns the cameras right vector (normalized)
  pub fn right(&self) -> crate::vector3::Vector3 {
    let forward = (self.target - self.position).normalize();
    let up = self.up.normalize();

    return forward.cross_product(up).normalize();
  }

  /// Moves the camera in its forward direction
  pub fn move_forward(&mut self, distance: f32, move_in_world_plane: bool) {
    let mut forward = (self.target - self.position).normalize();

    if move_in_world_plane {
      // Project vector onto world plane (the plane defined by the up vector)
      if self.up.z.abs() > std::f32::consts::FRAC_1_SQRT_2 {
        forward.z = 0.0;
      } else if self.up.x.abs() > std::f32::consts::FRAC_1_SQRT_2 {
        forward.x = 0.0;
      } else {
        forward.y = 0.0;
      }

      forward = forward.normalize();
    }

    // Scale by distance
    forward *= distance;

    // Move position and target
    self.position += forward;
    self.target += forward;
  }

  /// Moves the camera in its up direction
  pub fn move_up(&mut self, distance: f32) {
    let mut up = self.up.normalize();

    // Scale by distance
    up *= distance;

    // Move position and target
    self.position += up;
    self.target += up;
  }

  /// Moves the camera target in its current right direction
  pub fn move_right(&mut self, distance: f32, move_in_world_plane: bool) {
    let mut right = self.right();

    if move_in_world_plane {
      // Project vector onto world plane (the plane defined by the up vector)
      if self.up.z.abs() > std::f32::consts::FRAC_1_SQRT_2 {
        right.z = 0.0;
      } else if self.up.x.abs() > std::f32::consts::FRAC_1_SQRT_2 {
        right.x = 0.0;
      } else {
        right.y = 0.0;
      }

      right = right.normalize();
    }

    // Scale by distance
    right *= distance;

    // Move position and target
    self.position += right;
    self.target += right;
  }

  /// Moves the camera position closer/farther to/from the camera target
  pub fn move_to_target(&mut self, delta: f32) {
    let mut distance = self.position.distance(self.target);

    // Apply delta
    distance += delta;

    // Distance must be greater than 0
    if distance <= 0.0 {
      distance = 0.001;
    }

    // Set new distance by moving the position along the forward vector
    let forward = (self.target - self.position).normalize();
    self.position = self.target + (forward * -distance);
  }

  /// Rotates the camera around its up vector
  /// Yaw is "looking left and right"
  /// If rotateAroundTarget is false, the camera rotates around its position
  /// Note: angle must be provided in radians
  pub fn yaw(&mut self, angle: f32, rotate_around_target: bool) {
    // Rotation axis
    let up = self.up.normalize();

    // View vector
    let mut target_position = self.target - self.position;

    // Rotate view vector around up axis
    target_position = target_position.rotate_by_axis_angle(up, angle);

    if rotate_around_target {
      // Move position relative to target
      self.position = self.target - target_position;
    } else {
      // rotate around camera.position
      // Move target relative to position
      self.target = self.position + target_position;
    }
  }

  /// Rotates the camera around its right vector, pitch is "looking up and down"
  ///  - lockView prevents camera overrotation (aka "somersaults")
  ///  - rotateAroundTarget defines if rotation is around target or around its position
  ///  - rotateUp rotates the up direction as well (typically only useful in CameraMode::Free)
  ///
  /// NOTE: [angle] must be provided in radians
  pub fn pitch(
    &mut self,
    mut angle: f32,
    lock_view: bool,
    rotate_around_target: bool,
    rotate_up: bool,
  ) {
    // Up direction
    let up = self.up.normalize();

    // View vector
    let mut target_position = self.target - self.position;

    if lock_view {
      // In these camera modes, clamp the Pitch angle
      // to allow only viewing straight up or down

      // Clamp view up
      let mut max_angle_up = up.angle(target_position);
      max_angle_up -= 0.001; // avoid numerical errors
      if angle > max_angle_up {
        angle = max_angle_up;
      }

      // Clamp view down
      let mut max_angle_down = (-up).angle(target_position);
      max_angle_down *= -1.0; // downwards angle is negative
      max_angle_down += 0.001; // avoid numerical errors
      if angle < max_angle_down {
        angle = max_angle_down;
      }
    }

    // Rotation axis
    let right = self.right();

    // Rotate view vector around right axis
    target_position = target_position.rotate_by_axis_angle(right, angle);

    if rotate_around_target {
      // Move position relative to target
      self.position = self.target - target_position;
    } else
    // Rotate around camera.position
    {
      // Move target relative to position
      self.target = self.position + target_position;
    }

    if rotate_up {
      // Rotate up direction around right axis
      self.up = self.up.rotate_by_axis_angle(right, angle);
    }
  }

  /// Rotates the camera around its forward vector
  /// Roll is "turning your head sideways to the left or right"
  /// Note: angle must be provided in radians
  pub fn roll(&mut self, angle: f32) {
    // Rotation axis
    let forward = (self.target - self.position).normalize();

    // Rotate up direction around forward axis
    self.up = self.up.rotate_by_axis_angle(forward, angle);
  }

  /// Returns the camera view matrix
  pub fn view_matrix(&self) -> crate::matrix::Matrix {
    return crate::matrix::Matrix::look_at(self.position, self.target, self.up);
  }

  /// Returns the camera projection matrix
  pub fn projection_matrix(&self, aspect: f64) -> crate::matrix::Matrix {
    if self.projection == crate::camera_projection::CameraProjection::Perspective {
      return crate::matrix::Matrix::perspective(
        self.fovy.to_radians() as f64,
        aspect,
        crate::CAMERA_CULL_DISTANCE_NEAR,
        crate::CAMERA_CULL_DISTANCE_FAR,
      );
    } else if self.projection == crate::camera_projection::CameraProjection::Orthographic {
      let top = self.fovy as f64 / 2.0;
      let right = top * aspect;

      return crate::matrix::Matrix::orthographic(
        -right,
        right,
        -top,
        top,
        crate::CAMERA_CULL_DISTANCE_NEAR,
        crate::CAMERA_CULL_DISTANCE_FAR,
      );
    }

    return crate::matrix::Matrix::identity();
  }

  /// Update camera position for selected mode
  /// Camera mode: Free, FirstPerson, ThirdPerson, Orbital or Custom
  pub fn update(&mut self, mode: crate::camera_mode::CameraMode) {
    let mouse_position_delta = crate::mouse::Mouse::delta();

    let move_in_world_plane = mode == crate::camera_mode::CameraMode::FirstPerson
      || mode == crate::camera_mode::CameraMode::ThirdPerson;
    let rotate_around_target = mode == crate::camera_mode::CameraMode::ThirdPerson
      || mode == crate::camera_mode::CameraMode::Orbital;
    let lock_view = mode == crate::camera_mode::CameraMode::Free
      || mode == crate::camera_mode::CameraMode::FirstPerson
      || mode == crate::camera_mode::CameraMode::ThirdPerson
      || mode == crate::camera_mode::CameraMode::Orbital;
    let rotate_up = false;

    // Camera speeds based on frame time
    let frame_time = unsafe { crate::ffi::GetFrameTime() };

    let camera_move_speed = crate::CAMERA_MOVE_SPEED * frame_time;
    let camera_rotation_speed = crate::CAMERA_ROTATION_SPEED * frame_time;
    let camera_pan_speed = crate::CAMERA_PAN_SPEED * frame_time;
    let camera_orbital_speed = crate::CAMERA_ORBITAL_SPEED * frame_time;

    if mode == crate::camera_mode::CameraMode::Custom {
    } else if mode == crate::camera_mode::CameraMode::Orbital {
      let rotation = crate::matrix::Matrix::rotate(self.up(), camera_orbital_speed);
      let mut view = self.position - self.target;
      view = view.transform(rotation);
      self.position = self.target + view;
    } else {
      // Camera rotation
      if crate::keyboard_key::KeyboardKey::Down.is_down() {
        self.pitch(
          -camera_rotation_speed,
          lock_view,
          rotate_around_target,
          rotate_up,
        );
      }
      if crate::keyboard_key::KeyboardKey::Up.is_down() {
        self.pitch(
          camera_rotation_speed,
          lock_view,
          rotate_around_target,
          rotate_up,
        );
      }
      if crate::keyboard_key::KeyboardKey::Right.is_down() {
        self.yaw(-camera_rotation_speed, rotate_around_target);
      }
      if crate::keyboard_key::KeyboardKey::Left.is_down() {
        self.yaw(camera_rotation_speed, rotate_around_target);
      }
      if crate::keyboard_key::KeyboardKey::Q.is_down() {
        self.roll(-camera_rotation_speed);
      }
      if crate::keyboard_key::KeyboardKey::E.is_down() {
        self.roll(camera_rotation_speed);
      }

      // Camera movement
      // Camera pan (for CameraMode::Free)
      if mode == crate::camera_mode::CameraMode::Free
        && crate::mouse_button::MouseButton::Middle.is_down()
      {
        let mouse_delta = crate::mouse::Mouse::delta();
        if mouse_delta.x > 0.0 {
          self.move_right(camera_pan_speed, move_in_world_plane);
        }
        if mouse_delta.x < 0.0 {
          self.move_right(-camera_pan_speed, move_in_world_plane);
        }
        if mouse_delta.y > 0.0 {
          self.move_up(-camera_pan_speed);
        }
        if mouse_delta.y < 0.0 {
          self.move_up(camera_pan_speed);
        }
      } else {
        // Mouse support
        self.yaw(
          -mouse_position_delta.x * crate::CAMERA_MOUSE_MOVE_SENSITIVITY,
          rotate_around_target,
        );
        self.pitch(
          -mouse_position_delta.y * crate::CAMERA_MOUSE_MOVE_SENSITIVITY,
          lock_view,
          rotate_around_target,
          rotate_up,
        );
      }

      // Keyboard support
      if crate::keyboard_key::KeyboardKey::W.is_down() {
        self.move_forward(camera_move_speed, move_in_world_plane);
      }
      if crate::keyboard_key::KeyboardKey::A.is_down() {
        self.move_right(-camera_move_speed, move_in_world_plane);
      }
      if crate::keyboard_key::KeyboardKey::S.is_down() {
        self.move_forward(-camera_move_speed, move_in_world_plane);
      }
      if crate::keyboard_key::KeyboardKey::D.is_down() {
        self.move_right(camera_move_speed, move_in_world_plane);
      }

      // Gamepad movement
      let gamepad = crate::gamepad::Gamepad::new(0);
      if gamepad.is_available() {
        // Gamepad controller support
        self.yaw(
          -(gamepad.axis_movement(crate::gamepad_axis::GamepadAxis::RightX) * 2.0)
            * crate::CAMERA_MOUSE_MOVE_SENSITIVITY,
          rotate_around_target,
        );
        self.pitch(
          -(gamepad.axis_movement(crate::gamepad_axis::GamepadAxis::RightY) * 2.0)
            * crate::CAMERA_MOUSE_MOVE_SENSITIVITY,
          lock_view,
          rotate_around_target,
          rotate_up,
        );

        if gamepad.axis_movement(crate::gamepad_axis::GamepadAxis::LeftY) <= -0.25 {
          self.move_forward(camera_move_speed, move_in_world_plane);
        }
        if gamepad.axis_movement(crate::gamepad_axis::GamepadAxis::LeftX) <= -0.25 {
          self.move_right(-camera_move_speed, move_in_world_plane);
        }
        if gamepad.axis_movement(crate::gamepad_axis::GamepadAxis::LeftY) >= 0.25 {
          self.move_forward(-camera_move_speed, move_in_world_plane);
        }
        if gamepad.axis_movement(crate::gamepad_axis::GamepadAxis::LeftX) >= 0.25 {
          self.move_right(camera_move_speed, move_in_world_plane);
        }
      }

      if mode == crate::camera_mode::CameraMode::Free {
        if crate::keyboard_key::KeyboardKey::Space.is_down() {
          self.move_up(camera_move_speed);
        }
        if crate::keyboard_key::KeyboardKey::LeftControl.is_down() {
          self.move_up(-camera_move_speed);
        }
      }
    }

    if mode == crate::camera_mode::CameraMode::ThirdPerson
      || mode == crate::camera_mode::CameraMode::Orbital
      || mode == crate::camera_mode::CameraMode::Free
    {
      // Zoom target distance
      self.move_to_target(-crate::mouse::Mouse::wheel_move());
      if crate::keyboard_key::KeyboardKey::KpSubtract.is_pressed() {
        self.move_to_target(2.0);
      }
      if crate::keyboard_key::KeyboardKey::KpAdd.is_pressed() {
        self.move_to_target(-2.0);
      }
    }
  }

  /// Update camera movement, movement/rotation values should be provided by user
  pub fn update_pro(
    &mut self,
    movement: crate::vector3::Vector3,
    rotation: crate::vector3::Vector3,
    zoom: f32,
  ) {
    // Required values
    // movement.x - Move forward/backward
    // movement.y - Move right/left
    // movement.z - Move up/down
    // rotation.x - yaw
    // rotation.y - pitch
    // rotation.z - roll
    // zoom - Move towards target

    let lock_view = true;
    let rotate_around_target = false;
    let rotate_up = false;
    let move_in_world_plane = true;

    // Camera rotation
    self.pitch(
      -rotation.y.to_radians(),
      lock_view,
      rotate_around_target,
      rotate_up,
    );
    self.yaw(-rotation.x.to_radians(), rotate_around_target);
    self.roll(rotation.z.to_radians());

    // Camera movement
    self.move_forward(movement.x, move_in_world_plane);
    self.move_right(movement.y, move_in_world_plane);
    self.move_up(movement.z);

    // Zoom target distance
    self.move_to_target(zoom);
  }

  /// 3D mode with custom camera (3D)
  pub fn draw_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginMode3D(*self) };
    fun();
    unsafe { crate::ffi::EndMode3D() };
  }

  /// Get a ray trace from screen position (i.e mouse)
  pub fn screen_to_world_ray(&self, position: crate::vector2::Vector2) -> crate::ray::Ray {
    return unsafe {
      crate::ffi::GetScreenToWorldRayEx(
        position,
        *self,
        crate::ffi::GetScreenWidth(),
        crate::ffi::GetScreenHeight(),
      )
    };
  }

  /// Get a ray trace from screen position (i.e mouse) in a viewport
  pub fn screen_to_world_ray_ex(
    &self,
    position: crate::vector2::Vector2,
    width: i32,
    height: i32,
  ) -> crate::ray::Ray {
    return unsafe { crate::ffi::GetScreenToWorldRayEx(position, *self, width, height) };
  }

  /// Get screen space position for a 3d world space position
  pub fn world_to_screen(&self, position: crate::vector3::Vector3) -> crate::vector2::Vector2 {
    return unsafe {
      crate::ffi::GetWorldToScreenEx(
        position,
        *self,
        crate::ffi::GetScreenWidth(),
        crate::ffi::GetScreenHeight(),
      )
    };
  }

  /// Get sized screen space position for a 3d world space position
  pub fn world_to_screen_ex(
    &self,
    position: crate::vector3::Vector3,
    width: i32,
    height: i32,
  ) -> crate::vector2::Vector2 {
    return unsafe { crate::ffi::GetWorldToScreenEx(position, *self, width, height) };
  }

  /// Get camera transform matrix
  pub fn matrix(&self) -> crate::matrix::Matrix {
    return crate::matrix::Matrix::look_at(self.position, self.target, self.up);
  }
}
