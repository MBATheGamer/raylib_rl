use raylib_rl::prelude::*;

const MAX_COLUMNS: usize = 20;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - 3d camera first person",
  );

  let mut camera = Camera3D::new(
    Vector3::new(0.0, 2.0, 4.0),
    Vector3::new(0.0, 2.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    60.0,
    CameraProjection::Perspective,
  );

  let mut camera_mode = CameraMode::FirstPerson;

  let mut heights: Vec<f32> = vec![];
  let mut positions: Vec<Vector3> = vec![];
  let mut colors: Vec<Color> = vec![];

  for i in 0..MAX_COLUMNS {
    heights.push(Utils::get_random_value(1, 12) as f32);
    positions.push(Vector3::new(
      Utils::get_random_value(-15, 15) as f32,
      heights[i] / 2.0,
      Utils::get_random_value(-15, 15) as f32,
    ));
    colors.push(Color::new(
      Utils::get_random_value(20, 255) as u8,
      Utils::get_random_value(10, 55) as u8,
      30,
      255,
    ));
  }

  window.disable_cursor();

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::One.is_pressed() {
      camera_mode = CameraMode::Free;
      camera.up = Vector3::new(0.0, 1.0, 0.0);
    }

    if KeyboardKey::Two.is_pressed() {
      camera_mode = CameraMode::FirstPerson;
      camera.up = Vector3::new(0.0, 1.0, 0.0);
    }

    if KeyboardKey::Three.is_pressed() {
      camera_mode = CameraMode::ThirdPerson;
      camera.up = Vector3::new(0.0, 1.0, 0.0);
    }

    if KeyboardKey::Four.is_pressed() {
      camera_mode = CameraMode::Orbital;
      camera.up = Vector3::new(0.0, 1.0, 0.0);
    }

    if KeyboardKey::P.is_pressed() {
      if camera.projection == CameraProjection::Perspective {
        camera_mode = CameraMode::ThirdPerson;

        camera.position = Vector3::new(0.0, 2.0, -100.0);
        camera.target = Vector3::new(0.0, 2.0, 0.0);
        camera.up = Vector3::new(0.0, 1.0, 0.0);
        camera.projection = CameraProjection::Orthographic;
        camera.fovy = 20.0;
        camera.camera_yaw(-135.0f32.to_radians(), true);
        camera.camera_pitch(-45.0f32.to_radians(), true, true, false);
      } else if camera.projection == CameraProjection::Orthographic {
        camera_mode = CameraMode::ThirdPerson;
        camera.position = Vector3::new(0.0, 2.0, 10.0);
        camera.target = Vector3::new(0.0, 2.0, 0.0);
        camera.up = Vector3::new(0.0, 1.0, 0.0);
        camera.projection = CameraProjection::Perspective;
        camera.fovy = 60.0;
      }
    }

    camera.update(camera_mode);

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        Plane::new(Vector3::new(0.0, 0.0, 0.0), Vector2::new(32.0, 32.0)).draw(LIGHTGRAY);
        Cube::new(Vector3::new(-16.0, 2.5, 0.0), 1.0, 5.0, 32.0).draw(BLUE);
        Cube::new(Vector3::new(16.0, 2.5, 0.0), 1.0, 5.0, 32.0).draw(LIME);
        Cube::new(Vector3::new(0.0, 2.5, 16.0), 32.0, 5.0, 1.0).draw(GOLD);

        for i in 0..MAX_COLUMNS {
          Cube::new(positions[i], 2.0, heights[i], 2.0).draw(colors[i]);
          Cube::new(positions[i], 2.0, heights[i], 2.0).draw_wires(MAROON);
        }

        if camera_mode == CameraMode::ThirdPerson {
          Cube::new(camera.target, 0.5, 0.5, 0.5).draw(PURPLE);
          Cube::new(camera.target, 0.5, 0.5, 0.5).draw_wires(DARKPURPLE);
        }
      });

      Rectangle::new(5.0, 5.0, 330.0, 100.0).draw(SKYBLUE.fade(0.5));
      Rectangle::new(5.0, 5.0, 330.0, 100.0).draw_border(BLUE);

      Text::new("Camera controls:", 10).draw(15, 15, BLACK);
      Text::new("- Move keys: W, A, S, D, Space, Left-Ctrl", 10).draw(15, 30, BLACK);
      Text::new("- Look around: arrow keys or mouse", 10).draw(15, 45, BLACK);
      Text::new("- Camera mode keys: 1, 2, 3, 4", 10).draw(15, 60, BLACK);
      Text::new("- Zoom keys: num-plus, num-minus or mouse scroll", 10).draw(15, 75, BLACK);
      Text::new("- Camera projection key: P", 10).draw(15, 90, BLACK);

      Rectangle::new(600.0, 5.0, 195.0, 100.0).draw(SKYBLUE.fade(0.5));
      Rectangle::new(600.0, 5.0, 195.0, 100.0).draw_border(BLUE);

      Text::new("Camera status:", 10).draw(610, 15, BLACK);
      Text::new(
        &format!(
          "- Mode: {}",
          match camera_mode {
            CameraMode::Free => "FREE",
            CameraMode::Orbital => "ORBITAL",
            CameraMode::FirstPerson => "FIRST_PERSON",
            CameraMode::ThirdPerson => "THIRD_PERSON",
            CameraMode::Custom => "CUSTOM",
          }
        ),
        10,
      )
      .draw(610, 30, BLACK);
      Text::new(
        &format!(
          "- Projection: {}",
          match camera.projection {
            CameraProjection::Perspective => "PERSPECTIVE",
            CameraProjection::Orthographic => "ORTHOGRAPHIC",
          }
        ),
        10,
      )
      .draw(610, 45, BLACK);
      Text::new(
        &format!(
          "- Position: ({:06.3}, {:06.3}, {:06.3})",
          camera.position.x, camera.position.y, camera.position.z
        ),
        10,
      )
      .draw(610, 60, BLACK);
      Text::new(
        &format!(
          "- Target: ({:06.3}, {:06.3}, {:06.3})",
          camera.target.x, camera.target.y, camera.target.z
        ),
        10,
      )
      .draw(610, 75, BLACK);
      Text::new(
        &format!(
          "- Up: ({:06.3}, {:06.3}, {:06.3})",
          camera.up.x, camera.up.y, camera.up.z
        ),
        10,
      )
      .draw(610, 90, BLACK);
    });
  }
}
