unsafe extern "C" {
  // Audio device management functions
  pub fn InitAudioDevice();
  pub fn CloseAudioDevice();
  pub fn IsAudioDeviceReady() -> bool;
  pub fn SetMasterVolume(volume: f32);
  pub fn GetMasterVolume() -> f32;

  // Wave/Sound loading/unloading functions
  pub fn LoadWave(file_name: *const i8) -> super::Wave;
  pub fn LoadWaveFromMemory(
    file_type: *const i8,
    file_data: *const u8,
    data_size: i32,
  ) -> super::Wave;
  pub fn IsWaveValid(wave: super::Wave) -> bool;
  pub fn LoadSound(file_name: *const i8) -> super::Sound;
  pub fn LoadSoundFromWave(wave: super::Wave) -> super::Sound;
  pub fn LoadSoundAlias(source: super::Sound) -> super::Sound;
  pub fn IsSoundValid(sound: super::Sound) -> bool;
  pub fn UpdateSound(sound: super::Sound, data: *const std::ffi::c_void, sample_count: i32);
  pub fn UnloadWave(wave: super::Wave);
  pub fn UnloadSound(sound: super::Sound);
  pub fn UnloadSoundAlias(alias: super::Sound);
  pub fn ExportWave(wave: super::Wave, file_name: *const i8) -> bool;
  // pub fn ExportWaveAsCode(wave: Wave, file_name: *const i8) -> bool;

  // Wave/Sound management functions
  pub fn PlaySound(sound: super::Sound);
  pub fn StopSound(sound: super::Sound);
  pub fn PauseSound(sound: super::Sound);
  pub fn ResumeSound(sound: super::Sound);
  pub fn IsSoundPlaying(sound: super::Sound) -> bool;
  pub fn SetSoundVolume(sound: super::Sound, volume: f32);
  pub fn SetSoundPitch(sound: super::Sound, pitch: f32);
  pub fn SetSoundPan(sound: super::Sound, pan: f32);
  pub fn WaveCopy(wave: super::Wave) -> super::Wave;
  pub fn WaveCrop(wave: *mut super::Wave, init_frame: i32, final_frame: i32);
  pub fn WaveFormat(wave: *mut super::Wave, sample_rate: i32, sample_size: i32, channels: i32);
  pub fn LoadWaveSamples(wave: super::Wave) -> *mut f32;
  // pub fn UnloadWaveSamples(samples: *mut f32);

  // Music management functions
  pub fn LoadMusicStream(file_name: *const i8) -> super::Music;
  pub fn LoadMusicStreamFromMemory(
    file_type: *const i8,
    data: *const u8,
    data_size: i32,
  ) -> super::Music;
  pub fn IsMusicValid(music: super::Music) -> bool;
  pub fn UnloadMusicStream(music: super::Music);
  pub fn PlayMusicStream(music: super::Music);
  pub fn IsMusicStreamPlaying(music: super::Music) -> bool;
  pub fn UpdateMusicStream(music: super::Music);
  pub fn StopMusicStream(music: super::Music);
  pub fn PauseMusicStream(music: super::Music);
  pub fn ResumeMusicStream(music: super::Music);
  pub fn SeekMusicStream(music: super::Music, position: f32);
  pub fn SetMusicVolume(music: super::Music, volume: f32);
  pub fn SetMusicPitch(music: super::Music, pitch: f32);
  pub fn SetMusicPan(music: super::Music, pan: f32);
  pub fn GetMusicTimeLength(music: super::Music) -> f32;
  pub fn GetMusicTimePlayed(music: super::Music) -> f32;

  // AudioStream management functions
  pub fn LoadAudioStream(sample_rate: u32, sample_size: u32, channels: u32) -> super::AudioStream;
  pub fn IsAudioStreamValid(stream: super::AudioStream) -> bool;
  pub fn UnloadAudioStream(stream: super::AudioStream);
  pub fn UpdateAudioStream(
    stream: super::AudioStream,
    data: *const std::ffi::c_void,
    frame_count: i32,
  );
  pub fn IsAudioStreamProcessed(stream: super::AudioStream) -> bool;
  pub fn PlayAudioStream(stream: super::AudioStream);
  pub fn PauseAudioStream(stream: super::AudioStream);
  pub fn ResumeAudioStream(stream: super::AudioStream);
  pub fn IsAudioStreamPlaying(stream: super::AudioStream) -> bool;
  pub fn StopAudioStream(stream: super::AudioStream);
  pub fn SetAudioStreamVolume(stream: super::AudioStream, volume: f32);
  pub fn SetAudioStreamPitch(stream: super::AudioStream, pitch: f32);
  pub fn SetAudioStreamPan(stream: super::AudioStream, pan: f32);
  pub fn SetAudioStreamBufferSizeDefault(size: i32);
  // pub fn SetAudioStreamCallback(stream: AudioStream, callback: super::AudioCallback);

  // pub fn AttachAudioStreamProcessor(stream: AudioStream, processor: super::AudioCallback);
  // pub fn DetachAudioStreamProcessor(stream: AudioStream, processor: super::AudioCallback);

  // pub fn AttachAudioMixedProcessor(processor: super::AudioCallback);
  // pub fn DetachAudioMixedProcessor(processor: super::AudioCallback);
}
