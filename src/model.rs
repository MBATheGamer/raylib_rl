// TODO: Need a re-check

use std::ffi::CString;

use crate::{color::Color, vector3::Vector3};

pub struct Model {
  raw: crate::ffi::Model,
}

impl Model {
  pub fn load(file_name: &str) -> Model {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    return Model {
      raw: unsafe { crate::ffi::LoadModel(file_name.as_ptr()) },
    };
  }

  pub fn material(&self, index: usize) -> &crate::ffi::Material {
    return unsafe { &*self.raw.materials.add(index) };
  }

  pub fn mut_material(&mut self, index: usize) -> &mut crate::ffi::Material {
    return unsafe { &mut *self.raw.materials.add(index) };
  }

  pub fn update_animation(&self, anim: crate::model_animation::ModelAnimation, frame: i32) {
    unsafe { crate::ffi::UpdateModelAnimation(self.raw, anim.raw, frame) };
  }

  pub fn draw_ex(
    &self,
    position: Vector3,
    rotation_axis: Vector3,
    rotation_angle: f32,
    scale: Vector3,
    tint: Color,
  ) {
    unsafe {
      crate::ffi::DrawModelEx(
        self.raw,
        position,
        rotation_axis,
        rotation_angle,
        scale,
        tint,
      );
    }
  }
}

impl Drop for Model {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadModel(self.raw) }
  }
}
