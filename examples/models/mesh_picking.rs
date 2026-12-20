use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - mesh picking",
  );

  let mut camera = Camera3D::new(
    Vector3::new(20.0, 20.0, 20.0),
    Vector3::new(0.0, 8.0, 0.0),
    Vector3::new(0.0, 1.6, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let mut tower = Model::load("resources/models/obj/turret.obj");
  let texture = Texture::load("resources/models/obj/turret_diffuse.png");
  tower
    .material_mut(0)
    .map_mut(MaterialMapIndex::Albedo as usize)
    .set_texture(&texture);

  let tower_pos = Vector3::zero();
  let tower_bbox = tower.mesh(0).bounding_box();

  let g0 = Vector3::new(-50.0, 0.0, -50.0);
  let g1 = Vector3::new(-50.0, 0.0, 50.0);
  let g2 = Vector3::new(50.0, 0.0, 50.0);
  let g3 = Vector3::new(50.0, 0.0, -50.0);

  let ta = Vector3::new(-25.0, 0.5, 0.0);
  let tb = Vector3::new(-4.0, 2.5, 1.0);
  let tc = Vector3::new(-8.0, 6.5, 0.0);

  let mut bary = Vector3::zero();

  let sp = Vector3::new(-30.0, 5.0, 5.0);
  let sr = 4.0;

  window.set_target_fps(60);

  while !window.should_close() {
    if window.is_cursor_hidden() {
      camera.update(CameraMode::FirstPerson);
    }

    if MouseButton::Right.is_pressed() {
      if window.is_cursor_hidden() {
        window.enable_cursor();
      } else {
        window.disable_cursor();
      }
    }

    let mut collision = RayCollision::default();
    let mut hit_object_name = "None";
    collision.distance = f32::MAX;
    collision.hit = false;
    let mut cursor_color = WHITE;

    let ray = camera.screen_to_world_ray(Mouse::position());

    let ground_hit_info = ray.intersect_quad(g0, g1, g2, g3);

    if ground_hit_info.hit && ground_hit_info.distance < collision.distance {
      collision = ground_hit_info;
      cursor_color = GREEN;
      hit_object_name = "Ground";
    }

    let tri_hit_info = ray.intersect_triangle(ta, tb, tc);

    if tri_hit_info.hit && tri_hit_info.distance < collision.distance {
      collision = tri_hit_info;
      cursor_color = PURPLE;
      hit_object_name = "Triangle";

      bary = collision.point.barycenter(ta, tb, tc);
    }

    let sphere_hit_info = ray.intersect_sphere(Sphere::new(sp, sr));

    if sphere_hit_info.hit && sphere_hit_info.distance < collision.distance {
      collision = sphere_hit_info;
      cursor_color = ORANGE;
      hit_object_name = "Sphere";
    }

    let box_hit_info = ray.intersect_box(tower_bbox);

    if box_hit_info.hit && box_hit_info.distance < collision.distance {
      collision = box_hit_info;
      cursor_color = ORANGE;
      hit_object_name = "Box";

      let mut mesh_hit_info = RayCollision::default();
      for m in 0..tower.mesh_count() {
        mesh_hit_info = ray.intersect_mesh(*tower.mesh(m), tower.transform());
        if mesh_hit_info.hit {
          if !collision.hit || collision.distance > mesh_hit_info.distance {
            collision = mesh_hit_info;
          }

          break;
        }
      }

      if mesh_hit_info.hit {
        collision = mesh_hit_info;
        cursor_color = ORANGE;
        hit_object_name = "Mesh";
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        tower.draw(tower_pos, 1.0, WHITE);

        Line3D::new(ta, tb).draw(PURPLE);
        Line3D::new(tb, tc).draw(PURPLE);
        Line3D::new(tc, ta).draw(PURPLE);

        Sphere::new(sp, sr).draw_wires(8, 8, PURPLE);

        if box_hit_info.hit {
          tower_bbox.draw(LIME);
        }

        if collision.hit {
          Cube::new(collision.point, 0.3, 0.3, 0.3).draw(cursor_color);
          Cube::new(collision.point, 0.3, 0.3, 0.3).draw_wires(RED);

          let normal_end = Vector3::new(
            collision.point.x + collision.normal.x,
            collision.point.y + collision.normal.y,
            collision.point.z + collision.normal.z,
          );

          Line3D::new(collision.point, normal_end).draw(RED);
        }

        ray.draw(MAROON);

        Grid::new(10, 10.0).draw();
      });

      Text::new(&format!("Hit Object: {}", hit_object_name), 10).draw(10, 50, BLACK);

      if collision.hit {
        let y_pos = 70;

        Text::new(&format!("Distance: {:3.2}", collision.distance), 10).draw(10, y_pos, BLACK);

        Text::new(
          &format!(
            "Hit Pos: {:3.2} {:3.2} {:3.2}",
            collision.point.x, collision.point.y, collision.point.z
          ),
          10,
        )
        .draw(10, y_pos + 15, BLACK);

        Text::new(
          &format!(
            "Hit Norm: {:3.2} {:3.2} {:3.2}",
            collision.normal.x, collision.normal.y, collision.normal.z
          ),
          10,
        )
        .draw(10, y_pos + 30, BLACK);

        if tri_hit_info.hit && hit_object_name == "Triangle" {
          Text::new(
            &format!("Barycenter: {:3.2} {:3.2} {:3.2}", bary.x, bary.y, bary.z),
            10,
          )
          .draw(10, y_pos + 45, BLACK);
        }
      }

      Text::new("Right click mouse to toggle camera controls", 10).draw(10, 430, GRAY);

      Text::new("(c) Turret 3D model by Alberto Cano", 10).draw(
        SCREEN_WIDTH - 200,
        SCREEN_HEIGHT - 20,
        GRAY,
      );

      Text::draw_fps(10, 10);
    });
  }

  // UnloadModel(tower);
  // UnloadTexture(texture);
}
