use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - loading m3d",
  );

  let mut camera = Camera3D::new(
    Vector3::new(1.5, 1.5, 1.5),
    Vector3::new(0.0, 0.4, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let model = Model::load("resources/models/m3d/cesium_man.m3d");
  let position = Vector3::zero();

  let anims = ModelAnimations::load("resources/models/m3d/cesium_man.m3d");

  let mut anim_index = 0;
  let mut anim_current_frame = 0.0;

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Orbital);

    if KeyboardKey::Right.is_pressed() {
      anim_index = (anim_index + 1) % anims.len();
    } else if KeyboardKey::Left.is_pressed() {
      anim_index = (anim_index + anims.len() - 1) % anims.len();
    }

    anim_current_frame += 1.0;
    if anim_current_frame >= anims[anim_index].frame_count() as f32 {
      anim_current_frame = 0.0;
    }
    model.update_animation(anims[anim_index], anim_current_frame);

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        if !KeyboardKey::Space.is_down() {
          model.draw(position, 1.0, WHITE);
        } else {
          draw_model_skeleton(
            model.skeleton(),
            *anims[anim_index].keyframe_pose(anim_current_frame as usize),
            1.0,
            RED,
          );
        }

        Grid::new(10, 1.0).draw();
      });

      Text::new(
        &format!("Current animation: {}", anims[anim_index].name()),
        20,
      )
      .draw(10, 10, LIGHTGRAY);
      Text::new("Hold SPACE to draw skeleton", 20).draw(10, 40, MAROON);
      Text::new("(c) CesiumMan model by KhronosGroup", 10).draw(
        window.get_screen_width() - 210,
        window.get_screen_height() - 20,
        GRAY,
      );
    });
  }

  // UnloadModelAnimations(anims, animCount);
  // UnloadModel(model);

  // CloseWindow();

  // return 0;
}

fn draw_model_skeleton(skeleton: ModelSkeleton, pose: ModelAnimPose, scale: f32, color: Color) {
  for i in 0..(skeleton.bone_count() - 1) {
    Cube::new(
      pose.get(i).translation(),
      scale * 0.05,
      scale * 0.05,
      scale * 0.05,
    )
    .draw(color);

    if skeleton.bone(i).parent() >= 0 {
      Line3D::new(
        pose.get(i).translation(),
        pose.get(skeleton.bone(i).parent() as usize).translation(),
      )
      .draw(color);
    }
  }
}
