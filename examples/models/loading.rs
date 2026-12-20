use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - loading",
  );

  let mut camera = Camera3D::new(
    Vector3::new(50.0, 50.0, 50.0),
    Vector3::new(0.0, 12.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let mut model = Model::load("resources/models/obj/castle.obj");
  let mut texture = Texture::load("resources/models/obj/castle_diffuse.png");
  model
    .material_mut(0)
    .map_mut(MaterialMapIndex::Albedo as usize)
    .set_texture(&texture);

  let position = Vector3::zero();

  let mut bounds = model.mesh(0).bounding_box();

  let mut selected = false;

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Orbital);

    if window.is_file_dropped() {
      let dropped_files = window.load_dropped_files();

      if dropped_files.get_paths().len() == 1 {
        if dropped_files[0].is_file_extension(".obj")
          || dropped_files[0].is_file_extension(".gltf")
          || dropped_files[0].is_file_extension(".glb")
          || dropped_files[0].is_file_extension(".vox")
          || dropped_files[0].is_file_extension(".iqm")
          || dropped_files[0].is_file_extension(".m3d")
        {
          // UnloadModel(model);
          model = Model::load(&dropped_files.get_paths()[0]);
          model
            .material_mut(0)
            .map_mut(MaterialMapIndex::Albedo as usize)
            .set_texture(&texture);

          bounds = model.mesh(0).bounding_box();

          camera.position.x = bounds.max().x + 10.0;
          camera.position.y = bounds.max().y + 10.0;
          camera.position.z = bounds.max().z + 10.0;
        } else if dropped_files[0].is_file_extension(".png") {
          // UnloadTexture(texture);
          texture = Texture::load(&dropped_files[0]);
          model
            .material_mut(0)
            .map_mut(MaterialMapIndex::Albedo as usize)
            .set_texture(&texture);
        }
      }

      // UnloadDroppedFiles(dropped_files);
    }

    if MouseButton::Left.is_pressed() {
      if camera
        .screen_to_world_ray(Mouse::position())
        .intersect_box(bounds)
        .hit
      {
        selected = !selected;
      } else {
        selected = false;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        model.draw(position, 1.0, WHITE);

        Grid::new(20, 10.0).draw();

        if selected {
          bounds.draw(GREEN);
        }
      });

      Text::new("Drag & drop model to load mesh/texture.", 10).draw(
        10,
        window.get_screen_height() - 20,
        DARKGRAY,
      );

      if selected {
        Text::new("MODEL SELECTED", 10).draw(window.get_screen_width() - 110, 10, GREEN);
      }

      Text::new("(c) Castle 3D model by Alberto Cano", 10).draw(
        SCREEN_WIDTH - 200,
        SCREEN_HEIGHT - 20,
        GRAY,
      );

      Text::draw_fps(10, 10);
    });
  }
}
