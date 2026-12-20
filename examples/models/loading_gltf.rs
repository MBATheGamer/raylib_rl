use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - loading gltf",
  );

  let mut camera = Camera3D::new(
    Vector3::new(6.0, 6.0, 6.0),
    Vector3::new(0.0, 2.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let model = Model::load("resources/models/gltf/robot.glb");
  let position = Vector3::zero();

  let anims = ModelAnimations::load("resources/models/gltf/robot.glb");

  let mut anim_index = 0;
  let mut anim_current_frame = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Orbital);

    if KeyboardKey::Right.is_pressed() {
      anim_index = (anim_index + 1) % anims.len();
    } else if KeyboardKey::Left.is_pressed() {
      anim_index = (anim_index + anims.len() - 1) % anims.len();
    }

    anim_current_frame = (anim_current_frame + 1) % anims[anim_index].frame_count();
    model.update_animation(anims[anim_index], anim_current_frame as f32);

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        model.draw(position, 1.0, WHITE);

        Grid::new(10, 1.0).draw();
      });

      Text::new(
        &format!("Current animation: {}", anims[anim_index].name()),
        20,
      )
      .draw(10, 40, MAROON);
      Text::new("Use the LEFT/RIGHT keys to switch animation", 20).draw(10, 10, GRAY);
    });
  }

  // UnloadModelAnimations(anims, animCount);
  // UnloadModel(model);

  // CloseWindow();

  // return 0;
}
