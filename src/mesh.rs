#[derive(Clone)]
/// Mesh struct
pub struct Mesh {
  pub(crate) raw: crate::ffi::Mesh,
}

impl Mesh {
  /// Get model from generated mesh (default material)
  pub fn to_model(&self) -> crate::model::Model {
    let raw = unsafe { crate::ffi::LoadModelFromMesh(self.raw) };

    return crate::model::Model { raw };
  }

  /// Upload mesh vertex data in GPU and provide VAO/VBO ids
  pub fn upload(&mut self, dynamic: bool) {
    unsafe { crate::ffi::UploadMesh(&mut self.raw, dynamic) };
  }
}
