use std::{path::Path, process::Command};

fn main() {
    // The CoreBluetooth binding links Swift libraries from the selected Apple toolchain.
    println!("cargo:rerun-if-env-changed=DEVELOPER_DIR");
    let output = Command::new("xcrun")
        .args(["--find", "swiftc"])
        .output()
        .expect("Install Apple's Command Line Tools with xcode-select --install");
    assert!(output.status.success(), "xcrun could not locate swiftc");
    let swiftc = String::from_utf8(output.stdout).unwrap();
    let bin = Path::new(swiftc.trim()).parent().unwrap();
    println!(
        "cargo:rustc-link-search=native={}/../lib/swift/macosx",
        bin.display()
    );
}
