#[derive(Clone, Copy, PartialEq)]
enum Platform {
  Desktop,
  Mobile,
  WEB,
}

#[derive(PartialEq)]
enum Backend {
  GLFW,
  SDL,
  DRM,
}

fn get_backend(backend: String) -> (Backend, u8) {
  return match backend.to_lowercase().as_str() {
    "sdl" => (Backend::SDL, 1),
    "sdl2" => (Backend::SDL, 2),
    "sdl3" => (Backend::SDL, 3),
    "drm" => (Backend::DRM, 0),
    _ => (Backend::GLFW, 0),
  };
}

fn get_platform(platform: String) -> Platform {
  return match platform.to_lowercase().as_str() {
    "desktop" => Platform::Desktop,
    "mobile" => Platform::Mobile,
    "web" => Platform::WEB,
    _ => panic!("cargo:error=Unsupported platform"),
  };
}

fn get_sdl(version: u8) -> String {
  return if version == 1 {
    String::new()
  } else {
    format!("{}", version)
  };
}

fn macos_target(lib_name: &str, backend: (Backend, u8)) {
  println!("cargo:rustc-link-lib=static={}", lib_name);

  if backend.0 == Backend::SDL {
    println!("cargo:rustc-link-search=SDL{}", get_sdl(backend.1));
  }

  println!("cargo:rustc-link-lib=framework=Cocoa");
  println!("cargo:rustc-link-lib=framework=IOKit");
  println!("cargo:rustc-link-lib=framework=CoreVideo");
  println!("cargo:rustc-link-lib=framework=CoreAudio");
  println!("cargo:rustc-link-lib=framework=AudioToolbox");
  println!("cargo:rustc-link-lib=framework=OpenGL");
}

fn windows_gnu_target(lib_name: &str, backend: (Backend, u8)) {
  println!("cargo:rustc-link-lib=static={}", lib_name);

  if backend.0 == Backend::SDL {
    println!("cargo:rustc-link-search=SDL{}", get_sdl(backend.1));
  }

  println!("cargo:rustc-link-lib=shell32");
  println!("cargo:rustc-link-lib=gdi32");
  println!("cargo:rustc-link-lib=winmm");
}

fn windows_msvc_target(lib_name: &str, backend: (Backend, u8)) {
  println!("cargo:rustc-link-lib=static={}_msvc", lib_name);

  if backend.0 == Backend::SDL {
    println!("cargo:rustc-link-search=SDL{}", get_sdl(backend.1));
  }

  println!("cargo:rustc-link-lib=shell32");
  println!("cargo:rustc-link-lib=user32");
  println!("cargo:rustc-link-lib=gdi32");
  println!("cargo:rustc-link-lib=winmm");
}

fn linux_target(lib_name: &str, platform: Platform, backend: (Backend, u8)) {
  println!("cargo:rustc-link-lib=static={}", lib_name);

  match platform {
    Platform::Desktop => match backend.0 {
      Backend::SDL => println!("cargo:rustc-link-lib=SDL{}", get_sdl(backend.1)),
      Backend::DRM => println!("cargo:rustc-link-lib=drm"),
      Backend::GLFW => println!("cargo:rustc-link-lib=X11"),
    },

    Platform::Mobile => {
      println!("cargo:rustc-link-lib=GLESv2");
      println!("cargo:rustc-link-lib=EGL");

      match backend.0 {
        Backend::SDL => println!("cargo:rustc-link-lib=SDL{}", get_sdl(backend.1)),
        Backend::DRM => println!("cargo:rustc-link-lib=drm"),

        _ => panic!("cargo:error=Unsupported backend"),
      }

      println!("cargo:rustc-link-lib=gbm");
      println!("cargo:rustc-link-lib=m");
    }

    _ => panic!("cargo:error=Unsupported platform"),
  }
}

fn main() {
  println!("cargo:rustc-link-search=./lib");

  let env_target = std::env::var("TARGET").expect("TARGET environment variable not set.");
  let env_backend = std::env::var("BACKEND").unwrap_or_default();
  let env_platform = std::env::var("PLATFORM").unwrap_or_else(|_| "DESKTOP".to_string());

  let backend = get_backend(env_backend);
  let platform = get_platform(env_platform);

  match env_target.as_str() {
    // arm64 architecture
    "aarch64-apple-darwin" => macos_target("raylib_macos", backend),
    "aarch64-pc-windows-msvc" => windows_msvc_target("raylib_w64a", backend),
    "aarch64-unknown-linux-gnu" => linux_target("raylib_a64", platform, backend),

    // x86 architecture
    "i686-pc-windows-gnu" => windows_gnu_target("raylib_w32", backend),
    "i686-pc-windows-msvc" => windows_msvc_target("raylib_w32", backend),
    "i686-unknown-linux-gnu" => linux_target("raylib_x86", platform, backend),

    // x64 architecture
    "x86_64-apple-darwin" => macos_target("raylib_macos", backend),
    "x86_64-pc-windows-gnu" => windows_gnu_target("raylib_w32", backend),
    "x86_64-pc-windows-msvc" => windows_msvc_target("raylib_w64", backend),
    "x86_64-unknown-linux-gnu" => linux_target("raylib_x64", platform, backend),

    "wasm32-unknown-unknown" => {
      if platform != Platform::WEB {
        panic!("cargo:error=Unsupported platform");
      }

      println!("cargo:rustc-link-lib=static=raylib_wasm");
    }

    _ => panic!("cargo:error=Unsupported target architecture"),
  }

  let profile = std::env::var("PROFILE");

  if let Ok(profile) = profile {
    println!("cargo:rustc-env=PROFILE={}", profile);
  }

  println!(
    "cargo:rustc-env=PLATFORM={}",
    if platform == Platform::WEB {
      "WEB"
    } else {
      "DESKTOP"
    }
  );
}
