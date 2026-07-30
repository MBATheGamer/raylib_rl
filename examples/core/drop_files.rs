use raylib_rl::prelude::*;

fn main() {
  const MAX_FILEPATH_RECORDED: usize = 4096;

  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - drop files",
  );

  let mut file_paths: Vec<String> = vec![];

  window.set_target_fps(60);

  while !window.should_close() {
    if window.is_file_dropped() {
      let dropped_files = window.load_dropped_files();

      for path in dropped_files.get_paths() {
        if file_paths.len() < (MAX_FILEPATH_RECORDED - 1) {
          file_paths.push(path);
        }
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      if file_paths.is_empty() {
        Text::new("Drop your files to this window!", 20).draw(100, 40, DARKGRAY);
      } else {
        Text::new("Dropped files:", 20).draw(100, 40, DARKGRAY);

        for i in 0..file_paths.len() as i32 {
          if i % 2 == 0 {
            Rectangle::new(0.0, 85.0 + 40.0 * i as f32, SCREEN_WIDTH as f32, 40.0)
              .draw(LIGHTGRAY.fade(0.5));
          } else {
            Rectangle::new(0.0, 85.0 + 40.0 * i as f32, SCREEN_WIDTH as f32, 40.0)
              .draw(LIGHTGRAY.fade(0.3));
          }
          Text::new(&file_paths[i as usize], 10).draw(120, 100 + 40 * i, BLACK);
        }

        Text::new("Drop new files...", 20).draw(100, 110 + 40 * file_paths.len() as i32, DARKGRAY);
      }
    });
  }
}
