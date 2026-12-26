unsafe extern "C" {
  // Audio device management functions
  pub fn InitAudioDevice();
  pub fn CloseAudioDevice();
  pub fn IsAudioDeviceReady() -> bool;
  pub fn SetMasterVolume(volume: std::ffi::c_float);
  pub fn GetMasterVolume() -> std::ffi::c_float;

  // Wave/Sound loading/unloading functions
  pub fn LoadWave(file_name: *const std::ffi::c_char) -> super::Wave;
  pub fn LoadWaveFromMemory(
    file_type: *const std::ffi::c_char,
    file_data: *const std::ffi::c_uchar,
    data_size: std::ffi::c_int,
  ) -> super::Wave;
  pub fn IsWaveValid(wave: super::Wave) -> bool;
  pub fn LoadSound(file_name: *const std::ffi::c_char) -> super::Sound;
  pub fn LoadSoundFromWave(wave: super::Wave) -> super::Sound;
  pub fn LoadSoundAlias(source: super::Sound) -> super::Sound;
  pub fn IsSoundValid(sound: super::Sound) -> bool;
  pub fn UpdateSound(
    sound: super::Sound,
    data: *const std::ffi::c_void,
    sample_count: std::ffi::c_int,
  );
  pub fn UnloadWave(wave: super::Wave);
  pub fn UnloadSound(sound: super::Sound);
  pub fn UnloadSoundAlias(alias: super::Sound);
  pub fn ExportWave(wave: super::Wave, file_name: *const std::ffi::c_char) -> bool;
  // pub fn ExportWaveAsCode(wave: Wave, file_name: *const i8) -> bool;

  // Wave/Sound management functions
  pub fn PlaySound(sound: super::Sound);
  pub fn StopSound(sound: super::Sound);
  pub fn PauseSound(sound: super::Sound);
  pub fn ResumeSound(sound: super::Sound);
  pub fn IsSoundPlaying(sound: super::Sound) -> bool;
  pub fn SetSoundVolume(sound: super::Sound, volume: std::ffi::c_float);
  pub fn SetSoundPitch(sound: super::Sound, pitch: std::ffi::c_float);
  pub fn SetSoundPan(sound: super::Sound, pan: std::ffi::c_float);
  pub fn WaveCopy(wave: super::Wave) -> super::Wave;
  pub fn WaveCrop(
    wave: *mut super::Wave,
    init_frame: std::ffi::c_int,
    final_frame: std::ffi::c_int,
  );
  pub fn WaveFormat(
    wave: *mut super::Wave,
    sample_rate: std::ffi::c_int,
    sample_size: std::ffi::c_int,
    channels: std::ffi::c_int,
  );
  pub fn LoadWaveSamples(wave: super::Wave) -> *mut std::ffi::c_float;
  pub fn UnloadWaveSamples(samples: *mut std::ffi::c_float);

  // Music management functions
  pub fn LoadMusicStream(file_name: *const std::ffi::c_char) -> super::Music;
  pub fn LoadMusicStreamFromMemory(
    file_type: *const std::ffi::c_char,
    data: *const std::ffi::c_uchar,
    data_size: std::ffi::c_int,
  ) -> super::Music;
  pub fn IsMusicValid(music: super::Music) -> bool;
  pub fn UnloadMusicStream(music: super::Music);
  pub fn PlayMusicStream(music: super::Music);
  pub fn IsMusicStreamPlaying(music: super::Music) -> bool;
  pub fn UpdateMusicStream(music: super::Music);
  pub fn StopMusicStream(music: super::Music);
  pub fn PauseMusicStream(music: super::Music);
  pub fn ResumeMusicStream(music: super::Music);
  pub fn SeekMusicStream(music: super::Music, position: std::ffi::c_float);
  pub fn SetMusicVolume(music: super::Music, volume: std::ffi::c_float);
  pub fn SetMusicPitch(music: super::Music, pitch: std::ffi::c_float);
  pub fn SetMusicPan(music: super::Music, pan: std::ffi::c_float);
  pub fn GetMusicTimeLength(music: super::Music) -> std::ffi::c_float;
  pub fn GetMusicTimePlayed(music: super::Music) -> std::ffi::c_float;

  // AudioStream management functions
  pub fn LoadAudioStream(
    sample_rate: std::ffi::c_uint,
    sample_size: std::ffi::c_uint,
    channels: std::ffi::c_uint,
  ) -> super::AudioStream;
  pub fn IsAudioStreamValid(stream: super::AudioStream) -> bool;
  pub fn UnloadAudioStream(stream: super::AudioStream);
  pub fn UpdateAudioStream(
    stream: super::AudioStream,
    data: *const std::ffi::c_void,
    frame_count: std::ffi::c_int,
  );
  pub fn IsAudioStreamProcessed(stream: super::AudioStream) -> bool;
  pub fn PlayAudioStream(stream: super::AudioStream);
  pub fn PauseAudioStream(stream: super::AudioStream);
  pub fn ResumeAudioStream(stream: super::AudioStream);
  pub fn IsAudioStreamPlaying(stream: super::AudioStream) -> bool;
  pub fn StopAudioStream(stream: super::AudioStream);
  pub fn SetAudioStreamVolume(stream: super::AudioStream, volume: std::ffi::c_float);
  pub fn SetAudioStreamPitch(stream: super::AudioStream, pitch: std::ffi::c_float);
  pub fn SetAudioStreamPan(stream: super::AudioStream, pan: std::ffi::c_float);
  pub fn SetAudioStreamBufferSizeDefault(size: std::ffi::c_int);
  // pub fn SetAudioStreamCallback(stream: AudioStream, callback: super::AudioCallback);

  // pub fn AttachAudioStreamProcessor(stream: AudioStream, processor: super::AudioCallback);
  // pub fn DetachAudioStreamProcessor(stream: AudioStream, processor: super::AudioCallback);

  // pub fn AttachAudioMixedProcessor(processor: super::AudioCallback);
  // pub fn DetachAudioMixedProcessor(processor: super::AudioCallback);
}
