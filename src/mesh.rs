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

  /// Update mesh vertex data in GPU for a specific buffer index
  pub fn update_buffer<T>(&self, index: i32, data: *const T, data_size: i32, offset: i32) {
    unsafe { crate::ffi::UpdateMeshBuffer(self.raw, index, data.cast(), data_size, offset) };
  }
}

impl Drop for Mesh {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadMesh(self.raw) };
  }
}
