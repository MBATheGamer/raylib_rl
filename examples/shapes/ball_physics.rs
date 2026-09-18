use raylib_rl::prelude::*;

const MAX_BALLS: i32 = 5000;

#[derive(Clone, Copy)]
struct Ball {
  position: Vector2,
  speed: Vector2,
  prev_position: Vector2,
  radius: f32,
  friction: f32,
  elasticity: f32,
  color: Color,
  grabbed: bool,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - ball physics",
  );

  let mut balls: Vec<Ball> = vec![];

  balls.push(Ball {
    position: Vector2::new(
      window.get_screen_width() as f32 / 2.0,
      window.get_screen_height() as f32 / 2.0,
    ),
    speed: Vector2::new(200.0, 200.0),
    prev_position: Vector2::zero(),
    radius: 40.0,
    friction: 0.99,
    elasticity: 0.9,
    color: BLUE,
    grabbed: false,
  });

  let mut grabbed_ball: i32 = -1;
  let mut press_offset = Vector2::zero();

  let mut gravity = 100.0;

  window.set_target_fps(60);

  while !window.should_close() {
    let delta = window.get_frame_time();
    let mouse_pos = Mouse::get_position();

    if MouseButton::Left.is_pressed() {
      for (i, ball) in balls.iter_mut().enumerate() {
        press_offset.x = mouse_pos.x - ball.position.x;
        press_offset.y = mouse_pos.y - ball.position.y;

        if press_offset.x.hypot(press_offset.y) <= ball.radius {
          ball.grabbed = true;
          grabbed_ball = i as i32;
          break;
        }
      }
    }

    if MouseButton::Left.is_released() {
      if grabbed_ball != -1 {
        balls[grabbed_ball as usize].grabbed = false;
        grabbed_ball = -1;
      }
    }

    if MouseButton::Right.is_pressed()
      || (KeyboardKey::LeftControl.is_down() && MouseButton::Right.is_down())
    {
      if balls.len() < MAX_BALLS as usize {
        balls.push(Ball {
          position: mouse_pos,
          speed: Vector2::new(
            Random::get_value(-300, 300) as f32,
            Random::get_value(-300, 300) as f32,
          ),
          prev_position: Vector2::zero(),
          radius: 20.0 + Random::get_value(0, 30) as f32,
          friction: 0.99,
          elasticity: 0.9,
          color: Color::new(
            Random::get_value(0, 255) as u8,
            Random::get_value(0, 255) as u8,
            Random::get_value(0, 255) as u8,
            255,
          ),
          grabbed: false,
        });
      }
    }

    if MouseButton::Middle.is_pressed() {
      for ball in &mut balls {
        if !ball.grabbed {
          ball.speed = Vector2::new(
            Random::get_value(-2000, 2000) as f32,
            Random::get_value(-2000, 2000) as f32,
          );
        }
      }
    }

    gravity += Mouse::get_wheel_move() * 5.0;

    for ball in &mut balls {
      if !ball.grabbed {
        ball.position.x += ball.speed.x * delta;
        ball.position.y += ball.speed.y * delta;

        if (ball.position.x + ball.radius) >= SCREEN_WIDTH as f32 {
          ball.position.x = SCREEN_WIDTH as f32 - ball.radius;
          ball.speed.x = -ball.speed.x * ball.elasticity;
        } else if (ball.position.x - ball.radius) <= 0.0 {
          ball.position.x = ball.radius;
          ball.speed.x = -ball.speed.x * ball.elasticity;
        }

        if (ball.position.y + ball.radius) >= SCREEN_HEIGHT as f32 {
          ball.position.y = SCREEN_HEIGHT as f32 - ball.radius;
          ball.speed.y = -ball.speed.y * ball.elasticity;
        } else if (ball.position.y - ball.radius) <= 0.0 {
          ball.position.y = ball.radius;
          ball.speed.y = -ball.speed.y * ball.elasticity;
        }

        ball.speed.x = ball.speed.x * ball.friction;

        ball.speed.y = ball.speed.y * ball.friction + gravity;
      } else {
        ball.position.x = mouse_pos.x - press_offset.x;
        ball.position.y = mouse_pos.y - press_offset.y;

        ball.speed.x = (ball.position.x - ball.prev_position.x) / delta;
        ball.speed.y = (ball.position.y - ball.prev_position.y) / delta;
        ball.prev_position = ball.position;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      for ball in &balls {
        Circle::new(ball.position, ball.radius).draw(ball.color);
        Circle::new(ball.position, ball.radius).draw_border(BLACK);
      }

      Text::new(
        "grab a ball by pressing with the mouse and throw it by releasing",
        10,
      )
      .draw(10, 10, DARKGRAY);
      Text::new(
        "right click to create new balls (keep left control pressed to create a lot)",
        10,
      )
      .draw(10, 30, DARKGRAY);
      Text::new("use mouse wheel to change gravity", 10).draw(10, 50, DARKGRAY);
      Text::new("middle click to shake", 10).draw(10, 70, DARKGRAY);
      Text::new(&format!("BALL COUNT: {}", balls.len()), 20).draw(
        10,
        window.get_screen_height() - 70,
        BLACK,
      );
      Text::new(&format!("GRAVITY: {:.2}", gravity), 20).draw(
        10,
        window.get_screen_height() - 40,
        BLACK,
      );
    });
  }
}
