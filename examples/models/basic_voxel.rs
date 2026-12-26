use raylib_rl::prelude::*;

const WORLD_SIZE: usize = 8;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - basic voxel",
  );

  window.disable_cursor();

  let mut camera = Camera3D::new(
    Vector3::new(-2.0, 0.0, -2.0),
    Vector3::zero(),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let cube_mesh = Mesh::gen_cube(1.0, 1.0, 1.0);
  let mut cube_model = cube_mesh.into_model();
  cube_model
    .material_mut(0)
    .map_mut(MaterialMapIndex::Albedo as usize)
    .set_color(BEIGE);

  let mut voxels = [[[false; WORLD_SIZE]; WORLD_SIZE]; WORLD_SIZE];

  for x in 0..WORLD_SIZE {
    for y in 0..WORLD_SIZE {
      for z in 0..WORLD_SIZE {
        voxels[x][y][z] = true;
      }
    }
  }

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::FirstPerson);

    if MouseButton::Left.is_pressed() {
      let screen_center = Vector2::new(
        window.get_screen_width() as f32 / 2.0,
        window.get_screen_height() as f32 / 2.0,
      );
      let ray = camera.screen_to_world_ray(screen_center);

      let mut closest_distance = 99999.0;
      let mut closest_voxel_position = -Vector3::one();
      let mut voxel_found = false;

      for x in 0..WORLD_SIZE {
        for y in 0..WORLD_SIZE {
          for z in 0..WORLD_SIZE {
            if !voxels[x][y][z] {
              continue;
            }

            let position = Vector3::new(x as f32, y as f32, z as f32);
            let bounding_box = BoundingBox::new(
              Vector3::new(position.x - 0.5, position.y - 0.5, position.z - 0.5),
              Vector3::new(position.x + 0.5, position.y + 0.5, position.z + 0.5),
            );

            let collision = ray.intersect_box(bounding_box);
            if collision.hit && (collision.distance < closest_distance) {
              closest_distance = collision.distance;
              closest_voxel_position = Vector3::new(x as f32, y as f32, z as f32);
              voxel_found = true;
            }
          }
        }
      }

      if voxel_found {
        voxels[closest_voxel_position.x as usize][closest_voxel_position.y as usize]
          [closest_voxel_position.z as usize] = false;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        Grid::new(10, 1.0).draw();

        for x in 0..WORLD_SIZE {
          for y in 0..WORLD_SIZE {
            for z in 0..WORLD_SIZE {
              if !voxels[x][y][z] {
                continue;
              }

              let position = Vector3::new(x as f32, y as f32, z as f32);
              cube_model.draw(position, 1.0, BEIGE);
              Cube::new(position, 1.0, 1.0, 1.0).draw_wires(BLACK);
            }
          }
        }
      });

      Circle::new(
        Vector2::new(
          (window.get_screen_width() / 2) as f32,
          (window.get_screen_height() / 2) as f32,
        ),
        4.0,
      )
      .draw(RED);

      Text::new("Left-click a voxel to remove it!", 20).draw(10, 10, DARKGRAY);
      Text::new("WASD to move, mouse to look around", 10).draw(10, 35, GRAY);
    });
  }

  // UnloadModel(cubeModel);
}
