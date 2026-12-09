#[derive(Clone)]
/// Mesh struct
pub struct Mesh {
  pub(crate) raw: crate::ffi::Mesh,
}

impl Mesh {
  pub fn to_model(&self) -> crate::model::Model {
    let raw = unsafe { crate::ffi::LoadModelFromMesh(self.raw) };

    return crate::model::Model { raw };
  }
}
