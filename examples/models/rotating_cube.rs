use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - rotating cube",
  );

  let camera = Camera3D::new(
    Vector3::new(0.0, 3.0, 3.0),
    Vector3::zero(),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let mut model = Mesh::gen_cube(1.0, 1.0, 1.0).into_model();
  let img = Image::load("resources/cubicmap_atlas.png");
  let crop = img.from_image(Rectangle::new(
    0.0,
    img.height() as f32 / 2.0,
    img.width() as f32 / 2.0,
    img.height() as f32 / 2.0,
  ));
  let texture = crop.to_texture();
  // UnloadImage(img);
  // UnloadImage(crop);

  model
    .material_mut(0)
    .map_mut(MaterialMapIndex::Albedo as usize)
    .set_texture(&texture);

  let mut rotation = 0.0;

  window.set_target_fps(60);

  while !window.should_close() {
    rotation += 1.0;

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        model.draw_ex(
          Vector3::zero(),
          Vector3::new(0.5, 1.0, 0.0),
          rotation,
          Vector3::new(1.0, 1.0, 1.0),
          WHITE,
        );

        Grid::new(10, 1.0).draw();
      });

      Text::draw_fps(10, 10);
    });
  }

  // UnloadTexture(texture);
  // UnloadModel(model);

  // CloseWindow();

  // return 0;
}
