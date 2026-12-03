/// Capsule struct
#[derive(Clone, Copy)]
pub struct Capsule {
  pub(crate) start_pos: crate::vector3::Vector3,
  pub(crate) end_pos: crate::vector3::Vector3,
  pub(crate) radius: f32,
  pub(crate) rings: i32,
  pub(crate) slices: i32,
}

impl Capsule {
  /// Capsule constructor
  pub const fn new(
    start_pos: crate::vector3::Vector3,
    end_pos: crate::vector3::Vector3,
    radius: f32,
    rings: i32,
    slices: i32,
  ) -> Capsule {
    return Capsule {
      start_pos,
      end_pos,
      radius,
      rings,
      slices,
    };
  }

  /// Draw a capsule with the center of its sphere caps at start_pos and end_pos
  pub fn draw(&self, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawCapsule(
        self.start_pos,
        self.end_pos,
        self.radius,
        self.slices,
        self.rings,
        color,
      )
    };
  }

  /// Draw capsule wireframe with the center of its sphere caps at start_pos and end_pos
  pub fn draw_wires(&self, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawCapsuleWires(
        self.start_pos,
        self.end_pos,
        self.radius,
        self.slices,
        self.rings,
        color,
      )
    };
  }
}
