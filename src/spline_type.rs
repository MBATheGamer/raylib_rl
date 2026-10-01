#[derive(Clone, Copy)]
pub enum SplineType {
  Linear,
  Basis,
  CatmullRom,
  BezierQuadratic,
  BezierCubic,
}
