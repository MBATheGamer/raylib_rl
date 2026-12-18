use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - first person maze",
  );

  let mut camera = Camera3D::new(
    Vector3::new(0.2, 0.4, 0.2),
    Vector3::new(0.185, 0.4, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let im_map = Image::load("resources/cubicmap.png");
  let cubicmap = im_map.to_texture();
  let mesh = Mesh::gen_cubicmap(im_map.clone(), Vector3::one());
  let mut model = mesh.to_model();

  let texture = Texture::load("resources/cubicmap_atlas.png");
  model
    .material_mut(0)
    .map_mut(MaterialMapIndex::Albedo as usize)
    .set_texture(&texture);

  let map_pixels = im_map.to_colors();
  // UnloadImage(imMap);

  let map_position = Vector3::new(-16.0, 0.0, -8.0);

  window.disable_cursor();

  window.set_target_fps(60);

  while !window.should_close() {
    let old_cam_pos = camera.position;

    camera.update(CameraMode::FirstPerson);

    let player_pos = Vector2::new(camera.position.x, camera.position.z);
    let player_radius = 0.1;

    let mut player_cell_x = (player_pos.x - map_position.x + 0.5) as i32;
    let mut player_cell_y = (player_pos.y - map_position.z + 0.5) as i32;

    if player_cell_x < 0 {
      player_cell_x = 0;
    } else if player_cell_x >= cubicmap.width() {
      player_cell_x = cubicmap.width() - 1;
    }

    if player_cell_y < 0 {
      player_cell_y = 0;
    } else if player_cell_y >= cubicmap.height() {
      player_cell_y = cubicmap.height() - 1;
    }

    for y in player_cell_y - 1..player_cell_y + 1 {
      if y >= 0 && y < cubicmap.height() {
        for x in player_cell_x - 1..player_cell_x + 1 {
          if x >= 0
            && x < cubicmap.width()
            && map_pixels[(y * cubicmap.width() + x) as usize].red == 255
            && Circle::new(player_pos, player_radius).intersects_with_rect(Rectangle::new(
              map_position.x - 0.5 + x as f32 * 1.0,
              map_position.z - 0.5 + y as f32 * 1.0,
              1.0,
              1.0,
            ))
          {
            camera.position = old_cam_pos;
          }
        }
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        model.draw(map_position, 1.0, WHITE);
      });

      cubicmap.draw_ex(
        Vector2::new(
          (window.get_screen_width() - cubicmap.width() * 4 - 20) as f32,
          20.0,
        ),
        0.0,
        4.0,
        WHITE,
      );
      Rectangle::new(
        (window.get_screen_width() - cubicmap.width() * 4 - 20) as f32,
        20.0,
        (cubicmap.width() * 4) as f32,
        (cubicmap.height() * 4) as f32,
      )
      .draw_outline(GREEN);

      Rectangle::new(
        (window.get_screen_width() - cubicmap.width() * 4 - 20 + player_cell_x * 4) as f32,
        (20 + player_cell_y * 4) as f32,
        4.0,
        4.0,
      )
      .draw(RED);

      Text::draw_fps(10, 10);
    });
  }

  // UnloadImageColors(mapPixels);

  // UnloadTexture(cubicmap);
  // UnloadTexture(texture);
  // UnloadModel(model);
}
