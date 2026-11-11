unsafe extern "C" {
  // Window-related functions
  pub fn InitWindow(width: i32, height: i32, title: *const i8);
  pub fn CloseWindow();
  pub fn WindowShouldClose() -> bool;
  // pub fn IsWindowReady() -> bool;
  // pub fn IsWindowFullscreen() -> bool;
  // pub fn IsWindowHidden() -> bool;
  // pub fn IsWindowMinimized() -> bool;
  // pub fn IsWindowMaximized() -> bool;
  // pub fn IsWindowFocused() -> bool;
  pub fn IsWindowResized() -> bool;
  pub fn IsWindowState(flag: crate::prelude::ConfigFlags) -> bool;
  pub fn SetWindowState(flags: crate::prelude::ConfigFlags);
  pub fn ClearWindowState(flags: crate::prelude::ConfigFlags);
  pub fn ToggleFullscreen();
  pub fn ToggleBorderlessWindowed();
  pub fn MaximizeWindow();
  pub fn MinimizeWindow();
  pub fn RestoreWindow();
  // pub fn SetWindowIcon(image: Image);
  // pub fn SetWindowIcons(images: *const Image, count: i32);
  // pub fn SetWindowTitle(title: *const i8);
  // pub fn SetWindowPosition(x: i32, y: i32);
  pub fn SetWindowMonitor(monitor: i32);
  pub fn SetWindowMinSize(width: i32, height: i32);
  // pub fn SetWindowMaxSize(width: i32, height: i32);
  // pub fn SetWindowSize(width: i32, height: i32);
  // pub fn SetWindowOpacity(opacity: f32);
  // pub fn SetWindowFocused();
  // pub fn GetWindowHandle() -> *mut c_void;
  pub fn GetScreenWidth() -> i32;
  pub fn GetScreenHeight() -> i32;
  pub fn GetRenderWidth() -> i32;
  pub fn GetRenderHeight() -> i32;
  pub fn GetMonitorCount() -> i32;
  pub fn GetCurrentMonitor() -> i32;
  pub fn GetMonitorPosition(monitor: i32) -> crate::prelude::Vector2;
  pub fn GetMonitorWidth(monitor: i32) -> i32;
  pub fn GetMonitorHeight(monitor: i32) -> i32;
  pub fn GetMonitorPhysicalWidth(monitor: i32) -> i32;
  pub fn GetMonitorPhysicalHeight(monitor: i32) -> i32;
  pub fn GetMonitorRefreshRate(monitor: i32) -> i32;
  pub fn GetWindowPosition() -> crate::prelude::Vector2;
  pub fn GetWindowScaleDPI() -> crate::prelude::Vector2;
  pub fn GetMonitorName(monitor: i32) -> *const i8;
  // pub fn SetClipboardText(text: *const i8);
  // pub fn GetClipboardText() -> *const i8;
  pub fn GetClipboardImage() -> super::Image;
  // pub fn EnableEventWaiting();
  // pub fn DisableEventWaiting();

  // Cursor-related functions
  pub fn ShowCursor();
  pub fn HideCursor();
  pub fn IsCursorHidden() -> bool;
  pub fn EnableCursor();
  pub fn DisableCursor();
  // pub fn IsCursorOnScreen() -> bool;

  // Drawing-related functions
  pub fn ClearBackground(color: crate::prelude::Color);
  pub fn BeginDrawing();
  pub fn EndDrawing();
  pub fn BeginMode2D(camera: crate::prelude::Camera2D);
  pub fn EndMode2D();
  pub fn BeginMode3D(camera: crate::prelude::Camera3D);
  pub fn EndMode3D();
  pub fn BeginTextureMode(target: crate::prelude::RenderTexture);
  pub fn EndTextureMode();
  pub fn BeginShaderMode(shader: super::Shader);
  pub fn EndShaderMode();
  pub fn BeginBlendMode(mode: crate::prelude::BlendMode);
  pub fn EndBlendMode();
  pub fn BeginScissorMode(x: i32, y: i32, width: i32, height: i32);
  pub fn EndScissorMode();
  pub fn BeginVrStereoMode(config: crate::prelude::VrStereoConfig);
  pub fn EndVrStereoMode();

  // VR stereo config functions for VR simulator
  pub fn LoadVrStereoConfig(device: crate::prelude::VrDeviceInfo)
    -> crate::prelude::VrStereoConfig;
  pub fn UnloadVrStereoConfig(config: crate::prelude::VrStereoConfig);

  // Shader management functions
  // NOTE: Shader functionality is not available on OpenGL 1.1
  pub fn LoadShader(vs_file_name: *const i8, fs_file_name: *const i8) -> super::Shader;
  // pub fn LoadShaderFromMemory(vs_code: *const i8, fs_code: *const i8) -> Shader;
  // pub fn IsShaderValid(shader: Shader) -> bool;
  pub fn GetShaderLocation(shader: super::Shader, uniform_name: *const i8) -> i32;
  // pub fn GetShaderLocationAttrib(shader: Shader, attrib_name: *const i8) -> i32;
  pub fn SetShaderValue(
    shader: super::Shader,
    loc_index: i32,
    value: *const std::ffi::c_void,
    uniform_type: crate::prelude::ShaderUniformDataType,
  );
  // pub fn SetShaderValueV(shader: Shader, loc_index: i32, value: *const c_void, uniform_type: i32, count: i32);
  // pub fn SetShaderValueMatrix(shader: Shader, loc_index: i32, matrix: Matrix);
  pub fn SetShaderValueTexture(shader: super::Shader, loc_index: i32, texture: super::Texture);
  pub fn UnloadShader(shader: super::Shader);

  // Screen-space-related functions
  pub fn GetScreenToWorldRay(
    position: crate::prelude::Vector2,
    camera: crate::prelude::Camera3D,
  ) -> crate::prelude::Ray;
  // pub fn GetScreenToWorldRayEx(position: Vector2, camera: Camera3D, width: i32, height: i32) -> Ray;
  pub fn GetWorldToScreen(
    position: crate::prelude::Vector3,
    camera: crate::prelude::Camera3D,
  ) -> crate::prelude::Vector2;
  // pub fn GetWorldToScreenEx(position: Vector3, camera: Camera3D, width: i32, height: i32) -> Vector2;
  pub fn GetWorldToScreen2D(
    position: crate::prelude::Vector2,
    camera: crate::prelude::Camera2D,
  ) -> crate::prelude::Vector2;
  pub fn GetScreenToWorld2D(
    position: crate::prelude::Vector2,
    camera: crate::prelude::Camera2D,
  ) -> crate::prelude::Vector2;
  pub fn GetCameraMatrix(camera: crate::prelude::Camera3D) -> crate::prelude::Matrix;
  // pub fn GetCameraMatrix2D(camera: Camera2D) -> Matrix;

  // Timing-related functions
  pub fn SetTargetFPS(fps: i32);
  pub fn GetFrameTime() -> f32;
  pub fn GetTime() -> f64;
  pub fn GetFPS() -> i32;

  // Custom frame control functions
  pub fn SwapScreenBuffer();
  pub fn PollInputEvents();
  pub fn WaitTime(seconds: f32);

  // Random values generation functions
  // pub fn SetRandomSeed(seed: u32);
  pub fn GetRandomValue(min: i32, max: i32) -> i32;
  pub fn LoadRandomSequence(count: u32, min: i32, max: i32) -> *mut i32;
  pub fn UnloadRandomSequence(sequence: *mut i32);

  // Misc. functions
  // pub fn TakeScreenshot(file_name: *const i8);
  pub fn SetConfigFlags(flags: u32);
  // pub fn OpenURL(url: *const i8);

  // Loggin system function
  pub fn SetTraceLogLevel(log_level: crate::prelude::TraceLogLevel);
  // pub fn TraceLog(log_level: TraceLogLevel, text: *const i8, ...);
  // pub fn SetTraceLogCallback(callback: extern "C" fn(log_level: TraceLogLevel, text: *const i8, ...));

  // File system management functions
  pub fn LoadFileData(file_name: *const i8, data_size: *mut i32) -> *const u8;
  // pub fn UnloadFileData(data: *const u8);
  // pub fn SaveFileData(file_name: *const i8, data: *const c_void, data_size: i32) -> bool;
  // pub fn ExportDataAsCode(data: *const u8, data_size: i32, file_name: *const i8) -> bool;
  // pub fn LoadFileText(file_name: *const i8) -> *const i8;
  // pub fn UnloadFileText(text: *const i8);
  // pub fn SaveFileText(file_name: *const i8, text: *const i8) -> bool;

  // File system functions
  // pub fn FileRename(file_name: *const i8, file_rename: *const i8) -> i32;
  // pub fn FileRemove(file_name: *const i8) -> i32;
  // pub fn FileCopy(src_path: *const i8, dst_path: *const i8) -> i32;
  // pub fn FileMove(src_path: *const i8, dst_path: *const i8) -> i32;
  // pub fn FileTextReplace(file_name: *const i8, search: *const i8, replacement: *const i8) -> i32;
  // pub fn FileTextFindIndex(file_name: *const i8, search: *const i8) -> i32;
  // pub fn FileExists(file_name: *const i8) -> bool;
  // pub fn DirectoryExists(dir_path: *const i8) -> bool;
  pub fn IsFileExtension(file_name: *const i8, ext: *const i8) -> bool;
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
  pub fn LoadDroppedFiles() -> crate::prelude::FilePathList;
  pub fn UnloadDroppedFiles(files: crate::prelude::FilePathList);
  // pub fn GetDirectoryFileCount(dir_path: *const i8) -> u32;
  // pub fn GetDirectoryFileCountEx(base_path: *const i8, filter: *const i8, scan_subdirs: bool) -> u32;

  // Compression/Encoding functionality
  // pub fn CompressData(data: *const u8, data_size: i32, comp_data_size: *mut i32) -> *mut u8;
  // pub fn DecompressData(comp_data: *const u8, comp_data_size: i32, data_size: *mut i32) -> *mut u8;
  // pub fn EncodeDataBase64(data: *const u8, data_size: i32, output_size: *mut i32) -> *mut i8;
  // pub fn DecodeDataBase64(text: *const i8, output_size: *mut i32) -> *mut u8;
  // pub fn ComputeCRC32(data: *mut u8, data_size: i32) -> u32;
  // pub fn ComputeMD5(data: *mut u8, data_size: i32) -> *mut u32;
  // pub fn ComputeSHA1(data: *mut u8, data_size: i32) -> *mut u32;
  // pub fn ComputeSHA256(data: *mut u8, data_size: i32) -> *mut u32;

  // Automation events functionality
  pub fn LoadAutomationEventList(file_name: *const i8) -> crate::prelude::AutomationEventList;
  pub fn UnloadAutomationEventList(list: crate::prelude::AutomationEventList);
  pub fn ExportAutomationEventList(
    list: crate::prelude::AutomationEventList,
    file_name: *const i8,
  ) -> bool;
  pub fn SetAutomationEventList(list: *mut crate::prelude::AutomationEventList);
  pub fn SetAutomationEventBaseFrame(frame: i32);
  pub fn StartAutomationEventRecording();
  pub fn StopAutomationEventRecording();
  pub fn PlayAutomationEvent(event: crate::prelude::AutomationEvent);

  // Input-related functions: keyboard
  pub fn IsKeyPressed(key: crate::prelude::KeyboardKey) -> bool;
  // pub fn IsKeyPressedRepeat(key: i32) -> bool;
  pub fn IsKeyDown(key: crate::prelude::KeyboardKey) -> bool;
  // pub fn IsKeyReleased(key: i32) -> bool;
  // pub fn IsKeyUp(key: i32) -> bool;
  pub fn GetKeyPressed() -> i32;
  pub fn GetCharPressed() -> i32;
  // pub fn GetKeyName(key: i32) -> *const i8;
  pub fn SetExitKey(key: crate::prelude::KeyboardKey);

  // Input-related functions: gamepads
  pub fn IsGamepadAvailable(gamepad: i32) -> bool;
  pub fn GetGamepadName(gamepad: i32) -> *const i8;
  pub fn IsGamepadButtonPressed(gamepad: i32, button: crate::prelude::GamepadButton) -> bool;
  pub fn IsGamepadButtonDown(gamepad: i32, button: crate::prelude::GamepadButton) -> bool;
  // pub fn IsGamepadButtonReleased(gamepad: i32, button: i32) -> bool;
  // pub fn IsGamepadButtonUp(gamepad: i32, button: i32) -> bool;
  pub fn GetGamepadButtonPressed() -> i32;
  pub fn GetGamepadAxisCount(gamepad: i32) -> i32;
  pub fn GetGamepadAxisMovement(gamepad: i32, axis: crate::prelude::GamepadAxis) -> f32;
  // pub fn SetGamepadMappings(mappings: *const i8) -> i32;
  pub fn SetGamepadVibration(gamepad: i32, left_motor: f32, right_motor: f32, duration: f32);

  // Input-related functions: mouse
  pub fn IsMouseButtonPressed(button: crate::prelude::MouseButton) -> bool;
  pub fn IsMouseButtonDown(button: crate::prelude::MouseButton) -> bool;
  pub fn IsMouseButtonReleased(button: crate::prelude::MouseButton) -> bool;
  // pub fn IsMouseButtonUp(button: i32) -> bool;
  pub fn GetMouseX() -> i32;
  pub fn GetMouseY() -> i32;
  pub fn GetMousePosition() -> crate::prelude::Vector2;
  pub fn GetMouseDelta() -> crate::prelude::Vector2;
  // pub fn SetMousePosition(x: i32, y: i32);
  // pub fn SetMouseOffset(offset_x: i32, offset_y: i32);
  // pub fn SetMouseScale(scale_x: f32, scale_y: f32);
  pub fn GetMouseWheelMove() -> f32;
  // pub fn GetMouseWheelMoveV() -> Vector2;
  pub fn SetMouseCursor(cursor: crate::prelude::MouseCursor);

  // Input-related functions: touch
  // pub fn GetTouchX() -> i32;
  // pub fn GetTouchY() -> i32;
  pub fn GetTouchPosition(index: i32) -> crate::prelude::Vector2;
  // pub fn GetTouchPointId(index: i32) -> i32;
  pub fn GetTouchPointCount() -> i32;

  // Gestures and Touch Handling Functions
  // pub fn SetGesturesEnabled(flags: u32);
  pub fn IsGestureDetected(gesture: crate::prelude::Gesture) -> bool;
  pub fn GetGestureDetected() -> i32;
  // pub fn GetGestureHoldDuration() -> f32;
  // pub fn GetGestureDragVector() -> Vector2;
  pub fn GetGestureDragAngle() -> f32;
  // pub fn GetGesturePinchVector() -> Vector2;
  pub fn GetGesturePinchAngle() -> f32;

  // Camera System Functions
  // pub fn GetCameraForward(camera: *mut crate::prelude::Camera3D) -> crate::prelude::Vector3;
  // pub fn GetCameraUp(camera: *mut crate::prelude::Camera3D) -> crate::prelude::Vector3;
  // pub fn GetCameraRight(camera: *mut crate::prelude::Camera3D) -> crate::prelude::Vector3;

  // pub fn CameraMoveForward(camera: *mut crate::prelude::Camera3D, distance: f32, moveInWorldPlane: bool);
  // pub fn CameraMoveUp(camera: *mut crate::prelude::Camera3D, distance: f32);
  // pub fn CameraMoveRight(camera: *mut crate::prelude::Camera3D, distance: f32, moveInWorldPlane: bool);
  // pub fn CameraMoveToTarget(camera: *mut crate::prelude::Camera3D, delta: f32);

  pub fn CameraYaw(camera: *mut crate::prelude::Camera3D, angle: f32, rotateAroundTarget: bool);
  pub fn CameraPitch(
    camera: *mut crate::prelude::Camera3D,
    angle: f32,
    lockView: bool,
    rotateAroundTarget: bool,
    rotateUp: bool,
  );
  // pub fn CameraRoll(camera: *mut crate::prelude::Camera3D, angle: f32);

  // pub fn GetCameraViewMatrix(camera: *mut crate::prelude::Camera3D) -> crate::prelude::Matrix;
  // pub fn GetCameraProjectionMatrix(camera: *mut crate::prelude::Camera3D, aspect: f32) -> crate::prelude::Matrix;

  pub fn UpdateCamera(camera: *mut crate::prelude::Camera3D, mode: crate::prelude::CameraMode);
  // pub fn UpdateCameraPro(camera: *mut Camera3D, movement: Vector3, rotation: Vector3, zoom: f32);
}
