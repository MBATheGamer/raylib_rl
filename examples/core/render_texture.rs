use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - render texture",
  );

  let render_texture_width = 300;
  let render_texture_height = 300;
  let target = RenderTexture::load(render_texture_width, render_texture_height);

  let mut ball_position = Vector2::new(
    render_texture_width as f32 / 2.0,
    render_texture_height as f32 / 2.0,
  );
  let mut ball_speed = Vector2::new(5.0, 4.0);
  let ball_radius = 20;

  let mut rotation = 0.0;

  window.set_target_fps(60);

  while !window.should_close() {
    ball_position.x += ball_speed.x;
    ball_position.y += ball_speed.y;

    if ball_position.x as i32 >= (render_texture_width - ball_radius)
      || ball_position.x as i32 <= ball_radius
    {
      ball_speed.x *= -1.0;
    }
    if ball_position.y as i32 >= (render_texture_height - ball_radius)
      || ball_position.y as i32 <= ball_radius
    {
      ball_speed.y *= -1.0;
    }

    rotation += 0.5;

    target.texture_mode(|| {
      window.clear_background(SKYBLUE);

      Rectangle::new(0.0, 0.0, 20.0, 20.0).draw(RED);
      Circle::new(ball_position, ball_radius as f32).draw(MAROON);
    });

    window.draw(|| {
      window.clear_background(RAYWHITE);

      target.texture().draw_pro(
        Rectangle::new(
          0.0,
          0.0,
          target.texture().width() as f32,
          -target.texture().height() as f32,
        ),
        Rectangle::new(
          SCREEN_WIDTH as f32 / 2.0,
          SCREEN_HEIGHT as f32 / 2.0,
          target.texture().width() as f32,
          target.texture().height() as f32,
        ),
        Vector2::new(
          target.texture().width() as f32 / 2.0,
          target.texture().height() as f32 / 2.0,
        ),
        rotation,
        WHITE,
      );

      Text::new("DRAWING BOUNCING BALL INSIDE RENDER TEXTURE!", 20).draw(
        10,
        SCREEN_HEIGHT - 40,
        BLACK,
      );

      Text::draw_fps(10, 10);
    });
  }
}
