/// Cylinder struct
#[derive(Clone, Copy)]
pub struct Cylinder {
  pub(crate) position: crate::vector3::Vector3,
  pub(crate) height: f32,
  pub(crate) top_radius: f32,
  pub(crate) bottom_radius: f32,
  pub(crate) sides: i32,
}

impl Cylinder {
  /// Cylinder constructor
  pub const fn new(
    position: crate::vector3::Vector3,
    top_radius: f32,
    bottom_radius: f32,
    height: f32,
    sides: i32,
  ) -> Cylinder {
    return Cylinder {
      position,
      height,
      top_radius,
      bottom_radius,
      sides,
    };
  }

  /// Draw a cylinder/cone
  pub fn draw(&self, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawCylinder(
        self.position,
        self.top_radius,
        self.bottom_radius,
        self.height,
        self.sides,
        color,
      )
    };
  }

  /// Draw a cylinder with top at end_pos
  pub fn draw_ex(&self, end_pos: crate::vector3::Vector3, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawCylinderEx(
        self.position,
        end_pos,
        self.bottom_radius,
        self.top_radius,
        self.sides,
        color,
      )
    };
  }

  /// Draw a cylinder/cone wires
  pub fn draw_wires(&self, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawCylinderWires(
        self.position,
        self.top_radius,
        self.bottom_radius,
        self.height,
        self.sides,
        color,
      )
    };
  }

  /// Draw a cylinder wires top at end_pos
  pub fn draw_wires_ex(&self, end_pos: crate::vector3::Vector3, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawCylinderWiresEx(
        self.position,
        end_pos,
        self.bottom_radius,
        self.top_radius,
        self.sides,
        color,
      )
    };
  }
}
