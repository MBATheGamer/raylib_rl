use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - box collisions",
  );

  let camera = Camera3D::new(
    Vector3::new(0.0, 10.0, 10.0),
    Vector3::zero(),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let mut player_position = Vector3::new(0.0, 1.0, 2.0);
  let player_size = Vector3::new(1.0, 2.0, 1.0);

  let enemy_box_pos = Vector3::new(-4.0, 1.0, 0.0);
  let enemy_box_size = Vector3::new(2.0, 2.0, 2.0);

  let enemy_sphere = Sphere::new(Vector3::new(4.0, 0.0, 0.0), 1.5);

  let mut collision;

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::Right.is_down() {
      player_position.x += 0.2;
    } else if KeyboardKey::Left.is_down() {
      player_position.x -= 0.2;
    } else if KeyboardKey::Down.is_down() {
      player_position.z += 0.2;
    } else if KeyboardKey::Up.is_down() {
      player_position.z -= 0.2;
    }

    collision = false;

    if BoundingBox::new(
      Vector3::new(
        player_position.x - player_size.x / 2.0,
        player_position.y - player_size.y / 2.0,
        player_position.z - player_size.z / 2.0,
      ),
      Vector3::new(
        player_position.x + player_size.x / 2.0,
        player_position.y + player_size.y / 2.0,
        player_position.z + player_size.z / 2.0,
      ),
    )
    .intersects_with_box(BoundingBox::new(
      Vector3::new(
        enemy_box_pos.x - enemy_box_size.x / 2.0,
        enemy_box_pos.y - enemy_box_size.y / 2.0,
        enemy_box_pos.z - enemy_box_size.z / 2.0,
      ),
      Vector3::new(
        enemy_box_pos.x + enemy_box_size.x / 2.0,
        enemy_box_pos.y + enemy_box_size.y / 2.0,
        enemy_box_pos.z + enemy_box_size.z / 2.0,
      ),
    )) {
      collision = true;
    }

    if BoundingBox::new(
      Vector3::new(
        player_position.x - player_size.x / 2.0,
        player_position.y - player_size.y / 2.0,
        player_position.z - player_size.z / 2.0,
      ),
      Vector3::new(
        player_position.x + player_size.x / 2.0,
        player_position.y + player_size.y / 2.0,
        player_position.z + player_size.z / 2.0,
      ),
    )
    .intersects_with_sphere(enemy_sphere.clone())
    {
      collision = true;
    }

    let player_color = if collision { RED } else { GREEN };

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        Cube::new(
          enemy_box_pos,
          enemy_box_size.x,
          enemy_box_size.y,
          enemy_box_size.z,
        )
        .draw(GRAY);
        Cube::new(
          enemy_box_pos,
          enemy_box_size.x,
          enemy_box_size.y,
          enemy_box_size.z,
        )
        .draw_wires(DARKGRAY);

        enemy_sphere.draw(GRAY);
        enemy_sphere.draw_wires(16, 16, DARKGRAY);

        Cube::new(player_position, player_size.x, player_size.y, player_size.z).draw(player_color);

        Grid::new(10, 1.0).draw();
      });

      Text::new("Move player with arrow keys to collide", 20).draw(220, 40, GRAY);

      Text::draw_fps(10, 10);
    });
  }
}
