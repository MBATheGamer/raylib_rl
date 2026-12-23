use raylib_rl::prelude::*;

const BONE_SOCKETS: usize = 3;
const BONE_SOCKET_HAT: usize = 0;
const BONE_SOCKET_HAND_R: usize = 1;
const BONE_SOCKET_HAND_L: usize = 2;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - bone socket",
  );

  let mut camera = Camera3D::new(
    Vector3::new(5.0, 5.0, 5.0),
    Vector3::new(0.0, 2.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let mut character_model = Model::load("resources/models/gltf/greenman.glb");
  let equip_model = [
    Model::load("resources/models/gltf/greenman_hat.glb"),
    Model::load("resources/models/gltf/greenman_sword.glb"),
    Model::load("resources/models/gltf/greenman_shield.glb"),
  ];

  let mut show_equip = [true, true, true];

  let mut anim_index = 0;
  let mut anim_current_frame = 0;
  let model_animations = ModelAnimations::load("resources/models/gltf/greenman.glb");

  let mut bone_socket_index = [-1, -1, -1];

  for i in 0..character_model.skeleton().bone_count() {
    if character_model.skeleton().bone(i).name() == "socket_hat" {
      bone_socket_index[BONE_SOCKET_HAT] = i as i32;
      continue;
    }

    if character_model.skeleton().bone(i).name() == "socket_hand_R" {
      bone_socket_index[BONE_SOCKET_HAND_R] = i as i32;
      continue;
    }

    if character_model.skeleton().bone(i).name() == "socket_hand_L" {
      bone_socket_index[BONE_SOCKET_HAND_L] = i as i32;
      continue;
    }
  }

  let position = Vector3::zero();
  let mut angle = 0u16;

  window.disable_cursor();

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::ThirdPerson);

    if KeyboardKey::F.is_down() {
      angle = (angle + 1) % 360;
    } else if KeyboardKey::H.is_down() {
      angle = (360 + angle - 1) % 360;
    }

    if KeyboardKey::T.is_pressed() {
      anim_index = (anim_index + 1) % model_animations.len();
    } else if KeyboardKey::G.is_pressed() {
      anim_index = (anim_index + model_animations.len() - 1) % model_animations.len();
    }

    if KeyboardKey::One.is_pressed() {
      show_equip[BONE_SOCKET_HAT] = !show_equip[BONE_SOCKET_HAT];
    }
    if KeyboardKey::Two.is_pressed() {
      show_equip[BONE_SOCKET_HAND_R] = !show_equip[BONE_SOCKET_HAND_R];
    }
    if KeyboardKey::Three.is_pressed() {
      show_equip[BONE_SOCKET_HAND_L] = !show_equip[BONE_SOCKET_HAND_L];
    }

    let anim = model_animations[anim_index];
    anim_current_frame = (anim_current_frame + 1) % anim.frame_count();
    character_model.update_animation(anim, anim_current_frame as f32);

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        let character_rotate =
          Vector3::new(0.0, 1.0, 0.0).to_quaternion((angle as f32).to_radians());
        character_model.set_transform(
          character_rotate.to_matrix() * Matrix::translate(position.x, position.y, position.z),
        );
        character_model.update_animation(anim, anim_current_frame as f32);
        character_model
          .mesh(0)
          .draw(*character_model.material(1), character_model.transform());

        for i in 0..BONE_SOCKETS {
          if !show_equip[i] {
            continue;
          }

          let transform = &anim
            .keyframe_pose(anim_current_frame as usize)
            .get(bone_socket_index[i] as usize);
          let in_rotation = character_model
            .skeleton()
            .bind_pose()
            .get(bone_socket_index[i] as usize)
            .rotation();
          let out_rotation = transform.rotation();

          let rotate = out_rotation * in_rotation.invert();
          let mut matrix_transform = rotate.to_matrix();

          matrix_transform = matrix_transform
            * Matrix::translate(
              transform.translation().x,
              transform.translation().y,
              transform.translation().z,
            );

          matrix_transform = matrix_transform * character_model.transform();

          equip_model[i]
            .mesh(0)
            .draw(*equip_model[i].material(1), matrix_transform);
        }

        Grid::new(10, 1.0).draw();
      });

      Text::new("Use the T/G to switch animation", 20).draw(10, 10, GRAY);
      Text::new("Use the F/H to rotate character left/right", 20).draw(10, 35, GRAY);
      Text::new("Use the 1,2,3 to toggle shown of hat, sword and shield", 20).draw(10, 60, GRAY);
    });
  }

  // UnloadModelAnimations(modelAnimations, animsCount);
  // UnloadModel(characterModel);

  // for (int i = 0; i < BONE_SOCKETS; i++)
  //   UnloadModel(equipModel[i]);

  // CloseWindow();

  // return 0;
}
