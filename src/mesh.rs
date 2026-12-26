/// Mesh, vertex data and vao/vbo
pub struct Mesh {
  pub(crate) raw: crate::ffi::Mesh,
}

impl Mesh {
  /// Generate polygonal mesh
  pub fn gen_poly(sides: i32, radius: f32) -> Mesh {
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
  pub fn gen_heightmap(heightmap: &crate::image::Image, size: crate::vector3::Vector3) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshHeightmap(heightmap.raw, size) };

    return Mesh { raw };
  }

  /// Generate cubes-based map mesh from image data
  pub fn gen_cubicmap(cubicmap: &crate::image::Image, cube_size: crate::vector3::Vector3) -> Mesh {
    let raw = unsafe { crate::ffi::GenMeshCubicmap(cubicmap.raw, cube_size) };

    return Mesh { raw };
  }

  /// Get model from generated mesh (default material)
  pub fn into_model(self) -> crate::model::Model {
    let mesh = std::mem::ManuallyDrop::new(self);
    let raw = unsafe { crate::ffi::LoadModelFromMesh(mesh.raw) };

    return crate::model::Model { raw };
  }
}

impl Drop for Mesh {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadMesh(self.raw) };
  }
}

impl std::ops::Deref for Mesh {
  type Target = crate::ffi::Mesh;

  fn deref(&self) -> &crate::ffi::Mesh {
    return &self.raw;
  }
}

impl std::ops::DerefMut for Mesh {
  fn deref_mut(&mut self) -> &mut crate::ffi::Mesh {
    return &mut self.raw;
  }
}
