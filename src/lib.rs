#![allow(clippy::needless_return)]

#[cfg(all(feature = "desktop", feature = "mobile"))]
compile_error!("You can't use `desktop` and `mobile` features together");

pub mod prelude;

mod ffi;

mod rl;

mod file_extension;
mod lerp;
mod remap;

mod audio_device;
mod audio_stream;
mod automation_event;
mod automation_event_list;
mod billboard;
mod bounding_box;
mod camera_2d;
mod camera_3d;
mod capsule;
mod circle;
mod circle_3d;
mod codepoints;
mod color;
mod cube;
mod cylinder;
mod draw_call;
mod ellipse;
mod file;
mod file_path_list;
mod font;
mod gamepad;
mod glyph_info;
mod grid;
mod image;
mod line;
mod line_3d;
mod material;
mod material_map;
mod mesh;
mod model;
mod model_animations;
mod mouse;
mod music;
mod n_patch_info;
mod pixel;
mod plane;
mod point_3d;
mod polygon;
mod random;
mod ray;
mod ray_collision;
mod rectangle;
mod render_batch;
mod render_texture;
mod ring;
mod scissor;
mod shader;
mod sound;
mod sphere;
mod spline;
mod text;
mod texture;
mod touch;
mod triangle;
mod triangle_3d;
mod vertex_buffer;
mod vr_device_info;
mod vr_stereo_config;
mod wave;
mod window;

mod matrix;
mod quaternion;
mod vector2;
mod vector3;
mod vector4;

mod automation_event_type;
mod blend_mode;
mod camera_mode;
mod camera_projection;
mod config_flags;
mod cubemap_layout;
mod cull_mode;
mod draw_mode;
mod font_type;
mod gamepad_axis;
mod gamepad_button;
mod gesture;
mod gl_shader;
mod gl_version;
mod hash;
mod keyboard_key;
mod material_map_index;
mod matrix_mode;
mod mouse_button;
mod mouse_cursor;
mod n_patch_layout;
mod pixel_format;
mod shader_attribute_data_type;
mod shader_location_index;
mod shader_uniform_data_type;
mod spline_type;
mod texture_filter;
mod texture_wrap;
mod trace_log_level;

mod colors;

pub(crate) const SPLINE_SEGMENT_DIVISIONS: usize = 24;

pub(crate) const CAMERA_CULL_DISTANCE_NEAR: f64 = 0.05;
pub(crate) const CAMERA_CULL_DISTANCE_FAR: f64 = 4000.0;
pub(crate) const CAMERA_MOVE_SPEED: f32 = 5.4;
pub(crate) const CAMERA_ROTATION_SPEED: f32 = 0.03;
pub(crate) const CAMERA_PAN_SPEED: f32 = 2.0;
pub(crate) const CAMERA_MOUSE_MOVE_SENSITIVITY: f32 = 0.003;
pub(crate) const CAMERA_ORBITAL_SPEED: f32 = 0.5;
