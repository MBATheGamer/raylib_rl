unsafe extern "C" {
  // Basic geometric 3D shapes drawing functions
  pub fn DrawLine3D(
    start_pos: crate::vector3::Vector3,
    end_pos: crate::vector3::Vector3,
    color: crate::color::Color,
  );
  // pub fn DrawPoint3D(position: Vector3, color: Color);
  // pub fn DrawCircle3D(center: Vector3, radius: f32, rotation_axis: Vector3, rotation_angle: f32, color: Color);
  // pub fn DrawTriangle3D(v1: Vector3, v2: Vector3, v3: Vector3, color: Color);
  // pub fn DrawTriangleStrip3D(points: *const Vector3, point_count: i32, color: Color);
  pub fn DrawCube(
    position: crate::vector3::Vector3,
    width: f32,
    height: f32,
    length: f32,
    color: crate::color::Color,
  );
  // pub fn DrawCubeV(position: Vector3, size: Vector3, color: Color);
  pub fn DrawCubeWires(
    position: crate::vector3::Vector3,
    width: f32,
    height: f32,
    length: f32,
    color: crate::color::Color,
  );
  // pub fn DrawCubeWiresV(position: Vector3, size: Vector3, color: Color);
  pub fn DrawSphere(center_pos: crate::vector3::Vector3, radius: f32, color: crate::color::Color);
  // pub fn DrawSphereEx(center_pos: Vector3, radius: f32, rings: i32, slices: i32, color: Color);
  // pub fn DrawSphereWires(center_pos: Vector3, radius: f32, rings: i32, slices: i32, color: Color);
  // pub fn DrawCylinder(position: Vector3, radius_top: f32, radius_bottom: f32, height: f32, slices: i32, color: Color);
  // pub fn DrawCylinderEx(start_pos: Vector3, end_pos: Vector3, start_radius: f32, end_radius: f32, sides: i32, color: Color);
  // pub fn DrawCylinderWires(position: Vector3, radius_top: f32, radius_bottom: f32, height: f32, slices: i32, color: Color);
  // pub fn DrawCylinderWiresEx(start_pos: Vector3, end_pos: Vector3, start_radius: f32, end_radius: f32, sides: i32, color: Color);
  // pub fn DrawCapsule(start_pos: Vector3, end_pos: Vector3, radius: f32, slices: i32, rings: i32, color: Color);
  // pub fn DrawCapsuleWires(start_pos: Vector3, end_pos: Vector3, radius: f32, slices: i32, rings: i32, color: Color);
  pub fn DrawPlane(
    center_pos: crate::vector3::Vector3,
    size: crate::vector2::Vector2,
    color: crate::color::Color,
  );
  pub fn DrawRay(ray: crate::ray::Ray, color: crate::color::Color);
  pub fn DrawGrid(slices: i32, spacing: f32);

  // Model management functions
  pub fn LoadModel(file_name: *const i8) -> super::Model;
  // pub fn LoadModelFromMesh(mesh: Mesh) -> Model;
  // pub fn IsModelValid(model: Model) -> bool;
  pub fn UnloadModel(model: super::Model);
  // pub fn GetModelBoundingBox(model: Model) -> BoundingBox;

  // Model drawing functions
  //// pub fn DrawModelPoints(model: Model, position: Vector3, scale: f32, tint: Color);
  //// pub fn DrawModelPointsEx(model: Model, position: Vector3, rotation_axis: Vector3, rotation_angle: f32, scale: Vector3, tint: Color);
  // pub fn DrawModel(model: Model, position: Vector3, scale: f32, tint: Color);
  pub fn DrawModelEx(
    model: super::Model,
    position: crate::vector3::Vector3,
    rotation_axis: crate::vector3::Vector3,
    rotation_angle: f32,
    scale: crate::vector3::Vector3,
    tint: crate::color::Color,
  );
  // pub fn DrawModelWires(model: Model, position: Vector3, scale: f32, tint: Color);
  // pub fn DrawModelWiresEx(model: Model, position: Vector3, rotation_axis: Vector3, rotation_angle: f32, scale: Vector3, tint: Color);
  // pub fn DrawBoundingBox(bounding_box: BoundingBox, color: Color);
  pub fn DrawBillboard(
    camera: crate::camera_3d::Camera3D,
    texture: crate::texture::Texture,
    position: crate::vector3::Vector3,
    scale: f32,
    tint: crate::color::Color,
  );
  // pub fn DrawBillboardRec(camera: Camera3D, texture: Texture, source: Rectangle, position: Vector3, size: Vector2, tint: Color);
  pub fn DrawBillboardPro(
    camera: crate::camera_3d::Camera3D,
    texture: crate::texture::Texture,
    source: crate::rectangle::Rectangle,
    position: crate::vector3::Vector3,
    up: crate::vector3::Vector3,
    size: crate::vector2::Vector2,
    origin: crate::vector2::Vector2,
    rotation: f32,
    tint: crate::color::Color,
  );

  // Mesh management functions
  // pub fn UploadMesh(mesh: *mut Mesh, dynamic: bool);
  // pub fn UpdateMeshBuffer(mesh: Mesh, index: i32, data: *const c_void, data_size: i32, offset: i32);
  // pub fn UnloadMesh(mesh: Mesh);
  // pub fn DrawMesh(mesh: Mesh, material: Material, transform: Matrix);
  // pub fn DrawMeshInstanced(mesh: Mesh, material: Material, transforms: *const Matrix, instances: i32);
  // pub fn GetMeshBoundingBox(mesh: Mesh) -> BoundingBox;
  // pub fn GenMeshTangents(mesh: *mut Mesh);
  // pub fn ExportMesh(mesh: Mesh, file_name: *const i8) -> bool;
  // pub fn ExportMeshAsCode(mesh: Mesh, file_name: *const i8) -> bool;

  // Mesh generation functions
  // pub fn GenMeshPoly(sides: i32, radius: f32) -> Mesh;
  // pub fn GenMeshPlane(width: f32, length: f32, res_x: i32, res_z: i32) -> Mesh;
  // pub fn GenMeshCube(width: f32, height: f32, length: f32) -> Mesh;
  // pub fn GenMeshSphere(radius: f32, rings: i32, slices: i32) -> Mesh;
  // pub fn GenMeshHemiSphere(radius: f32, rings: i32, slices: i32) -> Mesh;
  // pub fn GenMeshCylinder(radius: f32, height: f32, slices: i32) -> Mesh;
  // pub fn GenMeshCone(radius: f32, height: f32, slices: i32) -> Mesh;
  // pub fn GenMeshTorus(radius: f32, size: f32, rad_seg: i32, sides: i32) -> Mesh;
  // pub fn GenMeshKnot(radius: f32, size: f32, rad_seg: i32, sides: i32) -> Mesh;
  // pub fn GenMeshHeightmap(heightmap: Image, size: Vector3) -> Mesh;
  // pub fn GenMeshCubicmap(cubicmap: Image, cube_size: Vector3) -> Mesh;

  // Material loading/unloading functions
  // pub fn LoadMaterials(file_name: *const i8, material_count: *mut i32) -> *mut Material;
  // pub fn LoadMaterialDefault() -> Material;
  // pub fn IsMaterialValid(material: Material) -> bool;
  // pub fn UnloadMaterial(material: Material);
  pub fn SetMaterialTexture(
    material: *mut super::Material,
    map_type: crate::material_map_index::MaterialMapIndex,
    texture: crate::texture::Texture,
  );
  // pub fn SetModelMeshMaterial(model: *mut Model, mesh_id: i32, material_id: i32);

  // Model animations loading/unloading functions
  //// pub fn UpdateModelAnimationBones(model: Model, anim: ModelAnimation, frame: i32);
  // pub fn UnloadModelAnimation(anim: crate::model_animation::ModelAnimation);
  pub fn LoadModelAnimations(
    file_name: *const i8,
    anim_count: *mut i32,
  ) -> *mut super::ModelAnimation;
  pub fn UpdateModelAnimation(model: super::Model, anim: super::ModelAnimation, frame: i32);
  // pub fn UpdateModelAnimationEx(model: Model, anim_a: ModelAnimation, frame_a: i32, anim_b: ModelAnimation, frame_b: i32, blend: f32);
  // pub fn UnloadModelAnimations(animations: *const ModelAnimation, anim_count: i32);
  // pub fn IsModelAnimationValid(model: Model, anim: ModelAnimation) -> bool;

  // Collision detection functions
  // pub fn CheckCollisionSpheres(center1: Vector3, radius1: f32, center2: Vector3, radius2: f32) -> bool;
  // pub fn CheckCollisionBoxes(box1: BoundingBox, box2: BoundingBox) -> bool;
  // pub fn CheckCollisionBoxSphere(bounding_box: BoundingBox, center: Vector3, radius: f32) -> bool;
  // pub fn GetRayCollisionSphere(ray: Ray, center: Vector3, radius: f32) -> RayCollision;
  pub fn GetRayCollisionBox(
    ray: crate::ray::Ray,
    bounding_box: crate::bounding_box::BoundingBox,
  ) -> crate::ray_collision::RayCollision;
  // pub fn GetRayCollisionMesh(ray: Ray, mesh: Mesh, transform: Matrix) -> RayCollision;
  // pub fn GetRayCollisionTriangle(ray: Ray, p1: Vector3, p2: Vector3, p3: Vector3) -> RayCollision;
  // pub fn GetRayCollisionQuad(ray: Ray, p1: Vector3, p2: Vector3, p3: Vector3, p4: Vector3) -> RayCollision;
}
