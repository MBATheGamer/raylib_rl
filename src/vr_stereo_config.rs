#[repr(C)]
#[derive(Clone, Copy, Default)]
/// VrStereoConfig, VR stereo rendering configuration for simulator
pub struct VrStereoConfig {
  /// VR projection matrices (per eye)
  pub(crate) projection: [crate::prelude::Matrix; 2],

  /// VR view offset matrices (per eye)
  pub(crate) view_offset: [crate::prelude::Matrix; 2],

  /// VR left lens center
  pub(crate) left_lens_center: [std::ffi::c_float; 2],

  /// VR right lens center
  pub(crate) right_lens_center: [std::ffi::c_float; 2],

  /// VR left screen center
  pub(crate) left_screen_center: [std::ffi::c_float; 2],

  /// VR right screen center
  pub(crate) right_screen_center: [std::ffi::c_float; 2],

  /// VR distortion scale
  pub(crate) scale: [std::ffi::c_float; 2],

  /// VR distortion scale in
  pub(crate) scale_in: [std::ffi::c_float; 2],
}

impl VrStereoConfig {
  /// Load VR stereo config for VR simulator device parameters
  pub fn load(device: crate::prelude::VrDeviceInfo) -> VrStereoConfig {
    let mut config = VrStereoConfig::default();

    if crate::gl_version::GlVersion::get() != crate::gl_version::GlVersion::Opengl11 {
      // Compute aspect ratio
      let aspect = (device.h_resolution as f32 * 0.5) / device.v_resolution as f32;

      // Compute lens parameters
      let lens_shift = (device.h_screen_size * 0.25 - device.lens_separation_distance * 0.5)
        / device.h_screen_size;
      config.left_lens_center[0] = 0.25 + lens_shift;
      config.left_lens_center[1] = 0.5;
      config.right_lens_center[0] = 0.75 - lens_shift;
      config.right_lens_center[1] = 0.5;
      config.left_screen_center[0] = 0.25;
      config.left_screen_center[1] = 0.5;
      config.right_screen_center[0] = 0.75;
      config.right_screen_center[1] = 0.5;

      // Compute distortion scale parameters
      // NOTE: To get lens max radius, lensShift must be normalized to [-1..1]
      let lens_radius = (-1.0 - 4.0 * lens_shift).abs();
      let lens_radius_sq = lens_radius * lens_radius;
      let distortion_scale = device.lens_distortion_values[0]
        + device.lens_distortion_values[1] * lens_radius_sq
        + device.lens_distortion_values[2] * lens_radius_sq * lens_radius_sq
        + device.lens_distortion_values[3] * lens_radius_sq * lens_radius_sq * lens_radius_sq;

      let norm_screen_width = 0.5;
      let norm_screen_height = 1.0;
      config.scale_in[0] = 2.0 / norm_screen_width;
      config.scale_in[1] = 2.0 / norm_screen_height / aspect;
      config.scale[0] = norm_screen_width * 0.5 / distortion_scale;
      config.scale[1] = norm_screen_height * 0.5 * aspect / distortion_scale;

      // Fovy is normally computed with: 2*atan2f(device.vScreenSize, 2*device.eyeToScreenDistance)
      // ...but with lens distortion it is increased (see Oculus SDK Documentation)
      let fovy =
        2.0 * (device.v_screen_size * 0.5 * distortion_scale).atan2(device.eye_to_screen_distance);

      // Compute camera projection matrices
      let proj_offset = 4.0 * lens_shift; // Scaled to projection space coordinates [-1..1]
      let proj = crate::prelude::Matrix::perspective(
        fovy as f64,
        aspect as f64,
        unsafe { crate::ffi::rlGetCullDistanceNear() },
        unsafe { crate::ffi::rlGetCullDistanceFar() },
      );

      config.projection[0] = proj * crate::prelude::Matrix::translate(proj_offset, 0.0, 0.0);
      config.projection[1] = proj * crate::prelude::Matrix::translate(-proj_offset, 0.0, 0.0);

      // Compute camera transformation matrices
      // NOTE: Camera movement might seem more natural if modelling the head
      // Axis of rotation is the base of the head, so adding some y (base of head
      // to eye level and -z (center of head to eye protrusion) to the camera
      // positions
      config.view_offset[0] =
        crate::prelude::Matrix::translate(device.interpupillary_distance * 0.5, 0.075, 0.045);
      config.view_offset[1] =
        crate::prelude::Matrix::translate(-device.interpupillary_distance * 0.5, 0.075, 0.045);
    } else {
      crate::prelude::TraceLogLevel::Warning
        .show_message("RLGL: VR Simulator not supported on OpenGL 1.1");
    }

    return config;
  }

  /// Get VR projection matrices (per eye)
  pub fn projection(&self) -> &[crate::prelude::Matrix; 2] {
    return &self.projection;
  }

  /// Get VR projection matrices (per eye) as mutable reference
  pub fn projection_mut(&mut self) -> &mut [crate::prelude::Matrix; 2] {
    return &mut self.projection;
  }

  /// Get VR view offset matrices (per eye)
  pub fn view_offset(&self) -> &[crate::prelude::Matrix; 2] {
    return &self.view_offset;
  }

  /// Get VR view offset matrices (per eye) as mutable reference
  pub fn view_offset_mut(&mut self) -> &mut [crate::prelude::Matrix; 2] {
    return &mut self.view_offset;
  }

  /// Get VR left lens center
  pub fn left_lens_center(&self) -> &[f32; 2] {
    return &self.left_lens_center;
  }

  /// Get VR left lens center as mutable reference
  pub fn left_lens_center_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.left_lens_center;
  }

  /// Get VR right lens center
  pub fn right_lens_center(&self) -> &[f32; 2] {
    return &self.right_lens_center;
  }

  /// Get VR right lens center as mutable reference
  pub fn right_lens_center_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.right_lens_center;
  }

  /// Get VR left screen center
  pub fn left_screen_center(&self) -> &[f32; 2] {
    return &self.left_screen_center;
  }

  /// Get VR left screen center as mutable reference
  pub fn left_screen_center_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.left_screen_center;
  }

  /// Get VR right screen center
  pub fn right_screen_center(&self) -> &[f32; 2] {
    return &self.right_screen_center;
  }

  /// Get VR right screen center as mutable reference
  pub fn right_screen_center_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.right_screen_center;
  }

  /// Get VR distortion scale
  pub fn scale(&self) -> &[f32; 2] {
    return &self.scale;
  }

  /// Get VR distortion scale as mutable reference
  pub fn scale_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.scale;
  }

  /// Get VR distortion scale in
  pub fn scale_in(&self) -> &[f32; 2] {
    return &self.scale_in;
  }

  /// Get VR distortion scale in as mutable reference
  pub fn scale_in_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.scale_in;
  }

  /// Stereo rendering (requires VR simulator)
  pub fn vr_mode<Fn: FnOnce()>(&self, fun: Fn) {
    // BeginVrStereoMode(self)
    unsafe { crate::ffi::rlEnableStereoRender() };

    // Set stereo render matrices
    unsafe { crate::ffi::rlSetMatrixProjectionStereo(self.projection[0], self.projection[1]) };
    unsafe { crate::ffi::rlSetMatrixViewOffsetStereo(self.view_offset[0], self.view_offset[1]) };

    fun();

    // EndVrStereoMode()
    unsafe { crate::ffi::rlDisableStereoRender() };
  }
}
