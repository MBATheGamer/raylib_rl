unsafe extern "C" {
  // Window-related functions
  pub fn InitWindow(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    title: *const std::ffi::c_char,
  );
  pub fn CloseWindow();
  pub fn WindowShouldClose() -> bool;
  pub fn IsWindowReady() -> bool;
  pub fn IsWindowFullscreen() -> bool;
  pub fn IsWindowHidden() -> bool;
  pub fn IsWindowMinimized() -> bool;
  pub fn IsWindowMaximized() -> bool;
  pub fn IsWindowFocused() -> bool;
  pub fn IsWindowResized() -> bool;
  pub fn IsWindowState(flag: crate::prelude::ConfigFlags) -> bool;
  pub fn SetWindowState(flags: crate::prelude::ConfigFlags);
  pub fn ClearWindowState(flags: crate::prelude::ConfigFlags);
  pub fn ToggleFullscreen();
  pub fn ToggleBorderlessWindowed();
  pub fn MaximizeWindow();
  pub fn MinimizeWindow();
  pub fn RestoreWindow();
  pub fn SetWindowIcon(image: super::Image);
  pub fn SetWindowIcons(images: *const super::Image, count: std::ffi::c_int);
  pub fn SetWindowTitle(title: *const std::ffi::c_char);
  pub fn SetWindowPosition(x: std::ffi::c_int, y: std::ffi::c_int);
  pub fn SetWindowMonitor(monitor: std::ffi::c_int);
  pub fn SetWindowMinSize(width: std::ffi::c_int, height: std::ffi::c_int);
  pub fn SetWindowMaxSize(width: std::ffi::c_int, height: std::ffi::c_int);
  pub fn SetWindowSize(width: std::ffi::c_int, height: std::ffi::c_int);
  pub fn SetWindowOpacity(opacity: std::ffi::c_float);
  pub fn SetWindowFocused();
  // pub fn GetWindowHandle() -> *mut c_void;
  pub fn GetScreenWidth() -> std::ffi::c_int;
  pub fn GetScreenHeight() -> std::ffi::c_int;
  pub fn GetRenderWidth() -> std::ffi::c_int;
  pub fn GetRenderHeight() -> std::ffi::c_int;
  pub fn GetMonitorCount() -> std::ffi::c_int;
  pub fn GetCurrentMonitor() -> std::ffi::c_int;
  pub fn GetMonitorPosition(monitor: std::ffi::c_int) -> crate::prelude::Vector2;
  pub fn GetMonitorWidth(monitor: std::ffi::c_int) -> std::ffi::c_int;
  pub fn GetMonitorHeight(monitor: std::ffi::c_int) -> std::ffi::c_int;
  pub fn GetMonitorPhysicalWidth(monitor: std::ffi::c_int) -> std::ffi::c_int;
  pub fn GetMonitorPhysicalHeight(monitor: std::ffi::c_int) -> std::ffi::c_int;
  pub fn GetMonitorRefreshRate(monitor: std::ffi::c_int) -> std::ffi::c_int;
  pub fn GetWindowPosition() -> crate::prelude::Vector2;
  pub fn GetWindowScaleDPI() -> crate::prelude::Vector2;
  pub fn GetMonitorName(monitor: std::ffi::c_int) -> *const std::ffi::c_char;
  pub fn SetClipboardText(text: *const std::ffi::c_char);
  pub fn GetClipboardText() -> *const std::ffi::c_char;
  pub fn GetClipboardImage() -> super::Image;
  pub fn EnableEventWaiting();
  pub fn DisableEventWaiting();

  // Cursor-related functions
  pub fn ShowCursor();
  pub fn HideCursor();
  pub fn IsCursorHidden() -> bool;
  pub fn EnableCursor();
  pub fn DisableCursor();
  pub fn IsCursorOnScreen() -> bool;

  // Drawing-related functions
  pub fn BeginDrawing();
  pub fn EndDrawing();
  pub fn EndMode2D();
  pub fn BeginMode3D(camera: crate::prelude::Camera3D);
  pub fn EndMode3D();
  pub fn BeginTextureMode(target: super::RenderTexture);
  pub fn EndTextureMode();
  pub fn BeginScissorMode(
    x: std::ffi::c_int,
    y: std::ffi::c_int,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
  );

  // Shader management functions
  // NOTE: Shader functionality is not available on OpenGL 1.1
  pub fn LoadShaderFromMemory(
    vs_code: *const std::ffi::c_char,
    fs_code: *const std::ffi::c_char,
  ) -> super::Shader;
  pub fn UnloadShader(shader: super::Shader);

  // Screen-space-related functions
  pub fn GetScreenToWorldRayEx(
    position: crate::prelude::Vector2,
    camera: crate::prelude::Camera3D,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
  ) -> crate::prelude::Ray;
  pub fn GetWorldToScreenEx(
    position: crate::prelude::Vector3,
    camera: crate::prelude::Camera3D,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
  ) -> crate::prelude::Vector2;
  pub fn GetWorldToScreen2D(
    position: crate::prelude::Vector2,
    camera: crate::prelude::Camera2D,
  ) -> crate::prelude::Vector2;
  pub fn GetScreenToWorld2D(
    position: crate::prelude::Vector2,
    camera: crate::prelude::Camera2D,
  ) -> crate::prelude::Vector2;

  // Timing-related functions
  pub fn SetTargetFPS(fps: std::ffi::c_int);
  pub fn GetFrameTime() -> std::ffi::c_float;
  pub fn GetTime() -> std::ffi::c_double;
  pub fn GetFPS() -> std::ffi::c_int;

  // Custom frame control functions
  pub fn SwapScreenBuffer();
  pub fn PollInputEvents();
  pub fn WaitTime(seconds: std::ffi::c_float);

  // Random values generation functions
  pub fn SetRandomSeed(seed: std::ffi::c_uint);
  pub fn GetRandomValue(min: std::ffi::c_int, max: std::ffi::c_int) -> std::ffi::c_int;
  pub fn LoadRandomSequence(
    count: std::ffi::c_uint,
    min: std::ffi::c_int,
    max: std::ffi::c_int,
  ) -> *mut std::ffi::c_int;
  pub fn UnloadRandomSequence(sequence: *mut std::ffi::c_int);

  // Misc. functions
  pub fn TakeScreenshot(file_name: *const std::ffi::c_char);
  pub fn SetConfigFlags(flags: std::ffi::c_uint);
  pub fn OpenURL(url: *const std::ffi::c_char);

  // Loggin system function
  pub fn SetTraceLogLevel(log_level: crate::prelude::TraceLogLevel);
  pub fn TraceLog(log_level: crate::prelude::TraceLogLevel, text: *const std::ffi::c_char, ...);
  // pub fn SetTraceLogCallback(callback: extern "C" fn(log_level: TraceLogLevel, text: *const i8, ...));

  // File system management functions
  pub fn LoadFileData(
    file_name: *const std::ffi::c_char,
    data_size: *mut std::ffi::c_int,
  ) -> *const std::ffi::c_uchar;
  // pub fn UnloadFileData(data: *const u8);
  pub fn SaveFileData(
    file_name: *const std::ffi::c_char,
    data: *const std::ffi::c_void,
    data_size: std::ffi::c_int,
  ) -> bool;
  // pub fn ExportDataAsCode(data: *const u8, data_size: i32, file_name: *const i8) -> bool;
  pub fn LoadFileText(file_name: *const std::ffi::c_char) -> *const std::ffi::c_char;
  // pub fn UnloadFileText(text: *const i8);
  pub fn SaveFileText(file_name: *const std::ffi::c_char, text: *const std::ffi::c_char) -> bool;

  // File system functions
  // pub fn FileRename(file_name: *const i8, file_rename: *const i8) -> i32;
  // pub fn FileRemove(file_name: *const i8) -> i32;
  // pub fn FileCopy(src_path: *const i8, dst_path: *const i8) -> i32;
  // pub fn FileMove(src_path: *const i8, dst_path: *const i8) -> i32;
  // pub fn FileTextReplace(file_name: *const i8, search: *const i8, replacement: *const i8) -> i32;
  // pub fn FileTextFindIndex(file_name: *const i8, search: *const i8) -> i32;
  // pub fn FileExists(file_name: *const i8) -> bool;
  // pub fn DirectoryExists(dir_path: *const i8) -> bool;
  pub fn IsFileExtension(file_name: *const std::ffi::c_char, ext: *const std::ffi::c_char) -> bool;
  // pub fn IsFileHidden(file_path: *const i8) -> bool;
  // pub fn GetFileLength(file_name: *const i8) -> i32;
  // pub fn GetFileModTime(file_name: *const i8) -> i64;
  // pub fn GetFileExtension(file_name: *const i8) -> *const i8;
  // pub fn GetFileName(file_path: *const i8) -> *const i8;
  // pub fn GetFileNameWithoutExt(file_path: *const i8) -> *const i8;
  // pub fn GetDirectoryPath(file_path: *const i8) -> *const i8;
  // pub fn GetPrevDirectoryPath(dir_path: *const i8) -> *const i8;
  // pub fn GetWorkingDirectory() -> *const i8;
  // pub fn GetApplicationDirectory() -> *const i8;
  // pub fn MakeDirectory(dir_path: *const i8) -> i32;
  // pub fn ChangeDirectory(dir_path: *const i8) -> bool;
  // pub fn IsPathFile(path: *const i8) -> bool;
  // pub fn IsPathDirectory(path: *const i8) -> bool;
  // pub fn IsPathAbsolute(path: *const i8) -> bool;
  // pub fn IsFileNameValid(file_name: *const i8) -> bool;
  // pub fn LoadDirectoryFiles(dir_path: *const i8) -> FilePathList;
  // pub fn LoadDirectoryFilesEx(base_path: *const i8, filter: *const i8, scan_subdirs: bool) -> FilePathList;
  // pub fn UnloadDirectoryFiles(files: FilePathList);
  pub fn IsFileDropped() -> bool;
  pub fn LoadDroppedFiles() -> super::FilePathList;
  pub fn UnloadDroppedFiles(files: super::FilePathList);
  // pub fn GetDirectoryFileCount(dir_path: *const i8) -> u32;
  // pub fn GetDirectoryFileCountEx(base_path: *const i8, filter: *const i8, scan_subdirs: bool) -> u32;

  // Compression/Encoding functionality
  // pub fn CompressData(data: *const u8, data_size: i32, comp_data_size: *mut i32) -> *mut u8;
  // pub fn DecompressData(comp_data: *const u8, comp_data_size: i32, data_size: *mut i32) -> *mut u8;
  // pub fn EncodeDataBase64(data: *const u8, data_size: i32, output_size: *mut i32) -> *mut i8;
  // pub fn DecodeDataBase64(text: *const i8, output_size: *mut i32) -> *mut u8;
  pub fn ComputeCRC32(
    data: *const std::ffi::c_uchar,
    data_size: std::ffi::c_int,
  ) -> std::ffi::c_uint;
  pub fn ComputeMD5(
    data: *const std::ffi::c_uchar,
    data_size: std::ffi::c_int,
  ) -> *mut std::ffi::c_uint;
  pub fn ComputeSHA1(
    data: *const std::ffi::c_uchar,
    data_size: std::ffi::c_int,
  ) -> *mut std::ffi::c_uint;
  pub fn ComputeSHA256(
    data: *const std::ffi::c_uchar,
    data_size: std::ffi::c_int,
  ) -> *mut std::ffi::c_uint;

  // Automation events functionality
  pub fn LoadAutomationEventList(file_name: *const std::ffi::c_char) -> super::AutomationEventList;
  pub fn UnloadAutomationEventList(list: super::AutomationEventList);
  pub fn ExportAutomationEventList(
    list: super::AutomationEventList,
    file_name: *const std::ffi::c_char,
  ) -> bool;
  pub fn SetAutomationEventList(list: *mut super::AutomationEventList);
  pub fn SetAutomationEventBaseFrame(frame: std::ffi::c_int);
  pub fn StartAutomationEventRecording();
  pub fn StopAutomationEventRecording();
  pub fn PlayAutomationEvent(event: crate::prelude::AutomationEvent);

  // Input-related functions: keyboard
  pub fn IsKeyPressed(key: crate::prelude::KeyboardKey) -> bool;
  pub fn IsKeyPressedRepeat(key: crate::prelude::KeyboardKey) -> bool;
  pub fn IsKeyDown(key: crate::prelude::KeyboardKey) -> bool;
  pub fn IsKeyReleased(key: crate::prelude::KeyboardKey) -> bool;
  pub fn IsKeyUp(key: crate::prelude::KeyboardKey) -> bool;
  pub fn GetKeyPressed() -> std::ffi::c_int;
  pub fn GetCharPressed() -> std::ffi::c_int;
  pub fn GetKeyName(key: crate::prelude::KeyboardKey) -> *const std::ffi::c_char;
  pub fn SetExitKey(key: crate::prelude::KeyboardKey);

  // Input-related functions: gamepads
  pub fn IsGamepadAvailable(gamepad: std::ffi::c_int) -> bool;
  pub fn GetGamepadName(gamepad: std::ffi::c_int) -> *const std::ffi::c_char;
  pub fn IsGamepadButtonPressed(
    gamepad: std::ffi::c_int,
    button: crate::prelude::GamepadButton,
  ) -> bool;
  pub fn IsGamepadButtonDown(
    gamepad: std::ffi::c_int,
    button: crate::prelude::GamepadButton,
  ) -> bool;
  pub fn IsGamepadButtonReleased(
    gamepad: std::ffi::c_int,
    button: crate::prelude::GamepadButton,
  ) -> bool;
  pub fn IsGamepadButtonUp(gamepad: std::ffi::c_int, button: crate::prelude::GamepadButton)
    -> bool;
  pub fn GetGamepadButtonPressed() -> std::ffi::c_int;
  pub fn GetGamepadAxisCount(gamepad: std::ffi::c_int) -> std::ffi::c_int;
  pub fn GetGamepadAxisMovement(
    gamepad: std::ffi::c_int,
    axis: crate::prelude::GamepadAxis,
  ) -> std::ffi::c_float;
  pub fn SetGamepadMappings(mappings: *const std::ffi::c_char) -> std::ffi::c_int;
  pub fn SetGamepadVibration(
    gamepad: std::ffi::c_int,
    left_motor: std::ffi::c_float,
    right_motor: std::ffi::c_float,
    duration: std::ffi::c_float,
  );

  // Input-related functions: mouse
  pub fn IsMouseButtonPressed(button: crate::prelude::MouseButton) -> bool;
  pub fn IsMouseButtonDown(button: crate::prelude::MouseButton) -> bool;
  pub fn IsMouseButtonReleased(button: crate::prelude::MouseButton) -> bool;
  pub fn IsMouseButtonUp(button: crate::prelude::MouseButton) -> bool;
  pub fn GetMouseX() -> std::ffi::c_int;
  pub fn GetMouseY() -> std::ffi::c_int;
  pub fn GetMousePosition() -> crate::prelude::Vector2;
  pub fn GetMouseDelta() -> crate::prelude::Vector2;
  pub fn SetMousePosition(x: std::ffi::c_int, y: std::ffi::c_int);
  pub fn SetMouseOffset(offset_x: std::ffi::c_int, offset_y: std::ffi::c_int);
  pub fn SetMouseScale(scale_x: std::ffi::c_float, scale_y: std::ffi::c_float);
  pub fn GetMouseWheelMove() -> std::ffi::c_float;
  pub fn GetMouseWheelMoveV() -> crate::prelude::Vector2;
  pub fn SetMouseCursor(cursor: crate::prelude::MouseCursor);

  // Input-related functions: touch
  pub fn GetTouchX() -> std::ffi::c_int;
  pub fn GetTouchY() -> std::ffi::c_int;
  pub fn GetTouchPosition(index: std::ffi::c_int) -> crate::prelude::Vector2;
  pub fn GetTouchPointId(index: std::ffi::c_int) -> std::ffi::c_int;
  pub fn GetTouchPointCount() -> std::ffi::c_int;

  // Gestures and Touch Handling Functions
  pub fn SetGesturesEnabled(flags: std::ffi::c_uint);
  pub fn IsGestureDetected(gesture: crate::prelude::Gesture) -> bool;
  pub fn GetGestureDetected() -> std::ffi::c_int;
  pub fn GetGestureHoldDuration() -> std::ffi::c_float;
  pub fn GetGestureDragVector() -> crate::prelude::Vector2;
  pub fn GetGestureDragAngle() -> std::ffi::c_float;
  pub fn GetGesturePinchVector() -> crate::prelude::Vector2;
  pub fn GetGesturePinchAngle() -> std::ffi::c_float;
}
