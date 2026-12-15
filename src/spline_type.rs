/// Spline type
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum SplineType {
  /// Linear spline
  Linear,

  /// Basis spline
  Basis,

  /// Catmull rom spline
  CatmullRom,

  /// Bezier quadratic spline
  BezierQuadratic,

  /// Bezier cubic spline
  BezierCubic,
}
