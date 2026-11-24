use crate::{color::Color, prelude::Vector2, rectangle::Rectangle};

unsafe extern "C" {
  // Set texture and rectangle to be used on shapes drawing
  // pub fn SetShapesTexture(texture: Texture, rec: Rectangle);
  // pub fn GetShapesTexture() -> Texture;
  // pub fn GetShapesTextureRectangle() -> Rectangle;

  // Basic shapes drawing functions
  pub fn DrawPixelV(position: Vector2, color: Color);
  pub fn DrawLineV(start_pos: Vector2, end_pos: Vector2, color: Color);
  pub fn DrawLineStrip(points: *const Vector2, point_count: i32, color: Color);
  pub fn DrawLineDashed(
    start_pos: Vector2,
    end_pos: Vector2,
    dash_size: i32,
    space_size: i32,
    color: Color,
  );
  pub fn DrawCircleSector(
    center: Vector2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: Color,
  );
  pub fn DrawCircleSectorLines(
    center: Vector2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: Color,
  );
  pub fn DrawCircleSectorLinesEx(
    center: Vector2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    thick: f32,
    color: Color,
  );
  pub fn DrawCircleGradient(center: Vector2, radius: f32, inner: Color, outer: Color);
  pub fn DrawCircleLinesV(center: Vector2, radius: f32, color: Color);
  pub fn DrawEllipseV(center: Vector2, radius_h: f32, radius_v: f32, color: Color);
  pub fn DrawEllipseLinesV(center: Vector2, radius_h: f32, radius_v: f32, color: Color);
  // pub fn DrawEllipseLinesEx(center: Vector2, radiusH: f32, radiusV: f32, thick: f32, color: Color);
  pub fn DrawRing(
    center: Vector2,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: Color,
  );
  pub fn DrawRingLines(
    center: Vector2,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: Color,
  );
  // pub fn DrawRingLinesEx(center: Vector2, innerRadius: f32, outerRadius: f32, startAngle: f32, endAngle: f32, segments: i32, thick: f32, color: Color);
  pub fn DrawRectanglePro(rec: Rectangle, origin: Vector2, rotation: f32, color: Color);
  pub fn DrawRectangleGradientEx(
    rec: Rectangle,
    top_left: Color,
    bottom_left: Color,
    bottom_right: Color,
    top_right: Color,
  );
  pub fn DrawRectangleLines(pos_x: i32, pos_y: i32, width: i32, height: i32, color: Color);
  pub fn DrawRectangleLinesEx(rec: Rectangle, line_thick: f32, color: Color);
  pub fn DrawRectangleRounded(rec: Rectangle, roundness: f32, segments: i32, color: Color);
  pub fn DrawRectangleRoundedLines(rec: Rectangle, roundness: f32, segments: i32, color: Color);
  pub fn DrawRectangleRoundedLinesEx(
    rec: Rectangle,
    roundness: f32,
    segments: i32,
    line_thick: f32,
    color: Color,
  );
  pub fn DrawTriangleGradient(
    v1: Vector2,
    v2: Vector2,
    v3: Vector2,
    c1: Color,
    c2: Color,
    c3: Color,
  );
  pub fn DrawTriangleLines(v1: Vector2, v2: Vector2, v3: Vector2, color: Color);
  // pub fn DrawTriangleLinesEx(v1: Vector2, v2: Vector2, v3: Vector2, line_thick: f32, color: Color);
  // pub fn DrawTriangleFan(points: *const Vector2, point_count: i32, color: Color);
  pub fn DrawTriangleStrip(points: *const Vector2, point_count: i32, color: Color);
  pub fn DrawPoly(center: Vector2, sides: i32, radius: f32, rotation: f32, color: Color);
  pub fn DrawPolyLines(center: Vector2, sides: i32, radius: f32, rotation: f32, color: Color);
  pub fn DrawPolyLinesEx(
    center: Vector2,
    sides: i32,
    radius: f32,
    rotation: f32,
    line_thick: f32,
    color: Color,
  );

  // Splines drawing functions
  pub fn DrawSplineLinear(points: *const Vector2, point_count: i32, thick: f32, color: Color);
  pub fn DrawSplineBasis(points: *const Vector2, point_count: i32, thick: f32, color: Color);
  pub fn DrawSplineCatmullRom(points: *const Vector2, point_count: i32, thick: f32, color: Color);
  pub fn DrawSplineBezierQuadratic(
    points: *const Vector2,
    point_count: i32,
    thick: f32,
    color: Color,
  );
  pub fn DrawSplineBezierCubic(points: *const Vector2, point_count: i32, thick: f32, color: Color);
  // pub fn DrawSplineSegmentLinear(p1: Vector2, p2: Vector2, thick: f32, color: Color);
  // pub fn DrawSplineSegmentBasis(p1: Vector2, p2: Vector2, p3: Vector2, p4: Vector2, thick: f32, color: Color);
  // pub fn DrawSplineSegmentCatmullRom(p1: Vector2, p2: Vector2, p3: Vector2, p4: Vector2, thick: f32, color: Color);
  // pub fn DrawSplineSegmentBezierQuadratic(p1: Vector2, c2: Vector2, p3: Vector2, thick: f32, color: Color);
  // pub fn DrawSplineSegmentBezierCubic(p1: Vector2, c2: Vector2, c3: Vector2, p4: Vector2, thick: f32, color: Color);

  // Spline segment point evaluation functions, for a given t [0.0 .. 1.0]
  pub fn GetSplinePointLinear(start_pos: Vector2, end_pos: Vector2, t: f32) -> Vector2;
  pub fn GetSplinePointBasis(p1: Vector2, p2: Vector2, p3: Vector2, p4: Vector2, t: f32)
    -> Vector2;
  pub fn GetSplinePointCatmullRom(
    p1: Vector2,
    p2: Vector2,
    p3: Vector2,
    p4: Vector2,
    t: f32,
  ) -> Vector2;
  pub fn GetSplinePointBezierQuad(p1: Vector2, c2: Vector2, p3: Vector2, t: f32) -> Vector2;
  pub fn GetSplinePointBezierCubic(
    p1: Vector2,
    c2: Vector2,
    c3: Vector2,
    p4: Vector2,
    t: f32,
  ) -> Vector2;

  // Basic shapes collision detection functions
  // pub fn CheckCollisionCircleLine(center: Vector2, radius: f32, p1: Vector2, p2: Vector2) -> bool;
  // pub fn CheckCollisionPointTriangle(point: Vector2, p1: Vector2, p2: Vector2, p3: Vector2) -> bool;
  // pub fn CheckCollisionPointPoly(point: Vector2<f32>, points: *const Vector2<f32>, point_count: i32) -> bool;
  // pub fn CheckCollisionLines(start_pos1: Vector2<f32>, end_pos1: Vector2<f32>, start_pos2: Vector2<f32>, end_pos2: Vector2<f32>, collision_point: *mut Vector2<f32>) -> bool;
}
