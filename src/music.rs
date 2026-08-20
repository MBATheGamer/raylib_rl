use std::ffi::{c_void, CString};

use crate::audio_stream::AudioStream;

#[repr(C)]
#[derive(Clone)]
pub struct Music {
  stream: AudioStream,
  frame_count: u32,
  pub looping: bool,
  ctx_type: i32,
  ctx_data: *mut c_void,
}

impl Music {
  pub fn load(file_name: &str) -> Music {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid path");

    unsafe { crate::ffi::LoadMusicStream(file_name.as_ptr()) }
  }

  pub fn play(&self) {
    unsafe { crate::ffi::PlayMusicStream(self.clone()) }
  }

  pub fn update(&self) {
    unsafe { crate::ffi::UpdateMusicStream(self.clone()) }
  }

  pub fn stop(&self) {
    unsafe { crate::ffi::StopMusicStream(self.clone()) }
  }

  pub fn pause(&self) {
    unsafe { crate::ffi::PauseMusicStream(self.clone()) }
  }

  pub fn resume(&self) {
    unsafe { crate::ffi::ResumeMusicStream(self.clone()) }
  }

  pub fn set_pitch(&self, pitch: f32) {
    unsafe { crate::ffi::SetMusicPitch(self.clone(), pitch) }
  }

  pub fn set_pan(&self, pan: f32) {
    unsafe { crate::ffi::SetMusicPan(self.clone(), pan) }
  }

  pub fn set_volume(&self, volume: f32) {
    unsafe { crate::ffi::SetMusicVolume(self.clone(), volume) }
  }

  pub fn get_time_played(&self) -> f32 {
    unsafe { crate::ffi::GetMusicTimePlayed(self.clone()) }
  }

  pub fn get_time_length(&self) -> f32 {
    unsafe { crate::ffi::GetMusicTimeLength(self.clone()) }
  }
}

impl Drop for Music {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadMusicStream(self.clone()) }
  }
}
