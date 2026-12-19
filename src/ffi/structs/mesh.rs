#[repr(C)]
#[derive(Clone, Copy)]
/// Mesh, vertex data and vao/vbo
pub struct Mesh {
  /// Number of vertices stored in arrays
  pub(crate) vertex_count: std::ffi::c_int,

  /// Number of triangles stored (indexed or not)
  pub(crate) triangle_count: std::ffi::c_int,

  // Vertex attributes data
  /// Vertex position (XYZ - 3 components per vertex) (shader-location = 0)
  pub(crate) vertices: *mut std::ffi::c_float,

  /// Vertex texture coordinates (UV - 2 components per vertex) (shader-location = 1)
  pub(crate) texcoords: *mut std::ffi::c_float,

  /// Vertex texture second coordinates (UV - 2 components per vertex) (shader-location = 5)
  pub(crate) texcoords2: *mut std::ffi::c_float,

  /// Vertex normals (XYZ - 3 components per vertex) (shader-location = 2)
  pub(crate) normals: *mut std::ffi::c_float,

  /// Vertex tangents (XYZW - 4 components per vertex) (shader-location = 4)
  pub(crate) tangents: *mut std::ffi::c_float,

  /// Vertex colors (RGBA - 4 components per vertex) (shader-location = 3)
  pub(crate) colors: *mut std::ffi::c_uchar,

  /// Vertex indices (in case vertex data comes indexed)
  pub(crate) indices: *mut std::ffi::c_ushort,

  // Skin data for animation
  /// Number of bones (MAX: 256 bones)
  pub(crate) bone_count: std::ffi::c_int,

  /// Vertex bone indices, up to 4 bones influence by vertex (skinning) (shader-location = 6)
  pub(crate) bone_indices: *mut std::ffi::c_uchar,

  /// Vertex bone weight, up to 4 bones influence by vertex (skinning) (shader-location = 7)
  pub(crate) bone_weights: *mut std::ffi::c_float,

  // Runtime animation vertex data (CPU skinning)
  // NOTE: In case of GPU skinning, not used, pointers are NULL
  /// Animated vertex positions (after bones transformations)
  pub(crate) anim_vertices: *mut std::ffi::c_float,

  /// Animated normals (after bones transformations)
  pub(crate) anim_normals: *mut std::ffi::c_float,

  // OpenGL identifiers
  /// OpenGL Vertex Array Object id
  pub(crate) vao_id: std::ffi::c_uint,

  /// OpenGL Vertex Buffer Objects id (default vertex data)
  pub(crate) vbo_id: *mut std::ffi::c_uint,
}

impl Mesh {
  /// Get model from generated mesh (default material)
  pub fn to_model(&self) -> crate::model::Model {
    let raw = unsafe { crate::ffi::LoadModelFromMesh(*self) };

    return crate::model::Model { raw };
  }

  /// Upload mesh vertex data in GPU and provide VAO/VBO ids
  pub fn upload(&mut self, dynamic: bool) {
    unsafe { crate::ffi::UploadMesh(&mut *self, dynamic) };
  }

  /// Update mesh vertex data in GPU for a specific buffer index
  pub fn update_buffer<T>(&self, index: i32, data: *const T, data_size: i32, offset: i32) {
    unsafe { crate::ffi::UpdateMeshBuffer(*self, index, data.cast(), data_size, offset) };
  }

  /// Draw a 3d mesh with material and transform
  pub fn draw(&self, material: crate::ffi::Material, transform: crate::matrix::Matrix) {
    unsafe { crate::ffi::DrawMesh(*self, material, transform) };
  }

  /// Draw multiple mesh instances with material and different transforms
  pub fn draw_instanced(
    &self,
    material: crate::ffi::Material,
    transforms: &[crate::matrix::Matrix],
  ) {
    unsafe {
      crate::ffi::DrawMeshInstanced(
        *self,
        material,
        transforms.as_ptr(),
        transforms.len() as i32,
      )
    };
  }

  /// Compute mesh bounding box limits
  pub fn bounding_box(&self) -> crate::bounding_box::BoundingBox {
    return unsafe { crate::ffi::GetMeshBoundingBox(*self) };
  }

  /// Compute mesh tangents
  pub fn gen_tangents(&mut self) {
    unsafe { crate::ffi::GenMeshTangents(&mut *self) };
  }

  /// Export mesh data to file, returns true on success
  pub fn export(&self, file_name: &str) -> bool {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::ExportMesh(*self, file_name.as_ptr()) };
  }
}
