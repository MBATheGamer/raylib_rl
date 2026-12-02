/// Cube struct
#[derive(Clone, Copy)]
pub struct Cube {
  pub position: crate::vector3::Vector3,
  pub(crate) width: f32,
  pub(crate) height: f32,
  pub(crate) length: f32,
}

impl Cube {
  /// Cube constructor
  pub fn new(position: crate::vector3::Vector3, width: f32, height: f32, length: f32) -> Cube {
    return Cube {
      position,
      width,
      height,
      length,
    };
  }

  /// Draw cube
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawCube(self.position, self.width, self.height, self.length, color) };
  }

  /// Draw cube wires
  pub fn draw_wires(&self, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawCubeWires(self.position, self.width, self.height, self.length, color)
    };
  }
}
