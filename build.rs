use std::process::Command;
fn main() {
    // Tell Cargo that if the given file changes, to rerun this build script.
    println!("cargo::rerun-if-changed=src/hello.c");
    // Use the `cc` crate to build a C file and statically link it.

    Command::new("echo 123");
    cc::Build::new()
        .file("src/hello.c")
        .compile("hello");
}
