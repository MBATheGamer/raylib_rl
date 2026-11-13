use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;
  const SPLIT_WIDTH: i32 = SCREEN_WIDTH / 2;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - framebuffer rendering",
  );

  let mut subject_camera = Camera3D::new(
    Vector3::new(5.0, 5.0, 5.0),
    Vector3::new(0.0, 0.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let mut observer_camera = Camera3D::new(
    Vector3::new(10.0, 10.0, 10.0),
    Vector3::new(0.0, 0.0, 0.0),
    Vector3::new(0.0, 1.0, 0.0),
    45.0,
    CameraProjection::Perspective,
  );

  let observer_target = RenderTexture::load(SPLIT_WIDTH, SCREEN_HEIGHT);
  let observer_source = Rectangle::new(
    0.0,
    0.0,
    observer_target.texture().width() as f32,
    -observer_target.texture().height() as f32,
  );
  let observer_dest = Rectangle::new(0.0, 0.0, SPLIT_WIDTH as f32, SCREEN_HEIGHT as f32);

  let subject_target = RenderTexture::load(SPLIT_WIDTH, SCREEN_HEIGHT);
  let subject_source = Rectangle::new(
    0.0,
    0.0,
    subject_target.texture().width() as f32,
    -subject_target.texture().height() as f32,
  );
  let subject_dest = Rectangle::new(
    SPLIT_WIDTH as f32,
    0.0,
    SPLIT_WIDTH as f32,
    SCREEN_HEIGHT as f32,
  );
  let texture_aspect_ratio =
    subject_target.texture().width() as f32 / subject_target.texture().height() as f32;

  let capture_size = 128.0;
  let crop_source = Rectangle::new(
    (subject_target.texture().width() as f32 - capture_size) / 2.0,
    (subject_target.texture().height() as f32 - capture_size) / 2.0,
    capture_size,
    -capture_size,
  );
  let crop_dest = Rectangle::new(SPLIT_WIDTH as f32 + 20.0, 20.0, capture_size, capture_size);

  window.set_target_fps(60);
  window.disable_cursor();

  while !window.should_close() {
    observer_camera.update(CameraMode::Free);
    subject_camera.update(CameraMode::Orbital);

    if KeyboardKey::R.is_pressed() {
      observer_camera.target = Vector3::zero();
    }

    observer_target.texture_mode(|| {
      window.clear_background(RAYWHITE);

      observer_camera.draw_mode(|| {
        Grid::new(10, 1.0).draw();
        Cube::new(Vector3::zero(), 2.0, 2.0, 2.0).draw(GOLD);
        Cube::new(Vector3::zero(), 2.0, 2.0, 2.0).draw_wires(PINK);
        draw_camera_prism(subject_camera, texture_aspect_ratio, GREEN);
      });

      Text::new("Observer View", 20).draw(10, observer_target.texture().height() - 30, BLACK);
      Text::new("WASD + Mouse to Move", 20).draw(10, 10, DARKGRAY);
      Text::new("Scroll to Zoom", 20).draw(10, 30, DARKGRAY);
      Text::new("R to Reset Observer Target", 20).draw(10, 50, DARKGRAY);
    });

    subject_target.texture_mode(|| {
      window.clear_background(RAYWHITE);

      subject_camera.draw_mode(|| {
        Cube::new(Vector3::zero(), 2.0, 2.0, 2.0).draw(GOLD);
        Cube::new(Vector3::zero(), 2.0, 2.0, 2.0).draw_wires(PINK);
        Grid::new(10, 1.0).draw();
      });

      Rectangle::new(
        ((subject_target.texture().width() as f32 - capture_size) / 2.0).trunc(),
        ((subject_target.texture().height() as f32 - capture_size) / 2.0).trunc(),
        capture_size,
        capture_size,
      )
      .draw_border(GREEN);
      Text::new("Subject View", 20).draw(10, subject_target.texture().height() - 30, BLACK);
    });

    window.draw(|| {
      window.clear_background(BLACK);

      observer_target.texture().draw_pro(
        observer_source,
        observer_dest,
        Vector2::zero(),
        0.0,
        WHITE,
      );

      subject_target
        .texture()
        .draw_pro(subject_source, subject_dest, Vector2::zero(), 0.0, WHITE);

      subject_target
        .texture()
        .draw_pro(crop_source, crop_dest, Vector2::zero(), 0.0, WHITE);
      crop_dest.draw_border_ex(2.0, BLACK);

      Line::new(
        Vector2::new(SPLIT_WIDTH as f32, 0.0),
        Vector2::new(SPLIT_WIDTH as f32, SCREEN_HEIGHT as f32),
      )
      .draw(BLACK);
    });
  }
}

fn draw_camera_prism(camera: Camera3D, aspect: f32, color: Color) {
  let length = camera.position.distance(camera.target);

  let plane_ndc = [
    Vector3::new(-1.0, -1.0, 1.0),
    Vector3::new(1.0, -1.0, 1.0),
    Vector3::new(1.0, 1.0, 1.0),
    Vector3::new(-1.0, 1.0, 1.0),
  ];

  let view = camera.get_matrix();
  let proj = Matrix::perspective(
    camera.fovy.to_radians() as f64,
    aspect as f64,
    0.05,
    length as f64,
  );

  let view_proj = view * proj;

  let inverse_view_proj = view_proj.invert();

  let mut corners = [Vector3::zero(); 4];
  for i in 0..4 {
    let x = plane_ndc[i].x;
    let y = plane_ndc[i].y;
    let z = plane_ndc[i].z;

    let vx = inverse_view_proj[0][0] * x
      + inverse_view_proj[0][1] * y
      + inverse_view_proj[0][2] * z
      + inverse_view_proj[0][3];
    let vy = inverse_view_proj[1][0] * x
      + inverse_view_proj[1][1] * y
      + inverse_view_proj[1][2] * z
      + inverse_view_proj[1][3];
    let vz = inverse_view_proj[2][0] * x
      + inverse_view_proj[2][1] * y
      + inverse_view_proj[2][2] * z
      + inverse_view_proj[2][3];
    let vw = inverse_view_proj[3][0] * x
      + inverse_view_proj[3][1] * y
      + inverse_view_proj[3][2] * z
      + inverse_view_proj[3][3];

    corners[i] = Vector3::new(vx / vw, vy / vw, vz / vw);
  }

  Line3D::new(corners[0], corners[1]).draw(color);
  Line3D::new(corners[1], corners[2]).draw(color);
  Line3D::new(corners[2], corners[3]).draw(color);
  Line3D::new(corners[3], corners[0]).draw(color);

  for i in 0..4 {
    Line3D::new(camera.position, corners[i]).draw(color);
  }
}
