use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - yaw pitch roll",
  );

  let camera = Camera3D::new(
    Vector3::new(0.0, 50.0, -120.0),
    Vector3::zero(),
    Vector3::new(0.0, 1.0, 0.0),
    30.0,
    CameraProjection::Perspective,
  );

  let mut model = Model::load("resources/models/obj/plane.obj");
  let texture = Texture::load("resources/models/obj/plane_diffuse.png");

  texture.set_wrap(TextureWrap::Repeat);

  model
    .material_mut(0)
    .map_mut(MaterialMapIndex::Albedo as usize)
    .set_texture(&texture);

  let mut pitch = 0.0f32;
  let mut roll = 0.0f32;
  let mut yaw = 0.0f32;

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::Down.is_down() {
      pitch += 0.6;
    } else if KeyboardKey::Up.is_down() {
      pitch -= 0.6;
    } else {
      if pitch > 0.3 {
        pitch -= 0.3;
      } else if pitch < -0.3 {
        pitch += 0.3;
      }
    }

    if KeyboardKey::S.is_down() {
      yaw -= 1.0;
    } else if KeyboardKey::A.is_down() {
      yaw += 1.0;
    } else {
      if yaw > 0.0 {
        yaw -= 0.5;
      } else if yaw < 0.0 {
        yaw += 0.5;
      }
    }

    if KeyboardKey::Left.is_down() {
      roll -= 1.0;
    } else if KeyboardKey::Right.is_down() {
      roll += 1.0;
    } else {
      if roll > 0.0 {
        roll -= 0.5;
      } else if roll < 0.0 {
        roll += 0.5;
      }
    }

    model.set_transform(Matrix::rotate_xyz(Vector3::new(
      pitch.to_radians(),
      yaw.to_radians(),
      roll.to_radians(),
    )));

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        model.draw(Vector3::new(0.0, -8.0, 0.0), 1.0, WHITE);
        Grid::new(10, 10.0).draw();
      });

      Rectangle::new(30.0, 370.0, 260.0, 70.0).draw(GREEN.fade(0.5));
      Rectangle::new(30.0, 370.0, 260.0, 70.0).draw_outline(DARKGREEN.fade(0.5));
      Text::new("Pitch controlled with: KEY_UP / KEY_DOWN", 10).draw(40, 380, DARKGRAY);
      Text::new("Roll controlled with: KEY_LEFT / KEY_RIGHT", 10).draw(40, 400, DARKGRAY);
      Text::new("Yaw controlled with: KEY_A / KEY_S", 10).draw(40, 420, DARKGRAY);

      Text::new("(c) WWI Plane Model created by GiaHanLam", 10).draw(
        SCREEN_WIDTH - 240,
        SCREEN_HEIGHT - 20,
        DARKGRAY,
      );
    });
  }
}
