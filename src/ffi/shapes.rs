unsafe extern "C" {
  // Set texture and rectangle to be used on shapes drawing
  pub fn SetShapesTexture(texture: super::Texture, rec: crate::rectangle::Rectangle);
  pub fn GetShapesTexture() -> super::Texture;
  pub fn GetShapesTextureRectangle() -> crate::rectangle::Rectangle;

  // Basic shapes drawing functions
  pub fn DrawPixelV(position: crate::vector2::Vector2, color: crate::color::Color);
  pub fn DrawLineV(
    start_pos: crate::vector2::Vector2,
    end_pos: crate::vector2::Vector2,
    color: crate::color::Color,
  );
  pub fn DrawLineStrip(
    points: *const crate::vector2::Vector2,
    point_count: i32,
    color: crate::color::Color,
  );
  pub fn DrawLineDashed(
    start_pos: crate::vector2::Vector2,
    end_pos: crate::vector2::Vector2,
    dash_size: i32,
    space_size: i32,
    color: crate::color::Color,
  );
  pub fn DrawCircleSector(
    center: crate::vector2::Vector2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: crate::color::Color,
  );
  pub fn DrawCircleSectorLines(
    center: crate::vector2::Vector2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: crate::color::Color,
  );
  pub fn DrawCircleSectorLinesEx(
    center: crate::vector2::Vector2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawCircleGradient(
    center: crate::vector2::Vector2,
    radius: f32,
    inner: crate::color::Color,
    outer: crate::color::Color,
  );
  pub fn DrawCircleLinesV(center: crate::vector2::Vector2, radius: f32, color: crate::color::Color);
  pub fn DrawEllipseV(
    center: crate::vector2::Vector2,
    radius_h: f32,
    radius_v: f32,
    color: crate::color::Color,
  );
  pub fn DrawEllipseLinesV(
    center: crate::vector2::Vector2,
    radius_h: f32,
    radius_v: f32,
    color: crate::color::Color,
  );
  pub fn DrawEllipseLinesEx(
    center: crate::vector2::Vector2,
    radiusH: f32,
    radiusV: f32,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawRing(
    center: crate::vector2::Vector2,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: crate::color::Color,
  );
  pub fn DrawRingLines(
    center: crate::vector2::Vector2,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: crate::color::Color,
  );
  pub fn DrawRingLinesEx(
    center: crate::vector2::Vector2,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawRectanglePro(
    rec: crate::rectangle::Rectangle,
    origin: crate::vector2::Vector2,
    rotation: f32,
    color: crate::color::Color,
  );
  pub fn DrawRectangleGradientEx(
    rec: crate::rectangle::Rectangle,
    top_left: crate::color::Color,
    bottom_left: crate::color::Color,
    bottom_right: crate::color::Color,
    top_right: crate::color::Color,
  );
  pub fn DrawRectangleLines(
    pos_x: i32,
    pos_y: i32,
    width: i32,
    height: i32,
    color: crate::color::Color,
  );
  pub fn DrawRectangleLinesEx(
    rec: crate::rectangle::Rectangle,
    line_thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawRectangleRounded(
    rec: crate::rectangle::Rectangle,
    roundness: f32,
    segments: i32,
    color: crate::color::Color,
  );
  pub fn DrawRectangleRoundedLines(
    rec: crate::rectangle::Rectangle,
    roundness: f32,
    segments: i32,
    color: crate::color::Color,
  );
  pub fn DrawRectangleRoundedLinesEx(
    rec: crate::rectangle::Rectangle,
    roundness: f32,
    segments: i32,
    line_thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawTriangleGradient(
    v1: crate::vector2::Vector2,
    v2: crate::vector2::Vector2,
    v3: crate::vector2::Vector2,
    c1: crate::color::Color,
    c2: crate::color::Color,
    c3: crate::color::Color,
  );
  pub fn DrawTriangleLines(
    v1: crate::vector2::Vector2,
    v2: crate::vector2::Vector2,
    v3: crate::vector2::Vector2,
    color: crate::color::Color,
  );
  pub fn DrawTriangleLinesEx(
    v1: crate::vector2::Vector2,
    v2: crate::vector2::Vector2,
    v3: crate::vector2::Vector2,
    line_thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawTriangleFan(
    points: *const crate::vector2::Vector2,
    point_count: i32,
    color: crate::color::Color,
  );
  pub fn DrawTriangleStrip(
    points: *const crate::vector2::Vector2,
    point_count: i32,
    color: crate::color::Color,
  );
  pub fn DrawPoly(
    center: crate::vector2::Vector2,
    sides: i32,
    radius: f32,
    rotation: f32,
    color: crate::color::Color,
  );
  pub fn DrawPolyLines(
    center: crate::vector2::Vector2,
    sides: i32,
    radius: f32,
    rotation: f32,
    color: crate::color::Color,
  );
  pub fn DrawPolyLinesEx(
    center: crate::vector2::Vector2,
    sides: i32,
    radius: f32,
    rotation: f32,
    line_thick: f32,
    color: crate::color::Color,
  );

  // Splines drawing functions
  pub fn DrawSplineLinear(
    points: *const crate::vector2::Vector2,
    point_count: i32,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawSplineBasis(
    points: *const crate::vector2::Vector2,
    point_count: i32,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawSplineCatmullRom(
    points: *const crate::vector2::Vector2,
    point_count: i32,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawSplineBezierQuadratic(
    points: *const crate::vector2::Vector2,
    point_count: i32,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawSplineBezierCubic(
    points: *const crate::vector2::Vector2,
    point_count: i32,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawSplineSegmentLinear(
    p1: crate::vector2::Vector2,
    p2: crate::vector2::Vector2,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawSplineSegmentBasis(
    p1: crate::vector2::Vector2,
    p2: crate::vector2::Vector2,
    p3: crate::vector2::Vector2,
    p4: crate::vector2::Vector2,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawSplineSegmentCatmullRom(
    p1: crate::vector2::Vector2,
    p2: crate::vector2::Vector2,
    p3: crate::vector2::Vector2,
    p4: crate::vector2::Vector2,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawSplineSegmentBezierQuadratic(
    p1: crate::vector2::Vector2,
    c2: crate::vector2::Vector2,
    p3: crate::vector2::Vector2,
    thick: f32,
    color: crate::color::Color,
  );
  pub fn DrawSplineSegmentBezierCubic(
    p1: crate::vector2::Vector2,
    c2: crate::vector2::Vector2,
    c3: crate::vector2::Vector2,
    p4: crate::vector2::Vector2,
    thick: f32,
    color: crate::color::Color,
  );

  // Basic shapes collision detection functions
  // pub fn CheckCollisionCircleLine(center: Vector2, radius: f32, p1: Vector2, p2: Vector2) -> bool;
  // pub fn CheckCollisionPointTriangle(point: Vector2, p1: Vector2, p2: Vector2, p3: Vector2) -> bool;
  // pub fn CheckCollisionPointPoly(point: Vector2<f32>, points: *const Vector2<f32>, point_count: i32) -> bool;
  // pub fn CheckCollisionLines(start_pos1: Vector2<f32>, end_pos1: Vector2<f32>, start_pos2: Vector2<f32>, end_pos2: Vector2<f32>, collision_point: *mut Vector2<f32>) -> bool;
}
