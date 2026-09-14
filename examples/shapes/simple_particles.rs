use raylib_rl::prelude::*;

const MAX_PARTICLES: usize = 3000;
const PARTICLE_TYPE_NAMES: [&str; 3] = ["WATER", "SMOKE", "FIRE"];

#[derive(Clone, Copy, PartialEq)]
enum ParticleType {
  WATER = 0,
  SMOKE,
  FIRE,
}

impl ParticleType {
  pub fn next(self) -> Self {
    match self {
      ParticleType::WATER => ParticleType::SMOKE,
      ParticleType::SMOKE => ParticleType::FIRE,
      ParticleType::FIRE => ParticleType::WATER,
    }
  }

  pub fn prev(self) -> Self {
    match self {
      ParticleType::WATER => ParticleType::FIRE,
      ParticleType::FIRE => ParticleType::SMOKE,
      ParticleType::SMOKE => ParticleType::WATER,
    }
  }
}

#[derive(Clone, Copy)]
struct Particle {
  particle_type: ParticleType,
  position: Vector2,
  velocity: Vector2,
  radius: f32,
  color: Color,

  life_time: f32,
  alive: bool,
}

impl Default for Particle {
  fn default() -> Self {
    Self {
      particle_type: ParticleType::WATER,
      position: Vector2::zero(),
      velocity: Vector2::zero(),
      radius: Default::default(),
      color: BLACK,
      life_time: Default::default(),
      alive: Default::default(),
    }
  }
}

struct CircularBuffer {
  head: usize,
  tail: usize,
  buffer: Vec<Particle>,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - simple particles",
  );

  let mut circular_buffer = CircularBuffer {
    head: 0,
    tail: 0,
    buffer: vec![Particle::default(); MAX_PARTICLES],
  };

  let mut emission_rate = -2;
  let mut current_type = ParticleType::WATER;
  let mut emitter_position = Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0);

  window.set_target_fps(60);

  while !window.should_close() {
    if emission_rate < 0 {
      if Random::get_value(0, -emission_rate) == 0 {
        circular_buffer.emit_particle(emitter_position, current_type);
      }
    } else {
      for _ in 0..emission_rate {
        circular_buffer.emit_particle(emitter_position, current_type);
      }
    }

    circular_buffer.update_particles(SCREEN_WIDTH, SCREEN_HEIGHT);

    circular_buffer.update();

    if KeyboardKey::Up.is_pressed() {
      emission_rate += 1;
    }
    if KeyboardKey::Down.is_pressed() {
      emission_rate -= 1;
    }

    if KeyboardKey::Right.is_pressed() {
      if current_type == ParticleType::FIRE {
        current_type = ParticleType::WATER
      } else {
        current_type = current_type.next()
      };
    }
    if KeyboardKey::Left.is_pressed() {
      if current_type == ParticleType::WATER {
        current_type = ParticleType::FIRE
      } else {
        current_type = current_type.prev();
      }
    }

    if MouseButton::Left.is_down() {
      emitter_position = Mouse::get_position();
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      circular_buffer.draw_particles();

      Rectangle::new(5.0, 5.0, 315.0, 75.0).draw(SKYBLUE.fade(0.5));
      Rectangle::new(5.0, 5.0, 315.0, 75.0).draw_border(BLUE);

      Text::new("CONTROLS:", 10).draw(15, 15, BLACK);
      Text::new("UP/DOWN: Change Particle Emission Rate", 10).draw(15, 35, BLACK);
      Text::new("LEFT/RIGHT: Change Particle Type (Water, Smoke, Fire)", 10).draw(15, 55, BLACK);

      if emission_rate < 0 {
        Text::new(
          &format!(
            "Particles every {} frames | Type: {}",
            -emission_rate, PARTICLE_TYPE_NAMES[current_type as usize]
          ),
          10,
        )
        .draw(15, 95, DARKGRAY);
      } else {
        Text::new(
          &format!(
            "{} Particles per frame | Type: {}",
            emission_rate + 1,
            PARTICLE_TYPE_NAMES[current_type as usize]
          ),
          10,
        )
        .draw(15, 95, DARKGRAY);
      }

      Text::draw_fps(SCREEN_WIDTH - 80, 10);
    });
  }
}

impl CircularBuffer {
  fn emit_particle(&mut self, emitter_position: Vector2, particle_type: ParticleType) {
    let new_particle = self.add_to_circular_buffer();

    if let Some(particle) = new_particle {
      particle.position = emitter_position;
      particle.alive = true;
      particle.life_time = 0.0;
      particle.particle_type = particle_type;
      let mut speed = Random::get_value(0, 10) as f32 / 5.0;
      match particle_type {
        ParticleType::WATER => {
          particle.radius = 5.0;
          particle.color = BLUE;
        }
        ParticleType::SMOKE => {
          particle.radius = 7.0;
          particle.color = GRAY;
        }
        ParticleType::FIRE => {
          particle.radius = 10.0;
          particle.color = YELLOW;
          speed /= 10.0;
        }
      }

      let direction = Random::get_value(0, 360) as f32;
      particle.velocity = Vector2::new(
        speed * direction.to_radians().cos(),
        speed * direction.to_radians().sin(),
      );
    }
  }

  fn add_to_circular_buffer(&mut self) -> Option<&mut Particle> {
    let mut particle = None;

    if (self.head + 1) % MAX_PARTICLES != self.tail {
      particle = Some(&mut self.buffer[self.head]);
      self.head = (self.head + 1) % MAX_PARTICLES;
    }

    return particle;
  }

  fn update_particles(&mut self, screen_width: i32, screen_height: i32) {
    let mut i = self.tail;
    while i != self.head {
      self.buffer[i].life_time += 1.0 / 60.0;

      match self.buffer[i].particle_type {
        ParticleType::WATER => {
          self.buffer[i].position.x += self.buffer[i].velocity.x;
          self.buffer[i].velocity.y += 0.2;
          self.buffer[i].position.y += self.buffer[i].velocity.y;
        }
        ParticleType::SMOKE => {
          self.buffer[i].position.x += self.buffer[i].velocity.x;
          self.buffer[i].velocity.y -= 0.05;
          self.buffer[i].position.y += self.buffer[i].velocity.y;
          self.buffer[i].radius += 0.5;
          self.buffer[i].color.alpha = self.buffer[i].color.alpha.saturating_sub(4);

          if self.buffer[i].color.alpha < 4 {
            self.buffer[i].alive = false;
          }
        }
        ParticleType::FIRE => {
          self.buffer[i].position.x +=
            self.buffer[i].velocity.x + (self.buffer[i].life_time * 215.0).cos();
          self.buffer[i].velocity.y -= 0.05;
          self.buffer[i].position.y += self.buffer[i].velocity.y;
          self.buffer[i].radius -= 0.15;
          self.buffer[i].color.green -= 3;

          if self.buffer[i].radius <= 0.02 {
            self.buffer[i].alive = false;
          }
        }
      }

      let center = self.buffer[i].position;
      let radius = self.buffer[i].radius;

      if center.x < -radius
        || center.x > (screen_width as f32 + radius)
        || center.y < -radius
        || center.y > (screen_height as f32 + radius)
      {
        self.buffer[i].alive = false;
      }
      i = (i + 1) % MAX_PARTICLES;
    }
  }

  fn update(&mut self) {
    while self.tail != self.head && !self.buffer[self.tail].alive {
      self.tail = (self.tail + 1) % MAX_PARTICLES;
    }
  }

  fn draw_particles(&self) {
    let mut i = self.tail;
    while i != self.head {
      if self.buffer[i].alive {
        Circle::new(self.buffer[i].position, self.buffer[i].radius).draw(self.buffer[i].color);
      }
      i = (i + 1) % MAX_PARTICLES;
    }
  }
}
