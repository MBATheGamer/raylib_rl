use raylib_rl::prelude::*;

const SIMULATION_STEPS: i32 = 30;
const G: f32 = 9.81;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  Window::set_config_flags(&[ConfigFlags::WindowHighDPI]);

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - double pendulum",
  );

  let l1 = 15.0;
  let m1 = 0.2;
  let mut theta1 = 170.0f32.to_radians();
  let mut w1 = 0.0;
  let l2 = 15.0;
  let m2 = 0.1;
  let mut theta2 = 0.0f32.to_radians();
  let mut w2 = 0.0;
  let length_scaler = 0.1;
  let total_m = m1 + m2;

  let mut previous_position = calculate_double_pendulum_end_point(l1, theta1, l2, theta2);
  previous_position.x += SCREEN_WIDTH as f32 / 2.0;
  previous_position.y += SCREEN_HEIGHT as f32 / 2.0 - 100.0;

  let l_1 = l1 * length_scaler;
  let l_2 = l2 * length_scaler;

  let line_thick = 20.0;
  let trail_thick = 2.0;
  let fate_alpha = 0.01;

  let target = RenderTexture::load(SCREEN_WIDTH, SCREEN_HEIGHT);
  target.texture().set_filter(TextureFilter::Bilinear);

  window.set_target_fps(60);

  while !window.should_close() {
    let dt = window.get_frame_time();
    let step = dt / SIMULATION_STEPS as f32;
    let step2 = step * step;

    for _ in 0..SIMULATION_STEPS {
      let delta = theta1 - theta2;
      let sin_d = delta.sin();
      let cos_d = delta.cos();
      let cos_2d = (2.0 * delta).cos();
      let ww1 = w1 * w1;
      let ww2 = w2 * w2;

      let a1 = (-G * (2.0 * m1 + m2) * theta1.sin()
        - m2 * G * (theta1 - 2.0 * theta2).sin()
        - 2.0 * sin_d * m2 * (ww2 * l_2 + ww1 * l_1 * cos_d))
        / (l_1 * (2.0 * m1 + m2 - m2 * cos_2d));

      let a2 =
        (2.0 * sin_d * (ww1 * l_1 * total_m + G * total_m * theta1.cos() + ww2 * l_2 * m2 * cos_d))
          / (l_2 * (2.0 * m1 + m2 - m2 * cos_2d));

      theta1 += w1 * step + 0.5 * a1 * step2;
      theta2 += w2 * step + 0.5 * a2 * step2;

      w1 += a1 * step;
      w2 += a2 * step;
    }

    let mut current_position = calculate_double_pendulum_end_point(l1, theta1, l2, theta2);
    current_position.x += SCREEN_WIDTH as f32 / 2.0;
    current_position.y += SCREEN_HEIGHT as f32 / 2.0 - 100.0;

    target.texture_mode(|| {
      Rectangle::new(0.0, 0.0, SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32)
        .draw(BLACK.fade(fate_alpha));

      Circle::new(previous_position, trail_thick).draw(RED);
      Line::new(previous_position, current_position).draw_ex(trail_thick * 2.0, RED);
    });

    previous_position = current_position;

    window.draw(|| {
      window.clear_background(BLACK);

      target.texture().draw_rec(
        Rectangle::new(
          0.0,
          0.0,
          target.texture().width() as f32,
          -target.texture().height() as f32,
        ),
        Vector2::zero(),
        WHITE,
      );

      Rectangle::new(
        SCREEN_WIDTH as f32 / 2.0,
        SCREEN_HEIGHT as f32 / 2.0 - 100.0,
        10.0 * l1,
        line_thick,
      )
      .draw_pro(
        Vector2::new(0.0, line_thick * 0.5),
        90.0 - theta1.to_degrees(),
        RAYWHITE,
      );

      let endpoint1 = calculate_pendulum_end_point(l1, theta1);
      Rectangle::new(
        SCREEN_WIDTH as f32 / 2.0 + endpoint1.x,
        SCREEN_HEIGHT as f32 / 2.0 - 100.0 + endpoint1.y,
        10.0 * l2,
        line_thick,
      )
      .draw_pro(
        Vector2::new(0.0, line_thick * 0.5),
        90.0 - theta2.to_degrees(),
        RAYWHITE,
      );
    });
  }
}

fn calculate_pendulum_end_point(l: f32, theta: f32) -> Vector2 {
  return Vector2::new(10.0 * l * theta.sin(), 10.0 * l * theta.cos());
}

fn calculate_double_pendulum_end_point(l1: f32, theta1: f32, l2: f32, theta2: f32) -> Vector2 {
  let endpoint1 = calculate_pendulum_end_point(l1, theta1);
  let endpoint2 = calculate_pendulum_end_point(l2, theta2);
  return Vector2::new(endpoint1.x + endpoint2.x, endpoint1.y + endpoint2.y);
}
