use std::env;

use raylib_rl::prelude::*;

fn main() {
  let platform = match env::var("PLATFORM") {
    Ok(platform) => platform,
    _ => format!("DESKTOP"),
  };
  let glsl_version = if platform == "DESKTOP" { 330 } else { 100 };
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - vr simulator",
  );

  let device = VrDeviceInfo::new(
    Vector2::new(2160.0, 1200.0),
    Vector2::new(0.133793, 0.0669),
    0.041,
    0.07,
    0.07,
    [1.0, 0.22, 0.24, 0.0],
    [0.996, -0.004, 1.014, 0.0],
  );

  let config = VrStereoConfig::load(device);

  let distortion = Shader::load(
    "",
    &format!("resources/shaders/glsl{}/distortion.fs", glsl_version),
  );

  distortion.set_value(
    distortion.get_location("leftLensCenter"),
    config.left_lens_center(),
    ShaderUniformDataType::Vec2,
  );
  distortion.set_value(
    distortion.get_location("rightLensCenter"),
    config.right_lens_center(),
    ShaderUniformDataType::Vec2,
  );
  distortion.set_value(
    distortion.get_location("leftScreenCenter"),
    config.left_screen_center(),
    ShaderUniformDataType::Vec2,
  );
  distortion.set_value(
    distortion.get_location("rightScreenCenter"),
    config.right_screen_center(),
    ShaderUniformDataType::Vec2,
  );

  distortion.set_value(
    distortion.get_location("scale"),
    config.scale(),
    ShaderUniformDataType::Vec2,
  );
  distortion.set_value(
    distortion.get_location("scaleIn"),
    config.scale_in(),
    ShaderUniformDataType::Vec2,
  );
  distortion.set_value(
    distortion.get_location("deviceWarpParam"),
    &device.lens_distortion_values,
    ShaderUniformDataType::Vec4,
  );
  distortion.set_value(
    distortion.get_location("chromaAbParam"),
    &device.chroma_ab_correction,
    ShaderUniformDataType::Vec4,
  );

  let target = RenderTexture::load(device.h_resolution, device.v_resolution);

  let source_rec = Rectangle::new(
    0.0,
    0.0,
    target.texture().width() as f32,
    -target.texture().height() as f32,
  );
  let dest_rec = Rectangle::new(
    0.0,
    0.0,
    window.get_screen_width() as f32,
    window.get_screen_height() as f32,
  );

  let mut camera = Camera3D::new(
    Vector3::new(5.0, 2.0, 5.0),
    Vector3::new(0.0, 2.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    60.0,
    CameraProjection::Perspective,
  );
  let cube_position = Vector3::zero();

  window.disable_cursor();

  window.set_target_fps(60);

  while !window.should_close() {
    camera.update(CameraMode::FirstPerson);

    target.texture_mode(|| {
      window.clear_background(RAYWHITE);
      config.vr_mode(|| {
        camera.draw_mode(|| {
          let cube = Cube::new(cube_position, 2.0, 2.0, 2.0);

          cube.draw(RED);
          cube.draw_wires(MAROON);
          Grid::new(40, 1.0).draw();
        });
      });
    });

    window.draw(|| {
      window.clear_background(RAYWHITE);
      distortion.shader_mode(|| {
        target
          .texture()
          .draw_pro(source_rec, dest_rec, Vector2 { x: 0.0, y: 0.0 }, 0.0, WHITE);
      });
      Text::draw_fps(10, 10);
    });
  }
}
