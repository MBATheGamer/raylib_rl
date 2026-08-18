#[repr(C)]
struct AudioBuffer {
  _private: [u8; 0],
}

#[repr(C)]
struct AudioProcessor {
  _private: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AudioStream {
  buffer: *mut AudioBuffer,
  processor: *mut AudioProcessor,

  sample_rate: u32,
  sample_size: u32,
  channels: u32,
}
