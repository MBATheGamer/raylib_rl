use crate::{color::Color, prelude::Vector2, rectangle_raw::RectangleRaw};

unsafe extern "C" {
  // pub fn SetShapesTexture(texture: Texture, source: Rectangle);
  // pub fn GetShapesTexture() -> Texture;
  // pub fn GetShapesTextureRectangle() -> Rectangle;

  // Basic shapes drawing functions
  // pub fn DrawPixel(pos_x: i32, pos_y: i32, color: Color);
  // pub fn DrawPixelV(position: Vector2<f32>, color: Color);
  // pub fn DrawLine(start_pos_x: i32, start_pos_y: i32, end_pos_x: i32, end_pos_y: i32, color: Color);
  // pub fn DrawLineV(start_pos: Vector2<f32>, end_pos: Vector2<f32>, color: Color);
  // pub fn DrawLineEx(start_pos: Vector2<f32>, end_pos: Vector2<f32>, thick: f32, color: Color);
  // pub fn DrawLineStrip(points: *const Vector2<f32>, point_count: i32, color: Color);
  // pub fn DrawLineBezier(start_pos: Vector2<f32>, end_pos: Vector2<f32>, thick: f32, color: Color);
  // pub fn DrawLineDashed(start_pos: Vector2<f32>, end_pos: Vector2<f32>, dash_size: i32, space_size: i32, color: Color);
  // pub fn DrawCircle(center_x: i32, center_y: i32, radius: f32, color: Color);
  // pub fn DrawCircleSector(center: Vector2<f32>, radius: f32, start_angle: f32, end_angle: f32, segments: i32, color: Color);
  // pub fn DrawCircleSectorLines(center: Vector2<f32>, radius: f32, start_angle: f32, end_angle: f32, segments: i32, color: Color,);
  // pub fn DrawCircleGradient(center_x: i32, center_y: i32, radius: f32, inner: Color, outer: Color);
  pub fn DrawCircleV(center: Vector2<f32>, radius: f32, color: Color);
  // pub fn DrawCircleLines(center_x: i32, center_y: i32, radius: f32, color: Color);
  // pub fn DrawCircleLinesV(center: Vector2<f32>, radius: f32, color: Color);
  // pub fn DrawEllipse(center_x: i32, center_y: i32, radius_h: f32, radius_v: f32, color: Color);
  // pub fn DrawEllipseV(center: Vector2<f32>, radius_h: f32, radius_v: f32, color: Color);
  // pub fn DrawEllipseLines(center_x: i32, center_y: i32, radius_h: f32, radius_v: f32, color: Color);
  // pub fn DrawEllipseLinesV(center: Vector2<f32>, radius_h: f32, radius_v: f32, color: Color);
  pub fn DrawRing(
    center: Vector2<f32>,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: Color,
  );
  // pub fn DrawRingLines(center: Vector2<f32>, inner_radius: f32, outer_radius: f32, start_angle: f32, end_angle: f32, segments: i32, color: Color);
  pub fn DrawRectangle(pos_x: i32, pos_y: i32, width: i32, height: i32, color: Color);
  // pub fn DrawRectangleV(position: Vector2<f32>, size: Vector2<f32>, color: Color);
  // pub fn DrawRectangleRec(rec: Rectangle, color: Color);
  // pub fn DrawRectanglePro(rec: Rectangle, origin: Vector2<f32>, rotation: f32, color: Color);
  // pub fn DrawRectangleGradientV(pos_x: i32, pos_y: i32, width: i32, height: i32, top: Color, bottom: Color);
  // pub fn DrawRectangleGradientH(pos_x: i32, pos_y: i32, width: i32, height: i32, left: Color, right: Color);
  // pub fn DrawRectangleGradientEx(rec: Rectangle, top_left: Color, bottom_left: Color, bottom_right: Color, top_right: Color);
  pub fn DrawRectangleLines(pos_x: i32, pos_y: i32, width: i32, height: i32, color: Color);
  // pub fn DrawRectangleLinesEx(rec: Rectangle, line_thick: f32, color: Color);
  pub fn DrawRectangleRounded(rec: RectangleRaw, roundness: f32, segments: i32, color: Color);
  // pub fn DrawRectangleRoundedLines(rec: Rectangle, roundness: f32, segments: i32, color: Color);
  // pub fn DrawRectangleRoundedLinesEx(rec: Rectangle, roundness: f32, segments: i32, line_thick: f32, color: Color);
  pub fn DrawTriangle(v1: Vector2<f32>, v2: Vector2<f32>, v3: Vector2<f32>, color: Color);
  // pub fn DrawTriangleLines(v1: Vector2<f32>, v2: Vector2<f32>, v3: Vector2<f32>, color: Color);
  // pub fn DrawTriangleFan(points: *const Vector2<f32>, point_count: i32, color: Color);
  // pub fn DrawTriangleStrip(points: *const Vector2<f32>, point_count: i32, color: Color);
  // pub fn DrawPoly(center: Vector2<f32>, sides: i32, radius: f32, rotation: f32, color: Color);
  // pub fn DrawPolyLines(center: Vector2<f32>, sides: i32, radius: f32, rotation: f32, color: Color);
  // pub fn DrawPolyLinesEx(center: Vector2<f32>, sides: i32, radius: f32, rotation: f32, line_thick: f32, color: Color);

  // Splines drawing functions
  // pub fn DrawSplineLinear(points: *const Vector2<f32>, point_count: i32, thick: f32, color: Color);
  // pub fn DrawSplineBasis(points: *const Vector2<f32>, point_count: i32, thick: f32, color: Color);
  // pub fn DrawSplineCatmullRom(points: *const Vector2<f32>, point_count: i32, thick: f32, color: Color);
  // pub fn DrawSplineBezierQuadratic(points: *const Vector2<f32>, point_count: i32, thick: f32, color: Color);
  // pub fn DrawSplineBezierCubic(points: *const Vector2<f32>, point_count: i32, thick: f32, color: Color);
  // pub fn DrawSplineSegmentLinear(p1: Vector2<f32>, p2: Vector2<f32>, thick: f32, color: Color);
  // pub fn DrawSplineSegmentBasis(p1: Vector2<f32>, p2: Vector2<f32>, p3: Vector2<f32>, p4: Vector2<f32>, thick: f32, color: Color);
  // pub fn DrawSplineSegmentCatmullRom(p1: Vector2<f32>, p2: Vector2<f32>, p3: Vector2<f32>, p4: Vector2<f32>, thick: f32, color: Color);
  // pub fn DrawSplineSegmentBezierQuadratic(p1: Vector2<f32>, c2: Vector2<f32>, p3: Vector2<f32>, thick: f32, color: Color);
  // pub fn DrawSplineSegmentBezierCubic(p1: Vector2<f32>, c2: Vector2<f32>, c3: Vector2<f32>, p4: Vector2<f32>, thick: f32, color: Color);

  // Spline segment point evaluation functions, for a given t [0.0 .. 1.0]
  // pub fn GetSplinePointLinear(start_pos: Vector2<f32>, end_pos: Vector2<f32>, t: f32) -> Vector2<f32>;
  // pub fn GetSplinePointBasis(p1: Vector2<f32>, p2: Vector2<f32>, p3: Vector2<f32>, p4: Vector2<f32>, t: f32) -> Vector2<f32>;
  // pub fn GetSplinePointCatmullRom(p1: Vector2<f32>, p2: Vector2<f32>, p3: Vector2<f32>, p4: Vector2<f32>, t: f32) -> Vector2<f32>;
  // pub fn GetSplinePointBezierQuad(p1: Vector2<f32>, c2: Vector2<f32>, p3: Vector2<f32>, t: f32) -> Vector2<f32>;
  // pub fn GetSplinePointBezierCubic(p1: Vector2<f32>, c2: Vector2<f32>, c3: Vector2<f32>, p4: Vector2<f32>, t: f32) -> Vector2<f32>;

  // Basic shapes collision detection functions
  // pub fn CheckCollisionRecs(rec1: Rectangle, rec2: Rectangle) -> bool;
  // pub fn CheckCollisionCircles(center1: Vector2<f32>, radius1: f32, center2: Vector2<f32>, radius2: f32) -> bool;
  // pub fn CheckCollisionCircleRec(center: Vector2<f32>, radius: f32, rec: Rectangle) -> bool;
  // pub fn CheckCollisionCircleLine(center: Vector2<f32>, radius: f32, p1: Vector2<f32>, p2: Vector2<f32>) -> bool;
  pub fn CheckCollisionPointRec(point: Vector2<f32>, rec: RectangleRaw) -> bool;
  // pub fn CheckCollisionPointCircle(point: Vector2<f32>, center: Vector2<f32>, radius: f32) -> bool;
  // pub fn CheckCollisionPointTriangle(point: Vector2<f32>, p1: Vector2<f32>, p2: Vector2<f32>, p3: Vector2<f32>) -> bool;
  // pub fn CheckCollisionPointLine(point: Vector2<f32>, p1: Vector2<f32>, p2: Vector2<f32>, threshold: i32) -> bool;
  // pub fn CheckCollisionPointPoly(point: Vector2<f32>, points: *const Vector2<f32>, point_count: i32) -> bool;
  // pub fn CheckCollisionLines(start_pos1: Vector2<f32>, end_pos1: Vector2<f32>, start_pos2: Vector2<f32>, end_pos2: Vector2<f32>, collision_point: *mut Vector2<f32>) -> bool;
  // pub fn GetCollisionRec(rec1: Rectangle, rec2: Rectangle) -> Rectangle;
}
