use raylib_rl::prelude::*;

// TODO
// fn GenMeshCustom() -> Mesh;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - mesh generation",
  );

  let checked = Image::gen_checked(2, 2, 1, 1, RED, GREEN);
  let texture = checked.to_texture();
  // UnloadImage(checked);

  let mut models = [
    Mesh::gen_plane(2.0, 2.0, 4, 3).into_model(),
    Mesh::gen_cube(2.0, 1.0, 2.0).into_model(),
    Mesh::gen_sphere(2.0, 32, 32).into_model(),
    Mesh::gen_hemi_sphere(2.0, 16, 16).into_model(),
    Mesh::gen_cylinder(1.0, 2.0, 16).into_model(),
    Mesh::gen_torus(0.25, 4.0, 16, 32).into_model(),
    Mesh::gen_knot(1.0, 2.0, 16, 128).into_model(),
    Mesh::gen_poly(5, 2.0).into_model(),
  ];

  models.iter_mut().for_each(|model| {
    model
      .material_mut(0)
      .map_mut(MaterialMapIndex::Albedo as usize)
      .set_texture(&texture);
  });

  let mut camera = Camera3D::new(
    Vector3::new(5.0, 5.0, 5.0),
    Vector3::zero(),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let position = Vector3::zero();

  let mut current_model = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Orbital);

    if MouseButton::Left.is_pressed() {
      current_model = (current_model + 1) % models.len();
    }

    if KeyboardKey::Right.is_pressed() {
      current_model += 1;
      if current_model >= models.len() {
        current_model = 0;
      }
    } else if KeyboardKey::Left.is_pressed() {
      if current_model == 0 {
        current_model = models.len() - 1;
      } else {
        current_model -= 1;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        models[current_model].draw(position, 1.0, WHITE);
        Grid::new(10, 1.0).draw();
      });

      Rectangle::new(30.0, 400.0, 310.0, 30.0).draw(SKYBLUE.fade(0.5));
      Rectangle::new(30.0, 400.0, 310.0, 30.0).draw_outline(DARKBLUE.fade(0.5));
      Text::new("MOUSE LEFT BUTTON to CYCLE PROCEDURAL MODELS", 10).draw(40, 410, BLUE);

      match current_model {
        0 => Text::new("PLANE", 20).draw(680, 10, DARKBLUE),
        1 => Text::new("CUBE", 20).draw(680, 10, DARKBLUE),
        2 => Text::new("SPHERE", 20).draw(680, 10, DARKBLUE),
        3 => Text::new("HEMISPHERE", 20).draw(640, 10, DARKBLUE),
        4 => Text::new("CYLINDER", 20).draw(680, 10, DARKBLUE),
        5 => Text::new("TORUS", 20).draw(680, 10, DARKBLUE),
        6 => Text::new("KNOT", 20).draw(680, 10, DARKBLUE),
        7 => Text::new("POLY", 20).draw(680, 10, DARKBLUE),
        _ => {}
      }
    });
  }

  // UnloadTexture(texture);

  // for (int i = 0; i < NUM_MODELS; i++)
  //   UnloadModel(models[i]);
}
