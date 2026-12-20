use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [models] example - loading iqm",
  );

  let mut camera = Camera3D::new(
    Vector3::new(10.0, 10.0, 10.0),
    Vector3::new(0.0, 4.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let mut model = Model::load("resources/models/iqm/guy.iqm");
  let texture = Texture::load("resources/models/iqm/guytex.png");
  model
    .material_mut(0)
    .set_texture(MaterialMapIndex::Albedo, &texture);
  let position = Vector3::zero();

  let anims = ModelAnimations::load("resources/models/iqm/guyanim.iqm");

  let mut anim_index = 0;
  let mut anim_current_frame = 0.0;
  let mut anim_speed = 1.0;

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::Orbital);

    if KeyboardKey::Right.is_pressed() {
      anim_index = if anim_index == anims.len() - 1 {
        0
      } else {
        anim_index + 1
      };
      anim_current_frame = 0.0;
    }
    if KeyboardKey::Left.is_pressed() {
      anim_index = if anim_index == 0 {
        anims.len() - 1
      } else {
        anim_index - 1
      };
      anim_current_frame = 0.0;
    }

    if KeyboardKey::Up.is_pressed() {
      anim_speed = 5.0f32.min(anim_speed + 0.1);
    }
    if KeyboardKey::Down.is_pressed() {
      anim_speed = 0.0f32.max(anim_speed - 0.1);
    }

    anim_current_frame += anim_speed;

    model.update_animation(anims[anim_index], anim_current_frame);

    if anim_current_frame >= anims[anim_index].frame_count() as f32 {
      anim_current_frame = 0.0;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      camera.draw_mode(|| {
        model.draw_ex(
          position,
          Vector3::new(1.0, 0.0, 0.0),
          -90.0,
          Vector3::new(1.0, 1.0, 1.0),
          WHITE,
        );

        Grid::new(10, 1.0).draw();
      });

      Text::new(
        &format!("Current animation: {}", anims[anim_index].name(),),
        20,
      )
      .draw(10, 10, MAROON);
      Text::new(&format!("Animation speed: {:.2}", anim_speed), 20).draw(10, 40, MAROON);
      Text::new(
        "Use left and right arrow keys to change current animation",
        10,
      )
      .draw(10, SCREEN_HEIGHT - 34, BLACK);
      Text::new("Use up and down arrow keys to change animation speed", 10).draw(
        10,
        SCREEN_HEIGHT - 20,
        BLACK,
      );
      Text::new("(c) Guy IQM 3D model by @culacant", 10).draw(
        SCREEN_WIDTH - 200,
        SCREEN_HEIGHT - 20,
        GRAY,
      );

      Text::new(&format!("{}", anim_current_frame), 10).draw(
        SCREEN_WIDTH - 220,
        SCREEN_HEIGHT - 30,
        GRAY,
      );

      Text::new(&format!("{}", anims[anim_index].frame_count()), 10).draw(
        SCREEN_WIDTH - 200,
        SCREEN_HEIGHT - 30,
        GRAY,
      );
    });
  }
}
