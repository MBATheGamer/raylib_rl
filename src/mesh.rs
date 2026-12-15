#[derive(Clone)]
/// Mesh, vertex data and vao/vbo
pub struct Mesh {
  pub(crate) raw: crate::ffi::Mesh,
}

impl Mesh {
  /// Generate polygonal mesh
  pub fn gen_poly(sides: std::ffi::c_int, radius: std::ffi::c_float) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshPoly(sides, radius) };

    return Mesh { raw };
  }

  /// Generate plane mesh (with subdivisions)
  pub fn gen_plane(width: f32, length: f32, res_x: i32, res_z: i32) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshPlane(width, length, res_x, res_z) };

    return Mesh { raw };
  }

  /// Generate cuboid mesh
  pub fn gen_cube(width: f32, height: f32, length: f32) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshCube(width, height, length) };

    return Mesh { raw };
  }

  /// Generate sphere mesh (standard sphere)
  pub fn gen_sphere(radius: f32, rings: i32, slices: i32) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshSphere(radius, rings, slices) };

    return Mesh { raw };
  }

  /// Generate half-sphere mesh (no bottom cap)
  pub fn gen_hemi_sphere(radius: f32, rings: i32, slices: i32) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshHemiSphere(radius, rings, slices) };

    return Mesh { raw };
  }

  // Generate cylinder mesh
  pub fn gen_cylinder(radius: f32, height: f32, slices: i32) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshCylinder(radius, height, slices) };

    return Mesh { raw };
  }

  /// Generate cone/pyramid mesh
  pub fn gen_cone(radius: f32, height: f32, slices: i32) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshCone(radius, height, slices) };

    return Mesh { raw };
  }

  /// Generate torus mesh
  pub fn gen_torus(radius: f32, size: f32, rad_seg: i32, sides: i32) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshTorus(radius, size, rad_seg, sides) };

    return Mesh { raw };
  }

  /// Generate trefoil knot mesh
  pub fn gen_knot(radius: f32, size: f32, rad_seg: i32, sides: i32) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshKnot(radius, size, rad_seg, sides) };

    return Mesh { raw };
  }

  /// Generate heightmap mesh from image data
  pub fn gen_heightmap(heightmap: crate::image::Image, size: crate::vector3::Vector3) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshHeightmap(heightmap.raw, size) };

    return Mesh { raw };
  }

  /// Generate cubes-based map mesh from image data
  pub fn gen_cubicmap(cubicmap: crate::image::Image, cube_size: crate::vector3::Vector3) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshCubicmap(cubicmap.raw, cube_size) };

    return Mesh { raw };
  }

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

  /// Draw a 3d mesh with material and transform
  pub fn draw(&self, material: crate::ffi::Material, transform: crate::matrix::Matrix) {
    unsafe { crate::ffi::DrawMesh(self.raw, material, transform) };
  }

  /// Draw multiple mesh instances with material and different transforms
  pub fn draw_instanced(
    &self,
    material: crate::ffi::Material,
    transforms: &[crate::matrix::Matrix],
  ) {
    unsafe {
      crate::ffi::DrawMeshInstanced(
        self.raw,
        material,
        transforms.as_ptr(),
        transforms.len() as i32,
      )
    };
  }

  /// Compute mesh bounding box limits
  pub fn bounding_box(&self) -> crate::bounding_box::BoundingBox {
    return unsafe { crate::ffi::GetMeshBoundingBox(self.raw) };
  }

  /// Compute mesh tangents
  pub fn gen_tangents(&mut self) {
    unsafe { crate::ffi::GenMeshTangents(&mut self.raw) };
  }

  /// Export mesh data to file, returns true on success
  pub fn export(&self, file_name: &str) -> bool {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::ExportMesh(self.raw, file_name.as_ptr()) };
  }
}

impl Drop for Mesh {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadMesh(self.raw) };
  }
}
