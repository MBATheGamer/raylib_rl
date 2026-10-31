use std::{env, f32::consts::PI};

use raylib_rl::prelude::*;

const MONO: i32 = 1;
const SAMPLE_RATE: i32 = 44100;
const SAMPLE_RATE_F: f32 = 44100.0;
const FFT_WINDOW_SIZE: i32 = 1024;
const BUFFER_SIZE: i32 = 512;
const PER_SAMPLE_BIT_DEPTH: i32 = 16;
const AUDIO_STREAM_RING_BUFFER_SIZE: i32 = FFT_WINDOW_SIZE * 2;
const EFFECTIVE_SAMPLE_RATE: f32 = SAMPLE_RATE_F * 0.5;
const WINDOW_TIME: f64 = FFT_WINDOW_SIZE as f64 / EFFECTIVE_SAMPLE_RATE as f64;
const FFT_HISTORICAL_SMOOTHING_DUR: f32 = 2.0;
const MIN_DECIBELS: f32 = -100.0;
const MAX_DECIBELS: f32 = -30.0;
const INVERSE_DECIBEL_RANGE: f32 = 1.0 / (MAX_DECIBELS - MIN_DECIBELS);
const DB_TO_LINEAR_SCALE: f32 = 20.0 / 2.302585092994046;
const SMOOTHING_TIME_CONSTANT: f32 = 0.8;
const TEXTURE_HEIGHT: i32 = 1;
const FFT_ROW: i32 = 0;
const UNUSED_CHANNEL: f32 = 0.0;

#[derive(Clone, Copy, Default)]
struct FFTComplex {
  real: f32,
  imaginary: f32,
}

struct FFTData {
  spectrum: Vec<FFTComplex>,
  work_buffer: Vec<FFTComplex>,
  prev_magnitudes: Vec<f32>,
  fft_history: Vec<[f32; BUFFER_SIZE as usize]>,
  fft_history_len: usize,
  history_pos: usize,
  last_fft_time: f64,
  tapback_pos: f32,
}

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
    "raylib [audio] example - spectrum visualizer",
  );

  let mut fft_image = Image::gen_color(BUFFER_SIZE as i32, TEXTURE_HEIGHT, WHITE);
  let fft_texture = Texture::load_from_image(fft_image.clone());
  let buffer_a = RenderTexture::load(SCREEN_WIDTH, SCREEN_HEIGHT);
  let i_resolution = Vector2::new(SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32);

  let shader = Shader::load(
    "",
    &format!("resources/shaders/glsl{}/fft.fs", glsl_version),
  );

  let i_resolution_location = shader.get_location("iResolution");
  let i_channel0_location = shader.get_location("iChannel0");
  shader.set_value(
    i_resolution_location,
    &[i_resolution.x, i_resolution.y],
    ShaderUniformDataType::Vec2,
  );
  shader.set_value_texture(i_channel0_location, fft_texture.clone());

  let _audio_device = AudioDevice::new();
  AudioStream::set_buffer_default_size(AUDIO_STREAM_RING_BUFFER_SIZE as i32);

  let mut wav = Wave::load("resources/country.mp3");
  wav.format(SAMPLE_RATE, PER_SAMPLE_BIT_DEPTH, MONO);

  let audio_stream =
    AudioStream::load(SAMPLE_RATE as u32, PER_SAMPLE_BIT_DEPTH as u32, MONO as u32);
  audio_stream.play();

  const FFT_HISTORY_LEN: usize =
    (FFT_HISTORICAL_SMOOTHING_DUR / WINDOW_TIME as f32).ceil() as usize + 1;

  let mut fft = FFTData {
    spectrum: [FFTComplex::default(); FFT_WINDOW_SIZE as usize].to_vec(),
    work_buffer: [FFTComplex::default(); FFT_WINDOW_SIZE as usize].to_vec(),
    prev_magnitudes: [0f32; BUFFER_SIZE as usize].to_vec(),

    fft_history: [[0f32; 512]; FFT_HISTORY_LEN].to_vec(),

    fft_history_len: FFT_HISTORY_LEN,
    history_pos: 0,
    last_fft_time: 0.0,
    tapback_pos: 0.01,
  };

  let mut wav_cursor = 0u32;
  let wav_pcm16 = wav.data::<i16>();

  let mut chunk_samples = [0i16; AUDIO_STREAM_RING_BUFFER_SIZE as usize];
  let mut audio_samples = [0f32; FFT_WINDOW_SIZE as usize];

  window.set_target_fps(60);

  while !window.should_close() {
    while audio_stream.is_processed() {
      for i in 0..AUDIO_STREAM_RING_BUFFER_SIZE as usize {
        let left = if wav.channels == 2 {
          wav_pcm16[(wav_cursor * 2 + 0) as usize]
        } else {
          wav_pcm16[wav_cursor as usize]
        };
        let right = if wav.channels == 2 {
          wav_pcm16[(wav_cursor * 2 + 1) as usize]
        } else {
          left
        };

        chunk_samples[i] = left / 2 + right / 2;

        wav_cursor += 1;
        if wav_cursor >= wav.frame_count {
          wav_cursor = 0;
        }
      }

      audio_stream.update(&chunk_samples, AUDIO_STREAM_RING_BUFFER_SIZE as i32);

      for i in 0..FFT_WINDOW_SIZE as usize {
        audio_samples[i] =
          (chunk_samples[i * 2] as f32 + chunk_samples[i * 2 + 1] as f32) * 0.5 / 32767.0;
      }
    }

    fft.capture(&audio_samples, &window);
    fft.render(&mut fft_image);
    fft_texture.update(fft_image.data(0));

    window.draw(|| {
      window.clear_background(RAYWHITE);

      shader.shader_mode(|| {
        shader.set_value_texture(i_channel0_location, fft_texture.clone());
        buffer_a.texture.draw_rec(
          Rectangle::new(0.0, 0.0, SCREEN_WIDTH as f32, -SCREEN_HEIGHT as f32),
          Vector2::new(0.0, 0.0),
          WHITE,
        );
      });
    });
  }
}

fn cooley_tukey_fftslow(spectrum: &mut Vec<FFTComplex>, n: usize) {
  let mut j = 0;
  for i in 1..(n - 1) {
    let mut bit = n >> 1;
    while j >= bit {
      j -= bit;
      bit >>= 1;
    }
    j += bit;
    if i < j {
      let temp = spectrum[i as usize];
      spectrum[i as usize] = spectrum[j as usize];
      spectrum[j as usize] = temp;
    }
  }

  let mut len = 2;
  while len <= n {
    let angle = -2.0 * PI / len as f32;
    let twiddle_unit = FFTComplex {
      real: angle.cos(),
      imaginary: angle.sin(),
    };

    let mut i = 0;
    while i < n {
      let mut twiddle_current = FFTComplex {
        real: 1.0,
        imaginary: 0.0,
      };
      for j in 0..(len / 2) {
        let even = spectrum[(i + j) as usize];
        let odd = spectrum[(i + j + len / 2) as usize];
        let twiddled_odd = FFTComplex {
          real: odd.real * twiddle_current.real - odd.imaginary * twiddle_current.imaginary,
          imaginary: odd.real * twiddle_current.imaginary + odd.imaginary * twiddle_current.real,
        };

        spectrum[(i + j) as usize].real = even.real + twiddled_odd.real;
        spectrum[(i + j) as usize].imaginary = even.imaginary + twiddled_odd.imaginary;
        spectrum[(i + j + len / 2) as usize].real = even.real - twiddled_odd.real;
        spectrum[(i + j + len / 2) as usize].imaginary = even.imaginary - twiddled_odd.imaginary;

        let twiddle_real_next = twiddle_current.real * twiddle_unit.real
          - twiddle_current.imaginary * twiddle_unit.imaginary;
        twiddle_current.imaginary = twiddle_current.real * twiddle_unit.imaginary
          + twiddle_current.imaginary * twiddle_unit.real;
        twiddle_current.real = twiddle_real_next;
      }

      i += len;
    }

    len <<= 1;
  }
}

impl FFTData {
  pub fn capture(&mut self, audio_samples: &[f32], window: &Window) {
    for i in 0..FFT_WINDOW_SIZE as usize {
      let x = (2.0 * PI * i as f32) / (FFT_WINDOW_SIZE as f32 - 1.0);
      let blackman_weight = 0.42 - 0.5 * x.cos() + 0.08 * (2.0 * x).cos();
      if i >= self.work_buffer.len() {
        self.work_buffer.push(FFTComplex {
          real: audio_samples[i] * blackman_weight,
          imaginary: 0.0,
        });
      } else {
        self.work_buffer[i].real = audio_samples[i] * blackman_weight;
        self.work_buffer[i].imaginary = 0.0;
      }
    }

    cooley_tukey_fftslow(&mut self.work_buffer, FFT_WINDOW_SIZE as usize);

    for i in 0..FFT_WINDOW_SIZE as usize {
      if i >= self.spectrum.len() {
        self.spectrum.push(self.work_buffer[i]);
      } else {
        self.spectrum[i] = self.work_buffer[i];
      }
    }

    let mut smoothed_spectrum = [0f32; BUFFER_SIZE as usize];

    for bin in 0..BUFFER_SIZE as usize {
      let re = self.work_buffer[bin].real;
      let im = self.work_buffer[bin].imaginary;
      let linear_magnitude = (re * re + im * im).sqrt() / FFT_WINDOW_SIZE as f32;

      let smoothed_magnitude = SMOOTHING_TIME_CONSTANT * self.prev_magnitudes[bin]
        + (1.0 - SMOOTHING_TIME_CONSTANT) * linear_magnitude;
      self.prev_magnitudes[bin] = smoothed_magnitude;

      let db = smoothed_magnitude.max(1e-40).ln() * DB_TO_LINEAR_SCALE;
      let normalized = (db - MIN_DECIBELS) * INVERSE_DECIBEL_RANGE;
      smoothed_spectrum[bin] = normalized.clamp(0.0, 1.0);
    }

    self.last_fft_time = window.get_time();
    self.fft_history[self.history_pos] = smoothed_spectrum;

    self.history_pos = (self.history_pos + 1) % self.fft_history_len;
  }

  pub fn render(&self, fft_image: &mut Image) {
    let mut frames_since_tapback = (self.tapback_pos / WINDOW_TIME as f32).floor();
    frames_since_tapback = frames_since_tapback.clamp(0.0, self.fft_history_len as f32 - 1.0);

    let mut history_position =
      (self.history_pos as i32 - 1 - frames_since_tapback as i32) % self.fft_history_len as i32;
    if history_position < 0 {
      history_position += self.fft_history_len as i32;
    }

    let amplitude = self.fft_history[history_position as usize];
    for bin in 0..BUFFER_SIZE as usize {
      fft_image.draw_pixel(
        bin as i32,
        FFT_ROW,
        Color::from_normalized(Vector4::new(
          amplitude[bin],
          UNUSED_CHANNEL,
          UNUSED_CHANNEL,
          UNUSED_CHANNEL,
        )),
      );
    }
  }
}
