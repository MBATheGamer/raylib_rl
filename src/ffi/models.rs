unsafe extern "C" {
  // Basic geometric 3D shapes drawing functions
  pub fn DrawLine3D(
    start_pos: crate::vector3::Vector3,
    end_pos: crate::vector3::Vector3,
    color: crate::color::Color,
  );
  pub fn DrawPoint3D(position: crate::vector3::Vector3, color: crate::color::Color);
  pub fn DrawCircle3D(
    center: crate::vector3::Vector3,
    radius: std::ffi::c_float,
    rotation_axis: crate::vector3::Vector3,
    rotation_angle: std::ffi::c_float,
    color: crate::color::Color,
  );
  pub fn DrawTriangle3D(
    v1: crate::vector3::Vector3,
    v2: crate::vector3::Vector3,
    v3: crate::vector3::Vector3,
    color: crate::color::Color,
  );
  pub fn DrawTriangleStrip3D(
    points: *const crate::vector3::Vector3,
    point_count: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn DrawCube(
    position: crate::vector3::Vector3,
    width: std::ffi::c_float,
    height: std::ffi::c_float,
    length: std::ffi::c_float,
    color: crate::color::Color,
  );
  pub fn DrawCubeWires(
    position: crate::vector3::Vector3,
    width: std::ffi::c_float,
    height: std::ffi::c_float,
    length: std::ffi::c_float,
    color: crate::color::Color,
  );
  pub fn DrawSphereEx(
    center_pos: crate::vector3::Vector3,
    radius: std::ffi::c_float,
    rings: std::ffi::c_int,
    slices: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn DrawSphereWires(
    center_pos: crate::vector3::Vector3,
    radius: std::ffi::c_float,
    rings: std::ffi::c_int,
    slices: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn DrawCylinder(
    position: crate::vector3::Vector3,
    top_radius: std::ffi::c_float,
    bottom_radius: std::ffi::c_float,
    height: std::ffi::c_float,
    sides: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn DrawCylinderEx(
    start_pos: crate::vector3::Vector3,
    end_pos: crate::vector3::Vector3,
    start_radius: std::ffi::c_float,
    end_radius: std::ffi::c_float,
    sides: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn DrawCylinderWires(
    position: crate::vector3::Vector3,
    top_radius: std::ffi::c_float,
    bottom_radius: std::ffi::c_float,
    height: std::ffi::c_float,
    sides: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn DrawCylinderWiresEx(
    start_pos: crate::vector3::Vector3,
    end_pos: crate::vector3::Vector3,
    start_radius: std::ffi::c_float,
    end_radius: std::ffi::c_float,
    sides: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn DrawCapsule(
    start_pos: crate::vector3::Vector3,
    end_pos: crate::vector3::Vector3,
    radius: std::ffi::c_float,
    slices: std::ffi::c_int,
    rings: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn DrawCapsuleWires(
    start_pos: crate::vector3::Vector3,
    end_pos: crate::vector3::Vector3,
    radius: std::ffi::c_float,
    slices: std::ffi::c_int,
    rings: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn DrawPlane(
    center_pos: crate::vector3::Vector3,
    size: crate::vector2::Vector2,
    color: crate::color::Color,
  );
  pub fn DrawRay(ray: crate::ray::Ray, color: crate::color::Color);
  pub fn DrawGrid(slices: std::ffi::c_int, spacing: std::ffi::c_float);

  // Model management functions
  pub fn LoadModel(file_name: *const std::ffi::c_char) -> super::Model;
  pub fn LoadModelFromMesh(mesh: super::Mesh) -> super::Model;
  pub fn IsModelValid(model: super::Model) -> bool;
  pub fn UnloadModel(model: super::Model);
  pub fn GetModelBoundingBox(model: super::Model) -> crate::bounding_box::BoundingBox;

  // Model drawing functions
  pub fn DrawModel(
    model: super::Model,
    position: crate::vector3::Vector3,
    scale: std::ffi::c_float,
    tint: crate::color::Color,
  );
  pub fn DrawModelEx(
    model: super::Model,
    position: crate::vector3::Vector3,
    rotation_axis: crate::vector3::Vector3,
    rotation_angle: std::ffi::c_float,
    scale: crate::vector3::Vector3,
    tint: crate::color::Color,
  );
  pub fn DrawModelWires(
    model: super::Model,
    position: crate::vector3::Vector3,
    scale: std::ffi::c_float,
    tint: crate::color::Color,
  );
  pub fn DrawModelWiresEx(
    model: super::Model,
    position: crate::vector3::Vector3,
    rotation_axis: crate::vector3::Vector3,
    rotation_angle: std::ffi::c_float,
    scale: crate::vector3::Vector3,
    tint: crate::color::Color,
  );
  pub fn DrawBoundingBox(
    bounding_box: crate::bounding_box::BoundingBox,
    color: crate::color::Color,
  );
  pub fn DrawBillboardPro(
    camera: crate::camera_3d::Camera3D,
    texture: super::Texture,
    source: crate::rectangle::Rectangle,
    position: crate::vector3::Vector3,
    up: crate::vector3::Vector3,
    size: crate::vector2::Vector2,
    origin: crate::vector2::Vector2,
    rotation: std::ffi::c_float,
    tint: crate::color::Color,
  );

  // Mesh management functions
  pub fn UploadMesh(mesh: *mut super::Mesh, dynamic: bool);
  pub fn UpdateMeshBuffer(
    mesh: super::Mesh,
    index: std::ffi::c_int,
    data: *const std::ffi::c_void,
    data_size: std::ffi::c_int,
    offset: std::ffi::c_int,
  );
  pub fn UnloadMesh(mesh: super::Mesh);
  pub fn DrawMesh(mesh: super::Mesh, material: super::Material, transform: crate::matrix::Matrix);
  pub fn DrawMeshInstanced(
    mesh: super::Mesh,
    material: super::Material,
    transforms: *const crate::matrix::Matrix,
    instances: std::ffi::c_int,
  );
  pub fn GetMeshBoundingBox(mesh: super::Mesh) -> crate::bounding_box::BoundingBox;
  pub fn GenMeshTangents(mesh: *mut super::Mesh);
  pub fn ExportMesh(mesh: super::Mesh, file_name: *const std::ffi::c_char) -> bool;
  // pub fn ExportMeshAsCode(mesh: Mesh, file_name: *const i8) -> bool;

  // Mesh generation functions
  pub fn GenMeshPoly(sides: std::ffi::c_int, radius: std::ffi::c_float) -> super::Mesh;
  pub fn GenMeshPlane(
    width: std::ffi::c_float,
    length: std::ffi::c_float,
    res_x: std::ffi::c_int,
    res_z: std::ffi::c_int,
  ) -> super::Mesh;
  pub fn GenMeshCube(
    width: std::ffi::c_float,
    height: std::ffi::c_float,
    length: std::ffi::c_float,
  ) -> super::Mesh;
  pub fn GenMeshSphere(
    radius: std::ffi::c_float,
    rings: std::ffi::c_int,
    slices: std::ffi::c_int,
  ) -> super::Mesh;
  pub fn GenMeshHemiSphere(
    radius: std::ffi::c_float,
    rings: std::ffi::c_int,
    slices: std::ffi::c_int,
  ) -> super::Mesh;
  pub fn GenMeshCylinder(
    radius: std::ffi::c_float,
    height: std::ffi::c_float,
    slices: std::ffi::c_int,
  ) -> super::Mesh;
  pub fn GenMeshCone(
    radius: std::ffi::c_float,
    height: std::ffi::c_float,
    slices: std::ffi::c_int,
  ) -> super::Mesh;
  pub fn GenMeshTorus(
    radius: std::ffi::c_float,
    size: std::ffi::c_float,
    rad_seg: std::ffi::c_int,
    sides: std::ffi::c_int,
  ) -> super::Mesh;
  pub fn GenMeshKnot(
    radius: std::ffi::c_float,
    size: std::ffi::c_float,
    rad_seg: std::ffi::c_int,
    sides: std::ffi::c_int,
  ) -> super::Mesh;
  pub fn GenMeshHeightmap(heightmap: super::Image, size: crate::vector3::Vector3) -> super::Mesh;
  pub fn GenMeshCubicmap(cubicmap: super::Image, cube_size: crate::vector3::Vector3)
    -> super::Mesh;

  // Material loading/unloading functions
  pub fn LoadMaterials(
    file_name: *const std::ffi::c_char,
    material_count: *mut std::ffi::c_int,
  ) -> *mut super::Material;
  pub fn LoadMaterialDefault() -> super::Material;
  pub fn IsMaterialValid(material: super::Material) -> bool;
  pub fn UnloadMaterial(material: super::Material);
  pub fn SetMaterialTexture(
    material: *mut super::Material,
    map_type: crate::material_map_index::MaterialMapIndex,
    texture: super::Texture,
  );
  // pub fn SetModelMeshMaterial(model: *mut Model, mesh_id: i32, material_id: i32);

  // Model animations loading/unloading functions
  //// pub fn UpdateModelAnimationBones(model: Model, anim: ModelAnimation, frame: i32);
  // pub fn UnloadModelAnimation(anim: crate::model_animation::ModelAnimation);
  pub fn LoadModelAnimations(
    file_name: *const std::ffi::c_char,
    anim_count: *mut std::ffi::c_int,
  ) -> *mut super::ModelAnimation;
  pub fn UpdateModelAnimation(
    model: super::Model,
    anim: super::ModelAnimation,
    frame: std::ffi::c_float,
  );
  pub fn UpdateModelAnimationEx(
    model: super::Model,
    anim_a: super::ModelAnimation,
    frame_a: std::ffi::c_float,
    anim_b: super::ModelAnimation,
    frame_b: std::ffi::c_float,
    blend: std::ffi::c_float,
  );
  pub fn UnloadModelAnimations(
    animations: *const super::ModelAnimation,
    anim_count: std::ffi::c_int,
  );
  pub fn IsModelAnimationValid(model: super::Model, anim: super::ModelAnimation) -> bool;
}
