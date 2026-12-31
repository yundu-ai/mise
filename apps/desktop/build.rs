use std::{env, process::Command};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let dir = "../../platforms/apple/MiseAppleKit/Sources/MiseAppleKit/Capabilities";
    let out = env::var("OUT_DIR").unwrap();
    let arch = if env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "aarch64" {
        "arm64"
    } else {
        "x86_64"
    };
    let mut compiler = Command::new("xcrun");
    compiler.args([
        "swiftc",
        "-target",
        &format!("{arch}-apple-macosx13.0"),
        "-emit-library",
        "-static",
        "-module-name",
        "MisePlatform",
    ]);
    for file in [
        "MiseAppleCapabilities",
        "PlatformActions",
        "../Intents/MiseIntentStore",
        "../Bridge/MiseRustBridge",
        "../Sync/CloudKitSyncTransport",
    ] {
        let path = format!("{dir}/{file}.swift");
        println!("cargo:rerun-if-changed={path}");
        compiler.arg(path);
    }
    assert!(
        compiler
            .args(["-o", &format!("{out}/libMisePlatform.a")])
            .status()
            .unwrap()
            .success()
    );
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-lib=static=MisePlatform");
    let sdk = Command::new("xcrun")
        .args(["--sdk", "macosx", "--show-sdk-path"])
        .output()
        .unwrap();
    println!(
        "cargo:rustc-link-search=native={}/usr/lib/swift",
        String::from_utf8(sdk.stdout).unwrap().trim()
    );
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
    let swift = Command::new("xcrun")
        .args(["--find", "swiftc"])
        .output()
        .unwrap();
    let path = String::from_utf8(swift.stdout).unwrap();
    let usr = std::path::Path::new(path.trim())
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    println!(
        "cargo:rustc-link-search=native={}/lib/swift/macosx",
        usr.display()
    );
    println!("cargo:rustc-link-search=native=/usr/lib/swift");
}
