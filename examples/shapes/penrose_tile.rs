use raylib_rl::prelude::*;

const STR_MAX_SIZE: i32 = 10000;

#[derive(Clone, Copy)]
struct TurtleState {
  origin: Vector2,
  angle: f32,
}

struct PenroseLSystem {
  steps: i32,
  production: String,
  rule_w: &'static str,
  rule_x: &'static str,
  rule_y: &'static str,
  rule_z: &'static str,
  draw_length: f32,
  theta: f32,
}

struct State {
  states: Vec<TurtleState>,
  ls: PenroseLSystem,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  Window::set_config_flags(&[ConfigFlags::MSAA4xHint]);

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - penrose tile",
  );

  let draw_length = 460.0;
  let min_generations = 0;
  let max_generations = 4;
  let mut generations = 0;

  let mut state = State::new(draw_length * (generations as f32 / max_generations as f32));
  for _ in 0..generations {
    state.build_production_step();
  }

  window.set_target_fps(120);

  while !window.should_close() {
    let mut rebuild = false;
    if KeyboardKey::Up.is_pressed() {
      if generations < max_generations {
        generations += 1;
        rebuild = true;
      }
    } else if KeyboardKey::Down.is_pressed() {
      if generations > min_generations {
        generations -= 1;
        if generations > 0 {
          rebuild = true;
        }
      }
    }

    if rebuild {
      state.ls = PenroseLSystem::new(draw_length * (generations as f32 / max_generations as f32));
      for _ in 0..generations {
        state.build_production_step();
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      if generations > 0 {
        state.draw(&window);
      }

      Text::new("penrose l-system", 20).draw(10, 10, DARKGRAY);
      Text::new("press up or down to change generations", 20).draw(10, 30, DARKGRAY);
      Text::new(&format!("generations: {}", generations), 20).draw(10, 50, DARKGRAY);
    });
  }
}

impl PenroseLSystem {
  fn new(draw_length: f32) -> Self {
    Self {
      steps: 0,
      production: "[X]++[X]++[X]++[X]++[X]".to_string(),
      rule_w: "YF++ZF4-XF[-YF4-WF]++",
      rule_x: "+YF--ZF[3-WF--XF]+",
      rule_y: "-WF++XF[+++YF++ZF]-",
      rule_z: "--YF++++WF[+ZF++++XF]--XF",
      draw_length,
      theta: 36.0,
    }
  }
}

impl State {
  fn new(draw_length: f32) -> Self {
    Self {
      states: vec![],
      ls: PenroseLSystem::new(draw_length),
    }
  }

  fn concat(dest: &mut String, src: &str, max: usize) {
    dest.push_str(&src[..src.len().min(max as usize)]);
  }

  fn build_production_step(&mut self) {
    let mut new_production = String::new();

    for i in 0..self.ls.production.len() {
      let step = self.ls.production.as_bytes()[i] as char;

      let remaining_space = STR_MAX_SIZE.saturating_sub(new_production.len() as i32);
      match step {
        'W' => {
          State::concat(
            &mut new_production,
            self.ls.rule_w,
            remaining_space as usize,
          );
        }
        'X' => {
          State::concat(
            &mut new_production,
            self.ls.rule_x,
            remaining_space as usize,
          );
        }
        'Y' => {
          State::concat(
            &mut new_production,
            self.ls.rule_y,
            remaining_space as usize,
          );
        }
        'Z' => {
          State::concat(
            &mut new_production,
            self.ls.rule_z,
            remaining_space as usize,
          );
        }
        _ => {
          if step != 'F' {
            new_production.push(step as char);
          }
        }
      }
    }

    self.ls.draw_length *= 0.5;

    self.ls.production = new_production;
  }

  fn draw(&mut self, window: &Window) {
    let screen_center = Vector2::new(
      window.get_screen_width() as f32 / 2.0,
      window.get_screen_height() as f32 / 2.0,
    );

    let mut turtle = TurtleState {
      origin: Vector2::zero(),
      angle: -90.0,
    };

    let mut repeats = 1;
    let production_length = self.ls.production.len().min(STR_MAX_SIZE as usize);
    self.ls.steps += 12;

    if self.ls.steps > production_length as i32 {
      self.ls.steps = production_length as i32;
    }

    for i in 0..self.ls.steps as usize {
      let step = self.ls.production.as_bytes()[i] as char;

      if step == 'F' {
        for _ in 0..repeats {
          let start_pos_world = turtle.origin;
          let rad_angle = turtle.angle.to_radians();

          turtle.origin.x += self.ls.draw_length * rad_angle.cos();
          turtle.origin.y += self.ls.draw_length * rad_angle.sin();

          let start_pos_screen = Vector2::new(
            start_pos_world.x + screen_center.x,
            start_pos_world.y + screen_center.y,
          );
          let end_pos_screen = Vector2::new(
            turtle.origin.x + screen_center.x,
            turtle.origin.y + screen_center.y,
          );

          Line::new(start_pos_screen, end_pos_screen).draw_ex(2.0, BLACK.fade(0.2));
        }

        repeats = 1;
      } else if step == '+' {
        for _ in 0..repeats {
          turtle.angle += self.ls.theta;
        }

        repeats = 1;
      } else if step == '-' {
        for _ in 0..repeats {
          turtle.angle -= self.ls.theta;
        }

        repeats = 1;
      } else if step == '[' {
        self.states.push(turtle);
      } else if step == ']' {
        if let Some(current) = self.states.pop() {
          turtle = current;
        }
      } else if step.is_ascii_digit() {
        repeats = (step as u8 - b'0') as i32;
      }
    }

    self.states.clear();
  }
}
