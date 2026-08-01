fn macos_target(lib_name: &str) {
  println!("cargo:rustc-link-lib=static={}", lib_name);
  println!("cargo:rustc-link-lib=framework=IOKit");
  println!("cargo:rustc-link-lib=framework=Cocoa");
}

fn windows_gnu_target(lib_name: &str) {
  println!("cargo:rustc-link-lib=static={}", lib_name);
  println!("cargo:rustc-link-lib=shell32");
  println!("cargo:rustc-link-lib=gdi32");
  println!("cargo:rustc-link-lib=winmm");
}

fn windows_msvc_target(lib_name: &str) {
  println!("cargo:rustc-link-lib=static={}_msvc", lib_name);
  println!("cargo:rustc-link-lib=shell32");
  println!("cargo:rustc-link-lib=user32");
  println!("cargo:rustc-link-lib=gdi32");
  println!("cargo:rustc-link-lib=winmm");
}

fn linux_target(lib_name: &str) {
  println!("cargo:rustc-link-lib=static={}", lib_name);
  println!("cargo:rustc-link-lib=X11");
}

fn main() {
  println!("cargo:rustc-link-search=./lib");

  let target = std::env::var("TARGET").expect("TARGET environment variable not set.");
  let mut platform = "DESKTOP";

  match target.as_str() {
    // arm64 architecture
    "aarch64-apple-darwin" => macos_target("raylib_mac"),
    "aarch64-pc-windows-msvc" => windows_msvc_target("raylib_w64a"),
    "aarch64-unknown-linux-gnu" => linux_target("raylib_arm64"),

    // x86 architecture
    "i686-pc-windows-gnu" => windows_gnu_target("raylib_w32"),
    "i686-pc-windows-msvc" => windows_msvc_target("raylib_w32"),
    "i686-unknown-linux-gnu" => linux_target("raylib_x86"),

    // x64 architecture
    "x86_64-apple-darwin" => macos_target("raylib_mac"),
    "x86_64-pc-windows-gnu" => windows_gnu_target("raylib_w32"),
    "x86_64-pc-windows-msvc" => windows_msvc_target("raylib_w64"),
    "x86_64-unknown-linux-gnu" => linux_target("raylib_x64"),

    "wasm32-unknown-unknown" => {
      println!("cargo:rustc-link-lib=static=raylib_wasm");
      platform = "WEB";
    }

    _ => panic!("cargo:error=Unsupported target architecture"),
  }

  let profile = std::env::var("PROFILE");

  if let Ok(profile) = profile {
    println!("cargo:rustc-env=PROFILE={}", profile);
  }

  println!("cargo:rustc-env=PLATFORM={}", platform);
}
