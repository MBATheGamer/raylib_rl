use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - cubicmap rendering",
  );

  let mut camera = Camera3D::new(
    Vector3::new(16.0, 14.0, 16.0),
    Vector3::new(0.0, 0.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let image = Image::load("resources/cubicmap.png");
  let cubicmap = image.to_texture();

  let mesh = Mesh::gen_cubicmap(&image, Vector3::new(1.0, 1.0, 1.0));
  let mut model = mesh.into_model();

  let texture = Texture::load("resources/cubicmap_atlas.png");
  model
    .material_mut(0)
    .map_mut(MaterialMapIndex::Albedo as usize)
    .set_texture(&texture);

  let map_position = Vector3::new(-16.0, 0.0, -8.0);

  // UnloadImage(image);

  let mut pause = false;

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::P.is_pressed() {
      pause = !pause;
    }

    if !pause {
      camera.update(CameraMode::Orbital);
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        model.draw(map_position, 1.0, WHITE);
      });

      cubicmap.draw_ex(
        Vector2::new((SCREEN_WIDTH - cubicmap.width() * 4 - 20) as f32, 20.0),
        0.0,
        4.0,
        WHITE,
      );
      Rectangle::new(
        (SCREEN_WIDTH - cubicmap.width() * 4 - 20) as f32,
        20.0,
        (cubicmap.width() * 4) as f32,
        (cubicmap.height() * 4) as f32,
      )
      .draw_outline(GREEN);

      Text::new("cubicmap image used to", 10).draw(658, 90, GRAY);
      Text::new("generate map 3d model", 10).draw(658, 104, GRAY);

      Text::draw_fps(10, 10);
    })
  }

  // UnloadTexture(cubicmap);
  // UnloadTexture(texture);
  // UnloadModel(model);
}
