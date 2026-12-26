use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - heightmap rendering",
  );

  let mut camera = Camera3D::new(
    Vector3::new(18.0, 21.0, 18.0),
    Vector3::zero(),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let image = Image::load("resources/heightmap.png");
  let texture = image.to_texture();

  let mesh = Mesh::gen_heightmap(&image, Vector3::new(16.0, 8.0, 16.0));
  let mut model = mesh.into_model();

  model
    .material_mut(0)
    .map_mut(MaterialMapIndex::Albedo as usize)
    .set_texture(&texture);
  let map_position = Vector3::new(-8.0, 0.0, -8.0);

  // UnloadImage(image);

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Orbital);

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        model.draw(map_position, 1.0, RED);

        Grid::new(20, 1.0).draw();
      });

      texture.draw(SCREEN_WIDTH - texture.width() - 20, 20, WHITE);
      Rectangle::new(
        (SCREEN_WIDTH - texture.width() - 20) as f32,
        20.0,
        texture.width() as f32,
        texture.height() as f32,
      )
      .draw_outline(GREEN);

      Text::draw_fps(10, 10);
    });
  }
}
