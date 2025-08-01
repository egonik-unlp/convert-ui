fn main() {
    let command = std::process::Command::new("zig")
        .args(["build"])
        .current_dir("../convert-songs/")
        .status()
        .expect("Problems creating zig process");
    if !command.success() {
        panic!("Problemas con la compilacion del modulo en zig")
    }

    println!("cargo:rerun-if-changed=../zig-side/build.zig");
    println!("cargo:rerun-if-changed=../zig-side/src/root.zig");
    println!("cargo:rerun-if-changed=../zig-side/src/main.zig");
    println!("cargo:rustc-link-search=../convert-songs/zig-out/lib/");
    println!("cargo:rustc-link-arg=-Wl,-rpath=../convert-songs/zig-out/lib/");
    println!("cargo:rustc-link-lib=dylib=convert-rs");
}
