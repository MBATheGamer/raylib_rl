use raylib_rl::prelude::*;

const MAX_BULLETS: i32 = 500000;

#[derive(Clone, Copy)]
struct Bullet {
  position: Vector2,
  acceleration: Vector2,
  disabled: bool,
  color: Color,
}

impl Default for Bullet {
  fn default() -> Self {
    Self {
      position: Vector2::zero(),
      acceleration: Vector2::zero(),
      disabled: true,
      color: BLACK,
    }
  }
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - bullet hell",
  );

  let mut bullets: Vec<Bullet> = vec![Bullet::default(); MAX_BULLETS as usize];
  let mut bullet_count = 0;
  let mut bullet_disabled_count = 0;
  let bullet_radius = 10;
  let mut bullet_speed = 3.0;
  let mut bullet_rows = 6;
  let bullet_color = [RED, BLUE];

  let mut base_direction = 0.0;
  let mut angle_increment = 5;
  let mut spawn_cooldown = 2.0;
  let mut spawn_cooldown_timer = spawn_cooldown;

  let mut magic_circle_rotation = 0.0;

  let bullet_texture = RenderTexture::load(24, 24);

  bullet_texture.texture_mode(|| {
    Circle::new(Vector2::new(12.0, 12.0), bullet_radius as f32).draw(WHITE);
    Circle::new(Vector2::new(12.0, 12.0), bullet_radius as f32).draw_outline(BLACK);
  });

  let mut draw_in_performance_mode = true;

  window.set_target_fps(60);

  while !window.should_close() {
    if bullet_count >= MAX_BULLETS as usize {
      bullet_count = 0;
      bullet_disabled_count = 0;
    }

    spawn_cooldown_timer -= 1.0;
    if spawn_cooldown_timer < 0.0 {
      spawn_cooldown_timer = spawn_cooldown;

      let degrees_per_row = 360.0 / bullet_rows as f32;
      for row in 0..bullet_rows {
        if bullet_count < MAX_BULLETS as usize {
          bullets[bullet_count].position =
            Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0);
          bullets[bullet_count].disabled = false;
          bullets[bullet_count].color = bullet_color[row % 2];

          let bullet_direction = base_direction + (degrees_per_row * row as f32);

          bullets[bullet_count].acceleration = Vector2::new(
            bullet_speed * bullet_direction.to_radians().cos(),
            bullet_speed * bullet_direction.to_radians().sin(),
          );

          bullet_count += 1;
        }
      }

      base_direction += angle_increment as f32;
    }

    for i in 0..bullet_count {
      if !bullets[i].disabled {
        bullets[i].position.x += bullets[i].acceleration.x;
        bullets[i].position.y += bullets[i].acceleration.y;

        if bullets[i].position.x < -bullet_radius as f32 * 2.0
          || bullets[i].position.x > (SCREEN_WIDTH + bullet_radius) as f32 * 2.0
          || bullets[i].position.y < -bullet_radius as f32 * 2.0
          || bullets[i].position.y > (SCREEN_HEIGHT + bullet_radius) as f32 * 2.0
        {
          bullets[i].disabled = true;
          bullet_disabled_count += 1;
        }
      }
    }

    if (KeyboardKey::Right.is_pressed() || KeyboardKey::D.is_pressed()) && bullet_rows < 359 {
      bullet_rows += 1;
    }
    if (KeyboardKey::Left.is_pressed() || KeyboardKey::A.is_pressed()) && bullet_rows > 1 {
      bullet_rows -= 1;
    }
    if KeyboardKey::Up.is_pressed() || KeyboardKey::W.is_pressed() {
      bullet_speed += 0.25;
    }
    if (KeyboardKey::Down.is_pressed() || KeyboardKey::S.is_pressed()) && bullet_speed > 0.50 {
      bullet_speed -= 0.25;
    }
    if KeyboardKey::Z.is_pressed() && spawn_cooldown > 1.0 {
      spawn_cooldown -= 1.0;
    }
    if KeyboardKey::X.is_pressed() {
      spawn_cooldown += 1.0;
    }
    if KeyboardKey::Enter.is_pressed() {
      draw_in_performance_mode = !draw_in_performance_mode;
    }

    if KeyboardKey::Space.is_down() {
      angle_increment += 1;
      angle_increment %= 360;
    }

    if KeyboardKey::C.is_pressed() {
      bullet_count = 0;
      bullet_disabled_count = 0;
    }

    window.draw(|| {
            window.clear_background(RAYWHITE);


            magic_circle_rotation += 1.0;
            Rectangle::new(SCREEN_WIDTH as f32/2.0, SCREEN_HEIGHT as f32/2.0, 120.0, 120.0).draw_pro(
                Vector2::new(60.0, 60.0), magic_circle_rotation, PURPLE);
            Rectangle::new(SCREEN_WIDTH as f32/2.0, SCREEN_HEIGHT as f32/2.0, 120.0, 120.0).draw_pro(
                Vector2::new(60.0, 60.0), magic_circle_rotation + 45.0, PURPLE);
            Circle::new(Vector2::new(SCREEN_WIDTH as f32/2.0, SCREEN_HEIGHT as f32/2.0), 70.0).draw_outline(BLACK);
            Circle::new(Vector2::new(SCREEN_WIDTH as f32/2.0, SCREEN_HEIGHT as f32/2.0), 50.0).draw_outline(BLACK);
            Circle::new(Vector2::new(SCREEN_WIDTH as f32/2.0, SCREEN_HEIGHT as f32/2.0), 30.0).draw_outline(BLACK);


            if draw_in_performance_mode
            {

                for i in 0..bullet_count
                {

                    if !bullets[i].disabled
                    {
                      bullet_texture.texture().draw(
                            (bullets[i].position.x - bullet_texture.texture().width() as f32*0.5) as i32,
                            (bullets[i].position.y - bullet_texture.texture().height() as f32*0.5) as i32,
                            bullets[i].color);
                    }
                }
            }
            else
            {

                for i in 0..bullet_count
                {

                    if !bullets[i].disabled
                    {
                        Circle::new(bullets[i].position, bullet_radius as f32).draw(bullets[i].color);
                        Circle::new(bullets[i].position, bullet_radius as f32).draw_outline(BLACK);
                    }
                }
            }


            Rectangle::new(10.0, 10.0, 280.0, 150.0).draw(Color::new(0,0, 0, 200));
            Text::new("Controls:", 10).draw( 20, 20, LIGHTGRAY);
            Text::new("- Right/Left or A/D: Change rows number",  10).draw(40, 40, LIGHTGRAY);
            Text::new("- Up/Down or W/S: Change bullet speed", 10).draw(40, 60,  LIGHTGRAY);
            Text::new("- Z or X: Change spawn cooldown", 10).draw(40, 80,  LIGHTGRAY);
            Text::new("- Space (Hold): Change the angle increment",  10).draw(40, 100, LIGHTGRAY);
            Text::new("- Enter: Switch draw method (Performance)", 10).draw(40, 120,  LIGHTGRAY);
            Text::new("- C: Clear bullets", 10).draw(40, 140,  LIGHTGRAY);

            Rectangle::new(610.0, 10.0, 170.0, 30.0).draw(Color::new(0,0, 0, 200));
            if draw_in_performance_mode {Text::new("Draw method: DrawTexture(*)", 10).draw(620, 20,  GREEN);}
            else {Text::new("Draw method: DrawCircle(*)", 10).draw(620, 20,  RED);}

            Rectangle::new(135.0, 410.0, 530.0, 30.0).draw(Color::new(0,0, 0, 200));
            Text::new(&format!("[ FPS: {}, Bullets: {}, Rows: {}, Bullet speed: {:.2}, Angle increment per frame: {}, Cooldown: {:.0} ]",
                    window.fps(), bullet_count - bullet_disabled_count, bullet_rows, bullet_speed,  angle_increment, spawn_cooldown),
10).draw(                155, 420,  GREEN);

        });
  }
}
