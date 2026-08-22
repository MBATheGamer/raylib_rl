use crate::audio_stream::AudioStream;

#[repr(C)]
#[derive(Clone)]
pub struct Sound {
  stream: AudioStream,
  frame_count: u32,
}
