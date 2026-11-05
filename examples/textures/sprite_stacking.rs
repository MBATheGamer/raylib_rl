use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - sprite stacking",
  );

  let booth = Texture::load("resources/booth.png");

  let stack_scale = 3.0;
  let mut stack_spacing = 2.0;
  let stack_count = 122u32;
  let mut rotation_speed = 30.0;
  let mut rotation = 0.0;
  let speed_change = 0.25;

  window.set_target_fps(60);

  while !window.should_close() {
    stack_spacing += Mouse::get_wheel_move() * 0.1;
    stack_spacing = stack_spacing.clamp(0.0, 5.0);

    if KeyboardKey::Left.is_down() || KeyboardKey::A.is_down() {
      rotation_speed -= speed_change;
    }
    if KeyboardKey::Right.is_down() || KeyboardKey::D.is_down() {
      rotation_speed += speed_change;
    }

    rotation += rotation_speed * window.get_frame_time();

    window.draw(|| {
      window.clear_background(RAYWHITE);

      let frame_width = booth.width() as f32;
      let frame_height = booth.height() as f32 / stack_count as f32;

      let scaled_width = frame_width * stack_scale;
      let scaled_height = frame_height * stack_scale;

      for i in (0..stack_count).rev() {
        let source = Rectangle::new(0.0, i as f32 * frame_height, frame_width, frame_height);
        let dest = Rectangle::new(
          SCREEN_WIDTH as f32 / 2.0,
          (SCREEN_HEIGHT as f32 / 2.0) + (i as f32 * stack_spacing)
            - (stack_spacing * stack_count as f32 / 2.0),
          scaled_width,
          scaled_height,
        );
        let origin = Vector2::new(scaled_width / 2.0, scaled_height / 2.0);

        booth.draw_pro(source, dest, origin, rotation, WHITE);
      }

      Text::new(
        "A/D to spin\nmouse wheel to change separation (aka 'angle')",
        20,
      )
      .draw(10, 10, DARKGRAY);
      Text::new(&format!("current spacing: {:.01}", stack_spacing), 20).draw(10, 50, DARKGRAY);
      Text::new(&format!("current speed: {:.02}", rotation_speed), 20).draw(10, 70, DARKGRAY);
      Text::new("redbooth model (c) kluchek under cc 4.0", 20).draw(10, 420, DARKGRAY);
    });
  }
}
