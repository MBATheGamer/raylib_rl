fn macos_target(lib_name: &str) {
  println!("cargo:rustc-link-lib=static={}", lib_name);
  println!("cargo:rustc-link-lib=framework=IOKit");
  println!("cargo:rustc-link-lib=framework=Cocoa");
}

fn main() {
  println!("cargo:rustc-link-search=native=./lib");

  let target = std::env::var("TARGET").expect("TARGET environment variable not set.");

  match target.as_str() {
    // arm64 architecture
    "aarch64-unknown-linux-gnu" => println!("cargo:rustc-link-lib=static=raylib_arm64"),
    "aarch64-apple-darwin" => macos_target("raylib_mac"),

    // x86 architecture
    "i686-unknown-linux-gnu" => println!("cargo:rustc-link-lib=static=raylib_x86"),

    // x64 architecture
    "x86_64-unknown-linux-gnu" => println!("cargo:rustc-link-lib=static=raylib_x64"),
    "x86_64-apple-darwin" => macos_target("raylib_mac"),

    _ => panic!("cargo:error=Unsupported target architecture"),
  }

  let profile = std::env::var("PROFILE");

  if let Ok(profile) = profile {
    println!("cargo:rustc-env=PROFILE={}", profile);
  }
}
