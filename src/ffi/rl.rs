unsafe extern "C" {
  pub fn rlPushMatrix();
  pub fn rlPopMatrix();
  pub fn rlTranslatef(x: f32, y: f32, z: f32);
}
